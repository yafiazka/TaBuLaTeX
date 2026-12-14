<script lang="ts">
  import { onDestroy, onMount } from 'svelte';
  import { EditorState } from '@codemirror/state';
  import { EditorView, keymap, lineNumbers, highlightActiveLine } from '@codemirror/view';
  import { defaultKeymap, history, historyKeymap } from '@codemirror/commands';
  import { bracketMatching, StreamLanguage } from '@codemirror/language';
  import { stex } from '@codemirror/legacy-modes/mode/stex';
  import {
    autocompletion,
    type CompletionContext as CmCompletionContext,
  } from '@codemirror/autocomplete';
  import { Palette } from 'lucide-svelte';
  import {
    cssColorToHex,
    detectColorsInSource,
    type DetectedColorToken,
  } from '../latexColors';
  import { getLatexCompletions } from '../latexCompletions';
  import type { ProjectIndex } from '../types';

  interface Props {
    content: string;
    ariaLabel: string;
    projectIndex?: ProjectIndex | null;
    jumpToLine?: number | null;
    onChange: (nextContent: string) => void;
    onCursorChange: (line: number, col: number) => void;
  }

  let {
    content,
    ariaLabel,
    projectIndex = null,
    jumpToLine = null,
    onChange,
    onCursorChange,
  }: Props = $props();

  let hostEl = $state<HTMLDivElement | null>(null);
  let view: EditorView | null = null;
  let updatingFromProps = false;

  const detectedColors = $derived(detectColorsInSource(content));

  function latexCompletionSource(ctx: CmCompletionContext) {
    const text = ctx.state.doc.toString();
    const res = getLatexCompletions(text, ctx.pos, projectIndex);
    if (!res) return null;
    return {
      from: res.triggerStart,
      options: res.items.map((item) => ({
        label: item.label,
        detail: item.detail,
        type: item.category === 'color' ? 'constant' : item.category === 'env' ? 'keyword' : 'function',
        apply: (v: EditorView, _c: unknown, from: number, to: number) => {
          const caret = from + item.insertText.length - item.cursorBack;
          v.dispatch({
            changes: { from, to, insert: item.insertText },
            selection: { anchor: caret },
          });
        },
      })),
    };
  }

  onMount(() => {
    if (!hostEl) return;

    const theme = EditorView.theme({
      '&': {
        height: '100%',
        backgroundColor: 'var(--color-page)',
        color: 'var(--color-text)',
        fontFamily: 'var(--font-mono)',
        fontSize: '0.9rem',
      },
      '.cm-scroller': {
        fontFamily: 'var(--font-mono)',
        lineHeight: '1.65',
        padding: '12px 0',
      },
      '.cm-gutters': {
        backgroundColor: 'var(--color-page-subtle)',
        color: 'var(--color-text-muted)',
        borderRight: '1px solid var(--color-border)',
      },
      '.cm-activeLine': {
        backgroundColor: 'rgba(152, 212, 187, 0.12)',
      },
      '.cm-cursor': {
        borderLeftColor: 'var(--color-text)',
      },
    });

    const state = EditorState.create({
      doc: content,
      extensions: [
        lineNumbers(),
        highlightActiveLine(),
        history(),
        bracketMatching(),
        StreamLanguage.define(stex),
        autocompletion({ override: [latexCompletionSource] }),
        keymap.of([...defaultKeymap, ...historyKeymap]),
        theme,
        EditorView.lineWrapping,
        EditorView.updateListener.of((update) => {
          if (update.docChanged && !updatingFromProps) {
            onChange(update.state.doc.toString());
          }
          if (update.selectionSet || update.docChanged) {
            const head = update.state.selection.main.head;
            const lineObj = update.state.doc.lineAt(head);
            onCursorChange(lineObj.number, head - lineObj.from + 1);
          }
        }),
      ],
    });

    view = new EditorView({ state, parent: hostEl });
  });

  onDestroy(() => {
    view?.destroy();
    view = null;
  });

  // Sync external file changes / Tab switches into CodeMirror without resetting cursor unnecessarily
  $effect(() => {
    if (!view) return;
    const currentDoc = view.state.doc.toString();
    if (content !== currentDoc) {
      updatingFromProps = true;
      view.dispatch({
        changes: { from: 0, to: currentDoc.length, insert: content },
      });
      updatingFromProps = false;
    }
  });

  $effect(() => {
    if (!view || !jumpToLine) return;
    const clamped = Math.max(1, Math.min(view.state.doc.lines, jumpToLine));
    const lineObj = view.state.doc.line(clamped);
    view.dispatch({
      selection: { anchor: lineObj.from },
      scrollIntoView: true,
    });
    view.focus();
  });

  function focusColorToken(token: DetectedColorToken) {
    if (!view) return;
    view.dispatch({
      selection: { anchor: token.start, head: token.end },
      scrollIntoView: true,
    });
    view.focus();
  }

  function replaceHexColor(token: DetectedColorToken, newHex: string) {
    if (!view || token.model !== 'hex') return;
    const rawCurrent = content.slice(token.start, token.end);
    const formatted = rawCurrent.startsWith('#')
      ? newHex.toUpperCase()
      : newHex.replace(/^#/, '').toUpperCase();
    view.dispatch({
      changes: { from: token.start, to: token.end, insert: formatted },
    });
  }
</script>

<div class="source-wrap">
  {#if detectedColors.length > 0}
    <div class="color-swatch-bar" aria-label="Detected colors">
      <span class="swatch-bar-title">
        <Palette size={12} />
        <span>Colors</span>
      </span>
      <div class="swatch-chips">
        {#each detectedColors as token (token.start + ':' + token.end)}
          <div class="swatch-chip">
            {#if token.model === 'hex'}
              <label class="swatch-picker-wrap" title="Click to change HEX color">
                <span class="swatch-box" style="background-color: {token.cssColor}"></span>
                <input
                  type="color"
                  class="hidden-color-input"
                  value={cssColorToHex(token.cssColor)}
                  onchange={(e) => replaceHexColor(token, e.currentTarget.value)}
                />
              </label>
            {:else}
              <span class="swatch-box" style="background-color: {token.cssColor}"></span>
            {/if}
            <button
              type="button"
              class="swatch-label-btn"
              onclick={() => focusColorToken(token)}
              title="Line {token.line}"
            >
              {token.label}
            </button>
          </div>
        {/each}
      </div>
    </div>
  {/if}

  <div class="cm-host" bind:this={hostEl} aria-label={ariaLabel}></div>
</div>

<style>
  .source-wrap {
    flex: 1;
    display: flex;
    flex-direction: column;
    min-height: 0;
  }

  .color-swatch-bar {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    padding: 0.3rem var(--space-4);
    background-color: var(--color-page-subtle);
    border-bottom: 1px solid var(--color-border);
    overflow-x: auto;
    flex-shrink: 0;
  }

  .swatch-bar-title {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    font-size: 0.7rem;
    font-weight: 600;
    color: var(--color-text-muted);
    flex-shrink: 0;
  }

  .swatch-chips {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .swatch-chip {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    padding: 0.15rem 0.45rem;
    background-color: var(--color-page);
    border: 1px solid var(--color-border);
    font-family: var(--font-mono);
    font-size: 0.7rem;
    white-space: nowrap;
  }

  .swatch-picker-wrap {
    position: relative;
    display: inline-flex;
    cursor: pointer;
  }

  .hidden-color-input {
    position: absolute;
    inset: 0;
    opacity: 0;
    width: 12px;
    height: 12px;
    cursor: pointer;
  }

  .swatch-box {
    display: inline-block;
    width: 11px;
    height: 11px;
    border: 1px solid rgba(26, 26, 26, 0.4);
    flex-shrink: 0;
  }

  .swatch-label-btn {
    background: transparent;
    border: none;
    padding: 0;
    font: inherit;
    color: var(--color-text);
  }

  .swatch-label-btn:hover {
    text-decoration: underline;
  }

  .cm-host {
    flex: 1;
    min-height: 0;
    overflow: hidden;
  }
</style>

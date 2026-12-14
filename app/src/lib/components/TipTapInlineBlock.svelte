<script lang="ts">
  import { onDestroy, onMount } from 'svelte';
  import { Editor } from '@tiptap/core';
  import StarterKit from '@tiptap/starter-kit';
  import Underline from '@tiptap/extension-underline';
  import { savePastedImage } from '../backend';
  import type { Locale } from '../i18n';
  import { renderInlineTexToHtml } from '../inlineTex';
  import { processSmartPaste } from '../smartPaste';
  import { filterSlashMenu, type SlashMenuItem } from '../slashMenu';
  import { escapeLatexProse, htmlElementToLatex } from '../typingSafety';
  import type { BlockKind, BlockNode, ProjectMetadata } from '../types';
  import SlashMenu from './SlashMenu.svelte';

  interface Props {
    locale: Locale;
    block: BlockNode;
    metadata: ProjectMetadata | null;
    chapterFolder: string;
    inputRulesEnabled: boolean;
    onApplySpanEdit: (block: BlockNode, nextKind: BlockKind) => void;
    onInsertAtCursor: (block: BlockNode, snippet: string) => void;
  }

  let {
    locale,
    block,
    metadata,
    chapterFolder,
    inputRulesEnabled,
    onApplySpanEdit,
    onInsertAtCursor,
  }: Props = $props();

  let editorHost = $state<HTMLDivElement | null>(null);
  let editor: Editor | null = null;
  let slashOpen = $state(false);
  let slashQuery = $state('');
  let slashIndex = $state(0);
  let saveDebounce: ReturnType<typeof setTimeout> | null = null;
  let lastEmittedLatex = '';

  const slashItems = $derived(filterSlashMenu(slashQuery));

  function blockToInitialHtml(b: BlockNode): string {
    if (b.kind.type === 'heading') {
      const tag = b.kind.level === 0 ? 'h1' : b.kind.level === 1 ? 'h2' : b.kind.level === 2 ? 'h3' : 'h4';
      return `<${tag}>${renderInlineTexToHtml(b.kind.title, metadata)}</${tag}>`;
    }
    if (b.kind.type === 'paragraph') {
      return `<p>${renderInlineTexToHtml(b.kind.latex, metadata)}</p>`;
    }
    if (b.kind.type === 'list') {
      const tag = b.kind.ordered ? 'ol' : 'ul';
      const lis = b.kind.items
        .map((it) => `<li><p>${renderInlineTexToHtml(it, metadata)}</p></li>`)
        .join('');
      return `<${tag}>${lis}</${tag}>`;
    }
    return '';
  }

  function serializeEditorToKind(): BlockKind | null {
    if (!editor) return null;
    const dom = editor.view.dom as HTMLElement;
    if (block.kind.type === 'heading') {
      const text = escapeLatexProse(dom.textContent?.trim() ?? '');
      return {
        type: 'heading',
        level: block.kind.level,
        starred: block.kind.starred,
        title: text,
        label: block.kind.label,
      };
    }
    if (block.kind.type === 'paragraph') {
      const p = dom.querySelector('p') ?? dom;
      const latex = htmlElementToLatex(p as HTMLElement).trim();
      return { type: 'paragraph', latex };
    }
    if (block.kind.type === 'list') {
      const items = Array.from(dom.querySelectorAll('li')).map((li) =>
        htmlElementToLatex(li as HTMLElement).trim()
      );
      return {
        type: 'list',
        ordered: block.kind.ordered,
        items,
      };
    }
    return null;
  }

  function checkSlashTrigger() {
    if (!editor) return;
    const { from } = editor.state.selection;
    const textBefore = editor.state.doc.textBetween(Math.max(0, from - 24), from, '\n');
    const match = textBefore.match(/(?:^|\s)\/([a-zA-Z0-9-]*)$/);
    if (match) {
      slashOpen = true;
      slashQuery = match[1];
      slashIndex = 0;
    } else {
      slashOpen = false;
    }
  }

  function selectSlashItem(item: SlashMenuItem) {
    if (!editor) return;
    const { from } = editor.state.selection;
    const removeLen = slashQuery.length + 1;
    editor
      .chain()
      .focus()
      .deleteRange({ from: Math.max(0, from - removeLen), to: from })
      .run();
    slashOpen = false;
    slashQuery = '';
    onInsertAtCursor(block, item.buildSnippet(locale));
  }

  onMount(() => {
    if (!editorHost) return;
    editor = new Editor({
      element: editorHost,
      extensions: [
        StarterKit.configure({
          heading: { levels: [1, 2, 3, 4] },
        }),
        Underline,
      ],
      enableInputRules: inputRulesEnabled,
      content: blockToInitialHtml(block),
      editorProps: {
        handleKeyDown: (_view, event) => {
          if (slashOpen) {
            if (event.key === 'ArrowDown') {
              event.preventDefault();
              slashIndex = (slashIndex + 1) % Math.max(1, slashItems.length);
              return true;
            }
            if (event.key === 'ArrowUp') {
              event.preventDefault();
              slashIndex = (slashIndex - 1 + Math.max(1, slashItems.length)) % Math.max(1, slashItems.length);
              return true;
            }
            if (event.key === 'Enter' || event.key === 'Tab') {
              if (slashItems[slashIndex]) {
                event.preventDefault();
                selectSlashItem(slashItems[slashIndex]);
                return true;
              }
            }
            if (event.key === 'Escape') {
              event.preventDefault();
              slashOpen = false;
              return true;
            }
          }
          return false;
        },
        handlePaste: (_view, event) => {
          const dt = event.clipboardData;
          if (!dt) return false;

          // Image paste -> copy into figures/<chapter>/ and insert Figure (#20, #52)
          const imgItem = Array.from(dt.items).find((it) => it.type.startsWith('image/'));
          if (imgItem) {
            const file = imgItem.getAsFile();
            if (file) {
              event.preventDefault();
              void file.arrayBuffer().then(async (buf) => {
                const ext = file.type.split('/')[1] || 'png';
                const rel = await savePastedImage(
                  chapterFolder,
                  `pasted-${Date.now()}.${ext}`,
                  new Uint8Array(buf)
                );
                onInsertAtCursor(
                  block,
                  `\\begin{figure}[htbp]\n  \\centering\n  \\includegraphics[width=0.78\\textwidth]{${rel}}\n  \\caption{${locale === 'id' ? 'Keterangan Gambar' : 'Figure caption'}}\n  \\label{fig:pasted}\n\\end{figure}`
                );
              });
              return true;
            }
          }

          const plain = dt.getData('text/plain');
          const html = dt.getData('text/html');
          const result = processSmartPaste(plain, html);
          if (result.kind === 'table' || result.kind === 'latex' || result.kind === 'doi') {
            event.preventDefault();
            onInsertAtCursor(block, result.latex);
            return true;
          }
          return false;
        },
      },
      onUpdate: () => {
        checkSlashTrigger();
        if (saveDebounce) clearTimeout(saveDebounce);
        saveDebounce = setTimeout(() => {
          const next = serializeEditorToKind();
          if (!next) return;
          const sig = JSON.stringify(next);
          if (sig !== lastEmittedLatex) {
            lastEmittedLatex = sig;
            onApplySpanEdit(block, next);
          }
        }, 450);
      },
    });
  });

  onDestroy(() => {
    if (saveDebounce) clearTimeout(saveDebounce);
    editor?.destroy();
    editor = null;
  });
</script>

<div class="tiptap-wrap">
  <div class="tiptap-host" bind:this={editorHost}></div>
  {#if slashOpen}
    <SlashMenu
      {locale}
      items={slashItems}
      selectedIndex={slashIndex}
      onSelect={selectSlashItem}
      onHover={(idx) => (slashIndex = idx)}
    />
  {/if}
</div>

<style>
  .tiptap-wrap {
    position: relative;
  }

  .tiptap-host :global(.ProseMirror) {
    outline: none;
    padding: 0.2rem 0.45rem;
    border: 1px solid transparent;
    transition: opacity var(--duration-hover) var(--ease-out);
  }

  .tiptap-host :global(.ProseMirror:hover) {
    border-color: var(--color-border);
  }

  .tiptap-host :global(.ProseMirror:focus) {
    border-color: var(--color-tab-mint);
    background-color: rgba(152, 212, 187, 0.06);
  }

  .tiptap-host :global(.ProseMirror h1) {
    margin: 0.6rem 0 0.8rem;
    font-size: 1.35rem;
    font-weight: 700;
    text-align: center;
    text-transform: uppercase;
  }

  .tiptap-host :global(.ProseMirror h2) {
    margin: 0.5rem 0 0.25rem;
    font-size: 1.1rem;
    font-weight: 700;
  }

  .tiptap-host :global(.ProseMirror h3) {
    margin: 0.35rem 0 0.2rem;
    font-size: 1rem;
    font-weight: 700;
  }

  .tiptap-host :global(.ProseMirror h4) {
    margin: 0.25rem 0 0.15rem;
    font-size: 0.96rem;
    font-style: italic;
    font-weight: 400;
  }

  .tiptap-host :global(.ProseMirror p) {
    margin: 0;
    font-size: 0.98rem;
    line-height: var(--line-spacing);
    text-align: justify;
    text-indent: var(--par-indent);
  }

  .tiptap-host :global(.ProseMirror ul),
  .tiptap-host :global(.ProseMirror ol) {
    margin: 0;
    padding-left: 1.8rem;
    font-size: 0.98rem;
    line-height: var(--line-spacing);
  }

  .tiptap-host :global(.ProseMirror ul p),
  .tiptap-host :global(.ProseMirror ol p) {
    text-indent: 0;
  }
</style>

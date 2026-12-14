<script lang="ts">
  import {
    Bold,
    Check,
    ChevronDown,
    Code,
    Code2,
    Grid3x3,
    GripVertical,
    Heading1,
    Heading2,
    Heading3,
    Heading4,
    Image as ImageIcon,
    Italic,
    List,
    ListOrdered,
    Palette,
    Pilcrow,
    Plus,
    Ruler,
    Sigma,
    SquareDashed,
    Subscript,
    Superscript,
    Table as TableIcon,
    Trash2,
    Underline,
    UserSquare2,
    X,
  } from 'lucide-svelte';
  import { applyTexBlockEdit, parseTexDocument, readProjectAssetBytes } from '../backend';
  import type { Locale, MessageKey } from '../i18n';
  import { translate } from '../i18n';
  import {
    expandMetadataMacros,
    renderInlineTexToHtml,
    renderKatex,
    renderRawBlockPreview,
  } from '../inlineTex';
  import { LATEX_NAMED_COLORS } from '../latexColors';
  import {
    getLatexCompletions,
    type CompletionContext,
    type LatexCompletionItem,
  } from '../latexCompletions';
  import type {
    BlockKind,
    BlockNode,
    FormatProfile,
    ProjectMetadata,
    ViewGuides,
  } from '../types';
  import LatexAutocomplete from './LatexAutocomplete.svelte';
  import TipTapInlineBlock from './TipTapInlineBlock.svelte';

  interface Props {
    locale: Locale;
    source: string;
    metadata: ProjectMetadata | null;
    formatProfile: FormatProfile;
    chapterFolder?: string;
    inputRulesEnabled?: boolean;
    guides: ViewGuides;
    onGuidesChange: (next: ViewGuides) => void;
    onOpenMetadata: () => void;
    onSourceChange: (nextSource: string) => void;
  }

  let {
    locale,
    source,
    metadata,
    formatProfile,
    chapterFolder = '',
    inputRulesEnabled = true,
    guides,
    onGuidesChange,
    onOpenMetadata,
    onSourceChange,
  }: Props = $props();

  let blocks = $state<BlockNode[]>([]);
  let editingId = $state<string | null>(null);
  let draftKind = $state<BlockKind | null>(null);
  let figureUrls = $state<Record<string, string>>({});

  let addMenuOpen = $state(false);
  let colorMenuOpen = $state(false);
  let customColorHex = $state('#2980b9');

  // Pointer-based block drag-and-drop state
  let draggingBlockId = $state<string | null>(null);
  let dragOverBlockId = $state<string | null>(null);

  // Active textarea ref & LaTeX autocomplete state
  let activeTextarea = $state<HTMLTextAreaElement | null>(null);
  let completionCtx = $state<CompletionContext | null>(null);
  let completionIndex = $state(0);

  const t = (key: MessageKey, params?: Record<string, string | number>) =>
    translate(locale, key, params);

  const cmMarksTop = Array.from({ length: 22 }, (_, i) => i);
  const cmMarksLeft = Array.from({ length: 30 }, (_, i) => i);

  const quickColorEntries = Object.entries(LATEX_NAMED_COLORS).slice(0, 14);

  function loadAssetIfNeeded(path: string) {
    const clean = path.trim();
    if (!clean || figureUrls[clean]) return;
    void readProjectAssetBytes(clean)
      .then((bytes) => {
        const copy = new Uint8Array(bytes);
        const blob = new Blob([copy]);
        figureUrls = { ...figureUrls, [clean]: URL.createObjectURL(blob) };
      })
      .catch(() => {});
  }

  $effect(() => {
    let active = true;
    void parseTexDocument(source).then((doc) => {
      if (!active) return;
      blocks = doc.blocks;
      if (metadata?.logo_path) {
        loadAssetIfNeeded(metadata.logo_path);
      }
      for (const b of doc.blocks) {
        if (b.kind.type === 'figure' && b.kind.image_path) {
          loadAssetIfNeeded(b.kind.image_path);
        } else if (b.kind.type === 'raw_block') {
          const expanded = expandMetadataMacros(b.kind.latex, metadata);
          const match = expanded.match(/\\includegraphics(?:\[[^\]]*\])?\{([^}]+)\}/);
          if (match?.[1]) loadAssetIfNeeded(match[1]);
        }
      }
    });
    return () => {
      active = false;
    };
  });

  function startEdit(block: BlockNode) {
    editingId = block.id;
    draftKind = structuredClone($state.snapshot(block.kind));
    completionCtx = null;
    colorMenuOpen = false;
  }

  function cancelEdit() {
    editingId = null;
    draftKind = null;
    completionCtx = null;
    colorMenuOpen = false;
  }

  async function commitEdit(block: BlockNode) {
    if (!draftKind) return;
    const nextSource = await applyTexBlockEdit(source, block.span, draftKind);
    editingId = null;
    draftKind = null;
    completionCtx = null;
    colorMenuOpen = false;
    onSourceChange(nextSource);
  }

  async function commitInlineSpanEdit(block: BlockNode, nextKind: BlockKind) {
    const nextSource = await applyTexBlockEdit(source, block.span, nextKind);
    onSourceChange(nextSource);
  }

  function insertSnippetAfterBlock(block: BlockNode, snippet: string) {
    const encoder = new TextEncoder();
    const decoder = new TextDecoder();
    const bytes = encoder.encode(source);
    const before = decoder.decode(bytes.slice(0, block.span.end));
    const after = decoder.decode(bytes.slice(block.span.end));
    onSourceChange(`${before}\n\n${snippet}${after}`);
  }

  function appendBlock(snippet: string) {
    addMenuOpen = false;
    const sep = source.endsWith('\n\n') ? '' : source.endsWith('\n') ? '\n' : '\n\n';
    onSourceChange(`${source}${sep}${snippet}\n`);
  }

  // Reorder two top-level blocks in the .tex file while preserving any outer wrapper (e.g. \begin{singlespace})
  function reorderBlocks(fromId: string, toId: string) {
    if (fromId === toId || blocks.length < 2) return;
    const fromIdx = blocks.findIndex((b) => b.id === fromId);
    const toIdx = blocks.findIndex((b) => b.id === toId);
    if (fromIdx < 0 || toIdx < 0) return;

    const encoder = new TextEncoder();
    const decoder = new TextDecoder();
    const bytes = encoder.encode(source);

    const minStart = Math.min(...blocks.map((b) => b.span.start));
    const maxEnd = Math.max(...blocks.map((b) => b.span.end));

    const ordered = [...blocks];
    const [moved] = ordered.splice(fromIdx, 1);
    ordered.splice(toIdx, 0, moved);

    const prefix = decoder.decode(bytes.slice(0, minStart));
    const suffix = decoder.decode(bytes.slice(maxEnd));
    const middle = ordered
      .map((b) => decoder.decode(bytes.slice(b.span.start, b.span.end)))
      .join('\n\n');
    onSourceChange(`${prefix}${middle}${suffix}`);
  }

  function startBlockDrag(event: PointerEvent, blockId: string) {
    if (event.button !== 0) return;
    event.stopPropagation();
    event.preventDefault();
    draggingBlockId = blockId;

    const onMove = (e: PointerEvent) => {
      const el = document.elementFromPoint(e.clientX, e.clientY);
      const item = el?.closest<HTMLElement>('[data-block-id]');
      const targetId = item?.dataset.blockId ?? null;
      dragOverBlockId = targetId && targetId !== blockId ? targetId : null;
    };

    const onUp = () => {
      window.removeEventListener('pointermove', onMove);
      window.removeEventListener('pointerup', onUp);
      const from = draggingBlockId;
      const to = dragOverBlockId;
      draggingBlockId = null;
      dragOverBlockId = null;
      if (from && to && from !== to) {
        reorderBlocks(from, to);
      }
    };

    window.addEventListener('pointermove', onMove);
    window.addEventListener('pointerup', onUp);
  }

  /**
   * Wrap the currently selected text in `activeTextarea` with prefix/suffix,
   * or insert at cursor position and place the caret cleanly inside.
   */
  function wrapSelection(prefix: string, suffix: string, placeholder = '') {
    if (!draftKind || (draftKind.type !== 'paragraph' && draftKind.type !== 'raw_block')) return;
    const currentText = draftKind.latex;
    const start = activeTextarea?.selectionStart ?? currentText.length;
    const end = activeTextarea?.selectionEnd ?? currentText.length;
    const selected = currentText.slice(start, end);
    const inner = selected.length > 0 ? selected : placeholder;
    const nextText =
      currentText.slice(0, start) + prefix + inner + suffix + currentText.slice(end);
    const selStart = start + prefix.length;
    const selEnd = selStart + inner.length;

    draftKind =
      draftKind.type === 'paragraph'
        ? { type: 'paragraph', latex: nextText }
        : { type: 'raw_block', latex: nextText };

    requestAnimationFrame(() => {
      if (!activeTextarea) return;
      activeTextarea.focus();
      activeTextarea.setSelectionRange(selStart, selEnd);
    });
  }

  function applyColorWrap(spec: string, isHex = false) {
    colorMenuOpen = false;
    if (isHex) {
      const cleanHex = spec.replace(/^#/, '').toUpperCase();
      wrapSelection(`\\textcolor[HTML]{${cleanHex}}{`, '}');
    } else {
      wrapSelection(`\\textcolor{${spec}}{`, '}');
    }
  }

  function updateAutocomplete(textarea: HTMLTextAreaElement) {
    const pos = textarea.selectionStart ?? 0;
    const ctx = getLatexCompletions(textarea.value, pos);
    completionCtx = ctx;
    completionIndex = 0;
  }

  function applyCompletion(item: LatexCompletionItem) {
    if (!completionCtx || !draftKind || (draftKind.type !== 'paragraph' && draftKind.type !== 'raw_block')) {
      return;
    }
    const text = draftKind.latex;
    const cursorPos = activeTextarea?.selectionStart ?? text.length;
    const nextText =
      text.slice(0, completionCtx.triggerStart) + item.insertText + text.slice(cursorPos);
    const nextCaret = completionCtx.triggerStart + item.insertText.length - item.cursorBack;

    draftKind =
      draftKind.type === 'paragraph'
        ? { type: 'paragraph', latex: nextText }
        : { type: 'raw_block', latex: nextText };
    completionCtx = null;

    requestAnimationFrame(() => {
      if (!activeTextarea) return;
      activeTextarea.focus();
      activeTextarea.setSelectionRange(nextCaret, nextCaret);
    });
  }

  function handleTextareaKeydown(event: KeyboardEvent) {
    if (!completionCtx) return;
    const count = completionCtx.items.length;
    if (event.key === 'ArrowDown') {
      event.preventDefault();
      completionIndex = (completionIndex + 1) % count;
    } else if (event.key === 'ArrowUp') {
      event.preventDefault();
      completionIndex = (completionIndex - 1 + count) % count;
    } else if (event.key === 'Enter' || event.key === 'Tab') {
      event.preventDefault();
      applyCompletion(completionCtx.items[completionIndex]);
    } else if (event.key === 'Escape') {
      event.preventDefault();
      completionCtx = null;
    }
  }
</script>

<svelte:window
  onclick={() => {
    if (addMenuOpen) addMenuOpen = false;
    if (colorMenuOpen) colorMenuOpen = false;
  }}
/>

<div class="visual-shell">
  <div class="visual-bar">
    <div class="visual-toggles">
      <button
        type="button"
        class="vbtn"
        class:active={guides.showRuler}
        onclick={() => onGuidesChange({ ...guides, showRuler: !guides.showRuler })}
      >
        <Ruler size={13} />
        <span>{t('visual.ruler')}</span>
      </button>
      <button
        type="button"
        class="vbtn"
        class:active={guides.showGrid}
        onclick={() => onGuidesChange({ ...guides, showGrid: !guides.showGrid })}
      >
        <Grid3x3 size={13} />
        <span>{t('visual.grid')}</span>
      </button>
      <button
        type="button"
        class="vbtn"
        class:active={guides.showMargins}
        onclick={() => onGuidesChange({ ...guides, showMargins: !guides.showMargins })}
      >
        <SquareDashed size={13} />
        <span>{t('visual.margins')}</span>
      </button>
    </div>

    <div class="visual-actions">
      {#if metadata}
        <button type="button" class="vbtn" onclick={onOpenMetadata}>
          <UserSquare2 size={13} />
          <span>{t('metadata.title')}</span>
        </button>
      {/if}

      <div class="dropdown-wrap" role="presentation" onclick={(e) => e.stopPropagation()}>
        <button type="button" class="vbtn primary-vbtn" onclick={() => (addMenuOpen = !addMenuOpen)}>
          <Plus size={13} />
          <span>Add Block</span>
          <ChevronDown size={12} />
        </button>

        {#if addMenuOpen}
          <div class="add-menu" role="menu">
            <button type="button" class="add-item" onclick={() => appendBlock('\\chapter{Judul Bab Baru}')}>
              <Heading1 size={14} /> <span>H1 — Chapter (\chapter)</span>
            </button>
            <button type="button" class="add-item" onclick={() => appendBlock('\\section{Subbab Baru}')}>
              <Heading2 size={14} /> <span>H2 — Section (\section)</span>
            </button>
            <button type="button" class="add-item" onclick={() => appendBlock('\\subsection{Bagian Baru}')}>
              <Heading3 size={14} /> <span>H3 — Subsection (\subsection)</span>
            </button>
            <button type="button" class="add-item" onclick={() => appendBlock('\\subsubsection{Sub-bagian Baru}')}>
              <Heading4 size={14} /> <span>H4 — Subsubsection</span>
            </button>
            <div class="add-sep"></div>
            <button type="button" class="add-item" onclick={() => appendBlock('Tulis paragraf baru di sini.')}>
              <Pilcrow size={14} /> <span>Paragraph</span>
            </button>
            <button type="button" class="add-item" onclick={() => appendBlock('\\begin{itemize}[noitemsep]\n  \\item Poin pertama\n  \\item Poin kedua\n\\end{itemize}')}>
              <List size={14} /> <span>Bulleted List (itemize)</span>
            </button>
            <button type="button" class="add-item" onclick={() => appendBlock('\\begin{enumerate}[noitemsep]\n  \\item Langkah pertama\n  \\item Langkah kedua\n\\end{enumerate}')}>
              <ListOrdered size={14} /> <span>Numbered List (enumerate)</span>
            </button>
            <div class="add-sep"></div>
            <button type="button" class="add-item" onclick={() => appendBlock('\\begin{equation}\n  \\label{eq:baru}\n  E = mc^2\n\\end{equation}')}>
              <Sigma size={14} /> <span>Equation (display math)</span>
            </button>
            <button type="button" class="add-item" onclick={() => appendBlock('\\begin{table}[htbp]\n  \\centering\n  \\caption{Judul Tabel}\n  \\label{tab:baru}\n  \\begin{singlespace}\n  \\begin{tabular}{@{}ll@{}}\n    \\toprule\n    \\textbf{Kolom 1} & \\textbf{Kolom 2} \\\\\n    \\midrule\n    Isi A & Isi B \\\\\n    \\bottomrule\n  \\end{tabular}\n  \\end{singlespace}\n\\end{table}')}>
              <TableIcon size={14} /> <span>Table (booktabs)</span>
            </button>
            <button type="button" class="add-item" onclick={() => appendBlock('\\begin{figure}[htbp]\n  \\centering\n  \\includegraphics[width=0.75\\textwidth]{figures/gambar.png}\n  \\caption{Keterangan gambar}\n  \\label{fig:baru}\n\\end{figure}')}>
              <ImageIcon size={14} /> <span>Figure (\includegraphics)</span>
            </button>
          </div>
        {/if}
      </div>
    </div>
  </div>

  <div class="visual-scroll">
    <div
      class="a4-sheet"
      class:with-ruler={guides.showRuler}
      class:with-grid={guides.showGrid}
      style="--m-top: {formatProfile.margin_top_cm * 12}px; --m-left: {formatProfile.margin_left_cm * 12}px; --m-bottom: {formatProfile.margin_bottom_cm * 12}px; --m-right: {formatProfile.margin_right_cm * 12}px; --line-spacing: {formatProfile.line_spacing}; --par-indent: {formatProfile.paragraph_indent_cm}cm;"
    >
      {#if guides.showRuler}
        <div class="ruler-top" aria-hidden="true">
          {#each cmMarksTop as cm (cm)}
            <span class="tick">{cm}</span>
          {/each}
        </div>
        <div class="ruler-left" aria-hidden="true">
          {#each cmMarksLeft as cm (cm)}
            <span class="tick-v">{cm}</span>
          {/each}
        </div>
      {/if}

      {#if guides.showMargins}
        <div class="margin-overlay" aria-hidden="true">
          <span class="margin-badge">
            {formatProfile.margin_top_cm} / {formatProfile.margin_left_cm} / {formatProfile.margin_bottom_cm} / {formatProfile.margin_right_cm} cm
          </span>
        </div>
      {/if}

      <div class="blocks-flow">
        {#each blocks as block (block.id)}
          {@const isEditing = editingId === block.id}
          <div
            class="block-item"
            class:editing={isEditing}
            class:dragging={draggingBlockId === block.id}
            class:drag-over={dragOverBlockId === block.id}
            data-block-id={block.id}
          >
            {#if !isEditing}
              <button
                type="button"
                class="drag-handle"
                onpointerdown={(e) => startBlockDrag(e, block.id)}
                title="Drag to reorder block"
                aria-label="Drag to reorder block"
              >
                <GripVertical size={14} />
              </button>
            {/if}

            <div class="block-main">
              {#if isEditing && draftKind}
                <!-- INLINE BLOCK EDITOR -->
                <div class="block-editor">
                  {#if draftKind.type === 'heading'}
                    <div class="editor-row">
                      <select
                        value={draftKind.level}
                        onchange={(e) => {
                          if (draftKind?.type === 'heading') {
                            draftKind = { ...draftKind, level: Number(e.currentTarget.value) };
                          }
                        }}
                      >
                        <option value={0}>H1 — \chapter</option>
                        <option value={1}>H2 — \section</option>
                        <option value={2}>H3 — \subsection</option>
                        <option value={3}>H4 — \subsubsection</option>
                      </select>
                      <input
                        type="text"
                        class="title-input"
                        value={draftKind.title}
                        oninput={(e) => {
                          if (draftKind?.type === 'heading') {
                            draftKind = { ...draftKind, title: e.currentTarget.value };
                          }
                        }}
                      />
                    </div>
                    <input
                      type="text"
                      class="mono-input"
                      placeholder="label (optional, e.g. sec:bab1-intro)"
                      value={draftKind.label ?? ''}
                      oninput={(e) => {
                        if (draftKind?.type === 'heading') {
                          draftKind = { ...draftKind, label: e.currentTarget.value || null };
                        }
                      }}
                    />
                  {:else if draftKind.type === 'paragraph'}
                    <div class="inline-fmt-bar">
                      <button type="button" class="fmt-btn" onclick={() => wrapSelection('\\textbf{', '}')} title="Bold (\textbf)">
                        <Bold size={13} />
                      </button>
                      <button type="button" class="fmt-btn" onclick={() => wrapSelection('\\textit{', '}')} title="Italic (\textit)">
                        <Italic size={13} />
                      </button>
                      <button type="button" class="fmt-btn" onclick={() => wrapSelection('\\underline{', '}')} title="Underline (\underline)">
                        <Underline size={13} />
                      </button>
                      <button type="button" class="fmt-btn" onclick={() => wrapSelection('\\emph{', '}')} title="Emphasis (\emph)">
                        em
                      </button>
                      <button type="button" class="fmt-btn" onclick={() => wrapSelection('\\texttt{', '}')} title="Monospace (\texttt)">
                        <Code size={13} />
                      </button>
                      <button type="button" class="fmt-btn" onclick={() => wrapSelection('\\textsc{', '}')} title="Small Caps (\textsc)">
                        Sc
                      </button>
                      <button type="button" class="fmt-btn" onclick={() => wrapSelection('\\textsf{', '}')} title="Sans-Serif (\textsf)">
                        Sans
                      </button>
                      <button type="button" class="fmt-btn" onclick={() => wrapSelection('\\textsuperscript{', '}')} title="Superscript">
                        <Superscript size={13} />
                      </button>
                      <button type="button" class="fmt-btn" onclick={() => wrapSelection('\\textsubscript{', '}')} title="Subscript">
                        <Subscript size={13} />
                      </button>

                      <span class="fmt-sep"></span>

                      <select
                        class="size-select"
                        aria-label="Font size"
                        onchange={(e) => {
                          const v = e.currentTarget.value;
                          if (v) wrapSelection(`{\\${v} `, '}');
                          e.currentTarget.value = '';
                        }}
                      >
                        <option value="">Size</option>
                        <option value="tiny">Tiny</option>
                        <option value="small">Small</option>
                        <option value="normalsize">Normal</option>
                        <option value="large">Large</option>
                        <option value="Large">Larger</option>
                        <option value="huge">Huge</option>
                      </select>

                      <div class="dropdown-wrap" role="presentation" onclick={(e) => e.stopPropagation()}>
                        <button
                          type="button"
                          class="fmt-btn color-trigger"
                          onclick={() => (colorMenuOpen = !colorMenuOpen)}
                          title="Text Color (\textcolor)"
                        >
                          <Palette size={13} />
                          <span class="mini-swatch" style="background-color: {customColorHex}"></span>
                        </button>
                        {#if colorMenuOpen}
                          <div class="color-popover">
                            <div class="color-grid">
                              {#each quickColorEntries as [name, hex] (name)}
                                <button
                                  type="button"
                                  class="color-opt"
                                  onclick={() => applyColorWrap(name, false)}
                                  title="{name} ({hex})"
                                >
                                  <span class="swatch-sq" style="background-color: {hex}"></span>
                                  <span>{name}</span>
                                </button>
                              {/each}
                            </div>
                            <div class="custom-hex-row">
                              <input type="color" bind:value={customColorHex} />
                              <span class="hex-txt">{customColorHex.toUpperCase()}</span>
                              <button
                                type="button"
                                class="fmt-btn"
                                onclick={() => applyColorWrap(customColorHex, true)}
                              >
                                Apply HEX
                              </button>
                            </div>
                          </div>
                        {/if}
                      </div>

                      <span class="fmt-sep"></span>

                      <button type="button" class="fmt-btn" onclick={() => wrapSelection('$', '$', 'x')} title="Inline Math ($...$)">
                        <Sigma size={13} />
                      </button>
                      <button type="button" class="fmt-btn" onclick={() => wrapSelection('\\cite{', '}')} title="Citation (\cite)">
                        \cite
                      </button>
                      <button type="button" class="fmt-btn" onclick={() => wrapSelection('\\ref{', '}')} title="Cross-reference (\ref)">
                        \ref
                      </button>
                      <button type="button" class="fmt-btn" onclick={() => wrapSelection('\\footnote{', '}')} title="Footnote (\footnote)">
                        fn
                      </button>
                    </div>

                    <div class="ac-anchor">
                      <textarea
                        bind:this={activeTextarea}
                        rows={4}
                        class="block-textarea"
                        value={draftKind.latex}
                        oninput={(e) => {
                          if (draftKind?.type === 'paragraph') {
                            draftKind = { type: 'paragraph', latex: e.currentTarget.value };
                          }
                          updateAutocomplete(e.currentTarget);
                        }}
                        onkeydown={handleTextareaKeydown}
                      ></textarea>
                      {#if completionCtx}
                        <LatexAutocomplete
                          items={completionCtx.items}
                          selectedIndex={completionIndex}
                          onSelect={applyCompletion}
                          onHover={(idx) => (completionIndex = idx)}
                        />
                      {/if}
                    </div>
                  {:else if draftKind.type === 'list'}
                    <div class="list-edit">
                      {#each draftKind.items as item, idx (idx)}
                        <div class="list-edit-row">
                          <span class="list-idx">{draftKind.ordered ? `${idx + 1}.` : '•'}</span>
                          <input
                            type="text"
                            value={item}
                            oninput={(e) => {
                              if (draftKind?.type === 'list') {
                                const next = [...draftKind.items];
                                next[idx] = e.currentTarget.value;
                                draftKind = { ...draftKind, items: next };
                              }
                            }}
                          />
                          <button
                            type="button"
                            class="icon-del"
                            onclick={() => {
                              if (draftKind?.type === 'list') {
                                draftKind = {
                                  ...draftKind,
                                  items: draftKind.items.filter((_, i) => i !== idx),
                                };
                              }
                            }}
                          >
                            <Trash2 size={13} />
                          </button>
                        </div>
                      {/each}
                      <button
                        type="button"
                        class="vbtn"
                        onclick={() => {
                          if (draftKind?.type === 'list') {
                            draftKind = { ...draftKind, items: [...draftKind.items, ''] };
                          }
                        }}
                      >
                        <Plus size={12} /> {t('visual.addItem')}
                      </button>
                    </div>
                  {:else if draftKind.type === 'display_math'}
                    <div class="math-editor">
                      <label class="field-lbl" for="math-src">{t('visual.mathTitle')}</label>
                      <textarea
                        id="math-src"
                        rows={3}
                        class="block-textarea mono"
                        value={draftKind.latex}
                        oninput={(e) => {
                          if (draftKind?.type === 'display_math') {
                            draftKind = { ...draftKind, latex: e.currentTarget.value };
                          }
                        }}
                      ></textarea>
                      <div class="math-live-preview">
                        <!-- eslint-disable-next-line svelte/no-at-html-tags -->
                        {@html renderKatex(draftKind.latex, true)}
                      </div>
                    </div>
                  {:else if draftKind.type === 'table'}
                    <div class="table-editor">
                      <input
                        type="text"
                        class="title-input"
                        placeholder={t('visual.figureCaption')}
                        value={draftKind.caption}
                        oninput={(e) => {
                          if (draftKind?.type === 'table') {
                            draftKind = { ...draftKind, caption: e.currentTarget.value };
                          }
                        }}
                      />
                      <table class="edit-grid-table">
                        <thead>
                          <tr>
                            {#each draftKind.headers as h, ci (ci)}
                              <th>
                                <input
                                  type="text"
                                  value={h}
                                  oninput={(e) => {
                                    if (draftKind?.type === 'table') {
                                      const headers = [...draftKind.headers];
                                      headers[ci] = e.currentTarget.value;
                                      draftKind = { ...draftKind, headers };
                                    }
                                  }}
                                />
                              </th>
                            {/each}
                          </tr>
                        </thead>
                        <tbody>
                          {#each draftKind.rows as row, ri (ri)}
                            <tr>
                              {#each row as cell, ci (ci)}
                                <td>
                                  <input
                                    type="text"
                                    value={cell}
                                    oninput={(e) => {
                                      if (draftKind?.type === 'table') {
                                        const rows = draftKind.rows.map((r) => [...r]);
                                        rows[ri][ci] = e.currentTarget.value;
                                        draftKind = { ...draftKind, rows };
                                      }
                                    }}
                                  />
                                </td>
                              {/each}
                            </tr>
                          {/each}
                        </tbody>
                      </table>
                      <div class="table-edit-actions">
                        <button
                          type="button"
                          class="vbtn"
                          onclick={() => {
                            if (draftKind?.type === 'table') {
                              draftKind = {
                                ...draftKind,
                                rows: [...draftKind.rows, draftKind.headers.map(() => '')],
                              };
                            }
                          }}
                        >
                          <Plus size={12} /> {t('visual.addRow')}
                        </button>
                        <button
                          type="button"
                          class="vbtn"
                          onclick={() => {
                            if (draftKind?.type === 'table') {
                              draftKind = {
                                ...draftKind,
                                headers: [...draftKind.headers, 'Kolom'],
                                rows: draftKind.rows.map((r) => [...r, '']),
                              };
                            }
                          }}
                        >
                          <Plus size={12} /> {t('visual.addCol')}
                        </button>
                      </div>
                    </div>
                  {:else if draftKind.type === 'figure'}
                    <div class="editor-col">
                      <input
                        type="text"
                        class="mono-input"
                        value={draftKind.image_path}
                        oninput={(e) => {
                          if (draftKind?.type === 'figure') {
                            draftKind = { ...draftKind, image_path: e.currentTarget.value };
                          }
                        }}
                      />
                      <input
                        type="text"
                        class="title-input"
                        placeholder={t('visual.figureCaption')}
                        value={draftKind.caption}
                        oninput={(e) => {
                          if (draftKind?.type === 'figure') {
                            draftKind = { ...draftKind, caption: e.currentTarget.value };
                          }
                        }}
                      />
                    </div>
                  {:else if draftKind.type === 'raw_block'}
                    <div class="raw-edit-head">
                      <Code2 size={12} />
                      <span>{t('visual.rawBlock')} · Line {block.line}</span>
                    </div>
                    <div class="ac-anchor">
                      <textarea
                        bind:this={activeTextarea}
                        rows={Math.min(14, Math.max(3, draftKind.latex.split('\n').length + 1))}
                        class="block-textarea mono"
                        value={draftKind.latex}
                        oninput={(e) => {
                          if (draftKind?.type === 'raw_block') {
                            draftKind = { type: 'raw_block', latex: e.currentTarget.value };
                          }
                          updateAutocomplete(e.currentTarget);
                        }}
                        onkeydown={handleTextareaKeydown}
                      ></textarea>
                      {#if completionCtx}
                        <LatexAutocomplete
                          items={completionCtx.items}
                          selectedIndex={completionIndex}
                          onSelect={applyCompletion}
                          onHover={(idx) => (completionIndex = idx)}
                        />
                      {/if}
                    </div>
                  {/if}

                  <div class="editor-footer">
                    <button type="button" class="btn-primary sm" onclick={() => commitEdit(block)}>
                      <Check size={13} /> {t('visual.editDone')}
                    </button>
                    <button type="button" class="btn-secondary sm" onclick={cancelEdit}>
                      <X size={13} /> {t('visual.editCancel')}
                    </button>
                  </div>
                </div>
              {:else if block.kind.type === 'raw_block'}
                {@const preview = renderRawBlockPreview(block.kind.latex, metadata, figureUrls)}
                {#if !preview.isHiddenCommand}
                  <div
                    class="block-display"
                    class:is-comment={preview.kind === 'comment'}
                    class:is-titlepage={preview.kind === 'titlepage'}
                    role="button"
                    tabindex="0"
                    onclick={() => startEdit(block)}
                    onkeydown={(e) => {
                      if (e.key === 'Enter') startEdit(block);
                    }}
                  >
                    {#if preview.kind === 'comment'}
                      <div class="vm-comment">{preview.html}</div>
                    {:else if preview.kind === 'titlepage'}
                      <div class="vm-titlepage">
                        <!-- eslint-disable-next-line svelte/no-at-html-tags -->
                        {@html preview.html}
                      </div>
                    {:else}
                      <!-- eslint-disable-next-line svelte/no-at-html-tags -->
                      <div class="vm-rich-preview">{@html preview.html}</div>
                    {/if}
                  </div>
                {/if}
              {:else if block.kind.type === 'heading' || block.kind.type === 'paragraph' || block.kind.type === 'list'}
                <!-- TYPE STRAIGHT INTO THE PAGE WITH TIPTAP / PROSEMIRROR (#44, #48, #49, #52) -->
                <TipTapInlineBlock
                  {locale}
                  {block}
                  {metadata}
                  {chapterFolder}
                  {inputRulesEnabled}
                  onApplySpanEdit={(b, nextKind) => void commitInlineSpanEdit(b, nextKind)}
                  onInsertAtCursor={insertSnippetAfterBlock}
                />
              {:else}
                <!-- RENDERED VISUAL BLOCK (Equation, Table, Figure -> click to open popup) -->
                <div
                  class="block-display"
                  role="button"
                  tabindex="0"
                  onclick={() => startEdit(block)}
                  onkeydown={(e) => {
                    if (e.key === 'Enter') startEdit(block);
                  }}
                >
                  {#if block.kind.type === 'display_math'}
                    <div class="vm-math-block">
                      <!-- eslint-disable-next-line svelte/no-at-html-tags -->
                      {@html renderKatex(block.kind.latex, true)}
                    </div>
                  {:else if block.kind.type === 'table'}
                    <figure class="vm-table-wrap">
                      {#if block.kind.caption}
                        <figcaption class="vm-caption">{block.kind.caption}</figcaption>
                      {/if}
                      <table class="vm-table">
                        <thead>
                          <tr>
                            {#each block.kind.headers as h, ci (ci)}
                              <!-- eslint-disable-next-line svelte/no-at-html-tags -->
                              <th>{@html renderInlineTexToHtml(h, metadata)}</th>
                            {/each}
                          </tr>
                        </thead>
                        <tbody>
                          {#each block.kind.rows as row, ri (ri)}
                            <tr>
                              {#each row as cell, ci (ci)}
                                <!-- eslint-disable-next-line svelte/no-at-html-tags -->
                                <td>{@html renderInlineTexToHtml(cell, metadata)}</td>
                              {/each}
                            </tr>
                          {/each}
                        </tbody>
                      </table>
                    </figure>
                  {:else if block.kind.type === 'figure'}
                    <figure class="vm-figure">
                      {#if figureUrls[block.kind.image_path]}
                        <img src={figureUrls[block.kind.image_path]} alt={block.kind.caption} />
                      {:else}
                        <div class="vm-fig-placeholder">
                          <ImageIcon size={24} />
                          <span>{block.kind.image_path}</span>
                        </div>
                      {/if}
                      {#if block.kind.caption}
                        <figcaption class="vm-caption">{block.kind.caption}</figcaption>
                      {/if}
                    </figure>
                  {/if}
                </div>
              {/if}
            </div>
          </div>
        {/each}
      </div>
    </div>
  </div>
</div>

<style>
  .visual-shell {
    flex: 1;
    display: flex;
    flex-direction: column;
    min-height: 0;
    background-color: var(--color-page-subtle);
  }

  .visual-bar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
    padding: 0.35rem var(--space-4);
    background-color: var(--color-page-subtle);
    border-bottom: 1px solid var(--color-border);
    flex-shrink: 0;
    flex-wrap: wrap;
  }

  .visual-toggles,
  .visual-actions {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .dropdown-wrap {
    position: relative;
  }

  .vbtn {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    padding: 0.25rem 0.55rem;
    border: 1px solid var(--color-border);
    background-color: var(--color-page);
    color: var(--color-text);
    font-size: var(--text-xs);
    font-weight: 500;
    transition: opacity var(--duration-hover) var(--ease-out);
  }

  .vbtn:hover {
    opacity: 0.85;
  }

  .vbtn.active,
  .primary-vbtn {
    background-color: var(--color-outer);
    border-color: var(--color-outer);
    color: var(--color-tab-mint);
  }

  .add-menu {
    position: absolute;
    right: 0;
    top: calc(100% + 4px);
    min-width: 230px;
    padding: 4px 0;
    background-color: var(--color-outer);
    border: 1px solid var(--color-outer-border);
    box-shadow: var(--shadow-paper);
    z-index: var(--z-modal);
  }

  .add-item {
    width: 100%;
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 0.4rem 0.75rem;
    background: transparent;
    border: none;
    color: var(--color-text-on-dark);
    font-size: var(--text-xs);
    text-align: left;
  }

  .add-item:hover {
    background-color: var(--color-outer-elevated);
    color: var(--color-tab-mint);
  }

  .add-sep {
    height: 1px;
    margin: 4px 0;
    background-color: var(--color-outer-border);
  }

  .visual-scroll {
    flex: 1;
    overflow: auto;
    padding: var(--space-4);
  }

  .a4-sheet {
    position: relative;
    max-width: 720px;
    min-height: 880px;
    margin: 0 auto;
    padding: var(--m-top) var(--m-right) var(--m-bottom) var(--m-left);
    background-color: #ffffff;
    color: var(--color-text);
    border: 1px solid var(--color-border);
    box-shadow: var(--shadow-card);
    font-family: Georgia, 'Times New Roman', serif;
  }

  .a4-sheet.with-ruler {
    padding-top: calc(var(--m-top) + 20px);
    padding-left: calc(var(--m-left) + 22px);
  }

  .a4-sheet.with-grid {
    background-image:
      linear-gradient(to right, rgba(45, 45, 45, 0.07) 1px, transparent 1px),
      linear-gradient(to bottom, rgba(45, 45, 45, 0.07) 1px, transparent 1px);
    background-size: 24px 24px;
  }

  .ruler-top {
    position: absolute;
    top: 0;
    left: 22px;
    right: 0;
    height: 18px;
    display: flex;
    background-color: var(--color-page-subtle);
    border-bottom: 1px solid var(--color-border);
    font-family: var(--font-mono);
    font-size: 0.6rem;
    color: var(--color-text-muted);
    overflow: hidden;
    z-index: 3;
  }

  .ruler-top .tick {
    width: 33px;
    flex-shrink: 0;
    border-left: 1px solid var(--color-border);
    padding-left: 3px;
    line-height: 17px;
  }

  .ruler-left {
    position: absolute;
    top: 18px;
    left: 0;
    bottom: 0;
    width: 22px;
    display: flex;
    flex-direction: column;
    background-color: var(--color-page-subtle);
    border-right: 1px solid var(--color-border);
    font-family: var(--font-mono);
    font-size: 0.6rem;
    color: var(--color-text-muted);
    overflow: hidden;
    z-index: 2;
  }

  .ruler-left .tick-v {
    height: 33px;
    flex-shrink: 0;
    border-top: 1px solid var(--color-border);
    padding: 2px 0 0 3px;
  }

  .margin-overlay {
    position: absolute;
    inset: var(--m-top) var(--m-right) var(--m-bottom) var(--m-left);
    border: 1.5px dashed var(--color-tab-lavender);
    pointer-events: none;
    z-index: 1;
  }

  .margin-badge {
    position: absolute;
    top: 4px;
    right: 6px;
    font-family: var(--font-mono);
    font-size: 0.62rem;
    color: var(--color-text-muted);
    background-color: #ffffff;
    padding: 1px 5px;
    border: 1px solid var(--color-border);
  }

  .blocks-flow {
    position: relative;
    z-index: 2;
    display: flex;
    flex-direction: column;
    gap: 0.55rem;
  }

  .block-item {
    position: relative;
    display: flex;
    align-items: flex-start;
  }

  .block-item.dragging {
    opacity: 0.4;
  }

  .block-item.drag-over {
    border-top: 3px solid var(--color-tab-mint);
  }

  .drag-handle {
    position: absolute;
    left: -22px;
    top: 5px;
    padding: 2px;
    background: transparent;
    border: none;
    color: var(--color-text-muted);
    opacity: 0;
    cursor: grab;
    touch-action: none;
    transition: opacity var(--duration-hover) var(--ease-out);
  }

  .block-item:hover .drag-handle {
    opacity: 0.7;
  }

  .drag-handle:hover {
    opacity: 1;
    color: var(--color-text);
  }

  .block-main {
    flex: 1;
    min-width: 0;
  }

  .block-display {
    padding: 0.25rem 0.45rem;
    border: 1px solid transparent;
    cursor: text;
    transition: opacity var(--duration-hover) var(--ease-out);
  }

  .block-display:hover {
    border-color: var(--color-tab-mint);
    background-color: rgba(152, 212, 187, 0.09);
  }

  .vm-math-block {
    padding: var(--space-3);
    text-align: center;
    overflow-x: auto;
  }

  .vm-titlepage {
    min-height: 740px;
    display: flex;
    flex-direction: column;
    align-items: center;
    text-align: center;
    padding: var(--space-4) var(--space-3);
  }

  :global(.vm-cover-xl) {
    font-size: 1.32rem;
    font-weight: 700;
    line-height: 1.45;
    max-width: 90%;
  }

  :global(.vm-cover-lg) {
    font-size: 1.08rem;
    font-weight: 700;
    line-height: 1.4;
  }

  :global(.vm-cover-md),
  :global(.vm-cover-line) {
    font-size: 0.96rem;
    line-height: 1.5;
  }

  :global(.vm-cover-bold) {
    font-size: 0.98rem;
    font-weight: 700;
    line-height: 1.55;
  }

  :global(.vm-cover-vfill) {
    flex: 1;
    min-height: 48px;
  }

  :global(.vm-cover-vspace) {
    height: 22px;
  }

  :global(.vm-cover-logo img) {
    max-width: 110px;
    max-height: 110px;
    margin: 12px 0;
  }

  :global(.vm-cover-logo-ph) {
    padding: 8px 14px;
    border: 1px dashed var(--color-border);
    font-family: var(--font-mono);
    font-size: 0.72rem;
    color: var(--color-text-muted);
  }

  :global(.vm-centered-block) {
    text-align: center;
    margin: 0.5rem 0;
  }

  :global(.vm-signature-table) {
    width: 100%;
    margin-top: 1.5rem;
    border-collapse: collapse;
    font-size: 0.95rem;
  }

  :global(.vm-signature-table td) {
    width: 50%;
    padding: 0.35rem 0.5rem;
    vertical-align: top;
  }

  :global(.vm-signature-table tr:first-child td) {
    padding-bottom: 3.5rem;
  }

  :global(.vm-auto-box) {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 4px;
    padding: var(--space-5);
    border: 1px dashed var(--color-border);
    background-color: var(--color-page);
    text-align: center;
  }

  :global(.vm-auto-box span) {
    font-family: var(--font-accent);
    font-size: var(--text-xs);
    color: var(--color-text-muted);
  }

  .vm-comment {
    font-family: var(--font-mono);
    font-size: 0.72rem;
    color: var(--color-text-muted);
    opacity: 0.65;
  }

  .vm-table-wrap,
  .vm-figure {
    margin: 0.4rem 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--space-2);
  }

  .vm-figure img {
    max-width: 100%;
    max-height: 280px;
  }

  .vm-fig-placeholder {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    padding: var(--space-4);
    border: 1px dashed var(--color-border);
    color: var(--color-text-muted);
    font-family: var(--font-mono);
    font-size: var(--text-xs);
  }

  .vm-caption {
    font-size: 0.88rem;
    font-weight: 600;
    text-align: center;
  }

  .vm-table {
    width: 100%;
    border-collapse: collapse;
    font-size: 0.88rem;
  }

  .vm-table th {
    border-top: 2px solid var(--color-text);
    border-bottom: 1px solid var(--color-text);
    padding: 0.4rem 0.55rem;
    text-align: left;
  }

  .vm-table td {
    padding: 0.35rem 0.55rem;
    border-bottom: 1px solid var(--color-border);
  }

  .vm-table tbody tr:last-child td {
    border-bottom: 2px solid var(--color-text);
  }

  :global(.vm-smallcaps) {
    font-variant: small-caps;
  }

  :global(.vm-sans) {
    font-family: var(--font-accent);
  }

  :global(.vm-serif) {
    font-family: Georgia, 'Times New Roman', serif;
  }

  :global(.vm-color-swatch) {
    display: inline-block;
    width: 10px;
    height: 10px;
    margin-right: 4px;
    border: 1px solid rgba(26, 26, 26, 0.35);
    vertical-align: middle;
  }

  :global(.vm-chip) {
    display: inline-block;
    padding: 0 4px;
    font-family: var(--font-mono);
    font-size: 0.76em;
    border: 1px solid var(--color-border);
  }

  :global(.vm-chip-cite) {
    background-color: var(--color-tab-mint);
  }

  :global(.vm-chip-ref) {
    background-color: var(--color-tab-lavender);
  }

  :global(.vm-footnote) {
    display: inline-block;
    padding: 0 4px;
    font-family: var(--font-mono);
    font-size: 0.65em;
    vertical-align: super;
    background-color: var(--color-tab-cream);
    border: 1px solid var(--color-border);
  }

  :global(.vm-code) {
    font-family: var(--font-mono);
    font-size: 0.85em;
    background-color: var(--color-page-subtle);
    padding: 1px 4px;
  }

  .block-editor {
    padding: var(--space-3);
    border: 1.5px solid var(--color-outer);
    background-color: var(--color-page);
    font-family: var(--font-accent);
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }

  .ac-anchor {
    position: relative;
  }

  .raw-edit-head {
    display: flex;
    align-items: center;
    gap: 5px;
    font-size: var(--text-xs);
    font-weight: 600;
    color: var(--color-text-muted);
  }

  .editor-row {
    display: flex;
    gap: var(--space-2);
  }

  .editor-col {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }

  .title-input,
  .mono-input,
  .block-textarea {
    width: 100%;
    padding: 0.45rem 0.6rem;
    border: 1px solid var(--color-border);
    background-color: #ffffff;
    font-size: var(--text-sm);
  }

  .mono-input,
  .block-textarea.mono {
    font-family: var(--font-mono);
    font-size: var(--text-xs);
  }

  .inline-fmt-bar {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 4px;
  }

  .table-edit-actions,
  .editor-footer {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .fmt-btn {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    padding: 0.24rem 0.45rem;
    border: 1px solid var(--color-border);
    background-color: #ffffff;
    font-family: var(--font-mono);
    font-size: 0.72rem;
  }

  .fmt-btn:hover {
    background-color: var(--color-page-subtle);
  }

  .fmt-sep {
    width: 1px;
    height: 16px;
    background-color: var(--color-border);
    margin: 0 2px;
  }

  .size-select {
    padding: 0.2rem 0.35rem;
    border: 1px solid var(--color-border);
    background-color: #ffffff;
    font-size: 0.72rem;
  }

  .mini-swatch {
    width: 10px;
    height: 10px;
    border: 1px solid rgba(26, 26, 26, 0.35);
  }

  .color-popover {
    position: absolute;
    top: calc(100% + 4px);
    left: 0;
    width: 248px;
    padding: var(--space-2);
    background-color: var(--color-page);
    border: 1px solid var(--color-border);
    box-shadow: var(--shadow-paper);
    z-index: var(--z-modal);
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }

  .color-grid {
    display: grid;
    grid-template-columns: repeat(2, 1fr);
    gap: 4px;
  }

  .color-opt {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 0.22rem 0.4rem;
    background: #ffffff;
    border: 1px solid var(--color-border);
    font-family: var(--font-mono);
    font-size: 0.7rem;
    text-align: left;
  }

  .color-opt:hover {
    border-color: var(--color-outer);
  }

  .swatch-sq {
    width: 12px;
    height: 12px;
    border: 1px solid rgba(26, 26, 26, 0.35);
    flex-shrink: 0;
  }

  .custom-hex-row {
    display: flex;
    align-items: center;
    gap: 6px;
    padding-top: 6px;
    border-top: 1px solid var(--color-border);
  }

  .hex-txt {
    font-family: var(--font-mono);
    font-size: 0.7rem;
    flex: 1;
  }

  .list-edit {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .list-edit-row {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .list-edit-row input {
    flex: 1;
    padding: 0.35rem 0.5rem;
    border: 1px solid var(--color-border);
    background-color: #ffffff;
    font-size: var(--text-sm);
  }

  .icon-del {
    background: transparent;
    border: none;
    color: var(--color-error);
    padding: 0.25rem;
  }

  .math-live-preview {
    padding: var(--space-2);
    background-color: #ffffff;
    border: 1px solid var(--color-border);
    text-align: center;
  }

  .edit-grid-table {
    width: 100%;
    border-collapse: collapse;
  }

  .edit-grid-table th,
  .edit-grid-table td {
    padding: 2px;
  }

  .edit-grid-table input {
    width: 100%;
    padding: 0.3rem 0.4rem;
    border: 1px solid var(--color-border);
    background-color: #ffffff;
    font-size: var(--text-xs);
  }

  .btn-primary.sm,
  .btn-secondary.sm {
    padding: 0.3rem 0.65rem;
    font-size: var(--text-xs);
  }
</style>

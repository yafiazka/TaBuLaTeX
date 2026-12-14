<script lang="ts">
  import type { Locale, MessageKey } from '../i18n';
  import { translate } from '../i18n';
  import type { SectionFile, TabColor } from '../types';

  interface Props {
    locale: Locale;
    sections: SectionFile[];
    activeId: string | null;
    onSelect: (section: SectionFile) => void;
    onReorder: (fromRelative: string, toRelative: string) => void;
  }

  let { locale, sections, activeId, onSelect, onReorder }: Props = $props();

  let draggingRel = $state<string | null>(null);
  let hoverTargetRel = $state<string | null>(null);
  let didDrag = false;

  const t = (key: MessageKey) => translate(locale, key);

  function colorVar(color: TabColor): string {
    switch (color) {
      case 'mint':
        return 'var(--color-tab-mint)';
      case 'lavender':
        return 'var(--color-tab-lavender)';
      case 'pink':
        return 'var(--color-tab-pink)';
      case 'sky':
        return 'var(--color-tab-sky)';
      case 'cream':
        return 'var(--color-tab-cream)';
    }
  }

  function startPointerDrag(event: PointerEvent, section: SectionFile) {
    if (event.button !== 0 || section.is_main) return;
    const startX = event.clientX;
    const startY = event.clientY;
    didDrag = false;

    const onMove = (e: PointerEvent) => {
      const dist = Math.hypot(e.clientX - startX, e.clientY - startY);
      if (!didDrag && dist > 6) {
        didDrag = true;
        draggingRel = section.relative_path;
      }
      if (!didDrag) return;

      const el = document.elementFromPoint(e.clientX, e.clientY);
      const tabBtn = el?.closest<HTMLElement>('[data-section-rel]');
      const rel = tabBtn?.dataset.sectionRel ?? null;
      hoverTargetRel = rel && rel !== section.relative_path ? rel : null;
    };

    const onUp = () => {
      window.removeEventListener('pointermove', onMove);
      window.removeEventListener('pointerup', onUp);
      const from = draggingRel;
      const to = hoverTargetRel;
      draggingRel = null;
      hoverTargetRel = null;
      if (didDrag && from && to && from !== to) {
        onReorder(from, to);
      }
      // Reset didDrag after click event cycle
      setTimeout(() => {
        didDrag = false;
      }, 0);
    };

    window.addEventListener('pointermove', onMove);
    window.addEventListener('pointerup', onUp);
  }
</script>

<nav class="tab-rail" class:is-dragging={draggingRel !== null} aria-label="Section Files">
  {#if sections.length === 0}
    <div class="tab-empty">{t('tabs.empty')}</div>
  {:else}
    {#each sections as section (section.id)}
      <button
        type="button"
        class="notebook-tab"
        class:active={section.id === activeId}
        class:dragging={draggingRel === section.relative_path}
        class:drag-over={hoverTargetRel === section.relative_path}
        data-section-rel={section.relative_path}
        style="--tab-bg: {colorVar(section.color)}"
        onpointerdown={(e) => startPointerDrag(e, section)}
        onclick={() => {
          if (!didDrag) onSelect(section);
        }}
        title="{section.title} ({section.relative_path}) — Drag to reorder"
        aria-current={section.id === activeId ? 'page' : undefined}
      >
        <span class="tab-label">{section.title}</span>
      </button>
    {/each}
  {/if}
</nav>

<style>
  .tab-rail {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 5px;
    padding: var(--space-3) 0;
    width: 44px;
    flex-shrink: 0;
    overflow-y: auto;
    overflow-x: hidden;
    scrollbar-width: thin;
    user-select: none;
  }

  .tab-rail.is-dragging {
    cursor: grabbing;
  }

  .tab-empty {
    writing-mode: vertical-rl;
    font-family: var(--font-accent);
    font-size: var(--text-xs);
    color: var(--color-text-on-dark-muted);
    padding: var(--space-3) var(--space-2);
    opacity: 0.7;
  }

  .notebook-tab {
    position: relative;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: flex-start;
    flex-shrink: 0;
    width: 36px;
    min-height: 76px;
    max-height: 138px;
    padding: 0.55rem 0.3rem;
    border: none;
    border-radius: 0 var(--radius-sm) var(--radius-sm) 0;
    background-color: var(--tab-bg);
    color: var(--color-text);
    box-shadow: var(--shadow-tab);
    opacity: 0.85;
    transform: translateX(-4px);
    cursor: grab;
    touch-action: none;
    transition: transform var(--duration-hover) var(--ease-out),
      opacity var(--duration-hover) var(--ease-out);
  }

  .notebook-tab:hover {
    opacity: 0.96;
    transform: translateX(0);
  }

  .notebook-tab.active {
    opacity: 1;
    transform: translateX(2px);
    z-index: 2;
  }

  .notebook-tab.dragging {
    opacity: 0.45;
    cursor: grabbing;
    transform: translateX(4px) scale(0.96);
  }

  .notebook-tab.drag-over {
    outline: 2px solid var(--color-page);
    transform: translateX(5px);
  }

  .tab-label {
    display: block;
    writing-mode: vertical-rl;
    text-orientation: mixed;
    font-family: var(--font-accent);
    font-size: clamp(0.68rem, 0.85vw, 0.78rem);
    font-weight: 600;
    letter-spacing: 0.02em;
    max-height: 118px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    text-align: left;
    pointer-events: none;
  }

  @media (max-width: 768px) {
    .tab-rail {
      flex-direction: row;
      align-items: flex-end;
      width: 100%;
      padding: var(--space-2) var(--space-3) 0;
      overflow-x: auto;
      overflow-y: hidden;
    }

    .tab-empty {
      writing-mode: horizontal-tb;
      padding: var(--space-2);
    }

    .notebook-tab {
      width: auto;
      min-height: 32px;
      max-height: none;
      padding: 0.35rem 0.75rem;
      border-radius: var(--radius-sm) var(--radius-sm) 0 0;
      transform: translateY(2px);
    }

    .notebook-tab:hover,
    .notebook-tab.active {
      transform: translateY(0);
    }

    .tab-label {
      writing-mode: horizontal-tb;
      max-height: none;
      max-width: 140px;
    }
  }
</style>

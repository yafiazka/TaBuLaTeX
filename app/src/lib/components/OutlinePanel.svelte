<script lang="ts">
  import { GripVertical, ListTree, X } from 'lucide-svelte';
  import type { Locale } from '../i18n';
  import { translate } from '../i18n';
  import type { OutlineItem } from '../types';

  interface Props {
    locale: Locale;
    open: boolean;
    items: OutlineItem[];
    onJump: (item: OutlineItem) => void;
    onMoveHeading: (from: OutlineItem, to: OutlineItem) => void;
    onClose: () => void;
  }

  let { locale, open, items, onJump, onMoveHeading, onClose }: Props = $props();

  let showLeaves = $state(false);
  let draggingItem = $state<OutlineItem | null>(null);
  let hoverItemId = $state<string | null>(null);

  const visibleItems = $derived(
    showLeaves ? items : items.filter((it) => it.kind === 'heading')
  );

  function startDrag(event: PointerEvent, item: OutlineItem) {
    if (event.button !== 0 || item.kind !== 'heading') return;
    event.stopPropagation();
    event.preventDefault();
    draggingItem = item;

    const onMove = (e: PointerEvent) => {
      const el = document.elementFromPoint(e.clientX, e.clientY);
      const row = el?.closest<HTMLElement>('[data-outline-id]');
      const id = row?.dataset.outlineId ?? null;
      hoverItemId = id && id !== item.id ? id : null;
    };

    const onUp = () => {
      window.removeEventListener('pointermove', onMove);
      window.removeEventListener('pointerup', onUp);
      const from = draggingItem;
      const targetId = hoverItemId;
      draggingItem = null;
      hoverItemId = null;
      if (from && targetId) {
        const to = visibleItems.find((i) => i.id === targetId);
        if (to && to.kind === 'heading') {
          onMoveHeading(from, to);
        }
      }
    };

    window.addEventListener('pointermove', onMove);
    window.addEventListener('pointerup', onUp);
  }
</script>

{#if open}
  <aside class="outline-panel" aria-label={translate(locale, 'outline.title')}>
    <div class="outline-head">
      <div class="outline-title">
        <ListTree size={14} />
        <span>{translate(locale, 'outline.title')}</span>
      </div>
      <button type="button" class="xbtn" onclick={onClose} aria-label="Close">
        <X size={14} />
      </button>
    </div>

    <label class="leaves-toggle">
      <input type="checkbox" bind:checked={showLeaves} />
      <span>{translate(locale, 'outline.showLeaves')}</span>
    </label>

    <div class="outline-list">
      {#if visibleItems.length === 0}
        <p class="empty">{translate(locale, 'outline.empty')}</p>
      {:else}
        {#each visibleItems as item (item.id)}
          <div
            class="outline-row"
            class:dragging={draggingItem?.id === item.id}
            class:drag-over={hoverItemId === item.id}
            data-outline-id={item.id}
            style="padding-left: {Math.min(item.level, 4) * 12 + 8}px"
          >
            {#if item.kind === 'heading'}
              <button
                type="button"
                class="grip"
                onpointerdown={(e) => startDrag(e, item)}
                title="Drag to move heading and its content"
              >
                <GripVertical size={12} />
              </button>
            {:else}
              <span class="leaf-tag">{item.kind[0].toUpperCase()}</span>
            {/if}
            <button type="button" class="jump-btn" onclick={() => onJump(item)} title="{item.file_path}:{item.line}">
              {item.title}
            </button>
          </div>
        {/each}
      {/if}
    </div>
  </aside>
{/if}

<style>
  .outline-panel {
    width: 248px;
    flex-shrink: 0;
    display: flex;
    flex-direction: column;
    background-color: var(--color-outer);
    border-right: 1px solid var(--color-outer-border);
    color: var(--color-text-on-dark);
  }

  .outline-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0.45rem var(--space-3);
    border-bottom: 1px solid var(--color-outer-border);
  }

  .outline-title {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 0.7rem;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.08em;
    color: var(--color-text-on-dark-muted);
  }

  .xbtn {
    background: transparent;
    border: none;
    color: var(--color-text-on-dark-muted);
    padding: 2px;
  }

  .leaves-toggle {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 0.35rem var(--space-3);
    font-size: 0.7rem;
    color: var(--color-text-on-dark-muted);
    border-bottom: 1px solid var(--color-outer-border);
    cursor: pointer;
  }

  .outline-list {
    flex: 1;
    overflow-y: auto;
    padding: var(--space-2) 0;
  }

  .outline-row {
    display: flex;
    align-items: center;
    gap: 4px;
    padding-right: 8px;
    min-height: 26px;
  }

  .outline-row:hover {
    background-color: var(--color-outer-elevated);
  }

  .outline-row.dragging {
    opacity: 0.45;
  }

  .outline-row.drag-over {
    border-top: 2px solid var(--color-tab-mint);
  }

  .grip {
    background: transparent;
    border: none;
    color: var(--color-text-on-dark-muted);
    padding: 2px;
    cursor: grab;
    touch-action: none;
  }

  .leaf-tag {
    font-family: var(--font-mono);
    font-size: 0.62rem;
    padding: 0 4px;
    background-color: var(--color-outer-elevated);
    color: var(--color-tab-sky);
  }

  .jump-btn {
    flex: 1;
    min-width: 0;
    background: transparent;
    border: none;
    color: inherit;
    text-align: left;
    font-size: 0.76rem;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    padding: 3px 0;
  }

  .empty {
    padding: var(--space-4);
    font-size: var(--text-xs);
    color: var(--color-text-on-dark-muted);
  }
</style>

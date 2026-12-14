<script lang="ts">
  import type { LatexCompletionItem } from '../latexCompletions';

  interface Props {
    items: LatexCompletionItem[];
    selectedIndex: number;
    onSelect: (item: LatexCompletionItem) => void;
    onHover: (idx: number) => void;
  }

  let { items, selectedIndex, onSelect, onHover }: Props = $props();
</script>

{#if items.length > 0}
  <div class="ac-popup" role="listbox" aria-label="LaTeX suggestions">
    {#each items as item, idx (item.label + item.category)}
      <button
        type="button"
        role="option"
        aria-selected={idx === selectedIndex}
        class="ac-row"
        class:selected={idx === selectedIndex}
        onmouseenter={() => onHover(idx)}
        onmousedown={(e) => {
          e.preventDefault();
          onSelect(item);
        }}
      >
        <span class="ac-left">
          <span class="ac-cat cat-{item.category}">{item.category}</span>
          {#if item.swatchColor}
            <span class="ac-swatch" style="background-color: {item.swatchColor}"></span>
          {/if}
          <span class="ac-label">{item.label}</span>
        </span>
        <span class="ac-detail">{item.detail}</span>
      </button>
    {/each}
  </div>
{/if}

<style>
  .ac-popup {
    position: absolute;
    left: 16px;
    top: 8px;
    width: min(420px, calc(100% - 32px));
    max-height: 240px;
    overflow-y: auto;
    background-color: var(--color-outer);
    color: var(--color-text-on-dark);
    border: 1px solid var(--color-outer-border);
    box-shadow: var(--shadow-paper);
    z-index: var(--z-modal);
  }

  .ac-row {
    width: 100%;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
    padding: 0.35rem 0.65rem;
    background: transparent;
    border: none;
    border-bottom: 1px solid rgba(255, 255, 255, 0.05);
    color: inherit;
    text-align: left;
    font-size: 0.76rem;
  }

  .ac-row.selected {
    background-color: var(--color-outer-elevated);
    border-left: 2px solid var(--color-tab-mint);
  }

  .ac-left {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    min-width: 0;
  }

  .ac-cat {
    font-family: var(--font-mono);
    font-size: 0.62rem;
    padding: 1px 4px;
    text-transform: uppercase;
    background-color: var(--color-outer-elevated);
    color: var(--color-tab-sky);
  }

  .ac-cat.cat-format {
    color: var(--color-tab-mint);
  }

  .ac-cat.cat-heading {
    color: var(--color-tab-cream);
  }

  .ac-cat.cat-color {
    color: var(--color-tab-pink);
  }

  .ac-cat.cat-math {
    color: var(--color-tab-lavender);
  }

  .ac-swatch {
    width: 11px;
    height: 11px;
    border: 1px solid rgba(255, 255, 255, 0.5);
    flex-shrink: 0;
  }

  .ac-label {
    font-family: var(--font-mono);
    font-weight: 500;
    white-space: nowrap;
  }

  .ac-detail {
    font-size: 0.7rem;
    color: var(--color-text-on-dark-muted);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>

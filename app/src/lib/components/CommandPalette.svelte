<script lang="ts">
  import { Search } from 'lucide-svelte';
  import type { Locale } from '../i18n';
  import { translate } from '../i18n';

  export interface PaletteEntry {
    id: string;
    label: string;
    category: string;
    shortcut?: string;
    run: () => void;
  }

  interface Props {
    locale: Locale;
    open: boolean;
    entries: PaletteEntry[];
    onClose: () => void;
  }

  let { locale, open, entries, onClose }: Props = $props();

  let query = $state('');
  let selectedIdx = $state(0);
  let inputEl = $state<HTMLInputElement | null>(null);

  const filtered = $derived.by(() => {
    const q = query.trim().toLowerCase();
    if (!q) return entries.slice(0, 24);
    return entries
      .filter(
        (e) => e.label.toLowerCase().includes(q) || e.category.toLowerCase().includes(q)
      )
      .slice(0, 24);
  });

  $effect(() => {
    if (open) {
      query = '';
      selectedIdx = 0;
      requestAnimationFrame(() => inputEl?.focus());
    }
  });

  function runSelected() {
    const item = filtered[selectedIdx];
    if (!item) return;
    onClose();
    item.run();
  }
</script>

{#if open}
  <div class="cp-backdrop" role="presentation" onclick={onClose}>
    <div
      class="cp-card"
      role="dialog"
      aria-modal="true"
      aria-label="Command Palette"
      tabindex="-1"
      onclick={(e) => e.stopPropagation()}
      onkeydown={(e) => {
        if (e.key === 'Escape') onClose();
        else if (e.key === 'ArrowDown') {
          e.preventDefault();
          selectedIdx = (selectedIdx + 1) % Math.max(1, filtered.length);
        } else if (e.key === 'ArrowUp') {
          e.preventDefault();
          selectedIdx = (selectedIdx - 1 + Math.max(1, filtered.length)) % Math.max(1, filtered.length);
        } else if (e.key === 'Enter') {
          e.preventDefault();
          runSelected();
        }
      }}
    >
      <div class="cp-input-row">
        <Search size={15} />
        <input
          bind:this={inputEl}
          type="text"
          bind:value={query}
          placeholder={translate(locale, 'palette.placeholder')}
        />
      </div>

      <div class="cp-list">
        {#if filtered.length === 0}
          <div class="cp-empty">{translate(locale, 'palette.empty')}</div>
        {:else}
          {#each filtered as entry, idx (entry.id)}
            <button
              type="button"
              class="cp-row"
              class:selected={idx === selectedIdx}
              onmouseenter={() => (selectedIdx = idx)}
              onclick={() => {
                onClose();
                entry.run();
              }}
            >
              <span class="cp-left">
                <span class="cp-cat">{entry.category}</span>
                <span class="cp-lbl">{entry.label}</span>
              </span>
              {#if entry.shortcut}
                <kbd>{entry.shortcut}</kbd>
              {/if}
            </button>
          {/each}
        {/if}
      </div>
    </div>
  </div>
{/if}

<style>
  .cp-backdrop {
    position: fixed;
    inset: 0;
    background-color: rgba(26, 26, 26, 0.5);
    display: flex;
    justify-content: center;
    align-items: flex-start;
    padding-top: 12vh;
    z-index: var(--z-modal);
  }

  .cp-card {
    width: min(560px, 92vw);
    background-color: var(--color-outer);
    color: var(--color-text-on-dark);
    border: 1px solid var(--color-outer-border);
    box-shadow: var(--shadow-paper);
  }

  .cp-input-row {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    padding: 0.65rem var(--space-4);
    border-bottom: 1px solid var(--color-outer-border);
  }

  .cp-input-row input {
    flex: 1;
    background: transparent;
    border: none;
    outline: none;
    color: var(--color-text-on-dark);
    font-size: var(--text-sm);
  }

  .cp-list {
    max-height: 340px;
    overflow-y: auto;
  }

  .cp-row {
    width: 100%;
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0.45rem var(--space-4);
    background: transparent;
    border: none;
    color: inherit;
    font-size: var(--text-xs);
    text-align: left;
  }

  .cp-row.selected {
    background-color: var(--color-outer-elevated);
    border-left: 2px solid var(--color-tab-mint);
  }

  .cp-left {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
  }

  .cp-cat {
    font-family: var(--font-mono);
    font-size: 0.65rem;
    padding: 1px 5px;
    background-color: var(--color-outer-elevated);
    color: var(--color-tab-cream);
    text-transform: uppercase;
  }

  .cp-lbl {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .cp-row kbd {
    font-family: var(--font-mono);
    font-size: 0.68rem;
    color: var(--color-text-on-dark-muted);
  }

  .cp-empty {
    padding: var(--space-4);
    font-size: var(--text-xs);
    color: var(--color-text-on-dark-muted);
  }
</style>

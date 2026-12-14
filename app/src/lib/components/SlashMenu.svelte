<script lang="ts">
  import type { Locale } from '../i18n';
  import { translate } from '../i18n';
  import type { SlashMenuItem } from '../slashMenu';

  interface Props {
    locale: Locale;
    items: SlashMenuItem[];
    selectedIndex: number;
    onSelect: (item: SlashMenuItem) => void;
    onHover: (idx: number) => void;
  }

  let { locale, items, selectedIndex, onSelect, onHover }: Props = $props();
</script>

<div class="slash-menu" role="listbox" aria-label="Insert element">
  {#if items.length === 0}
    <div class="slash-empty">{translate(locale, 'slash.empty')}</div>
  {:else}
    {#each items as item, idx (item.id)}
      <button
        type="button"
        role="option"
        aria-selected={idx === selectedIndex}
        class="slash-row"
        class:selected={idx === selectedIndex}
        onmouseenter={() => onHover(idx)}
        onmousedown={(e) => {
          e.preventDefault();
          onSelect(item);
        }}
      >
        <span class="slash-name">{locale === 'id' ? item.labelId : item.labelEn}</span>
        <span class="slash-alias">/{item.aliases[0]}</span>
      </button>
    {/each}
  {/if}
  <div class="slash-hint">{translate(locale, 'slash.hint')}</div>
</div>

<style>
  .slash-menu {
    position: absolute;
    left: 24px;
    top: 44px;
    width: 290px;
    max-height: 280px;
    display: flex;
    flex-direction: column;
    background-color: var(--color-outer);
    color: var(--color-text-on-dark);
    border: 1px solid var(--color-outer-border);
    box-shadow: var(--shadow-paper);
    z-index: var(--z-modal);
  }

  .slash-row {
    width: 100%;
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0.4rem 0.75rem;
    background: transparent;
    border: none;
    color: inherit;
    font-size: 0.78rem;
    text-align: left;
  }

  .slash-row.selected {
    background-color: var(--color-outer-elevated);
    border-left: 2px solid var(--color-tab-mint);
    color: var(--color-tab-mint);
  }

  .slash-alias {
    font-family: var(--font-mono);
    font-size: 0.68rem;
    color: var(--color-text-on-dark-muted);
  }

  .slash-empty {
    padding: 0.6rem 0.75rem;
    font-size: 0.76rem;
    color: var(--color-text-on-dark-muted);
  }

  .slash-hint {
    padding: 0.25rem 0.75rem;
    border-top: 1px solid var(--color-outer-border);
    font-size: 0.66rem;
    color: var(--color-text-on-dark-muted);
    background-color: var(--color-outer-elevated);
  }
</style>

<script lang="ts">
  import { Search, Tag, X } from 'lucide-svelte';
  import {
    findInProject,
    previewLabelRename,
    renameLabel,
    replaceAllInProject,
  } from '../backend';
  import type { Locale, MessageKey } from '../i18n';
  import { translate } from '../i18n';
  import type { LabelRenameOccurrence, SearchMatch } from '../types';

  interface Props {
    locale: Locale;
    open: boolean;
    activeFileRelative: string | null;
    onJumpMatch: (filePath: string, line: number) => void;
    onProjectMutated: () => void;
    onClose: () => void;
  }

  let {
    locale,
    open,
    activeFileRelative,
    onJumpMatch,
    onProjectMutated,
    onClose,
  }: Props = $props();

  let tab = $state<'find' | 'label'>('find');
  let query = $state('');
  let replacement = $state('');
  let currentOnly = $state(false);
  let matchCase = $state(false);
  let wholeWord = $state(false);
  let useRegex = $state(false);
  let matches = $state<SearchMatch[]>([]);
  let statusMsg = $state<string | null>(null);

  let oldLabel = $state('');
  let newLabel = $state('');
  let labelPreview = $state<LabelRenameOccurrence[]>([]);

  const t = (key: MessageKey) => translate(locale, key);

  async function runSearch() {
    statusMsg = null;
    if (!query.trim()) {
      matches = [];
      return;
    }
    matches = await findInProject({
      query,
      matchCase,
      wholeWord,
      useRegex,
      scopeFile: currentOnly ? activeFileRelative : null,
      includeNotes: false,
    });
  }

  async function runReplaceAll() {
    const count = await replaceAllInProject({
      query,
      replacement,
      matchCase,
      wholeWord,
      useRegex,
      scopeFile: currentOnly ? activeFileRelative : null,
    });
    statusMsg = `Replaced ${count} occurrence(s).`;
    onProjectMutated();
    await runSearch();
  }

  async function runLabelPreview() {
    statusMsg = null;
    if (!oldLabel.trim()) {
      labelPreview = [];
      return;
    }
    labelPreview = await previewLabelRename(oldLabel.trim());
  }

  async function applyLabelRename() {
    const count = await renameLabel(oldLabel.trim(), newLabel.trim());
    statusMsg = `Updated ${count} label/ref occurrence(s).`;
    labelPreview = [];
    onProjectMutated();
  }
</script>

{#if open}
  <div class="fr-backdrop" role="presentation" onclick={onClose}>
    <div
      class="fr-card"
      role="dialog"
      aria-modal="true"
      tabindex="-1"
      onclick={(e) => e.stopPropagation()}
      onkeydown={(e) => {
        if (e.key === 'Escape') onClose();
      }}
    >
      <div class="fr-head">
        <div class="fr-tabs">
          <button type="button" class:active={tab === 'find'} onclick={() => (tab = 'find')}>
            <Search size={13} /> {t('find.title')}
          </button>
          <button type="button" class:active={tab === 'label'} onclick={() => (tab = 'label')}>
            <Tag size={13} /> {t('find.renameLabel')}
          </button>
        </div>
        <button type="button" class="xbtn" onclick={onClose} aria-label="Close">
          <X size={15} />
        </button>
      </div>

      <div class="fr-body">
        {#if statusMsg}
          <div class="status-ok">{statusMsg}</div>
        {/if}

        {#if tab === 'find'}
          <div class="fr-inputs">
            <input
              type="text"
              bind:value={query}
              placeholder={t('find.query')}
              oninput={() => void runSearch()}
            />
            <input type="text" bind:value={replacement} placeholder={t('find.replace')} />
          </div>

          <div class="fr-opts">
            <label><input type="checkbox" bind:checked={currentOnly} onchange={() => void runSearch()} /> {t('find.currentFile')}</label>
            <label><input type="checkbox" bind:checked={matchCase} onchange={() => void runSearch()} /> {t('find.matchCase')}</label>
            <label><input type="checkbox" bind:checked={wholeWord} onchange={() => void runSearch()} /> {t('find.wholeWord')}</label>
            <label><input type="checkbox" bind:checked={useRegex} onchange={() => void runSearch()} /> {t('find.regex')}</label>
            <button type="button" class="btn-primary sm" onclick={() => void runReplaceAll()}>
              {t('find.replaceAll')} ({matches.length})
            </button>
          </div>

          <div class="results-list">
            {#each matches as m, idx (idx)}
              <button
                type="button"
                class="res-row"
                onclick={() => {
                  onJumpMatch(m.file_path, m.line);
                  onClose();
                }}
              >
                <span class="res-loc">{m.file_path}:{m.line}</span>
                <span class="res-txt">{m.line_text}</span>
              </button>
            {/each}
          </div>
        {:else}
          <div class="fr-inputs">
            <input type="text" bind:value={oldLabel} placeholder={t('find.oldLabel')} />
            <input type="text" bind:value={newLabel} placeholder={t('find.newLabel')} />
          </div>
          <div class="fr-opts">
            <button type="button" class="btn-secondary sm" onclick={() => void runLabelPreview()}>
              {t('find.previewRename')}
            </button>
            <button
              type="button"
              class="btn-primary sm"
              disabled={!oldLabel.trim() || !newLabel.trim()}
              onclick={() => void applyLabelRename()}
            >
              {t('find.applyRename')}
            </button>
          </div>
          <div class="results-list">
            {#each labelPreview as occ, idx (idx)}
              <div class="res-row">
                <span class="res-loc">{occ.file_path}:{occ.line}</span>
                <span class="res-txt">{occ.snippet}</span>
              </div>
            {/each}
          </div>
        {/if}
      </div>
    </div>
  </div>
{/if}

<style>
  .fr-backdrop {
    position: fixed;
    inset: 0;
    background-color: rgba(26, 26, 26, 0.55);
    display: flex;
    justify-content: center;
    align-items: flex-start;
    padding-top: 10vh;
    z-index: var(--z-modal);
  }

  .fr-card {
    width: min(620px, 92vw);
    background-color: var(--color-page);
    color: var(--color-text);
    border: 1px solid var(--color-border);
    box-shadow: var(--shadow-paper);
  }

  .fr-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0.5rem var(--space-4);
    border-bottom: 1px solid var(--color-border);
  }

  .fr-tabs {
    display: flex;
    gap: 6px;
  }

  .fr-tabs button {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    padding: 0.3rem 0.6rem;
    border: 1px solid var(--color-border);
    background: transparent;
    font-size: var(--text-xs);
    font-weight: 600;
  }

  .fr-tabs button.active {
    background-color: var(--color-outer);
    border-color: var(--color-outer);
    color: var(--color-tab-mint);
  }

  .xbtn {
    background: transparent;
    border: none;
    color: var(--color-text-muted);
  }

  .fr-body {
    padding: var(--space-4);
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }

  .fr-inputs {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: var(--space-2);
  }

  .fr-inputs input {
    padding: 0.45rem 0.6rem;
    border: 1px solid var(--color-border);
    font-family: var(--font-mono);
    font-size: var(--text-xs);
  }

  .fr-opts {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: var(--space-3);
    font-size: var(--text-xs);
  }

  .results-list {
    max-height: 240px;
    overflow-y: auto;
    border: 1px solid var(--color-border);
  }

  .res-row {
    width: 100%;
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: 0.4rem 0.6rem;
    background: transparent;
    border: none;
    border-bottom: 1px solid var(--color-border);
    text-align: left;
  }

  .res-loc {
    font-family: var(--font-mono);
    font-size: 0.7rem;
    font-weight: 600;
    color: var(--color-success);
  }

  .res-txt {
    font-family: var(--font-mono);
    font-size: 0.72rem;
    color: var(--color-text-muted);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .status-ok {
    padding: 0.4rem 0.6rem;
    background-color: var(--color-success-bg);
    color: var(--color-success);
    font-size: var(--text-xs);
  }

  .btn-primary.sm,
  .btn-secondary.sm {
    padding: 0.28rem 0.6rem;
    font-size: var(--text-xs);
  }
</style>

<script lang="ts">
  import {
    AlertCircle,
    Check,
    FilePlus,
    FolderPlus,
    RefreshCw,
    StickyNote,
    X,
  } from 'lucide-svelte';
  import ExplorerNode from './ExplorerNode.svelte';
  import type { Locale, MessageKey } from '../i18n';
  import { translate } from '../i18n';
  import type { FileTreeNode, Project, TabColor } from '../types';

  interface Props {
    locale: Locale;
    open: boolean;
    project: Project | null;
    tree: FileTreeNode[];
    activePath: string | null;
    onOpenFile: (node: FileTreeNode) => void;
    onCreateFile: (relativePath: string) => Promise<void>;
    onCreateFolder: (relativePath: string) => Promise<void>;
    onRename: (fromRelative: string, toRelative: string) => Promise<void>;
    onDelete: (node: FileTreeNode) => Promise<void>;
    onRefresh: () => void;
    onOpenNotesPanel: () => void;
  }

  let {
    locale,
    open,
    project,
    tree,
    activePath,
    onOpenFile,
    onCreateFile,
    onCreateFolder,
    onRename,
    onDelete,
    onRefresh,
    onOpenNotesPanel,
  }: Props = $props();

  type InlineAction =
    | { mode: 'none' }
    | { mode: 'new-file'; dir: string; value: string }
    | { mode: 'new-folder'; dir: string; value: string }
    | { mode: 'rename'; node: FileTreeNode; value: string }
    | { mode: 'delete'; node: FileTreeNode };

  let action = $state<InlineAction>({ mode: 'none' });
  let selectedDir = $state<string>('');
  let inputEl = $state<HTMLInputElement | null>(null);

  const t = (key: MessageKey, params?: Record<string, string | number>) =>
    translate(locale, key, params);

  const sectionColorMap = $derived.by(() => {
    const map: Record<string, TabColor> = {};
    if (project) {
      for (const s of project.section_files) {
        map[s.relative_path] = s.color;
      }
    }
    return map;
  });

  function focusInputSoon() {
    requestAnimationFrame(() => {
      inputEl?.focus();
      inputEl?.select();
    });
  }

  function startNewFile(dir: string) {
    const prefix = dir ? `${dir}/` : '';
    action = { mode: 'new-file', dir, value: `${prefix}section-baru.tex` };
    focusInputSoon();
  }

  function startNewFolder(dir: string) {
    const prefix = dir ? `${dir}/` : '';
    action = { mode: 'new-folder', dir, value: `${prefix}folder-baru` };
    focusInputSoon();
  }

  function startRename(node: FileTreeNode) {
    action = { mode: 'rename', node, value: node.relative_path };
    focusInputSoon();
  }

  function startDelete(node: FileTreeNode) {
    action = { mode: 'delete', node };
  }

  function cancelAction() {
    action = { mode: 'none' };
  }

  async function submitAction() {
    const current = action;
    if (current.mode === 'none') return;
    if (current.mode === 'new-file') {
      const path = current.value.trim();
      if (!path) return;
      action = { mode: 'none' };
      await onCreateFile(path);
    } else if (current.mode === 'new-folder') {
      const path = current.value.trim();
      if (!path) return;
      action = { mode: 'none' };
      await onCreateFolder(path);
    } else if (current.mode === 'rename') {
      const next = current.value.trim();
      action = { mode: 'none' };
      if (next && next !== current.node.relative_path) {
        await onRename(current.node.relative_path, next);
      }
    } else if (current.mode === 'delete') {
      action = { mode: 'none' };
      await onDelete(current.node);
    }
  }
</script>

{#if open && project}
  <aside class="explorer" aria-label={t('explorer.title')}>
    <div class="explorer-header">
      <span class="explorer-title">{t('explorer.title')}</span>
      <div class="header-actions">
        <button
          type="button"
          class="hdr-btn"
          onclick={() => startNewFile(selectedDir)}
          title={t('explorer.newFile')}
          aria-label={t('explorer.newFile')}
        >
          <FilePlus size={14} />
        </button>
        <button
          type="button"
          class="hdr-btn"
          onclick={() => startNewFolder(selectedDir)}
          title={t('explorer.newFolder')}
          aria-label={t('explorer.newFolder')}
        >
          <FolderPlus size={14} />
        </button>
        <button
          type="button"
          class="hdr-btn"
          onclick={onRefresh}
          title={t('explorer.refresh')}
          aria-label={t('explorer.refresh')}
        >
          <RefreshCw size={13} />
        </button>
      </div>
    </div>

    <button
      type="button"
      class="project-caption"
      class:root-selected={selectedDir === ''}
      onclick={() => (selectedDir = '')}
      title="{project.root} (click to target root folder)"
    >
      {project.name}
    </button>

    {#if action.mode === 'new-file' || action.mode === 'new-folder' || action.mode === 'rename'}
      <form
        class="inline-form"
        onsubmit={(e) => {
          e.preventDefault();
          void submitAction();
        }}
      >
        <div class="inline-label">
          {#if action.mode === 'new-file'}{t('explorer.newFile')}
          {:else if action.mode === 'new-folder'}{t('explorer.newFolder')}
          {:else}{t('explorer.rename')}
          {/if}
        </div>
        <div class="inline-row">
          <input
            bind:this={inputEl}
            type="text"
            class="inline-input"
            bind:value={action.value}
            onkeydown={(e) => {
              if (e.key === 'Escape') cancelAction();
            }}
          />
          <button type="submit" class="inline-ok" aria-label="Confirm">
            <Check size={13} />
          </button>
          <button type="button" class="inline-cancel" onclick={cancelAction} aria-label="Cancel">
            <X size={13} />
          </button>
        </div>
      </form>
    {:else if action.mode === 'delete'}
      <div class="inline-form danger">
        <div class="inline-label">
          {t('explorer.confirmDelete', { path: action.node.relative_path })}
        </div>
        <div class="inline-row">
          <button type="button" class="del-confirm" onclick={() => void submitAction()}>
            {t('explorer.delete')}
          </button>
          <button type="button" class="inline-cancel" onclick={cancelAction}>
            {t('visual.editCancel')}
          </button>
        </div>
      </div>
    {/if}

    <div class="tree-scroll">
      {#each tree as node (node.relative_path)}
        <ExplorerNode
          {node}
          depth={0}
          {activePath}
          {sectionColorMap}
          onOpenFile={(n) => {
            const parts = n.relative_path.split('/');
            selectedDir = parts.length > 1 ? parts.slice(0, -1).join('/') : '';
            onOpenFile(n);
          }}
          onNewFileIn={startNewFile}
          onNewFolderIn={startNewFolder}
          onRename={startRename}
          onDelete={startDelete}
        />
      {/each}

      {#if project.notes.length > 0}
        <div class="meta-group">
          <button type="button" class="group-head" onclick={onOpenNotesPanel}>
            <StickyNote size={12} />
            <span>{t('explorer.notesGroup')} ({project.notes.length})</span>
          </button>
        </div>
      {/if}

      {#if project.unused_files.length > 0}
        <div class="meta-group">
          <div class="group-head muted">
            <AlertCircle size={12} />
            <span>{t('explorer.unusedGroup')} ({project.unused_files.length})</span>
          </div>
          <ul class="unused-list">
            {#each project.unused_files as rel (rel)}
              <li title={rel}>{rel}</li>
            {/each}
          </ul>
        </div>
      {/if}
    </div>
  </aside>
{/if}

<style>
  .explorer {
    width: 248px;
    flex-shrink: 0;
    display: flex;
    flex-direction: column;
    background-color: var(--color-outer);
    border-right: 1px solid var(--color-outer-border);
    color: var(--color-text-on-dark);
  }

  .explorer-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0.45rem var(--space-3);
    border-bottom: 1px solid var(--color-outer-border);
  }

  .explorer-title {
    font-size: 0.7rem;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.08em;
    color: var(--color-text-on-dark-muted);
  }

  .header-actions {
    display: flex;
    align-items: center;
    gap: 4px;
  }

  .hdr-btn {
    padding: 3px;
    background: transparent;
    border: none;
    color: var(--color-text-on-dark-muted);
  }

  .hdr-btn:hover {
    color: var(--color-tab-mint);
  }

  .project-caption {
    width: 100%;
    text-align: left;
    background: transparent;
    border: none;
    padding: 0.35rem var(--space-3);
    font-family: var(--font-display);
    font-size: 0.92rem;
    font-weight: 700;
    color: var(--color-page);
    border-bottom: 1px solid var(--color-outer-border);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .inline-form {
    padding: 0.45rem var(--space-2);
    background-color: var(--color-outer-elevated);
    border-bottom: 1px solid var(--color-outer-border);
    display: flex;
    flex-direction: column;
    gap: 5px;
  }

  .inline-form.danger {
    border-left: 2px solid var(--color-tab-pink);
  }

  .inline-label {
    font-size: 0.68rem;
    color: var(--color-tab-cream);
    word-break: break-all;
  }

  .inline-row {
    display: flex;
    align-items: center;
    gap: 4px;
  }

  .inline-input {
    flex: 1;
    min-width: 0;
    padding: 0.28rem 0.4rem;
    background-color: var(--color-outer);
    border: 1px solid var(--color-tab-mint);
    color: var(--color-text-on-dark);
    font-family: var(--font-mono);
    font-size: 0.72rem;
  }

  .inline-ok {
    padding: 0.28rem 0.4rem;
    background-color: var(--color-tab-mint);
    border: none;
    color: var(--color-text);
  }

  .inline-cancel {
    padding: 0.25rem 0.45rem;
    background: transparent;
    border: 1px solid var(--color-outer-border);
    color: var(--color-text-on-dark-muted);
    font-size: 0.7rem;
  }

  .del-confirm {
    padding: 0.25rem 0.55rem;
    background-color: var(--color-tab-pink);
    border: none;
    color: var(--color-text);
    font-size: 0.7rem;
    font-weight: 600;
  }

  .tree-scroll {
    flex: 1;
    overflow-y: auto;
    padding: var(--space-2) 0;
  }

  .meta-group {
    margin-top: var(--space-3);
    padding-top: var(--space-2);
    border-top: 1px solid var(--color-outer-border);
  }

  .group-head {
    width: 100%;
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 0.25rem var(--space-3);
    background: transparent;
    border: none;
    color: var(--color-tab-cream);
    font-size: 0.7rem;
    font-weight: 600;
    text-align: left;
  }

  .group-head.muted {
    color: var(--color-text-on-dark-muted);
  }

  .unused-list {
    list-style: none;
    margin: 0;
    padding: 0 var(--space-3);
    font-family: var(--font-mono);
    font-size: 0.68rem;
    color: var(--color-text-on-dark-muted);
  }

  .unused-list li {
    padding: 2px 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  @media (max-width: 768px) {
    .explorer {
      position: fixed;
      inset: 48px auto 32px 0;
      z-index: var(--z-overlay);
      box-shadow: var(--shadow-paper);
    }
  }
</style>

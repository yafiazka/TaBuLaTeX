<script lang="ts">
  import {
    ChevronDown,
    ChevronRight,
    FileCode2,
    FilePlus,
    FileText,
    Folder,
    FolderOpen,
    FolderPlus,
    Pencil,
    Trash2,
  } from 'lucide-svelte';
  import ExplorerNode from './ExplorerNode.svelte';
  import type { FileTreeNode, TabColor } from '../types';

  interface Props {
    node: FileTreeNode;
    depth: number;
    activePath: string | null;
    sectionColorMap: Record<string, TabColor>;
    onOpenFile: (node: FileTreeNode) => void;
    onNewFileIn: (dirRelPath: string) => void;
    onNewFolderIn: (dirRelPath: string) => void;
    onRename: (node: FileTreeNode) => void;
    onDelete: (node: FileTreeNode) => void;
  }

  let {
    node,
    depth,
    activePath,
    sectionColorMap,
    onOpenFile,
    onNewFileIn,
    onNewFolderIn,
    onRename,
    onDelete,
  }: Props = $props();

  let expanded = $state(true);

  const tabColor = $derived(sectionColorMap[node.relative_path]);
  const isActive = $derived(activePath === node.absolute_path);

  function dotColor(color: TabColor): string {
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
</script>

<div class="tree-node">
  <div class="node-row" class:active={isActive} style="padding-left: {depth * 14 + 8}px">
    <button
      type="button"
      class="node-main"
      onclick={() => {
        if (node.is_dir) {
          expanded = !expanded;
        } else {
          onOpenFile(node);
        }
      }}
      title={node.relative_path}
    >
      {#if node.is_dir}
        {#if expanded}
          <ChevronDown size={13} />
          <FolderOpen size={14} />
        {:else}
          <ChevronRight size={13} />
          <Folder size={14} />
        {/if}
      {:else}
        <span class="file-spacer"></span>
        {#if node.name.endsWith('.tex') || node.name.endsWith('.sty') || node.name.endsWith('.cls')}
          <FileCode2 size={14} />
        {:else}
          <FileText size={14} />
        {/if}
      {/if}
      <span class="node-name">{node.name}</span>
      {#if tabColor}
        <span class="tab-dot" style="background-color: {dotColor(tabColor)}"></span>
      {/if}
    </button>

    <div class="node-actions">
      {#if node.is_dir}
        <button
          type="button"
          class="act-btn"
          onclick={() => onNewFileIn(node.relative_path)}
          title="New File"
        >
          <FilePlus size={12} />
        </button>
        <button
          type="button"
          class="act-btn"
          onclick={() => onNewFolderIn(node.relative_path)}
          title="New Folder"
        >
          <FolderPlus size={12} />
        </button>
      {/if}
      <button type="button" class="act-btn" onclick={() => onRename(node)} title="Rename">
        <Pencil size={12} />
      </button>
      <button type="button" class="act-btn danger" onclick={() => onDelete(node)} title="Delete">
        <Trash2 size={12} />
      </button>
    </div>
  </div>

  {#if node.is_dir && expanded}
    {#each node.children as child (child.relative_path)}
      <ExplorerNode
        node={child}
        depth={depth + 1}
        {activePath}
        {sectionColorMap}
        {onOpenFile}
        {onNewFileIn}
        {onNewFolderIn}
        {onRename}
        {onDelete}
      />
    {/each}
  {/if}
</div>

<style>
  .node-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding-right: 6px;
    min-height: 26px;
    color: var(--color-text-on-dark);
    font-size: var(--text-xs);
  }

  .node-row:hover {
    background-color: var(--color-outer-elevated);
  }

  .node-row.active {
    background-color: var(--color-outer-elevated);
    border-left: 2px solid var(--color-tab-mint);
  }

  .node-main {
    flex: 1;
    display: flex;
    align-items: center;
    gap: 5px;
    min-width: 0;
    background: transparent;
    border: none;
    padding: 3px 0;
    text-align: left;
    color: inherit;
  }

  .file-spacer {
    width: 13px;
    flex-shrink: 0;
  }

  .node-name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .tab-dot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    flex-shrink: 0;
    margin-left: auto;
  }

  .node-actions {
    display: none;
    align-items: center;
    gap: 2px;
    flex-shrink: 0;
  }

  .node-row:hover .node-actions {
    display: flex;
  }

  .act-btn {
    padding: 2px;
    background: transparent;
    border: none;
    color: var(--color-text-on-dark-muted);
  }

  .act-btn:hover {
    color: var(--color-text-on-dark);
  }

  .act-btn.danger:hover {
    color: var(--color-tab-pink);
  }
</style>

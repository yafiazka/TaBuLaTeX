<script lang="ts">
  import {
    AlertCircle,
    ArrowUpCircle,
    BookOpen,
    CheckCircle2,
    ChevronDown,
    Code2,
    Download,
    FileOutput,
    FilePlus2,
    FolderOpen,
    FolderTree,
    ListTree,
    PanelRight,
    Play,
    Search,
    Settings,
    ShieldCheck,
    Sliders,
    StickyNote,
    UserSquare2,
    XCircle,
  } from 'lucide-svelte';
  import logoUrl from '../../assets/logo.png';
  import type { Locale, MessageKey } from '../i18n';
  import { translate } from '../i18n';
  import type {
    CompileProgress,
    CompileResult,
    EditorMode,
    Project,
    RecentProject,
  } from '../types';

  interface Props {
    locale: Locale;
    project: Project | null;
    recentProjects: RecentProject[];
    editorMode: EditorMode;
    isDirty: boolean;
    isCompiling: boolean;
    compileProgress: CompileProgress | null;
    compileResult: CompileResult | null;
    explorerOpen: boolean;
    outlineOpen: boolean;
    notesOpen: boolean;
    aidsOpen: boolean;
    pdfDrawerOpen: boolean;
    onModeChange: (mode: EditorMode) => void;
    onNewProject: () => void;
    onOpenProject: () => void;
    onOpenRecent: (path: string) => void;
    onCloseProject: () => void;
    onOpenMetadata: () => void;
    onOpenFormat: () => void;
    onOpenPromote: () => void;
    onOpenExport: () => void;
    onOpenFind: () => void;
    onOpenPalette: () => void;
    onCompile: () => void;
    onToggleExplorer: () => void;
    onToggleOutline: () => void;
    onToggleNotes: () => void;
    onToggleAids: () => void;
    onTogglePdfDrawer: () => void;
    onOpenSettings: () => void;
  }

  let {
    locale,
    project,
    recentProjects,
    editorMode,
    isDirty,
    isCompiling,
    compileProgress,
    compileResult,
    explorerOpen,
    outlineOpen,
    notesOpen,
    aidsOpen,
    pdfDrawerOpen,
    onModeChange,
    onNewProject,
    onOpenProject,
    onOpenRecent,
    onCloseProject,
    onOpenMetadata,
    onOpenFormat,
    onOpenPromote,
    onOpenExport,
    onOpenFind,
    onOpenPalette,
    onCompile,
    onToggleExplorer,
    onToggleOutline,
    onToggleNotes,
    onToggleAids,
    onTogglePdfDrawer,
    onOpenSettings,
  }: Props = $props();

  let menuOpen = $state(false);
  const isMac = typeof navigator !== 'undefined' && /mac/i.test(navigator.platform);
  const mod = isMac ? '⌘' : 'Ctrl+';

  const t = (key: MessageKey, params?: Record<string, string | number>) =>
    translate(locale, key, params);

  const errorCount = $derived(
    compileResult ? compileResult.diagnostics.filter((d) => d.severity === 'error').length : 0
  );

  function formatDuration(ms: number): string {
    if (ms < 1000) return `${ms} ms`;
    const secs = ms / 1000;
    if (secs < 60) return `${secs.toFixed(1)} s`;
    const mins = Math.floor(secs / 60);
    const rem = Math.round(secs % 60);
    return `${mins}m ${rem}s`;
  }

  function runAndClose(fn: () => void) {
    menuOpen = false;
    fn();
  }
</script>

<svelte:window
  onclick={() => {
    if (menuOpen) menuOpen = false;
  }}
/>

<header class="toolbar">
  <div class="toolbar-group">
    {#if project}
      <button
        type="button"
        class="toolbar-btn icon-only"
        class:active={explorerOpen}
        onclick={onToggleExplorer}
        title={t('toolbar.explorer')}
        aria-label={t('toolbar.explorer')}
      >
        <FolderTree size={15} strokeWidth={1.75} />
      </button>
      <button
        type="button"
        class="toolbar-btn icon-only"
        class:active={outlineOpen}
        onclick={onToggleOutline}
        title={t('outline.title')}
        aria-label={t('outline.title')}
      >
        <ListTree size={15} strokeWidth={1.75} />
      </button>
      <button
        type="button"
        class="toolbar-btn icon-only"
        onclick={onOpenFind}
        title={t('find.title')}
        aria-label={t('find.title')}
      >
        <Search size={15} strokeWidth={1.75} />
      </button>
    {/if}

    <div
      class="file-dropdown-wrap"
      role="presentation"
      onclick={(e) => e.stopPropagation()}
    >
      <button
        type="button"
        class="brand-btn"
        onclick={() => (menuOpen = !menuOpen)}
        aria-expanded={menuOpen}
        aria-haspopup="menu"
      >
        <img src={logoUrl} alt="TaBuLaTeX" class="brand-logo" />
        <span class="project-name">
          {project ? project.name : t('menu.file')}
        </span>
        <ChevronDown size={13} />
      </button>

      {#if menuOpen}
        <div class="file-menu" role="menu">
          <button type="button" class="menu-item" role="menuitem" onclick={() => runAndClose(onNewProject)}>
            <span class="mi-left"><FilePlus2 size={14} /> {t('menu.newProject')}</span>
            <kbd>{mod}N</kbd>
          </button>
          <button type="button" class="menu-item" role="menuitem" onclick={() => runAndClose(onOpenProject)}>
            <span class="mi-left"><FolderOpen size={14} /> {t('menu.openFolder')}</span>
            <kbd>{mod}O</kbd>
          </button>

          {#if recentProjects.length > 0}
            <div class="menu-sep"></div>
            <div class="menu-label">{t('menu.openRecent')}</div>
            {#each recentProjects.slice(0, 5) as rec (rec.path)}
              <button
                type="button"
                class="menu-item recent"
                role="menuitem"
                onclick={() => runAndClose(() => onOpenRecent(rec.path))}
                title={rec.path}
              >
                <span class="mi-left truncate">{rec.name}</span>
              </button>
            {/each}
          {/if}

          {#if project}
            <div class="menu-sep"></div>
            <button type="button" class="menu-item" role="menuitem" onclick={() => runAndClose(onCompile)}>
              <span class="mi-left"><Play size={14} /> {t('menu.saveCompile')}</span>
              <kbd>{mod}S</kbd>
            </button>
            <button type="button" class="menu-item" role="menuitem" onclick={() => runAndClose(onOpenMetadata)}>
              <span class="mi-left"><UserSquare2 size={14} /> {t('menu.metadata')}</span>
            </button>
            <button type="button" class="menu-item" role="menuitem" onclick={() => runAndClose(onOpenFormat)}>
              <span class="mi-left"><Sliders size={14} /> {t('menu.formatProfile')}</span>
            </button>
            <button type="button" class="menu-item" role="menuitem" onclick={() => runAndClose(onOpenPromote)}>
              <span class="mi-left"><ArrowUpCircle size={14} /> {t('menu.promote')}</span>
            </button>
            <div class="menu-sep"></div>
            <button type="button" class="menu-item" role="menuitem" onclick={() => runAndClose(onOpenExport)}>
              <span class="mi-left"><FileOutput size={14} /> {t('menu.exportProject')}</span>
              <kbd>{mod}⇧E</kbd>
            </button>
            <div class="menu-sep"></div>
            <button type="button" class="menu-item danger" role="menuitem" onclick={() => runAndClose(onCloseProject)}>
              <span class="mi-left"><XCircle size={14} /> {t('menu.closeProject')}</span>
              <kbd>{mod}W</kbd>
            </button>
          {/if}
        </div>
      {/if}
    </div>

    {#if project}
      <span class="save-badge" class:dirty={isDirty}>
        {isDirty ? t('toolbar.unsaved') : t('toolbar.saved')}
      </span>
    {/if}
  </div>

  <div class="toolbar-group center">
    <div class="mode-switch" role="tablist" aria-label="Editor Mode">
      <button
        type="button"
        role="tab"
        class="mode-btn"
        class:active={editorMode === 'visual'}
        aria-selected={editorMode === 'visual'}
        onclick={() => onModeChange('visual')}
      >
        <BookOpen size={14} strokeWidth={1.75} />
        <span>{t('toolbar.modeVisual')}</span>
      </button>
      <button
        type="button"
        role="tab"
        class="mode-btn"
        class:active={editorMode === 'source'}
        aria-selected={editorMode === 'source'}
        onclick={() => onModeChange('source')}
      >
        <Code2 size={14} strokeWidth={1.75} />
        <span>{t('toolbar.modeSource')}</span>
      </button>
    </div>
  </div>

  <div class="toolbar-group right">
    {#if project}
      <button
        type="button"
        class="toolbar-btn compile-btn"
        onclick={onCompile}
        disabled={isCompiling}
      >
        {#if isCompiling && compileProgress?.is_download}
          <Download size={14} strokeWidth={1.75} />
          <span>{t('toolbar.downloading')}</span>
        {:else if isCompiling}
          <Play size={14} strokeWidth={1.75} />
          <span>{t('toolbar.compiling')}</span>
        {:else}
          <Play size={14} strokeWidth={1.75} />
          <span>{t('toolbar.compile')}</span>
        {/if}
      </button>

      {#if compileResult && !isCompiling}
        <span
          class="status-pill"
          class:success={compileResult.success}
          class:failed={!compileResult.success}
        >
          {#if compileResult.success}
            <CheckCircle2 size={14} strokeWidth={2} />
            <span>
              {t('toolbar.compileSuccess', {
                duration: formatDuration(compileResult.duration_ms),
              })}
            </span>
          {:else}
            <AlertCircle size={14} strokeWidth={2} />
            <span>{t('toolbar.compileFailed', { count: Math.max(errorCount, 1) })}</span>
          {/if}
        </span>
      {/if}

      <button
        type="button"
        class="toolbar-btn"
        class:active={notesOpen}
        onclick={onToggleNotes}
        title={t('toolbar.notes')}
      >
        <StickyNote size={14} strokeWidth={1.75} />
        <span class="hide-md">{t('toolbar.notes')}</span>
      </button>
      <button
        type="button"
        class="toolbar-btn"
        class:active={aidsOpen}
        onclick={onToggleAids}
        title={t('aids.title')}
      >
        <ShieldCheck size={14} strokeWidth={1.75} />
        <span class="hide-md">{t('aids.title')}</span>
      </button>
    {/if}

    <button
      type="button"
      class="toolbar-btn icon-only"
      onclick={onOpenPalette}
      title="Command Palette (⌘K)"
      aria-label="Command Palette"
    >
      <kbd style="font-size: 0.65rem; border: none; background: transparent; padding: 0;">⌘K</kbd>
    </button>

    <button
      type="button"
      class="toolbar-btn"
      class:active={pdfDrawerOpen}
      onclick={onTogglePdfDrawer}
      aria-pressed={pdfDrawerOpen}
    >
      <PanelRight size={14} strokeWidth={1.75} />
      <span class="hide-sm">{t('toolbar.pdfDrawer')}</span>
    </button>

    <button
      type="button"
      class="toolbar-btn icon-only"
      onclick={onOpenSettings}
      aria-label={t('toolbar.settings')}
      title={t('toolbar.settings')}
    >
      <Settings size={15} strokeWidth={1.75} />
    </button>
  </div>
</header>

<style>
  .toolbar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
    padding: 0 var(--space-3);
    height: 48px;
    background-color: var(--color-outer);
    border-bottom: 1px solid var(--color-outer-border);
    color: var(--color-text-on-dark);
    z-index: var(--z-sticky);
    flex-shrink: 0;
  }

  .toolbar-group {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    min-width: 0;
  }

  .file-dropdown-wrap {
    position: relative;
  }

  .brand-btn {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 0.35rem 0.65rem;
    background-color: var(--color-outer-elevated);
    border: 1px solid var(--color-outer-border);
    color: var(--color-text-on-dark);
    font-size: var(--text-sm);
    font-weight: 500;
  }

  .brand-btn:hover {
    opacity: 0.92;
  }

  .brand-logo {
    width: 18px;
    height: 18px;
    object-fit: contain;
    border-radius: 3px;
    background-color: var(--color-page);
  }

  .file-menu {
    position: absolute;
    top: calc(100% + 4px);
    left: 0;
    min-width: 265px;
    padding: 4px 0;
    background-color: var(--color-outer-elevated);
    border: 1px solid var(--color-outer-border);
    box-shadow: var(--shadow-paper);
    z-index: var(--z-modal);
  }

  .menu-item {
    width: 100%;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
    padding: 0.45rem 0.8rem;
    background: transparent;
    border: none;
    color: var(--color-text-on-dark);
    font-size: var(--text-xs);
    text-align: left;
  }

  .menu-item:hover {
    background-color: var(--color-outer);
    color: var(--color-tab-mint);
  }

  .menu-item.danger:hover {
    color: var(--color-tab-pink);
  }

  .mi-left {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
  }

  .truncate {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .menu-item kbd {
    font-family: var(--font-mono);
    font-size: 0.68rem;
    color: var(--color-text-on-dark-muted);
  }

  .menu-sep {
    height: 1px;
    margin: 4px 0;
    background-color: var(--color-outer-border);
  }

  .menu-label {
    padding: 0.2rem 0.8rem;
    font-size: 0.66rem;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--color-text-on-dark-muted);
  }

  .project-name {
    max-width: 190px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .save-badge {
    font-size: var(--text-xs);
    color: var(--color-text-on-dark-muted);
    padding: 0.15rem 0.35rem;
  }

  .save-badge.dirty {
    color: var(--color-tab-cream);
  }

  .mode-switch {
    display: inline-flex;
    border: 1px solid var(--color-outer-border);
    background-color: var(--color-outer-elevated);
  }

  .mode-btn {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    padding: 0.28rem 0.7rem;
    border: none;
    background: transparent;
    color: var(--color-text-on-dark-muted);
    font-size: var(--text-xs);
    font-weight: 600;
    transition: opacity var(--duration-hover) var(--ease-out);
  }

  .mode-btn:hover {
    opacity: 0.9;
  }

  .mode-btn.active {
    background-color: var(--color-page);
    color: var(--color-text);
  }

  .toolbar-btn {
    display: inline-flex;
    align-items: center;
    gap: 0.35rem;
    padding: 0.32rem 0.6rem;
    background-color: transparent;
    border: 1px solid var(--color-outer-border);
    color: var(--color-text-on-dark);
    font-size: var(--text-xs);
    font-weight: 500;
    transition: transform var(--duration-hover) var(--ease-out),
      opacity var(--duration-hover) var(--ease-out);
  }

  .toolbar-btn:hover:not(:disabled) {
    opacity: 0.88;
    transform: translateY(-1px);
  }

  .toolbar-btn:disabled {
    opacity: 0.6;
    cursor: default;
  }

  .toolbar-btn.active {
    background-color: var(--color-tab-mint);
    border-color: var(--color-tab-mint);
    color: var(--color-text);
  }

  .compile-btn {
    background-color: var(--color-outer-elevated);
    border-color: var(--color-tab-mint);
    color: var(--color-tab-mint);
  }

  .icon-only {
    padding: 0.32rem;
  }

  .status-pill {
    display: inline-flex;
    align-items: center;
    gap: 0.25rem;
    font-size: var(--text-xs);
    white-space: nowrap;
  }

  .status-pill.success {
    color: var(--color-tab-mint);
  }

  .status-pill.failed {
    color: var(--color-tab-pink);
  }

  @media (max-width: 1024px) {
    .hide-md,
    .save-badge {
      display: none;
    }
  }

  @media (max-width: 768px) {
    .hide-sm {
      display: none;
    }
  }
</style>

<script lang="ts">
  import { onMount } from 'svelte';
  import { Clock, FilePlus2, FolderOpen } from 'lucide-svelte';
  import logoUrl from './assets/logo.png';
  import {
    closeProject,
    compileActiveProject,
    createFile,
    createFolder,
    deleteEntry,
    getProjectIndex,
    getProjectTree,
    getRecentProjects,
    moveHeadingInOutline,
    onAppMenu,
    onCompileProgress,
    onProjectFileChanged,
    openProject,
    pickProjectFolder,
    readPdfBytes,
    readSectionFile,
    reloadProject,
    renameEntry,
    reorderProjectSections,
    writeSectionFile,
  } from './lib/backend';
  import CommandPalette, { type PaletteEntry } from './lib/components/CommandPalette.svelte';
  import DiagnosticsPanel from './lib/components/DiagnosticsPanel.svelte';
  import ExplorerSidebar from './lib/components/ExplorerSidebar.svelte';
  import FindReplaceModal from './lib/components/FindReplaceModal.svelte';
  import HudBar from './lib/components/HudBar.svelte';
  import NotesPanel from './lib/components/NotesPanel.svelte';
  import OutlinePanel from './lib/components/OutlinePanel.svelte';
  import PdfDrawer from './lib/components/PdfDrawer.svelte';
  import ProjectModals, { type ActiveModal } from './lib/components/ProjectModals.svelte';
  import SettingsModal from './lib/components/SettingsModal.svelte';
  import SourceEditor from './lib/components/SourceEditor.svelte';
  import TabRail from './lib/components/TabRail.svelte';
  import Toolbar from './lib/components/Toolbar.svelte';
  import VisualEditor from './lib/components/VisualEditor.svelte';
  import WritingAidsDrawer, { type AidsTab } from './lib/components/WritingAidsDrawer.svelte';
  import {
    resolveLocale,
    translate,
    type LocalePreference,
    type MessageKey,
  } from './lib/i18n';
  import type {
    CompileDiagnostic,
    CompileProgress,
    CompileResult,
    EditorMode,
    FileTreeNode,
    OutlineItem,
    Project,
    ProjectIndex,
    RecentProject,
    SectionFile,
    ViewGuides,
  } from './lib/types';

  const STORAGE_LOCALE = 'tabulatex.locale';
  const STORAGE_AUTOCOMPILE = 'tabulatex.autoCompile';
  const STORAGE_INPUT_RULES = 'tabulatex.inputRules';
  const STORAGE_PDF_WIDTH = 'tabulatex.pdfWidth';
  const AUTOSAVE_DELAY_MS = 1000;
  const AUTO_COMPILE_DELAY_MS = 1500;

  let localePreference = $state<LocalePreference>(
    (localStorage.getItem(STORAGE_LOCALE) as LocalePreference) || 'auto'
  );
  let autoCompile = $state(localStorage.getItem(STORAGE_AUTOCOMPILE) !== 'false');
  let inputRulesEnabled = $state(localStorage.getItem(STORAGE_INPUT_RULES) !== 'false');
  let pdfDrawerWidth = $state(Number(localStorage.getItem(STORAGE_PDF_WIDTH)) || 560);
  let pdfDrawerOpen = $state(false);
  let pdfExpanded = $state(false);
  let explorerOpen = $state(true);
  let outlineOpen = $state(false);
  let notesOpen = $state(false);
  let aidsOpen = $state(false);
  let aidsTab = $state<AidsTab>('snapshots');
  let paletteOpen = $state(false);
  let findOpen = $state(false);
  let requestedNotePath = $state<string | null>(null);
  let settingsOpen = $state(false);
  let activeModal = $state<ActiveModal>('none');
  let editorMode = $state<EditorMode>('visual');
  let jumpToLine = $state<number | null>(null);

  let visualGuides = $state<ViewGuides>({
    showRuler: false,
    showGrid: false,
    showMargins: false,
  });
  let pdfGuides = $state<ViewGuides>({
    showRuler: false,
    showGrid: false,
    showMargins: false,
  });

  let project = $state<Project | null>(null);
  let projectTree = $state<FileTreeNode[]>([]);
  let projectIndex = $state<ProjectIndex | null>(null);
  let recentProjects = $state<RecentProject[]>([]);

  let activeSection = $state<SectionFile | null>(null);
  let activeFilePath = $state<string | null>(null);
  let activeFileRelative = $state<string | null>(null);
  let activeFileTitle = $state<string>('');

  let editorContent = $state('');
  let isDirty = $state(false);
  let cursorLine = $state(1);
  let cursorCol = $state(1);
  let errorBanner = $state<string | null>(null);

  let isCompiling = $state(false);
  let compileProgress = $state<CompileProgress | null>(null);
  let compileResult = $state<CompileResult | null>(null);
  let lastGoodPdfPath = $state<string | null>(null);
  let lastGoodPdfBytes = $state<Uint8Array | null>(null);
  let pdfIsStale = $state(false);

  let autosaveTimer: ReturnType<typeof setTimeout> | null = null;
  let autoCompileTimer: ReturnType<typeof setTimeout> | null = null;
  let ignoreNextExternalChange = false;

  const locale = $derived(resolveLocale(localePreference));
  const t = (key: MessageKey, params?: Record<string, string | number>) =>
    translate(locale, key, params);

  const isTexFile = $derived(activeFileRelative?.endsWith('.tex') ?? false);
  const activeChapterFolder = $derived.by(() => {
    const m = activeFileRelative?.match(/chapters\/(bab\d+)/i);
    return m ? m[1].toLowerCase() : '';
  });

  const paletteEntries = $derived.by((): PaletteEntry[] => {
    const list: PaletteEntry[] = [
      { id: 'cmd:new', label: t('menu.newProject'), category: 'Action', shortcut: '⌘N', run: () => (activeModal = 'wizard') },
      { id: 'cmd:open', label: t('menu.openFolder'), category: 'Action', shortcut: '⌘O', run: () => void handleOpenFolderDialog() },
      { id: 'cmd:compile', label: t('menu.saveCompile'), category: 'Action', shortcut: '⌘S', run: () => void runCompile() },
      { id: 'cmd:mode', label: t('hud.toggleMode'), category: 'View', shortcut: '⌘E', run: () => (editorMode = editorMode === 'visual' ? 'source' : 'visual') },
      { id: 'cmd:find', label: t('find.title'), category: 'Search', shortcut: '⌘F', run: () => (findOpen = true) },
      { id: 'cmd:outline', label: t('outline.title'), category: 'View', shortcut: '⌘⇧O', run: () => (outlineOpen = !outlineOpen) },
      { id: 'cmd:snap', label: t('aids.snapshots'), category: 'Aids', run: () => { aidsTab = 'snapshots'; aidsOpen = true; } },
      { id: 'cmd:rev', label: t('aids.revisions'), category: 'Aids', run: () => { aidsTab = 'revisions'; aidsOpen = true; } },
      { id: 'cmd:abbr', label: t('aids.abbreviations'), category: 'Aids', run: () => { aidsTab = 'abbreviations'; aidsOpen = true; } },
      { id: 'cmd:spell', label: t('aids.spell'), category: 'Aids', run: () => { aidsTab = 'spell'; aidsOpen = true; } },
      { id: 'cmd:goals', label: t('aids.goals'), category: 'Aids', run: () => { aidsTab = 'goals'; aidsOpen = true; } },
      { id: 'cmd:check', label: t('aids.check'), category: 'Aids', run: () => { aidsTab = 'check'; aidsOpen = true; } },
    ];
    if (project) {
      for (const s of project.section_files) {
        list.push({ id: `sec:${s.id}`, label: s.title, category: 'Section', run: () => void selectSection(s) });
      }
    }
    if (projectIndex) {
      for (const h of projectIndex.outline) {
        list.push({ id: `out:${h.id}`, label: h.title, category: h.kind, run: () => void jumpToFileAndLine(h.file_path, h.line) });
      }
      for (const l of projectIndex.labels) {
        list.push({ id: `lbl:${l.label}`, label: l.label, category: l.group, run: () => void jumpToFileAndLine(l.file_path, l.line) });
      }
      for (const r of projectIndex.references) {
        list.push({ id: `ref:${r.key}`, label: `${r.key} — ${r.author} (${r.year})`, category: 'Bib', run: () => void jumpToFileAndLine('references.bib', 1) });
      }
    }
    return list;
  });

  function setLocalePreference(pref: LocalePreference) {
    localePreference = pref;
    localStorage.setItem(STORAGE_LOCALE, pref);
  }

  function setAutoCompile(enabled: boolean) {
    autoCompile = enabled;
    localStorage.setItem(STORAGE_AUTOCOMPILE, String(enabled));
  }

  function setInputRulesEnabled(enabled: boolean) {
    inputRulesEnabled = enabled;
    localStorage.setItem(STORAGE_INPUT_RULES, String(enabled));
  }

  function setPdfWidth(nextWidth: number) {
    pdfDrawerWidth = nextWidth;
    localStorage.setItem(STORAGE_PDF_WIDTH, String(nextWidth));
  }

  async function refreshRecent() {
    try {
      recentProjects = await getRecentProjects();
    } catch {
      recentProjects = [];
    }
  }

  async function refreshTree() {
    try {
      projectTree = await getProjectTree();
      projectIndex = await getProjectIndex();
    } catch {
      projectTree = [];
      projectIndex = null;
    }
  }

  async function refreshProjectState() {
    if (!project) return;
    try {
      project = await reloadProject();
      await refreshTree();
    } catch (err) {
      errorBanner = String(err);
    }
  }

  async function handleOpenFolderDialog() {
    errorBanner = null;
    const folder = await pickProjectFolder();
    if (!folder) return;
    await loadProject(folder);
  }

  async function loadProject(folderPath: string) {
    errorBanner = null;
    try {
      const opened = await openProject(folderPath);
      await applyOpenedProject(opened, false);
    } catch (err) {
      errorBanner = String(err);
    }
  }

  async function applyOpenedProject(opened: Project, shouldCompile = false) {
    project = opened;
    compileResult = null;
    lastGoodPdfPath = null;
    lastGoodPdfBytes = null;
    pdfIsStale = false;
    pdfExpanded = false;
    await Promise.all([refreshRecent(), refreshTree()]);

    if (opened.section_files.length > 0) {
      await selectSection(opened.section_files[0]);
    } else {
      activeSection = null;
      activeFilePath = null;
      activeFileRelative = null;
      activeFileTitle = '';
      editorContent = '';
    }

    if (shouldCompile) {
      void runCompile();
    }
  }

  async function handleCloseProject() {
    if (isDirty && activeFilePath) {
      await saveActiveFile();
    }
    if (autoCompileTimer) {
      clearTimeout(autoCompileTimer);
      autoCompileTimer = null;
    }
    await closeProject();
    project = null;
    projectTree = [];
    projectIndex = null;
    activeSection = null;
    activeFilePath = null;
    activeFileRelative = null;
    activeFileTitle = '';
    editorContent = '';
    isDirty = false;
    compileResult = null;
    lastGoodPdfPath = null;
    lastGoodPdfBytes = null;
    pdfIsStale = false;
    pdfDrawerOpen = false;
    pdfExpanded = false;
    notesOpen = false;
    outlineOpen = false;
    aidsOpen = false;
    requestedNotePath = null;
    errorBanner = null;
    await refreshRecent();
  }

  async function selectSection(section: SectionFile) {
    if (isDirty && activeFilePath) {
      await saveActiveFile();
    }
    activeSection = section;
    activeFilePath = section.absolute_path;
    activeFileRelative = section.relative_path;
    activeFileTitle = section.title;
    errorBanner = null;
    try {
      editorContent = await readSectionFile(section.absolute_path);
      isDirty = false;
      cursorLine = 1;
      cursorCol = 1;
    } catch (err) {
      errorBanner = String(err);
    }
  }

  async function openExplorerFile(node: FileTreeNode) {
    if (node.is_dir) return;
    if (project) {
      const matchingSection = project.section_files.find(
        (s) => s.relative_path === node.relative_path
      );
      if (matchingSection) {
        await selectSection(matchingSection);
        return;
      }
      if (project.notes.some((n) => n.relative_path === node.relative_path)) {
        requestedNotePath = node.relative_path;
        notesOpen = true;
        return;
      }
    }

    // Open non-Tab text files (main.tex, metadata.tex, style/format.sty, references.bib, etc.)
    if (isDirty && activeFilePath) {
      await saveActiveFile();
    }
    activeSection = null;
    activeFilePath = node.absolute_path;
    activeFileRelative = node.relative_path;
    activeFileTitle = node.name;
    errorBanner = null;
    try {
      editorContent = await readSectionFile(node.absolute_path);
      isDirty = false;
      cursorLine = 1;
      cursorCol = 1;
      if (!node.name.endsWith('.tex')) {
        editorMode = 'source';
      }
    } catch (err) {
      errorBanner = String(err);
    }
  }

  async function handleExplorerCreateFile(relativePath: string) {
    try {
      const createdAbs = await createFile(relativePath, '');
      await refreshProjectState();
      const rel = relativePath.replace(/^\/+/, '');
      await openExplorerFile({
        name: rel.split('/').pop() ?? rel,
        relative_path: rel,
        absolute_path: createdAbs,
        is_dir: false,
        children: [],
      });
    } catch (err) {
      errorBanner = String(err);
    }
  }

  async function handleExplorerCreateFolder(relativePath: string) {
    try {
      await createFolder(relativePath);
      await refreshProjectState();
    } catch (err) {
      errorBanner = String(err);
    }
  }

  async function handleExplorerRename(fromRelative: string, toRelative: string) {
    try {
      await renameEntry(fromRelative, toRelative);
      await refreshProjectState();
    } catch (err) {
      errorBanner = String(err);
    }
  }

  async function handleExplorerDelete(node: FileTreeNode) {
    try {
      await deleteEntry(node.relative_path);
      if (activeFilePath === node.absolute_path) {
        activeSection = null;
        activeFilePath = null;
        activeFileRelative = null;
        activeFileTitle = '';
        editorContent = '';
      }
      await refreshProjectState();
    } catch (err) {
      errorBanner = String(err);
    }
  }

  async function handleReorderTabs(fromRelative: string, toRelative: string) {
    if (!project) return;
    errorBanner = null;
    try {
      ignoreNextExternalChange = true;
      const updated = await reorderProjectSections(fromRelative, toRelative);
      project = updated;
      // If main.tex is currently open in the editor, reload its updated content too
      if (activeFilePath === updated.main_file) {
        editorContent = await readSectionFile(updated.main_file);
        isDirty = false;
      }
      setTimeout(() => {
        ignoreNextExternalChange = false;
      }, 400);
      void runCompile();
    } catch (err) {
      ignoreNextExternalChange = false;
      errorBanner = String(err);
    }
  }

  async function saveActiveFile() {
    if (!activeFilePath) return;
    ignoreNextExternalChange = true;
    await writeSectionFile(activeFilePath, editorContent);
    isDirty = false;
    if (
      project &&
      (activeFilePath === project.main_file ||
        activeFileRelative === 'metadata.tex' ||
        activeFileRelative === 'style/format.sty')
    ) {
      await refreshProjectState();
    } else if (project) {
      projectIndex = await getProjectIndex().catch(() => projectIndex);
    }
    setTimeout(() => {
      ignoreNextExternalChange = false;
    }, 400);
  }

  function scheduleAutosave() {
    if (autosaveTimer) clearTimeout(autosaveTimer);
    autosaveTimer = setTimeout(() => {
      if (isDirty) void saveActiveFile();
    }, AUTOSAVE_DELAY_MS);
  }

  function scheduleAutoCompile() {
    if (!autoCompile || !project) return;
    if (autoCompileTimer) clearTimeout(autoCompileTimer);
    autoCompileTimer = setTimeout(() => {
      void runCompile();
    }, AUTO_COMPILE_DELAY_MS);
  }

  async function runCompile() {
    if (!project) return;
    if (autosaveTimer) {
      clearTimeout(autosaveTimer);
      autosaveTimer = null;
    }
    if (autoCompileTimer) {
      clearTimeout(autoCompileTimer);
      autoCompileTimer = null;
    }
    try {
      if (isDirty && activeFilePath) {
        await saveActiveFile();
      }
      isCompiling = true;
      compileProgress = null;
      const result = await compileActiveProject();
      if (!result) return;
      compileResult = result;
      if (result.success && result.pdf_path) {
        lastGoodPdfPath = result.pdf_path;
        lastGoodPdfBytes = await readPdfBytes(result.pdf_path);
        pdfIsStale = false;
        pdfDrawerOpen = true;
      } else if (lastGoodPdfBytes) {
        pdfIsStale = true;
      }
    } catch (err) {
      errorBanner = String(err);
    } finally {
      isCompiling = false;
      compileProgress = null;
    }
  }

  function handleSourceChange(nextContent: string) {
    editorContent = nextContent;
    isDirty = true;
    scheduleAutosave();
    scheduleAutoCompile();
  }

  function handleVisualSourceChange(nextSource: string) {
    editorContent = nextSource;
    isDirty = true;
    scheduleAutosave();
    scheduleAutoCompile();
  }

  async function jumpToFileAndLine(filePath: string, line: number) {
    if (!project) return;
    const normalized = filePath.replace(/^\.\//, '');
    const match = project.section_files.find(
      (s) =>
        s.relative_path === normalized ||
        s.relative_path.endsWith(`/${normalized}`) ||
        s.relative_path === `${normalized}.tex`
    );
    if (match && match.id !== activeSection?.id) {
      await selectSection(match);
    } else if (!match) {
      const sep = project.root.endsWith('/') || project.root.endsWith('\\') ? '' : '/';
      await openExplorerFile({
        name: normalized.split('/').pop() ?? normalized,
        relative_path: normalized,
        absolute_path: `${project.root}${sep}${normalized}`,
        is_dir: false,
        children: [],
      });
    }
    jumpToLine = null;
    requestAnimationFrame(() => {
      jumpToLine = Math.max(1, line);
    });
  }

  async function jumpToDiagnostic(diag: CompileDiagnostic) {
    editorMode = 'source';
    await jumpToFileAndLine(diag.file ?? project?.main_file_relative ?? 'main.tex', diag.line ?? 1);
  }

  async function handleMoveOutlineHeading(from: OutlineItem, to: OutlineItem) {
    try {
      projectIndex = await moveHeadingInOutline(from.file_path, from.line, to.file_path, to.line);
      if (activeFileRelative === from.file_path || activeFileRelative === to.file_path) {
        if (activeFilePath) {
          editorContent = await readSectionFile(activeFilePath);
          isDirty = false;
        }
      }
      scheduleAutoCompile();
    } catch (err) {
      errorBanner = String(err);
    }
  }

  function handleMenuAction(id: string) {
    switch (id) {
      case 'menu:new-project':
        activeModal = 'wizard';
        break;
      case 'menu:open-project':
        void handleOpenFolderDialog();
        break;
      case 'menu:save-compile':
        void runCompile();
        break;
      case 'menu:export-pdf':
      case 'menu:export-project':
        if (project) activeModal = 'export';
        break;
      case 'menu:close-project':
        if (project) void handleCloseProject();
        break;
      case 'menu:toggle-mode':
        editorMode = editorMode === 'visual' ? 'source' : 'visual';
        break;
      case 'menu:toggle-explorer':
        if (project) explorerOpen = !explorerOpen;
        break;
      case 'menu:toggle-notes':
        if (project) notesOpen = !notesOpen;
        break;
      case 'menu:toggle-pdf':
        pdfDrawerOpen = !pdfDrawerOpen;
        if (!pdfDrawerOpen) pdfExpanded = false;
        break;
    }
  }

  function handleGlobalKeydown(event: KeyboardEvent) {
    const isMod = event.metaKey || event.ctrlKey;
    if (!isMod) return;

    const key = event.key.toLowerCase();
    if (key === 's') {
      event.preventDefault();
      void runCompile();
    } else if (key === 'e' && !event.shiftKey) {
      event.preventDefault();
      editorMode = editorMode === 'visual' ? 'source' : 'visual';
    } else if (key === 'e' && event.shiftKey) {
      event.preventDefault();
      if (project) activeModal = 'export';
    } else if (event.key === '\\') {
      event.preventDefault();
      pdfDrawerOpen = !pdfDrawerOpen;
      if (!pdfDrawerOpen) pdfExpanded = false;
    } else if (key === 'b') {
      event.preventDefault();
      if (project) explorerOpen = !explorerOpen;
    } else if (key === 'k') {
      event.preventDefault();
      paletteOpen = !paletteOpen;
    } else if (key === 'f') {
      event.preventDefault();
      if (project) findOpen = true;
    } else if (key === 'o' && event.shiftKey) {
      event.preventDefault();
      if (project) outlineOpen = !outlineOpen;
    } else if (key === 'o') {
      event.preventDefault();
      void handleOpenFolderDialog();
    } else if (key === 'n' && !event.shiftKey) {
      event.preventDefault();
      activeModal = 'wizard';
    } else if (key === 'n' && event.shiftKey) {
      event.preventDefault();
      if (project) notesOpen = !notesOpen;
    } else if (key === 'w' && project) {
      event.preventDefault();
      void handleCloseProject();
    }
  }

  onMount(() => {
    void refreshRecent();

    let unlistenProgress = () => {};
    let unlistenWatch = () => {};
    let unlistenMenu = () => {};

    void onCompileProgress((progress) => {
      compileProgress = progress;
    }).then((fn) => {
      unlistenProgress = fn;
    });

    void onProjectFileChanged((ev) => {
      if (ignoreNextExternalChange) return;
      void refreshTree();
      if (activeFilePath && ev.paths.some((p) => p === activeFilePath)) {
        void readSectionFile(activeFilePath).then((fresh) => {
          editorContent = fresh;
          isDirty = false;
        });
      }
    }).then((fn) => {
      unlistenWatch = fn;
    });

    void onAppMenu((id) => handleMenuAction(id)).then((fn) => {
      unlistenMenu = fn;
    });

    return () => {
      if (autosaveTimer) clearTimeout(autosaveTimer);
      if (autoCompileTimer) clearTimeout(autoCompileTimer);
      unlistenProgress();
      unlistenWatch();
      unlistenMenu();
    };
  });
</script>

<svelte:window onkeydown={handleGlobalKeydown} />

<div class="app-shell">
  <Toolbar
    {locale}
    {project}
    {recentProjects}
    {editorMode}
    {isDirty}
    {isCompiling}
    {compileProgress}
    {compileResult}
    {explorerOpen}
    {outlineOpen}
    {notesOpen}
    {aidsOpen}
    {pdfDrawerOpen}
    onModeChange={(mode) => (editorMode = mode)}
    onNewProject={() => (activeModal = 'wizard')}
    onOpenProject={handleOpenFolderDialog}
    onOpenRecent={(path) => void loadProject(path)}
    onCloseProject={handleCloseProject}
    onOpenMetadata={() => (activeModal = 'metadata')}
    onOpenFormat={() => (activeModal = 'format')}
    onOpenPromote={() => (activeModal = 'promote')}
    onOpenExport={() => (activeModal = 'export')}
    onOpenFind={() => (findOpen = true)}
    onOpenPalette={() => (paletteOpen = true)}
    onCompile={runCompile}
    onToggleExplorer={() => (explorerOpen = !explorerOpen)}
    onToggleOutline={() => (outlineOpen = !outlineOpen)}
    onToggleNotes={() => (notesOpen = !notesOpen)}
    onToggleAids={() => (aidsOpen = !aidsOpen)}
    onTogglePdfDrawer={() => {
      pdfDrawerOpen = !pdfDrawerOpen;
      if (!pdfDrawerOpen) pdfExpanded = false;
    }}
    onOpenSettings={() => (settingsOpen = true)}
  />

  <div class="workspace-row">
    {#if !pdfExpanded}
      <ExplorerSidebar
        {locale}
        open={explorerOpen}
        {project}
        tree={projectTree}
        activePath={activeFilePath}
        onOpenFile={openExplorerFile}
        onCreateFile={handleExplorerCreateFile}
        onCreateFolder={handleExplorerCreateFolder}
        onRename={handleExplorerRename}
        onDelete={handleExplorerDelete}
        onRefresh={refreshProjectState}
        onOpenNotesPanel={() => (notesOpen = true)}
      />

      {#if project}
        <OutlinePanel
          {locale}
          open={outlineOpen}
          items={projectIndex?.outline ?? []}
          onJump={(item) => void jumpToFileAndLine(item.file_path, item.line)}
          onMoveHeading={(from, to) => void handleMoveOutlineHeading(from, to)}
          onClose={() => (outlineOpen = false)}
        />
      {/if}

      <main class="notebook-stage">
        <div class="notebook-assembly">
          <div class="paper-sheet">
            <div class="binder-holes" aria-hidden="true">
              <span class="hole"></span>
              <span class="hole"></span>
              <span class="hole"></span>
            </div>

            <div class="paper-content">
              {#if errorBanner}
                <div class="error-banner" role="alert">{errorBanner}</div>
              {/if}

              {#if !project}
                <div class="welcome">
                  <div class="welcome-mark">
                    <img src={logoUrl} alt="TaBuLaTeX logo" class="welcome-logo" />
                  </div>
                  <h1>{t('welcome.title')}</h1>
                  <p class="welcome-desc">{t('welcome.description')}</p>

                  <div class="welcome-actions">
                    <button
                      type="button"
                      class="btn-primary"
                      onclick={() => (activeModal = 'wizard')}
                    >
                      <FilePlus2 size={16} strokeWidth={1.75} />
                      <span>{t('welcome.newProject')}</span>
                    </button>
                    <button
                      type="button"
                      class="btn-secondary"
                      onclick={handleOpenFolderDialog}
                    >
                      <FolderOpen size={16} strokeWidth={1.75} />
                      <span>{t('welcome.openFolder')}</span>
                    </button>
                  </div>

                  <div class="recent-section">
                    <h2>{t('welcome.recentTitle')}</h2>
                    {#if recentProjects.length === 0}
                      <p class="recent-empty">{t('welcome.noRecent')}</p>
                    {:else}
                      <ul class="recent-list">
                        {#each recentProjects as item (item.path)}
                          <li>
                            <button
                              type="button"
                              class="recent-item"
                              onclick={() => loadProject(item.path)}
                            >
                              <Clock size={14} strokeWidth={1.75} />
                              <span class="recent-name">{item.name}</span>
                              <span class="recent-path">{item.path}</span>
                            </button>
                          </li>
                        {/each}
                      </ul>
                    {/if}
                  </div>
                </div>
              {:else if !activeFilePath}
                <div class="empty-section">{t('editor.selectSection')}</div>
              {:else}
                <div class="section-header">
                  <span class="section-title">{activeFileTitle}</span>
                  <span class="section-path">{activeFileRelative}</span>
                </div>

                {#if editorMode === 'visual' && isTexFile}
                  <VisualEditor
                    {locale}
                    source={editorContent}
                    metadata={project.metadata}
                    formatProfile={project.format_profile}
                    chapterFolder={activeChapterFolder}
                    {inputRulesEnabled}
                    guides={visualGuides}
                    onGuidesChange={(g) => (visualGuides = g)}
                    onOpenMetadata={() => (activeModal = 'metadata')}
                    onSourceChange={handleVisualSourceChange}
                  />
                {:else}
                  {#if editorMode === 'visual' && !isTexFile}
                    <div class="info-notice">{t('visual.nonTexNotice')}</div>
                  {/if}
                  <SourceEditor
                    content={editorContent}
                    ariaLabel={activeFileRelative ?? 'editor'}
                    {projectIndex}
                    {jumpToLine}
                    onChange={handleSourceChange}
                    onCursorChange={(line, col) => {
                      cursorLine = line;
                      cursorCol = col;
                    }}
                  />
                {/if}

                <DiagnosticsPanel
                  {locale}
                  result={compileResult}
                  onJumpToDiagnostic={jumpToDiagnostic}
                />
              {/if}
            </div>
          </div>

          <TabRail
            {locale}
            sections={project?.section_files ?? []}
            activeId={activeSection?.id ?? null}
            onSelect={selectSection}
            onReorder={handleReorderTabs}
          />
        </div>
      </main>

      {#if project}
        <NotesPanel
          {locale}
          open={notesOpen}
          notes={project.notes}
          {requestedNotePath}
          onNotesMutated={refreshProjectState}
          onClose={() => (notesOpen = false)}
        />

        <WritingAidsDrawer
          {locale}
          open={aidsOpen}
          activeTab={aidsTab}
          {project}
          {activeFileRelative}
          activeFileContent={editorContent}
          onTabChange={(tab) => (aidsTab = tab)}
          onJumpToFileLine={(fp, ln) => {
            editorMode = 'source';
            void jumpToFileAndLine(fp, ln);
          }}
          onApplyTextReplacement={(oldTxt, newTxt) => {
            const next = editorContent.replace(oldTxt, newTxt);
            if (next !== editorContent) handleSourceChange(next);
          }}
          onProjectMutated={refreshProjectState}
          onClose={() => (aidsOpen = false)}
        />
      {/if}
    {/if}

    <PdfDrawer
      {locale}
      open={pdfDrawerOpen}
      expanded={pdfExpanded}
      pdfBytes={lastGoodPdfBytes}
      isStale={pdfIsStale}
      width={pdfDrawerWidth}
      formatProfile={project?.format_profile ?? {
        paper: 'a4paper',
        margin_top_cm: 4,
        margin_left_cm: 4,
        margin_bottom_cm: 3,
        margin_right_cm: 3,
        font_family: 'TeX Gyre Termes',
        font_size_pt: 12,
        line_spacing: 1.5,
        paragraph_indent_cm: 1,
        bib_style: 'apa',
      }}
      guides={pdfGuides}
      onGuidesChange={(g) => (pdfGuides = g)}
      onWidthChange={setPdfWidth}
      onToggleExpand={() => (pdfExpanded = !pdfExpanded)}
      onClose={() => {
        pdfDrawerOpen = false;
        pdfExpanded = false;
      }}
    />
  </div>

  <HudBar {locale} {activeSection} {cursorLine} {cursorCol} />

  <SettingsModal
    {locale}
    open={settingsOpen}
    {localePreference}
    {autoCompile}
    {inputRulesEnabled}
    onLocaleChange={setLocalePreference}
    onAutoCompileChange={setAutoCompile}
    onInputRulesChange={setInputRulesEnabled}
    onClose={() => (settingsOpen = false)}
  />

  <CommandPalette
    {locale}
    open={paletteOpen}
    entries={paletteEntries}
    onClose={() => (paletteOpen = false)}
  />

  <FindReplaceModal
    {locale}
    open={findOpen}
    {activeFileRelative}
    onJumpMatch={(fp, ln) => {
      editorMode = 'source';
      void jumpToFileAndLine(fp, ln);
    }}
    onProjectMutated={refreshProjectState}
    onClose={() => (findOpen = false)}
  />

  <ProjectModals
    {locale}
    modal={activeModal}
    {project}
    lastPdfPath={lastGoodPdfPath}
    onProjectOpened={(opened, shouldCompile) => void applyOpenedProject(opened, shouldCompile)}
    onClose={() => (activeModal = 'none')}
  />
</div>

<style>
  .app-shell {
    display: flex;
    flex-direction: column;
    height: 100dvh;
    min-height: 100dvh;
    background-color: var(--color-outer);
    overflow: hidden;
  }

  .workspace-row {
    flex: 1;
    display: flex;
    min-height: 0;
    overflow: hidden;
  }

  .notebook-stage {
    flex: 1;
    display: flex;
    justify-content: center;
    padding: var(--space-4) var(--space-4) var(--space-3);
    min-width: 0;
    overflow: hidden;
  }

  .notebook-assembly {
    display: flex;
    align-items: stretch;
    width: 100%;
    max-width: 980px;
    min-height: 0;
  }

  .paper-sheet {
    position: relative;
    flex: 1;
    display: flex;
    background-color: var(--color-page);
    color: var(--color-text);
    box-shadow: var(--shadow-paper);
    min-width: 0;
    min-height: 0;
    overflow: hidden;
  }

  .binder-holes {
    display: flex;
    flex-direction: column;
    justify-content: space-evenly;
    align-items: center;
    width: 34px;
    flex-shrink: 0;
    border-right: 1px solid var(--color-border);
    background-color: var(--color-page-subtle);
  }

  .hole {
    width: 13px;
    height: 13px;
    border-radius: 50%;
    background-color: var(--color-outer);
    box-shadow: inset 1px 1px 3px rgba(26, 26, 26, 0.45);
  }

  .paper-content {
    flex: 1;
    display: flex;
    flex-direction: column;
    min-width: 0;
    min-height: 0;
  }

  .error-banner {
    padding: var(--space-2) var(--space-4);
    background-color: var(--color-error-bg);
    color: var(--color-error);
    font-size: var(--text-xs);
    border-bottom: 1px solid var(--color-border);
  }

  .info-notice {
    padding: 0.3rem var(--space-4);
    background-color: var(--color-warning-bg);
    color: var(--color-warning);
    font-size: var(--text-xs);
    border-bottom: 1px solid var(--color-border);
  }

  .welcome {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    justify-content: center;
    gap: var(--space-4);
    padding: var(--space-6);
    max-width: var(--measure);
    margin: 0 auto;
    overflow-y: auto;
  }

  .welcome-mark {
    color: var(--color-text-muted);
  }

  .welcome-logo {
    width: 72px;
    height: 72px;
    object-fit: contain;
  }

  .welcome h1 {
    margin: 0;
    font-family: var(--font-display);
    font-size: var(--text-h1);
    font-weight: 700;
    letter-spacing: -0.02em;
    line-height: 1.15;
  }

  .welcome-desc {
    margin: 0;
    font-family: var(--font-body);
    font-size: var(--text-body);
    line-height: var(--line-height-body);
    color: var(--color-text-muted);
  }

  .welcome-actions {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-3);
  }

  .recent-section {
    width: 100%;
    margin-top: var(--space-3);
    padding-top: var(--space-4);
    border-top: 1px solid var(--color-border);
  }

  .recent-section h2 {
    margin: 0 0 var(--space-2);
    font-family: var(--font-accent);
    font-size: var(--text-xs);
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--color-text-muted);
  }

  .recent-empty {
    margin: 0;
    font-size: var(--text-sm);
    color: var(--color-text-muted);
  }

  .recent-list {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
  }

  .recent-item {
    width: 100%;
    display: flex;
    align-items: center;
    gap: var(--space-2);
    padding: 0.45rem 0.6rem;
    background: transparent;
    border: 1px solid transparent;
    text-align: left;
    font-size: var(--text-sm);
    transition: opacity var(--duration-hover) var(--ease-out);
  }

  .recent-item:hover {
    border-color: var(--color-border);
    opacity: 0.85;
  }

  .recent-name {
    font-weight: 600;
    flex-shrink: 0;
  }

  .recent-path {
    font-family: var(--font-mono);
    font-size: var(--text-xs);
    color: var(--color-text-muted);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .section-header {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: var(--space-3);
    padding: var(--space-3) var(--space-5);
    border-bottom: 1px solid var(--color-border);
    flex-shrink: 0;
  }

  .section-title {
    font-family: var(--font-display);
    font-size: var(--text-h2);
    font-weight: 700;
    letter-spacing: -0.01em;
  }

  .section-path {
    font-family: var(--font-mono);
    font-size: var(--text-xs);
    color: var(--color-text-muted);
  }

  .empty-section {
    flex: 1;
    display: flex;
    align-items: center;
    justify-content: center;
    color: var(--color-text-muted);
    font-size: var(--text-sm);
  }

  @media (max-width: 768px) {
    .notebook-stage {
      padding: var(--space-2);
    }

    .notebook-assembly {
      flex-direction: column-reverse;
    }

    .binder-holes {
      display: none;
    }
  }
</style>

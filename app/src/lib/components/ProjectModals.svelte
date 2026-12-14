<script lang="ts">
  import { FolderOpen, X } from 'lucide-svelte';
  import {
    createNewProject,
    exportProjectCleanFolder,
    exportProjectCleanZip,
    exportProjectPdf,
    getExportPlan,
    getPromotePreview,
    importDocxProject,
    importTemplateProject,
    pickDocxFile,
    pickProjectFolder,
    pickSaveFile,
    previewLayout,
    promoteActiveProposal,
    saveFormatProfile,
    saveProjectMetadata,
  } from '../backend';
  import type { Locale, MessageKey } from '../i18n';
  import { translate } from '../i18n';
  import type {
    ExportPlan,
    FormatProfile,
    Project,
    ProjectMetadata,
    ProjectTemplateKind,
    PromotePreview,
  } from '../types';

  export type ActiveModal = 'none' | 'wizard' | 'metadata' | 'format' | 'promote' | 'export';

  interface Props {
    locale: Locale;
    modal: ActiveModal;
    project: Project | null;
    lastPdfPath: string | null;
    onProjectOpened: (project: Project, shouldCompile?: boolean) => void;
    onClose: () => void;
  }

  let { locale, modal, project, lastPdfPath, onProjectOpened, onClose }: Props = $props();

  const t = (key: MessageKey, params?: Record<string, string | number>) =>
    translate(locale, key, params);

  const defaultMetadata = (): ProjectMetadata => ({
    doc_type: 'Skripsi',
    title: 'Perancangan Sistem Informasi Akademik',
    title_en: 'Design of an Academic Information System',
    author: 'Nama Mahasiswa',
    student_id: '2026010001',
    study_program: 'Teknik Informatika',
    faculty: 'Fakultas Ilmu Komputer',
    university: 'Universitas Contoh Indonesia',
    supervisor_1: 'Dr. Pembimbing Pertama, M.Kom.',
    supervisor_2: 'Pembimbing Kedua, S.Kom., M.T.',
    year: '2026',
    city: 'Jakarta',
    logo_path: 'figures/shared/logo-universitas.png',
  });

  const defaultFormat = (): FormatProfile => ({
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
  });

  let wizardChoice = $state<'blank' | 'proposal' | 'skripsi' | 'import' | 'docx'>('skripsi');
  let folderName = $state('skripsi-baru');
  let parentDir = $state('');
  let templateSourceDir = $state('');
  let docxFilePath = $state('');
  let docxTargetKind = $state<'proposal' | 'skripsi'>('skripsi');
  let includeBib = $state(true);
  let includeFigures = $state(true);
  let treePreview = $state<string[]>([]);

  let metaForm = $state<ProjectMetadata>(defaultMetadata());
  let formatForm = $state<FormatProfile>(defaultFormat());
  let promotePreview = $state<PromotePreview | null>(null);
  let exportPlan = $state<ExportPlan | null>(null);
  let statusMsg = $state<string | null>(null);
  let errorMsg = $state<string | null>(null);
  let busy = $state(false);

  $effect(() => {
    statusMsg = null;
    errorMsg = null;
    if (modal === 'metadata' && project) {
      metaForm = project.metadata ? { ...project.metadata } : defaultMetadata();
    } else if (modal === 'format' && project) {
      formatForm = { ...project.format_profile };
    } else if (modal === 'promote' && project) {
      void getPromotePreview()
        .then((p) => (promotePreview = p))
        .catch((e) => (errorMsg = String(e)));
    } else if (modal === 'export' && project) {
      void getExportPlan()
        .then((p) => (exportPlan = p))
        .catch((e) => (errorMsg = String(e)));
    } else if (modal === 'wizard') {
      metaForm = defaultMetadata();
    }
  });

  $effect(() => {
    if (modal === 'wizard' && wizardChoice !== 'import' && wizardChoice !== 'docx') {
      void previewLayout(wizardChoice as ProjectTemplateKind, includeBib, includeFigures)
        .then((lines) => (treePreview = lines))
        .catch(() => (treePreview = []));
    }
  });

  async function chooseDocxFile() {
    const picked = await pickDocxFile();
    if (picked) docxFilePath = picked;
  }

  async function chooseParentDir() {
    const picked = await pickProjectFolder('Choose Location');
    if (picked) parentDir = picked;
  }

  async function chooseTemplateSource() {
    const picked = await pickProjectFolder('Select University Template Folder');
    if (picked) templateSourceDir = picked;
  }

  async function submitWizard() {
    errorMsg = null;
    if (!parentDir.trim() || !folderName.trim()) {
      errorMsg = 'Please choose a folder name and save location.';
      return;
    }
    busy = true;
    try {
      let opened: Project;
      if (wizardChoice === 'docx') {
        if (!docxFilePath.trim()) {
          errorMsg = 'Please select a .docx Word file.';
          return;
        }
        const report = await importDocxProject({
          docxPath: docxFilePath,
          parentDir,
          folderName: folderName.trim(),
          kind: docxTargetKind,
          metadata: metaForm,
        });
        const { openProject } = await import('../backend');
        opened = await openProject(report.project_root);
      } else if (wizardChoice === 'import') {
        if (!templateSourceDir.trim()) {
          errorMsg = 'Please select the university template source folder.';
          return;
        }
        const sep = parentDir.endsWith('/') || parentDir.endsWith('\\') ? '' : '/';
        opened = await importTemplateProject(
          templateSourceDir,
          `${parentDir}${sep}${folderName.trim()}`,
          metaForm
        );
      } else {
        opened = await createNewProject({
          parent_dir: parentDir,
          folder_name: folderName.trim(),
          kind: wizardChoice,
          include_bib: includeBib,
          include_figures: includeFigures,
          metadata: metaForm,
          format: defaultFormat(),
        });
      }
      onProjectOpened(opened, false);
      onClose();
    } catch (e) {
      errorMsg = String(e);
    } finally {
      busy = false;
    }
  }

  async function submitMetadata() {
    errorMsg = null;
    busy = true;
    try {
      const updated = await saveProjectMetadata(metaForm);
      onProjectOpened(updated, true);
      onClose();
    } catch (e) {
      errorMsg = String(e);
    } finally {
      busy = false;
    }
  }

  async function submitFormat() {
    errorMsg = null;
    busy = true;
    try {
      const updated = await saveFormatProfile(formatForm);
      onProjectOpened(updated, true);
      onClose();
    } catch (e) {
      errorMsg = String(e);
    } finally {
      busy = false;
    }
  }

  async function submitPromote() {
    errorMsg = null;
    busy = true;
    try {
      const updated = await promoteActiveProposal();
      onProjectOpened(updated, true);
      onClose();
    } catch (e) {
      errorMsg = String(e);
    } finally {
      busy = false;
    }
  }

  async function handleExportPdf() {
    if (!lastPdfPath || !exportPlan) {
      errorMsg = t('export.noPdf');
      return;
    }
    const dest = await pickSaveFile(exportPlan.suggested_pdf_name, 'PDF Document', ['pdf']);
    if (!dest) return;
    try {
      await exportProjectPdf(lastPdfPath, dest);
      statusMsg = `${t('export.done')} (${dest})`;
    } catch (e) {
      errorMsg = String(e);
    }
  }

  async function handleExportZip() {
    if (!project) return;
    const dest = await pickSaveFile(`${project.name}-clean.zip`, 'Zip Archive', ['zip']);
    if (!dest) return;
    try {
      await exportProjectCleanZip(dest);
      statusMsg = `${t('export.done')} (${dest})`;
    } catch (e) {
      errorMsg = String(e);
    }
  }

  async function handleExportFolder() {
    const dest = await pickProjectFolder('Choose Clean Export Destination Folder');
    if (!dest) return;
    try {
      await exportProjectCleanFolder(dest);
      statusMsg = `${t('export.done')} (${dest})`;
    } catch (e) {
      errorMsg = String(e);
    }
  }
</script>

{#if modal !== 'none'}
  <div class="backdrop" role="presentation" onclick={onClose}>
    <div
      class="card"
      role="dialog"
      aria-modal="true"
      tabindex="-1"
      onclick={(e) => e.stopPropagation()}
      onkeydown={(e) => {
        if (e.key === 'Escape') onClose();
      }}
    >
      <div class="card-head">
        <h2>
          {#if modal === 'wizard'}{t('wizard.title')}
          {:else if modal === 'metadata'}{t('metadata.title')}
          {:else if modal === 'format'}{t('format.title')}
          {:else if modal === 'promote'}{t('promote.title')}
          {:else if modal === 'export'}{t('export.title')}
          {/if}
        </h2>
        <button type="button" class="xbtn" onclick={onClose} aria-label={t('settings.close')}>
          <X size={16} />
        </button>
      </div>

      <div class="card-body">
        {#if errorMsg}
          <div class="alert err">{errorMsg}</div>
        {/if}
        {#if statusMsg}
          <div class="alert ok">{statusMsg}</div>
        {/if}

        {#if modal === 'wizard'}
          <div class="choice-grid">
            {#each [
              ['skripsi', t('wizard.skripsi'), t('wizard.skripsiDesc')],
              ['proposal', t('wizard.proposal'), t('wizard.proposalDesc')],
              ['blank', t('wizard.blank'), t('wizard.blankDesc')],
              ['import', t('wizard.import'), t('wizard.importDesc')],
              ['docx', t('wizard.docx'), t('wizard.docxDesc')],
            ] as [key, label, desc] (key)}
              <button
                type="button"
                class="choice-card"
                class:selected={wizardChoice === key}
                onclick={() => (wizardChoice = key as 'blank' | 'proposal' | 'skripsi' | 'import' | 'docx')}
              >
                <strong>{label}</strong>
                <span>{desc}</span>
              </button>
            {/each}
          </div>

          <div class="form-grid">
            <label class="f">
              <span>{t('wizard.folderName')}</span>
              <input type="text" bind:value={folderName} />
            </label>
            <label class="f">
              <span>{t('wizard.parentDir')}</span>
              <div class="pick-row">
                <input type="text" bind:value={parentDir} placeholder="/Users/..." />
                <button type="button" class="btn-secondary" onclick={chooseParentDir}>
                  <FolderOpen size={14} /> {t('wizard.chooseFolder')}
                </button>
              </div>
            </label>
          </div>

          {#if wizardChoice === 'import'}
            <label class="f">
              <span>{t('wizard.templateSource')}</span>
              <div class="pick-row">
                <input type="text" bind:value={templateSourceDir} placeholder="/path/to/template" />
                <button type="button" class="btn-secondary" onclick={chooseTemplateSource}>
                  <FolderOpen size={14} /> {t('wizard.chooseFolder')}
                </button>
              </div>
            </label>
          {/if}

          {#if wizardChoice === 'docx'}
            <label class="f">
              <span>Word Draft (.docx)</span>
              <div class="pick-row">
                <input type="text" bind:value={docxFilePath} placeholder="/path/to/draft.docx" />
                <button type="button" class="btn-secondary" onclick={chooseDocxFile}>
                  <FolderOpen size={14} /> {t('wizard.chooseFolder')}
                </button>
              </div>
            </label>
            <label class="f">
              <span>Target Template</span>
              <select bind:value={docxTargetKind}>
                <option value="skripsi">Skripsi</option>
                <option value="proposal">Proposal Skripsi</option>
              </select>
            </label>
          {/if}

          {#if wizardChoice === 'blank'}
            <div class="checks">
              <label><input type="checkbox" bind:checked={includeBib} /> {t('wizard.includeBib')}</label>
              <label><input type="checkbox" bind:checked={includeFigures} /> {t('wizard.includeFigures')}</label>
            </div>
          {/if}

          {#if wizardChoice !== 'blank'}
            <div class="form-grid">
              <label class="f"><span>{t('metadata.docTitle')}</span><input bind:value={metaForm.title} /></label>
              <label class="f"><span>{t('metadata.author')}</span><input bind:value={metaForm.author} /></label>
              <label class="f"><span>{t('metadata.studentId')}</span><input bind:value={metaForm.student_id} /></label>
              <label class="f"><span>{t('metadata.university')}</span><input bind:value={metaForm.university} /></label>
            </div>
          {/if}

          {#if wizardChoice !== 'import' && wizardChoice !== 'docx' && treePreview.length > 0}
            <div class="preview-box">
              <div class="preview-title">{t('wizard.previewTree')}</div>
              <pre>{treePreview.join('\n')}</pre>
            </div>
          {/if}

          <div class="foot">
            <button type="button" class="btn-primary" disabled={busy} onclick={submitWizard}>
              {t('wizard.create')}
            </button>
          </div>
        {:else if modal === 'metadata'}
          <div class="form-grid">
            <label class="f"><span>{t('metadata.docType')}</span><input bind:value={metaForm.doc_type} /></label>
            <label class="f"><span>{t('metadata.year')}</span><input bind:value={metaForm.year} /></label>
            <label class="f full"><span>{t('metadata.docTitle')}</span><input bind:value={metaForm.title} /></label>
            <label class="f full"><span>{t('metadata.docTitleEn')}</span><input bind:value={metaForm.title_en} /></label>
            <label class="f"><span>{t('metadata.author')}</span><input bind:value={metaForm.author} /></label>
            <label class="f"><span>{t('metadata.studentId')}</span><input bind:value={metaForm.student_id} /></label>
            <label class="f"><span>{t('metadata.studyProgram')}</span><input bind:value={metaForm.study_program} /></label>
            <label class="f"><span>{t('metadata.faculty')}</span><input bind:value={metaForm.faculty} /></label>
            <label class="f"><span>{t('metadata.university')}</span><input bind:value={metaForm.university} /></label>
            <label class="f"><span>{t('metadata.city')}</span><input bind:value={metaForm.city} /></label>
            <label class="f"><span>{t('metadata.supervisor1')}</span><input bind:value={metaForm.supervisor_1} /></label>
            <label class="f"><span>{t('metadata.supervisor2')}</span><input bind:value={metaForm.supervisor_2} /></label>
          </div>
          <div class="foot">
            <button type="button" class="btn-primary" disabled={busy} onclick={submitMetadata}>
              {t('metadata.save')}
            </button>
          </div>
        {:else if modal === 'format'}
          <div class="form-grid">
            <label class="f">
              <span>{t('format.paper')}</span>
              <select bind:value={formatForm.paper}>
                <option value="a4paper">A4 (21 × 29.7 cm)</option>
                <option value="letterpaper">US Letter</option>
                <option value="b5paper">B5</option>
              </select>
            </label>
            <label class="f">
              <span>{t('format.bibStyle')}</span>
              <select bind:value={formatForm.bib_style}>
                <option value="apa">APA 7th (apalike)</option>
                <option value="ieee">IEEE (ieeetr)</option>
              </select>
            </label>
            <label class="f"><span>{t('format.marginTop')}</span><input type="number" step="0.5" bind:value={formatForm.margin_top_cm} /></label>
            <label class="f"><span>{t('format.marginLeft')}</span><input type="number" step="0.5" bind:value={formatForm.margin_left_cm} /></label>
            <label class="f"><span>{t('format.marginBottom')}</span><input type="number" step="0.5" bind:value={formatForm.margin_bottom_cm} /></label>
            <label class="f"><span>{t('format.marginRight')}</span><input type="number" step="0.5" bind:value={formatForm.margin_right_cm} /></label>
            <label class="f"><span>{t('format.fontFamily')}</span><input bind:value={formatForm.font_family} /></label>
            <label class="f"><span>{t('format.fontSize')}</span><input type="number" min="9" max="16" bind:value={formatForm.font_size_pt} /></label>
            <label class="f"><span>{t('format.lineSpacing')}</span><input type="number" step="0.1" min="1" max="2.5" bind:value={formatForm.line_spacing} /></label>
            <label class="f"><span>{t('format.indent')}</span><input type="number" step="0.25" min="0" max="3" bind:value={formatForm.paragraph_indent_cm} /></label>
          </div>
          <div class="foot">
            <button type="button" class="btn-primary" disabled={busy} onclick={submitFormat}>
              {t('format.save')}
            </button>
          </div>
        {:else if modal === 'promote'}
          {#if promotePreview?.can_promote}
            <ul class="change-list">
              {#each promotePreview.changes as ch (ch)}
                <li>{ch}</li>
              {/each}
            </ul>
            <div class="foot">
              <button type="button" class="btn-primary" disabled={busy} onclick={submitPromote}>
                {t('promote.apply')}
              </button>
            </div>
          {:else}
            <p class="muted-txt">{promotePreview?.reason ?? t('promote.noChanges')}</p>
          {/if}
        {:else if modal === 'export'}
          <div class="export-btns">
            <button type="button" class="btn-primary" onclick={handleExportPdf}>
              {t('export.pdfBtn')}
            </button>
            <button type="button" class="btn-secondary" onclick={handleExportZip}>
              {t('export.zipBtn')}
            </button>
            <button type="button" class="btn-secondary" onclick={handleExportFolder}>
              {t('export.folderBtn')}
            </button>
          </div>
          {#if exportPlan}
            <div class="preview-box">
              <div class="preview-title">
                {t('export.fileList', { count: exportPlan.files.length })}
              </div>
              <pre>{exportPlan.files.join('\n')}</pre>
            </div>
          {/if}
        {/if}
      </div>
    </div>
  </div>
{/if}

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    background-color: rgba(26, 26, 26, 0.58);
    display: flex;
    align-items: center;
    justify-content: center;
    z-index: var(--z-modal);
    padding: var(--space-4);
  }

  .card {
    width: 100%;
    max-width: 680px;
    max-height: 86dvh;
    display: flex;
    flex-direction: column;
    background-color: var(--color-page);
    color: var(--color-text);
    border: 1px solid var(--color-border);
    box-shadow: var(--shadow-paper);
  }

  .card-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: var(--space-4) var(--space-5);
    border-bottom: 1px solid var(--color-border);
  }

  .card-head h2 {
    margin: 0;
    font-family: var(--font-display);
    font-size: var(--text-h2);
  }

  .xbtn {
    background: transparent;
    border: none;
    color: var(--color-text-muted);
    padding: 4px;
  }

  .card-body {
    padding: var(--space-5);
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
  }

  .alert {
    padding: 0.5rem 0.75rem;
    font-size: var(--text-xs);
    border: 1px solid var(--color-border);
  }

  .alert.err {
    background-color: var(--color-error-bg);
    color: var(--color-error);
  }

  .alert.ok {
    background-color: var(--color-success-bg);
    color: var(--color-success);
  }

  .choice-grid {
    display: grid;
    grid-template-columns: repeat(2, 1fr);
    gap: var(--space-2);
  }

  .choice-card {
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding: var(--space-3);
    text-align: left;
    background-color: var(--color-page-subtle);
    border: 1.5px solid var(--color-border);
    font-size: var(--text-xs);
  }

  .choice-card.selected {
    border-color: var(--color-outer);
    background-color: var(--color-tab-cream);
  }

  .form-grid {
    display: grid;
    grid-template-columns: repeat(2, 1fr);
    gap: var(--space-3);
  }

  .f {
    display: flex;
    flex-direction: column;
    gap: 4px;
    font-size: var(--text-xs);
    font-weight: 500;
  }

  .f.full {
    grid-column: 1 / -1;
  }

  .f input,
  .f select {
    padding: 0.45rem 0.55rem;
    border: 1px solid var(--color-border);
    background-color: var(--color-page);
    font-size: var(--text-sm);
    font-weight: 400;
  }

  .pick-row {
    display: flex;
    gap: 6px;
  }

  .pick-row input {
    flex: 1;
    min-width: 0;
  }

  .checks {
    display: flex;
    gap: var(--space-4);
    font-size: var(--text-xs);
  }

  .preview-box {
    border: 1px solid var(--color-border);
    background-color: var(--color-page-subtle);
  }

  .preview-title {
    padding: 0.35rem 0.6rem;
    border-bottom: 1px solid var(--color-border);
    font-size: 0.72rem;
    font-weight: 600;
    color: var(--color-text-muted);
  }

  .preview-box pre {
    margin: 0;
    padding: 0.5rem 0.7rem;
    max-height: 160px;
    overflow: auto;
    font-family: var(--font-mono);
    font-size: 0.72rem;
    line-height: 1.45;
  }

  .export-btns,
  .foot {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
    justify-content: flex-end;
  }

  .export-btns {
    justify-content: flex-start;
  }

  .change-list {
    margin: 0;
    padding-left: 1.25rem;
    font-size: var(--text-sm);
    line-height: 1.6;
  }

  .muted-txt {
    margin: 0;
    font-size: var(--text-sm);
    color: var(--color-text-muted);
  }
</style>

import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import { open, save } from '@tauri-apps/plugin-dialog';
import type {
  AbbreviationEntry,
  BlockKind,
  CompileProgress,
  CompileResult,
  CreateProjectRequest,
  DocxImportReport,
  ExportPlan,
  FileTreeNode,
  FormatProfile,
  GoalsProgress,
  LabelRenameOccurrence,
  Project,
  ProjectFileEvent,
  ProjectIndex,
  ProjectMetadata,
  ProjectTemplateKind,
  PromotePreview,
  RecentProject,
  RevisionItem,
  SearchMatch,
  SnapshotFileDiff,
  SnapshotInfo,
  Span,
  SubmissionIssue,
  TexDocument,
  WritingGoals,
  WritingSuggestion,
} from './types';

export function isTauriRuntime(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
}

export async function pickProjectFolder(title = 'Open LaTeX Project'): Promise<string | null> {
  if (!isTauriRuntime()) return null;
  const selected = await open({ directory: true, multiple: false, title });
  return typeof selected === 'string' ? selected : null;
}

export async function pickSaveFile(
  defaultPath: string,
  filterName: string,
  extensions: string[]
): Promise<string | null> {
  if (!isTauriRuntime()) return null;
  const selected = await save({
    defaultPath,
    filters: [{ name: filterName, extensions }],
  });
  return typeof selected === 'string' ? selected : null;
}

export async function openProject(path: string): Promise<Project> {
  return invoke<Project>('open_project', { path });
}

export async function closeProject(): Promise<void> {
  if (!isTauriRuntime()) return;
  return invoke<void>('close_project');
}

export async function reloadProject(): Promise<Project> {
  return invoke<Project>('reload_project');
}

export async function reorderProjectSections(
  fromRelative: string,
  toRelative: string
): Promise<Project> {
  return invoke<Project>('reorder_project_sections', { fromRelative, toRelative });
}

export async function getRecentProjects(): Promise<RecentProject[]> {
  if (!isTauriRuntime()) return [];
  return invoke<RecentProject[]>('get_recent_projects');
}

export async function previewLayout(
  kind: ProjectTemplateKind,
  includeBib: boolean,
  includeFigures: boolean
): Promise<string[]> {
  return invoke<string[]>('preview_layout', {
    kind,
    includeBib,
    includeFigures,
  });
}

export async function createNewProject(request: CreateProjectRequest): Promise<Project> {
  return invoke<Project>('create_new_project', { request });
}

export async function importTemplateProject(
  sourceDir: string,
  targetDir: string,
  metadata: ProjectMetadata
): Promise<Project> {
  return invoke<Project>('import_template_project', {
    sourceDir,
    targetDir,
    metadata,
  });
}

export async function getProjectTree(): Promise<FileTreeNode[]> {
  if (!isTauriRuntime()) return [];
  return invoke<FileTreeNode[]>('get_project_tree');
}

export async function createFile(relativePath: string, initialContent = ''): Promise<string> {
  return invoke<string>('create_file', { relativePath, initialContent });
}

export async function createFolder(relativePath: string): Promise<string> {
  return invoke<string>('create_folder', { relativePath });
}

export async function renameEntry(fromRelative: string, toRelative: string): Promise<string> {
  return invoke<string>('rename_entry', { fromRelative, toRelative });
}

export async function deleteEntry(relativePath: string): Promise<void> {
  return invoke<void>('delete_entry', { relativePath });
}

export async function readSectionFile(path: string): Promise<string> {
  return invoke<string>('read_section_file', { path });
}

export async function writeSectionFile(path: string, content: string): Promise<void> {
  return invoke<void>('write_section_file', { path, content });
}

export async function readProjectAssetBytes(relativePath: string): Promise<Uint8Array> {
  const bytes = await invoke<number[]>('read_project_asset_bytes', { relativePath });
  return new Uint8Array(bytes);
}

export async function parseTexDocument(source: string): Promise<TexDocument> {
  return invoke<TexDocument>('parse_tex_document', { source });
}

export async function applyTexBlockEdit(
  original: string,
  span: Span,
  kind: BlockKind
): Promise<string> {
  return invoke<string>('apply_tex_block_edit', { original, span, kind });
}

export async function saveProjectMetadata(metadata: ProjectMetadata): Promise<Project> {
  return invoke<Project>('save_project_metadata', { metadata });
}

export async function saveFormatProfile(profile: FormatProfile): Promise<Project> {
  return invoke<Project>('save_format_profile', { profile });
}

export async function getPromotePreview(): Promise<PromotePreview> {
  return invoke<PromotePreview>('get_promote_preview');
}

export async function promoteActiveProposal(): Promise<Project> {
  return invoke<Project>('promote_active_proposal');
}

export async function getExportPlan(): Promise<ExportPlan> {
  return invoke<ExportPlan>('get_export_plan');
}

export async function exportProjectPdf(sourcePdfPath: string, destPdfPath: string): Promise<void> {
  return invoke<void>('export_project_pdf', { sourcePdfPath, destPdfPath });
}

export async function exportProjectCleanFolder(destDir: string): Promise<string[]> {
  return invoke<string[]>('export_project_clean_folder', { destDir });
}

export async function exportProjectCleanZip(destZipPath: string): Promise<string[]> {
  return invoke<string[]>('export_project_clean_zip', { destZipPath });
}

export async function compileActiveProject(): Promise<CompileResult | null> {
  return invoke<CompileResult | null>('compile_active_project');
}

export async function readPdfBytes(path: string): Promise<Uint8Array> {
  const bytes = await invoke<number[]>('read_pdf_bytes', { path });
  return new Uint8Array(bytes);
}

export async function onCompileProgress(
  handler: (progress: CompileProgress) => void
): Promise<UnlistenFn> {
  if (!isTauriRuntime()) return () => {};
  return listen<CompileProgress>('compile:progress', (event) => handler(event.payload));
}

export async function onProjectFileChanged(
  handler: (event: ProjectFileEvent) => void
): Promise<UnlistenFn> {
  if (!isTauriRuntime()) return () => {};
  return listen<ProjectFileEvent>('project:file-changed', (event) => handler(event.payload));
}

export async function onAppMenu(handler: (menuId: string) => void): Promise<UnlistenFn> {
  if (!isTauriRuntime()) return () => {};
  return listen<string>('app:menu', (event) => handler(event.payload));
}

export async function getProjectIndex(): Promise<ProjectIndex> {
  return invoke<ProjectIndex>('get_project_index');
}

export async function moveHeadingInOutline(
  fromFile: string,
  fromLine: number,
  toFile: string,
  toLine: number
): Promise<ProjectIndex> {
  return invoke<ProjectIndex>('move_heading_in_outline', {
    fromFile,
    fromLine,
    toFile,
    toLine,
  });
}

export async function findInProject(params: {
  query: string;
  matchCase: boolean;
  wholeWord: boolean;
  useRegex: boolean;
  scopeFile: string | null;
  includeNotes: boolean;
}): Promise<SearchMatch[]> {
  return invoke<SearchMatch[]>('find_in_project', params);
}

export async function replaceAllInProject(params: {
  query: string;
  replacement: string;
  matchCase: boolean;
  wholeWord: boolean;
  useRegex: boolean;
  scopeFile: string | null;
}): Promise<number> {
  return invoke<number>('replace_all_in_project', params);
}

export async function previewLabelRename(oldLabel: string): Promise<LabelRenameOccurrence[]> {
  return invoke<LabelRenameOccurrence[]>('preview_label_rename', { oldLabel });
}

export async function renameLabel(oldLabel: string, newLabel: string): Promise<number> {
  return invoke<number>('rename_label', { oldLabel, newLabel });
}

export async function getSnapshots(): Promise<SnapshotInfo[]> {
  return invoke<SnapshotInfo[]>('get_snapshots');
}

export async function saveSnapshot(name: string): Promise<SnapshotInfo> {
  return invoke<SnapshotInfo>('save_snapshot', { name });
}

export async function compareWithSnapshot(snapshotId: string): Promise<SnapshotFileDiff[]> {
  return invoke<SnapshotFileDiff[]>('compare_with_snapshot', { snapshotId });
}

export async function restoreFromSnapshot(
  snapshotId: string,
  onlyRelativePath: string | null = null
): Promise<Project> {
  return invoke<Project>('restore_from_snapshot', { snapshotId, onlyRelativePath });
}

export async function renameSavedSnapshot(snapshotId: string, newName: string): Promise<void> {
  return invoke<void>('rename_saved_snapshot', { snapshotId, newName });
}

export async function deleteSavedSnapshot(snapshotId: string): Promise<void> {
  return invoke<void>('delete_saved_snapshot', { snapshotId });
}

export async function getRevisions(): Promise<RevisionItem[]> {
  return invoke<RevisionItem[]>('get_revisions');
}

export async function attachRevision(params: {
  relativePath: string;
  byteStart: number;
  byteEnd: number;
  author: string;
  date: string;
  comment: string;
}): Promise<string> {
  return invoke<string>('attach_revision', params);
}

export async function toggleRevisionStatus(
  relativePath: string,
  revisionId: string,
  status: 'open' | 'resolved'
): Promise<void> {
  return invoke<void>('toggle_revision_status', { relativePath, revisionId, status });
}

export async function cleanResolvedRevisions(): Promise<number> {
  return invoke<number>('clean_resolved_revisions');
}

export async function getAbbreviations(): Promise<AbbreviationEntry[]> {
  return invoke<AbbreviationEntry[]>('get_abbreviations');
}

export async function updateAbbreviations(entries: AbbreviationEntry[]): Promise<void> {
  return invoke<void>('update_abbreviations', { entries });
}

export async function getWritingGoals(): Promise<GoalsProgress> {
  return invoke<GoalsProgress>('get_writing_goals');
}

export async function updateWritingGoals(goals: WritingGoals): Promise<void> {
  return invoke<void>('update_writing_goals', { goals });
}

export async function checkSubmission(): Promise<SubmissionIssue[]> {
  return invoke<SubmissionIssue[]>('check_submission');
}

export async function checkSpellAndPuebi(source: string): Promise<WritingSuggestion[]> {
  return invoke<WritingSuggestion[]>('check_spell_and_puebi', { source });
}

export async function addDictionaryWord(word: string): Promise<void> {
  return invoke<void>('add_dictionary_word', { word });
}

export async function savePastedImage(
  chapterFolder: string,
  filename: string,
  bytes: Uint8Array
): Promise<string> {
  return invoke<string>('save_pasted_image', {
    chapterFolder,
    filename,
    bytes: Array.from(bytes),
  });
}

export async function pickDocxFile(): Promise<string | null> {
  if (!isTauriRuntime()) return null;
  const selected = await open({
    directory: false,
    multiple: false,
    filters: [{ name: 'Word Document', extensions: ['docx'] }],
    title: 'Import Word Draft (.docx)',
  });
  return typeof selected === 'string' ? selected : null;
}

export async function importDocxProject(params: {
  docxPath: string;
  parentDir: string;
  folderName: string;
  kind: ProjectTemplateKind;
  metadata: ProjectMetadata;
}): Promise<DocxImportReport> {
  return invoke<DocxImportReport>('import_docx_project', params);
}

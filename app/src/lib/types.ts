export type SectionKind = 'front_matter' | 'chapter' | 'back_matter';

export type TabColor = 'mint' | 'lavender' | 'pink' | 'sky' | 'cream';

export type EditorMode = 'visual' | 'source';

export type PdfLayoutMode = 'single' | 'spread' | 'grid';

export interface ViewGuides {
  showRuler: boolean;
  showGrid: boolean;
  showMargins: boolean;
}

export interface SectionFile {
  id: string;
  title: string;
  relative_path: string;
  absolute_path: string;
  kind: SectionKind;
  color: TabColor;
  is_main: boolean;
}

export interface NoteFile {
  relative_path: string;
  absolute_path: string;
  name: string;
  is_markdown: boolean;
}

export interface ProjectMetadata {
  doc_type: string;
  title: string;
  title_en: string;
  author: string;
  student_id: string;
  study_program: string;
  faculty: string;
  university: string;
  supervisor_1: string;
  supervisor_2: string;
  year: string;
  city: string;
  logo_path: string;
}

export interface FormatProfile {
  paper: string;
  margin_top_cm: number;
  margin_left_cm: number;
  margin_bottom_cm: number;
  margin_right_cm: number;
  font_family: string;
  font_size_pt: number;
  line_spacing: number;
  paragraph_indent_cm: number;
  bib_style: string;
}

export interface Project {
  name: string;
  root: string;
  main_file: string;
  main_file_relative: string;
  section_files: SectionFile[];
  notes: NoteFile[];
  unused_files: string[];
  document_files: string[];
  has_metadata: boolean;
  has_format_profile: boolean;
  metadata: ProjectMetadata | null;
  format_profile: FormatProfile;
}

export interface RecentProject {
  path: string;
  name: string;
  last_opened_ms: number;
}

export interface FileTreeNode {
  name: string;
  relative_path: string;
  absolute_path: string;
  is_dir: boolean;
  children: FileTreeNode[];
}

export type ProjectTemplateKind = 'blank' | 'proposal' | 'skripsi';

export interface CreateProjectRequest {
  parent_dir: string;
  folder_name: string;
  kind: ProjectTemplateKind;
  include_bib: boolean;
  include_figures: boolean;
  metadata: ProjectMetadata;
  format: FormatProfile;
}

export interface PromotePreview {
  can_promote: boolean;
  reason: string | null;
  changes: string[];
}

export interface ExportPlan {
  files: string[];
  suggested_pdf_name: string;
}

export type DiagnosticSeverity = 'error' | 'warning';

export interface CompileDiagnostic {
  severity: DiagnosticSeverity;
  code: { kind: string; [key: string]: unknown };
  file: string | null;
  line: number | null;
  raw_message: string;
  message_en: string;
  message_id: string;
}

export interface CompileProgress {
  stage: string;
  message: string;
  is_download: boolean;
}

export interface CompileResult {
  success: boolean;
  pdf_path: string | null;
  diagnostics: CompileDiagnostic[];
  raw_log: string;
  duration_ms: number;
}

export interface ProjectFileEvent {
  paths: string[];
  kind: string;
}

export interface Span {
  start: number;
  end: number;
}

export type BlockKind =
  | {
      type: 'heading';
      level: number;
      starred: boolean;
      title: string;
      label: string | null;
    }
  | {
      type: 'paragraph';
      latex: string;
    }
  | {
      type: 'list';
      ordered: boolean;
      items: string[];
    }
  | {
      type: 'display_math';
      env: string;
      latex: string;
      label: string | null;
    }
  | {
      type: 'figure';
      image_path: string;
      width: string | null;
      caption: string;
      label: string | null;
      raw: string;
    }
  | {
      type: 'table';
      caption: string;
      label: string | null;
      headers: string[];
      rows: string[][];
      raw: string;
    }
  | {
      type: 'raw_block';
      latex: string;
    };

export interface BlockNode {
  id: string;
  span: Span;
  line: number;
  kind: BlockKind;
}

export interface TexDocument {
  blocks: BlockNode[];
}

export interface ReferenceEntry {
  key: string;
  entry_type: string;
  title: string;
  author: string;
  year: string;
}

export type OutlineItemKind = 'heading' | 'figure' | 'table' | 'equation';

export interface OutlineItem {
  id: string;
  kind: OutlineItemKind;
  level: number;
  title: string;
  section_id: string;
  file_path: string;
  line: number;
  byte_start: number;
  byte_end: number;
  label: string | null;
}

export interface LabelEntry {
  label: string;
  group: string;
  file_path: string;
  line: number;
}

export interface ProjectIndex {
  outline: OutlineItem[];
  labels: LabelEntry[];
  references: ReferenceEntry[];
  word_counts: Record<string, number>;
  total_chapter_words: number;
}

export interface SearchMatch {
  file_path: string;
  line: number;
  line_text: string;
  byte_start: number;
  byte_end: number;
}

export interface LabelRenameOccurrence {
  file_path: string;
  line: number;
  snippet: string;
}

export interface SnapshotInfo {
  id: string;
  name: string;
  created_ms: number;
  file_count: number;
}

export interface SnapshotFileDiff {
  relative_path: string;
  status: string;
  snapshot_content: string;
  current_content: string;
}

export interface RevisionItem {
  id: string;
  status: string;
  author: string;
  date: string;
  comment: string;
  target_text: string;
  file_path: string;
  line: number;
}

export interface AbbreviationEntry {
  id: string;
  short: string;
  long: string;
  long_en: string;
}

export interface WritingGoals {
  target_words: number;
  target_pages: number;
  deadline: string;
  chapter_targets: Record<string, number>;
}

export interface GoalsProgress {
  goals: WritingGoals;
  total_chapter_words: number;
  chapter_words: Record<string, number>;
}

export interface SubmissionIssue {
  severity: 'error' | 'warning';
  category: string;
  file_path: string;
  line: number;
  message_en: string;
  message_id: string;
}

export interface WritingSuggestion {
  kind: string;
  line: number;
  word: string;
  message_en: string;
  message_id: string;
  replacement: string | null;
}

export interface DocxImportReport {
  project_root: string;
  chapters_created: number;
  images_extracted: number;
  warnings: string[];
}

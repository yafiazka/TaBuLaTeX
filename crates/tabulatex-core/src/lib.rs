//! Project model, Project Layout discovery, Notes, Metadata, Format Profile, Templates,
//! Writing Aids (Index, Snapshots, Revisions, Abbreviations, Goals, Submission Check, Spell/PUEBI, DOCX), and Export.

pub mod abbreviations;
pub mod config;
pub mod docx_import;
pub mod explorer;
pub mod export;
pub mod format_profile;
pub mod goals;
pub mod index;
pub mod metadata;
pub mod project;
pub mod recent;
pub mod revisions;
pub mod snapshots;
pub mod spell;
pub mod submission;
pub mod templates;
pub mod watcher;

pub use abbreviations::{load_abbreviations, save_abbreviations, AbbreviationEntry};
pub use config::{ProjectConfig, SectionOverride};
pub use docx_import::{import_word_docx, DocxImportReport};
pub use explorer::{
    create_project_file, create_project_folder, delete_project_entry, list_project_tree,
    rename_project_entry, FileTreeNode,
};
pub use export::{
    export_clean_folder, export_clean_zip, plan_clean_export, suggest_pdf_export_name, ExportPlan,
};
pub use format_profile::FormatProfile;
pub use goals::{get_goals_progress, save_writing_goals, GoalsProgress, WritingGoals};
pub use index::{
    build_project_index, count_latex_words, move_outline_heading, preview_rename_label,
    rename_label_across_project, replace_in_project, search_project, LabelEntry,
    LabelRenameOccurrence, OutlineItem, OutlineItemKind, ProjectIndex, SearchMatch,
};
pub use metadata::ProjectMetadata;
pub use project::{
    discover_project, reorder_section_in_main, strip_latex_comment, NoteFile, Project,
    ProjectError, SectionFile, SectionKind, TabColor,
};
pub use recent::{RecentProject, RecentProjectsStore};
pub use revisions::{
    add_revision, list_revisions, parse_revisions_in_text, remove_resolved_revisions,
    set_revision_status, strip_all_revisions, RevisionItem,
};
pub use snapshots::{
    compare_snapshot, create_snapshot, delete_snapshot, list_snapshots, rename_snapshot,
    restore_snapshot, SnapshotFileDiff, SnapshotInfo,
};
pub use spell::{
    add_to_personal_dictionary, check_writing_suggestions, load_personal_dictionary,
    WritingSuggestion,
};
pub use submission::{run_submission_check, CheckSeverity, SubmissionIssue};
pub use templates::{
    create_project, import_university_template, preview_project_layout, preview_promote_proposal,
    promote_proposal_to_skripsi, CreateProjectRequest, ProjectTemplateKind, PromotePreview,
};
pub use watcher::{ProjectFileEvent, ProjectWatcher};

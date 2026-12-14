use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use tabulatex_compile::{CompileCoordinator, CompileOptions, CompileResult};
use tabulatex_core::{
    add_revision, add_to_personal_dictionary, build_project_index, check_writing_suggestions,
    compare_snapshot, create_project, create_project_file, create_project_folder, create_snapshot,
    delete_project_entry, delete_snapshot, discover_project, export_clean_folder, export_clean_zip,
    get_goals_progress, import_university_template, import_word_docx, list_project_tree,
    list_revisions, list_snapshots, load_abbreviations, move_outline_heading, plan_clean_export,
    preview_project_layout, preview_promote_proposal, preview_rename_label,
    promote_proposal_to_skripsi, remove_resolved_revisions, rename_label_across_project,
    rename_project_entry, rename_snapshot, reorder_section_in_main, replace_in_project,
    restore_snapshot, run_submission_check, save_abbreviations, save_writing_goals, search_project,
    set_revision_status, AbbreviationEntry, CreateProjectRequest, DocxImportReport, ExportPlan,
    FileTreeNode, FormatProfile, GoalsProgress, LabelRenameOccurrence, Project, ProjectIndex,
    ProjectMetadata, ProjectTemplateKind, ProjectWatcher, PromotePreview, RecentProject,
    RecentProjectsStore, RevisionItem, SearchMatch, SnapshotFileDiff, SnapshotInfo,
    SubmissionIssue, WritingGoals, WritingSuggestion,
};
use tabulatex_tex::{
    apply_edits, parse_tex, serialize_block, BlockKind, Span, SpanEdit, TexDocument,
};
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::{AppHandle, Emitter, Manager, State};

struct AppState {
    current_project: Mutex<Option<Project>>,
    watcher: Mutex<Option<ProjectWatcher>>,
    coordinator: CompileCoordinator,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            current_project: Mutex::new(None),
            watcher: Mutex::new(None),
            coordinator: CompileCoordinator::new(),
        }
    }
}

fn active_project(state: &State<'_, AppState>) -> Result<Project, String> {
    state
        .current_project
        .lock()
        .map_err(|_| "project state lock poisoned".to_string())?
        .clone()
        .ok_or_else(|| "no Project is currently open".to_string())
}

fn recent_store(app: &AppHandle) -> Result<RecentProjectsStore, String> {
    let data_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("failed to resolve app data dir: {e}"))?;
    Ok(RecentProjectsStore::new(
        data_dir.join("recent_projects.json"),
    ))
}

fn tectonic_cache_dir(app: &AppHandle) -> Result<PathBuf, String> {
    let data_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("failed to resolve app data dir: {e}"))?;
    Ok(data_dir.join("tectonic-cache"))
}

#[tauri::command]
fn open_project(
    app: AppHandle,
    state: State<'_, AppState>,
    path: String,
) -> Result<Project, String> {
    let project = discover_project(&path).map_err(|e| e.to_string())?;

    if let Ok(store) = recent_store(&app) {
        let _ = store.record(&project.root, &project.name);
    }

    let app_handle = app.clone();
    let watcher = ProjectWatcher::start(&project.root, move |event| {
        let _ = app_handle.emit("project:file-changed", event);
    })
    .ok();

    if let Ok(mut guard) = state.watcher.lock() {
        *guard = watcher;
    }
    if let Ok(mut guard) = state.current_project.lock() {
        *guard = Some(project.clone());
    }

    Ok(project)
}

#[tauri::command]
fn close_project(state: State<'_, AppState>) -> Result<(), String> {
    if let Ok(mut guard) = state.watcher.lock() {
        *guard = None;
    }
    if let Ok(mut guard) = state.current_project.lock() {
        *guard = None;
    }
    Ok(())
}

#[tauri::command]
fn reload_project(state: State<'_, AppState>) -> Result<Project, String> {
    let current = active_project(&state)?;
    let refreshed = discover_project(&current.root).map_err(|e| e.to_string())?;
    if let Ok(mut guard) = state.current_project.lock() {
        *guard = Some(refreshed.clone());
    }
    Ok(refreshed)
}

#[tauri::command]
fn reorder_project_sections(
    state: State<'_, AppState>,
    from_relative: String,
    to_relative: String,
) -> Result<Project, String> {
    let current = active_project(&state)?;
    reorder_section_in_main(&current.main_file, &from_relative, &to_relative)?;
    reload_project(state)
}

#[tauri::command]
fn get_recent_projects(app: AppHandle) -> Result<Vec<RecentProject>, String> {
    let store = recent_store(&app)?;
    Ok(store.load())
}

#[tauri::command]
fn preview_layout(
    kind: ProjectTemplateKind,
    include_bib: bool,
    include_figures: bool,
) -> Vec<String> {
    preview_project_layout(kind, include_bib, include_figures)
}

#[tauri::command]
fn create_new_project(
    app: AppHandle,
    state: State<'_, AppState>,
    request: CreateProjectRequest,
) -> Result<Project, String> {
    let created_path = create_project(&request)?;
    open_project(app, state, created_path.to_string_lossy().to_string())
}

#[tauri::command]
fn import_template_project(
    app: AppHandle,
    state: State<'_, AppState>,
    source_dir: String,
    target_dir: String,
    metadata: ProjectMetadata,
) -> Result<Project, String> {
    let created = import_university_template(
        &PathBuf::from(source_dir),
        &PathBuf::from(target_dir),
        &metadata,
    )?;
    open_project(app, state, created.to_string_lossy().to_string())
}

#[tauri::command]
fn get_project_tree(state: State<'_, AppState>) -> Result<Vec<FileTreeNode>, String> {
    let project = active_project(&state)?;
    list_project_tree(&project.root).map_err(|e| e.to_string())
}

#[tauri::command]
fn create_file(
    state: State<'_, AppState>,
    relative_path: String,
    initial_content: String,
) -> Result<String, String> {
    let project = active_project(&state)?;
    let path = create_project_file(&project.root, &relative_path, &initial_content)?;
    Ok(path.to_string_lossy().to_string())
}

#[tauri::command]
fn create_folder(state: State<'_, AppState>, relative_path: String) -> Result<String, String> {
    let project = active_project(&state)?;
    let path = create_project_folder(&project.root, &relative_path)?;
    Ok(path.to_string_lossy().to_string())
}

#[tauri::command]
fn rename_entry(
    state: State<'_, AppState>,
    from_relative: String,
    to_relative: String,
) -> Result<String, String> {
    let project = active_project(&state)?;
    let path = rename_project_entry(&project.root, &from_relative, &to_relative)?;
    Ok(path.to_string_lossy().to_string())
}

#[tauri::command]
fn delete_entry(state: State<'_, AppState>, relative_path: String) -> Result<(), String> {
    let project = active_project(&state)?;
    delete_project_entry(&project.root, &relative_path)
}

#[tauri::command]
fn read_section_file(path: String) -> Result<String, String> {
    fs::read_to_string(&path).map_err(|e| format!("failed to read {path}: {e}"))
}

#[tauri::command]
fn write_section_file(path: String, content: String) -> Result<(), String> {
    fs::write(&path, content).map_err(|e| format!("failed to write {path}: {e}"))
}

#[tauri::command]
fn read_project_asset_bytes(
    state: State<'_, AppState>,
    relative_path: String,
) -> Result<Vec<u8>, String> {
    let project = active_project(&state)?;
    let target = project.root.join(&relative_path);
    fs::read(&target).map_err(|e| format!("failed to read asset {relative_path}: {e}"))
}

#[tauri::command]
fn parse_tex_document(source: String) -> TexDocument {
    parse_tex(&source)
}

#[tauri::command]
fn apply_tex_block_edit(original: String, span: Span, kind: BlockKind) -> Result<String, String> {
    let replacement = serialize_block(&kind);
    apply_edits(&original, &[SpanEdit { span, replacement }]).map_err(|e| e.to_string())
}

#[tauri::command]
fn save_project_metadata(
    state: State<'_, AppState>,
    metadata: ProjectMetadata,
) -> Result<Project, String> {
    let project = active_project(&state)?;
    metadata
        .save_to_project(&project.root)
        .map_err(|e| e.to_string())?;
    reload_project(state)
}

#[tauri::command]
fn save_format_profile(
    state: State<'_, AppState>,
    profile: FormatProfile,
) -> Result<Project, String> {
    let project = active_project(&state)?;
    profile
        .save_to_project(&project.root)
        .map_err(|e| e.to_string())?;
    reload_project(state)
}

#[tauri::command]
fn get_promote_preview(state: State<'_, AppState>) -> Result<PromotePreview, String> {
    let project = active_project(&state)?;
    Ok(preview_promote_proposal(&project.root))
}

#[tauri::command]
fn promote_active_proposal(state: State<'_, AppState>) -> Result<Project, String> {
    let project = active_project(&state)?;
    promote_proposal_to_skripsi(&project.root)?;
    reload_project(state)
}

#[tauri::command]
fn get_export_plan(state: State<'_, AppState>) -> Result<ExportPlan, String> {
    let project = active_project(&state)?;
    Ok(plan_clean_export(&project))
}

#[tauri::command]
fn export_project_pdf(source_pdf_path: String, dest_pdf_path: String) -> Result<(), String> {
    fs::copy(&source_pdf_path, &dest_pdf_path)
        .map(|_| ())
        .map_err(|e| format!("failed to export PDF: {e}"))
}

#[tauri::command]
fn export_project_clean_folder(
    state: State<'_, AppState>,
    dest_dir: String,
) -> Result<Vec<String>, String> {
    let project = active_project(&state)?;
    export_clean_folder(&project, &PathBuf::from(dest_dir)).map_err(|e| e.to_string())
}

#[tauri::command]
fn export_project_clean_zip(
    state: State<'_, AppState>,
    dest_zip_path: String,
) -> Result<Vec<String>, String> {
    let project = active_project(&state)?;
    export_clean_zip(&project, &PathBuf::from(dest_zip_path)).map_err(|e| e.to_string())
}

#[tauri::command]
async fn compile_active_project(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<Option<CompileResult>, String> {
    let project = active_project(&state)?;
    let cache_dir = tectonic_cache_dir(&app)?;
    let options = CompileOptions {
        project_root: project.root.clone(),
        main_file: project.main_file.clone(),
        output_dir: None,
        cache_dir: Some(cache_dir),
    };

    let app_handle = app.clone();
    let progress_cb = Arc::new(move |progress| {
        let _ = app_handle.emit("compile:progress", progress);
    });

    let outcome = state
        .coordinator
        .run_or_supersede(options, Some(progress_cb))
        .await
        .map_err(|e| e.to_string())?;

    Ok(outcome.map(|(_, result)| result))
}

#[tauri::command]
fn read_pdf_bytes(path: String) -> Result<Vec<u8>, String> {
    fs::read(&path).map_err(|e| format!("failed to read PDF {path}: {e}"))
}

#[tauri::command]
fn get_project_index(state: State<'_, AppState>) -> Result<ProjectIndex, String> {
    let project = active_project(&state)?;
    Ok(build_project_index(&project))
}

#[tauri::command]
fn move_heading_in_outline(
    state: State<'_, AppState>,
    from_file: String,
    from_line: u32,
    to_file: String,
    to_line: u32,
) -> Result<ProjectIndex, String> {
    let project = active_project(&state)?;
    move_outline_heading(&project, &from_file, from_line, &to_file, to_line)?;
    Ok(build_project_index(&project))
}

#[tauri::command]
fn find_in_project(
    state: State<'_, AppState>,
    query: String,
    match_case: bool,
    whole_word: bool,
    use_regex: bool,
    scope_file: Option<String>,
    include_notes: bool,
) -> Result<Vec<SearchMatch>, String> {
    let project = active_project(&state)?;
    search_project(
        &project,
        &query,
        match_case,
        whole_word,
        use_regex,
        scope_file.as_deref(),
        include_notes,
    )
}

#[tauri::command]
fn replace_all_in_project(
    state: State<'_, AppState>,
    query: String,
    replacement: String,
    match_case: bool,
    whole_word: bool,
    use_regex: bool,
    scope_file: Option<String>,
) -> Result<usize, String> {
    let project = active_project(&state)?;
    replace_in_project(
        &project,
        &query,
        &replacement,
        match_case,
        whole_word,
        use_regex,
        scope_file.as_deref(),
    )
}

#[tauri::command]
fn preview_label_rename(
    state: State<'_, AppState>,
    old_label: String,
) -> Result<Vec<LabelRenameOccurrence>, String> {
    let project = active_project(&state)?;
    Ok(preview_rename_label(&project, &old_label))
}

#[tauri::command]
fn rename_label(
    state: State<'_, AppState>,
    old_label: String,
    new_label: String,
) -> Result<usize, String> {
    let project = active_project(&state)?;
    rename_label_across_project(&project, &old_label, &new_label)
}

#[tauri::command]
fn get_snapshots(state: State<'_, AppState>) -> Result<Vec<SnapshotInfo>, String> {
    let project = active_project(&state)?;
    Ok(list_snapshots(&project.root))
}

#[tauri::command]
fn save_snapshot(state: State<'_, AppState>, name: String) -> Result<SnapshotInfo, String> {
    let project = active_project(&state)?;
    create_snapshot(&project, &name)
}

#[tauri::command]
fn compare_with_snapshot(
    state: State<'_, AppState>,
    snapshot_id: String,
) -> Result<Vec<SnapshotFileDiff>, String> {
    let project = active_project(&state)?;
    compare_snapshot(&project, &snapshot_id)
}

#[tauri::command]
fn restore_from_snapshot(
    state: State<'_, AppState>,
    snapshot_id: String,
    only_relative_path: Option<String>,
) -> Result<Project, String> {
    let project = active_project(&state)?;
    restore_snapshot(&project, &snapshot_id, only_relative_path.as_deref())?;
    reload_project(state)
}

#[tauri::command]
fn rename_saved_snapshot(
    state: State<'_, AppState>,
    snapshot_id: String,
    new_name: String,
) -> Result<(), String> {
    let project = active_project(&state)?;
    rename_snapshot(&project.root, &snapshot_id, &new_name)
}

#[tauri::command]
fn delete_saved_snapshot(state: State<'_, AppState>, snapshot_id: String) -> Result<(), String> {
    let project = active_project(&state)?;
    delete_snapshot(&project.root, &snapshot_id)
}

#[tauri::command]
fn get_revisions(state: State<'_, AppState>) -> Result<Vec<RevisionItem>, String> {
    let project = active_project(&state)?;
    Ok(list_revisions(&project))
}

#[tauri::command]
fn attach_revision(
    state: State<'_, AppState>,
    relative_path: String,
    byte_start: usize,
    byte_end: usize,
    author: String,
    date: String,
    comment: String,
) -> Result<String, String> {
    let project = active_project(&state)?;
    add_revision(
        &project.root.join(relative_path),
        byte_start,
        byte_end,
        &author,
        &date,
        &comment,
    )
}

#[tauri::command]
fn toggle_revision_status(
    state: State<'_, AppState>,
    relative_path: String,
    revision_id: String,
    status: String,
) -> Result<(), String> {
    let project = active_project(&state)?;
    set_revision_status(&project.root.join(relative_path), &revision_id, &status)
}

#[tauri::command]
fn clean_resolved_revisions(state: State<'_, AppState>) -> Result<usize, String> {
    let project = active_project(&state)?;
    remove_resolved_revisions(&project)
}

#[tauri::command]
fn get_abbreviations(state: State<'_, AppState>) -> Result<Vec<AbbreviationEntry>, String> {
    let project = active_project(&state)?;
    Ok(load_abbreviations(&project.root))
}

#[tauri::command]
fn update_abbreviations(
    state: State<'_, AppState>,
    entries: Vec<AbbreviationEntry>,
) -> Result<(), String> {
    let project = active_project(&state)?;
    save_abbreviations(&project.root, &entries)
}

#[tauri::command]
fn get_writing_goals(state: State<'_, AppState>) -> Result<GoalsProgress, String> {
    let project = active_project(&state)?;
    Ok(get_goals_progress(&project))
}

#[tauri::command]
fn update_writing_goals(state: State<'_, AppState>, goals: WritingGoals) -> Result<(), String> {
    let project = active_project(&state)?;
    save_writing_goals(&project.root, &goals)
}

#[tauri::command]
fn check_submission(state: State<'_, AppState>) -> Result<Vec<SubmissionIssue>, String> {
    let project = active_project(&state)?;
    Ok(run_submission_check(&project))
}

#[tauri::command]
fn check_spell_and_puebi(
    state: State<'_, AppState>,
    source: String,
) -> Result<Vec<WritingSuggestion>, String> {
    let project = active_project(&state)?;
    Ok(check_writing_suggestions(&project.root, &source))
}

#[tauri::command]
fn add_dictionary_word(state: State<'_, AppState>, word: String) -> Result<(), String> {
    let project = active_project(&state)?;
    add_to_personal_dictionary(&project.root, &word)
}

#[tauri::command]
fn save_pasted_image(
    state: State<'_, AppState>,
    chapter_folder: String,
    filename: String,
    bytes: Vec<u8>,
) -> Result<String, String> {
    let project = active_project(&state)?;
    let rel_dir = if chapter_folder.trim().is_empty() {
        "figures".to_string()
    } else {
        format!("figures/{}", chapter_folder.trim())
    };
    let dir = project.root.join(&rel_dir);
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let clean_name = filename.replace(['/', '\\', ' '], "-");
    let dst = dir.join(&clean_name);
    fs::write(&dst, bytes).map_err(|e| e.to_string())?;
    Ok(format!("{rel_dir}/{clean_name}"))
}

#[tauri::command]
fn import_docx_project(
    app: AppHandle,
    state: State<'_, AppState>,
    docx_path: String,
    parent_dir: String,
    folder_name: String,
    kind: ProjectTemplateKind,
    metadata: ProjectMetadata,
) -> Result<DocxImportReport, String> {
    let report = import_word_docx(
        &PathBuf::from(docx_path),
        &PathBuf::from(parent_dir),
        &folder_name,
        kind,
        metadata,
    )?;
    let _ = open_project(
        app,
        state,
        report.project_root.to_string_lossy().to_string(),
    )?;
    Ok(report)
}

fn build_app_menu(app: &AppHandle) -> tauri::Result<Menu<tauri::Wry>> {
    let new_project = MenuItem::with_id(
        app,
        "menu:new-project",
        "New Project...",
        true,
        Some("CmdOrCtrl+N"),
    )?;
    let open_project_item = MenuItem::with_id(
        app,
        "menu:open-project",
        "Open Project Folder...",
        true,
        Some("CmdOrCtrl+O"),
    )?;
    let save_compile = MenuItem::with_id(
        app,
        "menu:save-compile",
        "Save & Compile",
        true,
        Some("CmdOrCtrl+S"),
    )?;
    let export_pdf = MenuItem::with_id(
        app,
        "menu:export-pdf",
        "Export PDF...",
        true,
        Some("CmdOrCtrl+Shift+E"),
    )?;
    let export_clean = MenuItem::with_id(
        app,
        "menu:export-project",
        "Export Clean Project...",
        true,
        None::<&str>,
    )?;
    let close_proj = MenuItem::with_id(
        app,
        "menu:close-project",
        "Close Project",
        true,
        Some("CmdOrCtrl+W"),
    )?;

    let file_menu = Submenu::with_items(
        app,
        "File",
        true,
        &[
            &new_project,
            &open_project_item,
            &PredefinedMenuItem::separator(app)?,
            &save_compile,
            &PredefinedMenuItem::separator(app)?,
            &export_pdf,
            &export_clean,
            &PredefinedMenuItem::separator(app)?,
            &close_proj,
        ],
    )?;

    let edit_menu = Submenu::with_items(
        app,
        "Edit",
        true,
        &[
            &PredefinedMenuItem::undo(app, None)?,
            &PredefinedMenuItem::redo(app, None)?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::cut(app, None)?,
            &PredefinedMenuItem::copy(app, None)?,
            &PredefinedMenuItem::paste(app, None)?,
            &PredefinedMenuItem::select_all(app, None)?,
        ],
    )?;

    let toggle_mode = MenuItem::with_id(
        app,
        "menu:toggle-mode",
        "Toggle Visual / Source Mode",
        true,
        Some("CmdOrCtrl+E"),
    )?;
    let toggle_explorer = MenuItem::with_id(
        app,
        "menu:toggle-explorer",
        "Toggle Explorer",
        true,
        Some("CmdOrCtrl+B"),
    )?;
    let toggle_notes = MenuItem::with_id(
        app,
        "menu:toggle-notes",
        "Toggle Notes Panel",
        true,
        Some("CmdOrCtrl+Shift+N"),
    )?;
    let toggle_pdf = MenuItem::with_id(
        app,
        "menu:toggle-pdf",
        "Toggle PDF Drawer",
        true,
        Some("CmdOrCtrl+\\"),
    )?;

    let view_menu = Submenu::with_items(
        app,
        "View",
        true,
        &[&toggle_mode, &toggle_explorer, &toggle_notes, &toggle_pdf],
    )?;

    #[cfg(target_os = "macos")]
    let menu = {
        let app_menu = Submenu::with_items(
            app,
            "TaBuLaTeX",
            true,
            &[
                &PredefinedMenuItem::about(app, None, None)?,
                &PredefinedMenuItem::separator(app)?,
                &PredefinedMenuItem::services(app, None)?,
                &PredefinedMenuItem::separator(app)?,
                &PredefinedMenuItem::hide(app, None)?,
                &PredefinedMenuItem::hide_others(app, None)?,
                &PredefinedMenuItem::show_all(app, None)?,
                &PredefinedMenuItem::separator(app)?,
                &PredefinedMenuItem::quit(app, None)?,
            ],
        )?;
        Menu::with_items(app, &[&app_menu, &file_menu, &edit_menu, &view_menu])?
    };

    #[cfg(not(target_os = "macos"))]
    let menu = Menu::with_items(app, &[&file_menu, &edit_menu, &view_menu])?;

    Ok(menu)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(AppState::default())
        .plugin(tauri_plugin_dialog::init())
        .menu(build_app_menu)
        .on_menu_event(|app, event| {
            let id = event.id().as_ref().to_string();
            let _ = app.emit("app:menu", id);
        })
        .invoke_handler(tauri::generate_handler![
            open_project,
            close_project,
            reload_project,
            reorder_project_sections,
            get_recent_projects,
            preview_layout,
            create_new_project,
            import_template_project,
            get_project_tree,
            create_file,
            create_folder,
            rename_entry,
            delete_entry,
            read_section_file,
            write_section_file,
            read_project_asset_bytes,
            parse_tex_document,
            apply_tex_block_edit,
            save_project_metadata,
            save_format_profile,
            get_promote_preview,
            promote_active_proposal,
            get_export_plan,
            export_project_pdf,
            export_project_clean_folder,
            export_project_clean_zip,
            compile_active_project,
            read_pdf_bytes,
            get_project_index,
            move_heading_in_outline,
            find_in_project,
            replace_all_in_project,
            preview_label_rename,
            rename_label,
            get_snapshots,
            save_snapshot,
            compare_with_snapshot,
            restore_from_snapshot,
            rename_saved_snapshot,
            delete_saved_snapshot,
            get_revisions,
            attach_revision,
            toggle_revision_status,
            clean_resolved_revisions,
            get_abbreviations,
            update_abbreviations,
            get_writing_goals,
            update_writing_goals,
            check_submission,
            check_spell_and_puebi,
            add_dictionary_word,
            save_pasted_image,
            import_docx_project,
        ])
        .run(tauri::generate_context!())
        .expect("error while running TaBuLaTeX");
}

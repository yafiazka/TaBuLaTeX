use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use zip::write::SimpleFileOptions;
use zip::ZipWriter;

use crate::metadata::ProjectMetadata;
use crate::project::Project;
use crate::revisions::strip_all_revisions;

/// Plan showing every file that will be included in a clean Project Export (Issue #41).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExportPlan {
    pub files: Vec<String>,
    pub suggested_pdf_name: String,
}

/// Build a suggested PDF filename from Project Metadata (e.g. `Skripsi_2026010001_NamaMahasiswa.pdf`).
pub fn suggest_pdf_export_name(project: &Project) -> String {
    if let Some(meta) = ProjectMetadata::load_from_project(&project.root) {
        let kind = sanitize_segment(&meta.doc_type);
        let nim = sanitize_segment(&meta.student_id);
        let author = sanitize_segment(&meta.author);
        if !nim.is_empty() && !author.is_empty() {
            return format!("{kind}_{nim}_{author}.pdf");
        }
    }
    format!("{}.pdf", sanitize_segment(&project.name))
}

/// List all files included in a clean Export (leaves out Notes, excluded paths, build/, .tabulatex/).
pub fn plan_clean_export(project: &Project) -> ExportPlan {
    let mut files = project.document_files.clone();
    files.sort();
    files.dedup();
    ExportPlan {
        files,
        suggested_pdf_name: suggest_pdf_export_name(project),
    }
}

/// Export a clean copy of the Project to a target directory.
pub fn export_clean_folder(project: &Project, target_dir: &Path) -> std::io::Result<Vec<String>> {
    let plan = plan_clean_export(project);
    fs::create_dir_all(target_dir)?;

    for rel in &plan.files {
        let src = project.root.join(rel);
        if !src.is_file() {
            continue;
        }
        let dst = target_dir.join(rel);
        if let Some(parent) = dst.parent() {
            fs::create_dir_all(parent)?;
        }
        if rel.ends_with(".tex") {
            let text = fs::read_to_string(&src)?;
            fs::write(&dst, strip_all_revisions(&text))?;
        } else {
            fs::copy(&src, &dst)?;
        }
    }
    Ok(plan.files)
}

/// Export a clean copy of the Project as a `.zip` archive (ready for Overleaf or a supervisor).
pub fn export_clean_zip(project: &Project, zip_path: &Path) -> std::io::Result<Vec<String>> {
    let plan = plan_clean_export(project);
    if let Some(parent) = zip_path.parent() {
        fs::create_dir_all(parent)?;
    }
    let file = File::create(zip_path)?;
    let mut zip = ZipWriter::new(file);
    let options = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);

    for rel in &plan.files {
        let src: PathBuf = project.root.join(rel);
        if !src.is_file() {
            continue;
        }
        let bytes = if rel.ends_with(".tex") {
            let text = fs::read_to_string(&src)?;
            strip_all_revisions(&text).into_bytes()
        } else {
            fs::read(&src)?
        };
        zip.start_file(rel, options)
            .map_err(|e| std::io::Error::other(e.to_string()))?;
        zip.write_all(&bytes)?;
    }

    zip.finish()
        .map_err(|e| std::io::Error::other(e.to_string()))?;
    Ok(plan.files)
}

fn sanitize_segment(raw: &str) -> String {
    raw.chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .collect()
}

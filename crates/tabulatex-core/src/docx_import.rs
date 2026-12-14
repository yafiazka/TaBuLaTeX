use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};

use regex::Regex;
use serde::{Deserialize, Serialize};
use zip::ZipArchive;

use crate::format_profile::FormatProfile;
use crate::metadata::ProjectMetadata;
use crate::templates::{create_project, CreateProjectRequest, ProjectTemplateKind};

/// Report returned after importing a Word `.docx` draft (#62).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DocxImportReport {
    pub project_root: PathBuf,
    pub chapters_created: usize,
    pub images_extracted: usize,
    pub warnings: Vec<String>,
}

/// Import a Word `.docx` draft into a `Proposal` or `Skripsi` Project using a built-in Rust reader (#62).
pub fn import_word_docx(
    docx_path: &Path,
    parent_dir: &Path,
    folder_name: &str,
    kind: ProjectTemplateKind,
    metadata: ProjectMetadata,
) -> Result<DocxImportReport, String> {
    let file = File::open(docx_path).map_err(|e| format!("Failed to open .docx: {e}"))?;
    let mut archive = ZipArchive::new(file).map_err(|e| format!("Invalid .docx archive: {e}"))?;

    let mut doc_xml = String::new();
    archive
        .by_name("word/document.xml")
        .map_err(|_| "word/document.xml not found inside .docx".to_string())?
        .read_to_string(&mut doc_xml)
        .map_err(|e| e.to_string())?;

    // Scaffold the target Project first
    let project_root = create_project(&CreateProjectRequest {
        parent_dir: parent_dir.to_path_buf(),
        folder_name: folder_name.to_string(),
        kind,
        include_bib: true,
        include_figures: true,
        metadata,
        format: FormatProfile::default(),
    })?;

    // Extract embedded images into figures/bab1/
    let mut images_extracted = 0usize;
    let bab1_fig_dir = project_root.join("figures").join("bab1");
    fs::create_dir_all(&bab1_fig_dir).map_err(|e| e.to_string())?;
    for i in 0..archive.len() {
        let Ok(mut entry) = archive.by_index(i) else {
            continue;
        };
        let Ok(name) = entry.name().map(|n| n.to_string()) else {
            continue;
        };
        if let Some(img_name) = name.strip_prefix("word/media/") {
            if !img_name.is_empty() {
                let mut buf = Vec::new();
                if entry.read_to_end(&mut buf).is_ok() {
                    let _ = fs::write(bab1_fig_dir.join(img_name), buf);
                    images_extracted += 1;
                }
            }
        }
    }

    // Parse paragraphs from <w:p>...</w:p>
    let p_re = Regex::new(r"(?s)<w:p\b[^>]*>(.*?)</w:p>").expect("valid regex");
    let style_re = Regex::new(r#"<w:pStyle\s+w:val="([^"]+)""#).expect("valid regex");
    let run_re = Regex::new(r"(?s)<w:r\b[^>]*>(.*?)</w:r>").expect("valid regex");
    let text_re = Regex::new(r"(?s)<w:t(?:\s[^>]*)?>(.*?)</w:t>").expect("valid regex");

    let mut chapters: Vec<(String, Vec<String>)> = Vec::new();
    let mut current_title = String::from("Pendahuluan");
    let mut current_lines: Vec<String> = Vec::new();
    let mut in_bib = false;
    let mut bib_lines: Vec<String> = Vec::new();
    let mut warnings = Vec::new();

    for p_caps in p_re.captures_iter(&doc_xml) {
        let p_xml = &p_caps[1];
        if p_xml.contains("<m:oMath") {
            warnings.push(
                "Equation (OMML) kept as Raw Block placeholder for manual review.".to_string(),
            );
            current_lines.push("% TODO: review imported Word equation\n".to_string());
            continue;
        }

        let style = style_re
            .captures(p_xml)
            .map(|c| c[1].to_lowercase())
            .unwrap_or_default();

        let mut para_latex = String::new();
        for r_caps in run_re.captures_iter(p_xml) {
            let r_xml = &r_caps[1];
            let mut run_txt = String::new();
            for t_caps in text_re.captures_iter(r_xml) {
                run_txt.push_str(&unescape_xml(&t_caps[1]));
            }
            if run_txt.is_empty() {
                continue;
            }
            let escaped = escape_latex_text(&run_txt);
            if r_xml.contains("<w:b/>") || r_xml.contains("<w:b ") {
                para_latex.push_str(&format!("\\textbf{{{escaped}}}"));
            } else if r_xml.contains("<w:i/>") || r_xml.contains("<w:i ") {
                para_latex.push_str(&format!("\\textit{{{escaped}}}"));
            } else if r_xml.contains("<w:u ") {
                para_latex.push_str(&format!("\\underline{{{escaped}}}"));
            } else {
                para_latex.push_str(&escaped);
            }
        }

        let clean = para_latex.trim().to_string();
        if clean.is_empty() {
            continue;
        }

        let lower = clean.to_lowercase();
        if lower.contains("daftar pustaka") || lower == "references" || lower == "bibliography" {
            in_bib = true;
            continue;
        }
        if in_bib {
            bib_lines.push(format!("- {clean}"));
            continue;
        }

        if style.contains("heading1") || style == "1" || lower.starts_with("bab ") {
            if !current_lines.is_empty() {
                chapters.push((current_title.clone(), current_lines.clone()));
                current_lines.clear();
            }
            current_title = clean;
        } else if style.contains("heading2") || style == "2" {
            current_lines.push(format!("\\section{{{clean}}}"));
        } else if style.contains("heading3") || style == "3" {
            current_lines.push(format!("\\subsection{{{clean}}}"));
        } else if style.contains("heading4") || style == "4" {
            current_lines.push(format!("\\subsubsection{{{clean}}}"));
        } else if p_xml.contains("<w:numPr>") {
            current_lines.push(format!(
                "\\begin{{itemize}}[noitemsep]\n  \\item {clean}\n\\end{{itemize}}"
            ));
        } else {
            current_lines.push(clean);
        }
    }

    if !current_lines.is_empty() {
        chapters.push((current_title, current_lines));
    }

    let chapter_files = [
        "chapters/bab1-pendahuluan.tex",
        "chapters/bab2-tinjauan-pustaka.tex",
        "chapters/bab3-metodologi.tex",
        "chapters/bab4-hasil-pembahasan.tex",
        "chapters/bab5-penutup.tex",
    ];

    for (idx, (title, lines)) in chapters.iter().enumerate() {
        let rel = chapter_files
            .get(idx)
            .map(|s| s.to_string())
            .unwrap_or_else(|| format!("chapters/bab{}-imported.tex", idx + 1));
        let body = format!("\\chapter{{{title}}}\n\n{}\n", lines.join("\n\n"));
        let dst = project_root.join(&rel);
        if let Some(parent) = dst.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        fs::write(dst, body).map_err(|e| e.to_string())?;
    }

    if !bib_lines.is_empty() {
        fs::write(
            project_root.join("notes").join("daftar-pustaka-dari-word.md"),
            format!("# Daftar Pustaka dari Word\n\nKonversikan ke `references.bib` melalui DOI/ISBN:\n\n{}\n", bib_lines.join("\n")),
        )
        .map_err(|e| e.to_string())?;
    }

    Ok(DocxImportReport {
        project_root,
        chapters_created: chapters.len(),
        images_extracted,
        warnings,
    })
}

fn unescape_xml(raw: &str) -> String {
    raw.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
}

fn escape_latex_text(raw: &str) -> String {
    raw.replace('\\', "\\textbackslash{}")
        .replace('&', "\\&")
        .replace('%', "\\%")
        .replace('$', "\\$")
        .replace('#', "\\#")
        .replace('_', "\\_")
        .replace('{', "\\{")
        .replace('}', "\\}")
}

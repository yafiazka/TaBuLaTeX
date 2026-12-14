use std::collections::{HashMap, HashSet};
use std::fs;

use regex::Regex;
use serde::{Deserialize, Serialize};

use crate::abbreviations::load_abbreviations;
use crate::index::{build_project_index, count_latex_words};
use crate::project::{strip_latex_comment, Project};
use crate::revisions::list_revisions;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CheckSeverity {
    Error,
    Warning,
}

/// A single issue reported by "Check before submitting" (#60).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubmissionIssue {
    pub severity: CheckSeverity,
    pub category: String,
    pub file_path: String,
    pub line: u32,
    pub message_en: String,
    pub message_id: String,
}

/// Run all Submission Check rules.
pub fn run_submission_check(project: &Project) -> Vec<SubmissionIssue> {
    let mut issues = Vec::new();
    let index = build_project_index(project);

    // Collect all \cite, \ref, \ac, and label counts across Section Files
    let cite_re = Regex::new(r"\\cite[pt]?\{([^}]+)\}").expect("valid regex");
    let ref_re = Regex::new(r"\\(?:auto|eq|c|page)?ref\{([^}]+)\}").expect("valid regex");
    let img_re = Regex::new(r"\\includegraphics(?:\[[^\]]*\])?\{([^}]+)\}").expect("valid regex");
    let ac_re = Regex::new(r"\\ac[splf]*\{([^}]+)\}").expect("valid regex");

    let mut cited_keys: HashSet<String> = HashSet::new();
    let mut referenced_labels: HashSet<String> = HashSet::new();
    let mut used_acronyms: HashSet<String> = HashSet::new();
    let mut label_counts: HashMap<String, Vec<(String, u32)>> = HashMap::new();

    for l in &index.labels {
        label_counts
            .entry(l.label.clone())
            .or_default()
            .push((l.file_path.clone(), l.line));
    }

    let bib_keys: HashSet<String> = index.references.iter().map(|r| r.key.clone()).collect();

    for section in &project.section_files {
        let Ok(content) = fs::read_to_string(&section.absolute_path) else {
            continue;
        };
        let stripped: String = content
            .lines()
            .map(strip_latex_comment)
            .collect::<Vec<_>>()
            .join("\n");

        // Empty Section File check
        if stripped.trim().is_empty() {
            issues.push(SubmissionIssue {
                severity: CheckSeverity::Warning,
                category: "empty".to_string(),
                file_path: section.relative_path.clone(),
                line: 1,
                message_en: format!("Section File '{}' is empty.", section.relative_path),
                message_id: format!("Section File '{}' masih kosong.", section.relative_path),
            });
            continue;
        }

        // Abstract word limit & keyword count check
        if section.relative_path.contains("abstrak") || section.relative_path.contains("abstract") {
            let wc = count_latex_words(&content);
            if wc > 250 {
                issues.push(SubmissionIssue {
                    severity: CheckSeverity::Warning,
                    category: "abstract".to_string(),
                    file_path: section.relative_path.clone(),
                    line: 1,
                    message_en: format!("Abstract has {wc} words (recommended max 250 words)."),
                    message_id: format!(
                        "Abstrak memiliki {wc} kata (batas umum maksimal 250 kata)."
                    ),
                });
            }
            if let Some(kw_line) = content.lines().find(|l| {
                let low = l.to_lowercase();
                low.contains("kata kunci") || low.contains("keywords")
            }) {
                let after_colon = kw_line.split(':').nth(1).unwrap_or("");
                let kw_count = after_colon
                    .split(',')
                    .filter(|s| !s.trim().is_empty())
                    .count();
                if !(3..=5).contains(&kw_count) {
                    issues.push(SubmissionIssue {
                        severity: CheckSeverity::Warning,
                        category: "abstract".to_string(),
                        file_path: section.relative_path.clone(),
                        line: 1,
                        message_en: format!("Abstract lists {kw_count} keywords (expected 3–5)."),
                        message_id: format!(
                            "Abstrak mencantumkan {kw_count} kata kunci (seharusnya 3–5)."
                        ),
                    });
                }
            }
        }

        // Scan line-by-line for TODO, ??, missing refs/cites, missing images, Format Profile drift
        for (idx, raw_line) in content.lines().enumerate() {
            let line_num = (idx + 1) as u32;
            let line = strip_latex_comment(raw_line);

            if line.contains("TODO") || line.contains("??") {
                issues.push(SubmissionIssue {
                    severity: CheckSeverity::Warning,
                    category: "todo".to_string(),
                    file_path: section.relative_path.clone(),
                    line: line_num,
                    message_en: "Leftover 'TODO' or '??' marker found.".to_string(),
                    message_id: "Masih terdapat penanda 'TODO' atau '??'.".to_string(),
                });
            }

            if line.contains("\\geometry{") || line.contains("\\setmainfont{") {
                issues.push(SubmissionIssue {
                    severity: CheckSeverity::Warning,
                    category: "format_drift".to_string(),
                    file_path: section.relative_path.clone(),
                    line: line_num,
                    message_en: "Hard-coded page margin or font command inside Section File (keep in style/format.sty).".to_string(),
                    message_id: "Pengaturan margin atau font ditulis langsung di Section File (sebaiknya di style/format.sty).".to_string(),
                });
            }

            for caps in cite_re.captures_iter(line) {
                for key in caps[1].split(',').map(str::trim) {
                    if key.is_empty() {
                        continue;
                    }
                    cited_keys.insert(key.to_string());
                    if !bib_keys.is_empty() && !bib_keys.contains(key) {
                        issues.push(SubmissionIssue {
                            severity: CheckSeverity::Error,
                            category: "citation".to_string(),
                            file_path: section.relative_path.clone(),
                            line: line_num,
                            message_en: format!(
                                "Citation '{key}' has no entry in Reference Library."
                            ),
                            message_id: format!(
                                "Sitasi '{key}' tidak ditemukan di Reference Library (.bib)."
                            ),
                        });
                    }
                }
            }

            for caps in ref_re.captures_iter(line) {
                let lbl = caps[1].trim().to_string();
                referenced_labels.insert(lbl.clone());
                if !label_counts.contains_key(&lbl) {
                    issues.push(SubmissionIssue {
                        severity: CheckSeverity::Error,
                        category: "reference".to_string(),
                        file_path: section.relative_path.clone(),
                        line: line_num,
                        message_en: format!("Cross-reference '{lbl}' points to a missing \\label."),
                        message_id: format!(
                            "Referensi silang '{lbl}' merujuk ke \\label yang tidak ada."
                        ),
                    });
                }
            }

            for caps in img_re.captures_iter(line) {
                let img_path = caps[1].trim();
                if !img_path.starts_with('\\') && !project.root.join(img_path).is_file() {
                    issues.push(SubmissionIssue {
                        severity: CheckSeverity::Error,
                        category: "figure".to_string(),
                        file_path: section.relative_path.clone(),
                        line: line_num,
                        message_en: format!("Missing image file '{img_path}'."),
                        message_id: format!("Berkas gambar '{img_path}' tidak ditemukan."),
                    });
                }
            }

            for caps in ac_re.captures_iter(line) {
                used_acronyms.insert(caps[1].trim().to_string());
            }
        }
    }

    // Duplicate labels
    for (lbl, locs) in &label_counts {
        if locs.len() > 1 {
            issues.push(SubmissionIssue {
                severity: CheckSeverity::Error,
                category: "label".to_string(),
                file_path: locs[1].0.clone(),
                line: locs[1].1,
                message_en: format!("Duplicate label '{lbl}' (defined {} times).", locs.len()),
                message_id: format!("Label ganda '{lbl}' (didefinisikan {} kali).", locs.len()),
            });
        }
    }

    // Unreferenced Figures, Tables, Equations
    for item in &index.outline {
        if matches!(
            item.kind,
            crate::index::OutlineItemKind::Figure
                | crate::index::OutlineItemKind::Table
                | crate::index::OutlineItemKind::Equation
        ) {
            if let Some(ref lbl) = item.label {
                if !referenced_labels.contains(lbl) {
                    issues.push(SubmissionIssue {
                        severity: CheckSeverity::Warning,
                        category: "unreferenced".to_string(),
                        file_path: item.file_path.clone(),
                        line: item.line,
                        message_en: format!(
                            "'{}' (\\label{{{lbl}}}) is never referred to in text.",
                            item.title
                        ),
                        message_id: format!(
                            "'{}' (\\label{{{lbl}}}) belum pernah dirujuk di dalam teks.",
                            item.title
                        ),
                    });
                }
            } else {
                issues.push(SubmissionIssue {
                    severity: CheckSeverity::Warning,
                    category: "missing_label".to_string(),
                    file_path: item.file_path.clone(),
                    line: item.line,
                    message_en: format!("'{}' has no \\label.", item.title),
                    message_id: format!("'{}' belum memiliki \\label.", item.title),
                });
            }
        }
    }

    // Unused References in .bib
    for entry in &index.references {
        if !cited_keys.contains(&entry.key) {
            issues.push(SubmissionIssue {
                severity: CheckSeverity::Warning,
                category: "unused_bib".to_string(),
                file_path: "references.bib".to_string(),
                line: 1,
                message_en: format!("Reference '{}' is never cited.", entry.key),
                message_id: format!("Referensi '{}' belum pernah disitasi.", entry.key),
            });
        }
    }

    // Open Revisions
    for rev in list_revisions(project) {
        if rev.status == "open" {
            issues.push(SubmissionIssue {
                severity: CheckSeverity::Warning,
                category: "revision".to_string(),
                file_path: rev.file_path,
                line: rev.line,
                message_en: format!(
                    "Open Revision {} from {}: {}",
                    rev.id, rev.author, rev.comment
                ),
                message_id: format!(
                    "Revisi {} masih terbuka dari {}: {}",
                    rev.id, rev.author, rev.comment
                ),
            });
        }
    }

    // Unused Abbreviations
    for abbr in load_abbreviations(&project.root) {
        if !used_acronyms.contains(&abbr.id) {
            issues.push(SubmissionIssue {
                severity: CheckSeverity::Warning,
                category: "abbreviation".to_string(),
                file_path: "front/singkatan.tex".to_string(),
                line: 1,
                message_en: format!(
                    "Abbreviation '{}' ({}) is defined but never used.",
                    abbr.short, abbr.id
                ),
                message_id: format!(
                    "Singkatan '{}' ({}) didefinisikan tetapi belum dipakai.",
                    abbr.short, abbr.id
                ),
            });
        }
    }

    issues
}

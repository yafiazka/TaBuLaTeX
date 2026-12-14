use std::fs;
use std::path::Path;

use regex::Regex;
use serde::{Deserialize, Serialize};

use crate::project::Project;

/// Supervisor feedback Revision attached to a text range via LaTeX comments (ADR 0005).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RevisionItem {
    pub id: String,
    /// `"open"` or `"resolved"`
    pub status: String,
    pub author: String,
    pub date: String,
    pub comment: String,
    pub target_text: String,
    pub file_path: String,
    pub line: u32,
}

/// Parse all Revisions across every Section File in the Project (#58).
pub fn list_revisions(project: &Project) -> Vec<RevisionItem> {
    let mut items = Vec::new();
    for section in &project.section_files {
        let Ok(content) = fs::read_to_string(&section.absolute_path) else {
            continue;
        };
        items.extend(parse_revisions_in_text(&content, &section.relative_path));
    }
    items
}

pub fn parse_revisions_in_text(source: &str, file_path: &str) -> Vec<RevisionItem> {
    let start_re =
        Regex::new(r#"^%\s*tabulatex:revision\s+(\S+)\s+(open|resolved)\s+"([^"]*)"\s+(\S+)"#)
            .expect("valid regex");
    let end_re = Regex::new(r"^%\s*tabulatex:end\s+(\S+)").expect("valid regex");

    let mut out = Vec::new();
    let lines: Vec<&str> = source.lines().collect();
    let mut i = 0usize;

    while i < lines.len() {
        let line = lines[i].trim();
        if let Some(caps) = start_re.captures(line) {
            let id = caps[1].to_string();
            let status = caps[2].to_string();
            let author = caps[3].to_string();
            let date = caps[4].to_string();
            let line_num = (i + 1) as u32;

            let mut comments = Vec::new();
            let mut target_lines = Vec::new();
            let mut j = i + 1;
            while j < lines.len() {
                let l = lines[j].trim();
                if let Some(ecaps) = end_re.captures(l) {
                    if ecaps[1] == id {
                        break;
                    }
                }
                if let Some(c) = l.strip_prefix("% >") {
                    comments.push(c.trim().to_string());
                } else {
                    target_lines.push(lines[j]);
                }
                j += 1;
            }

            out.push(RevisionItem {
                id,
                status,
                author,
                date,
                comment: comments.join("\n"),
                target_text: target_lines.join("\n"),
                file_path: file_path.to_string(),
                line: line_num,
            });
            i = j + 1;
            continue;
        }
        i += 1;
    }

    out
}

/// Attach a new Revision marker around a selected byte range in a Section File (ADR 0005).
pub fn add_revision(
    file_path: &Path,
    byte_start: usize,
    byte_end: usize,
    author: &str,
    date: &str,
    comment: &str,
) -> Result<String, String> {
    let content = fs::read_to_string(file_path).map_err(|e| e.to_string())?;
    if byte_start > byte_end || byte_end > content.len() {
        return Err("Selection range out of bounds.".to_string());
    }
    let existing_count = parse_revisions_in_text(&content, "").len();
    let id = format!("r{}", existing_count + 1);

    let before = &content[..byte_start];
    let selected = &content[byte_start..byte_end];
    let after = &content[byte_end..];

    let mut out = String::new();
    out.push_str(before);
    if !before.is_empty() && !before.ends_with('\n') {
        out.push('\n');
    }
    out.push_str(&format!(
        "% tabulatex:revision {id} open \"{}\" {date}\n",
        author.replace('"', "'")
    ));
    for c_line in comment.lines() {
        out.push_str(&format!("% > {c_line}\n"));
    }
    out.push_str(selected);
    if !selected.ends_with('\n') {
        out.push('\n');
    }
    out.push_str(&format!("% tabulatex:end {id}\n"));
    out.push_str(after);

    fs::write(file_path, out).map_err(|e| e.to_string())?;
    Ok(id)
}

/// Toggle a Revision between `open` and `resolved` (#58).
pub fn set_revision_status(
    file_path: &Path,
    revision_id: &str,
    new_status: &str,
) -> Result<(), String> {
    let content = fs::read_to_string(file_path).map_err(|e| e.to_string())?;
    let pat = format!(
        r"(?m)^(%\s*tabulatex:revision\s+{}\s+)(?:open|resolved)(\s+)",
        regex::escape(revision_id)
    );
    let re = Regex::new(&pat).map_err(|e| e.to_string())?;
    let updated = re
        .replace(&content, format!("${{1}}{new_status}${{2}}"))
        .to_string();
    fs::write(file_path, updated).map_err(|e| e.to_string())
}

/// Remove all resolved Revision markers across the Project (#58).
pub fn remove_resolved_revisions(project: &Project) -> Result<usize, String> {
    let mut removed = 0usize;
    for section in &project.section_files {
        let Ok(content) = fs::read_to_string(&section.absolute_path) else {
            continue;
        };
        let (cleaned, count) = strip_revisions_matching(&content, false);
        if count > 0 {
            fs::write(&section.absolute_path, cleaned).map_err(|e| e.to_string())?;
            removed += count;
        }
    }
    Ok(removed)
}

/// Strip ALL Revision markers from `.tex` source (used for clean Export, ADR 0005 / #59).
pub fn strip_all_revisions(source: &str) -> String {
    strip_revisions_matching(source, true).0
}

fn strip_revisions_matching(source: &str, strip_open_too: bool) -> (String, usize) {
    let start_re =
        Regex::new(r#"^%\s*tabulatex:revision\s+(\S+)\s+(open|resolved)\s+"[^"]*"\s+\S+"#)
            .expect("valid regex");
    let end_re = Regex::new(r"^%\s*tabulatex:end\s+(\S+)").expect("valid regex");

    let mut out = Vec::new();
    let mut skipping_id: Option<String> = None;
    let mut count = 0usize;

    for line in source.lines() {
        let trimmed = line.trim();
        if let Some(caps) = start_re.captures(trimmed) {
            let status = &caps[2];
            if strip_open_too || status == "resolved" {
                skipping_id = Some(caps[1].to_string());
                count += 1;
                continue;
            }
        }
        if let Some(ref sid) = skipping_id {
            if trimmed.starts_with("% >") {
                continue;
            }
            if let Some(ecaps) = end_re.captures(trimmed) {
                if &ecaps[1] == sid {
                    skipping_id = None;
                    continue;
                }
            }
        }
        out.push(line);
    }

    let mut joined = out.join("\n");
    if source.ends_with('\n') && !joined.ends_with('\n') {
        joined.push('\n');
    }
    (joined, count)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn adds_parses_resolves_and_strips_revisions() {
        let dir = TempDir::new().unwrap();
        let file = dir.path().join("bab1.tex");
        fs::write(&file, "Kalimat pertama. Kalimat kedua.\n").unwrap();

        let id = add_revision(&file, 17, 31, "Pembimbing 1", "2026-12-14", "Perjelas.").unwrap();
        let text = fs::read_to_string(&file).unwrap();
        let parsed = parse_revisions_in_text(&text, "bab1.tex");
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].id, id);
        assert_eq!(parsed[0].status, "open");

        set_revision_status(&file, &id, "resolved").unwrap();
        let clean = strip_all_revisions(&fs::read_to_string(&file).unwrap());
        assert!(!clean.contains("tabulatex:revision"));
        assert!(clean.contains("Kalimat kedua."));
    }
}

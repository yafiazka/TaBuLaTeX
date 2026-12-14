use std::collections::HashMap;
use std::fs;

use regex::Regex;
use serde::{Deserialize, Serialize};
use tabulatex_bib::{parse_bib, ReferenceEntry};

use crate::project::{strip_latex_comment, Project, SectionKind};

/// Kind of item in the Project Outline.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OutlineItemKind {
    Heading,
    Figure,
    Table,
    Equation,
}

/// A heading or optional leaf (Figure, Table, Equation) in the Project Outline (#50).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OutlineItem {
    pub id: String,
    pub kind: OutlineItemKind,
    /// 0 = chapter, 1 = section, 2 = subsection, 3 = subsubsection (for headings)
    pub level: u8,
    pub title: String,
    pub section_id: String,
    pub file_path: String,
    pub line: u32,
    pub byte_start: usize,
    pub byte_end: usize,
    pub label: Option<String>,
}

/// A `\label{...}` anchor discovered in the Project (#46, #53).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LabelEntry {
    pub label: String,
    /// e.g. `fig`, `tab`, `eq`, `sec`, `chap`, `app`, or `other`
    pub group: String,
    pub file_path: String,
    pub line: u32,
}

/// Full Project symbol index used by completion, Outline, Command Palette, and Goals.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectIndex {
    pub outline: Vec<OutlineItem>,
    pub labels: Vec<LabelEntry>,
    pub references: Vec<ReferenceEntry>,
    pub word_counts: HashMap<String, usize>,
    pub total_chapter_words: usize,
}

/// Search match returned by Project-wide Find & Replace (#53).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SearchMatch {
    pub file_path: String,
    pub line: u32,
    pub line_text: String,
    pub byte_start: usize,
    pub byte_end: usize,
}

/// Preview item for Rename Label across the Project (#53).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LabelRenameOccurrence {
    pub file_path: String,
    pub line: u32,
    pub snippet: String,
}

/// Scan all Section Files and `.bib` files in a Project to build the live index.
pub fn build_project_index(project: &Project) -> ProjectIndex {
    let mut outline = Vec::new();
    let mut labels = Vec::new();
    let mut word_counts = HashMap::new();
    let mut total_chapter_words = 0usize;

    let heading_re =
        Regex::new(r"^\\(chapter|section|subsection|subsubsection)\*?(?:\[[^\]]*\])?\{([^}]*)\}")
            .expect("valid regex");
    let label_re = Regex::new(r"\\label\{([^}]+)\}").expect("valid regex");
    let caption_re = Regex::new(r"\\caption\{([^}]*)\}").expect("valid regex");
    let env_re = Regex::new(r"^\\begin\{(figure|table|equation|align)\*?\}").expect("valid regex");

    let mut counter = 0usize;

    for section in &project.section_files {
        let Ok(content) = fs::read_to_string(&section.absolute_path) else {
            continue;
        };
        let words = count_latex_words(&content);
        word_counts.insert(section.relative_path.clone(), words);
        if section.kind == SectionKind::Chapter {
            total_chapter_words += words;
        }

        let mut offset = 0usize;
        let lines: Vec<&str> = content.split_inclusive('\n').collect();
        struct ActiveEnv {
            name: String,
            start: usize,
            line: u32,
            label: Option<String>,
            caption: Option<String>,
        }
        let mut active_env: Option<ActiveEnv> = None;

        for (idx, raw_line) in lines.iter().enumerate() {
            let line_num = (idx + 1) as u32;
            let trimmed = strip_latex_comment(raw_line).trim();
            let line_len = raw_line.len();

            if let Some(caps) = label_re.captures(trimmed) {
                let lbl = caps[1].trim().to_string();
                let group = classify_label(&lbl);
                labels.push(LabelEntry {
                    label: lbl.clone(),
                    group,
                    file_path: section.relative_path.clone(),
                    line: line_num,
                });
                if let Some(ref mut env) = active_env {
                    env.label = Some(lbl);
                }
            }

            if let Some(caps) = caption_re.captures(trimmed) {
                if let Some(ref mut env) = active_env {
                    env.caption = Some(caps[1].trim().to_string());
                }
            }

            if let Some(caps) = heading_re.captures(trimmed) {
                let level = match &caps[1] {
                    "chapter" => 0,
                    "section" => 1,
                    "subsection" => 2,
                    _ => 3,
                };
                counter += 1;
                outline.push(OutlineItem {
                    id: format!("out-{counter}"),
                    kind: OutlineItemKind::Heading,
                    level,
                    title: caps[2].trim().to_string(),
                    section_id: section.id.clone(),
                    file_path: section.relative_path.clone(),
                    line: line_num,
                    byte_start: offset,
                    byte_end: offset + line_len,
                    label: None,
                });
            } else if let Some(caps) = env_re.captures(trimmed) {
                active_env = Some(ActiveEnv {
                    name: caps[1].to_string(),
                    start: offset,
                    line: line_num,
                    label: None,
                    caption: None,
                });
            } else if let Some(ref env) = active_env {
                if trimmed.contains(&format!("\\end{{{}}}", env.name)) {
                    let kind = match env.name.as_str() {
                        "figure" => OutlineItemKind::Figure,
                        "table" => OutlineItemKind::Table,
                        _ => OutlineItemKind::Equation,
                    };
                    let title = env
                        .caption
                        .clone()
                        .or_else(|| env.label.clone())
                        .unwrap_or_else(|| env.name.clone());
                    counter += 1;
                    outline.push(OutlineItem {
                        id: format!("out-{counter}"),
                        kind,
                        level: 4,
                        title,
                        section_id: section.id.clone(),
                        file_path: section.relative_path.clone(),
                        line: env.line,
                        byte_start: env.start,
                        byte_end: offset + line_len,
                        label: env.label.clone(),
                    });
                    active_env = None;
                }
            }

            offset += line_len;
        }
    }

    // Parse all `.bib` files referenced by the Project
    let mut references = Vec::new();
    for rel in &project.document_files {
        if rel.ends_with(".bib") {
            if let Ok(bib_src) = fs::read_to_string(project.root.join(rel)) {
                references.extend(parse_bib(&bib_src));
            }
        }
    }
    if references.is_empty() && project.root.join("references.bib").is_file() {
        if let Ok(bib_src) = fs::read_to_string(project.root.join("references.bib")) {
            references.extend(parse_bib(&bib_src));
        }
    }

    ProjectIndex {
        outline,
        labels,
        references,
        word_counts,
        total_chapter_words,
    }
}

/// Move a heading and its content (until the next heading of same/higher level)
/// within the same Section File or across Section Files (#50).
pub fn move_outline_heading(
    project: &Project,
    from_file: &str,
    from_line: u32,
    to_file: &str,
    to_line: u32,
) -> Result<(), String> {
    if from_file == to_file && from_line == to_line {
        return Ok(());
    }

    let from_path = project.root.join(from_file);
    let to_path = project.root.join(to_file);
    let from_src = fs::read_to_string(&from_path).map_err(|e| e.to_string())?;
    let (start, end) = heading_subtree_span(&from_src, from_line)
        .ok_or_else(|| format!("Could not locate heading at {from_file}:{from_line}"))?;

    let chunk = from_src[start..end].trim_end().to_string();
    let mut from_without = String::new();
    from_without.push_str(from_src[..start].trim_end_matches('\n'));
    let tail = from_src[end..].trim_start_matches('\n');
    if !from_without.is_empty() && !tail.is_empty() {
        from_without.push_str("\n\n");
    }
    from_without.push_str(tail);
    if !from_without.ends_with('\n') && !from_without.is_empty() {
        from_without.push('\n');
    }

    if from_file == to_file {
        let insert_at = line_start_offset(&from_without, to_line).unwrap_or(from_without.len());
        let mut rebuilt = String::new();
        rebuilt.push_str(&from_without[..insert_at]);
        if !rebuilt.is_empty() && !rebuilt.ends_with("\n\n") {
            if !rebuilt.ends_with('\n') {
                rebuilt.push('\n');
            }
            rebuilt.push('\n');
        }
        rebuilt.push_str(&chunk);
        rebuilt.push_str("\n\n");
        rebuilt.push_str(from_without[insert_at..].trim_start_matches('\n'));
        fs::write(&from_path, rebuilt).map_err(|e| e.to_string())?;
    } else {
        let to_src = fs::read_to_string(&to_path).map_err(|e| e.to_string())?;
        let insert_at = line_start_offset(&to_src, to_line).unwrap_or(to_src.len());
        let mut to_rebuilt = String::new();
        to_rebuilt.push_str(&to_src[..insert_at]);
        if !to_rebuilt.is_empty() && !to_rebuilt.ends_with("\n\n") {
            if !to_rebuilt.ends_with('\n') {
                to_rebuilt.push('\n');
            }
            to_rebuilt.push('\n');
        }
        to_rebuilt.push_str(&chunk);
        to_rebuilt.push_str("\n\n");
        to_rebuilt.push_str(to_src[insert_at..].trim_start_matches('\n'));
        fs::write(&from_path, from_without).map_err(|e| e.to_string())?;
        fs::write(&to_path, to_rebuilt).map_err(|e| e.to_string())?;
    }

    Ok(())
}

/// Search across the Project (current Section File or all Section Files, optionally Notes) (#53).
pub fn search_project(
    project: &Project,
    query: &str,
    match_case: bool,
    whole_word: bool,
    use_regex: bool,
    scope_file: Option<&str>,
    include_notes: bool,
) -> Result<Vec<SearchMatch>, String> {
    if query.is_empty() {
        return Ok(Vec::new());
    }
    let pattern = if use_regex {
        query.to_string()
    } else {
        let escaped = regex::escape(query);
        if whole_word {
            format!(r"\b{escaped}\b")
        } else {
            escaped
        }
    };
    let final_pat = if match_case {
        pattern
    } else {
        format!("(?i){pattern}")
    };
    let re = Regex::new(&final_pat).map_err(|e| format!("Invalid search pattern: {e}"))?;

    let mut targets: Vec<String> = if let Some(file) = scope_file {
        vec![file.to_string()]
    } else {
        let mut list: Vec<String> = project
            .section_files
            .iter()
            .map(|s| s.relative_path.clone())
            .collect();
        if include_notes {
            list.extend(
                project
                    .notes
                    .iter()
                    .filter(|n| n.is_markdown)
                    .map(|n| n.relative_path.clone()),
            );
        }
        list
    };
    targets.dedup();

    let mut matches = Vec::new();
    for rel in targets {
        let Ok(content) = fs::read_to_string(project.root.join(&rel)) else {
            continue;
        };
        let mut offset = 0usize;
        for (idx, line) in content.split_inclusive('\n').enumerate() {
            let line_num = (idx + 1) as u32;
            let trimmed_line = line.trim_end_matches(['\r', '\n']);
            for m in re.find_iter(trimmed_line) {
                matches.push(SearchMatch {
                    file_path: rel.clone(),
                    line: line_num,
                    line_text: trimmed_line.to_string(),
                    byte_start: offset + m.start(),
                    byte_end: offset + m.end(),
                });
            }
            offset += line.len();
        }
    }

    Ok(matches)
}

/// Replace all matches across target files, rewriting only files with matches (#53).
pub fn replace_in_project(
    project: &Project,
    query: &str,
    replacement: &str,
    match_case: bool,
    whole_word: bool,
    use_regex: bool,
    scope_file: Option<&str>,
) -> Result<usize, String> {
    let matches = search_project(
        project, query, match_case, whole_word, use_regex, scope_file, false,
    )?;
    if matches.is_empty() {
        return Ok(0);
    }

    let mut by_file: HashMap<String, Vec<SearchMatch>> = HashMap::new();
    for m in &matches {
        by_file
            .entry(m.file_path.clone())
            .or_default()
            .push(m.clone());
    }

    for (rel, mut file_matches) in by_file {
        let path = project.root.join(&rel);
        let mut text = fs::read_to_string(&path).map_err(|e| e.to_string())?;
        file_matches.sort_by_key(|m| m.byte_start);
        for m in file_matches.into_iter().rev() {
            text.replace_range(m.byte_start..m.byte_end, replacement);
        }
        fs::write(path, text).map_err(|e| e.to_string())?;
    }

    Ok(matches.len())
}

/// Preview all `\label{old}` and `\ref`/`\autoref`/`\eqref`/`\cref` occurrences (#53).
pub fn preview_rename_label(project: &Project, old_label: &str) -> Vec<LabelRenameOccurrence> {
    let pat = format!(
        r"\\(?:label|ref|autoref|eqref|cref|pageref)\{{{}\}}",
        regex::escape(old_label)
    );
    let Ok(re) = Regex::new(&pat) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for section in &project.section_files {
        let Ok(content) = fs::read_to_string(&section.absolute_path) else {
            continue;
        };
        for (idx, line) in content.lines().enumerate() {
            if re.is_match(line) {
                out.push(LabelRenameOccurrence {
                    file_path: section.relative_path.clone(),
                    line: (idx + 1) as u32,
                    snippet: line.trim().to_string(),
                });
            }
        }
    }
    out
}

/// Rename a `\label` and every `\ref`/`\autoref`/`\eqref`/`\cref` pointing to it across the Project (#53).
pub fn rename_label_across_project(
    project: &Project,
    old_label: &str,
    new_label: &str,
) -> Result<usize, String> {
    if old_label.trim().is_empty() || new_label.trim().is_empty() || old_label == new_label {
        return Ok(0);
    }
    let pat = format!(
        r"(\\(?:label|ref|autoref|eqref|cref|pageref)\{{){}(\}})",
        regex::escape(old_label)
    );
    let re = Regex::new(&pat).map_err(|e| e.to_string())?;
    let mut count = 0usize;

    for section in &project.section_files {
        let Ok(content) = fs::read_to_string(&section.absolute_path) else {
            continue;
        };
        let matches = re.find_iter(&content).count();
        if matches > 0 {
            let updated = re
                .replace_all(&content, format!("${{1}}{new_label}${{2}}"))
                .to_string();
            fs::write(&section.absolute_path, updated).map_err(|e| e.to_string())?;
            count += matches;
        }
    }
    Ok(count)
}

/// Count prose words in a Section File (excluding comments, math, and commands).
pub fn count_latex_words(source: &str) -> usize {
    let math_block_re = Regex::new(
        r"(?s)\\begin\{(?:equation|align|gather)\*?\}[\s\S]*?\\end\{(?:equation|align|gather)\*?\}",
    )
    .expect("valid regex");
    let inline_math_re = Regex::new(r"\$[^$]*\$").expect("valid regex");
    let cmd_re = Regex::new(r"\\[A-Za-z@]+\*?(?:\[[^\]]*\])?").expect("valid regex");

    let no_comments: String = source
        .lines()
        .map(strip_latex_comment)
        .collect::<Vec<_>>()
        .join(" ");
    let no_display = math_block_re.replace_all(&no_comments, " ");
    let no_math = inline_math_re.replace_all(&no_display, " ");
    let no_cmds = cmd_re.replace_all(&no_math, " ");

    no_cmds
        .split(|c: char| !c.is_alphanumeric() && c != '-' && c != '\'')
        .filter(|w| w.chars().any(char::is_alphanumeric))
        .count()
}

fn classify_label(label: &str) -> String {
    if label.starts_with("fig:") {
        "Figure".to_string()
    } else if label.starts_with("tab:") {
        "Table".to_string()
    } else if label.starts_with("eq:") {
        "Equation".to_string()
    } else if label.starts_with("chap:") {
        "Chapter".to_string()
    } else if label.starts_with("sec:") {
        "Section".to_string()
    } else if label.starts_with("app:") {
        "Appendix".to_string()
    } else {
        "Other".to_string()
    }
}

fn heading_subtree_span(source: &str, target_line: u32) -> Option<(usize, usize)> {
    let heading_re =
        Regex::new(r"^\\(chapter|section|subsection|subsubsection)\*?").expect("valid regex");
    let mut start_offset: Option<(usize, u8)> = None;
    let mut offset = 0usize;

    for (idx, raw_line) in source.split_inclusive('\n').enumerate() {
        let line_num = (idx + 1) as u32;
        let trimmed = strip_latex_comment(raw_line).trim();
        if let Some(caps) = heading_re.captures(trimmed) {
            let lvl = match &caps[1] {
                "chapter" => 0,
                "section" => 1,
                "subsection" => 2,
                _ => 3,
            };
            if let Some((start, base_lvl)) = start_offset {
                if lvl <= base_lvl {
                    return Some((start, offset));
                }
            } else if line_num == target_line {
                start_offset = Some((offset, lvl));
            }
        }
        offset += raw_line.len();
    }

    start_offset.map(|(start, _)| (start, source.len()))
}

fn line_start_offset(source: &str, target_line: u32) -> Option<usize> {
    if target_line <= 1 {
        return Some(0);
    }
    let mut offset = 0usize;
    for (idx, line) in source.split_inclusive('\n').enumerate() {
        if (idx + 1) as u32 == target_line {
            return Some(offset);
        }
        offset += line.len();
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::project::discover_project;
    use tempfile::TempDir;

    #[test]
    fn renames_label_across_project_and_moves_outline_heading() {
        let dir = TempDir::new().unwrap();
        fs::create_dir_all(dir.path().join("chapters")).unwrap();
        fs::write(
            dir.path().join("main.tex"),
            "\\documentclass{book}\n\\begin{document}\n\\include{chapters/bab1}\n\\include{chapters/bab2}\n\\end{document}\n",
        )
        .unwrap();
        fs::write(
            dir.path().join("chapters/bab1.tex"),
            "\\chapter{Satu}\n\\section{Latar}\n\\label{sec:lama}\nIsi latar.\n\\section{Tujuan}\nIsi tujuan.\n",
        )
        .unwrap();
        fs::write(
            dir.path().join("chapters/bab2.tex"),
            "\\chapter{Dua}\nLihat Bagian~\\ref{sec:lama}.\n",
        )
        .unwrap();

        let proj = discover_project(dir.path()).unwrap();
        let renamed = rename_label_across_project(&proj, "sec:lama", "sec:baru").unwrap();
        assert_eq!(renamed, 2);

        move_outline_heading(&proj, "chapters/bab1.tex", 2, "chapters/bab1.tex", 5).unwrap();
        let updated_bab1 = fs::read_to_string(dir.path().join("chapters/bab1.tex")).unwrap();
        let pos_tujuan = updated_bab1.find("\\section{Tujuan}").unwrap();
        let pos_latar = updated_bab1.find("\\section{Latar}").unwrap();
        assert!(pos_tujuan < pos_latar);
    }
}

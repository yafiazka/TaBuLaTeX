use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use regex::Regex;
use serde::{Deserialize, Serialize};
use thiserror::Error;
use walkdir::WalkDir;

use crate::config::ProjectConfig;
use crate::format_profile::FormatProfile;
use crate::metadata::ProjectMetadata;

/// Classification of a Section File inside a Project (see GLOSSARY.md).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SectionKind {
    FrontMatter,
    Chapter,
    BackMatter,
}

/// Tab palette tokens defined in DESIGN.md.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TabColor {
    Mint,
    Lavender,
    Pink,
    Sky,
    Cream,
}

const CHAPTER_COLORS: [TabColor; 4] = [
    TabColor::Mint,
    TabColor::Lavender,
    TabColor::Pink,
    TabColor::Sky,
];

/// A single `.tex` Section File shown as one Tab on the right edge of the notebook.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SectionFile {
    pub id: String,
    pub title: String,
    pub relative_path: String,
    pub absolute_path: PathBuf,
    pub kind: SectionKind,
    pub color: TabColor,
    pub is_main: bool,
}

/// A writer-only Note file (`notes/` or matched by `exclude` globs). Never a Tab, never compiled or exported.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NoteFile {
    pub relative_path: String,
    pub absolute_path: PathBuf,
    pub name: String,
    pub is_markdown: bool,
}

/// A tabulatex Project: a folder holding a Main File, ordered Section Files, Notes, unused files, and document membership.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Project {
    pub name: String,
    pub root: PathBuf,
    pub main_file: PathBuf,
    pub main_file_relative: String,
    pub section_files: Vec<SectionFile>,
    pub notes: Vec<NoteFile>,
    pub unused_files: Vec<String>,
    /// All relative file paths that belong to the compiled document (used by clean Export).
    pub document_files: Vec<String>,
    pub has_metadata: bool,
    pub has_format_profile: bool,
    pub metadata: Option<ProjectMetadata>,
    pub format_profile: FormatProfile,
}

#[derive(Debug, Error)]
pub enum ProjectError {
    #[error("project folder does not exist or is not a directory: {0}")]
    InvalidRoot(PathBuf),
    #[error(
        "could not find a Main File (no main.tex or single .tex file with \\documentclass) in {0}"
    )]
    MainFileNotFound(PathBuf),
    #[error("multiple .tex files contain \\documentclass in {0}; could not determine Main File")]
    AmbiguousMainFile(PathBuf),
    #[error("I/O error reading {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
}

/// Strip an unescaped `%` comment from a single LaTeX line.
pub fn strip_latex_comment(line: &str) -> &str {
    let bytes = line.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'\\' {
            i += 2;
            continue;
        }
        if bytes[i] == b'%' {
            return &line[..i];
        }
        i += 1;
    }
    line
}

/// Discover a Project from a folder on disk, following the thesis Project Layout.
pub fn discover_project(root: impl AsRef<Path>) -> Result<Project, ProjectError> {
    let root = root.as_ref();
    if !root.is_dir() {
        return Err(ProjectError::InvalidRoot(root.to_path_buf()));
    }
    let root = root.canonicalize().map_err(|source| ProjectError::Io {
        path: root.to_path_buf(),
        source,
    })?;

    let config = ProjectConfig::load(&root);
    let exclude_matcher = config.exclude_matcher();

    let main_file = detect_main_file(&root)?;
    let main_file_relative = to_unix_relative(&root, &main_file);

    let mut visited = HashSet::new();
    visited.insert(main_file.clone());

    let mut reachable_assets: HashSet<String> = HashSet::new();
    reachable_assets.insert(main_file_relative.clone());

    let mut raw_sections = Vec::new();
    let mut current_matter: Option<SectionKind> = None;
    collect_included_sections(
        &root,
        &main_file,
        &mut current_matter,
        &mut visited,
        &mut raw_sections,
        &mut reachable_assets,
        &exclude_matcher,
    )?;

    // Track `style/` files as document support files (never Tabs, always included in Export).
    let style_dir = root.join("style");
    if style_dir.is_dir() {
        for entry in WalkDir::new(&style_dir).into_iter().filter_map(Result::ok) {
            if entry.path().is_file() {
                if let Ok(canon) = entry.path().canonicalize() {
                    reachable_assets.insert(to_unix_relative(&root, &canon));
                }
            }
        }
    }

    let mut section_files = Vec::new();
    if raw_sections.is_empty() {
        let content = read_text(&main_file)?;
        let title = extract_title(&main_file, &content);
        section_files.push(SectionFile {
            id: main_file_relative.clone(),
            title,
            relative_path: main_file_relative.clone(),
            absolute_path: main_file.clone(),
            kind: SectionKind::Chapter,
            color: TabColor::Mint,
            is_main: true,
        });
    } else {
        let mut chapter_idx = 0usize;
        for (path, matter_hint) in raw_sections {
            let rel = to_unix_relative(&root, &path);
            reachable_assets.insert(rel.clone());

            // `metadata.tex` and files inside `style/` are part of the document, not page Tabs.
            if rel == "metadata.tex" || rel.starts_with("style/") {
                continue;
            }
            // Notes or excluded files never become Tabs.
            if is_note_path(&rel, &exclude_matcher) {
                continue;
            }

            let content = read_text(&path).unwrap_or_default();
            let override_cfg = config.sections.get(&rel);

            let kind = override_cfg
                .and_then(|o| o.kind)
                .unwrap_or_else(|| classify_section(&rel, &content, matter_hint));

            let default_color = match kind {
                SectionKind::FrontMatter => TabColor::Cream,
                SectionKind::Chapter => {
                    let c = CHAPTER_COLORS[chapter_idx % CHAPTER_COLORS.len()];
                    chapter_idx += 1;
                    c
                }
                SectionKind::BackMatter => TabColor::Sky,
            };
            let color = override_cfg.and_then(|o| o.color).unwrap_or(default_color);
            let title = override_cfg
                .and_then(|o| o.title.clone())
                .unwrap_or_else(|| extract_title(&path, &content));

            section_files.push(SectionFile {
                id: rel.clone(),
                title,
                relative_path: rel,
                absolute_path: path,
                kind,
                color,
                is_main: false,
            });
        }
    }

    // Walk Project to classify Notes vs Unused files (Issues #32 & #40).
    let mut notes = Vec::new();
    let mut unused_files = Vec::new();

    for entry in WalkDir::new(&root)
        .into_iter()
        .filter_entry(|e| {
            let name = e.file_name().to_string_lossy();
            !matches!(
                name.as_ref(),
                ".git" | ".tabulatex" | ".tabulatex-build" | "build" | "node_modules" | "target"
            )
        })
        .filter_map(Result::ok)
    {
        if !entry.path().is_file() {
            continue;
        }
        let Ok(canon) = entry.path().canonicalize() else {
            continue;
        };
        let rel = to_unix_relative(&root, &canon);
        if is_ignored_auxiliary(&rel) {
            continue;
        }

        if is_note_path(&rel, &exclude_matcher) {
            let ext = canon
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("")
                .to_lowercase();
            let name = canon
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or(&rel)
                .to_string();
            notes.push(NoteFile {
                relative_path: rel,
                absolute_path: canon,
                name,
                is_markdown: matches!(ext.as_str(), "md" | "markdown" | "txt"),
            });
        } else if !reachable_assets.contains(&rel) {
            unused_files.push(rel);
        }
    }

    notes.sort_by(|a, b| a.relative_path.cmp(&b.relative_path));
    unused_files.sort();

    let mut document_files: Vec<String> = reachable_assets
        .into_iter()
        .filter(|rel| !is_note_path(rel, &exclude_matcher))
        .collect();
    document_files.sort();

    let has_metadata = root.join("metadata.tex").is_file();
    let has_format_profile = root.join("style").join("format.sty").is_file();
    let metadata = ProjectMetadata::load_from_project(&root);
    let format_profile = FormatProfile::load_from_project(&root);

    let name = root
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("Untitled Project")
        .to_string();

    Ok(Project {
        name,
        root,
        main_file,
        main_file_relative,
        section_files,
        notes,
        unused_files,
        document_files,
        has_metadata,
        has_format_profile,
        metadata,
        format_profile,
    })
}

fn is_note_path(rel: &str, exclude_matcher: &globset::GlobSet) -> bool {
    rel.starts_with("notes/") || exclude_matcher.is_match(rel)
}

fn is_ignored_auxiliary(rel: &str) -> bool {
    if rel == ".gitignore"
        || rel == ".DS_Store"
        || rel.ends_with("/.DS_Store")
        || rel.ends_with("/.gitkeep")
    {
        return true;
    }
    let aux_exts = [
        ".aux",
        ".log",
        ".out",
        ".toc",
        ".lof",
        ".lot",
        ".bbl",
        ".blg",
        ".synctex.gz",
        ".pdf",
    ];
    aux_exts.iter().any(|ext| rel.ends_with(ext))
}

fn detect_main_file(root: &Path) -> Result<PathBuf, ProjectError> {
    let main_tex = root.join("main.tex");
    if main_tex.is_file() {
        return Ok(main_tex);
    }

    let docclass_re = Regex::new(r"\\documentclass\b").expect("valid regex");
    let mut candidates = Vec::new();

    let entries = fs::read_dir(root).map_err(|source| ProjectError::Io {
        path: root.to_path_buf(),
        source,
    })?;

    for entry in entries {
        let entry = entry.map_err(|source| ProjectError::Io {
            path: root.to_path_buf(),
            source,
        })?;
        let path = entry.path();
        if path.is_file() && path.extension().and_then(|e| e.to_str()) == Some("tex") {
            let content = read_text(&path)?;
            let has_docclass = content
                .lines()
                .map(strip_latex_comment)
                .any(|line| docclass_re.is_match(line));
            if has_docclass {
                candidates.push(path);
            }
        }
    }

    match candidates.len() {
        0 => Err(ProjectError::MainFileNotFound(root.to_path_buf())),
        1 => Ok(candidates.remove(0)),
        _ => Err(ProjectError::AmbiguousMainFile(root.to_path_buf())),
    }
}

fn collect_included_sections(
    root: &Path,
    file: &Path,
    current_matter: &mut Option<SectionKind>,
    visited: &mut HashSet<PathBuf>,
    out: &mut Vec<(PathBuf, Option<SectionKind>)>,
    reachable_assets: &mut HashSet<String>,
    exclude_matcher: &globset::GlobSet,
) -> Result<(), ProjectError> {
    let content = read_text(file)?;
    let directive_re = Regex::new(
        r"\\(frontmatter|mainmatter|backmatter|appendix)\b|\\(?:include|input)\s*\{([^}]+)\}|\\includegraphics(?:\[[^\]]*\])?\s*\{([^}]+)\}|\\(?:bibliography|addbibresource)\s*\{([^}]+)\}|\\(?:usepackage|documentclass)(?:\[[^\]]*\])?\s*\{([^}]+)\}",
    )
    .expect("valid regex");

    let parent_dir = file.parent().unwrap_or(root);

    for raw_line in content.lines() {
        let line = strip_latex_comment(raw_line);
        for caps in directive_re.captures_iter(line) {
            if let Some(matter) = caps.get(1) {
                *current_matter = match matter.as_str() {
                    "frontmatter" => Some(SectionKind::FrontMatter),
                    "mainmatter" => Some(SectionKind::Chapter),
                    "backmatter" | "appendix" => Some(SectionKind::BackMatter),
                    _ => *current_matter,
                };
            } else if let Some(target_match) = caps.get(2) {
                let target_raw = target_match.as_str().trim();
                if target_raw.is_empty() {
                    continue;
                }
                if let Some(resolved) =
                    resolve_path_with_exts(root, parent_dir, target_raw, &["tex"])
                {
                    let rel = to_unix_relative(root, &resolved);
                    if is_note_path(&rel, exclude_matcher) {
                        continue;
                    }
                    if visited.insert(resolved.clone()) {
                        out.push((resolved.clone(), *current_matter));
                        collect_included_sections(
                            root,
                            &resolved,
                            current_matter,
                            visited,
                            out,
                            reachable_assets,
                            exclude_matcher,
                        )?;
                    }
                }
            } else if let Some(img_match) = caps.get(3) {
                let target = img_match.as_str().trim();
                if let Some(resolved) = resolve_path_with_exts(
                    root,
                    parent_dir,
                    target,
                    &["png", "jpg", "jpeg", "pdf", "svg"],
                ) {
                    reachable_assets.insert(to_unix_relative(root, &resolved));
                }
            } else if let Some(bib_match) = caps.get(4) {
                for item in bib_match.as_str().split(',') {
                    let target = item.trim();
                    if let Some(resolved) =
                        resolve_path_with_exts(root, parent_dir, target, &["bib"])
                    {
                        reachable_assets.insert(to_unix_relative(root, &resolved));
                    }
                }
            } else if let Some(pkg_match) = caps.get(5) {
                for item in pkg_match.as_str().split(',') {
                    let target = item.trim();
                    if let Some(resolved) =
                        resolve_path_with_exts(root, parent_dir, target, &["sty", "cls"])
                    {
                        reachable_assets.insert(to_unix_relative(root, &resolved));
                    }
                }
            }
        }
    }

    // Also inspect `style/format.sty` if `\tabulatexPrintBibliography` is used so `references.bib` is tracked.
    if content.contains("\\tabulatexPrintBibliography") {
        if let Some(resolved) = resolve_path_with_exts(root, root, "references", &["bib"]) {
            reachable_assets.insert(to_unix_relative(root, &resolved));
        }
    }
    if content.contains("\\logouniversitas") {
        if let Some(meta) = ProjectMetadata::load_from_project(root) {
            if let Some(resolved) =
                resolve_path_with_exts(root, root, &meta.logo_path, &["png", "jpg", "pdf"])
            {
                reachable_assets.insert(to_unix_relative(root, &resolved));
            }
        }
    }

    Ok(())
}

fn resolve_path_with_exts(
    root: &Path,
    parent_dir: &Path,
    target: &str,
    exts: &[&str],
) -> Option<PathBuf> {
    let mut candidates = vec![root.join(target), parent_dir.join(target)];
    for ext in exts {
        candidates.push(root.join(format!("{target}.{ext}")));
        candidates.push(parent_dir.join(format!("{target}.{ext}")));
    }

    for candidate in candidates {
        if candidate.is_file() {
            if let Ok(canon) = candidate.canonicalize() {
                if canon.starts_with(root) {
                    return Some(canon);
                }
            }
        }
    }
    None
}

fn classify_section(
    relative_path: &str,
    content: &str,
    matter_hint: Option<SectionKind>,
) -> SectionKind {
    // Issue #32: Section File kind comes from its folder first (`front/`, `chapters/`, `back/`).
    if relative_path.starts_with("front/") {
        return SectionKind::FrontMatter;
    }
    if relative_path.starts_with("chapters/") {
        return SectionKind::Chapter;
    }
    if relative_path.starts_with("back/") {
        return SectionKind::BackMatter;
    }

    if let Some(kind) = matter_hint {
        return kind;
    }

    let lower_path = relative_path.to_lowercase();
    let front_keywords = [
        "front",
        "cover",
        "sampul",
        "title",
        "judul",
        "approval",
        "pengesahan",
        "abstract",
        "abstrak",
        "preface",
        "pengantar",
        "acknowledg",
        "toc",
        "daftar",
    ];
    if front_keywords.iter().any(|k| lower_path.contains(k)) {
        return SectionKind::FrontMatter;
    }

    let back_keywords = [
        "back",
        "appendix",
        "appendices",
        "lampiran",
        "bib",
        "pustaka",
        "referen",
        "glossary",
        "glosarium",
        "jadwal",
    ];
    if back_keywords.iter().any(|k| lower_path.contains(k)) {
        return SectionKind::BackMatter;
    }

    let cleaned: String = content
        .lines()
        .map(strip_latex_comment)
        .collect::<Vec<_>>()
        .join("\n");
    if cleaned.contains("\\bibliography")
        || cleaned.contains("\\printbibliography")
        || cleaned.contains("\\tabulatexPrintBibliography")
    {
        return SectionKind::BackMatter;
    }

    SectionKind::Chapter
}

fn extract_title(path: &Path, content: &str) -> String {
    let heading_re =
        Regex::new(r"\\(?:chapter|section)\*?(?:\[[^\]]*\])?\{([^}]+)\}").expect("valid regex");
    for line in content.lines().map(strip_latex_comment) {
        if let Some(caps) = heading_re.captures(line) {
            let title = caps[1].trim();
            if !title.is_empty() {
                return title.to_string();
            }
        }
    }

    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Section");
    prettify_stem(stem)
}

fn prettify_stem(stem: &str) -> String {
    stem.split(['-', '_'])
        .filter(|part| !part.is_empty())
        .map(|part| {
            let mut chars = part.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn to_unix_relative(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}

fn read_text(path: &Path) -> Result<String, ProjectError> {
    fs::read_to_string(path).map_err(|source| ProjectError::Io {
        path: path.to_path_buf(),
        source,
    })
}

/// Reorder a Section File's `\include`/`\input` line inside the Main File (minimal-diff).
/// Moves the line referencing `from_relative` to the position of `to_relative`.
pub fn reorder_section_in_main(
    main_file: &Path,
    from_relative: &str,
    to_relative: &str,
) -> Result<(), String> {
    if from_relative == to_relative {
        return Ok(());
    }
    let content = fs::read_to_string(main_file).map_err(|e| e.to_string())?;
    let line_ending = if content.contains("\r\n") {
        "\r\n"
    } else {
        "\n"
    };
    let had_trailing_nl = content.ends_with('\n');
    let mut lines: Vec<String> = content.lines().map(String::from).collect();

    let from_idx = find_include_line(&lines, from_relative).ok_or_else(|| {
        format!("Could not find \\include/\\input for '{from_relative}' in Main File")
    })?;
    let to_idx = find_include_line(&lines, to_relative).ok_or_else(|| {
        format!("Could not find \\include/\\input for '{to_relative}' in Main File")
    })?;

    let moved = lines.remove(from_idx);
    lines.insert(to_idx, moved);

    let mut next = lines.join(line_ending);
    if had_trailing_nl {
        next.push_str(line_ending);
    }
    fs::write(main_file, next).map_err(|e| e.to_string())
}

fn find_include_line(lines: &[String], relative_path: &str) -> Option<usize> {
    let re = Regex::new(r"\\(?:include|input)\s*\{([^}]+)\}").expect("valid regex");
    let target_norm = relative_path.replace('\\', "/");
    let target_no_ext = target_norm.strip_suffix(".tex").unwrap_or(&target_norm);

    for (idx, line) in lines.iter().enumerate() {
        let uncommented = strip_latex_comment(line);
        if let Some(caps) = re.captures(uncommented) {
            let arg = caps[1].trim().replace('\\', "/");
            let arg_no_ext = arg.strip_suffix(".tex").unwrap_or(&arg);
            if arg == target_norm || arg_no_ext == target_no_ext {
                return Some(idx);
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn write_file(base: &Path, rel: &str, content: &str) {
        let full = base.join(rel);
        if let Some(parent) = full.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(full, content).unwrap();
    }

    #[test]
    fn discovers_layout_notes_unused_and_overrides() {
        let dir = TempDir::new().unwrap();
        write_file(
            dir.path(),
            "main.tex",
            r#"
\documentclass[12pt]{book}
\input{metadata}
\begin{document}
\frontmatter
\input{front/cover}
\mainmatter
\include{chapters/bab1}
\backmatter
\include{back/pustaka}
\end{document}
"#,
        );
        write_file(dir.path(), "metadata.tex", "\\newcommand{\\judul}{Skripsi}");
        write_file(dir.path(), "front/cover.tex", "% Cover");
        write_file(dir.path(), "chapters/bab1.tex", "\\chapter{Pendahuluan}");
        write_file(dir.path(), "back/pustaka.tex", "\\bibliography{references}");
        write_file(dir.path(), "references.bib", "@book{k, title={T}}");
        write_file(dir.path(), "notes/bimbingan.md", "# Bimbingan");
        write_file(dir.path(), "client/brief.txt", "Confidential");
        write_file(dir.path(), "old-draft.tex", "Unused old draft");
        write_file(
            dir.path(),
            ".tabulatex/project.toml",
            "exclude = [\"client/**\"]\n[sections.\"chapters/bab1.tex\"]\ncolor = \"pink\"\n",
        );

        let project = discover_project(dir.path()).unwrap();
        // metadata.tex is NOT a Tab, notes/ and old-draft.tex are NOT Tabs
        let ids: Vec<&str> = project
            .section_files
            .iter()
            .map(|s| s.id.as_str())
            .collect();
        assert_eq!(
            ids,
            vec!["front/cover.tex", "chapters/bab1.tex", "back/pustaka.tex"]
        );
        assert_eq!(project.section_files[1].color, TabColor::Pink);

        // Notes include notes/bimbingan.md and client/brief.txt
        let note_paths: Vec<&str> = project
            .notes
            .iter()
            .map(|n| n.relative_path.as_str())
            .collect();
        assert_eq!(note_paths, vec!["client/brief.txt", "notes/bimbingan.md"]);

        // Unused files include old-draft.tex
        assert_eq!(project.unused_files, vec!["old-draft.tex"]);

        // Document membership includes main.tex, metadata.tex, sections, and references.bib
        assert!(project
            .document_files
            .contains(&"references.bib".to_string()));
        assert!(project.document_files.contains(&"metadata.tex".to_string()));
        assert!(!project
            .document_files
            .contains(&"notes/bimbingan.md".to_string()));
    }

    #[test]
    fn opens_non_conforming_folder_in_include_order() {
        let dir = TempDir::new().unwrap();
        write_file(
            dir.path(),
            "thesis.tex",
            "\\documentclass{article}\n\\begin{document}\n\\input{part_two}\n\\input{part_one}\n\\end{document}\n",
        );
        write_file(dir.path(), "part_two.tex", "\\section{Second}");
        write_file(dir.path(), "part_one.tex", "\\section{First}");

        let project = discover_project(dir.path()).unwrap();
        let ids: Vec<&str> = project
            .section_files
            .iter()
            .map(|s| s.id.as_str())
            .collect();
        assert_eq!(ids, vec!["part_two.tex", "part_one.tex"]);
    }

    #[test]
    fn detects_single_file_project_with_documentclass() {
        let dir = TempDir::new().unwrap();
        write_file(
            dir.path(),
            "skripsi.tex",
            "\\documentclass{article}\n\\begin{document}\n\\section{Intro}\nHello\n\\end{document}\n",
        );

        let project = discover_project(dir.path()).unwrap();
        assert_eq!(project.main_file_relative, "skripsi.tex");
        assert_eq!(project.section_files.len(), 1);
        assert!(project.section_files[0].is_main);
        assert_eq!(project.section_files[0].title, "Intro");
    }

    #[test]
    fn avoids_cycles_in_nested_inputs() {
        let dir = TempDir::new().unwrap();
        write_file(
            dir.path(),
            "main.tex",
            "\\documentclass{book}\n\\input{a}\n",
        );
        write_file(dir.path(), "a.tex", "\\chapter{A}\n\\input{b}\n");
        write_file(dir.path(), "b.tex", "\\section{B}\n\\input{a}\n");

        let project = discover_project(dir.path()).unwrap();
        let ids: Vec<&str> = project
            .section_files
            .iter()
            .map(|s| s.id.as_str())
            .collect();
        assert_eq!(ids, vec!["a.tex", "b.tex"]);
    }

    #[test]
    fn errors_when_no_main_file_exists() {
        let dir = TempDir::new().unwrap();
        write_file(
            dir.path(),
            "notes.tex",
            "% \\documentclass{article}\nJust notes.",
        );

        let err = discover_project(dir.path()).unwrap_err();
        assert!(matches!(err, ProjectError::MainFileNotFound(_)));
    }

    #[test]
    fn discovers_canonical_example_project_contoh_skripsi() {
        let example_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("..")
            .join("examples")
            .join("contoh-skripsi");
        let project = discover_project(&example_dir).unwrap();
        assert_eq!(project.main_file_relative, "main.tex");
        assert!(project.has_metadata);
        assert!(project.has_format_profile);
        // 8 front + 5 chapters + 3 back = 16 Tabs; notes/ & metadata.tex & style/ are NOT Tabs
        assert_eq!(project.section_files.len(), 16);
        assert_eq!(project.notes.len(), 3);
        assert!(project
            .notes
            .iter()
            .all(|n| n.relative_path.starts_with("notes/")));
        assert!(project.unused_files.is_empty());
        assert!(project
            .document_files
            .contains(&"references.bib".to_string()));
        assert!(project
            .document_files
            .contains(&"style/format.sty".to_string()));
        assert!(project
            .document_files
            .contains(&"figures/bab3/alur-penelitian.png".to_string()));
    }

    #[test]
    fn reorders_section_files_inside_main_tex_minimally() {
        let dir = TempDir::new().unwrap();
        let main_path = dir.path().join("main.tex");
        write_file(
            dir.path(),
            "main.tex",
            "\\documentclass{book}\n\\begin{document}\n\\frontmatter\n\\input{front/cover}\n\\input{front/judul-dalam}\n\\end{document}\n",
        );
        write_file(dir.path(), "front/cover.tex", "% Cover");
        write_file(dir.path(), "front/judul-dalam.tex", "% Judul Dalam");

        reorder_section_in_main(&main_path, "front/cover.tex", "front/judul-dalam.tex").unwrap();
        let project = discover_project(dir.path()).unwrap();
        let ids: Vec<&str> = project
            .section_files
            .iter()
            .map(|s| s.id.as_str())
            .collect();
        assert_eq!(ids, vec!["front/judul-dalam.tex", "front/cover.tex"]);
    }
}

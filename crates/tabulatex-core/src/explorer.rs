use std::fs;
use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};

/// A node in the Project file tree (displayed in the Explorer sidebar).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileTreeNode {
    pub name: String,
    pub relative_path: String,
    pub absolute_path: PathBuf,
    pub is_dir: bool,
    pub children: Vec<FileTreeNode>,
}

const IGNORED_DIRS: &[&str] = &[
    ".git",
    ".tabulatex-build",
    "build",
    "node_modules",
    "target",
];

/// Build a sorted recursive directory tree for a Project root.
pub fn list_project_tree(project_root: &Path) -> std::io::Result<Vec<FileTreeNode>> {
    let canon_root = project_root.canonicalize()?;
    build_children(&canon_root, &canon_root)
}

fn build_children(root: &Path, dir: &Path) -> std::io::Result<Vec<FileTreeNode>> {
    let mut dirs = Vec::new();
    let mut files = Vec::new();

    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();

        if name == ".DS_Store" || name == ".gitkeep" {
            continue;
        }
        if path.is_dir() && IGNORED_DIRS.contains(&name.as_str()) {
            continue;
        }

        let rel = path
            .strip_prefix(root)
            .unwrap_or(&path)
            .to_string_lossy()
            .replace('\\', "/");

        if path.is_dir() {
            let children = build_children(root, &path)?;
            dirs.push(FileTreeNode {
                name,
                relative_path: rel,
                absolute_path: path,
                is_dir: true,
                children,
            });
        } else {
            files.push(FileTreeNode {
                name,
                relative_path: rel,
                absolute_path: path,
                is_dir: false,
                children: Vec::new(),
            });
        }
    }

    dirs.sort_by_key(|a| a.name.to_lowercase());
    files.sort_by_key(|a| a.name.to_lowercase());
    dirs.extend(files);
    Ok(dirs)
}

/// Safely resolve a relative path inside `project_root`, rejecting `..` escapes.
pub fn resolve_sandboxed_path(project_root: &Path, relative: &str) -> Result<PathBuf, String> {
    let cleaned = relative.trim().trim_start_matches(['/', '\\']);
    if cleaned.is_empty() {
        return Err("Path cannot be empty.".to_string());
    }
    let rel_path = Path::new(cleaned);
    for comp in rel_path.components() {
        match comp {
            Component::Normal(_) => {}
            _ => return Err(format!("Invalid relative path: {relative}")),
        }
    }
    Ok(project_root.join(rel_path))
}

pub fn create_project_file(
    project_root: &Path,
    relative_path: &str,
    initial_content: &str,
) -> Result<PathBuf, String> {
    let target = resolve_sandboxed_path(project_root, relative_path)?;
    if target.exists() {
        return Err(format!("File already exists: {relative_path}"));
    }
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    fs::write(&target, initial_content).map_err(|e| e.to_string())?;
    Ok(target)
}

pub fn create_project_folder(project_root: &Path, relative_path: &str) -> Result<PathBuf, String> {
    let target = resolve_sandboxed_path(project_root, relative_path)?;
    if target.exists() {
        return Err(format!("Folder already exists: {relative_path}"));
    }
    fs::create_dir_all(&target).map_err(|e| e.to_string())?;
    Ok(target)
}

pub fn rename_project_entry(
    project_root: &Path,
    from_relative: &str,
    to_relative: &str,
) -> Result<PathBuf, String> {
    let from = resolve_sandboxed_path(project_root, from_relative)?;
    let to = resolve_sandboxed_path(project_root, to_relative)?;
    if !from.exists() {
        return Err(format!("Path does not exist: {from_relative}"));
    }
    if to.exists() {
        return Err(format!("Destination already exists: {to_relative}"));
    }
    if let Some(parent) = to.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    fs::rename(&from, &to).map_err(|e| e.to_string())?;
    Ok(to)
}

pub fn delete_project_entry(project_root: &Path, relative_path: &str) -> Result<(), String> {
    let target = resolve_sandboxed_path(project_root, relative_path)?;
    if !target.exists() {
        return Err(format!("Path does not exist: {relative_path}"));
    }
    if target.is_dir() {
        fs::remove_dir_all(&target).map_err(|e| e.to_string())
    } else {
        fs::remove_file(&target).map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn creates_renames_lists_and_deletes_entries_safely() {
        let dir = TempDir::new().unwrap();
        create_project_folder(dir.path(), "chapters").unwrap();
        create_project_file(dir.path(), "chapters/bab1.tex", "\\chapter{One}").unwrap();

        // Reject path traversal
        assert!(create_project_file(dir.path(), "../escape.tex", "bad").is_err());

        let tree = list_project_tree(dir.path()).unwrap();
        assert_eq!(tree.len(), 1);
        assert_eq!(tree[0].name, "chapters");
        assert_eq!(tree[0].children[0].name, "bab1.tex");

        rename_project_entry(dir.path(), "chapters/bab1.tex", "chapters/bab1-intro.tex").unwrap();
        assert!(dir.path().join("chapters/bab1-intro.tex").is_file());

        delete_project_entry(dir.path(), "chapters/bab1-intro.tex").unwrap();
        assert!(!dir.path().join("chapters/bab1-intro.tex").exists());
    }
}

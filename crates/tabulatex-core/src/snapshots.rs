use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use walkdir::WalkDir;

use crate::project::Project;

/// Metadata for a manually saved Snapshot in `.tabulatex/snapshots/` (ADR 0006).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SnapshotInfo {
    pub id: String,
    pub name: String,
    pub created_ms: u64,
    pub file_count: usize,
}

/// Diff summary for one file when comparing the live Project against a Snapshot (#54).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SnapshotFileDiff {
    pub relative_path: String,
    pub status: String,
    pub snapshot_content: String,
    pub current_content: String,
}

fn snapshots_root(project_root: &Path) -> PathBuf {
    project_root.join(".tabulatex").join("snapshots")
}

/// List all saved Snapshots sorted newest-first.
pub fn list_snapshots(project_root: &Path) -> Vec<SnapshotInfo> {
    let root = snapshots_root(project_root);
    let Ok(entries) = fs::read_dir(root) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for entry in entries.flatten() {
        let manifest_path = entry.path().join("manifest.json");
        if let Ok(raw) = fs::read_to_string(manifest_path) {
            if let Ok(info) = serde_json::from_str::<SnapshotInfo>(&raw) {
                out.push(info);
            }
        }
    }
    out.sort_by_key(|a| std::cmp::Reverse(a.created_ms));
    out
}

/// Save a manual Snapshot of every document file + Notes (never `build/` or `.tabulatex/`).
pub fn create_snapshot(project: &Project, name: &str) -> Result<SnapshotInfo, String> {
    let clean_name = name.trim();
    if clean_name.is_empty() {
        return Err("Snapshot name cannot be empty.".to_string());
    }
    let now_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0);
    let mut id = format!("snap-{now_ms}");
    let mut suffix = 1u32;
    while snapshots_root(&project.root).join(&id).exists() {
        id = format!("snap-{now_ms}-{suffix}");
        suffix += 1;
    }
    let snap_dir = snapshots_root(&project.root).join(&id);
    let files_dir = snap_dir.join("files");
    fs::create_dir_all(&files_dir).map_err(|e| e.to_string())?;

    let mut targets: Vec<String> = project.document_files.clone();
    for note in &project.notes {
        targets.push(note.relative_path.clone());
    }
    targets.sort();
    targets.dedup();

    let mut copied = 0usize;
    for rel in &targets {
        let src = project.root.join(rel);
        if !src.is_file() {
            continue;
        }
        let dst = files_dir.join(rel);
        if let Some(parent) = dst.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        fs::copy(&src, &dst).map_err(|e| e.to_string())?;
        copied += 1;
    }

    let info = SnapshotInfo {
        id,
        name: clean_name.to_string(),
        created_ms: now_ms,
        file_count: copied,
    };
    let json = serde_json::to_string_pretty(&info).map_err(|e| e.to_string())?;
    fs::write(snap_dir.join("manifest.json"), json).map_err(|e| e.to_string())?;
    Ok(info)
}

/// Compare the current Project files against a saved Snapshot (#54).
pub fn compare_snapshot(
    project: &Project,
    snapshot_id: &str,
) -> Result<Vec<SnapshotFileDiff>, String> {
    let files_dir = snapshots_root(&project.root)
        .join(snapshot_id)
        .join("files");
    if !files_dir.is_dir() {
        return Err(format!("Snapshot '{snapshot_id}' not found."));
    }

    let mut snap_files: HashMap<String, String> = HashMap::new();
    for entry in WalkDir::new(&files_dir).into_iter().filter_map(Result::ok) {
        if !entry.path().is_file() {
            continue;
        }
        if let Ok(rel) = entry.path().strip_prefix(&files_dir) {
            let rel_str = rel.to_string_lossy().replace('\\', "/");
            if let Ok(text) = fs::read_to_string(entry.path()) {
                snap_files.insert(rel_str, text);
            }
        }
    }

    let mut cur_files: HashMap<String, String> = HashMap::new();
    for rel in project
        .document_files
        .iter()
        .chain(project.notes.iter().map(|n| &n.relative_path))
    {
        if let Ok(text) = fs::read_to_string(project.root.join(rel)) {
            cur_files.insert(rel.clone(), text);
        }
    }

    let mut all_paths: Vec<String> = snap_files.keys().chain(cur_files.keys()).cloned().collect();
    all_paths.sort();
    all_paths.dedup();

    let mut diffs = Vec::new();
    for rel in all_paths {
        let s = snap_files.get(&rel).cloned().unwrap_or_default();
        let c = cur_files.get(&rel).cloned().unwrap_or_default();
        if s == c {
            continue;
        }
        let status = if !snap_files.contains_key(&rel) {
            "added"
        } else if !cur_files.contains_key(&rel) {
            "removed"
        } else {
            "modified"
        };
        diffs.push(SnapshotFileDiff {
            relative_path: rel,
            status: status.to_string(),
            snapshot_content: s,
            current_content: c,
        });
    }

    Ok(diffs)
}

/// Restore one file or the entire Project from a Snapshot.
/// Always saves a `"Before restore ..."` Snapshot first so restores can be undone (#54).
pub fn restore_snapshot(
    project: &Project,
    snapshot_id: &str,
    only_relative_path: Option<&str>,
) -> Result<SnapshotInfo, String> {
    let files_dir = snapshots_root(&project.root)
        .join(snapshot_id)
        .join("files");
    if !files_dir.is_dir() {
        return Err(format!("Snapshot '{snapshot_id}' not found."));
    }

    let backup = create_snapshot(project, &format!("Before restore ({snapshot_id})"))?;

    if let Some(rel) = only_relative_path {
        let src = files_dir.join(rel);
        if !src.is_file() {
            return Err(format!("File '{rel}' is not in Snapshot '{snapshot_id}'."));
        }
        let dst = project.root.join(rel);
        if let Some(parent) = dst.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        fs::copy(src, dst).map_err(|e| e.to_string())?;
    } else {
        for entry in WalkDir::new(&files_dir).into_iter().filter_map(Result::ok) {
            if !entry.path().is_file() {
                continue;
            }
            if let Ok(rel) = entry.path().strip_prefix(&files_dir) {
                let dst = project.root.join(rel);
                if let Some(parent) = dst.parent() {
                    fs::create_dir_all(parent).map_err(|e| e.to_string())?;
                }
                fs::copy(entry.path(), dst).map_err(|e| e.to_string())?;
            }
        }
    }

    Ok(backup)
}

pub fn rename_snapshot(
    project_root: &Path,
    snapshot_id: &str,
    new_name: &str,
) -> Result<(), String> {
    let manifest_path = snapshots_root(project_root)
        .join(snapshot_id)
        .join("manifest.json");
    let raw = fs::read_to_string(&manifest_path).map_err(|e| e.to_string())?;
    let mut info: SnapshotInfo = serde_json::from_str(&raw).map_err(|e| e.to_string())?;
    info.name = new_name.trim().to_string();
    let json = serde_json::to_string_pretty(&info).map_err(|e| e.to_string())?;
    fs::write(manifest_path, json).map_err(|e| e.to_string())
}

pub fn delete_snapshot(project_root: &Path, snapshot_id: &str) -> Result<(), String> {
    let snap_dir = snapshots_root(project_root).join(snapshot_id);
    if snap_dir.is_dir() {
        fs::remove_dir_all(snap_dir).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::project::discover_project;
    use tempfile::TempDir;

    #[test]
    fn saves_compares_and_restores_snapshot_with_auto_backup() {
        let dir = TempDir::new().unwrap();
        fs::write(
            dir.path().join("main.tex"),
            "\\documentclass{article}\n\\begin{document}\nVersi 1\n\\end{document}\n",
        )
        .unwrap();

        let proj = discover_project(dir.path()).unwrap();
        let snap = create_snapshot(&proj, "Draft 1").unwrap();
        assert_eq!(list_snapshots(dir.path()).len(), 1);

        fs::write(
            dir.path().join("main.tex"),
            "\\documentclass{article}\n\\begin{document}\nVersi 2\n\\end{document}\n",
        )
        .unwrap();

        let diffs = compare_snapshot(&proj, &snap.id).unwrap();
        assert_eq!(diffs.len(), 1);
        assert_eq!(diffs[0].status, "modified");

        restore_snapshot(&proj, &snap.id, None).unwrap();
        let restored = fs::read_to_string(dir.path().join("main.tex")).unwrap();
        assert!(restored.contains("Versi 1"));
        assert_eq!(list_snapshots(dir.path()).len(), 2);
    }
}

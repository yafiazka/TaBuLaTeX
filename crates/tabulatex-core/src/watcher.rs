use std::path::{Path, PathBuf};

use notify::{Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use serde::{Deserialize, Serialize};

/// An external file change detected inside an open Project.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectFileEvent {
    pub paths: Vec<PathBuf>,
    pub kind: String,
}

/// Watches a Project directory recursively for external edits to `.tex` and `.bib` files.
pub struct ProjectWatcher {
    _watcher: RecommendedWatcher,
}

impl ProjectWatcher {
    pub fn start<F>(root: impl AsRef<Path>, mut on_change: F) -> notify::Result<Self>
    where
        F: FnMut(ProjectFileEvent) + Send + 'static,
    {
        let mut watcher = notify::recommended_watcher(move |res: notify::Result<Event>| {
            let Ok(event) = res else {
                return;
            };
            let is_relevant_kind = matches!(
                event.kind,
                EventKind::Create(_) | EventKind::Modify(_) | EventKind::Remove(_)
            );
            if !is_relevant_kind {
                return;
            }
            let relevant_paths: Vec<PathBuf> = event
                .paths
                .into_iter()
                .filter(|p| {
                    matches!(
                        p.extension().and_then(|e| e.to_str()),
                        Some("tex" | "bib" | "cls" | "sty")
                    )
                })
                .collect();
            if relevant_paths.is_empty() {
                return;
            }
            on_change(ProjectFileEvent {
                paths: relevant_paths,
                kind: format!("{:?}", event.kind),
            });
        })?;

        watcher.watch(root.as_ref(), RecursiveMode::Recursive)?;
        Ok(Self { _watcher: watcher })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::sync::mpsc;
    use std::time::Duration;
    use tempfile::TempDir;

    #[test]
    fn detects_external_tex_modification() {
        let dir = TempDir::new().unwrap();
        let tex_path = dir.path().join("main.tex");
        fs::write(&tex_path, "\\documentclass{article}\n").unwrap();

        let (tx, rx) = mpsc::channel();
        let _watcher = ProjectWatcher::start(dir.path(), move |event| {
            let _ = tx.send(event);
        })
        .unwrap();

        // Give the OS file watcher a brief moment to register.
        std::thread::sleep(Duration::from_millis(150));
        fs::write(&tex_path, "\\documentclass{article}\n% updated\n").unwrap();

        let event = rx.recv_timeout(Duration::from_secs(3));
        assert!(event.is_ok(), "expected file watcher event for main.tex");
    }
}

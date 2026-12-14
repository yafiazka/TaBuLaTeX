use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

const MAX_RECENT_PROJECTS: usize = 10;

/// Metadata for a recently opened Project.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecentProject {
    pub path: PathBuf,
    pub name: String,
    pub last_opened_ms: u64,
}

/// JSON-backed store for recent Projects.
#[derive(Debug, Clone)]
pub struct RecentProjectsStore {
    store_path: PathBuf,
}

impl RecentProjectsStore {
    pub fn new(store_path: impl Into<PathBuf>) -> Self {
        Self {
            store_path: store_path.into(),
        }
    }

    pub fn load(&self) -> Vec<RecentProject> {
        let Ok(raw) = fs::read_to_string(&self.store_path) else {
            return Vec::new();
        };
        serde_json::from_str::<Vec<RecentProject>>(&raw).unwrap_or_default()
    }

    pub fn record(
        &self,
        project_root: &Path,
        name: impl Into<String>,
    ) -> std::io::Result<Vec<RecentProject>> {
        let mut items = self.load();
        items.retain(|item| item.path != project_root);

        let now_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0);

        items.insert(
            0,
            RecentProject {
                path: project_root.to_path_buf(),
                name: name.into(),
                last_opened_ms: now_ms,
            },
        );
        items.truncate(MAX_RECENT_PROJECTS);

        if let Some(parent) = self.store_path.parent() {
            fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_string_pretty(&items)?;
        fs::write(&self.store_path, json)?;
        Ok(items)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn records_deduplicates_and_caps_recent_projects() {
        let dir = TempDir::new().unwrap();
        let store = RecentProjectsStore::new(dir.path().join("recent.json"));

        assert!(store.load().is_empty());

        store
            .record(Path::new("/tmp/thesis-a"), "Thesis A")
            .unwrap();
        store
            .record(Path::new("/tmp/thesis-b"), "Thesis B")
            .unwrap();
        store
            .record(Path::new("/tmp/thesis-a"), "Thesis A")
            .unwrap();

        let list = store.load();
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].name, "Thesis A");
        assert_eq!(list[1].name, "Thesis B");
    }
}

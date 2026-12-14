use std::collections::HashMap;
use std::fs;
use std::path::Path;

use globset::{Glob, GlobSet, GlobSetBuilder};
use serde::{Deserialize, Serialize};

use crate::goals::WritingGoals;
use crate::project::{SectionKind, TabColor};

/// Optional per-Section File override stored in `.tabulatex/project.toml`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SectionOverride {
    pub kind: Option<SectionKind>,
    pub color: Option<TabColor>,
    pub title: Option<String>,
}

/// Optional Project configuration stored at `.tabulatex/project.toml`.
/// Projects always work without this file.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectConfig {
    #[serde(default)]
    pub exclude: Vec<String>,
    #[serde(default)]
    pub sections: HashMap<String, SectionOverride>,
    #[serde(default)]
    pub goals: WritingGoals,
}

impl ProjectConfig {
    /// Load `.tabulatex/project.toml` if present; otherwise return defaults.
    pub fn load(project_root: &Path) -> Self {
        let path = project_root.join(".tabulatex").join("project.toml");
        let Ok(raw) = fs::read_to_string(path) else {
            return Self::default();
        };
        toml::from_str::<Self>(&raw).unwrap_or_default()
    }

    /// Build a compiled GlobSet from `exclude` globs.
    pub fn exclude_matcher(&self) -> GlobSet {
        let mut builder = GlobSetBuilder::new();
        for pattern in &self.exclude {
            if let Ok(glob) = Glob::new(pattern) {
                builder.add(glob);
            }
        }
        builder.build().unwrap_or_else(|_| GlobSet::empty())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn loads_project_toml_overrides_and_excludes() {
        let dir = TempDir::new().unwrap();
        fs::create_dir_all(dir.path().join(".tabulatex")).unwrap();
        fs::write(
            dir.path().join(".tabulatex/project.toml"),
            r#"
exclude = ["client/**", "*.docx"]

[sections."extra/intro.tex"]
kind = "front_matter"
color = "pink"
title = "Pengantar Khusus"
"#,
        )
        .unwrap();

        let cfg = ProjectConfig::load(dir.path());
        assert_eq!(cfg.exclude, vec!["client/**", "*.docx"]);
        let matcher = cfg.exclude_matcher();
        assert!(matcher.is_match("client/brief.pdf"));
        assert!(matcher.is_match("revisi.docx"));
        assert!(!matcher.is_match("chapters/bab1.tex"));

        let ov = cfg.sections.get("extra/intro.tex").unwrap();
        assert_eq!(ov.kind, Some(SectionKind::FrontMatter));
        assert_eq!(ov.color, Some(TabColor::Pink));
        assert_eq!(ov.title.as_deref(), Some("Pengantar Khusus"));
    }
}

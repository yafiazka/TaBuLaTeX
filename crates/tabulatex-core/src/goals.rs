use std::collections::HashMap;
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::config::ProjectConfig;
use crate::index::build_project_index;
use crate::project::Project;

/// Writing Goals stored in `.tabulatex/project.toml` under `[goals]` (#61).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct WritingGoals {
    #[serde(default)]
    pub target_words: u32,
    #[serde(default)]
    pub target_pages: u32,
    #[serde(default)]
    pub deadline: String,
    #[serde(default)]
    pub chapter_targets: HashMap<String, u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GoalsProgress {
    pub goals: WritingGoals,
    pub total_chapter_words: usize,
    pub chapter_words: HashMap<String, usize>,
}

pub fn get_goals_progress(project: &Project) -> GoalsProgress {
    let cfg = ProjectConfig::load(&project.root);
    let idx = build_project_index(project);
    GoalsProgress {
        goals: cfg.goals,
        total_chapter_words: idx.total_chapter_words,
        chapter_words: idx.word_counts,
    }
}

pub fn save_writing_goals(project_root: &Path, goals: &WritingGoals) -> Result<(), String> {
    let dir = project_root.join(".tabulatex");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let mut cfg = ProjectConfig::load(project_root);
    cfg.goals = goals.clone();
    let toml_str = toml::to_string_pretty(&cfg).map_err(|e| e.to_string())?;
    fs::write(dir.join("project.toml"), toml_str).map_err(|e| e.to_string())
}

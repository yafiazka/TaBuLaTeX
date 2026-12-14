use std::collections::HashSet;
use std::fs;
use std::path::Path;

use regex::Regex;
use serde::{Deserialize, Serialize};

use crate::project::strip_latex_comment;

/// A spell-check or PUEBI suggestion on a Section File (#55, #56).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WritingSuggestion {
    /// `"spell"` or `"puebi"`
    pub kind: String,
    pub line: u32,
    pub word: String,
    pub message_en: String,
    pub message_id: String,
    pub replacement: Option<String>,
}

const COMMON_FOREIGN_TERMS: &[&str] = &[
    "software",
    "hardware",
    "framework",
    "website",
    "database",
    "online",
    "offline",
    "interface",
    "user",
    "feedback",
    "workflow",
    "desktop",
    "server",
    "client",
    "browser",
    "plugin",
    "template",
    "open-source",
    "real-time",
    "preview",
    "render",
    "upload",
    "download",
    "backup",
    "snapshot",
];

/// Common Indonesian + English core vocabulary + user personal dictionary (`.tabulatex/dictionary.txt`).
pub fn load_personal_dictionary(project_root: &Path) -> HashSet<String> {
    let path = project_root.join(".tabulatex").join("dictionary.txt");
    let Ok(raw) = fs::read_to_string(path) else {
        return HashSet::new();
    };
    raw.lines()
        .map(|l| l.trim().to_lowercase())
        .filter(|l| !l.is_empty())
        .collect()
}

pub fn add_to_personal_dictionary(project_root: &Path, word: &str) -> Result<(), String> {
    let clean = word.trim().to_lowercase();
    if clean.is_empty() {
        return Ok(());
    }
    let dir = project_root.join(".tabulatex");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let path = dir.join("dictionary.txt");
    let mut set = load_personal_dictionary(project_root);
    set.insert(clean);
    let mut sorted: Vec<String> = set.into_iter().collect();
    sorted.sort();
    fs::write(path, format!("{}\n", sorted.join("\n"))).map_err(|e| e.to_string())
}

/// Analyze a Section File for PUEBI & spelling suggestions, skipping math, commands, and Raw Blocks (#55, #56).
pub fn check_writing_suggestions(project_root: &Path, source: &str) -> Vec<WritingSuggestion> {
    let mut suggestions = Vec::new();
    let personal_dict = load_personal_dictionary(project_root);

    let math_re = Regex::new(r"\$[^$]*\$").expect("valid regex");
    let cmd_re = Regex::new(r"\\[A-Za-z@]+\*?(?:\[[^\]]*\])?(?:\{[^}]*\})?").expect("valid regex");
    let space_punct_re = Regex::new(r"\s+([.,;:!?])").expect("valid regex");
    let double_space_re = Regex::new(r"\S {2,}\S").expect("valid regex");
    let di_verb_re = Regex::new(r"\bdi\s+(buat|tulis|uji|simpan|ambil|ubah|hapus|kirim|baca|lihat|gunakan|pakai|jalankan|temukan|peroleh)\b").expect("valid regex");
    let heading_re =
        Regex::new(r"^\\(?:chapter|section|subsection)\*?\{([^}]+)\}").expect("valid regex");
    let italic_re = Regex::new(r"\\(?:textit|emph)\{[^}]*\}").expect("valid regex");

    for (idx, raw_line) in source.lines().enumerate() {
        let line_num = (idx + 1) as u32;
        let line = strip_latex_comment(raw_line).trim();
        if line.is_empty() || line.starts_with("\\begin{") || line.starts_with("\\end{") {
            continue;
        }

        // Heading capitalisation check (PUEBI)
        if let Some(hcaps) = heading_re.captures(line) {
            let heading_text = hcaps[1].trim();
            if let Some(first_word) = heading_text.split_whitespace().next() {
                if first_word.chars().next().is_some_and(char::is_lowercase) {
                    suggestions.push(WritingSuggestion {
                        kind: "puebi".to_string(),
                        line: line_num,
                        word: heading_text.to_string(),
                        message_en: "Heading should start with a capital letter.".to_string(),
                        message_id: "Judul bab/subbab sebaiknya diawali huruf kapital (PUEBI)."
                            .to_string(),
                        replacement: None,
                    });
                }
            }
            continue;
        }

        let no_math = math_re.replace_all(line, " ");
        let no_italic = italic_re.replace_all(&no_math, " ");
        let plain = cmd_re.replace_all(&no_italic, " ");

        // 1. Space before punctuation
        if let Some(m) = space_punct_re.find(&plain) {
            suggestions.push(WritingSuggestion {
                kind: "puebi".to_string(),
                line: line_num,
                word: m.as_str().to_string(),
                message_en: "Remove extra space before punctuation.".to_string(),
                message_id: "Hapus spasi sebelum tanda baca (PUEBI).".to_string(),
                replacement: Some(m.as_str().trim().to_string()),
            });
        }

        // 2. Doubled spaces
        if double_space_re.is_match(&plain) {
            suggestions.push(WritingSuggestion {
                kind: "puebi".to_string(),
                line: line_num,
                word: "  ".to_string(),
                message_en: "Doubled space detected.".to_string(),
                message_id: "Terdapat spasi ganda di dalam kalimat.".to_string(),
                replacement: Some(" ".to_string()),
            });
        }

        // 3. `di` passive prefix written separately (e.g. `di buat` -> `dibuat`)
        for caps in di_verb_re.captures_iter(&plain) {
            let full = caps.get(0).unwrap().as_str();
            let verb = &caps[1];
            suggestions.push(WritingSuggestion {
                kind: "puebi".to_string(),
                line: line_num,
                word: full.to_string(),
                message_en: format!("Passive prefix 'di' should be joined: 'di{verb}'."),
                message_id: format!("Imbuhan pasif 'di' ditulis serangkai: 'di{verb}' (PUEBI)."),
                replacement: Some(format!("di{verb}")),
            });
        }

        // 4. Unitalicised common foreign words in Indonesian text
        for word in plain.split(|c: char| !c.is_alphanumeric() && c != '-') {
            let lower = word.to_lowercase();
            if lower.is_empty() || personal_dict.contains(&lower) {
                continue;
            }
            if COMMON_FOREIGN_TERMS.contains(&lower.as_str()) {
                suggestions.push(WritingSuggestion {
                    kind: "puebi".to_string(),
                    line: line_num,
                    word: word.to_string(),
                    message_en: format!("Foreign term '{word}' should be italicised (\\textit{{{word}}})."),
                    message_id: format!("Kata asing '{word}' sebaiknya ditulis miring (\\textit{{{word}}}) sesuai PUEBI."),
                    replacement: Some(format!("\\textit{{{word}}}")),
                });
            }
        }
    }

    suggestions
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn detects_puebi_foreign_word_passive_prefix_and_punctuation_space() {
        let dir = TempDir::new().unwrap();
        let tex = "Aplikasi ini di buat untuk software desktop .\n";
        let res = check_writing_suggestions(dir.path(), tex);
        assert!(res
            .iter()
            .any(|s| s.replacement.as_deref() == Some("dibuat")));
        assert!(res
            .iter()
            .any(|s| s.replacement.as_deref() == Some("\\textit{software}")));
        assert!(res.iter().any(|s| s.word.contains('.')));
    }
}

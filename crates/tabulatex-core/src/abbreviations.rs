use std::fs;
use std::path::Path;

use regex::Regex;
use serde::{Deserialize, Serialize};

/// An Abbreviation entry stored in `front/singkatan.tex` using `acro` (#57).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AbbreviationEntry {
    pub id: String,
    pub short: String,
    pub long: String,
    pub long_en: String,
}

/// Load all `\DeclareAcronym{id}{...}` entries from `front/singkatan.tex`.
pub fn load_abbreviations(project_root: &Path) -> Vec<AbbreviationEntry> {
    let path = project_root.join("front").join("singkatan.tex");
    let Ok(content) = fs::read_to_string(path) else {
        return Vec::new();
    };
    parse_abbreviations(&content)
}

pub fn parse_abbreviations(source: &str) -> Vec<AbbreviationEntry> {
    let re = Regex::new(r"\\DeclareAcronym\{([^}]+)\}\{([^}]*)\}").expect("valid regex");
    let short_re = Regex::new(r"short\s*=\s*([^,}]+)").expect("valid regex");
    let long_re = Regex::new(r"long\s*=\s*(?:\{([^}]*)\}|([^,}]+))").expect("valid regex");
    let en_re = Regex::new(r"extra\s*=\s*(?:\{([^}]*)\}|([^,}]+))").expect("valid regex");

    let mut out = Vec::new();
    for caps in re.captures_iter(source) {
        let id = caps[1].trim().to_string();
        let body = &caps[2];
        let short = short_re
            .captures(body)
            .map(|c| c[1].trim().to_string())
            .unwrap_or_else(|| id.clone());
        let long = long_re
            .captures(body)
            .and_then(|c| c.get(1).or_else(|| c.get(2)))
            .map(|m| m.as_str().trim().to_string())
            .unwrap_or_default();
        let long_en = en_re
            .captures(body)
            .and_then(|c| c.get(1).or_else(|| c.get(2)))
            .map(|m| m.as_str().trim().to_string())
            .unwrap_or_default();

        out.push(AbbreviationEntry {
            id,
            short,
            long,
            long_en,
        });
    }
    out
}

/// Write `front/singkatan.tex` with `acro` declarations and `\printacronyms`.
pub fn save_abbreviations(
    project_root: &Path,
    entries: &[AbbreviationEntry],
) -> Result<(), String> {
    let dir = project_root.join("front");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let path = dir.join("singkatan.tex");

    let mut out = String::from(
        "% Daftar Singkatan — dikelola melalui tabulatex Abbreviations panel (paket acro)\n",
    );
    for e in entries {
        let id = if e.id.trim().is_empty() {
            e.short.to_lowercase().replace(' ', "-")
        } else {
            e.id.trim().to_string()
        };
        let extra = if e.long_en.trim().is_empty() {
            String::new()
        } else {
            format!(", extra={{{}}}", e.long_en.trim())
        };
        out.push_str(&format!(
            "\\DeclareAcronym{{{id}}}{{short={}, long={{{}}}{extra}}}\n",
            e.short.trim(),
            e.long.trim()
        ));
    }
    out.push_str("\n\\printacronyms[name={Daftar Singkatan}]\n");

    fs::write(path, out).map_err(|e| e.to_string())
}

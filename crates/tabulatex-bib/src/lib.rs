//! BibTeX Reference Library parser and minimal-diff writer for tabulatex.

use regex::Regex;
use serde::{Deserialize, Serialize};

/// A single Reference entry parsed from a `.bib` Reference Library.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReferenceEntry {
    pub key: String,
    pub entry_type: String,
    pub title: String,
    pub author: String,
    pub year: String,
}

impl ReferenceEntry {
    pub fn new(key: impl Into<String>, entry_type: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            entry_type: entry_type.into(),
            title: String::new(),
            author: String::new(),
            year: String::new(),
        }
    }
}

/// Parse all `@type{key, ...}` entries from a `.bib` file.
pub fn parse_bib(source: &str) -> Vec<ReferenceEntry> {
    let entry_re = Regex::new(r"@([A-Za-z]+)\s*\{\s*([^,\s}]+)\s*,").expect("valid regex");
    let mut entries = Vec::new();
    let matches: Vec<_> = entry_re.find_iter(source).collect();

    for (idx, m) in matches.iter().enumerate() {
        let caps = entry_re.captures(m.as_str()).expect("matched");
        let entry_type = caps[1].to_lowercase();
        if entry_type == "comment" || entry_type == "preamble" || entry_type == "string" {
            continue;
        }
        let key = caps[2].trim().to_string();
        let body_start = m.end();
        let body_end = matches
            .get(idx + 1)
            .map(|next| next.start())
            .unwrap_or(source.len());
        let body = &source[body_start..body_end];

        entries.push(ReferenceEntry {
            key,
            entry_type,
            title: extract_bib_field(body, "title"),
            author: extract_bib_field(body, "author"),
            year: extract_bib_field(body, "year"),
        });
    }

    entries
}

fn extract_bib_field(body: &str, field: &str) -> String {
    let pattern = format!(r"(?i)\b{}\s*=\s*", regex::escape(field));
    let Ok(re) = Regex::new(&pattern) else {
        return String::new();
    };
    let Some(m) = re.find(body) else {
        return String::new();
    };
    let rest = body[m.end()..].trim_start();
    if let Some(stripped) = rest.strip_prefix('{') {
        let mut depth = 1usize;
        let mut out = String::new();
        for ch in stripped.chars() {
            if ch == '{' {
                depth += 1;
                out.push(ch);
            } else if ch == '}' {
                depth -= 1;
                if depth == 0 {
                    break;
                }
                out.push(ch);
            } else {
                out.push(ch);
            }
        }
        out.split_whitespace().collect::<Vec<_>>().join(" ")
    } else if let Some(stripped) = rest.strip_prefix('"') {
        let end = stripped.find('"').unwrap_or(stripped.len());
        stripped[..end]
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    } else {
        let end = rest.find([',', '\n', '}']).unwrap_or(rest.len());
        rest[..end].trim().to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_bib_entries_with_author_title_and_year() {
        let bib = r#"
@book{knuth1984,
  author    = {Donald E. Knuth},
  title     = {The {\TeX}book},
  year      = {1984}
}

@inproceedings{williams2018tectonic,
  author    = {Peter K. G. Williams},
  title     = {Tectonic: A Modernized, Self-Contained TeX/LaTeX Engine},
  year      = 2018
}
"#;
        let entries = parse_bib(bib);
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].key, "knuth1984");
        assert_eq!(entries[0].author, "Donald E. Knuth");
        assert_eq!(entries[0].year, "1984");
        assert_eq!(entries[1].key, "williams2018tectonic");
        assert_eq!(entries[1].year, "2018");
    }
}

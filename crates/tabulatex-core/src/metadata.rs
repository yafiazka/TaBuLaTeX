use std::fs;
use std::path::Path;

use regex::Regex;
use serde::{Deserialize, Serialize};

/// Project Metadata stored as LaTeX macros in `metadata.tex` (GLOSSARY: Project Metadata).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectMetadata {
    pub doc_type: String,
    pub title: String,
    pub title_en: String,
    pub author: String,
    pub student_id: String,
    pub study_program: String,
    pub faculty: String,
    pub university: String,
    pub supervisor_1: String,
    pub supervisor_2: String,
    pub year: String,
    pub city: String,
    pub logo_path: String,
}

impl Default for ProjectMetadata {
    fn default() -> Self {
        Self {
            doc_type: "Skripsi".to_string(),
            title: "Perancangan Sistem Informasi Akademik Berbasis Web".to_string(),
            title_en: "Design of a Web-Based Academic Information System".to_string(),
            author: "Nama Mahasiswa".to_string(),
            student_id: "2026010001".to_string(),
            study_program: "Teknik Informatika".to_string(),
            faculty: "Fakultas Ilmu Komputer".to_string(),
            university: "Universitas Contoh Indonesia".to_string(),
            supervisor_1: "Dr. Pembimbing Pertama, M.Kom.".to_string(),
            supervisor_2: "Pembimbing Kedua, S.Kom., M.T.".to_string(),
            year: "2026".to_string(),
            city: "Jakarta".to_string(),
            logo_path: "figures/shared/logo-universitas.png".to_string(),
        }
    }
}

impl ProjectMetadata {
    /// Render a fresh `metadata.tex` file.
    pub fn to_tex(&self) -> String {
        format!(
            r#"% Project Metadata — edited via tabulatex Project Metadata form or directly in code
\newcommand{{\jenisdokumen}}{{{}}}
\newcommand{{\judul}}{{{}}}
\newcommand{{\judulInggris}}{{{}}}
\newcommand{{\penulis}}{{{}}}
\newcommand{{\nim}}{{{}}}
\newcommand{{\prodi}}{{{}}}
\newcommand{{\fakultas}}{{{}}}
\newcommand{{\universitas}}{{{}}}
\newcommand{{\pembimbingsatu}}{{{}}}
\newcommand{{\pembimbingdua}}{{{}}}
\newcommand{{\tahun}}{{{}}}
\newcommand{{\kota}}{{{}}}
\newcommand{{\logouniversitas}}{{{}}}
"#,
            self.doc_type,
            self.title,
            self.title_en,
            self.author,
            self.student_id,
            self.study_program,
            self.faculty,
            self.university,
            self.supervisor_1,
            self.supervisor_2,
            self.year,
            self.city,
            self.logo_path,
        )
    }

    /// Parse existing `metadata.tex` macros, keeping defaults for missing macros.
    pub fn parse_tex(source: &str) -> Self {
        type MetadataSetter = fn(&mut ProjectMetadata, String);
        let mut meta = Self::default();
        let pairs: [(&str, MetadataSetter); 13] = [
            ("jenisdokumen", |m, v| m.doc_type = v),
            ("judul", |m, v| m.title = v),
            ("judulInggris", |m, v| m.title_en = v),
            ("penulis", |m, v| m.author = v),
            ("nim", |m, v| m.student_id = v),
            ("prodi", |m, v| m.study_program = v),
            ("fakultas", |m, v| m.faculty = v),
            ("universitas", |m, v| m.university = v),
            ("pembimbingsatu", |m, v| m.supervisor_1 = v),
            ("pembimbingdua", |m, v| m.supervisor_2 = v),
            ("tahun", |m, v| m.year = v),
            ("kota", |m, v| m.city = v),
            ("logouniversitas", |m, v| m.logo_path = v),
        ];

        for (macro_name, setter) in pairs {
            if let Some(val) = extract_macro_value(source, macro_name) {
                setter(&mut meta, val);
            }
        }
        meta
    }

    /// Minimal-diff update of `metadata.tex`: rewrites ONLY the macros whose value changed,
    /// leaving comments, spacing, and custom user macros completely untouched (ADR 0003).
    pub fn apply_minimal_diff(&self, existing: &str) -> String {
        let entries: [(&str, &str); 13] = [
            ("jenisdokumen", &self.doc_type),
            ("judul", &self.title),
            ("judulInggris", &self.title_en),
            ("penulis", &self.author),
            ("nim", &self.student_id),
            ("prodi", &self.study_program),
            ("fakultas", &self.faculty),
            ("universitas", &self.university),
            ("pembimbingsatu", &self.supervisor_1),
            ("pembimbingdua", &self.supervisor_2),
            ("tahun", &self.year),
            ("kota", &self.city),
            ("logouniversitas", &self.logo_path),
        ];

        let mut output = existing.to_string();
        for (macro_name, new_val) in entries {
            output = replace_or_append_macro(&output, macro_name, new_val);
        }
        output
    }

    pub fn load_from_project(project_root: &Path) -> Option<Self> {
        let path = project_root.join("metadata.tex");
        let content = fs::read_to_string(path).ok()?;
        Some(Self::parse_tex(&content))
    }

    pub fn save_to_project(&self, project_root: &Path) -> std::io::Result<()> {
        let path = project_root.join("metadata.tex");
        let next = if let Ok(existing) = fs::read_to_string(&path) {
            self.apply_minimal_diff(&existing)
        } else {
            self.to_tex()
        };
        fs::write(path, next)
    }
}

fn extract_macro_value(source: &str, macro_name: &str) -> Option<String> {
    let pattern = format!(
        r"\\(?:re)?newcommand\*?\s*\{{\\{}\}}\s*\{{([^{{}}]*)\}}",
        regex::escape(macro_name)
    );
    let re = Regex::new(&pattern).ok()?;
    re.captures(source).map(|c| c[1].to_string())
}

fn replace_or_append_macro(source: &str, macro_name: &str, new_val: &str) -> String {
    let pattern = format!(
        r"(\\(?:re)?newcommand\*?\s*\{{\\{}\}}\s*\{{)([^{{}}]*)(\}})",
        regex::escape(macro_name)
    );
    let Ok(re) = Regex::new(&pattern) else {
        return source.to_string();
    };
    if let Some(caps) = re.captures(source) {
        if &caps[2] == new_val {
            // Unchanged: return exact original bytes!
            return source.to_string();
        }
        let m = caps.get(0).unwrap();
        let mut out = String::with_capacity(source.len() + new_val.len());
        out.push_str(&source[..m.start()]);
        out.push_str(&caps[1]);
        out.push_str(new_val);
        out.push_str(&caps[3]);
        out.push_str(&source[m.end()..]);
        out
    } else {
        let mut out = source.to_string();
        if !out.ends_with('\n') && !out.is_empty() {
            out.push('\n');
        }
        out.push_str(&format!("\\newcommand{{\\{macro_name}}}{{{new_val}}}\n"));
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn minimal_diff_rewrites_only_changed_macro_preserving_comments() {
        let original = "% User custom comment\n\\newcommand{\\judul}{Judul Lama}\n% Another comment\n\\newcommand{\\penulis}{Andi}\n\\newcommand{\\customuser}{KeepMe}\n";
        let mut meta = ProjectMetadata::parse_tex(original);
        meta.title = "Judul Baru".to_string();

        // Only apply diff for existing keys — verify unchanged lines and comments survive
        let updated = replace_or_append_macro(original, "judul", &meta.title);
        let updated = replace_or_append_macro(&updated, "penulis", &meta.author);

        assert!(updated.contains("% User custom comment\n"));
        assert!(updated.contains("\\newcommand{\\judul}{Judul Baru}\n"));
        assert!(updated.contains("% Another comment\n"));
        assert!(updated.contains("\\newcommand{\\penulis}{Andi}\n"));
        assert!(updated.contains("\\newcommand{\\customuser}{KeepMe}\n"));
    }
}

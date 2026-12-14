use std::fs;
use std::path::Path;

use regex::Regex;
use serde::{Deserialize, Serialize};

/// Format Profile stored in `style/format.sty`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FormatProfile {
    pub paper: String,
    pub margin_top_cm: f32,
    pub margin_left_cm: f32,
    pub margin_bottom_cm: f32,
    pub margin_right_cm: f32,
    pub font_family: String,
    pub font_size_pt: u8,
    pub line_spacing: f32,
    pub paragraph_indent_cm: f32,
    pub bib_style: String,
}

impl Default for FormatProfile {
    /// Indonesian thesis defaults.
    fn default() -> Self {
        Self {
            paper: "a4paper".to_string(),
            margin_top_cm: 4.0,
            margin_left_cm: 4.0,
            margin_bottom_cm: 3.0,
            margin_right_cm: 3.0,
            font_family: "TeX Gyre Termes".to_string(),
            font_size_pt: 12,
            line_spacing: 1.5,
            paragraph_indent_cm: 1.0,
            bib_style: "apa".to_string(),
        }
    }
}

impl FormatProfile {
    /// Generate a complete Indonesian-thesis-compliant `style/format.sty`.
    pub fn to_sty(&self) -> String {
        let bib_cmd = if self.bib_style == "ieee" {
            "\\bibliographystyle{ieeetr}"
        } else {
            "\\bibliographystyle{apalike}"
        };

        format!(
            r#"% ==============================================================================
% tabulatex Format Profile (style/format.sty)
% Indonesian thesis defaults: A4, 4-4-3-3 cm margins, 12pt serif, 1.5 spacing.
% Hand edits are preserved; tabulatex only updates the profile parameters below.
% ==============================================================================
\NeedsTeXFormat{{LaTeX2e}}
\ProvidesPackage{{style/format}}[2026/01/01 tabulatex Format Profile]

% --- Profile parameters (read/written by tabulatex Format Profile form) ---
\newcommand{{\tabulatexPaper}}{{{paper}}}
\newcommand{{\tabulatexMarginTop}}{{{top}cm}}
\newcommand{{\tabulatexMarginLeft}}{{{left}cm}}
\newcommand{{\tabulatexMarginBottom}}{{{bottom}cm}}
\newcommand{{\tabulatexMarginRight}}{{{right}cm}}
\newcommand{{\tabulatexFontFamily}}{{{font}}}
\newcommand{{\tabulatexFontSize}}{{{size}}}
\newcommand{{\tabulatexLineSpacing}}{{{spacing}}}
\newcommand{{\tabulatexParagraphIndent}}{{{indent}cm}}
\newcommand{{\tabulatexBibStyle}}{{{bib_style}}}

% --- Page geometry ---
\RequirePackage[{paper},top={top}cm,left={left}cm,bottom={bottom}cm,right={right}cm]{{geometry}}

% --- Language & Typography ---
\RequirePackage[indonesian]{{babel}}
\RequirePackage{{fontspec}}
\IfFontExistsTF{{Times New Roman}}{{%
  \setmainfont{{Times New Roman}}%
}}{{%
  \setmainfont{{{font}}}%
}}

% --- Line spacing & paragraph indentation ---
\RequirePackage{{setspace}}
\setstretch{{{spacing}}}
\setlength{{\parindent}}{{{indent}cm}}
\setlength{{\parskip}}{{0pt}}

% --- Widows and orphans prevention ---
\widowpenalty=10000
\clubpenalty=10000

% --- Headings (BAB I centred 14pt bold; 1.1 / 1.1.1 / a.) ---
\RequirePackage{{titlesec}}
\renewcommand{{\thechapter}}{{\Roman{{chapter}}}}
\renewcommand{{\thesection}}{{\arabic{{chapter}}.\arabic{{section}}}}
\renewcommand{{\thesubsection}}{{\arabic{{chapter}}.\arabic{{section}}.\arabic{{subsection}}}}
\renewcommand{{\thesubsubsection}}{{\alph{{subsubsection}}.}}
\setcounter{{secnumdepth}}{{3}}

\titleformat{{\chapter}}[display]
  {{\normalfont\fontsize{{14}}{{17}}\selectfont\bfseries\centering}}
  {{BAB \thechapter}}
  {{0pt}}
  {{\MakeUppercase}}
\titlespacing*{{\chapter}}{{0pt}}{{0pt}}{{28pt}}

\titleformat{{\section}}
  {{\normalfont\normalsize\bfseries}}{{\thesection}}{{0.75em}}{{}}
\titleformat{{\subsection}}
  {{\normalfont\normalsize\bfseries}}{{\thesubsection}}{{0.75em}}{{}}
\titleformat{{\subsubsection}}
  {{\normalfont\normalsize\itshape}}{{\thesubsubsection}}{{0.75em}}{{}}

% --- Page numbering (bottom centre on chapter openings, top right elsewhere) ---
\RequirePackage{{fancyhdr}}
\pagestyle{{fancy}}
\fancyhf{{}}
\fancyhead[R]{{\thepage}}
\renewcommand{{\headrulewidth}}{{0pt}}
\fancypagestyle{{plain}}{{%
  \fancyhf{{}}%
  \fancyfoot[C]{{\thepage}}%
  \renewcommand{{\headrulewidth}}{{0pt}}%
}}

% --- Figures, tables, equations, captions ---
\RequirePackage{{graphicx}}
\RequirePackage{{amsmath,amssymb}}
\RequirePackage{{booktabs}}
\RequirePackage{{enumitem}}
\RequirePackage[labelfont=bf,labelsep=space,justification=centering,singlelinecheck=false]{{caption}}
\captionsetup[table]{{position=top}}
\captionsetup[figure]{{position=bottom}}
\numberwithin{{figure}}{{chapter}}
\numberwithin{{table}}{{chapter}}
\numberwithin{{equation}}{{chapter}}
\renewcommand{{\thefigure}}{{\arabic{{chapter}}.\arabic{{figure}}}}
\renewcommand{{\thetable}}{{\arabic{{chapter}}.\arabic{{table}}}}
\renewcommand{{\theequation}}{{\arabic{{chapter}}.\arabic{{equation}}}}

% --- Indonesian caption names ---
\addto\captionsindonesian{{%
  \renewcommand{{\chaptername}}{{BAB}}%
  \renewcommand{{\contentsname}}{{DAFTAR ISI}}%
  \renewcommand{{\listfigurename}}{{DAFTAR GAMBAR}}%
  \renewcommand{{\listtablename}}{{DAFTAR TABEL}}%
  \renewcommand{{\figurename}}{{Gambar}}%
  \renewcommand{{\tablename}}{{Tabel}}%
  \renewcommand{{\bibname}}{{DAFTAR PUSTAKA}}%
}}

% --- Hyperlinks ---
\RequirePackage{{hyperref}}
\hypersetup{{
  colorlinks=true,
  linkcolor=black,
  citecolor=black,
  urlcolor=blue
}}

% --- Bibliography helper ---
\newcommand{{\tabulatexPrintBibliography}}{{%
  \begin{{singlespace}}
  {bib_cmd}
  \bibliography{{references}}
  \end{{singlespace}}
}}
"#,
            paper = self.paper,
            top = fmt_num(self.margin_top_cm),
            left = fmt_num(self.margin_left_cm),
            bottom = fmt_num(self.margin_bottom_cm),
            right = fmt_num(self.margin_right_cm),
            font = self.font_family,
            size = self.font_size_pt,
            spacing = fmt_num(self.line_spacing),
            indent = fmt_num(self.paragraph_indent_cm),
            bib_style = self.bib_style,
            bib_cmd = bib_cmd,
        )
    }

    pub fn parse_sty(source: &str) -> Self {
        let mut p = Self::default();
        if let Some(v) = extract_param(source, "tabulatexPaper") {
            p.paper = v;
        }
        if let Some(v) = extract_cm(source, "tabulatexMarginTop") {
            p.margin_top_cm = v;
        }
        if let Some(v) = extract_cm(source, "tabulatexMarginLeft") {
            p.margin_left_cm = v;
        }
        if let Some(v) = extract_cm(source, "tabulatexMarginBottom") {
            p.margin_bottom_cm = v;
        }
        if let Some(v) = extract_cm(source, "tabulatexMarginRight") {
            p.margin_right_cm = v;
        }
        if let Some(v) = extract_param(source, "tabulatexFontFamily") {
            p.font_family = v;
        }
        if let Some(v) = extract_param(source, "tabulatexFontSize").and_then(|s| s.parse().ok()) {
            p.font_size_pt = v;
        }
        if let Some(v) = extract_param(source, "tabulatexLineSpacing").and_then(|s| s.parse().ok())
        {
            p.line_spacing = v;
        }
        if let Some(v) = extract_cm(source, "tabulatexParagraphIndent") {
            p.paragraph_indent_cm = v;
        }
        if let Some(v) = extract_param(source, "tabulatexBibStyle") {
            p.bib_style = v;
        }
        p
    }

    /// Minimal-diff update of `style/format.sty` preserving user customizations (ADR 0003).
    pub fn apply_minimal_diff(&self, existing: &str) -> String {
        let top = fmt_num(self.margin_top_cm);
        let left = fmt_num(self.margin_left_cm);
        let bottom = fmt_num(self.margin_bottom_cm);
        let right = fmt_num(self.margin_right_cm);
        let spacing = fmt_num(self.line_spacing);
        let indent = fmt_num(self.paragraph_indent_cm);

        let mut out = existing.to_string();
        out = replace_param(&out, "tabulatexPaper", &self.paper);
        out = replace_param(&out, "tabulatexMarginTop", &format!("{top}cm"));
        out = replace_param(&out, "tabulatexMarginLeft", &format!("{left}cm"));
        out = replace_param(&out, "tabulatexMarginBottom", &format!("{bottom}cm"));
        out = replace_param(&out, "tabulatexMarginRight", &format!("{right}cm"));
        out = replace_param(&out, "tabulatexFontFamily", &self.font_family);
        out = replace_param(&out, "tabulatexFontSize", &self.font_size_pt.to_string());
        out = replace_param(&out, "tabulatexLineSpacing", &spacing);
        out = replace_param(&out, "tabulatexParagraphIndent", &format!("{indent}cm"));
        out = replace_param(&out, "tabulatexBibStyle", &self.bib_style);

        // Update geometry, setstretch, parindent, and bibliographystyle in place
        let geom_re = Regex::new(r"\\RequirePackage\[[^\]]*\]\{geometry\}").expect("valid regex");
        let next_geom = format!(
            "\\RequirePackage[{},top={top}cm,left={left}cm,bottom={bottom}cm,right={right}cm]{{geometry}}",
            self.paper
        );
        if let Some(m) = geom_re.find(&out) {
            if m.as_str() != next_geom {
                out.replace_range(m.range(), &next_geom);
            }
        }

        let stretch_re = Regex::new(r"\\setstretch\{[^}]*\}").expect("valid regex");
        let next_stretch = format!("\\setstretch{{{spacing}}}");
        if let Some(m) = stretch_re.find(&out) {
            if m.as_str() != next_stretch {
                out.replace_range(m.range(), &next_stretch);
            }
        }

        let indent_re = Regex::new(r"\\setlength\{\\parindent\}\{[^}]*\}").expect("valid regex");
        let next_indent = format!("\\setlength{{\\parindent}}{{{indent}cm}}");
        if let Some(m) = indent_re.find(&out) {
            if m.as_str() != next_indent {
                out.replace_range(m.range(), &next_indent);
            }
        }

        let bib_re = Regex::new(r"\\bibliographystyle\{[^}]*\}").expect("valid regex");
        let next_bib = if self.bib_style == "ieee" {
            "\\bibliographystyle{ieeetr}"
        } else {
            "\\bibliographystyle{apalike}"
        };
        if let Some(m) = bib_re.find(&out) {
            if m.as_str() != next_bib {
                out.replace_range(m.range(), next_bib);
            }
        }

        out
    }

    pub fn load_from_project(project_root: &Path) -> Self {
        let path = project_root.join("style").join("format.sty");
        fs::read_to_string(path)
            .map(|s| Self::parse_sty(&s))
            .unwrap_or_default()
    }

    pub fn save_to_project(&self, project_root: &Path) -> std::io::Result<()> {
        let dir = project_root.join("style");
        fs::create_dir_all(&dir)?;
        let path = dir.join("format.sty");
        let next = if let Ok(existing) = fs::read_to_string(&path) {
            self.apply_minimal_diff(&existing)
        } else {
            self.to_sty()
        };
        fs::write(path, next)
    }
}

fn fmt_num(v: f32) -> String {
    if (v.fract()).abs() < 0.001 {
        format!("{:.0}", v)
    } else {
        format!("{v}")
    }
}

fn extract_param(source: &str, name: &str) -> Option<String> {
    let pattern = format!(r"\\newcommand\{{\\{}\}}\{{([^}}]*)\}}", regex::escape(name));
    let re = Regex::new(&pattern).ok()?;
    re.captures(source).map(|c| c[1].trim().to_string())
}

fn extract_cm(source: &str, name: &str) -> Option<f32> {
    let raw = extract_param(source, name)?;
    raw.trim_end_matches("cm").trim().parse::<f32>().ok()
}

fn replace_param(source: &str, name: &str, value: &str) -> String {
    let pattern = format!(
        r"(\\newcommand\{{\\{}\}}\{{)([^}}]*)(\}})",
        regex::escape(name)
    );
    let Ok(re) = Regex::new(&pattern) else {
        return source.to_string();
    };
    if let Some(caps) = re.captures(source) {
        if &caps[2] == value {
            return source.to_string();
        }
        let m = caps.get(0).unwrap();
        let mut out = String::with_capacity(source.len() + value.len());
        out.push_str(&source[..m.start()]);
        out.push_str(&caps[1]);
        out.push_str(value);
        out.push_str(&caps[3]);
        out.push_str(&source[m.end()..]);
        out
    } else {
        source.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_indonesian_thesis_defaults_with_minimal_diff() {
        let mut profile = FormatProfile::default();
        let sty = format!(
            "{}\n% Custom user package\n\\RequirePackage{{microtype}}\n",
            profile.to_sty()
        );

        let parsed = FormatProfile::parse_sty(&sty);
        assert_eq!(parsed, profile);

        profile.margin_left_cm = 3.5;
        profile.bib_style = "ieee".to_string();
        let updated = profile.apply_minimal_diff(&sty);
        assert!(updated.contains("\\RequirePackage{microtype}"));
        assert!(updated.contains("left=3.5cm"));
        assert!(updated.contains("\\bibliographystyle{ieeetr}"));
    }
}

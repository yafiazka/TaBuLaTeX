use regex::Regex;
use serde::{Deserialize, Serialize};

/// Severity of a diagnostic parsed from a TeX/Tectonic log.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DiagnosticSeverity {
    Error,
    Warning,
}

/// Structured category for common LaTeX errors and warnings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum DiagnosticCode {
    UndefinedControlSequence { command: String },
    MissingDollar,
    MissingFile { file: String },
    UndefinedCitation { key: String },
    UndefinedReference { label: String },
    MismatchedEnvironment { expected: String, found: String },
    MissingBrace,
    Generic,
}

/// A parsed diagnostic from a Compile log, with file/line location and plain-language messages.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompileDiagnostic {
    pub severity: DiagnosticSeverity,
    pub code: DiagnosticCode,
    pub file: Option<String>,
    pub line: Option<u32>,
    pub raw_message: String,
    pub message_en: String,
    pub message_id: String,
}

/// Parse a Tectonic / XeTeX log into structured, friendly diagnostics.
pub fn parse_tex_log(log: &str, default_file: Option<&str>) -> Vec<CompileDiagnostic> {
    let mut diagnostics = Vec::new();
    let lines: Vec<&str> = log.lines().collect();

    let file_line_err_re =
        Regex::new(r"^(?:error:\s*)?([^\s:]+\.tex):(\d+):\s*(.+)$").expect("valid regex");
    let file_line_warn_re =
        Regex::new(r"^warning:\s*([^\s:]+):(\d+):\s*(.+)$").expect("valid regex");
    let tex_line_re = Regex::new(r"^l\.(\d+)\s*(.*)$").expect("valid regex");
    let file_not_found_re =
        Regex::new(r"(?:File [`']([^'`]+)['`] not found|can't find file [`']([^'`]+)['`])")
            .expect("valid regex");
    let citation_re =
        Regex::new(r"Citation [`']([^'`]+)['`] on page \S+ undefined(?: on input line (\d+))?")
            .expect("valid regex");
    let reference_re =
        Regex::new(r"Reference [`']([^'`]+)['`] on page \S+ undefined(?: on input line (\d+))?")
            .expect("valid regex");
    let env_mismatch_re =
        Regex::new(r"\\begin\{([^}]+)\} on input line (\d+) ended by \\end\{([^}]+)\}")
            .expect("valid regex");
    let open_tex_file_re = Regex::new(r"\((\.?/?[^\s()]+\.tex)\b").expect("valid regex");

    let mut current_file: Option<String> = default_file.map(normalize_log_path);
    let mut i = 0;

    while i < lines.len() {
        let line = lines[i].trim_end();

        // Track active `.tex` file opened in TeX's parenthesized file stack.
        if let Some(caps) = open_tex_file_re.captures(line) {
            current_file = Some(normalize_log_path(&caps[1]));
        }

        // 1. Tectonic / file:line:error format: `chapters/bab1.tex:14: Undefined control sequence.`
        if let Some(caps) = file_line_err_re.captures(line) {
            let file = Some(normalize_log_path(&caps[1]));
            let line_num = caps[2].parse::<u32>().ok();
            let msg = caps[3].trim().to_string();
            let context_line = lines.get(i + 1).copied().unwrap_or("");
            diagnostics.push(build_error_diagnostic(
                file,
                line_num,
                &msg,
                context_line,
                &file_not_found_re,
                &env_mismatch_re,
            ));
            i += 1;
            continue;
        }

        // 2. Classic TeX `! Error` block followed by `l.<num> ...`
        if let Some(raw_err) = line.strip_prefix("! ") {
            let mut found_line: Option<u32> = None;
            let mut context_snippet = String::new();
            let mut lookahead = 1;
            while i + lookahead < lines.len() && lookahead <= 5 {
                let next = lines[i + lookahead].trim();
                if let Some(caps) = tex_line_re.captures(next) {
                    found_line = caps[1].parse::<u32>().ok();
                    context_snippet = caps[2].to_string();
                    break;
                }
                lookahead += 1;
            }

            diagnostics.push(build_error_diagnostic(
                current_file.clone(),
                found_line,
                raw_err.trim(),
                &context_snippet,
                &file_not_found_re,
                &env_mismatch_re,
            ));
            i += 1;
            continue;
        }

        // 3. Undefined citation warning
        if let Some(caps) = citation_re.captures(line) {
            let key = caps[1].to_string();
            let line_num = caps.get(2).and_then(|m| m.as_str().parse::<u32>().ok());
            diagnostics.push(CompileDiagnostic {
                severity: DiagnosticSeverity::Warning,
                code: DiagnosticCode::UndefinedCitation { key: key.clone() },
                file: current_file.clone(),
                line: line_num,
                raw_message: line.trim().to_string(),
                message_en: format!(
                    "Citation '{key}' was not found in your Reference Library (.bib)."
                ),
                message_id: format!(
                    "Sitasi '{key}' tidak ditemukan di Reference Library (.bib) kamu."
                ),
            });
            i += 1;
            continue;
        }

        // 4. Undefined cross-reference warning
        if let Some(caps) = reference_re.captures(line) {
            let label = caps[1].to_string();
            let line_num = caps.get(2).and_then(|m| m.as_str().parse::<u32>().ok());
            diagnostics.push(CompileDiagnostic {
                severity: DiagnosticSeverity::Warning,
                code: DiagnosticCode::UndefinedReference {
                    label: label.clone(),
                },
                file: current_file.clone(),
                line: line_num,
                raw_message: line.trim().to_string(),
                message_en: format!(
                    "Cross-reference '{label}' has no matching \\label{{{label}}}."
                ),
                message_id: format!(
                    "Referensi silang '{label}' tidak memiliki \\label{{{label}}} yang cocok."
                ),
            });
            i += 1;
            continue;
        }

        // 5. Tectonic `warning: path(:line): message` (path may omit `.tex`)
        if let Some(caps) = file_line_warn_re.captures(line) {
            let mut file = normalize_log_path(&caps[1]);
            if !file.ends_with(".tex") && !file.contains('.') {
                file.push_str(".tex");
            }
            let line_num = caps[2].parse::<u32>().ok();
            let msg = caps[3].trim().to_string();
            let (message_en, message_id) = friendly_warning_message(&msg);
            diagnostics.push(CompileDiagnostic {
                severity: DiagnosticSeverity::Warning,
                code: DiagnosticCode::Generic,
                file: Some(file),
                line: line_num,
                raw_message: line.trim().to_string(),
                message_en,
                message_id,
            });
            i += 1;
            continue;
        }

        // 6. Generic LaTeX warning (skip Tectonic's macOS/Windows system font reproducibility notice)
        if (line.starts_with("LaTeX Warning:") || line.starts_with("warning:"))
            && !line.starts_with("warning: accessing absolute path ")
        {
            let msg = line.trim().to_string();
            diagnostics.push(CompileDiagnostic {
                severity: DiagnosticSeverity::Warning,
                code: DiagnosticCode::Generic,
                file: current_file.clone(),
                line: extract_input_line(&msg),
                raw_message: msg.clone(),
                message_en: msg.clone(),
                message_id: msg,
            });
        }

        i += 1;
    }

    diagnostics
}

fn build_error_diagnostic(
    file: Option<String>,
    line: Option<u32>,
    raw_err: &str,
    context_snippet: &str,
    file_not_found_re: &Regex,
    env_mismatch_re: &Regex,
) -> CompileDiagnostic {
    if raw_err.contains("Undefined control sequence") {
        let cmd = extract_last_command(context_snippet).unwrap_or_else(|| "\\unknown".to_string());
        return CompileDiagnostic {
            severity: DiagnosticSeverity::Error,
            code: DiagnosticCode::UndefinedControlSequence {
                command: cmd.clone(),
            },
            file,
            line,
            raw_message: raw_err.to_string(),
            message_en: format!(
                "Unknown LaTeX command '{cmd}'. Check for a typo or a missing package in your preamble."
            ),
            message_id: format!(
                "Perintah LaTeX '{cmd}' tidak dikenal. Periksa salah ketik atau paket yang belum dimuat di preamble."
            ),
        };
    }

    if raw_err.contains("Missing $ inserted") {
        return CompileDiagnostic {
            severity: DiagnosticSeverity::Error,
            code: DiagnosticCode::MissingDollar,
            file,
            line,
            raw_message: raw_err.to_string(),
            message_en: "A math symbol (such as _, ^, or a Greek letter) was used outside math mode. Wrap it in $...$ or escape _ as \\_."
                .to_string(),
            message_id: "Simbol matematika (seperti _, ^, atau huruf Yunani) dipakai di luar mode matematika. Bungkus dengan $...$ atau tulis \\_ untuk garis bawah."
                .to_string(),
        };
    }

    if let Some(caps) = file_not_found_re.captures(raw_err) {
        let missing = caps
            .get(1)
            .or_else(|| caps.get(2))
            .map(|m| m.as_str().to_string())
            .unwrap_or_default();
        return CompileDiagnostic {
            severity: DiagnosticSeverity::Error,
            code: DiagnosticCode::MissingFile {
                file: missing.clone(),
            },
            file,
            line,
            raw_message: raw_err.to_string(),
            message_en: format!(
                "File '{missing}' could not be found. Check the filename and path in your Project."
            ),
            message_id: format!(
                "Berkas '{missing}' tidak ditemukan. Periksa nama dan lokasi berkas di dalam Project kamu."
            ),
        };
    }

    if let Some(caps) = env_mismatch_re.captures(raw_err) {
        let expected = caps[1].to_string();
        let start_line = caps[2].parse::<u32>().ok();
        let found = caps[3].to_string();
        return CompileDiagnostic {
            severity: DiagnosticSeverity::Error,
            code: DiagnosticCode::MismatchedEnvironment {
                expected: expected.clone(),
                found: found.clone(),
            },
            file,
            line: line.or(start_line),
            raw_message: raw_err.to_string(),
            message_en: format!(
                "Environment '\\begin{{{expected}}}' was closed by '\\end{{{found}}}' instead of '\\end{{{expected}}}'."
            ),
            message_id: format!(
                "Blok '\\begin{{{expected}}}' ditutup dengan '\\end{{{found}}}', seharusnya '\\end{{{expected}}}'."
            ),
        };
    }

    if raw_err.contains("Missing } inserted") || raw_err.contains("Extra }, or forgotten") {
        return CompileDiagnostic {
            severity: DiagnosticSeverity::Error,
            code: DiagnosticCode::MissingBrace,
            file,
            line,
            raw_message: raw_err.to_string(),
            message_en: "Unbalanced curly braces '{' and '}'. Check that every opening brace has a matching closing brace."
                .to_string(),
            message_id: "Tanda kurung kurawal '{' dan '}' tidak seimbang. Pastikan setiap kurung buka memiliki kurung tutup."
                .to_string(),
        };
    }

    CompileDiagnostic {
        severity: DiagnosticSeverity::Error,
        code: DiagnosticCode::Generic,
        file,
        line,
        raw_message: raw_err.to_string(),
        message_en: raw_err.to_string(),
        message_id: raw_err.to_string(),
    }
}

fn extract_last_command(snippet: &str) -> Option<String> {
    let re = Regex::new(r"(\\[A-Za-z@]+)").expect("valid regex");
    re.find_iter(snippet).last().map(|m| m.as_str().to_string())
}

fn extract_input_line(text: &str) -> Option<u32> {
    let re = Regex::new(r"on input line (\d+)").expect("valid regex");
    re.captures(text)
        .and_then(|caps| caps[1].parse::<u32>().ok())
}

fn friendly_warning_message(msg: &str) -> (String, String) {
    if msg.starts_with("Overfull \\hbox") {
        return (
            format!("Line extends slightly past the right margin ({msg})."),
            format!("Baris melebihi batas margin kanan ({msg})."),
        );
    }
    if msg.starts_with("Underfull \\hbox") {
        return (
            format!("Wide spacing in line ({msg})."),
            format!("Jarak kata pada baris agak renggang ({msg})."),
        );
    }
    (msg.to_string(), msg.to_string())
}

fn normalize_log_path(path: &str) -> String {
    let trimmed = path.trim().trim_start_matches("./").replace('\\', "/");
    trimmed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_undefined_control_sequence_with_file_and_line() {
        let log = r#"
(./chapters/bab1.tex
! Undefined control sequence.
l.14 Halo \tectbf
                 {dunia}
"#;
        let diags = parse_tex_log(log, Some("main.tex"));
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].severity, DiagnosticSeverity::Error);
        assert_eq!(diags[0].file.as_deref(), Some("chapters/bab1.tex"));
        assert_eq!(diags[0].line, Some(14));
        assert_eq!(
            diags[0].code,
            DiagnosticCode::UndefinedControlSequence {
                command: "\\tectbf".to_string()
            }
        );
        assert!(diags[0].message_en.contains("\\tectbf"));
        assert!(diags[0].message_id.contains("\\tectbf"));
    }

    #[test]
    fn parses_missing_dollar_and_missing_file_and_undefined_citation() {
        let log = r#"
(./chapters/bab2.tex
! Missing $ inserted.
l.22 nilai x_1 adalah
! LaTeX Error: File `gambar.png' not found.
l.30 \includegraphics{gambar.png}
LaTeX Warning: Citation `knuth1984' on page 2 undefined on input line 41.
"#;
        let diags = parse_tex_log(log, Some("main.tex"));
        assert_eq!(diags.len(), 3);
        assert_eq!(diags[0].code, DiagnosticCode::MissingDollar);
        assert_eq!(diags[0].line, Some(22));
        assert_eq!(
            diags[1].code,
            DiagnosticCode::MissingFile {
                file: "gambar.png".to_string()
            }
        );
        assert_eq!(diags[1].line, Some(30));
        assert_eq!(diags[2].severity, DiagnosticSeverity::Warning);
        assert_eq!(
            diags[2].code,
            DiagnosticCode::UndefinedCitation {
                key: "knuth1984".to_string()
            }
        );
        assert_eq!(diags[2].line, Some(41));
    }

    #[test]
    fn parses_file_line_error_format() {
        let log = "error: chapters/bab3.tex:9: Missing $ inserted.\n";
        let diags = parse_tex_log(log, Some("main.tex"));
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].file.as_deref(), Some("chapters/bab3.tex"));
        assert_eq!(diags[0].line, Some(9));
        assert_eq!(diags[0].code, DiagnosticCode::MissingDollar);
    }

    #[test]
    fn parses_tectonic_warning_with_and_without_tex_extension() {
        let log = concat!(
            "warning: front/pengesahan:17: Underfull \\hbox (badness 5189)\n",
            "warning: chapters/bab2-tinjauan-pustaka.tex:27: Overfull \\hbox (85.4pt too wide)\n",
        );
        let diags = parse_tex_log(log, Some("main.tex"));
        assert_eq!(diags.len(), 2);
        assert_eq!(diags[0].file.as_deref(), Some("front/pengesahan.tex"));
        assert_eq!(diags[0].line, Some(17));
        assert_eq!(
            diags[1].file.as_deref(),
            Some("chapters/bab2-tinjauan-pustaka.tex")
        );
        assert_eq!(diags[1].line, Some(27));
    }
}

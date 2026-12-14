use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::ast::{BlockKind, Span};

/// A minimal-diff edit targeting one exact byte span in the original `.tex` source.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpanEdit {
    pub span: Span,
    pub replacement: String,
}

#[derive(Debug, Error)]
pub enum WriteError {
    #[error("span {start}..{end} is out of bounds for source of length {len}")]
    OutOfBounds {
        start: usize,
        end: usize,
        len: usize,
    },
    #[error("overlapping span edits detected")]
    OverlappingSpans,
}

/// Apply a set of non-overlapping span edits to `original`, leaving every untouched byte
/// (comments, indentation, spacing, Raw Blocks) completely unchanged (ADR 0003).
pub fn apply_edits(original: &str, edits: &[SpanEdit]) -> Result<String, WriteError> {
    if edits.is_empty() {
        return Ok(original.to_string());
    }

    let mut sorted = edits.to_vec();
    sorted.sort_by_key(|e| (e.span.start, e.span.end));

    for pair in sorted.windows(2) {
        if pair[0].span.end > pair[1].span.start {
            return Err(WriteError::OverlappingSpans);
        }
    }

    for edit in &sorted {
        if edit.span.start > edit.span.end || edit.span.end > original.len() {
            return Err(WriteError::OutOfBounds {
                start: edit.span.start,
                end: edit.span.end,
                len: original.len(),
            });
        }
    }

    let mut result = original.to_string();
    for edit in sorted.into_iter().rev() {
        result.replace_range(edit.span.start..edit.span.end, &edit.replacement);
    }

    Ok(result)
}

/// Serialize a modified `BlockKind` back into valid LaTeX.
pub fn serialize_block(kind: &BlockKind) -> String {
    match kind {
        BlockKind::Heading {
            level,
            starred,
            title,
            label,
        } => {
            let cmd = match level {
                0 => "chapter",
                1 => "section",
                2 => "subsection",
                _ => "subsubsection",
            };
            let star = if *starred { "*" } else { "" };
            let mut out = format!("\\{cmd}{star}{{{title}}}");
            if let Some(lbl) = label.as_deref().filter(|s| !s.trim().is_empty()) {
                out.push_str(&format!("\n\\label{{{lbl}}}"));
            }
            out
        }
        BlockKind::Paragraph { latex } => latex.clone(),
        BlockKind::List { ordered, items } => {
            let env = if *ordered { "enumerate" } else { "itemize" };
            let mut out = format!("\\begin{{{env}}}[noitemsep]\n");
            for item in items {
                out.push_str(&format!("  \\item {item}\n"));
            }
            out.push_str(&format!("\\end{{{env}}}"));
            out
        }
        BlockKind::DisplayMath { env, latex, label } => {
            if env == "\\[" {
                format!("\\[\n  {}\n\\]", latex.trim())
            } else {
                let mut out = format!("\\begin{{{env}}}\n");
                if let Some(lbl) = label.as_deref().filter(|s| !s.trim().is_empty()) {
                    out.push_str(&format!("  \\label{{{lbl}}}\n"));
                }
                out.push_str(&format!("  {}\n\\end{{{env}}}", latex.trim()));
                out
            }
        }
        BlockKind::Figure {
            image_path,
            width,
            caption,
            label,
            ..
        } => {
            let w = width.as_deref().unwrap_or("width=0.78\\textwidth");
            let mut out = format!(
                "\\begin{{figure}}[htbp]\n  \\centering\n  \\includegraphics[{w}]{{{image_path}}}\n  \\caption{{{caption}}}\n"
            );
            if let Some(lbl) = label.as_deref().filter(|s| !s.trim().is_empty()) {
                out.push_str(&format!("  \\label{{{lbl}}}\n"));
            }
            out.push_str("\\end{figure}");
            out
        }
        BlockKind::Table {
            caption,
            label,
            headers,
            rows,
            ..
        } => {
            let col_count = headers
                .len()
                .max(rows.first().map(|r| r.len()).unwrap_or(1));
            let col_spec = format!("@{{}}{}@{{}}", "l".repeat(col_count));
            let mut out = String::from("\\begin{table}[htbp]\n  \\centering\n");
            if !caption.trim().is_empty() {
                out.push_str(&format!("  \\caption{{{caption}}}\n"));
            }
            if let Some(lbl) = label.as_deref().filter(|s| !s.trim().is_empty()) {
                out.push_str(&format!("  \\label{{{lbl}}}\n"));
            }
            out.push_str(&format!(
                "  \\begin{{singlespace}}\n  \\begin{{tabular}}{{{col_spec}}}\n    \\toprule\n"
            ));
            out.push_str(&format!(
                "    {} \\\\\n    \\midrule\n",
                headers.join(" & ")
            ));
            for row in rows {
                out.push_str(&format!("    {} \\\\\n", row.join(" & ")));
            }
            out.push_str("    \\bottomrule\n  \\end{tabular}\n  \\end{singlespace}\n\\end{table}");
            out
        }
        BlockKind::RawBlock { latex } => latex.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::parse_tex;

    #[test]
    fn minimal_diff_leaves_untouched_bytes_and_raw_blocks_byte_identical() {
        let original = "% Important supervisor comment!\n\\chapter{Pendahuluan}\n\\label{chap:1}\n\nParagraf lama.\n\n\\begin{custommacro}\n  weird spacing   kept!\n\\end{custommacro}\n";
        let doc = parse_tex(original);

        // Edit ONLY the paragraph block (index 2)
        let para = &doc.blocks[2];
        let edited = apply_edits(
            original,
            &[SpanEdit {
                span: para.span,
                replacement: "Paragraf baru.".to_string(),
            }],
        )
        .unwrap();

        let expected = "% Important supervisor comment!\n\\chapter{Pendahuluan}\n\\label{chap:1}\n\nParagraf baru.\n\n\\begin{custommacro}\n  weird spacing   kept!\n\\end{custommacro}\n";
        assert_eq!(edited, expected);
    }
}

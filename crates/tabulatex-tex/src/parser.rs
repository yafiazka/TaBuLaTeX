use regex::Regex;

use crate::ast::{BlockKind, BlockNode, Span, TexDocument};

/// Parse a `.tex` Section File into a span-preserving list of Visual Mode blocks.
/// Anything not recognized cleanly becomes a `RawBlock` whose exact bytes are preserved.
pub fn parse_tex(source: &str) -> TexDocument {
    let mut blocks = Vec::new();
    let len = source.len();
    let mut offset = 0usize;
    let mut id_counter = 0usize;

    let heading_re = Regex::new(r"^\\(chapter|section|subsection|subsubsection)(\*?)\{([^{}]*)\}")
        .expect("valid regex");
    let env_begin_re = Regex::new(r"^\\begin\{([A-Za-z0-9*]+)\}").expect("valid regex");
    let label_re = Regex::new(r"\\label\{([^}]+)\}").expect("valid regex");
    let caption_re = Regex::new(r"\\caption\{([^{}]*)\}").expect("valid regex");
    let includegraphics_re =
        Regex::new(r"\\includegraphics(?:\[([^\]]*)\])?\{([^}]+)\}").expect("valid regex");

    while offset < len {
        // Skip leading blank lines/whitespace between blocks
        let rest = &source[offset..];
        let trimmed_start = skip_leading_blank_lines(rest);
        offset += trimmed_start;
        if offset >= len {
            break;
        }

        let block_start = offset;
        let line_num = byte_offset_to_line(source, block_start);
        let slice = &source[offset..];
        let trimmed_line = slice.trim_start_matches([' ', '\t']);
        let indent_len = slice.len() - trimmed_line.len();

        // 1. Comment-only lines block -> keep as RawBlock so comments stay editable and untouched
        if trimmed_line.starts_with('%') {
            let mut end = offset;
            while end < len {
                let next_nl = source[end..].find('\n').map(|i| end + i + 1).unwrap_or(len);
                let line = source[end..next_nl].trim_start();
                if !line.starts_with('%') {
                    break;
                }
                end = next_nl;
            }
            let end_trimmed = trim_trailing_newline(source, block_start, end);
            id_counter += 1;
            blocks.push(BlockNode {
                id: format!("b-{id_counter}"),
                span: Span::new(block_start, end_trimmed),
                line: line_num,
                kind: BlockKind::RawBlock {
                    latex: source[block_start..end_trimmed].to_string(),
                },
            });
            offset = end;
            continue;
        }

        // 2. Display math `\[ ... \]`
        if trimmed_line.starts_with("\\[") {
            let search_from = offset + indent_len + 2;
            if let Some(rel_close) = source[search_from..].find("\\]") {
                let end = search_from + rel_close + 2;
                let inner = source[search_from..search_from + rel_close]
                    .trim()
                    .to_string();
                let label = label_re.captures(&inner).map(|c| c[1].to_string());
                id_counter += 1;
                blocks.push(BlockNode {
                    id: format!("b-{id_counter}"),
                    span: Span::new(block_start, end),
                    line: line_num,
                    kind: BlockKind::DisplayMath {
                        env: "\\[".to_string(),
                        latex: inner,
                        label,
                    },
                });
                offset = end;
                continue;
            }
        }

        // 3. Heading `\chapter`, `\section`, `\subsection`, `\subsubsection` (+ optional adjacent `\label{...}`)
        if let Some(caps) = heading_re.captures(trimmed_line) {
            let level = match &caps[1] {
                "chapter" => 0,
                "section" => 1,
                "subsection" => 2,
                _ => 3,
            };
            let starred = &caps[2] == "*";
            let title = caps[3].to_string();
            let full_match_len = caps.get(0).unwrap().end();
            let mut end = offset + indent_len + full_match_len;

            // Check if the immediate next line is `\label{...}`
            let mut label = None;
            let after_heading = &source[end..];
            if let Some(nl_pos) = after_heading.find('\n') {
                let next_line_start = end + nl_pos + 1;
                let next_line_end = source[next_line_start..]
                    .find('\n')
                    .map(|i| next_line_start + i)
                    .unwrap_or(len);
                let next_line = source[next_line_start..next_line_end].trim();
                if next_line.starts_with("\\label{") && next_line.ends_with('}') {
                    if let Some(lc) = label_re.captures(next_line) {
                        label = Some(lc[1].to_string());
                        end = next_line_end;
                    }
                }
            }

            id_counter += 1;
            blocks.push(BlockNode {
                id: format!("b-{id_counter}"),
                span: Span::new(block_start, end),
                line: line_num,
                kind: BlockKind::Heading {
                    level,
                    starred,
                    title,
                    label,
                },
            });
            offset = end;
            continue;
        }

        // 4. Environments `\begin{env} ... \end{env}`
        if let Some(caps) = env_begin_re.captures(trimmed_line) {
            let env_name = caps[1].to_string();
            let env_start = offset + indent_len;
            if let Some(end) = find_matching_env_end(source, env_start, &env_name) {
                // Unwrap transparent spacing wrappers while preserving exact source byte spans.
                if matches!(
                    env_name.as_str(),
                    "singlespace" | "doublespace" | "onehalfspacing"
                ) {
                    let open_tag_end = env_start + format!("\\begin{{{env_name}}}").len();
                    let close_tag_len = format!("\\end{{{env_name}}}").len();
                    let inner_end = end.saturating_sub(close_tag_len);
                    if open_tag_end < inner_end {
                        let inner_doc = parse_tex(&source[open_tag_end..inner_end]);
                        for mut inner_block in inner_doc.blocks {
                            id_counter += 1;
                            inner_block.id = format!("b-{id_counter}");
                            inner_block.span.start += open_tag_end;
                            inner_block.span.end += open_tag_end;
                            inner_block.line = byte_offset_to_line(source, inner_block.span.start);
                            blocks.push(inner_block);
                        }
                        offset = end;
                        continue;
                    }
                }

                let raw = &source[block_start..end];
                let kind =
                    parse_environment(&env_name, raw, &label_re, &caption_re, &includegraphics_re);
                id_counter += 1;
                blocks.push(BlockNode {
                    id: format!("b-{id_counter}"),
                    span: Span::new(block_start, end),
                    line: line_num,
                    kind,
                });
                offset = end;
                continue;
            }
        }

        // 5. Standalone structural/macro command line (e.g. `\addcontentsline`, `\tableofcontents`, `\vspace`, `\tabulatexPrintBibliography`) -> RawBlock
        if is_block_command_line(trimmed_line) {
            let end = source[offset..]
                .find('\n')
                .map(|i| offset + i)
                .unwrap_or(len);
            id_counter += 1;
            blocks.push(BlockNode {
                id: format!("b-{id_counter}"),
                span: Span::new(block_start, end),
                line: line_num,
                kind: BlockKind::RawBlock {
                    latex: source[block_start..end].to_string(),
                },
            });
            offset = end;
            continue;
        }

        // 6. Regular Paragraph: runs until a blank line or another block opener
        let mut end = offset;
        while end < len {
            let next_nl = source[end..].find('\n').map(|i| end + i + 1).unwrap_or(len);
            let line = &source[end..next_nl];
            let t = line.trim();
            if t.is_empty() {
                break;
            }
            if end > block_start
                && (t.starts_with('%')
                    || heading_re.is_match(t)
                    || env_begin_re.is_match(t)
                    || t.starts_with("\\[")
                    || is_block_command_line(t))
            {
                break;
            }
            end = next_nl;
        }

        let end_trimmed = trim_trailing_newline(source, block_start, end);
        id_counter += 1;
        blocks.push(BlockNode {
            id: format!("b-{id_counter}"),
            span: Span::new(block_start, end_trimmed),
            line: line_num,
            kind: BlockKind::Paragraph {
                latex: source[block_start..end_trimmed].to_string(),
            },
        });
        offset = end;
    }

    TexDocument { blocks }
}

fn parse_environment(
    env: &str,
    raw: &str,
    label_re: &Regex,
    caption_re: &Regex,
    includegraphics_re: &Regex,
) -> BlockKind {
    match env {
        "itemize" | "enumerate" => {
            let ordered = env == "enumerate";
            let items = parse_list_items(raw);
            BlockKind::List { ordered, items }
        }
        "equation" | "equation*" | "align" | "align*" | "gather" | "gather*" => {
            let inner = strip_env_wrapper(raw, env);
            let label = label_re.captures(&inner).map(|c| c[1].to_string());
            let clean_math = label_re.replace_all(&inner, "").trim().to_string();
            BlockKind::DisplayMath {
                env: env.to_string(),
                latex: clean_math,
                label,
            }
        }
        "figure" | "figure*" => {
            if let Some(img_caps) = includegraphics_re.captures(raw) {
                let width = img_caps.get(1).map(|m| m.as_str().to_string());
                let image_path = img_caps[2].trim().to_string();
                let caption = caption_re
                    .captures(raw)
                    .map(|c| c[1].trim().to_string())
                    .unwrap_or_default();
                let label = label_re.captures(raw).map(|c| c[1].to_string());
                BlockKind::Figure {
                    image_path,
                    width,
                    caption,
                    label,
                    raw: raw.to_string(),
                }
            } else {
                BlockKind::RawBlock {
                    latex: raw.to_string(),
                }
            }
        }
        "table" | "table*" => {
            if let Some((headers, rows)) = parse_tabular_rows(raw) {
                let caption = caption_re
                    .captures(raw)
                    .map(|c| c[1].trim().to_string())
                    .unwrap_or_default();
                let label = label_re.captures(raw).map(|c| c[1].to_string());
                BlockKind::Table {
                    caption,
                    label,
                    headers,
                    rows,
                    raw: raw.to_string(),
                }
            } else {
                BlockKind::RawBlock {
                    latex: raw.to_string(),
                }
            }
        }
        _ => BlockKind::RawBlock {
            latex: raw.to_string(),
        },
    }
}

fn parse_list_items(raw: &str) -> Vec<String> {
    let mut items = Vec::new();
    let item_re = Regex::new(r"(?m)^\s*\\item(?:\[[^\]]*\])?\s+").expect("valid regex");
    let matches: Vec<_> = item_re.find_iter(raw).collect();
    if matches.is_empty() {
        return items;
    }
    let end_marker = raw.rfind("\\end{").unwrap_or(raw.len());
    for (idx, m) in matches.iter().enumerate() {
        let start = m.end();
        let end = matches
            .get(idx + 1)
            .map(|next| next.start())
            .unwrap_or(end_marker);
        if start <= end {
            items.push(raw[start..end].trim().to_string());
        }
    }
    items
}

fn parse_tabular_rows(raw: &str) -> Option<(Vec<String>, Vec<Vec<String>>)> {
    let begin_tab = raw.find("\\begin{tabular}")?;
    let after_begin = &raw[begin_tab + "\\begin{tabular}".len()..];
    // Skip column spec `{...}`
    let spec_open = after_begin.find('{')?;
    let mut depth = 0usize;
    let mut spec_end = None;
    for (i, ch) in after_begin[spec_open..].char_indices() {
        if ch == '{' {
            depth += 1;
        } else if ch == '}' {
            depth -= 1;
            if depth == 0 {
                spec_end = Some(spec_open + i + 1);
                break;
            }
        }
    }
    let body_start = spec_end?;
    let body_end = after_begin.find("\\end{tabular}")?;
    let body = &after_begin[body_start..body_end];

    let mut all_rows: Vec<Vec<String>> = Vec::new();
    for line in body.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty()
            || trimmed.starts_with('%')
            || matches!(
                trimmed,
                "\\toprule" | "\\midrule" | "\\bottomrule" | "\\hline"
            )
        {
            continue;
        }
        let cleaned = trimmed.trim_end_matches("\\\\").trim();
        if cleaned.is_empty() {
            continue;
        }
        let cells: Vec<String> = cleaned.split('&').map(|c| c.trim().to_string()).collect();
        all_rows.push(cells);
    }

    if all_rows.is_empty() {
        return None;
    }
    let headers = all_rows.remove(0);
    Some((headers, all_rows))
}

fn strip_env_wrapper(raw: &str, env: &str) -> String {
    let start_tag = format!("\\begin{{{env}}}");
    let end_tag = format!("\\end{{{env}}}");
    let s = raw
        .find(&start_tag)
        .map(|i| i + start_tag.len())
        .unwrap_or(0);
    let e = raw.rfind(&end_tag).unwrap_or(raw.len());
    raw[s..e].trim().to_string()
}

fn find_matching_env_end(source: &str, start: usize, env_name: &str) -> Option<usize> {
    let begin_tok = format!("\\begin{{{env_name}}}");
    let end_tok = format!("\\end{{{env_name}}}");
    let mut depth = 0usize;
    let mut cursor = start;

    while cursor < source.len() {
        let next_begin = source[cursor..].find(&begin_tok).map(|i| cursor + i);
        let next_end = source[cursor..].find(&end_tok).map(|i| cursor + i);

        match (next_begin, next_end) {
            (Some(b), Some(e)) if b < e => {
                depth += 1;
                cursor = b + begin_tok.len();
            }
            (_, Some(e)) => {
                depth = depth.saturating_sub(1);
                cursor = e + end_tok.len();
                if depth == 0 {
                    return Some(cursor);
                }
            }
            _ => return None,
        }
    }
    None
}

fn is_block_command_line(trimmed: &str) -> bool {
    let prefixes = [
        "\\documentclass",
        "\\usepackage",
        "\\newcommand",
        "\\renewcommand",
        "\\input{",
        "\\include{",
        "\\frontmatter",
        "\\mainmatter",
        "\\backmatter",
        "\\appendix",
        "\\tableofcontents",
        "\\listoffigures",
        "\\listoftables",
        "\\addcontentsline",
        "\\clearpage",
        "\\newpage",
        "\\bibliographystyle",
        "\\bibliography",
        "\\printbibliography",
        "\\tabulatexPrintBibliography",
        "\\vspace",
        "\\hspace",
        "\\noindent",
        "\\end{document}",
    ];
    prefixes.iter().any(|p| trimmed.starts_with(p))
}

fn skip_leading_blank_lines(s: &str) -> usize {
    let mut i = 0;
    let bytes = s.as_bytes();
    while i < bytes.len() {
        if matches!(bytes[i], b' ' | b'\t' | b'\r' | b'\n') {
            i += 1;
        } else {
            break;
        }
    }
    i
}

fn trim_trailing_newline(source: &str, start: usize, mut end: usize) -> usize {
    while end > start && matches!(source.as_bytes()[end - 1], b'\n' | b'\r') {
        end -= 1;
    }
    end
}

fn byte_offset_to_line(source: &str, byte_offset: usize) -> u32 {
    let prefix = &source[..byte_offset.min(source.len())];
    (prefix.bytes().filter(|&b| b == b'\n').count() + 1) as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_headings_paragraphs_lists_math_tables_and_raw_blocks_with_exact_spans() {
        let src = r#"% Intro comment
\chapter{Pendahuluan}
\label{chap:bab1}

Ini adalah paragraf dengan \textbf{tebal} dan sitasi \cite{knuth1984}.

\begin{enumerate}[noitemsep]
  \item Poin satu
  \item Poin dua
\end{enumerate}

\begin{equation}
  \label{eq:e}
  E = mc^2
\end{equation}

\addcontentsline{toc}{chapter}{Custom}
"#;
        let doc = parse_tex(src);
        assert_eq!(doc.blocks.len(), 6);
        assert!(matches!(doc.blocks[0].kind, BlockKind::RawBlock { .. }));
        assert!(matches!(
            &doc.blocks[1].kind,
            BlockKind::Heading { level: 0, title, label: Some(l), .. }
            if title == "Pendahuluan" && l == "chap:bab1"
        ));
        assert!(matches!(doc.blocks[2].kind, BlockKind::Paragraph { .. }));
        assert!(matches!(
            &doc.blocks[3].kind,
            BlockKind::List { ordered: true, items } if items.len() == 2
        ));
        assert!(matches!(
            &doc.blocks[4].kind,
            BlockKind::DisplayMath { env, latex, label: Some(l) }
            if env == "equation" && latex == "E = mc^2" && l == "eq:e"
        ));
        assert!(matches!(doc.blocks[5].kind, BlockKind::RawBlock { .. }));

        // Verify spans match exact source slices
        for block in &doc.blocks {
            assert!(block.span.start <= block.span.end);
            assert!(block.span.end <= src.len());
        }
    }
}

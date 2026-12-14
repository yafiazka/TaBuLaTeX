/**
 * Escape LaTeX special characters in plain prose typed by the user (#49).
 */
export function escapeLatexProse(raw: string): string {
  let out = raw
    .replaceAll('\\', '\\textbackslash{}')
    .replaceAll('&', '\\&')
    .replaceAll('%', '\\%')
    .replaceAll('$', '\\$')
    .replaceAll('#', '\\#')
    .replaceAll('_', '\\_')
    .replaceAll('{', '\\{')
    .replaceAll('}', '\\}')
    .replaceAll('~', '\\textasciitilde{}')
    .replaceAll('^', '\\textasciicircum{}');

  // Straight double quotes -> LaTeX ``...''
  out = out.replace(/"([^"]+)"/g, "``$1''");
  // Ellipsis ... -> \dots
  out = out.replaceAll('...', '\\dots');
  return out;
}

/**
 * Convert HTML (from TipTap ProseMirror document or rich-text paste) back into clean LaTeX,
 * applying typing safety to plain text nodes (#44, #49, #52).
 */
export function htmlElementToLatex(el: HTMLElement): string {
  const parts: string[] = [];
  for (const child of Array.from(el.childNodes)) {
    if (child.nodeType === Node.TEXT_NODE) {
      parts.push(escapeLatexProse(child.textContent ?? ''));
    } else if (child.nodeType === Node.ELEMENT_NODE) {
      const node = child as HTMLElement;
      const tag = node.tagName.toLowerCase();
      const inner = htmlElementToLatex(node);
      switch (tag) {
        case 'strong':
        case 'b':
          parts.push(`\\textbf{${inner}}`);
          break;
        case 'em':
        case 'i':
          parts.push(`\\textit{${inner}}`);
          break;
        case 'u':
          parts.push(`\\underline{${inner}}`);
          break;
        case 'code':
          parts.push(`\\texttt{${inner}}`);
          break;
        case 'sup':
          parts.push(`\\textsuperscript{${inner}}`);
          break;
        case 'sub':
          parts.push(`\\textsubscript{${inner}}`);
          break;
        case 'a': {
          const href = node.getAttribute('href');
          parts.push(href ? `\\href{${href}}{${inner}}` : inner);
          break;
        }
        case 'h1':
          parts.push(`\\chapter{${inner}}`);
          break;
        case 'h2':
          parts.push(`\\section{${inner}}`);
          break;
        case 'h3':
          parts.push(`\\subsection{${inner}}`);
          break;
        case 'h4':
          parts.push(`\\subsubsection{${inner}}`);
          break;
        case 'blockquote':
          parts.push(`\\begin{quote}\n  ${inner}\n\\end{quote}`);
          break;
        case 'ul': {
          const items = Array.from(node.querySelectorAll(':scope > li'))
            .map((li) => `  \\item ${htmlElementToLatex(li as HTMLElement)}`)
            .join('\n');
          parts.push(`\\begin{itemize}[noitemsep]\n${items}\n\\end{itemize}`);
          break;
        }
        case 'ol': {
          const items = Array.from(node.querySelectorAll(':scope > li'))
            .map((li) => `  \\item ${htmlElementToLatex(li as HTMLElement)}`)
            .join('\n');
          parts.push(`\\begin{enumerate}[noitemsep]\n${items}\n\\end{enumerate}`);
          break;
        }
        case 'p':
          parts.push(inner);
          break;
        case 'br':
          parts.push(' \\\\ ');
          break;
        case 'hr':
          parts.push('\\newpage');
          break;
        default:
          parts.push(inner);
      }
    }
  }
  return parts.join('');
}

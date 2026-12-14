import { LATEX_NAMED_COLORS } from './latexColors';
import type { ProjectIndex } from './types';

export interface LatexCompletionItem {
  label: string;
  insertText: string;
  /** Number of characters to move cursor back after insertion (e.g. 1 to land inside `{}`). */
  cursorBack: number;
  category: 'format' | 'heading' | 'env' | 'math' | 'color' | 'ref';
  detail: string;
  swatchColor?: string;
}

const BASE_COMMANDS: LatexCompletionItem[] = [
  // Font & text formatting
  { label: '\\textbf{}', insertText: '\\textbf{}', cursorBack: 1, category: 'format', detail: 'Bold text' },
  { label: '\\textit{}', insertText: '\\textit{}', cursorBack: 1, category: 'format', detail: 'Italic text' },
  { label: '\\underline{}', insertText: '\\underline{}', cursorBack: 1, category: 'format', detail: 'Underlined text' },
  { label: '\\emph{}', insertText: '\\emph{}', cursorBack: 1, category: 'format', detail: 'Emphasized text' },
  { label: '\\texttt{}', insertText: '\\texttt{}', cursorBack: 1, category: 'format', detail: 'Monospace / code font' },
  { label: '\\textsc{}', insertText: '\\textsc{}', cursorBack: 1, category: 'format', detail: 'Small caps' },
  { label: '\\textsf{}', insertText: '\\textsf{}', cursorBack: 1, category: 'format', detail: 'Sans-serif font' },
  { label: '\\textrm{}', insertText: '\\textrm{}', cursorBack: 1, category: 'format', detail: 'Serif / Roman font' },
  { label: '\\textsuperscript{}', insertText: '\\textsuperscript{}', cursorBack: 1, category: 'format', detail: 'Superscript text' },
  { label: '\\textsubscript{}', insertText: '\\textsubscript{}', cursorBack: 1, category: 'format', detail: 'Subscript text' },
  { label: '\\MakeUppercase{}', insertText: '\\MakeUppercase{}', cursorBack: 1, category: 'format', detail: 'Uppercase text' },
  { label: '\\small', insertText: '\\small ', cursorBack: 0, category: 'format', detail: 'Small font size' },
  { label: '\\normalsize', insertText: '\\normalsize ', cursorBack: 0, category: 'format', detail: 'Normal font size' },
  { label: '\\large', insertText: '\\large ', cursorBack: 0, category: 'format', detail: 'Large font size' },
  { label: '\\Large', insertText: '\\Large ', cursorBack: 0, category: 'format', detail: 'Larger font size' },
  { label: '\\huge', insertText: '\\huge ', cursorBack: 0, category: 'format', detail: 'Huge font size' },
  { label: '\\footnote{}', insertText: '\\footnote{}', cursorBack: 1, category: 'format', detail: 'Footnote' },

  // Colors
  { label: '\\textcolor{blue}{}', insertText: '\\textcolor{blue}{}', cursorBack: 1, category: 'color', detail: 'Colored text (named)', swatchColor: '#2980b9' },
  { label: '\\textcolor[HTML]{2D2D2D}{}', insertText: '\\textcolor[HTML]{2D2D2D}{}', cursorBack: 1, category: 'color', detail: 'Colored text (HEX)', swatchColor: '#2d2d2d' },
  { label: '\\textcolor[RGB]{152,212,187}{}', insertText: '\\textcolor[RGB]{152,212,187}{}', cursorBack: 1, category: 'color', detail: 'Colored text (RGB)', swatchColor: 'rgb(152, 212, 187)' },
  { label: '\\definecolor{}{HTML}{}', insertText: '\\definecolor{custom}{HTML}{2980B9}', cursorBack: 0, category: 'color', detail: 'Define custom HEX color', swatchColor: '#2980b9' },

  // Headings
  { label: '\\chapter{}', insertText: '\\chapter{}', cursorBack: 1, category: 'heading', detail: 'H1 — Chapter (BAB)' },
  { label: '\\chapter*{}', insertText: '\\chapter*{}', cursorBack: 1, category: 'heading', detail: 'Unnumbered Chapter' },
  { label: '\\section{}', insertText: '\\section{}', cursorBack: 1, category: 'heading', detail: 'H2 — Section (1.1)' },
  { label: '\\subsection{}', insertText: '\\subsection{}', cursorBack: 1, category: 'heading', detail: 'H3 — Subsection (1.1.1)' },
  { label: '\\subsubsection{}', insertText: '\\subsubsection{}', cursorBack: 1, category: 'heading', detail: 'H4 — Subsubsection (a.)' },

  // References & citations
  { label: '\\cite{}', insertText: '\\cite{}', cursorBack: 1, category: 'ref', detail: 'Citation from .bib' },
  { label: '\\ref{}', insertText: '\\ref{}', cursorBack: 1, category: 'ref', detail: 'Cross-reference' },
  { label: '\\eqref{}', insertText: '\\eqref{}', cursorBack: 1, category: 'ref', detail: 'Equation reference (1.1)' },
  { label: '\\label{}', insertText: '\\label{}', cursorBack: 1, category: 'ref', detail: 'Anchor label' },

  // Environments
  { label: '\\begin{itemize}', insertText: '\\begin{itemize}[noitemsep]\n  \\item \n\\end{itemize}', cursorBack: 14, category: 'env', detail: 'Bulleted list' },
  { label: '\\begin{enumerate}', insertText: '\\begin{enumerate}[noitemsep]\n  \\item \n\\end{enumerate}', cursorBack: 16, category: 'env', detail: 'Numbered list' },
  { label: '\\begin{equation}', insertText: '\\begin{equation}\n  \n\\end{equation}', cursorBack: 15, category: 'env', detail: 'Numbered equation' },
  { label: '\\begin{align}', insertText: '\\begin{align}\n  &= \n\\end{align}', cursorBack: 12, category: 'env', detail: 'Multi-line aligned equations' },
  { label: '\\begin{figure}', insertText: '\\begin{figure}[htbp]\n  \\centering\n  \\includegraphics[width=0.78\\textwidth]{}\n  \\caption{}\n  \\label{fig:}\n\\end{figure}', cursorBack: 41, category: 'env', detail: 'Figure block' },
  { label: '\\begin{table}', insertText: '\\begin{table}[htbp]\n  \\centering\n  \\caption{}\n  \\label{tab:}\n  \\begin{tabular}{@{}ll@{}}\n    \\toprule\n    Col 1 & Col 2 \\\\\n    \\midrule\n    A & B \\\\\n    \\bottomrule\n  \\end{tabular}\n\\end{table}', cursorBack: 145, category: 'env', detail: 'Booktabs table' },

  // Common math commands
  { label: '\\frac{}{}', insertText: '\\frac{}{}', cursorBack: 3, category: 'math', detail: 'Fraction a/b' },
  { label: '\\sum_{i=1}^{n}', insertText: '\\sum_{i=1}^{n} ', cursorBack: 0, category: 'math', detail: 'Summation' },
  { label: '\\sqrt{}', insertText: '\\sqrt{}', cursorBack: 1, category: 'math', detail: 'Square root' },
  { label: '\\alpha', insertText: '\\alpha', cursorBack: 0, category: 'math', detail: 'Greek alpha (α)' },
  { label: '\\beta', insertText: '\\beta', cursorBack: 0, category: 'math', detail: 'Greek beta (β)' },
  { label: '\\Delta', insertText: '\\Delta', cursorBack: 0, category: 'math', detail: 'Greek Delta (Δ)' },
];

export interface CompletionContext {
  triggerStart: number;
  query: string;
  items: LatexCompletionItem[];
}

const ENVIRONMENTS = [
  { name: 'itemize', detail: 'Bulleted list', body: '[noitemsep]\n  \\item ' },
  { name: 'enumerate', detail: 'Numbered list', body: '[noitemsep]\n  \\item ' },
  { name: 'equation', detail: 'Numbered equation', body: '\n  ' },
  { name: 'align', detail: 'Aligned equations', body: '\n  &= ' },
  { name: 'figure', detail: 'Figure block', body: '[htbp]\n  \\centering\n  \\includegraphics[width=0.78\\textwidth]{}\n  \\caption{}\n  \\label{fig:}' },
  { name: 'table', detail: 'Booktabs table', body: '[htbp]\n  \\centering\n  \\caption{}\n  \\label{tab:}\n  \\begin{tabular}{@{}ll@{}}\n    \\toprule\n    A & B \\\\\n    \\bottomrule\n  \\end{tabular}' },
  { name: 'quote', detail: 'Block quote', body: '\n  ' },
  { name: 'singlespace', detail: 'Single line spacing', body: '\n  ' },
];

/**
 * Compute context-aware autocomplete suggestions at the given cursor position (#46).
 */
export function getLatexCompletions(
  text: string,
  cursorPos: number,
  index: ProjectIndex | null = null
): CompletionContext | null {
  const before = text.slice(0, cursorPos);

  // 1. Inside `\cite{...` or `\citep{...` or `\citet{...` -> suggest .bib keys with author & year
  const citeMatch = before.match(/\\cite[pt]?\{([^},]*)$/);
  if (citeMatch && index) {
    const q = citeMatch[1].toLowerCase();
    const triggerStart = cursorPos - citeMatch[1].length;
    const items: LatexCompletionItem[] = index.references
      .filter(
        (r) =>
          r.key.toLowerCase().includes(q) ||
          r.author.toLowerCase().includes(q) ||
          r.title.toLowerCase().includes(q)
      )
      .slice(0, 14)
      .map((r) => ({
        label: r.key,
        insertText: r.key,
        cursorBack: 0,
        category: 'ref',
        detail: [r.author, r.year].filter(Boolean).join(' · ') || r.title,
      }));
    return items.length > 0 ? { triggerStart, query: q, items } : null;
  }

  // 2. Inside `\ref{...`, `\autoref{...`, `\eqref{...`, `\cref{...` -> suggest Project labels grouped by kind
  const refMatch = before.match(/\\(?:auto|eq|c|page)?ref\{([^}]*)$/);
  if (refMatch && index) {
    const q = refMatch[1].toLowerCase();
    const triggerStart = cursorPos - refMatch[1].length;
    const items: LatexCompletionItem[] = index.labels
      .filter((l) => l.label.toLowerCase().includes(q) || l.group.toLowerCase().includes(q))
      .slice(0, 14)
      .map((l) => ({
        label: l.label,
        insertText: l.label,
        cursorBack: 0,
        category: 'ref',
        detail: `${l.group} · ${l.file_path}:${l.line}`,
      }));
    return items.length > 0 ? { triggerStart, query: q, items } : null;
  }

  // 3. Inside `\begin{...` -> suggest environment names and auto-close `\end{env}`
  const beginMatch = before.match(/\\begin\{([a-zA-Z*]*)$/);
  if (beginMatch) {
    const q = beginMatch[1].toLowerCase();
    const triggerStart = cursorPos - beginMatch[1].length;
    const items: LatexCompletionItem[] = ENVIRONMENTS.filter((e) =>
      e.name.toLowerCase().includes(q)
    ).map((e) => {
      const closing = `\n\\end{${e.name}}`;
      return {
        label: e.name,
        insertText: `${e.name}}${e.body}${closing}`,
        cursorBack: closing.length,
        category: 'env',
        detail: e.detail,
      };
    });
    return items.length > 0 ? { triggerStart, query: q, items } : null;
  }

  // 4. Inside `\textcolor{...` or `\color{...` -> suggest named colors with swatches
  const colorMatch = before.match(/\\(?:textcolor|color)\{([a-zA-Z]*)$/);
  if (colorMatch) {
    const q = colorMatch[1].toLowerCase();
    const triggerStart = cursorPos - colorMatch[1].length;
    const items: LatexCompletionItem[] = Object.entries(LATEX_NAMED_COLORS)
      .filter(([name]) => name.includes(q))
      .map(([name, hex]) => ({
        label: name,
        insertText: name,
        cursorBack: 0,
        category: 'color',
        detail: hex,
        swatchColor: hex,
      }));
    return items.length > 0 ? { triggerStart, query: q, items } : null;
  }

  // 5. Typing a backslash command `\...`
  const cmdMatch = before.match(/(\\[a-zA-Z*]*)$/);
  if (cmdMatch) {
    const token = cmdMatch[1];
    const q = token.toLowerCase();
    const triggerStart = cursorPos - token.length;
    const items = BASE_COMMANDS.filter(
      (item) => item.label.toLowerCase().includes(q) || item.detail.toLowerCase().includes(q.slice(1))
    ).slice(0, 12);
    return items.length > 0 ? { triggerStart, query: q, items } : null;
  }

  return null;
}

import { escapeLatexProse, htmlElementToLatex } from './typingSafety';

export type SmartPasteKind = 'doi' | 'table' | 'html' | 'latex' | 'text';

export interface SmartPasteResult {
  kind: SmartPasteKind;
  latex: string;
  doi?: string;
}

const DOI_RE = /^(?:https?:\/\/(?:dx\.)?doi\.org\/)?(10\.\d{4,9}\/[-._;()/:A-Z0-9]+)$/i;

/**
 * Classify clipboard contents and convert them into LaTeX (#52).
 */
export function processSmartPaste(
  plainText: string,
  htmlText: string
): SmartPasteResult {
  const trimmed = plainText.trim();

  // 1. DOI or doi.org URL
  const doiMatch = trimmed.match(DOI_RE);
  if (doiMatch) {
    return {
      kind: 'doi',
      doi: doiMatch[1],
      latex: `\\cite{${doiMatch[1]}}`,
    };
  }

  // 2. Spreadsheet TSV (Excel / Google Sheets) or CSV
  if (trimmed.includes('\n') && (trimmed.includes('\t') || isLikelyCsv(trimmed))) {
    const sep = trimmed.includes('\t') ? '\t' : ',';
    const rows = trimmed
      .split(/\r?\n/)
      .map((r) => r.trim())
      .filter(Boolean)
      .map((r) => r.split(sep).map((c) => escapeLatexProse(c.trim())));
    if (rows.length >= 2 && rows[0].length >= 2) {
      const colCount = rows[0].length;
      const spec = `@{}${'l'.repeat(colCount)}@{}`;
      const header = rows[0].join(' & ');
      const body = rows
        .slice(1)
        .map((r) => `    ${r.join(' & ')} \\\\`)
        .join('\n');
      const latex = `\\begin{table}[htbp]\n  \\centering\n  \\caption{Tabel Data}\n  \\label{tab:data}\n  \\begin{singlespace}\n  \\begin{tabular}{${spec}}\n    \\toprule\n    ${header} \\\\\n    \\midrule\n${body}\n    \\bottomrule\n  \\end{tabular}\n  \\end{singlespace}\n\\end{table}`;
      return { kind: 'table', latex };
    }
  }

  // 3. Raw LaTeX pasted directly
  if (/\\(?:chapter|section|textbf|textit|begin|cite|ref|includegraphics)\b/.test(trimmed)) {
    return { kind: 'latex', latex: trimmed };
  }

  // 4. Rich HTML (Word, Google Docs, web)
  if (htmlText && htmlText.trim().length > 0 && typeof DOMParser !== 'undefined') {
    const doc = new DOMParser().parseFromString(htmlText, 'text/html');
    const converted = htmlElementToLatex(doc.body).trim();
    if (converted) {
      return { kind: 'html', latex: converted };
    }
  }

  // 5. Plain text -> escaped safely
  return { kind: 'text', latex: escapeLatexProse(plainText) };
}

function isLikelyCsv(text: string): boolean {
  const lines = text.split(/\r?\n/).filter(Boolean);
  if (lines.length < 2) return false;
  const firstCommas = (lines[0].match(/,/g) ?? []).length;
  return firstCommas >= 1 && lines.slice(1).every((l) => (l.match(/,/g) ?? []).length === firstCommas);
}

import katex from 'katex';
import { resolveLatexColor } from './latexColors';
import type { ProjectMetadata } from './types';

function escapeHtml(raw: string): string {
  return raw
    .replaceAll('&', '&amp;')
    .replaceAll('<', '&lt;')
    .replaceAll('>', '&gt;')
    .replaceAll('"', '&quot;')
    .replaceAll("'", '&#39;');
}

export function renderKatex(latex: string, displayMode: boolean): string {
  try {
    return katex.renderToString(latex, {
      displayMode,
      throwOnError: false,
      strict: false,
    });
  } catch {
    return `<code>${escapeHtml(latex)}</code>`;
  }
}

/**
 * Expand Project Metadata macros (\judul, \penulis, \nim, ...) using live values from metadata.tex.
 */
export function expandMetadataMacros(
  source: string,
  metadata: ProjectMetadata | null
): string {
  if (!metadata) return source;
  const map: Record<string, string> = {
    '\\jenisdokumen': metadata.doc_type,
    '\\judulInggris': metadata.title_en,
    '\\judul': metadata.title,
    '\\JudulSkripsi': metadata.title,
    '\\JudulInggris': metadata.title_en,
    '\\penulis': metadata.author,
    '\\NamaPenulis': metadata.author,
    '\\nim': metadata.student_id,
    '\\NIMPenulis': metadata.student_id,
    '\\prodi': metadata.study_program,
    '\\ProgramStudi': metadata.study_program,
    '\\fakultas': metadata.faculty,
    '\\Fakultas': metadata.faculty,
    '\\universitas': metadata.university,
    '\\Universitas': metadata.university,
    '\\pembimbingsatu': metadata.supervisor_1,
    '\\PembimbingSatu': metadata.supervisor_1,
    '\\pembimbingdua': metadata.supervisor_2,
    '\\PembimbingDua': metadata.supervisor_2,
    '\\tahun': metadata.year,
    '\\TahunLulus': metadata.year,
    '\\kota': metadata.city,
    '\\logouniversitas': metadata.logo_path,
  };

  let out = source;
  // Sort longest macro names first so \judulInggris is replaced before \judul
  const keys = Object.keys(map).sort((a, b) => b.length - a.length);
  for (const macro of keys) {
    const val = map[macro];
    if (!val) continue;
    const re = new RegExp(`${macro.replace('\\', '\\\\')}(?:\\{\\}|\\b)`, 'g');
    out = out.replace(re, val);
  }
  return out;
}

/**
 * Render inline LaTeX (inside a paragraph or table cell) to clean HTML for Visual Mode display.
 */
export function renderInlineTexToHtml(
  source: string,
  metadata: ProjectMetadata | null = null
): string {
  const expanded = expandMetadataMacros(source, metadata);
  const segments: string[] = [];
  let cursor = 0;
  const mathRe = /(?<!\\)\$([^$]+?)(?<!\\)\$|\\\((.+?)\\\)/g;

  for (const match of expanded.matchAll(mathRe)) {
    const start = match.index ?? 0;
    if (start > cursor) {
      segments.push(formatTextSegment(expanded.slice(cursor, start)));
    }
    const expr = match[1] ?? match[2] ?? '';
    segments.push(`<span class="vm-inline-math">${renderKatex(expr, false)}</span>`);
    cursor = start + match[0].length;
  }

  if (cursor < expanded.length) {
    segments.push(formatTextSegment(expanded.slice(cursor)));
  }

  return segments.join('');
}

function formatTextSegment(raw: string): string {
  let html = escapeHtml(raw);

  // Common TeX logos & typography
  html = html.replaceAll('\\LaTeX{}', 'LaTeX');
  html = html.replaceAll('\\LaTeX', 'LaTeX');
  html = html.replaceAll('\\TeX{}', 'TeX');
  html = html.replaceAll('\\TeX', 'TeX');
  html = html.replaceAll('\\today', new Date().toLocaleDateString('id-ID'));
  html = html.replaceAll('---', '—');
  html = html.replaceAll('--', '–');
  html = html.replaceAll('~', '&nbsp;');
  html = html.replaceAll('\\&', '&amp;');
  html = html.replaceAll('\\%', '%');
  html = html.replaceAll('\\_', '_');

  // \MakeUppercase{...}, font styles, sizes, and colors
  for (let pass = 0; pass < 3; pass++) {
    html = html.replace(/\\MakeUppercase\{([^{}]*)\}/g, (_, inner: string) => inner.toUpperCase());
    html = html.replace(/\\textbf\{([^{}]*)\}/g, '<strong>$1</strong>');
    html = html.replace(/\\textit\{([^{}]*)\}/g, '<em>$1</em>');
    html = html.replace(/\\emph\{([^{}]*)\}/g, '<em>$1</em>');
    html = html.replace(/\\underline\{([^{}]*)\}/g, '<u>$1</u>');
    html = html.replace(/\\texttt\{([^{}]*)\}/g, '<code class="vm-code">$1</code>');
    html = html.replace(/\\textsc\{([^{}]*)\}/g, '<span class="vm-smallcaps">$1</span>');
    html = html.replace(/\\textsf\{([^{}]*)\}/g, '<span class="vm-sans">$1</span>');
    html = html.replace(/\\textrm\{([^{}]*)\}/g, '<span class="vm-serif">$1</span>');
    html = html.replace(/\\textsuperscript\{([^{}]*)\}/g, '<sup>$1</sup>');
    html = html.replace(/\\textsubscript\{([^{}]*)\}/g, '<sub>$1</sub>');

    // \textcolor[HTML]{RRGGBB}{text} and \textcolor[RGB]{r,g,b}{text}
    html = html.replace(
      /\\textcolor\[(HTML|RGB|rgb)\]\{([^{}]*)\}\{([^{}]*)\}/g,
      (_, model: string, val: string, text: string) => {
        const css = resolveLatexColor(val, model);
        if (!css) return text;
        return `<span style="color: ${css}"><span class="vm-color-swatch" style="background-color: ${css}" title="${val}"></span>${text}</span>`;
      }
    );

    // \textcolor{named}{text}
    html = html.replace(
      /\\textcolor\{([a-zA-Z]+)\}\{([^{}]*)\}/g,
      (_, name: string, text: string) => {
        const css = resolveLatexColor(name);
        if (!css) return text;
        return `<span style="color: ${css}"><span class="vm-color-swatch" style="background-color: ${css}" title="${name}"></span>${text}</span>`;
      }
    );
  }

  // Citations -> tactile chip
  html = html.replace(
    /\\cite[pt]?\{([^{}]*)\}/g,
    '<span class="vm-chip vm-chip-cite">[$1]</span>'
  );

  // Cross-references -> tactile chip
  html = html.replace(
    /\\(?:auto|eq)?ref\{([^{}]*)\}/g,
    '<span class="vm-chip vm-chip-ref">$1</span>'
  );

  // Footnotes -> inline pill with hover tooltip
  html = html.replace(
    /\\footnote\{([^{}]*)\}/g,
    '<span class="vm-footnote" title="$1">fn</span>'
  );

  // Strip benign layout commands that appear inline
  html = html.replace(/\\noindent\b\s*/g, '');
  html = html.replace(/\\par\b/g, '<br/>');
  html = html.replace(/\\\\(?:\[[^\]]*\])?/g, '<br/>');

  return html;
}

export interface RenderedRawPreview {
  kind: 'titlepage' | 'center' | 'toc' | 'bibliography' | 'comment' | 'signature' | 'generic';
  html: string;
  isHiddenCommand?: boolean;
}

/**
 * Turn RawBlock LaTeX into a compiled-like visual representation so the writer sees
 * the actual document layout (e.g. Cover page, Pengesahan, Daftar Isi) and knows
 * immediately where to click to edit.
 */
export function renderRawBlockPreview(
  latex: string,
  metadata: ProjectMetadata | null,
  figureUrls: Record<string, string> = {}
): RenderedRawPreview {
  const trimmed = latex.trim();

  // Pure comments
  if (trimmed.split('\n').every((l) => l.trim().startsWith('%') || l.trim() === '')) {
    return { kind: 'comment', html: escapeHtml(trimmed) };
  }

  // Non-visual structural commands
  if (
    trimmed.startsWith('\\addcontentsline') ||
    trimmed.startsWith('\\clearpage') ||
    trimmed.startsWith('\\newpage') ||
    trimmed.startsWith('\\vspace')
  ) {
    return { kind: 'generic', html: '', isHiddenCommand: true };
  }

  // Auto-generated tables of contents
  if (
    trimmed.includes('\\tableofcontents') ||
    trimmed.includes('\\listoffigures') ||
    trimmed.includes('\\listoftables')
  ) {
    const label = trimmed.includes('\\tableofcontents')
      ? 'DAFTAR ISI'
      : trimmed.includes('\\listoffigures')
        ? 'DAFTAR GAMBAR'
        : 'DAFTAR TABEL';
    return {
      kind: 'toc',
      html: `<div class="vm-auto-box"><strong>${label}</strong><span>Dihasilkan otomatis saat Compile</span></div>`,
    };
  }

  // Bibliography command
  if (
    trimmed.includes('\\tabulatexPrintBibliography') ||
    trimmed.includes('\\bibliography{') ||
    trimmed.includes('\\printbibliography')
  ) {
    return {
      kind: 'bibliography',
      html: `<div class="vm-auto-box"><strong>DAFTAR PUSTAKA</strong><span>Memuat entri dari Reference Library (.bib) saat Compile</span></div>`,
    };
  }

  // Titlepage / Cover
  if (trimmed.startsWith('\\begin{titlepage}')) {
    let body = trimmed
      .replace(/^\\begin\{titlepage\}/, '')
      .replace(/\\end\{titlepage\}$/, '');
    body = body
      .replace(/\\begin\{singlespace\}/g, '')
      .replace(/\\end\{singlespace\}/g, '')
      .replace(/\\centering\b/g, '');
    body = expandMetadataMacros(body, metadata);

    // Render \includegraphics inside titlepage (e.g. university logo)
    body = body.replace(
      /\\includegraphics(?:\[[^\]]*\])?\{([^}]+)\}/g,
      (_, imgPath: string) => {
        const url = figureUrls[imgPath.trim()];
        return url
          ? `<div class="vm-cover-logo"><img src="${url}" alt="Logo" /></div>`
          : `<div class="vm-cover-logo-ph">${escapeHtml(imgPath.trim())}</div>`;
      }
    );

    const rendered = renderCoverBodyHtml(body);
    return { kind: 'titlepage', html: rendered };
  }

  // Center environment
  if (trimmed.startsWith('\\begin{center}')) {
    const inner = trimmed
      .replace(/^\\begin\{center\}/, '')
      .replace(/\\end\{center\}$/, '')
      .trim();
    return {
      kind: 'center',
      html: `<div class="vm-centered-block">${renderCoverBodyHtml(expandMetadataMacros(inner, metadata))}</div>`,
    };
  }

  // Standalone tabular (e.g. signature block on Lembar Pengesahan)
  if (trimmed.startsWith('\\begin{tabular}')) {
    const expanded = expandMetadataMacros(trimmed, metadata);
    const match = expanded.match(/\\begin\{tabular\}\{[^{}]*(?:\{[^{}]*\}[^{}]*)*\}([\s\S]*?)\\end\{tabular\}/);
    if (match) {
      const rows = match[1]
        .split(/\\\\(?:\[[^\]]*\])?/)
        .map((r) => r.trim())
        .filter(Boolean);
      const htmlRows = rows
        .map((row) => {
          const cells = row
            .split('&')
            .map((c) => `<td>${renderInlineTexToHtml(c.trim(), metadata)}</td>`)
            .join('');
          return `<tr>${cells}</tr>`;
        })
        .join('');
      return {
        kind: 'signature',
        html: `<table class="vm-signature-table"><tbody>${htmlRows}</tbody></table>`,
      };
    }
  }

  return {
    kind: 'generic',
    html: renderInlineTexToHtml(trimmed, metadata),
  };
}

function renderCoverBodyHtml(raw: string): string {
  let s = raw;
  // Convert \vfill and \vspace into visual spacing markers
  s = s.replace(/\\vfill\b/g, '\n__VFILL__\n');
  s = s.replace(/\\vspace\*?\{[^}]*\}/g, '\n__VSPACE__\n');

  // Handle grouped typography blocks like {\Large\bfseries ... \par}
  s = s.replace(/\{\\Large\\bfseries\s*([\s\S]*?)\}/g, (_, inner: string) => {
    return `<div class="vm-cover-xl">${formatTextSegment(inner.trim())}</div>`;
  });
  s = s.replace(/\{\\large\\bfseries\s*([\s\S]*?)\}/g, (_, inner: string) => {
    return `<div class="vm-cover-lg">${formatTextSegment(inner.trim())}</div>`;
  });
  s = s.replace(/\{\\normalsize\s*([\s\S]*?)\}/g, (_, inner: string) => {
    return `<div class="vm-cover-md">${formatTextSegment(inner.trim())}</div>`;
  });
  s = s.replace(/\{\\bfseries\s*([\s\S]*?)\}/g, (_, inner: string) => {
    return `<div class="vm-cover-bold">${formatTextSegment(inner.trim())}</div>`;
  });

  // Format remaining plain lines that weren't inside HTML tags
  const lines = s
    .split('\n')
    .map((l) => l.trim())
    .filter(Boolean);

  return lines
    .map((line) => {
      if (line === '__VFILL__') return '<div class="vm-cover-vfill"></div>';
      if (line === '__VSPACE__') return '<div class="vm-cover-vspace"></div>';
      if (line.startsWith('<div ')) return line;
      return `<div class="vm-cover-line">${formatTextSegment(line)}</div>`;
    })
    .join('\n');
}

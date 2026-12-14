import type { Locale } from './i18n';
import { translate } from './i18n';

export interface SlashMenuItem {
  id: string;
  labelEn: string;
  labelId: string;
  aliases: string[];
  category: 'heading' | 'text' | 'list' | 'media' | 'ref';
  buildSnippet: (locale: Locale) => string;
}

export const SLASH_MENU_ITEMS: SlashMenuItem[] = [
  {
    id: 'chapter',
    labelEn: 'Chapter Heading (H1)',
    labelId: 'Judul Bab (H1)',
    aliases: ['h1', 'bab', 'chapter'],
    category: 'heading',
    buildSnippet: (l) => `\\chapter{${translate(l, 'snippet.chapter')}}`,
  },
  {
    id: 'section',
    labelEn: 'Section Heading (H2)',
    labelId: 'Subbab (H2)',
    aliases: ['h2', 'section', 'subbab'],
    category: 'heading',
    buildSnippet: (l) => `\\section{${translate(l, 'snippet.section')}}`,
  },
  {
    id: 'subsection',
    labelEn: 'Subsection Heading (H3)',
    labelId: 'Sub-subbab (H3)',
    aliases: ['h3', 'subsection'],
    category: 'heading',
    buildSnippet: (l) => `\\subsection{${translate(l, 'snippet.subsection')}}`,
  },
  {
    id: 'subsubsection',
    labelEn: 'Sub-subsection (H4)',
    labelId: 'Bagian (H4)',
    aliases: ['h4', 'subsubsection'],
    category: 'heading',
    buildSnippet: (l) => `\\subsubsection{${translate(l, 'snippet.subsubsection')}}`,
  },
  {
    id: 'paragraph',
    labelEn: 'Paragraph',
    labelId: 'Paragraf',
    aliases: ['p', 'text', 'paragraf'],
    category: 'text',
    buildSnippet: (l) => translate(l, 'snippet.paragraph'),
  },
  {
    id: 'bullet_list',
    labelEn: 'Bulleted List',
    labelId: 'Daftar Berbutir',
    aliases: ['ul', 'list', 'itemize', 'daftar'],
    category: 'list',
    buildSnippet: (l) =>
      `\\begin{itemize}[noitemsep]\n  \\item ${translate(l, 'snippet.listItem1')}\n  \\item ${translate(l, 'snippet.listItem2')}\n\\end{itemize}`,
  },
  {
    id: 'numbered_list',
    labelEn: 'Numbered List',
    labelId: 'Daftar Bernomor',
    aliases: ['ol', 'enumerate', 'nomor'],
    category: 'list',
    buildSnippet: (l) =>
      `\\begin{enumerate}[noitemsep]\n  \\item ${translate(l, 'snippet.listItem1')}\n  \\item ${translate(l, 'snippet.listItem2')}\n\\end{enumerate}`,
  },
  {
    id: 'quote',
    labelEn: 'Block Quote',
    labelId: 'Kutipan Blok',
    aliases: ['quote', 'kutipan'],
    category: 'text',
    buildSnippet: (l) => `\\begin{quote}\n  ${translate(l, 'snippet.paragraph')}\n\\end{quote}`,
  },
  {
    id: 'figure',
    labelEn: 'Figure',
    labelId: 'Gambar (Figure)',
    aliases: ['gambar', 'fig', 'image', 'figure'],
    category: 'media',
    buildSnippet: (l) =>
      `\\begin{figure}[htbp]\n  \\centering\n  \\includegraphics[width=0.78\\textwidth]{figures/gambar.png}\n  \\caption{${translate(l, 'snippet.figureCaption')}}\n  \\label{fig:baru}\n\\end{figure}`,
  },
  {
    id: 'table',
    labelEn: 'Table',
    labelId: 'Tabel',
    aliases: ['tabel', 'table'],
    category: 'media',
    buildSnippet: (l) =>
      `\\begin{table}[htbp]\n  \\centering\n  \\caption{${translate(l, 'snippet.tableCaption')}}\n  \\label{tab:baru}\n  \\begin{singlespace}\n  \\begin{tabular}{@{}ll@{}}\n    \\toprule\n    Col 1 & Col 2 \\\\\n    \\midrule\n    A & B \\\\\n    \\bottomrule\n  \\end{tabular}\n  \\end{singlespace}\n\\end{table}`,
  },
  {
    id: 'equation',
    labelEn: 'Equation',
    labelId: 'Persamaan (Equation)',
    aliases: ['rumus', 'eq', 'math', 'equation'],
    category: 'media',
    buildSnippet: () => `\\begin{equation}\n  \\label{eq:baru}\n  E = mc^2\n\\end{equation}`,
  },
  {
    id: 'align',
    labelEn: 'Aligned Equations',
    labelId: 'Persamaan Sejajar (Align)',
    aliases: ['align', 'rumus'],
    category: 'media',
    buildSnippet: () => `\\begin{align}\n  y &= mx + c \\\\\n  a^2 + b^2 &= c^2\n\\end{align}`,
  },
  {
    id: 'citation',
    labelEn: 'Citation',
    labelId: 'Sitasi',
    aliases: ['sitasi', 'cite'],
    category: 'ref',
    buildSnippet: () => `\\cite{}`,
  },
  {
    id: 'crossref',
    labelEn: 'Cross-reference',
    labelId: 'Referensi Silang',
    aliases: ['ref', 'rujukan'],
    category: 'ref',
    buildSnippet: () => `\\ref{}`,
  },
  {
    id: 'footnote',
    labelEn: 'Footnote',
    labelId: 'Catatan Kaki',
    aliases: ['footnote', 'catatan'],
    category: 'text',
    buildSnippet: (l) => `\\footnote{${translate(l, 'snippet.paragraph')}}`,
  },
  {
    id: 'abbreviation',
    labelEn: 'Abbreviation (\\ac)',
    labelId: 'Singkatan (\\ac)',
    aliases: ['singkatan', 'acro', 'abbr'],
    category: 'ref',
    buildSnippet: () => `\\ac{}`,
  },
  {
    id: 'pagebreak',
    labelEn: 'Page Break',
    labelId: 'Pindah Halaman',
    aliases: ['newpage', 'pagebreak', 'halaman'],
    category: 'text',
    buildSnippet: () => `\\newpage`,
  },
  {
    id: 'raw',
    labelEn: 'Raw LaTeX Block',
    labelId: 'Blok LaTeX Mentah',
    aliases: ['raw', 'latex'],
    category: 'text',
    buildSnippet: () => `% Raw LaTeX\n`,
  },
];

export function filterSlashMenu(query: string): SlashMenuItem[] {
  const q = query.trim().toLowerCase();
  if (!q) return SLASH_MENU_ITEMS;
  return SLASH_MENU_ITEMS.filter(
    (item) =>
      item.labelEn.toLowerCase().includes(q) ||
      item.labelId.toLowerCase().includes(q) ||
      item.aliases.some((a) => a.includes(q))
  );
}

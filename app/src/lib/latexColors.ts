/**
 * Named xcolor / LaTeX colors mapped to CSS hex for live swatches & Visual Mode rendering.
 */
export const LATEX_NAMED_COLORS: Record<string, string> = {
  black: '#1a1a1a',
  darkgray: '#404040',
  gray: '#808080',
  lightgray: '#bfbfbf',
  white: '#ffffff',
  red: '#d63031',
  green: '#27ae60',
  blue: '#2980b9',
  cyan: '#00a8cc',
  magenta: '#c03997',
  yellow: '#f1c40f',
  orange: '#e67e22',
  purple: '#8e44ad',
  violet: '#7d5fff',
  teal: '#16a085',
  olive: '#7f8c2d',
  brown: '#8b5a2b',
  pink: '#e88ca5',
  lime: '#7bed9f',
  navy: '#1e3799',
  maroon: '#800000',
};

export interface DetectedColorToken {
  label: string;
  cssColor: string;
  model: 'named' | 'hex' | 'rgb';
  start: number;
  end: number;
  line: number;
}

/**
 * Resolve a LaTeX color specification (named color, HTML hex, or RGB triplet) into a valid CSS color.
 */
export function resolveLatexColor(spec: string, model?: string): string | null {
  const clean = spec.trim();
  const m = (model ?? '').trim().toLowerCase();

  if (m === 'html' || /^#?[0-9a-fA-F]{6}$/.test(clean) || /^#?[0-9a-fA-F]{3}$/.test(clean)) {
    const hex = clean.startsWith('#') ? clean : `#${clean}`;
    if (/^#([0-9a-fA-F]{3}|[0-9a-fA-F]{6})$/.test(hex)) {
      return hex;
    }
  }

  if (m === 'rgb') {
    const parts = clean.split(',').map((p) => Number(p.trim()));
    if (parts.length === 3 && parts.every((n) => !Number.isNaN(n))) {
      // LaTeX `rgb` uses 0..1 floats; `RGB` uses 0..255 ints
      const isFloat = model === 'rgb' && parts.every((n) => n >= 0 && n <= 1);
      const [r, g, b] = isFloat
        ? parts.map((n) => Math.round(n * 255))
        : parts.map((n) => Math.max(0, Math.min(255, Math.round(n))));
      return `rgb(${r}, ${g}, ${b})`;
    }
  }

  const rgbFn = clean.match(/^rgb\(\s*(\d{1,3})\s*,\s*(\d{1,3})\s*,\s*(\d{1,3})\s*\)$/i);
  if (rgbFn) {
    return `rgb(${rgbFn[1]}, ${rgbFn[2]}, ${rgbFn[3]})`;
  }

  const lower = clean.toLowerCase();
  if (lower in LATEX_NAMED_COLORS) {
    return LATEX_NAMED_COLORS[lower];
  }

  return null;
}

export function cssColorToHex(css: string): string {
  if (css.startsWith('#')) {
    if (css.length === 4) {
      return `#${css[1]}${css[1]}${css[2]}${css[2]}${css[3]}${css[3]}`;
    }
    return css.slice(0, 7);
  }
  const m = css.match(/rgb\(\s*(\d+)\s*,\s*(\d+)\s*,\s*(\d+)\s*\)/i);
  if (m) {
    const hex = (n: string) => Number(n).toString(16).padStart(2, '0');
    return `#${hex(m[1])}${hex(m[2])}${hex(m[3])}`;
  }
  return '#1a1a1a';
}

/**
 * Scan a LaTeX or style file for color declarations, \textcolor, \color, hyperref colors,
 * hex codes, and rgb(...) values so Source Mode can display live color swatches.
 */
export function detectColorsInSource(source: string): DetectedColorToken[] {
  const results: DetectedColorToken[] = [];
  const seenRanges = new Set<string>();

  const add = (label: string, cssColor: string, model: DetectedColorToken['model'], start: number, end: number) => {
    const key = `${start}:${end}`;
    if (seenRanges.has(key)) return;
    seenRanges.add(key);
    const line = source.slice(0, start).split('\n').length;
    results.push({ label, cssColor, model, start, end, line });
  };

  // 1. \textcolor[HTML]{RRGGBB} or \color[HTML]{RRGGBB} or \definecolor{name}{HTML}{RRGGBB}
  const htmlRe = /\\(?:textcolor|color|definecolor\{[^}]+\})\[?(?:HTML|\{HTML\})\]?\{([0-9a-fA-F]{6})\}/g;
  for (const m of source.matchAll(htmlRe)) {
    const hex = m[1];
    const css = resolveLatexColor(hex, 'HTML');
    if (css && m.index !== undefined) {
      const valStart = m.index + m[0].lastIndexOf(hex);
      add(`#${hex.toUpperCase()}`, css, 'hex', valStart, valStart + hex.length);
    }
  }

  // 2. \textcolor[RGB]{r,g,b} or \definecolor{name}{RGB}{r,g,b}
  const rgbMacroRe = /\\(?:textcolor|color|definecolor\{[^}]+\})\[?(?:RGB|\{RGB\})\]?\{(\s*\d{1,3}\s*,\s*\d{1,3}\s*,\s*\d{1,3}\s*)\}/g;
  for (const m of source.matchAll(rgbMacroRe)) {
    const val = m[1];
    const css = resolveLatexColor(val, 'RGB');
    if (css && m.index !== undefined) {
      const valStart = m.index + m[0].lastIndexOf(val);
      add(`RGB(${val.trim()})`, css, 'rgb', valStart, valStart + val.length);
    }
  }

  // 3. \textcolor{named} or \color{named}
  const namedMacroRe = /\\(?:textcolor|color)\{([a-zA-Z]+)\}/g;
  for (const m of source.matchAll(namedMacroRe)) {
    const name = m[1];
    const css = resolveLatexColor(name);
    if (css && m.index !== undefined) {
      const valStart = m.index + m[0].lastIndexOf(name);
      add(name, css, 'named', valStart, valStart + name.length);
    }
  }

  // 4. hyperref keys: linkcolor=black, citecolor=blue, urlcolor=teal
  const hyperRe = /\b(linkcolor|citecolor|urlcolor|filecolor)\s*=\s*([a-zA-Z]+)/g;
  for (const m of source.matchAll(hyperRe)) {
    const name = m[2];
    const css = resolveLatexColor(name);
    if (css && m.index !== undefined) {
      const valStart = m.index + m[0].lastIndexOf(name);
      add(`${m[1]}=${name}`, css, 'named', valStart, valStart + name.length);
    }
  }

  // 5. Raw #RRGGBB or rgb(r,g,b) literals anywhere in the document
  const rawHexRe = /#([0-9a-fA-F]{6})\b/g;
  for (const m of source.matchAll(rawHexRe)) {
    if (m.index !== undefined) {
      add(m[0], m[0], 'hex', m.index, m.index + m[0].length);
    }
  }

  const rawRgbRe = /\brgb\(\s*\d{1,3}\s*,\s*\d{1,3}\s*,\s*\d{1,3}\s*\)/gi;
  for (const m of source.matchAll(rawRgbRe)) {
    const css = resolveLatexColor(m[0]);
    if (css && m.index !== undefined) {
      add(m[0], css, 'rgb', m.index, m.index + m[0].length);
    }
  }

  results.sort((a, b) => a.start - b.start);
  return results;
}

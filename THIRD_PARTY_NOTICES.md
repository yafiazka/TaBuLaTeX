# Third-party notices and credits

TaBuLaTeX is built on the work of many people. This page credits the projects it depends on and explains how each one is used. The full license text of every component compiled or bundled into the app is in **THIRD_PARTY_LICENSES.md**. That file ships inside every installer and is attached to every [GitHub Release](https://github.com/yafiazka/TaBuLaTeX/releases).

TaBuLaTeX's own code is licensed under GPL-3.0-or-later (see [LICENSE](LICENSE)). The components below keep their own licenses.

## TeX and LaTeX

TaBuLaTeX is an editor for LaTeX documents. It does not reimplement TeX or LaTeX: it uses the engine and packages listed below.

| Project | Authors | License | How TaBuLaTeX uses it |
|---|---|---|---|
| [TeX](https://tug.org/) | Donald E. Knuth | Knuth's TeX license (free to use; modified programs must not be called "TeX") | The typesetting system underneath every Compile |
| [LaTeX](https://www.latex-project.org/) | Leslie Lamport and the LaTeX Project Team | [LaTeX Project Public License (LPPL) 1.3c](https://www.latex-project.org/lppl/) | The document format TaBuLaTeX reads and writes. LaTeX itself is downloaded at Compile time (see below) and is not changed. |
| [XeTeX](https://tug.org/xetex/) | Jonathan Kew, Khaled Hosny and contributors | MIT (X11) | The Unicode TeX engine that Tectonic is derived from |
| [Tectonic](https://tectonic-typesetting.github.io/) | The Tectonic Project contributors | MIT | Compiled into TaBuLaTeX as a library; turns a Project into a PDF |
| [TeX Live](https://tug.org/texlive/) and [CTAN](https://ctan.org/) packages | Their respective authors | Each package's own license (most use the LPPL; fonts use the OFL, GUST Font License or similar) | **Not shipped with TaBuLaTeX.** Tectonic downloads the packages a document needs from the Tectonic bundle (built from TeX Live) and caches them on the user's computer. |

Templates and the example Project load these CTAN packages, credited to their authors as listed on each CTAN page: [`amsmath`](https://ctan.org/pkg/amsmath), [`amsfonts`](https://ctan.org/pkg/amsfonts), [`babel`](https://ctan.org/pkg/babel), [`booktabs`](https://ctan.org/pkg/booktabs), [`caption`](https://ctan.org/pkg/caption), [`enumitem`](https://ctan.org/pkg/enumitem), [`fancyhdr`](https://ctan.org/pkg/fancyhdr), [`fontspec`](https://ctan.org/pkg/fontspec), [`geometry`](https://ctan.org/pkg/geometry), [`graphicx`](https://ctan.org/pkg/graphicx), [`hyperref`](https://ctan.org/pkg/hyperref), [`microtype`](https://ctan.org/pkg/microtype), [`setspace`](https://ctan.org/pkg/setspace), [`titlesec`](https://ctan.org/pkg/titlesec). The Format Profile falls back to the **TeX Gyre Termes** font (GUST e-foundry, GUST Font License) when Times New Roman is not installed. Times New Roman is a system font and is not distributed with TaBuLaTeX.

LaTeX color names offered in the editor (for example `darkgray`, `magenta`) follow the naming of the [`xcolor`](https://ctan.org/pkg/xcolor) package by Uwe Kern. The on-screen preview colors are TaBuLaTeX's own approximations.

**Trademarks.** TeX is a trademark of the American Mathematical Society. TaBuLaTeX is an independent project. It is not affiliated with or endorsed by the American Mathematical Society, the LaTeX Project, the TeX Users Group, Overleaf or Microsoft.

## Native libraries linked into the engine

Release builds link these C/C++ libraries statically, so Tectonic works without any installation. They are built from source with [vcpkg](https://vcpkg.io/), and their full license texts are in THIRD_PARTY_LICENSES.md.

| Library | License |
|---|---|
| [ICU](https://icu.unicode.org/) | Unicode License v3 |
| [FreeType](https://freetype.org/) | FreeType License (FTL). Portions of this software are copyright © The FreeType Project (www.freetype.org). All rights reserved. |
| [HarfBuzz](https://harfbuzz.github.io/) | MIT ("Old MIT") |
| [Graphite2](https://graphite.sil.org/) | LGPL-2.1-or-later, MPL-2.0 or GPL-2.0-or-later (used under LGPL-2.1-or-later) |
| [Fontconfig](https://www.freedesktop.org/wiki/Software/fontconfig/) | MIT-style |
| [libpng](http://www.libpng.org/), [zlib](https://zlib.net/), [Expat](https://libexpat.github.io/), [bzip2](https://sourceware.org/bzip2/), [Brotli](https://github.com/google/brotli) | libpng, zlib, MIT, bzip2 and MIT licenses respectively |

## Application framework and editor

| Project | License | Use |
|---|---|---|
| [Tauri](https://tauri.app/) | MIT or Apache-2.0 | Desktop application shell |
| [Svelte](https://svelte.dev/) | MIT | User interface |
| [Tiptap](https://tiptap.dev/) and [ProseMirror](https://prosemirror.net/) | MIT | Visual Mode editing |
| [CodeMirror](https://codemirror.net/) | MIT | Source Mode editing |
| [PDF.js](https://mozilla.github.io/pdf.js/) | Apache-2.0 | PDF Drawer |
| [KaTeX](https://katex.org/) | MIT | Math preview in Visual Mode |
| [Lucide](https://lucide.dev/) | ISC | Icons |

The Rust crates and npm packages that TaBuLaTeX depends on (several hundred) are listed with their authors and licenses in THIRD_PARTY_LICENSES.md.

## Fonts

| Font | Designer | License |
|---|---|---|
| [Bodoni Moda](https://fonts.google.com/specimen/Bodoni+Moda) | Owen Earl (indestructible type*) | SIL Open Font License 1.1 |
| [DM Sans](https://fonts.google.com/specimen/DM+Sans) | Colophon Foundry, Jonny Pinhorn, Indian Type Foundry | SIL Open Font License 1.1 |
| [JetBrains Mono](https://www.jetbrains.com/lp/mono/) | JetBrains | SIL Open Font License 1.1 |

The fonts are bundled through [Fontsource](https://fontsource.org/) (MIT).

## Design

The visual design follows [DESIGN.md](DESIGN.md), adapted from ["Notebook Tabs"](https://designmd.app/library/notebook-tabs) by [designmd.app](https://designmd.app). It is licensed under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).

## Missing something?

If you find a component that is not credited correctly, please [open an issue](https://github.com/yafiazka/TaBuLaTeX/issues). We will fix it.

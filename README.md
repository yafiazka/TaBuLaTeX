# TaBuLaTeX

**A free, open-source desktop LaTeX editor where you write straight into the page.**

TaBuLaTeX is built for students writing a thesis proposal or thesis (*proposal* / *skripsi*) in LaTeX. You type into a paper-like page and drop into the code only when you need to. Your work is always kept as plain `.tex` files that also open in Overleaf or any other editor.

> **Status: early preview.** Expect rough edges. Please report problems in [Issues](../../issues).

## Download

Get the installer for your computer from the [latest release](../../releases/latest). No TeX installation and no developer tools are needed.

| System | File |
|---|---|
| macOS 13 or later, Apple Silicon (M1 and later) | `TaBuLaTeX_<version>_macos-apple-silicon.dmg` |
| macOS 13 or later, Intel | `TaBuLaTeX_<version>_macos-intel.dmg` |
| Windows 10/11 (recommended) | `TaBuLaTeX_<version>_windows-x64-setup.exe` |
| Windows 10/11 (for IT / labs) | `TaBuLaTeX_<version>_windows-x64.msi` |

The installers are not code-signed yet, so the first launch needs one extra click. The release notes explain how.

## Planned features

- **Visual Mode**: write in a rendered page: chapters, lists, footnotes, figures, tables, equations, citations and cross-references.
- **Source Mode**: full LaTeX code editing, one keystroke away (`⌘E` / `Ctrl+E`).
- **Your files stay yours**: only the parts you edit are rewritten. Anything TaBuLaTeX does not understand is left exactly as written.
- **No TeX install needed**: a bundled [Tectonic](https://tectonic-typesetting.github.io/) engine compiles your PDF and fetches only the packages it needs.
- **Notebook tabs**: each chapter or section file is a coloured tab on the edge of the page.
- **Easy figures**: drag, drop or paste an image to get a complete figure with caption and label.
- **References**: manage your `.bib`, add a reference by pasting a DOI or ISBN, and cite with fuzzy search.
- **Contextual prompts**: the keys that work for whatever you are editing show up as you go, like button prompts in a game.
- **Templates**: a generic Indonesian thesis template, plus import of your university's own.
- **English and Bahasa Indonesia** UI, on Windows and macOS.

## Example: a thesis Project

When you create a Project you choose a **Blank Project** (just `main.tex`) or a ready-made **Proposal** or **Skripsi** Template. Templates give you the folders, files and formatting below, so you only have to write.

```
skripsi-<nama>/
├─ main.tex                      # Main File: class, style, metadata, order of Section Files
├─ metadata.tex                  # Title, name, NIM, study programme, supervisors, year
├─ references.bib                # Reference Library
├─ style/
│  └─ format.sty                 # Format Profile: margins, fonts, spacing, numbering, captions
├─ front/                        # Front Matter            → cream Tabs
│  ├─ cover.tex  pengesahan.tex  pernyataan.tex
│  ├─ abstrak.tex  abstract.tex  kata-pengantar.tex
│  └─ daftar.tex                 # table of contents, lists of figures and tables
├─ chapters/                     # Chapters                → mint / lavender / pink / sky Tabs
│  ├─ bab1-pendahuluan.tex
│  ├─ bab2-tinjauan-pustaka.tex
│  ├─ bab3-metodologi.tex
│  ├─ bab4-hasil-pembahasan.tex
│  └─ bab5-penutup.tex
├─ back/                         # Back Matter             → sky Tabs
│  ├─ daftar-pustaka.tex
│  └─ lampiran/lampiran-a.tex
├─ figures/
│  ├─ shared/logo-universitas.png
│  └─ bab3/alur-penelitian.png   # images are saved in the active Chapter's folder
├─ notes/                        # Notes: supervision log, revisions, to-dos
│  └─ bimbingan.md               #   never shown as Tabs, never compiled or exported
└─ build/                        # Compile output (ignored)
```

Only files that the Main File actually uses become Tabs and end up in the PDF. Anything in `notes/` (or matched by your own `exclude` rules) stays out of the page, out of Compile and out of Export, so internal or client documents never clutter your writing.

### Default format (common Indonesian guide; change it in one file)

| Rule | Default |
|---|---|
| Paper & margins | A4; top 4 cm, left 4 cm, bottom 3 cm, right 3 cm |
| Font | Times New Roman 12 pt |
| Line spacing | 1.5 (single for abstract, captions, footnotes, bibliography entries) |
| Paragraph | first-line indent 1 cm, justified |
| Chapter heading | "BAB I" + title, centred, bold, uppercase, 14 pt, new page |
| Numbering | sections 1.1 / 1.1.1; figures "Gambar 3.1" below, tables "Tabel 2.1" above, equations (3.1) |
| Page numbers | i, ii, … for Front Matter; 1, 2, … from BAB I (bottom centre on chapter openings, top right elsewhere) |
| Bibliography | APA 7 (IEEE optional), hanging indent 1 cm |

Every university has its own guide, and yours always wins: edit the values in the Format Profile form or in `style/format.sty`.

## Tech

Rust core and [Tauri 2](https://tauri.app/), with a Svelte 5 UI that uses TipTap for Visual Mode, CodeMirror 6 for Source Mode and pdf.js for the PDF view.

## Build from source

### Prerequisites

- [Rust](https://www.rust-lang.org/tools/install) (stable toolchain)
- [Node.js](https://nodejs.org/) 20+ and npm
- Platform prerequisites for [Tauri 2](https://v2.tauri.app/start/prerequisites/)
- Native libraries for Tectonic on macOS (`brew install pkg-config freetype harfbuzz graphite2 icu4c openssl@3 fontconfig`) or vcpkg on Windows

### Commands

```bash
# Install frontend dependencies
cd app && npm install

# Start the desktop app in development mode (auto-configures native env on macOS)
make dev
# or from app/:
cd app && npm run tauri dev

# Run all Rust and frontend checks + tests
make check
```

## Roadmap

| Milestone | Outcome |
|---|---|
| M0 Foundation | Open a project, edit as code, compile, view the PDF |
| M1 Visual Editor | Write in Visual Mode, with contextual prompts |
| M2 References & Figures | Figures, references, citations, templates |
| M3 Release | Installers for Windows and macOS |

## Project docs

- [Design guide](DESIGN.md)
- [Contributing](CONTRIBUTING.md)

## Contributing

Contributions of every size are welcome: code, templates for your university, translations, design and bug reports. Start with [CONTRIBUTING.md](CONTRIBUTING.md) and look for issues labelled [`good first issue`](../../labels/good%20first%20issue).

## Code signing policy

Windows releases are signed through SignPath Foundation, once the project's application is approved. Free code signing provided by [SignPath.io](https://about.signpath.io), certificate by [SignPath Foundation](https://signpath.org).

Every signed file is built automatically by [GitHub Actions](.github/workflows/release.yml) from the source in this repository. Each release is approved by hand before it is signed.

| Role | Members |
|---|---|
| Committers and reviewers | [yafiazka](https://github.com/yafiazka) |
| Approvers | [yafiazka](https://github.com/yafiazka) |

Contributions from people outside this list are reviewed by a committer before they are merged.

macOS builds are not yet signed by Apple. See the release notes for how to open them.

### Privacy

TaBuLaTeX has no accounts, telemetry or analytics. It connects to the network only when you Compile, to download the TeX/LaTeX packages and fonts your document needs from the Tectonic package bundle. No document content or personal information is sent. It will not transfer any other information to networked systems unless you specifically ask it to.

## License

- **Code**: [GNU General Public License v3.0 or later](LICENSE) (GPL-3.0-or-later). You may use, study, change and share TaBuLaTeX, including commercially, but any distributed version that uses its code must also be released as source code under the GPL.
- **Templates and example Projects** (`templates/`, `examples/`): [MIT No Attribution (MIT-0)](LICENSE-MIT-0). Your thesis is your own work: you do not have to credit TaBuLaTeX or keep any license text in a document made from a Template.
- **[DESIGN.md](DESIGN.md)**: adapted from ["Notebook Tabs"](https://designmd.app/library/notebook-tabs) by [designmd.app](https://designmd.app), licensed under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).
- TaBuLaTeX builds on TeX, LaTeX, XeTeX and [Tectonic](https://tectonic-typesetting.github.io/), plus many open-source libraries and fonts. They keep their own licenses. See [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) for credits. Full license texts ship with every installer and release. TeX is a trademark of the American Mathematical Society.

By contributing, you agree that your contribution is licensed under GPL-3.0-or-later (MIT-0 for Templates and examples).

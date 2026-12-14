# Contributing to TaBuLaTeX

Thanks for helping. TaBuLaTeX is at an early stage, so ideas, templates, translations and design feedback are as valuable as code.

## Before you start

1. Read the [README](README.md). We use the same words everywhere in code, issues and PRs: Project, Main File, Section File, Tab, Visual Mode, Source Mode, Raw Block, Compile, PDF Drawer, Reference, Citation, Figure, Note.
2. UI work follows [DESIGN.md](DESIGN.md).
3. For larger changes (new dependencies, file formats, architecture), open an issue to discuss it first.

## Finding work

- Issues are grouped into **milestones**: M0 Foundation → M1 Visual Editor → M2 References & Figures → M3 Release.
- **Epics** (`type:epic`) contain a checklist of the issues they are made of.
- `good first issue` marks small tasks that need little context. `help wanted` marks tasks the maintainer would love help with.
- `area:*` labels say which part of the app an issue touches.
- Comment on an issue before starting, so two people do not do the same work.

## Workflow

1. Fork, then create a branch named `<issue-number>-short-slug`.
2. Keep PRs focused on one issue and link it (`Closes #12`).
3. Rust: `cargo fmt`, `cargo clippy -- -D warnings`, `cargo test` must pass. Frontend: the lint, type-check and test scripts must pass. (These are set up in M0.)
4. Any change that writes `.tex` or `.bib` files needs a test showing that bytes the user did not edit are left unchanged (ADR 0003).
5. Fill in the PR template, and add screenshots for UI changes.

## Contributing a Template

Use the **Template submission** issue form. Include the university and faculty, the official format guide (link or PDF), and the `.cls`/`.tex` files or a link to them, with a license that allows redistribution.

## Translations

UI strings live in `app/src/lib/i18n/` (`en.json` and `id.json`). To add a new language:

1. Copy `app/src/lib/i18n/en.json` to `app/src/lib/i18n/<locale>.json` (using a BCP 47 language code such as `ja` or `fr`) and translate every value, keeping `{placeholder}` tokens intact.
2. Register the new locale in `app/src/lib/i18n/index.ts` (`Locale` type, `LOCALES` map, and `detectSystemLocale`) and add an option in the Settings modal.
3. Add the new locale to `app/src/lib/i18n/i18n.test.ts` and run `cd app && npm test` — the test suite verifies that no keys or placeholders are missing.

## AI-assisted contributions

You may use AI tools, but you are responsible for reviewing every line you submit. Do not commit AI tool folders or settings.

## Code of Conduct

This project follows the [Contributor Covenant](CODE_OF_CONDUCT.md).

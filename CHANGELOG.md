# Changelog

**English** · [Română](CHANGELOG.ro.md) · [Français](CHANGELOG.fr.md) · [Italiano](CHANGELOG.it.md) · [Español](CHANGELOG.es.md) · [Português](CHANGELOG.pt.md) · [Deutsch](CHANGELOG.de.md) · [Magyar](CHANGELOG.hu.md)

Format: [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) · [SemVer](https://semver.org/).

## [Unreleased]

### Added
- `tactil_core::display`: an emulated six-dot braille display (fixed cell count, panning windows, text drawing of raised dots), `Cell::BLANK`, crate documentation as a library with doc-tests, and `tactil display CELLS TEXT` in the CLI. Eight-dot cells and translation are not included.

### Changed
- CONTRIBUTING, CODE_OF_CONDUCT, SECURITY and CLEANROOM are now complete, single-language documents in all eight languages (they were bilingual English/Romanian).
- README in English, Romanian, French, Italian, Spanish, Portuguese, German and Hungarian: new “Planned scope” section (derived from `docs/issues/`) and ISO dates.

### Added
- Workspace skeleton (0.1.0-alpha.1): `tactil-core` with a tested starting module, `tactil-cli`, CI, contributor documents and the first ten tasks (`docs/issues/`).

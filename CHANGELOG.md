# Changelog

**English** · [Română](CHANGELOG.ro.md) · [Français](CHANGELOG.fr.md) · [Italiano](CHANGELOG.it.md) · [Español](CHANGELOG.es.md) · [Português](CHANGELOG.pt.md) · [Deutsch](CHANGELOG.de.md) · [Magyar](CHANGELOG.hu.md)

Format: [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) · [SemVer](https://semver.org/).

## [Unreleased]

- fff-kit 1.8.5: bara de zoom nu mai acoperă controale; anularea importului și sincronizarea nu mai pierd date.

## [0.1.0-alpha.2] - 2026-12-26

### Added
- `tactil check-update`: asks GitHub (the releases, or the tags when there is none) whether a newer version exists. Only when you run it, through the system `curl`, after saying that `api.github.com` will see your IP address; nothing is downloaded or installed.

### Changed
- Published page: canonical address, sharing tags (Open Graph, Twitter card), structured data (JSON-LD), a referrer policy, `robots.txt` and `sitemap.xml`.
- CONTRIBUTING, CODE_OF_CONDUCT, SECURITY and CLEANROOM are now complete, single-language documents in all eight languages (they were bilingual English/Romanian).
- README in English, Romanian, French, Italian, Spanish, Portuguese, German and Hungarian: new “Planned scope” section (derived from `docs/issues/`) and ISO dates.

### Fixed
- `scripts/sync-version.py` now recomputes the Content-Security-Policy hashes of the page after stamping the version inside its script, so a version bump no longer blocks the page script (and `--check` reports a stale hash).

## [0.1.0-alpha.1] - 2026-11-18

### Added
- Workspace skeleton (0.1.0-alpha.1): `tactil-core` with a tested starting module, `tactil-cli`, CI, contributor documents and the first ten tasks (`docs/issues/`).

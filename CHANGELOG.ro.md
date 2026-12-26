# Jurnal de modificări

[English](CHANGELOG.md) · **Română** · [Français](CHANGELOG.fr.md) · [Italiano](CHANGELOG.it.md) · [Español](CHANGELOG.es.md) · [Português](CHANGELOG.pt.md) · [Deutsch](CHANGELOG.de.md) · [Magyar](CHANGELOG.hu.md)

Format: [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) · [SemVer](https://semver.org/).

## [Nelansat]

## [0.1.0-alpha.2] - 2026-12-26

### Adăugat
- `tactil check-update`: întreabă GitHub (lista de release-uri sau, dacă nu există, de tag-uri) dacă există o versiune mai nouă. Doar la cerere, prin `curl` din sistem, după ce anunță că `api.github.com` vede adresa IP; nu descarcă și nu instalează nimic.

### Modificat
- CONTRIBUTING, CODE_OF_CONDUCT, SECURITY și CLEANROOM sunt acum documente complete, într-o singură limbă, în toate cele opt limbi (înainte erau bilingve engleză/română).
- README în engleză, română, franceză, italiană, spaniolă, portugheză, germană și maghiară: secțiune nouă „Domeniu planificat” (derivată din `docs/issues/`) și date ISO.

### Remediat
- `scripts/sync-version.py` recalculează hash-urile Content-Security-Policy ale paginii după ce ștampilează versiunea în scriptul ei, ca o creștere de versiune să nu mai blocheze scriptul paginii (`--check` semnalează un hash rămas în urmă).

## [0.1.0-alpha.1] - 2026-11-18

### Adăugat
- Schelet de workspace (0.1.0-alpha.1): `tactil-core` cu un modul de pornire testat, `tactil-cli`, CI, documente pentru contribuitori și primele zece sarcini (`docs/issues/`).

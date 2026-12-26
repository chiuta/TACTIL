# TACTIL — Strat de ieșire tactilă: formate braille (BRF, Unicode), afișaje, embosere, vibrații pe ecran tactil; folosește louis-rs pentru traducere.

[English](README.md) · **Română** · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [中文](README.zh.md)

Versiune: 0.1.0-alpha.2 · Ultima actualizare: 2026-12-26

🌐 https://tactil.chiuta.ro

## Stare

Schelet timpuriu (pre-alfa): workspace-ul se compilează, iar testele trec în CI. Fiecare funcție planificată este o sarcină deschisă în `docs/issues/`.

## Domeniu planificat

- Celule braille cu șase și opt puncte, cu fiecare caracter BRF asociat setului lui de puncte și documentat într-un tabel.
- Așezare în pagină: celule pe rând, rânduri pe pagină și mutare la capăt de rând fără a despărți un grup de celule.
- Scriitor BRF cu salt de pagină (form feed) și terminații de rând configurabile, plus un scriitor PEF (Portable Embosser Format).
- Backend-uri opționale: text în celule prin `louis-rs` și ieșire pe afișaj braille prin BRLTTY/BrlAPI.
- Model de temporizare a vibrațiilor pe ecran tactil (nucleul ATINGERE) și grafică tactilă din imagini raster.

Nimic din asta nu este implementat încă: fiecare punct este o sarcină deschisă în `docs/issues/`.

## Compilare și testare

```bash
cargo test --workspace
cargo run -p tactil-cli -- brf ABC
```

`tactil check-update` întreabă `api.github.com` dacă există o versiune mai nouă. Rulează doar la cerere, nu descarcă și nu instalează nimic și folosește `curl` din sistem; GitHub vede adresa IP.

## Contribuie

Citește `CONTRIBUTING.md`, alege o sarcină etichetată `good first issue` din `docs/issues/` și deschide un pull request. Nicio contribuție nu e prea mică: un rând de tabel, un test sau o traducere contează.

## Implementare independentă

Scrisă pornind de la specificații publice și manuale; nu s-a copiat cod sursă de la terți (vezi `CLEANROOM.md`).

<!-- fff:quality:start -->
## Calitate și securitate

**Lighthouse** (2026-12-18; v12.8.2; emulare mobilă, server local fără compresie): performanță 97 · accesibilitate 100 · bune practici 100 · SEO 92.

Scorurile au fost măsurate pe un server local fără compresie; pe alte servere rezultatele pot diferi.

**Pagina de calitate în direct:** adăugați `?calitate` la adresa paginii (sau `#calitate` după ea) pentru a vedea cercurile scorurilor, verificările de performanță măsurate în propriul browser și verificările de securitate (HTTPS, Content-Security-Policy, cookie-uri, gazde ale terților și altele).

- **Content-Security-Policy:** pagina declară o politică strictă pentru scripturi, care nu permite nici `unsafe-inline`, nici `unsafe-eval`.
- **Nicio conexiune externă declarată:** pagina nu declară nicio gazdă către care să se conecteze (egress: none).
- **Raportarea vulnerabilităților:** vezi `SECURITY.md`.
- **Actualizări ale dependențelor:** Dependabot este activat (`.github/dependabot.yml`).

Detaliile ultimelor verificări (formatare, linting, teste, audit al dependențelor) se găsesc în README-ul principal.
<!-- fff:quality:end -->

## Licență

Apache-2.0 — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Sprijin

Trade-free: fără urmărire, fără reclame. Dacă ți-e de folos, poți sprijini autorul: https://buymeacoffee.com/echo.of.the.strings

# TACTIL — Palpa eliga tavolo: brajlaj formatoj (BRF, Unicode), ekranoj, embosiloj, vibrado de tuŝekrano; uzas louis-rs por traduko.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · **Esperanto** · [Latina](README.la.md)

Versio: 0.1.0-alpha.1 · Laste ĝisdatigita: 22 novembro 2026

🌐 https://tactil.chiuta.ro

## Stato

Frua skeleto (antaŭ-alfa): la laborspaco konstruiĝas kaj la testoj trapasas en CI. Ĉiu planita funkcio estas malferma tasko en `docs/issues/`.

## Planita amplekso

- Sespunktaj kaj ok-punktaj brajlaj ĉeloj, kie ĉiu BRF-signo estas mapita al sia punktaro kaj dokumentita en tabelo.
- Paĝa aranĝo: ĉeloj por linio, linioj por paĝo kaj vortopaŝo, kiu neniam disigas ĉelgrupon.
- BRF-skribilo kun paĝorompoj per paĝoŝanĝa signo kaj agordeblaj linifinoj, plus PEF-skribilo (Portable Embosser Format).
- Nedevigaj malantaŭaj moduloj: teksto al ĉeloj per `louis-rs` kaj eligo al brajla ekrano per BRLTTY/BrlAPI.
- Temporegula modelo de tuŝekrana vibrado (la kerno de ATINGERE) kaj palpa grafiko el rastrumaj bildoj.

Nenio el tio estas ankoraŭ realigita: ĉiu punkto estas malferma tasko en `docs/issues/`.

## Konstrui kaj testi

```bash
cargo test --workspace
cargo run -p tactil-cli -- brf ABC
```

## Kontribui

Legu `CONTRIBUTING.md`, elektu taskon markitan `good first issue` el `docs/issues/` kaj malfermu pull request. Neniu kontribuo estas tro malgranda: tabellinio, testo aŭ traduko validas.

## Sendependa realigo

Verkita laŭ publikaj specifoj kaj lernolibroj; neniu fontkodo de triaj partioj estas kopiita (vidu `CLEANROOM.md`).

## Licenco

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Subteno

Trade-free: sen spurado, sen reklamoj. Se ĝi utilas, vi povas subteni la aŭtoron: https://buymeacoffee.com/echo.of.the.strings

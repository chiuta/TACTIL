# TACTIL — Hmatová výstupná vrstva: formáty Braillovho písma (BRF, Unicode), displeje, tlačiarne Braillovho písma, vibrácie dotykovej obrazovky; na preklad používa louis-rs.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · **Slovenčina** · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [中文](README.zh.md)

Verzia: 0.1.0-alpha.1 · Posledná aktualizácia: 2026-11-22

🌐 https://tactil.chiuta.ro

## Stav

Raná kostra (pre-alpha): pracovný priestor (workspace) sa zostaví a testy v CI prechádzajú. Každá plánovaná funkcia je otvorená úloha v `docs/issues/`.

## Plánovaný rozsah

- Šesť- a osembodové bunky Braillovho písma; každý znak BRF je priradený k svojej množine bodov a zdokumentovaný v tabuľke.
- Rozloženie strany: počet buniek v riadku, počet riadkov na strane a zalamovanie slov, ktoré nikdy nerozdelí skupinu buniek.
- Zapisovač BRF so zlomami strán form feed a nastaviteľnými koncami riadkov, ako aj zapisovač PEF (Portable Embosser Format).
- Voliteľné backendy: prevod textu na bunky cez `louis-rs` a výstup na braillovský displej cez BRLTTY/BrlAPI.
- Model časovania vibrácií dotykovej obrazovky (jadro ATINGERE) a hmatová grafika z rastrových obrázkov.

Nič z toho ešte nie je implementované: každá položka je otvorená úloha v `docs/issues/`.

## Zostavenie a testovanie

```bash
cargo test --workspace
cargo run -p tactil-cli -- brf ABC
```

## Prispievanie

Prečítajte si `CONTRIBUTING.md`, vyberte úlohu s označením `good first issue` v `docs/issues/` a otvorte pull request. Žiadny príspevok nie je príliš malý: riadok tabuľky, test alebo preklad sa rátajú.

## Nezávislá implementácia

Napísané na základe verejných špecifikácií a učebníc; nebol skopírovaný žiadny zdrojový kód tretích strán (pozri `CLEANROOM.md`).

<!-- fff:quality:start -->
## Kvalita a bezpečnosť

**Lighthouse** (2026-12-18; v12.8.2; emulácia mobilného zariadenia, lokálny server bez kompresie): výkon 97 · dostupnosť 100 · osvedčené postupy 100 · SEO 92.

Skóre bolo namerané na lokálnom serveri bez kompresie; na iných serveroch sa výsledky môžu líšiť.

**Živá stránka o kvalite:** pridajte k adrese stránky `?calitate` (alebo za ňu `#calitate`), aby ste videli kruhy so skóre, kontroly výkonu merané vo vašom vlastnom prehliadači a bezpečnostné kontroly (HTTPS, Content-Security-Policy, cookies, servery tretích strán a ďalšie).

- **Content-Security-Policy:** stránka deklaruje prísnu politiku pre skripty, ktorá nepovoľuje ani `unsafe-inline`, ani `unsafe-eval`.
- **Nie sú deklarované žiadne externé spojenia:** stránka nedeklaruje žiadne odchádzajúce servery (egress: none).
- **Hlásenie zraniteľností:** pozri `SECURITY.md`.
- **Aktualizácie závislostí:** Dependabot je zapnutý (`.github/dependabot.yml`).

Podrobnosti o posledných kontrolách (formátovanie, linting, testy, audit závislostí) sú v hlavnom README.
<!-- fff:quality:end -->

## Licencia

Apache-2.0 — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Podpora

Trade-free: bez sledovania a reklám. Ak je to pre vás užitočné, môžete autora podporiť: https://buymeacoffee.com/echo.of.the.strings

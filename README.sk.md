# TACTIL — Hmatová výstupná vrstva: formáty Braillovho písma (BRF, Unicode), displeje, embosery, vibrácie dotykovej obrazovky; na preklad používa louis-rs.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · **Slovenčina** · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Verzia: 0.1.0-alpha.1 · Posledná aktualizácia: 22. novembra 2026

🌐 https://tactil.chiuta.ro

## Stav

Skorá kostra (pre-alfa): pracovný priestor sa zostavuje a testy v CI prechádzajú. Každá plánovaná funkcia je otvorená úloha v `docs/issues/`.

## Plánovaný rozsah

- Šesť- a osembodové Braillove bunky, pričom každý znak BRF je namapovaný na svoju množinu bodov a zdokumentovaný v tabuľke.
- Rozloženie strany: buniek na riadok, riadkov na stranu a zalamovanie slov, ktoré nikdy nerozdelí skupinu buniek.
- Zapisovač BRF so zlomami strán znakom posunu strany a nastaviteľnými koncami riadkov, ako aj zapisovač PEF (Portable Embosser Format).
- Voliteľné backendy: text na bunky cez `louis-rs` a výstup na Braillov displej cez BRLTTY/BrlAPI.
- Model časovania vibrácií dotykovej obrazovky (jadro ATINGERE) a hmatová grafika z rastrových obrázkov.

Nič z toho zatiaľ nie je implementované: každá položka je otvorená úloha v `docs/issues/`.

## Zostavenie a testovanie

```bash
cargo test --workspace
cargo run -p tactil-cli -- brf ABC
```

## Prispievanie

Prečítajte si `CONTRIBUTING.md`, vyberte si úlohu označenú `good first issue` z `docs/issues/` a otvorte pull request. Žiadny príspevok nie je príliš malý: riadok tabuľky, test alebo preklad sa počíta.

## Nezávislá implementácia

Napísané podľa verejných špecifikácií a učebníc; nebol skopírovaný žiadny zdrojový kód tretích strán (pozri `CLEANROOM.md`).

## Licencia

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Podpora

Trade-free: bez sledovania, bez reklám. Ak je to užitočné, môžete autora podporiť: https://buymeacoffee.com/echo.of.the.strings

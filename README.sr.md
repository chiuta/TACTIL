# TACTIL — Тактилни излазни слој: формати брајеве азбуке (BRF, Unicode), дисплеји, ембосери, вибрација екрана осетљивог на додир; за превођење користи louis-rs.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · **Српски** · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Верзија: 0.1.0-alpha.1 · Последње ажурирање: 22. новембар 2026.

🌐 https://tactil.chiuta.ro

## Стање

Рани костур (пре-алфа): радни простор се гради, а тестови пролазе у CI-ју. Свака планирана функција је отворени задатак у `docs/issues/`.

## Планирани обим

- Шесто- и осмотачкасте брајеве ћелије, при чему је сваки BRF знак пресликан у свој скуп тачака и документован у табели.
- Распоред странице: ћелија по реду, редова по страници и прелом речи који никада не раздваја групу ћелија.
- BRF писац са прелазима на нову страницу знаком за померање листа и подесивим крајевима редова, као и PEF (Portable Embosser Format) писац.
- Необавезне позадинске компоненте: текст у ћелије преко `louis-rs` и излаз на брајев дисплеј преко BRLTTY/BrlAPI.
- Модел временских параметара вибрације екрана осетљивог на додир (језгро ATINGERE) и тактилна графика из растерских слика.

Ништа од овога још није имплементирано: свака ставка је отворени задатак у `docs/issues/`.

## Изградња и тестирање

```bash
cargo test --workspace
cargo run -p tactil-cli -- brf ABC
```

## Допринос

Прочитајте `CONTRIBUTING.md`, изаберите задатак означен са `good first issue` из `docs/issues/` и отворите pull request. Ниједан допринос није премали: ред у табели, тест или превод се рачунају.

## Независна имплементација

Написано на основу јавних спецификација и уџбеника; ниједан туђи изворни код није копиран (видети `CLEANROOM.md`).

## Лиценца

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Подршка

Trade-free: без праћења, без реклама. Ако је корисно, можете подржати аутора: https://buymeacoffee.com/echo.of.the.strings

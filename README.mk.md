# TACTIL — Тактилен излезен слој: формати на брајот (BRF, Unicode), дисплеи, ембосери, вибрации на екран на допир; за превод користи louis-rs.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · **Македонски** · [Esperanto](README.eo.md) · [Latina](README.la.md)

Верзија: 0.1.0-alpha.1 · Последно ажурирање: 22 ноември 2026

🌐 https://tactil.chiuta.ro

## Состојба

Рана скелетна верзија (пред-алфа): работниот простор се гради и тестовите поминуваат во CI. Секоја планирана функција е отворена задача во `docs/issues/`.

## Планиран опсег

- Брајови ќелии со шест и осум точки, при што секој BRF знак е прикажан во сопствен збир на точки и документиран во табела.
- Распоред на страница: ќелии по ред, редови по страница и прекин на зборови што никогаш не ја дели групата ќелии.
- BRF записувач со прекини на страници со знак за нова страница и конфигурабилни завршетоци на редови, плус PEF (Portable Embosser Format) записувач.
- Изборни позадински компоненти: текст во ќелии преку `louis-rs` и излез на брајов дисплеј преку BRLTTY/BrlAPI.
- Модел на времето на вибрации на екран на допир (јадрото на ATINGERE) и тактилна графика од растерски слики.

Ништо од ова сѐ уште не е имплементирано: секоја ставка е отворена задача во `docs/issues/`.

## Градење и тестирање

```bash
cargo test --workspace
cargo run -p tactil-cli -- brf ABC
```

## Придонесете

Прочитајте го `CONTRIBUTING.md`, изберете задача означена со `good first issue` од `docs/issues/` и отворете pull request. Ниеден придонес не е премал: ред во табела, тест или превод се бројат.

## Независна имплементација

Напишано според јавни спецификации и учебници; не е копиран никаков изворен код од трети лица (видете `CLEANROOM.md`).

## Лиценца

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Поддршка

Trade-free: без следење, без реклами. Ако ви е корисно, можете да го поддржите авторот: https://buymeacoffee.com/echo.of.the.strings

# TACTIL — Тактилен изходен слой: формати на Брайл (BRF, Unicode), дисплеи, ембосери, вибрация на сензорния екран; за превод използва louis-rs.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · **Български** · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Версия: 0.1.0-alpha.1 · Последна актуализация: 22 ноември 2026 г.

🌐 https://tactil.chiuta.ro

## Състояние

Ранен скелет (пре-алфа): работното пространство се компилира, а тестовете минават в CI. Всяка планирана функция е отворена задача в `docs/issues/`.

## Планиран обхват

- Шест- и осемточкови клетки на Брайл, като всеки BRF знак е съпоставен със своя набор от точки и документиран в таблица.
- Оформление на страницата: клетки на ред, редове на страница и пренасяне на думи, което никога не разделя група клетки.
- BRF записвач с прекъсвания на страниците със знак за нова страница и настройваеми краища на редовете, както и PEF (Portable Embosser Format) записвач.
- Незадължителни бекенди: текст към клетки чрез `louis-rs` и изход към брайлов дисплей чрез BRLTTY/BrlAPI.
- Модел на времето за вибрация на сензорния екран (ядрото ATINGERE) и тактилна графика от растерни изображения.

Нищо от това още не е реализирано: всяка точка е отворена задача в `docs/issues/`.

## Компилиране и тестване

```bash
cargo test --workspace
cargo run -p tactil-cli -- brf ABC
```

## Принос

Прочетете `CONTRIBUTING.md`, изберете задача с етикет `good first issue` от `docs/issues/` и отворете pull request. Никой принос не е твърде малък: ред в таблица, тест или превод също се броят.

## Независима реализация

Написано по публични спецификации и учебници; не е копиран никакъв чужд изходен код (вижте `CLEANROOM.md`).

## Лиценз

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Подкрепа

Trade-free: без проследяване, без реклами. Ако е полезно, можете да подкрепите автора: https://buymeacoffee.com/echo.of.the.strings

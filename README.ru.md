# TACTIL — Тактильный слой вывода: форматы Брайля (BRF, Unicode), дисплеи, эмбоссеры, вибрация сенсорного экрана; для перевода использует louis-rs.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · **Русский** · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Версия: 0.1.0-alpha.1 · Последнее обновление: 22 ноября 2026

🌐 https://tactil.chiuta.ro

## Статус

Ранний каркас (пре-альфа): рабочее пространство собирается, тесты проходят в CI. Каждая запланированная возможность — открытая задача в `docs/issues/`.

## Планируемый объём

- Шести- и восьмиточечные ячейки Брайля, где каждый символ BRF сопоставлен с набором точек и задокументирован в таблице.
- Вёрстка страницы: ячеек в строке, строк на странице и перенос слов, который никогда не разрывает группу ячеек.
- Запись BRF с разрывами страниц символом перевода страницы и настраиваемыми концами строк, а также запись PEF (Portable Embosser Format).
- Необязательные бэкенды: текст в ячейки через `louis-rs` и вывод на брайлевский дисплей через BRLTTY/BrlAPI.
- Модель временных параметров вибрации сенсорного экрана (ядро ATINGERE) и тактильная графика из растровых изображений.

Ничего из этого пока не реализовано: каждый пункт — открытая задача в `docs/issues/`.

## Сборка и тестирование

```bash
cargo test --workspace
cargo run -p tactil-cli -- brf ABC
```

## Участие в разработке

Прочитайте `CONTRIBUTING.md`, выберите задачу с меткой `good first issue` в `docs/issues/` и откройте pull request. Любой вклад важен: строка таблицы, тест или перевод — всё засчитывается.

## Независимая реализация

Написано по публичным спецификациям и учебникам; сторонний исходный код не копировался (см. `CLEANROOM.md`).

## Лицензия

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Поддержка

Trade-free: без слежки, без рекламы. Если это полезно, вы можете поддержать автора: https://buymeacoffee.com/echo.of.the.strings

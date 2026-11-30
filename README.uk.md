# TACTIL — Тактильний вихідний рівень: формати Брайля (BRF, Unicode), дисплеї, ембосери, вібрація сенсорного екрана; для перекладу використовує louis-rs.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · **Українська** · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Версія: 0.1.0-alpha.1 · Останнє оновлення: 22 листопада 2026

🌐 https://tactil.chiuta.ro

## Стан

Ранній каркас (пре-альфа): робочий простір збирається, а тести проходять у CI. Кожна запланована функція — відкрите завдання в `docs/issues/`.

## Запланований обсяг

- Шести- та восьмикрапкові комірки Брайля, де кожен символ BRF зіставлено з набором крапок і задокументовано в таблиці.
- Розмітка сторінки: комірок у рядку, рядків на сторінці та перенесення слів, що ніколи не розриває групу комірок.
- Записувач BRF із розривами сторінок символом переведення сторінки та настроюваними кінцями рядків, а також записувач PEF (Portable Embosser Format).
- Необов'язкові бекенди: текст у комірки через `louis-rs` і виведення на брайлівський дисплей через BRLTTY/BrlAPI.
- Модель часових параметрів вібрації сенсорного екрана (ядро ATINGERE) і тактильна графіка з растрових зображень.

Нічого з цього ще не реалізовано: кожен пункт — відкрите завдання в `docs/issues/`.

## Збирання й тестування

```bash
cargo test --workspace
cargo run -p tactil-cli -- brf ABC
```

## Участь у розробці

Прочитайте `CONTRIBUTING.md`, оберіть завдання з позначкою `good first issue` у `docs/issues/` і відкрийте pull request. Жоден внесок не є надто малим: рядок таблиці, тест чи переклад — усе зараховується.

## Незалежна реалізація

Написано за публічними специфікаціями та підручниками; жодного стороннього вихідного коду не скопійовано (див. `CLEANROOM.md`).

## Ліцензія

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Підтримка

Trade-free: без стеження, без реклами. Якщо це корисно, ви можете підтримати автора: https://buymeacoffee.com/echo.of.the.strings

# TACTIL — Тактилна выходна верства: формати Брайлового письма (BRF, Unicode), дисплеї, ембосеры, вібрація сензоровой образовкы; про переклад хоснує louis-rs.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · **Русиньскый язык** · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Верзія: 0.1.0-alpha.1 · Остатня актуалізація: 22. новембра 2026

🌐 https://tactil.chiuta.ro

## Стан

Ранній скелет (пре-алфа): робочій простір ся будує, а тесты проходять в CI. Кажда планована функція є отвореным дїлом в `docs/issues/`.

## Планованый обсяг

- Шестьбодковы и осемьбодковы Брайловы коміркы, де кажды знак BRF є привязаный ку своїй сумі бодів и задокументованый в таблічцї.
- Розложіня сторінкы: комірок на рядок, рядків на сторінку и переношіня слов, котре николи не роздїлює ґрупу комірок.
- Записувач BRF з переломами сторінок знаком посуву сторінкы и наставлюваными кінцями рядків, а теж записувач PEF (Portable Embosser Format).
- Додатковы бекенды: текст до комірок через `louis-rs` и выход на брайлёвый дисплей через BRLTTY/BrlAPI.
- Модел часованя вібрації сензоровой образовкы (ядро ATINGERE) и тактилна графіка з растровых образів.

Ніч з того іщі не є реалізована: кажда позіція є отвореным дїлом в `docs/issues/`.

## Будованя и тестованя

```bash
cargo test --workspace
cargo run -p tactil-cli -- brf ABC
```

## Участь

Прочітайте `CONTRIBUTING.md`, выберьте дїло з познаков `good first issue` з `docs/issues/` и отворьте pull request. Жаден внесок не є заменшый: рядок таблічкы, тест або переклад ся рахують.

## Незалежна реалізація

Написане на основі публічных специфікацій и підручників; жаден чуджій жрідловый код не быв скопірованый (відь `CLEANROOM.md`).

## Ліценція

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Підтримка

Trade-free: без слїдованя, без реклам. Єслі є про вас хосенне, можете підперти автора: https://buymeacoffee.com/echo.of.the.strings

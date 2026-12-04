# TACTIL — Temas çıqış qatlamı: Brayl şekilleri (BRF, Unicode), ekranlar, qabartma yazıcılar, temas ekranınıñ titreşimi; tercime içün louis-rs qullana.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · **Qırımtatarca** · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Sürüm: 0.1.0-alpha.1 · Soñki yañartuv: 2026 senesi noyabrniñ 22

🌐 https://tactil.chiuta.ro

## Vaziyet

Erte iskelet (pre-alfa): çalışma sahası quruldı ve testler CI'de keçe. Planlanğan er bir imkân `docs/issues/` içinde açıq bir vazifedir.

## Planlanğan çerçeve

- Altı ve sekiz noqtalı Brayl hücreleri; er BRF işareti öz noqta toplamına bağlanğan ve cedvelde tasvirlengen.
- Sayfa tertibi: satırdaki hücre sanı, sayfadaki satır sanı ve hücre toparını asla bölmegen söz köçürüvi.
- Sayfa kesilmesi içün form-feed ve sazlanabilir satır soñları olğan BRF yazıcısı, ayrıca PEF (Portable Embosser Format) yazıcısı.
- İhtiyariy arqa uçlar: `louis-rs` vastasınen metinden hücrelerge çevirüv ve BRLTTY/BrlAPI vastasınen Brayl ekranına çıqış.
- Temas ekranı titreşim vaqıt modeli (ATINGERE özegi) ve raster resimlerden temas grafikası.

Bularnıñ hiç biri daa tatbiq etilmedi: er bir madde `docs/issues/` içinde açıq bir vazifedir.

## Qurmaq ve sınamaq

```bash
cargo test --workspace
cargo run -p tactil-cli -- brf ABC
```

## Hisse qoşuñız

`CONTRIBUTING.md` dosyasını oquñız, `docs/issues/` içinden `good first issue` etiketli bir vazife saylañız ve pull request açıñız. Hiç bir hisse pek kiçik degil: cedvel satırı, test yaki tercime de sayıla.

## Serbest tatbiqat

Açıq tesvirnameler ve derslikler esasında yazılğan; üçünci taraflarnıñ hiç bir qaynaq kodu köçürilmegen (bk. `CLEANROOM.md`).

## Ruhset

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Destek

Trade-free: közetüv yoq, reklama yoq. Faydalı olsa, muarrirni destekleyebilirsiñiz: https://buymeacoffee.com/echo.of.the.strings

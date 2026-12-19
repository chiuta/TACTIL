# TACTIL — Tapintható kimeneti réteg: braille formátumok (BRF, Unicode), kijelzők, nyomtatók, érintőképernyős rezgés; a fordításhoz a louis-rs-t használja.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · **Magyar** · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [中文](README.zh.md)

Verzió: 0.1.0-alpha.1 · Utolsó frissítés: 2026-11-22

🌐 https://tactil.chiuta.ro

## Állapot

Korai váz (pre-alfa): a workspace lefordul, a tesztek a CI-ben lefutnak. Minden tervezett funkció nyitott feladat a `docs/issues/` mappában.

## Tervezett terjedelem

- Hat- és nyolcpontos braille-cellák, minden BRF-karakter a saját ponthalmazához rendelve és táblázatban dokumentálva.
- Oldalelrendezés: cella soronként, sor oldalanként és szóközi törés, amely sosem vág szét cellacsoportot.
- BRF-író oldaltöréssel (form feed) és beállítható sorvégekkel, valamint PEF-író (Portable Embosser Format).
- Opcionális háttérmodulok: szöveg cellákká a `louis-rs`-sel, és kimenet braille-sorra BRLTTY/BrlAPI-n át.
- Érintőképernyős rezgésidőzítési modell (az ATINGERE magja) és tapintható grafika raszterképekből.

Ezek közül még semmi sincs megvalósítva: minden pont nyitott feladat a `docs/issues/` mappában.

## Fordítás és tesztelés

```bash
cargo test --workspace
cargo run -p tactil-cli -- brf ABC
```

## Közreműködés

Olvasd el a `CONTRIBUTING.md` fájlt, válassz egy `good first issue` címkéjű feladatot a `docs/issues/` mappából, és nyiss pull requestet. Nincs túl kicsi hozzájárulás: egy táblázatsor, egy teszt vagy egy fordítás is számít.

## Független megvalósítás

Nyilvános specifikációk és tankönyvek alapján íródott; harmadik fél forráskódját nem másoltuk (lásd `CLEANROOM.md`).

<!-- fff:quality:start -->
## Minőség és biztonság

**Lighthouse** (2026-12-18; v12.8.2; mobil emuláció, tömörítés nélküli helyi szerver): teljesítmény 97 · akadálymentesség 100 · ajánlott eljárások 100 · SEO 92.

A pontszámokat tömörítés nélküli helyi szerveren mértük; más szervereken az eredmények eltérhetnek.

**Élő minőségoldal:** adja hozzá az oldal címéhez a `?calitate` részt (vagy utána a `#calitate` részt), hogy lássa a pontszámgyűrűket, a saját böngészőjében mért teljesítményellenőrzéseket és a biztonsági ellenőrzéseket (HTTPS, Content-Security-Policy, sütik, harmadik felek szerverei és más).

- **Content-Security-Policy:** az oldal szigorú szabályzatot deklarál a szkriptekre, amely sem az `unsafe-inline`, sem az `unsafe-eval` használatát nem engedi.
- **Nincs deklarált külső kapcsolat:** az oldal nem deklarál kimenő szervereket (egress: none).
- **Sebezhetőségek jelentése:** lásd a `SECURITY.md` fájlt.
- **Függőségfrissítések:** a Dependabot be van kapcsolva (`.github/dependabot.yml`).

A legutóbbi ellenőrzések (formázás, linting, tesztek, függőségi audit) részletei a fő README-ben találhatók.
<!-- fff:quality:end -->

## Licenc

Apache-2.0 — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Támogatás

Trade-free: nincs követés, nincs reklám. Ha hasznos számodra, támogathatod a szerzőt: https://buymeacoffee.com/echo.of.the.strings

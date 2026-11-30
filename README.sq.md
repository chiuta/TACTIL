# TACTIL — Shtresa e daljes me prekje: formate Brajli (BRF, Unicode), ekrane, embosera, dridhje e ekranit me prekje; përdor louis-rs për përkthim.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · **Shqip** · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Versioni: 0.1.0-alpha.1 · Përditësuar së fundi: 22 nëntor 2026

🌐 https://tactil.chiuta.ro

## Gjendja

Skelet i hershëm (para-alfa): hapësira e punës ndërtohet dhe testet kalojnë në CI. Çdo veçori e planifikuar është një detyrë e hapur te `docs/issues/`.

## Fusha e planifikuar

- Qeliza Brajli me gjashtë dhe tetë pika, ku çdo karakter BRF është lidhur me grupin e vet të pikave dhe dokumentuar në një tabelë.
- Faqosja: qeliza për rresht, rreshta për faqe dhe thyerje fjalësh që nuk e ndan kurrë një grup qelizash.
- Shkrues BRF me ndarje faqesh me karakterin e kalimit të faqes dhe fund rreshtash të konfigurueshëm, plus një shkrues PEF (Portable Embosser Format).
- Pjesë opsionale të prapme: tekst në qeliza përmes `louis-rs` dhe dalje në ekran Brajli përmes BRLTTY/BrlAPI.
- Model kohëzimi i dridhjes së ekranit me prekje (thelbi i ATINGERE) dhe grafikë me prekje nga imazhe raster.

Asnjëra nga këto nuk është zbatuar ende: çdo pikë është një detyrë e hapur te `docs/issues/`.

## Ndërtimi dhe testimi

```bash
cargo test --workspace
cargo run -p tactil-cli -- brf ABC
```

## Kontribuo

Lexo `CONTRIBUTING.md`, zgjidh një detyrë me etiketën `good first issue` nga `docs/issues/` dhe hap një pull request. Asnjë kontribut nuk është shumë i vogël: një rresht tabele, një test ose një përkthim llogaritet.

## Zbatim i pavarur

Shkruar nga specifikime publike dhe tekste mësimore; nuk është kopjuar asnjë kod burimor i palëve të treta (shih `CLEANROOM.md`).

## Licenca

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Mbështetje

Trade-free: pa gjurmim, pa reklama. Nëse të vlen, mund ta mbështesësh autorin: https://buymeacoffee.com/echo.of.the.strings

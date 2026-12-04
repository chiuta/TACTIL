# TACTIL — Taktilni izlazni sloj: formati Brailleova pisma (BRF, Unicode), zasloni, embosseri, vibracija zaslona osjetljivog na dodir; za prevođenje koristi louis-rs.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · **Hrvatski** · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Verzija: 0.1.0-alpha.1 · Posljednje ažuriranje: 22. studenoga 2026.

🌐 https://tactil.chiuta.ro

## Stanje

Rani kostur (pre-alfa): radni prostor se gradi, a testovi prolaze u CI-ju. Svaka planirana značajka otvoreni je zadatak u `docs/issues/`.

## Planirani opseg

- Šesto- i osmotočkaste Brailleove ćelije, pri čemu je svaki BRF znak preslikan na svoj skup točaka i dokumentiran u tablici.
- Raspored stranice: ćelija po retku, redaka po stranici i prijelom riječi koji nikada ne razdvaja skupinu ćelija.
- BRF pisač s prijelomima stranica znakom za pomak stranice i podesivim krajevima redaka, te PEF (Portable Embosser Format) pisač.
- Neobavezne pozadinske komponente: tekst u ćelije putem `louis-rs` i izlaz na brailleov zaslon putem BRLTTY/BrlAPI.
- Model vremenskih parametara vibracije zaslona osjetljivog na dodir (jezgra ATINGERE) i taktilna grafika iz rasterskih slika.

Ništa od ovoga još nije implementirano: svaka stavka otvoreni je zadatak u `docs/issues/`.

## Izgradnja i testiranje

```bash
cargo test --workspace
cargo run -p tactil-cli -- brf ABC
```

## Doprinos

Pročitajte `CONTRIBUTING.md`, odaberite zadatak označen s `good first issue` iz `docs/issues/` i otvorite pull request. Nijedan doprinos nije premalen: redak tablice, test ili prijevod se računa.

## Neovisna implementacija

Napisano prema javnim specifikacijama i udžbenicima; nije kopiran nikakav tuđi izvorni kod (vidi `CLEANROOM.md`).

## Licencija

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Podrška

Trade-free: bez praćenja, bez reklama. Ako vam je korisno, možete podržati autora: https://buymeacoffee.com/echo.of.the.strings

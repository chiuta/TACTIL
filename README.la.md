# TACTIL — Stratum exitus tactile: formae Braillianae (BRF, Unicode), ostenta, impressores tactiles, vibratio screni tactilis; louis-rs ad translationem adhibet.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · **Latina**

Versio: 0.1.0-alpha.1 · Postremo renovatum: a. d. X Kal. Dec. MMXXVI

🌐 https://tactil.chiuta.ro

## Status

Rudimentum primum (ante-alpha): spatium operis aedificatur et probationes in CI transeunt. Quaeque functio destinata est negotium apertum in `docs/issues/`.

## Ambitus destinatus

- Cellae Braillianae sex et octo punctorum, ubi quisque character BRF ad suum punctorum copiam refertur et in tabula describitur.
- Dispositio paginae: cellae in linea, lineae in pagina et fractio verborum quae numquam coetum cellarum dividit.
- Scriptor BRF cum paginarum interruptionibus per notam transitus paginae et finibus linearum configurabilibus, itemque scriptor PEF (Portable Embosser Format).
- Partes posteriores optionales: textus in cellas per `louis-rs` et exitus ad ostentum Braillianum per BRLTTY/BrlAPI.
- Exemplar temporum vibrationis screni tactilis (nucleus ATINGERE) et graphica tactilis ex imaginibus rastris.

Nihil horum nondum perfectum est: quaeque res est negotium apertum in `docs/issues/`.

## Aedificare et probare

```bash
cargo test --workspace
cargo run -p tactil-cli -- brf ABC
```

## Conferre

Lege `CONTRIBUTING.md`, elige negotium titulo `good first issue` notatum ex `docs/issues/` et pull request aperi. Nulla collatio nimis parva est: versus tabulae, probatio vel translatio numeratur.

## Exsecutio independens

Ex publicis specificationibus et libris scholasticis scripta; nullus codex fontis tertiorum exscriptus est (vide `CLEANROOM.md`).

## Licentia

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Subsidium

Trade-free: sine vestigatione, sine publicitate. Si utile est, auctorem iuvare potes: https://buymeacoffee.com/echo.of.the.strings

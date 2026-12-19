# TACTIL — Taktilno sloj vaš o output: braille formatura (BRF, Unicode), displeji, embosera, vibracija pe touch-ekrano; labarel e louis-rs vaš o boldipen.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · **Romani čhib** · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [中文](README.zh.md)

Versija: 0.1.0-alpha.1 · Agorutno nevjaripen: 2026-11-22

🌐 https://tactil.chiuta.ro

## Statuso

Anglune skeleto (pre-alpha): o workspace kerdjol (build) thaj e testura nakhen ande CI. Sako planuimi funkcija si jekh putardi buti ande `docs/issues/`.

## So si planuime

- Braille celule vaš šov thaj oxto punktura; sako BRF karakteri si mapirime pe peskero set punktongo thaj dokumentuime ande jekh tabla.
- Layout e paginako: celule ande sako linija, linije ande sako pagina thaj word wrap so či ulavel jekh grupa celulongi.
- BRF writer le form-feed phagimenca e pagininengere thaj le linijengere agorenca so šaj konfigurin pes, thaj vi jekh PEF (Portable Embosser Format) writer.
- Opcionale back-endura: o tekst ande celule prekal `louis-rs`, thaj o output pe braille-displej prekal BRLTTY/BrlAPI.
- Modelo e vibracijako (timing) pe touch-ekrano (o nukleo ATINGERE) thaj taktilno grafika katar raster patretura.

Khanči katar kava naj inke implementuime: sako punkto si jekh putardi buti ande `docs/issues/`.

## Keripen thaj testura

```bash
cargo test --workspace
cargo run -p tactil-cli -- brf ABC
```

## Kontribucija

Genen `CONTRIBUTING.md`, alosaren jekh buti le etiketa `good first issue` ande `docs/issues/` thaj putaren jekh pull request. Nijekh kontribucija naj but cikni: jekh linija ande tabla, jekh test vaj jekh boldipen si kontribucija.

## Korkori implementacija

Ramome katar publikone specifikacije thaj katar sikavne lila; nijekh avrutno kodo či si kopirime (dikh `CLEANROOM.md`).

<!-- fff:quality:start -->
## Kvaliteta thaj sigurnost

**Lighthouse** (2026-12-18; v12.8.2; mobilni emulacija, lokalno servero bi kompresija): performanca 97 · pristupnost 100 · lače praktike 100 · SEO 92.

E skorura sas mesurime pe lokalno servero bi kompresija; pe aver serverura e rezultatura šaj si aver.

**Dživdi pagina e kvalitetaki:** thoven `?calitate` ande adresa e paginaki (vaj `#calitate` ando agor) te dikhen e skorura ande krugura, e performancake verifikimata mesurime ando tumaro brauzero thaj e sigurnostiake verifikimata (HTTPS, Content-Security-Policy, cookie, serverura e averengere thaj aver).

- **Content-Security-Policy:** e pagina phenel jekh zurali regula vaš e skriptura, so či mukhel ni `unsafe-inline`, ni `unsafe-eval`.
- **Nijekh avrutni konekcija na si phendi:** e pagina či phenel nijekh avruno servero (egress: none).
- **Phenipen vaš e vulnerabilitati:** dikhen `SECURITY.md`.
- **Nevjaripena e dependencengere:** Dependabot si aktivo (`.github/dependabot.yml`).

E detalja e agorutne verifikimengere (formatiripen, linting, testura, audito e dependencengo) si ando glavno README.
<!-- fff:quality:end -->

## Licenca

Apache-2.0 — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Žutipe

Trade-free: bi dikhimasko, bi reklame. Te si tuke util, šaj žutines o autoros: https://buymeacoffee.com/echo.of.the.strings

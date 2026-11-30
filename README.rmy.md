# TACTIL — Tactilo avgjipe sluzhi: braille formati (BRF, Unicode), displeja, embosera, vibracia pe pipimo ekrano; ushtyardyol o louis-rs sar te del.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · **Romani čhib** · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Versia: 0.1.0-alpha.1 · Palutni neve ginadi: 22 novembro 2026

🌐 https://tactil.chiuta.ro

## Stari

Ranno skeleto (pre-alfa): o butyakiro than kerel pes thaj o testuri nakhen ando CI. Sa so si planuime si phandlo butipe ando `docs/issues/`.

## Planuime sikavipe

- Shov- thaj oxto-punctosko braille kutija, kai sa BRF semno si thodo pe leskiro punctosko seto thaj si ramome ande tabela.
- Rigardi e fletyake: kutije pe rig, rigi pe flety thaj phagipe lavengo so ni phagel keci grupa kutijenge.
- BRF ramosardo e flety-phagipenca (form-feed) thaj bishadine agorutne rigengo, thaj PEF (Portable Embosser Format) ramosardo.
- Opcionale back-endi: lil ande kutije prekal `louis-rs`, thaj avgjipe pe braille displeyo prekal BRLTTY/BrlAPI.
- Modelo e vibraciako vakti pe pipimo ekrano (o jilo ATINGERE) thaj tactilo grafika katar raster fotografie.

Chi si kerdo vi jekh katar kava: sa jekh punto si phandlo butipe ando `docs/issues/`.

## Te keres thaj te testines

```bash
cargo test --workspace
cargo run -p tactil-cli -- brf ABC
```

## Te del ajutor

Genen o `CONTRIBUTING.md`, lel jekh butipe sikavdo `good first issue` andar o `docs/issues/` thaj putren pull request. Chi si khonik ajutor ashti cino: jekh rig ande tabela, jekh test vaj jekh pharuvipe sa dikhel pes.

## Korkoro kerdo

Ramome katar publiko specifikacie thaj shkolake lila; chi si ladino vi jekh avrutno kodo (dikh `CLEANROOM.md`).

## Licenca

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Ajutor

Trade-free: bi nashipnasko, bi reklame. Te si tuke del-pes, ashti ajutines o autori: https://buymeacoffee.com/echo.of.the.strings

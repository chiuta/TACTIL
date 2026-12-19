# TACTIL — Hmatová výstupní vrstva: formáty Braillova písma (BRF, Unicode), displeje, tiskárny Braillova písma, vibrace dotykové obrazovky; k překladu používá louis-rs.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · **Čeština** · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [中文](README.zh.md)

Verze: 0.1.0-alpha.1 · Poslední aktualizace: 2026-11-22

🌐 https://tactil.chiuta.ro

## Stav

Raná kostra (pre-alpha): pracovní prostor (workspace) se sestaví a testy v CI procházejí. Každá plánovaná funkce je otevřený úkol v `docs/issues/`.

## Plánovaný rozsah

- Šesti- a osmibodové buňky Braillova písma; každý znak BRF je přiřazen ke své sadě bodů a zdokumentován v tabulce.
- Rozložení stránky: buňky na řádek, řádky na stránku a zalamování slov, které nikdy nerozdělí skupinu buněk.
- Zapisovač BRF se zlomy stránek form feed a nastavitelnými konci řádků a také zapisovač PEF (Portable Embosser Format).
- Volitelné backendy: převod textu na buňky přes `louis-rs` a výstup na braillský displej přes BRLTTY/BrlAPI.
- Model časování vibrací dotykové obrazovky (jádro ATINGERE) a hmatová grafika z rastrových obrázků.

Nic z toho zatím není implementováno: každá položka je otevřený úkol v `docs/issues/`.

## Sestavení a testování

```bash
cargo test --workspace
cargo run -p tactil-cli -- brf ABC
```

## Přispívání

Přečtěte si `CONTRIBUTING.md`, vyberte úkol se štítkem `good first issue` v `docs/issues/` a otevřete pull request. Žádný příspěvek není příliš malý: řádek tabulky, test nebo překlad se počítají.

## Nezávislá implementace

Napsáno na základě veřejných specifikací a učebnic; žádný zdrojový kód třetích stran nebyl zkopírován (viz `CLEANROOM.md`).

<!-- fff:quality:start -->
## Kvalita a bezpečnost

**Lighthouse** (2026-12-18; v12.8.2; emulace mobilního zařízení, místní server bez komprese): výkon 97 · přístupnost 100 · doporučené postupy 100 · SEO 92.

Skóre bylo měřeno na místním serveru bez komprese; na jiných serverech se výsledky mohou lišit.

**Živá stránka o kvalitě:** připojte k adrese stránky `?calitate` (nebo za ni `#calitate`), abyste viděli kruhy se skóre, kontroly výkonu měřené ve vašem vlastním prohlížeči a bezpečnostní kontroly (HTTPS, Content-Security-Policy, cookies, servery třetích stran a další).

- **Content-Security-Policy:** stránka deklaruje přísnou politiku pro skripty, která nepovoluje ani `unsafe-inline`, ani `unsafe-eval`.
- **Nejsou deklarována žádná externí spojení:** stránka nedeklaruje žádné odchozí servery (egress: none).
- **Hlášení zranitelností:** viz `SECURITY.md`.
- **Aktualizace závislostí:** Dependabot je zapnutý (`.github/dependabot.yml`).

Podrobnosti o posledních kontrolách (formátování, linting, testy, audit závislostí) jsou v hlavním README.
<!-- fff:quality:end -->

## Licence

Apache-2.0 — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Podpora

Trade-free: bez sledování a bez reklam. Pokud je to pro vás užitečné, můžete autora podpořit: https://buymeacoffee.com/echo.of.the.strings

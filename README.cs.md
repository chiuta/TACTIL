# TACTIL — Hmatová výstupní vrstva: formáty Braillova písma (BRF, Unicode), displeje, embosery, vibrace dotykové obrazovky; k překladu používá louis-rs.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · **Čeština** · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Verze: 0.1.0-alpha.1 · Poslední aktualizace: 22. listopadu 2026

🌐 https://tactil.chiuta.ro

## Stav

Raná kostra (pre-alfa): pracovní prostor se sestavuje a testy v CI procházejí. Každá plánovaná funkce je otevřený úkol v `docs/issues/`.

## Plánovaný rozsah

- Šesti- a osmibodové Braillovy buňky, přičemž každý znak BRF je namapován na svou množinu bodů a zdokumentován v tabulce.
- Rozvržení stránky: buněk na řádek, řádků na stránku a zalamování slov, které nikdy nerozdělí skupinu buněk.
- Zapisovač BRF se zlomy stránek znakem posunu stránky a nastavitelnými konci řádků a také zapisovač PEF (Portable Embosser Format).
- Volitelné backendy: text na buňky přes `louis-rs` a výstup na Braillův displej přes BRLTTY/BrlAPI.
- Model časování vibrací dotykové obrazovky (jádro ATINGERE) a hmatová grafika z rastrových obrázků.

Nic z toho zatím není implementováno: každá položka je otevřený úkol v `docs/issues/`.

## Sestavení a testování

```bash
cargo test --workspace
cargo run -p tactil-cli -- brf ABC
```

## Přispívání

Přečtěte si `CONTRIBUTING.md`, vyberte si úkol označený `good first issue` z `docs/issues/` a otevřete pull request. Žádný příspěvek není příliš malý: řádek tabulky, test nebo překlad se počítá.

## Nezávislá implementace

Napsáno podle veřejných specifikací a učebnic; nebyl zkopírován žádný zdrojový kód třetích stran (viz `CLEANROOM.md`).

## Licence

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Podpora

Trade-free: bez sledování, bez reklam. Pokud je to užitečné, můžete autora podpořit: https://buymeacoffee.com/echo.of.the.strings

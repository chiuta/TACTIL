# TACTIL — prvních deset úkolů

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · **Čeština** · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Vytvořte je na GitHubu pomocí `scripts/create-issues.sh OWNER/REPO`. Úkol si přivlastníte komentářem u příslušného issue.

1. **Rozšířit testy: každý znak BRF ↔ sada bodů, vypsáno jako tabulka v dokumentaci** — `good first issue`, `tests`, `docs`
   Vygenerujte `docs/BRF-TABLE.md` z kódu a porovnejte s publikovanou tabulkou (uveďte ji).

2. **`Cell` pro osmibodovou brailleovu abecedu (počítačový braille) vedle šestibodového typu** — `good first issue`, `area:core`
   Body 7–8 se mapují na U+2840..U+28FF; šestibodové API ponechte beze změny.

3. **Rozvržení stránky: buňky na řádek a řádky na stránku; zalamování slov, které nikdy nerozdělí skupinu buněk** — `help wanted`, `area:layout`
   Parametry pro běžné velikosti embosserů; testy se vzorovými soubory (golden-file).

4. **Zapisovat soubory BRF s konci stránek (form feed) a konfigurovatelnými konci řádků** — `good first issue`, `area:formats`
   Volba CRLF/LF; zpětný převod se čtečkou BRF; zdokumentujte předpoklady kódování.

5. **Volitelný backend `louis-rs`: text → buňky podle zvolené tabulky** — `help wanted`, `area:translate`
   Za cargo feature; konfigurovatelná cesta k tabulce; bez sítě; test s jednou anglickou a jednou rumunskou tabulkou.

6. **Zapisovač PEF (Portable Embosser Format)** — `help wanted`, `area:formats`
   Řiďte se veřejnou specifikací PEF; výstup validujte proti jejímu schématu v CI.

7. **Model časování vibrací na dotykové obrazovce (jádro ATINGERE)** — `help wanted`, `area:touch`
   Buňka → posloupnost pulzů (trvání, zap/vyp) pro skenující prst; čistá funkce + testy; volání vibrací platformy je mimo rozsah.

8. **Výstup na braillovský řádek přes BRLTTY/BrlAPI (volitelná feature)** — `help wanted`, `area:displays`
   Až po návrhové poznámce; potřebuje testery se skutečným hardwarem — napište, pokud nějaký máte.

9. **Hmatová grafika: rastrový obrázek → mapa vyvýšených bodů s prahováním a ditheringem** — `help wanted`, `area:graphics`
   Velikosti mřížky pro běžné embossery; deterministický výstup; vzorové obrázky generované v testech.

10. **Průvodce přispíváním pro překladové tabulky: posílejte je upstream do liblouis, ne sem** — `good first issue`, `docs`
   Napište `docs/UPSTREAM.md`, který vysvětlí, jak navrhnout tabulku a test projektu liblouis a jak ji TACTIL využívá.

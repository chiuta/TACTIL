# TACTIL — prvých desať úloh

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · **Slovenčina** · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Vytvorte ich na GitHube pomocou `scripts/create-issues.sh OWNER/REPO`. Úlohu si zaberiete komentárom v issue.

1. **Rozšíriť testy: každý znak BRF ↔ množina bodov, vypísané ako tabuľka v dokumentácii** — `good first issue`, `tests`, `docs`
   Vygenerovať `docs/BRF-TABLE.md` z kódu a porovnať s publikovanou tabuľkou (uveďte ju).

2. **`Cell` pre osembodový braille (počítačový braille) popri šesťbodovom type** — `good first issue`, `area:core`
   Body 7–8 sa mapujú na U+2840..U+28FF; API pre šesť bodov ponechať nezmenené.

3. **Rozloženie strany: bunky na riadok a riadky na stranu; zalamovanie slov, ktoré nikdy nerozdelí skupinu buniek** — `help wanted`, `area:layout`
   Parametre pre bežné veľkosti embosserov; testy so zlatými súbormi (golden-file).

4. **Zápis súborov BRF so zalomením strán (form feed) a nastaviteľnými koncami riadkov** — `good first issue`, `area:formats`
   Voľba CRLF/LF; spätná konverzia s čítačkou BRF; zdokumentovať predpoklady o kódovaní.

5. **Voliteľný backend `louis-rs`: text → bunky s vybranou tabuľkou** — `help wanted`, `area:translate`
   Za feature v cargo; cesta k tabuľke nastaviteľná; bez siete; test s jednou anglickou a jednou rumunskou tabuľkou.

6. **Zapisovač PEF (Portable Embosser Format)** — `help wanted`, `area:formats`
   Dodržať verejnú špecifikáciu PEF; výstup validovať voči jej schéme v CI.

7. **Model časovania vibrácií dotykovej obrazovky (jadro ATINGERE)** — `help wanted`, `area:touch`
   Bunka → postupnosť impulzov (trvanie, zap./vyp.) pre skenujúci prst; čistá funkcia + testy; volanie vibrácie platformy je mimo rozsahu.

8. **Výstup na braillovský displej cez BRLTTY/BrlAPI (voliteľná feature)** — `help wanted`, `area:displays`
   Až po návrhovej poznámke; potrebuje testerov so skutočným hardvérom — napíšte, ak nejaký máte.

9. **Hmatová grafika: rastrový obrázok → mapa vyvýšených bodov s prahovaním a ditheringom** — `help wanted`, `area:graphics`
   Veľkosti mriežky pre bežné embossery; deterministický výstup; ukážkové obrázky generované v testoch.

10. **Príručka pre prispievanie prekladových tabuliek: posielať ich upstream do liblouis, nie sem** — `good first issue`, `docs`
   Napísať `docs/UPSTREAM.md`, ktorý vysvetľuje, ako navrhnúť tabuľku a test projektu liblouis a ako ju TACTIL využíva.

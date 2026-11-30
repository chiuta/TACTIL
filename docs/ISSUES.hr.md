# TACTIL — prvih deset zadataka

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · **Hrvatski** · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Izradite ih na GitHubu pomoću `scripts/create-issues.sh OWNER/REPO`. Komentirajte issue da biste ga preuzeli.

1. **Proširiti testove: svaki BRF znak ↔ skup točaka, ispisano kao tablica u dokumentaciji** — `good first issue`, `tests`, `docs`
   Generirati `docs/BRF-TABLE.md` iz kôda i usporediti s objavljenom tablicom (navesti je).

2. **`Cell` za osmotočkasto Brailleovo pismo (računalni Braille) uz šesttočkasti tip** — `good first issue`, `area:core`
   Točke 7–8 preslikavaju se na U+2840..U+28FF; šesttočkasti API ostaje nepromijenjen.

3. **Raspored stranice: ćelije po retku i retci po stranici; prijelom riječi koji nikad ne dijeli skupinu ćelija** — `help wanted`, `area:layout`
   Parametri za uobičajene veličine embosera; testovi sa zlatnim datotekama.

4. **Pisati BRF datoteke s prijelomima stranice (form feed) i podesivim završetcima redaka** — `good first issue`, `area:formats`
   Opcija CRLF/LF; povratna pretvorba s BRF čitačem; dokumentirati pretpostavke o kodiranju.

5. **Neobvezni backend `louis-rs`: tekst → ćelije s odabranom tablicom** — `help wanted`, `area:translate`
   Iza cargo featurea; putanja tablice podesiva; bez mreže; test s jednom engleskom i jednom rumunjskom tablicom.

6. **PEF (Portable Embosser Format) pisač** — `help wanted`, `area:formats`
   Slijediti javnu PEF specifikaciju; u CI‑ju validirati izlaz prema njezinoj shemi.

7. **Model vremena vibracije za zaslon osjetljiv na dodir (jezgra ATINGERE)** — `help wanted`, `area:touch`
   Ćelija → niz impulsa (trajanje, uključeno/isključeno) za prst koji skenira; čista funkcija + testovi; poziv vibracije platforme je izvan opsega.

8. **Izlaz na brajični redak preko BRLTTY/BrlAPI (neobvezna značajka)** — `help wanted`, `area:displays`
   Tek nakon bilješke o dizajnu; trebaju testeri sa stvarnim uređajima — javite ako ga imate.

9. **Taktilna grafika: rasterska slika → karta uzdignutih točaka s pragom i ditheringom** — `help wanted`, `area:graphics`
   Veličine mreže za uobičajene embossere; deterministički izlaz; uzorci slika generiraju se u testovima.

10. **Vodič za doprinos tablicama prijevoda: šaljite ih liblouisu, ne ovdje** — `good first issue`, `docs`
   Napisati `docs/UPSTREAM.md` koji objašnjava kako predložiti tablicu i test projektu liblouis te kako ih TACTIL koristi.

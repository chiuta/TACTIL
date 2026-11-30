# TACTIL — dhjetë detyrat e para

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · **Shqip** · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Krijoni ato në GitHub me `scripts/create-issues.sh OWNER/REPO`. Komentoni në një issue për ta marrë.

1. **Zgjerimi i testeve: çdo karakter BRF ↔ bashkësi pikash, i shkruar si tabelë në dokumentacion** — `good first issue`, `tests`, `docs`
   Gjeneroni `docs/BRF-TABLE.md` nga kodi dhe krahasojeni me një tabelë të publikuar (citojeni).

2. **`Cell` për braille me tetë pika (braille kompjuterik) krahas tipit me gjashtë pika** — `good first issue`, `area:core`
   Pikat 7–8 përcaktohen te U+2840..U+28FF; mbajeni API-n me gjashtë pika të pandryshuar.

3. **Faqosja: qeliza për rresht dhe rreshta për faqe; thyerje fjalësh që nuk ndan kurrë një grup qelizash** — `help wanted`, `area:layout`
   Parametra për madhësitë e zakonshme të embosser-ave; teste me skedarë golden.

4. **Shkrimi i skedarëve BRF me ndarje faqesh (form feed) dhe fund rreshtash të konfigurueshëm** — `good first issue`, `area:formats`
   Opsion CRLF/LF; kthim me lexuesin BRF; dokumentoni supozimet e kodimit.

5. **Backend opsional `louis-rs`: tekst → qeliza me një tabelë të zgjedhur** — `help wanted`, `area:translate`
   Pas një cargo feature; shtegu i tabelës i konfigurueshëm; pa rrjet; testoni me një tabelë angleze dhe një rumune.

6. **Shkruesi PEF (Portable Embosser Format)** — `help wanted`, `area:formats`
   Ndiqni specifikimin publik PEF; validoni daljen kundrejt skemës së tij në CI.

7. **Modeli i kohës së dridhjes për ekran me prekje (bërthama ATINGERE)** — `help wanted`, `area:touch`
   Qelizë → varg pulsesh (kohëzgjatja, ndezur/fikur) për një gisht që skanon; funksion i pastër + teste; thirrja e dridhjes së platformës është jashtë fushëveprimit.

8. **Dalja në ekran braille përmes BRLTTY/BrlAPI (feature opsional)** — `help wanted`, `area:displays`
   Vetëm pas një shënimi projektimi; kërkon testues me pajisje reale — thoni nëse keni një.

9. **Grafika prekëse: imazh raster → hartë pikash të ngritura me pragim dhe dithering** — `help wanted`, `area:graphics`
   Madhësi rrjete për embosser-at e zakonshëm; dalje deterministe; imazhe shembull të gjeneruara në teste.

10. **Udhëzues kontributi për tabelat e përkthimit: dërgojini në upstream te liblouis, jo këtu** — `good first issue`, `docs`
   Shkruani `docs/UPSTREAM.md` që shpjegon si t'i propozohet një tabelë dhe test projektit liblouis, dhe si e konsumon TACTIL.

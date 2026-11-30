# TACTIL — e angluna deš buti

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · **Romani čhib** · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Kera len ko GitHub le `scripts/create-issues.sh OWNER/REPO`. Pišin jekh komentar ko issue te phenes kaj lea les.

1. **Baripe le testurjenqo: sako BRF karakteri ↔ dot set, pišime sar jekh tabelo ando docs** — `good first issue`, `tests`, `docs`
   Kerel `docs/BRF-TABLE.md` katar o kod thaj komparin les jekh publikuime tabelosa (phen les).

2. **`Cell` vaś oxto-dot braille (kompjuteroskero braille) paše katar o šov-dot tipo** — `good first issue`, `area:core`
   E dots 7–8 mapin pes ko U+2840..U+28FF; ikerav o šov-dot API na paruvdo.

3. **Page layout: cells pe rig thaj rigurja pe pagina; word wrap so ni kana na phagel jekh cell grupa** — `help wanted`, `area:layout`
   Parametrurja vaś e sikavde embosser baripa; golden-file testurja.

4. **Pišin BRF file-urja le page breaks (form feed) thaj le line endings so šaj te konfigurin pes** — `good first issue`, `area:formats`
   CRLF/LF opcija; round-trip le BRF reader; dokumentin e assumptions vaś o encoding.

5. **Opcionalno `louis-rs` backend: text → cells le alado tabelosa** — `help wanted`, `area:translate`
   Pala jekh cargo feature; o tabelo path konfigurabilo; bi rețea; testin jekh anglikano thaj jekh rumunikano tabelo.

6. **PEF (Portable Embosser Format) writer** — `help wanted`, `area:formats`
   Dživ pala e publiko PEF specifikacija; validin o output pe lakri schema ando CI.

7. **Touch-screen vibration timing model (ATINGERE core)** — `help wanted`, `area:touch`
   Cell → sekvenca le (duration, on/off) pulsurjenqi vaś jekh angušt so skenil; pura funkcija + testurja; o platform vibration vičinipe nane ando scope.

8. **Braille display output ke BRLTTY/BrlAPI (opcionalno feature)** — `help wanted`, `area:displays`
   Samo pala jekh design note; mangel testerurja le čačipnaske hardware-osa — phen te si tuke jekh.

9. **Tactile graphics: raster image → raised-dot map le thresholding thaj dithering** — `help wanted`, `area:graphics`
   Grid baripa vaś e sikavde embosser; deterministo output; sample images kerde ando testurja.

10. **Ghid vaś e kontribucije ko translation tabele: bičhal len upstream ko liblouis, na kaj** — `good first issue`, `docs`
   Pišin `docs/UPSTREAM.md` so sikavel sar te proponines jekh tabelo thaj test ko liblouis proekto, thaj sar TACTIL isteminel les.

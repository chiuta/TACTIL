# TACTIL — la unuaj dek taskoj

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · **Esperanto** · [Latina](ISSUES.la.md)

Kreu ilin en GitHub per `scripts/create-issues.sh OWNER/REPO`. Komentu en problemo por postuli ĝin.

1. **Plilongigu testojn: ĉiu BRF-signo ↔ punkta aro, skribita kiel tabelo en la dokumentaro** — `good first issue`, `tests`, `docs`
   Generu `docs/BRF-TABLE.md` el kodo kaj komparu kun publikigita tabelo (citu ĝin).

2. **`Cell` por ok-punkta brajlo (komputila brajlo) apud la ses-punkta tipo** — `good first issue`, `area:core`
   Punktoj 7–8 mapiĝas al U+2840..U+28FF; lasu la ses-punktan API neŝanĝita.

3. **Paĝa aranĝo: ĉeloj por linio kaj linioj por paĝo; vortopaŝo, kiu neniam dividas ĉelan grupon** — `help wanted`, `area:layout`
   Parametroj por oftaj grandecoj de embosiloj; testoj kun oraj dosieroj (golden-file).

4. **Skribu BRF-dosierojn kun paĝrompoj (form feed) kaj agordeblaj linifinoj** — `good first issue`, `area:formats`
   Opcio CRLF/LF; rondvojaĝo kun la BRF-leganto; dokumentu la kodigajn supozojn.

5. **Laŭvola backend `louis-rs`: teksto → ĉeloj kun elektita tabelo** — `help wanted`, `area:translate`
   Malantaŭ cargo-trajto; tabela vojo agordebla; neniu reto; testo kun unu angla kaj unu rumana tabelo.

6. **Skribilo de PEF (Portable Embosser Format)** — `help wanted`, `area:formats`
   Sekvu la publikan PEF-specifon; validigu la eligon kontraŭ ĝia skemo en CI.

7. **Modelo de vibra tempigo por tuŝekrano (kerno de ATINGERE)** — `help wanted`, `area:touch`
   Ĉelo → sekvenco de pulsoj (daŭro, ŝaltita/malŝaltita) por skananta fingro; pura funkcio + testoj; la platforma vibra voko estas ekster amplekso.

8. **Brajla ekrana eligo per BRLTTY/BrlAPI (laŭvola trajto)** — `help wanted`, `area:displays`
   Nur post dezajna noto; bezonas testantojn kun reala aparataro — diru, ĉu vi havas ĝin.

9. **Tuŝebla grafiko: rastruma bildo → mapo de leviĝintaj punktoj kun sojlado kaj interkolorigado (dithering)** — `help wanted`, `area:graphics`
   Kradaj grandecoj por oftaj embosiloj; determinisma eligo; specimenaj bildoj generitaj en la testoj.

10. **Gvidilo de kontribuado por tradukaj tabeloj: sendu ilin al liblouis, ne ĉi tien** — `good first issue`, `docs`
   Skribu `docs/UPSTREAM.md`, kiu klarigas kiel proponi tabelon kaj teston al la projekto liblouis, kaj kiel TACTIL konsumas ĝin.

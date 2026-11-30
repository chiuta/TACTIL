# TACTIL — ilk on vazife

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · **Qırımtatarca** · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Olarnı GitHub'da `scripts/create-issues.sh OWNER/REPO` ile yarat. Üstüne aluv içün issue'ğa yorum yaz.

1. **Sınavlarnı genişlet: er BRF işareti ↔ nöqta kümesi, hüjjetlerde cedvel olaraq yazılğan** — `good first issue`, `tests`, `docs`
   `docs/BRF-TABLE.md`'ni koddan yarat ve neşir etilgen cedvel bilen ölçeştir (çeşmeni köster).

2. **Altı nöqtalı tipniñ yanında sekiz nöqtalı braille (kompyuter braille'i) içün `Cell`** — `good first issue`, `area:core`
   7–8-nci nöqtalar U+2840..U+28FF'ge denk keler; altı nöqtalı API'ni özgertme.

3. **Saife yerleşimi: satırda hüceyre ve saifede satır; hüceyre topluğını asla bölmegen söz keçirüv** — `help wanted`, `area:layout`
   Meşhur embosser ölçüleri içün parametrler; golden-file sınavları.

4. **Saife keçişleri (form feed) ve sazlanuvlı satır soñları ile BRF dosyelerini yaz** — `good first issue`, `area:formats`
   CRLF/LF saylavı; BRF oquyıcı ile round-trip; kodlama farazlarını hüjjetle.

5. **İhtiyariy `louis-rs` backend'i: metin → hüceyrelar, saylanğan cedvel ile** — `help wanted`, `area:translate`
   Cargo feature artında; cedvel yolu sazlanuvlı; tarmaq yoq; bir İngilizce ve bir Romence cedvel ile sına.

6. **PEF (Portable Embosser Format) yazıcısı** — `help wanted`, `area:formats`
   Açıq PEF şartnamesine ket; çıqışnı CI'de onıñ şemasına qarşı tasdıqla.

7. **Sensorlı ekranda titreşim vaqıtlama modeli (ATINGERE özeği)** — `help wanted`, `area:touch`
   Hüceyre → taramalayıcı barmaq içün (devamlılıq, açıq/qapalı) impulslarnıñ sırası; sade funktsiya + sınavlar; platforma titreşim çağıruvı çerçeveden tışta.

8. **BRLTTY/BrlAPI vasıtasile braille displey çıqışı (ihtiyariy feature)** — `help wanted`, `area:displays`
   Yalıñız dizayn notından soñ; aqiqiy cihaz sınavcıları kerek — bar ise ayt.

9. **Tuqunıv grafikası: raster resim → qabarıq nöqtalar haritası, eşik ve dithering ile** — `help wanted`, `area:graphics`
   Meşhur embosserler içün tor ölçüleri; belgili çıqış; nümune resimler sınavlarda yaratılır.

10. **Tercime cedvelleri içün hisse qoşuv rehberi: olarnı bu yerge degil, liblouis'ke upstream'ge yibere** — `good first issue`, `docs`
   liblouis proyektine cedvel ve sınav teklif etüvniñ nasıl olğanını ve TACTIL'nıñ onı nasıl qullanğanını añlatqan `docs/UPSTREAM.md` yaz.

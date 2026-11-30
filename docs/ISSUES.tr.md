# TACTIL — ilk on görev

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · **Türkçe** · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Bunları GitHub'da `scripts/create-issues.sh OWNER/REPO` ile oluşturun. Üstlenmek için bir konuya yorum yazın.

1. **Testleri genişletin: her BRF karakteri ↔ nokta kümesi, belgelerde tablo olarak yazılmış** — `good first issue`, `tests`, `docs`
   `docs/BRF-TABLE.md` dosyasını koddan üretin ve yayımlanmış bir tabloyla karşılaştırın (kaynağı belirtin).

2. **Altı noktalı türün yanında sekiz noktalı braille (bilgisayar braille'i) için `Cell`** — `good first issue`, `area:core`
   7–8. noktalar U+2840..U+28FF aralığına eşlenir; altı noktalı API'yi değiştirmeyin.

3. **Sayfa düzeni: satır başına hücre ve sayfa başına satır; hiçbir hücre grubunu bölmeyen sözcük kaydırma** — `help wanted`, `area:layout`
   Yaygın kabartma yazıcı boyutları için parametreler; golden-file testleri.

4. **Sayfa sonları (form feed) ve yapılandırılabilir satır sonlarıyla BRF dosyaları yazın** — `good first issue`, `area:formats`
   CRLF/LF seçeneği; BRF okuyucusuyla gidiş-dönüş; kodlama varsayımlarını belgeleyin.

5. **İsteğe bağlı `louis-rs` arka ucu: seçilen bir tabloyla metin → hücreler** — `help wanted`, `area:translate`
   Bir cargo özelliği arkasında; yapılandırılabilir tablo yolu; ağ yok; bir İngilizce ve bir Rumence tabloyla test.

6. **PEF (Portable Embosser Format) yazıcısı** — `help wanted`, `area:formats`
   Kamuya açık PEF şartnamesini izleyin; çıktıyı CI'da şemasına karşı doğrulayın.

7. **Dokunmatik ekran titreşim zamanlama modeli (ATINGERE çekirdeği)** — `help wanted`, `area:touch`
   Hücre → tarayan bir parmak için (süre, açık/kapalı) darbe dizisi; saf işlev + testler; platformun titreşim çağrısı kapsam dışıdır.

8. **BRLTTY/BrlAPI üzerinden braille ekran çıktısı (isteğe bağlı özellik)** — `help wanted`, `area:displays`
   Yalnızca bir tasarım notundan sonra; gerçek donanım test edenler gerekir — sizde varsa belirtin.

9. **Dokunsal grafikler: eşikleme ve titreşimle (dithering) raster resim → kabartma nokta haritası** — `help wanted`, `area:graphics`
   Yaygın kabartma yazıcılar için ızgara boyutları; belirlenimci çıktı; örnek resimler testlerde üretilir.

10. **Çeviri tabloları için katkı rehberi: onları buraya değil, liblouis'e iletin** — `good first issue`, `docs`
   Bir tablonun ve testin liblouis projesine nasıl önerileceğini ve TACTIL'in bunu nasıl kullandığını açıklayan `docs/UPSTREAM.md` dosyasını yazın.

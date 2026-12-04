# TACTIL — Dokunsal çıkış katmanı: Braille biçimleri (BRF, Unicode), ekranlar, kabartma yazıcılar, dokunmatik ekran titreşimi; çeviri için louis-rs kullanır.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · **Türkçe** · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Sürüm: 0.1.0-alpha.1 · Son güncelleme: 22 Kasım 2026

🌐 https://tactil.chiuta.ro

## Durum

Erken iskelet (pre-alfa): çalışma alanı derleniyor ve testler CI'da geçiyor. Planlanan her özellik `docs/issues/` içinde açık bir görevdir.

## Planlanan kapsam

- Altı ve sekiz noktalı Braille hücreleri; her BRF karakteri nokta kümesiyle eşlenmiş ve bir tabloda belgelenmiş.
- Sayfa düzeni: satır başına hücre sayısı, sayfa başına satır sayısı ve bir hücre grubunu asla bölmeyen sözcük kaydırma.
- Sayfa sonu için form besleme karakteri ve yapılandırılabilir satır sonları olan BRF yazıcısı ile bir PEF (Portable Embosser Format) yazıcısı.
- İsteğe bağlı arka uçlar: `louis-rs` ile metinden hücrelere dönüşüm ve BRLTTY/BrlAPI ile Braille ekran çıkışı.
- Dokunmatik ekran titreşim zamanlama modeli (ATINGERE çekirdeği) ve tarama (raster) görüntülerinden dokunsal grafikler.

Bunların hiçbiri henüz uygulanmadı: her madde `docs/issues/` içinde açık bir görevdir.

## Derleme ve test

```bash
cargo test --workspace
cargo run -p tactil-cli -- brf ABC
```

## Katkıda bulunun

`CONTRIBUTING.md` dosyasını okuyun, `docs/issues/` içinden `good first issue` etiketli bir görev seçin ve bir pull request açın. Hiçbir katkı çok küçük değildir: bir tablo satırı, bir test ya da bir çeviri de sayılır.

## Bağımsız uygulama

Herkese açık şartnamelerden ve ders kitaplarından yazılmıştır; üçüncü tarafların hiçbir kaynak kodu kopyalanmamıştır (bkz. `CLEANROOM.md`).

## Lisans

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Destek

Trade-free: izleme yok, reklam yok. Faydalı bulursanız yazara destek olabilirsiniz: https://buymeacoffee.com/echo.of.the.strings

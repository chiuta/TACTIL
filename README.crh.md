# TACTIL — Taktil çıqış qatlamı: Braille formatları (BRF, Unicode), ekranlar, qabartma printerleri, toqunuv ekranınıñ titremesi; tercime içün louis-rs qullana.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · **Qırımtatarca** · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [中文](README.zh.md)

Versiya: 0.1.0-alpha.1 · Soñki yañıruv: 2026-11-22

🌐 https://tactil.chiuta.ro

## Vaziyet

Erte iskelet (pre-alfa): workspace qurula ve testler CI’de keçe. Er planlanğan fonksiya `docs/issues/` içinde açıq bir vazifedir.

## Planlanğan qapsam

- Altı ve sekiz noqtalı Braille hücreleri; er BRF işareti öz noqta toplamına bağlana ve cedvelde tasvirlene.
- Sayfa tertibi: satırdaki hücreler, sayfadaki satırlar ve hücre toparını er vaqıt bütün saqlağan söz köçürüvi.
- Sayfa sonları form feed ile ve sazlana bilgen satır soñları ile BRF yazuvı, ayrıca PEF (Portable Embosser Format) yazuvı.
- İhtiyariy arqa taraflar: metinni hücrelerge `louis-rs` vastasınen çevirüv ve Braille ekranğa BRLTTY/BrlAPI vastasınen çıqarmaq.
- Toqunuv ekranı titremesiniñ vaqıt modeli (ATINGERE yadrosı) ve raster resimlerden taktil grafika.

Bunıñ er şeyi daa amelge keçirilmedi: er madde `docs/issues/` içinde açıq bir vazifedir.

## Quruv ve testler

```bash
cargo test --workspace
cargo run -p tactil-cli -- brf ABC
```

## Qatqı

`CONTRIBUTING.md` faylını oquñız, `docs/issues/` içinden `good first issue` belgili bir vazife saylañız ve pull request açıñız. İç bir qatqı pek küçük degil: cedvelniñ bir satırı, bir test yaki bir tercime de sayıla.

## Mustaqil realizatsiya

Açıq spetsifikatsiyalardan ve darslıqlardan yazılğan; üçünci tarafnıñ iç bir çeşme kodı kopiyalanmadı (baqıñız `CLEANROOM.md`).

<!-- fff:quality:start -->
## Keyfiyet ve emniyet

**Lighthouse** (2026-12-18; v12.8.2; mobil emulyatsiya, sıqıştıruvsız yerli server): performans 97 · kirüv qolaylığı 100 · eñ yahşı usullar 100 · SEO 92.

Esaplar sıqıştıruvsız yerli serverde ölçendi; başqa serverlerde neticeler farqlı ola bile.

**Canlı keyfiyet sayfası:** esap halqalarını, öz brauzeriñizde ölçengen performans tekşerüvlerini ve emniyet tekşerüvlerini (HTTPS, Content-Security-Policy, cookie’ler, üçünci taraf serverleri ve başqaları) körmek içün sayfa adresine `?calitate` (yaki ondan soñ `#calitate`) qoşuñız.

- **Content-Security-Policy:** sayfa skriptler içün qatiy bir siyaset beyan ete: `unsafe-inline` de, `unsafe-eval` de ruhset etilmey.
- **Tış bağlantılar beyan etilmegen:** sayfa iç bir tış server beyan etmey (egress: none).
- **Zaifliklerni bildirüv:** `SECURITY.md` faylına baqıñız.
- **Bağlılıq yañıruvları:** Dependabot qoşulğan (`.github/dependabot.yml`).

Soñki tekşerüvlerniñ teferruatı (formatlav, linting, testler, bağlılıq auditi) baş README’de bardır.
<!-- fff:quality:end -->

## Litsenziya

Apache-2.0 — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Destek

Trade-free: reklamsız, taqipsiz. Faydalı olsa, müellifke yardım ete bilesiñiz: https://buymeacoffee.com/echo.of.the.strings

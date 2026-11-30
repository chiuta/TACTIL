# TACTIL — првих десет задатака

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · **Српски** · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Направите их на GitHub-у помоћу `scripts/create-issues.sh OWNER/REPO`. Оставите коментар на issue-у да бисте га преузели.

1. **Проширите тестове: сваки BRF знак ↔ скуп тачака, исписан као табела у документацији** — `good first issue`, `tests`, `docs`
   Генеришите `docs/BRF-TABLE.md` из кода и упоредите са објављеном табелом (наведите је).

2. **`Cell` за осмотачкасту брајеву азбуку (рачунарски брајев запис) уз шестотачкасти тип** — `good first issue`, `area:core`
   Тачке 7–8 пресликавају се на U+2840..U+28FF; шестотачкасти API оставите непромењеним.

3. **Распоред странице: ћелије по реду и редови по страници; прелом речи који никада не раздваја групу ћелија** — `help wanted`, `area:layout`
   Параметри за уобичајене величине ембосера; тестови са „златним” датотекама.

4. **Писање BRF датотека са преломима страница (form feed) и подесивим завршецима редова** — `good first issue`, `area:formats`
   Опција CRLF/LF; повратна конверзија са BRF читачем; документујте претпоставке о кодирању.

5. **Опциони `louis-rs` бекенд: текст → ћелије са изабраном табелом** — `help wanted`, `area:translate`
   Иза cargo feature-а; путања табеле подесива; без мреже; тест са једном енглеском и једном румунском табелом.

6. **PEF (Portable Embosser Format) писац** — `help wanted`, `area:formats`
   Пратите јавну PEF спецификацију; потврдите излаз према њеној шеми у CI-ју.

7. **Модел временског трајања вибрација на екрану осетљивом на додир (језгро ATINGERE)** — `help wanted`, `area:touch`
   Ћелија → низ импулса (трајање, укључено/искључено) за прст који скенира; чиста функција + тестови; позив вибрације платформе је ван обима.

8. **Излаз на брајев дисплеј преко BRLTTY/BrlAPI (опциона функција)** — `help wanted`, `area:displays`
   Тек након белешке о дизајну; потребни су тестери са правим хардвером — јавите ако га имате.

9. **Тактилна графика: растерска слика → мапа издигнутих тачака са прагом и дитерингом** — `help wanted`, `area:graphics`
   Величине мреже за уобичајене ембосере; детерминистички излаз; пробне слике генерисане у тестовима.

10. **Водич за доприносе табелама превођења: шаљите их узводно liblouis-у, не овде** — `good first issue`, `docs`
   Напишите `docs/UPSTREAM.md` који објашњава како предложити табелу и тест пројекту liblouis и како је TACTIL користи.

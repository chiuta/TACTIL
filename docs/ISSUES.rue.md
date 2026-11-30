# TACTIL — першых десец задачох

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · **Русиньскый язык** · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Створце їх на GitHub зоз `scripts/create-issues.sh OWNER/REPO`. Жебы сте задачу взали на себе, напишце коментар при нєй.

1. **Розшир тести: кажди BRF знак ↔ скуп точкох, виписани як таблїца у документациї** — `good first issue`, `tests`, `docs`
   Ґенеруй `docs/BRF-TABLE.md` з кôду и порівнай зоз обявеню таблїцу (наведзце ю).

2. **`Cell` за осемточкове брайлово писмо (компютерски braille) побок шестоточкового типу** — `good first issue`, `area:core`
   Точки 7–8 мапую на U+2840..U+28FF; шестоточково API задзержи нєзмінене.

3. **Розпоредок старонки: клїтки на ряд и рядзи на старонку; прелом слова, хтори нїґда нє роздзелює ґрупу клїтох** — `help wanted`, `area:layout`
   Параметри за звичайни велькосци embosser-ох; тести зоз „golden“ датотеками.

4. **Пиши BRF датотеки зоз преломами старонки (form feed) и конфіґурабилнима концами рядох** — `good first issue`, `area:formats`
   Опция CRLF/LF; round-trip зоз BRF читачом; документуй предпоставки кодованя.

5. **Опцийни backend `louis-rs`: текст → клїтки зоз вибранов таблїцу** — `help wanted`, `area:translate`
   За cargo feature; путь до таблїци конфіґурабилни; без мрежи; тест зоз єдну анґлиску и єдну румунску таблїцу.

6. **Писач PEF (Portable Embosser Format)** — `help wanted`, `area:formats`
   Слїдз явну специфікацию PEF; валидуй выход напроцив його схеми у CI.

7. **Модел часованя вибрації за дотикови екран (ATINGERE core)** — `help wanted`, `area:touch`
   Клїтка → низ импулсох (тривање, уключене/вимкнене) за шкенаюци палєц; чиста функция + тести; платформски виклик вибрациї нє є часц тей задачи.

8. **Выход на брайлов дисплей прейґ BRLTTY/BrlAPI (опцийно feature)** — `help wanted`, `area:displays`
   Лєм по дизайн-нотати; потребни суть тестери зоз правим хардвером — повидз кед го маш.

9. **Тактилна ґрафика: растерова слика → мапа пднятих точкох зоз прагом и дитеринґом** — `help wanted`, `area:graphics`
   Велькосци мрежи за звичайни embosser-и; детерминистични выход; приклади слики ґенеровани у тестох.

10. **Упутство за допринос: таблїци превода посилай верх до liblouis, нє сюди** — `good first issue`, `docs`
   Напиши `docs/UPSTREAM.md` и обясни, як предложиц таблїцу и тест проєкту liblouis, и як ю TACTIL хаснує.

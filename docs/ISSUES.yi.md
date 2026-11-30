# TACTIL — די ערשטע צען אויפֿגאַבעס

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · **ייִדיש** · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

שאַפֿט זיי אין GitHub מיט `scripts/create-issues.sh OWNER/REPO`. שרײַבט אַ קאָמענטאַר אין אַן issue כּדי עס צו נעמען.

1. **פֿאַרברייטערט טעסטן: יעדער BRF־סימן ↔ פּונקט־סעט, אויסגעשריבן ווי אַ טאַבעלע אין דער דאָקומענטאַציע** — `good first issue`, `tests`, `docs`
   גענערירט `docs/BRF-TABLE.md` פֿון קאָד און פֿאַרגלײַכט מיט אַ פּובליקירטער טאַבעלע (ציטירט זי).

2. **`Cell` פֿאַר אַכט־פּונקט בריִיל (קאָמפּיוטער־בריִיל) לעבן דעם זעקס־פּונקט־טיפּ** — `good first issue`, `area:core`
   פּונקטן 7–8 מאַפּן צו U+2840..U+28FF; האַלט דעם זעקס־פּונקט־API אומגעענדערט.

3. **זײַט־אויסלייג: צעלן פּער שורה און שורות פּער זײַט; וואָרט־איבערבראָך וואָס צעטיילט קיינמאָל נישט קיין צעל־גרופּע** — `help wanted`, `area:layout`
   פּאַראַמעטערס פֿאַר געוויינלעכע embosser־גרײסן; golden-file־טעסטן.

4. **שרײַבט BRF־טעקעס מיט זײַט־איבערבראָכן (form feed) און קאָנפֿיגורירבאַרע שורה־ענדן** — `good first issue`, `area:formats`
   CRLF/LF־אָפּציע; round-trip מיטן BRF־לייענער; דאָקומענטירט די אָננעמונגען וועגן קאָדירונג.

5. **אָפּציאָנעלער `louis-rs`־באַקענד: טעקסט → צעלן מיט אַן אויסגעקליבענער טאַבעלע** — `help wanted`, `area:translate`
   הינטער אַ cargo feature; טאַבעלע־וועג קאָנפֿיגורירבאַר; קיין נעץ; טעסט מיט איין ענגלישער און איין רומענישער טאַבעלע.

6. **PEF (Portable Embosser Format) שרײַבער** — `help wanted`, `area:formats`
   פֿאָלגט דער פּובליקער PEF־ספּעציפֿיקאַציע; וואַלידירט די אויסגאַבע קעגן איר סכעמע אין CI.

7. **צײַט־מאָדעל פֿאַר ווייבראַציע אויפֿן טאַטש־עקראַן (ATINGERE־קערן)** — `help wanted`, `area:touch`
   צעל → סדרה פֿון (געדויער, אָן/אויס)־פּולסן פֿאַר אַ סקאַנירנדיקן פֿינגער; ריינע פֿונקציע + טעסטן; דער פּלאַטפֿאָרמע־ווייבראַציע־רוף איז אַרויס פֿון אומפֿאַנג.

8. **בריִיל־אָנזיכט־אויסגאַבע דורך BRLTTY/BrlAPI (אָפּציאָנעלע feature)** — `help wanted`, `area:displays`
   נאָר נאָך אַ דיזיין־נאָטיץ; דאַרף עכטע האַרדוועיר־טעסטערס — זאָגט אויב איר האָט איינעם.

9. **טאַקטילע גראַפֿיק: ראַסטער־בילד → דערהויבענער־פּונקט־מאַפּע מיט שוועל און דיטהערינג** — `help wanted`, `area:graphics`
   גריד־גרײסן פֿאַר געוויינלעכע embossers; דעטערמיניסטישע אויסגאַבע; ביישפּיל־בילדער גענערירט אין די טעסטן.

10. **פֿירער פֿאַר בײַטראָגן פֿון איבערזעצונג־טאַבעלן: שיקט זיי אַפּסטרים צו liblouis, נישט אַהער** — `good first issue`, `docs`
   שרײַבט `docs/UPSTREAM.md` וואָס דערקלערט ווי צו פֿאָרשלאָגן אַ טאַבעלע און אַ טעסט צום liblouis־פּראָיעקט, און ווי TACTIL נוצט עס.

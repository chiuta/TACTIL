# TACTIL — טאַקטילער אויסגאַנג־שיכט: בראַיל־פֿאָרמאַטן (BRF, Unicode), דיספּלייען, עמבאָסערס, וויבראַציע פֿון אַ באַרירונג־עקראַן; ניצט louis-rs פֿאַר איבערזעצונג.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · **ייִדיש** · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

ווערסיע: 0.1.0-alpha.1 · לעצטע דערנייערונג: 22טן נאָוועמבער 2026

🌐 https://tactil.chiuta.ro

## סטאַטוס

פֿרי סקעלעט (פּרע־אַלפֿאַ): דער אַרבעט־ראַום בויט זיך און די טעסטן גייען דורך אין CI. יעדע פּלאַנירטע פֿונקציע איז אַן אָפֿענע אויפֿגאַבע אין `docs/issues/`.

## פּלאַנירטער אומפֿאַנג

- זעקס־ און אַכט־פּונקט בראַיל־צעלן, מיט יעדן BRF־כאַראַקטער צוגעפּאַסט צו זײַן פּונקט־סעט און דאָקומענטירט אין אַ טאַבעלע.
- זײַט־אויפֿשטעלונג: צעלן פּער שורה, שורות פּער זײַט און וואָרט־אַרומבראָך וואָס צעטיילט קיינמאָל נישט קיין צעל־גרופּע.
- BRF־שרײַבער מיט זײַט־ברעכונגען דורך פֿאָרם־פֿיד און קאָנפֿיגורירבאַרע שורה־סוף־סימנען, פּלוס אַ PEF־שרײַבער (Portable Embosser Format).
- אָפּציאָנעלע באַקענדס: טעקסט צו צעלן דורך `louis-rs`, און אויסגאַנג צו אַ בראַיל־דיספּלעי דורך BRLTTY/BrlAPI.
- צײַט־מאָדעל פֿון וויבראַציע פֿון אַ באַרירונג־עקראַן (דער קערן פֿון ATINGERE) און טאַקטילע גראַפֿיק פֿון ראַסטער־בילדער.

גאָרנישט פֿון דעם איז נאָך נישט אימפּלעמענטירט: יעדער פּונקט איז אַן אָפֿענע אויפֿגאַבע אין `docs/issues/`.

## בויען און טעסטן

```bash
cargo test --workspace
cargo run -p tactil-cli -- brf ABC
```

## בײַטראָגן

לייענט `CONTRIBUTING.md`, קלײַבט אויס אַן אויפֿגאַבע מיט דער עטיקעט `good first issue` פֿון `docs/issues/` און עפֿנט אַ pull request. קיין בײַטראָג איז נישט צו קליין: אַ שורה אין אַ טאַבעלע, אַ טעסט אָדער אַן איבערזעצונג צעלט זיך.

## אומאָפּהענגיקע אימפּלעמענטאַציע

געשריבן לויט עפֿנטלעכע ספּעציפֿיקאַציעס און לערנביכער; קיין דריט־פּאַרטיישער קוואַל־קאָד איז נישט קאָפּירט געוואָרן (זעט `CLEANROOM.md`).

## ליצענץ

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## שטיצע

Trade-free: אָן נאָכפֿאָלגן, אָן רעקלאַמעס. אויב עס איז נוציק, קאָנט איר שטיצן דעם מחבר: https://buymeacoffee.com/echo.of.the.strings

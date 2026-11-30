# TACTIL. առաջին տասը խնդիրները

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · **Հայերեն** · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Ստեղծեք դրանք GitHub-ում `scripts/create-issues.sh OWNER/REPO` հրամանով։ Խնդիրը վերցնելու համար մեկնաբանություն թողեք դրա տակ։

1. **Ընդլայնել թեստերը. յուրաքանչյուր BRF նիշ ↔ կետերի բազմություն, փաստաթղթերում դուրս գրված աղյուսակով** — `good first issue`, `tests`, `docs`
   Գեներացնել `docs/BRF-TABLE.md`-ը կոդից և համեմատել հրապարակված աղյուսակի հետ (նշել այն)։

2. **`Cell` ութ կետանի braille-ի համար (համակարգչային braille)՝ վեց կետանի տիպի կողքին** — `good first issue`, `area:core`
   7–8 կետերը համապատասխանում են U+2840..U+28FF-ին. վեց կետանի API-ն թողնել անփոփոխ։

3. **Էջի դասավորություն. վանդակներ մեկ տողում և տողեր մեկ էջում. բառերի փոխանցում, որը երբեք չի բաժանում վանդակների խումբը** — `help wanted`, `area:layout`
   Պարամետրեր տարածված արտաճնշիչների (embosser) չափերի համար. golden-file թեստեր։

4. **Գրել BRF ֆայլեր էջի ընդհատումներով (form feed) և կարգավորվող տողավարտներով** — `good first issue`, `area:formats`
   CRLF/LF ընտրանք. round-trip BRF ընթերցիչի հետ. փաստաթղթավորել կոդավորման ենթադրությունները։

5. **Ընտրովի `louis-rs` հետնամաս՝ տեքստ → վանդակներ ընտրված աղյուսակով** — `help wanted`, `area:translate`
   Cargo feature-ի հետևում. աղյուսակի ճանապարհը կարգավորվող. առանց ցանցի. թեստ մեկ անգլերեն և մեկ ռումիներեն աղյուսակով։

6. **PEF (Portable Embosser Format) գրիչ** — `help wanted`, `area:formats`
   Հետևել հանրային PEF ճշգրտագրին. CI-ում ստուգել ելքը նրա սխեմայի դեմ։

7. **Հպումային էկրանի թրթռման ժամանակային մոդել (ATINGERE միջուկ)** — `help wanted`, `area:touch`
   Վանդակ → (տևողություն, միացված/անջատված) իմպուլսների հաջորդականություն սկանավորող մատի համար. մաքուր ֆունկցիա + թեստեր. հարթակի թրթռման կանչը շրջանակից դուրս է։

8. **Braille էկրանի ելք BRLTTY/BrlAPI-ի միջոցով (ընտրովի feature)** — `help wanted`, `area:displays`
   Միայն նախագծային գրությունից հետո. պետք են իրական սարքավորմամբ փորձարկողներ. ասեք, եթե ունեք։

9. **Շոշափելի գրաֆիկա. ռաստրային պատկեր → ուռուցիկ կետերի քարտեզ շեմավորմամբ և դիթերինգով** — `help wanted`, `area:graphics`
   Ցանցի չափեր տարածված արտաճնշիչների համար. դետերմինիստական ելք. նմուշային պատկերները գեներացվում են թեստերում։

10. **Թարգմանության աղյուսակների ներդրման ուղեցույց. ուղարկեք դրանք upstream liblouis-ին, ոչ թե այստեղ** — `good first issue`, `docs`
   Գրել `docs/UPSTREAM.md`՝ բացատրելով, թե ինչպես աղյուսակ և թեստ առաջարկել liblouis նախագծին, և ինչպես է TACTIL-ը այն օգտագործում։

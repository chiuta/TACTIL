# TACTIL — Շոշափելի ելքի շերտ. Բրայլի ձևաչափեր (BRF, Unicode), էկրաններ, բարձրաքանդակ տպիչներ, հպումային էկրանի թրթռում. թարգմանության համար օգտագործում է louis-rs։

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · **Հայերեն** · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Տարբերակ՝ 0.1.0-alpha.1 · Վերջին թարմացում՝ 2026 թ. նոյեմբերի 22

🌐 https://tactil.chiuta.ro

## Կարգավիճակ

Վաղ կմախք (նախաալֆա)՝ աշխատանքային տարածքը կառուցվում է, և թեստերը անցնում են CI-ում։ Յուրաքանչյուր նախատեսված գործառույթ բաց խնդիր է `docs/issues/`-ում։

## Նախատեսվող շրջանակ

- Վեց և ութ կետանի Բրայլի բջիջներ, որտեղ յուրաքանչյուր BRF նիշ համապատասխանեցված է իր կետերի հավաքածուին և փաստաթղթավորված է աղյուսակում։
- Էջի դասավորություն. բջիջներ մեկ տողում, տողեր մեկ էջում և բառերի տողադարձ, որը երբեք չի կտրում բջիջների խումբը։
- BRF գրող՝ էջադարձի նիշով էջերի բաժանումներով և կարգավորելի տողավարտերով, ինչպես նաև PEF (Portable Embosser Format) գրող։
- Ընտրովի հետնամասեր. տեքստից բջիջներ `louis-rs`-ի միջոցով և ելք Բրայլի էկրանին BRLTTY/BrlAPI-ի միջոցով։
- Հպումային էկրանի թրթռման ժամանակացույցի մոդել (ATINGERE-ի միջուկը) և շոշափելի գրաֆիկա ռաստրային պատկերներից։

Սրանցից ոչինչ դեռ իրականացված չէ. յուրաքանչյուր կետ բաց խնդիր է `docs/issues/`-ում։

## Կառուցում և փորձարկում

```bash
cargo test --workspace
cargo run -p tactil-cli -- brf ABC
```

## Մասնակցություն

Կարդացեք `CONTRIBUTING.md`-ն, `docs/issues/`-ից ընտրեք `good first issue` պիտակով խնդիր և բացեք pull request։ Ոչ մի ներդրում փոքր չէ. աղյուսակի մեկ տող, թեստ կամ թարգմանություն՝ բոլորն էլ հաշվվում են։

## Անկախ իրականացում

Գրված է հանրային բնութագրերի և դասագրքերի հիման վրա. երրորդ կողմի ոչ մի սկզբնական կոդ չի պատճենվել (տե՛ս `CLEANROOM.md`)։

## Արտոնագիր

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio)։

## Աջակցություն

Trade-free՝ առանց հետևման, առանց գովազդի։ Եթե օգտակար է, կարող եք աջակցել հեղինակին՝ https://buymeacoffee.com/echo.of.the.strings

# TACTIL — pierwsze dziesięć zadań

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · [Ελληνικά](ISSUES.el.md) · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · **Polski** · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Utwórz je na GitHubie poleceniem `scripts/create-issues.sh OWNER/REPO`. Aby zająć zadanie, skomentuj zgłoszenie.

1. **Rozszerz testy: każdy znak BRF ↔ zestaw punktów, wypisany jako tabela w dokumentacji** — `good first issue`, `tests`, `docs`
   Wygeneruj `docs/BRF-TABLE.md` z kodu i porównaj z opublikowaną tabelą (zacytuj ją).

2. **`Cell` dla ośmiopunktowego braille'a (braille komputerowy) obok typu sześciopunktowego** — `good first issue`, `area:core`
   Punkty 7–8 odpowiadają U+2840..U+28FF; API sześciopunktowe pozostaje bez zmian.

3. **Układ strony: komórki w wierszu i wiersze na stronę; zawijanie wyrazów, które nigdy nie dzieli grupy komórek** — `help wanted`, `area:layout`
   Parametry dla typowych rozmiarów drukarek brajlowskich; testy z plikami wzorcowymi.

4. **Zapis plików BRF z podziałami stron (form feed) i konfigurowalnymi końcami wierszy** — `good first issue`, `area:formats`
   Opcja CRLF/LF; test w obie strony z czytnikiem BRF; udokumentuj założenia dotyczące kodowania.

5. **Opcjonalny backend `louis-rs`: tekst → komórki z wybraną tabelą** — `help wanted`, `area:translate`
   Za flagą funkcji cargo; konfigurowalna ścieżka tabeli; bez sieci; test z jedną tabelą angielską i jedną rumuńską.

6. **Zapis PEF (Portable Embosser Format)** — `help wanted`, `area:formats`
   Stosuj publiczną specyfikację PEF; waliduj wyjście względem jej schematu w CI.

7. **Model czasowania wibracji dla ekranu dotykowego (rdzeń ATINGERE)** — `help wanted`, `area:touch`
   Komórka → ciąg impulsów (czas trwania, wł./wył.) dla przesuwającego się palca; czysta funkcja + testy; wywołanie wibracji platformy jest poza zakresem.

8. **Wyjście na linijkę brajlowską przez BRLTTY/BrlAPI (funkcja opcjonalna)** — `help wanted`, `area:displays`
   Dopiero po notatce projektowej; potrzebni testerzy z prawdziwym sprzętem — napisz, jeśli masz taki.

9. **Grafika dotykowa: obraz rastrowy → mapa wypukłych punktów z progowaniem i ditheringiem** — `help wanted`, `area:graphics`
   Rozmiary siatki dla typowych drukarek brajlowskich; deterministyczne wyjście; przykładowe obrazy generowane w testach.

10. **Przewodnik dla współtwórców tabel tłumaczeń: przesyłaj je do liblouis, nie tutaj** — `good first issue`, `docs`
   Napisz `docs/UPSTREAM.md` wyjaśniający, jak zaproponować tabelę i test projektowi liblouis oraz jak TACTIL z niej korzysta.

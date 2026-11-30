# TACTIL — Dotykowa warstwa wyjścia: formaty brajla (BRF, Unicode), wyświetlacze, drukarki brajlowskie, wibracje ekranu dotykowego; do tłumaczenia używa louis-rs.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · **Polski** · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Wersja: 0.1.0-alpha.1 · Ostatnia aktualizacja: 22 listopada 2026

🌐 https://tactil.chiuta.ro

## Stan

Wczesny szkielet (pre-alfa): obszar roboczy się buduje, a testy przechodzą w CI. Każda planowana funkcja jest otwartym zadaniem w `docs/issues/`.

## Planowany zakres

- Sześcio- i ośmiopunktowe komórki brajla, z każdym znakiem BRF przypisanym do swojego zestawu punktów i opisanym w tabeli.
- Układ strony: komórek w wierszu, wierszy na stronie oraz zawijanie wyrazów, które nigdy nie dzieli grupy komórek.
- Zapis BRF z podziałami stron znakiem wysuwu strony i konfigurowalnymi końcami wierszy oraz zapis PEF (Portable Embosser Format).
- Opcjonalne backendy: tekst na komórki przez `louis-rs` oraz wyjście na monitor brajlowski przez BRLTTY/BrlAPI.
- Model czasowy wibracji ekranu dotykowego (rdzeń ATINGERE) oraz grafika dotykowa z obrazów rastrowych.

Nic z tego nie jest jeszcze zaimplementowane: każdy punkt jest otwartym zadaniem w `docs/issues/`.

## Budowanie i testowanie

```bash
cargo test --workspace
cargo run -p tactil-cli -- brf ABC
```

## Współtworzenie

Przeczytaj `CONTRIBUTING.md`, wybierz zadanie oznaczone `good first issue` z `docs/issues/` i otwórz pull request. Żaden wkład nie jest zbyt mały: wiersz tabeli, test czy tłumaczenie się liczą.

## Niezależna implementacja

Napisane na podstawie publicznych specyfikacji i podręczników; nie skopiowano żadnego kodu źródłowego osób trzecich (zob. `CLEANROOM.md`).

## Licencja

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Wsparcie

Trade-free: bez śledzenia, bez reklam. Jeśli program jest przydatny, możesz wesprzeć autora: https://buymeacoffee.com/echo.of.the.strings

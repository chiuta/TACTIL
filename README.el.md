# TACTIL — Απτικό επίπεδο εξόδου: μορφές Μπράιγ (BRF, Unicode), οθόνες, εκτυπωτές ανάγλυφης γραφής, δόνηση οθόνης αφής· χρησιμοποιεί το louis-rs για μετάφραση.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · **Ελληνικά** · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

Έκδοση: 0.1.0-alpha.1 · Τελευταία ενημέρωση: 22 Νοεμβρίου 2026

🌐 https://tactil.chiuta.ro

## Κατάσταση

Πρώιμος σκελετός (προ-άλφα): ο χώρος εργασίας μεταγλωττίζεται και οι δοκιμές περνούν στο CI. Κάθε προγραμματισμένο χαρακτηριστικό είναι ανοιχτό task στο `docs/issues/`.

## Προγραμματισμένο εύρος

- Κελιά Μπράιγ έξι και οκτώ κουκκίδων, με κάθε χαρακτήρα BRF αντιστοιχισμένο στο σύνολο των κουκκίδων του και τεκμηριωμένο σε πίνακα.
- Διάταξη σελίδας: κελιά ανά γραμμή, γραμμές ανά σελίδα και αναδίπλωση λέξεων που δεν χωρίζει ποτέ μια ομάδα κελιών.
- Γραφέας BRF με αλλαγές σελίδας μέσω χαρακτήρα αλλαγής σελίδας και ρυθμιζόμενα τέλη γραμμής, καθώς και γραφέας PEF (Portable Embosser Format).
- Προαιρετικά back-end: κείμενο σε κελιά μέσω `louis-rs` και έξοδος σε οθόνη Μπράιγ μέσω BRLTTY/BrlAPI.
- Μοντέλο χρονισμού δόνησης οθόνης αφής (ο πυρήνας του ATINGERE) και απτικά γραφικά από εικόνες raster.

Τίποτα από αυτά δεν έχει υλοποιηθεί ακόμη: κάθε στοιχείο είναι ανοιχτό task στο `docs/issues/`.

## Μεταγλώττιση και δοκιμές

```bash
cargo test --workspace
cargo run -p tactil-cli -- brf ABC
```

## Συνεισφορά

Διαβάστε το `CONTRIBUTING.md`, επιλέξτε ένα task με την ετικέτα `good first issue` από το `docs/issues/` και ανοίξτε ένα pull request. Καμία συνεισφορά δεν είναι πολύ μικρή: μια γραμμή πίνακα, μια δοκιμή ή μια μετάφραση μετράει.

## Ανεξάρτητη υλοποίηση

Γράφτηκε από δημόσιες προδιαγραφές και εγχειρίδια· δεν έχει αντιγραφεί κανένας πηγαίος κώδικας τρίτων (βλ. `CLEANROOM.md`).

## Άδεια χρήσης

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Υποστήριξη

Trade-free: χωρίς παρακολούθηση, χωρίς διαφημίσεις. Αν σας φανεί χρήσιμο, μπορείτε να υποστηρίξετε τον δημιουργό: https://buymeacoffee.com/echo.of.the.strings

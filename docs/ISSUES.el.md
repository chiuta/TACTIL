# TACTIL — οι πρώτες δέκα εργασίες

[English](ISSUES.md) · [Română](ISSUES.ro.md) · [Français](ISSUES.fr.md) · [Italiano](ISSUES.it.md) · [Español](ISSUES.es.md) · [Português](ISSUES.pt.md) · [Deutsch](ISSUES.de.md) · [Magyar](ISSUES.hu.md) · [Українська](ISSUES.uk.md) · [Romani čhib](ISSUES.rmy.md) · [Türkçe](ISSUES.tr.md) · [Qırımtatarca](ISSUES.crh.md) · [Русский](ISSUES.ru.md) · [Српски](ISSUES.sr.md) · [Slovenčina](ISSUES.sk.md) · [Български](ISSUES.bg.md) · [Hrvatski](ISSUES.hr.md) · **Ελληνικά** · [ייִדיש](ISSUES.yi.md) · [Čeština](ISSUES.cs.md) · [Polski](ISSUES.pl.md) · [Հայերեն](ISSUES.hy.md) · [Русиньскый язык](ISSUES.rue.md) · [Shqip](ISSUES.sq.md) · [Македонски](ISSUES.mk.md) · [Esperanto](ISSUES.eo.md) · [Latina](ISSUES.la.md)

Δημιουργήστε τες στο GitHub με `scripts/create-issues.sh OWNER/REPO`. Σχολιάστε σε ένα issue για να το διεκδικήσετε.

1. **Επέκταση δοκιμών: κάθε χαρακτήρας BRF ↔ σύνολο κουκκίδων, γραμμένο ως πίνακας στην τεκμηρίωση** — `good first issue`, `tests`, `docs`
   Παραγάγετε το `docs/BRF-TABLE.md` από τον κώδικα και συγκρίνετέ το με δημοσιευμένο πίνακα (αναφέρετέ τον).

2. **`Cell` για braille οκτώ κουκκίδων (computer braille) δίπλα στον τύπο έξι κουκκίδων** — `good first issue`, `area:core`
   Οι κουκκίδες 7–8 αντιστοιχούν στο U+2840..U+28FF· κρατήστε αμετάβλητο το API έξι κουκκίδων.

3. **Διάταξη σελίδας: κελιά ανά γραμμή και γραμμές ανά σελίδα· αναδίπλωση λέξεων που δεν σπάει ποτέ ομάδα κελιών** — `help wanted`, `area:layout`
   Παράμετροι για συνηθισμένα μεγέθη embosser· δοκιμές golden-file.

4. **Εγγραφή αρχείων BRF με αλλαγές σελίδας (form feed) και ρυθμιζόμενες καταλήξεις γραμμής** — `good first issue`, `area:formats`
   Επιλογή CRLF/LF· μετατροπή εκεί και πίσω με τον αναγνώστη BRF· τεκμηριώστε τις παραδοχές κωδικοποίησης.

5. **Προαιρετικό backend `louis-rs`: κείμενο → κελιά με επιλεγμένο πίνακα** — `help wanted`, `area:translate`
   Πίσω από cargo feature· ρυθμιζόμενη διαδρομή πίνακα· χωρίς δίκτυο· δοκιμή με έναν αγγλικό και έναν ρουμανικό πίνακα.

6. **Writer PEF (Portable Embosser Format)** — `help wanted`, `area:formats`
   Ακολουθήστε τη δημόσια προδιαγραφή PEF· επικυρώστε την έξοδο απέναντι στο σχήμα της στο CI.

7. **Μοντέλο χρονισμού δόνησης οθόνης αφής (πυρήνας ATINGERE)** — `help wanted`, `area:touch`
   Κελί → ακολουθία παλμών (διάρκεια, ενεργό/ανενεργό) για δάχτυλο που σαρώνει· καθαρή συνάρτηση + δοκιμές· η κλήση δόνησης της πλατφόρμας είναι εκτός εύρους.

8. **Έξοδος σε οθόνη braille μέσω BRLTTY/BrlAPI (προαιρετικό feature)** — `help wanted`, `area:displays`
   Μόνο μετά από σημείωμα σχεδιασμού· χρειάζονται δοκιμαστές με πραγματικό υλικό — πείτε αν έχετε.

9. **Απτικά γραφικά: ραστερ εικόνα → χάρτης ανυψωμένων κουκκίδων με κατώφλι και dithering** — `help wanted`, `area:graphics`
   Μεγέθη πλέγματος για συνηθισμένους embossers· ντετερμινιστική έξοδος· δείγματα εικόνων που παράγονται στις δοκιμές.

10. **Οδηγός συνεισφοράς για πίνακες μετάφρασης: στείλτε τους upstream στο liblouis, όχι εδώ** — `good first issue`, `docs`
   Γράψτε το `docs/UPSTREAM.md` που εξηγεί πώς προτείνεται ένας πίνακας και δοκιμή στο έργο liblouis, και πώς τον καταναλώνει το TACTIL.

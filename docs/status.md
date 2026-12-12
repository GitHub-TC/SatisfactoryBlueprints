> **Doku-Regel:** Diese Datei ist IMMER aktuell zu halten. Veraltete/inakkurate Doku gilt als **Fehler**.
> Jede Änderung an Code oder Verhalten aktualisiert diese Datei (Stand + Backlog) im selben Schritt
> wie den betroffenen Artikel.

# Status

**Stand: 2026-12-12** – `cargo build` **0 Warnungen** (Debug und Release, Kern + Kommandozeile +
Oberfläche) und `cargo clippy --workspace --all-targets` **0 Meldungen** (erledigt, Backlog 6; die neun
Meldungen, die zuletzt in `crates\winres` gemessen waren, sind bereinigt – §4.28).
**Fassung 0.9.1** ist veröffentlicht (Tag `v0.9.1`, drei ZIP-Pakete, §4.28), und die
**Spiel-Akzeptanz** ist erfolgt: erzeugte Blueprints sind im Spiel geladen, und ein echter Spielstand
mit eingespielter Gruppierung zeigt im Blueprint-Menü gefüllte Untergruppen (Backlog 1 erledigt).
**132 Rust-Einzelprüfungen** grün: 51 im Kern, 6 Integration am Test-Bauplan, 11 in der Kommandozeile,
**52 in der Oberfläche** (`crates\gui\`: `rows.rs` 10, `table.rs` 14, `settings.rs` 10, `app.rs` 5,
`strings.rs` 6, `icon.rs` 4, `bild.rs` 3) und **12 in den Dateiressourcen** (`crates\winres`:
`.res`-Schreiber und -Leser, Manifest; Protokoll §4.26 in [testing.md](testing.md)).
Neu in der Kommandozeile: das **Gegenlesen der Objekt-Blobs ist bei Schreibläufen Standard** (ausgedruckt
wird die Bilanz auf `--validate`, abgeschaltet wird sie mit `--no-validate`), gemessen in testing.md §4.23.
Neu in der Kommandozeile außerdem: `--report <datei>` schreibt den Stapel-Bericht zusätzlich als Datei (UTF-8 ohne
BOM, `\n`), gemessen in testing.md §4.16. Neu gemessen: wie die C#-Fassung Zeichenfolgen sortiert
(`SortedDictionary` ohne eigenen Vergleich) – 47 Zeichenpaare und 194 echte Klassennamen an der
C#-Laufzeit verglichen, `culture_cmp` weicht auf keiner Position ab (testing.md §4.18). Neu gemessen sind
außerdem die **Band- und Aufzugkosten** gegen die Blueprint-Köpfe von 145 Spiel-Blueprints: Faktor
1 Material-Einheit je 2 m Band und doppelter Ansatz je Aufzug treffen, 42 von 62 eindeutigen Paaren
exakt (testing.md §4.19, belts-and-costs.md §4).
Neu in der Oberfläche: die **Pfadfelder gehen über drei Viertel der Fensterbreite**
(`path_field_width` in `crates\gui\src\app.rs`), Knöpfe und Hinweise stehen eine Zeile darunter, das
Protokollband ist 128 px hoch; über UI-Automation nachgemessen: 1395 px = **74,1 %** der Fensterbreite
(testing.md §4.13, gui-and-batch.md §3.3).
Veröffentlicht und geprüft (Neubau mit den **breiten Pfadfeldern** der Oberfläche, 2026-12-12):
**fünf Einzeldateien** (`publish.ps1 -Component cli,gui` + `-Check` Exit 0, Protokolle
`T:\TEMP\opencode\publish-lf-22.log`, der Abschlusslauf `publish-lf-24.log` und der danach auf
unveränderter Quelle gefahrene `publish-lf-25.log`, alle mit bytegleichen
Programmdateien; der dazwischen versuchte `publish-lf-23.log` brach an einem WSL-Aussetzer ab und ist
nicht gewertet, §4.10 in [testing.md](testing.md)) –
`publish\windows\` (`sbpupdowngrade.exe` 1 384 448 B, `sbpupdowngrade-gui.exe` 8 618 496 B),
`publish\linux\` (`sbpupdowngrade` 1 287 928 B, `sbpupdowngrade-gui` 13 223 688 B),
`publish\linux-static\` (`sbpupdowngrade` 1 289 776 B, **ohne** Oberfläche), jeweils mit der reinen
Anwenderdoku (`README.md`, `README.en.md`) samt den zwei Fenstersfotos in `screenshots\` daneben – **17
Dateien** unter `publish\`, keine einzige aus `docs\`; die tiefergehende Doku bleibt im Repository. Die Kommandozeile läuft auf **Windows und Linux**,
alle vier CLI-Suiten grün: Rundlauf **5 Fälle**,
CLI **29 Fälle / 32 Prüfungen**, Stapel **10 Szenarien / 29 Prüfungen**, Gruppen **68/68 Prüfungen**.
Dazu die **Rust-Oberfläche** (`crates\gui\`) mit ihrer eigenen UI-Automation-Suite
`tools\gui-test-rs.ps1`: **194/194 Prüfungen mit Foto-Zweig (`-Shot`), 192/192 ohne** (Baupläne, Filter, Auswahl, Umwandeln,
Bytevergleich gegen die CLI, Gruppen holen/einsetzen, Sprachwechsel, Spaltenbreiten, Starts), und zwar gegen
die **veröffentlichte** Datei. Dazu die Vergleichsläufe: der frühere **C# gegen Rust** (vier Suiten,
Ausgabenzeilen 159 / 117 / 354 / 90, Dateien 14 / 102 / 9 / 170, **0 Abweichungen** – Protokoll
`T:\TEMP\opencode\parity-rs-22.log`; das Skript `parity-check.ps1` ist nicht mehr im Repository, weil die
C#-Fassung auf diesem Rechner nicht mehr liegt, §2.1 in [testing.md](testing.md)) und
`tools\crossos-check.ps1` (**Windows-Rust gegen Linux-Rust** über WSL, **25 Fälle**
inklusive Stapel mit `--report`, Dateien 22 / 22, **0 Abweichungen**, davon 2 nur Zeilenenden – auf dem
heutigen Code-Stand `5032f70` neu gefahren, Protokoll `T:\TEMP\opencode\crossos-24.log`). Beide Suiten treffen denselben Code wie die
veröffentlichten Programme; die Commit-Nr. seitdem betrifft nur die Doku. Der komplette
Schlussabgleich auf dem committeten Stand
`9adcf75` – Klon-Nachweis, Rundlauf, Kommandozeile, Stapel, Gruppen, Parität, Cross-OS (glibc und musl),
Fenstersuite ohne und mit Foto-Zweig, Veröffentlichung und Doku-Check – steht als Tabelle in §4.22 in
[testing.md](testing.md); der Schlussabgleich auf dem jetzigen Stand ist §4.24 ebenda. Die
Fenstersuite ist auch gegen die **veröffentlichte** Datei gefahren
(`publish\windows\sbpupdowngrade-gui.exe`): ebenfalls **194/194 Prüfungen mit Foto-Zweig** (§4.10 in testing.md, Protokolle
`suite-gui-rs-24.log` und `suite-gui-rs-25.log`; davor `suite-gui-rs-lf-publish-shot.log` und
`suite-gui-rs-icon-publish-shot.log`). Dasselbe Fenster hat jetzt
dasselbe **Icon** wie die C#-Fassung – nachgewiesen über Windows (`WM_GETICON` → `GetIconInfo` →
`DrawIconEx`) mit `tools\icon-nachweis.ps1`: **7 Prüfungen, 0 Fehler** bei Windows-Icongröße 32 × 32 /
16 × 16 (am großen Icon **87,9 %** wörtliche Farbton-Treffer der Vorbildpalette) und **10 Prüfungen,
0 Fehler** bei der jetzigen Größe 48 × 48 / 24 × 24 (§4.21 in testing.md). Neu an der Oberfläche ist ihr **Bildnachweis**: `--bild <pfad>` schreibt
den egui-Abgriff der eigenen Bildphase als 24-Bit-BMP (`crates\gui\src\bild.rs`), zuletzt gegen die
veröffentlichte Datei gemessen **1860 × 1230 px / 6 863 454 B**, daraus 410 515 B PNG; **Vollscan aller
2 287 800 Pixel: 4 673 verschiedene Farbtöne**, Bandton `rgb(27,33,41)` 1 531 578 mal, Themasystemfarbe
`rgb(18,22,28)` 175 639 mal, Akzentfarbe `rgb(56,198,228)` 19 027 mal (§4.24 in testing.md; derselbe
Vollscan einen Stand vorher, Datei 8 573 440 B: 4 209 Farbtöne, Bandton 1 464 990 mal, Themasystemfarbe
233 213 mal, Akzent 20 884 mal; der frühe Lauf auf dem
1024-×-768-Schirm: 2 359 350 B / 786 432 Pixel / 3 491 Farbtöne, §4.13 in testing.md, §3.3 in
gui-and-batch.md); Bildschirmabgriffe von außen liefern für dieses Fenster
nur einfarbige Flächen. Die beiden in `README.md` und `README.en.md` eingebundenen Fenstersfotos
(`screenshots\oberflaeche-de.png` 400 677 B, `screenshots\oberflaeche-en.png` 387 164 B, je 1860 × 1230 px)
sind dieselben Abgriffe mit Beispielszene: Vollscan 4 644 und 4 672 Farbklassen, Bandton 1 534 967 mal
(67,1 %) und 1 545 211 mal (67,5 %). Derselbe Abgriff ist jetzt auch **auf Linux** gemessen (WSL Ubuntu, WSLg-Wayland:
1240 × 820 px / 3 050 454 B, 2 293 Farbtöne, beide Thematöne vorhanden, §4.14 und §4.24). Neu gefixt nachgemessen: ein
**Ziel als Startargument überbügelt den gemerkten Zielpfad nicht mehr** (`app.rs`, §4.20 in testing.md) –
vorher setzte `restore_preferences` das gemerkte Ziel und ließ das Argument ignoriert dastehen. Neu ist auch
das **Fenstericon**: `crates\gui\src\icon.rs` trägt dieselben 32 × 32 RGBA-Pixel wie die C#-Fassung
(Vorlage `assets\SbpUpDowngrade-32.png`, gelegt von `tools\icon-aus-png.ps1`), nachgewiesen über
`WM_GETICON`/`DrawIconEx` mit `tools\icon-nachweis.ps1` – 10 Prüfungen, 0 Fehler am veröffentlichten Fenster
(Windows-Icongröße 48 × 48 / 24 × 24; 100 % der Pixel in Farbton-Nähe des Vorbilds, 17,9 % helle Pixel,
hellster Pixelwert 233; bei der früheren Windows-Icongröße 32 × 32 waren es 7 Prüfungen mit **87,9 %**
wörtlichen Farbton-Treffern, §4.21 in testing.md).
Neu versioniert ist auch der Git-Nachweis: `tools\clone-test.ps1` fährt den Klon-Beweis – Testdatei
SHA256-gleich, **70** Textdateien ohne CRLF **und ohne BOM**, Klon-Bau ohne Warnungen, Suiten grün im
Klon (§9 in testing.md; sechzehnter Lauf, Stand `0947bcb`, davor `5032f70`, `04bf6da` und `324e1d3`); der
erste Lauf dieses
Skripts fand einen UTF-8-BOM in `crates\core\src\save_property_tree.rs` und die Datei wurde ohne BOM neu
geschrieben.

Formatarbeit abgeschlossen: `.sbp` ist Feld für Feld nachgemessen und gegen den Referenz-Parser
abgeglichen, die Belt-/Lift-Bearbeitung ist portiert und geprüft, dazu **Rohre und Pumpen Mk1/Mk2**
(Klassen-Umbenennung mit Längenkorrektur, Bogenlängen-Kosten), **Stapelverarbeitung ganzer
Verzeichnisse** und die **Blueprint-Gruppierung aus dem Spielstand** holen/einspielen
([blueprint-groups.md](blueprint-groups.md)). Der Port schreibt dieselben Bytefolgen wie die
C#-Fassung: bei `+2` und `−1` sind die Ergebnisdateien **SHA256-identisch**.

Werkzeugname: **`sbpupdowngrade`** (Binary), Kern `sbpupdowngrade_core`, Oberfläche
**`sbpupdowngrade-gui`** (`crates\gui\`). Die **C#-Fassung** (eigenes Referenz-Repository)
bleibt Referenz und Prüfmaßstab – auch für die **Oberfläche**, die in Rust als `crates\gui\` gebaut und
mit `tools\gui-test-rs.ps1` geprüft ist. Das Linux-Fenster ist gebaut und läuft unter WSL Ubuntu –
mit dem Merkmal `wayland` malt es dort auch tatsächlich: der eigene `--bild`-Abgriff der veröffentlichten
Linux-Datei ist 1240 × 820 px / 3 050 454 B groß (2 293 Farbklassen) und trägt beide Thematöne (Nachmessung
[testing.md](testing.md) §4.14 und §4.24; der erste solche Lauf auf dem damaligen WSLg-Schirm war
1024 × 768 / 2 359 350 B). Eine UI-Automation-Brücke gibt es in WSLg nicht, die **Fenstersuite**
läuft dort also weiterhin nicht.

**Spiel-Akzeptanz ist erfolgt** (2026-12-12, Backlog 1 geschlossen): ein erzeugter Blueprint ist in den
echten Blueprint-Ordner gelegt und im Spiel geladen worden, und ein echter Spielstand ist mit
`groups-apply` umgebaut und im Spiel neu geladen worden – das Blueprint-Menü zeigt die Untergruppen
**gefüllt**. Nachgemessen an der Datei, die das Spiel dabei selbst geschrieben hat: **61 Untergruppen,
0 mit unbrauchbarer Menü-Priorität, 316 Baupläne** (25 neu eingetragene Namen in neun Untergruppen,
283 in der Sammelgruppe); Protokoll §4.27 in [testing.md](testing.md).

---

## 1. Was funktioniert (abgenommen)

| Kriterium | Stand | Beleg |
|---|---|---|
| `.sbp` lesen (Kopf, Chunks, Body-TOC) | ✓ | alle Längen-/Größenangaben werden geprüft, Original lädt fehlerfrei; zwei Objekt-Header-Varianten (mit/ohne `flags`-Feld) werden erkannt und validiert (`crates\core\src\blueprint.rs`) |
| Objekt-Blobs byte-genau parsen | ✓ **803/803** | `Blob-Prüfung: 803/803 Objekte byte-genau gelesen` (`info --validate`), ebenso an Korpus-Auszügen (down.sbp, up.sbp, mk1pump, alubars, akw – SaveVersion 46/52/60) |
| Bänder + Aufzüge erkennen, Länge/Höhe messen | ✓ | 19 Bänder (Mk5 2, Mk6 17), 11 Aufzüge (Mk6), `mCachedLength` bzw. `mTopTransform` |
| Rohre + Pumpen erkennen, Bogenlänge messen | ✓ | 76 Rohre (Mk2), 2 Pumpen (Mk2); Hermite-Bogenlänge 577,86 m → 149 Kostenabschnitte, schließt die Header-Kostenrechnung der Testdatei exakt ab (`belts-and-costs.md` §5) |
| Stufen tauschen (`+N` / `-N`) | ✓ | Body-Diff: **nur** die Mk-Ziffern weichen ab (28 Abweichungen bei `+2`) |
| Rohre umklassifizieren (`Build_PipelineMK2` → `Build_Pipeline` …) | ✓ | FString-Fundstellen-Umbenennung mit Größen-Fortschreibung; Beleglauf `−1`: Body −3 297 B, Objektkopf 197 910 → 196 014 B; Rundlauf `−1,+1` **byte-identisch** |
| Stufen an den Grenzen | ✓ | `+10` → Mk6, `-10` → Mk1; Rohre haben Mk2 als Obergrenze – bei `+N` bleiben sie dort, bei `-N` wechseln sie auf Mk1 (`belts::clamp_mark`, `pipes::clamp_mark`, `BlueprintSummary::clamp_target`). Nachgemessen (`4x Mixer Mk6.sbp`, `+10` und `-10` mit `--dry-run`): für eine Stufengrenze wird **keine** Warnung ausgegeben, die Warnungen betreffen die Header-Kosten |
| Kosten im Header mitziehen | ✓ | `Desc_*`-Mengen wandern mit, Zeitkristall separat, Posten mit 0 entfernt, fehlende Ziel-Posten werden angehängt (z. B. `Desc_Rotor`) |
| Rezeptliste mitziehen + entduplizieren | ✓ | 26 → 25 Einträge bei `+2`; Rohr-/Pumpen-Rezepte (`Recipe_Pipeline…`) werden mit umbenannt |
| Dateiname nach Max-Stufe | ✓ | `4x Mixer Mk6 [Mk6].sbp`, Sidecar gleichnamig |
| Roundtrip ohne Spur | ✓ | `-1,+1` und `-3,+3` → Datei **byte-identisch** (0 / 764 919 Abweichungen), auch mit Rohr-Umbenennung (`tools\roundtrip-test.ps1`, 5 Fälle; der Rohr-Fall `+2/-2` meldet bewusst **unterschiedliche** Body-Länge) |
| **Ausgabe byte-genau wie die C#-Fassung** | ✓ | `4x Mixer Mk6.sbp → +2`: beide Programme 47 295 B, SHA256 `9196CE92A2C32B80…4165AF959`; `→ −1`: beide 47 213 B, SHA256 `F3813D364B99D4F2…` |
| Kompression parity-fähig | ✓ | `flate2` mit reinem `zlib-rs`-Backend, Blueprint-Chunks mit `Compression::best()`; Stufenvergleich in `crates\core\examples\compress-probe.rs` |
| CLI inkl. Fehlerfälle | ✓ | 29 Fälle / 32 Prüfungen (inkl. `--version` / `-V`), Exit-Codes 0/1/2 (Usage 1, Blueprint-Fehler 2, Dateifehler 3, Panic 4) |
| Stapelverarbeitung ganzer Verzeichnisse | ✓ | `tools\batch-test.ps1` 10 Szenarien / 29 Prüfungen OK – inkl. Fehlerisolierung und Kollisionsregeln |
| **Blueprint-Gruppierung holen / einsetzen** | ✓ | CLI `groups-extract` / `groups-sync` / `groups-apply` / `groups-list`; die Gruppen-Datei wird **immer absolut** gelesen und geschrieben und gilt für den ganzen Ordnerbaum (nächstliegende Datei, sonst die des höchsten Blueprint-Ordners); `tools\groups-test.ps1` **68/68 Prüfungen** (10 Gruppen, 26 Untergruppen, 147 Baupläne eines eingefrorenen Spielstands) |
| **Gruppen-Datei vor dem Einspielen umsortierbar** | ✓ | Neue Baupläne (Datei vorhanden, Eintrag fehlend) werden automatisch eingesortiert – in die Sammelgruppe `Neu` nach Ordner, umbenannte erben die Untergruppe ihres früheren Namens (`groups-sync`, `save_groups::file_into`) |
| **Gruppierung beim Umbauen mitsortieren** | ✓ | `X` → `X [Mk6]` wandert in der Gruppen-Datei mit (`renamed`-Liste), auch über Unterordner hinweg; fehlt der Eintrag, wird der neue Name eingesortiert statt übergangen; bei der Einzeldatei abschaltbar mit `--no-groups` |
| **Spielstand-Umbau (Gruppen zurückschreiben)** | ✓ | rohe Tag-/Wertbytes werden fortgeschrieben, Größenfelder (`dataBlobBinaryLength`, `totalBodyRestSize`) ziehen nach, Chunks neu komprimiert, **erneut geparst und verglichen**, dann Ersetzung mit `.bak`; ohne Änderung wird nichts geschrieben. C#- und Rust-Spielstand nach `groups-apply` **strukturell gleich** (2 273 Chunks, entpackter Leib 297 907 408 B, Body-SHA256 `C1E6E61E…1DFD45`) |
| **Gruppen-Umbau an einem echten Spielstand** | ✓ | `tools\groups-test.ps1 -Save <Kopie eines echten Spielstands>`: 17 350 318 B, 10 Gruppen, 316 Baupläne (am Ende der Suite 318 Namen in der geänderten Gruppen-Datei), `Gruppen-Test: 68 Prüfungen, alle OK` – und derselbe Spielstand durch C# und Rust: Dateien 339 / 339, Ausgabenzeilen 90 / 90, 0 Abweichungen (§4.25 in [testing.md](testing.md)) |
| **Gruppierung zeigt sich im Spielmenü** | ✓ | Nach der Prioritäts-Nummerierung (§6.2 in [blueprint-groups.md](blueprint-groups.md)) lädt das Spiel den umgeschriebenen Stand und zeigt die Untergruppen gefüllt: `Zug` → `Gleise` 4, `Bahnhof` 3, `Strecke` 3, `Warenlager` 2; Nachmessung der vom Spiel neu geschriebenen Datei: 61 Untergruppen, **0** mit unbrauchbarer Priorität, 316 Namen (§4.27 in [testing.md](testing.md)) |
| **Erzeugte Blueprints im Spiel geladen (Import-Abnahme)** | ✓ | `.sbp` **+** `.sbpcfg` in den echten Blueprint-Ordner (`blueprints\<SPIELSTAND>`, 316 Baupläne) gelegt und das Spiel neu geladen: die Baupläne stehen im Blueprint-Menü; die Sidecar-Fassungen 3 / 4 / 6 dieses Ordners sind dabei ausgemessen worden (§6.1 in [blueprint-format.md](blueprint-format.md)) |
| **Windows und Linux aus einem Source** | ✓ | `cargo zigbuild` für `x86_64-unknown-linux-gnu` und `x86_64-unknown-linux-musl` (statisch); `tools\crossos-check.ps1`: 25 Fälle, `Dateien: Windows 22 / Linux 22, Abweichungen: 0` (davon 2 Gruppen nur Zeilenenden CRLF/LF); letzter Lauf auf dem heutigen Stand `5032f70`, Protokoll `T:\TEMP\opencode\crossos-24.log`, Exit 0 |
| **Gruppen-JSON plattformgerecht** | ✓ | BOM + 2-Leerzeichen-Einrückung, Zeilenumbruch nach Plattform (CRLF Windows / LF Linux): die Windows- und die Linux-Ausgabe unterscheiden sich **nur** in den Zeilenenden |
| Zweisprachig Deutsch/Englisch | ✓ | `--lang`/`-l`/`SBPUPDOWNGRADE_LANG` (Kern und CLI teilen dieselben Texte, `crates\core\src\locale.rs`); cli-test und groups-test prüfen beide Sprachen |
| Zahlen in der Systemkultur | ✓ | Kommasetzung folgt der **System-**kultur, unabhängig von der Sprache der Meldung (`locale::decimal_point()`) |
| Fehler mit Erklärung | ✓ | CLI und Protokoll hängen `Ursache:` / `Cause:` an jeden Fehler (Parser-Fehler nennen Feld, Position, Hinweis) |
| Einzeldatei ohne installierte Laufzeit | ✓ | `tools\publish.ps1 -Component cli,gui` → `publish\windows\sbpupdowngrade.exe` (1 342 976 B) + `publish\windows\sbpupdowngrade-gui.exe` (8 577 024 B), `publish\linux\sbpupdowngrade` (1 287 448 B) + `publish\linux\sbpupdowngrade-gui` (13 223 688 B, Merkmal `wayland`), `publish\linux-static\sbpupdowngrade` (1 289 328 B, musl, vollständig statisch); **jeweils die reine Anwenderdoku (`README.md`, `README.en.md`) samt `screenshots\` daneben**, die tiefergehende Doku aus `docs\` bleibt im Repository; `-Check` misst jede Datei (Hilfedurchlauf / `ldd`), Exit 0 – letzter Neubau auf dem Stand mit den breiten Pfadfeldern (2026-12-12, Protokolle `T:\TEMP\opencode\publish-lf-22.log`, der Abschlusslauf `publish-lf-24.log` und der danach auf unveränderter Quelle gefahrene `publish-lf-25.log`; davor das Neubau-Paar `publish-lf-13.log` und `publish-lf-14.log` auf dem Stand mit Gegenlesen als Standard und die Veröffentlichung mit ganzem `docs\` daneben in `publish-lf-15.log` bis `publish-lf-21.log`, der abgebrochene `publish-lf-23.log` ist nicht gewertet); die Läufe liefern **bytegleiche** Binärdateien (SHA256-Vorspannen identisch, Nachmessung §4.10 in [testing.md](testing.md)); **neuester Lauf auf Fassung 0.9.1** (Protokoll `T:\TEMP\opencode\yx\publish-091.log`): windows **1 387 008 B** / **8 620 544 B**, linux **1 289 304 B** / **13 225 608 B**, linux-static **1 291 216 B**, `FileVersion` beider Windows-Dateien **0.9.1.0** (§4.28 in [testing.md](testing.md)) |
| Unabhängige Nachprüfung | ✓ | `tools\sbp-inspect.ps1` → `ERGEBNIS: Struktur-Prüfung OK` (Original, `[Mk6]`, `[Mk4]`, `[Mk1]`) |
| Doku nach SolarMonitor-Vorbild | ✓ | `AGENTS.md` (Projektregeln) + `docs\*.md` als eigentliche Doku; `docs\README.md` ist der Einstieg; im Projektordner getrennt: `README.md` / `README.en.md` = **reine Anwenderdoku**, `README-Repo.md` / `README-Repo.en.md` = Repo-Doku (Bau, Prüfsuiten) – alle vier mit Zeiger auf `docs\README.md` |
| Doku-Frische maschinell geprüft | ✓ | `tools\docs-check.ps1` → `ERGEBNIS: Doku-Prüfung OK` (Exit 0) |
| C#-Oberfläche (historischer Maßstab) | ✓ (letzter Lauf) | `gui-test.ps1` **119/119 Prüfungen** – echtes Fenster über UI-Automation, Dateiauswahl, Spaltenfilter, ziehbare Breiten, gemerkte Einstellungen, Gruppenknöpfe; die Suite braucht die C#-WPF-EXE und liegt deshalb außerhalb des Repos (Protokoll §4.12 in [testing.md](testing.md)) |
| **Rust-Oberfläche gebaut** | ✓ | `crates\gui\` (egui/eframe 0.38, reines Rust): Zielfeld + Ordnerwahl, Richtung/Stufe, sieben Ankreuzfelder im Einstellungsfeld plus Gruppenhäkchen, **Verarbeiten**/Abbrechen, zwölf Spalten mit Filterfeldern, ziehbare Breiten, Kopf- und Zeilenhäkchen, Spielstandfeld mit **„Gruppen holen“** / **„Gruppen einsetzen“** (Rückfrage), Gruppenspalte, Sprachumschaltung, Fortschritt + Statuszeile + Protokoll, dunkles Theme wie `App.xaml`, kleinste Fenstergröße 1120 × 620; `cargo build -p sbpupdowngrade-gui` **0 Fehler / 0 Warnungen** |
| **Pfadfelder über drei Viertel der Fensterbreite** | ✓ | `path_field_width` in `crates\gui\src\app.rs`: Ziel- und Spielstandfeld nehmen **75 %** der Fensterbreite (mindestens 200 px), die Knöpfe und Hinweise stehen eine Zeile darunter, das Protokollband ist fest 128 px hoch; nachgemessen über UI-Automation mit `T:\TEMP\opencode\feldbreite-messen.ps1` (dreimal gefahren, je dasselbe): Fensterrahmen **1882 × 1286 px**, `TargetBox` und `SavePathBox` je **1395 px = 74,1 %** der Fensterbreite (930 von 1240 Punkten), `GroupsExtractButton` 159 px, `GroupsApplyButton` 193 px, `RunButton` 222 px, `CancelButton` 156 px; Protokolle `T:\TEMP\opencode\feldbreite-messen.log`, `-2.log`, `-3.log` (§4.13 in [testing.md](testing.md), §3.3 in [gui-and-batch.md](gui-and-batch.md)) |
| **Rust-Oberfläche geprüft** | ✓ | `tools\gui-test-rs.ps1` **194/194 Prüfungen mit Foto-Zweig, 192/192 ohne** über UI-Automation (echtes Fenster), grün gegen Debug-**und** Release-Bau **und gegen die veröffentlichte Datei** (`publish\windows\sbpupdowngrade-gui.exe`, Protokolle `suite-gui-rs-icon.log`, `suite-gui-rs-icon-shot.log`, `suite-gui-rs-icon-publish-shot.log`, die Läufe `suite-gui-rs-validate.log` / `suite-gui-rs-validate-shot.log` und der letzte Lauf gegen die veröffentlichte Datei `suite-gui-rs-24.log` (§4.10 und §4.13 in [testing.md](testing.md)): Startwerte, vier Demobaupläne (4 Blueprints · 76 Bänder · 44 Aufzüge · 304 Rohre · 8 Pumpen), alle Spaltenfilter (Text/Zahl/Größe/Aktion/Warnungen), Kopf- und Zeilenhäkchen, Umwandeln mit Abwahl, Neulesen, Sprachwechsel DE↔EN, Gruppen holen (`150 Baupläne in 11 Gruppen`, `3 einsortiert`, Sammelgruppe `Neu`) und Gruppierung einsetzen (Rückfrage, `.bak`, `Leib +1157 Bytes`), Breiten ziehen und über drei Starts merken, Breiten zurücksetzen, Foto der gemalten Pixel (`--bild`, §3.3 in [gui-and-batch.md](gui-and-batch.md)); Protokoll [testing.md](testing.md) §4.13 |
| **Oberfläche schreibt byte-genau wie die CLI** | ✓ | Suite-Vergleich: `A [Mk6].sbp`, `Bodenlatten [Mk6].sbp`, `Kreisverkehr [Mk6].sbp` – GUI und CLI je **47 295 B**, Inhalt identisch |
| **Oberfläche ruft nur den Kern** | ✓ | `inspector` / `batch` (`scan_target_with`, `run_with` mit Fortschritt und Abbruch) / `edit_pipeline` / `save_groups` / `locale`; keine Format- oder Kostenlogik im Oberflächenpaket, keine zweite JSON- oder Sprachimplementation (`crates\gui\src\app.rs`, `rows.rs`, `table.rs`) |
| **Einstellungen und Abwahl über den Start hinaus** | ✓ | `%APPDATA%\SbpUpDowngrade\gui-settings.json` (Linux `$XDG_CONFIG_HOME`): Zielpfad, Spielfeld, Stufe, Ankreuzfelder, Sprache, Fenstergröße/-lage, gezogene Spaltenbreiten, gemerkte Abwahl je Zielpfad (Original-**und** Ergebnisname); Suite über drei Starts nachgewiesen (Abwahl `A [Mk6]` / `A`, Breite 204 px, `Filter` und `Neu`-Merke) |
| **Bildnachweis der Rust-Oberfläche** | ✓ (Windows) / ✓ (Linux) | Die Oberfläche malt ihr eigenes Bild: `--bild <pfad>` bittet egui um den Abgriff der eigenen Bildphase und schreibt ihn als 24-Bit-BMP (`crates\gui\src\bild.rs`) – im Suite-Fotozweig zuletzt gegen die **veröffentlichte** Datei gemessen **1860 × 1230 px / 6 863 454 B**, daraus 410 515 B PNG; **Vollscan aller 2 287 800 Pixel: 4 673 verschiedene Farbtöne** (auf dem früheren 1024-×-768-Schirm ohne Skalierung: 1024 × 768 / 2 359 350 B, daraus 181 381 B PNG, **3 491 Farbtöne**, §4.24); dabei Bandton `rgb(27,33,41)` 1 531 578 mal (66,9 %), Themasystemfarbe `rgb(18,22,28)` 175 639 mal (7,7 %), Akzentfarbe `rgb(56,198,228)` 19 027 mal (0,8 %). Ein früher gemeldeter Zähler von 12 634 Farbtönen war mit falschem Byteschritt gemessen und ist gestrichen (§4.13 in [testing.md](testing.md)). Zwei Zielordner ergeben **verschiedene** Abgriffe (SHA256-Vorspann `927CC24BD28A09D0` gegen `9991D0DEE643EF27`) – das Bild folgt dem Inhalt (§4.20). Gewöhnliche Bildschirmabgriffe sind hier **kein** Nachweis: `CopyFromScreen` des Fensterrechtecks und `PrintWindow` lieferten für dieses Fenster nur `rgb(255,255,255)` / `rgb(0,0,0)` (nachgemessen, §4.13, §3.3 in [gui-and-batch.md](gui-and-batch.md)). Auf **Linux** ebenso gemessen: veröffentlichte Datei unter WSL Ubuntu (WSLg-Wayland, `DISPLAY=:0`) → **1240 × 820 px / 3 050 454 B**, **2 293 Farbtöne**, Bandton `rgb(27,33,41)` 678 932 mal (66,8 %), `rgb(18,22,28)` 180 560 mal (17,8 %), Akzent `rgb(56,198,228)` 5 243 mal (§4.14 und §4.24 in [testing.md](testing.md); der erste solche Lauf auf dem damaligen WSLg-Schirm: 1024 × 768 / 2 359 350 B, 2 272 Farbtöne) |
| **Linux-Fenster gebaut und laufend – jetzt auch mit Bildnachweis** | ✓ | `cargo zigbuild --release -p sbpupdowngrade-gui --target x86_64-unknown-linux-gnu` und mit Merkmal `wayland` (**13 223 688 B** in der veröffentlichten Datei `publish\linux\sbpupdowngrade-gui`); unter WSL Ubuntu scheitert die reine `x11`-Fassung (WSLg-Xwayland ohne GLX), die `wayland`-Fassung malt – der `--bild`-Abgriff daraus ist die Datei `T:\TEMP\opencode\linux-bild-final\oberflaeche-linux.bmp` (**1240 × 820 px**, **3 050 454 B**, 2 293 Farbklassen, Helfer `linux-bild-final.sh`; der erste solche Lauf auf dem damaligen WSLg-Schirm: `linux-proof\oberflaeche-linux.bmp`, 1024 × 768 / 2 359 350 B, Protokoll `linux-bildlauf.log`). UI-Automation gibt es in WSLg nicht, die Fenstersuite läuft dort also nicht (§4.14 und §4.24) |
| **Oberfläche als Einzeldatei veröffentlicht** | ✓ | `tools\publish.ps1 -Component cli,gui` + `-Check` (Exit 0): **Fassung 0.9.1** `publish\windows\sbpupdowngrade-gui.exe` (**8 620 544 B**) und `publish\linux\sbpupdowngrade-gui` (**13 225 608 B**, Merkmal `wayland`); der 0.9.0-Bau meldete 8 577 024 B und 13 223 688 B (§4.26). Jeweils mit der **reinen Anwenderdoku** (`README.md`, `README.en.md`) und den zwei Fenstersfotos in `screenshots\` daneben – die tiefergehende Doku aus `docs\` wird nicht mehr mitgelegt; die Fenstersuite läuft gegen die veröffentlichte Windows-Datei (**194/194 mit Foto-Zweig**, Protokoll `suite-gui-rs-24.log`, §4.10 in [testing.md](testing.md)), und genau dieser Datei sitzt auch das **Fenstericon** – nachgemessen mit `tools\icon-nachweis.ps1` (**10 Prüfungen, 0 Fehler**, zuletzt gegen die 0.9.1-Datei, Protokoll `T:\TEMP\opencode\yx\icon-nachweis-091.log`, §4.21), die veröffentlichte Linux-Datei malt unter WSL Ubuntu (**Bildnachweis, §4.14**). Auf `linux-static` wird die Oberfläche **nicht** gebaut – statisch gebundene Dateien können die Fenster-Bibliotheken nicht laden (§4.14) |
| **Fenstericon wie die C#-Fassung** | ✓ (Windows gemessen) | `crates\gui\src\icon.rs` (32 × 32 RGBA, 1024 Pixel, 4096 B) aus `assets\SbpUpDowngrade-32.png`, gelegt von `tools\icon-aus-png.ps1`, übergeben mit `viewport.with_icon(...)`; Nachweis über `WM_GETICON` → `GetIconInfo` → `DrawIconEx`: `tools\icon-nachweis.ps1` meldet auf diesem Rechner **10 Prüfungen, 0 Fehler** (Icon-Ebene 48 × 48 / 24 × 24, 100 % der Pixel in Farbton-Nähe des Vorbilds, zuletzt gegen die veröffentlichte 0.9.1-Datei (8 620 544 B, Protokoll `T:\TEMP\opencode\yx\icon-nachweis-091.log`); bei unveränderter Ebene (Vorbildmaß 32 × 32) waren es 7 Prüfungen – großer Icon 32 × 32, 1023 / 1024 Pixel nicht schwarz, **900 Pixel (87,9 %) mit einem Farbton des Vorbilds**, kleiner Icon 16 × 16 256 / 256 nicht schwarz; Protokolle `T:\TEMP\opencode\icon-nachweis-25.log`, `icon-nachweis-24.log`, `icon-nachweis-publish.log`, C#-Vergleich `icon-nachweis-csharp.log` (§4.21 in [testing.md](testing.md)) |
| **Rust-Einzelprüfungen** | ✓ | `cargo test --workspace` → **132 bestanden / 0 failed**: 51 im Kern (`crates\core\src\`, direkt in den Modulen), **6 Integration am versionierten Test-Bauplan** (`crates\core\tests\bauplan_pruefung.rs`: Kenndaten, Kopf/Leib unverändert, Stufengrenzen, Rückbau ohne Schreiben, Rückbau + Neulesen, Stapellauf mit stillschweigender Blobprobe), 11 in der Kommandozeile (`crates\cli\src\main.rs`, darunter zwei für `--report` und eine für das Gegenlesen als Standard), **52 in der Oberfläche** (`crates\gui\src\`: `rows.rs` 10 Zeilenbild/Farben, `table.rs` 14 Spalten-, Breiten- und Filterlogik, `settings.rs` 10 Einstelldatei Rundlauf und C#-Feldnamen, `strings.rs` 6 Beschriftungspaare, `icon.rs` 4 Fenstericon-Pixelmenge/Teilbarkeit/Undurchsichtigkeit, `bild.rs` 3 BMP-Schreiber, `app.rs` 5 Startpfad: Argument vor gemerktem Pfad, unbrauchbares Argument weicht zurück, `--lang`/`--bild` sind kein Ziel) und **12 in den Dateiressourcen** (`crates\winres\src\lib.rs`: `.res`-Schreiber,
`.res`-Leser, Icon-Einlesen, Manifest) – Protokoll §4.15 und §4.26 in [testing.md](testing.md) |
| **Clippy 0 Meldungen** | ✓ | `cargo clippy --workspace --all-targets` (Kern + CLI + Oberfläche) meldet nichts mehr; alle Suiten danach erneut grün (§4.1, §4.2 in [testing.md](testing.md)) |
| **Klon-Nachweis (Git) jetzt als Prüfskript** | ✓ | `tools\clone-test.ps1` → `ERGEBNIS: Klon-Nachweis OK` (Exit 0): `git clone`, Testdatei **SHA256-gleich** (49 618 B / 205 B), `git check-attr` (`text: unset`, `binary: set`), **70 Textdateien: 0 CRLF-Zeilen, 0 Dateien mit BOM**, Bau im Klon ohne Warnungen (im Klonbau des ganzen Workspace: CLI **1 402 368 B**, Oberfläche **8 622 592 B**; die publish-Route – je Bauteil allein, mit `--target` – liefert auf demselben Stand 1 387 008 B / 8 620 544 B, also genau die beiden veröffentlichten Windows-Dateien), danach Rundlauf + CLI + Gruppen + Doku-Check **im Klon** grün. Jüngster Lauf auf dem Veröffentlichungs-Commit `2e1e407` (Tag `v0.9.1`, Protokoll `T:\TEMP\opencode\yx\clone-test-091.log`, §9 in [testing.md](testing.md)); davor der vierzehnte auf `5032f70` (`clone-test-rs13.txt`), der dreizehnte auf `04bf6da` (`clone-test-rs12.txt`), der elfte auf `a7a3798` mit 1 355 264 B / 8 573 440 B und der zehnte auf `9adcf75` (`clone-test-rs-icon.txt`). Der erste Lauf dieses Skripts fand einen UTF-8-BOM in `crates\core\src\save_property_tree.rs` (22 052 → 22 049 B) – entfernt, alle Suiten danach unverändert grün |
| **Import ins Spiel** | ✓ | **am Spiel abgenommen 2026-12-12** (Backlog 1 geschlossen): erzeugte Blueprints stehen im Blueprint-Menü, ebenso der umgebaute echte Spielstand mit gefüllten Untergruppen (§4.25, §4.27 in [testing.md](testing.md)) |

Protokolle: [testing.md](testing.md).

---

## 2. Module

Ein Cargo-Workspace, ein Kern, **zwei Frontends** (Name des Werkzeugs: **`sbpupdowngrade`**, Name der
Oberfläche: **`sbpupdowngrade-gui`**, Projektordner `SatisfactoryBlueprints`):

| Datei | Zeilen | Inhalt | Status |
|---|---|---|---|
| `Cargo.toml` | 26 | Workspace-Mitglieder `crates/core`, `crates/cli`, `crates/gui`, `crates/winres`, `workspace.dependencies` (inkl. `flate2` mit `zlib-rs`-Backend), `[profile.release]` (`lto`, `codegen-units = 1`, `strip`, **kein** `panic = "abort"`) | fertig |
| `crates\core\Cargo.toml` | 12 | Paket `sbpupdowngrade-core`, Bibliothek `sbpupdowngrade_core` | fertig |
| `crates\cli\Cargo.toml` | 15 | Paket `sbpupdowngrade-cli`, Binary `sbpupdowngrade`, Bauabhängigkeit `sbpupdowngrade-winres` (Dateiressourcen nur auf Windows) | fertig |
| `crates\gui\Cargo.toml` | 46 | Paket `sbpupdowngrade-gui`, Binary `sbpupdowngrade-gui`: `eframe` 0.38 (`default-features = false`, Merkmale `accesskit`, `clipboard`, `default_fonts`, `glow`, `system_fonts`, `x11`), `egui` + `egui_extras` 0.38, `rfd` 0.18 (nach Betriebssystem) | fertig |
| `crates\cli\src\main.rs` | 1913 | CLI: `USAGE_DE`/`USAGE_EN`, Optionen (inkl. `--version`/`-V`, `--pipes`/`--no-pipes`, `--lang`, `--save`, `--prune-missing`, `--no-groups`, `--validate` / `--no-validate` über `validate_choice`), Verzeichnismodus (`run_batch`, `--report <datei>` über `write_report_file` / `report_needs_directory`), Gruppenbefehle `groups-extract`/`groups-sync`/`groups-apply`/`groups-list`, Exit-Codes (Usage 1, Blueprint 2, Datei 3, Panic 4), Panic-Hook + `catch_unwind`, Fehlererklärungen; Ausgabelisten (Klassenliste, Fördermittel- und Rohrgruppen) über `culture_cmp` in derselben Reihenfolge wie die C#-Fassung; dazu 11 `#[test]`-Funktionen | fertig |
| `crates\core\src\lib.rs` | 22 | Modultüren des Kerns | fertig |
| `crates\core\src\error.rs` | 59 | `SbpError { kind, message, explanation }`, `ErrorKind::{Blueprint, File, …}`, `SbpResult` | fertig |
| `crates\core\src\io.rs` | 543 | Little-Endian-Reader/Writer (`BinIn`/`BinOut`), `RawString` (Originalbytes behalten), UTF-8/UTF-16, Fundstellen-Recorder | fertig |
| `crates\core\src\blueprint.rs` | 840 | Kopf lesen, zwei Objekt-Header-Layouts, `SaveObjectVersionData`, `ObjectRecord`, Chunk-Framing, Body-TOC, `build_file`, `validate_bodies` | fertig |
| `crates\core\src\object_body.rs` | 1226 | Objekt-Blob-Grammatik (Aktor/Komponente), Property-Header-Modus, Größen-Prüfung, Byte-Bilanz, Größen-Feld-Recorder | fertig |
| `crates\core\src\belts.rs` | 227 | Stufen-Konstanten (Wiki-Daten), Klassen-/Deskriptor-/Rezeptnamen, Einheiten-Formeln, `clamp_mark` | fertig |
| `crates\core\src\belt_editor.rs` | 506 | Messung (Länge/Höhe), Token-Suche/-Tausch, Rezept-Umschreibung, Kostenverschiebung, Warnungen | fertig |
| `crates\core\src\pipes.rs` | 484 | Rohr-/Pumpen-Familien (Mk1/Mk2), Klassen-/Rezept-/Deskriptorpfade, Kostenvektoren, Umbenennungs- und Ordner-Tausch-Tabellen (`rename_table`, `rename_folders_in`) | fertig |
| `crates\core\src\pipe_editor.rs` | 846 | Bogenlängen-Messung (kubische Hermite-Spline), Plan, Kostenverschiebung, Rezept-Umschreibung, FString-Umbenennung mit Größen-Fortschreibung, Abdeckungprüfung | fertig |
| `crates\core\src\plan.rs` | 169 | `EditPlan`, `Measurement`, `PipeMeasurement`, Anzeige des Plans | fertig |
| `crates\core\src\inspector.rs` | 220 | `BlueprintSummary` (`max_mk`, `belts_by_mark`, `object_headers_size`, `clamp_target(delta)` mit Mk6/Mk2-Obergrenze) für CLI- und Oberflächen-Anzeigen | fertig |
| `crates\core\src\edit_pipeline.rs` | 560 | eine Datei: `run`/`preview`, Zielname (`derive_output_path`), Rohr-Pass, `.sbpcfg`-Kopie, Backup, Überschreib-Schutz (`is_same_file`), Nachkontrolle, **Gegenlesen des geschriebenen Ergebnisses** (`EditOptions.validate` → `written.validate_bodies()`, Bilanz nur auf `validate_report`), **Gruppen-Umbenennung** (`update_group_file` → `save_groups::resolve_group_file` + `save_groups::try_rename_entry`) | fertig |
| `crates\core\src\batch.rs` | 603 | ein Verzeichnis: `find_blueprints`, `scan_target`/`scan`/**`scan_target_with`** (mit `Progress`), `block_collisions`, `run`/`run_directory`/**`run_with`** (Fortschritts- und Abbruch-Haken, `Cancel`; die kurzen Namen bleiben reine Weiterleitungen, damit die CLI-Ausgabe byte-identisch bleibt), `BatchOptions` (auch `validate` / `validate_report`), `BatchItem`, `BatchReport::text` (Blob-Bilanz je Datei nur im Berichttext, §4.23) | fertig |
| `crates\core\src\save_archive.rs` | 493 | Spielstand lesen und neu schreiben: Kopf, Chunks, Tag-Bereich mit **rohen** Tag-/Wertbytes, Chunk-Neukomprimierung (`Compression::new(6)` = C# `Optimal`), `is_locked` | fertig |
| `crates\core\src\save_body_layout.rs` | 584 | Größenfelder des Save-Leibs (`dataBlobBinaryLength` je Property, `totalBodyRestSize`, `TOTAL_REST_SIZE_OFFSET`), Complete-Tag-Prüfung (`saveVersion ≥ 53`, `UE5 ≥ 1012`), `verify_records`, `is_blueprint_subsystem` | fertig |
| `crates\core\src\save_property_tree.rs` | 613 | Property-Baum des Spielstands (Gruppen → Untergruppen → Bauplannamen), UTF-16-Namen, Umbenennen und Umziehen im Tag-Bereich | fertig |
| `crates\core\src\save_groups.rs` | 2806 | Kern der Gruppierung: `resolve_save`, `resolve_group_file` (absolute Suche, höhere Ordner), `default_path`, `extract` / `extract_with_sync`, `sync` + `GroupSyncReport` (`file_into`, `collect_sbp_files`, `enumerate_sbp_files`), `apply`, `build_category_array`, `patch_body`, `round_trip_check`, `GroupIndex`, `try_rename_entry`, `list_rows`, `nummeriere_prioritaeten` + `plausible_prioritaet` (Menü-Prioritäten, §6.2 in [blueprint-groups.md](blueprint-groups.md)), Gruppen-Datei-Format (`load_file`/`save_file` über `json.rs`) | fertig |
| `crates\core\src\json.rs` | 435 | kleiner JSON-Leser/Schreiber ohne Fremd-Abhängigkeit; `parse` überspringt eine BOM (die Gruppen-Datei wird mit BOM geschrieben), `line_break()` liefert die Zeilentrennung der Plattform (wie .NET `JsonSerializerOptions.NewLine`) | fertig |
| `crates\core\src\locale.rs` | 283 | zweisprachiger Helfer `t(de, en)`, `detect()`, `decimal_point()`, `fixed`/`compact`; Sprache wird bei jedem Aufruf gelesen | fertig |
| `crates\core\src\vectors.rs` | 163 | Vektor-/Quaternion-Helfer für die Bogenlängen-Messung | fertig |
| `crates\core\examples\compress-probe.rs` | 71 | Beweiswerkzeug: Kompressionsstufen 5/6/9 gegen die in einer `.sbp` steckenden Chunkgrößen | fertig |
| `crates\core\tests\bauplan_pruefung.rs` | 287 | **Integrationprüfungen** am versionierten Test-Bauplan (6 `#[test]`): Kenndaten wie nachgemessen, unveränderter Plan behält Kopf und Leib, Zielstufe in den Grenzen, Rückbau ohne Schreiben, Rückbau + Neulesen (byte-genau gegen die selbst geschriebene Datei), **Stapel ohne Blob-Bilanz** (`stapel_laest_die_blobprobe_stillschweigend`, §4.23) | fertig |
| `crates\gui\src\main.rs` | 61 | Fenster bauen: `ViewportBuilder` mit Größe/Lage aus der Einstelldatei (Vorgabe nur ab 1120 × 620), Titel `SbpUpDowngrade`, `viewport.with_icon(...)` für das Fenstericon, die Startkette (`--lang`, `--bild <pfad>`) an `App::new` übergeben | fertig |
| `crates\gui\src\app.rs` | 2445 | das Fenster: Zielfeld + Ordnerwahl (`rfd`), Richtung/Stufe, sieben Ankreuzfelder des Einstellungsfelds (darunter `Objekte gegenlesen`) und das Gruppenhäkchen, **Verarbeiten**/Abbrechen, Tabelle, Protokoll, Fortschrittsbalken + Statuszeile, Rückfrage (Modal mit `Ja`/`Nein`) vor dem Gruppenspielstand-Schreiben, Ordner im Dateimanager öffnen; die **Pfadfelder nehmen drei Viertel der Fensterbreite** (`path_field_width`), Knöpfe und Hinweise stehen eine Zeile darunter; Arbeit im **Arbeitsfaden** (`std::sync::mpsc`, Abbruch über `Arc<AtomicBool>`, `request_repaint`), Einstellungs- und Abwahl-Merken (`on_exit` + Entprellung 400 ms), Status semantics wie `Say()`/`Append()` der C#-Fassung; das Gegenlesen hängt dort am Ankreuzfeld (`validate: self.validate` und `validate_report: self.validate`, werksmäßig aus – die Kommandozeile liest dagegen standardmäßig gegen, §4.23) | fertig |
| `crates\gui\src\rows.rs` | 441 | `ItemView` (fertiges Zeilenbild aus `BatchItem`): Zelltexte, Statusfarbe, Gruppenzelle (`group_of`: erst Name der Datei, dann Name des Ergebnisses), Menschen-Größenangabe über `locale::compact`; dazu 10 Einzelprüfungen (Status, Farbe, Ursache, übersprungen, Testlauf, Größenangabe) | fertig |
| `crates\gui\src\table.rs` | 501 | zwölf Spaltenvorgaben (Raster/Breiten wie `MainWindow.Table.cs`), Filterauswertung (Text, Zahlen mit `>=`/`<=`/`!=`, Einheiten `KB`/`MB`), Zeilenzusammenfassung, Breitenplanung (Sterne + Restspalte); dazu 14 Einzelprüfungen (Spaltenschlüssel, Breitenplan, vier Filterarten) | fertig |
| `crates\gui\src\settings.rs` | 630 | Einstelldatei `gui-settings.json` lesen/schreiben über `core::json` (kein Fremd-JSON): Zielpfad, Stufe, Ankreuzfelder, Spielfeld, Sprache, Fenstergröße/-lage, gezogene Spaltenbreiten, gemerkte Abwahl je Zielpfad; Lesen liegt in `Settings::from_text()` (prüfbar ohne `%APPDATA%`); dazu 10 Einzelprüfungen (Rundlauf schreiben→lesen, C#-Feldnamen, BOM, Stufengrenzen, Dateiname) | fertig |
| `crates\gui\src\strings.rs` | 346 | alle Beschriftungen und Meldungen Deutsch/Englisch (ein `text!`-Raster, das zusätzlich die Prüftabelle `TEXTS` anlegt); Prüfsprachschloss `sprachzugang()`; dazu 6 Einzelprüfungen (Vollständigkeit, Platzhalter, Sprachumschaltung) | fertig |
| `crates\gui\src\theme.rs` | 125 | dunkles Theme (Anthrazit + Türkis) wie `App.xaml` der C#-Fassung, dazu Raummaße und Textstile (`item_spacing`, `button_padding`, `interact_size`, Small 11,5 / Body 13,0 / Button 13,0 / Monospace 12,5 px) | fertig |
| `crates\gui\src\icon.rs` | 75 | **Fenstericon** als Pixelkonstante: `ICON_SEITE = 32`, `ICON_RGBA` (1024 Pixel, 4096 B), gelegt von `tools\icon-aus-png.ps1` (Alpha deckend, Grundfarbe `21,26,33`), übergeben mit `viewport.with_icon(...)`; dazu 4 Einzelprüfungen (Pixelmenge, quadratische durch Vier teilbare Seite, nicht einfarbig, jedes Pixel undurchsichtig) | fertig |
| `crates\gui\src\bild.rs` | 117 | **Bildnachweis** `--bild <pfad>`: egui-Abgriff der eigenen Bildphase als unverändertes 24-Bit-BMP schreiben (kein Fremdabhangigkeit, eigener BMP-Schreiber); dazu 3 Einzelprüfungen (Kopf und Größe, Füller am Zeilenende, getrennte Zeilenfolgen) | fertig |
| `crates\winres\Cargo.toml` | 17 | Paket `sbpupdowngrade-winres` (`publish = false`, **keine Fremdabhängigkeiten**) – nur von `crates\cli\build.rs` und `crates\gui\build.rs` benutzt | fertig |
| `crates\winres\src\lib.rs` | 1096 | **.res-Schreiber und -.res-Leser in reinem Rust**: Icon-Datei einlesen, `VersionInfo` (DE- und EN-Zweig), Manifest ohne `dpiAware`, `DESIGNINFO`; 12 Einzelprüfungen | fertig |
| `crates\cli\build.rs` / `crates\gui\build.rs` | 11 / 10 | rufen `sbp_winres::bau_ressourcen` (Windows-only) und geben die Datei mit `cargo::metadata=ressourcen=…` weiter, damit der Bau warnungsfrei bleibt | fertig |
| `crates\winres\examples\res-vergleich.rs` | 94 | Gegenprobe gegen ein von `rc.exe` gelegtes `.res`-Vorbild: „Dateien bytegleich: true“ (41 124 B) | fertig |
| `tools\sbp-inspect.ps1` | 163 | unabhängiger Struktur-Check (PowerShell-Implementierung) | fertig |
| `tools\sbp-diff-body.ps1` | 82 | Body-für-Body-Vergleich mit Klassifizierung | fertig |
| `tools\roundtrip-test.ps1` | 88 | 5 Rundläufe + Diff (inkl. `--no-pipes`-Variante und Rohr-Fall), jeder Fall räumt seine Alt-Ergebnisse weg | fertig |
| `tools\cli-test.ps1` | 119 | 29 Fälle / 32 Prüfungen (CLI) inkl. Fehlerfälle, Sprachen, Fehlererklärungen, Rohr-Optionen, `--version` / `-V` | fertig |
| `tools\batch-test.ps1` | 140 | 10 Szenarien / 29 Prüfungen Stapelmodus (Kollisionen, Fehlerisolierung, `--no-overwrite`, …) | fertig |
| `tools\groups-test.ps1` | 420 | 68 Prüfungen Gruppierung über die CLI, immer an einer **Kopie** des eingefrorenen Spielstands: `groups-extract` / `groups-list` / `groups-apply`, `groups-sync` (Gruppen-Datei eines höheren Ordners finden, neue Dateien in `Neu`/Ordner-Untergruppe einsortieren, Umbenannte erben die alte Untergruppe, zweiter Lauf unverändert), Umbenennung mit `renamed`, UTF-16-Name, Gespenstname ohne `.sbp`, gelöschte Datei, `.bak`-Ablauf, `--prune-missing`, Umwandlung mit Gruppen-Umbenennung, `--no-groups`, Fehlerpfade, DE/EN-Hilfetexte | fertig |
| `tools\crossos-check.ps1` | 297 | **Windows-Rust gegen Linux-Rust** über WSL: 25 Fälle in zwei Phasen (Zustand A → Gruppen-Datei ändern → Zustand B), darunter Stapel mit `--report`; maskiert Lauf-Artefakte, `.sav` strukturell | fertig |
| `parity-check.ps1` (175 Zeilen, **nicht mehr im Repository**) | 175 | **C# gegen Rust**: fuhr die vier Suiten mit beiden Programmen und verglich Konsolenausgaben und Ergebnisdateien (`.sav` strukturell, Gruppen-Zeitstempel überdeckt, Programmname überdeckt) – Protokoll §2.1 | letzter Stand |
| `tools\publish.ps1` | 194 | Einzeldateien für `windows`, `linux`, `linux-static` – **Kommandozeile und Oberfläche** (`-Component cli,gui`, `-Target`); Oberfläche nur auf `windows` und `linux` (glibc, Merkmal `wayland`); kopiert die **reine Anwenderdoku** (`README.md` + `README.en.md`) und alle Bilder aus `screenshots\` daneben, räumt ein `docs\` einer früheren Veröffentlichung weg und meldet „Anwenderdoku dazu: README.md, README.en.md und N Bilder in screenshots\“; `-Check` misst jede Datei (Hilfedurchlauf bei der Kommandozeile, Linux über WSL; `ldd`-Bindung bei der Oberfläche) | fertig |
| `tools\clone-test.ps1` | 114 | **Klon-Nachweis**: `git clone`, SHA256 der Testdateien Original ↔ Klon, `git check-attr` auf die Testdatei, Zeilenenden- und BOM-Prüfung aller Textdateien (Bytes gelesen), Bau im Klon ohne Warnungen, danach Rundlauf-, CLI-, Gruppen- und Doku-Check im Klon; Exit 0 | fertig |
| `tools\docs-check.ps1` | 154 | Doku-Frische: Banner/Stand gegen Quelländerungen (über `*.rs`, `*.toml`, `*.ps1`), Dateimap-Vollständigkeit in `AGENTS.md`, Index + Links, Bildverweise in der Doku (`![…]` muss eine echte Datei treffen), keine Testartefakte im Projekt | fertig |
| `gui-test.ps1` (1186 Zeilen, **nicht mehr im Repository**) | 1186 | **Suite aus dem C#-Projekt** (119 Prüfungen, UI-Automation): lief gegen die C#-WPF-EXE und bleibt der **Maßstab** der Rust-Oberfläche | unverändert (C#-Maßstab) |
| `tools\gui-test-rs.ps1` | 1264 | **Suite der Rust-Oberfläche** (192 Prüfungen ohne `-Shot`, 194 mit Foto-Zweig, UI-Automation): Startwerte, vier Demobaupläne, alle Spaltenfilter, Kopf-/Zeilenhäkchen, Umwandeln mit Abwahl, zweiter Durchlauf, **GUI-Ergebnis byte-genau gegen die CLI**, Gruppen holen/umbenennen/einsetzen (Rückfrage, `.bak`, Spielstand-Inhalt), Neulesen, Sprachwechsel, Breiten ziehen/merken/zurücksetzen, Abwahl über drei Starts, Foto. **Nicht** geschaltet werden die Ankreuzfelder des Einstellungsfelds – das Gegenlese-Ankreuzfeld prüfen die Einstellungs-Einzelprüfungen in `settings.rs` (Standard aus, Rundlauf über die Einstelldatei) | fertig |
| `tools\icon-aus-png.ps1` | 130 | **Icon-Quelltext legen** (Windows, System.Drawing): `assets\SbpUpDowngrade-32.png` → RGBA-Pixel → `crates\gui\src\icon.rs` (`-Alpha deckend` als Vorgabe, Grundfarbe `-Grundfarbe 21,26,33`; anderer Wert lässt die Vorlagenalpha stehen), schreibt **LF** (sonst blockiert `git add` die Datei) und meldet undurchsichtige Pixel sowie verschiedene Farbwerte | fertig |
| `tools\icon-nachweis.ps1` | 331 | **Fenstericon nachweisen** (Windows): `WM_GETICON` (groß/klein) → `GetIconInfo` + `GetObject` (echte Kantenlänge) → `DrawIconEx` in ein 32-Bit-Speicherbild; prüft Kantenlänge, nicht schwarze Pixel, Farbton-Treffer (nur bei unveränderter Kantenlänge) bzw. Hellanteil und hellsten Pixelwert (bei umrechneter Icon-Ebene) und Farbtonnähe – 10 Prüfungen am heutigen Stand, 7 bei Vorbildmaß; DE/EN mit `Ursache:` / `Cause:`, Exit 0/1/2 (§4.21 in [testing.md](testing.md)) | fertig |
| `AGENTS.md` (Projektordner) | 721 | verbindliche Projektregeln: Doku-Regel + Änderung→Artikel-Tabelle, Dateimap (jede `.rs`/`.toml`/`.ps1`), kritische Fallen, Test-Workflow, Umgebung | fertig |
| `README.md` / `README.en.md` (Projektordner) | 288 / 283 | **reine Anwenderdoku** Deutsch / Englisch: was das Programm tut, die zwei Programmteile samt Published-Größen, Fensterbedienung Schritt für Schritt, Kommandozeile + Exit-Codes, Dateiablage, Gruppen, Meldungstexte und häufige Fälle, Was-noch-nicht-geprüft, Weiterlesen – **kein Bauweg, keine Prüfsuiten**; Zeiger auf `docs\README.md` und `README-Repo.md` | fertig |
| `README-Repo.md` / `README-Repo.en.md` (Projektordner) | 197 / 190 | Repo-Doku Deutsch / Englisch: Build (Cargo + zigbuild), Beispiel, Prüfbefehle, Parität, Zeiger auf `README.md` (Anwenderdoku) und `docs\README.md` | fertig |
| `.gitignore` / `.gitattributes` | – | `/target`, `/publish`, `*.log`, generierte `… [MkN].sbp`/`.sbpcfg`, `*.sbp.bak` draußen; LF für Text, `.sbp`/`.sbpcfg`/`.sav`/`.png` binary | fertig |
| `docs\*.md` | 7 Dokumente (+ 2 Bildschirmfotos, 1 Icon) | Einstieg, Status, Tests, Format, Belt-/Rohr-/Kostenregeln, Stapel + Oberfläche, Blueprint-Gruppierung (+ Bildschirmfotos der C#-Oberfläche `SbpUpDowngrade-gui.png` und `SbpUpDowngrade-gui-auswahl.png`, Icon `SbpUpDowngrade-icon.png`) | aktuell (Stand 2026-12-12) |
| `screenshots\` (Projektordner) | 2 Bildschirmfotos | Fenstersfotos der **Rust**-Oberfläche: `oberflaeche-de.png` 400 677 B und `oberflaeche-en.png` 387 164 B, je 1860 × 1230 px – Abgriff mit `--bild <pfad>` (`bild.rs` schreibt ein 24-Bit-BMP, PNG-Umwandlung außerhalb des Repo), in `README.md` / `README.en.md` inline gezeigt und von `tools\publish.ps1` zu jeder Veröffentlichung in `publish\<ziel>\screenshots\` kopiert; Farbklassen und Bildgrößen gemessen in §4.24 in [testing.md](testing.md) | fertig |

Abhängigkeiten: **nur reines Rust**. Im Kern und in der Kommandozeile `flate2` mit
`flate2 = { version = "1", default-features = false, features = ["zlib-rs"] }` – kein C-Backend,
deshalb funktioniert das Kreuzübersetzen nach Linux ohne Cross-Compiler-Installation (cargo-zigbuild +
zig genügen). Das Oberflächenpaket bringt egui/eframe 0.38 (ohne wgpu- und wayland-Merkmale) und `rfd`
0.18 mit; auch das sind reine Rust-Pakete.

```powershell
cargo build --release                                  # target\release\sbpupdowngrade.exe + …-gui.exe
cargo run -p sbpupdowngrade-cli --release -- "test\4x Mixer Mk6.sbp" '+2'
cargo build --release -p sbpupdowngrade-gui            # target\release\sbpupdowngrade-gui.exe
cargo zigbuild --release --target x86_64-unknown-linux-musl   # statische Linux-Fassung
cargo zigbuild --release -p sbpupdowngrade-gui --target x86_64-unknown-linux-gnu --features wayland
cargo test -p sbpupdowngrade-core -p sbpupdowngrade-cli       # 65 Einzelprüfungen (Kern, CLI)
cargo test -p sbpupdowngrade-gui                              # 52 Einzelprüfungen (Oberfläche)
cargo test -p sbpupdowngrade-winres                           # 12 Einzelprüfungen (Dateiressourcen)
cargo test --workspace                                        # 132 Einzelprüfungen
cargo clippy --workspace --all-targets                 # 0 Meldungen
pwsh -NoProfile -File tools\publish.ps1 -Component cli,gui -Check   # Einzeldateien + Messung
```

---

## 3. Bewusste Entscheidungen / Annahmen

- **Port, nicht Neues.** Der Rust-Port folgt dem C#-Original Schritt für Schritt (zuerst
  `Sbp\*.cs` → `crates\core\src\*.rs`, dann `Cli\Program.cs` → `crates\cli\src\main.rs`), damit beide
  Fassungen **dieselben Dateien byte-genau** schreiben und die übernommenen Prüfsuiten denselben
  Erwartungen genügen. Abweichungen vom C#-Verhalten sind in `AGENTS.md` als Fallen festgehalten.
- **Rewrite statt Reserialisieren.** Bänder/Aufzüge: nur die Ziffer in `ConveyorBeltMkN` /
  `ConveyorLiftMkN` wird getauscht; alle Mk-Token sind gleich lang, deshalb bleiben FString-Längen,
  TOC-Größen und Blob-Grenzen gültig. Rohre/Pumpen: Klassenwechsel mit Längenänderung – behandelt
  als **FString-Fundstellen-OP** (jede Umbenennung trägt ihre Längenänderung in `propertySize`,
  `BlobSize`, `BodyFullSize`, `ObjectHeadersSize`, `allObjectsSize`), danach Body-Neuaufbau +
  Neuparsen; Properties werden nie neu serialisiert. Details: [blueprint-format.md](blueprint-format.md) §7.1.
- **Ein Lesedurchlauf.** Ein einzelner Scan ersetzt alle Stufen gleichzeitig – sonst würde
  `+2` Mk4→Mk6 und danach Mk6→Mk8-(klemmt)→… nachziehen (Kaskade). Rohr-Pass läuft vor dem
  Belt-Token-Pass auf der korrigierten Fassung.
- **Rohr-Kosten nach Bogenlänge, nicht Luftlinie.** Kosten = `max(1, round(Bogenlänge/4 m) je Rohr)`
  (Spielformel), Bogenlänge = kubische Hermite-Spline durch `LeaveTangent`/`ArriveTangent`
  (400 Abtastschritte). Beleg: Sweep über 156 Blueprint-Dateien × 60 Modelle ließ genau dieses
  Modell übrig. Details: [belts-and-costs.md](belts-and-costs.md) §3–4.
- **Kompression: `zlib-rs` mit `Compression::best()`.** Blueprint-Chunks werden mit der höchsten
  zlib-Stufe gepackt – das ist die Stufe, die der C#-Fassung (`CompressionLevel.SmallestSize`)
  **byte-genau** entspricht. Mit dem sonst üblichen `miniz`-Backend entstehen gleich lange, aber
  **anders kodierte** Ströme, und jeder Byte-Vergleich der Suiten schlägt fehl.
  `.sav`-Chunks dagegen nutzen `Compression::new(6)` (= C# `CompressionLevel.Optimal`).
  **Ausnahme, gemessen am 146-Blueprint-Korpus:** 85 von 87 Rückbauten sind byte-identisch, 2
  unterscheiden sich allein im **Deflate-Endblock des letzten Chunks** (1 Byte, Body identisch) –
  [blueprint-format.md](blueprint-format.md) §4.1, [testing.md](testing.md) §4.17 e.
- **`.sav`-Parität wird strukturell gemessen.** zlib-rs und .NETs `ZLibStream` können an einzelnen
  Stellen gleich lange, aber unterschiedlich kodierte Ströme wählen. Verglichen werden deshalb
  Dateikopf, Chunk-Tabelle und **entpackter Leib** (`Get-SavParityHash` in
  `tools\crossos-check.ps1`; der frühere C#-Vergleich maskierte dieselben Stellen). Die komprimierten
  Bytes bleiben außen vor.
  Was im Spiel zählt, ist der Leib.
- **Gruppen-JSON mit Plattform-Zeilenumbruch.** BOM, 2-Leerzeichen-Einrückung, camelCase-Schlüssel,
  leere Arrays inline (`[]`), keine `\u`-Escapes für Umlaute, letzte Zeile ohne Umbruch – und als
  Zeilentrennung **CRLF auf Windows, LF auf Linux** (`json::line_break()`, wie .NET
  `JsonSerializerOptions.NewLine`). Die Vergleichssuiten zählen Dateien, die sich **nur** in den
  Zeilenenden unterscheiden, als gleich und weisen sie als eigene Gruppe aus.
- **Reihenfolge beim Einsortieren ist die Datei-Reihenfolge des Systems.** `enumerate_sbp_files` /
  `collect_sbp_files` bilden `Directory.EnumerateFiles(root, "*.sbp", AllDirectories)` nach; die
  Sortierung nach Pfad ist ausdrücklich nachgeholt, damit Windows- und Linux-Lauf dieselbe
  `renamed`-/Einsortierreihenfolge melden.
- **Zahlen folgen der Systemkultur.** Kommasetzung kommt aus `locale::decimal_point()` (auf deutschen
  Systemen Komma), **unabhängig** davon, ob die Meldung Deutsch oder Englisch ist – genau wie in der
  C#-Fassung, die `CurrentCulture` benutzt.
- **Klassenlisten sortieren wie die C#-Sammlung** (`culture_cmp` in `crates\cli\src\main.rs`).
  Der Klassenzensus und die Gruppenlisten der Kommandozeile folgen der Reihenfolge, die die
  C#-`SortedDictionary` liefert: primär kleingeschrieben (`_` steht vor Buchstaben **und** Ziffern),
  bei gleicher Grundform steht der Kleinbuchstabe zuerst. Rusts reine Bytevergleichung stellte
  `Build_PipeSupportStackable` vor `Build_PipelineMK2` – bei 10 von 146 Korpus-Blueprints meldeten die
  beiden Fassungen unterschiedliche Reihenfolgen; nach dem Fix sind es 0. Die Vergleichsregeln sind an
  der C#-Sammlung selbst nachgemessen (47 Paare, `Comparer<string>.Default`, Kultur de-DE; die
  Ziffernfolge ist **nicht** zahlenbewertet: `Mk10` steht vor `Mk2` und vor `Mk9`) – Nachmessung
  [testing.md](testing.md) §4.17 d und §4.18.
  Die **Schreibreihenfolge** der Stapelausgaben ist davon unberührt (Dateiliste nach Pfad,
  `crates\core\src\batch.rs`).
- **Zweisprachigkeit ohne Caching.** Alle Meldungen durch `locale::t(de, en)`; die Sprache wird bei
  **jedem Aufruf** neu gelesen (niemals in `static`-Variablen oder `Lazy`-Tabellen gecacht – sonst
  bliebe die falsche Sprache stehen).
- **Exit-Codes und Panic.** Usage-Fehler 1 (`--help` ist kein Fehler: 0), `ErrorKind::Blueprint` 2,
  `ErrorKind::File` 3; ein Panic wird über `set_hook` + `catch_unwind` gemeldet und endet mit 4
  (Details nur mit `SBPUPDOWNGRADE_DEBUG=1`). Bewusst **kein** `panic = "abort"` im Release-Profil.
- **Gruppierung: die Datei im Blueprint-Ordner ist die Wahrheit, der Spielstand wird nachgezogen.**
  `blueprint-groups.json` im Blueprint-Ordner ist das Arbeitsstück (lesbar, vergleichbar,
  versionierbar). Beim Einspielen gilt: Namen, die im Spielstand stehen und keine `.sbp` im Ordner
  haben, bleiben **unangetastet**; Namen mit `.sbp`, die im Spielstand fehlen, werden
  **hinzugefügt** (fehlende Gruppen werden musterbasiert angelegt); nur `--prune-missing` entfernt
  Spielstand-Einträge ohne Datei. Details: [blueprint-groups.md](blueprint-groups.md) §5.
- **Spielstand byte-nah umbauen, nicht neu serialisieren.** Gespeicherte Tags bleiben mit ihren
  **rohen** Wertbytes stehen; nur Namen und die Größenfelder werden fortgeschrieben
  (`dataBlobBinaryLength` je Property → `totalBodyRestSize` des Leib-Anfangs), danach Chunks neu
  komprimiert, **erneut geparst und mit dem Soll verglichen**, und erst dann ersetzt (Windows
  `ReplaceFileW`, sonst zwei Umbenennungen) mit `.bak`-Sicherung. Ohne Unterschied wird **gar
  nichts** geschrieben. Unterstützt ist nur der Complete-Tag-Modus (`saveVersion ≥ 53` und
  `packageFileVersionUE5 ≥ 1012`); alte oder gesperrte Spielstände werden mit Erklärung abgelehnt.
  Details: [blueprint-groups.md](blueprint-groups.md) §6.
- **Kosten: Identität tauschen, Menge erhalten.** Der Blueprint-Kopf kennt nur Aggregate, keine
  Stückliste je Bauteil. Der Tool verschiebt also vorhandene Mengen von `Desc_<alt>` auf
  `Desc_<neu>` und klemmt an der vorhandenen Menge (mit Warnung).
- **Zeitkristall als Zweitposten von Mk6** wird in gleicher Menge mitverschoben (Quelle Mk6 →
  Ziel < Mk6: die Kristalle „verschenken“ sonst im Blueprint).
- **Stufengrenzen ohne Warnung, und einheitlich benannt.** `belts::clamp_mark`, `pipes::clamp_mark`
  und `BlueprintSummary::clamp_target` begrenzen still; gemeldete Warnungen betreffen nur die
  Header-Kosten (gemessen `4x Mixer Mk6.sbp` mit `+10` und `-10 --dry-run`, §4.2 in
  [testing.md](testing.md)). Deshalb heißt es in der Doku bei Rohren „**bleiben** bei Mk2" (bei `+N`)
  und „**wechseln** auf Mk1" (bei `-N`) – „klemmen" ist dort kein Wort mehr (Regel in `AGENTS.md`).
- **`.sbpcfg` wird byte-genau kopiert** (Layout ist dokumentiert, wird aber nicht umgeschrieben).
- **Rezeptliste:** nur Belt-/Lift-Einträge werden umgeschrieben und dedupliziert; sonstige Rezepte
  bleiben. Fehlt ein benötigter Eintrag, wird er in Normalform angehängt.
- **Unbekannte CLI-Optionen sind Fehler** (Exit 2), statt still ignoriert zu werden. `-2` bleibt ein
  Positionsargument (Delta), nicht eine Option.
- **Stapel: Quellen sind heilig.** Ergebnisnamen hängen vom Inhalt ab, deshalb werden Kollisionen
  (Ziel = eigene/fremde Eingabe, zwei Quellen → ein Ziel) **vor** dem Lauf blockiert und als
  „übersprungen“ gemeldet. Ein Fehler in einem Blueprint bricht den Stapel nicht.
  Im Stapel wird die Gruppen-Datei **immer** gepflegt (die C#-Fassung reicht `--no-groups` nicht an
  den Stapel weiter – der Port hält sich genau daran). Details: [gui-and-batch.md](gui-and-batch.md) §2.3.
- **Oberfläche nach dem Vorbild, nicht aus dem C#-Code übersetzt.** `crates\gui\` ist eigenes Rust
  (egui/eframe 0.38), aber Fläche und Verhalten folgen der C#-WPF-Fassung: gleiche Bereiche, gleiche
  Begriffe, gleiche Statussemantik (Kurzmeldung in der Statuszeile, ausführliche Meldungen im Protokoll),
  gleiche Einstellungsdatei. Alles, was Blueprints angeht, ruft nur den Kern auf
  (`scan_target_with`, `run_with`, `edit_pipeline`, `save_groups`, `locale`) – das Oberflächenpaket kennt
  keine Format- oder Kostenlogik und keine zweite JSON- oder Sprach implementation.
- **Oberflächenarbeit im Arbeitsfaden.** Einlesen und Umwandeln laufen in einem eigenen Faden
  (`std::sync::mpsc`), der der Oberfläche fertige Zeilenbilder (`ItemView`) und Meldungen schickt;
  Abbruch über ein `AtomicBool`, Fortschritt über den Kern-Haken `Progress`. Der Faden hält den
  `egui::Context` und ruft `request_repaint` – die Oberfläche bleibt bedienbar, und der Kern bleibt
  frei von UI-Typen.
- **Ansprache über Bedienungsnamen, nicht über deutsche Sätze.** Die Suite spricht die Felder über
  `accessible_name` an (`TargetBox`, `FilterBoxGroup`, `FileSelectCheckBox`, `RunButton`,
  `SelectAllCheckBox`, `LogBox`, …). egui-Beschriftungen ignorieren `accessible_name` und zeigen den
  sichtbaren (übersetzten) Text – deshalb tragen Knöpfe, Schalter und Felder den Namen, Beschriftungen
  bleiben Sprache. So läuft die Suite trotz Sprachumschaltung.
- **Nur gezogene Spaltenbreiten werden gemerkt.** Wie in WPF: geänderte Breiten entstehen aus dem
  Rahmenvergleich zweier Bildaufbauten (`remember_widths`), ungezogene Sternspalten folgen weiter dem
  Fenster. `Breiten zurücksetzen` löscht die ganze Breiten-Erinnerung.
- **Abwahl wird je Zielpfad gemerkt** (Originalname **und** Ergebnisname, ohne Endung,
  groß-/kleinschnungsunabhängig) und überlebt Neulesen und Neustart; gemeldet wird sie erst beim
  Umwandeln – genau wie die C#-Fassung.
- **Testartefakte gehören nicht ins Projekt:** generierte `.sbp` landen in
  `T:\TEMP\opencode\sbpupdowngrade-*`, Vergleichsläufe in `…\parity-<HHmmss>` und
  `…\crossos-<HHmmss>`; im Ordner `test\` liegen `4x Mixer Mk6.sbp` + `.sbpcfg`.
- **Dokustil wie SolarMonitor:** die eigentliche Doku liegt in `docs\`, `docs\README.md` ist der
  Einstieg, jede Datei mit Doku-Regel-Banner und `**Stand:**`. Im Projektordner ist die Doku bewusst
  getrennt: `README.md` / `README.en.md` sind die **reine Anwenderdoku** (und die einzige Doku-Datei, die
  neben den veröffentlichten Einzeldateien liegt), `README-Repo.md` / `README-Repo.en.md` sind die
  **Repo-Doku** für alle, die bauen und prüfen wollen.
- **Git-Repo im Projektordner** (Branch `main`): `.gitignore` hält `/target`, `/publish`, `*.log` und
  generierte `… [MkN].sbp/.sbpcfg` (inkl. `.sbp.bak`) draußen, `.gitattributes` erzwingt LF für Text
  und markiert `.sbp`/`.sbpcfg`/`.sav`/`.png` als **binary** – ohne das würde Git beim Checkout
  Zeilenenden „reparieren“ und die Byte-Identität der Testdatei zerstören.

---

## 4. Bekannte Grenzen

| Grenze | Auswirkung |
|---|---|
| **Rust-Oberfläche: Fenstersuite nur auf Windows fahrbar** | `crates\gui\` läuft und ist geprüft (192 Prüfungen ohne Foto-Zweig, 194 mit, Windows); die Linux-Fassung ist gebaut, veröffentlicht (**13 223 688 B**) und malt unter WSL Ubuntu tatsächlich (`--bild`-Abgriff gemessen, §4.14) – aber WSLg bietet **keine UI-Automation-Brücke**, die Fenstersuite läuft dort nicht |
| **Fenstericon nur auf Windows nachgemessen** | der Icon sitzt als Pixelkonstante in `crates\gui\src\icon.rs` (32 × 32 RGBA, Vorlage `assets\SbpUpDowngrade-32.png` – dasselbe Icon wie die C#-Fassung). Nachgewiesen mit `tools\icon-nachweis.ps1`: bei der heutigen Icon-Ebene dieses Rechners (48 × 48 / 24 × 24) **10 Prüfungen, 0 Fehler** – 100 % der Pixel in Farbton-Nähe des Vorbilds; bei unveränderter Ebene (Vorbildmaß 32 × 32) waren es 7 Prüfungen mit **87,9 %** wörtlichen Farbton-Treffern ([testing.md](testing.md) §4.21). Auf Linux ist er ebenso eingebaut, dort aber mit diesem Weg nicht messbar (kein Win32/UIA unter WSL) |
| Dichte Prüfung an einem Referenz-Blueprint (`4x Mixer Mk6.sbp`, `headerVersion 2`, `saveVersion 60`, Build 523335); breiter Korpus-Durchlauf über **146 echte Spiel-Blueprints** (1 879 096 B) | `info` stimmt bei allen 146 Dateien (0 Abweichungen), beim Stapel-Rückbau sind **85 von 87** geschriebenen Dateien byte-identisch ([testing.md](testing.md) §4.17) |
| **Deflate-Endblock des letzten Chunks kann anders kodiert sein** | 2 von 87 Korpus-Rückbauten weichen um **1 Byte** ab (Body identisch, Adler-32 gleich, Datei selbst konsistent, gegenseitig lesbar): `zlib-rs` gegen .NET `ZLibStream` – [blueprint-format.md](blueprint-format.md) §4.1. Die ausgewählten Referenzfälle von `tools\parity-check.ps1` bleiben byte-genau, die Korpusfälle sind **nicht** exemptiert |
| **C#-Stapel meldet Objekte in wechselnder Reihenfolge** | 6 Läufe derselben C#-Fassung lieferten 5 verschiedene Zeilenfolgen (sortierter Inhalt immer gleich) – Konsolenvergleiche müssen zeilenunabhängig vergleichen, so macht es `tools\parity-check.ps1`; Rust meldet immer dieselbe Folge ([testing.md](testing.md) §4.17 c) |
| **Spiel-Import nicht geprüft** | Format ist nach Referenz-Parser korrekt; besonders die Rohr-Umklassifizierung (Klassenpfad-Tausch **ohne** `ClassRedirects`) muss das Spiel erst zeigen |
| Kein Blueprint **nur** mit Rohren im Korpus | Rohr-Absolutkosten hängen an der Mehrdatei-Kalibrierung (156 Dateien) + Wiki-Kosten; Rundlauf- und Differenz-Belege stimmen |
| `.sbpcfg`-Inhalt unverändert | Beschreibungstext passt nicht mehr zur neuen Stufe (kosmetisch) |
| Kostenanpassung ist Näherung | Header-Mengen können kleiner sein als die Geometrie → Warnungen sind normal; die Baukosten im Spiel können leicht abweichen |
| Belt-Kostenformel nicht wiki-belegt | Wiki nennt für Bänder nur die Grundkosten des Segments; `ceil(l/2)` ist eigene, plausible Regel (Rohre sind gemessen, [belts-and-costs.md](belts-and-costs.md) §4) |
| `headerVersion != 2`, `serializationVersion != 3`, Chunk-Algo ≠ 3 | Tool bricht mit klarer Meldung ab (bewusst, statt zu raten) |
| Anhänge (Zaun, Förderbrücke, Monitor …) und Rohr-Halterungen/Junctions/Flussanzeigen | bleiben auf ihrer alten Stufe – nicht Aufgabe des Tools |
| Keine Format-Validierung des **Rechtschreib-**Typs (UTF-16-Strings) im Header-Rewrite | Die FString-Fundstellenbehandlung kennt UTF-16 (negatives Längenfeld) und benennt auch solche Strings um; belegt ist das nur an UTF-8-Dateien |
| Stapel an einem kleinen Demo-Ordner erprobt | 3 Kopien desselben Blueprints (zwei oben, eine im Unterordner) – große echte Spielordner in einem Lauf sind nicht protokolliert |
| **Gruppen-Einspielen im Spiel: Ursache gemessen, behoben, im Spiel abgenommen** | Der eingefrorene Referenz-Spielstand wird kopiert, umgebaut und neu geparst. An einem echten Spielstand (`<SPIELSTANDNAME>`, 316 Baupläne) war die Ursache der Sammelgruppe „Unbestimmt“ messbar: **alle 59 eingetragenen Untergruppen trugen die Float-Priorität `ff ff 7f 7f`** (größter Float-Wert) – das Spiel leert solche Untergruppen und heilt sie auch beim erneuten Speichern nicht (22 von 61 Untergruppen des Auto-Spielstands blieben so). `merge` nummeriert unbrauchbare Zahlen jetzt neu (§6.2 in [blueprint-groups.md](blueprint-groups.md)); die Nachmessung der reparierten Datei zeigt **0 Untergruppen mit Riesenwert** und 25 Namen in neun vom Spiel angelegten Untergruppen. Abgenommen: das Spiel lädt diese Datei und zeigt die Untergruppen im Blueprint-Menü gefüllt (Nachmessung der dabei vom Spiel geschriebenen Datei: **61 Untergruppen, 0 mit Riesenwert, 316 Namen**); auch der eigentliche Blueprint-Import ist abgenommen (Backlog 1 erledigt) |
| Spielstand-Patchung nur im Complete-Tag-Modus | nötig sind `saveVersion ≥ 53` **und** `packageFileVersionUE5 ≥ 1012`; ältere, abgeschnittene oder gesperrte Spielstände lehnt das Werkzeug mit Erklärung ab |
| Gruppeneinträge ohne Bauplan-Datei | Namen im Spielstand ohne `.sbp` im Ordner bleiben beim Einspielen unverändert (bzw. werden als „übergangen“ gemeldet); nur `--prune-missing` entfernt sie |
| Spielstand-Sicherung ist eine Datei | `.bak` (bei vorhandener `.bak` mit Zeitstempel) – kein Versionsarchiv |
| Linux-Fassung nur auf WSL-Ubuntu ausgeführt | glibc-Fassung und musl-Fassung laufen dort; andere Distributionen (und echte Hardware) sind nicht einzeln protokolliert |
| Clippy: 0 Meldungen | `cargo clippy --workspace --all-targets` (Kern, Kommandozeile, Oberfläche) meldet nichts mehr; Byte-Formatlogik ist dabei unverändert geblieben (alle Suiten danach erneut grün) |
| Korpus-Durchlauf (146 Blueprints) ist **nicht versioniert** | Die 316 Spieldateien bleiben außerhalb des Repos (`T:\TEMP\opencode\korpus-sbp\`), ebenso die Auswerter `korpus-parity2.ps1`, `korpus-chunks.ps1`, `korpus-kreuz.ps1`, `korpus-objekte.ps1`, `korpus-rueckbau.ps1`, `korpus-stabilitaet.ps1`, `korpus-verteilung.ps1` und die Kulturvergleich-Messung `sfresearch\dotnetprobe\`. Nachvollziehbar ist der Lauf über die Protokollzahlen in [testing.md](testing.md) §4.17 und §4.18, nicht über eingecheckte Dateien |
| **Zeichenvergleich ist ein Modell, keine ICU-Kollation** | `culture_cmp` bildet die C#-Standardvergleichung nach, so wie sie `SortedDictionary` ohne eigenen Vergleich benutzt (47 Paare, 194 echte Klassennamen: 0 verschiedene Positionen). Echte ICU-Mehrebenenregeln – Umlaute über mehrere Gewichtsebenen, Satzzeichen, die übergangen werden – sind **nicht** nachgebaut; Klassennamen sind durchweg ASCII mit `_`, deshalb reicht das Modell dort ([testing.md](testing.md) §4.18) |
| 132 Rust-Einzelprüfungen | 51 im Kern (`crates\core\src\`; darin drei neue Prüfungen an der Menü-Priorität: unbrauchbare Zahlen bekommen eigene Stellen, gesunde bleiben unverändert, eine Einspielung hinterlässt keinen unbrauchbaren Wert), 6 Integration am Test-Bauplan (`crates\core\tests\bauplan_pruefung.rs`), 11 in der Kommandozeile (darunter zwei für `--report` und eine für das Gegenlesen als Standard), **52 in der Oberfläche** (`crates\gui\src\`: `rows.rs` 10, `table.rs` 14, `settings.rs` 10, `strings.rs` 6, `icon.rs` 4, `bild.rs` 3, `app.rs` 5 Startpfad), **12 in den Dateiressourcen** (`crates\winres`); sie prüfen Format, Regeln und Oberflächenlogik, **nicht** das Spiel – und nicht das gezeichnete Fenster (dafür: `tools\gui-test-rs.ps1`, 194 Prüfungen, `--bild` für die gemalten Pixel und `tools\icon-nachweis.ps1` für das Icon) |
| Oberflächenprüfungen sitzen in den Modulen, nicht im Fenster | `rows.rs`, `table.rs`, `settings.rs`, `strings.rs`, `bild.rs`, `icon.rs` und `app.rs` haben je ein `#[cfg(test)]`-Modul; in `app.rs` (2395 Zeilen) sind es die fünf Prüfungen am Startpfad – Ereignisschleife, Arbeitsfaden und Malen haben **keine** Einzelprüfungen, was das Fenster wirklich tut, misst die UI-Automation-Suite |
| Eine statisch gebundene Datei kann kein Fenster öffnen | `publish\linux-static\` enthält deshalb **nur** die Kommandozeile: winit bindet X11 wie Wayland zur Laufzeit per `dlopen` an, und das geht in einer musl-vollständig-statischen Datei nicht (`NoWaylandLib` / „Dynamic loading not supported“); die Linux-Oberfläche ist die glibc-Datei in `publish\linux\` (§4.14 in [testing.md](testing.md)) |

---

## 5. Repo und Versionierung

| Punkt | Stand |
|---|---|
| Repo | `.git` in diesem Repository, Branch **main**; öffentliches Remote `https://github.com/GitHub-TC/SatisfactoryBlueprints` |
| Stand 2026-12-12 | Rust-Port auf **`main`**: Phase 1 Kern + CLI + Parität `2c539e4`, Spielstandebene + Gruppen-JSON + Linux-Aufbau + Plattformvergleich `9e997ce`, Doku- und Skriptumstellung auf Rust `294230b`, Doku-Nachzug `948f274`, nachgemessene Prüfwerte `cb92450`, Klon-Nachweise `562bee6` und `d752ffd`, Rust-Oberfläche `crates\gui\` + Suite `tools\gui-test-rs.ps1` `89f63dc`, Bauweg- und Größen-Nachmessung `-p sbpupdowngrade-cli` `b963e14`, Linux-Fenster unter WSLg + Merkmal `wayland` `ac7a814`, 61 Rust-Einzelprüfungen `86f3ce0`, Clippy-Bereinigung (Kern, CLI, Oberfläche) `4a77423`, Oberflächen-Veröffentlichung in `tools\publish.ps1` `416dbea`, Klon-Nachweis als versioniertes Prüfskript `tools\clone-test.ps1` `28d2e6b`, sechster und siebter Klon-Lauf protokolliert `a49f43a`, **40 Oberflächen-Einzelprüfungen** (`crates\gui\src\`) + Doku dieser Runde `5f3cc05`, achter Klon-Lauf `ea818dd`, Stapelbericht `--report` `eaf3170`, neunter Klon-Lauf `76f738f`, crossOS-Suite mit `--report` `4057a6f`, Korpus-Durchlauf über 146 Spiel-Blueprints `cb7510f`, und diese Runde: Kulturvergleich an der C#-Sammlung nachgemessen (§4.18) mit `culture_cmp`-Feinschliff – Kleinbuchstabe zuerst `10cf64e`, Oberflaechen-Restyle (`app.rs`, `theme.rs`) und Doku-Spaltung in Anwenderdoku (`README.md`, `README.en.md`) und Repo-Doku (`README-Repo.md`, `README-Repo.en.md`) `e34d8e3`, und diese Runde: **Bildnachweis der Oberfläche** (`--bild <pfad>`, `crates\gui\src\bild.rs`, Fotozweig in `tools\gui-test-rs.ps1`) samt Kosten-Rückrechnung über echte Blueprint-Köpfe (§4.19), Linux-Bildnachweis unter WSLg, und der nachgemessene **Startpfad-Fix** (`app.rs`: Startargument vor gemerktem Zielpfad, fünf neue Einzelprüfungen) samt Doku-Runde. **Nach dem Anfangscommit** folgen im öffentlichen Repo die Schritte dieser Runde: Untergruppen-Nummerierung `6df69ff`, Doku der Spiel-Abnahme `80238d3`, Fassungshebung 0.9.1 mit Clippy-Bereinigung der Dateiressourcen `ce5e8b3` (jüngster Stand) |
| C#-Referenz | eigenes C#-Referenz-Repository (Branch **main**, Stand `9b2966c`) – unverändert gepflegt, Quelle der übernommenen Suiten und der WPF-Oberfläche |
| Remote | `https://github.com/GitHub-TC/SatisfactoryBlueprints` (öffentlich), Branch `main`, Tag **`v0.9.1`** mit den drei ZIP-Paketen – `sbpupdowngrade-0.9.1-windows-x86_64.zip` 5 174 113 B, `sbpupdowngrade-0.9.1-linux-x86_64.zip` 7 370 119 B, `sbpupdowngrade-0.9.1-linux-static-x86_64.zip` 1 316 135 B – und `SHA256SUMS-0.9.1.txt` (§4.28 in [testing.md](testing.md)). Der ältere Tag **`v0.9.0`** bleibt stehen, weil er die Zeit vor der Gruppen-Korrektur zeigt: seine Binärdateien kennen die Prioritäts-Nummerierung nicht |
| Veröffentlichung 0.9.1 (gebaut und gepackt 2026-12-12) | ✓ | `tools\publish.ps1 -Component cli,gui -Check` → `publish\windows\sbpupdowngrade.exe` **1 387 008 B**, `publish\windows\sbpupdowngrade-gui.exe` **8 620 544 B**, `publish\linux\sbpupdowngrade` **1 289 304 B**, `publish\linux\sbpupdowngrade-gui` **13 225 608 B**, `publish\linux-static\sbpupdowngrade` **1 291 216 B**; `FileVersion` / `ProductVersion` beider Windows-Dateien **0.9.1.0**, `.rsrc` 41 384 B / 41 424 B, `--version` meldet `sbpupdowngrade 0.9.1` (§4.28 in [testing.md](testing.md)) |
| Geschichte | Die Entwicklung lief in einem privaten Repository (43 Schritte). Das öffentliche Repo beginnt mit **einem Anfangscommit** auf dem Stand 0.9.0; die Commit-Hashes der Zeile oben gehören zu dieser Vorgeschichte und sind im öffentlichen Repo nicht mehr vorhanden. Die Mess- und Protokollgeschichte bleibt vollständig in [testing.md](testing.md) und dieser Datei |
| versioniert | Code, `docs\`, `AGENTS.md`, `README.md` + `README.en.md` (Anwenderdoku), `README-Repo.md` + `README-Repo.en.md` (Repo-Doku), alle Prüfskripte **und die Testdateien** `test\4x Mixer Mk6.sbp` + `.sbpcfg` (sie sind der Beleg für alle gemessenen Offsets) |
| `.gitignore` | `/target`, `/publish`, `*.log`, generierte `**/*\[Mk*\].sbp` / `**/*\[Mk*\].sbpcfg`, `*.sbp.bak`, `*.sav.tmp`, `*.groups.tmp` (geprüft mit `git check-ignore -v --stdin`) |
| `.gitattributes` | `* text=auto eol=lf`; `*.sbp`, `*.sbpcfg`, `*.sav`, `*.png`, `*.ico` = **binary**. Ohne diese Zeile würde Git beim Checkout Zeilenenden „reparieren" und jeder Vergleich von Gruppen-JSON oder Protokollzeilen Zeilenenden-Unterschiede melden |
| Git-Config | **systemweit** auf diesem Rechner `core.autocrlf = true`; im Repo lokal `core.autocrlf = false` und `core.safecrlf = true` – die lokale Config wirkt jedoch **nicht** in Klonen, dort schützt nur die versionierte `.gitattributes` |

Nachweis, dass Git die Testdatei wirklich nicht anfasst – seit 2026-12-12 mit dem versionierten Skript
`tools\clone-test.ps1` (Klon nach `T:\TEMP\opencode\git-clone-test-rs`, Protokolle in
[testing.md](testing.md) §9): SHA256 von `4x Mixer Mk6.sbp` (49 618 B) und `.sbpcfg` (205 B) identisch
zum Original, `git check-attr` auf die Testdatei (`text: unset`, `binary: set`), zuletzt **70** geprüfte
Textdateien mit **0** CRLF-Zeilen **und 0** BOM-Dateien (in den Läufen sechs bis neun waren es 60, später 66),
Warnungen-freier Klon-Bau beider Ausgaben (`sbpupdowngrade.exe` **1 358 336 B**,
`sbpupdowngrade-gui.exe` **8 578 560 B** im Klonbau des ganzen Workspace auf dem Stand `5032f70` mit den
breiten Pfadfeldern; in derselben Klonkopie liefert die publish-Route – je Bauteil allein, mit `--target`
– **1 342 976 B** / **8 577 024 B**, also genau die veröffentlichten Größen, Protokoll
`klon13-pub.log`; gemessene Ursache für den Unterschied: die `flate2`-Merkmale einigen beim gemeinsamen
Bau und die `--target`-Angabe wirkt auf die Oberfläche)
und Rundlauf +
CLI-Test + Gruppen-Test + Doku-Check grün im Klon (zuletzt Stand `0947bcb`, sechzehnter Lauf, Protokoll
`clone-test-rs15.txt` und `clone-test-rs16.txt`; davor `5032f70` (`clone-test-rs13.txt`), `04bf6da` (`clone-test-rs12.txt`) und `a7a3798`, `9adcf75`, `eaf3170`, `5f3cc05`, `a49f43a` und `28d2e6b` mit dem
Prüfskript selbst und `89f63dc` mit der Rust-Oberfläche im Klon – die Läufe sechs bis neun melden
dieselben Zahlen, nur die Kommandozeile ist mit `--report` um 8 704 B größer). Wichtig dabei: dieser
Rechner steht **systemweit** auf `core.autocrlf = true` – ohne die **versionierte** `.gitattributes`
brachte ein Clone alle 44 Textdateien mit CRLF (ebenfalls in testing.md §9 protokolliert). Genau so wirkt
ein verirrter UTF-8-BOM: der Lauf auf `416dbea` fand einen in `crates\core\src\save_property_tree.rs`,
entfernt, seither meldet der Klon-Test **0** BOM-Dateien.

---

## 6. Backlog

1. **Spiel-Akzeptanz** – **erledigt 2026-12-12**: erzeugte Dateien sind nach
   `%LOCALAPPDATA%\FactoryGame\Saved\SaveGames\blueprints\<SPIELSTAND>\` kopiert und das Spiel neu
   geladen worden (`.sbp` **+** `.sbpcfg`, Ablauf in [README.md](README.md)) – die Baupläne stehen im
   Blueprint-Menü, auch die umklassifizierten Rohre und Pumpen (Klassenpfad-Tausch ohne
   `ClassRedirects`, umbenannte `mConnections`-Instanznamen, `mPowerInfo`-Blockgrößen Mk2 103 B /
   Mk1 100 B). Ebenso die andere neue Seite: **ein echter Spielstand mit `groups-apply` umgebaut** –
   68 Prüfungen grün an einer Kopie des echten Stands, C# und Rust darauf bytegleich (§4.25 in
   [testing.md](testing.md)), und dieser Stand ist im Spiel geladen worden: die Untergruppen erscheinen
   **gefüllt**, die Nachmessung der dabei vom Spiel geschriebenen Datei meldet **61 Untergruppen, 0 mit
   unbrauchbarer Menü-Priorität, 316 Namen** (§4.27). Die Abnahme hatte eine echte Ursache gezeigt und
   behoben: `ff ff 7f 7f` als Menü-Priorität leert eine Untergruppe (§6.2 in
   [blueprint-groups.md](blueprint-groups.md)). Übrig bleibt kein offener Abnahmapunkt, sondern ein
   Korpus-Loch: ein Blueprint **nur** mit Rohren existiert im Korpus nicht
   („Weitere Test-Blueprints“ in [testing.md](testing.md) §5).
2. **Rust-Oberfläche – gebaut, geprüft, veröffentlicht, mit Bildnachweis auf Windows und Linux:**
    `crates\gui\` (egui/eframe) spricht denselben Kern über `inspector` / `batch` / `edit_pipeline` /
    `save_groups` / `locale` an, `tools\gui-test-rs.ps1` fährt **192 Prüfungen ohne Foto-Zweig, 194 mit** gegen das echte Fenster
    (grün, Protokoll §4.13 in [testing.md](testing.md)) – zuletzt auch gegen die **veröffentlichte**
    Datei `publish\windows\sbpupdowngrade-gui.exe` (§4.10, Protokolle `suite-gui-rs-24.log` und
    `suite-gui-rs-25.log`). Der Maßstab, an dem diese Oberfläche gebaut wurde, war die C#-Suite
    `gui-test.ps1` (119 Prüfungen, Protokoll §4.12). **Veröffentlicht 2026-12-12, zuletzt in
    Fassung 0.9.1:** `tools\publish.ps1 -Component cli,gui` liefert
    `publish\windows\sbpupdowngrade-gui.exe` (**8 620 544 B**) und
    `publish\linux\sbpupdowngrade-gui` (**13 225 608 B**, Merkmal `wayland`) – der frühere 0.9.0-Bau
    meldete 8 577 024 B / 13 223 688 B (§4.26, §4.28),
    jeweils mit der reinen Anwenderdoku (`README.md`, `README.en.md`) und den zwei Fenstersfotos in
    `screenshots\` daneben, die tiefergehende Doku aus `docs\` bleibt im Repository; auf `linux-static`
    bleibt die Oberfläche bewusst draußen, weil
    eine vollständig statisch gebundene Datei X11 wie Wayland nicht per `dlopen` laden kann.
    **Bildnachweis erbracht (Windows und Linux):** `--bild <pfad>` schreibt den egui-Abgriff der eigenen
    Bildphase als 24-Bit-BMP (`crates\gui\src\bild.rs`), zuletzt gegen die veröffentlichte Datei gemessen
    **1860 × 1230 px / 6 863 454 B**, daraus 410 515 B PNG; Vollscan aller 2 287 800 Pixel:
    **4 673 verschiedene Farbtöne**
    (§4.24; derselbe Vollscan einen Stand vorher, Datei 8 573 440 B: 4 209 Farbtöne; der frühe Lauf auf
    dem 1024-×-768-Schirm: 1024 × 768 / 2 359 350 B / 786 432 Pixel /
    **3 491 Farbtöne**, §4.13, §3.3 in [gui-and-batch.md](gui-and-batch.md)) –
    Bildschirmabgriffe von außen (`CopyFromScreen` des Fensterrechtecks, `PrintWindow`) liefern für dieses
    Fenster dagegen nur einfarbige Flächen. Auch auf **Linux** gemessen: die veröffentlichte Datei malt
    unter WSL Ubuntu (WSLg-Wayland) dasselbe Fenster und schreibt denselben Abgriff (1240 × 820 px /
    3 050 454 B / 2 293 Farbklassen, Exit 0, §4.14 und §4.24). **Nachgemessener Fehler und seine Behebung:** ein Ziel als Startargument
    wurde ignoriert, weil `restore_preferences` den gemerkten Zielpfad darüber setzte – jetzt hat das
    Argument den Vorrang, wie in der C#-Fassung (§4.20 in [testing.md](testing.md), fünf neue
    Einzelprüfungen in `app.rs`). Das **Fenstericon** ist gelegt und nachgemessen: `crates\gui\src\icon.rs`
    trägt dieselben 32 × 32 RGBA-Pixel wie die C#-Fassung (Vorlage `assets\SbpUpDowngrade-32.png`),
    nachgewiesen mit `tools\icon-nachweis.ps1` – bei Vorbildmaß 32 × 32: 7 Prüfungen, 0 Fehler; beim
    Icon-Stand dieses Rechners (Ebene 48 × 48 / 24 × 24): 10 Prüfungen, 0 Fehler (§4.21 in
    [testing.md](testing.md)).
    Offen bleibt die UI-Automation auf
    Linux (in WSLg nicht vorhanden, deshalb läuft dort die Fenstersuite nicht).
3. **Weitere Test-Blueprints** – **breit nachgemessen 2026-12-12:** alle 146 Spieloriginale eines
   Korpus (1 879 096 B, SaveVersion 46/52/60, 1-9 Chunks) durch beide Fassungen; `info` ohne
   Abweichung, 87 Rückbauten (85 byte-identisch), Protokoll §4.17 in [testing.md](testing.md). Damit
   ist auch der **große Blueprint mit vielen Chunks** erledigt: `4x Manufaktor Mk6.sbp` (52 016 B,
   9 Chunks, Body 1 092 686 B, 1031 Objekte) – Objektkopf läuft über Chunks 1-2, 5-7 Objekt-Blobs je
   großem Blueprint überschreiten Chunkgrenzen (blueprint-format.md §4). Ein Objekt-Blob **über
   128 KiB** existiert im Korpus nicht (größtes Blob 4129 B), bleibt also unprobiert. **Offen bleibt
   der Blueprint nur mit Rohren:** keiner der 16 Korpus-Blueprints mit Rohren hat ausschließlich Rohre
   (am nächsten: `Aluschrott Raffinerie.sbp`, 6625 B, 4 Rohre, 0 Bänder, 3 Aufzüge).
4. **Rust-Einzelfunktionstests** – **erledigt 2026-12-12, seither 129 Prüfungen** (`cargo test
   --workspace`): 48 im Kern (`io`, `blueprint`, `json`, `belts`, `pipes`, `edit_pipeline`, `locale`,
   `vectors`), 6 Integration am versionierten Test-Bauplan (`crates\core\tests\bauplan_pruefung.rs`:
   Kenndaten wie nachgemessen, Kopf/Leib unverändert, Stufengrenzen, Rückbau ohne Schreiben, Rückbau +
   Neulesen und Stapellauf mit stillschweigender Blobprobe), 11 in der Kommandozeile (Argumentlesen,
    Exit-Codes, Ausgabe in beiden Sprachen, zwei für
   `--report` und eine für das Gegenlesen als Standard) und
   **52 in der Oberfläche** (`rows.rs` 10, `table.rs` 14, `settings.rs` 10, `strings.rs` 6, `icon.rs` 4, `bild.rs` 3,
   `app.rs` 5 Startpfad – dafür wurde
   das Einstellungs-Lesen in `Settings::from_text()` herausgelöst und das `text!`-Raster legt die
   Prüftabelle `TEXTS` an) und **12 in den Dateiressourcen** (`crates\winres`: `.res`-Schreiber, -Leser, Manifest,
   bytegleiche Gegenprobe gegen ein `rc.exe`-Vorbild, §4.26). Protokoll §4.15 in [testing.md](testing.md). **Was dadurch nicht ersetzt
   wird:** das gezeichnete Fenster misst weiterhin die Suite `tools\gui-test-rs.ps1` (192 Prüfungen ohne Foto-Zweig, 194 mit),
   deren historischer Maßstab die C#-Suite `gui-test.ps1` war (119 Prüfungen, §4.12).
5. **Band-/Aufzug-Kosten rückrechnen** – **erledigt 2026-12-12** (Weg und Protokolle §4.19 in
   [testing.md](testing.md), Deutung §4 in [belts-and-costs.md](belts-and-costs.md)): 145 Spieloriginale,
   134 Paare *Datei und Mark*, davon **62 eindeutig**. Band **1 Material-Einheit je 2 m**, Aufzug **doppelt
   (1 Einheit je 1 m)** – kein anderes Faktorpaar trifft eines der 12 Paare mit Bändern **und** Aufzügen;
   bei den 4 Paaren nur mit Aufzügen trifft ebenfalls allein 1 je 1 m, und 1 Einheit je 1 m Band liegt in
   **allen 46** Paaren ohne Aufzüge über dem, was der Kopf hergibt. Die **Rundung je Objekt** (die der Tool
   benutzt) ist eine **obere Grenze**: 43 von 62 Paaren über dem Kopf, keines darunter; die Summenrechnung
   auf Dateiebene trifft 42 von 62 exakt und liegt nur in 2 Paaren je 1 Einheit darüber
   (`AKW Anschluss.sbp` Mk6: 33 gegen 34, `WH Anlieferung (unten).sbp` Mk5: 44 gegen 45).
   **Offener Rest:** die absolute Spielformel an einem Blueprint mit im Spiel abgelesener Baukosten-Summe
   gegenlesen – dafür muss die Datei auf der Spiel-Maschine im Baumenü geöffnet werden (Punkt 1).
6. **Clippy aufräumen** – **erledigt 2026-12-12**: `cargo clippy --workspace --all-targets` meldet
   **0 Meldungen** (Kern, Kommandozeile, Oberflächenpaket). Aufgeräumt mit `cargo clippy --fix` für die
   maschinell fassbaren Meldungen (`redundant_closure`, `useless_format`, `len_zero`, `needless_bool`,
   `default_trait_access`, `manual_let_else`, `let_and_return`, `map_unwrap_or`, …) und von Hand für
   den Rest (`type_complexity` → benannter Typ `RohrGruppe<'a>`, `needless_range_loop` →
   `iter().enumerate()`, `manual_unwrap_or_default`/`manual_filter`/`is_empty`-Vergleiche umgestellt,
   Klammer-Ebenen entfernt, Nachbauten von `SaveObjectVersionData` als `_ruestgel`-Platzhalter
   gekennzeichnet). Die Byte-Formatlogik wurde dabei nicht inhaltlich verändert; nach jeder Änderung
   liefen Rundlauf-, CLI-, Stapel-, Gruppen-, Paritäts- und Cross-OS-Suite erneut grün, und die
   Rust-Rückbauten lesen sich weiterhin byte-genau selbst.
7. **Gegenlesen als Standard bei Schreibläufen** – **erledigt 2026-12-12** (die C#-Fassung behält es als
   Flag, der Port macht es zum Standard; das ist die bewusste Abweichung, nachgemessen in
   [testing.md](testing.md) §4.23): jede geschriebene Datei wird neu eingelesen und jeder Objekt-Blob mit
   den geschriebenen Bytes verglichen, **ohne** dass ein zusätzlicher Protokollsatz dazukommt –
   `--validate` druckt die Bilanz (`Blob-Prüfung: 803/803 Objekte byte-genau gelesen`), `--no-validate`
   schaltet die Prüfung aus, und bei beiden Flaggen gewinnt die **letzte**. Die vier
   Kommandozeilen-Suiten bleiben deshalb zeichengleich zur C#-Fassung (cli 159 / batch 117 / roundtrip 354
   / groups 90 verglichene Ausgabenzeilen, je 0 Abweichungen). Gefundene Abweichungen werden immer
   gemeldet, auch ohne Flagge. Zeitkosten gemessen (veröffentlichte windows-Datei): Einzelfall Median
   127 → 128 ms, Stapel über 316 Baupläne (465 bearbeitete Dateien) Median 3 697 → 3 988 ms, also
   **291 ms** Aufpreis. **Asymmetrie zur Oberfläche:** dort bleibt das Ankreuzfeld „Objekte gegenlesen"
   Standard **aus**, weil die C#-Oberfläche Maßstab ist – angesetzt prüft **und** meldet sie
   (`docs\gui-and-batch.md`).
8. Optional: `.sbpcfg`-Beschreibung mitaktualisieren (Stufe im Anzeigename), wenn der Importtest
   zeigt, dass das Spiel die Sidecar unkritisch liest.
9. **CLI-Bericht als Datei** – **erledigt 2026-12-12**: `--report <datei>` schreibt
   `BatchReport::text()` zusätzlich als Datei (`write_report_file` in `crates\cli\src\main.rs`,
   UTF-8 ohne BOM, `\n`, fehlende Berichtordner werden angelegt; gehört nur zu
   `<verzeichnis> <Delta>`, sonst Exit 2). Gemessen: 603 B (deutsch) / 569 B (englisch) / 623 B
   (`--dry-run`) / 607 B (neu angelegter Unterordner) / 107 B (leerer Ordner) / 973 B bei einem
   Stapel mit Fehldatei (Exit 2, Fehler samt `Ursache:` im Bericht) – Protokoll §4.16 in
   [testing.md](testing.md). Ein JSON-Bericht ist damit weiterhin offen.
10. **Git-Nachweis für dieses Repo wiederholen** – **erledigt, und seit 2026-12-12 als Skript im
    Repo** (`tools\clone-test.ps1`): sechzehn Klone nach `T:\TEMP\opencode\git-clone-test-rs` (Stände
    `9e997ce` – ohne versionierte `.gitattributes`, 17 198 CRLF-Zeilen, deshalb der Fehlschlag, der
    Punkt 30 auslöste – danach `948f274`, `cb92450`, `562bee6`, `89f63dc`, `28d2e6b`, `a49f43a`,
    `5f3cc05`, `eaf3170`, `9adcf75`, `a7a3798`, `324e1d3`, `04bf6da`, `5032f70` und `0947bcb`, jeweils
     byte-identische Testdatei, 48 Textdateien durchweg LF (57 mit
    Oberflächenpaket, 60 mit dem Prüfskript selbst, 66 mit dem Fenstericon), Bau + Rundlauf + CLI + Gruppen + Doku-Check grün).
    Der sechste bis neunte Lauf prüft zusätzlich `git check-attr` auf die Testdatei und meldet **0**
    Dateien mit UTF-8-BOM; der Lauf zuvor fand einen in `crates\core\src\save_property_tree.rs`
    (Punkt 30). Sechster bis achter Lauf melden dieselben Zahlen (CLI 1 345 024 B, Oberfläche
    8 540 672 B); der neunte (Stand `eaf3170`, die `--report`-Änderung) meldet für die Kommandozeile
    **1 353 728 B**, Oberfläche unverändert; der zehnte (Stand `9adcf75`, das Fenstericon) meldet **66**
     Textdateien, CLI **1 355 264 B** und Oberfläche **8 573 440 B**; der elfte (Stand `a7a3798`, nur Doku)
     dieselben Zahlen; der zwölfte (Stand `324e1d3`, Gegenlesen als Standard) CLI **1 358 336 B** und
     Oberfläche **8 574 976 B**; der dreizehnte (Stand `04bf6da`, nur Doku und ein Skript-Kommentar)
     unverändert dieselben; der vierzehnte (Stand `5032f70`, die breiten Pfadfelder) meldet CLI
     **1 358 336 B** und Oberfläche **8 578 560 B**, und in derselben Klonkopie die publish-Route
     **1 342 976 B** / **8 577 024 B**; der fünfzehnte (Stand `4118c41`) und der sechzehnte (Stand
     `0947bcb`, beide Male nur Doku) melden unverändert dieselben. Alle diese Zahlen sind der
     **Workspace-Bau ohne `--target`** – die
     publish-Route in derselben Klonkopie liefert sie auf den Byte genau (§9 in [testing.md](testing.md),
     `AGENTS.md` Fallenpunkt 33). Protokolle `clone-test-rs.txt` bis
     `clone-test-rs9.txt`, `clone-test-rs-icon.txt`, `clone-test-final.log`, `clone-test-lauf11.log`,
     `clone-test-rs11.txt`, `clone-test-rs12.txt`, `clone-test-rs13.txt`, `clone-test-rs15.txt` und `clone-test-rs16.txt`,
    §9 in [testing.md](testing.md)). Bei
    jeder Änderung an `.gitattributes`, `.gitignore` oder bei neuen versionierten Dateien neu zu fahren:
    `pwsh -NoProfile -File tools\clone-test.ps1 -Log T:\TEMP\opencode\clone-test-rs<n>.txt`
11. **Git-Remote einrichten** (GitHub oder Zweitziel auf dem Netzlaufwerk) und `main` dorthin pushen; vorher
    den Klon-Nachweis aus Punkt 10 wiederholen.

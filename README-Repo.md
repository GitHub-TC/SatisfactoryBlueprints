# SbpUpDowngrade.rs – Blueprints für Förderbänder, Aufzüge und Rohre umstellen (Rust-Port)

**Stand: 2026-12-12** · Rust (Cargo-Workspace; Kern und Kommandozeile mit einer Abhängigkeit: `flate2`
mit `zlib-rs`; Oberfläche mit egui/eframe 0.38) · **Kommandozeile und natives Fenster** (`crates\gui\`) ·
**native Einzeldateien für Windows und Linux** · **Deutsch / English**

**Diese Datei ist die Repo-Doku** (Bau, Prüfsuiten, Projektalltag). Wer das Programm **benutzen** will,
liest die reine Anwenderdoku: [`README.md`](README.md) (English: [`README.en.md`](README.en.md)).

Englische Fassung dieser Repo-Doku: [`README-Repo.en.md`](README-Repo.en.md) · ausführliche Doku:
[`docs/`](docs/README.md) · Projektregeln: [`AGENTS.md`](AGENTS.md)

C#-Original (Referenzfall, mit WPF-Oberfläche): ein eigenes Referenz-Repository

---

`SbpUpDowngrade` setzt in einem Satisfactory-Blueprint (`.sbp`) **alle Förderbänder, Förderaufzüge und
Rohrleitungen (Mk1/Mk2) samt Rohrpumpen um N Mark-Stufen** hoch oder tief – eine Datei oder ein ganzer
Ordner. Die Rust-Fassung ist der Port des C#-Werkzeugs: sie baut **dieselben Ergebnisse byte-genau**
(gemessen in den früheren Vergleichsläufen, §2.1 in `docs\testing.md`) und läuft dafür **ohne Laufzeit**
auf Windows und Linux.

```
sbpupdowngrade "test\4x Mixer Mk6.sbp" +2     →  4x Mixer Mk6 [Mk6].sbp     (Obergrenze Mk6)
sbpupdowngrade "test\4x Mixer Mk6.sbp" -2     →  4x Mixer Mk6 [Mk4].sbp     (Untergrenze Mk1)
sbpupdowngrade "<ordner>" +2             →  alle Blueprints im Ordner, eine Aktion
sbpupdowngrade "Rohrnetz.sbp" -1         →  Rohre Mk2 → Mk1, Rohrpumpen Mk2 → Mk1
sbpupdowngrade info "<ordner>"           →  Bestandsaufnahme, schreibt nichts
sbpupdowngrade groups-extract "<ordner>" →  Blueprint-Gruppen aus dem Spielstand als blueprint-groups.json
sbpupdowngrade groups-sync    "<ordner>" →  fehlende Baupläne in diese Datei einsortieren (Sammelgruppe „Neu“)
sbpupdowngrade groups-apply   "<ordner>" →  diese Gruppierung in den Spielstand zurückschreiben
```

Dabei ziehen die **Baukosten- und Rezeptliste im Dateikopf** mit – sonst rechnet das Spiel im Baumenü
mit falschen Materialien. Der Name der Ausgabedatei endet auf die höchste im Ergebnis vorkommende
Bandstufe; die Sidecar-Datei `.sbpcfg` wird mit demselben Namen übernommen.

Dasselbe gibt es als **natives Rust-Fenster** (`crates\gui\`, egui/eframe): Zielordner, Richtung und
Stufe, sieben Ankreuzfelder im Einstellungsfeld (darunter „Objekte gegenlesen“) und das Gruppenhäkchen,
Verarbeiten/Abbrechen, zwölf Spalten mit Filterfeldern und ziehbaren Breiten,
Dateiauswahl, Fortschritt, Statuszeile und Protokoll, **„Gruppen holen“ / „Gruppen einsetzen“**,
Deutsch/Englisch und gemerkte Einstellungen – geprüft über UI-Automation (`tools\gui-test-rs.ps1`,
192 Prüfungen ohne Foto-Zweig, 194 mit) – und dasselbe **Fenstericon** wie die C#-Fassung
(`crates\gui\src\icon.rs`, nachgemessen mit `tools\icon-nachweis.ps1`: 10 Prüfungen, 0 Fehler; Windows
liefert die Icon-Ebene derzeit in 48 × 48 / 24 × 24, bei der früheren Größe 32 × 32 / 16 × 16 waren es
7 Prüfungen, §4.21 in `docs\testing.md`). Die Oberfläche ruft **denselben Kern** auf: GUI- und
CLI-Ergebnis sind bytegleich.

Rohre und Pumpen haben nur zwei Stufen: `Build_Pipeline` (Mk1) und `Build_PipelineMK2`, dazu
`Build_PipelinePump` (22 m Förderhöhe) und `Build_PipelinePumpMK2` (55 m). Sie bleiben Mk1…Mk2, auch
wenn Bänder über Mk2 hinaus steigen; `--no-pipes` lässt sie unberührt.

Blueprint-Gruppierung: `groups-extract` liest die Ordner des Spielstands (`Kategorie / Untergruppe` je
Bauplan) und legt sie als `blueprint-groups.json` im **obersten** Blueprint-Ordner ab – die Datei wird
immer absolut gelesen und geschrieben, Unterordner nutzen dieselbe Datei. Baupläne, die ihr fehlen,
sortiert das Werkzeug selbst ein (`groups-sync`, Sammelgruppe „Neu“ nach Ordner), damit sie vor dem
Einspielen nach Wunsch umsortiert werden können. `groups-apply` schreibt sie dorthin zurück (Spielstand
vorher als `.bak` gesichert). Beim Umbauen rutscht ein umbenannter Bauplan in der Gruppen-Datei gleich
mit in die richtige Untergruppe ([`docs/blueprint-groups.md`](docs/blueprint-groups.md)).

Trick: **kein Reserialisieren**. Die Datei wird entpackt, im dekomprimierten Body werden die
Klassen-Token getauscht (`ConveyorBeltMk5` → `Mk4`, `Build_PipelineMK2` → `Build_Pipeline`), die
Längenänderungen in jede umschließende Größenangabe geschrieben (`propertySize`, `BlobSize`,
`AllObjectsSize`, `ObjectHeadersSize`, `BodyFullSize`), der Kopf um Kosten-/Rezept-Einträge ergänzt und
die Chunks neu komprimiert. Objekt-Eigenschaften werden gelesen, nie neu geschrieben.

## Build

```powershell
cd SatisfactoryBlueprints
cargo build --release                     # Kern + Kommandozeile + Oberfläche
target\release\sbpupdowngrade.exe info "test\4x Mixer Mk6.sbp" --validate
target\release\sbpupdowngrade-gui.exe "T:\Pfad\zu\Blueprints"   # natives Fenster (Oberfläche)
cargo run -p sbpupdowngrade-cli --release -- "test\4x Mixer Mk6.sbp" '+2'
cargo test -p sbpupdowngrade-core -p sbpupdowngrade-cli   # 65 Einzelprüfungen (48 Kern, 6 Integration, 11 CLI)
cargo test -p sbpupdowngrade-gui                         # 52 Einzelprüfungen der Oberfläche
cargo test --workspace                                   # zusammen 132 Prüfungen
cargo clippy --workspace --all-targets                    # Stilprüfung: 0 Meldungen

# Linux-Fassungen der Kommandozeile (braucht cargo-zigbuild + zig)
cargo zigbuild --release --target x86_64-unknown-linux-gnu    # glibc
cargo zigbuild --release --target x86_64-unknown-linux-musl   # voll statisch
```

Ohne Rust-Toolchain: `pwsh -NoProfile -File tools\publish.ps1 -Component cli,gui` legt die fertigen
Einzeldateien **samt der reinen Anwenderdoku** (`README.md`, `README.en.md`) und den zwei Fenstersfotos
in `screenshots\`, die diese READMEs inline zeigen; die tiefergehende Doku aus `docs\` bleibt im
Repository – `publish\windows\` (`sbpupdowngrade.exe` 1 384 448 B +
`sbpupdowngrade-gui.exe` 8 618 496 B), `publish\linux\` (`sbpupdowngrade` 1 287 928 B +
`sbpupdowngrade-gui` 13 223 688 B) und `publish\linux-static\` (Kommandozeile 1 289 776 B, **ohne**
Oberfläche: eine statisch gebundene Datei kann die Fenster-Bibliotheken nicht laden). `-Check` misst
jede Datei (Hilfedurchlauf bei der Kommandozeile, Linux über WSL). Details:
[`docs/gui-and-batch.md`](docs/gui-and-batch.md).

Exit-Codes: `0` Erfolg · `1` Verwendungstext · `2` Eingabe-/Dateifehler · `3` Dateifehler · `4`
unerwarteter Fehler.

## Sehen, was passiert

```powershell
sbpupdowngrade info "test\4x Mixer Mk6.sbp" --verbose   # Bestandsaufnahme, schreibt nichts
sbpupdowngrade "test\4x Mixer Mk6.sbp" +2 --dry-run     # Plan ohne Schreibvorgang
sbpupdowngrade "test\4x Mixer Mk6.sbp" +2 --validate    # echtes Ergebnis, Bilanz der Objekt-Gegenprobe
sbpupdowngrade "test\4x Mixer Mk6.sbp" +2 --no-validate # Gegenlesen abschalten (Standard: an)
sbpupdowngrade "<ordner>" +2 --dry-run             # Stapel als Plan (nichts geschrieben)
sbpupdowngrade "<ordner>" -1 --report bericht.txt   # Stapel, Bericht zusätzlich als Datei
sbpupdowngrade "Rohrnetz.sbp" -1 --no-pipes        # ohne die Rohre
sbpupdowngrade groups-list "<ordner>"              # Gruppen-Datei dieses Ordners anzeigen
sbpupdowngrade groups-extract "<ordner>" --save "…\SaveGames\<sitzung>.sav"   # Gruppen holen
sbpupdowngrade groups-sync    "<ordner>"            # fehlende Baupläne einsortieren (Gruppe „Neu“)
```

Bei Schreibläufen liest die Kommandozeile die Objekt-Blobs von selbst gegen: ohne Flag still, auf
`--validate` mit ausgedruckter Bilanz (`Blob-Prüfung: 803/803 Objekte byte-genau gelesen`), auf
`--no-validate` ganz abgeschaltet – zuletzt gesetztes Flag gewinnt. Im Stapel mit `--verbose` oder
`--report` steht die Bilanz je Datei im Bericht, ohne diese Schalter nur, wenn die Gegenprobe etwas
findet. Gemessener Aufpreis (465 bearbeitete Dateien, Median): 3 697 ms ohne gegen 3 988 ms mit
Gegenlesen (§4.23 in `docs\testing.md`).

Jede Fehlermeldung bringt die **Erklärung** direkt darunter (eingerückt, „Ursache: …“): welche Stelle
der Datei gemeint ist, woran es liegt und was als Nächstes zu prüfen ist.

## Sprache

Meldungen und Planungstexte folgen der Systemsprache; umschaltbar ist sie gleich:

```powershell
sbpupdowngrade "test\4x Mixer Mk6.sbp" +2 --lang en     # englische Meldungen
sbpupdowngrade "test\4x Mixer Mk6.sbp" +2 --lang de     # deutsche Meldungen
$env:SBPUPDOWNGRADE_LANG = "en"                    # für alle Starts
```

Zahlen (Nachkommastellen) folgen weiterhin der **System**kultur – auf einem deutschen System bleibt das
Komma also auch bei `--lang en` stehen, genau wie in der C#-Fassung. Für Fehlersuche zeigt
`SBPUPDOWNGRADE_DEBUG=1` die Einzelheiten eines unerwarteten Fehlers.

## Prüfen (das hier ist getestet)

```powershell
cargo test -p sbpupdowngrade-core -p sbpupdowngrade-cli   # 65 Rust-Einzelprüfungen: 48 Kern, 6 Integration, 11 CLI
cargo test -p sbpupdowngrade-gui                         # 52 Rust-Einzelprüfungen der Oberfläche
cargo test --workspace                                   # zusammen 132 Prüfungen, 0 Fehler
cargo clippy --workspace --all-targets      # Stilprüfung: 0 Meldungen
pwsh -NoProfile -File tools\roundtrip-test.ps1   # −N/+N-Rundlauf: Body muss byte-identisch sein
pwsh -NoProfile -File tools\cli-test.ps1         # CLI-Fälle inkl. Fehlerfälle und Sprache
pwsh -NoProfile -File tools\batch-test.ps1       # Stapel ganzer Ordner
pwsh -NoProfile -File tools\groups-test.ps1      # Gruppierung: holen, einsetzen, Spielstand-Byte-Arbeit
pwsh -NoProfile -File tools\gui-test-rs.ps1      # Rust-Oberfläche: 192/194 Prüfungen über UI-Automation
pwsh -NoProfile -File tools\icon-nachweis.ps1 -Gui target\release\sbpupdowngrade-gui.exe   # Fenstericon: 10 Prüfungen

pwsh -NoProfile -File tools\crossos-check.ps1    # Windows-Rust gegen Linux-Rust (WSL)
pwsh -NoProfile -File tools\sbp-inspect.ps1      # unabhängige Strukturprüfung einer .sbp
pwsh -NoProfile -File tools\clone-test.ps1       # Klon-Nachweis: Testdatei byte-identisch, nur LF, Suiten im Klon
pwsh -NoProfile -File tools\docs-check.ps1       # ist die Doku noch aktuell?
```

`tools\gui-test-rs.ps1` prüft die **eigene Rust-Oberfläche** über UI-Automation (194 Prüfungen mit dem
Foto-Zweig, sonst 192: Filter,
Auswahl, Umwandeln, Gruppen holen/einsetzen, Sprachwechsel, gezogene Spaltenbreiten über drei Starts,
Abwahl über Starts, Bytevergleich GUI-Ergebnis gegen Kommandozeile, und ein Foto der **gemalten Pixel**
über den Oberflächen-Schalter `--bild <pfad>`). `tools\icon-nachweis.ps1` prüft zusätzlich das
**Fenstericon** über Windows (`WM_GETICON` → `GetIconInfo` → `DrawIconEx`): 10 Prüfungen, 0 Fehler am
jetzigen Stand – Windows liefert die Icon-Ebene in 48 × 48 / 24 × 24, deshalb werden dort Hellanteil
(17,9 % helle Pixel, hellster Wert 233) und Farbtonnähe (100 %) verlangt statt wörtlicher Farbton-Treffer
(28 %). Bei der früheren Icon-Größe 32 × 32 / 16 × 16 waren es 7 Prüfungen mit 87,9 % wörtlichen Treffern
der Vorbildpalette `assets\SbpUpDowngrade-32.png` (§4.21 in `docs\testing.md`).
Die Suite der C#-Oberfläche (`gui-test.ps1`, 119 Prüfungen) prüfte
die **WPF-Oberfläche des C#-Projekts** (119 Prüfungen) und bleibt der Maßstab. Zusätzlich sitzen im
Oberflächenpaket selbst **52 Einzelprüfungen** (`rows.rs` 10, `table.rs` 14, `settings.rs` 10,
`app.rs` 5 Startpfad, `strings.rs` 6, `icon.rs` 4, `bild.rs` 3): Zeilenfarben und Statustexte, Breiten- und Filterlogik, Einstelldatei im Rundlauf,
der Startpfad des Fensters, alle Beschriftungspaare, das Icon-Raster und der BMP-Schreiber für `--bild` – erwartet wird jeweils das Verhalten der
C#-Fassung.

## Doku

| Dokument | Inhalt |
|---|---|
| [`docs/README.md`](docs/README.md) | Einstieg: Voraussetzungen, Quickstart, Bedienung, Troubleshooting |
| [`docs/status.md`](docs/status.md) | was steht, was nicht, bewusste Entscheidungen, Backlog |
| [`docs/testing.md`](docs/testing.md) | Prüfweg, Prüfwerkzeuge, Testprotokolle, Rust/C#- und Plattformvergleich |
| [`docs/blueprint-format.md`](docs/blueprint-format.md) | `.sbp`- und `.sbpcfg`-Layout, Feld für Feld gemessen |
| [`docs/belts-and-costs.md`](docs/belts-and-costs.md) | Stufen, Geometrie, Kostenregeln, Kostenanpassung |
| [`docs/gui-and-batch.md`](docs/gui-and-batch.md) | Stapelverarbeitung, Veröffentlichung (Windows/Linux/Statik), Oberflächenbau: Rust-Fassung (`crates\gui\`) nach dem Vorbild der WPF-Oberfläche |
| [`docs/blueprint-groups.md`](docs/blueprint-groups.md) | Blueprint-Gruppierung aus dem Spielstand: Gruppen-Datei (absolut, eine pro Ordnerbaum), `groups-extract` / `groups-sync` / `groups-apply`, Sammelgruppe „Neu“, Spielstand-Umbau |
| [`AGENTS.md`](AGENTS.md) | Projektregeln, Dateimap, kritische Fallen, Test-Workflow |

## Was am Spiel abgenommen ist – und was nicht

Der **Import ins Spiel** (Blueprint nach
`%LOCALAPPDATA%\FactoryGame\Saved\SaveGames\blueprints\<SESSION>\` kopieren, Spiel neu laden) und das
**Einspielen der Gruppierung in einen echten Spielstand** sind am Spiel abgenommen: der umgebaute Stand
lädt, und das Blueprint-Menü zeigt die Untergruppen gefüllt (§4.27 in
[`docs/testing.md`](docs/testing.md)). Dasselbe prüfen die Skripte vorher an Kopien –
`tools\groups-test.ps1` (68 Prüfungen) und die Oberfläche in `tools\gui-test-rs.ps1`. Offen bleibt die
**Bedienungsprüfung der Oberfläche unter Linux**: die Veröffentlichung als Einzeldatei ist gemacht
(`publish\windows\` und `publish\linux\`, je mit der Anwenderdoku `README.md` / `README.en.md` und den
Fenstersfotos; auf `linux-static` gibt es bewusst keine Oberfläche, weil eine statisch gebundene Datei
die Fenster-Bibliotheken nicht laden kann), ein Durchlauf durch das Linux-Fenster über UI-Automation ist
es nicht – WSLg stellt keine solche Brücke bereit. Details: [`docs/status.md`](docs/status.md).

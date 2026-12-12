# AGENTS.md – SatisfactoryBlueprints (Rust-Port)

Projektordner: dieses Repository (`SatisfactoryBlueprints`). Der Ort auf der Maschine ist für Build
und Prüfungen gleichgültig; kein Prüfwerkzeug hängt an einem Rechnerpfad.

**Stand: 2026-12-12** – dieser Einstieg, die Dateimap und die Fallen unten sind gegen den aktuellen
Code geprüft (`pwsh -NoProfile -File tools\docs-check.ps1` → `ERGEBNIS: Doku-Prüfung OK`).

## Was ist das?

Werkzeug in **Rust** (Cargo-Workspace; Kern und Kommandozeile mit genau einer externen Abhängigkeit:
`flate2` mit dem `zlib-rs`-Backend; das Oberflächenpaket bringt egui/eframe mit), das in
Satisfactory-Blueprints (`.sbp`) **Förderbänder, Förderaufzüge und
Fließstoffrohre samt ihren Pumpen um N Mark-Stufen hoch/tief setzt** (`+2` = zwei Stufen höher,
Obergrenze Mk6 für Bänder/Aufzüge und Mk2 für Rohre; `-2` = zwei Stufen tiefer, Untergrenze Mk1) –
und dabei die **Baukosten- und Rezeptliste im Dateikopf mitzieht**, sonst rechnet das Spiel im
Baumenü mit falschen Materialien. Kern und Kommandozeile sind **zweisprachig**
(Deutsch/Englisch, gemeinsam in `crates\core\src\locale.rs`) und jede Fehlermeldung enthält eine
Erklärung (`Ursache:` / `Cause:`).

Das Projekt ist der **native Port** des C#-Werkzeugs `SbpUpDowngrade` (.NET 10, C#, mit
WPF-Oberfläche). Rust und C# sind **ausgabegleich** – gemessen auf dem Stand des C#-Originals, das
auf diesem Rechner nicht mehr liegt: die Vergleichsläufe beider Programme über dieselben Suiten
(4 Suiten, je **0 Abweichungen**, zuletzt Protokoll `parity-rs-22.log`) und das Prüfprotokoll der
C#-Oberfläche (**119/119**) stehen in `docs\testing.md` §2.1 und §4.12. Rust baut
**Einzeldateien ohne Laufzeit** für Windows und Linux.

Phase 1 (Fertigstellung: CLI) ist vollständig: Umbau Einzeldatei, Stapelverarbeitung ganzer
Verzeichnisse, `info`, und die **Blueprint-Gruppierung aus dem Spielstand**
(`groups-extract` / `groups-sync` / `groups-apply` / `groups-list`,
siehe `docs\blueprint-groups.md`). Phase 2 (eigene Oberfläche) ist gebaut: **`crates\gui\`**
(egui/eframe) als natives Fenster nach dem Vorbild der C#-WPF-Oberfläche, die im C#-Projekt bestehen
bleibt und dort der Maßstab bleibt (`docs\gui-and-batch.md` §3.2, `tools\gui-test-rs.ps1`).

```
crates\core\ = Kern (Format + Regeln, Bibliothek `sbpupdowngrade_core`)
crates\cli\  = Kommandozeile → target\release\sbpupdowngrade.exe (Windows) / sbpupdowngrade (Linux)
crates\gui\  = natives Fenster (egui/eframe) → sbpupdowngrade-gui.exe / sbpupdowngrade-gui
```

Beide Frontends rufen **denselben Kern** auf (`edit_pipeline`, `batch`, `inspector`) und schreiben
byte-gleich. Der Stapelmodus nimmt Unterordner, isoliert Fehler je Datei und überschreibt nie eine
Eingabedatei.

Kernidee: **kein Reserialisieren**. Die Datei wird entpackt, im dekomprimierten Body wird bei
Bändern/Aufzügen **nur die Ziffer** in `ConveyorBeltMkN` / `ConveyorLiftMkN` getauscht (alle
Mk-Token sind gleich lang → alle FString-Längen, TOC-Offsets und Blob-Grenzen bleiben gültig), der
Dateikopf wird um die Kosten-/Rezept-Einträge ergänzt und die Chunks neu komprimiert.
Objekt-Eigenschaften werden **gelesen, nie neu geschrieben** (Blobs gehen byte-identisch zurück).

Rohre sind der eine Fall, der **die Stringlänge ändert** (`Build_PipelineMK2` → `Build_Pipeline`):
hier benennt `crates\core\src\pipe_editor.rs` die FString-Stellen um und zieht alle betroffenen
Größenfelder nach (`propertySize`, `BlobSize`, `BodyFullSize`, `ObjectHeadersSize`,
`allObjectsSize`), prüft die Deckung und komprimiert danach die Chunks neu – Geometrie
(Splinepunkte, Tangenten, Verbindungen) bleibt unangetastet.

Ausgabe benannt nach der höchsten im Ergebnis vorkommenden Bandstufe:
`4x Mixer Mk6.sbp` → `+2` → `4x Mixer Mk6 [Mk6].sbp` (+ gleichnamige `.sbpcfg`, Inhalt 1:1 kopiert).

Das `.sbp`/`.sbpcfg`-Format ist **selbst reverse-engineert** (im C#-Projekt, gegen den
Referenzparser GreyHak `sat_sav_parse` und satisfactory.wiki.gg abgeglichen); alle in
`docs\blueprint-format.md` stehenden Offsets sind an der Testdatei gemessen, nicht der Referenz
entnommen. Der Port hat dieses Formatwissen gegen denselben Beleg erneut vermessen.

## ⚠️ Doku-Regel (verbindlich)

- Die MD-Dateien in `docs\` sind das **Dokugedächtnis** des Projekts und **IMMER aktuell zu halten**
  (Ziel: in jeder neuen Session sofort anknüpfen können, ohne das Format neu ableiten zu müssen).
- **Veraltete oder inakkurate Doku gilt als Fehler** – wie ein Build-Fehler.
- Jede Änderung an Code, Formatverständnis, CLI-Optionen, Namensregel, Kostenlogik oder Prüfskripten
  muss die betroffene Doku in `docs\` **im selben Schritt** aktualisieren
  (insb. `docs\status.md` + der spezifische Artikel; Testzahlen **ersetzen**, nicht hochrechnen).
- Einstiegspunkt der Doku: `docs\README.md` (Index). Jede Datei beginnt mit dem Doku-Regel-Banner
  und führt `**Stand: <YYYY-MM-DD>**`.
- Trennung im Projektordner: `README.md` / `README.en.md` sind **ausschließlich Anwenderdoku**
  (Bedienung, Meldungstexte, Dateiablage – kein Bauweg, keine Prüfsuiten). Bau, Prüfsuiten und
  Projektalltag stehen in `README-Repo.md` / `README-Repo.en.md`. Die reine Anwenderdoku ist die Datei,
  die `tools\publish.ps1` als `README.md`/`README.en.md` neben die Einzeldateien legt – samt den
  Bildern aus `screenshots\`, die sie inline zeigt. **`docs\` wird nicht veröffentlicht**: die
  tiefergehende Doku bleibt im Repository (Nachmessung der Kette §4.10 in `docs\testing.md`).
- **Wortwahl an den Stufengrenzen:** Rohre haben nur Mk1 und Mk2, deshalb heißt es in der Doku
  „Rohre **bleiben** bei Mk2" (bei `+N`) und „Rohre **wechseln** auf Mk1" (bei `-N`) – nicht
  „Rohre klemmen bei Mk2". „Klemmen/geklemmt" bleibt sonst die Bezeichnung für echtes Begrenzen:
  Header-Kosten, die auf den vorhandenen Headerwert begrenzt werden (`docs\belts-and-costs.md` §5,
  „Warnungen richtig lesen"), und Band-/Aufzugsstufen, die an Mk1 bzw. Mk6 begrenzt werden.
- Maschinenprüfung der Doku-Frische: `tools\docs-check.ps1` (Banner, Stand-Datum gegen die letzten
  Quelländerungen, Doku-Index vollständig, Dateimap vollständig) – gehört in jeden Testlauf.
- Das C#-Originalprojekt (Referenzfall, eigenes Repository) führt seine **eigene** Doku. Regeln
  und Formatwissen werden übernommen, aber nie 1:1 kopiert: was nach Rust wandert (Dateinamen,
  Bauweg, Prüfwege) wird hier in Rust-Form beschrieben.
- Generierte `.sbp`/`.sbpcfg` gehören **nicht** ins Projekt: Testausgaben nach
  `T:\TEMP\opencode\sbpupdowngrade-test\`, `sbpupdowngrade-cli\`, `sbpupdowngrade-batch\`,
  `sbpupdowngrade-groups\`. Bau-Erzeugnisse nach `target\` und `publish\` (beide in `.gitignore`).

### Welche Änderung → welcher Artikel

| Änderung an | Artikel, der mit muss |
|---|---|
| Dateiformat-Verständnis (Offsets, Chunk-Framing, Blob-Grammatik, `.sbpcfg`, Längen-Nachziehen bei Rohr-Umbenennung) | `docs\blueprint-format.md` (`crates\core\src\blueprint.rs`, `io.rs`, `object_body.rs`) |
| Belt-/Lift-/Rohr-Stufen, Geometriemessung (Bogenlänge), Kostenverschiebung, Wiki-Regeln | `docs\belts-and-costs.md` (`belts.rs`, `belt_editor.rs`, `pipes.rs`, `pipe_editor.rs`) |
| CLI-Optionen (`--lang`, `--pipes`/`--no-pipes`), Exit-Codes, Fehlererklärungen, Namensableitung, Quickstart | `docs\README.md` (+ `README.md` / `README.en.md` im Projektordner = reine Anwenderdoku, `README-Repo.md` / `README-Repo.en.md` = Repo-Doku, `crates\cli\src\main.rs`) |
| Stapelverarbeitung (`crates\core\src\batch.rs`), Veröffentlichung (`tools\publish.ps1`, Windows/Linux/Linux-Statik), Oberfläche (`crates\gui\`, egui/eframe) | `docs\gui-and-batch.md` |
| Blueprint-Gruppierung (`save_groups.rs`, `save_archive.rs`, `save_property_tree.rs`, `save_body_layout.rs`, CLI `groups-*`) | `docs\blueprint-groups.md` |
| Prüfskripte, Testfälle, Testprotokolle, Plattform- und C#/Rust-Vergleich | `docs\testing.md` |
| Sprache/Lokalisierung, Zahlenschreibweise (`crates\core\src\locale.rs`) | `docs\README.md` (Bedienung) + `docs\testing.md` (Plattformvergleich) |
| Alles andere, was Status, Grenzen oder Backlog berührt | `docs\status.md` (immer, mit `Stand:`) |

## Build & Run

```powershell
cd <projektordner>
cargo build --release                                # Kern + CLI + Oberfläche (target\release\sbpupdowngrade-gui.exe)
cargo build                                          # Debug genauso
cargo test -p sbpupdowngrade-core -p sbpupdowngrade-cli  # Einzelprüfungen: 65 (48 Kern, 6 Integration, 11 CLI)
cargo test -p sbpupdowngrade-gui                         # Einzelprüfungen: 52 (Oberfläche: rows 10, table 14, settings 10, app 5, strings 6, icon 4, bild 3)
cargo test -p sbpupdowngrade-winres                      # Einzelprüfungen: 12 (Dateiressourcen: .res-Schreiber, -.res-Leser)
cargo test --workspace                                   # zusammen 129 (48 + 6 + 11 + 52 + 12)
cargo clippy --workspace --all-targets                # Stilprüfung: 0 Meldungen (Kern, CLI, Oberfläche)

cargo run -p sbpupdowngrade-cli --release -- info "test\4x Mixer Mk6.sbp" --validate
cargo run -p sbpupdowngrade-cli --release -- "test\4x Mixer Mk6.sbp" '+2' --validate
cargo run -p sbpupdowngrade-cli --release -- "<verzeichnis>" '+1'      # Stapelmodus
cargo build -p sbpupdowngrade-gui                    # Oberfläche: target\debug\sbpupdowngrade-gui.exe
cargo build --release -p sbpupdowngrade-gui          # …\release\sbpupdowngrade-gui.exe
pwsh -NoProfile -File tools\gui-test-rs.ps1          # Oberfläche über UI-Automation (192 Prüfungen, 194 mit -Shot)
pwsh -NoProfile -File tools\icon-nachweis.ps1        # Fenstericon-Nachweis (7 bis 10 Prüfungen, je nach Windows-Icongröße)

# Linux-Fassungen (braucht cargo-zigbuild + zig)
cargo zigbuild --release -p sbpupdowngrade-cli --target x86_64-unknown-linux-gnu   # target\x86_64-unknown-linux-gnu\release\sbpupdowngrade
cargo zigbuild --release -p sbpupdowngrade-cli --target x86_64-unknown-linux-musl  # vollständig statisch
cargo zigbuild --release -p sbpupdowngrade-gui --target x86_64-unknown-linux-gnu --features wayland  # Fenster mit EGL (Fallenpunkt 34)
pwsh -NoProfile -File tools\publish.ps1                        # windows + linux + linux-static, samt reiner Anwenderdoku und screenshots\
pwsh -NoProfile -File tools\publish.ps1 -Component cli,gui -Check    # dazu die Oberfläche, jede Datei nachgemessen
```

Gemessene veröffentlichte Größen – Kommandozeile: **1 384 448 B** (windows) / **1 287 928 B** (linux) /
**1 289 776 B** (linux-static); Oberfläche: **8 618 496 B** (windows) / **13 223 688 B** (linux,
`--features wayland`). Auf `linux-static` baut `tools\publish.ps1` **keine** Oberfläche: eine vollständig
statisch gebundene Datei kann X11 wie Wayland nicht per `dlopen` laden (Fallenpunkt 34). Die
CLI-Größen gelten für den Bau **`-p sbpupdowngrade-cli`**, wie ihn `tools\publish.ps1` fährt. Ein Bau
über alle Pakete einigt die `flate2`-Merkmale des Workspace und liefert die Kommandozeile deutlich
größer – Ausgabe bytegleich, Größe anders; gemessen **1 355 264 B** gegen **1 339 392 B** auf dem Stand
nach §4.18 in `docs\testing.md`
(davor auf dem Stand mit `--report`: 1 353 728 B gegen 1 337 344 B). Fallenpunkt 33, `docs\testing.md`
§4.10.

Exit-Codes: `0` Erfolg · `1` Verwendungstext (zu wenige Argumente) · `2` Eingabe-/Dateifehler
(`SbpError` mit `ErrorKind::Blueprint`) · `3` Datei nicht lesbar/schreibbar (`ErrorKind::File`) ·
`4` unerwarteter Fehler (Rust-Panic, abgefangen in `main`, `crates\cli\src\main.rs`) –
`SBPUPDOWNGRADE_DEBUG=1` zeigt die Details. Jede Meldung dieser vier Klassen trägt eine Erklärung
(`Ursache:` / `Cause:`) direkt darunter.

## Dateimap (Kurz)

| Datei | Rolle |
|---|---|
| `Cargo.toml` (Projektordner) | Workspace: Mitglieder `crates/core`, `crates/cli`, `crates/gui`, gemeinsame Version, `flate2` mit `zlib-rs`-Backend, Release-Profil (`lto`, `codegen-units = 1`, `strip`, **kein** `panic = "abort"`) |
| `Cargo.lock` | aufgelöste Abhängigkeiten: im Kern nur `flate2` und `zlib-rs` (reines Rust, hält die Kreuzkompilierung einfach), im Oberflächenpaket zusätzlich egui/eframe/`rfd` (ebenfalls reines Rust) |
| `crates\core\Cargo.toml` | Kernpaket `sbpupdowngrade-core` (Bibliothek `sbpupdowngrade_core`) |
| `crates\cli\Cargo.toml` | Kommandozeilenpaket `sbpupdowngrade-cli` (Binary `sbpupdowngrade`) |
| `crates\gui\Cargo.toml` | Oberflächenpaket `sbpupdowngrade-gui` (Binary `sbpupdowngrade-gui`): `eframe` 0.38 ohne Standardmerkmale (`accesskit`, `clipboard`, `default_fonts`, `glow`, `system_fonts`, `x11` – **kein** wgpu/wayland, **keine** egui-Einstellspeicherung), `rfd` 0.18 (Zielauswahl); Merkmal `wayland` ist zuschaltbar (Fallenpunkt 34) |
| `crates\core\src\lib.rs` | Modulverzeichnis des Kerns + kurze Weiterleitungen (`SbpError`, `SbpResult`, `english`, `set_english`) |
| `crates\core\src\error.rs` | `SbpError` (`kind`, `message`, `explanation`), `ErrorKind::{Blueprint, File}`, `SbpResult<T>`, `state_error` |
| `crates\core\src\locale.rs` | gemeinsame Anzeigesprache: `t(de, en)`, `set`, `require`, `code`, `detect` (`SBPUPDOWNGRADE_LANG`, sonst Systemsprache) + **Dezimaltrennzeichen der Systemsprache** (`fixed`, `compact`) |
| `crates\core\src\io.rs` | Little-Endian-Reader/Writer (`BinIn`, `BinOut`), **`RawString`** (behält Originalbytes inkl. Längenfeld), `StringSite`, `SizeField`, UTF-8/UTF-16 |
| `crates\core\src\blueprint.rs` | `.sbp`-Format: Kopf, `ObjectHeaderLayout`, `ObjectRecord`, `Chunk`-Framing (Signature `0x9E2A83C1`, `split_chunks`, `compress_chunk` mit `Compression::best()`), Body-TOC, `sbpcfg` |
| `crates\core\src\object_body.rs` | Object-Blob-Grammatik (Aktor/Komponente), `ObjectRef`, `PropertyEntry`, `Value`, `SplinePoint`, Größen-/Offset-Prüfung, **read-only** |
| `crates\core\src\json.rs` | **handgeschriebenes** JSON (parse/escape/`number_text`/`line_break`) für die Gruppen-Datei – ohne serde, damit Format und Zeilenumbruch exakt steuerbar bleiben |
| `crates\core\src\belts.rs` | Stufen-Konstanten (Wiki-Daten), Klassen-/Deskriptor-/Rezeptnamen, Einheitenformeln, `clamp_mark` |
| `crates\core\src\belt_editor.rs` | Bänder/Aufzüge: `plan` (Messung + Tokensuche), `apply_tokens`, `rewrite_recipes`, `apply_cost` (Kostenverschiebung), Warnungen |
| `crates\core\src\pipes.rs` | Rohr- und Pumpenklassen (Mk1/Mk2, `NoIndicator`), `PipeFamily`, Ordner-Token, Rezept- und Deskriptorpaare, Einheitenregel `round(Meter / 4)`, Umbenennungstabellen |
| `crates\core\src\pipe_editor.rs` | Rohre/Pumpen umstellen: `plan`, `apply_cost`, `rewrite_recipes`, `rename` (FString-Stellen im Body, Größenfelder nachziehen), Deckungsprüfung |
| `crates\core\src\plan.rs` | Zwischenpläne: `Measurement`, `TierShift`, `CostMove`, `PipeMeasurement`, `PipeChange`, `EditPlan`, `TargetMap`, `RecipeEdit` |
| `crates\core\src\edit_pipeline.rs` | **eine Datei**: `run` / `preview` / `derive_output_path` (`… [MkN].sbp`) / `backup_path` / `copy_blueprint_config` / `is_same_file`, `EditOptions` (`keep_cost`, `dry_run`, `in_place`, `validate`, `validate_report`, `convert_pipes`, `output_path`, `allow_overwrite`, `update_group_file`), `EditResult` (Nachkontrolle inklusive: `before`/`after`, `plan`, `swapped_tokens`, `kept_tokens`, `renamed_pipe_strings`, `recipes`, `wrote`, `skipped`, `config_copied`, `group_renamed`, `written_bytes`, und die Blob-Bilanz `validation_clean`/`validation_total`/`validation_problems`), `update_group_file` (Gruppen-Datei des **Eingabeordners** suchen – sonst die des nächsten höheren Ordners – und den Eintrag mitumbenennen, `--no-groups` aus; Untergruppennamen entstehen relativ zum Ordner der Gruppen-Datei, gemessen am Blueprint-Ordner); dazu die pfad- und io-Helfer des Kerns (`parent_dir`, `join_path`, `full_path_or_self`, `io_error`, …) |
| `crates\core\src\batch.rs` | **ein Verzeichnis**: `find_blueprints` / `scan_target` / `scan` / `run` / `run_directory` (Fehlerisolierung je Datei, Kollisionsschutz), `BatchOptions` (auch `validate` / `validate_report`), `BatchItem`, `BatchReport` (Blob-Bilanz je Datei nur im Berichttext, Abweichungen immer – §4.23 in `docs\testing.md`) |
| `crates\core\src\inspector.rs` | `summarize` + `BlueprintSummary` – Kenndaten für die Anzeige (Mark-Zählung, Objekte, Kosten, Rezepte, `max_mk`), `describe_targets` |
| `crates\core\src\vectors.rs` | `Vector3f`, `Quaternion4f`, `Vector3d`, `Vector4d`, `BuildableGeometry`, Zahlenformat-Helfer `trim3`/`trim4` |
| `crates\core\src\save_archive.rs` | **Spielstand-Behälter** (`.sav`) lesen/schreiben: Kopf (`SaveHeaderInfo`), Chunk-Tabelle, Body; `is_locked`; Body neu gechunkt, Chunks mit `Compression::new(6)` (= C# `CompressionLevel.Optimal`) |
| `crates\core\src\save_body_layout.rs` | Body-Rahmung des Spielstands: `SaveBodyLayout`, `SaveObjectRecord`, Complete-Tag-Voraussetzungen (`save_version ≥ 53`, `package_file_version_ue5 ≥ 1012`), `total_body_rest_size` (Versatz 0), `verify_records` |
| `crates\core\src\save_property_tree.rs` | Property-Structur-Reader für Save-Records: liest `mBlueprintCategoryRecords` (Array von Structs) **roh** (Tag- + Wertbytes), FStrings (UTF-8/UTF-16) und Struct-Größen, damit die Originalbytes erhalten bleiben (`fstring_bytes_like`) |
| `crates\core\src\save_groups.rs` | **Blueprint-Gruppierung**: Gruppen-Datei `blueprint-groups.json` (`BlueprintGroupFile`/`BlueprintGroup`/`BlueprintSubGroup`, camelCase), `default_path` + `resolve_group_file` (absolut, Zielordner zuerst dann die höheren Ordner), `resolve_save` (Suchordnung: SaveGames-Vorfahr des Blueprint-Ordners, dann Standardordner), `extract` / `extract_with_sync` (nur lesend; Vorher-Einsortieren, Datei landet fertig auf dem Blatt), `sync` + `file_into` + `GroupSyncReport` (fehlende `.sbp` einsortieren, Sammelgruppe `Neu`/`New`, Untergruppe nach Ordner), `apply` / `patch_body` (Größenkette Eigenschaft → Datensatz → `total_body_rest_size` → Complete-Tag), `build_category_array`/`build_category_value`/`build_sub_array`/`build_sub_value`/`build_blueprint_names`, `round_trip_check`, `try_rename_entry` (Umwandlung `X` → `X [MkN]`), `group_index`, `list_rows`, `disk_blueprint_names`, `enumerate_sbp_files`/`collect_sbp_files` ( Ordnerreihenfolge wie `Directory.EnumerateFiles`) |
| `crates\core\examples\compress-probe.rs` | Messbeispiel `cargo run -p sbpupdowngrade-core --example compress-probe`: compares C#-Chunk sizes with `zlib-rs` at levels 5/6/9 (`SmallestSize` ↔ `Compression::best()`, `Optimal` ↔ `Compression::new(6)`) |
| `crates\core\tests\bauplan_pruefung.rs` | **Integrationprüfungen am versionierten Test-Bauplan** `test\4x Mixer Mk6.sbp` (6 Prüfungen): Kopf-/Kenndaten wie nachgemessen (`vermisst_den_test_bauplan_wie_nachgemessen`), unveränderter Plan behält Kopf und Leib, Zielstufe in den Grenzen (`+`/`-`-Obergrenze), Rückbau ohne Schreiben plant nur (`herabsetzen_ohne_schreiben_planet_den_umbau`), Rückbau + Neulesen (`herabsetzen_und_nachkontrollieren`, byte-genau gegen die von Rust selbst geschriebene Datei), Stapel ohne Blob-Bilanz (`stapel_laest_die_blobprobe_stillschweigend`). Zahlen sind nachgemessen, nicht gerechnet (§4.15 in `docs\testing.md`) |
| `crates\cli\src\main.rs` | CLI: `info` / Edit-Modus, **Verzeichnismodus** (`--no-recursive`, `--no-overwrite`, `--report <datei>`: Stapel-Bericht zusätzlich als Datei, `write_report_file` / `report_needs_directory`), **Gruppenbefehle** (`groups-extract` / `groups-sync` / `groups-apply` / `groups-list` mit `--save`, `-o`, `--prune-missing`; `--no-groups` bei der Umwandlung), Optionen (`-o`, `--keep-cost`, `--pipes`/`--no-pipes`, `--lang`/`-l`/`--lang=`, `--dry-run`, `--in-place`, `--validate` / `--no-validate` über `validate_choice` – Gegenlesen bei Schreibläufen Standard, zuletzt gesetztes Flag gewinnt, `--verbose`, `--dump N`), Exit-Codes, Erklärungstext mit Umbruch (`write_explanation`), Panic-Hook + `catch_unwind` (Exit 4); **handgeschriebene** Argumentkette (`looks_like_delta`, `parse_delta`), keine eigene Formatlogik; gedruckte Listen (Klassenzensus, Band-/Aufzug-/Rohrgruppen) werden über `culture_cmp` sortiert, nicht über die `BTreeMap`-Reihenfolge; dazu 11 `#[test]`-Funktionen (Argumentlesen, Exit-Codes, Ausgabe in beiden Sprachen, `--report`, `culture_cmp`, Gegenlese-Flags) |
| `crates\gui\src\main.rs` | Oberfläche: Fenster bauen (`egui::ViewportBuilder`), Größe/Lage aus der Einstelldatei (nur ab 1120 × 620 Vorgabe), `--lang` vorbelegen, `--bild <pfad>` aus der Startkette herauslesen (darf nicht als Zielpfad landen), `mod icon;` und `viewport.with_icon(egui::IconData { … })` für das Fenstericon |
| `crates\gui\src\app.rs` | das Fenster: Zielfeld + Ordnerwahl (`rfd`), Richtung/Stufe, die sieben Ankreuzfelder des Einstellungsfelds (`Kosten anpassen`, `Rohre und Pumpen umstellen`, `Testlauf`, `Originale überschreiben`, `Unterordner einbeziehen`, `Ergebnisse überschreiben`, `Objekte gegenlesen`) und das Gruppenhäkchen, **Verarbeiten**/Abbrechen, Tabelle, Protokoll, Fortschrittsbalken + Statuszeile, Rückfrage vor dem Gruppenspielstand-Schreiben, Einstellungs- und Abwahl-Merken; die Arbeit läuft in einem **Arbeitsfaden** (`std::sync::mpsc`, Abbruch über `Arc<AtomicBool>`), der fertige Zeilenbilder (`ItemView`) und Meldungen an die Oberfläche schickt; Bandrahmen (`band_frame`), Abschnittsbeschriftungen (`section_caption`) und zahlenartige Zellen in Monospace (`numeric`) sitzen ebenfalls hier, und `--bild` löst nach dem gefüllten Rahmenaufbau den egui-Abgriff aus |
| `crates\gui\src\rows.rs` | `ItemView` aus `BatchItem`: Zelltexte, Statusfarbe (`color_for` in der Reihenfolge der C#-Fassung `BlueprintRow.BrushFor`), Gruppenzelle (`group_of`: erst Name der Datei, dann Name des Ergebnisses), Menschen-Größenangabe über `locale::compact`; dazu 10 `#[test]`-Funktionen |
| `crates\gui\src\table.rs` | zwölf Spaltenvorgaben (Breiten/Raster wie `MainWindow.Table.cs`), Filterauswertung (Text, Zahl mit `>=`/`<=`/`!=`/`KB`/`MB`), Breitenplanung (Sterne + Restspalte); dazu 14 `#[test]`-Funktionen |
| `crates\gui\src\settings.rs` | Einstelldatei lesen/schreiben (über `core::json`, ohne Fremd-JSON): Zielpfad, Stufe, Ankreuzfelder, Spielfeld, Sprache, Fenstergröße/-lage, gezogene Spaltenbreiten, gemerkte Abwahl je Zielpfad; das Lesen sitzt in `Settings::from_text()` (prüfbar, ohne die Einstelldatei anzufassen); dazu 10 `#[test]`-Funktionen |
| `crates\gui\src\strings.rs` | alle Beschriftungen und Meldungen Deutsch/Englisch (ein `text!`-Raster, eine Tabelle pro Text); das Raster legt zusätzlich die Prüftabelle `TEXTS` an, dazu Prüfsprachschloss `sprachzugang()`; 6 `#[test]`-Funktionen |
| `crates\gui\src\theme.rs` | dunkles Theme (Anthrazit + Türkis) wie `App.xaml` der C#-Fassung: Farbablage (`WINDOW`, `PANEL`, `ACCENT`, `OK`, `WARN`, `ERROR`, `SKIP` …) und `apply` mit den zentralen Raummaßen (Schriftgrößen, Abstände, Rahmenstil) |
| `crates\gui\src\bild.rs` | **Bildnachweis** `--bild <pfad>`: egui-Abgriff der eigenen Bildphase als unveränderte 24-Bit-BMP schreiben (`write_bmp` / `bmp_bytes`, ohne Fremdabhangigkeit); nur für die Oberfläche, nie in den gemeinsamen CLI-Suiten (Fallenpunkt 39); dazu 3 `#[test]`-Funktionen |
| `crates\gui\src\icon.rs` | **Fenstericon** als Pixelkonstante: `ICON_SEITE = 32` und `ICON_RGBA` (1024 Pixel, 4096 B) aus `assets\SbpUpDowngrade-32.png`, gelegt von `tools\icon-aus-png.ps1` – deshalb braucht der Bau keine Bildbibliothek; die Datei ist immer **LF** (`.gitattributes`, Fallenpunkt 42); **jedes** Pixel undurchsichtig (Alpha 255), weil Windows aus den Alpha-Werten die Maskenebene des Icons baut (Fallenpunkt 41); dazu 4 `#[test]`-Funktionen |
| `crates\winres\Cargo.toml` | Ressourcenpaket `sbpupdowngrade-winres` (`publish = false`, **keine Fremdabhängigkeiten**) – wird nur von den `build.rs` der beiden Frontends gebraucht und landet nie als eigenes Programm im Release |
| `crates\winres\src\lib.rs` | **.res-Schreiber und -.res-Leser in reinem Rust**: Icon-Datei einlesen, `VersionInfo` (DE- und EN-Zweig `040704b0` / `040904b0`), Manifest (`asInvoker`, `supportedOS`, `longPathAware`, bewusst **ohne** `dpiAware`), `res_bytes` / `write_res_datei`, dazu der Leser `res_eintraege` / `res_daten` / `version_knoten` für Nachkontrollen und `bau_ressourcen` (ruft alles im Bau auf); Layout folgt bytegenau dem `rc.exe`-Vorbild (Fallenpunkt 44); dazu 12 `#[test]`-Funktionen |
| `crates\cli\build.rs` | ruft `sbp_winres::bau_ressourcen` (CLI-Beschreibung „… (Kommandozeile)“): die Crate legt `sbpupdowngrade.res` im Bauordner ab und gibt sie über `cargo:rustc-link-arg=<pfad>.res` direkt an den Linker – **kein `rc.exe`, kein `windres` im Bau**; auf Nicht-Windows-Zielen und Nicht-MSVC-Zielen meldet der Bau nur „kein Datei-Icon“ und lässt die Ressourcen weg |
| `crates\gui\build.rs` | dito für die Oberfläche (Beschreibung „… (Oberfläche)“, `sbpupdowngrade-gui.res`) |
| `crates\winres\examples\res-vergleich.rs` | Gegenprobe gegen ein von `rc.exe` gelegtes `.res`-Vorbild: `cargo run -p sbpupdowngrade-winres --example res-vergleich -- <eigene.res> <vorbild.res>` meldet je Eintrag „identisch“ und am Ende `Dateien bytegleich: true\|false` |
| `docs\` | **verbindliche Doku = Dokugedächtnis (s. o.)**; enthält außerdem die übernommenen Bilder `SbpUpDowngrade-gui.png` (WPF-Standardansicht), `SbpUpDowngrade-gui-auswahl.png` (Dateiauswahl) und `SbpUpDowngrade-icon.png` – sie zeigen die **C#-Oberfläche** und bleiben der Maßstab, den `crates\gui\` nachbaut |
| `assets\` | Icon-Vorlagen, bytegleich zur C#-Fassung: `SbpUpDowngrade-16.png` (`DC17940F90284889`), `SbpUpDowngrade-32.png` (`BB1B0F3F5F1E2012`), `SbpUpDowngrade.ico` (`1011B9D74DB12843`), `SbpUpDowngrade.png` (`363533CAB336FC3A`) – `SbpUpDowngrade-32.png` ist die Vorlage für `crates\gui\src\icon.rs` (Fallenpunkt 40) |
| `README.md` (Projektordner) | **reine Anwenderdoku** (Deutsch): was das Programm tut, Fensterbedienung Schritt für Schritt, Kommandozeile samt Exit-Codes, was geschrieben wird, Gruppen, Meldungstexte und häufige Fälle, Hinweis auf Ungeprüftes. **Kein Bauweg, keine Prüfsuiten** – die stehen in `README-Repo.md`. Jede Aussage muss mit `docs\` übereinstimmen und bei CLI-/Namensänderungen mitwandern; Zeiger auf `docs\README.md` muss bleiben (`tools\docs-check.ps1`) |
| `README.en.md` | englische Fassung derselben Anwenderdoku – Inhalt muss mit `README.md` Schritt halten (beide verweisen aufeinander) |
| `README-Repo.md` (Projektordner) | **Repo-Doku** (Deutsch): Bau, Prüfsuiten und ihre Aufrufe, Parität zum C#-Original, Published-Größen, Projektalltag für Besucher; Zeiger auf `README.md` (Anwenderdoku) und `docs\README.md` |
| `README-Repo.en.md` | englische Fassung der Repo-Doku – muss mit `README-Repo.md` Schritt halten |
| `.gitignore` / `.gitattributes` | Repo-Hygiene: `target/` und `publish/` draußen, LF für Text, `.sbp`/`.sbpcfg`/`.sav`/`.png` als **binary** (Zeilenenden-Konvertierung würde die Testdatei zerstören) |
| `tools\sbp-inspect.ps1` | unabhängiger Struktur-Check (zweite Parser-Implementierung in PowerShell), `-Tool`-unabhängig |
| `tools\sbp-diff-body.ps1` | Bodies entpacken + Byte-Diff, klassifiziert „nur Stufen-Ziffern“ |
| `tools\roundtrip-test.ps1` | 5 Rundläufe (`-1/+1`, `-1/+1 --no-pipes`, `-3/+3`, `+2/-2`, `-10/+10`) + Diff; der `+2/-2`-Fall erwartet **bewusst unterschiedliche** Body-Länge (Rohre wechseln Mk2→Mk1 und bleiben dort). `-Tool` = zu prüfendes Programm |
| `tools\cli-test.ps1` | CLI-Prüfungen (**29 Fälle / 32 Prüfungen**): alle Aufrufformen, Fehlerfälle (Exit 0/1/2), Sprachen (`--lang`, `-l`, `--lang=`, `SBPUPDOWNGRADE_LANG`), Fehlererklärung (`Ursache:` / `Cause:`), `--pipes`/`--no-pipes`, Fassungsauskunft (`--version`, `-V`). Rust-eigene Fälle (wie `--report`) gehören nicht in die früheren gemeinsamen Suiten, sondern in `#[test]`-Funktionen (`docs\testing.md` §2.3) |
| `tools\batch-test.ps1` | Stapelmodus (10 Szenarien / 29 Prüfungen, 11 Protokollabschnitte): Verzeichnis, Unterordner, Kollisionen, Fehlerisolierung, `--no-overwrite`, `--in-place`, `--dry-run`, `-o`-Verbot. Gehörte zu den **gemeinsamen Suiten** (gegen die C#-Fassung gemessen, §2.1 in `docs\testing.md`) – keine Rust-only-Fälle |
| `tools\groups-test.ps1` | **Gruppierung über die CLI** (68 Prüfungen): `groups-extract` aus einer eingefrorenen Spielstand-Kopie, `groups-list`, `groups-sync`, unverändertes `groups-apply`, Verschieben/Umbenennen/UTF-16-Name/Gespenstname/gelöschte Datei, Rücklesen, `.bak`-Ablauf, `--prune-missing`, `--save`, Umwandlung mit Gruppen-Umbenennung und `--no-groups`, Fehlerpfade, DE/EN-Hilfetexte; ein echter Spielstand wird **nie live** patcht, nur Kopien |
| `tools\gui-test-rs.ps1` | **Suite der Rust-Oberfläche** (über UI-Automation, **192 Prüfungen ohne `-Shot`, 194 mit `-Shot`** – der Foto-Zweig zählt zwei Prüfungen mehr): Startwerte, Tabelle und alle Spaltenfilter, Kopf- und Zeilenhäkchen, Umwandeln mit Abwahl, GUI-Ergebnis **byte-genau gegen die CLI**, Gruppen holen/umbenennen/einsetzen (Rückfrage, `.bak`, Spielstand-Inhalt), Neulesen, Sprachwechsel, Breiten ziehen und merken, Breiten zurücksetzen, Abwahl über drei Starts, Foto der gemalten Pixel (`--bild`, §3.3 in `docs\gui-and-batch.md`; angesprochen wird über die Bedienungsnamen (`TargetBox`, `FilterBox<Spalte>`, `FileSelectCheckBox`, `RunButton`, …) |
| `tools\publish.ps1` | Kommandozeile **und** Oberfläche als **Einzeldatei** für `windows` (`cargo build`), `linux` (`x86_64-unknown-linux-gnu`, Oberfläche mit Merkmal `wayland`) und `linux-static` (`x86_64-unknown-linux-musl`, über cargo-zigbuild – dort **nur die Kommandozeile**, s. o. Fallenpunkt 35); `-Target windows,linux,linux-static` und `-Component cli,gui` getrennt wählbar; legt neben den Dateien die **reine Anwenderdoku** (`README.md` + `README.en.md` aus dem Projektordner) samt dem Ordner `screenshots\` mit den Fenstersfotos ab, die diese READMEs inline zeigen; das **`docs\` wird nicht mitgelegt** (nur im Repository) und eine `docs\`-Kopie einer früheren Veröffentlichung wird beim Legen entfernt; `-Check` misst jede Datei (Hilfedurchlauf bei der Kommandozeile über WSL, `ldd`-Bindung bei der Oberfläche – ein Fenster wird im Prüflauf nicht gestartet) |
| `tools\release-pack.ps1` | **Release-Paketierung**: baut aus `publish\` die Release-ZIPs `sbpupdowngrade-<fassung>-{windows,linux,linux-static}-x86_64.zip` (Programmdateien + `README.md` + `README.en.md` + `screenshots\`) und die `SHA256SUMS-<fassung>.txt`; Fassung kommt aus `Cargo.toml`. **`Compress-Archive` ist absichtlich außer Dienst**: es kann den Unix-Modus nicht eintragen – die Linux-Dateien brauchen **755**, alles andere **644** (der Modus wird nach dem Schreiben ins Zentralverzeichnis geschrieben, Eintrag-Offset 38); Exit 0 und `ERGEBNIS: Release-Paketierung OK` |
| `tools\crossos-check.ps1` | **Windows-Rust gegen Linux-Rust** über WSL: zwei Phasen (Zustand A, Gruppen-Datei ändern, Zustand B) mit 25 Fällen, darunter Stapel mit `--report`; maskiert Lauf-Artefakte (Zielordner, Zeitstempel, `sourceSave`, Zeilenenden, Trennzeichen in der `--report`-Datei) |
| `tools\docs-check.ps1` | **Doku-Frische**: Banner + `Stand:` gegen Quelländerungsdatum (Quellscan rekursiv über `*.rs`, `*.toml`, `*.ps1`, ohne `target\`/`publish\`), Dateimap vollständig, Index vollständig, Querverweise gültig |
| `tools\icon-aus-png.ps1` | **Icon-Quelltext legen** (Windows, System.Drawing): liest `assets\SbpUpDowngrade-32.png` und schreibt die RGBA-Pixel als `crates\gui\src\icon.rs` (`-Png`, `-Rust`, `-Seite`, `-Alpha deckend\|unverandert`, `-Grundfarbe 21,26,33`) – der Bau braucht dadurch keine Bildbibliothek; malt standardmäßig deckend (Fallenpunkt 41) |
| `tools\icon-nachweis.ps1` | **Fenstericon nachweisen** (Windows): `WM_GETICON` (groß `ICON_BIG` / klein `ICON_SMALL`) → `GetIconInfo` + `GetObject` (echte Kantenlänge) → `DrawIconEx` in ein 32-Bit-Speicherbild; geprüft werden Kantenlänge, nicht schwarze Pixel, wörtliche Farbton-Treffer gegen die Vorbildpalette und Treffer in Vorbild-Farbtonnähe – **7 Prüfungen, 0 Fehler** bei unveränderter Kantenlänge, **10** wenn Windows die Icon-Ebene umrechnet (dann Hellanteil und hellster Pixelwert statt wörtlicher Treffer), Exit 0/1/2, DE/EN mit `Ursache:` / `Cause:` (`-Gui`, `-Vorbild`, `-Bild`, `-MinTiefe`, `-MinAnteil`, `-MinNah`, `-MinHell`, `-MinLeuchtkraft`); nur für die Oberfläche, nie in den CLI-Suiten (Fallenpunkt 39 / 41) |
| `tools\clone-test.ps1` | **Klon-Nachweis**: `git clone` in einen Zielordner, danach SHA256 der Testdateien Original ↔ Klon, `.gitattributes`-Wirksamkeit (`check-attr`), Zeilenenden- **und BOM-Prüfung** aller Textdateien (Byte für Byte gelesen), Bau im Klon (0 Warnungen, beide Ausgaben) und darin Rundlauf + CLI + Gruppen (mit `-Blueprint` und `-Save` aus dem Klon bzw. Parameter) + Doku-Check; Exit 0 und `ERGEBNIS: Klon-Nachweis OK` |
| `test\4x Mixer Mk6.sbp` / `.sbpcfg` | einzige Testdateien, im Ordner `test\` (49 618 B / 205 B) – Beleg für alle gemessenen Offsets |

Die beiden C#-abhängigen Werkzeuge `parity-check.ps1` (C# gegen Rust über vier Suiten) und
`gui-test.ps1` (**119** UI-Automation-Prüfungen der WPF-Oberfläche) sind **nicht mehr im
Repository**: die C#-Fassung liegt auf diesem Rechner nicht mehr. Ihre letzten Protokolle stehen in
`docs\testing.md` §2.1 und §4.12, die Skripte sind außerhalb des Repos gesichert. Was bleibt, sind
die Rust-eigenen Suiten – und der Umstand, dass alle Prüfskripte ihre Standardwerte **aus
`$PSScriptRoot`** beziehen (Projektordner = eine Ebene über `tools\`): dieselbe Suite läuft deshalb
im Projektordner wie in einem frischen Klon, ohne einen Rechnerpfad vorauszusetzen.

## Kritische Fallen (bevor du Code änderst!)

1. **ZLIB, nicht Roh-Deflate.** Chunk-Daten beginnen mit ZLib-Header: Original `78 9C`, unsere
   Ausgabe `78 DA`. In Rust heißt das `flate2` mit **`zlib-rs`**-Backend
   (`flate2 = { version = "1", default-features = false, features = ["zlib-rs"] }`): das reine
   Rust-zlib packt Blueprint-Chunks mit `Compression::best()` **byte-genau** wie .NET
   `CompressionLevel.SmallestSize`. Ohne dieses Backend (Standard: miniz) entstehen gleich große,
   aber anders kodierte Ströme – die Byte-Vergleiche der Suiten brechen.
2. **Zwei verschiedene Kompressionsstufen, nicht verwechseln.** Blueprints: `Compression::best()`
   (`blueprint.rs`). Spielstand-Chunks: `Compression::new(6)` = .NET `CompressionLevel.Optimal`
   (`save_archive.rs`). Gemessen mit `crates\core\examples\compress-probe.rs`.
3. **`.sav`-Ausgabe wird strukturell verglichen, nicht byte-genau.** zlib-rs Stufe 6 und .NET
   `ZLibStream` liefern unterschiedlich kodierte, aber gleich lange Ströme. Der Paritätsbeweis für
   Spielstände ist deshalb **Dateikopf + Chunk-Tabelle + dekomprimierter Body** (Body-SHA256
   identisch, 2273 Chunks, 297 907 408 B); Details in `docs\testing.md` §2.
4. **FString = int32 Länge inkl. abschließendem NUL; negativ = UTF-16** (`-n` → `n*2` Bytes),
   `0` = kein String. `RawString::raw` enthält das Längenfeld – deshalb reproduziert die
   Kopf-Reserialisierung die Originalbytes. **Beim Umschreiben darf kein String länger/kürzer
   werden** (deshalb werden bei Bändern nur gleich lange Mk-Token getauscht).
5. **Ein einziger Tausch-Pass.** Alle Fundstellen werden zuerst gesammelt (mit Originalstufe), dann
   ersetzt. Zwei Pässe würden nachziehen (Mk4→Mk6 und danach Mk6→„Mk8“→begrenzt auf Mk6) – genau das, was
   `+2` bei schon vorhandenen Mk6-Bändern falsch machen würde.
6. **Body-TOC-Größen schließen Zählerfelder ein** (häufigster Parser-Fehler, 4 Bytes):
   `fullSize` = Body − 4; `objectHeadersSize` **inkl.** des `objectCount`-Felds
   (`8 + 197910 = 197918` ✓); `allObjectsSize` **inkl.** des **folgenden** `objectCount`-Felds
   (`197922 + 566997 = 764919` = Body-Länge ✓). Blob-Walk endet byte-genau am Body-Ende.
7. **`.sbp` hat kein `totalHeaderSize`- und kein `mapName`-Feld, Blob-Objekte keine
   `objectGameVersion`-Präambel** – das alles ist `.sav`-Format. Blueprint-Blobs beginnen direkt
   mit ObjectReference (Aktor) bzw. `serializationControl` (Komponente).
8. **Chunk-Framing** (gemessen): Tag `C1 83 2A 9E` + `0x22222222` + `maxChunkSize` 131072 +
   `uint32 0` + Algo-Byte `3` + **4 × uint64** (compressed/uncompressed jeweils doppelt, müssen
   übereinstimmen) + ZLib-Daten ab Offset +49. Algo ≠ 3 oder `serializationVersion` ≠ 3 → bewusst
   mit Meldung abbrechen, nicht raten.
9. **Blob-Grammatik ist Version-abhängig.** `serializationControl`-Byte nur bei UE5Version ≥ 1011;
   Property-Header-Modus ab UE5Version ≥ 1012 (`headerTypeA` 0/1/2, `int32 propertySize`,
   `hasPropertyGuid`); unbekannte Property-Typen werden über `propertySize` übersprungen. **Jede**
   gelesene Property gegen `propertySize` gegenprüfen. Testdatei: UE4 522 / UE5 **1017**,
   licensee 3, Engine 5.6.1. Maßstab: `Blob-Prüfung: 803/803 Objekte byte-genau gelesen` muss grün
   bleiben – daran siehst du sofort, wenn du die Grammatik anfasst.
10. **Längenmessung:** Bänder über `mSplineData` (Array `SplinePointData`, Einheits **cm** →
    euklidisch aufsummiert), Aufzüge über `mTopTransform` Translation **Z**. **Nicht** die
    TOC-Position/Rotation verwenden (die gehört zum Aktor-Eintrag, nicht zur Baulänge).
    Fallback-Kette Aufzug: `mTopTransform` → Spline → 0 mit Warnung.
11. **Reihenfolge in `edit_pipeline::run`:** `plan` → `apply_cost` → `rewrite_recipes` →
    `apply_tokens` → Datei bauen. Kosten- und Rezeptarbeit sieht den **unveränderten** Header.
    Gruppenbildung der Kosten: `(vonMk → nachMk)` über Bänder **und** Aufzüge zusammen; Mk6 hat
    **zwei** Materialien (`Desc_FicsiteMesh` + `Desc_TimeCrystal`) – beide müssen separat
    mitwandern, sonst „verschenkt“ der Blueprint Zeitkristalle.
12. **Header-Kosten sind Aggregate**, keine Stückliste je Bauteil. `Desc_FicsiteMesh` 147 bei 156
    Einheiten Geometrie ist **normal** → das Werkzeug begrenzt die Menge auf den Headerwert und
    warnt. Nie Mengen erfinden oder erhöhen; `--keep-cost` überspringt den ganzen Schritt.
13. **Deskriptorname ≠ Anzeigename:** Steel Beam = `Desc_SteelPlate`, Encased Industrial Beam =
    `Desc_SteelPlateReinforced`, Alclad Aluminum Sheet = `Desc_AluminumPlate`, Ficsite Trigon =
    `Desc_FicsiteMesh`. Pfadmuster:
    `/Game/FactoryGame/Resource/Parts/<Name>/Desc_<Name>.Desc_<Name>_C`
    (Rezepte: `/Game/FactoryGame/Recipes/Buildings/Recipe_<Name>.Recipe_<Name>_C`).
14. **Rohr-Umbenennung ändert Stringlängen.** Ein `Build_PipelineMK2` → `Build_Pipeline` ist kein
    Zifferntausch: jedes Vorkommen (Klassen-Deskriptor, Instanzname in `mConnections`, Class-Name im
    ObjectHeader) ist eine eigene FString-Stelle, und jede Längenänderung muss bis in `propertySize`,
    `BlobSize`, `BodyFullSize`, `ObjectHeadersSize` und `allObjectsSize` durchgezogen werden – sonst
    scheitert der Blob-Walk. Deshalb: **eine** Sammel-Pass (`pipe_editor::rename`), danach die
    Deckungsprüfung und **vor** dem Schreiben die Body-Neukompression mit neuen Chunk-Größen. Beweis
    über die unabhängige Strukturprüfung: Body **761 622** statt 764 919, `objectHeadersSize`
    197 910 → 196 014, `ERGEBNIS: Struktur-Prüfung OK`.
15. **Rohrkosten kommen aus der Geometrie** (`cost = Rezeptmenge × max(1, round(Bogenlänge_m / 4))`,
    Bogenlänge = kubischer Hermite-Spline durch `LeaveTangent`/`ArriveTangent`, 400 Abtastschritte,
    gerader Abschnitt als Kurzschluss). Nicht die Luftlinie verwenden. Kalibriert über 156
    Blueprints (`docs\belts-and-costs.md` §3–4).
16. **Spielstand-Patchung (Gruppen) hat eigene Regeln** (`save_groups.rs`,
    `docs\blueprint-groups.md` §6): nur Complete-Tag-Spielstände (`save_version ≥ 53` **und**
    `package_file_version_ue5 ≥ 1012`, Legacy bewusst ablehnen); gesperrte Spielstanddatei vorher
    prüfen (`save_archive::is_locked`); jede Größenänderung muss die ganze Kette durchlaufen –
    Eigenschaft → `dataBlobBinaryLength` des Datensatzes → `total_body_rest_size` (Body-Versatz
    **0**) → Complete-Tag-`binarySize` – und der Body wird **neu gechunkt**; vor dem Ersetzen immer
    komplett zurücklesen und vergleichen (`round_trip_check`), ersetzen nur per Umbenennen mit `.bak`
    (vorhandene `.bak` nie überschreiben). Blueprint-Namen sind FStrings: reines ASCII UTF-8
    (positive Länge), Umlaute UTF-16 (**negative** Länge `-(Zeichen+1)`); Rohbytes über
    Gruppenwechsel mitnehmen (`SubTree.original_name_bytes`), sonst verändert die Patchung Namen.
    **Niemals einen echten, laufenden Spielstand patchen** – Prüfungen arbeiten mit Kopien.
17. **Gruppen-JSON ist handgeschrieben** (`json.rs`, kein serde) und muss byte-genau sitzen:
    UTF-8 **mit BOM**, 2 Leerzeichen Einrückung, camelCase, leere Felder inline `[]`,
    `blueprints`-Einträge mit 12 Leerzeichen, Schluss-`}` ohne Absätze danach, Umlaute **ohne**
    `\u`-Ausweichung. Der Zeilenumbruch folgt der Plattform (`json::line_break()` = CRLF auf
    Windows, LF auf Linux) – ebenso wie .NET `JsonSerializerOptions.NewLine`standardmäßig
    `Environment.NewLine` benutzt. Ein Test, der Windows- und Linux-Ausgabe vergleicht, muss
    Zeilenenden maskieren (`tools\crossos-check.ps1`).
18. **Zahlen folgen der Systemsprache, nicht der Meldungssprache.** `locale::detect()` setzt
    `decimal_point()` nach der Systemsprache (Windows: `GetUserDefaultUILanguage`, sonst
    `LANGUAGE`/`LC_ALL`/`LANG`): auf einem deutschen System bleibt das **Komma** auch bei
    `--lang en` stehen, genauso wie die C#-Fassung nach `CurrentCulture` formatiert und die Sprache
    nach `CurrentUICulture` wählt. Rust schreibt sonst immer Punkt – deshalb läuft jede
    Nachkommazahl über `locale::fixed`/`locale::compact`.
19. **Ordnergehung muss die .NET-Reihenfolge nachbilden.** `save_groups::enumerate_sbp_files` geht
    wie `Directory.EnumerateFiles(root, "*.sbp", AllDirectories)`: erst die Dateien des Ordners
    (nach kleingeschriebenen Namen sortiert), dann die Unterordner nach Namen. Weicht die Reihenfolge
    ab, entsteht eine anderen **sortierte** `groups-sync`-Ausgabe – genau die Abweichung, die beim
    Port einmal gefunden und behoben wurde.
20. **Ausgabename enthält `[MkN]`** → PowerShell-Globbing: `Get-Item`/`-Filter`/Wildcards finden die
    Datei **nicht**. Immer `-LiteralPath`, oder über `.Name` mit Regex filtern (so machen es die
    Testskripte).
21. **UTF-8-Konsole:** Tool-Ausgabe ist UTF-8. In Testskripten ohne
    `[Console]::OutputEncoding = [Text.Encoding]::UTF8` (und `$OutputEncoding`) werden Umlaute zu
    `?` – Textvergleiche wie `'Blob-Prüfung'` schlagen dann fehl, ohne dass etwas kaputt ist.
    Doppelter Fall: `pwsh -File … > datei.txt` aus einer anderen pwsh decodiert nach Windows-Codepage
    und schreibt erneut UTF-8 (`F├Ârderb├ñnder`) – in **beiden** Ebenen UTF-8 setzen.
22. **CLI-Parser ist handgeschrieben** (`main.rs`, kein clap): alles, was wie eine Option aussieht
    und unbekannt ist, **muss** Exit 2 geben (`--quatsch`), sonst verschwindet Tippfehler-Input
    stillschweigend als Dateiname. Echte Deltas (`-2`) sind Positionsargumente – `looks_like_delta`
    grenzt sie ab; `+M`/`-M` = Platzhalter für 1 Stufe; Delta `0` = Fehler. Sprache wird **vor**
    allem anderen gestellt (Vorwärtsscan nach `--lang`/`-l`/`--lang=`), damit auch Hilfetexte und
    frühe Fehler in der gewünschten Sprache antworten.
23. **Panic ≠ Fehlerklasse.** Ein Rust-Panic ist das, was in C# eine unerwartete Ausnahme ist:
    `main` stellt einen Panic-Hook (`Unerwarteter Fehler:` + Erklärung), fängt die Umrandung mit
    `catch_unwind` und verlässt das Programm mit Exit 4. `panic = "abort"` im Release-Profil wäre
    hier ein Fehler – die Meldung verschwände. Details nur mit `SBPUPDOWNGRADE_DEBUG=1`.
24. **Keine Reserialisierung von Objekten.** `object_body.rs` liest, schreibt nie: unbekannte
    Properties werden über `propertySize` übersprungen und die Rohbytes zurückgegeben. Wer hier
    „verbessernd“ neu schreibt, zerstört Blobs, die der Blob-Walk danach nicht mehr erreicht.
25. **Stapelmodus: Ergebnisnamen können auf Eingaben zeigen.** `A [Mk5].sbp` (Delta `+1`) und die
    Eingabe `A [Mk5].sbp` sind dieselbe Datei – ohne Kollisionsschutz in `batch.rs` würde eine Quelle
    überschrieben oder zwei Quellen würden ins gleiche Ziel schreiben. Deshalb: Zielname vor dem Lauf
    vorhersagen (`clamp_mark(max_mk + delta)`), Kollisionen **übersprungen** melden, und in
    `edit_pipeline` zusätzlich `is_same_file` prüfen. Finger an `batch.rs` → `tools\batch-test.ps1`
    läuft.
26. **Sprache niemals cachen.** `locale::t(de, en)` wird bei jeder Ausgabe ausgewertet.
    `--lang` überschreibt die Umgebungsvariable nur für diesen Lauf.
27. **Linux-Bau braucht zig als Bindeglied.** `cargo install cargo-zigbuild` + zig 0.14.1;
    `cargo zigbuild --release --target x86_64-unknown-linux-gnu` (glibc) und
    `… --target x86_64-unknown-linux-musl` (vollständig statisch, läuft auch ohne Rust/Laufzeit).
    Reines Rust in den Abhängigkeiten ist Voraussetzung – ein C-Backend (miniz, razzle) würde hier
    Kreuzübersetzer-Arbeit machen lassen.
28. **WSL ist der Linux-Prüfweg, mit eigenen Fallstricken.** `T:` ist dort `/mnt/t`; Skripttexte
    vorher von CRLF befreien (`sed -e 's/\r$//'`); Backslash ist kein Pfadtrenner; ein
    Startverzeichnis mit `#` kann WSL nicht übersetzen – der Vergleich startet
    deshalb im Projektordner-Pendant ohne `#`-Problem und übergibt Pfade als Argumente; ohne `dotnet`
    in WSL läuft dort nur die Rust-Datei. Für die Sprache wird `LANG`/`LANGUAGE` gesetzt (kein
    `LC_ALL`: eine bash-Locale-Warnung würde eine Extra-Ausgabenzeile erzeugen und den
    Zeilenvergleich verschieben).
29. **PowerShell-Fallen in den Prüfskripten.** Doppelte Anführungszeichen expandieren bash `$?`
    (einzelne benutzen); ein Hilfs-Baustein zum Quoten muss durch Verkettung entstehen
    (`"'" + $escaped + "'"`), die interpolierte Form schluckt das Schlusszeichen; Byte-Scheiben von
    MB-großen Dateien (`$data[a..b]`) sind unbrauchbar langsam – Cursor bzw.
    `[IO.MemoryStream]::new($slice)` benutzen; `'{0:x2}' -f` statt `.ToString('x2')`;
    `$extra = if (…) { $case[3] } else { @() }` ergibt einen **String**, Zuweisungen vor
    `& $Tool … @extra` immer in `@()` fassen; `.NET`-Pfade in Skripten laufen gegen das
    **Prozessverzeichnis**, nicht gegen die PowerShell-Location.
30. **Git darf die Testdatei nicht anfassen.** `.gitattributes` markiert `*.sbp` / `*.sbpcfg` /
    `*.sav` / `*.png` als `binary` und erzwingt LF für Text. Fehlt das (oder jemand checked mit
    `core.autocrlf=true` aus), bekommt die Referenzdatei CRLF – dann schlagen alle Byte-Vergleiche
    fehl, ohne dass am Code etwas falsch ist. `.gitignore` hält `target/`, `publish/` und generierte
    `… [MkN].sbp` / `.sbp.bak` draußen; `test\4x Mixer Mk6.sbp` muss **getrackt** bleiben. Dasselbe Problem
    in klein ist ein **UTF-8-BOM** in einer Textdatei: `tools\clone-test.ps1` prüft in jedem Klon
    Zeilenenden **und** BOM (2026-12-12 fand er einen BOM in `crates\core\src\save_property_tree.rs`;
    entfernt, Bau, Einzelprüfungen und alle Suiten danach unverändert grün).
31. **Vergleichsprogramme maskieren nur Lauf-Artefakte.** `tools\crossos-check.ps1` (und früher
    `tools\parity-check.ps1`, nicht mehr im Repository) blenden Zielordner, Zeitstempel, den
    `sourceSave`-Pfad und Zeilenenden aus; alles andere muss exakt gleich sein. Ein Dateiunterschied,
    der nur in Zeilenenden liegt, zählt als **gleich** und wird als eigene Gruppe gemeldet – er ist
    kein Portfehler, aber auch kein Freibrief: Inhalt, Größe und Reihenfolge müssen stimmen.
32. **Doku auf Rust umschreiben, nicht übersetzen.** Die Artikel stammen aus dem C#-Projekt. Wo ein
    C#-Name durch einen Rust-Pfad ersetzt wird, muss die Aussage prüfbar bleiben (Dateiname,
    Funktion, Befehl). Aussagen über die **C#-WPF-Oberfläche** bleiben als solche gekennzeichnet – die
    Rust-Oberfläche (`crates\gui\`) ist die eigene Fassung nach diesem Vorbild, ihre Zahlen stehen in
    `docs\gui-and-batch.md` §3.2 und `docs\testing.md` §4.13.
33. **Merkmalereinigung ändert Binary-Größen, nicht die Ausgabe.** Mit dem Oberflächenpaket im
    Workspace zieht `egui` über `png` das `flate2`-Standardbackend `miniz_oxide` in den gemeinsamen
    Graphen: `cargo build --release` über **alle** Pakete liefert die Kommandozeile mit
    **1 345 024 B** statt **1 329 664 B** (Stand mit `--report`, 2026-12-12: **1 353 728 B** gegen
    **1 337 344 B**; Stand nach der Kulturvergleich-Messung: **1 355 264 B** gegen **1 339 392 B**; Stand
    mit Gegenlesen als Standard, 2026-12-12: **1 358 336 B** gegen **1 342 976 B**).
    Geschrieben wird dasselbe (gemessen: 47 295 B,
    SHA256 identisch), weil `crates\core` `flate2` mit `zlib-rs` verlangt. Also: `tools\publish.ps1`
    baut `-p sbpupdowngrade-cli`, und Größenangaben in der Doku gelten für genau diesen Bauweg
    (`docs\testing.md` §4.10, §9). Neu nachgemessen (dieselbe Klonkopie auf dem Stand `04bf6da`, je
    frischer Zielordner): bei der Oberfläche wirkt zusätzlich die `--target`-Angabe – allein gebaut ohne
    `--target` **8 574 976 B**, mit `--target x86_64-pc-windows-msvc` **8 573 440 B** (1 536 B
    Unterschied); bei der Kommandozeile macht die `--target`-Angabe keinen Größenunterschied. Auf dem
    heutigen Stand (breite Pfadfelder) misst derselbe Vergleich **8 578 560 B** ohne und
    **8 577 024 B** mit `--target` – wieder 1 536 B.
34. **Linux-Fenster braucht EGL, nicht GLX.** Das Merkmal `x11` von `eframe` bindet glutin **nur mit
    GLX** an; die Xwayland von WSLg stellt kein GLX bereit, deshalb endet die reine `x11`-Fassung dort
    mit `Glutin … NotSupported("provided native window is not supported")`. Dafür gibt es in
    `crates\gui\Cargo.toml` das **zuschaltbare** Merkmal `wayland` (`wayland = ["eframe/wayland"]`):
    Standard bleibt ohne (reine `x11`-Fassung, 12 818 208 B), mit `wayland` (13 195 144 B) legt das
    Fenster unter WSLg EGL-Kontext und Fenster wirklich an. Nachgemessen in `docs\testing.md` §4.14;
    die UI-Automation-Suite (`tools\gui-test-rs.ps1`) fährt trotzdem nur das Windows-Fenster (AccessKit
    meldet auf Linux über AT-SPI, keine UI-Automation-Brücke).
35. **Eine statische Linux-Datei kann kein Fenster öffnen.** winit bindet **beide** Fensterseiten zur
    Laufzeit per `dlopen` an: die musl-vollständig-statische Oberfläche meldet auf der Wayland-Seite
    `WaylandError(Connection(NoWaylandLib))` und auf der X11-Seite `LibraryOpenError(… "opening library
    failed (Dynamic loading not supported)")`; `ldd` zeigt dafür `not a dynamic executable`. Daraus folgt
    für `tools\publish.ps1`: **`linux-static` bekommt die Kommandozeile, nicht die Oberfläche** – die
    Linux-Oberfläche ist die glibc-Datei in `publish\linux\` (Merkmal `wayland`). Auf der reinen
    X11-Seite fehlt ohne `libxkbcommon-x11` (in diesem WSL-Image nicht installiert) schon beim glibc-Bau
    jede Möglichkeit, das Fenster zu öffnen (`Library libxkbcommon-x11.so could not be loaded`).
    Nachgemessen in `docs\testing.md` §4.14.
36. **Oberflächen-Einzelprüfungen vergleichen mit C#, nicht mit einer Idealvorstellung.** Die 52
    `#[test]`-Funktionen in `crates\gui\src\` (`rows.rs`, `table.rs`, `settings.rs`, `app.rs`,
    `strings.rs`, `icon.rs`, `bild.rs`)
    erwarten das, was die C#-WPF-Fassung tut: `color_for` folgt der Reihenfolge von
    `BlueprintRow.BrushFor` (Fehler → kein Ergebnis → geschrieben → gesperrt/übergangen → Testlauf →
    Warnung), die Einstelldatei trägt die C#-Feldnamen (`savePath`, `windowWidth`, `columnFilters`,
    `deselected`), und ein gesperrter Eintrag **ohne** Ergebnis ist grau (`theme::MUTED`), nicht grün.
    Ein Test, der eine „schönere“ Farbe erwartet, ist ein falscher Test. Prüfungen, die die Sprache
    brauchen, nehmen `strings::sprachzugang()` (Prozessschloss, Deutsch im `Drop`); Kern- und
    Oberflächenprüfungen laufen in verschiedenen Testbinaren. Protokoll `docs\testing.md` §4.15.

37. **Gedruckte Namenslisten sortieren mit `culture_cmp`, nicht mit der `BTreeMap`-Reihenfolge.** Die
    C#-Fassung benutzt `SortedDictionary<string, int>` ohne eigenen Vergleich (`Sbp\Inspector.cs` Zeile 21,
    `Sbp\BeltEditor.cs` Zeile 47) – also `Comparer<string>.Default`, kulturgeführt. Nachgemessen
    (`docs\testing.md` §4.18): `_` steht vor Buchstaben, Ziffern und andern Satzzeichen; andre
    Satzzeichen stehen vor Buchstaben; Buchstaben werden Groß-/Kleinschreibung-unabhängig verglichen;
    bei gleicher Grundform steht der **Klein**buchstabe zuerst; Ziffern werden Zeichen für Zeichen
    verglichen, nicht als Zahl (`Mk10` vor `Mk2` und vor `Mk9`). Rusts `BTreeMap` ordnet byte-genau und
    landete damit bei 10 von 146 Korpus-Blueprints auf einer anderen Klassenreihenfolge. Festgeschrieben
    im Test `zeichenvergleich_wie_die_cs_fassung`. Ausnahmen, die byte-genau bleiben:
    `UntouchedPipeParts` ist in C# ausdrücklich `StringComparer.Ordinal` (`Sbp\BeltEditor.cs` Zeile 40),
    und die **Schreibreihenfolge** der Stapelausgaben folgt dem Pfad (`crates\core\src\batch.rs`).

38. **`ui.columns` beansprucht die ganze restliche Breite – alles danach Abschließende wird
    abgeschnitten.** In `egui` nimmt ein Kind, das den ganzen verbleibenden Raum will (`ui.columns(n, …)`,
    `with_layout`, `end_row`), die komplette Breite der Zeile. Steht es **nicht** als letztes Kind eines
    `ui.horizontal`, werden alle späteren Widgets gezeichnet, aber außerhalb des sichtbaren Bereichs –
    ohne Fehlermeldung. So waren **Verarbeiten** und **Abbrechen** in der Rust-Oberfläche zeitweise
    unsichtbar, obwohl beide Knöpfe im Code standen und die Suite sie suchte (`tools\gui-test-rs.ps1`
    meldete „Knopf nicht gefunden“). Regel im Oberflächenbau: erst die Knöpfe, dann das
    raumbeanpruchende Kind. Nachgemessen mit UI-Automation (`RunButton` 148 × 28, `CancelButton`
    104 × 28), nicht mit einem Bildschirmfoto – die GPU-Ausgabe dieser Oberfläche liefert auf diesem
    Rechner mit `CopyFromScreen` und `PrintWindow` wiederholt einen **weißen** Innenbereich
    (`docs\gui-and-batch.md` §3.3).

39. **Bildschirmabgriffe von außen sind bei dieser Oberfläche kein Nachweis – der Abgriff der eigenen
    Bildphase ist es.** Die Rust-Oberfläche zeichnet über glow/EGL. Auf diesem Rechner brachten
    `CopyFromScreen` (_desktop_ funktioniert: 17 Farbtöne auf dem Tischbild) aber `CopyFromScreen` des
    **Fensterrechtecks** und `PrintWindow` (Flags 2, 1 und 0) für dieses Fenster ausnahmslos
    `rgb(255,255,255)` und `rgb(0,0,0)` – auch vor der Oberflächenerneuerung und auch bei der
    C#-WPF-Fassung, während dasselbe Fenster über UI-Automation alle Elemente mit richtigen Geometrien
    meldete. Nachgemessen (`T:\TEMP\opencode\bild-nachweis.ps1`): die Aufnahme ist das Problem, nicht das
    Fenster. Nachweis der Oberfläche ist deshalb weiterhin die Suite `tools\gui-test-rs.ps1`
    (192 Prüfungen ohne Foto-Zweig, 194 mit `-Shot`; UI-Automation) samt Geometrie-Ausdruck (`T:\TEMP\opencode\geometrie-gui-rs.ps1`).
    **Zusätzlich** malt die Oberfläche auf Verlangen ihr eigenes Bild: `--bild <pfad>` bittet egui um
    `Context::request_screenshot` und schreibt die gemalten Pixel als 24-Bit-BMP
    (`crates\gui\src\bild.rs`, kein zusätzlicher Fremdabhangigkeit) – zuletzt gegen die veröffentlichte
    Datei (8 577 024 B) gemessen **1860 × 1230 px / 6 863 454 B**, daraus 410 515 B PNG; **Vollscan aller
    2 287 800 Pixel: 4 673 verschiedene Farbtöne** (Bandton `rgb(27,33,41)` 1 531 578 mal, Themasystemfarbe
    `rgb(18,22,28)` 175 639 mal, Akzentfarbe `rgb(56,198,228)` 19 027 mal; derselbe Zweig einen Stand
    vorher, Datei 8 573 440 B: 4 209 Farbtöne, Bandton 1 464 990 mal, `rgb(18,22,28)` 233 213 mal, Akzent
    20 884 mal). Der Abgriff sind **Bildpunkte = Punkte ×
    Bildschirm-Skalierung** (gemerkte 1240 × 820 Punkte × 1,5 bei 150 %): auf dem früheren
    1024-×-768-Schirm ohne Skalierung maß derselbe Zweig 1024 × 768 / 2 359 350 B / 786 432 Pixel /
    **3 491 Farbtöne** (Bandton 526 633 mal, `rgb(18,22,28)` 57 534 mal, `rgb(56,198,228)` 6 868 mal). Ein
    früher gemeldeter Zähler „12 634 Farbtöne (Maschenweite 2 px)" war mit
    falschem Byteschritt gemessen und ist gestrichen (`docs\gui-and-batch.md` §3.3,
    `docs\testing.md` §4.13 und §4.24). Dieser
    Schalter gehört **nur** zur Oberfläche: er darf in keinen der gemeinsamen CLI-Suiten
    (`cli-test.ps1`, `batch-test.ps1`, `roundtrip-test.ps1`, `groups-test.ps1`)
    aufgenommen werden, weil die C#-Fassung ihn nicht kennt.

40. **Der Zielpfad-Startwert der Oberfläche: Startargument vor gemerktem Pfad – erst nachgemessen, dann
    gefixt.** `restore_preferences` schrieb `settings.target` über `self.target`, deshalb war ein Ziel als
    Startargument **unwirksam**: Nachmessung mit zwei Starts (Argument `…\demos` gegen `…\muster`,
    Einstelldatei jeweils auf `demos`) zeigte beide Male Zielfeld, Einstelldatei und Bild-Hash identisch
    (`T:\TEMP\opencode\bild-zielvergleich.log`, Bild `927CC24BD28A09D0` in beiden Läufen). Nach dem Fix
    (Anwenden der Einstelldatei ohne Zielfeld-Überschreibung, `initial_target` in `crates\gui\src\app.rs`)
    gewinnt das Argument: Zielfeld `…\korpus-sbp\muster`, gespeicherter Pfad `…\muster`, eigener
    Bild-Hash `9991D0DEE643EF27` (`T:\TEMP\opencode\bild-zielvergleich-2.log`). Die C#-Fassung macht es
    ebenso (`InitialTarget(args, _settings)` in `Wpf\MainWindow.xaml.cs`: Argument, sonst gemerkter Pfad,
    sonst Spiel-Blueprint-Ordner). Gedeckt durch fünf Einzelprüfungen in `app.rs` (§4.15, §4.20 in
    `docs\testing.md`). **Merksatz:** Wer einen Fehler in der Oberfläche vermutet, vergleicht
    **Zielfeld + gespeicherte Einstelldatei + Bild-Hash** – nicht die Zeilenzahl (auf einem
    1024-×-768-Schirm sind ohnehin nur sechs Tabellenzeilen sichtbar, 4 Dateien und 316 Dateien sehen im
    Fenster gleich aus).

41. **Das Fenstericon: teilweises Alpha wird zur Maskenebene – gemalt wird deckend.** `egui::IconData`
    (winit 0.30.13, `platform_impl\windows\icon.rs` → `CreateIcon`) gewinnt aus den übergebenen RGBA-Pixeln
    die **Maskenebene** (ein Byte je Pixel). Mit den unveränderten Alpha-Werten der PNG-Vorlage erschien am
    Fenster ein **schwarzes Quadrat mit hellem Zeichen**: Nachmessung 32 × 32, **101 Farbtöne**, nur
    **411 von 1024** Pixeln nicht schwarz, häufigster Farbton `0,0,0` mit 613 Pixeln. Deshalb malt
    `tools\icon-aus-png.ps1` standardmäßig `-Alpha deckend` (durchsichtige Pixel über die Grundfarbe
    `21,26,33`, Alpha überall 255) und die Einzelprüfung `jedes_pixel_ist_undurchsichtig` in
    `crates\gui\src\icon.rs` hält das fest. Nachweisweg statt Bildschirmabgriff: `tools\icon-nachweis.ps1`
    über `WM_GETICON` → `GetIconInfo` → `DrawIconEx` (bei der Icon-Ebene dieses Rechners, 48 × 48 /
    24 × 24: 10 Prüfungen, 0 Fehler, 100 % der Pixel in Farbtonnähe; bei der Ebene der ersten Läufe,
    32 × 32 / 16 × 16: 7 Prüfungen, 0 Fehler, am großen Icon **87,9 %** wörtliche Farbton-Treffer gegen
    die Vorbildpalette). **Merksatz:** Windows liefert
    die Icon-Ebene in der gerade gültigen **Systemgröße** – gemessen 32 × 32 / 16 × 16 in den ersten Läufen,
    48 × 48 / 24 × 24 (`GetSystemMetrics(11)/(49)` = 48/24) in den späteren, bei unveränderter Datei. Ist die
    gemessene Kante nicht das Vorbildmaß, werden Farben beim Umrechnen gemischt: dort gilt das **Nähemaß**
    (ab 90 %) plus Hellanteil ab 10 % und hellster Pixelwert ab 150, nicht der wörtliche Farbtonvergleich –
    der wird nur bei unveränderter Kantenlänge verlangt. Gemessen bei 48 × 48: Rust 28 % wörtlich gegen 62 %
    der C#-Fassung mit eigenem 48-er `.ico`-Eintrag, beide 100 % in Farbtonnähe (§4.21 in `docs\testing.md`).

42. **Neu gelegte Dateien müssen LF tragen - `.gitattributes` blockiert sonst `git add`.**
    `.gitattributes` setzt `* text=auto eol=lf` (und `*.rs`/`*.ps1`/`*.md` explizit `eol=lf`). Ein Skript,
    das Quelltext erzeugt, darf deshalb nicht `Set-Content` (Windows-CRLF) benutzen: `tools\icon-aus-png.ps1`
    schrieb zunächst CRLF, `git add crates/gui/src/icon.rs` meldete
    `fatal: CRLF would be replaced by LF in crates/gui/src/icon.rs` und legte nichts ab. Jetzt schreibt das
    Skript mit `[IO.File]::WriteAllText` und LF. **Nachtrag, weil gemessen:** Zeilenenden sind Quelltext –
    dieselbe Icon-Konstante mit LF statt CRLF verschiebt die SHA256-Vorspanne der veröffentlichten
    Windows-Oberfläche (`B96F2BA2276E0AF0` → `C6877893C38DBF68`, Größe gleich 8 571 904 B); die
    Linux-Oberfläche bleibt unberührt, weil `icon.rs` nur unter Windows gebaut wird. Nach so einem Eingriff
    gehören Neuveröffentlichung (zwei Läufe, bytegleich), Fenstersuite und Icon-Nachweis gegen die
    veröffentlichte Datei dazu (§4.10, §4.21 in `docs\testing.md`).
43. **Hilfetext ist Prüftext: eine neue Flag-Zeile verschiebt die Suite-Zahlen.**
    `tools\cli-test.ps1` gibt (ohne `-Full`) nur Zeilen aus, die zu einer Wortliste passen. Historisch
    verglich `tools\parity-check.ps1` (nicht mehr im Repository) genau diese Zeilen Zeile für Zeile
    zwischen C# und Rust. Ein zusätzlicher Hilfetext für `--no-validate` ließ die CLI-Suite von 159 auf
    160 verglichene Zeilen anwachsen – die englische Formulierung enthielt das Filterwort „blob check".
    Behoben durch Umschreiben derselben Zeile („print the re-read result"), nicht durch eine Änderung
    der Suite. **Regel heute:** neue Optionen in `USAGE_DE`/`USAGE_EN` sofort in **beiden** Sprachen
    anlegen, einen cli-test-Fall ergänzen (Rust-eigene Fälle als `#[test]`) und die Hilfelänge
    nachmessen – `--version` / `-V` (Exit 0) hat die Hilfe auf **41 Zeilen** (Deutsch wie Englisch)
    und die CLI-Suite auf **29 Fälle / 32 Prüfungen** gehoben. Rust-eigene Schalter (`--bild`,
    Icon-Nachweis) bleiben aus den CLI-Suiten draußen (§2.3 in `docs\testing.md`).

44. **Dateiressourcen werden selbst geschrieben – bytegenau nach `rc.exe`, aber ohne `rc.exe`.**
    `crates\winres` legt Icon, Versionsblock und Ablaufplan als `.res` an und gibt sie dem Linker mit.
    Haltepunkte, die die 12 Einzelprüfungen festhalten: Dateikopf `00 00 00 00 · 20 00 FF 00 FF 00` +
    vier Nullen, Kennung eines Ressourcen-Typs = `(zahl << 16) | 0xFFFF`, Sprachzweige
    `040704b0` (Deutsch) und `040904b0` (Englisch), Typ 0 binär / 1 Text, **Padding immer vor** dem
    Wert (nie nach dem letzten Element), Textwerte zählen Zeichen inklusive Abschlussnull, binäre Werte
    Bytes. Manifest mit `asInvoker`, `supportedOS` und `longPathAware` – **bewusst ohne `dpiAware`**,
    weil die Oberfläche ihre Größe selbst merkt und Windows bei `dpiAware` die Fensterskalierung
    übernahm. Nachgemessen: `sbpupdowngrade.res` **41 124 B**, `sbpupdowngrade-gui.res` **41 164 B**;
    die CLI-Datei ist gegen ein mit `rc.exe` (SDK 10.0.26100) gelegtes Vorbild **bytegleich**
    (`cargo run -p sbpupdowngrade-winres --example res-vergleich -- …` → „Dateien bytegleich: true").
    In der fertigen EXE sitzt das als `.rsrc`-Abschnitt (CLI **41 384 B**, Oberfläche **41 424 B**,
    auf der Platte jeweils 41 472 B), der Datei-Eigenschaften-Dialog meldet **0.9.1.0** und die
    deutsche Beschreibung, und das Ablagesymbol kommt aus dem Icon (`ExtractAssociatedIcon` liefert
    hier 48 × 48). **Ressourcen ändern die Binary:** die Windows-Kommandozeile wuchs von 1 342 976 B
    auf 1 387 008 B, die Oberfläche von 8 577 024 B auf 8 620 544 B – die früheren Läufe meldeten
    1 400 320 B / 8 620 032 B, weil `flate2`-Merkmale und die `--target`-Angabe beim gemeinsamen Bau
    anders einigen (Größen der Veröffentlichung 0.9.1) – alle früheren Veröffentlichungs-Hashes sind
    damit hinfällig und müssen neu gemessen werden (§4.10 und §4.28 in `docs\testing.md`).

45. **Prüfskripte dürfen keinen Rechnerpfad voraussetzen.** Jeder Standardwert der Suiten folgt aus
    `$PSScriptRoot` (Projektordner = eine Ebene über `tools\`); `-Tool`, `-Blueprint`, `-Gui`, `-Cli`,
    `-Publish` usw. bleiben von außen überschreibbar. Grund: `tools\clone-test.ps1` fährt die Suiten in
    einem frischen Klon – standen dort absolute Pfade, fand der Klon die Testdatei nicht und der
    Gruppenlauf meldete 18 FAIL, ohne dass am Code etwas falsch war. Die beiden Suiten, die das
    C#-Projekt brauchten (`parity-check.ps1`, `gui-test.ps1`), sind deshalb aus dem Repository
    draußen: sie wären auf jedem anderen Rechner eine Fehlanzeige (Fallenpunkt 32).

## Test-Workflow (nach Änderungen)

```powershell
cd <projektordner>
cargo build --release                       # 1) Bau ohne Fehler
cargo build                                 #    Debug genauso
cargo test -p sbpupdowngrade-core -p sbpupdowngrade-cli   # 2) 65 Einzelprüfungen: 48 Kern + 6 Integration + 11 CLI
cargo test -p sbpupdowngrade-gui                          #    52 Einzelprüfungen der Oberfläche (rows 10, table 14, settings 10, app 5 Startpfad, strings 6, icon 4, bild 3)
cargo test -p sbpupdowngrade-winres                       #    12 Einzelprüfungen der Dateiressourcen (Icon-Leser, Längen, Manifest)
cargo clippy --workspace --all-targets      #    0 Meldungen (Kern, CLI, Oberfläche)

# 3) Rundlauf: nichts darf "hängen bleiben"
pwsh -NoProfile -File tools\roundtrip-test.ps1
#   erwartet: "Rundlauf-Test: alle Fälle OK" (5 Fälle), Exit 0
#   (-1/+1, -1/+1 --no-pipes und -3/+3: Body-Abweichungen 0/764919 = byte-identisch;
#    +2/-2 meldet bewusst "UNTERSCHIEDLICHE BODY-LAENGE" – Rohre wechseln Mk2→Mk1 und bleiben dort)

# 4) CLI inklusive Fehlerfälle, Sprachen, Fehlererklärungen
pwsh -NoProfile -File tools\cli-test.ps1
#   erwartet: "CLI-Test: alle Fälle OK" (29 Fälle / 32 Prüfungen), Exit 0

# 5) Stapelmodus
pwsh -NoProfile -File tools\batch-test.ps1
#   erwartet: "Stapel-Test: alle Fälle OK" (10 Szenarien / 29 Prüfungen), Exit 0

# 6) Gruppen (Extrahieren/Einspieln an einer Spielstand-Kopie)
pwsh -NoProfile -File tools\groups-test.ps1
#   erwartet: "Gruppen-Test: 68 Prüfungen, alle OK", Exit 0

# 7) Unabhängige Strukturprüfung der Ausgabe
pwsh -NoProfile -File tools\sbp-inspect.ps1 -Path 'T:\TEMP\opencode\sbpupdowngrade-cli\4x Mixer Mk6 [Mk6].sbp'
#   erwartet: consumedOk/headersOk/sizesOk/bodyEndOk = True, "ERGEBNIS: Struktur-Prüfung OK", Exit 0

# 8) Blob-Grammatik + Rohr-/Pumpenzählung
cargo run -p sbpupdowngrade-cli --release -- info "test\4x Mixer Mk6.sbp" --validate   # "Blob-Prüfung: 803/803 …"

# 9) Bei Format-/Body-Eingriffen: Body-Diff Original ↔ Ausgabe
pwsh -NoProfile -File tools\sbp-diff-body.ps1 -PathA 'test\4x Mixer Mk6.sbp' -PathB '<ausgabe>.sbp'
#   erwartet: "Alle Abweichungen sind Mk-Stufen-Ziffern: True"

# 10) Dateiressourcen (Icon, Version, Ablaufplan) – Bau und Gegenprobe
cargo build --release                                                 #    .res entsteht in target\release\build\sbpupdowngrade-cli\out\
cargo test -p sbpupdowngrade-winres                                   #    12 Einzelprüfungen, Exit 0
cargo run -p sbpupdowngrade-winres --example res-vergleich -- `
  'target\release\build\sbpupdowngrade-cli\out\sbpupdowngrade.res' '<rc.exe-Vorbild.res>'
#   erwartet: je Eintrag "identisch", am Ende "Dateien bytegleich: true" (Fallenpunkt 44; das
#   rc.exe-Vorbild liegt außerhalb des Repos, weil rc.exe hier bewusst nicht im Bau benutzt wird)

# 11) Windows-Rust gegen Linux-Rust (WSL), zwei Phasen
pwsh -NoProfile -File tools\crossos-check.ps1            # glibc-Fassung
pwsh -NoProfile -File tools\crossos-check.ps1 -LinuxBuild musl
#   erwartet: "Abweichungen: 0" und "Vergleich: Windows und Linux gleich"

# 12) Rust-Oberfläche (echtes Fenster über UI-Automation)
pwsh -NoProfile -File tools\gui-test-rs.ps1
#   erwartet: "Prüfungen: 192  Fehler: 0", Exit 0 (mit -Shot <pfad>: 194 – der Foto-Zweig zählt zwei
#   Prüfungen mehr; vorher laufende sbpupdowngrade-gui beenden, sonst kann cargo die EXE nicht
#   überschreiben und das Fenster blockiert den Build)
pwsh -NoProfile -File tools\icon-nachweis.ps1 -Gui target\release\sbpupdowngrade-gui.exe
#   erwartet: "Fehler: 0" und "ERGEBNIS: Icon-Nachweis: alle Prüfungen OK", Exit 0 (Fallenpunkt 41).
#   Die Zahl der Prüfungen hängt an der Windows-Icongröße: 7 bei Vorbildmaß (32 x 32 / 16 x 16),
#   10 wenn Windows auf 48 x 48 / 24 x 24 umrechnet (auf diesem Rechner derzeit so, §4.21).

# 13) Veröffentlichung (Windows + Linux + statisch, jeweils mit reiner Anwenderdoku + screenshots\ daneben)
pwsh -NoProfile -File tools\publish.ps1 -Check
#   und daraus das Release-Paket für GitHub:
pwsh -NoProfile -File tools\release-pack.ps1 -Out 'T:\TEMP\opencode\release'
#   erwartet: drei ZIPs mit Modus 755 für die Linux-Dateien, 644 für alles andere,
#   "ERGEBNIS: Release-Paketierung OK", Exit 0

# 14) Klon-Nachweis (nach Eingriffen an .gitattributes / .gitignore und bei neuen Dateien)
pwsh -NoProfile -File tools\clone-test.ps1 -Log T:\TEMP\opencode\clone-test-rs<lauf>.txt
#   erwartet: "ERGEBNIS: Klon-Nachweis OK", Exit 0   (Protokoll: docs\testing.md §9)

# 15) Doku-Frische
pwsh -NoProfile -File tools\docs-check.ps1
```

16. Doku **im selben Schritt** nachziehen (`status.md` `Stand:` + betroffener Artikel,
    Testprotokolle in `testing.md` durch die neuen Zahlen ersetzen), dann `tools\docs-check.ps1`.
     Nach der letzten Doku-Änderung `tools\publish.ps1 -Component cli,gui -Check` **erneut** fahren:
     `publish\` ist nicht versioniert, aber die Kopien der reinen Anwenderdoku daneben (`README.md`,
     `README.en.md` und die Bilder aus `screenshots\`) müssen inhaltsgleich mit dem Projektordner sein,
     und in keinem Zielordner darf ein `docs\`-Ordner stehen
     (`T:\TEMP\opencode\publish-endkontrolle.ps1` prüft das); an den fünf Binärdateien ändert so
     ein Lauf nichts (§4.10 und §4.22 in `docs\testing.md`). Nie zwei `publish.ps1` gleichzeitig.
17. Committen: `git add -A` + `git commit` (Branch `main`); `git status --short` muss danach leer
    sein, und **keine** generierte `… [MkN].sbp` darf auftauchen (`.gitignore` fängt sie ab,
    `tools\docs-check.ps1` meldet sie trotzdem). Nach Eingriffen an `.gitattributes` / `.gitignore`
    oder bei neuen versionierten Dateien den Klon-Nachweis `tools\clone-test.ps1` neu fahren
    (Protokoll §9 in `docs\testing.md`).
18. Spiel-Akzeptanz ist die einzige Ebene, die die Skripte **nicht** abdecken – sie ist **erledigt**:
    erzeugter Blueprint nach
    `%LOCALAPPDATA%\FactoryGame\Saved\SaveGames\blueprints\<SESSION>\` kopiert, Spiel neu geladen, und
    ein echter Spielstand mit `groups-apply` umgebaut und im Spiel neu geladen (Untergruppen gefüllt,
    Protokoll §4.27 in `docs\testing.md`). Jede neue Einspielung läuft deshalb wieder über die Suiten
    (`tools\groups-test.ps1`, Oberfläche `tools\gui-test-rs.ps1`), nicht über das Spiel; echte
    Spielstände bleiben dabei **unverändert** (geprüft wird an Kopien außerhalb des Repos), und der
    Blueprint-Korpus (`<SPIELKORPUS>`, 156 verschiedene Blueprints) dient weiterhin nur dem Gegenlesen.

## Umgebung

- Windows 11, Rust toolchain **rustc 1.100.1 / cargo 1.100.1**, Edition 2021; Kreuzbau über
  **zig 0.14.1** + `cargo-zigbuild`; Testläufer für Linux: **WSL Ubuntu**.
- Abhängigkeiten: Kern und Kommandozeile nur `flate2` (Backend `zlib-rs` 0.6.9); das Oberflächenpaket
  bringt egui/eframe/`egui_extras` 0.38 und `rfd` 0.18 mit (ebenfalls reines Rust, ohne C-Bibliotheken).
  Keine Laufzeit- oder Framework-Abhängigkeit der Ausgabe.
- C#-Ursprung (Vorbild, **nicht mehr auf diesem Rechner**): das frühere C#-Projekt
  `SatisfactoryBlueprints` (Release-Exe `Cli\bin\Release\net10.0\SbpUpDowngrade.exe`). Die letzten
  gemeinsamen Messungen stehen in `docs\testing.md` §2.1 und §4.12; die zwei Suiten, die das
  C#-Programm brauchten (`parity-check.ps1`, `gui-test.ps1`), liegen außerhalb des Repos.
- Rust-Ausgaben: `target\release\sbpupdowngrade.exe` + `target\release\sbpupdowngrade-gui.exe`,
  `target\x86_64-unknown-linux-gnu\release\sbpupdowngrade`,
  `target\x86_64-unknown-linux-musl\release\sbpupdowngrade`; Veröffentlichung
  `publish\windows\sbpupdowngrade.exe` (1 384 448 B) + `publish\windows\sbpupdowngrade-gui.exe`
  (8 618 496 B), `publish\linux\sbpupdowngrade` (1 287 928 B) + `publish\linux\sbpupdowngrade-gui`
  (13 223 688 B, Merkmal `wayland`), `publish\linux-static\sbpupdowngrade` (1 289 776 B, ohne
  Oberfläche – Fallenpunkt 35), jeweils mit der reinen Anwenderdoku (`README.md`, `README.en.md`)
  und den Bildern aus `screenshots\` daneben; ein `docs\` wird nicht mehr mitgelegt.
- Test-Blueprint `test\4x Mixer Mk6.sbp`: 49 618 B, `headerVersion 2`, `saveVersion 60`,
  `buildVersion 523335`, dims 6/6/6, Body 764 919 B (6 Chunks), 803 Objekte (355 Aktoren,
  448 Komponenten), 19 Bänder (2× Mk5, 17× Mk6), 11 Aufzüge Mk6, 71 Rohre Mk2 + 5 Rohre Mk2 ohne
  Anzeige, 2 Rohrpumpen Mk2, 19 Kostenposten (Summe 2422), 26 Rezepte, UE4 522 / UE5 1017,
  Engine 5.6.1, Changelist 2148006983, Branch `++FactoryGame+rel-main-1.2.6`.
  Nach `−1` (mit Rohren): Body **761 622** B, Datei 47 213 B, Kosten 1959.
- Die Spielstände liegen auf einer Netzfreigabe (`<SPIELSTAND-FREIGABE>`; SMB-Ausfall möglich →
  Verbindung trennen und neu verbinden).
- Blueprint-Korpus (nur zum **Lesen** und Kalibrieren, nicht zum Bearbeiten):
  `<SPIELKORPUS>` – 207 Dateien = 156 verschiedene Blueprints (`.sbp` + `.sbpcfg`),
  SaveVersion 46/52/60, kein Blueprint nur mit Rohren.
- Spielstand-Referenz für die Gruppenprüfungen (nur **lesen**; echter Spielstand wird nie patcht):
  eingefrorene Kopie `T:\TEMP\opencode\sfresearch\savtest\sample.sav` (17 311 102 B, UE5 1017,
  SaveVersion 60, 10 Gruppen / 26 Untergruppen / 147 Blueprints, unabhängiger Node-Parser
  `verify-save.cjs` daneben).
- **Echte Spielstände** der Spielinstallation (nur **lesen**, gearbeitet wird mit Kopien in
  `T:\TEMP\opencode\savreal\`): `<SPIELSTAND-FREIGABE>\FactoryGame\Saved\SaveGames`
  (`server\` die Stände, `blueprints\<SPIELSTANDNAME>\` 635 Dateien = 316 `.sbp` + 316 `.sbpcfg`). Eine
  `blueprint-groups.json` im Ordner ist nur eine **Behauptung**: gegen Ordner und Spielstand prüfen, was
  das Spiel wirklich enthält (§4.25 in `docs\testing.md`).
- Arbeits-/Testordner: `T:\TEMP\opencode\` (`sbpupdowngrade-test`, `sbpupdowngrade-cli`,
  `sbpupdowngrade-batch`, `sbpupdowngrade-groups`, Vergleichsgrundordner `parity-<HHmmss>` und
  `crossos-<HHmmss>`, `sfresearch\` für die Bogenlängen-Recherche, Kompressionsmessung
  `zprobe\`, Messskripte `probeNN.ps1`, Protokolle `*.txt` – Protokoll-Umleitung immer mit UTF-8 in
  beiden Shell-Ebenen, Fallenpunkt 21).
- Satisfactory ist auf diesem Rechner installiert (`%LOCALAPPDATA%\FactoryGame\Saved\SaveGames` mit
  echten Spielständen und Blueprint-Ordnern). Diese Dateien sind **nur lesend** zu benutzen: geprüft
  wird an Kopien außerhalb des Repos, die Abnahme im Spiel läuft über die Kopie eines echten Stands
  (`tools\groups-test.ps1 -Save <Kopie>`, Protokoll §4.25 und §4.27 in `docs\testing.md`).
- Referenzprojekte: das C#-Original (eigenes Repository; Dokustil: `AGENTS.md` + `docs\`),
  GreyHak `sat_sav_parse` (Format-Referenz).
- Git-Repo im Projektordner, Branch `main`, **öffentliches Remote**
  `https://github.com/GitHub-TC/SatisfactoryBlueprints` (Tag `v0.9.1`, Release mit den drei ZIP-Paketen
  und `SHA256SUMS-0.9.1.txt`; der ältere Tag `v0.9.0` bleibt als Stand vor der Gruppen-Korrektur).
  Die Entwicklungsgeschichte ist für die Veröffentlichung auf einen Anfangscommit verdichtet; die in
  `docs\status.md` genannten Commit-Hashes gehören zur privaten Vorgeschichte.
  `.gitignore`: `target/`, `publish/`, `*.log`; `.gitattributes`: LF für Text,
  `*.sbp`/`*.sbpcfg`/`*.sav`/`*.png` = `binary` (Fallenpunkt 30).

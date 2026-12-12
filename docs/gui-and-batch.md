# Stapelverarbeitung und Oberfläche

> **Doku-Regel:** Diese Datei ist IMMER aktuell zu halten. Veraltete/inakkurate Doku gilt als **Fehler**.
> Jede Änderung an `crates\core\src\batch.rs`, `crates\core\src\edit_pipeline.rs`,
> `crates\core\src\inspector.rs`, `crates\cli\src\main.rs`, `tools\publish.ps1` oder den Prüfskripten
> aktualisiert diese Datei im selben Schritt (Stand + betroffene Tabelle).

**Stand: 2026-12-12**

---

## 1. Ein Kern, zwei Frontends

Der Blueprint wird **immer gleich** bearbeitet – egal ob aus der Konsole oder aus einem Fenster. Deshalb:

```
crates\core\   sbpupdowngrade_core   (Rust-Bibliothek)   ← ganzes Formatwissen, hier wohnen alle Regeln
  ├── crates\cli\  sbpupdowngrade-cli  →  sbpupdowngrade(.exe)        (Konsole, Windows + Linux)
  └── crates\gui\  sbpupdowngrade-gui  →  sbpupdowngrade-gui(.exe)    (natives Fenster, egui, Windows + Linux)
```

Gebaut über den Cargo-Workspace (`cargo build --release`, Mitgliedschaften in `Cargo.toml`). Kein
Frontend **darf eigene Formatlogik haben**: es ruft nur den Kern an. Die C#-Frontends (`Cli\`, `Wpf\`)
liegen im C#-Referenzprojekt (eigenes Repository) und werden dort gepflegt.

| Kern-Modul | Aufgaben |
|---|---|
| `crates\core\src\inspector.rs` → `summarize(path)` | Zahlen für Anzeige: Kopf, Objekte, Bänder/Aufzüge/Rohre/Pumpen je Mark (`belt_count`, `lift_count`, `pipe_count`, `pump_count`, `belts_by_mark` …), Kosten-/Rezeptzahl, `max_mk` |
| `crates\core\src\edit_pipeline.rs` → `run` / `preview` | eine Datei: umstellen, benennen, `.sbpcfg` kopieren, Backup, Nachkontrolle; `EditOptions` (`in_place`, `output_path`, `validate`, `keep_cost`, `dry_run`, `convert_pipes`, `update_group_file`), `EditResult` (`wrote`, `skipped`, `output_path`, `backup_path`, `config_path`, `plan`, `warnings`, `renamed_pipe_strings`, `group_renamed`, `written_bytes`) |
| `crates\core\src\batch.rs` → `scan_target` / `scan` / `run` / `run_directory` | ein Verzeichnis: Blueprints finden, Ziele vorhersagen, Kollisionen blockieren, nacheinander durch `edit_pipeline` jagen, berichten |
| `crates\core\src\save_groups.rs` → `resolve_group_file` / `extract` / `sync` / `apply` / `list_rows` / `try_rename_entry` | Blueprint-Gruppierung: Gruppen-Datei absolut lesen/schreiben (auch die des höheren Ordners), neue Baupläne einsortieren, Spielstand einsetzen, Gruppenspalte füllen ([blueprint-groups.md](blueprint-groups.md)) |
| `crates\core\src\locale.rs` → `t(de, en)` | zweisprachige Meldungen (Deutsch/Englisch) für Kern und CLI; Sprache wird **bei jedem Aufruf** neu gelesen, nie gecacht; dazu die Zahlenschreibweise der Systemkultur (`fixed`, `compact`) |
| `crates\core\src\pipes.rs` / `crates\core\src\pipe_editor.rs` | Rohr-/Pumpen-Familien, Kostenvektoren, Umbenennungstabellen, Bogenlängen-Messung |

---

## 2. Stapelverarbeitung (Verzeichnis)

### 2.1 In der Kommandozeile

```powershell
sbpupdowngrade "T:\TEMP\opencode\sbpupdowngrade-batch\in" '+1'                 # ganze Baumstruktur
sbpupdowngrade "T:\TEMP\opencode\sbpupdowngrade-batch\in" '+1' --no-recursive  # nur oberste Ebene
sbpupdowngrade "T:\TEMP\opencode\sbpupdowngrade-batch\in" '+1' --dry-run       # nichts geschrieben, nur Plan
sbpupdowngrade "T:\TEMP\opencode\sbpupdowngrade-batch\in" '+1' --no-overwrite  # vorhandene Ziele in Ruhe lassen
sbpupdowngrade "T:\TEMP\opencode\sbpupdowngrade-batch\in" '-1' --no-pipes      # Leitungen/Pumpen auslassen
sbpupdowngrade "T:\TEMP\opencode\sbpupdowngrade-batch\in" 'info'               # Verzeichnis + Anzahl Blueprints
sbpupdowngrade "T:\TEMP\opencode\sbpupdowngrade-batch\in" '+1' --lang en       # Ausgabe englisch
sbpupdowngrade "T:\TEMP\opencode\sbpupdowngrade-batch\in" '+1' --report bericht.txt  # Bericht zusätzlich als Datei
```

Der Pfad ist ein Verzeichnis, wenn er keine `.sbp`-Datei ist – dieselbe Delta-Syntax wie bei einer
Einzeldatei. `-o` ist im Verzeichnismodus **verboten** (sonst landeten alle Blueprints in derselben Datei).
Der Exit-Code ist 2, wenn **irgendein** Blueprint fehlschlägt; gute Dateien sind dann trotzdem geschrieben.
Nebenbei benennt jede Umwandlung den Eintrag der Gruppen-Datei um (`X` → `X [MkN]`): Die Datei wird
absolut gesucht – im Zielordner oder, wenn dort keine liegt, in einem darüberliegenden Ordner –, und ein
fehlender Eintrag wird in der Sammelgruppe `Neu` neu einsortiert statt übergangen
([blueprint-groups.md](blueprint-groups.md) §2, §7). Bei der Einzeldatei abschaltbar mit `--no-groups`;
im Stapel wird die Gruppen-Datei **immer** gepflegt (die C#-Fassung reicht `--no-groups` nicht an den
Stapel weiter – der Port hält sich genau daran, `run_batch` in `crates\cli\src\main.rs`).

### 2.2 Finden und Zuordnen

`batch::find_blueprints` nimmt `.sbp`, aber **keine** `.sbpcfg`, keine `*.sbp.bak` (Backup aus
`--in-place`) und keine versteckten Dateien. `--no-recursive` entspricht `recursive = false` in
`BatchOptions`.

Vor dem ersten Schreiben sagt `batch::scan_target` je Datei die Zielstufe voraus
(`BlueprintSummary::clamp_target(delta)`, begrenzt wie im Editor; ohne Lesbarkeit `belts::clamp_mark(max_mk
+ delta)`) und damit den Zielnamen `… [MkN].sbp`. `max_mk` zählt dabei Bänder, Aufzüge **und**
Rohre/Pumpen zusammen; die Obergrenze ist Mk6, wenn Bänder oder Aufzüge vorhanden sind,
sonst Mk2. Daraus gebaut wird eine Liste `BatchItem { path, planned_delta, summary, blocked_by, status,
action_text() }`.

### 2.3 Kollisionsregeln (`block_collisions`) — der Kern des Stapelmodus

Der Name eines Ergebnisses hängt von seinem **Inhalt** ab, nicht vom Eingabenamen. Deshalb muss vor
dem Laufen geprüft werden, ob sich Ergebnisse gegenseitig überschreiben würden:

| Fall | Entscheidung |
|---|---|
| Zielname = **eigener** Eingabename (`X.sbp` → `X [Mk3].sbp` und `X [Mk3].sbp` ist selbst eine Eingabe) | übersprungen – sonst wird gerade die eigene Quelle überschrieben |
| Zielname = Eingabename **eines anderen** Blueprints | übersprungen – fremde Quelle bleibt heil |
| Zwei Eingaben erzeugen **denselben** Zielnamen | beide übersprungen (keine Reihenfolge-Ratelei) |
| Ziel existiert bereits (nicht als Eingabe) | CLI `--no-overwrite` → übersprungen; sonst reguläre Überschreib-Regel von `edit_pipeline` (Backup nur bei `--in-place`) |

`edit_pipeline::run` prüft dieselbe „Ziel ist eine Eingabedatei“-Regel zusätzlich mit
`is_same_file` (absolutisieren, Groß-/Kleinschreibung, `.`/`..`, Symlink-Auflösung über
`fs::canonicalize`) — die Kette CLI → Pipeline → Datei ist also doppelt gesichert.

### 2.4 Fortschritt und Abbruch

`batch::run(items, options)` arbeitet **seriell** (nicht parallel: gleichnamige Nebeneffekte auf
`.sbpcfg`/Up-Datei sollen deterministisch bleiben) und meldet je Datei den aktualisierten `BatchItem`.
Ein Fehler in einer Datei wird als `item.error` (plus `item.error_detail` = Erklärung) abgelegt,
**bricht den Stapel nicht ab**, und die Datei bleibt unbearbeitet. Abbruch gibt es nur für die
Oberfläche: die Varianten `batch::scan_target_with(…, Progress)` und
`batch::run_with(…, Progress, Cancel)` nehmen einen Fortschritts- und einen Abbruchhaken
(`FnMut(&BatchItem)` / `Fn() -> bool`) an; die reinen `scan_target` / `scan` / `run` /
`run_directory` sind Delegationen ohne Haken, damit die Kommandozeilenausgabe byte-gleich bleibt.

Der Bericht (`BatchReport::text()`, in der CLI ausdruckbar) enthält eine Kopfzeile
(`Dateien: N (X geschrieben, Y übersprungen, Z Fehler)`), je Datei eine Zeile
(`Status Dateiname [Aktion]`), darunter `Ursache:`-Zeilen bei Fehlern, `Warnung:`-Zeilen und – bei
Schreibläufen, deren Bilanz im Bericht verlangt wird (`--validate`, `--verbose` oder `--report`) oder bei
denen die Gegenprobe etwas fand – die Blob-Gegenlesebilanz je Datei, und am Ende die Sammelzeile
(`Geschrieben: N Bytes, M .sbpcfg kopiert, K Warnungen`). Die CLI (`run_batch` in
`crates\cli\src\main.rs`) druckt nach dem Einlesen die Fundliste (Kenndaten + Aktionsname je Datei),
nach dem Lauf je Datei Status, Warnungen und Fehler, und hängt ihre eigene Zeile an:

```
Stapel: 3 Blueprints, 3 geschrieben, 0 übersprungen, 0 Fehler, 1 Warnungen
```

Mit `--report <datei>` gibt die CLI denselben Bericht zusätzlich als Datei aus
(`write_report_file`): UTF-8 **ohne BOM**, Zeilenumbruch `\n`, fehlende Berichtordner werden angelegt,
und nach dem Stapel steht `Bericht geschrieben: <pfad>` auf dem Bildschirm. Die Option gehört nur zu
`<verzeichnis> <Delta>` – bei `info`, einer einzelnen Datei oder einem Gruppenbefehl lehnt sie mit
Exit 2 ab. Nachgemessen in [testing.md](testing.md) §4.16.

---

## 3. Die Oberfläche: C#-WPF-Fassung (Vorbild der Rust-Oberfläche)

**Stand der Dinge:** Die Rust-Oberfläche ist gebaut und geprüft – Crate `crates\gui\`, egui-Fenster,
dasselbe Kernwissen, eigene Suite `tools\gui-test-rs.ps1` (§3.2 und §5). Was sie können muss, ist an der
**C#-WPF-Fassung** gemessen: ihr letzter Prüflauf (`gui-test.ps1`, **119/119** über UI-Automation,
Protokoll §4.12 in [testing.md](testing.md)) ist die Grundlage dieser Anforderungen. Die C#-Fassung
liegt auf diesem Rechner nicht mehr, ihr Prüfskript ist außerhalb des Repos. Die Abschnitte §3 und §3.1
beschreiben deshalb diese **C#-Fassung** – als Funktionsliste, §3.2 die Rust-Umsetzung darauf.

Dunkles Theme (Anthrazit + Türkis), ein Fenster, drei Bereiche. Bildschirmfotos:
[SbpUpDowngrade-gui.png](SbpUpDowngrade-gui.png) – alle Dateien angehakt, bereit zum Verarbeiten;
[SbpUpDowngrade-gui-auswahl.png](SbpUpDowngrade-gui-auswahl.png) – eine Datei abgehakt, der Kopf-Häkchen
leer, die Statuszeile sagt „2 von 3 Dateien ausgewählt“. Beide Fotos stammten aus einem Lauf von
`gui-test.ps1 -Screenshot docs\SbpUpDowngrade-gui.png -ScreenshotSelection docs\SbpUpDowngrade-gui-auswahl.png`.
Sie zeigen die **C#-Oberfläche** und bleiben das Vorbild, das `crates\gui\` nachbaut; ein Bild der
**Rust**-Oberfläche liefert deren eigener Abgriff `--bild <pfad>` (§3.3).

```
┌──────────────────────────────────────────────────────────────────────────────┐
│ SbpUpDowngrade                            [🇩🇪 DE] [Ordner öffnen] [Protokoll│
│ ┌ Ziel ────────────────────────────────────────────────────────────────────┐ │
│ │ Ziel      [______________________________] [Ordner …] [Datei …] [Einlesen]│ │
│ │ Gruppen   [______Spielstand (leer=neuester)______] [Gruppen holen]        │ │
│ │           [Gruppen einsetzen] [x] Gruppen aktualisieren  Gruppen 10 …    │ │
│ └───────────────────────────────────────────────────────────────────────────┘ │
│ ┌ Einstellung ──────────────────────────────────────────────────────────────┐  │
│ │ Richtung (o) höher (+) ( ) tiefer (−)   Stufen (o)1 … ( )6  [Verarbeiten] │  │
│ │ [x] Kosten anpassen     [x] Rohre + Pumpen                    [Abbrechen] │  │
│ │ [ ] Testlauf            [ ] Originale überschreiben (.bak)                │  │
│ │ [x] Unterordner         [x] Ergebnisse überschreiben                      │  │
│ │ [ ] Objekte gegenlesen       (zwei feste Checkbox-Spalten, rastert nicht) │  │
│ └───────────────────────────────────────────────────────────────────────────┘  │
│ [Filter löschen] [Breiten zurücksetzen]   6 von 6 Zeilen sichtbar               │
│ ├─ Ergebnistabelle ────────────────────────────────────┬─ Warnungen ─────────┤
│ │☑ Auswahl│ Datei▾ │ Gruppe▾ │ Bänder ▾│ Aufzüge▾│ …  │ (Liste je Datei)    │
│ │         │[filter]│[filter] │[filter] │[filter] │ …  │                       │
│ │ ☑       │ A.sbp  │Zug / Ba…│Mk5 2,…  │Mk6 11   │ …  │                       │
│ └──────────────────────────────────────────────────────┴─────────────────────┘  │
│ ───────────  bereit · 3 von 3 Dateien ausgewählt  ───────────────────────────   │
│ ┌ Protokoll ──────────────────────────────────────────────────────────────────┐  │
│ │ 3 Blueprints gelesen aus …\demos   Gruppen 10  Blueprints 147 → …json       │  │
│ └─────────────────────────────────────────────────────────────────────────────┘  │
└──────────────────────────────────────────────────────────────────────────────────┘
```

| Feld | Verhalten |
|---|---|
| Startpfad | Argument 1 beim Start, sonst `%LOCALAPPDATA%\FactoryGame\Saved\SaveGames\blueprints` (falls vorhanden), sonst der gemerkte Pfad aus der Einstellungen-Datei |
| 🇩🇪/🇬🇧 Flaggenknopf (oben rechts) | schaltet die **ganze Oberfläche** zwischen Deutsch und Englisch um: Beschriftungen kommen aus `Wpf\Strings.de.xaml` / `Wpf\Strings.en.xaml` (ResourceDictionary, zur Laufzeit getauscht durch `Wpf\UiLanguage.Apply`), die Tabelle wird danach neu eingelesen, damit auch Kern-Meldungen (Status, Warnungen, Spaltentitel via `FindResource`) in der neuen Sprache dastehen. `--lang de\|en` als Startargument überschreibt die gespeicherte Sprache für diesen Lauf. Schlüssel der Auswahlspalte: `ColSelect` (Titel), `ColSelectTooltip` (Kopf-Häkchen), `RowSelectTooltip` (Zeilen-Häkchen) |
| Tabelle | eine Zeile je Blueprint: Kenndaten aus `BlueprintInspector` (Bänder, Aufzüge, **Rohre, Pumpen** je Mark), „Aktion“ = Zielname bzw. Überspring-Grund, Status einfärbig (`geschrieben` grün, `Testlauf`/`ohne Änderungen` türkis, `übersprungen` orange, `Fehler` rot); der lange Statustext steckt als Tooltip in der Spalte |
| Datei-Auswahl (Häkchen) | erste Spalte `ColSelectColumn` (CheckBox, gebunden an `BlueprintRow.IsSelected`, voreingestellt **an**): verarbeitet **nur angehakte** Blueprints. Der Spaltentitel ist selbst ein Häkchen (`SelectAllCheckBox`, aus `ColSelectHeader` im Code-Backend gebaut, `IsThreeState = false`): anhaken = alle Zeilen an, abhaken = alle ab. Der Kopf ist angehakt, wenn **jede sichtbare** Zeile angehakt ist – bei Teilauswahl ist er leer. Bewusst sichtbasiert und bei jeder Filteränderung (auch bei **Filter löschen**) neu abgeglichen (`SyncSelectAllHeader` in `OnFilterPropertyChanged` / `OnClearFilters`): bei aktivem Spaltenfilter entscheidet die Filteransicht, ausgeblendete Zeilen behalten ihr Häkchen und die Statuszeile zählt sie mit (`N von M Dateien ausgewählt`, `Start: … 2 von 3 Blueprints`). Der Klick auf ein Zeilen-Häkchen wird über `PreviewMouseLeftButtonDown` (`OnRowSelectClick`, setzt `e.Handled = true`) sofort ausgewertet: die schreibgeschützte DataGrid-Zelle schluckt sonst den ersten Klick und zieht die Selektion wieder zurück. Abgewählte Dateien bleiben auf der Scheibe unberührt und werden im Protokoll gezählt (`Start: +1 Stufen, 2 von 3 Blueprints`). Das Häkchen überlebt das Neueinlesen (Sprachwechsel, Umwandlung) durch eine Merkliste nach Pfad (`_selectionMemory`): sie entscheidet **innerhalb der Sitzung** auch nach dem **Bauplanstamm** (`StemOf`: Name ohne den bei Umwandlungen angehängten „ [MkN]“-Zusatz), deshalb bleibt ein abgewählter Bauplan abgewählt, wenn er gerade zur Datei `X [Mk6].sbp` umgebaut wurde und unter diesem Namen neu eingelesen wird. Über Starts hinweg gilt dagegen wörtlich, was abgewählt war: die Dateinamen der abgewählten Zeilen werden **je Zielordner** in der Einstellungen-Datei gemerkt (`_rememberedDeselections`, `Deselected` in `gui-settings.json`) und beim nächsten Einlesen desselben Ziels genau wieder abgewählt (`wasOffFromBefore` prüft nur den vollen Namen – eine umbenannte Kopie, die nie abgewählt war, bleibt angehakt). Die Statuszeile nennt die Zahl: `bereit · N von M Dateien ausgewählt`; Bild dazu `SbpUpDowngrade-gui-auswahl.png`. **Verarbeitet wird nur, was angehakt ist** – maßgeblich ist die Protokollzeile `Start: ±N Stufen, X von Y Blueprints`; die Zahl „N abgewählt“ im Warnpanel und die Spalte „Aktion“ dagegen stellen immer **alle eingelesenen Zeilen** dar (auch ausgeblendete), das ist Anzeige, keine Auswahl |
| Spaltenfilter | jede Spalte (außer Auswahl) hat im Spaltentitel ein eigenes Filterfeld (`FilterBox<Key>`, Viewmodel `Wpf\ColumnFilter.cs`): Textfilter („enthält“, case-insensitive) oder Zahlenfilter mit Operatoren `>=``≤` `>` `<` `=` `!=` (`==`, `≥`, `≤` ebenfalls), ein nackter Zahlenwert meint **genau** diesen Wert; die Größe akzeptiert Einheiten `B/KB/MB/GB` (`>=48KB`). Nicht-numerischer Text in einer Zahlenspalte filtert enthält. Die Werkzeugleiste über der Tabelle: **Filter löschen**, **Breiten zurücksetzen** und die Zusammenfassung `N von M Zeilen sichtbar` (`FilterSummary`) |
| Spaltenbreiten | `CanUserResizeColumns="True"` – am Spaltentitel ziehen; jede Breite wird nach 400 ms Ruhe in der Einstellungen-Datei gemerkt (`ColumnWidth` mit `Kind = stern\|pixel\|auto`) und beim nächsten Start wieder angelegt. Gezogene Spalten stehen danach als `pixel` da und behalten ihre Breite; **Breiten zurücksetzen** stellt die Standardmaße wieder her – in der Datei stehen dann wieder die Stern-Faktoren der Tabelle, nicht etwa eine leere Liste. Sterne (`1.3*`) wachsen weiter mit dem Fenster, gezogene Pixel nicht; `CanUserReorderColumns` ist aus (Filterfelder bleiben den Spalten fest zugeordnet) |
| Gruppen-Zeile | im Zielkasten: **Spielstand-Feld** (leer = neuester Spielstand, Suchordnung wie `--save`), **Gruppen holen** (holt die Spielstand-Gruppen und gleicht sofort ab: fehlende Baupläne landen in `Neu`, Protokoll meldet es) / **Gruppen einsetzen** (Rückfrage + `.bak`-Sicherung) und Häkchen **Gruppen aktualisieren** (`UpdateGroupFile`, Standard an), Hinweisleile `Gruppen 10  Blueprints 147` – alles Weitere in [blueprint-groups.md](blueprint-groups.md) |
| Gruppe-Spalte | `Gruppe / Untergruppe` aus `blueprint-groups.json` (`SaveGroups.GroupIndex`); nach einer Umwandlung ohne Gruppen-Datei zeigt sie den Ausgabedateinamen. Eigene Sortierung und eigener Filter wie jede andere Spalte |
| Warnungen | Liste aller Warnungen je Datei (z. B. `Warnung: Desc_FicsiteMesh: 156 nach Geometrie erwartet, im Header stehen nur 147 – 147 verschoben.`) |
| Fehlererklärung | jeder `Fehler`-Eintrag nennt im Tooltip und im Protokoll eine zusätzliche Zeile `Ursache:` / `Cause:` mit der Begründung des Fehlers (Parser-Fehler: erwartetes Feld, Position, Hinweis) – dieselbe Erklärung, die die CLI mit `WriteExplanation` druckt |
| Rohre + Pumpen | `PipeBox` (Standard an) = `ConvertPipes`; aus → Leitungen und Pumpen bleiben in Klasse, Kosten und Stufe unberührt (Entsprechung CLI `--no-pipes`) |
| Einstellungen-Datei | `%APPDATA%\SbpUpDowngrade\gui-settings.json`: Sprache, Richtung + Stufen, alle Ankreuzfelder, Zielpfad, Spielstand-Feld, Tabellenfilter, gezogene Spaltenbreiten, Fensterlage und die abgewählten Dateien **je Zielordner** – bei jeder Änderung geschrieben, beim nächsten Start automatisch geladen (§6) |
| Protokoll | `BatchReport.Text` + Zeitstempel; button **Protokoll speichern** schreibt UTF-8 |
| Testlauf | `DryRun` → `EditPipeline.Preview`, es wird **nichts** geschrieben |
| Originale überschreiben | `InPlace` → `.sbp` wird ersetzt, Sicherung `.sbp.bak` daneben |
| Unterordner | `Recursive` (an/aus) |
| Ergebnisse überschreiben | aus = `--no-overwrite`-Verhalten |
| Stufen 1…6 + Richtung | Menge der Stufen (1…6) mit Vorzeichen aus `höher (+)` / `tiefer (−)` → Delta; Stufen werden an Mk1/Mk6 begrenzt wie in der CLI; Rohre haben Mk2 als Obergrenze – aufwärts bleiben sie bei Mk2, abwärts wechseln sie auf Mk1. Für eine Stufengrenze gibt es in beiden Fassungen keine Warnung – nachgesehen in `BeltCatalog.ClampMark` (C#) und `belts::clamp_mark` (Rust): beide geben nichts aus, gemeldete Warnungen betreffen die Header-Kosten |
| Fortschritt | `IProgress<BatchItem>` über `Dispatcher.BeginInvoke` in die Tabelle, `Cancel` bricht per `CancellationToken` ab |
| Laufen | `Task.Run(BatchEngine.Run)` über die **angehakten** Zeilen (`SelectedItems`), UI-Faden bleibt bedienbar; `DispatcherUnhandledException` fängt alles Unvorhergesehene in einen Dialog |
| Icon | EXE- und Fenstericon aus `assets\SbpUpDowngrade.ico` (PNG-Ebenen 16…256 px), zusätzlich `assets\SbpUpDowngrade.png` als Fenster-Ressource |

Die Oberfläche **startet beim Öffnen einen Scan** (nur Lesen) und hakt alle gefundenen Blueprints an –
außer die, die für diesen Zielordner abgewählt gemerkt sind; `Verarbeiten` führt den Stapel nur über die
angehakten Dateien aus. Beim Schließen – und früher, bei jeder Änderung – werden **alle** Eingaben in die
Einstellungen-Datei geschrieben; der nächste Start beginnt mit denselben Werten. Ein `--lang` beim Start
überschreibt nur für diesen Lauf die gespeicherte Sprache – beim Schließen wird die dann aktuelle Sprache
trotzdem gespeichert.

### 3.1 Alles bleibt gespeichert (Einstellungen-Datei)

`GuiSettings` (`Wpf\UiLanguage.cs`) schreibt `%APPDATA%\SbpUpDowngrade\gui-settings.json` – PascalCase,
UTF-8 – bei jeder Änderung und beim Schließen:

| Gemerkt | Feld in der JSON |
|---|---|
| Sprache | `Language` (`de`/`en`) |
| Richtung + Stufen | `Downgrade` (bool), `Stages` (1…6) |
| Alle Ankreuzfelder | `KeepCost`, `ConvertPipes`, `DryRun`, `InPlace`, `Validate`, `Recursive`, `Overwrite`, `UpdateGroups` |
| Zielpfad + Spielstand-Feld | `Target`, `SavePath` (nach Gruppenaktionen: der tatsächlich benutzte, aufgelöste Pfad) |
| Tabellenfilter je Spalte | `ColumnFilters` (`Datei`, `Gruppe`, … → Filtertext) |
| Gezogene Spaltenbreiten | `ColumnWidths` (`{ "File": { "Kind": "stern", "Value": 1.3 }, "Size": { "Kind": "pixel", "Value": 70 }, … }`; `Kind`: `stern` / `pixel` / `auto`) |
| Fenstergröße und -lage | `WindowLeft/Top/Width/Height` (beim nächsten Start in den sichtbaren Bildschirm zurückgeholt) |
| Abgewählte Dateien | `Deselected` (je Zielpfad die Liste der Dateinamen ohne `.sbp`; beim Einlesen desselben Ziels wieder abgewählt) |

Die Sortierreihenfolge der Tabelle wird bewusst **nicht** gemerkt; die Tabelle ist nach dem Einlesen
in Dateiordnung sortiert. Die Datei ist nur eine Vorbelegung – Kernlogik leitet daraus nichts ab.
**Ein Ziel als Startargument hat den Vorrang** vor dem gemerkten Zielpfad (ohne Argument gilt der
gemerkte Pfad, ohne gemerkten Pfad der Blueprint-Ordner von Satisfactory): nachgemessen mit zwei
Zielordnern (`T:\TEMP\opencode\bild-zielvergleich.ps1`, Protokolle `bild-zielvergleich.log` und
`bild-zielvergleich-2.log`) – bei gesetztem Argument stehen argumentierter Pfad im Zielfeld *und* in
der Einstelldatei, ohne Argument der gemerkte. Genau so entscheidet die C#-Fassung
(`MainWindow.InitialTarget` in `Wpf\MainWindow.xaml.cs`).
Kaputte JSON werden stillschweigend ignoriert (Standardwerte). Die Gruppen-Datei
(`blueprint-groups.json`) ist davon unabhängig: sie liegt im **obersten** Blueprint-Ordner und wird
absolut gesucht – Unterordner teilen sich diese eine Datei ([blueprint-groups.md](blueprint-groups.md) §2).

### 3.2 Die Rust-Oberfläche: Crate `crates\gui\` (egui/eframe)

Die Rust-Oberfläche ist gebaut und geprüft: ein Crate `crates\gui\`, Binary **`sbpupdowngrade-gui`**,
dieselbe Oberfläche auf Windows und Linux, **ohne eigenes Formatwissen** – sie ruft nur
`inspector` / `batch` / `edit_pipeline` / `save_groups` / `locale` des Kerns an. Sie ist der
Gegenentwurf zu §3: gleiche Bereiche, gleiche Begriffe, gleiche Merkwörter, geprüft mit derselben
UI-Automation-Suite (`tools\gui-test-rs.ps1`, §5).

```
crates\gui\src\main.rs        61   Fenster bauen (Größe/Lage aus der Einstelldatei, Startkette mit
                                    `--lang` / `--bild` an `App::new`, `mod icon;` und
                                    `viewport.with_icon(...)` für das Fenstericon)
crates\gui\src\app.rs       2445   das Fenster: Ziel-, Gruppen- und Einstellungsfeld, Tabelle, Protokoll,
                                   Fadenarbeit, Rückfragen, Merken (Einstellungen, Abwahlen, Breiten)
                                   · 5 Einzelprüfungen am Startpfad (`initial_target`, `initial_bild`)
crates\gui\src\rows.rs       441   Zeilenbild (`ItemView`) aus `BatchItem`: Zelltexte, Statusfarbe,
                                   Gruppenzelle, Größenangabe · 10 Einzelprüfungen
crates\gui\src\table.rs      501   Zwölf Spaltenvorgaben, Filterauswertung (Text/Zahl mit Einheiten),
                                   Breitenplanung · 14 Einzelprüfungen
crates\gui\src\settings.rs   630   Einstelldatei lesen und schreiben (ohne Fremd-JSON, über `core::json`,
                                   Lesen in `Settings::from_text()`) · 10 Einzelprüfungen
crates\gui\src\strings.rs    346   alle Beschriftungen und Meldungen Deutsch/Englisch (ein `text!`-Raster,
                                   dazu die Prüftabelle `TEXTS` und das Prüfsprachschloss) · 6 Einzelprüfungen
crates\gui\src\theme.rs      125   dunkles Theme (Anthrazit + Türkis) wie `App.xaml` der C#-Fassung, dazu
                                    Raummaße und Textgrößen (`apply`: `item_spacing`, `button_padding`,
                                    `interact_size`, Textstile Small/Body/Button/Monospace)
crates\gui\src\bild.rs       117   Bildnachweis: egui-Abgriff der eigenen Bildphase als 24-Bit-BMP
                                   (`write_bmp` / `bmp_bytes`, kein Fremdabhang) · 3 Einzelprüfungen
crates\gui\src\icon.rs        75   Fenstericon als Pixelkonstante (`ICON_SEITE` 32, `ICON_RGBA` 1024
                                   Pixel, 4096 B), gelegt von `tools\icon-aus-png.ps1` · 4 Einzelprüfungen
```

| Punkt | Rust-Fassung |
|---|---|
| Werkzeuge | `eframe` 0.38 + `egui` / `egui_extras` 0.38, `default-features = false` mit `accesskit`, `clipboard`, `default_fonts`, `glow`, `system_fonts`, `x11`: **kein** wgpu, **kein** Wayland, keine C-Bibliothek (Kreuzbauten für Linux bleiben einfach); `wayland` ist als Merkmal zuschaltbar (§4); `rfd` 0.18 für die nativen Dateiauswahlfenster (Windows COM, Linux XDG-Portal) |
| Theme | wie `App.xaml` dunkel erzwungen (`set_theme` + eigene Visuals für dunkel *und* hell), Türkis als Akzent (`crates\gui\src\theme.rs`) |
| Fadenarbeit | `Einlesen`, `Verarbeiten` und die beiden Gruppenaktionen laufen in einem Hintergrundfaden; der Faden schickt fertige Zeilenbilder (`Msg::Row`) über einen Kanal und meldet sich mit `request_repaint`. Fortschritt und Abbruch nutzen die Kern-Haken `batch::scan_target_with(…, Progress)` und `batch::run_with(…, Progress, Cancel)` (`Arc<AtomicBool>`); die reinen `scan_target` / `run` bleiben Delegationen, damit die CLI-Ausgabe byte-gleich bleibt |
| Abbruch | Knopf **Abbrechen** (`CancelButton`) – die C#-Fassung hat ihn, die Kommandozeile nicht |
| Kopf-Häkchen | gilt für die **sichtbaren** Zeilen und kennt nur An und Aus (`all_selected`), bei Teilauswahl leer – wie `SelectAllCheckBox` mit `IsThreeState = false` in der C#-Fassung |
| Breite ziehen | gezogene Spaltenbreite wird gemerkt, **nur** die gezogene: gemerkt ist, was sich von Bildphase zu Bildphase ändert, obwohl der Tabellenraum gleich breit blieb (`remember_widths`, Schwelle `RESIZE_STEP`); alles andere folgt weiter dem Fenster (Dateispalte = Rest, Sternspalten nach Verhältnis). **Breiten zurücksetzen** löscht die gemerkten Breiten vollständig – die Datei steht dann wieder ohne Breiten da, und die Tabelle plant von Grund auf neu |
| Rückfrage „Gruppen einsetzen“ | kein eigener Dialog, sondern ein Feld im Hauptfenster (`egui`-Modal über eine `Id`), Knöpfe **Ja** / **Nein** |
| Merken beim Schließen | `eframe::App::on_exit` (eframe ruft `App::save` ohne das `persistence`-Merkmal nie); davor schon bei jeder Änderung, gebündelt nach 400 ms Ruhe |
| Einstelldatei | Windows `%APPDATA%\SbpUpDowngrade\gui-settings.json`, Linux `$XDG_CONFIG_HOME` (sonst `~/.config`)/`SbpUpDowngrade\gui-settings.json`; **camelCase**-Schlüssel (`language`, `convertPipes`, `keepCost`, `updateGroups`, `dryRun`, `inPlace`, `validate`, `overwrite`, `downgrade`, `stages`, `target`, `savePath`, `windowWidth/Height/Left/Top`, `columnFilters`, `columnWidths`, `deselected`) – dieselben Schlüssel wie die C#-Fassung, deshalb liest die Rust-Oberfläche eine von C# geschriebene Datei und umgekehrt; Breiten als `{"kind":"pixel","value":N}` |
| Startpfad | `initial_target` in `app.rs`: **Startargument** → sonst gemerkter Zielpfad → sonst Satisfactory-Blueprint-Ordner (Windows) bzw. leer (Linux). Die Einstelldatei überbügelt das Startargument nicht; fünf Einzelprüfungen in `app.rs` halten diese Reihenfolge fest (`startargument_hat_vorrang`, `ohne_argument_gilt_der_gemerkte_pfad`, `unvorhandener_argument_weicht_zurueck`, `sprache_und_bild_sind_kein_ziel`, `bildpfad_aus_beiden_schreibweisen`) |
| UI-Automation | `accesskit` gibt jedem Bedienelement einen Namen, und **dieser Name ist der Schlüssel der Prüfung** (die sichtbare Beschriftung wechselt mit der Sprache): `TargetBox`, `ScanButton`, `SavePathBox`, `GroupsExtractButton`, `GroupsApplyButton`, `GroupsHint`, `PipeBox`, `RunButton`, `CancelButton`, `LogBox`, `StatusText`, `ClearFiltersButton`, `ResetWidthsButton`, `LanguageButton`, `SelectAllCheckBox`, `FileSelectCheckBox`, `FilterBox<Date>` (`FilterBoxFile`, `FilterBoxGroup`, …) |
| Tabellenzeilen | `egui_extras`-Tabelle, nicht virtualisiert – jede gezeigte Zeile ist ein eigenes Bedienelement (Zeilen zählen über das Häkchen `FileSelectCheckBox`, ausgeblendete Zeilen werden gar nicht gezeichnet) |
| Ordner öffnen | `explorer.exe` (Windows) / `xdg-open` (Linux) |
| Fenstericon | `crates\gui\src\icon.rs` – 32 × 32 RGBA (1024 Pixel, 4096 B) aus `assets\SbpUpDowngrade-32.png`, gelegt von `tools\icon-aus-png.ps1`, jedes Pixel undurchsichtig (Alpha 255), übergeben mit `viewport.with_icon(egui::IconData { … })`; dasselbe Icon wie die C#-Fassung, nachgewiesen über `WM_GETICON` → `GetIconInfo` → `DrawIconEx` mit `tools\icon-nachweis.ps1` (am heutigen Stand 10 Prüfungen, 0 Fehler bei Windows-Icongröße 48 × 48 / 24 × 24; bei der früheren Größe 32 × 32 waren es 7 Prüfungen mit 87,9 % wörtlichen Farbton-Treffern, §3.4) |
| Gegenlesen der Objekte | Ankreuzfeld **Objekte gegenlesen** (`ValidateBox`, werksmäßig aus, wie die C#-Fassung): nur wenn es gesetzt ist, prüft der Kern das geschriebene Ergebnis Blob für Blob nach (`validate: self.validate` und `validate_report: self.validate` in `app.rs`) und das Protokoll meldet jede Abweichung. **Asymmetrie zur Kommandozeile:** dort ist das Gegenlesen bei Schreibläufen Standard (Bilanzausgabe auf `--validate`, Abschalten mit `--no-validate`, §4.23 in [testing.md](testing.md)). Die UI-Suite schaltet die Ankreuzfelder des Einstellungsfelds nicht; die Werksvorgabe und der Rundlauf über die Einstelldatei stehen in den Einzelprüfungen von `settings.rs` |
| Sprachen | Umschalten mit dem Flaggenknopf wie in §3; die Tabelle wird danach neu eingelesen, damit Kernmeldungen in der neuen Sprache dastehen |

### 3.3 Aussehen: Bänder, Überschriften, Raummaße (Rust-Fassung, Stand 2026-12-12)

Das Fenster ist bewusst in **Bänder** gegliedert – jedes Band ist ein eigener Rahmen mit einer kleinen
Überschrift, damit die Fläche nicht als ein Brei aus Feldern dasteht:

| Band | Umsetzung in `crates\gui\src\app.rs` |
|---|---|
| Kopf | oberer Rahmen (`band_frame` mit `CornerRadius` oben 10/10/0/0), Programmtitel + Hinweis |
| Blueprints / Gruppen / Richtung und Stufen | rahmenlose Streifen (`CornerRadius::ZERO`) zwischen Kopf und Tabelle, je mit `section_caption` |
| Tabelle | CentralPanel, Kopfzeile 44 px, Zeilen 24 px, Zellrand 5 px |
| Warnungen (rechts) | rechter Rahmen (0/10/0/10), feste Breite 260 px, `WarningList` füllt die Spalte |
| Protokoll | unterer Rahmen (0/0/10/10), 128 px hoch; Zeilenzahl aus dem verfügbaren Raum |
| Fortschritt | Balken mit Füllfarbe Akzent, `corner_radius(6)`, Prozentanzeige, `animate(busy)`, darunter die Statuszeile |

Dazu die Feinarbeit, die den Unterschied macht:

- **Raummaße und Textgrößen** stehen zentral in `theme::apply` (`ctx.all_styles_mut`):
  `item_spacing (8, 6)`, `button_padding (10, 4)`, `interact_size (24, 22)` und die Textstile
  Small 11,5 / Body 13,0 / Button 13,0 / Monospace 12,5 px. **Ohne diese Textstile war die Fläche zu:**
  eguis Small-Standard ist 9,0 px, und damit wirken Beschriftungen und Tabellenzeilen klein und eng.
- **Beschriftungen** sind keine neuen Texte, sondern die vorhandenen Beschriftungen der Bänder
  (`target_label`, `group_label`, `direction_label`, `stages_label`, `log_panel`, `warnings_panel`),
  kleingedruckt und fett, in `theme::MUTED`. Keine zusätzliche Zeichenkette in `strings.rs`: jede neue
  Kappe würde die Prüfsuite-Suchen (`Warnungen`, `Protokoll`, Filterhinweis) und die
  Paritätsprüfungen berühren.
- **Pfadfelder** (Ziel, Spielstand) sind monospace 13 px – Pfade lassen sich so Zeile für Zeile lesen.
  Jedes steht in einer **eigenen Zeile** und geht über **drei Viertel der Fensterbreite**
  (`path_field_width(ui)`: Fensterbreite × 0,75, gedeckelt auf den Raum der Zeile, mindestens 200 px):
  Ordnerpfade bis in einen Unterordner und Spielstandpfade sind lang, und das Feld soll der breiteste
  Streifen seines Bandes sein. Die Knöpfe und das Ankreuzfeld eines Abschnitts (**Ordner …**,
  **Datei …**, **Einlesen**; **Gruppen holen**, **Gruppen einsetzen**, **Gruppen aktualisieren**) stehen
  darum eine Zeile **unter** ihrem Feld, eingerückt auf dessen linken Rand (`indent` / `groups_indent`
  aus der Breite der Bandüberschrift). Vorher saß das Zielfeld mit `desired_width(460.0)` neben den
  Knöpfen – lange Pfade waren abgeschnitten.
- **Knopfpaar unten rechts** im Band „Richtung / Stufen“: **Abbrechen** 104 × 28 px rechtsbündig,
  **Verarbeiten** 148 × 28 px akzentfarben gefüllt und fett – der Knopf, der den Lauf anstößt, ist damit
  der sichtbarste Knopf im Fenster.
- **Zahlen** (Stufen, Stückzahlen, Größen, Kosten) stehen über die Helferfunktion `numeric()` in
  Monospace, damit Spalten nicht wandern; Spaltentitel sind `small().strong()` in MUTED, Warnzahlen in
  WARN- bzw. MUTED-Farbe.

**Fallenpunkt beim Legen (`ui.columns`):** `ui.columns(n, …)` beansprucht die **ganze** restliche Breite
einer Zeile. Steht so ein Kind **nicht** als letztes Kind eines `ui.horizontal`, werden alle späteren
Widgets abgeschnitten – genau so waren **Verarbeiten** und **Abbrechen** zeitweise unsichtbar, obwohl sie
im Code standen (die Suite meldete „Knopf nicht gefunden“). Regel: in einer horizontalen Zeile ist das
Breiten-beanpruchende Kind (`ui.columns`, `with_layout`, `end_row`) immer das letzte; alles Anklickbare
zuvor legen.

**Bildnachweis: der Abgriff der Oberfläche selbst (`--bild <pfad>`)** — ein Bildschirmfoto ist auf
diesem Rechner **kein** Nachweis: `CopyFromScreen` des Fensterrechtecks und `PrintWindow` (mit allen
drei Flag-Varianten) lieferten für dieses Fenster ausnahmslos nur `rgb(255,255,255)` und `rgb(0,0,0)`,
auch für den Baustand vor der Kultur und auch für die C#-WPF-Fassung – obwohl dasselbe Fenster über
UI-Automation alle Elemente mit richtigen Geometrien meldet (192 Prüfungen ohne Foto-Zweig, 194 mit, §5). Nachgemessen: die
Aufnahme ist hier das Problem, nicht die Oberfläche.

Deshalb gibt die Oberfläche ihre **gemalten Pixel auf Verlangen** heraus. `--bild <pfad>` (auch
`--bild=<pfad>`) bittet egui einmal um den Abgriff seiner eigenen Bildphase
(`Context::request_screenshot`, sobald die Tabelle gefüllt ist und kein Lauf läuft) und schreibt ihn als
unkomprimierte 24-Bit-BMP – `crates\gui\src\bild.rs`, ohne zusätzlichen Fremdabhangigkeit geschrieben:

```powershell
target\release\sbpupdowngrade-gui.exe 'C:\Pfade\zu\meinen\blueprints' --bild 'T:\TEMP\opencode\oberflaeche.bmp'
```

Gemessener Nachweislauf (Helfer `T:\TEMP\opencode\bild-farben.ps1`). Der **letzte** Lauf (2026-12-12, Foto-Zweig
der Suite gegen die veröffentlichte Datei `publish\windows\sbpupdowngrade-gui.exe`, 8 577 024 B; BMP
**1860 × 1230 Pixel**, **6 863 454 B**, daraus 410 515 B PNG, gezählt an diesem PNG, Protokoll
`T:\TEMP\opencode\bild-farben-3.log`): **Vollscan aller 2 287 800 Pixel: 4 673 verschiedene Farbtöne**; der
Bandton `rgb(27,33,41)` 1 531 578 mal (66,9 %), die Themasystemfarbe `rgb(18,22,28)` (= `theme::WINDOW`)
175 639 mal (7,7 %), die Akzentfarbe `rgb(56,198,228)` (= `theme::ACCENT`, der Verarbeiten-Knopf)
19 027 mal (0,8 %). Derselbe Zweig auf dem Stand vor den breiten Pfadfeldern (Datei 8 573 440 B,
`T:\TEMP\opencode\fenstericon-rust-final.bmp`, PNG 414 843 B): **4 209 Farbtöne**, Bandton 1 464 990 mal
(64,0 %), `rgb(18,22,28)` 233 213 mal (10,2 %), Akzent 20 884 mal (0,9 %). Der Abgriff folgt der
**Fenstergröße × Bildschirm-Skalierung**: dieser Rechner meldet jetzt 5120 × 2160 px bei 150 % (144 dpi),
das Fenster merkt sich 1240 × 820 Punkte, und 1240 × 1,5 = 1860 (§4.24 in [testing.md](testing.md)). Der
frühe Lauf auf dem damals gemeldeten 1024-×-768-Schirm ohne Skalierung
(`T:\TEMP\opencode\SbpUpDowngrade-rs-gui-target.bmp`): 1024 × 768 Pixel, 2 359 350 B, 3 491 Farbtöne,
Bandton 526 633 mal (67,0 %), `rgb(18,22,28)` 57 534 mal (7,3 %), `rgb(56,198,228)` 6 868 mal (0,9 %). Der
noch frühere Zähler „12 634 Farbtöne bei Maschenweite 2 px" ist ersetzt: er las die Bilddaten mit falschem
Byteschritt und zählte dabei fremde Tripel (Nachmessung `T:\TEMP\opencode\bild-masche.ps1`: richtiger
Maschendurchlauf 2 233, Vollscan 3 491, Falschdurchlauf mit vier Bytes je Pixel 7 743). Dieselbe Datei
zeigt Kopf, Pfadfelder, Richtungs-/Stufenband, Tabelle, Warnungsband, Fortschrittsbalken und Protokoll.
Der Foto-Zweig der Suite (`tools\gui-test-rs.ps1`, Prüfung `Foto geschrieben`) benutzt genau diesen Weg.
Dasselbe gilt für die **Linux-Fassung**: die veröffentlichte Datei malt unter WSL Ubuntu (WSLg-Wayland) und
schrieb dort **1240 × 820 px / 3 050 454 B** (2 293 Farbklassen, beide Themetöne vorhanden).

**Das Bild folgt dem Inhalt (nachgemessen).** Zwei Starts mit verschiedenen Zielordnern – die Demos
der Suite und der 316-Bauplan-Korpus – ergeben **verschiedene** Abgriffe
(`T:\TEMP\opencode\bild-inhalt.ps1`, Protokolle `bild-inhalt.log` und `bild-zielvergleich-2.log`):
SHA256-Vorspann `927CC24BD28A09D0` gegen `9991D0DEE643EF27`, 3 491 gegen 3 501 Farbklassen, Zielfeld
und Einstelldatei nennen dabei den jeweils argumentierten Ordner. Der Abgriff ist also ein Nachweis
für das, was die Oberfläche malt – kein Standbild.

**Fenstericon: dasselbe Icon wie die C#-Fassung.** Die Vorlage `assets\SbpUpDowngrade-32.png` (bytegleich
zur C#-Fassung) legt `tools\icon-aus-png.ps1` als Rust-Konstante `crates\gui\src\icon.rs` an (32 × 32
RGBA, 1024 Pixel, 4096 B); `crates\gui\src\main.rs` gibt sie mit `viewport.with_icon(egui::IconData { … })`
an das Fenster – der Bau braucht dadurch keine Bildbibliothek. Teilweises Alpha trägt der Icon bewusst
nicht: winit 0.30.13 gewinnt aus den Alpha-Werten die Windows-**Maskenebene**, und mit den unbearbeiteten
PNG-Werten erschien ein schwarzes Quadrat (gemessen 101 Farbtöne, nur 411 von 1024 Pixeln nicht schwarz).
Nachgewiesen wird der Icon über das, was Windows am Fenster trägt – `tools\icon-nachweis.ps1` fragt
`WM_GETICON` (groß/klein), holt mit `GetIconInfo` und `GetObject` die echte Kantenlänge und zeichnet mit
`DrawIconEx` in ein 32-Bit-Speicherbild. Auf diesem Rechner liefert Windows die Icon-Ebene heute in
**48 × 48 / 24 × 24**: weil die Ebene dann umgerechnet ist, verlangt die Suite Hellanteil statt wörtlicher
Farbton-Treffer – **10 Prüfungen, 0 Fehler** (großer Icon 2 296 von 2 304 Pixeln nicht schwarz, 17,9 %
helle Pixel, hellster Wert 233, 100 % Farbtonnähe; kleiner Icon 18,6 % helle Pixel, hellster Wert 225;
derselbe Nachweis gegen die C#-Fassung: 10 Prüfungen, 0 Fehler; §4.21 in [testing.md](testing.md)). Bei der
früheren Icon-Größe 32 × 32 / 16 × 16 meldete dieselbe Suite **7 Prüfungen, 0 Fehler** mit **87,9 %**
wörtlichen Farbton-Treffern der Vorbildpalette (461 Farbwerte) und 100 % in Farbtonnähe, kleiner Icon
16 × 16 (von Windows herunterskaliert, deshalb galt dort das Nähermaß) 256 / 256 nicht schwarz. Auf Linux
sitzt derselbe Icon, ist dort aber mit diesem Weg nicht messbar.

Dazu die Raummaße des Schirms, auf dem diese Läufe gefahren wurden (**damals** 1024 × 768, kein
DPI-Faktor): verlangte 1240 × 820 **und**
1400 × 900 landeten beide bei 1024 × 768 Innenfläche (UI-Automation-Rahmen 1040 × 807) – Windows hält
das Fenster auf diesem Schirm innerhalb der Bildschirmfläche, die Untergrenze 1120 × 620 Punkte
(`crates\gui\src\main.rs`) ist damit nicht erreichbar. Bei dieser Breite zeigt die Tabelle alle zwölf
Spalten, einige Spaltentitel werden dabei abgekürzt (`Bänder na…`); an einem größeren Schirm ist
Platz für ausgeschriebene Titel.

**Nachmessung 2026-12-12 – derselbe Rechner, anderer Schirm:** gemeldet werden jetzt `\\.\DISPLAY3`
5120 × 2160 px und `GetDeviceCaps(LOGPIXELSX) = 144`, also **150 %** Skalierung. Das Fenster behält die
gemerkten 1240 × 820 Punkte, und weil egui in Punkten spricht, der Bildabgriff aber Bildpunkte liefert,
maß der Foto-Zweig derselben Suite gegen die veröffentlichte Datei **1860 × 1230 Bildpunkte**
(6 863 454 B, 4 673 Farbklassen, §4.24 in [testing.md](testing.md)). Denselben Schirm misst das
UI-Automation-Hilfsskript `T:\TEMP\opencode\feldbreite-messen.ps1` (dreimal gefahren, je dasselbe
Ergebnis): Fensterrahmen **1882 × 1286 Bildpunkte**, die beiden Pfadfelder je **1395 px** =
**74,1 %** der Fensterbreite (930 von 1240 Punkten), darunter die Gruppenknöpfe 159 px und 193 px,
rechts im Richtungsband **Verarbeiten** 222 px und **Abbrechen** 156 px.
Die Untergrenze 1120 × 620 Punkte ist also **schirmabhängig**: auf dem 1024-×-768-Schirm nicht erreichbar,
auf dem großen eingehalten.

---

## 4. Einzeldatei bauen (Windows und Linux)

Rust bringt keine Laufzeit mit: jede Ausgabe ist **eine einzige Datei**, die ohne Compiler, ohne
`.NET`, ohne DLL-Ordner läuft. `tools\publish.ps1` baut sie und legt **die reine Anwenderdoku samt ihren
Bildern daneben** (`README.md`, `README.en.md` und der Ordner `screenshots\` mit den Fenstersfotos): was
zum Programm gehört, liegt neben ihm. Die tiefergehende Doku im Ordner `docs\` wird **nicht**
mitgegeben – sie gehört in das Repository (AGENTS.md Doku-Regel):

```powershell
pwsh -NoProfile -File tools\publish.ps1                        # windows + linux + linux-static (Kommandozeile)
pwsh -NoProfile -File tools\publish.ps1 -Component cli,gui     # dazu die Oberfläche (Fenster) als Einzeldatei
pwsh -NoProfile -File tools\publish.ps1 -Target windows        # nur Windows
pwsh -NoProfile -File tools\publish.ps1 -Target linux,linux-static
pwsh -NoProfile -File tools\publish.ps1 -Component cli,gui -Check   # jede Datei nachmessen (Linux über WSL)
```

| Ordner | Rust-Zieltripel | Datei | Größe (Release, `strip`, `lto`) | läuft ohne |
|---|---|---|---|---|
| `publish\windows\` | `x86_64-pc-windows-msvc` (`cargo build`) | `sbpupdowngrade.exe` | 1 384 448 B | .NET, Rust, Installer |
| `publish\windows\` | `x86_64-pc-windows-msvc` (`cargo build`) | `sbpupdowngrade-gui.exe` | 8 618 496 B | Installer, DLL-Ordner – das Fenster ist dieselbe Einzeldatei |
| `publish\linux\` | `x86_64-unknown-linux-gnu` (`cargo zigbuild`) | `sbpupdowngrade` | 1 287 928 B | gegen die glibc des Systems (Ubuntu/Debian/Fedora) |
| `publish\linux\` | `x86_64-unknown-linux-gnu` (`cargo zigbuild --features wayland`) | `sbpupdowngrade-gui` | 13 223 688 B | keinen Linux-Schirm: braucht X11 oder Wayland + EGL zur Laufzeit |
| `publish\linux-static\` | `x86_64-unknown-linux-musl` (`cargo zigbuild`) | `sbpupdowngrade` | 1 289 776 B | vollständig statisch – auch auf alten oder fremden Systemen |

Größen gemessen am letzten Neubau-Paar 2026-12-12 (`publish-lf-22.log` und der Abschlusslauf
`publish-lf-24.log`, bytegleiche Programmdateien; der danach auf unveränderter Quelle gefahrene
`publish-lf-25.log` meldet „Binärunterschiede 24 gegen 25: 0"; davor das Paar `publish-lf-13.log` und `publish-lf-14.log`
auf dem Stand vor den breiten Pfadfeldern, die Läufe `publish-lf-15.log` bis `publish-lf-21.log` fuhren
noch die Veröffentlichung mit `docs\` daneben, und der dazwischen versuchte `publish-lf-23.log` brach beim
Linux-Prüflauf an einem WSL-Aussetzer ab und ist nicht gewertet; Protokoll in
[testing.md](testing.md) §4.10). Daneben liegen in jedem Ordner die **reine Anwenderdoku**
(`README.md` und `README.en.md` aus dem Projektordner) samt dem Ordner `screenshots\` mit den
**zwei Fenstersfotos**, die sie inline zeigt – die Bildpfade der README sind relativ, darum muss
`screenshots\` daneben stehen. Das `docs\` einer früheren Veröffentlichung räumt `tools\publish.ps1` beim
Legen weg. `publish\` ist in `.gitignore` (Bau-Erzeugnis). Auf `linux-static` wird
die **Oberfläche nicht gebaut** – Begründung unten, Nachmessung §4.14 in [testing.md](testing.md).

Die Linux-Fassungen entstehen auf Windows über **cargo-zigbuild** (zig 0.14.1 als
Übersetzer-Bindeglied): `cargo install cargo-zigbuild`, `winget install Zig.Zig`. Voraussetzung ist,
dass die Abhängigkeiten rein Rust sind – genau deshalb steht `flate2` mit dem `zlib-rs`-Backend im
Workspace (ohne C-Backend wäre Kreuzübersetzen zusätzliche Arbeit).

Dasselbe gilt für das **Oberflächenpaket**: `cargo zigbuild --release -p sbpupdowngrade-gui --target
x86_64-unknown-linux-gnu` läuft ohne Fehler durch (Merkmale `x11` und `glow`, keine C-Bibliothek). Unter
WSL Ubuntu (WSLg) ist damit aber **kein Fenster** gewonnen: dieses Fenster scheitert mit `Glutin …
NotSupported("provided native window is not supported")`, weil das Merkmal `x11` glutin nur mit **GLX**
anbindet und die Xwayland von WSLg kein GLX hat; auf dieser Maschine fehlt zusätzlich `libxkbcommon-x11`
(`Library libxkbcommon-x11.so could not be loaded`). Mit dem zuschaltbaren Merkmal `wayland` –
`cargo zigbuild --release -p sbpupdowngrade-gui --target x86_64-unknown-linux-gnu --features wayland` –
läuft dieselbe Oberfläche fehlerfrei und legt Fenster und EGL-Kontext an. **Veröffentlicht** wird sie
ebenfalls (2026-12-12): `publish\windows\sbpupdowngrade-gui.exe` (**8 618 496 B**) und
`publish\linux\sbpupdowngrade-gui` (**13 223 688 B**, Merkmal `wayland`), jeweils mit der reinen
Anwenderdoku (`README.md`, `README.en.md`) und den zwei Fenstersfotos in `screenshots\` daneben, und die
Fenstersuite `tools\gui-test-rs.ps1` wurde gegen die veröffentlichte Windows-Datei
gefahren (**194/194 Prüfungen** mit Foto-Zweig, Protokolle
`T:\TEMP\opencode\suite-gui-rs-validate-shot.log` und auf dem endgültigen Stand
`suite-gui-rs-final-shot.log`; ohne Foto-Zweig 192 Prüfungen, `suite-gui-rs-final.log`); ihr
Foto-Zweig liefert zusätzlich den Bildnachweis der gemalten Pixel
über `--bild` (§3.3). Auch die **Linux-Datei** malt nachweislich: unter WSL Ubuntu (WSLg-Wayland) schreibt
sie denselben Abgriff (1240 × 820 px / 3 050 454 B / 2 293 Farbklassen, Exit 0, §4.14 und §4.24 in
[testing.md](testing.md); der erste solche Lauf auf dem damaligen WSLg-Schirm: 1024 × 768 / 2 359 350 B). Offen bleibt
auf Linux die **Fenstersuite**: WSLg stellt keine UI-Automation-Brücke her – dazu Backlog 2 in
[status.md](status.md). Nachgemessen ist auch die Grenze der
**statischen** Fassung: `linux-static` (musl) enthält die Oberfläche **nicht**, weil winit X11 wie Wayland
zur Laufzeit per `dlopen` lädt und das in einer vollständig statisch gebundenen Datei nicht kann
(`NoWaylandLib` / „Dynamic loading not supported“). Alle Zahlen und Fehlerbilder:
[testing.md](testing.md) §4.10 und §4.14.

---

## 5. Tests dazu

| Test | Fälle | Kern |
|---|---|---|
| `tools\batch-test.ps1` | 10 Szenarien (11 Protokollabschnitte) / **29 Prüfungen** | Stapel im Verzeichnis: geschrieben, Unterordner, `.sbpcfg`, `--dry-run` schreibt nichts, `--no-recursive`, **Fehlerisolierung** (kaputte Datei → Exit 2, gute Dateien geschrieben), Ziel ist Quelle (zwei Regeln), zwei Quellen → ein Ziel, `--no-overwrite`, `--in-place` + `.sbp.bak`, `-o` im Verzeichnis verboten, `info <verzeichnis>` |
| `tools\cli-test.ps1` | 29 Fälle / **32 Prüfungen** | alle Aufrufformen mit erwartetem Exit-Code (`0`/`1`/`2`), dazu `--lang`/`-l`/`--lang=`/`--lang en` und `SBPUPDOWNGRADE_LANG` (de+en), **Fehlererklärung** (`Ursache:` / `Cause:`) bei kaputter Datei in beiden Sprachen, unbekannte Option → Exit 2, `--pipes`/`--no-pipes`, Rohr-/Pumpen-Zählung im `info` |
| `tools\groups-test.ps1` | **68 Prüfungen** | Gruppen über die CLI, immer an einer **Kopie** des eingefrorenen Spielstands: `groups-extract` (10 Gruppen / 147 Blueprints), `groups-list`, unverändertes `groups-apply` (Spielstand bleibt byte-gleich), Entry verschoben, umbenannt (`renamed`), UTF-16-Name, Gespenstname ohne `.sbp` (übergangen), gelöschte Datei, Rücklesen der Gruppen, `.bak`-Ablauf (vorhandene `.bak` bleibt), `--prune-missing` (und Weigerung bei leerem Ordner), Umwandlung `+1` mit Gruppen-Umbenennung, `--no-groups`, **`groups-sync`** (Gruppen-Datei eines höheren Ordners finden, neue Dateien in `Neu`/Ordner-Untergruppe einsortieren, Umbenannte erben die alte Untergruppe, zweiter Lauf unverändert, Exit 2 ohne Gruppen-Datei), Fehlerpfade (Datei statt Ordner, unbrauchbarer Spielstand, `--save`-Standardsuche), DE/EN-Hilfetexte; Gegenergebnis gegen den unabhängigen Node-Parser |
| `gui-test.ps1` (**Suite aus dem C#-Projekt, nicht mehr im Repository**) | **119 Prüfungen** | lief gegen die C#-WPF-EXE `Wpf\bin\Release\net10.0-windows\SbpUpDowngrade.Gui.exe` und war der Maßstab, an dem die Rust-Oberfläche gemessen wurde: echtes Fenster über **UI-Automation**: Fenster, Tabelle, Flaggenknopf (beide Richtungen), Ankreuzfelder, **Dateiauswahl** (Kopf- und Zeilen-Häkchen, ohne Auswahl wird nichts geschrieben, Auswahl überlebt Sprachwechsel **und** Start: die abgewählte Datei bleibt abgewählt, die bei der Umwandlung entstandene Kopie `… [Mk6].sbp` dagegen angehakt – innerhalb der Sitzung erbt der Bauplanstamm die Abwahl, über Starts hinweg gilt der gemerkte Dateinamen wörtlich –, und über den Kopf lässt sich die Datei wiedereinwählen), **Spaltenfilter** (Text, `>=48KB`, numerische Operatoren, „Filter löschen“, Zusammenfassung), **Spaltenbreite ziehen** (`TransformPattern`) und gemerkte Breite, **Gruppen holen/einsetzen** (Knopf → `blueprint-groups.json` → zwei Testdateien in der Sammelgruppe `Neu` → Modifikation → `groups-apply` in die Kopie, `Gruppe`-Spalte gefiltert), **GUI- und CLI-Ausgabe byte-gleich**, Einstellungen-Datei (Sprache, Optionen, Abwahlen, Filter, Breiten) über zwei Starts, Fenster schließen; optional zwei Bildschirmfotos (`-Screenshot` = Standardansicht, `-ScreenshotSelection` = eine Datei abgehakt) |
| `tools\gui-test-rs.ps1` (**Suite der Rust-Oberfläche**) | **192 Prüfungen ohne `-Shot`, 194 mit Foto-Zweig** | dieselben Fälle gegen das **Rust-Fenster** (`crates\gui\`), über die Bedienungsnamen der Oberfläche (`TargetBox`, `FilterBox<Spalte>`, `FileSelectCheckBox`, `SelectAllCheckBox`, `RunButton`, `LogBox`, …): Startwerte, vier Demobaupläne, alle zwölf Spaltenfilter, Kopf- und Zeilenhäkchen, Umwandeln mit Abwahl (abgewählte Dateien bleiben byte-unberührt), zweiter Durchlauf mit nachträglicher Auswahl, **GUI-Ergebnis byte-genau gegen die CLI** (dreimal 47 295 B), Gruppen holen (`150 Baupläne / 11 Gruppen`, `3 einsortiert`, Sammelgruppe `Neu`), Umbenennung in der Gruppen-Datei, Gruppierung einsetzen (Rückfrage, `.bak`, `3 eingetragen … Leib +1157 Bytes`, Spielstand-Kopie danach mit `Zug / Bahnhof`), Neulesen, Sprachwechsel DE↔EN, **Breiten ziehen und über drei Starts merken** (203 → 318 px, gemerkt 319), Breiten zurücksetzen, gemerkte Abwahl über die Starts, Foto). Zuletzt gegen die **veröffentlichte** Datei gefahren: `publish\windows\sbpupdowngrade-gui.exe` + `publish\windows\sbpupdowngrade.exe`, ebenfalls **194/194** (§4.10 in [testing.md](testing.md)) |
| `parity-check.ps1` (**C# gegen Rust, nicht mehr im Repository**) | 4 Suiten, je Suite **Abweichungen 0** | letzter Stand: `cli-test`, `batch-test`, `roundtrip-test` und `groups-test` mit beiden Programmen, verglichen in Konsolenausgaben und Ergebnisdateien (Spielstand **strukturell**); Ergebnis `Vergleich: Rust und C# gleich` – Protokoll §2.1 in [testing.md](testing.md) |
| `tools\crossos-check.ps1` | 25 Fälle, zwei Phasen | **Windows-Rust gegen Linux-Rust** über WSL (Zustand A → Gruppen-Datei ändern → Zustand B), darunter Stapel mit `--report`; maskiert Lauf-Artefakte (Zielordner, Zeitstempel, `sourceSave`, Zeilenenden, Pfadtrennzeichen in der Berichtdatei); erwartet `Dateien: Windows 22 / Linux 22, Abweichungen: 0` und `Vergleich: Windows und Linux gleich` |

Alle Skripte schreiben nur nach `T:\TEMP\opencode\sbpupdowngrade-batch`, `…\sbpupdowngrade-cli`,
`…\sbpupdowngrade-groups`, `…\sbpupdowngrade-test` und in die Vergleichsgrundordner
`…\crossos-<HHmmss>`; die früheren C#-Läufe schrieben zusätzlich nach
`…\sbpupdowngrade-gui` (C#-Oberfläche) und `…\parity-<HHmmss>`, `tools\gui-test-rs.ps1` nach `…\sbpupdowngrade-gui-rs`
(Rust-Oberfläche: Demokopien, Gruppen-Datei, Spielstand-Kopie samt `.bak`). Ein echter Spielstand wird
von keinem Skript verändert – die Gruppenprüfungen arbeiten mit Kopien der eingefrorenen Referenz
(`T:\TEMP\opencode\sfresearch\savtest\sample.sav`). Protokolle: [testing.md](testing.md) §4.8 (Gruppen),
§4.9 (Vergleichsläufe), §4.12 (C#-Oberfläche) und §4.13 (Rust-Oberfläche).

---

## 6. Bewusste Grenzen von Stapel und Oberfläche

| Grenze | Wirkung |
|---|---|
| Oberflächen-Icon nur auf Windows nachgemessen | `tools\publish.ps1 -Component cli,gui` liefert **beides** als Einzeldatei: Kommandozeile für Windows, Linux (glibc) und Linux statisch (musl), Oberfläche für Windows und Linux (glibc, Merkmal `wayland`) – jeweils mit der ganzen `docs\` daneben. Die Windows-Oberfläche ist damit **veröffentlicht, geprüft, bildlich und iconmäßig nachgewiesen** (`tools\gui-test-rs.ps1` **194/194** gegen genau diese Datei, Fotozweig über `--bild`, dazu `tools\icon-nachweis.ps1` 7/7, §3.3 und §5); die Linux-Oberfläche läuft unter WSLg mit Fenster und GL-Kontext und schreibt denselben `--bild`-Abgriff ([testing.md](testing.md) §4.14); ihr Fenstericon sitzt im selben Code, ist aber über `WM_GETICON` nicht messbar (kein Win32 unter WSL). Auf `linux-static` fehlt die Oberfläche bewusst: eine vollständig statisch gebundene Datei kann X11 wie Wayland nicht per `dlopen` laden |
| Einzelprüfungen im Oberflächenpaket prüfen Logik, nicht das Malen | `cargo test -p sbpupdowngrade-gui` führt **52** `#[test]`-Funktionen: `rows.rs` 10 (Zeilenbild, Statusfarbe, Größenangabe), `table.rs` 14 (Spalten, Breitenplan, Filter), `settings.rs` 10 (Einstelldatei im Rundlauf, C#-Feldnamen), `strings.rs` 6 (Beschriftungspaare, Sprachumschaltung), `icon.rs` 4 (Fenstericon: Pixelmenge, durch vier teilbare Seite, nicht einfarbig, jedes Pixel undurchsichtig), `bild.rs` 3 (BMP-Kopf, Zeilenfüller, Zeilenreihenfolge), `app.rs` 5 (Startpfad: Argument vor gemerktem Pfad, unbrauchbares Argument weicht zurück, `--lang`/`--bild` sind kein Ziel, `--bild` in beiden Schreibweisen). Zusammen mit `crates\core\` (48 + 6 Integration) und `crates\cli\` (11) sind das **117** Prüfungen (`cargo test --workspace`). Was das Fenster wirklich malt, misst weiterhin die UI-Suite `tools\gui-test-rs.ps1` (192 ohne Foto-Zweig, 194 mit), und `app.rs` prüft nur seinen Startpfad (§4.15 in [testing.md](testing.md)); gemalte Pixel liefert auf Verlangen nur `--bild` (§3.3), das Fenstericon misst `tools\icon-nachweis.ps1` (§4.21) |
| kein Drag & Drop | Pfad eintippen oder `Ordner …` / `Datei …` benutzen (C#-Oberfläche; in der Kommandozeile ist der Pfad ein Argument) |
| Sortierung nicht gespeichert | alles andere (Sprache, Schalter, Pfade, Filter, Breiten, Abwahlen) kommt aus `gui-settings.json` wieder; die Sortierreihenfolge der Tabelle gilt nur für diesen Start |
| GUI räumt den Spielstand nicht auf | „Gruppen einsetzen“ verschiebt und ergänzt, löscht aber nie Einträge ohne `.sbp` – das kann nur `groups-apply --prune-missing` in der Kommandozeile ([blueprint-groups.md](blueprint-groups.md) §5) |
| Warnpanel nennt abgewählte Dateien trotzdem | Warnpanel und die Spalte „Aktion“ beschreiben **alle eingelesenen** Zeilen (auch ausgeblendete). Ob eine Datei wirklich verarbeitet wird, steht allein in `Start: ±N Stufen, X von Y Blueprints` und im Status `bereit · N von M Dateien ausgewählt` (§3.2) |
| eine Gruppen-Datei pro Ordnerbaum | Unterordner ohne eigene Datei benutzen die des darüberliegenden Ordners; eine Datei **im** Unterordner gewinnt dort. Wer eine neue oberste Datei anlegt, bekommt eine eigene Gruppierung für diesen Teilbaum ([blueprint-groups.md](blueprint-groups.md) §2) |
| ein Fortschritt, kein Parallelbetrieb | bewusst: deterministische Reihenfolge, klare Zuordnung von Warnungen |
| `.sbpcfg` wird nicht inhaltlich angepasst | wie bei der CLI: Sidecar wird byte-genau mitgenommen ([belts-and-costs.md](belts-and-costs.md)) |
| `--keep-cost` hat kein eigenes Ankreuzfeld | „Kosten anpassen“ **aus** = `KeepCost` |
| Spiel-Import weiterhin offen | siehe [status.md](status.md) §6 – auch für Stapel-Ergebnisse und eingespielte Gruppierungen |

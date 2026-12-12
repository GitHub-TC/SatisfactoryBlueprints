# SatisfactoryBlueprints (`SbpUpDowngrade`) – Doku

> **Doku-Regel (verbindlich):** Diese MD-Dateien sind das **Dokugedächtnis** des Projekts und
> **IMMER aktuell zu halten**. **Veraltete/inakkurate Doku gilt als Fehler.** Jede Änderung an Code,
> Formatverständnis, CLI, Kostenlogik oder Prüfskripten aktualisiert die betroffene Doku im selben
> Schritt (insb. `status.md` + der konkrete Artikel). Verbindlich auch in `AGENTS.md`
> (Projektordner); maschinell prüfbar mit `tools\docs-check.ps1`.

**Stand: 2026-12-12**

---

## Überblick

`SbpUpDowngrade` upgraded bzw. downgraded **Förderbänder, Förderaufzüge und Fließstoffrohre samt ihren
Pumpen** in Satisfactory-Blueprints (`.sbp`) – ohne das Blueprint neu zu serialisieren. Dieses Projekt
ist der **Rust-Port** des früheren C#-Werkzeugs `SbpUpDowngrade`: ein Cargo-Workspace mit
**einem Kern** (`crates\core`, Bibliothek `sbpupdowngrade_core`) und **zwei Frontends**
(`crates\cli` → `sbpupdowngrade.exe` unter Windows, `sbpupdowngrade` unter Linux; `crates\gui` →
`sbpupdowngrade-gui`). Kern und CLI sind **zweisprachig** (Deutsch/Englisch, gemeinsam in
`crates\core\src\locale.rs`), und die Ausgabe läuft **native ohne Laufzeit** auf beiden Plattformen. Dazu
kommen die **Gruppenbefehle**: sie holen die Blueprint-Gruppierung aus dem Spielstand in eine JSON-Datei
im **obersten** Blueprint-Ordner (absolute Pfadwahl, Unterordner teilen sich diese Datei), sortieren
fehlende Baupläne automatisch ein und spielen sie wieder ein ([blueprint-groups.md](blueprint-groups.md)).

Dazu kommt die **eigene Rust-Oberfläche** (`crates\gui\`, egui/eframe): dieselben Bereiche, dieselben
Begriffe, dieselbe Kernlogik – gebaut nach dem Vorbild der **WPF-Oberfläche des C#-Projekts**, die dort
Maßstab und Prüfgrundlage war (letztes Protokoll §4.12 in [testing.md](testing.md); die Rust-Suite
`tools\gui-test-rs.ps1` ist heute die laufende Kontrolle, [gui-and-batch.md](gui-and-batch.md) §3.2 und §5).

- Die **reine Anwenderdoku** sind die beiden Dateien im Projektordner: `README.md` (Deutsch) und
  `README.en.md` (Englisch) – Fenster, Kommandozeile, Gruppen, Sicherheit der Dateien, Meldungstexte,
  samt den Fensterauschnitten aus `screenshots\`, die sie inline zeigen.
- Die tiefergehende Doku ist dieses `docs\`: Voraussetzungen, Quickstart, Bau, Messtechnik, Protokolle,
  Format- und Kosten-Einzelheiten, Entscheidungs- und Fehlprotokolle. Diese Dateien sind das
  **Dokugedächtnis** und **IMMER aktuell zu halten** – Nachmessen statt Hochrechnen, betroffene Doku im
  selben Schritt ändern, Zahlen ersetzen statt fortschreiben. Der verbindliche Wortlaut steht in
  `AGENTS.md`.
- **Was veröffentlicht wird:** `tools\publish.ps1` legt neben die Einzeldateien die **reine
  Anwenderdoku** (`README.md` / `README.en.md`) samt den **Bildern** aus `screenshots\`, die sie inline
  zeigt (`oberflaeche-de.png`, `oberflaeche-en.png`). Dieses `docs\` wird **nicht** veröffentlicht – es
  gehört in das Repository. Eine `docs\`-Kopie einer früheren Veröffentlichung räumt `tools\publish.ps1`
  beim Legen weg, und die Endkontrolle verlangt, dass in keinem Zielordner ein `docs\`-Ordner steht
  (Nachmessung der Kette §4.10 in [testing.md](testing.md)).
- **Doku-Regel:** die Dateien hier sind **immer aktuell zu halten** – eine Änderung an Code, Skript oder
  Ausgabe schließt die zugehörige Doku im selben Schritt ein (Nachmessen statt Hochrechnen, Zahlen
  ersetzen statt fortschreiben). Die **Anwenderdoku** (`README.md` / `README.en.md` samt
  `screenshots\`) ist Teil der Veröffentlichung: nach der letzten Doku-Änderung verlangt sie den
  nächsten Veröffentlichungslauf, damit ihre Kopien neben den Einzeldateien aktuell bleiben (§4.10 und
  §4.22 in [testing.md](testing.md)).

### Platzhalter in dieser Doku (Privatsphäre)

Die Doku misst an echten Spielständen und echten Blueprints, nennt aber **keine Rechnernamen,
Freigabenamen oder Spielstandnamen**. In Tabellen und Befehlen stehen deshalb durchgehend:

| Zeichenfolge | Bedeutung |
|---|---|
| `<SPIELSTAND-FREIGABE>` | Speicherpfad eines echten Spielstands in einer freigegebenen Ordnerablage |
| `<SPIELSTANDNAME>` | Name einer echten Spielstandsdatei; an diesem Stand hängen die Gruppenprüfungen |
| `<SPIELSTANDNAME 2>` | zweiter echter Spielstandname, an dem das Format gemessen wurde |
| `<SPIELKORPUS>` | Ordner mit lesbaren Kopien echter Blueprint-Dateien (außerhalb des Repos) |

Die gemessenen Zahlen (Größen, Prüfsummen-Präfixe, Fallzahlen) bleiben unangetastet: sie sind ohne die
Namen nachvollziehbar, und ihre Änderung wäre eine neue Messung, keine Kosmetik.

```
sbpupdowngrade "4x Mixer Mk6.sbp" +2      →  4x Mixer Mk6 [Mk6].sbp   (Bänder/Aufzüge +2 Stufen, max. Mk6; Rohre bleiben bei Mk2)
sbpupdowngrade "4x Mixer Mk6.sbp" -2      →  4x Mixer Mk6 [Mk4].sbp   (Bänder/Aufzüge −2 Stufen, min. Mk1; Rohre/Pumpen Mk2 → Mk1)
sbpupdowngrade "<ordner>" +2              →  jede Datei im Ordner, Ergebnis heißt nach der Max-Stufe
sbpupdowngrade groups-extract "<ordner>"  →  blueprint-groups.json im Ordner (Gruppierung aus dem Spielstand)
sbpupdowngrade groups-sync    "<ordner>"  →  fehlende Baupläne einsortieren (Sammelgruppe „Neu“, nach Ordner)
sbpupdowngrade groups-apply   "<ordner>"  →  Gruppierung zurück in den Spielstand (Sicherung .bak)
sbpupdowngrade … --lang en                →  Ausgabe auf Englisch
```

Das Grundprinzip, auf dem alles aufbaut:

1. `.sbp` ist ein unkomprimierter Dateikopf plus **ZLIB-Chunks** (der „Body“ mit allen Objekten).
2. Im Body stehen Klassennamen als Längen-gesteuerte UE-Strings: `Build_ConveyorBeltMk6_C_…`.
   Ein Stufenwechsel bei Band/Aufzug ist **eine Ziffer** in einem String mit sonst unveränderter Länge.
3. Deshalb bleiben Stringlängen, TOC-Offsets und Blob-Größen gültig – es muss nur der Body neu
   komprimiert werden. Objekt-Eigenschaften werden **niemals neu zusammengeschrieben**.
4. Rohre machen es einen Schritt schwerer: `Build_PipelineMK2` → `Build_Pipeline` **ändert die
   Stringlänge**. Der Tool schreibt deshalb alle betroffenen Längenfelder nach (`propertySize`,
   `BlobSize`, `BodyFullSize`, `ObjectHeadersSize`, `allObjectsSize`) und prüft die Deckung, bevor er
   neu komprimiert – siehe [blueprint-format.md](blueprint-format.md) §7.1.
5. Der Dateikopf enthält die Baukosten (`BuildableCosts`) und die Rezeptliste (`BuildableRecipes`) –
   beides wird mitgezogen, sonst rechnet das Spiel im Baumenü mit falschen Materialien.

Alles daran ist byte-genau verifiziert (siehe [testing.md](testing.md)): 803/803 Objekt-Blobs werden
identisch gelesen, ein Rundlauf `−1, +1` liefert einen **byte-identischen** Body, und die Rust-Ausgabe
war gegen die C#-Ausgabe verglichen (letzter gemeinsamer Lauf: vier Suiten, je 0 Abweichungen;
§2.1 in [testing.md](testing.md)).

---

## Projektstruktur

Ein Kern (`crates\core\`), zwei Frontends (`crates\cli\`, `crates\gui\`), ein Cargo-Workspace:

```
SatisfactoryBlueprints\                 (Projektordner; Werkzeug heißt sbpupdowngrade)
├── Cargo.toml                   Workspace: Mitglieder crates/core + crates/cli + crates/gui, Version, flate2 (zlib-rs), Release-Profil
├── Cargo.lock                   aufgelöste Abhängigkeiten: im Kern nur flate2 und zlib-rs, im Fenster zusätzlich egui/eframe (reines Rust)
├── README.md                    reine Anwenderdoku (Deutsch): Fenster, Kommandozeile, Gruppen, Meldungstexte
├── README.en.md                 dieselbe Anwenderdoku auf Englisch
├── README-Repo.md               Repo-Doku (Deutsch): Bau, Prüfsuiten, Parität zum C#-Original, Published-Größen
├── README-Repo.en.md            dieselbe Repo-Doku auf Englisch
├── AGENTS.md                    verbindliche Projektregeln: Doku-Regel, Dateimap, kritische Fallen, Test-Workflow
├── .gitignore / .gitattributes  target+publish und generierte …[MkN].sbp draußen; .sbp/.sbpcfg/.sav/.png = binary
├── test\                          ── versionierte Testdateien ──
│   ├── 4x Mixer Mk6.sbp           Test-Blueprint (49 618 Bytes: 19 Bänder, 11 Aufzüge, 76 Rohre, 2 Pumpen)
│   └── 4x Mixer Mk6.sbpcfg        zugehörige Sidecar-Datei (Name/Icon, 205 Bytes)
├── crates\core\                 ── Kern: ganzes Format- und Bearbeitungs-Know-how ──
│   ├── Cargo.toml               Paket sbpupdowngrade-core (Bibliothek sbpupdowngrade_core)
│   ├── src\lib.rs               Modulverzeichnis + kurze Weiterleitungen (SbpError, SbpResult, english, set_english)
│   ├── src\error.rs             SbpError (kind/message/explanation), ErrorKind::{Blueprint, File}, state_error
│   ├── src\locale.rs            alle sichtbaren Texte deutsch/englisch (`t(de, en)`, `set`, `require`, `code`, `detect`) + Dezimaltrennzeichen der Systemsprache
│   ├── src\io.rs                Little-Endian-Leser/Schreiber, RawString (Rohbytes inkl. Längenfeld), StringSite, SizeField
│   ├── src\blueprint.rs         .sbp lesen/schreiben: Kopf, ObjectHeaderLayout, ZLIB-Chunks (Compression::best()), Body-TOC, sbpcfg
│   ├── src\object_body.rs       Object-Blob-Grammatik (read-only): Referenzen, Properties, Trailer, Größenprüfung
│   ├── src\json.rs              handgeschriebenes JSON (parse/escape/number_text/line_break) für die Gruppen-Datei
│   ├── src\belts.rs             Stufen, Klassen-/Rezept-/Deskriptor-Namen, Wiki-Kostenregeln Bänder/Aufzüge, clamp_mark
│   ├── src\belt_editor.rs       Messen (Länge/Höhe), Token-Tausch, Rezept-Umschreibung, Kosten-Verschiebung
│   ├── src\pipes.rs             Rohr-/Pumpen-Klassen, Rohr-Kosten je 4-m-Abschnitt, Pumpen-Förderhöhen, Umbenennungstabellen
│   ├── src\pipe_editor.rs       Bogenlänge (Hermite-Spline), Klassen-Umbenennung mit Längen-Nachziehen, Deckungsprüfung
│   ├── src\plan.rs              Zwischenpläne (Measurement, TierShift, CostMove, PipeChange, EditPlan, TargetMap, RecipeEdit)
│   ├── src\edit_pipeline.rs     eine Datei: Plan → schreiben → .sbpcfg → Nachkontrolle (einzelner Pfad), Gruppen-Datei mitumbenennen
│   ├── src\batch.rs             ein Ordner: Dateien finden, Kollisionen blockieren, Stapel ausführen, Bericht
│   ├── src\inspector.rs         kompakte Zusammenfassung (Mark-Zählung, Objekte, Kosten, Rezepte, max_mk)
│   ├── src\vectors.rs           Vektor-/Quaternion-Typen, BuildableGeometry, trim3/trim4
│   ├── src\save_archive.rs      .sav-Behälter (Kopf, Chunks, Body) lesen/schreiben, Sperre erkennen (Chunks: Compression::new(6))
│   ├── src\save_body_layout.rs  Body-Rahmung des Spielstands (Complete-Tag, total_body_rest_size, verify_records)
│   ├── src\save_property_tree.rs Save-Property-Reader (mBlueprintCategoryRecords roh, FStrings)
│   ├── src\save_groups.rs       Blueprint-Gruppierung: Gruppen-Datei, Extract/Sync/Apply, Save-Patch
│   ├── tests\bauplan_pruefung.rs 6 Integrationprüfungen am Test-Blueprint (Kenndaten wie nachgemessen, unveränderter Bauplan, Stufengrenzen, Herabsetzen planen, Herabsetzen + Nachkontrolle, Blobprobe im Stapel); dazu 48 `#[test]`-Funktionen direkt in src\
│   └── examples\compress-probe.rs Messbeispiel: C#-Chunkgrößen gegen zlib-rs Stufe 5/6/9
├── crates\cli\
│   ├── Cargo.toml               Paket sbpupdowngrade-cli (Binary sbpupdowngrade)
│   ├── build.rs                 Dateiressourcen der Windows-EXE: ruft `sbp_winres::bau_ressourcen` (Icon, Version, Ablaufplan)
│   └── src\main.rs              Argumente (handgeschrieben), Verzeichnismodus, Plan-Ausgabe, Exit-Codes, `--lang`, `--version`, Gruppenbefehle, `--report`, Panic-Hook + 11 Einzelprüfungen
├── crates\gui\
│   ├── Cargo.toml               Paket sbpupdowngrade-gui (Binary sbpupdowngrade-gui): eframe/egui/egui_extras 0.38 ohne Standardmerkmale, rfd 0.18
│   ├── build.rs                 Dateiressourcen der Windows-EXE: ruft `sbp_winres::bau_ressourcen` (Oberflächen-Beschreibung)
│   └── src\
│       ├── main.rs              Fenster bauen (Größe/Lage aus der Einstelldatei, `--lang` vorbelegen, `--bild <pfad>` aus der Startkette lesen, Fenstericon aus `icon.rs`)
│       ├── app.rs               das Fenster: Zielfeld, Gruppenaktionen, Tabelle, Protokoll, Fadenarbeit, Rückfragen, Merken
│       ├── bild.rs              Bildnachweis: egui-Abgriff der eigenen Bildphase als 24-Bit-BMP (`--bild`) · 3 Prüfungen
│       ├── rows.rs              Zeilenbild (`ItemView`) aus `BatchItem`: Zelltexte, Statusfarbe, Gruppenzelle · 10 Prüfungen
│       ├── table.rs             zwölf Spaltenvorgaben, Filterauswertung (Text/Zahl mit Einheiten), Breitenplanung · 14 Prüfungen
│       ├── settings.rs          Einstelldatei lesen und schreiben (über `core::json`, ohne Fremd-JSON) · 10 Prüfungen
│       ├── strings.rs           alle Beschriftungen und Meldungen Deutsch/Englisch (ein `text!`-Raster) · 6 Prüfungen
│       ├── icon.rs              Fenstericon als Pixelkonstante (32 × 32 RGBA, Vorlage `assets\SbpUpDowngrade-32.png`) · 4 Prüfungen
│       └── theme.rs             dunkles Theme (Anthrazit + Türkis) wie `App.xaml` der C#-Fassung
├── crates\winres\               **Ressourcen-Bauhelfer** (`publish = false`, **keine Fremdabhängigkeiten**, nie eine eigene Ausgabe im Release)
│   ├── Cargo.toml               Paket sbpupdowngrade-winres
│   ├── src\lib.rs               .res schreiben und lesen: Icon-Datei, Version (DE `040704b0` / EN `040904b0`), Manifest (`asInvoker`, `supportedOS`, `longPathAware`, **ohne** `dpiAware`), Längenkonvention nach `rc.exe` · 12 Prüfungen
│   └── examples\res-vergleich.rs Gegenprobe gegen ein von `rc.exe` gelegtes .res-Vorbild: je Eintrag „identisch“, am Ende „Dateien bytegleich: true|false“
├── target\                      Bau-Ausgaben cargo (in .gitignore)
├── publish\                     Einzeldateien (Kommandozeile + Oberfläche) für Windows/Linux/Linux-Statik aus tools\publish.ps1, jeweils mit der reinen Anwenderdoku samt `screenshots\` (in .gitignore)
├── assets\                      Bildvorlagen (bytegleich zum C#-Projekt): `SbpUpDowngrade.ico` (16…256 px), `SbpUpDowngrade.png`, `SbpUpDowngrade-16.png`, `SbpUpDowngrade-32.png` (Vorlage des Fenstericons)
├── screenshots\                 Fenstersfotos der Rust-Oberfläche: `oberflaeche-de.png`, `oberflaeche-en.png` (echte `--bild`-Abgriffe, in `README.md` / `README.en.md` inline, neben den veröffentlichten Dateien)
├── docs\                        Dokugedächtnis (diese Dateien, immer aktuell – siehe Doku-Regel oben) + die übernommenen Bilder der C#-Oberfläche; wird **nicht** veröffentlicht
└── tools\
    ├── sbp-inspect.ps1           unabhängige Strukturprüfung (eigener Parser in PowerShell)
    ├── sbp-diff-body.ps1         Byte-Diff der beiden Bodies, erkennt Stufen-Ziffer-Diffs
    ├── roundtrip-test.ps1        −N/+N-Rundlauf: Body muss byte-identisch sein (5 Fälle)
    ├── cli-test.ps1              CLI-Prüfungen (29 Fälle / 32 Prüfungen): Aufrufformen, Fehlerfälle, Exit-Codes, Sprachen, `--version`
    ├── batch-test.ps1            Stapelmodus ganzer Ordner (10 Szenarien / 29 Prüfungen, Kollisionen, Fehlerisolierung)
    ├── groups-test.ps1           Gruppierung per CLI (68 Prüfungen: Extract/Sync/Apply/Rücklesen/Prune/Fehlerpfade)
    ├── gui-test-rs.ps1           Suite der Rust-Oberfläche (192 Prüfungen, 194 mit Foto-Zweig; UI-Automation, `crates\gui\`)
    ├── release-pack.ps1          Release-Paket: ZIPs aus publish\ (windows / linux / linux-static) + SHA256SUMS, Unix-Modus 755/644
    ├── icon-aus-png.ps1          Icon-Quelltext legen: `assets\SbpUpDowngrade-32.png` → `crates\gui\src\icon.rs`
    ├── icon-nachweis.ps1         Fenstericon-Nachweis über Windows (`WM_GETICON` → `GetIconInfo` → `DrawIconEx`, 10 Prüfungen beim heutigen Icon-Maß, 7 bei Vorbildmaß)
    ├── publish.ps1               Einzeldateien (Kommandozeile + Oberfläche): windows / linux / linux-static, dazu die reine Anwenderdoku (`README.md`, `README.en.md`) und `screenshots\`; kein `docs\`
    ├── crossos-check.ps1         Windows-Rust gegen Linux-Rust über WSL (zwei Phasen, 25 Fälle, einer davon Stapel mit `--report`)
    ├── clone-test.ps1            Klon-Nachweis: Testdatei byte-identisch, nur LF, Bau + Suiten im Klon
    └── docs-check.ps1            Doku-Frische: Banner + Stand gegen letzte Quellenänderung, Index/Links, Bildverweise
```

Testausgaben landen bewusst **nicht** im Projekt, sondern unter
`T:\TEMP\opencode\sbpupdowngrade-test\` (Rundlauf), `…\sbpupdowngrade-cli\` (CLI),
`…\sbpupdowngrade-batch\` (Stapel), `…\sbpupdowngrade-groups\` (Gruppierung),
`…\sbpupdowngrade-gui-rs\` (Rust-Oberfläche) und
`…\parity-<HHmmss>\` / `…\crossos-<HHmmss>\` (Vergleichsläufe).

---

## Voraussetzungen

- **Rust-Toolchain** (rustc/cargo **1.100.1**, Edition 2021). `crates\core` und `crates\cli` sind reine
  Rust-Pakete ohne C-Anteil.
- **Eine Abhängigkeit in Kern und Kommandozeile:** `flate2 = { version = "1", default-features = false,
  features = ["zlib-rs"] }` – das reine Rust-zlib (`zlib-rs` 0.6.9). Es ist Pflicht, nicht Geschmack: nur
  damit werden die Blueprint-Chunks **byte-genau** wie in der C#-Fassung gepackt (Fallenpunkt 1 in
  `AGENTS.md`).
- **Für die Oberfläche** kommen egui/eframe/`egui_extras` 0.38 und `rfd` 0.18 dazu – ebenfalls reines Rust,
  ohne C-Bibliotheken; das Fenster baut mit `cargo build -p sbpupdowngrade-gui` und läuft auf Windows
  und auf Linux – dort mit dem zuschaltbaren Merkmal `wayland` (unter WSL Ubuntu mit Fenster und
  gemessenem `--bild`-Abgriff protokolliert, §4.14 in [testing.md](testing.md)).
- **cargo-zigbuild + zig 0.14.1** für die Linux-Fassungen (`x86_64-unknown-linux-gnu`,
  `x86_64-unknown-linux-musl`). Windows-Bau braucht nichts Weiteres (MSVC-Linker).
- **PowerShell 7** (`pwsh`) nur für die Prüfskripte in `tools\`.
- **WSL Ubuntu** als Testläufer für die Linux-Ausgaben (gebaut wird auf Windows).
- Die Ausgabe ist eine **Einzeldatei ohne Laufzeit** – kein .NET, kein Framework, keine DLL-Ordner.

---

## Quickstart (Re-Setup)

```powershell
Set-Location <projektordner>

# 1) Bauen (Kern + Kommandozeile + Oberfläche)
cargo build --release

# 2) Blueprint ansehen (Bänder, Aufzüge, Rohre, Pumpen, Kosten)
cargo run -p sbpupdowngrade-cli --release -- info "test\4x Mixer Mk6.sbp" --verbose --validate

# 3) Alles auf Mk6 (Bänder Mk5 → Mk6; Rohre bleiben bei Mk2), Kosten + Rezepte mitgezogen
cargo run -p sbpupdowngrade-cli --release -- "test\4x Mixer Mk6.sbp" '+2' --validate

# 4) ganzer Ordner in einem Durchlauf (zuerst als Plan)
cargo run -p sbpupdowngrade-cli --release -- 'T:\TEMP\opencode\sbpupdowngrade-batch' '+1' --dry-run

# 4b) Gruppierung aus dem Spielstand holen / zurückspielen (siehe docs\blueprint-groups.md)
cargo run -p sbpupdowngrade-cli --release -- groups-extract '<blueprint-ordner>' --save '<spielstand.sav>'
cargo run -p sbpupdowngrade-cli --release -- groups-apply   '<blueprint-ordner>' --save '<spielstand.sav>'

# 5) Linux-Fassungen (braucht cargo-zigbuild + zig)
cargo zigbuild --release --target x86_64-unknown-linux-gnu
cargo zigbuild --release --target x86_64-unknown-linux-musl

# 6) Prüfen: unabhängige Strukturprüfung der Ausgabedatei
pwsh -NoProfile -File tools\sbp-inspect.ps1 -Path '4x Mixer Mk6 [Mk6].sbp'
```

Auf Englisch: `--lang en` an jede Kommandozeile hängen (oder `SBPUPDOWNGRADE_LANG=en` setzen). Die
englische **Anwenderdoku**: [`..\README.en.md`](..\README.en.md); englische Fassung dieser Doku mit Bau
und Prüfsuiten: [`..\README-Repo.en.md`](..\README-Repo.en.md).

Die ausführbaren Dateien nach dem Bau: `target\release\sbpupdowngrade.exe` (Windows) und
`target\release\sbpupdowngrade-gui.exe` (Oberfläche), dazu
`target\x86_64-unknown-linux-gnu\release\sbpupdowngrade` und
`target\x86_64-unknown-linux-musl\release\sbpupdowngrade` (Linux, die musl-Fassung vollständig
statisch). `cargo run` braucht `-p sbpupdowngrade-cli` – der Kern ist eine Bibliothek, die Oberfläche ist
ein eigenes Paket (`-p sbpupdowngrade-gui`).

Der Quickstart schreibt die Ausgabe ins Projektverzeichnis (Standard ohne `-o`). Zum Aufräumen:
`Remove-Item -LiteralPath '4x Mixer Mk6 [Mk6].sbp','4x Mixer Mk6 [Mk6].sbpcfg'` – oder von
vornherein `-o 'T:\TEMP\opencode\sbpupdowngrade-cli\…'`; die Prüfskripte in `tools\` machen es so.

---

## Bedienung

### Kommandozeile

```
sbpupdowngrade info <datei.sbp|verzeichnis> [--validate] [--verbose] [--dump N]
sbpupdowngrade <datei.sbp> <Delta> [Optionen]
sbpupdowngrade <verzeichnis> <Delta> [Optionen]     ← Stapel: alle Blueprints im Ordner
sbpupdowngrade groups-extract <verzeichnis> [--save <spielstand>] [-o <gruppen-Datei>]
sbpupdowngrade groups-sync    <verzeichnis> [-o <gruppen-Datei>]     ← fehlende Baupläne einsortieren
sbpupdowngrade groups-apply   <verzeichnis> [--save <spielstand>] [-o <neuer spielstand>] [--prune-missing]
sbpupdowngrade groups-list    <verzeichnis>
```

| Argument/Option | Bedeutung |
|---|---|
| `info` | Blueprint analysieren, nichts schreiben (Struktur, Objekte, Bänder/Aufzüge, **Rohre/Pumpen**, Kosten, Rezepte) |
| `<Delta>` | `+N` = N Mark-Stufen höher, `-N` = N Stufen tiefer. Obergrenze: Mk6 (Bänder/Aufzüge), **Mk2 (Rohre/Pumpen)**; Untergrenze Mk1. `0` ist ein Fehler. `+M`/`-M` werden als Platzhalter für 1 Stufe akzeptiert. |
| `-o <pfad>` / `--out <pfad>` | eigene Ausgabedatei statt abgeleitetem Namen (bei Verzeichnissen nicht möglich) |
| `--keep-cost` | Kostenliste im Header **nicht** anpassen |
| `--pipes` / `--no-pipes` | Rohre und deren Pumpen mitbearbeiten (Standard) bzw. in Ruhe lassen |
| `--lang <de\|en>` / `-l` / `--lang=<sprache>` | Sprache aller Ausgaben (Kern und CLI teilen dieselben Texte). Auch über die Umgebungsvariable `SBPUPDOWNGRADE_LANG` |
| `--dry-run` | nur anzeigen, was passieren würde |
| `--in-place` | Original überschreiben (Vorher-Version als `<datei>.sbp.bak` sichern) |
| `--validate` | die Blob-Gegenprobe **ausdrucken** (`Blob-Prüfung: 803/803 Objekte byte-genau gelesen`); das Gegenlesen selbst ist bei Schreibläufen schon ohne dieses Flag an |
| `--no-validate` | das Gegenlesen der Objekt-Blobs abschalten (betrifft nur Schreibläufe; bei `info` war es nie an) |
| `--verbose` | alle Kostenposten, alle Bauteile, Aufzählung der Bänder/Aufzüge/Rohre (Rohre mit Metern und Material-Einheiten) |
| `--dump <n>` | Blob des n-ten Objekts hexadezimal ausgeben (Objektzählung wie in der Objektliste) |
| `--no-recursive` | bei Verzeichnissen nur die Dateien im Ordner selbst (keine Unterordner) |
| `--no-overwrite` | bei Verzeichnissen: vorhandene Ergebnisdatei in Ruhe lassen (Status „übersprungen“) |
| `--report <datei>` | bei der Stapelverarbeitung zusätzlich den **Stapel-Bericht als Datei** schreiben (`BatchReport::text()`, UTF-8 ohne BOM, `\n`): Kopfzeile mit den Zahlen, jede Datei mit Status, Ausgabepfad, Aktion und Warnungen, am Ende geschriebene Bytes und kopierte `.sbpcfg`. Fehlende Berichtordner werden angelegt. Gehört nur zu `<verzeichnis> <Delta>` – bei `info`, einer einzelnen Datei oder einem Gruppenbefehl meldet es sich (Exit 2) |
| `groups-extract` / `groups-sync` / `groups-apply` / `groups-list` | Blueprint-Gruppierung: aus dem Spielstand in `blueprint-groups.json` holen (oberster Blueprint-Ordner, immer absolut), fehlende Baupläne einsortieren (Sammelgruppe `Neu`) und von dort in den Spielstand zurückschreiben – details in [blueprint-groups.md](blueprint-groups.md) |
| `--save <datei\|ordner>` | Spielstand für die Gruppenbefehle (Standard: neueste `.sav`, zuerst im `SaveGames`-Vorfahr des Blueprint-Ordners) |
| `--prune-missing` | `groups-apply`: Spielstand-Einträge ohne `.sbp` im Ordner entfernen |
| `--no-groups` | bei der Umwandlung die Gruppen-Datei des Ordners nicht mitschreiben |
| `-h`, `--help`, `?` | Verwendungstext |

Exit-Codes: `0` Erfolg · `1` Verwendungstext (zu wenige Argumente; `--help` selbst ist `0`) ·
`2` Eingabe-/Blueprintfehler (`SbpError` mit `ErrorKind::Blueprint`) · `3` Datei konnte nicht
gelesen/geschrieben werden (`ErrorKind::File`) · `4` unerwarteter Fehler (Rust-Panic, in `main`
abgefangen; Details mit `SBPUPDOWNGRADE_DEBUG=1`). Bei einem Stapel bedeutet Exit `2`: mindestens ein
Blueprint war fehlerhaft – die übrigen sind trotzdem bearbeitet (letzte Zeile:
`Stapel: N Blueprints, X geschrieben, Y übersprungen, Z Fehler, W Warnungen`).

**Jede Fehlermeldung enthält eine Erklärung** (`Ursache:` / englisch `Cause:`), die in einfachen Worten
sagt, was kaputt ist und was als Nächstes zu prüfen ist – ohne weitere Option.

**Zahlen** (Nachkommastellen bei Längen, Höhen, Materialmengen) folgen der **System**kultur, nicht der
Meldungssprache: auf einem deutschen System steht das Komma auch bei `--lang en`
(`crates\core\src\locale.rs`, gemessen wie die C#-Fassung nach `CurrentCulture`).

### Dateiname der Ausgabe

Ohne `-o` heißt die Datei wie das Original, ergänzt um die **höchste im Ergebnis vorkommende
Belt-Stufe**:

```
4x Mixer Mk6.sbp  --+2-->  4x Mixer Mk6 [Mk6].sbp   (+ die Sidecar 4x Mixer Mk6 [Mk6].sbpcfg)
4x Mixer Mk6.sbp  --2-->  4x Mixer Mk6 [Mk4].sbp
4x Mixer Mk6.sbp  --10->  4x Mixer Mk6 [Mk1].sbp   (geklemmt: Mk1 ist die Untergrenze)
```

Ein schon vorhandenes Anhängsel `[MkN]` im Eingabenamen wird vorher entfernt, wiederholtes Anwenden
stapelt also keine Klammern (`… [Mk6] [Mk6].sbp` entsteht nicht). `-o` umgeht die Ableitung komplett.
Die Sidecar-Datei bekommt denselben Grundnamen (Inhalt 1:1 kopiert).

### Empfohlener Ablauf

1. Original-Kopie behalten (das Tool schreibt nie über die Eingabe, außer mit `--in-place`).
2. Erst `info --verbose`, um zu sehen, welche Stufen überhaupt vorkommen.
3. Dann `--dry-run`, danach der echte Lauf mit `--validate`.
4. Ausgabedatei mit `tools\sbp-inspect.ps1` gegengeprüft, `sbp-diff-body.ps1` zeigt, dass nur
   Stufen-Ziffern unterschieden sind.

### Oberfläche (`crates\gui\`, gebaut)

Die Rust-Oberfläche ist gebaut (`crates\gui\`, egui/eframe 0.38, reines Rust) und folgt dem Vorbild der
**C#-WPF-Fassung**: Ordner wählen, **höher (+)** / **tiefer (−)** und Stufen, Ankreuzfelder in festem
Raster (Rohre, Kosten, Unterordner, Überschreiben, Gruppen), **Verarbeiten**, Abbrechen, Tabelle mit
eigenen Spaltenfilterfeldern, ziehbaren Spaltenbreiten, Dateiauswahl per Häkchen je Zeile (Kopfhäkchen
im Spaltentitel), Spielstand-Feld mit **„Gruppen holen“** / **„Gruppen einsetzen“** (Rückfrage vor dem
Schreiben), Gruppenspalte, Sprachumschaltung Deutsch/Englisch (inkl. Neulesen), Fortschrittsbalken mit
Statuszeile, Protokollfeld, und gemerkte Einstellungen in `%APPDATA%\SbpUpDowngrade\gui-settings.json`.
Gebaut wird sie mit `cargo build -p sbpupdowngrade-gui` (Debug und Release).

Geprüft wird sie mit `tools\gui-test-rs.ps1` über UI-Automation (**192 Prüfungen**, **194** mit dem
Foto-Zweig; Protokoll in [testing.md](testing.md) §4.13, grün gegen den Release-Bau **und** gegen die
veröffentlichte Datei), mit **52 Einzelprüfungen im Paket selbst** (`cargo test
-p sbpupdowngrade-gui`: `rows.rs` 10, `table.rs` 14, `settings.rs` 10, `app.rs` 5, `strings.rs` 6,
`icon.rs` 4, `bild.rs` 3, §4.15) und mit `tools\icon-nachweis.ps1` für das **Fenstericon** (heute 10
Prüfungen, 0 Fehler; bei unveränderter Icon-Ebene in Vorbildmaß 32 × 32 waren es 7 Prüfungen, §4.21). Das
Fenster zeigt dasselbe Icon wie die C#-Fassung: dasselbe Bild, dasselbe Aussehen in Titelzeile und
Taskleiste.
Was das Fenster wirklich malt, zeigt sein eigener Abgriff `--bild <pfad>` (§3.3 in
[gui-and-batch.md](gui-and-batch.md)).
Der Maßstab, an dem die Rust-Oberfläche gebaut wurde, war die **C#-Suite** `gui-test.ps1` (119 Prüfungen
gegen das WPF-Fenster); ihr Protokoll steht in §4.12 in [testing.md](testing.md), das Skript liegt
außerhalb des Repos, weil es die C#-Fassung braucht. Die übernommenen Bilder
([SbpUpDowngrade-gui.png](SbpUpDowngrade-gui.png),
[SbpUpDowngrade-gui-auswahl.png](SbpUpDowngrade-gui-auswahl.png)) zeigen weiterhin die C#-Oberfläche.
Die **Rust-Oberfläche** hat eigene Aufnahmen: `screenshots\oberflaeche-de.png` und
`screenshots\oberflaeche-en.png` (je 1860 × 1230 Bildpunkte, gemessene `--bild`-Abgriffe einer
Beispielszene mit 14 Bauplänen, deutsch und englisch) – sie stehen in `screenshots\` und sind in
`README.md` und `README.en.md` inline eingebunden. Einzelheiten: [gui-and-batch.md](gui-and-batch.md) §3
und §3.2.

---

## Was geschrieben wird (Persistenz)

| Was | Wann | Wohin |
|---|---|---|
| Ausgabe-Blueprint | jeder Schreiblauf | abgeleiteter Name `… [MkN].sbp` oder `-o <pfad>`; eine **bestehende** Datei wird ohne Rückfrage überschrieben (im Stapelmodus mit `--no-overwrite` aus) |
| Sidecar `.sbpcfg` | automatisch dazu, wenn die Eingabe eine hat | gleicher Grundname wie die Ausgabe (Inhalt byte-identisch kopiert) |
| Backup | nur `--in-place` | `<eingabe>.sbp.bak` (Original der Vorher-Version) |
| Gruppen-Datei | `groups-extract`, `groups-sync`, `groups-apply` und bei jeder Umwandlung (wenn nicht `--no-groups`) | `<blueprint-ordner>\blueprint-groups.json` (UTF-8 **mit BOM**, Zeilenumbruch der Plattform) |
| Spielstand | nur `groups-apply` | an Ort und Stelle ersetzt, Sicherung `<spielstand>.sav.bak` (vorhandene `.bak` bleibt, neue mit Zeitstempel) |
| Eingabedatei | **nie** verändert, außer mit `--in-place` | – |
| Oberflächen-Einstellungen | jede Oberfläche beim Schließen (und entprellt während der Arbeit) | `%APPDATA%\SbpUpDowngrade\gui-settings.json` (Linux `$XDG_CONFIG_HOME` bzw. `~/.config`) – Zielpfad, Spielstandfeld, Stufe, Ankreuzfelder, Sprache, Fenstergröße/-lage, gezogene Spaltenbreiten, gemerkte Abwahl |
| Sonstiges | nie | keine Registry, keine Umgebungsvariablen nötig (außer `SBPUPDOWNGRADE_LANG` / `SBPUPDOWNGRADE_DEBUG`), kein Netzwerkzugriff |

Der Tool kennt keinen Zustand, der das **Ergebnis** eines Blueprints beeinflusst: alles, was er über ein
Blueprint weiß, steht in der eingelesenen Datei. Der einzige „Zustand“, den dieses Projekt sammelt, ist
die Doku in `docs\` (jede Datei mit `**Stand:**`) – deshalb die Doku-Regel oben. Die gemerkten
Oberflächen-Einstellungen (`gui-settings.json`) gehören zur Oberfläche – die C#- und die Rust-Fassung
verwenden denselben Ort (Windows `%APPDATA%\SbpUpDowngrade`, Linux `$XDG_CONFIG_HOME` bzw.
`~/.config`) –, nicht zum Kern (`sbpupdowngrade_core`).

Testausgaben gehören nicht ins Projekt: `T:\TEMP\opencode\sbpupdowngrade-test\` (Rundlauf),
`…\sbpupdowngrade-cli\` (CLI-Test), `…\sbpupdowngrade-batch\` (Stapel), `…\sbpupdowngrade-groups\`
(Gruppierung, immer mit einer **Kopie** des Referenzspielstands), `…\parity-<HHmmss>\` und
`…\crossos-<HHmmss>\` (Vergleichsläufe); `tools\docs-check.ps1` meldet generierte `[…].sbp`-Dateien
im Projektordner als Problem. Bau-Erzeugnisse (`target\`, `publish\`) stehen in `.gitignore`.

---

## Was der Tool **nicht** tut

- Umgeschrieben werden `ConveyorBeltMk*`, `ConveyorLiftMk*`, `Pipeline*` (Rohr Mk2 → Rohr, Rohr Mk1)
  und `PipelinePump*`. Förderbrücken, Monitoren, Masten, Wände, Speicher, Maschinen … bleiben
  unangetastet. Rohre gibt es im Spiel nur als Mk1 und Mk2 – ein „Mk3-Rohr“ erzeugt der Tool nicht.
- **Bänder und Aufzüge:** keine Objekt-Eigenschaften werden umgeschrieben – die Stufe steckt nur im
  Klassennamen. Längen (`mSplineData`), Rotationen und Verbindungen bleiben byte-identisch erhalten;
  die Fördergeschwindigkeit ergibt sich im Spiel aus der Klasse.
- **Rohre:** hier muss der Tool die Stringlänge ändern (Klassenname kürzer/länger) und zieht dazu die
  Längen- und Größenfelder nach. Die **Geometrie** (Splinepunkte, Tangenten, Verbindungen) wird nie
  umgeschrieben – nur der Klassen-Deskriptor und die davon abgeleiteten Instanznamen.
- Die `.sbpcfg` (Name/Beschreibung/Icon des Blueprints) wird **byte-genau übernommen**, also auch
  mit dem alten Beschreibungstext („Förderbank Mk6“). Der Dateiname folgt der neuen Stufe, der
  Anzeigename im Spiel nicht.
- Kosten werden **verschoben**, nicht neu erfunden: die im Header stehende Menge eines Materials
  wird auf das Zielmaterial übertragen. Fehlt das Zielmaterial, wird es angehängt. Ist die
  Header-Menge kleiner als die Geometrie erwartet, gibt es eine Warnung und es wird geklemmt
  (Details in [belts-and-costs.md](belts-and-costs.md)).
- Der Tool prüft **nicht**, ob das Ergebnis im Spiel tatsächlich baubar ist – er schreibt Dateiformat,
  kein Baukosten-Gutachten. Die Abnahme am Spiel selbst ist erfolgt: erzeugte Blueprints sind in den
  Session-Ordner kopiert und im Blueprint-Menü geladen worden (§4.27 in [testing.md](testing.md)).

---

## Troubleshooting (Kurzform)

| Symptom | Ursache / Abhilfe |
|---|---|
| `Fehler: HeaderVersion N nicht unterstützt` | Andere `.sbp`-Varianten (Toolstand nur für HeaderVersion 2). |
| `Fehler: Chunk N: Größenangaben im Chunk-Header widersprechen sich` | Beschädigte/andere Chunk-Variante; Datei mit dem Original vergleichen. |
| `Warnung: Desc_…: 156 nach Geometrie erwartet, im Header stehen nur 147` | Header-Kosten sind Spielaggregate, keine Geometriesumme → Klemmung ist normal. |
| `Fehler: Unbekannte Option --quatsch` | Tippfehler; Optionen sind abschließend aufgelistet (`sbpupdowngrade --help`). |
| Ausgabe-Datei existiert nicht, obwohl „geschrieben: …“ da steht | Pfad mit `[Mk6]` in PowerShell: `-LiteralPath` verwenden (Globbing frisst `[…]`). |
| Umlaute erscheinen als `?` | `[Console]::OutputEncoding = [Text.Encoding]::UTF8` vor dem Aufruf setzen. |
| `cargo run` meldet „no bin target found“ | `-p sbpupdowngrade-cli` fehlt – der Kern (`sbpupdowngrade-core`) ist eine Bibliothek. |
| Linux-Ausgabe läuft im WSL nicht | Skripttext vorher von CRLF befreien (`sed -e 's/\r$//'`); `T:` ist dort `/mnt/t`; Startverzeichnis darf kein `#` enthalten. |
| `cargo zigbuild` nicht gefunden | `cargo install cargo-zigbuild` und zig 0.14.1 installieren (nur für die Linux-Fassungen nötig). |
| Ausgabe weicht byte-genau von der C#-Ausgabe ab | `flate2` ohne `zlib-rs`-Backend (Standard miniz) – zurück auf `default-features = false, features = ["zlib-rs"]` stellen (`Cargo.toml`). |
| Stapel „übersprungen“ ohne Fehlermeldung | Namens-Kollision: Ergebnisname = Eingabename, oder zwei Eingaben wollen denselben Namen (siehe [gui-and-batch.md](gui-and-batch.md) §2.3). |
| `groups-apply` meldet „Spielstand ist gesperrt“ | Satisfactory läuft noch – Spiel beenden, dann einspielen (der unveränderte Stand bleibt erhalten) |
| `groups-sync` sortiert anders als die C#-Fassung | Ordnergehung weicht von `Directory.EnumerateFiles` ab (`save_groups::enumerate_sbp_files`, Fallenpunkt 19 in `AGENTS.md`). |
| Zeile sagt „ohne Änderungen“ / „nothing changed“ | der Blueprint enthält keine Bänder, Aufzüge oder Rohre – oder alles liegt schon an der Grenze (Rohre sind bei `+N` ohnehin schon Mk2) |
| Gruppen-Datei sieht auf Linux anders aus als auf Windows | nur die Zeilenumbrüche (CRLF/LF), Inhalt und Reihenfolge sind gleich – `tools\crossos-check.ps1` maskiert das und meldet die Gruppe |

Ausführliche Diagnose: [testing.md](testing.md).

---

## Doku-Index

| Dokument | Inhalt |
|---|---|
| [README.md](README.md) (hier) | Überblick, Voraussetzungen, Quickstart, Bedienung, Grenzen |
| [status.md](status.md) | Was steht, was nicht, bewusste Entscheidungen, Backlog |
| [testing.md](testing.md) | Prüfwerkzeuge (`tools\*.ps1`), Testprotokolle, Rust/C#- und Plattformvergleich, PowerShell-Fallen |
| [blueprint-format.md](blueprint-format.md) | `.sbp`- und `.sbpcfg`-Layout: Feld für Feld, aus der Datei gemessen (inkl. Rohr-Umbenennung §7.1) |
| [belts-and-costs.md](belts-and-costs.md) | Belt-/Lift-/Rohr-Stufen, Geometrie (Bogenlänge), Kostenregeln, Kostenanpassung im Header |
| [gui-and-batch.md](gui-and-batch.md) | Stapelverarbeitung ganzer Ordner, Veröffentlichung (Windows/Linux/Statik), Oberflächenbau: Rust-Fassung (`crates\gui\`) nach dem Vorbild der C#-WPF-Oberfläche |
| [blueprint-groups.md](blueprint-groups.md) | Blueprint-Gruppierung: Gruppen-Datei `blueprint-groups.json` (absolut, eine pro Ordnerbaum), `groups-extract`/`groups-sync`/`groups-apply`/`groups-list`, Sammelgruppe `Neu`, Spielstand-Patchung, Einspiel-Semantik |
| `..\AGENTS.md` (Projektordner) | verbindliche Projektregeln: Doku-Regel, Dateimap, kritische Fallen, Test-Workflow, Umgebung |
| `..\README.md` / `..\README.en.md` (Projektordner) | **reine Anwenderdoku** deutsch / englisch – das ist auch die Datei, die neben den veröffentlichten Einzeldateien liegt |
| `..\README-Repo.md` / `..\README-Repo.en.md` (Projektordner) | **Repo-Doku** deutsch / englisch: Bau, Prüfsuiten, Parität zum C#-Original, veröffentlichte Größen |

### Welche Änderung → welcher Artikel

| Änderung an | Artikel, der mit muss |
|---|---|
| Formatverständnis (Offsets, Chunks, Blob-Grammatik, `.sbpcfg`, Längen-Nachziehen bei Rohr-Umbenennung) | [blueprint-format.md](blueprint-format.md) |
| Stufen, Geometrie (Bogenlänge), Kosten-/Rezeptlogik | [belts-and-costs.md](belts-and-costs.md) |
| CLI-Optionen (`--lang`, `--pipes`/`--no-pipes`), Exit-Codes, Fehlererklärungen, Namensableitung | [README.md](README.md) (hier) + `..\README.md` / `..\README.en.md` |
| Stapelmodus (`crates\core\src\batch.rs`), Veröffentlichung (`tools\publish.ps1`), Oberfläche (`crates\gui\`, nach dem Vorbild der C#-WPF-Fassung) | [gui-and-batch.md](gui-and-batch.md) |
| Blueprint-Gruppierung (`crates\core\src\save_groups.rs` und `save_*`-Helfer, CLI `groups-*`) | [blueprint-groups.md](blueprint-groups.md) |
| Prüfskripte, Testfälle, Testprotokolle, Plattform- und C#/Rust-Vergleich | [testing.md](testing.md) |
| Sprache/Lokalisierung und Zahlenschreibweise (`crates\core\src\locale.rs`) | [README.md](README.md) (Bedienung) + [testing.md](testing.md) (Plattformvergleich) |
| Status, Grenzen, Backlog | [status.md](status.md) (immer, mit `Stand:`) |

Frische-Check (sagt, wenn eine Datei älter ist als die letzte Quelländerung):
`pwsh -NoProfile -File tools\docs-check.ps1` → erwartet `ERGEBNIS: Doku-Prüfung OK`.

## Referenzmaterial

| Quelle | Wofür |
|---|---|
| C#-Original `SatisfactoryBlueprints` (früheres Projekt, **nicht mehr auf diesem Rechner**) | Referenzfall für Formatwissen, Prüfsuiten und die WPF-Oberfläche; die gemessenen Vergleichsergebnisse stehen in [testing.md](testing.md) §2.1 und §4.12 |
| `https://github.com/GreyHak/sat_sav_parse` → `sbp_parse.py` | Chunk-Framing, Body-TOC, `parseBlueprintConfig` (Zeile 286) |
| `https://github.com/GreyHak/sat_sav_parse` → `sav_parse.py` | `parseString` (Zeile 110), `parseSaveObjectVersionData` (Zeile 262), `parseProperties` (Zeile 992) |
| `https://github.com/moritz-h/satisfactory-3d-map/blob/master/docs/SATISFACTORY_SAVE.md` | UE-String-/Property-Grundlagen, Save-Format zum Gegenlesen |
| `https://satisfactory.wiki.gg/wiki/Conveyor_Belts` (Rohtext: `…/index.php?title=Conveyor_Belts&action=raw`) | Stufen, Durchsatz, Freischaltung, Grundkosten, Upgrade-/Downgrade-Regel |
| `https://satisfactory.wiki.gg/wiki/Conveyor_Lifts` | Aufzug-Kostenregel („1 × base cost per meter, Höhe auf gerade Zahl aufgerundet“), Höhe 4–48 m |
| `https://satisfactory.wiki.gg/wiki/Blueprint` | Blueprint-Dateitypen (`.sbp` + `.sbpcfg`) und Speicherpfad pro Session |
| `https://satisfactory.wiki.gg/wiki/Pipelines`, `https://satisfactory.wiki.gg/wiki/Pipeline_Pump` | Rohr- und Pumpen-Kostenvektoren, Förderhöhen (Mk1 20/22 m, Mk2 50/55 m), 4 m je Material-Abschnitt |
| Spielkorpus `<SPIELKORPUS>` (156 verschiedene Blueprints, nur lesend) | Kalibrierung des Bogenlängen-Kostenmodells (`cost = Rezept × max(1, round(Bogenlänge m / 4))`), siehe [belts-and-costs.md](belts-and-costs.md) §3–4 |
| `test\4x Mixer Mk6.sbp` + `.sbpcfg` im Ordner `test\` | reale Testdatei für alle gemessenen Offsets (Bänder, Aufzüge, Rohre, Pumpen) |

---

## Blueprint ins Spiel bringen (Import)

Blueprints liegen **nicht** im Spielstand, sondern in einem Ordner pro Welt (Session):

```powershell
# Singleplayer, Steam und Epic identisch (Ordner existiert erst nach dem ersten gespeicherten Blueprint):
explorer "$env:LOCALAPPDATA\FactoryGame\Saved\SaveGames\blueprints"
```

Dort liegen Paare `<name>.sbp` + `<name>.sbpcfg`. Zum Testen eines vom Tool erzeugten Blueprints:

1. In der desired Welt **mindestens einen** Blueprint im Blueprint-Designer speichern (der Ordner
   existiert erst danach), Spiel beenden.
2. `4x Mixer Mk6 [Mk6].sbp` + `.sbpcfg` in den Session-Ordner kopieren (beide Dateien).
3. Spiel neu laden – heruntergeladene/neue Blueprints erscheinen erst nach dem Neuladen des
   Spielstands im Blueprint-Baumenü.
4. Prüfen: Bauwerk-Liste, Förderbänder/Aufzüge sichtbar, **Rohre und Rohrpumpen vorhanden** (bei
   `−N` jetzt Mk1), Baumaterial im Baumenü (Mk6-Materialien bzw. Kupferblech/Kunststoff bei Rohren).

> **Abnahme am Spiel (erfolgt 2026-12-12):** Blueprints mit umklassifizierten Rohren
> (`Build_PipelineMK2` → `Build_Pipeline` **ohne** `ClassRedirects`) sind so in den Session-Ordner
> gelegt und im Spiel geladen worden; dasselbe gilt für das Einspielen einer Gruppierung in einen
> **echten** Spielstand (die Skriptprüfung läuft an Kopien). Protokoll §4.27 in
> [testing.md](testing.md), offene Restpunkte: [testing.md](testing.md) §5.

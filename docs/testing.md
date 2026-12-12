# Test- und Prüfweg

> **Doku-Regel:** Diese Datei ist IMMER aktuell zu halten. Veraltete/inakkurate Doku gilt als **Fehler**.
> Jede Änderung an Test-Tools, Testfällen oder Prüfabläufen muss diese Datei im selben Schritt
> aktualisieren. Ergebnisse hier sind **Protokolle eines bestimmten Stands** – nach einem Code-Eingriff
> neu laufen lassen und Zahlen ersetzen, nicht „hochrechnen".

**Stand: 2026-12-12** · Rust-Port `SatisfactoryBlueprints` (Cargo-Workspace, Binary
`sbpupdowngrade`) · Test-Blueprint: `test\4x Mixer Mk6.sbp` (49 618 Bytes, 19 Bänder, 11 Aufzüge, 76 Rohre,
2 Pumpen) · Referenz-Spielstand: `sample.sav` (17 311 102 B, 10 Gruppen / 26 Untergruppen / 147
Baupläne) · Gegenlesen außerdem mit einem Satisfactory-Korpus (156 verschiedene Blueprints,
SaveVersion 46/52/60) · C#-Fassung (eigenes Referenz-Repository) als Referenzmaßstab

---

## 1. Prüfidee

Vier voneinander unabhängige Wege, damit ein Fehler nicht durch alle Implementationen gleichzeitig passt:

| Weg | Was er beweist |
|---|---|
| Rust-Kern (`crates\core`) selbst | interne Konsistenz: alle Längen-/Größenangaben passen, 803/803 Objekt-Blobs byte-genau lesbar (`sbpupdowngrade info --validate`) |
| `tools\sbp-inspect.ps1` | **zweite, unabhängige** Implementierung des Parsers in PowerShell: gleicher Kopf, gleiche Chunkgrenzen, gleiche TOC-Größen, gleiche Mk-Zählung |
| `tools\roundtrip-test.ps1` + `tools\sbp-diff-body.ps1` | Rundlauf `−N` dann `+N` muss den Body **byte-identisch** zurückgeben, wo keine Stufengrenze berührt wird – auch über die längenändernde Rohr-Klassenumbenennung hinweg |
| `parity-check.ps1` (**nicht mehr im Repository**) | **dritte Implementation als Gegengewicht**: die C#-Fassung (`.NET`) fuhr dieselben Suiten, ihre Dateien und Meldungen wurden mit der Rust-Ausgabe verglichen – Protokoll §2.1 |

Dazu die Betriebs-Ebenen: `tools\cli-test.ps1` (jede Aufrufform mit erwartetem Exit-Code und Text,
beide Sprachen, Fehlererklärung), `tools\batch-test.ps1` (was ein ganzer Ordner darf und was nicht),
`tools\groups-test.ps1` (Blueprint-Gruppierung holen, **einsortieren** und einspielen – immer an einer
**Kopie** des eingefrorenen Spielstands), `tools\crossos-check.ps1` (dieselbe Rust-Fassung auf Windows
und Linux, §2), `tools\docs-check.ps1` (Doku-Frische) und als eigener Beleg der Kostenbeweis aus dem
Spielkorpus (§4.11). Der Gegenerweis zur Gruppierung kommt von einem **eigenständigen Node-Parser**
(`T:\TEMP\opencode\sfresearch\savtest\verify-save.cjs`), der die Spielstand-Gruppen unabhängig liest
und mit der Gruppen-Datei vergleicht (§4.8).

Die vollständige Suite (alle Läufe Exit 0, Protokolle als `T:\TEMP\opencode\<name>.txt`):

| Lauf | letzte Zeile im Protokoll | Umfang |
|---|---|---|
| `tools\roundtrip-test.ps1` | `Rundlauf-Test: alle Fälle OK` | 5 Rundläufe + Body-Diff |
| `tools\cli-test.ps1` | `CLI-Test: alle Fälle OK` | 29 Fälle / **32 Prüfungen** (22 Aufrufformen + 5 Sprache + Umgebungsvariable + 2 Fehlererklärungen + 2 Fälle `--version` / `-V`) |
| `tools\batch-test.ps1` | `Stapel-Test: alle Fälle OK` | 10 Szenarien in 11 Durchläufen / **29 Prüfungen** |
| `tools\groups-test.ps1` | `Gruppen-Test: 68 Prüfungen, alle OK` | Gruppierung holen / einsortieren / einsetzen an einer **Kopie** des Referenzspielstands – derselbe Ablauf einmal an einer Kopie eines **echten** Spielstands (§4.25), Gegenerweis gegen den Node-Parser |
| `tools\crossos-check.ps1` | `Vergleich: Windows und Linux gleich` | 25 Fälle, zwei Phasen; Dateien 22 / 22, Abweichungen 0 |
| `parity-check.ps1` (letzter Stand, außerhalb des Repos) | `Vergleich: Rust und C# gleich` | 4 Suiten, je Suite 0 Abweichungen |
| `cargo test --workspace` | `132 bestanden`, `0 failed` | Rust-Einzelfunktionstests: 51 Kern-Bibliothek, 6 Integration am Test-Blueprint, 11 CLI, **52 Oberfläche**, **12 Dateiressourcen** (§4.15, §4.26) |
| `tools\publish.ps1 -Check` | `ERGEBNIS: Einzeldateien gelegt` | Windows + Linux + Linux statisch; `-Component cli,gui` zusätzlich die Oberfläche; Hilfedurchlauf nur bei der Kommandozeile (Linux über WSL) |
| `tools\docs-check.ps1` | `ERGEBNIS: Doku-Prüfung OK` | Banner, Stand, Dateimap, Index, Links, Artefakte |
| `gui-test.ps1` (**C#-Suite**, außerhalb des Repos) | `Oberflächen-Test: alle Fälle OK (Prüfungen: 119)` | 119 Prüfungen der **C#-WPF-Oberfläche** – historischer Maßstab der Rust-Oberfläche (§4.12) |
| `tools\gui-test-rs.ps1` (**Rust-Suite**) | `Prüfungen: 192  Fehler: 0` (ohne `-Shot`) bzw. `Prüfungen: 194  Fehler: 0` (mit Foto-Zweig) | 192 bzw. 194 Prüfungen der **Rust-Oberfläche** (`crates\gui\`), echtes Fenster über UI-Automation, inkl. Bytevergleich GUI gegen CLI und Foto der gemalten Pixel über `--bild` (§4.13). Grüne Läufe gegen `target\release\` **und** gegen die veröffentlichte Datei (`suite-gui-rs-icon.log`, `suite-gui-rs-icon-shot.log`, `suite-gui-rs-icon-publish-shot.log`, §4.10). Dazu **52 Einzelprüfungen im Oberflächenpaket** (`cargo test -p sbpupdowngrade-gui`, §4.15) und der **Fenstericon-Nachweis** `tools\icon-nachweis.ps1` (`Prüfungen: 7  Fehler: 0`, §4.21) |

---

## 2. Vergleichssuiten: Rust gegen C# und Windows gegen Linux

Der Port gilt erst als fertig, wenn er **dasselbe Resultat** liefert wie das Original – nicht nur ein
inhaltlich richtiges, sondern byte-genau dasselbe. Dafür gibt es zwei Vergleichssuiten.

### 2.1 C# gegen Rust – Messgeschichte (`parity-check.ps1`, nicht mehr im Repository)

> Die C#-Fassung liegt auf diesem Rechner nicht mehr, ihr Vergleichsskript ist außerhalb des Repos
> gesichert. Was hier steht, ist der **letzte Stand** dieser Suiten und bleibt als Messgeschichte
> erhalten – wiederholen lässt sie sich nur mit einer C#-Fassung.

Führt `cli-test`, `batch-test`, `roundtrip-test` und `groups-test` **zweimal** aus: einmal mit
`SatisfactoryBlueprints\Cli\bin\Release\net10.0\SbpUpDowngrade.exe`, einmal mit
`target\release\sbpupdowngrade.exe`, jedes Mal in einen eigenen Zielordner unter
`T:\TEMP\opencode\parity-<HHmmss>`. Verglichen werden die Konsolenausgaben (Zeile für Zeile) und alle
entstandenen Dateien (SHA256 je Datei).

```powershell
# So wurde der Vergleich gefahren (das Skript liegt heute außerhalb des Repos):
parity-check.ps1                    # alle vier Suiten
parity-check.ps1 -Case groups,cli    # nur bestimmte Suiten
parity-check.ps1 -RustTool 'target\x86_64-unknown-linux-gnu\release\sbpupdowngrade'   # unüblich, aber möglich
```

| Maske | Warum |
|---|---|
| Zielordnername (`<OUT>`) | zwei Läufe brauchen zwei Ordner – reine Protokolltechnik |
| Programmname (`<PROG>`) | die Programme heißen `SbpUpDowngrade` (C#) und `sbpupdowngrade` (Rust) – in der Verwendungsausgabe bewusst überdeckt |
| `extractedUtc` in der Gruppen-JSON | Extraktionszeitpunkt der beiden Läufe; die Stelle wird mit gleich langer `X`-Füllung überdeckt, damit der Hash sonst byte-genau bleibt |
| `.sav`-Dateien: **strukturell** | Kopf-Hash + Chunkanzahl + Rohgröße + Hash des **entpackten Leibs** (`Get-SavParityHash`). `zlib-rs` und .NETs `ZLibStream` wählen an manchen Stellen gleich lange, aber verschieden kodierte Ströme – was im Spiel zählt, ist der Leib |

Letzter Lauf (`T:\TEMP\opencode\parity-run2.txt`, Exit 0, Grundordner
`T:\TEMP\opencode\parity-<HHmmss>`):

```
cli        CLI-Test: alle Fälle OK          Dateien: 14 (C#) / 14 (Rust), Abweichungen: 0
           Ausgabenzeilen: C# 159 / Rust 159, Abweichungen: 0
batch      Stapel-Test: alle Fälle OK       Dateien: 102 (C#) / 102 (Rust), Abweichungen: 0
           Ausgabenzeilen: C# 117 / Rust 117, Abweichungen: 0
roundtrip  Rundlauf-Test: alle Fälle OK     Dateien: 9 (C#) / 9 (Rust), Abweichungen: 0
           Ausgabenzeilen: C# 354 / Rust 354, Abweichungen: 0
groups     Gruppen-Test: 68 Prüfungen…      Dateien: 170 (C#) / 170 (Rust), Abweichungen: 0
           Ausgabenzeilen: C# 90 / Rust 90, Abweichungen: 0

Vergleich: Rust und C# gleich
```

Lauf auf dem Stand nach §4.18 (Grundordner `T:\TEMP\opencode\parity-031207`, Protokoll
`parity-031207\parity.txt`) – dieselben Zahlen wie oben, Exit 0.

**Neuester Lauf, gefahren auf dem heutigen Stand `5032f70`:** Grundordner
`T:\TEMP\opencode\parity-111214`, Protokoll `T:\TEMP\opencode\parity-rs-22.log`, Exit 0 – wieder
dieselben Zahlen (Dateien 14 / 102 / 9 / 170, Ausgabenzeilen 159 / 117 / 354 / 90, je Suite **0
Abweichungen**, `Vergleich: Rust und C# gleich`). Gefahren mit der Workspace-Ausgabe
`target\release\sbpupdowngrade.exe` (1 358 336 B) gegen die C#-Release-Exe; beide Suiten-Protokolle
liegen im Grundordner.

Zusätzlich der Einzelbeweis, dass auch die **komprimierten** Blueprint-Bytes übereinstimmen
(`4x Mixer Mk6.sbp`, je ein Durchlauf mit beiden Programmen):

| Aufruf | C# | Rust |
|---|---|---|
| `'+2'` | 47 295 B, `9196CE92A2C32B804E85DBD2D649A73541073061E604A95AF7440584165AF959` | dieselbe Größe, derselbe SHA256 |
| `'-1'` | 47 213 B, `F3813D364B99D4F2E373E1642728C4A02601AD3CF573C846D5E95DD729EA6645` | dieselbe Größe, derselbe SHA256 |

(Ohne `zlib-rs`-Backend – also mit dem sonst üblichen `miniz` – wären die Ströme gleich lang, aber
anders kodiert; Details [blueprint-format.md](blueprint-format.md) §6.)

### 2.2 `tools\crossos-check.ps1` – Windows gegen Linux

Derselbe Rust-Code, zwei gebaute Fassungen, 25 Fälle in **zwei Phasen**: Phase A (Zustand A: `info`,
Umbau, Stapel, Stapel mit `--report`, Fehlerfälle, `groups-extract`) → Gruppen-Datei von Hand umsortieren
→ Phase B (`groups-list`, `groups-apply`, erneutes `groups-extract`, `groups-apply unverändert`,
`groups-sync`, danach Umbau). Die Linux-Seite läuft über WSL Ubuntu; die Fälle stehen in generierten
Shell-Skripten `cases-a.sh` / `cases-b.sh`, die vor dem Lauf mit `sed -e 's/\r$//'` von CRLF befreit
werden.

```powershell
pwsh -NoProfile -File tools\crossos-check.ps1                     # gnu-Fassung
pwsh -NoProfile -File tools\crossos-check.ps1 -LinuxBuild musl     # statische musl-Fassung
```

Maske (nur Lauf-Artefakte): Zielordner (`T:\…` gegen `/mnt/t/…`), Zeitstempel (`extractedUtc`,
Extraktionszeit in den Meldungen, `sourceSave`), Zeilenenden, und in der Berichtdatei von `--report` der
Ausgabepfad samt Trennzeichen (Windows `Bericht\…`, Linux `Bericht/…`). Dateien, die sich **nur** in CRLF
gegen LF unterscheiden, gelten als gleich und werden als eigene Gruppe gemeldet.

Neuester Lauf, gnu-Fassung auf dem heutigen Stand `5032f70` (Protokoll
`T:\TEMP\opencode\crossos-24.log`, Grundordner `T:\TEMP\opencode\crossos-105449`, Exit 0): **25 Fälle**,
Dateien Windows 22 / Linux 22, **0 Abweichungen** (davon 2 nur Zeilenenden), „Vergleich: Windows und Linux
gleich" – dieselben Fälle und fast dieselben Zeilenzahlen wie im Auszug darunter, nur die Hilfe ist eine
Zeile länger (40 gegen 39, §4.10). Der Lauf davor, gnu-Fassung auf dem Stand nach §4.18
(`T:\TEMP\opencode\crossos-031603\crossos.txt`, Exit 0), meldet:

```
Bericht +1 --report            Exit Windows=0 Linux=0  Zeilen=8/8  Abweichungen: 0
--report ohne Stapel (Exit 2)  Exit Windows=2 Linux=2  Zeilen=1/1  Abweichungen: 0

Dateien: Windows 22 / Linux 22, Abweichungen: 0, davon nur Zeilenenden (CRLF/LF): 2
Vergleich: Windows und Linux gleich
```

Alle 25 Fälle stimmen in Exit-Code und Zeilenzahl überein; die Hilfetexte meldeten dort **39** Zeilen
(usage + `--report`-Zeile) auf beiden Plattformen – auf dem heutigen Stand sind es **40** (§4.10, und ebenso
im neuesten Lauf: `--help  Exit Windows=0 Linux=0  Zeilen=40/40`). Die Berichtdatei selbst ist auf beiden Seiten
**324 B**, ohne CR, ohne BOM, und byte-genau verglichen: **ein** abweichendes Byte (Offset **76**) ist das
Trennzeichen im Ausgabepfad (`Bericht\Bericht Bauplan [Mk6].sbp` gegen `Bericht/Bericht Bauplan [Mk6].sbp`).
Der Ablehnungsfall schreibt auf beiden Seiten **keine** Datei. derselbe Wortlaut galt schon auf dem
Stand mit `--report` (`T:\TEMP\opencode\crossos-report2-021240\crossos.txt`, Exit 0): 25 Fälle, Dateien
Windows 22 / Linux 22, Abweichungen 0 (davon 2 nur Zeilenenden).

musl-Fassung (`T:\TEMP\opencode\crossos-musl-cli2-021331`, dasselbe Protokollwort, Exit 0, dieselben
25 Fälle, dieselben 22 Dateien, dieselbe 324-B-Berichtdatei): dieselbe Zeile, dasselbe Ergebnis. Der
umbaute Spielstand ist auf beiden Plattformen identisch (17 249 403 B, SHA256
`8657A3D1BA907495B1935E816533A094B7109DECA2E5FD6572F8391934CEA3D0`).

Die 2 gemeldeten Zeilenenden-Gruppen sind die Gruppen-JSON und die `.sbpcfg`-Kopie: der Kern schreibt
`json::line_break()` bzw. übernimmt die Sidecar-Bytes – auf Windows CRLF, auf Linux LF.

### 2.3 Was die gemeinsamen Suiten **nicht** prüfen dürfen

`cli-test.ps1`, `batch-test.ps1`, `roundtrip-test.ps1` und `groups-test.ps1` waren die **gemeinsamen**
Suiten: `parity-check.ps1` (heute außerhalb des Repos) fuhr jede von ihnen mit der C#-EXE **und** der
Rust-EXE und verglich die
Konsolenausgabe Zeile für Zeile. Ein Fall, den nur eine der beiden Fassungen kennt, erschiene dort als
Abweichung, obwohl beide richtig arbeiten. **Rust-eigene Optionen** – bisher `--report` (§4.16) – stehen
deshalb **nicht** in den gemeinsamen Suiten, sondern in `#[test]`-Funktionen in `crates\cli\src\main.rs`
und in einem nachgemessenen Einzellauf. Eine Option wandert erst dann in die Suiten, wenn die C#-Fassung
denselben Befehl kennt – das C#-Repo ist geschlossen, also: nicht. **Rust-eigene Optionen dürfen dagegen
in `tools\crossos-check.ps1`** (und nur dort): diese Suite vergleicht Rust gegen Rust, nicht gegen C# –
`--report` ist dort seit 2026-12-12 als Fall vertreten (§2.2).

---

## 3. Werkzeuge

| Skript | Parameter | Zweck |
|---|---|---|
| `tools\sbp-inspect.ps1` | `-Path <datei.sbp>` | Strukturprüfung **ohne** das Rust-Tool: Kopf bis EOF, Chunkgrößen (inkl. duplizierter Größenfelder), `fullSize`/`objectHeadersSize`/`allObjectsSize`/Blob-Walk, Mk-Zählung im Body, „unbekannte Stufen 7..9", `ERGEBNIS: Struktur-Prüfung OK` + Exit-Code |
| `tools\sbp-diff-body.ps1` | `-PathA`, `-PathB`, `-Show <n>` | Bodies entpacken und Byte für Byte vergleichen; klassifiziert Abweichungen („nur Stufen-Ziffern" vs. echte Eingriffe) |
| `tools\roundtrip-test.ps1` | `-Blueprint`, `-Tool`, `-Out` | 5 Rundläufe (`-1/+1`, `-1/+1 --no-pipes`, `-3/+3`, `+2/-2`, `-10/+10`), jeweils mit `--validate`, danach Body-Diff; erwartet `identisch`, `anders` (bewusster Rohr-Fall) oder `stufen`; jeder Fall räumt die Ergebnisse des Falls zuvor weg |
| `tools\cli-test.ps1` | `-Blueprint`, `-Tool`, `-Out`, `-Full` | 29 Fälle / 32 Prüfungen: 22 Aufrufformen inkl. Fehlerfälle (Exit 0/1/2), 5 Sprachfälle (`--lang en`, `--lang=en`, ungültige Sprache), `SBPUPDOWNGRADE_LANG`, zwei Fälle „kaputte Datei" (deutsch + englisch) mit Pflicht zur **Erklärungszeile**, `--version` und `-V` (Exit 0, Ausgabe `sbpupdowngrade 0.9.1`) |
| `tools\batch-test.ps1` | `-Blueprint`, `-Tool`, `-Work`, `-Full` | 10 Stapelszenarien (11 Aufrufe) / 29 Prüfungen: `info <verzeichnis>`, Unterordner, `.sbpcfg`, `--dry-run`, `--no-recursive`, Fehlerisolierung, Ziel-ist-Quelle, zwei Quellen → ein Ziel, `--no-overwrite`, `--in-place`, `-o`-Verbot |
| `tools\groups-test.ps1` | `-Save`, `-Blueprint`, `-Tool`, `-Out` | **68 Prüfungen** Gruppierung über die CLI, stets an einer **Kopie** des eingefrorenen Spielstands (§4.8) |
| `tools\crossos-check.ps1` | `-Blueprint`, `-WindowsTool`, `-LinuxTool`, `-LinuxBuild`, `-Wsl`, `-Save`, `-Log` | Windows-EXE gegen Linux-Binary, 25 Fälle in zwei Phasen (§2.2) |
| `parity-check.ps1` (außerhalb des Repos) | `-Blueprint`, `-CsTool`, `-RustTool`, `-Save`, `-Case`, `-Log` | letzter Stand: C#-EXE gegen Rust-EXE über vier Suiten, Ausgaben + Datei-Hashes (§2.1) |
| `tools\publish.ps1` | `-Target windows,linux,linux-static`, `-Component cli,gui`, `-Check` | Einzeldateien bauen (Cargo bzw. `cargo zigbuild`), die **reine Anwenderdoku** (`README.md` + `README.en.md`) und die zwei Fenstersfotos in `screenshots\` daneben legen – die tiefergehende Doku aus `docs\` bleibt im Repository (§4.10, §4.26), `-Check` prüft jede Datei (Hilfedurchlauf bei der Kommandozeile, `ldd`-Messung bei der Oberfläche; Oberfläche auf `linux-static` ausgelassen) |
| `tools\docs-check.ps1` | `-Project` (Standard: Projektordner) | **Doku-Frische**: Banner + `Stand:` in jeder `docs\*.md`, `AGENTS.md`, `README.md`, `README.en.md`, `README-Repo.md`, `README-Repo.en.md` (die Root-Dateien ohne Banner, aber mit Zeiger auf `docs\README.md`), Stand nicht älter als die letzte Quellenänderung (Quellscan rekursiv über `*.rs`, `*.toml`, `*.ps1`, ausgenommen `target\|publish\|.git\|.vs\|bin\|obj\|TestResults`), Vollständigkeit der Dateimap in `AGENTS.md`, Doku-Index, Querverweise, keine Testartefakte im Projektordner |
| `tools\clone-test.ps1` | `-Repo`, `-Clone`, `-Save`, `-Log` | **Klon-Nachweis** (§9): `git clone` in einen Zielordner, SHA256 der Testdateien Original ↔ Klon, `.gitattributes`-Wirksamkeit (`git check-attr`), Zeilenenden- **und BOM-Prüfung** aller Textdateien (Bytes gelesen, nicht Text), Bau im Klon ohne Warnungen, danach Rundlauf-, CLI-, Gruppen- und Doku-Check **im Klon**; erwartet Exit 0 und `ERGEBNIS: Klon-Nachweis OK` |
| `gui-test.ps1` (außerhalb des Repos) | `-Blueprint`, `-Gui`, `-Cli`, `-Work`, `-Save`, `-Screenshot`, … | **Suite aus dem C#-Projekt** (119 Prüfungen, UI-Automation). Standardziel war der C#-Debug-Bau `Wpf\bin\Debug\net10.0-windows\SbpUpDowngrade.Gui.exe`; sie brauchte das C#-Projekt und war der **Maßstab** der Rust-Oberfläche – Protokoll §4.12 |
| `tools\gui-test-rs.ps1` | `-Blueprint`, `-Gui`, `-Cli`, `-Work`, `-Save`, `-Shot` | **Suite der Rust-Oberfläche** (192 Prüfungen ohne `-Shot`, 194 mit Foto-Zweig; UI-Automation): fährt `target\release\sbpupdowngrade-gui.exe` über die Bedienungsnamen (`TargetBox`, `FilterBox<Spalte>`, `FileSelectCheckBox`, `RunButton`, …); Abschnitte: Startwerte, Demobaupläne, zwölf Spaltenfilter, Kopf-/Zeilenhäkchen, Umwandeln mit Abwahl, **Bytevergleich GUI gegen CLI**, Gruppen holen/einsetzen, Neulesen, Sprachwechsel, Breiten ziehen und merken, Abwahl über Starts, Foto – Protokoll §4.13 |
| `tools\icon-aus-png.ps1` | `-Png`, `-Rust`, `-Seite`, `-Alpha deckend\|unverandert`, `-Grundfarbe` | **Icon-Quelltext legen**: liest `assets\SbpUpDowngrade-32.png` (System.Drawing, Windows) und schreibt die RGBA-Pixel als `crates\gui\src\icon.rs`, damit der Bau keine Bildbibliothek braucht; malt durchsichtige Pixel über die Grundfarbe und setzt Alpha auf 255 (§4.21) |
| `tools\icon-nachweis.ps1` | `-Gui`, `-Ziel`, `-Vorbild`, `-Bild`, `-MinTiefe`, `-MinAnteil`, `-MinNah`, `-MinHell`, `-MinLeuchtkraft` | **Fenstericon nachweisen** (Windows): `WM_GETICON` (groß/klein) → `GetIconInfo` → `DrawIconEx` in ein 32-Bit-Speicherbild, dann Kantenlänge, nicht schwarze Pixel und Farbtreffer gegen das Vorbild; wörtliche Farbton-Treffer nur bei unveränderter Kantenlänge, sonst Hellanteil und hellster Pixelwert; 7 bis 10 Prüfungen, Exit 0/1/2 (§4.21) |

Alle Prüfskripte zeigen als Standard-Tool auf `target\release\sbpupdowngrade.exe` (der GUI-Test auf die
C#-WPF-EXE) und arbeiten in `T:\TEMP\opencode\sbpupdowngrade-test`, `…\sbpupdowngrade-cli`,
`…\sbpupdowngrade-batch`, `…\sbpupdowngrade-groups` sowie in den Vergleichsgrundordnern
`…\parity-<HHmmss>` und `…\crossos-<HHmmss>`. Im Repository-Ordner `test\` liegen `4x Mixer Mk6.sbp` und
`4x Mixer Mk6.sbpcfg` – `.gitignore` hält generierte `… [MkN].sbp` / `… [MkN].sbpcfg` und `*.sbp.bak`
zusätzlich draußen. Der Gruppen- und der C#-Oberflächentest arbeiten mit dem **eingefrorenen
Referenz-Spielstand** `T:\TEMP\opencode\sfresearch\savtest\sample.sav` (147 Baupläne) und immer mit
einer **Kopie** davon (`-Save`): der echte Spielstand wird von keinem Skript angerfasst.

```powershell
Set-Location <projektordner>
cargo build --release                                              # target\release\sbpupdowngrade.exe

pwsh -NoProfile -File tools\roundtrip-test.ps1 *> T:\TEMP\opencode\roundtrip-test.txt
pwsh -NoProfile -File tools\cli-test.ps1       *> T:\TEMP\opencode\cli-test.txt
pwsh -NoProfile -File tools\batch-test.ps1     *> T:\TEMP\opencode\batch-test.txt
pwsh -NoProfile -File tools\groups-test.ps1    *> T:\TEMP\opencode\groups-test.txt
pwsh -NoProfile -File tools\crossos-check.ps1  *> T:\TEMP\opencode\crossos-check.txt
pwsh -NoProfile -File tools\crossos-check.ps1  *> T:\TEMP\opencode\crossos.txt
pwsh -NoProfile -File tools\sbp-inspect.ps1 -Path 'test\4x Mixer Mk6.sbp'
pwsh -NoProfile -File tools\sbp-diff-body.ps1 -PathA 'test\4x Mixer Mk6.sbp' -PathB '4x Mixer Mk6 [Mk6].sbp' -Show 3
pwsh -NoProfile -File tools\docs-check.ps1     # Doku-Frische, nach jeder Änderung
pwsh -NoProfile -File tools\icon-nachweis.ps1 -Gui target\release\sbpupdowngrade-gui.exe   # Fenstericon (§4.21)
```

`-Tool` ist bei allen Suiten der Drehpunkt: `-Tool <beliebige EXE>` fährt dieselben Fälle gegen ein
anderes Programm (so arbeitete der C#-Vergleich, §2.1). Ein Linux-Binary kann auf Windows nicht aufgerufen
werden – die Linux-Seite prüft deshalb `tools\crossos-check.ps1`, das die Fälle als Shell-Skript
durch WSL laufen lässt.

`*>` statt `>`: PowerShell legt Fehlermeldungen des Kindprozesses in den **Fehlerstrom**, `*>` sammelt
beide Ströme im Protokoll, sonst fehlen in der Datei gerade die interessanten Zeilen.

---

## 4. Letzter kompletter Lauf (2026-12-12)

### 4.1 Builds (`cargo`, Exit 0)

```
cargo build          (Debug)          warning-Zeilen im Protokoll: 0            Exit 0
cargo build --release                 warning-Zeilen im Protokoll: 0            Exit 0
cargo test -p sbpupdowngrade-core -p sbpupdowngrade-cli            65 Prüfungen, 0 Fehler   Exit 0
   crates\core\src  (Bibliothek)              48 bestanden, 0 failed, 0 ignored
   crates\core\tests\bauplan_pruefung.rs       6 bestanden
   crates\cli  (Testmodul in main.rs)         11 bestanden
cargo test -p sbpupdowngrade-gui                                   52 Prüfungen, 0 Fehler   Exit 0
   crates\gui\src  rows.rs 10 · table.rs 14 · settings.rs 10 · app.rs 5 · strings.rs 6 · icon.rs 4 · bild.rs 3
cargo test --workspace                                            129 Prüfungen, 0 Fehler   Exit 0
cargo clippy --workspace --all-targets          0 Meldungen (Kern, CLI, Oberfläche)   Exit 0
```

Protokolle dieses Laufes: `T:\TEMP\opencode\cargo-test-9.txt` (10 + 48 + 5 + 40, Stand vor dem
Bildnachweis-Zweig), dann `T:\TEMP\opencode\cargo-test-workspace-bild.log` (10 + 48 + 5 + 43, Stand vor
dem Fenstericon) und die Läufe mit Fenstericon: `T:\TEMP\opencode\cargo-test-icon.log`,
`cargo-test-docs.log` und nach der LF-Korrektur des Icon-Quelltextes `gui-unitteste-icon-lf.log`
(alle je 10 + 48 + 5 + 52 = 115 Prüfungen, Exit 0), Stilprüfungen `clippy-icon.log` und `clippy-docs.log`
ohne Meldung. Nach der Standard-Gegenprobe (§4.23) zählte der Workspace 11 + 48 + 6 + 52 = **117**
(`cargo-test-validate.log`, `cargo-test-validate2.log`, Exit 0) und `clippy-validate.log` bleibt ohne
Meldung; die Zahlen oben sind dieser Stand. Seit den Dateiressourcen-Prüfungen (§4.26)
zählt der Workspace 11 + 48 + 6 + 52 + 12 = **129**.
Die Suiten danach: §4.2–§4.9, Oberflächen-Suite §4.13, Fenstericon-Nachweis §4.21. Der **Schlussabgleich
auf dem committeten Stand `9adcf75`** – Klon-Nachweis, alle vier Kommandozeilen-Suiten, Parität gegen C#,
Cross-OS über glibc und musl, Fenstersuite ohne und mit Foto-Zweig, Veröffentlichung und Doku-Check –
steht als Tabelle in §4.22.

Die Einzelprüfungen (§4.15) und der Clippy-Aufräumlauf sind neu: zuvor meldete
`cargo clippy --all-targets` **29 rein stilistische Meldungen** (28 Kern, 1 CLI; später auch 4 in
`crates\gui\`) und `cargo test` prüfte nichts. Aufgeräumt ist das in einem eigenen Commit
(`4a77423`) – rein stilistisch, ohne Logikänderung, danach erneut über alle Suiten abgesichert
(§4.2–§4.9, §4.13).

Rust-Werkzeuge: `rustc` / `cargo` 1.100.1, `cargo-zigbuild` mit zig 0.14.1 (Linux-Zielbauten).

### 4.2 Rundlauf-Test (`T:\TEMP\opencode\roundtrip-test.txt`, Exit 0, 5/5 Fälle OK)

```
===== Rundlauf -1 dann +1  (erwartet: identisch) =====
Byte-Abweichungen im Body: 0 / 764919
Alle Abweichungen sind Mk-Stufen-Ziffern: True
ERGEBNIS: Body identisch                                     OK

===== Rundlauf -1 dann +1 (Extras: --no-pipes) =====
Byte-Abweichungen im Body: 0 / 764919                        OK   (Rohre bleiben unberührt)

===== Rundlauf -3 dann +3  (erwartet: identisch) =====
Byte-Abweichungen im Body: 0 / 764919                        OK

===== Rundlauf +2 dann -2  (erwartet: anders) =====
ERGEBNIS: UNTERSCHIEDLICHE BODY-LAENGE                       OK
   (absichtlich: die Rohre wechseln beim -2 von Mk2 auf Mk1 und bleiben dort)

===== Rundlauf -10 dann +10  (erwartet: stufen) =====
Byte-Abweichungen im Body: 28 / 764919
Alle Abweichungen sind Mk-Stufen-Ziffern: True
ERGEBNIS: nur Stufen-Ziffern unterschieden sich              OK
```

Der Grenz-Fall `-10/+10` bleibt bei Mk1 bzw. Mk6 stehen – deshalb sind danach 28 Bytes anders,
**ausschließlich** Stufen-Ziffern. Der Fall `+2/-2` meldet bewusst eine andere Body-Länge: die
Rohr-Umbenennung Mk2 → Mk1 ist längenändernd und die Rückkehr auf Mk2 bleibt aus.

**Nachgemessen, weil die Doku das früher anders schrieb:** eine Stufengrenze erzeugt für sich **keine**
Warnung. `publish\windows\sbpupdowngrade.exe "4x Mixer Mk6.sbp" +10 --dry-run` meldet als einzige
Warnung `Desc_AluminumPlate: 4 nach Geometrie erwartet, im Header stehen nur 2 – 2 verschoben.`, bei
`-10 --dry-run` zusätzlich `Desc_FicsiteMesh: 156 … nur 147 – 147 verschoben.` und `Desc_Rotor: neuer
Posten im Header (4 für Rohrpumpe Mk2→Mk1).` – also ausschließlich Kostenwarnungen. Die Begrenzung
selbst gibt nichts aus: nachgesehen in `crates\core\src\belts.rs`, `pipes.rs`, `inspector.rs` und in
der C#-Fassung `BeltCatalog.cs`, `PipeCatalog.cs`, `Inspector.cs`. Dazu die jetzt einheitliche
Sprachregelung: Rohre **bleiben** bei Mk2, bei `-N` **wechseln** sie auf Mk1 – „klemmen" heißt hier
nichts mehr (Regel in `AGENTS.md`, Doku-Regel). Nach der Wörterbuch-Änderung im Prüfskript
(`tools\roundtrip-test.ps1`, nur ein Kommentar) sind die vier Suiten erneut gegen die C#-Fassung gefahren:
`T:\TEMP\opencode\parity-klemmen.log` – cli 159 / 159, Stapel 117 / 117, Rundlauf 354 / 354, Gruppen
90 / 90 Ausgabezeilen, je **0 Abweichungen**, „Vergleich: Rust und C# gleich".

### 4.3 Body-Diff im Umbaufall (`tools\sbp-diff-body.ps1`)

```
A = 4x Mixer Mk6.sbp          Body 764919 Bytes (Dateikopf bis 4644)
B = 4x Mixer Mk6 [Mk5].sbp    Body 761622 Bytes (Dateikopf bis 4554)
ERGEBNIS: UNTERSCHIEDLICHE BODY-LAENGE          (Exit 1)
```

Bei ungleichen Body-Längen bleibt das Werkzeug bei dieser Aussage – die Fein-Klassifizierung
(„nur Stufen‑Ziffern" gegen echte Eingriffe) läuft nur bei gleichen Längen, also in den Rundläufen
aus §4.2. Die Größenverschiebung selbst ist damit gegengeprüft: `sbpupdowngrade info` meldet
**Objektkopf 197 910 B** (Original) gegen **196 014 B** (Mk5‑Fassung), und
`tools\sbp-inspect.ps1` liest in der Mk5‑Datei `headers end at 196022 expected 196022`,
`allObjectsSize=565596`, `object walk end=761622` – im Original sind es 197 918 / 566 997 / 764 919,
jeweils `ERGEBNIS: Struktur-Prüfung OK`. Der Längenunterschied von 3 297 B kommt allein von der
Rohr‑Klassenumbenennung `Build_PipelineMK2` → `Build_Pipeline` (kürzerer Name, 76 Rohre).

### 4.4 Strukturprüfung (`tools\sbp-inspect.ps1`), Exit 0 für alle Varianten

```
headers end at 197918 expected 197918 headersOk=True
allObjectsSize=566997 objectCount=803
object walk end=764919 sizesOk=True bodyEndOk=True
     2 x Build_ConveyorBeltMk5_C
    17 x Build_ConveyorBeltMk6_C
    11 x Build_ConveyorLiftMk6_C
  Mk5 : Belt 28, Lift 0
  Mk6 : Belt 234, Lift 149
  Recipe_*Mk5 im Body: 4    Recipe_*Mk6 im Body: 56
unbekannte Stufen 7..9: 0
ERGEBNIS: Struktur-Prüfung OK
```

Geprüft damit: Original, `… [Mk6].sbp`, `… [Mk4].sbp`, `… [Mk1].sbp`.

### 4.5 CLI-Test (`T:\TEMP\opencode\cli-test.txt`, Exit 0, 27 Fälle / 30 Prüfungen OK)

| Block | Fälle (erwarteter Exit-Code) |
|---|---|
| Anzeigen | `info` (0), `info` Rohr-/Pumpen-Katalog (0), `info --validate` (0, Blob-Prüfung), `info --verbose` (0, Kostenliste), `info --dump 13` (0, `mSplineData`) |
| Umbau | `+2` Standardname (0), `+2 --dry-run` (0), `-2 --validate` (0), `-10` → `[Mk1]` (0), `+10` → `[Mk6]` (0), `-M` Platzhalter für `-1` (0), `-1 --no-pipes` (0), `-1 --keep-cost` (0), `-o eigene Zieldatei` (0, `custom.sbpcfg`), `+1 --in-place` (0, `.sbp.bak`) |
| Fehler | `Delta 0` (2), `Delta ++` (2, „ist keine Zahl"), fehlende Datei (2, „Datei nicht gefunden"), `--quatsch` (2, „Unbekannte Option"), `-o` ohne Dateinamen (2) |
| Hilfe | ohne Argumente → **1** mit `Verwendung:` (Benutzung ohne Argument ist ein Nutzungsfehler), `--help` → **0** |
| Sprache | `info --lang en` (0, „Pipes by mark"), `--help --lang en` (0, „Usage:"), `--lang=en` (0), Fehler englisch (2, „Error:"), `--lang russisch` (2), `SBPUPDOWNGRADE_LANG=en` ohne `--lang` (Meldung englisch) |
| Fehlererklärung | absichtlich gekipptes Byte in einer Chunk-Datei: Exit ≠ 0, `Fehler:` **und** eingerückte Erklärungszeile (7 Leerzeichen) – deutsch **und** englisch je ein Fall |

Der Dateiendblock des Protokolls zeigt, was im Testordner entstanden ist (unter anderem `kaputt.sbp`,
47 295 B – die absichtlich beschädigte Kopie, an der die Fehlererklärung geprüft wird).

### 4.6 Stapel-Test (`T:\TEMP\opencode\batch-test.txt`, Exit 0, 10 Szenarien / 29 Prüfungen OK)

Die Suite ruft das Werkzeug **11 Mal** auf (das `--no-overwrite`-Szenario prüft einen ersten und
einen zweiten Durchlauf) und zählt 29 Einzelprüfungen.

| Szenario | Was geprüft wird |
|---|---|
| `info <verzeichnis>` | Exit 0, alle drei Blueprints aufgelistet (zwei oben, einer im Unterordner) |
| Verzeichnis `+1` | drei Ergebnisse, Unterordner mitgenommen (`unterordner\C [Mk6].sbp`), `.sbpcfg` mitgenommen, Zielname trägt die Stufe |
| `+1 --dry-run` | schreibt **keinen** Blueprint, Unterordner bleibt unverändert |
| `-1 --no-recursive` | nur oberste Ebene bearbeitet (2), Unterordner unberührt (1) |
| kaputte Datei im Stapel | Exit **2**, aber die drei guten Blueprints sind geschrieben (Fehlerisolierung) |
| Zielname ist selbst eine Quelle | `A [Mk6].sbp` bleibt byte-gleich (Hash vorher/nachher), andere Dateien trotzdem geschrieben |
| zwei Quellen → ein Zielname | beide Quelldateien vorhanden, `A [Mk6].sbp` nur einmal geschrieben |
| `--no-overwrite` | Exit 0 trotz Überspringen, vorhandenes Ergebnis unverändert, zählt als „übersprungen" |
| `--in-place` | `.sbp.bak` daneben, keine `[MkN]`-Kopie |
| `-o` bei Verzeichnis | Exit 2 („nicht möglich") |

### 4.7 Doku-Frische (`tools\docs-check.ps1`, Exit 0)

```
Projekt       = <projektordner>
Quellen       = 51 Dateien (Code + Projektdateien + Prüfskripte)
  ProjectRoot 1 / crates\cli 1 / crates\cli\src 1 / crates\core 1 / crates\core\examples 1
  crates\core\src 20 / crates\core\tests 1 / crates\gui 1 / crates\gui\src 9 / tools 15
letzte Quellenänderung: 2026-12-12 10:08  (docs-check.ps1)
--- Doku-Dateien ---
  docs\belts-and-costs.md    Stand 2026-12-12    311 Zeilen
  docs\blueprint-format.md   Stand 2026-12-12    439 Zeilen
  docs\blueprint-groups.md   Stand 2026-12-12    289 Zeilen
  docs\gui-and-batch.md      Stand 2026-12-12    519 Zeilen
  docs\README.md             Stand 2026-12-12    487 Zeilen
  docs\status.md             Stand 2026-12-12    591 Zeilen
  docs\testing.md            Stand 2026-12-12   2261 Zeilen
  AGENTS.md                  Stand 2026-12-12    664 Zeilen
  README.md                  Stand 2026-12-12    282 Zeilen
  README.en.md               Stand 2026-12-12    277 Zeilen
  README-Repo.md             Stand 2026-12-12    197 Zeilen
  README-Repo.en.md          Stand 2026-12-12    190 Zeilen
jüngstes Stand-Datum = 2026-12-12
--- Querverweise ---   141 Markdown-Links geprüft, keiner ins Leere
--- Bildverweise ---   2 Bildverweise geprüft
--- Projektordner ---  generierte .sbp im Projektordner: 0,  Test-Blueprints: 2
ERGEBNIS: Doku-Prüfung OK
```

Auszug aus `T:\TEMP\opencode\docs-check-67.log` (der Lauf direkt nach dem letzten Doku-Hand, bestätigt von
einem zweiten identischen Lauf). Geprüft werden zwölf Doku-Dateien: die sieben Dateien in
`docs\`, `AGENTS.md` und die vier README-Dateien – seit der Aufteilung also die reine Anwenderdoku
`README.md` / `README.en.md` und die Repo-Doku `README-Repo.md` / `README-Repo.en.md`. Von allen zwölf
verlangt der Prüfer ein Banner mit Stand-Datum (deutsch `Stand:`, englisch `As of:`), dass der Stand
nicht älter ist als die letzte Quellenänderung und dass kein Link ins Leere zeigt. Dazu die
**Bildverweise**: jedes `![…]` in diesen Dateien muss eine echte Datei treffen – die beiden Treffer sind
`screenshots/oberflaeche-de.png` in `README.md` und `screenshots/oberflaeche-en.png` in `README.en.md`.
Die Zeilenzahlen gehören zum Stand dieses Protokolls und ändern sich mit jeder Doku-Änderung.

Der Quellscan ist auf `*.rs`, `*.toml`, `*.ps1` gestellt (C#-Endungen wären hier blind) und schließt
`target\`, `publish\`, `.git\`, `.vs\`, `bin\`, `obj\`, `TestResults\` aus. Die AGENTS-Schleife prüft,
dass **jede** quell-relevante Datei in der Dateimap von `AGENTS.md` vorkommt – deshalb muss eine neue
`.rs`-Datei dort eingetragen werden.

### 4.8 Gruppen-Test (`tools\groups-test.ps1`, Exit 0, 68/68 Prüfungen OK)

Die Suite arbeitet ausschließlich an einer **Kopie** des eingefrorenen Referenzspielstands
(`sample.sav` → `T:\TEMP\opencode\sbpupdowngrade-groups\save.sav`, 147 Baupläne in 10 Gruppen /
26 Untergruppen) und einem Ordner mit Namenskopien der Baupläne; der Originalspielstand wird nach
Lese-/Schreibläufen auf Unverändertheit geprüft.

| Block | Prüfungen | Geprüfte Punkte |
|---|---|---|
| `groups-extract` | 6 | Exit 0, Gruppen-Datei geschrieben, Meldung nennt Gruppen und Baupläne, 147 Blueprint-Namen passen genau zu den Dateien, Referenzspielstand unverändert |
| unverändertes `groups-apply` | 4 | Spielstand bleibt byte-gleich (kein Schreibvorgang, keine Sicherung), `groups-list` zeigt Gruppen und Untergruppen |
| geändert | 11 | Eintrag verschoben (`Zug/Gleise → Zug/Bahnhof`), `.bak` daneben, Gruppen-Datei bleibt unangetastet, Eintrag umbenannt (`renamed`), UTF-16-Name bleibt erhalten, Gespenstname ohne `.sbp` wird übergangen, gelöschte Datei bleibt als Save-Eintrag stehen, erneutes `groups-extract` zeigt die neue Gruppierung |
| im Spielstand (`-o`/ inplace) | 3 | Umbau in eine neue Datei, `.bak`-Ablauf: eine bereits vorhandene `.bak` wird **nicht** überschrieben (zeitgestempelte Sicherung) |
| `--prune-missing` | 5 | entfernt nur Save-only-Einträge; Weigerung bei leerem Blueprint-Ordner |
| Umwandlung trägt in die Gruppe ein | 7 | `+1` mit Gruppen-Aktualisierung: Eintrag heißt danach `… [MkN]`, `renamed[]` nennt den alten Namen, aus dem **Unterordner** heraus ebenso (Datei ohne Eintrag wird eingesortiert, der neue Name erbt deren Untergruppe, auch nach dem Löschen der Quelldatei), `--no-groups` lässt die Gruppen-Datei byte-gleich |
| `groups-sync` einsortieren | 18 | Gruppen-Datei **eines höheren Ordners** wird gefunden und benutzt (Unterordner ohne eigene Datei, auch über `T:\…`-Umwege), zwei fehlende Dateien landen in der Sammelgruppe `Neu` – eine unter `ohne Ordner`, eine unter `Kleinteile` (Ordnername **relativ zum aufgerufenen** Blueprint-Ordner), bestehender Eintrag bleibt unverändert, Datei **außerhalb** des aufgerufenen Ordners wird übergangen, vom obersten Ordner aus aufgerufen kommen auch deren Namen dazu, zweiter Lauf sortiert **nichts** Neues ein (`0 einsortiert`), ohne Gruppen-Datei im Ordner und darüber: Exit 2 mit Erklärung |
| Fehlerfall | 14 | `--save`-Datei statt Ordner, unbrauchbarer Spielstand (kein Kopf), fehlender Ordner – jeweils Exit 2 **mit** `Ursache:`-Zeile; `--save`-Ordnersuche nimmt den neuesten Spielstand; `--help` (DE und EN) nennt die vier Gruppenbefehle |

Gegenerweis ohne Rust- und ohne C#-Beteiligung: der Node-Parser
`T:\TEMP\opencode\sfresearch\savtest\verify-save.cjs` liest denselben Spielstand unabhängig
(`Gruppen 10  Blueprints 147`, 0 Warnungen), und `savtest\compare-groups.ps1` stellt seine Liste der
Gruppen-Datei gegenüber:

```
Referenz : 10 Gruppen, 26 Untergruppen, 147 Blueprints
Werkzeug : 10 Gruppen, 26 Untergruppen, 147 Blueprints (Datei: 147)
Gruppen (Name, Icon, Priorität) identisch
Untergruppen und Blueprintnamen identisch
ERGEBNIS: Gruppen-Datei stimmt mit der Referenz überein.
```

Der **Spielstand-Gegenbeweis** zwischen den beiden Implementationen: nach `groups-apply` sind C#- und
Rust-Spielstand strukturell gleich – 2 273 Chunks, entpackter Leib 297 907 408 B, Body-SHA256
`C1E6E61EC1593E3318E544EB52BFFA395ED7428A3253277806852CA1511DFD45` – protokolliert vom C#-Vergleich
(§2.1).

### 4.9 Vergleichsläufe (Protokolle)

| Lauf | Grundordner | Ergebnis |
|---|---|---|
| `parity-check.ps1` (C# gegen Rust, Stand mit `--report`) | `T:\TEMP\opencode\parity-014757` | 4 Suiten, je 0 Datei- und 0 Ausgabeabweichung → `Vergleich: Rust und C# gleich` (Zeilen: CLI 159/159, Stapel 117/117, Rundlauf 354/354, Gruppen 90/90) |
| `crossos-check.ps1` (gnu, Stand mit `--report`, 25 Fälle) | `T:\TEMP\opencode\crossos-report2-021240` | `Dateien: Windows 22 / Linux 22, Abweichungen: 0, davon nur Zeilenenden (CRLF/LF): 2`, Berichtdatei auf beiden Seiten 324 B |
| `crossos-check.ps1 -LinuxBuild musl` (Stand mit `--report`, 25 Fälle) | `T:\TEMP\opencode\crossos-musl-cli2-021331` | dieselbe Zeile, dasselbe Ergebnis |

Beide Läufe brauchen den **freigegebenen** Referenz-Spielstand und schreiben ausschließlich nach
`T:\TEMP\opencode\`.

### 4.10 Veröffentlichen (`tools\publish.ps1`, Exit 0)

```powershell
pwsh -NoProfile -File tools\publish.ps1                              # Kommandozeile, alle drei Ziele
pwsh -NoProfile -File tools\publish.ps1 -Target linux -Check         # nur Linux-Fassung, mit Testlauf
pwsh -NoProfile -File tools\publish.ps1 -Component cli,gui -Check    # Kommandozeile + Oberfläche
```

| Ausgabe | Datei | Größe | Bauweg |
|---|---|---|---|
| `publish\windows\` | `sbpupdowngrade.exe` | 1 384 448 B | `cargo build --release -p sbpupdowngrade-cli --target x86_64-pc-windows-msvc` |
| `publish\windows\` | `sbpupdowngrade-gui.exe` | 8 618 496 B | `cargo build --release -p sbpupdowngrade-gui --target x86_64-pc-windows-msvc` |
| `publish\linux\` | `sbpupdowngrade` | 1 287 928 B | `cargo zigbuild --release -p sbpupdowngrade-cli --target x86_64-unknown-linux-gnu` |
| `publish\linux\` | `sbpupdowngrade-gui` | 13 223 688 B | `cargo zigbuild --release -p sbpupdowngrade-gui --target x86_64-unknown-linux-gnu --features wayland` |
| `publish\linux-static\` | `sbpupdowngrade` | 1 289 776 B | `cargo zigbuild --release -p sbpupdowngrade-cli --target x86_64-unknown-linux-musl` (vollständig statisch, läuft ohne distro-eigene Laufzeit) |

Die **Oberfläche** wird für `linux-static` **ausgelassen**: eine vollständig statisch gebundene Datei
kann die Fenster-Bibliotheken nicht laden (gemessen: `NoWaylandLib`, X11-Seite: „Dynamic loading not
supported“ – §4.14). Für Linux ist `publish\linux\` die brauchbare Oberflächen-Datei; die
**Kommandozeile** läuft dagegen auf allen drei Zielen.

Jeder Zielordner enthält neben den Binaries die **reine Anwenderdoku**: `README.md` und
`README.en.md` aus dem Projektordner, dazu der Ordner `screenshots\` mit den zwei Fenstersfotos
(`oberflaeche-de.png`, `oberflaeche-en.png`), die diese READMEs inline zeigen – die Bildpfade sind
relativ, darum muss `screenshots\` daneben stehen. Die tiefergehende Doku im Ordner `docs\` wird
**nicht** mehr mitgelegt (AGENTS.md Doku-Regel); das `docs\` einer früheren Veröffentlichung räumt
`tools\publish.ps1` beim Legen weg, und die Endkontrolle verlangt darum „kein docs-Ordner in
publish\<ziel>“. Nachgemessen im Lauf `publish-lf-24.log` mit der Kontrolle
`T:\TEMP\opencode\publish-endkontrolle.ps1`: **17 Dateien** unter `publish\` (fünf Programmdateien,
je Ziel `README.md` 17 137 B und `README.en.md` 16 009 B, je Ziel die zwei Bilder
`oberflaeche-de.png` 400 677 B und `oberflaeche-en.png` 387 164 B), **0** davon im `docs\`,
„Bildkopien verglichen: 6“, „Doku-Kopien abweichend: 0“; die fünf Programmdateien sind bytegleich mit
dem früheren Lauf `publish-lf-22-hashes.txt` (SHA256-Vorspannen `F654D5DB53A713F2`,
`6BB1A1231A288AD5`, `61DC86BDACBEEBAD`, `E466BCCDA58797B2`, `2FCEC92E95180D62`). Ein dritter Neubau
desselben Tages, `T:\TEMP\opencode\publish-lf-25.log` (Exit 0, 32 Protokollzeilen, Hash-Snapshot
`publish-lf-25-hashes.txt` mit 17 Einträgen), meldet „Binärunterschiede 24 gegen 25: 0" bei genau denselben
fünf Vorspannen und ebenfalls keine Datei aus `docs\`; die Endkontrolle dazu (`publish-endkontrolle-25.log`)
sagt „Programmdateien verglichen: 5", „Bildkopien verglichen: 6" und „Doku-Kopien abweichend: 0". Die Linux-Binaries sind
`ELF 64-bit LSB pie executable … stripped` (glibc) bzw.
`… statically linked, stripped` (musl).

`-Check` ruft jede Kommandozeilen-Ausgabe einmal auf und verlangt den Hilfetext (nach der
`--report`-Zeile **41 Zeilen**, gemeldet als `Prüflauf: 41 Zeilen Hilfe, erste Zeile: Verwendung:`). Die
Oberfläche wird im Prüflauf **nicht gestartet** (ein Fenster ohne Bildschirm hängt) – stattdessen
meldet das Skript die Fenstersuite (`tools\gui-test-rs.ps1`) und, auf Linux, was die Datei wirklich
an Bibliotheken bindet (`ldd`): die glibc-Fassung bindet **4** Bibliotheken (libc, libm, libpthread,
libdl), **0 fehlen**; die musl-Fassung ist vollständig statisch (**0** gebundene Bibliotheken).
Fenster-Bibliotheken (X11 oder Wayland, EGL, `libxkbcommon-x11`) werden von egui/eframe erst zur
Laufzeit geladen – dazu §4.14. Letzter **Neubau** mit beiden Bauteilen: der Stand mit den breiten
Pfadfeldern (§3.3 in [gui-and-batch.md](gui-and-batch.md), `T:\TEMP\opencode\publish-lf-22.log`, der
Abschlusslauf `publish-lf-24.log` und der danach auf derselben Quelle gefahrene `publish-lf-25.log`, alle
Exit 0, **bytegleiche** Programmdateien, 2026-12-12). Davor der
Neubau auf dem Stand mit Gegenlesen als Standard (§4.23, `publish-lf-13.log` und der Wiederholungslauf
`publish-lf-14.log`, beide Exit 0, bytegleich); die Läufe `publish-lf-15.log` bis `publish-lf-21.log`
legten die Veröffentlichung noch mit ganzem `docs\` daneben. Der dazwischen versuchte
`publish-lf-23.log` ist **nicht gewertet**: er brach beim Linux-Prüflauf mit
„Das Programm „wsl.exe" konnte nicht ausgeführt werden … working directory
`T:\TEMP\opencode\publish-check\linux`“ (Exit 1) ab – ein Aussetzer der WSL-Eingabe auf diesem Rechner,
denn direkt danach antwortete `wsl -d Ubuntu -- bash -lc 'echo wsl-ok'` wieder; der Abschlusslauf 24
fuhr ohne diesen Fehler durch. Davor
`publish-lf-12.log` auf demselben Stand,
eine Doku-Runde früher `publish-lf-10.log` und `publish-lf-11.log`, dazu `publish-lf-9.log`,
der Neubaulauf `publish-lf-8.log` und
der Stand mit Fenstericon und LF-Icon-Quelltext (§4.21, `publish-lf-1.log` bis `publish-lf-5.log`,
alle Exit 0, 2026-12-12; davor
`publish-final-1.log` und `publish-final-2.log`, `publish-icon.log`, `publish-icon-lauf2.log`,
`publish-startpfad.log` nach
dem Startpfad-Fix §4.20, `publish-final.log` nach der Bildnachweis-Einrichtung §4.13,
`publish-bildweg.log`, dann `publish-readme-split.log` nach der Doku-Teilung, `publish-kultur.log` nach
der Kulturvergleich-Messung §4.18, weiter davor `publish-cli-report.txt`, `publish-4.log` und
`publish-2.log`):

Auszug aus `publish-lf-24.log` (Abschlusslauf 2026-12-12; der spätere Lauf `publish-lf-25.log` meldet
dieselben 32 Zeilen mit demselben Prüflauf-Text, nur die Bauzeiten und die im `ldd` ausgewiesenen
Speicheradressen weichen ab):

```
--- windows (x86_64-pc-windows-msvc) ---
  publish\windows\sbpupdowngrade.exe  1 MB
  Anwenderdoku dazu: README.md, README.en.md und 2 Bilder in screenshots\
  Prüflauf: 40 Zeilen Hilfe, erste Zeile: Verwendung:
  publish\windows\sbpupdowngrade-gui.exe  8 MB
  Anwenderdoku dazu: README.md, README.en.md und 2 Bilder in screenshots\
  Prüflauf: Datei liegt; Fenstersuite ist tools\gui-test-rs.ps1
--- linux (x86_64-unknown-linux-gnu) ---
  publish\linux\sbpupdowngrade-gui  13 MB
  Anwenderdoku dazu: README.md, README.en.md und 2 Bilder in screenshots\
  Prüflauf über WSL: sbpupdowngrade-gui: ELF 64-bit LSB pie executable, … dynamically linked,
      interpreter /lib64/ld-linux-x86-64.so.2, stripped  |  linux-vdso.so.1  |  libm.so.6  |
      libpthread.so.0  |  gebunden: 4  fehlen: 0
--- linux-static (x86_64-unknown-linux-musl) ---
  publish\linux-static\sbpupdowngrade  1 MB
  Anwenderdoku dazu: README.md, README.en.md und 2 Bilder in screenshots\
  Prüflauf über WSL: … statically linked, stripped  |  Usage:  | …
  Oberfläche auf linux-static ausgelassen: eine statisch gebundene Datei kann die
  Fenster-Bibliotheken nicht laden (gemessen: NoWaylandLib) – dafür ist `linux` gebaut.
ERGEBNIS: Einzeldateien gelegt (jede ohne Laufzeit, Linux statisch zusätzlich ohne Systembibliotheken).
  windows       cli  sbpupdowngrade.exe       1.342.976 B
  windows       gui  sbpupdowngrade-gui.exe   8.577.024 B
  linux         cli  sbpupdowngrade           1.287.448 B
  linux         gui  sbpupdowngrade-gui       13.223.688 B
  linux-static  cli  sbpupdowngrade           1.289.328 B
```

Daneben liegen in jedem Zielordner die **reine Anwenderdoku** (`Doku dazu`-Zeile: „README.md,
README.en.md und 2 Bilder in screenshots\“) – die früheren zehn `docs\`-Dateien werden nicht mehr
gelegt. Die Oberflächen-Größen sind über die Runden gewachsen (8 539 136 →
8 566 784 → 8 571 904 → 8 573 440 → 8 577 024 B windows, 13 197 448 → 13 214 984 → 13 219 848 →
13 220 744 → 13 223 688 B linux;
der Icon-Schritt ist §4.21, seither kamen das Gegenlesen als Standard (§4.23) und die breiten
Pfadfelder dazu – der Schritt von 8 573 440 → 8 577 024 B (windows) und 13 220 744 → 13 223 688 B
(linux) ist der Oberflächenbau mit den breiten Feldern und dem schmaleren Protokollband (§3.3 in
[gui-and-batch.md](gui-and-batch.md)); die Kommandozeile ist dabei unverändert geblieben) und die
Kommandozeilen wuchsen zweimal: 1 339 392 → 1 341 440 → 1 342 976 B windows,
1 284 120 → 1 285 688 → 1 287 448 B linux, 1 284 976 → 1 287 568 → 1 289 328 B linux-static).

**Die veröffentlichte Oberfläche ist geprüft, nicht nur gebaut:** `tools\gui-test-rs.ps1` wurde gegen die
frisch gelegten Dateien `publish\windows\sbpupdowngrade-gui.exe` (und
`publish\windows\sbpupdowngrade.exe`) gefahren – **194/194 Prüfungen OK**, Exit 0
(`T:\TEMP\opencode\suite-gui-rs-validate-shot.log`, 2026-12-12, inklusive des Foto-Zweigs: BMP
1024 × 768 / 2 359 350 B, daraus 181 381 B PNG; dieselbe Suite ohne Foto-Zweig:
`suite-gui-rs-validate.log`, **192 Prüfungen, 0 Fehler**; davor `suite-gui-rs-lf-publish-shot.log`,
`suite-gui-rs-final-publish-shot.log`, `suite-gui-rs-icon-publish-shot.log`,
`suite-gui-rs-publish-shot.log`, `suite-gui-rs-publish-final.log`,
`suite-gui-rs-publish-kultur.log` und `suite-gui-rs-publish.log`). Gegen dieselbe veröffentlichte Datei
steht außerdem der Fenstericon-Nachweis §4.21 (`T:\TEMP\opencode\icon-nachweis-lf-publish.log`, 7 Prüfungen,
0 Fehler, bei Windows-Icongröße 32 × 32 / 16 × 16; auf dem aktuellen Stand dieselbe Prüfung bei
48 × 48 / 24 × 24: `icon-nachweis-rust48.log`, 10 Prüfungen, 0 Fehler). Bewegt haben sich nur die Kommandozeilen-Größen
(1 337 344 → 1 339 392 B windows, 1 283 128 → 1 284 120 B linux, 1 284 976 → 1 285 968 B linux-static),
weil in ihr `culture_cmp` geändert ist; die Oberflächen-Größen waren damals unverändert (8 539 136 B /
13 197 448 B) und haben sich erst mit der Oberflächen-Erneuerung auf **8 566 784 B** / **13 214 984 B**
bewegt. Mit dem Fenstericon (§4.21) sind sie erneut gewachsen – **8 571 904 B** (windows) und
**13 219 848 B** (linux) – während die drei Kommandozeilen-Größen dabei **unverändert** blieben
(dieselben Vorspannen wie im Lauf davor). Mit dem Gegenlesen als Standard (§4.23) haben sich **alle fünf**
Dateien bewegt: **8 573 440 B** (windows-Oberfläche) / **13 220 744 B** (linux-Oberfläche) und
**1 341 440 B** / **1 285 688 B** / **1 287 568 B** (die drei Kommandozeilen, Lauf `publish-lf-8.log`).
Der letzte Schritt derselben Änderung – die Gegenlese-Probleme im Stapelprotokoll auch ohne `--verbose`
(§4.23) – hat **nur die drei Kommandozeilen-Dateien** bewegt: **1 342 976 B** / **1 287 448 B** /
**1 289 328 B**, die beiden Oberflächen blieben bytegleich (die Änderung sitzt in `crates\cli\src\main.rs`).
Nach dieser Änderung sind Fenstersuite, Icon-Nachweis und Bildabgriff noch einmal gegen dieselben
veröffentlichten Dateien gefahren worden: 192 Prüfungen / 194 mit Fotozweig, je **0 Fehler**, Icon-Nachweis
**10 Prüfungen, 0 Fehler**, und die Abgriffe dabei 1860 × 1230 px / 6 863 454 B (windows) und
1240 × 820 px / 3 050 454 B (linux unter WSLg) – §4.24 mit `suite-gui-rs-final.log`,
`suite-gui-rs-final-shot.log`, `icon-nachweis-final.log`.
**Die letzten Vollläufe** auf dem heutigen Stand sind `T:\TEMP\opencode\publish-lf-22.log` (Neubau mit
den breiten Pfadfeldern), der Abschlusslauf `publish-lf-24.log` und der danach auf unveränderter Quelle
gefahrene `publish-lf-25.log`: alle Exit 0, die fünf Programmdateien **bytegleich**, je **17 Dateien**
unter `publish\` (fünf Programmdateien, je Ziel
`README.md` und `README.en.md`, je Ziel die zwei Fenstersfotos aus `screenshots\`). Davor legten
`publish-lf-15.log` bis `publish-lf-21.log` die Veröffentlichung noch mit dem ganzen `docs\` daneben –
je 14 Einträge im Hash-Snapshot; ihr **Neubau-Paar** war `publish-lf-13.log` mit dem Wiederholungslauf
`publish-lf-14.log`. Der dazwischen versuchte `publish-lf-23.log` ist **nicht gewertet** (§4.10).
Nachgemessen als Hash-Snapshot: `publish-lf-13-hashes.txt`, `publish-lf-14-hashes.txt`,
`publish-lf-16-hashes.txt` bis `publish-lf-20-hashes.txt` (je 14 Einträge, **0 Unterschiede**
untereinander), dazu `publish-lf-22-hashes.txt`, `publish-lf-24-hashes.txt` und `publish-lf-25-hashes.txt`
(je 17 Einträge, bei den
fünf Programmdateien **0 Unterschiede** gegeneinander). Lauf 20 wurde damals mitten in einer Doku-Runde
gefahren und meldete in der Endkontrolle `Doku-Kopien abweichend: 2`: die Doku im Repository war in
diesem Moment jünger als ihre Kopie in `publish\`. Seit `docs\` nicht mehr mitgelegt wird, legt jeder
Lauf nur noch die Anwenderdoku und die Bilder – die müssen aber **vor** dem letzten Veröffentlichungslauf
fertig sein (`AGENTS.md` Doku-Regel). Weiter davor `publish-lf-12.log`,
`publish-lf-10.log` und `publish-lf-11.log`
(derselbe Stand eine Doku-Runde früher), `publish-lf-9.log`, `publish-lf-8.log`, `publish-lf-1.log` bis
`publish-lf-5.log`, und noch früher `publish-icon.log`, `publish-icon-lauf2.log`, `publish-final-1.log`
und `publish-final-2.log`.
**Wiederholbarkeit nachgemessen:** jeder Volllauf **derselben Werkzeugkette am selben Stand** liefert
**bytegleiche** Dateien – am heutigen Stand über die drei Läufe `publish-lf-22`, `publish-lf-24` und
`publish-lf-25` gemessen (Hash-Snapshots mit je 17 Einträgen, bei den fünf Programmdateien 0 Unterschiede,
der Abgleich 24 gegen 25 meldet „Binärunterschiede 24 gegen 25: 0"); die
Endkontrolle dazu meldet in `publish-endkontrolle-24.log` und `publish-endkontrolle-25.log`
„Programmdateien verglichen: 5“,
„Bildkopien verglichen: 6“ und „Doku-Kopien abweichend: 0". Am Stand vor den breiten Pfadfeldern war
dasselbe über acht Läufe gemessen (`publish-lf-13` bis `publish-lf-20`, je 14 Einträge, davon sieben als
Hash-Snapshot gespeichert; `publish-endkontrolle-14.log` bis `publish-endkontrolle-20.log` melden je
„Binärdateien verglichen: 14" und „Doku-Kopien abweichend: 0"). Am Stand des Fenstericons genauso: `publish-endkontrolle.log` bis
`publish-endkontrolle-7.log` melden je „14 Binär-Einträge verglichen, 0 Unterschiede". Der Vergleich gegen
den **Grundstand** des ersten LF-Laufes (`publish-lf-1-hashes.txt`, noch ohne die Code-Änderungen seitdem)
meldet dagegen 10 Unterschiede – die fünf Binärdateien haben sich seit diesem Grundstand bewegt, je eine
`=>`- und eine `<=`-Zeile pro Datei (`T:\TEMP\opencode\publish-endkontrolle-24.log`). In beiden Fällen gilt
für die Doku: die sechs Kopien der Anwenderdoku (`README.md`, `README.en.md`) und die sechs Bildkopien
gegen die Quelldateien – **0 Abweichungen**.
Die aktuellen Vorspannen sind
`F654D5DB53A713F2` (windows-Kommandozeile), `6BB1A1231A288AD5` (windows-Oberfläche),
`61DC86BDACBEEBAD` (linux-Kommandozeile), `E466BCCDA58797B2` (linux-Oberfläche),
`2FCEC92E95180D62` (linux-static). Einen Schritt davor – derselbe Stand vor den breiten Pfadfeldern
(`publish-lf-13.log` bis `publish-lf-21.log`) – waren die drei Kommandozeilen-Vorspannen schon
dieselben, die Oberflächen trugen `E7F69E4FAA3A1A19` (windows) und `F0F3AEF4B56A6F9A` (linux): nur die
beiden Oberflächen haben sich durch den Oberflächenbau mit den breiten Feldern bewegt. Noch einen
Schritt davor – Gegenlesen schon als Standard, aber die
Stapelprotokoll-Ausgabe noch nicht (§4.23, `publish-lf-8.log`) – waren es
`8775D69846E2CF0A`, `E7F69E4FAA3A1A19`, `338E223062E01633`, `F0F3AEF4B56A6F9A`, `296FC393785D74E5`;
die beiden Oberflächen-Dateien waren also vom Fenstericon bis zu den breiten Feldern dieselben. Die Vorspannen vor dem Icon waren
`23866A0E867966C1` (windows-Kommandozeile), `C6877893C38DBF68` (windows-Oberfläche),
`2CC97EF6106E80A2` (linux-Kommandozeile), `411EEB021BC202DE` (linux-Oberfläche),
`CDBEC7CE196B446F` (linux-static). Die windows-Oberfläche hat sich dabei einmal bewegt: der Lauf vor der
Zeilenenden-Korrektur des Icon-Quelltextes (§4.21, CRLF statt LF) meldete `B96F2BA2276E0AF0` bei
derselben Größe; die Linux-Oberfläche blieb unberührt, weil `icon.rs` nur unter Windows gebaut wird.
Vor dem Fenstericon waren es
`23866A0E867966C1`, `7C438BE92083E3B9`, `2CC97EF6106E80A2`, `176317F9ABF1C633`, `CDBEC7CE196B446F` – nur die
beiden Oberflächen-Dateien sind durch das Icon andere. Verglichen ist das mit
`T:\TEMP\opencode\publish-endkontrolle.ps1` (davor `publish-hashvergleich.ps1`): dasselbe Muster –
Binärdateien Lauf gegen Lauf, dazu die drei `README.md`- und drei `README.en.md`-Kopien und die sechs
Bildkopien unter `publish\<ziel>\screenshots\` gegen die Quelldateien; ohne `ANDERS:`-Zeile sind alle
Kopien inhaltsgleich, und ein `docs\`-Ordner in einem Zielordner wird als Fehler gemeldet. **Regel für
spätere Doku-Änderungen:** die Artikel in `docs\` werden **nicht** veröffentlicht, eine Änderung dort
verlangt also keinen neuen Veröffentlichungslauf. `README.md`, `README.en.md` und `screenshots\` dagegen
legt das Skript daneben – die müssen **vor** dem letzten Lauf fertig sein. An den fünf Binärdateien ändert
ein reiner Kopien-Lauf nichts (gemessen: Läufe 1 bis 5 bytegleich, §4.22).

Die Hilfetextzeile kommt auf der Linux‑Seite englisch (`Usage:`), weil WSL ohne `LANG` mit englischer
Sprache startet – ein Aufruf mit `--lang de` liefert auch dort `Verwendung:`. Die `file`-Ausgabe der
Linux‑Binaries und die exakten Bytegrößen (nicht das auf-MB-gerundete `1 MB` des Skripts) stehen oben
in der Tabelle.

**Warum der Bauweg `-p sbpupdowngrade-cli` heißt (nachgemessen 2026-12-11).** Sobald das
Oberflächenpaket im selben Bau mitläuft, einigt Cargo die Merkmale über den ganzen Workspace: `egui`
zieht über `png` das Standard-Backend `miniz_oxide` in `flate2`, und die Kommandozeile wird
**1 345 024 B** statt **1 329 664 B** (auf dem Stand mit `--report`, 2026-12-12 nachgemessen:
**1 353 728 B** statt **1 337 344 B**; auf dem Stand nach §4.18: **1 355 264 B** Workspace-Bau gegen
**1 339 392 B** pro Paket; auf dem Stand mit Gegenlesen als Standard: **1 358 336 B** gegen
**1 342 976 B**). Bei der Oberfläche kommt ein zweiter Effekt dazu, gemessen in frischen Zielordnern:
ohne `--target` **8 574 976 B**, mit `--target x86_64-pc-windows-msvc` **8 573 440 B** (§9 ebenda, Stand
`04bf6da`). Auf dem heutigen Stand mit den breiten Pfadfeldern misst dasselbe Muster **8 578 560 B** ohne
und **8 577 024 B** mit `--target` – wieder 1 536 B Unterschied bei gleicher Quelle. Der Wert ohne
`--target` kommt aus einem eigenen Bau `cargo build --release -p sbpupdowngrade-gui` in den frischen
Zielordner `T:\TEMP\opencode\buildmess-gui-nocc` (Protokoll `buildmess-gui-nocc.log`); der gemeinsame
Workspace-Bau in `target\release\` meldet dieselbe Größe.
Die Ausgabe ist davon unberührt – beide Fassungen schrieben
dieselbe Datei (`T:\TEMP\opencode\flate2-vergleich\`: `test [Mk6].sbp`, je **47 295 B**, SHA256
`9196CE92A2C32B804E85DBD2D649A73541073061E604A95AF7440584165AF959`), weil `crates\core` weiterhin
`flate2` mit `zlib-rs` verlangt und dieses Backend den Ton angibt. Größenvergleich ist also nur dann
aussagekräftig, wenn er **pro Paket** gebaut wurde – `tools\publish.ps1` tut das, und wer die
veröffentlichte Datei gegen einen eigenen Bau messen will, baut mit demselben `-p`.

`publish\` ist Bau-Erzeugnis und steht in `.gitignore`; Build-/Größendetails:
[gui-and-batch.md](gui-and-batch.md) §4. Die Artikel in `docs\` werden **nicht** veröffentlicht, eine
Änderung dort verlangt also keinen neuen Lauf; `README.md`, `README.en.md` und `screenshots\` dagegen
liegen als Kopie neben den Einzeldateien und müssen **vor** dem letzten Lauf eines Tages fertig sein,
sonst meldet die Endkontrolle „Doku-Kopien abweichend“ (§4.10).

### 4.11 Rohr-Bogenlänge und Rohr-Kosten (Kalibrierung am Spielkorpus)

Die Rohr-Kosten sind die einzige Stelle, an der das Tool **Mengen aus der Geometrie** berechnet
(Bogenlänge ÷ 4 m, aufgerundet). Deshalb ist diese Regel nicht nur am Test-Blueprint, sondern an einem
Korpus echter Blueprints geprüft worden – der Port hat dieselben Regeln aus der C#-Fassung übernommen.

| Schritt | Weg | Ergebnis |
|---|---|---|
| 1 | Blueprint-Korpus `%LOCALAPPDATA%\FactoryGame\Saved\SaveGames\blueprints\…` (2 Dateien pro Blueprint) eingelesen: 207 Dateien, **156 verschiedene** Blueprints, SaveVersion 46/52/60 | alle lesbar; Rohr-/Pumpenzahl und Header-`Cost` je Blueprint extrahiert |
| 2 | Modell-Sweep: 60 Kandidaten für die Längenmessung (Luftlinie, Spline-Kette, Hermite-Spline, verschiedene Rundungsregeln, 1/2/4 m je Abschnitt) gegen die Header-Kosten aller 156 Blueprints | nur **`max(1, round(Bogenlänge_m / 4))`** pro Rohr bleibt ohne Widerspruch übrig; kein einzelner Header liegt **unter** der Vorhersage |
| 3 | Bogenlänge wie im Spiel gemessen: kubischer Hermite-Spline durch `LeaveTangent`/`ArriveTangent` der Splinepunkte, 400 Abtastschritte, gerader Abschnitt als Kurzschluss | Referenzimplementierung `T:\TEMP\opencode\sfresearch\parser\satisfactory-file-parser-main\arccmp.cjs`, Auswertung `T:\TEMP\opencode\sfresearch\REPORT.md` + `arcchord.txt`; Rust-Umsetzung in `crates\core\src\pipe_editor.rs` + `crates\core\src\vectors.rs` |
| 4 | Stichprobe am Test-Blueprint (`sbpupdowngrade "4x Mixer Mk6.sbp" -1 --dry-run`) | `Rohr: 71 Stück Mk2, 535,71 m, 138 Material-Einheiten -> Mk1`, `Rohr ohne Anzeige: 5 Stück Mk2, 42,15 m, 11 Material-Einheiten -> Mk1`, `Rohrpumpe: 2 Stück Mk2` (Pumpen haben keine Längenkomponente) – zusammen 577,86 m und **149** Abschnitte auf 76 Rohre |
| 5 | Entscheidung über Luftlinie vs. Bogen: ein Rohr mit 10,147 m Bogen / 9,838 m Luftlinie entscheidet zwischen 3 und 2 Abschnitten – nur der Bogen führt die Header-Rechnung bei `−1` exakt zur Auflösung | siehe [belts-and-costs.md](belts-and-costs.md) §3–4 |

Nachprüfbar mit dem Tool selbst:

```powershell
target\release\sbpupdowngrade.exe "test\4x Mixer Mk6.sbp" '-1' --dry-run    # Rohr-Zeilen mit Metern und Material-Einheiten
pwsh -NoProfile -File tools\sbp-inspect.ps1 -Path 'T:\TEMP\opencode\sbpupdowngrade-cli\custom.sbp'   # Größen-/Kosten-Gegenlesen
```

Bewusste Grenze: Der Korpus enthält **keinen** Blueprint, der nur aus Rohren besteht. Die
Rohr-Absolutkosten stützen sich damit auf die Kalibrierung über 156 gemischte Blueprints plus die
Wiki-Kostenvektoren, nicht auf einen Einzelnachweis.

### 4.12 C#-Oberfläche – Referenzprotokoll (`gui-test.ps1`, 119/119 Prüfungen OK, Skript außerhalb des Repos)

Diese Suite gehört zum **C#-Projekt** und läuft dort grün. Standardziel ist der Debug-Bau
`SatisfactoryBlueprints\Wpf\bin\Debug\net10.0-windows\SbpUpDowngrade.Gui.exe` (`-Gui` stellt um); die
beiden letzten grünen Protokolle stammen vom Debug‑Bau (`T:\TEMP\opencode\gui-suite-run13.txt`) und von
der Einzeldatei‑Ausgabe `SatisfactoryBlueprints\publish\gui\SbpUpDowngrade.Gui.exe`
(`gui-suite-run13-exe.txt`), jeweils `Oberflächen-Test: alle Fälle OK (Prüfungen: 119)` über
UI-Automation (`InvokePattern`, `TogglePattern`, `ValuePattern`, `TransformPattern`) – Fenster, Tabelle,
Flaggenknopf (beide Richtungen), **Dateiauswahl** (Kopf- und Zeilen-Häkchen, ohne Auswahl wird nichts
geschrieben, Auswahl überlebt Sprachwechsel **und** Start), **Spaltenfilter** (Text, `>=48KB`,
numerische Operatoren, „Filter löschen", Zusammenfassung), **Spaltenbreite ziehen** und gemerkte
Breite, **Gruppen holen/einsetzen** (Knopf → `blueprint-groups.json` → zwei Testdateien in der
Sammelgruppe `Neu` → Modifikation → `groups-apply` in die Kopie, `.bak`, `Gruppe`-Spalte), **GUI- und
CLI-Ausgabe byte-gleich**, Einstellungen-Datei in `%APPDATA%\SbpUpDowngrade\` über zwei Starts.

Sie ist hier abgelegt, weil sie der **Funktionsmaßstab** der Rust-Oberfläche ist:
[gui-and-batch.md](gui-and-batch.md) §3. Die Rust-Fassung (`crates\gui\`) wird mit der eigenen Suite
`tools\gui-test-rs.ps1` gegen dieselben Fälle gefahren (§4.13).

### 4.13 Rust-Oberfläche – Protokoll (`tools\gui-test-rs.ps1`, 192 Prüfungen ohne Foto-Zweig, 194 mit)

Ziel ist das Rust-Fenster, erst als Debug-Bau `target\debug\sbpupdowngrade-gui.exe`
(Protokoll `T:\TEMP\opencode\gui-test-rs-run3.txt`), dann als Release-Bau
`target\release\sbpupdowngrade-gui.exe` (8 568 320 B früher, 8 573 440 B auf dem Stand mit Fenstericon,
8 578 560 B auf dem heutigen Stand; Protokolle
`gui-test-rs-run4-release.txt`, `suite-gui-rs-polish.log`, `suite-gui-rs-bild.log`, nach dem
Startpfad-Fix §4.20 `suite-gui-rs-target-shot.log`, auf dem Stand mit Fenstericon
`suite-gui-rs-icon-shot.log` und `suite-gui-rs-validate-shot.log`, und nach dem Oberflächenbau mit den
breiten Pfadfeldern zuletzt `suite-gui-rs-25.log` vom 2026-12-12, gefahren gegen die veröffentlichte
Datei `publish\windows\sbpupdowngrade-gui.exe`): jeweils **`Prüfungen: 194  Fehler: 0`**. Ohne `-Shot` zählt
die Suite 192 Prüfungen (`suite-gui-rs-target.log`, mit Fenstericon `suite-gui-rs-icon.log`), mit `-Shot`
kommen die zwei Foto-Prüfungen dazu – die Zahl 194 gilt also nur für Läufe mit `--bild`-Foto. Als
Kommandozeile daneben läuft `target\release\sbpupdowngrade.exe`, die Testgrundordner sind
`T:\TEMP\opencode\sbpupdowngrade-gui-rs\` (`demos\`, `cli\`, `sample-gui.sav` + `.bak`, `nachher.json`),
die Einstellungsdatei `%APPDATA%\SbpUpDowngrade\gui-settings.json`. Gegen die **veröffentlichten** Dateien
(`publish\windows\sbpupdowngrade-gui.exe` und `publish\windows\sbpupdowngrade.exe`) fährt dieselbe Suite
**194/194**, Exit 0 (`suite-gui-rs-lf-publish-shot.log`; davor `suite-gui-rs-final-publish-shot.log`
und `suite-gui-rs-icon-publish-shot.log`, §4.10; auf dem Stand mit den breiten Pfadfeldern
`suite-gui-rs-24.log` und `suite-gui-rs-25.log`).

**Feldbreite nachgemessen (2026-12-12, Stand mit den breiten Pfadfeldern).** Das Helferskript
`T:\TEMP\opencode\feldbreite-messen.ps1` liest dieselben UI-Automation-Rahmen und meldet – dreimal
gefahren, je dasselbe Ergebnis (einmal gegen `publish\windows\sbpupdowngrade-gui.exe`, zweimal gegen
`target\release\sbpupdowngrade-gui.exe`): Fenster **1882 × 1286 Bildpunkte**, `TargetBox` und `SavePathBox`
je **1395 px** (**74,1 %** der Fensterbreite), in der Zeile darunter `GroupsExtractButton` 159 px und
`GroupsApplyButton` 193 px, rechts im Richtungsband `RunButton` 222 px und `CancelButton` 156 px. Auf dem
150-%-Schirm dieses Rechners sind 1395 Bildpunkte genau **930 Punkte** – drei Viertel der eingestellten
Fensterbreite von 1240 Punkten; das Fensterrahmenmaß erklärt die 1882 Bildpunkte (1254 Punkte). Vier
Bedienungsnamen (`TargetBrowseDirButton`, `TargetBrowseFileButton`, `TargetScanButton`,
`GroupsUpdateButton`) meldet das Skript mit „fehlt“: diese Knöpfe haben in der Rust-Oberfläche keinen
eigenen Automation-Namen, und die Suite muss sie deshalb nicht – sie fährt die entsprechenden Wege über
die Knöpfe, die einen Namen tragen.

**Ansprache.** Die Suite arbeitet über UI-Automation (`InvokePattern` für Knöpfe, `TogglePattern` für
Häkchen, `ValuePattern` mit `SetValue` für Textfelder, `RangeValue`/`ProgressBar` für Fortschritt und
Statuszeile) und spricht die Elemente über die **Bedienungsnamen** der Oberfläche an
(`TargetBox`, `SaveBox`, `FilterBox<Spalte>`, `FilterSummary`, `SelectAllCheckBox`, `FileSelectCheckBox`,
`RunButton`, `ScanButton`, `GroupsButton`, `ApplyGroupsButton`, `LanguageButton`, `ClearFiltersButton`,
`ResetWidthsButton`, `LogBox`) – nicht über die sichtbaren deutschen Sätze, weil die Oberfläche zweisprachig
ist. Spaltenbreiten werden über die Rahmen der Felder gelesen und durch echte Mausbewegung an der
Spaltengrenze geändert.

**Abschnitte und gemessene Werte.**

| Abschnitt | Prüfungen (Auswahl) |
|---|---|
| Start mit vorgegebenen Werten | Einstellungsdatei vorgegeben, Fenster erscheint, Zielpfad im Feld, automatisches Einlesen: **4 Blueprints** (4 · 76 Bänder · 44 Aufzüge · 304 Rohre · 8 Pumpen), Status `bereit · 4 von 4 Dateien ausgewählt`, Spielstandfeld auf die Kopie gesetzt |
| Gruppen holen | Gruppen-Datei im Blueprint-Ordner, **150 Baupläne in 11 Gruppen** (147 aus der Spielstand-Kopie + 3 neue), Sammelgruppe **`Neu`** mit Untergruppe `unterordner`, Protokoll `Gruppen 11  Blueprints 150` und `3 einsortiert (davon 0 aus Umbenennung)`, Gruppenspalte gefüllt, Spielstand-Gruppe `Zug/Gleise` unangetastet |
| Spaltenfilter | Gruppenfilter (`1 von 4 Zeilen sichtbar`), Leerfilter, Filter ohne Treffer (`0 von 4`), Objektfilter `<100`, `<=802`, `>=803`, Größenfilter `>=1KB`, `<1KB`, Aktionsfilter, Warnungsfilter `0` und `!=0`, „Filter löschen“ meldet im **Statusfeld** und setzt alle Felder zurück; Status zählt sichtbar mit: `4 von 4 Dateien ausgewählt (1 sichtbar)` |
| Auswahl und Umwandeln | Kopf- und Zeilenhäkchen, Teilauswahl, `1 von 4 Dateien ausgewählt`, Lauf: `Start: +1 Stufen, 1 von 4 Blueprints`, `3 Blueprints sind abgewählt und bleiben unberührt: A [Mk6].sbp, A.sbp, Bodenlatten.sbp`, `1 geschrieben, 0 übersprungen, 0 Fehler`, danach `bereit · …`; abgewählte Dateien bleiben auf der Scheibe unverändert, `.sbpcfg` wird mitgenommen; zweiter Lauf nach nachträglicher Auswahl: `2 geschrieben`, **drei Ergebnisse** (`A [Mk6].sbp`, `Kreisverkehr [Mk6].sbp`, `Bodenlatten [Mk6].sbp`) |
| Oberfläche gegen Kommandozeile | dieselben drei Blueprints aus der CLI: **GUI 47 295 B / CLI 47 295 B**, Inhalt identisch (dreimal) |
| Gruppierung beim Umbauen | `Kreisverkehr` → `Kreisverkehr [Mk6]` in `Zug/Gleise`, `renamed`-Eintrag mit Ausgangsnamen, Unterordner-Datei bleibt in ihrer Sammelgruppe, Gruppenspalte folgt dem Ergebnis |
| Neulesen | sechs Baupläne nach dem Umwandeln, `bereit · 4 von 6 Dateien ausgewählt`, gemerkte Abwahl hält (Original- **und** Ergebnisname aus) |
| Sprachwechsel | Beschriftungen englisch, Protokoll `Language: English …`, Gruppenzeile `groups 11  blueprints 150`, Neulesen läuft automatisch (`ready · 4 of 6 files selected`), Zeilenzähler `1 of 6 rows visible`, zurück auf Deutsch |
| Spaltenbreite ziehen | Dateispalte **90 → 204 px**, gemerkt als `204`, nur gezogene Breiten werden gemerkt (Group bleibt ungemerkt) |
| Gruppierung einsetzen | Untergruppe in der Gruppen-Datei verschoben, Rückfrage im Fenster („Gruppierung in den Spielstand schreiben?“) mit Ja beantwortet, Protokoll `3 eingetragen, 0 entfernt, 0 verschoben, 150 unverändert, 1 neue Gruppe, 2 neue Untergruppe`, `Leib +1157 Bytes`, `.bak` = unveränderter Ausgangsspielstand, Spielstand-Kopie trägt den Bauplan danach in `Zug / Bahnhof`, Gruppen-Datei unverändert |
| Abwahl über die Starts | Abwahl `A` und `A [Mk6]` überlebt das Schließen, Zielpfad/Spielstandpfad/Sprache gemerkt; zweiter Start ohne Argumente: `bereit · 4 von 6 Dateien ausgewählt (1 sichtbar)`, Filter `Zug` wieder da, nach dem Löschen sechs Zeilen, gemerkte Abwahl meldet erst beim Umwandeln |
| Breiten zurücksetzen | dritter Start: Breite 204 noch gemerkt; `Breiten zurücksetzen` meldet `Spaltenbreiten auf Standard` im Statusfeld, Tabelle wieder **90 px**, keine Breiten mehr gemerkt, Abwahl bleibt erhalten |
| Foto | Abgriff der **gemalten Pixel** über `--bild` (unten in diesem Abschnitt): BMP 1024 × 768 / 2 359 350 B, daraus PNG 181 381 B → `T:\TEMP\opencode\SbpUpDowngrade-rs-gui-bild.png`, Prüfung `Foto geschrieben`. Der neueste Lauf mit Fotozweig gegen die **veröffentlichte** Datei maß 1860 × 1230 px / 6 863 454 B → PNG 414 843 B (§4.24) |

**Bildnachweis: die Abgriffe der eigenen Bildphase (`--bild <pfad>`).** Gewöhnliche
Bildschirmaufnahmen sind auf diesem Rechner **kein** Nachweis: `CopyFromScreen` des
Fensterrechtecks und `PrintWindow` (alle drei Flag-Varianten) lieferten für dieses Fenster
ausnahmslos nur `rgb(255,255,255)` und `rgb(0,0,0)` – auch für den Stand vor der Oberflächenerneuerung
und auch für die C#-WPF-Fassung, obwohl dasselbe Fenster über UI-Automation alle Elemente mit
richtigen Geometrien meldet. Nachgemessen liegt es an der Aufnahme, nicht an der Oberfläche
(`T:\TEMP\opencode\bild-nachweis.ps1`, Einzelprüfungen in [gui-and-batch.md](gui-and-batch.md) §3.3).
Deshalb zeichnet die Oberfläche auf Verlangen ihr eigenes Bild: `--bild <pfad>` bittet egui einmal um
den Abgriff seiner Bildphase und schreibt ihn als unkomprimierte 24-Bit-BMP
(`crates\gui\src\bild.rs`, ohne zusätzliche Fremdabhängigkeit). Gemessen im Suite-Foto-Zweig
(`suite-gui-rs-target-shot.log`, Prüfung `Foto geschrieben`; Datei
`T:\TEMP\opencode\SbpUpDowngrade-rs-gui-target.bmp`, SHA256-Vorspann `927CC24BD28A09D0`):
**1024 × 768 Pixel, 2 359 350 B**, daraus 181 381 B PNG. Vollscan aller 786 432 Pixel
(`T:\TEMP\opencode\bild-farben.ps1`): **3 491 verschiedene Farbtöne**, Bandton `rgb(27,33,41)`
526 633 mal (67,0 %), Fensterfarbe `rgb(18,22,28)` (= `theme::WINDOW`) 57 534 mal (7,3 %), Akzentfarbe
`rgb(56,198,228)` (= `theme::ACCENT`, Fortschrittsbalken und Verarbeiten-Knopf) 6 868 mal (0,9 %).
Der früher gemeldete Zähler **12 634 Farbtöne (Maschenweite 2 px) ist gestrichen**: er war mit
falschem Byteschritt gemessen. Nachgemessen mit `T:\TEMP\opencode\bild-masche.ps1` an derselben Datei:
richtiger Maschendurchlauf im 2-Pixel-Raster **2 233**, Vollscan **3 491**, und ein Durchlauf, der vier
Bytes je Pixel liest (die Datei hat drei), bringt **7 743** – solche Zahlen zählen fremde Tripel und
sind kein Nachweis. Zum Vergleich dieselbe Zählweise auf den beiden Bildschirmfotos der C#-Fassung
(`docs\SbpUpDowngrade-gui.png` 1842 × 1221: 5 470 Farbtöne, `docs\SbpUpDowngrade-gui-auswahl.png`:
6 437). Kopf,
Pfadfelder, Richtungs-/Stufenband, Tabelle, Warnungsband, Fortschrittsbalken und Protokoll sind darauf
zu sehen. Der Schirm dieses Rechners war zur Zeit dieser Läufe 1024 × 768 ohne DPI-Faktor: verlangte 1240 × 820 **und**
1400 × 900 landeten beide bei 1024 × 768 Innenfläche (UI-Automation-Rahmen 1040 × 807) – die
Untergrenze 1120 × 620 Punkte (`crates\gui\src\main.rs`) ist auf diesem Schirm nicht erreichbar, die
Tabelle steht dort nahe ihren Mindestbreiten (Dateispalte 90 px) und einige Spaltentitel werden
abgekürzt.

**Nachmessung 2026-12-12 – derselbe Rechner mit anderem Schirm:** gemeldet werden jetzt `\\.\DISPLAY3`
5120 × 2160 px und `GetDeviceCaps(LOGPIXELSX) = 144`, also **150 %** Skalierung. Auf diesem Schirm behält
das Fenster die gemerkten 1240 × 820 Punkte, und der Fotozweig derselben Suite gegen die veröffentlichte
Datei maß **1860 × 1230 Bildpunkte** (Punkte × 1,5) bei 6 863 454 B / 4 209 Farbklassen – auf dem Stand vor
den breiten Pfadfeldern (§4.24 zählt für denselben Zweig auf dem heutigen Stand **4 673 Farbklassen**). Die
Untergrenze 1120 × 620 Punkte ist damit **schirmabhängig**: auf dem 1024-×-768-Schirm nicht erreichbar, auf
dem großen eingehalten.

Dazu die Vorarbeiten, die in diese Suite eingeflossen sind: UI-Automation-Kompatibilität von egui/AccessKit
(Probe `T:\TEMP\opencode\uia-probe.ps1` bis `uia-probe4.ps1`, `gui-drag3.ps1` für das Ziehen an der
Spaltengrenze) und ein Windows-Rauchlauf des Fensters vor der Suite.

### 4.14 Linux-Oberfläche unter WSLg – Messprotokoll (2026-12-11)

Das Fenster ist auch für Linux gebaut (`cargo zigbuild`), aber **nur auf Windows geprüft**. Dieser
Abschnitt hält fest, was unter WSL Ubuntu (WSL2, Kernel `6.6.87.2-microsoft-standard-WSL2`,
WSLg 2.5.9.0, `DISPLAY=:0`, `WAYLAND_DISPLAY=wayland-0`) tatsächlich gemessen ist.
Protokolle: `T:\TEMP\opencode\gui-linux-wayland.log`, `gui-linux-probe.txt`,
`gui-linux-fdprobe.txt`, `linux-gui-window-3.txt`; Helfer: `probe\gui-probe.sh`,
`probe\gui-fd-probe.sh`, `probe\linux-gui-window.ps1`; Bildschirmfoto
`T:\TEMP\opencode\probe\shot-with-linux-gui.png`.

| Messung | Ergebnis |
|---|---|
| Kreuzbau ohne Zusatzmerkmal | `cargo zigbuild --release -p sbpupdowngrade-gui --target x86_64-unknown-linux-gnu` → `sbpupdowngrade-gui` **12 818 208 B**, 0 Fehler; `ldd` verlangt nur `libc`, `libm`, `libpthread`, `libdl` |
| Kreuzbau mit Merkmal `wayland` | `cargo zigbuild --release -p sbpupdowngrade-gui --target x86_64-unknown-linux-gnu --features wayland` → **13 195 144 B** (Mehrlast **376 936 B**); Merkmal ist in `crates\gui\Cargo.toml` zuschaltbar, Standard bleibt ohne |
| Lauf ohne `wayland` | Exit **1**: `Error: Glutin(Error { raw_code: None, raw_os_message: None, kind: NotSupported("provided native window is not supported") })`. Dasselbe Ergebnis in vier Varianten: `LIBGL_ALWAYS_SOFTWARE=1`, `MESA_LOADER_DRIVER_OVERRIDE=zink`, `MESA_GL_VERSION_OVERRIDE=4.5 MESA_GLSL_VERSION_OVERRIDE=450`, `WINIT_UNIX_BACKEND=x11` |
| Grund dafür (Stoffprüfung) | `eframe` 0.38 bindet über das Merkmal `x11` glutin **nur mit GLX** (`x11 = ["egui-winit/x11", "egui_glow?/x11", "glutin?/x11", "glutin?/glx", "glutin-winit?/x11", "glutin-winit?/glx"]`); EGL kommt erst über `wayland`. Die Xwayland von WSLg stellt kein GLX bereit, glutin scheitert bei der Flächenanlage (`src/api/glx/surface.rs`, Meldung „provided native window is not supported“) |
| Lauf mit `wayland` | **kein Fehler**, Prozess bleibt am Leben; in `/proc/<pid>/maps` stecken `libEGL.so.1.1.0`, `libEGL_mesa.so.0.0.0`, `libglapi.so.0.0.0`, `/usr/lib/wsl/lib/libd3d12.so`, `/usr/lib/wsl/lib/libd3d12core.so`, `libwayland-client.so.0.22.0`, `libwayland-egl.so.1.22.0` – Fenster und EGL-Kontext sind also wirklich angelegt (Mesa-Treiber „d3d12“ von WSLg), `VmRSS: 161 292 kB`, keine Ausgabe auf `stderr` |
| Fenster auf dem Windows-Schirm | **nicht sichtbar**: UI-Automation zählt vorher 11 und nachher 11 Fenster (neu 0), die Suche im ganzen Desktopbaum nach `SbpUpDowngrade` liefert 0 Treffer, und das Standbild während des Laufs (1024 × 768) zeigt kein Oberflächenfenster (`probe\shot-with-linux-gui.png`). WSLg meldet auf diesem Rechner beim Verbinden: `your 131072x1 screen size is bogus. expect trouble` – die Bildgröße des WSLg-Bildschirms ist dort kaputt |
| UI-Automation auf dem Linux-Fenster | nicht vorhanden: AccessKit meldet die Bedienelemente auf Linux über AT-SPI, und WSLg stellt keine UI-Automation-Brücke her. `tools\gui-test-rs.ps1` (194 Prüfungen) fährt deshalb nur das Windows-Fenster |

**Fazit (bewusst ungeschönt):** Die Linux-Fassung der Oberfläche ist baubar und läuft – Fensteranlage
und GL-Kontext sind gemessen. Dass sie auf einem **Linux-Bildschirm** etwas zeigt, ist auf diesem
Rechner **nicht** bewiesen (WSLg-Bildschirm defekt), und die UI-Prüfsuite kann das Linux-Fenster nicht
antreiben. Abnahme braucht einen echten Linux-Schirm (oder ein repariertes WSLg).

**Nachmessung 2026-12-12 – die veröffentlichten Linux-Fassungen der Oberfläche**
(`T:\TEMP\opencode\probe\gui-linux-publish.sh`, Volllauf-Protokoll `T:\TEMP\opencode\publish-5.log`):

| Fassung | Messung unter WSL Ubuntu (`WAYLAND_DISPLAY=wayland-0`, `DISPLAY=:0`) |
|---|---|
| `publish\linux\sbpupdowngrade-gui` – glibc, Merkmal `wayland`, **13 197 448 B** in diesem Lauf (heute **13 223 688 B**, §4.10) | läuft **8 s ohne Fehler** (Abbruch nur durch das Zeitlimit, Exit **124**), keine Ausgabe auf `stderr`; `ldd` bindet **4** Bibliotheken (libc, libm, libpthread, libdl), **0 fehlen** – die Fenster-Bibliotheken kommen erst zur Laufzeit dazu |
| musl-Fassung mit Merkmal `wayland` (**12 976 888 B**, vor der Auslassung gemessen) | Exit **1**: `WinitEventLoop(Os(… winit-0.30.13\src\platform_impl\linux\wayland\event_loop\mod.rs, error: WaylandError(Connection(NoWaylandLib))))` |
| musl-Fassung ohne Merkmal `wayland` (**12 617 504 B**), X11-Seite | Exit **1**: `XNotSupported(LibraryOpenError(… "opening library failed (Dynamic loading not supported)"))` |
| glibc-Fassung ohne Merkmal `wayland`, X11-Seite | Panic in `xkbcommon-dl 0.4.2\src\x11.rs`: `Library libxkbcommon-x11.so could not be loaded` – dieses Paket fehlt im WSL-Ubuntu dieses Rechners (ohne Passwort-Sudo nicht nachinstallierbar) |

Der Grund ist dasselbe auf beiden Rückseiten: **winit lädt libX11 bzw. libwayland-client zur Laufzeit
per dlopen**. Eine vollständig statisch gebundene Datei kann das nicht – daher baut
`tools\publish.ps1` die Oberfläche für `linux-static` gar nicht erst, und die Linux-Oberfläche ist die
glibc-Datei in `publish\linux\`. Auf der X11-Seite braucht ein Linux-System zusätzlich
`libxkbcommon-x11`; die `wayland`-Fassung umgeht diese Anforderung (WSLg-Lauf ohne Fehlermeldung).

**Bildnachweis derselben veröffentlichten Datei (2026-12-12, späterer Lauf):** `publish\linux\sbpupdowngrade-gui`
(in jenem Lauf **13 220 744 B**, auf dem heutigen Stand 13 223 688 B, §4.10) hat unter
`WAYLAND_DISPLAY=wayland-0` sein eigenes Fenster gemalt und den Abgriff
**1240 × 820 px / 3 050 454 B** geschrieben (2 293 Farbklassen über 1 016 800 Pixel, beide Themetöne
vorhanden) – §4.24. Der frühere Lauf derselben Art (13 215 112 B, 1024 × 768 / 2 359 350 B / 2 272
Farbtöne) war auf dem damals gemeldeten 1024-×-768-WSLg-Schirm.

### 4.15 Rust-Einzelfunktionstests (`cargo test --workspace`, 117 Prüfungen, Exit 0)

Stand 2026-12-12, Protokolle `T:\TEMP\opencode\cargo-test-7.txt` (Kern, CLI),
`T:\TEMP\opencode\gui-unitteste3.log` (Oberfläche) und `T:\TEMP\opencode\cargo-test-icon.log`,
`cargo-test-docs.log` und `gui-unitteste-icon-lf.log` (Workspace in einem Durchlauf: 10 + 48 + 5 + 52, Exit 0; davor `cargo-test-workspace-final.log` mit
10 + 48 + 5 + 48, `cargo-test-workspace-bild.log` mit 10 + 48 + 5 + 43 und `cargo-test-9.txt` mit
10 + 48 + 5 + 40, dazu `clippy-9.txt` ohne Meldung und `T:\TEMP\opencode\clippy-icon.log`
(`cargo clippy --workspace --all-targets -- -D warnings`) auf dem neuesten Stand ebenfalls ohne Meldung).
Verteilung der `#[test]`-Funktionen:

| Ort | Prüfungen |
|---|---|
| `crates\core\src\io.rs` (Byte-Lesen, UTF-16, Zahlen) | 7 |
| `crates\core\src\save_groups.rs` (Gruppen-JSON, Baum, Leib-Umbau) | 11 |
| `crates\core\src\json.rs` (Schreibweise, Escape, Layout) | 6 |
| `crates\core\src\pipes.rs` (Rohrfamilien, Stufen) | 6 |
| `crates\core\src\belts.rs` (Mark-Regeln, Klemmwerte) | 5 |
| `crates\core\src\edit_pipeline.rs` (Namensregel, Pläne) | 4 |
| `crates\core\src\locale.rs` (Deutsch/Englisch, Dezimalpunkt) | 4 |
| `crates\core\src\blueprint.rs` (Kopf, Blob-Grenzen) | 3 |
| `crates\core\src\vectors.rs` (Design-Maße, Positionen) | 2 |
| **Kern-Bibliothek zusammen** | **48** |
| `crates\core\tests\bauplan_pruefung.rs` (Integration an `4x Mixer Mk6.sbp`, darunter der Stapellauf ohne ausdrückliche Blobprobe) | 6 |
| `crates\cli\src\main.rs` (Argumentlesen, exit-Codes, Ausgabe formatsprachlich, `--report`, Gegenlesen als Standard) | 11 |
| `crates\gui\src\rows.rs` (Sicht auf einen Eintrag: Status, Farbe, Größenangabe) | 10 |
| `crates\gui\src\table.rs` (zwölf Spalten, Breitenplan, vier Filterarten) | 14 |
| `crates\gui\src\settings.rs` (Einstelldatei: Feldnamen, Rundlauf, Grenzen) | 10 |
| `crates\gui\src\strings.rs` (Beschriftungspaare, Platzhalter, Sprachumschaltung) | 6 |
| `crates\gui\src\bild.rs` (BMP-Schreiber: Kopfzeilen, Zeilenlänge, 3-Bit-Rundung) | 3 |
| `crates\gui\src\icon.rs` (Fenstericon: 32 × 32 RGBA, Pixelmenge, durch vier teilbare Seite, nicht einfarbig, jedes Pixel undurchsichtig) | 4 |
| `crates\gui\src\app.rs` (Startpfad: Argument vor gemerktem Pfad, unbrauchbares Argument weicht zurück, `--lang`/`--bild` sind kein Ziel, `--bild` in beiden Schreibweisen) | 5 |
| **Oberflächenpaket zusammen** | **52** |
| **Summe** | **117 bestanden, 0 Fehler** |

Was die Oberflächenprüfungen abdecken (sie hängen an denselben Stellen, an denen die
UI-Automation-Suite sonst nur das fertige Fenster sieht):

- **`rows.rs`** – `view_of()` aus einem Batch-Eintrag: Fehler färbt die Zeile und trägt die Ursache,
  ein Erklärtext ist optional, ein gesperrter Eintrag gilt als übergangen, ein geschriebenes Ergebnis
  zeigt Ausgabepfad und Schreibfarbe, ein Testlauf zeigt „Testlauf“ statt „geschrieben“, ohne Stufen
  ändert sich nichts, und die Menschen-Größenangabe folgt derselben Rundung wie im Kern
  (`49 618 B` → `48,5 KB`, `1 572 864 B` → `1,5 MB`, `1023 B` bleibt `1023 B`, `0` wird `—`).
- **`table.rs`** – zwölf Spalten mit eigenen UIA-Schlüsseln, vorgemerkte Breiten (null zählt nicht),
  Dateispalte nimmt den Rest, Sternspalten teilen den Überrest nach Anteil, Mindestbreiten bleiben
  heilig, Filtertext wird getrimmt (leer heißt ungefiltert), Textfilter ignoriert Groß-/Kleinbuchstaben,
  mehrere Filter müssen alle passen, Zahlenfilter vergleicht Objekte und Warnungen, Größenfilter
  versteht Einheiten, kein Zahlenausdruck wird zur Textsuche, und der Zeilenfehler steht über der Tabelle.
- **`settings.rs`** – Standardwerte, Rundlauf „schreiben → lesen“ über `Settings::from_text()`
  (dafür wurde das Lesen aus `Settings::load()` herausgelöst), Feldnamen entsprechen der C#-Fassung
  (`savePath`, `windowWidth`, `columnFilters`, `deselected` …), ungültige Datei ist kein Fehler,
  BOM wird ignoriert, unbekannte Vorgabe-Schlüssel der C#-Oberfläche werden gelesen, Stufen klemmen
  auf 1…6, fehlende Felder bekommen Standardwerte, und die Datei heißt `gui-settings.json` in
  `%APPDATA%\SbpUpDowngrade\`.
- **`strings.rs`** – das `text!`-Makro legt zusätzlich eine `#[cfg(test)]`-Tabelle `TEXTS` an; geprüft
  wird: Namen vollständig und eindeutig, jede Funktion liefert in beiden Sprachen Text, beide Fassungen
  tragen dieselben Platzhalter (`{0}`, `{1}` …), beide sind gepflegt, die Sprachumschaltung vertauscht
  wirklich alle Beschriftungen, und keine endet mit einem Leerzeichen.
- **`bild.rs`** – der BMP-Schreiber für `--bild` (§4.13): Dateikopf und Informationskopf mit den
  Maßen des Abgriffs (Größe, 24 Bit, keine Kompression, 2 835 Pixel/m), Zeilenlänge auf 4 Byte
  aufgefüllt, Zeilen von unten nach oben, Farbbytes in BMP-Reihenfolge `B G R` (das Format hat keinen
  Alpha-Kanal), und die Bytes entsprechen dem, was `egui` als Bildphase liefert.

- **`app.rs`** – der Startpfad des Fensters (`initial_target` / `initial_bild`): ein Ziel als
  Startargument hat den Vorrang vor dem gemerkten Zielpfad, ohne Argument gilt der gemerkte Pfad, ein
  Argument, das es auf der Scheibe nicht gibt, weicht auf den gemerkten Pfad zurück, `--lang de` und
  `--bild <pfad>` sind **kein** Ziel (auch nicht in der Form `--lang=de`), und `--bild` wird aus beiden
  Schreibweisen (`--bild <pfad>` / `--bild=<pfad>`) gelesen. Diese fünf Prüfungen hängen an dem Fehler,
  der in §4.20 nachgemessen ist.

- **`icon.rs`** – das Fenstericon (§4.21) als Pixelkonstante: genau `Seite × Seite × 4` Bytes, die Seite
  32 und durch vier teilbar (das verlangt `egui::IconData`), nicht einfarbig und nicht vollständig
  durchsichtig, und **jedes** Pixel undurchsichtig – weil Windows aus den Alpha-Werten die Maskenebene
  des Icons baut und mit teilweisem Alpha Farbbereiche überschreibt (gemessen: schwarzes Quadrat).

Diese Prüfungen laufen im **Testbinar des Oberflächenpakets**, in dem die prozessweite Sprache
(`locale`) von mehreren Prüfungen gebraucht wird. Deshalb existiert dort – sinngleich zum Kern
(`locale::zugriff()`) – `strings::sprachzugang()`: ein Schloss, das sperrt und beim Verlassen Deutsch
zurückstellt. Kern- und Oberflächenprüfungen laufen in verschiedenen Testbinaren, die Schlösser
berühren sich also nie. Der Sprachwechsel wird im Testbinar nie durch die Kommandozeile beeinflusst.

Zwei Grenzen dieser Prüfungen, damit ihr Gewicht nicht überschätzt wird:

- **Sprache und Zahlenschreibweise sind prozessweit** (`locale` hält sie statisch). Die kerninternen
  Prüfungen sichern sich über `locale::zugriff()` (ein Schloss) ab, die CLI-Prüfungen über ein eigenes
  `SPRACHE`-Schloss mit Zurücksetzung im `Drop` – sonst laufen sie gegen die Nachbarn an.
- **Rust komprimiert dichter als das Spiel.** Der Integrationslauf vergleicht deshalb den **ausgepackten**
  Leib und die von Rust selbst geschriebenen Dateien byte-genau, nicht die von Rust geschriebene Datei
  gegen die vom Spiel geschriebene Vorlage. Gemessen an `4x Mixer Mk6.sbp`: Original **49 618 B**,
  Rust-Rückbau **47 523 B**, erste Abweichung bei Offset **4 661** (Chunk-Neukompression), die
  Kopfbytes 0…4 644 identisch, und `erneut.build_file()` ist byte-identisch zum geschriebenen Rückbau.

### 4.16 CLI-Option `--report <datei>` (gemessen 2026-12-12)

Die Option schreibt den Stapel-Bericht (`crates\core\src\batch.rs`, `BatchReport::text()`) zusätzlich als
Textdatei (`write_report_file` in `crates\cli\src\main.rs`) – denselben Text, den `--verbose` auf den
Bildschirm schreibt: UTF-8 **ohne BOM**, Zeilenumbruch `\n` (kein CRLF), Datei endet auf einen
Zeilenumbruch, fehlende Berichtordner werden vorher angelegt. Nach dem Stapel meldet die CLI
`Bericht geschrieben: <pfad>` / `Report written: <path>`. Sie gehört nur zu `<verzeichnis> <Delta>`; bei
`info`, einer einzelnen Datei oder einem Gruppenbefehl meldet sie sich mit Exit 2
(`Fehler: --report gehört zu einer Stapelverarbeitung: als Ziel ein Verzeichnis und ein Delta angeben.`,
englisch `Error: --report belongs to a batch run: pass a directory and a delta as the target.`), ohne
Zieldatei ebenso mit Exit 2 (`Fehler: --report erwartet eine Zieldatei (.txt).`).

Nachgemessen mit `target\release\sbpupdowngrade.exe`, Aufrufskript `T:\TEMP\opencode\report-messung.ps1`,
Protokoll `T:\TEMP\opencode\report-messung.log`, Grundordner `T:\TEMP\opencode\report-messung`, jeweils
ein `4x Mixer Mk6.sbp` im Ordner, Rückbau `-1`:

| Durchlauf | Berichtdatei | Gemessen |
|---|---|---|
| Stapel deutsch (`-1 --report stapel-bericht.txt`) | `stapel-bericht.txt` | **603 B**, 6 Zeilen, **0 CR-Bytes**, **kein BOM**, Exit 0 |
| Stapel englisch (`-1 --report bericht-en.txt --lang en`) | `bericht-en.txt` | **569 B**, 6 Zeilen, 0 CR-Bytes, kein BOM, Exit 0 |
| Stapel mit `--dry-run` (`-1 --dry-run --report trockenlauf.txt`) | `trockenlauf.txt` | **623 B**, 6 Zeilen, 0 geschrieben, Exit 0 |
| Bericht in noch nicht vorhandenen Unterordner (`berichte\vertieft\zweiter.txt`) | Ordner angelegt | **607 B**, 6 Zeilen, Exit 0 |
| leerer Ordner (`-1 --report bericht.txt`) | `bericht.txt` | **107 B**, 2 Zeilen, Exit 0 |
| Stapel mit einer kaputten Datei daneben (`kaputt.sbp`) | `fehlerbericht.txt` | **973 B**, Exit **2** – der Fehler steht samt `Ursache:`-Zeile im Bericht |

Die vier Ablehnungsfälle gemessen (jeweils Exit 2, erste Ausgabezeile wörtlich):

```
info <datei> --report x.txt                Fehler: --report gehört zu einer Stapelverarbeitung: …
<datei> -1 --report x.txt                  Fehler: --report gehört zu einer Stapelverarbeitung: …
groups-list <ordner> --report x.txt        Fehler: --report gehört zu einer Stapelverarbeitung: …
--report                                   Fehler: --report erwartet eine Zieldatei (.txt).
<datei> -1 --report x.txt --lang en        Error: --report belongs to a batch run: …
```

Der deutsche Bericht wörtlich:

```
Dateien: 1 (1 geschrieben, 0 übersprungen, 0 Fehler)
  geschrieben: T:\TEMP\opencode\report-messung\deutsch\4x Mixer Mk6 [Mk5].sbp 4x Mixer Mk6.sbp  [Belt5→Mk4, Belt6→Mk5, Lift6→Mk5, Rohr Mk2→Mk1, Rohrpumpe Mk2→Mk1, Rohr ohne Anzeige Mk2→Mk1]
      Warnung: Desc_AluminumPlate: 4 nach Geometrie erwartet, im Header stehen nur 2 – 2 verschoben.
      Warnung: Desc_FicsiteMesh: 156 nach Geometrie erwartet, im Header stehen nur 147 – 147 verschoben.
      Warnung: Desc_Rotor: neuer Posten im Header (4 für Rohrpumpe Mk2→Mk1).
Geschrieben: 47213 Bytes, 0 .sbpcfg kopiert, 3 Warnungen
```

Dazu zwei `#[test]`-Funktionen in `crates\cli\src\main.rs`: `report_datei_bekommt_den_stapel_bericht`
(Bericht landet in der Datei, endet mit `\n`, enthält kein `\r`, beginnt nicht mit einer BOM, fehlende
Berichtordner werden angelegt) und `report_ohne_stapelverarbeitung_meldet_sich` (fehlender Dateiname,
`info`, Einzeldatei und Gruppenbefehl lehnen ab). **Nicht** in `tools\cli-test.ps1` oder
`tools\batch-test.ps1`: diese Suiten liefen über `parity-check.ps1` (außerhalb des Repos) auch gegen die
C#-Fassung, die
diese Option nicht kennt (§2.3).

Nachträglich aufgenommen in `tools\crossos-check.ps1` (Rust gegen Rust, §2.2): die Fälle
`Bericht +1 --report` und `--report ohne Stapel (Exit 2)`. Gemessen auf beiden Plattformen dieselbe
Berichtdatei (**324 B**, kein CR, kein BOM, **ein** abweichendes Byte an Offset **76** – das
Pfadtrennzeichen), auf beiden Seiten Exit 2 ohne Berichtdatei im Ablehnungsfall.

### 4.17 Korpus-Durchlauf über 146 echte Spiel-Blueprints (gemessen 2026-12-12)

Die Suiten aus §2 verarbeiten wenige ausgewählte Blueprints. Dieser Durchlauf ist keine weitere Suite,
sondern eine **Breitenmessung**: alle Spieloriginale eines Korpus durch **beide** Werkzeuge (C# und
Rust), verglichen sind `info`-Ausgabe, Konsolentext des Stapellaufs, die geschriebenen Bytes, die
entpackten Bodies und das, was jedes Werkzeug aus der Datei des anderen macht.

Erzeugt mit `T:\TEMP\opencode\korpus-parity2.ps1`, Protokoll `T:\TEMP\opencode\korpus-parity2d.log`,
Grundordner `T:\TEMP\opencode\korpus-parity-030706` (Lauf auf dem Stand nach dem `culture_cmp`-Fix,
Abschnitt d); die Läufe davor (`korpus-parity-023156` und `korpus-parity-024223`, Protokolle
`korpus-parity2b.log` und `korpus-parity2c.log`) melden dieselben Zahlen. Korpus, Grundordner und alle
Arbeitsordner liegen **außerhalb des Repos** und werden nicht eingecheckt.

**Der Korpus** (`<SPIELKORPUS>`, Einzeldatei-Auszählung in `scan.csv`):

| Merkmal | Gemessen |
|---|---|
| `.sbp` im Ordner | 316 Dateien / 4 819 887 B (dazu 316 `.sbpcfg`) |
| davon **Spieloriginale** (Name ohne `[MkN]`-Zusatz) | **146 Dateien / 1 879 096 B**, entpackter Body 33 198 102 B |
| SaveVersion der Originale | 46 → 45 Dateien, 52 → 40, 60 → 61; `headerVersion` überall 2 |
| Build-Spanne | 366 202 … 523 335 |
| Chunk-Zahlen der Originale | 1×84, 2×15, 3×19, 4×7, 5×8, 6×5, 7×5, 8×1, 9×2 – zusammen **330 Chunks** |
| größter Bauplan | `4x Manufaktor Mk6.sbp`: 52 016 B, 9 Chunks, Body 1 092 686 B, 1031 Objekte |
| Fördermittel in den Originalen | 1860 Bänder, 551 Aufzüge, 281 Rohre, 7 Pumpen; Rohre in 16 Blueprints, **in 59 Blueprints steckt gar kein Fördermittel** |
| Exit der Auszählung | 0 bei jedem `info`-Lauf über alle 316 Dateien |

Andere Menge als die 156 verschiedenen Blueprints der Rohr-Kalibrierung (§4.11): hier läuft nur der
Ordner *`<SPIELSTANDNAME>`*, der Ordner *`<SPIELSTANDNAME 2>`* ist nicht dabei.

**a) `info` gegeneinander – 146 Dateien, 0 Abweichungen.** Beide Werkzeuge lesen jede Datei, der
Kopiepfad (`cs\` gegen `rs\`) und das Programmwort werden maskiert, dann Zeile für Zeile verglichen:
**Abweichungen 0**. Größter gemeldeter Bauplan: 9 Chunks, Body 1 092 686 B.

**b) Stapel-Rückbau `-1` über alle 146 Originale.** Exit 0 auf beiden Seiten, **505 Konsolenzeilen**
auf beiden Seiten. Es entstehen **87 geschriebene `.sbp`** (die übrigen 59 Originale haben kein
Bänder-/Aufzüge-/Rohr-/Pumpen-Objekt und werden übersprungen – genau dieselben 59, die `scan.csv`
ohne Fördermittel zählt). **0 `.sbpcfg`** entstehen, weil in die Arbeitsordner nur `.sbp` kopiert
werden (Sidecar-Kopie ist in `tools\batch-test.ps1`, §4.6, geprüft).

| Verglichen | Gemessen |
|---|---|
| geschriebene `.sbp` | **87**: **85 byte-identisch**, **2 abweichend** (beide mit **identischem** Body), 0 fehlend |
| Chunk-Verteilung der Ausgaben | beide Seiten gleich: 1×31, 2×10, 3×18, 4×7, 5×8, 6×5, 7×5, 8×1, 9×2 – **264 Chunks** (`korpus-verteilung.log`) |
| Bytes der 87 Rückbauten | C# **1 522 292 B**, Rust **1 522 293 B** (der eine Byte ist der Fall aus Abschnitt e) |
| Konsolentext, Zeilenfolge | **nicht gleich** – Ursache Abschnitt c |
| Konsolentext, Inhalt zeilenunabhängig | **gleich**, SHA-256 beider Seiten `16F274823FD1…E075` |

**c) Die C#-Fassung gibt die Stapelmeldungen in wechselnder Reihenfolge aus.** Sechs Läufe derselben
C#-Fassung über denselben Ordner (`T:\TEMP\opencode\korpus-stabilitaet.ps1`, Protokoll
`korpus-stabilitaet.log`): fünf **verschiedene** Zeilenfolge-Hashes (`8AA530EA9AB7`, `B53F154673BC`,
`D4CDBD6823E0`, `A5A3A0B5499B`, `E5564CB05C19`), der sortierte Inhalt in allen sechs Läufen identisch
(`2027708236EA`). Rust liefert in allen sechs Läufen dasselbe (`E5564CB05C19` Folge und Inhalt). Grund
in der C#-Fassung: der Fortschritt wird pro Objekt über `Progress<BatchItem>` gemeldet
(`Cli\Program.cs` Zeile 695-700), und die Reihenfolge dieser Meldungen ist nicht festgelegt.
**Fazit für die Suiten:** Konsolenvergleiche müssen den Zeileninhalt vergleichen, nicht die
Zeilenreihenfolge – genau so machte es der C#-Vergleich (`Compare-Object -SyncWindow 200`, §2.1). Die
Schreibreihenfolge der Dateien selbst ist davon nicht betroffen (`crates\core\src\batch.rs`,
Schleife über die sortierte Dateiliste).

**d) Klassen-Zensus: ein Portfehler, gefunden und behoben.** Im ersten Korpuslauf (146 Dateien)
melde `info` bei **10 Dateien** eine andere Reihenfolge der Klassenliste als die C#-Fassung. Ursache:
Rust sortierte die Klassen mit reiner Bytevergleichung, die C#-Fassung nutzt die
`SortedDictionary`-Standardvergleichung (kulturgeführt). Behoben in `culture_cmp`
(`crates\cli\src\main.rs`): primär kleingeschrieben (`_` vor Buchstaben und Ziffern), bei gleicher
Grundform steht der **Kleinbuchstabe** zuerst – damit ist die Reihenfolge dieselbe wie in C#.
Nachlauf: **0 Abweichungen**. Die genauen Regeln sind an der C#-Sammlung nachgemessen, Abschnitt
§4.18. Festgeschrieben im Test `zeichenvergleich_wie_die_cs_fassung` (u. a. `Build_PipelineMK2` vor
`Build_PipeSupportStackable`, `Build_PipelineSupportWallHole` vor `Build_PipeSupportStackable`,
`Build_Filter` vor `Build_FILTER`, `Mk10` vor `Mk2`). `culture_cmp` wirkt **nur** auf gedruckte Listen
(Klassenzensus, Band-/Aufzuggruppen, Rohrgruppen); die Schreibreihenfolge der Dateien blieb
unverändert, und die Oberfläche gibt den Klassenzensus gar nicht aus – deshalb kein Oberflächenfall.

**e) Die zwei abweichenden Dateien Chunk für Chunk** (`T:\TEMP\opencode\korpus-chunks.ps1`, Protokoll
`korpus-chunks.log`): alle Chunk-Header sind identisch (Signatur `C1 83 2A 9E`, Kopfversion
`22222222`, max 131072, Algo 3) und bei allen Chunks stimmen komprimierte und entpackte Größe – **nur
der letzte Chunk** unterscheidet sich.

| Datei | Chunks | letzter Chunk | Abweichende Bereiche | Adler-32 am Stromende |
|---|---|---|---|---|
| `Giesserei x16 (Etage) [Mk4].sbp` | 8, Datei 38 020 B (C#) / 38 021 B (Rust) | 2696 B (C#) / **2697 B** (Rust), entpackt 105 668 B | 35 292, 35 308, 38 013-38 014, 38 016-38 019 | beidseits `5D 17 E9 81` |
| `Schmelze x8 Etage (neu) [Mk4].sbp` | 6, Datei 34 587 B / 34 587 B | 3501 B / 3501 B, entpackt 130 993 B | 34 579-34 582 (`AE 87 F4 7F` gegen `EA 8B FF 03`) | beidseits gleich |

Jede Datei ist für sich schlüssig: der deklarierte Chunk-Umfang passt zur jeweiligen Dateilänge, der
Body ist byte-identisch (SHA-256 gleich). Es ist **nur die Kodierung des letzten Deflate-Blocks**
anders (`zlib-rs` gegen .NET `ZLibStream`) – dasselbe Bild, das §4.8 von den `.sav`-Behältern
beschreibt. Details in [blueprint-format.md](blueprint-format.md) §4.

**f) Kreuzzweise benutzt: jedes Werkzeug liest die Datei des anderen**
(`T:\TEMP\opencode\korpus-kreuz.ps1`, Protokoll `korpus-kreuz.log`). Über alle 87 Paare:
`info` der C#-Fassung auf der Rust-Ausgabe liefert dieselben Zeilen wie auf der C#-Ausgabe
(**87/87**), `info` der Rust-Fassung auf der C#-Ausgabe ebenso (**87/87**), und `info` C# gegen
`info` Rust ist über alle 87 Paare identisch (**87/87**), jeweils Exit 0. Dry-Run-Stapel
(`+1 --dry-run`) über die jeweilige Fremd-Ausgabe: **242 Zeilen** auf allen vier Läufen, Exit 0,
sortierter Inhalt auf allen vier Läufen hashgleich (`D634466FCE8B…814D`), Zeilenfolge wieder
C#-seitig wechselnd; es wird nichts geschrieben (nur die 87 Eingabedateien liegen in den Ordnern).

**g) Zweitfassungen: die Abweichung ist beständig, kein Ausrutscher**
(`T:\TEMP\opencode\korpus-rueckbau.ps1`, Protokoll `korpus-rueckbau.log`). Jede Fassung hebt die
Ausgabe **der anderen** Fassung nochmal an (`+1`): 87 Zweitfassungen pro Seite, Exit 0. Vergleich:
**85 byte-identisch, 2 abweichend** – wieder genau `Giesserei … [Mk5].sbp` (Rust 38 120 B / C#
38 119 B) und `Schmelze … [Mk5].sbp` (34 687 B / 34 687 B, letzte Bytes anders). Bytesummen
1 529 872 B (Rust) gegen 1 529 871 B (C#).

**h) Body-Maße der größten Blueprints, Chunk-Grenzen mitten in Objekten**
(`T:\TEMP\opencode\korpus-objekte.ps1`, Protokoll `korpus-objekte.log`; TOC-Durchlauf wie
`tools\sbp-inspect.ps1`):

| Datei | Body | Chunks | Objekte | Objektkopf (TOC) | Kopf liegt in | größtes Objekt-Blob | Objekte über Chunkgrenze |
|---|---|---|---|---|---|---|---|
| `4x Manufaktor Mk6.sbp` | 1 092 686 B | 9 | 1031 | 256 972 B | Chunk 1-2 | 3777 B | 7 |
| `(Neu) 4x Mixer Mk6.sbp` | 1 057 559 B | 9 | 1108 | 272 808 B | Chunk 1-3 | 3801 B (`Build_PipelineMK2_C`) | 6 |
| `Giesserei x16 (Etage).sbp` | 1 023 172 B | 8 | 1079 | 266 516 B | Chunk 1-3 | 3892 B | 5 |
| `Konstruktor x16 Etage (neu).sbp` | 877 188 B | 7 | 918 | 226 264 B | Chunk 1-2 | 3892 B | 5 |
| `Raffinerie x4 Etage (neu).sbp` | 822 850 B | 7 | 796 | 194 125 B | Chunk 1-2 | 4129 B (`Build_PipelineMK2_C`) | 5 |

Drei Schlüsse: der Objektkopf ist fast immer **größer als ein Chunk** und läuft über Chunks hinweg;
**einzelne Objekt-Blobs überschreiten Chunkgrenzen** (5-7 pro großem Blueprint, jeweils über genau eine
Grenze); ein Objekt-Blob, das **selbst** größer als 128 KiB ist, kommt im Korpus nicht vor (größtes
Blob 4129 B). Alle diese Fälle liegen in den 85 byte-identischen Dateien – die Chunk-Neuschrift ist
damit an echten Daten belegt (Einzelheit in [blueprint-format.md](blueprint-format.md) §4).

**Was der Durchlauf lässt:** die zwei Deflate-Endblock-Fälle bleiben eine **gemessene, dokumentierte
Ausnahme** (1 Byte, Body identisch, Datei selbst konsistent, gegenseitig lesbar) und werden in
der C#-Vergleich (§2.1) **nicht** wegexemptiert – dort liefen weiterhin die ausgewählten
Referenzfälle, die byte-genau gleich sind. Ein Blueprint **nur mit Rohren** (für die
Rohr-Absolutkosten) enthält dieser Korpus nicht: von 16 Blueprints mit Rohren hat jeder zugleich
Bänder oder Aufzüge (am nächsten: `Aluschrott Raffinerie.sbp`, 6625 B, 4 Rohre, 0 Bänder, 3 Aufzüge).

---

### 4.18 Der Zeichenvergleich an der C#-Sammlung nachgemessen (gemessen 2026-12-12)

§4.17 d belegt, **dass** die Klassen- und Gruppenlisten in Rust dieselbe Reihenfolge haben wie in C#.
Welche **Regeln** dabei gelten, war bis dahin ein Modell (was gewinnt bei gleicher Grundform, werden
Ziffern als Zahlen behandelt). Nachgemessen wird das jetzt direkt an der C#-Laufzeit, mit dem
Vergleichstyp, den die C#-Fassung tatsächlich benutzt.

**Was die C#-Fassung benutzt** (unverändertes Original aus dem C#-Referenz-Repository):

| Stelle in der C#-Fassung | Sammlung | Vergleich |
|---|---|---|
| `Sbp\Inspector.cs` Zeile 21 | `SortedDictionary<string, int> ClassCensus = new()` | keiner angegeben → `Comparer<string>.Default`, kulturgeführt |
| `Sbp\BeltEditor.cs` Zeile 47 | `TokenHits = new()` | ebenso kulturgeführt |
| `Sbp\BeltEditor.cs` Zeile 40 | `UntouchedPipeParts = new(StringComparer.Ordinal)` | ausdrücklich byte-genau |

Rust bildet genau das nach: gedruckte Listen über `culture_cmp`, `UntouchedPipeParts` als `BTreeMap`
(byte-genau, `crates\core\src\plan.rs` Zeile 76 und 83 – für die ASCII-Namen im Korpus ist das
dasselbe).

**Der Messaufbau** (`T:\TEMP\opencode\sfresearch\dotnetprobe`, außerhalb des Repos, nicht
eingecheckt): `probe.csproj` (Ziel `net10.0`, `InvariantGlobalization=false`), dotnet-Sdk 11.0.100,
`CurrentCulture` **de-DE** (LCID 1031) – dieselbe Kultur, unter der auch `SbpUpDowngrade.exe` läuft.
47 Zeichenpaare werden mit fünf Vergleichsarten und dem Rust-Modell verglichen (Protokoll
`probe.log`, Auswertung `probe-zaehlen.ps1` → `probe-zaehlen.log`):

| Vergleichsart | Vorzeichen gleich mit `Comparer<string>.Default` |
|---|---|
| `CultureInfo.CurrentCulture.CompareInfo` | 47 von 47 |
| `CultureInfo.InvariantCulture.CompareInfo` | 47 von 47 |
| `string.CompareOrdinal` (byte-genau) | 17 von 47 (30 verschieden) |
| `StringComparer.InvariantCultureIgnoreCase` | 28 von 47 (19 verschieden) |
| Rust-Modell `culture_cmp` | **47 von 47** |

`CurrentCulture` und `InvariantCulture` unterscheiden sich hier in keinem einzigen Paar – die
deutsche Kultur bringt also gegenüber der kulturlosen Vergleichung nichts Extrares. Byte-genau
(`Ordinal`) unterscheidet sich dagegen in 30 von 47 Paaren, und das ist genau der Fall, der §4.17 d
auf 10 von 146 Blueprints gezeigt hat.

**Die Regeln, jeweils gemessen:**

| Regel | Gemessene Paare (`Comparer<string>.Default`) |
|---|---|
| `_` steht vor Buchstaben | `A_B` < `AA` (‑1), `Build_` < `BuildA` (‑1), `Build_Pipeline` < `Build_PipelineMK2` (‑1) |
| `_` steht vor Ziffern | `a_1` < `a1` (‑1), `Build_01` < `Build01` (‑1), `Build_1x1` < `Build1x1` (‑1) |
| `_` steht vor andern Satzzeichen | `a_b` < `a-b` (‑1) |
| andre Satzzeichen stehen vor Buchstaben | `a-b` < `ab` (‑1), `a b` < `ab` (‑1), `a.b` < `ab` (‑1), `a'b` < `ab` (‑1) |
| Buchstaben werden Groß-/Kleinschreibung-unabhängig verglichen | `a` < `B` (‑1), `Build_PipelineMK2` < `Build_PipeSupportStackable` (‑1), `Build_PipelineSupportWallHole` < `Build_PipeSupportStackable` (‑1) |
| **gleiche Grundform: Kleinbuchstabe zuerst** | `Build_Filter` < `Build_FILTER` (‑1), `Mk6` < `MK6` (‑1), `aB` < `Ab` (‑1), `Build_Assemblermk1` < `Build_AssemblerMk1`, `ärger` < `Ärger` (‑1), `Build_Roof_a_01` < `Build_Roof_A_01` |
| Ziffern werden Zeichen für Zeichen verglichen, **nicht als Zahl** | `Mk10` < `Mk9` (‑1), `Mk10` < `Mk2` (`Mk2` > `Mk10`: +1), `Mk100` < `Mk9` (`Mk9` > `Mk100`: +1), `a1` < `ab` (‑1), `1x1` < `xy` (‑1) |

**Dieselbe Regel an der echten Namensliste:** 194 Klassennamen aus dem Zensus aller 146
Korpus-Stammdaten (`sammle-namen.ps1` → `namen.txt`, Protokoll `sammle-namen.log`: 146/146 `info`-Läufe,
194 eindeutige Namen), sortiert mit dem `SortedDictionary`-Standardvergleich, byte-genau, und mit
`culture_cmp` (`kulturvergleich.rs`, dieselbe Schlüsselbildung wie `crates\cli\src\main.rs`;
Auswertung `folge-vergleich.ps1` → `folge-vergleich.log`):

| Reihenfolgen im Vergleich | verschiedene Positionen |
|---|---|
| C#-Standardvergleich gegen Rust `culture_cmp` | **0 von 194** |
| C#-Standardvergleich gegen C#-byte-genau | 42 von 194 |
| Rust `culture_cmp` gegen C#-byte-genau | 42 von 194 |

Beispiel aus der Liste: byte-genau steht `Build_FoundationGlass_01` vor `Build_Foundation_8x1_01`,
in beiden Fassungen mit kultureller Vergleichung umgekehrt (`_` vor `G`). Die Liste enthält **keinen**
Namen, der sich nur durch Groß-/Kleinschreibung unterscheidet – die Kleinbuchstaben-Regel ist also an
dieser Liste nicht unterscheidbar, sondern nur über die Paartabelle belegt.

**Was das lässt:** die Schlüsselbildung von `culture_cmp` (Grundform kleingeschrieben, `_` auf Platz 1,
Kleinbuchstabe vor Großbuchstabe) ist damit an der C#-Laufzeit belegt statt angenommen; der Test
`zeichenvergleich_wie_die_cs_fassung` schreibt genau diese Paare fest. **Nicht** nachgebaut ist echte
ICU-Kollation: `culture_cmp` vergleicht die kleingeschriebene Zeichenkette zeichenweise (Gewicht für
`_`, anderes Satzzeichen, Buchstabe) und nicht über die mehreren Gewichtsebenen einer ICU-Tabelle –
was die Paartabelle an den gemessenen Fällen (auch `ärger`/`Ärger`) abdeckt, ist dort aber nicht
ebenenweise nachgerechnet. Für Klassennamen – ausschließlich ASCII mit `_` – reicht das Modell,
und dort ist die Übereinstimmung vollständig (0 von 194 Positionen verschieden). Nach dieser Messung
erneut gefahren, alle Exit 0: `cargo test --workspace` 103 Prüfungen (Stand damals; heute 117, §4.15), `cargo clippy --workspace
--all-targets`, der C#-Vergleich „Vergleich: Rust und C# gleich" (Grundordner
`parity-031207`), `tools\publish.ps1 -Component cli,gui -Check` (`publish-kultur.log`; Kommandozeile
1 339 392 B / 1 284 120 B / 1 285 968 B, Oberfläche unverändert), die Fenstersuite gegen diese
veröffentlichten Dateien (**194/194**, `suite-gui-rs-publish-kultur.log`), `tools\crossos-check.ps1`
(25 Fälle, `crossos-031603`), und der Korpuslauf `korpus-parity-030706` mit denselben Zahlen wie §4.17
(85 von 87 byte-identisch, 2 Deflate-Endblock-Fälle).

---

### 4.19 Kosten-Rückrechnung über echte Blueprint-Köpfe (gemessen 2026-12-12)

Frage: stimmt die Kosten-Tool-Regel aus [belts-and-costs.md](belts-and-costs.md) §4 mit den Baumengen
überein, die ein Blueprint-Kopf für das Bandmaterial postet? Der Kopf postet je Material **summiert**,
und Bänder und Aufzüge derselben Mark teilen denselben Posten (`Desc_SteelPlate` bei Mk3 bis
`Desc_FicsiteMesh` bei Mk6) – deshalb ist die Gegenrechnung möglich.

**Weg** (Helfer außerhalb des Repos, wie der Korpus in §4.17):
`T:\TEMP\opencode\kosten-rueckrechnung-v2.ps1` fährt über jeden Spieloriginal-Bauplan zwei Läufe –
`info <datei> --verbose` (Kostenposten und Klassen-Zensus) und `<datei> -1 --dry-run --verbose`
(Länge und Abschnittszahl jedes Bandes und Aufzugs) –, zieht die bekannten Flachkosten aller übrigen
Objektklassen ab (Forschungstabellen `T:\TEMP\opencode\sfresearch\`, zusammen 191 Klassen) und schreibt
je Datei und Mark eine Zeile nach `T:\TEMP\opencode\kosten-rueckrechnung\rueckrechnung2.csv`.
Ausgewertet mit `kosten-regelvergleich.ps1` (neun Modelle), `kosten-faktoren.ps1` (Faktorprüfung) und
`kosten-restfehler.ps1` (Ausschläge).

| Auszählung | Gemessen |
|---|---|
| Spieloriginale | 145 (die 146 aus §4.17 ohne `(Neu) 4x Mixer Mk6.sbp`) |
| Paare **Datei und Mark** | 134 |
| davon **eindeutig** (keine Klasse ohne Kostensatz im Blueprint, Zutat wird von keiner anderen Klasse verbraucht) | **62** |
| Paare mit Klassen ohne Kostensatz | 44 Paare in 36 Dateien, 33 Klassenarten |
| Paare, deren Zutat auch anderen Klassen gehört | 28 |

**Faktorenprüfung** (Einheiten je Meter; Summe je Datei und Mark, dort gerundet; Protokolle
`T:\TEMP\opencode\kosten-faktoren-final.log` für alle 62 Paare und
`T:\TEMP\opencode\kosten-gruppenfaktoren.log` für die drei Gruppen untereinander). „abgerundet /
kaufmännisch / aufgerundet“ nennt die drei Rundungen auf Dateiebene:

| Gruppe | Bänder | Aufzüge | von der Gruppe exakt | Modell über dem Kopf |
|---|---|---|---|---|
| 46 Paare ohne Aufzüge | 1 je 2 m | – | 33 abgerundet, 34 kaufmännisch, 30 aufgerundet | 0 / 3 / 10 |
| 46 Paare ohne Aufzüge | 1 je 1 m | – | 0 (alle drei Rundungen) | 46 |
| 12 Paare mit Bändern **und** Aufzügen | 1 je 2 m | 1 je 2 m (wie beim Band) | 0 | 0 (der Kopf hat immer mehr) |
| 12 Paare mit Bändern **und** Aufzügen | 1 je 2 m | 1 je 1 m (= doppelter Ansatz) | 5 abgerundet, 4 kaufmännisch, 4 aufgerundet | 2 / 4 / 5 |
| 12 Paare mit Bändern **und** Aufzügen | 1 je 2 m | 1,5 je 1 m oder 2 je 1 m | 0 | 12 |
| 12 Paare mit Bändern **und** Aufzügen | 1 je 1 m | 1 je 2 m (Aufzug wie Band) | 0 | 9 (Rest unter dem Kopf) |
| 4 Paare nur mit Aufzügen | – | 1 je 1 m | 4 (bei allen drei Rundungen, Summe der Beträge 0) | 0 |
| 4 Paare nur mit Aufzügen | – | 0,5 je 1 m | 0 | 0 (der Kopf hat immer mehr) |
| 4 Paare nur mit Aufzügen | – | 1,5 je 1 m **oder** 2 je 1 m | 0 | 4 bzw. 4 |

**Rundung**, über alle 62 eindeutigen Paare:

| Modell | exakt | innerhalb 1 Einheit | Summe der Beträge | Summe Kopf − Modell | Modell über dem Kopf |
|---|---|---|---|---|---|
| Tool-Regel je Objekt `max(1, ceil(m/2))`, Aufzug ×2 | 19 | 36 | 172 | −172 | 43 |
| je Objekt `max(1, m/2)` (ohne Aufrunden) | 31 | 51 | 71,23 | +54,92 | 16 |
| je Objekt kaufmännisch, mindestens 1 | 35 | 50 | 74 | −66 | 26 |
| je Objekt abgerundet, mindestens 1 | 15 | 36 | 303 | +303 | 0 |
| Summe der Meter, ohne Rundung | 32 | 53 | 69,74 | +57,41 | 15 |
| Summe, aufgerundet | 38 | 52 | 72 | +38 | 15 |
| Summe, kaufmännisch gerundet | 42 | 54 | 71 | +57 | 7 |
| Summe, abgerundet | **42** | 54 | 74 | +70 | 2 |

**Was das heißt** (Deutung in [belts-and-costs.md](belts-and-costs.md) §4):

- Die **Faktoren** sind gemessen gestützt: 1 Material-Einheit je 2 m Band, doppelter Ansatz je Aufzug.
  Kein anderes Faktorpaar trifft eines der **12 Paare mit Bändern und Aufzügen**; bei den 4 Paaren ohne
  Bänder entscheidet allein der Aufzug, und dort trifft ebenfalls nur 1 Einheit je 1 m Aufzug. 1 Einheit
  je 1 m Band liegt in **allen 46** Paaren ohne Aufzüge über dem, was der Kopf hergibt.
- Die **Rundung je Objekt** (die der Tool benutzt) ist eine **obere Grenze**: sie liegt in 43 der 62
  Paare über dem Kopf und in **keinem** darunter. Die Summenrechnung auf Dateiebene liegt in nur 2 Paaren
  über dem Kopf – `AKW Anschluss.sbp` Mk6 (Kopf 33, Modell 34) und `WH Anlieferung (unten).sbp` Mk5
  (44 gegen 45), je 1 Einheit – und trifft dort wie sonst in 42 von 62 Paaren exakt.
- Die 44 Paare mit Klassen ohne Kostensatz sind keine Beweise: die Forschungstabellen kennen u. a.
  `Build_ConveyorAttachmentSplitterLift`, `Build_ConveyorAttachmentMergerLift`, `Build_Ladder`,
  `Build_LargeVent` und mehrere Wand-, Fenster- und Torelemente nicht (33 Klassenarten). Das ist der
  Grund, warum diese Rückrechnung **nichts an der Tool-Logik ändert**: der Tool verschiebt weiterhin
  Identität statt Menge (belts-and-costs.md §5), die Rückrechnung ist eine unabhängige Kontrolle der
  Einheiten, kein zweiter Rechenweg.

---

### 4.20 Startpfad der Oberfläche: Argument gegen gemerkten Pfad (gemessen 2026-12-12, gefixt)

**Was nachgemessen wurde.** Die Oberfläche liest beim Start die Einstelldatei
(`%APPDATA%\SbpUpDowngrade\gui-settings.json`) und nimmt als Ziel den gemerkten Zielpfad. Die Frage war,
ob ein **Ziel als Startargument** davor gewinnt. Geholfen hat `T:\TEMP\opencode\bild-zielvergleich.ps1`:
zwei Starts derselben Datei, einmal mit dem Suite-Ziel `…\sbpupdowngrade-gui-rs\demos` (4 Baupläne), einmal
mit dem Korpus `…\korpus-sbp\muster` (316 `.sbp`); die Einstelldatei stand dabei **immer** auf `demos`.
Gelesen wurden nach dem Start das Zielfeld (`TargetBox` über UI-Automation), die Zahl der Tabellenzeilen
und der SHA256-Vorspann des `--bild`-Abgriffs.

**Erster Lauf – der Fehler (`T:\TEMP\opencode\bild-zielvergleich.log`):**

| Startargument | Zielfeld im Fenster | gespeichertes Ziel | Zeilen | Bild-Hash (Vorspann) |
|---|---|---|---|---|
| `…\demos` | `…\sbpupdowngrade-gui-rs\demos` | `…\sbpupdowngrade-gui-rs\demos` | 6 | `927CC24BD28A09D0` |
| `…\muster` | **wieder `…\sbpupdowngrade-gui-rs\demos`** (das Argument war nicht zu sehen) | `…\demos` | 6 | `927CC24BD28A09D0` (derselbe) |

Das Argument war also **wirklich ignoriert**: Zielfeld, Einstelldatei und Bild zeigten in beiden Läufen
dasselbe. Verursacht durch `restore_preferences` in `crates\gui\src\app.rs`: es schrieb `settings.target`
über `self.target` – die Vorbelegung aus dem Argument war damit weg. Die C#-Fassung macht es anders
(`InitialTarget(args, _settings)` in `Wpf\MainWindow.xaml.cs`: erst das Argument, sonst der gemerkte Pfad,
sonst der Blueprint-Ordner des Spiels).

**Zweiter Lauf nach dem Fix (`T:\TEMP\opencode\bild-zielvergleich-2.log`):**

| Startargument | Zielfeld im Fenster | gespeichertes Ziel | Zeilen | Bild-Hash (Vorspann) |
|---|---|---|---|---|
| `…\demos` | `…\sbpupdowngrade-gui-rs\demos` | `…\sbpupdowngrade-gui-rs\demos` | 6 | `927CC24BD28A09D0` |
| `…\muster` | `…\korpus-sbp\muster` | `…\korpus-sbp\muster` | 6 | `9991D0DEE643EF27` (**verschieden**) |

Dazu der Inhaltstest `T:\TEMP\opencode\bild-inhalt.ps1` (`bild-inhalt.log`): beide Ordner im selben
Aufbau gestartet – 4 Dateien gegen 316 Dateien, Bild-Hash `927CC24BD28A09D0` gegen `9991D0DEE643EF27`,
Farbklassen 3 491 gegen 3 501. Die Zeilenzahl ist kein Beweis (auf diesem 1024-×-768-Schirm sind ohnehin
nur sechs Tabellenzeilen sichtbar, in beiden Fällen sechs); Beweis sind **Zielfeld und Bild**, und die
unterscheiden sich. Das Fenster zeigt also den argumentierten Ordner, und der Abgriff malt ihn.

**Was danach gehalten wird:** fünf Einzelprüfungen in `crates\gui\src\app.rs` (`startargument_hat_vorrang`,
`ohne_argument_gilt_der_gemerkte_pfad`, `unvorhandener_argument_weicht_zurueck`,
`sprache_und_bild_sind_kein_ziel`, `bildpfad_aus_beiden_schreibweisen`, §4.15). Die Suite
`tools\gui-test-rs.ps1` bleibt davon unberührt: sie startet die Oberfläche mit dem Argument ihres eigenen
Demos und prüft weiterhin **192** Prüfungen ohne Foto-Zweig und **194** mit (Protokolle
`suite-gui-rs-target.log` 192, `suite-gui-rs-target-shot.log` **194/194**, auf dem Stand mit Fenstericon
`suite-gui-rs-icon.log` 192 und `suite-gui-rs-icon-shot.log` **194/194**, und auf dem endgültigen Stand
`suite-gui-rs-lf-publish-shot.log` **194/194** gegen die veröffentlichte Datei, §4.10).

---

### 4.21 Fenstericon der Oberfläche (gemessen 2026-12-12)

**Was gelegt wurde.** Die Rust-Oberfläche zeigt dasselbe Icon wie die C#-Fassung. Die Vorlage liegt im
Repo unter `assets\` (seit dem ersten Commit `2c539e4` geprüft, in beiden Projekten bytegleich:
`SbpUpDowngrade-16.png` `DC17940F90284889`, `SbpUpDowngrade-32.png` `BB1B0F3F5F1E2012`,
`SbpUpDowngrade.ico` `1011B9D74DB12843`, `SbpUpDowngrade.png` `363533CAB336FC3A`). Damit der Bau keine
Bildbibliothek braucht, liest `tools\icon-aus-png.ps1` die Vorlage (System.Drawing, Windows) und schreibt
die Pixel als Rust-Konstante `crates\gui\src\icon.rs` (die Datei immer mit LF – `.gitattributes` verlangt
`eol=lf`, und CRLF blockiert `git add`): **32 × 32 = 1024 Pixel, 4096 Bytes,
992 undurchsichtige Pixel, 461 verschiedene Farbwerte**. `crates\gui\src\main.rs` gibt sie über
`viewport.with_icon(egui::IconData { … })` weiter. 32 ist bewusst gewählt: `egui::IconData` verlangt ein
quadratisches Bild, dessen Seite durch vier teilbar ist.

**Erster Versuch – gemalter Fehler.** Mit den unveränderten Alpha-Werten der PNG erschien am Fenster ein
**schwarzes Quadrat mit hellem Zeichen** statt des blauen Icon-Vorbilds. Nachgemessen: 32 × 32,
**101 Farbtöne**, nur **411 von 1024** Pixeln nicht schwarz, häufigster Farbton `0,0,0` mit 613 Pixeln
(`T:\TEMP\opencode\icon-vergleich.log`). Ursache: winit 0.30.13 baut aus den übergebenen RGBA-Pixeln ein
Windows-Icon (`CreateIcon`, in `winit-0.30.13\src\platform_impl\windows\icon.rs`) und gewinnt die
**Maskenebene** aus den Alpha-Werten (ein Byte je Pixel) – teilweises Alpha überschreibt Farbbereiche der
Farbfläche. `tools\icon-aus-png.ps1` malt deshalb standardmäßig `-Alpha deckend`: durchsichtige Pixel
werden über die Grundfarbe `21,26,33` (die dunkelste Fläche des Vorbilds) gemischt, Alpha wird überall auf
255 gesetzt. Dazu die Einzelprüfung `jedes_pixel_ist_undurchsichtig` (§4.15). `-Alpha unverandert`
schreibt die Vorlage unverändert, für Vergleichszwecke.

**Nachweisweg.** Bildschirmabgriffe des Fensters scheiden aus (bei dieser Oberfläche zeigen
`CopyFromScreen`/`PrintWindow` auf der Client-Fläche einfarbige Flächen, §4.13). Nachweis ist, was
**Windows am Fenster trägt**: `tools\icon-nachweis.ps1` fragt `WM_GETICON` (groß `ICON_BIG`, klein
`ICON_SMALL`), holt mit `GetIconInfo` die echte Kantenlänge und zeichnet das Icon mit `DrawIconEx` in ein
32-Bit-Speicherbild; gezählt werden Farbtöne, nicht schwarze Pixel, wörtliche Treffer gegen die
Vorbild-Farbpalette (461 undurchsichtige Farbwerte) und Treffer in Vorbild-**Nähe** (Farbtonstufe 32 je
Kanal, Nachbarestufen mitgezählt – das Maß trifft auch nach Windows-Herunterskalierung).

| Gemessen an | Icon | Farbtöne | nicht schwarz | Farbton wörtlich | Farbton in Nähe |
|---|---|---|---|---|---|
| `publish\windows\sbpupdowngrade-gui.exe` (groß) | 32 × 32 | 454 | 1023 / 1024 | 900 (**87,9 %**) | 1024 (**100 %**) |
| dieselbe Datei (klein, Windows-Verminderung) | 16 × 16 | 209 | 256 / 256 | 46 (18 %) | 256 (**100 %**) |
| C#-Fassung `SbpUpDowngrade.Gui.exe` (groß, zum Vergleich) | 32 × 32 | 141 | 976 / 1024 | 601 (58,7 %) | 1024 (100 %) |
| C#-Fassung (klein) | 16 × 16 | 66 | 244 / 256 | 117 (45,7 %) | 256 (100 %) |

Protokolle: `T:\TEMP\opencode\icon-nachweis-lf.log` (Aktualstand gegen
`target\release\sbpupdowngrade-gui.exe`) und `icon-nachweis-lf-publish.log` (dieselbe Prüfung gegen die
veröffentlichte Datei) – je **7 Prüfungen, 0 Fehler**, Exit 0. Davor, vor der Zeilenenden-Korrektur des
Icon-Quelltextes: `icon-nachweis-final.log`, `icon-nachweis-publish.log` und `icon-nachweis-repo.log`
(je 7 Prüfungen, 0 Fehler) sowie `T:\TEMP\opencode\icon-nachweis-csharp.log` (C#-Vergleichslauf).
Bildabgriffe:
`T:\TEMP\opencode\fenstericon-lf.png`, `fenstericon-lf-publish.png`, `fenstericon-final.png`,
`fenstericon-rust-publish.png` und `fenstericon-rust.png` – alle fünf Icon-Abgriffe der Rust-Fassung sind
bytegleich (`B3B48A1385E14B5D`, 1 921 B). Die 60-%-Latte für wörtliche
Treffer gilt dem **großen** Icon der Rust-Datei (gemessen 87,9 %); beim kleinen Icon verlangt das Skript
nur die Farbton-Nähe und meldet den wörtlichen Anteil als Hinweis, weil Windows dort Farben mischt. Der
C#-Vergleichslauf erreicht die wörtliche Latte nicht (58,7 %): sein Icon kommt aus der `.ico`-Datei mit
eigener Maskenebene (48 schwarze Pixel) – deshalb ist dieser Lauf ein **Vergleich**, keine Prüfung der
Rust-Fassung. Diese Latte gilt nur, solange die gemessene Kantenlänge dem Vorbildmaß entspricht – dazu der
nächste Abschnitt.

**Derselbe Nachweis bei anderer Windows-Icongröße (gemessen 2026-12-12, dieser Stand).** Bei den Läufen auf
dem aktuellen Stand meldet `GetIconInfo` für **dieselbe** veröffentlichte Datei **48 × 48** (groß) und
**24 × 24** (klein); `GetSystemMetrics(11)/(12)` = 48, `(49)/(50)` = 24. In den Läufen weiter oben waren es
32 × 32 und 16 × 16 – die Datei ist unverändert (Icon-Vorspanne `E7F69E4FAA3A1A19`), die Systemgröße der
Icon-Ebenen ist es nicht. Windows rechnet die Icon-Ebene auf die gerade gültige Systemgröße um und mischt
dabei Farben: die Rust-Datei (32-er Quelle) kommt bei 48 × 48 auf **28 %** wörtliche Farbton-Treffer, die
C#-Fassung (eigener 48-er Eintrag in der `.ico`) auf **62 %** – beide mit 100 % Farbton-Nähe. Ein erster
Lauf auf diesem Stand scheiterte genau daran (`T:\TEMP\opencode\icon-nachweis-validate.log`, Exit 1:
„28 % der Pixel tragen einen Farbton des Vorbilds (erwartet ab 60 %)"), weil die Suite die wörtliche Latte
an ein umgerechnetes Icon legte. Seither gilt im Skript: **wörtliche Farbton-Treffer werden nur verlangt,
wenn die gemessene Kantenlänge der des Vorbilds entspricht**; ist Windows umgerechnet, fragt die Suite die
Hell-/Dunkel-Verteilung ab – helle Pixel (Luminanz ab 100) ab 10 %, hellster Pixelwert ab 150. Ein schwarzes
Quadrat oder ein fremdes Bild fällt an beiden Schwellen durch, die Farbton-Nähe (ab 90 %) und der
Anteil nicht schwarzer Pixel (ab 88 %) bleiben in beiden Fällen Pflicht.

| Gemessen an (Windows-Icongröße 48 × 48 / 24 × 24) | Icon | Farbtöne | nicht schwarz | wörtlich | in Nähe | helle Pixel | hellster Pixel |
|---|---|---|---|---|---|---|---|
| `publish\windows\sbpupdowngrade-gui.exe` | groß | 1 193 | 2 296 / 2 304 | 644 (28 %) | 2 304 (**100 %**) | **17,9 %** | **233** |
| dieselbe Datei | klein | 399 | 575 / 576 | 121 (21 %) | 576 (**100 %**) | **18,6 %** | **225** |
| C#-Fassung `SbpUpDowngrade.Gui.exe` (Vergleich) | groß | 256 | 2 068 / 2 304 | 1 428 (62 %) | 100 % | 18,9 % | 210 |
| C#-Fassung (Vergleich) | klein | 78 | 544 / 576 | 378 (65,6 %) | 100 % | 29,3 % | 206 |

Dieselbe Rechnung am Vorbild `SbpUpDowngrade-32.png`: 992 undurchsichtige Pixel, **30,9 %** davon hell,
hellster Pixelwert 229. Rust und C# liegen bei der Hellverteilung beieinander (17,9 % gegen 18,9 %,
hellster Pixelwert 233 gegen 210), und die Abgriffe zeigen dasselbe Zeichen:
`T:\TEMP\opencode\fenstericon-rust-48.png` gegen `fenstericon-csharp-48.png` (der Abgriff des kleinen Icons
heißt jeweils genauso mit angehängtem `-klein`). Protokolle: `icon-nachweis-rust48.log` (Rust,
veröffentlichte Datei) und `icon-nachweis-csharp48.log` (C#-Vergleich) – je **10 Prüfungen, 0 Fehler**,
Exit 0.

**Was dieser Nachweis nicht hergibt.** Der Abgriff zeigt das von Windows gezeichnete Icon (Taskleiste,
Alt-Tab, Titelleiste), nicht das gemalte Fenster. Versuche, das Icon aus der Titelleiste des Fensters
abzuschneiden, sind verworfen: der C#-Abgriff des Titelleistenfelds kam einfärbig `0,0,0` zurück
(unbeschriebenes Feld erwischt, `T:\TEMP\opencode\icon-nachweis5-deckend.log`) – solche Zahlen sind nicht
zitierbar. Auf Linux ist der Icon ebenso eingebaut, aber dort nicht mit diesem Weg gemessen (kein
UIA/Win32 unter WSL, §4.14).

**Größenwirkung.** Das Icon bewegt nur die Oberflächen-Dateien: windows 8 566 784 → **8 571 904 B**
(+ 5 120 B), linux 13 214 984 → **13 219 848 B** (+ 4 864 B); die drei Kommandozeilen-Dateien sind
bytegleich geblieben (§4.10).

---

### 4.22 Schlussabgleich auf dem committeten Stand `9adcf75` (gemessen 2026-12-12)

Nach dem Icon-Schritt ist die ganze Werkzeugkette noch einmal gegen denselben Stand gefahren worden –
alle Protokolle in `T:\TEMP\opencode\`, alle Exit 0:

| Lauf | Protokoll | Ergebnis |
|---|---|---|
| Klon-Nachweis | `clone-test-rs-icon.txt` | 66 Textdateien, 0 CRLF-Zeilen, 0 BOM; Bau im Klon ohne Warnungen (§9) |
| Rundlauf | `final-roundtrip.log` | 5 Fälle OK (drei byte-identisch, +2/−2 mit Body-Längen-Unterschied, ±10 nur Stufen-Ziffern) |
| Kommandozeile | `final-cli-test.log` | 27 Fälle / 30 Prüfungen OK |
| Stapelmodus | `final-batch-test.log` | 10 Szenarien / 29 Prüfungen OK |
| Gruppen | `final-groups-test.log` | 68 Prüfungen OK |
| C# gegen Rust | `final-parity-check.log` | vier Suiten, Dateien 14 / 102 / 9 / 170, Ausgabenzeilen 159 / 117 / 354 / 90 – je **0 Abweichungen**, „Vergleich: Rust und C# gleich" |
| Windows-Rust gegen Linux-Rust | `final-crossos-glibc.log`, `final-crossos-musl.log` | je 25 Fälle, Dateien 22 / 22, **0 Abweichungen** (davon 2 nur Zeilenenden), „Vergleich: Windows und Linux gleich" |
| Fenstersuite ohne Foto-Zweig | `suite-gui-rs-lf-publish.log` | **192 Prüfungen, 0 Fehler** gegen die veröffentlichte Datei |
| Fenstersuite mit Foto-Zweig | `suite-gui-rs-lf-publish-shot.log` | **194 Prüfungen, 0 Fehler** gegen dieselbe Datei (§4.10) |
| Veröffentlichung, dritter bis fünfter Lauf | `publish-lf-3.log`, `publish-lf-4.log`, `publish-lf-5.log` + `publish-endkontrolle.ps1` | fünf Binärdateien bytegleich zu `publish-lf-1.log`, **0** abweichende Doku-Kopien (§4.10) |
| Doku-Frische | `docs-check-lf.log` | „ERGEBNIS: Doku-Prüfung OK" |

Der Klon-Lauf ist hier Pflicht, weil dieser Stand drei neue versionierte Dateien bringt
(`crates\gui\src\icon.rs`, `tools\icon-aus-png.ps1`, `tools\icon-nachweis.ps1`) – siehe §9 und
Fallenpunkt 42 in `AGENTS.md`.

---

### 4.23 Blob-Gegenprobe als Standard beim Schreiben (gemessen 2026-12-12)

Die C#-Fassung liest die Objekt-Blobs nur gegen, wenn `--validate` dabeisteht. Der Port prüft jetzt bei
**jedem** Schreiblauf standardmäßig: jede geschriebene Datei wird neu eingelesen und jeder Objekt-Blob mit
den geschriebenen Bytes verglichen. `--validate` schaltet zusätzlich die Bestätigungsmeldung ein,
`--no-validate` schaltet die Prüfung aus; stehen beide da, gilt die **letzte** Flagge
(`validate_choice()` in `crates\cli\src\main.rs`). Im Kern trennt `EditOptions::validate` (Prüfung an oder
aus) von `EditOptions::validate_report` (Meldung an oder aus); im Stapel heißen dieselben Flaggen
`BatchOptions::validate_report` und `BatchReport::report_validation` (`crates\core\src\batch.rs`).

**Nachgemessenes Verhalten** (veröffentlichte windows-Kommandozeile, `4x Mixer Mk6.sbp` mit 803 Objekt-Blobs,
Delta −1, `--no-groups`; Protokoll `T:\TEMP\opencode\validate-verhalten3.log`):

| Aufruf | Konsolenzeilen | `Blob-Prüfung`-Zeile |
|---|---|---|
| `<datei> -1` (Standard, keine Flagge) | 32 | keine |
| `<datei> -1 --validate` | 33 | `Blob-Prüfung: 803/803 Objekte byte-genau gelesen` |
| `<datei> -1 --no-validate` | 32 | keine |
| `<datei> -1 --validate --no-validate` | 32 | keine (letzte Flagge gewinnt) |
| `<datei> -1 --no-validate --validate` | 33 | ja |
| `info <datei>` | 39 | keine (`info` bleibt opt-in) |
| `info <datei> --validate` | 40 | ja |

**Im Stapel** (zwölf echte Korpus-Blueprints, davon einer geschrieben, elf übersprungen, 20 Warnungen;
Protokoll `T:\TEMP\opencode\validate-stapel2.log`): die Konsole zeigt ohne `--verbose` **keine** Blob-Zeile –
49 Zeilen, mit und ohne `--validate` dieselbe Zahl. Mit `--verbose` sind es 82 Zeilen ohne Meldung und
**83** mit `--validate`: je geschriebener Datei eine Zeile, übersprungene Dateien werden nicht gegengelesen.
Mit `--report bericht.txt` steht die Zeile in der Berichtdatei (1 Zeile mit `--validate`, 0 ohne Flagge,
0 mit `--no-validate`). Das ist dasselbe Muster wie in der C#-Fassung, die die Zeile ebenfalls nur im
Berichtstext führt (`Sbp\Batch.cs`: `item.Result is { ValidationTotal: > 0 }`).

**Gefundene Probleme melden sich ohne jede Flagge:** Einzelfall über `print_validation`, Stapel im
Berichtstext (Gate `report_validation || !validation_problems.is_empty()` in `batch.rs`) **und** in der
Konsolenschleife von `run_batch` (`crates\cli\src\main.rs`) – höchstens 20 Zeilen je Datei, danach
„… und N weitere". Die C#-Fassung nennt Gegenlese-Probleme im Stapel gar nicht (dort gibt es nur die
`Blob-Prüfung`-Zeile); das ist eine **bewusste Abweichung** zugunsten der Sichtbarkeit. Sie fällt in keiner
Suite auf, weil in keinem Prüffall ein Problem auftritt.

**Zwei neue Einzelprüfungen** halten das fest: `stapel_laest_die_blobprobe_stillschweigend`
(`crates\core\tests\bauplan_pruefung.rs` – Stapel mit `validate: true`, `validate_report: false` liefert
`validation_total == 803`, `validation_clean == 803`, keine Probleme, und der Berichtstext enthält kein
`803/803`) und `gegenlesen_ist_standard_und_laesst_sich_abschalten` (`crates\cli\src\main.rs`). Der Workspace
zählt seither **117** Prüfungen (11 CLI + 48 Kern + 6 Integration + 52 Oberfläche,
`cargo-test-validate3.log`), `cargo clippy --workspace --all-targets` ohne Meldung
(`clippy-validate2.log`).

**Zeitkosten** (veröffentlichte windows-Kommandozeile, Protokoll `T:\TEMP\opencode\validate-zeitmessung2.log`):

| Fall | ohne Gegenlesen | mit Gegenlesen (Standard) |
|---|---|---|
| Einzelfall, 1 Bauplan 49 618 B, Delta −1, je 5 Läufe | Median **127 ms** (122–133) | Median **128 ms** (128–130) |
| Stapel, 316 Baupläne / 4 819 887 B, 465 bearbeitete Dateien, je 3 Läufe | Median **3 697 ms** (3 658–3 883) | Median **3 988 ms** (3 975–3 994) |

Der Stapel braucht für die Gegenprobe also **291 ms mehr** (rund 8 %). Ein erster Messlauf derselben
Anordnung gegen dieselbe Datei (`validate-zeitmessung.log`) meldete 189 / 197 ms und 5 973 / 6 369 ms –
dieselbe Richtung, höhere Absolutwerte, weil damals andere Prüfsuiten gleichzeitig liefen. Die Blob-Zeile
erscheint in diesen Stapelläufen nicht im Protokoll, weil keiner `--verbose` trägt (Prüfung läuft still,
gemeldet wird im Bericht).

**Parität zur C#-Fassung dabei unverändert:** weil die Standard-Gegenprobe keine zusätzliche Zeile erzeugt,
bleiben die vier Suiten zeichengleich – cli 159 / batch 117 / roundtrip 354 / groups 90 verglichene
Ausgabenzeilen, Dateien 14 / 102 / 9 / 170, je **0 Abweichungen**
(`T:\TEMP\opencode\final-parity-validate3.log`, Grundordner `T:\TEMP\opencode\parity-validate3-080213`,
„Vergleich: Rust und C# gleich"). Ehrlich dazu: die Rust-Hilfetexte nennen **zwei** Optionzeilen mehr als
die C#-Fassung (`--validate` neu umgewidmet und `--no-validate`), und der Vergleich zählt nur die gefilterten
Suitenzeilen – die zusätzliche englische Optionszeile wurde so formuliert („print the re-read result …"),
dass sie nicht in den Filter fällt. Die Hilfetexte selbst sind also nicht identisch, und das ist der
einzige Punkt, an dem die Kommandozeile von der C#-Fassung sichtbar abweicht.

**Oberfläche absichtlich anders:** das Ankreuzfeld „Objekte gegenlesen" bleibt dort **Standard aus** – die
C#-Oberfläche ist Maßstab (`docs\gui-and-batch.md`). Ist es an, prüft **und** meldet die Oberfläche
(`validate: self.validate`, `validate_report: self.validate` in `crates\gui\src\app.rs`). Es gilt damit:
Kommandozeile prüft ohne Flagge, Oberfläche nur nach Ankreuzen.

**Protokolle dieser Änderung** (alle Exit 0): `cargo-test-validate3.log`, `clippy-validate2.log`,
`final-cli-test-validate3.log`, `final-batch-test-validate3.log`, `final-roundtrip-test-validate3.log`,
`final-groups-test-validate3.log` (Gruppen 68 Prüfungen), `final-parity-validate3.log`,
`final-crossos-validate-gnu.log` und `final-crossos-validate-musl.log` (je Dateien 22 / 22,
**0 Abweichungen**, davon 2 nur Zeilenenden), Fenstersuite gegen die veröffentlichte Datei
(`suite-gui-rs-validate.log` 192 / 192, `suite-gui-rs-validate-shot.log` 194 / 194), Veröffentlichung
`publish-lf-8.log` bis `publish-lf-14.log`, die Doku-Kopien danach `publish-lf-15.log` bis
`publish-lf-20.log` (§4.10 ebenda).

### 4.24 Fenstersuite, Fenstericon und Bildabgriff gegen die veröffentlichten Dateien (gemessen 2026-12-12)

Nach der letzten Code-Änderung (Blob-Gegenprobe, §4.23) sind Fenstersuite, Icon-Nachweis und Bildabgriff
noch einmal **gegen die veröffentlichten Dateien** gefahren worden, nicht gegen `target\release\` – auf
dem heutigen Stand `5032f70` ebenso die **vier Kommandozeilen-Suiten** gegen die veröffentlichte
Kommandozeile:

```powershell
pwsh -NoProfile -File tools\gui-test-rs.ps1 -Gui publish\windows\sbpupdowngrade-gui.exe -Cli publish\windows\sbpupdowngrade.exe -Work T:\TEMP\opencode\sbpupdowngrade-gui-rs
pwsh -NoProfile -File tools\gui-test-rs.ps1 -Gui publish\windows\sbpupdowngrade-gui.exe -Cli publish\windows\sbpupdowngrade.exe -Work T:\TEMP\opencode\sbpupdowngrade-gui-rs -Shot T:\TEMP\opencode\fenstericon-rust-final.png
pwsh -NoProfile -File tools\icon-nachweis.ps1 -Gui publish\windows\sbpupdowngrade-gui.exe
pwsh -NoProfile -File tools\cli-test.ps1      -Tool publish\windows\sbpupdowngrade.exe
pwsh -NoProfile -File tools\batch-test.ps1    -Tool publish\windows\sbpupdowngrade.exe
pwsh -NoProfile -File tools\roundtrip-test.ps1 -Tool publish\windows\sbpupdowngrade.exe
pwsh -NoProfile -File tools\groups-test.ps1   -Tool publish\windows\sbpupdowngrade.exe
```

| Prüfung gegen die veröffentlichte Datei | Ergebnis | Protokoll |
|---|---|---|
| Fenstersuite ohne Foto-Zweig | `Prüfungen: 192  Fehler: 0`, Exit **0** | `T:\TEMP\opencode\suite-gui-rs-final.log` |
| Fenstersuite mit Foto-Zweig | `Prüfungen: 194  Fehler: 0`, Exit **0** | `T:\TEMP\opencode\suite-gui-rs-final-shot.log` |
| Fenstericon derselben Datei | `Prüfungen: 10  Fehler: 0`, Exit **0** (Iconebene 48 × 48 / 24 × 24, §4.21) | `T:\TEMP\opencode\icon-nachweis-final.log` |
| Fenstersuite mit Foto-Zweig, auf dem Stand mit den breiten Pfadfeldern (**8 577 024 B**), zweimal gegen dieselbe veröffentlichte Datei | `Prüfungen: 194  Fehler: 0`, Exit **0** | `T:\TEMP\opencode\suite-gui-rs-24.log` und `suite-gui-rs-25.log` |
| Fenstericon derselben Datei auf diesem Stand | `Prüfungen: 10  Fehler: 0`, Exit **0** | `T:\TEMP\opencode\icon-nachweis-24.log` und `icon-nachweis-25.log` |
| die vier Kommandozeilen-Suiten gegen die veröffentlichte Kommandozeile (`publish\windows\sbpupdowngrade.exe`, **1 342 976 B**), Stand `5032f70` | `Rundlauf-Test: alle Fälle OK`, `CLI-Test: alle Fälle OK`, `Stapel-Test: alle Fälle OK`, `Gruppen-Test: 68 Prüfungen, alle OK`, je Exit **0** | `T:\TEMP\opencode\pub-roundtrip-test-24.log`, `pub-cli-test-24.log`, `pub-batch-test-24.log`, `pub-groups-test-24.log` |

**Der Abgriff ist größer als in den früheren Läufen – gemessene Ursache: der Schirm.** Dieser Rechner meldet
heute `\\.\DISPLAY3` mit **5120 × 2160 px** und `GetDeviceCaps(LOGPIXELSX) = 144` (**150 %** Skalierung);
die Einstelldatei hält `windowWidth 1240` / `windowHeight 820`. Das Fenster spricht in **Punkten**, der
egui-Abgriff liefert **Bildpunkte**: 1240 × 820 Punkte × 1,5 = **1860 × 1230 px**, und die Fläche bleibt
auch so, weil der Schirm größer ist (1860 × 1230 in 5120 × 2160).

| Lauf | Gemessener Abgriff |
|---|---|
| Windows-Fotozweig, letzter Lauf (`publish\windows\sbpupdowngrade-gui.exe`, **8 577 024 B**, Stand mit den breiten Pfadfeldern) | BMP **1860 × 1230 px**, **6 863 454 B**, daraus PNG **410 515 B**; Vollscan aller 2 287 800 Pixel: **4 673 Farbklassen**, Bandton `rgb(27,33,41)` 1 531 578 × (66,9 %), Fensterfarbe `rgb(18,22,28)` 175 639 × (7,7 %), Akzent `rgb(56,198,228)` 19 027 × (0,8 %); Informationskopf 40 B, Daten bei Offset 54. Derselbe Zweig einen Stand vorher (8 573 440 B): PNG 414 843 B, **4 209 Farbklassen**, Bandton 1 464 990 × (64,0 %), Fensterfarbe 233 213 × (10,2 %), Akzent 20 884 × (0,9 %) |
| Linux-Oberfläche unter WSLg (`publish\linux\sbpupdowngrade-gui`, Merkmal `wayland`, im damaligen Lauf **13 220 744 B**, heute 13 223 688 B) | BMP **1240 × 820 px**, **3 050 454 B**; Vollscan aller 1 016 800 Pixel: **2 293 Farbklassen**, Bandton `rgb(27,33,41)` 678 932 × (66,8 %), Fensterfarbe `rgb(18,22,28)` 180 560 × (17,8 %), Akzent `rgb(56,198,228)` 5 243 × (0,5 %); Informationskopf 40 B, Daten bei Offset 54 |

Der Linux-Lauf ist ein Helferlauf, keine Suite: in einen Ordner mit `4x Mixer Mk6.sbp` gestartet, Argumente
`. --lang de --bild oberflaeche-linux.bmp` unter `WAYLAND_DISPLAY=wayland-0 DISPLAY=:0`, 16 s laufen lassen,
danach abgebrochen. Das Fenster lief die ganze Zeit (kein Abbruch, kein Fensterfehler), `stdout` und `stderr`
blieben leer, und der Abgriff lag danach im Zielordner. Helper
`T:\TEMP\opencode\linux-bild-final.sh`, Bild
`T:\TEMP\opencode\linux-bild-final\oberflaeche-linux.bmp`, Fensterbild
`T:\TEMP\opencode\fenstericon-rust-final.bmp` (`.png` daneben); die Zählung beider Bilder mit
`T:\TEMP\opencode\bild-farben.ps1` in `T:\TEMP\opencode\bild-final-windows.log` und
`bild-final-linux.log`.

**Gemessene Ursache der Linux-Maße:** `/mnt/wslg/weston.log` meldet für diesen Start
`Head mode change:rdp-0 NEW width:5120, height:2160, scale:1, clientScale:1.000000` (dazu `rdp-3` und
`rdp-4` mit 3840 × 2160) – WSLg bildet den Windows-Schirm ab, und zwar **ohne eigenen Skalierungsfaktor**.
Punkte und Bildpunkte sind dort also gleich groß: das verlangte Fenster von 1240 × 820 Punkten erscheint als
1240 × 820 Bildpunkte, und weil der Abgriff 3 050 454 B = 54 + 1240 · 3 · 820 B sind, passt der Abgriff
genau dazu. Der erste Linux-Lauf derselben Art war auf dem damals gespiegelten 1024-×-768-Schirm, deshalb
 maß er 1024 × 768 / 2 359 350 B. Auszug: `T:\TEMP\opencode\wslg-weston.log`.

**Was daraus folgt und was nicht:** beide veröffentlichten Fassungen malen ihre eigene Bildphase – mit den
Themetönen des dunklen Themes (Anthrazit `rgb(18,22,28)`, Türkis `rgb(56,198,228)`) und dem Tabellenband
`rgb(27,33,41)`. Dass auf einem **Linux-Bildschirm** dasselbe zu sehen ist, bleibt auf diesem Rechner
bildlich, nicht bedient nachgewiesen: UI-Automation gibt es dort nicht (§4.14). Die früheren Zahlen
**1024 × 768 / 2 359 350 B / 3 491 Farbtöne** (§4.13) und **1024 × 768 / 2 359 350 B / 2 272 Farbtöne**
(§4.14) bleiben als Läufe auf dem damaligen 1024-×-768-Schirm ohne Skalierung stehen – dort holte Windows
das Fenster auf die Bildschirmfläche zurück, deshalb war der Abgriff so groß wie der Schirm. Der Abgriff
folgt also Fenstergröße × Skalierung, nicht der Bildschirmgröße; er ist kein Standbild des Schirms.

### 4.25 Gruppen-Test und Parität an einem echten Spielstand (gemessen 2026-12-12)

Bisher lief der Gruppen-Test immer gegen den eingefrorenen Referenzspielstand
`T:\TEMP\opencode\sfresearch\savtest\sample.sav` (17 311 102 B). An diesem Tag ist er zum ersten Mal gegen
**echte Spielstände** aus dem SaveGames-Ordner des Spiels gefahren. Von der Freigabe wird dabei **nur
gelesen**: gearbeitet wird ausschließlich mit Kopien, der Originalspielstand bleibt byte-ungeändert.

```
Spielstand-Kopie    muster-real.sav  17 350 318 B  SHA256 32932315498213C0...
                    Original: <SPIELSTAND-FREIGABE>\SaveGames\server\<SPIELSTANDNAME>_autosave_2_continue.sav
                    (17 350 318 B, vom Spiel geschrieben 2026-12-12 00:00, SHA256 gleich)
Extraktion          Gruppen 10  Blueprints 316 (aus dem echten Stand; das sind genau die 316 .sbp-Dateien)
Suite-Endstand      Gruppen-Datei am Ende 318 Namen (von der Suite geändert, siehe unten)
Suite               tools\groups-test.ps1 -Save <Kopie> -Tool publish\windows\sbpupdowngrade.exe
                    Gruppen-Test: 68 Prüfungen, alle OK        (Exit 0)
Geschrieben         Spielstand nach groups-apply 17 285 635 B, Sicherung .bak 17 350 318 B
Protokoll           T:\TEMP\opencode\groups-real-1.log   (Arbeitsordner groups-real-1)
```

**Derselbe echte Spielstand durch beide Programme.** Der C#-Vergleich (`parity-check.ps1`, §2.1) mit
`-Save` auf die Kopie und
nur der Gruppen-Suite:

```
C#:   Gruppen-Test: 68 Prüfungen, alle OK
Rust: Gruppen-Test: 68 Prüfungen, alle OK
Dateien: 339 (C#) / 339 (Rust), Abweichungen: 0
Ausgabenzeilen: C# 90 / Rust 90, Abweichungen: 0
Vergleich: Rust und C# gleich          (Exit 0)
```

Grundordner `T:\TEMP\opencode\parity-real-114712`, Protokoll `T:\TEMP\opencode\parity-real-1.log`. Verglichen
sind wie immer die geschriebenen Dateien – bei `.sav` über Dateikopf, Chunk-Tabelle und entpackten Leib –
und die ausgegebenen Zeilen; die Gruppen-Datei ist bis auf den Extraktionszeitpunkt bytegleich (§2 der
Einleitung).

**Der echte Blueprint-Ordner des Spiels** (read-only gespiegelt: 635 Dateien, davon 316 `.sbp` und 316
`.sbpcfg`) ergibt einen direkten Abgleich mit der Gruppen-Datei, die dort schon liegt:

| Vergleich | Gruppen-Datei im Spielordner | neue Extraktion |
|---|---|---|
| Spielstand | `<SPIELSTANDNAME>_autosave_2.sav`, Extraktion 2026-12-11 19:12 | derselbe Dateiname, vom Spiel zuletzt **2026-12-12 11:38** geschrieben (17 295 921 B) |
| Inhalt | 16 935 B, 552 Zeilen, **10 Kategorien**, 316 Blueprints | **10 Kategorien**, 316 Blueprints |
| Unterschiede | – | 29 Zeilen nur alt / 35 Zeilen neu: die Namenmengen unterscheiden sich um genau einen Namen auf jeder Seite (`test [Mk1]` nur in der alten Datei, `Giesserei x16 (Etage)` nur in der neuen, wo es in der neuen Unterkategorie `Giesserei` unter `Herstellung` sitzt); `Unbestimmt` führt 20 alte gegen 19 neue Namen, sonst ist der Abstand Zeilenreihenfolge innerhalb der Unterkategorie |

Der Abstand ist also **Spielstand-Drift**, kein Port-Unterschied: die Datei im Spielordner stammt vom Abend
des 11.12., der Spielstand mit demselben Namen ist jünger. Dass Rust und C# aus demselben Spielstand
dieselbe Gruppen-Datei byte-genau machen, zeigt der Lauf direkt darüber.

Der Drift ist auch **im Spielstand selbst** nachgesehen (Suche im entpackten Leib, Skript
`T:\TEMP\opencode\sav-geister-suchen.ps1`, Protokoll `T:\TEMP\opencode\sav-geister-namen-2.log`): der Name
`test [Mk1]` steht **1×** in der älteren Sicherung (`autosave2-vor-umbau.sav`, Kopie von
`<SPIELSTANDNAME>_autosave_2.sav.bak`) und **0×** in den beiden heutigen Ständen – das Spiel hat diesen Bauplan
entfernt, die zugehörige `.sbp`-Datei fehlt im Ordner. Als Kontrolle, dass die Suche Umlautnamen überhaupt
findet, dient `<SPIELSTANDNAME>`: je **2×** in allen drei Leibern, als UTF-8 und als UTF-16.

**Zwei Beobachtungen von der Freigabe, beide ohne Änderung durch diese Arbeit.** Die Gruppen-Datei des
Suite-Laufs enthält am Ende **318** Namen – das ist die von der Suite selbst veränderte Fassung, **nicht**
der Inhalt des Spielstands: sie nimmt zwei Baupläne dazu (`Test Gruppenwerkzeug`, `Prüfung mit Umlaut`) und
einen, für den sie absichtlich keine Datei anlegt (`Phantom ohne Datei`), entfernt einen (`Zeitkristall
Etage`, dessen `.sbp`-Kopie im Suite-Ordner gelöscht wird) und benennt einen um (`4x Manufaktor Mk6 [Mk1]`
→ `… [Mk1] [Mk2]`, auf der Festplatte ebenso); das sind 316 + 3 − 1 = **318** Namen, und im Suite-Ordner
stehen dazu **317** `.sbp`-Dateien – nur der Geist hat keine. Der echte Spielstand liefert **316** Namen,
und das sind genau die 316 `.sbp`-Dateien des Ordners (setzgleich, 0 Abweichungen). Die drei Suite-Namen
sind außerdem im entpackten Leib der Spielstand-Kopien gesucht worden — `muster-real.sav`
(298 082 960 B, 2 275 Chunks), `muster-autosave2.sav` (297 535 210 B, 2 271 Chunks) und
`autosave2-vor-umbau.sav` (297 895 179 B, 2 273 Chunks; die Kopie der Sicherung `.sav.bak`):
`Test Gruppenwerkzeug`, `Prüfung mit Umlaut` und `Phantom ohne Datei` kommen darin **kein einziges Mal**
vor, weder als UTF-8 noch als UTF-16. Das Werkzeug erfindet Namen ohne Bauplan-Datei nicht, es meldet sie
als „übersprungen“ (§4.8). Ebenso liegen im Blueprint-Ordner drei inhaltlich
gleiche Gruppen-Dateien, die von Hand sortiert und dabei gesichert wurden (`blueprint-groups.json`,
geschrieben 2026-12-11 20:26, `…json.bak-20261211-201947`, geschrieben 20:12, `…json.bak-20261211-202612`,
geschrieben 20:19; alle drei mit Extraktionszeit 2026-12-11 19:12) – eine Gruppen-Datei im Ordner ist also
eine **Behauptung**, die erst gegen Ordner und Spielstand geprüft werden muss.

Und `<SPIELSTANDNAME>_autosave_2.sav.bak` (17 319 453 B, 2026-12-11 20:11) im Serverordner ist eine Sicherung
eines `groups-apply`, der am Abend des 11.12. **im Spielstand** lief (genau dieses Benennungsschema legt
das Werkzeug beim Ersetzen an). Im Leib dieser Sicherung steckt der Bauplan `Giesserei x16 (Etage)` noch
nicht, im heutigen Spielstand mit demselben Namen dreimal – die `.sbp`-Datei dazu trägt die Zeit
2026-12-11 22:47. Der Stand auf dem Netzlaufwerk wird also vom Spiel weitergeschrieben; alle Läufe hier arbeiten
mit Kopien.

### 4.26 Veröffentlichungsstand 0.9.0: alle Suiten gegen die veröffentlichten Dateien (gemessen 2026-12-12)

Die letzte Messrunde vor der Veröffentlichung auf GitHub. Protokolle: `publish-lf-27.log` (Exit 0,
32 Protokollzeilen), `suite-28-cli-test.log`, `suite-28-roundtrip-test.log`, `suite-28-batch-test.log`,
`suite-28-gui-rs.log`, `crossos-28.log`, `clone-28.log`, `icon-28.log`, `release-pack-28.log`.

| Prüfung | Ergebnis des Laufes |
|---|---|
| `cargo build --release` und `cargo build` | **0 Warnungen** (Kern, Kommandozeile, Oberfläche, Dateiressourcen) |
| `cargo test --workspace` | **129 bestanden / 0 failed**: 48 Kern, 6 Integration am Test-Bauplan im Ordner `test\`, 11 CLI, 52 Oberfläche, **12 Dateiressourcen** (`crates\winres`) |
| `cargo clippy --workspace --all-targets` | 0 Meldungen |
| `tools\roundtrip-test.ps1` | `Rundlauf-Test: alle Fälle OK` – 5 Fälle, 354 Protokollzeilen |
| `tools\cli-test.ps1` | `CLI-Test: alle Fälle OK` – **29 Fälle / 32 Prüfungen**, 163 Protokollzeilen; die zwei neuen Fälle `--version` und `-V` melden `sbpupdowngrade 0.9.0` mit Exit 0 |
| `tools\batch-test.ps1` | `Stapel-Test: alle Fälle OK` – 10 Szenarien / 29 Prüfungen, 117 Protokollzeilen |
| `tools\groups-test.ps1` | `Gruppen-Test: 68 Prüfungen, alle OK` |
| `tools\crossos-check.ps1` | Windows-Rust gegen Linux-Rust: 25 Fälle, `info`-Ausgabe 37 / 37 Zeilen, **0 Abweichungen** |
| `tools\gui-test-rs.ps1` | `Prüfungen: 192  Fehler: 0` (ohne `-Shot`), gegen die veröffentlichte windows-Oberfläche |
| `tools\icon-nachweis.ps1` | `Prüfungen: 10  Fehler: 0` gegen `publish\windows\sbpupdowngrade-gui.exe` (groß 32 × 32, klein 24 × 24) |
| `tools\docs-check.ps1` | `ERGEBNIS: Doku-Prüfung OK` – Quellen 55, 148 Markdown-Links, **Test-Blueprints im Ordner `test\`: 2**, generierte `.sbp` im Repository: 0 |
| `tools\clone-test.ps1` | `ERGEBNIS: Klon-Nachweis OK` – **70** geprüfte Textdateien, **0** CRLF-Zeilen, **0** BOM-Dateien, Testdateien SHA256-gleich, **Bau im Klon ohne Warnungen** |
| `tools\release-pack.ps1` | `ERGEBNIS: Release-Paketierung OK` – drei ZIPs (windows 5 170 843 B, linux 7 367 707 B, linux-static 1 315 244 B), Programmdateien mit Unix-Modus 755, SHA256-Liste `SHA256SUMS-0.9.0.txt` |
| `tools\publish.ps1 -Component cli,gui -Check` | `Prüflauf: 41 Zeilen Hilfe`, keine Datei aus `docs\` in den Zielordnern |

Größen dieses Standes (die Tabelle in §4.10 ist auf diesen Stand gezogen): windows **1 384 448 B** und
**8 618 496 B**, linux **1 287 928 B** und **13 223 688 B**, linux-static **1 289 776 B**. Gegenüber dem
Stand von §4.23 (1 342 976 B / 8 577 024 B) wuchsen die **beiden Windows-Dateien um je 41 472 B** –
Ursache: sie tragen jetzt die eingebetteten Dateiressourcen aus `crates\winres` (Icon, Versionsblock,
Ablaufplan; die gelegte `.res` selbst ist 41 124 B, nachgemessen bytegleich zum `rc.exe`-Vorbild). Die
linux-Dateien wuchsen dagegen nur um **480 B** (glibc) und **448 B** (musl) – dort sitzt allein die
neue `--version`/`-V`-Behandlung, die linux-Oberfläche ist bytegleich geblieben.

Die drei Release-Pakete dieses Standes (SHA256, wie sie der Release trägt):

```text
30b69433b0868fc0068d44f1711b1d6dc85e112d47c604c5a38f0d3bb1b513aa  sbpupdowngrade-0.9.0-windows-x86_64.zip   5 170 843 B
6d00f801410b6788e6b236804b880fde58f5a79b3b29b862a6de38eb58fc0bca  sbpupdowngrade-0.9.0-linux-x86_64.zip     7 367 707 B
36fc63065ff6e3857262600040328c8bcc298b7317bad1ec2fe361614759fe7b  sbpupdowngrade-0.9.0-linux-static-x86_64.zip 1 315 244 B
```

**Veröffentlichung und Frischklon von github.com (2026-12-12).** Repository `GitHub-TC/SatisfactoryBlueprints`,
Branch `main`, Tag `v0.9.0` mit den vier Assets oben. Ein frischer Klon von der öffentlichen Adresse:
82 versionierte Dateien (darunter `test\4x Mixer Mk6.sbp` und `test\4x Mixer Mk6.sbpcfg`),
`cargo build --release -p sbpupdowngrade-cli` **warnungsfrei** in 16,4 s, `cargo test --workspace`
**129 bestanden / 0 failed** (11 + 48 + 6 + 52 + 12). Die aus dem Klon gebaute Kommandozeile meldet auf dem
Test-Bauplan `4x Mixer Mk6.sbp: 803 Objekte, Body 764 919 Bytes` und `sbpupdowngrade 0.9.0` (`--version`, Exit 0).
67 geprüfte Textdateien des Klons: **0** CR-Zeilen, **0** BOM-Dateien (`git ls-files --eol` meldet keine `crlf`).

### 4.27 Menü-Priorität der Untergruppen: die Ursache der Sammelgruppe (gemessen 2026-12-12, gefixt)

Gemessen an einer Kopie des echten Spielstands `<SPIELSTANDNAME>` (316 Baupläne im Ordner `TestX`) und an
einem nur vom Spiel geschriebenen Stand (`<SPIELSTAND-FREIGABE>`). Ausgelesen wird das Feld `menuPriority`
jeder Untergruppe von `mBlueprintCategoryRecords` nach demselben Weg wie das Kernmodul
(entschlüsselter Leib → BlueprintSubsystem → Eigenschaft).

| Fassung der Datei | Untergruppen | Priorität `ff ff 7f 7f` | Namen davon |
|---|---|---|---|
| Spielstand vor der Einspielung | 1 | 1 | 0 |
| nach `groups-apply` (Fassung 0.9.0) | 59 | 59 | 316 |
| dieselbe Datei nach dem Neuladen im Spiel | 59 | 59 | 316, alle in „Unbestimmt“ |
| Auto-Spielstand des Spiels danach | 61 | 22 | 0 (die 22 sind leer) |
| Einspielung mit neuer Nummerierung | 61 | **0** | 25 in neun Untergruppen |
| derselbe Stand nach Neuladen und neuem Speichern im Spiel | 61 | **0** | 25 in neun Untergruppen, 283 in der Sammelgruppe |
| `<SPIELSTAND-FREIGABE>` (nur vom Spiel geschrieben) | 19 | 0 | 9 |
| eingefrorener Referenz-Spielstand `sample.sav` | 26 | 0 | 147 |

Zwei Untergruppen derselben Datei unterscheiden eindeutig: `Testuntergruppe 2` (Priorität `00 00 00 00`,
`lastEditedBy 00 ff ff ff ff`) behielt 3 Baupläne, `Gleise` (Priorität `ff ff 7f 7f`, dasselbe
`lastEditedBy`) verlor seine 2 an „Unbestimmt“. Die Gruppenpriorität derselben Datei wurde vom Spiel beim
Speichern von `ff ff 7f 7f` auf 0.0 gesetzt, die 22 Untergruppenwerte blieben über mehrere Speicherungen
unverändert – das Spiel heilt Untergruppen nicht, es leert sie nur.

Nach dem Fix (`nummeriere_prioritaeten` am Ende von `merge`) läuft dieselbe Einspielung mit
`25 eingetragen, 0 entfernt, 25 verschoben, 316 unverändert, 22 Prioritäten neu nummeriert`;
die Nachmessung der geschriebenen Datei meldet **0** Untergruppen mit Riesenwert, 61 Untergruppen und
316 Namen. Die Prüfung der drei Zielgruppen vor dem Einspielen (`Gleise` 4, `Testuntergruppe` 5,
`Testuntergruppe 2` 3, 283 in der Sammelgruppe) ist dokumentiert; ob das **Spiel** diese Datei im
Blueprint-Menü zeigt, ist jetzt bestätigt: Nach dem Neuladen und erneuten Speichern desselben Stands meldet die Nachmessung **61 Untergruppen, 0 mit Riesenwert, 316 Namen** – `Gleise` 4, `Bahnhof` 3, `Strecke` 3, `Warenlager` 2, `Station` 2, `Flugplatz` 1, `Fundamente Betonplatten` 2, `Pfeiler` 2, `AKW` 2, `Mixer` 2, `GoldenGate` 2, dazu `Testuntergruppe` 5 und `Testuntergruppe 2` 3; 283 Namen bleiben in der Sammelgruppe. Das Menü zeigt die Untergruppen gefüllt (Bildschirmfoto des Spiels, 12.12.2026).

Suite-Läufe nach dem Fix (Stand dieser Runde):

```
cargo test --workspace          132 bestanden, 0 failed   (51 Kern · 6 Integration · 11 CLI · 52 Oberfläche · 12 Dateiressourcen)
tools\groups-test.ps1           Gruppen-Test: 68 Prüfungen, alle OK
tools\roundtrip-test.ps1        Rundlauf-Test: alle Fälle OK
tools\cli-test.ps1              CLI-Test: alle Fälle OK
tools\docs-check.ps1            ERGEBNIS: Doku-Prüfung OK
```

---

### 4.28 Fassung 0.9.1: Clippy-Bereinigung der Dateiressourcen, neue Pakete

**Ausgangspunkt (gemessen):** Nach der Gruppen-Korrektur meldete
`cargo clippy --workspace --all-targets` **9 Meldungen** – alle im `.res`-Schreiber
`crates\winres` (Unit-Let-Bindung, `is_multiple_of` statt `%`, `div_ceil`, zwei wirklichkeitslose
Verschiebungen in den Prüfungen, `as_bytes`, `assert_eq!(…, true)`, `print_literal` im
Gegenbeispiel). Die Dokuzeile „Clippy 0 Meldungen" war damit nicht mehr haltbar.

**Korrektur:** alle neun Stellen von Hand gesetzt, **ohne Verhaltensänderung** —
`match (|| …)()` ohne Zwischenbindung, `!len().is_multiple_of(4)`, `pos.div_ceil(4) * 4`,
Verschiebungs-Tests mit ausgeschriebenen Konstanten (`0x0000_0009`), `plan.len()` statt
`plan.as_bytes().len()`, `assert!(…)` statt `assert_eq!(…, true)`, Kopfzeile im Formatstring statt
`print_literal`. `crates\winres\src\lib.rs` damit 1096 Zeilen (zuvor 1097).

**Messung danach:** `cargo clippy --quiet --workspace --all-targets` → **0 Meldungen** (0 warning-Zeilen,
0 error-Zeilen, Protokoll `T:\TEMP\opencode\yx\clippy-091.log`). `cargo test --workspace` weiterhin
**132 bestanden / 0 failed** (11 + 51 + 6 + 52 + 12, Protokoll `cargo-test-091.log`).
`tools\cli-test.ps1` alle Fälle OK, `tools\roundtrip-test.ps1` alle Fälle OK,
`tools\groups-test.ps1` **68 Prüfungen, alle OK** (Protokolle `cli-test-091b.log`,
`roundtrip-091.log`, `groups-091.log`).

**Fassungshebung 0.9.0 → 0.9.1** in `Cargo.toml`/`Cargo.lock`, in den beiden
`--version`-Fällen von `tools\cli-test.ps1` (`sbpupdowngrade 0.9.1`) und in den Paketnamen der
Anwenderdoku. Nachgebaut wird damit eine **neue Veröffentlichung**: die 0.9.0-Binärdateien
entstanden vor der Gruppen-Korrektur und sind nicht nachrüstbar.

**Veröffentlichungslauf** `tools\publish.ps1 -Component cli,gui -Check` (einmalig in dieser Runde):

| Ziel | Bauteil | Datei | Größe |
|---|---|---|---|
| windows | cli | `sbpupdowngrade.exe` | 1 387 008 B |
| windows | gui | `sbpupdowngrade-gui.exe` | 8 620 544 B |
| linux | cli | `sbpupdowngrade` | 1 289 304 B |
| linux | gui | `sbpupdowngrade-gui` | 13 225 608 B |
| linux-static | cli | `sbpupdowngrade` | 1 291 216 B |

**Dateiressourcen in den gelegten Windows-Dateien nachgemessen**
(`T:\TEMP\opencode\yx\exe-ressourcen-messen.ps1`, Protokoll `exe-ressourcen-091.log`):
`FileVersion` und `ProductVersion` beider Dateien **0.9.1.0**, Sprache Deutsch (Deutschland),
Beschreibungen „Blueprint-Werkzeug für Satisfactory (Kommandozeile)" / „… (Oberfläche)";
`.rsrc` virtuell **41 384 B** (CLI) und **41 424 B** (Oberfläche), auf der Platte jeweils 41 472 B;
die gelegten `.res`-Vorarbeiten 41 124 B / 41 164 B.

**Paketierung** `tools\release-pack.ps1 -Version 0.9.1 -Out T:\TEMP\opencode\release-091`:

| Paket | Größe | SHA256 |
|---|---|---|
| `sbpupdowngrade-0.9.1-windows-x86_64.zip` | 5 174 113 B | `33151000cf8110f61d8eea158c5b3faa1791ed89ff462d9cef48af3e3a74b038` |
| `sbpupdowngrade-0.9.1-linux-x86_64.zip` | 7 370 119 B | `378b96d837458653b30e3298b8a42b4ec805748d791443dfb20f77f2ac8c271b` |
| `sbpupdowngrade-0.9.1-linux-static-x86_64.zip` | 1 316 135 B | `f052d89eb25046fd6f7f0bb2265237aeb40c7e0c18dff25c681230dd5f2e536e` |

Enthalten sind je Paket die Programmdateien (Linux-Einträge mit Modus 755), `README.md`,
`README.en.md` und die zwei Fenstersfotos; `docs\` liegt **nicht** in den ZIPs. Nach dem letzten
Doku-Schritt wurden die README-Kopien in `publish\` aus dem Repository nachgelegt und die ZIPs neu
gepackt — **ohne zweiten publish-Lauf**, die Programmdateien sind unverändert dieselben.
Summenliste: `SHA256SUMS-0.9.1.txt`.

---

## 5. Noch nicht geprüft (bewusste Lücken)

- **Import ins Spiel** und **Gruppierung in einen echten Spielstand einspielen** – **erledigt
  2026-12-12**: erzeugte Blueprints (`.sbp` **+** `.sbpcfg`) sind in den echten Blueprint-Ordner gelegt
  und im Spiel geladen worden; derselbe Stand ist mit `groups-apply` umgebaut und im Spiel neu geladen
  worden – das Blueprint-Menü zeigt die Untergruppen **gefüllt** (§4.27). Diese Abnahme hat die Ursache
  der Sammelgruppe zutage gefördert und behoben: Untergruppen mit der Float-Priorität `ff ff 7f 7f`
  leert das Spiel in „Unbestimmt“ (§4.27), das Kernmodul nummeriert solche Zahlen jetzt neu (§6.2 in
  [blueprint-groups.md](blueprint-groups.md)). Nachgemessen an der vom Spiel geschriebenen Datei:
  **61 Untergruppen, 0 mit Riesenwert, 316 Namen** (25 in neun Untergruppen, 283 in der Sammelgruppe).
  Die Byte-Arbeit war vorher an **Kopien** geprüft (§4.8, §4.25: 68 Prüfungen, C# und Rust bytegleich).
  Was als Rest bleibt: die Rohr-Umklassifizierung (`Build_PipelineMK2` → `Build_Pipeline` **ohne**
  `ClassRedirects`, umbenannte Instanznamen in `mConnections`, andere `mPowerInfo`-Blockgröße) ist an
  den importierten Blueprints gesehen, aber nicht an einem eigens dafür gebauten Blueprint **nur** mit
  Rohren belegt (ein solcher fehlt im Korpus, Punkt unten).
- **Rust-Oberfläche: Fenstersuite nur unter Windows fahrbar** – `crates\gui\` läuft und ist dort geprüft
  (192 Prüfungen ohne Foto-Zweig, 194 mit, §4.13; die **veröffentlichte** Windows-Datei genauso, §4.10,
  und ihr Fenstericon über Windows nachgemessen, §4.21); die Linux-Fassung ist gebaut, läuft unter WSLg
  mit Fenster und GL-Kontext und malt denselben Abgriff (§4.14 und §4.24: zuletzt 1240 × 820 px /
  3 050 454 B / 2 293 Farbklassen, davor auf dem 1024-×-768-WSLg-Schirm 2 359 350 B / 2 272 Farbtöne).
  Was dort fehlt, ist die **Bedienungsprüfung**: WSLg stellt keine UI-Automation-Brücke, und der Icon ist
  über `WM_GETICON` nur auf Windows messbar. Die **C#-Suite**
  (C#-Suite, 119 Prüfungen, §4.12) war der Maßstab; die Rust-Suite deckt dieselben Fälle ab
  und fährt sie gegen das Windows-Fenster.
- **Kein Blueprint nur mit Rohren im Korpus** – die Rohr-Absolutkosten hängen an der Kalibrierung über
  156 gemischte Blueprints (§4.11) und den Wiki-Kosten, nicht an einem Einzelnachweis.
- **Weitere Test-Blueprints** – der Korpus (SaveVersion 46/52/60) wird gelesen **und** umgebaut
  (§4.17: 87 Rückbauten, 85 byte-identisch); was im Korpus **nicht** vorkommt und deshalb unbeprüft
  bleibt: ein Blueprint nur mit Rohren und ein Objekt-Blob, das selbst über 128 KiB geht (größtes Blob
  im Korpus 4129 B, §4.17 h).
- **Zeichenvergleich nur für Namen aus dem Korpus nachgebaut** – `culture_cmp` (§4.18) bildet die
  C#-Standardvergleichung für Klassen- und Gruppennamen nach (ASCII mit `_`, Ziffern, Groß-/Klein-
  form). Echte ICU-Feinheiten – Umlaute über mehrere Gewichtsebenen, Satzzeichen, die übergangen
  werden – sind nicht abgebildet; im Korpus kommen solche Namen nicht vor, und für die 194 gemessenen
  Klassennamen stimmt die Reihenfolge auf allen Positionen.
- **Linux nur auf WSL Ubuntu** – glibc- und musl-Fassung laufen dort (WSL2, x86_64); andere
  Distributionen und echte Hardware sind nicht einzeln protokolliert. In WSL gibt es **kein**
  `dotnet`, dort ist also nur das Rust-Binary prüfbar.
- `.sbpcfg`: nur byte-genau kopiert, nicht inhaltlich geändert – keine Prüfung, ob das Spiel einen
  Beschreibungstext mit alter Stufe unkritisch liest.
- **Rust-Einzelfunktionstests prüfen Format und Regeln, nicht das Spiel** – `cargo test` fährt 63
  Kern-/CLI-Prüfungen und 52 Oberflächen-Prüfungen (§4.15); sie ersetzen die Suiten nicht, sondern
  fangen Regel- und Formatfehler früher.
  Die Integrationsprüfungen vergleichen ausgepackte Leiber und Rust-eigene Dateien, nicht
  Rust-Ausgabe gegen Spielvorlage (Rust komprimiert dichter).

---

## 6. Manuelle Schnellprüfung (ohne Skripte)

```powershell
Set-Location <projektordner>
cargo run -p sbpupdowngrade-cli -- info "test\4x Mixer Mk6.sbp" --validate     # Blob-Prüfung: 803/803
cargo run -p sbpupdowngrade-cli -- "test\4x Mixer Mk6.sbp" '+2' --dry-run      # nichts geschrieben, Plan anzeigen
cargo run -p sbpupdowngrade-cli -- "T:\TEMP\opencode\Stapel" '+1' --dry-run
cargo run -p sbpupdowngrade-cli -- groups-list 'T:\TEMP\opencode\sbpupdowngrade-groups\Gruppen'
pwsh -NoProfile -File tools\sbp-diff-body.ps1 -PathA 'test\4x Mixer Mk6.sbp' -PathB '4x Mixer Mk6 [Mk6].sbp'
```

Erwartung: Diff meldet „Alle Abweichungen sind Mk-Stufen-Ziffern: True". Der fertige Binary liegt bei
`target\release\sbpupdowngrade.exe` – `cargo run -p sbpupdowngrade-cli` baut vorher neu, `-p` ist
Pflicht, weil der Workspace zwei Mitglieder hat.

---

## 7. PowerShell-Fallen (bei den Prüfskripten)

- **UTF-8 in beiden Schichten**: `[Console]::OutputEncoding = [Text.Encoding]::UTF8` **und**
  `$OutputEncoding = [Text.Encoding]::UTF8`. Sonst liest PowerShell die UTF-8-Ausgabe des Werkzeugs in
  der OEM-Codepage und Umlaute werden zu `?` – Protokolle werden unlesbar, Textvergleiche schlagen fehl.
- **2>&1 liefert Fremd-stderr als `ErrorRecord`**, nicht als String. Vor Vergleichen immer
  `| ForEach-Object { "$_" }` dazwischen schalten, sonst vergleicht man Objekte und findet nie einen
  Unterschied.
- **Exit-Code nur über `$LASTEXITCODE`** – `$?` ist ein Boolean aus der letzten Cmdlet-Bewertung und
  wird in doppeltquotierten PowerShell-Zeilen außerdem von bash-Texten „übernommen": bash-nahe
  Fragmente in einfachquotierten Strings schreiben (`$?` meint dort die bash-Variable).
- **Parameterworte der Suiten** sind durchgehend `-Blueprint`, `-Tool` und `-Out` (nur
  `batch-test.ps1` nimmt `-Work`); der C#-Vergleich kannte diesen Unterschied und setzte das passende
  Wort selbst.
- **`@()` ist Pflicht** für optionaler Argumentlisten: die Zuweisung aus einem `if`-Ausdruck löst ein
  ein-elementiges Array zu einem String auf, und ein String wird beim Weiterreichen zeichenweise
  zerlegt – die Kommandozeile bekam statt `--no-pipes` nur ein `-`.
- **`.NET`-statische Datei-APIs lösen relative Pfade gegen den **Prozessordner** auf**, nicht gegen
  `Set-Location`: vorher `Resolve-Path` benutzen.
- **Byte-Slicing von MB-Dateien** (`$data[a..b]`) ist unbrauchbar langsam; große Lesungen in einen
  `MemoryStream`/`List[byte]` kopieren. Hex-Ausgabe mit `'{0:x2}' -f`.
- **Vergleich mit `Compare-Object`** braucht `-SyncWindow` groß genug (hier 200), sonst meldet ein
  vertikal verschobener Block lauter Unterschiede.
- **Prüfläufe räumen auf**: jeder Fall löscht vorher die Ergebnisse desselben Falls –
  sonst zählt ein Rest aus dem Fall zuvor als Treffer (bei Rundläufen entstehen mehrere
  `… [MkN].sbp` mit demselben Stamnnamen).

---

## 8. Rust- und Plattform-Fallen

- **`zlib-rs` ist keine Nebensache**: `flate2 = { version = "1", default-features = false,
  features = ["zlib-rs"] }`. Mit dem Standard-Backend (`miniz`) entstehen gleich lange, aber anders
  kodierte Ströme – dann scheitert jeder Byte-Vergleich gegen die C#-Fassung, obwohl die Dateien
  inhaltlich korrekt sind. Blueprint-Chunks: `Compression::best()`; `.sav`-Chunks:
  `Compression::new(6)` (= C# `CompressionLevel.Optimal`).
- **`.sav` niemals auf komprimierter Byte-Ebene vergleichen** – Kopf, Chunk-Tabelle und entpackter Leib
  (`Get-SavParityHash`). Siehe §2.1.
- **`cargo run` im Workspace** braucht `-p sbpupdowngrade-cli`; ohne `-p` weiß cargo nicht, welches
  Mitglied gemeint ist. `cargo clippy --workspace --all-targets` prüft Kern, CLI **und** Oberfläche.
- **`cargo test` und `cargo clippy` teilen sich `target\debug`**: wenn ein früherer Lauf abgebrochen
  wurde, bleibt eine halbfertige `target\debug\build\sbpupdowngrade-core\<hash>\out\…_core-<hash>.rmeta`
  stehen, die cargo dann nicht überschreiben kann – Fehlerbild:
  `error: failed to write …rmeta: Zugriff verweigert (os error 5)` und darunter
  `could not compile sbpupdowngrade-core (lib)`. Das ist **kein** Codefehler: die betroffene
  `.rmeta`-Datei löschen (oder `cargo clean -p sbpupdowngrade-core -p sbpupdowngrade-cli`) und der
  nächste Lauf ist wieder grün. `cargo clippy` meldet dabei **Exit 0**, solange nichts Neues dazu kommt.
- **Kein `panic = "abort"` im Release-Profil**: der CLI fängt Panik mit `set_hook` +
  `catch_unwind` und meldet sie mit Exit 4; `SBPUPDOWNGRADE_DEBUG=1` zeigt Details. Mit `abort` wäre
  diese Meldung weg.
- **Exit-Codes** (in den Suiten erwartet): Usage 1 (`--help` ist kein Fehler: 0),
  `ErrorKind::Blueprint` 2, `ErrorKind::File` 3, Panic 4.
- **Linux-Bauten**: `cargo zigbuild --release --target x86_64-unknown-linux-gnu` (glibc) und
  `--target x86_64-unknown-linux-musl` (statisch). `cargo-zigbuild` stellt die C-Bibliothek, zig
  0.14.1 muss im `PATH` sein. Reine Rust-Abhängigkeiten (kein C-Backend) halten diesen Weg einfach.
- **Eine statische (musl-)Oberfläche öffnet auf Linux kein Fenster**: winit bindet X11 **und** Wayland
  über `dlopen` an, und das ist in einer vollständig statisch gebundenen Datei unmöglich – Fehlerbilder
  `NoWaylandLib` (Wayland-Seite) und `opening library failed (Dynamic loading not supported)`
  (X11-Seite). Die Kommandozeile ist davon nicht betroffen. Auf der X11-Seite braucht das System
  außerdem `libxkbcommon-x11`; die `wayland`-Fassung der Oberfläche umgeht das (§4.14).
- **WSL-Fallen**:
  - WSL kann einen Startordner mit `#` nicht übersetzen – Pfade mit `#` funktionieren **nicht**
    als aktuelle Directory; die Vergleichssuiten arbeiten deshalb in `T:\TEMP\opencode\…`
    (`T:` = `/mnt/t`).
  - Shell-Skripte müssen vor `bash` von CRLF befreit werden:
    `sed -e 's/\r$//' datei.sh > /tmp/datei.sh && bash /tmp/datei.sh`.
  - Sprache mit `export LANG=de_DE.UTF-8 LANGUAGE=de` setzen, **nicht** mit `LC_ALL` – sonst warnt
    bash vor einer nicht installierten Locale und die Warnung hängt als zusätzliche Zeile im Protokoll.
  - In WSL Ubuntu gibt es kein `dotnet`: Linux-Seite immer mit dem Rust-Binary.
  - Relative Pfadargumente mit **Schrägstrich** übergeben: ein Rückstrich ist auf Linux kein
    Trennzeichen.
- **Plattformabhängige Gruppen-JSON**: Zeilentrennung folgt der Plattform (`json::line_break()`, wie
  .NET `JsonSerializerOptions.NewLine`) – CRLF auf Windows, LF auf Linux. BOM, 2-Leerzeichen-
  Einrückung, camelCase-Schlüssel, leere Arrays inline, keine `\u`-Escapes für Umlaute, letzte Zeile
  ohne Umbruch. Compare-Run-Protokolle zählen Dateien, die sich nur in den Zeilenenden unterscheiden,
  als gleich und melden sie gesondert.
- **Zahlen folgen der Systemkultur** (`locale::decimal_point()`), unabhängig von der Sprache der
  Meldung: auf deutschen Systemen Komma, auf englischen Punkt. `crossos-check.ps1` erzwingt deshalb
  auf beiden Seiten `--lang de` **und** `LANG=de_DE.UTF-8`, sonst vergleichen die Läufe
  Dezimaltrennzeichen statt Programmlogik.
- **Sprache wird bei jedem Aufruf gelesen** (`locale::t(de, en)`), niemals in `static`-Variablen
  gecacht – sonst bleibt nach einem `--lang`-Wechsel die alte Sprache stehen.

---

## 9. Git und Zeilenenden

`.gitattributes` ist in diesem Repo der entscheidende Teil der Prüfbasis (Auszug, die Datei ist
ausführlicher kommentiert):

```
* text=auto eol=lf
*.sbp binary
*.sbpcfg binary
*.sav binary
*.png binary
*.ico binary

*.rs text eol=lf
*.toml text eol=lf
*.lock text eol=lf
*.ps1 text eol=lf
*.md text eol=lf
```

Der Rechner steht **systemweit** auf `core.autocrlf = true` (`git config --list --show-scope` zeigt
`system core.autocrlf=true`); das Repo setzt lokal `core.autocrlf = false` und
`core.safecrlf = true` **und** versioniert `.gitattributes`. Beides ist nötig: eine lokale Config gilt
nicht für Klone, nur die versionierte `.gitattributes` wirkt in jedem Clone.

Der Nachweis darüber ist seit 2026-12-12 selbst versioniert: `tools\clone-test.ps1` (Werkzeugtabelle
§3) fährt den Klon, die Byte-Vergleiche, die Zeilenenden- und BOM-Prüfung, den Bau und die Suiten im
Klon und schreibt auf Wunsch ein Protokoll (`-Log <datei>`).

**Erster Klon-Lauf** (`git clone` nach `T:\TEMP\opencode\git-clone-test-rs`, Stand `9e997ce`, als
`.gitattributes` noch unversioniert war; Protokoll `T:\TEMP\opencode\clone-test-rs.txt`):

```
4x Mixer Mk6.sbp      49 618 B / 49 618 B  SHA256 gleich   80D657E44F0D7CFBC66806BE4FFD2A19D2ADE15CC3A5F92A494B8AD65D2065A1
4x Mixer Mk6.sbpcfg      205 B /    205 B  SHA256 gleich   BB1FAEB27467A048C4FE92E6B09663DBA853D7548C1606BF16BC234FABF491D9
geprufte Textdateien: 44, CRLF-Zeilen gesamt: 17198        <- .gitattributes fehlte im Clone
PROBLEM: README.md: Link ins Leere -> ..\README.en.md      (Root-README war noch nicht versioniert)
ERGEBNIS: Doku-Prüfung - 2 Problem(e)
```

Die Binary‑Identität der Testdatei war also schon damals gewahrt (`.sbp`/`.sbpcfg` sind binär), aber
**alle 44 Textdateien kamen mit CRLF an** – von `crates\cli\src\main.rs` (1 445 Zeilen) bis
`docs\testing.md` (643) – genau das, was die versionierte `.gitattributes` verhindert. Der
Doku‑Check meldete außerdem die damals noch fehlenden Root‑Dateien `README.md` / `README.en.md`.

**Wiederholung nach dem Commit von `.gitattributes`, `AGENTS.md` und den beiden README‑Dateien** –
derselbe Grundordner, `git clone` neu, dreimal ausgeführt: auf Stand `948f274`
(`T:\TEMP\opencode\clone-test-rs2.txt`), auf `cb92450` (`clone-test-rs3.txt`) und zuletzt auf
`562bee6` (`clone-test-rs4.txt`), alle drei mit identischem Ergebnis:

```
4x Mixer Mk6.sbp      49 618 B / 49 618 B  SHA256 gleich
4x Mixer Mk6.sbpcfg      205 B /    205 B  SHA256 gleich
geprufte Textdateien: 48, CRLF-Zeilen gesamt: 0
build warning-Zeilen: 0        target\release\sbpupdowngrade.exe 1 329 664 B
Rundlauf-Test: alle Fälle OK   (5 OK-Zeilen)
CLI-Test: alle Fälle OK        (30 OK-Zeilen)
ERGEBNIS: Doku-Prüfung OK
Gruppen-Test: 68 Prüfungen, alle OK   (gegen das Klon-Binary)
```

Nachweis der Wirksamkeit, kurz gefasst: **Text** im Klon durchweg LF (Rust-Quellen, Doku, Skripte),
**binäre** Belegdatei byte-identisch, und alle Suiten laufen im Klon genauso grün wie im
Originalordner. Ohne `.gitattributes` würden Klone die Doku und die Skripte mit CRLF liefern – und
jeder Vergleich von Gruppen-JSON oder Protokollzeilen würde Zeilenenden-Unterschiede melden, wo keine
sind.

**Fünfter Klon-Lauf, der erste mit Oberflächenpaket** (Stand `89f63dc`, Protokoll
`T:\TEMP\opencode\clone-test-rs5.txt`): das Oberflächenpaket und seine sieben Quelldateien sind jetzt
Teil des Klons, und der Klon-Bau (`cargo build --release` über **alle** Pakete) erzeugt beide
Ausgaben fehlerfrei – **57 Textdateien, 0 CRLF-Zeilen**, Belegdateien wieder SHA256-gleich:

```
4x Mixer Mk6.sbp      49 618 B / 49 618 B  SHA256 gleich
4x Mixer Mk6.sbpcfg      205 B /    205 B  SHA256 gleich
geprufte Textdateien: 57, CRLF-Zeilen gesamt: 0
build warning-Zeilen: 0
target\release\sbpupdowngrade.exe       1 345 024 B   (Workspace-Bau, siehe §4.10)
target\release\sbpupdowngrade-gui.exe   8 537 088 B
Rundlauf-Test: alle Fälle OK   (5 OK-Zeilen)
CLI-Test: alle Fälle OK        (30 OK-Zeilen)
ERGEBNIS: Doku-Prüfung OK
Gruppen-Test: 68 Prüfungen, alle OK   (gegen das Klon-Binary)
```

Der einzige Unterschied zum früheren Klon-Protokoll ist die Größe der Kommandozeile (1 345 024 B statt
1 329 664 B) – Merkmalereinigung im Workspace, nachgewiesen und erklärt in §4.10; die geschriebenen
Blueprints sind in beiden Bauten bytegleich.

**Sechster Klon-Lauf – zum ersten Mal mit dem versionierten Skript `tools\clone-test.ps1`** (Stand
`28d2e6b`, Protokoll `T:\TEMP\opencode\clone-test-rs6.txt`). Der Nachweis fährt jetzt ein Skript **im
Repo**, kein behelfsmäßiges Außen-Skript; es prüft zusätzlich die `.gitattributes`-Wirksamkeit direkt
(`git check-attr text binary -- '4x Mixer Mk6.sbp'` → `text: unset`, `binary: set`) und liest jede
Textdatei als Bytes, um Zeilenenden **und BOM** zu melden:

```
4x Mixer Mk6.sbp      49 618 B / 49 618 B  SHA256 gleich   80D657E44F0D7CFBC66806BE4FFD2A19D2ADE15CC3A5F92A494B8AD65D2065A1
4x Mixer Mk6.sbpcfg      205 B /    205 B  SHA256 gleich   BB1FAEB27467A048C4FE92E6B09663DBA853D7548C1606BF16BC234FABF491D9
gepruefte Textdateien: 60, CRLF-Zeilen gesamt: 0, Dateien mit BOM: 0
cargo build --release (Exit 0), warning-Zeilen: 0
target\release\sbpupdowngrade.exe       1 345 024 B   (Workspace-Bau, siehe §4.10)
target\release\sbpupdowngrade-gui.exe   8 540 672 B
Rundlauf-Test: alle Fälle OK      (5 Fälle, der +2/-2-Fall mit Body-Längen-Unterschied wie erwartet)
CLI-Test: alle Fälle OK
Gruppen-Test: 68 Prüfungen, alle OK   (gegen das Klon-Binary)
ERGEBNIS: Doku-Prüfung OK
ERGEBNIS: Klon-Nachweis OK      (Exit 0)
```

**Siebter Klon-Lauf – gleicher Stand, dieselben Zahlen** (Stand `a49f43a`, Protokoll
`T:\TEMP\opencode\clone-test-rs7.txt`): geklont wurde der Commit, der den sechsten Lauf protokolliert.
Der Lauf wiederholt den Nachweis über dasselbe versionierte Skript und zeigt, dass er nicht von einem
einmaligen Zustand abhängt – jede Zahl identisch zum sechsten Lauf:

```
Commit: a49f43a…
4x Mixer Mk6.sbp      49 618 B / 49 618 B  SHA256 gleich   80D657E44F0D7CFBC66806BE4FFD2A19D2ADE15CC3A5F92A494B8AD65D2065A1
4x Mixer Mk6.sbpcfg      205 B /    205 B  SHA256 gleich   BB1FAEB27467A048C4FE92E6B09663DBA853D7548C1606BF16BC234FABF491D9
binary: set
geprufte Textdateien: 60, CRLF-Zeilen gesamt: 0, Dateien mit BOM: 0
cargo build --release (Exit 0), warning-Zeilen: 0
target\release\sbpupdowngrade.exe       1 345 024 B   (Workspace-Bau, siehe §4.10)
target\release\sbpupdowngrade-gui.exe   8 540 672 B
Rundlauf-Test: alle Fälle OK      (5 Fälle, der +2/-2-Fall mit Body-Längen-Unterschied wie erwartet)
CLI-Test: alle Fälle OK
Gruppen-Test: 68 Prüfungen, alle OK   (gegen das Klon-Binary)
ERGEBNIS: Doku-Prüfung OK
ERGEBNIS: Klon-Nachweis OK      (Exit 0)
```

Die 40 Oberflächen-Einzelprüfungen (§4.15) sind in diesem Lauf **noch nicht enthalten**: sie gehören
zum Commit, der sie beschreibt – der achte Lauf gilt diesem Stand.

**Achter Klon-Lauf – der Stand mit den Oberflächen-Einzelprüfungen** (Stand `5f3cc05`, Protokoll
`T:\TEMP\opencode\clone-test-rs8.txt`): geklont wurde der Commit, der die 40 Prüfungen in
`crates\gui\src\` enthält. Der Klon-Bau führt sie mit, gemessen im Original sind sie mit
`cargo test --workspace` (**101 bestanden / 0 Fehler**, Protokoll `T:\TEMP\opencode\cargo-test-8.txt`)
und `cargo clippy --workspace --all-targets` (**0 Meldungen**, `clippy-8.txt`). Jede Zahl identisch zum
sechsten und siebten Lauf:

```
Original 5f3cc05  <->  Klon 5f3cc05   (derselbe Commit)
4x Mixer Mk6.sbp      49 618 B / 49 618 B  SHA256 gleich   80D657E44F0D7CFBC66806BE4FFD2A19D2ADE15CC3A5F92A494B8AD65D2065A1
4x Mixer Mk6.sbpcfg      205 B /    205 B  SHA256 gleich   BB1FAEB27467A048C4FE92E6B09663DBA853D7548C1606BF16BC234FABF491D9
binary: set
gepruefte Textdateien: 60, CRLF-Zeilen gesamt: 0, Dateien mit BOM: 0
cargo build --release (Exit 0), warning-Zeilen: 0
target\release\sbpupdowngrade.exe       1 345 024 B   (Workspace-Bau, siehe §4.10)
target\release\sbpupdowngrade-gui.exe   8 540 672 B
Rundlauf-Test: alle Fälle OK      (5 Fälle, der +2/-2-Fall mit Body-Längen-Unterschied wie erwartet)
CLI-Test: alle Fälle OK
Gruppen-Test: 68 Prüfungen, alle OK   (gegen das Klon-Binary)
ERGEBNIS: Doku-Prüfung OK
ERGEBNIS: Klon-Nachweis OK      (Exit 0)
```

Damit ist der Nachweis **viermal hintereinander unverändert** (sechster, siebter, achter und neunter Lauf)
über vier Stände hinweg (`28d2e6b`, `a49f43a`, `5f3cc05`, `eaf3170`): die neuen Prüfmodule,
`Settings::from_text()`, das `text!`-Raster und die `--report`-Option ändern an der Byte-Arbeit nichts.

**Neunter Klon-Lauf – der Stand mit `--report`** (Stand `eaf3170`, Protokoll
`T:\TEMP\opencode\clone-test-rs9.txt`): geklont wurde der Commit, der die Stapelbericht-Datei in die
Kommandozeile bringt. Alles dieselben Werte, nur die Kommandozeile ist im Klon-Bau größer:

```
Original eaf3170  <->  Klon eaf3170   (derselbe Commit)
4x Mixer Mk6.sbp      49 618 B / 49 618 B  SHA256 gleich   80D657E44F0D7CFBC66806BE4FFD2A19D2ADE15CC3A5F92A494B8AD65D2065A1
4x Mixer Mk6.sbpcfg      205 B /    205 B  SHA256 gleich   BB1FAEB27467A048C4FE92E6B09663DBA853D7548C1606BF16BC234FABF491D9
binary: set
gepruefte Textdateien: 60, CRLF-Zeilen gesamt: 0, Dateien mit BOM: 0
cargo build --release (Exit 0), warning-Zeilen: 0
target\release\sbpupdowngrade.exe       1 353 728 B   (8 704 B mehr als im achten Lauf, Workspace-Bau, §4.10)
target\release\sbpupdowngrade-gui.exe   8 540 672 B
Rundlauf-Test: alle Fälle OK      (5 Fälle, der +2/-2-Fall mit Body-Längen-Unterschied wie erwartet)
CLI-Test: alle Fälle OK
Gruppen-Test: 68 Prüfungen, alle OK   (gegen das Klon-Binary)
ERGEBNIS: Doku-Prüfung OK
ERGEBNIS: Klon-Nachweis OK      (Exit 0)
```

**Zehnter Klon-Lauf – der Stand mit Fenstericon** (Stand `9adcf75`, Protokoll
`T:\TEMP\opencode\clone-test-rs-icon.txt`): geklont wurde der Commit, der das Fenstericon bringt
(`crates\gui\src\icon.rs`, `tools\icon-aus-png.ps1`, `tools\icon-nachweis.ps1`). Die Zahl der
Textdateien im Klon ist dabei von 60 auf **66** gestiegen (drei neue Dateien, dazu die überarbeiteten
Doku- und README-Dateien):

```
Original 9adcf75  <->  Klon 9adcf75   (derselbe Commit)
4x Mixer Mk6.sbp      49 618 B / 49 618 B  SHA256 gleich   80D657E44F0D7CFBC66806BE4FFD2A19D2ADE15CC3A5F92A494B8AD65D2065A1
4x Mixer Mk6.sbpcfg      205 B /    205 B  SHA256 gleich   BB1FAEB27467A048C4FE92E6B09663DBA853D7548C1606BF16BC234FABF491D9
binary: set
gepruefte Textdateien: 66, CRLF-Zeilen gesamt: 0, Dateien mit BOM: 0
cargo build --release (Exit 0), warning-Zeilen: 0
target\release\sbpupdowngrade.exe       1 355 264 B
target\release\sbpupdowngrade-gui.exe   8 573 440 B
Rundlauf-Test: alle Fälle OK      (5 Fälle, der +2/-2-Fall mit Body-Längen-Unterschied wie erwartet)
CLI-Test: alle Fälle OK
Gruppen-Test: 68 Prüfungen, alle OK   (gegen das Klon-Binary)
ERGEBNIS: Doku-Prüfung OK
ERGEBNIS: Klon-Nachweis OK      (Exit 0)
```

**Elfter Klon-Lauf – derselbe Stand eine Doku-Runde später** (Stand `a7a3798`, Protokoll
`T:\TEMP\opencode\clone-test-final.log`, mit `*>` umgeleitet – deshalb sind die Umlaute in diesem Protokoll
verdreht, die Zahlen nicht): 66 Textdateien, 0 CRLF-Zeilen, 0 Dateien mit BOM, Bau im Klon ohne Warnungen
(`sbpupdowngrade.exe` **1 355 264 B**, `sbpupdowngrade-gui.exe` **8 573 440 B**), Rundlauf (5 Fälle),
CLI-Test, Gruppen-Test (68/68) und Doku-Check grün im Klon, `ERGEBNIS: Klon-Nachweis OK`, Exit 0.

**Zwölfter Klon-Lauf – der Stand mit dem Gegenlesen als Standard** (Stand `324e1d3`, Protokoll
`T:\TEMP\opencode\clone-test-rs11.txt`): geklont wurde der Commit, der das Gegenlesen als Standard der
Kommandozeile bringt (`EditOptions.validate` / `validate_report`, `validate_choice`, die zwei neuen
Einzelprüfungen) und die Icon-Regel mit Größenmaßstab:

```
Original 324e1d3  <->  Klon 324e1d3   (derselbe Commit)
4x Mixer Mk6.sbp      49 618 B / 49 618 B  SHA256 gleich   80D657E44F0D7CFBC66806BE4FFD2A19D2ADE15CC3A5F92A494B8AD65D2065A1
4x Mixer Mk6.sbpcfg      205 B /    205 B  SHA256 gleich   BB1FAEB27467A048C4FE92E6B09663DBA853D7548C1606BF16BC234FABF491D9
binary: set
gepruefte Textdateien: 66, CRLF-Zeilen gesamt: 0, Dateien mit BOM: 0
cargo build --release (Exit 0), warning-Zeilen: 0
target\release\sbpupdowngrade.exe       1 358 336 B
target\release\sbpupdowngrade-gui.exe   8 574 976 B
Rundlauf-Test: alle Fälle OK      (5 Fälle, der +2/-2-Fall mit Body-Längen-Unterschied wie erwartet)
CLI-Test: alle Fälle OK
Gruppen-Test: 68 Prüfungen, alle OK   (gegen das Klon-Binary)
ERGEBNIS: Doku-Prüfung OK
ERGEBNIS: Klon-Nachweis OK      (Exit 0)
```

Ein Lauf davor (`T:\TEMP\opencode\clone-test-lauf11.log`) fuhr denselben Commit mit derselben Werkzeugkette
und meldete dieselben Zahlen (66 Textdateien, 0 CRLF, 0 BOM, 0 Warnungen, 1 358 336 B / 8 574 976 B,
alle Suiten OK, Exit 0).

**Dreizehnter Klon-Lauf – der Stand der Rohr-Sprachregelung** (Stand `04bf6da`, Protokoll
`T:\TEMP\opencode\clone-test-rs12.txt`): geklont wurde der Commit, der **nur Doku und einen
Skript-Kommentar** ändert – die Sprachregelung „Rohre bleiben bei Mk2" samt Regel in `AGENTS.md`, die
nachgemessenen Korrekturen der Stufen-Grenzen (Testing §4.2, Status §3) und der Kommentar im
Rundlauf-Prüfskript:

```
Original 04bf6da  <->  Klon 04bf6da   (derselbe Commit)
4x Mixer Mk6.sbp      49 618 B / 49 618 B  SHA256 gleich   80D657E44F0D7CFBC66806BE4FFD2A19D2ADE15CC3A5F92A494B8AD65D2065A1
4x Mixer Mk6.sbpcfg      205 B /    205 B  SHA256 gleich   BB1FAEB27467A048C4FE92E6B09663DBA853D7548C1606BF16BC234FABF491D9
binary: set
gepruefte Textdateien: 66, CRLF-Zeilen gesamt: 0, Dateien mit BOM: 0
cargo build --release (Exit 0), warning-Zeilen: 0
target\release\sbpupdowngrade.exe       1 358 336 B
target\release\sbpupdowngrade-gui.exe   8 574 976 B
Rundlauf-Test: alle Fälle OK      (5 Fälle, der +2/-2-Fall mit Body-Längen-Unterschied wie erwartet)
CLI-Test: alle Fälle OK
Gruppen-Test: 68 Prüfungen, alle OK   (gegen das Klon-Binary)
ERGEBNIS: Doku-Prüfung OK
ERGEBNIS: Klon-Nachweis OK      (Exit 0)
```

Die Klon-Größen sind **dieselben wie im Lauf davor** – die Änderung sitzt in Doku und Kommentar, nicht im
Code. Die Gegenüberstellung von Klon-Bau und Veröffentlichungsbau gilt unverändert (nächster
Unterabschnitt, `AGENTS.md` Fallenpunkt 33).

**Vierzehnter Klon-Lauf – der Stand mit den breiten Pfadfeldern** (Stand `5032f70`, Protokolle
`T:\TEMP\opencode\clone-test-rs13.txt` und `clone-test-rs13.log`): geklont wurde der Commit mit
`path_field_width` in `crates\gui\src\app.rs` (Pfadfelder über drei Viertel der Fensterbreite,
Knöpfe und Hinweise eine Zeile darunter, Protokollband 128 px), den Fenstersfotos in `screenshots\`
und der Veröffentlichung ohne `docs\`:

```
Original 5032f70  <->  Klon 5032f70   (derselbe Commit)
4x Mixer Mk6.sbp      49 618 B / 49 618 B  SHA256 gleich   80D657E44F0D7CFBC66806BE4FFD2A19D2ADE15CC3A5F92A494B8AD65D2065A1
4x Mixer Mk6.sbpcfg      205 B /    205 B  SHA256 gleich   BB1FAEB27467A048C4FE92E6B09663DBA853D7548C1606BF16BC234FABF491D9
binary: set
gepruefte Textdateien: 66, CRLF-Zeilen gesamt: 0, Dateien mit BOM: 0
cargo build --release (Exit 0), warning-Zeilen: 0
target\release\sbpupdowngrade.exe       1 358 336 B
target\release\sbpupdowngrade-gui.exe   8 578 560 B
Rundlauf-Test: alle Fälle OK      (5 Fälle, der +2/-2-Fall mit Body-Längen-Unterschied wie erwartet)
CLI-Test: alle Fälle OK
Gruppen-Test: 68 Prüfungen, alle OK   (gegen das Klon-Binary)
ERGEBNIS: Doku-Prüfung OK
ERGEBNIS: Klon-Nachweis OK      (Exit 0)
```

Die Kommandozeile bleibt **1 358 336 B** – die Änderung sitzt nur in der Oberfläche, deren Klon-Bau
dadurch auf **8 578 560 B** rückt (3 584 B mehr als im Lauf davor, und genauso viel wie der
Workspace-Bau im Repository, §4.10). In **derselben Klonkopie** ist danach die publish-Route
nachgemessen worden (`cargo build --release -p sbpupdowngrade-cli` und `-p sbpupdowngrade-gui`, jeweils
mit `--target x86_64-pc-windows-msvc` in den frischen Zielordner `T:\TEMP\opencode\klon13-pub`,
Protokoll `klon13-pub.log`): **1 342 976 B** und **8 577 024 B** – genau die Größen der beiden
veröffentlichten Windows-Dateien (§4.10). Der Klon baut die Veröffentlichung also auf den Byte genau
nach.

**Fünfzehnter und sechzehnter Klon-Lauf – derselbe Code, nur Doku danach** (der geklonte Stand trug
zunächst die Nr. `4118c41` und heißt nach dem Amendment `0947bcb`; Protokolle
`T:\TEMP\opencode\clone-test-rs15.txt` bis `clone-test-rs16.txt`): geklont wurde der reine Doku-Commit
nach der Veröffentlichung. Der Klon steht auf demselben Commit, **66** Textdateien, **0** CRLF-Zeilen,
**0** BOM, Bau ohne Warnungen, Kommandozeile **1 358 336 B** und Oberfläche **8 578 560 B** –
unverändert gegenüber dem vorherigen Lauf, weil seitdem keine Quelle geändert ist; Rundlauf-, CLI- und
Gruppen-Suite (68 Prüfungen) sowie der Doku-Check sind im Klon grün (`ERGEBNIS: Klon-Nachweis OK`),
und der sechzehnte Lauf meldet auf `0947bcb` dieselben Zahlen (CLI 1 358 336 B, Oberfläche 8 578 560 B).

**Siebzehnter Klon-Lauf – auf dem Veröffentlichungs-Commit `2e1e407` (Tag `v0.9.1`)** (Protokoll
`T:\TEMP\opencode\yx\clone-test-091.log`, 2026-12-12): geklont wurde genau der Stand, dessen
`README.md` / `README.en.md` in die drei 0.9.1-Pakete gepackt wurden. Klon auf demselben Commit,
**70** Textdateien, **0** CRLF-Zeilen, **0** BOM, beide Test-Blueprints **SHA256-gleich**
(49 618 B / 205 B), `.gitattributes` stuft sie als `binary` ein; Bau des ganzen Workspace ohne
Warnungen → Kommandozeile **1 402 368 B**, Oberfläche **8 622 592 B**; Rundlauf-, CLI-, Gruppen-Suite
(68 Prüfungen) und Doku-Check im Klon grün: `ERGEBNIS: Klon-Nachweis OK`, Exit 0. Die Klon-Zahlen
liegen damit wieder über den veröffentlichten Größen (1 387 008 B / 8 620 544 B, §4.28) – derselbe
Grund wie in der Gegenprobe oben: der Klon baut den ganzen Workspace ohne `--target`, die
publish-Route jedes Bauteil allein damit.

Klon-Nachweis baut den **ganzen Workspace auf einmal und ohne `--target`** (`cargo build --release`,
Ausgabe in `target\release\`); `tools\publish.ps1` baut **jedes Bauteil allein und mit `--target
x86_64-pc-windows-msvc`** (Ausgabe in `target\x86_64-pc-windows-msvc\release\`). In demselben Klon von
`324e1d3` nacheinander gemessen:

| Bauweise in derselben Klonkopie | Kommandozeile | Oberfläche |
|---|---|---|
| ganzer Workspace, ohne `--target` | **1 358 336 B** | **8 574 976 B** |
| beide Bauteile in einer Fahrt, mit `--target` | **1 358 336 B** | **8 573 440 B** |
| ein Bauteil allein, ohne `--target` | **1 342 976 B** | **8 574 976 B** |
| ein Bauteil allein, mit `--target` (die publish-Route) | **1 342 976 B** | **8 573 440 B** |

**Ursache der Kommandozeilen-Differenz, gemessen mit `cargo tree -e features -i flate2`:** allein verlangt
die Kommandozeile über `sbpupdowngrade-core` nur die `flate2`-Merkmale `zlib-rs`, `any_zlib` und
`any_impl`. In der Kette der Oberfläche steht zusätzlich `png 0.18.1` (über `egui → epaint → vello_cpu →
glifo`), und `png` will `flate2` mit dessen Standardmerkmalen (`default` → `rust_backend` →
`miniz_oxide`). Wird die Kommandozeile **zusammen mit** der Oberfläche gebaut, gilt die Vereinigung dieser
Merkmale für die gemeinsam gebaute `flate2`-Bibliothek – die Kommandozeile bindet dann die größere
Fassung ein: **15 360 B** mehr (1 358 336 gegen 1 342 976). Das ist derselbe Effekt, den `AGENTS.md`
(Fallenpunkt 33) für Workspace-Bau gegen publish-Bau beschreibt.

**Ursache der Oberflächen-Differenz, gemessen in frischen getrennten Zielordnern:** hier wirkt die
`--target`-Angabe selbst. Dasselbe Paket, jeweils allein gebaut – ohne `--target` **8 574 976 B**, mit
`--target x86_64-pc-windows-msvc` **8 573 440 B**; 1 536 B Unterschied bei gleicher Quelle, gleichem
Profil und leerem Zielordner. Bei der Kommandozeile macht die `--target`-Angabe dagegen keinen Größen-
unterschied (beide Male 1 342 976 B).

**Derselbe Vergleich auf dem heutigen Stand `5032f70`:** Workspace-Bau im Klon **8 578 560 B**, allein
gebaute Oberfläche ohne `--target` in einem frischen Zielordner ebenfalls **8 578 560 B**
(`cargo build --release -p sbpupdowngrade-gui --target-dir T:\TEMP\opencode\buildmess-gui-nocc`, Protokoll
`buildmess-gui-nocc.log`) und mit `--target` in der Klonkopie **8 577 024 B** (`klon13-pub.log`) – wieder
**1 536 B** Abstand bei derselben Quelle.

**Größe gleich ist nicht bytegleich:** die Klon-Ausgabe derselben publish-Route trägt die
SHA256-Vorspannen `5FF33D2A2CF0A203` (Kommandozeile) und `2672995C8329D9B5` (Oberfläche) gegen
`F654D5DB53A713F2` und `E7F69E4FAA3A1A19` in `publish\windows\`. Der Nachweis der Bytegleichheit gilt
deshalb, wie in §4.10 beschrieben, für Wiederholungen **derselben** Werkzeugkette in demselben Zielordner –
nicht über Bauordner oder Rechnerkopien hinweg. Für den Klon-Nachweis ist das unproblematisch: seine
Suiten prüfen Verhalten, und das ist in beiden Bauweisen dasselbe (alle Suiten grün, Rundlauf
byte-identisch gegen die selbst geschriebene Datei).

**Der erste** Lauf dieses Skripts (auf `416dbea`) meldete dabei eine Datei mit BOM:
`crates\core\src\save_property_tree.rs` – ein UTF-8-BOM, von Git unverändert übernommen und von `rustc`
stillschweigend hingenommen. Die Datei ist jetzt ohne BOM geschrieben (22 052 B → 22 049 B, 613 Zeilen
wie zuvor); danach `cargo test` **61 Einzelprüfungen grün**, `cargo clippy --workspace --all-targets`
**0 Meldungen**, Bau ohne Warnungen, und Rundlauf-, CLI-, Stapel-, Gruppen- und Paritätssuite erneut
ohne Abweichung (Protokoll `T:\TEMP\opencode\bomfix-suiten2.log` und `bomfix-suiten3.log`). Der zweite
Lauf, der oben protokollierte, meldet **0 Dateien mit BOM**.

> Bei jedem Klon-Lauf gilt der Nachweis für den Stand, der geklont wurde – der Commit, der eine solche
> Protokollzeile festschreibt, ist notwendig einen Schritt jünger als der Klon selbst.

`.gitignore` hält zusätzlich die Erzeugnisse draußen:

```
/target
/publish
*.log
**/*\[Mk*\].sbp
**/*\[Mk*\].sbpcfg
*.sbp.bak
*.sav.tmp
*.groups.tmp
```

(`4x Mixer Mk6.sbp` und `4x Mixer Mk6.sbpcfg` sind damit **versioniert** – sie sind der Beleg für alle
gemessenen Offsets; geprüft mit `git check-ignore -v --stdin`.)

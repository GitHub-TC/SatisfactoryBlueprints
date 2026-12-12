# Blueprint-Gruppierung: aus dem Spielstand holen und wieder einsetzen

> **Doku-Regel:** Diese Datei ist IMMER aktuell zu halten. Veraltete/inakkurate Doku gilt als **Fehler**.
> Jede Änderung an `crates\core\src\save_groups.rs`, `crates\core\src\save_archive.rs`,
> `crates\core\src\save_property_tree.rs`, `crates\core\src\save_body_layout.rs`,
> `crates\core\src\edit_pipeline.rs` (Gruppenzweig), `crates\cli\src\main.rs` (`groups-*`) oder an
> `tools\groups-test.ps1` aktualisiert diese Datei im selben Schritt (Stand + betroffene Tabelle).

**Stand: 2026-12-12**

---

## 1. Worum es geht

Im Spiel stehen Blueprints in **zwei Menüfeldern**: *Gruppe* (z. B. „Zug“) und *Untergruppe* (z. B. „Bahnhof“).
Diese Einteilung liegt **im Spielstand** – nicht in der `.sbp`-Datei. Wer Blueprints umwandelt, bekommt deshalb
Dateien, die im Spiel irgendwo landen und deren Gruppierung der Spielstand nicht kennt.

Das Werkzeug kann deshalb:

1. **Gruppen holen** (`groups-extract`): die komplette Gruppierung des Spielstands als JSON in den
   Blueprint-Ordner schreiben – ohne den Spielstand anzufassen (reines Lesen),
2. **Gruppen einsetzen** (`groups-apply`): diese Datei in den Spielstand zurückschreiben,
3. **bei der Umwandlung selbst** mitziehen: `X.sbp` → `X [Mk6].sbp` heißt auch der Eintrag in der
   Gruppen-Datei um, dieselbe Gruppe, dieselbe Untergruppe.

Kernmodul ist `crates\core\src\save_groups.rs` – die Kommandozeile ruft es direkt auf, und die
Rust-Oberfläche (`crates\gui\`) benutzt dasselbe Modul (`resolve_group_file`, `extract_with_sync`,
`apply`, `group_index`), ohne eigene Gruppierungslogik.

---

## 2. Die Gruppen-Datei

Standardname `blueprint-groups.json`, immer mit **absolutem Pfad** gelesen und geschrieben
(`save_groups::default_path(dir)`, `save_groups::resolve_group_file(dir)`). Die Datei gehört in den
**obersten Blueprint-Ordner**: `ResolveGroupFile` sucht erst im Zielordner, dann Schritt für Schritt in
den darüberliegenden Ordnern. Blueprints in **Unterordnern teilen sich deshalb eine Gruppen-Datei**, und
über Netzfreigaben (`<SPIELSTAND-FREIGABE>`) wird sie auch dann gefunden, wenn der angegebene Pfad Umwege enthält.
Liegt wirklich nirgends eine Datei, entsteht sie beim Schreiben im angegebenen Ordner. Liegt eine Datei im
Zielordner **und** eine darüber, gilt die im Zielordner (die nächste gewinnt) – so lassen sich
Teilbäume gezielt mit einer eigenen Datei verwalten. JSON im camelCase-Format:

```json
{
  "format": "sbp-updowngrade-blueprint-groups/1",
  "sourceSave": "<SPIELSTAND-FREIGABE>\\server\\<SPIELSTANDNAME>_autosave_0.sav",
  "sessionName": "<SPIELSTANDNAME>",
  "mapName": "Map",
  "extractedUtc": "2026-12-11T10:31:22.415Z",
  "blueprintCount": 147,
  "categories": [
    {
      "category": "Zug",
      "iconId": 2,
      "menuPriority": 4,
      "subCategories": [
        { "subCategory": "Bahnhof", "menuPriority": 1,
          "blueprints": ["Personenbahnhof", "Bodenlatten [Mk6]"] }
      ]
    }
  ],
  "renamed": [ { "from": "Bodenlatten", "to": "Bodenlatten [Mk6]" } ]
}
```

| Feld | Bedeutung |
|---|---|
| `format` | Versionskennung; andere Versionen werden mit Erklärung abgelehnt |
| `sourceSave` | Pfad des Spielstands, aus dem die Datei stammt (nur Information) |
| `sessionName`, `mapName` | Sitzung und Karte des Spielstands (fürs Protokoll) |
| `extractedUtc` | Zeitpunkt des Extrahierens (UTC) |
| `blueprintCount` | Anzahl Blueprint-Namen über alle Gruppen |
| `categories[].category` | Gruppenname (im Spiel das erste Menüfeld) |
| `categories[].iconId` | Symbolindex der Gruppe (wird 1:1 weitergereicht) |
| `categories[].menuPriority` | Reihenfolge der Gruppe im Menü |
| `subCategories[].subCategory` | Name der Untergruppe (im Spiel das zweite Menüfeld) |
| `subCategories[].blueprints` | Blueprint-Namen **ohne** `.sbp`-Endung |
| `renamed[]` | Namen, die das Werkzeug bei Umwandlungen selbst umgeschrieben hat (`from` → `to`) |

Die Datei ist menschenlesbar und darf von Hand editiert werden – `groups-apply` prüft Format und Inhalt.
Genau dafür ist sie gedacht: das Werkzeug **sortiert neue Baupläne zuerst ein**, der Mensch (oder eine KI)
**sortiert sie um**, und erst danach geht die Datei in den Spielstand.

### 2.1 Sammelgruppe „Neu“ für einsortierte Baupläne

Fehlt ein Bauplan in der Datei, kommt er in die Sammelgruppe **`Neu`** (englisch **`New`**) mit einer
Untergruppe nach Ordner: Dateien direkt im Blueprint-Ordner unter `ohne Ordner` (englisch `no folder`),
Dateien in Unterordnern nach Ordnerpfad mit ` / ` getrennt (`Regal`, `Regal / Kleinteile`). Ist der Name
eine Umbenennung (Vermerk in `renamed`), erbt er stattdessen die Untergruppe des früheren Namens.

```json
{ "category": "Neu", "iconId": 2, "menuPriority": 11, "subCategories": [
  { "subCategory": "ohne Ordner",     "menuPriority": 0, "blueprints": ["Regal Grundriss"] },
  { "subCategory": "Regal / Kleinteile", "menuPriority": 1, "blueprints": ["Klein Bauplan", "Zusatz Bauplan [Mk6]"] }
] }
```

Nach dem Umsortieren (Namen in die richtige Gruppe/Untergruppe verschieben, `menuPriority` anpassen) wird
`groups-apply` bzw. `Gruppen einsetzen` daraus die endgültige Ordnung im Spielstand.

---

## 3. Befehle in der Kommandozeile

```
sbpupdowngrade groups-extract <verzeichnis> [--save <spielstand>] [-o <gruppen-Datei>]
sbpupdowngrade groups-sync    <verzeichnis> [-o <gruppen-Datei>]
sbpupdowngrade groups-apply   <verzeichnis> [--save <spielstand>] [-o <neuer spielstand>]
sbpupdowngrade groups-list    <verzeichnis>
```

* `<verzeichnis>` ist **immer der Blueprint-Ordner** (eine Datei statt eines Ordners → Fehler mit Erklärung,
  weil die Gruppen-Datei pro Ordner gedacht ist). Zu welchem Ordner auch aufgerufen: die Gruppen-Datei wird
  **absolut** gesucht – eigene Datei zuerst, sonst die der darüberliegenden Ordner (§2). `groups-extract`
  schreibt deshalb in die bereits vorhandene Datei des übergeordneten Blueprint-Ordners, statt im Unterordner
  eine zweite anzulegen.
* `groups-sync` vergleicht die Datei mit den `.sbp`-Dateien im Ordner (inklusive Unterordnern) und sortiert
  jede fehlende Datei ein (§2.1). Die gemeldete Datei ist danach fertig zum Umsortieren; erst anschließend
  `groups-apply`. Ohne Gruppen-Datei im Ordner oder darüber: Exit 2 mit Erklärung.
* Ablauf in der Kommandozeile: `groups-extract` (holen) → `groups-sync` (fehlende Dateien einsortieren) →
  JSON umsortieren → `groups-apply`. Die Rust-Oberfläche erledigt Holen und Einsortieren in **einem**
  Schritt (`Gruppen holen`) und schreibt die fertige Datei (§4).
* `--save <datei|ordner>`: Spielstand selbst oder sein Ordner (dann die neueste `.sav` darin).
  **Ohne Angabe** sucht das Werkzeug in dieser Reihenfolge:
  1. der `SaveGames`-Vorfahr des Blueprint-Ordners (z. B. `...\SaveGames\blueprints\<SPIELSTANDNAME>` →
     `...\SaveGames`), dann
  2. die üblichen Standardordner (`%LOCALAPPDATA%\FactoryGame\Saved\SaveGames` und verwandte Bibliotheken).
     Auf diesem Rechner liegen die eigentlichen Spielstände in der Freigabe
     `<SPIELSTAND-FREIGABE>\FactoryGame\Saved\SaveGames`; der
     eingefrorene Referenzspielstand der Prüfläufe steht unabhängig davon in `T:\TEMP\opencode\sfresearch\savtest`.
     Für den echten Test (Backlog in [status.md](status.md) §6) ist die Freigabe der richtige Ort.
* `-o`: bei `groups-extract` und `groups-sync` die Gruppen-Datei (Standard: die aufgelöste Datei –
  `<verzeichnis>\blueprint-groups.json` oder die des nächsten höheren Ordners),
  bei `groups-apply` der **neue** Spielstand (fehlt `-o`, wird der Spielstand **an Ort und Stelle** ersetzt).
* `--prune-missing` (nur `groups-apply`): Einträge im Spielstand, zu denen im Ordner keine `.sbp` mehr da ist,
  werden entfernt. Ohne diesen Schalter bleiben sie unangetastet.
* `groups-list` zeigt den Inhalt der Gruppen-Datei (Gruppe → Untergruppe → Anzahl Blueprints) und schreibt nichts.

Beispiel (eigene Spielstandablage auf dem Netzlaufwerk):

```
sbpupdowngrade groups-extract "Blueprints\server\<SPIELSTANDNAME>" --save "<SPIELSTAND-FREIGABE>\server\<SPIELSTANDNAME>_autosave_0.sav"
sbpupdowngrade groups-apply   "Blueprints\server\<SPIELSTANDNAME>" --save "<SPIELSTAND-FREIGABE>\server\<SPIELSTANDNAME>_autosave_0.sav"
```

Beim Einspielen meldet das Werkzeug die Änderungsbilanz (`hinzugekommen`, `entfernt`, `verschoben`,
`neue Gruppen/Untergruppen`, `Body ±Bytes`) und den Sicherungspfad.

**An einem echten Spielstand geprüft (2026-12-12).** Die Gruppen-Befehle sind an einer **Kopie** des echten
Stands `<SPIELSTANDNAME>_autosave_2_continue.sav` (17 350 318 B) gefahren: 10 Gruppen, 316 Baupläne (genau die
`.sbp`-Dateien des Ordners; am Ende des Tests stehen 318 Namen in der von ihm geänderten Gruppen-Datei),
`Gruppen-Test: 68 Prüfungen, alle OK`, und C# wie Rust schreiben auf denselben Stand dieselben Bytes
(§4.25 in [testing.md](testing.md)). Von der Freigabe wird dabei nur gelesen. `groups-apply` ersetzt einen
Spielstand nur, wenn er nicht mit `-o` umgeleitet wird – und legt dabei eine Sicherung `<name>.sav.bak` an
(existiert sie schon, mit Zeitstempel).

---

## 4. Gruppen in der Oberfläche (C#-WPF-Fassung – Vorbild der Rust-Oberfläche)

**In Rust gebaut:** Diese Knöpfe gab es zuerst in der C#-Oberfläche (`Wpf\`) des Referenzprojekts; die Rust-Oberfläche (`crates\gui\`) bildet sie nach und ruft
dieselben Kernfunktionen – `save_groups::resolve_group_file` / `extract_with_sync` / `apply` /
`group_index` –, ohne eigene Gruppierungslogik. Geprüft ist das in
`tools\gui-test-rs.ps1` (Gruppen holen, Umbenennen in der Datei, Gruppierung einsetzen mit Rückfrage,
`.bak` und `Leib +1157 Bytes`), Protokoll [testing.md](testing.md) §4.13.

In der zweiten Zeile des Zielkastens: **Spielstand-Feld** + `Gruppen holen` + `Gruppen einsetzen` +
Kontrollkästchen `Gruppen aktualisieren` + Hinweisleile (`Gruppen 10  Blueprints 147`, die Zahl schließt
einsortierte Baupläne mit ein, oder `keine Gruppen-Datei – erst „Gruppen holen“ nutzen`). Die Zahlen sind
**die der Gruppen-Datei in diesem Ordner**: im Prüfordner der Rust-Suite meldet die Rust-Oberfläche nach
`Gruppen holen` `Gruppen 11  Blueprints 150`, weil die drei dort fehlenden Baupläne in `Neu` eingesortiert
sind. Derselbe Ordner mit der Kommandozeile: `groups-extract` schreibt die Datei aus dem Spielstand –
10 Gruppen, 147 Einträge, ohne `Neu` (§3); das Einsortieren erledigt dort erst `groups-sync`.

* Beide Knöpfe arbeiten auf dem **angelesenen Zielordner** (`Ziel`-Feld oben).
* Das Spielstand-Feld darf **leer** bleiben – dann gilt dieselbe Suchreihenfolge wie `--save` oben.
  Nach jeder Gruppenaktion steht dort der tatsächlich benutzte, vollständig aufgelöste Pfad.
* `Gruppen holen` schreibt nur die JSON-Datei; der Spielstand wird dabei **nicht** verändert. Das Einsortieren
  passiert dabei im selben Durchlauf (`save_groups::extract_with_sync` mit Blueprint-Ordner): Baupläne im Ordner und in
  seinen Unterordnern, die in der Datei fehlen, stehen beim ersten Hinsehen in der Sammelgruppe `Neu` (§2.1)
  und werden im Protokoll gemeldet – umsortieren, dann `Gruppen einsetzen`. Wer den Abgleich später noch
  einmal braucht (nach neuen Dateien oder Umbauten), nutzt `groups-sync` bzw. `Gruppen holen` erneut.
* `Gruppen einsetzen` fragt nach („Gruppierung einspielen?“) und sichert den Spielstand als `.bak`
  (eine vorhandene `.bak` bleibt erhalten, die neue Sicherung bekommt einen Zeitstempel).
* Die Tabelle zeigt die **Spalte `Gruppe`** (`Gruppe / Untergruppe` aus der Gruppen-Datei; fehlt der Eintrag,
  nach einer Umwandlung der Name der Ausgabedatei). Die Spalte hat – wie alle Spalten – ein eigenes
  [Spaltenfilterfeld](gui-and-batch.md) (§3, Tabelle).
* Kontrollkästchen `Gruppen aktualisieren` (Standard: an) entspricht `--no-groups` in der Kommandozeile:
  bei aus ist die Gruppen-Datei bei Umwandlungen in Ruhe.

Alles davon (Knopfstate, Spielstand-Feld, Gruppen-Kästchen) wird über die
[Oberflächen-Einstellungen](gui-and-batch.md) (§3.1) gemerkt.

---

## 5. Was „Einsetzen“ genau tut

Grundregel: **Die Gruppen-Datei beschreibt die Soll-Ordnung. Der Spielstand wird nur dort geändert,
wo sie etwas anderes sagt als der Spielstand.**

| Fall | Verhalten |
|---|---|
| Blueprint in Datei und Spielstand, gleiche Gruppe | bleibt (zählt als `kept`) |
| Blueprint in Datei, anderer Platz im Spielstand | **zieht in die Gruppe/Untergruppe der Datei** (`moved`) |
| Blueprint nur in der Datei, `.sbp` im Ordner vorhanden | **wird neu eingetragen** (`added`), nötige Gruppen/Untergruppen werden angelegt (`new categories/subcategories`, Vorlage: erste vorhandene Gruppe) |
| Blueprint nur in der Datei, **ohne** `.sbp` im Ordner | **übergangen** (`skipped`, Namen im Protokoll) – keine Gespenst-Einträge im Spielstand |
| Blueprint nur im Spielstand (nicht in der Datei) | bleibt, wo er ist (kein Löschen) |
| `renamed[].from` ist noch im Spielstand, die **alte** `.sbp` fehlt | Alter Name wird entfernt, der neue Name wird eingeordnet (Umbenennung nach einer Umwandlung) |
| `--prune-missing` | zusätzlich: alle Spielstand-Einträge ohne `.sbp` im Ordner entfallen – **nur über die CLI**: keine Oberfläche (weder C#-WPF noch `crates\gui\`) bietet diesen Schalter an |
| Gruppen-Datei sagt nichts Neues | Spielstand wird **nicht angefasst** (kein Schreibvorgang, keine Sicherung) |

`groups-sync` (§3) und das Einsortieren bei Umwandlungen (§7) schreiben neue Namen in die Datei – beim
nächsten `groups-apply` landen sie deshalb als **neue Einträge** im Spielstand (Zeile 3 der Tabelle). Wer
eine Datei nicht im Spiel haben will, entfernt ihren Namen aus der JSON-Datei, bevor eingespielt wird.

---

## 6. Wie der Spielstand patchiert wird

1. **Behälter lesen** (`crates\core\src\save_archive.rs`, `SaveArchive::load`): Kopf, Chunk-Tabelle, Body – nur lesend für `groups-extract`.
2. **BlueprintSubsystem finden** (`crates\core\src\save_body_layout.rs` / `ObjectRecord` in
   `crates\core\src\blueprint.rs`): Datensatz mit Complete-Tag (`saveVersion ≥ 53` **und**
   `packageFileVersionUE5 ≥ 1012`, `COMPLETE_TAG_SAVE_VERSION` / `COMPLETE_TAG_UE5_VERSION`). Ältere Spielstände im
   Legacy-Modus werden mit Erklärung abgelehnt.
3. **Eigenschaft `mBlueprintCategoryRecords` lesen** (`crates\core\src\save_property_tree.rs`): Array von Structs –
   pro Gruppe `category` (String), `iconId` (Int), `menuPriority` (Float) und `subCategories` (Array von
   Structs mit `subCategory` und `blueprints`). Blueprint-Namen sind FString-Werte:
   reines ASCII → UTF-8 (positive Länge), Umlaute → UTF-16 (negative Länge `-(Zeichen+1)`).
   Rohe Namen-Bytes werden bei Gruppenwechsel mitgenommen, damit Umlaute exakt erhalten bleiben.
4. **Größenkette neu berechnen**: Eigenschaft → Datensatz-`dataBlobBinaryLength` →
   `totalBodyRestSize` (Body-Versatz 0, `save_body_layout::TOTAL_REST_SIZE_OFFSET`) → Complete-Tag-`binarySize`;
   der Body wird neu gechunkt (`save_archive::SaveArchive::write_to`).
5. **Sicher schreiben**: neuer Body in `<name>.<zeitstempel>.groups.tmp`, danach **komplettes Neulesen**
   und Vergleich (Behälter + Ebenen + Gruppenbaum, `verify_written_file`). Erst wenn alles passt:
   `replace_file` – auf Windows die Win32-Ersetzung `ReplaceFileW`, sonst zwei Umbenennungen; die Originaldatei heißt dann `.bak`
   (eine bereits vorhandene `.bak` wird nicht überschrieben, die neue Sicherung erhält den Zeitstempel).
6. **Gesperrter Spielstand** (Satisfactory läuft noch): wird vor jeder Änderung erkannt und mit Erklärung
   abgelehnt; der unveränderte Stand bleibt erhalten.

Diese Prüfungen sind der Grund, warum `groups-apply` auch auf einem echten 17-MB-Spielstand verlustfrei ist
(`tools\groups-test.ps1`, Abschnitt Gruppen).

### 6.1 Die Bausteine einzeln (für Feldvergleiche)

Jeder Schritt steckt im Kernmodul als eigene öffentliche Funktion: `tree_from_save` (Spielstand → Baum),
`merge` (Gruppen-Datei → Baum), `build_category_array` (Baum → Bytes), `load_file` / `save_file`
(Gruppen-Datei). Deshalb kann ein Messprogramm außerhalb des Repositorys eine Einspielung schrittweise
nachbauen und einzelne Felder mit von Spiel geschriebenen Gruppen vergleichen (siehe
[status.md](status.md), offener Punkt „Spiel-Import“).

### 6.2 Welche Untergruppen das Spiel wirklich annimmt (gemessen)

An einem echten Spielstand (`<SPIELSTANDNAME>`, 316 Baupläne im Ordner `TestX`) war der Grund dafür
gemessen, dass eingetragene Baupläne im Menü unter **Unbestimmt** landeten:

| Fassung | Untergruppen | davon mit Priorität `ff ff 7f 7f` | Namen davon |
|---|---|---|---|
| Spielstand vor der Einspielung | 1 | 1 | 0 |
| nach `groups-apply` (damalige Fassung) | 59 | **59** | **316** |
| derselbe Spielstand nach dem Neuladen im Spiel | 59 | 59 | 316 (alle in „Unbestimmt“) |
| späterer Auto-Spielstand des Spiels | 61 | 22 | 0 (die kaputten Untergruppen sind leer) |
| derselbe Stand nach Neuladen und neuem Speichern im Spiel | 61 | **0** | 25 in neun Untergruppen, 283 in der Sammelgruppe |
| Spielstand `<SPIELSTAND-FREIGABE>` (nur vom Spiel geschrieben) | 19 | 0 | 9 |
| Referenz-Spielstand `sample.sav` (Prüfsummen-Läufe) | 26 | 0 | 147 |

* `menuPriority` ist ein Float. `ff ff 7f 7f` ist der **größte darstellbare Wert**
  (3,4 · 10³⁸) – er entsteht, wenn die Vorlage einer Undefined-Kategorie ein ungeordnetes Feld mitbringt.
* **Das Spiel ordnet neu, aber heilt nichts:** Beim Speichern bekommt jede Gruppe die Reihe 0.0, 1.0, 2.0 …
  und jede Untergruppe innerhalb ihrer Gruppe 0.0, 1.0, 2.0 … Eine Gruppenpriorität `ff ff 7f 7f` wurde dabei
  auf 0.0 gesetzt, die 22 Untergruppen-Prioritäten `ff ff 7f 7f` blieben über mehrere Speicherungen unverändert.
* Der entscheidende Vergleich im selben Spielstand: eine Untergruppe mit Priorität 0.0 behielt ihre Baupläne,
  eine Untergruppe mit `ff ff 7f 7f` verlor sie an „Unbestimmt“ – `lastEditedBy` (beide `00 ff ff ff ff`)
  und das Gruppenicon sind dazu gleich.
* Antwort des Kernmoduls: `merge` ruft am Ende `nummeriere_prioritaeten` auf. Neu angelegte Gruppen und
  Untergruppen erhalten die nächste freie Stelle derselben Liste, bestehende Einträge mit unbrauchbarer Zahl
  (`plausible_prioritaet`, Messbereich 0.0 … 12.0, Grenze 100 000) erhalten die Listenstelle – genau so
  nummeriert das Spiel selbst. **Eine Liste ohne Befund wird nicht angefasst**, bleibt also Byte für Byte gleich
  (die Byte-Identität des geschriebenen Arrays gegen den vom Spiel geschriebenen Spielstand bleibt erhalten).
  Der Bericht meldet das als „N Prioritäten neu nummeriert“ / „N menu priorities renumbered“,
  drei Prüfungen im Kernmodul (`save_groups::tests`) decken Nummerierung, Unversehrtheit und Einspielung ab.
* **Nachmesserfolg im Spiel:** Nach Neuladen und neuem Speichern desselben Stands zeigt das Baupläne-Menü
  die Gruppen gefüllt (`Zug` → `Gleise` 4, `Bahnhof` 3, `Strecke` 3, `Warenlager` 2), die Nachmessung der
  vom Spiel geschriebenen Datei meldet **61 Untergruppen, 0 mit Riesenwert, 316 Namen** – davon 25 neu
  eingetragene in neun Untergruppen, 283 verbleiben in der Sammelgruppe.

---

## 7. Umbenennen bei der Umwandlung

Nach einer Umwandlung (`+N`/`-N`) heißt die Ausgabedatei `X [Mk6].sbp`. Damit die Gruppen-Datei nicht
hinterherhinkt, benennt `edit_pipeline::update_group_file` → `save_groups::try_rename_entry` den Eintrag in
derselben Untergruppe um (`X` → `X [Mk6]`) und trägt ihn in `renamed[]` ein – deshalb weiß
`groups-apply` beim nächsten Einspielen, dass der alte Name ersetzt ist. Die Gruppen-Datei dafür wird
wieder absolut gesucht (§2): auch Blueprints in Unterordnern erreichen die Datei des obersten Ordners.

* Fehlt der Name in der Datei (z. B. eine erst kurz zuvor kopierte Datei), wird der **neue** Name in der
  Sammelgruppe `Neu` nach Ordner einsortiert (§2.1) und die Umbenennung trotzdem vorgemerkt – nichts
  verschwindet spurlos, und die Stelle ist nach dem Umsortieren frei wählbar.
* CLI: abschaltbar mit `--no-groups`.
* GUI: Kontrollkästchen `Gruppen aktualisieren`.
* Fehlt die Gruppen-Datei im Ordner und in allen darüberliegenden, passiert nichts (kein Fehler, keine Datei).

---

## 8. Grenzen und Bekanntes

* Gruppen gibt es nur **pro Spielstand**: Die Gruppen-Datei gehört zu dem Ordner, aus dem sie stammt.
* Eine Gruppen-Datei gilt für den ganzen Ordnerbaum: die **nächstliegende** Datei gewinnt (§2). Unterordner
  ohne eigene Datei teilen die des obersten Blueprint-Ordners – deshalb genügt eine Datei oben.
* `groups-sync` sortiert **nur ein** und löscht nichts; aufräumen tut `groups-apply --prune-missing`.
* Die Sammelgruppe heißt `Neu` (deutsch) oder `New` (englisch), beide Namen werden beim Einsortieren
  erkannt, damit ein Sprachwechsel nicht eine zweite Sammelgruppe erzeugt. Eine von Hand umbenannte
  Sammelgruppe gilt nicht mehr als Sammelgruppe – neue Baupläne bekommen dann eine eigene `Neu`-Gruppe.
* `groups-apply` kann nur Spielstände im **Complete-Tag-Modus** verändern (Satisfactory 1.0-Spielstände;
  Legacy-Spielstände → erklärende Fehlermeldung).
* Eine Änderung wird **im Spiel selbst** abgenommen (Blueprint-Menü): Das Prüfskript vergleicht die
  Einspielung mit einem unabhängigen Node-Parser
  (`T:\TEMP\opencode\sfresearch\savtest\verify-save.cjs`); das Importieren ins Spiel ist am Spiel-PC
  gefahren und bestätigt – die Untergruppen erscheinen gefüllt (§6.2, Protokoll §4.27 in
  [testing.md](testing.md)).
* Der Spiel-Import war der aufwendigste Punkt: Baupläne landen nur dann in ihrer Untergruppe, wenn deren
  **Menü-Priorität brauchbar** ist (gemessen, §6.2). Das Kernmodul nummeriert unbrauchbare Zahlen deshalb neu.
* `--prune-missing` weigert sich, wenn im Blueprint-Ordner gar keine `.sbp` liegt (Schutz gegen ein
  versehentlich leeres Zielverzeichnis).

---

## Siehe auch

* [blueprint-format.md](blueprint-format.md) – Byte-Format von `.sbp` (hier: `.sav`)
* [gui-and-batch.md](gui-and-batch.md) – Tabelle, Filter, gespeicherte Einstellungen
* [testing.md](testing.md) – `tools\groups-test.ps1` und die unabhängige Spielstand-Prüfung
* [status.md](status.md) – was aktuell gilt und was noch offen ist

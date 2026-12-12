# SbpUpDowngrade – Blueprints für Förderbänder, Aufzüge und Rohre umstellen

**Stand: 2026-12-12** · **Anwenderdoku** (Deutsch) · English: [`README.en.md`](README.en.md)

Diese Datei richtet sich an alle, die das Programm **benutzen** wollen: Fenster, Kommandozeile,
Gruppen, Sicherheit der Dateien, Meldungstexte. Gebaut, geprüft und gepflegt wird das Projekt in
[`README-Repo.md`](README-Repo.md); Grundlagen, Messwerte und Einzelheiten stehen in
[`docs/README.md`](docs/README.md).

---

## Was das Programm tut

`SbpUpDowngrade` ändert in Satisfactory-Blueprints (`.sbp`) **alle Förderbänder, Förderaufzüge und
Rohrleitungen (Mk1/Mk2) samt ihren Rohrpumpen um N Mark-Stufen** – eine Datei oder ein ganzer Ordner.
Die Blueprints müssen dafür **nicht neu gebaut** werden: das Werkzeug schreibt nur die Klassennamen und
die zugehörigen Baukosten in der Datei um.

```
sbpupdowngrade "Bandanlage.sbp" +2   →   Bandanlage [Mk6].sbp     (Bänder/Aufzüge +2, Obergrenze Mk6)
sbpupdowngrade "Bandanlage.sbp" -2   →   Bandanlage [Mk4].sbp     (Bänder/Aufzüge −2, Untergrenze Mk1)
sbpupdowngrade "<ordner>" +1           →   alle Blueprints im Ordner in einem Durchlauf
sbpupdowngrade info "<datei|ordner>"   →   anzeigen, was drin steht – schreibt nichts
```

Die **Baukosten und Rezepte im Dateikopf ziehen mit** – sonst rechnet das Spiel im Baumenü mit den
alten Materialien. Die Sidecar-Datei `.sbpcfg` (Anzeigename, Icon) wird mit demselben neuen Namen
übernommen.

**Grenzen, die das Spiel vorgibt:** Bänder und Aufzüge Mk1…Mk6, Rohre und Rohrpumpen nur Mk1 und Mk2.
Ein „Mk3-Rohr“ gibt es nicht; Rohre bleiben bei Mk2, auch wenn die Bänder höher steigen.

---

## Die zwei Programmteile

| Programm | Form | Wofür |
|---|---|---|
| `sbpupdowngrade.exe` (Windows) / `sbpupdowngrade` (Linux) | Kommandozeile | Einzelarbeit, Stapel ganzer Ordner, Gruppierungsarbeiten, Automation |
| `sbpupdowngrade-gui.exe` (Windows) / `sbpupdowngrade-gui` (Linux) | natives Fenster | alles, was man sehen und anklicken will: Tabelle, Filter, Auswahl, Fortschritt, Protokoll |

Beide rufen **dieselbe Kernlogik** auf – Fenster und Kommandozeile liefern identische Dateien.

Fertige Einzeldateien (keine Laufzeit, keine DLL-Ordner, kein Installierer) hängen am **Release** dieses
Repositories: <https://github.com/GitHub-TC/SatisfactoryBlueprints/releases>. Wer selbst baut, findet sie danach
im Ordner `publish\` – dieselben Größen:

| Ordner | Datei | Größe (gemessen 2026-12-12) |
|---|---|---|
| `publish\windows\` | `sbpupdowngrade.exe` | 1 384 448 B |
| `publish\windows\` | `sbpupdowngrade-gui.exe` | 8 618 496 B |
| `publish\linux\` | `sbpupdowngrade` | 1 287 928 B |
| `publish\linux\` | `sbpupdowngrade-gui` | 13 223 688 B (mit dem Merkmal `wayland`; `linux-static` hat bewusst kein Fenster) |
| `publish\linux-static\` | `sbpupdowngrade` | 1 289 776 B (vollständig statisch; läuft auch ohne Systembibliotheken) |

Die Pakete heißen `sbpupdowngrade-0.9.1-windows-x86_64.zip`, `sbpupdowngrade-0.9.1-linux-x86_64.zip` und
`sbpupdowngrade-0.9.1-linux-static-x86_64.zip`; die SHA256-Liste `SHA256SUMS-0.9.1.txt` liegt daneben. Jedes
Paket enthält die Programme, `README.md`, `README.en.md` und die zwei Fenstersfotos.

In jedem dieser Ordner liegt **dieselbe Anwenderdoku** daneben – `README.md`, `README.en.md` und der Ordner
`screenshots\` mit den beiden Fenstebildern. Zum Weitergeben genügt also ein einziger Ordner.

Auf `linux-static` gibt es bewusst **kein Fenster**: eine vollständig statisch gebundene Datei kann die
Fensterbibliotheken von Linux (X11/Wayland) nicht laden. Für Linux ist `publish\linux\` die richtige
Wahl.

---

## Das Fenster benutzen

Start: per Doppelklick auf `sbpupdowngrade-gui.exe`, oder
`sbpupdowngrade-gui.exe "T:\Pfad\zu\Blueprints"` – der Pfad wird sofort eingelesen.
**Ein Ziel als Argument hat den Vorrang** vor dem gemerkten Zielpfad und wird als neuer Zielpfad gemerkt;
ohne Argument gilt der gemerkte Pfad.

Das Fenster ist von oben nach unten in Bänder gegliedert; jedes Band hat eine kleine Überschrift:

| Band | Was dort steht |
|---|---|
| **Kopf** | Programmname, Hinweis, Flaggenknopf (Deutsch/Englisch), **Ordner öffnen**, **Protokoll speichern** |
| **Blueprints** | Zielfeld (Datei- oder Ordnerpfad), **Ordner …**, **Datei …**, **Einlesen** |
| **Gruppen** | Feld für den Spielstand, **Gruppen holen**, **Gruppen einsetzen**, Ankreuzfeld **Gruppen aktualisieren**, dazu die Zahl „Gruppen … Blueprints …“ |
| **Richtung / Stufen** | **höher (+)** / **tiefer (−)**, Stufen 1…6, die Ankreuzfelder darunter, rechts **Verarbeiten** (akzentfarben) und **Abbrechen** |
| **Tabelle** | zwölf Spalten, in den Spaltentiteln die Filterfelder, links das Auswahlhäkchen je Datei |
| **Warnungen** (rechts) | Zusammenfassung der eingelesenen Blueprints („4 Blueprints · 76 Bänder · 44 Aufzüge · 304 Rohre · 8 Pumpen · veränderbar“ – gemessen an den vier Demobauplänen des Programms) und die Warnungen der angeklickten Zeile |
| **Fortschritt** | Balken mit Prozent und Statuszeile („bereit · *n* von *m* Dateien ausgewählt“) |
| **Protokoll** | jede Meldung des Laufs, kopierbar, über **Protokoll speichern** als Datei |

![Die gefüllte Oberfläche: oben das breite Zielfeld, darunter Gruppenzeile und Richtung/Stufen, in der
Mitte die Tabelle mit den Beispiel-Blueprints, rechts die Warnungen, unten Fortschrittsbalken und
Protokoll](screenshots/oberflaeche-de.png)

*Die Oberfläche nach dem Einlesen von 14 Beispiel-Blueprints – deutsch, 1240 × 820 Fensterpunkte. Das
Zielfeld geht über drei Viertel der Fensterbreite, die Knöpfe stehen unter ihrem Feld. Das Bild stammt
aus der Oberfläche selbst: `sbpupdowngrade-gui.exe <ordner> --bild <pfad.bmp>` malt das eigene Fenster
in eine Datei.*

**So geht ein Durchlauf:**

1. **Blueprints**: Ordner oder Datei wählen (Knopf **Ordner …** / **Datei …**) und mit **Einlesen**
   lesen lassen. Das Feld akzeptiert auch einen eingebetteten Pfad; die Tabelle füllt sich.
2. **Richtung** wählen (höher/tiefer) und die **Stufe** 1…6 ankreuzen.
3. Beim ersten Mal **Testlauf (nichts schreiben)** anlassen: Die Tabelle zeigt dann in der Spalte
   **Aktion** (z. B. `Mk6→Mk4`) und **Status**, was passieren würde, ohne etwas zu schreiben.
4. Mit **Verarbeiten** schreiben. Während des Laufs ist nur **Abbrechen** angeklickt; der Balken und die
   Statuszeile melden den Stand.
5. Einzelne Dateien über das **Häkchen** in der Zeile ausnehmen – das Kopf-Häkchen im Spaltentitel setzt
   alle sichtbaren Zeilen. Abgewählte Dateien bleiben auch nach einem Neustart abgewählt.
6. Fertige Datei? Der Name endet auf die höchste im Ergebnis vorkommende Bandstufe, z. B.
   `Bandanlage [Mk6].sbp` (plus `.sbpcfg`). **Ordner öffnen** zeigt ihn im Dateimanager.

**Die Ankreuzfelder** (Vorbelegung in Klammern):

| Feld | Bedeutung |
|---|---|
| **Kosten anpassen** (an) | Baukosten und Rezepte im Dateikopf mitziehen |
| **Rohre und Pumpen umstellen** (an) | Rohre Mk2 ↔ Mk1 und die zugehörigen Pumpen mitbearbeiten |
| **Testlauf (nichts schreiben)** (aus) | nur planen und anzeigen – schreibt nichts |
| **Originale überschreiben (.bak)** (aus) | Ergebnis in den alten Dateinamen schreiben, Vorher-Version als `<datei>.sbp.bak` |
| **Unterordner einbeziehen** (an) | im Ordnermodus auch die Blueprints in den Unterordnern |
| **Ergebnisse überschreiben** (an) | schon vorhandene Ergebnisdatei ersetzen; aus lässt sie unverändert (Status „übersprungen“) |
| **Objekte gegenlesen** (aus) | nach dem Schreiben jede Objektstruktur noch einmal prüfen (langsamer, sicherer) |
| **Gruppen aktualisieren** (an) | umgewandelte Blueprints in der Gruppen-Datei des Ordners umbenennen |

Hinweis zum Gegenlesen: In der **Kommandozeile** ist es bei Schreibläufen Standard – die Bilanz wird auf
`--validate` ausgedruckt, Abweichungen meldet die Kommandozeile auch ohne jeden Schalter (in allen
gemessenen Läufen: keine), abgeschaltet wird das Gegenlesen dort mit `--no-validate`. Im **Fenster** läuft
die Gegenprobe nur, wenn das Ankreuzfeld gesetzt ist (werksmäßig aus, wie in der C#-Fassung); dann meldet
das Protokoll jede Abweichung.

**Filter und Breiten:** In jeder Spaltentitel-Zeile sitzt ein Filterfeld. Textfelder verlangen einen
Textteil; Zahlenfelder nehmen eine Zahl oder einen Vergleich an (`>10`, `<=5`, `!=0`), Größen mit
Einheit (`>48KB`). Die Statuszeile meldet dann „*sichtbare* von *Gesamtzahl* Zeilen sichtbar“.
**Filter löschen** leert alle
Felder, **Breiten zurücksetzen** stellt die Spalten auf die Standardbreite. Spaltenbreiten lassen sich
an den Kopf-Kanten ziehen und bleiben über die Starts gemerkt.

**Sprache:** Der Flaggenknopf im Kopf stellt das ganze Fenster um (Beschriftungen sofort, Zeilentexte
beim nächsten Einlesen).

**Gemerkte Einstellungen:** Ziel- und Spielstandpfad, Richtung, Stufe, alle Ankreuzfelder, Sprache,
Fenstergröße und -lage, gezogene Spaltenbreiten und die gemerkten Abwahlen stehen beim nächsten Start
wieder bereit – in `%APPDATA%\SbpUpDowngrade\gui-settings.json` (Linux `$XDG_CONFIG_HOME` bzw.
`~/.config`). Diese Datei enthält keine Blueprint-Daten.

**Icon:** Das Fenster trägt dasselbe Symbol wie die C#-Fassung – in Titelleiste, Taskleiste und
Alt-Tab.

---

## Die Kommandozeile benutzen

```
sbpupdowngrade info <datei.sbp|ordner> [--validate] [--verbose] [--dump N]
sbpupdowngrade <datei.sbp> <Delta> [Optionen]
sbpupdowngrade <ordner>    <Delta> [Optionen]     ← Stapel: alle Blueprints im Ordner
sbpupdowngrade groups-extract <ordner> [--save <spielstand>] [-o <gruppen-datei>]
sbpupdowngrade groups-sync    <ordner> [-o <gruppen-datei>]
sbpupdowngrade groups-apply   <ordner> [--save <spielstand>] [-o <neuer spielstand>] [--prune-missing]
sbpupdowngrade groups-list    <ordner>
sbpupdowngrade --help
```

`<Delta>` ist `+N` (N Stufen höher) oder `-N` (N Stufen tiefer). `0` ist ein Fehler.

| Option | Bedeutung |
|---|---|
| `info` | Blueprint ansehen, nichts schreiben (Bänder, Aufzüge, Rohre, Pumpen, Kosten, Rezepte) |
| `--dry-run` | nur anzeigen, was passieren würde |
| `--in-place` | Original überschreiben, Vorher-Version als `<datei>.sbp.bak` |
| `-o <pfad>` / `--out <pfad>` | eigener Ausgabename statt `… [MkN].sbp` (im Ordnermodus nicht möglich) |
| `--keep-cost` | Baukosten im Dateikopf **nicht** anpassen |
| `--pipes` / `--no-pipes` | Rohre und Pumpen mitbearbeiten (Standard) bzw. in Ruhe lassen |
| `--validate` | die Blob-Gegenprobe **ausdrucken** – das Gegenlesen selbst läuft bei Schreibläufen von selbst |
| `--no-validate` | das Gegenlesen der Objekte abschalten (nur bei Schreibläufen) |
| `--verbose` | alle Kostenposten, alle Bauteile, Bänder/Aufzüge/Rohre einzeln aufzählen |
| `--no-recursive` | im Ordnermodus nur die Dateien dieses Ordners |
| `--no-overwrite` | im Ordnermodus vorhandene Ergebnisdateien unverändert lassen |
| `--no-groups` | die Gruppen-Datei des Ordners nicht mitschreiben |
| `--report <datei>` | zum Stapel zusätzlich einen Bericht als Datei schreiben |
| `--save <datei\|ordner>` | Spielstand für die Gruppenbefehle (Standard: neueste `.sav`) |
| `--prune-missing` | `groups-apply`: Spielstand-Einträge ohne passende `.sbp` entfernen |
| `--lang <de\|en>` | Sprache aller Meldungen (auch über `SBPUPDOWNGRADE_LANG`) |
| `--version`, `-V` | Fassung des Werkzeugs nennen (Exit-Code `0`) |
| `-h`, `--help`, `?` | Verwendungstext |

```powershell
sbpupdowngrade info "Bandanlage.sbp" --verbose          # erst ansehen
sbpupdowngrade "Bandanlage.sbp" +2 --dry-run          # dann planen lassen
sbpupdowngrade "Bandanlage.sbp" +2                     # dann schreiben (Objekte werden gegenlesen)
sbpupdowngrade "<ordner>" -1 --report bericht.txt     # Stapel samt Bericht
sbpupdowngrade "Rohrnetz.sbp" -1 --no-pipes           # ohne die Rohre
```

**Exit-Codes:** `0` Erfolg · `1` Verwendungstext (`--help` selbst ist `0`) · `2` Blueprint-/Eingabefehler ·
`3` Datei konnte nicht gelesen oder geschrieben werden · `4` unerwarteter Fehler. Bei einem Stapel heißt
`2`: mindestens ein Blueprint war fehlerhaft – die übrigen sind trotzdem bearbeitet.

---

## Blueprints und Dateien: was geschrieben wird

| Was | Wann | Wohin |
|---|---|---|
| Ausgabe-Blueprint | jeder Schreiblauf | neuer Name `… [MkN].sbp` (oder `-o` bzw. **Originale überschreiben**) |
| Sidecar `.sbpcfg` | automatisch, wenn die Eingabe eine hat | gleicher Grundname wie die Ausgabe |
| Sicherung der Eingabe | nur bei **Originale überschreiben** / `--in-place` | `<eingabe>.sbp.bak` |
| Gruppen-Datei | **Gruppen aktualisieren**, `groups-extract`, `groups-sync`, `groups-apply` | `<blueprint-ordner>\blueprint-groups.json` |
| Spielstand | nur **Gruppen einsetzen** / `groups-apply` | an Ort und Stelle, Sicherung `<spielstand>.sav.bak` |
| Eingabe-Blueprint | **nie** verändert (außer mit **Originale überschreiben**) | – |

Ein schon vorhandener Anhängsel `[MkN]` im Eingabenamen wird vorher entfernt – mehrfaches Anwenden
stapelt also keine Klammern.

**Empfohlener Ablauf:** erst ansehen (`info` / Testlauf), dann schreiben, Ergebnis mit einer zusätzlichen
Kopie der Ordner sichern. Satisfactory muss während der Arbeit an den Dateien **nicht** laufen; für
`groups-apply` muss das **Spiel beendet** sein, sonst meldet das Werkzeug „Spielstand ist gesperrt“ und
lässt den Spielstand unangetastet.

---

## Blueprint-Gruppen (Ordner im Spiel)

Satisfactory legt Blueprints in Kategorien und Unterordnern ab. Diese Gruppierung liegt im Spielstand;
das Werkzeug holt sie in eine lesbare Datei, lässt sie bearbeiten und spielt sie zurück:

1. **Gruppen holen** (`groups-extract`): schreibt `blueprint-groups.json` in den **obersten**
   Blueprint-Ordner. Unterordner benutzen dieselbe Datei. Diese Datei ist normale UTF-8-Textdatei und
   lässt sich in jedem Editor umsortieren.
2. In der Datei umsortieren, wie gewünscht.
3. **Gruppen einsetzen** (`groups-apply`): schreibt die Gruppierung in den Spielstand zurück, nachdem
   der Spielstand als `.bak` gesichert wurde. Im Fenster kommt vorher eine Rückfrage.

Fehlende Baupläne sortiert das Werkzeug selbst ein (`groups-sync`, Sammelgruppe **„Neu“** nach Ordner);
in der Tabelle erscheinen sie in der Spalte **Gruppe** als „Neu / ohne Ordner“.

---

## Meldungstexte

Jede Fehlermeldung bringt die Erklärung direkt darunter – eingerückt, deutsch `Ursache:`, englisch
`Cause:`: welche Stelle gemeint ist, woran es liegt und was als Nächstes zu prüfen ist.

Zahlen (Nachkommastellen bei Längen, Höhen, Materialmengen) folgen der **Systemsprache**, nicht der
Meldungssprache: auf einem deutschen System bleibt das Komma auch bei `--lang en`.

Häufige Fälle:

| Symptom | Abhilfe |
|---|---|
| Ausgabedatei scheinbar nicht vorhanden, obwohl „geschrieben: …“ dasteht | PowerShell-Argumente mit `[Mk6]` immer mit `-LiteralPath` angeben – eckige Klammern sind dort Platzhalter |
| Umlaute erscheinen als `?` | vor dem Aufruf `[Console]::OutputEncoding = [Text.Encoding]::UTF8` setzen |
| Zeile meldet „ohne Änderungen“ | der Blueprint enthält keine Bänder, Aufzüge oder Rohre – oder alles liegt schon an der Grenze (Rohre sind bei `+N` ohnehin Mk2) |
| Stapel meldet „übersprungen“ | der Ergebnisname wäre schon belegt oder zwei Eingaben wollen denselben Namen: andere Stufe wählen oder **Ergebnisse überschreiben** anlassen |
| „Spielstand ist gesperrt“ | Satisfactory läuft noch – Spiel beenden und erneut versuchen |
| „HeaderVersion N nicht unterstützt“ | die Datei stammt aus einem anderen Spielstand als erwartet (unterstützt ist HeaderVersion 2) |
| Warnung wie „156 nach Geometrie erwartet, im Header stehen nur 147“ | die Header-Kosten sind Spielaggregate, keine Geometriesumme – das Klemmen ist normal |

---

## Am Spiel abgenommen

Der **Import ins Spiel** (fertige `.sbp` **+** `.sbpcfg` in
`%LOCALAPPDATA%\FactoryGame\Saved\SaveGames\blueprints\<SPIELSTAND>\` legen und das Spiel neu laden) und
das **Einspielen der Gruppierung in einen echten Spielstand** sind am Spiel selbst abgenommen: Der
umgebaute Stand lädt, und das Blueprint-Menü zeigt die Untergruppen **gefüllt** statt der Sammelgruppe.
Nachgemessen an der Datei, die das Spiel dabei selbst geschrieben hat: **61 Untergruppen, keine mit
unbrauchbarer Menü-Priorität, 316 Baupläne** – 25 neu eingetragene Namen in neun Untergruppen
(`Gleise` 4, `Bahnhof` 3, `Strecke` 3, `Warenlager` 2 …), 283 verbleiben in der Sammelgruppe.
Protokolle §4.25 und §4.27 in [`docs/testing.md`](docs/testing.md), Stand in
[`docs/status.md`](docs/status.md).

---

## Mehr lesen

Die folgenden Artikel liegen im **Repository** (Ordner `docs\`, dazu `README-Repo.md`) – im
Veröffentlichungsordner neben den Programmdateien stehen nur `README.md`, `README.en.md` und
`screenshots\`.

| Dokument | Inhalt |
|---|---|
| [`docs/README.md`](docs/README.md) | Einstieg in die ganze Doku: Voraussetzungen, Quickstart, Bedienung, Troubleshooting |
| [`docs/blueprint-groups.md`](docs/blueprint-groups.md) | Gruppen-Datei im Detail, `groups-extract` / `groups-sync` / `groups-apply` |
| [`docs/belts-and-costs.md`](docs/belts-and-costs.md) | Stufen, Längen, Höhen und die Kostenregeln dahinter |
| [`docs/blueprint-format.md`](docs/blueprint-format.md) | Aufbau einer `.sbp`-Datei, Feld für Feld gemessen |
| [`docs/gui-and-batch.md`](docs/gui-and-batch.md) | Stapelverarbeitung, Veröffentlichung, Oberflächenbau |
| [`docs/status.md`](docs/status.md) | was steht, was nicht, offene Punkte |
| [`README-Repo.md`](README-Repo.md) / [`README-Repo.en.md`](README-Repo.en.md) | Build, Prüfsuiten, Projektregeln |

# Belt-Stufen, Geometrie und die Kosten im Header

> **Doku-Regel:** Diese Datei ist IMMER aktuell zu halten. Veraltete/inakkurate Doku gilt als **Fehler**.
> Jede Änderung an Stufen-Daten, Messlogik oder Kostenlogik muss diese Datei im selben Schritt
> aktualisieren. Wiki-Aussagen sind als Zitat bzw. „Wiki“ gekennzeichnet, eigene Regeln als
> „Tool-Regel“ – Tool-Regeln nur mit Beleg aus Messung ändern.

**Stand: 2026-12-12**

---

## 1. Die sechs Mark-Stufen (Bänder und Aufzüge)

Wiki-Tabelle `Conveyor Belts` / `Conveyor Lifts` (satisfactory.wiki.gg), Grundkosten pro
Kostenabschnitt:

| Mk | Items/min | Freischaltung | Band: Grundkosten | Aufzug: Grundkosten | Deskriptor im Blueprint |
|---|---|---|---|---|---|
| Mk1 | 60 | Tier 0 (HUB Upgrade 4) / Tier 1 (Logistics) | 1× Iron Plate | 2× Iron Plate | `Desc_IronPlate` |
| Mk2 | 120 | Tier 2 | 1× Reinforced Iron Plate | 2× Reinforced Iron Plate | `Desc_IronPlateReinforced` |
| Mk3 | 270 | Tier 4 | 1× Steel Beam | 2× Steel Beam | `Desc_SteelPlate` |
| Mk4 | 480 | Tier 5 | 1× Encased Industrial Beam | 2× Encased Industrial Beam | `Desc_SteelPlateReinforced` |
| Mk5 | 780 | Tier 7 | 1× Alclad Aluminum Sheet | 2× Alclad Aluminum Sheet | `Desc_AluminumPlate` |
| Mk6 | 1200 | Tier 9 (Peak Efficiency) | 1× Ficsite Trigon + 1× Time Crystal | 2× Ficsite Trigon + 2× Time Crystal | `Desc_FicsiteMesh` + `Desc_TimeCrystal` |

Merksätze daraus:

- Der Deskriptor folgt dem **Item-Objektnamen**, nicht dem Anzeigenamen: Steel Beam = `Desc_SteelPlate`,
  Encased Industrial Beam = `Desc_SteelPlateReinforced`, Alclad Aluminum Sheet = `Desc_AluminumPlate`,
  Ficsite Trigon = `Desc_FicsiteMesh`.
- Mk6 hat **zwei** Materialien. Der Tool behandelt Zeitkristall als „Zweitposten“ und verschiebt ihn
  automatisch in gleicher Menge mit.
- Aufzüge kosten das Doppelte des Bands – deshalb ist im Tool `LiftRecipeUnits = 2`,
  `BeltRecipeUnits = 1`.

Klassen- und Rezeptnamen im Blueprint (`crates\core\src\belts.rs`):

| Mk | Band-Klasse | Aufzug-Klasse | Rezeptpfad-Muster |
|---|---|---|---|
| 1…6 | `Build_ConveyorBeltMkN` | `Build_ConveyorLiftMkN` | `/Game/FactoryGame/Recipes/Buildings/Recipe_ConveyorBeltMkN.Recipe_ConveyorBeltMkN_C` |

Deskriptorpfad-Muster:

```
/Game/FactoryGame/Resource/Parts/<Itemname>/Desc_<Itemname>.Desc_<Itemname>_C
z. B. /Game/FactoryGame/Resource/Parts/FicsiteMesh/Desc_FicsiteMesh.Desc_FicsiteMesh_C
```

---

## 2. Rohre und Pumpen (nur Mk1 und Mk2)

Fluide Leitungen existieren nur in zwei Stufen; Klassen und Grundkosten
(`crates\core\src\pipes.rs`, Klassenpfade aus den Blueprint-Dateien gemessen):

| Familie | Klasse Mk1 → Mk2 | Grundkosten Mk1 | Grundkosten Mk2 |
|---|---|---|---|
| Rohr | `Build_Pipeline` → `Build_PipelineMK2` | 1× Kupferplatte (`Desc_CopperSheet`) | 2× Kupferplatte + 1× Kunststoff (`Desc_Plastic`) |
| Rohr ohne Flussanzeige | `Build_Pipeline_NoIndicator` → `Build_PipelineMK2_NoIndicator` | wie Rohr | wie Rohr |
| Rohrpumpe | `Build_PipelinePump` → `Build_PipelinePumpMK2` | 2× Kupferplatte + 2× Rotor (`Desc_Rotor`) | 1× Schwerer Modularer Rahmen (`Desc_ModularFrameHeavy`) + 2× Motor (`Desc_Motor`) + 10× Kunststoff |

Rezeptpfade nach demselben Muster wie bei den Bändern
(`Recipe_PipelineMK2`, `Recipe_Pipeline`, `Recipe_PipelinePumpMK2`, …).

Wiki-Fakten (satisfactory.wiki.gg, Artikel `Pipelines` und `Pipeline Pump`):

- Fördermenge: Mk1 300 m³/min, Mk2 600 m³/min; ein Meter Rohr fasst 1,327 m³.
- Förderhöhe der Pumpen (Wiki `Head lift`): Mk1 20 m empfohlen / 22 m real, Mk2 50 m / 55 m –
  Baukosten je Pumpe sind **unabhängig von der Leitungslänge**.
- Ein Mk1-Rohr lässt sich im Spiel nur über die Rezept-Umwandlung Mk1 → Mk2 bauen; die Klasse
  wechselt dabei (`Build_Pipeline` → `Build_PipelineMK2`) – genau diese Umbenennung macht der Tool
  nachträglich in der Datei (siehe `blueprint-format.md`, Abschnitt FString-Längenkorrektur).

**Nicht** mitgenommen werden die Rohr-Teile ohne Mark-Stufe: Halterungen
(`Build_PipeSupport*`, `Build_PipelineSupport*`), Wanddurchführungen, Junctions,
Flussanzeigen. Sie behalten Stufe, Kosten und Klasse.

---

## 3. Geometrie: wie der Tool Länge bzw. Höhe findet

| Bauteil | Quelle im Objekt-Blob | gemessene Größe |
|---|---|---|
| `Build_ConveyorBeltMk*` | `mCachedLength` (cm); Fallback `mSplineData` | Bandlänge |
| `Build_ConveyorLiftMk*` | `mTopTransform` (`Transform`), Translation **Z** | Höhe des Aufzugs |
| `Build_Pipeline*`, `Build_PipelinePump*` | `mSplineData` (Array of `SplinePointData`, cm) | **Bogenlänge** der Spline (siehe unten) |

Fallback-Reihenfolge beim Aufzug: `mTopTransform` → Spline-Länge → 0 (mit Warnung). Bänder ohne
`mCachedLength` **und** ohne Stützpunkte ergeben 0 m und werden gemeldet; ein Rohr ohne Stützpunkte
behält seine Materialien unverändert (Warnung).

### Bogenlänge statt Luftlinie (Tool-Regel, belegt)

Das Spiel berechnet die Länge einer Leitung als Spline-Länge im Weltraum
(`FGBuildablePipeBase.h`: „Returns the length of the spline in world space“), und die
Spielquelle rechnet die Kostenabschnitte so:

> `FMath::Max(1, FMath::RoundToInt(totalLength / costSegmentLength))` – `FGBuildable.cpp` (SML-Mirror)

Der Tool rechnet dieselbe Kurve nach: gerade Spline-Abschnitte (Ein- und Aus-Tangente gleich) als
Gerade, gekrümmte Abschnitte als Bogenlänge der kubischen Hermite-Kurve durch `LeaveTangent` und
`ArriveTangent` (400 Abtastschritte). Damit zählen – wie im Spiel – **auch Böge** Material.

Beleg aus `4x Mixer Mk6.sbp`: drei Leitungen mit 9,838 m Luftlinie, aber 10,147 m Bogenlänge
entscheiden zwischen 2 und 3 Kostenabschnitten; nur die Bogenlänge schließt die
Header-Kostenrechnung der Datei exakt ab (siehe Abschnitt 5, Beispiel `−1`). Eine Durchsuchung
aller 156 Blueprint-Dateien der beiden Spielordner über 60 Modelle (Luftlinie|Bogen × Abschnitts-
länge 2…6 m × round/ceil/floor+1/floor) ließ genau ein übrig: Bogen + 4 m + runden.

Wiki-Grenzen (nur Orientierung, der Tool prüft sie nicht nach):

- Bandsegment: ~0,5 … 56 m, minimaler Biegeradius 2 m, maximale Steigung 35°.
- Aufzug: Höhe 4 … 48 m (Höchstwert über Floor Holes umgehbar).
- Rohrsegment: 1 … 56 m.

Zählung im Test-Blueprint (`sbpupdowngrade info`):

```
Objekte 803 (355 Aktoren, 448 Komponenten), Bänder 19, Aufzüge 11, Rohre 76, Pumpen 2, Objektkopf 197910 Bytes
Bänder nach Mark: Mk5×2, Mk6×17, Aufzüge nach Mark: Mk6×11
Rohre nach Mark: Mk2×76, Pumpen nach Mark: Mk2×2
```

Längen und Einheiten je Familie zeigt der Bearbeitslauf (`--dry-run`): 71 Rohre 535,71 m → 138,
5 Rohre ohne Anzeige 42,15 m → 11, zusammen **577,86 m → 149 Abschnitte**.

Anzeigewert der Länge ist auf 3 Nachkommastellen gerundet. Die Material-Einheiten werden aus dem
**unchanged-Rohwert** berechnet, deshalb kann eine als `2,000 m` gezeigte Strecke 2,0004 m sein und
eine Einheit mehr ergeben (bei Rohren: Aufrundung auf den nächsten 4-m-Abschnitt).

---

## 4. Kosten-Einheiten pro Bauteil (Tool-Regel)

```
Band:    Einheiten = max(1, ceil(Länge_m / 2)) × 1
Aufzug:  Einheiten = max(1, ceil(Höhe_m  / 2)) × 2
Rohr:    Einheiten = max(1, round(Bogenlänge_m / 4))      (kaufmännisch, .5 aufwärts)
Pumpe:   Einheiten = 1 je gebautem Objekt (Festkosten je Pumpe, siehe Abschnitt 2)
```

Begründung:

- Die Abschnittslängen sind gemessen: Rohre 4 m, Bänder und Aufzüge 2 m
  (156-Blueprint-Sweep, siehe Abschnitt 3); die 1-Abschnitt-Untergrenze ist wörtlich die
  Spielformel `Max(1, RoundToInt(len / segment))`.
- Wiki (Conveyor Lifts, wörtlich): *„The building cost is 1 x base cost per meter, but the height used
  in calculating the cost is rounded up to the nearest even integer. For example, a Mk.1 lift base
  cost is 2 iron plates. At height of 9m or 10m, the cost is 10 iron plates. At height of 47 or 48m,
  the cost is 48 iron plates.“*
  Das ist exakt die Formel oben: 9 m → ceil(9/2) × 2 = 10 ✓, 48 m → 48 ✓, 5 m → 6 ✓.
- Bänder: 1 Grundmaterial pro angefangene 2 m (entspricht dem Kostenverhältnis im Spiel; die
  Wiki-Tabelle für Bänder nennt nur die Grundkosten des Segmentes, keine Längenformel).

**Vertrauensgrad:** Die Rohr-Einheiten sind am Header aller 156 Blueprints **verifiziert**
(kein einziger Header liegt *unter* der Vorhersage). Die Band-/Aufzug-Einheiten waren lange eine
**Schätzung** (Brute-Force-Fit über 61 gleich gute Varianten) und sind inzwischen durch eine
Rückrechnung über echte Blueprint-Köpfe **gemessen gestützt** (nächster Unterabschnitt); die
**Rundung je Objekt** bleibt eine obere Grenze. Benutzt werden die Einheiten deshalb nie zur
absoluten Neuberechnung, sondern nur als Verschiebungsgröße (Abschnitt 5).

### Rückrechnung über echte Blueprint-Köpfe (gemessen 2026-12-12)

Der Kopf postet Material **summiert**, und Bänder und Aufzüge derselben Mark teilen denselben Posten.
145 Spieloriginale (Korpus aus testing.md §4.17), 134 Paare *Datei und Mark*, davon **62 eindeutig**
(kein Objekt ohne bekannten Kostensatz im Blueprint, und die Zutat wird von keiner anderen Klasse
verbraucht) – nur diese 62 zählen als Beleg; Messweg und Protokolle: testing.md §4.19.

Zwei Fragen, beide gemessen beantwortet:

| Frage | Messergebnis |
|---|---|
| Wie viel Material kostet ein Meter Band, wie viel ein Meter Aufzug? | **Band 1 Einheit je 2 m, Aufzug doppelt (1 je 1 m)**. Von den 12 Paaren mit Bändern **und** Aufzügen trifft kein anderes Faktorpaar eines; bei den 4 Paaren ohne Bänder entscheidet allein der Aufzug, und dort trifft ebenfalls nur 1 je 1 m. Bänder mit 1 Einheit je 1 m liegen in **allen 46** Paaren ohne Aufzüge über dem Kopf (Gruppentabelle: testing.md §4.19). |
| Wird je Objekt auf- oder je Datei abgerundet? | **Die Rundung je Objekt (Tool-Regel) ist eine obere Grenze:** sie liegt in 43 von 62 Paaren über dem Kopf, in keinem darunter. Die Summe der Meter, auf Dateiebene abgerundet, liegt nur in 2 Paaren über dem Kopf (je 1 Einheit) und trifft in **42 von 62** Paaren exakt. |

Das ändert an der Tool-Regel oben nichts (sie bleibt die obere Grenze, die der Tool für
**Verschiebungen** benutzt), aber es belegt die Faktoren 1:2 zwischen Band und Aufzug und zeigt, dass
der Blueprint-Kopf der **Summenrechnung** folgt, nicht der Rundung je Objekt.

---

## 5. Was mit den Header-Kosten passiert

Der Blueprint-Kopf enthält aggregate Baumengen (`Desc_*` → Menge), **keine** Stücklisten je Bauteil.
Eine 156 Einheiten lange Mk6-Geometrie kann im Kopf z. B. nur 147 `Desc_FicsiteMesh` stehen haben
(Blueprint-Referenzen, gemeinsame Pfosten, stapelbare Bauweise).

Der Tool verschiebt deshalb **Identität, nicht Menge**:

1. Messungen werden nach `(von-Mk → nach-Mk)` gruppiert (Bänder, Aufzüge, Rohre und Pumpen je
   Familie und Stufenpaar zusammen).
2. Gesucht wird der Header-Posten des Ausgangsmaterials (`Desc_<alt>`).
3. Verschoben wird `min(Geometrie-Einheiten, vorhandene Header-Menge)` auf `Desc_<neu>`; fehlt der
   Ziel-Posten, wird er angehängt (Menge 0, dann erhöht). Bei Rohrpumpen passiert das regelmäßig,
   z. B. `Desc_Rotor` beim Übergang Mk2 → Mk1.
4. Posten mit Menge 0 werden aus der Liste entfernt.
5. Bei Mk6 als Start **oder** Ziel läuft derselbe Schritt noch einmal für `Desc_TimeCrystal`.
6. `--keep-cost` überspringt den kompletten Schritt (auch für Rohre und Pumpen).

### Beispiel `−1` mit Rohren (Testdatei, reale Ausgabe)

```
Rohr: 71 Stück Mk2, 535,71 m, 138 Material-Einheiten  ->  Mk1
Rohr ohne Anzeige: 5 Stück Mk2, 42,15 m, 11 Material-Einheiten  ->  Mk1
Rohrpumpe: 2 Stück Mk2  ->  Mk1
Kosten im Header verschoben:
   Mk2 -> Mk1: Desc_CopperSheet 138x      (Rohr)
   Mk2 -> Mk1: Desc_Plastic 138x          (Rohr)
   Mk2 -> Mk1: Desc_CopperSheet 11x       (Rohr ohne Anzeige)
   Mk2 -> Mk1: Desc_Plastic 11x           (Rohr ohne Anzeige)
   Mk2 -> Mk1: Desc_CopperSheet 4x        (Pumpe: Mk1 hat Kupfer, Mk2 nicht)
   Mk2 -> Mk1: Desc_ModularFrameHeavy 2x  (Pumpe)
   Mk2 -> Mk1: Desc_Motor 4x              (Pumpe)
   Mk2 -> Mk1: Desc_Plastic 20x           (Pumpe)
   Mk2 -> Mk1: Desc_Rotor 4x              (Pumpe, neuer Posten)
Warnung: Desc_Rotor: neuer Posten im Header (4 für Rohrpumpe Mk2→Mk1).
```

Nachrechnung der Testdatei: vorher 358 Kupferplatten / 169 Kunststoff. Leitungen ziehen
138 + 11 = **149** Kupfer und 149 Kunststoff ab – genau die 149 Kostenabschnitte der 76 Rohre.
Die zwei Junctions (12 Stück × 5 Kupfer, Festkosten, unverändert) und die Pumpen
(+4 Kupfer, −20 Kunststoff) erklären den Rest: 358 − 149 + 4 = **213 Kupfer**, 169 − 149 − 20 =
**0 Kunststoff**. Diese Rechnung ist der Grund, warum der Tool Rohre nach Bogenlänge zählt.

### Beispiel `+2` (Testdatei, reale Ausgabe)

Rohre haben maximal Mk2 – ein Upgrade kann sie nicht verändern, sie werden nur mitgezählt:

```
Förderbänder:
   Mk5: 2 Stück, 4,00 m, 4 Material-Einheiten  ->  Mk6
   Mk6: 17 Stück, 157,07 m, 88 Material-Einheiten
Förderaufzüge:
   Mk6: 11 Stück, 62,00 m, 68 Material-Einheiten
   Rohr: 71 Stück Mk2, 535,71 m, 138 Material-Einheiten
   Rohr ohne Anzeige: 5 Stück Mk2, 42,15 m, 11 Material-Einheiten
   Rohrpumpe: 2 Stück Mk2
Klassen-Token im Body: 28 getauscht, 383 unverändert
Rezeptliste: 25 Einträge (1 geändert, 1 zusammengeführt)
Kosten im Header verschoben:
   Mk5 -> Mk6: Desc_FicsiteMesh 2x
   Mk5 -> Mk6: Desc_TimeCrystal 2x
Warnung: Desc_AluminumPlate: 4 nach Geometrie erwartet, im Header stehen nur 2 – 2 verschoben.
```

Es werden also **2** Alclad-Aluminum-Sheets zu Ficsite-Trigon + Zeitkristall, obwohl die Geometrie
4 Einheiten will: im Header standen nur 2.

### Beispiel `−2` (Testdatei, reale Ausgabe)

```
Klassen-Token im Body: 411 getauscht, 0 unverändert
   Belt Mk5 -> Mk3: 28x
   Belt Mk6 -> Mk4: 234x
   Lift Mk6 -> Mk4: 149x
Rezeptliste: 26 Einträge (6 geändert)
Kosten im Header verschoben:
   Mk5 -> Mk3: Desc_SteelPlate 2x
   Mk6 -> Mk4: Desc_SteelPlateReinforced 147x
   Mk6 -> Mk4: Desc_TimeCrystal 147x
   … (die Rohr- und Pumpen-Zeilen wie im Beispiel −1 oben)
Warnung: Desc_AluminumPlate: 4 erwartet, im Header stehen nur 2 – 2 verschoben.
Warnung: Desc_FicsiteMesh: 156 erwartet, im Header stehen nur 147 – 147 verschoben.
Warnung: Desc_Rotor: neuer Posten im Header (4 für Rohrpumpe Mk2→Mk1).
Ausgabename: 4x Mixer Mk6 [Mk4].sbp
```

Die Zeitkristalle (147) wandern mit, weil Mk6 die Quelle war – das ist
gewollt, sonst „verschenkt“ der Blueprint Zeitkristalle.

### Warnungen richtig lesen

| Meldung | Bedeutung |
|---|---|
| `Desc_X: 156 nach Geometrie erwartet, im Header stehen nur 147 – 147 verschoben.` | Header-Menge kleiner als Geometrie-Schätzung → geklemmt. **Normal**, keine fehlerhafte Datei. |
| `Desc_X: kein Posten im Header – N Einträge nur nach Geometrie berechnet.` | Material im Kopf gar nicht vorhanden (z. B. wenn ein Rezept im Blueprint nie gebaut wurde). Der Ziel-Posten bekommt trotzdem die Menge. |
| `Desc_Rotor: neuer Posten im Header (4 für Rohrpumpe Mk2→Mk1).` | Der Mk1-Pumpe fehlt ihr Material-Posten komplett – er wird neu angehängt. Ebenso **Normal**. |
| `Rohr …: keine Stützpunkte gefunden` / `Datenblock nicht lesbar` | Länge unbekannt → dieses Rohr wird umbenannt, aber seine Materialien bleiben unverändert. |

Wenn eine Kostenanpassung überhaupt nicht gewünscht ist: `--keep-cost` – dann bleiben die Materialien
auf der alten Stufe stehen, das Spiel zeigt im Baumenü die alten Materialien an.

---

## 6. Was bewusst **nicht** getan wird

- Keine Neuberechnung der Baukosten aus der Geometrie (dafür fehlt die Zuordnung „which material for
  which part“, und der Blueprint-Kopf kennt nur Aggregate). Auch die Rohr-Kosten werden nur als
  **Differenz** (Mk1↔Mk2) angefasst, nicht als Absolutwert.
- Keine Mengenerhöhung: der Tool erfindet keine Materialien, verschiebbare Mengen bleiben erhalten
  (entliehene Entscheidung: „Mengen 1:1 übernehmen + Geometrie-Fallback“); ausgenommen sind die
  neu angehängten Posten, die eine Klassenstufe zwingend braucht (z. B. `Desc_Rotor`).
- Keine Anpassung der `.sbpcfg`-Beschreibung (die zeigt weiterhin „Förderbank Mk6“).
- Keine Änderung von Rohr-Halterungen, Junctions, Flussanzeigen, Monitoren, Masten, Fundamenten
  und Verzierungen; `--no-pipes` lässt zusätzlich alle Rohre und Pumpen unberührt.

## 7. Offene Punkte

- Der Import der umklassifizierten Rohre im Spiel (Klassenpfad-Umbenennung statt
  `+ClassRedirects`) ist **am Spiel abgenommen** (2026-12-12, §4.27 in [testing.md](testing.md)).
- Ein Blueprint **nur** mit Rohren fehlt im Korpus; die Absolutwerte hängen an der
  Mehrdatei-Kalibrierung (156 Dateien) und den Wiki-Kosten.
- Die Kostentabelle der Objektklassen (191 Klassen aus den Forschungsdaten) kennt **33 Klassenarten
  nicht**, die in den Spiel-Blueprints vorkommen – u. a. `Build_ConveyorAttachmentSplitterLift`,
  `Build_ConveyorAttachmentMergerLift`, `Build_Ladder`, `Build_LargeVent` und mehrere Wand-, Fenster-
  und Torelemente. Deshalb sind 44 von 134 Rückrechnungs-Paaren (in 36 Dateien) nicht verwertbar
  (testing.md §4.19).
- Die Rückrechnung der Band-/Aufzug-Kosten ist an **Längen bis 44 m Aufzug** und bis 1 134 m Band je
  Familie und Stufe (13 615 Bandmeter über alle Paare) belegt; ob der doppelte Aufzug-Ansatz bei noch
  höheren Aufzügen ebenfalls exakt bleibt, ist im Korpus nicht entscheidbar.

# `.sbp`- und `.sbpcfg`-Format (aus der Datei gemessen)

> **Doku-Regel:** Diese Datei ist IMMER aktuell zu halten. Veraltete/inakkurate Doku gilt als **Fehler**.
> Jede Änderung am Formatverständnis oder am Schreibweg muss diese Datei im selben Schritt aktualisieren.
> Jeder Offset hier ist an der Testdatei `4x Mixer Mk6.sbp` gemessen – neue Offset-Angaben nur mit
> Beleg (Skript + Protokoll) ergänzen, sonst wieder entfernen.

**Stand: 2026-12-12**

Belegdatei: `test\4x Mixer Mk6.sbp`, 49 618 Bytes, 6 Chunks, Body 764 919 Bytes, 803 Objekte.
Nachschlagewerk für die Feldreihenfolge: GreyHak, `sat_sav_parse` (`sbp_parse.py`, `sav_parse.py`),
sinngemäß auch moritz-h, `SATISFACTORY_SAVE.md`. Die Werte unten sind jedoch **eigenständig an der
Testdatei gemessen** (Kopf consumes bis EOF, alle Größenangaben widerspruchsfrei).

---

## 1. Grobaufbau einer `.sbp`

```
┌──────────────────────────────┐ Offset 0
│ Dateikopf (unkomprimiert)    │  4644 Bytes
├──────────────────────────────┤
│ Chunk 1  (ZLIB)              │
│ Chunk 2  (ZLIB)              │  zusammen 43 174 Bytes Dateigröße
│ …                          │
│ Chunk 6  (ZLIB)              │
└──────────────────────────────┘ Offset 49 618
```

Die Chunks zusammen ergeben den **Body** (764 919 Bytes unkomprimiert). Der Body ist das eigentliche
Blueprint: Objekt-Verzeichnis + Objekt-Daten.

**Kein `totalHeaderSize`-Feld** in `.sbp` (anders als im `.sav`-Save-Format): der Kopf endet genau
dort, wo die erste Chunk-Signatur (`C1 83 2A 9E`) beginnt.

---

## 2. Dateikopf

| Offset | Feld | Typ | Wert (Testdatei) |
|---|---|---|---|
| 0 | `headerVersion` | uint32 | **2** (Blueprint-Datei) |
| 4 | `saveVersion` | uint32 | 60 |
| 8 | `buildVersion` (Changelist des Spiels) | uint32 | 523335 |
| 12 / 16 / 20 | Designdimension X / Y / Z | uint32 | 6 / 6 / 6 |
| 24 | `buildableCosts` Anzahl | int32 | 19 |
| 28 … 1773 | Kostenliste (siehe 2.1) | – | 19 Posten, Summe 2422 |
| 1774 | `buildableRecipes` Anzahl | int32 | 26 |
| 1778 … 4420 | Rezeptliste (siehe 2.2) | – | 26 Rezepte |
| **4421 … 4643** | `FSaveObjectVersionData` (223 Bytes, siehe 3) | – | UE5 1017, Engine 5.6.1 |
| **4644** | erste Chunk-Signatur | – | `C1 83 2A 9E` |

Hinweise:

- Es gibt in `.sbp` **kein** `mapName`/`Persistent_Level`-Feld im Kopf (das kennen `.sav`-Dateien).
  Der Levelname steckt in den Objektnamen selbst (`Persistent_Level:PersistentLevel.…`).
- Auch kein Blueprint-Farbfeld im Kopf: Die Blueprint-Farbe steht als Property
  (`FactoryCustomizationData`/`PersistentGlobalIconId`) in den Objekt-Blobs.

### 2.1 Kosten-Eintrag (`buildableCosts`)

```
FString  LevelPath   (im Testfall immer leer, also nur 4 Bytes Längenfeld = 0)
FString  ClassPath   z. B. "/Game/…/Desc_FicsiteMesh.Desc_FicsiteMesh_C"
int32    Quantity
```

Beispielbytes (erster Kosten-Eintrag, Offset 28 … 114, 87 Bytes):

```
00 00 00 00                       FString "" (Länge 0)
4B 00 00 00                       FString-Länge 75 (inkl. NUL)
2F 47 61 6D 65 … 5F 43 00         "/Game/FactoryGame/Resource/Parts/IronPlate/Desc_IronPlate.Desc_IronPlate_C" + NUL
8C 00 00 00                       Menge 140
```

19 Posten der Testdatei (Menge ist die **aggregate** Baumenge des Blueprints, keine geometrische
Einzelstücksumme – details [belts-and-costs.md](belts-and-costs.md)):

```
140 IronPlate   180 IronRod   548 Cement   120 HighSpeedWire     2 AluminumPlate
 40 Computer     42 ModularFrameHeavy  84 Motor  200 AluminumCasing  47 Cable
 38 IronPlateReinforced  169 Plastic  358 CopperSheet  142 QuartzCrystal
147 FicsiteMesh   8 SteelPlate  147 TimeCrystal   8 Rubber   2 CrystalOscillator
```

### 2.2 Rezept-Eintrag (`buildableRecipes`)

```
FString  LevelPath   (leer)
FString  ClassPath   z. B. "/Game/FactoryGame/Recipes/Buildings/Recipe_ConveyorBeltMk5.Recipe_ConveyorBeltMk5_C"
```

Gemessenes Beispiel: Offset 1778 … 1887 (110 Bytes), Längenfeld 0, dann 102, dann
`/Game/FactoryGame/Recipes/Buildings/Recipe_ConveyorAttachmentMerger.Recipe_ConveyorAttachmentMerger_C`.
Alle 26 Rezepte der Testdatei folgen diesem Muster `…/<Name>.<Name>_C`.

Die Liste ist eine Menge (Duplikate wären ungültig). Beim Stufenwechsel werden die
`ConveyorBeltMk*`/`ConveyorLiftMk*`-Pfade mitgeschrieben und zusammengeführt: aus
`Recipe_ConveyorBeltMk5` + `Recipe_ConveyorBeltMk6` (beide vorhanden) wird nach `+2` nur
`Recipe_ConveyorBeltMk6` → 25 Einträge statt 26, `recipe duplicates: 0`.

---

## 3. `FSaveObjectVersionData` (ab `saveVersion` 53)

223 Bytes bei der Testdatei (Offset 4421 bis 4643), danach folgen direkt die Chunks.

| Größe | Feld | Wert (Testdatei) |
|---|---|---|
| uint32 | `Version` | 0 |
| uint32 | `FPackageFileVersion.FileVersionUE4` | 522 |
| uint32 | `FPackageFileVersion.FileVersionUE5` | **1017** (bestimmt die Property-Grammatik) |
| uint32 | `LicenseeVersion` | 3 |
| uint16/16/16 | `FEngineVersion` Major/Minor/Patch | 5 / 6 / 1 |
| uint32 | `FEngineVersion.Changelist` | 2148006983 |
| FString | `FEngineVersion.Branch` (Längenfeld 29) | `++FactoryGame+rel-main-1.2.6` |
| int32 | `customVersionCount` | 8 |
| 8 × (uint64 + uint64 + uint32) | Custom-Versionen (GUID + Wert), je 20 Bytes | – |

Der Block wird als **Rohbyte-Fenster** behalten und unverändert wieder hingeschrieben
(`Blueprint.ObjectVersionData`) – eine Engine-Umnummerierung ist nicht Aufgabe dieses Tools.

---

## 4. Daten-Chunks

Pro Chunk (Offset relativ zum Chunk-Beginn), identisch zu `sbp_parse.py`:

| Offset | Feld | Wert |
|---|---|---|
| 0 | `packageFileTag` | `0x9E2A83C1` (Bytes `C1 83 2A 9E`) |
| 4 | `chunkHeaderVersion` | `0x22222222` |
| 8 | `maxUncompressedChunkContentSize` | `0x20000` (128 KiB) |
| 12 | reserviert | 0 |
| 16 | `compressionAlgorithm` (uint8) | 3 = **ZLIB** |
| 17 | `compressedSize` (uint64) | z. B. 8281 (Chunk 1) |
| 25 | `uncompressedSize` (uint64) | z. B. 131072 (Chunk 1) |
| 33 | `compressedSize` (erneut, muss gleich sein) | – |
| 41 | `uncompressedSize` (erneut, muss gleich sein) | – |
| 49 | ZLIB-Datenstrom (`78 9C …`) | – |

Die Doppelung der beiden Größen ist kein Fehler, so ist das Format: das Tool prüft
„Größenangaben widersprechen sich“ und bricht sonst ab.

Praktisch (gemessen, `T:\TEMP\opencode\probe40.ps1`):

```
Original 4x Mixer Mk6.sbp:   Kopf 4644 Bytes, Chunkgrößen (komprimiert) 8281 / 6365 / 5693 / 9276 / 9809 / 5256
                             unkomprimiert 131072 × 5 + 109559 = 764919 Bytes Body
                             Rechnung: 4644 + 6 × 49 + 44680 = 49618 = Dateilänge ✓
                             ZLIB-Magic der Spieldatei: 78 9C
Ausgabe  …[Mk6].sbp:         Kopf 4453 Bytes, komprimiert 7732 / 5829 / 5487 / 9028 / 9595 / 4877
                             Body unverändert 764919 Bytes, ZLIB-Magic 78 DA (höchste zlib-Stufe)
                             Rechnung: 4453 + 6 × 49 + 42548 = 47295 ✓
```

- Der Body wird in 128-KiB-Scheiben zerlegt; die letzte Scheibe ist kleiner (hier 109 559 Bytes).
- **Der Objektkopf (TOC) ist meist größer als ein Chunk und läuft über Chunks hinweg** (gemessen am
  Spielkorpus, `T:\TEMP\opencode\korpus-objekte.ps1`): `4x Manufaktor Mk6.sbp` 9 Chunks / Body
  1 092 686 B / TOC 256 972 B (Chunk 1-2), `(Neu) 4x Mixer Mk6.sbp` 9 Chunks / TOC 272 808 B
  (Chunk 1-3), `Giesserei x16 (Etage).sbp` 8 Chunks / TOC 266 516 B (Chunk 1-3). Ebenso laufen
  **einzelne Objekt-Blobs über Chunkgrenzen** (5-7 Blob je großem Blueprint, je über genau eine
  Grenze); ein Blob, das **selbst** über 128 KiB geht, kommt im Korpus nicht vor (größtes Blob
  4129 B, `Build_PipelineMK2_C` in `Raffinerie x4 Etage (neu).sbp`). Alle diese Fälle liegen unter den
  85 byte-identischen Rückbauten des Korpus-Durchlaufs ([testing.md](testing.md) §4.17).
- Kompression in Rust über `flate2` mit dem reinen Rust-Backend `zlib-rs`
  (`flate2 = { version = "1", default-features = false, features = ["zlib-rs"] }`), lesen und schreiben
  als ZLib-Stream. Ein reiner Deflate-Reader (`flate2::read::DeflateDecoder`) kann den
  `78 9C`-Header nicht.
- **Blueprint-Chunks: `Compression::best()`.** Das ist die Stufe, die der C#-Fassung
  (`CompressionLevel.SmallestSize`) **byte-genau** entspricht: `4x Mixer Mk6.sbp` → `+2` ergibt in beiden
  Programmen dieselbe Datei (47 295 B, SHA256 `9196CE92…65AF959`). Gemessen mit
  `crates\core\examples\compress-probe.rs` (Stufen 5/6/9 gegen die in der Datei steckenden Größen).
  Ohne das `zlib-rs`-Backend (Standard `miniz`) entstehen gleich lange, aber **anders kodierte** Ströme –
  dann schlagen die Byte-Vergleiche der Prüfsuiten fehl.
- **Warum das auch mit der Oberfläche im Workspace so bleibt.** Cargo einigt Merkmale über den ganzen
  Workspace, und `egui` zieht über `png` das Standard-Backend mit `miniz_oxide` in denselben Abhängigkeits-
  Graphen (`cargo tree -e features -p flate2`). `crates\core` verlangt weiterhin `zlib-rs`, und dieses
  Backend gewinnt: dasselbe `+2` auf `4x Mixer Mk6.sbp` ergab in einem Bau über alle Pakete und in einem
  Bau nur des CLI-Pakets dieselbe Datei – **47 295 B, SHA256 `9196CE92…65AF959`**
  (`T:\TEMP\opencode\flate2-vergleich\`). Anders wird nur die Binary-Größe (1 345 024 B statt
  1 329 664 B; Stand mit `--report`: 1 353 728 B statt 1 337 344 B; Stand nach der
  Kulturvergleich-Messung §4.18: 1 355 264 B statt 1 339 392 B), siehe
  [testing.md](testing.md) §4.10.
- Die Ausgabe ist damit kleiner als das Spieloriginal (`78 DA` statt `78 9C`) – der **Body bleibt
  unverändert**.

### 4.1 Letzte Ausnahme: der Endblock des letzten Chunks

Byte-genaue Kompression gilt für alle Chunks bis auf den letzten: beim **abschließenden
Deflate-Block** wählen `zlib-rs` und .NETs `ZLibStream` manchmal eine andere (gleichwertige) Kodierung.
Im Korpus-Durchlauf über 146 echte Blueprints betrifft das **2 von 87** geschriebenen Dateien
([testing.md](testing.md) §4.17 e):

| Datei | Chunks | letzter Chunk (C# / Rust) | abweichende Bytebereiche | Adler-32 am Ende |
|---|---|---|---|---|
| `Giesserei x16 (Etage) [Mk4].sbp` | 8 | 2696 B / **2697 B** (entpackt 105 668 B) | 35 292, 35 308, 38 013-38 014, 38 016-38 019 | beidseits `5D 17 E9 81` |
| `Schmelze x8 Etage (neu) [Mk4].sbp` | 6 | 3501 B / 3501 B (entpackt 130 993 B) | 34 579-34 582 (`AE 87 F4 7F` / `EA 8B FF 03`) | beidseits gleich |

Was gleich bleibt: alle Chunk-Header (Signatur, Kopfversion, `maxUncompressedChunkContentSize`, Algo 3),
alle komprimierten und entpackten Größen der übrigen Chunks, und der **dekomprimierte Body**
(SHA-256 identisch). Was jede Datei für sich konsistent macht: die im Chunk-Header deklarierten Größen
passen zur jeweiligen Dateilänge, und jedes Werkzeug liest die Datei des anderen fehlerfrei und
meldet dieselbe `info`-Ausgabe (87/87 Paare). Zweitfassungen (`+1` auf der Fremd-Ausgabe) zeigen
dieselben zwei Dateien – die Abweichung ist also beständig, kein Ausrutscher. Für `.sav`-Behälter
gilt dasselbe Bild dort noch häufiger ([testing.md](testing.md) §4.8, §8).

---

## 5. Body: Objekt-Verzeichnis (TOC) und Objekt-Blobs

Nachschlagewerk für diese Anordnung: GreyHak `sav_parse.py` (`parseString` Zeile 110,
`parseSaveObjectVersionData` Zeile 262, `parseProperties` Zeile 992) – die Blob-Anordnung ist
zusätzlich mit dem eigenen Probelauf gegen die Testdatei bestätigt (803/803 Blobs).

Der Body beginnt mit drei Größenangaben, danach die Objekt-Header, danach die Objektdaten:

| Offset | Feld | Wert (Testdatei) |
|---|---|---|
| 0 | `fullSize` (= Body-Länge − 4) | 764915 |
| 4 | `objectHeadersSize` | 197910 |
| 8 | `objectCount` (Anzahl TOC-Einträge) | 803 |
| 8 … 197917 | TOC-Bereich: `objectCount` + TOC-Einträge = **197910 Bytes** | 355 Aktoren + 448 Komponenten |
| 197918 | `allObjectsSize` | 566997 |
| 197922 | `objectCount` (erneut, muss 803 sein) | 803 |
| 197926 … 764918 | Blob-Paare: int32 Größe + Blob | 803 Blobs |

Auflösungsprobe (vom Prüfskript gemessen): `8 + objectHeadersSize = 197918` ✓ (der
TOC-Bereich **schließt das Feld `objectCount` mit ein**), `197922 + allObjectsSize = 764919` =
Body-Länge ✓, Blob-Walk endet byte-genau am Body-Ende ✓.

`allObjectsSize` **schließt das Feld `objectCount` mit ein** (566997 = 4 + Blob-Paare). Wer das
nicht beachtet, läuft 4 Bytes zu früh.

### 5.1 TOC-Eintrag

Gemeinsamer Anfang:

```
uint32   isActor        1 = Aktor, 0 = Komponente
FString  ClassPath      z. B. "/Script/FactoryGame.Build_ConveyorBeltMk6_C"
FString  OuterPath      z. B. "Persistent_Level:PersistentLevel"
FString  InstanceName   z. B. "Persistent_Level:PersistentLevel.Build_ConveyorBeltMk6_C_2144359509"
uint32   ObjectFlags    – nur bei aktuellen Blueprints (SaveVersion 52/60)
```

- Aktor danach: `uint32 NeedTransform`, `float[4] Rotation`, `float[3] Position`, `float[3] Scale`,
  `uint32 WasPlacedInLevel`.
- Komponente danach: `FString ParentActor`.

**Zwei Layouts (gemessen am Korpus, `ObjectHeaderLayout` in `crates\core\src\blueprint.rs`):** aktuelle
Dateien führen nach `InstanceName` das `uint32 ObjectFlags`-Feld; ältere Blueprints
(u. a. SaveVersion 46, erkannt an `(Neu)`-Beständen aus früheren Spielversionen) lassen es weg.
Der Tool versucht erst das Layout *mit* flags und fällt auf *ohne* zurück; entschieden wird
nicht nach Rateglück, sondern validiert: die Header-Kette muss byte-genau bei
`8 + objectHeadersSize` enden. Passende Treffer im Korpus: alle 207 Test-Blueprints, davon
mehrere SaveVersion 46 (Korpus: 207 Dateien aus den Spielordnern *`<SPIELSTANDNAME 2>`* und *`<SPIELSTANDNAME>`*,
156 verschiedene; Belege in [testing.md](testing.md)).

Rotation/Position/Scale sind **hier** (TOC) – nicht im Blob. Der Tool schreibt sie nie um, benutzt
sie aber für nichts außer der Statistik.

### 5.2 Objekt-Blob (Aktor)

```
ObjectReference Parent            (2 FStrings: Level + Pfad, z. B. Bau-Subsystem/Blueprint-Fabrik)
int32           Komponentenanzahl
ObjectReference × n               (Komponenten dieses Aktors)
uint8           serializationControl   (nur bei UE5Version ≥ 1011, Wert 0)
Properties …  bis Name "None"
uint32 0                           (Properties-Abschluss)
Schwanz: uint32 0                 (Bänder, Aufzüge, Maschinen …)
         bzw. 2 ObjectReferences   (Stromleitungen: Mast-Ankerpunkte)
```

### 5.3 Objekt-Blob (Komponente)

```
uint8  serializationControl (0)
Properties … bis "None"
uint32 0
uint32 0
```

**Wichtig:** Blueprints haben **keinen** `objectGameVersion`-Vorspann pro Blob – den gibt es nur in
`.sav`-Dateien. Wer den erwartet, liest ab Objekt 0 alles um einige Bytes verschoben.

### 5.4 Property-Grammatik (UE5Version ≥ 1012: Property-Header-Modus)

```
FString  Name          "None" = Ende der Liste
FString  Type          IntProperty, StructProperty, ArrayProperty, …
uint32   headerTypeA   0 = kein Header, 1 = Typname (+Paketname), 2 = Enum-/Map-Form
int32    propertySize  Größe des Wertblocks in Bytes
uint8    hasPropertyGuid   (bei den meisten Werttypen, Wert 0)
… Wert …
```

`headerTypeA = 1`: bei `ArrayProperty` folgt der InnerType (und je nach Kennzahl ein
Enum-/Struct-Typname + Paketname), bei `ByteProperty`/`SetProperty`/`StructProperty` der
Enum-/Set-/Struct-Name + Paketname.
`headerTypeA = 2`: `EnumProperty` (Enumname + Paketname + `ByteProperty` + Flags 0) oder
`MapProperty` (Key-Typ + Value-Typ, jeweils optional mit Paketname).

Jede gelesene Property wird gegen `propertySize` geprüft (`gelesene Bytes == deklarierte Größe`);
unverstandene Typen werden über `propertySize` übersprungen, damit der Blob trotzdem sauber endet.
Der alte Modus (`propertyIndex` statt Header, UE5Version < 1012) ist mit portiert, wird von
aktuellen Blueprints aber nicht verwendet.

**Ergebnis der Vollständigkeitsprüfung:** `Blob-Prüfung: 803/803 Objekte byte-genau gelesen`
(`sbpupdowngrade info --validate`, Protokoll in [testing.md](testing.md)).

Für Bänder, Aufzüge und Rohre relevante Properties (aus `--dump`):

| Objekt | Property | Inhalt |
|---|---|---|
| `Build_ConveyorBeltMk*` | `mSplineData` (`ArrayProperty`\<`SplinePointData`\>) | Locator + Tangenten in cm → **Länge** des Bandes |
| `Build_ConveyorBeltMk*` | `mCachedLength` | vom Spiel gespeicherte Bogenlänge (cm) – erste Quelle des Tools |
| `Build_ConveyorBeltMk*` | `mConnections` | Verbindung zu anderen Bauteilen (unverändert) |
| `Build_ConveyorLiftMk*` | `mTopTransform` (`StructProperty`\<`Transform`\>) | Aufzug-Ende → **Höhe** = Translation Z |
| `Build_Pipeline*` | `mSplineData` | Locator + Tangenten in cm → **Bogenlänge** des Rohres (Abschnitt 3 in [belts-and-costs.md](belts-and-costs.md)) |
| `Build_Pipeline*` | `mBuiltWithRecipe` (`ObjectProperty`) | Rezept des Bauteils – enthält `Recipe_Pipeline…` bzw. `Recipe_PipelinePump…` |
| `Build_PipelinePump*` | `mPowerInfo` (`StructProperty`\<`FGPumpPowerInfo`\>) | Förderhöhe/Leistung; **unterschiedliche Blockgröße** je Mark (Mk2 103 B, Mk1 100 B) |
| alle | `mBuildable`/`mBuildEffect` u. a. | Rezept-/Effekt-Referenzen, enthalten den Stufen-Namen |

Der Stufenname steckt also an **zwei** Stellen im Body: im Klassennamen des TOC-Eintrags und in den
FString-Werten (`Recipe_…`, `Desc_…`, `Build_…`) innerhalb der Blobs. Bei Bändern und Aufzügen ist
die Stufennummer ein einzelnes Zeichen – der Tausch ist byte-neutral. Bei Rohren wechselt dagegen
die **Klasse selbst** (`Build_PipelineMK2` → `Build_Pipeline`), und das ist nicht byte-neutral:
siehe Abschnitt 7.1.

---

## 6. `.sbpcfg` (Sidecar: Name, Icon, Beschreibung)

205 Bytes, Version 6. Layout aus GreyHak `sbp_parse.py::parseBlueprintConfig` (Zeile 286) übernommen
und an `4x Mixer Mk6.sbpcfg` Feld für Feld nachgemessen:

| Offset | Feld | Typ | Wert |
|---|---|---|---|
| 0 | `version` | uint32 | 6 |
| 4 | `description` Längenfeld | int32 | **−52** (negativ = UTF-16, 52 Zeichen inkl. NUL → 104 Bytes) |
| 8 … 111 | `description` | UTF-16 | `4x Mixer␍␊Förderbank Mk6␍␊Pipeline Mk2␍␊Stackable␍␊` |
| 112 | `iconID` | uint32 | 105 |
| 116 … 131 | `iconColor` | 4 × float | 1, 1, 1, 1 |
| 132 | `referencedIconLibrary` Längenfeld | int32 | 48 (ANSI) |
| 136 … 183 | `referencedIconLibrary` | ANSI | `/Game/FactoryGame/-Shared/Blueprint/IconLibrary` |
| 184 | `iconLibraryType` Längenfeld | int32 | 12 |
| 188 … 199 | `iconLibraryType` | ANSI | `IconLibrary` |
| 200 | `serviceProvider` | uint8 | 6 |
| 201 … 204 | `playerInfoTableIndex` | uint32 | 1 |
| 205 | = Dateilänge | – | 205 ✓ |

Der Tool liest die Datei **nicht** strukturiert, sondern kopiert sie byte-genau unter dem neuen
Namen (`… [Mk6].sbpcfg`). Bewusste Grenze: Name/Beschreibung des Blueprints im Spiel bleiben
unverändert, auch wenn der Dateiname die neue Stufe zeigt.

### 6.1 Drei Fassungen im Spielordner: 3, 4 und 6 (gemessen 2026-12-12)

Die Feldertabelle oben gilt für Fassung 6. Im Spielordner liegen die Sidecars in **drei Fassungen**
nebeneinander – ausgemessen an 778 `.sbpcfg`-Dateien aus vier Blueprint-Ordnern
(`blueprints\<SPIELSTAND>`, `<SPIELSTAND 2>`, `<SPIELSTAND 3>`, `<SPIELSTAND 4>`;
Auswertung `T:\TEMP\opencode\yx\sbpcfg-auswertung.ps1`, Protokoll `sbpcfg-auswertung.log`):

| Fassung | Dateien | Größen | Schwanz nach `iconLibraryType` |
|---|---|---|---|
| 3 | 181 | 96 … 214 B | keiner – die Datei endet nach `iconLibraryType` |
| 4 | 139 | 50 … 254 B | int32-Schalter; bei `1` folgen drei FString-Felder: Kennung (18 Zeichen + NUL, Längefeld 19), Spielername (`<SPIELERNAME>`, 112 × und 15 ×, zwei Namen), Plattform (`STEAM`, 127 ×); bei `0` endet die Datei nach dem Schalter |
| 6 | 458 | 101 … 273 B | fünf weitere Bytes, fünf gemessene Muster (Tabelle unten) |

Alle 778 Dateien lassen sich mit diesem Layout **restlos** lesen (kein Restbyte). Die Felder davor
sind in allen drei Fassungen gleich: `version`, `description`, `iconID`, `iconColor` (4 Float),
`referencedIconLibrary`, `iconLibraryType`.

| Schwanz (5 Bytes, Fassung 6) | Dateien | Lesart |
|---|---|---|
| `06 01 00 00 00` | 141 | `serviceProvider` 6, `playerInfoTableIndex` 1 (Fall der Feldtabelle oben) |
| `06 00 00 00 00` | 119 | `serviceProvider` 6, Index 0 |
| `00 00 00 00 00` | 93 | beides 0 |
| `00 ff ff ff ff` | 8 | 0, Index −1 |
| `01 00 00 00 13` | 97 | trägt die ersten fünf Bytes des Fassung-4-Spielersblocks (Schalter `1`, dann das Niederbyte der Kennungslänge 19) – eine Fassung-4-Datei desselben Bauplans hängt genau diese Felder mit 46 Bytes mehr vollständig an (`…3x5 Förderbandblock unten.sbpcfg`: 153 B als Fassung 6, 199 B als Fassung 4). Was das Spiel damit tut, ist nicht belegt |

Zwei weitere Messungen an demselben Korpus:

- **Die Fassung folgt dem Schreibzeitpunkt, nicht dem Bauplan.** Die Datei-Zeitstempel der vier Ordner
  sortieren sich exakt nach Fassung: Fassung 3 am 24.10.2024 … 28.06.2025, Fassung 4 am 24.06.2025 …
  02.07.2025, Fassung 6 am 28.10.2026 … 11.12.2026. Derselbe Bauplan (`1 auf 2 Wege.sbpcfg`) ist im
  älteren Ordner 96 B (Fassung 3) und im neueren 101 B (Fassung 6) – Unterschied exakt die fünf
  Schwanzbytes.
- **Gruppen- oder Kategorietext steckt in keiner dieser Dateien.** Von 778 Dateien haben 631 eine leere
  und 147 eine gefüllte Beschreibung; in keiner Beschreibung kommt ein Gruppen-, Kategorie- oder
  „Unbestimmt“-Text vor (Suchmuster `group|kategori|category|Unbestimmt`, 0 Treffer). Die vier Treffer
  einer früheren rohen Byte-Suche (`Gleise 2. Stock`, `Up/Down Gleise`) sind Beschreibungstexte der
  Baupläne, keine Gruppennamen. Damit bleibt die Gruppierung, wie in
  [blueprint-groups.md](blueprint-groups.md) beschrieben, **allein in der Spielstand-Datei**.
- 319 Dateinamen kommen in mehr als einem Ordner vor, 133 davon sind über alle Ordner hinweg
  **bytegleich** – der Sidecar wird je Spielstandsordner geschrieben, nicht global.

Für den Tool folgt daraus: er liest die Sidecars nicht strukturiert, sondern kopiert sie unverändert
(vergl. den Absatz über `… [Mk6].sbpcfg` weiter oben), und genau deshalb sind Fassung 3, 4 und 6 für
ihn gleichartig – auch die fünf Schwanzbytes der Fassung 6 bleiben erhalten. Nachgemessen im CLI-Test:
`4x Mixer Mk6.sbpcfg` 205 Bytes eingehend, `custom.sbpcfg` 205 Bytes ausgehend.

---

## 7. FString-Regeln (überall in Kopf und Body)

- `int32 Länge`, **inklusive** abschließendem `NUL`.
- Länge `> 0`: ANSI/Latin-1, `Länge − 1` sichtbare Zeichen.
- Länge `< 0`: UTF-16LE, `|Länge|` Zeichen, `|Länge| × 2` Bytes.
- Länge `0`: kein Datenblock (leerer String, nur das 4-Byte-Längenfeld).
- Im Kopf werden Strings als **Rohbytes** (`RawString.Raw` = Längenfeld + Daten) gehalten. Deshalb
  bleibt ein unveränderter Kosten-/Rezept-String byte-identisch, auch nach dem Umschreiben anderer
  Einträge.

### 7.1 Längenkorrektur bei Rohr-Umbenennung (nicht byte-neutral)

Bänder und Aufzüge tauschen nur eine Ziffer (`Mk2` → `Mk4`): jeder String bleibt gleich lang.
Rohre und Pumpen wechseln dagegen die **Klasse** (`Build_PipelineMK2` → `Build_Pipeline`,
Ordner `PipelineMk2` → `Pipeline`), und dabei ändern Stringlängen, Blob-Größen und TOC-Offsets.
Der Tool behandelt die Umbenennung als durchdachten FString-Eingriff (`crates\core\src\pipe_editor.rs`,
Funktion `rename`):

1. **Umbenennungstabelle** je Familie und Richtung (`pipes::rename_table`): Klassenname vor
   dem Punkt, `_C`-Objektform nach dem Punkt, Rezeptname; Ordner-Tausch nur dort, wo der Ordner
   direkt von der Klasse derselben Familie gefolgt wird – sonst würde der markunabhängige
   Flussanzeigen-Pfad `/Pipeline/FlowIndicator/…` mit erwischt.
2. Angewendet auf **alle** Fundstellen: TOC-Köpfe (ClassPath, OuterPath, InstanceName), alle
   FString-/ObjectProperty-Werte in den Blobs (`mBuildable`, `mBuiltWithRecipe`, `mConnections` …)
   und die Kosten-/Rezeptlisten im Dateikopf. Der Instanzname wird mit umbenannt
   (`…PipelineMK2_C_2144359552` → `…Pipeline_C_2144359552`) – und weil andere Objekte diesen Namen
   in ihren `mConnections`-Referenzen tragen, müssen **auch die Referenzen** mit wandern, sonst
   hängen die Verbindungen ins Leere.
3. **Größen-Fortschreibung** je Fundstelle: deklarierte `propertySize` der umgebenden Property,
   `BlobSize` des Objekt-Blobs, `BodyFullSize` (Offset 0). Strings im TOC-Bereich verschieben
   zusätzlich `ObjectHeadersSize`, Strings im Blob-Bereich zusätzlich `allObjectsSize` – die
   Größenfelder decken genau ihren eigenen Bereich (Auflösungsprobe in Abschnitt 5), das eine ohne
   das andere zu ändern, würde die Datei unlesbar machen.
4. **Abdeckungprüfung**: jede geplante Umbenennung muss mindestens einmal treffen; Widersprüche
   an einer Fundstelle (derselbe String soll A→B und A→C werden) werden gewarnt. Danach gilt die
   normale Nachkontrolle: Body neu gechunkt, Datei neu geparst, `--validate` gegenlesend.

Beleglauf `−1` auf `4x Mixer Mk6.sbp` (76 Rohre + 2 Pumpen Mk2 → Mk1): Body
764 919 → 761 622 Bytes (−3 297), Objektkopf 197 910 → 196 014 Bytes (−1 896); der Rundlauf
`−1` und danach `+1` liefert wieder die **byte-identische** Ausgangsdatei
(`tools\roundtrip-test.ps1`, Protokoll in [testing.md](testing.md)).

---

## 8. Wie der Tool schreibt (und warum das gefahrlos geht)

1. Datei lesen → Kopf parsen → Chunks entpacken → Body als ein Bytefeld.
2. **Ein** Durchlauf über den Body: Treffer `ConveyorBeltMkN` / `ConveyorLiftMkN` (ANSI und UTF-16)
   → die Ziffer an der errechneten Stelle austauschen. Alle Mk-Token haben dieselbe Länge, daher
   ändern sich **keine Stringlängen, keine Blob-Größen, keine TOC-Offsets**.
3. Einzelner Durchlauf (kein Ersetzen in mehreren Runden) verhindert Nachziehen: `Mk4 --+2--> Mk6`
   wird nicht nochmal gesehen, `Mk6 ---2--> Mk4` nicht zurück auf Mk6 gehoben.
4. Rohr-Pass (Standard an, mit `--no-pipes` aus): Klassen-Umbenennung mit Längenkorrektur nach
   Abschnitt 7.1, danach Body neu aufbauen und neu einlesen – alle weiteren Schritte arbeiten auf
   der korrigierten Fassung.
5. Kopf: Kosten- und Rezeptlisten gezielt ändern (Bänder, Aufzüge, Rohre, Pumpen), Rest als
   Rohbytes weiterschreiben.
6. Body wieder in 128-KiB-Scheiben zerlegen, je Scheibe ZLIB, Chunk-Header neu schreiben.
   Dass Objekte und der Objektkopf dabei über Chunkgrenzen laufen, ist am Korpus belegt (Abschnitt 4);
   die Chunk-Neuschrift ist in 85 von 87 Korpusdateien byte-genau wie die C#-Fassung, nur der
   Deflate-Endblock des letzten Chunks kann abweichen (Abschnitt 4.1).
7. Optional `--validate`: alle Blobs gegenlesen und die geschriebene Datei erneut laden.

Was dabei **nicht** passiert: kein Neuserialisieren von Properties, keine Umrechnung von
Koordinaten, keine Änderung der Spline-Punkte (Band- und Rohr-Längen bleiben exakt erhalten),
keine Anpassung von Property-Werten, deren Inhalt von der Mark abhängt (z. B. `mPowerInfo` einer
Pumpe behält die gespeicherten Werte – das Spiel setzt die Werte beim Bauen aus der Klasse).

---

## 9. Belegskripte

| Skript | Womit belegt |
|---|---|
| `tools\sbp-inspect.ps1` | eigener, unabhängiger Parser (PowerShell): alle Tabellen und Größenangaben dieses Abschnitts |
| `tools\sbp-diff-body.ps1` | Body-Diff Original ↔ Ergebnis, klassifiziert die Abweichungen |
| `T:\TEMP\opencode\probe37.ps1` | Kopf-Offsets inkl. `SaveObjectVersionData` 4421…4643 (223 Bytes) |
| `T:\TEMP\opencode\probe39.ps1` | `.sbpcfg`-Feldliste (Tabelle in Abschnitt 6) |

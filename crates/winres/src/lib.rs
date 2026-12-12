//! Bauhelfer für die Windows-Programmdateien: schreibt eine `.res`-Datei mit
//! Dateiicon (`RT_ICON` und `RT_GROUP_ICON`), Versionsblock (`RT_VERSION`) und
//! Ablaufplan (`RT_MANIFEST`).
//!
//! Der Weg ist bewusst ohne Fremdwerkzeug: `rc.exe`, `windres` oder ein Crate, das einen
//! Ressourcen-Compiler sucht, wären hier ein zusätzlicher Bauzwang (und der Build wäre an
//! eine Windows-SDK-Version gekettet). Der Kopf einer `.res`-Datei und die Einträge dahinter
//! sind feste, kleine Bytefolgen – die werden direkt geschrieben und in den Einzelprüfungen
//! wieder zurückgelesen.
//!
//! Layout einer `.res`-Datei (Fassung, die `rc.exe` schreibt, ohne Wörterbuch):
//! - 32 Byte Kopf: Null, Kopfgröße 32, dann zwei Wörter `0xFFFF` (bedeutet: kein Typ- und kein
//!   Namenswörterbuch, alle Typen und Namen stehen als Zahlen in den Einträgen), dann zwölf Null-Byte.
//! - Danach Einträge, je 32 Byte Kopf und die Daten, aufgefüllt auf eine durch vier teilbare Position:
//!   Datenlänge, Kopfgröße (32), Typ, Name, Versionsangabe, Füllwort, Speicher-Merkmale, zwei Reservierungen.
//! - Typ und Name tragen die Zahl im oberen Wort und `0xFFFF` im unteren: Typ 3 wird `0x0003FFFF`.
//! - Typzahlen aufsteigend: 3 (`RT_ICON`), 14 (`RT_GROUP_ICON`), 16 (`RT_VERSION`), 24 (`RT_MANIFEST`).
//!
//! Die Bytefolge ist an einer Ausgabedatei von `rc.exe` (Windows SDK 10.0.26100) abgelesen und in
//! `crates\winres\examples\res-vergleich.rs` gegen dieselbe Ausgabedatei geprüft: bei gleichem
//! Icon, gleichen VersionsTexten und gleichem Ablaufplan sind beide Dateien bytegleich
//! (41.124 Byte, zehn Einträge). Der eigene Schreiber ist trotzdem nötig, weil `rc.exe` nicht auf
//! jedem BauRechner liegt und der Build sonst an eine SDK-Version hinge.
//!
//! Der Versionsblock ist die `VS_VERSIONINFO`-Kette aus Windows: Kopf mit
//! `VS_FIXEDFILEINFO` (52 Byte, Signatur `0xFEEF04BD`), darunter `StringFileInfo` mit
//! einer Tabelle je Sprache (`040704b0` deutsch, `040904b0` englisch) und `VarFileInfo`
//! mit dem Zweig `Translation`. Die Länge im Knotenkopf zählt die Auffüllung auf vier Byte *vor*
//! dem folgenden Teil (Wert oder Kind), nie die hinter dem letzten Element; Textwerte zählen
//! Zeichen inklusive Abschlussnull (`Comments`: 45 Zeichen, 90 Byte), binäre Werte zählen Byte.

use std::fmt;
use std::path::Path;

pub const RT_ICON: u32 = 3;
pub const RT_GROUP_ICON: u32 = 14;
pub const RT_VERSION: u32 = 16;
pub const RT_MANIFEST: u32 = 24;

const RES_KOPF: [u32; 8] = [0x0000_0000, 0x0000_0020, 0x0000_FFFF, 0x0000_FFFF, 0, 0, 0, 0];
const EINKOPF_GROESSE: u32 = 32;
const FIX_LAENGE: usize = 52;
const FIX_SIGNATUR: u32 = 0xFEEF_04BD;
const SPRACHE_DE: u16 = 0x0407;
const SPRACHE_EN: u16 = 0x0409;
const ZEICHENSAZ_UNICODE: u16 = 1200;

/// Zahl in Typ- oder Namensfeld: das obere Wort trägt die Nummer, das untere `0xFFFF`
/// sagt, dass keine Zeichenkette folgt (so schreibt es `rc.exe`).
fn kennung(zahl: u32) -> u32 {
    (zahl << 16) | 0xFFFF
}

/// Das Merkmalswort eines Eintrags, gemessen an einer Ausgabedatei von `rc.exe`
/// (Windows SDK 10.0.26100): Icon `0x04091010`, Icon-Gruppe `0x04091030`,
/// Versionsblock und Ablaufplan `0x04090030`.
fn merkmale(typ: u32) -> u32 {
    match typ {
        RT_ICON => 0x0409_1010,
        RT_GROUP_ICON => 0x0409_1030,
        _ => 0x0409_0030,
    }
}

/// Ablaufplan der Programmdatei: normale Rechte (kein Nachfragen als Administrator),
/// Windows 10/11 als unterstütztes System, lange Pfade ausdrücklich erlaubt.
/// Kein `dpiAware`-Eintrag – die Oberfläche soll sich genauso verhalten wie ohne Plan
/// (unskaliert, gemessen in `tools\gui-test-rs.ps1`).
pub const ABLAUFPLAN: &str = concat!(
    "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n",
    "<assembly xmlns=\"urn:schemas-microsoft-com:asm.v1\" manifestVersion=\"1.0\">\n",
    "  <trustInfo xmlns=\"urn:schemas-microsoft-com:asm.v3\">\n",
    "    <security>\n",
    "      <requestedPrivileges>\n",
    "        <requestedExecutionLevel level=\"asInvoker\" uiAccess=\"false\" />\n",
    "      </requestedPrivileges>\n",
    "    </security>\n",
    "  </trustInfo>\n",
    "  <compatibility xmlns=\"urn:schemas-microsoft-com:compatibility.v1\">\n",
    "    <application>\n",
    "      <supportedOS Id=\"{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}\" />\n",
    "    </application>\n",
    "  </compatibility>\n",
    "  <application xmlns=\"urn:schemas-microsoft-com:asm.v3\">\n",
    "    <windowsSettings>\n",
    "      <longPathAware xmlns=\"http://schemas.microsoft.com/SMI/2016/WindowsSettings\">true</longPathAware>\n",
    "    </windowsSettings>\n",
    "  </application>\n",
    "</assembly>\n",
);

/// Fehler des Bauhelfers. Meldungen stehen deutsch, mit englischer Ursache daneben,
/// weil sie im Baubericht auftauchen.
#[derive(Debug, Clone)]
pub struct WinResError {
    pub message: String,
}

impl WinResError {
    fn new(message: String) -> Self {
        Self { message }
    }
}

impl fmt::Display for WinResError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.message)
    }
}

/// Ein Bild aus einer `.ico`-Datei, unverändert übernommen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IconImage {
    pub width: u8,
    pub height: u8,
    pub color_count: u8,
    pub reserved: u8,
    pub planes: u16,
    pub bit_count: u16,
    pub data: Vec<u8>,
}

impl IconImage {
    /// Kantenlänge zum Prüfen: in `.ico`-Dateien steht 0 für 256 Pixel.
    pub fn side(&self) -> u32 {
        let zur_laenge = |wert: u8| if wert == 0 { 256 } else { wert as u32 };
        zur_laenge(self.width)
    }
}

/// Angaben für den Versionsblock. Zahlen vierfach (Haupt.Neben.Stuf.Build),
/// Texte deutsch und englisch.
#[derive(Debug, Clone)]
pub struct VersionInfo {
    pub major: u16,
    pub minor: u16,
    pub patch: u16,
    pub build: u16,
    pub original_filename: String,
    pub internal_name: String,
    pub description_de: String,
    pub description_en: String,
    pub comments_de: String,
    pub comments_en: String,
    pub product_name: String,
    pub company: String,
    pub copyright: String,
}

impl VersionInfo {
    pub fn file_version(&self) -> String {
        format!(
            "{}.{}.{}.{}",
            self.major, self.minor, self.patch, self.build
        )
    }
}

/// Liest die Bilder einer `.ico`-Datei.
pub fn icon_bilder(ico: &[u8]) -> Result<Vec<IconImage>, WinResError> {
    if ico.len() < 6 {
        return Err(WinResError::new(
            ".ico-Datei ist zu kurz für einen Kopf. / Cause: .ico file is too short for a header."
                .to_string(),
        ));
    }
    if u16_le(ico, 0) != 0 || u16_le(ico, 2) != 1 {
        return Err(WinResError::new(
            ".ico-Datei ist keine Icon-Datei (reserviert 0, Typ 1 erwartet). / Cause: not an icon file (expected reserved 0, type 1).".to_string(),
        ));
    }
    let anzahl = u16_le(ico, 4) as usize;
    if anzahl == 0 || anzahl > 32 {
        return Err(WinResError::new(format!(
            ".ico-Datei meldet {anzahl} Bilder (1 bis 32 erwartet). / Cause: .ico file reports {anzahl} images, expected 1..=32."
        )));
    }

    let mut out = Vec::with_capacity(anzahl);
    for lauf in 0..anzahl {
        let eintrag = 6 + 16 * lauf;
        if eintrag + 16 > ico.len() {
            return Err(WinResError::new(format!(
                "Bildeintrag {lauf} liegt außerhalb der Datei. / Cause: image entry {lauf} is outside the file."
            )));
        }
        let weite = u32_le(ico, eintrag + 8) as usize;
        let ablage = u32_le(ico, eintrag + 12) as usize;
        if weite == 0 || ablage + weite > ico.len() {
            return Err(WinResError::new(format!(
                "Bildeintrag {lauf}: {weite} Byte bei Position {ablage} passen nicht in die Datei. / Cause: image entry {lauf} ({weite} bytes at {ablage}) does not fit the file."
            )));
        }
        out.push(IconImage {
            width: ico[eintrag],
            height: ico[eintrag + 1],
            color_count: ico[eintrag + 2],
            reserved: ico[eintrag + 3],
            planes: u16_le(ico, eintrag + 4),
            bit_count: u16_le(ico, eintrag + 6),
            data: ico[ablage..ablage + weite].to_vec(),
        });
    }
    Ok(out)
}

/// Eine PNG-kodierte Icon-Datei (ab Windows Vista) beginnt mit dieser Signatur.
pub fn ist_png(data: &[u8]) -> bool {
    data.starts_with(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A])
}

/// Die fertigen `.res`-Bytes: Icon-Bilder, Icon-Gruppe, Versionsblock, Ablaufplan.
pub fn res_bytes(
    ico: &[u8],
    version: &VersionInfo,
    ablaufplan: Option<&str>,
) -> Result<Vec<u8>, WinResError> {
    let bilder = icon_bilder(ico)?;
    let mut out: Vec<u8> = Vec::new();
    for wert in RES_KOPF {
        out.extend(wert.to_le_bytes());
    }

    // 3 (RT_ICON): jedes Bild einzeln, Name ist die laufende Nummer ab 1.
    for (lauf, bild) in bilder.iter().enumerate() {
        lege_eintrag(&mut out, RT_ICON, (lauf + 1) as u32, &bild.data);
    }

    // 14 (RT_GROUP_ICON): Verzeichnis der Bilder, verweist auf die Nummern oben.
    let mut gruppe: Vec<u8> = Vec::new();
    gruppe.extend([0u16, 1u16, bilder.len() as u16].iter().copied().flat_map(u16::to_le_bytes));
    for (lauf, bild) in bilder.iter().enumerate() {
        gruppe.push(bild.width);
        gruppe.push(bild.height);
        gruppe.push(bild.color_count);
        gruppe.push(bild.reserved);
        gruppe.extend(bild.planes.to_le_bytes());
        gruppe.extend(bild.bit_count.to_le_bytes());
        gruppe.extend((bild.data.len() as u32).to_le_bytes());
        gruppe.extend(((lauf + 1) as u16).to_le_bytes());
    }
    lege_eintrag(&mut out, RT_GROUP_ICON, 1, &gruppe);

    // 16 (RT_VERSION): Versionsblock unter dem Namen 1.
    lege_eintrag(&mut out, RT_VERSION, 1, &version_bytes(version));

    // 24 (RT_MANIFEST): XML genau so, wie er ist – ohne Abschlussnull.
    if let Some(plan) = ablaufplan {
        lege_eintrag(&mut out, RT_MANIFEST, 1, plan.as_bytes());
    }
    Ok(out)
}

/// Schreibt die `.res`-Datei und gibt ihre Größe in Byte zurück.
pub fn write_res_datei(
    pfad: &Path,
    ico: &[u8],
    version: &VersionInfo,
    ablaufplan: Option<&str>,
) -> Result<usize, WinResError> {
    let bytes = res_bytes(ico, version, ablaufplan)?;
    std::fs::write(pfad, &bytes).map_err(|e| {
        WinResError::new(format!(
            "{} konnte nicht geschrieben werden. Ursache: {e}",
            pfad.display()
        ))
    })?;
    Ok(bytes.len())
}

fn lege_eintrag(out: &mut Vec<u8>, typ: u32, name: u32, daten: &[u8]) {
    out.extend((daten.len() as u32).to_le_bytes());
    out.extend(EINKOPF_GROESSE.to_le_bytes());
    out.extend(kennung(typ).to_le_bytes());
    out.extend(kennung(name).to_le_bytes());
    out.extend(0u32.to_le_bytes()); // Versionsangabe: keine versionierten Angaben
    out.extend(merkmale(typ).to_le_bytes()); // Merkmalswort, wie `rc.exe` es schreibt
    out.extend(0u16.to_le_bytes()); // Speicher-Merkmale
    out.extend(0u16.to_le_bytes()); // Reservierung 1
    out.extend(0u32.to_le_bytes()); // Reservierung 2
    out.extend(daten);
    auf_vier(out);
}

// ---------------------------------------------------------------------------
// Versionsblock
// ---------------------------------------------------------------------------

/// Ein Knoten des Versionsblocks, zurückgelesen aus den geschriebenen Bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VersionKnoten {
    pub schluessel: String,
    pub wert_lenge: u16,
    pub wert_typ: u16,
    pub wert: Vec<u8>,
    pub laenge: u16,
    pub kinder: Vec<VersionKnoten>,
}

impl VersionKnoten {
    /// Sucht ein direktes Kind beim Namen.
    pub fn kind(&self, schluessel: &str) -> Option<&VersionKnoten> {
        self.kinder.iter().find(|k| k.schluessel == schluessel)
    }

    /// Wert eines Zeichenketten-Knotens als Text.
    pub fn text(&self) -> String {
        let einheiten: Vec<u16> = self
            .wert
            .chunks(2)
            .map(|paar| u16::from_le_bytes([paar[0], paar[1]]))
            .collect();
        let gekuerzt: Vec<u16> = einheiten.iter().copied().take_while(|e| *e != 0).collect();
        String::from_utf16_lossy(&gekuerzt)
    }

    /// Alle Zeichenketten eines Tabellenknotens, sortiert nach dem Schlüssel.
    pub fn zeilen(&self) -> Vec<(String, String)> {
        let mut out: Vec<(String, String)> = self
            .kinder
            .iter()
            .map(|kind| (kind.schluessel.clone(), kind.text()))
            .collect();
        out.sort();
        out
    }
}

/// Ein Knoten der Versionskette: Länge, Wertlänge, Typ, Schlüssel, Wert, Kinder.
///
/// Die Länge im Kopf schließt die Auffüllung *hinter* dem Knoten nicht ein (gemessen an einer
/// Ausgabedatei von `rc.exe`). Die Wertlänge steht bei Text in Zeichen, bei binären Werten in
/// Byte; der Typ unterscheidet das: 0 binär, 1 Text.
fn knoten(
    schluessel: &str,
    wert: &[u8],
    wert_lenge: u16,
    wert_typ: u16,
    kinder: &[Vec<u8>],
) -> Vec<u8> {
    let schluss_bytes: Vec<u8> = utf16(schluessel).iter().copied().flat_map(u16::to_le_bytes).collect();

    // Auffüllung steht immer *vor* dem folgenden Teil (Wert oder Kind), nie hinter dem letzten.
    let mut body: Vec<u8> = Vec::new();
    body.extend(0u16.to_le_bytes()); // Länge: kommt gleich, hier nur der Platzhalter
    body.extend(wert_lenge.to_le_bytes());
    body.extend(wert_typ.to_le_bytes());
    body.extend(schluss_bytes);
    if !wert.is_empty() || !kinder.is_empty() {
        auf_vier(&mut body);
        body.extend(wert);
    }
    for kind in kinder {
        auf_vier(&mut body);
        body.extend(kind);
    }
    let laenge = body.len() as u16;
    body[0] = (laenge & 0xFF) as u8;
    body[1] = (laenge >> 8) as u8;
    body
}

fn zeichenkette(schluessel: &str, wert: &str) -> Vec<u8> {
    let zeichen: Vec<u16> = utf16(wert);
    let bytes: Vec<u8> = zeichen.iter().copied().flat_map(u16::to_le_bytes).collect();
    // rc.exe zählt hier Zeichen (inklusive Abschlussnull), keine Byte.
    knoten(schluessel, &bytes, zeichen.len() as u16, 1, &[])
}

fn tabelle(schluessel: &str, kinder: &[Vec<u8>]) -> Vec<u8> {
    knoten(schluessel, &[], 0, 1, kinder)
}

fn binärwert(schluessel: &str, bytes: &[u8]) -> Vec<u8> {
    knoten(schluessel, bytes, bytes.len() as u16, 0, &[])
}

fn fester_block(version: &VersionInfo) -> Vec<u8> {
    let oben = (((version.major as u32) << 16) | version.minor as u32).to_le_bytes();
    let unten = (((version.patch as u32) << 16) | version.build as u32).to_le_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(FIX_LAENGE);
    out.extend(FIX_SIGNATUR.to_le_bytes());
    out.extend(0x0001_0000u32.to_le_bytes()); // Struktur 1.00
    out.extend(oben); // Dateifassung
    out.extend(unten);
    out.extend(oben); // Produktfassung
    out.extend(unten);
    out.extend(0x003Fu32.to_le_bytes()); // Flags-Maske
    out.extend(0u32.to_le_bytes()); // Flags
    out.extend(0x0004_0004u32.to_le_bytes()); // Windows NT, win32
    out.extend(1u32.to_le_bytes()); // Anwendung
    out.extend(0u32.to_le_bytes()); // Unterart
    out.extend(0u32.to_le_bytes()); // Datum, oben
    out.extend(0u32.to_le_bytes()); // Datum, unten
    out
}

fn version_bytes(version: &VersionInfo) -> Vec<u8> {
    let fassung = version.file_version();

    let deutsch = tabelle(
        &sprachschluessel(SPRACHE_DE),
        &strings(version, &fassung, "Deutsch", &version.description_de, &version.comments_de),
    );
    let englisch = tabelle(
        &sprachschluessel(SPRACHE_EN),
        &strings(version, &fassung, "English", &version.description_en, &version.comments_en),
    );

    let uebersetzung: Vec<u8> = [SPRACHE_DE, ZEICHENSAZ_UNICODE, SPRACHE_EN, ZEICHENSAZ_UNICODE]
        .iter()
        .copied()
        .flat_map(u16::to_le_bytes)
        .collect();
    let var_zweig = binärwert("Translation", &uebersetzung);
    let var_datei = tabelle("VarFileInfo", &[var_zweig]);

    knoten(
        "VS_VERSION_INFO",
        &fester_block(version),
        FIX_LAENGE as u16,
        0,
        &[tabelle("StringFileInfo", &[deutsch, englisch]), var_datei],
    )
}

fn sprachschluessel(sprache: u16) -> String {
    // So schreibt `rc.exe` den Zweig: Kleinschreibung, zum Beispiel `040704b0`.
    format!("{sprache:04x}{ZEICHENSAZ_UNICODE:04x}")
}

fn strings(
    version: &VersionInfo,
    fassung: &str,
    sprachname: &str,
    beschreibung: &str,
    bemerkung: &str,
) -> Vec<Vec<u8>> {
    vec![
        zeichenkette("Comments", bemerkung),
        zeichenkette("CompanyName", &version.company),
        zeichenkette("FileDescription", beschreibung),
        zeichenkette("FileVersion", fassung),
        zeichenkette("InternalName", &version.internal_name),
        zeichenkette("Language", sprachname),
        zeichenkette("LegalCopyright", &version.copyright),
        zeichenkette("OriginalFilename", &version.original_filename),
        zeichenkette("ProductName", &version.product_name),
        zeichenkette("ProductVersion", fassung),
    ]
}

// ---------------------------------------------------------------------------
// Zurücklesen (für die Einzelprüfungen und für Nachschau im Baubericht)
// ---------------------------------------------------------------------------

/// Liest eine `.res`-Datei Eintrag für Eintrag zurück: Typ, Name, Datenlänge.
pub fn res_eintraege(bytes: &[u8]) -> Result<Vec<(u32, u32, usize)>, WinResError> {
    if bytes.len() < 32 {
        return Err(WinResError::new(
            ".res-Datei ist kürzer als ihr Kopf. / Cause: .res file is shorter than its header."
                .to_string(),
        ));
    }
    if u32_le(bytes, 0) != RES_KOPF[0] || u32_le(bytes, 4) != RES_KOPF[1] {
        return Err(WinResError::new(
            "Kopf der .res-Datei passt nicht (Null und Kopfgröße 32 erwartet). / Cause: unexpected .res header (expected zero and header size 32).".to_string(),
        ));
    }

    let mut out = Vec::new();
    let mut pos = 32usize;
    while pos + 32 <= bytes.len() {
        let daten_lenge = u32_le(bytes, pos) as usize;
        let kopf_lenge = u32_le(bytes, pos + 4);
        let typ_feld = u32_le(bytes, pos + 8);
        let name_feld = u32_le(bytes, pos + 12);
        if kopf_lenge != EINKOPF_GROESSE {
            return Err(WinResError::new(format!(
                "Eintrag bei {pos} meldet Kopfgröße {kopf_lenge} (32 erwartet). / Cause: entry at {pos} reports header size {kopf_lenge}, expected 32."
            )));
        }
        if typ_feld & 0xFFFF != 0xFFFF || name_feld & 0xFFFF != 0xFFFF {
            return Err(WinResError::new(format!(
                "Eintrag bei {pos} trägt Typ oder Name als Zeichenkette (nur Zahlen werden gelesen). / Cause: entry at {pos} uses a string type or name; only numeric ids are supported."
            )));
        }
        if pos + 32 + daten_lenge > bytes.len() {
            return Err(WinResError::new(format!(
                "Eintrag bei {pos} meldet {daten_lenge} Byte Daten, die über die Datei hinausragen. / Cause: entry at {pos} claims {daten_lenge} bytes that run past the end of the file."
            )));
        }
        out.push((typ_feld >> 16, name_feld >> 16, daten_lenge));
        pos = auf_round_up(pos + 32 + daten_lenge);
    }
    Ok(out)
}

/// Daten eines Eintrags (Typ und Name) aus der `.res`-Datei.
pub fn res_daten(bytes: &[u8], typ: u32, name: u32) -> Result<Vec<u8>, WinResError> {
    let eintraege = res_eintraege(bytes)?;
    let mut pos = 32usize;
    for (ein_typ, ein_name, daten_lenge) in eintraege {
        if ein_typ == typ && ein_name == name {
            return Ok(bytes[pos + 32..pos + 32 + daten_lenge].to_vec());
        }
        pos = auf_round_up(pos + 32 + daten_lenge);
    }
    Err(WinResError::new(format!(
        "Eintrag Typ {typ} Name {name} fehlt in der .res-Datei. / Cause: entry of type {typ} name {name} is missing from the .res file."
    )))
}

/// Liest den Versionsblock einer `.res`-Datei als Knotenbaum zurück.
pub fn version_knoten(bytes: &[u8]) -> Result<VersionKnoten, WinResError> {
    lese_knoten(&res_daten(bytes, RT_VERSION, 1)?)
}

/// Liest den Ablaufplan einer `.res`-Datei als Text zurück.
pub fn ablaufplan_text(bytes: &[u8]) -> Result<String, WinResError> {
    let daten = res_daten(bytes, RT_MANIFEST, 1)?;
    String::from_utf8(daten).map_err(|e| {
        WinResError::new(format!(
            "Der Ablaufplan ist keine gültige UTF-8-Datei. Ursache: {e}"
        ))
    })
}

fn lese_knoten(bytes: &[u8]) -> Result<VersionKnoten, WinResError> {
    if bytes.len() < 8 {
        return Err(WinResError::new(
            "Knoten des Versionsblocks ist zu kurz. / Cause: version node is too short."
                .to_string(),
        ));
    }
    let laenge = u16_le(bytes, 0) as usize;
    let wert_lenge = u16_le(bytes, 2);
    let wert_typ = u16_le(bytes, 4);
    if laenge == 0 || laenge > bytes.len() {
        return Err(WinResError::new(format!(
            "Knoten meldet Länge {laenge}, es stehen nur {} Byte zur Verfügung. / Cause: node reports length {laenge}, only {} bytes available.",
            bytes.len(),
            bytes.len()
        )));
    }

    let mut schl: Vec<u16> = Vec::new();
    let mut pos = 6usize;
    while pos + 1 < laenge {
        let ein = u16_le(bytes, pos);
        pos += 2;
        if ein == 0 {
            break;
        }
        schl.push(ein);
    }
    let schluessel = String::from_utf16_lossy(&schl);

    pos = auf_round_up(pos);
    // Typ 1 heißt Text: die gemeldete Wertlänge zählt Zeichen. Typ 0 zählt Byte.
    let wert_byte_lenge = if wert_typ == 1 {
        (wert_lenge as usize) * 2
    } else {
        wert_lenge as usize
    };
    let wert_ende = pos + wert_byte_lenge;
    if wert_ende > laenge {
        return Err(WinResError::new(format!(
            "Wert des Knotens {schluessel} ragt über seine Länge hinaus. / Cause: value of node {schluessel} exceeds its declared length."
        )));
    }
    let wert = bytes[pos..wert_ende].to_vec();

    let mut kinder = Vec::new();
    let mut kind_pos = auf_round_up(wert_ende);
    while kind_pos < laenge {
        let kind = lese_knoten(&bytes[kind_pos..laenge])?;
        let kind_lenge = kind.laenge as usize;
        if kind_lenge == 0 {
            return Err(WinResError::new(format!(
                "Kind {schluessel} meldet die Länge 0. / Cause: child {schluessel} reports length 0."
            )));
        }
        kinder.push(kind);
        kind_pos = auf_round_up(kind_pos + kind_lenge);
    }

    Ok(VersionKnoten {
        schluessel,
        wert_lenge,
        wert_typ,
        wert,
        laenge: laenge as u16,
        kinder,
    })
}

// ---------------------------------------------------------------------------
// Aufruf aus dem Bauvorgang (build.rs der Programmcrate)
// ---------------------------------------------------------------------------

/// Schreibt die Ressourcen der Programmdatei in den Bauordner und gibt dem Binder die
/// Datei mit. Aufgerufen aus `build.rs`; für Nicht-Windows-Ziele passiert nichts, weil
/// Datei-Icon und Versionsblock eine Windows-Eigenschaft sind.
///
/// Die Angaben kommen aus der Bauumgebung: `OUT_DIR` (Bauordner), `CARGO_PKG_VERSION`
/// (Fassung aus `[workspace.package]`, also dieselbe Zahl wie im Release-Namen) und
/// `CARGO_MANIFEST_DIR` (darüber liegt `assets\SbpUpDowngrade.ico`).
pub fn bau_ressourcen(exe_name: &str, beschreibung_de: &str, beschreibung_en: &str) {
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed=../../assets/SbpUpDowngrade.ico");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        // Kein Warnungstext: `cargo build` muss warnungsfrei bleiben (der Klon-Nachweis zählt
        // warning-Zeilen). Die Auskunft steht als Bau-Metadatum (`cargo::metadata=ressourcen=…`).
        println!("cargo::metadata=ressourcen=keine (Ziel ist kein Windows-Ziel)");
        return;
    }
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() != Ok("msvc") {
        println!("cargo::metadata=ressourcen=keine (Windows-Ziel ohne MSVC-Werkzeuge, hier wäre windres nötig)");
        return;
    }

    let ausgabe = match (|| -> Result<(), WinResError> {
        let out_dir = std::env::var("OUT_DIR").map_err(|e| {
            WinResError::new(format!("OUT_DIR fehlt in der Bauumgebung. Ursache: {e}"))
        })?;
        let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").map_err(|e| {
            WinResError::new(format!("CARGO_MANIFEST_DIR fehlt in der Bauumgebung. Ursache: {e}"))
        })?;
        let fassung = std::env::var("CARGO_PKG_VERSION").map_err(|e| {
            WinResError::new(format!("CARGO_PKG_VERSION fehlt in der Bauumgebung. Ursache: {e}"))
        })?;

        let ico_pfad = Path::new(&manifest_dir).join("../../assets/SbpUpDowngrade.ico");
        let ico = std::fs::read(&ico_pfad).map_err(|e| {
            WinResError::new(format!(
                "{} konnte nicht gelesen werden. Ursache: {e}",
                ico_pfad.display()
            ))
        })?;

        let (major, minor, patch) = fassung_zahlen(&fassung)?;
        let stamm = exe_name.trim_end_matches(".exe");
        let angaben = VersionInfo {
            major,
            minor,
            patch,
            build: 0,
            original_filename: exe_name.to_string(),
            internal_name: stamm.to_string(),
            description_de: beschreibung_de.to_string(),
            description_en: beschreibung_en.to_string(),
            comments_de: "Rust-Fassung, Vorbild: SbpUpDowngrade aus C#".to_string(),
            comments_en: "Rust port, based on the C# tool SbpUpDowngrade".to_string(),
            product_name: "SbpUpDowngrade".to_string(),
            company: "Thomas Clermont".to_string(),
            copyright: "Copyright (c) 2026 Thomas Clermont, MIT-Lizenz".to_string(),
        };

        let res_pfad = Path::new(&out_dir).join(format!("{stamm}.res"));
        let weite = write_res_datei(&res_pfad, &ico, &angaben, Some(ABLAUFPLAN))?;
        println!("cargo:rustc-link-arg={}", res_pfad.display());
        println!(
            "cargo::metadata=ressourcen={} ({} Byte, Icon und Version {})",
            res_pfad.file_name().unwrap_or_default().to_string_lossy(),
            weite,
            angaben.file_version()
        );
        Ok(())
    })() {
        Ok(()) => {}
        Err(fehler) => panic!("{fehler}"),
    };
    let _ = ausgabe;
}

/// Zerlegt eine Fassungszahl wie `0.9.0` in die drei Zahlen.
pub fn fassung_zahlen(fassung: &str) -> Result<(u16, u16, u16), WinResError> {
    let teile: Vec<&str> = fassung.split('.').collect();
    if teile.len() != 3 {
        return Err(WinResError::new(format!(
            "Fassung {fassung} hat drei Zahlen erwartet. / Cause: version {fassung} does not have three numbers."
        )));
    }
    let zahlen: Result<Vec<u16>, WinResError> = teile
        .iter()
        .map(|teil| {
            teil.parse::<u16>().map_err(|e| {
                WinResError::new(format!(
                    "Fassungsteil {teil} ist keine Zahl. Ursache: {e}"
                ))
            })
        })
        .collect();
    let zahlen = zahlen?;
    Ok((zahlen[0], zahlen[1], zahlen[2]))
}

// ---------------------------------------------------------------------------
// Kleinigkeiten
// ---------------------------------------------------------------------------

fn utf16(text: &str) -> Vec<u16> {
    let mut out: Vec<u16> = text.encode_utf16().collect();
    out.push(0);
    out
}

fn auf_vier(bytes: &mut Vec<u8>) {
    while bytes.len() % 4 != 0 {
        bytes.push(0);
    }
}

/// Nächste Position, die durch vier teilbar ist.
pub fn auf_round_up(pos: usize) -> usize {
    (pos + 3) / 4 * 4
}

fn u16_le(bytes: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([bytes[at], bytes[at + 1]])
}

fn u32_le(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]])
}

// ---------------------------------------------------------------------------
// Einzelprüfungen
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    const PNG_KOPF: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];

    fn beispiel() -> VersionInfo {
        VersionInfo {
            major: 0,
            minor: 9,
            patch: 0,
            build: 0,
            original_filename: "sbpupdowngrade.exe".to_string(),
            internal_name: "sbpupdowngrade".to_string(),
            description_de: "Blueprint-Werkzeug für Satisfactory (Kommandozeile)".to_string(),
            description_en: "Blueprint tool for Satisfactory (command line)".to_string(),
            comments_de: "Rust-Fassung, Vorbild: SbpUpDowngrade aus C#".to_string(),
            comments_en: "Rust port, based on the C# tool SbpUpDowngrade".to_string(),
            product_name: "SbpUpDowngrade".to_string(),
            company: "Thomas Clermont".to_string(),
            copyright: "Copyright (c) 2026 Thomas Clermont, MIT-Lizenz".to_string(),
        }
    }

    /// Eine kleine Icon-Datei aus zwei PNG-Bildern, für die Strukturprüfungen.
    fn zwei_bilder_ico() -> Vec<u8> {
        let bild_a: Vec<u8> = PNG_KOPF.to_vec();
        let bild_b: Vec<u8> = [PNG_KOPF.to_vec(), vec![1, 2]].concat();
        assert_eq!(bild_a.len(), 8);
        assert_eq!(bild_b.len(), 10);

        // Kopf (6 Byte) und zwei Bildeinträge (je 16 Byte), danach die Bilddaten.
        let daten_ab = 6 + 2 * 16;
        let mut out: Vec<u8> = vec![0, 0, 1, 0, 2, 0];
        let ablagen = [daten_ab, daten_ab + bild_a.len()];
        for (lauf, (breite, hohe, daten)) in
            [(16u8, 16u8, &bild_a), (0u8, 0u8, &bild_b)].iter().enumerate()
        {
            out.push(*breite);
            out.push(*hohe);
            out.push(0);
            out.push(0);
            out.extend(1u16.to_le_bytes());
            out.extend(32u16.to_le_bytes());
            out.extend((daten.len() as u32).to_le_bytes());
            out.extend((ablagen[lauf] as u32).to_le_bytes());
        }
        out.extend(bild_a.iter());
        out.extend(bild_b.iter());
        out
    }

    #[test]
    fn icon_bilder_lesen_zwei_groessen() {
        let bilder = icon_bilder(&zwei_bilder_ico()).expect("Icon gelesen");
        assert_eq!(bilder.len(), 2);
        assert_eq!(bilder[0].side(), 16);
        assert_eq!(bilder[1].side(), 256, "0 steht in .ico-Dateien für 256");
        assert!(ist_png(&bilder[0].data));
        assert_eq!(bilder[0].data.len(), 8);
        assert_eq!(bilder[1].data.len(), 10);
    }

    #[test]
    fn res_kopf_und_eintraege() {
        let bytes = res_bytes(&zwei_bilder_ico(), &beispiel(), Some(ABLAUFPLAN)).expect(".res geschrieben");
        assert_eq!(&bytes[0..4], &0x0000_0000u32.to_le_bytes());
        assert_eq!(&bytes[4..8], &0x0000_0020u32.to_le_bytes(), "Kopfgröße 32");
        assert_eq!(&bytes[8..12], &0x0000_FFFFu32.to_le_bytes(), "kein Typwörterbuch");
        assert_eq!(&bytes[12..16], &0x0000_FFFFu32.to_le_bytes(), "kein Namenswörterbuch");

        let eintraege = res_eintraege(&bytes).expect("Einträge gelesen");
        let typen: Vec<(u32, u32)> = eintraege.iter().map(|(t, n, _)| (*t, *n)).collect();
        assert_eq!(
            typen,
            vec![
                (RT_ICON, 1),
                (RT_ICON, 2),
                (RT_GROUP_ICON, 1),
                (RT_VERSION, 1),
                (RT_MANIFEST, 1),
            ],
            "Typzahlen stehen aufsteigend: 3, 3, 14, 16, 24"
        );

        let daten: Vec<usize> = eintraege.iter().map(|(_, _, weite)| *weite).collect();
        assert_eq!(daten[0], 8, " erstes Bild");
        assert_eq!(daten[1], 10, "zweites Bild");
        assert_eq!(daten[2], 6 + 2 * 14, "Verzeichnis mit zwei Bildeinträgen");

        // Die Einträge stehen der Reihe nach, jeder auf einer durch vier teilbaren Position.
        let mut pos = 32usize;
        for (typ, _, daten_lenge) in &eintraege {
            assert_eq!(pos % 4, 0, "Eintrag vom Typ {typ} steht nicht auf einer Vierer-Position");
            pos = auf_round_up(pos + 32 + daten_lenge);
        }
        assert_eq!(pos, bytes.len(), "nach dem letzten Eintrag folgt nur Auffüllung");
    }

    #[test]
    fn icon_gruppe_verweist_auf_die_bildnummern() {
        let bytes = res_bytes(&zwei_bilder_ico(), &beispiel(), Some(ABLAUFPLAN)).expect(".res geschrieben");
        let gruppe = res_daten(&bytes, RT_GROUP_ICON, 1).expect("Icon-Gruppe gelesen");
        assert_eq!(gruppe.len(), 6 + 2 * 14);
        assert_eq!(u16_le(&gruppe, 0), 0, "reserviert");
        assert_eq!(u16_le(&gruppe, 2), 1, "Typ Icon");
        assert_eq!(u16_le(&gruppe, 4), 2, "zwei Bilder");
        assert_eq!(gruppe[6], 16, "Breite des ersten Bildes");
        assert_eq!(u16_le(&gruppe, 6 + 14 - 2), 1, "erste Bildnummer");
        assert_eq!(u16_le(&gruppe, 6 + 2 * 14 - 2), 2, "zweite Bildnummer");
        assert_eq!(gruppe[6 + 14], 0, "zweites Bild: 0 heißt 256");

        // Die Bildnummern der Gruppe treffen genau die Einträge vom Typ RT_ICON.
        let eintraege = res_eintraege(&bytes).expect("Einträge gelesen");
        let nummern: Vec<u32> = eintraege
            .iter()
            .filter(|e| e.0 == RT_ICON)
            .map(|e| e.1)
            .collect();
        assert_eq!(nummern, vec![1, 2]);
    }

    #[test]
    fn versionsblock_struktur_und_laengen() {
        let bytes = res_bytes(&zwei_bilder_ico(), &beispiel(), Some(ABLAUFPLAN)).expect(".res geschrieben");
        let wurzel = version_knoten(&bytes).expect("Versionsblock gelesen");
        assert_eq!(wurzel.schluessel, "VS_VERSION_INFO");
        assert_eq!(wurzel.wert_typ, 0);
        assert_eq!(wurzel.wert_lenge as usize, FIX_LAENGE);
        assert_eq!(u32_le(&wurzel.wert, 0), FIX_SIGNATUR);
        assert_eq!(u32_le(&wurzel.wert, 4), 0x0001_0000, "Struktur 1.00");
        assert_eq!(u32_le(&wurzel.wert, 8), (0u32) << 16 | 9, "Dateifassung oben: 0.9");
        assert_eq!(u32_le(&wurzel.wert, 12), 0, "Dateifassung unten: 0.0");
        assert_eq!(u32_le(&wurzel.wert, 16), (0u32) << 16 | 9, "Produktfassung oben: 0.9");
        assert_eq!(u32_le(&wurzel.wert, 24), 0x003F, "Flags-Maske");
        assert_eq!(u32_le(&wurzel.wert, 28), 0, "Flags");
        assert_eq!(u32_le(&wurzel.wert, 32), 0x0004_0004, "Windows NT, win32");
        assert_eq!(u32_le(&wurzel.wert, 36), 1, "Anwendung");
        assert_eq!(u32_le(&wurzel.wert, 40), 0, "Unterart");
        assert_eq!(wurzel.wert.len(), FIX_LAENGE);

        let texte = wurzel.kind("StringFileInfo").expect("StringFileInfo");
        assert_eq!(texte.kinder.len(), 2);
        assert_eq!(texte.kind("040704b0").expect("deutsche Tabelle").schluessel, "040704b0");
        assert_eq!(texte.kind("040904b0").expect("englische Tabelle").schluessel, "040904b0");

        let var = wurzel.kind("VarFileInfo").expect("VarFileInfo");
        let uebersetzung = var.kind("Translation").expect("Translation");
        assert_eq!(uebersetzung.wert_lenge, 8, "zwei Paare aus Sprache und Zeichenatz je zwei Byte");
        assert_eq!(u16_le(&uebersetzung.wert, 0), SPRACHE_DE);
        assert_eq!(u16_le(&uebersetzung.wert, 2), ZEICHENSAZ_UNICODE);
        assert_eq!(u16_le(&uebersetzung.wert, 4), SPRACHE_EN);
        assert_eq!(u16_le(&uebersetzung.wert, 6), ZEICHENSAZ_UNICODE);

        // Jeder Knoten passt genau in den Rahmen seines Elternknotens.
        fn pruefe(knoten: &VersionKnoten, grenze: usize) {
            assert!(
                knoten.laenge as usize >= 8,
                "Knoten {} ist zu kurz",
                knoten.schluessel
            );
            assert!(
                auf_round_up(knoten.laenge as usize) <= grenze + 3,
                "Knoten {} ragt über den Rahmen",
                knoten.schluessel
            );
            for kind in &knoten.kinder {
                pruefe(kind, grenze);
            }
        }
        pruefe(&wurzel, wurzel.laenge as usize);
    }

    #[test]
    fn versionsblock_texte_de_und_en() {
        let bytes = res_bytes(&zwei_bilder_ico(), &beispiel(), Some(ABLAUFPLAN)).expect(".res geschrieben");
        let wurzel = version_knoten(&bytes).expect("Versionsblock gelesen");
        let deutsch = wurzel
            .kind("StringFileInfo")
            .expect("StringFileInfo")
            .kind("040704b0")
            .expect("deutsche Tabelle")
            .zeilen();
        let englisch = wurzel
            .kind("StringFileInfo")
            .expect("StringFileInfo")
            .kind("040904b0")
            .expect("englische Tabelle")
            .zeilen();

        assert_eq!(deutsch.len(), 10);
        assert_eq!(englisch.len(), 10);
        assert!(deutsch.contains(&(
            "FileDescription".to_string(),
            "Blueprint-Werkzeug für Satisfactory (Kommandozeile)".to_string()
        )));
        assert!(englisch.contains(&(
            "FileDescription".to_string(),
            "Blueprint tool for Satisfactory (command line)".to_string()
        )));
        assert!(deutsch.contains(&("FileVersion".to_string(), "0.9.0.0".to_string())));
        assert!(deutsch.contains(&("ProductVersion".to_string(), "0.9.0.0".to_string())));
        assert!(deutsch.contains(&("Language".to_string(), "Deutsch".to_string())));
        assert!(englisch.contains(&("Language".to_string(), "English".to_string())));
        assert!(deutsch.iter().all(|(schluessel, _)| !schluessel.is_empty()));

        // Beide Tabellen tragen dieselben Schlüssel, nur andere Texte.
        let schluessel_de: Vec<String> = deutsch.iter().map(|(k, _)| k.clone()).collect();
        let schluessel_en: Vec<String> = englisch.iter().map(|(k, _)| k.clone()).collect();
        assert_eq!(schluessel_de, schluessel_en);
    }

    /// Die Knotenlängen sind am rc.exe-Vorbild abgelesen (Windows SDK 10.0.26100) und werden
    /// in `examples/res-vergleich.rs` gegen dieselbe Ausgabedatei geprüft: dieselben Zahlen.
    #[test]
    fn knotenlaengen_entprechen_dem_rc_exe_vorbild() {
        let bytes = res_bytes(&zwei_bilder_ico(), &beispiel(), Some(ABLAUFPLAN)).expect(".res geschrieben");
        let knoten = version_knoten(&bytes).expect("Versionsblock gelesen");
        assert_eq!(knoten.laenge, 1852, "ganzer Versionsblock, gemessen am rc.exe-Vorbild");

        let texte = knoten.kind("StringFileInfo").expect("StringFileInfo");
        assert_eq!(texte.laenge, 1688);

        let deutsch = texte.kind("040704b0").expect("deutsche Tabelle");
        assert_eq!(deutsch.laenge, 828);

        // Die Länge im Knotenkopf zählt die Auffüllung vor dem folgenden Teil, nie die dahinter.
        assert_eq!(deutsch.kind("Comments").expect("Comments").laenge, 114);
        assert_eq!(deutsch.kind("CompanyName").expect("CompanyName").laenge, 64);
        assert_eq!(deutsch.kind("InternalName").expect("InternalName").laenge, 62);
        assert_eq!(deutsch.kind("ProductVersion").expect("ProductVersion").laenge, 52);

        // Textwerte zählen Zeichen (inklusive Abschlussnull), binäre Werte zählen Byte.
        let kommentar = deutsch.kind("Comments").expect("Comments");
        assert_eq!(kommentar.wert_typ, 1);
        assert_eq!(kommentar.wert_lenge, 45, "45 Zeichen, 90 Byte Daten");
        assert_eq!(kommentar.wert.len(), 90);

        let var = knoten.kind("VarFileInfo").expect("VarFileInfo");
        assert_eq!(var.laenge, 72);
        let uebersetzung = var.kind("Translation").expect("Translation");
        assert_eq!(uebersetzung.wert_typ, 0, "binärer Wert");
        assert_eq!(uebersetzung.wert_lenge, 8, "acht Byte");
        assert_eq!(uebersetzung.laenge, 40);
    }

    #[test]
    fn laenge_des_versionsblocks_passt_in_den_eintrag() {        let bytes = res_bytes(&zwei_bilder_ico(), &beispiel(), Some(ABLAUFPLAN)).expect(".res geschrieben");
        let eintraege = res_eintraege(&bytes).expect("Einträge gelesen");
        let eintrag = eintraege.iter().find(|e| e.0 == RT_VERSION).expect("RT_VERSION");
        let knoten = version_knoten(&bytes).expect("Versionsblock gelesen");
        assert_eq!(eintrag.2, knoten.laenge as usize);
        assert!(
            eintrag.2 > 400,
            "zwei Sprachtabellen brauchen deutlich über 400 Byte, gemessen {} Byte",
            eintrag.2
        );
    }

    #[test]
    fn ablaufplan_ohne_abschlussnull() {
        let bytes = res_bytes(&zwei_bilder_ico(), &beispiel(), Some(ABLAUFPLAN)).expect(".res geschrieben");
        let plan = ablaufplan_text(&bytes).expect("Ablaufplan gelesen");
        assert!(plan.starts_with("<?xml"));
        assert!(plan.contains("asInvoker"));
        assert!(plan.contains("longPathAware"));
        assert!(!plan.ends_with('\0'), "der Ablaufplan trägt keine Abschlussnull");
        assert_eq!(plan.as_bytes().len(), res_daten(&bytes, RT_MANIFEST, 1).unwrap().len());

        // Ohne Angabe bleibt der Eintrag ganz weg.
        let ohne = res_bytes(&zwei_bilder_ico(), &beispiel(), None).expect(".res geschrieben");
        assert!(ablaufplan_text(&ohne).is_err());
    }

    #[test]
    fn echte_icon_datei_aus_den_assets() {
        let pfad = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/SbpUpDowngrade.ico");
        let daten = std::fs::read(pfad).expect("assets/SbpUpDowngrade.ico liegt im Repository");
        let bilder = icon_bilder(&daten).expect("Icon gelesen");
        let groessen: Vec<u32> = bilder.iter().map(|b| b.side()).collect();
        assert_eq!(
            groessen,
            vec![16, 24, 32, 48, 64, 128, 256],
            "das Icon im Repository trägt sieben Größen"
        );
        assert!(ist_png(&bilder[bilder.len() - 1].data), "das 256er Bild ist PNG-kodiert");
        assert_eq!(bilder[bilder.len() - 1].width, 0, "256 wird als 0 notiert");

        let res = res_bytes(&daten, &beispiel(), Some(ABLAUFPLAN)).expect(".res geschrieben");
        let eintraege = res_eintraege(&res).expect("Einträge gelesen");
        assert_eq!(eintraege.iter().filter(|e| e.0 == RT_ICON).count(), 7);
        assert!(res.len() > daten.len(), "die .res-Datei trägt Icon, Version und Plan");

        let knoten = version_knoten(&res).expect("Versionsblock gelesen");
        assert_eq!(knoten.schluessel, "VS_VERSION_INFO");
        assert_eq!(ablaufplan_text(&res).expect("Plan").contains("asInvoker"), true);
    }

    #[test]
    fn fehlerhafte_icon_datei_wird_gemeldet() {
        let fehler = icon_bilder(&[0, 0, 2, 0, 1, 0]).expect_err("falscher Typ wird abgelehnt");
        assert!(fehler.message.contains("keine Icon-Datei"));
        assert!(fehler.message.contains("Cause:"));

        let fehler = icon_bilder(&[0x89, b'P']).expect_err("zu kurzer Kopf");
        assert!(fehler.message.contains("zu kurz"));
        assert!(fehler.message.contains("Cause:"));

        // Bildgröße und Ablage müssen zusammenpassen: ein Eintrag meldet 200 Byte Daten,
        // die Datei endet aber nach dem Eintragkopf.
        let mut res: Vec<u8> = Vec::new();
        res.extend(
            RES_KOPF
                .iter()
                .copied()
                .flat_map(u32::to_le_bytes),
        );
        res.extend(
            [200u32, 32, kennung(RT_ICON), kennung(1), 0, 0, 0, 0]
                .iter()
                .copied()
                .flat_map(u32::to_le_bytes),
        );
        let fehler = res_eintraege(&res).expect_err("Daten über das Dateiende");
        assert!(fehler.message.contains("über die Datei hinaus"));
        assert!(fehler.message.contains("Cause:"));

        // Ein Typ oder Name als Zeichenkette (unteres Wort nicht `0xFFFF`) wird abgelehnt.
        let mut res: Vec<u8> = RES_KOPF.iter().copied().flat_map(u32::to_le_bytes).collect();
        res.extend(
            [4u32, 32, 3, 1, 0, 0, 0, 0]
                .iter()
                .copied()
                .flat_map(u32::to_le_bytes),
        );
        res.extend(0u32.to_le_bytes());
        let fehler = res_eintraege(&res).expect_err("Zeichenketten-Kennung wird abgelehnt");
        assert!(fehler.message.contains("Zeichenkette"));
        assert!(fehler.message.contains("Cause:"));
    }

    #[test]
    fn dateifassung_vierfach() {
        let mut angaben = beispiel();
        assert_eq!(angaben.file_version(), "0.9.0.0");
        angaben.major = 1;
        angaben.minor = 2;
        angaben.patch = 3;
        angaben.build = 4;
        assert_eq!(angaben.file_version(), "1.2.3.4");
    }

    #[test]
    fn fassungszahl_aus_dem_build_lesen() {
        assert_eq!(fassung_zahlen("0.9.0").expect("Fassung"), (0, 9, 0));
        assert_eq!(fassung_zahlen("1.2.3").expect("Fassung"), (1, 2, 3));

        let fehler = fassung_zahlen("0.9").expect_err("zwei Zahlen reichen nicht");
        assert!(fehler.message.contains("drei Zahlen"));
        assert!(fehler.message.contains("Cause:"));

        let fehler = fassung_zahlen("0.9.x").expect_err("Buchstaben sind keine Zahl");
        assert!(fehler.message.contains("keine Zahl"));
    }
}

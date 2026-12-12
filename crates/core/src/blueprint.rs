use std::path::Path;

use flate2::read::ZlibDecoder;
use flate2::write::ZlibEncoder;
use flate2::Compression;

use crate::belts::class_kind;
use crate::error::{SbpError, SbpResult};
use crate::io::{BinIn, BinOut, RawString, SizeField, StringSite};
use crate::locale::t;
use crate::object_body::ObjectBody;
use crate::vectors::{Quaternion4f, Vector3f};

/// Ein Kosten-Eintrag aus dem Blueprint-Header (FString Levelpfad + FString Klasspfad + int32 Menge).
#[derive(Clone, Debug)]
pub struct IngredientEntry {
    pub level_path: RawString,
    pub class_path: RawString,
    pub quantity: i32,
}

impl IngredientEntry {
    /// letztes Pfadsegment, z. B. "Desc_AluminumPlate.Desc_AluminumPlate_C".
    pub fn class_token(&self) -> String {
        crate::belts::last_path_element(&self.class_path.text)
    }
}

/// Ein "BuildableRecipes"-Eintrag (welche Bau-Rezepte im Blueprint vorkommen).
#[derive(Clone, Debug)]
pub struct RecipeEntry {
    pub level_path: RawString,
    pub class_path: RawString,
}

impl RecipeEntry {
    pub fn class_token(&self) -> String {
        crate::belts::last_path_element(&self.class_path.text)
    }
}

/// Layout der Objekt-Header im Body. Blueprints aus älteren Spielständen (u. a. SaveVersion 46)
/// lassen das flags-Feld der Objekt-Header weg; neuere (SaveVersion 52/60) enthalten es.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObjectHeaderLayout {
    /// Art (4) + Klassen-/Wurzel-/Instanzpfad + flags (4) + Aktor-Schwanz (48) bzw. Elternpfad.
    WithFlags,
    /// Dasselbe Layout, aber ohne das flags-Feld.
    WithoutFlags,
}

/// Ein Objekt-Eintrag aus der Body-TOC (Aktor oder Komponente) inkl. Lage seines Daten-Blobs.
#[derive(Clone, Debug)]
pub struct ObjectRecord {
    pub is_actor: bool,
    /// Aktor: Klassenpfad; Komponente: Klassename.
    pub type_path: String,
    /// Level-Name des Objekts (z. B. Persistent_Level).
    pub root_object: String,
    /// Eindeutiger Instanzname.
    pub instance_name: String,
    pub flags: u32,

    // Nur Aktoren:
    pub need_transform: u32,
    pub rotation: Quaternion4f,
    pub position: Vector3f,
    pub scale: Vector3f,
    pub was_placed_in_level: u32,

    // Nur Komponenten:
    pub parent_actor: String,

    pub header_offset: usize,
    /// Offset des int32-Größenfelds dieses Objekts in der Blob-Größentabelle.
    pub blob_size_offset: usize,
    pub blob_offset: usize,
    pub blob_size: usize,

    /// Offset der Längenfelder der Header-FStrings (für Umbenennungen, 0 = nicht vorhanden).
    pub type_path_offset: usize,
    pub root_object_offset: usize,
    pub instance_name_offset: usize,
    pub parent_actor_offset: usize,
}

impl ObjectRecord {
    pub fn is_belt_or_lift(&self) -> bool {
        class_kind(&self.type_path).is_some()
    }
}

/// Geladenes Blueprint: Header, Chunks, Body, Objekt-TOC.
pub struct Blueprint {
    pub source_path: String,

    pub header_version: u32,
    pub save_version: u32,
    pub build_version: u32,
    pub dimension_x: u32,
    pub dimension_y: u32,
    pub dimension_z: u32,

    pub ingredients: Vec<IngredientEntry>,
    pub recipes: Vec<RecipeEntry>,

    /// FSaveObjectVersionData – unverändert weitergeschriebene Rohbytes (ab saveVersion 53).
    pub object_version_data: Vec<u8>,
    pub ue5_version: u32,
    pub engine_branch: String,

    pub chunk_max_size: i32,
    pub chunk_algorithm: u8,
    pub chunk_count: usize,

    pub body: Vec<u8>,
    /// Offsets der Body-Größenfelder: BodyFullSize, ObjectHeadersSize und AllObjectsSize.
    pub body_full_size_offset: usize,
    pub object_headers_size_offset: usize,
    pub all_objects_size_offset: usize,

    pub body_full_size: i32,
    pub object_headers_size: i32,
    pub all_objects_size: i32,

    pub header_layout: ObjectHeaderLayout,
    pub objects: Vec<ObjectRecord>,
}

pub const SUPPORTED_HEADER_VERSION: u32 = 2;
pub const CHUNK_SIGNATURE: u32 = 0x9E2A_83C1;
pub const CHUNK_HEADER_VERSION: u32 = 0x2222_2222;
pub const DEFAULT_MAX_CHUNK_SIZE: i32 = 0x20000;

impl Blueprint {
    // --------------------------------------------------------------- Load

    pub fn load(path: &str) -> SbpResult<Blueprint> {
        if !Path::new(path).is_file() {
            return Err(SbpError::with(
                t(&format!("Datei nicht gefunden: {path}"), &format!("File not found: {path}")),
                t(
                    "Der Pfad existiert nicht. Bei Ordnernamen mit Leerzeichen den Pfad in Anführungszeichen setzen; \
                     Blueprints liegen im Spiel normalerweise unter \
                     %LOCALAPPDATA%\\FactoryGame\\Saved\\SaveGames\\blueprints.",
                    "The path does not exist. For folder names with spaces, put the path in quotation marks; \
                     blueprints normally live in the game folder under \
                     %LOCALAPPDATA%\\FactoryGame\\Saved\\SaveGames\\blueprints.",
                ),
            ));
        }

        // Der Pfad ist geprüft; was jetzt noch fehlschlägt ist Datei- oder Zugriffsarbeit
        // (gesperrt, kein Recht) – in der C#-Fassung eine IOException.
        let file = std::fs::read(path).map_err(|error| SbpError::file(error.to_string(), ""))?;

        let mut bp = Blueprint {
            source_path: path.to_string(),
            header_version: 0,
            save_version: 0,
            build_version: 0,
            dimension_x: 0,
            dimension_y: 0,
            dimension_z: 0,
            ingredients: Vec::new(),
            recipes: Vec::new(),
            object_version_data: Vec::new(),
            ue5_version: 0,
            engine_branch: String::new(),
            chunk_max_size: DEFAULT_MAX_CHUNK_SIZE,
            chunk_algorithm: 3,
            chunk_count: 0,
            body: Vec::new(),
            body_full_size_offset: 0,
            object_headers_size_offset: 0,
            all_objects_size_offset: 0,
            body_full_size: 0,
            object_headers_size: 0,
            all_objects_size: 0,
            header_layout: ObjectHeaderLayout::WithFlags,
            objects: Vec::new(),
        };

        let mut io = BinIn::new(&file);

        bp.header_version = io.read_u32()?;
        if bp.header_version != SUPPORTED_HEADER_VERSION {
            return Err(SbpError::with(
                t(
                    &format!("HeaderVersion {} nicht unterstützt (nur 2 = Blueprint-Datei).", bp.header_version),
                    &format!("HeaderVersion {} is not supported (only 2 = blueprint file).", bp.header_version),
                ),
                t(
                    "An der ersten Zahl der Datei steht der Dateityp. 2 ist ein Blueprint (.sbp); andere Werte stammen \
                     von Save-Dateien, .sbpcfg-Vorschauen oder einer anderen Dateiversion. Diese Datei ist kein \
                     Blueprint, das dieses Werkzeug lesen darf.",
                    "The first number in the file states the file type. 2 is a blueprint (.sbp); other values come \
                     from save files, .sbpcfg previews or another file version. This file is not a blueprint \
                     that this tool is allowed to read.",
                ),
            ));
        }

        bp.save_version = io.read_u32()?;
        bp.build_version = io.read_u32()?;
        bp.dimension_x = io.read_u32()?;
        bp.dimension_y = io.read_u32()?;
        bp.dimension_z = io.read_u32()?;
        if bp.dimension_x != bp.dimension_y || bp.dimension_y != bp.dimension_z {
            return Err(SbpError::with(
                t(
                    &format!("Designdimensionen nicht einheitlich: {},{},{}.", bp.dimension_x, bp.dimension_y, bp.dimension_z),
                    &format!("Design dimensions are not uniform: {},{},{}.", bp.dimension_x, bp.dimension_y, bp.dimension_z),
                ),
                t(
                    "Ein Blueprint beschreibt einen würfelförmigen Rahmen; die drei Maßangaben müssen gleich sein. \
                     Unterschiedliche Werte deuten auf eine verstümmelte Datei hin.",
                    "A blueprint describes a cube-shaped frame; the three dimensions must be identical. \
                     Differing values point to a mangled file.",
                ),
            ));
        }

        let ingredient_count = io.read_i32()?;
        if !(0..=100_000).contains(&ingredient_count) {
            return Err(SbpError::with(
                t(
                    &format!("Unplausible Anzahl an Kosten-Einträgen: {ingredient_count}."),
                    &format!("Implausible number of ingredient entries: {ingredient_count}."),
                ),
                t(
                    "Der Header zählt zuerst die Material-Positionen des Blueprints. Eine Zahl außerhalb von 0..100000 \
                     bedeutet meist, dass die Datei an einer anderen Stelle anfängt als erwartet.",
                    "The header first counts the blueprint's ingredient entries. A number outside 0..100000 \
                     usually means the file starts somewhere other than expected.",
                ),
            ));
        }
        for _ in 0..ingredient_count {
            let level = io.read_fstring()?;
            let class_path = io.read_fstring()?;
            let quantity = io.read_i32()?;
            bp.ingredients.push(IngredientEntry { level_path: level, class_path, quantity });
        }

        let recipe_count = io.read_i32()?;
        if !(0..=100_000).contains(&recipe_count) {
            return Err(SbpError::with(
                t(
                    &format!("Unplausible Anzahl an Rezept-Einträgen: {recipe_count}."),
                    &format!("Implausible number of recipe entries: {recipe_count}."),
                ),
                t(
                    "Nach den Materialien folgt die Zahl der Bau-Rezepte. Ein unplausibler Wert zeigt, dass die \
                     Einträge davor nicht an der erwarteten Stelle standen.",
                    "After the materials comes the number of build recipes. An implausible value shows that the \
                     entries before it were not at the expected position.",
                ),
            ));
        }
        for _ in 0..recipe_count {
            let level = io.read_fstring()?;
            let class_path = io.read_fstring()?;
            bp.recipes.push(RecipeEntry { level_path: level, class_path });
        }

        if bp.save_version >= 53 {
            Self::read_object_version_data(&mut io, &mut bp)?;
        }

        Self::read_chunks(&mut io, &file, &mut bp)?;
        bp.parse_body()?;
        Ok(bp)
    }

    fn read_object_version_data(io: &mut BinIn<'_>, bp: &mut Blueprint) -> SbpResult<()> {
        let start = io.pos;

        let _ = io.read_u32()?; // FSaveObjectVersionData.Version
        let _ = io.read_u32()?; // FPackageFileVersion.FileVersionUE4
        bp.ue5_version = io.read_u32()?; // FPackageFileVersion.FileVersionUE5
        let _ = io.read_u32()?; // LicenseeVersion
        let _ = io.read_u16()?; // FEngineVersion.Major
        let _ = io.read_u16()?; // FEngineVersion.Minor
        let _ = io.read_u16()?; // FEngineVersion.Patch
        let _ = io.read_u32()?; // FEngineVersion.Changelist
        bp.engine_branch = io.read_fstring()?.text;

        let custom_version_count = io.read_i32()?;
        for _ in 0..custom_version_count {
            let _ = io.read_u64()?; // CustomVersion GUID (low/high)
            let _ = io.read_u64()?;
            let _ = io.read_u32()?; // CustomVersion Value
        }

        bp.object_version_data = io.peek_range(start, io.pos)?;
        Ok(())
    }

    fn read_chunks(io: &mut BinIn<'_>, file: &[u8], bp: &mut Blueprint) -> SbpResult<()> {
        let mut body: Vec<u8> = Vec::new();

        let result = Self::read_chunks_loop(io, file, bp, &mut body);
        if let Err(e) = result {
            if e.explanation.is_none() {
                return Err(SbpError::with(
                    e.message,
                    t(
                        "Nach dem Header folgen die komprimierten Daten-Chunks: Signatur 0x9E2A83C1, dann Größenangaben \
                         und der ZLIB-Datenstrom. Passt etwas davon nicht, ist die Datei verstümmelt, unvollständig \
                         kopiert oder von einem Programm geschrieben worden, das ein anderes Chunk-Format verwendet.",
                        "After the header come the compressed data chunks: signature 0x9E2A83C1, then the size values \
                         and the ZLIB stream. If any of these does not match, the file is mangled, incompletely \
                         copied, or was written by a program that uses a different chunk format.",
                    ),
                ));
            }
            return Err(e);
        }

        bp.body = body;
        if bp.chunk_count == 0 {
            return Err(SbpError::with(
                t("Blueprint enthält keine Daten-Chunks.", "The blueprint contains no data chunks."),
                t(
                    "Nach dem Header kämen die komprimierten Objekt-Daten. Ohne sie ist die Datei eine leere Hülle \
                     (etwa ein Abbruch beim Speichern) und enthält keine Bauobjekte.",
                    "The compressed object data would follow the header. Without it the file is an empty shell \
                     (for example an aborted save) and contains no built objects.",
                ),
            ));
        }
        Ok(())
    }

    fn read_chunks_loop(io: &mut BinIn<'_>, file: &[u8], bp: &mut Blueprint, body: &mut Vec<u8>) -> SbpResult<()> {
        while io.pos < file.len() {
            io.expect_u32(CHUNK_SIGNATURE, &t("packageFileTag (Chunk-Signatur)", "packageFileTag (chunk signature)"))?;
            io.expect_u32(CHUNK_HEADER_VERSION, "chunkHeaderVersion")?;

            let max_chunk = io.read_u32()?;
            if bp.chunk_count == 0 {
                bp.chunk_max_size = max_chunk as i32;
            } else if max_chunk != bp.chunk_max_size as u32 {
                return Err(SbpError::new(format!(
                    "Chunk {}: maxUncompressedChunkContentSize {} != {}.",
                    bp.chunk_count, max_chunk, bp.chunk_max_size
                )));
            }

            io.expect_u32(0, "chunkHeaderReserved")?;
            bp.chunk_algorithm = io.expect_byte(3, "compressionAlgorithm (3 = ZLIB)")?;

            let compressed = io.read_u64()?;
            let uncompressed = io.read_u64()?;
            let compressed2 = io.read_u64()?;
            let uncompressed2 = io.read_u64()?;
            if compressed != compressed2 || uncompressed != uncompressed2 {
                return Err(SbpError::new(t(
                    &format!("Chunk {}: Größenangaben im Chunk-Header widersprechen sich.", bp.chunk_count),
                    &format!("Chunk {}: the size values in the chunk header contradict each other.", bp.chunk_count),
                )));
            }

            if io.pos + compressed as usize > file.len() {
                return Err(SbpError::new(t(
                    &format!("Chunk {}: {compressed} Bytes Daten fehlen (Datei endet bei {}).", bp.chunk_count, file.len()),
                    &format!("Chunk {}: {compressed} bytes of data are missing (file ends at {}).", bp.chunk_count, file.len()),
                )));
            }

            let slice = &file[io.pos..io.pos + compressed as usize];
            let mut decoder = ZlibDecoder::new(slice);
            use std::io::Read;
            if let Err(e) = decoder.read_to_end(body) {
                return Err(SbpError::with(
                    t(
                        &format!("Chunk {}: komprimierte Daten lassen sich nicht entpacken ({}).", bp.chunk_count, e),
                        &format!("Chunk {}: the compressed data cannot be decompressed ({}).", bp.chunk_count, e),
                    ),
                    t(
                        "Der Chunk-Header stimmt, aber der ZLIB-Datenstrom dahinter ist beschädigt. Meist wurde die \
                         Datei beim Kopieren oder Sichern abgebrochen; manchmal wurde sie auch von einem Werkzeug \
                         geschrieben, das ein anderes Kompressionsverfahren verwendet. Eine Sicherungskopie aus dem \
                         Spielordner (Ordner „Archiv“ neben den Blueprints) ist meist noch lesbar.",
                        "The chunk header is correct, but the ZLIB stream behind it is damaged. Usually the file \
                         transfer was interrupted while copying or backing it up; sometimes it was written by a \
                         tool that uses a different compression method. A backup copy from the game folder \
                         (the Archiv folder next to the blueprints) is usually still readable.",
                    ),
                ));
            }

            io.pos += compressed as usize;
            bp.chunk_count += 1;
        }
        Ok(())
    }

    // --------------------------------------------------------------- Body

    pub fn parse_body(&mut self) -> SbpResult<()> {
        self.objects.clear();
        let body_len = self.body.len();

        let mut io = BinIn::new(&self.body);
        self.body_full_size = io.read_i32()?;
        self.body_full_size_offset = 0;
        if self.body_full_size as i64 + 4 != body_len as i64 {
            return Err(SbpError::new(t(
                &format!("Body-Größe {} + 4 != Body-Länge {body_len}.", self.body_full_size),
                &format!("Body size {} + 4 != body length {body_len}.", self.body_full_size),
            )));
        }

        self.object_headers_size = io.read_i32()?;
        self.object_headers_size_offset = 4;
        let header_region_start = io.pos; // ObjectHeadersSize schließt das Feld "Anzahl" mit ein

        let count = io.read_i32()?;

        // Die Objekt-Header gibt es in zwei Layouts (mit / ohne flags-Feld). Erst das neuere versuchen,
        // dann das ältere; maßgeblich ist, dass die Header exakt ObjectHeadersSize Bytes füllen.
        let header_end = header_region_start + self.object_headers_size as usize;
        let mut records = self.try_parse_headers(count, io.pos, header_end, true);
        self.header_layout = ObjectHeaderLayout::WithFlags;

        if records.is_none() {
            records = self.try_parse_headers(count, io.pos, header_end, false);
            self.header_layout = ObjectHeaderLayout::WithoutFlags;
        }

        let records = match records {
            Some(r) => r,
            None => {
                return Err(SbpError::with(
                    t(
                        &format!(
                            "Objekt-Header ab Offset {} passen zu keinem bekannten Layout ({count} Objekte, ObjectHeadersSize {} Bytes).",
                            io.pos, self.object_headers_size
                        ),
                        &format!(
                            "Object headers from offset {} fit no known layout ({count} objects, ObjectHeadersSize {} bytes).",
                            io.pos, self.object_headers_size
                        ),
                    ),
                    t(
                        "Ein Blueprint-Body enthält nach der Objektanzahl so viele Kopfzeilen, dass sie genau in den \
                         angegebenen Bereich passen. Bekannt sind zwei Varianten: aktuelle Blueprints mit flags-Feld \
                         und ältere (u. a. SaveVersion 46) ohne dieses Feld. Beide Lesarten kommen hier auf eine \
                         andere Bytezahl. Meist ist die Datei unvollständig geschrieben oder beschädigt; selten stammt \
                         sie aus einem Format, das dieses Werkzeug nicht kennt (unterstützt wird HeaderVersion 2).",
                        "After the object count a blueprint body holds exactly as many header lines as fill the stated \
                         region. Two layouts are known: current blueprints with a flags field and older ones \
                         (among them SaveVersion 46) without that field. Both readings come to a different byte \
                         count here. Usually the file was written incompletely or is damaged; rarely it comes from a \
                         format this tool does not know (only HeaderVersion 2 is supported).",
                    ),
                ))
            }
        };

        self.objects = records;

        // try_parse_headers hat bereits geprüft, dass die Header bei ObjectHeadersSize enden.
        io.pos = header_region_start + self.object_headers_size as usize;

        self.all_objects_size = io.read_i32()?;
        self.all_objects_size_offset = io.pos - 4;
        if io.pos + self.all_objects_size as usize != body_len {
            return Err(SbpError::new(t(
                &format!(
                    "AllObjectsSize {} passt nicht: Offset {} + Größe != Body-Länge {body_len}.",
                    self.all_objects_size, io.pos
                ),
                &format!(
                    "AllObjectsSize {} does not match: offset {} + size != body length {body_len}.",
                    self.all_objects_size, io.pos
                ),
            )));
        }

        let object_count = io.read_i32()?;
        if object_count != count {
            return Err(SbpError::new(t(
                &format!("Objektanzahl {object_count} != Headeranzahl {count}."),
                &format!("Object count {object_count} != header count {count}."),
            )));
        }

        for (i, object) in self.objects[..object_count as usize].iter_mut().enumerate() {
            let size = io.read_i32()?;
            if size < 0 || io.pos + size as usize > body_len {
                return Err(SbpError::new(t(
                    &format!("Objekt {i}: Blob-Größe {size} unrealistisch bei Offset {}.", io.pos),
                    &format!("Object {i}: blob size {size} unrealistic at offset {}.", io.pos),
                )));
            }

            object.blob_size_offset = io.pos - 4;
            object.blob_offset = io.pos;
            object.blob_size = size as usize;
            io.pos += size as usize;
        }

        if io.pos != body_len {
            return Err(SbpError::new(t(
                &format!("Nach {object_count} Objekten bleiben {} Bytes übrig.", body_len - io.pos),
                &format!("After {object_count} objects, {} bytes are left over.", body_len - io.pos),
            )));
        }

        Ok(())
    }

    /// Liest die Objekt-Header in einer der beiden Lesarten. Rückgabe None, wenn diese Lesart nicht passt
    /// (unbekannter Objekttyp, unplausible Pfade, Dateiende oder ein Ende abseits von ObjectHeadersSize).
    fn try_parse_headers(&self, count: i32, header_start: usize, header_end: usize, with_flags: bool) -> Option<Vec<ObjectRecord>> {
        if count < 0 {
            return None;
        }

        let mut io = BinIn::new(&self.body);
        io.pos = header_start;
        let mut records: Vec<ObjectRecord> = Vec::with_capacity(count as usize);

        for _ in 0..count {
            if io.pos + 4 > header_end {
                return None;
            }

            let header_offset = io.pos;
            let kind = io.read_u32().ok()?;
            if kind > 1 {
                return None;
            }

            let is_actor = kind == 1;

            let type_path_offset = io.pos;
            let type_path = io.read_fstring().ok()?.text;
            let root_object_offset = io.pos;
            let root_object = io.read_fstring().ok()?.text;
            let instance_name_offset = io.pos;
            let instance_name = io.read_fstring().ok()?.text;

            // Plausibilitätsanker: Aktoren tragen einen Unreal-Klassenpfad, Instanznamen "Level:Pfad".
            if is_actor && !type_path.starts_with('/') {
                return None;
            }
            if !instance_name.is_empty() && !instance_name.contains(':') && !instance_name.contains('.') {
                return None;
            }

            let flags = if with_flags { io.read_u32().ok()? } else { 0u32 };

            let mut record = ObjectRecord {
                is_actor,
                type_path,
                root_object,
                instance_name,
                flags,
                need_transform: 0,
                rotation: Quaternion4f::default(),
                position: Vector3f::default(),
                scale: Vector3f::default(),
                was_placed_in_level: 0,
                parent_actor: String::new(),
                header_offset,
                blob_size_offset: 0,
                blob_offset: 0,
                blob_size: 0,
                type_path_offset,
                root_object_offset,
                instance_name_offset,
                parent_actor_offset: 0,
            };

            if is_actor {
                record.need_transform = io.read_u32().ok()?;
                let x = io.read_f32().ok()?;
                let y = io.read_f32().ok()?;
                let z = io.read_f32().ok()?;
                let w = io.read_f32().ok()?;
                record.rotation = Quaternion4f { x, y, z, w };
                let x = io.read_f32().ok()?;
                let y = io.read_f32().ok()?;
                let z = io.read_f32().ok()?;
                record.position = Vector3f { x, y, z };
                let x = io.read_f32().ok()?;
                let y = io.read_f32().ok()?;
                let z = io.read_f32().ok()?;
                record.scale = Vector3f { x, y, z };
                record.was_placed_in_level = io.read_u32().ok()?;
            } else {
                record.parent_actor_offset = io.pos;
                record.parent_actor = io.read_fstring().ok()?.text;
            }

            records.push(record);
        }

        if io.pos != header_end {
            return None;
        }

        Some(records)
    }

    // --------------------------------------------------------------- Write

    /// Baut die .sbp-Datei aus Header + (aktuellem) Body neu zusammen.
    pub fn build_file(&self) -> Vec<u8> {
        let mut o = BinOut::new();

        o.u32(self.header_version);
        o.u32(self.save_version);
        o.u32(self.build_version);
        o.u32(self.dimension_x);
        o.u32(self.dimension_y);
        o.u32(self.dimension_z);

        o.i32(self.ingredients.len() as i32);
        for ing in &self.ingredients {
            ing.level_path.write(&mut o);
            ing.class_path.write(&mut o);
            o.i32(ing.quantity);
        }

        o.i32(self.recipes.len() as i32);
        for rec in &self.recipes {
            rec.level_path.write(&mut o);
            rec.class_path.write(&mut o);
        }

        if !self.object_version_data.is_empty() {
            o.bytes(&self.object_version_data);
        }

        for chunk in split_chunks(&self.body, self.chunk_max_size) {
            let compressed = compress_chunk(&chunk);

            o.u32(CHUNK_SIGNATURE);
            o.u32(CHUNK_HEADER_VERSION);
            o.u32(self.chunk_max_size as u32);
            o.u32(0);
            o.byte(self.chunk_algorithm);
            o.u64(compressed.len() as u64);
            o.u64(chunk.len() as u64);
            o.u64(compressed.len() as u64);
            o.u64(chunk.len() as u64);
            o.bytes(&compressed);
        }

        o.into_vec()
    }

    pub fn save(&self, path: &str) -> std::io::Result<()> {
        std::fs::write(path, self.build_file())
    }

    /// Rohbytes des Blobs eines Objekts.
    pub fn blob_of(&self, record: &ObjectRecord) -> Vec<u8> {
        self.body[record.blob_offset..record.blob_offset + record.blob_size].to_vec()
    }

    /// Sammelt alle FString-Stellen des Bodies (Header-Zeilen und Objekt-Blobs) und alle
    /// deklarierten Wertgrößen; alle Offsets bezogen auf `body`. Grundlage für Umbenennungen,
    /// die Stringlängen ändern (Rohre und Pumpen Mk1 ↔ Mk2).
    /// Ein Blob, das nicht vollständig lesbar ist, liefert die Stellen bis zur Fehlerstelle –
    /// die vollständige Abdeckung prüft anschließend der Umbenenner.
    pub fn scan_body_strings(&self) -> (Vec<StringSite>, Vec<SizeField>) {
        let mut strings: Vec<StringSite> = Vec::new();
        let mut sizes: Vec<SizeField> = Vec::new();
        let mut peek = BinIn::new(&self.body);

        for record in &self.objects {
            Self::add_string_site(&mut strings, &mut peek, record.type_path_offset);
            Self::add_string_site(&mut strings, &mut peek, record.root_object_offset);
            Self::add_string_site(&mut strings, &mut peek, record.instance_name_offset);
            if !record.is_actor {
                Self::add_string_site(&mut strings, &mut peek, record.parent_actor_offset);
            }

            let blob = &self.body[record.blob_offset..record.blob_offset + record.blob_size];
            let mut body = ObjectBody::new(blob, self.ue5_version);
            // Teilparse: die bereits gefundenen Stellen bleiben gültig.
            let _ = body.parse(record.is_actor, &record.type_path);

            for site in body.string_sites() {
                strings.push(StringSite { offset: site.offset + record.blob_offset, raw: site.raw.clone() });
            }

            for field in &body.size_fields {
                sizes.push(SizeField {
                    offset: field.offset + record.blob_offset,
                    start: field.start + record.blob_offset,
                    size: field.size,
                });
            }
        }

        strings.sort_by_key(|s| s.offset);
        sizes.sort_by_key(|s| s.offset);
        (strings, sizes)
    }

    fn add_string_site(sites: &mut Vec<StringSite>, peek: &mut BinIn<'_>, offset: usize) {
        if offset < 4 || offset + 4 > peek.length() {
            return;
        }

        if let Ok(raw) = peek.peek_fstring(offset) {
            sites.push(StringSite { offset, raw });
        }
    }

    /// Liest der Vollständigkeit halber alle Objekt-Blobs. Rückgabe:
    /// (anzahl sauber gelesener Blobs, Liste der Probleme). Ein sauber gelesener Blob
    /// endet byte-genau an der in der TOC angegebenen Größe.
    pub fn validate_bodies(&self) -> (usize, Vec<String>) {
        let mut problems: Vec<String> = Vec::new();
        let mut clean = 0usize;

        for (i, record) in self.objects.iter().enumerate() {
            let blob = &self.body[record.blob_offset..record.blob_offset + record.blob_size];
            let mut body = ObjectBody::new(blob, self.ue5_version);
            match body.parse(record.is_actor, &record.type_path) {
                Ok(()) => {
                    if body.trailing_bytes != 0 {
                        problems.push(t(
                            &format!(
                                "Objekt {i} ({}): {} Bytes übrig nach {}",
                                record.type_path, body.trailing_bytes, record.blob_size
                            ),
                            &format!(
                                "Object {i} ({}): {} bytes left over after {}",
                                record.type_path, body.trailing_bytes, record.blob_size
                            ),
                        ));
                    } else {
                        clean += 1;
                    }
                }
                Err(e) => {
                    let tail: Vec<String> = body
                        .properties
                        .iter()
                        .rev()
                        .take(6)
                        .rev()
                        .map(|p| format!("{}:{}", p.name, p.type_name))
                        .collect();
                    let last = if tail.is_empty() {
                        String::new()
                    } else {
                        format!("{}{}", t("  letzte Properties: ", "  last properties: "), tail.join(" | "))
                    };
                    problems.push(t(
                        &format!("Objekt {i} ({}): {}{}", record.type_path, e.message, last),
                        &format!("Object {i} ({}): {}{}", record.type_path, e.message, last),
                    ));
                }
            }
        }

        (clean, problems)
    }
}

/// ZLIB-Chunks (128 KiB-Scheiben des Bodies).
pub fn split_chunks(body: &[u8], max_chunk_size: i32) -> Vec<Vec<u8>> {
    let max = if max_chunk_size <= 0 { DEFAULT_MAX_CHUNK_SIZE } else { max_chunk_size } as usize;

    let mut chunks: Vec<Vec<u8>> = Vec::new();
    let mut offset = 0usize;
    while offset < body.len() {
        let size = std::cmp::min(max, body.len() - offset);
        chunks.push(body[offset..offset + size].to_vec());
        offset += size;
    }
    chunks
}

pub fn compress_chunk(data: &[u8]) -> Vec<u8> {
    let mut encoder = ZlibEncoder::new(Vec::new(), Compression::best());
    use std::io::Write;
    encoder.write_all(data).expect("zlib write");
    encoder.finish().expect("zlib finish")
}

#[cfg(test)]
mod tests {
    use super::*;
    use flate2::read::ZlibDecoder;
    use std::io::Read;

    #[test]
    fn body_scheiben_je_128_kib() {
        assert_eq!(DEFAULT_MAX_CHUNK_SIZE, 0x20000);

        let body = vec![7u8; DEFAULT_MAX_CHUNK_SIZE as usize * 2 + 5];
        let chunks = split_chunks(&body, DEFAULT_MAX_CHUNK_SIZE);
        assert_eq!(chunks.len(), 3);
        assert_eq!(chunks[0].len(), DEFAULT_MAX_CHUNK_SIZE as usize);
        assert_eq!(chunks[1].len(), DEFAULT_MAX_CHUNK_SIZE as usize);
        assert_eq!(chunks[2].len(), 5);
        assert_eq!(chunks.iter().map(|chunk| chunk.len()).sum::<usize>(), body.len());

        // Der Körper des Test-Blueprints (764 919 B) ergibt die sechs Chunks der Datei.
        assert_eq!(split_chunks(&vec![0u8; 764_919], DEFAULT_MAX_CHUNK_SIZE).len(), 6);
    }

    #[test]
    fn leerer_body_unbrauchbare_groesse() {
        assert!(split_chunks(&[], 1024).is_empty());
        assert_eq!(split_chunks(&[1, 2, 3], 0), vec![vec![1u8, 2, 3]]);
        assert_eq!(split_chunks(&[1, 2, 3], -1), vec![vec![1u8, 2, 3]]);
        assert_eq!(split_chunks(&[1, 2, 3], 2).len(), 2);
    }

    #[test]
    fn chunk_kompression_ist_zlib_und_uebersetzbar() {
        let data: Vec<u8> = (0..4096u32).map(|index| (index % 251) as u8).collect();
        let packed = compress_chunk(&data);

        // ZLIB-Umschlag: 0x78 und die Prüfsumme der Umschlagbytes durch 31.
        assert_eq!(packed[0], 0x78);
        assert_eq!(((packed[0] as u32) << 8 | packed[1] as u32) % 31, 0);

        let mut zurueck = Vec::new();
        ZlibDecoder::new(&packed[..]).read_to_end(&mut zurueck).unwrap();
        assert_eq!(zurueck, data);

        // Der leere Body wird nicht aufgebläht (Umschlag plus leerer Deflate-Block).
        assert!(compress_chunk(&[]).len() <= 12);
    }
}



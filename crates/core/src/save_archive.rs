use std::fs;
use std::io::{Read, Write};

use flate2::Compression;
use flate2::read::ZlibDecoder;
use flate2::write::ZlibEncoder;

use crate::error::{SbpError, SbpResult};
use crate::io::BinIn;
use crate::locale::t;

pub const CHUNK_SIGNATURE: u32 = 0x9E2A_83C1;
pub const CHUNK_HEADER_VERSION: u32 = 0x2222_2222;
pub const CHUNK_HEADER_SIZE: usize = 49;
pub const ALGORITHM_ZLIB: u8 = 3;

/// Angaben aus dem Savegame-Kopf (nur Lesemetadaten, die Bytes bleiben unverändert).
#[derive(Clone, Debug, Default)]
pub struct SaveHeaderInfo {
    pub save_header_type: i32,
    pub save_version: i32,
    pub build_version: i32,
    pub save_name: String,
    pub map_name: String,
    pub session_name: String,
    pub play_seconds: i64,
}

/// Spielstand-Datei (.sav): Dateikopf, dann die komprimierten Daten-Blöcke, dahinter der Leib.
///
/// Layout (bestätigt durch satisfactory-file-parser 4.1.2 und gegengeprüft an echten Spielständen):
/// Savekopf (saveHeaderType/saveVersion/buildVersion, Karten-, Sitzungs- und Modangaben)
/// Danach Chunks mit 49-Byte-Kopf (V2): packageFileTag 0x9E2A83C1, chunkHeaderVersion 0x22222222,
/// maxUncompressedChunkContentSize, Kompressionsalgorithmus 3 = ZLIB, komprimierte und
/// unkomprimierte Größe (jeweils doppelt im Kopf), danach die ZLIB-Daten.
/// Leib: int32 totalBodyRestSize, int32 (UE5), Objektversionsdaten, Gitter, Ebenen.
///
/// Der Dateikopf wird beim Zurückschreiben byte-genau übernommen; nur der Leib wird neu gepackt.
#[derive(Debug)]
pub struct SaveArchive {
    pub file_path: String,

    /// Die Bytes vor dem ersten Chunk (Savekopf) – werden byte-genau übernommen.
    pub head_bytes: Vec<u8>,

    pub first_chunk_offset: usize,
    pub body: Vec<u8>,

    pub max_chunk_size: i32,
    pub chunk_count: usize,
    pub header: SaveHeaderInfo,
    pub algorithm: u8,
}

impl SaveArchive {
    /// Offset des int32 totalBodyRestSize im Leib (der Wert selbst ist Leiblänge − 8).
    pub fn total_rest_size_offset(&self) -> usize {
        0
    }

    /// Gibt den entpackten Leib frei (vor dem Neuschreiben großer Spielstände spart das Speicher).
    pub fn release_body(&mut self) {
        self.body.clear();
    }

    // ------------------------------------------------------------------ lesen

    pub fn load(path: &str) -> SbpResult<SaveArchive> {
        if !std::path::Path::new(path).exists() {
            return Err(SbpError::with(
                t(
                    &format!("Spielstand nicht gefunden: {path}"),
                    &format!("Savegame not found: {path}"),
                ),
                t(
                    "Satisfactory legt Spielstände unter \\Users\\<Name>\\AppData\\Local\\FactoryGame\\Saved\\SaveGames ab \
                     (eigene Bibliotheken und Netzwerkordner sind möglich). Pfad korrigieren oder --save nutzen.",
                    "Satisfactory keeps saves in \\Users\\<name>\\AppData\\Local\\FactoryGame\\Saved\\SaveGames \
                     (custom libraries and network folders are possible too). Fix the path or use --save.",
                ),
            ));
        }

        let file = match fs::read(path) {
            Ok(bytes) => bytes,
            Err(e) => {
                return Err(SbpError::with(
                    t(
                        &format!("Spielstand ließ sich nicht lesen: {e}"),
                        &format!("Could not read the savegame: {e}"),
                    ),
                    t(
                        "Der Spielstand ist gesperrt, solange das Spiel läuft. Satisfactory vorher beenden.",
                        "The savegame is locked while the game is running. Close Satisfactory first.",
                    ),
                ))
            }
        };

        if file.len() < CHUNK_HEADER_SIZE {
            return Err(too_short());
        }

        let first_chunk = find_first_chunk(&file)?;
        let header = read_header_info(&file);

        let mut body_stream: Vec<u8> = Vec::new();
        let mut pos = first_chunk;
        let mut chunk_count = 0usize;
        let mut max_chunk = 0i32;
        let mut algorithm = ALGORITHM_ZLIB;

        while pos + CHUNK_HEADER_SIZE <= file.len() {
            let mut uncompressed = 0i32;
            let mut chunk_max = 0i32;
            let mut chunk_algorithm = 0u8;

            let compressed = read_chunk_header(&file, pos, chunk_count, &mut uncompressed, &mut chunk_max, &mut chunk_algorithm)?;

            if chunk_count == 0 {
                max_chunk = chunk_max;
                algorithm = chunk_algorithm;
            }

            if pos + CHUNK_HEADER_SIZE + compressed as usize > file.len() {
                return Err(SbpError::with(
                    t(
                        &format!(
                            "Chunk {chunk_count}: {compressed} Bytes Daten fehlen (Datei endet bei {}).",
                            file.len()
                        ),
                        &format!(
                            "Chunk {chunk_count}: {compressed} bytes of data are missing (file ends at {}).",
                            file.len()
                        ),
                    ),
                    t(
                        "Der Chunk-Kopf ist vollständig, die komprimierten Daten dahinter nicht. \
                         Der Spielstand ist unvollständig (Abbruch beim Speichern oder beim Kopieren).",
                        "The chunk header is complete but the compressed data behind it is not. \
                         The savegame is incomplete (interrupted saving or copying).",
                    ),
                ));
            }

            let slice = &file[pos + CHUNK_HEADER_SIZE..pos + CHUNK_HEADER_SIZE + compressed as usize];

            let mut decoder = ZlibDecoder::new(slice);
            if let Err(e) = decoder.read_to_end(&mut body_stream) {
                return Err(SbpError::with(
                    t(
                        &format!("Chunk {chunk_count}: komprimierte Daten lassen sich nicht entpacken ({e})."),
                        &format!("Chunk {chunk_count}: the compressed data cannot be decompressed ({e})."),
                    ),
                    t(
                        "Spielstand-dateien sind mit ZLIB gepackt. Passt die Kompression nicht, wurde die Datei \
                         verändert oder beim Kopieren beschädigt. Eine Sicherung (Ordner SaveGames_backup) \
                         oder der Autosave daneben ist die brauchbare Grundlage.",
                        "Savegame files are packed with ZLIB. Wrong compression means the file was changed or \
                         damaged while copying. A backup (folder SaveGames_backup) or the neighbouring autosave \
                         is the usable basis.",
                    ),
                ));
            }

            chunk_count += 1;
            pos += CHUNK_HEADER_SIZE + compressed as usize;
        }

        if chunk_count == 0 {
            return Err(SbpError::with(
                t(
                    "Spielstand enthält keine Daten-Chunks.",
                    "The savegame contains no data chunks.",
                ),
                t(
                    "Nach dem Savekopf folgen die gepackten Ebenen-Daten. Ohne sie ist die Datei eine leere Hülle.",
                    "The compressed level data follows the save header. Without it the file is an empty shell.",
                ),
            ));
        }

        if pos != file.len() {
            let left = file.len() - pos;
            return Err(SbpError::with(
                t(
                    &format!("Nach dem letzten Chunk bleiben {left} Bytes übrig (Chunk-Größen passen nicht)."),
                    &format!("{left} bytes are left after the last chunk (chunk sizes do not add up)."),
                ),
                t(
                    "Die Chunk-Größen im Dateiinneren beschreiben die Datei nicht richtig – \
                     typisch für eine halb geschriebene oder nachträglich veränderte Savegame-Datei.",
                    "The chunk sizes inside the file do not describe it correctly – typical for a partially \
                     written or later modified savegame file.",
                ),
            ));
        }

        Ok(SaveArchive {
            file_path: path.to_string(),
            head_bytes: file[..first_chunk].to_vec(),
            first_chunk_offset: first_chunk,
            body: body_stream,
            max_chunk_size: max_chunk,
            chunk_count,
            header,
            algorithm,
        })
    }

    // ---------------------------------------------------------------- schreiben

    /// Schreibt den Spielstand neu: unveränderter Dateikopf, dann der Leib in neu gepackten Chunks.
    /// Die Chunkgrenzen folgen dabei wieder maxUncompressedChunkContentSize des Originals.
    pub fn write_to(&self, target_path: &str, new_body: &[u8]) -> SbpResult<()> {
        let mut output = fs::File::create(target_path).map_err(|e| io_error(path_message(target_path), &e))?;

        output
            .write_all(&self.head_bytes)
            .map_err(|e| io_error(path_message(target_path), &e))?;

        let max_chunk = if self.max_chunk_size > 0 {
            self.max_chunk_size as usize
        } else {
            crate::blueprint::DEFAULT_MAX_CHUNK_SIZE as usize
        };

        let mut handled = 0usize;

        while handled < new_body.len() {
            let size = std::cmp::min(max_chunk, new_body.len() - handled);
            let chunk = &new_body[handled..handled + size];
            let compressed = deflate(chunk);

            let mut header = vec![0u8; CHUNK_HEADER_SIZE];
            put_i32(&mut header, 0, CHUNK_SIGNATURE as i32);
            put_i32(&mut header, 4, CHUNK_HEADER_VERSION as i32);
            put_i32(&mut header, 8, max_chunk as i32);
            put_i32(&mut header, 12, 0);
            header[16] = ALGORITHM_ZLIB;
            put_i32(&mut header, 17, compressed.len() as i32);
            put_i32(&mut header, 21, 0);
            put_i32(&mut header, 25, size as i32);
            put_i32(&mut header, 29, 0);
            put_i32(&mut header, 33, compressed.len() as i32);
            put_i32(&mut header, 37, 0);
            put_i32(&mut header, 41, size as i32);
            put_i32(&mut header, 45, 0);

            output
                .write_all(&header)
                .map_err(|e| io_error(path_message(target_path), &e))?;
            output
                .write_all(&compressed)
                .map_err(|e| io_error(path_message(target_path), &e))?;

            handled += size;
        }

        output
            .flush()
            .map_err(|e| io_error(path_message(target_path), &e))?;
        Ok(())
    }
}

/// Findet den ersten Chunk-Kopf (Signatur, Version, ZLIB-Dahinter) in den ersten Kilobytes.
fn find_first_chunk(file: &[u8]) -> SbpResult<usize> {
    let limit = std::cmp::min(file.len() - CHUNK_HEADER_SIZE, 16 * 1024);
    let mut i = 0usize;

    while i + 8 <= limit {
        if u32_at(file, i) != CHUNK_SIGNATURE {
            i += 1;
            continue;
        }
        if u32_at(file, i + 4) != CHUNK_HEADER_VERSION {
            i += 1;
            continue;
        }
        if !looks_like_chunk_header(file, i) {
            i += 1;
            continue;
        }

        return Ok(i);
    }

    Err(SbpError::with(
        t(
            "Kein Chunk-Kopf (0x9E2A83C1 / 0x22222222) im Dateikopf gefunden.",
            "No chunk header (0x9E2A83C1 / 0x22222222) found in the file head.",
        ),
        t(
            "Die Datei ist kein Satisfactory-Spielstand dieses Formats. Alte Stände, Mod-Werkzeuge und \
             Blueprint-Dateien (.sbp) sehen anders aus. Die richtige .sav aus dem Ordner SaveGames angeben.",
            "The file is not a Satisfactory savegame of this format. Old saves, mod tools and blueprint \
             files (.sbp) look different. Point at the right .sav inside the SaveGames folder.",
        ),
    ))
}

fn looks_like_chunk_header(file: &[u8], pos: usize) -> bool {
    if file[pos + 16] != ALGORITHM_ZLIB {
        return false;
    }

    let max_chunk = i32_at(file, pos + 8);
    if max_chunk <= 0 || max_chunk > 16 * 1024 * 1024 {
        return false;
    }

    let compressed = i32_at(file, pos + 17);
    let uncompressed = i32_at(file, pos + 25);

    if compressed <= 0 || uncompressed <= 0 || uncompressed > 16 * 1024 * 1024 {
        return false;
    }

    if i32_at(file, pos + 33) != compressed || i32_at(file, pos + 41) != uncompressed {
        return false;
    }

    for offset in [12, 21, 29, 37, 45] {
        if i32_at(file, pos + offset) != 0 {
            return false;
        }
    }

    // direkt nach dem Kopf muss ein ZLIB-Datenstrom beginnen (0x78 …)
    pos + CHUNK_HEADER_SIZE < file.len() && file[pos + CHUNK_HEADER_SIZE] == 0x78
}

fn read_chunk_header(
    file: &[u8],
    pos: usize,
    index: usize,
    uncompressed: &mut i32,
    max_chunk: &mut i32,
    algorithm: &mut u8,
) -> SbpResult<i32> {
    let tag = u32_at(file, pos);
    let version = u32_at(file, pos + 4);

    if tag != CHUNK_SIGNATURE || version != CHUNK_HEADER_VERSION {
        return Err(SbpError::with(
            t(
                &format!(
                    "Chunk {index}: Kopf 0x{tag:08X}/0x{version:08X} statt 0x{CHUNK_SIGNATURE:08X}/0x{CHUNK_HEADER_VERSION:08X} (Offset {pos})."
                ),
                &format!(
                    "Chunk {index}: header 0x{tag:08X}/0x{version:08X} instead of 0x{CHUNK_SIGNATURE:08X}/0x{CHUNK_HEADER_VERSION:08X} (offset {pos})."
                ),
            ),
            t(
                "Ab hier ist die Datei kein lückenloser Chunk-Strom mehr: Spielstand ist beschädigt oder \
                 von einem anderen Werkzeug umgeschrieben worden.",
                "From here the file is no longer a continuous chunk stream: the savegame is damaged or \
                 was rewritten by another tool.",
            ),
        ));
    }

    *max_chunk = i32_at(file, pos + 8);
    *algorithm = file[pos + 16];
    let compressed = i32_at(file, pos + 17);
    *uncompressed = i32_at(file, pos + 25);

    if *max_chunk <= 0 || compressed <= 0 || *uncompressed <= 0 {
        return Err(SbpError::new(t(
            &format!(
                "Chunk {index}: unplausible Größen (max {max_chunk}, komprimiert {compressed}, roh {uncompressed}).",
                max_chunk = *max_chunk,
                compressed = compressed,
                uncompressed = *uncompressed
            ),
            &format!(
                "Chunk {index}: implausible sizes (max {max_chunk}, compressed {compressed}, raw {uncompressed}).",
                max_chunk = *max_chunk,
                compressed = compressed,
                uncompressed = *uncompressed
            ),
        )));
    }

    Ok(compressed)
}

/// Liest die Metadaten des Savekopfs. Was nicht passt, bleibt leer: der Kopf wird ohnehin
/// byte-genau übernommen, die Angaben sind nur Informationen für Protokoll und Gruppen-Datei.
fn read_header_info(file: &[u8]) -> SaveHeaderInfo {
    let mut info = SaveHeaderInfo::default();

    let mut read = |io: &mut BinIn| -> Result<(), ()> {
        let type_value = io.read_i32().map_err(|_| ())?;
        let version = io.read_i32().map_err(|_| ())?;
        let build = io.read_i32().map_err(|_| ())?;

        let save_name = if type_value >= 14 {
            io.read_fstring().map_err(|_| ())?.text.clone()
        } else {
            String::new()
        };
        let map_name = io.read_fstring().map_err(|_| ())?.text.clone();
        let _ = io.read_fstring(); // mapOptions
        let session_name = io.read_fstring().map_err(|_| ())?.text.clone();
        let play_seconds = io.read_i32().map_err(|_| ())? as i64;

        info.save_header_type = type_value;
        info.save_version = version;
        info.build_version = build;
        info.save_name = save_name;
        info.map_name = map_name;
        info.session_name = session_name;
        info.play_seconds = play_seconds;
        Ok(())
    };

    let mut io = BinIn::new(file);

    if read(&mut io).is_err() {
        return SaveHeaderInfo {
            map_name: "Persistent_Level".to_string(),
            ..Default::default()
        };
    }

    info
}

fn deflate(data: &[u8]) -> Vec<u8> {
    // `CompressionLevel.Optimal` der C#-Fassung entspricht der mittleren zlib-Stufe 6.
    let mut encoder = ZlibEncoder::new(Vec::new(), Compression::new(6));
    encoder.write_all(data).expect("in den Speicher schreiben");
    encoder.finish().expect("Kompression abschließen")
}

/// Prüft, ob der Spielstand gerade gesperrt ist (laufendes Spiel).
/// True = gesperrt, schreiben wäre riskant.
///
/// Hinweis: Windows meldet eine gesperrte Datei, wenn sie sich nicht allein öffnen lässt. Auf
/// Systemen ohne erzwungene Dateisperren (Linux) bleibt die Prüfung ein Versuch.
pub fn is_locked(path: &str) -> bool {
    std::fs::OpenOptions::new().read(true).write(true).open(path).is_err()
}

fn too_short() -> SbpError {
    SbpError::with(
        t(
            "Spielstand ist zu kurz für eine Savegame-Datei.",
            "The savegame is too short to be a save file.",
        ),
        t(
            "Eine Spielstand-Datei beginnt mit Savekopf und Chunks. Was hier steht, passt nicht – \
             vermutlich eine .bak-, .tmp- oder halbe Datei.",
            "A savegame starts with a save head and chunks. What is in here does not fit – probably a \
             .bak, .tmp or half file.",
        ),
    )
}

fn path_message(path: &str) -> String {
    t(
        &format!("Spielstand {path}"),
        &format!("savegame {path}"),
    )
}

fn io_error(what: String, error: &std::io::Error) -> SbpError {
    SbpError::file(
        format!("{what}: {error}"),
        t(
            "Die Datei konnte nicht gelesen oder geschrieben werden (gesperrt, Pfad zu lang, kein Zugriff).",
            "The file could not be read or written (locked, path too long, no access).",
        ),
    )
}

fn u32_at(data: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([data[at], data[at + 1], data[at + 2], data[at + 3]])
}

fn i32_at(data: &[u8], at: usize) -> i32 {
    i32::from_le_bytes([data[at], data[at + 1], data[at + 2], data[at + 3]])
}

fn put_i32(target: &mut [u8], offset: usize, value: i32) {
    let bytes = value.to_le_bytes();
    target[offset] = bytes[0];
    target[offset + 1] = bytes[1];
    target[offset + 2] = bytes[2];
    target[offset + 3] = bytes[3];
}

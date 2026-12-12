use crate::error::{SbpError, SbpResult};
use crate::io::BinIn;
use crate::locale::t;
use crate::save_archive::SaveHeaderInfo;

/// Datensatz eines Objekts im Datenblock der Persistent Level (Byte-Grenzen im Leib).
#[derive(Clone, Debug)]
pub struct SaveObjectRecord {
    pub index: usize,
    pub instance_name: String,
    pub type_path: String,

    /// 1 = Aktor (mit Elternreferenz und Komponenten vor den Properties), 0 = Komponente.
    pub object_type: i32,

    /// Offset des int32 binarySize direkt vor den Objektdaten.
    pub binary_size_offset: usize,
    pub content_start: usize,
    pub content_end: usize,
    pub binary_size: i32,
}

/// SaveCustom-Version, ab der Objekt-Property-Tags den vollständigen Typ tragen.
pub const COMPLETE_TAG_SAVE_VERSION: i32 = 53;

/// Offset des int32 totalBodyRestSize am Anfang des Leibs (Leiblänge = Wert + 8).
pub const TOTAL_REST_SIZE_OFFSET: usize = 0;

/// UE5-Paketversion, ab der Property-Tags ohne Typ-FString auskommen.
pub const COMPLETE_TAG_UE5_VERSION: i32 = 1012;

/// Gang durch den Leib eines Spielstands: Objektversion, Gitter, Ebenen, TOC-Header und
/// Datenblock der Persistent Level. Der Gang endet byte-genau am Ende des Datenblocks –
/// er ist die Grundlage, um einen Objektdatensatz zu verändern und danach gegenzulesen.
///
/// Layout (bestätigt durch satisfactory-file-parser 4.1.2, gegengeprüft an echten Spielständen):
/// int32 totalBodyRestSize (Leiblänge = Wert + 8), int32 UE5-Zusatzfeld, Objektversionsdaten,
/// Gitter (SaveBodyValidation), Ebenenliste, am Ende unresolvedWorldSaveData.
/// Jede Ebene: Name, TOC-Blob (Länge + Nullfeld + Inhalt), Datenblock (Länge + Nullfeld + Inhalt).
/// Die Persistent Level steht zuletzt, ohne eigenen Namen in der Liste.
#[derive(Clone, Debug)]
pub struct SaveBodyLayout {
    pub total_rest_size: i32,
    pub level_count: i32,
    pub persistent_data_length_offset: i64,
    pub persistent_data_start: i64,
    pub persistent_data_length: i32,
    pub persistent_object_count: i32,
    pub blueprint_subsystem: Option<SaveObjectRecord>,

    /// UE5-Paketversion der Objekt-Property-Tags (1012 und höher = vollständiger Property-Header).
    pub package_file_version_ue5: i32,

    /// SaveCustom-Version des Spielstands (bestimmt, welche Felder dazwischen stehen).
    pub save_version: i32,
}

impl SaveBodyLayout {
    /// Der Spielstand benutzt die vollständige Property-Tag-Form (alle aktuellen Stände tun das).
    pub fn uses_complete_property_tags(&self) -> bool {
        self.save_version >= COMPLETE_TAG_SAVE_VERSION && self.package_file_version_ue5 >= COMPLETE_TAG_UE5_VERSION
    }

    /// Liest die Struktur des Leibs. `header` bringt den Kartennamen aus dem Savekopf mit:
    /// die Persistent Level steht am Ende der Ebenenliste und trägt dort keinen Namen.
    pub fn parse(body: &[u8], header: &SaveHeaderInfo) -> SbpResult<SaveBodyLayout> {
        let mut io = BinIn::new(body);

        let total_rest = io.read_i32()?;
        let _ = io.read_i32()?; // UE5-Zusatzfeld (aktuelle Stände: 0)

        if body.len() as i64 != total_rest as i64 + 8 {
            return Err(SbpError::with(
                t(
                    &format!("Leibgröße {} passt nicht zur angegebenen Restgröße {total_rest} (+8).", body.len()),
                    &format!("Body length {} does not match the stated rest size {total_rest} (+8).", body.len()),
                ),
                t(
                    "Der Leib beginnt mit seiner eigenen Größe. Weichen beide voneinander ab, ist der Spielstand \
                     nicht vollständig entpackt oder nachträglich verstümmelt worden.",
                    "The body starts with its own size. If the two disagree the savegame was not decompressed \
                     completely or was mangled afterwards.",
                ),
            ));
        }

        // FSaveObjectVersionData: Version, UE4/UE5-Paketversion, Lizenz, Engineversion, Custom-Versionen
        let _ = io.read_u32()?;
        let _ = io.read_i32()?;
        let ue5_version = io.read_i32()?;
        let _ = io.read_i32()?;
        let _ = io.read_u16()?;
        let _ = io.read_u16()?;
        let _ = io.read_u16()?;
        let _ = io.read_u32()?;
        let _ = io.read_fstring()?; // Engine-Branch
        let custom_versions = io.read_i32()?;
        io.skip_bytes(checked_count(custom_versions, "customVersionContainer", 4096)? as usize * 20)?;

        if ue5_version < COMPLETE_TAG_UE5_VERSION {
            return Err(unsupported_tags(ue5_version, header.save_version));
        }

        // SaveBodyValidation: Gitter mit Kind-Referenzen
        let grid_count = checked_count(io.read_i32()?, "SaveBodyValidation.Grids", 64)?;

        for g in 0..grid_count {
            let _ = io.read_fstring()?; // Gittername
            let _ = io.read_i32()?; // Zellgröße
            let _ = io.read_u32()?; // Gitter-Hash
            let children = checked_count(io.read_u32()? as i32, &format!("grid[{g}].ChildHashes"), 200_000)?;

            for _ in 0..children {
                let _ = io.read_fstring()?;
                let _ = io.read_u32()?;
            }
        }

        let level_count = checked_count(io.read_i32()?, "levels", 100_000)?;

        let mut data_length_offset: i64 = -1;
        let mut data_start: i64 = -1;
        let mut data_length: i32 = -1;
        let mut object_count: i32 = -1;
        let mut subsystem: Option<SaveObjectRecord> = None;

        for i in 0..=level_count {
            let persistent = i == level_count;

            if !persistent {
                let _ = io.read_fstring()?; // Ebenenname (die Persistent Level wird nur gezählt)
            }

            let toc_size_field = io.read_i32()?;
            let available = body.len() as i64 - io.pos() as i64;
            let toc_length = checked_length(toc_size_field, "TOC-Blob", i, available)?;
            let _ = io.read_i32()?; // Nullfeld neben der Länge
            let toc_start = io.pos();
            io.skip_bytes(toc_length as usize)?;

            let data_size_field = io.read_i32()?;
            let available = body.len() as i64 - io.pos() as i64 - 4;
            data_length = checked_length(data_size_field, "Datenblock", i, available)?;
            let _ = io.read_i32()?; // Nullfeld neben der Länge
            data_start = io.pos() as i64;

            if persistent {
                data_length_offset = data_start - 8; // das Längenfeld vor dem Nullfeld
                io.skip_bytes(data_length as usize)?;

                let destroyed = checked_count(io.read_i32()?, "zerstörte Aktoren", 1_000_000)?;

                for d in 0..destroyed {
                    let _ = io.read_fstring()?;
                    skip_references(&mut io, &format!("zerstörter Aktor {d}"))?;
                }

                let (count, found) = persistent_objects(
                    body,
                    toc_start,
                    toc_length,
                    data_start as usize,
                    data_length,
                    header.save_version,
                )?;

                object_count = count;
                subsystem = found;
            } else {
                io.skip_bytes(data_length as usize)?;

                if header.save_version >= 51 {
                    let _ = io.read_i32()?; // levelCustom
                }

                skip_references(&mut io, &format!("streamableLevel[{i}]"))?;

                if io.read_i32()? != 0 {
                    // HasObjectVersionData
                    skip_object_version_data(&mut io, &format!("Ebene {i}"))?;
                }
            }
        }

        if data_start < 0 {
            return Err(SbpError::with(
                t(
                    "Keine Persistent Level im Spielstand gefunden.",
                    "No persistent level found in the savegame.",
                ),
                t(
                    "Am Ende der Ebenenliste steht immer die Persistent Level mit allen gebauten Objekten. \
                     Fehlt sie, ist der Spielstand unlesbar.",
                    "The level list always ends with the persistent level, which holds everything built. Without \
                     it the savegame is unreadable.",
                ),
            ));
        }

        Ok(SaveBodyLayout {
            total_rest_size: total_rest,
            level_count,
            persistent_data_length_offset: data_length_offset,
            persistent_data_start: data_start,
            persistent_data_length: data_length,
            persistent_object_count: object_count,
            blueprint_subsystem: subsystem,
            package_file_version_ue5: ue5_version,
            save_version: header.save_version,
        })
    }
}

/// Liest TOC-Header und Objektdatensätze der Persistent Level und verknüpft beide über die
/// Reihenfolge: Headernummer und Datensatznummer beschreiben dasselbe Objekt.
fn persistent_objects(
    body: &[u8],
    toc_start: usize,
    toc_length: i32,
    data_start: usize,
    data_length: i32,
    save_version: i32,
) -> SbpResult<(i32, Option<SaveObjectRecord>)> {
    let mut subsystem: Option<SaveObjectRecord> = None;

    let mut io = BinIn::new(body);
    io.seek(toc_start)?;

    let header_count = checked_count(io.read_i32()?, "Objekt-Header der Persistent Level", 2_000_000)?;
    let mut target_index: i64 = -1;
    let mut target_object_type: i32 = -1;
    let mut target_instance = String::new();
    let mut target_type_path = String::new();

    for i in 0..header_count {
        let object_type = io.read_i32()?;
        let type_path = io.read_fstring()?.text.clone();
        let _ = io.read_fstring()?; // rootObject
        let instance_name = io.read_fstring()?.text.clone();

        if save_version >= 49 {
            let _ = io.read_u32()?; // objectFlags
        }

        if object_type == 1 {
            let _ = io.read_i32()?; // needTransform
            io.skip_bytes(40)?; // Rotation, Location, Scale als float
            let _ = io.read_i32()?; // wasPlacedInLevel
        } else if object_type == 0 {
            let _ = io.read_fstring()?; // parentEntityName
        } else {
            return Err(SbpError::with(
                t(
                    &format!("Objekt-Header {i} ({instance_name}): Typ {object_type} statt 0 oder 1."),
                    &format!("Object header {i} ({instance_name}): type {object_type} instead of 0 or 1."),
                ),
                t(
                    "Im TOC steht je Objekt, ob es Aktor (1) oder Komponente (0) ist. Ein anderer Wert bedeutet, \
                     dass der Kopf nicht wie erwartet aufgebaut ist.",
                    "The TOC marks every object as actor (1) or component (0). Another value means the header is \
                     not built the way the format expects.",
                ),
            ));
        }

        if target_index < 0 && is_blueprint_subsystem(&type_path, &instance_name) {
            target_index = i as i64;
            target_object_type = object_type;
            target_instance = instance_name;
            target_type_path = type_path;
        }
    }

    io.seek(data_start)?;

    let record_count = checked_count(io.read_i32()?, "Objekte im Datenblock", 2_000_000)?;

    if header_count != record_count {
        return Err(SbpError::with(
            t(
                &format!("Persistent Level: {header_count} Objekt-Header, aber {record_count} Objektdatensätze."),
                &format!("Persistent level: {header_count} object headers but {record_count} object records."),
            ),
            t(
                "Header und Datenblock müssen dieselben Objekte in derselben Reihenfolge zählen. Sonst ist der \
                 Spielstand nicht veränderbar.",
                "Header and data block must count the same objects in the same order. Otherwise the savegame \
                 cannot be changed.",
            ),
        ));
    }

    let blob_end = data_start + data_length as usize;

    // Suchwort im Datenblock: die Gruppen-Property muss im Datensatz des BlueprintSubsystem liegen.
    let needle = b"mBlueprintCategoryRecords\0";
    let window = &body[data_start..blob_end];
    let found = find_subslice(window, needle);
    let needle_position = found.map(|at| data_start + at);

    for i in 0..record_count {
        let custom_version = io.read_i32()?;
        let _ = io.read_i32()?; // shouldMigrateObjectRefsToPersistent
        let binary_size_offset = io.pos();
        let binary_size = io.read_i32()?;
        let content_start = io.pos();

        if binary_size < 0 || content_start + binary_size as usize > blob_end {
            return Err(SbpError::with(
                t(
                    &format!("Objekt {i} im Datenblock: unplausibile Größe {binary_size} (Block {data_start}..{blob_end})."),
                    &format!("Object {i} in the data block: implausible size {binary_size} (block {data_start}..{blob_end})."),
                ),
                t(
                    "Die Datensätze folgen sich über ihre angegebene Größe. Passt eine nicht, wurde im Spielstand \
                     etwas verschoben – der Datensatz ist nicht veränderbar.",
                    "The records follow each other through their stated sizes. If one does not fit, something was \
                     shifted inside the savegame – the record cannot be changed.",
                ),
            ));
        }

        io.seek(content_start + binary_size as usize)?;

        if custom_version >= COMPLETE_TAG_SAVE_VERSION && io.read_i32()? == 1 {
            skip_object_version_data(&mut io, &format!("Objekt {i}"))?; // nachgestellte Objekt-Versionsdaten
        }

        if i as i64 == target_index {
            let in_record = match needle_position {
                Some(at) => at >= content_start && at < content_start + binary_size as usize,
                None => false,
            };

            if !in_record {
                return Err(SbpError::with(
                    t(
                        &format!("Datensatz {i} ({target_instance}) enthält mBlueprintCategoryRecords nicht."),
                        &format!("Record {i} ({target_instance}) does not contain mBlueprintCategoryRecords."),
                    ),
                    t(
                        "Header und Datensätze werden über ihre Reihenfolge einander zugeordnet. Weicht die \
                         Gruppen-Property davon ab, passt die Zuordnung nicht – der Spielstand wird nicht verändert.",
                        "Headers and records are paired by their order. If the grouping property sits elsewhere the \
                         pairing does not hold – the savegame is left alone.",
                    ),
                ));
            }

            subsystem = Some(SaveObjectRecord {
                index: i as usize,
                instance_name: target_instance.clone(),
                type_path: target_type_path.clone(),
                object_type: target_object_type,
                binary_size_offset,
                content_start,
                content_end: content_start + binary_size as usize,
                binary_size,
            });
        }
    }

    if io.pos() != blob_end {
        let difference = io.pos() as i64 - blob_end as i64;

        return Err(SbpError::with(
            t(
                &format!("Datenblock liest bis {}, angegeben sind {blob_end} ({} Bytes Differenz).", io.pos(), signed(difference)),
                &format!("The data block reads to {}, stated are {blob_end} (difference {} bytes).", io.pos(), signed(difference)),
            ),
            t(
                "Objectanzahl und Einzelgrößen beschreiben den Block nicht exakt. Ohne diese Übereinstimmung darf \
                 der Spielstand nicht verändert werden.",
                "Object count and individual sizes do not describe the block exactly. Without that match the \
                 savegame must not be changed.",
            ),
        ));
    }

    let _ = toc_length;

    Ok((record_count, subsystem))
}

/// Liest die Objektdatensätze ein zweites Mal – nach einer Veränderung, um das Ergebnis zu prüfen.
/// Der Gang muss wieder byte-genau am Blockende enden, sonst ist der Spielstand unbrauchbar.
pub fn verify_records(
    body: &[u8],
    data_start: usize,
    data_length: i32,
    save_version: i32,
    target_index: i64,
    object_type: i32,
) -> SbpResult<SaveObjectRecord> {
    let mut io = BinIn::new(body);
    io.seek(data_start)?;

    let record_count = checked_count(io.read_i32()?, "Objekte im Datenblock", 2_000_000)?;
    let blob_end = data_start + data_length as usize;
    let mut target: Option<SaveObjectRecord> = None;

    for i in 0..record_count {
        let custom_version = io.read_i32()?;
        let _ = io.read_i32()?;
        let binary_size_offset = io.pos();
        let binary_size = io.read_i32()?;
        let content_start = io.pos();

        if binary_size < 0 || content_start + binary_size as usize > blob_end {
            return Err(SbpError::with(
                t(
                    &format!("Nachprüfung: Objekt {i} hat unplausibile Größe {binary_size}."),
                    &format!("Verification: object {i} has implausible size {binary_size}."),
                ),
                t(
                    "Die Größen der Objektdatensätze müssen nach der Änderung weiterhin lückenlos aufeinander \
                     folgen. Sonst ist der Spielstand unbrauchbar.",
                    "After the change the object record sizes must still follow each other without gaps. Otherwise \
                     the savegame is unusable.",
                ),
            ));
        }

        io.seek(content_start + binary_size as usize)?;

        if custom_version >= COMPLETE_TAG_SAVE_VERSION && io.read_i32()? == 1 {
            skip_object_version_data(&mut io, &format!("Objekt {i}"))?;
        }

        if i as i64 == target_index {
            target = Some(SaveObjectRecord {
                index: i as usize,
                instance_name: String::new(),
                type_path: String::new(),
                object_type,
                binary_size_offset,
                content_start,
                content_end: content_start + binary_size as usize,
                binary_size,
            });
        }
    }

    if io.pos() != blob_end {
        return Err(SbpError::with(
            t(
                &format!("Nachprüfung: Datenblock liest bis {}, angegeben sind {blob_end}.", io.pos()),
                &format!("Verification: the data block reads to {}, stated are {blob_end}.", io.pos()),
            ),
            t(
                "Größenfeld und Objektdaten passen nach der Änderung nicht mehr zusammen. Der unveränderte \
                 Spielstand (Sicherung .bak) ist die sichere Grundlage.",
                "Size field and object data no longer fit after the change. The untouched savegame (backup .bak) \
                 is the safe basis.",
            ),
        ));
    }

    let _ = save_version;

    match target {
        Some(target) => Ok(target),
        None => Err(SbpError::with(
            t(
                "Nachprüfung: der veränderte Objektdatensatz fehlt.",
                "Verification: the changed object record is missing.",
            ),
            t(
                "Der BlueprintSubsystem-Datensatz ist nach der Änderung nicht mehr auffindbar. Der Spielstand \
                 wurde nicht verändert.",
                "The blueprint subsystem record cannot be found after the change. The savegame was not modified.",
            ),
        )),
    }
}

/// Der BlueprintSubsystem-Datensatz heißt so, egal welche Klasse dahinter steht.
pub fn is_blueprint_subsystem(type_path: &str, instance_name: &str) -> bool {
    contains_ignore_case(instance_name, "BlueprintSubsystem")
        || contains_ignore_case(type_path, "BlueprintSubsystem")
        || contains_ignore_case(type_path, "BlueprintSusbystem") // Original-Tippfehler im Spiel
}

fn skip_references(io: &mut BinIn, context: &str) -> SbpResult<()> {
    let count = checked_count(io.read_i32()?, &format!("{context}.References"), 1_000_000)?;

    for _ in 0..count {
        let _ = io.read_fstring()?;
        let _ = io.read_fstring()?;
    }

    Ok(())
}

/// FSaveObjectVersionData: Versionsfeld, Paketversionen, Engineversion, Custom-Versionen.
fn skip_object_version_data(io: &mut BinIn, context: &str) -> SbpResult<()> {
    let _ = io.read_u32()?;
    let _ = io.read_i32()?;
    let _ = io.read_i32()?;
    let _ = io.read_i32()?;
    let _ = io.read_u16()?;
    let _ = io.read_u16()?;
    let _ = io.read_u16()?;
    let _ = io.read_u32()?;
    let _ = io.read_fstring()?;
    let custom_versions = io.read_i32()?;
    io.skip_bytes(checked_count(custom_versions, &format!("{context} Custom-Versionen"), 4096)? as usize * 20)
}

fn unsupported_tags(ue5_version: i32, save_version: i32) -> SbpError {
    SbpError::with(
        t(
            &format!("Property-Tags dieses Spielstands (UE5 {ue5_version}, Custom-Version {save_version}) sind zu alt."),
            &format!("Property tags of this savegame (UE5 {ue5_version}, custom version {save_version}) are too old."),
        ),
        t(
            "Alte Stände schreiben den Typ jeder Property in den Tag, neue Stände in eine Typbaum-Struktur. \
             Gruppen lassen sich nur bei den neuen Ständen sicher verändern (Spielstand neu speichern).",
            "Old saves write the type of every property into the tag, new saves write a type tree. Grouping can \
             only be changed safely in current saves (save the game again).",
        ),
    )
}

fn checked_count(count: i32, what: &str, maximum: i32) -> SbpResult<i32> {
    if count < 0 || count > maximum {
        return Err(SbpError::with(
            t(
                &format!("{what}: unplausibile Anzahl {count}."),
                &format!("{what}: implausible count {count}."),
            ),
            t(
                "Eine Anzahl am Anfang eines Blocks entscheidet, wie viele Einträge folgen. Ist sie unplausibel, \
                 ist der Spielstand an dieser Stelle nicht lesbar.",
                "A count at the start of a block decides how many entries follow. An implausible count means the \
                 savegame is unreadable at that point.",
            ),
        ));
    }

    Ok(count)
}

fn checked_length(length: i32, what: &str, level_index: i32, available: i64) -> SbpResult<i32> {
    if length < 0 || length as i64 > available {
        return Err(SbpError::with(
            t(
                &format!("{what} von Ebene {level_index}: unplausibile Länge {length} (noch {available} Bytes vorhanden)."),
                &format!("{what} of level {level_index}: implausible length {length} ({available} bytes left)."),
            ),
            t(
                "Jede Ebene zählt ihren TOC- und ihren Datenblock. Stimmen diese Längen nicht, ist der Spielstand \
                 beschädigt oder ein anderes Format als erwartet.",
                "Every level counts its TOC block and its data block. If those lengths do not fit the savegame is \
                 damaged or in another format than expected.",
            ),
        ));
    }

    Ok(length)
}

/// Vorzeichen wie C# `{: +0;-0;0}`: positive Zahlen mit „+“, Null ohne Vorzeichen.
fn signed(difference: i64) -> String {
    if difference == 0 {
        return "0".to_string();
    }

    format!("{difference:+}")
}

fn contains_ignore_case(text: &str, needle: &str) -> bool {
    text.to_lowercase().contains(&needle.to_lowercase())
}

fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || haystack.len() < needle.len() {
        return None;
    }

    haystack
        .windows(needle.len())
        .position(|window| window == needle)
}

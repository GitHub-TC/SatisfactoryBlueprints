use crate::error::{SbpError, SbpResult};
use crate::io::{BinIn, RawString};
use crate::locale::t;
use crate::save_body_layout::SaveObjectRecord;

/// Typbaum eines Property-Tags (FPropertyTagNode): Name + Kinder.
/// Bei Spielständen steht darin der vollständige Typ, z. B.
/// ArrayProperty → StructProperty → BlueprintCategoryRecord.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SaveTagNode {
    pub name: String,
    pub children: Vec<SaveTagNode>,
}

impl SaveTagNode {
    pub fn new(name: impl Into<String>, children: Vec<SaveTagNode>) -> Self {
        Self { name: name.into(), children }
    }

    /// Name des Structs in diesem Typbaum (erste Stufe ohne „Property“).
    pub fn struct_name(&self) -> Option<String> {
        let mut node = Some(self);

        for _ in 0..6 {
            let current = node?;

            if !current.name.ends_with("Property") && !current.name.starts_with('/') {
                return Some(current.name.clone());
            }

            node = current.children.first();
        }

        None
    }
}

impl std::fmt::Display for SaveTagNode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.children.is_empty() {
            return write!(f, "{}", self.name);
        }

        let children = self.children.iter().map(|c| c.to_string()).collect::<Vec<_>>().join(", ");
        write!(f, "{}({})", self.name, children)
    }
}

/// Ein Property-Eintrag eines Spielstands, roh erhalten: Tag-Rohbytes, deklarierte Größe,
/// Wert-Rohbytes. Bekannte Structs und String-Arrays sind zusätzlich geparst.
/// Die Rohbytes sind der Grund, warum unveränderte Properties byte-genau zurückgeschrieben werden.
#[derive(Clone, Debug)]
pub struct SaveProperty {
    pub name: String,
    pub type_node: SaveTagNode,
    pub tag_bytes: Vec<u8>,
    pub value_bytes: Vec<u8>,

    /// Offset des Größenfelds im Leib und seine Stellung innerhalb der Tag-Bytes.
    pub binary_size_offset: usize,
    pub binary_size: i32,
    pub flags: u8,
    pub start: usize,
    pub value_start: usize,

    /// Offset des Flags-Bytes im Leib (BoolProperty trägt ihren Wert hier, nicht im Wert).
    pub flags_offset: usize,

    /// Struct-Elemente eines Struct-Arrays (bei Array<Struct<bekannt>>).
    pub elements: Option<Vec<SavePropertyStruct>>,

    /// Wert-Rohbytes als FString-Liste (bei Array<StrProperty>).
    pub strings: Option<Vec<RawString>>,

    /// Eigenständige Properties eines Struct-Werts (bei StructProperty bekannter Typ).
    pub fields: Option<Vec<SaveProperty>>,
}

impl SaveProperty {
    /// Offset des Größenfelds innerhalb der Tag-Bytes.
    pub fn binary_size_field_index(&self) -> usize {
        self.binary_size_offset - self.start
    }

    /// Ende des Werts im Leib.
    pub fn value_end(&self) -> usize {
        self.value_start + self.binary_size as usize
    }

    /// Wert in der Tag-Flagge 0x10 (BoolProperty).
    pub fn flag_value(&self) -> bool {
        (self.flags & 0x10) != 0
    }

    pub fn type_name(&self) -> &str {
        &self.type_node.name
    }

    pub fn struct_name(&self) -> Option<String> {
        self.type_node.struct_name()
    }

    /// Tag-Bytes mit neuer Wertgröße (und bei Bedarf neuem Bool-Flag) – fertig zum Schreiben.
    pub fn build_tag(&self, new_value_size: i32, bool_value: Option<bool>) -> Vec<u8> {
        let mut tag = self.tag_bytes.clone();
        write_i32(&mut tag, self.binary_size_field_index(), new_value_size);

        if let Some(value) = bool_value {
            let index = self.flags_offset as i64 - self.start as i64;

            if index >= 0 && (index as usize) < tag.len() {
                let index = index as usize;

                tag[index] = if value { tag[index] | 0x10 } else { tag[index] & 0xEF };
            }
        }

        tag
    }

    /// Wert einer StrProperty/NameProperty als Text (leer bei anderer Größe).
    pub fn text_value(&self) -> String {
        fstring_text(&self.value_bytes)
    }

    /// Wert einer FloatProperty als Zahl (0 bei anderer Größe).
    pub fn float_value(&self) -> f32 {
        if self.value_bytes.len() >= 4 {
            f32::from_le_bytes([self.value_bytes[0], self.value_bytes[1], self.value_bytes[2], self.value_bytes[3]])
        } else {
            0.0
        }
    }

    /// Wert einer IntProperty als Zahl (0 bei anderer Größe).
    pub fn int_value(&self) -> i32 {
        if self.value_bytes.len() >= 4 {
            i32::from_le_bytes([self.value_bytes[0], self.value_bytes[1], self.value_bytes[2], self.value_bytes[3]])
        } else {
            0
        }
    }
}

impl std::fmt::Display for SaveProperty {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {} ({} Bytes)", self.name, self.type_node, self.binary_size)
    }
}

/// Ein Struct-Wert im Spielstand: Properties bis „None“, mit seinen Byte-Grenzen im Leib.
#[derive(Clone, Debug)]
pub struct SavePropertyStruct {
    pub start: usize,
    pub end: usize,
    pub properties: Vec<SaveProperty>,

    /// Abschluss-Bytes des Structs (der leere Name „None“ als FString). Er gehört zum Struct,
    /// steht aber nicht in `properties` – beim Zurückschreiben darf er nicht fehlen.
    pub trailer_bytes: Vec<u8>,
}

impl SavePropertyStruct {
    pub fn find(&self, name: &str) -> Option<&SaveProperty> {
        self.properties.iter().find(|p| p.name == name)
    }

    pub fn find_mut(&mut self, name: &str) -> Option<&mut SaveProperty> {
        self.properties.iter_mut().find(|p| p.name == name)
    }

    pub fn text_value(&self, name: &str) -> String {
        self.find(name).map(|p| p.text_value()).unwrap_or_default()
    }
}

/// Structs, deren Wert eine Property-Liste ist und die dieses Werkzeug lesen kann.
pub fn nested_struct_types() -> &'static [&'static str] {
    &["BlueprintCategoryRecord", "BlueprintSubCategoryRecord"]
}

fn is_nested_struct(name: &str) -> bool {
    nested_struct_types().contains(&name)
}

/// Liest die Objekt-Einleitung eines Datensatzes (Aktoren nennen erst Elternobjekt und Komponenten)
/// und danach die Property-Liste. listStart/listEnd markieren den Bereich der Properties.
pub fn read_object_properties(
    data: &[u8],
    record: &SaveObjectRecord,
    context: &str,
) -> SbpResult<(Vec<SaveProperty>, usize, usize)> {
    let mut io = BinIn::new(data);
    io.seek(record.content_start)?;

    if record.object_type == 1 {
        let _ = io.read_fstring()?; // Ebene des Elternobjekts
        let _ = io.read_fstring()?; // Pfad des Elternobjekts

        let components = io.read_i32()?;

        if !(0..=1_000_000).contains(&components) {
            return Err(SbpError::with(
                t(
                    &format!("{}: unplausibile Komponentenzahl {components} (Offset {}).", context, io.pos() - 4),
                    &format!("{}: implausible component count {components} (offset {}).", context, io.pos() - 4),
                ),
                t(
                    "Vor den Properties eines Aktors stehen Elternobjekt und dessen Komponenten. Ist diese Zahl \
                     unsinnig, ist der Datensatz an dieser Stelle nicht lesbar.",
                    "Before an actor's properties sit its parent object and that parent's components. A senseless \
                     count means the record is unreadable at that point.",
                ),
            ));
        }

        for _ in 0..components {
            let _ = io.read_fstring()?;
            let _ = io.read_fstring()?;
        }
    }

    let _ = io.read_byte()?; // serializationControl (im vollständigen Tag-Modus)

    let list_start = io.pos();
    let properties = read_list(data, &mut io, record.content_end, context)?;
    let list_end = io.pos();

    if list_end > record.content_end {
        return Err(SbpError::with(
            t(
                &format!("{}: Property-Liste reicht bis {list_end}, der Datensatz endet bei {}.", context, record.content_end),
                &format!("{}: property list reaches {list_end} but the record ends at {}.", context, record.content_end),
            ),
            t(
                "Die Properties müssen innerhalb des angegebenen Datensatzes bleiben. Überragt die Liste ihn, \
                 stimmt die angegebene Größe nicht.",
                "The properties must stay inside the stated record. If the list grows past it the stated size is wrong.",
            ),
        ));
    }

    Ok((properties, list_start, list_end))
}

/// Liest Properties bis „None“ (oder bis `stop` erreicht ist).
pub fn read_list(data: &[u8], io: &mut BinIn, stop: usize, context: &str) -> SbpResult<Vec<SaveProperty>> {
    read_list_with_terminator(data, io, stop, context).map(|(properties, _)| properties)
}

/// Liest Properties bis „None“. Der Abschluss-Tag („None“ als FString) kommt als
/// `terminator` heraus: er gehört zum Bereich des Structs, nicht zu seinen Properties.
pub fn read_list_with_terminator(
    data: &[u8],
    io: &mut BinIn,
    stop: usize,
    context: &str,
) -> SbpResult<(Vec<SaveProperty>, Vec<u8>)> {
    let mut list = Vec::new();
    let terminator: Vec<u8>;

    loop {
        if io.pos() >= stop {
            return Err(SbpError::with(
                t(
                    &format!("{}: Property-Liste endet bei {} statt mit „None“ (Grenze {stop}).", context, io.pos()),
                    &format!("{}: property list ends at {} instead of \"None\" (limit {stop}).", context, io.pos()),
                ),
                t(
                    "Jede Property-Liste schließt mit einem leeren Namen. Fehlt er, ist der Spielstand an dieser \
                     Stelle nicht vollständig lesbar.",
                    "Every property list closes with an empty name. Without it the savegame is not readable at that \
                     point.",
                ),
            ));
        }

        let property = read_one(data, io, stop, context)?;

        if property.name == "None" {
            terminator = property.tag_bytes;
            return Ok((list, terminator));
        }

        list.push(property);
    }
}

/// Liest ein Struct (Property-Liste bis „None“) samt Byte-Grenzen und Abschluss-Bytes.
pub fn read_struct(data: &[u8], io: &mut BinIn, stop: usize, context: &str) -> SbpResult<SavePropertyStruct> {
    let start = io.pos();
    let (properties, terminator) = read_list_with_terminator(data, io, stop, context)?;

    Ok(SavePropertyStruct { start, end: io.pos(), properties, trailer_bytes: terminator })
}

fn read_one(data: &[u8], io: &mut BinIn, stop: usize, context: &str) -> SbpResult<SaveProperty> {
    let start = io.pos();
    let name = io.read_fstring()?.text.clone();

    if name == "None" {
        return Ok(SaveProperty {
            name: "None".to_string(),
            type_node: SaveTagNode::new("None", Vec::new()),
            tag_bytes: io.peek_range(start, io.pos())?,
            value_bytes: Vec::new(),
            binary_size_offset: 0,
            binary_size: 0,
            flags: 0,
            start,
            value_start: io.pos(),
            flags_offset: 0,
            elements: None,
            strings: None,
            fields: None,
        });
    }

    let type_node = read_node(io)?;
    let binary_size_offset = io.pos();
    let binary_size = io.read_i32()?;

    if binary_size < 0 || io.pos() + binary_size as usize > stop {
        return Err(SbpError::with(
            t(
                &format!("{}: Property '{}' ({}) hat unplausibile Größe {binary_size} (Grenze {stop}).", context, name, type_node),
                &format!("{}: property '{}' ({}) has implausible size {binary_size} (limit {stop}).", context, name, type_node),
            ),
            t(
                "Jede Property gibt ihre Wertgröße an. Stimmt die nicht, wurde im Spielstand etwas verschoben – \
                 an dieser Stelle darf nichts verändert werden.",
                "Every property states the size of its value. If that is wrong, something was shifted inside the \
                 savegame – nothing may be changed at that point.",
            ),
        ));
    }

    let flags_offset = io.pos();
    let flags = io.read_byte()?;

    if (flags & 0x1) != 0 {
        let _ = io.read_i32()?; // Array-Index
    }

    if (flags & 0x2) != 0 {
        io.skip_bytes(16)?; // Property-GUID
    }

    let value_start = io.pos();
    let value_bytes = io.peek_range(value_start, value_start + binary_size as usize)?;
    io.seek(value_start + binary_size as usize)?;

    let mut property = SaveProperty {
        name,
        type_node,
        tag_bytes: io.peek_range(start, value_start)?,
        value_bytes,
        binary_size_offset,
        binary_size,
        flags,
        start,
        value_start,
        flags_offset,
        elements: None,
        strings: None,
        fields: None,
    };

    // Bekannte Formen zusätzlich parse'n: Struct-Listen und String-Arrays.
    match property.type_node.name.as_str() {
        "StructProperty" if is_nested_struct(&property.struct_name().unwrap_or_default()) => {
            let mut nested = BinIn::new(data);
            nested.seek(value_start)?;
            property.fields = Some(read_list(data, &mut nested, value_start + binary_size as usize, &format!("{context}/{}", property.name))?);
        }

        "ArrayProperty"
            if property.type_node.children.first().is_some_and(|child| child.name == "StructProperty") =>
        {
            let struct_type = property.type_node.children[0].struct_name().unwrap_or_default();

            if is_nested_struct(&struct_type) {
                let mut array = BinIn::new(data);
                array.seek(value_start)?;

                let count = read_checked_count(&mut array, &format!("{context}/{}", property.name))?;
                let mut elements = Vec::with_capacity(count as usize);

                for i in 0..count {
                    let element = read_struct(
                        data,
                        &mut array,
                        value_start + binary_size as usize,
                        &format!("{context}/{}[{i}]", property.name),
                    )?;
                    elements.push(element);
                }

                if array.pos() != value_start + binary_size as usize {
                    return Err(array_mismatch(context, &property.name, array.pos(), value_start + binary_size as usize));
                }

                property.elements = Some(elements);
            }
        }

        "ArrayProperty" if property.type_node.children.first().is_some_and(|child| child.name == "StrProperty") => {
            let mut strings = Vec::new();
            let mut array = BinIn::new(data);
            array.seek(value_start)?;

            let count = read_checked_count(&mut array, &format!("{context}/{}", property.name))?;
            let end = value_start + binary_size as usize;

            for _ in 0..count {
                if array.pos() >= end {
                    return Err(array_mismatch(context, &property.name, array.pos(), end));
                }

                strings.push(array.read_fstring()?);
            }

            if array.pos() != end {
                return Err(array_mismatch(context, &property.name, array.pos(), end));
            }

            property.strings = Some(strings);
        }

        _ => {}
    }

    Ok(property)
}

/// Liest den Typbaum eines Property-Tags (Name + Kinderanzahl + Kinder).
fn read_node(io: &mut BinIn) -> SbpResult<SaveTagNode> {
    let name = io.read_fstring()?.text.clone();
    let children = io.read_i32()?;

    if !(0..=8).contains(&children) {
        return Err(SbpError::with(
            t(
                &format!("Typbaum '{name}': unplausibile Kinderanzahl {children}."),
                &format!("Type tree '{name}': implausible child count {children}."),
            ),
            t(
                "Der Typbaum beschreibt den Typ einer Property (z. B. Array → Struct → Name). Eine unplausibile \
                 Kinderanzahl bedeutet: der Tag ist nicht als vollständiger Tag geschrieben.",
                "The type tree describes the type of a property (array → struct → name). An implausible child count \
                 means the tag is not written in the complete form.",
            ),
        ));
    }

    let mut list = Vec::with_capacity(children as usize);

    for _ in 0..children {
        list.push(read_node(io)?);
    }

    Ok(SaveTagNode::new(name, list))
}

/// Liest die Elementanzahl eines Arrays (Platzhalter für spätere Längenänderungen).
pub fn read_array_count(data: &[u8], value_start: usize) -> SbpResult<i32> {
    if value_start + 4 > data.len() {
        return Err(SbpError::with(
            t(
                &format!("Arraygröße steht bei Offset {value_start}, der Spielstand endet aber früher."),
                &format!("The array count sits at offset {value_start} but the savegame ends earlier."),
            ),
            t(
                "Vor den Elementen steht die Anzahl als int32. Ist dafür kein Platz, ist der Datensatz abgeschnitten.",
                "The count precedes the elements as an int32. Without room for it the record is cut off.",
            ),
        ));
    }

    let count = i32::from_le_bytes([data[value_start], data[value_start + 1], data[value_start + 2], data[value_start + 3]]);

    if !(0..=200_000).contains(&count) {
        return Err(SbpError::with(
            t(
                &format!("Arraygröße {count} unplausibel (Offset {value_start})."),
                &format!("Implausible array size {count} (offset {value_start})."),
            ),
            t(
                "Vor den Elementen steht die Anzahl. Werte im Millionenbereich beschreibt kein Spielstand.",
                "The count precedes the elements. Values in the millions are not written by any savegame.",
            ),
        ));
    }

    Ok(count)
}

fn read_checked_count(io: &mut BinIn, context: &str) -> SbpResult<i32> {
    let count = io.read_i32()?;

    if !(0..=200_000).contains(&count) {
        return Err(SbpError::with(
            t(
                &format!("{context}: Arraygröße {count} unplausibel."),
                &format!("{context}: implausible array size {count}."),
            ),
            t(
                "Vor den Elementen steht die Anzahl. Werte im Millionenbereich beschreibt kein Spielstand.",
                "The count precedes the elements. Values in the millions are not written by any savegame.",
            ),
        ));
    }

    Ok(count)
}

fn array_mismatch(context: &str, name: &str, read: usize, expected: usize) -> SbpError {
    SbpError::with(
        t(
            &format!("{context}/{name}: Array liest bis {read}, angegeben sind {expected} Bytes."),
            &format!("{context}/{name}: array reads to {read}, stated are {expected} bytes."),
        ),
        t(
            "Ein Array zählt seine Elemente vorweg und gibt seine Größe an. Beides muss zusammenpassen – tut es \
             das nicht, ist der Spielstand beschädigt oder fremd verändert.",
            "An array counts its entries first and states its size. Both must match – if they do not the savegame \
             is damaged or changed by someone else.",
        ),
    )
}

/// FString-Rohbytes (inkl. Längenfeld) als Text lesen: > 0 UTF-8, < 0 UTF-16.
pub fn fstring_text(raw: &[u8]) -> String {
    if raw.len() < 4 {
        return String::new();
    }

    let length = i32::from_le_bytes([raw[0], raw[1], raw[2], raw[3]]);

    if length == 0 {
        return String::new();
    }

    if length > 0 {
        // Die abschließende Null gehört zur Länge, nicht zum Text.
        let count = std::cmp::min((length - 1) as usize, raw.len() - 4);

        return String::from_utf8_lossy(&raw[4..4 + count]).into_owned();
    }

    let chars = -length;
    let bytes = std::cmp::min((chars - 1) as usize * 2, raw.len() - 4);

    let units: Vec<u16> = raw[4..4 + bytes]
        .chunks(2)
        .map(|pair| if pair.len() == 2 { u16::from_le_bytes([pair[0], pair[1]]) } else { 0 })
        .collect();

    String::from_utf16_lossy(&units)
}

/// FString-Bytes aus Text, so wie Unreal selbst schreibt: reine ASCII-Namen als UTF-8
/// (positive Länge), Namen mit Umlauten als UTF-16 (negative Länge) – Länge jeweils
/// inklusive abschließender Null.
pub fn fstring_bytes(text: &str) -> Vec<u8> {
    if text.chars().any(|c| c > '\u{7f}') {
        let encoded: Vec<u16> = text.encode_utf16().collect();
        let mut bytes = Vec::with_capacity(4 + encoded.len() * 2 + 2);

        write_i32(&mut bytes, 0, -(text.chars().count() as i32 + 1));

        for unit in encoded {
            bytes.extend_from_slice(&unit.to_le_bytes());
        }

        bytes.extend_from_slice(&0u16.to_le_bytes());
        return bytes;
    }

    let body = text.as_bytes();
    let mut bytes = Vec::with_capacity(4 + body.len() + 1);

    write_i32(&mut bytes, 0, body.len() as i32 + 1);
    bytes.extend_from_slice(body);
    bytes.push(0);
    bytes
}

/// FString-Bytes für einen Text, wobei die Originalbytes des Spielstands genommen werden,
/// solange der Text gleich bleibt. So behalten gespeicherte Namen ihre Kodierung – auch wenn
/// das Spiel sie einmal anders abgelegt hat, als diese Klasse sie neu schreiben würde.
pub fn fstring_bytes_like(text: &str, original: Option<&[u8]>) -> Vec<u8> {
    if let Some(original) = original {
        if fstring_text(original) == text {
            return original.to_vec();
        }
    }

    fstring_bytes(text)
}

fn write_i32(target: &mut Vec<u8>, offset: usize, value: i32) {
    while target.len() < offset + 4 {
        target.push(0);
    }

    let bytes = value.to_le_bytes();

    target[offset] = bytes[0];
    target[offset + 1] = bytes[1];
    target[offset + 2] = bytes[2];
    target[offset + 3] = bytes[3];
}

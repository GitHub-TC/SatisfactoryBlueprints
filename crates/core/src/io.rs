use crate::error::{state_error, SbpError, SbpResult};
use crate::locale::t;

/// Ein FString samt Original-Bytes. Unveränderte Strings werden byte-genau
/// zurückgeschrieben (Länge inkl. abschließender 0x00, wie Unreal es serialisiert).
#[derive(Clone, Debug)]
pub struct RawString {
    pub raw: Vec<u8>,
    pub text: String,
}

impl RawString {
    /// Leeres FString: nur die Längen-Null (4 Bytes).
    pub fn empty() -> Self {
        Self { raw: vec![0, 0, 0, 0], text: String::new() }
    }

    /// Rohbytes ohne das 4-Byte-Längenfeld.
    pub fn payload(&self) -> &[u8] {
        &self.raw[4..]
    }

    /// true, wenn der String als UTF-16 (negative Länge) abgelegt ist.
    pub fn utf16(&self) -> bool {
        i32::from_le_bytes([self.raw[0], self.raw[1], self.raw[2], self.raw[3]]) < 0
    }

    /// Schreibt den String exakt so, wie er gelesen wurde (inkl. 4-Byte-Längenfeld).
    pub fn write(&self, out: &mut BinOut) {
        out.bytes(&self.raw);
    }
}

/// Eine FString-Stelle im Body (Kopfzeile oder Objekt-Blob): Offset des
/// 4-Byte-Längenfelds samt den Rohbytes, wie sie in der Datei stehen.
#[derive(Clone, Debug)]
pub struct StringSite {
    pub offset: usize,
    pub raw: RawString,
}

impl StringSite {
    pub fn text(&self) -> &str {
        &self.raw.text
    }
    pub fn payload_start(&self) -> usize {
        self.offset + 4
    }
    pub fn payload_length(&self) -> usize {
        self.raw.raw.len() - 4
    }
    pub fn utf16(&self) -> bool {
        self.raw.utf16()
    }
}

/// Ein deklariertes Größenfeld im Body: Offset des int32-Felds und der Wertebereich,
/// den es beschreibt.
#[derive(Clone, Copy, Debug)]
pub struct SizeField {
    pub offset: usize,
    pub start: usize,
    pub size: i32,
}

/// Little-Endian-Reader für das Satisfactory-Binary-Format.
pub struct BinIn<'a> {
    data: &'a [u8],
    pub pos: usize,
    /// Optionaler Beobachter: sammelt für jede gelesene FString-Stelle (Offset des
    /// Längenfelds, Rohbytes). Nötig, wenn Strings ihre Länge ändern (Rohr-Umbenennung).
    pub record_strings: bool,
    pub sites: Vec<StringSite>,
}

impl<'a> BinIn<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0, record_strings: false, sites: Vec::new() }
    }

    pub fn length(&self) -> usize {
        self.data.len()
    }

    /// Aktuelle Leseposition.
    pub fn pos(&self) -> usize {
        self.pos
    }

    fn need(&mut self, count: usize) -> SbpResult<()> {
        if self.pos + count > self.data.len() {
            return Err(SbpError::new(t(
                &format!("Datei endet unerwartet: {count} Bytes erwartet bei Offset {} (Datei {} Bytes).", self.pos, self.data.len()),
                &format!("The file ends unexpectedly: {count} bytes expected at offset {} (file {} bytes).", self.pos, self.data.len()),
            )));
        }
        Ok(())
    }

    pub fn read_byte(&mut self) -> SbpResult<u8> {
        self.need(1)?;
        let v = self.data[self.pos];
        self.pos += 1;
        Ok(v)
    }

    pub fn read_bytes(&mut self, count: usize) -> SbpResult<Vec<u8>> {
        self.need(count)?;
        let v = self.data[self.pos..self.pos + count].to_vec();
        self.pos += count;
        Ok(v)
    }

    /// Rohbytes aus dem Bereich [start, end) – zum unveränderten Weiterschreiben von Blöcken.
    pub fn peek_range(&self, start: usize, end: usize) -> SbpResult<Vec<u8>> {
        if start > end || end > self.data.len() {
            return Err(SbpError::new(t(
                &format!("Bereich {start}..{end} liegt außerhalb der Daten ({} Bytes).", self.data.len()),
                &format!("Range {start}..{end} lies outside the data ({} bytes).", self.data.len()),
            )));
        }
        Ok(self.data[start..end].to_vec())
    }

    pub fn read_u16(&mut self) -> SbpResult<u16> {
        self.need(2)?;
        let v = u16::from_le_bytes([self.data[self.pos], self.data[self.pos + 1]]);
        self.pos += 2;
        Ok(v)
    }

    pub fn read_i32(&mut self) -> SbpResult<i32> {
        self.need(4)?;
        let v = i32::from_le_bytes(self.data[self.pos..self.pos + 4].try_into().unwrap());
        self.pos += 4;
        Ok(v)
    }

    pub fn read_u32(&mut self) -> SbpResult<u32> {
        self.need(4)?;
        let v = u32::from_le_bytes(self.data[self.pos..self.pos + 4].try_into().unwrap());
        self.pos += 4;
        Ok(v)
    }

    pub fn read_i64(&mut self) -> SbpResult<i64> {
        self.need(8)?;
        let v = i64::from_le_bytes(self.data[self.pos..self.pos + 8].try_into().unwrap());
        self.pos += 8;
        Ok(v)
    }

    pub fn read_u64(&mut self) -> SbpResult<u64> {
        self.need(8)?;
        let v = u64::from_le_bytes(self.data[self.pos..self.pos + 8].try_into().unwrap());
        self.pos += 8;
        Ok(v)
    }

    pub fn read_f32(&mut self) -> SbpResult<f32> {
        self.need(4)?;
        let v = f32::from_le_bytes(self.data[self.pos..self.pos + 4].try_into().unwrap());
        self.pos += 4;
        Ok(v)
    }

    pub fn read_f64(&mut self) -> SbpResult<f64> {
        self.need(8)?;
        let v = f64::from_le_bytes(self.data[self.pos..self.pos + 8].try_into().unwrap());
        self.pos += 8;
        Ok(v)
    }

    /// Springt eine feste Anzahl Bytes über (unveränderte Blöcke, die nicht interpretiert werden).
    pub fn skip_bytes(&mut self, count: usize) -> SbpResult<()> {
        self.need(count)?;
        self.pos += count;
        Ok(())
    }

    /// Unreal-FString: int32 Länge inkl. NUL.
    /// > 0 = ANSI/UTF-8 (Länge Bytes), < 0 = UTF-16 (|Länge|*2 Bytes), 0 = leer.
    pub fn read_fstring(&mut self) -> SbpResult<RawString> {
        let offset = self.pos;
        let len = self.read_i32()?;
        let length_bytes = len.to_le_bytes().to_vec();

        if len == 0 {
            let s = RawString { raw: length_bytes, text: String::new() };
            if self.record_strings { self.sites.push(StringSite { offset, raw: s.clone() }); }
            return Ok(s);
        }

        let size = if len > 0 { len as usize } else { (len.unsigned_abs() as usize) * 2 };
        let body = self.read_bytes(size)?;

        // Raw enthält auch das Längenfeld: so bleibt beim Zurückschreiben alles byte-genau.
        let mut raw = Vec::with_capacity(4 + size);
        raw.extend_from_slice(&length_bytes);
        raw.extend_from_slice(&body);

        let text = if len > 0 {
            let cut = size.saturating_sub(1);
            String::from_utf8_lossy(&body[..cut]).into_owned()
        } else {
            let cut = (size / 2).saturating_sub(1);
            let units: Vec<u16> = body[..cut * 2].as_chunks::<2>().0.iter().map(|b| u16::from_le_bytes([b[0], b[1]])).collect();
            String::from_utf16_lossy(&units)
        };

        let s = RawString { raw, text };
        if self.record_strings { self.sites.push(StringSite { offset, raw: s.clone() }); }
        Ok(s)
    }

    /// Liest ein FString an einer bestimmten Stelle, ohne die Leseposition zu verändern.
    pub fn peek_fstring(&mut self, offset: usize) -> SbpResult<RawString> {
        let saved = self.pos;
        self.pos = offset;
        let result = self.read_fstring();
        self.pos = saved;
        result
    }

    /// Prüft einen festen Wert (Magische Zahl / Algorithmus-Kennung).
    pub fn expect_u32(&mut self, expected: u32, what: &str) -> SbpResult<u32> {
        let v = self.read_u32()?;
        if v != expected {
            return Err(SbpError::new(t(
                &format!("{what}: erwartet 0x{expected:08X}, gefunden 0x{v:08X} (Offset {}).", self.pos - 4),
                &format!("{what}: expected 0x{expected:08X}, found 0x{v:08X} (offset {}).", self.pos - 4),
            )));
        }
        Ok(v)
    }

    pub fn expect_byte(&mut self, expected: u8, what: &str) -> SbpResult<u8> {
        let v = self.read_byte()?;
        if v != expected {
            return Err(SbpError::new(t(
                &format!("{what}: erwartet {expected}, gefunden {v} (Offset {}).", self.pos - 1),
                &format!("{what}: expected {expected}, found {v} (offset {}).", self.pos - 1),
            )));
        }
        Ok(v)
    }

    /// Prüft einen festen String (z. B. den "ByteProperty"-Abschluss eines EnumProperty-Headers).
    pub fn expect_string(&mut self, expected: &str, what: &str) -> SbpResult<String> {
        let s = self.read_fstring()?;
        if s.text != expected {
            return Err(SbpError::new(t(
                &format!("{what}: erwartet '{expected}', gefunden '{}' (Offset {}).", s.text, self.pos - s.raw.len()),
                &format!("{what}: expected '{expected}', found '{}' (offset {}).", s.text, self.pos - s.raw.len()),
            )));
        }
        Ok(s.text)
    }

    /// Springt zu einer absoluten Position (zum Überspringen unverstandener Werte anhand ihrer propertySize).
    pub fn seek(&mut self, position: usize) -> SbpResult<()> {
        if position > self.data.len() {
            return Err(SbpError::new(t(
                &format!("Sprung nach {position} liegt außerhalb der Daten ({} Bytes).", self.data.len()),
                &format!("Seek to {position} lies outside the data ({} bytes).", self.data.len()),
            )));
        }
        self.pos = position;
        Ok(())
    }

    /// Springt anhand einer deklarierten Größe: Startposition plus Größenangabe.
    /// Eine negative oder über das Dateiende hinausreichende Größe liefert denselben Fehler
    /// wie ein Sprung auf eine ungültige absolute Position.
    pub fn seek_size(&mut self, start: usize, size: i32) -> SbpResult<()> {
        let position = start as i64 + size as i64;
        if position < 0 || position > self.data.len() as i64 {
            return Err(SbpError::new(t(
                &format!("Sprung nach {position} liegt außerhalb der Daten ({} Bytes).", self.data.len()),
                &format!("Seek to {position} lies outside the data ({} bytes).", self.data.len()),
            )));
        }
        self.pos = position as usize;
        Ok(())
    }

    /// Liest die int32-Größenangabe vor einem Block und liefert (Größe, Blockrohbytes).
    pub fn read_sized_block(&mut self) -> SbpResult<(i32, Vec<u8>)> {
        let size = self.read_i32()?;
        if size < 0 {
            return Err(SbpError::new(t(
                &format!("Blockgröße {size} unrealistisch bei Offset {}.", self.pos),
                &format!("Block size {size} unrealistic at offset {}.", self.pos),
            )));
        }
        let bytes = self.read_bytes(size as usize)?;
        Ok((size, bytes))
    }

    /// Fehler, wenn ein Leser ohne Daten aufgerufen würde (entspricht dem C#-Zustandsfehler).
    #[allow(dead_code)]
    pub fn no_buffer() -> SbpError {
        state_error("BinIO liest aus keinem Buffer.", "BinIO is not reading from any buffer.")
    }
}

/// Little-Endian-Writer.
#[derive(Default)]
pub struct BinOut {
    buf: Vec<u8>,
}

impl BinOut {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn length(&self) -> usize {
        self.buf.len()
    }

    pub fn byte(&mut self, v: u8) {
        self.buf.push(v);
    }

    pub fn bytes(&mut self, v: &[u8]) {
        self.buf.extend_from_slice(v);
    }

    pub fn u16(&mut self, v: u16) {
        self.bytes(&v.to_le_bytes());
    }

    pub fn i32(&mut self, v: i32) {
        self.bytes(&v.to_le_bytes());
    }

    pub fn u32(&mut self, v: u32) {
        self.bytes(&v.to_le_bytes());
    }

    pub fn i64(&mut self, v: i64) {
        self.bytes(&v.to_le_bytes());
    }

    pub fn u64(&mut self, v: u64) {
        self.bytes(&v.to_le_bytes());
    }

    pub fn f32(&mut self, v: f32) {
        self.bytes(&v.to_le_bytes());
    }

    pub fn f64(&mut self, v: f64) {
        self.bytes(&v.to_le_bytes());
    }

    pub fn raw(&mut self, s: &RawString) {
        self.bytes(&s.raw);
    }

    /// Schreibt einen String als Unreal-FString (ANSI, Länge inkl. NUL).
    pub fn fstring(&mut self, text: &str) {
        let body = text.as_bytes();
        self.i32(body.len() as i32 + 1);
        self.bytes(body);
        self.byte(0);
    }

    pub fn to_vec(&self) -> Vec<u8> {
        self.buf.clone()
    }

    pub fn into_vec(self) -> Vec<u8> {
        self.buf
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fstring_bytes(text: &str) -> Vec<u8> {
        let mut out = BinOut::new();
        out.fstring(text);
        out.to_vec()
    }

    #[test]
    fn zahlen_in_kleiner_endianfolge() {
        let mut out = BinOut::new();
        out.i32(-2);
        assert_eq!(out.to_vec(), vec![0xFE, 0xFF, 0xFF, 0xFF]);

        let mut out = BinOut::new();
        out.u16(0x1234);
        out.i32(-2);
        out.u32(0xDEAD_BEEF);
        out.i64(-1_000_000_000_000);
        out.u64(1u64 << 40);
        out.f32(1.5);
        out.f64(-2.25);
        let bytes = out.to_vec();
        assert_eq!(bytes.len(), 2 + 4 + 4 + 8 + 8 + 4 + 8);

        let mut reader = BinIn::new(&bytes);
        assert_eq!(reader.read_u16().unwrap(), 0x1234);
        assert_eq!(reader.read_i32().unwrap(), -2);
        assert_eq!(reader.read_u32().unwrap(), 0xDEAD_BEEF);
        assert_eq!(reader.read_i64().unwrap(), -1_000_000_000_000);
        assert_eq!(reader.read_u64().unwrap(), 1u64 << 40);
        assert_eq!(reader.read_f32().unwrap(), 1.5);
        assert_eq!(reader.read_f64().unwrap(), -2.25);
        assert_eq!(reader.pos(), bytes.len());
    }

    #[test]
    fn fstring_byte_genau_gelesen_und_zurueckgeschrieben() {
        let bytes = fstring_bytes("Build_ConveyorBeltMk1");
        // Länge inklusive der abschließenden 0x00 (21 Zeichen + 1).
        assert_eq!(bytes.len(), 4 + 22);
        assert_eq!(&bytes[..4], &[22, 0, 0, 0]);

        let mut reader = BinIn::new(&bytes);
        let text = reader.read_fstring().unwrap();
        assert_eq!(text.text, "Build_ConveyorBeltMk1");
        assert!(!text.utf16());
        assert_eq!(text.payload().len(), 22);

        let mut out = BinOut::new();
        text.write(&mut out);
        assert_eq!(out.to_vec(), bytes);

        // Leerer FString: nur die Längen-Null.
        assert_eq!(RawString::empty().raw, vec![0, 0, 0, 0]);
        assert!(RawString::empty().payload().is_empty());
        let mut reader = BinIn::new(&[0, 0, 0, 0]);
        assert_eq!(reader.read_fstring().unwrap().text, "");
    }

    #[test]
    fn u16_text_mit_negativer_laenge() {
        // Unreal schreibt nicht-ANSI-Text als UTF-16 mit negativer Länge (Einheiten inkl. NUL).
        let mut data: Vec<u8> = Vec::new();
        data.extend((-4i32).to_le_bytes());
        for unit in ['R' as u16, 0x00F6, 'r' as u16, 0] {
            data.extend(unit.to_le_bytes());
        }

        let mut reader = BinIn::new(&data);
        let text = reader.read_fstring().unwrap();
        assert!(text.utf16());
        assert_eq!(text.text, "Rör");
        assert_eq!(text.raw, data);
    }

    #[test]
    fn string_stellen_mit_beobachter() {
        let mut data: Vec<u8> = vec![0xAA, 0xBB];
        data.extend(fstring_bytes("A"));
        data.extend(fstring_bytes("Rohr"));

        let mut reader = BinIn::new(&data);
        reader.record_strings = true;
        reader.skip_bytes(2).unwrap();
        reader.read_fstring().unwrap();
        reader.read_fstring().unwrap();

        assert_eq!(reader.sites.len(), 2);
        assert_eq!(reader.sites[0].offset, 2);
        assert_eq!(reader.sites[0].payload_start(), 6);
        assert_eq!(reader.sites[0].payload_length(), 2); // "A" und die 0x00
        assert_eq!(reader.sites[1].text(), "Rohr");
    }

    #[test]
    fn stellen_lesen_ohne_die_position_zu_verschieben() {
        let bytes = fstring_bytes("Anzeige");
        let mut data: Vec<u8> = vec![0, 0];
        data.extend(bytes.clone());

        let mut reader = BinIn::new(&data);
        reader.skip_bytes(2).unwrap();
        let text = reader.peek_fstring(2).unwrap();
        assert_eq!(text.text, "Anzeige");
        assert_eq!(reader.pos(), 2);
        assert_eq!(reader.peek_range(2, 2 + bytes.len()).unwrap(), bytes);
    }

    #[test]
    fn feste_werte_pruefen() {
        let mut reader = BinIn::new(&[0x78, 0x9C, 0x00, 0x00, 0x03, 2, 0, 0, 0, b'x', 0]);
        assert_eq!(reader.expect_u32(0x0000_9C78, "ZLIB-Kopf").unwrap(), 0x9C78);
        assert_eq!(reader.expect_byte(3, "Algorithmus").unwrap(), 3);
        assert!(reader.expect_string("x", "Kurzer Text").is_ok());

        let mut reader = BinIn::new(&[0x01]);
        assert!(reader.expect_u32(0x1234_5678, "Magische Zahl").is_err());
        assert_eq!(reader.pos(), 0);

        let mut reader = BinIn::new(&[0x01]);
        assert!(reader.expect_byte(7, "Algorithmus").is_err());
    }

    #[test]
    fn ueber_das_dateiende_hinaus_meldet_sich() {
        let _halt = crate::locale::zugriff(); // die Meldung ist zweisprachig

        let mut reader = BinIn::new(&[1, 2, 3]);
        assert_eq!(reader.read_byte().unwrap(), 1);

        let error = reader.read_bytes(4).unwrap_err();
        assert!(error.message.contains("Datei endet unerwartet"));
        assert_eq!(error.kind, crate::error::ErrorKind::Blueprint);
        assert_eq!(reader.pos(), 1);

        let reader = BinIn::new(&[9, 8, 7]);
        assert_eq!(reader.peek_range(1, 3).unwrap(), vec![8u8, 7]);
        assert!(reader.peek_range(2, 5).is_err());
        assert!(reader.peek_range(3, 2).is_err());

        let mut reader = BinIn::new(&[1, 2, 3]);
        reader.seek(3).unwrap();
        assert_eq!(reader.pos(), 3);
        assert!(reader.seek(4).is_err());

        reader.seek_size(1, 2).unwrap();
        assert_eq!(reader.pos(), 3);
        assert!(reader.seek_size(1, -2).is_err());

        let mut out = BinOut::new();
        out.i32(3);
        out.bytes(&[7, 8, 9]);
        let geschrieben = out.to_vec();
        let mut reader = BinIn::new(&geschrieben);
        let (size, block) = reader.read_sized_block().unwrap();
        assert_eq!(size, 3);
        assert_eq!(block, vec![7u8, 8, 9]);

        let mut reader = BinIn::new(&[0xFF, 0xFF, 0xFF, 0xFF]);
        assert!(reader.read_sized_block().is_err());
    }
}

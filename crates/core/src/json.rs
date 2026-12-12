//! Kleiner JSON-Leser und -Schreiber für die Gruppen-Datei.
//!
//! Absichtlich ohne Fremd-Modul: die Gruppen-Datei ist flach (Gruppen, Untergruppen, Namen),
//! und die Schreibweise muss zu der passen, was `System.Text.Json` in der C#-Fassung erzeugt –
//! eingerückt mit zwei Leerzeichen, Umlaute unverändert, sonst nur `"` und `\` escaped.
//! Objecte behalten ihre Reihenfolge, damit eine von Hand nachbearbeitete Datei so bleibt.

use std::fmt::Write as _;

#[derive(Clone, Debug, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    Number(String),
    Str(String),
    Array(Vec<Json>),
    Object(Vec<(String, Json)>),
}

impl Json {
    pub fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Object(entries) => entries.iter().find(|(name, _)| name == key).map(|(_, value)| value),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Json::Str(text) => Some(text),
            _ => None,
        }
    }

    pub fn as_i64(&self) -> Option<i64> {
        match self {
            Json::Number(text) => text.parse::<i64>().ok(),
            _ => None,
        }
    }

    pub fn as_f32(&self) -> Option<f32> {
        match self {
            Json::Number(text) => text.parse::<f32>().ok(),
            _ => None,
        }
    }

    pub fn as_array(&self) -> Option<&[Json]> {
        match self {
            Json::Array(items) => Some(items),
            _ => None,
        }
    }

    pub fn as_object(&self) -> Option<&[(String, Json)]> {
        match self {
            Json::Object(entries) => Some(entries),
            _ => None,
        }
    }
}

/// JSON-Text in einen Wertbaum umwandeln. Fehlertext ist kurz und nennt die Stelle. Eine
/// Byte-Reihenfolge-Markierung am Anfang (die PowerShell beim Schreiben anhängen kann) wird
/// ignoriert, damit Dateien aus beiden Oberflächen lesbar bleiben.
pub fn parse(text: &str) -> Result<Json, String> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let chars: Vec<char> = text.chars().collect();
    let mut reader = Reader { chars, index: 0 };
    reader.skip_whitespace();

    let value = reader.value()?;
    reader.skip_whitespace();

    if reader.index != reader.chars.len() {
        return Err(format!("erwartetes Ende der Datei bei Position {}", reader.index));
    }

    Ok(value)
}

struct Reader {
    chars: Vec<char>,
    index: usize,
}

impl Reader {
    fn peek(&self) -> Option<char> {
        self.chars.get(self.index).copied()
    }

    fn skip_whitespace(&mut self) {
        while let Some(character) = self.peek() {
            if character.is_ascii_whitespace() {
                self.index += 1;
            } else {
                break;
            }
        }
    }

    fn error(&self, what: &str) -> String {
        format!("JSON-Fehler bei Position {}: {}", self.index, what)
    }

    fn value(&mut self) -> Result<Json, String> {
        match self.peek() {
            Some('{') => self.object(),
            Some('[') => self.array(),
            Some('"') => Ok(Json::Str(self.string()?)),
            Some('t') | Some('f') | Some('n') => self.literal(),
            Some(character) if character == '-' || character.is_ascii_digit() => self.number(),
            _ => Err(self.error("unerwartetes Zeichen")),
        }
    }

    fn object(&mut self) -> Result<Json, String> {
        self.index += 1; // '{'
        let mut entries: Vec<(String, Json)> = Vec::new();

        loop {
            self.skip_whitespace();

            if self.peek() == Some('}') {
                self.index += 1;
                return Ok(Json::Object(entries));
            }

            let name = self.string()?;
            self.skip_whitespace();

            if self.peek() != Some(':') {
                return Err(self.error("Doppelpunkt nach dem Feldnamen erwartet"));
            }
            self.index += 1;

            self.skip_whitespace();
            let value = self.value()?;
            entries.push((name, value));

            self.skip_whitespace();
            match self.peek() {
                Some(',') => self.index += 1,
                Some('}') => {
                    self.index += 1;
                    return Ok(Json::Object(entries));
                }
                _ => return Err(self.error("Komma oder \"}\" im Objekt erwartet")),
            }
        }
    }

    fn array(&mut self) -> Result<Json, String> {
        self.index += 1; // '['
        let mut items: Vec<Json> = Vec::new();

        loop {
            self.skip_whitespace();

            if self.peek() == Some(']') {
                self.index += 1;
                return Ok(Json::Array(items));
            }

            items.push(self.value()?);

            self.skip_whitespace();
            match self.peek() {
                Some(',') => self.index += 1,
                Some(']') => {
                    self.index += 1;
                    return Ok(Json::Array(items));
                }
                _ => return Err(self.error("Komma oder \"]\" im Feld erwartet")),
            }
        }
    }

    fn string(&mut self) -> Result<String, String> {
        if self.peek() != Some('"') {
            return Err(self.error("Text in Anführungszeichen erwartet"));
        }
        self.index += 1;

        let mut text = String::new();

        loop {
            let character = match self.peek() {
                Some(character) => character,
                None => return Err(self.error("Textende ohne schließendes Anführungszeichen")),
            };
            self.index += 1;

            match character {
                '"' => return Ok(text),
                '\\' => {
                    let escape = match self.peek() {
                        Some(escape) => escape,
                        None => return Err(self.error("Escape-Sequenz abgebrochen")),
                    };
                    self.index += 1;

                    match escape {
                        '"' => text.push('"'),
                        '\\' => text.push('\\'),
                        '/' => text.push('/'),
                        'b' => text.push('\u{8}'),
                        'f' => text.push('\u{c}'),
                        'n' => text.push('\n'),
                        'r' => text.push('\r'),
                        't' => text.push('\t'),
                        'u' => {
                            let first = self.hex4()?;
                            if (0xD800..=0xDBFF).contains(&first)
                                && self.peek() == Some('\\')
                                && self.chars.get(self.index + 1) == Some(&'u')
                            {
                                self.index += 2;
                                let second = self.hex4()?;
                                let code = 0x10000 + ((first - 0xD800) << 10) + (second - 0xDC00);
                                text.push(char::from_u32(code).unwrap_or('\u{fffd}'));
                            } else {
                                text.push(char::from_u32(first).unwrap_or('\u{fffd}'));
                            }
                        }
                        _ => return Err(self.error("unbekannte Escape-Sequenz")),
                    }
                }
                _ => text.push(character),
            }
        }
    }

    fn hex4(&mut self) -> Result<u32, String> {
        let mut value: u32 = 0;

        for _ in 0..4 {
            let character = match self.peek() {
                Some(character) => character,
                None => return Err(self.error("unvollständige \\u-Sequenz")),
            };
            self.index += 1;

            let digit = match character.to_digit(16) {
                Some(digit) => digit,
                None => return Err(self.error("unbekanntes Hex-Zeichen in \\u-Sequenz")),
            };
            value = value * 16 + digit;
        }

        Ok(value)
    }

    fn number(&mut self) -> Result<Json, String> {
        let start = self.index;

        if self.peek() == Some('-') {
            self.index += 1;
        }

        while let Some(character) = self.peek() {
            if character.is_ascii_digit()
                || character == '.'
                || character == 'e'
                || character == 'E'
                || ((character == '+' || character == '-') && {
                    let previous = self.chars.get(self.index - 1).copied();
                    previous == Some('e') || previous == Some('E')
                })
            {
                self.index += 1;
            } else {
                break;
            }
        }

        let text: String = self.chars[start..self.index].iter().collect();
        if text.is_empty() || text == "-" {
            return Err(self.error("unvollständige Zahl"));
        }

        Ok(Json::Number(text))
    }

    fn literal(&mut self) -> Result<Json, String> {
        for (word, value) in [("true", Json::Bool(true)), ("false", Json::Bool(false)), ("null", Json::Null)] {
            if self.chars[self.index..].starts_with(&word.chars().collect::<Vec<_>>()[..]) {
                self.index += word.len();
                return Ok(value);
            }
        }

        Err(self.error("unerwartetes Zeichen"))
    }
}

/// Text so escaped wie `JavaScriptEncoder.UnsafeRelaxedJsonEscaping`: nur `"` und `\`
/// (und undrucksame Zeichen) werden geschrieben, Umlaute und Sonderzeichen bleiben erhalten.
pub fn escape_into(out: &mut String, text: &str) {
    out.push('"');

    for character in text.chars() {
        match character {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            _ if (character as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", character as u32);
            }
            _ => out.push(character),
        }
    }

    out.push('"');
}

pub fn escape(text: &str) -> String {
    let mut out = String::new();
    escape_into(&mut out, text);
    out
}

/// Zahlen so schreiben, wie .NET sie schreibt: keine überflüssigen Nullen.
pub fn number_text(value: f32) -> String {
    if value.is_finite() && value.fract() == 0.0 {
        return format!("{}", value as i64);
    }

    let text = format!("{}", value);
    text
}

pub fn line_break() -> &'static str {
    if cfg!(windows) {
        "\r\n"
    } else {
        "\n"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_escaped_wie_unsafe_relaxed_json_escaping() {
        // Nur Anführungszeichen, Rückstrich und undrucksame Zeichen werden geschrieben.
        assert_eq!(escape("A\"B\\C"), "\"A\\\"B\\\\C\"");
        assert_eq!(escape("Rohr ohne Anzeige – Ärger ✓ 中文"), "\"Rohr ohne Anzeige – Ärger ✓ 中文\"");
        assert_eq!(escape("Zeile\nTab\tSprung\r"), "\"Zeile\\nTab\\tSprung\\r\"");
        assert_eq!(escape("\u{8}\u{c}\u{1}"), "\"\\b\\f\\u0001\"");
        assert_eq!(escape(""), "\"\"");

        let mut out = String::from("{");
        escape_into(&mut out, "x");
        assert_eq!(out, "{\"x\"");
    }

    #[test]
    fn zahlen_ohne_ueberfluessige_nullen() {
        assert_eq!(number_text(2.0), "2");
        assert_eq!(number_text(-3.0), "-3");
        assert_eq!(number_text(0.0), "0");
        assert_eq!(number_text(2.5), "2.5");
        assert_eq!(number_text(0.1), "0.1");
        assert_eq!(number_text(123456.0), "123456");
    }

    #[test]
    fn flachen_wert_baum_lesen() {
        let value = parse("{\"groups\":[{\"name\":\"Zug/Gleise\",\"blueprints\":[\"A\",\"B\"]}],\"count\":2,\"ratio\":1.5,\"ok\":true,\"none\":null}").unwrap();
        let groups = value.get("groups").unwrap().as_array().unwrap();
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].get("name").unwrap().as_str().unwrap(), "Zug/Gleise");
        assert_eq!(groups[0].get("blueprints").unwrap().as_array().unwrap().len(), 2);
        assert_eq!(value.get("count").unwrap().as_i64().unwrap(), 2);
        assert_eq!(value.get("ratio").unwrap().as_f32().unwrap(), 1.5);
        assert_eq!(value.get("ok").unwrap(), &Json::Bool(true));
        assert_eq!(value.get("none").unwrap(), &Json::Null);
        assert!(value.get("fehlt").is_none());
    }

    #[test]
    fn lesezusatz_und_umlaut_escapes() {
        // Byte-Reihenfolge-Markierung am Dateianfang (PowerShell) wird ignoriert.
        assert_eq!(parse("\u{feff}{\"a\":1}").unwrap().get("a").unwrap().as_i64().unwrap(), 1);
        assert_eq!(parse("\"\\u00c4rger\"").unwrap().as_str().unwrap(), "Ärger");
        assert_eq!(parse("\"Graben\\u2026\"").unwrap().as_str().unwrap(), "Graben…");
        assert_eq!(parse("\"A\\/B\"").unwrap().as_str().unwrap(), "A/B");
        assert_eq!(parse("\"Gr\\u00fc\\u00df\"").unwrap().as_str().unwrap(), "Grüß");

        // Objecte behalten ihre Reihenfolge (Handbearbeitung soll so bleiben).
        match parse("{\"b\":1,\"a\":2}").unwrap() {
            Json::Object(entries) => assert_eq!(entries.iter().map(|(name, _)| name.as_str()).collect::<Vec<_>>(), vec!["b", "a"]),
            other => panic!("Object erwartet, bekommen: {other:?}"),
        }
    }

    #[test]
    fn fehler_nennen_die_stelle() {
        assert!(parse("").is_err());
        assert!(parse("{").is_err());
        assert!(parse("{\"a\":}").is_err());
        assert!(parse("\"ohne ende").is_err());
        assert!(parse("\"\\q\"").is_err());
        assert!(parse("\"\\u12\"").is_err());
        assert!(parse("{\"a\":truex}").is_err());
        assert!(parse("{\"a\":1} extra").is_err());

        // Ein nachgestelltes Komma ist nachgiebig erlaubt: von Hand nachbearbeitete Gruppen-Dateien
        // sollen dadurch nicht unbrauchbar werden.
        assert!(parse("{\"a\":1,}").is_ok());
        assert!(parse("[1,2,]").is_ok());

        // Wichtige Fehler nennen die Position im Text.
        let fehlendes_komma = parse("{\"a\":1 \"b\":2}").unwrap_err();
        assert!(fehlendes_komma.contains("Position"));
        assert!(fehlendes_komma.contains("Komma"));

        let fehlender_doppelpunkt = parse("{\"a\" 1}").unwrap_err();
        assert!(fehlender_doppelpunkt.contains("Doppelpunkt"));
    }

    #[test]
    fn lesen_und_escapen_passen_zusammen() {
        let original = "Gruppe \"Neu\" mit Unterordner\\Unterpfad – Ärger";
        let written = escape(original);
        assert_eq!(parse(&written).unwrap().as_str().unwrap(), original);
    }
}

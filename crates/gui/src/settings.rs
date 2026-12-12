//! Vorgemerkte Eingaben der Oberfläche: beim nächsten Start steht alles wieder so da, wie es
//! verlassen wurde – Sprache, Richtung und Stufe, alle Schalter, Blueprint- und Spielstandpfad,
//! Spaltenfilter, Spaltenbreiten, Fensterlage und -größe sowie die abgewählten Blueprints jedes Ziels.
//!
//! Dasselbe Bild und dieselbe Datei wie `GuiSettings` in `Wpf\UiLanguage.cs` der C#-Fassung:
//! `gui-settings.json` im Einstellordner, camelCase-Feldnamen, damit beide Oberflächen sich
//! dieselben Vorgabens teilen können. Einstellungen sind nur ein Komfort – eine unlesbare Datei
//! wird ignoriert, ein nicht schreibbarer Ordner stört das Programm nicht.

use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

use sbpupdowngrade_core::json::{self, Json};

/// Alles, was die Oberfläche beim nächsten Start wieder vorfinden soll.
pub struct Settings {
    /// „de“ oder „en“ – leer heißt: die Systemsprache nehmen.
    pub language: String,

    pub convert_pipes: bool,
    pub recursive: bool,

    /// Häkchen „Kosten anpassen“ (C#-Feldname `KeepCost`). Der Kern nennt die Umkehrung `keep_cost`.
    pub keep_cost: bool,

    pub update_groups: bool,
    pub dry_run: bool,
    pub in_place: bool,
    pub validate: bool,
    pub overwrite: bool,
    pub downgrade: bool,

    /// Anzahl Stufen (1 bis 6), unabhängig von der Richtung.
    pub stages: i64,

    pub target: String,

    /// Spielstand für die Gruppierung; leer heißt: der neueste Spielstand von selbst suchen.
    pub save_path: String,

    pub window_width: f32,
    pub window_height: f32,

    /// Fensterlage; ein negativer Wert bedeutet „beim nächsten Start mittig setzen“.
    pub window_left: f32,
    pub window_top: f32,

    /// Spaltenfilter: Spaltenschlüssel (zum Beispiel „File“) → Filtertext.
    pub column_filters: HashMap<String, String>,

    /// Spaltenbreiten: Spaltenschlüssel → gezogene Breite in Punkten.
    pub column_widths: HashMap<String, f32>,

    /// Abgewählte Blueprints, gemerkt je Ziel (Ordner- oder Dateipfad), über Starts hinweg.
    pub deselected: HashMap<String, Vec<String>>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            language: String::new(),
            convert_pipes: true,
            recursive: true,
            keep_cost: true,
            update_groups: true,
            dry_run: false,
            in_place: false,
            validate: false,
            overwrite: true,
            downgrade: false,
            stages: 1,
            target: String::new(),
            save_path: String::new(),
            window_width: 0.0,
            window_height: 0.0,
            window_left: -1.0,
            window_top: -1.0,
            column_filters: HashMap::new(),
            column_widths: HashMap::new(),
            deselected: HashMap::new(),
        }
    }
}

impl Settings {
    /// Einstelldatei: auf Windows `%APPDATA%\SbpUpDowngrade`, auf Linux `$XDG_CONFIG_HOME`
    /// (sonst `~/.config`) – genau der Ordner, den auch die C#-Fassung verwendet.
    pub fn path() -> PathBuf {
        let root = match std::env::var("APPDATA") {
            Ok(value) if !value.is_empty() => PathBuf::from(value),
            _ => match std::env::var("XDG_CONFIG_HOME") {
                Ok(value) if !value.is_empty() => PathBuf::from(value),
                _ => PathBuf::from(
                    std::env::var("HOME").unwrap_or_else(|_| ".".to_string()),
                )
                .join(".config"),
            },
        };

        root.join("SbpUpDowngrade").join("gui-settings.json")
    }

    pub fn load() -> Self {
        let text = match fs::read_to_string(Self::path()) {
            Ok(text) => text,
            Err(_) => return Self::default(),
        };

        Self::from_text(&text)
    }

    /// Einstellungen aus dem Text einer Einstelldatei. Eine unlesbare Datei ist kein Fehler: dann
    /// stehen die Standardwerte da. `load` liest die Datei und ruft genau das hier auf.
    pub fn from_text(text: &str) -> Self {
        let root = match json::parse(strip_bom(text)) {
            Ok(root @ Json::Object(_)) => root,
            _ => return Self::default(),
        };

        let mut settings = Self {
            language: string(&root, "language"),
            convert_pipes: boolean(&root, "convertPipes", true),
            recursive: boolean(&root, "recursive", true),
            keep_cost: boolean(&root, "keepCost", true),
            update_groups: boolean(&root, "updateGroups", true),
            dry_run: boolean(&root, "dryRun", false),
            in_place: boolean(&root, "inPlace", false),
            validate: boolean(&root, "validate", false),
            overwrite: boolean(&root, "overwrite", true),
            downgrade: boolean(&root, "downgrade", false),
            stages: number(&root, "stages").unwrap_or(1.0).clamp(1.0, 6.0) as i64,
            target: string(&root, "target"),
            save_path: string(&root, "savePath"),
            window_width: number(&root, "windowWidth").unwrap_or(0.0),
            window_height: number(&root, "windowHeight").unwrap_or(0.0),
            window_left: number(&root, "windowLeft").unwrap_or(-1.0),
            window_top: number(&root, "windowTop").unwrap_or(-1.0),
            ..Self::default()
        };

        if let Some(entries) = root.get("columnFilters").and_then(Json::as_object) {
            for (key, value) in entries {
                if let Some(text) = value.as_str() {
                    settings.column_filters.insert(key.clone(), text.to_string());
                }
            }
        }

        if let Some(entries) = root.get("columnWidths").and_then(Json::as_object) {
            for (key, value) in entries {
                // Die C#-Fassung merkt `{"kind":"pixel","value":…}`; eine nackte Zahl tut es auch.
                let width = match value {
                    Json::Number(_) => number_of(value),
                    Json::Object(_) => number_at(value, "value"),
                    _ => None,
                };

                if let Some(width) = width {
                    if width > 0.0 {
                        settings.column_widths.insert(key.clone(), width);
                    }
                }
            }
        }

        if let Some(entries) = root.get("deselected").and_then(Json::as_object) {
            for (key, value) in entries {
                let names = match value.as_array() {
                    Some(items) => items
                        .iter()
                        .filter_map(Json::as_str)
                        .map(str::to_string)
                        .collect(),
                    None => Vec::new(),
                };

                if !names.is_empty() {
                    settings.deselected.insert(key.clone(), names);
                }
            }
        }

        settings
    }

    /// Datei schreiben – ein nicht schreibbarer Einstellordner darf das Programm nicht stören.
    pub fn save(&self) {
        let path = Self::path();

        if let Some(directory) = path.parent() {
            let _ = fs::create_dir_all(directory);
        }

        let _ = fs::write(&path, self.to_json());
    }

    fn to_json(&self) -> String {
        let mut out = String::from("{");

        let mut pairs: Vec<(String, String)> = vec![
            pair("language", &quoted(&self.language)),
            pair("convertPipes", boolean_text(self.convert_pipes)),
            pair("recursive", boolean_text(self.recursive)),
            pair("keepCost", boolean_text(self.keep_cost)),
            pair("updateGroups", boolean_text(self.update_groups)),
            pair("dryRun", boolean_text(self.dry_run)),
            pair("inPlace", boolean_text(self.in_place)),
            pair("validate", boolean_text(self.validate)),
            pair("overwrite", boolean_text(self.overwrite)),
            pair("downgrade", boolean_text(self.downgrade)),
            pair("stages", &json::number_text(self.stages as f32)),
            pair("target", &quoted(&self.target)),
            pair("savePath", &quoted(&self.save_path)),
            pair("windowWidth", &json::number_text(self.window_width)),
            pair("windowHeight", &json::number_text(self.window_height)),
            pair("windowLeft", &json::number_text(self.window_left)),
            pair("windowTop", &json::number_text(self.window_top)),
            pair("columnFilters", &self.filters_json()),
            pair("columnWidths", &self.widths_json()),
            pair("deselected", &self.deselected_json()),
        ];

        pairs.sort_by(|left, right| left.0.cmp(&right.0));

        for (index, (key, value)) in pairs.iter().enumerate() {
            if index > 0 {
                out.push(',');
            }

            out.push_str(&quoted(key));
            out.push(':');
            out.push_str(value);
        }

        out.push('}');
        out
    }

    fn filters_json(&self) -> String {
        let mut keys: Vec<&String> = self.column_filters.keys().collect();
        keys.sort();

        let mut out = String::from("{");

        for (index, key) in keys.iter().enumerate() {
            if index > 0 {
                out.push(',');
            }

            out.push_str(&quoted(key));
            out.push(':');
            out.push_str(&quoted(&self.column_filters[*key]));
        }

        out.push('}');
        out
    }

    fn widths_json(&self) -> String {
        let mut keys: Vec<&String> = self.column_widths.keys().collect();
        keys.sort();

        let mut out = String::from("{");

        for (index, key) in keys.iter().enumerate() {
            if index > 0 {
                out.push(',');
            }

            out.push_str(&quoted(key));
            out.push(':');

            // Lesebares Gegenstück zur C#-Fassung: `{"kind":"pixel","value":137.5}`.
            let value = self.column_widths[*key];
            out.push('{');
            out.push_str(&quoted("kind"));
            out.push(':');
            out.push_str(&json::escape("pixel"));
            out.push(',');
            out.push_str(&quoted("value"));
            out.push(':');
            out.push_str(&json::number_text(value));
            out.push('}');
        }

        out.push('}');
        out
    }

    fn deselected_json(&self) -> String {
        let mut keys: Vec<&String> = self.deselected.keys().collect();
        keys.sort();

        let mut out = String::from("{");

        for (index, key) in keys.iter().enumerate() {
            if index > 0 {
                out.push(',');
            }

            out.push_str(&quoted(key));
            out.push(':');
            out.push('[');

            for (position, name) in self.deselected[*key].iter().enumerate() {
                if position > 0 {
                    out.push(',');
                }

                out.push_str(&quoted(name));
            }

            out.push(']');
        }

        out.push('}');
        out
    }
}

// ------------------------------------------------------------------ Bausteine

fn pair(key: &str, value: &str) -> (String, String) {
    (key.to_string(), value.to_string())
}

fn quoted(text: &str) -> String {
    json::escape(text)
}

fn boolean_text(value: bool) -> &'static str {
    if value {
        "true"
    } else {
        "false"
    }
}

fn strip_bom(text: &str) -> &str {
    text.strip_prefix('\u{feff}').unwrap_or(text)
}

fn string(root: &Json, key: &str) -> String {
    root.get(key).and_then(Json::as_str).unwrap_or_default().to_string()
}

fn boolean(root: &Json, key: &str, default: bool) -> bool {
    match root.get(key) {
        Some(Json::Bool(value)) => *value,
        _ => default,
    }
}

fn number(root: &Json, key: &str) -> Option<f32> {
    root.get(key).and_then(number_of)
}

fn number_at(value: &Json, key: &str) -> Option<f32> {
    value.get(key).and_then(number_of)
}

fn number_of(value: &Json) -> Option<f32> {
    match value {
        Json::Number(text) => text.parse::<f32>().ok(),
        _ => None,
    }
}


// ------------------------------------------------------------ Prüfen (nur bei `cargo test`)

#[cfg(test)]
mod tests {
    use super::*;

    use sbpupdowngrade_core::json;

    #[test]
    fn standardwerte_der_oberflaeche() {
        let settings = Settings::default();

        assert_eq!(settings.language, "");
        assert!(settings.convert_pipes);
        assert!(settings.recursive);
        assert!(settings.keep_cost);
        assert!(settings.update_groups);
        assert!(!settings.dry_run);
        assert!(!settings.in_place);
        assert!(!settings.validate);
        assert!(settings.overwrite);
        assert!(!settings.downgrade);
        assert_eq!(settings.stages, 1);
        assert_eq!(settings.target, "");
        assert_eq!(settings.save_path, "");
        assert_eq!(settings.window_width, 0.0);
        assert_eq!(settings.window_left, -1.0, "ohne gemerkte Lage wird mittig gesetzt");
        assert!(settings.column_filters.is_empty());
        assert!(settings.column_widths.is_empty());
        assert!(settings.deselected.is_empty());
    }

    #[test]
    fn alles_wird_wieder_gelesen_wie_es_geschrieben_wurde() {
        let mut filter = HashMap::new();
        filter.insert("File".to_string(), "mixer".to_string());
        filter.insert("Group".to_string(), "Produktion / Mixer".to_string());

        let mut breiten = HashMap::new();
        breiten.insert("File".to_string(), 319.5f32);
        breiten.insert("Status".to_string(), 96.0f32);

        let mut abwahlen = HashMap::new();
        abwahlen.insert(
            r"C:\Blueprints".to_string(),
            vec!["Alt 1.sbp".to_string(), "Übertrag „Mixer“.sbp".to_string()],
        );

        let settings = Settings {
            language: "en".to_string(),
            convert_pipes: false,
            recursive: false,
            keep_cost: false,
            update_groups: false,
            dry_run: true,
            in_place: true,
            validate: true,
            overwrite: false,
            downgrade: true,
            stages: 4,
            target: r"C:\Blueprints\Mixer [Mk6]".to_string(),
            save_path: r"\\SERVER\SaveGames\Sample 2026.01.02_0.sav".to_string(),
            window_width: 1375.5,
            window_height: 812.25,
            window_left: 120.0,
            window_top: -1.0,
            column_filters: filter,
            column_widths: breiten,
            deselected: abwahlen,
        };

        let text = settings.to_json();
        let wieder = Settings::from_text(&text);

        assert_eq!(wieder.language, settings.language);
        assert_eq!(wieder.convert_pipes, settings.convert_pipes);
        assert_eq!(wieder.recursive, settings.recursive);
        assert_eq!(wieder.keep_cost, settings.keep_cost);
        assert_eq!(wieder.update_groups, settings.update_groups);
        assert_eq!(wieder.dry_run, settings.dry_run);
        assert_eq!(wieder.in_place, settings.in_place);
        assert_eq!(wieder.validate, settings.validate);
        assert_eq!(wieder.overwrite, settings.overwrite);
        assert_eq!(wieder.downgrade, settings.downgrade);
        assert_eq!(wieder.stages, settings.stages);
        assert_eq!(wieder.target, settings.target, "Rückschrägstriche müssen überleben");
        assert_eq!(wieder.save_path, settings.save_path);
        assert_eq!(wieder.window_width, settings.window_width);
        assert_eq!(wieder.window_height, settings.window_height);
        assert_eq!(wieder.window_left, settings.window_left);
        assert_eq!(wieder.window_top, settings.window_top);
        assert_eq!(wieder.column_filters, settings.column_filters);
        assert_eq!(wieder.column_widths, settings.column_widths);
        assert_eq!(wieder.deselected, settings.deselected, "Umlaute und Anführungszeichen");

        // Noch einmal schreiben: die Datei bleibt gleich, ein zweiter Start ändert nichts.
        assert_eq!(wieder.to_json(), text);
    }

    #[test]
    fn die_datei_ist_gueltiges_json() {
        let settings = Settings::default();
        let root = json::parse(&settings.to_json()).expect("die Einstelldatei muss lesbar sein");

        assert!(root.as_object().is_some(), "oben steht ein Objekt");
        assert!(root.get("language").is_some(), "language fehlt");
        assert!(root.get("columnWidths").is_some(), "columnWidths fehlt");
    }

    #[test]
    fn die_feldnamen_sind_die_der_csharp_fassung() {
        let text = Settings::default().to_json();

        for feld in [
            "\"language\"",
            "\"convertPipes\"",
            "\"recursive\"",
            "\"keepCost\"",
            "\"updateGroups\"",
            "\"dryRun\"",
            "\"inPlace\"",
            "\"validate\"",
            "\"overwrite\"",
            "\"downgrade\"",
            "\"stages\"",
            "\"target\"",
            "\"savePath\"",
            "\"windowWidth\"",
            "\"windowHeight\"",
            "\"windowLeft\"",
            "\"windowTop\"",
            "\"columnFilters\"",
            "\"columnWidths\"",
            "\"deselected\"",
        ] {
            assert!(text.contains(feld), "Feld {feld} fehlt in der Einstelldatei");
        }

        // Die Felder stehen der Reihe nach: zwei Oberflächen schreiben dieselbe Datei gleich.
        let mut schlüssel: Vec<String> = Vec::new();

        for (name, _) in json::parse(&text).unwrap().as_object().unwrap() {
            schlüssel.push(name.clone());
        }

        let mut sortiert = schlüssel.clone();
        sortiert.sort();
        assert_eq!(sortiert, schlüssel, "die Felder stehen nicht in alphabetischer Reihenfolge");
    }

    #[test]
    fn unlesbare_datei_ist_kein_fehler() {
        for text in [
            "",
            "   ",
            "kein JSON",
            "[1,2,3]",
            "{",
            "{\"stages\":",
            "null",
        ] {
            let settings = Settings::from_text(text);
            let default = Settings::default();

            assert_eq!(settings.stages, default.stages, "{text:?}");
            assert_eq!(settings.convert_pipes, default.convert_pipes, "{text:?}");
            assert_eq!(settings.window_top, default.window_top, "{text:?}");
            assert!(settings.column_filters.is_empty(), "{text:?}");
        }
    }

    #[test]
    fn eine_byte_reihenfolge_markierung_wird_ignoriert() {
        let text = format!("\u{feff}{}", Settings::default().to_json());
        let settings = Settings::from_text(&text);

        assert_eq!(settings.stages, 1, "BOM darf die Datei nicht unlesbar machen");
    }

    #[test]
    fn vorgaben_der_csharp_oberflaeche_werden_gelesen() {
        let text = r#"{
  "language": "de",
  "convertPipes": false,
  "recursive": false,
  "keepCost": false,
  "updateGroups": true,
  "dryRun": true,
  "inPlace": false,
  "validate": true,
  "overwrite": false,
  "downgrade": true,
  "stages": 6,
  "target": "T:\\Blueprints",
  "savePath": "T:\\savtest\\sample.sav",
  "windowWidth": 1240,
  "windowHeight": 820,
  "windowLeft": 40,
  "windowTop": 60,
  "columnFilters": { "File": "  Mixer  ", "Belts": "Mk6" },
  "columnWidths": { "File": { "kind": "pixel", "value": 319.5 }, "Status": 96.0, "Group": 0 },
  "deselected": { "T:\\Blueprints": ["Alt 1.sbp", "Alt 2.sbp"], "T:\\Andere": [] }
}"#;

        let settings = Settings::from_text(text);

        assert_eq!(settings.language, "de");
        assert!(!settings.convert_pipes);
        assert!(!settings.recursive);
        assert!(!settings.keep_cost);
        assert!(settings.update_groups);
        assert!(settings.dry_run);
        assert!(settings.validate);
        assert!(!settings.overwrite);
        assert!(settings.downgrade);
        assert_eq!(settings.stages, 6);
        assert_eq!(settings.target, r"T:\Blueprints");
        assert_eq!(settings.window_width, 1240.0);
        assert_eq!(settings.window_top, 60.0);

        assert_eq!(settings.column_filters.len(), 2);
        assert_eq!(settings.column_filters["File"], "  Mixer  ", "der Filtertext bleibt unbeschnitten");

        assert_eq!(settings.column_widths.len(), 2, "nur die Pixelangabe und die nackte Zahl");
        assert_eq!(settings.column_widths["File"], 319.5);
        assert_eq!(settings.column_widths["Status"], 96.0);
        assert!(!settings.column_widths.contains_key("Group"), "eine Breite von 0 wird verworfen");

        assert_eq!(settings.deselected.len(), 1, "eine leere Auswahl wird nicht gemerkt");
        assert_eq!(settings.deselected["T:\\Blueprints"].len(), 2);
    }

    #[test]
    fn stufen_bleiben_zwischen_eins_und_sechs() {
        assert_eq!(Settings::from_text("{\"stages\":0}").stages, 1);
        assert_eq!(Settings::from_text("{\"stages\":-3}").stages, 1);
        assert_eq!(Settings::from_text("{\"stages\":9}").stages, 6);
        assert_eq!(Settings::from_text("{\"stages\":\"drei\"}").stages, 1, "kein Zahlwert zählt als 1");
        assert_eq!(Settings::from_text("{}").stages, 1);
    }

    #[test]
    fn fehlende_felder_bekommen_die_standardwerte() {
        let settings = Settings::from_text("{\"language\":\"en\",\"dryRun\":true}");

        assert_eq!(settings.language, "en");
        assert!(settings.dry_run);
        assert!(settings.convert_pipes, "was nicht dasteht, bleibt an");
        assert!(!settings.validate);
        assert_eq!(settings.window_left, -1.0);
    }

    #[test]
    fn einstelldatei_heisst_gui_settings_json_im_ordner_sbpupdowngrade() {
        let path = Settings::path();

        assert_eq!(path.file_name().unwrap(), "gui-settings.json");
        assert_eq!(path.parent().unwrap().file_name().unwrap(), "SbpUpDowngrade");
    }
}

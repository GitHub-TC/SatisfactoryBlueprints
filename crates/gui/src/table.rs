//! Spaltengerüst und Filterlogik der Ergebnistabelle – dieselbe Ordnung und dieselbe Vergleichs­
//! logik wie `MainWindow.Table.cs` der C#-Fassung: zwölf Spalten, in jeder Spaltenüberschrift ein
//! eigenes Filterfeld, Zahlenvergleiche in den Spalten Objekte, Warnungen und Größe.

use std::collections::HashMap;

use crate::rows::Row;
use crate::strings;

/// Wie die C#-Fassung die Spaltenbreite anfänglich bemisst (XAML-Vorgabe).
pub enum Width {
    /// Auswahlhäkchen: schmale Grundbreite, kein Filterfeld.
    Auto,

    /// Anteil an der verfügbaren Breite – die Sternbreite des XAML.
    Star(f32),

    /// Feste Breite in Punkten.
    Pixels(f32),
}

/// Eine Spalte der Tabelle mit ihren Merkmalen für Filter und Breite (`ColumnSpec` der C#-Fassung).
pub struct ColumnSpec {
    /// Schlüssel, unter dem Filtertext und Breite vorgemerkt werden („File“, „Size“ …).
    pub key: &'static str,

    /// Beschriftungsfeld in der gerade gewählten Sprache.
    pub title: fn() -> String,

    /// Die Auswahlspalte trägt das Häkchen statt eines Filterfelds.
    pub filterable: bool,

    /// Zahlenfilter (Vergleichs­ausdrücke) statt bloßer Textsuche.
    pub numeric: bool,

    pub width: Width,

    /// Engste Breite, auf die die Spalte schrumpfen darf.
    pub min: f32,
}

/// Alle Spalten in Anzeigereihenfolge; die Breiten folgen den XAML-Vorgaben der C#-Fassung.
pub const COLUMNS: [ColumnSpec; 12] = [
    ColumnSpec { key: "Select", title: strings::col_select, filterable: false, numeric: false, width: Width::Auto, min: 48.0 },
    ColumnSpec { key: "File", title: strings::col_file, filterable: true, numeric: false, width: Width::Star(1.3), min: 90.0 },
    ColumnSpec { key: "Group", title: strings::col_group, filterable: true, numeric: false, width: Width::Star(1.1), min: 80.0 },
    ColumnSpec { key: "Belts", title: strings::col_belts, filterable: true, numeric: false, width: Width::Star(1.15), min: 64.0 },
    ColumnSpec { key: "Lifts", title: strings::col_lifts, filterable: true, numeric: false, width: Width::Star(0.7), min: 52.0 },
    ColumnSpec { key: "Pipes", title: strings::col_pipes, filterable: true, numeric: false, width: Width::Star(0.85), min: 52.0 },
    ColumnSpec { key: "Pumps", title: strings::col_pumps, filterable: true, numeric: false, width: Width::Star(0.7), min: 52.0 },
    ColumnSpec { key: "Objects", title: strings::col_objects, filterable: true, numeric: true, width: Width::Pixels(65.0), min: 48.0 },
    ColumnSpec { key: "Size", title: strings::col_size, filterable: true, numeric: true, width: Width::Pixels(70.0), min: 50.0 },
    ColumnSpec { key: "Action", title: strings::col_action, filterable: true, numeric: false, width: Width::Star(1.35), min: 80.0 },
    ColumnSpec { key: "Status", title: strings::col_status, filterable: true, numeric: false, width: Width::Star(1.1), min: 70.0 },
    ColumnSpec { key: "Warnings", title: strings::col_warnings, filterable: true, numeric: true, width: Width::Star(0.55), min: 44.0 },
];

/// Breite, mit der eine Spalte in dieser Bildphase anlegt: geplanter Anfangswert in Punkten,
/// oder `remainder` – die Spalte nimmt, was die anderen übrig lassen (die Dateispalte).
pub struct Planned {
    pub initial: f32,

    /// Die Spalte bekommt den Rest der Tabellenbreite; `initial` ist dann nur ihre Untergrenze.
    pub remainder: bool,

    pub min: f32,
}

/// Spaltenbreiten für diese Bildphase: vorgemerkte Breiten setzen sich durch, die übrigen
/// Sternspalten teilen sich, was nach den festen Spalten übrig bleibt – wie die XAML-Sterne.
pub fn plan_widths(available: f32, saved: &HashMap<String, f32>) -> Vec<Planned> {
    let mut used = 0.0f32;
    let mut star_sum = 0.0f32;

    for spec in &COLUMNS {
        match width_of(spec, saved) {
            Some(width) => used += width,
            None => {
                used += spec.min;

                if let Width::Star(share) = spec.width {
                    star_sum += share;
                }
            }
        }
    }

    let leftover = (available - used).max(0.0);
    let star_sum = star_sum.max(0.001);

    let mut plans = Vec::with_capacity(COLUMNS.len());

    for spec in &COLUMNS {
        let planned = match width_of(spec, saved) {
            Some(width) => Planned { initial: width, remainder: false, min: spec.min },
            None => match spec.width {
                // Die Dateispalte wächst und schrumpft mit dem Fenster – wie die 1,3*-Spalte in WPF.
                Width::Star(_) if spec.key == "File" => Planned { initial: spec.min, remainder: true, min: spec.min },
                Width::Star(share) => Planned {
                    initial: (leftover * share / star_sum).max(spec.min),
                    remainder: false,
                    min: spec.min,
                },
                Width::Pixels(width) => Planned { initial: width, remainder: false, min: spec.min },
                Width::Auto => Planned { initial: 56.0, remainder: false, min: spec.min },
            },
        };

        plans.push(planned);
    }

    plans
}

fn width_of(spec: &ColumnSpec, saved: &HashMap<String, f32>) -> Option<f32> {
    match saved.get(spec.key) {
        Some(&width) if width > 0.0 => Some(width),
        _ => None,
    }
}

// ---------------------------------------------------------------------- Filter

/// Filtertext einer Spalte; leer heißt ungefiltert.
pub fn filter_text(filters: &HashMap<String, String>, key: &str) -> String {
    filters.get(key).map(|text| text.trim().to_string()).unwrap_or_default()
}

/// true, wenn irgendein Filterfeld Text trägt.
pub fn has_filters(filters: &HashMap<String, String>) -> bool {
    COLUMNS
        .iter()
        .filter(|spec| spec.filterable)
        .any(|spec| !filter_text(filters, spec.key).is_empty())
}

/// Eine Zeile passiert den Filter nur, wenn sie in jeder gefilterten Spalte passt.
pub fn matches(filters: &HashMap<String, String>, row: &Row) -> bool {
    for spec in &COLUMNS {
        if !spec.filterable {
            continue;
        }

        let text = filter_text(filters, spec.key);

        if text.is_empty() {
            continue;
        }

        if !matches_key(spec.key, &text, row) {
            return false;
        }
    }

    true
}

fn matches_key(key: &str, text: &str, row: &Row) -> bool {
    match key {
        "File" => contains(&row.file_name, text),
        "Group" => contains(&row.group, text),
        "Belts" => contains(&row.belts, text),
        "Lifts" => contains(&row.lifts, text),
        "Pipes" => contains(&row.pipes, text),
        "Pumps" => contains(&row.pumps, text),
        "Action" => contains(&row.action, text),
        "Status" => contains(&row.status, text),
        "Objects" => numeric_compare(row.objects as f64, text, false)
            .unwrap_or_else(|| contains(&row.objects.to_string(), text)),
        "Warnings" => numeric_compare(row.warning_count as f64, text, false)
            .unwrap_or_else(|| contains(&row.warning_count.to_string(), text)),
        "Size" => numeric_compare(row.size_bytes as f64, text, true)
            .unwrap_or_else(|| contains(&row.size, text)),
        _ => true,
    }
}

fn contains(value: &str, needle: &str) -> bool {
    value.to_lowercase().contains(&needle.to_lowercase())
}

/// Zahlenfilter: Vergleich mit `>`, `<`, `>=`, `<=`, `=` oder `!=`, eine nackte Zahl bedeutet
/// „genau dieser Wert“. Größen vertragen Einheiten („> 48KB“). Kein Zahlenausdruck? Dann wird
/// der Text ganz normal als Textsuche gelesen (None).
fn numeric_compare(value: f64, text: &str, units: bool) -> Option<bool> {
    let mut rest = text.trim().to_string();
    let mut op = "=";

    for candidate in [">=", "<=", "!=", "==", ">", "<", "=", "≥", "≤"] {
        if !rest.starts_with(candidate) {
            continue;
        }

        op = match candidate {
            "==" => "=",
            "≥" => ">=",
            "≤" => "<=",
            other => other,
        };

        rest = rest[candidate.len()..].trim().to_string();
        break;
    }

    let mut scale = 1.0f64;

    if units {
        let upper = rest.to_uppercase();

        for (suffix, factor) in [
            ("KB", 1024.0),
            ("MB", 1024.0 * 1024.0),
            ("GB", 1024.0 * 1024.0 * 1024.0),
            ("B", 1.0),
        ] {
            if !upper.ends_with(suffix) {
                continue;
            }

            scale = factor;
            rest = rest[..rest.len() - suffix.len()].trim().to_string();
            break;
        }
    }

    let target = try_number(&rest)?;

    Some(compare(value, target * scale, op))
}

/// Komma als Dezimaltrennzeichen ist erlaubt – die Zahl selbst folgt immer dem Punkt.
fn try_number(text: &str) -> Option<f64> {
    text.trim().replace(',', ".").parse::<f64>().ok()
}

fn compare(value: f64, target: f64, op: &str) -> bool {
    match op {
        ">" => value > target,
        ">=" => value >= target,
        "<" => value < target,
        "<=" => value <= target,
        "!=" => (value - target).abs() >= 1e-9,
        _ => (value - target).abs() < 1e-9,
    }
}

// ------------------------------------------------------------------- Zusammenfassung

/// Zeilenzähler über der Tabelle: alle Zeilen oder die sichtbar gefilterten.
pub fn filter_summary_text(total: usize, visible: usize) -> String {
    if visible != total {
        return strings::rows_visible().replace("{visible}", &visible.to_string()).replace("{total}", &total.to_string());
    }

    strings::filter_hint()
}


// ------------------------------------------------------------ Prüfen (nur bei `cargo test`)

#[cfg(test)]
mod tests {
    use super::*;

    use crate::rows::{human_size, Row};
    use crate::strings;

    fn filters(einträge: &[(&str, &str)]) -> HashMap<String, String> {
        einträge.iter().map(|(key, text)| (key.to_string(), text.to_string())).collect()
    }

    /// Mustezeile mit allen Werten, an denen die Spaltenfilter gemessen werden.
    fn zeile() -> Row {
        let mut zeile = Row::new("C:\\Blueprints\\4x Mixer Mk6.sbp");
        zeile.group = "Produktion / Mixer".to_string();
        zeile.belts = "Mk5: 2, Mk6: 17".to_string();
        zeile.lifts = "Mk6: 11".to_string();
        zeile.pipes = "Mk2: 76".to_string();
        zeile.pumps = "Mk2: 2".to_string();
        zeile.action = "Belt Mk6".to_string();
        zeile.status = "geschrieben".to_string();
        zeile.size_bytes = 49_618;
        zeile.size = human_size(49_618);
        zeile.objects = 803;
        zeile.warning_count = 2;
        zeile
    }

    fn planned(available: f32, saved: &HashMap<String, f32>) -> HashMap<&'static str, Planned> {
        let pläne = plan_widths(available, saved);
        assert_eq!(pläne.len(), COLUMNS.len());

        COLUMNS
            .iter()
            .zip(pläne)
            .map(|(spec, plan)| (spec.key, plan))
            .collect()
    }

    /// Zwei Breiten müssen im Verhältnis ihrer Sterne stehen (Toleranz wegen Fließkommabreiten).
    fn anteil(wert: f32, erwartung: f32) {
        assert!((wert - erwartung).abs() < 0.001, "Verhaeltnis {wert} statt {erwartung}");
    }

    #[test]
    fn zwoelf_spalten_mit_eigenen_schluesseln() {
        assert_eq!(COLUMNS.len(), 12);

        let mut schlüssel: Vec<&str> = COLUMNS.iter().map(|spec| spec.key).collect();
        schlüssel.sort();
        schlüssel.dedup();
        assert_eq!(schlüssel.len(), COLUMNS.len(), "Spaltenschlüssel kommen doppelt vor");

        assert_eq!(
            COLUMNS.iter().filter(|spec| !spec.filterable).count(),
            1,
            "nur die Auswahlspalte hat kein Filterfeld"
        );
        assert_eq!(
            COLUMNS.iter().filter(|spec| spec.numeric).count(),
            3,
            "Objekte, Größe und Warnungen sind Zahlspalten"
        );

        for spec in &COLUMNS {
            assert!(!(spec.title)().trim().is_empty(), "{}: Spaltentitel ist leer", spec.key);
            assert!(spec.min > 0.0, "{}: Untergrenze der Breite fehlt", spec.key);
        }
    }

    #[test]
    fn vorgemerkte_breiten_setzen_sich_durch() {
        let geplant = planned(
            1240.0,
            &[("File", 319.0), ("Group", 120.5)]
                .iter()
                .map(|(key, value)| (key.to_string(), *value))
                .collect(),
        );

        assert_eq!(geplant["File"].initial, 319.0);
        assert!(!geplant["File"].remainder, "eine gezogene Breite nimmt keinen Rest mehr");
        assert_eq!(geplant["Group"].initial, 120.5);
    }

    #[test]
    fn gemerkte_breite_null_ist_keine_breite() {
        let geplant = planned(
            1240.0,
            &[("File", 0.0)]
                .iter()
                .map(|(key, value)| (key.to_string(), *value))
                .collect(),
        );

        assert!(geplant["File"].remainder, "0 wird ignoriert: die Dateispalte erhält den Rest");
        assert_eq!(geplant["File"].initial, geplant["File"].min);
    }

    #[test]
    fn dateispalte_nimmt_den_rest_der_breite() {
        let geplant = planned(1240.0, &HashMap::new());

        assert!(geplant["File"].remainder);
        assert_eq!(geplant["File"].initial, geplant["File"].min);

        // Die festen Spalten stehen in der XAML-Vorgabe, die Auswahlspalte ist schmal.
        assert_eq!(geplant["Objects"].initial, 65.0);
        assert_eq!(geplant["Size"].initial, 70.0);
        assert_eq!(geplant["Select"].initial, 56.0);
        assert!(!geplant["Select"].remainder);
    }

    #[test]
    fn sternspalten_teilen_den_ueberrest_nach_anteil() {
        let geplant = planned(2000.0, &HashMap::new());

        for spec in &COLUMNS {
            assert!(geplant[spec.key].initial >= spec.min, "{}: unter der Untergrenze", spec.key);
        }

        // Aktion (1,35) und Aufzüge (0,7) müssen sich wie ihre Sterne verhalten.
        anteil(geplant["Action"].initial / geplant["Lifts"].initial, 1.35 / 0.7);
        anteil(geplant["Pipes"].initial / geplant["Pumps"].initial, 0.85 / 0.7);
    }

    #[test]
    fn mindestbreiten_bleiben_heilig() {
        let geplant = planned(240.0, &HashMap::new());

        for spec in &COLUMNS {
            assert!(
                geplant[spec.key].initial >= spec.min,
                "{}: {} statt mindestens {}",
                spec.key,
                geplant[spec.key].initial,
                spec.min
            );
        }
    }

    #[test]
    fn filtertext_trimmt_und_leer_ist_ungefiltert() {
        let texte = filters(&[("File", "  Mixer  "), ("Status", "   ")]);

        assert_eq!(filter_text(&texte, "File"), "Mixer");
        assert_eq!(filter_text(&texte, "Status"), "");
        assert_eq!(filter_text(&texte, "Belange"), "");
        assert!(has_filters(&texte));
    }

    #[test]
    fn ohne_filter_und_filter_nur_in_der_auswahlspalte_zaehlen_nicht() {
        assert!(!has_filters(&filters(&[])));
        assert!(!has_filters(&filters(&[("Select", "ja")])), "die Auswahlspalte hat kein Filterfeld");
        assert!(!has_filters(&filters(&[("File", "   ")])));

        assert!(matches(&HashMap::new(), &zeile()));
        assert!(matches(&filters(&[("Select", "x")]), &zeile()));
    }

    #[test]
    fn textfilter_ignoriert_gross_und_kleinbuchstaben() {
        let zeile = zeile();

        assert!(matches(&filters(&[("File", "mixer")]), &zeile));
        assert!(matches(&filters(&[("File", "MIXER")]), &zeile));
        assert!(matches(&filters(&[("Group", "produktion")]), &zeile));
        assert!(matches(&filters(&[("Belts", "mk5")]), &zeile));
        assert!(matches(&filters(&[("Action", "belt")]), &zeile));

        assert!(!matches(&filters(&[("File", "aufzug")]), &zeile));
        assert!(!matches(&filters(&[("Pumps", "mk1")]), &zeile));
    }

    #[test]
    fn mehrere_filter_muessen_alle_passen() {
        let zeile = zeile();

        assert!(matches(&filters(&[("File", "mixer"), ("Group", "mixer")]), &zeile));
        assert!(!matches(&filters(&[("File", "mixer"), ("Group", "lager")]), &zeile));
    }

    #[test]
    fn zahlenfilter_vergleicht_objekte_und_warnungen() {
        let zeile = zeile();

        assert!(matches(&filters(&[("Objects", "803")]), &zeile), "nackte Zahl bedeutet genau dieser Wert");
        assert!(!matches(&filters(&[("Objects", "800")]), &zeile));
        assert!(matches(&filters(&[("Objects", ">800")]), &zeile));
        assert!(matches(&filters(&[("Objects", ">=803")]), &zeile));
        assert!(matches(&filters(&[("Objects", "<1000")]), &zeile));
        assert!(matches(&filters(&[("Objects", "<=803")]), &zeile));
        assert!(matches(&filters(&[("Objects", ">=803")]), &zeile));
        assert!(matches(&filters(&[("Objects", "!=800")]), &zeile));
        assert!(!matches(&filters(&[("Objects", "!=803")]), &zeile));
        assert!(matches(&filters(&[("Objects", "≥800")]), &zeile), "Unicode-Vergleich muss wirken");
        assert!(matches(&filters(&[("Objects", ">1,5")]), &zeile), "Komma als Dezimaltrennzeichen ist erlaubt");

        assert!(matches(&filters(&[("Warnings", "2")]), &zeile));
        assert!(matches(&filters(&[("Warnings", ">1")]), &zeile));
        assert!(!matches(&filters(&[("Warnings", "0")]), &zeile));
    }

    #[test]
    fn groessenfilter_versteht_einheiten() {
        let zeile = zeile();

        assert!(matches(&filters(&[("Size", ">48KB")]), &zeile), "49 618 B sind mehr als 48 KB");
        assert!(matches(&filters(&[("Size", "> 48 KB")]), &zeile));
        assert!(!matches(&filters(&[("Size", "<48KB")]), &zeile));
        assert!(matches(&filters(&[("Size", "<1MB")]), &zeile));
        assert!(!matches(&filters(&[("Size", ">=1MB")]), &zeile));
        assert!(matches(&filters(&[("Size", ">=1000")]), &zeile), "ohne Einheit sind es Bytes");
        assert!(matches(&filters(&[("Size", "49618B")]), &zeile));
    }

    #[test]
    fn kein_zahlenausdruck_wird_zur_textsuche() {
        let zeile = zeile();

        // "kb" ist keine Zahl: die Spalte wird dann wie Text durchsucht (Größe heißt "48,4 KB").
        assert!(matches(&filters(&[("Size", "kb")]), &zeile));
        assert!(!matches(&filters(&[("Size", "mb")]), &zeile));

        assert!(matches(&filters(&[("Warnings", "2")]), &zeile));
        assert!(!matches(&filters(&[("Warnings", "drei")]), &zeile));
    }

    #[test]
    fn zeilensaehler_ueber_der_tabelle() {
        let _sprache = strings::sprachzugang();

        assert_eq!(filter_summary_text(4, 4), strings::filter_hint());

        let gefiltert = filter_summary_text(4, 2);
        assert!(gefiltert.contains('2'), "{gefiltert}");
        assert!(gefiltert.contains('4'), "{gefiltert}");
        assert_ne!(gefiltert, strings::filter_hint());
    }
}

//! Ansicht einer Blueprint-Zeile in der Ergebnistabelle: Kenzzahlen, geplante Aktion, Status,
//! Warnungen – dasselbe Bild, das `BlueprintRow.cs` der C#-Fassung in die Tabelle legt.
//!
//! Die Zeile aktualisiert sich, sobald der Stapelkern (`BatchItem`) meldet. Ihre Texte kommen
//! fertig aus dem Kern und folgen damit der gerade gewählten Sprache.

use sbpupdowngrade_core::batch::BatchItem;
use sbpupdowngrade_core::edit_pipeline;

use crate::strings;
use crate::theme;

/// Eine Zeile der Ergebnistabelle. Neu gelesene Zeilen sind standardmäßig ausgewählt.
pub struct Row {
    pub path: String,
    pub file_name: String,

    /// Checkbox der Tabelle: nur ausgewählte Blueprints nimmt der Durchlauf mit.
    pub selected: bool,

    /// Gruppe des Blueprints aus der Gruppen-Datei im Blueprint-Ordner („Gruppe / Untergruppe“).
    pub group: String,

    pub belts: String,
    pub lifts: String,
    pub pipes: String,
    pub pumps: String,
    pub action: String,

    /// Kurzer Status für die Tabelle; den langen Text zeigt `status_detail` als Tooltip.
    pub status: String,

    /// Status, Fehler und – wenn vorhanden – die Erklärung dazu.
    pub status_detail: String,

    pub size: String,

    /// Rohe Dateigröße in Bytes – damit die Größenspalte numerisch gefiltert werden kann.
    pub size_bytes: u64,

    pub objects: i64,
    pub warning_count: usize,
    pub warnings: Vec<String>,
    pub status_color: egui::Color32,
}

impl Row {
    /// Zeile für einen Stapel-eintrag anlegen.
    pub fn new(path: &str) -> Self {
        let read = strings::status_read();

        Self {
            path: path.to_string(),
            file_name: edit_pipeline::file_name(path),
            selected: true,
            group: strings::dash(),
            belts: strings::dash(),
            lifts: strings::dash(),
            pipes: strings::dash(),
            pumps: strings::dash(),
            action: strings::dash(),
            status_detail: read.clone(),
            status: read,
            size: strings::dash(),
            size_bytes: 0,
            objects: 0,
            warning_count: 0,
            warnings: Vec::new(),
            status_color: theme::MUTED,
        }
    }

    /// Zeile mit den Werten eines Stapel-eintrags neu setzen.
    pub fn refresh(&mut self, view: &ItemView) {
        self.size_bytes = view.size_bytes;
        self.size = human_size(view.size_bytes);
        self.objects = view.objects;
        self.belts = view.belts.clone();
        self.lifts = view.lifts.clone();
        self.pipes = view.pipes.clone();
        self.pumps = view.pumps.clone();
        self.action = view.action.clone();
        self.status = view.status.clone();
        self.status_detail = view.status_detail.clone();

        self.warnings = view.warnings.clone();
        self.warning_count = view.warnings.len();

        self.status_color = view.status_color;
    }
}

/// Fertig ausgewertete Werte eines Stapel-eintrags – die View, die der Hintergrundfaden der
/// Oberfläche schickt, damit die Tabelle nicht an den Einträgen selbst hängen muss.
pub struct ItemView {
    pub path: String,

    pub size_bytes: u64,
    pub objects: i64,
    pub belts: String,
    pub lifts: String,
    pub pipes: String,
    pub pumps: String,
    pub action: String,

    /// Kurzer Status für die Tabelle; den langen Text zeigt `status_detail` alsTooltip.
    pub status: String,
    pub status_detail: String,
    pub status_color: egui::Color32,

    pub warnings: Vec<String>,

    /// Geplanter/erzielter Ausgabepfad – für die Gruppenspalte nach Umbenennungen.
    pub output: Option<String>,
}

/// Stapel-eintrag in eine View umwandeln (im Hintergrundfaden, direkt am `progress`-Haken).
pub fn view_of(item: &BatchItem) -> ItemView {
    let summary = item.summary.as_ref();

    ItemView {
        path: item.path.clone(),
        size_bytes: item.size_bytes,
        objects: summary.map(|summary| summary.object_count as i64).unwrap_or(0),
        belts: census_of(item, summary.map(|summary| summary.belt_census_text())),
        lifts: census_of(item, summary.map(|summary| summary.lift_census_text())),
        pipes: census_of(item, summary.map(|summary| summary.pipe_census_text())),
        pumps: census_of(item, summary.map(|summary| summary.pump_census_text())),
        action: item.action_text(),
        status: short_status(item),
        status_detail: detail_of(item),
        status_color: color_for(item),
        warnings: item.warnings(),
        output: item.result.as_ref().map(|result| result.output_path.clone()),
    }
}

/// Spaltentext: Kenndaten, Strich wenn es keine gibt, Hinweis wenn das Blueprint nicht lesbar war.
fn census_of(item: &BatchItem, census: Option<String>) -> String {
    match census {
        Some(text) if !text.is_empty() => text,
        _ => {
            if item.error.is_some() {
                strings::no_data()
            } else {
                strings::dash()
            }
        }
    }
}

/// Tooltip-Inhalt: Status, Fehler und die gespeicherte Erklärung („Ursache“).
fn detail_of(item: &BatchItem) -> String {
    match &item.error {
        None => item.status.clone(),
        Some(error) => match &item.error_detail {
            None => format!("{}: {}", item.status, error),
            Some(detail) => format!("{}: {}\n{}: {}", item.status, error, strings::cause(), detail),
        },
    }
}

/// Ein-Wort-Status, damit die Spalte schmal bleiben kann.
fn short_status(item: &BatchItem) -> String {
    if item.error.is_some() {
        return strings::status_failed();
    }

    if item.blocked_by.is_some() {
        return strings::status_skipped();
    }

    let Some(result) = &item.result else {
        return strings::status_read();
    };

    if result.wrote {
        return strings::status_written();
    }

    if result.status.starts_with("--dry-run") {
        return strings::status_dry_run();
    }

    if let Some(plan) = &result.plan {
        if plan.max_mk == 0 && plan.renamed_pipe_strings == 0 {
            return strings::status_unchanged();
        }
    }

    if result.skipped {
        return strings::status_skipped();
    }

    item.status.clone()
}

fn color_for(item: &BatchItem) -> egui::Color32 {
    if item.error.is_some() {
        return theme::ERROR;
    }

    let Some(result) = &item.result else {
        return theme::MUTED;
    };

    if result.wrote {
        return theme::OK;
    }

    if item.blocked_by.is_some() || result.skipped {
        return theme::SKIP;
    }

    if result.status.starts_with("--dry-run") {
        return theme::ACCENT;
    }

    theme::WARN
}

/// Dateigröße so, wie sie in der Tabelle steht: `–`, `N B`, `N KB`, `N MB`.
pub fn human_size(bytes: u64) -> String {
    match bytes {
        0 => strings::dash(),
        1..=1023 => format!("{} B", bytes),
        1024..=1_048_575 => format!("{} KB", sbpupdowngrade_core::locale::compact(bytes as f64 / 1024.0, 1)),
        _ => format!("{} MB", sbpupdowngrade_core::locale::compact(bytes as f64 / (1024.0 * 1024.0), 2)),
    }
}


// ------------------------------------------------------------ Prüfen (nur bei `cargo test`)

#[cfg(test)]
mod tests {
    use super::*;

    use sbpupdowngrade_core::batch::BatchItem;
    use sbpupdowngrade_core::edit_pipeline::EditResult;
    use sbpupdowngrade_core::plan::EditPlan;

    use crate::strings;
    use crate::theme;

    /// Prüft die Zeilenansicht, ohne ein Blueprint zu lesen: ein Stapel-eintrag wird so gebaut,
    /// wie der Stapelkern ihn nach einem Durchlauf liefert.
    fn eintrag(pfad: &str) -> BatchItem {
        BatchItem::new(pfad, 1)
    }

    #[test]
    fn groessenangaben_der_tabelle() {
        let _sprache = strings::sprachzugang();

        assert_eq!(human_size(0), strings::dash());
        assert_eq!(human_size(1), "1 B");
        assert_eq!(human_size(1023), "1023 B");
        assert_eq!(human_size(1024), "1 KB");
        assert_eq!(human_size(49_618), "48,5 KB");
        assert_eq!(human_size(1_048_576), "1 MB");
        assert_eq!(human_size(1_572_864), "1,5 MB");
    }

    #[test]
    fn neue_zeile_startet_ausgewaehlt_ohne_zahlen() {
        let _sprache = strings::sprachzugang();

        let zeile = Row::new("C:\\Blueprints\\4x Mixer Mk6.sbp");

        assert!(zeile.selected, "eine frisch gelesene Zeile muss angekreuzt sein");
        assert_eq!(zeile.file_name, "4x Mixer Mk6.sbp");
        assert_eq!(zeile.group, strings::dash());
        assert_eq!(zeile.belts, strings::dash());
        assert_eq!(zeile.size, strings::dash());
        assert_eq!(zeile.size_bytes, 0);
        assert_eq!(zeile.objects, 0);
        assert_eq!(zeile.status, strings::status_read());
        assert_eq!(zeile.status_detail, strings::status_read());
        assert_eq!(zeile.warning_count, 0);
        assert!(zeile.warnings.is_empty());
        assert_eq!(zeile.status_color, theme::MUTED);
    }

    #[test]
    fn view_eines_eintrags_ohne_ergebnis_zeigt_nur_den_status() {
        let _sprache = strings::sprachzugang();

        let sicht = view_of(&eintrag("C:\\Blueprints\\A.sbp"));

        assert_eq!(sicht.objects, 0);
        assert_eq!(sicht.belts, strings::dash());
        assert_eq!(sicht.lifts, strings::dash());
        assert_eq!(sicht.pipes, strings::dash());
        assert_eq!(sicht.pumps, strings::dash());
        assert_eq!(sicht.status, strings::status_read());
        assert_eq!(sicht.status_detail, strings::status_read());
        assert_eq!(sicht.status_color, theme::MUTED);
        assert!(sicht.warnings.is_empty());
        assert!(sicht.output.is_none());
        assert!(!sicht.action.is_empty(), "die Aktionsspalte bleibt nie leer");
    }

    #[test]
    fn fehler_fuerbt_die_zeile_und_nennt_die_ursache() {
        let _sprache = strings::sprachzugang();

        let mut item = eintrag("C:\\Blueprints\\kaputt.sbp");
        item.error = Some("Body zu kurz".to_string());
        item.error_detail = Some("die Datei ist abgeschnitten".to_string());

        let sicht = view_of(&item);

        assert_eq!(sicht.status, strings::status_failed());
        assert_eq!(sicht.status_color, theme::ERROR);
        assert_eq!(sicht.belts, strings::no_data(), "ohne Kenndaten steht kein Strich da");
        assert_eq!(sicht.pipes, strings::no_data());

        let erwartete_detail = format!(
            "{}: {}\n{}: {}",
            item.status,
            "Body zu kurz",
            strings::cause(),
            "die Datei ist abgeschnitten"
        );

        assert_eq!(sicht.status_detail, erwartete_detail);
    }

    #[test]
    fn erklaerung_eines_fehlers_ist_optional() {
        let _sprache = strings::sprachzugang();

        let mut item = eintrag("C:\\Blueprints\\kaputt.sbp");
        item.error = Some("Lesen fehlgeschlagen".to_string());
        item.error_detail = None;

        let sicht = view_of(&item);

        assert_eq!(
            sicht.status_detail,
            format!("{}: {}", item.status, "Lesen fehlgeschlagen")
        );
    }

    #[test]
    fn gesperrter_eintrag_gilt_als_uebersprungen() {
        let _sprache = strings::sprachzugang();

        let mut item = eintrag("C:\\Blueprints\\A.sbp");
        item.blocked_by = Some("C:\\Blueprints\\A [Mk6].sbp".to_string());

        let sicht = view_of(&item);

        assert_eq!(sicht.status, strings::status_skipped());
        assert_eq!(
            sicht.status_color,
            theme::MUTED,
            "ohne Bearbeitungsfarbe gilt die Zeile wie eine gelesene – wie in der C#-Fassung"
        );

        // Mit einem Ergebnis, das übersprungen meldet, greift die Übersprungen-Farbe.
        let mut ergebnis = EditResult::new("C:\\Blueprints\\A.sbp", "C:\\Blueprints\\A.sbp".to_string());
        ergebnis.skipped = true;
        ergebnis.status = "übersprungen".to_string();
        item.result = Some(ergebnis);

        assert_eq!(view_of(&item).status_color, theme::SKIP);
    }

    #[test]
    fn geschriebenes_ergebnis_zeigt_ausgabepfad_und_farbe() {
        let _sprache = strings::sprachzugang();

        let mut item = eintrag("C:\\Blueprints\\A.sbp");
        let mut ergebnis = EditResult::new("C:\\Blueprints\\A.sbp", "C:\\Blueprints\\A [Mk6].sbp".to_string());
        ergebnis.wrote = true;
        ergebnis.status = "geschrieben".to_string();
        item.result = Some(ergebnis);

        let sicht = view_of(&item);

        assert_eq!(sicht.status, strings::status_written());
        assert_eq!(sicht.status_color, theme::OK);
        assert_eq!(sicht.output.as_deref(), Some("C:\\Blueprints\\A [Mk6].sbp"));
    }

    #[test]
    fn testlauf_zeigt_testlauf_statt_geschrieben() {
        let _sprache = strings::sprachzugang();

        let mut item = eintrag("C:\\Blueprints\\A.sbp");
        let mut ergebnis = EditResult::new("C:\\Blueprints\\A.sbp", "C:\\Blueprints\\A [Mk6].sbp".to_string());
        ergebnis.status = "--dry-run: nichts geschrieben".to_string();
        item.result = Some(ergebnis);

        let sicht = view_of(&item);

        assert_eq!(sicht.status, strings::status_dry_run());
        assert_eq!(sicht.status_color, theme::ACCENT);
    }

    #[test]
    fn ohne_stufen_aendert_sich_nichts() {
        let _sprache = strings::sprachzugang();

        let mut item = eintrag("C:\\Blueprints\\A.sbp");
        let mut ergebnis = EditResult::new("C:\\Blueprints\\A.sbp", "C:\\Blueprints\\A.sbp".to_string());
        ergebnis.plan = Some(EditPlan::new(1, true, true));
        ergebnis.status = "geprueft".to_string();
        item.result = Some(ergebnis);

        let sicht = view_of(&item);

        assert_eq!(sicht.status, strings::status_unchanged());
        assert_eq!(sicht.status_color, theme::WARN);
    }

    #[test]
    fn zeile_uebernimmt_die_sicht() {
        let _sprache = strings::sprachzugang();

        let mut zeile = Row::new("C:\\Blueprints\\A.sbp");
        let mut sicht = view_of(&eintrag("C:\\Blueprints\\A.sbp"));
        sicht.size_bytes = 49_618;
        sicht.objects = 803;
        sicht.belts = "Mk6: 17".to_string();
        sicht.warnings = vec!["Kosten begrenzt".to_string(), "Geometrie fehlt".to_string()];

        zeile.refresh(&sicht);

        assert_eq!(zeile.size_bytes, 49_618);
        assert_eq!(zeile.size, human_size(49_618));
        assert_eq!(zeile.objects, 803);
        assert_eq!(zeile.belts, "Mk6: 17");
        assert_eq!(zeile.warning_count, 2);
        assert_eq!(zeile.warnings.len(), 2);
        assert_eq!(zeile.status_color, sicht.status_color);
        assert!(zeile.selected, "refresh darf die Auswahl nicht verletzen");
    }
}

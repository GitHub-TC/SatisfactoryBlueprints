use std::collections::HashSet;
use std::fs;
use std::path::Path;

use crate::edit_pipeline::{self, EditOptions, EditResult};
use crate::inspector::{self, BlueprintSummary};
use crate::blueprint::Blueprint;
use crate::error::{SbpError, SbpResult};
use crate::locale::t;

/// Optionen einer Stapelverarbeitung über viele Blueprints.
#[derive(Clone, Debug)]
pub struct BatchOptions {
    /// Mark-Stufen nach oben (+) oder unten (−).
    pub delta: i32,

    pub keep_cost: bool,
    pub dry_run: bool,
    pub in_place: bool,
    pub validate: bool,

    /// Das Gegenlese-Ergebnis im Bericht auch ausgeben (Kommandozeile `--validate`,
    /// Oberfläche „Objekte gegenlesen"). Prüfen wird schon durch `validate`.
    pub validate_report: bool,

    /// Rohre und Rohrpumpen (Mk1/Mk2) mit umstellen.
    pub convert_pipes: bool,

    /// Unterordner mit einbeziehen.
    pub recursive: bool,

    /// Bestehende Zieldateien dürfen ersetzt werden. Quelldateien werden nie überschrieben.
    pub allow_overwrite: bool,

    /// Gruppen-Datei im Blueprint-Ordner pflegen: die neue Datei behält die Gruppe der alten.
    pub update_group_file: bool,
}

impl Default for BatchOptions {
    fn default() -> Self {
        Self {
            delta: 1,
            keep_cost: false,
            dry_run: false,
            in_place: false,
            validate: false,
            validate_report: false,
            convert_pipes: true,
            recursive: true,
            allow_overwrite: true,
            update_group_file: true,
        }
    }
}

impl BatchOptions {
    pub fn to_edit_options(&self) -> EditOptions {
        EditOptions {
            delta: self.delta,
            keep_cost: self.keep_cost,
            dry_run: self.dry_run,
            in_place: self.in_place,
            validate: self.validate,
            validate_report: self.validate_report,
            convert_pipes: self.convert_pipes,
            output_path: None,
            allow_overwrite: self.allow_overwrite,
            update_group_file: self.update_group_file,
        }
    }
}

/// Ein Blueprint im Stapel: Pfad, Kenzzahlen, Ergebnis, Warnungen, Fehler.
/// `Clone`, damit die Oberfläche eine Auswahl in den Durchlauf geben kann, während die
/// ungefilterte Vorratsliste erhalten bleibt.
#[derive(Clone, Debug)]
pub struct BatchItem {
    pub path: String,

    pub size_bytes: u64,
    pub summary: Option<BlueprintSummary>,
    pub result: Option<EditResult>,

    /// Wahrgesprungene Bearbeitung, weil sonst eine Quelldatei überschrieben würde.
    pub blocked_by: Option<String>,

    pub done: bool,
    pub error: Option<String>,

    /// Ursache und Abhilfe zu `error`, wenn der Fehler eine Erklärung hat.
    pub error_detail: Option<String>,

    pub status: String,

    /// Stufen, die für diese Datei geplant sind (für die Vorschau vor dem Start).
    pub planned_delta: i32,
}

impl BatchItem {
    pub fn new(path: &str, planned_delta: i32) -> Self {
        Self {
            path: path.to_string(),
            size_bytes: 0,
            summary: None,
            result: None,
            blocked_by: None,
            done: false,
            error: None,
            error_detail: None,
            status: t("gelesen", "read"),
            planned_delta,
        }
    }

    pub fn file_name(&self) -> String {
        edit_pipeline::file_name(&self.path)
    }

    pub fn folder(&self) -> String {
        edit_pipeline::parent_dir(&self.path)
    }

    pub fn warnings(&self) -> Vec<String> {
        self.result.as_ref().map(|result| result.warnings()).unwrap_or_default()
    }

    /// Höchste vorhandene Band-/Aufzugstufe, 0 wenn keine.
    pub fn max_mk(&self) -> i32 {
        self.summary.as_ref().map(|summary| summary.max_mk()).unwrap_or(0)
    }

    /// Was die Bearbeitung tut, z. B. "Belt5→Mk6, Lift6→Mk6".
    pub fn action_text(&self) -> String {
        match &self.result {
            Some(result) => match &result.plan {
                Some(plan) => inspector::describe_targets(plan),
                None => self.describe_action(self.max_mk(), self.planned_delta),
            },
            None => self.describe_action(self.max_mk(), self.planned_delta),
        }
    }

    /// Geplante Aktion allein aus den Kenzzahlen – für die Vorschau vor dem Start.
    pub fn describe_action(&self, max_mk: i32, delta: i32) -> String {
        if max_mk == 0 {
            return t(
                "keine Bänder, Aufzüge, Rohre oder Pumpen",
                "no belts, lifts, pipes or pumps",
            );
        }

        let target = match &self.summary {
            Some(summary) => summary.clamp_target(delta),
            None => crate::belts::clamp_mark(max_mk + delta),
        };
        format!("Mk{max_mk}→Mk{target}")
    }
}

/// Fortschritt während des Einlesens oder Verarbeitens – dieselbe Rolle wie `IProgress<BatchItem>`
/// der C#-Fassung: jede gelesene oder fertiggestellte Datei meldet sich genau einmal.
/// Die Kommandozeile lässt den Haken weg, die Oberfläche hängt ihren Fortschritt daran.
pub type Progress<'a> = &'a dyn Fn(&BatchItem);

/// Abbruchsfrage eines Durchlaufs, wie der `CancellationToken` der C#-Fassung: antwortet sie mit
/// `true`, bricht der Durchlauf ab und der Bericht trägt `cancelled`.
pub type Cancel<'a> = &'a dyn Fn() -> bool;

/// Ergebnis einer Stapelverarbeitung: alle Dateien, Zahlen, Warnungen.
#[derive(Debug, Default)]
pub struct BatchReport {
    pub items: Vec<BatchItem>,
    pub written: i32,
    pub skipped: i32,
    pub failed: i32,
    pub config_copied: i32,
    pub written_bytes: i64,

    /// true, wenn der Durchlauf unterwegs abgebrochen wurde: die übrigen Dateien fehlen dann im Bericht.
    pub cancelled: bool,

    /// true, wenn die Blob-Gegenprobe im Bericht je Datei ausgewiesen wird (`validate_report`).
    /// Ohne diese Flagge wird trotzdem geprüft (siehe `BatchOptions::validate`), nur nicht gemeldet.
    pub report_validation: bool,
}

impl BatchReport {
    pub fn warning_count(&self) -> i32 {
        self.items.iter().map(|item| item.warnings().len() as i32).sum()
    }

    /// Zusammenfassender Text für Protokolldatei oder Anzeigefeld.
    pub fn text(&self) -> String {
        let mut text = String::new();
        text.push_str(&t(
            &format!(
                "Dateien: {} ({} geschrieben, {} übersprungen, {} Fehler)",
                self.items.len(),
                self.written,
                self.skipped,
                self.failed
            ),
            &format!(
                "Files: {} ({} written, {} skipped, {} failed)",
                self.items.len(),
                self.written,
                self.skipped,
                self.failed
            ),
        ));
        text.push('\n');

        for item in &self.items {
            text.push_str(&format!("  {:<34} {}", item.status, item.file_name()));
            if item.result.is_some() {
                text.push_str(&format!("  [{}]", item.action_text()));
            }
            if let Some(error) = &item.error {
                text.push_str(&format!("  – {error}"));
            }
            text.push('\n');

            if let Some(detail) = &item.error_detail {
                text.push_str(&t(&format!("      Ursache: {detail}"), &format!("      Cause: {detail}")));
                text.push('\n');
            }

            for warning in item.warnings() {
                text.push_str(&t(
                    &format!("      Warnung: {warning}"),
                    &format!("      Warning: {warning}"),
                ));
                text.push('\n');
            }

            if let Some(result) = &item.result {
                if result.validation_total > 0
                    && (self.report_validation || !result.validation_problems.is_empty())
                {
                    text.push_str(&t(
                        &format!(
                            "      Blob-Prüfung: {}/{} Objekte byte-genau gelesen",
                            result.validation_clean, result.validation_total
                        ),
                        &format!(
                            "      Blob check: {}/{} objects read byte-exact",
                            result.validation_clean, result.validation_total
                        ),
                    ));
                    text.push('\n');

                    // Eine still laufende Gegenprobe meldet nur, wenn sie etwas findet.
                    for problem in result.validation_problems.iter().take(20) {
                        text.push_str(&format!("      {problem}"));
                        text.push('\n');
                    }
                    if result.validation_problems.len() > 20 {
                        text.push_str(&format!(
                            "      {}",
                            t(
                                &format!("… und {} weitere", result.validation_problems.len() - 20),
                                &format!("... and {} more", result.validation_problems.len() - 20),
                            )
                        ));
                        text.push('\n');
                    }
                }
            }
        }

        text.push_str(&t(
            &format!(
                "Geschrieben: {} Bytes, {} .sbpcfg kopiert, {} Warnungen",
                self.written_bytes,
                self.config_copied,
                self.warning_count()
            ),
            &format!(
                "Written: {} Bytes, {} .sbpcfg copied, {} warnings",
                self.written_bytes,
                self.config_copied,
                self.warning_count()
            ),
        ));
        text.push('\n');
        text
    }
}

/// Alle .sbp eines Ordners; .sbpcfg, Sicherungen (.sbp.bak) und Tempordner bleiben außen vor.
pub fn find_blueprints(directory: &str, recursive: bool) -> SbpResult<Vec<String>> {
    if !Path::new(directory).is_dir() {
        return Err(SbpError::new(t(
            &format!("Verzeichnis nicht gefunden: {directory}"),
            &format!("Directory not found: {directory}"),
        )));
    }

    let mut found: Vec<String> = Vec::new();
    collect_blueprints(Path::new(directory), recursive, &mut found);

    // StringComparer.OrdinalIgnoreCase wie in C#: Vergleich der Kleinschreibung.
    found.sort_by(|a, b| {
        let left = a.to_lowercase();
        let right = b.to_lowercase();
        if left < right {
            std::cmp::Ordering::Less
        } else if left > right {
            std::cmp::Ordering::Greater
        } else {
            std::cmp::Ordering::Equal
        }
    });
    Ok(found)
}

fn collect_blueprints(directory: &Path, recursive: bool, found: &mut Vec<String>) {
    let entries = match fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(_) => return,
    };

    let mut files: Vec<_> = entries.filter_map(|entry| entry.ok()).collect();
    files.sort_by_key(|entry| entry.file_name().to_string_lossy().to_lowercase());

    for entry in files {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();

        if path.is_dir() {
            if recursive && !name.starts_with('.') {
                collect_blueprints(&path, true, found);
            }
            continue;
        }

        if !name.to_lowercase().ends_with(".sbp") {
            continue;
        }
        if is_hidden(&path) {
            continue;
        }
        found.push(path.to_string_lossy().to_string());
    }
}

fn is_hidden(path: &Path) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        match fs::metadata(path) {
            Ok(metadata) => {
                const HIDDEN: u32 = 0x2;
                const SYSTEM: u32 = 0x4;
                let attributes = metadata.file_attributes();
                attributes & (HIDDEN | SYSTEM) != 0
            }
            Err(_) => false,
        }
    }
    #[cfg(not(windows))]
    {
        match path.file_name().and_then(|name| name.to_str()) {
            Some(name) => name.starts_with('.'),
            None => false,
        }
    }
}

/// Liest ein Ziel ein: ein Verzeichnis (alle .sbp) oder eine einzelne .sbp-Datei.
/// Kommandozeile und Oberfläche nutzen genau diesen Eingang – die Oberfläche den mit Fortschritt.
pub fn scan_target(target: &str, options: &BatchOptions) -> SbpResult<Vec<BatchItem>> {
    scan_target_with(target, options, None)
}

/// Liest ein Ziel ein und meldet jede gelesene Datei (`progress`) – für Fortschritt und Tabelle.
pub fn scan_target_with(
    target: &str,
    options: &BatchOptions,
    progress: Option<Progress<'_>>,
) -> SbpResult<Vec<BatchItem>> {
    if Path::new(target).is_dir() {
        return scan_with(target, options, progress);
    }

    if !Path::new(target).is_file() {
        return Err(SbpError::new(t(
            &format!("Datei oder Verzeichnis nicht gefunden: {target}"),
            &format!("File or directory not found: {target}"),
        )));
    }

    let extension = edit_pipeline::file_name(target);
    let extension = extension.rfind('.').map(|at| extension[at..].to_lowercase());
    if extension.as_deref() != Some(".sbp") {
        return Err(SbpError::new(t(
            &format!(
                "'{}' ist keine .sbp-Datei.",
                edit_pipeline::file_name(target)
            ),
            &format!(
                "'{}' is not a .sbp file.",
                edit_pipeline::file_name(target)
            ),
        )));
    }

    let mut item = BatchItem::new(target, options.delta);
    read_into(&mut item);

    if let Some(progress) = progress {
        progress(&item);
    }

    Ok(vec![item])
}

/// Liest eine Datei und füllt die Kenzzahlen; Fehler landen im Eintrag, nicht als Ausnahme.
fn read_into(item: &mut BatchItem) {
    match fs::metadata(&item.path) {
        Ok(metadata) => item.size_bytes = metadata.len(),
        Err(error) => {
            item.error = Some(error.to_string());
            item.error_detail = Some(t(
                "Die Datei ließ sich nicht lesen (gesperrt, defekt oder kein Zugriff).",
                "The file could not be read (locked, damaged, or no access).",
            ));
            item.status = t("Dateifehler", "File error");
            return;
        }
    }

    match Blueprint::load(&item.path) {
        Ok(blueprint) => {
            item.summary = Some(inspector::summarize(&blueprint));
        }
        Err(error) => {
            item.error = Some(error.message.clone());
            item.error_detail = error.explanation.clone();
            item.status = t("Fehler beim Lesen", "Read error");
        }
    }
}

/// Ordner einlesen und je Datei die Kenzzahlen bestimmen – ohne etwas zu schreiben.
pub fn scan(directory: &str, options: &BatchOptions) -> SbpResult<Vec<BatchItem>> {
    scan_with(directory, options, None)
}

/// Dasselbe mit Fortschrittsmeldung: jede fertig gelesene Datei geht einmal an `progress`.
pub fn scan_with(
    directory: &str,
    options: &BatchOptions,
    progress: Option<Progress<'_>>,
) -> SbpResult<Vec<BatchItem>> {
    let mut items: Vec<BatchItem> = Vec::new();

    for path in find_blueprints(directory, options.recursive)? {
        let mut item = BatchItem::new(&path, options.delta);
        read_into(&mut item);

        if let Some(progress) = progress {
            progress(&item);
        }

        items.push(item);
    }

    block_collisions(&mut items, options);
    Ok(items)
}

/// Zwei Eingaben dürfen nicht auf denselben Zielnamen zeigen, und kein Ergebnis darf
/// eine andere Quelldatei überschreiben (z. B. "X.sbp" → "X [Mk6].sbp", wenn genau diese
/// Datei ebenfalls im Stapel liegt).
fn block_collisions(items: &mut [BatchItem], options: &BatchOptions) {
    let sources: HashSet<String> = items
        .iter()
        .map(|item| edit_pipeline::full_path_or_self(&item.path).to_lowercase())
        .collect();

    let mut claimed: HashSet<String> = HashSet::new();

    for item in items.iter_mut() {
        let summary = match &item.summary {
            Some(summary) => summary,
            None => continue,
        };
        if summary.max_mk() == 0 {
            continue;
        }

        let target_mk = summary.clamp_target(options.delta);
        let output = edit_pipeline::derive_output_path(&item.path, target_mk);
        let full_output = edit_pipeline::full_path_or_self(&output).to_lowercase();

        let blocked_by = if sources.contains(&full_output)
            && !edit_pipeline::is_same_file(&full_output, &item.path)
        {
            Some(t(
                "übersprungen (Ziel ist eine andere Quelldatei)",
                "Skipped (target is another source file)",
            ))
        } else if !claimed.insert(full_output.clone()) {
            Some(t(
                "übersprungen (Zielname schon vergeben)",
                "Skipped (target name already taken)",
            ))
        } else {
            None
        };

        if let Some(status) = blocked_by {
            item.blocked_by = Some(edit_pipeline::file_name(&output));
            item.status = status;
        }
    }
}

/// Verarbeitet einen bereits eingelesenen Stapel. Jeder Eintrag bleibt im Bericht erhalten –
/// auch die übersprungenen und die mit Fehler, damit das Protokoll jede Datei zeigt.
pub fn run(items: Vec<BatchItem>, options: &BatchOptions) -> BatchReport {
    run_with(items, options, None, None)
}

/// Dasselbe mit Fortschritt (`progress`) und Abbruchsfrage (`cancel`) – die Oberfläche hängt
/// ihren Fortschrittsbalken und ihren Abbruchknopf daran.
pub fn run_with(
    items: Vec<BatchItem>,
    options: &BatchOptions,
    progress: Option<Progress<'_>>,
    cancel: Option<Cancel<'_>>,
) -> BatchReport {
    let mut report = BatchReport {
        report_validation: options.validate_report,
        ..BatchReport::default()
    };
    let edit_options = options.to_edit_options();

    for mut item in items {
        if cancel.is_some_and(|cancel| cancel()) {
            report.cancelled = true;
            break;
        }

        item.planned_delta = options.delta;

        if item.blocked_by.is_some() {
            item.done = true;
            report.skipped += 1;

            if let Some(progress) = progress {
                progress(&item);
            }

            report.items.push(item);
            continue;
        }

        match edit_pipeline::run(&item.path, &edit_options) {
            Ok(result) => {
                let status = result.status.clone();
                let wrote = result.wrote;
                let written_bytes = result.written_bytes as i64;
                let config_copied = result.config_copied;

                item.result = Some(result);
                item.done = true;
                item.status = status;

                if wrote {
                    report.written += 1;
                    report.written_bytes += written_bytes;
                } else {
                    report.skipped += 1;
                }

                if config_copied {
                    report.config_copied += 1;
                }
            }
            Err(error) => {
                item.error = Some(error.message.clone());
                item.error_detail = error.explanation.clone();
                item.status = t("Fehler", "Error");
                report.failed += 1;
            }
        }

        if let Some(progress) = progress {
            progress(&item);
        }

        report.items.push(item);
    }

    report
}

/// Ordner einlesen und unmittelbar verarbeiten (Protokoll ohne Oberfläche).
pub fn run_directory(directory: &str, options: &BatchOptions) -> SbpResult<BatchReport> {
    Ok(run(scan(directory, options)?, options))
}

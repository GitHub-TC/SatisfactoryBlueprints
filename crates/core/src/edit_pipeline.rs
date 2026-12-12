use std::fs;
use std::path::{Path, PathBuf};

use crate::belt_editor;
use crate::blueprint::Blueprint;
use crate::error::{SbpError, SbpResult};
use crate::inspector::{self, BlueprintSummary};
use crate::locale::t;
use crate::pipe_editor;
use crate::plan::{EditPlan, RecipeEdit};
use crate::save_groups;

/// Was mit einem Blueprint geschehen soll. Dieselben Werte verwendet die Kommandozeile
/// (`--keep-cost`, `--dry-run`, `--in-place`, `--validate`) und die Oberfläche.
#[derive(Clone, Debug)]
pub struct EditOptions {
    /// Mark-Stufen nach oben (+) oder unten (−); begrenzt auf Mk1 … Mk6.
    pub delta: i32,

    /// Kostenliste im Header nicht antasten.
    pub keep_cost: bool,

    /// Nichts schreiben, nur planen.
    pub dry_run: bool,

    /// Blueprint überschreiben statt eine neue Datei anzulegen (Sicherung: .sbp.bak).
    pub in_place: bool,

    /// Geschriebene Datei Objekt für Objekt gegenlesen.
    pub validate: bool,

    /// Das Ergebnis dieser Gegenprobe auch ausgeben (`--validate` der Kommandozeile, Ankreuzfeld
    /// „Objekte gegenlesen" der Oberfläche). Ohne diese Flagge wird geprüft, aber still geprüft.
    pub validate_report: bool,

    /// Fluidleitende Rohre (Mk1/Mk2, mit und ohne Flußanzeige) und Rohrpumpen mit umstellen.
    pub convert_pipes: bool,

    /// Anderer Ausgabepfad; None = Standardname `<name> [MkN].sbp`.
    pub output_path: Option<String>,

    /// Ausgabedatei darf eine bestehende Datei ersetzen.
    pub allow_overwrite: bool,

    /// Gruppen-Datei des Blueprint-Ordners bei der Umbenennung mitschreiben (--no-groups aus).
    pub update_group_file: bool,
}

impl Default for EditOptions {
    fn default() -> Self {
        Self {
            delta: 1,
            keep_cost: false,
            dry_run: false,
            in_place: false,
            validate: false,
            validate_report: false,
            convert_pipes: true,
            output_path: None,
            allow_overwrite: true,
            update_group_file: true,
        }
    }
}

/// Ergebnis einer Bearbeitung – Grundlage für Ausgabe, Protokollierung und Oberfläche.
#[derive(Clone, Debug)]
pub struct EditResult {
    pub input_path: String,
    pub output_path: String,

    pub before: Option<BlueprintSummary>,
    pub after: Option<BlueprintSummary>,
    pub plan: Option<EditPlan>,

    pub swapped_tokens: i32,
    pub kept_tokens: i32,

    /// Wieviele Strings im Body um Rohr- bzw. Pumpennamen umgeschrieben wurden.
    pub renamed_pipe_strings: i32,

    /// Rezeptliste: wie viele Einträge eine neue Stufe bekamen und wie viele Duplikate wegfielen.
    pub recipes: RecipeEdit,

    pub wrote: bool,
    pub skipped: bool,
    pub config_copied: bool,

    /// true, wenn der neue Dateiname in der Gruppen-Datei des Ordners eingetragen wurde.
    pub group_renamed: bool,

    /// Pfad der mitgenommenen .sbpcfg, wenn eine kopiert wurde.
    pub config_path: Option<String>,

    pub written_bytes: usize,
    pub backup_path: Option<String>,

    pub validation_clean: usize,
    pub validation_total: usize,
    pub validation_problems: Vec<String>,

    pub status: String,
}

impl EditResult {
    pub fn new(input_path: &str, output_path: String) -> Self {
        Self {
            input_path: input_path.to_string(),
            output_path,
            before: None,
            after: None,
            plan: None,
            swapped_tokens: 0,
            kept_tokens: 0,
            renamed_pipe_strings: 0,
            recipes: RecipeEdit {
                changed: 0,
                merged: 0,
                total: 0,
            },
            wrote: false,
            skipped: false,
            config_copied: false,
            group_renamed: false,
            config_path: None,
            written_bytes: 0,
            backup_path: None,
            validation_clean: 0,
            validation_total: 0,
            validation_problems: Vec::new(),
            status: String::new(),
        }
    }

    /// Warnungen des Plans (Kostenbegrenzung, fehlende Geometrie …).
    pub fn warnings(&self) -> Vec<String> {
        self.plan.as_ref().map(|plan| plan.warnings.clone()).unwrap_or_default()
    }
}

/// Bearbeitung eines einzelnen Blueprints in der einen erprobten Reihenfolge:
/// Vermessen → Kosten verschieben → Rezepte anpassen → Mark-Zeiger im Body tauschen →
/// schreiben → nachkontrollieren. Kommandozeile, Oberfläche und Stapelverarbeitung rufen
/// ausschließlich diesen Ablauf auf, damit alle denselben Regeln folgen.
pub fn run(input_path: &str, options: &EditOptions) -> SbpResult<EditResult> {
    let mut blueprint = Blueprint::load(input_path)?;
    let before = inspector::summarize(&blueprint);

    let mut plan = belt_editor::plan(&blueprint, options.delta, options.keep_cost, options.convert_pipes)?;

    if options.convert_pipes {
        pipe_editor::plan(&blueprint, &mut plan, options.delta)?;
    }

    let output_path = match &options.output_path {
        Some(path) => path.clone(),
        None => derive_output_path(input_path, plan.max_mk),
    };

    let mut result = EditResult::new(input_path, output_path.clone());
    result.before = Some(before);

    let skip_nothing = plan.max_mk == 0;
    let skip_same_name = !options.in_place && is_same_file(&output_path, input_path);
    let skip_exists = !options.in_place && !options.allow_overwrite && Path::new(&output_path).exists();

    // Kosten, Rezepte und Mark-Zeiger werden – wie in der C#-Fassung – auch dann durchgerechnet,
    // wenn die Datei am Ende nicht geschrieben wird (`--dry-run`, Ziel schon belegt, Name gleich).
    // Die Warnungen und Rezeptzahlen gehören zum Ergebnis und tauchen in der Ausgabe auf.
    if !options.keep_cost {
        belt_editor::apply_cost(&mut blueprint, &mut plan)?;

        if options.convert_pipes {
            pipe_editor::apply_cost(&mut blueprint, &mut plan)?;
        }
    }

    let belt_recipes = belt_editor::rewrite_recipes(&mut blueprint, &plan);
    let pipe_recipes = if options.convert_pipes {
        pipe_editor::rewrite_recipes(&mut blueprint, &plan)
    } else {
        RecipeEdit {
            changed: 0,
            merged: 0,
            total: belt_recipes.total,
        }
    };

    result.recipes = RecipeEdit {
        changed: belt_recipes.changed + pipe_recipes.changed,
        merged: belt_recipes.merged + pipe_recipes.merged,
        total: pipe_recipes.total,
    };

    belt_editor::apply_tokens(&mut blueprint, &mut plan)?;

    if options.convert_pipes {
        result.renamed_pipe_strings = pipe_editor::rename(&mut blueprint, &mut plan)?;
    }

    for (key, value) in &plan.token_hits {
        if key.contains("->") {
            result.swapped_tokens += value;
        } else {
            result.kept_tokens += value;
        }
    }

    // Der fertige Plan gehört zum Ergebnis: Warnungen, Messungen und Kostenverschiebungen liest
    // die Ausgabe ausschließlich daraus.
    result.plan = Some(plan);

    if skip_nothing {
        result.skipped = true;
        result.status = t(
            "keine Bänder, Aufzüge oder Rohre – nichts geändert",
            "no belts, lifts or pipes – nothing changed",
        );
        return Ok(result);
    }

    if options.dry_run {
        result.status = t(
            &format!("--dry-run: würde schreiben nach {}", result.output_path),
            &format!("--dry-run: would write to {}", result.output_path),
        );
        return Ok(result);
    }

    if skip_same_name {
        result.skipped = true;
        result.status = t(
            &format!(
                "Zielname = Eingabename ({}) – Blueprint überspringen",
                file_name(&result.output_path)
            ),
            &format!(
                "output name equals input name ({}) – skipping blueprint",
                file_name(&result.output_path)
            ),
        );
        return Ok(result);
    }

    if skip_exists {
        result.skipped = true;
        result.status = t(
            &format!(
                "Ziel existiert bereits ({}) – überschreiben nicht erlaubt",
                file_name(&result.output_path)
            ),
            &format!(
                "target already exists ({}) – overwriting not allowed",
                file_name(&result.output_path)
            ),
        );
        return Ok(result);
    }

    let data = blueprint.build_file();

    if options.in_place {
        let backup = backup_path(input_path);
        fs::copy(input_path, &backup).map_err(io_error)?;
        fs::write(input_path, &data).map_err(io_error)?;

        result.backup_path = Some(backup.clone());
        result.written_bytes = data.len();
        result.status = t(
            &format!("überschrieben: {input_path} (Sicherung: {})", file_name(&backup)),
            &format!("overwritten: {input_path} (backup: {})", file_name(&backup)),
        );
    } else {
        fs::write(&result.output_path, &data).map_err(io_error)?;

        let config = copy_blueprint_config(input_path, &result.output_path);
        result.config_copied = config.is_some();
        result.config_path = config;
        result.written_bytes = data.len();
        result.status = t(
            &format!("geschrieben: {}", result.output_path),
            &format!("written: {}", result.output_path),
        );
    }

    result.wrote = true;

    if options.update_group_file {
        result.group_renamed = update_group_file(input_path, &result.output_path);
    }

    // Gegenprobe: die geschriebene Datei noch einmal mit dem Parser lesen.
    let written_path = if options.in_place {
        input_path.to_string()
    } else {
        result.output_path.clone()
    };
    let written = Blueprint::load(&written_path)?;
    result.after = Some(inspector::summarize(&written));

    if options.validate {
        let (clean, problems) = written.validate_bodies();
        result.validation_clean = clean;
        result.validation_total = written.objects.len();
        result.validation_problems.extend(problems);
    }

    Ok(result)
}

/// Planungsstufe ohne Schreiben: Vermessen, Kosten berechnen, Body und Header unangetastet.
/// Die Oberfläche zeigt damit vor dem Start an, was passieren würde.
pub fn preview(input_path: &str, options: &EditOptions) -> SbpResult<EditResult> {
    let mut dry = options.clone();
    dry.dry_run = true;
    run(input_path, &dry)
}

/// Dateiname aus Eingabe und höchster Bandstufe, z. B. "4x Mixer Mk6 [Mk6].sbp".
pub fn derive_output_path(input: &str, max_mk: i32) -> String {
    let directory = parent_dir(input);
    let mut name = file_name_without_extension(input);

    name = strip_mark_suffix(&name);

    let file_name = if max_mk > 0 {
        format!("{name} [Mk{max_mk}].sbp")
    } else {
        format!("{name}.sbp")
    };
    if directory.is_empty() {
        file_name
    } else {
        join_path(&directory, &file_name)
    }
}

/// Entfernt eine Mark-Klammer am Namen: `\s*\[Mk\d\]\s*$` (C#-Regex), dann TrimEnd.
fn strip_mark_suffix(name: &str) -> String {
    let trimmed = name.trim_end();
    if trimmed.len() >= 6 {
        let bytes = trimmed.as_bytes();
        let at = trimmed.chars().count() - 5; // "[MkN]"
        let cut = byte_index_of_char(trimmed, at);
        if cut + 5 <= trimmed.len()
            && bytes[cut] == b'['
            && bytes[cut + 1] == b'M'
            && bytes[cut + 2] == b'k'
            && bytes[cut + 3].is_ascii_digit()
            && bytes[cut + 4] == b']'
        {
            return trimmed[..cut].trim_end().to_string();
        }
    }
    trimmed.to_string()
}

fn byte_index_of_char(text: &str, char_index: usize) -> usize {
    text.char_indices()
        .nth(char_index)
        .map(|(byte, _)| byte)
        .unwrap_or(text.len())
}

pub fn backup_path(input: &str) -> String {
    format!("{input}.bak")
}

/// .sbpcfg (Name, Beschreibung, Icon) mit dem neuen Dateinamen daneben legen.
pub fn copy_blueprint_config(input: &str, output_path: &str) -> Option<String> {
    let config_path = change_extension(input, "sbpcfg");
    if !Path::new(&config_path).exists() {
        return None;
    }

    let target = change_extension(output_path, "sbpcfg");
    if is_same_file(&config_path, &target) {
        return None;
    }

    match fs::copy(&config_path, &target) {
        Ok(_) => Some(target),
        Err(_) => None,
    }
}

/// Schreibt den neuen Dateinamen in die Gruppen-Datei desselben Ordners – oder der darüberliegenden
/// Gruppen-Datei, wenn die Blueprints in Unterordnern verteilt sind: Der Eintrag bleibt in seiner
/// Gruppe und bekommt nur den neuen Namen; fehlt er, wird der neue Name einsortiert. Eine fehlende
/// Gruppen-Datei ist kein Fehler – dann gibt es in diesem Ordner keine gespeicherte Gruppierung.
pub fn update_group_file(input_path: &str, output_path: &str) -> bool {
    let directory = parent_dir(&full_path_or_self(input_path));

    let group_file = match save_groups::resolve_group_file(if directory.is_empty() { "." } else { &directory }) {
        Some(path) => path,
        None => return false,
    };

    let old_name = file_name_without_extension(input_path);
    let new_name = file_name_without_extension(output_path);

    if old_name == new_name {
        return false;
    }

    let blueprint_directory = parent_dir(&full_path_or_self(input_path));

    // Eine unlesbare Gruppen-Datei darf die fertige Blueprint-Datei nicht entwerten.
    save_groups::try_rename_entry(
        &group_file,
        &old_name,
        &new_name,
        if blueprint_directory.is_empty() {
            None
        } else {
            Some(&blueprint_directory)
        },
    )
    .unwrap_or_default()
}

/// Identische Pfade, auch wenn einer relativ oder mit anderer Groß-/Kleinschreibung geschrieben ist.
pub fn is_same_file(left: &str, right: &str) -> bool {
    full_path_or_self(left).to_lowercase() == full_path_or_self(right).to_lowercase()
}

/// Absoluter Pfad; schlägt die Normalisierung fehl, bleibt der übergebene Text.
pub fn full_path_or_self(path: &str) -> String {
    match fs::canonicalize(path) {
        Ok(full) => strip_verbatim(&full.to_string_lossy()),
        Err(_) => match std::env::current_dir() {
            Ok(current) => strip_verbatim(&current.join(path).to_string_lossy()),
            Err(_) => path.to_string(),
        },
    }
}

fn strip_verbatim(path: &str) -> String {
    match path.strip_prefix(r"\\?\") {
        Some(stripped) => stripped.to_string(),
        None => path.to_string(),
    }
}

// --------------------------------------------------------------- Pfad-Hilfen (C#-Semantik)

pub fn file_name(path: &str) -> String {
    let trimmed = path.trim_end_matches(['/', '\\']);
    match trimmed.rfind(['/', '\\']) {
        Some(at) => trimmed[at + 1..].to_string(),
        None => trimmed.to_string(),
    }
}

pub fn parent_dir(path: &str) -> String {
    let trimmed = path.trim_end_matches(['/', '\\']);
    match trimmed.rfind(['/', '\\']) {
        Some(at) => trimmed[..at].to_string(),
        None => String::new(),
    }
}

pub fn file_name_without_extension(path: &str) -> String {
    let name = file_name(path);
    match name.rfind('.') {
        Some(at) if at > 0 => name[..at].to_string(),
        _ => name.clone(),
    }
}

pub fn change_extension(path: &str, extension: &str) -> String {
    let stem = file_name_without_extension(path);
    let directory = parent_dir(path);
    let file_name = format!("{stem}.{extension}");
    if directory.is_empty() {
        file_name
    } else {
        join_path(&directory, &file_name)
    }
}

pub fn join_path(directory: &str, file_name: &str) -> String {
    PathBuf::from(directory).join(file_name).to_string_lossy().to_string()
}

pub fn io_error(error: std::io::Error) -> SbpError {
    SbpError::with(
        error.to_string(),
        t(
            "Die Datei konnte nicht gelesen oder geschrieben werden (gesperrt, Pfad zu lang, kein Zugriff).",
            "The file could not be read or written (locked, path too long, no access).",
        ),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ergebnisname_aus_eingabe_und_hoechster_stufe() {
        assert_eq!(derive_output_path("4x Mixer Mk6.sbp", 6), "4x Mixer Mk6 [Mk6].sbp");
        // Ein vorhandener Mark-Zusatz wird ersetzt, nicht angehängt.
        assert_eq!(derive_output_path("4x Mixer Mk6 [Mk2].sbp", 6), "4x Mixer Mk6 [Mk6].sbp");
        assert_eq!(derive_output_path("Ohne Zusatz [Mk9]", 3), "Ohne Zusatz [Mk3].sbp");
        assert_eq!(derive_output_path("Ohne Endung", 0), "Ohne Endung.sbp");
        assert_eq!(
            derive_output_path(&join_path("Ordner", "A.sbp"), 1),
            join_path("Ordner", "A [Mk1].sbp")
        );
    }

    #[test]
    fn mark_klammer_am_namenende_entfernen() {
        assert_eq!(strip_mark_suffix("A [Mk6]"), "A");
        assert_eq!(strip_mark_suffix("A [Mk6]   "), "A");
        assert_eq!(strip_mark_suffix("A  [Mk6]"), "A");
        assert_eq!(strip_mark_suffix("AB[Mk6]"), "AB");
        assert_eq!(strip_mark_suffix("Ärger [Mk6]"), "Ärger");
        // Nicht jedes eckige Ende ist eine Mark-Klammer.
        assert_eq!(strip_mark_suffix("A [Mk12]"), "A [Mk12]");
        assert_eq!(strip_mark_suffix("A [Mk]"), "A [Mk]");
        assert_eq!(strip_mark_suffix("A [mk6]"), "A [mk6]");
        assert_eq!(strip_mark_suffix("A"), "A");
        assert_eq!(strip_mark_suffix("[Mk6]"), "[Mk6]");
    }

    #[test]
    fn pfad_hilfen_wie_in_der_cs_fassung() {
        assert_eq!(file_name("C:\\a\\b.sbp"), "b.sbp");
        assert_eq!(file_name("/a/b/sbp"), "sbp");
        assert_eq!(file_name("C:\\a\\"), "a");
        assert_eq!(file_name("ohne_pfad"), "ohne_pfad");

        assert_eq!(parent_dir("C:\\a\\b.sbp"), "C:\\a");
        assert_eq!(parent_dir("A.sbp"), "");

        assert_eq!(file_name_without_extension("C:\\a\\b.sbp"), "b");
        assert_eq!(file_name_without_extension("A.tar.sbp"), "A.tar");
        assert_eq!(file_name_without_extension(".versteckt"), ".versteckt");

        assert_eq!(change_extension("A.sbp", "sbpcfg"), "A.sbpcfg");
        assert_eq!(
            change_extension(&join_path("Ordner", "A.sbp"), "sbpcfg"),
            join_path("Ordner", "A.sbpcfg")
        );
        assert_eq!(backup_path("A.sbp"), "A.sbp.bak");
        assert_eq!(strip_verbatim(r"\\?\C:\a\b"), r"C:\a\b");
        assert_eq!(strip_verbatim(r"C:\a\b"), r"C:\a\b");
    }

    #[test]
    fn gleiche_datei_auch_relativ_oder_anders_geschrieben() {
        assert!(is_same_file("A.sbp", "a.SBP"));
        assert!(is_same_file("A.sbp", &full_path_or_self("A.sbp")));
        assert!(is_same_file(r"C:\Ordner\A.sbp", r"c:\ordner\a.sbp"));
        assert!(!is_same_file("A.sbp", "B.sbp"));
        assert!(!is_same_file("Ordner/A.sbp", "A.sbp"));
    }
}

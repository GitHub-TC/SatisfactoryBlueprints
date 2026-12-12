//! Kommandozeile: Förderbänder und Förderaufzüge in Satisfactory-Blueprints (.sbp) up- bzw.
//! downgraden, ohne die Blueprints neu zu serialisieren. Arbeitet auf einer Datei oder auf einem
//! ganzen Verzeichnis.
//!
//! Die Reihenfolge der Ausgaben, die Meldungstexte und die Exit-Codes sind mit der C#-Fassung
//! abgestimmt (0 = ok, 1 = Verwendung, 2 = Format- oder Eingabefehler, 3 = Dateifehler,
//! 4 = unerwarteter Fehler), damit beide Programme dieselben Protokolldateien schreiben.

use std::cmp::Ordering;
use std::fs;
use std::panic::{catch_unwind, set_hook, PanicHookInfo};
use std::path::Path;
use std::process::ExitCode;

use sbpupdowngrade_core::belts;
use sbpupdowngrade_core::batch::{self, BatchOptions};
use sbpupdowngrade_core::blueprint::Blueprint;
use sbpupdowngrade_core::edit_pipeline::{self, EditOptions, EditResult};
use sbpupdowngrade_core::error::{ErrorKind, SbpError, SbpResult};
use sbpupdowngrade_core::inspector::{self, BlueprintSummary};
use sbpupdowngrade_core::io::BinIn;
use sbpupdowngrade_core::locale::{self, t};
use sbpupdowngrade_core::object_body::ObjectBody;
use sbpupdowngrade_core::plan::{EditPlan, Measurement, PipeMeasurement};
use sbpupdowngrade_core::save_groups::{self, BlueprintGroupFile};

const USAGE_DE: &str = r#"Verwendung:
  sbpupdowngrade info <datei.sbp|verzeichnis> [--validate] [--verbose] [--dump <n>]
  sbpupdowngrade <datei.sbp> <Delta> [Optionen]
  sbpupdowngrade <verzeichnis> <Delta> [Optionen]      alle Blueprints im Ordner
  sbpupdowngrade groups-extract <verzeichnis> [--save <spielstand>] [-o <gruppen-Datei>]
  sbpupdowngrade groups-sync    <verzeichnis> [-o <gruppen-Datei>]   Dateien neu einsortieren
  sbpupdowngrade groups-apply   <verzeichnis> [--save <spielstand>] [-o <neuer spielstand>]
  sbpupdowngrade groups-list    <verzeichnis>

  Delta      +N = N Mark-Stufen höher (max. Mk6), -N = N Stufen niedriger (min. Mk1)
             auch "M" als Zahl erlaubt, z. B. -M für eine Stufe: -1
Optionen:
  -o, --out <datei>   andere Zieldatei (Standard: <name> [MkN].sbp, N = höchste Bandstufe)
                      bei Verzeichnissen nicht möglich
                      groups-extract: Gruppen-Datei, groups-apply: neuer Spielstand
  --save <datei|ordner>  Spielstand für die Gruppenbefehle
                       (Standard: neueste .sav – zuerst die SaveGames über dem
                       Blueprint-Ordner, dann \Users\<Name>\AppData\Local\FactoryGame\Saved\SaveGames)
  --no-groups            Gruppen-Datei bei der Umwandlung nicht mitschreiben
  --prune-missing        groups-apply: Einträge ohne Bauplan-Datei im Spielstand entfernen
  --keep-cost         Kostenliste im Header unverändert lassen
  --pipes             Rohre und Rohrpumpen Mk1/Mk2 mit umstellen (Standard)
  --no-pipes          Rohre und Rohrpumpen nicht anfassen
  --dry-run           nichts schreiben, nur anzeigen
  --in-place          Blueprints überschreiben (Sicherung: <name>.sbp.bak)
  --validate          Blob-Gegenprobe ausdrucken (Gegenlesen ist bei Schreibläufen Standard)
  --no-validate       Gegenlesen der Objekt-Blobs abschalten (nur bei Schreibläufen)
  --verbose           jedes Band / jeden Aufzug einzeln ausgeben
  --dump <n>          Objekt n Property für Property aufschlüsseln (nur in info)
  --no-recursive      Verzeichnis ohne Unterordner bearbeiten
  --no-overwrite      vorhandene Zieldateien in Ruhe lassen
  --report <datei>    Stapel-Bericht zusätzlich als Datei schreiben (nur <verzeichnis> <Delta>)
  --lang de|en         Sprache der Meldungen (de oder en)
  --version, -V        Fassung des Werkzeugs ausgeben (dieselbe Zahl wie in den Datei-Eigenschaften)

Beispiel:
  sbpupdowngrade "4x Mixer Mk6.sbp" +2
  -> 4x Mixer Mk6 [Mk6].sbp, 4x Mixer Mk6 [Mk6].sbpcfg

  sbpupdowngrade "C:\...\blueprints\<SESSION NAME>" -1 --validate
  -> jeder Blueprint als <name> [Mk1].sbp daneben"#;

const USAGE_EN: &str = r#"Usage:
  sbpupdowngrade info <file.sbp|directory> [--validate] [--verbose] [--dump <n>]
  sbpupdowngrade <file.sbp> <Delta> [options]
  sbpupdowngrade <directory> <Delta> [options]      all blueprints in the folder
  sbpupdowngrade groups-extract <directory> [--save <savegame>] [-o <group file>]
  sbpupdowngrade groups-sync    <directory> [-o <group file>]    file new blueprints in
  sbpupdowngrade groups-apply   <directory> [--save <savegame>] [-o <new savegame>]
  sbpupdowngrade groups-list    <directory>

  Delta      +N = N mark levels higher (max. Mk6), -N = N mark levels lower (min. Mk1)
             "M" as a number is allowed too, e.g. -M for one level: -1
Options:
  -o, --out <file>    another target file (default: <name> [MkN].sbp, N = highest belt mark)
                      not possible for directories
                      groups-extract: group file, groups-apply: new savegame
  --save <file|folder>  savegame for the group commands
                       (default: newest .sav - first the SaveGames above the blueprint
                       folder, then \Users\<name>\AppData\Local\FactoryGame\Saved\SaveGames)
  --no-groups           do not update the group file while converting
  --prune-missing        groups-apply: drop savegame entries without a blueprint file
  --keep-cost         keep the cost list in the header unchanged
  --pipes             also convert Mk1/Mk2 pipes and pipe pumps (default)
  --no-pipes          leave pipes and pipe pumps alone
  --dry-run           write nothing, only show
  --in-place          overwrite blueprints (backup: <name>.sbp.bak)
  --validate          print the re-read result (re-reading is the default for write runs)
  --no-validate       switch off the object-blob re-read (write runs only)
  --verbose           print every belt / lift separately
  --dump <n>          break object n down property by property (info only)
  --no-recursive      process the directory without subfolders
  --no-overwrite      leave existing target files alone
  --report <file>     also write the batch report as a file (only <directory> <Delta>)
  --lang de|en         language of all messages (de or en)
  --version, -V        show the tool version (the same number as in the file properties)

Example:
  sbpupdowngrade "4x Mixer Mk6.sbp" +2
  -> 4x Mixer Mk6 [Mk6].sbp, 4x Mixer Mk6 [Mk6].sbpcfg

  sbpupdowngrade "C:\...\blueprints\<SESSION NAME>" -1 --validate
  -> every blueprint as <name> [Mk1].sbp next to it"#;

fn usage() -> String {
    t(USAGE_DE, USAGE_EN)
}

/// Die Fassung des Werkzeugs: dieselbe Zahl wie in den Datei-Eigenschaften der `.exe`
/// (`FileVersion` / `ProductVersion`, geschrieben von `crates\winres`).
fn fassung() -> String {
    format!("sbpupdowngrade {}", env!("CARGO_PKG_VERSION"))
}

fn main() -> ExitCode {
    locale::detect();

    // Ein Panic ist das, was in der C#-Fassung eine unerwartete Ausnahme ist: meldbar, Exit 4.
    set_hook(Box::new(|info: &PanicHookInfo| {
        eprintln!("{}", t("Unerwarteter Fehler:", "Unexpected error:"));
        eprintln!("{}", t(EXPLANATION_UNEXPECTED, EXPLANATION_UNEXPECTED_EN));

        if std::env::var("SBPUPDOWNGRADE_DEBUG").ok().as_deref() == Some("1") {
            eprintln!("{info}");
        }
    }));

    let args: Vec<String> = std::env::args().skip(1).collect();

    match catch_unwind(|| run(&args)) {
        Ok(Ok(code)) => ExitCode::from(code as u8),
        Ok(Err(error)) => report_error(&error),
        Err(_) => ExitCode::from(4),
    }
}

const EXPLANATION_UNEXPECTED: &str = "Diese Blueprint-Datei hat eine Stelle, die das Werkzeug nicht erwartet hat. \
    Ohne Veränderung weitermachen: Datei eine Ebene höher kopieren und die Kopie bearbeiten. \
    Für die Fehlerdetails die Umgebungsvariable SBPUPDOWNGRADE_DEBUG=1 setzen und erneut starten.";

const EXPLANATION_UNEXPECTED_EN: &str = "This blueprint file has a part the tool did not expect. \
    To continue without changes: copy the file one level up and edit the copy. \
    Set the environment variable SBPUPDOWNGRADE_DEBUG=1 and start again for the error details.";

/// Meldung und Erklärung eines Fehlers – wie die beiden Exception-Zweige der C#-Fassung.
fn report_error(error: &SbpError) -> ExitCode {
    match error.kind {
        ErrorKind::Blueprint => {
            eprintln!("{}", t(&format!("Fehler: {}", error.message), &format!("Error: {}", error.message)));
            write_explanation(error.explanation.as_deref());
            ExitCode::from(2)
        }
        ErrorKind::File => {
            eprintln!("{}", t(&format!("Dateifehler: {}", error.message), &format!("File error: {}", error.message)));
            write_explanation(Some(&t(
                "Die Datei konnte nicht gelesen oder geschrieben werden: Pfad prüfen, Datei schließen (Spiel/Editor) \
                 und erneut versuchen.",
                "The file could not be read or written: check the path, close the file (game/editor) and try again.",
            )));
            ExitCode::from(3)
        }
    }
}

/// Erklärung zu einer Fehlermeldung, eingerückt und gebrochen, damit sie lesbar bleibt.
fn write_explanation(explanation: Option<&str>) {
    let explanation = match explanation {
        Some(explanation) if !explanation.trim().is_empty() => explanation,
        _ => return,
    };

    const WIDTH: usize = 92;

    for paragraph in explanation.split('\n') {
        let mut line = String::from("       ");

        for word in paragraph.split(' ').filter(|word| !word.is_empty()) {
            if line.chars().count() > 7 && line.chars().count() + word.chars().count() + 1 > WIDTH {
                eprintln!("{line}");
                line = String::from("       ");
            }

            if !line.ends_with(' ') {
                line.push(' ');
            }
            line.push_str(word);
        }

        eprintln!("{}", line.trim_end());
    }
}

/// Einige Ausgabeflaggen neben den Bearbeitungsoptionen.
struct Flags {
    edit: EditOptions,
    info: bool,
    verbose: bool,
    recursive: bool,
    dump_index: i32,

    /// „groups-extract“, „groups-apply“ oder „groups-list“, sonst None.
    groups_verb: Option<String>,

    /// Spielstand für die Gruppenbefehle (--save).
    save_path: Option<String>,

    /// Spielstand-Einträge ohne Bauplan-Datei beim Einspielen entfernen (--prune-missing).
    /// Spielstand-Einträge ohne Bauplan-Datei beim Einspielen entfernen (--prune-missing).
    prune_missing: bool,

    /// Stapel-Bericht zusätzlich als Datei schreiben (--report <datei>, nur bei Verzeichnissen).
    report_path: Option<String>,
}

/// Gegenlesen der geschriebenen Objekt-Blobs: bei Schreibläufen Standard. `--validate` verlangt
/// zusätzlich die Meldung, `--no-validate` schaltet das Gegenlesen ab – zuletzt gesetztes Flag gewinnt.
/// Ausgewertet wird vor der Argumentkette, damit die Prüfung auch bei `-o`-Umwegen gilt.
fn validate_choice(args: &[String]) -> (bool, bool) {
    let mut validate = true;
    let mut report = false;

    for arg in args {
        match arg.as_str() {
            "--validate" => {
                validate = true;
                report = true;
            }
            "--no-validate" => {
                validate = false;
                report = false;
            }
            _ => {}
        }
    }

    (validate, report)
}

fn run(args: &[String]) -> SbpResult<i32> {
    // Sprache zuerst stellen, ehe irgend etwas ausgegeben wird: ein --lang wirkt damit
    // auch auf Hilfetexte und auf Fehler, die früher in der Argumentkette auftauchen.
    for pre in 0..args.len() {
        if args[pre] == "--lang" || args[pre] == "-l" {
            if pre + 1 < args.len() {
                locale::require(Some(&args[pre + 1]))?;
            }
            continue;
        }

        if let Some(rest) = args[pre].strip_prefix("--lang=") {
            locale::require(Some(rest))?;
        }
    }

    if args.is_empty() {
        println!("{}", usage());
        return Ok(1);
    }

    let mut positional: Vec<String> = Vec::new();
    let mut output: Option<String> = None;
    let mut info = false;
    let mut verbose = false;
    let mut recursive = true;
    let mut keep_cost = false;
    let mut dry_run = false;
    let mut in_place = false;
    let (validate, validate_report) = validate_choice(args);
    let mut overwrite = true;
    let mut convert_pipes = true;
    let mut update_group_file = true;
    let mut report_path: Option<String> = None;

    let mut groups_verb: Option<String> = None;
    let mut save_path: Option<String> = None;
    let mut prune_missing = false;
    let mut dump_index: i32 = -1;

    let mut i = 0;
    while i < args.len() {
        let arg = args[i].as_str();
        i += 1;

        match arg {
            "-h" | "--help" => {
                println!("{}", usage());
                return Ok(0);
            }
            "--version" | "-V" => {
                println!("{}", fassung());
                return Ok(0);
            }
            "info" => info = true,
            "groups-extract" | "groups-sync" | "groups-apply" | "groups-list" => {
                groups_verb = Some(arg.to_string());
            }
            "--save" => {
                if i >= args.len() {
                    return Err(SbpError::new(t(
                        "--save erwartet den Spielstand (.sav) oder seinen Ordner.",
                        "--save expects the savegame (.sav) or its folder.",
                    )));
                }
                save_path = Some(args[i].clone());
                i += 1;
            }
            "--no-groups" => update_group_file = false,
            "--prune-missing" => prune_missing = true,
            "-o" | "--out" => {
                if i >= args.len() {
                    return Err(SbpError::new(t(
                        "-o erwartet einen Dateinamen.",
                        "-o expects a file name.",
                    )));
                }
                output = Some(args[i].clone());
                i += 1;
            }
            "--keep-cost" => keep_cost = true,
            "--pipes" => convert_pipes = true,
            "--no-pipes" => convert_pipes = false,
            "--dry-run" => dry_run = true,
            "--in-place" => in_place = true,
            // `--validate` und `--no-validate` sind schon in `validate_choice` ausgewertet;
            // hier werden sie nur als bekannte Optionen verbraucht.
            "--validate" | "--no-validate" => {}
            "--verbose" => verbose = true,
            "--no-recursive" => recursive = false,
            "--no-overwrite" => overwrite = false,
            "--report" => {
                if i >= args.len() {
                    return Err(SbpError::new(t(
                        "--report erwartet eine Zieldatei (.txt).",
                        "--report expects an output file (.txt).",
                    )));
                }
                report_path = Some(args[i].clone());
                i += 1;
            }
            "--dump" => {
                if i >= args.len() {
                    return Err(SbpError::new(t(
                        "--dump erwartet eine Objekt-Nummer (0 .. Objektanzahl-1).",
                        "--dump expects an object number (0 .. object count - 1).",
                    )));
                }
                let given = args[i].clone();
                i += 1;

                dump_index = given.parse::<i32>().map_err(|_| {
                    SbpError::new(t(
                        "--dump erwartet eine Objekt-Nummer (0 .. Objektanzahl-1).",
                        "--dump expects an object number (0 .. object count - 1).",
                    ))
                })?;
            }
            "--lang" => {
                if i >= args.len() {
                    return Err(SbpError::new(t(
                        "--lang erwartet de oder en.",
                        "--lang expects de or en.",
                    )));
                }
                locale::require(Some(&args[i]))?;
                i += 1;
            }
            _ => {
                if let Some(rest) = arg.strip_prefix("--lang=") {
                    locale::require(Some(rest))?;
                    continue;
                }

                // Alles, was wie eine Option aussieht, aber nicht bekannt ist: lieber fehlerhaft
                // als stillschweigend als Dateiname behandelt. Echte Delta-Angaben (-2, +3) ausgenommen.
                if arg.starts_with('-') && !looks_like_delta(arg) {
                    return Err(SbpError::new(t(
                        &format!("Unbekannte Option '{arg}'."),
                        &format!("Unknown option '{arg}'."),
                    )));
                }

                positional.push(arg.to_string());
            }
        }
    }

    let edit_options = EditOptions {
        delta: 0,
        keep_cost,
        dry_run,
        in_place,
        validate,
        validate_report,
        convert_pipes,
        output_path: output.clone(),
        allow_overwrite: overwrite,
        update_group_file,
    };

    let flags = Flags {
        edit: edit_options,
        info,
        verbose,
        recursive,
        dump_index,
        groups_verb,
        save_path,
        prune_missing,
        report_path,
    };

    if flags.groups_verb.is_some() && flags.report_path.is_some() {
        return Err(report_needs_directory());
    }

    if let Some(verb) = &flags.groups_verb {
        return run_groups(verb, &positional, output.as_deref(), flags.save_path.as_deref(), flags.prune_missing, flags.verbose);
    }

    if flags.info {
        if flags.report_path.is_some() {
            return Err(report_needs_directory());
        }

        if positional.len() != 1 {
            println!("{}", usage());
            return Ok(1);
        }

        if Path::new(&positional[0]).is_dir() {
            return print_directory_info(&positional[0], &flags);
        }

        let blueprint = Blueprint::load(&positional[0])?;
        print_blueprint(&blueprint, &flags)?;

        if flags.dump_index >= 0 {
            print_dump(&blueprint, flags.dump_index);
        }

        return Ok(0);
    }

    if positional.len() < 2 {
        println!("{}", usage());
        return Ok(1);
    }

    let mut edit_options = flags.edit.clone();
    edit_options.delta = parse_delta(&positional[1])?;

    if Path::new(&positional[0]).is_dir() {
        if edit_options.output_path.is_some() {
            return Err(SbpError::new(t(
                "-o ist bei einem Verzeichnis nicht möglich (jede Datei erhält ihren eigenen [MkN]-Namen).",
                "-o is not possible for a directory (each file gets its own [MkN] name).",
            )));
        }

        if positional.len() > 2 {
            return Err(SbpError::new(t(
                "Für einen Ordner nur <verzeichnis> <Delta> übergeben.",
                "Pass only <directory> <Delta> for a folder.",
            )));
        }

        return run_batch(&positional[0], &edit_options, flags.recursive, flags.verbose, flags.report_path.as_deref());
    }

    if flags.report_path.is_some() {
        return Err(report_needs_directory());
    }

    if positional.len() > 2 {
        return Err(SbpError::new(t(
            "Zu viele Angaben: eine Datei und ein Delta erwartet.",
            "Too many arguments: expected one file and one delta.",
        )));
    }

    run_single_file(&positional[0], &edit_options, flags.verbose)
}

// ------------------------------------------------------------- Gruppen

/// Gruppierung aus dem Spielstand lesen, zurückspielen oder anzeigen.
fn run_groups(
    verb: &str,
    positional: &[String],
    output: Option<&str>,
    save_path: Option<&str>,
    prune_missing: bool,
    verbose: bool,
) -> SbpResult<i32> {
    if positional.len() != 1 {
        println!("{}", usage());
        return Ok(1);
    }

    let target = &positional[0];

    if Path::new(target).is_file() {
        return Err(SbpError::with(
            t(
                &format!("Gruppenbefehle erwarten einen Blueprint-Ordner, keine Datei: {target}"),
                &format!("Group commands expect a blueprint folder, not a file: {target}"),
            ),
            t(
                "Blueprints liegen in SaveGames\\blueprints (Unterordner pro Spiel). Dort steht die \
                 Gruppen-Datei, die diese Befehle schreiben und lesen.",
                "Blueprints live in SaveGames\\blueprints (one subfolder per game). That is where the group \
                 file these commands write and read sits.",
            ),
        ));
    }

    if !Path::new(target).is_dir() {
        return Err(SbpError::with(
            t(
                &format!("Blueprint-Ordner nicht gefunden: {target}"),
                &format!("Blueprint folder not found: {target}"),
            ),
            t(
                "Der Ordner existiert nicht. Blueprints liegen in SaveGames\\blueprints in einem Unterordner \
                 pro Spielstand – diesen Ordner angeben, er enthält auch die Gruppen-Datei.",
                "That folder does not exist. Blueprints sit in SaveGames\\blueprints in one subfolder per \
                 savegame; give that folder, it holds the group file as well.",
            ),
        ));
    }

    let directory = target.as_str();

    match verb {
        "groups-extract" => {
            let group_file = group_file_path(directory, output);
            let file = save_groups::extract(&save_groups::resolve_save(save_path, Some(directory))?, &group_file)?;

            println!(
                "{}",
                t(
                    &format!(
                        "Spielstand: {}  (Sitzung {})",
                        edit_pipeline::file_name(&file.source_save),
                        file.session_name
                    ),
                    &format!(
                        "Savegame: {}  (session {})",
                        edit_pipeline::file_name(&file.source_save),
                        file.session_name
                    ),
                )
            );
            println!(
                "{}",
                t(
                    &format!(
                        "Gruppen {}  Blueprints {}  → {}",
                        file.categories.len(),
                        file.blueprint_count,
                        group_file
                    ),
                    &format!(
                        "Groups {}  blueprints {}  → {}",
                        file.categories.len(),
                        file.blueprint_count,
                        group_file
                    ),
                )
            );

            print_group_tree(&file, verbose);
            Ok(0)
        }

        "groups-sync" => {
            // Absolute Suche nach der Gruppen-Datei: eigene Ordner zuerst, dann die darüber –
            // so teilen Unterordner dieselbe Datei, und Netzpfade finden sie über Umwege.
            let group_file = group_file_path(directory, output);
            let report = save_groups::sync(&group_file, directory)?;

            println!("{}", t(&format!("Gruppen-Datei: {}", report.group_file_path), &format!("Group file: {}", report.group_file_path)));
            println!("   {}", report.summary());

            if report.added > 0 {
                println!(
                    "{}",
                    t(
                        "Sortiere die Datei jetzt (von Hand oder per KI), bevor sie mit groups-apply in den Spielstand geht.",
                        "Sort the file now (by hand or with an AI) before groups-apply writes it into the savegame.",
                    )
                );
            }

            let synced = save_groups::load_file(&report.group_file_path)?;
            print_group_tree(&synced, verbose);
            Ok(0)
        }

        "groups-apply" => {
            let group_file = group_file_of(directory);

            if !Path::new(&group_file).exists() {
                return Err(SbpError::with(
                    t(
                        &format!("Gruppen-Datei fehlt: {group_file}"),
                        &format!("Group file missing: {group_file}"),
                    ),
                    t(
                        "Erst mit groups-extract die Gruppierung aus dem Spielstand holen, dann zurückspielen. \
                         Bei einem anderen Spielstand vorher groups-extract für diesen Spielstand nutzen.",
                        "First read the grouping out of the savegame with groups-extract, then apply it. For a \
                         different savegame run groups-extract for that savegame first.",
                    ),
                ));
            }

            let save = save_groups::resolve_save(save_path, Some(directory))?;

            // Der Blueprint-Ordner zeigt, welche Bauplan-Dateien wirklich da sind: ohne Datei wird nichts
            // erfunden, und mit --prune-missing fallen alte Spielstand-Einträge ohne Datei ebenfalls weg.
            let disk_names = save_groups::disk_blueprint_names(directory);
            let known_names = if disk_names.is_empty() { None } else { Some(disk_names) };

            if prune_missing && known_names.is_none() {
                return Err(SbpError::with(
                    t(
                        &format!("--prune-missing findet keine Bauplan-Dateien in: {directory}"),
                        &format!("--prune-missing found no blueprint files in: {directory}"),
                    ),
                    t(
                        "Ohne Bauplan-Dateien lässt sich nicht entscheiden, welche Spielstand-Einträge weg dürfen. \
                         Ordner prüfen oder die Option weglassen.",
                        "Without blueprint files there is no way to decide which savegame entries may go. \
                         Check the folder or leave the option out.",
                    ),
                ));
            }

            let report = save_groups::apply(&save, &group_file, output, known_names, prune_missing)?;

            println!("{}", t(&format!("Spielstand: {save}"), &format!("Savegame: {save}")));

            if !report.any_change() {
                println!(
                    "{}",
                    t(
                        "Gruppen bereits passend – Spielstand nicht verändert.",
                        "Groups already match - savegame left unchanged.",
                    )
                );
                return Ok(0);
            }

            println!("   {}", report.summary());

            if report.skipped > 0 {
                println!(
                    "{}",
                    t(
                        &format!("   ohne Bauplan-Datei im Ordner übergangen: {}", report.skipped_names.join(", ")),
                        &format!("   skipped for want of a blueprint file in the folder: {}", report.skipped_names.join(", ")),
                    )
                );
            }

            let body_delta = if report.body_delta > 0 {
                format!("+{}", report.body_delta)
            } else {
                report.body_delta.to_string()
            };
            println!("{}", t(&format!("Body {body_delta} Bytes"), &format!("body {body_delta} bytes")));

            let written = match &report.backup_path {
                Some(backup) => t(
                    &format!("geschrieben: {}  (Sicherung: {})", report.target_path, edit_pipeline::file_name(backup)),
                    &format!("written: {}  (backup: {})", report.target_path, edit_pipeline::file_name(backup)),
                ),
                None => t(
                    &format!("geschrieben: {}", report.target_path),
                    &format!("written: {}", report.target_path),
                ),
            };
            println!("{written}");

            Ok(0)
        }

        // groups-list
        _ => {
            let group_file = group_file_path(directory, output);
            let file = save_groups::load_file(&group_file)?;

            println!(
                "{}",
                t(&format!("Gruppen-Datei: {}", group_file_path(directory, output)), &format!("Group file: {}", group_file_path(directory, output)))
            );
            println!(
                "{}",
                t(
                    &format!(
                        "Spielstand: {}  (Sitzung {}, {})  Blueprints {}",
                        file.source_save, file.session_name, file.extracted_utc, file.blueprint_count
                    ),
                    &format!(
                        "Savegame: {}  (session {}, {})  blueprints {}",
                        file.source_save, file.session_name, file.extracted_utc, file.blueprint_count
                    ),
                )
            );

            print_group_tree(&file, verbose);
            Ok(0)
        }
    }
}

/// Gruppen-Datei, die für diesen Ordner gilt: eigene Datei, sonst die des nächsten höheren Ordners.
fn group_file_of(directory: &str) -> String {
    save_groups::resolve_group_file(directory).unwrap_or_else(|| save_groups::default_path(directory))
}

fn group_file_path(directory: &str, output: Option<&str>) -> String {
    match output {
        Some(output) if !output.trim().is_empty() => {
            if Path::new(output).is_dir() {
                save_groups::default_path(output)
            } else {
                edit_pipeline::full_path_or_self(output)
            }
        }
        _ => group_file_of(directory),
    }
}

fn print_group_tree(file: &BlueprintGroupFile, verbose: bool) {
    for category in &file.categories {
        let subs: Vec<String> = category
            .sub_categories
            .iter()
            .map(|sub| format!("{}={}", sub.name, sub.blueprints.len()))
            .collect();

        println!(
            "{}",
            t(
                &format!(
                    "  {} ({} Untergruppen)  {}",
                    category.name,
                    category.sub_categories.len(),
                    subs.join("  |  ")
                ),
                &format!(
                    "  {} ({} sub-groups)  {}",
                    category.name,
                    category.sub_categories.len(),
                    subs.join("  |  ")
                ),
            )
        );

        if !verbose {
            continue;
        }

        for sub in &category.sub_categories {
            println!("      {}", sub.blueprints.join(", "));
        }
    }

    if !file.renamed.is_empty() {
        println!(
            "{}",
            t(
                &format!("Umbenannt in der Gruppen-Datei: {}", file.renamed.len()),
                &format!("Renamed inside the group file: {}", file.renamed.len()),
            )
        );
    }

    if verbose {
        for rename in &file.renamed {
            println!("      {}  →  {}", rename.from, rename.to);
        }
    }
}

// ------------------------------------------------------------- eine Datei

fn run_single_file(input: &str, options: &EditOptions, verbose: bool) -> SbpResult<i32> {
    let result = edit_pipeline::run(input, options)?;
    let plan = match &result.plan {
        Some(plan) => plan,
        None => {
            return Err(SbpError::new(t(
                "kein Plan erstellt.",
                "no plan created.",
            )))
        }
    };

    println!(
        "{}",
        t(
            &format!(
                "{}: {} Objekte, Body {} Bytes",
                edit_pipeline::file_name(input),
                summary_count(&result, |summary| summary.object_count),
                summary_count(&result, |summary| summary.body_bytes),
            ),
            &format!(
                "{}: {} objects, Body {} bytes",
                edit_pipeline::file_name(input),
                summary_count(&result, |summary| summary.object_count),
                summary_count(&result, |summary| summary.body_bytes),
            ),
        )
    );

    print_plan(plan, verbose);

    if verbose {
        let targets: Vec<String> = plan
            .targets
            .iter()
            .map(|(key, value)| format!("{key} Mk{value}"))
            .collect();
        println!(
            "{}",
            t(&format!("Ziel-Tabelle: {}", targets.join(", ")), &format!("Target table: {}", targets.join(", ")))
        );
    }

    println!(
        "{}",
        t(
            &format!(
                "Klassen-Token im Body: {} getauscht, {} unverändert",
                result.swapped_tokens, result.kept_tokens
            ),
            &format!(
                "Class tokens in body: {} swapped, {} unchanged",
                result.swapped_tokens, result.kept_tokens
            ),
        )
    );
    for (key, value) in &plan.token_hits {
        println!("   {key}: {value}x");
    }
    println!(
        "{}",
        t(
            &format!("Rezeptliste: {} Einträge ({})", result.recipes.total, result.recipes.text()),
            &format!("Recipe list: {} entries ({})", result.recipes.total, result.recipes.text()),
        )
    );
    print_cost_moves(plan);
    print_warnings(&plan.warnings);

    if plan.max_mk == 0 {
        println!("{}", t("Keine Bänder/Aufzüge – nichts geändert.", "No belts/lifts - nothing changed."));
        return Ok(0);
    }

    if options.dry_run {
        println!(
            "{}",
            t(
                &format!("--dry-run: würde schreiben nach {}", result.output_path),
                &format!("--dry-run: would write to {}", result.output_path),
            )
        );
        return Ok(0);
    }

    if result.skipped {
        println!("{}", result.status);
        return Ok(2);
    }

    if options.in_place {
        let backup = result.backup_path.clone().unwrap_or_default();
        println!(
            "{}",
            t(
                &format!("überschrieben: {input} (Sicherung: {})", edit_pipeline::file_name(&backup)),
                &format!("overwritten: {input} (backup: {})", edit_pipeline::file_name(&backup)),
            )
        );
    } else {
        println!(
            "{}",
            t(
                &format!("geschrieben: {} ({} Bytes)", result.output_path, result.written_bytes),
                &format!("written: {} ({} bytes)", result.output_path, result.written_bytes),
            )
        );

        if let Some(config_path) = &result.config_path {
            let size = fs::metadata(config_path).map(|meta| meta.len()).unwrap_or(0);
            println!(
                "{}",
                t(
                    &format!(
                        "geschrieben: {} ({} Bytes, Name/Beschreibung/Icon übernommen)",
                        config_path, size
                    ),
                    &format!(
                        "written: {} ({} bytes, name/description/icon kept)",
                        config_path, size
                    ),
                )
            );
        }
    }

    let after = match &result.after {
        Some(summary) => summary.text(),
        None => t("keine", "none"),
    };
    println!(
        "{}",
        t(&format!("Nachkontrolle: {after}"), &format!("After check: {after}"))
    );

    // Die Gegenprobe läuft bei Schreibläufen von selbst; `--validate` verlangt zusätzlich die
    // Meldung, Probleme werden immer gemeldet.
    if options.validate_report || !result.validation_problems.is_empty() {
        print_validation(result.validation_clean, result.validation_total, &result.validation_problems);
    }

    Ok(0)
}

fn summary_count(result: &EditResult, pick: impl Fn(&BlueprintSummary) -> usize) -> usize {
    result.before.as_ref().map(pick).unwrap_or(0)
}

// ------------------------------------------------------------ ganzes Verzeichnis

fn run_batch(
    directory: &str,
    edit_options: &EditOptions,
    recursive: bool,
    verbose: bool,
    report_path: Option<&str>,
) -> SbpResult<i32> {
    let options = BatchOptions {
        delta: edit_options.delta,
        keep_cost: edit_options.keep_cost,
        dry_run: edit_options.dry_run,
        in_place: edit_options.in_place,
        validate: edit_options.validate,
        validate_report: edit_options.validate_report,
        convert_pipes: edit_options.convert_pipes,
        recursive,
        allow_overwrite: edit_options.allow_overwrite,

        // Die Stapelverarbeitung pflegt die Gruppen-Datei immer: die C#-Fassung reicht
        // --no-groups nicht an den Stapel weiter, und genau so arbeitet der Port.
        update_group_file: true,
    };

    println!(
        "{}",
        directory_line(directory, recursive)
    );

    let items = batch::scan(directory, &options)?;
    println!("{}", t(&format!("{} Blueprints gefunden", items.len()), &format!("{} blueprints found", items.len())));

    for item in &items {
        let census = match &item.summary {
            Some(summary) => summary.text(),
            None => t(&format!("Fehler: {}", item.error.clone().unwrap_or_default()), &format!("Error: {}", item.error.clone().unwrap_or_default())),
        };
        println!("   {}: {} → {}", item.file_name(), census, item.describe_action(item.max_mk(), edit_options.delta));
    }

    let report = batch::run(items, &options);

    for item in &report.items {
        let error = match &item.error {
            Some(error) => format!(" ({error})"),
            None => String::new(),
        };
        println!("  {}: {}{}", item.file_name(), item.status, error);

        for warning in item.warnings() {
            println!("{}", t(&format!("      Warnung: {warning}"), &format!("      Warning: {warning}")));
        }

        // Die Gegenprobe läuft im Stapel standardmäßig still. Findet sie etwas, wird es
        // trotzdem gedruckt – ohne dass man `--verbose` oder `--report` verlangen muss.
        if let Some(result) = &item.result {
            for problem in result.validation_problems.iter().take(20) {
                println!("      {problem}");
            }
            if result.validation_problems.len() > 20 {
                println!(
                    "      {}",
                    t(
                        &format!("… und {} weitere", result.validation_problems.len() - 20),
                        &format!("... and {} more", result.validation_problems.len() - 20),
                    )
                );
            }
        }
    }

    println!();
    println!(
        "{}",
        t(
            &format!(
                "Stapel: {} Blueprints, {} geschrieben, {} übersprungen, {} Fehler, {} Warnungen",
                report.items.len(),
                report.written,
                report.skipped,
                report.failed,
                report.warning_count()
            ),
            &format!(
                "Batch: {} blueprints, {} written, {} skipped, {} errors, {} warnings",
                report.items.len(),
                report.written,
                report.skipped,
                report.failed,
                report.warning_count()
            ),
        )
    );

    let report_text = report.text();

    if verbose {
        print!("{}", report_text);
    }

    if let Some(path) = report_path {
        write_report_file(path, &report_text)?;
        println!(
            "{}",
            t(&format!("Bericht geschrieben: {path}"), &format!("Report written: {path}"))
        );
    }

    Ok(if report.failed > 0 { 2 } else { 0 })
}

/// `--report` schreibt den Stapel-Bericht – den gibt es nur bei einer Stapelverarbeitung.
fn report_needs_directory() -> SbpError {
    SbpError::new(t(
        "--report gehört zu einer Stapelverarbeitung: als Ziel ein Verzeichnis und ein Delta angeben.",
        "--report belongs to a batch run: pass a directory and a delta as the target.",
    ))
}

/// Den Stapel-Bericht als Textdatei schreiben: UTF-8 ohne BOM, Zeilenumbruch `\n` wie im Kern.
fn write_report_file(path: &str, text: &str) -> SbpResult<()> {
    if let Some(parent) = Path::new(path).parent() {
        if !parent.as_os_str().is_empty() && !parent.exists() {
            fs::create_dir_all(parent).map_err(|error| {
                SbpError::file(
                    t(
                        &format!("Berichtordner konnte nicht angelegt werden: {path} ({error})"),
                        &format!("Could not create the report folder: {path} ({error})"),
                    ),
                    "",
                )
            })?;
        }
    }

    let mut body = text.replace("\r\n", "\n");
    if !body.ends_with('\n') {
        body.push('\n');
    }

    fs::write(path, body.as_bytes()).map_err(|error| {
        SbpError::file(
            t(
                &format!("Bericht konnte nicht geschrieben werden: {path} ({error})"),
                &format!("Could not write the report: {path} ({error})"),
            ),
            "",
        )
    })?;

    Ok(())
}

fn directory_line(directory: &str, recursive: bool) -> String {
    t(
        &format!("Verzeichnis: {directory}{}", if recursive { " (inkl. Unterordner)" } else { "" }),
        &format!("Directory: {directory}{}", if recursive { " (incl. subfolders)" } else { "" }),
    )
}

fn print_directory_info(directory: &str, flags: &Flags) -> SbpResult<i32> {
    let options = BatchOptions { recursive: flags.recursive, ..BatchOptions::default() };

    println!("{}", directory_line(directory, flags.recursive));

    let found = batch::scan(directory, &options)?;
    println!(
        "{}",
        t(&format!("{} Blueprints gefunden", found.len()), &format!("{} blueprints found", found.len()))
    );

    for item in &found {
        println!("  {}", item.file_name());
        let census = match &item.summary {
            Some(summary) => summary.text(),
            None => item.error.clone().unwrap_or_default(),
        };
        println!("     {census}");

        let summary = match &item.summary {
            Some(summary) => summary,
            None => continue,
        };

        println!(
            "{}",
            t(
                &format!("     Bänder: {}   Aufzüge: {}", summary.belt_census_text(), summary.lift_census_text()),
                &format!("     Belts: {}   Lifts: {}", summary.belt_census_text(), summary.lift_census_text()),
            )
        );
    }

    Ok(0)
}

// ------------------------------------------------------------------ Argumente

/// Sieht der Argumenttext nach einer Stufenanzahl aus (+2, -1, +M)?
fn looks_like_delta(text: &str) -> bool {
    matches!(text, "-M" | "+M" | "-m" | "+m") || text.parse::<i32>().is_ok()
}

fn parse_delta(text: &str) -> SbpResult<i32> {
    let text = text.trim();

    // "-M" / "+M" als Platzhalter für 1 Stufe akzeptieren.
    if matches!(text, "-M" | "+M" | "-m" | "+m") {
        return Ok(if text.starts_with('-') { -1 } else { 1 });
    }

    let delta = text.parse::<i32>().map_err(|_| {
        SbpError::new(t(
            &format!("Delta '{text}' ist keine Zahl wie +2 oder -1."),
            &format!("Delta '{text}' is not a number like +2 or -1."),
        ))
    })?;

    if delta == 0 {
        return Err(SbpError::new(t("Delta 0 ändert nichts.", "Delta 0 changes nothing.")));
    }

    Ok(delta)
}

// ------------------------------------------------------------------- Ausgabe

fn engine_label(bp: &Blueprint) -> SbpResult<String> {
    let mut io = BinIn::new(&bp.object_version_data);
    let _ = io.read_u32()?;
    let _ = io.read_u32()?;
    let ue5 = io.read_u32()?;
    let _ = io.read_u32()?;
    let major = io.read_u16()?;
    let minor = io.read_u16()?;
    let patch = io.read_u16()?;
    let changelist = io.read_u32()?;
    let branch = io.read_fstring()?;

    Ok(format!(
        "UE5.{ue5}, Engine {major}.{minor}.{patch}, Changelist {changelist}, Branch {}",
        branch.text
    ))
}

fn print_blueprint(bp: &Blueprint, flags: &Flags) -> SbpResult<()> {
    let engine = if !bp.object_version_data.is_empty() {
        engine_label(bp)?
    } else {
        t("keine Versionsdaten", "no version data")
    };
    let summary = inspector::summarize(bp);

    println!("{}", bp.source_path);
    println!(
        "Header: Version {}, SaveVersion {}, BuildVersion {}, Design {}x{}x{}",
        bp.header_version, bp.save_version, bp.build_version, bp.dimension_x, bp.dimension_y, bp.dimension_z
    );
    println!(
        "Engine: {engine}, Chunks {}, Body {} Bytes",
        bp.chunk_count,
        bp.body.len()
    );
    println!("{}", summary.text());
    println!(
        "{}",
        t(
            &format!(
                "Bänder nach Mark: {}, Aufzüge nach Mark: {}",
                summary.belt_census_text(),
                summary.lift_census_text()
            ),
            &format!(
                "Belts by mark: {}, Lifts by mark: {}",
                summary.belt_census_text(),
                summary.lift_census_text()
            ),
        )
    );
    println!(
        "{}",
        t(
            &format!(
                "Rohre nach Mark: {}, Pumpen nach Mark: {}",
                summary.pipe_census_text(),
                summary.pump_census_text()
            ),
            &format!(
                "Pipes by mark: {}, Pumps by mark: {}",
                summary.pipe_census_text(),
                summary.pump_census_text()
            ),
        )
    );
    println!(
        "{}",
        t(
            &format!("Kosten: {} Posten, Rezepte: {}", bp.ingredients.len(), bp.recipes.len()),
            &format!("Costs: {} entries, Recipes: {}", bp.ingredients.len(), bp.recipes.len()),
        )
    );

    if flags.verbose {
        for ing in &bp.ingredients {
            println!(
                "   {:>6}x  {}",
                ing.quantity,
                belts::last_path_element(&ing.class_path.text)
            );
        }
        for rec in &bp.recipes {
            let token = belts::last_path_element(&rec.class_path.text);
            println!("{}", t(&format!("   Rezept  {token}"), &format!("   Recipe  {token}")));
        }
    }

    let mut census: Vec<(&String, &i32)> = summary.class_census.iter().collect();
    census.sort_by(|left, right| culture_cmp(left.0, right.0));
    for (name, value) in census {
        println!("   {name}: {value}");
    }

    let plan = belt_editor_plan(bp)?;
    print_plan(&plan, flags.verbose);
    print_warnings(&plan.warnings);

    // Bei info bleibt die Blob-Gegenprobe eine ausdrückliche Entscheidung (`--validate`):
    // die Ausgabe von info ist sonst nicht mit der C#-Fassung vergleichbar.
    if flags.edit.validate_report {
        let (clean, problems) = bp.validate_bodies();
        print_validation(clean, bp.objects.len(), &problems);
    }

    Ok(())
}

/// Plan ohne Änderung: nur vermessen, um die Klassen und Kosten anzuzeigen.
fn belt_editor_plan(bp: &Blueprint) -> SbpResult<EditPlan> {
    sbpupdowngrade_core::belt_editor::plan(bp, 0, true, true)
}

fn print_plan(plan: &EditPlan, verbose: bool) {
    let mut groups: Vec<((String, i32), Vec<&Measurement>)> = Vec::new();
    for m in &plan.measurements {
        let key = (m.kind.clone(), m.mk);
        match groups.iter_mut().find(|(known, _)| *known == key) {
            Some((_, items)) => items.push(m),
            None => groups.push((key, vec![m])),
        }
    }
    groups.sort_by(|left, right| culture_cmp(&left.0.0, &right.0.0).then(left.0.1.cmp(&right.0.1)));

    let mut last_kind = String::new();
    for ((kind, mk), items) in &groups {
        if kind != &last_kind {
            println!(
                "{}",
                if kind == "Belt" {
                    t("Förderbänder:", "Belts:")
                } else {
                    t("Förderaufzüge:", "Lifts:")
                }
            );
            last_kind = kind.clone();
        }

        let meters: f64 = items.iter().map(|m| m.meters).sum();
        let units: i32 = items.iter().map(|m| m.units).sum();
        let target = items[0].target_mk;

        let arrow = if target == *mk {
            String::new()
        } else {
            format!("  ->  Mk{target}")
        };
        println!(
            "{}",
            t(
                &format!(
                    "   Mk{mk}: {} Stück, {} m, {units} Material-Einheiten{arrow}",
                    items.len(),
                    locale::fixed(meters, 2)
                ),
                &format!(
                    "   Mk{mk}: {} pieces, {} m, {units} material units{arrow}",
                    items.len(),
                    locale::fixed(meters, 2)
                ),
            )
        );

        if verbose {
            for m in items {
                println!(
                    "      {}  {} m ({}) = {}",
                    m.instance_name,
                    locale::fixed(m.meters, 3),
                    m.meters_source,
                    m.units
                );
            }
        }
    }

    if !plan.pipes.is_empty() {
        // Rohr-Messungen nach Familie, Anzeige und Stufe zusammenfassen.
        type RohrGruppe<'a> = ((String, String, i32), Vec<&'a PipeMeasurement>);
        let mut pipe_groups: Vec<RohrGruppe> = Vec::new();
        for m in &plan.pipes {
            let key = (m.family_key.clone(), m.label.clone(), m.mark);
            match pipe_groups.iter_mut().find(|(known, _)| *known == key) {
                Some((_, items)) => items.push(m),
                None => pipe_groups.push((key, vec![m])),
            }
        }
        // Wie `OrderBy(FamilyKey).ThenBy(Mark)` in der C#-Fassung: Familie kulturell, Stufe numerisch.
        pipe_groups.sort_by(|left, right| {
            culture_cmp(&left.0.0, &right.0.0).then(left.0.2.cmp(&right.0.2))
        });

        for ((_, label, mark), items) in &pipe_groups {
            let meters: f64 = items.iter().map(|m| m.meters).sum();
            let units: i32 = items.iter().map(|m| m.units).sum();
            let target = items[0].target_mark;

            let arrow = if target == *mark {
                String::new()
            } else {
                format!("  ->  Mk{target}")
            };
            let length_text = if items.iter().any(|m| m.meters > 0.0) {
                t(
                    &format!(", {} m, {units} Material-Einheiten", locale::fixed(meters, 2)),
                    &format!(", {} m, {units} material units", locale::fixed(meters, 2)),
                )
            } else {
                String::new()
            };
            println!(
                "{}",
                t(
                    &format!("   {label}: {} Stück Mk{mark}{length_text}{arrow}", items.len()),
                    &format!("   {label}: {} pieces Mk{mark}{length_text}{arrow}", items.len()),
                )
            );

            if verbose {
                for m in items {
                    println!(
                        "      {}  {} m = {}",
                        m.instance_name,
                        locale::fixed(m.meters, 3),
                        m.units
                    );
                }
            }
        }
    }

    if verbose && !plan.untouched_pipe_parts.is_empty() {
        let untouched: Vec<String> = plan
            .untouched_pipe_parts
            .iter()
            .map(|(key, value)| format!("{key}×{value}"))
            .collect();
        println!(
            "{}",
            t(
                &format!("Rohr-Bauteile ohne Mark-Stufen (unverändert): {}", untouched.join(", ")),
                &format!("Pipe parts without mark levels (unchanged): {}", untouched.join(", ")),
            )
        );
    }

    let editing = plan.delta != 0;

    if editing && plan.keep_cost {
        println!(
            "{}",
            t(
                "--keep-cost: Kostenliste bleibt unverändert.",
                "--keep-cost: cost list stays unchanged.",
            )
        );
    } else if editing && verbose && !plan.shifts.is_empty() {
        println!(
            "{}",
            t(
                "Kosten-Verschiebung (Schätzung aus der Geometrie):",
                "Cost shift (estimated from the geometry):"
            )
        );
        for shift in &plan.shifts {
            let units = if shift.units > 0 {
                format!("+{}", shift.units)
            } else {
                shift.units.to_string()
            };
            println!("   {}: {units}", material_label(shift.mk));
        }
    }
}

/// Zeichenvergleich wie die C#-Standardvergleichung, mit der die C#-Fassung ihre
/// `SortedDictionary`-Listen sortiert: trennende Zeichen wie '_' stehen vor Buchstaben und
/// Ziffern, Buchstaben werden Groß-/Kleinschreibung-unabhängig verglichen, und bei gleicher
/// Grundform steht der Kleinbuchstabe zuerst (ab .NET 5 mit ICU-Kollation; nachgemessen über
/// 47 Paare, `docs/testing.md` §4.18). Ein `BTreeMap` ordnet byte-genau und
/// damit in anderer Reihenfolge – deshalb wird jede Ausgabeliste über diesen Vergleich sortiert.
fn culture_cmp(left: &str, right: &str) -> Ordering {
    let key = |text: &str| {
        text.chars()
            .map(|c| {
                let primary = if c == '_' {
                    1
                } else {
                    c.to_lowercase().next().unwrap_or(c) as u32
                };
                let secondary = if c == '_' {
                    0
                } else if c.is_lowercase() {
                    1
                } else {
                    2
                };
                (primary, secondary)
            })
            .collect::<Vec<(u32, u32)>>()
    };

    key(left).cmp(&key(right))
}

/// Die tatsächlich verschobenen Materialmengen, wie sie jetzt im Header stehen.
fn print_cost_moves(plan: &EditPlan) {
    if plan.cost_moves.is_empty() {
        return;
    }

    println!("{}", t("Kosten im Header verschoben:", "Costs moved in the header:"));
    for cost_move in &plan.cost_moves {
        println!(
            "   Mk{} -> Mk{}: {} {}x",
            cost_move.from_mk, cost_move.to_mk, cost_move.descriptor, cost_move.units
        );
    }
}

fn print_warnings(warnings: &[String]) {
    for warning in warnings {
        println!("{}", t(&format!("Warnung: {warning}"), &format!("Warning: {warning}")));
    }
}

fn material_label(mk: i32) -> String {
    let main = match belts::INGREDIENT_TOKENS.get(mk as usize) {
        Some(token) => *token,
        None => return format!("Mk{mk}"),
    };
    let extra = belts::EXTRA_INGREDIENT_TOKENS.get(mk as usize).copied().unwrap_or("");

    if extra.is_empty() {
        format!("Mk{mk} ({main})")
    } else {
        format!("Mk{mk} ({main} + {extra})")
    }
}

fn print_dump(bp: &Blueprint, index: i32) {
    if index < 0 || index as usize >= bp.objects.len() {
        println!(
            "{}",
            t(
                &format!("--dump: Objekt {index} existiert nicht (0 ... {}).", bp.objects.len() - 1),
                &format!("--dump: object {index} does not exist (0 ... {}).", bp.objects.len() - 1),
            )
        );
        return;
    }

    let index = index as usize;
    let record = &bp.objects[index];
    println!(
        "{}",
        t(
            &format!(
                "Objekt {index}: {} {}",
                if record.is_actor { "Aktor" } else { "Komponente" },
                record.type_path
            ),
            &format!(
                "Object {index}: {} {}",
                if record.is_actor { "Actor" } else { "Component" },
                record.type_path
            ),
        )
    );
    println!(
        "{}",
        t(
            &format!("   Blob bei {}, {} Bytes", record.blob_offset, record.blob_size),
            &format!("   Blob at {}, {} bytes", record.blob_offset, record.blob_size),
        )
    );

    let blob = bp.blob_of(record);
    let mut body = ObjectBody::new(&blob, bp.ue5_version);
    if let Err(error) = body.parse(record.is_actor, &record.type_path) {
        println!(
            "{}",
            t(&format!("   Parse-Fehler: {error}"), &format!("   Parse error: {error}"))
        );
    }

    for p in &body.properties {
        let sub = match &p.sub_type {
            Some(sub) => format!("<{sub}>"),
            None => String::new(),
        };
        let skipped = if p.skipped {
            t("  (übersprungen)", "  (skipped)")
        } else {
            String::new()
        };
        println!(
            "{}",
            t(
                &format!(
                    "   {:>6}  Größe {:>6}  {}{sub}  {}{skipped}",
                    p.name_offset, p.property_size, p.type_name, p.name
                ),
                &format!(
                    "   {:>6}  Size {:>6}  {}{sub}  {}{skipped}",
                    p.name_offset, p.property_size, p.type_name, p.name
                ),
            )
        );
    }

    println!(
        "{}",
        t(
            &format!("   Übrige Bytes nach dem erwarteten Ende: {}", body.trailing_bytes),
            &format!("   Remaining bytes after the expected end: {}", body.trailing_bytes),
        )
    );
}

fn print_validation(clean: usize, total: usize, problems: &[String]) {
    println!(
        "{}",
        t(
            &format!("Blob-Prüfung: {clean}/{total} Objekte byte-genau gelesen"),
            &format!("Blob check: {clean}/{total} objects read byte-exact"),
        )
    );

    for problem in problems.iter().take(20) {
        println!("   {problem}");
    }

    if problems.len() > 20 {
        println!(
            "{}",
            t(
                &format!("   … und {} weitere", problems.len() - 20),
                &format!("   ... and {} more", problems.len() - 20),
            )
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Mutex, MutexGuard};

    /// Sprache und Zahlenschreibweise sind prozessweit. Die Prüfungen hier stellen Deutsch ein
    /// und räumen es wieder aus - nacheinander, nicht gegeneinander.
    static SPRACHE: Mutex<()> = Mutex::new(());

    struct Halt {
        _ruestgel: MutexGuard<'static, ()>,
    }

    impl Drop for Halt {
        fn drop(&mut self) {
            locale::set_english(false);
            locale::set_decimal_point(',');
        }
    }

    fn deutsch() -> Halt {
        let guard = SPRACHE.lock().unwrap_or_else(|vergiftet| vergiftet.into_inner());
        locale::set_english(false);
        locale::set_decimal_point(',');
        Halt { _ruestgel: guard }
    }

    fn argumente(args: &[&str]) -> Vec<String> {
        args.iter().map(|arg| arg.to_string()).collect()
    }

    #[test]
    fn gegenlesen_ist_standard_und_laesst_sich_abschalten() {
        // Schreibläufe lesen die Objekt-Blobs von selbst gegen: ohne Flag wird geprüft,
        // aber nicht gemeldet.
        assert_eq!(validate_choice(&argumente(&["4x Mixer Mk6.sbp", "-1"])), (true, false));

        // `--validate` verlangt die Meldung zusätzlich, `--no-validate` lässt die Prüfung ganz weg.
        assert_eq!(validate_choice(&argumente(&["datei.sbp", "-1", "--validate"])), (true, true));
        assert_eq!(
            validate_choice(&argumente(&["datei.sbp", "-1", "--no-validate"])),
            (false, false)
        );

        // Zuletzt gesetztes Flag gewinnt, in beide Richtungen.
        assert_eq!(
            validate_choice(&argumente(&["datei.sbp", "-1", "--validate", "--no-validate"])),
            (false, false)
        );
        assert_eq!(
            validate_choice(&argumente(&["datei.sbp", "-1", "--no-validate", "--validate"])),
            (true, true)
        );

        // Auch bei den Gruppenbefehlen ist die Flagge eine bekannte Option.
        assert_eq!(
            validate_choice(&argumente(&["groups-apply", "ordner", "--no-validate"])),
            (false, false)
        );
    }

    #[test]
    fn deltaangaben_als_zahl_oder_m() {
        assert!(looks_like_delta("+2"));
        assert!(looks_like_delta("-1"));
        assert!(looks_like_delta("3"));
        assert!(looks_like_delta("0"));
        assert!(looks_like_delta("-M"));
        assert!(looks_like_delta("+m"));

        // Was nicht als Stufe taugt, darf nicht als Dateiname durchgehen.
        assert!(!looks_like_delta("M"));
        assert!(!looks_like_delta("--dry-run"));
        assert!(!looks_like_delta("2,5"));
        assert!(!looks_like_delta("++2"));
        assert!(!looks_like_delta(""));
        assert!(!looks_like_delta("Bauplan.sbp"));

        assert_eq!(parse_delta("+2").unwrap(), 2);
        assert_eq!(parse_delta("-1").unwrap(), -1);
        assert_eq!(parse_delta("4").unwrap(), 4);
        assert_eq!(parse_delta("  -3  ").unwrap(), -3);
        assert_eq!(parse_delta("-M").unwrap(), -1);
        assert_eq!(parse_delta("+M").unwrap(), 1);
        assert_eq!(parse_delta("-m").unwrap(), -1);
        assert_eq!(parse_delta("+m").unwrap(), 1);
        assert_eq!(parse_delta("2147483647").unwrap(), 2_147_483_647);
    }

    #[test]
    fn unbrauchbare_stufen_melden_sich() {
        let _halt = deutsch();

        let error = parse_delta("0").unwrap_err();
        assert!(error.message.contains("Delta 0"));

        let error = parse_delta("Mk6").unwrap_err();
        assert!(error.message.contains("Mk6"));
        assert!(error.message.contains("+2"));

        // Zu große Zahlen bleiben abgelehnt (die Stufe selbst begrenzt der Kern auf Mk1 … Mk6).
        assert!(parse_delta("2147483648").is_err());
    }

    #[test]
    fn unbekannte_optionen_und_fehlende_werte() {
        let _halt = deutsch();

        let error = run(&argumente(&["--unbekannt"])).unwrap_err();
        assert!(error.message.contains("Unbekannte Option"));

        for option in ["--save", "-o", "--dump", "--lang"] {
            let error = run(&argumente(&[option])).unwrap_err();
            assert!(error.message.contains(option), "{option}: {error:?}");
        }

        assert!(run(&argumente(&["--lang=franzoesisch"])).is_err());
        assert!(run(&argumente(&["--dump", "kein"])).is_err());

        // Eine Stufe wird nicht als Option gelesen: die Datei fehlt erst danach.
        let error = run(&argumente(&["gibt-es-nicht.sbp", "-1"])).unwrap_err();
        assert!(error.message.contains("Datei nicht gefunden"));
    }

    #[test]
    fn zu_viele_angaben_bei_datei_und_ordner() {
        let _halt = deutsch();

        let error = run(&argumente(&["A.sbp", "-1", "zuviel"])).unwrap_err();
        assert!(error.message.contains("Zu viele Angaben"));

        let ordner = std::env::temp_dir().join("sbp-cli-prufung").to_string_lossy().to_string();
        let _ = fs::remove_dir_all(&ordner);
        fs::create_dir_all(&ordner).expect("Prüfordner anlegen");

        let error = run(&argumente(&[&ordner, "-1", "-o", "Ziel.sbp"])).unwrap_err();
        assert!(error.message.contains("-o ist bei einem Verzeichnis nicht möglich"));

        let error = run(&argumente(&[&ordner, "-1", "zuviel"])).unwrap_err();
        assert!(error.message.contains("Für einen Ordner nur"));

        let _ = fs::remove_dir_all(&ordner);
    }

    #[test]
    fn report_datei_bekommt_den_stapel_bericht() {
        let _halt = deutsch();
        assert!(usage().contains("--report"));

        let ordner = std::env::temp_dir().join("sbp-cli-report");
        let ordner_text = ordner.to_string_lossy().to_string();
        let bericht = ordner.join("bericht.txt").to_string_lossy().to_string();
        let _ = fs::remove_dir_all(&ordner);
        fs::create_dir_all(&ordner).expect("Prüfordner anlegen");

        // Der Prüfordner ist leer – auch dann muss der Bericht als Datei dastehen.
        let code = run(&argumente(&[&ordner_text, "-1", "--report", &bericht])).unwrap();
        assert_eq!(code, 0);

        let text = fs::read_to_string(&bericht).expect("Bericht lesen");
        assert!(text.starts_with("Dateien: 0"), "{text}");
        assert!(text.ends_with('\n'), "der Bericht endet mit Zeilenumbruch");
        assert!(!text.contains("\r"), "der Bericht schreibt \\n, nicht \\r\\n");
        assert_eq!(fs::read(&bericht).unwrap()[0], b'D', "kein BOM vor dem Bericht");

        // Ein fehlender Berichtordner wird angelegt.
        let tief = ordner.join("neu").join("tief.txt").to_string_lossy().to_string();
        run(&argumente(&[&ordner_text, "-1", "--report", &tief])).unwrap();
        assert!(Path::new(&tief).exists(), "Bericht im neu angelegten Unterordner");

        let _ = fs::remove_dir_all(&ordner);
    }

    #[test]
    fn report_ohne_stapelverarbeitung_meldet_sich() {
        let _halt = deutsch();

        // Ohne Zieldatei ist der Aufruf unvollständig.
        let error = run(&argumente(&["--report"])).unwrap_err();
        assert!(error.message.contains("--report"));

        // Einen Stapel-Bericht gibt es nur bei <verzeichnis> <Delta> – nicht bei info,
        // nicht bei einer einzelnen Datei und nicht bei den Gruppenbefehlen.
        let datei = "bericht.txt";
        for args in [
            vec!["info", "irgendein.sbp", "--report", datei],
            vec!["irgendein.sbp", "-1", "--report", datei],
            vec!["groups-list", "irgendein-ordner", "--report", datei],
        ] {
            let error = run(&argumente(&args)).unwrap_err();
            assert!(error.message.contains("Stapelverarbeitung"), "{args:?}: {error:?}");
        }
    }

    #[test]
    fn zeichenvergleich_wie_die_cs_fassung() {
        // Trennende Zeichen: '_' steht vor Buchstaben, Ziffern und andern Satzzeichen; die andern
        // Satzzeichen stehen vor Buchstaben. Ziffern werden Zeichen für Zeichen verglichen, nicht
        // als Zahl – deshalb steht `Mk10` vor `Mk2` und vor `Mk9`.
        assert_eq!(culture_cmp("A_B", "AA"), Ordering::Less);
        assert_eq!(culture_cmp("Build_", "BuildA"), Ordering::Less);
        assert_eq!(culture_cmp("Build_Pipeline", "Build_PipelineMK2"), Ordering::Less);
        assert_eq!(culture_cmp("Mk10", "Mk9"), Ordering::Less);
        assert_eq!(culture_cmp("Mk2", "Mk10"), Ordering::Greater);
        assert_eq!(culture_cmp("a-b", "a_b"), Ordering::Greater);
        assert_eq!(culture_cmp("a_b", "ab"), Ordering::Less);
        assert_eq!(culture_cmp("a b", "ab"), Ordering::Less);
        assert_eq!(culture_cmp("a.b", "ab"), Ordering::Less);
        assert_eq!(culture_cmp("a'b", "ab"), Ordering::Less);
        assert_eq!(culture_cmp("a_1", "a1"), Ordering::Less);
        assert_eq!(culture_cmp("Build_01", "Build01"), Ordering::Less);
        assert_eq!(culture_cmp("Build_1x1", "Build1x1"), Ordering::Less);
        assert_eq!(culture_cmp("a1", "ab"), Ordering::Less);
        assert_eq!(culture_cmp("1x1", "xy"), Ordering::Less);
        assert_eq!(culture_cmp("gleich", "gleich"), Ordering::Equal);
        // Buchstaben vergleicht die C#-Fassung Groß-/Kleinschreibung-unabhängig: byte-genau
        // stünde `Build_PipeSupport…` vor `Build_Pipeline…`, in beiden Fassungen umgekehrt.
        assert_eq!(culture_cmp("a", "B"), Ordering::Less);
        assert_eq!(
            culture_cmp("Build_PipelineMK2", "Build_PipeSupportStackable"),
            Ordering::Less
        );
        assert_eq!(
            culture_cmp("Build_PipelineSupportWallHole", "Build_PipeSupportStackable"),
            Ordering::Less
        );
        // Gleiche Grundform: der Kleinbuchstabe steht zuerst – gemessen an `Comparer<string>.Default`
        // (de-DE und Invariant ergeben dasselbe), byte-genau wäre es umgekehrt.
        assert_eq!(culture_cmp("Build_Filter", "Build_FILTER"), Ordering::Less);
        assert_eq!(culture_cmp("Mk6", "MK6"), Ordering::Less);
        assert_eq!(culture_cmp("Build_PipelineMk2", "Build_PipelineMK2"), Ordering::Less);
        assert_eq!(culture_cmp("Komponente", "KOMPONENTE"), Ordering::Less);
        assert_eq!(culture_cmp("Ärger", "ärger"), Ordering::Greater);
        assert_eq!(culture_cmp("Build_Roof_A_01", "Build_Roof_a_01"), Ordering::Greater);
    }

    #[test]
    fn materialbezeichnungen_der_stufen() {
        assert_eq!(material_label(1), "Mk1 (Desc_IronPlate)");
        assert_eq!(material_label(4), "Mk4 (Desc_SteelPlateReinforced)");
        assert_eq!(material_label(6), "Mk6 (Desc_FicsiteMesh + Desc_TimeCrystal)");

        // Stufen außerhalb der Tabelle bleiben als Zahl stehen.
        assert_eq!(material_label(0), "Mk0 ()");
        assert_eq!(material_label(7), "Mk7");
    }

    #[test]
    fn pfad_der_gruppen_datei() {
        let ordner = std::env::temp_dir().join("sbp-cli-gruppen").to_string_lossy().to_string();
        let _ = fs::remove_dir_all(&ordner);
        fs::create_dir_all(&ordner).expect("Prüfordner anlegen");

        // Ohne eigene Angabe: die Gruppen-Datei im Ordner (oder eine darüber).
        let pfad = group_file_path(&ordner, None);
        assert!(pfad.ends_with(save_groups::FILE_NAME));
        assert!(pfad.starts_with(&ordner));

        // Eigene Angabe als Ordner: wieder der Standardname darin.
        let im_ordner = group_file_path(&ordner, Some(&ordner));
        assert!(im_ordner.ends_with(save_groups::FILE_NAME));

        // Eigene Angabe als Datei: genau diese Datei, als absoluter Pfad.
        let frei = group_file_path(&ordner, Some("eigene-gruppen.json"));
        assert!(frei.ends_with("eigene-gruppen.json"));
        assert!(!Path::new(&frei).is_relative());

        // Leerangaben zählen nicht als Angabe.
        assert_eq!(group_file_path(&ordner, Some("   ")), pfad);

        let _ = fs::remove_dir_all(&ordner);
    }

    #[test]
    fn hilfetext_und_auswahl_der_zahlen() {
        let _halt = deutsch();

        let text = usage();
        assert!(text.starts_with("Verwendung:"));
        assert!(text.contains("groups-extract"));
        assert!(text.contains("--no-pipes"));
        // Gegenlesen ist Standard, die beiden Flaggen stehen in der Hilfe.
        assert!(text.contains("--validate"));
        assert!(text.contains("--no-validate"));
        assert!(text.contains("Gegenlesen ist bei Schreibläufen Standard"));

        locale::set(Some("en"));
        assert!(usage().starts_with("Usage:"));
        assert!(usage().contains("--no-validate"));
        assert!(usage().contains("re-reading is the default for write runs"));

        let ergebnis = EditResult::new("A.sbp", "A [Mk6].sbp".to_string());
        assert_eq!(summary_count(&ergebnis, |masse| masse.object_count), 0);
        assert!(ergebnis.warnings().is_empty());
    }
}

//! Die Oberfläche selbst: Kopf, Zielfeld, Gruppierung, Einstellung, Ergebnistabelle mit Filtern,
//! Warnungsfeld, Fortschritt und Protokoll – derselbe Aufbau und dieselben Meldungen wie
//! `MainWindow.xaml` mit seinem code-behind in der C#-Fassung.
//!
//! Der Kern wird nicht nachgebaut: eingelesen und gefahren wird über `batch::scan_target_with`
//! und `batch::run_with`, gruppiert über `save_groups`. Beide melden jede Datei einem Haken.
//! Die Oberfläche hängt diese Haken an einen eigenen Faden, damit das Fenster beim Einlesen und
//! Fahren responsiveness bleibt; der Faden schickt fertige Zeilen über einen Kanal ins Fenster
//! und bittet egui mit `request_repaint` um ein neues Bild.

use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Receiver;
use std::sync::Arc;
use std::time::{Duration, Instant};

use egui::{
    Align, Checkbox, Color32, Context, CornerRadius, Frame, Id, Key, Layout, Margin, Panel,
    ProgressBar, RichText, ScrollArea, Sense, Stroke, StrokeKind, TextEdit, Ui, ViewportCommand,
};
use egui_extras::{Column, TableBuilder};

use sbpupdowngrade_core::batch::{self, BatchItem, BatchOptions};
use sbpupdowngrade_core::error::SbpError;
use sbpupdowngrade_core::{locale, save_groups};

use crate::rows::{self, ItemView, Row};
use crate::settings::Settings;
use crate::table::{self, COLUMNS};
use crate::{strings, theme};

/// Höhe einer Tabellenzeile.
const ROW_HEIGHT: f32 = 24.0;

/// Höhe der Kopfzeile: Spaltentitel über dem eigenen Filterfeld.
const HEADER_HEIGHT: f32 = 44.0;

/// Breiten- und Filteränderungen gebündelt merken (C# `DispatcherTimer`, 400 ms).
const SAVE_DELAY_MS: u64 = 400;

/// Seitlicher Zellrand jeder Tabellenzelle – egui misst Spalten als Innenbreite, der Rand kommt
/// auf jede Spalte noch obendrauf und muss deshalb von der verfügbaren Breite abgehen.
const CELL_SIDE_MARGIN: f32 = 5.0;

/// Änderung des Tabellenraums, ab der die Tabelle neu geplant wird (egui-Punkte). Kleinere
/// Unterschiede – etwa ein Laufbalken rechts in der Tabelle – sollen nicht jedes Bild neu bauen.
const RESIZE_STEP: f32 = 8.0;

/// Protokollzeilen, die das Anzeigefeld höchstens zeigt (das gespeicherte Protokoll bleibt voll).
const LOG_VIEW_LINES: usize = 600;

/// Warnungen, die das Warnungsfeld höchstens zeigt (wie die C#-Fassung).
const WARNING_VIEW_LIMIT: usize = 300;

/// Was der Hintergrundfaden gerade tut.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Job {
    Scan,
    Run,
    Extract,
    Apply,
}

/// Meldung des Hintergrundfadens an das Fenster.
enum Msg {
    /// Fertige Tabellenzeile (`Register` der C#-Fassung).
    Row(ItemView),

    /// Statuszeile unter der Tabelle.
    Status(String),

    /// Protokollzeile.
    Log(String),

    /// Bericht des Durchlaufs: sein Text kommt ins Protokoll.
    Report(String),

    /// Fortschritt 0..1; `None` stellt die Anzeige zurück.
    Progress(Option<f32>),

    /// Gelesene Stapel-einträge: Gruppenspalte und Zusammenfassung brauchen sie.
    Items(Vec<BatchItem>),

    /// Spielstandpfad, den die Gruppierung tatsächlich benutzt hat.
    SavePath(String),

    /// Fehler mit kurzer Meldung und Erklärung; leerer `status` lässt die Statuszele unberührt.
    Failure {
        status: String,
        message: String,
        cause: Option<String>,
    },

    /// Gruppen-Index aus der Gruppen-Datei des Ordners (im Hintergrundfaden vorgelesen).
    GroupIndex(HashMap<String, String>),

    /// Hinweistext im Gruppenfeld: Gruppenzahl oder „keine Gruppen-Datei“.
    GroupsHint(String),

    /// Der Faden ist fertig.
    Done(Job),
}

/// Rückfrage vor dem Einspielen einer Gruppierung (C# `ConfirmGroupApply`).
struct Confirm {
    directory: String,
    save: String,
}

/// Die Oberfläche.
pub struct App {
    /// Fensterkontext: der Hintergrundfaden bittet damit um ein neues Bild.
    ctx: Context,

    settings: Settings,

    rows: Vec<Row>,

    /// Zeile zu einem Dateipfad (C# `_rowForPath`).
    row_for_path: HashMap<String, usize>,

    /// Gelesene Stapel-einträge, nach Pfad (C# `_items`).
    items: HashMap<String, BatchItem>,

    /// Häkchen dieser Sitzung, gemerkt beim Neu einlesen (C# `_selectionMemory`).
    selection_memory: HashMap<String, bool>,

    /// Über Starts hinweg abgewählte Dateinamen dieses Ziels, verglichen ohne Groß-/Kleinschreibung.
    remembered: HashSet<String>,

    selection_key: String,

    /// Während des Einlesens werden Abwahlen nicht vorgemerkt – sonst wäre der Stand halbvoll.
    loading: bool,

    busy: bool,

    /// Gruppen-Datei des Blueprint-Ordners: Name ohne Endung → „Gruppe / Untergruppe“.
    group_index: Option<HashMap<String, String>>,

    groups_hint: String,

    log: Vec<String>,

    status: String,

    /// Zeile über dem Warnungsfeld (C# `WarningSummary`).
    summary: String,

    warnings: Vec<String>,

    progress: f32,

    target: String,
    save_path: String,

    filters: HashMap<String, String>,

    /// Vorgemerkte Spaltenbreiten; fehlt eine Spalte, gilt die Standardbreite dieses Fensters.
    /// Vorgemerkt wird in egui-Punkten, gemerkt in Gerätepixeln – dieselbe Einheit, die die
    /// UI-Automation an den Bedienelementen misst.
    saved_widths: HashMap<String, f32>,

    /// Verhältnis von Gerätepixeln zu egui-Punkten (Bildskalierung des Fensters).
    scale: f32,

    /// Erhöht sich beim Zurücksetzen: damit legt die Tabelle eine neue Zustandsstufe an.
    table_epoch: u64,

    /// Gemessene Spaltenbreiten der letzten Bildphase. Gezogen ist nur, was sich von Bildphase zu
    /// Bildphase ändert, während der Tabellenraum gleich breit blieb – ohne dieses Gedächtnis
    /// würden schon beim Start alle Spaltenbreiten gemerkt und folgten dem Fenster nicht mehr.
    last_widths: Vec<f32>,

    /// Breite des Tabellenraums in der letzten Bildphase (egui-Punkte).
    last_table_width: f32,

    /// Sichtbare Zeilen dieser Bildphase (Indizes in `rows`).
    visible: Vec<usize>,

    // Bedienelemente, damit der Faden das Fenster nicht anfassen muss.
    stages: i32,
    downgrade: bool,
    adjust_cost: bool,
    convert_pipes: bool,
    update_groups: bool,
    dry_run: bool,
    in_place: bool,
    recursive: bool,
    overwrite: bool,
    validate: bool,

    confirm: Option<Confirm>,

    tx: std::sync::mpsc::Sender<Msg>,
    rx: Receiver<Msg>,

    cancel: Arc<AtomicBool>,

    /// Zeitpunkt, zu dem Breiten und Filter vorgemerkt werden sollen.
    save_due: Option<Instant>,

    /// Fensterlage und -größe, wie sie beim Schließen gemerkt werden.
    window: (f32, f32, f32, f32),

    /// Zieldatei des Bildnachweises (`--bild <pfad>`), leer, wenn kein Bild verlangt wurde.
    bild: Option<String>,
}

impl App {
    /// Oberfläche anlegen: Theme legen, Sprache und Zielpfad setzen, Vorgabens zurückholen.
    pub fn new(cc: &eframe::CreationContext<'_>, args: &[String], settings: Settings) -> Self {
        theme::apply(&cc.egui_ctx);

        let target = initial_target(args, &settings);

        let (tx, rx) = std::sync::mpsc::channel();

        let mut app = Self {
            ctx: cc.egui_ctx.clone(),
            settings,
            rows: Vec::new(),
            row_for_path: HashMap::new(),
            items: HashMap::new(),
            selection_memory: HashMap::new(),
            remembered: HashSet::new(),
            selection_key: String::new(),
            loading: false,
            busy: false,
            group_index: None,
            groups_hint: String::new(),
            log: Vec::new(),
            status: strings::ready(),
            summary: strings::dash(),
            warnings: Vec::new(),
            progress: 0.0,
            target,
            save_path: String::new(),
            filters: HashMap::new(),
            saved_widths: HashMap::new(),
            table_epoch: 0,
            last_widths: Vec::new(),
            last_table_width: 0.0,
            visible: Vec::new(),
            stages: 1,
            downgrade: false,
            adjust_cost: true,
            convert_pipes: true,
            update_groups: true,
            dry_run: false,
            in_place: false,
            recursive: true,
            overwrite: true,
            validate: false,
            confirm: None,
            tx,
            rx,
            cancel: Arc::new(AtomicBool::new(false)),
            save_due: None,
            window: (0.0, 0.0, -1.0, -1.0),
            bild: initial_bild(args),
            scale: cc.egui_ctx.pixels_per_point().max(0.5),
        };

        app.restore_preferences();
        app.reload_group_index(&app.target.clone());

        app.log_line(&strings::startup_line_one());
        app.log_line(&strings::startup_line_two());
        app.log_line(&strings::startup_line_three());

        app.ctx
            .send_viewport_cmd(ViewportCommand::Title(strings::window_title()));

        // Steht ein Ziel da, wird es gleich eingelesen – wie in der C#-Fassung.
        if !app.target.is_empty() {
            app.start_scan();
        }

        app
    }

    /// Vorgabens in die Bedienelemente zurückholen.
    fn restore_preferences(&mut self) {
        self.convert_pipes = self.settings.convert_pipes;
        self.recursive = self.settings.recursive;
        self.adjust_cost = self.settings.keep_cost;
        self.update_groups = self.settings.update_groups;
        self.dry_run = self.settings.dry_run;
        self.in_place = self.settings.in_place;
        self.validate = self.settings.validate;
        self.overwrite = self.settings.overwrite;
        self.downgrade = self.settings.downgrade;
        self.stages = self.settings.stages.clamp(1, 6) as i32;

        // Der Zielpfad kommt allein aus `initial_target`: ein Startargument hat den Vorrang,
        // ohne Argument greift der gemerkte Pfad (genau so entscheidet die C#-Fassung).
        self.save_path = self.settings.save_path.clone();
        self.filters = self.settings.column_filters.clone();

        for (key, width) in &self.settings.column_widths {
            self.saved_widths.insert(key.clone(), width / self.scale);
        }
    }

    // --------------------------------------------------------------- Bedienung

    fn on_open_folder(&mut self) {
        let target = self.target.trim().to_string();

        let folder = if Path::new(&target).is_dir() {
            target
        } else if let Some(parent) = Path::new(&target).parent() {
            parent.to_string_lossy().to_string()
        } else {
            std::env::current_dir()
                .map(|directory| directory.to_string_lossy().to_string())
                .unwrap_or_default()
        };

        let opened = if cfg!(windows) {
            std::process::Command::new("explorer.exe").arg(&folder).spawn()
        } else {
            std::process::Command::new("xdg-open").arg(&folder).spawn()
        };

        if let Err(error) = opened {
            self.log_line(&strings::folder_open_failed().replace("{error}", &error.to_string()));
        }
    }

    fn on_save_log(&mut self) {
        let title = strings::save_log_title();
        let name = strings::log_file_name();

        let path = rfd::FileDialog::new()
            .set_title(title)
            .set_file_name(name)
            .add_filter("Textdatei (*.txt)", &["txt"])
            .add_filter("Alle Dateien (*.*)", &["*"])
            .save_file();

        let Some(path) = path else { return };

        // Dasselbe Bild wie die C#-Fassung: UTF-8 mit Zeichenkennung, eine Zeile pro Protokollzeile.
        let text = String::from("\u{feff}") + &self.log.join("\n");

        match std::fs::write(&path, text) {
            Ok(()) => {
                let line = strings::log_written().replace("{path}", &path.display().to_string());
                self.log_line(&line);
            }
            Err(error) => self.log_line(&format!("{}: {}", strings::failed(), error)),
        }
    }

    fn on_pick_folder(&mut self) {
        let title = strings::pick_folder_title();
        let current = self.target.trim().to_string();

        let mut dialog = rfd::FileDialog::new().set_title(title);

        if !current.is_empty() && Path::new(&current).is_dir() {
            dialog = dialog.set_directory(&current);
        }

        if let Some(folder) = dialog.pick_folder() {
            self.target = folder.to_string_lossy().to_string();
            self.start_scan();
        }
    }

    fn on_pick_file(&mut self) {
        let title = strings::pick_file_title();

        let file = rfd::FileDialog::new()
            .set_title(title)
            .add_filter("Satisfactory Blueprint (*.sbp)", &["sbp"])
            .add_filter("Alle Dateien (*.*)", &["*"])
            .pick_file();

        if let Some(file) = file {
            self.target = file.to_string_lossy().to_string();
            self.start_scan();
        }
    }

    /// Flaggenknopf: Sprache umstellen. Beschriftungen folgen sogleich, Zeilentexte beim nächsten Einlesen.
    fn on_toggle_language(&mut self) {
        locale::set(Some(if locale::english() { "de" } else { "en" }));
        self.settings.language = locale::code().to_string();

        let line = strings::language_changed().replace("{name}", language_name());
        self.log_line(&line);

        self.save_preferences();
        self.settings.save();

        let target = self.target.clone();
        self.reload_group_index(&target);

        // Gelesene Zeilen tragen noch die alte Sprache – neu einlesen, dann stehen sie übersetzt da
        // (C# `OnToggleLanguage` startet dasselbe Neueinlesen, und damit wird auch die Statuszeile
        // in der neuen Sprache geschrieben).
        if !self.items.is_empty() && !self.busy {
            self.start_scan();
        } else {
            self.update_summary();
        }
    }

    fn on_clear_filters(&mut self) {
        self.filters.clear();
        self.save_filters();
        self.settings.save();
        self.say(strings::filters_cleared());
    }

    fn on_reset_widths(&mut self) {
        self.saved_widths.clear();
        self.settings.column_widths.clear();
        self.table_epoch += 1;
        self.last_widths.clear();
        self.last_table_width = 0.0;
        self.settings.save();
        self.say(strings::widths_reset());
    }

    // ------------------------------------------------------------- Einlesen und Fahren

    fn start_scan(&mut self) {
        if self.busy {
            return;
        }

        let target = self.target.trim().to_string();

        if target.is_empty() {
            self.say(strings::target_missing());
            return;
        }

        self.remember_deselections();
        self.clear_results();

        self.selection_key = selection_key(&target);
        self.remembered = match self.settings.deselected.get(&self.selection_key) {
            Some(names) => names.iter().map(|name| name.to_lowercase()).collect(),
            None => HashSet::new(),
        };
        self.loading = true;

        self.busy = true;
        self.progress = 0.0;
        self.say(strings::scanning());

        let target_for_index = target.clone();
        let options = self.build_options();
        let (tx, ctx, cancel) = (self.tx.clone(), self.ctx.clone(), self.cancel.clone());

        cancel.store(false, Ordering::Relaxed);

        std::thread::spawn(move || {
            let read = Cell::new(0usize);

            let on_read = |item: &BatchItem| {
                let done = read.get() + 1;
                read.set(done);

                let _ = tx.send(Msg::Row(rows::view_of(item)));
                let text = strings::read_progress().replace("{done}", &done.to_string());
                let _ = tx.send(Msg::Status(text));
                ctx.request_repaint();
            };

            match batch::scan_target_with(&target, &options, Some(&on_read)) {
                Ok(items) => {
                    let count = items.len();
                    let _ = tx.send(Msg::Items(items));

                    let text = strings::read_done()
                        .replace("{count}", &count.to_string())
                        .replace("{target}", &target);
                    let _ = tx.send(Msg::Log(text));
                }
                Err(error) => {
                    let _ = tx.send(Msg::Failure {
                        status: strings::read_failed(),
                        message: error.message.clone(),
                        cause: error.explanation.clone(),
                    });
                }
            }

            // Die Gruppenspalte braucht die Gruppen-Datei des Ordners – hier außerhalb des Fensters.
            preload_group_index(&tx, &target_for_index);

            let _ = tx.send(Msg::Done(Job::Scan));
            ctx.request_repaint();
        });
    }

    fn start_run(&mut self) {
        if self.busy {
            return;
        }

        if self.items.is_empty() {
            self.say(strings::scan_first());
            return;
        }

        let mut run_items: Vec<BatchItem> = Vec::new();
        let mut skipped_names: Vec<String> = Vec::new();

        for row in self.rows.iter() {
            match self.items.get(&row.path) {
                Some(item) if row.selected => run_items.push(item.clone()),
                Some(_) => skipped_names.push(row.file_name.clone()),
                None => {}
            }
        }

        if run_items.is_empty() {
            self.log_line(&strings::nothing_selected_log());
            self.say(strings::nothing_selected());
            return;
        }

        let total = run_items.len();
        let all = self.items.len();
        let options = self.build_options();
        let delta = options.delta;
        let dry = if options.dry_run {
            strings::dry_run_suffix()
        } else {
            String::new()
        };

        let text = strings::run_start()
            .replace("{delta}", &signed(delta))
            .replace("{selected}", &total.to_string())
            .replace("{total}", &all.to_string())
            .replace("{dry}", &dry);
        self.log_line(&text);

        if !skipped_names.is_empty() {
            let text = strings::unselected_log()
                .replace("{count}", &skipped_names.len().to_string())
                .replace("{names}", &joined_names(&skipped_names));
            self.log_line(&text);
        }

        self.save_preferences();
        self.settings.save();

        self.busy = true;
        self.progress = 0.0;
        self.say(strings::processing());

        let (tx, ctx, cancel) = (self.tx.clone(), self.ctx.clone(), self.cancel.clone());

        cancel.store(false, Ordering::Relaxed);

        std::thread::spawn(move || {
            let done = Cell::new(0usize);

            let on_progress = |item: &BatchItem| {
                let finished = done.get() + 1;
                done.set(finished);

                let _ = tx.send(Msg::Row(rows::view_of(item)));
                let _ = tx.send(Msg::Progress(Some(finished as f32 / total as f32)));

                let text = strings::run_progress()
                    .replace("{done}", &finished.to_string())
                    .replace("{total}", &total.to_string());
                let _ = tx.send(Msg::Status(text));
                ctx.request_repaint();
            };

            let on_cancel = || cancel.load(Ordering::Relaxed);

            let report = batch::run_with(run_items, &options, Some(&on_progress), Some(&on_cancel));

            let summary = strings::run_done()
                .replace("{written}", &report.written.to_string())
                .replace("{skipped}", &report.skipped.to_string())
                .replace("{failed}", &report.failed.to_string());

            if report.cancelled {
                let _ = tx.send(Msg::Log(strings::cancelled()));
                let _ = tx.send(Msg::Status(strings::cancelled()));
            } else {
                let _ = tx.send(Msg::Report(report.text()));
                let _ = tx.send(Msg::Status(summary));
            }

            let _ = tx.send(Msg::Items(report.items));
            let _ = tx.send(Msg::Done(Job::Run));
            ctx.request_repaint();
        });
    }

    // ------------------------------------------------------------------ Gruppierung

    fn start_groups(&mut self, apply: bool) {
        if self.busy {
            return;
        }

        let directory = match blueprint_directory(&self.target) {
            Some(directory) => directory,
            None => {
                self.say(strings::groups_folder_missing());
                return;
            }
        };

        let save_text = self.save_path.trim().to_string();

        self.busy = true;
        self.progress = 0.0;
        self.say(if apply {
            strings::groups_applying()
        } else {
            strings::groups_reading()
        });

        let group_file = save_groups::resolve_group_file(&directory)
            .unwrap_or_else(|| save_groups::default_path(&directory));

        let (tx, ctx, cancel) = (self.tx.clone(), self.ctx.clone(), self.cancel.clone());

        cancel.store(false, Ordering::Relaxed);

        std::thread::spawn(move || {
            let job = if apply { Job::Apply } else { Job::Extract };

            if apply {
                match App::apply_groups(&directory, &group_file, &save_text) {
                    Ok(report) => send_lines(&tx, &report_lines(&report)),
                    Err(error) => send_failure(&tx, error),
                }
            } else {
                match App::extract_groups(&directory, &group_file, &save_text) {
                    Ok((used_save, file, sync)) => {
                        send_lines(&tx, &extract_lines(&used_save, &file, &group_file, &sync));
                        let _ = tx.send(Msg::SavePath(used_save));
                    }
                    Err(error) => send_failure(&tx, error),
                }
            }

            let _ = tx.send(Msg::Done(job));
            ctx.request_repaint();
        });
    }

    /// „Gruppen holen“: Gruppierung des Spielstands in die Gruppen-Datei des Ordners schreiben.
    fn extract_groups(
        directory: &str,
        group_file: &str,
        save_text: &str,
    ) -> Result<(String, save_groups::BlueprintGroupFile, save_groups::GroupSyncReport), SbpError> {
        let used_save = save_groups::resolve_save(non_empty(save_text), Some(directory))?;

        let (file, sync) = save_groups::extract_with_sync(&used_save, group_file, directory)?;

        Ok((used_save, file, sync))
    }

    /// „Gruppen einsetzen“: gespeicherte Gruppierung in den Spielstand zurückschreiben.
    fn apply_groups(
        directory: &str,
        group_file: &str,
        save_text: &str,
    ) -> Result<save_groups::GroupChangeReport, SbpError> {
        if !Path::new(group_file).is_file() {
            return Err(SbpError::with(
                strings::groups_file_missing().replace("{path}", group_file),
                strings::groups_file_missing_cause(),
            ));
        }

        let used_save = save_groups::resolve_save(non_empty(save_text), Some(directory))?;

        let names = save_groups::disk_blueprint_names(directory);
        let known = if names.is_empty() { None } else { Some(names) };

        save_groups::apply(&used_save, group_file, None, known, false)
    }

    // ------------------------------------------------------------- Gruppen-Index

    /// Gruppen-Datei im Blueprint-Ordner lesen: Name → „Gruppe / Untergruppe“ für die Gruppenspalte.
    fn reload_group_index(&mut self, target: &str) {
        self.group_index = None;

        let directory = match blueprint_directory(target) {
            Some(directory) => directory,
            None => {
                self.groups_hint = String::new();
                return;
            }
        };

        let group_file = match save_groups::resolve_group_file(&directory) {
            Some(path) => path,
            None => {
                self.groups_hint = strings::groups_hint_missing();
                return;
            }
        };

        match save_groups::load_file(&group_file) {
            Ok(file) => {
                self.group_index = Some(save_groups::group_index(&file));

                self.groups_hint = strings::groups_hint_counts()
                    .replace("{groups}", &file.categories.len().to_string())
                    .replace("{blueprints}", &file.blueprint_count.to_string());
            }
            Err(error) => {
                self.groups_hint = strings::groups_hint_missing();
                self.log_line(&format!("{}: {}", strings::failed(), error.message));
                self.log_cause(error.explanation.as_deref());
            }
        }

        self.regroup_rows();
    }

    /// Gruppenspalte aller Zeilen aus dem Gruppen-Index neu setzen.
    fn regroup_rows(&mut self) {
        for row in self.rows.iter_mut() {
            let output = self
                .items
                .get(&row.path)
                .and_then(|item| item.result.as_ref())
                .map(|result| result.output_path.clone());

            row.group = group_of(&self.group_index, &row.path, output.as_deref());
        }
    }

    // ------------------------------------------------------------- Auswahl gemerkt

    /// Abgewählte Blueprints dieses Ziels vormerk – sie stehen beim nächsten Start wieder abgewählt.
    fn remember_deselections(&mut self) {
        if self.loading || self.selection_key.is_empty() {
            return;
        }

        let mut names: Vec<String> = Vec::new();
        let mut seen: HashSet<String> = HashSet::new();

        for row in self.rows.iter() {
            if row.selected {
                continue;
            }

            let name = stemless(&row.path);

            if seen.insert(name.to_lowercase()) {
                names.push(name);
            }
        }

        if names.is_empty() {
            self.settings.deselected.remove(&self.selection_key);
        } else {
            self.settings
                .deselected
                .insert(self.selection_key.clone(), names);
        }
    }

    /// Häkchen dieses Blueprints aus dem vorherigen Einlesen derselben Sitzung.
    fn was_off_this_session(&self, path: &str) -> bool {
        if self.selection_memory.get(path) == Some(&false) {
            return true;
        }

        self.selection_memory.get(&by_stem(path)) == Some(&false)
    }

    /// Stand dieser Datei in den gemerkten Abwahlen dieses Ziels: über den reinen Dateinamen.
    fn was_off_from_before(&self, path: &str) -> bool {
        self.remembered.contains(&stemless(path).to_lowercase())
    }

    fn register(&mut self, view: &ItemView) {
        let output = view.output.clone();

        if let Some(&index) = self.row_for_path.get(&view.path) {
            let row = &mut self.rows[index];
            row.refresh(view);
            row.group = group_of(&self.group_index, &view.path, output.as_deref());
            return;
        }

        let mut row = Row::new(&view.path);
        row.selected = !self.was_off_this_session(&view.path) && !self.was_off_from_before(&view.path);
        row.refresh(view);
        row.group = group_of(&self.group_index, &view.path, output.as_deref());

        self.row_for_path.insert(view.path.clone(), self.rows.len());
        self.rows.push(row);
    }

    fn clear_results(&mut self) {
        self.selection_memory.clear();

        for row in self.rows.iter() {
            self.selection_memory.insert(row.path.clone(), row.selected);
        }

        self.rows.clear();
        self.row_for_path.clear();
        self.items.clear();
        self.warnings.clear();
        self.visible.clear();
    }

    // --------------------------------------------------------------- Zusammenfassung

    /// Warnungsliste aus allen Zeilen neu aufstellen.
    fn refresh_warnings(&mut self) {
        self.warnings.clear();

        let mut total = 0usize;

        for row in self.rows.iter() {
            for warning in row.warnings.iter() {
                total += 1;

                if self.warnings.len() < WARNING_VIEW_LIMIT {
                    self.warnings.push(format!("{}: {}", row.file_name, warning));
                }
            }
        }

        if total > self.warnings.len() {
            let text = strings::more_warnings()
                .replace("{count}", &(total - self.warnings.len()).to_string());
            self.warnings.push(text);
        }
    }

    /// Zeile über dem Warnungsfeld: Kenzzahlen aller gelesenen Blueprints (C# `UpdateSummary`).
    fn update_summary(&mut self) {
        let mut belts = 0i64;
        let mut lifts = 0i64;
        let mut pipes = 0i64;
        let mut pumps = 0i64;
        let mut changeable = 0usize;
        let mut broken = 0usize;

        for item in self.items.values() {
            match &item.summary {
                Some(summary) => {
                    belts += summary.belt_count() as i64;
                    lifts += summary.lift_count() as i64;
                    pipes += summary.pipe_count() as i64;
                    pumps += summary.pump_count() as i64;
                }
                None => broken += 1,
            }

            if item.max_mk() > 0 {
                changeable += 1;
            }
        }

        let mut text = strings::summary_line()
            .replace("{blueprints}", &self.items.len().to_string())
            .replace("{belts}", &belts.to_string())
            .replace("{lifts}", &lifts.to_string())
            .replace("{pipes}", &pipes.to_string())
            .replace("{pumps}", &pumps.to_string())
            .replace("{changeable}", &changeable.to_string());

        if broken > 0 {
            text.push_str(&strings::summary_broken());
        }

        let unselected = self.rows.iter().filter(|row| !row.selected).count();

        if unselected > 0 {
            text.push_str(&strings::summary_unselected().replace("{count}", &unselected.to_string()));
        }

        self.summary = text;
    }

    fn selected_count_text(&self) -> String {
        let selected = self.rows.iter().filter(|row| row.selected).count();
        let total = self.rows.len();
        let visible = self.rows.iter().filter(|row| table::matches(&self.filters, row)).count();

        if visible != total {
            return strings::files_selected_visible()
                .replace("{selected}", &selected.to_string())
                .replace("{total}", &total.to_string())
                .replace("{visible}", &visible.to_string());
        }

        strings::files_selected()
            .replace("{selected}", &selected.to_string())
            .replace("{total}", &total.to_string())
    }

    /// Statuszeile, wie sie nach einer fertigen Arbeit dasteht (C# `SetBusy(false)`).
    fn ready_status(&self) -> String {
        if self.rows.is_empty() {
            return strings::ready();
        }

        format!("{} · {}", strings::ready(), self.selected_count_text())
    }

    // ------------------------------------------------------------------ Kleinigkeiten

    fn set_busy(&mut self, busy: bool) {
        self.busy = busy;

        if !busy {
            self.status = self.ready_status();
        }
    }

    fn say(&mut self, text: String) {
        self.status = text;
    }

    fn log_line(&mut self, text: &str) {
        for line in text.split('\n') {
            self.log.push(line.trim_end_matches('\r').to_string());
        }
    }

    /// Erklärung zu einer Fehlermeldung – eingerückt, damit Ursache und Meldung zu trennen sind.
    fn log_cause(&mut self, explanation: Option<&str>) {
        let Some(explanation) = explanation else { return };

        if explanation.trim().is_empty() {
            return;
        }

        for paragraph in explanation.split('\n') {
            self.log.push(format!("   {}: {}", strings::cause(), paragraph.trim()));
        }
    }

    fn build_options(&self) -> BatchOptions {
        BatchOptions {
            delta: if self.downgrade { -self.stages } else { self.stages },
            // Das Häkchen heißt „Kosten anpassen“; der Kern nennt die Umkehrung `keep_cost`.
            keep_cost: !self.adjust_cost,
            dry_run: self.dry_run,
            in_place: self.in_place,
            validate: self.validate,
            validate_report: self.validate,
            convert_pipes: self.convert_pipes,
            recursive: self.recursive,
            allow_overwrite: self.overwrite,
            update_group_file: self.update_groups,
        }
    }

    /// Alles, was die Oberfläche beim nächsten Start wieder so hinstellt, wie es verlassen wurde.
    fn save_preferences(&mut self) {
        self.save_filters();

        self.settings.language = locale::code().to_string();
        self.settings.convert_pipes = self.convert_pipes;
        self.settings.recursive = self.recursive;
        self.settings.keep_cost = self.adjust_cost;
        self.settings.update_groups = self.update_groups;
        self.settings.dry_run = self.dry_run;
        self.settings.in_place = self.in_place;
        self.settings.validate = self.validate;
        self.settings.overwrite = self.overwrite;
        self.settings.downgrade = self.downgrade;
        self.settings.stages = self.stages.clamp(1, 6) as i64;
        self.settings.target = self.target.trim().to_string();
        self.settings.save_path = self.save_path.trim().to_string();
    }

    fn save_filters(&mut self) {
        self.settings.column_filters.clear();

        for spec in COLUMNS.iter() {
            let text = table::filter_text(&self.filters, spec.key);

            if !text.is_empty() {
                self.settings
                    .column_filters
                    .insert(spec.key.to_string(), text);
            }
        }
    }

    /// Breiten und Filter werden häufig geändert – gebündelt nach 400 ms speichern.
    /// Der Hinweis auf das Neuzeichnen ist nötig, weil egui ohne Ereignis keine Bildphase läuft
    /// und der Termin sonst verstreicht, ohne dass etwas geschrieben würde.
    fn schedule_save(&mut self, ctx: &egui::Context) {
        self.save_due = Some(Instant::now() + Duration::from_millis(SAVE_DELAY_MS));
        ctx.request_repaint_after(Duration::from_millis(SAVE_DELAY_MS));
    }

    fn run_due_save(&mut self) {
        let Some(due) = self.save_due else { return };

        let now = Instant::now();

        if now < due {
            // Der Nachholhinweis darf nicht verpuffen: der Hinweis auf die nächste Bildphase kann
            // knapp vor dem Termin ankommen, und ohne neuen Hinweis bliebe das Schreiben liegen.
            self.ctx.request_repaint_after(due - now);
            return;
        }

        self.save_due = None;

        self.settings.column_widths = self.physical_widths();
        self.save_filters();
        self.settings.save();
    }
}

// ------------------------------------------------------------------------ Tabelle

impl App {
    /// Tabelle dieser Bildphase: Kopf mit Filterfeldern, Zeilen mit Auswahlhäkchen.
    fn draw_table(&mut self, ui: &mut Ui) {
        let visible = self.visible.clone();
        let planned_from =
            ui.available_width() - 2.0 * CELL_SIDE_MARGIN * table::COLUMNS.len() as f32;

        // Wie die Sternspalten in XAML: wird der Tabellenraum breiter oder schmaler, teilt sich
        // der Raum neu – die gezogenen Spalten behalten ihre Breite, die übrigen folgen dem Fenster.
        if self.last_table_width > 0.0 && (planned_from - self.last_table_width).abs() > RESIZE_STEP {
            self.table_epoch += 1;
            self.last_widths.clear();
        }

        let epoch = self.table_epoch;
        let plans = table::plan_widths(planned_from, &self.saved_widths);
        let busy = self.busy;

        // Kopf-Häkchen: gesetzt nur, wenn jede sichtbare Datei ausgewählt ist.
        let all_selected = !visible.is_empty() && visible.iter().all(|&index| self.rows[index].selected);

        let mut filter_changed = false;
        let mut toggle_all = false;

        let mut builder = TableBuilder::new(ui)
            .id_salt(("results", epoch))
            .striped(true)
            .cell_layout(Layout::left_to_right(Align::Center))
            .cell_margin(Margin::symmetric(CELL_SIDE_MARGIN as i8, 3))
            .min_scrolled_height(0.0)
            .auto_shrink([false, false])
            .resizable(true);

        for plan in &plans {
            let column = if plan.remainder {
                Column::remainder().at_least(plan.min)
            } else {
                Column::initial(plan.initial).at_least(plan.min)
            };

            // Wie die Sternspalten in WPF: der Text wird bei schmaler Spalte abgeschnitten, die
            // Spalte wächst nicht von selbst über ihre geplante Breite hinaus.
            builder = builder.column(column.clip(true));
        }

        let mut header_widths: Vec<f32> = vec![0.0; COLUMNS.len()];

        let table = builder.header(HEADER_HEIGHT, |mut header| {
            for (position, spec) in COLUMNS.iter().enumerate() {
                header.col(|ui| {
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new((spec.title)()).small().strong().color(theme::MUTED),
                        );

                        if !spec.filterable {
                            let mut state = all_selected;

                            let response = ui
                                .checkbox(&mut state, "")
                                .accessible_name("SelectAllCheckBox")
                                .on_hover_text(strings::col_select_tooltip());

                            if response.changed() && !busy {
                                toggle_all = true;
                            }

                            return;
                        }

                        let entry = self
                            .filters
                            .entry(spec.key.to_string())
                            .or_default();

                        let response = ui
                            .add_enabled(
                                !busy,
                                TextEdit::singleline(entry).desired_width(ui.available_width()),
                            )
                            .accessible_name(format!("FilterBox{}", spec.key));

                        // Die Breite des Filterfelds ist die tatsächlich genommene Spaltenbreite –
                        // sie folgt auch einem Ziehen, anders als eguis `widths()`-Auskunft.
                        header_widths[position] = response.rect.width();

                        if response.changed() {
                            filter_changed = true;
                        }

                        response.on_hover_text(if spec.numeric {
                            strings::filter_numeric_hint()
                        } else {
                            strings::filter_text_hint()
                        });
                    });
                });
            }
        });

        let mut pending: Vec<(usize, bool)> = Vec::new();

        let rows_ref = &self.rows;

        table.body(|body| {
            body.rows(ROW_HEIGHT, visible.len(), |mut row| {
                let position = row.index();
                let data = &rows_ref[visible[position]];

                row.col(|ui| {
                    let mut selected = data.selected;

                    let response = ui
                        .checkbox(&mut selected, "")
                        .accessible_name("FileSelectCheckBox")
                        .on_hover_text(strings::row_select_tooltip());

                    if response.changed() {
                        pending.push((visible[position], selected));
                    }
                });

                row.col(|ui| {
                    ui.label(&data.file_name).on_hover_text(data.file_name.clone());
                });

                row.col(|ui| {
                    ui.label(RichText::new(&data.group).color(theme::MUTED))
                        .on_hover_text(data.group.clone());
                });

                row.col(|ui| {
                    ui.label(numeric(&data.belts));
                });

                row.col(|ui| {
                    ui.label(numeric(&data.lifts));
                });

                row.col(|ui| {
                    ui.label(numeric(&data.pipes));
                });

                row.col(|ui| {
                    ui.label(numeric(&data.pumps));
                });

                row.col(|ui| {
                    ui.label(numeric(&data.objects.to_string()));
                });

                row.col(|ui| {
                    ui.label(numeric(&data.size));
                });

                row.col(|ui| {
                    ui.label(&data.action).on_hover_text(data.action.clone());
                });

                row.col(|ui| {
                    ui.label(RichText::new(&data.status).color(data.status_color))
                        .on_hover_text(data.status_detail.clone());
                });

                row.col(|ui| {
                    let color = if data.warning_count > 0 {
                        theme::WARN
                    } else {
                        theme::MUTED
                    };

                    ui.label(RichText::new(data.warning_count.to_string()).color(color));
                });
            });
        });

        let changed = !pending.is_empty() || toggle_all;

        for (index, selected) in pending {
            self.rows[index].selected = selected;
        }

        if toggle_all {
            for &index in visible.iter() {
                self.rows[index].selected = !all_selected;
            }
        }

        if changed {
            self.remember_deselections();
            self.update_summary();
            self.refresh_warnings();
            self.status = self.selected_count_text();
        }

        // Breite nur im ruhigen Zustand vormerken: während des Lesens baut sich das Fenster erst
        // auf, und die schmalen Anfangsbreiten dürfen nicht als gezogene Breiten haften bleiben.
        if !busy {
            self.remember_widths(&header_widths, planned_from, ui.ctx());
        }

        if filter_changed {
            // Wie C# `SyncSelectAllHeader`: jede Filteränderung meldet die Auswahl neu – inklusive
            // des Hinweises, wie viele Zeilen der Filter zeigt.
            if !busy {
                self.status = self.selected_count_text();
            }

            self.schedule_save(ui.ctx());
        }
    }

    /// Vorgemerkte Breiten in Gerätepixeln – der Einheit, die die UI-Automation misst.
    fn physical_widths(&self) -> HashMap<String, f32> {
        self.saved_widths
            .iter()
            .map(|(key, width)| (key.clone(), width * self.scale))
            .collect()
    }

    /// Gezogene Breiten vormerken – die Auswahlspalte behält ihre Breite. Gezogen ist, was sich
    /// von Bildphase zu Bildphase ändert, obwohl der Tabellenraum gleich breit blieb. Ohne diese
    /// Schwelle blieben schon die Anfangsbreiten gemerkt, und die Dateispalte folgte dem Fenster
    /// nicht mehr – die Sternspalten der XAML-Vorgabe arbeiten anders.
    fn remember_widths(&mut self, widths: &[f32], available: f32, ctx: &egui::Context) {
        let previous = std::mem::replace(&mut self.last_widths, widths.to_vec());
        let resized = (self.last_table_width - available).abs() > RESIZE_STEP;
        self.last_table_width = available;

        // Erste Bildphase oder anderes Fenstermaß: die Breiten sind neu geplant, nichts ist gezogen.
        if resized || previous.len() != widths.len() {
            return;
        }

        let mut changed = false;

        for (position, spec) in COLUMNS.iter().enumerate() {
            if !spec.filterable {
                continue;
            }

            let (Some(&width), Some(&before)) = (widths.get(position), previous.get(position)) else {
                continue;
            };

            if width <= 0.0 || (width - before).abs() <= 0.5 {
                continue;
            }

            self.saved_widths.insert(spec.key.to_string(), width);
            changed = true;
        }

        if changed {
            self.schedule_save(ctx);
        }
    }
}

// --------------------------------------------------------------------- Meldungen

impl App {
    /// Meldungen des Hintergrundfadens annehmen und die Arbeit abschließen.
    fn take_messages(&mut self) {
        let mut messages: Vec<Msg> = Vec::new();

        while let Ok(message) = self.rx.try_recv() {
            messages.push(message);
        }

        let mut done: Option<Job> = None;

        for message in messages {
            match message {
                Msg::Row(view) => self.register(&view),
                Msg::Status(text) => self.status = text,
                Msg::Log(text) => self.log_line(&text),
                Msg::Report(text) => self.log_line(text.trim_end()),
                Msg::Progress(value) => self.progress = value.unwrap_or(0.0),
                Msg::Items(items) => {
                    for item in items {
                        self.items.insert(item.path.clone(), item);
                    }
                }
                Msg::SavePath(path) => self.save_path = path,
                Msg::Failure {
                    status,
                    message,
                    cause,
                } => {
                    self.log_line(&format!("{}: {}", strings::failed(), message));
                    self.log_cause(cause.as_deref());

                    if !status.is_empty() {
                        self.status = status;
                    }
                }
                Msg::GroupIndex(index) => {
                    self.group_index = Some(index);
                    self.regroup_rows();
                }
                Msg::GroupsHint(text) => self.groups_hint = text,
                Msg::Done(job) => done = Some(job),
            }
        }

        let Some(job) = done else { return };

        match job {
            Job::Scan => {
                self.loading = false;
                self.remember_deselections();
                self.refresh_warnings();
                self.update_summary();
                self.progress = 0.0;
                self.set_busy(false);
            }
            Job::Run => {
                self.reload_group_index_after_run();
                self.refresh_warnings();
                self.update_summary();
                self.progress = 1.0;
                self.set_busy(false);
            }
            Job::Extract | Job::Apply => {
                self.reload_group_index(&self.target.clone());
                self.set_busy(false);
            }
        }
    }

    /// Nach dem Durchlauf: umbenannte Blueprints stehen in anderen Dateinamen – Gruppen neu zuordnen.
    fn reload_group_index_after_run(&mut self) {
        let target = self.target.clone();
        self.reload_group_index(&target);
    }

    /// Rückfrage, weil hier ein echter Spielstand geschrieben wird (C# `ConfirmGroupApply`).
    fn show_confirm(&mut self, ui: &Ui) {
        let Some(confirm) = &self.confirm else { return };

        let save = if confirm.save.is_empty() {
            strings::newest_savegame()
        } else {
            confirm.save.clone()
        };

        let body = strings::confirm_groups_body()
            .replace("{directory}", &confirm.directory)
            .replace("{save}", &save);

        let mut answer: Option<bool> = None;

        let modal = egui::Modal::new(Id::unique("confirm-groups")).show(ui.ctx(), |ui| {
            ui.label(RichText::new(strings::confirm_groups_title()).heading());
            ui.add_space(6.0);

            for line in body.split('\n') {
                ui.label(line);
            }

            ui.add_space(10.0);

            ui.horizontal(|ui| {
                if ui.button(strings::confirm_yes()).clicked() {
                    answer = Some(true);
                }

                if ui.button(strings::confirm_no()).clicked() {
                    answer = Some(false);
                }
            });
        });

        match answer {
            Some(true) => {
                self.confirm = None;
                self.start_groups(true);
            }
            Some(false) => {
                self.confirm = None;
                self.say(strings::cancelled());
            }
            None if modal.should_close() => {
                self.confirm = None;
                self.say(strings::cancelled());
            }
            None => {}
        }
    }
}

// --------------------------------------------------------------------------- Fenster

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        self.take_messages();
        self.run_due_save();

        self.visible = visible_indices(&self.rows, &self.filters);
        self.scale = ui.ctx().pixels_per_point().max(0.5);
        self.window = window_geometry(ui.ctx());

        let busy = self.busy;
        let has_filters = table::has_filters(&self.filters);
        let total = self.rows.len();
        let visible_count = self.visible.len();

        // Kopf: Titel, Hinweis, Flaggenknopf, „Ordner öffnen“, „Protokoll speichern“.
        Panel::top("head")
            .frame(band_frame(CornerRadius {
                nw: 10,
                ne: 10,
                sw: 0,
                se: 0,
            }))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new("SbpUpDowngrade")
                                .size(20.0)
                                .strong()
                                .color(theme::ACCENT),
                        );
                        ui.label(RichText::new(strings::head_hint()).color(theme::MUTED).small());
                    });

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .add_enabled(!busy, egui::Button::new(strings::save_log()))
                            .on_hover_text(strings::save_log())
                            .clicked()
                        {
                            self.on_save_log();
                        }

                        if ui
                            .add_enabled(!busy, egui::Button::new(strings::open_folder()))
                            .on_hover_text(strings::open_folder())
                            .clicked()
                        {
                            self.on_open_folder();
                        }

                        let language = ui
                            .add_enabled(!busy, egui::Button::new(language_caption()))
                            .on_hover_text(strings::lang_hint())
                            .accessible_name("LanguageButton")
                            .clicked();

                        draw_flag(ui);

                        if language {
                            self.on_toggle_language();
                        }
                    });
                });
            });

        // Ziel und Gruppierung: zwei Abschnitte, jeder mit eigener Überschrift.
        // Jedes Pfadfeld bekommt eine ganze Zeile: Ordner- und Spielstandpfade sind oft lang, und
        // das Feld soll über drei Viertel der Fensterbreite gehen. Die Knöpfe und Schalter eines
        // Abschnitts stehen darum unter seinem Feld, bündig mit dessen linkem Rand.
        Panel::top("target")
            .frame(band_frame(CornerRadius::ZERO))
            .show(ui, |ui| {
                let indent = ui
                    .horizontal(|ui| {
                        let caption = ui
                            .label(section_caption(strings::target_label()))
                            .rect
                            .width();

                        let target_box = ui
                            .add_enabled(
                                !busy,
                                TextEdit::singleline(&mut self.target)
                                    .desired_width(path_field_width(ui))
                                    .font(egui::FontId::monospace(13.0)),
                            )
                            .accessible_name("TargetBox");

                        if target_box.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                            self.start_scan();
                        }

                        caption
                    })
                    .inner;

                ui.add_space(4.0);

                ui.horizontal(|ui| {
                    ui.add_space(indent);

                    if ui
                        .add_enabled(!busy, egui::Button::new(strings::pick_folder()))
                        .clicked()
                    {
                        self.on_pick_folder();
                    }

                    if ui
                        .add_enabled(!busy, egui::Button::new(strings::pick_file()))
                        .clicked()
                    {
                        self.on_pick_file();
                    }

                    if ui
                        .add_enabled(!busy, egui::Button::new(strings::scan()))
                        .accessible_name("ScanButton")
                        .clicked()
                    {
                        self.start_scan();
                    }

                });

                ui.add_space(8.0);
                ui.separator();
                ui.add_space(4.0);

                let groups_indent = ui
                    .horizontal(|ui| {
                        let caption = ui
                            .label(section_caption(strings::group_label()))
                            .rect
                            .width();

                        let save_box = ui
                            .add_enabled(
                                !busy,
                                TextEdit::singleline(&mut self.save_path)
                                    .desired_width(path_field_width(ui))
                                    .font(egui::FontId::monospace(13.0)),
                            )
                            .accessible_name("SavePathBox")
                            .on_hover_text(strings::save_path_tooltip());

                        if save_box.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                            self.start_groups(false);
                        }

                        caption
                    })
                    .inner;

                ui.add_space(4.0);

                ui.horizontal(|ui| {
                    ui.add_space(groups_indent);

                    if ui
                        .add_enabled(!busy, egui::Button::new(strings::groups_extract()))
                        .accessible_name("GroupsExtractButton")
                        .on_hover_text(strings::groups_extract_tooltip())
                        .clicked()
                    {
                        self.start_groups(false);
                    }

                    if ui
                        .add_enabled(!busy, egui::Button::new(strings::groups_apply()))
                        .accessible_name("GroupsApplyButton")
                        .on_hover_text(strings::groups_apply_tooltip())
                        .clicked()
                    {
                        match blueprint_directory(&self.target.clone()) {
                            Some(directory) => self.confirm = Some(Confirm {
                                directory,
                                save: self.save_path.trim().to_string(),
                            }),
                            None => self.say(strings::groups_folder_missing()),
                        }
                    }

                    ui.add_enabled(
                        !busy,
                        Checkbox::new(&mut self.update_groups, strings::opt_groups()),
                    )
                    .on_hover_text(strings::opt_groups_tooltip());

                    ui.label(
                        RichText::new(self.groups_hint.clone())
                            .color(theme::MUTED)
                            .weak(),
                    )
                    .accessible_name("GroupsHint");
                });
            });

        // Einstellung: Richtung und Stufen oben, die Schalter darunter, die Knöpfe rechts oben.
        Panel::top("options")
            .frame(band_frame(CornerRadius::ZERO))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.add_enabled_ui(!busy, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(section_caption(strings::direction_label()));

                            ui.radio_value(&mut self.downgrade, false, strings::direction_up());
                            ui.radio_value(&mut self.downgrade, true, strings::direction_down());

                            ui.add_space(16.0);
                            ui.label(section_caption(strings::stages_label()));

                            for stage in 1..=6 {
                                ui.radio_value(&mut self.stages, stage, stage.to_string());
                            }
                        });
                    });

                    // Die Knöpfe sitzen als letztes Kind der Zeile: sie behalten ihren Platz am
                    // rechten Rand, auch wenn links Richtung und Stufen schon alles ausfüllen.
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .add_enabled(
                                busy,
                                egui::Button::new(strings::cancel())
                                    .min_size(egui::vec2(104.0, 28.0))
                                    .corner_radius(8),
                            )
                            .accessible_name("CancelButton")
                            .clicked()
                        {
                            self.cancel.store(true, Ordering::Relaxed);
                        }

                        if ui
                            .add_enabled(
                                !busy,
                                egui::Button::new(
                                    RichText::new(strings::run())
                                        .strong()
                                        .color(theme::ON_ACCENT),
                                )
                                .fill(theme::ACCENT)
                                .min_size(egui::vec2(148.0, 28.0))
                                .corner_radius(8),
                            )
                            .accessible_name("RunButton")
                            .clicked()
                        {
                            self.start_run();
                        }
                    });
                });

                ui.add_space(8.0);

                ui.add_enabled_ui(!busy, |ui| {
                    ui.columns(2, |columns| {
                        columns[0].checkbox(&mut self.adjust_cost, strings::opt_cost());
                        columns[1]
                            .checkbox(&mut self.convert_pipes, strings::opt_pipes())
                            .accessible_name("PipeBox");

                        columns[0].checkbox(&mut self.dry_run, strings::opt_dry_run());
                        columns[1].checkbox(&mut self.in_place, strings::opt_in_place());

                        columns[0].checkbox(&mut self.recursive, strings::opt_recursive());
                        columns[1].checkbox(&mut self.overwrite, strings::opt_overwrite());

                        columns[0].checkbox(&mut self.validate, strings::opt_validate());
                    });
                });
            });

        // Protokoll ganz unten – der Fortschrittsbalken steht darüber.
        Panel::bottom("log")
            // 128 Punkte: die WPF-Fassung fährt das Protokollband mit 170 Punkten Höhe und einer
            // Untergrenze von 90 – 128 liegt dazwischen und lässt in der Tabelle eine Zeile mehr.
            .exact_size(128.0)
            .frame(band_frame(CornerRadius {
                nw: 0,
                ne: 0,
                sw: 10,
                se: 10,
            }))
            .show(ui, |ui| {
                ui.label(section_caption(strings::log_panel()));

                let start = self.log.len().saturating_sub(LOG_VIEW_LINES);
                let text = self.log[start..].join("\n");

                // Die Zahl der gezeigten Zeilen richtet sich nach dem Raum im Band: ohne das
                // richtet sich das Protokoll auf vier Zeilen auf und lässt einen leeren Kasten.
                let rows = ((ui.available_height() - 8.0) / 15.0).clamp(3.0, 40.0) as usize;

                ScrollArea::vertical()
                    .id_salt("log-scroll")
                    .auto_shrink([false, false])
                    .stick_to_bottom(true)
                    .show(ui, |ui| {
                        ui.add_enabled(
                            false,
                            TextEdit::multiline(&mut text.as_str())
                                .font(egui::FontId::monospace(12.0))
                                .desired_width(f32::INFINITY)
                                .desired_rows(rows),
                        )
                        .accessible_name("LogBox");
                    });
            });

        // Fortschritt und Statuszele über dem Protokoll.
        Panel::bottom("progress")
            .frame(band_frame(CornerRadius::ZERO))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let width = (ui.available_width() * 0.45).max(140.0);

                    ui.add_sized(
                        [width, 18.0],
                        ProgressBar::new(self.progress)
                            .fill(theme::ACCENT)
                            .corner_radius(6)
                            .animate(busy)
                            .show_percentage(),
                    );

                    ui.label(RichText::new(self.status.clone()).color(theme::MUTED))
                        .accessible_name("StatusText");
                });
            });

        // Werkzeugleiste über der Tabelle.
        Panel::top("filterbar")
            .frame(band_frame(CornerRadius::ZERO))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.add_enabled(
                        has_filters,
                        egui::Button::new(strings::clear_filters()),
                    )
                    .accessible_name("ClearFiltersButton")
                    .clicked()
                    .then(|| self.on_clear_filters());

                    if ui
                        .button(strings::reset_widths())
                        .accessible_name("ResetWidthsButton")
                        .on_hover_text(strings::reset_widths_tooltip())
                        .clicked()
                    {
                        self.on_reset_widths();
                    }

                    ui.label(RichText::new(table::filter_summary_text(total, visible_count))
                        .color(theme::MUTED));
                });
            });

        // Warnungen rechts neben der Tabelle.
        Panel::right("warnings")
            .exact_size(260.0)
            .resizable(false)
            .frame(band_frame(CornerRadius {
                nw: 0,
                ne: 10,
                sw: 0,
                se: 10,
            }))
            .show(ui, |ui| {
                ui.label(section_caption(strings::warnings_panel()));

                ui.label(RichText::new(self.summary.clone()).color(theme::MUTED).small());
                ui.add_space(6.0);

                let text = if self.warnings.is_empty() {
                    strings::dash()
                } else {
                    self.warnings.join("\n")
                };

                // Die Warnungsliste füllt ihre Spalte bis unter die Tabelle – sonst endet sie nach
                // vier Zeilen, und die Warnungen der Datei sind nicht zu lesen.
                let rows = ((ui.available_height() - 8.0) / 15.0).clamp(3.0, 60.0) as usize;

                ScrollArea::vertical()
                    .id_salt("warnings-scroll")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.add_enabled(
                            false,
                            TextEdit::multiline(&mut text.as_str())
                                .desired_width(f32::INFINITY)
                                .desired_rows(rows),
                        )
                        .accessible_name("WarningList");
                    });
            });

        // Ergebnistabelle.
        egui::CentralPanel::default().show(ui, |ui| {
            self.draw_table(ui);
        });

        if self.confirm.is_some() {
            self.show_confirm(ui);
        }

        // Bildnachweis auf Verlangen (`--bild <pfad>`): egui wird um den Abgriff seiner eigenen
        // Bildphase gebeten, sobald die Tabelle gefüllt ist. Der Abgriff bringt die gesamte
        // Fensterfläche mit – auch die Teile, die auf einem kleinen Schirm neben dem Schirm liegen.
        if self.bild.is_some() && !self.busy && !self.rows.is_empty() {
            if let Some(pfad) = self.bild.take() {
                let ziel = Path::new(&pfad).to_path_buf();
                self.ctx.request_screenshot(move |bild| {
                    let _ = crate::bild::write_bmp(&ziel, &bild);
                });
            }
        }
    }

    /// Beim Schließen: Arbeit abbrechen, Fensterlage und Breiten vormerken. `App::save` würde
    /// eframe nur mit dessen „persistence“-Funktion rufen (Serde/RON), die wir nicht brauchen –
    /// die Einstelldatei schreiben wir selbst, deshalb geschieht alles hier in `on_exit`.
    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.cancel.store(true, Ordering::Relaxed);

        self.settings.window_width = self.window.0;
        self.settings.window_height = self.window.1;
        self.settings.window_left = self.window.2;
        self.settings.window_top = self.window.3;

        self.settings.column_widths = self.physical_widths();
        self.remember_deselections();
        self.save_filters();
        self.save_preferences();
        self.settings.save();
    }
}

// --------------------------------------------------------------------------- Bausteine

/// Ziel, Ordner oder Datei, aus dem die Gruppierungsarbeit ihren Ordner nimmt.
fn blueprint_directory(target: &str) -> Option<String> {
    let target = target.trim();

    if target.is_empty() {
        return None;
    }

    if Path::new(target).is_dir() {
        return Some(target.to_string());
    }

    if Path::new(target).is_file() {
        return std::path::absolute(target)
            .ok()
            .and_then(|path| path.parent().map(|parent| parent.to_string_lossy().to_string()));
    }

    None
}

/// Zielschlüssel für gemerkte Abwahlen: normalisiert, damit „Ordner“ und „Ordner\“ dasselbe Ziel sind.
fn selection_key(target: &str) -> String {
    match std::path::absolute(target) {
        Ok(path) => path
            .to_string_lossy()
            .trim_end_matches(['/', '\\'])
            .to_string(),
        Err(_) => target.trim().trim_end_matches(['/', '\\']).to_string(),
    }
}

/// Name einer Datei ohne Endung – der Schlüssel der gemerkten Abwahlen.
fn stemless(path: &str) -> String {
    Path::new(path)
        .file_stem()
        .map(|stem| stem.to_string_lossy().to_string())
        .unwrap_or_else(|| path.to_string())
}

/// Name eines Bauplans ohne den bei Umwandlungen angehängten Stufenzusatz „ [MkN]“.
fn blueprint_stem(name: &str) -> String {
    let chars: Vec<char> = name.chars().collect();

    if chars.len() < 5 || chars[chars.len() - 1] != ']' {
        return name.to_string();
    }

    let at = chars.len() - 5;

    if chars[at] != '[' || chars[at + 1] != 'M' || chars[at + 2] != 'k' || !chars[at + 3].is_ascii_digit() {
        return name.to_string();
    }

    let mut end = at;

    while end > 0 && chars[end - 1].is_whitespace() {
        end -= 1;
    }

    chars[..end].iter().collect()
}

/// Pfad desselben Bauplans ohne Stufenzusatz (für das Merken über Einlesedurchgänge).
fn by_stem(path: &str) -> String {
    let name = stemless(path);
    let stem = blueprint_stem(&name);

    if stem == name {
        return path.to_string();
    }

    let extension = Path::new(path)
        .extension()
        .map(|extension| format!(".{}", extension.to_string_lossy()))
        .unwrap_or_default();

    match Path::new(path).parent() {
        Some(parent) if !parent.as_os_str().is_empty() => {
            format!("{}{}{}", parent.to_string_lossy(), std::path::MAIN_SEPARATOR, stem) + &extension
        }
        _ => stem + &extension,
    }
}

/// Gruppe eines Blueprints aus der Gruppen-Datei: der Eintrag heißt wie die Datei ohne .sbp.
fn group_of(index: &Option<HashMap<String, String>>, path: &str, output: Option<&str>) -> String {
    let Some(index) = index else {
        return strings::dash();
    };

    if let Some(group) = index.get(&stemless(path)) {
        return group.clone();
    }

    if let Some(output) = output {
        if let Some(group) = index.get(&stemless(output)) {
            return group.clone();
        }
    }

    strings::dash()
}

/// Zeilen, die der aktuelle Filter zeigt – in Tabellenreihenfolge.
fn visible_indices(rows: &[Row], filters: &HashMap<String, String>) -> Vec<usize> {
    let mut visible = Vec::new();

    for (index, row) in rows.iter().enumerate() {
        if table::matches(filters, row) {
            visible.push(index);
        }
    }

    visible
}

/// Gruppen-Index im Hintergrundfaden vorlesen, damit das Fenster nicht auf die Datei warten muss.
fn preload_group_index(tx: &std::sync::mpsc::Sender<Msg>, target: &str) {
    let Some(directory) = blueprint_directory(target) else {
        let _ = tx.send(Msg::GroupsHint(String::new()));
        return;
    };

    let Some(group_file) = save_groups::resolve_group_file(&directory) else {
        let _ = tx.send(Msg::GroupsHint(strings::groups_hint_missing()));
        return;
    };

    match save_groups::load_file(&group_file) {
        Ok(file) => {
            let hint = strings::groups_hint_counts()
                .replace("{groups}", &file.categories.len().to_string())
                .replace("{blueprints}", &file.blueprint_count.to_string());

            let _ = tx.send(Msg::GroupIndex(save_groups::group_index(&file)));
            let _ = tx.send(Msg::GroupsHint(hint));
        }
        Err(error) => {
            let _ = tx.send(Msg::GroupsHint(strings::groups_hint_missing()));
            let _ = tx.send(Msg::Failure {
                status: String::new(),
                message: error.message,
                cause: error.explanation,
            });
        }
    }
}

fn send_lines(tx: &std::sync::mpsc::Sender<Msg>, lines: &[String]) {
    for line in lines {
        let _ = tx.send(Msg::Log(line.clone()));
    }
}

fn send_failure(tx: &std::sync::mpsc::Sender<Msg>, error: SbpError) {
    let _ = tx.send(Msg::Failure {
        status: strings::groups_failed(),
        message: error.message,
        cause: error.explanation,
    });
}

/// Protokollzeilen der Gruppenabfrage (C# `ReportExtracted`).
fn extract_lines(
    save_path: &str,
    file: &save_groups::BlueprintGroupFile,
    group_file: &str,
    sync: &save_groups::GroupSyncReport,
) -> Vec<String> {
    let mut lines = vec![
        strings::savegame_session()
            .replace("{name}", &file_name_of(save_path))
            .replace("{session}", &file.session_name),
        strings::groups_counts()
            .replace("{groups}", &file.categories.len().to_string())
            .replace("{blueprints}", &file.blueprint_count.to_string())
            .replace("{path}", group_file),
    ];

    if sync.added > 0 {
        lines.push(format!("   {}", sync.summary()));
        lines.push(strings::groups_new_note());
    }

    lines
}

/// Protokollzeilen des Einspielens (C# `ReportApplied`).
fn report_lines(report: &save_groups::GroupChangeReport) -> Vec<String> {
    let mut lines = vec![strings::savegame_line().replace("{path}", &report.target_path)];

    if !report.any_change() {
        lines.push(strings::groups_already_match());
        return lines;
    }

    lines.push(format!("   {}", report.summary()));

    if report.skipped > 0 {
        lines.push(
            strings::groups_skipped_names().replace("{names}", &report.skipped_names.join(", ")),
        );
    }

    lines.push(strings::groups_body_delta().replace("{delta}", &signed(report.body_delta)));

    lines.push(match &report.backup_path {
        Some(backup) => strings::groups_written_backup()
            .replace("{path}", &report.target_path)
            .replace("{backup}", &file_name_of(backup)),
        None => strings::groups_written().replace("{path}", &report.target_path),
    });

    lines
}

fn file_name_of(path: &str) -> String {
    Path::new(path)
        .file_name()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_else(|| path.to_string())
}

/// Namen der abgewählten Dateien für das Protokoll (höchstens zwölf, dann folgt „weitere“).
fn joined_names(names: &[String]) -> String {
    if names.len() <= 12 {
        return names.join(", ");
    }

    let head = names[..12].join(", ");

    head + &strings::more_names().replace("{count}", &(names.len() - 12).to_string())
}

fn non_empty(text: &str) -> Option<&str> {
    let text = text.trim();

    if text.is_empty() {
        None
    } else {
        Some(text)
    }
}

/// Zahl mit Vorzeichen, wie die Protokollzeilen sie schreiben: `+1`, `-2`, `0`.
fn signed(value: i32) -> String {
    match value {
        0 => "0".to_string(),
        value if value > 0 => format!("+{}", value),
        value => value.to_string(),
    }
}

fn language_name() -> &'static str {
    if locale::english() {
        "English"
    } else {
        "Deutsch"
    }
}

/// Sprachknopf beschriftet wie in der C#-Fassung: Landesname und Sprachcode.
fn language_caption() -> String {
    format!("{}  {}", language_name(), locale::code().to_uppercase())
}

/// Kleine Flagge als gemalte Rechtecke – kein Bild nötig: drei Bahnen Deutsch, Kreuz Englisch.
fn draw_flag(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(24.0, 16.0), Sense::hover());
    let painter = ui.painter();

    let bands: [(Color32, f32, f32); 3] = if locale::english() {
        [
            (Color32::from_rgb(0x01, 0x21, 0x69), 0.0, 16.0),
            (Color32::from_rgb(0x01, 0x21, 0x69), 0.0, 16.0),
            (Color32::from_rgb(0x01, 0x21, 0x69), 0.0, 16.0),
        ]
    } else {
        [
            (Color32::from_rgb(0x1B, 0x1B, 0x1B), 0.0, 5.33),
            (Color32::from_rgb(0xD4, 0x00, 0x00), 5.33, 10.66),
            (Color32::from_rgb(0xFF, 0xCE, 0x00), 10.66, 16.0),
        ]
    };

    for (color, from, to) in bands {
        painter.rect_filled(
            egui::Rect::from_min_max(
                egui::pos2(rect.min.x, rect.min.y + from),
                egui::pos2(rect.max.x, rect.min.y + to),
            ),
            CornerRadius::ZERO,
            color,
        );
    }

    if locale::english() {
        let white = Stroke::new(3.0, Color32::from_rgb(0xEF, 0xF3, 0xF6));
        let red = Stroke::new(1.4, Color32::from_rgb(0xC8, 0x10, 0x2E));
        let middle_x = (rect.min.x + rect.max.x) / 2.0;
        let middle_y = (rect.min.y + rect.max.y) / 2.0;

        for stroke in [white, red] {
            painter.line_segment([rect.min, rect.max], stroke);
            painter.line_segment(
                [egui::pos2(rect.min.x, rect.max.y), egui::pos2(rect.max.x, rect.min.y)],
                stroke,
            );
            painter.line_segment(
                [egui::pos2(middle_x, rect.min.y), egui::pos2(middle_x, rect.max.y)],
                stroke,
            );
            painter.line_segment(
                [egui::pos2(rect.min.x, middle_y), egui::pos2(rect.max.x, middle_y)],
                stroke,
            );
        }
    }

    painter.rect_stroke(
        rect,
        CornerRadius::same(2),
        Stroke::new(1.0, theme::BORDER),
        StrokeKind::Middle,
    );
}

/// Fenstergröße und -lage für das Vormerken beim Schließen. Die Größe kommt aus dem Innenmaß
/// (das meldet jede Plattform), die Lage aus dem Außenmaß, wenn der Fensterkontext sie kennt.
fn window_geometry(ctx: &Context) -> (f32, f32, f32, f32) {
    ctx.input(|input| {
        let viewport = input.viewport();

        let size = match (viewport.inner_rect, viewport.outer_rect) {
            (Some(rect), _) | (None, Some(rect)) => (rect.width(), rect.height()),
            (None, None) => (0.0, 0.0),
        };

        let position = match viewport.outer_rect {
            Some(rect) => (rect.min.x, rect.min.y),
            None => (-1.0, -1.0),
        };

        (size.0, size.1, position.0, position.1)
    })
}

/// Rahmen eines waagerechten Bandes über dem Fenster: hellere Fläche, dünner Rand, eigene Rundung.
/// Die Bänder stehen für die Rasterzeilen des WPF-Fensters.
fn band_frame(radius: CornerRadius) -> Frame {
    Frame::new()
        .fill(theme::PANEL)
        .stroke(Stroke::new(1.0, theme::BORDER))
        .corner_radius(radius)
        .inner_margin(Margin::symmetric(12, 8))
}

/// Kleine Überschrift über einem Abschnitt – hält Ziel, Gruppen, Richtung und Stufen auseinander.
fn section_caption(text: String) -> RichText {
    RichText::new(text).small().strong().color(theme::MUTED)
}

/// Breite eines Pfadfeldes: drei Viertel der Fensterbreite, nie über den Platz, den die Zeile hat.
/// Ordnerpfade bis in einen Unterordner und Spielstandpfade sind lang – das Feld soll der breiteste
/// Teil des Bandes sein, die Knöpfe stehen darum in einer eigenen Zeile darunter.
fn path_field_width(ui: &Ui) -> f32 {
    let fensterbreite = ui
        .ctx()
        .input(|input| input.viewport().inner_rect.map(|rect| rect.width()))
        .unwrap_or(0.0);

    let wanted = if fensterbreite > 0.0 {
        fensterbreite * 0.75
    } else {
        f32::INFINITY
    };

    wanted.min(ui.available_width()).max(200.0)
}

/// Zahlentext in der Tabelle: feste Schrift, damit Bänder, Aufzüge, Rohre und Größen untereinander
/// stehen bleiben – die gemischte Schrift der Standardschrift verrutscht sonst je nach Ziffernbreite.
fn numeric(text: &str) -> RichText {
    RichText::new(text.to_string()).font(egui::FontId::monospace(12.5))
}

/// Startsprache und Startpfad aus den Argumenten holen: ein `--lang` überschreibt die Vorgabe.
fn initial_target(args: &[String], settings: &Settings) -> String {
    let mut rest: Vec<String> = Vec::new();
    let mut index = 0;

    while index < args.len() {
        let argument = args[index].as_str();

        if argument == "--lang" || argument == "-l" {
            if index + 1 < args.len() {
                let _ = locale::require(Some(&args[index + 1]));
                index += 2;
                continue;
            }

            index += 1;
            continue;
        }

        if let Some(code) = argument.strip_prefix("--lang=") {
            let _ = locale::require(Some(code));
            index += 1;
            continue;
        }

        // Der Pfad des Bildnachweises ist kein Zielordner und wird von `initial_bild` gelesen.
        if argument == "--bild" {
            index += if index + 1 < args.len() { 2 } else { 1 };
            continue;
        }

        if argument.starts_with("--bild=") {
            index += 1;
            continue;
        }

        rest.push(argument.to_string());
        index += 1;
    }

    // Gesprochene Argumente zusammennehmen – die C#-Fassung kennt ohnehin nur ein Ziel.
    if !rest.is_empty() {
        let given = rest.join(" ");

        if Path::new(&given).exists() {
            return std::path::absolute(&given)
                .map(|path| path.to_string_lossy().to_string())
                .unwrap_or(given);
        }
    }

    if !settings.target.is_empty() && Path::new(&settings.target).exists() {
        return settings.target.clone();
    }

    default_blueprint_directory()
}

/// Zieldatei des Bildnachweises: `--bild <pfad>` oder `--bild=<pfad>`. Ohne dieses Argument
/// wird kein Bild verlangt, die Oberfläche verhält sich dann wie ohne das Argument.
fn initial_bild(args: &[String]) -> Option<String> {
    let mut index = 0;

    while index < args.len() {
        let argument = args[index].as_str();

        if argument == "--bild" {
            return if index + 1 < args.len() {
                Some(args[index + 1].clone())
            } else {
                None
            };
        }

        if let Some(pfad) = argument.strip_prefix("--bild=") {
            return Some(pfad.to_string());
        }

        index += 1;
    }

    None
}

/// Der übliche Blueprint-Ordner von Satisfactory – auf Windows der Store-Pfad, auf Linux keiner.
fn default_blueprint_directory() -> String {
    if !cfg!(windows) {
        return String::new();
    }

    let Some(local) = env_nonempty("LOCALAPPDATA") else {
        return String::new();
    };

    let blueprints = Path::new(&local)
        .join("FactoryGame")
        .join("Saved")
        .join("SaveGames")
        .join("blueprints");

    if blueprints.is_dir() {
        return blueprints.to_string_lossy().to_string();
    }

    String::new()
}

fn env_nonempty(name: &str) -> Option<String> {
    match std::env::var(name) {
        Ok(value) if !value.is_empty() => Some(value),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::{initial_bild, initial_target};
    use crate::settings::Settings;
    use std::path::{Path, absolute};

    /// Zwei vorhandene Ordner, an denen sich Startargument und gemerkter Pfad unterscheiden lassen.
    fn vorgaben(name: &str) -> String {
        let ordner = std::env::temp_dir().join(format!("sbpupdowngrade-rs-test-{}", name));
        std::fs::create_dir_all(&ordner).expect("Testordner anlegen");

        absolute(&ordner)
            .map(|path| path.to_string_lossy().to_string())
            .unwrap_or_else(|_| ordner.to_string_lossy().to_string())
    }

    #[test]
    fn startargument_hat_vorrang() {
        let argument = vorgaben("argument");
        let gemerkt = vorgaben("gemerkt");
        let settings = Settings { target: gemerkt.clone(), ..Default::default() };
        let args = vec![argument.clone()];

        assert_eq!(initial_target(&args, &settings), argument);
    }

    #[test]
    fn ohne_argument_gilt_der_gemerkte_pfad() {
        let gemerkt = vorgaben("gemerkt");
        let settings = Settings { target: gemerkt.clone(), ..Default::default() };

        assert_eq!(initial_target(&[], &settings), gemerkt);
    }

    #[test]
    fn unvorhandener_argument_weicht_zurueck() {
        let gemerkt = vorgaben("gemerkt");
        let settings = Settings { target: gemerkt.clone(), ..Default::default() };
        let fremd = Path::new(&gemerkt).join("es-gibt-diesen-ordner-nicht").to_string_lossy().to_string();

        assert_eq!(initial_target(&[fremd], &settings), gemerkt);
    }

    #[test]
    fn sprache_und_bild_sind_kein_ziel() {
        let gemerkt = vorgaben("gemerkt");
        let settings = Settings { target: gemerkt.clone(), ..Default::default() };
        let args = vec![
            String::from("--lang"),
            String::from("de"),
            String::from("--bild"),
            String::from("oberflaeche.bmp"),
        ];

        assert_eq!(initial_target(&args, &settings), gemerkt);
    }

    #[test]
    fn bildpfad_aus_beiden_schreibweisen() {
        assert_eq!(
            initial_bild(&[String::from("--bild"), String::from("a.bmp")]),
            Some(String::from("a.bmp"))
        );
        assert_eq!(
            initial_bild(&[String::from("--bild=b.bmp")]),
            Some(String::from("b.bmp"))
        );
        assert_eq!(initial_bild(&[String::from("--lang"), String::from("de")]), None);
    }
}

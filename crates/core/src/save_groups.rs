//! Gruppen-Datei eines Blueprint-Ordners: lesen, schreiben, einsortieren.
//!
//! Im Spiel sitzen die Blueprint-Gruppen im Spielstand (`mBlueprintCategoryRecords`). Diese Datei
//! ist die bearbeitbare Abschrift davon: Gruppen mit Symbol und Reihenfolge, darunter Untergruppen
//! mit den Blueprint-Namen. `blueprint-groups.json` wird eingerückt geschrieben, damit Menschen und
//! KI sie umsortieren können, bevor `groups-apply` sie in den Spielstand zurückspielt.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;

use crate::edit_pipeline::{
    file_name, file_name_without_extension, full_path_or_self, join_path, parent_dir,
};
use crate::error::{ErrorKind, SbpError, SbpResult};
use crate::io::BinOut;
use crate::json::{self, Json};
use crate::locale::t;
use crate::save_archive::{self, SaveArchive};
use crate::save_body_layout::{self, SaveBodyLayout, SaveObjectRecord};
use crate::save_property_tree as spt;
use crate::save_property_tree::{SaveProperty, SavePropertyStruct};

/// Name der Gruppen-Datei im Blueprint-Ordner.
pub const FILE_NAME: &str = "blueprint-groups.json";

pub const FORMAT_TAG: &str = "sbp-updowngrade-blueprint-groups/1";

/// Unterordner einer Blueprint-Gruppe (im Spiel das zweite Menüfeld).
#[derive(Clone, Debug, Default)]
pub struct BlueprintSubGroup {
    pub name: String,
    pub menu_priority: f32,
    pub blueprints: Vec<String>,
}

/// Blueprint-Gruppe (im Spiel das erste Menüfeld, mit Symbol).
#[derive(Clone, Debug, Default)]
pub struct BlueprintGroup {
    pub name: String,
    pub icon_id: i32,
    pub menu_priority: f32,
    pub sub_categories: Vec<BlueprintSubGroup>,
}

/// Eine durch Umbenennung ersetzte Blueprint-Bezeichnung (alt → neu).
#[derive(Clone, Debug, Default)]
pub struct GroupNameChange {
    pub from: String,
    pub to: String,
}

/// Gruppen-Datei eines Blueprint-Ordners. Sie enthält alle Gruppen des Spielstands –
/// „fehlt in dieser Datei“ ist deshalb kein Grund zum Löschen.
#[derive(Clone, Debug)]
pub struct BlueprintGroupFile {
    pub format: String,
    pub source_save: String,
    pub session_name: String,
    pub map_name: String,
    pub extracted_utc: String,
    pub blueprint_count: i32,
    pub categories: Vec<BlueprintGroup>,
    pub renamed: Vec<GroupNameChange>,
}

impl Default for BlueprintGroupFile {
    fn default() -> Self {
        Self {
            format: FORMAT_TAG.to_string(),
            source_save: String::new(),
            session_name: String::new(),
            map_name: String::new(),
            extracted_utc: String::new(),
            blueprint_count: 0,
            categories: Vec::new(),
            renamed: Vec::new(),
        }
    }
}

impl BlueprintGroupFile {
    pub fn is_valid_format(&self) -> bool {
        self.format == FORMAT_TAG
    }

    /// Alle Blueprint-Namen der Datei (Gruppen- und Untergruppenreihenfolge).
    pub fn blueprint_names(&self) -> Vec<String> {
        let mut names = Vec::new();

        for group in &self.categories {
            for sub in &group.sub_categories {
                for name in &sub.blueprints {
                    names.push(name.clone());
                }
            }
        }

        names
    }

    /// Alle Einträge als Dreiergruppe (Gruppe, Untergruppe, Name) – dieselbe Reihenfolge wie
    /// `Blueprints()` der C#-Fassung.
    pub fn blueprints(&self) -> Vec<(&BlueprintGroup, &BlueprintSubGroup, &str)> {
        let mut entries = Vec::new();

        for group in &self.categories {
            for sub in &group.sub_categories {
                for name in &sub.blueprints {
                    entries.push((group, sub, name.as_str()));
                }
            }
        }

        entries
    }

    pub fn blueprint_count_total(&self) -> i32 {
        self.blueprint_names().len() as i32
    }
}

/// Ergebnis des Abgleichs: welche Baupläne neu in die Gruppen-Datei einsortiert wurden.
#[derive(Clone, Debug, Default)]
pub struct GroupSyncReport {
    /// Anzahl Baupläne, die in der Gruppen-Datei gefehlt und dort einen Platz bekommen haben.
    pub added: i32,

    /// Davon Namen, die durch eine vorgemerkte Umbenennung ihre alte Gruppe geerbt haben.
    pub from_renamed: i32,

    /// Blueprints, die die Datei vor dem Abgleich nannte.
    pub listed: i32,

    /// Absoluter Pfad der groupsynchronisierten Datei.
    pub group_file_path: String,
}

impl GroupSyncReport {
    pub fn summary(&self) -> String {
        t(
            &format!(
                "{} einsortiert (davon {} aus Umbenennung), gesamt {} Blueprints",
                self.added, self.from_renamed, self.listed
            ),
            &format!(
                "{} filed in ({} from a rename), {} blueprints in total",
                self.added, self.from_renamed, self.listed
            ),
        )
    }
}

/// Gruppen-Datei eines Blueprint-Ordners – immer als absoluter Pfad.
pub fn default_path(blueprint_directory: &str) -> String {
    join_path(&full_path_or_self(blueprint_directory), FILE_NAME)
}

/// Gruppen-Datei, die für einen Blueprint-Ordner gilt: erst die Datei im Ordner selbst, dann die
/// nächsthöheren Ordner. So teilen Blueprints in Unterordnern dieselbe Gruppen-Datei oben, und
/// Netzwerkpfade werden über Umwege sicher gefunden.
pub fn resolve_group_file(blueprint_directory: &str) -> Option<String> {
    let mut directory = full_path_or_self(blueprint_directory);

    loop {
        let candidate = join_path(&directory, FILE_NAME);

        if Path::new(&candidate).exists() {
            return Some(candidate);
        }

        match parent_of(&directory) {
            Some(parent) if !parent.is_empty() => directory = parent,
            _ => return None,
        }
    }
}

/// Der nächsthöhere Ordner; leerer Text, wenn keiner darüber liegt.
fn parent_of(path: &str) -> Option<String> {
    let parent = Path::new(path).parent()?;

    if parent.as_os_str().is_empty() {
        return None;
    }

    Some(parent.to_string_lossy().to_string())
}

/// Pfad relativ zu einem anderen Ordner, wie `Path.GetRelativePath` ihn bildet:
/// liegt `directory` unter `root`, bleibt der Rest; sonst der absolute Pfad selbst.
fn relative_path(root: &str, directory: &str) -> String {
    let left = normalize_for_compare(root);
    let right = normalize_for_compare(directory);

    if left == right {
        return ".".to_string();
    }

    let mut prefix = left.clone();
    if !(prefix.ends_with('/') || prefix.ends_with('\\')) {
        prefix.push('/');
    }

    if right.chars().count() > prefix.chars().count() && right.starts_with(&prefix) {
        let rest: String = directory.chars().skip(prefix.chars().count()).collect();
        return rest.trim_start_matches(['/', '\\']).to_string();
    }

    directory.to_string()
}

fn normalize_for_compare(path: &str) -> String {
    let mut text = path.replace('\\', "/");

    while text.len() > 1 && text.ends_with('/') {
        text.pop();
    }

    #[cfg(windows)]
    {
        text = text.to_lowercase();
    }

    text
}

/// Sucht den Spielstand: angegebene Datei, angegebener Ordner (neueste .sav) oder die
/// Standardordner von Satisfactory. .bak und .tmp zählen nie als Spielstand.
pub fn resolve_save(path: Option<&str>, blueprint_directory: Option<&str>) -> SbpResult<String> {
    let path = match path {
        Some(path) if !path.trim().is_empty() => path,
        _ => return newest_save(&candidate_save_roots(blueprint_directory)),
    };

    if Path::new(path).is_file() {
        return Ok(path.to_string());
    }

    if Path::new(path).is_dir() {
        return newest_save(&[path.to_string()]);
    }

    Err(SbpError::with(
        t(
            &format!("Spielstand nicht gefunden: {path}"),
            &format!("Savegame not found: {path}"),
        ),
        t(
            "Satisfactory legt Spielstände unter \\Users\\<Name>\\AppData\\Local\\FactoryGame\\Saved\\SaveGames ab \
             (eigene Bibliotheken und Netzwerkordner sind möglich). --save erwartet die .sav selbst oder ihren Ordner.",
            "Satisfactory keeps saves in \\Users\\<name>\\AppData\\Local\\FactoryGame\\Saved\\SaveGames \
             (custom libraries and network folders are possible too). --save expects the .sav itself or its folder.",
        ),
    ))
}

/// Namen der Bauplan-Dateien in einem Verzeichnis (ohne .sbp, auch in Unterordnern).
pub fn disk_blueprint_names(directory: &str) -> HashSet<String> {
    let mut names: HashSet<String> = HashSet::new();

    if Path::new(directory).is_dir() {
        for path in crate::batch::find_blueprints(directory, true).unwrap_or_default() {
            names.insert(file_name_without_extension(&path));
        }
    }

    names
}

/// Ordner, in denen Satisfactory Spielstände üblicherweise ablegt.
pub fn default_save_roots() -> Vec<String> {
    let mut roots = Vec::new();

    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        if !local.is_empty() {
            let factory = join_path(&local, "FactoryGame");
            let saved = join_path(&factory, "Saved");
            roots.push(join_path(&saved, "SaveGames"));
        }
    }

    roots
}

/// Spielstand-Ordner der Reihe nach, die für einen Blueprint-Ordner in Frage kommen.
pub fn candidate_save_roots(blueprint_directory: Option<&str>) -> Vec<String> {
    let mut roots = Vec::new();

    if let Some(own) = save_games_ancestor(blueprint_directory) {
        roots.push(own);
    }

    for root in default_save_roots() {
        if !roots
            .iter()
            .any(|known: &String| known.to_lowercase() == root.to_lowercase())
        {
            roots.push(root);
        }
    }

    roots
}

/// Der SaveGames-Ordner über einem Blueprint-Ordner.
pub fn save_games_ancestor(blueprint_directory: Option<&str>) -> Option<String> {
    let directory = match blueprint_directory {
        Some(directory) if !directory.trim().is_empty() => directory,
        _ => return None,
    };

    let mut current = Some(full_path_or_self(directory));

    while let Some(path) = current {
        let name = Path::new(&path)
            .file_name()
            .map(|name| name.to_string_lossy().to_string())
            .unwrap_or_default();

        if name.eq_ignore_ascii_case("SaveGames") {
            return Some(path);
        }

        current = parent_of(&path);
    }

    None
}

fn newest_save(roots: &[String]) -> SbpResult<String> {
    let mut newest: Option<String> = None;
    let mut newest_time: Option<std::time::SystemTime> = None;

    for root in roots {
        if !Path::new(root).is_dir() {
            continue;
        }

        for file in collect_files(root, ".sav") {
            let lower = file.to_lowercase();
            if lower.ends_with(".bak") || lower.ends_with(".tmp") {
                continue;
            }

            let written = match fs::metadata(&file).and_then(|meta| meta.modified()) {
                Ok(written) => written,
                Err(_) => continue,
            };

            let is_newer = match newest_time {
                Some(current) => written > current,
                None => true,
            };

            if is_newer {
                newest_time = Some(written);
                newest = Some(file);
            }
        }
    }

    newest.ok_or_else(|| {
        SbpError::with(
            t("Kein Spielstand (.sav) gefunden.", "No savegame (.sav) found."),
            t(
                "Ohne Spielstand gibt es keine Blueprint-Gruppen. Satisfactory legt sie unter \
                 \\Users\\<Name>\\AppData\\Local\\FactoryGame\\Saved\\SaveGames ab – mit --save lässt sich \
                 ein eigener Ordner oder eine einzelne .sav angeben.",
                "Without a savegame there are no blueprint groups. Satisfactory keeps them in \
                 \\Users\\<name>\\AppData\\Local\\FactoryGame\\Saved\\SaveGames – --save takes a custom folder \
                 or a single .sav.",
            ),
        )
    })
}

fn collect_files(directory: &str, extension: &str) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    collect_files_into(Path::new(directory), extension, &mut found);
    found.sort_by_key(|a| a.to_lowercase());
    found
}

fn collect_files_into(directory: &Path, extension: &str, found: &mut Vec<String>) {
    let entries = match fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(_) => return,
    };

    let mut entries: Vec<_> = entries.filter_map(|entry| entry.ok()).collect();
    entries.sort_by_key(|entry| entry.file_name().to_string_lossy().to_lowercase());

    for entry in entries {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();

        if path.is_dir() {
            collect_files_into(&path, extension, found);
            continue;
        }

        if name.to_lowercase().ends_with(extension) {
            found.push(path.to_string_lossy().to_string());
        }
    }
}

// ------------------------------------------------------------ Gruppen-Datei

/// Liest die Gruppen-Datei (Format und Inhalt werden geprüft).
pub fn load_file(path: &str) -> SbpResult<BlueprintGroupFile> {
    if !Path::new(path).exists() {
        return Err(SbpError::with(
            t(
                &format!("Gruppen-Datei fehlt: {path}"),
                &format!("Group file missing: {path}"),
            ),
            t(
                "Die Datei entsteht beim Extrahieren der Gruppierung (groups-extract). Ohne sie weiß das \
                 Werkzeug nicht, welche Blueprints wohin gehören.",
                "That file is created when extracting the grouping (groups-extract). Without it the tool does \
                 not know which blueprint belongs where.",
            ),
        ));
    }

    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) => return Err(SbpError::with(
            t(
                &format!("Gruppen-Datei ist kein lesbares JSON: {error}"),
                &format!("Group file is not readable JSON: {error}"),
            ),
            t(
                "Die Datei ist einfacher Text mit Gruppen und Blueprint-Namen. Handarbeit mit Tippfehler \
                 oder ein fremdes Programm macht sie unbrauchbar.",
                "The file is plain JSON with groups and blueprint names. Hand edits with typos or another \
                 program make it unusable.",
            ),
        )),
    };

    let text = text.strip_prefix('\u{feff}').unwrap_or(&text);

    let value = match json::parse(text) {
        Ok(value) => value,
        Err(problem) => {
            return Err(SbpError::with(
                t(
                    &format!("Gruppen-Datei ist kein lesbares JSON: {problem}"),
                    &format!("Group file is not readable JSON: {problem}"),
                ),
                t(
                    "Die Datei ist einfacher Text mit Gruppen und Blueprint-Namen. Handarbeit mit Tippfehler \
                     oder ein fremdes Programm macht sie unbrauchbar.",
                    "The file is plain JSON with groups and blueprint names. Hand edits with typos or another \
                     program make it unusable.",
                ),
            ))
        }
    };

    let file = from_json(&value);

    if !file.is_valid_format() {
        return Err(SbpError::with(
            t(
                "Gruppen-Datei hat ein unbekanntes Format.",
                "Group file has an unknown format.",
            ),
            t(
                &format!("Erwartet wird der Formatvermerk „{FORMAT_TAG}“. Andere Werkzeuge schreiben andere Dateien – diese gehört nicht hierher."),
                &format!("Expected format tag is \"{FORMAT_TAG}\". Other tools write different files – this one does not belong here."),
            ),
        ));
    }

    Ok(file)
}

fn from_json(value: &Json) -> BlueprintGroupFile {
    let mut file = BlueprintGroupFile {
        format: value.get("format").and_then(|v| v.as_str()).unwrap_or("").to_string(),
        source_save: value.get("sourceSave").and_then(|v| v.as_str()).unwrap_or("").to_string(),
        session_name: value.get("sessionName").and_then(|v| v.as_str()).unwrap_or("").to_string(),
        map_name: value.get("mapName").and_then(|v| v.as_str()).unwrap_or("").to_string(),
        extracted_utc: value.get("extractedUtc").and_then(|v| v.as_str()).unwrap_or("").to_string(),
        blueprint_count: value.get("blueprintCount").and_then(|v| v.as_i64()).unwrap_or(0) as i32,
        ..Default::default()
    };

    if let Some(categories) = value.get("categories").and_then(|v| v.as_array()) {
        for category in categories {
            let mut group = BlueprintGroup {
                name: category.get("category").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                icon_id: category.get("iconId").and_then(|v| v.as_i64()).unwrap_or(0) as i32,
                menu_priority: category.get("menuPriority").and_then(|v| v.as_f32()).unwrap_or(0.0),
                sub_categories: Vec::new(),
            };

            if let Some(subs) = category.get("subCategories").and_then(|v| v.as_array()) {
                for sub in subs {
                    let mut sub_group = BlueprintSubGroup {
                        name: sub.get("subCategory").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                        menu_priority: sub.get("menuPriority").and_then(|v| v.as_f32()).unwrap_or(0.0),
                        blueprints: Vec::new(),
                    };

                    if let Some(names) = sub.get("blueprints").and_then(|v| v.as_array()) {
                        for name in names {
                            if let Some(name) = name.as_str() {
                                sub_group.blueprints.push(name.to_string());
                            }
                        }
                    }

                    group.sub_categories.push(sub_group);
                }
            }

            file.categories.push(group);
        }
    }

    if let Some(renamed) = value.get("renamed").and_then(|v| v.as_array()) {
        for change in renamed {
            file.renamed.push(GroupNameChange {
                from: change.get("from").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                to: change.get("to").and_then(|v| v.as_str()).unwrap_or("").to_string(),
            });
        }
    }

    file
}

/// Schreibt die Gruppen-Datei (eingerückt, Umlaute unverändert, CRLF wie die C#-Fassung).
pub fn save_file(file: &mut BlueprintGroupFile, path: &str) -> SbpResult<()> {
    file.format = FORMAT_TAG.to_string();
    file.blueprint_count = file.blueprint_count_total();

    let text = to_json(file);
    let mut bytes: Vec<u8> = vec![0xEF, 0xBB, 0xBF];
    bytes.extend_from_slice(text.as_bytes());

    fs::write(path, bytes).map_err(|error| {
        SbpError::with(
            t(
                &format!("Gruppen-Datei konnte nicht geschrieben werden: {error}"),
                &format!("Could not write the group file: {error}"),
            ),
            t(
                "Der Ordner ist geschrieben, die Datei aber nicht angekommen: Ordner prüfen, Datei schließen \
                 (Spiel/Editor) und erneut versuchen.",
                "The folder is writable but the file did not arrive: check the folder, close the file \
                 (game/editor) and try again.",
            ),
        )
    })?;

    Ok(())
}

fn to_json(file: &BlueprintGroupFile) -> String {
    let end = json::line_break();
    let mut out = String::new();

    out.push('{');
    out.push_str(end);
    out.push_str("  \"format\": ");
    out.push_str(&json::escape(&file.format));
    out.push(',');
    out.push_str(end);
    out.push_str("  \"sourceSave\": ");
    out.push_str(&json::escape(&file.source_save));
    out.push(',');
    out.push_str(end);
    out.push_str("  \"sessionName\": ");
    out.push_str(&json::escape(&file.session_name));
    out.push(',');
    out.push_str(end);
    out.push_str("  \"mapName\": ");
    out.push_str(&json::escape(&file.map_name));
    out.push(',');
    out.push_str(end);
    out.push_str("  \"extractedUtc\": ");
    out.push_str(&json::escape(&file.extracted_utc));
    out.push(',');
    out.push_str(end);
    out.push_str(&format!("  \"blueprintCount\": {},", file.blueprint_count));
    out.push_str(end);

    if file.categories.is_empty() {
        out.push_str("  \"categories\": [],");
        out.push_str(end);
    } else {
        out.push_str("  \"categories\": [");
        out.push_str(end);

        for (index, group) in file.categories.iter().enumerate() {
            out.push_str("    {");
            out.push_str(end);
            out.push_str(&format!("      \"category\": {},", json::escape(&group.name)));
            out.push_str(end);
            out.push_str(&format!("      \"iconId\": {},", group.icon_id));
            out.push_str(end);
            out.push_str(&format!("      \"menuPriority\": {},", json::number_text(group.menu_priority)));
            out.push_str(end);

            if group.sub_categories.is_empty() {
                out.push_str("      \"subCategories\": []");
            } else {
                out.push_str("      \"subCategories\": [");
                out.push_str(end);

                for (sub_index, sub) in group.sub_categories.iter().enumerate() {
                    out.push_str("        {");
                    out.push_str(end);
                    out.push_str(&format!("          \"subCategory\": {},", json::escape(&sub.name)));
                    out.push_str(end);
                    out.push_str(&format!(
                        "          \"menuPriority\": {},",
                        json::number_text(sub.menu_priority)
                    ));
                    out.push_str(end);

                    if sub.blueprints.is_empty() {
                        out.push_str("          \"blueprints\": []");
                    } else {
                        out.push_str("          \"blueprints\": [");
                        out.push_str(end);

                        for (name_index, name) in sub.blueprints.iter().enumerate() {
                            out.push_str("            ");
                            out.push_str(&json::escape(name));
                            if name_index + 1 < sub.blueprints.len() {
                                out.push(',');
                            }
                            out.push_str(end);
                        }

                        out.push_str("          ]");
                    }

                    out.push_str(end);
                    out.push_str("        }");

                    if sub_index + 1 < group.sub_categories.len() {
                        out.push(',');
                    }
                    out.push_str(end);
                }

                out.push_str("      ]");
            }

            out.push_str(end);
            out.push_str("    }");

            if index + 1 < file.categories.len() {
                out.push(',');
            }
            out.push_str(end);
        }

        out.push_str("  ],");
        out.push_str(end);
    }

    if file.renamed.is_empty() {
        out.push_str("  \"renamed\": []");
    } else {
        out.push_str("  \"renamed\": [");
        out.push_str(end);

        for (index, change) in file.renamed.iter().enumerate() {
            out.push_str("    {");
            out.push_str(end);
            out.push_str(&format!("      \"from\": {},", json::escape(&change.from)));
            out.push_str(end);
            out.push_str(&format!("      \"to\": {}", json::escape(&change.to)));
            out.push_str(end);
            out.push_str("    }");

            if index + 1 < file.renamed.len() {
                out.push(',');
            }
            out.push_str(end);
        }

        out.push_str("  ]");
    }

    out.push_str(end);
    out.push('}');

    out
}

/// Trägt eine bei der Umwandlung entstandene Umbenennung in die Gruppen-Datei ein: Der Eintrag
/// bleibt in seiner Gruppe, erhält aber den neuen Namen, und der alte Name wird als „renamed“
/// vorgemerkt. Fehlt der Name in der Datei, wird der neue Bauplan in die Sammelgruppe „Neu“
/// nach Ordner einsortiert.
pub fn try_rename_entry(
    group_file_path: &str,
    old_name: &str,
    new_name: &str,
    blueprint_directory: Option<&str>,
) -> SbpResult<bool> {
    let group_file_path = full_path_or_self(group_file_path);

    if !Path::new(&group_file_path).exists() || old_name == new_name {
        return Ok(false);
    }

    let mut file = load_file(&group_file_path)?;
    let mut hits = 0;

    for group in &mut file.categories {
        for sub in &mut group.sub_categories {
            for slot in &mut sub.blueprints {
                if slot == old_name {
                    *slot = new_name.to_string();
                    hits += 1;
                }
            }
        }
    }

    if hits == 0 {
        if file.blueprint_names().iter().any(|name| name == new_name) {
            return Ok(false);
        }

        // Der Alt-Name stand nie in der Datei: den neuen Bauplan sichtbar einsortieren.
        let root = {
            let parent = parent_dir(&group_file_path);
            if parent.is_empty() {
                group_file_path.clone()
            } else {
                parent
            }
        };
        let directory = blueprint_directory.map(full_path_or_self);
        let (group_index, sub_index) = filing_sub(&mut file, &root, directory.as_deref());
        file.categories[group_index].sub_categories[sub_index]
            .blueprints
            .push(new_name.to_string());
    }

    file.renamed.push(GroupNameChange {
        from: old_name.to_string(),
        to: new_name.to_string(),
    });

    save_file(&mut file, &group_file_path)?;
    Ok(true)
}

/// Blueprint-Name → „Gruppe / Untergruppe“ aus der Gruppen-Datei (Anzeige und Liste).
pub fn group_index(file: &BlueprintGroupFile) -> HashMap<String, String> {
    let mut index: HashMap<String, String> = HashMap::new();

    for group in &file.categories {
        for sub in &group.sub_categories {
            for name in &sub.blueprints {
                let label = if group.name == sub.name {
                    group.name.clone()
                } else {
                    format!("{} / {}", group.name, sub.name)
                };
                index.insert(name.clone(), label);
            }
        }
    }

    index
}

/// Flache Liste der Gruppen-Datei (Gruppe, Untergruppe, Symbol, Blueprint) für die Anzeige.
pub fn list_rows(group_file_path: &str) -> SbpResult<Vec<(String, String, i32, String)>> {
    let mut rows = Vec::new();

    for group in load_file(group_file_path)?.categories {
        for sub in group.sub_categories {
            for name in sub.blueprints {
                rows.push((group.name.clone(), sub.name.clone(), group.icon_id, name));
            }
        }
    }

    Ok(rows)
}

// ------------------------------------------------------------ synchronisieren

/// Bringt die Gruppen-Datei und die Bauplan-Dateien auf dem Blatt in Deckung: Jeder Bauplan im
/// Ordner (inklusive Unterordnern), der in der Datei fehlt, wird einsortiert – neu entstandene
/// Namen mit Umbenennungsvermerk in dieselbe Untergruppe wie ihr früherer Name, alle übrigen in
/// eine Sammelgruppe nach Ordner.
pub fn sync(group_file_path: &str, blueprint_directory: &str) -> SbpResult<GroupSyncReport> {
    let group_file_path = full_path_or_self(group_file_path);
    let root = full_path_or_self(blueprint_directory);

    let mut file = load_file(&group_file_path)?;
    let mut report = file_into(&mut file, &root)?;
    save_file(&mut file, &group_file_path)?;

    report.group_file_path = group_file_path;
    Ok(report)
}

/// Einsortieren auf dem bereits gelesenen Dateiinhalt: schreibt die Datei nicht selbst.
pub fn file_into(file: &mut BlueprintGroupFile, root: &str) -> SbpResult<GroupSyncReport> {
    let mut listed: HashSet<String> = file.blueprint_names().into_iter().collect();
    let listed_before = file.blueprint_count;

    // „renamed“ ist die vorgemerkte Umbenennung: neuer Name → alte Namen in der Reihenfolge der Datei.
    let mut previous_name: Vec<(String, Vec<String>)> = Vec::new();

    for change in &file.renamed {
        match previous_name.iter_mut().find(|(to, _)| *to == change.to) {
            Some((_, origins)) => origins.push(change.from.clone()),
            None => previous_name.push((change.to.clone(), vec![change.from.clone()])),
        }
    }

    let mut added = 0;
    let mut renamed_hits = 0;

    for path in enumerate_sbp_files(root)? {
        let name = file_name_without_extension(&path);

        if !listed.insert(name.clone()) {
            continue;
        }

        let origins = previous_name
            .iter()
            .find(|(to, _)| *to == name)
            .map(|(_, origins)| origins.clone());

        let origin = origins
            .as_ref()
            .and_then(|origins| origins.iter().find(|from| !listed.contains(*from)).cloned());

        let target = match &origin {
            Some(origin) => {
                // Umbenannt (z. B. durch eine Auf-/Abwertung): in die Untergruppe des alten Namens.
                let found = find_sub_with(file, origin);
                renamed_hits += 1;
                found.expect("der Ursprung stand in der Gruppen-Datei")
            }
            None => {
                let directory = parent_dir(&path);
                filing_sub(file, root, if directory.is_empty() { None } else { Some(&directory) })
            }
        };

        file.categories[target.0].sub_categories[target.1]
            .blueprints
            .push(name);
        added += 1;
    }

    Ok(GroupSyncReport {
        added,
        from_renamed: renamed_hits,
        listed: listed_before,
        group_file_path: String::new(),
    })
}

/// Alle .sbp unterhalb eines Ordners – in derselben Reihenfolge wie C#s
/// `Directory.EnumerateFiles(root, "*.sbp", AllDirectories)`: erst alle Dateien des Ordners
/// (Namen sortiert, so wie das Dateisystem sie liefert), danach die Unterordner in Namensreihenfolge.
/// Beim Einsortieren hängt die Untergruppen-Reihenfolge in der Gruppen-Datei davon ab.
fn enumerate_sbp_files(root: &str) -> SbpResult<Vec<String>> {
    if !Path::new(root).is_dir() {
        return Err(SbpError::new(t(
            &format!("Verzeichnis nicht gefunden: {root}"),
            &format!("Directory not found: {root}"),
        )));
    }

    let mut found: Vec<String> = Vec::new();
    collect_sbp_files(Path::new(root), &mut found);
    Ok(found)
}

fn collect_sbp_files(directory: &Path, found: &mut Vec<String>) {
    let entries = match fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(_) => return,
    };

    let mut items: Vec<_> = entries.filter_map(|entry| entry.ok()).collect();
    items.sort_by_key(|entry| entry.file_name().to_string_lossy().to_lowercase());

    // erst die Dateien dieses Ordners, dann hinab in die Unterordner
    for item in &items {
        let path = item.path();
        if path.is_dir() {
            continue;
        }

        if path.to_string_lossy().to_lowercase().ends_with(".sbp") {
            found.push(path.to_string_lossy().to_string());
        }
    }

    for item in &items {
        let path = item.path();
        if path.is_dir() {
            collect_sbp_files(&path, found);
        }
    }
}

fn find_sub_with(file: &BlueprintGroupFile, name: &str) -> Option<(usize, usize)> {
    for (group_index, group) in file.categories.iter().enumerate() {
        for (sub_index, sub) in group.sub_categories.iter().enumerate() {
            if sub.blueprints.iter().any(|candidate| candidate == name) {
                return Some((group_index, sub_index));
            }
        }
    }

    None
}

/// Namen der Sammelgruppe für Baupläne ohne vorhandenen Eintrag – in beiden Sprachen gesucht.
pub const FILING_GROUP_NAMES: [&str; 2] = ["Neu", "New"];

/// Sammelgruppe der Gruppen-Datei: vorhandene oder neu angelegte Gruppe „Neu“ (englisch „New“).
pub fn filing_group(file: &mut BlueprintGroupFile) -> usize {
    match file
        .categories
        .iter()
        .position(|category| FILING_GROUP_NAMES.iter().any(|name| *name == category.name))
    {
        Some(index) => index,
        None => new_group(file, &t("Neu", "New")),
    }
}

/// Untergruppenname eines Ordners relativ zum Blueprint-Ordner: „ohne Ordner“ oder „Regal / Kleinteile“.
fn sub_name_from(root: &str, directory: Option<&str>) -> String {
    let relative = match directory {
        Some(directory) if !directory.is_empty() => relative_path(root, directory),
        _ => ".".to_string(),
    };

    if relative.is_empty() || relative == "." {
        return t("ohne Ordner", "no folder");
    }

    relative.replace('\\', "/").replace('/', " / ")
}

/// Untergruppe der Sammelgruppe, in die ein Bauplan dieses Ordners einsortiert wird.
pub fn filing_sub(
    file: &mut BlueprintGroupFile,
    root: &str,
    directory: Option<&str>,
) -> (usize, usize) {
    let group_index = filing_group(file);
    let sub_name = sub_name_from(root, directory);

    match file.categories[group_index]
        .sub_categories
        .iter()
        .position(|sub| sub.name == sub_name)
    {
        Some(sub_index) => (group_index, sub_index),
        None => {
            let sub_index = new_sub(file, group_index, &sub_name);
            (group_index, sub_index)
        }
    }
}

fn new_group(file: &mut BlueprintGroupFile, name: &str) -> usize {
    let (icon_id, menu_priority) = match file.categories.first() {
        Some(first) => (first.icon_id, first.menu_priority + 1.0),
        None => (0, 0.0),
    };

    file.categories.push(BlueprintGroup {
        name: name.to_string(),
        icon_id,
        menu_priority,
        sub_categories: Vec::new(),
    });

    file.categories.len() - 1
}

fn new_sub(file: &mut BlueprintGroupFile, group_index: usize, name: &str) -> usize {
    let menu_priority = match file.categories[group_index].sub_categories.last() {
        Some(last) => last.menu_priority + 1.0,
        None => 0.0,
    };

    file.categories[group_index]
        .sub_categories
        .push(BlueprintSubGroup {
            name: name.to_string(),
            menu_priority,
            blueprints: Vec::new(),
        });

    file.categories[group_index].sub_categories.len() - 1
}

// ------------------------------------------------------------ Spielstand-Ebene

/// Ergebnis des Einspielens: was im Spielstand verändert wurde.
#[derive(Clone, Debug, Default)]
pub struct GroupChangeReport {
    pub added: i32,
    pub removed: i32,
    pub moved: i32,
    pub kept: i32,
    pub new_categories: i32,
    pub new_sub_categories: i32,

    /// Namen aus der Gruppen-Datei ohne Bauplan-Datei auf der Festplatte: nicht eingetragen.
    pub skipped: i32,

    /// Ein Teil der übersprungenen Namen (für die Rückmeldung).
    pub skipped_names: Vec<String>,

    /// Gruppen und Untergruppen, deren Menü-Priorität neu nummeriert wurde (das Spiel ignoriert
    /// Untergruppen mit unbrauchbarer Priorität und legt ihre Baupläne in die Sammelgruppe).
    pub priority_fixes: i32,

    pub body_delta: i32,

    /// Spielstand, der am Ende die Gruppen enthält (bei -o die neue Datei).
    pub target_path: String,

    /// Sicherung des ursprünglichen Spielstands (nur wenn er ersetzt wurde).
    pub backup_path: Option<String>,
}

impl GroupChangeReport {
    pub fn any_change(&self) -> bool {
        self.added > 0
            || self.removed > 0
            || self.moved > 0
            || self.new_categories > 0
            || self.new_sub_categories > 0
            || self.priority_fixes > 0
    }

    pub fn summary(&self) -> String {
        let new_groups = if self.new_categories > 0 {
            t(
                &format!(", {} neue Gruppe", self.new_categories),
                &format!(", {} new category", self.new_categories),
            )
        } else {
            String::new()
        };

        let new_subs = if self.new_sub_categories > 0 {
            t(
                &format!(", {} neue Untergruppe", self.new_sub_categories),
                &format!(", {} new sub-category", self.new_sub_categories),
            )
        } else {
            String::new()
        };

        let skipped = if self.skipped > 0 {
            t(
                &format!(", {} ohne Bauplan-Datei übersprungen", self.skipped),
                &format!(", {} skipped without a blueprint file", self.skipped),
            )
        } else {
            String::new()
        };

        let prioritaeten = if self.priority_fixes > 0 {
            t(
                &format!(", {} Prioritäten neu nummeriert", self.priority_fixes),
                &format!(", {} menu priorities renumbered", self.priority_fixes),
            )
        } else {
            String::new()
        };

        t(
            &format!(
                "{} eingetragen, {} entfernt, {} verschoben, {} unverändert{}{}{}{}",
                self.added, self.removed, self.moved, self.kept, new_groups, new_subs, skipped, prioritaeten
            ),
            &format!(
                "{} added, {} removed, {} moved, {} unchanged{}{}{}{}",
                self.added, self.removed, self.moved, self.kept, new_groups, new_subs, skipped, prioritaeten
            ),
        )
    }
}

// ------------------------------------------------------------ Spielstand-Zugriff

/// Zugriff auf den Spielstand: Datei, Leibaufbau, BlueprintSubsystem-Datensatz und Gruppen-Property.
struct SaveContext {
    archive: SaveArchive,
    layout: SaveBodyLayout,
    record: SaveObjectRecord,
    property: SaveProperty,
}

/// Öffnet den Spielstand und holt den Datensatz samt Gruppen-Property.
fn open(save_path: &str) -> SbpResult<SaveContext> {
    if !Path::new(save_path).exists() {
        return Err(SbpError::with(
            t(
                &format!("Spielstand nicht gefunden: {save_path}"),
                &format!("Savegame not found: {save_path}"),
            ),
            t(
                "Satisfactory legt Spielstände unter \\Users\\<Name>\\AppData\\Local\\FactoryGame\\Saved\\SaveGames \
                 ab (eigene Bibliotheken und Netzwerkordner sind möglich). Pfad korrigieren oder --save nutzen.",
                "Satisfactory keeps saves in \\Users\\<name>\\AppData\\Local\\FactoryGame\\Saved\\SaveGames \
                 (custom libraries and network folders are possible too). Fix the path or use --save.",
            ),
        ));
    }

    let archive = SaveArchive::load(save_path)?;
    let layout = SaveBodyLayout::parse(&archive.body, &archive.header)?;

    if !layout.uses_complete_property_tags() {
        return Err(SbpError::with(
            t(
                &format!(
                    "Spielstand nutzt alte Property-Tags (UE5 {}, Custom-Version {}).",
                    layout.package_file_version_ue5, layout.save_version
                ),
                &format!(
                    "Savegame uses old property tags (UE5 {}, custom version {}).",
                    layout.package_file_version_ue5, layout.save_version
                ),
            ),
            t(
                "Alte Stände schreiben den Typ jeder Property in den Tag, neue in einen Typbaum. Gruppierungen \
                 lassen sich erst ab Custom-Version 53 und UE5-Paketversion 1012 sicher verändern.",
                "Old saves write the type of every property into the tag, new saves write a type tree. Grouping \
                 can only be changed safely from custom version 53 and UE5 package version 1012 on.",
            ),
        ));
    }

    let record = match &layout.blueprint_subsystem {
        Some(record) => record.clone(),
        None => {
            return Err(SbpError::with(
                t(
                    "BlueprintSubsystem nicht im Spielstand gefunden.",
                    "BlueprintSubsystem not found in the savegame.",
                ),
                t(
                    "Die Blueprint-Gruppen gehören diesem System. Fehlt der Datensatz, ist der Spielstand \
                     unvollständig oder ein anderes Format als erwartet.",
                    "The blueprint groups belong to that system. Without the record the savegame is incomplete \
                     or in another format than expected.",
                ),
            ))
        }
    };

    let property = category_property(&archive.body, &record)?;

    Ok(SaveContext { archive, layout, record, property })
}

/// Liest die Properties des BlueprintSubsystem-Datensatzes und holt die Gruppen-Property.
fn category_property(body: &[u8], record: &SaveObjectRecord) -> SbpResult<SaveProperty> {
    let (properties, _, _) = spt::read_object_properties(body, record, "BlueprintSubsystem")?;

    match properties.into_iter().find(|property| property.name == "mBlueprintCategoryRecords") {
        Some(property) => Ok(property),
        None => Err(SbpError::with(
            t(
                "mBlueprintCategoryRecords fehlt im BlueprintSubsystem-Datensatz.",
                "mBlueprintCategoryRecords is missing from the blueprint subsystem record.",
            ),
            t(
                "Dieses Feld enthält alle Blueprint-Gruppen des Spielstands. Ohne es gibt es nichts einzuspielen.",
                "That field holds every blueprint group of the savegame. Without it there is nothing to apply.",
            ),
        )),
    }
}

fn category_elements(property: &SaveProperty) -> SbpResult<&Vec<SavePropertyStruct>> {
    match &property.elements {
        Some(elements) if !elements.is_empty() => Ok(elements),
        _ => Err(SbpError::with(
            t(
                "mBlueprintCategoryRecords ist leer oder nicht lesbar.",
                "mBlueprintCategoryRecords is empty or unreadable.",
            ),
            t(
                "Die Gruppen stehen als Liste von Structs in diesem Feld. Leere oder fremde Inhalte lassen sich \
                 nicht auswerten.",
                "The groups are a list of structs in that field. Empty or foreign content cannot be evaluated.",
            ),
        )),
    }
}

// ------------------------------------------------------------ extrahieren

/// Liest die Gruppierung des Spielstands und schreibt sie als Datei in den Blueprint-Ordner.
pub fn extract(save_path: &str, group_file_path: &str) -> SbpResult<BlueprintGroupFile> {
    extract_core(save_path, group_file_path, None).map(|(file, _)| file)
}

/// Wie `extract`, aber mit sofortigem Abgleich: die Baupläne dieses Ordners, die dem Spielstand
/// fehlen, werden vor dem Schreiben einsortiert.
pub fn extract_with_sync(
    save_path: &str,
    group_file_path: &str,
    blueprint_directory: &str,
) -> SbpResult<(BlueprintGroupFile, GroupSyncReport)> {
    extract_core(
        save_path,
        &full_path_or_self(group_file_path),
        Some(full_path_or_self(blueprint_directory)),
    )
}

fn extract_core(
    save_path: &str,
    group_file_path: &str,
    filing_root: Option<String>,
) -> SbpResult<(BlueprintGroupFile, GroupSyncReport)> {
    let context = open(save_path)?;
    let mut file = from_save(&context.property)?;

    file.source_save = file_name(save_path).to_string();
    file.session_name = context.archive.header.session_name.clone();
    file.map_name = context.archive.header.map_name.clone();
    file.extracted_utc = utc_stamp();

    let directory = parent_dir(group_file_path);

    if !directory.is_empty() {
        fs::create_dir_all(&directory).map_err(crate::edit_pipeline::io_error)?;
    }

    let mut report = GroupSyncReport { group_file_path: full_path_or_self(group_file_path), ..Default::default() };

    if let Some(root) = filing_root {
        report = file_into(&mut file, &root)?;
        report.group_file_path = full_path_or_self(group_file_path);
    }

    // Einsortieren vor dem Schreiben: beim ersten Blick ist die Datei vollständig.
    save_file(&mut file, group_file_path)?;

    Ok((file, report))
}

/// Überträgt die Gruppenstruktur des BlueprintSubsystem-Datensatzes in die Datei-Form.
fn from_save(property: &SaveProperty) -> SbpResult<BlueprintGroupFile> {
    let mut file = BlueprintGroupFile::default();

    for element in category_elements(property)? {
        let group = BlueprintGroup {
            name: element.text_value("CategoryName"),
            icon_id: number_value(element.find("IconID")) as i32,
            menu_priority: number_value(element.find("MenuPriority")) as f32,
            sub_categories: Vec::new(),
        };

        let mut sub_categories = Vec::new();

        for sub in element.find("SubCategoryRecords").and_then(|s| s.elements.as_ref()).map(Vec::as_slice).unwrap_or(&[]) {
            let mut blueprints = Vec::new();

            for name in sub.find("BlueprintNames").and_then(|s| s.strings.as_ref()).map(Vec::as_slice).unwrap_or(&[]) {
                blueprints.push(name.text.clone());
            }

            sub_categories.push(BlueprintSubGroup {
                name: sub.text_value("SubCategoryName"),
                menu_priority: number_value(sub.find("MenuPriority")) as f32,
                blueprints,
            });
        }

        file.categories.push(BlueprintGroup { sub_categories, ..group });
    }

    Ok(file)
}

// ------------------------------------------------------------ Zielbaum

/// Ein Gruppen-Struct mit seinem Zielinhalt und der Rohvorlage des Spielstands.
#[derive(Clone, Debug)]
pub struct CategoryTree {
    pub template: SavePropertyStruct,
    pub name: String,
    pub is_undefined: bool,
    pub icon_id: f64,
    pub menu_priority: f64,
    pub created: bool,
    pub subs: Vec<SubTree>,
}

/// Ein Untergruppen-Struct mit seinem Zielinhalt und der Rohvorlage des Spielstands.
#[derive(Clone, Debug)]
pub struct SubTree {
    pub template: SavePropertyStruct,
    pub name: String,
    pub is_undefined: bool,
    pub menu_priority: f64,
    pub created: bool,
    pub blueprints: Vec<String>,

    /// Originalbytes der gespeicherten Namen (Text → Rohbytes inkl. Längenfeld). Unveränderte
    /// Namen werden damit byte-genau zurückgeschrieben, so wie das Spiel sie angelegt hat.
    pub original_name_bytes: HashMap<String, Vec<u8>>,
}

pub fn tree_from_save(property: &SaveProperty) -> SbpResult<Vec<CategoryTree>> {
    let elements = category_elements(property)?;
    let mut tree = Vec::with_capacity(elements.len());

    for element in elements {
        let mut category = CategoryTree {
            template: element.clone(),
            name: element.text_value("CategoryName"),
            is_undefined: element.find("IsUndefined").map(|p| p.flag_value()).unwrap_or(false),
            icon_id: number_value(element.find("IconID")),
            menu_priority: number_value(element.find("MenuPriority")),
            created: false,
            subs: Vec::new(),
        };

        for sub in element.find("SubCategoryRecords").and_then(|s| s.elements.as_ref()).map(Vec::as_slice).unwrap_or(&[]) {
            let mut subgroup = SubTree {
                template: sub.clone(),
                name: sub.text_value("SubCategoryName"),
                is_undefined: is_flag_set(sub.find("IsUndefined")),
                menu_priority: number_value(sub.find("MenuPriority")),
                created: false,
                blueprints: Vec::new(),
                original_name_bytes: HashMap::new(),
            };

            for name in sub.find("BlueprintNames").and_then(|s| s.strings.as_ref()).map(Vec::as_slice).unwrap_or(&[]) {
                subgroup.original_name_bytes.entry(name.text.clone()).or_insert_with(|| name.raw.clone());
                subgroup.blueprints.push(name.text.clone());
            }

            category.subs.push(subgroup);
        }

        tree.push(category);
    }

    Ok(tree)
}

/// Überträgt die Gruppen-Datei in den Baum des Spielstands: Namen der Datei landen in ihrer Gruppe,
/// vorgemerkte Alt-Namen fallen weg, fehlende Gruppen und Untergruppen entstehen aus einer Vorlage.
/// Ohne Bauplan-Datei wird nichts erfunden; gelöscht wird nur, was `prune_missing` erlaubt.
pub fn merge(
    tree: &mut Vec<CategoryTree>,
    file: &BlueprintGroupFile,
    disk_blueprint_names: Option<&HashSet<String>>,
    prune_missing: bool,
) -> SbpResult<GroupChangeReport> {
    let mut removals: HashSet<String> = file.renamed.iter().filter(|change| !change.from.is_empty()).map(|c| c.from.clone()).collect();

    // Vorlage für neue Untergruppen: die erste Untergruppe des Spielstands.
    let fallback = tree.iter().enumerate().find_map(|(index, category)| {
        if category.subs.is_empty() { None } else { Some((index, 0usize)) }
    });

    let mut wanted: HashMap<String, (usize, usize)> = HashMap::new();

    for (group, sub, name) in file.blueprints() {
        let category_index = category_for(tree, group)?;
        let sub_index = sub_for(tree, category_index, &sub.name, fallback)?;
        wanted.insert(name.to_string(), (category_index, sub_index));
    }

    let mut removed = 0;
    let mut moved = 0;
    let mut placed: HashSet<String> = HashSet::new();

    // Alt-Namen aus Umbenennungen: nur weg, wenn die zugehörige Bauplan-Datei nicht mehr da ist.
    if let Some(disk) = disk_blueprint_names {
        removals = removals.difference(disk).cloned().collect();
    }

    let mut moves: Vec<(usize, usize, String, Vec<u8>)> = Vec::new();

    // Referenzpunkt der Baumliste: über ihn lässt sich jede Kategorie ihrer Nummer zuordnen
    // (dasselbe Ergebnis wie der Referenzvergleich `target == sub` in der C#-Fassung).
    let base = tree.as_mut_ptr();

    for category in tree.iter_mut() {
        let category_index = unsafe { (category as *const CategoryTree).offset_from(base) } as usize;

        for (sub_index, sub) in category.subs.iter_mut().enumerate() {
            let names: Vec<String> = sub.blueprints.clone();
            let raw_names: HashMap<String, Vec<u8>> = sub.original_name_bytes.clone();
            let mut kept: Vec<String> = Vec::with_capacity(names.len());

            for name in &names {
                if removals.contains(name) {
                    removed += 1;
                    continue;
                }

                if let Some(target) = wanted.get(name) {
                    if *target == (category_index, sub_index) {
                        kept.push(name.clone());
                        placed.insert(name.clone());
                    } else {
                        // die Datei will ihn in einer anderen Gruppe
                        moved += 1;

                        if let Some(raw) = raw_names.get(name) {
                            moves.push((target.0, target.1, name.clone(), raw.clone()));
                        }
                    }

                    continue;
                }

                if prune_missing {
                    if let Some(disk) = disk_blueprint_names {
                        if !disk.contains(name) {
                            // --prune-missing: ohne Bauplan-Datei darf der Eintrag nicht bleiben
                            removed += 1;
                            continue;
                        }
                    }
                }

                // erst nach dem Extrahieren entstanden: bleibt, wo er steht
                kept.push(name.clone());
            }

            sub.blueprints = kept;
        }
    }

    for (category_index, sub_index, name, raw) in moves {
        tree[category_index].subs[sub_index].original_name_bytes.entry(name).or_insert(raw);
    }

    let mut added = 0;
    let mut skipped: Vec<String> = Vec::new();

    for (_, _, name) in file.blueprints() {
        let (category_index, sub_index) = match wanted.get(name) {
            Some(target) => *target,
            None => continue,
        };

        if placed.insert(name.to_string()) {
            if let Some(disk) = disk_blueprint_names {
                if !disk.contains(name) {
                    // keine Bauplan-Datei da: kein Gespenst im Spielstand anlegen
                    skipped.push(name.to_string());
                    continue;
                }
            }

            tree[category_index].subs[sub_index].blueprints.push(name.to_string());
            added += 1;
        }
    }

    // Das Spiel wirft Baupläne aus Untergruppen, deren Menü-Priorität unbrauchbar ist (größter
    // Float-Wert): jede neu angelegte Gruppe/Untergruppe und jede unbrauchbare Zahl bekommt deshalb
    // eine eigene Stelle in der Reihenfolge des Baums.
    let (renumbered_groups, renumbered_subs) = nummeriere_prioritaeten(tree);

    let mut kept_total = 0;
    let mut new_subs = 0;

    for category in tree.iter() {
        for sub in &category.subs {
            kept_total += sub.blueprints.len() as i32;

            if sub.created {
                new_subs += 1;
            }
        }
    }

    let new_categories = tree.iter().filter(|category| category.created).count() as i32;

    skipped.truncate(6);

    Ok(GroupChangeReport {
        added,
        removed,
        moved,
        kept: kept_total,
        new_categories,
        new_sub_categories: new_subs,
        skipped: skipped.len() as i32,
        skipped_names: skipped,
        priority_fixes: renumbered_groups + renumbered_subs,
        ..Default::default()
    })
}

/// Obergrenze einer brauchbaren Menü-Priorität: das Spiel rechnet mit kleinen Stellen (gemessen
/// 0.0 bis 12.0). Der größte Float-Wert (3,4 · 10^38, Bytes `ff ff 7f 7f`) entsteht, wenn das
/// Gerüst einer Vorlage mit ungeordnetem Feldwert übernommen wird.
const PLAUSIBLE_PRIORITY_MAX: f64 = 100_000.0;

/// Ist diese Zahl als Menü-Priorität brauchbar? Untergruppen mit dem größten Float-Wert bleiben im
/// Spiel leer: das Spiel wirft ihre Baupläne in die Sammelgruppe (gemessen an einem echten
/// Spielstand, siehe docs/blueprint-groups.md).
fn plausible_prioritaet(wert: f64) -> bool {
    wert.is_finite() && wert.abs() <= PLAUSIBLE_PRIORITY_MAX
}

/// Gibt den Einträgen Zahlen, die das Spiel akzeptiert. Bestehende Einträge mit unbrauchbarer Zahl
/// bekommen die Stelle, an der sie in der Liste stehen (0.0, 1.0, 2.0 …) – genau so nummeriert das
/// Spiel selbst. Neu angelegte Gruppen und Untergruppen bekommen die nächste freie Stelle nach der
/// höchsten sinnhaften Zahl derselben Liste. Eine Liste ohne Befund wird gar nicht angefasst und
/// bleibt Byte für Byte gleich. Rückgabe: (neu nummerierte Gruppen, neu nummerierte Untergruppen).
fn nummeriere_prioritaeten(tree: &mut [CategoryTree]) -> (i32, i32) {
    let mut gruppen = 0;
    let mut untergruppen = 0;

    let hochste_gruppe = hochste_sinnhafte_prioritaet(tree.iter().filter(|kategorie| !kategorie.created).map(|kategorie| kategorie.menu_priority));
    let mut naechste_gruppe = if hochste_gruppe.is_finite() { hochste_gruppe + 1.0 } else { 0.0 };

    for (index, kategorie) in tree.iter_mut().enumerate() {
        if kategorie.created {
            kategorie.menu_priority = naechste_gruppe;
            naechste_gruppe += 1.0;
            gruppen += 1;
        } else if !plausible_prioritaet(kategorie.menu_priority) {
            kategorie.menu_priority = index as f64;
            gruppen += 1;
        }

        if !kategorie.subs.iter().any(|sub| sub.created || !plausible_prioritaet(sub.menu_priority)) {
            continue;
        }

        let hochste_untergruppe =
            hochste_sinnhafte_prioritaet(kategorie.subs.iter().filter(|sub| !sub.created).map(|sub| sub.menu_priority));
        let mut naechste_untergruppe = if hochste_untergruppe.is_finite() { hochste_untergruppe + 1.0 } else { 0.0 };

        for (index, sub) in kategorie.subs.iter_mut().enumerate() {
            if sub.created {
                sub.menu_priority = naechste_untergruppe;
                naechste_untergruppe += 1.0;
                untergruppen += 1;
            } else if !plausible_prioritaet(sub.menu_priority) {
                sub.menu_priority = index as f64;
                untergruppen += 1;
            }
        }
    }

    (gruppen, untergruppen)
}

/// Höchste brauchbare Priorität einer Liste, `NEG_INFINITY` ohne solchen Wert.
fn hochste_sinnhafte_prioritaet(werte: impl Iterator<Item = f64>) -> f64 {
    werte.filter(|wert| plausible_prioritaet(*wert)).fold(f64::NEG_INFINITY, f64::max)
}

/// Gruppe der Datei im Baum – fehlt sie, entsteht sie aus der ersten vorhandenen Gruppe.
fn category_for(tree: &mut Vec<CategoryTree>, group: &BlueprintGroup) -> SbpResult<usize> {
    if let Some(index) = tree.iter().position(|category| category.name == group.name) {
        return Ok(index);
    }

    let template = match tree.first() {
        Some(category) => category.template.clone(),
        None => {
            return Err(SbpError::with(
                t(
                    "Der Spielstand hat keine Gruppe als Vorlage.",
                    "The savegame has no category to copy.",
                ),
                t(
                    "Neue Gruppen übernehmen die Felder einer vorhandenen Gruppe. Ohne jede Gruppe fehlt das \
                     Gerüst für den Eintrag.",
                    "New categories copy the fields of an existing one. Without any category the entry has no \
                     skeleton.",
                ),
            ))
        }
    };

    tree.push(CategoryTree {
        template,
        name: group.name.clone(),
        is_undefined: false,
        icon_id: group.icon_id as f64,
        menu_priority: group.menu_priority as f64,
        created: true,
        subs: Vec::new(),
    });

    Ok(tree.len() - 1)
}

/// Untergruppe der Datei im Baum – fehlt sie, entsteht sie aus einer vorhandenen Untergruppe.
fn sub_for(tree: &mut [CategoryTree], category_index: usize, sub_name: &str, fallback: Option<(usize, usize)>) -> SbpResult<usize> {
    if let Some(index) = tree[category_index].subs.iter().position(|sub| sub.name == sub_name) {
        return Ok(index);
    }

    let template = if let Some(sub) = tree[category_index].subs.first() {
        sub.template.clone()
    } else {
        match fallback {
            Some((category, sub)) => tree[category].subs[sub].template.clone(),
            None => {
                return Err(SbpError::with(
                    t(
                        &format!("Gruppe „{}“ hat keine Untergruppe als Vorlage.", tree[category_index].name),
                        &format!("Categorie \"{}\" has no sub-category to copy.", tree[category_index].name),
                    ),
                    t(
                        "Neue Untergruppen übernehmen die Felder einer vorhandenen Untergruppe. Ohne eine solche \
                         Vorlage fehlt das Gerüst für den Eintrag.",
                        "New sub-categorien copy the fields of an existing one. Without such a template the entry \
                         has no skeleton.",
                    ),
                ))
            }
        }
    };

    let menu_priority = number_value(template.properties.iter().find(|property| property.name == "MenuPriority"));

    tree[category_index].subs.push(SubTree {
        template,
        name: sub_name.to_string(),
        is_undefined: false,
        menu_priority,
        created: true,
        blueprints: Vec::new(),
        original_name_bytes: HashMap::new(),
    });

    Ok(tree[category_index].subs.len() - 1)
}

// ------------------------------------------------------------ einspielen

/// Spielt die Gruppen-Datei in den Spielstand zurück: Blueprints aus der Datei kommen in ihre Gruppe,
/// vorgemerkte Alt-Namen verschwinden, fehlende Untergruppen entstehen aus einer Vorlage. Blueprints,
/// die erst nach dem Extrahieren entstanden sind, bleiben unangetastet. `disk_blueprint_names` sind
/// die Bauplan-Dateien im Zielordner: ohne solche Datei wird kein Eintrag erfunden, und mit
/// `prune_missing` fallen Spielstand-Einträge ohne Datei weg.
/// Vor dem Ersetzen prüft das Werkzeug das Ergebnis byte-genau; die Originaldatei bleibt als .bak erhalten.
pub fn apply(
    save_path: &str,
    group_file_path: &str,
    output_path: Option<&str>,
    disk_blueprint_names: Option<HashSet<String>>,
    prune_missing: bool,
) -> SbpResult<GroupChangeReport> {
    let file = load_file(group_file_path)?;
    let context = open(save_path)?;

    let target = match output_path {
        Some(path) if !path.trim().is_empty() => full_path_or_self(path),
        _ => save_path.to_string(),
    };
    let replaces = target == full_path_or_self(save_path);

    if replaces && save_archive::is_locked(save_path) {
        return Err(SbpError::with(
            t(
                &format!("Spielstand ist gesperrt (läuft das Spiel noch?): {save_path}"),
                &format!("Savegame is locked (is the game still running?): {save_path}"),
            ),
            t(
                "Satisfactory hält die Savegame-Datei geöffnet, solange die Sitzung läuft. Spiel beenden und \
                 erst dann die Gruppierung einspielen.",
                "Satisfactory keeps the save file open while the session runs. End the game before applying the \
                 grouping.",
            ),
        ));
    }

    let mut tree = tree_from_save(&context.property)?;
    let mut changes = merge(&mut tree, &file, disk_blueprint_names.as_ref(), prune_missing)?;
    changes.target_path = target.clone();

    if !changes.any_change() {
        return Ok(changes);
    }

    let (new_body, delta) = patched_body(&context, &tree)?;
    verify_patched_body(&context, &new_body, delta, &tree)?;

    let directory = parent_dir(&target);
    let stem = file_name_without_extension(&target);
    let stamp = local_stamp();
    let temporary = join_path(&directory, &format!("{stem}.{stamp}.groups.tmp"));

    let backup = if Path::new(&format!("{save_path}.bak")).exists() {
        join_path(&directory, &format!("{stem}.{stamp}.bak"))
    } else {
        format!("{target}.bak")
    };

    fs::create_dir_all(&directory).map_err(crate::edit_pipeline::io_error)?;

    let written = (|| -> SbpResult<()> {
        context.archive.write_to(&temporary, &new_body)?;
        verify_written_file(&temporary, &context, &tree)?;

        if replaces {
            replace_file(&temporary, &target, &backup).map_err(crate::edit_pipeline::io_error)?;
        } else {
            fs::copy(&temporary, &target).map_err(crate::edit_pipeline::io_error)?;
            fs::remove_file(&temporary).map_err(crate::edit_pipeline::io_error)?;
        }

        Ok(())
    })();

    if let Err(error) = written {
        try_delete(&temporary);

        if error.kind == ErrorKind::File {
            return Err(SbpError::with(
                t(
                    &format!("Spielstand konnte nicht ersetzt werden: {}", error.message),
                    &format!("Could not replace the savegame: {}", error.message),
                ),
                t(
                    "Der Spielstand ist geschlossen, anderweitig gesperrt oder auf einem Netzwerkordner ohne \
                     Schreibrecht. Spiel beenden und Schreibrecht prüfen – der unveränderte Stand bleibt erhalten.",
                    "The save file is closed, locked by someone else, or on a network folder without write \
                     access. End the game and check the permissions – the untouched save stays as it is.",
                ),
            ));
        }

        return Err(error);
    }

    changes.body_delta = delta;
    changes.backup_path = if replaces { Some(backup) } else { None };

    Ok(changes)
}

/// Ersetzt eine Datei und legt die vorherige Fassung als Sicherung ab (wie `File.Replace`).
/// Auf Windows durch die Win32-Ersetzung, sonst durch zwei Umbenennungen – dieselbe Wirkung.
fn replace_file(temporary: &str, target: &str, backup: &str) -> std::io::Result<()> {
    #[cfg(windows)]
    {
        use std::ffi::OsStr;
        use std::os::windows::ffi::OsStrExt;

        #[link(name = "kernel32")]
        extern "system" {
            fn ReplaceFileW(
                lpReplacedFileName: *const u16,
                lpReplacementFileName: *const u16,
                lpBackupFileName: *const u16,
                dwReplaceFlags: u32,
                lpExclude: *const u8,
                lpReserved: *const u8,
            ) -> i32;
        }

        let wide = |text: &str| -> Vec<u16> { OsStr::new(text).encode_wide().chain(std::iter::once(0)).collect() };
        let (replaced, replacement, backup_wide) = (wide(target), wide(temporary), wide(backup));

        // REPLACEFILE_IGNORE_MERGE_ERRORS (0x04) und IGNORE_ATTR_SECURITY_AND_RESOURCES (0x10).
        let replaced_ok = unsafe {
            ReplaceFileW(
                replaced.as_ptr(),
                replacement.as_ptr(),
                backup_wide.as_ptr(),
                0x04 | 0x10,
                std::ptr::null(),
                std::ptr::null(),
            )
        };

        if replaced_ok != 0 {
            return Ok(());
        }

        // Netzwerkordner ohne Ersetzungsrecht: dieselbe Wirkung in zwei Schritten.
        fs::rename(target, backup).and_then(|_| fs::rename(temporary, target))
    }

    #[cfg(not(windows))]
    {
        fs::rename(target, backup).and_then(|_| fs::rename(temporary, target))
    }
}

fn try_delete(path: &str) {
    // Die Restdatei stört nicht: sie endet auf .tmp und Satisfactory ignoriert sie.
    if Path::new(path).exists() {
        let _ = fs::remove_file(path);
    }
}

// ------------------------------------------------------------ Schreiben

/// Baut den Wert von mBlueprintCategoryRecords neu: Anzahl + Structs aus den Vorlagen.
pub fn build_category_array(tree: &[CategoryTree]) -> Vec<u8> {
    let mut out = BinOut::new();
    out.i32(tree.len() as i32);

    for category in tree {
        out.bytes(&build_category_value(category));
    }

    out.into_vec()
}

/// Setzt den neu gebauten Gruppenwert in den Leib ein: Property-Größe, Datensatz-Größe,
/// Datenblock-Länge und Leibgröße folgen nach. Alles davon liegt vor der eingeschriebenen
/// Stelle, deshalb bleiben die Offsets der übrigen Datensätze gültig.
fn patched_body(context: &SaveContext, tree: &[CategoryTree]) -> SbpResult<(Vec<u8>, i32)> {
    let property = &context.property;
    let value_bytes = build_category_array(tree);
    let region = region_with_new_value(property, &value_bytes);
    let delta = region.len() as i64 - (property.value_end() - property.start) as i64;

    let body = &context.archive.body;
    let mut rebuilt = BinOut::new();
    rebuilt.bytes(&body[..context.record.binary_size_offset]);
    rebuilt.i32((context.record.binary_size as i64 + delta) as i32); // Größe des Datensatzes
    rebuilt.bytes(&body[context.record.content_start..property.start]);
    rebuilt.bytes(&region);
    rebuilt.bytes(&body[property.value_end()..context.record.content_end]);
    rebuilt.bytes(&body[context.record.content_end..]);

    let mut new_body = rebuilt.into_vec();
    write_i32_at(&mut new_body, save_body_layout::TOTAL_REST_SIZE_OFFSET, context.layout.total_rest_size + delta as i32);
    write_i32_at(
        &mut new_body,
        context.layout.persistent_data_length_offset as usize,
        context.layout.persistent_data_length + delta as i32,
    );

    Ok((new_body, delta as i32))
}

/// Prüfstufe ohne Spielstand-Schreibzugriff: Gruppen lesen, byte-genau neu aufbauen und in den
/// Spielstand einsetzen. Der Rückgabewert ist die fertige Spielstandsdatei – Prüfungswerkzeuge
/// (etwa ein unabhängiger Parser) können sie lesen, bevor sie irgendwo geschrieben wird.
pub fn patch_body(save_path: &str, file: &BlueprintGroupFile) -> SbpResult<Vec<u8>> {
    let context = open(save_path)?;
    let mut tree = tree_from_save(&context.property)?;
    let changes = merge(&mut tree, file, None, false)?;

    if !changes.any_change() {
        return Ok(context.archive.body.clone());
    }

    let (new_body, delta) = patched_body(&context, &tree)?;
    verify_patched_body(&context, &new_body, delta, &tree)?;

    Ok(new_body)
}

/// Selbsttest der Wiedergabe: Liest die Gruppen des Spielstands und baut denselben Inhalt aus den
/// Vorlagen wieder auf. Ohne Übereinstimmung Byte für Byte ist das Aufschreiben der Gruppen unverlässlich.
#[derive(Debug)]
pub struct RoundTripCheck {
    pub original: String,
    pub rebuilt: String,
    pub first_difference: usize,
    pub original_length: usize,
    pub rebuilt_length: usize,
}

pub fn round_trip_check(save_path: &str) -> SbpResult<RoundTripCheck> {
    let context = open(save_path)?;
    let original = context.property.value_bytes.clone();
    let rebuilt = build_category_array(&tree_from_save(&context.property)?);

    let limit = std::cmp::min(original.len(), rebuilt.len());
    let mut at = 0;

    while at < limit && original[at] == rebuilt[at] {
        at += 1;
    }

    let take = std::cmp::min(48, limit.saturating_sub(at));

    Ok(RoundTripCheck {
        original: hex(&original[at..at + take]),
        rebuilt: hex(&rebuilt[at..at + take]),
        first_difference: at,
        original_length: original.len(),
        rebuilt_length: rebuilt.len(),
    })
}

/// Baut ein Gruppen-Struct: unbekannte Felder byte-genau, bekannte Felder aus dem Zielbaum.
pub fn build_category_value(category: &CategoryTree) -> Vec<u8> {
    let mut out = BinOut::new();

    for property in &category.template.properties {
        let mut bool_value: Option<bool> = None;
        let value: Vec<u8> = match property.name.as_str() {
            "CategoryName" => spt::fstring_bytes_like(&category.name, Some(&property.value_bytes)),
            "SubCategoryRecords" => build_sub_array(category),
            "IsUndefined" => {
                bool_value = Some(category.is_undefined);
                Vec::new()
            }
            "IconID" => number_bytes(property, category.icon_id, true),
            "MenuPriority" => number_bytes(property, category.menu_priority, false),
            _ => property.value_bytes.clone(), // lastEditedBy und alles Unbekannte
        };

        out.bytes(&property.build_tag(value.len() as i32, bool_value));
        out.bytes(&value);
    }

    out.bytes(&category.template.trailer_bytes); // „None“-Abschluss des Structs
    out.into_vec()
}

pub fn build_sub_array(category: &CategoryTree) -> Vec<u8> {
    let mut out = BinOut::new();
    out.i32(category.subs.len() as i32);

    for sub in &category.subs {
        out.bytes(&build_sub_value(sub));
    }

    out.into_vec()
}

pub fn build_sub_value(sub: &SubTree) -> Vec<u8> {
    let mut out = BinOut::new();

    for property in &sub.template.properties {
        if property.name == "None" {
            out.bytes(&property.tag_bytes);
            continue;
        }

        let mut bool_value: Option<bool> = None;
        let value: Vec<u8> = match property.name.as_str() {
            "SubCategoryName" => spt::fstring_bytes_like(&sub.name, Some(&property.value_bytes)),
            "BlueprintNames" => build_blueprint_names(sub),
            "IsUndefined" => {
                if property.type_name() == "BoolProperty" {
                    bool_value = Some(sub.is_undefined);
                    Vec::new()
                } else {
                    vec![if sub.is_undefined { 1 } else { 0 }]
                }
            }
            "MenuPriority" => number_bytes(property, sub.menu_priority, false),
            _ => property.value_bytes.clone(),
        };

        out.bytes(&property.build_tag(value.len() as i32, bool_value));
        out.bytes(&value);
    }

    out.bytes(&sub.template.trailer_bytes); // „None“-Abschluss des Structs
    out.into_vec()
}

/// Namensliste einer Untergruppe: Anzahl + Strings. Gespeicherte Namen behalten ihre Originalbytes,
/// neue Namen schreibt das Programm so, wie Unreal sie anlegt (ASCII als UTF-8, sonst als UTF-16).
pub fn build_blueprint_names(sub: &SubTree) -> Vec<u8> {
    let mut names = BinOut::new();
    names.i32(sub.blueprints.len() as i32);

    for name in &sub.blueprints {
        let raw = sub.original_name_bytes.get(name).map(Vec::as_slice);
        names.bytes(&spt::fstring_bytes_like(name, raw));
    }

    names.into_vec()
}

/// Tag der Gruppen-Property mit neuer Wertgröße, daran der neue Wert.
fn region_with_new_value(property: &SaveProperty, value: &[u8]) -> Vec<u8> {
    let mut out = BinOut::new();
    out.bytes(&property.build_tag(value.len() as i32, None));
    out.bytes(value);
    out.into_vec()
}

// ------------------------------------------------------------ Nachprüfung

/// Prüft den neuen Leib byte-genau: Datensatzgrenzen und die Gruppen selbst.
fn verify_patched_body(context: &SaveContext, new_body: &[u8], delta: i32, wanted_tree: &[CategoryTree]) -> SbpResult<()> {
    let record = save_body_layout::verify_records(
        new_body,
        context.layout.persistent_data_start as usize,
        context.layout.persistent_data_length + delta,
        context.archive.header.save_version,
        context.record.index as i64,
        context.record.object_type,
    )?;

    if record.binary_size != context.record.binary_size + delta {
        return Err(SbpError::with(
            t(
                &format!(
                    "Nachprüfung: Datensatzgröße {0} statt {1}.",
                    record.binary_size,
                    context.record.binary_size + delta
                ),
                &format!(
                    "Verification: record size {0} instead of {1}.",
                    record.binary_size,
                    context.record.binary_size + delta
                ),
            ),
            t(
                "Das Größenfeld des veränderten Datensatzes beschreibt seine Bytes nicht richtig. Der \
                 Spielstand wurde nicht geschrieben.",
                "The size field of the changed record does not describe its bytes. The savegame was not written.",
            ),
        ));
    }

    compare_trees(&tree_from_save(&category_property(new_body, &record)?)?, wanted_tree)
}

/// Prüft die geschriebene Datei, bevor sie den Spielstand ersetzt.
fn verify_written_file(path: &str, _context: &SaveContext, wanted_tree: &[CategoryTree]) -> SbpResult<()> {
    let written = SaveArchive::load(path)?;
    let layout = SaveBodyLayout::parse(&written.body, &written.header)?;

    let record = match &layout.blueprint_subsystem {
        Some(record) => record.clone(),
        None => {
            return Err(SbpError::with(
                t(
                    "Nachprüfung der neuen Datei: BlueprintSubsystem fehlt.",
                    "Verification of the new file: BlueprintSubsystem missing.",
                ),
                t(
                    "Die neu geschriebene Datei enthält das Gruppensystem nicht. Sie wird nicht eingesetzt.",
                    "The newly written file does not contain the grouping system. It is not put in place.",
                ),
            ))
        }
    };

    let property = category_property(&written.body, &record)?;
    compare_trees(&tree_from_save(&property)?, wanted_tree)
}

/// Vergleicht den geschriebenen Baum mit dem geplanten (Gruppen und ihre Blueprints).
fn compare_trees(actual: &[CategoryTree], planned: &[CategoryTree]) -> SbpResult<()> {
    if signature(actual) != signature(planned) {
        return Err(SbpError::with(
            t(
                "Nachprüfung: die Gruppen im Spielstand entsprechen nicht dem Plan.",
                "Verification: the savegame groups do not match the plan.",
            ),
            t(
                "Nach dem Schreiben wird der Spielstand erneut gelesen und mit dem Plan verglichen. Weichen \
                 beide ab, bleibt der Spielstand unangetastet.",
                "After writing, the savegame is read again and compared with the plan. If they differ the save \
                 stays untouched.",
            ),
        ));
    }

    Ok(())
}

fn signature(tree: &[CategoryTree]) -> String {
    let mut builder = String::new();

    for category in tree {
        builder.push_str(&category.name);
        builder.push('\n');

        for sub in &category.subs {
            builder.push_str("  ");
            builder.push_str(&sub.name);
            builder.push(':');

            for name in &sub.blueprints {
                builder.push(' ');
                builder.push_str(name);
            }

            builder.push('\n');
        }
    }

    builder
}

// ------------------------------------------------------------ Werte aus den Rohbytes

fn is_flag_set(property: Option<&SaveProperty>) -> bool {
    match property {
        Some(property) => {
            if property.type_name() == "BoolProperty" {
                property.flag_value()
            } else {
                property.value_bytes.first().copied().unwrap_or(0) != 0
            }
        }
        None => false,
    }
}

/// Zahlwert einer Property (Float/Double nach Typ, sonst nach Feldgröße als Ganzzahl).
fn number_value(property: Option<&SaveProperty>) -> f64 {
    let property = match property {
        Some(property) => property,
        None => return 0.0,
    };

    let bytes = &property.value_bytes;

    if bytes.is_empty() {
        return 0.0;
    }

    if matches!(property.type_name(), "FloatProperty" | "DoubleProperty") {
        return if bytes.len() == 8 { read_f64(bytes) } else { read_f32(bytes) as f64 };
    }

    match bytes.len() {
        4 => read_i32(bytes) as f64,
        8 => read_i64(bytes) as f64,
        _ => 0.0,
    }
}

/// Zahl in die Byte-Form des Vorlagenfelds schreiben (4 oder 8 Byte, Float oder Ganzzahl).
fn number_bytes(template: &SaveProperty, value: f64, integral: bool) -> Vec<u8> {
    if integral {
        return match template.value_bytes.len() {
            4 => (value as i32).to_le_bytes().to_vec(),
            8 => (value as i64).to_le_bytes().to_vec(),
            _ => template.value_bytes.clone(),
        };
    }

    if template.type_name() == "DoubleProperty" || template.value_bytes.len() == 8 {
        return value.to_le_bytes().to_vec();
    }

    (value as f32).to_le_bytes().to_vec() // FloatProperty
}

fn read_i32(bytes: &[u8]) -> i32 {
    i32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])
}

fn read_i64(bytes: &[u8]) -> i64 {
    i64::from_le_bytes(bytes[..8].try_into().unwrap())
}

fn read_f32(bytes: &[u8]) -> f32 {
    f32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])
}

fn read_f64(bytes: &[u8]) -> f64 {
    f64::from_le_bytes(bytes[..8].try_into().unwrap())
}

fn write_i32_at(target: &mut [u8], offset: usize, value: i32) {
    target[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
}

fn hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);

    for byte in bytes {
        out.push_str(&format!("{byte:02X}"));
    }

    out
}

// ------------------------------------------------------------ Zeitangaben

/// Zeitstempel des Extrahierens (`yyyy-MM-dd HH:mm:ss`, UTC) – dieselbe Form wie die C#-Fassung.
fn utc_stamp() -> String {
    let seconds = now_seconds();
    let days = seconds.div_euclid(86_400);
    let rest = seconds.rem_euclid(86_400);
    let (year, month, day) = civil_from_days(days);

    format!(
        "{year:04}-{month:02}-{day:02} {:02}:{:02}:{:02}",
        rest / 3_600,
        (rest % 3_600) / 60,
        rest % 60
    )
}

/// Zeitstempel für Sicherungsdateien (`yyyyMMdd-HHmmss`). Die C#-Fassung nimmt die Ortzeit;
/// auf Systemen ohne Zeitzone-Abfrage (Linux) ist es die UTC-Zeit – nur der Dateiname ist davon
/// betroffen, der Inhalt des Spielstands nicht.
fn local_stamp() -> String {
    #[cfg(windows)]
    {
        #[repr(C)]
        struct SystemTime {
            w_year: u16,
            w_month: u16,
            w_day_of_week: u16,
            w_day: u16,
            w_hour: u16,
            w_minute: u16,
            w_second: u16,
            w_milliseconds: u16,
        }

        #[link(name = "kernel32")]
        extern "system" {
            fn GetLocalTime(lp_system_time: *mut SystemTime);
        }

        let mut local = SystemTime { w_year: 0, w_month: 0, w_day_of_week: 0, w_day: 0, w_hour: 0, w_minute: 0, w_second: 0, w_milliseconds: 0 };
        unsafe { GetLocalTime(&mut local) };

        format!(
            "{:04}{:02}{:02}-{:02}{:02}{:02}",
            local.w_year, local.w_month, local.w_day, local.w_hour, local.w_minute, local.w_second
        )
    }

    #[cfg(not(windows))]
    {
        utc_stamp().replace(['-', ':', ' '], "")
    }
}

fn now_seconds() -> i64 {
    match std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH) {
        Ok(since) => since.as_secs() as i64,
        Err(_) => 0,
    }
}

/// Tag-nach-Almanach aus Tagen seit 1970 (Algorithmus von Howard Hinnant).
fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let day_of_era = z - era * 146_097;
    let year_of_era = (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let year = year_of_era + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted = (5 * day_of_year + 2) / 153;

    (
        if shifted >= 10 { year + 1 } else { year },
        shifted + if shifted < 10 { 3 } else { -9 },
        day_of_year - (153 * shifted + 2) / 5 + 1,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::save_property_tree::SavePropertyStruct;

    /// Eigener Ordner unterhalb des System-Temp-Ordners, nach der Prüfung wieder entfernt.
    struct Testordner {
        path: String,
    }

    impl Testordner {
        fn neu(mark: &str) -> Self {
            let path = join_path(
                std::env::temp_dir().to_string_lossy().as_ref(),
                &format!("sbp-gruppen-{mark}"),
            );
            let _ = fs::remove_dir_all(&path);
            fs::create_dir_all(&path).expect("Testordner anlegen");
            Self { path }
        }

        fn datei(&self, relative: &str, inhalt: &str) -> String {
            let path = join_path(&self.path, relative);
            if let Some(parent) = Path::new(&path).parent() {
                fs::create_dir_all(parent).expect("Unterordner anlegen");
            }
            fs::write(&path, inhalt).expect("Testdatei schreiben");
            path
        }
    }

    impl Drop for Testordner {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.path);
        }
    }

    fn leerer_struct() -> SavePropertyStruct {
        SavePropertyStruct {
            start: 0,
            end: 0,
            properties: Vec::new(),
            trailer_bytes: Vec::new(),
        }
    }

    fn gruppe(name: &str, subs: Vec<(&str, Vec<&str>)>) -> BlueprintGroup {
        BlueprintGroup {
            name: name.to_string(),
            icon_id: 17,
            menu_priority: 0.0,
            sub_categories: subs
                .into_iter()
                .enumerate()
                .map(|(index, (sub_name, blueprints))| BlueprintSubGroup {
                    name: sub_name.to_string(),
                    menu_priority: index as f32,
                    blueprints: blueprints.into_iter().map(String::from).collect(),
                })
                .collect(),
        }
    }

    #[test]
    fn vergleichspfad_und_relativer_pfad() {
        // Rückstriche werden zu „/“, überflüssige Trennzeichen am Ende entfallen (die im Inneren bleiben).
        #[cfg(windows)]
        assert_eq!(normalize_for_compare(r"C:\A\\B\\"), "c:/a//b");
        #[cfg(not(windows))]
        assert_eq!(normalize_for_compare(r"C:\A\\B\\"), "C:/A//B");
        assert_eq!(normalize_for_compare("/"), "/");

        assert_eq!(relative_path("/wurzel", "/wurzel"), ".");
        assert_eq!(relative_path("/wurzel/", "/wurzel/Regal/Kleinteile"), "Regal/Kleinteile");
        assert_eq!(relative_path("/wurzel", r"\wurzel\Regal"), "Regal");

        // Nicht unterhalb derselben Wurzel: der Pfad bleibt, wie er da steht.
        assert_eq!(relative_path("/wurzel", "/andere/Regal"), "/andere/Regal");

        #[cfg(windows)]
        {
            assert_eq!(relative_path(r"C:\Wurzel", r"c:\wurzel\Regal"), "Regal");
            assert_eq!(normalize_for_compare(r"C:\Mixes"), "c:/mixes");
        }
    }

    #[test]
    fn dateinamen_und_pfad_der_gruppen_datei() {
        assert_eq!(FILE_NAME, "blueprint-groups.json");
        assert!(default_path("Bauplaene").ends_with(FILE_NAME));

        let ordner = Testordner::neu("pfad");
        let oben = join_path(&ordner.path, "Regal");
        let unten = join_path(&oben, "Kleinteile");
        fs::create_dir_all(&unten).expect("Unterordner anlegen");

        // resolve_group_file steigt aufwärts: erst die Datei im Ordner selbst, dann die der höheren.
        let im_ordner_selbst = join_path(&unten, FILE_NAME);
        fs::write(&im_ordner_selbst, "{}").expect("Testdatei schreiben");
        assert_eq!(resolve_group_file(&unten).unwrap(), full_path_or_self(&im_ordner_selbst));

        fs::remove_file(&im_ordner_selbst).expect("Testdatei entfernen");
        assert_eq!(default_path(&unten), join_path(&full_path_or_self(&unten), FILE_NAME));

        let einen_hoeher = join_path(&oben, FILE_NAME);
        fs::write(&einen_hoeher, "{}").expect("Testdatei schreiben");
        assert_eq!(resolve_group_file(&unten).unwrap(), full_path_or_self(&einen_hoeher));

        // Zwei Dateien auf zwei Ebenen: die näherliegende gewinnt.
        fs::write(&im_ordner_selbst, "{}").expect("Testdatei schreiben");
        assert_eq!(resolve_group_file(&unten).unwrap(), full_path_or_self(&im_ordner_selbst));
    }

    #[test]
    fn gruppen_datei_liest_und_schreibt_sich_selbst() {
        let ordner = Testordner::neu("rundlauf");
        let pfad = join_path(&ordner.path, FILE_NAME);

        let mut file = BlueprintGroupFile {
            source_save: r"C:\Spiel\sample.sav".to_string(),
            session_name: "Neue Welt".to_string(),
            map_name: "Default".to_string(),
            blueprint_count: 3,
            categories: vec![
                gruppe("Züge", vec![("Gleise", vec!["Signalglied [Mk3]"]), ("Weichen", vec![])]),
                gruppe("Neu", vec![("ohne Ordner", vec!["Rohr – Ärger"])]),
            ],
            renamed: vec![GroupNameChange { from: "Alt".to_string(), to: "Neu benannt".to_string() }],
            ..BlueprintGroupFile::default()
        };

        save_file(&mut file, &pfad).unwrap();
        let bytes = fs::read(&pfad).unwrap();

        // Byte-Hülle wie die C#-Fassung: BOM vorn, Zeilenende wie die Fassung, Umlaute unverändert.
        let umbruch = json::line_break();
        assert_eq!(&bytes[..3], &[0xEF, 0xBB, 0xBF]);
        let text = String::from_utf8(bytes[3..].to_vec()).unwrap();
        assert!(text.starts_with(&format!("{{{}", umbruch)));
        assert!(text.ends_with(&format!("{}}}", umbruch)));
        assert!(text.contains("\"Rohr – Ärger\""));
        assert!(!text.contains("\\u"));
        assert!(text.contains("  \"format\": \"sbp-updowngrade-blueprint-groups/1\","));
        // Der gezählte Stand wird beim Schreiben nachgezählt, nicht übernommen: 3 bleiben 2 Namen.
        assert!(text.contains("  \"blueprintCount\": 2,"));
        assert_eq!(file.blueprint_count, 2);
        assert_eq!(file.format, FORMAT_TAG);

        let zurueck = load_file(&pfad).unwrap();
        assert!(zurueck.is_valid_format());
        assert_eq!(zurueck.session_name, "Neue Welt");
        assert_eq!(zurueck.blueprint_names(), vec!["Signalglied [Mk3]", "Rohr – Ärger"]);
        assert_eq!(zurueck.blueprint_count_total(), 2);
        assert_eq!(zurueck.renamed.len(), 1);
        assert_eq!((zurueck.renamed[0].from.as_str(), zurueck.renamed[0].to.as_str()), ("Alt", "Neu benannt"));
        assert_eq!(zurueck.categories[0].sub_categories[1].name, "Weichen");
        assert_eq!(zurueck.categories[0].icon_id, 17);

        // Nochmal schreiben: dieselben Bytes (Handbearbeitung bleibt also erhalten, wenn sie identisch ist).
        let mut noch_einmal = zurueck.clone();
        save_file(&mut noch_einmal, &pfad).unwrap();
        assert_eq!(fs::read(&pfad).unwrap(), bytes);
    }

    #[test]
    fn fehlende_und_unbrauchbare_gruppen_datei_melden_sich() {
        let ordner = Testordner::neu("fehler");

        let error = load_file(&join_path(&ordner.path, "fehlt.json")).unwrap_err();
        assert!(error.message.contains("Gruppen-Datei fehlt"));
        assert!(error.explanation.is_some());

        ordner.datei("kaputt.json", "{ \"format\": \"sbp-updowngrade-blueprint-groups/1\",");
        let error = load_file(&join_path(&ordner.path, "kaputt.json")).unwrap_err();
        assert!(error.message.contains("kein lesbares JSON"));

        ordner.datei("fremd.json", "{ \"format\": \"andere/werkzeug\", \"categories\": [] }");
        let error = load_file(&join_path(&ordner.path, "fremd.json")).unwrap_err();
        assert!(error.message.contains("unbekanntes Format"));
        // Der erwartete Formatvermerk steht in der Erklärung (die „Ursache:“-Zeile beider Frontenden).
        let erklaerung = error.explanation.expect("Erklärung mit dem erwarteten Formatvermerk");
        assert!(erklaerung.contains(FORMAT_TAG));
        assert_eq!(error.kind, crate::error::ErrorKind::Blueprint);
    }

    #[test]
    fn einsortieren_neuer_bauplaene_nach_ordner() {
        let _halt = crate::locale::zugriff(); // Sammelgruppen- und Untergruppennamen sind zweisprachig

        let ordner = Testordner::neu("einsortieren");
        ordner.datei("Kleinteil.sbp", "x");
        ordner.datei("Regal/Kleinteil II.sbp", "x");
        ordner.datei("Regal/Tief/Kleinteil III.sbp", "x");
        ordner.datei("kein_bauplan.txt", "x");

        let mut file = BlueprintGroupFile::default();
        file.categories.push(gruppe("Züge", vec![("Gleise", vec!["Signalglied"])]));

        let meldung = file_into(&mut file, &ordner.path).unwrap();
        assert_eq!(meldung.added, 3);
        assert_eq!(meldung.from_renamed, 0);
        assert_eq!(meldung.listed, 0);

        // Die Sammelgruppe kommt dazu, die Untergruppen folgen der Ordnerstruktur.
        assert_eq!(file.categories.len(), 2);
        assert_eq!(file.categories[1].name, "Neu");
        let subs: Vec<&str> = file.categories[1].sub_categories.iter().map(|sub| sub.name.as_str()).collect();
        assert_eq!(subs, vec!["ohne Ordner", "Regal", "Regal / Tief"]);
        assert_eq!(file.categories[1].sub_categories[1].blueprints, vec!["Kleinteil II"]);

        // Nochmal: alles ist bereits bekannt, nichts wird doppelt eingetragen.
        let nochmal = file_into(&mut file, &ordner.path).unwrap();
        assert_eq!(nochmal.added, 0);
        assert_eq!(file.blueprint_count_total(), 4);
    }

    #[test]
    fn umbenannte_bauplaene_erben_ihre_gruppe() {
        let _halt = crate::locale::zugriff();

        let ordner = Testordner::neu("umbenannt");
        ordner.datei("Band Mk3 [Mk3].sbp", "x");

        // Die Regel der C#-Fassung: ein vorgemerktter Alt-Name vererbt seine Untergruppe nur,
        // wenn er selbst in der Datei nicht mehr steht. Steht er dort (so wie hier), wird der
        // neue Bauplan nach Ordner einsortiert; die Umbenennung des Eintrags erledigt
        // `try_rename_entry` (unten).
        let mut file = BlueprintGroupFile::default();
        file.categories.push(gruppe("Bänder", vec![("Hall", vec!["Band Mk3"])]));
        file.renamed.push(GroupNameChange { from: "Band Mk3".to_string(), to: "Band Mk3 [Mk3]".to_string() });

        let meldung = file_into(&mut file, &ordner.path).unwrap();
        assert_eq!(meldung.added, 1);
        assert_eq!(meldung.from_renamed, 0);
        assert_eq!(meldung.listed, 0);
        assert_eq!(file.categories[1].name, "Neu");
        assert_eq!(file.categories[1].sub_categories[0].blueprints, vec!["Band Mk3 [Mk3]"]);

        // Der Eintrag in der Datei: Gruppe und Untergruppe bleiben, der Name wechselt.
        let pfad = join_path(&ordner.path, FILE_NAME);
        let mut datei = BlueprintGroupFile::default();
        datei.categories.push(gruppe("Bänder", vec![("Hall", vec!["Band Mk3"])]));
        save_file(&mut datei, &pfad).unwrap();

        assert!(try_rename_entry(&pfad, "Band Mk3", "Band Mk3 [Mk3]", None).unwrap());
        let datei = load_file(&pfad).unwrap();
        assert_eq!(datei.categories[0].name, "Bänder");
        assert_eq!(datei.categories[0].sub_categories[0].name, "Hall");
        assert_eq!(datei.categories[0].sub_categories[0].blueprints, vec!["Band Mk3 [Mk3]"]);
        assert_eq!((datei.renamed[0].from.as_str(), datei.renamed[0].to.as_str()), ("Band Mk3", "Band Mk3 [Mk3]"));
    }

    #[test]
    fn umbenennung_in_der_datei_und_sammelgruppe() {
        let _halt = crate::locale::zugriff(); // „Neu“ und „ohne Ordner“ sind zweisprachig

        let ordner = Testordner::neu("tryrename");
        let pfad = join_path(&ordner.path, FILE_NAME);

        let mut file = BlueprintGroupFile::default();
        file.categories.push(gruppe("Bänder", vec![("Hall", vec!["Band Mk3"])]));
        save_file(&mut file, &pfad).unwrap();

        assert!(try_rename_entry(&pfad, "Band Mk3", "Band Mk3 [Mk6]", None).unwrap());
        let file = load_file(&pfad).unwrap();
        assert_eq!(file.categories[0].sub_categories[0].blueprints, vec!["Band Mk3 [Mk6]"]);
        assert_eq!(file.renamed.len(), 1);

        // Gleiche Namen ändern nichts, und ein fehlender Alt-Name wird einsortiert.
        assert!(!try_rename_entry(&pfad, "Band Mk3 [Mk6]", "Band Mk3 [Mk6]", None).unwrap());
        assert!(try_rename_entry(&pfad, "Nie dagewesen", "Frischer Bauplan", None).unwrap());
        let file = load_file(&pfad).unwrap();
        assert_eq!(file.blueprint_names(), vec!["Band Mk3 [Mk6]", "Frischer Bauplan"]);
        assert_eq!(file.categories.iter().find(|group| group.name == "Neu").unwrap().sub_categories[0].name, "ohne Ordner");

        // Ohne Gruppen-Datei passiert still nichts.
        assert!(!try_rename_entry(&join_path(&ordner.path, "fehlt.json"), "A", "B", None).unwrap());
    }

    #[test]
    fn sammelgruppe_und_anzeigeindex() {
        let _halt = crate::locale::zugriff(); // die Sammelgruppe heißt „Neu“ oder „New“

        let mut file = BlueprintGroupFile::default();
        assert_eq!(filing_group(&mut file), 0);
        assert_eq!(file.categories.len(), 1);
        assert_eq!(file.categories[0].name, "Neu");

        // Eine vorhandene Sammelgruppe wird wiedergefunden – auch in der englischen Schreibweise.
        let mut englisch = BlueprintGroupFile::default();
        englisch.categories.push(gruppe("New", vec![]));
        assert_eq!(filing_group(&mut englisch), 0);
        assert_eq!(englisch.categories.len(), 1);

        // Steht beides in der Datei, bleibt die zuerst gefundene Gruppe die Sammelgruppe.
        file.categories.push(gruppe("New", vec![]));
        assert_eq!(filing_group(&mut file), 0);
        assert_eq!(file.categories.len(), 2);

        let (gruppe_index, unter_index) = filing_sub(&mut file, "/wurzel", Some("/wurzel/Regal/Kleinteile"));
        assert_eq!(gruppe_index, 0);
        assert_eq!(file.categories[0].sub_categories[unter_index].name, "Regal / Kleinteile");

        let (ohne_gruppe, ohne_unter) = filing_sub(&mut file, "/wurzel", None);
        assert_eq!(ohne_gruppe, 0);
        assert_eq!(file.categories[0].sub_categories[ohne_unter].name, "ohne Ordner");

        // Tiefere Ordner werden mit „ / “ aneinandergesetzt.
        let (_, tief) = filing_sub(&mut file, "/wurzel", Some("/wurzel/Regal/Tief/Kleinteile"));
        assert_eq!(file.categories[0].sub_categories[tief].name, "Regal / Tief / Kleinteile");

        // Anzeige: Gruppe und Untergruppe in einem Text, gleiche Namen nur einmal.
        file.categories[0] = gruppe("Züge", vec![("Gleise", vec!["A"]), ("Züge", vec!["B"])]);
        let index = group_index(&file);
        assert_eq!(index.get("A").map(String::as_str), Some("Züge / Gleise"));
        assert_eq!(index.get("B").map(String::as_str), Some("Züge"));
        assert!(!index.contains_key("fehlt"));
    }

    #[test]
    fn flache_liste_und_kurze_meldung() {
        let ordner = Testordner::neu("liste");
        let pfad = join_path(&ordner.path, FILE_NAME);

        let mut file = BlueprintGroupFile::default();
        file.categories.push(gruppe("Züge", vec![("Gleise", vec!["A", "B"])]));
        save_file(&mut file, &pfad).unwrap();

        let rows = list_rows(&pfad).unwrap();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0], ("Züge".to_string(), "Gleise".to_string(), 17, "A".to_string()));

        assert!(list_rows(&join_path(&ordner.path, "fehlt.json")).is_err());

        let meldung = GroupSyncReport { added: 3, from_renamed: 1, listed: 150, ..GroupSyncReport::default() };
        let text = meldung.summary();
        assert!(text.contains('3'));
        assert!(text.contains("150"));
    }

    #[test]
    fn bauplannamen_byte_genau_aus_dem_spielstand() {
        // Rohe Originalbytes eines unveränderten Namens werden unverändert zurückgeschrieben:
        // negative Länge bedeutet UTF-16, die Länge schließt die abschließende 0 mit ein.
        let einheit: Vec<u16> = "Signalglied".encode_utf16().chain(std::iter::once(0)).collect();
        let mut ursprung: Vec<u8> = Vec::new();
        ursprung.extend((-(einheit.len() as i32)).to_le_bytes());
        for einheit in einheit {
            ursprung.extend(einheit.to_le_bytes());
        }

        let mut sub = SubTree {
            template: leerer_struct(),
            name: "Gleise".to_string(),
            is_undefined: false,
            menu_priority: 0.0,
            created: false,
            blueprints: vec!["Signalglied".to_string(), "Regal [Mk6]".to_string()],
            original_name_bytes: HashMap::new(),
        };
        sub.original_name_bytes.insert("Signalglied".to_string(), ursprung.clone());

        let bytes = build_blueprint_names(&sub);
        assert_eq!(&bytes[..4], &[2, 0, 0, 0]); // zwei Namen

        let mut leser = crate::io::BinIn::new(&bytes[4..]);
        let unveraendert = leser.read_fstring().unwrap();
        assert_eq!(unveraendert.raw, ursprung);
        assert!(unveraendert.utf16());
        assert_eq!(unveraendert.text, "Signalglied");

        // Ohne Originalbytes schreibt Unreal selbst: ASCII als UTF-8 mit positiver Länge.
        let neuer = leser.read_fstring().unwrap();
        assert!(!neuer.utf16());
        assert_eq!(neuer.text, "Regal [Mk6]");
        assert_eq!(neuer.payload().len(), 12); // 11 Zeichen und die 0x00
    }

    fn untergruppe(name: &str, menu_priority: f64, created: bool) -> SubTree {
        SubTree {
            template: leerer_struct(),
            name: name.to_string(),
            is_undefined: false,
            menu_priority,
            created,
            blueprints: Vec::new(),
            original_name_bytes: HashMap::new(),
        }
    }

    fn baumgruppe(name: &str, menu_priority: f64, created: bool, subs: Vec<SubTree>) -> CategoryTree {
        CategoryTree {
            template: leerer_struct(),
            name: name.to_string(),
            is_undefined: false,
            icon_id: -1.0,
            menu_priority,
            created,
            subs,
        }
    }

    fn alle_prioritaeten(tree: &[CategoryTree]) -> Vec<f64> {
        let mut werte = Vec::new();

        for category in tree {
            werte.push(category.menu_priority);

            for sub in &category.subs {
                werte.push(sub.menu_priority);
            }
        }

        werte
    }

    #[test]
    fn unbrauchbare_menu_prioritaeten_bekommen_eigene_zahlen() {
        // Der größte Float-Wert (Bytes ff ff 7f 7f) ist das Gerüst, das das Spiel nicht akzeptiert:
        // seine Untergruppen bleiben leer, die Baupläne landen in der Sammelgruppe.
        let riesenwert = f32::MAX as f64;
        let mut tree = vec![
            baumgruppe("Unbestirn", riesenwert, false, vec![untergruppe("Unbestirn", riesenwert, false)]),
            baumgruppe(
                "Zug",
                2.0,
                false,
                vec![untergruppe("Gleise", riesenwert, false), untergruppe("Bahnhof", 1.0, false), untergruppe("Weichen", riesenwert, false)],
            ),
            baumgruppe("Testgruppe 2", 0.0, true, vec![untergruppe("Testuntergruppe 2", riesenwert, true)]),
        ];

        let (gruppen, untergruppen) = nummeriere_prioritaeten(&mut tree);

        // Unbrauchbare Zahlen bekommen ihre Listenstelle, so nummeriert auch das Spiel.
        assert_eq!(tree[0].menu_priority, 0.0);
        assert_eq!(tree[0].subs[0].menu_priority, 0.0);
        assert_eq!(tree[1].subs[0].menu_priority, 0.0);
        assert_eq!(tree[1].subs[2].menu_priority, 2.0);

        // Gesunde Zahlen bleiben unangetastet.
        assert_eq!(tree[1].menu_priority, 2.0);
        assert_eq!(tree[1].subs[1].menu_priority, 1.0);

        // Neu angelegte Einträge bekommen die nächste freie Stelle: Gruppe nach der höchsten
        // vorhandenen Zahl (2.0 → 3.0), Untergruppe in ihrer Gruppe (ohne Vorrat → 0.0).
        assert_eq!(tree[2].menu_priority, 3.0);
        assert_eq!(tree[2].subs[0].menu_priority, 0.0);

        assert_eq!((gruppen, untergruppen), (2, 4));
        assert!(alle_prioritaeten(&tree).iter().all(|wert| plausible_prioritaet(*wert)));
    }

    #[test]
    fn gesunde_menu_prioritaeten_bleiben_byte_genau_erhalten() {
        let mut tree = vec![
            baumgruppe("Undefined", 0.0, false, vec![untergruppe("Unbestimmt", 0.0, false), untergruppe("Unbestimmt [Mk6]", 1.0, false)]),
            baumgruppe("Zug", 1.0, false, vec![untergruppe("Gleise", 0.0, false)]),
        ];

        let vorher = alle_prioritaeten(&tree);
        let (gruppen, untergruppen) = nummeriere_prioritaeten(&mut tree);

        assert_eq!((gruppen, untergruppen), (0, 0));
        assert_eq!(alle_prioritaeten(&tree), vorher);
    }

    #[test]
    fn einspielung_zahlt_neue_gruppen_und_fehlstellen_sinnhaft() {
        // Dasselbe Bild wie im echten Spielstand: die Sammelgruppe trägt den größten Float-Wert,
        // die neue Gruppe soll Baupläne aufnehmen können.
        let riesenwert = f32::MAX as f64;
        let mut tree = vec![baumgruppe("Unbestirn", riesenwert, false, vec![untergruppe("Unbestirn", riesenwert, false)])];
        tree[0].subs[0].blueprints.push("1x4 Gleisblock".to_string());
        tree[0].subs[0].is_undefined = true;
        tree[0].is_undefined = true;

        let file = BlueprintGroupFile {
            categories: vec![gruppe("Zug", vec![("Gleise", vec!["1x4 Gleisblock"])])],
            ..BlueprintGroupFile::default()
        };

        let changes = merge(&mut tree, &file, None, false).unwrap();

        assert_eq!(changes.new_categories, 1);
        assert_eq!(changes.new_sub_categories, 1);
        assert!(changes.priority_fixes > 0);
        assert!(changes.any_change());

        // Kein einziger Wert bleibt jenseits dessen, was das Spiel schreibt (gemessen 0.0 bis 12.0).
        for wert in alle_prioritaeten(&tree) {
            assert!(plausible_prioritaet(wert), "unbrauchbare Priorität {wert}");
        }

        assert_eq!(tree[1].subs[0].blueprints, vec!["1x4 Gleisblock".to_string()]);
        assert!(tree[0].subs[0].blueprints.is_empty());
    }

    #[test]
    fn zeitangabe_und_tagskalender() {
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(civil_from_days(-1), (1969, 12, 31));
        assert_eq!(civil_from_days(11_017), (2000, 3, 1));
        assert_eq!(civil_from_days(19_782), (2024, 2, 29));
        assert_eq!(civil_from_days(-365), (1969, 1, 1));

        let stempel = utc_stamp();
        assert_eq!(stempel.len(), 19);
        assert_eq!(&stempel[4..5], "-");
        assert_eq!(&stempel[7..8], "-");
        assert_eq!(&stempel[10..11], " "); // Datum und Zeit sind durch ein Leerzeichen getrennt
        assert_eq!(&stempel[13..14], ":");
        assert_eq!(&stempel[16..17], ":");
        assert!(stempel[..4].chars().all(|zeichen| zeichen.is_ascii_digit()));

        // Der Sicherungsname: dieselbe Zeit, ohne Trennzeichen.
        let name = local_stamp();
        assert_eq!(name.len(), 15);
        assert_eq!(&name[8..9], "-");
        assert!(name.chars().all(|zeichen| zeichen.is_ascii_digit() || zeichen == '-'));
    }
}

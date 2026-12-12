//! Beschriftungen der Oberfläche – dieselben Werte wie `Strings.de.xaml` und `Strings.en.xaml`
//! der C#-Fassung. Die deutsche Fassung steht zuerst, die englische danach; `locale::t` im Kern
//! entscheidet, welche davon gezeigt wird – exakt wie der Wortschatz-Austausch über den Flaggenknopf.
//!
//! Alles, was der Nutzer liest, liegt hier: Knöpfe, Schalter, Spaltentitel, Hinweistexte und die
//! Meldungstexte, die in der C#-Fassung im Code-behind stehen (`MainWindow.xaml.cs`,
//! `MainWindow.Table.cs`, `MainWindow.Groups.cs`, `BlueprintRow.cs`).

/// Ein Beschriftungspaar: Deutsch zuerst, dann Englisch.
macro_rules! text {
    ($($name:ident => ($de:literal, $en:literal);)*) => {
        $(
            #[allow(non_snake_case)]
            pub fn $name() -> String { sbpupdowngrade_core::locale::t($de, $en) }
        )*

        // Dieselben Paare als Tabelle, damit `cargo test` jede einzelne Beschriftung nachsehen
        // kann (deutsche und englische Fassung müssen dieselben Platzhalter tragen).
        #[cfg(test)]
        pub const TEXTS: &[TextPair] = &[$(
            TextPair {
                name: stringify!($name),
                german: $de,
                english: $en,
                text: $name,
            },
        )*];
    };
}

/// Ein Beschriftungspaar aus der `text!`-Liste: Name, beide Fassungen und die Funktion, die je
/// nach Sprache eine davon liefert. Gibt es nur, weil `cargo test` die Liste prüft.
#[cfg(test)]
pub struct TextPair {
    pub name: &'static str,
    pub german: &'static str,
    pub english: &'static str,
    pub text: fn() -> String,
}

text! {
    // ------------------------------------------------------------------ Kopf
    window_title => ("SbpUpDowngrade – Förderbänder, Aufzüge und Rohre in Blueprints umstellen",
                     "SbpUpDowngrade – change conveyor belts, lifts and pipelines in blueprints");
    head_hint => ("Mark-Stufen von Förderbändern, Förderaufzügen und Rohrleitungen in .sbp-Dateien ändern – ohne die Blueprints neu zu bauen.",
                  "Change the mark levels of conveyor belts, lifts and pipelines in .sbp files – without rebuilding the blueprints.");
    lang_hint => ("Sprache umschalten", "Switch language");

    // ------------------------------------------------------- Ziel und Optionen
    open_folder => ("Ordner öffnen", "Open folder");
    save_log => ("Protokoll speichern", "Save log");
    target_label => ("Blueprints", "Blueprints");
    pick_folder => ("Ordner …", "Folder ...");
    pick_file => ("Datei …", "File ...");
    scan => ("Einlesen", "Scan");
    direction_label => ("Richtung", "Direction");
    direction_up => ("höher (+)", "up (+)");
    direction_down => ("tiefer (−)", "down (-)");
    stages_label => ("Stufen", "Levels");
    opt_cost => ("Kosten anpassen", "Adjust costs");
    opt_pipes => ("Rohre und Pumpen umstellen", "Convert pipes and pumps");
    opt_dry_run => ("Testlauf (nichts schreiben)", "Dry run (write nothing)");
    opt_in_place => ("Originale überschreiben (.bak)", "Overwrite originals (.bak)");
    opt_recursive => ("Unterordner einbeziehen", "Include subfolders");
    opt_overwrite => ("Ergebnisse überschreiben", "Overwrite results");
    opt_validate => ("Objekte gegenlesen", "Re-read every object");
    opt_groups => ("Gruppen aktualisieren", "Update group file");
    opt_groups_tooltip => ("Umgewandelte Blueprints in der Gruppen-Datei des Ordners in dieselbe Gruppe umbenennen",
                           "Rename converted blueprints inside the folder group file so they stay in the same group");

    // ----------------------------------------------------------------- Gruppen
    group_label => ("Gruppen", "Groups");
    save_path_tooltip => ("Spielstand für die Gruppierung (leer lässt den neuesten Spielstand suchen)",
                          "Savegame for the grouping (leave it empty to use the newest savegame)");
    groups_extract => ("Gruppen holen", "Read groups from save");
    groups_extract_tooltip => ("Gruppierung des Spielstands in blueprint-groups.json im Blueprint-Ordner schreiben",
                               "Write the savegame grouping into blueprint-groups.json inside the blueprint folder");
    groups_apply => ("Gruppen einsetzen", "Write groups to save");
    groups_apply_tooltip => ("blueprint-groups.json in den Spielstand zurückschreiben (Spielstand wird als .bak gesichert)",
                             "Write blueprint-groups.json back into the savegame (the savegame is kept as .bak)");

    run => ("Verarbeiten", "Process");
    cancel => ("Abbrechen", "Cancel");

    // ---------------------------------------------------------------- Spalten
    col_select => ("Auswahl", "Selected");
    col_select_tooltip => ("Alle sichtbaren Dateien auswählen – noch einmal klicken wählt alle ab; ausgeblendete Zeilen bleiben in ihrem Status",
                           "Select all visible files – click again to deselect all; rows hidden by a filter keep their state");
    row_select_tooltip => ("Diese Datei beim Verarbeiten mitnehmen", "Include this file when processing");
    col_file => ("Datei", "File");
    col_group => ("Gruppe", "Group");
    col_belts => ("Bänder nach Mark", "Belts by mark");
    col_lifts => ("Aufzüge", "Lifts");
    col_pipes => ("Rohre", "Pipes");
    col_pumps => ("Pumpen", "Pumps");
    col_objects => ("Objekte", "Objects");
    col_size => ("Größe", "Size");
    col_action => ("Aktion", "Action");
    col_status => ("Status", "Status");
    col_warnings => ("Warnungen", "Warnings");

    // ----------------------------------------------------------------- Filter
    filter_hint => ("Filter in den Spaltentiteln · Spaltenbreiten lassen sich ziehen",
                    "Filter fields sit in the column headers · drag the header edges to change widths");
    filter_text_hint => ("Text, der in dieser Spalte vorkommt", "Text that must appear in this column");
    filter_numeric_hint => ("Zahl (genauer Wert) oder Vergleich: >10 · <=5 · !=0 · Größe mit Einheit: >48KB",
                            "A number (exact value) or a comparison: >10 · <=5 · !=0 · sizes take units: >48KB");
    clear_filters => ("Filter löschen", "Clear filters");
    reset_widths => ("Breiten zurücksetzen", "Reset widths");
    reset_widths_tooltip => ("Spaltenbreiten auf die Standardbreite des Programms stellen",
                             "Put every column back to the width the program starts with");
    filters_cleared => ("Filter gelöscht", "Filters cleared");
    widths_reset => ("Spaltenbreiten auf Standard", "Column widths reset");
    rows_visible => ("{visible} von {total} Zeilen sichtbar", "{visible} of {total} rows visible");

    // ------------------------------------------------------------- Unten im Fenster
    warnings_panel => ("Warnungen", "Warnings");
    log_panel => ("Protokoll", "Log");
    ready => ("bereit", "ready");

    // ---------------------------------------------------- Meldungen beim Einlesen
    startup_line_one => ("SbpUpDowngrade – Blueprint-Werkzeug", "SbpUpDowngrade – blueprint tool");
    startup_line_two => ("Ordner oder .sbp-Datei oben angeben, dann „Einlesen“.",
                         "Enter a folder or a .sbp file above, then choose \"Scan\".");
    startup_line_three => ("Spalten lassen sich filtern und in der Breite ziehen; jede Spalte hat ihr eigenes Filterfeld.",
                           "Columns can be filtered and dragged wider or narrower; every column has its own filter field.");
    target_missing => ("Ziel angeben.", "Enter a target.");
    scanning => ("einlesen …", "reading …");
    read_progress => ("{done} Blueprints gelesen …", "read {done} blueprints …");
    read_done => ("{count} Blueprints gelesen aus {target}", "{count} blueprints read from {target}");
    read_failed => ("Fehler beim Einlesen.", "Reading failed.");
    failed => ("Fehler", "Failed");
    cause => ("Ursache", "Cause");

    // ------------------------------------------------------- Meldungen beim Fahren
    scan_first => ("Zuerst einlesen.", "Scan first.");
    nothing_selected_log => ("Keine Dateien ausgewählt: mindestens eine Zeile in der Tabelle ankreuzen.",
                             "No files selected: tick at least one row in the table.");
    nothing_selected => ("Nichts ausgewählt.", "Nothing selected.");
    run_start => ("Start: {delta} Stufen, {selected} von {total} Blueprints{dry}",
                  "Start: {delta} levels, {selected} of {total} blueprints{dry}");
    dry_run_suffix => (" (Testlauf)", " (dry run)");
    unselected_log => ("{count} Blueprints sind abgewählt und bleiben unberührt: {names}",
                       "{count} blueprints are deselected and stay untouched: {names}");
    more_names => (" … und {count} weitere", " … and {count} more");
    processing => ("verarbeite …", "processing …");
    run_progress => ("{done}/{total} bearbeitet", "{done}/{total} processed");
    run_done => ("{written} geschrieben, {skipped} übersprungen, {failed} Fehler",
                 "{written} written, {skipped} skipped, {failed} failed");
    cancelled => ("abgebrochen", "cancelled");
    files_selected => ("{selected} von {total} Dateien ausgewählt", "{selected} of {total} files selected");
    files_selected_visible => ("{selected} von {total} Dateien ausgewählt ({visible} sichtbar)",
                               "{selected} of {total} files selected ({visible} visible)");

    summary_line => ("{blueprints} Blueprints · {belts} Bänder · {lifts} Aufzüge · {pipes} Rohre · {pumps} Pumpen · {changeable} veränderbar",
                     "{blueprints} blueprints · {belts} belts · {lifts} lifts · {pipes} pipes · {pumps} pumps · {changeable} changeable");
    summary_broken => (" · nicht lesbar", " · unreadable");
    summary_unselected => (" · {count} abgewählt", " · {count} deselected");
    more_warnings => ("… und {count} weitere Warnungen", "… and {count} more warnings");

    // --------------------------------------------------------------- Dateiauswahl
    pick_folder_title => ("Ordner mit Blueprints wählen", "Choose the folder with blueprints");
    pick_file_title => ("Blueprint wählen", "Choose a blueprint");
    save_log_title => ("Protokoll speichern", "Save the log");
    log_file_name => ("SbpUpDowngrade-protokoll.txt", "SbpUpDowngrade-log.txt");
    log_written => ("Protokoll geschrieben: {path}", "Log written: {path}");
    folder_open_failed => ("Ordner ließ sich nicht öffnen: {error}", "Could not open the folder: {error}");

    // ------------------------------------------------------------------- Sprache
    language_changed => ("Sprache: {name} – neue Meldungen erscheinen in dieser Sprache.",
                         "Language: {name} – new messages appear in this language.");

    // ------------------------------------------------------------------ Zeilentexte
    dash => ("–", "–");
    no_data => ("keine Kenndaten", "no data");
    status_read => ("gelesen", "read");
    status_failed => ("Fehler", "failed");
    status_skipped => ("übersprungen", "skipped");
    status_written => ("geschrieben", "written");
    status_dry_run => ("Testlauf", "dry run");
    status_unchanged => ("ohne Änderungen", "nothing to change");

    // ------------------------------------------------------------------ Gruppierung
    groups_folder_missing => ("Zuerst einen Blueprint-Ordner angeben.", "Enter a blueprint folder first.");
    groups_reading => ("Gruppen holen …", "reading groups …");
    groups_applying => ("Gruppen einsetzen …", "applying groups …");
    groups_failed => ("Fehler bei der Gruppierung.", "Grouping failed.");
    groups_file_missing => ("Gruppen-Datei fehlt: {path}", "Group file missing: {path}");
    groups_file_missing_cause => ("Erst „Gruppen holen“ nutzen: damit landet die Gruppierung des Spielstands in diesem Ordner.",
                                  "Use \"Read groups from save\" first: that writes the savegame grouping into this folder.");
    savegame_line => ("Spielstand: {path}", "Savegame: {path}");
    savegame_session => ("Spielstand: {name}  (Sitzung {session})", "Savegame: {name}  (session {session})");
    groups_counts => ("Gruppen {groups}  Blueprints {blueprints}  → {path}", "Groups {groups}  blueprints {blueprints}  → {path}");
    groups_new_note => ("   neu einsortierte Baupläne stehen in der Gruppe „Neu“ – vor dem Einspielen nach Wunsch umsortieren",
                        "   newly filed blueprints sit in the group \"New\" - reorder them before applying");
    groups_already_match => ("Gruppen bereits passend – Spielstand nicht verändert.",
                             "Groups already match - savegame left unchanged.");
    groups_skipped_names => ("   ohne Bauplan-Datei im Ordner übergangen: {names}",
                             "   skipped for want of a blueprint file in the folder: {names}");
    groups_body_delta => ("   Leib {delta} Bytes", "   body {delta} bytes");
    groups_written => ("geschrieben: {path}", "written: {path}");
    groups_written_backup => ("geschrieben: {path}  (Sicherung: {backup})", "written: {path}  (backup: {backup})");
    groups_hint_missing => ("keine Gruppen-Datei – erst „Gruppen holen“ nutzen",
                            "no group file - use \"Read groups from save\" first");
    groups_hint_counts => ("Gruppen {groups}  Blueprints {blueprints}", "groups {groups}  blueprints {blueprints}");
    confirm_groups_title => ("Gruppierung einspielen", "Apply grouping");
    confirm_groups_body => ("Gruppierung in den Spielstand schreiben?\n\nBlueprint-Ordner: {directory}\nSpielstand: {save}\n\nDer Spielstand wird vorher unverändert geprüft und dann als .bak gesichert.",
                            "Write the grouping into the savegame?\n\nBlueprint folder: {directory}\nSavegame: {save}\n\nThe savegame is verified unchanged first and then kept as a .bak backup.");
    newest_savegame => ("neuester Spielstand", "newest savegame");
    confirm_yes => ("Ja", "Yes");
    confirm_no => ("Nein", "No");
}


// ------------------------------------------------------------ Prüfen (nur bei `cargo test`)
/// Die Sprache liegt prozessweit. Jede Prüfung, die Beschriftungen vergleicht, nimmt dieses
/// Schloss - sonst liest eine Prüfung in einem anderen Modul gerade die englische Fassung.
#[cfg(test)]
pub static SPRACHSCHLOSS: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Gesperrter Prüfraum. Das Schloss selbst wird nie gelesen – es wird nur so lange gehalten, bis
/// die Prüfung fertig ist und `Drop` es freigibt.
#[cfg(test)]
#[allow(dead_code)]
pub struct Sprachsperre(pub std::sync::MutexGuard<'static, ()>);

#[cfg(test)]
impl Drop for Sprachsperre {
    fn drop(&mut self) {
        sbpupdowngrade_core::locale::set_english(false);
    }
}

/// Prüfraum betreten: sperrt und stellt Deutsch ein.
#[cfg(test)]
pub fn sprachzugang() -> Sprachsperre {
    let halt = SPRACHSCHLOSS.lock().unwrap_or_else(|vergiftet| vergiftet.into_inner());
    sbpupdowngrade_core::locale::set_english(false);
    Sprachsperre(halt)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Die `{platzhalter}` eines Textes, sortiert.
    fn platzhalter(text: &str) -> Vec<String> {
        let mut funde = Vec::new();
        let mut rest = text;

        while let Some(start) = rest.find('{') {
            match rest[start..].find('}') {
                Some(end) => {
                    funde.push(rest[start + 1..start + end].to_string());
                    rest = &rest[start + end + 1..];
                }
                None => rest = &rest[start + 1..],
            }
        }

        funde.sort();
        funde
    }

    #[test]
    fn beschriftungspaare_sind_vollzaehlig_und_eindeutig() {
        assert!(TEXTS.len() > 90, "nur {} Beschriftungspaare", TEXTS.len());

        let mut namen: Vec<&str> = TEXTS.iter().map(|paar| paar.name).collect();
        namen.sort();
        namen.dedup();

        assert_eq!(namen.len(), TEXTS.len(), "Beschriftungsnamen kommen doppelt vor");
    }

    #[test]
    fn jede_beschriftung_liefert_in_beiden_sprachen_text() {
        let _sprache = sprachzugang();

        for paar in TEXTS {
            sbpupdowngrade_core::locale::set_english(false);
            assert!(!(paar.text)().trim().is_empty(), "{}: deutsche Fassung ist leer", paar.name);

            sbpupdowngrade_core::locale::set_english(true);
            assert!(!(paar.text)().trim().is_empty(), "{}: englische Fassung ist leer", paar.name);
        }
    }

    #[test]
    fn beide_fassungen_tragen_dieselben_platzhalter() {
        for paar in TEXTS {
            assert_eq!(
                platzhalter(paar.german),
                platzhalter(paar.english),
                "{}: Platzhalter der beiden Fassungen stimmen nicht überein",
                paar.name
            );
        }
    }

    #[test]
    fn beide_fassungen_sind_gepflegt() {
        for paar in TEXTS {
            assert!(!paar.german.trim().is_empty(), "{}: deutsche Fassung fehlt", paar.name);
            assert!(!paar.english.trim().is_empty(), "{}: englische Fassung fehlt", paar.name);
        }
    }

    #[test]
    fn sprachumschaltung_vertauscht_alle_beschriftungen() {
        let _sprache = sprachzugang();

        let mut vertauscht = 0;

        for paar in TEXTS {
            sbpupdowngrade_core::locale::set_english(false);
            assert_eq!((paar.text)(), paar.german, "{}: deutsch", paar.name);

            sbpupdowngrade_core::locale::set_english(true);
            assert_eq!((paar.text)(), paar.english, "{}: englisch", paar.name);

            if paar.german != paar.english {
                vertauscht += 1;
            }
        }

        // Ein Strich und wenige andere Zeichen sind in beiden Sprachen gleich; der Rest muss
        // tatsächlich zweisprachig gepflegt sein.
        assert!(
            vertauscht > 80,
            "nur {} von {} Beschriftungen sind zweisprachig",
            vertauscht,
            TEXTS.len()
        );
    }

    #[test]
    fn beschriftungen_ohne_haengendes_leerzeichen() {
        // Ein Leerzeichen am Anfang ist Absicht: eingerückte Protokollzeilen und Endstücke wie
        // „ (Testlauf)“. Am Ende darf dagegen nichts stehen – dort schließt Text oder Platzhalter.
        for paar in TEXTS {
            assert_eq!(paar.german, paar.german.trim_end(), "{}: deutsche Fassung endet mit Leerzeichen", paar.name);
            assert_eq!(paar.english, paar.english.trim_end(), "{}: englische Fassung endet mit Leerzeichen", paar.name);
        }
    }
}

//! Prüfungen am versionierten Test-Bauplan `test/4x Mixer Mk6.sbp` (49 618 Bytes).
//!
//! Alle Zahlen hier sind nachgemessen: sie stammen aus `sbpupdowngrade info … --validate` und
//! einem Durchlauf mit `sbpupdowngrade … -1` (Protokoll in `docs/testing.md`). Sie sind die
//! Klammer um das Format – ändert sich eine Zahl, hat sich das Format oder die Bearbeitung geändert.

use std::fs;
use std::path::Path;

use sbpupdowngrade_core::batch::{self, BatchOptions};
use sbpupdowngrade_core::blueprint::Blueprint;
use sbpupdowngrade_core::edit_pipeline::{self, EditOptions};
use sbpupdowngrade_core::inspector;

/// Der Test-Bauplan liegt im Unterordner `test`, zwei Ebenen über dem Kern-Kasten.
fn test_bauplan() -> String {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let root = manifest.parent().and_then(Path::parent).expect("Projektordner");
    Path::join(root, "test/4x Mixer Mk6.sbp").to_string_lossy().to_string()
}

/// Eigener Arbeitsordner, nach der Prüfung wieder fort.
fn arbeitsordner(mark: &str) -> String {
    let path = Path::new(&std::env::temp_dir())
        .join(format!("sbp-bauplan-{mark}"))
        .to_string_lossy()
        .to_string();
    let _ = fs::remove_dir_all(&path);
    fs::create_dir_all(&path).expect("Arbeitsordner anlegen");
    path
}

struct Aufraeumen(String);

impl Drop for Aufraeumen {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn vermisst_den_test_bauplan_wie_nachgemessen() {
    let pfad = test_bauplan();
    let bauplan = Blueprint::load(&pfad).expect("Test-Bauplan lesen");
    let masse = inspector::summarize(&bauplan);

    assert_eq!(masse.object_count, 803);
    assert_eq!(masse.actor_count, 355);
    assert_eq!(masse.component_count, 448);
    assert_eq!(masse.body_bytes, 764_919);
    assert_eq!(masse.chunk_count, 6);
    assert_eq!(masse.object_headers_size, 197_910);
    assert_eq!(masse.recipe_count, 26);

    assert_eq!(masse.belt_count(), 19);
    assert_eq!(masse.lift_count(), 11);
    assert_eq!(masse.pipe_count(), 76);
    assert_eq!(masse.pump_count(), 2);
    assert_eq!(masse.max_mk(), 6);

    assert_eq!(masse.belts_by_mark.get(&5).copied(), Some(2));
    assert_eq!(masse.belts_by_mark.get(&6).copied(), Some(17));
    assert_eq!(masse.lifts_by_mark.get(&6).copied(), Some(11));
    assert_eq!(masse.pipes_by_mark.get(&2).copied(), Some(76));
    assert_eq!(masse.pumps_by_mark.get(&2).copied(), Some(2));

    // Die Klassenliste enthält die Bänder und Rohre in den Namen des Spiels.
    assert_eq!(masse.class_census.get("Build_ConveyorBeltMk6").copied(), Some(17));
    assert_eq!(masse.class_census.get("Build_PipelineMK2").copied(), Some(71));
    assert_eq!(masse.class_census.get("Build_PipelineMK2_NoIndicator").copied(), Some(5));
    assert_eq!(masse.class_census.get("Build_PipelinePumpMK2").copied(), Some(2));

    // Jeder Objekt-Blob liest byte-genau gegen.
    let (clean, problems) = bauplan.validate_bodies();
    assert_eq!(clean, 803);
    assert!(problems.is_empty(), "{problems:?}");
}

#[test]
fn unbearbeiteter_bauplan_behalt_kopf_und_leib() {
    let pfad = test_bauplan();
    let original = fs::read(&pfad).expect("Test-Bauplan lesen");
    let bauplan = Blueprint::load(&pfad).expect("Test-Bauplan lesen");
    let zuruck = bauplan.build_file();

    // Der Dateikopf wird unverändert fortgeschrieben (4 644 Bytes, docs/blueprint-format.md §2).
    assert_eq!(&zuruck[..4_644], &original[..4_644]);
    assert_eq!(zuruck.len(), 47_523);

    // Die Chunks komprimiert Rust dichter als das Spiel sie geschrieben hat (Compression::best()):
    // die Byte-Hülle ist deshalb kleiner als die Vorlage - verglichen wird der entpackte Leib,
    // so wie es die Rundlauf- und Paritätsprüfungen tun (docs/blueprint-format.md §7.1).
    assert!(zuruck.len() < original.len());

    let ordner = arbeitsordner("ruckbau");
    let _aufraeumen = Aufraeumen(ordner.clone());
    let neu = Path::new(&ordner).join("ruckbau.sbp").to_string_lossy().to_string();
    fs::write(&neu, &zuruck).expect("Ruckbau schreiben");

    let erneut = Blueprint::load(&neu).expect("Ruckbau lesen");
    assert_eq!(erneut.body, bauplan.body);
    assert_eq!(erneut.body_full_size, bauplan.body_full_size);
    assert_eq!(erneut.object_headers_size, bauplan.object_headers_size);
    assert_eq!(erneut.all_objects_size, bauplan.all_objects_size);
    assert_eq!(erneut.chunk_count, bauplan.chunk_count);
    assert_eq!(erneut.objects.len(), bauplan.objects.len());

    // Eine von Rust geschriebene Datei schreibt sich byte-genau zurück (Rundlauf in Rust selbst).
    assert_eq!(erneut.build_file(), zuruck);

    // Die Vorlage im Projektordner ist unangetastet.
    assert_eq!(fs::read(&pfad).expect("Test-Bauplan lesen"), original);
}

#[test]
fn zielstufe_bleiibt_in_den_grenzen() {
    let bauplan = Blueprint::load(&test_bauplan()).expect("Test-Bauplan lesen");
    let masse = inspector::summarize(&bauplan);

    assert_eq!(masse.clamp_target(2), 6);
    assert_eq!(masse.clamp_target(0), 6);
    assert_eq!(masse.clamp_target(-1), 5);
    assert_eq!(masse.clamp_target(-5), 1);
    assert_eq!(masse.clamp_target(-50), 1);

    // Ohne Bänder und Aufzüge gilt die Rohrgrenze Mk2.
    let leere_masse = inspector::BlueprintSummary {
        pipes_by_mark: vec![(2, 4)].into_iter().collect(),
        ..Default::default()
    };
    assert_eq!(leere_masse.max_mk(), 2);
    assert_eq!(leere_masse.clamp_target(9), 2);
    assert_eq!(leere_masse.clamp_target(-9), 1);
    // Eine ganz leere Liste hat keine eigene Stufe: max_mk ist 0, die Obergrenze bleibt Mk2.
    assert_eq!(inspector::BlueprintSummary::default().max_mk(), 0);
    assert_eq!(inspector::BlueprintSummary::default().clamp_target(3), 2);
    assert_eq!(inspector::BlueprintSummary::default().clamp_target(-3), 1);
}

#[test]
fn herabsetzen_ohne_schreiben_planet_den_umbau() {
    let pfad = test_bauplan();
    let options = EditOptions {
        delta: -1,
        dry_run: true,
        update_group_file: false,
        ..EditOptions::default()
    };

    let ergebnis = edit_pipeline::preview(&pfad, &options).expect("Plan aufstellen");
    let plan = ergebnis.plan.as_ref().expect("Plan mitgebracht");

    // `max_mk` im Plan ist die höchste *Ziel*stufe (6 - 1 = 5): sie ergibt den Namenszusatz der
    // Ausgabedatei, nicht die höchste Stufe der Vorlage.
    assert_eq!(plan.max_mk, 5);
    assert_eq!(plan.delta, -1);
    assert!(!plan.keep_cost);
    assert!(plan.convert_pipes);

    // Nachgemessen: 411 Token getauscht, kein Token unverändert, 26 Rezepte mit 6 geänderten Einträgen.
    assert_eq!(ergebnis.swapped_tokens, 411);
    assert_eq!(ergebnis.kept_tokens, 0);
    assert_eq!(plan.token_hits.get("Belt Mk6 -> Mk5").copied(), Some(234));
    assert_eq!(plan.token_hits.get("Belt Mk5 -> Mk4").copied(), Some(28));
    assert_eq!(plan.token_hits.get("Lift Mk6 -> Mk5").copied(), Some(149));
    assert_eq!(ergebnis.recipes.total, 26);
    assert_eq!(ergebnis.recipes.changed, 6);

    // Drei Warnungen: zwei zu kleine Kostenposten, ein neuer Posten für die Rohrpumpen.
    assert_eq!(ergebnis.warnings().len(), 3);

    // Bänder, Aufzüge, Rohre und Pumpen rutschen jeweils eine Stufe.
    let ziele: Vec<(i32, i32)> = plan.measurements.iter().map(|m| (m.mk, m.target_mk)).collect();
    assert!(ziele.iter().all(|(mk, ziel)| *ziel == mk - 1));
    assert!(ziele.iter().any(|(mk, ziel)| (*mk, *ziel) == (6, 5)));
    assert!(ziele.iter().any(|(mk, ziel)| (*mk, *ziel) == (5, 4)));

    let rohrziele: Vec<(i32, i32)> = plan.pipe_changes.iter().map(|c| (c.from, c.to)).collect();
    assert_eq!(rohrziele, vec![(2, 1), (2, 1), (2, 1)]);

    // Der gemerkte Ausgabename folgt der höchsten Stufe nach dem Umbau.
    assert!(ergebnis.output_path.ends_with("4x Mixer Mk6 [Mk5].sbp"));
    assert!(!ergebnis.wrote);
    assert_eq!(ergebnis.written_bytes, 0);
}

#[test]
fn herabsetzen_und_nachkontrollieren() {
    let pfad = test_bauplan();
    let vorher = fs::read(&pfad).expect("Test-Bauplan lesen");
    let ordner = arbeitsordner("umbau");
    let _aufraeumen = Aufraeumen(ordner.clone());
    let ziel = Path::new(&ordner).join("Mk5.sbp").to_string_lossy().to_string();

    let options = EditOptions {
        delta: -1,
        validate: true,
        output_path: Some(ziel.clone()),
        update_group_file: false,
        ..EditOptions::default()
    };

    let ergebnis = edit_pipeline::run(&pfad, &options).expect("Umbau durchlaufen");

    assert!(ergebnis.wrote);
    assert!(!ergebnis.skipped);
    assert_eq!(ergebnis.written_bytes, 47_213);
    assert!(ergebnis.config_copied);
    assert!(!ergebnis.group_renamed);

    // Nachkontrolle (nachgemessen): dieselben Objektzahlen, der Objektkopf 1 896 Bytes kleiner.
    assert_eq!(ergebnis.validation_clean, 803);
    assert_eq!(ergebnis.validation_total, 803);
    assert!(ergebnis.validation_problems.is_empty());

    let nachher = ergebnis.after.expect("Nachkontrolle mitgebracht");
    assert_eq!(nachher.object_count, 803);
    assert_eq!(nachher.actor_count, 355);
    assert_eq!(nachher.component_count, 448);
    assert_eq!(nachher.belt_count(), 19);
    assert_eq!(nachher.lift_count(), 11);
    assert_eq!(nachher.pipe_count(), 76);
    assert_eq!(nachher.pump_count(), 2);
    assert_eq!(nachher.object_headers_size, 196_014);
    assert_eq!(nachher.max_mk(), 5);

    // Die geschriebene Datei ist ein lesbbarer Bauplan mit denselben Kenzzahlen.
    let geschrieben = fs::read(&ziel).expect("Ausgabedatei lesen");
    assert_eq!(geschrieben.len(), 47_213);
    let neu = Blueprint::load(&ziel).expect("Ausgabedatei lesen");
    let neue_masse = inspector::summarize(&neu);
    assert_eq!(neue_masse.object_count, nachher.object_count);
    assert_eq!(neue_masse.body_bytes, nachher.body_bytes);
    assert_eq!(neue_masse.object_headers_size, nachher.object_headers_size);
    assert_eq!(neue_masse.max_mk(), 5);
    assert_eq!(neue_masse.clamp_target(1), 6);

    // Und die geschriebene Datei schreibt sich selbst byte-genau zurück.
    assert_eq!(neu.build_file(), geschrieben);

    // Die Ausgangsdatei ist unangetastet.
    assert_eq!(fs::read(&pfad).expect("Test-Bauplan lesen"), vorher);
}

#[test]
fn stapel_laest_die_blobprobe_stillschweigend() {
    // Nachgemessen: ein Ordner mit dem Test-Bauplan, Delta -1, 803 Objekt-Blobs.
    let ordner = arbeitsordner("stapel-still");
    let _aufraeumen = Aufraeumen(ordner.clone());
    fs::copy(test_bauplan(), Path::new(&ordner).join("4x Mixer Mk6.sbp")).expect("Test-Bauplan hineinkopieren");

    let optionen = BatchOptions {
        delta: -1,
        validate: true,
        validate_report: false,
        update_group_file: false,
        ..BatchOptions::default()
    };

    let bericht = batch::run(batch::scan(&ordner, &optionen).expect("Ordner einlesen"), &optionen);

    // Die Gegenprobe ist gelaufen …
    assert_eq!(bericht.written, 1);
    let ergebnis = bericht.items[0].result.as_ref().expect("Ergebnis je Datei");
    assert_eq!(ergebnis.validation_total, 803);
    assert_eq!(ergebnis.validation_clean, 803);
    assert!(ergebnis.validation_problems.is_empty(), "{:?}", ergebnis.validation_problems);

    // … aber ohne `validate_report` steht sie nicht im Bericht (Zeilengleich mit der C#-Fassung).
    let text = bericht.text();
    assert!(!text.contains("803/803"), "Bericht ohne Meldung erwartet: {text}");
    assert_eq!(bericht.items.len(), 1);

    // Mit `validate_report` (Kommandozeile `--validate`) kommt die Meldung dazu.
    let meld_ordner = arbeitsordner("stapel-meldung");
    let _aufraeumen = Aufraeumen(meld_ordner.clone());
    fs::copy(test_bauplan(), Path::new(&meld_ordner).join("4x Mixer Mk6.sbp")).expect("Test-Bauplan hineinkopieren");

    let meld_optionen = BatchOptions {
        validate_report: true,
        ..optionen
    };
    let meld_bericht =
        batch::run(batch::scan(&meld_ordner, &meld_optionen).expect("Ordner einlesen"), &meld_optionen);

    assert!(meld_bericht.text().contains("803/803"), "Bericht mit Meldung: {}", meld_bericht.text());
}

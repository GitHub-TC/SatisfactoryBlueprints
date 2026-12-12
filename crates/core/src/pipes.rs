use std::collections::{BTreeMap, HashMap};

use crate::error::{SbpError, SbpResult};
use crate::locale::t;

/// Eine Rohr- bzw. Pumpenfamilie: die Namen, die das Spiel für Mark 1 und Mark 2 verwendet
/// (Ordner im Content-Baum, Klasse vor und nach dem Punkt, Rezept). Die Klassenbezeichnung
/// nach dem Punkt ist die Instanzform – bei der Mk2-Pumpe schreibt das Spiel dort bewusst
/// eine andere Schreibweise als vor dem Punkt (Build_PipelinePumpMK2 / Build_PipelinePumpMk2_C).
#[derive(Clone, Debug)]
pub struct PipeFamily {
    pub key: &'static str,
    /// Deutsche Bezeichnung.
    pub label: &'static str,
    /// Englische Bezeichnung derselben Familie.
    pub label_english: &'static str,
    pub folder_mk1: &'static str,
    pub folder_mk2: &'static str,
    pub class_mk1: &'static str,
    pub class_mk2: &'static str,
    pub class_object_mk1: &'static str,
    pub class_object_mk2: &'static str,
    pub recipe_mk1: &'static str,
    pub recipe_mk2: &'static str,
    /// Wachsen die Kosten mit der Länge (Rohre) oder sind sie je gebautem Objekt gleich (Pumpen)?
    pub scales_with_length: bool,
}

impl PipeFamily {
    /// Bezeichnung in der gerade gewählten Sprache.
    pub fn display_name(&self) -> String {
        t(self.label, self.label_english)
    }
}

/// Feste Spieldaten rund um fluidleitende Rohre und ihre Pumpen: Klassennamen, Rezeptpfade,
/// Material-Deskriptoren, Kosten je Mark-Stufe und die Umbenennungstabellen, die ein Mark-Wechsel
/// im Body braucht (bei Rohren ändern sich dabei Stringlängen – anders als bei Bändern).
pub const MIN_MARK: i32 = 1;
pub const MAX_MARK: i32 = 2;

/// Ein "Kostenabschnitt" eines Rohres entspricht 4 m Leitung. Bestätigt durch eigene Blueprints:
/// bei zwölf vermessenen Blueprints passt `round(Meter / 4)` in allen Fällen zu den
/// Kunststoff- und Kupferposten im Header (aufrunden würde zu oft zu viel ergeben).
pub const PIPE_METERS_PER_UNIT: f64 = 4.0;

pub fn families() -> Vec<PipeFamily> {
    vec![
        PipeFamily {
            key: "Pipeline",
            label: "Rohr",
            label_english: "Pipe",
            folder_mk1: "Pipeline",
            folder_mk2: "PipelineMk2",
            class_mk1: "Build_Pipeline",
            class_mk2: "Build_PipelineMK2",
            class_object_mk1: "Build_Pipeline_C",
            class_object_mk2: "Build_PipelineMK2_C",
            recipe_mk1: "Recipe_Pipeline",
            recipe_mk2: "Recipe_PipelineMK2",
            scales_with_length: true,
        },
        PipeFamily {
            key: "Pipeline_NoIndicator",
            label: "Rohr ohne Anzeige",
            label_english: "Pipe without indicator",
            folder_mk1: "Pipeline",
            folder_mk2: "PipelineMk2",
            class_mk1: "Build_Pipeline_NoIndicator",
            class_mk2: "Build_PipelineMK2_NoIndicator",
            class_object_mk1: "Build_Pipeline_NoIndicator_C",
            class_object_mk2: "Build_PipelineMK2_NoIndicator_C",
            recipe_mk1: "Recipe_Pipeline_NoIndicator",
            recipe_mk2: "Recipe_PipelineMK2_NoIndicator",
            scales_with_length: true,
        },
        PipeFamily {
            key: "PipelinePump",
            label: "Rohrpumpe",
            label_english: "Pipeline pump",
            folder_mk1: "PipePump",
            folder_mk2: "PipePumpMk2",
            class_mk1: "Build_PipelinePump",
            class_mk2: "Build_PipelinePumpMK2",
            class_object_mk1: "Build_PipelinePump_C",
            class_object_mk2: "Build_PipelinePumpMk2_C",
            recipe_mk1: "Recipe_PipelinePump",
            recipe_mk2: "Recipe_PipelinePumpMK2",
            scales_with_length: false,
        },
    ]
}

fn costs() -> HashMap<&'static str, Vec<(&'static str, i32)>> {
    // Zutaten je Mark-Stufe (Wiki-Angaben, Stand 0.6): ein Rohrabschnitt Mk1 kostet 1 Kupferplatte,
    // ein Abschnitt Mk2 2 Kupferplatten und 1 Kunststoff. Pumpen kosten unabhängig von der Länge:
    // Mk1 2 Kupferplatten und 2 Rotoren, Mk2 1 schwerer modularer Rahmen, 2 Motoren und 10 Kunststoff.
    let mut map: HashMap<&'static str, Vec<(&'static str, i32)>> = HashMap::new();
    map.insert("Pipeline/1", vec![("Desc_CopperSheet", 1)]);
    map.insert("Pipeline/2", vec![("Desc_CopperSheet", 2), ("Desc_Plastic", 1)]);
    map.insert("Pipeline_NoIndicator/1", vec![("Desc_CopperSheet", 1)]);
    map.insert("Pipeline_NoIndicator/2", vec![("Desc_CopperSheet", 2), ("Desc_Plastic", 1)]);
    map.insert("PipelinePump/1", vec![("Desc_CopperSheet", 2), ("Desc_Rotor", 2)]);
    map.insert(
        "PipelinePump/2",
        vec![("Desc_ModularFrameHeavy", 1), ("Desc_Motor", 2), ("Desc_Plastic", 10)],
    );
    map
}

/// Zutatenvektor einer Familie auf einer Mark-Stufe (Schlüssel: Deskriptor wie `Desc_Plastic`).
pub fn cost_vector(family_key: &str, mark: i32) -> SbpResult<Vec<(String, i32)>> {
    let key = format!("{family_key}/{mark}");
    match costs().get(key.as_str()) {
        Some(vector) => Ok(vector.iter().map(|(token, quantity)| (token.to_string(), *quantity)).collect()),
        None => Err(SbpError::new(t(
            &format!("Keine Kosten bekannt für {family_key} Mk{mark}."),
            &format!("No costs known for {family_key} Mk{mark}."),
        ))),
    }
}

/// Anzahl Kostenabschnitte eines Rohres dieser Länge: 4 m pro Abschnitt, gerundet, mindestens 1 –
/// genau die Formel des Spiels (`FMath::Max(1, FMath::RoundToInt(len / 400))`).
pub fn pipe_cost_units(meters: f64) -> i32 {
    max1(meters.max(0.0) / PIPE_METERS_PER_UNIT)
}

fn max1(value: f64) -> i32 {
    // Math.Round(..., MidpointRounding.AwayFromZero)
    let rounded = round_away_from_zero(value);
    if rounded < 1.0 {
        1
    } else {
        rounded as i32
    }
}

fn round_away_from_zero(value: f64) -> f64 {
    if value < 0.0 {
        -(value - 0.5).floor()
    } else {
        (value + 0.5).floor()
    }
}

pub fn clamp_mark(mark: i32) -> i32 {
    mark.clamp(MIN_MARK, MAX_MARK)
}

pub fn recipe_path(family_key: &str, mark: i32) -> SbpResult<String> {
    let family = family_by_key(family_key)?;
    let token = if mark == MIN_MARK { family.recipe_mk1 } else { family.recipe_mk2 };
    Ok(format!("/Game/FactoryGame/Recipes/Buildings/{token}.{token}_C"))
}

/// Blueprint-Pfad eines Materials (Deskriptorname ist zugleich der Ordnername).
pub fn ingredient_path(descriptor: &str) -> String {
    let folder = &descriptor[5..];
    format!("/Game/FactoryGame/Resource/Parts/{folder}/{descriptor}.{descriptor}_C")
}

pub fn family_by_key(key: &str) -> SbpResult<PipeFamily> {
    match families().into_iter().find(|f| f.key == key) {
        Some(family) => Ok(family),
        None => Err(SbpError::new(t(
            &format!("Unbekannte Rohr-Familie '{key}'."),
            &format!("Unknown pipe family '{key}'."),
        ))),
    }
}

/// Letztes Pfadsegment hinter dem letzten '/' – bei Unreal-Pfaden "Name.Name_C".
pub fn last_path_element(path: &str) -> String {
    match path.rfind('/') {
        Some(slash) => path[slash + 1..].to_string(),
        None => path.to_string(),
    }
}

/// Family und Mark-Stufe eines Klassspfads, oder None, wenn das Objekt nicht umgestellt wird
/// (Rohrstützen, Kreuzungen, Flußanzeigen und Viertelrohre sind markunabhängig).
pub fn find_family(type_path: &str) -> Option<(PipeFamily, i32)> {
    let element = last_path_element(type_path);
    let class_token = match element.find('.') {
        Some(dot) => &element[..dot],
        None => element.as_str(),
    };

    for family in families() {
        if class_token == family.class_mk1 {
            return Some((family, MIN_MARK));
        }
        if class_token == family.class_mk2
            || class_token == format!("{}_C", family.class_mk2)
            || class_token == family.class_object_mk2
        {
            return Some((family, MAX_MARK));
        }
        if class_token == family.class_object_mk1 {
            return Some((family, MIN_MARK));
        }
    }

    None
}

/// true bei Rohr-Gehilfsobjekten (Stützen, Kreuzungen, Flußanzeigen), die nicht umgestellt werden.
pub fn is_pipe_part(type_path: &str) -> bool {
    find_family(type_path).is_none() && (type_path.contains("Pipe") || type_path.contains("Pipeline"))
}

// ------------------------------------------------------------- Umbenennen

/// Umbenennungstabelle für eine Familie und Richtung: ganze Pfadsegmente von Mark `from`
/// nach Mark `to`. Enthalten sind Klassenname (vor dem Punkt), Instanzname (nach dem
/// Punkt), Rezeptname und deren `_C`-Formen – nicht der Ordner (siehe `rename_folders_in`).
pub fn rename_table(family: &PipeFamily, from: i32, to: i32) -> BTreeMap<String, String> {
    let mut table: BTreeMap<String, String> = BTreeMap::new();
    if from == to {
        return table;
    }

    let source_class = if from == MIN_MARK { family.class_mk1 } else { family.class_mk2 };
    let target_class = if to == MIN_MARK { family.class_mk1 } else { family.class_mk2 };
    let source_object = if from == MIN_MARK { family.class_object_mk1 } else { family.class_object_mk2 };
    let target_object = if to == MIN_MARK { family.class_object_mk1 } else { family.class_object_mk2 };
    let source_recipe = if from == MIN_MARK { family.recipe_mk1 } else { family.recipe_mk2 };
    let target_recipe = if to == MIN_MARK { family.recipe_mk1 } else { family.recipe_mk2 };

    add(&mut table, source_class, target_class);
    add(&mut table, &format!("{source_class}_C"), target_object);
    add(&mut table, source_object, target_object);
    add(&mut table, &format!("{source_object}_C"), target_object);
    add(&mut table, source_recipe, target_recipe);
    add(&mut table, &format!("{source_recipe}_C"), &format!("{target_recipe}_C"));

    table
}

fn add(table: &mut BTreeMap<String, String>, from: &str, to: &str) {
    if from != to {
        table.insert(from.to_string(), to.to_string());
    }
}

/// Setzt den Ordner eines Rohrpfads um – aber nur, wenn der Ordner direkt von der Klasse
/// derselben Familie gefolgt wird. Sonst würde auch der Pfad der markunabhängigen Flußanzeige
/// (/Factory/Pipeline/FlowIndicator/…) miterwischt.
pub fn rename_folders_in(text: &str, family: &PipeFamily, from: i32, to: i32) -> String {
    if from == to {
        return text.to_string();
    }

    let source = if from == MIN_MARK { family.folder_mk1 } else { family.folder_mk2 };
    let target = if to == MIN_MARK { family.folder_mk1 } else { family.folder_mk2 };
    let source_class = if from == MIN_MARK { family.class_mk1 } else { family.class_mk2 };
    let target_class = if to == MIN_MARK { family.class_mk1 } else { family.class_mk2 };

    let from_needle = format!("/{source}/{source_class}.");
    let to_replacement = format!("/{target}/{target_class}.");

    if text.contains(&from_needle) {
        text.replace(&from_needle, &to_replacement)
    } else {
        text.to_string()
    }
}

/// Benennt alle bekannten Rohr-Pfadsegmente in einem Text um. Erkannt werden ganze
/// identifier-Segmente (auch mit `Default__`-Präfix und `_zahlen`-Endung von
/// Instanznamen); Segmente wie `PipelineConnection0` oder `Build_PipelineSupportWall`
/// bleiben unverändert, weil sie nicht exakt in der Tabelle stehen.
pub fn rename_tokens_in(text: &str, table: &BTreeMap<String, String>) -> String {
    if table.is_empty() || text.is_empty() {
        return text.to_string();
    }

    let mut builder = String::with_capacity(text.len() + 16);
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0usize;

    while i < chars.len() {
        let start = i;
        while i < chars.len() && is_identifier_char(chars[i]) {
            i += 1;
        }

        if i > start {
            let segment: String = chars[start..i].iter().collect();
            builder.push_str(&map_segment(&segment, table));
        }

        while i < chars.len() && !is_identifier_char(chars[i]) {
            builder.push(chars[i]);
            i += 1;
        }
    }

    builder
}

fn map_segment(segment: &str, table: &BTreeMap<String, String>) -> String {
    let mut prefix = String::new();
    let mut core = segment.to_string();

    if core.starts_with("Default__") {
        prefix = "Default__".to_string();
        core = core["Default__".len()..].to_string();
    }

    let mut suffix = String::new();
    if let Some((head, digits)) = split_trailing_digits(&core) {
        core = head;
        suffix = format!("_{digits}");
    }

    match table.get(&core) {
        Some(target) => format!("{prefix}{target}{suffix}"),
        None => segment.to_string(),
    }
}

/// Entspricht der Regex `^(.+)_([0-9]+)$`: Rumpf und Ziffernende, wenn eines existiert.
fn split_trailing_digits(core: &str) -> Option<(String, String)> {
    let bytes = core.as_bytes();
    let end = bytes.len();
    if end == 0 {
        return None;
    }

    let mut start = end;
    while start > 0 && bytes[start - 1].is_ascii_digit() {
        start -= 1;
    }
    // Die Regex verlangt einen nicht leeren Rumpf vor dem Unterstrich: `^(.+)_([0-9]+)$`.
    if start == end || start < 2 {
        return None;
    }
    if bytes[start - 1] != b'_' {
        return None;
    }

    Some((core[..start - 1].to_string(), core[start..end].to_string()))
}

pub fn is_identifier_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn familien_und_stufen() {
        let families = families();
        assert_eq!(families.len(), 3);
        assert_eq!(families[0].key, "Pipeline");
        assert!(!families[2].scales_with_length);

        let (family, mark) = find_family("/Game/x/Build_PipelineMk2/Build_PipelineMK2.Build_PipelineMK2_C").unwrap();
        assert_eq!(family.key, "Pipeline");
        assert_eq!(mark, 2);

        let (family, mark) = find_family("Build_PipelinePumpMK2.Build_PipelinePumpMK2_C").unwrap();
        assert_eq!(family.key, "PipelinePump");
        assert_eq!(mark, 2);

        assert!(find_family("Build_ConveyorBeltMk3.Build_ConveyorBeltMk3_C").is_none());

        // `is_pipe_part` markiert Rohr-Gehilfsobjekte: Pfade, in denen „Pipe“ vorkommt, die aber
        // keiner Rohr-Familie gehören. Ein echtes Rohr ist deshalb kein Teil dieser Art.
        assert!(!is_pipe_part("/Game/x/Pipeline/Build_Pipeline.Build_Pipeline_C"));
        assert!(!is_pipe_part("/Game/x/PipelineMk2/Build_PipelineMK2.Build_PipelineMK2_C"));
        assert!(is_pipe_part("/Game/x/Pipeline/PipelineSupport.PipelineSupport_C"));
        assert!(is_pipe_part("/Game/x/Factory/Pipeline/FlowIndicator.FlowIndicator_C"));
        assert!(!is_pipe_part("/Game/x/Build_Mixer.Build_Mixer_C"));

        assert_eq!(clamp_mark(0), 1);
        assert_eq!(clamp_mark(5), 2);
    }

    #[test]
    fn kostenabschnitte_vier_meter_je_abschnitt() {
        // Nachspiel: FMath::Max(1, FMath::RoundToInt(len / 400)) – aufgerundet ab der Hälfte.
        assert_eq!(pipe_cost_units(0.0), 1);
        assert_eq!(pipe_cost_units(-3.0), 1);
        assert_eq!(pipe_cost_units(1.0), 1);
        assert_eq!(pipe_cost_units(2.0), 1);
        assert_eq!(pipe_cost_units(3.0), 1);
        assert_eq!(pipe_cost_units(4.0), 1);
        assert_eq!(pipe_cost_units(5.9), 1);
        assert_eq!(pipe_cost_units(6.0), 2);
        assert_eq!(pipe_cost_units(10.0), 3);
        assert_eq!(pipe_cost_units(11.0), 3);
        assert_eq!(pipe_cost_units(13.9), 3);
        assert_eq!(pipe_cost_units(14.0), 4);
    }

    #[test]
    fn zutaten_vektoren() {
        assert_eq!(
            cost_vector("Pipeline", 1).unwrap(),
            vec![("Desc_CopperSheet".to_string(), 1)]
        );
        assert_eq!(
            cost_vector("Pipeline", 2).unwrap(),
            vec![("Desc_CopperSheet".to_string(), 2), ("Desc_Plastic".to_string(), 1)]
        );
        assert_eq!(
            cost_vector("PipelinePump", 2).unwrap(),
            vec![
                ("Desc_ModularFrameHeavy".to_string(), 1),
                ("Desc_Motor".to_string(), 2),
                ("Desc_Plastic".to_string(), 10),
            ]
        );
        assert!(cost_vector("Pipeline", 3).is_err());
        assert!(cost_vector("Unknown", 1).is_err());
    }

    #[test]
    fn rezept_und_materialpfade() {
        assert_eq!(
            recipe_path("Pipeline", 2).unwrap(),
            "/Game/FactoryGame/Recipes/Buildings/Recipe_PipelineMK2.Recipe_PipelineMK2_C"
        );
        assert_eq!(
            recipe_path("PipelinePump", 1).unwrap(),
            "/Game/FactoryGame/Recipes/Buildings/Recipe_PipelinePump.Recipe_PipelinePump_C"
        );
        assert!(recipe_path("Unknown", 1).is_err());
        assert_eq!(
            ingredient_path("Desc_CopperSheet"),
            "/Game/FactoryGame/Resource/Parts/CopperSheet/Desc_CopperSheet.Desc_CopperSheet_C"
        );
        assert_eq!(last_path_element("/Game/a/b/Name.Name_C"), "Name.Name_C");
        assert_eq!(family_by_key("Pipeline_NoIndicator").unwrap().label, "Rohr ohne Anzeige");
        assert!(family_by_key("Unknown").is_err());
    }

    #[test]
    fn umbenennungstabelle_ganzer_pfadsegmente() {
        let family = family_by_key("Pipeline").unwrap();
        let table = rename_table(&family, 1, 2);
        assert_eq!(table.get("Build_Pipeline").map(String::as_str), Some("Build_PipelineMK2"));
        assert_eq!(table.get("Build_Pipeline_C").map(String::as_str), Some("Build_PipelineMK2_C"));
        assert_eq!(table.get("Recipe_Pipeline_C").map(String::as_str), Some("Recipe_PipelineMK2_C"));
        assert!(rename_table(&family, 2, 2).is_empty());

        // Nur ganze Segmente, die exakt in der Tabelle stehen; Instanznamen mit Zifferngrund.
        let text = "Build_Pipeline Default__Build_Pipeline_C_128 PipelineConnection0 Build_PipelineSupportWall Recipe_Pipeline_C";
        assert_eq!(
            rename_tokens_in(text, &table),
            "Build_PipelineMK2 Default__Build_PipelineMK2_C_128 PipelineConnection0 Build_PipelineSupportWall Recipe_PipelineMK2_C"
        );

        // Der Ordner wechselt nur direkt vor der Klasse (Unreal schreibt „Ordner/Klasse.Klasse_C“) –
        // der FlowIndicator-Pfad bleibt in Ruhe, weil dort eine markunabhängige Klasse steht.
        assert_eq!(
            rename_folders_in("/Game/B/Pipeline/Build_Pipeline.Build_Pipeline_C", &family, 1, 2),
            "/Game/B/PipelineMk2/Build_PipelineMK2.Build_Pipeline_C"
        );
        assert_eq!(
            rename_folders_in("/Game/B/Pipeline/Build_Pipeline_NoIndicator.Build_Pipeline_NoIndicator_C", &family, 1, 2),
            "/Game/B/Pipeline/Build_Pipeline_NoIndicator.Build_Pipeline_NoIndicator_C"
        );
        assert_eq!(
            rename_folders_in("/Game/B/Pipeline/FlowIndicator/FlowIndicator_C", &family, 1, 2),
            "/Game/B/Pipeline/FlowIndicator/FlowIndicator_C"
        );
        assert_eq!(rename_folders_in("kein Ordner", &family, 1, 1), "kein Ordner");
    }

    #[test]
    fn zifferngrund_erkennung() {
        assert_eq!(split_trailing_digits("Name_128"), Some(("Name".to_string(), "128".to_string())));
        assert_eq!(split_trailing_digits("Name_"), None);
        assert_eq!(split_trailing_digits("Name128"), None);
        assert_eq!(split_trailing_digits("_128"), None);
        assert_eq!(split_trailing_digits(""), None);
    }
}

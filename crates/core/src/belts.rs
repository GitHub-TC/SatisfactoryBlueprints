use std::cmp::max;

/// Feste Spieldaten rund um Förderbänder und Förderaufzüge: Klassennamen, Rezeptpfade,
/// Material-Deskriptoren und die Wiki-Kostenregeln.
pub const MIN_MARK: i32 = 1;
pub const MAX_MARK: i32 = 6;

/// Basiskosten pro Baumaterial je Baumodus (Belts: 1x, Lifts: 2x pro "Kostenabschnitt").
pub const BELT_RECIPE_UNITS: i32 = 1;
pub const LIFT_RECIPE_UNITS: i32 = 2;

/// Belte: 1 Materialienheit pro angefangene 2 m. Aufzüge: Höhe wird auf eine gerade Zahl aufgerundet.
pub const BELT_METERS_PER_UNIT: f64 = 2.0;
pub const LIFT_METERS_PER_UNIT: f64 = 2.0;

/// Index 0 ist leer; die Klassenbezeichnung gehört zum Mark-Index (1..6).
pub const BELT_CLASS_TOKENS: [&str; 7] = [
    "",
    "ConveyorBeltMk1",
    "ConveyorBeltMk2",
    "ConveyorBeltMk3",
    "ConveyorBeltMk4",
    "ConveyorBeltMk5",
    "ConveyorBeltMk6",
];

pub const LIFT_CLASS_TOKENS: [&str; 7] = [
    "",
    "ConveyorLiftMk1",
    "ConveyorLiftMk2",
    "ConveyorLiftMk3",
    "ConveyorLiftMk4",
    "ConveyorLiftMk5",
    "ConveyorLiftMk6",
];

pub const INGREDIENT_TOKENS: [&str; 7] = [
    "",
    "Desc_IronPlate",
    "Desc_IronPlateReinforced",
    "Desc_SteelPlate",
    "Desc_SteelPlateReinforced",
    "Desc_AluminumPlate",
    "Desc_FicsiteMesh",
];

/// Mk6 verwendet zwei Materialien (Ficsite Trigon + Time Crystal).
pub const EXTRA_INGREDIENT_TOKENS: [&str; 7] = ["", "", "", "", "", "", "Desc_TimeCrystal"];

/// Der Material-Deskriptor gehört zur Klassenbezeichnung, nicht zum Anzeigename
/// (z. B. SteelPlate = "Steel Beam").
fn ingredient_entry_path(descriptor: &str) -> String {
    let folder = &descriptor[5..];
    format!("/Game/FactoryGame/Resource/Parts/{folder}/{descriptor}.{descriptor}_C")
}

/// Pfadpräfix je Deskriptor. Die Pfade stammen aus echten Blueprints
/// (z. B. /Game/FactoryGame/Resource/Parts/IronPlate/Desc_IronPlate.Desc_IronPlate_C).
pub fn ingredient_path(mark: i32) -> String {
    ingredient_entry_path(INGREDIENT_TOKENS[mark as usize])
}

pub fn extra_ingredient_path(mark: i32) -> String {
    let token = EXTRA_INGREDIENT_TOKENS[mark as usize];
    if token.is_empty() {
        String::new()
    } else {
        ingredient_entry_path(token)
    }
}

pub fn recipe_path(mark: i32, is_lift: bool) -> String {
    let token = if is_lift { LIFT_CLASS_TOKENS[mark as usize] } else { BELT_CLASS_TOKENS[mark as usize] };
    format!("/Game/FactoryGame/Recipes/Buildings/Recipe_{token}.Recipe_{token}_C")
}

/// Letztes Pfadsegment hinter dem letzten '/' – bei Unreal-Pfaden "Name.Name_C".
pub fn last_path_element(path: &str) -> String {
    match path.rfind('/') {
        Some(slash) => path[slash + 1..].to_string(),
        None => path.to_string(),
    }
}

/// "Belt" oder "Lift" anhand des Klassspfads, sonst None.
pub fn class_kind(type_path: &str) -> Option<&'static str> {
    let token = last_path_element(type_path);
    if token.starts_with("Build_ConveyorBeltMk") {
        Some("Belt")
    } else if token.starts_with("Build_ConveyorLiftMk") {
        Some("Lift")
    } else {
        None
    }
}

/// true bei Stromleitungen (deren Blob endet mit zwei ObjectReferences statt eines Item-Schwanzes).
pub fn is_power_line(type_path: &str) -> bool {
    last_path_element(type_path).starts_with("Build_PowerLine")
}

pub fn class_mark(type_path: &str) -> i32 {
    let token = last_path_element(type_path);
    let idx = match token.rfind("Mk") {
        Some(i) => i,
        None => return 0,
    };
    if idx + 2 >= token.len() {
        return 0;
    }
    let digit = match token[idx + 2..].chars().next() {
        Some(c) => c,
        None => return 0,
    };
    let mark = match digit.to_digit(10) {
        Some(d) => d as i32,
        None => return 0,
    };
    if (MIN_MARK..=MAX_MARK).contains(&mark) {
        mark
    } else {
        0
    }
}

pub fn clamp_mark(mark: i32) -> i32 {
    mark.clamp(MIN_MARK, MAX_MARK)
}

/// Anzahl Materialien für einen Belt dieser Länge (Wiki: "0.5 materials per meter, rounded up";
/// mindestens 1 Satz wie im Spiel).
pub fn belt_cost_units(meters: f64) -> i32 {
    max(1, (meters.max(0.0) / BELT_METERS_PER_UNIT).ceil() as i32) * BELT_RECIPE_UNITS
}

/// Anzahl Materialien für einen Lift dieser Höhe (Wiki: "1 x base cost per meter, height rounded
/// up to the nearest even integer" – bei 2x Grundkosten entspricht das 2 × aufgerundete Hälfte
/// der Höhe; mindestens 1 Satz wie im Spiel).
pub fn lift_cost_units(meters: f64) -> i32 {
    max(1, (meters.max(0.0) / LIFT_METERS_PER_UNIT).ceil() as i32) * LIFT_RECIPE_UNITS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn klassenbezeichnungen_mk1_bis_mk6() {
        for mark in 1..=6usize {
            assert_eq!(BELT_CLASS_TOKENS[mark], format!("ConveyorBeltMk{mark}"));
            assert_eq!(LIFT_CLASS_TOKENS[mark], format!("ConveyorLiftMk{mark}"));
        }
        assert_eq!(BELT_CLASS_TOKENS[0], "");
        assert_eq!(INGREDIENT_TOKENS[6], "Desc_FicsiteMesh");
    }

    #[test]
    fn art_und_stufe_aus_dem_klassenpfad() {
        assert_eq!(class_kind("Build_ConveyorBeltMk1.Build_ConveyorBeltMk1_C"), Some("Belt"));
        assert_eq!(class_kind("/Game/x/Build_ConveyorLiftMk6.Build_ConveyorLiftMk6_C"), Some("Lift"));
        assert_eq!(class_kind("/Game/x/Build_Pipeline.Build_Pipeline_C"), None);
        assert_eq!(class_kind("/Game/x/FogEmitter.Build_FogEmitter_C"), None);

        assert_eq!(class_mark("Build_ConveyorBeltMk5.Build_ConveyorBeltMk5_C"), 5);
        assert_eq!(class_mark("Build_ConveyorLiftMk6"), 6);
        assert_eq!(class_mark("Build_ConveyorBeltMk"), 0);
        assert_eq!(class_mark("Build_ConveyorBeltMk7"), 0);
        assert_eq!(class_mark("Build_Mixer"), 0);

        assert!(is_power_line("/Game/x/Build_PowerLine.Build_PowerLine_C"));
        assert!(!is_power_line("/Game/x/Build_ConveyorBeltMk1.Build_ConveyorBeltMk1_C"));
    }

    #[test]
    fn stufe_bleibt_zwischen_mk1_und_mk6() {
        assert_eq!(clamp_mark(0), 1);
        assert_eq!(clamp_mark(-4), 1);
        assert_eq!(clamp_mark(3), 3);
        assert_eq!(clamp_mark(6), 6);
        assert_eq!(clamp_mark(9), 6);
    }

    #[test]
    fn kostenabschnitte_der_laenge() {
        // Bänder: 1 Materialienheit pro angefangene 2 m, mindestens ein Satz wie im Spiel.
        assert_eq!(belt_cost_units(0.0), 1);
        assert_eq!(belt_cost_units(-5.0), 1);
        assert_eq!(belt_cost_units(1.0), 1);
        assert_eq!(belt_cost_units(2.0), 1);
        assert_eq!(belt_cost_units(2.01), 2);
        assert_eq!(belt_cost_units(19.0), 10);

        // Aufzüge: dieselbe Abschnittszahl, aber doppelte Grundkosten.
        assert_eq!(lift_cost_units(0.0), 2);
        assert_eq!(lift_cost_units(2.0), 2);
        assert_eq!(lift_cost_units(3.0), 4);
        assert_eq!(lift_cost_units(8.0), 8);
    }

    #[test]
    fn rezept_und_materialpfade() {
        assert_eq!(
            recipe_path(6, false),
            "/Game/FactoryGame/Recipes/Buildings/Recipe_ConveyorBeltMk6.Recipe_ConveyorBeltMk6_C"
        );
        assert_eq!(
            recipe_path(1, true),
            "/Game/FactoryGame/Recipes/Buildings/Recipe_ConveyorLiftMk1.Recipe_ConveyorLiftMk1_C"
        );
        assert_eq!(
            ingredient_path(1),
            "/Game/FactoryGame/Resource/Parts/IronPlate/Desc_IronPlate.Desc_IronPlate_C"
        );
        assert_eq!(
            ingredient_path(4),
            "/Game/FactoryGame/Resource/Parts/SteelPlateReinforced/Desc_SteelPlateReinforced.Desc_SteelPlateReinforced_C"
        );
        assert_eq!(extra_ingredient_path(5), "");
        assert_eq!(
            extra_ingredient_path(6),
            "/Game/FactoryGame/Resource/Parts/TimeCrystal/Desc_TimeCrystal.Desc_TimeCrystal_C"
        );

        assert_eq!(last_path_element("/Game/a/b/Name.Name_C"), "Name.Name_C");
        assert_eq!(last_path_element("ohne_pfad"), "ohne_pfad");
    }
}

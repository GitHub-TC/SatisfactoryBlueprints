use std::collections::BTreeMap;

use crate::belts;
use crate::blueprint::{Blueprint, IngredientEntry, RecipeEntry};
use crate::error::{SbpError, SbpResult};
use crate::io::{BinOut, RawString};
use crate::locale::t;
use crate::object_body::{ObjectBody, SplinePoint, Value};
use crate::plan::{CostMove, EditPlan, Measurement, RecipeEdit, TierShift};
use crate::vectors::Vector3d;

/// Hebt bzw. senkt Förderbänder und Förderaufzüge in einem Blueprint.
///
/// Der Body wird nicht neu serialisiert, sondern nur ein Byte pro Vorkommen des
/// Mark-Zeigers getauscht (`ConveyorBeltMk5` → `ConveyorBeltMk6`). Alle
/// Mk-Namen sind gleich lang, deshalb bleiben FString-Längen, TOC-Offsets und
/// Blob-Größen gültig. Erfasst werden dabei auch die Rezeptpfade
/// (`Recipe_ConveyorBeltMk5`) und die Instanznamen
/// (`Build_ConveyorBeltMk5_C_1234`, über die Verbindungen zeigen).
pub const KIND_PREFIXES: [&str; 2] = ["ConveyorBeltMk", "ConveyorLiftMk"];

/// Kurzname wie in [`belts::class_kind`] ("Belt" / "Lift"), damit die Ziel-Tabelle trifft.
pub fn kind_name(kind_index: usize) -> &'static str {
    if kind_index == 0 {
        "Belt"
    } else {
        "Lift"
    }
}

// --------------------------------------------------------------- Vermessen

/// Liest Geometrie und Ziel-Mark aller Band-/Aufzug-Aktoren.
pub fn plan(bp: &Blueprint, delta: i32, keep_cost: bool, convert_pipes: bool) -> SbpResult<EditPlan> {
    let mut plan = EditPlan::new(delta, keep_cost, convert_pipes);

    for record in &bp.objects {
        if !record.is_actor {
            continue;
        }

        let kind = match belts::class_kind(&record.type_path) {
            Some(kind) => kind,
            None => continue,
        };

        let mk = belts::class_mark(&record.type_path);
        if mk == 0 {
            plan.warnings.push(t(
                &format!("Klasse ohne Mark erkannt: {}", record.type_path),
                &format!("Class detected without a Mark: {}", record.type_path),
            ));
            continue;
        }

        let target = belts::clamp_mark(mk + delta);
        plan.targets.insert(format!("{kind}{mk}"), target);

        let blob = bp.blob_of(record);
        let mut body = ObjectBody::new(&blob, bp.ue5_version);
        body.parse(record.is_actor, &record.type_path)?;

        let (meters, source) = measure(&body, kind, &record.instance_name, &mut plan.warnings);

        let units = if kind == "Belt" {
            belts::belt_cost_units(meters)
        } else {
            belts::lift_cost_units(meters)
        };

        plan.measurements.push(Measurement {
            instance_name: record.instance_name.clone(),
            kind: kind.to_string(),
            mk,
            target_mk: target,
            meters,
            meters_source: source,
            units,
        });
    }

    if plan.measurements.is_empty() {
        plan.warnings.push(t(
            "Keine Förderbänder oder Aufzüge im Blueprint gefunden.",
            "No conveyor belts or lifts found in the blueprint.",
        ));
    }

    for measurement in &plan.measurements {
        plan.max_mk = plan.max_mk.max(measurement.target_mk);
    }

    // Mengen je alter und neuer Mark-Stufe: Ketten wie 6→5 und 5→4 dürfen sich nicht gegenseitig verschieben.
    let mut from = [0i32; (belts::MAX_MARK + 1) as usize];
    let mut to = [0i32; (belts::MAX_MARK + 1) as usize];
    for measurement in &plan.measurements {
        from[measurement.mk as usize] += measurement.units;
        to[measurement.target_mk as usize] += measurement.units;
    }

    for mk in belts::MIN_MARK..=belts::MAX_MARK {
        let diff = to[mk as usize] - from[mk as usize];
        if diff != 0 {
            plan.shifts.push(TierShift { mk, units: diff });
        }
    }

    Ok(plan)
}

/// Längenmaß eines Bandes (Spline) bzw. eines Aufzugs (Höhe), in Metern.
fn measure(body: &ObjectBody, kind: &str, instance_name: &str, warnings: &mut Vec<String>) -> (f64, String) {
    if kind == "Lift" {
        let top = transform_translation(body.find("mTopTransform"));
        let height = top.z.abs() / 100.0;
        if height <= 0.0 {
            warnings.push(t(
                &format!("Aufzug {}: keine Höhe in mTopTransform gefunden.", short_name(instance_name)),
                &format!("Lift {}: no height found in mTopTransform.", short_name(instance_name)),
            ));
            return (0.0, t("keine Angabe", "no data"));
        }
        return (height, "mTopTransform".to_string());
    }

    if let Some(cached) = body.cached_length() {
        if cached > 0.0 {
            return (cached as f64 / 100.0, "mCachedLength".to_string());
        }
    }

    let points = body.spline_points();
    let mut meters = 0.0;
    for pair in points.windows(2) {
        meters += pair[0].location.distance_to(&pair[1].location);
    }

    if points.len() < 2 {
        warnings.push(t(
            &format!("Band {}: keine Stützpunkte gefunden.", short_name(instance_name)),
            &format!("Belt {}: no spline points found.", short_name(instance_name)),
        ));
    }

    let source = if points.len() >= 2 {
        "Spline".to_string()
    } else {
        t("keine Angabe", "no data")
    };
    (meters / 100.0, source)
}

fn transform_translation(entry: Option<&crate::object_body::PropertyEntry>) -> Vector3d {
    let nested = match entry.and_then(|entry| entry.nested()) {
        Some(nested) => nested,
        None => return Vector3d::default(),
    };

    for nested_entry in nested {
        if nested_entry.name == "Translation" {
            if let Some(Value::Vec3(vector)) = &nested_entry.value {
                return *vector;
            }
        }
    }

    Vector3d::default()
}

pub fn short_name(instance_name: &str) -> &str {
    match instance_name.rfind('.') {
        Some(dot) => &instance_name[dot + 1..],
        None => instance_name,
    }
}

// --------------------------------------------------------------- Anwenden

/// Tauscht die Mark-Zeiger im Body (byte-genau, gleiche Stringlänge) und zählt die Treffer.
pub fn apply_tokens(bp: &mut Blueprint, plan: &mut EditPlan) -> SbpResult<()> {
    for (offset, kind_index, from_mk, ansi) in find_tokens(&bp.body) {
        let key = format!("{}{}", kind_name(kind_index), from_mk);
        let target = match plan.targets.get(&key) {
            Some(target) => target,
            None => continue,
        };

        let prefix = KIND_PREFIXES[kind_index];
        let digit_offset = offset + (if ansi { 1 } else { 2 }) * prefix.len();
        bp.body[digit_offset] = b'0' + target as u8;

        let hit_key = if target == from_mk {
            format!("{} Mk{}", kind_name(kind_index), from_mk)
        } else {
            format!("{} Mk{} -> Mk{}", kind_name(kind_index), from_mk, target)
        };
        *plan.token_hits.entry(hit_key).or_insert(0) += 1;
    }

    bp.parse_body()
}

/// Findet `ConveyorBeltMk<1-6>` / `ConveyorLiftMk<1-6>` in ANSI- und UTF-16-Kodierung.
fn find_tokens(data: &[u8]) -> Vec<(usize, usize, i32, bool)> {
    let mut matches: Vec<(usize, usize, i32, bool)> = Vec::new();

    for i in 0..data.len() {
        for (k, prefix) in KIND_PREFIXES.iter().enumerate() {
            if matches_ascii(data, i, prefix) {
                let at = i + prefix.len();
                if at < data.len() && data[at] >= b'1' && data[at] <= b'6' {
                    matches.push((i, k, (data[at] - b'0') as i32, true));
                }
            } else if matches_utf16(data, i, prefix) {
                let at = i + 2 * prefix.len();
                if at + 1 < data.len() && data[at] >= b'1' && data[at] <= b'6' && data[at + 1] == 0 {
                    matches.push((i, k, (data[at] - b'0') as i32, false));
                }
            }
        }
    }

    matches
}

pub fn matches_ascii(data: &[u8], offset: usize, text: &str) -> bool {
    let bytes = text.as_bytes();
    if offset + bytes.len() > data.len() {
        return false;
    }
    data[offset..offset + bytes.len()] == bytes[..]
}

pub fn matches_utf16(data: &[u8], offset: usize, text: &str) -> bool {
    let bytes = text.as_bytes();
    if offset + 2 * bytes.len() > data.len() {
        return false;
    }
    for (i, byte) in bytes.iter().enumerate() {
        if data[offset + 2 * i] != *byte || data[offset + 2 * i + 1] != 0 {
            return false;
        }
    }
    true
}

// --------------------------------------------------------------- Rezepte

/// Passen die Rezeptliste des Headers an die neuen Klassen an (und entfernt Duplikate).
pub fn rewrite_recipes(bp: &mut Blueprint, plan: &EditPlan) -> RecipeEdit {
    let mut seen: Vec<String> = Vec::new();
    let mut kept: Vec<RecipeEntry> = Vec::new();
    let mut changed = 0;

    let original = std::mem::take(&mut bp.recipes);
    let original_count = original.len() as i32;
    for mut entry in original {
        let path = entry.class_path.text.clone();
        let updated = rewrite_tier_in_path(&path, plan);

        if updated != path {
            changed += 1;
        }

        if seen.iter().any(|seen| seen == &updated) {
            continue; // z. B. Recipe_...Mk5 und Recipe_...Mk6 werden beide zu Mk6
        }
        seen.push(updated.clone());

        if updated != path {
            entry.class_path = fresh_string(&updated);
        }

        kept.push(entry);
    }

    let merged = original_count - kept.len() as i32;
    let total = kept.len() as i32;
    bp.recipes = kept;

    RecipeEdit {
        changed,
        merged,
        total,
    }
}

/// Ein regulärer Durchlauf von links nach rechts: ersetzte Texte werden nicht noch einmal betrachtet.
fn rewrite_tier_in_path(path: &str, plan: &EditPlan) -> String {
    let mut result = String::new();
    let mut rest = path;

    while let Some(found) = find_tier_token(rest) {
        let (at, class_token, mk) = found;
        result.push_str(&rest[..at]);
        rest = &rest[at + class_token.len() + 3..]; // "Mk" plus eine Ziffer

        let kind = if class_token == "ConveyorBelt" { "Belt" } else { "Lift" };
        match plan.targets.get(&format!("{kind}{mk}")) {
            Some(target) if target != mk => {
                result.push_str(class_token);
                result.push_str("Mk");
                result.push((b'0' + target as u8) as char);
            }
            _ => {
                result.push_str(class_token);
                result.push_str("Mk");
                result.push((b'0' + mk as u8) as char);
            }
        }
    }

    result.push_str(rest);
    result
}

/// Findet `(ConveyorBelt|ConveyorLift)Mk([1-6])` – linksbündig, wie der C#-Regex.
fn find_tier_token(text: &str) -> Option<(usize, &'static str, i32)> {
    let bytes = text.as_bytes();
    let mut best: Option<(usize, &'static str, i32)> = None;

    for class_token in ["ConveyorBelt", "ConveyorLift"] {
        let prefix = format!("{class_token}Mk");
        let needle = prefix.as_bytes();
        let mut start = 0usize;
        while let Some(found) = find_subslice(bytes, needle, start) {
            let at_digit = found + needle.len();
            if at_digit < bytes.len() && bytes[at_digit] >= b'1' && bytes[at_digit] <= b'6' {
                if best.is_none() || found < best.unwrap().0 {
                    best = Some((found, class_token, (bytes[at_digit] - b'0') as i32));
                }
                break;
            }
            start = found + 1;
        }
    }

    best
}

/// Linkeste Fundstelle ab `from` – entspricht dem Suchanker des .NET-Regex.
fn find_subslice(haystack: &[u8], needle: &[u8], from: usize) -> Option<usize> {
    if needle.is_empty() || haystack.len() < needle.len() {
        return None;
    }
    (from..=haystack.len() - needle.len()).find(|&at| haystack[at..at + needle.len()] == needle[..])
}

fn fresh_string(text: &str) -> RawString {
    let mut out = BinOut::new();
    out.fstring(text);
    RawString {
        raw: out.into_vec(),
        text: text.to_string(),
    }
}

// --------------------------------------------------------------- Kosten

/// Verschiebt die Materialmengen im Header von der alten auf die neuen Mark-Stufen.
/// Ein Band bleibt ein Band: die Stückzahl gleich, es wechselt nur die Materialart.
/// Ist der Posten im Header kleiner als die Geometrie-Schätzung (die Wiki-Regeln sind
/// nur eine Näherung), wird verschoben, was da ist – und auf der neuen Stufe genau
/// so viel eingetragen (mit Warnung).
pub fn apply_cost(bp: &mut Blueprint, plan: &mut EditPlan) -> SbpResult<()> {
    let mut groups: BTreeMap<(i32, i32), i32> = BTreeMap::new();
    for measurement in &plan.measurements {
        if measurement.mk != measurement.target_mk {
            *groups
                .entry((measurement.mk, measurement.target_mk))
                .or_insert(0) += measurement.units;
        }
    }

    let groups: Vec<(i32, i32, i32)> = groups
        .into_iter()
        .map(|((from_mk, to_mk), units)| (from_mk, to_mk, units))
        .collect();

    for (from_mk, to_mk, units) in groups {
        if units == 0 {
            continue;
        }

        let from_main = belts::INGREDIENT_TOKENS[from_mk as usize].to_string();
        let to_main = belts::INGREDIENT_TOKENS[to_mk as usize].to_string();
        let moved = move_ingredient(bp, &from_main, &to_main, units, &mut plan.warnings)?;
        let descriptor = if !to_main.is_empty() { to_main } else { from_main };
        plan.cost_moves.push(CostMove {
            from_mk,
            to_mk,
            descriptor,
            units: moved,
        });

        // Mk6 kostet zwei Materialien (Ficsite-Trigon + Zeitkristall): gleicher Satz, gleiche Menge.
        let from_extra = belts::EXTRA_INGREDIENT_TOKENS[from_mk as usize].to_string();
        let to_extra = belts::EXTRA_INGREDIENT_TOKENS[to_mk as usize].to_string();
        if !from_extra.is_empty() || !to_extra.is_empty() {
            let extra_moved = move_ingredient(bp, &from_extra, &to_extra, moved, &mut plan.warnings)?;
            let label = if !to_extra.is_empty() { to_extra } else { from_extra };
            plan.cost_moves.push(CostMove {
                from_mk,
                to_mk,
                descriptor: label,
                units: extra_moved,
            });
        }
    }

    bp.ingredients.retain(|entry| entry.quantity != 0);
    Ok(())
}

/// Verschiebt Mengen zwischen zwei Materialarten; gibt die tatsächlich verschobene Menge zurück.
fn move_ingredient(
    bp: &mut Blueprint,
    from_descriptor: &str,
    to_descriptor: &str,
    units: i32,
    warnings: &mut Vec<String>,
) -> SbpResult<i32> {
    if units == 0 {
        return Ok(0);
    }

    let mut moved = units;

    if !from_descriptor.is_empty() {
        match find_ingredient(bp, from_descriptor) {
            None => warnings.push(t(
                &format!(
                    "{from_descriptor}: kein Posten im Header – {units} Einträge nur nach Geometrie berechnet."
                ),
                &format!(
                    "{from_descriptor}: no entry in the header – {units} units computed from geometry only."
                ),
            )),
            Some(index) => {
                let available = bp.ingredients[index].quantity;
                moved = units.min(available);
                if moved < units {
                    warnings.push(t(
                        &format!(
                            "{from_descriptor}: {units} nach Geometrie erwartet, im Header stehen nur {moved} – {moved} verschoben."
                        ),
                        &format!(
                            "{from_descriptor}: geometry expects {units}, the header has only {moved} – moved {moved}."
                        ),
                    ));
                }
                bp.ingredients[index].quantity -= moved;
            }
        }
    }

    if !to_descriptor.is_empty() {
        let index = match find_ingredient(bp, to_descriptor) {
            Some(index) => index,
            None => {
                add_ingredient(bp, to_descriptor)?;
                bp.ingredients.len() - 1
            }
        };
        bp.ingredients[index].quantity += moved;
    }

    Ok(moved)
}

fn find_ingredient(bp: &Blueprint, descriptor: &str) -> Option<usize> {
    bp.ingredients
        .iter()
        .position(|entry| entry.class_path.text.contains(descriptor))
}

fn add_ingredient(bp: &mut Blueprint, descriptor: &str) -> SbpResult<()> {
    let path = ingredient_path_for(descriptor)?;
    bp.ingredients.push(IngredientEntry {
        level_path: RawString::empty(),
        class_path: fresh_string(&path),
        quantity: 0,
    });
    Ok(())
}

fn ingredient_path_for(descriptor: &str) -> SbpResult<String> {
    for mk in belts::MIN_MARK..=belts::MAX_MARK {
        if belts::INGREDIENT_TOKENS[mk as usize] == descriptor {
            return Ok(belts::ingredient_path(mk));
        }
        if belts::EXTRA_INGREDIENT_TOKENS[mk as usize] == descriptor {
            return Ok(belts::extra_ingredient_path(mk));
        }
    }

    Err(SbpError::new(t(
        &format!("Kein Materialpfad für '{descriptor}' bekannt."),
        &format!("No material path known for '{descriptor}'."),
    )))
}

/// Stützpunkte eines Bandes – nur für Tests und die Oberflächenanzeige.
pub fn spline_points(body: &ObjectBody) -> Vec<SplinePoint> {
    body.spline_points()
}

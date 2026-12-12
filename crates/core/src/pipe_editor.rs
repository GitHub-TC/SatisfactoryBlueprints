use std::collections::{BTreeMap, BTreeSet};

use crate::belt_editor::{matches_ascii, matches_utf16, short_name};
use crate::blueprint::{Blueprint, IngredientEntry, RecipeEntry};
use crate::error::{SbpError, SbpResult};
use crate::io::{BinOut, RawString, StringSite};
use crate::locale::t;
use crate::object_body::{ObjectBody, SplinePoint};
use crate::pipes::{self, PipeFamily};
use crate::plan::{CostMove, EditPlan, PipeChange, PipeMeasurement, RecipeEdit};

/// Eine Mark-Änderung bei Rohren: Familie, von-Mark, nach-Mark, Anzahl Rohre, Kostenposten.
pub type MarkChange = (PipeFamily, i32, i32, i32, i32);

/// Body-Anfang: BodyFullSize (4) + ObjectHeadersSize (4); ab hier beginnen die Objekt-Header.
#[allow(dead_code)]
const HEADER_REGION_START: usize = 8;

// Stellt fluidleitende Rohre (Mk1/Mk2, mit und ohne Flußanzeige) und ihre Pumpen um.
//
// Anders als Bänder und Aufzüge heißen die Klassen hier nicht gleich lang:
// `Build_Pipeline` (4 m, 1 Kupferplatte) wird zu `Build_PipelineMK2` (8 m …). Jede
// Umbenennung ändert daher Stringlängen – und damit die deklarierte Größe jedes umschließenden
// Properties, die Blob-Größe des Objekts, `AllObjectsSize`, `ObjectHeadersSize` und
// `BodyFullSize`. Der Body wird deshalb nicht byte-genau erhalten, sondern aus
// Umbenennungs-Einsätzen und nachgezogenen Größenfeldern neu zusammengesetzt.

// --------------------------------------------------------------- Vermessen

/// Liest alle Rohre und Pumpen, ihre Längen und die Ziel-Mark, und baut die Umbenennungstabelle.
pub fn plan(bp: &Blueprint, plan: &mut EditPlan, delta: i32) -> SbpResult<()> {
    for record in &bp.objects {
        if !record.is_actor {
            continue;
        }

        let found = match pipes::find_family(&record.type_path) {
            Some(found) => found,
            None => {
                if pipes::is_pipe_part(&record.type_path) {
                    let mut token = pipes::last_path_element(&record.type_path);
                    if let Some(dot) = token.find('.') {
                        if dot > 0 {
                            token.truncate(dot);
                        }
                    }
                    *plan.untouched_pipe_parts.entry(token).or_insert(0) += 1;
                }
                continue;
            }
        };

        let pipe_family = found.0;
        let mark = found.1;
        let target = pipes::clamp_mark(mark + delta);

        let blob = bp.blob_of(record);
        let mut candidate = ObjectBody::new(&blob, bp.ue5_version);
        let body: ObjectBody<'_> = match candidate.parse(record.is_actor, &record.type_path) {
            Ok(()) => candidate,
            Err(error) => {
                plan.warnings.push(t(
                    &format!(
                        "{}: Datenblock nicht lesbar ({}) – Länge unbekannt, \
                         die Materialien für dieses Rohr bleiben unverändert.",
                        short_name(&record.instance_name),
                        error.message
                    ),
                    &format!(
                        "{}: object data unreadable ({}) – length unknown, \
                         the materials for this pipe stay unchanged.",
                        short_name(&record.instance_name),
                        error.message
                    ),
                ));
                plan.pipes.push(PipeMeasurement {
                    instance_name: short_name(&record.instance_name).to_string(),
                    family_key: pipe_family.key.to_string(),
                    label: pipe_family.display_name(),
                    mark,
                    target_mark: target,
                    meters: 0.0,
                    units: 0,
                });
                continue;
            }
        };

        let mut meters = 0.0;
        

        let units = if pipe_family.scales_with_length {
            meters = spline_meters(&body, &record.instance_name, &mut plan.warnings);
            // ohne Messung keine Kostenänderung
            if meters > 0.0 { pipes::pipe_cost_units(meters) } else { 0 }
        } else {
            1 // Pumpen kosten unabhängig von der Leitungslänge
        };

        plan.pipes.push(PipeMeasurement {
            instance_name: short_name(&record.instance_name).to_string(),
            family_key: pipe_family.key.to_string(),
            label: pipe_family.display_name(),
            mark,
            target_mark: target,
            meters,
            units,
        });
    }

    let changes = changes(plan)?;

    // Ordnerregeln werden gebraucht, sobald die Änderungen feststehen; hier gesammelt,
    // damit der Body nicht während der Iteration verändert wird.
    let mut folder_rules: Vec<(PipeFamily, i32, i32)> = Vec::new();

    for (family, from, to, objects, units) in changes {
        plan.pipe_changes.push(PipeChange {
            family_key: family.key.to_string(),
            label: family.display_name(),
            from,
            to,
            objects,
            units,
        });
        folder_rules.push((family.clone(), from, to));

        for (key, value) in pipes::rename_table(&family, from, to) {
            if let Some(previous) = plan.pipe_renames.get(&key) {
                if *previous != value {
                    plan.warnings.push(t(
                        &format!("Umbenennungswiderspruch bei '{key}': {previous} / {value}"),
                        &format!("Conflicting rename for '{key}': {previous} / {value}"),
                    ));
                }
            }
            plan.pipe_renames.insert(key, value);
        }

        plan.max_mk = plan.max_mk.max(to);
    }

    plan.pipe_folder_rules.extend(folder_rules);

    if plan.pipes.is_empty() && plan.measurements.is_empty() {
        plan.warnings.push(t(
            "Keine fluidleitenden Rohre, Pumpen, Bänder oder Aufzüge im Blueprint gefunden.",
            "No fluid-carrying pipes, pumps, belts or lifts found in the blueprint.",
        ));
    }

    Ok(())
}

/// Gruppierung der Plan-Messungen in tatsächliche Mark-Wechsel (nur die, etwas zu tun haben).
pub fn changes(plan: &EditPlan) -> SbpResult<Vec<MarkChange>> {
    let mut groups: BTreeMap<(String, i32, i32), (i32, i32)> = BTreeMap::new();
    for measurement in &plan.pipes {
        if measurement.mark != measurement.target_mark {
            let entry = groups
                .entry((measurement.family_key.clone(), measurement.mark, measurement.target_mark))
                .or_insert((0, 0));
            entry.0 += 1;
            entry.1 += measurement.units;
        }
    }

    let mut result = Vec::new();
    for ((key, from, to), (objects, units)) in groups {
        result.push((pipes::family_by_key(&key)?, from, to, objects, units));
    }
    Ok(result)
}

/// Länge eines Rohres aus den Stützpunkten der Spline (cm → m) – so wie das Spiel rechnet:
/// gerade Abschnitte (Ein- und Aus-Tangente gleich) als Gerade, gekrümmte Abschnitte als
/// Bogenlänge der kubischen Hermite-Kurve durch `LeaveTangent` und `ArriveTangent`.
/// Deshalb kosten auch Bögen in der Leitung Material, nicht nur die gerade Luftlinie.
fn spline_meters(body: &ObjectBody, instance_name: &str, warnings: &mut Vec<String>) -> f64 {
    let points = body.spline_points();

    if points.len() < 2 {
        warnings.push(t(
            &format!(
                "Rohr {}: keine Stützpunkte gefunden – Kosten nach 0 m gerechnet.",
                short_name(instance_name)
            ),
            &format!(
                "Pipe {}: no spline points found – cost computed from 0 m.",
                short_name(instance_name)
            ),
        ));
        return 0.0;
    }

    let mut centimeters = 0.0;
    for pair in points.windows(2) {
        let from = &pair[0];
        let to = &pair[1];
        let chord = from.location.distance_to(&to.location);

        if from
            .arrive_tangent
            .distance_to(&from.leave_tangent)
            <= straight_tangent_tolerance(chord)
        {
            centimeters += chord;
            continue;
        }

        centimeters += hermite_arc_centimeters(from, to);
    }

    centimeters / 100.0
}

/// Bogenlänge eines Spline-Abschnitts: kubische Hermite-Kurve (Unreal-Art) zwischen zwei
/// Stützpunkten, numerisch in 400 Schritten abgetastet. Eine gerade Strecke mit passenden
/// Tangenten kommt dabei exakt auf die Sehnlänge hinaus.
fn hermite_arc_centimeters(
    from: &SplinePoint,
    to: &SplinePoint,
) -> f64 {
    const STEPS: i32 = 400;

    let mut arc = 0.0;
    let mut previous = from.location;

    for step in 1..=STEPS {
        let t = step as f64 / STEPS as f64;
        let t2 = t * t;
        let t3 = t2 * t;

        let here = from.location * (2.0 * t3 - 3.0 * t2 + 1.0)
            + from.leave_tangent * (t3 - 2.0 * t2 + t)
            + to.location * (-2.0 * t3 + 3.0 * t2)
            + to.arrive_tangent * (t3 - t2);

        arc += here.distance_to(&previous);
        previous = here;
    }

    arc
}

/// Ab wann Ein- und Aus-Tangente eines Stützpunkts als "gerade" gelten (skaliert mit der Abschnittslänge).
fn straight_tangent_tolerance(chord: f64) -> f64 {
    1e-4_f64.max(chord * 1e-9)
}

// --------------------------------------------------------------- Kosten

/// Passt die Materialmengen im Header an die neuen Rohr- und Pumpenstufen an.
/// Rohre wachsen mit der Länge (4 m je Kostenabschnitt), Pumpen kosten fest je gebautem Objekt.
/// Fehlt ein Material im Header, wird es ergänzt; zu kleine Posten werden nicht ins Negative
/// gerechnet (Warnung), weil die Wiki-Kosten eine Näherung sind.
pub fn apply_cost(bp: &mut Blueprint, plan: &mut EditPlan) -> SbpResult<()> {
    let changes: Vec<PipeChange> = plan.pipe_changes.clone();

    for change in &changes {
        let from = pipes::cost_vector(&change.family_key, change.from)?;
        let to = pipes::cost_vector(&change.family_key, change.to)?;

        let factor = if change.family_key == "PipelinePump" {
            change.objects
        } else {
            change.units
        };
        if factor == 0 {
            continue;
        }

        let mut tokens: BTreeSet<String> = BTreeSet::new();
        for (token, _) in &from {
            tokens.insert(token.clone());
        }
        for (token, _) in &to {
            tokens.insert(token.clone());
        }

        for token in &tokens {
            let old_size: i32 = from.iter().find(|(name, _)| name == token).map(|(_, size)| *size).unwrap_or(0);
            let new_size: i32 = to.iter().find(|(name, _)| name == token).map(|(_, size)| *size).unwrap_or(0);
            let expected = new_size - old_size;

            let delta = expected * factor;
            if delta == 0 {
                continue;
            }

            let entry = find_ingredient(bp, token);

            if delta > 0 {
                let index = match entry {
                    Some(index) => index,
                    None => {
                        add_ingredient(bp, pipes::ingredient_path(token))?;
                        bp.ingredients.len() - 1
                    }
                };
                if entry.is_none() {
                    plan.warnings.push(t(
                        &format!(
                            "{token}: neuer Posten im Header ({delta} für {} Mk{}→Mk{}).",
                            change.label, change.from, change.to
                        ),
                        &format!(
                            "{token}: new entry in the header ({delta} for {} Mk{}→Mk{}).",
                            change.label, change.from, change.to
                        ),
                    ));
                }
                bp.ingredients[index].quantity += delta;
            } else {
                let index = match entry {
                    None => {
                        plan.warnings.push(t(
                            &format!(
                                "{token}: kein Posten im Header – {} weniger für {} Mk{}→Mk{} nicht abziehbar.",
                                -delta,
                                change.label,
                                change.from,
                                change.to
                            ),
                            &format!(
                                "{token}: no entry in the header – {} fewer for {} Mk{}→Mk{} cannot be deducted.",
                                -delta,
                                change.label,
                                change.from,
                                change.to
                            ),
                        ));
                        continue;
                    }
                    Some(index) => index,
                };

                let available = bp.ingredients[index].quantity;
                let take = (-delta).min(available);
                if take < -delta {
                    plan.warnings.push(t(
                        &format!(
                            "{token}: {} erwartet, im Header stehen nur {available} – {take} abgezogen.",
                            -delta
                        ),
                        &format!(
                            "{token}: {} expected, the header holds only {available} – deducted {take}.",
                            -delta
                        ),
                    ));
                }

                bp.ingredients[index].quantity -= take;
            }

            plan.cost_moves.push(CostMove {
                from_mk: change.from,
                to_mk: change.to,
                descriptor: token.clone(),
                units: delta.abs(),
            });
        }
    }

    bp.ingredients.retain(|entry| entry.quantity != 0);
    Ok(())
}

fn find_ingredient(bp: &Blueprint, descriptor: &str) -> Option<usize> {
    bp.ingredients
        .iter()
        .position(|entry| entry.class_path.text.contains(descriptor))
}

fn add_ingredient(bp: &mut Blueprint, path: String) -> SbpResult<()> {
    let mut out = BinOut::new();
    out.fstring(&path);
    bp.ingredients.push(IngredientEntry {
        level_path: RawString::empty(),
        class_path: RawString {
            raw: out.into_vec(),
            text: path,
        },
        quantity: 0,
    });
    Ok(())
}

// --------------------------------------------------------------- Rezepte

/// Rezeptliste des Headers auf die neuen Rohr-/Pumpenstufen setzen (Duplikate verschmelzen).
pub fn rewrite_recipes(bp: &mut Blueprint, plan: &EditPlan) -> RecipeEdit {
    let mut seen: Vec<String> = Vec::new();
    let mut kept: Vec<RecipeEntry> = Vec::new();
    let mut changed = 0;

    let original = std::mem::take(&mut bp.recipes);
    let original_count = original.len() as i32;
    for mut entry in original {
        let path = entry.class_path.text.clone();
        let updated = map_text(&path, plan);

        if updated != path {
            changed += 1;
        }

        if seen.iter().any(|seen| seen == &updated) {
            continue;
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

// --------------------------------------------------------------- Umbenennen

/// Setzt alle Rohr- und Pumpennamen im Body um (Klassen-, Instanz- und Rezeptpfade in Kopfzeilen
/// und Properties) und zieht alle Größenfelder nach. Gibt die Anzahl umbenannter Strings zurück.
pub fn rename(bp: &mut Blueprint, plan: &mut EditPlan) -> SbpResult<i32> {
    if plan.pipe_renames.is_empty() {
        return Ok(0);
    }

    bp.parse_body()?;
    let (sites, size_fields) = bp.scan_body_strings();

    let mut string_edits: Vec<ByteEdit> = Vec::new();
    let mut blob_delta = vec![0i32; bp.objects.len()];
    let mut header_delta = 0i32;
    let mut renamed = 0i32;

    for site in &sites {
        let mapped = map_text(site.text(), plan);
        if mapped == site.text() {
            continue;
        }

        let old_raw = site.raw.raw.clone();
        let new_raw = encode_fstring(&mapped, site.utf16());

        if encode_fstring(site.text(), site.utf16()).len() != old_raw.len() {
            return Err(SbpError::with(
                t(
                    &format!(
                        "String bei Offset {} ('{}') lässt sich nicht byte-genau neu schreiben.",
                        site.offset,
                        truncate(site.text(), 60)
                    ),
                    &format!(
                        "The string at offset {} ('{}') cannot be rewritten byte-exactly.",
                        site.offset,
                        truncate(site.text(), 60)
                    ),
                ),
                t(
                    "Der String in der Datei weicht von seiner eigenen Textschreibweise ab (Sonderzeichen oder \
                     eine ungewöhnliche Kodierung). Ohne exakte Längenangabe würden alle Größenfelder des \
                     Bodies falsch, deshalb wird diese Datei nicht umgestellt.",
                    "The string in the file differs from its own textual spelling (special characters or an \
                     unusual encoding). Without an exact length all size fields of the body would be wrong, \
                     so this file is not converted.",
                ),
            ));
        }

        string_edits.push(ByteEdit {
            offset: site.offset,
            old_length: old_raw.len(),
            new: new_raw.clone(),
        });
        renamed += 1;

        let delta = new_raw.len() as i32 - old_raw.len() as i32;
        if delta == 0 {
            continue;
        }

        let blob_index = blob_index_containing(bp, site.offset);
        if blob_index >= 0 {
            blob_delta[blob_index as usize] += delta;
        } else {
            header_delta += delta;
        }
    }

    check_coverage(&bp.body, &sites, plan)?;

    let mut edits: Vec<ByteEdit> = string_edits.clone();
    let all_objects_delta: i32 = blob_delta.iter().sum();

    for field in &size_fields {
        let mut delta = 0i32;
        for edit in &string_edits {
            if edit.offset >= field.start && edit.offset + edit.old_length <= field.start + field.size as usize {
                delta += edit.new.len() as i32 - edit.old_length as i32;
            }
        }

        if delta != 0 {
            edits.push(ByteEdit {
                offset: field.offset,
                old_length: 4,
                new: (field.size + delta).to_le_bytes().to_vec(),
            });
        }
    }

    for (i, record) in bp.objects.iter().enumerate() {
        if blob_delta[i] != 0 {
            edits.push(ByteEdit {
                offset: record.blob_size_offset,
                old_length: 4,
                new: (record.blob_size as i32 + blob_delta[i]).to_le_bytes().to_vec(),
            });
        }
    }

    if all_objects_delta != 0 {
        edits.push(ByteEdit {
            offset: bp.all_objects_size_offset,
            old_length: 4,
            new: (bp.all_objects_size + all_objects_delta).to_le_bytes().to_vec(),
        });
    }

    if header_delta != 0 {
        edits.push(ByteEdit {
            offset: bp.object_headers_size_offset,
            old_length: 4,
            new: (bp.object_headers_size + header_delta).to_le_bytes().to_vec(),
        });
    }

    let total_delta = header_delta + all_objects_delta;
    if total_delta != 0 {
        edits.push(ByteEdit {
            offset: bp.body_full_size_offset,
            old_length: 4,
            new: (bp.body_full_size + total_delta).to_le_bytes().to_vec(),
        });
    }

    bp.body = rebuild(&std::mem::take(&mut bp.body), &edits)?;

    // Nachkontrollieren: dieselben Größenfelder, die das Spiel liest, müssen wieder passen.
    bp.parse_body()?;
    let (_clean, problems) = bp.validate_bodies();

    if !problems.is_empty() {
        let detail = problems.iter().take(6).map(|p| format!("  {p}")).collect::<Vec<_>>().join("\n");
        return Err(SbpError::with(
            t(
                &format!(
                    "Nach der Rohr-Umbenennung lassen sich {} Objektblöcke nicht lesen.",
                    problems.len()
                ),
                &format!(
                    "After the pipe rename, {} object blocks cannot be read.",
                    problems.len()
                ),
            ),
            t(
                &format!(
                    "Jede Umbenennung ändert die Stringlänge und damit alle umschließenden Größenfelder. \
                     Die Gegenprobe mit demselben Parser hat gezeigt, dass mindestens ein Block danach nicht \
                     mehr byte-genau passt. Die Datei bleibt unverändert; die Ursache ist meist ein Bereich, \
                     den der Parser nicht vollständig beschreibt.\n{}",
                    detail.trim_start()
                ),
                &format!(
                    "Every rename changes a string length and with it all enclosing size fields. The re-check \
                     with the same parser showed that at least one block no longer fits byte-exactly. The \
                     file stays unchanged; the cause is usually a region the parser does not describe fully.\n{}",
                    detail.trim_start()
                ),
            ),
        ));
    }

    plan.renamed_pipe_strings = renamed;
    Ok(renamed)
}

/// Sicherheitsnetz: jeder Vorkommen eines umzubennennenden Tokens im Body muss zu einem vom Parser
/// aufgezählten String gehören. Liegt ein Vorkommen in einem Bereich, den der Parser nur übersprungen
/// hat, wäre die Umbenennung unvollständig – dann wird abgelehnt, statt ein halbfertiges Blueprint
/// zu schreiben.
fn check_coverage(body: &[u8], sites: &[StringSite], plan: &EditPlan) -> SbpResult<()> {
    let mut needles: Vec<String> = Vec::new();

    for token in plan.pipe_renames.keys() {
        needles.push(token.clone());
    }

    for (family, from, _to) in &plan.pipe_folder_rules {
        let folder = if *from == pipes::MIN_MARK {
            family.folder_mk1
        } else {
            family.folder_mk2
        };
        let class = if *from == pipes::MIN_MARK {
            family.class_mk1
        } else {
            family.class_mk2
        };
        needles.push(format!("/{folder}/{class}."));
    }

    let covered: Vec<(usize, usize)> = sites
        .iter()
        .map(|site| (site.payload_start(), site.payload_start() + site.payload_length()))
        .collect();

    let mut stray: Vec<String> = Vec::new();

    for needle in &needles {
        let identifier_only = needle.chars().all(pipes::is_identifier_char);

        for offset in find_occurrences(body, needle) {
            if identifier_only && !is_whole_identifier(body, offset, needle.len()) {
                continue;
            }

            let end = offset
                + if matches_utf16(body, offset, needle) {
                    needle.len() * 2
                } else {
                    needle.len()
                };
            if covered.iter().any(|(start, end_of_range)| *start <= offset && end <= *end_of_range) {
                continue;
            }

            stray.push(format!("Offset {offset}: {}", truncate(needle, 60)));
            // Die Suche endet nach sechs Funden: die Meldung soll kurz bleiben. Anders als die
            // C#-Fassung (die dort mit `return` abbricht und die Prüfung damit stillschweigend
            // vorbeilässt) wird auch nach der Grenze berichtet – ein Teilumbau bleibt ausgeschlossen.
            if stray.len() >= 6 {
                break;
            }
        }

        if stray.len() >= 6 {
            break;
        }
    }

    if !stray.is_empty() {
        let detail = stray.iter().map(|s| format!("  {s}")).collect::<Vec<_>>().join("\n");
        return Err(SbpError::with(
            t(
                &format!("{} Rohr-Namen liegen außerhalb der lesbaren Strings.", stray.len()),
                &format!("{} pipe names lie outside the readable strings.", stray.len()),
            ),
            t(
                &format!(
                    "Dieser Blueprint enthält Rohr-Namen in einem Bereich, den der Parser nicht als String \
                     erkennt (z. B. in einem unverstandenen Property-Block). Eine teilweise Umbenennung würde \
                     das Blueprint beschädigen, deshalb wird es unverändert gelassen. Ohne die Option --pipes \
                     bleibt das Blueprint ohnehin unberührt.\n{}",
                    detail.trim_start()
                ),
                &format!(
                    "This blueprint contains pipe names in a region the parser does not read as a string \
                     (for example inside a property block it did not understand). A partial rename would \
                     damage the blueprint, so it is left unchanged. Without the --pipes option the blueprint \
                     is not touched anyway.\n{}",
                    detail.trim_start()
                ),
            ),
        ));
    }

    Ok(())
}

/// Findet Vorkommen eines Textes in ANSI- und UTF-16-Kodierung.
fn find_occurrences(data: &[u8], text: &str) -> Vec<usize> {
    let mut hits: Vec<usize> = Vec::new();

    for i in 0..data.len() {
        if matches_ascii(data, i, text) || matches_utf16(data, i, text) {
            hits.push(i);
        }
    }

    hits
}

fn is_whole_identifier(data: &[u8], offset: usize, length: usize) -> bool {
    let left_ok = offset == 0 || !is_identifier_byte(data[offset - 1]);
    let right_ok = offset + length >= data.len() || !is_identifier_byte(data[offset + length]);
    left_ok && right_ok
}

fn is_identifier_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_'
}

// --------------------------------------------------------------- Body neu bauen

/// Ein Einsatz im Body: alte Byteanzahl an einer Stelle, neue Bytes dafür.
#[derive(Clone, Debug)]
struct ByteEdit {
    offset: usize,
    old_length: usize,
    new: Vec<u8>,
}

/// Setzt den Body aus den Einsätzen neu zusammen (Offsets steigend, keine Überlappung).
fn rebuild(body: &[u8], edits: &[ByteEdit]) -> SbpResult<Vec<u8>> {
    let mut edits = edits.to_vec();
    edits.sort_by_key(|edit| edit.offset);

    // Die Einsätze dürfen den Body kürzer machen (Abwärtsumbau: Mk2-Namen sind länger als Mk1-Namen).
    // Nur wenn dabei die Bodylänge ins Negative rutschte, wäre etwas grundlegend falsch.
    let total: i64 = edits.iter().map(|edit| edit.new.len() as i64 - edit.old_length as i64).sum();
    if body.len() as i64 + total < 0 {
        return Err(rebuild_conflict(edits.first().map(|edit| edit.offset).unwrap_or(0)));
    }

    let mut result = vec![0u8; (body.len() as i64 + total) as usize];

    let mut source = 0usize;
    let mut target = 0usize;

    for edit in &edits {
        if edit.offset < source {
            return Err(rebuild_conflict(edit.offset));
        }

        if edit.offset > source {
            result[target..target + edit.offset - source].copy_from_slice(&body[source..edit.offset]);
            target += edit.offset - source;
        }

        result[target..target + edit.new.len()].copy_from_slice(&edit.new);
        target += edit.new.len();
        source = edit.offset + edit.old_length;
    }

    if body.len() > source {
        result[target..].copy_from_slice(&body[source..]);
    }

    Ok(result)
}

fn rebuild_conflict(offset: usize) -> SbpError {
    SbpError::with(
        t(
            &format!("Umbaukonflikt bei Offset {offset}: Bereiche überschneiden sich."),
            &format!("Rebuild conflict at offset {offset}: ranges overlap."),
        ),
        t(
            "Zwei Änderungen wollen dieselben Bytes schreiben. Das deutet auf ein Größenfeld, das \
             innerhalb eines Strings liegt – ein Muster, das dieses Werkzeug nicht sicher umbauen kann.",
            "Two changes want to write the same bytes. That points to a size field inside a string – \
             a pattern this tool cannot rebuild safely.",
        ),
    )
}

fn blob_index_containing(bp: &Blueprint, offset: usize) -> i32 {
    let mut low = 0isize;
    let mut high = bp.objects.len() as isize - 1;

    while low <= high {
        let mid = (low + high) / 2;
        let record = &bp.objects[mid as usize];

        if offset < record.blob_offset {
            high = mid - 1;
        } else if offset >= record.blob_offset + record.blob_size {
            low = mid + 1;
        } else {
            return mid as i32;
        }
    }

    -1
}

// --------------------------------------------------------------- Hilfen

/// Ordner- und Token-Umbenennung eines Textes gemäß Plan.
pub fn map_text(text: &str, plan: &EditPlan) -> String {
    let mut mapped = text.to_string();

    for (family, from, to) in &plan.pipe_folder_rules {
        mapped = pipes::rename_folders_in(&mapped, family, *from, *to);
    }

    pipes::rename_tokens_in(&mapped, &plan.pipe_renames)
}

pub fn encode_fstring(text: &str, as_utf16: bool) -> Vec<u8> {
    let mut buffer = BinOut::new();

    if as_utf16 {
        // Die Länge zählt UTF-16-Einheiten (wie C# `text.Length`), nicht Bytes.
        let units: Vec<u16> = text.encode_utf16().collect();
        buffer.i32(-((units.len() + 1) as i32));
        for unit in &units {
            buffer.u16(*unit);
        }
        buffer.u16(0);
    } else {
        buffer.fstring(text);
    }

    buffer.into_vec()
}

fn fresh_string(text: &str) -> RawString {
    let mut buffer = BinOut::new();
    buffer.fstring(text);
    RawString {
        raw: buffer.into_vec(),
        text: text.to_string(),
    }
}

pub fn truncate(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        text.to_string()
    } else {
        let taken: String = text.chars().take(max).collect();
        format!("{taken}…")
    }
}

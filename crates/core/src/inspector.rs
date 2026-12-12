use std::collections::BTreeMap;

use crate::belts;
use crate::blueprint::Blueprint;
use crate::locale::t;
use crate::pipes::{self, PipeFamily};
use crate::plan::EditPlan;

/// Kenzzahlen eines Blueprints: Objekte, Bänder und Aufzüge nach Mark-Stufe, Body-Größe.
/// Kommandozeile, Oberfläche und Stapelverarbeitung lesen alle Zahlen aus dieser einen Stelle.
/// `Clone`, damit die Oberfläche ausgewählte Blueprints für den Durchlauf mitnehmen kann,
/// ohne ihre eigene Vorratsliste zu verlieren.
#[derive(Clone, Debug, Default)]
pub struct BlueprintSummary {
    pub source_path: String,

    pub object_count: usize,
    pub actor_count: usize,
    pub component_count: usize,
    pub body_bytes: usize,
    pub chunk_count: usize,
    pub object_headers_size: i32,
    pub ingredient_units: i32,
    pub recipe_count: usize,

    /// Häufigste Klassen des Blueprints, z. B. "Mixer: 4".
    pub class_census: BTreeMap<String, i32>,

    /// Anzahl Bänder je Mark-Stufe.
    pub belts_by_mark: BTreeMap<i32, i32>,

    /// Anzahl Aufzüge je Mark-Stufe.
    pub lifts_by_mark: BTreeMap<i32, i32>,

    /// Anzahl fluidleitende Rohre (Mk1/Mk2, mit und ohne Flußanzeige) je Mark-Stufe.
    pub pipes_by_mark: BTreeMap<i32, i32>,

    /// Anzahl Rohrpumpen je Mark-Stufe.
    pub pumps_by_mark: BTreeMap<i32, i32>,
}

impl BlueprintSummary {
    pub fn belt_count(&self) -> i32 {
        self.belts_by_mark.values().sum()
    }
    pub fn lift_count(&self) -> i32 {
        self.lifts_by_mark.values().sum()
    }
    pub fn pipe_count(&self) -> i32 {
        self.pipes_by_mark.values().sum()
    }
    pub fn pump_count(&self) -> i32 {
        self.pumps_by_mark.values().sum()
    }

    /// Höchste im Blueprint vorhandene Stufe (Bänder, Aufzüge, Rohre, Pumpen), 0 wenn keine.
    pub fn max_mk(&self) -> i32 {
        let mut max = 0;
        for mk in self.belts_by_mark.keys() {
            max = max.max(*mk);
        }
        for mk in self.lifts_by_mark.keys() {
            max = max.max(*mk);
        }
        for mk in self.pipes_by_mark.keys() {
            max = max.max(*mk);
        }
        for mk in self.pumps_by_mark.keys() {
            max = max.max(*mk);
        }
        max
    }

    /// Zielstufe nach `delta`, begrenzt auf das, was im Blueprint vorkommt:
    /// Bänder und Aufzüge enden bei Mk6, Rohre und Pumpen bei Mk2.
    pub fn clamp_target(&self, delta: i32) -> i32 {
        let cap = if self.belt_count() + self.lift_count() > 0 {
            belts::MAX_MARK
        } else {
            pipes::MAX_MARK
        };
        (self.max_mk() + delta).clamp(belts::MIN_MARK, cap)
    }

    pub fn belt_census_text(&self) -> String {
        format_census(&self.belts_by_mark)
    }
    pub fn lift_census_text(&self) -> String {
        format_census(&self.lifts_by_mark)
    }
    pub fn pipe_census_text(&self) -> String {
        format_census(&self.pipes_by_mark)
    }
    pub fn pump_census_text(&self) -> String {
        format_census(&self.pumps_by_mark)
    }

    /// Einzeile für Protokolle und Statusanzeigen.
    pub fn text(&self) -> String {
        t(
            &format!(
                "Objekte {} ({} Aktoren, {} Komponenten), \
                 Bänder {}, Aufzüge {}, Rohre {}, Pumpen {}, \
                 Objektkopf {} Bytes",
                self.object_count,
                self.actor_count,
                self.component_count,
                self.belt_count(),
                self.lift_count(),
                self.pipe_count(),
                self.pump_count(),
                self.object_headers_size
            ),
            &format!(
                "Objects {} ({} actors, {} components), \
                 belts {}, lifts {}, pipes {}, pumps {}, \
                 object header {} Bytes",
                self.object_count,
                self.actor_count,
                self.component_count,
                self.belt_count(),
                self.lift_count(),
                self.pipe_count(),
                self.pump_count(),
                self.object_headers_size
            ),
        )
    }
}

fn format_census(census: &BTreeMap<i32, i32>) -> String {
    if census.is_empty() {
        return t("keine", "none");
    }
    census
        .iter()
        .map(|(mk, count)| format!("Mk{mk}×{count}"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// Zählt die Objekte eines geladenen Blueprints – ohne ihn zu verändern.
pub fn summarize(blueprint: &Blueprint) -> BlueprintSummary {
    let mut summary = BlueprintSummary {
        source_path: blueprint.source_path.clone(),
        object_count: blueprint.objects.len(),
        body_bytes: blueprint.body.len(),
        chunk_count: blueprint.chunk_count,
        object_headers_size: blueprint.object_headers_size,
        ingredient_units: blueprint.ingredients.iter().map(|entry| entry.quantity).sum(),
        recipe_count: blueprint.recipes.len(),
        ..BlueprintSummary::default()
    };

    for record in &blueprint.objects {
        if record.is_actor {
            summary.actor_count += 1;
        } else {
            summary.component_count += 1;
        }

        let mut label = if record.is_actor {
            belts::last_path_element(&record.type_path)
        } else {
            t("Komponente", "Component")
        };
        if let Some(cut) = label.find('.') {
            label = label[..cut].to_string();
        }
        *summary.class_census.entry(label).or_insert(0) += 1;

        let pipe: Option<(PipeFamily, i32)> = pipes::find_family(&record.type_path);

        if let Some((family, mark)) = pipe {
            let census = if family.key == "PipelinePump" {
                &mut summary.pumps_by_mark
            } else {
                &mut summary.pipes_by_mark
            };
            *census.entry(mark).or_insert(0) += 1;
            continue;
        }

        let kind = belts::class_kind(&record.type_path);
        let mk = belts::class_mark(&record.type_path);
        if kind.is_none() || mk == 0 {
            continue;
        }

        let census = if kind == Some("Belt") {
            &mut summary.belts_by_mark
        } else {
            &mut summary.lifts_by_mark
        };
        *census.entry(mk).or_insert(0) += 1;
    }

    summary
}

/// Aktionstext einer Bearbeitung, z. B. "Mk5→Mk6, Mk6→Mk6".
pub fn describe_targets(plan: &EditPlan) -> String {
    if plan.targets.is_empty() && plan.pipe_changes.is_empty() {
        return t(
            "keine Bänder, Aufzüge, Rohre oder Pumpen",
            "no belts, lifts, pipes or pumps",
        );
    }

    let mut parts: Vec<String> = plan
        .targets
        .sorted()
        .into_iter()
        .map(|(key, value)| format!("{key}→Mk{value}"))
        .collect();
    for change in &plan.pipe_changes {
        parts.push(format!("{} Mk{}→Mk{}", change.label, change.from, change.to));
    }
    parts.join(", ")
}

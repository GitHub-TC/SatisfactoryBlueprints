use std::collections::BTreeMap;

use crate::locale::t;
use crate::pipes::PipeFamily;

/// Ein vermessenes Förderband oder ein Aufzug (Höhe bzw. Spline-Länge in Metern).
#[derive(Clone, Debug)]
pub struct Measurement {
    pub instance_name: String,
    pub kind: String,
    pub mk: i32,
    pub target_mk: i32,
    pub meters: f64,
    pub meters_source: String,
    pub units: i32,
}

/// Änderung der Materialmenge einer Mark-Stufe im Blueprint-Header (positiv = mehr, negativ = weniger).
#[derive(Clone, Copy, Debug)]
pub struct TierShift {
    pub mk: i32,
    pub units: i32,
}

/// Tatsächlich verschobene Materialmenge von einer Mark-Stufe auf eine andere.
#[derive(Clone, Debug)]
pub struct CostMove {
    pub from_mk: i32,
    pub to_mk: i32,
    pub descriptor: String,
    pub units: i32,
}

/// Ein vermessenes Rohr (Länge in m) oder eine Pumpe (Länge 0, feste Kosten je gebaute Pumpe).
#[derive(Clone, Debug)]
pub struct PipeMeasurement {
    pub instance_name: String,
    pub family_key: String,
    pub label: String,
    pub mark: i32,
    pub target_mark: i32,
    pub meters: f64,
    pub units: i32,
}

/// Wie viele Objekte einer Familie von welcher Mark-Stufe auf welche andere wechseln.
#[derive(Clone, Debug)]
pub struct PipeChange {
    pub family_key: String,
    pub label: String,
    pub from: i32,
    pub to: i32,
    pub objects: i32,
    pub units: i32,
}

/// Was eine Bearbeitung tut: Messungen, Stufenverschiebungen, Kostenänderungen, Warnungen.
#[derive(Clone, Debug)]
pub struct EditPlan {
    pub delta: i32,
    pub keep_cost: bool,
    /// Rohre und Pumpen mit umstellen (Standard) oder unberührt lassen.
    pub convert_pipes: bool,

    pub measurements: Vec<Measurement>,
    pub shifts: Vec<TierShift>,
    pub cost_moves: Vec<CostMove>,
    pub warnings: Vec<String>,

    // Rohre und Pumpen (eigener Mechanismus, weil die Klassennamen ihre Länge ändern).
    pub pipes: Vec<PipeMeasurement>,
    pub pipe_changes: Vec<PipeChange>,
    pub pipe_folder_rules: Vec<(PipeFamily, i32, i32)>,
    /// Umbenennungstabelle: alter Klassen-/Instanztext → neuer Text.
    pub pipe_renames: BTreeMap<String, String>,
    pub untouched_pipe_parts: BTreeMap<String, i32>,
    pub renamed_pipe_strings: i32,

    /// Mark-Stufe, auf die ein Objekt gehoben wird; Schlüssel z. B. "Belt5" oder "Lift6".
    pub targets: TargetMap,

    /// Gefundene Klass-Token im Body, Schlüssel z. B. "Belt Mk5 -> Mk6".
    pub token_hits: BTreeMap<String, i32>,

    pub max_mk: i32,
}

impl EditPlan {
    pub fn new(delta: i32, keep_cost: bool, convert_pipes: bool) -> Self {
        Self {
            delta,
            keep_cost,
            convert_pipes,
            measurements: Vec::new(),
            shifts: Vec::new(),
            cost_moves: Vec::new(),
            warnings: Vec::new(),
            pipes: Vec::new(),
            pipe_changes: Vec::new(),
            pipe_folder_rules: Vec::new(),
            pipe_renames: BTreeMap::new(),
            untouched_pipe_parts: BTreeMap::new(),
            renamed_pipe_strings: 0,
            targets: TargetMap::default(),
            token_hits: BTreeMap::new(),
            max_mk: 0,
        }
    }
}

/// Ziel-Stufen je Klasse (Schlüssel „Belt5“, „Lift2“ …). Die Einträge behalten die Reihenfolge,
/// in der die Objekte im Blueprint vorkamen – genau wie das `Dictionary` der C#-Fassung.
#[derive(Clone, Debug, Default)]
pub struct TargetMap {
    entries: Vec<(String, i32)>,
}

impl TargetMap {
    pub fn insert(&mut self, key: String, value: i32) {
        match self.entries.iter_mut().find(|(known, _)| *known == key) {
            Some(entry) => entry.1 = value,
            None => self.entries.push((key, value)),
        }
    }

    pub fn get(&self, key: &str) -> Option<i32> {
        self.entries.iter().find(|(known, _)| *known == key).map(|(_, value)| *value)
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn iter(&self) -> std::slice::Iter<'_, (String, i32)> {
        self.entries.iter()
    }

    /// Nach Schlüssel sortiert, wie `OrderBy(entry => entry.Key)` in der C#-Fassung.
    pub fn sorted(&self) -> Vec<(String, i32)> {
        let mut sorted = self.entries.clone();
        sorted.sort_by(|left, right| left.0.cmp(&right.0));
        sorted
    }
}

/// Was die Rezeptliste verändert hat: geänderte Stufen und weggefallene Duplikate getrennt.
#[derive(Clone, Copy, Debug)]
pub struct RecipeEdit {
    pub changed: i32,
    pub merged: i32,
    pub total: i32,
}

impl RecipeEdit {
    pub fn text(&self) -> String {
        if self.merged > 0 {
            t(
                &format!("{} geändert, {} zusammengeführt", self.changed, self.merged),
                &format!("{} changed, {} merged", self.changed, self.merged),
            )
        } else {
            t(&format!("{} geändert", self.changed), &format!("{} changed", self.changed))
        }
    }
}

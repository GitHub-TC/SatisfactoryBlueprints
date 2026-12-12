use std::fmt;

#[derive(Clone, Copy, Debug, Default)]
pub struct Vector3f {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl fmt::Display for Vector3f {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}, {}, {}", trim3(self.x as f64), trim3(self.y as f64), trim3(self.z as f64))
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Quaternion4f {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}

impl fmt::Display for Quaternion4f {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}, {}, {}, {}", trim4(self.x as f64), trim4(self.y as f64), trim4(self.z as f64), trim4(self.w as f64))
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Vector3d {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Vector3d {
    pub fn length(&self) -> f64 {
        (self.x * self.x + self.y * self.y + self.z * self.z).sqrt()
    }

    pub fn distance_to(&self, other: &Vector3d) -> f64 {
        (*self - *other).length()
    }
}

impl std::ops::Add for Vector3d {
    type Output = Vector3d;
    fn add(self, o: Vector3d) -> Vector3d { Vector3d { x: self.x + o.x, y: self.y + o.y, z: self.z + o.z } }
}

impl std::ops::Sub for Vector3d {
    type Output = Vector3d;
    fn sub(self, o: Vector3d) -> Vector3d { Vector3d { x: self.x - o.x, y: self.y - o.y, z: self.z - o.z } }
}

impl std::ops::Mul<f64> for Vector3d {
    type Output = Vector3d;
    fn mul(self, k: f64) -> Vector3d { Vector3d { x: self.x * k, y: self.y * k, z: self.z * k } }
}

impl fmt::Display for Vector3d {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}, {}, {}", trim3(self.x), trim3(self.y), trim3(self.z))
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Vector4d {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub w: f64,
}

impl Vector4d {
    pub fn length(&self) -> f64 {
        (self.x * self.x + self.y * self.y + self.z * self.z).sqrt()
    }
}

impl fmt::Display for Vector4d {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}, {}, {}, {}", trim3(self.x), trim3(self.y), trim3(self.z), trim3(self.w))
    }
}

/// Aus den Objekt-Eigenschaften gewonnenes Maß eines Förderbandes / Aufzugs.
#[derive(Clone, Debug)]
pub struct BuildableGeometry {
    pub instance_name: String,
    /// "Belt" | "Lift"
    pub kind: &'static str,
    pub mk: i32,
    /// Belt: Spline-Länge in Metern, Lift: Höhe in Metern.
    pub meters: f64,
    /// Anzahl Baumaterial-Einheiten pro Materialart (Wiki-Kostenregel).
    pub cost_items: i32,
    pub geometry_measured: bool,
    pub points: Vec<Vector3d>,
}

/// Wie C# `{value:0.###}`: maximal drei Nachkommastellen, ohne nachgestellte Nullen.
pub fn trim3(v: f64) -> String {
    crate::locale::compact(v, 3)
}

/// Wie C# `{value:0.####}`.
pub fn trim4(v: f64) -> String {
    crate::locale::compact(v, 4)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn laenge_und_abstand() {
        let a = Vector3d { x: 1.0, y: 2.0, z: 2.0 };
        assert_eq!(a.length(), 3.0);

        let b = Vector3d { x: 1.0, y: 2.0, z: 4.0 };
        assert_eq!(a.distance_to(&b), 2.0);
        assert_eq!(b.distance_to(&a), 2.0);

        assert_eq!((a + b).z, 6.0);
        assert_eq!((b - a).z, 2.0);
        assert_eq!((a * 2.0).x, 2.0);

        // Ein Aufzug: die Länge zählt nur in der Ebene, die Höhe steckt in w.
        let lift = Vector4d { x: 0.0, y: 0.0, z: 1.5, w: 4.0 };
        assert_eq!(lift.length(), 1.5);
    }

    #[test]
    fn abgerundete_anzeige_ohne_ueberfluessige_nullen() {
        // Die Anzeige folgt dem globalen Dezimaltrennzeichen: Prüfraum sperrt und stellt Komma ein.
        let _halt = crate::locale::zugriff();

        assert_eq!(trim3(1234.0), "1234");
        assert_eq!(trim3(0.0), "0");
        assert_eq!(trim4(0.0), "0");
        assert_eq!(Vector3d { x: 1.0, y: -2.0, z: 3.0 }.to_string(), "1, -2, 3");
        assert_eq!(Vector3f { x: 0.0, y: 4.0, z: -8.0 }.to_string(), "0, 4, -8");
        assert_eq!(
            Quaternion4f { x: 0.0, y: 0.0, z: 0.0, w: 1.0 }.to_string(),
            "0, 0, 0, 1"
        );

        // Maximal drei (bzw. vier) Nachkommastellen.
        assert_eq!(trim3(1.0 / 8.0), "0,125");
        assert_eq!(trim4(1.0 / 16.0), "0,0625");

        // Das Dezimaltrennzeichen erscheint nur in Zahlen mit Nachkommastellen; die Vektorkomponenten
        // trennt die Anzeige immer mit „, “. Ganzzahlige Komponenten schreiben kein Trennzeichen.
        assert_eq!(Vector3d { x: 1.25, y: -2.0, z: 3.0 }.to_string(), "1,25, -2, 3");

        crate::locale::set_decimal_point('.');
        assert_eq!(trim3(1.0 / 8.0), "0.125");
        assert_eq!(Vector3d { x: 1.25, y: -2.0, z: 3.0 }.to_string(), "1.25, -2, 3");
        assert_eq!(Vector3d { x: 1.0, y: -2.0, z: 3.0 }.to_string(), "1, -2, 3");
    }
}

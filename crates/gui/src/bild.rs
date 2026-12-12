//! Bildnachweis der Oberfläche: die von egui gemalten Pixeln als BMP-Datei sichern.
//!
//! Hintergrund (auf diesem Rechner nachgemessen): der normale Bildschirmabgriff
//! (`Graphics.CopyFromScreen`) und `PrintWindow` liefern für die Fensterfläche dieses
//! Programms – und ebenso für die C#-Fassung – nur eine einfarbige Fläche, obwohl dasselbe
//! Fenster über UI-Automation vollständig bedienbar ist (194 Prüfungen der Rust-Suite).
//! Deshalb bittet die Oberfläche auf Verlangen (`--bild <pfad>`) egui selbst um einen
//! Abgriff ihrer Bildphase (`Context::request_screenshot`) und schreibt das Ergebnis hierhin.
//! Die Datei zeigt die Fensterfläche ohne Rahmenteile (Titelleiste, Knöpfe des Rahmens).

use std::io::Write;
use std::path::Path;

use egui::ColorImage;

/// Bild als unveränderte 24-Bit-BMP-Datei schreiben. BMP wird ohne Fremdabhangigkeit
/// geschrieben; Betrachter von Windows, GIMP und LibreOffice öffnen das Format unmittelbar.
pub fn write_bmp(path: &Path, image: &ColorImage) -> std::io::Result<()> {
    let mut datei = std::io::BufWriter::new(std::fs::File::create(path)?);
    datei.write_all(&bmp_bytes(image))?;
    datei.flush()
}

/// Die Bytes einer 24-Bit-BMP (unkomprimiert, Zeilen von unten nach oben, wie das Format es verlangt).
pub fn bmp_bytes(image: &ColorImage) -> Vec<u8> {
    let breite = image.width();
    let hoehe = image.height();
    let zeilenlaenge = (breite * 3).div_ceil(4) * 4;
    let bildgroesse = zeilenlaenge * hoehe;

    let mut bytes = Vec::with_capacity(54 + bildgroesse);

    bytes.extend_from_slice(b"BM");
    schiebe(&mut bytes, (54 + bildgroesse) as u32);
    schiebe(&mut bytes, 0);
    schiebe(&mut bytes, 54);
    schiebe(&mut bytes, 40);
    schiebe(&mut bytes, breite as u32);
    schiebe(&mut bytes, hoehe as u32);
    schiebe16(&mut bytes, 1);
    schiebe16(&mut bytes, 24);
    schiebe(&mut bytes, 0);
    schiebe(&mut bytes, bildgroesse as u32);
    schiebe(&mut bytes, 2_835); // 96 dpi in Pixel pro Meter
    schiebe(&mut bytes, 2_835);
    schiebe(&mut bytes, 0);
    schiebe(&mut bytes, 0);

    let mut zeile = vec![0u8; zeilenlaenge];
    for y in (0..hoehe).rev() {
        let grund = y * breite;
        for x in 0..breite {
            let farbe = image.pixels()[grund + x];
            zeile[x * 3] = farbe.b();
            zeile[x * 3 + 1] = farbe.g();
            zeile[x * 3 + 2] = farbe.r();
        }
        bytes.extend_from_slice(&zeile);
    }

    bytes
}

fn schiebe(bytes: &mut Vec<u8>, wert: u32) {
    bytes.extend_from_slice(&wert.to_le_bytes());
}

fn schiebe16(bytes: &mut Vec<u8>, wert: u16) {
    bytes.extend_from_slice(&wert.to_le_bytes());
}

#[cfg(test)]
mod tests {
    use super::bmp_bytes;
    use egui::{Color32, ColorImage};

    #[test]
    fn kopf_und_groesse_stimmen() {
        let bild = ColorImage::filled([3, 2], Color32::from_rgb(0x12, 0x16, 0x1C));
        let bytes = bmp_bytes(&bild);

        assert_eq!(&bytes[0..2], b"BM");
        assert_eq!(u32::from_le_bytes([bytes[2], bytes[3], bytes[4], bytes[5]]), 54 + 12 * 2);
        assert_eq!(u32::from_le_bytes([bytes[18], bytes[19], bytes[20], bytes[21]]), 3);
        assert_eq!(u32::from_le_bytes([bytes[22], bytes[23], bytes[24], bytes[25]]), 2);
        assert_eq!(u16::from_le_bytes([bytes[28], bytes[29]]), 24);
        // Die erste Datenzeile ist die untere Bildzeile: dort steht dieselbe Farbe wie oben.
        assert_eq!(&bytes[54..57], &[0x1C, 0x16, 0x12]);
        assert_eq!(bytes.len(), 54 + 12 * 2);
    }

    #[test]
    fn fueller_am_zeilenende() {
        let bild = ColorImage::filled([1, 1], Color32::from_rgb(0xFF, 0x80, 0x00));
        let bytes = bmp_bytes(&bild);
        assert_eq!(&bytes[54..57], &[0x00, 0x80, 0xFF]);
        assert_eq!(bytes[57], 0);
        assert_eq!(bytes.len(), 58);
    }

    #[test]
    fn zeilenfolgen_getrennt() {
        // oben dunkel, unten hell: die BMP muss die helle Zeile zuerst schreiben
        let pixels = vec![
            Color32::from_rgb(0x10, 0x10, 0x10),
            Color32::from_rgb(0x10, 0x10, 0x10),
            Color32::from_rgb(0xF0, 0xF0, 0xF0),
            Color32::from_rgb(0xF0, 0xF0, 0xF0),
        ];
        let bytes = bmp_bytes(&ColorImage::new([2, 2], pixels));
        // zwei Bildzeilen zu je 8 Bytes (6 Bytes Bild, 2 Bytes Fueller)
        assert_eq!(&bytes[54..60], &[0xF0, 0xF0, 0xF0, 0xF0, 0xF0, 0xF0]);
        assert_eq!(&bytes[60..62], &[0, 0]);
        assert_eq!(&bytes[62..68], &[0x10, 0x10, 0x10, 0x10, 0x10, 0x10]);
        assert_eq!(bytes.len(), 54 + 16);
    }
}

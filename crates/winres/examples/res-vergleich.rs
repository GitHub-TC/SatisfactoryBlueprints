//! Vergleich zweier `.res`-Datei: der eigenen Ausgabe und einer Ausgabedatei von `rc.exe`.
//!
//! Aufruf: `cargo run -p sbpupdowngrade-winres --example res-vergleich -- <eigene.res> <rc.exe.res>`
//!
//! Der Vergleich prüft Kopf, Reihenfolge der Einträge, Typ, Name, Datenlänge und die Daten selbst.
//! Er ist das Nachschlagewerk für den Schreiber in `src/lib.rs`: die Bytefolge ist an einer
//! Ausgabedatei von `rc.exe` (Windows SDK 10.0.26100) abgelesen.

use sbp_winres::{res_daten, res_eintraege};

fn main() {
    let argumente: Vec<String> = std::env::args().skip(1).collect();
    if argumente.len() != 2 {
        eprintln!(
            "Gebrauch: res-vergleich <eigene.res> <rc.exe.res>\n\
             Cause: zwei Pfadangaben erwartet (zuerst die eigene Datei, dann die von rc.exe)."
        );
        std::process::exit(1);
    }

    let eigene = match std::fs::read(&argumente[0]) {
        Ok(daten) => daten,
        Err(e) => {
            eprintln!("{} lässt sich nicht lesen: {e}", argumente[0]);
            std::process::exit(3);
        }
    };
    let vorbild = match std::fs::read(&argumente[1]) {
        Ok(daten) => daten,
        Err(e) => {
            eprintln!("{} lässt sich nicht lesen: {e}", argumente[1]);
            std::process::exit(3);
        }
    };

    let eigene_eintraege = res_eintraege(&eigene).expect("eigene .res lesbar");
    let vorbild_eintraege = res_eintraege(&vorbild).expect("rc.exe .res lesbar");

    println!("eigene Datei : {} Byte, {} Einträge", eigene.len(), eigene_eintraege.len());
    println!("rc.exe-Datei : {} Byte, {} Einträge", vorbild.len(), vorbild_eintraege.len());
    println!();
    println!(
        "{:<6} {:>6}  {:<12} {:<6}  {:<12} {:<6}  {}",
        "Typ", "Name", "eigene Länge", "rc.exe", "eigene Daten", "rc.exe", "Ergebnis"
    );

    let paare = eigene_eintraege.len().min(vorbild_eintraege.len());
    let gleiche_eintraege = eigene_eintraege == vorbild_eintraege;
    let identisch = eigene == vorbild;

    for index in 0..paare {
        let (typ, name, laenge) = eigene_eintraege[index];
        let (vtyp, vname, vlaenge) = vorbild_eintraege[index];
        let eigene_daten = res_daten(&eigene, typ, name).expect("eigene Daten");
        let vorbild_daten = res_daten(&vorbild, vtyp, vname).expect("rc.exe-Daten");
        let daten_gleich = eigene_daten == vorbild_daten;
        println!(
            "{:<6} {:>6}  {:>12} {:>6}  {:>12} {:>6}  {}",
            typ,
            name,
            laenge,
            vlaenge,
            eigene_daten.len(),
            vorbild_daten.len(),
            if daten_gleich && laenge == vlaenge { "identisch" } else { "unterschiedlich" }
        );
    }

    println!();
    println!(
        "Einträge (Typ, Name, Länge) gleich: {gleiche_eintraege}"
    );
    println!("Dateien bytegleich: {identisch}");
    println!("Dateigröße eigene: {} Byte, rc.exe: {} Byte", eigene.len(), vorbild.len());

    if !identisch {
        // Erste abweichende Stelle melden, damit die Ursache sichtbar bleibt.
        let grenze = eigene.len().min(vorbild.len());
        let mut abweichung = None;
        for i in 0..grenze {
            if eigene[i] != vorbild[i] {
                abweichung = Some(i);
                break;
            }
        }
        match abweichung {
            Some(pos) => println!(
                "erste Abweichung bei Byte {pos}: eigene {:02X}, rc.exe {:02X}",
                eigene[pos], vorbild[pos]
            ),
            None => println!("gleicher Anfang, unterschiedliche Länge"),
        }
    }
}

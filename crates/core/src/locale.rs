use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};

/// Sprache der Meldungen: false = Deutsch (Standard), true = Englisch.
/// Wie im C#-Vorbild wird die Sprache global gesetzt (CLI `--lang`, Umgebungsvariable).
static ENGLISH: AtomicBool = AtomicBool::new(false);

/// Dezimaltrennzeichen der Zahlenausgabe. Die C#-Fassung formatiert Zahlen nach der
/// Systemkultur (`CultureInfo.CurrentCulture`), die Meldungssprache folgt aber der
/// `CurrentUICulture` – auf einem deutschen System bleibt das Komma deshalb auch bei
/// `--lang en` stehen. Diese Trennzeichen hängt sich hier an die ermittelte Systemsprache.
static DECIMAL_POINT: AtomicU8 = AtomicU8::new(b',');

pub fn set_english(english: bool) {
    ENGLISH.store(english, Ordering::Relaxed);
}

pub fn english() -> bool {
    ENGLISH.load(Ordering::Relaxed)
}

/// Trennzeichen für Nachkommastellen in Zahlen, die das Programm anzeigt.
pub fn decimal_point() -> char {
    DECIMAL_POINT.load(Ordering::Relaxed) as char
}

pub fn set_decimal_point(point: char) {
    DECIMAL_POINT.store(point as u8, Ordering::Relaxed);
}

/// Zahl mit fest festgelegter Zahl von Nachkommastellen – das C#-Format `0.00` oder `0.000`.
pub fn fixed(value: f64, digits: usize) -> String {
    with_decimal_point(&format!("{:.prec$}", value, prec = digits))
}

/// Zahl mit höchstens `digits` Nachkommastellen – das C#-Format `0.###`: nachgestellte Nullen
/// entfallen, und ein Wert, der in dieser Genauigkeit Null ist, steht ohne Vorzeichen da.
pub fn compact(value: f64, digits: usize) -> String {
    let text = format!("{:.prec$}", value, prec = digits);

    if text.starts_with('-') && text[1..].chars().all(|c| c == '.' || c == '0') {
        return "0".to_string();
    }

    if !text.contains('.') {
        return text;
    }

    with_decimal_point(text.trim_end_matches('0').trim_end_matches('.'))
}

/// Rust schreibt Zahlen immer mit Punkt; hier wird er durch das Zeichen der Systemsprache ersetzt.
fn with_decimal_point(text: &str) -> String {
    let point = decimal_point();

    if point == '.' {
        return text.to_string();
    }

    text.replace('.', &point.to_string())
}

/// Zwei-Sprachen-Text: Deutsch zuerst, dann Englisch.
pub fn t(de: &str, en: &str) -> String {
    if english() {
        en.to_string()
    } else {
        de.to_string()
    }
}

/// Kurzcode wie in der Kommandozeile (`--lang de` / `--lang en`).
pub fn code() -> &'static str {
    if english() {
        "en"
    } else {
        "de"
    }
}

/// Sprache nach Kurzcode setzen (unbekannte Angaben bleiben unverändert).
pub fn set(code: Option<&str>) {
    let code = match code {
        Some(code) if !code.trim().is_empty() => code.trim().to_lowercase(),
        _ => return,
    };

    match code.as_str() {
        "de" | "deutsch" | "german" => set_english(false),
        "en" | "english" => set_english(true),
        _ => {}
    }
}

/// Erlaubte Angaben für `--lang`: unbekannte Angaben melden, statt stillschweigend
/// die Sprache zu lassen.
pub fn require(given_code: Option<&str>) -> Result<(), crate::error::SbpError> {
    let before = code();
    set(given_code);

    let given = given_code.map(|value| value.trim().to_lowercase());
    let shown = given_code.unwrap_or("");

    if code() == before && given.as_deref() != Some(before) {
        return Err(crate::error::SbpError::with(
            t(
                &format!("Sprache '{shown}' ist unbekannt."),
                &format!("Language '{shown}' is unknown."),
            ),
            t("Erlaubt sind de (Deutsch) und en (Englisch).", "Use de (German) or en (English)."),
        ));
    }

    Ok(())
}

/// Anfangssprache und Zahlenschreibweise: Umgebungsvariable `SBPUPDOWNGRADE_LANG` für die
/// Meldungssprache, sonst die Systemsprache. Die Systemsprache bestimmt auch das
/// Dezimaltrennzeichen – wie in der C#-Fassung, deren Zahlen der Systemkultur folgen.
pub fn detect() {
    if let Ok(from_environment) = std::env::var("SBPUPDOWNGRADE_LANG") {
        let code = from_environment.trim().to_lowercase();
        if code == "de" || code == "en" {
            set_english(code == "en");
            return;
        }
    }

    let german = system_is_german();

    set_english(!german);
    set_decimal_point(if german { ',' } else { '.' });
}

/// Ist die Systemsprache Deutsch? Erst die Umgebungsvariablen (Linux, Git-Bash), dann die
/// Benutzersprache von Windows, sonst Deutsch – die Standardsprache des Werkzeugs.
fn system_is_german() -> bool {
    for name in ["LANGUAGE", "LC_ALL", "LANG"] {
        if let Ok(value) = std::env::var(name) {
            let value = value.trim().to_lowercase();
            if !value.is_empty() {
                return value.starts_with("de");
            }
        }
    }

    #[cfg(windows)]
    {
        #[link(name = "kernel32")]
        extern "system" {
            fn GetUserDefaultUILanguage() -> u16;
        }

        // LANGID: die unteren sechs Bits sind die Sprachkennung, 0x07 steht für Deutsch.
        (unsafe { GetUserDefaultUILanguage() } & 0x3F == 0x07)
    }

    #[cfg(not(windows))]
    {
        true
    }
}

// ------------------------------------------------------------ Prüfen (nur bei `cargo test`)

/// Sprache und Dezimaltrennzeichen liegen prozessweit. Jede Prüfung, die von beidem abhängt,
/// nimmt dieses Schloss - sonst lesen Prüfungen in anderen Modulen die gerade eingestellte
/// Schreibweise einer laufenden Prüfung.
#[cfg(test)]
pub static PRUEFSCHLOSS: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Gesperrter Prüfraum: beim Verlassen zurück auf Deutsch mit Komma.
#[cfg(test)]
pub struct Pruefsperre(pub std::sync::MutexGuard<'static, ()>);

#[cfg(test)]
impl Drop for Pruefsperre {
    fn drop(&mut self) {
        set_english(false);
        set_decimal_point(',');
    }
}

/// Prüfraum betreten: sperrt und stellt Deutsch mit Komma ein.
#[cfg(test)]
pub fn zugriff() -> Pruefsperre {
    let guard = PRUEFSCHLOSS.lock().unwrap_or_else(|vergiftet| vergiftet.into_inner());
    set_english(false);
    set_decimal_point(',');
    Pruefsperre(guard)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn feste_nachkommastellen() {
        let _halt = zugriff();
        assert_eq!(decimal_point(), ',');
        assert_eq!(fixed(12.345, 2), "12,35");
        assert_eq!(fixed(12.345, 3), "12,345");
        assert_eq!(fixed(12.0, 2), "12,00");
        assert_eq!(fixed(-0.5, 1), "-0,5");
        assert_eq!(fixed(1234.7, 0), "1235");

        set_decimal_point('.');
        assert_eq!(fixed(12.345, 2), "12.35");
    }

    #[test]
    fn nachgestellte_nullen_entfallen() {
        let _halt = zugriff();
        assert_eq!(compact(12.0, 3), "12");
        assert_eq!(compact(12.5, 3), "12,5");
        assert_eq!(compact(12.34, 3), "12,34");
        assert_eq!(compact(0.0, 2), "0");
        assert_eq!(compact(1234.5678, 2), "1234,57");
        assert_eq!(compact(-1.25, 2), "-1,25");
        // Ein Wert, der in dieser Genauigkeit Null ist, steht ohne Vorzeichen da.
        assert_eq!(compact(-0.0004, 3), "0");

        set_decimal_point('.');
        assert_eq!(compact(12.5, 3), "12.5");
    }

    #[test]
    fn sprachwechsel_ueber_kurzcode() {
        let _halt = zugriff();
        assert_eq!(code(), "de");
        assert_eq!(t("Bauplan", "Blueprint"), "Bauplan");

        set(Some("en"));
        assert!(english());
        assert_eq!(code(), "en");
        assert_eq!(t("Bauplan", "Blueprint"), "Blueprint");

        set(Some("DE"));
        assert_eq!(code(), "de");
        set(Some("deutsch"));
        assert_eq!(code(), "de");

        // Leerangaben und unbekannte Angaben lassen die Sprache stehen.
        set(Some("   "));
        assert_eq!(code(), "de");
        set(Some("franzoesisch"));
        assert_eq!(code(), "de");
        set(None);
        assert_eq!(code(), "de");
    }

    #[test]
    fn unbekannte_sprache_meldet_sich() {
        let _halt = zugriff();
        assert!(require(Some("en")).is_ok());
        assert_eq!(code(), "en");

        // Wie die C#-Fassung: `require` vergleicht das Ergebnis mit dem vorherstand. Die Langform
        // „english“ gilt nur, wenn sie die Sprache tatsächlich wechselt – steht sie schon auf
        // Englisch, meldet sie die Angabe als unbekannt und lässt die Sprache stehen.
        let error = require(Some("english")).unwrap_err();
        assert!(error.message.contains("english"));
        assert!(error.explanation.is_some());
        assert_eq!(code(), "en");

        assert!(require(Some("deutsch")).is_ok()); // en → de: die Langform wird angenommen
        assert_eq!(code(), "de");
        assert!(require(Some("deutsch")).is_err()); // de → de: dieselbe Angabe meldet sich jetzt
        assert_eq!(code(), "de");

        assert!(require(Some("de")).is_ok());
        assert_eq!(code(), "de");

        let error = require(Some("fr")).unwrap_err();
        assert!(error.message.contains("fr"));
        assert_eq!(error.kind, crate::error::ErrorKind::Blueprint);
        assert_eq!(code(), "de");

        // Leere Angaben (und keine Angabe) sind keine Sprache: dieselbe Meldung.
        assert!(require(Some("   ")).is_err());
        assert!(require(None).is_err());
        assert_eq!(code(), "de");
    }
}

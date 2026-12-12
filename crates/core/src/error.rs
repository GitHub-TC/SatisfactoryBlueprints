use crate::locale::t;

/// Art des Fehlers. Sie entspricht der Ausnahme der C#-Fassung und damit deren Exit-Code:
/// `Blueprint` steht wie `SbpException` für ein Format- oder Eingabeproblem, `File` wie
/// `IOException` für eine Datei, die nicht gelesen oder geschrieben werden konnte.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErrorKind {
    Blueprint,
    File,
}

/// Fehler im Blueprint-Format (Datei beschädigt, unverstandenes Feld, falsche Version).
/// Die Erklärung (`explanation`) benennt die Ursache – beide Frontenden zeigen sie
/// zusätzlich zur kurzen Meldung an.
#[derive(Debug)]
pub struct SbpError {
    pub message: String,
    pub explanation: Option<String>,
    pub kind: ErrorKind,
}

impl SbpError {
    pub fn new(message: impl Into<String>) -> Self {
        Self { message: message.into(), explanation: None, kind: ErrorKind::Blueprint }
    }

    pub fn with(message: impl Into<String>, explanation: impl Into<String>) -> Self {
        Self { message: message.into(), explanation: Some(explanation.into()), kind: ErrorKind::Blueprint }
    }

    /// Datei- oder Zugriffsfehler (entspricht `IOException` der C#-Fassung).
    pub fn file(message: impl Into<String>, explanation: impl Into<String>) -> Self {
        Self { message: message.into(), explanation: Some(explanation.into()), kind: ErrorKind::File }
    }

    /// Kurze Meldung plus Erklärung, wie beide Frontenden sie ausgeben.
    pub fn report(&self) -> String {
        match &self.explanation {
            Some(e) if !e.is_empty() => format!("{}\n{} {}", self.message, t("Ursache:", "Cause:"), e),
            _ => self.message.clone(),
        }
    }
}

impl std::fmt::Display for SbpError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for SbpError {}

pub type SbpResult<T> = Result<T, SbpError>;

/// Ein Fehler, der nur die kurze Meldung trägt (interne Zustandsfehler wie in C#
/// `InvalidOperationException`).
pub fn state_error(de: &str, en: &str) -> SbpError {
    SbpError::new(t(de, en))
}

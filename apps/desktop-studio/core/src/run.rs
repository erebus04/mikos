//! Befehle ausführen. Alles, was Desktop Studio am System ändert, geht über diese eine Stelle –
//! so lässt es sich in Tests durch eine Attrappe ersetzen, die nur mitschreibt.

use std::process::{Command, Stdio};

/// Ergebnis eines Befehls.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Output {
    /// Rückgabewert; 0 heißt Erfolg.
    pub code: i32,
    /// Ausgabe (Standard- und Fehlerausgabe), ohne Farb-Steuerzeichen.
    pub text: String,
}

/// Führt Befehle aus.
pub trait Runner {
    /// Startet `program` mit `args` und wartet auf das Ende.
    /// `Err`, wenn sich das Programm nicht starten lässt (nicht installiert).
    fn run(&mut self, program: &str, args: &[String]) -> Result<Output, String>;
}

/// Führt die Befehle wirklich aus, ohne Eingabe (stdin geschlossen).
#[derive(Debug, Default)]
pub struct SystemRunner;

impl Runner for SystemRunner {
    fn run(&mut self, program: &str, args: &[String]) -> Result<Output, String> {
        let out = Command::new(program)
            .args(args)
            .stdin(Stdio::null())
            .env("TERM", "dumb")
            .output()
            .map_err(|e| match e.kind() {
                std::io::ErrorKind::NotFound => format!("„{program}“ ist nicht installiert"),
                _ => format!("„{program}“ ließ sich nicht starten: {e}"),
            })?;
        let mut text = String::from_utf8_lossy(&out.stdout).into_owned();
        text.push_str(&String::from_utf8_lossy(&out.stderr));
        Ok(Output { code: out.status.code().unwrap_or(-1), text: strip_ansi(text.trim_end()) })
    }
}

/// Entfernt Farb-Steuerzeichen (ESC [ … Buchstabe) aus einer Ausgabe.
pub fn strip_ansi(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' && chars.peek() == Some(&'[') {
            chars.next();
            for c in chars.by_ref() {
                if c.is_ascii_alphabetic() {
                    break;
                }
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// Attrappe für Tests: schreibt die Aufrufe mit und antwortet mit Erfolg – außer bei Programmen,
/// die als fehlend oder fehlschlagend eingetragen sind.
#[derive(Debug, Default)]
pub struct RecordingRunner {
    /// Die Aufrufe in ihrer Reihenfolge: Programm und Argumente.
    pub calls: Vec<Vec<String>>,
    /// Programme, die „nicht installiert“ sind.
    pub missing: Vec<String>,
    /// Programme, die mit Rückgabewert 1 und dieser Ausgabe enden.
    pub failing: Vec<(String, String)>,
}

impl Runner for RecordingRunner {
    fn run(&mut self, program: &str, args: &[String]) -> Result<Output, String> {
        let mut call = vec![program.to_string()];
        call.extend(args.iter().cloned());
        self.calls.push(call);
        if self.missing.iter().any(|p| p == program) {
            return Err(format!("„{program}“ ist nicht installiert"));
        }
        if let Some((_, text)) = self.failing.iter().find(|(p, _)| p == program) {
            return Ok(Output { code: 1, text: text.clone() });
        }
        Ok(Output { code: 0, text: String::new() })
    }
}

/// Sieht ein Werkzeug, das über pkexec mit Verwalterrechten laufen soll, sicher aus? Eine Datei mit
/// absolutem Pfad, die nur ihr Besitzer ändern darf.
pub fn trusted_tool(path: &std::path::Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    path.is_absolute() && std::fs::metadata(path).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o022 == 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn farbzeichen_werden_entfernt() {
        assert_eq!(strip_ansi("\u{1b}[1m\u{1b}[32m  ✔ fertig\u{1b}[0m"), "  ✔ fertig");
        assert_eq!(strip_ansi("ohne"), "ohne");
    }

    #[test]
    fn echter_befehl_und_fehlendes_programm() {
        let mut r = SystemRunner;
        let ok = r.run("sh", &["-c".into(), "echo hallo; echo fehler >&2; exit 3".into()]).unwrap();
        assert_eq!(ok.code, 3);
        assert!(ok.text.contains("hallo") && ok.text.contains("fehler"));
        let err = r.run("desktop-studio-gibt-es-nicht", &[]).unwrap_err();
        assert!(err.contains("nicht installiert"), "{err}");
    }
}

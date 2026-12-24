//! Befehle ausführen. Alles, was MikOS Cockpit am System ändert, geht über diese eine Stelle –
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

    /// Wie [`Runner::run`], gibt aber jede Zeile der Ausgabe schon während des Laufs an `on_line`
    /// (für lange Vorgänge wie ein Update). Ohne eigene Umsetzung: erst am Ende.
    fn run_lines(&mut self, program: &str, args: &[String], on_line: &mut dyn FnMut(&str)) -> Result<Output, String> {
        let out = self.run(program, args)?;
        for line in out.text.lines() {
            on_line(line);
        }
        Ok(out)
    }
}

/// Schreibt eine Zeile zur Fehlersuche auf die Fehlerausgabe, wenn die Umgebungsvariable
/// `MIKOS_COCKPIT_DEBUG` gesetzt ist (`MIKOS_COCKPIT_DEBUG=1 mikos-cockpit` in der Konsole).
pub fn trace(message: &str) {
    if std::env::var_os("MIKOS_COCKPIT_DEBUG").is_some() {
        eprintln!("[mikos-cockpit] {message}");
    }
}

/// Rückgabewert einer Abfrage, die nach ihrer Frist abgebrochen wurde (wie bei `timeout`).
pub const TIMED_OUT: i32 = 124;

/// Die Frist für eine Abfrage über [`Runner::run`] (seit 0.42). Antwortet ein Programm nicht – ein Dienst hängt, das
/// Netz ist halb da –, bliebe die Seite sonst für immer bei „Wird gelesen …“ stehen. Fristen gibt es nur für
/// Programme, die hier ausschließlich lesen; alles, was ändert oder nach einem Passwort fragen kann (`pkexec`), und
/// alles über [`Runner::run_lines`] (Eingriffe mit laufender Ausgabe) hat keine.
pub fn limit_for(program: &str) -> Option<std::time::Duration> {
    let seconds = match program {
        // fragen im Netz nach
        "checkupdates" | "fwupdmgr" | "flatpak" => 120,
        // lesen am Rechner (env: mit fester Sprache vor lpstat, lpoptions, lp und pacman)
        "udisksctl" | "busctl" | "lpstat" | "lpoptions" | "systemctl" | "journalctl" | "df" | "snapper" | "pacman" | "env" | "nmcli" => 30,
        _ => return None,
    };
    Some(std::time::Duration::from_secs(seconds))
}

/// Wartet höchstens `limit` auf das Ende eines Programms. `None`: Es läuft noch.
fn wait_until(child: &mut std::process::Child, limit: std::time::Duration) -> std::io::Result<Option<std::process::ExitStatus>> {
    let until = std::time::Instant::now() + limit;
    // erst in kurzen Abständen nachsehen (die meisten Abfragen enden nach Millisekunden), dann seltener
    let mut pause = std::time::Duration::from_millis(1);
    loop {
        if let Some(status) = child.try_wait()? {
            return Ok(Some(status));
        }
        let left = until.saturating_duration_since(std::time::Instant::now());
        if left.is_zero() {
            return Ok(None);
        }
        std::thread::sleep(pause.min(left));
        pause = (pause * 2).min(std::time::Duration::from_millis(50));
    }
}

/// Führt die Befehle wirklich aus, ohne Eingabe (stdin geschlossen).
#[derive(Debug, Default)]
pub struct SystemRunner;

impl Runner for SystemRunner {
    fn run(&mut self, program: &str, args: &[String]) -> Result<Output, String> {
        run_with_limit(program, args, limit_for(program))
    }

    fn run_lines(&mut self, program: &str, args: &[String], on_line: &mut dyn FnMut(&str)) -> Result<Output, String> {
        run_lines(program, args, on_line)
    }
}

/// Wie [`Runner::run`] für [`SystemRunner`], mit einer Frist nach Wahl (`None`: keine).
pub fn run_with_limit(program: &str, args: &[String], limit: Option<std::time::Duration>) -> Result<Output, String> {
    {
        use std::io::Read;
        use std::sync::{Arc, Mutex};
        let started = std::time::Instant::now();
        trace(&format!("Start: {program} {}", args.join(" ")));
        let mut child = Command::new(program)
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .env("TERM", "dumb")
            .spawn()
            .map_err(|e| match e.kind() {
                std::io::ErrorKind::NotFound => format!("„{program}“ ist nicht installiert"),
                _ => format!("„{program}“ ließ sich nicht starten: {e}"),
            })?;
        // Gelesen wird in eigenen Fäden, gewartet wird auf das Programm selbst – nicht auf das Ende
        // der Leitungen: Startet das Programm nebenbei einen Dienst, der die Leitung erbt und offen
        // hält (gpg-agent u. ä.), käme das Ende sonst nie, und die Seite bliebe beim Laden stehen.
        fn collect(stream: Option<Box<dyn Read + Send>>) -> (Arc<Mutex<Vec<u8>>>, std::sync::mpsc::Receiver<()>) {
            let data = Arc::new(Mutex::new(Vec::<u8>::new()));
            let (tx, rx) = std::sync::mpsc::channel::<()>();
            if let Some(mut stream) = stream {
                let data = Arc::clone(&data);
                std::thread::spawn(move || {
                    let mut buf = [0u8; 8192];
                    loop {
                        match stream.read(&mut buf) {
                            Ok(0) => break,
                            Ok(n) => data.lock().unwrap_or_else(std::sync::PoisonError::into_inner).extend_from_slice(&buf[..n]),
                            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
                            Err(_) => break,
                        }
                    }
                    let _ = tx.send(());
                });
            }
            (data, rx)
        }
        let (out, out_done) = collect(child.stdout.take().map(|s| Box::new(s) as Box<dyn Read + Send>));
        let (err, err_done) = collect(child.stderr.take().map(|s| Box::new(s) as Box<dyn Read + Send>));
        let status = match limit {
            None => child.wait().map_err(|e| format!("„{program}“: {e}"))?,
            Some(limit) => match wait_until(&mut child, limit).map_err(|e| format!("„{program}“: {e}"))? {
                Some(status) => status,
                None => {
                    let _ = child.kill();
                    let _ = child.wait();
                    trace(&format!("Abbruch: {program} nach {} ms ohne Antwort", started.elapsed().as_millis()));
                    return Ok(Output {
                        code: TIMED_OUT,
                        text: format!("„{program}“ hat nach {} Sekunden nicht geantwortet und wurde abgebrochen.", limit.as_secs().max(1)),
                    });
                }
            },
        };
        // was noch unterwegs ist: zusammen höchstens zwei Sekunden
        let until = std::time::Instant::now() + std::time::Duration::from_secs(2);
        let left = || until.saturating_duration_since(std::time::Instant::now());
        let out_complete = out_done.recv_timeout(left()).is_ok();
        let err_complete = err_done.recv_timeout(left()).is_ok();
        let take = |data: &Arc<Mutex<Vec<u8>>>| String::from_utf8_lossy(&data.lock().unwrap_or_else(std::sync::PoisonError::into_inner)).into_owned();
        let mut text = take(&out);
        text.push_str(&take(&err));
        let code = status.code().unwrap_or(-1);
        trace(&format!(
            "Ende:  {program} (Rückgabe {code}, {} ms{})",
            started.elapsed().as_millis(),
            if out_complete && err_complete { "" } else { "; die Ausgabe-Leitung blieb offen – ein Nachkomme hält sie" }
        ));
        Ok(Output { code, text: strip_ansi(text.trim_end()) })
    }
}

fn run_lines(program: &str, args: &[String], on_line: &mut dyn FnMut(&str)) -> Result<Output, String> {
    {
        use std::io::Read;
        // Standard- und Fehlerausgabe in dieselbe Leitung, damit die Reihenfolge stimmt
        trace(&format!("Start: {program} {}", args.join(" ")));
        let (mut reader, writer) = std::io::pipe().map_err(|e| format!("„{program}“ ließ sich nicht starten: {e}"))?;
        let writer2 = writer.try_clone().map_err(|e| format!("„{program}“ ließ sich nicht starten: {e}"))?;
        let mut child = {
            let mut command = Command::new(program);
            command.args(args).stdin(Stdio::null()).stdout(writer).stderr(writer2).env("TERM", "dumb");
            command.spawn().map_err(|e| match e.kind() {
                std::io::ErrorKind::NotFound => format!("„{program}“ ist nicht installiert"),
                _ => format!("„{program}“ ließ sich nicht starten: {e}"),
            })?
            // hier endet `command` und mit ihm die Schreib-Enden dieses Prozesses: Das Lesen endet,
            // wenn das Programm (und alles, was es gestartet hat) fertig ist.
        };
        // Gelesen wird in einem eigenen Faden: Hält ein Nachkomme des Programms die Leitung offen
        // (ein gestarteter Dienst), endet das Warten trotzdem kurz nach dem Programm selbst.
        let (tx, rx) = std::sync::mpsc::channel::<Vec<u8>>();
        std::thread::spawn(move || {
            let mut pending: Vec<u8> = Vec::new();
            let mut buf = [0u8; 8192];
            loop {
                let n = match reader.read(&mut buf) {
                    Ok(0) => break,
                    Ok(n) => n,
                    Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                    Err(_) => break,
                };
                pending.extend_from_slice(&buf[..n]);
                // Zeilen enden mit \n; \r (Fortschritt in derselben Zeile) gilt auch als Ende
                while let Some(pos) = pending.iter().position(|b| *b == b'\n' || *b == b'\r') {
                    let mut line: Vec<u8> = pending.drain(..=pos).collect();
                    line.pop();
                    if tx.send(line).is_err() {
                        return;
                    }
                }
            }
            if !pending.is_empty() {
                let _ = tx.send(pending);
            }
        });
        let mut all = String::new();
        let mut take = |bytes: Vec<u8>| {
            if bytes.iter().all(u8::is_ascii_whitespace) {
                return;
            }
            let line = strip_ansi(String::from_utf8_lossy(&bytes).trim_end());
            on_line(&line);
            all.push_str(&line);
            all.push('\n');
        };
        let tick = std::time::Duration::from_millis(200);
        let status = loop {
            match rx.recv_timeout(tick) {
                Ok(bytes) => take(bytes),
                Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break child.wait().map_err(|e| format!("„{program}“: {e}"))?,
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                    if let Some(status) = child.try_wait().map_err(|e| format!("„{program}“: {e}"))? {
                        // was noch unterwegs ist, höchstens zwei Sekunden lang
                        let until = std::time::Instant::now() + std::time::Duration::from_secs(2);
                        while let Ok(bytes) = rx.recv_timeout(until.saturating_duration_since(std::time::Instant::now())) {
                            take(bytes);
                        }
                        break status;
                    }
                }
            }
        };
        trace(&format!("Ende:  {program} (Rückgabe {})", status.code().unwrap_or(-1)));
        Ok(Output { code: status.code().unwrap_or(-1), text: all.trim_end().to_string() })
    }
}

/// Führt einen Befehl aus; `None` bei Erfolg, sonst der Grund in einem Halbsatz: die letzte Zeile der Ausgabe (dort
/// steht bei den meisten Programmen der Fehler), ohne Ausgabe der Rückgabewert. Für Layout und Theme (seit 0.42 an
/// einer Stelle).
pub fn run_ok(runner: &mut dyn Runner, program: &str, list: &[&str]) -> Option<String> {
    let args: Vec<String> = list.iter().map(|s| (*s).to_string()).collect();
    match runner.run(program, &args) {
        Err(e) => Some(e),
        Ok(out) if out.code != 0 => {
            let line = out.text.lines().map(str::trim).rfind(|l| !l.is_empty()).unwrap_or("");
            Some(if line.is_empty() { format!("„{program}“ meldet den Rückgabewert {}", out.code) } else { line.to_string() })
        }
        Ok(_) => None,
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
    fn zeilen_waehrend_des_laufs() {
        let mut r = SystemRunner;
        let mut lines = Vec::new();
        let out = r
            .run_lines("sh", &["-c".into(), "echo eins; echo zwei >&2; printf 'drei\\r vier\\n\\n'; printf fünf; exit 4".into()], &mut |l| {
                lines.push(l.to_string())
            })
            .unwrap();
        assert_eq!(out.code, 4);
        assert_eq!(lines, ["eins", "zwei", "drei", " vier", "fünf"]);
        assert_eq!(out.text, "eins\nzwei\ndrei\n vier\nfünf");
        let err = r.run_lines("mikos-cockpit-gibt-es-nicht", &[], &mut |_| {}).unwrap_err();
        assert!(err.contains("nicht installiert"), "{err}");
    }

    /// Ein Programm, das nebenbei etwas startet, was die Ausgabe-Leitung offen hält (wie gpg-agent):
    /// Das Warten endet trotzdem kurz nach dem Programm selbst.
    #[test]
    fn nachkomme_haelt_die_leitung_offen() {
        let mut r = SystemRunner;
        let started = std::time::Instant::now();
        let out = r.run("sh", &["-c".into(), "echo da; sleep 30 & exit 0".into()]).unwrap();
        assert_eq!(out.code, 0);
        assert_eq!(out.text, "da");
        assert!(started.elapsed() < std::time::Duration::from_secs(10), "hing {} s", started.elapsed().as_secs());
    }

    /// Eine Abfrage, die nicht antwortet, wird nach ihrer Frist abgebrochen – mit Rückgabe 124 und einem Satz.
    #[test]
    fn abfrage_ohne_antwort_wird_abgebrochen() {
        let started = std::time::Instant::now();
        let out = run_with_limit("sleep", &["20".into()], Some(std::time::Duration::from_millis(300))).unwrap();
        assert_eq!(out.code, TIMED_OUT);
        assert!(out.text.contains("nicht geantwortet"), "{}", out.text);
        assert!(started.elapsed() < std::time::Duration::from_secs(5), "dauerte {} ms", started.elapsed().as_millis());
        // eine schnelle Abfrage mit Frist läuft normal
        let ok = run_with_limit("sh", &["-c".into(), "echo schnell".into()], Some(std::time::Duration::from_secs(5))).unwrap();
        assert_eq!((ok.code, ok.text.as_str()), (0, "schnell"));
        // Fristen nur für lesende Programme
        assert!(limit_for("udisksctl").is_some() && limit_for("checkupdates").is_some());
        assert!(limit_for("pkexec").is_none() && limit_for("plasma-apply-colorscheme").is_none());
    }

    #[test]
    fn echter_befehl_und_fehlendes_programm() {
        let mut r = SystemRunner;
        let ok = r.run("sh", &["-c".into(), "echo hallo; echo fehler >&2; exit 3".into()]).unwrap();
        assert_eq!(ok.code, 3);
        assert!(ok.text.contains("hallo") && ok.text.contains("fehler"));
        let err = r.run("mikos-cockpit-gibt-es-nicht", &[]).unwrap_err();
        assert!(err.contains("nicht installiert"), "{err}");
    }
}

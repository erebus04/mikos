//! Andere Programme öffnen, ohne auf sie zu warten (seit 0.42 an einer Stelle): Module der Systemeinstellungen,
//! das Werkzeug zum Zurückgehen auf einen Snapshot, ein zweiter Start dieser App.

/// Startet ein Programm für sich. Auf sein Ende wartet ein eigener Faden – so bleibt kein toter Eintrag in der
/// Prozessliste zurück, und das Fenster wartet nicht. `false`: ließ sich nicht starten.
pub fn detached(program: &str, args: &[&str]) -> bool {
    match std::process::Command::new(program).args(args).stdin(std::process::Stdio::null()).spawn() {
        Ok(mut child) => {
            std::thread::spawn(move || drop(child.wait()));
            true
        }
        Err(e) => {
            mikos_cockpit_core::run::trace(&format!("{program} ließ sich nicht starten: {e}"));
            false
        }
    }
}

/// Ein Modul der Systemeinstellungen öffnen: als eigenes Fenster (kcmshell6), sonst in den Systemeinstellungen.
pub fn settings_module(module: &str) -> bool {
    ["kcmshell6", "systemsettings"].iter().any(|program| detached(program, &[module]))
}

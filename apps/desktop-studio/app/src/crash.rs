//! Abstürze von Vorgängen im Hintergrund sichtbar machen.
//!
//! Jede Seite liest und ändert in einem eigenen Faden und meldet das Ergebnis an die Oberfläche.
//! Bricht so ein Faden mit einem Programmfehler ab (panic), käme diese Meldung nie – die Seite
//! zeigte für immer „lädt“. Hier merkt sich das Programm den Abbruch; das Hauptfenster fragt
//! regelmäßig nach (`Studio.crash()`) und zeigt ihn an, statt still zu hängen.

use std::sync::Mutex;

static LAST: Mutex<Option<String>> = Mutex::new(None);

/// Richtet die Meldung ein. Die übliche Ausgabe auf der Fehlerausgabe bleibt erhalten.
pub fn install() {
    let before = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        before(info);
        let place = info.location().map(|l| format!("{}:{}", l.file(), l.line())).unwrap_or_else(|| "unbekannte Stelle".into());
        let why = info
            .payload()
            .downcast_ref::<&str>()
            .map(|s| s.to_string())
            .or_else(|| info.payload().downcast_ref::<String>().cloned())
            .unwrap_or_else(|| "ohne Meldung".into());
        if let Ok(mut last) = LAST.lock() {
            *last = Some(format!("{why} ({place})"));
        }
    }));
}

/// Die letzte Meldung, einmal.
pub fn take() -> Option<String> {
    LAST.lock().ok().and_then(|mut last| last.take())
}

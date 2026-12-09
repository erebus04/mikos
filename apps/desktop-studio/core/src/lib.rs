//! Programmlogik von Desktop Studio, ohne Oberfläche und ohne Qt.
//!
//! Alles hier liest nur. Was die Oberfläche anzeigt, wird in diesem Teil ermittelt und lässt sich
//! deshalb ohne Bildschirm prüfen (`cargo test -p desktop-studio-core`).

pub mod defaults;
pub mod env;
pub mod ini;
pub mod overview;

pub use defaults::Defaults;
pub use env::Env;
pub use overview::{Overview, Row, State};

/// Fassung der Anwendung, wie sie in Cargo.toml steht.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
/// Kennung der Anwendung (Desktop-Datei, QML-Modul).
pub const APP_ID: &str = "io.github.erebus04.desktopstudio";

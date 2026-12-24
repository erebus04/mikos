//! Programmlogik von MikOS Cockpit, ohne Oberfläche und ohne Qt.
//!
//! Was die Oberfläche anzeigt und was sie am System ändert, wird in diesem Teil ermittelt und
//! lässt sich deshalb ohne Bildschirm prüfen (`cargo test -p mikos-cockpit-core`). Befehle, die
//! etwas ändern, laufen über [`run::Runner`]; in den Tests steht dort eine Attrappe.
//!
//! Ohne `unsafe` – das sagen docs/SICHERHEIT.md und die README der App zu; die Zeile unten lässt den
//! Übersetzer darauf achten (seit der Durchsicht vom 17.12.2026).

#![forbid(unsafe_code)]

pub mod accent;
pub mod ampel;
pub mod bundle;
pub mod appearance;
pub mod appimage;
pub mod changes;
pub mod defaults;
pub mod desk;
pub mod devices;
pub mod dock;
pub mod env;
pub mod firewall;
pub mod firmware;
pub mod finds;
pub mod flatpak_file;
pub mod followup;
pub mod foreign;
pub mod hardware;
pub mod health;
pub mod hibernate;
pub mod ini;
pub mod installer;
pub mod issues;
pub mod layout;
pub mod login;
pub mod moving;
pub mod news;
pub mod notice;
pub mod overview;
pub mod power;
pub mod own_layout;
pub mod packages;
pub mod printers;
pub mod profile;
pub mod report;
pub mod run;
pub mod search;
pub mod sketch;
pub mod software;
pub mod store;
pub mod system;
pub mod vela;
pub mod theme;
pub mod wallpaper;
pub mod window;

pub use defaults::Defaults;
pub use desk::Desk;
pub use env::Env;
pub use overview::{Overview, Row, State};

/// Fassung der Anwendung, wie sie in Cargo.toml steht.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
/// Kennung der Anwendung (Desktop-Datei, QML-Modul).
pub const APP_ID: &str = "org.mikos.cockpit";

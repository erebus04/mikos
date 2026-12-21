//! Fundstücke (seit 0.45.0): die mitgelieferte Liste für `qml/FindsPage.qml`. Gelesen wird einmal, wenn die Seite
//! entsteht – ohne Netz und ohne Platte (die Liste steckt im Programm, siehe `mikos_cockpit_core::finds`).

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        /// Zeichenkette von Qt
        type QString = cxx_qt_lib::QString;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(QString, json)]
        type Finds = super::FindsRust;
    }
}

use cxx_qt_lib::QString;
use mikos_cockpit_core::finds;

/// Die Liste als JSON (`checked`, `items`, `categories`).
pub struct FindsRust {
    json: QString,
}

impl Default for FindsRust {
    fn default() -> Self {
        Self { json: QString::from(&serde_json::to_string(&finds::load()).unwrap_or_else(|_| "{}".into())) }
    }
}

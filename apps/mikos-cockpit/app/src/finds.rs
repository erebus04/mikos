//! Fundstücke (seit 0.45.0): die mitgelieferte Liste für `qml/FindsPage.qml`. Die Liste selbst steckt im Programm und
//! ist sofort da; Datum und Fassung der neuesten Releases sowie „neu seit dem letzten Besuch“ kommen aus einem eigenen
//! Thread nach (seit 0.46, siehe `mikos_cockpit_core::finds`).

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

        /// Die Seite ist offen: die gespeicherten Releases eintragen, sie höchstens einmal am Tag neu laden und den
        /// Besuch festhalten.
        #[qinvokable]
        fn visit(self: Pin<&mut Self>);
    }

    impl cxx_qt::Threading for Finds {}
}

use core::pin::Pin;
use cxx_qt::Threading as _;
use cxx_qt_lib::QString;
use mikos_cockpit_core::{Env, finds, run::SystemRunner, software};

/// Die Liste als JSON (`checked`, `items`, `categories`).
pub struct FindsRust {
    json: QString,
}

fn json(list: &finds::Finds) -> QString {
    QString::from(&serde_json::to_string(list).unwrap_or_else(|_| "{}".into()))
}

impl Default for FindsRust {
    fn default() -> Self {
        Self { json: json(&finds::load()) }
    }
}

impl qobject::Finds {
    pub fn visit(self: Pin<&mut Self>) {
        let qt_thread = self.qt_thread();
        std::thread::spawn(move || {
            let app_data = Env::from_system().app_data();
            // der Zwischenspeicher der App (daneben liegt der von Software)
            let Some(cache) = software::cache_dir().and_then(|d| d.parent().map(std::path::Path::to_path_buf)) else { return };
            let now = std::time::SystemTime::now();
            let visit = finds::last_visit(&app_data);
            let mut list = finds::load();
            let (saved, stale) = finds::saved_state(&cache, now);
            finds::annotate(&mut list, &saved, visit.as_ref());
            let first = json(&list);
            let _ = qt_thread.queue(move |this| this.set_json(first));
            if stale {
                if let Some(fresh) = finds::load_state(&mut SystemRunner, &cache) {
                    finds::annotate(&mut list, &fresh, visit.as_ref());
                    let second = json(&list);
                    let _ = qt_thread.queue(move |this| this.set_json(second));
                }
            }
            finds::mark_visit(&app_data, &list, now.duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs()));
        });
    }
}

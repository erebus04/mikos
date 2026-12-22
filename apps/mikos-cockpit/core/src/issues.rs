//! Hinweise an einer Stelle (seit 0.42): was auf dem Rechner Aufmerksamkeit braucht – aus dem Stand der System-Seite
//! und dem Zustand. Die Anzeige oben im Fenster, die Kacheln „Kernel & Hardware“ und „Zustand“ der Startseite und
//! die Seite Zustand zählen aus derselben Liste; so können sie sich nicht widersprechen.

use serde::Serialize;

use crate::health::Health;
use crate::system::State;

/// Ein Hinweis.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Issue {
    /// `system` (Kernel, Hardware, Neustart, Lesefehler) oder `zustand` (Platten, Dateisystem, Platz, Dienste)
    pub area: String,
    /// `warn` oder `bad`
    pub level: String,
    pub text: String,
    /// wohin er führt: Reiter und Unterreiter
    pub main: String,
    pub sub: String,
}

fn issue(area: &str, level: &str, text: String, sub: &str) -> Issue {
    Issue { area: area.into(), level: level.into(), text, main: "system".into(), sub: sub.into() }
}

/// Die Hinweise, das Schwerste zuerst. `health` fehlt, solange der Zustand noch nicht gelesen ist.
pub fn collect(state: &State, health: Option<&Health>) -> Vec<Issue> {
    let mut list = Vec::new();
    // Live-System des ISO (seit 0.46.2): nur was die Platten melden – der Rest gilt erst nach der Installation
    if state.live {
        return health.iter().flat_map(|h| &h.findings).map(|f| issue("zustand", &f.level, f.text.clone(), "zustand")).collect();
    }
    if state.kernels.reboot {
        list.push(issue("system", "warn", "Neustart nötig: Der Kernel wurde aktualisiert.".into(), "kernel"));
    } else if !state.followup.restart.is_empty() {
        list.push(issue("system", "warn", format!("Neustart empfohlen: {} aktualisiert.", state.followup.restart.join(", ")), "updates"));
    }
    for item in state.hardware.items.iter().filter(|i| !i.ok) {
        list.push(issue("system", "warn", format!("Hardware: Bei „{}“ fehlt noch etwas.", item.name), "hardware"));
    }
    for note in &state.notes {
        list.push(issue("system", "warn", note.clone(), "kernel"));
    }
    if let Some(h) = health {
        for f in &h.findings {
            list.push(issue("zustand", &f.level, f.text.clone(), "zustand"));
        }
        for note in &h.notes {
            list.push(issue("zustand", "warn", note.clone(), "zustand"));
        }
    }
    // stabil sortiert: das Schwerste zuerst, sonst in der Reihenfolge oben
    list.sort_by_key(|i| std::cmp::Reverse(i.level == "bad"));
    list
}

/// Als JSON für die Oberfläche.
pub fn to_json(list: &[Issue]) -> String {
    serde_json::to_string(list).unwrap_or_else(|_| "[]".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::health::Finding;

    #[test]
    fn eine_liste_fuer_alle_anzeigen() {
        let mut state = State::default();
        assert!(collect(&state, None).is_empty());
        state.followup.restart = vec!["Plasma".into(), "Mesa (Grafik)".into()];
        state.notes = vec!["Die Paketdatenbank ließ sich nicht lesen.".into()];
        let health = Health {
            findings: vec![
                Finding { level: "warn".into(), area: "dienste".into(), text: "Ein Dienst ist gescheitert: cups.service.".into() },
                Finding { level: "bad".into(), area: "platten".into(), text: "Platte: Ausfall droht".into() },
            ],
            notes: vec!["Die Platten ließen sich nicht abfragen.".into()],
            ..Health::default()
        };
        let list = collect(&state, Some(&health));
        assert_eq!(
            list.iter().map(|i| (i.area.as_str(), i.level.as_str(), i.sub.as_str())).collect::<Vec<_>>(),
            [("zustand", "bad", "zustand"), ("system", "warn", "updates"), ("system", "warn", "kernel"), ("zustand", "warn", "zustand"), ("zustand", "warn", "zustand")]
        );
        assert_eq!(list[1].text, "Neustart empfohlen: Plasma, Mesa (Grafik) aktualisiert.");
        // der Kernel geht vor: ein Hinweis zum Neustart, nicht zwei
        state.kernels.reboot = true;
        let list = collect(&state, None);
        assert_eq!(list.iter().filter(|i| i.text.starts_with("Neustart")).count(), 1);
        assert!(to_json(&list).starts_with("[{\"area\":\"system\",\"level\":\"warn\""));
        // Live-System des ISO: nur die Befunde der Platten, nichts über Kernel, Hardware und Gelesenes
        state.live = true;
        let disk = Health { live: true, findings: vec![health.findings[1].clone()], notes: health.notes.clone(), ..Health::default() };
        assert_eq!(collect(&state, Some(&disk)).iter().map(|i| i.text.as_str()).collect::<Vec<_>>(), ["Platte: Ausfall droht"]);
        assert!(collect(&state, None).is_empty());
        // die Taskleiste meldet Platten, Dateisystem und Platz – keine Dienste
        assert_eq!(health.alarm().map(|f| f.text.as_str()), Some("Platte: Ausfall droht"));
        let only_service = Health { findings: vec![health.findings[0].clone()], ..Health::default() };
        assert!(only_service.alarm().is_none());
    }
}

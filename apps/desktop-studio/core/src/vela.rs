//! Vela: die zweite Desktop-Umgebung von MikOS installieren und entfernen (seit 0.16).
//!
//! Vela (https://github.com/vela-desktop/vela) kommt als Paket `mikos-vela` aus der MikOS-Paketquelle
//! und als zusätzliche Sitzung im Anmeldebildschirm; Plasma bleibt. Vela ist Beta-Software und
//! braucht laut seiner README einen Prozessor mit x86-64-v3, eine Grafikkarte mit Vulkan 1.4 und
//! PipeWire mit WirePlumber. Erfüllt ein Rechner Prozessor oder Grafik nicht, startet die Sitzung
//! dort nicht – die Seite sperrt dann das Installieren (Mike, 11.12.).
//!
//! Gelesen wird ohne Verwalterrechte: Paketdatenbank (`pacman -Q`, `-Si`, und mit `-p` die Liste,
//! was dazukäme oder ginge), `/proc/cpuinfo` (dieselben Merkmale wie `vela-cpu-check`),
//! `vulkaninfo --summary` (Paket vulkan-tools), der laufende Kernel und die laufenden Prozesse.
//! Installieren und Entfernen gehen über das Werkzeug `system-aendern` (pkexec), nach einer Rückfrage.

use std::collections::BTreeMap;

use serde::Serialize;

use crate::run::Runner;
use crate::system::{first_line, parse_installed, read_trimmed, Places, Plan, Tools, SNAPSHOT_NOTE};

/// Das Paket in der MikOS-Paketquelle.
pub const PACKAGE: &str = "mikos-vela";

/// Was ein Prozessor für x86-64-v3 können muss – dieselbe Liste wie `vela-cpu-check` von Vela
/// (Namen wie in /proc/cpuinfo: pni = SSE3, abm = LZCNT, cx16 = CMPXCHG16B, lahf_lm = LAHF/SAHF).
pub const CPU_FLAGS: [&str; 16] = [
    "cx16", "lahf_lm", "popcnt", "pni", "sse4_1", "sse4_2", "ssse3", "avx", "avx2", "bmi1", "bmi2", "f16c", "fma", "abm", "movbe", "xsave",
];

/// Ab welchem Kernel Vela läuft (README von Vela: Linux 6.5).
const KERNEL_MIN: (u32, u32) = (6, 5);

/// Der Name des Hauptprozesses einer laufenden Vela-Sitzung (wie in /proc/*/comm).
const COMPOSITOR: &str = "vela-compositor";

// --- Ergebnis --------------------------------------------------------------------------------

/// Eine Voraussetzung.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Check {
    /// erfüllt? (bei „unbekannt“ nicht erfüllt)
    pub ok: bool,
    /// Ließ es sich prüfen?
    pub known: bool,
    /// in Worten: was gefunden wurde bzw. was fehlt
    pub detail: String,
}

/// Ein Paket mit Fassung (und Größe beim Herunterladen, in Bytes).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Item {
    /// Paketname
    pub name: String,
    /// Fassung
    pub version: String,
    /// Größe beim Herunterladen (Bytes; 0: unbekannt)
    pub size: u64,
}

/// Was die Seite kann.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Abilities {
    /// Das Werkzeug für Änderungen ist da.
    pub change: bool,
    /// Aus Plasma heraus abmelden lässt sich anbieten.
    pub logout: bool,
}

/// Alles zusammen.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct State {
    /// installierte Fassung (leer: nicht installiert)
    pub installed: String,
    /// Stand des Forks, aus dem das installierte Paket gebaut ist (aus /usr/share/doc/mikos-vela/STAND)
    pub stand: String,
    /// Fassung in der Paketquelle (leer: dort nicht zu finden)
    pub available: String,
    /// Größe des Pakets beim Herunterladen und installiert, wie pacman sie nennt
    pub download: String,
    /// installiert
    pub installed_size: String,
    /// Was beim Installieren dazukäme (mikos-vela und fehlende Abhängigkeiten)
    pub to_install: Vec<Item>,
    /// Was beim Entfernen ginge (mikos-vela und Abhängigkeiten, die sonst niemand braucht)
    pub to_remove: Vec<Item>,
    /// Läuft gerade eine Vela-Sitzung (irgendeines Benutzers)?
    pub running: bool,
    /// die Sitzung, in der die App läuft (XDG_CURRENT_DESKTOP)
    pub session: String,
    /// Prozessor (x86-64-v3)
    pub cpu: Check,
    /// Grafik (Vulkan 1.4)
    pub gpu: Check,
    /// Kernel (ab 6.5)
    pub kernel: Check,
    /// Ton (PipeWire, WirePlumber) – nur zur Auskunft, sperrt nicht
    pub sound: Check,
    /// Lässt es sich installieren? (Voraussetzungen erfüllt, in der Paketquelle, noch nicht installiert)
    pub installable: bool,
    /// Warum nicht (leer, wenn doch)
    pub blocked: Vec<String>,
    /// Was sich nicht lesen ließ
    pub notes: Vec<String>,
    /// Was die Seite kann
    pub can: Abilities,
}

// --- Lesen -----------------------------------------------------------------------------------

/// Liest den ganzen Stand. `session` ist XDG_CURRENT_DESKTOP der App.
pub fn read(runner: &mut dyn Runner, places: &Places, tools: &Tools, session: &str) -> State {
    let mut notes = Vec::new();
    let installed = match runner.run("pacman", &["-Q".to_string()]) {
        Ok(out) if out.code == 0 => parse_installed(&out.text),
        Ok(out) => {
            notes.push(format!("Die Paketdatenbank ließ sich nicht lesen: {}", first_line(&out.text)));
            BTreeMap::new()
        }
        Err(e) => {
            notes.push(format!("Die Paketdatenbank ließ sich nicht lesen: {e}"));
            BTreeMap::new()
        }
    };
    let mut state = State {
        installed: installed.get(PACKAGE).cloned().unwrap_or_default(),
        session: session.to_string(),
        can: Abilities {
            change: tools.change.is_some(),
            logout: session.split(':').any(|s| s.eq_ignore_ascii_case("KDE")),
        },
        ..State::default()
    };
    if !state.installed.is_empty() {
        let text = std::fs::read_to_string(places.at("/usr/share/doc/mikos-vela/STAND")).unwrap_or_default();
        state.stand = text.lines().find_map(|l| l.strip_prefix("Stand:")).map(|s| s.split_whitespace().collect::<Vec<_>>().join(" ")).unwrap_or_default();
    }
    read_available(runner, &mut state);
    state.running = vela_running(places);
    state.cpu = check_cpu(&std::fs::read_to_string(places.at("/proc/cpuinfo")).unwrap_or_default());
    state.gpu = check_gpu(runner);
    state.kernel = check_kernel(&read_trimmed(&places.at("/proc/sys/kernel/osrelease")));
    state.sound = check_sound(&installed);
    if state.installed.is_empty() && !state.available.is_empty() {
        // --noconfirm: Gäbe es mehrere Anbieter einer Abhängigkeit, nähme pacman den ersten, statt zu fragen
        state.to_install = print_list(runner, &["-Sp", "--noconfirm", "--print-format", "%n %v %s", PACKAGE], &mut notes);
    }
    if !state.installed.is_empty() {
        state.to_remove = print_list(runner, &["-Rsp", "--noconfirm", "--print-format", "%n %v", PACKAGE], &mut notes);
    }
    state.blocked = blocked(&state);
    state.installable = state.installed.is_empty() && state.blocked.is_empty();
    state.notes = notes;
    state
}

/// `pacman -Si mikos-vela`: Fassung und Größen in der Paketquelle.
fn read_available(runner: &mut dyn Runner, state: &mut State) {
    let args: Vec<String> = ["LC_ALL=C", "pacman", "-Si", PACKAGE].iter().map(|s| (*s).to_string()).collect();
    let Ok(out) = runner.run("env", &args) else { return };
    if out.code != 0 {
        return;
    }
    for line in out.text.lines() {
        let Some((key, value)) = line.split_once(':') else { continue };
        let value = value.trim().to_string();
        match key.trim() {
            "Version" if state.available.is_empty() => state.available = value,
            // pacman schreibt „38.20 MiB“; hier wie sonst in der App mit Komma
            "Download Size" if state.download.is_empty() => state.download = value.replace('.', ","),
            "Installed Size" if state.installed_size.is_empty() => state.installed_size = value.replace('.', ","),
            _ => {}
        }
    }
}

/// `pacman -Sp/-Rsp --print-format …`: je Paket eine Zeile.
fn print_list(runner: &mut dyn Runner, args: &[&str], notes: &mut Vec<String>) -> Vec<Item> {
    let args: Vec<String> = args.iter().map(|s| (*s).to_string()).collect();
    match runner.run("pacman", &args) {
        Ok(out) if out.code == 0 => out
            .text
            .lines()
            .filter_map(|l| {
                let mut f = l.split_whitespace();
                let name = f.next()?.to_string();
                let version = f.next()?.to_string();
                let size = f.next().and_then(|s| s.parse().ok()).unwrap_or(0);
                // pacman schreibt Hinweise wie „:: …“ oder „warning: …“ dazwischen
                (!name.starts_with("::") && !name.ends_with(':')).then_some(Item { name, version, size })
            })
            .collect(),
        Ok(out) => {
            notes.push(format!("pacman konnte die Paketliste nicht ausrechnen: {}", first_line(&out.text)));
            Vec::new()
        }
        Err(e) => {
            notes.push(format!("pacman konnte die Paketliste nicht ausrechnen: {e}"));
            Vec::new()
        }
    }
}

/// Läuft irgendwo der Hauptprozess von Vela? (/proc/<pid>/comm)
fn vela_running(places: &Places) -> bool {
    let Ok(entries) = std::fs::read_dir(places.at("/proc")) else { return false };
    entries
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().bytes().all(|b| b.is_ascii_digit()))
        .any(|e| read_trimmed(&e.path().join("comm")) == COMPOSITOR)
}

/// x86-64-v3: alle Merkmale auf allen Prozessorkernen (wie `vela-cpu-check`).
fn check_cpu(cpuinfo: &str) -> Check {
    let mut cpus = 0;
    let mut missing: Vec<&str> = Vec::new();
    for line in cpuinfo.lines() {
        let Some((key, value)) = line.split_once(':') else { continue };
        if key.trim() != "flags" {
            continue;
        }
        cpus += 1;
        let flags: Vec<&str> = value.split_whitespace().collect();
        for f in CPU_FLAGS {
            if !flags.contains(&f) && !missing.contains(&f) {
                missing.push(f);
            }
        }
    }
    let model = cpuinfo.lines().find_map(|l| l.split_once(':').filter(|(k, _)| k.trim() == "model name").map(|(_, v)| v.trim().to_string())).unwrap_or_default();
    let named = |s: &str| if model.is_empty() { s.to_string() } else { format!("{model}: {s}") };
    if cpus == 0 {
        Check { ok: false, known: false, detail: "Die Merkmale des Prozessors ließen sich nicht lesen (/proc/cpuinfo).".into() }
    } else if missing.is_empty() {
        Check { ok: true, known: true, detail: named("kann x86-64-v3") }
    } else {
        Check { ok: false, known: true, detail: named(&format!("kann x86-64-v3 nicht (es fehlt: {})", missing.join(", "))) }
    }
}

/// Eine Grafikkarte laut `vulkaninfo --summary`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Device {
    name: String,
    kind: String,
    api: (u32, u32, u32),
    driver: String,
}

/// Der Abschnitt „Devices:“ von `vulkaninfo --summary`: Blöcke „GPU0:“, darin „schlüssel = wert“.
fn parse_devices(text: &str) -> Vec<Device> {
    let mut devices = Vec::new();
    let mut current: Option<Device> = None;
    let mut in_devices = false;
    for line in text.lines() {
        let t = line.trim();
        if t == "Devices:" {
            in_devices = true;
            continue;
        }
        if !in_devices {
            continue;
        }
        if t.starts_with("GPU") && t.ends_with(':') {
            devices.extend(current.take());
            current = Some(Device::default());
            continue;
        }
        let (Some(d), Some((key, value))) = (current.as_mut(), t.split_once('=')) else { continue };
        let value = value.trim();
        match key.trim() {
            "deviceName" => d.name = value.to_string(),
            "deviceType" => d.kind = value.to_string(),
            "driverName" => d.driver = value.to_string(),
            // „1.4.318“, bei älteren vulkaninfo „4206910 (1.3.62)“
            "apiVersion" => d.api = dotted_version(value),
            _ => {}
        }
    }
    devices.extend(current);
    devices
}

/// Die erste Angabe der Form a.b.c in einem Text.
fn dotted_version(text: &str) -> (u32, u32, u32) {
    for word in text.split(|c: char| !(c.is_ascii_digit() || c == '.')) {
        let parts: Vec<u32> = word.split('.').filter_map(|p| p.parse().ok()).collect();
        if parts.len() >= 3 && word.split('.').count() >= 3 {
            return (parts[0], parts[1], parts[2]);
        }
    }
    (0, 0, 0)
}

/// Vulkan 1.4 auf einer echten Grafikkarte (nicht llvmpipe/lavapipe, die auf dem Prozessor rechnen).
fn check_gpu(runner: &mut dyn Runner) -> Check {
    let args: Vec<String> = ["10", "vulkaninfo", "--summary"].iter().map(|s| (*s).to_string()).collect();
    let out = match runner.run("timeout", &args) {
        Ok(out) => out,
        Err(e) => return Check { ok: false, known: false, detail: format!("vulkaninfo ließ sich nicht starten: {e}") },
    };
    let all = parse_devices(&out.text);
    let software = !all.is_empty();
    let devices: Vec<Device> = all.into_iter().filter(|d| d.kind != "PHYSICAL_DEVICE_TYPE_CPU").collect();
    if devices.is_empty() {
        let detail = if out.code == 127 || out.text.contains("No such file") {
            "vulkaninfo fehlt (Paket vulkan-tools) – die Grafik lässt sich nicht prüfen."
        } else if out.code == 124 {
            "vulkaninfo hat nicht rechtzeitig geantwortet – die Grafik lässt sich nicht prüfen."
        } else if software {
            "Keine Grafikkarte mit Vulkan gefunden, nur die Software-Variante auf dem Prozessor (llvmpipe)."
        } else {
            "Keine Grafikkarte mit Vulkan gefunden – ist der Vulkan-Treiber installiert (vulkan-radeon, vulkan-intel oder nvidia-utils)?"
        };
        let known = !(out.code == 127 || out.code == 124 || out.text.contains("No such file"));
        return Check { ok: false, known, detail: detail.into() };
    }
    let describe = |d: &Device| format!("{} (Vulkan {}.{})", d.name, d.api.0, d.api.1);
    match devices.iter().find(|d| (d.api.0, d.api.1) >= (1, 4)) {
        Some(d) => Check { ok: true, known: true, detail: describe(d) },
        None => Check {
            ok: false,
            known: true,
            detail: format!("Vela braucht Vulkan 1.4 – gefunden: {}", devices.iter().map(describe).collect::<Vec<_>>().join(", ")),
        },
    }
}

/// Kernel ab 6.5.
fn check_kernel(release: &str) -> Check {
    let mut parts = release.split(|c: char| !c.is_ascii_digit()).filter(|s| !s.is_empty()).filter_map(|s| s.parse::<u32>().ok());
    match (parts.next(), parts.next()) {
        (Some(a), Some(b)) if (a, b) >= KERNEL_MIN => Check { ok: true, known: true, detail: format!("Linux {release}") },
        (Some(_), Some(_)) => Check { ok: false, known: true, detail: format!("Linux {release} – Vela braucht mindestens {}.{}", KERNEL_MIN.0, KERNEL_MIN.1) },
        _ => Check { ok: false, known: false, detail: "Der laufende Kernel ließ sich nicht lesen.".into() },
    }
}

/// PipeWire und WirePlumber – nur zur Auskunft: Fehlen sie, kommen sie mit Vela.
fn check_sound(installed: &BTreeMap<String, String>) -> Check {
    let missing: Vec<&str> = ["pipewire", "wireplumber"].into_iter().filter(|p| !installed.contains_key(*p)).collect();
    if installed.is_empty() {
        Check { ok: false, known: false, detail: "unbekannt".into() }
    } else if missing.is_empty() {
        Check { ok: true, known: true, detail: "PipeWire und WirePlumber sind da".into() }
    } else {
        Check { ok: false, known: true, detail: format!("{} – {}", missing.join(" und "), if missing.len() == 1 { "fehlt, kommt mit Vela" } else { "fehlen, kommen mit Vela" }) }
    }
}

/// Warum sich Vela hier nicht installieren lässt.
fn blocked(state: &State) -> Vec<String> {
    let mut why = Vec::new();
    if state.available.is_empty() {
        why.push("mikos-vela ist in den Paketquellen nicht zu finden – ist die MikOS-Paketquelle eingetragen?".to_string());
    }
    for (what, check) in [("Prozessor", &state.cpu), ("Grafik", &state.gpu), ("Kernel", &state.kernel)] {
        if !check.ok {
            why.push(format!("{what}: {}", check.detail));
        }
    }
    why
}

// --- Ändern: erst zeigen, dann tun -----------------------------------------------------------

fn mib(bytes: u64) -> String {
    format!("{:.1} MiB", bytes as f64 / 1024.0 / 1024.0).replace('.', ",")
}

/// Was ein Eingriff tun würde: `vela-installieren` oder `vela-entfernen`.
pub fn plan(state: &State, kind: &str) -> Result<Plan, String> {
    if !state.can.change {
        return Err("Das Werkzeug für Änderungen fehlt (/usr/lib/desktop-studio/system-aendern) – mikos-desktop-studio neu installieren.".into());
    }
    match kind {
        "vela-installieren" => {
            if !state.installed.is_empty() {
                return Err(format!("Vela ist schon installiert ({}).", state.installed));
            }
            if !state.blocked.is_empty() {
                return Err(format!("Vela lässt sich hier nicht installieren. {}", state.blocked.join(" ")));
            }
            let mut lines = vec![format!(
                "{PACKAGE} {} aus der MikOS-Paketquelle{}",
                state.available,
                if state.installed_size.is_empty() { String::new() } else { format!(" (Installationsgröße {})", state.installed_size) }
            )];
            let others: Vec<&Item> = state.to_install.iter().filter(|i| i.name != PACKAGE).collect();
            if !others.is_empty() {
                lines.push(format!("dazu {} {}: {}", others.len(), if others.len() == 1 { "Paket" } else { "Pakete" }, others.iter().map(|i| i.name.as_str()).collect::<Vec<_>>().join(", ")));
            }
            let total: u64 = state.to_install.iter().map(|i| i.size).sum();
            if total > 0 {
                lines.push(format!("Herunterzuladen: {}", mib(total)));
            }
            lines.push("Plasma bleibt, wie es ist; Vela kommt als zusätzliche Sitzung dazu.".into());
            Ok(Plan {
                title: "Vela installieren?".into(),
                lines,
                note: format!(
                    "{SNAPSHOT_NOTE} Vela ist Beta-Software. Zum Ausprobieren danach abmelden und im Anmeldebildschirm die Sitzung „Vela“ wählen; \
                     zurück geht es genauso mit „Plasma“."
                ),
                confirm: "Installieren".into(),
                done: "Vela ist installiert. Zum Ausprobieren abmelden und im Anmeldebildschirm die Sitzung „Vela“ wählen.".into(),
                args: vec!["vela-installieren".into()],
            })
        }
        "vela-entfernen" => {
            if state.installed.is_empty() {
                return Err("Vela ist nicht installiert.".into());
            }
            if state.running {
                return Err("Vela läuft gerade – erst abmelden und in Plasma anmelden, dann entfernen.".into());
            }
            let mut lines = vec![format!("{PACKAGE} {}", state.installed)];
            let others: Vec<&Item> = state.to_remove.iter().filter(|i| i.name != PACKAGE).collect();
            if !others.is_empty() {
                lines.push(format!(
                    "dazu {} {}, die nur Vela gebraucht hat: {}",
                    others.len(),
                    if others.len() == 1 { "Paket" } else { "Pakete" },
                    others.iter().map(|i| i.name.as_str()).collect::<Vec<_>>().join(", ")
                ));
            }
            Ok(Plan {
                title: "Vela entfernen?".into(),
                lines,
                note: format!(
                    "{SNAPSHOT_NOTE} Deine Einstellungen von Vela (~/.config/vela) bleiben; geänderte Systemdateien bleiben als .pacsave liegen."
                ),
                confirm: "Entfernen".into(),
                done: "Vela ist entfernt.".into(),
                args: vec!["vela-entfernen".into()],
            })
        }
        _ => Err(format!("Unbekannter Eingriff: {kind}")),
    }
}

impl State {
    /// Als JSON für die Oberfläche.
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_else(|_| "{}".to_string())
    }

    /// Als Text (`desktop-studio --vela`).
    pub fn text(&self) -> String {
        let mut out = vec!["Vela (nur gelesen, nichts geändert)".to_string()];
        out.push(format!(
            "Installiert:     {}",
            if self.installed.is_empty() {
                "nein".to_string()
            } else if self.stand.is_empty() {
                self.installed.clone()
            } else {
                format!("{} (Stand {})", self.installed, self.stand)
            }
        ));
        out.push(format!(
            "Paketquelle:     {}",
            if self.available.is_empty() { "mikos-vela nicht gefunden".to_string() } else { format!("{PACKAGE} {}", self.available) }
        ));
        if self.running {
            out.push("Läuft:           ja (eine Vela-Sitzung ist angemeldet)".to_string());
        }
        let mark = |c: &Check| if c.ok { "ja" } else if c.known { "nein" } else { "unbekannt" };
        out.push(format!("Prozessor:       {} – {}", mark(&self.cpu), self.cpu.detail));
        out.push(format!("Grafik:          {} – {}", mark(&self.gpu), self.gpu.detail));
        out.push(format!("Kernel:          {} – {}", mark(&self.kernel), self.kernel.detail));
        out.push(format!("Ton:             {}", self.sound.detail));
        if self.installed.is_empty() {
            out.push(format!("Installierbar:   {}", if self.installable { "ja".to_string() } else { format!("nein – {}", self.blocked.join(" ")) }));
            let others = self.to_install.iter().filter(|i| i.name != PACKAGE).count();
            if !self.to_install.is_empty() {
                let total: u64 = self.to_install.iter().map(|i| i.size).sum();
                out.push(format!("Käme dazu:       {} Pakete, {} herunterzuladen", others + 1, mib(total)));
            }
        }
        for n in &self.notes {
            out.push(format!("Hinweis:         {n}"));
        }
        out.join("\n")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::run::Output;
    use std::path::PathBuf;

    #[derive(Default)]
    struct Fake {
        answers: Vec<(String, i32, String)>,
        calls: Vec<String>,
    }

    impl Fake {
        fn answer(mut self, prefix: &str, code: i32, text: &str) -> Self {
            self.answers.push((prefix.to_string(), code, text.to_string()));
            self
        }
    }

    impl Runner for Fake {
        fn run(&mut self, program: &str, args: &[String]) -> Result<Output, String> {
            let call = std::iter::once(program.to_string()).chain(args.iter().cloned()).collect::<Vec<_>>().join(" ");
            self.calls.push(call.clone());
            match self.answers.iter().find(|(p, _, _)| call.starts_with(p.as_str())) {
                Some((_, code, text)) => Ok(Output { code: *code, text: text.clone() }),
                None => Err(format!("„{program}“ ist nicht installiert")),
            }
        }
    }

    const FLAGS: &str = "fpu vme de pse tsc msr pae mce cx8 apic sep mtrr pge mca cmov pat pse36 clflush mmx fxsr sse sse2 ss ht syscall nx \
                         pdpe1gb rdtscp lm constant_tsc pni pclmulqdq ssse3 fma cx16 sse4_1 sse4_2 movbe popcnt aes xsave avx f16c rdrand \
                         lahf_lm abm 3dnowprefetch fsgsbase bmi1 avx2 smep bmi2 erms";
    const VULKAN: &str = "==========\nVULKANINFO\n==========\n\nVulkan Instance Version: 1.4.321\n\n\nDevices:\n========\nGPU0:\n\
                          \tapiVersion         = 1.4.318\n\tdriverVersion      = 26.3.1\n\tvendorID           = 0x8086\n\tdeviceID           = 0x9a49\n\
                          \tdeviceType         = PHYSICAL_DEVICE_TYPE_INTEGRATED_GPU\n\tdeviceName         = Intel(R) Iris(R) Xe Graphics (TGL GT2)\n\
                          \tdriverID           = DRIVER_ID_INTEL_OPEN_SOURCE_MESA\n\tdriverName         = Intel open-source Mesa driver\n\
                          GPU1:\n\tapiVersion         = 1.4.318\n\tdeviceType         = PHYSICAL_DEVICE_TYPE_CPU\n\
                          \tdeviceName         = llvmpipe (LLVM 21.1.6, 256 bits)\n\tdriverName         = llvmpipe\n";
    const SI: &str = "Repository      : mikos\nName            : mikos-vela\nVersion         : 0.3.0.r20261211.1238.g27a4f2f.qt6.12.1.m10-1\n\
                      Download Size   : 9.81 MiB\nInstalled Size  : 38.20 MiB\n";

    fn root(name: &str, cpu_flags: &str, kernel: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("ds-vela-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("proc/sys/kernel")).unwrap();
        std::fs::create_dir_all(dir.join("proc/1")).unwrap();
        std::fs::write(dir.join("proc/1/comm"), "systemd\n").unwrap();
        std::fs::write(dir.join("proc/sys/kernel/osrelease"), format!("{kernel}\n")).unwrap();
        let cpu = |n: u32| format!("processor\t: {n}\nmodel name\t: 11th Gen Intel(R) Core(TM) i7-1185G7 @ 3.00GHz\nflags\t\t: {cpu_flags}\n\n");
        std::fs::write(dir.join("proc/cpuinfo"), format!("{}{}", cpu(0), cpu(1))).unwrap();
        dir
    }

    fn tools(change: bool) -> Tools {
        Tools { read: None, change: change.then(|| PathBuf::from("/usr/lib/desktop-studio/system-aendern")), boot: None, rules: None }
    }

    fn runner(installed: &str) -> Fake {
        Fake::default()
            .answer("pacman -Q", 0, &format!("pipewire 1:1.4.9-1\nwireplumber 0.5.12-1\nqt6-base 6.12.1-1\n{installed}"))
            .answer("env LC_ALL=C pacman -Si mikos-vela", 0, SI)
            .answer("timeout 10 vulkaninfo --summary", 0, VULKAN)
            .answer("pacman -Sp --noconfirm --print-format", 0, "mikos-vela 0.3.0.r20261211.1238.g27a4f2f.qt6.12.1.m10-1 10286694\nwlroots0.20 0.20.1-1 1048576\nxdg-desktop-portal-wlr 0.8.1-1 52428\n")
            .answer("pacman -Rsp --noconfirm --print-format", 0, "mikos-vela 0.3.0.r20261211.1238.g27a4f2f.qt6.12.1.m10-1\nwlroots0.20 0.20.1-1\n")
    }

    #[test]
    fn prozessor() {
        assert!(check_cpu(&format!("flags : {FLAGS}")).ok);
        let c = check_cpu(&format!("model name : Alter Prozessor\nflags : {}\nflags : {FLAGS}", FLAGS.replace(" avx2", "").replace(" bmi2", "")));
        assert!(!c.ok && c.known);
        assert_eq!(c.detail, "Alter Prozessor: kann x86-64-v3 nicht (es fehlt: avx2, bmi2)");
        assert!(!check_cpu("").known);
    }

    #[test]
    fn grafik() {
        let d = parse_devices(VULKAN);
        assert_eq!(d.len(), 2);
        assert_eq!((d[0].api, d[0].name.as_str()), ((1, 4, 318), "Intel(R) Iris(R) Xe Graphics (TGL GT2)"));
        let mut r = Fake::default().answer("timeout 10 vulkaninfo", 0, VULKAN);
        assert_eq!(check_gpu(&mut r).detail, "Intel(R) Iris(R) Xe Graphics (TGL GT2) (Vulkan 1.4)");
        // nur Vulkan 1.3 auf der Grafikkarte, 1.4 nur in llvmpipe
        let mut r = Fake::default().answer("timeout 10 vulkaninfo", 0, &VULKAN.replacen("1.4.318", "1.3.296", 1));
        let c = check_gpu(&mut r);
        assert!(!c.ok && c.known && c.detail.contains("(Vulkan 1.3)"), "{c:?}");
        // ältere Schreibweise von vulkaninfo
        assert_eq!(dotted_version("4206910 (1.3.62)"), (1, 3, 62));
        // ohne Grafikkarte (Container): nur llvmpipe
        let mut r = Fake::default().answer("timeout 10 vulkaninfo", 0, "Devices:\n========\nGPU0:\n\tapiVersion = 1.4.318\n\tdeviceType = PHYSICAL_DEVICE_TYPE_CPU\n\tdeviceName = llvmpipe\n");
        let c = check_gpu(&mut r);
        assert!(!c.ok && c.known && c.detail.contains("Software-Variante"));
        // vulkaninfo fehlt
        let mut r = Fake::default().answer("timeout 10 vulkaninfo", 127, "timeout: failed to run command 'vulkaninfo': No such file or directory");
        assert!(!check_gpu(&mut r).known);
        // kein Treiber: vulkaninfo bricht ohne Geräteliste ab
        let mut r = Fake::default().answer("timeout 10 vulkaninfo", 1, "ERROR: [Loader Message] Code 0 : vkCreateInstance: Found no drivers!\nCannot create Vulkan instance.\n");
        let c = check_gpu(&mut r);
        assert!(!c.ok && c.known && c.detail.contains("Vulkan-Treiber"), "{c:?}");
        // hängt
        let mut r = Fake::default().answer("timeout 10 vulkaninfo", 124, "");
        assert!(!check_gpu(&mut r).known);
    }

    #[test]
    fn kernel() {
        assert!(check_kernel("6.18.1-2-cachyos").ok);
        assert!(check_kernel("7.3.8-1-cachyos").ok);
        assert!(!check_kernel("6.1.0-13-amd64").ok);
        assert!(!check_kernel("").known);
    }

    #[test]
    fn installieren() {
        let dir = root("frei", FLAGS, "7.3.8-1-cachyos");
        let mut r = runner("");
        let s = read(&mut r, &Places::under(&dir), &tools(true), "KDE");
        assert!(s.notes.is_empty(), "{:?}", s.notes);
        assert!(s.installable && s.installed.is_empty() && !s.running && s.can.logout);
        assert_eq!(s.available, "0.3.0.r20261211.1238.g27a4f2f.qt6.12.1.m10-1");
        assert_eq!(s.to_install.len(), 3);
        assert_eq!(s.installed_size, "38,20 MiB");
        let p = plan(&s, "vela-installieren").unwrap();
        assert_eq!(p.args, vec!["vela-installieren"]);
        assert_eq!(p.lines[1], "dazu 2 Pakete: wlroots0.20, xdg-desktop-portal-wlr");
        assert_eq!(p.lines[2], "Herunterzuladen: 10,9 MiB");
        assert!(p.note.contains("Beta-Software"));
        assert!(plan(&s, "vela-entfernen").unwrap_err().contains("nicht installiert"));
        let text = s.text();
        assert!(text.contains("Installierbar:   ja"), "{text}");
        assert!(text.contains("Grafik:          ja – Intel(R) Iris(R) Xe Graphics (TGL GT2) (Vulkan 1.4)"), "{text}");
        assert!(text.contains("Käme dazu:       3 Pakete, 10,9 MiB herunterzuladen"), "{text}");
        // ohne Werkzeug
        let s2 = read(&mut runner(""), &Places::under(&dir), &tools(false), "KDE");
        assert!(plan(&s2, "vela-installieren").unwrap_err().contains("Werkzeug"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn gesperrt() {
        let dir = root("alt", &FLAGS.replace(" avx2", ""), "6.1.0-13-amd64");
        let mut r = runner("").answer("timeout 10 vulkaninfo", 0, "");
        r.answers.retain(|(p, _, t)| !(p.starts_with("timeout") && t.contains("Iris")));
        let s = read(&mut r, &Places::under(&dir), &tools(true), "KDE");
        assert!(!s.installable);
        assert_eq!(s.blocked.len(), 3, "{:?}", s.blocked);
        let e = plan(&s, "vela-installieren").unwrap_err();
        assert!(e.contains("avx2") && e.contains("Vulkan") && e.contains("6.5"), "{e}");
        // nicht in der Paketquelle
        let dir2 = root("ohne-quelle", FLAGS, "7.3.8-1-cachyos");
        let mut r = runner("");
        r.answers.retain(|(p, _, _)| !p.contains("-Si"));
        let s = read(&mut r, &Places::under(&dir2), &tools(true), "KDE");
        assert!(!s.installable && s.blocked[0].contains("Paketquelle"));
        assert!(!r.calls.iter().any(|c| c.contains("-Sp")));
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::remove_dir_all(&dir2);
    }

    #[test]
    fn entfernen() {
        let dir = root("da", FLAGS, "7.3.8-1-cachyos");
        std::fs::create_dir_all(dir.join("usr/share/doc/mikos-vela")).unwrap();
        std::fs::write(dir.join("usr/share/doc/mikos-vela/STAND"), "Vela für MikOS, gebaut aus https://github.com/erebus04/vela\n\nStand:  27a4f2f  i18n: add German (de) translation (#377)\n        vom 11.12.2026 12:38\nQt:     6.12.1-1\n").unwrap();
        let mut r = runner("mikos-vela 0.3.0.r20261211.1238.g27a4f2f.qt6.12.1.m10-1\n");
        let s = read(&mut r, &Places::under(&dir), &tools(true), "KDE");
        assert_eq!(s.stand, "27a4f2f i18n: add German (de) translation (#377)");
        assert!(!s.installable && !r.calls.iter().any(|c| c.contains("-Sp")));
        let p = plan(&s, "vela-entfernen").unwrap();
        assert_eq!(p.lines, vec!["mikos-vela 0.3.0.r20261211.1238.g27a4f2f.qt6.12.1.m10-1", "dazu 1 Paket, die nur Vela gebraucht hat: wlroots0.20"]);
        assert!(plan(&s, "vela-installieren").unwrap_err().contains("schon installiert"));
        // läuft gerade: nicht entfernen
        std::fs::create_dir_all(dir.join("proc/4711")).unwrap();
        std::fs::write(dir.join("proc/4711/comm"), "vela-compositor\n").unwrap();
        let s = read(&mut runner("mikos-vela 0.3.0-1\n"), &Places::under(&dir), &tools(true), "Vela");
        assert!(s.running && !s.can.logout);
        assert!(plan(&s, "vela-entfernen").unwrap_err().contains("läuft gerade"));
        assert!(s.text().contains("Läuft:           ja"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}

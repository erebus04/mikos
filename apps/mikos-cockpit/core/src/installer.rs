//! Seite „Installieren“ (seit 0.38): die Oberfläche für den Installer des Live-Systems.
//!
//! Installiert wird weiterhin von `mikos-installieren` (`iso/overlay/…/usr/local/bin/mikos-installieren`):
//! ganze Platte, automatisch aufgeteilt, wie bisher. Dieses Modul fragt nur ab, was das Skript sonst im
//! Terminal fragt, prüft die Angaben nach denselben Regeln, schreibt sie in eine Datei für
//! `--antworten` und liest am Lauf mit, bei welchem Schritt er ist. Die Regeln des Skripts bleiben
//! maßgeblich – es prüft alles noch einmal.
//!
//! Wo es die Seite gibt: nur im Live-System des MikOS-ISO ([`available`]). Gestartet wird der Installer
//! mit `sudo -n` (der Benutzer des Live-Systems darf das ohne Passwort) und nur von seinem festen Pfad,
//! wenn die Datei root gehört und nur ihr Besitzer sie ändern darf.
//!
//! Die Antworten enthalten Passwörter: Die Datei liegt im Laufzeitordner des Benutzers
//! (`$XDG_RUNTIME_DIR`, Arbeitsspeicher, nur für ihn lesbar), wird mit den Rechten 0600 neu angelegt und
//! gelöscht, sobald der Installer sie gelesen hat – spätestens, wenn er endet.

use std::io::Write as _;
use std::os::unix::fs::OpenOptionsExt as _;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::run::Runner;

/// Fester Pfad des Installers im Live-System.
pub const TOOL: &str = "/usr/local/bin/mikos-installieren";
/// Daran ist das Live-System des ISO zu erkennen (archiso hängt dort sein Medium ein).
pub const LIVE_MARK: &str = "/run/archiso";
/// Kleinste Platte, die der Installer annimmt.
pub const MIN_BYTES: u64 = 30 * 1024 * 1024 * 1024;

/// Die Schritte des Installers in ihrer Reihenfolge, wie er sie ausgibt (`==> …`). Ein Test vergleicht die
/// Liste mit dem Skript im Repo.
pub const STEPS: [&str; 13] = [
    "Voraussetzungen",
    "Platte",
    "Angaben",
    "Partitionen und Dateisysteme",
    "Grundsystem (pacstrap)",
    "Einstellungen",
    "Bootmanager (Limine)",
    "Kernel, Desktop und MikOS (pacstrap) – das dauert",
    "Benutzer",
    "Dienste",
    "MikOS einrichten (mikos-apply)",
    "Prüfen",
    "Fertig",
];
/// Ab diesem Schritt hat der Installer die Antworten gelesen und die Platte angefasst.
pub const STEP_OF_NO_RETURN: usize = 3;

/// Gibt es die Seite? Nur im Live-System, und nur mit einem Installer, dem zu trauen ist.
pub fn available(root: &Path) -> bool {
    use std::os::unix::fs::MetadataExt as _;
    let at = |absolute: &str| root.join(absolute.trim_start_matches('/'));
    let tool = at(TOOL);
    // Im echten System muss der Installer root gehören; unter einer anderen Wurzel (Tests, Selbsttest) genügt,
    // dass nur der Besitzer ihn ändern darf.
    let owned = root != Path::new("/") || std::fs::metadata(&tool).is_ok_and(|m| m.uid() == 0);
    at(LIVE_MARK).is_dir() && owned && crate::run::trusted_tool(&tool)
}

/// Eine Platte zur Wahl.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Disk {
    /// `/dev/nvme0n1`
    pub path: String,
    pub bytes: u64,
    /// „476,9 GiB“
    pub size: String,
    /// Modell, wie die Platte es nennt (kann leer sein)
    pub model: String,
    /// groß genug?
    pub fits: bool,
}

fn gib(bytes: u64) -> String {
    format!("{:.1} GiB", bytes as f64 / 1024.0 / 1024.0 / 1024.0).replace('.', ",")
}

fn plain_device(path: &str) -> bool {
    path.strip_prefix("/dev/").is_some_and(|name| !name.is_empty() && name.len() <= 32 && name.bytes().all(|b| b.is_ascii_alphanumeric()))
}

/// Liest die Ausgabe von `mikos-installieren --platten`: je Zeile Gerät, Bytes, Modell (Tabulator).
pub fn parse_disks(text: &str) -> Vec<Disk> {
    text.lines()
        .filter_map(|line| {
            let mut parts = line.split('\t');
            let path = parts.next()?.trim();
            let bytes: u64 = parts.next()?.trim().parse().ok()?;
            let model: String = parts.next().unwrap_or("").chars().filter(|c| !c.is_control()).take(60).collect();
            plain_device(path).then(|| Disk { path: path.to_string(), bytes, size: gib(bytes), model: model.trim().to_string(), fits: bytes >= MIN_BYTES })
        })
        .collect()
}

/// Fragt den Installer, welche Platten zur Wahl stehen (ohne root, ändert nichts).
pub fn disks(runner: &mut dyn Runner, tool: &Path) -> Result<Vec<Disk>, String> {
    let out = runner.run(&tool.to_string_lossy(), &["--platten".to_string()]).map_err(|e| format!("Der Installer lässt sich nicht starten: {e}"))?;
    if out.code != 0 {
        return Err(format!("Der Installer nennt keine Platten ({}).", out.text.lines().last().unwrap_or("ohne Meldung")));
    }
    Ok(parse_disks(&out.text))
}

/// Was die Seite abfragt.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Answers {
    pub disk: String,
    pub hostname: String,
    pub user: String,
    pub full_name: String,
    pub password: String,
    pub password_again: String,
    pub encrypt: bool,
    pub disk_password: String,
    pub disk_password_again: String,
    /// „Alles auf dieser Platte wird gelöscht“ ist angekreuzt
    pub confirmed: bool,
}

/// Ein Einwand gegen eine Angabe.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Objection {
    /// Feld wie in [`Answers`] (camelCase): `disk`, `hostname`, `user`, `fullName`, `password`, `diskPassword`, `confirmed`
    pub field: &'static str,
    pub text: String,
}

fn objection(field: &'static str, text: &str) -> Objection {
    Objection { field, text: text.to_string() }
}

/// Das Kennwort für die Platte wird beim Start mit deutscher Tastatur getippt, bevor irgendetwas anderes läuft:
/// mindestens 8 Zeichen, nur druckbare ASCII-Zeichen (keine Umlaute, kein ß) – die Regel des Installers.
pub fn disk_password_ok(password: &str) -> bool {
    password.chars().count() >= 8 && password.bytes().all(|b| (0x20..=0x7e).contains(&b))
}

/// Prüft die Angaben nach den Regeln des Installers. Leer: nichts einzuwenden.
pub fn check(answers: &Answers, disks: &[Disk]) -> Vec<Objection> {
    let mut list = Vec::new();
    match disks.iter().find(|d| d.path == answers.disk) {
        None if answers.disk.is_empty() => list.push(objection("disk", "Bitte eine Platte wählen.")),
        None => list.push(objection("disk", "Diese Platte steht nicht zur Wahl.")),
        Some(d) if !d.fits => list.push(objection("disk", "Die Platte ist zu klein – gebraucht werden mindestens 30 GiB.")),
        Some(_) => {}
    }
    let host = answers.hostname.as_bytes();
    let host_ok = !host.is_empty() && host.len() <= 63 && host[0].is_ascii_alphanumeric() && host.iter().all(|b| b.is_ascii_alphanumeric() || *b == b'-');
    if !host_ok {
        list.push(objection("hostname", "Der Name des Rechners darf nur Buchstaben (ohne Umlaute), Ziffern und - enthalten und muss mit einem Buchstaben oder einer Ziffer beginnen."));
    }
    let user = answers.user.as_bytes();
    let user_ok = !user.is_empty()
        && user.len() <= 32
        && (user[0].is_ascii_lowercase() || user[0] == b'_')
        && user.iter().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-'))
        && answers.user != "root";
    if !user_ok {
        list.push(objection("user", "Der Benutzername: Kleinbuchstaben (ohne Umlaute), Ziffern, - und _, beginnend mit einem Buchstaben; nicht „root“."));
    }
    if answers.full_name.contains(':') || answers.full_name.chars().any(char::is_control) || answers.full_name.chars().count() > 80 {
        list.push(objection("fullName", "Der volle Name darf keinen Doppelpunkt enthalten und höchstens 80 Zeichen lang sein."));
    }
    if answers.password.is_empty() {
        list.push(objection("password", "Bitte ein Passwort eingeben."));
    } else if answers.password.chars().any(char::is_control) {
        list.push(objection("password", "Das Passwort enthält ein Zeichen, das sich nicht tippen lässt."));
    } else if answers.password != answers.password_again {
        list.push(objection("password", "Die beiden Passwörter sind verschieden."));
    }
    if answers.encrypt {
        if !disk_password_ok(&answers.disk_password) {
            list.push(objection("diskPassword", "Das Kennwort für die Platte: mindestens 8 Zeichen; Buchstaben ohne Umlaute, Ziffern, Satzzeichen."));
        } else if answers.disk_password != answers.disk_password_again {
            list.push(objection("diskPassword", "Die beiden Kennwörter für die Platte sind verschieden."));
        }
    }
    if !answers.confirmed {
        list.push(objection("confirmed", "Bitte bestätigen, dass die Platte gelöscht werden darf."));
    }
    list
}

/// Der Inhalt der Datei für `mikos-installieren --antworten`. Nur nach [`check`] ohne Einwand aufrufen.
pub fn answers_text(answers: &Answers) -> String {
    let full_name = if answers.full_name.trim().is_empty() { answers.user.as_str() } else { answers.full_name.trim() };
    let mut text = format!("ZIEL={}\nRECHNER={}\nBENUTZER={}\nNAME={}\nPASSWORT={}\n", answers.disk, answers.hostname, answers.user, full_name, answers.password);
    if answers.encrypt {
        text.push_str(&format!("VERSCHLUESSELN=j\nPLATTENKENNWORT={}\n", answers.disk_password));
    } else {
        text.push_str("VERSCHLUESSELN=n\n");
    }
    text.push_str("LOESCHEN=JA\n");
    text
}

/// Legt die Datei mit den Antworten an: im Laufzeitordner des Benutzers, neu, nur für ihn lesbar.
pub fn write_answers(runtime_dir: &Path, answers: &Answers, now: u64) -> Result<PathBuf, String> {
    let path = runtime_dir.join(format!("mikos-cockpit-installieren-{}-{now}.antworten", std::process::id()));
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&path)
        .map_err(|e| format!("Die Angaben lassen sich nicht ablegen ({}): {e}", path.display()))?;
    file.write_all(answers_text(answers).as_bytes()).map_err(|e| format!("Die Angaben lassen sich nicht schreiben: {e}"))?;
    Ok(path)
}

/// Löscht die Datei mit den Antworten (fehlt sie schon, ist das recht).
pub fn remove_answers(path: &Path) {
    let _ = std::fs::remove_file(path);
}

/// Welcher Schritt beginnt mit dieser Zeile der Ausgabe? (`==> Platte` → 1)
pub fn step_of(line: &str) -> Option<usize> {
    let name = crate::run::strip_ansi(line);
    let name = name.trim().strip_prefix("==> ")?;
    STEPS.iter().position(|s| *s == name)
}

/// Die Fehlermeldung des Installers in einer Zeile der Ausgabe (`FEHLER: …`).
pub fn error_of(line: &str) -> Option<String> {
    let text = crate::run::strip_ansi(line);
    text.trim().strip_prefix("FEHLER: ").map(|t| t.split_whitespace().collect::<Vec<_>>().join(" "))
}

/// Die Aufrufzeile: `sudo -n systemd-inhibit … <Installer> --antworten <Datei>`. systemd-inhibit hält den Rechner
/// während der Installation wach (kein Bildschirm-aus, keine Bereitschaft, auch nicht beim Zuklappen) – wie die
/// Begrüßung im Terminal es bisher tat.
pub fn command(tool: &Path, answers: &Path) -> (String, Vec<String>) {
    let args = ["-n", "systemd-inhibit", "--what=idle:sleep:handle-lid-switch", "--who=MikOS", "--why=Installation läuft"];
    let mut args: Vec<String> = args.iter().map(|a| (*a).to_string()).collect();
    args.extend([tool.to_string_lossy().into_owned(), "--antworten".to_string(), answers.to_string_lossy().into_owned()]);
    ("sudo".to_string(), args)
}

/// Startet den Installer und gibt jede Zeile seiner Ausgabe weiter. Die Datei mit den Antworten wird gelöscht,
/// sobald der Installer die Platte anfasst (er hat sie dann gelesen), und in jedem Fall am Ende.
/// Ergebnis: geklappt, und ein Satz dazu.
pub fn run(runner: &mut dyn Runner, tool: &Path, answers_file: &Path, on_line: &mut dyn FnMut(&str)) -> (bool, String) {
    let (program, args) = command(tool, answers_file);
    let mut failure: Option<String> = None;
    let mut reached = 0usize;
    let result = runner.run_lines(&program, &args, &mut |line| {
        if let Some(step) = step_of(line) {
            reached = step;
            if step >= STEP_OF_NO_RETURN {
                remove_answers(answers_file);
            }
        }
        if let Some(text) = error_of(line) {
            failure = Some(text);
        }
        on_line(line);
    });
    remove_answers(answers_file);
    match result {
        Err(e) => (false, format!("Der Installer ließ sich nicht starten: {e}")),
        Ok(out) if out.code == 0 && reached == STEPS.len() - 1 => (true, "MikOS ist installiert. Das Medium entfernen und neu starten.".to_string()),
        Ok(out) => {
            let why = failure.unwrap_or_else(|| format!("Der Installer endete mit Rückgabe {} beim Schritt „{}“.", out.code, STEPS[reached]));
            let touched = if reached >= STEP_OF_NO_RETURN { " Die Platte ist bereits verändert." } else { " An der Platte wurde nichts geändert." };
            (false, format!("{why}{touched} Protokoll: /var/log/mikos-installieren.log"))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::run::{Output, RecordingRunner};
    use std::os::unix::fs::PermissionsExt as _;

    fn good() -> Answers {
        Answers {
            disk: "/dev/nvme0n1".into(),
            hostname: "mikos".into(),
            user: "anna".into(),
            full_name: "Anna Beispiel".into(),
            password: "geheim=".into(),
            password_again: "geheim=".into(),
            confirmed: true,
            ..Answers::default()
        }
    }

    fn two_disks() -> Vec<Disk> {
        parse_disks("/dev/nvme0n1\t512110190592\tSamsung SSD 980\n/dev/sda\t16000000000\tUSB Stick\n")
    }

    #[test]
    fn die_schritte_sind_die_des_installers_im_repo() {
        let script = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../iso/overlay/airootfs/usr/local/bin/mikos-installieren"))
            .expect("der Installer fehlt im Repo");
        let in_script: Vec<&str> = script.lines().filter_map(|l| l.strip_prefix("step \"")).filter_map(|l| l.strip_suffix('"')).collect();
        assert_eq!(in_script, STEPS, "STEPS und die Schritte von mikos-installieren weichen ab");
        assert_eq!(STEPS[STEP_OF_NO_RETURN], "Partitionen und Dateisysteme");
        // der feste Pfad und die Schalter, auf die sich die Seite verlässt
        assert!(script.contains("--platten) ONLY_DISKS=1") && script.contains("--antworten) ANSWERS="));
        for key in ["ZIEL", "RECHNER", "BENUTZER", "NAME", "PASSWORT", "VERSCHLUESSELN", "PLATTENKENNWORT", "LOESCHEN"] {
            assert!(script.contains(&format!("A[{key}]")) || script.contains(&format!("ask {key} ")), "der Installer kennt {key} nicht");
        }
    }

    #[test]
    fn platten_lesen() {
        let disks = parse_disks("/dev/nvme0n1\t512110190592\tSamsung SSD 980\n/dev/sda\t16000000000\t\n/dev/../x\t1\tböse\nkaputt\n/dev/vda\tviel\tx\n");
        assert_eq!(disks.len(), 2);
        assert_eq!((disks[0].path.as_str(), disks[0].size.as_str(), disks[0].model.as_str(), disks[0].fits), ("/dev/nvme0n1", "476,9 GiB", "Samsung SSD 980", true));
        assert_eq!((disks[1].path.as_str(), disks[1].model.as_str(), disks[1].fits), ("/dev/sda", "", false));
        let mut runner = RecordingRunner::default();
        assert!(disks_from(&mut runner).is_empty());
        assert_eq!(runner.calls, [["/x/mikos-installieren", "--platten"]]);
        let mut failing = RecordingRunner { failing: vec![("/x/mikos-installieren".into(), "lsblk: nicht gefunden".into())], ..RecordingRunner::default() };
        assert!(super::disks(&mut failing, Path::new("/x/mikos-installieren")).unwrap_err().contains("lsblk"));
    }

    fn disks_from(runner: &mut RecordingRunner) -> Vec<Disk> {
        super::disks(runner, Path::new("/x/mikos-installieren")).unwrap()
    }

    #[test]
    fn angaben_pruefen_wie_der_installer() {
        let disks = two_disks();
        assert!(check(&good(), &disks).is_empty());
        let fields = |a: &Answers| check(a, &disks).into_iter().map(|o| o.field).collect::<Vec<_>>();
        assert_eq!(fields(&Answers::default()), ["disk", "hostname", "user", "password", "confirmed"]);
        assert_eq!(fields(&Answers { disk: "/dev/sda".into(), ..good() }), ["disk"], "zu klein");
        assert_eq!(fields(&Answers { disk: "/dev/sdz".into(), ..good() }), ["disk"], "steht nicht zur Wahl");
        for host in ["", "-vorn", "mit leer", "büro", &"a".repeat(64)] {
            assert_eq!(fields(&Answers { hostname: host.into(), ..good() }), ["hostname"], "{host}");
        }
        assert!(fields(&Answers { hostname: "PC-7".into(), ..good() }).is_empty());
        for user in ["", "Anna", "1anna", "root", "an na", "jörg", &"a".repeat(33)] {
            assert_eq!(fields(&Answers { user: user.into(), ..good() }), ["user"], "{user}");
        }
        assert!(fields(&Answers { user: "_a-1".into(), ..good() }).is_empty());
        assert_eq!(fields(&Answers { full_name: "A:B".into(), ..good() }), ["fullName"]);
        assert_eq!(fields(&Answers { password_again: "anders".into(), ..good() }), ["password"]);
        assert_eq!(fields(&Answers { password: "a\nb".into(), password_again: "a\nb".into(), ..good() }), ["password"]);
        // Verschlüsselung: Regel des Installers
        let crypt = |p: &str, again: &str| Answers { encrypt: true, disk_password: p.into(), disk_password_again: again.into(), ..good() };
        assert_eq!(fields(&crypt("kurz", "kurz")), ["diskPassword"]);
        assert_eq!(fields(&crypt("mit-ümlaut-lang", "mit-ümlaut-lang")), ["diskPassword"]);
        assert_eq!(fields(&crypt("lang genug 1!", "lang genug 2!")), ["diskPassword"]);
        assert!(fields(&crypt("lang genug 1!", "lang genug 1!")).is_empty());
        assert_eq!(fields(&Answers { confirmed: false, ..good() }), ["confirmed"]);
    }

    #[test]
    fn die_datei_fuer_den_installer() {
        assert_eq!(answers_text(&good()), "ZIEL=/dev/nvme0n1\nRECHNER=mikos\nBENUTZER=anna\nNAME=Anna Beispiel\nPASSWORT=geheim=\nVERSCHLUESSELN=n\nLOESCHEN=JA\n");
        let crypt = Answers { encrypt: true, disk_password: "lang genug 1!".into(), disk_password_again: "lang genug 1!".into(), full_name: "  ".into(), ..good() };
        let text = answers_text(&crypt);
        assert!(text.contains("NAME=anna\n") && text.contains("VERSCHLUESSELN=j\nPLATTENKENNWORT=lang genug 1!\n"), "{text}");
        // angelegt wird sie neu, nur für den Benutzer lesbar
        let dir = std::env::temp_dir().join(format!("mikos-installer-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = write_answers(&dir, &good(), 7).unwrap();
        assert_eq!(std::fs::metadata(&path).unwrap().permissions().mode() & 0o777, 0o600);
        assert_eq!(std::fs::read_to_string(&path).unwrap(), answers_text(&good()));
        assert!(write_answers(&dir, &good(), 7).is_err(), "eine vorhandene Datei wird nicht überschrieben");
        remove_answers(&path);
        remove_answers(&path);
        assert!(!path.exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// Spielt die Ausgabe eines Laufs ab.
    struct Ablauf {
        zeilen: Vec<&'static str>,
        code: i32,
        aufruf: Vec<String>,
        datei_bei_zeile: Vec<bool>,
        datei: PathBuf,
    }

    impl Runner for Ablauf {
        fn run(&mut self, _: &str, _: &[String]) -> Result<Output, String> {
            unreachable!("der Installer läuft zeilenweise")
        }

        fn run_lines(&mut self, program: &str, args: &[String], on_line: &mut dyn FnMut(&str)) -> Result<Output, String> {
            self.aufruf = std::iter::once(program.to_string()).chain(args.iter().cloned()).collect();
            for line in &self.zeilen {
                on_line(line);
                self.datei_bei_zeile.push(self.datei.exists());
            }
            Ok(Output { code: self.code, text: String::new() })
        }
    }

    fn lauf(zeilen: Vec<&'static str>, code: i32, name: &str) -> ((bool, String), Ablauf, Vec<String>) {
        let datei = std::env::temp_dir().join(format!("mikos-installer-lauf-{}-{name}", std::process::id()));
        std::fs::write(&datei, "PASSWORT=x\n").unwrap();
        let mut ablauf = Ablauf { zeilen, code, aufruf: Vec::new(), datei_bei_zeile: Vec::new(), datei: datei.clone() };
        let mut gesehen = Vec::new();
        let ergebnis = run(&mut ablauf, Path::new(TOOL), &datei, &mut |l| gesehen.push(l.to_string()));
        assert!(!datei.exists(), "die Antworten sind am Ende in jedem Fall gelöscht");
        (ergebnis, ablauf, gesehen)
    }

    #[test]
    fn ein_lauf_der_gelingt() {
        let zeilen: Vec<&'static str> = vec![
            "\u{1b}[38;2;108;180;238m\u{1b}[1m==> Voraussetzungen\u{1b}[0m", "    Start über UEFI", "==> Platte", "==> Angaben",
            "==> Partitionen und Dateisysteme", "==> Grundsystem (pacstrap)", "==> Einstellungen", "==> Bootmanager (Limine)",
            "==> Kernel, Desktop und MikOS (pacstrap) – das dauert", "==> Benutzer", "==> Dienste", "==> MikOS einrichten (mikos-apply)", "==> Prüfen", "==> Fertig",
        ];
        let ((ok, text), ablauf, gesehen) = lauf(zeilen, 0, "gut");
        assert!(ok && text.starts_with("MikOS ist installiert."), "{text}");
        assert_eq!(ablauf.aufruf[..8], ["sudo", "-n", "systemd-inhibit", "--what=idle:sleep:handle-lid-switch", "--who=MikOS", "--why=Installation läuft", TOOL, "--antworten"]);
        assert_eq!(gesehen.len(), 14);
        // die Antworten liegen bis „Angaben“ bereit und sind ab „Partitionen und Dateisysteme“ gelöscht
        assert_eq!(ablauf.datei_bei_zeile[..5], [true, true, true, true, false]);
        assert_eq!(step_of("==> Unbekannt"), None);
        assert_eq!(step_of("    ==> Platte"), Some(1));
    }

    #[test]
    fn ein_lauf_der_scheitert() {
        // vor der Platte: nichts geändert
        let ((ok, text), _, _) = lauf(vec!["==> Voraussetzungen", "\u{1b}[31m\u{1b}[1mFEHLER: Keine Verbindung zur MikOS-Paketquelle (…). Ist das Netz da?\u{1b}[0m"], 1, "netz");
        assert!(!ok && text.starts_with("Keine Verbindung zur MikOS-Paketquelle") && text.contains("An der Platte wurde nichts geändert."), "{text}");
        // danach: die Platte ist verändert; ohne FEHLER-Zeile nennt der Satz Schritt und Rückgabe
        let ((ok, text), _, _) = lauf(vec!["==> Voraussetzungen", "==> Platte", "==> Angaben", "==> Partitionen und Dateisysteme", "==> Grundsystem (pacstrap)"], 1, "pacstrap");
        assert!(!ok && text.contains("Rückgabe 1 beim Schritt „Grundsystem (pacstrap)“") && text.contains("Die Platte ist bereits verändert."), "{text}");
        // Rückgabe 0, aber „Fertig“ nie erreicht: gilt nicht als gelungen
        let ((ok, _), _, _) = lauf(vec!["==> Voraussetzungen"], 0, "halb");
        assert!(!ok);
    }

    #[test]
    fn nur_im_live_system_und_nur_mit_geschuetztem_installer() {
        let root = std::env::temp_dir().join(format!("mikos-installer-ort-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        assert!(!available(&root));
        std::fs::create_dir_all(root.join("usr/local/bin")).unwrap();
        std::fs::write(root.join("usr/local/bin/mikos-installieren"), "#!/bin/sh\n").unwrap();
        assert!(!available(&root), "ohne /run/archiso ist es kein Live-System");
        std::fs::create_dir_all(root.join("run/archiso")).unwrap();
        // Die Datei gehört hier dem Benutzer, der die Tests ausführt: Als root (Paketbau im Container) gilt sie als
        // geschützt, sonst nicht – in beiden Fällen entscheidet trusted_tool.
        assert_eq!(available(&root), crate::run::trusted_tool(&root.join("usr/local/bin/mikos-installieren")));
        std::fs::set_permissions(root.join("usr/local/bin/mikos-installieren"), std::fs::Permissions::from_mode(0o777)).unwrap();
        assert!(!available(&root), "für alle schreibbar: nicht vertrauenswürdig");
        std::fs::remove_dir_all(&root).unwrap();
    }
}

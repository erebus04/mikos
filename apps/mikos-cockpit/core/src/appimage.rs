//! AppImages (seit 0.28): Dateien ins Startmenü aufnehmen, ihre Quelle festhalten und neuere
//! Fassungen anbieten.
//!
//! - **Ablage:** `~/Applications`. Je App ein Starter `mikos-appimage-<kennung>.desktop` unter
//!   `~/.local/share/applications`; er trägt in `X-MikOS-*`-Zeilen, was die App dazu weiß (Datei,
//!   Quelle, Stand). Die Starter sind das einzige Verzeichnis – es gibt keine zweite Liste, die
//!   davon abweichen könnte.
//! - **Quelle:** ein Projekt bei GitHub, GitLab oder Codeberg/Gitea/Forgejo – oder eine feste
//!   https-Adresse (einer `.zsync`-Datei oder der AppImage-Datei selbst); vom Benutzer genannt oder
//!   aus der im AppImage eingebetteten Angabe gelesen (ELF-Abschnitt `.upd_info`,
//!   AppImage-Spezifikation). Siehe [`Source`]. Gefragt wird immer ohne Anmeldung und nur über https.
//! - **Lesen ohne Starten:** Name, Symbol und Fassung kommen aus dem Dateisystem im AppImage
//!   (`unsquashfs` ab dem Ende des ELF-Kopfteils). Das AppImage wird dafür **nicht** ausgeführt.
//!   Geht das nicht (anderes Dateisystem, Typ 1), bleibt der Dateiname.
//! - **Prüfen:** Heruntergeladenes muss eine ELF-Datei sein und zu den Angaben der Quelle passen –
//!   so weit sie welche macht: Größe und SHA-256 (GitHub), Größe und SHA-1 (.zsync-Datei), nur
//!   Größe (Gitea, feste Adresse mit Längenangabe) oder nichts (GitLab). Was geprüft wurde, sagt
//!   die Meldung nach dem Laden. Den Inhalt prüft niemand: Ein AppImage läuft ohne Sandbox mit den
//!   Rechten des Benutzers.
//! - **Ohne Verwalterrechte:** alles liegt im Ordner des Benutzers; `pkexec` kommt nicht vor.
//!
//! Befehle laufen über [`Runner`] (`unsquashfs`, `curl`, `sha256sum`, `sha1sum`), damit Tests ohne Netz und
//! ohne die Programme auskommen.

use std::collections::BTreeMap;
use std::fs;
use std::io::{Read, Seek, SeekFrom};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::env::Env;
use crate::run::Runner;

/// Vorsilbe der Starter-Dateien.
pub const ENTRY_PREFIX: &str = "mikos-appimage-";
/// So lange gilt eine Abfrage bei GitHub (Sekunden). Ohne Anmeldung erlaubt GitHub 60 Abfragen je
/// Stunde und Anschluss.
pub const CHECK_INTERVAL: u64 = 6 * 3600;
/// Größte Datei, die heruntergeladen wird (4 GiB).
const MAX_DOWNLOAD: u64 = 4 << 30;
/// Größtes Symbol, das übernommen wird.
const MAX_ICON: u64 = 4 << 20;

/// Wo alles liegt.
#[derive(Debug, Clone)]
pub struct Paths {
    /// `~/Applications`
    pub apps: PathBuf,
    /// `~/.local/share/applications`
    pub entries: PathBuf,
    /// Symbole der AppImages
    pub icons: PathBuf,
    /// Zwischenablage (Auspacken, Stand der Abfragen)
    pub cache: PathBuf,
}

impl Paths {
    pub fn from_env(env: &Env) -> Self {
        let cache = std::env::var_os("XDG_CACHE_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .unwrap_or_else(|| env.home.join(".cache"))
            .join(crate::env::APP_DIR);
        Self { apps: env.home.join("Applications"), entries: env.data_home.join("applications"), icons: env.app_data().join("appimage-icons"), cache }
    }

    /// Alles unter einem Ordner (Tests).
    pub fn under(root: &Path) -> Self {
        Self { apps: root.join("Applications"), entries: root.join("share/applications"), icons: root.join("share/icons"), cache: root.join("cache") }
    }

    fn entry_file(&self, id: &str) -> PathBuf {
        self.entries.join(format!("{ENTRY_PREFIX}{id}.desktop"))
    }

    fn state_file(&self) -> PathBuf {
        self.cache.join("appimage-updates.json")
    }
}

/// Woher neue Fassungen kommen. Fünf Arten (seit 0.31; vorher nur GitHub):
///
/// - `""` – ein GitHub-Projekt (`github:besitzer/projekt`)
/// - `gitlab` – ein Projekt bei GitLab (gitlab.com oder ein eigener Server): `gitlab:host/gruppe/projekt`
/// - `gitea` – ein Projekt bei Codeberg, Gitea oder Forgejo: `gitea:host/besitzer/projekt`
/// - `zsync` – eine feste Adresse einer `.zsync`-Datei, wie AppImages sie in sich tragen
///   (`zsync:https://…/App-latest-x86_64.AppImage.zsync`); daraus Länge, Prüfsumme und Adresse der Datei
/// - `url` – eine feste Adresse der AppImage-Datei selbst (`url:https://…/App.AppImage`); „neuer“
///   erkennt MikOS Cockpit hier nur an den Angaben des Servers (ETag, Änderungsdatum, Länge)
#[derive(Debug, Clone, PartialEq, Eq, Default, Deserialize)]
#[serde(default)]
pub struct Source {
    pub kind: String,
    /// bei `gitlab` und `gitea`: der Server
    pub host: String,
    /// bei GitLab die Gruppe, auch mit Untergruppen (`gruppe/untergruppe`)
    pub owner: String,
    pub repo: String,
    /// leer: das neueste Release; sonst ein festes Tag (etwa `continuous`, `nightly`)
    pub channel: String,
    /// Muster des Dateinamens im Release (`*` für Wechselndes); leer: die einzige passende Datei
    pub pattern: String,
    /// bei `zsync` und `url`: die Adresse
    pub url: String,
}

/// Für die Oberfläche kommen Bezeichnung, Seite und Name des Dienstes gleich mit.
impl Serialize for Source {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        let mut st = serializer.serialize_struct("Source", 10)?;
        st.serialize_field("kind", &self.kind)?;
        st.serialize_field("host", &self.host)?;
        st.serialize_field("owner", &self.owner)?;
        st.serialize_field("repo", &self.repo)?;
        st.serialize_field("channel", &self.channel)?;
        st.serialize_field("pattern", &self.pattern)?;
        st.serialize_field("url", &self.url)?;
        st.serialize_field("label", &self.label())?;
        st.serialize_field("page", &self.page())?;
        st.serialize_field("service", &self.service())?;
        st.end()
    }
}

impl Source {
    pub fn github(owner: &str, repo: &str) -> Self {
        Self { owner: owner.into(), repo: repo.into(), ..Self::default() }
    }

    /// Ein Projekt mit Releases (GitHub, GitLab, Gitea) – im Unterschied zu einer festen Adresse.
    pub fn is_project(&self) -> bool {
        !matches!(self.kind.as_str(), "zsync" | "url")
    }

    /// `github:besitzer/projekt`, `gitlab:host/gruppe/projekt`, `gitea:host/besitzer/projekt`,
    /// `zsync:https://…`, `url:https://…` – [`parse_source`] liest dieselbe Form wieder ein.
    pub fn label(&self) -> String {
        match self.kind.as_str() {
            "gitlab" | "gitea" => format!("{}:{}/{}/{}", self.kind, self.host, self.owner, self.repo),
            "zsync" | "url" => format!("{}:{}", self.kind, self.url),
            _ => format!("github:{}/{}", self.owner, self.repo),
        }
    }

    /// Die Seite zum Ansehen im Browser.
    pub fn page(&self) -> String {
        match self.kind.as_str() {
            "gitlab" | "gitea" => format!("https://{}/{}/{}", self.host, self.owner, self.repo),
            "zsync" | "url" => self.url.rsplit_once('/').map_or_else(|| self.url.clone(), |(dir, _)| format!("{dir}/")),
            _ => format!("https://github.com/{}/{}", self.owner, self.repo),
        }
    }

    /// Wer antwortet, für Meldungen: „GitHub“, „GitLab (gitlab.com)“, „codeberg.org“, der Server der Adresse.
    pub fn service(&self) -> String {
        match self.kind.as_str() {
            "gitlab" => format!("GitLab ({})", self.host),
            "gitea" => self.host.clone(),
            "zsync" | "url" => url_host(&self.url).unwrap_or("der Server").to_string(),
            _ => "GitHub".to_string(),
        }
    }

    /// Ein kurzer Name, falls das AppImage selbst keinen nennt.
    fn short(&self) -> String {
        if self.is_project() {
            self.repo.clone()
        } else {
            name_from_file(self.url.rsplit('/').next().unwrap_or("").trim_end_matches(".zsync"))
        }
    }

    fn api(&self) -> String {
        match self.kind.as_str() {
            "gitlab" => {
                let project = format!("{}/{}", self.owner, self.repo).replace('/', "%2F");
                if self.channel.is_empty() {
                    format!("https://{}/api/v4/projects/{project}/releases/permalink/latest", self.host)
                } else {
                    format!("https://{}/api/v4/projects/{project}/releases/{}", self.host, self.channel)
                }
            }
            "gitea" => {
                if self.channel.is_empty() {
                    format!("https://{}/api/v1/repos/{}/{}/releases/latest", self.host, self.owner, self.repo)
                } else {
                    format!("https://{}/api/v1/repos/{}/{}/releases/tags/{}", self.host, self.owner, self.repo, self.channel)
                }
            }
            "zsync" | "url" => self.url.clone(),
            _ => {
                if self.channel.is_empty() {
                    format!("https://api.github.com/repos/{}/{}/releases/latest", self.owner, self.repo)
                } else {
                    format!("https://api.github.com/repos/{}/{}/releases/tags/{}", self.owner, self.repo, self.channel)
                }
            }
        }
    }

    /// Stimmen die Teile? (Auch für Quellen, die aus einer Datei gelesen wurden.)
    fn valid(&self) -> bool {
        let channel_ok = valid_channel(&self.channel);
        match self.kind.as_str() {
            "" => valid_part(&self.owner) && valid_part(&self.repo) && channel_ok && self.host.is_empty() && self.url.is_empty(),
            "gitlab" => valid_host(&self.host) && !self.owner.is_empty() && self.owner.split('/').all(valid_part) && valid_part(&self.repo) && channel_ok && self.url.is_empty(),
            "gitea" => valid_host(&self.host) && valid_part(&self.owner) && valid_part(&self.repo) && channel_ok && self.url.is_empty(),
            "zsync" => valid_url(&self.url) && self.url.to_ascii_lowercase().ends_with(".zsync") && self.owner.is_empty() && self.repo.is_empty() && self.channel.is_empty(),
            "url" => valid_url(&self.url) && self.owner.is_empty() && self.repo.is_empty() && self.channel.is_empty(),
            _ => false,
        }
    }
}

/// Ein Rechnername: Buchstaben, Ziffern, Punkte, Bindestriche; mit Punkt; keine Adresse aus Ziffern allein.
fn valid_host(h: &str) -> bool {
    h.len() <= 100
        && h.contains('.')
        && !h.starts_with(['-', '.'])
        && !h.ends_with(['-', '.'])
        && !h.contains("..")
        && h.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'.' | b'-'))
        && h.bytes().any(|b| b.is_ascii_lowercase())
}

/// Der Rechnername einer https-Adresse (ohne Anmeldedaten, ohne Port-Angabe außer keiner).
fn url_host(url: &str) -> Option<&str> {
    let rest = url.strip_prefix("https://")?;
    let host = rest.split(['/', '?', '#']).next()?;
    valid_host(host).then_some(host)
}

/// Eine https-Adresse, wie MikOS Cockpit sie abfragt: Rechnername und Pfad, nichts, was curl oder
/// eine Shell anders lesen könnte (keine Leer- und Steuerzeichen, keine Anmeldedaten, kein Port).
fn valid_url(url: &str) -> bool {
    url.len() <= 500
        && url_host(url).is_some()
        && url["https://".len()..].contains('/')
        && url.bytes().all(|b| b.is_ascii_graphic() && !matches!(b, b'"' | b'\'' | b'\\' | b'`' | b'<' | b'>' | b'{' | b'}' | b'|' | b'^'))
}

fn valid_part(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 100
        && !s.starts_with(['-', '.'])
        && s != ".."
        && s.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
}

fn valid_channel(s: &str) -> bool {
    s.len() <= 100 && !s.starts_with('-') && s.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-' | b'+'))
}

/// Eine Quelle aus dem, was jemand einfügt:
///
/// - GitHub: die Adresse der Projektseite (auch mit `/releases/…` dahinter), `github.com/a/b`,
///   `github:a/b` oder nur `a/b`
/// - GitLab: `https://gitlab.com/gruppe/projekt` (auch mit Untergruppen und `/-/releases`),
///   für einen eigenen Server `gitlab:host/gruppe/projekt`
/// - Codeberg, Gitea, Forgejo: `https://codeberg.org/a/b`, für andere Server `gitea:host/a/b`
/// - feste Adresse: `https://…/App.AppImage.zsync` oder `https://…/App.AppImage`
pub fn parse_source(input: &str) -> Result<Source, String> {
    const HELP: &str = "Erwartet: die Adresse eines Projekts bei GitHub, GitLab oder Codeberg – oder die feste https-Adresse einer AppImage- bzw. .zsync-Datei.";
    let t = input.trim();
    if t.is_empty() || t.contains(char::is_whitespace) || t.chars().any(char::is_control) {
        return Err(HELP.into());
    }
    // die eigene Schreibweise (Source::label) und ausdrückliche Vorsätze
    let lower = t.to_ascii_lowercase();
    let after = |prefix: &str| lower.starts_with(prefix).then(|| &t[prefix.len()..]);
    let source = if let Some(url) = after("zsync:") {
        Source { kind: "zsync".into(), url: url.into(), ..Source::default() }
    } else if let Some(url) = after("url:") {
        Source { kind: "url".into(), url: url.into(), ..Source::default() }
    } else if let Some(rest) = after("gitlab:") {
        forge_source("gitlab", rest, "gitlab.com")?
    } else if let Some(rest) = after("gitea:").or_else(|| after("forgejo:")) {
        forge_source("gitea", rest, "")?
    } else if let Some(rest) = after("codeberg:") {
        forge_source("gitea", rest, "codeberg.org")?
    } else if let Some(rest) = after("github:") {
        github_source(rest)?
    } else if let Some(rest) = after("https://").or_else(|| after("http://")) {
        let host = rest.split('/').next().unwrap_or("").to_ascii_lowercase();
        let host = host.strip_prefix("www.").unwrap_or(&host);
        let path = rest.split_once('/').map_or("", |(_, p)| p);
        let file = path.split(['?', '#']).next().unwrap_or("").to_ascii_lowercase();
        match host {
            "github.com" => github_source(path)?,
            "gitlab.com" => forge_source("gitlab", &format!("gitlab.com/{path}"), "gitlab.com")?,
            "codeberg.org" => forge_source("gitea", &format!("codeberg.org/{path}"), "codeberg.org")?,
            _ if lower.starts_with("http://") => return Err("Nur https-Adressen – über http ließe sich die Datei unterwegs austauschen.".into()),
            _ if file.ends_with(".zsync") => Source { kind: "zsync".into(), url: t.into(), ..Source::default() },
            _ if file.ends_with(".appimage") => Source { kind: "url".into(), url: t.into(), ..Source::default() },
            _ => {
                return Err(format!(
                    "{host} kenne ich nicht als GitHub, GitLab oder Codeberg. Für einen eigenen Server die Art davorschreiben: gitlab:{host}/gruppe/projekt oder gitea:{host}/besitzer/projekt."
                ))
            }
        }
    } else if let Some(rest) = ["github.com/", "www.github.com/"].iter().find_map(|p| after(p)) {
        github_source(rest)?
    } else if let Some(rest) = after("gitlab.com/") {
        forge_source("gitlab", &format!("gitlab.com/{rest}"), "gitlab.com")?
    } else if let Some(rest) = after("codeberg.org/") {
        forge_source("gitea", &format!("codeberg.org/{rest}"), "codeberg.org")?
    } else if t.contains("://") {
        return Err(HELP.into());
    } else {
        github_source(t)?
    };
    if source.valid() {
        Ok(source)
    } else {
        Err(match source.kind.as_str() {
            "zsync" => "Das ist keine https-Adresse einer .zsync-Datei.".into(),
            "url" => "Das ist keine https-Adresse einer Datei.".into(),
            _ => "Die Adresse enthält unerwartete Zeichen.".to_string(),
        })
    }
}

/// `besitzer/projekt[/…]` bei GitHub.
fn github_source(rest: &str) -> Result<Source, String> {
    let rest = rest.split(['?', '#']).next().unwrap_or("");
    let mut parts = rest.split('/').filter(|p| !p.is_empty());
    let (Some(owner), Some(repo)) = (parts.next(), parts.next()) else {
        return Err("Erwartet: https://github.com/besitzer/projekt".into());
    };
    let repo = repo.strip_suffix(".git").unwrap_or(repo);
    if !valid_part(owner) || !valid_part(repo) {
        return Err("Besitzer oder Projekt enthalten unerwartete Zeichen.".into());
    }
    Ok(Source::github(owner, repo))
}

/// `[host/]gruppe[/untergruppe]/projekt[/-/…]` bei GitLab, `[host/]besitzer/projekt[/releases…]` bei Gitea.
/// Der erste Teil gilt als Server, wenn er einen Punkt enthält; sonst `default_host` (leer: Server nötig).
fn forge_source(kind: &str, rest: &str, default_host: &str) -> Result<Source, String> {
    let rest = rest.trim_start_matches("https://").split(['?', '#']).next().unwrap_or("");
    // GitLab trennt Seiten des Projekts mit „/-/“ ab
    let rest = rest.split("/-/").next().unwrap_or("");
    let mut parts: Vec<&str> = rest.split('/').filter(|p| !p.is_empty()).collect();
    let host = if parts.first().is_some_and(|p| p.contains('.')) { parts.remove(0).to_ascii_lowercase() } else { default_host.to_string() };
    if host.is_empty() {
        return Err(format!("Der Server fehlt. Erwartet: {kind}:host/besitzer/projekt"));
    }
    if kind == "gitea" {
        // dahinter stehen bei Gitea Seiten wie /releases
        parts.truncate(2);
    }
    if parts.len() < 2 {
        return Err(format!("Erwartet: https://{host}/besitzer/projekt"));
    }
    let repo = parts.pop().unwrap_or("");
    let repo = repo.strip_suffix(".git").unwrap_or(repo);
    Ok(Source { kind: kind.into(), host, owner: parts.join("/"), repo: repo.into(), ..Source::default() })
}

/// Wie früher: nur GitHub, als Paar. (Für Aufrufer, die ausdrücklich ein GitHub-Projekt meinen.)
pub fn parse_project(input: &str) -> Result<(String, String), String> {
    match parse_source(input)? {
        s if s.kind.is_empty() => Ok((s.owner, s.repo)),
        _ => Err("Das ist kein GitHub-Projekt.".into()),
    }
}

/// Die eingebettete Update-Angabe eines AppImage deuten. `Ok(None)`: keine Angabe.
/// `Err`: eine Angabe, die MikOS Cockpit (noch) nicht abfragen kann – der Text sagt, welche.
pub fn parse_update_info(info: &str) -> Result<Option<Source>, String> {
    let info = info.trim();
    if info.is_empty() {
        return Ok(None);
    }
    let parts: Vec<&str> = info.split('|').collect();
    // Muster des Dateinamens: ohne „.zsync“, ohne Pfad
    let pattern_of = |p: &str| {
        let pattern = p.strip_suffix(".zsync").unwrap_or(p);
        if pattern.len() <= 200 && !pattern.contains('/') && pattern.chars().all(|c| !c.is_control()) { pattern.to_string() } else { String::new() }
    };
    // „latest“ und seine Spielarten (latest-pre, latest-all): das neueste Release
    let channel_of = |tag: &str| if tag.starts_with("latest") { String::new() } else { tag.to_string() };
    let checked = |s: Source, what: &str| if s.valid() { Ok(Some(s)) } else { Err(format!("Die eingebettete Quelle ({what}) ist nicht lesbar.")) };
    match parts[0] {
        "gh-releases-zsync" if parts.len() == 5 => {
            checked(Source { owner: parts[1].into(), repo: parts[2].into(), channel: channel_of(parts[3]), pattern: pattern_of(parts[4]), ..Source::default() }, "GitHub")
        }
        "gl-releases-zsync" if parts.len() == 5 => checked(
            Source { kind: "gitlab".into(), host: "gitlab.com".into(), owner: parts[1].into(), repo: parts[2].into(), channel: channel_of(parts[3]), pattern: pattern_of(parts[4]), ..Source::default() },
            "GitLab",
        ),
        "cb-releases-zsync" if parts.len() == 5 => checked(
            Source { kind: "gitea".into(), host: "codeberg.org".into(), owner: parts[1].into(), repo: parts[2].into(), channel: channel_of(parts[3]), pattern: pattern_of(parts[4]), ..Source::default() },
            "Codeberg",
        ),
        "gitea-releases-zsync" | "forgejo-releases-zsync" if parts.len() == 6 => {
            let host = parts[1].trim_start_matches("https://").trim_end_matches('/').to_ascii_lowercase();
            checked(
                Source { kind: "gitea".into(), host, owner: parts[2].into(), repo: parts[3].into(), channel: channel_of(parts[4]), pattern: pattern_of(parts[5]), ..Source::default() },
                "Gitea/Forgejo",
            )
        }
        "zsync" if parts.len() == 2 => {
            if parts[1].starts_with("http://") {
                return Err("Eingebettete Quelle: eine zsync-Adresse über http – unverschlüsselt fragt MikOS Cockpit nicht ab.".into());
            }
            checked(Source { kind: "zsync".into(), url: parts[1].into(), ..Source::default() }, "zsync-Adresse")
        }
        "gh-releases-zsync" | "gl-releases-zsync" | "cb-releases-zsync" | "gitea-releases-zsync" | "forgejo-releases-zsync" | "zsync" => {
            Err("Die eingebettete Quelle ist unvollständig.".into())
        }
        "pling-v1-zsync" => Err("Eingebettete Quelle: pling.com – die fragt MikOS Cockpit nicht ab.".into()),
        other => Err(format!("Eingebettete Quelle unbekannter Art ({}).", clean(other, 40))),
    }
}

// --- Die Datei lesen ------------------------------------------------------------------------------

/// Was der Kopf einer Datei verrät.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Header {
    /// 0: keine ELF-Datei; 1, 2: AppImage dieses Typs; 9: ELF ohne AppImage-Kennung
    pub kind: u8,
    /// Ende des ELF-Kopfteils – dort beginnt bei Typ 2 das Dateisystem
    pub payload: u64,
    /// die eingebettete Update-Angabe (leer: keine)
    pub update_info: String,
}

fn le16(b: &[u8], at: usize) -> u64 {
    u64::from(u16::from_le_bytes([b[at], b[at + 1]]))
}
fn le32(b: &[u8], at: usize) -> u64 {
    u64::from(u32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]]))
}
fn le64(b: &[u8], at: usize) -> u64 {
    u64::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3], b[at + 4], b[at + 5], b[at + 6], b[at + 7]])
}

/// Liest den ELF-Kopf (64 Bit, x86-64-üblich) und den Abschnitt `.upd_info`. Liest höchstens
/// einige Kilobyte, gleich wie groß die Datei ist.
pub fn read_header(path: &Path) -> std::io::Result<Header> {
    let mut f = fs::File::open(path)?;
    let mut head = [0u8; 64];
    if f.read_exact(&mut head).is_err() || &head[..4] != b"\x7fELF" {
        return Ok(Header::default());
    }
    let kind = match &head[8..11] {
        b"AI\x02" => 2,
        b"AI\x01" => 1,
        _ => 9,
    };
    // nur 64 Bit, Little Endian – alles andere bleibt ohne Einzelheiten
    if head[4] != 2 || head[5] != 1 {
        return Ok(Header { kind, ..Header::default() });
    }
    let (shoff, shentsize, shnum, shstrndx) = (le64(&head, 0x28), le16(&head, 0x3a), le16(&head, 0x3c), le16(&head, 0x3e));
    if shentsize != 64 || shnum == 0 || shnum > 256 || shstrndx >= shnum {
        return Ok(Header { kind, ..Header::default() });
    }
    // Unsinnige Stellen (hinter dem Dateiende) sind kein Fehler der Platte, nur keine Angabe.
    let mut read_at = |off: u64, len: u64| -> Option<Vec<u8>> {
        let mut buf = vec![0u8; len as usize];
        f.seek(SeekFrom::Start(off)).ok()?;
        f.read_exact(&mut buf).ok()?;
        Some(buf)
    };
    // shentsize ist 64, shnum höchstens 256: die Tabelle ist höchstens 16 KiB groß. shoff stammt aus der Datei
    // und kann jeden Wert haben – gerechnet wird deshalb so, dass ein Überlauf „keine Angabe“ ergibt.
    let table_len = shentsize * shnum;
    let Some(payload) = shoff.checked_add(table_len) else {
        return Ok(Header { kind, ..Header::default() });
    };
    let Some(table) = read_at(shoff, table_len) else {
        return Ok(Header { kind, ..Header::default() });
    };
    let section = |i: u64| &table[(i * 64) as usize..(i * 64 + 64) as usize];
    // Namen der Abschnitte
    let strtab = section(shstrndx);
    let (str_off, str_size) = (le64(strtab, 0x18), le64(strtab, 0x20).min(16 * 1024));
    let Some(names) = read_at(str_off, str_size) else {
        return Ok(Header { kind, payload, ..Header::default() });
    };
    let mut update_info = String::new();
    for i in 0..shnum {
        let s = section(i);
        let name_at = le32(s, 0) as usize;
        let name = names.get(name_at..).and_then(|n| n.split(|b| *b == 0).next()).unwrap_or(&[]);
        if name == b".upd_info" {
            let (off, size) = (le64(s, 0x18), le64(s, 0x20).min(2048));
            if let Some(raw) = read_at(off, size) {
                let text = raw.split(|b| *b == 0).next().unwrap_or(&[]);
                if text.iter().all(|b| (0x20..0x7f).contains(b)) {
                    update_info = String::from_utf8_lossy(text).trim().to_string();
                }
            }
            break;
        }
    }
    Ok(Header { kind, payload, update_info })
}

/// Was sich über ein AppImage sagen lässt, ohne es zu starten.
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Inspect {
    pub path: String,
    pub file_name: String,
    pub size: u64,
    /// siehe [`Header::kind`]
    pub kind: u8,
    /// Name, Symbol und Fassung stammen aus dem AppImage (sonst: nur der Dateiname)
    pub read: bool,
    pub name: String,
    pub comment: String,
    pub version: String,
    /// Kennung, unter der die App geführt wird
    pub id: String,
    /// das ausgepackte Symbol (leer: keines)
    pub icon: String,
    /// die eingebettete Quelle, soweit abfragbar
    pub source: Option<Source>,
    /// die eingebettete Angabe im Wortlaut und, falls nicht abfragbar, warum
    pub update_info: String,
    pub source_note: String,
    /// unter dieser Kennung gibt es schon eine App – Hinzufügen ersetzt deren Datei
    pub replaces: bool,
    #[serde(skip)]
    categories: String,
    #[serde(skip)]
    wm_class: String,
    #[serde(skip)]
    terminal: bool,
}

/// Einzeiler ohne Steuerzeichen, gekürzt.
fn clean(text: &str, max: usize) -> String {
    text.chars().filter(|c| !c.is_control()).take(max).collect::<String>().trim().to_string()
}

/// Kennung aus einem Namen: Kleinbuchstaben, Ziffern, Bindestriche.
pub fn slug(name: &str) -> String {
    let mut out = String::new();
    for c in name.chars() {
        let c = match c {
            'ä' | 'Ä' => "ae".to_string(),
            'ö' | 'Ö' => "oe".to_string(),
            'ü' | 'Ü' => "ue".to_string(),
            'ß' => "ss".to_string(),
            c if c.is_ascii_alphanumeric() => c.to_ascii_lowercase().to_string(),
            _ => "-".to_string(),
        };
        if c == "-" && (out.is_empty() || out.ends_with('-')) {
            continue;
        }
        out.push_str(&c);
    }
    let out: String = out.trim_end_matches('-').chars().take(48).collect();
    out.trim_end_matches('-').to_string()
}

/// Der Name, den ein Dateiname nahelegt: ohne Endung, Fassung und Architektur.
pub fn name_from_file(file: &str) -> String {
    let lower = file.to_ascii_lowercase();
    let stem = if lower.ends_with(".appimage") { &file[..file.len() - 9] } else { file };
    let mut words = Vec::new();
    for w in stem.split(['-', '_', ' ']) {
        let l = w.to_ascii_lowercase();
        let version = l.trim_start_matches('v').chars().next().is_some_and(|c| c.is_ascii_digit());
        if version || ["x86", "x64", "amd64", "linux", "x86_64", "64", "aarch64", "arm64", "glibc", "appimage", "latest", "continuous", "nightly"].contains(&l.as_str()) {
            break;
        }
        if !w.is_empty() {
            words.push(w);
        }
    }
    let name = if words.is_empty() { stem.to_string() } else { words.join(" ") };
    clean(&name, 80)
}

/// Ein Wert aus dem Abschnitt `[Desktop Entry]`; `Name` und `Comment` bevorzugt deutsch.
fn desktop_value(text: &str, key: &str) -> String {
    let mut inside = false;
    let (mut plain, mut german) = (None, None);
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            inside = line == "[Desktop Entry]";
            continue;
        }
        if !inside {
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            let k = k.trim();
            if k == key && plain.is_none() {
                plain = Some(v.trim());
            } else if k.strip_prefix(key).is_some_and(|r| r == "[de]") && german.is_none() {
                german = Some(v.trim());
            }
        }
    }
    german.or(plain).unwrap_or("").to_string()
}

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

/// Liegt `path` wirklich in `dir` (nach dem Auflösen von Verweisen) und ist eine gewöhnliche Datei
/// in vernünftiger Größe?
fn inside(dir: &Path, path: &Path) -> Option<PathBuf> {
    let real = fs::canonicalize(path).ok()?;
    let base = fs::canonicalize(dir).ok()?;
    let meta = fs::metadata(&real).ok()?;
    (real.starts_with(&base) && meta.is_file() && meta.len() > 0 && meta.len() <= MAX_ICON).then_some(real)
}

fn is_image(p: &Path) -> bool {
    matches!(p.extension().and_then(|e| e.to_str()).map(str::to_ascii_lowercase).as_deref(), Some("png" | "svg"))
}

/// Was das Auspacken der Metadaten höchstens anlegen darf. Ein AppImage hat auf der obersten Ebene einen
/// Starter, `.DirIcon` und ein, zwei Bilder; alles darüber ist Unsinn oder Absicht (eine winzige Datei, die
/// beim Auspacken die Platte füllt).
const MAX_META_FILES: usize = 200;
const MAX_META_BYTES: u64 = 64 << 20;

/// Liest die Ausgabe von `unsquashfs -lls`: Zahl der Einträge und Summe der Dateigrößen. `None`, wenn darin
/// etwas anderes vorkommt als Dateien, Ordner und Verknüpfungen (Gerätedateien, Pipes, Sockets) oder sich
/// keine einzige Zeile lesen lässt.
///
/// Eine Zeile sieht aus wie bei `ls -l`: `-rw-r--r-- root/root  1234 2024-05-03 10:00 squashfs-root/a.png`.
fn listed(text: &str) -> Option<(usize, u64)> {
    let (mut count, mut bytes) = (0usize, 0u64);
    for line in text.lines() {
        let mut parts = line.split_whitespace();
        let (Some(mode), Some(_owner), Some(size)) = (parts.next(), parts.next(), parts.next()) else { continue };
        // nur Zeilen, die mit zehn Zeichen Rechten beginnen (alles andere sind Meldungen des Programms)
        if mode.len() != 10 || !mode[1..].bytes().all(|b| b"rwxsStT-".contains(&b)) {
            continue;
        }
        match mode.as_bytes()[0] {
            b'd' => continue,
            b'-' => bytes = bytes.saturating_add(size.parse::<u64>().ok()?),
            b'l' => {}
            _ => return None,
        }
        count += 1;
    }
    (count > 0).then_some((count, bytes))
}

/// Packt aus einem AppImage vom Typ 2 nur Starter und Symbole der obersten Ebene nach `dir`.
/// `true`, wenn ein Starter herauskam. Vorher wird aufgelistet, was die Muster treffen: Sind es zu viele
/// Einträge oder zusammen zu viele Bytes, wird nichts ausgepackt – die Datei gilt dann als AppImage ohne
/// lesbare Angaben (nur der Dateiname zählt).
fn unpack_meta(runner: &mut dyn Runner, path: &Path, payload: u64, dir: &Path, extra: &[String]) -> bool {
    let patterns: Vec<String> = if extra.is_empty() { args(&["*.desktop", ".DirIcon", "*.png", "*.svg"]) } else { extra.to_vec() };
    let mut look = args(&["-lls", "-o", &payload.to_string(), "-d", &dir.to_string_lossy(), &path.to_string_lossy()]);
    look.extend(patterns.iter().cloned());
    let fits = match runner.run("unsquashfs", &look) {
        Ok(out) => listed(&out.text).is_some_and(|(count, bytes)| count <= MAX_META_FILES && bytes <= MAX_META_BYTES),
        Err(_) => false,
    };
    if !fits {
        crate::run::trace("AppImage: Die Metadaten werden nicht ausgepackt (nichts gefunden, zu viel oder unerwartete Einträge)");
        return false;
    }
    let mut a = args(&["-q", "-n", "-f", "-no-xattrs", "-o", &payload.to_string(), "-d", &dir.to_string_lossy(), &path.to_string_lossy()]);
    a.extend(patterns);
    // Der Rückgabewert sagt wenig (fehlende Muster zählen als Fehler) – es zählt, was da liegt.
    let _ = runner.run("unsquashfs", &a);
    fs::read_dir(dir).is_ok_and(|d| d.flatten().any(|e| e.path().extension().is_some_and(|x| x == "desktop")))
}

/// Wie vielen Weiterleitungen curl folgt (Abfragen und Downloads). GitHub leitet einen Download einmal
/// weiter (auf den Speicher für Release-Dateien), GitLab und Codeberg höchstens zweimal.
const MAX_REDIRECTS: &str = "5";

/// Wie viele Auspack-Ordner dieses Prozesses mindestens liegen bleiben (der neueste eingerechnet). Das
/// Symbol einer Prüfung liegt in ihrem Ordner und wird noch gebraucht, solange die Oberfläche sie zeigt.
const KEEP_WORK_DIRS: usize = 4;
/// Jüngere Ordner bleiben in jedem Fall – auch wenn es mehr sind (viele Prüfungen kurz nacheinander).
const KEEP_WORK_SECONDS: u64 = 600;

/// Die Auspack-Ordner, in denen gerade eine Prüfung dieses Prozesses arbeitet. Sie werden nie aufgeräumt.
static BUSY_WORK_DIRS: std::sync::Mutex<Vec<PathBuf>> = std::sync::Mutex::new(Vec::new());

/// Hält einen Auspack-Ordner als „in Arbeit“ fest, bis die Prüfung fertig ist.
struct Busy(PathBuf);
impl Drop for Busy {
    fn drop(&mut self) {
        if let Ok(mut busy) = BUSY_WORK_DIRS.lock() {
            busy.retain(|p| p != &self.0);
        }
    }
}

/// Ein Ordner zum Auspacken, nur für eine Prüfung: `appimage-lesen-<Prozess>-<Zähler>` im Cache. Bis
/// 0.35.1 gab es einen gemeinsamen Ordner – zwei gleichzeitige Prüfungen (zwei Fenster, zwei Fäden)
/// überschrieben einander, und jede Prüfung löschte das Symbol der vorigen.
///
/// Aufgeräumt wird hier: Ordner beendeter Prozesse und der frühere gemeinsame Ordner ganz. Von den
/// eigenen bleiben die, in denen gerade gearbeitet wird, die neuesten [`KEEP_WORK_DIRS`] und alle, die
/// jünger sind als [`KEEP_WORK_SECONDS`]; der Rest geht. Der Ordner selbst wird erst beim Auspacken
/// angelegt.
fn work_dir(paths: &Paths) -> (PathBuf, Busy) {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    const PREFIX: &str = "appimage-lesen-";
    let me = std::process::id();
    let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let work = paths.cache.join(format!("{PREFIX}{me}-{n}"));
    // erst vormerken, dann aufräumen: Eine gleichzeitige Prüfung räumt diesen Ordner dann nicht weg
    let busy: Vec<PathBuf> = match BUSY_WORK_DIRS.lock() {
        Ok(mut list) => {
            list.push(work.clone());
            list.clone()
        }
        Err(_) => vec![work.clone()],
    };
    let _ = fs::remove_dir_all(paths.cache.join("appimage-lesen"));
    if let Ok(dir) = fs::read_dir(&paths.cache) {
        let mut mine: Vec<(u64, PathBuf)> = Vec::new();
        for entry in dir.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let Some((pid, count)) = name.strip_prefix(PREFIX).and_then(|rest| rest.split_once('-')) else { continue };
            let (Ok(pid), Ok(count)) = (pid.parse::<u32>(), count.parse::<u64>()) else { continue };
            if pid == me {
                if !busy.contains(&entry.path()) {
                    mine.push((count, entry.path()));
                }
            } else if !Path::new("/proc").join(pid.to_string()).exists() {
                let _ = fs::remove_dir_all(entry.path());
            }
        }
        mine.sort();
        // der neue Ordner zählt mit: von den fertigen bleiben die neuesten KEEP_WORK_DIRS - 1
        let extra = (mine.len() + 1).saturating_sub(KEEP_WORK_DIRS);
        for (_, old) in mine.into_iter().take(extra) {
            let young = fs::metadata(&old).and_then(|m| m.modified()).ok().and_then(|at| at.elapsed().ok()).is_some_and(|age| age.as_secs() < KEEP_WORK_SECONDS);
            if !young {
                let _ = fs::remove_dir_all(old);
            }
        }
    }
    (work.clone(), Busy(work))
}

/// Liest ein AppImage, ohne es zu starten. Ausgepackt wird in einen eigenen Ordner je Prüfung
/// ([`work_dir`]).
pub fn inspect(runner: &mut dyn Runner, paths: &Paths, path: &Path) -> Result<Inspect, String> {
    // der wirkliche, absolute Pfad: Verweise aufgelöst, und nichts, was ein Programm für eine Option hielte
    let path = &fs::canonicalize(path).map_err(|_| "Die Datei gibt es nicht (mehr).".to_string())?;
    let meta = fs::metadata(path).map_err(|_| "Die Datei gibt es nicht (mehr).".to_string())?;
    if !meta.is_file() {
        return Err("Das ist keine Datei.".into());
    }
    let header = read_header(path).map_err(|e| format!("Die Datei lässt sich nicht lesen: {e}"))?;
    let file_name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    if header.kind == 0 {
        return Err("Das ist kein AppImage (keine ausführbare ELF-Datei).".into());
    }
    if header.kind == 9 && !file_name.to_ascii_lowercase().ends_with(".appimage") {
        return Err("Das ist kein AppImage (die Kennung im Dateikopf fehlt).".into());
    }
    let mut out = Inspect {
        path: path.to_string_lossy().into_owned(),
        name: name_from_file(&file_name),
        file_name,
        size: meta.len(),
        kind: header.kind,
        update_info: header.update_info.clone(),
        ..Inspect::default()
    };
    match parse_update_info(&header.update_info) {
        Ok(src) => out.source = src,
        Err(note) => out.source_note = note,
    }

    // Starter und Symbol aus dem Dateisystem im AppImage – in einen Ordner nur für diese Prüfung
    let (work, _busy) = work_dir(paths);
    if header.payload > 0 && header.payload < meta.len() && fs::create_dir_all(&paths.cache).is_ok() && unpack_meta(runner, path, header.payload, &work, &[]) {
        let mut desktops: Vec<PathBuf> =
            fs::read_dir(&work).map(|d| d.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "desktop")).collect()).unwrap_or_default();
        desktops.sort();
        let text = desktops.first().and_then(|p| inside(&work, p)).and_then(|p| fs::read_to_string(p).ok()).unwrap_or_default();
        let name = clean(&desktop_value(&text, "Name"), 80);
        if !name.is_empty() {
            out.read = true;
            out.name = name;
            out.comment = clean(&desktop_value(&text, "Comment"), 200);
            out.version = clean(&desktop_value(&text, "X-AppImage-Version"), 40);
            out.categories = desktop_value(&text, "Categories").chars().filter(|c| c.is_ascii_alphanumeric() || matches!(c, ';' | '-')).take(200).collect();
            out.wm_class = desktop_value(&text, "StartupWMClass").chars().filter(|c| c.is_ascii_graphic()).take(80).collect();
            out.terminal = desktop_value(&text, "Terminal") == "true";
            // Symbol: nach dem Namen im Starter, sonst .DirIcon, sonst das erste Bild
            let icon_name: String = desktop_value(&text, "Icon").chars().filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-')).take(100).collect();
            let named = |dir: &Path| ["png", "svg"].iter().map(|x| dir.join(format!("{icon_name}.{x}"))).find_map(|p| inside(dir, &p));
            let mut icon = if icon_name.is_empty() { None } else { named(&work) };
            if icon.is_none() {
                icon = inside(&work, &work.join(".DirIcon"));
            }
            if icon.is_none() && !icon_name.is_empty() {
                // tiefer im AppImage: die üblichen Orte, in einem zweiten Durchgang
                let deep: Vec<String> = ["256x256", "512x512", "128x128", "scalable", "64x64"]
                    .iter()
                    .flat_map(|s| ["png", "svg"].map(|x| format!("usr/share/icons/hicolor/{s}/apps/{icon_name}.{x}")))
                    .chain(["png", "svg"].map(|x| format!("usr/share/pixmaps/{icon_name}.{x}")))
                    .collect();
                unpack_meta(runner, path, header.payload, &work, &deep);
                icon = deep.iter().find_map(|d| inside(&work, &work.join(d)));
            }
            if icon.is_none() {
                let mut images: Vec<PathBuf> = fs::read_dir(&work).map(|d| d.flatten().map(|e| e.path()).filter(|p| is_image(p)).collect()).unwrap_or_default();
                images.sort();
                icon = images.iter().find_map(|p| inside(&work, p));
            }
            out.icon = icon.map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
        }
    }
    out.id = slug(&out.name);
    if out.id.is_empty() {
        out.id = slug(&out.file_name);
    }
    if out.id.is_empty() {
        return Err("Aus Name und Dateiname lässt sich keine Kennung bilden.".into());
    }
    out.replaces = paths.entry_file(&out.id).exists();
    Ok(out)
}

// --- Die Starter: das Verzeichnis der Apps ----------------------------------------------------------

/// Eine aufgenommene App.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    pub id: String,
    pub name: String,
    pub comment: String,
    /// die AppImage-Datei
    pub path: String,
    /// Die Datei ist da.
    pub present: bool,
    pub size: u64,
    /// Fassung laut AppImage (kann fehlen)
    pub version: String,
    pub icon: String,
    pub source: Option<Source>,
    /// Die Quelle stammt aus dem AppImage selbst.
    pub embedded: bool,
    /// der Stand, zu dem die Datei gehört (Tag des Releases; leer: unbekannt)
    pub release: String,
    /// das Tag, das die Seite zeigt
    pub release_tag: String,
    /// die vorige Datei, solange sie aufgehoben wird (leer: keine)
    pub previous: String,
    pub previous_tag: String,
    #[serde(skip)]
    categories: String,
    #[serde(skip)]
    wm_class: String,
    #[serde(skip)]
    terminal: bool,
}

/// Für die Zeile `Exec=`: in Anführungszeichen, mit den Maskierungen der Desktop-Entry-Spezifikation.
fn exec_quote(path: &str) -> String {
    let mut out = String::from("\"");
    for c in path.chars().filter(|c| !c.is_control()) {
        match c {
            '"' | '`' | '$' => {
                out.push_str("\\\\");
                out.push(c);
            }
            '\\' => out.push_str("\\\\\\\\"),
            '%' => out.push_str("%%"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Ein Wert für eine Zeile des Starters: einzeilig, `\` verdoppelt.
fn entry_value(text: &str) -> String {
    text.chars().filter(|c| !c.is_control()).collect::<String>().replace('\\', "\\\\")
}

fn entry_text(e: &Entry) -> String {
    let mut out = String::from("[Desktop Entry]\nType=Application\n");
    let mut line = |k: &str, v: &str| {
        if !v.is_empty() {
            out.push_str(&format!("{k}={}\n", entry_value(v)));
        }
    };
    line("Name", &e.name);
    line("Comment", &e.comment);
    line("Icon", if e.icon.is_empty() { "application-x-executable" } else { &e.icon });
    line("Terminal", if e.terminal { "true" } else { "false" });
    line("Categories", &e.categories);
    line("StartupWMClass", &e.wm_class);
    line("TryExec", &e.path);
    line("X-MikOS-AppImage", &e.path);
    line("X-MikOS-Version", &e.version);
    if let Some(s) = &e.source {
        line("X-MikOS-Source", &s.label());
        line("X-MikOS-Channel", &s.channel);
        line("X-MikOS-Pattern", &s.pattern);
        line("X-MikOS-Embedded", if e.embedded { "true" } else { "" });
    }
    line("X-MikOS-Release", &e.release);
    line("X-MikOS-ReleaseTag", &e.release_tag);
    line("X-MikOS-Previous", &e.previous);
    line("X-MikOS-PreviousTag", &e.previous_tag);
    // Exec zuletzt und ohne die Maskierung von `entry_value` (exec_quote maskiert selbst)
    out.push_str(&format!("Exec={} %U\n", exec_quote(&e.path)));
    out
}

fn parse_entry(id: &str, text: &str) -> Option<Entry> {
    let get = |k: &str| desktop_value(text, k).replace("\\\\", "\\");
    let path = get("X-MikOS-AppImage");
    if path.is_empty() || !Path::new(&path).is_absolute() {
        return None;
    }
    // dieselbe Schreibweise, die `entry_text` schreibt (Source::label); Unlesbares gilt als „keine Quelle“
    let source = Some(get("X-MikOS-Source")).filter(|l| l.contains(':')).and_then(|label| parse_source(&label).ok()).and_then(|mut s| {
        if s.is_project() {
            s.channel = get("X-MikOS-Channel");
            s.pattern = clean(&get("X-MikOS-Pattern"), 200);
        }
        s.valid().then_some(s)
    });
    let meta = fs::metadata(&path).ok().filter(|m| m.is_file());
    let icon = get("Icon");
    Some(Entry {
        id: id.to_string(),
        name: clean(&get("Name"), 80),
        comment: clean(&get("Comment"), 200),
        present: meta.is_some(),
        size: meta.map_or(0, |m| m.len()),
        version: clean(&get("X-MikOS-Version"), 40),
        icon: if Path::new(&icon).is_absolute() { icon } else { String::new() },
        embedded: source.is_some() && get("X-MikOS-Embedded") == "true",
        source,
        release: clean(&get("X-MikOS-Release"), 120),
        release_tag: clean(&get("X-MikOS-ReleaseTag"), 120),
        previous: get("X-MikOS-Previous"),
        previous_tag: clean(&get("X-MikOS-PreviousTag"), 120),
        categories: get("Categories"),
        wm_class: get("StartupWMClass"),
        terminal: get("Terminal") == "true",
        path,
    })
}

/// Die aufgenommenen Apps, nach Namen.
pub fn list(paths: &Paths) -> Vec<Entry> {
    let mut out: Vec<Entry> = fs::read_dir(&paths.entries)
        .map(|d| d.flatten().collect::<Vec<_>>())
        .unwrap_or_default()
        .into_iter()
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            let id = name.strip_prefix(ENTRY_PREFIX)?.strip_suffix(".desktop")?.to_string();
            if id.is_empty() || slug(&id) != id {
                return None;
            }
            // Starter sind klein; alles andere ist nicht von hier
            let text = fs::metadata(e.path()).ok().filter(|m| m.is_file() && m.len() < 64 * 1024).and_then(|_| fs::read_to_string(e.path()).ok())?;
            parse_entry(&id, &text)
        })
        .collect();
    out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()).then(a.id.cmp(&b.id)));
    out
}

pub fn find(paths: &Paths, id: &str) -> Result<Entry, String> {
    if id.is_empty() || slug(id) != id {
        return Err("Unerwartete Kennung.".into());
    }
    fs::read_to_string(paths.entry_file(id)).ok().and_then(|t| parse_entry(id, &t)).ok_or_else(|| "Diese App ist nicht (mehr) aufgenommen.".to_string())
}

/// Schreibt in eine Nachbardatei und benennt um – ein halber Starter bleibt nie liegen.
fn write_atomic(path: &Path, text: &str) -> Result<(), String> {
    let dir = path.parent().ok_or("kein Ordner")?;
    fs::create_dir_all(dir).map_err(|e| format!("{} lässt sich nicht anlegen: {e}", dir.display()))?;
    let tmp = dir.join(format!(".{}.neu", path.file_name().unwrap_or_default().to_string_lossy()));
    fs::write(&tmp, text).and_then(|_| fs::rename(&tmp, path)).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        format!("{} lässt sich nicht schreiben: {e}", path.display())
    })
}

fn save(paths: &Paths, e: &Entry) -> Result<(), String> {
    write_atomic(&paths.entry_file(&e.id), &entry_text(e))
}

/// Ein Dateiname, der in `~/Applications` keinen Ärger macht.
fn safe_file_name(name: &str) -> String {
    let cleaned: String = name.chars().map(|c| if c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-' | '+') { c } else { '_' }).take(160).collect();
    let cleaned = cleaned.trim_start_matches(['.', '-']).to_string();
    if cleaned.to_ascii_lowercase().ends_with(".appimage") {
        cleaned
    } else {
        format!("{}.AppImage", if cleaned.is_empty() { "app" } else { &cleaned })
    }
}

/// Liegt die Datei unmittelbar in `~/Applications`? Nur dort löscht und ersetzt MikOS Cockpit.
fn in_apps(paths: &Paths, file: &Path) -> bool {
    match (file.parent().and_then(|p| fs::canonicalize(p).ok()), fs::canonicalize(&paths.apps).ok()) {
        (Some(parent), Some(apps)) => parent == apps && !file.is_symlink(),
        _ => false,
    }
}

fn remove_owned(paths: &Paths, file: &str) {
    let _ = remove_owned_checked(paths, file);
}

/// Löscht eine Datei, wenn sie in ~/Applications liegt. Was schon fehlt oder woanders liegt, ist kein
/// Fehler; alles andere (keine Rechte, Datenträger nur lesbar, ein Ordner an der Stelle) schon.
fn remove_owned_checked(paths: &Paths, file: &str) -> Result<(), String> {
    let p = Path::new(file);
    if file.is_empty() || !in_apps(paths, p) {
        return Ok(());
    }
    match fs::remove_file(p) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(format!("{file} lässt sich nicht löschen: {e}")),
    }
}

/// Das Symbol aus dem Auspack-Ordner unter der Kennung ablegen.
fn keep_icon(paths: &Paths, id: &str, unpacked: &str) -> String {
    if unpacked.is_empty() {
        return String::new();
    }
    let ext = if unpacked.to_ascii_lowercase().ends_with(".svg") { "svg" } else { "png" };
    let dest = paths.icons.join(format!("{id}.{ext}"));
    let other = paths.icons.join(format!("{id}.{}", if ext == "svg" { "png" } else { "svg" }));
    if fs::create_dir_all(&paths.icons).is_ok() && fs::copy(unpacked, &dest).is_ok() {
        let _ = fs::remove_file(other);
        dest.to_string_lossy().into_owned()
    } else {
        String::new()
    }
}

fn make_executable(path: &Path) -> Result<(), String> {
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).map_err(|e| format!("{} lässt sich nicht ausführbar machen: {e}", path.display()))
}

/// Eine Datei unter `name` nach `~/Applications` bringen (kopieren; liegt sie schon dort, bleibt
/// sie). Gibt es dort schon eine andere Datei dieses Namens, bekommt die neue eine Zahl angehängt.
fn place(paths: &Paths, from: &Path, name: &str, moving: bool) -> Result<PathBuf, String> {
    fs::create_dir_all(&paths.apps).map_err(|e| format!("{} lässt sich nicht anlegen: {e}", paths.apps.display()))?;
    let safe = safe_file_name(name);
    // Liegt die Datei schon dort und heißt harmlos, bleibt sie; sonst kommt eine Kopie mit sauberem Namen dazu.
    if !moving && in_apps(paths, from) && from.file_name().is_some_and(|n| n.to_string_lossy() == safe) {
        make_executable(from)?;
        return Ok(from.to_path_buf());
    }
    let (stem, ext) = safe.split_at(safe.len() - 9);
    let dest = (0..100)
        .map(|n| if n == 0 { paths.apps.join(&safe) } else { paths.apps.join(format!("{stem}-{n}{ext}")) })
        .find(|p| !p.exists())
        .ok_or("In ~/Applications liegen zu viele Dateien dieses Namens.")?;
    if moving {
        fs::rename(from, &dest).map_err(|e| format!("Die Datei lässt sich nicht nach {} bringen: {e}", dest.display()))?;
    } else {
        let tmp = paths.apps.join(format!(".{safe}.teil"));
        fs::copy(from, &tmp).and_then(|_| fs::rename(&tmp, &dest)).map_err(|e| {
            let _ = fs::remove_file(&tmp);
            format!("Die Datei lässt sich nicht nach {} kopieren: {e}", dest.display())
        })?;
    }
    if let Err(e) = make_executable(&dest) {
        // nichts Halbes liegen lassen: Beim Verschieben geht die Datei zurück an ihren Ort, eine Kopie verschwindet
        if moving {
            let _ = fs::rename(&dest, from);
        } else {
            let _ = fs::remove_file(&dest);
        }
        return Err(e);
    }
    Ok(dest)
}

/// Schritte an Dateien, die sich zurücknehmen lassen, solange der neue Eintrag noch nicht geschrieben ist.
/// Scheitert das Ablegen oder Eintragen, steht danach alles wie vorher: Die bisherige Datei liegt wieder an
/// ihrem Ort, die aufgehobene vorige Fassung auch, und die neue Datei ist weg.
#[derive(Default)]
struct Undo {
    /// Umbenennungen (von, nach) in der Reihenfolge, in der sie geschahen
    moves: Vec<(PathBuf, PathBuf)>,
    /// neu angelegte Dateien
    created: Vec<PathBuf>,
}

impl Undo {
    fn rename(&mut self, from: &Path, to: &Path) -> std::io::Result<()> {
        fs::rename(from, to)?;
        self.moves.push((from.to_path_buf(), to.to_path_buf()));
        Ok(())
    }

    fn rollback(self) {
        for file in &self.created {
            let _ = fs::remove_file(file);
        }
        for (from, to) in self.moves.iter().rev() {
            let _ = fs::rename(to, from);
        }
    }
}

/// Aus einer gelesenen Datei den Eintrag bauen (ohne Quelle und Stand).
fn entry_from(paths: &Paths, seen: &Inspect, file: &Path) -> Entry {
    Entry {
        id: seen.id.clone(),
        name: seen.name.clone(),
        comment: seen.comment.clone(),
        path: file.to_string_lossy().into_owned(),
        present: true,
        size: seen.size,
        version: seen.version.clone(),
        icon: keep_icon(paths, &seen.id, &seen.icon),
        categories: seen.categories.clone(),
        wm_class: seen.wm_class.clone(),
        terminal: seen.terminal,
        ..Entry::default()
    }
}

/// Eine lokale Datei aufnehmen. Gibt es die App (dieselbe Kennung) schon, ersetzt die neue Datei
/// die alte; die alte bleibt als vorige Fassung liegen. Eine eingebettete Quelle wird übernommen,
/// eine schon eingetragene bleibt.
pub fn add_file(runner: &mut dyn Runner, paths: &Paths, file: &Path) -> Result<Entry, String> {
    let seen = inspect(runner, paths, file)?;
    let old = find(paths, &seen.id).ok();
    let dest = place(paths, file, &seen.file_name, false)?;
    // erst nach dem Kopieren noch einmal lesen? Nein: derselbe Inhalt. Nur der Pfad ist neu.
    let mut entry = entry_from(paths, &seen, &dest);
    // die vorvorige Datei: Sie verschwindet erst, wenn der neue Eintrag geschrieben ist
    let mut obsolete = String::new();
    match &old {
        Some(o) => {
            entry.source = o.source.clone().or(seen.source.clone());
            entry.embedded = if o.source.is_some() { o.embedded } else { seen.source.is_some() };
            if o.path != entry.path {
                obsolete = o.previous.clone();
                entry.previous = o.path.clone();
                entry.previous_tag = o.release_tag.clone();
            } else {
                entry.previous = o.previous.clone();
                entry.previous_tag = o.previous_tag.clone();
            }
        }
        None => {
            entry.embedded = seen.source.is_some();
            entry.source = seen.source.clone();
        }
    }
    if let Err(e) = save(paths, &entry) {
        // Der Eintrag ließ sich nicht schreiben: Die eben angelegte Kopie wieder entfernen (nicht die Datei,
        // die schon in ~/Applications lag), alles andere ist unberührt.
        if dest != file && fs::canonicalize(&dest).ok() != fs::canonicalize(file).ok() {
            let _ = fs::remove_file(&dest);
        }
        return Err(e);
    }
    if obsolete != entry.previous && obsolete != entry.path {
        remove_owned(paths, &obsolete);
    }
    Ok(entry)
}

/// Eine App entfernen: Starter, Symbol, die Datei und die aufgehobene vorige Datei – Dateien nur,
/// wenn sie in `~/Applications` liegen. Sagt, was gelöscht wurde.
pub fn remove(paths: &Paths, id: &str) -> Result<String, String> {
    let e = find(paths, id)?;
    // Reihenfolge: erst die vorige Fassung, dann die Datei, zuletzt der Starter. Scheitert ein Schritt,
    // hört das Entfernen dort auf und sagt, woran – der Eintrag bleibt, damit es sich wiederholen lässt.
    remove_owned_checked(paths, &e.previous).map_err(|why| format!("{} ist nicht entfernt – die aufgehobene vorige Fassung: {why}", e.name))?;
    remove_owned_checked(paths, &e.path).map_err(|why| format!("{} ist nicht entfernt: {why}", e.name))?;
    // Symbole: ein Rest stört nicht, wird aber genannt
    let mut left = Vec::new();
    for ext in ["png", "svg"] {
        let icon = paths.icons.join(format!("{id}.{ext}"));
        match fs::remove_file(&icon) {
            Ok(()) => {}
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
            Err(err) => left.push(format!("{} ({err})", icon.display())),
        }
    }
    fs::remove_file(paths.entry_file(id)).map_err(|err| format!("{}: Die Datei ist gelöscht, aber der Starter lässt sich nicht löschen: {err}", e.name))?;
    forget_state(paths, id);
    // eine Datei außerhalb von ~/Applications gehört MikOS Cockpit nicht und bleibt
    let outside = !e.path.is_empty() && !in_apps(paths, Path::new(&e.path)) && Path::new(&e.path).exists();
    let mut text = if outside {
        format!("{} ist aus dem Startmenü entfernt. Die Datei liegt außerhalb von ~/Applications und bleibt: {}", e.name, e.path)
    } else {
        format!("{} ist entfernt.", e.name)
    };
    if !left.is_empty() {
        text.push_str(&format!(" Das Symbol ließ sich nicht löschen: {}", left.join(", ")));
    }
    Ok(text)
}

/// Zur vorigen Datei zurück (die jetzige wird dann die vorige).
pub fn restore(runner: &mut dyn Runner, paths: &Paths, id: &str) -> Result<Entry, String> {
    let e = find(paths, id)?;
    if e.previous.is_empty() || !Path::new(&e.previous).is_file() {
        return Err("Es ist keine vorige Fassung aufgehoben.".into());
    }
    let seen = inspect(runner, paths, Path::new(&e.previous))?;
    let mut next = e.clone();
    next.path = e.previous.clone();
    next.version = seen.version.clone();
    next.size = seen.size;
    next.release = if e.previous_tag.is_empty() { "vorige".into() } else { e.previous_tag.clone() };
    next.release_tag = e.previous_tag.clone();
    next.previous = e.path.clone();
    next.previous_tag = e.release_tag.clone();
    let icon = keep_icon(paths, id, &seen.icon);
    if !icon.is_empty() {
        next.icon = icon;
    }
    save(paths, &next)?;
    Ok(next)
}

/// Die Quelle einer App setzen (`None`: keine Updates mehr). Der Stand gilt danach als unbekannt,
/// bis die nächste Abfrage ihn an der Prüfsumme erkennt.
pub fn set_source(paths: &Paths, id: &str, source: Option<Source>) -> Result<Entry, String> {
    let mut e = find(paths, id)?;
    if e.source != source {
        e.release.clear();
        e.release_tag.clear();
    }
    e.source = source;
    e.embedded = false;
    save(paths, &e)?;
    forget_state(paths, id);
    Ok(e)
}

// --- Die Quelle fragen (GitHub, GitLab, Gitea, feste Adresse) -----------------------------------------

/// Eine Datei eines Releases.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Asset {
    pub name: String,
    pub url: String,
    pub size: u64,
    /// Prüfsumme in Hex, soweit die Quelle eine nennt: SHA-256 (GitHub, 64 Zeichen) oder SHA-1
    /// (aus einer .zsync-Datei, 40 Zeichen)
    pub digest: String,
    /// Zeitpunkt des Hochladens
    pub updated: String,
}

/// Ein Release.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Release {
    pub tag: String,
    pub published: String,
    /// nur die AppImage-Dateien für x86-64
    pub assets: Vec<Asset>,
}

/// Nennt der Dateiname eine andere Architektur? Nach Wörtern, damit „Charm“ nicht als „arm“ zählt.
fn foreign_arch(lower: &str) -> bool {
    const OTHER: [&str; 17] =
        ["aarch64", "arm64", "arm", "armhf", "armel", "armv7", "armv7l", "armv6", "arm32", "i386", "i686", "ia32", "riscv64", "ppc64", "ppc64le", "s390x", "loongarch64"];
    lower.split(|c: char| !c.is_ascii_alphanumeric()).any(|word| OTHER.contains(&word))
}

fn own_arch(lower: &str) -> bool {
    ["x86_64", "x86-64", "amd64", "x64"].iter().any(|a| lower.contains(a))
}

/// Eine AppImage-Datei für diese Architektur? (Name in Kleinbuchstaben.)
fn wanted_file(lower: &str) -> bool {
    lower.ends_with(".appimage") && !foreign_arch(lower)
}

/// Wenn es ausdrücklich für x86-64 benannte Dateien gibt, nur diese; sortiert.
fn settle_assets(mut assets: Vec<Asset>) -> Vec<Asset> {
    if assets.iter().any(|a| own_arch(&a.name.to_ascii_lowercase())) {
        assets.retain(|a| own_arch(&a.name.to_ascii_lowercase()));
    }
    assets.sort_by(|a, b| a.name.cmp(&b.name));
    assets.dedup_by(|a, b| a.name == b.name);
    assets
}

/// Eine Adresse zum Laden: https, ohne Leer- und Steuerzeichen, und sie beginnt mit `prefix`
/// (Vergleich ohne Groß-/Kleinschreibung).
fn download_url_ok(url: &str, prefix: &str) -> bool {
    url.len() <= 2000 && url.to_lowercase().starts_with(&prefix.to_lowercase()) && !url.chars().any(|c| c.is_whitespace() || c.is_control())
}

/// Die Antwort von GitHub oder Gitea/Forgejo auf „Release“ lesen (beide antworten in derselben
/// Form). Behält nur AppImage-Dateien für diese Architektur: die ausdrücklich für x86-64
/// benannten, sonst die ohne fremde Architektur im Namen. Nur Dateien, die beim Dienst selbst
/// liegen: bei GitHub unter `…/besitzer/projekt/releases/download/`, bei Gitea auf demselben Server.
pub fn parse_release(json: &str, source: &Source) -> Result<Release, String> {
    if source.kind == "gitlab" {
        return parse_gitlab_release(json, source);
    }
    let service = source.service();
    let v: serde_json::Value = serde_json::from_str(json).map_err(|_| format!("{service} hat etwas Unerwartetes geantwortet."))?;
    let tag = clean(v["tag_name"].as_str().unwrap_or(""), 120);
    if tag.is_empty() {
        return Err(clean(v["message"].as_str().unwrap_or(&format!("{service} nennt kein Release.")), 160));
    }
    let github = source.kind.is_empty();
    let wanted = if github { format!("https://github.com/{}/{}/releases/download/", source.owner, source.repo) } else { format!("https://{}/", source.host) };
    let assets: Vec<Asset> = v["assets"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or(&[])
        .iter()
        .filter_map(|a| {
            let name = a["name"].as_str()?;
            let url = a["browser_download_url"].as_str()?;
            if !wanted_file(&name.to_ascii_lowercase()) || !download_url_ok(url, &wanted) {
                return None;
            }
            let digest = a["digest"].as_str().filter(|_| github).and_then(|d| d.strip_prefix("sha256:")).filter(|d| d.len() == 64 && d.bytes().all(|b| b.is_ascii_hexdigit())).unwrap_or("");
            Some(Asset {
                name: clean(name, 200),
                url: url.to_string(),
                size: a["size"].as_u64().unwrap_or(0),
                digest: digest.to_ascii_lowercase(),
                updated: clean(a["updated_at"].as_str().or_else(|| a["created_at"].as_str()).unwrap_or(""), 40),
            })
        })
        .collect();
    Ok(Release { tag, published: clean(v["published_at"].as_str().unwrap_or(""), 40), assets: settle_assets(assets) })
}

/// Die Antwort von GitLab auf „Release“ lesen. Dateien hängen dort als Verweise am Release
/// (`assets.links`); gezählt werden nur Verweise auf AppImage-Dateien, die auf demselben Server
/// liegen. Größe und Prüfsumme nennt GitLab nicht.
pub fn parse_gitlab_release(json: &str, source: &Source) -> Result<Release, String> {
    let service = source.service();
    let v: serde_json::Value = serde_json::from_str(json).map_err(|_| format!("{service} hat etwas Unerwartetes geantwortet."))?;
    let tag = clean(v["tag_name"].as_str().unwrap_or(""), 120);
    if tag.is_empty() {
        let message = v["message"].as_str().or_else(|| v["error"].as_str()).map(|m| clean(m, 160));
        return Err(message.unwrap_or_else(|| format!("{service} nennt kein Release.")));
    }
    let wanted = format!("https://{}/", source.host);
    let assets: Vec<Asset> = v["assets"]["links"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or(&[])
        .iter()
        .filter_map(|l| {
            // der feste Verweis des Releases, wenn es einen gibt; sonst das Ziel selbst
            let url = [l["direct_asset_url"].as_str(), l["url"].as_str()].into_iter().flatten().find(|u| download_url_ok(u, &wanted))?;
            let from_url = url.split(['?', '#']).next().unwrap_or("").rsplit('/').next().unwrap_or("");
            let given = l["name"].as_str().unwrap_or("");
            // der Name des Verweises ist frei wählbar („Linux“) – dann zählt der Dateiname aus der Adresse
            let name = if wanted_file(&given.to_ascii_lowercase()) { given } else { from_url };
            wanted_file(&name.to_ascii_lowercase()).then(|| Asset { name: clean(name, 200), url: url.to_string(), ..Asset::default() })
        })
        .collect();
    Ok(Release { tag, published: clean(v["released_at"].as_str().unwrap_or(""), 40), assets: settle_assets(assets) })
}

/// Der Kopf einer .zsync-Datei: Textzeilen `Name: Wert` bis zur ersten Leerzeile. Daraus die eine
/// Datei, auf die sie zeigt – mit Länge und SHA-1. `URL:` darf neben der .zsync-Datei liegen
/// (ohne Schema) oder eine vollständige https-Adresse sein.
pub fn parse_zsync(head: &str, source: &Source) -> Result<Release, String> {
    let service = source.service();
    let header = head.split("\n\n").next().unwrap_or("");
    let field = |name: &str| {
        header.lines().find_map(|l| {
            let (k, v) = l.split_once(':')?;
            k.trim().eq_ignore_ascii_case(name).then(|| v.trim().to_string())
        })
    };
    if field("zsync").is_none() {
        return Err(format!("{service} liefert unter dieser Adresse keine .zsync-Datei."));
    }
    let target = field("URL").filter(|u| !u.is_empty()).ok_or("Die .zsync-Datei nennt keine Adresse der Datei.")?;
    let dir = source.url.rsplit_once('/').map_or("", |(d, _)| d);
    let url = if target.contains("://") {
        target.clone()
    } else if let Some(absolute) = target.strip_prefix('/') {
        format!("https://{}/{absolute}", url_host(&source.url).unwrap_or(""))
    } else {
        format!("{dir}/{target}")
    };
    if !valid_url(&url) {
        return Err("Die .zsync-Datei zeigt auf eine Adresse, die MikOS Cockpit nicht lädt (nur https).".into());
    }
    let file = field("Filename").filter(|f| !f.is_empty() && !f.contains('/')).unwrap_or_else(|| url.split(['?', '#']).next().unwrap_or("").rsplit('/').next().unwrap_or("").to_string());
    let sha1 = field("SHA-1").map(|h| h.to_ascii_lowercase()).filter(|h| h.len() == 40 && h.bytes().all(|b| b.is_ascii_hexdigit())).ok_or("Die .zsync-Datei nennt keine Prüfsumme (SHA-1).")?;
    let size = field("Length").and_then(|l| l.parse::<u64>().ok()).filter(|l| *l > 0).ok_or("Die .zsync-Datei nennt keine Länge.")?;
    let mtime = clean(&field("MTime").unwrap_or_default(), 40);
    if !file.to_ascii_lowercase().ends_with(".appimage") {
        return Err("Die .zsync-Datei gehört nicht zu einem AppImage.".into());
    }
    // „Tag“ für die Anzeige: der Zeitpunkt, sonst der Anfang der Prüfsumme
    let tag = if mtime.is_empty() { format!("Stand {}", &sha1[..8]) } else { mtime.clone() };
    Ok(Release { tag, published: mtime, assets: vec![Asset { name: clean(&file, 200), url, size, digest: sha1.clone(), updated: sha1 }] })
}

/// Die Kopfzeilen, mit denen ein Server auf die Frage nach einer Datei antwortet (`curl -I`, nach
/// Weiterleitungen zählt der letzte Block). Daraus der „Stand“: ETag, sonst Änderungsdatum und Länge.
pub fn parse_file_head(head: &str, source: &Source) -> Result<Release, String> {
    let block = head.replace('\r', "");
    let block = block.split("\n\n").filter(|b| b.trim_start().starts_with("HTTP/")).last().unwrap_or("");
    let field = |name: &str| {
        block.lines().find_map(|l| {
            let (k, v) = l.split_once(':')?;
            k.trim().eq_ignore_ascii_case(name).then(|| clean(v.trim(), 200))
        })
    };
    let file = source.url.split(['?', '#']).next().unwrap_or("").rsplit('/').next().unwrap_or("").to_string();
    if !file.to_ascii_lowercase().ends_with(".appimage") {
        return Err("Die Adresse nennt keine AppImage-Datei (sie muss auf .AppImage enden).".into());
    }
    let size = field("content-length").and_then(|l| l.parse::<u64>().ok()).unwrap_or(0);
    let changed = field("last-modified").unwrap_or_default();
    let etag = field("etag").map(|e| e.trim_start_matches("W/").trim_matches('"').to_string()).unwrap_or_default();
    // ohne jede Angabe lässt sich „neuer“ nicht erkennen – dann bleibt der Stand leer
    let stand = if !etag.is_empty() { etag } else if !changed.is_empty() { format!("{changed}/{size}") } else { String::new() };
    let tag = if !changed.is_empty() { changed.clone() } else if stand.is_empty() { "ohne Angabe".to_string() } else { format!("Stand {}", stand.chars().take(12).collect::<String>()) };
    Ok(Release { tag, published: changed, assets: vec![Asset { name: clean(&file, 200), url: source.url.clone(), size, digest: String::new(), updated: stand }] })
}

/// Passt `name` auf `pattern`? Nur `*` ist besonders; Groß- und Kleinschreibung zählen nicht.
pub fn matches(pattern: &str, name: &str) -> bool {
    let (p, n): (Vec<char>, Vec<char>) = (pattern.to_lowercase().chars().collect(), name.to_lowercase().chars().collect());
    let (mut pi, mut ni, mut star, mut mark) = (0, 0, None, 0);
    while ni < n.len() {
        if pi < p.len() && p[pi] == '*' {
            star = Some(pi);
            mark = ni;
            pi += 1;
        } else if pi < p.len() && p[pi] == n[ni] {
            pi += 1;
            ni += 1;
        } else if let Some(s) = star {
            pi = s + 1;
            mark += 1;
            ni = mark;
        } else {
            return false;
        }
    }
    p[pi..].iter().all(|c| *c == '*')
}

/// Ein Muster, das dieselbe Datei auch im nächsten Release trifft: Ziffernfolgen (Fassung, Datum)
/// werden zu `*`, die Architektur bleibt wörtlich.
pub fn pattern_for(name: &str) -> String {
    const KEEP: [&str; 6] = ["x86_64", "x86-64", "amd64", "x64", "glibc2", "qt6"];
    let lower = name.to_ascii_lowercase();
    let chars: Vec<char> = name.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        let rest: String = lower.chars().skip(i).collect();
        if let Some(k) = KEEP.iter().find(|k| rest.starts_with(**k)) {
            out.extend(&chars[i..i + k.len()]);
            i += k.len();
        } else if chars[i].is_ascii_digit() {
            while i < chars.len() && chars[i].is_ascii_digit() {
                i += 1;
            }
            out.push('*');
        } else {
            out.push(chars[i]);
            i += 1;
        }
    }
    // „*.*.*“ und „**“ zu einem Stern
    loop {
        let next = out.replace("*.*", "*").replace("**", "*");
        if next == out {
            break;
        }
        out = next;
    }
    out
}

/// Welche Datei eines Releases gemeint ist.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Pick<'a> {
    One(&'a Asset),
    /// mehrere kommen in Frage – der Benutzer wählt
    Many,
    None,
}

pub fn pick<'a>(release: &'a Release, pattern: &str) -> Pick<'a> {
    if !pattern.is_empty() {
        let hits: Vec<&Asset> = release.assets.iter().filter(|a| matches(pattern, &a.name)).collect();
        if hits.len() == 1 {
            return Pick::One(hits[0]);
        }
    }
    match release.assets.len() {
        0 => Pick::None,
        1 => Pick::One(&release.assets[0]),
        _ => Pick::Many,
    }
}

/// Der Stand, an dem sich „neuer“ entscheidet: beim neuesten Release das Tag; bei einem festen Tag
/// (`continuous`, `nightly`) der Zeitpunkt, zu dem die Datei hochgeladen wurde; bei einer festen
/// Adresse die Prüfsumme aus der .zsync-Datei bzw. die Angaben des Servers.
fn marker(source: &Source, release: &Release, asset: &Asset) -> String {
    if !source.is_project() {
        asset.updated.clone()
    } else if source.channel.is_empty() {
        release.tag.clone()
    } else {
        format!("{}@{}", release.tag, asset.updated)
    }
}

/// Fragt die Quelle nach ihrem Stand: bei einem Projekt das Release, bei einer festen Adresse
/// die .zsync-Datei bzw. die Kopfzeilen der Datei.
pub fn fetch_release(runner: &mut dyn Runner, source: &Source) -> Result<Release, String> {
    if !source.valid() {
        return Err("Die Quelle ist nicht lesbar.".into());
    }
    let service = source.service();
    let url = source.api();
    // --max-redirs: curl folgte sonst bis zu 50 Weiterleitungen; die Dienste brauchen höchstens zwei oder drei
    let common = ["-sS", "-L", "--max-redirs", MAX_REDIRECTS, "--proto", "=https", "--proto-redir", "=https", "--connect-timeout", "10", "--max-time", "25", "-A", "mikos-cockpit"];
    let unreachable = |text: &str| format!("{service} ist nicht erreichbar ({}).", clean(text.lines().last().unwrap_or("kein Netz?"), 160));
    match source.kind.as_str() {
        "zsync" => {
            // nur den Anfang: Dahinter stehen die Prüfsummen der Blöcke (binär)
            let mut call = args(&common);
            call.extend(args(&["-f", "--max-filesize", "33554432", "--range", "0-16383", "--", &url]));
            let out = runner.run("curl", &call).map_err(|e| format!("curl fehlt: {e}"))?;
            if out.code != 0 {
                return Err(if out.text.contains("404") { format!("Unter dieser Adresse gibt es bei {service} keine .zsync-Datei (mehr).") } else { unreachable(&out.text) });
            }
            parse_zsync(&out.text, source)
        }
        "url" => {
            let mut call = args(&common);
            call.extend(args(&["-f", "-I", "--", &url]));
            let out = runner.run("curl", &call).map_err(|e| format!("curl fehlt: {e}"))?;
            if out.code != 0 {
                return Err(if out.text.contains("404") { format!("Unter dieser Adresse gibt es bei {service} keine Datei (mehr).") } else { unreachable(&out.text) });
            }
            parse_file_head(&out.text, source)
        }
        _ => {
            let mut call = args(&common);
            call.extend(args(&["--max-filesize", "4194304"]));
            if source.kind.is_empty() {
                call.extend(args(&["-H", "Accept: application/vnd.github+json", "-H", "X-GitHub-Api-Version: 2022-11-28"]));
            } else {
                call.extend(args(&["-H", "Accept: application/json"]));
            }
            call.extend(args(&["-w", "\n%{http_code}", "--", &url]));
            let out = runner.run("curl", &call).map_err(|e| format!("curl fehlt: {e}"))?;
            let (body, code) = out.text.trim_end().rsplit_once('\n').unwrap_or(("", out.text.trim()));
            match (out.code, code.trim()) {
                (0, "200") => parse_release(body, source),
                (0, "404") => Err(if source.channel.is_empty() {
                    format!("{}: Das Projekt gibt es nicht (oder es ist nicht öffentlich), oder es hat kein veröffentlichtes Release.", source.label())
                } else {
                    format!("{}: Das Release „{}“ gibt es nicht.", source.label(), source.channel)
                }),
                (0, "401") => Err(format!("{}: Das Projekt ist nicht öffentlich – ohne Anmeldung fragt MikOS Cockpit nicht ab.", source.label())),
                (0, "403" | "429") => {
                    // meist die Grenze für Abfragen ohne Anmeldung; sonst sagt der Dienst (oder ein Proxy davor), warum
                    let message = serde_json::from_str::<serde_json::Value>(body).ok().and_then(|v| v["message"].as_str().map(|m| clean(m, 160))).unwrap_or_default();
                    Err(if message.is_empty() || message.to_lowercase().contains("rate limit") {
                        if source.kind.is_empty() {
                            "GitHub nimmt gerade keine weiteren Abfragen von diesem Anschluss an (ohne Anmeldung 60 je Stunde). Später noch einmal.".to_string()
                        } else {
                            format!("{service} nimmt gerade keine weiteren Abfragen von diesem Anschluss an. Später noch einmal.")
                        }
                    } else {
                        format!("{service} lehnt die Abfrage ab: {message}")
                    })
                }
                (0, other) => Err(format!("{service} antwortet mit {other}.")),
                _ => Err(unreachable(&out.text)),
            }
        }
    }
}

/// Was das Nachschlagen eines Projekts ergibt.
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Lookup {
    pub source: Source,
    pub page: String,
    pub tag: String,
    pub published: String,
    pub assets: Vec<Asset>,
    /// die Datei, die ohne Nachfrage genommen würde (leer: bitte wählen)
    pub chosen: String,
    /// unter welcher Kennung es die App wohl schon gibt (leer: neu)
    pub note: String,
}

pub fn lookup(runner: &mut dyn Runner, input: &str) -> Result<Lookup, String> {
    lookup_source(runner, parse_source(input)?)
}

/// Wie [`lookup`], für eine schon bekannte Quelle (mit ihrem festen Release, falls sie eines hat).
pub fn lookup_source(runner: &mut dyn Runner, source: Source) -> Result<Lookup, String> {
    let release = fetch_release(runner, &source)?;
    if release.assets.is_empty() {
        return Err(format!(
            "Das Release {} von {} enthält kein AppImage für x86-64{}.",
            release.tag,
            source.label(),
            if source.kind == "gitlab" { " (gezählt werden nur Dateien, die bei GitLab selbst liegen)" } else { "" }
        ));
    }
    let chosen = match pick(&release, &source.pattern) {
        Pick::One(a) => a.name.clone(),
        _ => String::new(),
    };
    Ok(Lookup { page: source.page(), tag: release.tag, published: release.published, assets: release.assets, chosen, source, note: String::new() })
}

fn sha256(runner: &mut dyn Runner, file: &Path) -> Option<String> {
    checksum(runner, "sha256sum", 64, file)
}

/// Prüfsumme einer Datei mit `sha256sum` oder `sha1sum` (coreutils).
fn checksum(runner: &mut dyn Runner, tool: &str, len: usize, file: &Path) -> Option<String> {
    let out = runner.run(tool, &args(&["--", &file.to_string_lossy()])).ok()?;
    let hex: String = out.text.trim_start_matches('\\').chars().take(len).collect();
    (out.code == 0 && hex.len() == len && hex.bytes().all(|b| b.is_ascii_hexdigit())).then(|| hex.to_ascii_lowercase())
}

/// Ist die Datei auf der Platte dieselbe wie die der Quelle? Nur mit Prüfsumme der Quelle zu sagen.
fn same_file(runner: &mut dyn Runner, asset: &Asset, file: &Path) -> bool {
    match asset.digest.len() {
        64 => sha256(runner, file).as_deref() == Some(asset.digest.as_str()),
        40 => checksum(runner, "sha1sum", 40, file).as_deref() == Some(asset.digest.as_str()),
        _ => false,
    }
}

/// Wohin ein Download zunächst geschrieben wird (die Oberfläche liest daran den Fortschritt ab).
/// Der Name ist fest – deshalb läuft höchstens ein Download zur Zeit, siehe [`download_lock`].
pub fn part_file(paths: &Paths) -> PathBuf {
    paths.apps.join(".mikos-cockpit-download.teil")
}

/// Die Sperre für Downloads: Wer sie hält, darf die Teil-Datei schreiben und einsortieren. Ein zweiter
/// Download – aus einem zweiten Fenster von MikOS Cockpit oder einem zweiten Faden – bekommt sie nicht
/// und rührt die Teil-Datei des ersten nicht an. Die Sperre hängt an der geöffneten Datei (`flock`):
/// Sie endet, wenn der Rückgabewert verworfen wird oder der Prozess endet; nach einem Absturz bleibt
/// nichts zurück, das von Hand zu lösen wäre.
pub fn download_lock(paths: &Paths) -> Result<fs::File, String> {
    // im Cache, nicht in ~/Applications: Dort soll nichts liegen, was keine App ist
    fs::create_dir_all(&paths.cache).map_err(|e| format!("{} lässt sich nicht anlegen: {e}", paths.cache.display()))?;
    let file = paths.cache.join("download.sperre");
    let lock = fs::OpenOptions::new().create(true).truncate(false).write(true).open(&file).map_err(|e| format!("{} lässt sich nicht anlegen: {e}", file.display()))?;
    match lock.try_lock() {
        Ok(()) => Ok(lock),
        Err(fs::TryLockError::WouldBlock) => Err("Es läuft schon ein Download von MikOS Cockpit (in einem anderen Fenster?). Bitte warten, bis er fertig ist.".into()),
        Err(fs::TryLockError::Error(e)) => Err(format!("Die Sperre für Downloads ließ sich nicht setzen: {e}")),
    }
}

/// Lädt eine Datei eines Releases und prüft sie. Ergebnis: die Teil-Datei und ein Satz zur Prüfung.
fn download(runner: &mut dyn Runner, paths: &Paths, source: &Source, asset: &Asset) -> Result<(PathBuf, String), String> {
    let service = source.service();
    if asset.size > MAX_DOWNLOAD {
        return Err("Die Datei ist größer als 4 GiB – das lädt MikOS Cockpit nicht.".into());
    }
    fs::create_dir_all(&paths.apps).map_err(|e| format!("{} lässt sich nicht anlegen: {e}", paths.apps.display()))?;
    let part = part_file(paths);
    let _ = fs::remove_file(&part);
    let fail = |text: String| {
        let _ = fs::remove_file(&part);
        Err(text)
    };
    let out = runner
        .run(
            "curl",
            &args(&[
                "-sS", "-f", "-L", "--max-redirs", MAX_REDIRECTS, "--proto", "=https", "--proto-redir", "=https", "--connect-timeout", "15",
                // eine Verbindung, die stockt (unter 1 KiB/s über eine Minute), gilt als abgebrochen
                "--speed-limit", "1024", "--speed-time", "60", "--max-filesize", &MAX_DOWNLOAD.to_string(), "-A", "mikos-cockpit", "-o",
                &part.to_string_lossy(), &asset.url,
            ]),
        )
        .map_err(|e| format!("curl fehlt: {e}"))?;
    if out.code != 0 {
        // die häufigen Rückgabewerte von curl in Worten; die Meldung von curl bleibt dahinter
        let why = match out.code {
            6 | 7 => "kein Netz oder der Server ist nicht erreichbar",
            18 => "die Verbindung brach mitten in der Datei ab",
            22 => "der Server lehnt die Anfrage ab oder die Datei gibt es nicht mehr",
            23 => "die Datei ließ sich nicht schreiben – ist der Datenträger voll oder ~/Applications nicht beschreibbar?",
            28 => "keine Antwort oder die Verbindung stockte zu lange",
            35 | 60 => "die verschlüsselte Verbindung kam nicht zustande",
            63 => "die Datei ist größer als 4 GiB",
            _ => "",
        };
        let said = clean(out.text.lines().last().unwrap_or(""), 160);
        return fail(match (why.is_empty(), said.is_empty()) {
            (true, true) => format!("Der Download ist gescheitert (curl, Rückgabe {}).", out.code),
            (true, false) => format!("Der Download ist gescheitert ({said})."),
            (false, true) => format!("Der Download ist gescheitert: {why}."),
            (false, false) => format!("Der Download ist gescheitert: {why} ({said})."),
        });
    }
    let size = fs::metadata(&part).map(|m| m.len()).unwrap_or(0);
    // nennt der Server keine Größe, greift --max-filesize nicht: hier nachmessen
    if size > MAX_DOWNLOAD {
        return fail("Die geladene Datei ist größer als 4 GiB – verworfen.".into());
    }
    if size == 0 {
        return fail("Die geladene Datei ist leer – verworfen.".into());
    }
    if asset.size > 0 && size != asset.size {
        return fail(format!("Die geladene Datei hat {size} Byte, {service} nennt {} – verworfen.", asset.size));
    }
    // SHA-256 nennt GitHub (64 Zeichen), SHA-1 steht in einer .zsync-Datei (40 Zeichen)
    let (tool, kind) = match asset.digest.len() {
        64 => ("sha256sum", "SHA-256"),
        40 => ("sha1sum", "SHA-1"),
        _ => ("", ""),
    };
    let checked = if tool.is_empty() {
        match (asset.size > 0, source.kind.as_str()) {
            (true, _) => format!("Größe geprüft ({service} nennt für diese Datei keine Prüfsumme)"),
            (false, _) => format!("ungeprüft geladen ({service} nennt für diese Datei weder Größe noch Prüfsumme)"),
        }
    } else {
        match checksum(runner, tool, asset.digest.len(), &part) {
            Some(sum) if sum == asset.digest && source.kind == "zsync" => format!("Größe und {kind} stimmen mit den Angaben der .zsync-Datei überein"),
            Some(sum) if sum == asset.digest => format!("Größe und {kind} stimmen mit den Angaben von {service} überein"),
            Some(_) => return fail(format!("Die Prüfsumme der geladenen Datei stimmt nicht mit der Angabe von {service} überein – verworfen.")),
            None => return fail(format!("Die Prüfsumme ließ sich nicht berechnen ({tool}) – verworfen.")),
        }
    };
    if read_header(&part).map(|h| h.kind).unwrap_or(0) == 0 {
        return fail("Die geladene Datei ist kein AppImage – verworfen.".into());
    }
    Ok((part, checked))
}

/// Ein AppImage aus einer Quelle holen und aufnehmen (neu oder als neuere Fassung einer
/// schon aufgenommenen App). `asset_name`: die gewählte Datei des Releases.
pub fn install(runner: &mut dyn Runner, paths: &Paths, source: &Source, asset_name: &str) -> Result<(Entry, String), String> {
    let release = fetch_release(runner, source)?;
    let asset = release.assets.iter().find(|a| a.name == asset_name).ok_or("Diese Datei gibt es im Release nicht (mehr).")?;
    let mut source = source.clone();
    // bei einer festen Adresse gibt es nur die eine Datei – kein Muster nötig
    if source.is_project() && (release.assets.len() > 1 || source.pattern.is_empty()) {
        source.pattern = pattern_for(&asset.name);
    }
    take_in(runner, paths, &source, &release, asset, None)
}

/// Geladenes prüfen, ablegen und eintragen. `known`: die App, die aktualisiert wird.
fn take_in(runner: &mut dyn Runner, paths: &Paths, source: &Source, release: &Release, asset: &Asset, known: Option<&Entry>) -> Result<(Entry, String), String> {
    // bis diese Funktion endet: kein zweiter Download (die Teil-Datei hat einen festen Namen)
    let _lock = download_lock(paths)?;
    let (part, checked) = download(runner, paths, source, asset)?;
    let seen = match inspect(runner, paths, &part) {
        Ok(s) => s,
        Err(e) => {
            let _ = fs::remove_file(&part);
            return Err(e);
        }
    };
    // Bei einem Update bleibt die Kennung, auch wenn die neue Datei sich anders nennt.
    let id = known.map(|k| k.id.clone()).unwrap_or_else(|| if seen.read { seen.id.clone() } else { slug(&source.short()) });
    if id.is_empty() {
        let _ = fs::remove_file(&part);
        return Err("Aus dem Namen lässt sich keine Kennung bilden.".into());
    }
    let old = known.cloned().or_else(|| find(paths, &id).ok());
    // Die alte Datei aus dem Weg, falls sie genauso heißt wie die neue
    // (eine alte Datei, die fehlt, wird nicht als vorige Fassung geführt). Alles ab hier lässt sich
    // zurücknehmen, bis der neue Eintrag geschrieben ist – scheitert ein Schritt, steht alles wie vorher.
    let mut previous = old.as_ref().map(|o| o.path.clone()).filter(|p| Path::new(p).is_file()).unwrap_or_default();
    let target = paths.apps.join(safe_file_name(&asset.name));
    let mut undo = Undo::default();
    // die bisher aufgehobene vorige Fassung, falls sie dem Beiseitelegen im Weg liegt: bis zum Schluss aufheben
    let mut parked: Option<PathBuf> = None;
    let give_up = |undo: Undo, part: &Path, text: String| {
        undo.rollback();
        let _ = fs::remove_file(part);
        Err(text)
    };
    if let Some(o) = &old {
        if Path::new(&o.path) == target && target.is_file() && in_apps(paths, &target) {
            let aside = paths.apps.join(format!("{}.vorige", safe_file_name(&asset.name)));
            if aside.exists() {
                let park = paths.apps.join(format!(".{}.vorige.alt", safe_file_name(&asset.name)));
                let _ = fs::remove_file(&park);
                if let Err(e) = undo.rename(&aside, &park) {
                    return give_up(undo, &part, format!("Die aufgehobene vorige Datei lässt sich nicht beiseitelegen: {e}"));
                }
                parked = Some(park);
            }
            if let Err(e) = undo.rename(&target, &aside) {
                return give_up(undo, &part, format!("Die bisherige Datei lässt sich nicht beiseitelegen: {e}"));
            }
            previous = aside.to_string_lossy().into_owned();
        }
    }
    let dest = match place(paths, &part, &asset.name, true) {
        Ok(d) => d,
        Err(e) => return give_up(undo, &part, e),
    };
    undo.created.push(dest.clone());
    let mut seen = seen;
    seen.id = id;
    if !seen.read {
        seen.name = old.as_ref().map(|o| o.name.clone()).unwrap_or_else(|| source.short());
    }
    let mut entry = entry_from(paths, &seen, &dest);
    entry.size = asset.size.max(seen.size);
    if entry.icon.is_empty() {
        entry.icon = old.as_ref().map(|o| o.icon.clone()).unwrap_or_default();
    }
    entry.source = Some(source.clone());
    entry.embedded = old.as_ref().is_some_and(|o| o.embedded && o.source.as_ref() == Some(source));
    entry.release = marker(source, release, asset);
    entry.release_tag = release.tag.clone();
    if let Some(o) = &old {
        entry.previous = previous.clone();
        entry.previous_tag = o.release_tag.clone();
    }
    if let Err(e) = save(paths, &entry) {
        return give_up(undo, &part, e);
    }
    // Der neue Stand gilt. Erst jetzt verschwindet, was niemand mehr braucht: die vorvorige Datei.
    if let Some(park) = parked {
        let _ = fs::remove_file(park);
    }
    if let Some(o) = &old {
        if previous != o.previous && o.previous != entry.path {
            remove_owned(paths, &o.previous);
        }
    }
    forget_state(paths, &entry.id);
    Ok((entry, checked))
}

// --- Updates --------------------------------------------------------------------------------------

/// Was die letzte Abfrage zu einer App ergab.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Seen {
    /// Stand der Quelle (wie [`Entry::release`])
    pub marker: String,
    pub tag: String,
    pub asset: String,
    pub size: u64,
    /// mehrere Dateien kämen in Frage – der Benutzer muss wählen
    pub ambiguous: bool,
    /// warum die Abfrage scheiterte (leer: sie gelang)
    pub error: String,
}

/// Der gemerkte Stand der Abfragen.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct State {
    /// wann zuletzt gefragt wurde (Sekunden seit 1970)
    pub checked: u64,
    pub apps: BTreeMap<String, Seen>,
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

pub fn read_state(paths: &Paths) -> State {
    fs::read_to_string(paths.state_file()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

fn write_state(paths: &Paths, state: &State) {
    if let Ok(text) = serde_json::to_string(state) {
        let _ = write_atomic(&paths.state_file(), &text);
    }
}

fn forget_state(paths: &Paths, id: &str) {
    let mut state = read_state(paths);
    if state.apps.remove(id).is_some() {
        write_state(paths, &state);
    }
}

/// Ist die letzte Abfrage noch frisch genug?
pub fn fresh(state: &State, at: u64) -> bool {
    state.checked > 0 && at >= state.checked && at - state.checked < CHECK_INTERVAL
}

/// Fragt für jede App mit Quelle nach dem Stand – höchstens alle sechs Stunden, außer mit `force`.
/// Apps, deren Stand unbekannt ist, werden an Größe und Prüfsumme der Datei erkannt.
pub fn check(runner: &mut dyn Runner, paths: &Paths, force: bool) -> State {
    let entries = list(paths);
    let old = read_state(paths);
    let with_source: Vec<&Entry> = entries.iter().filter(|e| e.source.is_some()).collect();
    if with_source.is_empty() || (!force && fresh(&old, now()) && with_source.iter().all(|e| old.apps.contains_key(&e.id))) {
        return old;
    }
    let mut state = State { checked: now(), apps: BTreeMap::new() };
    for e in with_source {
        let source = e.source.as_ref().expect("gefiltert");
        let seen = match fetch_release(runner, source) {
            Err(error) => Seen { error, ..Seen::default() },
            Ok(release) => match pick(&release, &source.pattern) {
                Pick::None => Seen { tag: release.tag.clone(), error: format!("Das Release {} enthält kein AppImage für x86-64.", release.tag), ..Seen::default() },
                Pick::Many => Seen { tag: release.tag.clone(), ambiguous: true, ..Seen::default() },
                Pick::One(asset) => {
                    let m = marker(source, &release, asset);
                    // Stand unbekannt (Datei von Hand aufgenommen): dieselbe Datei wie im Release?
                    if e.release.is_empty() && e.present && asset.size == e.size && same_file(runner, asset, Path::new(&e.path)) {
                        // frisch lesen: Ein Vorgang nebenher kann den Eintrag inzwischen geändert haben
                        if let Some(mut known) = find(paths, &e.id).ok().filter(|k| k.path == e.path && k.release.is_empty() && k.source == e.source) {
                            known.release = m.clone();
                            known.release_tag = release.tag.clone();
                            let _ = save(paths, &known);
                        }
                    }
                    Seen { marker: m, tag: release.tag.clone(), asset: asset.name.clone(), size: asset.size, ..Seen::default() }
                }
            },
        };
        state.apps.insert(e.id.clone(), seen);
    }
    write_state(paths, &state);
    state
}

/// Eine App auf den Stand ihrer Quelle bringen. `asset_name` leer: die Datei nach dem Muster.
pub fn update(runner: &mut dyn Runner, paths: &Paths, id: &str, asset_name: &str) -> Result<(Entry, String), String> {
    let e = find(paths, id)?;
    let mut source = e.source.clone().ok_or("Diese App hat keine Quelle.")?;
    let release = fetch_release(runner, &source)?;
    let asset = if asset_name.is_empty() {
        match pick(&release, &source.pattern) {
            Pick::One(a) => a,
            Pick::Many => return Err("Das Release enthält mehrere passende Dateien – bitte eine wählen.".into()),
            Pick::None => return Err(format!("Das Release {} enthält kein AppImage für x86-64.", release.tag)),
        }
    } else {
        let a = release.assets.iter().find(|a| a.name == asset_name).ok_or("Diese Datei gibt es im Release nicht (mehr).")?;
        if source.is_project() {
            source.pattern = pattern_for(&a.name);
        }
        a
    };
    if !e.release.is_empty() && e.release == marker(&source, &release, asset) && e.present {
        return Err(format!("{} ist schon auf dem Stand der Quelle ({}).", e.name, release.tag));
    }
    take_in(runner, paths, &source, &release, asset, Some(&e))
}

/// Eine Zeile der Seite: die App und was über Updates bekannt ist.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Row {
    #[serde(flatten)]
    pub entry: Entry,
    pub source_label: String,
    pub source_page: String,
    /// Es gibt eine neuere Fassung (oder der Stand ist unbekannt und die Quelle hat ein Release).
    pub update: bool,
    /// das Tag, das die Quelle anbietet, und die Größe der Datei dort
    pub available: String,
    pub available_size: u64,
    pub ambiguous: bool,
    pub error: String,
}

/// Apps und Stand zusammengeführt.
pub fn rows(paths: &Paths, state: &State) -> Vec<Row> {
    list(paths)
        .into_iter()
        .map(|entry| {
            let seen = state.apps.get(&entry.id).cloned().unwrap_or_default();
            let update = entry.source.is_some() && seen.error.is_empty() && (seen.ambiguous || (!seen.marker.is_empty() && seen.marker != entry.release));
            Row {
                source_label: entry.source.as_ref().map(Source::label).unwrap_or_default(),
                source_page: entry.source.as_ref().map(Source::page).unwrap_or_default(),
                update,
                available: seen.tag,
                available_size: seen.size,
                ambiguous: seen.ambiguous,
                error: if entry.source.is_some() { seen.error } else { String::new() },
                entry,
            }
        })
        .collect()
}

/// Zeilen für die Textausgabe (`mikos-cockpit --appimages`).
pub fn text(rows: &[Row]) -> String {
    if rows.is_empty() {
        return "AppImages: keine aufgenommen\n".to_string();
    }
    let mut out = format!("AppImages: {}\n", rows.len());
    for r in rows {
        let e = &r.entry;
        out.push_str(&format!(
            "  {} [{}] – {}{}{}\n",
            e.name,
            e.id,
            if e.source.is_some() { format!("Quelle {}", r.source_label) } else { "ohne Quelle".to_string() },
            if e.release_tag.is_empty() { String::new() } else { format!(", Stand {}", e.release_tag) },
            if !e.present { ", Datei fehlt".to_string() } else if r.update { format!(", Update: {}", r.available) } else { String::new() },
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::run::{Output, RecordingRunner};

    struct Scratch(PathBuf);
    impl Scratch {
        fn new(name: &str) -> Self {
            let p = std::env::temp_dir().join(format!("mikos-cockpit-appimage-{}-{name}", std::process::id()));
            let _ = fs::remove_dir_all(&p);
            fs::create_dir_all(&p).unwrap();
            Self(p)
        }
    }
    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    /// Eine ELF-Datei mit AppImage-Kennung, dem Abschnitt `.upd_info` und etwas dahinter.
    fn fake_appimage(update_info: &str, kind: u8) -> Vec<u8> {
        let names = b"\0.shstrtab\0.upd_info\0";
        let mut info = update_info.as_bytes().to_vec();
        info.resize(64, 0);
        let (names_at, info_at) = (64u64, 64 + names.len() as u64);
        let shoff = info_at + info.len() as u64;
        let mut f = vec![0u8; 64];
        f[..4].copy_from_slice(b"\x7fELF");
        f[4] = 2;
        f[5] = 1;
        if kind > 0 {
            f[8..11].copy_from_slice(&[b'A', b'I', kind]);
        }
        f[0x28..0x30].copy_from_slice(&shoff.to_le_bytes());
        f[0x3a..0x3c].copy_from_slice(&64u16.to_le_bytes());
        f[0x3c..0x3e].copy_from_slice(&3u16.to_le_bytes());
        f[0x3e..0x40].copy_from_slice(&1u16.to_le_bytes());
        f.extend_from_slice(names);
        f.extend_from_slice(&info);
        let mut section = |name: u32, off: u64, size: u64| {
            let mut s = vec![0u8; 64];
            s[..4].copy_from_slice(&name.to_le_bytes());
            s[0x18..0x20].copy_from_slice(&off.to_le_bytes());
            s[0x20..0x28].copy_from_slice(&size.to_le_bytes());
            f.extend_from_slice(&s);
        };
        section(0, 0, 0);
        section(1, names_at, names.len() as u64);
        section(11, info_at, 64);
        f.extend_from_slice(b"hsqs-und-so-weiter");
        f
    }

    /// Spielt `unsquashfs`, `curl` und `sha256sum`: packt einen Starter und ein Symbol aus, liefert
    /// eine Release-Antwort und schreibt beim Download die hinterlegte Datei.
    struct Fake {
        calls: Vec<Vec<String>>,
        desktop: Option<String>,
        release: String,
        code: &'static str,
        payload: Vec<u8>,
        sum: String,
        /// Antwort auf `unsquashfs -lls` (was die Muster im AppImage treffen)
        listing: String,
        /// Datei, die beim Auspacken verschwindet (stellt ein gescheitertes Ablegen nach)
        vanish: Option<PathBuf>,
        /// Rückgabewert von curl beim Download (0: klappt)
        curl_code: i32,
    }
    const LISTING: &str = "drwxr-xr-x root/root                54 2026-12-01 10:00 squashfs-root\n\
                           -rw-r--r-- root/root               120 2026-12-01 10:00 squashfs-root/demo.desktop\n\
                           -rw-r--r-- root/root                 3 2026-12-01 10:00 squashfs-root/demo.png\n\
                           lrwxrwxrwx root/root                 8 2026-12-01 10:00 squashfs-root/.DirIcon -> demo.png\n";
    impl Fake {
        fn new() -> Self {
            Self { calls: vec![], desktop: Some("[Desktop Entry]\nName=Demo App\nName[de]=Demo-Programm\nComment=Zum Testen\nIcon=demo\nCategories=Utility;\nX-AppImage-Version=1.2.3\n".into()), release: String::new(), code: "200", payload: vec![], sum: String::new(), listing: LISTING.into(), vanish: None, curl_code: 0 }
        }
    }
    impl Runner for Fake {
        fn run(&mut self, program: &str, a: &[String]) -> Result<Output, String> {
            let mut call = vec![program.to_string()];
            call.extend(a.iter().cloned());
            self.calls.push(call);
            match program {
                "unsquashfs" if a.iter().any(|x| x == "-lls") => Ok(Output { code: 0, text: self.listing.clone() }),
                "unsquashfs" => {
                    if let Some(gone) = &self.vanish {
                        let _ = fs::remove_file(gone);
                    }
                    let dir = PathBuf::from(&a[a.iter().position(|x| x == "-d").unwrap() + 1]);
                    if let Some(d) = &self.desktop {
                        fs::create_dir_all(&dir).unwrap();
                        fs::write(dir.join("demo.desktop"), d).unwrap();
                        fs::write(dir.join("demo.png"), b"PNG").unwrap();
                    }
                    Ok(Output { code: 0, text: String::new() })
                }
                "curl" => {
                    if let Some(o) = a.iter().position(|x| x == "-o") {
                        if self.curl_code != 0 {
                            // ein abgebrochener Download hinterlässt ein Stück der Datei
                            fs::write(&a[o + 1], &self.payload[..self.payload.len() / 2]).unwrap();
                            return Ok(Output { code: self.curl_code, text: "curl: (nachgestellt)".into() });
                        }
                        fs::write(&a[o + 1], &self.payload).unwrap();
                        Ok(Output { code: 0, text: String::new() })
                    } else {
                        Ok(Output { code: 0, text: format!("{}\n{}", self.release, self.code) })
                    }
                }
                "sha256sum" | "sha1sum" => Ok(Output { code: 0, text: format!("{}  datei\n", self.sum) }),
                _ => Err("fehlt".into()),
            }
        }
    }

    fn release_json(tag: &str, files: &[(&str, usize, &str)]) -> String {
        let assets: Vec<String> = files
            .iter()
            .map(|(n, size, digest)| {
                format!(
                    r#"{{"name":"{n}","size":{size},"updated_at":"2026-12-01T10:00:00Z","browser_download_url":"https://github.com/demo/app/releases/download/{tag}/{n}"{}}}"#,
                    if digest.is_empty() { String::new() } else { format!(r#","digest":"sha256:{digest}""#) }
                )
            })
            .collect();
        format!(r#"{{"tag_name":"{tag}","published_at":"2026-12-01T10:00:00Z","assets":[{}]}}"#, assets.join(","))
    }

    #[test]
    fn projekt_und_eingebettete_quelle() {
        for ok in ["https://github.com/localsend/localsend", "github.com/localsend/localsend/releases/tag/v1", "github:localsend/localsend", " localsend/localsend.git ", "https://github.com/localsend/localsend?tab=readme#x"] {
            assert_eq!(parse_project(ok).unwrap(), ("localsend".to_string(), "localsend".to_string()), "{ok}");
        }
        for bad in ["", "localsend", "https://gitlab.com/a/b", "a/b c", "-a/b", "a/..", "a/b;rm", "https://github.com/a"] {
            assert!(parse_project(bad).is_err(), "{bad}");
        }
        for bad in ["", "localsend", "a/b c", "-a/b", "a/..", "a/b;rm", "https://github.com/a", "ftp://x.org/a.AppImage", "http://example.org/a.AppImage"] {
            assert!(parse_source(bad).is_err(), "{bad}");
        }
        let s = parse_update_info("gh-releases-zsync|neovim|neovim|latest|nvim-linux-x86_64.appimage.zsync").unwrap().unwrap();
        assert_eq!((s.label().as_str(), s.channel.as_str(), s.pattern.as_str()), ("github:neovim/neovim", "", "nvim-linux-x86_64.appimage"));
        assert_eq!(s.api(), "https://api.github.com/repos/neovim/neovim/releases/latest");
        let s = parse_update_info("gh-releases-zsync|probonopd|AppImages|continuous|Subsurface-*x86_64.AppImage.zsync").unwrap().unwrap();
        assert_eq!(s.api(), "https://api.github.com/repos/probonopd/AppImages/releases/tags/continuous");
        assert_eq!(parse_update_info("gh-releases-zsync|a|b|latest-pre|x.AppImage.zsync").unwrap().unwrap().channel, "");
        assert_eq!(parse_update_info("  ").unwrap(), None);
        assert!(parse_update_info("zsync|http://example.org/x.zsync").unwrap_err().contains("über http"));
        assert!(parse_update_info("zsync|https://example.org/x.txt").unwrap_err().contains("nicht lesbar"));
        assert!(parse_update_info("gl-releases-zsync|a|b|latest").unwrap_err().contains("unvollständig"));
        assert!(parse_update_info("pling-v1-zsync|123|x.zsync").unwrap_err().contains("pling"));
        assert!(parse_update_info("gh-releases-zsync|a/../b|c|latest|x").is_err());
        assert!(parse_update_info("gh-releases-zsync|a|b|la test|x").is_err());
        assert!(parse_update_info("irgendwas|x").unwrap_err().contains("unbekannter Art"));
    }

    #[test]
    fn kopf_lesen() {
        let dir = Scratch::new("kopf");
        let f = dir.0.join("a.AppImage");
        fs::write(&f, fake_appimage("gh-releases-zsync|demo|app|latest|Demo-*x86_64.AppImage.zsync", 2)).unwrap();
        let h = read_header(&f).unwrap();
        assert_eq!((h.kind, h.update_info.as_str()), (2, "gh-releases-zsync|demo|app|latest|Demo-*x86_64.AppImage.zsync"));
        // Das Dateisystem beginnt hinter den Abschnittsköpfen
        let all = fs::read(&f).unwrap();
        assert_eq!(&all[h.payload as usize..], b"hsqs-und-so-weiter");
        fs::write(&f, fake_appimage("", 1)).unwrap();
        assert_eq!(read_header(&f).unwrap().kind, 1);
        fs::write(&f, fake_appimage("", 0)).unwrap();
        assert_eq!(read_header(&f).unwrap().kind, 9);
        fs::write(&f, b"#!/bin/sh\necho nein\n").unwrap();
        assert_eq!(read_header(&f).unwrap().kind, 0);
        fs::write(&f, b"\x7fELF").unwrap();
        assert_eq!(read_header(&f).unwrap().kind, 0);
        // Unsinn in den Köpfen: kein Absturz, keine Angabe
        let mut broken = fake_appimage("x", 2);
        broken[0x28..0x30].copy_from_slice(&u64::MAX.to_le_bytes());
        fs::write(&f, &broken).unwrap();
        assert_eq!(read_header(&f).unwrap().update_info, "");
        let mut broken = fake_appimage("x", 2);
        broken[0x3c..0x3e].copy_from_slice(&9999u16.to_le_bytes());
        fs::write(&f, &broken).unwrap();
        assert_eq!(read_header(&f).unwrap(), Header { kind: 2, ..Header::default() });
    }

    #[test]
    fn beschaedigte_koepfe_ohne_absturz() {
        let dir = Scratch::new("kaputt");
        let f = dir.0.join("a.AppImage");
        let gut = fake_appimage("gh-releases-zsync|demo|app|latest|Demo-*x86_64.AppImage.zsync", 2);
        // leer, winzig, nur der Anfang, mitten in den Abschnittsköpfen abgeschnitten
        for len in [0usize, 1, 3, 4, 16, 63, 64, 65, gut.len() - 80, gut.len() - 19] {
            fs::write(&f, &gut[..len]).unwrap();
            let h = read_header(&f).unwrap();
            assert!(h.update_info.is_empty() || len >= gut.len() - 19, "Länge {len}: {h:?}");
            assert_eq!(h.kind == 0, len < 64, "Länge {len}");
        }
        // 32 Bit und Big Endian: als ELF erkannt, aber ohne Einzelheiten
        for (at, value) in [(4usize, 1u8), (5, 2)] {
            let mut x = gut.clone();
            x[at] = value;
            fs::write(&f, &x).unwrap();
            assert_eq!(read_header(&f).unwrap(), Header { kind: 2, ..Header::default() });
        }
        // unsinnige Größen und Verweise: Abschnittsgröße, Zahl der Abschnitte, Verweis auf die Namen
        for (at, value) in [(0x3ausize, 0u16), (0x3a, 63), (0x3a, 65), (0x3c, 0), (0x3c, 257), (0x3e, 3), (0x3e, 0xffff)] {
            let mut x = gut.clone();
            x[at..at + 2].copy_from_slice(&value.to_le_bytes());
            fs::write(&f, &x).unwrap();
            assert_eq!(read_header(&f).unwrap(), Header { kind: 2, ..Header::default() }, "Stelle {at:#x} = {value}");
        }
        // Lage der Abschnittsköpfe: hinter dem Dateiende, am Rand des Zahlenbereichs (Überlauf beim Addieren)
        for shoff in [gut.len() as u64, 1 << 40, i64::MAX as u64, u64::MAX - 100, u64::MAX] {
            let mut x = gut.clone();
            x[0x28..0x30].copy_from_slice(&shoff.to_le_bytes());
            fs::write(&f, &x).unwrap();
            assert_eq!(read_header(&f).unwrap(), Header { kind: 2, ..Header::default() }, "shoff {shoff}");
        }
        // Namen und Update-Angabe hinter dem Dateiende oder mit Steuerzeichen: die Datei bleibt ein AppImage, nur ohne Angabe
        let shoff = u64::from_le_bytes(gut[0x28..0x30].try_into().unwrap()) as usize;
        for (section, field, value) in [(1usize, 0x18usize, u64::MAX), (1, 0x18, 1 << 50), (1, 0x20, u64::MAX), (2, 0x18, u64::MAX - 5), (2, 0x20, u64::MAX), (2, 0, 0xffff_ffff)] {
            let mut x = gut.clone();
            let at = shoff + section * 64 + field;
            let bytes = value.to_le_bytes();
            let n = if field == 0 { 4 } else { 8 };
            x[at..at + n].copy_from_slice(&bytes[..n]);
            fs::write(&f, &x).unwrap();
            let h = read_header(&f).unwrap();
            assert_eq!(h.kind, 2, "Abschnitt {section}, Feld {field:#x}");
            assert!(h.update_info.is_empty() || (section, field) == (2, 0x20), "Abschnitt {section}, Feld {field:#x}: {h:?}");
        }
        let mut x = gut.clone();
        let info_at = 64 + b"\0.shstrtab\0.upd_info\0".len();
        x[info_at + 3] = 0x1b;
        fs::write(&f, &x).unwrap();
        assert_eq!(read_header(&f).unwrap().update_info, "", "Steuerzeichen in der Update-Angabe");
        // jedes einzelne Byte verdreht: nie ein Absturz (im Test sind Überläufe beim Rechnen ein Absturz)
        for at in 0..gut.len() {
            for value in [0x00u8, 0x7f, 0x80, 0xff] {
                let mut x = gut.clone();
                x[at] = value;
                fs::write(&f, &x).unwrap();
                let h = read_header(&f).unwrap();
                assert!(h.payload <= x.len() as u64, "Byte {at} = {value:#x}: Das Dateisystem begänne hinter dem Dateiende");
            }
        }
    }

    #[test]
    fn metadaten_nur_in_vernuenftiger_menge() {
        // die Ausgabe von unsquashfs -lls lesen
        assert_eq!(listed(LISTING), Some((3, 123)));
        assert_eq!(listed("Parallel unsquashfs: Using 8 processors\n1 inodes (1 blocks) to write\n"), None, "keine einzige Zeile");
        assert_eq!(listed(""), None);
        assert_eq!(listed("-rw-r--r-- 0/0 12 2026-12-01 10:00 squashfs-root/a b.png\n"), Some((1, 12)), "Leerzeichen im Namen");
        assert_eq!(listed("crw-r--r-- root/root 1, 3 2026-12-01 10:00 squashfs-root/null.png\n-rw-r--r-- root/root 5 2026-12-01 10:00 squashfs-root/a.png\n"), None, "Gerätedatei");
        assert_eq!(listed("prw-r--r-- root/root 0 2026-12-01 10:00 squashfs-root/x.png\n"), None, "Pipe");
        assert_eq!(listed("-rw-r--r-- root/root viel 2026-12-01 10:00 squashfs-root/a.png\n"), None, "Größe ist keine Zahl");
        assert_eq!(listed("-rw-r--r-- root/root 18446744073709551615 2026-12-01 10:00 x/a.png\n-rw-r--r-- root/root 9 2026-12-01 10:00 x/b.png\n"), Some((2, u64::MAX)), "die Summe läuft nicht über");

        let dir = Scratch::new("menge");
        let paths = Paths::under(&dir.0);
        let file = dir.0.join("Bombe-x86_64.AppImage");
        fs::write(&file, fake_appimage("", 2)).unwrap();
        // ein einzelnes „Bild“ von 100 GiB, tausend kleine Bilder, eine Gerätedatei, eine unlesbare Liste:
        // jedes Mal wird nichts ausgepackt, und die Datei gilt als AppImage ohne lesbare Angaben
        let viele: String = (0..1000).map(|i| format!("-rw-r--r-- root/root 10 2026-12-01 10:00 squashfs-root/b{i}.png\n")).collect();
        for (was, listing) in [
            ("riesig", "-rw-r--r-- root/root 107374182400 2026-12-01 10:00 squashfs-root/a.png\n".to_string()),
            ("zu viele", viele),
            ("Gerät", "brw-r--r-- root/root 8, 0 2026-12-01 10:00 squashfs-root/sda.png\n".to_string()),
            ("unlesbar", "unsquashfs: etwas ging schief\n".to_string()),
        ] {
            let mut fake = Fake::new();
            fake.listing = listing;
            let seen = inspect(&mut fake, &paths, &file).unwrap();
            assert!(!seen.read && seen.icon.is_empty(), "{was}");
            assert_eq!(seen.name, "Bombe", "{was}: der Name kommt aus dem Dateinamen");
            assert_eq!(fake.calls.iter().filter(|c| c[0] == "unsquashfs").count(), 1, "{was}: nur aufgelistet, nicht ausgepackt");
            assert!(!paths.cache.join("appimage-lesen").exists() || fs::read_dir(paths.cache.join("appimage-lesen")).unwrap().next().is_none(), "{was}");
        }
        // an der Grenze: 64 MiB zusammen gehen noch
        let mut fake = Fake::new();
        fake.listing = format!("-rw-r--r-- root/root {} 2026-12-01 10:00 squashfs-root/demo.png\n-rw-r--r-- root/root 100 2026-12-01 10:00 squashfs-root/demo.desktop\n", MAX_META_BYTES - 100);
        assert!(inspect(&mut fake, &paths, &file).unwrap().read);
        // unsquashfs fehlt: keine Angaben, kein Fehler
        let mut none = RecordingRunner { missing: vec!["unsquashfs".into()], ..RecordingRunner::default() };
        assert!(!inspect(&mut none, &paths, &file).unwrap().read);
    }

    /// Was in ~/Applications liegt, mit Inhalt – zum Vergleich vor und nach einem gescheiterten Vorgang.
    fn bestand(paths: &Paths) -> Vec<(String, Vec<u8>)> {
        let mut all: Vec<(String, Vec<u8>)> = fs::read_dir(&paths.apps)
            .map(|d| d.flatten().map(|e| (e.file_name().to_string_lossy().into_owned(), fs::read(e.path()).unwrap_or_default())).collect())
            .unwrap_or_default();
        all.sort();
        all
    }

    #[test]
    fn gescheitertes_update_laesst_alles_wie_es_war() {
        let dir = Scratch::new("zurueck");
        let paths = Paths::under(&dir.0);
        let mut fake = Fake::new();
        // drei Fassungen über einen festen Kanal: Die Datei heißt jedes Mal gleich, die alte geht nach „….vorige“
        let datei = "Demo-x86_64.AppImage";
        let fassung = |n: u8| {
            let mut bytes = fake_appimage("", 2);
            bytes.push(n);
            bytes
        };
        let source = Source { channel: "continuous".into(), ..parse_source("demo/app").unwrap() };
        let hole = |fake: &mut Fake, n: u8| {
            fake.payload = fassung(n);
            fake.release = release_json("continuous", &[(datei, fake.payload.len(), "")]).replace("2026-12-01T10:00:00Z", &format!("2026-12-0{n}T10:00:00Z"));
        };
        hole(&mut fake, 1);
        let (e1, _) = install(&mut fake, &paths, &source, datei).unwrap();
        hole(&mut fake, 2);
        let (e2, _) = update(&mut fake, &paths, &e1.id, "").unwrap();
        assert_eq!((e2.path.as_str(), fs::read(&e2.path).unwrap(), fs::read(&e2.previous).unwrap()), (e1.path.as_str(), fassung(2), fassung(1)));
        let vorher = (bestand(&paths), fs::read_to_string(paths.entry_file(&e2.id)).unwrap());
        assert_eq!(vorher.0.iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>(), [datei, "Demo-x86_64.AppImage.vorige"]);

        // 1. Das Ablegen scheitert (die geladene Datei verschwindet vor dem Umbenennen): Die bisherige Datei liegt
        //    wieder an ihrem Ort, die aufgehobene vorige auch, nichts Halbes bleibt liegen.
        hole(&mut fake, 3);
        fake.vanish = Some(part_file(&paths));
        let err = update(&mut fake, &paths, &e2.id, "").unwrap_err();
        assert!(err.contains("lässt sich nicht nach"), "{err}");
        assert_eq!((bestand(&paths), fs::read_to_string(paths.entry_file(&e2.id)).unwrap()), vorher, "nach gescheitertem Ablegen");
        fake.vanish = None;

        // 2. Der Eintrag lässt sich nicht schreiben (an seiner Stelle steht ein Ordner): dasselbe
        let entry_file = paths.entry_file(&e2.id);
        let entry_text = fs::read_to_string(&entry_file).unwrap();
        let geparkt = dir.0.join("eintrag.sicher");
        fs::rename(&entry_file, &geparkt).unwrap();
        fs::create_dir(&entry_file).unwrap();
        fs::write(entry_file.join("blockiert"), "x").unwrap();
        // (ohne lesbaren Eintrag kennt update() die App nicht – deshalb direkt mit dem bekannten Eintrag)
        let release = fetch_release(&mut fake, &source).unwrap();
        let err = take_in(&mut fake, &paths, &source, &release, &release.assets[0], Some(&e2)).unwrap_err();
        assert!(err.contains("lässt sich nicht schreiben"), "{err}");
        fs::remove_dir_all(&entry_file).unwrap();
        fs::rename(&geparkt, &entry_file).unwrap();
        assert_eq!((bestand(&paths), fs::read_to_string(&entry_file).unwrap()), (vorher.0.clone(), entry_text), "nach gescheitertem Eintragen");

        // 3. Der Download bricht ab (curl 18), der Datenträger ist voll (23), die Verbindung stockt (28):
        //    verständliche Meldung, das angefangene Stück ist weg, alles andere unberührt
        for (code, satz) in [(18, "brach mitten in der Datei ab"), (23, "Datenträger voll"), (28, "stockte zu lange"), (6, "kein Netz"), (63, "größer als 4 GiB"), (99, "curl: (nachgestellt)")] {
            fake.curl_code = code;
            let err = update(&mut fake, &paths, &e2.id, "").unwrap_err();
            assert!(err.starts_with("Der Download ist gescheitert") && err.contains(satz), "curl {code}: {err}");
            assert!(!part_file(&paths).exists(), "curl {code}: das Stück bleibt liegen");
            assert_eq!(bestand(&paths), vorher.0, "curl {code}");
        }
        fake.curl_code = 0;
        // der Download übergibt die Grenze für stockende Verbindungen
        let dl = fake.calls.iter().rfind(|c| c[0] == "curl" && c.contains(&"-o".to_string())).unwrap();
        assert!(dl.windows(2).any(|w| w == ["--speed-limit", "1024"]) && dl.windows(2).any(|w| w == ["--speed-time", "60"]));

        // 4. leere Datei vom Server (Größe unbekannt): verworfen
        fake.payload = Vec::new();
        fake.release = release_json("continuous", &[(datei, 0, "")]).replace("2026-12-01T10:00:00Z", "2026-12-09T10:00:00Z");
        assert!(update(&mut fake, &paths, &e2.id, "").unwrap_err().contains("leer"));
        assert_eq!(bestand(&paths), vorher.0);

        // 5. Und danach klappt ein Update wie immer: Fassung 3 liegt da, Fassung 2 ist die vorige, Fassung 1 ist weg
        hole(&mut fake, 3);
        let (e3, _) = update(&mut fake, &paths, &e2.id, "").unwrap();
        assert_eq!((fs::read(&e3.path).unwrap(), fs::read(&e3.previous).unwrap()), (fassung(3), fassung(2)));
        assert_eq!(bestand(&paths).iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>(), [datei, "Demo-x86_64.AppImage.vorige"], "kein Rest, auch keine verborgene Datei");
    }

    #[test]
    fn gescheitertes_aufnehmen_laesst_nichts_liegen() {
        let dir = Scratch::new("aufnehmen");
        let paths = Paths::under(&dir.0);
        let downloads = dir.0.join("Downloads");
        fs::create_dir_all(&downloads).unwrap();
        let file = downloads.join("Demo-1.0-x86_64.AppImage");
        fs::write(&file, fake_appimage("", 2)).unwrap();
        let mut fake = Fake::new();
        // Der Eintrag lässt sich nicht schreiben: Die Kopie in ~/Applications verschwindet wieder, das Original bleibt
        let entry_file = paths.entry_file("demo-programm");
        fs::create_dir_all(entry_file.join("blockiert")).unwrap();
        let err = add_file(&mut fake, &paths, &file).unwrap_err();
        assert!(err.contains("lässt sich nicht schreiben"), "{err}");
        assert!(bestand(&paths).is_empty() && file.is_file(), "{:?}", bestand(&paths));
        fs::remove_dir_all(&entry_file).unwrap();
        // eine Datei, die schon in ~/Applications liegt, bleibt bei demselben Fehler liegen (sie gehört dem Benutzer)
        let eigen = paths.apps.join("Demo-1.0-x86_64.AppImage");
        fs::copy(&file, &eigen).unwrap();
        fs::create_dir_all(entry_file.join("blockiert")).unwrap();
        assert!(add_file(&mut fake, &paths, &eigen).is_err());
        assert!(eigen.is_file());
        fs::remove_dir_all(&entry_file).unwrap();
        // leere und winzige Dateien, Textdateien: klare Absage, nichts angelegt
        for (inhalt, satz) in [(&b""[..], "kein AppImage"), (b"\x7fEL", "kein AppImage"), (b"#!/bin/sh\n", "kein AppImage")] {
            let klein = downloads.join("klein.AppImage");
            fs::write(&klein, inhalt).unwrap();
            assert!(add_file(&mut fake, &paths, &klein).unwrap_err().contains(satz));
        }
        assert_eq!(bestand(&paths).len(), 1);
        // ~/Applications lässt sich nicht anlegen (dort liegt eine Datei): verständliche Meldung
        let voll = Paths { apps: dir.0.join("belegt"), ..Paths::under(&dir.0) };
        fs::write(&voll.apps, "keine Ordner").unwrap();
        assert!(add_file(&mut fake, &voll, &file).unwrap_err().contains("lässt sich nicht anlegen"));
    }

    #[test]
    fn namen_muster_und_auswahl() {
        assert_eq!(slug("Demo-Programm 2 (Beta)"), "demo-programm-2-beta");
        assert_eq!(slug("Größe"), "groesse");
        assert_eq!(slug("../../etc"), "etc");
        assert_eq!(name_from_file("LocalSend-1.18.2-linux-x86-64.AppImage"), "LocalSend");
        assert_eq!(name_from_file("nvim-linux-x86_64.appimage"), "nvim");
        assert_eq!(name_from_file("Bambu_Studio_linux_fedora-v02.04.AppImage"), "Bambu Studio");
        assert_eq!(pattern_for("LocalSend-1.18.2-linux-x86-64.AppImage"), "LocalSend-*-linux-x86-64.AppImage");
        assert_eq!(pattern_for("OrcaSlicer_Linux_AppImage_Ubuntu2404_V2.3.1.AppImage"), "OrcaSlicer_Linux_AppImage_Ubuntu*_V*.AppImage");
        assert_eq!(pattern_for("app-x64-20261201.AppImage"), "app-x64-*.AppImage");
        assert!(matches("LocalSend-*-linux-x86-64.AppImage", "localsend-1.19.0-linux-x86-64.appimage"));
        assert!(!matches("LocalSend-*-linux-x86-64.AppImage", "LocalSend-1.19.0-linux-arm-64.AppImage"));
        assert!(matches("*", "x") && matches("a*b*c", "aXbYc") && !matches("a*b", "ab c") && matches("", "") && !matches("", "a"));
        assert_eq!(safe_file_name("../Mein Programm (1).AppImage"), "_Mein_Programm__1_.AppImage");
        assert_eq!(safe_file_name("-x"), "x.AppImage");
        assert_eq!(exec_quote("/home/a b/$x\"y`z\\%.AppImage"), "\"/home/a b/\\\\$x\\\\\"y\\\\`z\\\\\\\\%%.AppImage\"");

        let src = Source { owner: "demo".into(), repo: "app".into(), ..Source::default() };
        assert!(foreign_arch("demo-arm-64.appimage") && foreign_arch("demo_armhf.appimage") && !foreign_arch("charm-1.0-x86_64.appimage") && !foreign_arch("alarm.appimage"));
        let json = release_json("v2", &[("Demo-2-x86_64.AppImage", 10, ""), ("Demo-2-aarch64.AppImage", 10, ""), ("Demo-2-x86_64.AppImage.zsync", 1, ""), ("Demo-2.tar.gz", 5, "")]);
        let r = parse_release(&json, &src).unwrap();
        assert_eq!(r.assets.iter().map(|a| a.name.as_str()).collect::<Vec<_>>(), ["Demo-2-x86_64.AppImage"]);
        assert_eq!(pick(&r, ""), Pick::One(&r.assets[0]));
        // ohne Architektur im Namen: gilt als x86-64; zwei Spielarten: wählen oder Muster
        let json = release_json("v2", &[("Demo-2.AppImage", 10, &"a".repeat(64)), ("Demo-2-lite.AppImage", 10, "zu-kurz")]);
        let r = parse_release(&json, &src).unwrap();
        assert_eq!(r.assets.len(), 2);
        assert_eq!((r.assets[0].digest.len(), r.assets[1].digest.len()), (0, 64));
        assert_eq!(pick(&r, ""), Pick::Many);
        assert_eq!(pick(&r, "Demo-*-lite.AppImage"), Pick::One(&r.assets[0]));
        assert_eq!(pick(&r, "Demo-*.AppImage"), Pick::Many);
        // Dateien, die nicht von diesem Projekt bei github.com kommen, zählen nicht
        let foreign = r#"{"tag_name":"v1","assets":[{"name":"x.AppImage","size":1,"browser_download_url":"https://evil.example/demo/app/releases/download/v1/x.AppImage"},{"name":"y.AppImage","size":1,"browser_download_url":"https://github.com/other/app/releases/download/v1/y.AppImage"}]}"#;
        assert_eq!(pick(&parse_release(foreign, &src).unwrap(), ""), Pick::None);
        assert_eq!(parse_release(r#"{"message":"Not Found"}"#, &src).unwrap_err(), "Not Found");
        assert!(parse_release("<html>", &src).is_err());
    }

    #[test]
    fn datei_aufnehmen_ersetzen_entfernen() {
        let dir = Scratch::new("datei");
        let paths = Paths::under(&dir.0);
        let download = dir.0.join("Downloads");
        fs::create_dir_all(&download).unwrap();
        let file = download.join("Demo App-1.2.3-x86_64.AppImage");
        fs::write(&file, fake_appimage("gh-releases-zsync|demo|app|latest|Demo-*x86_64.AppImage.zsync", 2)).unwrap();
        let mut fake = Fake::new();
        let seen = inspect(&mut fake, &paths, &file).unwrap();
        assert!(seen.read && !seen.replaces);
        assert_eq!((seen.name.as_str(), seen.id.as_str(), seen.version.as_str(), seen.comment.as_str()), ("Demo-Programm", "demo-programm", "1.2.3", "Zum Testen"));
        assert!(seen.icon.ends_with("demo.png"));
        // unsquashfs bekam die Stelle hinter dem ELF-Kopf und nur Muster der obersten Ebene – erst zum Auflisten,
        // dann zum Auspacken
        for (i, first) in [(0, "-lls"), (1, "-q")] {
            let call = &fake.calls[i];
            assert_eq!((call[0].as_str(), call[1].as_str()), ("unsquashfs", first));
            assert!(call.contains(&read_header(&file).unwrap().payload.to_string()) && call.ends_with(&args(&["*.desktop", ".DirIcon", "*.png", "*.svg"])));
        }

        let e = add_file(&mut fake, &paths, &file).unwrap();
        assert_eq!(e.path, paths.apps.join("Demo_App-1.2.3-x86_64.AppImage").to_string_lossy());
        assert!(file.exists(), "die Vorlage bleibt (kopiert, nicht verschoben)");
        assert_eq!(fs::metadata(&e.path).unwrap().permissions().mode() & 0o777, 0o755);
        assert_eq!(e.source.as_ref().unwrap().label(), "github:demo/app");
        assert!(e.embedded && e.release.is_empty());
        let text = fs::read_to_string(paths.entry_file("demo-programm")).unwrap();
        assert!(text.contains("\nName=Demo-Programm\n") && text.contains("\nX-MikOS-Source=github:demo/app\n") && text.contains("\nX-MikOS-Pattern=Demo-*x86_64.AppImage\n"));
        assert!(text.ends_with(&format!("Exec=\"{}\" %U\n", e.path)));
        assert_eq!(list(&paths), vec![e.clone()]);
        assert_eq!(fs::read(paths.icons.join("demo-programm.png")).unwrap(), b"PNG");

        // dieselbe App in neuerer Datei: ersetzt, die alte bleibt als vorige; die Quelle bleibt
        let newer = download.join("Demo App-1.3.0-x86_64.AppImage");
        fs::write(&newer, fake_appimage("", 2)).unwrap();
        assert!(inspect(&mut fake, &paths, &newer).unwrap().replaces);
        let e2 = add_file(&mut fake, &paths, &newer).unwrap();
        assert_eq!((e2.previous.as_str(), e2.source.is_some(), e2.embedded), (e.path.as_str(), true, true));
        assert_eq!(list(&paths).len(), 1);
        // zurück zur vorigen
        let back = restore(&mut fake, &paths, "demo-programm").unwrap();
        assert_eq!((back.path.as_str(), back.previous.as_str()), (e.path.as_str(), e2.path.as_str()));
        // Quelle von Hand setzen und wieder nehmen
        let other = Source { owner: "x".into(), repo: "y".into(), ..Source::default() };
        let set = set_source(&paths, "demo-programm", Some(other.clone())).unwrap();
        assert_eq!((set.source, set.embedded), (Some(other), false));
        assert_eq!(set_source(&paths, "demo-programm", None).unwrap().source, None);
        // entfernen: beide Dateien, Starter und Symbol sind weg – die Vorlage im Download-Ordner nicht
        assert_eq!(remove(&paths, "demo-programm").unwrap(), "Demo-Programm ist entfernt.");
        assert!(list(&paths).is_empty() && !Path::new(&e.path).exists() && !Path::new(&e2.path).exists() && file.exists());
        assert!(!paths.icons.join("demo-programm.png").exists());
        assert!(remove(&paths, "demo-programm").is_err() && remove(&paths, "../x").is_err());

        // liegt die Datei schon in ~/Applications: bleibt, wenn sie harmlos heißt – sonst eine Kopie mit sauberem Namen
        let plain = paths.apps.join("Schon-da.AppImage");
        let odd = paths.apps.join("Schon da\nX-Fremd=1.AppImage");
        fs::write(&plain, fake_appimage("", 2)).unwrap();
        fs::write(&odd, fake_appimage("", 2)).unwrap();
        fake.desktop = Some("[Desktop Entry]\nName=Schon da\n".into());
        assert_eq!(add_file(&mut fake, &paths, &plain).unwrap().path, plain.to_string_lossy());
        let kept = add_file(&mut fake, &paths, &odd).unwrap();
        assert_eq!(kept.path, paths.apps.join("Schon_da_X-Fremd_1.AppImage").to_string_lossy());
        assert!(!fs::read_to_string(paths.entry_file("schon-da")).unwrap().contains("\nX-Fremd"));
        remove(&paths, "schon-da").unwrap();
        fake.desktop = Fake::new().desktop;
        // kein AppImage
        let script = download.join("x.AppImage");
        fs::write(&script, b"#!/bin/sh\n").unwrap();
        assert!(add_file(&mut fake, &paths, &script).unwrap_err().contains("kein AppImage"));
        // nicht lesbar (anderes Dateisystem): Name aus dem Dateinamen
        fake.desktop = None;
        let seen = inspect(&mut fake, &paths, &file).unwrap();
        assert_eq!((seen.read, seen.name.as_str(), seen.id.as_str()), (false, "Demo App", "demo-app"));
    }

    #[test]
    fn fremde_starter_und_dateien_bleiben() {
        let dir = Scratch::new("fremd");
        let paths = Paths::under(&dir.0);
        fs::create_dir_all(&paths.entries).unwrap();
        fs::create_dir_all(&paths.apps).unwrap();
        let outside = dir.0.join("wichtig.AppImage");
        fs::write(&outside, b"x").unwrap();
        // ein Starter, der auf eine Datei außerhalb von ~/Applications zeigt
        fs::write(paths.entry_file("fremd"), format!("[Desktop Entry]\nName=Fremd\nX-MikOS-AppImage={}\nX-MikOS-Previous=/etc/passwd\n", outside.display())).unwrap();
        // Starter ohne unsere Zeile und mit krummer Kennung zählen nicht
        fs::write(paths.entries.join("mikos-appimage-ohne.desktop"), "[Desktop Entry]\nName=Ohne\n").unwrap();
        fs::write(paths.entries.join("mikos-appimage-Gross.desktop"), "[Desktop Entry]\nX-MikOS-AppImage=/x\n").unwrap();
        fs::write(paths.entries.join("firefox.desktop"), "[Desktop Entry]\nX-MikOS-AppImage=/x\n").unwrap();
        assert_eq!(list(&paths).iter().map(|e| e.id.as_str()).collect::<Vec<_>>(), ["fremd"]);
        assert!(remove(&paths, "fremd").unwrap().contains("bleibt"));
        assert!(outside.exists() && !paths.entry_file("fremd").exists());
    }

    /// CODE-007: Lässt sich beim Entfernen eine Datei nicht löschen, wird das gemeldet – und der Eintrag
    /// bleibt, damit man es noch einmal versuchen kann. (Als „Datei“, die sich nicht löschen lässt, dient
    /// ein gefüllter Ordner: Das scheitert auch für root.)
    #[test]
    fn fehler_beim_entfernen_werden_gemeldet() {
        let dir = Scratch::new("entfernen");
        let paths = Paths::under(&dir.0);
        fs::create_dir_all(&paths.entries).unwrap();
        fs::create_dir_all(&paths.apps).unwrap();
        fs::create_dir_all(&paths.icons).unwrap();
        let app = paths.apps.join("Demo.AppImage");
        let old = paths.apps.join("Demo.AppImage.vorige");
        let starter = |previous: &Path| {
            fs::write(paths.entry_file("demo"), format!("[Desktop Entry]\nName=Demo\nX-MikOS-AppImage={}\nX-MikOS-Previous={}\n", app.display(), previous.display())).unwrap();
        };
        let stuck = |p: &Path| {
            fs::create_dir_all(p).unwrap();
            fs::write(p.join("inhalt"), b"x").unwrap();
        };

        // die vorige Fassung lässt sich nicht löschen: Fehler mit Pfad und Grund; App und Eintrag unberührt
        fs::write(&app, b"x").unwrap();
        stuck(&old);
        starter(&old);
        let e = remove(&paths, "demo").unwrap_err();
        assert!(e.contains(&old.display().to_string()) && e.contains("lässt sich nicht löschen"), "{e}");
        assert!(app.is_file() && paths.entry_file("demo").is_file(), "nach dem Fehler ist nichts weiter gelöscht");
        fs::remove_dir_all(&old).unwrap();

        // die App selbst lässt sich nicht löschen: Fehler; der Eintrag bleibt für den nächsten Versuch
        fs::remove_file(&app).unwrap();
        stuck(&app);
        fs::write(&old, b"alt").unwrap();
        starter(&old);
        let e = remove(&paths, "demo").unwrap_err();
        assert!(e.contains(&app.display().to_string()) && e.contains("lässt sich nicht löschen") && !e.contains("außerhalb"), "{e}");
        assert!(paths.entry_file("demo").is_file() && list(&paths).len() == 1, "der Eintrag bleibt");
        fs::remove_dir_all(&app).unwrap();

        // ein Symbol, das sich nicht löschen lässt, hält das Entfernen nicht auf – steht aber in der Meldung
        fs::write(&app, b"x").unwrap();
        starter(Path::new(""));
        stuck(&paths.icons.join("demo.png"));
        let done = remove(&paths, "demo").unwrap();
        assert!(done.starts_with("Demo ist entfernt.") && done.contains("demo.png") && done.contains("ließ sich nicht löschen"), "{done}");
        assert!(!app.exists() && !paths.entry_file("demo").exists());

        // was schon fehlt, ist kein Fehler
        fs::remove_dir_all(paths.icons.join("demo.png")).unwrap();
        starter(&old);
        assert_eq!(remove(&paths, "demo").unwrap(), "Demo ist entfernt.");
    }

    /// CODE-006: Es läuft höchstens ein Download zur Zeit – auch über zwei Fenster von MikOS Cockpit hinweg.
    /// Ein zweiter rührt das Stück des ersten nicht an und meldet, warum er nicht anläuft.
    #[test]
    fn nur_ein_download_zur_zeit() {
        let dir = Scratch::new("sperre");
        let paths = Paths::under(&dir.0);
        let mut fake = Fake::new();
        fake.payload = fake_appimage("", 2);
        fake.sum = "b".repeat(64);
        fake.release = release_json("v1.0", &[("Demo-1.0-x86_64.AppImage", fake.payload.len(), &"b".repeat(64))]);
        let found = lookup(&mut fake, "https://github.com/demo/app").unwrap();

        // ein anderer Download läuft (hält die Sperre) und hat schon ein Stück geladen
        let running = download_lock(&paths).unwrap();
        fs::create_dir_all(&paths.apps).unwrap();
        fs::write(part_file(&paths), b"das Stueck des anderen").unwrap();
        let calls = fake.calls.len();
        let e = install(&mut fake, &paths, &found.source, &found.chosen).unwrap_err();
        assert!(e.contains("läuft schon ein Download"), "{e}");
        assert_eq!(fs::read(part_file(&paths)).unwrap(), b"das Stueck des anderen", "das Stück des laufenden Downloads bleibt unberührt");
        assert!(!fake.calls[calls..].iter().any(|c| c[0] == "curl" && c.contains(&"-o".to_string())), "es wurde nichts geladen");
        assert!(list(&paths).is_empty());
        // gleichzeitig aus einem zweiten Faden: dasselbe
        std::thread::scope(|s| {
            let blocked = s.spawn(|| download_lock(&paths).is_err()).join().unwrap();
            assert!(blocked, "auch ein zweiter Faden bekommt die Sperre nicht");
        });

        // der andere ist fertig (oder abgestürzt – die Sperre endet mit dem Prozess): jetzt geht es
        drop(running);
        let (e, _) = install(&mut fake, &paths, &found.source, &found.chosen).unwrap();
        assert!(Path::new(&e.path).is_file() && !part_file(&paths).exists());
        // und nach dem Download ist die Sperre wieder frei
        assert!(download_lock(&paths).is_ok());
        // ein abgebrochener Download gibt sie auch frei
        fake.curl_code = 18;
        assert!(update(&mut fake, &paths, "demo-programm", "").is_err());
        assert!(download_lock(&paths).is_ok() && !part_file(&paths).exists());
    }

    /// CODE-005: Jedes Ansehen packt in einen eigenen Ordner aus. Zwei gleichzeitige Prüfungen stören sich
    /// nicht, und das Symbol einer früheren bleibt liegen, bis es nicht mehr gebraucht wird.
    #[test]
    fn jedes_ansehen_hat_seinen_eigenen_ordner() {
        let dir = Scratch::new("ordner");
        let paths = Paths::under(&dir.0);
        let a = dir.0.join("Eins-1.0-x86_64.AppImage");
        let b = dir.0.join("Zwei-1.0-x86_64.AppImage");
        fs::write(&a, fake_appimage("", 2)).unwrap();
        fs::write(&b, fake_appimage("", 2)).unwrap();

        // nacheinander: das Symbol der ersten Prüfung ist nach der zweiten noch da
        let first = inspect(&mut Fake::new(), &paths, &a).unwrap();
        let second = inspect(&mut Fake::new(), &paths, &b).unwrap();
        assert!(!first.icon.is_empty() && Path::new(&first.icon).is_file(), "Symbol der ersten Prüfung: {}", first.icon);
        assert!(Path::new(&second.icon).is_file());
        assert_ne!(Path::new(&first.icon).parent(), Path::new(&second.icon).parent(), "jede Prüfung hat ihren Ordner");

        // gleichzeitig, mehrfach: jede Prüfung liest ihr eigenes Ergebnis
        std::thread::scope(|s| {
            let jobs: Vec<_> = (0..8).map(|i| { let (paths, file) = (&paths, if i % 2 == 0 { &a } else { &b }); s.spawn(move || inspect(&mut Fake::new(), paths, file)) }).collect();
            for j in jobs {
                let seen = j.join().unwrap().unwrap();
                assert!(seen.read && Path::new(&seen.icon).is_file(), "gleichzeitig: {seen:?}");
            }
        });

        // aufgeräumt wird trotzdem. Frische Ordner bleiben alle (die zehn von eben) …
        let count = || fs::read_dir(&paths.cache).unwrap().flatten().filter(|e| e.file_name().to_string_lossy().starts_with("appimage-lesen-")).count();
        assert_eq!(count(), 10, "junge Ordner bleiben, auch wenn es viele sind");
        // … ältere bis auf die neuesten nicht; Ordner beendeter Prozesse und der frühere gemeinsame Ordner gar nicht
        let long_ago = SystemTime::now() - std::time::Duration::from_secs(KEEP_WORK_SECONDS + 60);
        for entry in fs::read_dir(&paths.cache).unwrap().flatten() {
            fs::File::open(entry.path()).unwrap().set_modified(long_ago).unwrap();
        }
        let dead = paths.cache.join("appimage-lesen-999999999-1");
        fs::create_dir_all(&dead).unwrap();
        fs::write(dead.join("rest.png"), b"x").unwrap();
        let old_layout = paths.cache.join("appimage-lesen");
        fs::create_dir_all(&old_layout).unwrap();
        let last = inspect(&mut Fake::new(), &paths, &a).unwrap();
        assert!(!dead.exists() && !old_layout.exists(), "Ordner beendeter Prozesse und der frühere gemeinsame Ordner sind weg");
        assert_eq!(count(), KEEP_WORK_DIRS, "von den alten bleiben nur die neuesten");
        assert!(Path::new(&last.icon).is_file());
    }

    #[test]
    fn aus_github_holen_und_aktualisieren() {
        let dir = Scratch::new("github");
        let paths = Paths::under(&dir.0);
        let mut fake = Fake::new();
        fake.payload = fake_appimage("", 2);
        fake.sum = "b".repeat(64);
        let size = fake.payload.len();
        fake.release = release_json("v1.0", &[("Demo-1.0-x86_64.AppImage", size, &"b".repeat(64)), ("Demo-1.0-aarch64.AppImage", size, "")]);
        let found = lookup(&mut fake, "https://github.com/demo/app").unwrap();
        assert_eq!((found.tag.as_str(), found.chosen.as_str(), found.assets.len()), ("v1.0", "Demo-1.0-x86_64.AppImage", 1));
        let (e, checked) = install(&mut fake, &paths, &found.source, &found.chosen).unwrap();
        assert!(checked.contains("SHA-256"));
        assert_eq!((e.id.as_str(), e.release.as_str(), e.release_tag.as_str()), ("demo-programm", "v1.0", "v1.0"));
        assert_eq!(e.source.as_ref().unwrap().pattern, "Demo-*-x86_64.AppImage");
        assert!(Path::new(&e.path).is_file() && !part_file(&paths).exists());
        // der Download ging nur über https und ohne Umweg über andere Protokolle
        let dl = fake.calls.iter().find(|c| c[0] == "curl" && c.contains(&"-o".to_string())).unwrap();
        assert!(dl.windows(2).any(|w| w == ["--proto", "=https"]) && dl.windows(2).any(|w| w == ["--proto-redir", "=https"]));
        // CODE-008: und folgt nur wenigen Weiterleitungen – beim Download wie bei jeder Abfrage
        assert!(dl.windows(2).any(|w| w == ["--max-redirs", "5"]), "{dl:?}");
        assert!(fake.calls.iter().filter(|c| c[0] == "curl").all(|c| c.windows(2).any(|w| w == ["--max-redirs", "5"]) && c.windows(2).any(|w| w == ["--proto-redir", "=https"])), "jeder Aufruf von curl");
        assert_eq!(dl.last().unwrap(), "https://github.com/demo/app/releases/download/v1.0/Demo-1.0-x86_64.AppImage");

        // Stand abfragen: nichts Neues; innerhalb von sechs Stunden keine zweite Abfrage
        let state = check(&mut fake, &paths, false);
        assert!(!rows(&paths, &state)[0].update);
        let before = fake.calls.len();
        check(&mut fake, &paths, false);
        assert_eq!(fake.calls.len(), before);
        assert!(fresh(&state, state.checked + CHECK_INTERVAL - 1) && !fresh(&state, state.checked + CHECK_INTERVAL) && !fresh(&State::default(), 5));
        assert!(update(&mut fake, &paths, "demo-programm", "").unwrap_err().contains("schon auf dem Stand"));

        // neues Release
        fake.release = release_json("v1.1", &[("Demo-1.1-x86_64.AppImage", size, &"b".repeat(64))]);
        let state = check(&mut fake, &paths, true);
        let row = &rows(&paths, &state)[0];
        assert!(row.update && row.available == "v1.1");
        assert!(text(&rows(&paths, &state)).contains("Demo-Programm [demo-programm] – Quelle github:demo/app, Stand v1.0, Update: v1.1"));
        let (e2, _) = update(&mut fake, &paths, "demo-programm", "").unwrap();
        assert_eq!((e2.release_tag.as_str(), e2.previous.as_str(), e2.previous_tag.as_str()), ("v1.1", e.path.as_str(), "v1.0"));
        assert!(Path::new(&e2.path).is_file() && Path::new(&e.path).is_file());
        assert!(!rows(&paths, &read_state(&paths))[0].update, "nach dem Update ist der gemerkte Stand verworfen");
        // noch ein Release: die vorvorige Datei verschwindet
        fake.release = release_json("v1.2", &[("Demo-1.2-x86_64.AppImage", size, &"b".repeat(64))]);
        let (e3, _) = update(&mut fake, &paths, "demo-programm", "").unwrap();
        assert!(!Path::new(&e.path).exists() && Path::new(&e2.path).is_file() && e3.previous == e2.path);
        // gleiches Release, gleicher Dateiname, neu hochgeladen (fester Kanal): alte Datei beiseite
        let fixed = Source { channel: "continuous".into(), ..e3.source.clone().unwrap() };
        set_source(&paths, "demo-programm", Some(fixed)).unwrap();
        fake.release = release_json("continuous", &[("Demo-1.2-x86_64.AppImage", size, "")]);
        let (e4, checked) = update(&mut fake, &paths, "demo-programm", "").unwrap();
        assert!(checked.contains("keine Prüfsumme"));
        assert_eq!(e4.path, e3.path);
        assert!(e4.previous.ends_with("Demo-1.2-x86_64.AppImage.vorige") && Path::new(&e4.previous).is_file());
        assert_eq!(e4.release, "continuous@2026-12-01T10:00:00Z");

        // falsche Prüfsumme, falsche Größe, kein AppImage: verworfen, nichts bleibt liegen, der Eintrag bleibt
        set_source(&paths, "demo-programm", Some(Source { channel: String::new(), ..e4.source.clone().unwrap() })).unwrap();
        fake.release = release_json("continuous", &[("Demo-1.3-x86_64.AppImage", size, &"c".repeat(64))]);
        assert!(update(&mut fake, &paths, "demo-programm", "").unwrap_err().contains("Prüfsumme"));
        fake.release = release_json("continuous", &[("Demo-1.3-x86_64.AppImage", size + 1, "")]);
        assert!(update(&mut fake, &paths, "demo-programm", "").unwrap_err().contains("Byte"));
        fake.payload = b"<html>Fehler</html>".to_vec();
        fake.release = release_json("continuous", &[("Demo-1.3-x86_64.AppImage", fake.payload.len(), "")]);
        assert!(update(&mut fake, &paths, "demo-programm", "").unwrap_err().contains("kein AppImage"));
        assert!(!part_file(&paths).exists());
        assert_eq!(find(&paths, "demo-programm").unwrap().path, e4.path);

        // GitHub antwortet nicht wie erhofft
        fake.code = "403";
        fake.release = r#"{"message":"API rate limit exceeded for 203.0.113.7."}"#.into();
        assert!(lookup(&mut fake, "demo/app").unwrap_err().contains("60 je Stunde"));
        fake.release = r#"{"message":"Repository access blocked"}"#.into();
        assert_eq!(lookup(&mut fake, "demo/app").unwrap_err(), "GitHub lehnt die Abfrage ab: Repository access blocked");
        fake.code = "404";
        assert!(lookup(&mut fake, "demo/app").unwrap_err().contains("kein veröffentlichtes Release"));
        let state = check(&mut fake, &paths, true);
        assert!(!rows(&paths, &state)[0].update && rows(&paths, &state)[0].error.contains("gibt es nicht"));
        let mut none = RecordingRunner { missing: vec!["curl".into()], ..RecordingRunner::default() };
        assert!(lookup(&mut none, "demo/app").unwrap_err().contains("curl fehlt"));
    }

    #[test]
    fn stand_an_der_pruefsumme_erkennen() {
        let dir = Scratch::new("summe");
        let paths = Paths::under(&dir.0);
        let file = dir.0.join("Demo-1.0-x86_64.AppImage");
        fs::write(&file, fake_appimage("gh-releases-zsync|demo|app|latest|Demo-*x86_64.AppImage.zsync", 2)).unwrap();
        let mut fake = Fake::new();
        let e = add_file(&mut fake, &paths, &file).unwrap();
        assert!(e.release.is_empty());
        fake.sum = "d".repeat(64);
        fake.release = release_json("v1.0", &[("Demo-1.0-x86_64.AppImage", e.size as usize, &"d".repeat(64))]);
        let state = check(&mut fake, &paths, false);
        let row = &rows(&paths, &state)[0];
        assert_eq!((row.update, row.entry.release_tag.as_str()), (false, "v1.0"));
        // andere Datei als im Release: Update wird angeboten
        set_source(&paths, "demo-programm", e.source.clone().map(|s| Source { pattern: String::new(), ..s })).unwrap();
        fake.sum = "e".repeat(64);
        let state = check(&mut fake, &paths, true);
        assert!(rows(&paths, &state)[0].update);
    }

    // --- Quellen, zweite Stufe (0.31): GitLab, Codeberg/Gitea, feste Adressen ----------------------

    #[test]
    fn quellen_einlesen_und_benennen() {
        let cases = [
            ("https://gitlab.com/inkscape/inkscape", "gitlab:gitlab.com/inkscape/inkscape", "https://gitlab.com/api/v4/projects/inkscape%2Finkscape/releases/permalink/latest"),
            ("https://gitlab.com/gruppe/unter/projekt/-/releases", "gitlab:gitlab.com/gruppe/unter/projekt", "https://gitlab.com/api/v4/projects/gruppe%2Funter%2Fprojekt/releases/permalink/latest"),
            ("gitlab:invent.kde.org/office/kmymoney", "gitlab:invent.kde.org/office/kmymoney", "https://invent.kde.org/api/v4/projects/office%2Fkmymoney/releases/permalink/latest"),
            ("gitlab:gruppe/projekt", "gitlab:gitlab.com/gruppe/projekt", "https://gitlab.com/api/v4/projects/gruppe%2Fprojekt/releases/permalink/latest"),
            ("https://codeberg.org/besitzer/projekt/releases/tag/v1", "gitea:codeberg.org/besitzer/projekt", "https://codeberg.org/api/v1/repos/besitzer/projekt/releases/latest"),
            ("codeberg.org/besitzer/projekt.git", "gitea:codeberg.org/besitzer/projekt", "https://codeberg.org/api/v1/repos/besitzer/projekt/releases/latest"),
            ("gitea:git.example.org/a/b", "gitea:git.example.org/a/b", "https://git.example.org/api/v1/repos/a/b/releases/latest"),
            ("forgejo:Git.Example.org/a/b", "gitea:git.example.org/a/b", "https://git.example.org/api/v1/repos/a/b/releases/latest"),
            ("https://example.org/dl/App-latest-x86_64.AppImage.zsync", "zsync:https://example.org/dl/App-latest-x86_64.AppImage.zsync", "https://example.org/dl/App-latest-x86_64.AppImage.zsync"),
            ("https://example.org/dl/App-x86_64.AppImage?x=1", "url:https://example.org/dl/App-x86_64.AppImage?x=1", "https://example.org/dl/App-x86_64.AppImage?x=1"),
            ("https://www.github.com/a/b", "github:a/b", "https://api.github.com/repos/a/b/releases/latest"),
        ];
        for (input, label, api) in cases {
            let s = parse_source(input).unwrap_or_else(|e| panic!("{input}: {e}"));
            assert_eq!((s.label().as_str(), s.api().as_str()), (label, api), "{input}");
            // die eigene Schreibweise liest sich wieder genauso ein
            assert_eq!(parse_source(&s.label()).unwrap(), s, "{input}");
        }
        let with_tag = Source { channel: "nightly".into(), ..parse_source("gitlab:a/b").unwrap() };
        assert_eq!(with_tag.api(), "https://gitlab.com/api/v4/projects/a%2Fb/releases/nightly");
        let with_tag = Source { channel: "nightly".into(), ..parse_source("codeberg:a/b").unwrap() };
        assert_eq!(with_tag.api(), "https://codeberg.org/api/v1/repos/a/b/releases/tags/nightly");
        for bad in [
            "https://git.example.org/a/b",          // unbekannter Server ohne Art
            "gitea:a/b",                            // Server fehlt
            "gitlab:gitlab.com/nur-eins",
            "gitlab:gitlab.com/a/../b",
            "gitea:10.0.0.1/a/b",                   // keine Adresse aus Ziffern
            "gitea:host:8080/a/b",
            "zsync:https://example.org/x.AppImage", // keine .zsync-Datei
            "zsync:http://example.org/x.zsync",
            "url:https://user@example.org/x.AppImage",
            "url:https://example.org",
            "url:https://example.org/a b.AppImage",
            "url:https://example.org/a\"b.AppImage",
            "url:file:///etc/passwd",
        ] {
            assert!(parse_source(bad).is_err(), "{bad}");
        }
        assert!(parse_source("https://git.example.org/a/b").unwrap_err().contains("gitea:git.example.org/besitzer/projekt"));
        assert_eq!(parse_source("gitlab:invent.kde.org/office/kmymoney").unwrap().page(), "https://invent.kde.org/office/kmymoney");
        assert_eq!(parse_source("https://example.org/dl/App.AppImage").unwrap().page(), "https://example.org/dl/");
        assert_eq!(parse_source("https://example.org/dl/Mein_Programm-latest-x86_64.AppImage.zsync").unwrap().short(), "Mein Programm");
        // eingebettete Angaben der anderen Dienste
        let s = parse_update_info("gl-releases-zsync|gruppe|projekt|latest|App-*x86_64.AppImage.zsync").unwrap().unwrap();
        assert_eq!((s.label().as_str(), s.pattern.as_str()), ("gitlab:gitlab.com/gruppe/projekt", "App-*x86_64.AppImage"));
        let s = parse_update_info("cb-releases-zsync|a|b|continuous|x-*.AppImage.zsync").unwrap().unwrap();
        assert_eq!((s.label().as_str(), s.channel.as_str()), ("gitea:codeberg.org/a/b", "continuous"));
        let s = parse_update_info("forgejo-releases-zsync|https://git.example.org/|a|b|latest|x.AppImage.zsync").unwrap().unwrap();
        assert_eq!(s.label(), "gitea:git.example.org/a/b");
        let s = parse_update_info("zsync|https://example.org/dl/App-latest-x86_64.AppImage.zsync").unwrap().unwrap();
        assert_eq!(s.label(), "zsync:https://example.org/dl/App-latest-x86_64.AppImage.zsync");
        // für die Oberfläche kommen Bezeichnung und Dienst mit
        let json = serde_json::to_string(&s).unwrap();
        assert!(json.contains(r#""label":"zsync:https://example.org/dl/App-latest-x86_64.AppImage.zsync""#) && json.contains(r#""service":"example.org""#), "{json}");
    }

    #[test]
    fn antworten_von_gitlab_und_gitea() {
        let gl = parse_source("gitlab:gitlab.com/gruppe/projekt").unwrap();
        let json = r#"{"name":"1.2","tag_name":"v1.2","released_at":"2026-12-01T10:00:00.000Z","assets":{"count":6,"sources":[{"format":"zip","url":"https://gitlab.com/gruppe/projekt/-/archive/v1.2/projekt-v1.2.zip"}],"links":[
            {"id":1,"name":"Linux (AppImage)","url":"https://gitlab.com/api/v4/projects/7/packages/generic/app/1.2/App-1.2-x86_64.AppImage","direct_asset_url":"https://gitlab.com/gruppe/projekt/-/releases/v1.2/downloads/App-1.2-x86_64.AppImage","link_type":"package"},
            {"id":2,"name":"App-1.2-aarch64.AppImage","url":"https://gitlab.com/gruppe/projekt/-/jobs/1/artifacts/raw/App-1.2-aarch64.AppImage","link_type":"other"},
            {"id":3,"name":"Fremd.AppImage","url":"https://downloads.example.org/Fremd-x86_64.AppImage","direct_asset_url":"https://downloads.example.org/Fremd-x86_64.AppImage","link_type":"other"},
            {"id":4,"name":"Windows","url":"https://gitlab.com/gruppe/projekt/-/jobs/1/artifacts/raw/App.exe","link_type":"other"},
            {"id":5,"name":"Unsicher.AppImage","url":"http://gitlab.com/gruppe/projekt/Unsicher-x86_64.AppImage","link_type":"other"}]}}"#;
        let r = parse_release(json, &gl).unwrap();
        assert_eq!((r.tag.as_str(), r.published.as_str(), r.assets.len()), ("v1.2", "2026-12-01T10:00:00.000Z", 1));
        // der feste Verweis des Releases, Name aus der Adresse, ohne Größe und Prüfsumme
        assert_eq!(r.assets[0], Asset { name: "App-1.2-x86_64.AppImage".into(), url: "https://gitlab.com/gruppe/projekt/-/releases/v1.2/downloads/App-1.2-x86_64.AppImage".into(), ..Asset::default() });
        assert_eq!(parse_release(r#"{"message":"404 Project Not Found"}"#, &gl).unwrap_err(), "404 Project Not Found");
        assert!(parse_release("<html>", &gl).unwrap_err().contains("GitLab (gitlab.com) hat etwas Unerwartetes"));
        assert!(parse_release(r#"{"tag_name":"v1","assets":{"links":[]}}"#, &gl).unwrap().assets.is_empty());

        let cb = parse_source("https://codeberg.org/besitzer/projekt").unwrap();
        let json = r#"{"tag_name":"v2.0","published_at":"2026-11-30T08:00:00Z","assets":[
            {"name":"Projekt-2.0-x86_64.AppImage","size":1234,"created_at":"2026-11-30T08:01:00Z","browser_download_url":"https://codeberg.org/besitzer/projekt/releases/download/v2.0/Projekt-2.0-x86_64.AppImage","digest":"sha256:0000000000000000000000000000000000000000000000000000000000000000"},
            {"name":"Projekt-2.0-x86_64.AppImage.zsync","size":10,"browser_download_url":"https://codeberg.org/besitzer/projekt/releases/download/v2.0/Projekt-2.0-x86_64.AppImage.zsync"},
            {"name":"Fremd-x86_64.AppImage","size":5,"browser_download_url":"https://evil.example/Fremd-x86_64.AppImage"}]}"#;
        let r = parse_release(json, &cb).unwrap();
        assert_eq!(r.assets.len(), 1);
        // eine Prüfsumme gilt nur von GitHub als Angabe des Dienstes
        assert_eq!((r.assets[0].name.as_str(), r.assets[0].size, r.assets[0].digest.as_str(), r.assets[0].updated.as_str()), ("Projekt-2.0-x86_64.AppImage", 1234, "", "2026-11-30T08:01:00Z"));
    }

    #[test]
    fn zsync_datei_und_kopfzeilen() {
        let z = parse_source("https://example.org/dl/App-latest-x86_64.AppImage.zsync").unwrap();
        let head = "zsync: 0.6.2\nFilename: App-1.4-x86_64.AppImage\nMTime: Tue, 01 Dec 2026 10:00:00 +0000\nBlocksize: 2048\nLength: 4096\nHash-Lengths: 2,2,5\nURL: App-1.4-x86_64.AppImage\nSHA-1: 0123456789ABCDEF0123456789abcdef01234567\n\n\u{1}\u{2}binär";
        let r = parse_zsync(head, &z).unwrap();
        assert_eq!(r.tag, "Tue, 01 Dec 2026 10:00:00 +0000");
        assert_eq!(
            r.assets,
            [Asset { name: "App-1.4-x86_64.AppImage".into(), url: "https://example.org/dl/App-1.4-x86_64.AppImage".into(), size: 4096, digest: "0123456789abcdef0123456789abcdef01234567".into(), updated: "0123456789abcdef0123456789abcdef01234567".into() }]
        );
        // der Stand ist die Prüfsumme
        assert_eq!(marker(&z, &r, &r.assets[0]), "0123456789abcdef0123456789abcdef01234567");
        let url_of = |line: &str| parse_zsync(&head.replace("URL: App-1.4-x86_64.AppImage", line), &z).map(|r| r.assets[0].url.clone());
        assert_eq!(url_of("URL: /anders/App-1.4-x86_64.AppImage").unwrap(), "https://example.org/anders/App-1.4-x86_64.AppImage");
        assert_eq!(url_of("URL: https://cdn.example.net/App-1.4-x86_64.AppImage").unwrap(), "https://cdn.example.net/App-1.4-x86_64.AppImage");
        assert!(url_of("URL: http://example.org/App-1.4-x86_64.AppImage").unwrap_err().contains("nur https"));
        assert!(url_of("URL: ftp://example.org/x").is_err());
        assert!(parse_zsync(&head.replace("SHA-1: 0123", "SHA-1: xyz3"), &z).unwrap_err().contains("Prüfsumme"));
        assert!(parse_zsync(&head.replace("Length: 4096", "Length: 0"), &z).unwrap_err().contains("Länge"));
        assert!(parse_zsync(&head.replace("Filename: App-1.4-x86_64.AppImage", "Filename: setup.exe"), &z).unwrap_err().contains("nicht zu einem AppImage"));
        assert!(parse_zsync("<html>Not Found</html>", &z).unwrap_err().contains("keine .zsync-Datei"));
        // ohne MTime: der Anfang der Prüfsumme als Anzeige
        assert_eq!(parse_zsync(&head.replace("MTime: Tue, 01 Dec 2026 10:00:00 +0000\n", ""), &z).unwrap().tag, "Stand 01234567");

        let u = parse_source("https://example.org/dl/App-x86_64.AppImage").unwrap();
        let head = "HTTP/2 302 \r\nlocation: https://cdn.example.net/x\r\netag: \"alt\"\r\n\r\nHTTP/2 200 \r\ncontent-type: application/octet-stream\r\nContent-Length: 4096\r\nLast-Modified: Tue, 01 Dec 2026 10:00:00 GMT\r\nETag: W/\"abc-123\"\r\n\r\n";
        let r = parse_file_head(head, &u).unwrap();
        assert_eq!((r.tag.as_str(), r.assets[0].name.as_str(), r.assets[0].size, r.assets[0].updated.as_str(), r.assets[0].digest.as_str()), ("Tue, 01 Dec 2026 10:00:00 GMT", "App-x86_64.AppImage", 4096, "abc-123", ""));
        let r = parse_file_head("HTTP/1.1 200 OK\nLast-Modified: gestern\nContent-Length: 7\n\n", &u).unwrap();
        assert_eq!(r.assets[0].updated, "gestern/7");
        // ohne Angaben: kein Stand – dann wird nie ein Update gemeldet
        let r = parse_file_head("HTTP/1.1 200 OK\n\n", &u).unwrap();
        assert_eq!((r.tag.as_str(), r.assets[0].updated.as_str()), ("ohne Angabe", ""));
    }

    #[test]
    fn aus_zsync_adresse_holen_und_aktualisieren() {
        let dir = Scratch::new("zsync");
        let paths = Paths::under(&dir.0);
        let mut fake = Fake::new();
        let head = |version: &str, sha: &str, len: usize| format!("zsync: 0.6.2\nFilename: Demo-{version}-x86_64.AppImage\nMTime: Stand {version}\nLength: {len}\nURL: Demo-{version}-x86_64.AppImage\nSHA-1: {sha}\n\nbin");
        fake.payload = fake_appimage("zsync|https://example.org/dl/Demo-latest-x86_64.AppImage.zsync", 2);
        fake.release = head("1.0", &"a".repeat(40), fake.payload.len());
        fake.sum = "a".repeat(40);
        let found = lookup(&mut fake, "https://example.org/dl/Demo-latest-x86_64.AppImage.zsync").unwrap();
        assert_eq!((found.tag.as_str(), found.chosen.as_str(), found.assets.len()), ("Stand 1.0", "Demo-1.0-x86_64.AppImage", 1));
        // gefragt wird nur der Anfang der Datei, nur über https
        let call = fake.calls.last().unwrap();
        assert!(call.windows(2).any(|w| w == ["--range", "0-16383"]) && call.windows(2).any(|w| w == ["--proto", "=https"]) && call.last().unwrap().ends_with(".zsync"), "{call:?}");
        let (e, checked) = install(&mut fake, &paths, &found.source, &found.chosen).unwrap();
        assert_eq!(checked, "Größe und SHA-1 stimmen mit den Angaben der .zsync-Datei überein");
        assert_eq!((e.id.as_str(), e.release.as_str(), e.release_tag.as_str()), ("demo-programm", "a".repeat(40).as_str(), "Stand 1.0"));
        assert!(e.path.ends_with("/Demo-1.0-x86_64.AppImage"));
        let text = fs::read_to_string(paths.entries.join("mikos-appimage-demo-programm.desktop")).unwrap();
        assert!(text.contains("\nX-MikOS-Source=zsync:https://example.org/dl/Demo-latest-x86_64.AppImage.zsync\n") && !text.contains("X-MikOS-Pattern"), "{text}");
        // wieder eingelesen: dieselbe Quelle
        assert_eq!(find(&paths, "demo-programm").unwrap().source, Some(found.source.clone()));
        // gleicher Stand: kein Update
        let state = check(&mut fake, &paths, true);
        assert!(!rows(&paths, &state)[0].update);
        assert!(update(&mut fake, &paths, "demo-programm", "").unwrap_err().contains("schon auf dem Stand"));
        // neue Fassung unter derselben Adresse: anderer Dateiname, andere Prüfsumme
        fake.release = head("1.1", &"b".repeat(40), fake.payload.len());
        let state = check(&mut fake, &paths, true);
        let row = &rows(&paths, &state)[0];
        assert!(row.update && !row.ambiguous, "{row:?}");
        // falsche Prüfsumme: verworfen, die alte Datei bleibt
        assert!(update(&mut fake, &paths, "demo-programm", "").unwrap_err().contains("Prüfsumme der geladenen Datei stimmt nicht"));
        assert!(Path::new(&find(&paths, "demo-programm").unwrap().path).is_file() && !part_file(&paths).exists());
        fake.sum = "b".repeat(40);
        let (e2, _) = update(&mut fake, &paths, "demo-programm", "").unwrap();
        assert!(e2.path.ends_with("/Demo-1.1-x86_64.AppImage") && e2.previous.ends_with("/Demo-1.0-x86_64.AppImage"));
        assert_eq!((e2.release.as_str(), e2.release_tag.as_str(), e2.previous_tag.as_str()), ("b".repeat(40).as_str(), "Stand 1.1", "Stand 1.0"));
        // falsche Länge
        fake.release = head("1.2", &"c".repeat(40), fake.payload.len() + 1);
        fake.sum = "c".repeat(40);
        assert!(update(&mut fake, &paths, "demo-programm", "").unwrap_err().contains("example.org nennt"));
    }

    #[test]
    fn aus_gitlab_holen() {
        let dir = Scratch::new("gitlab");
        let paths = Paths::under(&dir.0);
        let mut fake = Fake::new();
        fake.payload = fake_appimage("", 2);
        fake.release = r#"{"tag_name":"v1.0","released_at":"2026-12-01","assets":{"links":[{"name":"AppImage","url":"https://gitlab.com/gruppe/projekt/-/jobs/1/artifacts/raw/Demo-1.0-x86_64.AppImage"}]}}"#.into();
        let found = lookup(&mut fake, "https://gitlab.com/gruppe/projekt").unwrap();
        assert_eq!((found.chosen.as_str(), found.page.as_str()), ("Demo-1.0-x86_64.AppImage", "https://gitlab.com/gruppe/projekt"));
        let call = fake.calls.last().unwrap();
        assert!(call.contains(&"Accept: application/json".to_string()) && !call.iter().any(|a| a.contains("X-GitHub")), "{call:?}");
        let (e, checked) = install(&mut fake, &paths, &found.source, &found.chosen).unwrap();
        assert_eq!(checked, "ungeprüft geladen (GitLab (gitlab.com) nennt für diese Datei weder Größe noch Prüfsumme)");
        assert_eq!(e.release, "v1.0");
        let text = fs::read_to_string(paths.entries.join("mikos-appimage-demo-programm.desktop")).unwrap();
        assert!(text.contains("\nX-MikOS-Source=gitlab:gitlab.com/gruppe/projekt\n") && text.contains("\nX-MikOS-Pattern=Demo-*-x86_64.AppImage\n"), "{text}");
        assert_eq!(find(&paths, "demo-programm").unwrap().source.unwrap().pattern, "Demo-*-x86_64.AppImage");
        fake.release = fake.release.replace("v1.0", "v1.1").replace("Demo-1.0", "Demo-1.1");
        let state = check(&mut fake, &paths, true);
        assert!(rows(&paths, &state)[0].update);
        fake.code = "404";
        assert!(lookup(&mut fake, "gitlab:gruppe/projekt").unwrap_err().contains("nicht öffentlich"));
        fake.code = "429";
        fake.release = String::new();
        assert_eq!(lookup(&mut fake, "gitlab:gruppe/projekt").unwrap_err(), "GitLab (gitlab.com) nimmt gerade keine weiteren Abfragen von diesem Anschluss an. Später noch einmal.");
    }
}

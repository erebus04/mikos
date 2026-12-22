# Dependabot und Sicherheits-Einstellungen

Dependabot ist ein Dienst von GitHub. Er liest, welche fremden Bausteine ein Repo verwendet, warnt
bei bekannten Sicherheitslücken und schlägt Aktualisierungen als Pull Request vor.

In MikOS gibt es dafür zwei Stellen: die Rust-Bausteine von MikOS Cockpit
(`apps/mikos-cockpit/Cargo.lock`) und – seit dem 17.12.2026 – die Bausteine von GitHub, die die
Abläufe einbinden (`actions/cache`, `actions/upload-artifact`, `actions/download-artifact`; in
`mikos` und in `mikos-repo`). Alles andere – Kernel, Qt, Plasma und die
übrigen Systempakete – kommt von Arch Linux und wird über `pacman -Syu` aktuell
gehalten; die Forks und Qt überwacht der Paketbau in `mikos-repo` selbst.

## Was eingerichtet ist

| Datei | Wirkung |
|---|---|
| `.github/dependabot.yml` | Versions-Updates: einmal im Monat **ein** Pull Request mit allen neueren Fassungen, die `Cargo.toml` erlaubt. Frisch erschienene Fassungen erst nach einer Woche. Größere Sprünge (etwa cxx-qt 0.10 auf 0.11) schlägt er nicht vor, die bleiben Handarbeit – ebenso die cxx-Bausteine (siehe unten). |
| `.github/workflows/pruefen.yml` | Ablauf „Prüfen“: läuft bei jeder Änderung und bei jedem Pull Request – shellcheck, die Erzeuger für Symbole und Farbschemas, Tests und clippy der App-Logik, Schreibweise der QML-Seiten. Dauert wenige Minuten. Bei einem Pull Request, der etwas an MikOS Cockpit ändert, baut er zusätzlich das Paket mit Selbsttest, Lizenzprüfung und Bildern (rund zehn Minuten mehr) – erst das zeigt, ob sich die neuen Bausteine noch zu einem Programm binden lassen und ihre Lizenzen bekannt sind. Bei Änderungen an `main` stößt er danach den Paketbau in `mikos-repo` an (wenn das Secret `MIKOS_REPO_TOKEN` hinterlegt ist). |
| `packages/mikos-cockpit/PKGBUILD` | Der Bau bricht ab, wenn ein Baustein unter einer Lizenz steht, die bisher nicht vorkommt. |

Sicherheits-Updates (Pull Request bei bekannter Lücke, sofort und einzeln) schaltet man nicht in
einer Datei ein, sondern in den Einstellungen – siehe unten.

## Einmalig einstellen (Mike)

Im Repo **`erebus04/mikos`** → **Settings** → links unter „Security“ **Advanced Security**:

1. **Dependabot alerts** → *Enable* (steht dort schon *Disable*, ist es bereits an).
2. **Dependabot security updates** → *Enable*.
3. **Secret Protection** → *Enable*, danach **Push protection** → *Enable*. Verhindert, dass
   versehentlich Zugangsdaten in das öffentliche Repo gelangen.

Punkt 3 genauso in **`erebus04/mikos-repo`**. Die Punkte 1 und 2 bringen dort nichts (keine
erfassbaren Bausteine mit bekannten Lücken – die Datei `.github/dependabot.yml` dort sorgt nur für
neuere Fassungen der Bausteine in den Abläufen).

Schutz des Zweigs `main` (in `mikos` und `mikos-repo`): **Settings** → **Rules** → **Rulesets** →
*New branch ruleset* → Name z. B. „main schützen“, *Enforcement status*: **Active**, bei
*Target branches* „Include default branch“, und nur diese beiden Regeln ankreuzen:

- **Restrict deletions**
- **Block force pushes**

Nicht ankreuzen: „Require a pull request before merging“ und „Require status checks to pass“ –
damit ließe sich nicht mehr direkt nach `main` schreiben, wie es die Arbeit an MikOS bisher tut.

Im Fork **`erebus04/vela`** nichts einschalten: Die Datei `dependabot.yml` dort stammt vom
Original; in einem Fork bleibt Dependabot aus, solange man ihn nicht eigens aktiviert, und die
Pflege der Bausteine ist Sache des Originals.

## Wenn ein Pull Request von Dependabot kommt

Zwei Arten, zu erkennen am Titel: „MikOS Cockpit: …“ (Rust-Bausteine, nur in `mikos`) und
„Abläufe: …“ (Bausteine der Abläufe, in beiden Repos). Für die erste Art gilt die Liste hier, für
die zweite der Abschnitt danach.

1. Den Pull Request im Repo `mikos` öffnen (Reiter „Pull requests“; GitHub schickt auch eine Mail).
2. Unten bei den *Checks* auf **„Prüfen / Skripte, Erzeuger, Tests“** warten. Bei dieser Art von
   Pull Request baut der Lauf auch die App und dauert deshalb länger als sonst.
3. **Grün:** *Merge pull request*. Der Paketbau in `erebus04/mikos-repo` startet danach von selbst
   (über `MIKOS_REPO_TOKEN`; ohne das Secret spätestens mit dem Zeitplan alle sechs Stunden, oder
   von Hand: *Actions → Pakete bauen → Run workflow*). Er baut `mikos-cockpit` neu, und auf den
   Rechner kommt die neue Fassung mit dem nächsten Update.
4. **Rot:** nicht zusammenführen, offen lassen und im Chat Bescheid geben. Dasselbe, wenn der
   Pull Request außer `Cargo.lock` auch `Cargo.toml` ändert (kann bei Sicherheits-Updates vorkommen).

### Die cxx-Bausteine

`cxx` verbindet in MikOS Cockpit den Rust-Teil mit Qt. Zur Familie gehören `cxx`, `cxx-build`,
`cxx-gen`, `cxxbridge-cmd`, `cxxbridge-flags` und `cxxbridge-macro`. Sie müssen alle dieselbe Fassung
haben (`cxx` 1.0.N gehört zu `cxx-gen` 0.7.N): Die Fassung steckt in den Namen der Funktionen, über
die Rust und C++ einander aufrufen. Passen sie nicht zusammen, übersetzt alles, aber am Ende lässt
sich das Programm nicht binden.

Dependabot hebt `cxx-gen` nicht mit an, weil es nur über cxx-qt hereinkommt. Am 17.12.2026 schlug er
deshalb `cxx` 1.0.206 neben `cxx-gen` 0.7.205 vor (Pull Request #3, geschlossen). Seitdem lässt er
die Familie in Ruhe (`ignore` in `dependabot.yml`), und „Prüfen“ baut bei Pull Requests die App.

Angehoben wird die Familie von Hand, alle sechs zusammen – im Chat Bescheid geben, oder:

```
cd apps/mikos-cockpit
cargo update cxx cxx-build cxx-gen cxxbridge-cmd cxxbridge-flags cxxbridge-macro
cargo build
```

Nötig ist das nur bei einer Sicherheitswarnung zu einem dieser Bausteine (Repo → **Security** →
**Dependabot**; die Warnung erscheint weiterhin) oder wenn eine neue Fassung von cxx-qt eine neuere
verlangt.

### Pull Requests „Abläufe: …“

Sie ändern nur Zeilen wie `uses: actions/cache@v5` in `.github/workflows/` – höchstens einer im
Monat je Repo.

- **In `mikos`:** wie oben – auf „Prüfen“ warten, bei Grün zusammenführen. Der Ablauf läuft dabei
  schon mit der neuen Fassung des Bausteins, ist also selbst die Probe. Die App baut er hier nicht,
  weil sich an ihr nichts ändert.
- **In `mikos-repo`:** Dort läuft bei einem Pull Request nichts (die Abläufe bauen und
  veröffentlichen). Zusammenführen; wirklich benutzt werden die Bausteine beim nächsten Lauf von
  „Pakete bauen“, der etwas baut – also nach der nächsten Änderung am Quelltext. Ist der rot und
  nennt den Baustein: im Pull Request auf *Revert*. Die Paketquelle bleibt bei einem roten Lauf, wie
  sie war. Im Zweifel im Chat Bescheid geben, bevor du zusammenführst.

Warnungen ohne Pull Request stehen im Repo unter **Security** → **Dependabot**. Nicht jede betrifft
MikOS Cockpit wirklich (manche Lücke steckt in einem Teil eines Bausteins, den die App nicht
nutzt) – im Zweifel im Chat nachfragen.

# Technischer Umsetzungsauftrag vom 16.12.2026 – Fortschritt

Grundlage: der Umsetzungsauftrag aus einer statischen Prüfung (Technical Review, 16.12.2026), von Mike am
16.12. freigegeben – in der hier genannten Reihenfolge, mit Probe-ISOs ohne Veröffentlichung. Jeder Befund
wurde vor der Umsetzung am Quelltext nachgeprüft (Stand: `mikos` c0a729d, `mikos-repo` f4bb54d).

Nicht Teil des Auftrags: das Signieren der Pakete (Warteliste).

## Übersicht

Statuswerte: Offen · In Bearbeitung · Implementiert · Getestet · Abgeschlossen · Blockiert · Bereits behoben.
Abgeschlossen ist ein Punkt erst, wenn er umgesetzt ist und die genannten Tests bestanden hat. Läufe sind die
von GitHub Actions in `mikos-repo` (Nummer = Lauf).

| ID | Status | Änderungen | Tests | Ergebnis |
|---|---|---|---|---|
| P1-001 | Abgeschlossen | `build.yml`: Job „Bauen“ ohne Schreibrecht und ohne Token, Ergebnis als Artefakt; neuer Job „In die Vorstufe legen“ mit `scripts/vorstufe.sh` (prüft Namen und Prüfsummen gegen die Paketdatenbank, lädt dann); `build.sh` ohne `gh` | `scripts/test-vorstufe.sh`: 9 Fälle zum Ablegen (eine stimmige Ablage, acht unstimmige), 3 zum Übernehmen, dazu Programme, die im schlanken Container fehlen | Lauf 49808645399: gebaut ohne Token, abgelegt, geprüft, MikOS Cockpit 0.35.1 veröffentlicht. Der erste Lauf (49805035070) scheiterte am fehlenden `cmp` im Container – nichts wurde hochgeladen; behoben und durch den Test abgedeckt |
| P1-002 | Abgeschlossen | neu `scripts/iso-probe.sh` (eindeutiges Ergebnis 0/1/2); `build-iso.sh` in drei Schritten (bauen ohne Zugangsdaten, prüfen mit zweitem Anlauf, veröffentlichen nur das geprüfte ISO); `iso.yml` neu gegliedert (fester Commit, Start-Probe davor, Protokolle als Artefakt, Schalter „veröffentlichen“, „trotzdem“, „Gegenprobe“); neuer Ablauf `iso-pruefen.yml`; `iso-laden.sh` | `scripts/test-iso-freigabe.sh`: 26 nachgestellte Fälle (Freigabe, Schalter, Wiederholung), Gegenproben durch Entfernen der Sperre; echte Läufe siehe unten | Probe-ISO ohne Veröffentlichung, Lauf 49856624167: Start-Probe zweimal bestanden, gebaut aus dem festgehaltenen Commit, **26 Prüfungen bestanden** im ersten Anlauf, Protokolle als Artefakt, nichts veröffentlicht (Release `iso` unverändert). Gegenproben (`iso-pruefen.yml`): beschädigtes ISO → gescheitert (49825771961), Start ohne Medium → gescheitert (49827652890), ohne QEMU → Start, Live-System und Installation „nicht geprüft“ (49826771376; das Gesamtergebnis war dort „gescheitert“, weil dem geprüften ISO vom 15.12. die MikOS-Pakete im Live-System fehlen – „nicht vollständig geprüft“ als Gesamtergebnis ist nur nachgestellt geprüft). Die beiden Läufe davor (49835488724, 49843108390) scheiterten zu Recht und zeigten zwei echte Fehler im Stand für das nächste ISO – siehe unten |
| P1-003 | Abgeschlossen | `build.sh` legt jede Quelle auf den vorab festgehaltenen Commit fest und gleicht am Ende ab, was makepkg selbst geladen hat (Vela-Fork, Limine-Werkzeuge); `build-iso.sh` ermittelt den Commit vor dem Klonen (oder bekommt ihn vom Ablauf), baut genau ihn, schreibt ihn nach `iso-state.txt` und in die Beschreibung des Release; `test-installation.sh` nimmt denselben Commit (`MIKOS_COMMIT`) | lokal nachgestellt: überholter Eintrag wird berichtigt, unbekannter Commit bricht ab | Paketbau: Lauf 49799983510 (festgelegter Commit, Abgleich lief). ISO: Lauf 49856624167 baute aus Commit 0c75f3f, den der Lauf zu Beginn festhielt; Start-Probe und Bau nutzten denselben |
| P1-004 | Getestet | `test-installation.sh` mit `MIKOS_SNAPSHOT=1`: zwei Snapshots mit erkennbarer Änderung dazwischen, Start aus dem älteren über die Tastatur im Bootmenü, Prüfung des laufenden Stands über einen Meldedienst im Journal, wieder gewöhnlicher Start, `btrfs check`; im Paketbau und vor jedem ISO, mit und ohne Verschlüsselung. **Fund und Korrektur:** `mikos-apply` trägt den Hook `sd-btrfs-overlayfs` ein (siehe unten) | echte Starts in QEMU mit UEFI | Unverschlüsselt: Lauf 49832721226; unverschlüsselt und mit LUKS2 vor dem ISO: Lauf 49856624167. Snapshot A im Bootmenü gewählt, älterer Stand läuft (Kernel-Zeile, Marke fehlt), System beschreibbar, `/home` unberührt, Module passen zum Kernel, SDDM läuft; danach gewöhnlicher Start mit dem jetzigen Stand; `btrfs check` und `fsck.fat` ohne Befund. **Nicht geprüft:** das Zurücksetzen mit `limine-snapper-restore` (fragt im Dialog) – deshalb „Getestet“, nicht „Abgeschlossen“ |
| P2-001 | Abgeschlossen | `pruefen.yml`: Mit Token ist jede Antwort außer 204 ein Fehler des Laufs, mit Grund je Antwort (401, 403, 404, 422, keine Antwort); ohne Token weiter nur ein Hinweis | Schritt mit nachgestelltem curl: 204 → 0; 401, 403, keine Antwort → 1; ohne Token → 0 | „Prüfen“ zu 02563c4 und zu fbb5f4f: Dispatch 204, Paketbau lief an |
| P2-002 | Abgeschlossen | `.github/pruefung/qml-pruefen.py` wertet das Ergebnis von qmllint als JSON aus (Rückgabewert und Art jeder Meldung); fehlerhafter Testfall `qml-fehlerhaft.txt`; Selbsttest vor jeder Prüfung | lokal (qmllint 6.4) und im Ablauf (qmllint 6.12): Selbsttest, 40 Dateien, fehlerhafte Datei → Rückgabe 1, fehlendes qmllint → gestört | „Prüfen“ grün (Lauf 49802855196). Der Selbsttest fing beim ersten Lauf ab, dass qmllint 6.12 Syntaxfehler als „warning“ mit der Kennung „syntax“ meldet |
| P2-003 | Abgeschlossen | `core/src/appimage.rs` (0.35.1): geprüfte Arithmetik beim Lesen des ELF-Kopfs; Auspacken nur nach vorheriger Liste (höchstens 200 Dateien, 64 MiB); Ersetzen und Aufnehmen zurücknehmbar (`Undo`); Aufräumen halber Kopien; Download mit Mindestgeschwindigkeit, Größengrenze und Gründen je curl-Fehler | vier neue Tests (beschädigte Köpfe, Mengen-Grenze, gescheitertes Update, gescheitertes Aufnehmen); Gegenproben: ohne Rücknahme bzw. ohne Grenze schlagen sie fehl; 178 Tests des Kerns | Paketbau mit Selbsttest grün; `test-repo.sh` hat ein echtes AppImage (OpenRGB von Codeberg) angesehen, geladen und aufgenommen (Lauf 49808645399) |
| P2-004 | Abgeschlossen | neu `.github/pruefung/paketversionen.py` (liest die Pfade jeder `pkgver()`-Zählung, prüft die Abdeckung, ändert in einer Kopie je Pfad eine Datei und verlangt eine höhere Fassung, vergleicht mit der Paketquelle); vier Zählungen ergänzt (`LICENSE`, `docs/SYMBOLE.md`); `promote.sh` ersetzt keine veröffentlichte Datei gleichen Namens mit anderem Inhalt (außer beim erzwungenen Bau) | Schritt „Paketversionen“ in „Prüfen“: 8 Pakete, 64 Pfade, Vergleich mit den veröffentlichten Fassungen; Sperre in `test-vorstufe.sh` | grün bei jedem Lauf von „Prüfen“. Der Test fand vier echte Lücken (Dateien im Paket, die die Fassung nicht erhöhten) |
| P3-001 | Abgeschlossen | Verweis in der Beschreibung des ISO-Release zeigt auf `main` statt `arch`; weitere Verweise auf `arch` gibt es in beiden Repos nicht (außer in Geschichte und Archiv) | Suche in beiden Repos; `test-iso-freigabe.sh` erzeugt die Beschreibung | in der erzeugten Beschreibung nachgesehen; sichtbar wird es beim nächsten veröffentlichten ISO |
| P3-002 | Abgeschlossen | Kopf von `build.yml` und `iso.yml` neu (Aufgabe jedes Jobs, alle Auslöser, Zeitplan alle sechs Stunden); README von `mikos-repo` (Paketbau, ISO, „Von Hand“); `iso/README.md` | Abgleich mit Job-Namen und `on:` | – |
| P3-003 | Abgeschlossen | `docs/LIZENZEN.md`: Abhängigkeiten aus Arch mit den Lizenzangaben von Arch; Vela-Fork ausführlich; Quellverweise für Helium und die Limine-Werkzeuge; Rust-Bausteine genauer; CachyOS nur noch als Herkunftsangabe erklärt | Lizenzen mit `pacman -Si` auf einem aktuellen Arch abgefragt (Probe 49815244506); Bausteine mit `cargo metadata`; Lizenzfelder der eigenen Pakete mit der Paketquelle verglichen | stimmig; eine Ungenauigkeit berichtigt (Unlicense ist nur eine Wahlmöglichkeit dreier Bausteine) |
| P3-004 | Abgeschlossen | `docs/SICHERHEIT.md` nach Themen neu geordnet und auf dem Stand 0.35.1: Aufbau, Rechte über Polkit (mit Liste aller Befehle), Pakete, Bootmenü und Snapshots, Firmware, Firewall, AppImages, fremde Dateien und Downloads, Dateisystem, Bau und Veröffentlichung | zeilenweiser Abgleich mit der alten Fassung: kein Inhalt entfallen; Aussagen am Quelltext nachgeprüft (Befehlsliste aus `system-aendern`, kein `unsafe` im Kern, `cargo audit` vom 16.12.: 71 Bausteine, nichts gemeldet) | – |

## Abweichungen vom Auftrag (mit Mike abgestimmt)

- **Reihenfolge:** erst die kleinen Korrekturen und P1-003, dann P2-004, P1-001, P2-003, P1-004, P1-002, zuletzt
  die Dokumente – weil P1-002 auf der Start-Probe aus P1-004 aufbaut und die ersten Schritte wenig kosten.
- **P3-003:** Die Nennungen von CachyOS in `LIZENZEN.md` sind Herkunftsangaben für übernommenes Material und bleiben.
- **P3-004:** Eine Firewall-Verwaltung hat MikOS Cockpit nicht (nur Anzeige); beschrieben wird, was es gibt.
- **P1-002:** Die verbindliche Probe wird einmal wiederholt und bekommt einen Schalter „trotzdem veröffentlichen“,
  der im Release vermerkt wird – die Installation wird über die Tastatur bedient und lädt rund 3 GB aus dem
  Netz; ein einzelner Ausrutscher soll kein ISO aufhalten. (KVM steht auf den Rechnern von GitHub zur
  Verfügung; ohne KVM gilt ein ISO als „nicht vollständig geprüft“.) Die erweiterten Prüfungen des Auftrags
  sind aufgeteilt: Installation aus dem Live-System, erster Start, SDDM, Netz und Paketquellen in
  `iso-probe.sh`; verschlüsselte Platte und Snapshot-Start in der Start-Probe davor; die Anmeldung an Plasma
  im Live-System (liveuser) – am installierten System nur auf Wunsch (`installer.yml`, Eingabe `desktop`).
- **P1-004:** „Wiederherstellung“ ist als Rückkehr zum gewöhnlichen Start geprüft (der Snapshot-Start verändert
  nichts). Das Zurücksetzen auf einen Snapshot mit dem Werkzeug von Limine ist nicht automatisiert.
- **namcap:** als Bericht, nicht als Hürde.

## Einzelheiten je Arbeitspaket

### Was die neuen Prüfungen gefunden haben

Vier Fehler, die es ohne den Auftrag erst am Rechner oder beim nächsten ISO gegeben hätte:

1. **Start aus einem Snapshot war nicht brauchbar** (P1-004). Der Eintrag startete, der Anmeldebildschirm
   erschien – aber Snapshots sind nur lesbar, und fünf Dienste scheiterten, darunter die Anmeldeverwaltung
   `systemd-logind`. Die Limine-Werkzeuge bringen dafür einen Hook mit (`sd-btrfs-overlayfs`: beschreibbare
   Schicht im Arbeitsspeicher), den Arch nicht einträgt. `mikos-apply` trägt ihn jetzt ein
   (`/etc/mkinitcpio.conf.d/40-mikos-snapshot-start.conf`). Danach scheitert nur noch das erwartete
   Neu-Einhängen der Wurzel. Die Probe verlangt ein beschreibbares System ohne zusätzlich gescheiterte Dienste.
2. **Das nächste ISO hätte sich nicht bauen lassen** (P1-002, erstes Probe-ISO). Seit die MikOS-Pakete zum
   Live-System gehören, kollidierte das Hintergrundbild im Profil mit dem aus `mikos-settings`. Kopie entfernt.
3. **Der Installer bot im neuen Live-System `zram0` als Platte 1 an** (P1-002, zweites Probe-ISO); die Vorgabe
   bei nur einer Platte entfiel. Geräte im Arbeitsspeicher stehen nicht mehr zur Wahl.
4. **Vier Pakete erhöhten ihre Fassung nicht bei jeder Änderung ihres Inhalts** (P2-004).

Dazu eine Beobachtung ohne Folgen: Im Live-System meldet systemd einen gescheiterten Dienst
`systemd-loop@…sr0.service` (für das virtuelle CD-Laufwerk). Am echten Rechner mit USB-Stick ansehen.

### Fehler in der Umsetzung selbst

- Das Ablegen in die Vorstufe rief `cmp` und `diff` auf, die es im schlanken Container nicht gibt (erster Lauf
  rot, nichts hochgeladen). Der Test ersetzt solche Programme jetzt durch Attrappen und meldet jeden Aufruf.
- Die Proben legten Gerätedateien für Partitionen nur an, wenn sie fehlten; nach erneutem Einhängen zeigte eine
  alte auf ein anderes Gerät. Beide Skripte gleichen sie jetzt jedes Mal mit dem Kernel ab.
- Die ISO-Prüfung erkannte die Meldungen des Live-Systems zunächst nicht (die Firmware schreibt ohne
  Zeilenende auf dieselbe Schnittstelle). Gefunden, weil die Prüfung in diesem Fall über die Tastatur nachsieht.
- **Eine Änderung fehlte in einem Commit:** `cbdeba4` (`mikos-repo`) kündigt an, dass der Paketbau die
  Start-Probe auch bei geändertem `mikos-apply` verlangt – die Datei war nicht dabei. Dadurch wurde
  `mikos-settings 2.r69` mit dem neuen Hook ohne Start-Probe veröffentlicht. Nachgeholt mit `3f8ddc2`; die
  Start-Probe mit genau diesen Paketen lief danach von Hand und ist bestanden (49832721226, 49856624167).

### P1-002 – wie die ISO-Prüfung das System befragt

Die Prüfung gibt der virtuellen Maschine über SMBIOS einen systemd-Dienst mit (Credentials
`systemd.extra-unit.*`); das ISO bleibt unverändert. Der Dienst schreibt Zeilen „MIKOS-PROBE …“ auf die serielle
Schnittstelle: im Live-System SDDM, Plasma-Sitzung, Fenster der Begrüßung, Installer, Cockpit, Netz und
Paketquellen; danach beobachtet er den Installer und meldet dessen Ende. Derselbe Dienst meldet sich nach dem
Neustart aus dem installierten System. Die Installation selbst bedient die Prüfung über die Tastatur, wie ein
Mensch. So gibt es zu jedem Schritt ein eindeutiges Ergebnis statt fester Wartezeiten.

### P1-004 – Snapshots im Bootmenü

`limine-snapper-sync` trägt nur Snapshots ein, die entstehen, während sein Dienst läuft; ältere holt es nicht
nach (gemessen). Im laufenden System ist das kein Mangel, im Abbild der Probe gleicht sie nach jedem Snapshot
von Hand ab.

### P1-003 – fester Quellstand

Vorher: `source-state.sh` hielt die Commits fest, danach klonte `build.sh` den Zweig. Ein Commit dazwischen
wurde gebaut, in `state.txt` stand aber der ältere. Jetzt wird nach dem Klonen der festgehaltene Commit
ausgecheckt; fehlt er (Zweig neu geschrieben), bricht der Bau ab. Für Quelltext, den ein PKGBUILD selbst holt
(Vela-Fork, Limine-Werkzeuge über eine Marke), lädt makepkg zum Zeitpunkt des Baus – dort wird am Ende
nachgesehen, welcher Commit wirklich geladen wurde, und `state.txt` berichtigt. In beiden Fällen nennt die
Ablage den Stand, aus dem gebaut wurde.

Im Auftrag verlangte Tests, die sich nur nachstellen lassen: „neuer Commit während des Baus“ (lokal mit zwei
Commits nachgestellt) und „nicht mehr verfügbarer Commit“ (lokal: `git checkout` scheitert, der Bau bricht ab).

### P2-002 – QML-Prüfung

Der Rückgabewert von qmllint taugt im Ablauf „Prüfen“ nicht als Maßstab: Die Bausteine der App sind dort nicht
übersetzt, qmllint meldet deshalb für jede Datei Warnungen zu Importen und endet ungleich 0. Ausgewertet wird
die Art jeder Meldung; alles außer Warnung und Hinweis ist ein Fehler, ebenso ein qmllint, das gar nicht lief.
Ob eine Seite mit allen Bausteinen ohne Warnung lädt, prüft weiterhin der Paketbau (`check()` im PKGBUILD).

## Abschlussprüfung (16.12.2026)

| Prüfung | Wo | Ergebnis |
|---|---|---|
| GitHub Actions | beide Repos | „Prüfen“ (`mikos`, zu 0c75f3f) und „Pakete bauen“ (`mikos-repo`) grün; „ISO bauen“ als Probe-ISO grün (49856624167) |
| ShellCheck | lokal und in beiden Abläufen | ohne Befund (`mikos-repo`: 14 Skripte; `mikos`: Werkzeuge, Installer, Hilfsprogramme) |
| `cargo test` | lokal und in „Prüfen“, zusätzlich im Paketbau | 178 bestanden, 1 bewusst ausgelassen |
| `cargo clippy -D warnings` | lokal und in „Prüfen“ | ohne Befund |
| `cargo audit` | lokal | 71 Bausteine, nichts gemeldet |
| qmllint | „Prüfen“ (qmllint 6.12), mit Selbsttest | 40 Dateien in Ordnung |
| namcap | Probe 49815244506 über alle veröffentlichten Pakete | Bericht, keine Hürde. Behoben: `mikos-cockpit` (doppelte Abhängigkeit, `hicolor-icon-theme`), `mikos-settings` (`hicolor-icon-theme`), `mikos-vela` (`glib2`). Offen, weil nur mit neuer Fassung änderbar: `limine-snapper-sync` (`zlib`, `hicolor-icon-theme`), `helium-browser-bin` (`glib2`) – alle drei Pakete sind auf jedem MikOS ohnehin installiert. Die übrigen Meldungen sind Hinweise (Programme unter `/opt` bei Helium, Sammelpakete ohne eigene Dateien) |
| Paketbau | „Pakete bauen“ | mehrfach grün, zuletzt 49854588777 |
| ISO-Bau | „ISO bauen“ ohne Veröffentlichung | 49856624167: gebaut, 1826 MiB |
| Installation in QEMU | Start-Probe und ISO-Prüfung | bestanden (aus dem Installer direkt und aus dem Live-System über die Tastatur) |
| Snapshot | Start-Probe | bestanden, siehe P1-004; Zurücksetzen mit dem Werkzeug von Limine nicht geprüft |
| LUKS2 | Start-Probe mit verschlüsselter Platte, mit Snapshot-Start | bestanden (49856624167) |

**Nicht ausgeführt – mit Grund:**

- Zurücksetzen auf einen Snapshot (`limine-snapper-restore`): fragt im Dialog; gehört in eine VM oder an einen
  Testrechner (Checkliste „ISO-Test“).
- Anmelden und Arbeiten in einer Sitzung, die aus einem Snapshot gestartet ist: geprüft ist bis zum
  Anmeldebildschirm samt laufender Anmeldeverwaltung, nicht die Sitzung selbst.
- Alles an echter Hardware (Tabelle in STAND.md).
- Ein veröffentlichtes ISO: bewusst nicht gebaut – nur auf Mikes Wort.

## Abschlussbericht

**Zusammenfassung.** Alle zwölf Arbeitspakete sind umgesetzt; elf sind abgeschlossen, P1-004 ist getestet mit
einer benannten Lücke (Zurücksetzen mit dem Werkzeug von Limine). Nicht Teil des Auftrags und unberührt: das
Signieren der Pakete. Der Rahmen ist eingehalten: nur Arch, keine Abhängigkeit von CachyOS, der Fork
`erebus04/vela` bleibt, keine weiteren Forks; Plasma, Design, Cockpit-Funktionen, Archiso, Limine, Btrfs,
Snapper und LUKS2 sind erhalten.

**Commits.** `mikos`: 35d1b00, e70f61c, 02563c4, 3cc8956, fbb5f4f, a3a4b49, 0c75f3f und der Commit mit diesem
Bericht. `mikos-repo`: ceb7498, fc49865, 0c7601a, 3ceaf25, 9fa2695, e98dec3, 9056b0a, cbdeba4, 3f8ddc2, 1be99e6;
Zweig `probe-arch`: zwei Probe-Skripte (Lizenzen und namcap, Overlay-Hooks).

**Geänderte Dateien.** `mikos`: `.github/workflows/pruefen.yml`, `.github/pruefung/` (neu: `qml-pruefen.py`,
`qml-fehlerhaft.txt`, `paketversionen.py`), `apps/mikos-cockpit` (`core/src/appimage.rs`, `StartPage.qml`,
Fassung 0.35.1), `bin/mikos-apply`, `iso/lib/prepare-profile.sh`, `iso/overlay/…/mikos-installieren`,
`iso/README.md`, sechs `PKGBUILD`, `docs/` (SICHERHEIT, LIZENZEN, STAND, diese Datei), Checkliste „ISO-Test“.
`mikos-repo`: `.github/workflows/` (`build.yml`, `iso.yml`, `installer.yml`, neu `iso-pruefen.yml`),
`scripts/` (`build.sh`, `build-iso.sh`, `iso-state.sh`, `promote.sh`, `source-state.sh`, `test-installation.sh`;
neu `vorstufe.sh`, `test-vorstufe.sh`, `iso-probe.sh`, `iso-laden.sh`, `test-iso-freigabe.sh`),
`README.md`.

**Veröffentlicht** (Paketquelle `x86_64`): MikOS Cockpit 0.35.1, `mikos-settings` mit dem Hook für den
Snapshot-Start, `mikos-vela` neu gebaut. **Nicht veröffentlicht:** ein ISO – im Release liegt weiter das vom 15.12.

**Risiken.**

- Der Hook für den Snapshot-Start ändert die Initramfs. Er greift nur beim Start aus einem nur lesbaren
  Snapshot; der gewöhnliche Start ist in jeder Probe mitgeprüft, auch mit verschlüsselter Platte.
- Die ISO-Prüfung hängt an Dingen außerhalb des ISO: Netz, Paketquellen von Arch, Rechner von GitHub. Dafür
  gibt es den zweiten Anlauf und den Schalter „trotzdem“ – der Schalter ist die Stelle, an der ein ungeprüftes
  ISO hinausgehen kann; er wird im Release vermerkt und lässt den Lauf rot.
- Der Meldedienst der ISO-Prüfung nutzt eine Schnittstelle von systemd (Credentials über SMBIOS). Ändert sie
  sich, meldet sich das System nicht mehr; die Prüfung scheitert dann und zeigt über die Tastatur, woran es liegt.

**Einschränkungen.** Die Pakete sind weiter unsigniert. Der Paketbau läuft nach jedem Stand; wird genau während
eines Updates auf einem Rechner veröffentlicht, kann pacman eine eben ersetzte Datei verlangen (Fehler 404,
zweiter Versuch hilft).

**Empfehlungen.**

1. Das ISO vom 15.12. ersetzen: Es bringt die MikOS-Pakete im Live-System noch nicht mit, und der Stand danach
   ist jetzt geprüft (*Actions → ISO bauen*, Schalter unverändert lassen).
2. Einmal in einer VM: Snapshot-Eintrag starten, anmelden, „Wiederherstellen“ ausprobieren.
3. Pakete signieren (Warteliste) – der Bau ohne Zugangsdaten ist die Vorarbeit dafür.
4. Beim Veröffentlichen die vorige Fassung eine Runde liegen lassen (gegen den 404-Fall).
5. Bei der nächsten Fassung von `limine-snapper-sync` und Helium die fehlenden Abhängigkeiten nachtragen.

**Bereit für ein ISO?** Ja. Der Stand 0c75f3f (`mikos`) hat als Probe-ISO alle 26 Prüfungen und beide
Start-Proben bestanden. Gebaut und veröffentlicht wird es erst auf Mikes Wort.

**Nachtrag 17.12.2026:** Auf Mikes Wort gebaut und veröffentlicht – `mikos-2026.12.17-x86_64.iso` aus Commit
9ff7631 (Lauf 49970820599). Beide Start-Proben und alle 26 Prüfungen im ersten Anlauf bestanden; die
Beschreibung des Release nennt Quell-Stand und Prüfung, der Verweis zeigt auf `main` (P3-001 damit sichtbar).

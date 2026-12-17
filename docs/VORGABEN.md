# MikOS-Vorgaben

MikOS hält seine verbindlichen Grundeinstellungen an einer Stelle fest:

```
/usr/share/mikos/defaults.conf      (Paket mikos-settings, Quelle: branding/defaults.conf)
```

Wer wissen muss, wie MikOS aussieht – `mikos-look`, `mikos-info`, MikOS Cockpit –, liest
diese Datei, statt Namen fest einzubauen. Ändert sich in MikOS ein Theme, eine
Fensterdekoration oder das Wallpaper, ändert sich nur diese Datei; alle Leser ziehen mit.

Beim Paketbau wird geprüft, dass die Datei und das Global Theme dieselben Werte nennen.
Weichen sie voneinander ab, bricht der Paketbau auf GitHub mit einer Meldung ab.

## Format

Eine Zuweisung `SCHLUESSEL="Wert"` pro Zeile, Kommentare mit `#`. In der Shell genügt
`. /usr/share/mikos/defaults.conf`; andere Sprachen lesen zeilenweise und trennen am
ersten `=`.

`MIKOS_DEFAULTS_VERSION` steigt nur, wenn sich die Bedeutung eines vorhandenen Schlüssels
ändert. Neue Schlüssel kommen ohne neue Fassung hinzu – unbekannte Schlüssel deshalb
überlesen, fehlende mit einem eigenen Rückfallwert abfangen.

## Schlüssel

| Schlüssel | Bedeutung |
|---|---|
| `OS_NAME`, `OS_ID` | Name und Kennung des Systems, wie sie in `/etc/os-release` stehen |
| `LOOK_AND_FEEL` | Global Theme (Kennung für `plasma-apply-lookandfeel`) |
| `COLOR_SCHEME`, `PLASMA_THEME`, `WIDGET_STYLE` | Farbschema, Plasma-Stil, Anwendungsstil |
| `KVANTUM_THEME`, `KVANTUM_DIR` | entfallen am 15.12.2026 (Anwendungsstil ist Breeze). Seit MikOS Cockpit 0.33 wertet kein Programm sie mehr aus |
| `GTK_THEME`, `ICON_THEME`, `CURSOR_THEME` | GTK-Theme, Icons, Mauszeiger |
| `DECORATION_LIBRARY`, `DECORATION_THEME` | Fensterdekoration (Breeze) |
| `START_ICON` | Icon des Startknopfs |
| `SPLASH` | Startbild nach der Anmeldung, `none` = keines |
| `ACCENT_COLOR`, `ACCENT_COLOR_DARK`, `WINDOW_COLOR` | Eisblau hell und dunkel, Fensterhintergrund |
| `LIGHT_COLOR_SCHEME`, `LIGHT_PLASMA_THEME`, `LIGHT_GTK_THEME`, `LIGHT_ICON_THEME` | Helle Darstellung: dieselben Einstellungen wie ohne `LIGHT_`, für den Schalter Hell/Dunkel in MikOS Cockpit. Was keinen `LIGHT_`-Schlüssel hat, gilt in beiden Darstellungen |
| `DARK_COLOR_SCHEMES` | Weitere dunkle Farbschemas neben `COLOR_SCHEME`, durch Leerzeichen getrennt (seit 17.12.2026: `MikOSMitternacht MikOSFjord`). MikOS Cockpit bietet sie unter Aussehen › Theme als „Farbton“ an; alles andere bleibt das der dunklen Darstellung |
| `LIGHT_ACCENT_COLOR` | Akzentfarbe der hellen Darstellung (das dunklere MikOS-Blau; Eisblau wäre auf hellem Grund zu blass) |
| `WALLPAPER_NAME`, `WALLPAPER_PATH` | Anzeigename und Ordner des Standard-Wallpapers |
| `LAYOUT_COMMAND` | Befehl, der das Standardlayout herstellt |
| `SDDM_THEME`, `SDDM_PRESET`, `SDDM_THEME_DIR` | Anmeldebildschirm: Theme, Preset, Ordner |
| `SDDM_BACKGROUND_CHANGE` | Ob der Anmelde-Hintergrund von außen änderbar ist: `no` oder `tool` (nur über das Werkzeug von `mikos-sddm`) |
| `SDDM_BACKGROUND_TOOL`, `SDDM_BACKGROUND_DIR` | Das Werkzeug dafür (Aufruf über `pkexec`) und der Ordner, in dem es das gewählte Bild ablegt |
| `PACKAGE_REPO_NAME`, `PACKAGE_REPO_URL` | Öffentliche Paketquelle der MikOS-Pakete |
| `APPLY_COMMAND`, `INFO_COMMAND` | Design wiederherstellen, Stand anzeigen |

## Regeln für Programme auf einem MikOS-System

Gilt für MikOS Cockpit und jedes andere Werkzeug, das am Aussehen dreht.

1. **Erkennen:** Ein MikOS-System ist eines, auf dem `/usr/share/mikos/defaults.conf`
   lesbar ist.
2. **Nichts überschreiben, was einem Paket gehört.** Keine Dateien unter `/usr/share`
   und `/etc/sddm.conf.d` anlegen oder ersetzen, keine eigenen Theme-Kopien in
   `~/.local/share`, `~/.themes` oder `~/.config/Kvantum` unter den Namen aus der
   Vorgaben-Datei. Solche Kopien überdecken die Pakete; `mikos-look` legt sie beiseite.
3. **Benutzerwahl ist erlaubt.** Wallpaper, Leisten und ein anderes Farbschema darf der
   Benutzer über die üblichen Plasma-Wege einstellen; MikOS setzt das bei Updates nicht
   zurück. `mikos-update` ruft `mikos-look` nicht auf.
4. **Zurück zur Vorgabe** geht über `APPLY_COMMAND` (Design) und `LAYOUT_COMMAND`
   (Leisten), nicht über eigene Kopien der MikOS-Dateien.
5. **Anmeldebildschirm:** gehört `mikos-sddm`. Die Einstellung steht in
   `/etc/sddm.conf.d/zz-mikos.conf`. Eine später gelesene Datei – etwa
   `zz-silent-theme.conf` aus `colloid-nord-setup.sh` – würde sie überstimmen;
   `mikos-update` legt diese Datei deshalb nach `/var/lib/mikos/backup-…` beiseite.
   Den Hintergrund ändert nur das Werkzeug von `mikos-sddm` (`SDDM_BACKGROUND_TOOL`, seit
   10.12.2026, `SDDM_BACKGROUND_CHANGE="tool"`): Es kopiert das Bild nach
   `/var/lib/mikos-sddm` (SDDM kann Bilder im Benutzerordner nicht lesen) und trägt es in
   `configs/mikos.conf.user` im Theme-Ordner ein. SDDM liest zur Konfiguration eines Themes eine
   gleichnamige Datei mit `.user` und lässt sie vorgehen – so macht es auch die
   Einstellungsseite von KDE. Die Dateien des Pakets bleiben unverändert; „zurücksetzen“ löscht
   beides wieder. Aufgerufen wird es über `pkexec` (Polkit-Regel `org.mikos.sddm-hintergrund`,
   Anmeldung als Verwalter).

## Gegenproben

```bash
mikos-look            # meldet keine beiseitegelegten Dateien
pacman -Qkk mikos-settings mikos-sddm mikos-stil mikos-symbole mikos-desktop
                      # keine veränderten Paketdateien
mikos-update          # Benutzerwahl (z. B. eigenes Wallpaper) bleibt erhalten
ls /etc/sddm.conf.d/  # keine zz-silent-theme.conf
```

## Wortliste für Texte

Texte in MikOS (Cockpit, Skripte, Dokumente) verwenden die gebräuchlichen Begriffe – nicht
eingedeutscht, aber einheitlich (Mike, 16.12.2026):

| So | Nicht | Anmerkung |
|---|---|---|
| **Update**, Updates | Aktualisierung | Das Tätigkeitswort bleibt deutsch: „aktualisieren“, „ist aktuell“ |
| **Icon**, Icons | Symbol | auch „Akku-Icon“, „Icon in der Taskleiste“. Der Paketname `mikos-symbole` bleibt |
| **Theme** | Design | Ausnahme: **„Globales Design“** – so heißt die Einstellung in den Systemeinstellungen von Plasma |
| **Wallpaper** | Hintergrundbild, Hintergrund (für das Bild) | „Desktop-Hintergrund“ bleibt als Ort, an dem ein Wallpaper gesetzt wird (neben „Sperrbildschirm“) |
| **Bootmenü** | Startmenü (für Limine) | „Startmenü“ meint nur den Programmstarter von Plasma |
| **Snapshot**, **Layout**, **Profil**, **Flatpak**, **AppImage** | – | wie üblich |

Anrede ist „du“. Namen von Einstellungen stehen so da, wie die Systemeinstellungen sie nennen
(Farbschema, Plasma-Stil, Anwendungsstil, Mauszeiger, Fensterdekoration).

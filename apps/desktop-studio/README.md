# Desktop Studio

Die MikOS-App für das Aussehen des Plasma-Desktops: Theme, Wallpaper, Leisten. Geschrieben in
Rust, Oberfläche mit Kirigami (QML), verbunden über [cxx-qt](https://github.com/KDAB/cxx-qt).
Löst die erste Fassung in Python ab (Repo `erebus04/Linux`, Branch `app-grundgeruest`).

## Stand

Fassung 0.1 ist das Grundgerüst:

- **Übersicht** – zeigt, was eingestellt ist (Globales Design, Farbschema, Plasma-Stil,
  Anwendungsstil, Kvantum, GTK, Icons, Mauszeiger, Fensterdekoration), und vergleicht es mit den
  Vorgaben von MikOS (`/usr/share/mikos/defaults.conf`). Liest nur, ändert nichts.
- **Wallpaper, Layout, Theme** – Platzhalter; diese Seiten folgen.

Auf einem MikOS-System gilt für die App, was in [docs/VORGABEN.md](../../docs/VORGABEN.md) steht:
nichts überschreiben, was einem Paket gehört; die Wahl des Benutzers ist erlaubt.

## Aufbau

| Ordner | Inhalt |
|---|---|
| `core/` | Programmlogik in Rust, ohne Qt: Einstellungsdateien lesen, Vorgaben lesen, vergleichen. Mit Tests. |
| `app/src/` | Startpunkt (`main.rs`) und die Verbindung zur Oberfläche (`backend.rs`): ein Objekt `Studio`, dessen Eigenschaften QML anzeigt |
| `app/qml/` | Die Oberfläche. Wird ins Programm eingebettet. |
| `data/` | Eintrag fürs Startmenü |

Neue Funktionen kommen zuerst als Logik mit Tests nach `core/`, dann als Eigenschaft oder Aufruf
nach `backend.rs`, zuletzt als Seite nach `qml/`.

## Benutzen

```bash
sudo pacman -S mikos-desktop-studio     # aus der MikOS-Paketquelle
desktop-studio                          # Oberfläche (auch im Startmenü: Desktop Studio)
desktop-studio --print                  # dieselbe Übersicht als Text im Terminal
```

## Bauen und prüfen

Die Pakete baut GitHub (`mikos-repo`, Ablauf „Pakete bauen“). Dabei laufen die Tests der Logik und
ein Selbsttest der Oberfläche: Das Programm wird ohne Bildschirm gestartet, öffnet jede Seite
einmal und beendet sich. Lässt sich eine Seite nicht laden, schlägt der Paketbau fehl.

Von Hand, auf einem Rechner mit Rust, Qt 6 und Kirigami
(`sudo pacman -S --needed rust qt6-base qt6-declarative kirigami qqc2-desktop-style`):

```bash
cd apps/desktop-studio
cargo test -p desktop-studio-core       # Logik; braucht weder Qt noch Bildschirm
cargo run -p desktop-studio             # App aus dem Quelltext starten
```

Zum Ausprobieren ohne MikOS nennt `DESKTOP_STUDIO_DEFAULTS=/pfad/zu/defaults.conf` eine
Vorgaben-Datei.

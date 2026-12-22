# Bilder

Die Bildschirmfotos der Einstiegsseiten. **Nichts davon ist nachgestellt:** Jedes Bild stammt aus
einem Lauf auf GitHub, der MikOS wirklich installiert und in QEMU (UEFI, 1280 × 800) gestartet hat.
Die Probe schreibt ihre Bilder ins Protokoll des Laufs; von dort sind sie unverändert übernommen.

| Bild | Zeigt | Lauf in `mikos-repo` | Stand |
|---|---|---|---|
| `arbeitsflaeche.png` | Arbeitsfläche mit MikOS Cockpit (Startseite) | „Installation prüfen“ [51007699125](https://github.com/erebus04/mikos-repo/actions/runs/51007699125), Schalter „Arbeitsfläche“ | MikOS Cockpit 0.46.0, `mikos-symbole` r19, Pakete vom 22.12.2026 |
| `startmenue.png` | Leiste und Startmenü | derselbe | |
| `dateien.png` | Dolphin mit den eigenen Ordner-Icons | derselbe | |
| `cockpit-start.png`, `cockpit-aussehen.png`, `cockpit-theme.png`, `cockpit-system.png`, `cockpit-updates.png` | MikOS Cockpit, Fenster maximiert, je eine Seite | derselbe | |
| `hell-dateien.png`, `hell-cockpit.png` | die helle Darstellung, eingestellt mit `mikos-cockpit --darstellung hell` (derselbe Schalter wie in der App) | derselbe | |
| `sperrbild.png`, `anmeldung.png` | Anmeldebildschirm (Plasma Login Manager): Bild mit Uhr, Anmeldung | Start-Probe im Paketbau [50258821454](https://github.com/erebus04/mikos-repo/actions/runs/50258821454), Bilder `2-anmeldung` und `2b-anmeldung-eingabe` | frische Installation nach dem Umbau vom 18.12.2026; `plasma-login-manager` 6.8.4 |
| `bootmenue.png` | Limine mit beiden Kerneln und zwei Snapshots, einer davon gewählt | „Installation prüfen“ [49986500301](https://github.com/erebus04/mikos-repo/actions/runs/49986500301), Schalter „Snapshot-Probe“ | |
| `live-installer.png` | das Live-System des ISO vom 17.12.2026 (abends): MikOS Cockpit auf der Seite „Installieren“, Angaben ausgefüllt | „ISO bauen“ [50108475171](https://github.com/erebus04/mikos-repo/actions/runs/50108475171), Bild `iso-3-angaben` | MikOS Cockpit 0.38.2 |
| `live-installiert.png` | dieselbe Seite nach der Installation: alle Schritte abgehakt, „Neu starten“ | derselbe Lauf, Bild `iso-4-installation-ende` | MikOS Cockpit 0.38.2 |
| `vorschau-1280x640.png` | Vorschaubild für die Einstellungen des Repos (Settings › Social preview) | aus Logo und Wortmarke erzeugt, kein Bildschirmfoto | |

Was die Bilder nicht zeigen: einen echten Rechner. In QEMU zeichnet der Prozessor das Bild
(ohne Grafikkarte), es gibt keinen Akku, kein WLAN, keinen Drucker. Der Benutzer „Mike Test“ ist
der Testbenutzer der Probe.

Bewusst nicht dabei ist die Seite Software › Entdecken von MikOS Cockpit: Sie zeigt die Logos
fremder Programme (Firefox, Telegram, GIMP …), und für MikOS gilt „keine fremden Logos“. Das Bild
entsteht bei jedem Lauf mit (`c4-cockpit-software`).

## Neu erzeugen

*Actions → Installation prüfen → Run workflow* in
[mikos-repo](https://github.com/erebus04/mikos-repo), Haken „Anmelden und die Arbeitsfläche
fotografieren“. Der Lauf dauert knapp eine Stunde und veröffentlicht nichts. Die Bilder stehen als
Base64 zwischen `-----BEGIN <Name>-----` und `-----END <Name>-----` im Protokoll des Schritts
(`scripts/test-installation.sh`, Funktion `shot`); die Namen dort: `7b-cockpit`, `5-startmenue`,
`6-dolphin`, `c1-cockpit-start` bis `c7-cockpit-drucker`, für die helle Darstellung `8-helle-darstellung`
bis `8d-hell-cockpit`. Ohne den Haken entstehen `2-anmeldung`
(Sperrbild) und `2b-anmeldung-eingabe`, mit „Snapshot-Probe“ die Bilder des Bootmenüs.

Zum schnellen Ansehen einer Änderung an der App braucht es diesen Lauf nicht: „Prüfen“ in diesem Repo legt auf jedem
Zweig 47 Bilder aller Seiten ab (Artefakt `bilder`, mit Beispieldaten) – die sind aber nicht für diese Seite gedacht.

## Lizenz

Die Bilder stehen wie MikOS unter der [GPL-3.0-or-later](../../LICENSE); das Wallpaper darin unter
[CC-BY-SA-4.0](../../LICENSES/CC-BY-SA-4.0.txt). Zu sehen sind auch Programme von
[KDE](https://kde.org) (Plasma, Dolphin, Konsole) und der Bootmanager Limine, jeweils unter ihren
eigenen Lizenzen – siehe [LIZENZEN.md](../LIZENZEN.md).

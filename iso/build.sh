#!/usr/bin/env bash
# Baut das MikOS-ISO. Im Normalfall erledigt das der automatische Bau auf GitHub
# (github.com/erebus04/mikos-repo, Release "iso"); dieses Skript ist derselbe Bau von Hand.
# Aufruf als normaler Benutzer auf einem CachyOS-Rechner aus einem Klon des MikOS-Repos;
# sudo wird für pacman und mkarchiso benötigt.
#
#   iso/build.sh                    ISO bauen, Ergebnis in iso/out/
#   iso/build.sh --prepare-only     nur Profil erzeugen und prüfen, nichts bauen (wenige Minuten)
#   iso/build.sh --upstream latest  mit dem neuesten CachyOS-Profil statt dem festgelegten Stand
#   iso/build.sh --keep-work        Arbeitsordner iso/work/ nach dem Bau behalten (Fehlersuche)
#
# Platzbedarf: rund 25 GB frei im Ordner des MikOS-Klons. Dauer: je nach Rechner und Leitung
# 20 bis 60 Minuten.
set -euo pipefail

MIKOS_DIR="$(cd "$(dirname "$(realpath "$0")")/.." && pwd)"
ISO_DIR="$MIKOS_DIR/iso"
CACHE="$ISO_DIR/.cache"
WORK="$ISO_DIR/work"
OUT="$ISO_DIR/out"
NEED_GB="${MIKOS_ISO_NEED_GB:-25}"    # der automatische Bau auf GitHub kommt mit weniger aus

step() { printf '\n==> %s\n' "$*"; }
note() { printf '    %s\n' "$*"; }
die()  { printf 'FEHLER: %s\n' "$*" >&2; exit 1; }

PREPARE_ONLY=0; KEEP_WORK=0; UPSTREAM_OVERRIDE=""
while (($#)); do
  case "$1" in
    --prepare-only) PREPARE_ONLY=1 ;;
    --keep-work)    KEEP_WORK=1 ;;
    --upstream)     shift; UPSTREAM_OVERRIDE="${1:-}"; [[ -n "$UPSTREAM_OVERRIDE" ]] || die "--upstream braucht einen Commit oder 'latest'" ;;
    -h|--help)      sed -n '2,13p' "$0" | sed 's/^# \{0,1\}//'; exit 0 ;;
    *)              die "Unbekannte Option: $1 (siehe --help)" ;;
  esac
  shift
done

[[ $EUID -ne 0 ]] || die "Bitte ohne sudo starten."
command -v pacman >/dev/null || die "pacman nicht gefunden – das ISO wird auf einem CachyOS-Rechner gebaut."
[[ -d "$MIKOS_DIR/.git" ]] || die "$MIKOS_DIR ist kein Git-Klon des MikOS-Repos."
# shellcheck disable=SC1091
. "$ISO_DIR/upstream.conf"

# Räumt den Arbeitsordner weg. mkarchiso hängt dort während des Baus Dateisysteme ein; liegt nach
# einem Abbruch noch eines davon, würde ein Löschen in fremde Bereiche greifen. Dann nicht löschen.
clean_work() {
  [[ -e "$WORK" ]] || return 0
  [[ "$WORK" == "$ISO_DIR/work" && "$WORK" == /*/iso/work ]] || die "Unerwarteter Arbeitsordner: $WORK"
  if findmnt -rno TARGET | grep -q "^$WORK\(/\|$\)"; then
    die "Unter $WORK sind noch Dateisysteme eingehängt (abgebrochener Bau?). Bitte den Rechner neu starten
       oder sie aushängen (findmnt | grep iso/work) und dann erneut starten."
  fi
  sudo rm -rf --one-file-system -- "$WORK"
}

# ---------------------------------------------------------------------------------------------
step "Voraussetzungen"
avail_gb=$(( $(df -Pk "$ISO_DIR" | awk 'NR==2 {print $4}') / 1024 / 1024 ))
if ((PREPARE_ONLY)); then
  note "freier Platz: ${avail_gb} GB (für --prepare-only unerheblich)"
else
  (( avail_gb >= NEED_GB )) || die "Zu wenig Platz: ${avail_gb} GB frei, gebraucht werden rund ${NEED_GB} GB (in $ISO_DIR)."
  note "freier Platz: ${avail_gb} GB"
fi
sudo pacman -S --needed --noconfirm archiso mkinitcpio-archiso git squashfs-tools grub python-ruamel-yaml curl libarchive

# ---------------------------------------------------------------------------------------------
step "MikOS-Paketquelle"
# Das ISO bringt keine MikOS-Pakete mit: Der Installer holt sie wie alle anderen Pakete aus dem
# Netz. Hier nur die Probe, dass die Paketquelle erreichbar ist und zum Stand des Klons passt.
# shellcheck disable=SC1091
. "$MIKOS_DIR/branding/defaults.conf"
state="$(curl -fsSL --retry 3 --max-time 60 "$PACKAGE_REPO_URL/state.txt")" \
  || die "Die MikOS-Paketquelle ist nicht erreichbar: $PACKAGE_REPO_URL"
curl -fsSL --retry 3 --max-time 60 -o /dev/null "$PACKAGE_REPO_URL/mikos.db" \
  || die "In der MikOS-Paketquelle fehlt die Paketdatenbank: $PACKAGE_REPO_URL/mikos.db"
published="$(awk '$1 == "quelle" && $2 ~ /\/mikos(\.git)?$/ { print $4 }' <<<"$state")"
note "$PACKAGE_REPO_URL"
if [[ "$published" == "$(git -C "$MIKOS_DIR" rev-parse HEAD)" ]]; then
  note "Pakete sind auf dem Stand dieses Klons (${published:0:7})"
else
  note "Hinweis: Die Pakete stammen aus Commit ${published:0:7}, der Klon steht auf $(git -C "$MIKOS_DIR" rev-parse --short HEAD)."
  note "Installiert wird immer der Stand der Paketquelle zum Zeitpunkt der Installation."
fi

# ---------------------------------------------------------------------------------------------
step "CachyOS-Live-ISO-Profil holen"
up="$CACHE/CachyOS-Live-ISO"
mkdir -p "$CACHE"
if [[ ! -d "$up/.git" ]]; then
  git clone -q "$UPSTREAM_URL" "$up"
else
  git -C "$up" fetch -q origin
fi
case "$UPSTREAM_OVERRIDE" in
  "")     commit="$UPSTREAM_COMMIT" ;;
  latest) commit="$(git -C "$up" rev-parse origin/HEAD)" ;;
  *)      commit="$UPSTREAM_OVERRIDE" ;;
esac
git -C "$up" -c advice.detachedHead=false checkout -q --force "$commit" || die "Stand $commit gibt es im CachyOS-Profil nicht."
note "Stand $(git -C "$up" log -1 --format='%h vom %cd' --date=format:'%d.%m.%Y')"
if [[ "$(git -C "$up" rev-parse HEAD)" != "$UPSTREAM_COMMIT" ]]; then
  note "Hinweis: Das ist nicht der in iso/upstream.conf festgelegte Stand (${UPSTREAM_COMMIT:0:7})."
fi

# ---------------------------------------------------------------------------------------------
step "MikOS-Profil erzeugen"
clean_work
mkdir -p "$WORK"
bash "$ISO_DIR/lib/prepare-profile.sh" "$up" "$WORK/profile" "$MIKOS_DIR"

# ---------------------------------------------------------------------------------------------
step "Installer-Probe"
# Der Installer wird erst im Live-System auf MikOS umgestellt, auf Grundlage des dann aktuellen
# Calamares-Pakets von CachyOS. Hier dieselbe Umstellung gegen das heute aktuelle Paket: passt
# etwas nicht mehr zusammen, fällt es jetzt auf und nicht erst beim Installieren.
probe="$WORK/probe"
mkdir -p "$probe/db" "$probe/cache" "$probe/root/usr/share/mikos"
if sudo pacman -Syddw --noconfirm --dbpath "$probe/db" --cachedir "$probe/cache" cachyos-calamares >/dev/null 2>&1 \
   && pkg="$(find "$probe/cache" -name 'cachyos-calamares-*.pkg.tar.*' ! -name '*.sig' | head -n 1)" && [[ -n "$pkg" ]]; then
  sudo chown -R "$USER" "$probe"
  bsdtar -xf "$pkg" -C "$probe/root" etc/calamares usr/share/calamares
  cp -r "$ISO_DIR/overlay/airootfs/usr/share/mikos/installer" "$probe/root/usr/share/mikos/"
  python3 "$ISO_DIR/overlay/airootfs/usr/local/bin/mikos-installer-config" --root "$probe/root" | sed 's/^/    /' \
    || die "Der Installer von CachyOS passt nicht mehr zur MikOS-Umstellung (Meldung siehe oben).
       Das ISO wird so nicht gebaut; bitte die Meldung weitergeben."
  note "$(basename "$pkg"): Umstellung passt"
else
  note "Hinweis: Das Calamares-Paket ließ sich nicht für die Probe laden – Probe übersprungen."
  note "Der Installer prüft dieselbe Umstellung beim Start im Live-System selbst."
fi

if ((PREPARE_ONLY)); then
  step "Fertig (nur Vorbereitung)"
  note "Profil: $WORK/profile"
  note "Bauen mit: $ISO_DIR/build.sh"
  exit 0
fi

# ---------------------------------------------------------------------------------------------
step "ISO bauen (mkarchiso) – das dauert"
mkdir -p "$OUT"
log="$OUT/build-$(date +%Y%m%d-%H%M).log"
note "Protokoll: $log"
stamp="$WORK/.start"; : > "$stamp"
# shellcheck disable=SC2024  # das Protokoll soll dem Benutzer gehören, nicht root
if ! sudo mkarchiso -v -w "$WORK/build" -o "$OUT" "$WORK/profile" >"$log" 2>&1; then
  tail -n 25 "$log" | sed 's/^/    | /'
  die "mkarchiso ist fehlgeschlagen. Die letzten Zeilen stehen oben, das ganze Protokoll in $log"
fi
sudo chown -R "$USER" "$OUT"
iso="$(find "$OUT" -maxdepth 1 -name 'mikos-*.iso' -newer "$stamp" -printf '%T@ %p\n' | sort -n | tail -n 1 | cut -d' ' -f2-)"
[[ -n "$iso" && -f "$iso" ]] || die "mkarchiso lief durch, aber in $OUT liegt kein neues ISO. Protokoll: $log"
( cd "$OUT" && sha256sum "$(basename "$iso")" > "$(basename "$iso").sha256" )
[[ -f "$WORK/build/iso/arch/pkglist.x86_64.txt" ]] && cp "$WORK/build/iso/arch/pkglist.x86_64.txt" "${iso%.iso}.pkgs.txt"

if ((KEEP_WORK)); then
  note "Arbeitsordner bleibt: $WORK"
else
  clean_work
fi

step "Fertig"
note "ISO:      $iso ($(du -h "$iso" | cut -f1))"
note "Prüfsumme: $iso.sha256"
note "Nächster Schritt: in einer virtuellen Maschine testen – siehe iso/README.md, Abschnitt Testen."

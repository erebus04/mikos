#!/usr/bin/env bash
# Baut das MikOS-ISO (auf Basis des offiziellen Arch-ISO, Profil "releng" von archiso).
# Im Normalfall erledigt das der Bau auf GitHub (github.com/erebus04/mikos-repo, Release
# "iso"); dieses Skript ist derselbe Bau von Hand. Aufruf als normaler Benutzer auf einem
# Arch-Rechner (oder MikOS) aus einem Klon des MikOS-Repos; sudo wird für pacman und mkarchiso
# benötigt.
#
#   iso/build.sh                  ISO bauen, Ergebnis in iso/out/
#   iso/build.sh --prepare-only   nur das Profil erzeugen und prüfen, nichts bauen (eine Minute)
#   iso/build.sh --keep-work      Arbeitsordner iso/work/ nach dem Bau behalten (Fehlersuche)
#
# Platzbedarf: rund 10 GB frei im Ordner des MikOS-Klons. Dauer: 10 bis 30 Minuten.
set -euo pipefail

MIKOS_DIR="$(cd "$(dirname "$(realpath "$0")")/.." && pwd)"
ISO_DIR="$MIKOS_DIR/iso"
WORK="$ISO_DIR/work"
OUT="$ISO_DIR/out"
NEED_GB="${MIKOS_ISO_NEED_GB:-10}"
RELENG=/usr/share/archiso/configs/releng

step() { printf '\n==> %s\n' "$*"; }
note() { printf '    %s\n' "$*"; }
die()  { printf 'FEHLER: %s\n' "$*" >&2; exit 1; }

PREPARE_ONLY=0; KEEP_WORK=0
while (($#)); do
  case "$1" in
    --prepare-only) PREPARE_ONLY=1 ;;
    --keep-work)    KEEP_WORK=1 ;;
    -h|--help)      sed -n '2,12p' "$0" | sed 's/^# \{0,1\}//'; exit 0 ;;
    *)              die "Unbekannte Option: $1 (siehe --help)" ;;
  esac
  shift
done

[[ $EUID -ne 0 ]] || die "Bitte ohne sudo starten."
command -v pacman >/dev/null || die "pacman nicht gefunden – das ISO wird auf einem Arch-Rechner gebaut."
[[ -d "$MIKOS_DIR/.git" ]] || die "$MIKOS_DIR ist kein Git-Klon des MikOS-Repos."

# Räumt den Arbeitsordner weg. mkarchiso hängt dort während des Baus Dateisysteme ein; liegt nach
# einem Abbruch noch eines davon, würde ein Löschen in fremde Bereiche greifen. Dann nicht löschen.
clean_work() {
  [[ -e "$WORK" ]] || return 0
  [[ "$WORK" == "$ISO_DIR/work" && "$WORK" == /*/iso/work ]] || die "Unerwarteter Arbeitsordner: $WORK"
  if grep -q "^$WORK\(/\|$\)" < <(findmnt -rno TARGET); then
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
sudo pacman -S --needed --noconfirm archiso git curl
note "archiso $(pacman -Q archiso | cut -d' ' -f2)"

# ---------------------------------------------------------------------------------------------
step "MikOS-Paketquelle"
# Das Live-System bringt die MikOS-Pakete für Design und Cockpit mit (iso/live-pakete.txt); der Installer holt
# alle Pakete für die Platte frisch aus dem Netz. Hier die Probe, dass die Paketquelle erreichbar ist und zum
# Stand des Klons passt.
# Im Installer steht REPO_URL="${MIKOS_PAKETQUELLE:-ADRESSE}" (umstellbar nur für die Start-Probe); hier zählt ADRESSE.
repo_url="$(sed -nE 's/^REPO_URL="(\$\{MIKOS_PAKETQUELLE:-)?([^"}]+)\}?"$/\2/p' "$ISO_DIR/overlay/airootfs/usr/local/bin/mikos-installieren")"
[[ -n "$repo_url" ]] || die "Die Adresse der Paketquelle steht nicht im Installer."
# shellcheck disable=SC1091
. "$MIKOS_DIR/branding/defaults.conf"
[[ "$repo_url" == "$PACKAGE_REPO_URL" ]] || die "Installer ($repo_url) und Vorgaben ($PACKAGE_REPO_URL) nennen verschiedene Paketquellen."
state="$(curl -fsSL --retry 3 --max-time 60 "$repo_url/state.txt")" || die "Die MikOS-Paketquelle ist nicht erreichbar: $repo_url"
curl -fsSL --retry 3 --max-time 60 -o /dev/null "$repo_url/mikos.db" || die "In der MikOS-Paketquelle fehlt die Paketdatenbank: $repo_url/mikos.db"
published="$(awk '$1 == "quelle" && $2 ~ /\/mikos(\.git)?$/ { print $4 }' <<<"$state")"
note "$repo_url"
if [[ "$published" == "$(git -C "$MIKOS_DIR" rev-parse HEAD)" ]]; then
  note "Pakete sind auf dem Stand dieses Klons (${published:0:7})"
else
  note "Hinweis: Die Pakete stammen aus Commit ${published:0:7}, der Klon steht auf $(git -C "$MIKOS_DIR" rev-parse --short HEAD)."
  note "Installiert wird immer der Stand der Paketquelle zum Zeitpunkt der Installation."
fi

# ---------------------------------------------------------------------------------------------
step "MikOS-Profil erzeugen (aus releng)"
[[ -d "$RELENG" ]] || die "$RELENG fehlt (Paket archiso)."
clean_work
mkdir -p "$WORK"
bash "$ISO_DIR/lib/prepare-profile.sh" "$RELENG" "$WORK/profile" "$MIKOS_DIR"
bash -n "$WORK/profile/airootfs/usr/local/bin/mikos-installieren" || die "Der Installer hat Syntaxfehler."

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
pkglist="$(find "$WORK/build" -name 'pkglist.x86_64.txt' -print -quit 2> /dev/null || true)"
[[ -n "$pkglist" ]] && cp "$pkglist" "${iso%.iso}.pkgs.txt"

if ((KEEP_WORK)); then
  note "Arbeitsordner bleibt: $WORK"
else
  clean_work
fi

step "Fertig"
note "ISO:      $iso ($(du -h "$iso" | cut -f1))"
note "Prüfsumme: $iso.sha256"
note "Nächster Schritt: in einer virtuellen Maschine testen – siehe iso/README.md, Abschnitt Testen."

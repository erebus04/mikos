# MikOS: Begrüßung im Terminal – fastfetch mit dem MikOS-Logo statt des Satzes „Willkommen in
# fish …“ (wie zuvor unter CachyOS). Gehört zu mikos-settings und wird bei Updates ersetzt.
#
# Abschalten oder ändern, ohne diese Datei anzufassen:
#   set -U fish_greeting ""            keine Begrüßung
#   set -U fish_greeting "Hallo"       eigener Text
#   set -e -U fish_greeting            wieder fastfetch
# oder eine eigene Funktion fish_greeting in ~/.config/fish/config.fish.
status is-interactive; or return

function fish_greeting --description 'MikOS: Begrüßung mit fastfetch'
    if set -q fish_greeting
        test -n "$fish_greeting"; and echo $fish_greeting
        return
    end
    command -q fastfetch; and fastfetch
end

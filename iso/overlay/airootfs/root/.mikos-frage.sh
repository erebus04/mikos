# shellcheck shell=bash
# MikOS: auf der ersten Konsole nach dem Start einmal fragen, ob installiert werden soll.
# (Wird von ~/.zlogin des Live-Systems gelesen.)
if [[ $(tty) == /dev/tty1 && ! -e /run/mikos-frage-gestellt ]]; then
  : > /run/mikos-frage-gestellt
  printf '\n\e[1mMikOS jetzt installieren?\e[0m [j/N] '
  read -r antwort
  if [[ $antwort == [jJ]* ]]; then
    mikos-installieren
  else
    printf 'Später mit: mikos-installieren\n'
  fi
fi

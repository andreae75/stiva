#!/bin/sh
# Compila e installa Stiva e la sua estensione di GNOME, solo per l'utente.
set -e
cd "$(dirname "$0")"
# Con cargo install resta scritta la versione, che la Plancia mostra.
cargo install --force --path gtk --root "$HOME/.local"
e="${XDG_DATA_HOME:-$HOME/.local/share}/gnome-shell/extensions/stiva@andreae75"
install -Dm644 estensione/metadata.json "$e/metadata.json"
install -Dm644 estensione/extension.js "$e/extension.js"
dati="${XDG_DATA_HOME:-$HOME/.local/share}"
install -Dm644 data/stiva.svg "$dati/icons/hicolor/scalable/apps/io.github.andreae75.Stiva.svg"
gtk-update-icon-cache -f -t "$dati/icons/hicolor" 2>/dev/null || true
echo "Installata. Esci dalla sessione, rientra, poi: gnome-extensions enable stiva@andreae75"

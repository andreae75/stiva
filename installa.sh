#!/bin/sh
# Compila e installa Stiva e la sua estensione di GNOME, solo per l'utente.
set -e
cd "$(dirname "$0")"
cargo build --release
install -Dm755 target/release/stiva "$HOME/.local/bin/stiva"
e="${XDG_DATA_HOME:-$HOME/.local/share}/gnome-shell/extensions/stiva@andreae75"
install -Dm644 estensione/metadata.json "$e/metadata.json"
install -Dm644 estensione/extension.js "$e/extension.js"
echo "Installata. Esci dalla sessione, rientra, poi: gnome-extensions enable stiva@andreae75"

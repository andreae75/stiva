#!/bin/sh
# Avvia una GNOME Shell senza schermo, tutta separata dalla sessione vera,
# e ci prova il riquadro. Uso: prove/prova.sh cartella-di-lavoro (dopo cargo build --release)
set -e
r="$(cd "$(dirname "$0")/.." && pwd)"
s="$1"
rm -rf "$s"
mkdir -p "$s/run" "$s/foto" "$s/home/.local/bin" "$s/home/Desktop" "$s/config/glib-2.0/settings" "$s/data/gnome-shell/extensions/stiva@andreae75"
chmod 700 "$s/run"
cp "$r/target/release/stiva" "$s/home/.local/bin/"
cp "$r/estensione/"* "$s/data/gnome-shell/extensions/stiva@andreae75/"
cp -r "$r/prove/prova@andreae75" "$s/data/gnome-shell/extensions/"
[ -n "$PROVA_TRASCINA" ] && cp "$r/prove/trascina/"* "$s/data/gnome-shell/extensions/prova@andreae75/"
[ -n "$PROVA_SCATTI" ] && cp "$r/prove/foto/"* "$s/data/gnome-shell/extensions/prova@andreae75/"
echo appunti > "$s/home/Desktop/appunti.txt"
# Tre voci pronte: un programma di prova che lascia un segno, una cartella, un file sparito.
mkdir -p "$s/config/stiva" "$s/home/Documenti di prova"
cat > "$s/home/segno.sh" <<D
#!/bin/sh
echo "avviato, GDK_DEBUG=\[\$GDK_DEBUG]" > "$s/segno"
D
chmod +x "$s/home/segno.sh"
printf '[Desktop Entry]\nType=Application\nName=Lascia un segno\nIcon=utilities-terminal\nExec=%s\n' "$s/home/segno.sh" > "$s/home/segno.desktop"
printf '%s\n' "file://$s/home/segno.desktop" "file://$s/home/Documenti%20di%20prova" "file://$s/home/sparito.txt" > "$s/config/stiva/voci"
if [ -n "$PROVA_TRASCINA" ]; then mkdir -p "$s/config/stiva/riquadri"
  printf '# Uno\nfile://%s\n' "$s/home/Documenti%20di%20prova" > "$s/config/stiva/riquadri/1"; printf '# Due\n' > "$s/config/stiva/riquadri/2"; fi
if [ -n "$PROVA_VISTE" ]; then mkdir -p "$s/config/stiva/riquadri"
  for v in 1:griglia 2:elenco 3:dettagli; do n=${v%%:*}; printf '# %s\n#! vista %s\nfile://%s\nfile://%s\nfile://%s\n' "${v#*:}" "${v#*:}" \
    "$s/home/segno.desktop" "$s/home/Documenti%20di%20prova" "$s/home/Desktop/appunti.txt" > "$s/config/stiva/riquadri/$n"; done; fi
if [ -n "$PROVA_COLORI" ]; then printf '[Stiva]\nnuovi=2\ncolore_1=blu\ncolore_2=chiaro\ncolore_3=verde\n' > "$s/config/stiva/impostazioni.ini"
  # Un file nuovo sul desktop a prova avviata: deve finire nel riquadro 2.
  (sleep 25; echo nuovo > "$s/home/Desktop/nuovo.txt") & fi
if [ -n "$PROVA_DISCHI" ]; then mkdir -p "$s/config/stiva/riquadri"; printf '# Dischi\n#! dischi\n' > "$s/config/stiva/riquadri/1"; fi
cat > "$s/config/glib-2.0/settings/keyfile" <<K
[org/gnome/shell]
enabled-extensions=['ding@rastersoft.com', 'stiva@andreae75', 'prova@andreae75']
welcome-dialog-last-shown-version='999'
K
# Un bus senza servizi attivabili: niente portali (smonterebbero quelli veri).
cat > "$s/bus.conf" <<B
<busconfig><type>session</type><listen>unix:tmpdir=$s/run</listen>
<policy context="default"><allow send_destination="*" eavesdrop="true"/><allow eavesdrop="true"/><allow own="*"/></policy></busconfig>
B
env -i PATH="$PATH" LANG=it_IT.UTF-8 HOME="$s/home" XDG_RUNTIME_DIR="$s/run" XDG_CONFIG_HOME="$s/config" \
    XDG_DATA_HOME="$s/data" XDG_CACHE_HOME="$s/cache" XDG_CURRENT_DESKTOP=ubuntu:GNOME GSETTINGS_BACKEND=keyfile \
    GDK_DEBUG=no-portals GTK_A11Y=none PROVA_FOTO="$s/foto" PROVA_SCATTI="$PROVA_SCATTI" PROVA_COMANDI="$PROVA_COMANDI" \
    dbus-run-session --config-file="$s/bus.conf" -- sh -c '
    # PROVA_COMANDI: uno script lanciato dentro la sessione (con il suo bus), dopo i secondi che dice la prima riga.
    if [ -n "$PROVA_COMANDI" ]; then (sleep "$(head -1 "$PROVA_COMANDI" | tr -dc 0-9)"; sh "$PROVA_COMANDI" > "$PROVA_FOTO/../comandi.log" 2>&1) & fi
    exec timeout '"${PROVA_TEMPO:-65}"' gnome-shell --headless --virtual-monitor 1280x800 --wayland-display stiva-prova' > "$s/shell.log" 2>&1 || true
grep -E 'PROVA|Stiva|stiva|JS ERROR' "$s/shell.log" | head -40
echo "segno: $(cat "$s/segno" 2>/dev/null || echo nessuno)"
echo desktop: $(ls "$s/home/Desktop"); echo Stiva: $(ls "$s/home/Stiva" 2>/dev/null)
for f in "$s/config/stiva/riquadri/"* "$s/config/stiva/posizioni/"*; do echo "== ${f#$s/config/stiva/}"; cat "$f"; done

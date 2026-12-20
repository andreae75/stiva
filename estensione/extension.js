// Avvia Stiva e tiene il suo riquadro in fondo, su tutti gli spazi di lavoro,
// fuori dal dock e da Alt+Tab. Ricorda anche dove lo si è lasciato.
import Gio from 'gi://Gio';
import GLib from 'gi://GLib';
import Meta from 'gi://Meta';
import {Extension} from 'resource:///org/gnome/shell/extensions/extension.js';

export default class Stiva extends Extension {
    enable() {
        this._finestre = new Map();
        this._mappa = global.window_manager.connect_after('map', (_wm, attore) => {
            const finestra = attore.get_meta_window();
            // Solo la finestra vera: menu e fumetti dello stesso programma si lasciano stare.
            if (finestra.get_window_type() === Meta.WindowType.NORMAL && this._client?.owns_window(finestra))
                this._prendi(finestra);
        });
        // All'avvio della sessione il resto della Shell non è ancora pronto.
        this._attesa = GLib.idle_add(GLib.PRIORITY_DEFAULT_IDLE, () => {
            this._attesa = 0;
            this._avvia();
            return GLib.SOURCE_REMOVE;
        });
    }

    disable() {
        if (this._attesa)
            GLib.source_remove(this._attesa);
        this._attesa = 0;
        global.window_manager.disconnect(this._mappa);
        for (const finestra of [...this._finestre.keys()])
            this._lascia(finestra);
        this._client?.get_subprocess().force_exit();
        this._client = null;
    }

    _avvia() {
        const programma = GLib.build_filenamev([GLib.get_home_dir(), '.local', 'bin', 'stiva']);
        const lanciatore = new Gio.SubprocessLauncher({flags: Gio.SubprocessFlags.NONE});
        try {
            this._client = Meta.WaylandClient.new_subprocess(global.context, lanciatore, [programma]);
        } catch (e) {
            console.error(`Stiva non parte: ${e.message}`);
        }
    }

    _prendi(finestra) {
        const numero = /^Stiva (\d+)$/.exec(finestra.get_title() ?? '')?.[1];
        if (!numero)
            return;
        finestra.hide_from_window_list();
        finestra.stick();
        const posto = this._posto(numero);
        if (posto?.length === 4)
            finestra.move_resize_frame(true, ...posto);
        else if (posto)
            finestra.move_frame(true, ...posto);
        // Si comincia a ricordare solo dopo averlo rimesso a posto.
        const segnali = [
            finestra.connect_after('raised', () => this._inFondo(finestra)),
            finestra.connect('notify::minimized', () => {
                if (finestra.minimized)
                    finestra.unminimize();
            }),
            finestra.connect('position-changed', () => this._ricorda(finestra, numero)),
            finestra.connect('size-changed', () => this._ricorda(finestra, numero)),
            finestra.connect('unmanaged', () => this._lascia(finestra)),
        ];
        this._finestre.set(finestra, segnali);
        this._inFondo(finestra);
    }

    // Sotto a tutte le finestre, ma sopra agli altri riquadri quello appena toccato.
    _inFondo(finestra) {
        finestra.lower();
        for (const altra of this._finestre.keys()) {
            if (altra !== finestra)
                altra.lower();
        }
    }

    _lascia(finestra) {
        for (const segnale of this._finestre.get(finestra) ?? [])
            finestra.disconnect(segnale);
        this._finestre.delete(finestra);
    }

    _file(numero) {
        return GLib.build_filenamev([GLib.get_user_config_dir(), 'stiva', 'posizioni', numero]);
    }

    _posto(numero) {
        // La versione con un riquadro solo scriveva in `posizione`.
        const vecchio = GLib.build_filenamev([GLib.get_user_config_dir(), 'stiva', 'posizione']);
        for (const file of numero === '1' ? [this._file(numero), vecchio] : [this._file(numero)]) {
            try {
                const [, byte] = GLib.file_get_contents(file);
                const posto = new TextDecoder().decode(byte).trim().split(' ').map(Number);
                if ((posto.length === 2 || posto.length === 4) && posto.every(Number.isInteger))
                    return posto;
            } catch {
                // Non c'è ancora.
            }
        }
        return null;
    }

    _ricorda(finestra, numero) {
        const {x, y, width, height} = finestra.get_frame_rect();
        const file = this._file(numero);
        GLib.mkdir_with_parents(GLib.path_get_dirname(file), 0o700);
        GLib.file_set_contents(file, `${x} ${y} ${width} ${height}\n`);
    }
}

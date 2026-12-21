import Gio from 'gi://Gio';
import GLib from 'gi://GLib';
import Shell from 'gi://Shell';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';
import {Extension} from 'resource:///org/gnome/shell/extensions/extension.js';

// Prova senza mani: mette i riquadri in fila e fotografa ogni tanto (PROVA_SCATTI="5 30 50").
export default class Prova extends Extension {
    enable() {
        const riquadri = () => global.get_window_actors().map(a => a.get_meta_window()).filter(w => /^Stiva \d+$/.test(w.title ?? ''));
        const foto = nome => {
            const flusso = Gio.File.new_for_path(`${GLib.getenv('PROVA_FOTO')}/${nome}.png`).replace(null, false, 0, null);
            const s = new Shell.Screenshot();
            s.screenshot(false, flusso, (o, r) => { o.screenshot_finish(r); flusso.close(null); console.log(`PROVA foto ${nome}`); });
        };
        const scatti = (GLib.getenv('PROVA_SCATTI') ?? '5').split(' ').map(Number);
        for (const s of scatti) {
            GLib.timeout_add_seconds(GLib.PRIORITY_DEFAULT, s, () => {
                Main.overview.hide();
                riquadri().sort((a, b) => a.title.localeCompare(b.title)).forEach((w, i) =>
                    w.move_frame(true, 20 + (i % 3) * 420, 50 + Math.floor(i / 3) * 370));
                GLib.timeout_add(GLib.PRIORITY_DEFAULT, 800, () => { foto(`t${s}`); return GLib.SOURCE_REMOVE; });
                return GLib.SOURCE_REMOVE;
            });
        }
    }

    disable() {}
}

import Clutter from 'gi://Clutter';
import Gio from 'gi://Gio';
import GLib from 'gi://GLib';
import Shell from 'gi://Shell';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';
import {Extension} from 'resource:///org/gnome/shell/extensions/extension.js';

// Prova del trascinamento di una voce da un riquadro all'altro.
export default class Prova extends Extension {
    enable() {
        const finestre = () => global.display.sort_windows_by_stacking(global.get_window_actors().map(a => a.get_meta_window()));
        const riquadro = n => finestre().find(w => w.skip_taskbar && w.title === `Stiva ${n}`);
        const foto = nome => {
            const flusso = Gio.File.new_for_path(`${GLib.getenv('PROVA_FOTO')}/${nome}.png`).replace(null, false, 0, null);
            const s = new Shell.Screenshot();
            s.screenshot(false, flusso, (o, r) => { o.screenshot_finish(r); flusso.close(null); console.log(`PROVA foto ${nome}`); });
        };
        const topo = Clutter.get_default_backend().get_default_seat().create_virtual_device(Clutter.InputDeviceType.POINTER_DEVICE);
        const ora = () => GLib.get_monotonic_time();
        const vai = (x, y) => topo.notify_absolute_motion(ora(), x, y);
        const bottone = stato => topo.notify_button(ora(), Clutter.BUTTON_PRIMARY, stato);
        const passi = [];
        let t = 5000;
        const passo = (attesa, f) => { t += attesa; passi.push([t, f]); };
        passo(0, () => { Main.overview.hide(); riquadro(1)?.move_frame(true, 100, 120); riquadro(2)?.move_frame(true, 600, 120); });
        passo(1500, () => { console.log(`PROVA riquadri: ${riquadro(1) ? 'uno' : '-'} ${riquadro(2) ? 'due' : '-'}`); foto('prima'); });
        passo(500, () => vai(147, 195));
        passo(300, () => bottone(Clutter.ButtonState.PRESSED));
        for (let i = 1; i <= 25; i++)
            passo(60, () => vai(147 + i * 22, 195 + i * 2));
        passo(400, () => bottone(Clutter.ButtonState.RELEASED));
        passo(1500, () => foto('dopo'));
        const conta = quando => console.log(`PROVA riquadri ${quando}: ` + finestre().filter(w => w.skip_taskbar && /^Stiva \d+$/.test(w.title)).length);
        passo(500, () => conta('prima del secondo avvio'));
        passo(100, () => GLib.spawn_command_line_async(GLib.getenv('HOME') + '/.local/bin/stiva'));
        passo(100, () => GLib.spawn_command_line_async(GLib.getenv('HOME') + '/.local/bin/stiva'));
        passo(3500, () => conta('dopo due avvii in piu'));
        for (const [quando, f] of passi)
            GLib.timeout_add(GLib.PRIORITY_DEFAULT, quando, () => { f(); return GLib.SOURCE_REMOVE; });
    }
    disable() {}
}

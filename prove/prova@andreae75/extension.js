import Clutter from 'gi://Clutter';
import Gio from 'gi://Gio';
import GLib from 'gi://GLib';
import Shell from 'gi://Shell';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';
import {Extension} from 'resource:///org/gnome/shell/extensions/extension.js';

export default class Prova extends Extension {
    enable() {
        const dopo = (s, f) => GLib.timeout_add_seconds(GLib.PRIORITY_DEFAULT, s, () => { f(); return GLib.SOURCE_REMOVE; });
        const finestre = () => global.display.sort_windows_by_stacking(global.get_window_actors().map(a => a.get_meta_window()));
        const scrivi = quando => console.log(`PROVA ${quando}: ` + finestre().map(w => {
            const r = w.get_frame_rect();
            return `[${w.title} tipo=${w.window_type} skip=${w.skip_taskbar} ${r.x},${r.y} ${r.width}x${r.height}]`;
        }).join(' < '));
        const foto = nome => {
            const flusso = Gio.File.new_for_path(`${GLib.getenv('PROVA_FOTO')}/${nome}.png`).replace(null, false, 0, null);
            const s = new Shell.Screenshot();
            s.screenshot(false, flusso, (o, r) => { o.screenshot_finish(r); flusso.close(null); console.log(`PROVA foto ${nome}`); });
        };
        const stiva = () => finestre().find(w => w.skip_taskbar && w.title === 'Stiva 1');
        const topo = Clutter.get_default_backend().get_default_seat().create_virtual_device(Clutter.InputDeviceType.POINTER_DEVICE);
        const ora = () => GLib.get_monotonic_time();
        const tastiera = Clutter.get_default_backend().get_default_seat().create_virtual_device(Clutter.InputDeviceType.KEYBOARD_DEVICE);
        const vai = (x, y) => topo.notify_absolute_motion(ora(), x, y);
        const bottone = stato => topo.notify_button(ora(), Clutter.BUTTON_PRIMARY, stato);
        const clic = () => { bottone(Clutter.ButtonState.PRESSED); bottone(Clutter.ButtonState.RELEASED); };
        const ms = (n, f) => GLib.timeout_add(GLib.PRIORITY_DEFAULT, n, () => { f(); return GLib.SOURCE_REMOVE; });
        const passi = [];
        let t = 5000;
        const passo = (attesa, f) => { t += attesa; passi.push([t, f]); };
        passo(0, () => { Main.overview.hide(); stiva()?.move_frame(true, 100, 120); });
        passo(1500, () => { scrivi('avvio'); foto('voci'); });
        // trascina un file dal desktop (le icone le disegna DING) dentro il riquadro
        passo(500, () => vai(1215, 585));
        passo(300, () => bottone(Clutter.ButtonState.PRESSED));
        for (let i = 1; i <= 25; i++)
            passo(80, () => vai(1215 - i * 37.8, 585 - i * 11.8));
        passo(500, () => bottone(Clutter.ButtonState.RELEASED));
        passo(1500, () => foto('trascinato'));
        // doppio clic sulla prima voce (un programma che lascia un segno)
        passo(1000, () => vai(145, 195));
        passo(300, () => { clic(); ms(80, clic); });
        // trascina il riquadro dalla testata
        passo(1500, () => vai(180, 136));
        passo(300, () => bottone(Clutter.ButtonState.PRESSED));
        for (let i = 1; i <= 10; i++)
            passo(80, () => vai(180 + i * 40, 136 + i * 20));
        passo(300, () => bottone(Clutter.ButtonState.RELEASED));
        passo(800, () => scrivi('dopo il trascinamento'));
        const altro = () => finestre().find(w => w.title === 'Stiva 2');
        const sul = (w, dx, dy) => { const r = w().get_frame_rect(); vai(r.x + (dx < 0 ? r.width + dx : dx), r.y + (dy < 0 ? r.height + dy : dy)); };
        // l'angolo ridimensiona
        passo(500, () => sul(stiva, -9, -9));
        passo(300, () => bottone(Clutter.ButtonState.PRESSED));
        for (let i = 1; i <= 8; i++)
            passo(80, () => vai(500 + 340 - 9 + i * 15, 320 + 240 - 9 + i * 10));
        passo(300, () => bottone(Clutter.ButtonState.RELEASED));
        passo(800, () => scrivi('dopo il ridimensionamento'));
        // nuovo riquadro: il terzultimo... il penultimo bottone della testata
        passo(300, () => sul(stiva, -51, 17));
        passo(600, () => foto('testata'));
        passo(300, clic);
        passo(2000, () => { scrivi('con il secondo'); altro()?.move_frame(true, 60, 420); });
        // cambia nome al secondo
        passo(800, () => sul(altro, -111, 17));
        passo(600, clic);
        passo(600, () => {
            const premi = k => { tastiera.notify_keyval(ora(), k, Clutter.KeyState.PRESSED); tastiera.notify_keyval(ora(), k, Clutter.KeyState.RELEASED); };
            for (const c of 'Lavoro')
                premi(c.charCodeAt(0));
            premi(Clutter.KEY_Return);
            console.log(`PROVA fuoco: ${global.display.focus_window?.title} pid=${global.display.focus_window?.get_pid()}`);
        });
        passo(1200, () => foto('due'));
        passo(300, () => sul(stiva, -20, 17));
        passo(300, clic);
        passo(1200, () => foto('aggiungi'));
        // elimina il primo riquadro (due clic): appunti.txt deve tornare sul desktop
        passo(300, () => sul(stiva, -74, 17));
        passo(600, clic);
        passo(600, () => foto('conferma'));
        passo(300, () => { const r = stiva().get_frame_rect(); vai(r.x + r.width - 95, r.y + 17); });
        passo(400, clic);
        passo(1200, () => foto('eliminato'));
        passo(800, () => GLib.spawn_command_line_async(GLib.getenv('HOME') + '/.local/bin/stiva'));
        passo(2000, () => { finestre().find(w => !w.skip_taskbar)?.move_frame(true, 520, 300); });
        passo(1000, () => { scrivi('con una finestra sopra'); stiva()?.activate(global.get_current_time()); });
        passo(1000, () => { scrivi('dopo aver attivato il riquadro'); foto('sopra'); });
        for (const [quando, f] of passi)
            ms(quando, f);
    }
    disable() {}
}

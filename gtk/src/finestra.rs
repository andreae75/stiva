//! Il riquadro. Niente menu né fumetti: su Wayland sono finestre a parte e l'estensione
//! le scambierebbe per riquadri; l'elenco dei programmi sta dentro la finestra.

use std::cell::RefCell;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::rc::{Rc, Weak};

use gtk::prelude::*;
use gtk::{gdk, gio, glib, pango};

use crate::impostazioni::{COLORI, Impostazioni};
use crate::voci::{Vista, Voci, numeri, sposta};

const CSS: &str = "
window.stiva { background: transparent; box-shadow: none; }
.stiva-riquadro { background: rgba(24,24,28,0.72); color: #f0f0f0;
    border: 1px solid rgba(255,255,255,0.18); border-radius: 14px; }
.stiva-grigio { background: rgba(88,88,96,0.74); }
.stiva-blu { background: rgba(26,62,126,0.74); }
.stiva-verde { background: rgba(28,98,58,0.74); }
.stiva-rosso { background: rgba(136,28,36,0.74); }
.stiva-arancione { background: rgba(166,84,10,0.76); }
.stiva-viola { background: rgba(88,40,128,0.74); }
.stiva-chiaro { background: rgba(246,245,244,0.86); color: #1e1e1e; border-color: rgba(0,0,0,0.15); }
.stiva-testata { padding: 4px 6px 4px 12px; font-weight: bold;
    border-bottom: 1px solid rgba(255,255,255,0.12); }
.stiva-testata button, .stiva-testata button:backdrop { min-height: 24px; min-width: 24px; padding: 0;
    color: #f0f0f0; -gtk-icon-filter: none; filter: none; }
.stiva-testata button.stiva-rado { opacity: 0; }
.stiva-testata:hover button.stiva-rado, .stiva-testata button.destructive-action { opacity: 1; }
.stiva-angolo { min-width: 16px; min-height: 16px; opacity: 0.45; }
.stiva-riquadro flowboxchild { padding: 4px; border-radius: 8px; }
.stiva-righe flowboxchild { padding: 2px 6px; }
.stiva-sotto { font-size: smaller; opacity: 0.65; }
.stiva-togli { min-width: 18px; min-height: 18px; padding: 0; opacity: 0; }
flowboxchild:hover .stiva-togli { opacity: 1; }
.stiva-riquadro list, .stiva-riquadro entry { background: transparent; color: #f0f0f0; }
.stiva-chiaro .stiva-testata button, .stiva-chiaro .stiva-testata button:backdrop,
.stiva-chiaro list, .stiva-chiaro entry { color: #1e1e1e; }
.stiva-chiaro .stiva-testata { border-bottom-color: rgba(0,0,0,0.12); }
";

thread_local! {
    /// I riquadri aperti, per le impostazioni che cambiano e per i file nuovi del desktop.
    static RIQUADRI: RefCell<Vec<Weak<Riquadro>>> = RefCell::default();
    /// I file che Stiva stessa rimette sul desktop: non sono file nuovi da prendere.
    static RIMESSI: RefCell<HashSet<PathBuf>> = RefCell::default();
    /// I file nuovi del desktop che si stanno ancora scrivendo.
    static IN_ARRIVO: RefCell<HashSet<PathBuf>> = RefCell::default();
    /// Chi guarda il file delle impostazioni e il desktop: finché c'è, guarda.
    static SORVEGLIANTI: RefCell<Vec<gio::FileMonitor>> = RefCell::default();
}

/// Inizio del testo che accompagna una voce trascinata fra riquadri.
const PREFISSO: &str = "stiva-voce:";

/// Una riga dell'elenco del +: nome, indirizzo, icona.
type Scelta = (String, String, Option<gio::Icon>);

struct Riquadro {
    numero: u32,
    voci: RefCell<Voci>,
    griglia: gtk::FlowBox,
    pagine: gtk::Stack,
    vuoto: gtk::Label,
    piu: gtk::Button,
    vista: gtk::Button,
    corpo: gtk::Box,
}

pub fn apri(app: &gtk::Application) {
    // Già aperta: un altro avvio arriva qui, e i riquadri ci sono già.
    if !app.windows().is_empty() {
        return;
    }
    if let Some(schermo) = gdk::Display::default() {
        let css = gtk::CssProvider::new();
        css.load_from_string(CSS);
        gtk::style_context_add_provider_for_display(
            &schermo,
            &css,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }
    if let Some(impostazioni) = gtk::Settings::default() {
        // Un doppio clic sulla testata non deve ingrandire il riquadro a tutto schermo.
        impostazioni.set_gtk_titlebar_double_click(Some("none"));
    }

    let mut ci_sono = numeri(&cartella_riquadri());
    if ci_sono.is_empty() {
        // La prima volta. Chi arriva dalla versione con un riquadro solo ne ritrova le voci.
        let vecchio = Voci::leggi(cartella().join("voci"));
        let mut primo = Voci::leggi(file_riquadro(1));
        for uri in vecchio.elenco() {
            primo.aggiungi(uri);
        }
        if let Err(e) = primo.salva() {
            eprintln!("Stiva non riesce a salvare: {e}");
        }
        ci_sono.push(1);
    }
    for numero in ci_sono {
        crea(app, numero);
    }
    sorveglia();
}

/// Le impostazioni scritte dalla Plancia, lette adesso.
fn impostazioni() -> Impostazioni {
    Impostazioni::leggi(&cartella().join("impostazioni.ini"))
}

/// I riquadri ancora aperti.
fn aperti() -> Vec<Rc<Riquadro>> {
    RIQUADRI.with_borrow(|r| r.iter().filter_map(Weak::upgrade).collect())
}

/// Guarda il file delle impostazioni (i colori cambiano subito) e il desktop
/// (i file nuovi vanno nel riquadro scelto nella Plancia).
fn sorveglia() {
    let mut sorveglianti = Vec::new();
    let file = gio::File::for_path(cartella().join("impostazioni.ini"));
    match file.monitor_file(gio::FileMonitorFlags::NONE, gio::Cancellable::NONE) {
        Ok(m) => {
            m.connect_changed(|_, _, _, _| {
                let imp = impostazioni();
                for r in aperti() {
                    r.colora(&imp);
                }
            });
            sorveglianti.push(m);
        }
        Err(e) => eprintln!("Stiva non riesce a guardare le impostazioni: {e}"),
    }
    if let Some(scrivania) = scrivania() {
        let cartella = gio::File::for_path(scrivania);
        match cartella.monitor_directory(gio::FileMonitorFlags::WATCH_MOVES, gio::Cancellable::NONE) {
            Ok(m) => {
                m.connect_changed(|_, file, _, evento| {
                    let Some(percorso) = file.path() else { return };
                    match evento {
                        // Una cartella nuova non dice quando è finita: si aspetta un po'.
                        gio::FileMonitorEvent::Created if percorso.is_dir() => accogli_fra(percorso, 3),
                        // Un file nuovo si prende quando chi lo scrive ha finito.
                        gio::FileMonitorEvent::Created => {
                            IN_ARRIVO.with_borrow_mut(|a| a.insert(percorso));
                        }
                        gio::FileMonitorEvent::ChangesDoneHint => {
                            if IN_ARRIVO.with_borrow_mut(|a| a.remove(&percorso)) {
                                accogli_fra(percorso, 1);
                            }
                        }
                        gio::FileMonitorEvent::MovedIn => accogli_fra(percorso, 1),
                        _ => {}
                    }
                });
                sorveglianti.push(m);
            }
            Err(e) => eprintln!("Stiva non riesce a guardare il desktop: {e}"),
        }
    }
    SORVEGLIANTI.with_borrow_mut(|s| *s = sorveglianti);
}

fn accogli_fra(percorso: PathBuf, secondi: u32) {
    glib::timeout_add_seconds_local_once(secondi, move || accogli(&percorso));
}

/// Un file nuovo del desktop va nel riquadro dei file nuovi, se ce n'è uno.
fn accogli(percorso: &Path) {
    let nome = percorso.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    // Nascosti, a metà (download, salvataggi) o rimessi lì da Stiva: restano dove sono.
    const A_META: &[&str] = &[".part", ".crdownload", ".tmp", ".download", ".partial", "~"];
    if nome.starts_with('.')
        || A_META.iter().any(|f| nome.ends_with(f))
        || RIMESSI.with_borrow(|r| r.contains(percorso))
        || percorso.symlink_metadata().is_err()
        || percorso.parent() != scrivania().as_deref()
    {
        return;
    }
    let Some(numero) = impostazioni().nuovi() else { return };
    let riquadro = aperti().into_iter().find(|r| r.numero == numero && !r.voci.borrow().dischi());
    if let Some(r) = riquadro {
        r.aggiungi([gio::File::for_path(percorso).uri().to_string()]);
    }
}

/// La finestra delle informazioni.
pub fn informazioni(app: &gtk::Application) {
    let finestra = gtk::AboutDialog::builder()
        .application(app)
        .program_name("Stiva")
        .logo_icon_name("io.github.andreae75.Stiva")
        .version(env!("CARGO_PKG_VERSION"))
        .comments("Riquadri sul desktop per tenere in ordine file, dischi e programmi.")
        .website("https://github.com/andreae75/stiva")
        .license_type(gtk::License::MitX11)
        .authors(["andreae75"])
        .build();
    finestra.present();
}

/// Un riquadro in più, vuoto.
fn nuovo(app: &gtk::Application) {
    let numero = numeri(&cartella_riquadri()).last().map_or(1, |n| n + 1);
    let mut voci = Voci::leggi(file_riquadro(numero));
    voci.rinomina(&format!("Riquadro {numero}"));
    match voci.salva() {
        Ok(()) => crea(app, numero),
        Err(e) => eprintln!("Stiva non riesce a creare il riquadro: {e}"),
    }
}

fn crea(app: &gtk::Application, numero: u32) {
    let griglia = gtk::FlowBox::builder()
        .selection_mode(gtk::SelectionMode::Single)
        .activate_on_single_click(false)
        .homogeneous(true)
        .min_children_per_line(2)
        .max_children_per_line(12)
        .valign(gtk::Align::Start)
        .build();
    let vuoto = gtk::Label::builder()
        .justify(gtk::Justification::Center)
        .build();
    let pagine = gtk::Stack::builder().vexpand(true).build();
    pagine.add_named(&vuoto, Some("vuoto"));
    pagine.add_named(&scorre(&griglia), Some("voci"));

    let riquadro = Rc::new(Riquadro {
        numero,
        voci: RefCell::new(Voci::leggi(file_riquadro(numero))),
        griglia,
        pagine,
        vuoto,
        piu: bottone("list-add-symbolic"),
        vista: bottone("view-grid-symbolic"),
        corpo: gtk::Box::new(gtk::Orientation::Vertical, 0),
    });
    RIQUADRI.with_borrow_mut(|r| {
        r.retain(|w| w.strong_count() > 0);
        r.push(Rc::downgrade(&riquadro));
    });

    // Dischi e programmi da aggiungere: un campo per cercare e l'elenco.
    let cerca = gtk::SearchEntry::builder().placeholder_text("Cerca un disco o un programma").build();
    let lista = gtk::ListBox::new();
    let scelta = gtk::Box::new(gtk::Orientation::Vertical, 4);
    scelta.append(&cerca);
    scelta.append(&scorre(&lista));
    riquadro.pagine.add_named(&scelta, Some("aggiungi"));

    // Si rilegge ogni volta che si apre: i dischi vanno e vengono.
    let scelte: Rc<RefCell<Vec<Scelta>>> = Rc::default();
    {
        let scelte = scelte.clone();
        let cerca = cerca.clone();
        lista.set_filter_func(move |riga| {
            let testo = cerca.text().to_lowercase();
            scelte.borrow().get(riga.index() as usize).is_some_and(|s| s.0.to_lowercase().contains(&testo))
        });
    }
    cerca.connect_search_changed({
        let lista = lista.clone();
        move |_| lista.invalidate_filter()
    });
    lista.connect_row_activated({
        let riquadro = riquadro.clone();
        let scelte = scelte.clone();
        move |_, riga| {
            let uri = scelte.borrow().get(riga.index() as usize).map(|s| s.1.clone());
            if let Some(uri) = uri {
                riquadro.aggiungi([uri]);
            }
        }
    });
    cerca.connect_stop_search({
        let riquadro = riquadro.clone();
        move |_| riquadro.mostra()
    });

    let piu = riquadro.piu.clone();
    piu.connect_clicked({
        let riquadro = riquadro.clone();
        let lista = lista.clone();
        move |_| {
            if riquadro.pagine.visible_child_name().as_deref() == Some("aggiungi") {
                riquadro.mostra();
            } else {
                let mut nuove = dischi();
                nuove.extend(programmi());
                lista.remove_all();
                // Le scelte prima delle righe: il filtro le consulta mentre si aggiungono.
                scelte.replace(nuove);
                for (nome, _, icona) in scelte.borrow().iter() {
                    let riga = gtk::Box::new(gtk::Orientation::Horizontal, 8);
                    riga.append(&immagine(icona.as_ref(), 24));
                    riga.append(&etichetta(nome));
                    lista.append(&riga);
                }
                cerca.set_text("");
                riquadro.pagine.set_visible_child_name("aggiungi");
                cerca.grab_focus();
            }
        }
    });

    riquadro.griglia.connect_child_activated({
        let riquadro = riquadro.clone();
        move |_, figlio| {
            let uri = riquadro.visibili().get(figlio.index() as usize).cloned();
            if let Some(uri) = uri {
                avvia(&uri);
            }
        }
    });

    // La testata: il nome (o il campo per cambiarlo) e i bottoni.
    let titolo = etichetta(riquadro.voci.borrow().titolo());
    let campo = gtk::Entry::new();
    let nome = gtk::Stack::builder().hexpand(true).hhomogeneous(false).build();
    nome.add_named(&titolo, Some("titolo"));
    nome.add_named(&campo, Some("campo"));

    let rinomina = bottone("document-edit-symbolic");
    rinomina.add_css_class("stiva-rado");
    rinomina.connect_clicked({
        let riquadro = riquadro.clone();
        let (nome, campo) = (nome.clone(), campo.clone());
        move |_| {
            campo.set_text(riquadro.voci.borrow().titolo());
            nome.set_visible_child_name("campo");
            campo.grab_focus();
        }
    });
    campo.connect_activate({
        let riquadro = riquadro.clone();
        let (nome, titolo) = (nome.clone(), titolo.clone());
        move |campo| {
            riquadro.voci.borrow_mut().rinomina(&campo.text());
            riquadro.salva();
            titolo.set_label(riquadro.voci.borrow().titolo());
            nome.set_visible_child_name("titolo");
        }
    });

    let altro = bottone("window-new-symbolic");
    altro.add_css_class("stiva-rado");
    altro.connect_clicked({
        let app = app.clone();
        move |_| nuovo(&app)
    });

    // Il riquadro dei dischi mostra da solo quelli montati.
    let disco = bottone("drive-harddisk-symbolic");
    disco.add_css_class("stiva-rado");
    disco.connect_clicked({
        let riquadro = riquadro.clone();
        move |_| {
            let si = !riquadro.voci.borrow().dischi();
            riquadro.voci.borrow_mut().imposta_dischi(si);
            riquadro.salva();
            riquadro.mostra();
        }
    });

    // Griglia, elenco, dettagli: un clic passa alla vista dopo.
    let vista = riquadro.vista.clone();
    vista.add_css_class("stiva-rado");
    vista.connect_clicked({
        let riquadro = riquadro.clone();
        move |_| {
            let dopo = riquadro.voci.borrow().vista().seguente();
            riquadro.voci.borrow_mut().imposta_vista(dopo);
            riquadro.salva();
            riquadro.mostra();
        }
    });

    // Due clic: il primo chiede conferma, andarsene con il puntatore la ritira.
    let elimina = bottone("user-trash-symbolic");
    elimina.add_css_class("stiva-rado");

    let testata = gtk::Box::new(gtk::Orientation::Horizontal, 4);
    testata.add_css_class("stiva-testata");
    testata.append(&nome);
    testata.append(&rinomina);
    testata.append(&vista);
    testata.append(&disco);
    testata.append(&elimina);
    testata.append(&altro);
    testata.append(&piu);

    let corpo = riquadro.corpo.clone();
    corpo.add_css_class("stiva-riquadro");
    riquadro.colora(&impostazioni());
    corpo.set_size_request(230, 150);
    // Solo la testata fa da maniglia: su Wayland solo il compositore può spostare.
    corpo.append(&gtk::WindowHandle::builder().child(&testata).build());
    corpo.append(&riquadro.pagine);

    let lascia = gtk::DropTarget::new(gdk::FileList::static_type(), gdk::DragAction::COPY);
    lascia.connect_drop({
        let riquadro = riquadro.clone();
        move |_, valore, _, _| match valore.get::<gdk::FileList>() {
            Ok(_) if riquadro.voci.borrow().dischi() => false,
            Ok(file) => {
                riquadro.aggiungi(file.files().iter().map(|f| f.uri().to_string()));
                true
            }
            Err(_) => false,
        }
    });
    corpo.add_controller(lascia);

    // Una voce che arriva da un altro riquadro.
    let da_riquadro = gtk::DropTarget::new(String::static_type(), gdk::DragAction::MOVE);
    da_riquadro.connect_drop({
        let riquadro = riquadro.clone();
        move |_, valore, _, _| {
            let Some((origine, uri)) = valore
                .get::<String>()
                .ok()
                .and_then(|t| t.strip_prefix(PREFISSO).and_then(|r| r.split_once('\n')).map(|(n, u)| (n.to_string(), u.to_string())))
            else {
                return false;
            };
            if origine == riquadro.numero.to_string() || riquadro.voci.borrow().dischi() {
                return false;
            }
            riquadro.voci.borrow_mut().aggiungi(&uri);
            riquadro.salva();
            riquadro.mostra();
            true
        }
    });
    corpo.add_controller(da_riquadro);

    // L'angolo in basso a destra ridimensiona.
    let angolo = gtk::Image::from_icon_name("list-drag-handle-symbolic");
    angolo.add_css_class("stiva-angolo");
    angolo.set_halign(gtk::Align::End);
    angolo.set_valign(gtk::Align::End);
    angolo.set_cursor_from_name(Some("se-resize"));
    let insieme = gtk::Overlay::new();
    insieme.set_child(Some(&corpo));
    insieme.add_overlay(&angolo);

    let finestra = gtk::ApplicationWindow::builder()
        .application(app)
        // L'estensione riconosce il riquadro dal numero nel titolo.
        .title(format!("Stiva {numero}"))
        .decorated(false)
        .default_width(340)
        .default_height(240)
        .child(&insieme)
        .build();
    finestra.add_css_class("stiva");

    let tira = gtk::GestureDrag::new();
    tira.connect_drag_begin({
        let finestra = finestra.clone();
        move |gesto, _, _| {
            let superficie = finestra.surface().and_downcast::<gdk::Toplevel>();
            if let (Some(s), Some(dispositivo)) = (superficie, gesto.current_event_device()) {
                gesto.set_state(gtk::EventSequenceState::Claimed);
                let (x, y) = gesto.current_event().and_then(|e| e.position()).unwrap_or_default();
                s.begin_resize(
                    gdk::SurfaceEdge::SouthEast,
                    Some(&dispositivo),
                    gesto.current_button() as i32,
                    x,
                    y,
                    gesto.current_event_time(),
                );
            }
        }
    });
    angolo.add_controller(tira);

    elimina.connect_clicked({
        let riquadro = riquadro.clone();
        let finestra = finestra.clone();
        move |b| {
            // L'ultimo riquadro resta: senza, non si saprebbe come rifarne uno.
            if numeri(&cartella_riquadri()).len() < 2 {
                b.set_label("È l'unico");
            } else if !b.has_css_class("destructive-action") {
                b.set_label("Eliminare?");
                b.add_css_class("destructive-action");
            } else if riquadro.elimina() {
                finestra.destroy();
            }
        }
    });
    let via = gtk::EventControllerMotion::new();
    via.connect_leave({
        let elimina = elimina.clone();
        move |_| {
            elimina.set_icon_name("user-trash-symbolic");
            elimina.remove_css_class("destructive-action");
        }
    });
    elimina.add_controller(via);

    // I dischi vanno e vengono: il riquadro dei dischi si aggiorna da solo.
    let monitor = gio::VolumeMonitor::get();
    let debole = Rc::downgrade(&riquadro);
    let aggiorna = move || {
        if let Some(r) = debole.upgrade()
            && r.voci.borrow().dischi()
        {
            r.mostra();
        }
    };
    let (f1, f2, f3) = (aggiorna.clone(), aggiorna.clone(), aggiorna);
    monitor.connect_mount_added(move |_, _| f1());
    monitor.connect_mount_removed(move |_, _| f2());
    monitor.connect_mount_changed(move |_, _| f3());

    riquadro.mostra();
    finestra.present();
}

impl Riquadro {
    fn aggiungi(self: &Rc<Self>, uri: impl IntoIterator<Item = String>) {
        for u in uri {
            // Dal desktop il file si sposta in ~/Stiva, se no si vedrebbe due volte.
            let file = gio::File::for_uri(&u);
            let dal_desktop = file.path().filter(|p| scrivania().is_some_and(|s| p.parent() == Some(&s)));
            let nuovo = dal_desktop.and_then(|p| match sposta(&p, &deposito()) {
                Ok(arrivo) => Some(gio::File::for_path(arrivo).uri().to_string()),
                Err(e) => {
                    eprintln!("Stiva non riesce a spostare {}: {e}", p.display());
                    None
                }
            });
            let mut voci = self.voci.borrow_mut();
            match nuovo {
                Some(n) => {
                    voci.sostituisci(&u, &n);
                    voci.aggiungi(&n);
                }
                None => {
                    voci.aggiungi(&u);
                }
            }
        }
        self.salva();
        self.mostra();
    }

    /// Toglie il riquadro. Prima i file spostati tornano sul desktop; se uno non torna, resta.
    fn elimina(self: &Rc<Self>) -> bool {
        let elenco = self.voci.borrow().elenco().to_vec();
        for uri in &elenco {
            if !self.togli(uri) {
                self.mostra();
                return false;
            }
        }
        for file in [file_riquadro(self.numero), cartella().join("posizioni").join(self.numero.to_string())] {
            match std::fs::remove_file(&file) {
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                    eprintln!("Stiva non riesce a togliere {}: {e}", file.display());
                }
                _ => {}
            }
        }
        true
    }

    /// Toglie una voce. Quello che era stato spostato torna sul desktop; se non riesce, resta.
    fn togli(&self, uri: &str) -> bool {
        let spostato = gio::File::for_uri(uri).path().filter(|p| p.parent() == Some(&deposito()));
        if let (Some(p), Some(s)) = (spostato, scrivania())
            && p.symlink_metadata().is_ok()
        {
            match sposta(&p, &s) {
                // Torna sul desktop: non è un file nuovo da riprendere.
                Ok(arrivo) => {
                    RIMESSI.with_borrow_mut(|r| r.insert(arrivo.clone()));
                    glib::timeout_add_seconds_local_once(10, move || {
                        RIMESSI.with_borrow_mut(|r| r.remove(&arrivo));
                    });
                }
                Err(e) => {
                    eprintln!("Stiva non riesce a rimettere {} sul desktop: {e}", p.display());
                    return false;
                }
            }
        }
        self.voci.borrow_mut().togli(uri);
        self.salva();
        true
    }

    /// Il colore scelto nella Plancia per questo riquadro.
    fn colora(&self, imp: &Impostazioni) {
        for c in COLORI {
            self.corpo.remove_css_class(&format!("stiva-{c}"));
        }
        self.corpo.add_css_class(&format!("stiva-{}", imp.colore(self.numero)));
    }

    fn salva(&self) {
        if let Err(e) = self.voci.borrow().salva() {
            eprintln!("Stiva non riesce a salvare: {e}");
        }
    }

    /// Quello che si vede: i dischi montati, oppure le voci del riquadro.
    fn visibili(&self) -> Vec<String> {
        let voci = self.voci.borrow();
        if voci.dischi() {
            dischi().into_iter().map(|d| d.1).collect()
        } else {
            voci.elenco().to_vec()
        }
    }

    /// Ridisegna le voci.
    fn mostra(self: &Rc<Self>) {
        let dischi = self.voci.borrow().dischi();
        self.piu.set_visible(!dischi);
        self.vuoto.set_label(if dischi {
            "Nessun disco montato."
        } else {
            "Trascina qui file e cartelle.\nPer dischi e programmi premi +."
        });
        let vista = self.voci.borrow().vista();
        self.vista.set_icon_name(match vista {
            Vista::Griglia => "view-grid-symbolic",
            Vista::Elenco => "view-list-bullet-symbolic",
            Vista::Dettagli => "view-list-symbolic",
        });
        // A griglia più voci per riga; nelle altre viste una riga per voce.
        let righe = vista != Vista::Griglia;
        self.griglia.set_min_children_per_line(if righe { 1 } else { 2 });
        self.griglia.set_max_children_per_line(if righe { 1 } else { 12 });
        if righe {
            self.griglia.add_css_class("stiva-righe");
        } else {
            self.griglia.remove_css_class("stiva-righe");
        }
        self.griglia.remove_all();
        let elenco = self.visibili();
        for uri in &elenco {
            self.griglia.append(&self.casella(uri, !dischi, vista));
        }
        self.pagine.set_visible_child_name(if elenco.is_empty() { "vuoto" } else { "voci" });
    }

    fn casella(self: &Rc<Self>, uri: &str, si_toglie: bool, vista: Vista) -> gtk::Overlay {
        let (nome, icona) = descrivi(uri);
        let testo = etichetta(&nome);
        let dentro = match vista {
            Vista::Griglia => {
                testo.set_xalign(0.5);
                testo.set_justify(gtk::Justification::Center);
                testo.set_wrap(true);
                testo.set_wrap_mode(pango::WrapMode::WordChar);
                testo.set_lines(2);
                testo.set_width_chars(9);
                testo.set_max_width_chars(9);
                let dentro = gtk::Box::new(gtk::Orientation::Vertical, 4);
                dentro.append(&immagine(icona.as_ref(), 48));
                dentro.append(&testo);
                dentro
            }
            Vista::Elenco => {
                let dentro = gtk::Box::new(gtk::Orientation::Horizontal, 8);
                dentro.append(&immagine(icona.as_ref(), 24));
                dentro.append(&testo);
                dentro
            }
            Vista::Dettagli => {
                let sotto = etichetta(&dettagli(uri));
                sotto.add_css_class("stiva-sotto");
                let testi = gtk::Box::new(gtk::Orientation::Vertical, 0);
                testi.set_valign(gtk::Align::Center);
                testi.append(&testo);
                testi.append(&sotto);
                let dentro = gtk::Box::new(gtk::Orientation::Horizontal, 8);
                dentro.append(&immagine(icona.as_ref(), 32));
                dentro.append(&testi);
                dentro
            }
        };
        // Lo spazio per la × a destra, che nelle righe sta sopra la fine del nome.
        if vista != Vista::Griglia && si_toglie {
            dentro.set_margin_end(22);
        }

        let togli = gtk::Button::from_icon_name("window-close-symbolic");
        togli.add_css_class("circular");
        togli.add_css_class("stiva-togli");
        togli.set_halign(gtk::Align::End);
        togli.set_valign(if vista == Vista::Griglia { gtk::Align::Start } else { gtk::Align::Center });
        let riquadro = self.clone();
        let uri = uri.to_string();
        let uri_togli = uri.clone();
        togli.connect_clicked(move |_| {
            let riquadro = riquadro.clone();
            let uri = uri_togli.clone();
            // Dopo il clic: non si distrugge il bottone mentre lo si sta premendo.
            glib::idle_add_local_once(move || {
                riquadro.togli(&uri);
                riquadro.mostra();
            });
        });

        let casella = gtk::Overlay::new();
        casella.set_child(Some(&dentro));
        if si_toglie {
            // Una voce si trascina in un altro riquadro: parte come testo nostro, non come file,
            // così Files e le altre applicazioni non la prendono né la cancellano.
            let dato = format!("{PREFISSO}{}\n{uri}", self.numero);
            let tira = gtk::DragSource::new();
            tira.set_actions(gdk::DragAction::MOVE);
            tira.set_content(Some(&gdk::ContentProvider::for_value(&dato.to_value())));
            tira.connect_drag_end({
                let riquadro = self.clone();
                let uri = uri.clone();
                move |_, _, spostata| {
                    if spostata {
                        let riquadro = riquadro.clone();
                        let uri = uri.clone();
                        glib::idle_add_local_once(move || {
                            riquadro.voci.borrow_mut().togli(&uri);
                            riquadro.salva();
                            riquadro.mostra();
                        });
                    }
                }
            });
            casella.add_controller(tira);
        }
        if si_toglie {
            casella.add_overlay(&togli);
        }
        casella
    }
}

fn scrivania() -> Option<PathBuf> {
    glib::user_special_dir(glib::UserDirectory::Desktop)
}

/// Dove vanno i file presi dal desktop.
fn deposito() -> PathBuf {
    glib::home_dir().join("Stiva")
}

fn cartella() -> PathBuf {
    glib::user_config_dir().join("stiva")
}

fn cartella_riquadri() -> PathBuf {
    cartella().join("riquadri")
}

fn file_riquadro(numero: u32) -> PathBuf {
    cartella_riquadri().join(numero.to_string())
}

fn bottone(icona: &str) -> gtk::Button {
    let b = gtk::Button::from_icon_name(icona);
    b.add_css_class("flat");
    b
}

fn scorre(figlio: &impl IsA<gtk::Widget>) -> gtk::ScrolledWindow {
    gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .vexpand(true)
        .child(figlio)
        .build()
}

fn etichetta(testo: &str) -> gtk::Label {
    gtk::Label::builder()
        .label(testo)
        .xalign(0.0)
        .ellipsize(pango::EllipsizeMode::End)
        .build()
}

fn immagine(icona: Option<&gio::Icon>, lato: i32) -> gtk::Image {
    let immagine = match icona {
        Some(i) => gtk::Image::from_gicon(i),
        None => gtk::Image::from_icon_name("dialog-question"),
    };
    immagine.set_pixel_size(lato);
    immagine
}

/// Il programma descritto da un file `.desktop`, se l'indirizzo è uno di quelli.
fn programma(file: &gio::File) -> Option<gio_unix::DesktopAppInfo> {
    let percorso = file.path()?;
    (percorso.extension()? == "desktop").then(|| gio_unix::DesktopAppInfo::from_filename(percorso))?
}

/// Nome e icona di una voce; se il file non c'è più resta il suo nome, per poterlo togliere.
fn descrivi(uri: &str) -> (String, Option<gio::Icon>) {
    if let Some((nome, _, icona)) = dischi().into_iter().find(|d| d.1 == uri) {
        return (nome, icona);
    }
    let file = gio::File::for_uri(uri);
    if let Some(p) = programma(&file) {
        return (p.name().to_string(), p.icon());
    }
    let info = file.query_info(
        "standard::display-name,standard::icon",
        gio::FileQueryInfoFlags::NONE,
        gio::Cancellable::NONE,
    );
    match info {
        Ok(i) => (i.display_name().to_string(), i.icon()),
        Err(_) => {
            let nome = file.basename().map(|n| n.to_string_lossy().into_owned());
            (nome.unwrap_or_else(|| uri.to_string()), None)
        }
    }
}

/// La riga sotto il nome nella vista a dettagli: per un file tipo, dimensione e data,
/// per un disco lo spazio libero, per un programma la sua descrizione.
fn dettagli(uri: &str) -> String {
    let file = gio::File::for_uri(uri);
    if dischi().iter().any(|d| d.1 == uri) {
        let info = file.query_filesystem_info("filesystem::size,filesystem::free", gio::Cancellable::NONE);
        return match info {
            Ok(i) if i.has_attribute("filesystem::size") => format!(
                "{} liberi su {}",
                glib::format_size(i.attribute_uint64("filesystem::free")),
                glib::format_size(i.attribute_uint64("filesystem::size"))
            ),
            _ => "Disco".to_string(),
        };
    }
    if let Some(p) = programma(&file) {
        return p.description().map_or_else(|| "Programma".to_string(), |d| d.to_string());
    }
    let info = file.query_info(
        "standard::content-type,standard::type,standard::size,time::modified",
        gio::FileQueryInfoFlags::NONE,
        gio::Cancellable::NONE,
    );
    let Ok(info) = info else {
        return "Non c'è più".to_string();
    };
    let mut parti = Vec::new();
    if info.file_type() == gio::FileType::Directory {
        parti.push("Cartella".to_string());
    } else {
        if let Some(tipo) = info.content_type() {
            parti.push(gio::content_type_get_description(&tipo).to_string());
        }
        parti.push(glib::format_size(info.size().max(0) as u64).to_string());
    }
    if let Some(data) = info.modification_date_time().and_then(|d| d.to_local().ok()).and_then(|d| d.format("%d/%m/%Y %H:%M").ok()) {
        parti.push(data.to_string());
    }
    parti.join(" · ")
}

/// I dischi e le cartelle di rete montati adesso, come li mostra File.
fn dischi() -> Vec<Scelta> {
    let mut elenco: Vec<Scelta> = gio::VolumeMonitor::get()
        .mounts()
        .into_iter()
        .filter(|m| !m.is_shadowed())
        .map(|m| (m.name().to_string(), m.root().uri().to_string(), Some(m.icon())))
        .collect();
    elenco.sort_by_key(|d| d.0.to_lowercase());
    elenco
}

/// I programmi installati che si vedrebbero nella griglia di GNOME, in ordine di nome.
fn programmi() -> Vec<Scelta> {
    let mut elenco: Vec<_> = gio::AppInfo::all()
        .into_iter()
        .filter(|a| a.should_show())
        .filter_map(|a| {
            let file = a.downcast_ref::<gio_unix::DesktopAppInfo>()?.filename()?;
            let uri = gio::File::for_path(file).uri().to_string();
            Some((a.name().to_string(), uri, a.icon()))
        })
        .collect();
    elenco.sort_by_key(|p| p.0.to_lowercase());
    elenco
}

fn avvia(uri: &str) {
    let Some(schermo) = gdk::Display::default() else {
        return;
    };
    let contesto = schermo.app_launch_context();
    // Sono variabili di Stiva: chi parte da qui non le deve ereditare.
    contesto.unsetenv("GDK_DEBUG");
    contesto.unsetenv("WAYLAND_SOCKET");
    let esito = match programma(&gio::File::for_uri(uri)) {
        Some(p) => p.launch(&[], Some(&contesto)),
        None => gio::AppInfo::launch_default_for_uri(uri, Some(&contesto)),
    };
    if let Err(e) = esito {
        eprintln!("Stiva non riesce ad aprire {uri}: {e}");
    }
}

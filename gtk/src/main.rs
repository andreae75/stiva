//! Stiva: riquadri sul desktop. A tenerli dietro le finestre è l'estensione di GNOME
//! in `estensione/`; `stiva <comando>` li cambia dal terminale.

mod comandi;
mod finestra;
mod impostazioni;
mod ricerca;
mod voci;

fn main() -> gtk::glib::ExitCode {
    use gtk::prelude::*;

    let argomenti: Vec<String> = std::env::args().skip(1).collect();
    // Un primo argomento che non è un'opzione è un comando (anche sbagliato: lo dice lui).
    if argomenti.first().is_some_and(|a| comandi::COMANDI.contains(&a.as_str()) || !a.starts_with('-')) {
        return gtk::glib::ExitCode::from(comandi::esegui(&argomenti) as u8);
    }

    // Lanciata dall'estensione appena si entra, GTK aspetterebbe i portali per 25 secondi
    // l'uno (non sono ancora pronti) e il riquadro comparirebbe minuti dopo. Non servono.
    // SAFETY: si è ancora all'inizio di `main`, non ci sono altri thread.
    unsafe { std::env::set_var("GDK_DEBUG", "no-portals") };

    // `stiva --info`: solo la finestra delle informazioni, lanciata dall'icona nella barra.
    // È un'altra copia, con un nome suo, per non essere scambiata per Stiva già aperta.
    if std::env::args().any(|a| a == "--info") {
        let app = gtk::Application::builder()
            .application_id("io.github.andreae75.Stiva.Info")
            .flags(gtk::gio::ApplicationFlags::NON_UNIQUE)
            .build();
        app.connect_activate(finestra::informazioni);
        return app.run_with_args(&["stiva"]);
    }

    // Una copia sola: aprirla di nuovo (da Plancia, dal menu) non deve fare altri riquadri.
    let app = gtk::Application::builder().application_id("io.github.andreae75.Stiva").build();
    app.connect_activate(finestra::apri);
    // `stiva importa` chiede alla copia aperta di riaprire i riquadri dai file.
    let ricarica = gtk::gio::SimpleAction::new("ricarica", None);
    ricarica.connect_activate({
        let app = app.downgrade();
        move |_, _| {
            if let Some(app) = app.upgrade() {
                finestra::ricarica(&app);
            }
        }
    });
    app.add_action(&ricarica);
    app.run()
}

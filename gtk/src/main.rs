//! Stiva: riquadri sul desktop. Questa è la prova con un riquadro solo;
//! a tenerlo dietro le finestre è l'estensione di GNOME in `estensione/`.

mod finestra;
mod voci;

fn main() -> gtk::glib::ExitCode {
    use gtk::prelude::*;

    // Lanciata dall'estensione appena si entra, GTK aspetterebbe i portali per 25 secondi
    // l'uno (non sono ancora pronti) e il riquadro comparirebbe minuti dopo. Non servono.
    // SAFETY: si è ancora all'inizio di `main`, non ci sono altri thread.
    unsafe { std::env::set_var("GDK_DEBUG", "no-portals") };

    let app = gtk::Application::builder()
        .application_id("io.github.andreae75.Stiva")
        .flags(gtk::gio::ApplicationFlags::NON_UNIQUE)
        .build();
    app.connect_activate(finestra::apri);
    app.run()
}

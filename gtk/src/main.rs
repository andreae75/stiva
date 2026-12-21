//! Stiva: riquadri sul desktop. Questa è la prova con un riquadro solo;
//! a tenerlo dietro le finestre è l'estensione di GNOME in `estensione/`.

mod finestra;
mod impostazioni;
mod voci;

fn main() -> gtk::glib::ExitCode {
    use gtk::prelude::*;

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
    app.run()
}

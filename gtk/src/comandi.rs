//! `stiva <comando>`: i riquadri dal terminale, anche per uno script o un assistente.
//! Cambia i file in `~/.config/stiva/`; Stiva, se è aperta, se ne accorge da sola.

use std::fs;
use std::path::{Path, PathBuf};

use gtk::gio;
use gtk::gio::prelude::*;
use gtk::glib;

use crate::impostazioni::{self, Impostazioni};
use crate::voci::{Vista, Voci, numeri, sposta};

const AIUTO: &str = "\
Uso: stiva [comando]

Senza comando apre i riquadri (di solito lo fa l'estensione di GNOME).

  elenco                         i riquadri, con numero, nome e voci
  nuovo NOME                     un riquadro nuovo
  rinomina N NOME                cambia il nome del riquadro N
  aggiungi N FILE…               mette file, cartelle o programmi (.desktop) nel riquadro N
  togli N FILE                   toglie una voce dal riquadro N
  vista N griglia|elenco|dettagli
  elimina N                      toglie il riquadro N (i suoi file tornano sul desktop)
  impostazioni                   le impostazioni (le stesse della Plancia)
  imposta CHIAVE VALORE          cambia un'impostazione; un valore vuoto (\"\") la toglie
  esporta FILE                   salva riquadri, posizioni e impostazioni in un file
  importa FILE                   li rimette come erano (prima salva una copia di adesso)
  ricarica                       riapre i riquadri dai file

Impostazioni: nuovi=N, blocca=true|false, e per il riquadro N
colore_N, trasparenza_N, icone_N, regole_N (come \"*.pdf, docx, image/*\"), cartella_N,
ricerca_N (riquadro intelligente, come \"dove=scaricati; giorni=7\" o \"dove=casa; oltre=1G\").";

/// I nomi dei comandi: un primo argomento che non è uno di questi va a GTK.
pub const COMANDI: &[&str] = &[
    "elenco", "nuovo", "rinomina", "aggiungi", "togli", "vista", "elimina", "impostazioni", "imposta",
    "esporta", "importa", "ricarica", "aiuto", "--help", "-h",
];

pub fn esegui(argomenti: &[String]) -> i32 {
    match fai(argomenti) {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("stiva: {e}");
            1
        }
    }
}

fn fai(a: &[String]) -> Result<(), String> {
    let arg = |i: usize| a.get(i).map(String::as_str).ok_or_else(|| format!("manca un argomento.\n\n{AIUTO}"));
    let numero = |i: usize| -> Result<u32, String> {
        let n: u32 = arg(i)?.parse().map_err(|_| format!("«{}» non è il numero di un riquadro", a[i]))?;
        if file_riquadro(n).exists() { Ok(n) } else { Err(format!("il riquadro {n} non c'è")) }
    };
    match arg(0)? {
        "aiuto" | "--help" | "-h" => println!("{AIUTO}"),
        "elenco" => elenco(),
        "nuovo" => {
            let n = numeri(&cartella_riquadri()).last().map_or(1, |n| n + 1);
            let mut voci = Voci::leggi(file_riquadro(n));
            voci.rinomina(&a[1..].join(" "));
            if voci.titolo() == "Stiva" {
                voci.rinomina(&format!("Riquadro {n}"));
            }
            voci.salva().map_err(errore)?;
            println!("{n}");
        }
        "rinomina" => {
            let n = numero(1)?;
            let mut voci = Voci::leggi(file_riquadro(n));
            voci.rinomina(&a[2..].join(" "));
            voci.salva().map_err(errore)?;
        }
        "aggiungi" => {
            let n = numero(1)?;
            let mut voci = Voci::leggi(file_riquadro(n));
            if voci.dischi() {
                return Err(format!("il riquadro {n} è quello dei dischi"));
            }
            for f in a.get(2..).filter(|f| !f.is_empty()).ok_or("manca il file da aggiungere")? {
                let mut file = gio::File::for_commandline_arg(f);
                if !file.query_exists(gio::Cancellable::NONE) {
                    return Err(format!("«{f}» non c'è"));
                }
                // Dal desktop il file va in ~/Stiva, come quando lo si trascina.
                if let (Some(p), Some(s)) = (file.path(), scrivania())
                    && p.parent() == Some(&s)
                {
                    file = gio::File::for_path(sposta(&p, &deposito()).map_err(errore)?);
                }
                voci.aggiungi(&file.uri());
            }
            voci.salva().map_err(errore)?;
        }
        "togli" => {
            let n = numero(1)?;
            let mut voci = Voci::leggi(file_riquadro(n));
            let cercato = arg(2)?;
            let uri = gio::File::for_commandline_arg(cercato).uri().to_string();
            let voce = voci
                .elenco()
                .iter()
                .find(|v| **v == uri || **v == cercato)
                .cloned()
                .ok_or_else(|| format!("nel riquadro {n} non c'è «{cercato}»"))?;
            rimetti(&voce)?;
            voci.togli(&voce);
            voci.salva().map_err(errore)?;
        }
        "vista" => {
            let n = numero(1)?;
            let vista = match arg(2)? {
                "griglia" => Vista::Griglia,
                "elenco" => Vista::Elenco,
                "dettagli" => Vista::Dettagli,
                altro => return Err(format!("«{altro}» non è una vista: griglia, elenco o dettagli")),
            };
            let mut voci = Voci::leggi(file_riquadro(n));
            voci.imposta_vista(vista);
            voci.salva().map_err(errore)?;
        }
        "elimina" => {
            let n = numero(1)?;
            if numeri(&cartella_riquadri()).len() < 2 {
                return Err("è l'unico riquadro: ne resta sempre almeno uno".into());
            }
            let voci = Voci::leggi(file_riquadro(n));
            for voce in voci.elenco() {
                rimetti(voce)?;
            }
            let _ = fs::remove_file(cartella().join("posizioni").join(n.to_string()));
            fs::remove_file(file_riquadro(n)).map_err(errore)?;
        }
        "impostazioni" => {
            for (chiave, valore) in Impostazioni::leggi(&file_impostazioni()).voci() {
                println!("{chiave}={valore}");
            }
        }
        "imposta" => {
            let chiave = arg(1)?;
            if chiave.is_empty() || chiave.contains(['=', '\n', '[']) {
                return Err(format!("«{chiave}» non è una chiave"));
            }
            impostazioni::scrivi(&file_impostazioni(), chiave, a.get(2..).unwrap_or_default().join(" ").trim())
                .map_err(errore)?;
        }
        "esporta" => {
            let file = PathBuf::from(arg(1)?);
            fs::write(&file, esportazione()).map_err(errore)?;
            println!("Salvato in {}", file.display());
        }
        "importa" => {
            let testo = fs::read_to_string(arg(1)?).map_err(errore)?;
            let parti = leggi_esportazione(&testo)?;
            // Prima una copia di com'è adesso, per poter tornare indietro.
            let copie = cartella().join("copie");
            fs::create_dir_all(&copie).map_err(errore)?;
            let secondi = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_secs());
            let copia = copie.join(format!("prima-di-importare-{secondi}.stiva"));
            fs::write(&copia, esportazione()).map_err(errore)?;
            for sotto in ["riquadri", "posizioni"] {
                for f in fs::read_dir(cartella().join(sotto)).into_iter().flatten().flatten() {
                    let _ = fs::remove_file(f.path());
                }
            }
            for (nome, contenuto) in parti {
                let percorso = cartella().join(&nome);
                if let Some(c) = percorso.parent() {
                    fs::create_dir_all(c).map_err(errore)?;
                }
                fs::write(percorso, contenuto).map_err(errore)?;
            }
            println!("Importato. Com'era prima: {}", copia.display());
            ricarica();
        }
        "ricarica" => ricarica(),
        altro => return Err(format!("non conosco il comando «{altro}».\n\n{AIUTO}")),
    }
    Ok(())
}

fn elenco() {
    let imp = Impostazioni::leggi(&file_impostazioni());
    for n in numeri(&cartella_riquadri()) {
        let voci = Voci::leggi(file_riquadro(n));
        let mut cosa = Vec::new();
        if voci.dischi() {
            cosa.push("dischi".to_string());
        }
        if let Some(r) = imp.ricerca(n) {
            cosa.push(format!("ricerca {r}"));
        }
        if let Some(c) = imp.cartella(n) {
            cosa.push(format!("cartella {}", c.display()));
        }
        if imp.nuovi() == Some(n) {
            cosa.push("file nuovi".to_string());
        }
        let regole = imp.regole(n);
        if !regole.is_empty() {
            cosa.push(format!("regole {}", regole.join(", ")));
        }
        let extra = if cosa.is_empty() { String::new() } else { format!("  ({})", cosa.join("; ")) };
        println!("{n}  {}{extra}", voci.titolo());
        for v in voci.elenco() {
            let f = gio::File::for_uri(v);
            println!("     {}", f.path().map_or_else(|| v.clone(), |p| p.display().to_string()));
        }
    }
}

/// Un file preso dal desktop (in ~/Stiva) torna sul desktop.
fn rimetti(uri: &str) -> Result<(), String> {
    let spostato = gio::File::for_uri(uri).path().filter(|p| p.parent() == Some(&deposito()));
    if let (Some(p), Some(s)) = (spostato, scrivania())
        && p.symlink_metadata().is_ok()
    {
        sposta(&p, &s).map_err(errore)?;
    }
    Ok(())
}

/// Le impostazioni, i riquadri e le posizioni in un testo solo.
fn esportazione() -> String {
    let mut testo = String::from("# Stiva: riquadri, posizioni e impostazioni\n");
    let mut aggiungi = |nome: String, percorso: &Path| {
        if let Ok(contenuto) = fs::read_to_string(percorso) {
            testo += &format!("=== {nome}\n{contenuto}");
            if !contenuto.ends_with('\n') {
                testo.push('\n');
            }
        }
    };
    aggiungi("impostazioni.ini".into(), &file_impostazioni());
    for n in numeri(&cartella_riquadri()) {
        aggiungi(format!("riquadri/{n}"), &file_riquadro(n));
        aggiungi(format!("posizioni/{n}"), &cartella().join("posizioni").join(n.to_string()));
    }
    testo
}

/// Le parti di un file esportato: solo nomi che Stiva conosce, almeno un riquadro.
fn leggi_esportazione(testo: &str) -> Result<Vec<(String, String)>, String> {
    let mut parti: Vec<(String, String)> = Vec::new();
    for riga in testo.lines() {
        if let Some(nome) = riga.strip_prefix("=== ") {
            let buono = nome == "impostazioni.ini"
                || ["riquadri/", "posizioni/"]
                    .iter()
                    .any(|p| nome.strip_prefix(p).is_some_and(|n| n.parse::<u32>().is_ok()));
            if !buono {
                return Err(format!("nel file c'è una parte che non conosco: «{nome}»"));
            }
            parti.push((nome.to_string(), String::new()));
        } else if let Some((_, contenuto)) = parti.last_mut() {
            contenuto.push_str(riga);
            contenuto.push('\n');
        }
    }
    if !parti.iter().any(|(n, _)| n.starts_with("riquadri/")) {
        return Err("il file non ha riquadri: non sembra un'esportazione di Stiva".into());
    }
    Ok(parti)
}

/// Se Stiva è aperta, le chiede di riaprire i riquadri dai file.
fn ricarica() {
    let app = gio::Application::new(Some("io.github.andreae75.Stiva"), gio::ApplicationFlags::empty());
    if app.register(gio::Cancellable::NONE).is_ok() && app.is_remote() {
        app.activate_action("ricarica", None);
        if let Some(c) = app.dbus_connection() {
            let _ = c.flush_sync(gio::Cancellable::NONE);
        }
    }
}

fn errore(e: impl std::fmt::Display) -> String {
    e.to_string()
}

fn scrivania() -> Option<PathBuf> {
    glib::user_special_dir(glib::UserDirectory::Desktop)
}

fn deposito() -> PathBuf {
    glib::home_dir().join("Stiva")
}

fn cartella() -> PathBuf {
    glib::user_config_dir().join("stiva")
}

fn file_impostazioni() -> PathBuf {
    cartella().join("impostazioni.ini")
}

fn cartella_riquadri() -> PathBuf {
    cartella().join("riquadri")
}

fn file_riquadro(n: u32) -> PathBuf {
    cartella_riquadri().join(n.to_string())
}

#[cfg(test)]
mod prove {
    use super::*;

    #[test]
    fn esportazione_si_rilegge() {
        let testo = "# Stiva\n=== impostazioni.ini\n[Stiva]\nnuovi=1\n=== riquadri/1\n# Uno\nfile:///a\n=== posizioni/1\n1 2 3 4\n";
        let parti = leggi_esportazione(testo).unwrap();
        assert_eq!(parti.len(), 3);
        assert_eq!(parti[1], ("riquadri/1".to_string(), "# Uno\nfile:///a\n".to_string()));
        assert!(leggi_esportazione("=== ../../.bashrc\nx\n").is_err());
        assert!(leggi_esportazione("=== impostazioni.ini\n[Stiva]\n").is_err());
    }

    #[test]
    fn ogni_comando_e_nell_aiuto() {
        for c in COMANDI.iter().filter(|c| !c.starts_with('-') && **c != "aiuto") {
            assert!(AIUTO.contains(&format!("  {c}")), "{c}");
        }
    }
}

//! I riquadri: un file ciascuno in `~/.config/stiva/riquadri/`, con il numero per nome.
//! La prima riga è `# nome`, poi un indirizzo per riga. Una riga `#! dischi` dice che
//! il riquadro è dei dischi: mostra quelli montati e non ha voci sue da cambiare.
//! Una riga `#! vista elenco` o `#! vista dettagli` dice come si vedono le voci;
//! senza, a griglia.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

pub struct Voci {
    file: PathBuf,
    titolo: String,
    elenco: Vec<String>,
    dischi: bool,
    vista: Vista,
}

/// Come si vedono le voci di un riquadro.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Vista {
    /// Icone grandi con il nome sotto.
    #[default]
    Griglia,
    /// Una riga per voce: icona piccola e nome.
    Elenco,
    /// Una riga per voce con tipo, dimensione e data.
    Dettagli,
}

impl Vista {
    /// La vista dopo questa, a giro.
    pub fn seguente(self) -> Self {
        match self {
            Vista::Griglia => Vista::Elenco,
            Vista::Elenco => Vista::Dettagli,
            Vista::Dettagli => Vista::Griglia,
        }
    }

    fn nome(self) -> Option<&'static str> {
        match self {
            Vista::Griglia => None,
            Vista::Elenco => Some("elenco"),
            Vista::Dettagli => Some("dettagli"),
        }
    }
}

impl Voci {
    pub fn leggi(file: PathBuf) -> Self {
        let testo = fs::read_to_string(&file).unwrap_or_default();
        let titolo = testo.lines().find_map(|r| r.strip_prefix("# ")).unwrap_or("Stiva").to_string();
        // Un indirizzo non comincia mai con '#'.
        let elenco = testo.lines().filter(|r| !r.is_empty() && !r.starts_with('#')).map(str::to_string).collect();
        let dischi = testo.lines().any(|r| r == "#! dischi");
        let vista = match testo.lines().find_map(|r| r.strip_prefix("#! vista ")) {
            Some("elenco") => Vista::Elenco,
            Some("dettagli") => Vista::Dettagli,
            _ => Vista::Griglia,
        };
        Voci { file, titolo, elenco, dischi, vista }
    }

    pub fn titolo(&self) -> &str {
        &self.titolo
    }

    /// Un nome vuoto non cambia niente.
    pub fn rinomina(&mut self, nome: &str) {
        let nome = nome.replace('\n', " ");
        if !nome.trim().is_empty() {
            self.titolo = nome.trim().to_string();
        }
    }

    pub fn dischi(&self) -> bool {
        self.dischi
    }

    pub fn imposta_dischi(&mut self, si: bool) {
        self.dischi = si;
    }

    pub fn vista(&self) -> Vista {
        self.vista
    }

    pub fn imposta_vista(&mut self, vista: Vista) {
        self.vista = vista;
    }

    pub fn elenco(&self) -> &[String] {
        &self.elenco
    }

    /// Falso se c'era già.
    pub fn aggiungi(&mut self, uri: &str) -> bool {
        let nuova = !uri.is_empty() && !uri.contains('\n') && !self.elenco.iter().any(|v| v == uri);
        if nuova {
            self.elenco.push(uri.to_string());
        }
        nuova
    }

    /// Una voce il cui file ha cambiato posto resta dov'era nel riquadro.
    pub fn sostituisci(&mut self, vecchio: &str, nuovo: &str) {
        if let Some(v) = self.elenco.iter_mut().find(|v| *v == vecchio) {
            *v = nuovo.to_string();
        }
    }

    pub fn togli(&mut self, uri: &str) {
        self.elenco.retain(|v| v != uri);
    }

    /// Il contenuto del file, come lo scrive `salva`.
    pub fn testo(&self) -> String {
        let voci: String = self.elenco.iter().map(|v| format!("{v}\n")).collect();
        let segno = if self.dischi { "#! dischi\n" } else { "" };
        let vista = self.vista.nome().map(|n| format!("#! vista {n}\n")).unwrap_or_default();
        format!("# {}\n{segno}{vista}{voci}", self.titolo)
    }

    /// Scrive su un file di passaggio e lo rinomina, per non lasciarne uno a metà.
    pub fn salva(&self) -> io::Result<()> {
        if let Some(cartella) = self.file.parent().filter(|c| !c.as_os_str().is_empty()) {
            fs::create_dir_all(cartella)?;
        }
        let nuovo = Path::new(&self.file).with_extension("nuovo");
        fs::write(&nuovo, self.testo())?;
        fs::rename(nuovo, &self.file)
    }
}

/// I numeri dei riquadri che ci sono, in ordine.
pub fn numeri(cartella: &Path) -> Vec<u32> {
    let mut numeri: Vec<u32> = fs::read_dir(cartella)
        .into_iter()
        .flatten()
        .filter_map(|f| f.ok()?.file_name().to_str()?.parse().ok())
        .collect();
    numeri.sort_unstable();
    numeri
}

/// Sposta un file o una cartella dentro `cartella`, senza mai coprire quello che c'è:
/// se il nome è preso diventa «nome (2).est». Restituisce dove è finito.
pub fn sposta(file: &Path, cartella: &Path) -> io::Result<PathBuf> {
    fs::create_dir_all(cartella)?;
    let arrivo = libero(file, cartella)?;
    fs::rename(file, &arrivo)?;
    Ok(arrivo)
}

/// Dove andrebbe `file` dentro `cartella` senza coprire niente: «nome (2).est» se il nome è preso.
pub fn libero(file: &Path, cartella: &Path) -> io::Result<PathBuf> {
    let nome = file.file_name().ok_or(io::ErrorKind::InvalidInput)?;
    let mut arrivo = cartella.join(nome);
    let base = Path::new(nome);
    let mut n = 1;
    while arrivo.symlink_metadata().is_ok() {
        n += 1;
        let mut nuovo = base.file_stem().unwrap_or(nome).to_os_string();
        nuovo.push(format!(" ({n})"));
        if let Some(est) = base.extension() {
            nuovo.push(".");
            nuovo.push(est);
        }
        arrivo = cartella.join(nuovo);
    }
    Ok(arrivo)
}

#[cfg(test)]
mod prove {
    use super::*;

    #[test]
    fn aggiunge_salva_rilegge_e_toglie() {
        let file = std::env::temp_dir().join(format!("stiva-prova-{}/voci", std::process::id()));
        let mut v = Voci::leggi(file.clone());
        assert!(v.elenco().is_empty());
        assert!(v.aggiungi("file:///tmp/a%20b"));
        assert!(!v.aggiungi("file:///tmp/a%20b"));
        assert!(v.aggiungi("file:///tmp/c"));
        v.salva().unwrap();
        let mut w = Voci::leggi(file.clone());
        assert_eq!(w.elenco(), ["file:///tmp/a%20b", "file:///tmp/c"]);
        w.togli("file:///tmp/a%20b");
        assert_eq!(w.titolo(), "Stiva");
        w.rinomina("  Lavoro ");
        w.rinomina("   ");
        w.salva().unwrap();
        let z = Voci::leggi(file.clone());
        assert_eq!((z.titolo(), z.elenco().len()), ("Lavoro", 1));
        assert!(numeri(file.parent().unwrap()).is_empty());
        assert_eq!(w.elenco(), ["file:///tmp/c"]);
        assert!(!z.dischi());
        w.imposta_dischi(true);
        w.salva().unwrap();
        let d = Voci::leggi(file.clone());
        assert_eq!((d.dischi(), d.titolo(), d.elenco().len()), (true, "Lavoro", 1));
        assert_eq!(d.vista(), Vista::Griglia);
        w.imposta_vista(Vista::Griglia.seguente().seguente());
        w.salva().unwrap();
        let e = Voci::leggi(file.clone());
        assert_eq!((e.vista(), e.dischi(), e.elenco().len()), (Vista::Dettagli, true, 1));
        assert_eq!(Vista::Dettagli.seguente(), Vista::Griglia);
        fs::remove_dir_all(file.parent().unwrap()).unwrap();
    }

    #[test]
    fn sposta_senza_coprire() {
        let base = std::env::temp_dir().join(format!("stiva-sposta-{}", std::process::id()));
        let (scrivania, stiva) = (base.join("Desktop"), base.join("Stiva"));
        fs::create_dir_all(&scrivania).unwrap();
        fs::create_dir_all(&stiva).unwrap();
        fs::write(stiva.join("a.txt"), "vecchio").unwrap();
        fs::write(scrivania.join("a.txt"), "nuovo").unwrap();
        let arrivo = sposta(&scrivania.join("a.txt"), &stiva).unwrap();
        assert_eq!(arrivo, stiva.join("a (2).txt"));
        assert_eq!(fs::read_to_string(stiva.join("a.txt")).unwrap(), "vecchio");
        assert_eq!(fs::read_to_string(&arrivo).unwrap(), "nuovo");
        assert!(!scrivania.join("a.txt").exists());
        fs::remove_dir_all(base).unwrap();
    }
}

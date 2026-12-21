//! Le impostazioni che si cambiano dalla Plancia: `~/.config/stiva/impostazioni.ini`,
//! gruppo `[Stiva]`. Stiva le rilegge ogni volta che il file cambia, anche mentre è aperta.
//!
//! - `nuovi=<numero>`: il riquadro dove finiscono da soli i file nuovi del desktop
//!   (vuoto o assente: nessuno).
//! - `colore_<numero>=<colore>`: il colore di un riquadro (`scuro` se manca).

use std::fs;
use std::path::Path;

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Impostazioni {
    righe: Vec<(String, String)>,
}

impl Impostazioni {
    /// Le voci del gruppo `[Stiva]`; un file che non c'è vale come vuoto.
    pub fn leggi(file: &Path) -> Self {
        let testo = fs::read_to_string(file).unwrap_or_default();
        let mut nel_gruppo = false;
        let mut righe = Vec::new();
        for riga in testo.lines().map(str::trim) {
            if riga.starts_with('[') {
                nel_gruppo = riga == "[Stiva]";
            } else if nel_gruppo
                && !riga.starts_with('#')
                && let Some((chiave, valore)) = riga.split_once('=')
            {
                righe.push((chiave.trim().to_string(), valore.trim().to_string()));
            }
        }
        Impostazioni { righe }
    }

    fn valore(&self, chiave: &str) -> Option<&str> {
        self.righe.iter().rev().find(|(c, _)| c == chiave).map(|(_, v)| v.as_str())
    }

    /// Il riquadro dei file nuovi, se ce n'è uno.
    pub fn nuovi(&self) -> Option<u32> {
        self.valore("nuovi")?.parse().ok()
    }

    /// Il colore del riquadro `numero`, fra quelli che Stiva conosce.
    pub fn colore(&self, numero: u32) -> &'static str {
        let scelto = self.valore(&format!("colore_{numero}")).unwrap_or("");
        COLORI.iter().find(|c| **c == scelto).copied().unwrap_or("scuro")
    }
}

/// I colori che la Plancia offre; ognuno ha la sua classe CSS `stiva-<colore>`.
pub const COLORI: &[&str] = &["scuro", "grigio", "chiaro", "blu", "verde", "rosso", "arancione", "viola"];

#[cfg(test)]
mod prove {
    use super::*;

    #[test]
    fn legge_solo_il_gruppo_di_stiva() {
        let file = std::env::temp_dir().join(format!("stiva-ini-{}.ini", std::process::id()));
        fs::write(
            &file,
            "[Altro]\nnuovi=9\n[Stiva]\n# commento\nnuovi = 3\ncolore_1=blu\ncolore_2=fucsia\n",
        )
        .unwrap();
        let i = Impostazioni::leggi(&file);
        fs::remove_file(&file).unwrap();
        assert_eq!(i.nuovi(), Some(3));
        assert_eq!((i.colore(1), i.colore(2), i.colore(5)), ("blu", "scuro", "scuro"));
        let vuoto = Impostazioni::leggi(Path::new("/non/esiste"));
        assert_eq!((vuoto.nuovi(), vuoto.colore(1)), (None, "scuro"));
    }
}

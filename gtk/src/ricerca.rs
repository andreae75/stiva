//! Il riquadro intelligente: mostra i file che rispondono a una ricerca salvata, e i file
//! restano dove sono. La ricerca sta nelle impostazioni come `ricerca_<n>`, in parti
//! `chiave=valore` separate da `;`:
//!
//! - `dove=scaricati` (o `casa`, `documenti`, `immagini`, `musica`, `video`, `desktop`,
//!   o un percorso come `~/Lavoro`; più posti separati da virgole). Senza: la cartella di casa.
//! - `giorni=7`: cambiati negli ultimi 7 giorni.
//! - `oltre=1G`: grandi almeno così (K, M, G, T: migliaia, come li mostra File).
//! - `regole=*.pdf, image/*`: come le regole dei riquadri.
//! - `sottocartelle=no`: solo i file direttamente nei posti indicati.
//!
//! Esempio: `dove=scaricati; giorni=7`.

use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use gtk::{gio, glib};

use crate::impostazioni::risponde;

/// Al massimo tanti file nel riquadro, i più recenti.
const MASSIMO: usize = 300;
/// Quante cartelle sotto quella di partenza, e quante voci guardare in tutto.
const PROFONDITA: usize = 8;
const VOCI_MASSIME: usize = 400_000;

#[derive(Debug, PartialEq)]
pub struct Ricerca {
    pub dove: Vec<PathBuf>,
    pub giorni: Option<u64>,
    pub oltre: Option<u64>,
    pub regole: Vec<String>,
    pub sottocartelle: bool,
}

impl Ricerca {
    pub fn leggi(testo: &str) -> Result<Self, String> {
        let mut r = Ricerca { dove: Vec::new(), giorni: None, oltre: None, regole: Vec::new(), sottocartelle: true };
        for parte in testo.split(';').map(str::trim).filter(|p| !p.is_empty()) {
            let (chiave, valore) = parte.split_once('=').ok_or_else(|| format!("«{parte}» non è chiave=valore"))?;
            let valore = valore.trim();
            match chiave.trim() {
                "dove" => {
                    for posto in valore.split(',').map(str::trim).filter(|p| !p.is_empty()) {
                        r.dove.push(posto_di(posto).ok_or_else(|| format!("non trovo «{posto}»"))?);
                    }
                }
                "giorni" => r.giorni = Some(valore.parse().map_err(|_| format!("«{valore}» non è un numero di giorni"))?),
                "oltre" => r.oltre = Some(grandezza(valore).ok_or_else(|| format!("«{valore}» non è una grandezza, come 1G"))?),
                "regole" => {
                    r.regole = valore
                        .split([',', ' '])
                        .map(|x| x.trim().to_lowercase())
                        .filter(|x| !x.is_empty())
                        .collect()
                }
                "sottocartelle" => r.sottocartelle = !matches!(valore, "no" | "false" | "0"),
                altro => return Err(format!("non conosco «{altro}»: dove, giorni, oltre, regole, sottocartelle")),
            }
        }
        if r.dove.is_empty() {
            r.dove.push(glib::home_dir());
        }
        Ok(r)
    }

    /// I file che rispondono, dal più recente. Non entra nelle cartelle nascoste, non segue
    /// i collegamenti e non passa su altri dischi montati dentro quelli di partenza.
    pub fn cerca(&self) -> Vec<PathBuf> {
        let dopo = self.giorni.map(|g| SystemTime::now() - Duration::from_secs(g * 86_400));
        let mut trovati: Vec<(SystemTime, PathBuf)> = Vec::new();
        let mut guardate = 0;
        for partenza in &self.dove {
            let Ok(radice) = fs::metadata(partenza) else { continue };
            let mut da_vedere = vec![(partenza.clone(), 0)];
            while let Some((cartella, livello)) = da_vedere.pop() {
                for voce in fs::read_dir(&cartella).into_iter().flatten().flatten() {
                    guardate += 1;
                    if guardate > VOCI_MASSIME {
                        break;
                    }
                    let nome = voce.file_name().to_string_lossy().into_owned();
                    if nome.starts_with('.') {
                        continue;
                    }
                    let Ok(m) = voce.path().symlink_metadata() else { continue };
                    if m.is_dir() {
                        if self.sottocartelle && livello < PROFONDITA && m.dev() == radice.dev() {
                            da_vedere.push((voce.path(), livello + 1));
                        }
                        continue;
                    }
                    if !m.is_file() || self.oltre.is_some_and(|o| m.len() < o) {
                        continue;
                    }
                    let quando = m.modified().unwrap_or(SystemTime::UNIX_EPOCH);
                    if dopo.is_some_and(|d| quando < d) {
                        continue;
                    }
                    if !self.regole.is_empty() {
                        let tipo = gio::content_type_guess(Some(voce.path()), None::<&[u8]>).0;
                        if !risponde(&self.regole, &nome, &tipo) {
                            continue;
                        }
                    }
                    trovati.push((quando, voce.path()));
                }
            }
        }
        trovati.sort_by(|a, b| b.0.cmp(&a.0));
        trovati.dedup_by(|a, b| a.1 == b.1);
        trovati.truncate(MASSIMO);
        trovati.into_iter().map(|t| t.1).collect()
    }
}

/// `scaricati`, `~/Lavoro`, `/mnt/dati`…
fn posto_di(posto: &str) -> Option<PathBuf> {
    use glib::UserDirectory as U;
    let speciale = |d| glib::user_special_dir(d);
    match posto.to_lowercase().as_str() {
        "casa" | "home" | "~" => Some(glib::home_dir()),
        "scaricati" | "download" | "downloads" => speciale(U::Downloads),
        "documenti" | "documents" => speciale(U::Documents),
        "immagini" | "pictures" => speciale(U::Pictures),
        "musica" | "music" => speciale(U::Music),
        "video" | "videos" => speciale(U::Videos),
        "desktop" | "scrivania" => speciale(U::Desktop),
        _ => {
            let p = match posto.strip_prefix("~/") {
                Some(resto) => glib::home_dir().join(resto),
                None => PathBuf::from(posto),
            };
            p.is_absolute().then_some(p)
        }
    }
}

/// `1G` → un miliardo di byte; `500M`, `10K`, `2T`, o i byte.
fn grandezza(testo: &str) -> Option<u64> {
    let t = testo.trim().to_uppercase().replace("B", "");
    let (numero, per) = match t.chars().last()? {
        'K' => (&t[..t.len() - 1], 1_000u64),
        'M' => (&t[..t.len() - 1], 1_000_000),
        'G' => (&t[..t.len() - 1], 1_000_000_000),
        'T' => (&t[..t.len() - 1], 1_000_000_000_000),
        _ => (t.as_str(), 1),
    };
    let n: f64 = numero.trim().replace(',', ".").parse().ok()?;
    (n >= 0.0).then(|| (n * per as f64) as u64)
}

/// Le cartelle da guardare per accorgersi dei cambiamenti (solo quelle di partenza).
pub fn da_guardare(r: &Ricerca) -> Vec<&Path> {
    r.dove.iter().map(PathBuf::as_path).collect()
}

#[cfg(test)]
mod prove {
    use super::*;

    #[test]
    fn legge_la_ricerca() {
        let r = Ricerca::leggi("dove=~/Prova, /tmp; giorni=7; oltre=1,5G; regole=*.pdf image/*; sottocartelle=no").unwrap();
        assert_eq!(r.dove, [glib::home_dir().join("Prova"), PathBuf::from("/tmp")]);
        assert_eq!((r.giorni, r.oltre, r.sottocartelle), (Some(7), Some(1_500_000_000), false));
        assert_eq!(r.regole, ["*.pdf", "image/*"]);
        assert_eq!(Ricerca::leggi("").unwrap().dove, [glib::home_dir()]);
        assert!(Ricerca::leggi("giorni=tanti").is_err());
        assert!(Ricerca::leggi("colore=blu").is_err());
        assert!(Ricerca::leggi("dove=relativo").is_err());
        assert_eq!((grandezza("500M"), grandezza("10kb"), grandezza("7")), (Some(500_000_000), Some(10_000), Some(7)));
    }

    #[test]
    fn trova_i_file() {
        let base = std::env::temp_dir().join(format!("stiva-ricerca-{}", std::process::id()));
        fs::create_dir_all(base.join("sotto/.nascosta")).unwrap();
        fs::write(base.join("a.pdf"), "x").unwrap();
        fs::write(base.join("sotto/b.pdf"), "xxxxxxxxxx").unwrap();
        fs::write(base.join("sotto/c.txt"), "x").unwrap();
        fs::write(base.join("sotto/.nascosta/d.pdf"), "x").unwrap();
        let cerca = |testo: &str| {
            let mut v: Vec<String> = Ricerca::leggi(&format!("dove={}; {testo}", base.display()))
                .unwrap()
                .cerca()
                .iter()
                .map(|p| p.strip_prefix(&base).unwrap().display().to_string())
                .collect();
            v.sort();
            v
        };
        assert_eq!(cerca("regole=pdf"), ["a.pdf", "sotto/b.pdf"]);
        assert_eq!(cerca("oltre=5"), ["sotto/b.pdf"]);
        assert_eq!(cerca("sottocartelle=no"), ["a.pdf"]);
        assert_eq!(cerca("giorni=1").len(), 3);
        fs::remove_dir_all(base).unwrap();
    }
}

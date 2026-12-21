//! Le impostazioni che si cambiano dalla Plancia (o con `stiva imposta`):
//! `~/.config/stiva/impostazioni.ini`, gruppo `[Stiva]`. Stiva le rilegge ogni volta che
//! il file cambia, anche mentre è aperta.
//!
//! Per tutti i riquadri:
//! - `nuovi=<numero>`: il riquadro dove finiscono i file nuovi del desktop che nessuna
//!   regola prende (vuoto o assente: restano sul desktop).
//! - `blocca=true`: i riquadri non si spostano e non si ridimensionano.
//!
//! Per il riquadro `<n>`:
//! - `colore_<n>`: `auto` (chiaro o scuro come GNOME), `scuro`, `grigio`, `chiaro`, `blu`…
//! - `trasparenza_<n>`: `piena`, `normale`, `leggera`, `vetro`.
//! - `icone_<n>`: `piccole`, `normali`, `grandi`.
//! - `regole_<n>`: i file nuovi del desktop che vanno lì, come `*.pdf, *.docx, image/*`.
//! - `cartella_<n>`: il riquadro mostra dal vivo questa cartella invece delle sue voci.
//! - `ricerca_<n>`: il riquadro mostra i file trovati da questa ricerca (vedi `ricerca.rs`).

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Impostazioni {
    righe: Vec<(String, String)>,
}

/// I colori che Stiva conosce: nome, sfondo (r, g, b) e se il testo va scuro.
pub const COLORI: &[(&str, (u8, u8, u8), bool)] = &[
    ("scuro", (24, 24, 28), false),
    ("grigio", (88, 88, 96), false),
    ("chiaro", (246, 245, 244), true),
    ("blu", (26, 62, 126), false),
    ("verde", (28, 98, 58), false),
    ("rosso", (136, 28, 36), false),
    ("arancione", (166, 84, 10), false),
    ("viola", (88, 40, 128), false),
];

/// Quanto è pieno lo sfondo, dalla più coprente alla più trasparente.
pub const TRASPARENZE: &[(&str, f32)] = &[("piena", 0.94), ("normale", 0.74), ("leggera", 0.52), ("vetro", 0.3)];

/// Il lato delle icone a griglia; nelle altre viste sono in proporzione.
pub const ICONE: &[(&str, i32)] = &[("piccole", 32), ("normali", 48), ("grandi", 64)];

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

    pub fn valore(&self, chiave: &str) -> Option<&str> {
        self.righe.iter().rev().find(|(c, _)| c == chiave).map(|(_, v)| v.as_str()).filter(|v| !v.is_empty())
    }

    /// Tutte le voci, come stanno nel file.
    pub fn voci(&self) -> &[(String, String)] {
        &self.righe
    }

    /// Il riquadro dei file nuovi, se ce n'è uno.
    pub fn nuovi(&self) -> Option<u32> {
        self.valore("nuovi")?.parse().ok()
    }

    pub fn bloccati(&self) -> bool {
        matches!(self.valore("blocca"), Some("true" | "1" | "sì" | "si"))
    }

    /// Il colore scelto per il riquadro: `auto` o uno di [`COLORI`].
    pub fn colore(&self, numero: u32) -> &'static str {
        let scelto = self.valore(&format!("colore_{numero}")).unwrap_or("auto");
        COLORI.iter().map(|c| c.0).find(|c| *c == scelto).unwrap_or("auto")
    }

    pub fn opacita(&self, numero: u32) -> f32 {
        let scelta = self.valore(&format!("trasparenza_{numero}")).unwrap_or("normale");
        TRASPARENZE.iter().find(|t| t.0 == scelta).map_or(0.74, |t| t.1)
    }

    pub fn lato_icone(&self, numero: u32) -> i32 {
        let scelta = self.valore(&format!("icone_{numero}")).unwrap_or("normali");
        ICONE.iter().find(|i| i.0 == scelta).map_or(48, |i| i.1)
    }

    /// La cartella mostrata dal riquadro, se ne mostra una che c'è.
    pub fn cartella(&self, numero: u32) -> Option<PathBuf> {
        let testo = self.valore(&format!("cartella_{numero}"))?;
        let percorso = match testo.strip_prefix("~/") {
            Some(resto) => std::env::var_os("HOME").map(PathBuf::from)?.join(resto),
            None => PathBuf::from(testo),
        };
        percorso.is_absolute().then_some(percorso)
    }

    /// La ricerca salvata del riquadro intelligente (vedi `ricerca.rs`), se ne ha una.
    pub fn ricerca(&self, numero: u32) -> Option<String> {
        self.valore(&format!("ricerca_{numero}")).map(str::to_string)
    }

    /// Le regole del riquadro: i modelli separati da virgole o spazi.
    pub fn regole(&self, numero: u32) -> Vec<String> {
        self.valore(&format!("regole_{numero}"))
            .unwrap_or("")
            .split([',', ';', ' '])
            .map(|r| r.trim().to_lowercase())
            .filter(|r| !r.is_empty())
            .collect()
    }
}

/// Cambia (o aggiunge) una voce del gruppo `[Stiva]` e lascia il resto del file com'è.
/// Un valore vuoto toglie la voce.
pub fn scrivi(file: &Path, chiave: &str, valore: &str) -> io::Result<()> {
    let testo = fs::read_to_string(file).unwrap_or_default();
    let mut righe: Vec<String> = testo.lines().map(str::to_string).collect();
    let mut nel_gruppo = false;
    let mut gruppo = None;
    let mut fine_gruppo = None;
    let mut trovata = None;
    for (i, riga) in righe.iter().enumerate() {
        let r = riga.trim();
        if r.starts_with('[') {
            if nel_gruppo {
                fine_gruppo.get_or_insert(i);
            }
            nel_gruppo = r == "[Stiva]";
            if nel_gruppo {
                gruppo = Some(i);
            }
        } else if nel_gruppo && r.split_once('=').is_some_and(|(c, _)| c.trim() == chiave) {
            trovata = Some(i);
        }
    }
    let nuova = format!("{chiave}={valore}");
    match (trovata, valore.is_empty()) {
        (Some(i), true) => {
            righe.remove(i);
        }
        (Some(i), false) => righe[i] = nuova,
        (None, true) => return Ok(()),
        (None, false) => match gruppo {
            Some(g) => {
                // In fondo al gruppo, prima delle righe vuote che lo separano dal prossimo.
                let mut dove = fine_gruppo.unwrap_or(righe.len());
                while dove > g + 1 && righe[dove - 1].trim().is_empty() {
                    dove -= 1;
                }
                righe.insert(dove, nuova);
            }
            None => {
                if righe.last().is_some_and(|r| !r.trim().is_empty()) {
                    righe.push(String::new());
                }
                righe.push("[Stiva]".to_string());
                righe.push(nuova);
            }
        },
    }
    if let Some(cartella) = file.parent() {
        fs::create_dir_all(cartella)?;
    }
    let passaggio = file.with_extension("nuovo");
    fs::write(&passaggio, righe.join("\n") + "\n")?;
    fs::rename(passaggio, file)
}

/// Il nome del file (o il suo tipo, come `image/png`) risponde a una delle regole?
/// Una regola con `/` guarda il tipo, le altre il nome; `*` e `?` come nella shell.
/// Una regola senza `*` né `.` è un'estensione: `pdf` vale `*.pdf`.
pub fn risponde(regole: &[String], nome: &str, tipo: &str) -> bool {
    let nome = nome.to_lowercase();
    regole.iter().any(|r| {
        if r.contains('/') {
            somiglia(r, tipo)
        } else if !r.contains(['*', '?', '.']) {
            somiglia(&format!("*.{r}"), &nome)
        } else {
            somiglia(r, &nome)
        }
    })
}

/// `*` sta per qualsiasi testo, `?` per un carattere.
fn somiglia(modello: &str, testo: &str) -> bool {
    let (m, t): (Vec<char>, Vec<char>) = (modello.chars().collect(), testo.chars().collect());
    let (mut i, mut j) = (0, 0);
    let mut stella: Option<(usize, usize)> = None;
    while j < t.len() {
        if i < m.len() && (m[i] == '?' || m[i] == t[j]) {
            i += 1;
            j += 1;
        } else if i < m.len() && m[i] == '*' {
            stella = Some((i, j));
            i += 1;
        } else if let Some((si, sj)) = stella {
            i = si + 1;
            j = sj + 1;
            stella = Some((si, sj + 1));
        } else {
            return false;
        }
    }
    m[i..].iter().all(|c| *c == '*')
}

#[cfg(test)]
mod prove {
    use super::*;

    #[test]
    fn legge_solo_il_gruppo_di_stiva() {
        let file = std::env::temp_dir().join(format!("stiva-ini-{}.ini", std::process::id()));
        fs::write(
            &file,
            "[Altro]\nnuovi=9\n[Stiva]\n# commento\nnuovi = 3\ncolore_1=blu\ncolore_2=fucsia\ntrasparenza_1=vetro\nregole_1=*.pdf, docx image/*\n",
        )
        .unwrap();
        let i = Impostazioni::leggi(&file);
        fs::remove_file(&file).unwrap();
        assert_eq!(i.nuovi(), Some(3));
        assert_eq!((i.colore(1), i.colore(2), i.colore(5)), ("blu", "auto", "auto"));
        assert_eq!((i.opacita(1), i.opacita(2), i.lato_icone(1)), (0.3, 0.74, 48));
        assert_eq!(i.regole(1), ["*.pdf", "docx", "image/*"]);
        assert!(!i.bloccati());
        let vuoto = Impostazioni::leggi(Path::new("/non/esiste"));
        assert_eq!((vuoto.nuovi(), vuoto.colore(1), vuoto.cartella(1)), (None, "auto", None));
    }

    #[test]
    fn scrive_senza_toccare_il_resto() {
        let file = std::env::temp_dir().join(format!("stiva-scrivi-{}/impostazioni.ini", std::process::id()));
        scrivi(&file, "nuovi", "2").unwrap();
        assert_eq!(fs::read_to_string(&file).unwrap(), "[Stiva]\nnuovi=2\n");
        fs::write(&file, "[Stiva]\nnuovi=2\n\n[Altro]\nx=1\n").unwrap();
        scrivi(&file, "blocca", "true").unwrap();
        scrivi(&file, "nuovi", "4").unwrap();
        assert_eq!(fs::read_to_string(&file).unwrap(), "[Stiva]\nnuovi=4\nblocca=true\n\n[Altro]\nx=1\n");
        scrivi(&file, "nuovi", "").unwrap();
        let i = Impostazioni::leggi(&file);
        assert_eq!((i.nuovi(), i.bloccati()), (None, true));
        fs::remove_dir_all(file.parent().unwrap()).unwrap();
    }

    #[test]
    fn regole() {
        let r: Vec<String> = ["*.pdf", "docx", "image/*", "fattura*"].map(String::from).into();
        assert!(risponde(&r, "Contratto.PDF", "application/pdf"));
        assert!(risponde(&r, "lettera.docx", ""));
        assert!(risponde(&r, "foto.jpg", "image/jpeg"));
        assert!(risponde(&r, "Fattura 12.odt", ""));
        assert!(!risponde(&r, "note.txt", "text/plain"));
        assert!(!risponde(&r, "pdf", ""));
        assert!(somiglia("a*b?c", "axxbyc") && !somiglia("a*b?c", "axxbc"));
    }
}

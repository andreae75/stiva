# Stiva

<img src="data/stiva.svg" width="96" align="right" alt="">

Riquadri sul desktop di **GNOME** per tenere in ordine file, cartelle, dischi e programmi.
Fa parte della famiglia dei programmini in Rust di Rustbox. Solo Linux: GTK4 e GNOME Shell.

**Ispirazione.** Stiva prende le idee da [PecoFence](https://github.com/DayuanJiang/PecoFence)
di Dayuan Jiang, l'alternativa libera a Stardock Fences per Windows: i riquadri, le viste, le
regole che smistano i file nuovi, le cartelle mostrate dal vivo, il filtro, il blocco, i colori
per riquadro, la riga di comando per configurarlo. Grazie! Il codice di Stiva è scritto da capo
per GTK e GNOME (PecoFence è tutto costruito su Windows) e non contiene codice di PecoFence.

- Ogni riquadro è una finestra trasparente che sta **sotto a tutte le altre**, su tutti gli spazi
  di lavoro, e non compare nel dock né in Alt+Tab. Si sposta trascinando il titolo e si
  ridimensiona dall'angolo in basso a destra. Il posto e la misura si ricordano.
- **Trascina file e cartelle** dentro un riquadro. Se arrivano dal desktop vengono *spostati*
  in `~/Stiva`, così non si vedono due volte; con la **×** (o eliminando il riquadro) tornano sul desktop.
- Il pulsante **+** aggiunge i dischi montati e i programmi installati, con un campo per cercare.
- Una voce si **trascina da un riquadro all'altro**. Doppio clic per aprirla.
- **Riquadro dei dischi**: il pulsante a forma di disco (sulla testata) lo trasforma in un riquadro
  che mostra da solo tutti i dischi e le cartelle di rete montati, e si aggiorna quando ne monti uno.
- **Più riquadri**: il pulsante con il + in una finestra li crea; la matita cambia il nome; il
  cestino elimina (due clic; l'ultimo riquadro non si elimina).
- **Viste**: griglia, elenco o dettagli (tipo, dimensione, data; per i dischi lo spazio libero),
  con il pulsante della vista sulla testata. Ogni riquadro ricorda la sua.
- **Filtro**: scrivi in un riquadro (o Ctrl+F) e restano solo le voci con quel nome; Esc lo chiude.
- **File nuovi del desktop**: vanno da soli nel primo riquadro le cui **regole** li vogliono
  (come `*.pdf, docx, image/*`), se no nel **riquadro dei documenti nuovi**, se ne hai scelto uno.
  Restano dove sono i file nascosti, quelli scaricati a metà e quelli già sul desktop prima.
- **Cartella dal vivo**: un riquadro può mostrare una cartella invece delle sue voci. Si aggiorna
  da solo; doppio clic su una sottocartella per entrarci, la freccia (o il tasto «indietro» del
  mouse) per tornare su. I file trascinati lì e quelli presi dalle sue regole vanno nella cartella.
- **Riquadro intelligente**: mostra i file trovati da una ricerca salvata, aggiornata da sola,
  e i file restano dove sono. Per esempio `dove=scaricati; giorni=7` (scaricati nell'ultima
  settimana), `dove=casa; oltre=1G` (i file grandi) o `dove=casa; giorni=30; regole=image/*`.
  Si possono combinare `dove` (anche più posti, separati da virgole), `giorni`, `oltre`, `regole`
  e `sottocartelle=no`. Non entra nelle cartelle nascoste né in altri dischi montati dentro.
- **Colore, trasparenza e grandezza delle icone** per ogni riquadro. Il colore «come il sistema»
  segue il tema chiaro o scuro di GNOME.
- **Blocca**: i riquadri non si spostano e non si ridimensionano più per sbaglio.
- Nella barra in alto c'è un'icona con **Informazioni** ed **Esci da Stiva** (poi **Avvia Stiva**).
- Una sola copia alla volta: aprirla ancora non fa altri riquadri.

I pulsanti della testata compaiono quando ci passi sopra il mouse. Colori, trasparenza, icone,
cartelle, regole, ricerche, riquadro dei documenti nuovi e blocco si scelgono nella
[Plancia](https://github.com/andreae75/plancia) (pagina Stiva) o con `stiva imposta`; Stiva li
applica subito, senza riavviarla.

## Dal terminale

```sh
stiva elenco                       # i riquadri, con numero, nome e voci
stiva nuovo Lavoro                 # un riquadro nuovo (scrive il numero)
stiva aggiungi 2 ~/Documenti/x.pdf # una voce nel riquadro 2
stiva vista 2 dettagli
stiva imposta regole_2 "*.pdf, docx"
stiva imposta cartella_3 ~/Scaricati
stiva imposta ricerca_4 "dove=scaricati; giorni=7"
stiva esporta ~/disposizione.stiva # riquadri, posizioni e impostazioni in un file
stiva importa ~/disposizione.stiva # li rimette (prima salva com'era in ~/.config/stiva/copie/)
stiva aiuto                        # tutti i comandi
```

Stiva aperta si accorge da sola dei cambiamenti; dopo `importa` riapre i riquadri al loro posto.

## Cosa non fa, e cosa non è stato provato

- Non fa mai da «scrivania»: i riquadri sono finestre normali tenute in fondo, quindi un clic su una
  voce non passa al desktop dietro e le icone del desktop (le disegna il programma di GNOME) restano
  dove sono. I dischi si vedono anche sul desktop, a meno di nasconderli nelle impostazioni di quello.
- Niente menu né fumetti dentro i riquadri: su Wayland sarebbero finestre a parte e l'estensione
  le scambierebbe per riquadri.
- Un documento creato direttamente sul desktop (per esempio «Nuovo documento») passa nel suo
  riquadro dopo un secondo, anche se gli stai ancora cambiando nome.
- Il riquadro intelligente si accorge subito dei file nuovi nei posti di partenza; quelli nelle
  sottocartelle compaiono al giro successivo (ogni dieci minuti). Mostra al massimo 300 file.
- Il filtro, l'ingresso nelle sottocartelle e lo spostamento con i riquadri bloccati non sono
  stati provati con mouse e tastiera veri, solo nel codice.
- Provato solo su **Ubuntu 26.04 con GNOME 50, Wayland**, con un solo schermo. Non provato con X11,
  con altre versioni di GNOME, con più schermi o con la scala frazionaria. L'estensione dichiara
  solo la versione 50.
- Solo italiano per ora (le altre lingue di Rustbox mancano). La finestra Informazioni non è stata
  vista in uso da chi l'ha scritta.
- Non fa niente con le voci già presenti se il file originale viene spostato o cancellato altrove:
  resta il nome, per poterla togliere.

## Installare

Serve Rust (cargo) e GNOME Shell 50:

```sh
./installa.sh
```

Compila, mette `stiva` in `~/.local/bin`, l'estensione in `~/.local/share/gnome-shell/extensions/`
e l'icona nel tema. Poi **esci dalla sessione e rientra** (su Wayland l'estensione si legge solo
all'avvio) e abilitala:

```sh
gnome-extensions enable stiva@andreae75
```

Se cambia solo il programma, basta spegnere e riaccendere l'estensione, con una pausa:
`gnome-extensions disable stiva@andreae75; sleep 5; gnome-extensions enable stiva@andreae75`.

## Dove stanno i dati

- `~/.config/stiva/riquadri/N`: un file per riquadro. Prima riga `# nome`, poi un indirizzo per
  riga; una riga `#! dischi` fa del riquadro quello dei dischi, `#! vista elenco` (o `dettagli`)
  sceglie la vista.
- `~/.config/stiva/impostazioni.ini`, gruppo `[Stiva]`: `nuovi=N`, `blocca=true`, e per ogni
  riquadro `colore_N`, `trasparenza_N`, `icone_N`, `regole_N`, `cartella_N`, `ricerca_N`.
- `~/.config/stiva/posizioni/N`: `x y larghezza altezza`.
- `~/Stiva`: i file presi dal desktop.

## Com'è fatto

- `gtk/`: il programma, GTK4 in Rust. `voci.rs` legge e scrive i riquadri, `impostazioni.rs` le
  impostazioni e le regole, `ricerca.rs` il riquadro intelligente, `finestra.rs` disegna i riquadri, `comandi.rs` è la riga di comando.
- `estensione/`: l'estensione di GNOME Shell. Lancia il programma, tiene le finestre in fondo,
  nasconde dal dock e ricorda i posti; ha anche l'icona nella barra.
- `prove/prova.sh cartella`: una prova senza toccare la sessione vera. Avvia una GNOME Shell senza
  schermo con un bus separato (e senza portali, che smonterebbero quelli veri), muove il mouse e
  la tastiera virtuali, scatta le schermate in `cartella/foto/`. `PROVA_DISCHI=1` e
  `PROVA_TRASCINA=1` scelgono altre prove; `PROVA_SCATTI="6 16"` fotografa e basta, e
  `PROVA_COMANDI=script` lancia uno script dentro la sessione (la prima riga dice dopo quanti secondi).
- `cargo test` prova la lettura e la scrittura di riquadri e impostazioni, le regole, l'esportazione
  e lo spostamento dei file.

Il codice è scritto con l'aiuto dell'IA (Claude). Licenza MIT.

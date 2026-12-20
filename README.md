# Stiva

<img src="data/stiva.svg" width="96" align="right" alt="">

Riquadri sul desktop di **GNOME** per tenere in ordine file, cartelle, dischi e programmi,
sul modello di Fences (Windows) e di [PecoFence](https://github.com/DayuanJiang/PecoFence).
Fa parte della famiglia dei programmini in Rust di Rustbox. Solo Linux: GTK4 e GNOME Shell.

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
- Nella barra in alto c'è un'icona con **Informazioni** ed **Esci da Stiva** (poi **Avvia Stiva**).
- Una sola copia alla volta: aprirla ancora non fa altri riquadri.

I pulsanti della testata compaiono quando ci passi sopra il mouse.

## Cosa non fa, e cosa non è stato provato

- Non fa mai da «scrivania»: i riquadri sono finestre normali tenute in fondo, quindi un clic su una
  voce non passa al desktop dietro e le icone del desktop (le disegna il programma di GNOME) restano
  dove sono. I dischi si vedono anche sul desktop, a meno di nasconderli nelle impostazioni di quello.
- Niente menu né fumetti dentro i riquadri: su Wayland sarebbero finestre a parte e l'estensione
  le scambierebbe per riquadri.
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
  riga; una riga `#! dischi` fa del riquadro quello dei dischi.
- `~/.config/stiva/posizioni/N`: `x y larghezza altezza`.
- `~/Stiva`: i file presi dal desktop.

## Com'è fatto

- `gtk/`: il programma, GTK4 in Rust. `voci.rs` legge e scrive i riquadri, `finestra.rs` li disegna.
- `estensione/`: l'estensione di GNOME Shell. Lancia il programma, tiene le finestre in fondo,
  nasconde dal dock e ricorda i posti; ha anche l'icona nella barra.
- `prove/prova.sh cartella`: una prova senza toccare la sessione vera. Avvia una GNOME Shell senza
  schermo con un bus separato (e senza portali, che smonterebbero quelli veri), muove il mouse e
  la tastiera virtuali, scatta le schermate in `cartella/foto/`. `PROVA_DISCHI=1` e
  `PROVA_TRASCINA=1` scelgono altre prove.
- `cargo test` prova la lettura e la scrittura dei riquadri e lo spostamento dei file.

Il codice è scritto con l'aiuto dell'IA (Claude). Licenza MIT.

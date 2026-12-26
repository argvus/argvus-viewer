---
title: ARGVUS Viewer
description: Mostra immagini e documenti PDF, una cartella alla volta, con zoom, rotazione, miniature, ricerca, presentazione, stampa e tastiera.
---

# ARGVUS Viewer

ARGVUS Viewer apre immagini e documenti PDF. Mostra le altre immagini e i documenti della stessa cartella, così da scorrerli con la tastiera o con il mouse. Funziona solo sul tuo computer. Non ha accesso alla rete e non invia telemetria.

ARGVUS Viewer funziona senza il desktop ARGVUS. Con il pacchetto `argvus` usa il tema e la lingua di ARGVUS, e `argvus viewer` esegue lo stesso comando con gli stessi argomenti.

```bash
argvus-viewer                     # pagina iniziale con i pulsanti di apertura
argvus-viewer foto.jpg            # un'immagine, con le altre immagini della cartella
argvus-viewer rapporto.pdf        # un documento PDF
argvus-viewer ~/Immagini          # una cartella, dal primo file
```

## Aprire file

Indica un file, una cartella o più file dalla riga di comando, trascinali sulla finestra, oppure usa la barra degli strumenti, **Ctrl+O** (file) o **Ctrl+Maiusc+O** (cartella).

- Un file si apre insieme agli altri file supportati della sua cartella, in ordine di nome. Le sottocartelle e i file nascosti non compaiono nell'elenco.
- Una cartella si apre dal primo file.
- Più file mostrano solo quei file, nell'ordine indicato.
- Ogni avvio apre una propria finestra, e il titolo della finestra è il nome del file.
- L'elenco segue la cartella. I file aggiunti, rimossi e rinominati compaiono da soli.
- In una cartella, i file sono riconosciuti dall'estensione. Un file che indichi direttamente viene riconosciuto come PDF anche dal contenuto.

Formati supportati: PNG, JPEG, WebP, GIF (anche animata), SVG, BMP, TIFF, ICO, JPEG XL, AVIF, HEIC e HEIF (questi richiedono `libheif`), e PDF. Le altre immagini che GdkPixbuf sa decodificare si aprono quando le indichi direttamente.

## Spostarsi tra file e pagine

- **Destra** e **Sinistra** (o **L** e **H**) spostano un'immagine o una pagina più grande della finestra. Quando entra, passano alla pagina successiva o precedente, oppure al file successivo o precedente se c'è una sola pagina.
- **Giù** e **Su** fanno scorrere un'immagine o una pagina più grande.
- **N** e **P** vanno al file successivo e precedente. **Page Down** e **Page Up** vanno alla pagina successiva e precedente.
- **Spazio** fa scorrere il resto della pagina, poi passa alla pagina o al file successivo. **Backspace** torna indietro.
- **Home** e **End** vanno alla prima e all'ultima pagina o file.
- **G** (o **Ctrl+G**) chiede un numero: una pagina di un PDF, o un file della cartella.

## Zoom e rotazione

- **+** e **-** ingrandiscono e riducono a passi. **0** adatta l'immagine alla finestra, **W** adatta la larghezza, e **1** mostra la dimensione reale.
- I disegni (SVG) e le pagine PDF vengono ridisegnati a ogni zoom, e restano nitidi.
- **R** ruota a destra, e **Maiusc+R** ruota a sinistra. **M** e **Maiusc+M** rispecchiano in orizzontale o in verticale.
- Le foto vengono ruotate secondo l'orientamento EXIF all'apertura.
- Rotazione e specchio cambiano solo ciò che è visualizzato. Il visualizzatore non modifica mai un file.

## Miniature e informazioni

- **T** mostra o nasconde la fascia di immagini piccole. Mostra i file della cartella, oppure le pagine quando è aperto un PDF con più pagine.
- **I** mostra il pannello delle informazioni: nome, cartella, tipo, titolo, autore, pagine o dimensioni, peso e data di modifica. Titolo e autore compaiono solo per i documenti PDF.

## Presentazione e schermo intero

- **S** (o **F5**) avvia una presentazione a schermo intero. Ogni file o pagina resta visibile 5 secondi per impostazione predefinita. **[** rende la presentazione più veloce e **]** più lenta, da 1 a 60 secondi.
- Durante la presentazione lo schermo non va in stop. Un PDF protetto da password viene saltato.
- **F** (o **F11**) attiva o disattiva lo schermo intero. A schermo intero la barra degli strumenti compare mentre il puntatore si muove.
- **A** mette in pausa o riproduce un'immagine animata.

## Documenti PDF

- Un PDF mostra una pagina alla volta. **Page Down** e **Page Up** cambiano pagina, e la rotella del mouse fa scorrere la pagina.
- **Ctrl+F** (o **/**) cerca un testo nel documento. **Invio** va alla corrispondenza successiva e **Maiusc+Invio** a quella precedente. Le corrispondenze vengono evidenziate.
- Un PDF protetto da password chiede la password. La password resta solo in memoria finché il documento è aperto.
- **Ctrl+C** copia il testo della pagina.

## Copiare, stampare e cestino

- **Ctrl+C** copia l'immagine, o il testo della pagina di un PDF.
- **Ctrl+Maiusc+C** copia il percorso del file.
- **Ctrl+P** apre la finestra di stampa del sistema. Le immagini vengono adattate al foglio, ruotate come sono sullo schermo. Per un PDF, la finestra parte dalla pagina visualizzata. La stampa richiede CUPS.
- **E** apre il file in un'altra applicazione, che scegli tu.
- **Canc** sposta il file nel cestino del desktop. Il visualizzatore chiede prima conferma, e **Annulla** è selezionato.

## Tastiera

Il primo tasto di ogni riga compare nella pagina delle scorciatoie. Anche gli altri tasti funzionano. Ctrl+Q e Q chiudono la finestra.

| Tasto | Anche | Azione |
|---|---|---|
| → | L | Successivo, o sposta a destra |
| ← | H | Precedente, o sposta a sinistra |
| ↓ | J | Sposta in basso |
| ↑ | K | Sposta in alto |
| N | | File successivo |
| P | | File precedente |
| Page Down | | Pagina successiva |
| Page Up | | Pagina precedente |
| Space | | Continua |
| Backspace | Shift+Space | Torna indietro |
| Home | | Prima pagina o primo file |
| End | | Ultima pagina o ultimo file |
| G | Ctrl+G | Vai a pagina o file |
| Ctrl+F | / | Trova nel documento |
| + | =, Ctrl++, Ctrl+= | Ingrandisci |
| - | Ctrl+- | Riduci |
| 0 | Ctrl+0 | Adatta alla finestra |
| 1 | | Dimensione reale |
| W | | Adatta alla larghezza |
| R | | Ruota a destra |
| Shift+R | | Ruota a sinistra |
| M | | Rispecchia in orizzontale |
| Shift+M | | Rispecchia in verticale |
| F | F11 | Schermo intero |
| S | F5 | Presentazione |
| [ | | Presentazione più veloce |
| ] | | Presentazione più lenta |
| A | | Metti in pausa o riproduci l'animazione |
| T | | Miniature |
| I | | Informazioni |
| O | | Ordina per nome o più recenti |
| Ctrl+O | | Apri file |
| Ctrl+Shift+O | | Apri una cartella |
| E | | Apri con un'altra applicazione |
| Ctrl+R | | Rileggi |
| Ctrl+C | | Copia immagine o testo della pagina |
| Ctrl+Shift+C | | Copia il percorso |
| Ctrl+P | | Stampa |
| Delete | | Sposta nel cestino |
| ? | F1 | Scorciatoie |
| Q | Ctrl+Q | Chiudi |

**Esc** esce da ciò che è aperto per ultimo: la pagina delle scorciatoie, una domanda, la presentazione o lo schermo intero. Non chiude la finestra.

## Mouse

| Azione | Effetto |
|---|---|
| Rotella | Ingrandisce un'immagine. Fa scorrere un PDF. |
| Ctrl+rotella | Ingrandisce |
| Scorrimento sul touchpad | Sposta un'immagine o una pagina |
| Pizzico (touchpad) | Ingrandisce |
| Trascinamento | Sposta un'immagine o una pagina |
| Doppio clic | Schermo intero |
| Pulsanti laterali | File precedente e successivo |
| Clic su una miniatura | Apre quel file o pagina |
| Rilascio di file o di una cartella | Li apre |

## Impostazioni

La finestra salva le preferenze in `$XDG_CONFIG_HOME/argvus/viewer/config.toml` (predefinito `~/.config/argvus/viewer/config.toml`) quando le modifichi.

| Impostazione | Chiave | Valori | Predefinito | Modificata con |
|---|---|---|---|---|
| Miniature | `thumbnails` | `true`, `false` | `true` | T |
| Ordinamento | `sort` | `"name"`, `"newest"` | `"name"` | O |
| Durata della presentazione | `slideshow_seconds` | da 1 a 60 | `5` | [ e ] |

Un file non valido viene ignorato e vengono usati i valori predefiniti.

## Riga di comando

```text
argvus-viewer [PERCORSO]... [-f|--fullscreen] [-s|--slideshow] [-p|--page NUMERO]
              [--completions SHELL] [-h|--help] [-V|--version]
```

- `PERCORSO` è un file o una cartella. Sono accettati gli indirizzi `file://` di un gestore di file.
- `-f` apre a schermo intero. `-s` avvia una presentazione a schermo intero.
- `-p NUMERO` apre un documento a quella pagina. Le pagine si contano da 1.
- `--completions SHELL` stampa lo script di completamento di `bash`, `elvish`, `fish`, `powershell` o `zsh`.

## App predefinita

Nel desktop ARGVUS, ARGVUS Viewer è il visualizzatore di immagini e PDF predefinito. Le app predefinite salvate in precedenza restano invariate. Per selezionarlo, apri ARGVUS Control Center, vai in **Preferenze > App predefinite** e scegli **ARGVUS Viewer** per **Visualizzatore di immagini** e per **Visualizzatore PDF**. Fuori da ARGVUS, l'installazione del pacchetto non modifica le app predefinite.

## Risoluzione dei problemi

- **I file AVIF, HEIC o HEIF non si aprono.** Installa `libheif`. Senza, la finestra indica che il file non si è potuto aprire e mostra il motivo fornito dal caricatore.
- **La stampa non funziona.** Installa `cups`. Le stampanti si aggiungono in ARGVUS Control Center, in **Hardware e connettività > Stampanti**.
- **Un'immagine appare ruotata nel verso sbagliato.** Il visualizzatore segue l'orientamento salvato nella foto. Usa **R** o **Maiusc+R** per ruotarla sullo schermo; il file non viene modificato.

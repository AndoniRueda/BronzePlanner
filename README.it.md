<div align="center">

[Español](README.md) · [English](README.en.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · **Italiano** · [Русский](README.ru.md) · [简体中文](README.zh-CN.md) · [한국어](README.ko.md)

<img src="assets/logo_256.png" width="112" alt="Logo di Bronze Planner">

# Bronze Planner

**Build di OP.GG importate in automatico e overlay in partita per League of Legends, in un unico eseguibile da 5 MB che usa 2 MB di RAM.**

[![Release](https://img.shields.io/github/v/release/AndoniRueda/BronzePlanner?color=d68c42&label=release)](https://github.com/AndoniRueda/BronzePlanner/releases/latest)
[![CI](https://github.com/AndoniRueda/BronzePlanner/actions/workflows/ci.yml/badge.svg)](https://github.com/AndoniRueda/BronzePlanner/actions/workflows/ci.yml)
[![Licenza: MIT](https://img.shields.io/badge/licenza-MIT-d68c42.svg)](LICENSE)
![Piattaforma](https://img.shields.io/badge/piattaforma-Windows%2010%2F11-0c0f14.svg)
![Rust](https://img.shields.io/badge/realizzato%20con-Rust-b7410e.svg)

<img src="docs/img/ingame.jpg" width="860" alt="Partita con gli overlay di Bronze Planner: differenza d'oro sotto ogni KDA, CS al minuto in alto a destra e la freccia dell'abilità da potenziare evidenziata">

</div>

---

## Cosa fa

Quando blocchi il campione, Bronze Planner importa nel client la build più giocata di OP.GG, senza che tu debba toccare nulla. In partita aggiunge tre overlay discreti:

| | |
|---|---|
| **Rune** | Crea la pagina `BP <campione> <posizione>` e sostituisce solo le proprie pagine. Se non ti resta nessuno slot libero, sostituisce la pagina che hai selezionato (come U.GG o Porofessor). |
| **Oggetti** | Aggiunge un set nel negozio con oggetti iniziali, core e opzioni per il 4º, 5º e 6º oggetto. |
| **Incantesimi** | Imposta quelli di OP.GG, con Flash sul tasto che scegli (D o F). |
| **Abilità** | Un bagliore bronzeo pulsante sulla freccia di potenziamento dell'abilità da salire secondo la build. Si adatta da solo alle dimensioni dell'HUD. |
| **Differenza d'oro** | Sotto il KDA di ogni giocatore premendo TAB, rispetto all'avversario della stessa riga del tabellone (+ in blu, − in rosso). Segue il tabellone se lo trascini o riordini le righe. **Nelle classificate è disattivata per impostazione predefinita** ([perché](#norme-di-riot)). |
| **CS al minuto** | Sempre visibile: i tuoi CS/min a confronto con la media di un rango (per impostazione predefinita, due sopra il tuo). |
| **Profili** | I 10 giocatori della partita, il tuo profilo e una barra di ricerca con rango, campioni più giocati e storico. |
| **Selezione del campione** | Accanto alla build: la sua affidabilità (winrate, partite, tier di OP.GG), gli scontri favorevoli e sfavorevoli (evidenziando i campioni già scelti dall'avversario) e la tua maestria e il tuo winrate con quel campione. Con un clic, la build specifica contro ogni campione avversario, con il suo consiglio. Puoi scegliere da quali rank provengono i dati (Smeraldo+ per impostazione predefinita). Prima di scegliere, la tier list della tua posizione con suggerimenti di ban. |
| **Partita** | Nella schermata di caricamento, etichette «Main» e «Serie» e un punto colorato per chi gioca insieme (premade). Alla fine, un riepilogo della tua partita: KDA, CS/min rispetto al tuo rango, danni, visione e PL guadagnati o persi. |
| **Cronologia PL** | Registra i PL di ogni partita classificata e il bilancio della giornata, nella scheda Profilo. |
| **Altri overlay** | Icona del prossimo oggetto principale che ti manca, CS obiettivo al prossimo traguardo (10, 15, 20… min), differenza d'oro totale della squadra con TAB (stesse regole di quella di ogni giocatore) e **Ctrl+Maiusc+O** per nasconderli tutti. |
| **Barra delle applicazioni** | Reimportare la build o cercare aggiornamenti dal menu dell'icona. Se un'importazione fallisce, ti avvisa con il motivo. Facoltativamente, accetta solo la partita trovata (disattivato per impostazione predefinita). |
| **Tastiera** | **Ctrl+1…5** cambia scheda, **Ctrl+F** cerca un evocatore e **Ctrl + / Ctrl − / Ctrl+0** regolano lo zoom della finestra. |
| **Lingue** | La finestra, l'icona nella barra e il set di oggetti sono in spagnolo, inglese, portoghese, francese, tedesco, italiano, russo, cinese semplificato e coreano. Per impostazione predefinita usa la lingua di Windows; si cambia in **Impostazioni → Lingua**. |

Rileva la coda (classificata, normale, ARAM, URF o Nexus Blitz) e la posizione assegnata. Nelle partite alla cieca usa la posizione più giocata del campione.

## Screenshot

<table>
<tr>
<td align="center"><img src="docs/img/ui_build.png" width="270" alt="Scheda Build"><br><sub>Build importata</sub></td>
<td align="center"><img src="docs/img/ui_search.png" width="270" alt="Ricerca profili"><br><sub>Ricerca profili</sub></td>
<td align="center"><img src="docs/img/ui_settings.png" width="270" alt="Impostazioni"><br><sub>Impostazioni</sub></td>
</tr>
</table>

<p align="center">
<img src="docs/img/scoreboard.jpg" width="860" alt="Tabellone con la differenza d'oro sotto ogni KDA"><br>
<sub>Differenza d'oro rispetto all'avversario della stessa riga. Si nasconde se è 0 e compare dalla prima volta che vedi il nemico.</sub>
</p>

<p align="center">
<img src="docs/img/skills.png" height="150" alt="Freccia di potenziamento evidenziata">
&nbsp;&nbsp;
<img src="docs/img/cs.png" height="44" alt="Overlay dei CS al minuto">
</p>

## Prestazioni

<p align="center"><img src="docs/img/benchmark.svg" width="860" alt="Confronto di RAM, processi, CPU e disco tra Bronze Planner e U.GG"></p>

| | Bronze Planner | U.GG | Differenza |
|---|---:|---:|---:|
| RAM privata in background | **1,9 MB** | 1.876 MB | ~990× in meno |
| RAM privata con la finestra aperta | **12,7 MB** | 1.876 MB | ~148× in meno |
| Processi | **1** (2 con la finestra) | 32–42 | |
| CPU media a riposo | **0 %** | 0,83 % (picchi 12,5 %) | |
| Disco | **5,1 MB** | 446 MB di programma + 2,3 GB di dati | ~555× in meno |
| Fino alla comparsa della finestra | **0,04 s** | ~1,0 s | |

<details>
<summary>Come è stato misurato</summary>

- **Macchina:** AMD Ryzen 7 9800X3D, AMD Radeon RX 9070 XT e Windows 11, a dicembre 2026.
- **Condizioni:** client di LoL chiuso ed entrambe le applicazioni a riposo dopo l'avvio.
- **Campionamento:** ogni secondo per 60 s, su tutti i processi di ciascuna applicazione, con `Get-Process`. La RAM è memoria **privata** (`PrivateMemorySize64`), che non conta due volte le DLL condivise. La CPU è la percentuale sul totale dei core logici.
- **Avvio:** tempo fino a quando il processo ha una finestra. In U.GG è la prima finestra, prima di caricare il contenuto.
- **Disco:** U.GG in `%LOCALAPPDATA%\Programs\U.GG` e `%APPDATA%\U.GG`. Per Bronze Planner sono l'eseguibile e la sua cartella dei dati.

Sono misure di una sola macchina e indicative. U.GG offre più funzioni (overlay dentro il gioco, tier list, ecc.).
</details>

**Perché è così leggero:**
- Rust, senza runtime né browser integrato.
- La finestra viene disegnata dalla CPU con [egui](https://github.com/emilk/egui) + `egui_software_backend`, senza caricare il driver grafico (circa 250 MB con OpenGL su AMD). Inoltre è un processo separato che esiste solo finché la finestra è aperta.
- Gli overlay sono finestre a livelli di Win32 disegnate con GDI.

## Installazione

**Requisiti:** Windows 10 o 11 a 64 bit e League of Legends. Non serve installare altro: è un unico `.exe` senza dipendenze. Non usa .NET, Electron, browser né Visual C++ Redistributable, perché il runtime C è incluso e il resto sono DLL di Windows.

1. Scarica `bronzeplanner.exe` dall'[ultima release](https://github.com/AndoniRueda/BronzePlanner/releases/latest).
2. **Fai doppio clic.** La prima volta si installa da solo e apre la finestra:
   - viene copiato in `%LOCALAPPDATA%\bronzePlanner`;
   - viene aggiunto al menu Start, così lo trovi cercando "Bronze Planner" in Windows;
   - viene aggiunto all'avvio di Windows, solo per il tuo utente e senza permessi di amministratore;
   - resta in esecuzione con un'icona nella barra delle applicazioni.

   Dopo puoi eliminare il file scaricato.

> L'eseguibile non è firmato, quindi Windows SmartScreen può mostrare un avviso la prima volta: «Ulteriori informazioni» → «Esegui comunque». Puoi verificare lo SHA-256 riportato nella release. Se vuoi sapere esattamente cosa fa, il codice è qui: l'`.exe` di ogni release viene compilato da GitHub Actions a partire da questo repository, e puoi compilarlo anche tu (vedi [Compilare](#compilare)).

- **Aggiornare:** è automatico dalla v0.1.3 ([come funziona](#aggiornamenti-automatici)). Se arrivi da una versione precedente, fai doppio clic sul nuovo `.exe` un'ultima volta: sostituisce il precedente e mantiene le tue impostazioni.
- **Aprire la finestra:** clic sull'icona nella barra delle applicazioni.
- **Disinstallare:** da **Impostazioni di Windows → App → App installate**, oppure con il pulsante **Disinstalla** in **Impostazioni**. Elimina anche la configurazione e lo storico.

Da un terminale ci sono anche dei comandi:

| Comando | Cosa fa |
|---|---|
| `bronzeplanner.exe` | Come il doppio clic. |
| `bronzeplanner.exe install` | Installa (o aggiorna), attiva l'avvio con Windows e avvia, senza aprire la finestra. |
| `bronzeplanner.exe uninstall` | Lo disinstalla del tutto: lo ferma, lo rimuove dall'avvio di Windows, dal menu Start e da «App installate», ed elimina la sua cartella. |
| `bronzeplanner.exe stop` | Ferma l'istanza in esecuzione. |
| `bronzeplanner.exe ui` | Apre la finestra. |
| `bronzeplanner.exe console` | Esegue dalla cartella corrente mostrando il log (debug, senza installare). |

La configurazione si trova in `%LOCALAPPDATA%\bronzePlanner\config.json` e si modifica dalla scheda **Impostazioni**. Il log è nella stessa cartella.

### Compilare

Ti serve Rust stable con la toolchain MSVC.

```powershell
cargo build --release      # target\release\bronzeplanner.exe
cargo test                 # tests unitarios
cargo test -- --ignored    # tests reales contra OP.GG y amitilted
```

Le release vengono firmate con `cargo run --example release_sign -- sign <versione> bronzeplanner.exe`, che usa la chiave privata dell'autore (fuori dal repository) e crea il `.sig` che viene caricato insieme all'`.exe`. Una release senza firma valida non si installa da sola.

## Come funziona

```
 cliente de LoL ──LCU (127.0.0.1, WebSocket)──► Bronze Planner ──HTTPS──► OP.GG MCP (builds, perfiles)
                                                     │
 partida ──Live Client Data API (127.0.0.1:2999)─────┤──► overlays Win32 (habilidad, oro, CS)
                                                     │
                                                     ├──HTTPS──► amitilted.com (tabla de CS, cada X días)
                                                     │
                                                     └──HTTPS──► GitHub (versiones nuevas, firmadas)
```

- **Client.** Legge il `lockfile` del client e ascolta i suoi eventi tramite l'API locale (LCU). Con il client chiuso controlla il `lockfile` solo ogni 5 s.
- **Build.** Le richiede al server MCP pubblico di OP.GG non appena passi il mouse su un campione e le applica quando lo blocchi.
- **Overlay.** Usano la [Live Client Data API](https://developer.riotgames.com/docs/lol#game-client-api_live-client-data-api) ufficiale di Riot: livello, oggetti, CS e oro degli oggetti.
  - Per la differenza d'oro cerca il tabellone in uno screenshot (i ritratti dei campioni). Così sa dove si trova e in che ordine sono le righe.
  - Tutti gli overlay sono finestre trasparenti ai clic che non prendono mai il focus.
- **Nessun trucco.** Non legge né scrive la memoria del gioco, non inietta codice e non usa hook di DirectX né della tastiera. Usa solo API locali ufficiali e ciò che si vede già sullo schermo.

## Aggiornamenti automatici

Bronze Planner si aggiorna da solo, senza che tu debba fare nulla:

1. All'avvio e poi una volta al giorno chiede a GitHub l'ultima release di questo repository.
2. Se c'è una versione più recente, scarica l'`.exe` e la sua firma (`bronzeplanner.exe.sig`).
3. **La installa solo se la firma è dell'autore.** Ogni versione viene firmata con una chiave Ed25519 che non si trova su GitHub, e il programma contiene al suo interno la chiave pubblica per verificarla. La firma copre il contenuto dell'`.exe` e il suo numero di versione. Così, anche se qualcuno entrasse nell'account GitHub, non potrebbe far passare un eseguibile modificato né spacciare una versione vecchia per nuova.
4. La installa con LoL chiuso o nel menu principale e con la finestra di Bronze Planner chiusa, **mai nella selezione dei campioni né in partita**. Richiede meno di un secondo e mantiene le tue impostazioni.
5. Quando apri la finestra vedrai «Aggiornato alla v…», con le novità della versione.

Si può disattivare in **Impostazioni → Aggiornamenti**, dove c'è anche un pulsante **Cerca ora** (anche nel menu dell'icona nella barra delle applicazioni). Ciò che cerchi manualmente viene installato anche se l'aggiornamento automatico è disattivato.

## Norme di Riot

Riot non permette strumenti che forniscano informazioni sulla partita che il giocatore non avrebbe da solo, soprattutto nelle classificate. Bronze Planner usa solo l'API locale ufficiale e ciò che si vede già sullo schermo:
- **Build, abilità e CS/min** sono dati pubblici o tuoi, come quelli di qualsiasi sito di build.
- **La differenza d'oro** si calcola solo con gli oggetti che il gioco mostra mentre vedi ciascun avversario, e ricorda gli ultimi visti proprio come fa il tabellone.
- **Non fa** ciò che Riot vieta: timer di incantesimi, ultimate o giungla, stime dell'MMR, né mostrare dati di giocatori che Riot nasconde. Nella selezione del campione delle classificate i nomi sono nascosti, quindi le etichette e i premade compaiono solo nella schermata di caricamento, quando il gioco già li mostra.
- **Accettare la partita** risponde solo all'avviso del client ed è disattivato per impostazione predefinita.

Ciononostante, Riot non ha approvato espressamente la differenza d'oro (nemmeno quella di squadra), quindi **nelle classificate non viene mostrata**. Lo capisce dalla coda indicata dal client, e se non riesce a saperlo non la mostra comunque. Se vuoi vederla anche lì, attivala in **Impostazioni → In partita → Anche nelle classificate**, a tuo rischio. Nelle normali, ARAM e altre code funziona sempre.

## Privacy e sicurezza

Si connette solo a questi servizi, sempre tramite HTTPS:

| Destinazione | Per cosa | Quando |
|---|---|---|
| `127.0.0.1` (LCU e porta 2999) | Client e partita | Con LoL aperto |
| `mcp-api.op.gg` | Build, ranghi e storico | Nella selezione dei campioni e quando cerchi profili |
| `raw.communitydragon.org` | Icone e nomi di rune, oggetti e campioni | Solo con il client chiuso; con il client aperto vengono letti dal client stesso |
| `amitilted.com` | Tabella dei CS per rango | Ogni 7 giorni (regolabile; 0 = mai) |
| `api.github.com` e `github.com` | Cercare e scaricare nuove versioni di Bronze Planner | All'avvio e una volta al giorno (disattivabile) |

- La cronologia PL (`lp.json`) e la configurazione sono salvate solo sul tuo computer.
- Nessuna telemetria, account o chiave API. Non salva password: quella della LCU la genera il client a ogni sessione, viene letta dal `lockfile` e usata solo verso `127.0.0.1`.
- Il certificato autofirmato del client viene accettato solo per `127.0.0.1`. Le connessioni esterne convalidano TLS normalmente, e quelle locali non seguono i reindirizzamenti.
- Prima della pubblicazione è stato fatto un audit di sicurezza del codice, e la CI esegue `cargo audit` e `clippy -D warnings` a ogni modifica.

## Fonti dei dati

- **Build, profili e storico:** [OP.GG](https://op.gg), tramite il suo server MCP pubblico.
- **Icone:** client di LoL e [CommunityDragon](https://communitydragon.org).
- **CS al minuto di riferimento per rango e ruolo:** [amitilted.com — CS per minute by rank](https://amitilted.com/stats/cs-per-minute). Sono partite solo/duo del Nord America calcolate a partire dall'API ufficiale di Riot.
  - Il programma include una copia della tabella (patch 25.24–26.20) e la aggiorna dalla pagina ogni X giorni (configurabile nelle Impostazioni).
  - Il confronto avviene con il «giocatore tipico» (la mediana) del rango scelto.

## Autore

Creato da **Andoni Rueda** ([@AndoniRueda](https://github.com/AndoniRueda)).

## Licenza

[MIT](LICENSE) © 2026 Andoni Rueda.

<sub>Bronze Planner non è sostenuto da Riot Games e non riflette le opinioni di Riot Games né di chiunque sia ufficialmente coinvolto nella produzione o nella gestione delle proprietà di Riot Games. Riot Games e tutte le proprietà associate sono marchi commerciali o registrati di Riot Games, Inc. OP.GG, U.GG e amitilted.com sono di proprietà dei rispettivi titolari; Bronze Planner non è affiliato a essi.</sub>

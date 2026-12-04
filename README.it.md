<p align="center"><img src="assets/cartacolibri-logo.png" width="320" alt="CartaColibri — Biblioteca IA locale"></p>

<p align="center"><b>I tuoi documenti, ricercabili e spiegati — 100 % in locale.</b></p>

<p align="center">[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · <b>Italiano</b> · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)</p>

CartaColibri è una biblioteca IA locale costruita sul motore Colibrì. Indicizza le cartelle che scegli, ti permette di cercarvi in un lampo e poi chiede a un modello linguistico locale di riassumere, estrarre dati o sintetizzare gruppi dei tuoi file — citando sempre il file sorgente. Nulla lascia il tuo computer e i tuoi originali non vengono mai modificati.

## I tuoi primi 5 minuti

Non serve alcuna esperienza. Tre passaggi e avrai cercato e riassunto i tuoi file.

1. **Avvialo.** Decomprimi lo zip portatile ed esegui il programma di avvio, oppure digita `cartacolibri start` in un terminale. Il browser mostra la pagina locale, `http://127.0.0.1:8765/`.
2. **Aggiungi una cartella.** Nella pagina apri **Library**, digita il percorso di una cartella come `~/Documents` e fai clic su **Add folder**. La prima indicizzazione di una cartella grande può richiedere qualche minuto. I tuoi file vengono solo letti, mai modificati.
3. **Cerca, poi chiedi.** Apri **RAG-fetch**, cerca una parola, seleziona alcuni file e crea un gruppo. Poi apri **RAG-CARTA**, scegli **Summarize** e fai clic su **Run**. Non hai ancora installato un modello IA? Seleziona **Offline mode (no model)** e prova comunque.

Preferisci il terminale? Gli stessi tre passaggi:

```bash
cartacolibri start                 # step 1 - leave this window open (use a second one for the rest)
cartacolibri add ~/Documents       # step 2
cartacolibri group set Demo ~/Documents
cartacolibri summarize "main points" --group Demo --mock   # step 3 - --mock = no AI model needed
```

## Cosa fa

- **Library** — ogni documento locale con la sua posizione; aggiungi o rimuovi cartelle, carica file, visualizzali, salva facoltativamente il testo OCR.
- **RAG-fetch** — indice di testo completo incrementale in stile DocFetcher (parole, “frasi”, prefisso*, AND/OR/NOT, filtri per tipo, dimensione, posizione) e **gruppi** di file riutilizzabili.
- **RAG-CARTA** — tre attività locali su un gruppo: **riassumere**, **estrarre** (tabella o JSON, “NOT FOUND” invece di supposizioni), **sintetizzare** (temi, punti comuni, contraddizioni). Ogni risposta cita [S1], [S2]… ed elenca le sue fonti.
- **Riservato per progettazione** — nessun cloud, nessuna telemetria; gli originali vengono solo letti. 27 lingue: EN, RO, FR, IT, ES, PT, DE, HU, UK, TR, CRH, RU, SR, SK, BG, HR, EL, YI, CS, PL, HY, RUE, SQ, MK, RMY, EO, LA.
- **web-grab** — un piccolo browser in Rust (clean-room) con schede che conosce la tua biblioteca: un distintivo quando una pagina è già salvata (e quando è cambiata), documenti correlati mentre navighi, salvataggio con un clic, domande al tuo Colibrì locale su una pagina — o su tutte le schede aperte, con citazioni. Un comando e un bookmarklet coprono gli altri browser. Inoltre: 🖍 evidenziazioni memorizzate con la pagina, 👁 pagine sorvegliate con un diff di ciò che è cambiato (`cartacolibri webwatch`), un'istantanea HTML di ogni salvataggio, una cronologia ricercabile facoltativa (`cartacolibri history on`), 🗂📝📊 riassumere o estrarre tra le schede, e `?domanda` nella barra degli indirizzi per interrogare l'intera biblioteca.

## Funzioni avanzate

- **Trova** — una barra di avanzamento in tempo reale durante l'indicizzazione; “intendevi…?” per i refusi, con suggerimenti a chip quando nulla corrisponde; duplicati elencati e un motivo chiaro per ogni file saltato. Digita i filtri direttamente nella casella (`ext:pdf`, `path:`, `size:>1mb`, date `after:`/`before:`, espressioni regolari `re:`), seleziona **Smart search** per aggiungere parole correlate e vedi quanti risultati ha ogni tipo di file.
- **Organizza** — tag, una stella e una nota privata su ogni documento; sopravvivono alla re-indicizzazione. Vedi i documenti correlati, quelli aperti di recente e più spesso, e salva le ricerche come raccolte intelligenti.
- **14 attività** — confrontare, cronologia, glossario, schema, azioni, FAQ, flashcard, quiz, tradurre, spiegare, contraddizioni, più riassumere, estrarre e sintetizzare. Seleziona **verify citations** per segnalare le frasi che le fonti non sostengono, e scegli la lingua della risposta.
- **Chat** — poni domande di approfondimento su tutta la biblioteca o su un solo gruppo. Le risposte citano le fonti oppure dicono onestamente “non trovato nei tuoi documenti” invece di tirare a indovinare. Ogni risposta mostra un punteggio **Grounding** e segnala le frasi o i numeri che le fonti non sostengono. Seleziona “Each question on its own” per non avere memoria, oppure limita i documenti a un intervallo di tempo.
- **Condividi e proteggi** — esporta un gruppo, un tag o una ricerca in Markdown, CSV, JSON o zip, con citazioni; una vista Stats con grafici e una linea temporale; un Backup in un solo file con checksum; Check/Repair per l'indice.
- **Porta dentro le cose** — importa segnalibri del browser, una cartella Obsidian, Zotero/BibTeX, CSV di Pocket/Raindrop o esportazioni di Evernote, e segui i feed RSS/Atom (OPML in entrata e in uscita): diventano note ricercabili. Anche e-mail, calendario, sottotitoli e notebook vengono indicizzati.
- **Approfondimento** — “Conflicts” (stessa frase, numero o data diversi), “Topic map” (bolle), “What's new” da una data, “Compare 2” documenti, “Names & numbers” (e-mail, link, importi, date, telefoni), “Dossier” su un nome e “Fact-check my text” rispetto alla tua biblioteca.
- **Automatizza e collega** — `digest` riesegue una ricerca salvata e segnala solo ciò che è nuovo (ripete, aggiunge a un file, riassume o salva un file e-mail); `mcp` permette ad altre app di IA di cercare, leggere, interrogare, verificare fatti e consultare dossier nella tua biblioteca, in sola lettura.
- **Copie e date** — “Duplicates” (documenti che sono copie o quasi-copie, con quanto si somigliano) e “Chronology” (ogni frase datata in ordine temporale).

## Novità della 0.2.0-alpha.13

- **Scrittura a mano: pagine storte, capovolte e rigate si leggono meglio** — Una pagina fotografata di sbieco viene prima raddrizzata, le righe di un quaderno vengono eliminate e il tavolo e i margini vuoti vengono ritagliati, così la scrittura riempie l'immagine. Se la prima striscia non somiglia a una lingua, la pagina viene provata ruotata di un quarto, di mezzo giro e di tre quarti e si conserva la posizione migliore: una foto scattata di lato o una scansione inserita capovolta non ritorna più come un nonsenso. Le pagine alte vengono tagliate tra le righe di testo, mai attraverso una, e le letture di ogni striscia vengono confrontate separatamente, così una pagina lunga è controllata riga per riga. I nomi di `handwriting-words.txt` vengono riportati alla tua grafia quando la lettura li ha scritti senza segni diacritici o con una lettera sbagliata, ș e ț del rumeno escono sempre con la virgola (mai con la cediglia), le chiacchiere del modello, le ripetizioni infinite e i caratteri invisibili vengono rimossi, e il prompt ora conosce la scrittura e l'ortografia antica della lingua (Kurrent per il tedesco, rumeno antico). Per la lettura più accurata imposta `COLI_HANDWRITING_QUALITY=max`: una terza lettura ad alto contrasto, ciascuna delle tre richiesta in modo diverso (lettera per lettera, prima cifre e date), e una votazione.

## Novità dalla 0.2.0-alpha.3 alla alpha.12

- **Filtri direttamente nella casella di ricerca** — Digita `ext:pdf`, `path:contracts`, `size:>1mb`, `after:2025-01`, `before:2025-06-30` o `re:INV-\d+` (un'espressione regolare) accanto alle tue parole e i risultati si restringono. Funzionano nella pagina web, da riga di comando e tramite l'API.
- **Smart search** — Seleziona “Smart search” e la tua IA locale aggiunge qualche sinonimo e parola correlata (come un semplice OR, così le corrispondenze esatte restano in cima). Le parole aggiunte compaiono sotto la casella. Senza un motore in esecuzione, ottieni semplicemente la ricerca normale.
- **Chat a domanda singola** — Seleziona “Each question on its own” e la chat dimentica le domande precedenti: ogni risposta proviene solo dai tuoi documenti, con le sue fonti.
- **Un server MCP per altre app di IA** — `cartacolibri mcp` permette ad altre applicazioni di IA di cercare nella tua biblioteca, leggere un documento e porre domande su di esso tramite il Model Context Protocol. È in sola lettura, gira sul tuo computer e raggiunge solo i documenti che la ricerca ha restituito.
- **Un digest di ciò che è nuovo** — `cartacolibri digest NAME` riesegue una ricerca salvata e segnala solo i documenti comparsi dall'ultima volta. Aggiungi `--every 60` per ripetere ogni ora, `--out report.md` per aggiungere a un file e `--summarize` per ottenere un breve riassunto dalla tua IA locale.
- **Sapere quanto fidarsi di una risposta** — Ogni risposta della chat ora mostra un punteggio “Grounding”: quanto di ciascuna frase si trova davvero nelle fonti che cita, con le frasi da ricontrollare e i numeri che non compaiono in nessuna fonte.
- **Confronta due documenti e vedi ogni nome e numero** — Seleziona due documenti e premi “Compare 2” per vedere, frase per frase, che cosa differisce tra due versioni. “Names & numbers” elenca ogni e-mail, link, importo, data e numero di telefono della tua biblioteca, e dove compare. Da riga di comando: `compare` ed `entities`.
- **Individua contraddizioni, vedi la mappa degli argomenti, segui ciò che è cambiato** — “Conflicts” elenca frasi di documenti diversi che coincidono tranne che per un numero o una data (500 contro 550). “Topic map” raggruppa i tuoi documenti in base al loro argomento. “What's new” elenca ciò che è cambiato da una data. Da riga di comando: `conflicts`, `topics`, `changes --since`.
- **Verifica i fatti del tuo testo rispetto alla tua biblioteca** — Incolla una bozza in “Fact-check my text” e ogni frase viene marcata come supportata, parzialmente supportata, numeri diversi o non trovata, con le migliori prove dei tuoi documenti. “Dossier” raccoglie tutto ciò che la tua biblioteca dice su un nome o un termine, con date e importi. Le altre app di IA ottengono entrambi tramite il server MCP.
- **Chiedi su un intervallo di tempo e ricevi digest come file e-mail** — Nella chat scegli “Documents from … to …” e la risposta proviene solo dai documenti modificati in quel periodo (CLI: `chat --since --until`). La mappa degli argomenti è ora un'immagine di bolle su cui puoi fare clic. `digest --mail-to you@example.org` salva inoltre ogni rapporto come file e-mail nella cartella della posta in uscita; aggiungi `--sendmail` per consegnarlo al programma di posta del tuo computer. Nient'altro lascia il tuo computer.
- **Collega i servizi di chat che conosci e confrontali** — `cartacolibri providers` elenca Ollama, LM Studio, Mistral, OpenAI, Gemini, Cohere, NVIDIA, Claude e Meta; `--provider NAME:MODEL` ne usa uno per chat e attività, e `versus` pone a più servizi la stessa domanda sugli stessi passaggi. I servizi cloud richiedono `--allow-cloud` e una chiave, perché i tuoi passaggi vengono inviati a loro.
- **Cronologia della chat e un pulsante verso il browser web-grab** — Sotto la chat c'è ora un elenco delle tue conversazioni passate: cercale, aprine una per leggerla e riprendere da dove ti eri fermato, eliminane una o tutte. Sono conservate solo nel tuo browser. In “Bring things in” un nuovo pulsante apre il browser web-grab sulla stessa biblioteca. Puoi anche salvare l'intera cronologia in un unico file e reimportarla; è lo stesso formato aperto usato da Colibri Companion ([docs/CHAT-HISTORY.md](../CHAT-HISTORY.md)).
- **OCR con LegatorOCR, “Delete selected”, motivi di salto leggibili** — Scansioni e foto ora possono essere lette tramite LegatorOCR, lo stesso programma usato da Colibri Companion (tesseract funziona ancora). Un nuovo pulsante “Delete selected”, `cartacolibri forget` e una ✕ accanto ai file saltati li tolgono dalla biblioteca per sempre, senza toccare i file. I motivi per cui un file è stato saltato ora compaiono nella tua lingua, e il limite di dimensione di 80 MB può essere aumentato con CARTACOLIBRI_MAX_FILE_MB.
- **Trova le copie e leggi la tua biblioteca come linea temporale** — “Duplicates” elenca i documenti che sono copie o quasi-copie l'uno dell'altro, con quanto si somigliano. “Chronology” mette ogni frase datata della tua biblioteca in ordine temporale, con il documento da cui proviene. Da riga di comando: `dupes`, `chronology`.
- **Cerca per significato, misura la tua ricerca, più formati** — `embed` prepara la ricerca per significato con il modello di embedding del tuo motore locale; `search --mode hybrid` trova poi testi che usano parole diverse dalla tua domanda, ed `eval` misura quanto bene ogni modalità trova ciò che ti aspetti. Nuovi formati: tar e tar.gz, fogli e presentazioni OpenDocument, file Office con macro, e i vecchi doc, xls e ppt tramite antiword, catdoc o LibreOffice. Gli strumenti sull'intera biblioteca (nomi e numeri, copie, conflitti, argomenti) sono passati da minuti a meno di un secondo su 20.000 documenti, e i filtri ora vedono l'intera biblioteca.
- **Pulsanti che dicono la verità, e basta con il taglio dopo 10 minuti** — “Open the web-grab browser” ora verifica che il browser si sia davvero aperto e, in caso contrario, mostra il motivo che ha dato. Un nuovo pulsante “Open LegatorOCR” accanto alle opzioni OCR apre la finestra di LegatorOCR. Un'attività o una chat lunga (un modello grande su un gruppo grande può richiedere molti minuti) non viene più interrotta dalla pagina dopo 10 minuti con “The operation was aborted”: conta solo il limite del motore stesso, e un timer mostra da quanto tempo è in corso.
- **LegatorOCR trova la sua strada e legge intere le scansioni larghe** — CartaColibri ora cerca LegatorOCR accanto a sé, in una cartella `App` e nelle cartelle di un download decompresso, e si accorge di una copia che aggiungi senza riavviare. Le scansioni JPG larghe non vengono più tagliate in due, quindi nessuna riga va persa, e i PDF scansionati vengono letti tramite OCR anche quando poppler è installato. “Open LegatorOCR” crea inoltre una cartella `from-legatorocr` che appartiene alla tua biblioteca: salvaci un PDF o un testo e si unisce alla biblioteca alla successiva indicizzazione.
- **Salva da LegatorOCR direttamente nella tua biblioteca** — Quando LegatorOCR viene aperto da CartaColibri, il suo menu File ora offre “Save PDF to the CartaColibri library”. Il PDF va nella cartella `from-legatorocr` della tua biblioteca senza finestra di dialogo (un nome già esistente riceve -2, -3, … così nulla viene sostituito) e viene indicizzato con il resto. Serve una build di LegatorOCR che contenga la nuova voce di menu; quelle più vecchie funzionano ancora, devi solo salvare a mano in quella cartella.
- **Ordina la biblioteca e i risultati per qualsiasi colonna** — Fai clic sull'intestazione di una colonna nell'elenco della biblioteca o nei risultati di ricerca per ordinare: nome dalla A alla Z, tipo, dimensione (prima i più grandi) o posizione. Un secondo clic inverte l'ordine, un terzo ripristina l'ordine originale (per i risultati: per rilevanza). La freccia nell'intestazione mostra la direzione, le intestazioni funzionano con la tastiera (Tab, poi Invio o Spazio) e gli screen reader annunciano l'ordine.
- **Ciò che LegatorOCR salva entra da solo nella biblioteca, e puoi rinominare i documenti** — I file salvati da LegatorOCR nella cartella `from-legatorocr` della biblioteca vengono ora raccolti automaticamente: entro pochi secondi dal completamento del file viene indicizzato e compare nell'elenco, e un messaggio dice quanti ne sono arrivati. Non serve premere “Update index”. Un nuovo pulsante Rename accanto a Delete selected rinomina il file stesso nella sua cartella (l'estensione viene mantenuta, un nome già preso viene rifiutato) e la voce della biblioteca e qualsiasi gruppo che lo elenca lo seguono, quindi nulla viene reindicizzato.
- **Leggi lettere manoscritte e tieni solo gli eventi** — Attiva “Read handwriting” (nel pannello laterale, oppure `--handwriting`, oppure `CARTACOLIBRI_HANDWRITING=1`) e le foto o le scansioni di lettere manoscritte vengono inviate al tuo motore IA, che guarda l'immagine e trascrive il testo; quel testo viene indicizzato ed è ricercabile come qualsiasi documento. Se il modello non può vedere le immagini, si usa l'OCR ordinario. Una nuova attività, Letters: events only (`cartacolibri task letters`), scrive poi un riassunto che conserva solo ciò che è accaduto — chi, che cosa, quando, dove — e omette saluti, sentimenti e opinioni; una parola che il modello non ha saputo leggere resta [illegible] e non viene mai indovinata. Il modello è il primo elencato dal tuo motore, oppure `COLI_VISION_MODEL`. Per leggere nel modo migliore possibile, l'immagine viene prima raddrizzata e le sue ombre uniformate, le pagine alte vengono tagliate in strisce sovrapposte, ogni pagina viene letta due volte (migliorata e normale) e le due letture vengono confrontate parola per parola; le parole dubbie sono marcate [?word], e nomi, numeri e date non vengono mai indovinati. Il miglior modello di visione elencato dal tuo motore viene scelto da solo, un elenco di nomi e luoghi in `handwriting-words.txt` (uno per riga, nella cartella dati di CartaColibri) aiuta il modello a scriverli correttamente, `COLI_HANDWRITING_LANG` gli indica la lingua, e ogni lettura viene conservata così una pagina non viene mai letta due volte. Funzionano anche le immagini TIFF e BMP, e `COLI_HANDWRITING_QUALITY=fast` scambia accuratezza con velocità. Le immagini vanno solo a un motore su questo computer o sulla tua rete locale (altrove serve `COLI_ALLOW_CLOUD=1`), una pagina vuota non viene mai inviata al modello, e una pagina che fallisce a metà riprende da dove si era fermata.

## Novità della 0.2.0-alpha.2

- **L'indirizzo del motore funziona e basta** — `http://127.0.0.1:8000` e `http://127.0.0.1:8000/v1` vanno entrambi bene. CartaColibri legge l'elenco dei modelli da `/v1/models`, sceglie da solo il modello caricato e non ha più bisogno di una pagina `/health`. Questo risolve il messaggio “AI engine not running (404)”.
- **Trova da solo la tua IA** — CartaColibri cerca un motore in esecuzione su questo computer: le impostazioni di Colibri Companion, un file di individuazione, poi le consuete porte locali (8000, 8080, 11434, 1234, 8001, 5000). Vengono sondati solo indirizzi di loopback. Apri ⚙ per vedere cosa è stato trovato, oppure premi “Start Colibri Companion”.
- **Stato e velocità in tempo reale** — L'intestazione mostra il modello in esecuzione e se è stato trovato automaticamente, aggiornato ogni pochi secondi. Sotto ogni risposta vedi i token usati e la velocità; sotto i 3 token/s ricevi un suggerimento di scegliere un modello più piccolo. Le richieste vanno al motore una alla volta.
- **Pagine web dalla finestra di importazione** — In “Bring things in” i feed di notizie hanno ceduto il posto a web-grab: incolla un indirizzo e salva la pagina come un unico file HTML o MHTML autonomo nella tua biblioteca. I feed ci sono ancora, ripiegati.
- **Tre pulsanti nel browser web-grab** — “Save to folder” conserva la copia di testo nella tua biblioteca, “Grab website HTML” salva la pagina (Maiusc+clic per MHTML), “PDF” la stampa in PDF. Il PDF è silenzioso su Linux; su Windows e macOS si apre la finestra di stampa e scegli “Salva come PDF”.
- **Le pagine salvate sono ricercabili** — I file `.mhtml` e `.html` vengono indicizzati con il set di caratteri corretto, quindi una pagina salvata si trova come qualsiasi documento. Le parti di una pagina che risiedono su indirizzi privati non vengono mai scaricate né collegate.

## Avvio rapido

Compilalo (o scarica lo zip portatile) e avvia la pagina locale. Per le attività IA esegui anche il motore Colibrì con un modello che stia nella tua RAM (vedi la sua documentazione):

```bash
git clone https://github.com/chiuta/CartaColibri
cd CartaColibri
cargo build --release                       # Rust 1.90+, or use the portable zip
./target/release/cartacolibri serve         # then open http://127.0.0.1:8765/
coli web --model ~/colibri-models/<model>   # Colibrì engine, only for the AI tasks
```

Oppure usa la riga di comando, senza bisogno di alcun modello per provare (`--mock` è un ripiego offline):

```bash
cartacolibri add ~/Documents
cartacolibri search "contract*" --ext pdf,docx
cartacolibri group set Contracts ~/Documents/contracts
cartacolibri synthesize "payment terms" --group Contracts --save --mock
cartacolibri grab https://example.org/article      # web-grab (command line)
cartacolibri-browser https://example.org           # web-grab (browser)
```

## Altri comandi

| Comando | Cosa fa |
|---|---|
| `start [--folder F] [--port N] [--no-open] [--no-serve]` | Avvio guidato: scegli una cartella, indicizzala, apri la pagina web. |
| `doctor` | Controlla il motore, l'OCR, gli strumenti PDF, il disco e la porta, e stampa la correzione esatta per ogni problema. |
| `add FOLDER`, `remove FOLDER`, `folders`, `index [FOLDER]`, `problems` | Registra o dimentica una cartella (i file non vengono mai toccati), elenca le cartelle, reindicizza ed elenca i file che non è stato possibile leggere. |
| `watch [--interval S]` | Mantiene l'indice aggiornato: ripete la scansione delle cartelle ogni S secondi. |
| `search QUERY [--ext pdf,txt] [--min-kb N] [--max-kb N] [--path P] [--group G] [--mode bm25\|semantic\|hybrid] [--json]` | Cerca nella biblioteca. Parole, "frasi", prefisso*, AND/OR/NOT, e filtri direttamente nella query: `ext:pdf` `path:contracts` `size:>1mb` `after:2025-01` `before:2025-06-30` `re:INV-\d+`. |
| `list [--group G] [--json]`, `group set/list/show/rm/from-search` | Elenca i documenti; i gruppi sono insiemi di documenti con nome su cui puoi cercare o fare domande. |
| `summarize`, `extract`, `synthesize` (same options as `task`, with `--fields`) | Scorciatoie per le tre attività principali: riassumere ogni documento, estrarre campi, o combinarne diversi in un'unica risposta. |
| `grab URL`, `bookmarklet` | Salva una pagina web nella biblioteca (HTML, MHTML o PDF); il bookmarklet lo fa da qualsiasi browser. |
| `serve [--port N] [--url ENGINE]` | Avvia la pagina web su questo computer (http://127.0.0.1:PORT). |
| `completions bash\|zsh\|fish\|powershell`, `import-json FILE` | Stampa uno script di completamento con tabulazione per la tua shell; reimporta tag, stelle, note e gruppi esportati come JSON. |
| `task NAME [request] --group G \| --tag T \| --query Q [--mock] [--verify] [--lang xx] [--save md\|html\|txt]` | le 14 attività (compare, timeline, glossary, outline, actions, faq, flashcards, quiz, translate, explain, contradictions, summarize, extract, synthesize); `--verify` marca le frasi il cui `[S#]` non è sostenuto dal testo |
| `chat [--group G] [--since DATE] [--until DATE] [--lang xx] [--fallback]` | domande a più turni sulla tua biblioteca; le risposte sono citate, oppure dicono “not found in your documents” |
| `tag add/rm/list/show`, `star [--off]`, `note` | la tua organizzazione personale, conservata attraverso la re-indicizzazione |
| `saved add/list/run/rm` | ricerche salvate / raccolte intelligenti |
| `recent`, `related PATH` | ciò che hai aperto di recente; documenti simili |
| `export [--saved NAME] --format md\|csv\|json\|zip` | condividi un gruppo, un tag o una ricerca salvata con citazioni |
| `backup OUT [--index]`, `backup-check ZIP`, `restore ZIP` | backup in un solo file con checksum; verificalo; ripristinalo |
| `verify [--repair]` | controlla l'indice; con `--repair`, lo ricostruisce dai tuoi file |
| `stats`, `timeline` | numeri sulla tua biblioteca; documenti per mese |
| `import PATH` | segnalibri `.html`, cartella Obsidian, `.bib`, `.csv` di Pocket/Raindrop, `.enex` di Evernote |
| `feeds add/list/rm/poll`, `feeds opml-import/opml-export` | abbonamenti RSS/Atom salvati come note |
| `webwatch`, `history` | pagine web sorvegliate con un diff; cronologia di navigazione facoltativa |
| `forget PATH… \| --list \| --undo PATH…` | Toglie i file dalla biblioteca per sempre (come “Delete selected” nella pagina web): i file stessi non vengono mai toccati e una re-indicizzazione non li riporta. `--list` li mostra, `--undo` li riammette. |
| `providers [--json]` | Elenca i servizi di chat che puoi collegare (Ollama, LM Studio, Mistral, OpenAI, Gemini, Cohere, NVIDIA, Claude, Meta) e quali sono pronti. Usane uno con `--provider NAME[:MODEL]` su `chat`, `task`, `summarize`…; quelli cloud richiedono anche `--allow-cloud` e una chiave, perché i tuoi passaggi vengono inviati a loro. |
| `versus "QUESTION" [--providers mock,colibri,ollama:llama3.2,mistral:MODEL…] [--group G] [--lang xx] [--allow-cloud] [--json]` | Pone a più modelli la stessa domanda sugli stessi passaggi e li confronta: tempo, lunghezza, citazioni e quante citazioni sembrano non sostenute, poi ogni risposta. |
| `digest NAME [--every MIN] [--out FILE.md] [--summarize] [--all] [--mail-to ADDR [--sendmail]]` | Riesegue una ricerca salvata e segnala solo i documenti nuovi dall'ultima volta; ripete, aggiunge a un file, riassume con la tua IA locale, o salva un file e-mail nella cartella della posta in uscita. |
| `entities [--kind email\|url\|money\|date\|phone] [--group G] [--json]` | Ogni e-mail, link, importo, data e numero di telefono menzionato dai tuoi documenti, con i documenti in cui compaiono. |
| `compare A B [--json]` | Confronta due documenti frase per frase: quanto si somigliano e che cosa è solo in uno dei due (A e B sono percorsi o le loro terminazioni). |
| `conflicts [--group G] [--json]` | Coppie di frasi in documenti diversi che coincidono tranne che per un numero o una data (500 contro 550): candidati da verificare, non verdetti. |
| `dupes [--group G] [--min 0.6] [--json]` | Trova documenti che sono copie o quasi-copie l'uno dell'altro (esportazioni, bozze, lo stesso file salvato due volte), con quanto si somigliano e quanta parte del più piccolo è contenuta nell'altro. |
| `chronology [--group G] [--limit N] [--json]` | Ogni frase datata della biblioteca in ordine temporale, con il documento da cui proviene (date come 2025-03-12, 12.03.2025 o 12/03/2025, prima il giorno; oppure con il nome del mese in una qualsiasi delle 8 lingue: 12 March 2025, 12 martie 2025). Il conteggio mensile dei documenti è `timeline`. |
| `embed [--embed-model M] [--batch 32] [--limit N] [--reset] [--mock] [--json]` | Prepara la ricerca per significato: il modello di embedding del tuo motore locale trasforma ogni passaggio in un vettore memorizzato nell'indice stesso della biblioteca. Incrementale (solo passaggi nuovi o modificati), riavviabile (`--limit`), e nulla lascia la tua macchina. Poi `search --mode semantic` o `--mode hybrid` (parole e significato fusi) trova testi che usano parole diverse dalla tua domanda. |
| `eval FILE [--modes bm25,semantic,hybrid] [--json]` | Misura quanto bene la ricerca trova ciò che ti aspetti. FILE ha una domanda per riga con i file attesi (`question<TAB>file1,file2`) oppure è JSON (`[{"q": "...", "expect": ["lease.txt"]}]`). Stampa hit@1, hit@5, hit@10 e MRR per ogni modalità, e le domande che non sono state trovate. |
| `topics [--json]` | Raggruppa i documenti in base all'argomento (le loro parole più caratteristiche). |
| `dossier TERM [--json]` | Tutto ciò che la biblioteca dice su un nome o un termine: passaggi per documento, più le date e gli importi trovati in essi. |
| `changes --since DATE [--json]` | Documenti modificati da una data (YYYY, YYYY-MM o YYYY-MM-DD), i più recenti per primi. |
| `factcheck FILE\|- [--json]` | Verifica un tuo testo rispetto alla biblioteca: ogni frase è marcata come supportata, parziale, numeri diversi o non trovata, con le migliori prove. |
| `mcp [--url ENGINE] [--mock]` | Server MCP su stdio perché altre app di IA possano cercare, leggere, interrogare, verificare fatti e consultare dossier nella tua biblioteca (sola lettura). |

## Come si incastra tutto

Livello 0 — le tue cartelle (sola lettura) → RAG-fetch — indice, ricerca, gruppi → RAG-CARTA — attività IA tramite il motore Colibrì.

## Domande frequenti

**Che cosa significa “locale”?**  
Tutto gira sul tuo computer: la pagina, l'indice di ricerca e il modello IA. Funziona anche con il cavo di rete scollegato. L'unica eccezione è web-grab, che scarica le pagine web che gli chiedi.

**I miei dati vengono inviati da qualche parte?**  
No. Non ci sono cloud, account, telemetria né analisi. L'unico traffico che lascia la tua macchina sono le pagine web che chiedi esplicitamente a web-grab di scaricare. I dettagli sono in “Riservatezza e sicurezza”.

**Colibrì non è in esecuzione. Posso comunque usarlo?**  
Sì. La Library e la ricerca non hanno mai bisogno di un modello. Per riassumere, estrarre e sintetizzare, seleziona **Offline mode (no model)** (`--mock` da riga di comando): ottieni una risposta semplice costruita dai tuoi file, con citazioni, ma senza una vera formulazione IA. Per risposte vere, avvia il motore Colibrì.

**Che cos'è Colibrì, e mi serve?**  
[Colibrì](https://github.com/JustVugg/colibri) è un motore locale separato che esegue il modello linguistico. Ti serve solo per le risposte IA. Scegli un modello il cui file sia più piccolo della tua RAM libera e inizia con uno piccolo. Vedi la documentazione di Colibrì.

**Quali file può leggere?**  
Testo e note (txt, md, rst, log, csv, json, yaml, html, rtf), PDF, file Word, OpenDocument, PowerPoint ed Excel (docx, odt, pptx, xlsx), epub e, con l'OCR attivo, immagini e PDF scansionati. Anche e-mail (eml, mbox), calendari e contatti (ics, vcf), archivi zip, tar e tar.gz, fogli e presentazioni OpenDocument (ods, odp), e i vecchi file doc, xls e ppt quando sono installati antiword, catdoc o LibreOffice.

**E le scansioni e le foto di documenti?**  
Attiva l'OCR (`--ocr`, oppure `CARTACOLIBRI_OCR=1`). Richiede `tesseract` installato sul tuo computer, più `pdftoppm` per i PDF scansionati. La pagina ti avvisa quando manca tesseract.

**Come si aggiorna?**  
Versione portatile: scarica il nuovo zip e decomprimilo. Dai sorgenti: `git pull`, poi `cargo build --release`. I tuoi dati in `~/.cartacolibri` restano dove sono e l'indice si aggiorna da solo, solo per ciò che è cambiato.

**Come rimuovo tutto?**  
Elimina la cartella del programma, poi elimina la cartella di stato `~/.cartacolibri` (o dove punta `CARTACOLIBRI_HOME`). Tutto qui: i tuoi documenti non sono mai stati toccati.

**C'è qualcosa di particolare su Windows o macOS?**  
Lo zip portatile esiste per entrambi, ma Linux è il sistema più testato. Il browser web-grab viene compilato nella CI per Windows e macOS e non è mai stato eseguito a mano lì. Windows richiede per esso il runtime WebView2. Se il tuo sistema ti chiede di confermare l'apertura di un programma scaricato, conferma solo se lo hai ottenuto dalla pagina del progetto.

**Perché “alpha”?**  
Perché è giovane: il nucleo funziona ed è testato, ma non su ogni sistema, e i controlli automatici su GitHub non sono ancora verificati. Aspettati qualche asperità, e segnalacela.

**Può cercare per significato, non solo per parole?**  
Sì, facoltativamente. Esegui `cartacolibri embed` una volta: il modello di embedding del tuo motore locale trasforma ogni passaggio in numeri, memorizzati nel file di indice tuo (in seguito vengono rifatti solo i passaggi nuovi o modificati). Poi `search --mode hybrid` (o `semantic`) trova un testo anche quando usa parole diverse dalla tua domanda. Serve un modello di embedding nel motore (per Ollama: `ollama pull nomic-embed-text`). Senza, la ricerca per parole funziona esattamente come prima. `cartacolibri eval` misura quanto bene ogni modalità trova ciò che ti aspetti.

**Che cosa non può fare?**  
Non ha agenti che agiscono da soli, né ricerca sul web, né account utente, né app per telefono, né sincronizzazione tra computer. La ricerca per parole è esatta, ma gli strumenti di approfondimento (conflitti, duplicati, cronologia, nomi e numeri) usano regole su parole e numeri, non comprensione: indicano cose da verificare, non sono verdetti. Le risposte valgono quanto il modello che esegui in locale. Le 8 traduzioni non sono state verificate da madrelingua, e il progetto è alpha. La posta in .msg e .pst non viene letta (esportala in .eml o .mbox), e audio e video non vengono trascritti.

**Come sopravvivono tag, stelle e note alla re-indicizzazione?**  
Non sono memorizzati nell'indice di ricerca. Vivono in un piccolo file a parte, `organize.json`, nella tua cartella `<home>`, legati al percorso di ciascun documento. Quindi **Update index**, una re-indicizzazione completa e persino **Check/Repair** (che ricostruisce l'indice) li lasciano intatti. Se rinomini o sposti un file, conta come un nuovo documento, quindi i tag restano con il vecchio percorso.

**Come faccio backup e ripristino?**  
Apri **Stats** e premi **Download a backup** (seleziona la casella per includere l'indice), oppure esegui `cartacolibri backup my.zip`. È un unico zip con checksum, che contiene i tuoi tag, note, gruppi, ricerche salvate e note importate, mai i tuoi documenti originali. `cartacolibri backup-check my.zip` lo verifica, e `cartacolibri restore my.zip` rimette tutto a posto. Conserva lo zip in un luogo diverso da questo computer.

**Come importo segnalibri, Obsidian o Zotero?**  
Fai clic su **Bring things in** nella Library, oppure esegui `cartacolibri import PATH`. Comprende un'esportazione dei segnalibri del browser (`.html`), una cartella vault di Obsidian, un file `.bib` di Zotero/BibTeX, file `.csv` di Pocket o Raindrop ed esportazioni `.enex` di Evernote. Ogni elemento diventa una piccola nota nella tua biblioteca che puoi cercare, etichettare e citare. I tuoi originali vengono solo letti.

**Come funzionano i feed?**  
In **Bring things in → News feeds**, incolla un indirizzo RSS o Atom e premi **Subscribe**. Quando premi **Check now** (o esegui `cartacolibri feeds poll`), i nuovi elementi vengono salvati come note e indicizzati, così puoi cercarli e fare domande su di essi. Nulla gira da solo in background. Puoi importare ed esportare i tuoi abbonamenti come OPML.

**Che cosa fa “verify citations”?**  
Dopo la risposta dell'IA, CartaColibri rilegge ogni frase. Se una frase non ha una citazione `[S#]`, o la fonte citata non contiene davvero ciò che la frase dice, viene marcata `[unsupported]`. È una rete di sicurezza rapida, non una garanzia: apri comunque la fonte per tutto ciò che è importante.

**Perché una pagina web è stata rifiutata?**  
web-grab scarica solo pagine pubbliche. Gli indirizzi sulla tua macchina o sulla rete privata (`localhost`, `192.168.x.x`, `10.x.x.x` e simili) vengono rifiutati, così una pagina web non può mai ingannarlo facendogli leggere i tuoi servizi interni. Se lo vuoi davvero, per esempio per la tua intranet, avvia CartaColibri con `CARTACOLIBRI_GRAB_LOCAL=1`.

## Quando qualcosa va storto

Prova prima `cartacolibri doctor`: controlla la tua configurazione e ti dice cosa correggere.

| Sintomo | Causa probabile | Cosa fare |
|---|---|---|
| `cartacolibri: command not found` | La cartella del programma non è nel tuo PATH. | Eseguilo con il suo percorso completo, per esempio `./target/release/cartacolibri`, oppure usa il programma di avvio dello zip portatile. |
| La pagina non si apre su `http://127.0.0.1:8765/` | La pagina locale non è in esecuzione, oppure la porta è occupata. | Esegui `cartacolibri start`. Se la porta è occupata, esegui `cartacolibri serve --port 8766` e apri quell'indirizzo. |
| Non sai cosa non va | Manca qualcosa nella configurazione. | Esegui `cartacolibri doctor`: controlla la configurazione e ti dice cosa correggere. |
| Le attività IA dicono di non poter raggiungere Colibrì | Il motore Colibrì non è in esecuzione, oppure è in ascolto su un altro indirizzo (predefinito `http://127.0.0.1:8000`). | Avvialo (`coli web --model ~/colibri-models/<model>`), oppure passa il suo indirizzo con `--url`. Nel frattempo seleziona **Offline mode (no model)**. |
| I nuovi file non compaiono nella ricerca | L'indice non li ha ancora visti. | Fai clic su **Update index**, oppure esegui `cartacolibri index`. `cartacolibri watch` lo mantiene aggiornato automaticamente. |
| Alcuni file sono elencati sotto “Files skipped” | Sono corrotti, protetti, non supportati o scansioni. | Esegui `cartacolibri problems` per vedere perché. Per le scansioni, attiva l'OCR. |
| Scansioni e immagini non danno testo | L'OCR è disattivato, oppure `tesseract` non è installato. | Installa `tesseract` (e `pdftoppm` per i PDF) e aggiungi `--ocr`, oppure imposta `CARTACOLIBRI_OCR=1`. |
| La risposta dice NOT FOUND | I file scelti non lo contengono. È voluto: non tira mai a indovinare. | Controlla che sia selezionato il gruppo giusto, riformula la domanda, o aggiungi al gruppo i file mancanti. |
| Il browser web-grab non si apre | Manca un componente di sistema. | Linux: installa `libwebkit2gtk-4.1`. Windows: installa il runtime WebView2. Nel frattempo `cartacolibri grab URL` funziona senza. |
| Il tuo script riceve `403 missing X-Colibri-UI header` | È un controllo di sicurezza, non un bug. | Invia l'intestazione `X-Colibri-UI: 1` con ogni chiamata a `/carta/*`. |
| L'indice sembra rotto: risultati strani, file mancanti, un errore sul database | Il file dell'indice è stato danneggiato (per esempio da un crash o da un disco pieno), o non è più allineato alle tue cartelle. | Apri **Stats**, premi **Check the index** e poi **Repair the index**, oppure esegui `cartacolibri verify --repair`. Ricostruisce l'indice dai tuoi file; i tuoi tag, note e gruppi vengono conservati. |
| Un file è stato saltato perché “too slow” | Leggerlo ha richiesto più del limite di tempo (predefinito 120 secondi), di solito un PDF enorme o danneggiato o una scansione molto grande. | Aumenta il limite, per esempio `CARTACOLIBRI_EXTRACT_TIMEOUT=600`, poi **Update index**. Oppure dividi / riesporta il file. Il motivo è mostrato sotto “Files skipped”. |
| “AI engine not running … (404)” | L'indirizzo punta a qualcosa che non è il motore, oppure non è caricato alcun modello. | Apri ⚙, premi “Find the engine” e scegli l'indirizzo che elenca; vanno bene sia `…:8000` sia `…:8000/v1`. Assicurati che un modello sia caricato in Colibri Companion. |

## Glossario in parole semplici

- **Index** — Un catalogo delle parole all'interno dei tuoi file, tenuto perché le ricerche richiedano un battito di ciglia invece di rileggere tutto.
- **RAG** — “Retrieval-augmented generation” (generazione aumentata dal recupero): prima trova i passaggi rilevanti nei tuoi file, poi lascia che l'IA risponda usando solo quelli.
- **Citation [S1]** — Un marcatore come [S1] o [S2] in una risposta. Indica il file sorgente da cui proviene la frase, così puoi verificarla.
- **Group** — Un elenco con nome di file (un progetto, un tema) su cui puoi cercare o fare domande ancora e ancora.
- **Gateway** — Il piccolo indirizzo web (predefinito `http://127.0.0.1:8000`) attraverso cui CartaColibri parla con il motore Colibrì.
- **Snapshot** — Una copia HTML salvata di una pagina web, fatta ogni volta che la salvi con web-grab, così conservi ciò che diceva quel giorno.
- **Watch** — Due cose: `cartacolibri watch` mantiene aggiornato il tuo indice, e `cartacolibri webwatch` riscarica le pagine che segui e mostra che cosa è cambiato.

## Riservatezza e sicurezza

- **Dove vengono conservate le cose.** Tutto ciò che CartaColibri scrive vive in una sola cartella, `<home>`: per impostazione predefinita `~/.cartacolibri`, o la cartella in `CARTACOLIBRI_HOME`. Al suo interno: `index.sqlite` (l'indice di ricerca), `groups.json`, `library/uploads/` (i file che carichi), `outputs/` (i risultati che hai scelto di salvare), `snapshots/` e `web.json` (pagine web salvate), `highlights.json`, `watch.json`, `settings.json` e `clip.token` (un segreto per il bookmarklet: non condividerlo).
- **I tuoi originali sono in sola lettura.** CartaColibri legge i tuoi documenti e non li modifica, sposta o elimina mai.
- **La pagina è solo locale.** Il server ascolta solo su `127.0.0.1`, quindi gli altri computer della tua rete non possono raggiungerlo. Rifiuta inoltre le richieste il cui indirizzo o origine non sia locale.
- **L'intestazione `X-Colibri-UI`.** Ogni chiamata che la pagina fa al proprio server porta questa intestazione. Una pagina web che visiti in un'altra scheda non può aggiungerla, quindi non può far sì che il tuo browser interpelli l'app locale alle tue spalle.
- **Nulla lascia `127.0.0.1` tranne le pagine che chiedi di scaricare.** Nessuna telemetria, nessuna analisi, nessun cloud. web-grab scarica solo gli indirizzi che gli dai (e le pagine che hai scelto di sorvegliare). Anche il sito di presentazione non carica nulla da altri server.
- **La cronologia è disattivata per impostazione predefinita.** La cronologia del browser web-grab esiste solo se la attivi (`cartacolibri history on`), resta sul tuo disco, e `cartacolibri history clear` la cancella.

## Stato onesto

CartaColibri è software **alpha** (versione 0.2.0-alpha): funziona, ma aspettati qualche asperità e conserva backup di tutto ciò che è importante. Linux è la piattaforma più testata: il browser web-grab vi è autotestato nella CI. Su **Windows e macOS** il browser viene compilato nella CI ma **non è mai stato eseguito a mano**. I controlli automatici su GitHub (CI) passano su Linux, Windows e macOS. I tuoi documenti sono al sicuro in ogni caso, perché vengono solo letti. I download portatili per Linux, Windows e macOS sono nella pagina **Releases** di GitHub (contrassegnati come pre-release).

## Sicurezza

Hai trovato una vulnerabilità? Segnalala in privato, come descritto in [SECURITY.md](SECURITY.md); per favore non aprire prima una issue pubblica. Come il server si difende (solo loopback, l'intestazione `X-Colibri-UI`, nessun indirizzo privato in web-grab, originali in sola lettura) è documentato in [docs/threat-model.md](docs/threat-model.md).

## Licenza e crediti

CartaColibri è rilasciato sotto la **licenza MIT**. È un'implementazione Rust clean-room: parla con il motore [Colibrì](https://github.com/JustVugg/colibri) (JustVugg, Apache-2.0) solo tramite il suo gateway HTTP pubblico e non ne contiene alcun codice. Il livello di indice e ricerca segue il comportamento descritto nel manuale pubblico di DocFetcher; non viene usato alcun codice di DocFetcher. Il browser web-grab è costruito sulla webview del sistema operativo e non contiene codice di Falkon.

**Alexandru-Ionuț Chiuță** · **Alexandru Dumbrava** (coautore)

## Altro

[Documentazione completa](docs/cartacolibri.md) · [Motore Colibrì](https://github.com/JustVugg/colibri) · [Contribuire](CONTRIBUTING.md) · [📄 Tutorial PDF illustrato](docs/cartacolibri/CartaColibri-Tutorial.en.pdf)

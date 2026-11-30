<p align="center"><img src="assets/cartacolibri-logo.png" width="320" alt="CartaColibri — Bibliotecă locală cu IA"></p>

<p align="center"><b>Documentele tale, căutabile și explicate — 100 % local.</b></p>

<p align="center">[English](README.md) · <b>Română</b> · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)</p>

CartaColibri este o bibliotecă locală cu IA, construită pe motorul Colibrì. Indexează dosarele pe care le alegi, îți permite să le cauți într-o clipă, apoi cere unui model de limbaj local să rezume, să extragă date sau să sintetizeze grupuri din fișierele tale — citând întotdeauna fișierul-sursă. Nimic nu părăsește calculatorul tău, iar originalele nu sunt modificate niciodată.

## Primele tale 5 minute

Nu ai nevoie de experiență. Trei pași și vei fi căutat și rezumat propriile fișiere.

1. **Pornește-l.** Dezarhivează arhiva zip portabilă și rulează lansatorul sau scrie `cartacolibri start` într-un terminal. Browserul îți arată pagina locală, `http://127.0.0.1:8765/`.
2. **Adaugă un dosar.** Pe pagină deschide **Library**, scrie o cale de dosar, de exemplu `~/Documents`, și apasă **Add folder**. Prima indexare a unui dosar mare poate dura câteva minute. Fișierele tale sunt doar citite, niciodată modificate.
3. **Caută, apoi întreabă.** Deschide **RAG-fetch**, caută un cuvânt, bifează câteva fișiere și creează un grup. Apoi deschide **RAG-CARTA**, alege **Summarize** și apasă **Run**. Nu ai încă un model IA instalat? Bifează **Offline mode (no model)** și încearcă oricum.

Preferi terminalul? Aceiași trei pași:

```bash
cartacolibri start                 # step 1 - leave this window open (use a second one for the rest)
cartacolibri add ~/Documents       # step 2
cartacolibri group set Demo ~/Documents
cartacolibri summarize "main points" --group Demo --mock   # step 3 - --mock = no AI model needed
```

## Ce face

- **Library** — fiecare document local, cu locația sa; adaugi sau elimini dosare, încarci fișiere, le vizualizezi, opțional salvezi textul OCR.
- **RAG-fetch** — index de text integral incremental, în stil DocFetcher (cuvinte, „expresii”, prefix*, AND/OR/NOT, filtre după tip, dimensiune, locație) și **grupuri** reutilizabile de fișiere.
- **RAG-CARTA** — trei sarcini locale asupra unui grup: **rezumă**, **extrage** (tabel sau JSON, „NOT FOUND” în loc de presupuneri), **sintetizează** (teme, puncte comune, contradicții). Fiecare răspuns citează [S1], [S2]… și își listează sursele.
- **Privat prin construcție** — fără cloud, fără telemetrie; originalele sunt doar citite. 27 de limbi: EN, RO, FR, IT, ES, PT, DE, HU, UK, TR, CRH, RU, SR, SK, BG, HR, EL, YI, CS, PL, HY, RUE, SQ, MK, RMY, EO, LA.
- **web-grab** — un mic browser Rust (clean-room) cu file, care îți cunoaște biblioteca: o insignă când o pagină este deja salvată (și când s-a schimbat), documente înrudite în timp ce navighezi, salvare dintr-un clic, întrebări către Colibrì-ul tău local despre o pagină — sau despre toate filele deschise, cu citări. O comandă și un bookmarklet acoperă alte browsere. De asemenea: 🖍 evidențieri stocate împreună cu pagina, 👁 pagini urmărite, cu un diff al modificărilor (`cartacolibri webwatch`), un instantaneu HTML la fiecare salvare, un istoric căutabil opțional (`cartacolibri history on`), 🗂📝📊 rezumare sau extragere din mai multe file și `?question` în bara de adrese pentru a întreba întreaga ta bibliotecă.

## Funcții avansate

- **Căutare** — o bară de progres în direct în timpul indexării; „ai vrut să spui…?” pentru greșeli de scriere, cu sugestii sub formă de chip-uri când nu se potrivește nimic; duplicate listate și un motiv clar pentru fiecare fișier omis. Scrie filtre direct în casetă (`ext:pdf`, `path:`, `size:>1mb`, date `after:`/`before:`, expresii regulate `re:`), bifează **Smart search** pentru a adăuga cuvinte înrudite și vezi câte rezultate are fiecare tip de fișier.
- **Organizare** — etichete, o stea și o notă privată pe fiecare document; supraviețuiesc reindexării. Vezi documente înrudite, ce ai deschis recent și cel mai des, și salvează căutări ca colecții inteligente.
- **14 sarcini** — compară, cronologie, glosar, schiță, acțiuni, FAQ, flashcard-uri, test, traduce, explică, contradicții, plus rezumă, extrage și sintetizează. Bifează **verify citations** pentru a marca propozițiile pe care sursele nu le susțin și alege limba răspunsului.
- **Chat** — pune întrebări suplimentare în întreaga bibliotecă sau într-un singur grup. Răspunsurile își citează sursele sau spun sincer „nu am găsit în documentele tale” în loc să ghicească. Fiecare răspuns arată un scor de **Grounding** și marchează propozițiile sau numerele pe care sursele nu le susțin. Bifează „Each question on its own” pentru a nu avea memorie sau limitează documentele la un interval de timp.
- **Partajare și protecție** — exportă un grup, o etichetă sau o căutare ca Markdown, CSV, JSON sau zip, cu citări; o vizualizare Stats cu grafice și o cronologie; o copie de siguranță (Backup) într-un singur fișier, cu sume de control; Check/Repair pentru index.
- **Aduce lucruri în bibliotecă** — importă marcaje din browser, un dosar Obsidian, Zotero/BibTeX, CSV Pocket/Raindrop sau exporturi Evernote și urmărește fluxuri RSS/Atom (OPML la import și export): devin note căutabile. Sunt indexate și e-mailul, calendarul, subtitrările și caietele (notebooks).
- **Perspective** — „Conflicts” (aceeași propoziție, alt număr sau altă dată), „Topic map” (bule), „What's new” de la o dată, „Compare 2” documente, „Names & numbers” (e-mailuri, linkuri, sume, date, telefoane), „Dossier” despre un nume și „Fact-check my text” față de biblioteca ta.
- **Automatizare și conectare** — `digest` reexecută o căutare salvată și raportează doar ce este nou (repetă, adaugă la un fișier, rezumă sau salvează un fișier de e-mail); `mcp` permite altor aplicații IA să caute, să citească, să întrebe, să verifice faptele și să consulte dosare în biblioteca ta, doar în citire.
- **Copii și date** — „Duplicates” (documente care sunt copii sau aproape-copii, cu cât de asemănătoare sunt) și „Chronology” (fiecare propoziție datată, în ordine cronologică).

## Noutăți în 0.2.0-alpha.13

- **Scrisul de mână: paginile strâmbe, cu susul în jos și liniate se citesc mai bine** — O pagină fotografiată oblic este mai întâi îndreptată, liniile caietului sunt eliminate, iar biroul și marginile goale sunt tăiate, astfel încât scrisul să umple imaginea. Dacă prima fâșie nu seamănă cu limbajul, pagina este încercată rotită cu un sfert, o jumătate și trei sferturi de tură, iar cea mai bună poziție este păstrată: o fotografie făcută pe o parte sau o scanare introdusă cu susul în jos nu mai revine sub formă de nonsens. Paginile înalte sunt tăiate între rândurile de text, niciodată prin mijlocul unuia, iar citirile fiecărei fâșii sunt comparate separat, astfel că o pagină lungă este verificată rând cu rând. Numele din `handwriting-words.txt` sunt readuse la ortografia ta atunci când citirea le-a scris fără diacritice sau cu o literă greșită, ș și ț românești apar întotdeauna cu virgulă (niciodată cu sedilă), vorbăria modelului, repetițiile nesfârșite și caracterele invizibile sunt eliminate, iar promptul cunoaște acum scrierea și ortografia veche a limbii (Kurrent pentru germană, româna veche). Pentru cea mai atentă citire setează `COLI_HANDWRITING_QUALITY=max`: o a treia citire, cu contrast ridicat, fiecare dintre cele trei cerută în alt mod (literă cu literă, mai întâi cifrele și datele), și un vot.

## Noutăți de la 0.2.0-alpha.3 la alpha.12

- **Filtre direct în caseta de căutare** — Scrie `ext:pdf`, `path:contracts`, `size:>1mb`, `after:2025-01`, `before:2025-06-30` sau `re:INV-\d+` (o expresie regulată) lângă cuvintele tale și rezultatele se restrâng. Funcționează în pagina web, în linia de comandă și prin API.
- **Căutare inteligentă** — Bifează „Smart search” și IA-ul tău local adaugă câteva sinonime și cuvinte înrudite (sub forma unui simplu OR, astfel că potrivirile exacte rămân primele în clasament). Cuvintele suplimentare sunt afișate sub casetă. Fără motor pornit, primești pur și simplu căutarea obișnuită.
- **Chat cu o singură întrebare** — Bifează „Each question on its own” și chatul uită întrebările anterioare: fiecare răspuns vine numai din documentele tale, cu sursele lui.
- **Un server MCP pentru alte aplicații IA** — `cartacolibri mcp` permite altor aplicații IA să-ți caute în bibliotecă, să citească un document și să pună întrebări despre el prin Model Context Protocol. Este doar în citire, rulează pe calculatorul tău și ajunge doar la documentele returnate de căutare.
- **Un rezumat al noutăților** — `cartacolibri digest NAME` reexecută o căutare salvată și raportează doar documentele apărute de data trecută. Adaugă `--every 60` pentru a repeta din oră în oră, `--out report.md` pentru a adăuga la un fișier și `--summarize` pentru a obține un scurt rezumat de la IA-ul tău local.
- **Află cât de mult să ai încredere într-un răspuns** — Fiecare răspuns din chat arată acum un scor „Grounding”: cât din fiecare propoziție se găsește cu adevărat în sursele pe care le citează, cu propoziții de verificat de două ori și numere care nu apar în nicio sursă.
- **Compară două documente și vezi fiecare nume și număr** — Bifează două documente și apasă „Compare 2” pentru a vedea, propoziție cu propoziție, ce diferă între două versiuni. „Names & numbers” listează fiecare e-mail, link, sumă de bani, dată și număr de telefon din biblioteca ta și unde apare. În linia de comandă: `compare` și `entities`.
- **Depistează contradicții, vezi harta subiectelor, urmărește ce s-a schimbat** — „Conflicts” listează propoziții din documente diferite care sunt de acord, cu excepția unui număr sau a unei date (500 vs 550). „Topic map” grupează documentele după subiectul lor. „What's new” listează ce s-a schimbat de la o dată. În linia de comandă: `conflicts`, `topics`, `changes --since`.
- **Verifică-ți propriul text față de biblioteca ta** — Lipește o ciornă în „Fact-check my text” și fiecare propoziție este marcată ca susținută, parțial susținută, cu numere diferite sau negăsită, cu cea mai bună dovadă din documentele tale. „Dossier” adună tot ce spune biblioteca ta despre un nume sau un termen, cu datele și sumele lui. Alte aplicații IA primesc ambele prin serverul MCP.
- **Întreabă despre un interval de timp și primește rezumate ca fișier de e-mail** — În chat, alege „Documents from … to …” și răspunsul vine numai din documentele modificate în acea perioadă (CLI: `chat --since --until`). Harta subiectelor este acum o imagine cu bule pe care poți face clic. `digest --mail-to you@example.org` salvează fiecare raport și ca fișier de e-mail în dosarul outbox; adaugă `--sendmail` pentru a-l preda programului de e-mail al calculatorului tău. Nimic altceva nu părăsește calculatorul tău.
- **Conectează serviciile de chat pe care le cunoști și compară-le** — `cartacolibri providers` listează Ollama, LM Studio, Mistral, OpenAI, Gemini, Cohere, NVIDIA, Claude și Meta; `--provider NAME:MODEL` folosește unul la chat și la sarcini, iar `versus` pune mai multora aceeași întrebare asupra acelorași pasaje. Serviciile cloud necesită `--allow-cloud` și o cheie, deoarece pasajele tale le sunt trimise.
- **Istoricul chatului și un buton către browserul web-grab** — Sub chat există acum o listă a conversațiilor tale anterioare: caută în ele, deschide una pentru a o citi și a continua de unde ai rămas, șterge una sau pe toate. Sunt păstrate doar în browserul tău. În „Bring things in” un buton nou deschide browserul web-grab pe aceeași bibliotecă. Poți salva întregul istoric într-un singur fișier și îl poți importa înapoi; este același format deschis pe care îl folosește Colibri Companion ([docs/CHAT-HISTORY.md](../CHAT-HISTORY.md)).
- **OCR cu LegatorOCR, „Delete selected”, motive de omitere ușor de citit** — Scanările și fotografiile pot fi acum citite prin LegatorOCR, același program pe care îl folosește Colibri Companion (tesseract funcționează în continuare). Un nou buton „Delete selected”, `cartacolibri forget` și un ✕ lângă fișierele omise le scot definitiv din bibliotecă, fără a atinge fișierele. Motivele pentru care un fișier a fost omis apar acum în limba ta, iar limita de dimensiune de 80 MB poate fi mărită cu CARTACOLIBRI_MAX_FILE_MB.
- **Găsește copii și citește-ți biblioteca ca pe o cronologie** — „Duplicates” listează documentele care sunt copii sau aproape-copii unele ale altora, cu cât de asemănătoare sunt. „Chronology” așază fiecare propoziție datată din biblioteca ta în ordine cronologică, cu documentul din care provine. În linia de comandă: `dupes`, `chronology`.
- **Caută după sens, măsoară-ți căutarea, mai multe formate** — `embed` pregătește căutarea după sens cu modelul de embedding al motorului tău local; `search --mode hybrid` găsește apoi texte care folosesc alte cuvinte decât întrebarea ta, iar `eval` măsoară cât de bine găsește fiecare mod ce te aștepți. Formate noi: tar și tar.gz, foi de calcul și prezentări OpenDocument, fișiere Office cu macrocomenzi și vechile doc, xls și ppt prin antiword, catdoc sau LibreOffice. Instrumentele pentru întreaga bibliotecă (nume și numere, copii, conflicte, subiecte) au scăzut de la minute la sub o secundă pe 20 000 de documente, iar filtrele văd acum întreaga bibliotecă.
- **Butoane care spun adevărul și nu mai există limita de 10 minute** — „Open the web-grab browser” verifică acum că browserul s-a deschis cu adevărat și, dacă nu, arată motivul oferit. Un nou buton „Open LegatorOCR” de lângă opțiunile OCR deschide fereastra LegatorOCR. O sarcină sau un chat lung (un model mare pe un grup mare poate dura multe minute) nu mai este oprit de pagină după 10 minute cu „The operation was aborted”: contează doar limita proprie a motorului, iar un cronometru arată de cât timp rulează.
- **LegatorOCR își găsește drumul și citește scanările late în întregime** — CartaColibri caută acum LegatorOCR lângă el, într-un dosar `App` și în dosarele unei descărcări dezarhivate și observă o copie adăugată de tine fără repornire. Scanările JPG late nu mai sunt tăiate în două, astfel că nu se pierd rânduri, iar PDF-urile scanate sunt citite prin OCR chiar și când poppler este instalat. „Open LegatorOCR” creează și un dosar `from-legatorocr` care aparține bibliotecii tale: salvează acolo un PDF sau un text și se alătură bibliotecii la următoarea indexare.
- **Salvează din LegatorOCR direct în biblioteca ta** — Când LegatorOCR este deschis din CartaColibri, meniul său File oferă acum „Save PDF to the CartaColibri library”. PDF-ul ajunge în dosarul `from-legatorocr` al bibliotecii tale fără dialog de fișier (un nume existent primește -2, -3, … astfel încât nimic nu este înlocuit) și este indexat împreună cu restul. Aceasta necesită o versiune LegatorOCR care conține noul element de meniu; cele mai vechi funcționează în continuare, doar că salvezi manual în acel dosar.
- **Sortează biblioteca și rezultatele după orice coloană** — Fă clic pe titlul unei coloane din lista bibliotecii sau din rezultatele căutării pentru a sorta: nume de la A la Z, tip, dimensiune (cele mai mari întâi) sau locație. Un al doilea clic inversează ordinea, al treilea restabilește ordinea inițială (pentru rezultate: după relevanță). Săgeata din titlu arată direcția, titlurile funcționează de la tastatură (Tab, apoi Enter sau Space), iar cititoarele de ecran anunță ordinea.
- **Ce salvează LegatorOCR se alătură singur bibliotecii și poți redenumi documente** — Fișierele salvate de LegatorOCR în dosarul `from-legatorocr` al bibliotecii sunt acum preluate automat: în câteva secunde după ce fișierul este complet, este indexat și apare în listă, iar un mesaj spune câte au sosit. Nu mai trebuie să apeși „Update index”. Un nou buton Rename, lângă Delete selected, redenumește fișierul însuși în propriul dosar (extensia este păstrată, un nume deja luat este refuzat), iar intrarea din bibliotecă și orice grup care îl listează îl urmează, astfel că nimic nu este indexat din nou.
- **Citește scrisori scrise de mână și păstrează doar evenimentele** — Activează „Read handwriting” (în panoul lateral, sau `--handwriting`, sau `CARTACOLIBRI_HANDWRITING=1`) și fotografiile sau scanările scrisorilor scrise de mână sunt trimise propriului tău motor IA, care se uită la imagine și scrie textul; acel text este indexat și căutabil ca orice document. Dacă modelul nu poate vedea imagini, se folosește OCR-ul obișnuit. O nouă sarcină, Letters: events only (`cartacolibri task letters`), scrie apoi un rezumat care păstrează doar ce s-a întâmplat — cine, ce, când, unde — și lasă deoparte saluturile, sentimentele și opiniile; un cuvânt pe care modelul nu l-a putut citi rămâne [illegible] și nu este niciodată ghicit. Modelul este primul pe care îl listează motorul tău sau `COLI_VISION_MODEL`. Pentru a citi cât mai bine, imaginea este mai întâi îndreptată și umbrele îi sunt egalizate, paginile înalte sunt tăiate în fâșii suprapuse, fiecare pagină este citită de două ori (îmbunătățită și simplă), iar cele două citiri sunt comparate cuvânt cu cuvânt; cuvintele îndoielnice sunt marcate [?word], iar numele, numerele și datele nu sunt niciodată ghicite. Cel mai bun model de viziune listat de motorul tău este ales automat, o listă de nume și locuri în `handwriting-words.txt` (unul pe rând, în dosarul de date CartaColibri) ajută modelul să le scrie corect, `COLI_HANDWRITING_LANG` îi spune limba, iar fiecare citire este păstrată, astfel că o pagină nu este citită niciodată de două ori. Funcționează și imaginile TIFF și BMP, iar `COLI_HANDWRITING_QUALITY=fast` sacrifică atenția pentru viteză. Imaginile ajung doar la un motor de pe acest calculator sau din rețeaua ta locală (oriunde altundeva necesită `COLI_ALLOW_CLOUD=1`), o pagină goală nu este niciodată trimisă modelului, iar o pagină care eșuează la jumătate reia de unde s-a oprit.

## Noutăți în 0.2.0-alpha.2

- **Adresa motorului funcționează pur și simplu** — Atât `http://127.0.0.1:8000`, cât și `http://127.0.0.1:8000/v1` sunt în regulă. CartaColibri citește lista de modele de la `/v1/models`, alege singur modelul încărcat și nu mai are nevoie de o pagină `/health`. Asta rezolvă mesajul „AI engine not running (404)”.
- **Își găsește singur IA-ul** — CartaColibri caută un motor care rulează pe acest calculator: setările proprii ale Colibri Companion, un fișier de descoperire, apoi porturile locale uzuale (8000, 8080, 11434, 1234, 8001, 5000). Sunt sondate doar adrese loopback. Deschide ⚙ pentru a vedea ce a fost găsit sau apasă „Start Colibri Companion”.
- **Stare și viteză în direct** — Antetul arată modelul care rulează și dacă a fost găsit automat, reîmprospătat la câteva secunde. Sub fiecare răspuns vezi tokenii folosiți și viteza; sub 3 tokeni/s primești un indiciu să alegi un model mai mic. Cererile ajung la motor pe rând.
- **Pagini web din dialogul de import** — În „Bring things in”, fluxurile de știri au făcut loc web-grab: lipește o adresă și salvează pagina ca un singur fișier HTML sau MHTML de sine stătător în biblioteca ta. Fluxurile sunt încă acolo, strânse într-o secțiune pliată.
- **Trei butoane în browserul web-grab** — „Save to folder” păstrează copia text în biblioteca ta, „Grab website HTML” salvează pagina (Shift+clic pentru MHTML), „PDF” o tipărește în PDF. PDF este silențios pe Linux; pe Windows și macOS se deschide dialogul de tipărire și alegi „Save as PDF”.
- **Paginile salvate sunt căutabile** — Fișierele `.mhtml` și `.html` sunt indexate cu setul corect de caractere, astfel că o pagină salvată este găsită ca orice document. Părțile unei pagini care se află la adrese private nu sunt niciodată descărcate sau legate.

## Pornire rapidă

Compilează-l (sau ia arhiva zip portabilă) și pornește pagina locală. Pentru sarcinile IA rulează și motorul Colibrì cu un model care încape în RAM-ul tău (vezi documentația sa):

```bash
git clone https://github.com/chiuta/CartaColibri
cd CartaColibri
cargo build --release                       # Rust 1.90+, or use the portable zip
./target/release/cartacolibri serve         # then open http://127.0.0.1:8765/
coli web --model ~/colibri-models/<model>   # Colibrì engine, only for the AI tasks
```

Sau folosește linia de comandă, fără a avea nevoie de vreun model pentru a încerca (`--mock` este o variantă de rezervă offline):

```bash
cartacolibri add ~/Documents
cartacolibri search "contract*" --ext pdf,docx
cartacolibri group set Contracts ~/Documents/contracts
cartacolibri synthesize "payment terms" --group Contracts --save --mock
cartacolibri grab https://example.org/article      # web-grab (command line)
cartacolibri-browser https://example.org           # web-grab (browser)
```

## Mai multe comenzi

| Comandă | Ce face |
|---|---|
| `start [--folder F] [--port N] [--no-open] [--no-serve]` | Pornire ghidată: alege un dosar, îl indexează, deschide pagina web. |
| `doctor` | Verifică motorul, OCR-ul, instrumentele PDF, discul și portul și afișează remedierea exactă pentru fiecare problemă. |
| `add FOLDER`, `remove FOLDER`, `folders`, `index [FOLDER]`, `problems` | Înregistrează sau uită un dosar (fișierele nu sunt atinse niciodată), listează dosarele, reindexează și listează fișierele care nu au putut fi citite. |
| `watch [--interval S]` | Menține indexul la zi: rescanează dosarele la fiecare S secunde. |
| `search QUERY [--ext pdf,txt] [--min-kb N] [--max-kb N] [--path P] [--group G] [--mode bm25\|semantic\|hybrid] [--json]` | Caută în bibliotecă. Cuvinte, "expresii", prefix*, AND/OR/NOT și filtre direct în interogare: `ext:pdf` `path:contracts` `size:>1mb` `after:2025-01` `before:2025-06-30` `re:INV-\d+`. |
| `list [--group G] [--json]`, `group set/list/show/rm/from-search` | Listează documentele; grupurile sunt seturi denumite de documente în care poți căuta sau despre care poți întreba. |
| `summarize`, `extract`, `synthesize` (aceleași opțiuni ca `task`, cu `--fields`) | Comenzi rapide pentru cele trei sarcini principale: rezumă fiecare document, extrage câmpuri sau combină mai multe într-un singur răspuns. |
| `grab URL`, `bookmarklet` | Salvează o pagină web în bibliotecă (HTML, MHTML sau PDF); bookmarkletul face asta din orice browser. |
| `serve [--port N] [--url ENGINE]` | Pornește pagina web pe acest calculator (http://127.0.0.1:PORT). |
| `completions bash\|zsh\|fish\|powershell`, `import-json FILE` | Afișează un script de completare cu Tab pentru shell-ul tău; reimportă etichete, stele, note și grupuri exportate ca JSON. |
| `task NAME [request] --group G \| --tag T \| --query Q [--mock] [--verify] [--lang xx] [--save md\|html\|txt]` | cele 14 sarcini (compare, timeline, glossary, outline, actions, faq, flashcards, quiz, translate, explain, contradictions, summarize, extract, synthesize); `--verify` marchează propozițiile pe care `[S#]` din text nu le susține |
| `chat [--group G] [--since DATE] [--until DATE] [--lang xx] [--fallback]` | întrebări în mai multe replici asupra bibliotecii tale; răspunsurile sunt citate sau spun „nu am găsit în documentele tale” |
| `tag add/rm/list/show`, `star [--off]`, `note` | propria ta organizare, păstrată la reindexare |
| `saved add/list/run/rm` | căutări salvate / colecții inteligente |
| `recent`, `related PATH` | ce ai deschis recent; documente similare |
| `export [--saved NAME] --format md\|csv\|json\|zip` | partajează un grup, o etichetă sau o căutare salvată cu citări |
| `backup OUT [--index]`, `backup-check ZIP`, `restore ZIP` | copie de siguranță într-un singur fișier, cu sume de control; verific-o; restaureaz-o |
| `verify [--repair]` | verifică indexul; cu `--repair`, îl reconstruiește din fișierele tale |
| `stats`, `timeline` | cifre despre biblioteca ta; documente pe luni |
| `import PATH` | marcaje `.html`, dosar Obsidian, `.bib`, `.csv` Pocket/Raindrop, Evernote `.enex` |
| `feeds add/list/rm/poll`, `feeds opml-import/opml-export` | abonamente RSS/Atom salvate ca note |
| `webwatch`, `history` | pagini web urmărite, cu diff; istoric de navigare opțional |
| `forget PATH… \| --list \| --undo PATH…` | Scoate definitiv fișiere din bibliotecă (la fel ca „Delete selected” în pagina web): fișierele în sine nu sunt atinse niciodată, iar o reindexare nu le readuce. `--list` le arată, `--undo` le primește din nou. |
| `providers [--json]` | Listează serviciile de chat pe care le poți conecta (Ollama, LM Studio, Mistral, OpenAI, Gemini, Cohere, NVIDIA, Claude, Meta) și care sunt gata. Folosește unul cu `--provider NAME[:MODEL]` la `chat`, `task`, `summarize`…; cele din cloud necesită și `--allow-cloud` și o cheie, deoarece pasajele tale le sunt trimise. |
| `versus "QUESTION" [--providers mock,colibri,ollama:llama3.2,mistral:MODEL…] [--group G] [--lang xx] [--allow-cloud] [--json]` | Pune mai multor modele aceeași întrebare asupra acelorași pasaje și le compară: timp, lungime, citări și câte citări par nesusținute, apoi fiecare răspuns. |
| `digest NAME [--every MIN] [--out FILE.md] [--summarize] [--all] [--mail-to ADDR [--sendmail]]` | Reexecută o căutare salvată și raportează doar documentele noi de data trecută; repetă, adaugă la un fișier, rezumă cu IA-ul tău local sau salvează un fișier de e-mail în dosarul outbox. |
| `entities [--kind email\|url\|money\|date\|phone] [--group G] [--json]` | Fiecare e-mail, link, sumă de bani, dată și număr de telefon menționat de documentele tale, cu documentele în care apar. |
| `compare A B [--json]` | Compară două documente propoziție cu propoziție: cât de asemănătoare sunt și ce se află doar într-unul dintre ele (A și B sunt căi sau terminațiile lor). |
| `conflicts [--group G] [--json]` | Perechi de propoziții din documente diferite care sunt de acord, cu excepția unui număr sau a unei date (500 vs 550): candidate de verificat, nu verdicte. |
| `dupes [--group G] [--min 0.6] [--json]` | Găsește documente care sunt copii sau aproape-copii unele ale altora (exporturi, ciorne, același fișier salvat de două ori), cu cât de asemănătoare sunt și cât din cel mai mic se află în celălalt. |
| `chronology [--group G] [--limit N] [--json]` | Fiecare propoziție datată din bibliotecă, în ordine cronologică, cu documentul din care provine (date ca 2025-03-12, 12.03.2025 sau 12/03/2025, mai întâi ziua; sau cu un nume de lună în oricare dintre cele 8 limbi: 12 March 2025, 12 martie 2025). Numărul lunar de documente este `timeline`. |
| `embed [--embed-model M] [--batch 32] [--limit N] [--reset] [--mock] [--json]` | Pregătește căutarea după sens: modelul de embedding al motorului tău local transformă fiecare pasaj într-un vector stocat în indexul propriu al bibliotecii. Incremental (doar pasajele noi sau modificate), reluabil (`--limit`), iar nimic nu părăsește calculatorul tău. Apoi `search --mode semantic` sau `--mode hybrid` (cuvinte și sens combinate) găsește texte care folosesc alte cuvinte decât întrebarea ta. |
| `eval FILE [--modes bm25,semantic,hybrid] [--json]` | Măsoară cât de bine găsește căutarea ce te aștepți. FILE are o întrebare pe rând, cu fișierele așteptate (`question<TAB>file1,file2`), sau este JSON (`[{"q": "...", "expect": ["lease.txt"]}]`). Afișează hit@1, hit@5, hit@10 și MRR pentru fiecare mod, plus întrebările care nu au fost găsite. |
| `topics [--json]` | Grupează documentele după subiectul lor (cele mai caracteristice cuvinte ale lor). |
| `dossier TERM [--json]` | Tot ce spune biblioteca despre un nume sau un termen: pasaje pe document, plus datele și sumele găsite în ele. |
| `changes --since DATE [--json]` | Documente modificate de la o dată (YYYY, YYYY-MM sau YYYY-MM-DD), cele mai noi primele. |
| `factcheck FILE\|- [--json]` | Verifică un text al tău față de bibliotecă: fiecare propoziție este marcată ca susținută, parțială, numere diferite sau negăsită, cu cea mai bună dovadă. |
| `mcp [--url ENGINE] [--mock]` | Server MCP prin stdio, astfel încât alte aplicații IA să poată căuta, citi, întreba, verifica faptele și consulta dosare în biblioteca ta (doar în citire). |

## Cum se îmbină părțile

Stratul 0 — dosarele tale (doar în citire) → RAG-fetch — index, căutare, grupuri → RAG-CARTA — sarcini IA prin motorul Colibrì.

## Întrebări frecvente

**Ce înseamnă „local”?**  
Totul rulează pe propriul tău calculator: pagina, indexul de căutare și modelul IA. Funcționează chiar și cu cablul de rețea scos. Singura excepție este web-grab, care descarcă paginile web pe care le ceri.

**Sunt datele mele trimise undeva?**  
Nu. Nu există cloud, cont, telemetrie sau analiză de utilizare. Singurul trafic care părăsește calculatorul tău sunt paginile web pe care îi ceri explicit lui web-grab să le descarce. Detaliile sunt în „Confidențialitate și siguranță”.

**Colibrì nu rulează. Pot totuși să-l folosesc?**  
Da. Library și căutarea nu au niciodată nevoie de un model. Pentru summarize, extract și synthesize, bifează **Offline mode (no model)** (`--mock` în linia de comandă): primești un răspuns simplu, construit din fișierele tale, cu citări, dar fără formulări reale de IA. Pentru răspunsuri reale, pornește motorul Colibrì.

**Ce este Colibrì și am nevoie de el?**  
[Colibrì](https://github.com/JustVugg/colibri) este un motor local separat care rulează modelul de limbaj. Ai nevoie de el doar pentru răspunsurile IA. Alege un model al cărui fișier este mai mic decât RAM-ul tău liber și începe cu unul mic. Vezi documentația proprie a Colibrì.

**Ce fișiere poate citi?**  
Text și note (txt, md, rst, log, csv, json, yaml, html, rtf), fișiere PDF, Word, OpenDocument, PowerPoint și Excel (docx, odt, pptx, xlsx), epub și, cu OCR activat, imagini și PDF-uri scanate. De asemenea e-mail (eml, mbox), calendare și contacte (ics, vcf), arhive zip, tar și tar.gz, foi de calcul și prezentări OpenDocument (ods, odp) și vechile fișiere doc, xls și ppt când antiword, catdoc sau LibreOffice este instalat.

**Dar scanările și fotografiile documentelor?**  
Activează OCR (`--ocr` sau `CARTACOLIBRI_OCR=1`). Necesită `tesseract` instalat pe calculatorul tău, plus `pdftoppm` pentru PDF-urile scanate. Pagina îți spune când lipsește tesseract.

**Cum actualizez?**  
Versiunea portabilă: descarcă arhiva zip mai nouă și dezarhiveaz-o. Din sursă: `git pull`, apoi `cargo build --release`. Datele tale din `~/.cartacolibri` rămân unde sunt, iar indexul se reîmprospătează singur, doar pentru ce s-a schimbat.

**Cum elimin totul?**  
Șterge dosarul programului, apoi șterge dosarul de stare `~/.cartacolibri` (sau oriunde indică `CARTACOLIBRI_HOME`). Atât: documentele tale nu au fost niciodată atinse.

**Ceva special pe Windows sau macOS?**  
Arhiva zip portabilă există pentru ambele, dar Linux este sistemul cel mai bine testat. Browserul web-grab este compilat în CI pentru Windows și macOS și nu a fost niciodată rulat acolo manual. Windows are nevoie pentru el de runtime-ul WebView2. Dacă sistemul tău îți cere să confirmi deschiderea unui program descărcat, confirmă doar dacă l-ai luat de pe pagina proiectului.

**De ce „alpha”?**  
Pentru că este tânăr: nucleul funcționează și este testat, dar nu pe orice sistem, iar verificările automate de pe GitHub nu sunt încă confirmate. Așteaptă-te la asperități și spune-ne despre ele.

**Poate căuta după sens, nu doar după cuvinte?**  
Da, opțional. Rulează o dată `cartacolibri embed`: modelul de embedding al motorului tău local transformă fiecare pasaj în numere, stocate în propriul tău fișier de index (ulterior sunt refăcute doar pasajele noi sau modificate). Apoi `search --mode hybrid` (sau `semantic`) găsește un text chiar și când folosește alte cuvinte decât întrebarea ta. Necesită un model de embedding în motor (pentru Ollama: `ollama pull nomic-embed-text`). Fără el, căutarea după cuvinte funcționează exact ca înainte. `cartacolibri eval` măsoară cât de bine găsește fiecare mod ce te aștepți.

**Ce nu poate face?**  
Nu are agenți care acționează singuri, nici căutare pe web, conturi de utilizator, aplicație pentru telefon sau sincronizare între calculatoare. Căutarea după cuvinte este exactă, dar instrumentele de perspectivă (conflicte, duplicate, cronologie, nume și numere) folosesc reguli de cuvinte și numere, nu înțelegere: ele indică lucruri de verificat, nu sunt verdicte. Răspunsurile sunt la fel de bune ca modelul pe care îl rulezi local. Cele 8 traduceri nu au fost verificate de vorbitori nativi, iar proiectul este alpha. E-mailul în .msg și .pst nu este citit (exportă-l în .eml sau .mbox), iar audio și video nu sunt transcrise.

**Cum supraviețuiesc etichetele, stelele și notele reindexării?**  
Nu sunt stocate în indexul de căutare. Ele se află într-un mic fișier propriu, `organize.json`, în dosarul tău `<home>`, legate de calea fiecărui document. Așa că **Update index**, o reindexare completă și chiar **Check/Repair** (care reconstruiește indexul) le lasă neatinse. Dacă redenumești sau muți un fișier, el contează ca document nou, astfel că etichetele rămân la vechea cale.

**Cum fac copii de siguranță și le restaurez?**  
Deschide **Stats** și apasă **Download a backup** (bifează caseta pentru a include indexul) sau rulează `cartacolibri backup my.zip`. Este un singur zip cu sume de control, care conține etichetele, notele, grupurile, căutările salvate și notele importate, niciodată documentele tale originale. `cartacolibri backup-check my.zip` îl testează, iar `cartacolibri restore my.zip` pune totul la loc. Păstrează zip-ul în altă parte decât pe acest calculator.

**Cum import marcaje, Obsidian sau Zotero?**  
Fă clic pe **Bring things in** în Library sau rulează `cartacolibri import PATH`. Înțelege un export de marcaje din browser (`.html`), un dosar vault Obsidian, un fișier Zotero/BibTeX `.bib`, fișiere `.csv` Pocket sau Raindrop și exporturi Evernote `.enex`. Fiecare element devine o mică notă în biblioteca ta, pe care o poți căuta, eticheta și cita. Originalele tale sunt doar citite.

**Cum funcționează fluxurile?**  
În **Bring things in → News feeds**, lipește o adresă RSS sau Atom și apasă **Subscribe**. Când apeși **Check now** (sau rulezi `cartacolibri feeds poll`), elementele noi sunt salvate ca note și indexate, astfel că poți căuta și întreba despre ele. Nimic nu rulează singur în fundal. Poți aduce și scoate abonamentele ca OPML.

**Ce face „verify citations”?**  
După ce IA răspunde, CartaColibri recitește fiecare propoziție. Dacă o propoziție nu are citare `[S#]` sau sursa citată nu conține de fapt ce spune propoziția, ea este marcată `[unsupported]`. Este o plasă rapidă de siguranță, nu o garanție: deschide totuși sursa pentru orice lucru important.

**De ce a fost refuzată o pagină web?**  
web-grab descarcă doar pagini publice. Adresele de pe propriul tău calculator sau din rețeaua privată (`localhost`, `192.168.x.x`, `10.x.x.x` și altele asemenea) sunt refuzate, astfel că o pagină web nu îl poate păcăli niciodată să citească serviciile tale interne. Dacă chiar vrei asta, de exemplu pentru propriul tău intranet, pornește CartaColibri cu `CARTACOLIBRI_GRAB_LOCAL=1`.

## Când ceva nu merge

Încearcă mai întâi `cartacolibri doctor`: îți verifică configurația și îți spune ce să repari.

| Simptom | Cauză probabilă | Ce să faci |
|---|---|---|
| `cartacolibri: command not found` | Dosarul programului nu este în PATH. | Rulează-l cu calea completă, de exemplu `./target/release/cartacolibri`, sau folosește lansatorul din arhiva zip portabilă. |
| Pagina nu se deschide la `http://127.0.0.1:8765/` | Pagina locală nu rulează sau portul este ocupat. | Rulează `cartacolibri start`. Dacă portul este ocupat, rulează `cartacolibri serve --port 8766` și deschide acea adresă. |
| Nu știi ce nu merge | Lipsește ceva din configurație. | Rulează `cartacolibri doctor`: verifică configurația și îți spune ce să repari. |
| Sarcinile IA spun că nu pot ajunge la Colibrì | Motorul Colibrì nu rulează sau ascultă la altă adresă (implicit `http://127.0.0.1:8000`). | Pornește-l (`coli web --model ~/colibri-models/<model>`) sau transmite-i adresa cu `--url`. Între timp bifează **Offline mode (no model)**. |
| Fișierele noi nu apar în căutare | Indexul nu le-a văzut încă. | Fă clic pe **Update index** sau rulează `cartacolibri index`. `cartacolibri watch` îl ține la zi automat. |
| Unele fișiere sunt listate la „Files skipped” | Sunt corupte, protejate, neacceptate sau scanări. | Rulează `cartacolibri problems` pentru a vedea de ce. Pentru scanări, activează OCR. |
| Scanările și imaginile nu dau text | OCR este oprit sau `tesseract` nu este instalat. | Instalează `tesseract` (și `pdftoppm` pentru PDF-uri) și adaugă `--ocr`, sau setează `CARTACOLIBRI_OCR=1`. |
| Răspunsul spune NOT FOUND | Fișierele alese nu conțin informația. Este intenționat: nu ghicește niciodată. | Verifică dacă este selectat grupul potrivit, reformulează întrebarea sau adaugă în grup fișierele lipsă. |
| Browserul web-grab nu se deschide | Lipsește o componentă de sistem. | Linux: instalează `libwebkit2gtk-4.1`. Windows: instalează runtime-ul WebView2. Între timp `cartacolibri grab URL` funcționează fără el. |
| Propriul tău script primește `403 missing X-Colibri-UI header` | Aceasta este o verificare de siguranță, nu o eroare. | Trimite antetul `X-Colibri-UI: 1` la fiecare apel către `/carta/*`. |
| Indexul pare stricat: rezultate ciudate, fișiere lipsă, o eroare despre baza de date | Fișierul index a fost deteriorat (de exemplu de o cădere sau de un disc plin) sau nu mai este sincronizat cu dosarele tale. | Deschide **Stats**, apasă **Check the index** și apoi **Repair the index**, sau rulează `cartacolibri verify --repair`. Reconstruiește indexul din fișierele tale; etichetele, notele și grupurile îți sunt păstrate. |
| Un fișier a fost omis fiindcă a fost „too slow” | Citirea lui a durat mai mult decât limita de timp (implicit 120 de secunde), de obicei un PDF uriaș sau deteriorat ori o scanare foarte mare. | Mărește limita, de exemplu `CARTACOLIBRI_EXTRACT_TIMEOUT=600`, apoi **Update index**. Sau împarte / reexportă fișierul. Motivul este afișat sub „Files skipped”. |
| „AI engine not running … (404)” | Adresa indică ceva care nu este motorul sau nu este încărcat niciun model. | Deschide ⚙, apasă „Find the engine” și alege adresa listată; atât `…:8000`, cât și `…:8000/v1` funcționează. Asigură-te că un model este încărcat în Colibri Companion. |

## Glosar în cuvinte simple

- **Index** — Un catalog al cuvintelor din fișierele tale, păstrat pentru ca o căutare să dureze cât o clipire, în loc să citească totul din nou.
- **RAG** — „Retrieval-augmented generation” (generare augmentată prin regăsire): mai întâi găsește pasajele relevante din fișierele tale, apoi lasă IA-ul să răspundă folosind doar acelea.
- **Citare [S1]** — Un marcaj ca [S1] sau [S2] într-un răspuns. Indică fișierul-sursă din care provine propoziția, ca să o poți verifica.
- **Grup** — O listă denumită de fișiere (un proiect, o temă) în care poți căuta sau despre care poți întreba iar și iar.
- **Gateway** — Mica adresă web (implicit `http://127.0.0.1:8000`) prin care CartaColibri vorbește cu motorul Colibrì.
- **Snapshot** — O copie HTML salvată a unei pagini web, făcută de fiecare dată când o salvezi cu web-grab, ca să păstrezi ce spunea în ziua aceea.
- **Watch** — Două lucruri: `cartacolibri watch` ține indexul la zi, iar `cartacolibri webwatch` redescarcă paginile pe care le urmărești și arată ce s-a schimbat.

## Confidențialitate și siguranță

- **Unde sunt păstrate lucrurile.** Tot ce scrie CartaColibri se află într-un singur dosar, `<home>`: implicit `~/.cartacolibri`, sau dosarul din `CARTACOLIBRI_HOME`. În interior: `index.sqlite` (indexul de căutare), `groups.json`, `library/uploads/` (fișierele pe care le încarci), `outputs/` (rezultatele pe care ai ales să le salvezi), `snapshots/` și `web.json` (paginile web salvate), `highlights.json`, `watch.json`, `settings.json` și `clip.token` (un secret pentru bookmarklet: nu-l partaja).
- **Originalele tale sunt doar în citire.** CartaColibri îți citește documentele și nu le modifică, nu le mută și nu le șterge niciodată.
- **Pagina este doar locală.** Serverul ascultă numai pe `127.0.0.1`, astfel că alte calculatoare din rețeaua ta nu pot ajunge la el. Refuză, de asemenea, cererile a căror adresă sau origine nu este locală.
- **Antetul `X-Colibri-UI`.** Fiecare apel făcut de pagină către propriul server poartă acest antet. O pagină web pe care o vizitezi într-o altă filă nu îl poate adăuga, deci nu poate face ca browserul tău să acceseze pe la spate aplicația locală.
- **Nimic nu părăsește `127.0.0.1`, în afară de paginile pe care ceri să fie descărcate.** Fără telemetrie, fără analiză de utilizare, fără cloud. web-grab descarcă doar adresele pe care i le dai (și paginile pe care ai ales să le urmărești). Nici site-ul de prezentare nu încarcă nimic de pe alte servere.
- **Istoricul este dezactivat implicit.** Istoricul browserului web-grab există doar dacă îl activezi (`cartacolibri history on`), rămâne pe discul tău, iar `cartacolibri history clear` îl șterge.

## Stare sinceră

CartaColibri este software **alpha** (versiunea 0.2.0-alpha): funcționează, dar așteaptă-te la asperități și păstrează copii de siguranță ale oricărui lucru important. Linux este platforma cel mai bine testată: browserul web-grab este autotestat acolo în CI. Pe **Windows și macOS** browserul este compilat în CI, dar **nu a fost niciodată rulat manual**. Verificările automate de pe GitHub (CI) trec pe Linux, Windows și macOS. Documentele tale sunt în siguranță oricum, deoarece sunt doar citite. Descărcările portabile pentru Linux, Windows și macOS se află pe pagina **Releases** de pe GitHub (marcate ca pre-lansare).

## Securitate

Ai găsit o vulnerabilitate? Te rugăm să o raportezi în privat, așa cum este descris în [SECURITY.md](SECURITY.md); te rugăm să nu deschizi mai întâi o problemă publică. Modul în care serverul se apără (doar loopback, antetul `X-Colibri-UI`, fără adrese private în web-grab, originale doar în citire) este descris în [docs/threat-model.md](docs/threat-model.md).

## Licență și mulțumiri

CartaColibri este lansat sub **licența MIT**. Este o implementare Rust clean-room: vorbește cu motorul [Colibrì](https://github.com/JustVugg/colibri) (JustVugg, Apache-2.0) doar prin gateway-ul său HTTP public și nu conține nimic din codul acestuia. Stratul de index și căutare urmează comportamentul descris în manualul public al DocFetcher; nu este folosit cod DocFetcher. Browserul web-grab este construit pe webview-ul propriu al sistemului de operare și nu conține cod Falkon.

**Alexandru-Ionuț Chiuță** · **Alexandru Dumbrava** (coautor)

## Mai multe

[Documentație completă](docs/cartacolibri.md) · [Motorul Colibrì](https://github.com/JustVugg/colibri) · [Contribuții](CONTRIBUTING.md) · [📄 Tutorial PDF ilustrat](docs/cartacolibri/CartaColibri-Tutorial.en.pdf)

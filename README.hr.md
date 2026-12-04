<p align="center"><img src="assets/cartacolibri-logo.png" width="320" alt="CartaColibri — lokalna AI knjižnica"></p>

<p align="center"><b>Vaši dokumenti, pretraživi i objašnjeni — 100 % lokalno.</b></p>

<p align="center">[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · <b>Hrvatski</b> · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)</p>

CartaColibri je lokalna AI knjižnica izgrađena na stroju Colibrì. Indeksira mape koje odaberete, omogućuje vam da ih pretražujete u tren oka, a zatim traži od lokalnog jezičnog modela da sažme, izvuče podatke ili sintetizira skupine vaših datoteka — uvijek navodeći izvornu datoteku. Ništa ne napušta vaše računalo, a vaši izvornici nikada se ne mijenjaju.

## Vaših prvih 5 minuta

Nije potrebno iskustvo. Tri koraka i pretražit ćete i sažeti vlastite datoteke.

1. **Pokrenite je.** Raspakirajte prijenosni zip i pokrenite pokretač ili upišite `cartacolibri start` u terminal. Preglednik prikazuje lokalnu stranicu, `http://127.0.0.1:8765/`.
2. **Dodajte mapu.** Na stranici otvorite **Knjižnica**, upišite putanju mape, primjerice `~/Documents`, i kliknite **Dodaj mapu**. Prvo indeksiranje velike mape može potrajati nekoliko minuta. Vaše se datoteke samo čitaju, nikada ne mijenjaju.
3. **Pretražite, pa pitajte.** Otvorite **RAG-fetch**, pretražite riječ, označite nekoliko datoteka i stvorite skupinu. Zatim otvorite **RAG-CARTA**, odaberite **Sažmi** i kliknite **Pokreni**. Još nemate instaliran AI model? Označite **Izvanmrežni način (bez modela)** i ipak probajte.

Više volite terminal? Isti koraci:

```bash
cartacolibri start                 # step 1 - leave this window open (use a second one for the rest)
cartacolibri add ~/Documents       # step 2
cartacolibri group set Demo ~/Documents
cartacolibri summarize "main points" --group Demo --mock   # step 3 - --mock = no AI model needed
```

## Što radi

- **Knjižnica** — svaki lokalni dokument s njegovom lokacijom; dodavanje ili uklanjanje mapa, učitavanje datoteka, pregled, po želji spremanje OCR teksta.
- **RAG-fetch** — inkrementalni indeks cjelovitog teksta u stilu DocFetchera (riječi, „fraze“, prefiks*, AND/OR/NOT, filtri po vrsti, veličini, lokaciji) i ponovno iskoristive **skupine** datoteka.
- **RAG-CARTA** — tri lokalna zadatka nad skupinom: **sažimanje**, **izdvajanje** (tablica ili JSON, „NIJE PRONAĐENO“ umjesto nagađanja), **sinteza** (teme, zajedničke točke, proturječja). Svaki odgovor citira [S1], [S2]… i navodi svoje izvore.
- **Privatnost po dizajnu** — bez oblaka, bez telemetrije; izvornici se samo čitaju. 27 jezika: EN, RO, FR, IT, ES, PT, DE, HU, UK, TR, CRH, RU, SR, SK, BG, HR, EL, YI, CS, PL, HY, RUE, SQ, MK, RMY, EO, LA.
- **web-grab** — mali preglednik u Rustu (clean-room) s karticama koji poznaje vašu knjižnicu: značka kada je stranica već spremljena (i kada se promijenila), povezani dokumenti dok pregledavate, spremanje jednim klikom, pitanja vašem lokalnom Colibrìju o stranici — ili o svim otvorenim karticama, s citatima. Naredba i bookmarklet pokrivaju druge preglednike. Također: 🖍 isticanja spremljena sa stranicom, 👁 praćene stranice s razlikom (diff) onoga što se promijenilo (`cartacolibri webwatch`), HTML snimka svakog spremanja, povijest pretraživanja po izboru (opt-in) kroz koju se može pretraživati (`cartacolibri history on`), 🗂📝📊 sažimanje ili izdvajanje preko kartica te `?pitanje` u adresnoj traci za pitanje cijeloj knjižnici.

## Napredne mogućnosti

- **Pretraga** — živa traka napretka tijekom indeksiranja; „jeste li mislili…?“ za pogreške u tipkanju, s prijedlozima u obliku čipova kada ništa ne odgovara; navedeni duplikati i jasan razlog za svaku preskočenu datoteku. Filtre upisujte izravno u okvir (`ext:pdf`, `path:`, `size:>1mb`, datumi `after:`/`before:`, regularni izrazi `re:`), označite **Pametna pretraga** da dodate srodne riječi i vidite koliko pogodaka ima svaka vrsta datoteke.
- **Organizacija** — oznake, zvjezdica i privatna bilješka na svakom dokumentu; ostaju sačuvane nakon ponovnog indeksiranja. Pogledajte srodne dokumente, što ste nedavno i najčešće otvarali te spremite pretrage kao pametne zbirke.
- **14 zadataka** — usporedba, vremenska crta, pojmovnik, nacrt, radnje, česta pitanja, kartice za učenje, kviz, prijevod, objašnjenje, proturječja, uz sažimanje, izdvajanje i sintezu. Označite **provjeri citate** da se označe rečenice koje izvori ne potvrđuju i odaberite jezik odgovora.
- **Razgovor** — postavljajte potpitanja nad cijelom knjižnicom ili jednom skupinom. Odgovori citiraju svoje izvore ili iskreno kažu „nije pronađeno u vašim dokumentima“ umjesto nagađanja. Svaki odgovor prikazuje ocjenu **utemeljenosti** (Grounding) i označava rečenice ili brojeve koje izvori ne potvrđuju. Označite „Svako pitanje zasebno“ za rad bez pamćenja ili ograničite dokumente na vremensko razdoblje.
- **Dijeljenje i zaštita** — izvezite skupinu, oznaku ili pretragu kao Markdown, CSV, JSON ili zip, s citatima; prikaz Statistika s grafikonima i vremenskom crtom; sigurnosna kopija u jednoj datoteci s kontrolnim zbrojevima; Provjera/Popravak indeksa.
- **Uvoz sadržaja** — uvezite oznake preglednika, mapu Obsidiana, Zotero/BibTeX, CSV iz Pocketa/Raindropa ili izvoze iz Evernotea te pratite RSS/Atom izvore (OPML unutra i van): postaju bilješke koje se mogu pretraživati. Indeksiraju se i e-pošta, kalendar, titlovi i bilježnice.
- **Uvid** — „Proturječja“ (ista rečenica, drugi broj ili datum), „Karta tema“ (mjehurići), „Što je novo“ od nekog datuma, „Usporedi 2“ dokumenta, „Imena i brojevi“ (e-adrese, poveznice, iznosi, datumi, telefoni), „Dosje“ o imenu i „Provjeri činjenice u mom tekstu“ prema vašoj knjižnici.
- **Automatizacija i povezivanje** — `digest` ponovno pokreće spremljenu pretragu i javlja samo ono što je novo (ponavlja, dodaje u datoteku, sažima ili sprema datoteku e-pošte); `mcp` omogućuje drugim AI aplikacijama da pretražuju, čitaju, pitaju, provjeravaju činjenice i traže dosjee u vašoj knjižnici, samo za čitanje.
- **Kopije i datumi** — „Duplikati“ (dokumenti koji su kopije ili gotovo kopije, s mjerom sličnosti) i „Kronologija“ (svaka datirana rečenica po vremenskom redu).

## Novo u 0.2.0-alpha.13

- **Rukopis: iskrivljene, naopako okrenute i linijama ispunjene stranice čitaju se bolje** — Stranica fotografirana pod kutom prvo se ispravlja, linije bilježnice se uklanjaju, a stol i prazne margine obrezuju, tako da pismo ispuni sliku. Ako prvi isječak ne nalikuje jeziku, stranica se isprobava okrenuta za četvrtinu, pola i tri četvrtine kruga i zadržava se najbolji položaj: fotografija snimljena postrance ili sken umetnut naopako više se ne vraćaju kao besmislica. Visoke stranice režu se između redaka teksta, nikada kroz redak, a očitanja svakog isječka uspoređuju se zasebno, pa se duga stranica provjerava redak po redak. Imena iz `handwriting-words.txt` vraćaju se na vaš pravopis kada ih je očitanje napisalo bez dijakritika ili s jednim pogrešnim slovom, rumunjska slova ș i ț uvijek izlaze sa zarezom (nikada s cedilom), brbljanje modela, beskrajna ponavljanja i nevidljivi znakovi uklanjaju se, a upit sada poznaje pismo i stari pravopis jezika (Kurrent za njemački, stariji rumunjski). Za najpažljivije čitanje postavite `COLI_HANDWRITING_QUALITY=max`: treće, visokokontrastno očitanje, svako od tri postavljeno na drukčiji način (slovo po slovo, prvo znamenke i datumi) i glasanje.

## Novo u 0.2.0-alpha.3 do alpha.12

- **Filtri izravno u okviru za pretragu** — Upišite `ext:pdf`, `path:contracts`, `size:>1mb`, `after:2025-01`, `before:2025-06-30` ili `re:INV-\d+` (regularni izraz) uz svoje riječi i rezultati se sužavaju. Rade na web-stranici, u naredbenom retku i putem API-ja.
- **Pametna pretraga** — Označite „Pametna pretraga“ i vaš lokalni AI dodaje nekoliko sinonima i srodnih riječi (kao običan OR, pa se točna podudaranja i dalje rangiraju prva). Dodatne riječi prikazane su ispod okvira. Ako nijedan stroj ne radi, jednostavno dobivate običnu pretragu.
- **Razgovor s jednim pitanjem** — Označite „Svako pitanje zasebno“ i razgovor zaboravlja prethodna pitanja: svaki odgovor dolazi samo iz vaših dokumenata, s njegovim izvorima.
- **MCP poslužitelj za druge AI aplikacije** — `cartacolibri mcp` omogućuje drugim AI aplikacijama da pretražuju vašu knjižnicu, čitaju dokument i postavljaju pitanja o njemu putem Model Context Protocola. Samo je za čitanje, radi na vašem računalu i doseže samo dokumente koje je vratila pretraga.
- **Sažetak onoga što je novo** — `cartacolibri digest NAME` ponovno pokreće spremljenu pretragu i javlja samo dokumente koji su se pojavili od zadnjeg puta. Dodajte `--every 60` za ponavljanje svakog sata, `--out report.md` za dodavanje u datoteku i `--summarize` za kratak sažetak od vašeg lokalnog AI-ja.
- **Znajte koliko vjerovati odgovoru** — Svaki odgovor u razgovoru sada prikazuje ocjenu „utemeljenosti“ (Grounding): koliko se svake rečenice doista nalazi u izvorima koje citira, uz rečenice koje valja ponovno provjeriti i brojeve koji se ne pojavljuju ni u jednom izvoru.
- **Usporedite dva dokumenta i vidite svako ime i broj** — Označite dva dokumenta i pritisnite „Usporedi 2“ da vidite, rečenicu po rečenicu, što se razlikuje između dviju verzija. „Imena i brojevi“ navodi svaku e-adresu, poveznicu, novčani iznos, datum i telefonski broj u vašoj knjižnici te gdje se pojavljuju. U naredbenom retku: `compare` i `entities`.
- **Uočite proturječja, pogledajte kartu tema, pratite što se promijenilo** — „Proturječja“ navode rečenice u različitim dokumentima koje se slažu osim u broju ili datumu (500 naspram 550). „Karta tema“ grupira vaše dokumente prema tome o čemu govore. „Što je novo“ navodi što se promijenilo od nekog datuma. U naredbenom retku: `conflicts`, `topics`, `changes --since`.
- **Provjerite činjenice u vlastitom tekstu prema svojoj knjižnici** — Zalijepite nacrt u „Provjeri činjenice u mom tekstu“ i svaka je rečenica označena kao potkrijepljena, djelomično potkrijepljena, brojevi se razlikuju ili nije pronađena, s najboljim dokazima iz vaših dokumenata. „Dosje“ skuplja sve što vaša knjižnica kaže o nekom imenu ili pojmu, s njegovim datumima i iznosima. Druge AI aplikacije dobivaju oboje preko MCP poslužitelja.
- **Pitajte o vremenskom razdoblju i primajte sažetke kao datoteke e-pošte** — U razgovoru odaberite „Dokumenti od … do …“ i odgovor dolazi samo iz dokumenata izmijenjenih u tom razdoblju (CLI: `chat --since --until`). Karta tema sada je slika od mjehurića po kojima možete klikati. `digest --mail-to you@example.org` također sprema svako izvješće kao datoteku e-pošte u mapu izlaznih poruka; dodajte `--sendmail` da je predate programu za e-poštu vašeg računala. Ništa drugo ne napušta vaše računalo.
- **Povežite poznate usluge za razgovor i usporedite ih** — `cartacolibri providers` navodi Ollama, LM Studio, Mistral, OpenAI, Gemini, Cohere, NVIDIA, Claude i Meta; `--provider NAME:MODEL` koristi jednu u razgovoru i zadacima, a `versus` postavlja više njih isto pitanje nad istim odlomcima. Usluge u oblaku zahtijevaju `--allow-cloud` i ključ, jer im se šalju vaši odlomci.
- **Povijest razgovora i gumb prema pregledniku web-grab** — Ispod razgovora sada se nalazi popis vaših prošlih razgovora: pretražujte ih, otvorite jedan da ga pročitate i nastavite gdje ste stali, izbrišite jedan ili sve. Čuvaju se samo u vašem pregledniku. U „Uvoz sadržaja“ novi gumb otvara preglednik web-grab nad istom knjižnicom. Cijelu povijest možete spremiti i kao jednu datoteku te je uvesti natrag; to je isti otvoreni format koji koristi Colibri Companion ([docs/CHAT-HISTORY.md](../CHAT-HISTORY.md)).
- **OCR s LegatorOCR-om, „Izbriši odabrano“, čitljivi razlozi preskakanja** — Skenovi i fotografije sada se mogu čitati putem LegatorOCR-a, istog programa koji koristi Colibri Companion (tesseract i dalje radi). Novi gumb „Izbriši odabrano“, `cartacolibri forget` i ✕ pored preskočenih datoteka uklanjaju ih iz knjižnice zauvijek, a da se datoteke ne diraju. Razlozi zbog kojih je datoteka preskočena sada se prikazuju na vašem jeziku, a ograničenje veličine od 80 MB može se povisiti pomoću CARTACOLIBRI_MAX_FILE_MB.
- **Pronađite kopije i čitajte knjižnicu kao vremensku crtu** — „Duplikati“ navodi dokumente koji su kopije ili gotovo kopije jedni drugih, s mjerom sličnosti. „Kronologija“ stavlja svaku datiranu rečenicu vaše knjižnice po vremenskom redu, uz dokument iz kojeg dolazi. U naredbenom retku: `dupes`, `chronology`.
- **Pretraga po značenju, mjerenje vaše pretrage, više formata** — `embed` priprema pretragu po značenju pomoću modela za ugradnju (embedding) vašeg lokalnog stroja; `search --mode hybrid` tada pronalazi tekstove koji koriste druge riječi od vašeg pitanja, a `eval` mjeri koliko dobro svaki način pronalazi ono što očekujete. Novi formati: tar i tar.gz, OpenDocument proračunske tablice i prezentacije, Office datoteke s makronaredbama te stari doc, xls i ppt putem antiworda, catdoca ili LibreOfficea. Alati za cijelu knjižnicu (imena i brojevi, kopije, proturječja, teme) ubrzani su s minuta na manje od sekunde na 20 000 dokumenata, a filtri sada vide cijelu knjižnicu.
- **Gumbi koji govore istinu i kraj prekida nakon 10 minuta** — „Otvori preglednik web-grab“ sada provjerava je li se preglednik doista otvorio i, ako nije, prikazuje razlog koji je dao. Novi gumb „Otvori LegatorOCR“ pored OCR opcija otvara prozor LegatorOCR-a. Dugi zadatak ili razgovor (veliki model nad velikom skupinom može trajati mnogo minuta) stranica više ne prekida nakon 10 minuta porukom „Operacija je prekinuta“: vrijedi samo vlastito ograničenje stroja, a mjerač vremena pokazuje koliko dugo traje.
- **LegatorOCR nalazi svoj put i čita široke skenove cijele** — CartaColibri sada traži LegatorOCR pored sebe, u mapi `App` i u mapama raspakiranog preuzimanja te bez ponovnog pokretanja primjećuje kopiju koju dodate. Široki JPG skenovi više se ne režu na dva dijela, pa se ne gube retci, a skenirani PDF-ovi čitaju se OCR-om čak i kada je instaliran poppler. „Otvori LegatorOCR“ također stvara mapu `from-legatorocr` koja pripada vašoj knjižnici: spremite tamo PDF ili tekst i on se pridružuje knjižnici pri sljedećem indeksiranju.
- **Spremanje iz LegatorOCR-a izravno u vašu knjižnicu** — Kada se LegatorOCR otvori iz CartaColibrija, njegov izbornik Datoteka sada nudi „Spremi PDF u knjižnicu CartaColibri“. PDF ide u mapu `from-legatorocr` vaše knjižnice bez dijaloga za datoteke (postojećem se imenu dodaje -2, -3, … pa se ništa ne zamjenjuje) i indeksira se s ostalim. Za to je potrebna izvedba LegatorOCR-a koja sadrži novu stavku izbornika; starije i dalje rade, samo spremate u tu mapu ručno.
- **Sortirajte knjižnicu i rezultate po bilo kojem stupcu** — Kliknite naslov stupca u popisu knjižnice ili u rezultatima pretrage za sortiranje: naziv od A do Ž, vrsta, veličina (najveći prvi) ili lokacija. Drugi klik obrće redoslijed, treći vraća izvorni redoslijed (za rezultate: po relevantnosti). Strelica u naslovu pokazuje smjer, naslovi rade s tipkovnicom (Tab, zatim Enter ili razmaknica), a čitači zaslona najavljuju redoslijed.
- **Ono što LegatorOCR spremi samo se pridružuje knjižnici, a dokumente možete preimenovati** — Datoteke koje LegatorOCR spremi u mapu `from-legatorocr` knjižnice sada se preuzimaju automatski: unutar nekoliko sekundi nakon što je datoteka dovršena, indeksira se i pojavljuje na popisu, a poruka kaže koliko ih je stiglo. Nema potrebe pritiskati „Ažuriraj indeks“. Novi gumb Preimenuj pored „Izbriši odabrano“ preimenuje samu datoteku u njezinoj mapi (nastavak se zadržava, već zauzeto ime se odbija), a zapis u knjižnici i svaka skupina koja je navodi slijede ga, pa se ništa ne indeksira ponovno.
- **Čitajte rukom pisana pisma i zadržite samo događaje** — Uključite „Čitaj rukopis“ (u bočnoj ploči, ili `--handwriting`, ili `CARTACOLIBRI_HANDWRITING=1`) i fotografije ili skenovi rukom pisanih pisama šalju se vašem vlastitom AI stroju, koji gleda sliku i zapisuje tekst; taj se tekst indeksira i može se pretraživati kao svaki dokument. Ako model ne vidi slike, koristi se obični OCR. Novi zadatak, Pisma: samo događaji (`cartacolibri task letters`), zatim piše sažetak koji zadržava samo ono što se dogodilo — tko, što, kada, gdje — a izostavlja pozdrave, osjećaje i mišljenja; riječ koju model nije mogao pročitati ostaje [nečitko] i nikada se ne pogađa. Model je prvi koji vaš stroj navede, ili `COLI_VISION_MODEL`. Da bi se čitalo što bolje, slika se prvo ispravlja i sjene joj se izjednačuju, visoke stranice režu se na preklapajuće isječke, svaka se stranica čita dvaput (poboljšana i obična) i oba se očitanja uspoređuju riječ po riječ; sumnjive riječi označavaju se [?riječ], a imena, brojevi i datumi nikada se ne pogađaju. Najbolji model za vid koji vaš stroj navodi bira se sam, popis imena i mjesta u `handwriting-words.txt` (jedno po retku, u mapi podataka CartaColibrija) pomaže modelu da ih ispravno napiše, `COLI_HANDWRITING_LANG` mu govori jezik, a svako se očitanje čuva pa se stranica nikada ne čita dvaput. Rade i TIFF i BMP slike, a `COLI_HANDWRITING_QUALITY=fast` mijenja pomnost za brzinu. Slike idu samo stroju na ovom računalu ili u vašoj lokalnoj mreži (bilo gdje drugdje treba `COLI_ALLOW_CLOUD=1`), prazna stranica nikada se ne šalje modelu, a stranica koja zakaže na pola puta nastavlja gdje je stala.

## Novo u 0.2.0-alpha.2

- **Adresa stroja jednostavno radi** — `http://127.0.0.1:8000` i `http://127.0.0.1:8000/v1` jednako su dobri. CartaColibri čita popis modela s `/v1/models`, sam odabire učitani model i više mu ne treba stranica `/health`. To rješava poruku „AI stroj ne radi (404)“.
- **Sam pronalazi vaš AI** — CartaColibri traži pokrenuti stroj na ovom računalu: vlastite postavke Colibri Companiona, datoteku za otkrivanje, zatim uobičajene lokalne portove (8000, 8080, 11434, 1234, 8001, 5000). Ispituju se samo loopback adrese. Otvorite ⚙ da vidite što je pronađeno ili pritisnite „Pokreni Colibri Companion“.
- **Status uživo i brzina** — Zaglavlje prikazuje pokrenuti model i je li pronađen automatski, osvježava se svakih nekoliko sekundi. Ispod svakog odgovora vidite iskorištene tokene i brzinu; ispod 3 tokena/s dobivate savjet da odaberete manji model. Zahtjevi idu stroju jedan po jedan.
- **Web-stranice iz dijaloga za uvoz** — U „Uvoz sadržaja“ novinski izvori ustupili su mjesto web-grabu: zalijepite adresu i spremite stranicu kao jednu samostalnu HTML ili MHTML datoteku u svoju knjižnicu. Izvori su i dalje tu, sklopljeni.
- **Tri gumba u pregledniku web-grab** — „Spremi u mapu“ čuva tekstualnu kopiju u vašoj knjižnici, „Preuzmi HTML web-mjesta“ sprema stranicu (Shift+klik za MHTML), „PDF“ je ispisuje u PDF. PDF je na Linuxu tih; na Windowsu i macOS-u otvara se dijalog za ispis i odabirete „Spremi kao PDF“.
- **Spremljene stranice mogu se pretraživati** — Datoteke `.mhtml` i `.html` indeksiraju se s ispravnim skupom znakova, pa se spremljena stranica pronalazi kao svaki dokument. Dijelovi stranice koji žive na privatnim adresama nikada se ne preuzimaju niti povezuju.

## Brzi početak

Izgradite je (ili preuzmite prijenosni zip) i pokrenite lokalnu stranicu. Za AI zadatke pokrenite i stroj Colibrì s modelom koji stane u vaš RAM (vidite njegovu dokumentaciju):

```bash
git clone https://github.com/chiuta/CartaColibri
cd CartaColibri
cargo build --release                       # Rust 1.90+, or use the portable zip
./target/release/cartacolibri serve         # then open http://127.0.0.1:8765/
coli web --model ~/colibri-models/<model>   # Colibrì engine, only for the AI tasks
```

Ili koristite naredbeni redak, bez potrebe za modelom za isprobavanje (`--mock` je izvanmrežna zamjena):

```bash
cartacolibri add ~/Documents
cartacolibri search "contract*" --ext pdf,docx
cartacolibri group set Contracts ~/Documents/contracts
cartacolibri synthesize "payment terms" --group Contracts --save --mock
cartacolibri grab https://example.org/article      # web-grab (command line)
cartacolibri-browser https://example.org           # web-grab (browser)
```

## Više naredbi

| Naredba | Što radi |
|---|---|
| `start [--folder F] [--port N] [--no-open] [--no-serve]` | Vođeni početak: odaberite mapu, indeksirajte je, otvorite web-stranicu. |
| `doctor` | Provjerava stroj, OCR, PDF alate, disk i port te ispisuje točan popravak za svaki problem. |
| `add FOLDER`, `remove FOLDER`, `folders`, `index [FOLDER]`, `problems` | Registrira ili zaboravlja mapu (datoteke se nikada ne diraju), navodi mape, ponovno indeksira i navodi datoteke koje se nisu mogle pročitati. |
| `watch [--interval S]` | Održava indeks ažurnim: ponovno skenira mape svakih S sekundi. |
| `search QUERY [--ext pdf,txt] [--min-kb N] [--max-kb N] [--path P] [--group G] [--mode bm25\|semantic\|hybrid] [--json]` | Pretražuje knjižnicu. Riječi, "fraze", prefiks*, AND/OR/NOT i filtri izravno u upitu: `ext:pdf` `path:contracts` `size:>1mb` `after:2025-01` `before:2025-06-30` `re:INV-\d+`. |
| `list [--group G] [--json]`, `group set/list/show/rm/from-search` | Navodi dokumente; skupine su imenovani skupovi dokumenata koje možete pretraživati ili o njima pitati. |
| `summarize`, `extract`, `synthesize` (iste opcije kao `task`, uz `--fields`) | Prečaci za tri glavna zadatka: sažeti svaki dokument, izdvojiti polja ili spojiti više njih u jedan odgovor. |
| `grab URL`, `bookmarklet` | Sprema web-stranicu u knjižnicu (HTML, MHTML ili PDF); bookmarklet to radi iz bilo kojeg preglednika. |
| `serve [--port N] [--url ENGINE]` | Pokreće web-stranicu na ovom računalu (http://127.0.0.1:PORT). |
| `completions bash\|zsh\|fish\|powershell`, `import-json FILE` | Ispisuje skriptu za dovršavanje tabulatorom za vašu ljusku; ponovno uvozi oznake, zvjezdice, bilješke i skupine izvezene kao JSON. |
| `task NAME [request] --group G \| --tag T \| --query Q [--mock] [--verify] [--lang xx] [--save md\|html\|txt]` | 14 zadataka (compare, timeline, glossary, outline, actions, faq, flashcards, quiz, translate, explain, contradictions, summarize, extract, synthesize); `--verify` označava rečenice čiji `[S#]` tekst ne potkrepljuje |
| `chat [--group G] [--since DATE] [--until DATE] [--lang xx] [--fallback]` | višekratna pitanja nad vašom knjižnicom; odgovori su citirani ili kažu „nije pronađeno u vašim dokumentima“ |
| `tag add/rm/list/show`, `star [--off]`, `note` | vaša vlastita organizacija, sačuvana nakon ponovnog indeksiranja |
| `saved add/list/run/rm` | spremljene pretrage / pametne zbirke |
| `recent`, `related PATH` | što ste nedavno otvarali; slični dokumenti |
| `export [--saved NAME] --format md\|csv\|json\|zip` | dijeli skupinu, oznaku ili spremljenu pretragu s citatima |
| `backup OUT [--index]`, `backup-check ZIP`, `restore ZIP` | sigurnosna kopija u jednoj datoteci s kontrolnim zbrojevima; provjerite je; vratite je |
| `verify [--repair]` | provjerava indeks; s `--repair` ga ponovno gradi iz vaših datoteka |
| `stats`, `timeline` | brojke o vašoj knjižnici; dokumenti po mjesecima |
| `import PATH` | oznake `.html`, mapa Obsidiana, `.bib`, Pocket/Raindrop `.csv`, Evernote `.enex` |
| `feeds add/list/rm/poll`, `feeds opml-import/opml-export` | RSS/Atom pretplate spremljene kao bilješke |
| `webwatch`, `history` | praćene web-stranice s razlikom (diff); povijest pregledavanja po izboru (opt-in) |
| `forget PATH… \| --list \| --undo PATH…` | Trajno uklanja datoteke iz knjižnice (isto kao „Izbriši odabrano“ na web-stranici): same se datoteke nikada ne diraju, a ponovno indeksiranje ih ne vraća. `--list` ih prikazuje, `--undo` ih ponovno pušta unutra. |
| `providers [--json]` | Navodi usluge za razgovor koje možete povezati (Ollama, LM Studio, Mistral, OpenAI, Gemini, Cohere, NVIDIA, Claude, Meta) i koje su spremne. Koristite jednu s `--provider NAME[:MODEL]` uz `chat`, `task`, `summarize`…; one u oblaku zahtijevaju i `--allow-cloud` i ključ, jer im se šalju vaši odlomci. |
| `versus "QUESTION" [--providers mock,colibri,ollama:llama3.2,mistral:MODEL…] [--group G] [--lang xx] [--allow-cloud] [--json]` | Postavlja više modela isto pitanje nad istim odlomcima i uspoređuje ih: vrijeme, duljinu, citate i koliko citata izgleda nepotkrijepljeno, zatim svaki odgovor. |
| `digest NAME [--every MIN] [--out FILE.md] [--summarize] [--all] [--mail-to ADDR [--sendmail]]` | Ponovno pokreće spremljenu pretragu i javlja samo dokumente koji su novi od zadnjeg puta; ponavlja, dodaje u datoteku, sažima vašim lokalnim AI-jem ili sprema datoteku e-pošte u mapu izlaznih poruka. |
| `entities [--kind email\|url\|money\|date\|phone] [--group G] [--json]` | Svaka e-adresa, poveznica, novčani iznos, datum i telefonski broj koje vaši dokumenti spominju, s dokumentima u kojima se pojavljuju. |
| `compare A B [--json]` | Uspoređuje dva dokumenta rečenicu po rečenicu: koliko su slični i što je samo u jednom od njih (A i B su putanje ili njihovi završetci). |
| `conflicts [--group G] [--json]` | Parovi rečenica u različitim dokumentima koje se slažu osim u broju ili datumu (500 naspram 550): kandidati za provjeru, a ne presude. |
| `dupes [--group G] [--min 0.6] [--json]` | Pronalazi dokumente koji su kopije ili gotovo kopije jedni drugih (izvozi, nacrti, ista datoteka spremljena dvaput), s mjerom sličnosti i koliko se manjeg nalazi unutar drugog. |
| `chronology [--group G] [--limit N] [--json]` | Svaka datirana rečenica knjižnice po vremenskom redu, s dokumentom iz kojeg dolazi (datumi kao 2025-03-12, 12.03.2025 ili 12/03/2025, prvo dan; ili s nazivom mjeseca na bilo kojem od 8 jezika: 12 March 2025, 12 martie 2025). Mjesečni broj dokumenata je `timeline`. |
| `embed [--embed-model M] [--batch 32] [--limit N] [--reset] [--mock] [--json]` | Priprema pretragu po značenju: model za ugradnju vašeg lokalnog stroja pretvara svaki odlomak u vektor pohranjen u vlastitom indeksu knjižnice. Inkrementalno (samo novi ili izmijenjeni odlomci), nastavljivo (`--limit`) i ništa ne napušta vaš stroj. Zatim `search --mode semantic` ili `--mode hybrid` (riječi i značenje spojeni) pronalazi tekstove koji koriste druge riječi od vašeg pitanja. |
| `eval FILE [--modes bm25,semantic,hybrid] [--json]` | Mjeri koliko dobro pretraga pronalazi ono što očekujete. FILE ima jedno pitanje po retku s očekivanim datotekama (`question<TAB>file1,file2`) ili je JSON (`[{"q": "...", "expect": ["lease.txt"]}]`). Ispisuje hit@1, hit@5, hit@10 i MRR za svaki način te pitanja koja nisu pronađena. |
| `topics [--json]` | Grupira dokumente prema tome o čemu govore (njihove najkarakterističnije riječi). |
| `dossier TERM [--json]` | Sve što knjižnica kaže o nekom imenu ili pojmu: odlomci po dokumentu, uz datume i iznose pronađene u njima. |
| `changes --since DATE [--json]` | Dokumenti izmijenjeni od nekog datuma (YYYY, YYYY-MM ili YYYY-MM-DD), najnoviji prvi. |
| `factcheck FILE\|- [--json]` | Provjerava vaš tekst prema knjižnici: svaka je rečenica označena kao potkrijepljena, djelomična, brojevi se razlikuju ili nije pronađena, s najboljim dokazima. |
| `mcp [--url ENGINE] [--mock]` | MCP poslužitelj preko stdio-a, tako da druge AI aplikacije mogu pretraživati, čitati, pitati, provjeravati činjenice i tražiti dosjee u vašoj knjižnici (samo za čitanje). |

## Kako se sve uklapa

Sloj 0 — vaše mape (samo za čitanje) → RAG-fetch — indeks, pretraga, skupine → RAG-CARTA — AI zadaci putem stroja Colibrì.

## Često postavljana pitanja

**Što znači „lokalno“?**  
Sve radi na vašem vlastitom računalu: stranica, indeks pretrage i AI model. Radi i s iskopčanim mrežnim kabelom. Jedina je iznimka web-grab, koji preuzima web-stranice koje zatražite.

**Šalju li se moji podaci negdje?**  
Ne. Nema oblaka, nema računa, nema telemetrije i nema analitike. Jedini promet koji napušta vaš stroj jesu web-stranice koje izričito tražite da web-grab preuzme. Pojedinosti su u „Privatnost i sigurnost“.

**Colibrì ne radi. Mogu li ga ipak koristiti?**  
Da. Knjižnica i pretraga nikada ne trebaju model. Za sažimanje, izdvajanje i sintezu označite **Izvanmrežni način (bez modela)** (`--mock` u naredbenom retku): dobivate običan odgovor izgrađen iz vaših datoteka, s citatima, ali bez pravog AI izričaja. Za prave odgovore pokrenite stroj Colibrì.

**Što je Colibrì i treba li mi?**  
[Colibrì](https://github.com/JustVugg/colibri) je zaseban lokalni stroj koji pokreće jezični model. Treba vam samo za AI odgovore. Odaberite model čija je datoteka manja od vašeg slobodnog RAM-a i počnite s malim. Vidite Colibrìjevu vlastitu dokumentaciju.

**Koje datoteke može čitati?**  
Tekst i bilješke (txt, md, rst, log, csv, json, yaml, html, rtf), PDF, Word, OpenDocument, PowerPoint i Excel datoteke (docx, odt, pptx, xlsx), epub i, uz uključen OCR, slike i skenirane PDF-ove. Također e-poštu (eml, mbox), kalendare i kontakte (ics, vcf), zip, tar i tar.gz arhive, OpenDocument proračunske tablice i prezentacije (ods, odp) te stare doc, xls i ppt datoteke kada je instaliran antiword, catdoc ili LibreOffice.

**Što je sa skenovima i fotografijama dokumenata?**  
Uključite OCR (`--ocr` ili `CARTACOLIBRI_OCR=1`). Treba mu `tesseract` instaliran na vašem računalu, plus `pdftoppm` za skenirane PDF-ove. Stranica vam kaže kada tesseract nedostaje.

**Kako da ažuriram?**  
Prijenosna inačica: preuzmite noviji zip i raspakirajte ga. Iz izvornog koda: `git pull`, zatim `cargo build --release`. Vaši podaci u `~/.cartacolibri` ostaju gdje jesu, a indeks se osvježava sam, samo za ono što se promijenilo.

**Kako da uklonim sve?**  
Izbrišite mapu programa, zatim izbrišite mapu stanja `~/.cartacolibri` (ili kamo god pokazuje `CARTACOLIBRI_HOME`). To je sve: vaši vlastiti dokumenti nikada nisu dirnuti.

**Je li nešto posebno na Windowsu ili macOS-u?**  
Prijenosni zip postoji za oba, ali Linux je najbolje testiran sustav. Preglednik web-grab kompilira se u CI-ju za Windows i macOS i tamo ga nikada nitko nije ručno pokrenuo. Windowsima za njega treba WebView2 runtime. Ako vas sustav zatraži da potvrdite otvaranje preuzetog programa, potvrdite samo ako ste ga dobili sa stranice projekta.

**Zašto „alpha“?**  
Jer je mlad: jezgra radi i testirana je, ali ne na svakom sustavu, a automatske provjere na GitHubu još nisu potvrđene. Očekujte nedostatke i javite nam ih.

**Može li pretraživati po značenju, a ne samo po riječima?**  
Da, po izboru. Jednom pokrenite `cartacolibri embed`: model za ugradnju vašeg lokalnog stroja pretvara svaki odlomak u brojeve pohranjene u vašoj vlastitoj datoteci indeksa (kasnije se ponovno rade samo novi ili izmijenjeni odlomci). Zatim `search --mode hybrid` (ili `semantic`) pronalazi tekst čak i kada koristi druge riječi od vašeg pitanja. Treba model za ugradnju u stroju (za Ollamu: `ollama pull nomic-embed-text`). Bez njega pretraga riječi radi točno kao prije. `cartacolibri eval` mjeri koliko dobro svaki način pronalazi ono što očekujete.

**Što ne može?**  
Nema agenata koji djeluju sami, nema web-pretrage, nema korisničkih računa, nema aplikacije za telefon i nema sinkronizacije među računalima. Pretraga riječi je točna, ali alati za uvid (proturječja, duplikati, kronologija, imena i brojevi) koriste pravila za riječi i brojeve, a ne razumijevanje: upućuju na stvari za provjeru, nisu presude. Odgovori su samo onoliko dobri koliko je dobar model koji lokalno pokrećete. 8 prijevoda nisu provjerili izvorni govornici, a projekt je alpha. Pošta u .msg i .pst ne čita se (izvezite je u .eml ili .mbox), a audio i video se ne transkribiraju.

**Kako oznake, zvjezdice i bilješke prežive ponovno indeksiranje?**  
Ne pohranjuju se u indeksu pretrage. Žive u maloj vlastitoj datoteci, `organize.json`, u vašoj mapi `<home>`, vezane uz putanju svakog dokumenta. Stoga ih **Ažuriraj indeks**, potpuno ponovno indeksiranje, pa čak i **Provjera/Popravak** (koji ponovno gradi indeks) ostavljaju netaknutima. Ako preimenujete ili premjestite datoteku, ona se računa kao novi dokument, pa oznake ostaju uz staru putanju.

**Kako napraviti sigurnosnu kopiju i vratiti je?**  
Otvorite **Statistika** i pritisnite **Preuzmi sigurnosnu kopiju** (označite okvir da uključite indeks) ili pokrenite `cartacolibri backup my.zip`. To je jedan zip s kontrolnim zbrojevima, koji sadrži vaše oznake, bilješke, skupine, spremljene pretrage i uvezene bilješke, nikada vaše izvorne dokumente. `cartacolibri backup-check my.zip` ga testira, a `cartacolibri restore my.zip` sve vraća. Čuvajte zip negdje drugdje, a ne na ovom računalu.

**Kako uvesti oznake, Obsidian ili Zotero?**  
Kliknite **Uvoz sadržaja** u Knjižnici ili pokrenite `cartacolibri import PATH`. Razumije izvoz oznaka preglednika (`.html`), mapu (vault) Obsidiana, Zotero/BibTeX datoteku `.bib`, Pocket ili Raindrop `.csv` datoteke i Evernote izvoze `.enex`. Svaka stavka postaje mala bilješka u vašoj knjižnici koju možete pretraživati, označavati i citirati. Vaši se izvornici samo čitaju.

**Kako rade izvori (feeds)?**  
U **Uvoz sadržaja → Novinski izvori** zalijepite RSS ili Atom adresu i pritisnite **Pretplati se**. Kada pritisnete **Provjeri sada** (ili pokrenete `cartacolibri feeds poll`), nove se stavke spremaju kao bilješke i indeksiraju, pa ih možete pretraživati i o njima pitati. Ništa se samo ne izvodi u pozadini. Svoje pretplate možete uvoziti i izvoziti kao OPML.

**Što radi „provjeri citate“?**  
Nakon što AI odgovori, CartaColibri ponovno čita svaku rečenicu. Ako rečenica nema citat `[S#]` ili citirani izvor zapravo ne sadrži ono što rečenica kaže, označava se kao `[unsupported]`. To je brza sigurnosna mreža, a ne jamstvo: za sve važno ipak otvorite izvor.

**Zašto je web-stranica odbijena?**  
web-grab preuzima samo javne stranice. Adrese na vašem vlastitom stroju ili privatnoj mreži (`localhost`, `192.168.x.x`, `10.x.x.x` i slično) se odbijaju, pa ga web-stranica nikada ne može prevariti da čita vaše interne usluge. Ako to doista želite, primjerice za vlastiti intranet, pokrenite CartaColibri s `CARTACOLIBRI_GRAB_LOCAL=1`.

## Kada nešto pođe po zlu

Prvo isprobajte `cartacolibri doctor`: provjerava vaše postavke i govori vam što popraviti.

| Simptom | Vjerojatni uzrok | Što učiniti |
|---|---|---|
| `cartacolibri: command not found` | Mapa programa nije u vašem PATH-u. | Pokrenite ga punom putanjom, primjerice `./target/release/cartacolibri`, ili koristite pokretač iz prijenosnog zipa. |
| Stranica se ne otvara na `http://127.0.0.1:8765/` | Lokalna stranica ne radi ili je port zauzet. | Pokrenite `cartacolibri start`. Ako je port zauzet, pokrenite `cartacolibri serve --port 8766` i otvorite tu adresu. |
| Ne znate što nije u redu | Nešto u postavkama nedostaje. | Pokrenite `cartacolibri doctor`: provjerava postavke i govori vam što popraviti. |
| AI zadaci javljaju da ne mogu doći do Colibrìja | Stroj Colibrì ne radi ili sluša na drugoj adresi (zadano `http://127.0.0.1:8000`). | Pokrenite ga (`coli web --model ~/colibri-models/<model>`) ili mu proslijedite adresu pomoću `--url`. U međuvremenu označite **Izvanmrežni način (bez modela)**. |
| Nove se datoteke ne pojavljuju u pretrazi | Indeks ih još nije vidio. | Kliknite **Ažuriraj indeks** ili pokrenite `cartacolibri index`. `cartacolibri watch` ga automatski održava ažurnim. |
| Neke su datoteke navedene pod „Preskočene datoteke“ | Oštećene su, zaštićene, nepodržane ili su skenovi. | Pokrenite `cartacolibri problems` da vidite zašto. Za skenove uključite OCR. |
| Skenovi i slike ne daju tekst | OCR je isključen ili `tesseract` nije instaliran. | Instalirajte `tesseract` (i `pdftoppm` za PDF-ove) i dodajte `--ocr` ili postavite `CARTACOLIBRI_OCR=1`. |
| Odgovor kaže NOT FOUND | Odabrane datoteke to ne sadrže. To je namjerno: nikada ne nagađa. | Provjerite je li odabrana prava skupina, preformulirajte pitanje ili dodajte nedostajuće datoteke u skupinu. |
| Preglednik web-grab se ne otvara | Nedostaje sistemska komponenta. | Linux: instalirajte `libwebkit2gtk-4.1`. Windows: instalirajte WebView2 runtime. U međuvremenu `cartacolibri grab URL` radi i bez njega. |
| Vaša vlastita skripta dobiva `403 missing X-Colibri-UI header` | To je sigurnosna provjera, a ne greška. | Šaljite zaglavlje `X-Colibri-UI: 1` sa svakim pozivom prema `/carta/*`. |
| Indeks izgleda pokvareno: čudni rezultati, nedostajuće datoteke, pogreška o bazi podataka | Datoteka indeksa je oštećena (primjerice zbog rušenja ili punog diska) ili se razišla s vašim mapama. | Otvorite **Statistika**, pritisnite **Provjeri indeks** pa **Popravi indeks** ili pokrenite `cartacolibri verify --repair`. Ponovno gradi indeks iz vaših datoteka; vaše oznake, bilješke i skupine ostaju sačuvane. |
| Datoteka je preskočena jer je bila „prespora“ | Čitanje je trajalo dulje od vremenskog ograničenja (zadano 120 sekundi), obično golem ili oštećen PDF ili vrlo velik sken. | Povisite ograničenje, primjerice `CARTACOLIBRI_EXTRACT_TIMEOUT=600`, zatim **Ažuriraj indeks**. Ili podijelite / ponovno izvezite datoteku. Razlog se prikazuje pod „Preskočene datoteke“. |
| „AI stroj ne radi … (404)“ | Adresa pokazuje na nešto što nije stroj ili nijedan model nije učitan. | Otvorite ⚙, pritisnite „Pronađi stroj“ i odaberite adresu koju navodi; rade i `…:8000` i `…:8000/v1`. Provjerite je li model učitan u Colibri Companionu. |

## Rječnik jednostavnim riječima

- **Indeks** — Katalog riječi unutar vaših datoteka, čuvan da pretrage traju tren umjesto da se sve čita iznova.
- **RAG** — „Retrieval-augmented generation“ (generiranje potpomognuto dohvaćanjem): prvo pronaći relevantne odlomke u vašim datotekama, zatim pustiti AI da odgovori koristeći samo njih.
- **Citat [S1]** — Oznaka poput [S1] ili [S2] u odgovoru. Pokazuje na izvornu datoteku iz koje rečenica dolazi, da je možete provjeriti.
- **Skupina** — Imenovani popis datoteka (projekt, tema) koji možete pretraživati ili o njemu pitati iznova i iznova.
- **Pristupnik (Gateway)** — Mala web-adresa (zadano `http://127.0.0.1:8000`) kroz koju CartaColibri razgovara sa strojem Colibrì.
- **Snimka (Snapshot)** — Spremljena HTML kopija web-stranice, napravljena svaki put kada je spremite s web-grabom, da zadržite što je toga dana pisalo.
- **Praćenje (Watch)** — Dvije stvari: `cartacolibri watch` održava vaš indeks ažurnim, a `cartacolibri webwatch` ponovno preuzima stranice koje pratite i pokazuje što se promijenilo.

## Privatnost i sigurnost

- **Gdje se stvari čuvaju.** Sve što CartaColibri zapisuje živi u jednoj mapi, `<home>`: zadano `~/.cartacolibri` ili mapa u `CARTACOLIBRI_HOME`. Unutar nje: `index.sqlite` (indeks pretrage), `groups.json`, `library/uploads/` (datoteke koje učitate), `outputs/` (rezultati koje ste odlučili spremiti), `snapshots/` i `web.json` (spremljene web-stranice), `highlights.json`, `watch.json`, `settings.json` i `clip.token` (tajna za bookmarklet: nemojte je dijeliti).
- **Vaši su izvornici samo za čitanje.** CartaColibri čita vaše dokumente i nikada ih ne mijenja, ne premješta niti briše.
- **Stranica je samo lokalna.** Poslužitelj sluša samo na `127.0.0.1`, pa druga računala na vašoj mreži ne mogu doći do njega. Također odbija zahtjeve čija adresa ili podrijetlo nisu lokalni.
- **Zaglavlje `X-Colibri-UI`.** Svaki poziv koji stranica upućuje vlastitom poslužitelju nosi ovo zaglavlje. Web-stranica koju posjećujete u drugoj kartici ne može ga dodati, pa ne može natjerati vaš preglednik da iza vaših leđa zaviruje u lokalnu aplikaciju.
- **Ništa ne napušta `127.0.0.1` osim stranica koje tražite da se preuzmu.** Bez telemetrije, bez analitike, bez oblaka. web-grab preuzima samo adrese koje mu date (i stranice koje ste odabrali pratiti). Ni prezentacijsko web-mjesto ne učitava ništa s drugih poslužitelja.
- **Povijest je zadano isključena.** Povijest preglednika web-grab postoji samo ako je uključite (`cartacolibri history on`), ostaje na vašem disku, a `cartacolibri history clear` je briše.

## Iskreno stanje

CartaColibri je **alpha** softver (inačica 0.2.0-alpha): radi, ali očekujte nedostatke i čuvajte sigurnosne kopije svega važnog. Linux je najbolje testirana platforma: preglednik web-grab tamo se samotestira u CI-ju. Na **Windowsu i macOS-u** preglednik se kompilira u CI-ju, ali **nikada nije ručno pokrenut**. Automatske provjere na GitHubu (CI) prolaze na Linuxu, Windowsu i macOS-u. Vaši su dokumenti na sigurnom u svakom slučaju, jer se samo čitaju. Prijenosna preuzimanja za Linux, Windows i macOS nalaze se na stranici **Releases** na GitHubu (označena kao pretprodukcijska inačica).

## Sigurnost

Pronašli ste ranjivost? Prijavite je privatno, kako je opisano u [SECURITY.md](SECURITY.md); molimo, ne otvarajte prvo javni problem. Kako se poslužitelj brani (samo loopback, zaglavlje `X-Colibri-UI`, bez privatnih adresa u web-grabu, izvornici samo za čitanje) zapisano je u [docs/threat-model.md](docs/threat-model.md).

## Licencija i zasluge

CartaColibri je objavljen pod **licencijom MIT**. To je clean-room implementacija u Rustu: razgovara sa strojem [Colibrì](https://github.com/JustVugg/colibri) (JustVugg, Apache-2.0) samo preko njegova javnog HTTP pristupnika i ne sadrži njegov kod. Sloj indeksa i pretrage slijedi ponašanje opisano u javnom priručniku DocFetchera; ne koristi se nikakav kod DocFetchera. Preglednik web-grab izgrađen je na vlastitom webviewu operacijskog sustava i ne sadrži kod Falkona.

**Alexandru-Ionuț Chiuță** · **Alexandru Dumbrava** (koautor)

## Više

[Potpuna dokumentacija](docs/cartacolibri.md) · [Stroj Colibrì](https://github.com/JustVugg/colibri) · [Doprinos](CONTRIBUTING.md) · [📄 Ilustrirani PDF vodič](docs/cartacolibri/CartaColibri-Tutorial.en.pdf)

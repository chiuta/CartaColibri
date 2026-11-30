<p align="center"><img src="assets/cartacolibri-logo.png" width="320" alt="CartaColibri — Biblioteka lokale e IA-së"></p>

<p align="center"><b>Dokumentet tuaja, të kërkueshme dhe të shpjeguara — 100 % lokalisht.</b></p>

<p align="center">[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · <b>Shqip</b> · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)</p>

CartaColibri është një bibliotekë lokale e IA-së e ndërtuar mbi motorin Colibrì. Ajo indekson dosjet që zgjidhni ju, ju lejon t’i kërkoni në një çast, dhe pastaj i kërkon një modeli gjuhësor lokal të përmbledhë, të nxjerrë të dhëna ose të sintetizojë grupe të skedarëve tuaj — gjithmonë duke cituar skedarin burim. Asgjë nuk del nga kompjuteri juaj dhe origjinalet tuaja nuk ndryshohen kurrë.

## 5 minutat tuaja të para

Nuk nevojitet përvojë. Tri hapa dhe do të keni kërkuar e përmbledhur skedarët tuaj.

1. **Nisni.** Shpaketoni zip-in portativ dhe ekzekutoni nisësin, ose shkruani `cartacolibri start` në terminal. Shfletuesi juaj shfaq faqen lokale, `http://127.0.0.1:8765/`.
2. **Shtoni një dosje.** Në faqe hapni **Library**, shkruani shtegun e një dosjeje, për shembull `~/Documents`, dhe klikoni **Add folder**. Indeksimi i parë i një dosjeje të madhe mund të zgjasë disa minuta. Skedarët tuaj vetëm lexohen, nuk ndryshohen kurrë.
3. **Kërkoni, pastaj pyesni.** Hapni **RAG-fetch**, kërkoni një fjalë, shënoni disa skedarë dhe krijoni një grup. Pastaj hapni **RAG-CARTA**, zgjidhni **Summarize** dhe klikoni **Run**. Nuk keni ende model IA të instaluar? Shënoni **Offline mode (no model)** dhe provojeni gjithsesi.

Preferoni terminalin? Të njëjtët tri hapa:

```bash
cartacolibri start                 # step 1 - leave this window open (use a second one for the rest)
cartacolibri add ~/Documents       # step 2
cartacolibri group set Demo ~/Documents
cartacolibri summarize "main points" --group Demo --mock   # step 3 - --mock = no AI model needed
```

## Çfarë bën

- **Library** — çdo dokument lokal me vendndodhjen e tij; shtoni ose hiqni dosje, ngarkoni skedarë, shikojini, opsionalisht ruani tekstin e OCR-së.
- **RAG-fetch** — indeks inkremental i tekstit të plotë në stilin e DocFetcher (fjalë, “fraza”, prefiks*, AND/OR/NOT, filtra sipas llojit, madhësisë, vendndodhjes) dhe **grupe** skedarësh të ripërdorshme.
- **RAG-CARTA** — tri detyra lokale mbi një grup: **summarize** (përmbledh), **extract** (nxjerr; tabelë ose JSON, “NOT FOUND” në vend të hamendjeve), **synthesize** (sintetizon; tema, pika të përbashkëta, kontradikta). Çdo përgjigje citon [S1], [S2]… dhe rendit burimet e saj.
- **Private by design** — pa re kompjuterike, pa telemetri; origjinalet vetëm lexohen. 27 gjuhë: EN, RO, FR, IT, ES, PT, DE, HU, UK, TR, CRH, RU, SR, SK, BG, HR, EL, YI, CS, PL, HY, RUE, SQ, MK, RMY, EO, LA.
- **web-grab** — një shfletues i vogël në Rust (clean-room) me skeda, që e njeh bibliotekën tuaj: një distinktiv kur një faqe është ruajtur tashmë (dhe kur ka ndryshuar), dokumente të ngjashme ndërsa shfletoni, ruajtje me një klik, pyetje drejtuar Colibrì-t tuaj lokal për një faqe — ose për të gjitha skedat e hapura, me citime. Një komandë dhe një bookmarklet mbulojnë shfletuesit e tjerë. Gjithashtu: 🖍 theksime të ruajtura me faqen, 👁 faqe të vëzhguara me diff të asaj që ka ndryshuar (`cartacolibri webwatch`), një pamje HTML e çdo ruajtjeje, një histori e kërkueshme opsionale (`cartacolibri history on`), 🗂📝📊 përmbledhje ose nxjerrje nga disa skeda, dhe `?question` në shiritin e adresës për të pyetur gjithë bibliotekën tuaj.

## Veçori të fuqishme

- **Find** — një shirit përparimi i drejtpërdrejtë gjatë indeksimit; “a donit të thoni…?” për gabime shkrimi, me çipa sugjerimesh kur asgjë nuk përputhet; dublikatat të listuara dhe një arsye e qartë për çdo skedar të anashkaluar. Shkruani filtra drejtpërdrejt në kuti (`ext:pdf`, `path:`, `size:>1mb`, data `after:`/`before:`, shprehje të rregullta `re:`), shënoni **Smart search** për të shtuar fjalë të ngjashme, dhe shihni sa gjetje ka çdo lloj skedari.
- **Organize** — etiketa, një yll dhe një shënim privat për çdo dokument; ato mbijetojnë riindeksimin. Shihni dokumente të ngjashme, çfarë keni hapur së fundi dhe më shpesh, dhe ruani kërkime si koleksione inteligjente.
- **14 tasks** — compare, timeline, glossary, outline, actions, FAQ, flashcards, quiz, translate, explain, contradictions, plus summarize, extract dhe synthesize. Shënoni **verify citations** për të shënuar fjalitë që burimet nuk i mbështesin, dhe zgjidhni gjuhën e përgjigjes.
- **Chat** — bëni pyetje vijuese në gjithë bibliotekën tuaj ose në një grup. Përgjigjet citojnë burimet e tyre, ose thonë ndershmërisht “not found in your documents” në vend që të hamendësojnë. Çdo përgjigje tregon një vlerësim **Grounding** dhe shënon fjalitë ose numrat që burimet nuk i mbështesin. Shënoni “Each question on its own” për pa kujtesë, ose kufizoni dokumentet në një interval kohor.
- **Share and safeguard** — eksportoni një grup, etiketë ose kërkim si Markdown, CSV, JSON ose zip, me citime; një pamje Stats me grafikë dhe një vijë kohore; një Backup me një skedar të vetëm me checksum-e; Check/Repair për indeksin.
- **Bring things in** — importoni faqeshënuesit e shfletuesit, një dosje Obsidian, Zotero/BibTeX, CSV të Pocket/Raindrop ose eksporte të Evernote, dhe ndiqni burime RSS/Atom (OPML hyrje dhe dalje): ato bëhen shënime të kërkueshme. Indeksohen edhe postë elektronike, kalendarë, titra dhe fletore.
- **Insight** — “Conflicts” (e njëjta fjali, numër ose datë ndryshe), “Topic map” (flluska), “What's new” që nga një datë, “Compare 2” dokumente, “Names & numbers” (email-e, lidhje, shuma, data, telefona), “Dossier” për një emër, dhe “Fact-check my text” ndaj bibliotekës tuaj.
- **Automate and connect** — `digest` ekzekuton sërish një kërkim të ruajtur dhe raporton vetëm çfarë është e re (përsërit, shton në një skedar, përmbledh ose ruan një skedar emaili); `mcp` u lejon aplikacioneve të tjera të IA-së të kërkojnë, lexojnë, pyesin, verifikojnë fakte dhe të gjejnë dosje në bibliotekën tuaj, vetëm për lexim.
- **Copies and dates** — “Duplicates” (dokumente që janë kopje ose gati kopje, me sa të ngjashme janë) dhe “Chronology” (çdo fjali me datë, në rend kohor).

## E re në 0.2.0-alpha.13

- **Shkrimi me dorë: faqet e shtrembëra, të përmbysura dhe me vija lexohen më mirë** — Një faqe e fotografuar të pjerrët drejtohet fillimisht, vijat e fletores hiqen, dhe tavolina e margjinat e zbrazëta priten, që shkrimi të mbushë figurën. Nëse shiriti i parë nuk lexohet si gjuhë, faqja provohet e rrotulluar një çerek, gjysmë dhe tre çerekë rrotullimi dhe ruhet pozicioni më i mirë: një foto e bërë anash ose një skanim i vendosur përmbys nuk kthehet më si pa kuptim. Faqet e gjata priten midis rreshtave të tekstit, kurrë përmes njërit, dhe leximet e çdo shiriti krahasohen më vete, kështu që një faqe e gjatë kontrollohet rresht pas rreshti. Emrat nga `handwriting-words.txt` kthehen te drejtshkrimi juaj kur leximi i ka shkruar pa diakritikë ose me një shkronjë të gabuar, ș dhe ț rumune dalin gjithmonë me presje (kurrë me cedilë), llafazania e modelit, përsëritja e pafund dhe shenjat e padukshme hiqen, dhe prompti tani e njeh shkrimin dhe drejtshkrimin e vjetër të gjuhës (Kurrent për gjermanishten, rumanishtja e vjetër). Për leximin më të kujdesshëm caktoni `COLI_HANDWRITING_QUALITY=max`: një lexim i tretë me kontrast të lartë, secili nga të tre i kërkuar në mënyrë të ndryshme (shkronjë pas shkronje, fillimisht shifrat dhe datat), dhe një votim.

## E re në 0.2.0-alpha.3 deri në alpha.12

- **Filtra drejtpërdrejt në kutinë e kërkimit** — Shkruani `ext:pdf`, `path:contracts`, `size:>1mb`, `after:2025-01`, `before:2025-06-30` ose `re:INV-\d+` (një shprehje e rregullt) pranë fjalëve tuaja dhe rezultatet ngushtohen. Ata funksionojnë në faqen e internetit, në linjën e komandës dhe përmes API-t.
- **Smart search** — Shënoni “Smart search” dhe IA juaj lokale shton disa sinonime dhe fjalë të lidhura (si një OR i thjeshtë, kështu që përputhjet e sakta renditen prapë të parat). Fjalët shtesë shfaqen nën kuti. Pa motor në punë, merrni thjesht kërkimin e zakonshëm.
- **Chat me një pyetje të vetme** — Shënoni “Each question on its own” dhe chat-i harron pyetjet e mëparshme: çdo përgjigje vjen vetëm nga dokumentet tuaja, me burimet e saj.
- **Një server MCP për aplikacionet e tjera të IA-së** — `cartacolibri mcp` u lejon aplikacioneve të tjera të IA-së të kërkojnë në bibliotekën tuaj, të lexojnë një dokument dhe të bëjnë pyetje rreth tij përmes Model Context Protocol. Është vetëm për lexim, ekzekutohet në kompjuterin tuaj dhe arrin vetëm dokumente që kërkimi i ka kthyer.
- **Një digest i asaj që është e re** — `cartacolibri digest NAME` ekzekuton sërish një kërkim të ruajtur dhe raporton vetëm dokumentet që janë shfaqur që nga hera e fundit. Shtoni `--every 60` për ta përsëritur çdo orë, `--out report.md` për të shtuar në një skedar dhe `--summarize` për një përmbledhje të shkurtër nga IA juaj lokale.
- **Dijeni sa mund t’i besoni një përgjigjeje** — Çdo përgjigje e chat-it tani tregon një vlerësim “Grounding”: sa nga çdo fjali gjendet realisht në burimet që citon, me fjali për t’u rikontrolluar dhe numra që nuk shfaqen në asnjë burim.
- **Krahasoni dy dokumente dhe shihni çdo emër e numër** — Shënoni dy dokumente dhe shtypni “Compare 2” për të parë, fjali pas fjalie, çfarë ndryshon midis dy versioneve. “Names & numbers” rendit çdo email, lidhje, shumë parash, datë dhe numër telefoni në bibliotekën tuaj, dhe ku shfaqet. Në linjën e komandës: `compare` dhe `entities`.
- **Zbuloni kontradikta, shihni hartën e temave, ndiqni çfarë ka ndryshuar** — “Conflicts” rendit fjali në dokumente të ndryshme që përputhen përveç një numri ose një date (500 kundrejt 550). “Topic map” i grupon dokumentet tuaja sipas asaj për çka flasin. “What's new” rendit çfarë ka ndryshuar që nga një datë. Në linjën e komandës: `conflicts`, `topics`, `changes --since`.
- **Verifikoni faktet e tekstit tuaj ndaj bibliotekës tuaj** — Ngjitni një skicë te “Fact-check my text” dhe çdo fjali shënohet si e mbështetur, pjesërisht e mbështetur, numra të ndryshëm ose e pagjetur, me dëshmitë më të mira nga dokumentet tuaja. “Dossier” mbledh gjithçka që biblioteka juaj thotë për një emër ose term, me datat dhe shumat e tij. Aplikacionet e tjera të IA-së i marrin të dyja përmes serverit MCP.
- **Pyesni për një interval kohor, dhe merrni digest-e si skedar emaili** — Në chat zgjidhni “Documents from … to …” dhe përgjigjja vjen vetëm nga dokumente të ndryshuara në atë periudhë (CLI: `chat --since --until`). Harta e temave tani është një pamje me flluska mbi të cilat mund të klikoni. `digest --mail-to you@example.org` ruan gjithashtu çdo raport si skedar emaili në dosjen outbox; shtoni `--sendmail` për t’ia dorëzuar programit të postës të kompjuterit tuaj. Asgjë tjetër nuk del nga kompjuteri juaj.
- **Lidhni shërbimet e chat-it që njihni, dhe krahasojini** — `cartacolibri providers` rendit Ollama, LM Studio, Mistral, OpenAI, Gemini, Cohere, NVIDIA, Claude dhe Meta; `--provider NAME:MODEL` përdor një në chat dhe detyra, dhe `versus` u bën disa të njëjtën pyetje mbi të njëjtat pasazhe. Shërbimet në re kërkojnë `--allow-cloud` dhe një çelës, sepse pasazhet tuaja u dërgohen atyre.
- **Historiku i chat-it dhe një buton për shfletuesin web-grab** — Nën chat tani ka një listë të bisedave tuaja të kaluara: kërkoni në to, hapni një për ta lexuar dhe vazhdoni aty ku e lini, fshini një ose të gjitha. Ruhen vetëm në shfletuesin tuaj. Te “Bring things in” një buton i ri hap shfletuesin web-grab në të njëjtën bibliotekë. Mund ta ruani gjithashtu gjithë historikun si një skedar dhe ta importoni përsëri; është i njëjti format i hapur që përdor Colibri Companion ([docs/CHAT-HISTORY.md](../CHAT-HISTORY.md)).
- **OCR me LegatorOCR, “Delete selected”, arsye të lexueshme për anashkalimin** — Skanimet dhe fotot tani mund të lexohen përmes LegatorOCR, i njëjti program që përdor Colibri Companion (tesseract funksionon ende). Një buton i ri “Delete selected”, `cartacolibri forget` dhe një ✕ pranë skedarëve të anashkaluar i heqin përgjithmonë nga biblioteka, pa prekur skedarët. Arsyet pse një skedar u anashkalua tani shfaqen në gjuhën tuaj, dhe kufiri prej 80 MB të madhësisë mund të ngrihet me CARTACOLIBRI_MAX_FILE_MB.
- **Gjetja e kopjeve dhe leximi i bibliotekës si vijë kohore** — “Duplicates” rendit dokumente që janë kopje ose gati kopje të njëra-tjetrës, me sa të ngjashme janë. “Chronology” vendos çdo fjali me datë të bibliotekës tuaj në rend kohor, me dokumentin nga vjen. Në linjën e komandës: `dupes`, `chronology`.
- **Kërkim sipas kuptimit, matni kërkimin tuaj, më shumë formate** — `embed` përgatit kërkimin sipas kuptimit me modelin e embedding-ut të motorit tuaj lokal; `search --mode hybrid` pastaj gjen tekste që përdorin fjalë të tjera nga pyetja juaj, dhe `eval` mat sa mirë çdo mënyrë gjen çfarë prisni. Formate të reja: tar dhe tar.gz, fletë dhe prezantime OpenDocument, skedarë Office me makro, dhe doc, xls e ppt të vjetër përmes antiword, catdoc ose LibreOffice. Mjetet për gjithë bibliotekën (emra e numra, kopje, konflikte, tema) u ulën nga minuta në nën një sekondë për 20 000 dokumente, dhe filtrat tani shohin gjithë bibliotekën.
- **Butona që thonë të vërtetën, dhe pa ndërprerje pas 10 minutash** — “Open the web-grab browser” tani kontrollon që shfletuesi u hap realisht dhe, nëse jo, shfaq arsyen që dha. Një buton i ri “Open LegatorOCR” pranë opsioneve të OCR-së hap dritaren e LegatorOCR. Një detyrë ose chat i gjatë (një model i madh mbi një grup të madh mund të zgjasë shumë minuta) nuk ndalohet më nga faqja pas 10 minutash me “The operation was aborted”: vlen vetëm kufiri i vetë motorit, dhe një kohëmatës tregon sa kohë ka që po ekzekutohet.
- **LegatorOCR e gjen vetë rrugën dhe lexon skanime të gjera të plota** — CartaColibri tani kërkon LegatorOCR pranë vetes, në një dosje `App` dhe në dosjet e një shkarkimi të shpaketuar, dhe e vëren një kopje që shtoni pa rinisur. Skanimet e gjera JPG nuk priten më në dysh, kështu që nuk humbasin rreshta, dhe PDF-të e skanuara lexohen me OCR edhe kur poppler është i instaluar. “Open LegatorOCR” krijon gjithashtu një dosje `from-legatorocr` që i përket bibliotekës tuaj: ruani aty një PDF ose tekst dhe ai bashkohet me bibliotekën në indeksimin e radhës.
- **Ruani nga LegatorOCR drejtpërdrejt në bibliotekën tuaj** — Kur LegatorOCR hapet nga CartaColibri, menyja e tij File tani ofron “Save PDF to the CartaColibri library”. PDF-ja shkon në dosjen `from-legatorocr` të bibliotekës tuaj pa dialog skedari (një emër ekzistues merr -2, -3, … që asgjë të mos zëvendësohet) dhe indeksohet me të tjerat. Kjo kërkon një ndërtim të LegatorOCR që përmban zërin e ri të menysë; të vjetrit funksionojnë ende, thjesht e ruani vetë në atë dosje.
- **Rendisni bibliotekën dhe rezultatet sipas çdo kolone** — Klikoni mbi titullin e një kolone në listën e bibliotekës ose në rezultatet e kërkimit për të rendisur: emri A–Z, lloji, madhësia (më e madhja së pari) ose vendndodhja. Një klik i dytë e kthen radhën, një i treti rikthen radhën origjinale (për rezultatet: sipas rëndësisë). Shigjeta në titull tregon drejtimin, titujt funksionojnë me tastierën (Tab, pastaj Enter ose Space) dhe lexuesit e ekranit e shpallin radhën.
- **Ç’ruan LegatorOCR bashkohet vetë me bibliotekën, dhe mund t’i riemërtoni dokumentet** — Skedarët e ruajtur nga LegatorOCR në dosjen `from-legatorocr` të bibliotekës tani merren automatikisht: brenda pak sekondash nga përfundimi i skedarit, indeksohet dhe shfaqet në listë, dhe një mesazh tregon sa kanë arritur. Nuk ka nevojë të shtypni “Update index”. Një buton i ri Rename pranë Delete selected riemërton vetë skedarin në dosjen e tij (shtesa ruhet, një emër i zënë refuzohet) dhe hyrja në bibliotekë dhe çdo grup që e liston e ndjekin, kështu që asgjë nuk indeksohet përsëri.
- **Lexoni letra të shkruara me dorë dhe mbani vetëm ngjarjet** — Aktivizoni “Read handwriting” (në panelin anësor, ose `--handwriting`, ose `CARTACOLIBRI_HANDWRITING=1`) dhe fotot ose skanimet e letrave të shkruara me dorë u dërgohen motorit tuaj të IA-së, i cili shikon figurën dhe e shkruan tekstin; ai tekst indeksohet dhe kërkohet si çdo dokument. Nëse modeli nuk i sheh dot figurat, përdoret OCR-ja e zakonshme. Një detyrë e re, Letters: events only (`cartacolibri task letters`), shkruan pastaj një përmbledhje që mban vetëm çfarë ndodhi — kush, çfarë, kur, ku — dhe lë jashtë përshëndetjet, ndjenjat dhe opinionet; një fjalë që modeli nuk e lexoi mbetet [illegible] dhe nuk hamendësohet kurrë. Modeli është i pari që liston motori juaj, ose `COLI_VISION_MODEL`. Për të lexuar sa më mirë, figura fillimisht drejtohet dhe hijet e saj barazohen, faqet e gjata priten në shirita që mbivendosen, çdo faqe lexohet dy herë (e përmirësuar dhe e thjeshtë) dhe dy leximet krahasohen fjalë pas fjale; fjalët e dyshimta shënohen [?word], dhe emrat, numrat e datat nuk hamendësohen kurrë. Modeli më i mirë i shikimit që liston motori juaj zgjidhet vetë, një listë emrash e vendesh te `handwriting-words.txt` (një për rresht, në dosjen e të dhënave të CartaColibri) e ndihmon modelin t’i shkruajë drejt, `COLI_HANDWRITING_LANG` i tregon gjuhën, dhe çdo lexim ruhet kështu që një faqe nuk lexohet kurrë dy herë. Funksionojnë edhe figurat TIFF dhe BMP, dhe `COLI_HANDWRITING_QUALITY=fast` këmben kujdesin me shpejtësinë. Figurat shkojnë vetëm te një motor në këtë kompjuter ose në rrjetin tuaj lokal (kudo tjetër kërkon `COLI_ALLOW_CLOUD=1`), një faqe e zbrazët nuk i dërgohet kurrë modelit, dhe një faqe që dështon në mes vazhdon aty ku u ndal.

## E re në 0.2.0-alpha.2

- **Adresa e motorit thjesht funksionon** — `http://127.0.0.1:8000` dhe `http://127.0.0.1:8000/v1` janë të dyja në rregull. CartaColibri e lexon listën e modeleve nga `/v1/models`, e zgjedh vetë modelin e ngarkuar dhe nuk ka më nevojë për faqe `/health`. Kjo rregullon mesazhin “AI engine not running (404)”.
- **E gjen vetë IA-në tuaj** — CartaColibri kërkon një motor në punë në këtë kompjuter: cilësimet e vetë Colibri Companion, një skedar zbulimi, pastaj portat e zakonshme lokale (8000, 8080, 11434, 1234, 8001, 5000). Sondohen vetëm adresa loopback. Hapni ⚙ për të parë çfarë u gjet, ose shtypni “Start Colibri Companion”.
- **Gjendje dhe shpejtësi drejtpërdrejt** — Koka tregon modelin në punë dhe nëse u gjet automatikisht, e rifreskuar çdo disa sekonda. Nën çdo përgjigje shihni tokenët e përdorur dhe shpejtësinë; nën 3 tokenë/s merrni një sugjerim të zgjidhni një model më të vogël. Kërkesat shkojnë te motori një nga një.
- **Faqe web nga dialogu i importit** — Te “Bring things in” burimet e lajmeve i lanë vendin web-grab: ngjitni një adresë dhe ruani faqen si një skedar i vetëm HTML ose MHTML i vetëmjaftueshëm në bibliotekën tuaj. Burimet janë ende aty, të palosura.
- **Tre butona në shfletuesin web-grab** — “Save to folder” ruan kopjen e tekstit në bibliotekën tuaj, “Grab website HTML” ruan faqen (Shift+klik për MHTML), “PDF” e printon si PDF. PDF është i heshtur në Linux; në Windows dhe macOS hapet dialogu i printimit dhe zgjidhni “Save as PDF”.
- **Faqet e ruajtura janë të kërkueshme** — Skedarët `.mhtml` dhe `.html` indeksohen me kodimin e duhur të shkronjave, kështu që një faqe e ruajtur gjendet si çdo dokument. Pjesët e një faqeje që jetojnë në adresa private nuk merren e nuk lidhen kurrë.

## Nisje e shpejtë

Ndërtojeni (ose merrni zip-in portativ) dhe nisni faqen lokale. Për detyrat e IA-së ekzekutoni edhe motorin Colibrì me një model që përshtatet në RAM-in tuaj (shihni dokumentimin e tij):

```bash
git clone https://github.com/chiuta/CartaColibri
cd CartaColibri
cargo build --release                       # Rust 1.90+, or use the portable zip
./target/release/cartacolibri serve         # then open http://127.0.0.1:8765/
coli web --model ~/colibri-models/<model>   # Colibrì engine, only for the AI tasks
```

Ose përdorni linjën e komandës, pa nevojë për model që ta provoni (`--mock` është një alternativë pa lidhje):

```bash
cartacolibri add ~/Documents
cartacolibri search "contract*" --ext pdf,docx
cartacolibri group set Contracts ~/Documents/contracts
cartacolibri synthesize "payment terms" --group Contracts --save --mock
cartacolibri grab https://example.org/article      # web-grab (command line)
cartacolibri-browser https://example.org           # web-grab (browser)
```

## Më shumë komanda

| Komanda | Çfarë bën |
|---|---|
| `start [--folder F] [--port N] [--no-open] [--no-serve]` | Nisje e udhëzuar: zgjidhni një dosje, indeksojeni, hapni faqen e internetit. |
| `doctor` | Kontrollon motorin, OCR-në, mjetet PDF, diskun dhe portën, dhe printon rregullimin e saktë për çdo problem. |
| `add FOLDER`, `remove FOLDER`, `folders`, `index [FOLDER]`, `problems` | Regjistroni ose harroni një dosje (skedarët nuk preken kurrë), listoni dosjet, riindeksoni, dhe listoni skedarët që nuk u lexuan dot. |
| `watch [--interval S]` | E mban indeksin të përditësuar: skanon sërish dosjet çdo S sekonda. |
| `search QUERY [--ext pdf,txt] [--min-kb N] [--max-kb N] [--path P] [--group G] [--mode bm25\|semantic\|hybrid] [--json]` | Kërkon në bibliotekë. Fjalë, "fraza", prefiks*, AND/OR/NOT, dhe filtra drejtpërdrejt në kërkesë: `ext:pdf` `path:contracts` `size:>1mb` `after:2025-01` `before:2025-06-30` `re:INV-\d+`. |
| `list [--group G] [--json]`, `group set/list/show/rm/from-search` | Liston dokumentet; grupet janë bashkësi dokumentesh me emër që mund t’i kërkoni ose t’i pyesni. |
| `summarize`, `extract`, `synthesize` (same options as `task`, with `--fields`) | Shkurtore për tri detyrat kryesore: përmblidh çdo dokument, nxirr fusha, ose kombino disa në një përgjigje. |
| `grab URL`, `bookmarklet` | Ruan një faqe web në bibliotekë (HTML, MHTML ose PDF); bookmarklet-i e bën nga çdo shfletues. |
| `serve [--port N] [--url ENGINE]` | Nis faqen e internetit në këtë kompjuter (http://127.0.0.1:PORT). |
| `completions bash\|zsh\|fish\|powershell`, `import-json FILE` | Printon një skript plotësimi me Tab për guaskën tuaj; riimporton etiketat, yjet, shënimet dhe grupet e eksportuara si JSON. |
| `task NAME [request] --group G \| --tag T \| --query Q [--mock] [--verify] [--lang xx] [--save md\|html\|txt]` | 14 detyrat (compare, timeline, glossary, outline, actions, faq, flashcards, quiz, translate, explain, contradictions, summarize, extract, synthesize); `--verify` shënon fjalitë që `[S#]` i tyre nuk mbështetet nga teksti |
| `chat [--group G] [--since DATE] [--until DATE] [--lang xx] [--fallback]` | pyetje me shumë radhë mbi bibliotekën tuaj; përgjigjet citohen, ose thonë “not found in your documents” |
| `tag add/rm/list/show`, `star [--off]`, `note` | organizimi juaj, i ruajtur përmes riindeksimit |
| `saved add/list/run/rm` | kërkime të ruajtura / koleksione inteligjente |
| `recent`, `related PATH` | çfarë keni hapur së fundi; dokumente të ngjashme |
| `export [--saved NAME] --format md\|csv\|json\|zip` | ndani një grup, etiketë ose kërkim të ruajtur me citime |
| `backup OUT [--index]`, `backup-check ZIP`, `restore ZIP` | kopje rezervë me një skedar me checksum-e; kontrollojeni; rikthejeni |
| `verify [--repair]` | kontrolloni indeksin; me `--repair`, rindërtojeni nga skedarët tuaj |
| `stats`, `timeline` | numra për bibliotekën tuaj; dokumente sipas muajit |
| `import PATH` | faqeshënues `.html`, dosje Obsidian, `.bib`, `.csv` të Pocket/Raindrop, `.enex` të Evernote |
| `feeds add/list/rm/poll`, `feeds opml-import/opml-export` | abonime RSS/Atom të ruajtura si shënime |
| `webwatch`, `history` | faqe web të vëzhguara me diff; histori shfletimi opsionale |
| `forget PATH… \| --list \| --undo PATH…` | I heq skedarët përgjithmonë nga biblioteka (njësoj si “Delete selected” në faqen e internetit): vetë skedarët nuk preken kurrë dhe një riindeksim nuk i kthen. `--list` i shfaq, `--undo` i lejon sërish brenda. |
| `providers [--json]` | Liston shërbimet e chat-it që mund të lidhni (Ollama, LM Studio, Mistral, OpenAI, Gemini, Cohere, NVIDIA, Claude, Meta) dhe cilat janë gati. Përdorni një me `--provider NAME[:MODEL]` te `chat`, `task`, `summarize`…; ato në re kërkojnë gjithashtu `--allow-cloud` dhe një çelës, sepse pasazhet tuaja u dërgohen atyre. |
| `versus "QUESTION" [--providers mock,colibri,ollama:llama3.2,mistral:MODEL…] [--group G] [--lang xx] [--allow-cloud] [--json]` | U bën disa modeleve të njëjtën pyetje mbi të njëjtat pasazhe dhe i krahason: koha, gjatësia, citimet dhe sa citime duken të pambështetura, pastaj çdo përgjigje. |
| `digest NAME [--every MIN] [--out FILE.md] [--summarize] [--all] [--mail-to ADDR [--sendmail]]` | Ekzekuton sërish një kërkim të ruajtur dhe raporton vetëm dokumentet që janë të reja që nga hera e fundit; përsërit, shton në një skedar, përmbledh me IA-në tuaj lokale, ose ruan një skedar emaili në dosjen outbox. |
| `entities [--kind email\|url\|money\|date\|phone] [--group G] [--json]` | Çdo email, lidhje, shumë parash, datë dhe numër telefoni që përmendin dokumentet tuaja, me dokumentet ku shfaqen. |
| `compare A B [--json]` | Krahason dy dokumente fjali pas fjalie: sa të ngjashme janë dhe çfarë ka vetëm te njëri prej tyre (A dhe B janë shtigje ose mbarimet e tyre). |
| `conflicts [--group G] [--json]` | Çifte fjalish në dokumente të ndryshme që përputhen përveç një numri ose një date (500 kundrejt 550): kandidatë për t’u kontrolluar, jo vendime. |
| `dupes [--group G] [--min 0.6] [--json]` | Gjen dokumente që janë kopje ose gati kopje të njëra-tjetrës (eksporte, skica, i njëjti skedar i ruajtur dy herë), me sa të ngjashme janë dhe sa nga më i vogli ndodhet brenda tjetrit. |
| `chronology [--group G] [--limit N] [--json]` | Çdo fjali me datë e bibliotekës në rend kohor, me dokumentin nga vjen (data si 2025-03-12, 12.03.2025 ose 12/03/2025, dita së pari; ose me emër muaji në cilëndo nga 8 gjuhët: 12 March 2025, 12 martie 2025). Numri mujor i dokumenteve është `timeline`. |
| `embed [--embed-model M] [--batch 32] [--limit N] [--reset] [--mock] [--json]` | Përgatit kërkimin sipas kuptimit: modeli i embedding-ut i motorit tuaj lokal e kthen çdo pasazh në një vektor të ruajtur në indeksin e vetë bibliotekës. Inkremental (vetëm pasazhet e reja ose të ndryshuara), i rinisshëm (`--limit`), dhe asgjë nuk del nga makina juaj. Pastaj `search --mode semantic` ose `--mode hybrid` (fjalë dhe kuptim të bashkuara) gjen tekste që përdorin fjalë të tjera nga pyetja juaj. |
| `eval FILE [--modes bm25,semantic,hybrid] [--json]` | Mat sa mirë kërkimi gjen çfarë prisni. FILE ka një pyetje për rresht me skedarët e pritur (`question<TAB>file1,file2`) ose është JSON (`[{"q": "...", "expect": ["lease.txt"]}]`). Printon hit@1, hit@5, hit@10 dhe MRR për çdo mënyrë, dhe pyetjet që nuk u gjetën. |
| `topics [--json]` | Grupon dokumentet sipas asaj për çka flasin (fjalët e tyre më karakteristike). |
| `dossier TERM [--json]` | Gjithçka që biblioteka thotë për një emër ose term: pasazhe për dokument, plus datat dhe shumat e gjetura në to. |
| `changes --since DATE [--json]` | Dokumentet e ndryshuara që nga një datë (YYYY, YYYY-MM ose YYYY-MM-DD), më të rejat së pari. |
| `factcheck FILE\|- [--json]` | Kontrollon një tekst të juaj ndaj bibliotekës: çdo fjali shënohet si e mbështetur, e pjesshme, numra të ndryshëm ose e pagjetur, me dëshmitë më të mira. |
| `mcp [--url ENGINE] [--mock]` | Server MCP mbi stdio që aplikacionet e tjera të IA-së të kërkojnë, lexojnë, pyesin, verifikojnë fakte dhe gjejnë dosje në bibliotekën tuaj (vetëm për lexim). |

## Si bashkohen pjesët

Shtresa 0 — dosjet tuaja (vetëm për lexim) → RAG-fetch — indeks, kërkim, grupe → RAG-CARTA — detyra IA përmes motorit Colibrì.

## Pyetje të shpeshta

**Çfarë do të thotë “lokal”?**  
Çdo gjë ekzekutohet në kompjuterin tuaj: faqja, indeksi i kërkimit dhe modeli i IA-së. Funksionon edhe me kabllon e rrjetit të shkëputur. Përjashtimi i vetëm është web-grab, që merr faqet web që i kërkoni.

**A dërgohen të dhënat e mia diku?**  
Jo. Nuk ka re kompjuterike, llogari, telemetri apo analitikë. I vetmi trafik që del nga makina juaj janë faqet web që i kërkoni shprehimisht web-grab t’i marrë. Detajet janë te “Privacy and safety”.

**Colibrì nuk është në punë. A mund ta përdor prapë?**  
Po. Library dhe kërkimi nuk kanë kurrë nevojë për model. Për summarize, extract dhe synthesize, shënoni **Offline mode (no model)** (`--mock` në linjën e komandës): merrni një përgjigje të thjeshtë të ndërtuar nga skedarët tuaj, me citime, por pa formulim të vërtetë IA. Për përgjigje të vërteta, nisni motorin Colibrì.

**Çfarë është Colibrì dhe a më nevojitet?**  
[Colibrì](https://github.com/JustVugg/colibri) është një motor lokal i veçantë që ekzekuton modelin gjuhësor. Ju nevojitet vetëm për përgjigjet e IA-së. Zgjidhni një model skedari i të cilit është më i vogël se RAM-i juaj i lirë dhe filloni me një të vogël. Shihni dokumentimin e vetë Colibrì-t.

**Cilët skedarë mund t’i lexojë?**  
Tekste e shënime (txt, md, rst, log, csv, json, yaml, html, rtf), PDF, skedarë Word, OpenDocument, PowerPoint dhe Excel (docx, odt, pptx, xlsx), epub, dhe, me OCR të aktivizuar, imazhe dhe PDF të skanuara. Gjithashtu postë elektronike (eml, mbox), kalendarë dhe kontakte (ics, vcf), arkiva zip, tar dhe tar.gz, fletë dhe prezantime OpenDocument (ods, odp), dhe skedarët e vjetër doc, xls e ppt kur është i instaluar antiword, catdoc ose LibreOffice.

**Po skanimet dhe fotot e dokumenteve?**  
Aktivizoni OCR-në (`--ocr`, ose `CARTACOLIBRI_OCR=1`). Kërkon `tesseract` të instaluar në kompjuterin tuaj, plus `pdftoppm` për PDF të skanuara. Faqja ju tregon kur mungon tesseract.

**Si e përditësoj?**  
Versioni portativ: shkarkoni zip-in më të ri dhe shpaketojeni. Nga burimi: `git pull`, pastaj `cargo build --release`. Të dhënat tuaja në `~/.cartacolibri` mbeten aty ku janë, dhe indeksi rifreskohet vetë, vetëm për çfarë ka ndryshuar.

**Si i heq të gjitha?**  
Fshini dosjen e programit, pastaj fshini dosjen e gjendjes `~/.cartacolibri` (ose kudo që drejton `CARTACOLIBRI_HOME`). Kaq: dokumentet tuaja nuk u prekën kurrë.

**Ka ndonjë gjë të veçantë në Windows ose macOS?**  
Zip-i portativ ekziston për të dyja, por Linux është sistemi më i testuar. Shfletuesi web-grab kompilohet në CI për Windows dhe macOS dhe nuk është ekzekutuar kurrë me dorë atje. Windows kërkon runtime-in WebView2 për të. Nëse sistemi juaj ju kërkon të konfirmoni hapjen e një programi të shkarkuar, konfirmoni vetëm nëse e keni marrë nga faqja e projektit.

**Pse “alpha”?**  
Sepse është i ri: thelbi funksionon dhe është testuar, por jo në çdo sistem, dhe kontrollet automatike në GitHub nuk janë verifikuar ende. Prisni skaje të ashpra dhe na i thoni.

**A mund të kërkojë sipas kuptimit, jo vetëm sipas fjalëve?**  
Po, opsionalisht. Ekzekutoni një herë `cartacolibri embed`: modeli i embedding-ut i motorit tuaj lokal e kthen çdo pasazh në numra, të ruajtur në skedarin tuaj të indeksit (më vonë ribëhen vetëm pasazhet e reja ose të ndryshuara). Pastaj `search --mode hybrid` (ose `semantic`) gjen një tekst edhe kur përdor fjalë të tjera nga pyetja juaj. Kërkon një model embedding-u në motor (për Ollama: `ollama pull nomic-embed-text`). Pa të, kërkimi me fjalë funksionon saktësisht si më parë. `cartacolibri eval` mat sa mirë çdo mënyrë gjen çfarë prisni.

**Çfarë nuk mund të bëjë?**  
Nuk ka agjentë që veprojnë vetë, kërkim në internet, llogari përdoruesish, aplikacion për telefon dhe sinkronizim midis kompjuterave. Kërkimi me fjalë është i saktë, por mjetet e analizës (konflikte, dublikata, kronologji, emra e numra) përdorin rregulla fjalësh dhe numrash, jo kuptim: ato tregojnë gjëra për t’u kontrolluar, nuk janë vendime. Përgjigjet janë aq të mira sa modeli që ekzekutoni lokalisht. 8 përkthimet nuk u kontrolluan nga folës amtarë, dhe projekti është alpha. Posta në .msg dhe .pst nuk lexohet (eksportojeni në .eml ose .mbox), dhe audio e video nuk transkriptohen.

**Si mbijetojnë etiketat, yjet dhe shënimet riindeksimin?**  
Ato nuk ruhen në indeksin e kërkimit. Jetojnë në një skedar të vogël të vetin, `organize.json`, në dosjen tuaj `<home>`, të lidhur me shtegun e çdo dokumenti. Kështu **Update index**, një riindeksim i plotë dhe madje **Check/Repair** (që rindërton indeksin) i lënë të paprekura. Nëse riemërtoni ose zhvendosni një skedar, ai llogaritet si dokument i ri, kështu që etiketat mbeten me shtegun e vjetër.

**Si bëj kopje rezervë dhe si e rikthej?**  
Hapni **Stats** dhe shtypni **Download a backup** (shënoni kutinë për të përfshirë indeksin), ose ekzekutoni `cartacolibri backup my.zip`. Është një zip i vetëm me checksum-e, që përmban etiketat, shënimet, grupet, kërkimet e ruajtura dhe shënimet e importuara, kurrë dokumentet tuaja origjinale. `cartacolibri backup-check my.zip` e teston, dhe `cartacolibri restore my.zip` i kthen të gjitha. Mbajeni zip-in diku tjetër nga ky kompjuter.

**Si importoj faqeshënues, Obsidian ose Zotero?**  
Klikoni **Bring things in** te Library, ose ekzekutoni `cartacolibri import PATH`. Kupton një eksport faqeshënuesish të shfletuesit (`.html`), një dosje vault të Obsidian, një skedar Zotero/BibTeX `.bib`, skedarë `.csv` të Pocket ose Raindrop dhe eksporte `.enex` të Evernote. Çdo element bëhet një shënim i vogël në bibliotekën tuaj që mund ta kërkoni, etiketoni dhe citoni. Origjinalet tuaja vetëm lexohen.

**Si funksionojnë burimet (feeds)?**  
Te **Bring things in → News feeds**, ngjitni një adresë RSS ose Atom dhe shtypni **Subscribe**. Kur shtypni **Check now** (ose ekzekutoni `cartacolibri feeds poll`), elementet e rinj ruhen si shënime dhe indeksohen, kështu që mund të kërkoni e të pyesni për to. Asgjë nuk ekzekutohet vetë në prapavijë. Mund t’i sillni abonimet tuaja brenda e jashtë si OPML.

**Çfarë bën “verify citations”?**  
Pasi IA përgjigjet, CartaColibri rilexon çdo fjali. Nëse një fjali nuk ka citim `[S#]`, ose burimi i cituar nuk përmban realisht çfarë thotë fjalia, shënohet `[unsupported]`. Është një rrjetë e shpejtë sigurie, jo garanci: hapni prapë burimin për çdo gjë të rëndësishme.

**Pse u refuzua një faqe web?**  
web-grab merr vetëm faqe publike. Adresat në makinën tuaj ose në rrjetin privat (`localhost`, `192.168.x.x`, `10.x.x.x` e të ngjashme) refuzohen, kështu që një faqe web nuk mund ta mashtrojë kurrë ta lexojë shërbimet tuaja të brendshme. Nëse e doni vërtet, për shembull për intranetin tuaj, nisni CartaColibri me `CARTACOLIBRI_GRAB_LOCAL=1`.

## Kur diçka shkon keq

Fillimisht provoni `cartacolibri doctor`: kontrollon konfigurimin tuaj dhe ju tregon çfarë të rregulloni.

| Simptoma | Shkaku i mundshëm | Çfarë të bëni |
|---|---|---|
| `cartacolibri: command not found` | Dosja e programit nuk është në PATH tuaj. | Ekzekutojeni me shtegun e plotë, për shembull `./target/release/cartacolibri`, ose përdorni nisësin nga zip-i portativ. |
| Faqja nuk hapet te `http://127.0.0.1:8765/` | Faqja lokale nuk është në punë, ose porta është e zënë. | Ekzekutoni `cartacolibri start`. Nëse porta është e zënë, ekzekutoni `cartacolibri serve --port 8766` dhe hapni atë adresë. |
| Nuk e dini çfarë nuk shkon | Diçka në konfigurim mungon. | Ekzekutoni `cartacolibri doctor`: kontrollon konfigurimin dhe ju tregon çfarë të rregulloni. |
| Detyrat e IA-së thonë se nuk e arrijnë Colibrì-n | Motori Colibrì nuk është në punë, ose dëgjon në një adresë tjetër (parazgjedhja `http://127.0.0.1:8000`). | Nisni (`coli web --model ~/colibri-models/<model>`), ose jepni adresën e tij me `--url`. Ndërkohë shënoni **Offline mode (no model)**. |
| Skedarët e rinj nuk shfaqen në kërkim | Indeksi nuk i ka parë ende. | Klikoni **Update index**, ose ekzekutoni `cartacolibri index`. `cartacolibri watch` e mban të përditësuar automatikisht. |
| Disa skedarë listohen te “Files skipped” | Janë të prishur, të mbrojtur, të pambështetur ose skanime. | Ekzekutoni `cartacolibri problems` për të parë pse. Për skanime, aktivizoni OCR-në. |
| Skanimet dhe imazhet nuk japin tekst | OCR është e çaktivizuar, ose `tesseract` nuk është i instaluar. | Instaloni `tesseract` (dhe `pdftoppm` për PDF) dhe shtoni `--ocr`, ose caktoni `CARTACOLIBRI_OCR=1`. |
| Përgjigjja thotë NOT FOUND | Skedarët e zgjedhur nuk e përmbajnë. Kjo është me qëllim: nuk hamendëson kurrë. | Kontrolloni që është zgjedhur grupi i duhur, riformuloni pyetjen, ose shtoni skedarët që mungojnë në grup. |
| Shfletuesi web-grab nuk hapet | Mungon një komponent i sistemit. | Linux: instaloni `libwebkit2gtk-4.1`. Windows: instaloni runtime-in WebView2. Ndërkohë `cartacolibri grab URL` funksionon pa të. |
| Skripti juaj merr `403 missing X-Colibri-UI header` | Ky është një kontroll sigurie, jo një gabim. | Dërgoni header-in `X-Colibri-UI: 1` me çdo thirrje te `/carta/*`. |
| Indeksi duket i prishur: rezultate të çuditshme, skedarë që mungojnë, një gabim për bazën e të dhënave | Skedari i indeksit u dëmtua (për shembull nga një rrëzim ose disk i plotë), ose doli nga sinkronizimi me dosjet tuaja. | Hapni **Stats**, shtypni **Check the index** e pastaj **Repair the index**, ose ekzekutoni `cartacolibri verify --repair`. E rindërton indeksin nga skedarët tuaj; etiketat, shënimet dhe grupet ruhen. |
| Një skedar u anashkalua sepse ishte “too slow” | Leximi i tij zgjati më shumë se kufiri kohor (parazgjedhja 120 sekonda), zakonisht një PDF shumë i madh ose i dëmtuar ose një skanim shumë i madh. | Ngrijeni kufirin, për shembull `CARTACOLIBRI_EXTRACT_TIMEOUT=600`, pastaj **Update index**. Ose ndajeni / riekspotojeni skedarin. Arsyeja shfaqet te “Files skipped”. |
| “AI engine not running … (404)” | Adresa tregon diçka që nuk është motori, ose nuk është ngarkuar asnjë model. | Hapni ⚙, shtypni “Find the engine” dhe zgjidhni adresën që liston; funksionojnë si `…:8000` ashtu edhe `…:8000/v1`. Sigurohuni që një model është ngarkuar në Colibri Companion. |

## Fjalor në fjalë të thjeshta

- **Index** — Një katalog i fjalëve brenda skedarëve tuaj, i mbajtur që kërkimet të zgjasin sa një pulitje sysh në vend që të lexohet gjithçka sërish.
- **RAG** — “Retrieval-augmented generation”: fillimisht gjen pasazhet përkatëse në skedarët tuaj, pastaj lë IA-në të përgjigjet duke përdorur vetëm ato.
- **Citation [S1]** — Një shënues si [S1] ose [S2] në një përgjigje. Tregon skedarin burim nga vjen fjalia, që ta kontrolloni.
- **Group** — Një listë skedarësh me emër (një projekt, një temë) që mund ta kërkoni ose ta pyesni sa herë të doni.
- **Gateway** — Adresa e vogël e internetit (parazgjedhja `http://127.0.0.1:8000`) përmes së cilës CartaColibri flet me motorin Colibrì.
- **Snapshot** — Një kopje HTML e ruajtur e një faqeje web, e bërë çdo herë që e ruani me web-grab, që të mbani çfarë thoshte atë ditë.
- **Watch** — Dy gjëra: `cartacolibri watch` e mban indeksin tuaj të përditësuar, dhe `cartacolibri webwatch` merr sërish faqet që ndiqni dhe tregon çfarë ka ndryshuar.

## Privatësia dhe siguria

- **Ku ruhen gjërat.** Çdo gjë që shkruan CartaColibri jeton në një dosje, `<home>`: parazgjedhja `~/.cartacolibri`, ose dosja te `CARTACOLIBRI_HOME`. Brenda: `index.sqlite` (indeksi i kërkimit), `groups.json`, `library/uploads/` (skedarët që ngarkoni), `outputs/` (rezultatet që zgjodhët t’i ruani), `snapshots/` dhe `web.json` (faqe web të ruajtura), `highlights.json`, `watch.json`, `settings.json` dhe `clip.token` (një sekret për bookmarklet-in: mos e ndani).
- **Origjinalet tuaja janë vetëm për lexim.** CartaColibri i lexon dokumentet tuaja dhe nuk i ndryshon, zhvendos ose fshin kurrë.
- **Faqja është vetëm lokale.** Serveri dëgjon vetëm në `127.0.0.1`, kështu që kompjuterët e tjerë në rrjetin tuaj nuk e arrijnë dot. Refuzon gjithashtu kërkesat adresa ose origjina e të cilave nuk është lokale.
- **Header-i `X-Colibri-UI`.** Çdo thirrje që bën faqja te serveri i vet mban këtë header. Një faqe web që vizitoni në një skedë tjetër nuk mund ta shtojë, kështu që nuk mund ta shtyjë shfletuesin tuaj të trokasë aplikacionin lokal pas shpine.
- **Asgjë nuk del nga `127.0.0.1` përveç faqeve që kërkoni t’i merrni.** Pa telemetri, pa analitikë, pa re kompjuterike. web-grab merr vetëm adresat që i jepni (dhe faqet që zgjodhët t’i vëzhgoni). Edhe faqja e prezantimit nuk ngarkon asgjë nga serverë të tjerë.
- **Historiku është i çaktivizuar si parazgjedhje.** Historiku i shfletuesit web-grab ekziston vetëm nëse e aktivizoni (`cartacolibri history on`), mbetet në diskun tuaj, dhe `cartacolibri history clear` e fshin.

## Gjendja e sinqertë

CartaColibri është softuer **alpha** (version 0.2.0-alpha): funksionon, por prisni skaje të ashpra dhe mbani kopje rezervë të çdo gjëje të rëndësishme. Linux është platforma më e testuar: shfletuesi web-grab testohet vetë atje në CI. Në **Windows dhe macOS** shfletuesi kompilohet në CI por **nuk është ekzekutuar kurrë me dorë**. Kontrollet automatike në GitHub (CI) kalojnë në Linux, Windows dhe macOS. Dokumentet tuaja janë të sigurta në çdo rast, sepse vetëm lexohen. Shkarkimet portative për Linux, Windows dhe macOS janë në faqen **Releases** të GitHub (të shënuara si pre-release).

## Siguria

Gjetët një cenueshmëri? Ju lutemi raportojeni privatisht, siç përshkruhet te [SECURITY.md](SECURITY.md); ju lutemi mos hapni fillimisht një issue publik. Si mbrohet vetë serveri (vetëm loopback, header-i `X-Colibri-UI`, pa adresa private në web-grab, origjinale vetëm për lexim) është shkruar te [docs/threat-model.md](docs/threat-model.md).

## Licenca dhe kredite

CartaColibri botohet nën **licencën MIT**. Është një implementim clean-room në Rust: flet me motorin [Colibrì](https://github.com/JustVugg/colibri) (JustVugg, Apache-2.0) vetëm përmes gateway-t të tij publik HTTP dhe nuk përmban asnjë kod të tij. Shtresa e indeksit dhe e kërkimit ndjek sjelljen e përshkruar në manualin publik të DocFetcher; nuk përdoret asnjë kod i DocFetcher. Shfletuesi web-grab është ndërtuar mbi webview-n e vetë sistemit operativ dhe nuk përmban kod të Falkon.

**Alexandru-Ionuț Chiuță** · **Alexandru Dumbrava** (bashkautor)

## Më shumë

[Dokumentimi i plotë](docs/cartacolibri.md) · [Motori Colibrì](https://github.com/JustVugg/colibri) · [Kontribut](CONTRIBUTING.md) · [📄 Tutorial PDF i ilustruar](docs/cartacolibri/CartaColibri-Tutorial.en.pdf)

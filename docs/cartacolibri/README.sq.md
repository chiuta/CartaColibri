<p align="center"><img src="../../assets/cartacolibri-logo.png" width="320" alt="CartaColibri — Local AI Library"></p>

<p align="center"><b>Dokumentet e tua, të kërkueshme dhe të shpjeguara — 100 % lokale.</b></p>

<p align="center"><a href="README.en.md">English</a> · <a href="README.ro.md">Română</a> · <a href="README.fr.md">Français</a> · <a href="README.it.md">Italiano</a> · <a href="README.es.md">Español</a> · <a href="README.pt.md">Português</a> · <a href="README.de.md">Deutsch</a> · <a href="README.hu.md">Magyar</a> · <a href="README.uk.md">Українська</a> · <a href="README.tr.md">Türkçe</a> · <a href="README.crh.md">Qırımtatarca</a> · <a href="README.ru.md">Русский</a> · <a href="README.sr.md">Српски</a> · <a href="README.sk.md">Slovenčina</a> · <a href="README.bg.md">Български</a> · <a href="README.hr.md">Hrvatski</a> · <a href="README.el.md">Ελληνικά</a> · <a href="README.yi.md">ייִדיש</a> · <a href="README.cs.md">Čeština</a> · <a href="README.pl.md">Polski</a> · <a href="README.hy.md">Հայերեն</a> · <a href="README.rue.md">Русиньскый</a> · <b>Shqip</b> · <a href="README.mk.md">Македонски</a> · <a href="README.rmy.md">Romani (Vlax)</a> · <a href="README.eo.md">Esperanto</a> · <a href="README.la.md">Latina</a></p>

CartaColibri është një bibliotekë AI lokale e ndërtuar mbi motorin Colibrì. Indekson dosjet që zgjedh, të lejon t’i kërkosh në çast, dhe pastaj i kërkon një modeli gjuhësor lokal të përmbledhë, nxjerrë të dhëna ose sintetizojë grupe skedarësh të tu — duke cituar gjithmonë skedarin burim. Asgjë nuk del nga kompjuteri yt, dhe origjinalet nuk ndryshohen kurrë.

## 5 minutat e tua të para

Nuk duhet përvojë. Tri hapa dhe do të kesh kërkuar e përmbledhur skedarët e tu.

1. **Nise.** Çarkivo zip-in portabël dhe nise nisësin, ose shkruaj `cartacolibri start` në një terminal. Shfletuesi të shfaq faqen lokale, `http://127.0.0.1:8765/`.
2. **Shto një dosje.** Në faqe hap **Biblioteka**, shkruaj rrugën e një dosjeje si `~/Documents` dhe kliko **Shto dosje**. Indeksimi i parë i një dosjeje të madhe mund të zgjasë disa minuta. Skedarët e tu vetëm lexohen, nuk ndryshohen kurrë.
3. **Kërko, pastaj pyet.** Hap **RAG-fetch**, kërko një fjalë, zgjidh disa skedarë dhe krijo një grup. Pastaj hap **RAG-CARTA**, zgjidh **Përmblidh** dhe kliko **Ekzekuto**. Nuk ke ende asnjë model AI të instaluar? Zgjidh **Mënyra offline (pa model)** dhe provo prapë.

Të pëlqen terminali? Të njëjtët tre hapa:

```bash
cartacolibri start                 # step 1 - leave this window open (use a second one for the rest)
cartacolibri add ~/Documents       # step 2
cartacolibri group set Demo ~/Documents
cartacolibri summarize "main points" --group Demo --mock   # step 3 - --mock = no AI model needed
```

## Çfarë bën

- **Biblioteka** — çdo dokument lokal me vendndodhjen e tij; shto ose hiq dosje, ngarko skedarë, shikoji, ruaj opsionalisht tekstin e OCR.
- **RAG-fetch** — indeks inkremental i tekstit të plotë në stilin e DocFetcher (fjalë, “fraza”, prefiks*, AND/OR/NOT, filtra sipas llojit, madhësisë, vendndodhjes) dhe **grupe** skedarësh të ripërdorshme.
- **RAG-CARTA** — tri detyra lokale mbi një grup: **përmblidh**, **nxirr** (tabelë ose JSON, “NOT FOUND” në vend të hamendësimeve), **sintetizo** (tema, pika të përbashkëta, kundërshti). Çdo përgjigje citon [S1], [S2]… dhe liston burimet e saj.
- **Private nga dizajni** — pa re, pa telemetri; origjinalet vetëm lexohen. 27 gjuhë: EN, RO, FR, IT, ES, PT, DE, HU, UK, TR, CRH, RU, SR, SK, BG, HR, EL, YI, CS, PL, HY, RUE, SQ, MK, RMY, EO, LA.
- **web-grab** — një shfletues i vogël në Rust (clean-room) me skeda që e njeh bibliotekën tënde: një distinktiv kur një faqe është ruajtur tashmë (dhe kur ka ndryshuar), dokumente të lidhura gjatë shfletimit, ruajtje me një klik, pyetje për një faqe te Colibrì-ja jote lokale — ose nëpër të gjitha skedat e hapura, me citime. Një komandë dhe një bookmarklet mbulojnë shfletuesit e tjerë. Gjithashtu: 🖍 theksime të ruajtura me faqen, 👁 faqe të vëzhguara me një diff të asaj që ndryshoi (`cartacolibri webwatch`), një pamje HTML e çdo ruajtjeje, një historik i kërkueshëm opsional (`cartacolibri history on`), 🗂📝📊 përmbledhje ose nxjerrje nëpër skeda, dhe `?question` në shiritin e adresës për t’i bërë pyetje gjithë bibliotekës.

## Veçori të fuqishme

- **Find** — a live progress bar while indexing; “did you mean…?” for typos, with suggestion chips when nothing matches; duplicates listed, and a plain reason for every skipped file. Shkruaj filtra direkt në kuti (`ext:pdf`, `path:`, `size:>1mb`, data `after:`/`before:`, shprehje të rregullta `re:`), zgjidh **Kërkim i zgjuar** për të shtuar fjalë të lidhura, dhe shih sa përputhje ka çdo lloj skedari.
- **Organizo** — etiketa, një yll dhe një shënim privat për çdo dokument; i mbijetojnë riindeksimit. Shih dokumente të lidhura, çfarë ke hapur së fundmi dhe më shpesh, dhe ruaj kërkime si koleksione të zgjuara.
- **14 detyra** — compare, timeline, glossary, outline, actions, FAQ, flashcards, quiz, translate, explain, contradictions, plus summarize, extract dhe synthesize. Zgjidh **verifiko citimet** për të shënuar fjalitë që burimet nuk i mbështesin, dhe zgjidh gjuhën e përgjigjes.
- **Chat** — ask follow-up questions across your whole library or one group. Answers cite their sources, or honestly say “not found in your documents” instead of guessing. Çdo përgjigje shfaq një rezultat **Bazueshmëria** dhe shënon fjalitë ose numrat që burimet nuk i mbështesin. Zgjidh “Çdo pyetje më vete” për pa kujtesë, ose kufizo dokumentet në një periudhë kohore.
- **Ndaj dhe mbroj** — eksporto një grup, etiketë ose kërkim si Markdown, CSV, JSON ose zip, me citime; një pamje Statistika me grafikë dhe vijë kohore; një Kopje rezervë me një skedar me shuma kontrolli; Kontrollo/Riparo për indeksin.
- **Sill gjëra** — importo faqeshënues të shfletuesit, një dosje Obsidian, Zotero/BibTeX, CSV Pocket/Raindrop ose eksporte Evernote, dhe ndiq burime RSS/Atom (OPML brenda e jashtë): bëhen shënime të kërkueshme. Indeksohen edhe emaili, kalendari, titrat dhe fletoret.
- **Vëzhgim** — “Konflikte” (e njëjta fjali, numër ose datë ndryshe), “Harta e temave” (flluska), “Çfarë ka të re” që nga një datë, “Krahaso 2” dokumente, “Emra dhe numra” (emaile, lidhje, shuma, data, telefona), “Dosje” për një emër, dhe “Verifiko tekstin tim” me bibliotekën tënde.
- **Automatizo dhe lidh** — `digest` ekzekuton përsëri një kërkim të ruajtur dhe raporton vetëm çfarë është e re (përsërit, shto në një skedar, përmblidh, ose ruaj një skedar emaili); `mcp` u lejon aplikacioneve të tjera AI të kërkojnë, lexojnë, pyesin, verifikojnë fakte dhe marrin dosje në bibliotekën tënde, vetëm lexim.
- **Kopje dhe data** — “Dyfishime” (dokumente që janë kopje ose gati-kopje, me sa të ngjashme janë) dhe “Kronologji” (çdo fjali e datuar sipas radhës kohore).
- **Më shumë analiza** — provimi i bibliotekës, çfarë mungon, shkalla e përgjigjeve, turni i natës, dëftesat, pyetjet e përhershme, avokati i djallit, kërkimi në të gjitha gjuhët, korrigjimet e shkrimit të dorës dhe huadhënia mes bibliotekave; plus filli i çdo dokumenti dhe “Shfaq në faqe” për pasazhet e cituara nga skanime.

## E re në 0.2.0-alpha.15

- **Provimi i bibliotekës** — CartaColibri tani e vlerëson veten me notë mbi dokumentet e tua. `cartacolibri exam` (ose “Më shumë analiza” → “Provimi i bibliotekës”) bën pyetje nga fjalitë e vetë skedarëve të tu, kështu që dihet dokumenti që duhet të kthehet, dhe të tregon sa shpesh e gjen çdo mënyrë kërkimi, me një notë nga 1 deri në 10 dhe këshilla. Ai mat kërkimin; nuk gjykon nëse formulimi i një modeli është i vërtetë.
- **Çfarë mungon** — `gaps` rendit, pa asnjë AI, çfarë nuk ka biblioteka jote: dokumente që përmenden por mungojnë (“Aneksi 3”, “nr. 412/2025”), vrima në emrat e numëruar të skedarëve (inv-101, inv-102, inv-104 → mungon 103) dhe muaj pa asnjë dokument në një rrjedhë ndryshe të rregullt.
- **Shkalla e përgjigjeve** — Një pyetje tani ngjitet vetëm aq sa duhet. `ladder` përgjigjet së pari offline, menjëherë, pa asnjë model; modeli pyetet vetëm kur ajo përgjigje nuk e mbulon pyetjen. Ti sheh cila shkallare u përgjigj dhe sa zgjati secila.
- **Turni i natës** — `night run` bën një kartelë për çdo dokument të ri ndërsa kompjuteri nuk të duhet: një përmbledhje, pyetjet të cilave u përgjigjet, data, shuma dhe kontakte. Ditën, `night ask` (ose “Turni i natës” në faqe) përgjigjet menjëherë nga kartelat, dhe modeli i ngadaltë nevojitet vetëm për atë që kartelat nuk e mbulojnë.
- **Dëftesa për përgjigjet** — Çdo përgjigje mund të ruhet si dëftesë: pyetja, pasazhet e cituara dhe një shumë kontrolli SHA-256 për çdo skedar burim. `receipt check` i tregon kujtdo që ka të njëjtët skedarë — pa AI dhe pa bibliotekë — nëse skedarët janë të pandryshuar dhe nëse çdo pasazh gjendet vërtet në skedarin e vet. Një dëftesë tregon se një përgjigje përputhet me skedarë të caktuar; ajo nuk është nënshkrim dhe nuk provon kush e ka bërë.
- **Pyetje të përhershme** — Ruaj një pyetje, jo një kërkim. `standing run` i përgjigjet sërish pasi mbërrijnë dokumente të reja dhe raporton vetëm çfarë ndryshoi në përgjigje: fjalitë që janë të reja, ato që janë zhdukur dhe dokumentet që janë të reja mes burimeve të saj.
- **Avokati i djallit** — Shkruaj një pohim dhe `devil` rendit çfarë në bibliotekën tënde e mbështet dhe çfarë flet kundër tij — një fjali për të njëjtën gjë me një numër tjetër ose me një mohim — dhe sa dokumente të pavarura ka secila anë. Nuk përdoret asnjë model. Është një listë vendesh për t’u lexuar, jo një verdikt.
- **Pyet në një gjuhë, gjej në të gjitha** — `xsearch` e përkthen pyetjen tënde, me motorin tënd, në gjuhët në të cilat janë shkruar dokumentet e tua dhe kërkon çdo version; çdo rezultat thotë cila gjuhë e gjeti, dhe pasazhet mbeten në origjinal. Përkthimet mund t’i shkruash edhe vetë (`--tr`), kështu që funksionon edhe pa motor.
- **Citime me saktësi milimetri** — Për një pasazh të cituar nga një skanim ose një foto, “Shfaq në faqe” vizaton drejtkëndësha mbi figurë pikërisht aty ku gjendet pasazhi; për një PDF me shtresë teksti jep faqen. Në vijën e komandës: `locate`. Figurat kërkojnë tesseract, skedarët PDF kërkojnë poppler.
- **Shkrimi yt i dorës, i mësuar nga korrigjimet** — Kur një fjalë e shkruar me dorë është lexuar gabim, regjistroje me `hand correct WRONG RIGHT` (ose “Korrigjime të shkrimit të dorës”). Shkrimi i saktë i fjalës i jepet modelit për faqet e ardhshme të të njëjtit shkrues, dhe i njëjti lexim i gabuar ndreqet më pas. Çdo shkrues mund të ketë profilin e vet. Asgjë nuk trajnohet dhe asgjë nuk del nga kompjuteri.
- **Filli i një dokumenti** — `trail PATH` (ose “Filli i dokumentit” te shikuesi) tregon si hyri një dokument dhe çfarë i ka ndodhur që atëherë: u ngarkua, u ruajt nga uebi, mbërriti nga LegatorOCR, u indeksua, u riemërtua, u citua në një përgjigje. Hapat që vetëm nxirren nga vendi ose emri i skedarit shënohen si hamendje.
- **Huadhënie mes bibliotekave** — Me `lend serve`, një CartaColibri tjetër në rrjetin tënd mund t’i bëjë një pyetje bibliotekës sate duke përdorur `borrow`. Biblioteka jote i gjen pasazhet dhe ato të presin ty; dorëzohen vetëm ato që ti i miraton — një emër skedari dhe teksti, kurrë një skedar ose një shteg dosjeje. Është e fikur derisa ta nisësh, kërkon tokenin tënd dhe përdor HTTP të thjeshtë: përdore në një rrjet që i beson.

## E re nga 0.2.0-alpha.3 deri te alpha.14

- **Filtra direkt në kutinë e kërkimit** — Shkruaj `ext:pdf`, `path:contracts`, `size:>1mb`, `after:2025-01`, `before:2025-06-30` ose `re:INV-\d+` (një shprehje e rregullt) pranë fjalëve të tua dhe rezultatet ngushtohen. Funksionojnë në faqen e uebit, në vijën e komandës dhe përmes API-t.
- **Kërkim i zgjuar** — Zgjidh “Kërkim i zgjuar” dhe AI-ja jote lokale shton disa sinonime dhe fjalë të lidhura (si një OR i thjeshtë, kështu që përputhjet e sakta vazhdojnë të renditen të parat). Fjalët e shtuara shfaqen nën kuti. Pa asnjë motor në punë, merr thjesht kërkimin normal.
- **Bisedë me një pyetje të vetme** — Zgjidh “Çdo pyetje më vete” dhe biseda harron pyetjet e mëparshme: çdo përgjigje vjen vetëm nga dokumentet e tua, me burimet e saj.
- **Një server MCP për aplikacione të tjera AI** — `cartacolibri mcp` u lejon aplikacioneve të tjera AI të kërkojnë në bibliotekën tënde, të lexojnë një dokument dhe të bëjnë pyetje rreth tij përmes Model Context Protocol. Është vetëm për lexim, punon në kompjuterin tënd dhe arrin vetëm dokumentet që i ka kthyer kërkimi.
- **Një përmbledhje e asaj që është e re** — `cartacolibri digest NAME` ekzekuton përsëri një kërkim të ruajtur dhe raporton vetëm dokumentet që janë shfaqur që nga hera e fundit. Shto `--every 60` për ta përsëritur çdo orë, `--out report.md` për të shtuar në një skedar dhe `--summarize` për të marrë një përmbledhje të shkurtër nga AI-ja jote lokale.
- **Dije sa mund t’i besosh një përgjigjeje** — Çdo përgjigje e bisedës tani shfaq një rezultat “Bazueshmëria”: sa nga çdo fjali gjendet realisht në burimet që citon, me fjali për t’u rishikuar dhe numra që nuk shfaqen në asnjë burim.
- **Krahaso dy dokumente dhe shih çdo emër e çdo numër** — Zgjidh dy dokumente dhe shtyp “Krahaso 2” për të parë, fjali pas fjalie, çfarë dallon mes dy versioneve. “Emra dhe numra” liston çdo email, lidhje, shumë parash, datë dhe numër telefoni në bibliotekën tënde, si dhe ku shfaqet. Në vijën e komandës: `compare` dhe `entities`.
- **Zbulo kundërshtitë, shih hartën e temave, ndiq ndryshimet** — “Konflikte” liston fjali në dokumente të ndryshme që përputhen, përveç një numri ose një date (500 kundër 550). “Harta e temave” i grupon dokumentet e tua sipas asaj për çka flasin. “Çfarë ka të re” liston çfarë ka ndryshuar që nga një datë. Në vijën e komandës: `conflicts`, `topics`, `changes --since`.
- **Verifiko faktet e tekstit tënd me bibliotekën tënde** — Ngjit një draft te “Verifiko tekstin tim” dhe çdo fjali shënohet si e mbështetur, pjesërisht e mbështetur, me numra që dallojnë ose e pagjetur, me dëshmitë më të mira nga dokumentet e tua. “Dosje” mbledh gjithçka që thotë biblioteka jote për një emër ose term, me datat dhe shumat e tij. Aplikacionet e tjera AI i marrin të dyja përmes serverit MCP.
- **Pyet për një periudhë kohore dhe merr përmbledhje si skedar emaili** — Në bisedë, zgjidh “Dokumente nga … deri …” dhe përgjigjja vjen vetëm nga dokumentet e ndryshuara në atë periudhë (CLI: `chat --since --until`). Harta e temave tani është një pamje me flluska që mund t’i klikosh. `digest --mail-to you@example.org` e ruan gjithashtu çdo raport si skedar emaili në dosjen e dërgimit; shto `--sendmail` për ta dorëzuar te programi i postës i kompjuterit tënd. Asgjë tjetër nuk del nga kompjuteri yt.
- **Lidh shërbimet e bisedës që i njeh dhe krahasoji** — `cartacolibri providers` liston Ollama, LM Studio, openset-llm, Locally Uncensored, Mistral, OpenAI, Gemini, Cohere, NVIDIA, Claude dhe Meta; `--provider NAME:MODEL` përdor një prej tyre në bisedë dhe detyra, dhe `versus` u bën disa prej tyre të njëjtën pyetje mbi të njëjtat pasazhe. Shërbimet në re kërkojnë `--allow-cloud` dhe një çelës, sepse pasazhet e tua u dërgohen atyre.
- **Historiku i bisedave dhe një buton për shfletuesin web-grab** — Nën bisedë tani ka një listë të bisedave të tua të kaluara: kërko mes tyre, hap një për ta lexuar dhe vazhdo aty ku ke ndaluar, fshij një ose të gjitha. Ruhen vetëm në shfletuesin tënd. Te “Sill gjëra” një buton i ri hap shfletuesin web-grab mbi të njëjtën bibliotekë. Mund ta ruash edhe gjithë historikun si një skedar dhe ta importosh përsëri; është i njëjti format i hapur që përdor Colibri Companion ([docs/CHAT-HISTORY.sq.md](../CHAT-HISTORY.sq.md)).
- **OCR me LegatorOCR, “Fshi të zgjedhurit”, arsye të lexueshme për kapërcimin** — Skanimet dhe fotot tani mund të lexohen përmes LegatorOCR, i njëjti program që përdor Colibri Companion (tesseract vazhdon të funksionojë). Një buton i ri “Fshi të zgjedhurit”, `cartacolibri forget` dhe një ✕ pranë skedarëve të kapërcyer i heqin ata nga biblioteka përgjithmonë, pa prekur skedarët. Arsyet pse një skedar u kapërcye tani shfaqen në gjuhën tënde, dhe kufiri prej 80 MB për madhësinë mund të ngrihet me CARTACOLIBRI_MAX_FILE_MB.
- **Gjej kopjet dhe lexo bibliotekën tënde si një vijë kohore** — “Dyfishime” liston dokumente që janë kopje ose gati-kopje të njëri-tjetrit, me sa të ngjashme janë. “Kronologji” vendos çdo fjali të datuar të bibliotekës tënde sipas radhës kohore, me dokumentin nga vjen. Në vijën e komandës: `dupes`, `chronology`.
- **Kërko sipas kuptimit, matë kërkimin tënd, më shumë formate** — `embed` përgatit kërkimin sipas kuptimit me modelin e embedding-ut të motorit tënd lokal; `search --mode hybrid` pastaj gjen tekste që përdorin fjalë të tjera nga pyetja jote, dhe `eval` mat sa mirë gjen çdo mënyrë atë që pret. Formate të reja: tar dhe tar.gz, fletë dhe prezantime OpenDocument, skedarë Office me makro, dhe doc, xls e ppt të vjetër përmes antiword, catdoc ose LibreOffice. Mjetet për gjithë bibliotekën (emra dhe numra, kopje, konflikte, tema) u ulën nga disa minuta në më pak se një sekondë për 20.000 dokumente, dhe filtrat tani shohin gjithë bibliotekën.
- **Butona që thonë të vërtetën, dhe pa ndërprerje pas 10 minutash** — “Hap shfletuesin web-grab” tani kontrollon që shfletuesi u hap realisht dhe, nëse jo, tregon arsyen që dha. Një buton i ri “Hap LegatorOCR” pranë opsioneve të OCR hap dritaren e LegatorOCR. Një detyrë ose bisedë e gjatë (një model i madh mbi një grup të madh mund të zgjasë shumë minuta) nuk ndalohet më nga faqja pas 10 minutash me “Veprimi u ndërpre”: llogaritet vetëm kufiri i vetë motorit, dhe një kohëmatës tregon sa kohë ka që po punon.
- **LegatorOCR e gjen rrugën dhe i lexon skanimet e gjera të plota** — CartaColibri tani e kërkon LegatorOCR pranë vetes, në një dosje `App` dhe në dosjet e një shkarkimi të çarkivuar, dhe vë re një kopje që shton pa rinisur. Skanimet e gjera JPG nuk priten më më dysh, kështu që nuk humbet asnjë rresht, dhe PDF-të e skanuara lexohen me OCR edhe kur poppler është i instaluar. “Hap LegatorOCR” krijon edhe një dosje `from-legatorocr` që i përket bibliotekës tënde: ruaj aty një PDF ose tekst dhe bashkohet me bibliotekën në indeksimin e radhës.
- **Ruaj nga LegatorOCR drejt e në bibliotekën tënde** — Kur LegatorOCR hapet nga CartaColibri, menuja e tij Skedar tani ofron “Ruaj PDF në bibliotekën CartaColibri”. PDF-ja shkon në dosjen `from-legatorocr` të bibliotekës tënde pa dritare skedari (një emër ekzistues merr -2, -3, … që asgjë të mos zëvendësohet) dhe indeksohet me pjesën tjetër. Kjo kërkon një version të LegatorOCR që përmban zërin e ri të menusë; të vjetrit funksionojnë ende, thjesht e ruan vetë në atë dosje.
- **Rendit bibliotekën dhe rezultatet sipas çdo kolone** — Kliko një titull kolone në listën e bibliotekës ose te rezultatet e kërkimit për të renditur: emri A–Z, lloji, madhësia (më e madhja së pari) ose vendndodhja. Një klikim i dytë e kthen radhën, një i tretë rikthen radhën origjinale (për rezultatet: sipas rëndësisë). Shigjeta në titull tregon drejtimin, titujt punojnë me tastierën (Tab, pastaj Enter ose Space) dhe lexuesit e ekranit e njoftojnë radhën.
- **Çfarë ruan LegatorOCR bashkohet vetë me bibliotekën, dhe mund t’i riemërosh dokumentet** — Skedarët e ruajtur nga LegatorOCR në dosjen `from-legatorocr` të bibliotekës tani merren automatikisht: brenda pak sekondash nga përfundimi i skedarit, indeksohet dhe shfaqet në listë, dhe një mesazh tregon sa kanë mbërritur. Nuk ka nevojë të shtypësh “Përditëso indeksin”. Një buton i ri Riemërto pranë Fshi të zgjedhurit riemëron vetë skedarin në dosjen e tij (shtesa ruhet, një emër tashmë i zënë refuzohet) dhe zëri në bibliotekë dhe çdo grup që e liston e ndjekin, kështu që asgjë nuk indeksohet përsëri.
- **Lexo letra të shkruara me dorë dhe mbaj vetëm ngjarjet** — Aktivizo “Lexo shkrimin e dorës” (te paneli anësor, ose `--handwriting`, ose `CARTACOLIBRI_HANDWRITING=1`) dhe fotot ose skanimet e letrave të shkruara me dorë i dërgohen motorit tënd AI, që shikon figurën dhe shkruan tekstin; ai tekst indeksohet dhe kërkohet si çdo dokument. Nëse modeli nuk i shikon figurat, përdoret OCR-ja e zakonshme. Një detyrë e re, Letra: vetëm ngjarjet (`cartacolibri task letters`), shkruan pastaj një përmbledhje që mban vetëm çfarë ndodhi — kush, çfarë, kur, ku — dhe lë jashtë përshëndetjet, ndjenjat dhe opinionet; një fjalë që modeli nuk e lexoi mbetet [illegible] dhe nuk hamendësohet kurrë. Modeli është i pari që liston motori yt, ose `COLI_VISION_MODEL`. Për të lexuar sa më mirë, figura së pari drejtohet dhe hijet e saj barazohen, faqet e gjata priten në shirita që mbivendosen, çdo faqe lexohet dy herë (e përmirësuar dhe e thjeshtë) dhe dy leximet krahasohen fjalë për fjalë; fjalët e dyshimta shënohen [?word], dhe emrat, numrat e datat nuk hamendësohen kurrë. Modeli më i mirë i shikimit që liston motori yt zgjidhet vetë, një listë emrash e vendesh te `handwriting-words.txt` (një për rresht, në dosjen e të dhënave të CartaColibri) e ndihmon modelin t’i shkruajë saktë, `COLI_HANDWRITING_LANG` i tregon gjuhën, dhe çdo lexim ruhet që një faqe të mos lexohet dy herë. Funksionojnë edhe figurat TIFF dhe BMP, dhe `COLI_HANDWRITING_QUALITY=fast` këmben kujdesin me shpejtësinë. Figurat shkojnë vetëm te një motor në këtë kompjuter ose në rrjetin tënd lokal (kudo tjetër kërkon `COLI_ALLOW_CLOUD=1`), një faqe bosh nuk i dërgohet kurrë modelit, dhe një faqe që dështon në mes vazhdon aty ku u ndal.
- **Shkrimi i dorës: faqet e shtrembëra, të përmbysura dhe me vija lexohen më mirë** — Një faqe e fotografuar e prirur drejtohet së pari, vijat e fletores hiqen, dhe tavolina e margjinat e zbrazëta priten, që shkrimi të mbushë figurën. Nëse shiriti i parë nuk lexohet si gjuhë, faqja provohet e kthyer një çerek, një gjysmë dhe tri çerekë rrotullimi dhe ruhet pozicioni më i mirë: një foto e bërë anash ose një skanim i futur përmbys nuk kthehet më si pa kuptim. Faqet e gjata priten midis rreshtave të tekstit, kurrë përmes njërit, dhe leximet e çdo shiriti krahasohen më vete, kështu që një faqe e gjatë kontrollohet rresht për rresht. Emrat nga `handwriting-words.txt` rikthehen në shkrimin tënd kur leximi i ka shkruar pa diakritikë ose me një shkronjë të gabuar, ș dhe ț rumune dalin gjithmonë me presje (kurrë me cedilje), llafet e modelit, përsëritjet pa fund dhe karakteret e padukshme hiqen, dhe prompti tani e di shkrimin dhe drejtshkrimin e vjetër të gjuhës (Kurrent për gjermanishten, rumanishtja e vjetër). Për leximin më të kujdesshëm cakto `COLI_HANDWRITING_QUALITY=max`: një lexim i tretë me kontrast të lartë, secili nga të tre i kërkuar në mënyrë të ndryshme (shkronjë pas shkronje, shifrat dhe datat së pari), dhe një votim.
- **Butona anësorë për LegatorOCR, historikun e bisedës dhe kopjen rezervë të bibliotekës; më i shpejtë me biblioteka të mëdha** — Tre butona të rinj në shiritin anësor: “Hap LegatorOCR” (i zhvendosur atje nga paneli i bibliotekës), “Historiku i bisedës” (e hap bisedën te bisedat e tua të mëparshme) dhe “Kopje rezervë e bibliotekës”. Dritarja e kopjes rezervë shkarkon një kopje dhe tani mund edhe ta rikthejë: zgjidh zip-in, kontrollohet menjëherë dhe rikthehet herën tjetër që niset CartaColibri; deri atëherë mund ta anulosh. Një bibliotekë me mijëra dokumente hapet më shpejt: lista ndërton 300 rreshtat e parë dhe shton të tjerë ndërsa lëviz, dhe dy figurat e faqes janë shumë më të vogla.

## E re në 0.2.0-alpha.2

- **Adresa e motorit thjesht funksionon** — Si `http://127.0.0.1:8000`, ashtu edhe `http://127.0.0.1:8000/v1` janë në rregull. CartaColibri e lexon listën e modeleve nga `/v1/models`, zgjedh vetë modelin e ngarkuar dhe nuk ka më nevojë për faqen `/health`. Kjo rregullon mesazhin “Motori AI nuk është në punë (404)”.
- **E gjen vetë AI-në tënde** — CartaColibri kërkon një motor në punë në këtë kompjuter: cilësimet e vetë Colibri Companion, një skedar zbulimi, pastaj portat lokale të zakonshme (8000, 8080, 11434, 1234, 8001, 5000). Provohen vetëm adresat loopback. Hap ⚙ për të parë çfarë u gjet, ose shtyp “Nis Colibri Companion”.
- **Gjendje dhe shpejtësi drejtpërdrejt** — Koka tregon modelin në punë dhe nëse u gjet automatikisht, e rifreskuar çdo disa sekonda. Nën çdo përgjigje sheh tokenët e përdorur dhe shpejtësinë; nën 3 tokenë/s merr një sugjerim të zgjedhësh një model më të vogël. Kërkesat shkojnë te motori një nga një.
- **Faqe uebi nga dritarja e importimit** — Te “Sill gjëra” burimet e lajmeve ia lanë vendin web-grab: ngjit një adresë dhe ruaje faqen si një skedar të vetëm HTML ose MHTML të vetëmjaftueshëm në bibliotekën tënde. Burimet janë ende aty, të palosura.
- **Tri butona në shfletuesin web-grab** — “Ruaj në dosje” e mban kopjen e tekstit në bibliotekën tënde, “Merr HTML-në e faqes” e ruan faqen (Shift+klikim për MHTML), “PDF” e printon në PDF. PDF është i heshtur në Linux; në Windows dhe macOS hapet dritarja e printimit dhe zgjedh “Ruaj si PDF”.
- **Faqet e ruajtura kërkohen** — Skedarët `.mhtml` dhe `.html` indeksohen me bashkësinë e duhur të karaktereve, kështu që një faqe e ruajtur gjendet si çdo dokument. Pjesët e një faqeje që ndodhen në adresa private nuk merren dhe nuk lidhen kurrë.

## Nisja e shpejtë

Ndërtoje (ose merr zip-in portabël) dhe nise faqen lokale. Për detyrat e AI-së nise edhe motorin Colibrì me një model që i përshtatet RAM-it tënd (shih dokumentet e tij):

```bash
git clone https://github.com/chiuta/CartaColibri
cd CartaColibri
cargo build --release                       # Rust 1.90+, or use the portable zip
./target/release/cartacolibri serve         # then open http://127.0.0.1:8765/
coli web --model ~/colibri-models/<model>   # Colibrì engine, only for the AI tasks
```

Ose përdor vijën e komandës, pa nevojë për model për ta provuar (`--mock` është një zgjidhje offline):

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
| `start [--folder F] [--port N] [--no-open] [--no-serve]` | Nisje e udhëhequr: zgjidh një dosje, indeksoje, hap faqen e uebit. |
| `doctor` | Kontrollon motorin, OCR-në, mjetet PDF, diskun dhe portën, dhe printon zgjidhjen e saktë për çdo problem. |
| `add FOLDER`, `remove FOLDER`, `folders`, `index [FOLDER]`, `problems` | Regjistro ose harro një dosje (skedarët nuk preken kurrë), liston dosjet, riindekso, dhe liston skedarët që nuk u lexuan dot. |
| `watch [--interval S]` | E mban indeksin të përditësuar: skanon përsëri dosjet çdo S sekonda. |
| `search QUERY [--ext pdf,txt] [--min-kb N] [--max-kb N] [--path P] [--group G] [--mode bm25\|semantic\|hybrid] [--json]` | Kërkon në bibliotekë. Fjalë, "fraza", prefiks*, AND/OR/NOT, dhe filtra direkt në pyetje: `ext:pdf` `path:contracts` `size:>1mb` `after:2025-01` `before:2025-06-30` `re:INV-\d+`. |
| `list [--group G] [--json]`, `group set/list/show/rm/from-search` | Liston dokumentet; grupet janë bashkësi dokumentesh të emërtuara që mund t’i kërkosh ose t’i pyesësh. |
| `summarize`, `extract`, `synthesize` (same options as `task`, with `--fields`) | Shkurtore për tri detyrat kryesore: përmblidh çdo dokument, nxirr fusha, ose bashko disa në një përgjigje. |
| `grab URL`, `bookmarklet` | Ruan një faqe uebi në bibliotekë (HTML, MHTML ose PDF); bookmarklet-i e bën nga çdo shfletues. |
| `serve [--port N] [--url ENGINE]` | Nis faqen e uebit në këtë kompjuter (http://127.0.0.1:PORT). |
| `completions bash\|zsh\|fish\|powershell`, `import-json FILE` | Printon një skript plotësimi me Tab për shell-in tënd; riimporton etiketat, yjet, shënimet dhe grupet e eksportuara si JSON. |
| `task NAME [request] --group G \| --tag T \| --query Q [--mock] [--verify] [--lang xx] [--save md\|html\|txt]` | 14 detyrat (compare, timeline, glossary, outline, actions, faq, flashcards, quiz, translate, explain, contradictions, summarize, extract, synthesize); `--verify` shënon fjalitë që `[S#]` i tyre nuk mbështetet nga teksti |
| `chat [--group G] [--since DATE] [--until DATE] [--lang xx] [--fallback]` | pyetje me shumë radhë mbi bibliotekën tënde; përgjigjet citohen, ose thonë “nuk u gjet në dokumentet e tua” |
| `tag add/rm/list/show`, `star [--off]`, `note` | organizimi yt, i ruajtur edhe pas riindeksimit |
| `saved add/list/run/rm` | kërkime të ruajtura / koleksione të zgjuara |
| `recent`, `related PATH` | çfarë ke hapur së fundmi; dokumente të ngjashme |
| `export [--saved NAME] --format md\|csv\|json\|zip` | ndaj një grup, etiketë ose kërkim të ruajtur me citime |
| `backup OUT [--index]`, `backup-check ZIP`, `restore ZIP` | kopje rezervë me një skedar me shuma kontrolli; kontrolloje; rikthejeje |
| `verify [--repair]` | kontrollo indeksin; me `--repair`, rindërtoje nga skedarët e tu |
| `stats`, `timeline` | numra për bibliotekën tënde; dokumente sipas muajve |
| `import PATH` | faqeshënues `.html`, dosje Obsidian, `.bib`, `.csv` Pocket/Raindrop, `.enex` Evernote |
| `feeds add/list/rm/poll`, `feeds opml-import/opml-export` | abonime RSS/Atom të ruajtura si shënime |
| `webwatch`, `history` | faqe uebi të vëzhguara me diff; historik shfletimi opsional |
| `forget PATH… \| --list \| --undo PATH…` | Heq skedarë nga biblioteka përgjithmonë (si “Fshi të zgjedhurit” në faqen e uebit): vetë skedarët nuk preken kurrë dhe një riindeksim nuk i kthen. `--list` i tregon, `--undo` i lejon prapë. |
| `providers [--json]` | Liston shërbimet e bisedës që mund t’i lidhësh (Ollama, LM Studio, openset-llm, Locally Uncensored, Mistral, OpenAI, Gemini, Cohere, NVIDIA, Claude, Meta) dhe cilat janë gati. Përdor një me `--provider NAME[:MODEL]` te `chat`, `task`, `summarize`…; ato në re kërkojnë edhe `--allow-cloud` dhe një çelës, sepse pasazhet e tua u dërgohen atyre. |
| `versus "QUESTION" [--providers mock,colibri,ollama:llama3.2,mistral:MODEL…] [--group G] [--lang xx] [--allow-cloud] [--json]` | I bën disa modeleve të njëjtën pyetje mbi të njëjtat pasazhe dhe i krahason: kohën, gjatësinë, citimet dhe sa citime duken të pambështetura, pastaj çdo përgjigje. |
| `digest NAME [--every MIN] [--out FILE.md] [--summarize] [--all] [--mail-to ADDR [--sendmail]]` | Ekzekuton përsëri një kërkim të ruajtur dhe raporton vetëm dokumentet që janë të reja që nga hera e fundit; përsërit, shton në një skedar, përmbledh me AI-në tënde lokale, ose ruan një skedar emaili në dosjen e dërgimit. |
| `entities [--kind email\|url\|money\|date\|phone] [--group G] [--json]` | Çdo email, lidhje, shumë parash, datë dhe numër telefoni që përmendin dokumentet e tua, me dokumentet ku shfaqen. |
| `compare A B [--json]` | Krahason dy dokumente fjali pas fjalie: sa të ngjashme janë dhe çfarë ka vetëm në njërin prej tyre (A dhe B janë rrugë ose mbaresat e tyre). |
| `conflicts [--group G] [--json]` | Çifte fjalish në dokumente të ndryshme që përputhen, përveç një numri ose një date (500 kundër 550): kandidatë për t’u kontrolluar, jo vendime. |
| `dupes [--group G] [--min 0.6] [--json]` | Gjen dokumente që janë kopje ose gati-kopje të njëri-tjetrit (eksporte, drafte, i njëjti skedar i ruajtur dy herë), me sa të ngjashme janë dhe sa nga më i vogli ndodhet brenda tjetrit. |
| `chronology [--group G] [--limit N] [--json]` | Çdo fjali e datuar e bibliotekës sipas radhës kohore, me dokumentin nga vjen (data si 2025-03-12, 12.03.2025 ose 12/03/2025, dita së pari; ose me emër muaji në cilëndo nga 8 gjuhët: 12 March 2025, 12 martie 2025). Numri mujor i dokumenteve është `timeline`. |
| `embed [--embed-model M] [--batch 32] [--limit N] [--reset] [--mock] [--json]` | Përgatit kërkimin sipas kuptimit: modeli i embedding-ut i motorit tënd lokal e kthen çdo pasazh në një vektor të ruajtur në indeksin e vetë bibliotekës. Inkremental (vetëm pasazhet e reja ose të ndryshuara), i rinisshëm (`--limit`), dhe asgjë nuk del nga makina jote. Pastaj `search --mode semantic` ose `--mode hybrid` (fjalë dhe kuptim të bashkuara) gjen tekste që përdorin fjalë të tjera nga pyetja jote. |
| `eval FILE [--modes bm25,semantic,hybrid] [--json]` | Mat sa mirë gjen kërkimi atë që pret. FILE ka një pyetje për rresht me skedarët e pritur (`question<TAB>file1,file2`) ose është JSON (`[{"q": "...", "expect": ["lease.txt"]}]`). Printon hit@1, hit@5, hit@10 dhe MRR për çdo mënyrë, dhe pyetjet që nuk u gjetën. |
| `topics [--json]` | I grupon dokumentet sipas asaj për çka flasin (fjalët e tyre më karakteristike). |
| `dossier TERM [--json]` | Gjithçka që thotë biblioteka për një emër ose term: pasazhe për dokument, plus datat dhe shumat e gjetura në to. |
| `changes --since DATE [--json]` | Dokumente të ndryshuara që nga një datë (YYYY, YYYY-MM ose YYYY-MM-DD), më të rejat së pari. |
| `factcheck FILE\|- [--json]` | Kontrollon një tekst të yti me bibliotekën: çdo fjali shënohet e mbështetur, e pjesshme, me numra që dallojnë ose e pagjetur, me dëshminë më të mirë. |
| `mcp [--url ENGINE] [--mock]` | Server MCP mbi stdio që aplikacionet e tjera AI të kërkojnë, lexojnë, pyesin, verifikojnë fakte dhe marrin dosje në bibliotekën tënde (vetëm lexim). |
| `exam [--n 40] [--group G] [--modes bm25,semantic,hybrid] [--answers N] [--json]` | Provimi i vetë bibliotekës: pyetje të bëra nga fjalitë e dokumenteve të tua i vënë notë çdo mënyre kërkimi, me një notë nga 1 deri në 10 dhe këshilla. `--answers N` i bën gjithashtu N pyetje bisedës dhe raporton sa të bazuara janë përgjigjet. |
| `gaps [--group G] [--json]` | Çfarë mungon, pa AI: dokumente të përmendura por që mungojnë, vrima në emrat e numëruar të skedarëve, muaj pa asnjë dokument. |
| `ladder "QUESTION" [--small NAME:MODEL]… [--min 60] [--group G] [--lang xx] [--receipt FILE] [--json]` | Përgjigje që ngjiten vetëm aq sa duhet: së pari offline pa asnjë model, pastaj modelet `--small`, pastaj ai kryesor; thotë cila shkallare u përgjigj. |
| `night status`, `night run [--max N] [--minutes M] [--quick]`, `night show PATH`, `night ask "QUESTION"` | Turni i natës: një kartelë për çdo dokument të ri (përmbledhje, pyetjet të cilave u përgjigjet, data, shuma, kontakte); `night ask` përgjigjet menjëherë nga kartelat, pa asnjë model. |
| `receipt make "QUESTION" [--out FILE]`, `receipt check FILE [--root DIR] [--json]` | Një dëftesë mban pyetjen, pasazhet e cituara dhe një shumë kontrolli SHA-256 për çdo skedar burim; `receipt check` e verifikon pa AI dhe pa bibliotekë. Nuk është nënshkrim. |
| `standing add NAME "QUESTION"`, `standing list`, `standing rm NAME`, `standing run [NAME] [--every MIN] [--json]` | Pyetje të përhershme: `run` u përgjigjet sërish dhe raporton vetëm çfarë ndryshoi në përgjigje. |
| `devil "STATEMENT" [--group G] [--json]` | Avokati i djallit: çfarë e mbështet një pohim dhe çfarë flet kundër tij (një numër tjetër, një mohim), me dokumentet e pavarura në secilën anë. Pa model; jo një verdikt. |
| `xsearch "QUESTION" [--langs hu,de] [--tr "hu: …; de: …"] [--gloss] [--group G] [--json]` | Pyet në një gjuhë, gjej në të gjitha: pyetja kërkohet në çdo gjuhë të dokumenteve të tua, e përkthyer nga motori yt ose nga ti (`--tr`); `--gloss` përkthen pasazhet e gjetura. |
| `locate PATH "PASSAGE" [--json]` | Ku gjendet një pasazh në faqe: faqja dhe një drejtkëndësh për çdo rresht. Figurat kërkojnë tesseract, skedarët PDF me shtresë teksti kërkojnë poppler. |
| `hand correct WRONG RIGHT [--hand NAME]`, `hand assign PATH NAME`, `hand forget WRONG`, `hand list`, `hand reread PATH` | Profile të shkrimit të dorës: një fjalë e korrigjuar përdoret për faqet e ardhshme të të njëjtit shkrues; `reread` bën që një dokument të lexohet sërish në ekzekutimin e radhës të `index`. |
| `trail PATH [--json]` | Filli i një dokumenti: si hyri dhe çfarë i ka ndodhur që atëherë; hapat e nxjerrë me arsyetim shënohen si hamendje. |
| `lend serve [--port 8766] [--bind 127.0.0.1]`, `lend token`, `lend pending`, `lend approve ID [--only 1,3]`, `lend deny ID` | Lejon që një CartaColibri tjetër në rrjetin tënd ta pyesë bibliotekën tënde; dorëzohen vetëm pasazhet që ti i miraton, kurrë një skedar ose një shteg dosjeje. HTTP i thjeshtë: përdore në një rrjet që i beson. |
| `borrow URL "QUESTION" --token TOKEN [--wait 120] [--json]` | I bën një pyetje një biblioteke tjetër CartaColibri dhe pret pasazhet që miraton pronari i saj. |

## Si përshtatet gjithçka

Shtresa 0 — dosjet e tua (vetëm lexim) → RAG-fetch — indeksim, kërkim, grupe → RAG-CARTA — detyra AI përmes motorit Colibrì.

## Pyetje të shpeshta

**Çfarë do të thotë “lokal”?**  
Gjithçka punon në kompjuterin tënd: faqja, indeksi i kërkimit dhe modeli AI. Funksionon edhe me kabllon e rrjetit të shkëputur. Përjashtimet e vetme janë web-grab, që merr faqet e uebit që i kërkon, dhe kontrolli opsional për një version të ri (`cartacolibri doctor --check-update`), që kryhet vetëm kur e kërkon ti.

**A dërgohen të dhënat e mia diku?**  
Jo. Nuk ka re, nuk ka llogari, nuk ka telemetri dhe nuk ka analitikë. I vetmi trafik që del nga makina jote është ai që kërkon shprehimisht: për shembull faqet e uebit që merr web-grab ose, me `cartacolibri doctor --check-update`, një kërkesë te api.github.com (që sheh adresën tënde IP) për të kërkuar një version të ri. Detajet janë te “Privatësia dhe siguria”.

**Colibrì nuk është në punë. A mund ta përdor prapë?**  
Po. Biblioteka dhe kërkimi nuk kanë kurrë nevojë për model. Për përmbledhje, nxjerrje dhe sintezë, zgjidh **Mënyra offline (pa model)** (`--mock` në vijën e komandës): merr një përgjigje të thjeshtë të ndërtuar nga skedarët e tu, me citime, por pa formulim të vërtetë AI. Për përgjigje të vërteta, nise motorin Colibrì.

**Çfarë është Colibrì dhe më duhet?**  
[Colibrì](https://github.com/JustVugg/colibri) është një motor lokal i veçantë që e nis modelin gjuhësor. Të duhet vetëm për përgjigjet AI. Zgjidh një model me skedar më të vogël se RAM-i yt i lirë dhe fillo me një të vogël. Shih dokumentet e vetë Colibrì-t.

**Cilët skedarë mund t’i lexojë?**  
Tekste dhe shënime (txt, md, rst, log, csv, json, yaml, html, rtf), skedarë PDF, Word, OpenDocument, PowerPoint dhe Excel (docx, odt, pptx, xlsx), epub, dhe, me OCR-në e aktivizuar, figura dhe PDF të skanuara. Gjithashtu email (eml, mbox), kalendarë dhe kontakte (ics, vcf), arkiva zip, tar dhe tar.gz, fletë dhe prezantime OpenDocument (ods, odp), dhe skedarët e vjetër doc, xls e ppt kur është i instaluar antiword, catdoc ose LibreOffice.

**Po skanimet dhe fotot e dokumenteve?**  
Aktivizo OCR-në (`--ocr`, ose `CARTACOLIBRI_OCR=1`). Ka nevojë që `tesseract` të jetë i instaluar në kompjuterin tënd, plus `pdftoppm` për PDF të skanuara. Faqja të njofton kur mungon tesseract.

**Si e përditësoj?**  
Versioni portabël: shkarko zip-in më të ri dhe çarkivoje. Nga burimi: `git pull`, pastaj `cargo build --release`. Të dhënat e tua në `~/.cartacolibri` mbeten ku janë, dhe indeksi rifreskohet vetë, vetëm për atë që ndryshoi.

**Si i heq të gjitha?**  
Fshi dosjen e programit, pastaj fshi dosjen e gjendjes `~/.cartacolibri` (ose ku të tregojë `CARTACOLIBRI_HOME`). Kaq: dokumentet e tua nuk u prekën kurrë.

**Ka ndonjë gjë të veçantë në Windows ose macOS?**  
Zip-i portabël ekziston për të dy, por Linux është sistemi më i provuar. Shfletuesi web-grab kompilohet në CI për Windows dhe macOS dhe nuk është ekzekutuar kurrë me dorë atje. Windows ka nevojë për runtime-in WebView2 për të. Nëse sistemi yt të kërkon të konfirmosh hapjen e një programi të shkarkuar, konfirmo vetëm nëse e more nga faqja e projektit.

**A është i qëndrueshëm?**  
0.2.0 është botimi i parë i qëndrueshëm: bërthama punon dhe është e testuar, dhe kontrollet automatike në GitHub kalojnë në Linux, Windows dhe macOS. Shfletuesi web-grab megjithatë nuk është nisur kurrë me dorë në Windows apo macOS. Prit disa të meta të vogla dhe na lajmëro për to.

**A mund të kërkojë sipas kuptimit, jo vetëm sipas fjalëve?**  
Po, opsionalisht. Ekzekuto `cartacolibri embed` një herë: modeli i embedding-ut i motorit tënd lokal e kthen çdo pasazh në numra, të ruajtur në skedarin tënd të indeksit (më vonë ripërpunohen vetëm pasazhet e reja ose të ndryshuara). Pastaj `search --mode hybrid` (ose `semantic`) gjen një tekst edhe kur përdor fjalë të tjera nga pyetja jote. Kërkon një model embedding-u në motor (për Ollama: `ollama pull nomic-embed-text`). Pa të, kërkimi me fjalë funksionon saktësisht si më parë. `cartacolibri eval` mat sa mirë gjen çdo mënyrë atë që pret.

**Çfarë nuk mund të bëjë?**  
Nuk ka agjentë që veprojnë vetë, kërkim në internet, llogari përdoruesish, aplikacion për telefon dhe sinkronizim mes kompjuterave. Kërkimi i fjalëve është i saktë, por veglat e analizës (konflikte, dublikatë, kronologji, emra dhe numra) përdorin rregulla për fjalë e numra, jo të kuptuarit: tregojnë çfarë duhet kontrolluar, nuk janë vendime përfundimtare. Përgjigjet janë aq të mira sa modeli që ekzekuton ti lokalisht. 8 përkthimet nuk janë kontrolluar nga folës amtarë, dhe projekti është i ri. Posta në .msg dhe .pst nuk lexohet (eksportoje në .eml ose .mbox), kurse audio dhe video nuk transkriptohen.

**Si i mbijetojnë riindeksimit etiketat, yjet dhe shënimet?**  
Nuk ruhen në indeksin e kërkimit. Ndodhen në një skedar të vogël më vete, `organize.json`, në dosjen tënde `<home>`, të lidhur me rrugën e çdo dokumenti. Kështu **Përditëso indeksin**, një riindeksim i plotë dhe madje **Kontrollo/Riparo** (që e rindërton indeksin) nuk i prekin. Nëse e riemërton ose e zhvendos një skedar, llogaritet si dokument i ri, prandaj etiketat mbeten me rrugën e vjetër.

**Si bëj kopje rezervë dhe si e rikthej?**  
Hap **Statistika** dhe shtyp **Shkarko një kopje rezervë** (zgjidh kutinë për të përfshirë indeksin), ose ekzekuto `cartacolibri backup my.zip`. Është një zip i vetëm me shuma kontrolli, që mban etiketat, shënimet, grupet, kërkimet e ruajtura dhe shënimet e importuara, kurrë dokumentet e tua origjinale. `cartacolibri backup-check my.zip` e teston, dhe `cartacolibri restore my.zip` i kthen të gjitha në vend. Mbaje zip-in diku tjetër, jo në këtë kompjuter.

**Si importoj faqeshënues, Obsidian ose Zotero?**  
Kliko **Sill gjëra** te Biblioteka, ose ekzekuto `cartacolibri import PATH`. Kupton një eksport faqeshënuesish të shfletuesit (`.html`), një dosje vault të Obsidian, një skedar Zotero/BibTeX `.bib`, skedarë Pocket ose Raindrop `.csv` dhe eksporte Evernote `.enex`. Çdo element bëhet një shënim i vogël në bibliotekën tënde që mund ta kërkosh, etiketosh dhe citosh. Origjinalet e tua vetëm lexohen.

**Si funksionojnë burimet?**  
Te **Sill gjëra → Burime lajmesh**, ngjit një adresë RSS ose Atom dhe shtyp **Abonohu**. Kur shtyp **Kontrollo tani** (ose ekzekuton `cartacolibri feeds poll`), elementët e rinj ruhen si shënime dhe indeksohen, kështu që mund të kërkosh dhe të pyesësh për to. Asgjë nuk punon vetë në prapaskenë. Abonimet mund t’i sjellësh e t’i nxjerrësh si OPML.

**Çfarë bën “verifiko citimet”?**  
Pasi përgjigjet AI-ja, CartaColibri i rilexon të gjitha fjalitë. Nëse një fjali nuk ka citim `[S#]`, ose burimi i cituar nuk përmban realisht çfarë thotë fjalia, ajo shënohet `[unsupported]`. Është një rrjetë e shpejtë sigurie, jo garanci: hape prapë burimin për çdo gjë të rëndësishme.

**Pse u refuzua një faqe uebi?**  
web-grab merr vetëm faqe publike. Adresat në makinën tënde ose në rrjetin privat (`localhost`, `192.168.x.x`, `10.x.x.x` e të ngjashme) refuzohen, kështu që një faqe uebi nuk mund ta mashtrojë kurrë të lexojë shërbimet e tua të brendshme. Nëse e dëshiron vërtet këtë, për shembull për intranetin tënd, nise CartaColibri me `CARTACOLIBRI_GRAB_LOCAL=1`.

## Kur diçka shkon keq

Provo së pari `cartacolibri doctor`: kontrollon konfigurimin tënd dhe të tregon çfarë të rregullosh.

| Simptoma | Shkaku i mundshëm | Çfarë të bësh |
|---|---|---|
| `cartacolibri: command not found` | Dosja e programit nuk është në PATH-in tënd. | Ekzekutoje me rrugën e plotë, për shembull `./target/release/cartacolibri`, ose përdor nisësin nga zip-i portabël. |
| Faqja nuk hapet te `http://127.0.0.1:8765/` | Faqja lokale nuk është në punë, ose porta është e zënë. | Ekzekuto `cartacolibri start`. Nëse porta është e zënë, ekzekuto `cartacolibri serve --port 8766` dhe hap atë adresë. |
| Nuk e di çfarë nuk shkon | Mungon diçka në konfigurim. | Ekzekuto `cartacolibri doctor`: kontrollon konfigurimin dhe të tregon çfarë të rregullosh. |
| Detyrat e AI-së thonë se nuk arrijnë Colibrì-n | Motori Colibrì nuk është në punë, ose dëgjon në një adresë tjetër (parazgjedhja `http://127.0.0.1:8000`). | Nise (`coli web --model ~/colibri-models/<model>`), ose jepi adresën me `--url`. Ndërkohë zgjidh **Mënyra offline (pa model)**. |
| Skedarët e rinj nuk shfaqen në kërkim | Indeksi nuk i ka parë ende. | Kliko **Përditëso indeksin**, ose ekzekuto `cartacolibri index`. `cartacolibri watch` e mban të përditësuar automatikisht. |
| Disa skedarë janë të listuar te “Skedarë të kapërcyer” | Janë të dëmtuar, të mbrojtur, të pambështetur ose skanime. | Ekzekuto `cartacolibri problems` për të parë pse. Për skanime, aktivizo OCR-në. |
| Skanimet dhe figurat nuk japin tekst | OCR-ja është e çaktivizuar, ose `tesseract` nuk është i instaluar. | Instalo `tesseract` (dhe `pdftoppm` për PDF) dhe shto `--ocr`, ose cakto `CARTACOLIBRI_OCR=1`. |
| Përgjigjja thotë NOT FOUND | Skedarët e zgjedhur nuk e përmbajnë. Kjo është me qëllim: nuk hamendëson kurrë. | Kontrollo që është zgjedhur grupi i duhur, riformulo pyetjen, ose shto skedarët që mungojnë te grupi. |
| Shfletuesi web-grab nuk hapet | Mungon një përbërës i sistemit. | Linux: instalo `libwebkit2gtk-4.1`. Windows: instalo runtime-in WebView2. Ndërkohë `cartacolibri grab URL` funksionon pa të. |
| Skripti yt merr `403 missing X-Colibri-UI header` | Ky është një kontroll sigurie, jo një defekt. | Dërgo kokën `X-Colibri-UI: 1` me çdo thirrje te `/carta/*`. |
| Indeksi duket i prishur: rezultate të çuditshme, skedarë që mungojnë, një gabim për bazën e të dhënave | Skedari i indeksit u dëmtua (për shembull nga një rrëzim ose disk i plotë), ose doli nga hapi me dosjet e tua. | Hap **Statistika**, shtyp **Kontrollo indeksin** dhe pastaj **Riparo indeksin**, ose ekzekuto `cartacolibri verify --repair`. E rindërton indeksin nga skedarët e tu; etiketat, shënimet dhe grupet e tua mbahen. |
| Një skedar u kapërcye sepse ishte “shumë i ngadaltë” | Leximi i tij zgjati më shumë se kufiri i kohës (parazgjedhja 120 sekonda), zakonisht një PDF shumë i madh ose i dëmtuar ose një skanim shumë i madh. | Ngri kufirin, për shembull `CARTACOLIBRI_EXTRACT_TIMEOUT=600`, pastaj **Përditëso indeksin**. Ose ndaje / ri-eksportoje skedarin. Arsyeja shfaqet te “Skedarë të kapërcyer”. |
| “Motori AI nuk është në punë … (404)” | Adresa tregon diçka që nuk është motori, ose nuk është ngarkuar asnjë model. | Hap ⚙, shtyp “Gjej motorin” dhe zgjidh adresën që liston; funksionojnë si `…:8000`, ashtu edhe `…:8000/v1`. Sigurohu që në Colibri Companion është ngarkuar një model. |

## Fjalor me fjalë të thjeshta

- **Indeksi** — Një katalog i fjalëve brenda skedarëve të tu, mbajtur që kërkimet të zgjasin sa një pulitje sysh në vend që të lexohet gjithçka përsëri.
- **RAG** — “Retrieval-augmented generation”: së pari gjen pasazhet përkatëse në skedarët e tu, pastaj lë AI-në të përgjigjet duke përdorur vetëm ato.
- **Citimi [S1]** — Një shenjë si [S1] ose [S2] në një përgjigje. Tregon skedarin burim nga erdhi fjalia, që ta kontrollosh.
- **Grup** — Një listë e emërtuar skedarësh (një projekt, një temë) që mund ta kërkosh ose ta pyesësh përsëri e përsëri.
- **Gateway** — Adresa e vogël e uebit (parazgjedhja `http://127.0.0.1:8000`) përmes së cilës CartaColibri flet me motorin Colibrì.
- **Pamje e ruajtur** — Një kopje HTML e ruajtur e një faqeje uebi, e bërë sa herë që e ruan me web-grab, që të mbash çfarë thoshte atë ditë.
- **Vëzhgim** — Dy gjëra: `cartacolibri watch` e mban indeksin të përditësuar, dhe `cartacolibri webwatch` i merr përsëri faqet që ndjek dhe tregon çfarë ndryshoi.

## Privatësia dhe siguria

- **Ku mbahen gjërat.** Gjithçka që shkruan CartaColibri qëndron në një dosje, `<home>`: si parazgjedhje `~/.cartacolibri`, ose dosja te `CARTACOLIBRI_HOME`. Brenda: `index.sqlite` (indeksi i kërkimit), `groups.json`, `library/uploads/` (skedarët që ngarkon), `outputs/` (rezultatet që zgjodhe t’i ruash), `snapshots/` dhe `web.json` (faqet e uebit të ruajtura), `highlights.json`, `watch.json`, `settings.json` dhe `clip.token` (një sekret për bookmarklet-in: mos e ndaj me askënd).
- **Origjinalet e tua janë vetëm për lexim.** CartaColibri i lexon dokumentet e tua dhe nuk i ndryshon, zhvendos ose fshin kurrë.
- **Faqja është vetëm lokale.** Serveri dëgjon vetëm te `127.0.0.1`, kështu që kompjuterët e tjerë në rrjetin tënd nuk e arrijnë. Refuzon gjithashtu kërkesat që adresa ose origjina e të cilave nuk është lokale.
- **Koka `X-Colibri-UI`.** Çdo thirrje që faqja i bën serverit të vet e mban këtë kokë. Një faqe uebi që viziton në një skedë tjetër nuk mund ta shtojë, kështu që nuk mund ta bëjë shfletuesin tënd të trokasë aplikacionin lokal pas shpine.
- **Asgjë nuk del nga `127.0.0.1` përveç asaj që kërkon ti.** Pa telemetri, pa analitikë, pa re. web-grab merr vetëm adresat që i jep (dhe faqet që zgjodhe të vëzhgosh), ndërsa `cartacolibri doctor --check-update` i kërkon api.github.com listën e botimeve vetëm kur e ekzekuton. Faqja e prezantimit nuk ngarkon asgjë as nga serverë të tjerë.
- **Historiku është i çaktivizuar si parazgjedhje.** Historiku i shfletuesit web-grab ekziston vetëm nëse e aktivizon (`cartacolibri history on`), qëndron në diskun tënd, dhe `cartacolibri history clear` e fshin.

## Gjendja e sinqertë

CartaColibri është në versionin **0.2** (botimi i parë i qëndrueshëm): punon, por prit disa të meta të vogla dhe ruaj kopje rezervë të çdo gjëje të rëndësishme. Linux është platforma më e testuar: shfletuesi web-grab testohet vetë atje në CI. Në **Windows dhe macOS** shfletuesi kompilohet në CI, por **nuk është nisur kurrë me dorë**. Kontrollet automatike në GitHub (CI) kalojnë në Linux, Windows dhe macOS. Dokumentet e tua janë të sigurta në çdo rast, sepse ato vetëm lexohen. Shkarkimet portative për Linux, Windows dhe macOS ndodhen në faqen **Releases** të GitHub.

## Siguria

Gjete një cenueshmëri? Të lutem raportoje privatisht, siç përshkruhet te [SECURITY.md](../../SECURITY.md); të lutem mos hap fillimisht një issue publik. Si mbrohet serveri (vetëm loopback, koka `X-Colibri-UI`, pa adresa private në web-grab, origjinale vetëm për lexim) është shkruar te [docs/threat-model.md](../threat-model.md).

## Licenca dhe kredite

CartaColibri publikohet nën **licencën Apache-2.0**. Është një implementim clean-room në Rust: flet me motorin [Colibrì](https://github.com/JustVugg/colibri) (JustVugg, Apache-2.0) vetëm përmes gateway-t të tij publik HTTP dhe nuk përmban asnjë kod të tij. Shtresa e indeksimit dhe e kërkimit ndjek sjelljen e përshkruar në manualin publik të DocFetcher; nuk përdoret asnjë kod i DocFetcher. Shfletuesi web-grab ndërtohet mbi webview-n e vetë sistemit operativ dhe nuk përmban kod të Falkon.

**Alexandru-Ionuț Chiuță** · **Alexandru Dumbrava** (bashkautor)

## Më shumë

[Dokumentacioni i plotë](../cartacolibri.md) · [Motori Colibrì](https://github.com/JustVugg/colibri) · [Kontribuo](../../CONTRIBUTING.md) · [📄 Tutorial i ilustruar në PDF](CartaColibri-Tutorial.sq.pdf)

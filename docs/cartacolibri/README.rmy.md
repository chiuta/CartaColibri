<p align="center"><img src="../../assets/cartacolibri-logo.png" width="320" alt="CartaColibri — Local AI Library"></p>

<p align="center"><b>Ćire dokumentura, so šaj rodes len thaj phenen len — 100 % lokalo.</b></p>

<p align="center"><a href="README.en.md">English</a> · <a href="README.ro.md">Română</a> · <a href="README.fr.md">Français</a> · <a href="README.it.md">Italiano</a> · <a href="README.es.md">Español</a> · <a href="README.pt.md">Português</a> · <a href="README.de.md">Deutsch</a> · <a href="README.hu.md">Magyar</a> · <a href="README.uk.md">Українська</a> · <a href="README.tr.md">Türkçe</a> · <a href="README.crh.md">Qırımtatarca</a> · <a href="README.ru.md">Русский</a> · <a href="README.sr.md">Српски</a> · <a href="README.sk.md">Slovenčina</a> · <a href="README.bg.md">Български</a> · <a href="README.hr.md">Hrvatski</a> · <a href="README.el.md">Ελληνικά</a> · <a href="README.yi.md">ייִדיש</a> · <a href="README.cs.md">Čeština</a> · <a href="README.pl.md">Polski</a> · <a href="README.hy.md">Հայերեն</a> · <a href="README.rue.md">Русиньскый</a> · <a href="README.sq.md">Shqip</a> · <a href="README.mk.md">Македонски</a> · <b>Romani (Vlax)</b> · <a href="README.eo.md">Esperanto</a> · <a href="README.la.md">Latina</a></p>

CartaColibri si jekh lokali AI biblioteka ćerdi pe o engine Colibrì. Indexil e folderi save alosares, mukhel te rodes len ande jekh lampo, thaj pale rodel jekhe lokale čhibako modelos te kerel rezumea, te ikalel datura, vaj te kerel sintezi katar grupe ćire fajlenge — sa citisaindoj o izvoro fajla. Khanci na džal ćire kompjuterestar, thaj ćire originalura na kerena pe nikana aver.

## Ćire angle 5 minuturi

Na kamel eksperienca. Trin kadami thaj tu rodlan thaj ćerdan rezumea ćire fajlenge.

1. **Tilin les.** Putar o portabilo zip thaj tilin o launcher, vaj pisin `cartacolibri start` ando terminali. Ćiro brauzeri sikavel e lokali pagina, `http://127.0.0.1:8765/`.
2. **Thov jekh foldero.** Ando pagina putar **Library**, pisin jekh drom foldereske sar `~/Documents` thaj klikin **Add folder**. O anglo indexo jekhe bare folderosko šaj lel nesave minuturi. Ćire fajla si numa genle, nikana ćerde aver.
3. **Rod, pale pućh.** Putar **RAG-fetch**, rod jekh lav, phandav nesave fajla thaj ćer jekh grupa. Pale putar **RAG-CARTA**, alos **Summarize** thaj klikin **Run**. Naj ešče AI model instalime? Pućh **Offline mode (no model)** thaj probin sa jekh.

Kames maj but o terminali? Ađe trin kadami:

```bash
cartacolibri start                 # step 1 - leave this window open (use a second one for the rest)
cartacolibri add ~/Documents       # step 2
cartacolibri group set Demo ~/Documents
cartacolibri summarize "main points" --group Demo --mock   # step 3 - --mock = no AI model needed
```

## So ćerel

- **Library** — sako lokalo dokumento ola thaneha; thov vaj ikal folderi, ankal fajla, dikh len, thaj te kames thov e OCR text.
- **RAG-fetch** — jekh DocFetcher-sar tala-tala indexo vaš sa o text (lava, “fraze”, prefikso*, AND/OR/NOT, filtrura pal tipo, bară, than) thaj **grupe** fajlenge so šaj hasnavdes sakodata.
- **RAG-CARTA** — trin lokale taskuri pe jekh grupa: **summarize**, **extract** (tabela vaj JSON, “NOT FOUND” ando than le gindipasqe), **synthesize** (temi, sikavde thana, kontradikciji). Sako răspunso citisarel [S1], [S2]… thaj sikavel ola izvora.
- **Private by design** — bi cloud, bi telemetria; e originalura si numa genle. 27 čhiba: EN, RO, FR, IT, ES, PT, DE, HU, UK, TR, CRH, RU, SR, SK, BG, HR, EL, YI, CS, PL, HY, RUE, SQ, MK, RMY, EO, LA.
- **web-grab** — jekh cino Rust brauzeri (clean-room) le tabura so džanel ćiri biblioteka: jekh badge kana jekh pagina si dej thodi (thaj kana si ćerdi aver), dokumentura phandle dok phires, jekh klik te thos, pućhipa ćire lokale Colibrìosqe pa jekh pagina — vaj pe sa e putarde tabura, citisaindoj. Jekh komanda thaj jekh bookmarklet kamen vi aver brauzerenge. Vi: 🖍 highlights thode e paginaha, 👁 paginji dikhle jekhe diff le so ćerdilas aver (`cartacolibri webwatch`), jekh HTML snapshot sako thosipasqo, jekh opt-in rodipnasqiri istorija (`cartacolibri history on`), 🗂📝📊 rezumea vaj ikalipe pe sa e tabura, thaj `?question` ando adresa te pućhes ćiri sa biblioteka.

## Zurale ćerdipa

- **Find** — a live progress bar while indexing; “did you mean…?” for typos, with suggestion chips when nothing matches; duplicates listed, and a plain reason for every skipped file. Pisin filtrura chiar ando sandukòri (`ext:pdf`, `path:`, `size:>1mb`, `after:`/`before:` datura, `re:` regulari expresii), pućh **Smart search** te thos phandle lava, thaj dikh kitu rezultatura si vaš sako tipo fajlengo.
- **Organize** — tagura, jekh čergeni thaj jekh privato notica pe sako dokumento; ačhen vi pala o indexo pale. Dikh e dokumentura phandle, so putardan ađesutne thaj maj but data, thaj thov rodipa sar godlale kolekciji.
- **14 taskuri** — compare, timeline, glossary, outline, actions, FAQ, flashcards, quiz, translate, explain, contradictions, thaj summarize, extract thaj synthesize. Pućh **verify citations** te markin e propozicie so e izvora na ačhaven, thaj alos e čhib le răspunsosqi.
- **Chat** — ask follow-up questions across your whole library or one group. Answers cite their sources, or honestly say “not found in your documents” instead of guessing. Sako răspunso sikavel jekh nota **Grounding** thaj markil e propozicie vaj numera so e izvora na ačhaven. Pućh “Each question on its own” te na ačhel godi, vaj mukh e dokumentura ande jekh perioda.
- **Del avri thaj ačhav** — ankal jekh grupa, jekh tago vaj jekh rodipe sar Markdown, CSV, JSON vaj zip, citacienca; jekh Stats dikhipe le chartenca thaj jekh timeline; jekh Backup ande jekh fajla le checksumenca; Check/Repair vaš o indexo.
- **Bring things in** — anel brauzerosqe bookmarki, jekh Obsidian foldero, Zotero/BibTeX, Pocket/Raindrop CSV vaj Evernote exporturi, thaj džas pala RSS/Atom feedi (OPML andre thaj avri): avena notiti save šaj rodes len. Email, kalendari, subtitluri thaj notebooki si indexime vi.
- **Insight** — “Conflicts” (e ađes propozicia, aver numero vaj data), “Topic map” (balonura), “What's new” katar jekh data, “Compare 2” dokumentura, “Names & numbers” (emailura, linkura, sume, datura, telefonura), “Dossier” pa jekh anav, thaj “Fact-check my text” pal ćiri biblioteka.
- **Automate and connect** — `digest` kerel pale jekh thodo rodipe thaj phenel numa so si nevo (ker pale, thol ande jekh fajla, ćer rezumea, vaj thol jekh e-mail fajla); `mcp` mukhel averen AI aplikaciji te rodel, te genel, te pućhel, te dikhel o čačipe thaj te rodel dossierura ande ćiri biblioteka, numa vaš genipe.
- **Kopiji thaj datura** — “Duplicates” (dokumentura save si kopiji vaj paše kopiji, thaj kitu si sar jekh) thaj “Chronology” (sako propozicia le datasa ando vrama).
- **Maj but analize** — o egzameno la bibliotekako, so naj, e skara le răspunsurengi, e smena la rjatjaki, kitance, ačhutne pućhimata, o advokato le bengesko, rodipe ande sa e čhiba, lačharimata vasteske pisimaske thaj unžilipe maškar biblioteke; thaj vi o thav sake dokumentosko thaj “Sikav pe pagina” vaš pasažura citime anda skanura.

## Nevo ando 0.2.0-alpha.15

- **O egzameno la bibliotekako** — O CartaColibri akana del peske korkoro nota pe ćire dokumentura. `cartacolibri exam` (vaj “Maj but analize” → “Egzameno la bibliotekako”) kerel pućhimata anda propozicii anda ćire fajlura, kadja ke džanel pe savo dokumento trubul te avel palpale, thaj phenel tuke sode drom arakhel les sako modo rodimasko, jekhe notasa katar 1 ži ka 10 thaj jekhe sfatosa. Vov mierij o rodipe; či krisil te si čačo so phenel jekh modelo.
- **So naj** — `gaps` sikavel, bi či jekhe AI-ko, so naj ande ćiri biblioteka: dokumentura save si liparde numa naj kathe (“Aneksa 3”, “nr. 412/2025”), šuče thana ande numerome anava fajlonge (inv-101, inv-102, inv-104 → 103 naj) thaj čhona bi či jekhe dokumentosko ande jekh nakhipe savo aver data avel regularno.
- **E skara le răspunsurengi** — Jekh pućhipe akana anklel numa sode trubul. `ladder` del răspunso majanglal offline, po than, bi modelosko; o modelo si pučlo numa kana kodo răspunso či učharel o pućhipe. Dikhes savi trepta dja răspunso thaj sode vrjama lja sako jekh.
- **E smena la rjatjaki** — `night run` kerel jekh fiša vaš sako nevo dokumento džikaj tuke či trubul o kompjutero: jekh rezumato, e pućhimata pe save del răspunso, date, sume thaj kontaktura. Djesesa, `night ask` (vaj “Smena rjatjaki” ande pagina) del răspunso anda e fiše po than, thaj o polokho modelo trubul numa vaš kodo so e fiše či učharen.
- **Kitance vaš e răspunsura** — Sako răspunso šaj ikerel pe sar jekh kitanca: o pućhipe, e citime pasažura thaj jekh kontrolno suma SHA-256 vaš sako fajlo-izvoro. `receipt check` phenel varekaske kas si les sa kodola fajlura — bi AI-ko thaj bi bibliotekako — te e fajlura si bi paruvde thaj te sako pasažo čačes si ande pesko fajlo. Jekh kitanca sikavel ke jekh răspunso malavel pe varesave fajlonca; voj naj jekh semnatura thaj či sikavel kon kerdja la.
- **Ačhutne pućhimata** — Iker jekh pućhipe, na jekh rodipe. `standing run` del leske pale răspunso pala so aven neve dokumentura thaj phenel numa so paruvdilo ando răspunso: e propozicii save si neve, kodola save xasajle, thaj e dokumentura save si neve maškar leske izvorura.
- **O advokato le bengesko** — Pisin jekh phenipe thaj `devil` sikavel so anda ćiri biblioteka inkerel les thaj so del duma mamuj leste — jekh propozicia pa sa kodo buti jekhe avere numerosa vaj jekhe negaciasa — thaj sode biphangle dokumentura si pe sako rig. Či jekh modelo či hasnil pe. Si jekh lista thanenge te ginaves, na jekh verdikto.
- **Puč ande jekh čhib, arakh ande sa** — `xsearch` prevodil ćiro pućhipe, ćire korkore enginesa, ande čhiba ande save si pisime ćire dokumentura thaj rodel sako versia; sako rezultato phenel savi čhib arakhlja les, thaj e pasažura ačhen ande pengo originalo. Šaj pisis e prevodimata tu korkoro (`--tr`), kadja ke kerel buti vi bi enginesko.
- **Citatura ži ka o milimetro** — Vaš jekh pasažo citime anda jekh skano vaj jekh fotografia, “Sikav pe pagina” crdel dreptunghiura po kipo vorta kothe kaj si o pasažo; vaš jekh PDF tekstoske stratosa del e pagina. Pe linia komandaki: `locate`. E kipura mangen tesseract, e PDF fajlura mangen poppler.
- **Ćiro vastesko pisipe, sičilo anda lačharimata** — Kana jekh lav pisime vastesa sas ginado doššales, pisin les `hand correct WRONG RIGHT` (vaj “Lačharimata vasteske pisimaske”). O vorta pisipe del pe le modeloske vaš e pagini save aven sa kodole pisaresko, thaj sa kodo doššalo ginavipe lačharel pe pala kodo. Sako pisari šaj avel les pesko profilo. Khanči či trenuil pe thaj khanči či inkljel anda o kompjutero.
- **O thav le dokumentosko** — `trail PATH` (vaj “Thav le dokumentosko” ando viewer) sikavel sar avilo jekh dokumento thaj so pecisajlo lesa de atunčara: vazdino, ikerdo katar o web, avilo katar LegatorOCR, indeksime, dino nevo anav, citime ande jekh răspunso. E pašura save si numa gindime pala o than vaj o anav le fajlosko si semnome sar gindimata.
- **Unžilipe maškar biblioteke** — Le `lend serve`-sa, jekh aver CartaColibri anda ćiri mreža šaj thol jekh pućhipe ćira bibliotekake le `borrow`-sa. Ćiri biblioteka rodel e pasažura thaj von ažukeren tut; numa kodola save tu aprobis den pe — jekh anav fajlosko thaj o teksto, šoha jekh fajlo vaj jekh drom folderosko. Si phandado ži kana tu či startuis les, mangel ćiro tokeno, thaj hasnil sado HTTP: hasnin les pe jekh mreža ande savi pakjas.

## Nevo ando 0.2.0-alpha.3 dži ko alpha.14

- **Filtrura chiar ando sandukòri le rodipnaskiro** — Pisin `ext:pdf`, `path:contracts`, `size:>1mb`, `after:2025-01`, `before:2025-06-30` vaj `re:INV-\d+` (jekh regulari expresia) paš o lavà ćire, thaj o rezultatura ikljon maj cine. Kamen ando sajto, ando komanda-rindo thaj prik o API.
- **Zorali rodipe** — Pućh “Zorali rodipe” thaj ćiri lokali AI dodel nesave sinonimura thaj lavà phandle (sar jekh sade OR, so e mištones lavà ka ačhon angle). E maj but lavà dikhen tele ano sandukòri. Te nane engine pe, ćeres o normalo rodipe.
- **Chat jekh pućhipnaskiro** — Pućh “Sako pućhipe korkoro” thaj o chat bisterel e purane pućhipa: sako răspunso avel numa ando ćire dokumentura, ola sa e izvorenca.
- **Jekh MCP server vaš aver AI aplikaciji** — `cartacolibri mcp` mukhel averen AI aplikaciji te rodel ćiri biblioteka, te genel jekh dokumento thaj te pućhen pa leste, prik o Model Context Protocol. Si numa vaš genipe, kamel pe ćire kompjuterestar thaj avel numa ko dokumentura save ankalda o rodipe.
- **Jekh pregledo so si nevo** — `cartacolibri digest NAME` kerel pale jekh rodipe phirdo thaj phenel numa e dokumentura save aven katar e angli data. Thov `--every 60` te ker pale sako ora, `--out report.md` te thos ande jekh fajla thaj `--summarize` te pherdes jekh cini rezumea katar ćiri lokali AI.
- **Džan keci te patias jekhe răspunsos** — Sako răspunso ando chat sikavel akana jekh nota “Grounding”: kitu katar sako propozicia si čače arakhlo ando izvora save citisardo, ola e propozicie save te dikhes pale thaj e numerura save naj ando khanci izvoro.
- **Resipe duje dokumentura, thaj dikh sako anav thaj sako numero** — Phandav duje dokumentura thaj dab “Compare 2” te dikhes, propozicia pe propozicia, so si aver maškar duj verziji. “Names & numbers” sikavel sako email, link, suma love, data thaj telefono ande ćiri biblioteka, thaj kaj si. Ando komanda-rindo: `compare` thaj `entities`.
- **Arakh e kontradikciji, dikh e harta le temenqiri, nakh so ašilo aver** — “Conflicts” sikavel propozicie ando averutne dokumentura save si jekhe, ađes jekh numero vaj jekh data (500 vs 550). “Topic map” kidel ćire dokumentura pal so phenen. “What's new” sikavel so ašilo aver katar jekh data. Ando komanda-rindo: `conflicts`, `topics`, `changes --since`.
- **Dikh te ćiro lil si čačo, ćire bibliotekaha** — Thov jekh ćiro lil ando “Fact-check my text” thaj sako propozicia avel sikado sar sprijinime, pe jekh dilma sprijinime, numera si aver vaj na arakhlo, e maj šukar dovada katar ćire dokumentura. “Dossier” kidel sa so phenel ćiri biblioteka pa jekh anav vaj lav, ola data thaj sume. Averen AI aplikaciji lena le duje prik o MCP server.
- **Pućh pa jekh vrama, thaj le pregledura sar e-mail fajla** — Ando chat, alos “Documents from … to …” thaj o răspunso avel numa katar dokumentura ankerde ando kodoleso perioda (CLI: `chat --since --until`). E harta le temenqiri si akana jekh pikča balonengiri pe save šaj kliknis. `digest --mail-to you@example.org` thol vi sako raporto sar jekh e-mail fajla ando outbox foldero; thov `--sendmail` te del les ko mail programa ćire kompjuterosko. Khanci aver na džal ćire kompjuterestar.
- **Phand le chat servicuri save džanes, thaj pherav len maškar lende** — `cartacolibri providers` sikavel Ollama, LM Studio, openset-llm, Locally Uncensored, Mistral, OpenAI, Gemini, Cohere, NVIDIA, Claude thaj Meta; `--provider NAME:MODEL` ker lačhe jekhe ando chat thaj ando taskuri, thaj `versus` pućhel maj but len o ađes pućhipe pe e ađes pasaji. E cloud servicuri kamen `--allow-cloud` thaj jekh kheji, ke ćire pasaji bichhalen pe lenge.
- **Istorija le chatesqiri, thaj jekh buton ka brauzeri web-grab** — Tele le chatosqe si akana jekh lista ćire purane vorbi: rodes len, putres jekh te genes les thaj te džas angle kaj ačhiljan, našavdes jekh vaj sa. Ašen numa ando ćiro brauzeri. Ando “Bring things in” jekh nevo buton putrel o brauzeri web-grab pe ađi biblioteka. Šaj vi thos sa e istorija sar jekh fajla thaj te anes la pale; si o ađes putardo formato save lel o Colibri Companion ([docs/CHAT-HISTORY.rmy.md](../CHAT-HISTORY.rmy.md)).
- **OCR le LegatorOCR-eha, “Delete selected”, sebepura le chivdipnasqe te si phende pe lav** — Scanura thaj fotografiji šaj genen akana prik o LegatorOCR, o ađes program save lel o Colibri Companion (tesseract kerel vi akana). Jekh nevo buton “Delete selected”, `cartacolibri forget` thaj jekh ✕ paš e fajla chivde dur ikalen len ande biblioteka bi te aresen ko fajla. E sebepura sostar jekh fajla ni ni lino avel akana ande ćiri čhib, thaj o limito le 80 MB šaj barearel pe prik o CARTACOLIBRI_MAX_FILE_MB.
- **Arakh kopiji, thaj gen ćiri biblioteka sar jekh vremakiri linija** — “Duplicates” sikavel dokumentura save si kopiji vaj paše kopiji jekh averesqe, thaj kitu si sar jekh. “Chronology” thol sako propozicia le datasa katar ćiri biblioteka ando vrama, ola dokumentoha katar avel. Ando komanda-rindo: `dupes`, `chronology`.
- **Rod pal o zuralipe, mer ćiro rodipe, maj but formatura** — `embed` kerel pale o rodipe pal o zuralipe le embedding modelesa ćire lokale engineosqe; `search --mode hybrid` arakhel texturen save phenen averen lavà sar ćiro pućhipe, thaj `eval` merel sar šukar arakhel sako modo so ćires. Neve formatura: tar thaj tar.gz, OpenDocument tabeli thaj slajduri, Office fajla le macro, thaj phure doc, xls thaj ppt prik antiword, catdoc vaj LibreOffice. E instrumenturi vaš sa e biblioteka (anava thaj numera, kopiji, konfliktura, temi) nakhle katar minuturi tela jekh sekunda pe 20,000 dokumentura, thaj e filtrura dikhen akana sa e biblioteka.
- **Butonura save phenen o čačipe, thaj na maj 10-minutosko ankipe** — “Open the web-grab browser” dikhel akana te o brauzeri putrilo čače thaj, te na, sikavel o sebepo so delas. Jekh nevo buton “Open LegatorOCR” paš e OCR alosariba putrel o fereastra le LegatorOCR. Jekh lungo task vaj chat (jekh baro model pe jekh bari grupa šaj lel but minuturi) na maj ačhaol e pagina pala 10 minuturi le “The operation was aborted”: sikavel numa o limito le engineosko korkoro, thaj jekh timer sikavel kitu vrama si so ćerel.
- **O LegatorOCR arakhel peskiri droma, thaj genel e bare scanura sa** — CartaColibri rodel akana o LegatorOCR paš peste, ando jekh `App` foldero thaj ando folderi le downloado phuterdo, thaj dikhel jekh kopia so thos bi te kerel pale. E bare JPG scanura na maj si phagde ande duj, so lilkha na našavel pe, thaj e scanime PDF-i genen pe prik OCR vi te si instalime poppler. “Open LegatorOCR” ker vi jekh foldero `from-legatorocr` so si le bibliotekako: thov jekh PDF vaj text odoj thaj lel ando indexo e biblioteka ko aver indexo.
- **Thov katar o LegatorOCR dojekh ande ćiri biblioteka** — Kana o LegatorOCR si putardo katar CartaColibri, o File menu del akana “Save PDF to the CartaColibri library”. O PDF džal ando foldero `from-legatorocr` ćire biblioteka bi fajla dialogo (jekh anav so si avel -2, -3, … te khanci na avel phirdo) thaj avel indexime e averenca. Kamel jekh LegatorOCR build so si ando nevo menu element; e phure kerena vi, numa thos ando kodo foldero ćire vastenca.
- **Sortin e biblioteka thaj e rezultatura pal sako kolona** — Klikin pe jekh kolona ando lista le bibliotekaki vaj ando rezultatura te sortines: anav A ko Z, tipo, bară (o maj baro angle) vaj than. O dujto klik pheravel o rendo, o trito thol pale o dudikano rendo (vaš rezultatura: pal relevanca). O strelo ando kolona sikavel o drom, e kolone kerena e tastatureha (Tab, pale Enter vaj Space) thaj o screen reader phenel o rendo.
- **So thol o LegatorOCR avel korkoro ande biblioteka, thaj šaj ćeres dumi dokumenturenge** — E fajla thode katar o LegatorOCR ando foldero `from-legatorocr` le bibliotekako si akana lime korkoro: ande nesave sekundi pala so o fajla si gata, avel indexime thaj ikljol ando lista, thaj jekh mesaji phenel kitu avile. Na si dukh te dabes “Update index”. Jekh nevo buton Rename paš Delete selected ćerel aver anav e fajlaki korkori ando lakoro foldero (e extensia ačhel, jekh anav so si lino na kamel pe) thaj e biblioteka thaj sako grupa so ela rodel džan pala, ađes khanci na avel indexime pale.
- **Ğen lila ćerde vastesa thaj ačhav numa e sa so ćirdili** — Aktivin “Read handwriting” (ando panelo katar o rig, vaj `--handwriting`, vaj `CARTACOLIBRI_HANDWRITING=1`) thaj fotografiji vaj scanura le lilengere ćerde vastesa bichhalen pe ćiro AI engine korkoro, so dikhel e pikča thaj pisinel o text; kodo text avel indexime thaj šaj rodes les sar sako dokumento. Te o model na dikhel pikči, lel pe o normalo OCR. Jekh nevo task, Letters: events only (`cartacolibri task letters`), ćerel pale jekh rezumea so ačhavel numa so ćirdili — ko, so, kana, kaj — thaj muklel avri e paćivalde, e gindura thaj e opinii; jekh lav so o model na šajindas te genel ačhel [illegible] thaj na avel nikana gindime. O model si o ankalo so ćiro engine thovel ando lista, vaj `COLI_VISION_MODEL`. Te genel sar maj šukar, e pikča si anglal ćerdi laćho thaj lakre savurja barabar, e bară pagini si čhinde ande dumi phandade, sako pagina si genli dujvar (zurardi thaj sadi) thaj e duj genipa si pherde lav pe lav; e lava so si phene si sikade [?lav], thaj e anava, numera thaj datura na avel nikana gindime. O maj lačho vision model so ćiro engine thovel ando lista avel alosardo korkoro, jekh lista anavengiri thaj thanengiri ando `handwriting-words.txt` (jekh pe sako rindo, ando foldero data le CartaColibriesko) bičhalel le modelos te pisinel len, `COLI_HANDWRITING_LANG` phenel les e čhib, thaj sako genipe ačhel te na gelas pale e pagina. TIFF thaj BMP pikči kerena vi, thaj `COLI_HANDWRITING_QUALITY=fast` del e zurali pe e gindipe. E pikči džan numa ko engine pe kado kompjutero vaj ćiri lokali rjeta (aver thana kamen `COLI_ALLOW_CLOUD=1`), jekh bi-pisimi pagina na bičhalel pe nikana le modelos, thaj jekh pagina so xalavol ando maškar džal angle kaj ačhilas.
- **Ćerdi vastesa: pagini kriva, ulte thaj lineatura genen pe maj šukar** — Jekh pagina fotografime kriva avel anglal rovlardi, e linije katar jekh teftero ikaljon, thaj o skamin thaj e čuče margini si čhinde, ađes o pisimo pherel e pikča. Te o anglo strip na sikavel pe sar čhib, e pagina si probime pherdi pe jekh štarto, jekh jumate thaj trin štarturi, thaj e maj lačhi pozicia ačhel: jekh foto lime pal o rig vaj jekh scan thodo ulte na maj avel pale sar bi-gindo. E bară pagini si čhinde maškar e rindura le textosqe, nikana prik jekh, thaj e genipa katar sako strip si pherde korkore, ađes jekh lungi pagina si dikhli rindo pe rindo. E anava katar `handwriting-words.txt` si thode pale ko ćiro pisimo kana o genipe pisinas len bi diakritikura vaj jekh čhib avri, o romanesko ș thaj ț avel sako data le virgulasa (nikana le cedilasa), o phenipe le modelosko, e bi-agoreski repeticiji thaj e nadikhle karakterura si ikalde, thaj o prompt džanel akana o pisipe thaj e phuri ortografia katar e čhib (Kurrent vaš o germaniko, o maj phuro romanesko). Vaš o maj dikhlo genipe thov `COLI_HANDWRITING_QUALITY=max`: jekh trito genipe, le zuralo kontrasto, sako le trinendar rodlo averesar (čhib pe čhib, anglal e cifre thaj e datura), thaj jekh glaso.
- **Rigutne butonura vaš LegatorOCR, e historia le chatoski thaj o backup la bibliotekako; maj sigo le bare bibliotekencar** — Trin neve butonura ande rigutni bara: „Putar LegatorOCR” (ingerdo othe andar o panelo la bibliotekako), „Historia le chatoski” (putrel o chat paša tire purane vorbi) thaj „Backup la bibliotekako”. E fereastra le backuposki ladel jekh backup thaj akana šaj vi thovel les palem: alosar o zip, dikhel pes sigo thaj thovel pes palem kana CartaColibri astarel aver drom; ži atunči šaj ačhaves. Jekh biblioteka le mijencar dokumentura putrel pes maj sigo: e lista kerel e angle 300 linie thaj thovel aver kana tu cirdes tele, thaj le duj patreta la rigake si but maj cikne.

## Nevo ande 0.2.0-alpha.2

- **E adresa le engineosqi kerel kam** — `http://127.0.0.1:8000` thaj `http://127.0.0.1:8000/v1` si duj lačhe. CartaColibri genel e lista le modelurenqiri katar `/v1/models`, alosarel korkoro o model so si ankerdo thaj na maj kamel jekh pagina `/health`. Kado ćerel lačho o mesaji “AI engine not running (404)”.
- **Arakhel korkoro ćiri AI** — CartaColibri rodel jekh engine so tilil pe kado kompjutero: e alosarime katar Colibri Companion korkoro, jekh fajla arakhlo, pale e dela lokale portura (8000, 8080, 11434, 1234, 8001, 5000). Probinen pe numa e loopback adresi. Putar ⚙ te dikhes so arakhlo, vaj dab “Start Colibri Companion”.
- **Status dživdo thaj zuralipe** — O header sikavel o model so tilil thaj te arakhlo korkoro, tazo pale nesave sekundi. Tela sako răspunso dikhes e tokeni hasnavde thaj e zuralipe; tela 3 tokeni/s dela jekh sikavipe te alos jekh maj cino model. E rodipa džan ko engine jekh pal jekh.
- **Web paginji katar o import dialogo** — Ando “Bring things in” e news feedi mukle o than le web-grabeske: thov jekh adresa thaj thos e pagina sar jekh korkoro HTML vaj MHTML fajla ande ćiri biblioteka. E feedi si ešče odoj, phandade.
- **Trin butonura ando brauzeri web-grab** — “Save to folder” ačhavel e text kopia ande ćiri biblioteka, “Grab website HTML” thovel e pagina (Shift+klik vaš MHTML), “PDF” keravel la PDF. O PDF si bi zumi pe Linux; pe Windows thaj macOS putrel o printo dialogo thaj alosares “Save as PDF”.
- **E thode paginji šaj rodes len** — E `.mhtml` thaj `.html` fajla si indexime le čače karakterosko set, ađes jekh thodi pagina arakhel pe sar sako dokumento. E kotora jekh paginake so si pe privatne adresi na si nikana anedi vaj phandli.

## Lokho angluno drom

Ćer les (vaj lel o portabilo zip) thaj tilin e lokali pagina. Vaš e AI taskuri tilin vi o engine Colibrì jekhe modelosa so lel ando ćiro RAM (dikh lakre docs):

```bash
git clone https://github.com/chiuta/CartaColibri
cd CartaColibri
cargo build --release                       # Rust 1.90+, or use the portable zip
./target/release/cartacolibri serve         # then open http://127.0.0.1:8765/
coli web --model ~/colibri-models/<model>   # Colibrì engine, only for the AI tasks
```

Vaj hasnavde e komanda-rindo, bi model te probines (`--mock` si jekh offline maj-nasul):

```bash
cartacolibri add ~/Documents
cartacolibri search "contract*" --ext pdf,docx
cartacolibri group set Contracts ~/Documents/contracts
cartacolibri synthesize "payment terms" --group Contracts --save --mock
cartacolibri grab https://example.org/article      # web-grab (command line)
cartacolibri-browser https://example.org           # web-grab (browser)
```

## Maj but komandi

| Komanda | So ćerel |
|---|---|
| `start [--folder F] [--port N] [--no-open] [--no-serve]` | Ghidime start: alos jekh foldero, indexin les, putar e web pagina. |
| `doctor` | Dikhel o engine, o OCR, e PDF instrumenturi, o disko thaj o port, thaj likhel o čačo thaneskoro vaš sako problema. |
| `add FOLDER`, `remove FOLDER`, `folders`, `index [FOLDER]`, `problems` | Thov vaj bister jekh foldero (e fajla na si nikana aresle), sikav e folderi, indexin pale, thaj sikav e fajla save na šajindape te genel. |
| `watch [--interval S]` | Ačhel o indexo nevo: dikhel pale e folderi sako S sekundi. |
| `search QUERY [--ext pdf,txt] [--min-kb N] [--max-kb N] [--path P] [--group G] [--mode bm25\|semantic\|hybrid] [--json]` | Rodel ande biblioteka. Lava, "fraze", prefikso*, AND/OR/NOT, thaj filtrura chiar ando pućhipe: `ext:pdf` `path:contracts` `size:>1mb` `after:2025-01` `before:2025-06-30` `re:INV-\d+`. |
| `list [--group G] [--json]`, `group set/list/show/rm/from-search` | Sikavel e dokumentura; e grupe si e anavesa seturi dokumenturenge save šaj rodes vaj pućhes pa lende. |
| `summarize`, `extract`, `synthesize` (same options as `task`, with `--fields`) | Lokhe drumora vaš e trin baro taskuri: rezumea sakoleske dokumentoske, ikalipe le thanengo, vaj jekhipe maj butenge ande jekh răspunso. |
| `grab URL`, `bookmarklet` | Thovel jekh web pagina ande biblioteka (HTML, MHTML vaj PDF); o bookmarklet kerel kado katar sako brauzeri. |
| `serve [--port N] [--url ENGINE]` | Tilil e web pagina pe kado kompjutero (http://127.0.0.1:PORT). |
| `completions bash\|zsh\|fish\|powershell`, `import-json FILE` | Likhel jekh script vaš tab-completion ćire shellesqe; anel pale e tagura, e čergeni, e notiti thaj e grupe ankalde sar JSON. |
| `task NAME [request] --group G \| --tag T \| --query Q [--mock] [--verify] [--lang xx] [--save md\|html\|txt]` | e 14 taskuri (compare, timeline, glossary, outline, actions, faq, flashcards, quiz, translate, explain, contradictions, summarize, extract, synthesize); `--verify` markil e propozicie save `[S#]` lengo o text na ačhavel |
| `chat [--group G] [--since DATE] [--until DATE] [--lang xx] [--fallback]` | pućhipa pe maj but vrama pe ćiri biblioteka; e răspunsura si citisarde, vaj phenen “not found in your documents” |
| `tag add/rm/list/show`, `star [--off]`, `note` | ćiri korkori organizacia, ačhardi vi pala o indexo pale |
| `saved add/list/run/rm` | thode rodipa / godlale kolekciji |
| `recent`, `related PATH` | so putardan ađesutne; dokumentura sar jekh |
| `export [--saved NAME] --format md\|csv\|json\|zip` | del avri jekh grupa, jekh tago vaj jekh thodo rodipe citacienca |
| `backup OUT [--index]`, `backup-check ZIP`, `restore ZIP` | backup ande jekh fajla le checksumenca; dikh les; thov les pale |
| `verify [--repair]` | dikhel o indexo; le `--repair`, kerel les pale katar ćire fajla |
| `stats`, `timeline` | numera pa ćiri biblioteka; dokumentura pe čhon |
| `import PATH` | bookmarki `.html`, Obsidian foldero, `.bib`, Pocket/Raindrop `.csv`, Evernote `.enex` |
| `feeds add/list/rm/poll`, `feeds opml-import/opml-export` | RSS/Atom abonamenturi thode sar notiti |
| `webwatch`, `history` | web paginji dikhle jekhe diffesa; opt-in istorija le brauzerosqi |
| `forget PATH… \| --list \| --undo PATH…` | Ikalel e fajla katar e biblioteka dur (sar “Delete selected” ando web pagina): e fajla korkore na si nikana aresle thaj jekh nevo indexo na anel len pale. `--list` sikavel len, `--undo` mukhel len te ašen pale andre. |
| `providers [--json]` | Sikavel e chat servicuri save šaj phandes (Ollama, LM Studio, openset-llm, Locally Uncensored, Mistral, OpenAI, Gemini, Cohere, NVIDIA, Claude, Meta) thaj save si gata. Hasnav jekh le `--provider NAME[:MODEL]` ko `chat`, `task`, `summarize`…; e cloud servicuri kamen vi `--allow-cloud` thaj jekh kheji, ke ćire pasaji bichhalen pe lenge. |
| `versus "QUESTION" [--providers mock,colibri,ollama:llama3.2,mistral:MODEL…] [--group G] [--lang xx] [--allow-cloud] [--json]` | Pućhel maj but modelen o ađes pućhipe pe e ađes pasaji thaj pheravel len: vrama, lungimos, citacii thaj kitu citacii dikhen sar na sprijinime, pale sako răspunso. |
| `digest NAME [--every MIN] [--out FILE.md] [--summarize] [--all] [--mail-to ADDR [--sendmail]]` | Kerel pale jekh thodo rodipe thaj phenel numa e dokumentura save si neve katar e angli data; ker pale, thol ande jekh fajla, ćerel rezumea ćiri lokali AI, vaj thol jekh e-mail fajla ando outbox foldero. |
| `entities [--kind email\|url\|money\|date\|phone] [--group G] [--json]` | Sako e-mail, link, suma love, data thaj telefono so ćire dokumentura phenen, e dokumenturenca ande save si. |
| `compare A B [--json]` | Pherel duje dokumentura propozicia pe propozicia: kitu si sar jekh thaj so si numa ande jekh lendar (A thaj B si droma vaj lengo agor). |
| `conflicts [--group G] [--json]` | Perechi propozicien ande averutne dokumentura save si jekhe ađes jekh numero vaj jekh data (500 vs 550): rodipa te dikhes pale, na haćaripa. |
| `dupes [--group G] [--min 0.6] [--json]` | Arakhel dokumentura save si kopiji vaj paše kopiji jekh averesqe (exporturi, draftura, o ađes fajla thodo dujvar), thaj kitu si sar jekh thaj kitu katar o maj cino si ando aver. |
| `chronology [--group G] [--limit N] [--json]` | Sako propozicia le datasa katar e biblioteka ando vrama, o dokumentosa katar avel (e datura sar 2025-03-12, 12.03.2025 vaj 12/03/2025, o dive anglal; vaj le anavesa le čhonesqo ande sako katar e 8 čhiba: 12 March 2025, 12 martie 2025). O numero le dokumentenqo pe čhon si `timeline`. |
| `embed [--embed-model M] [--batch 32] [--limit N] [--reset] [--mock] [--json]` | Kerel tikno o rodipe pal o zuralipe: o embedding model ćire lokale engineosqo kerel sako pasaji jekh vektoro thodo ando korkoro indexo e bibliotekako. Pe kotora (numa e neve vaj ćerde aver pasaji), šaj astares pale (`--limit`), thaj khanci na džal ćire mašinatar. Pale `search --mode semantic` vaj `--mode hybrid` (lava thaj zuralipe jekhe) arakhel texturen save hasnaven averen lava sar ćiro pućhipe. |
| `eval FILE [--modes bm25,semantic,hybrid] [--json]` | Merel sar šukar arakhel o rodipe so ćires. O FILE si jekh pućhipe pe sako rindo le fajlenca so ćires (`question<TAB>file1,file2`) vaj si JSON (`[{"q": "...", "expect": ["lease.txt"]}]`). Likhel hit@1, hit@5, hit@10 thaj MRR vaš sako modo, thaj e pućhipa save na si arakhle. |
| `topics [--json]` | Kidel e dokumentura pal so phenen (lengere maj sikade lava). |
| `dossier TERM [--json]` | Sa so phenel e biblioteka pa jekh anav vaj lav: pasaji pe dokumento, thaj e datura thaj sume arakhle ande lende. |
| `changes --since DATE [--json]` | Dokumentura ćerde aver katar jekh data (YYYY, YYYY-MM vaj YYYY-MM-DD), e maj neve anglal. |
| `factcheck FILE\|- [--json]` | Dikhel jekh ćiro text pal e biblioteka: sako propozicia si markime sar sprijinime, partial, numera si aver vaj na arakhlo, e maj šukar dovadasa. |
| `mcp [--url ENGINE] [--mock]` | MCP server prik stdio ađes aver AI aplikaciji šaj rodel, genel, pućhel, dikhel o čačipe thaj rodel dossierura ande ćiri biblioteka (numa vaš genipe). |
| `exam [--n 40] [--group G] [--modes bm25,semantic,hybrid] [--answers N] [--json]` | O egzameno la bibliotekako: pućhimata kerde anda propozicii anda ćire dokumentura den nota sake modoske rodimasko, jekhe notasa katar 1 ži ka 10 thaj jekhe sfatosa. `--answers N` thol vi N pućhimata le chatoske thaj phenel sode mišto si temelime e răspunsura. |
| `gaps [--group G] [--json]` | So naj, bi AI-ko: dokumentura liparde numa naj kathe, šuče thana ande numerome anava fajlonge, čhona bi či jekhe dokumentosko. |
| `ladder "QUESTION" [--small NAME:MODEL]… [--min 60] [--group G] [--lang xx] [--receipt FILE] [--json]` | Răspunsura save anklen numa sode trubul: majanglal offline bi modelosko, pala kodo e modelura `--small`, pala kodo o šerutno; phenel savi trepta dja răspunso. |
| `night status`, `night run [--max N] [--minutes M] [--quick]`, `night show PATH`, `night ask "QUESTION"` | E smena la rjatjaki: jekh fiša vaš sako nevo dokumento (rezumato, e pućhimata pe save del răspunso, date, sume, kontaktura); `night ask` del răspunso anda e fiše po than, bi modelosko. |
| `receipt make "QUESTION" [--out FILE]`, `receipt check FILE [--root DIR] [--json]` | Jekh kitanca inkerel o pućhipe, e citime pasažura thaj jekh kontrolno suma SHA-256 vaš sako fajlo-izvoro; `receipt check` verifikuil la bi AI-ko thaj bi bibliotekako. Voj naj jekh semnatura. |
| `standing add NAME "QUESTION"`, `standing list`, `standing rm NAME`, `standing run [NAME] [--every MIN] [--json]` | Ačhutne pućhimata: `run` del lenge pale răspunso thaj phenel numa so paruvdilo ando răspunso. |
| `devil "STATEMENT" [--group G] [--json]` | O advokato le bengesko: so inkerel jekh phenipe thaj so del duma mamuj leste (aver numero, jekh negacia), le biphangle dokumentonca pe sako rig. Bi modelosko; naj jekh verdikto. |
| `xsearch "QUESTION" [--langs hu,de] [--tr "hu: …; de: …"] [--gloss] [--group G] [--json]` | Puč ande jekh čhib, arakh ande sa: o pućhipe rodel pe ande sako čhib ćire dokumentongi, prevodime ćire enginestar vaj tutar (`--tr`); `--gloss` prevodil e arakhle pasažura. |
| `locate PATH "PASSAGE" [--json]` | Kaj pe pagina si jekh pasažo: e pagina thaj jekh dreptunghi vaš sako linia. E kipura mangen tesseract, e PDF fajlura tekstoske stratosa mangen poppler. |
| `hand correct WRONG RIGHT [--hand NAME]`, `hand assign PATH NAME`, `hand forget WRONG`, `hand list`, `hand reread PATH` | Profilura vasteske pisimaske: jekh lačhardo lav hasnil pe vaš e pagini save aven sa kodole pisaresko; `reread` kerel te ginavel pe jekh dokumento pale ko `index` savo avel. |
| `trail PATH [--json]` | O thav le dokumentosko: sar avilo thaj so pecisajlo lesa de atunčara; e gindime pašura si semnome sar gindimata. |
| `lend serve [--port 8766] [--bind 127.0.0.1]`, `lend token`, `lend pending`, `lend approve ID [--only 1,3]`, `lend deny ID` | Mukhel jekh aver CartaColibri anda ćiri mreža te pučel ćiri biblioteka; numa e pasažura save tu aprobis den pe, šoha jekh fajlo vaj jekh drom folderosko. Sado HTTP: hasnin les pe jekh mreža ande savi pakjas. |
| `borrow URL "QUESTION" --token TOKEN [--wait 120] [--json]` | Thol jekh pućhipe jekhe avere bibliotekake CartaColibri thaj ažukerel e pasažura save lako xulaj aprobil. |

## Sar phandel pe sa

Sluji 0 — ćire folderi (numa vaš genipe) → RAG-fetch — indexo, rodipe, grupe → RAG-CARTA — AI taskuri prik o engine Colibrì.

## Pućhipa so pućhen pe but

**So phenel “lokalo”?**  
Sa tilil pe ćiro kompjutero korkoro: e pagina, o indexo le rodipasqo thaj o AI model. Kerel buti vi te si o kablo le rjetaqo nakhlo. Numa duj si aver: o web-grab, kaj ankalel e web paginji save rodes, thaj e kontrola vaś jekh nevi versia (`cartacolibri doctor --check-update`), kaj kerdol numa kana tu mangas.

**Bičhalen ćire datura khanci?**  
Na. Naj cloud, naj konto, naj telemetria thaj naj analitika. O korkoro trafiko so džal ćire mašinatar si kodo so tu korkoro mangas: misal e web paginji save ankalel o web-grab, vaj, le `cartacolibri doctor --check-update`, jekh mangipe ko api.github.com (kaj dikhel ćiro IP adreso) te rodel pes jekh nevi versia. E detalji si ando “Privacy and safety”.

**O Colibrì na tilil. Šaj hasnavav ešče?**  
Va. E Biblioteka thaj o rodipe na kamen nikana model. Vaš summarize, extract thaj synthesize, pućh **Offline mode (no model)** (`--mock` ando komanda-rindo): arakhes jekh sade răspunso ćerdo katar ćire fajla, citisaindoj, numa bi čače AI lava. Vaš čače răspunsura, tilin o engine Colibrì.

**So si o Colibrì, thaj kamav les?**  
[Colibrì](https://github.com/JustVugg/colibri) si jekh averutno lokalo engine so tilil e čhibako model. Kamel les numa vaš e AI răspunsura. Alos jekh model kaske fajla si maj cini sar ćiro slobodo RAM, thaj astar jekhe cinesa. Dikh e docs le Colibrìesqe.

**Save fajla šaj genel?**  
Text thaj notiti (txt, md, rst, log, csv, json, yaml, html, rtf), PDF, Word, OpenDocument, PowerPoint thaj Excel fajla (docx, odt, pptx, xlsx), epub, thaj, le OCR pe, pikči thaj scanime PDF-i. Vi e-mail (eml, mbox), kalendara thaj kontakti (ics, vcf), zip, tar thaj tar.gz arhivi, OpenDocument tabeli thaj slajduri (ods, odp), thaj e phure doc, xls thaj ppt fajla kana si instalime antiword, catdoc vaj LibreOffice.

**Thaj e scanura thaj fotografiji le dokumenturenge?**  
Putar o OCR (`--ocr`, vaj `CARTACOLIBRI_OCR=1`). Kamel `tesseract` instalime pe ćiro kompjutero, thaj `pdftoppm` vaš e scanime PDF-i. E pagina phenel kana tesseract naj.

**Sar nevaravav?**  
Portabili versia: ankal tele o maj nevo zip thaj putar les. Katar o kodo: `git pull`, pale `cargo build --release`. Ćire datura ando `~/.cartacolibri` ačhen kaj si, thaj o indexo nevarel korkoro, numa vaš so ašilo aver.

**Sar ikalav sa?**  
Našav o foldero le programesko, pale našav o foldero le stateskoro `~/.cartacolibri` (vaj kaj sikavel `CARTACOLIBRI_HOME`). Gata: ćire dokumentura na si aresle nikana.

**Si khanci ahen pe Windows vaj macOS?**  
O portabilo zip si vaš amboldoj, numa Linux si o sistemo maj šukar probime. O brauzeri web-grab si kompilime ando CI vaš Windows thaj macOS thaj naj nikana tilime odoj vastesa. Windows kamel vaš leste o WebView2 runtime. Te ćiro sistemo pućhel te putres jekh program ankaldo tele, patias numa te lan les katar e pagina le projektosqi.

**Si li stabilo?**  
0.2.0 si o pervo stabilo lašardipe: o zor si and-o kam thaj si testirime, thaj e automatikane dikhipnasa ko GitHub nakhen pe Linux, Windows thaj macOS. O browseri web-grab ni jekh data nane ćerdo pe vast pe Windows vaj macOS. Ažutisar nesave bokhale koća, thaj phen amenge pa lende.

**Šaj rodel pal o zuralipe, na numa pal e lava?**  
Va, kana kames. Tilin `cartacolibri embed` jekhvar: o embedding model ćire lokale engineosqo kerel sako pasaji ande numera, thode ando ćiro korkoro indexo fajla (pale kerel pe pale numa e neve vaj ćerde aver pasaji). Pale `search --mode hybrid` (vaj `semantic`) arakhel jekh text vi te hasnavel averen lava sar ćiro pućhipe. Kamel jekh embedding model ando engine (vaš Ollama: `ollama pull nomic-embed-text`). Bi leste, o rodipe pal lava kerel buti sar angle. `cartacolibri eval` merel sar šukar arakhel sako modo so ćires.

**So na šaj ćerel?**  
Naj leste agentura save kerena korkoro, naj rodipe ando web, naj akaunturi e manušengere, naj aplikacia vaš telefon thaj naj sinkronizacia maškar kompjuterura. O rodipe pe lavà si exakto, ali e instrumentura vaš insajto (konfliktura, duplikatura, hronologia, nava thaj numere) hasnisaren regule vaš lavà thaj numere, na haćaripe: ola sikaven so tre te dikhes, naj ola sudo. E răspunsurura si ji kaj si lačho o model so ćeres lokalo. E 8 prevodura ni dikhle len manuša save vorbin les ando dad-ćhib, thaj o projekto si terno. E poštă ano .msg thaj .pst na genel pe (ankal la ando .eml vaj .mbox), thaj o audio thaj o video na pisinen pe.

**Sar ačhen e tagura, e čergeni thaj e notiti pala o indexo pale?**  
Naj thode ando indexo le rodipasqo. Dživen ande jekh cino fajla lengo, `organize.json`, ando ćiro foldero `<home>`, phandle e drumeha sakoleske dokumentosqo. Ađes **Update index**, jekh sa pale indexo thaj vi **Check/Repair** (so keravel pale o indexo) na aresen lenge. Te ćeres aver anav vaj te lijes jekh fajla aver kaj, ol si sar jekh nevo dokumento, ađes e tagura ačhen le phure drumesa.

**Sar ćeres backup thaj thos pale?**  
Putar **Stats** thaj dab **Download a backup** (pućh o sandukòri te thos vi o indexo), vaj tilin `cartacolibri backup my.zip`. Si jekh zip le checksumenca, ande leste ćire tagura, notiti, grupe, thode rodipa thaj anedi notiti, nikana ćire originalura. `cartacolibri backup-check my.zip` probinel les, thaj `cartacolibri restore my.zip` thol sa pale. Ačhav o zip aver kaj sar ando kado kompjutero.

**Sar anav bookmarki, Obsidian vaj Zotero?**  
Klikin pe **Bring things in** ando Library, vaj tilin `cartacolibri import PATH`. Haćarel jekh brauzerosko bookmarki export (`.html`), jekh Obsidian vault foldero, jekh Zotero/BibTeX `.bib` fajla, Pocket vaj Raindrop `.csv` fajla thaj Evernote `.enex` exporturi. Sako elementi avel jekh cini notica ande ćiri biblioteka so šaj rodes, tagines thaj citisares. Ćire originalura si numa genle.

**Sar kerel buti e feedi?**  
Ando **Bring things in → News feeds**, thov jekh RSS vaj Atom adresa thaj dab **Subscribe**. Kana dabes **Check now** (vaj tilin `cartacolibri feeds poll`), e neve elementura si thode sar notiti thaj indexime, ađes šaj rodes len thaj pućhes pa lende. Khanci na tilil korkoro ando fundo. Šaj anes thaj ikales ćire abonamenturi sar OPML.

**So kerel “verify citations”?**  
Pala so e AI del o răspunso, CartaColibri genel pale sako propozicia. Te jekh propozicia naj lakri `[S#]` citacia, vaj o izvoro citisardo čače na ačhavel so phenel e propozicia, avel markime `[unsupported]`. Si jekh lokho zid vaš sigurancia, na jekh garancia: ešče putar o izvoro vaš sa so si baro.

**Sostar jekh web pagina si refuzime?**  
web-grab lel numa e publike paginji. E adresi ande ćiri korkori mašina vaj ando privato rjeta (`localhost`, `192.168.x.x`, `10.x.x.x` thaj ola sar lenge) si refuzime, ađes jekh web pagina na šaj nikana te xoxavel les te genel ćire interne servicuri. Te čače kames kado, vaš misal vaš ćiro korkoro intranet, astar CartaColibri le `CARTACOLIBRI_GRAB_LOCAL=1`.

## Kana jekh gindo džal nasul

Anglal probin `cartacolibri doctor`: dikhel ćiro setup thaj phenel so te ćeres.

| Semno | Šaj sebepo | So te ćeres |
|---|---|---|
| `cartacolibri: command not found` | O foldero le programesko naj ando ćiro PATH. | Tilin les le sa drumesa, vaš misal `./target/release/cartacolibri`, vaj hasnav o launcher katar o portabilo zip. |
| E pagina na putrel pe `http://127.0.0.1:8765/` | E lokali pagina na tilil, vaj o port si lino. | Tilin `cartacolibri start`. Te o port si but, tilin `cartacolibri serve --port 8766` thaj putar kodo adresa. |
| Na džanes so si nasul | Khanci ando setup naj. | Tilin `cartacolibri doctor`: dikhel o setup thaj phenel so te ćeres. |
| E AI taskuri phenen so na šaj aresen o Colibrì | O engine Colibrì na tilil, vaj šunel pe aver adresa (sar si `http://127.0.0.1:8000`). | Tilin les (`coli web --model ~/colibri-models/<model>`), vaj del lesko adresa le `--url`. Dok ađes pućh **Offline mode (no model)**. |
| E neve fajla na ikljon ando rodipe | O indexo na dikhla len ešče. | Klikin **Update index**, vaj tilin `cartacolibri index`. `cartacolibri watch` ačhel les nevo korkoro. |
| Nesave fajla si ande “Files skipped” | Si phagle, arakhle, na si ankerde vaj si scanura. | Tilin `cartacolibri problems` te dikhes sostar. Vaš scanura, putar o OCR. |
| E scanura thaj pikči na del text | O OCR si phandlo, vaj `tesseract` naj instalime. | Instalin `tesseract` (thaj `pdftoppm` vaš PDF-i) thaj thov `--ocr`, vaj thov `CARTACOLIBRI_OCR=1`. |
| O răspunso phenel NOT FOUND | E alosarde fajla na si ande leste. Kado si ćerdo sa jekh: na gindinel nikana. | Dikh te si alosardi e čači grupa, phen o pućhipe averesa, vaj thov e fajla so naj ande grupa. |
| O brauzeri web-grab na putrel | Jekh kotor le sistemosko naj. | Linux: instalin `libwebkit2gtk-4.1`. Windows: instalin o WebView2 runtime. Dok ađes `cartacolibri grab URL` kerel buti bi leste. |
| Ćiro korkoro script lel `403 missing X-Colibri-UI header` | Kado si jekh dikhipe le siguranciake, na jekh greša. | Bičhal o header `X-Colibri-UI: 1` sakoleske kidipe ko `/carta/*`. |
| O indexo dikhel phaglo: rezultatura iste, fajla so naj, jekh greša pa e baza le datura | O indexo fajla si phagilo (vaš misal katar jekh crash vaj jekh pherdo disko), vaj nakhlo avri katar ćire folderi. | Putar **Stats**, dab **Check the index** thaj pale **Repair the index**, vaj tilin `cartacolibri verify --repair`. Ćerel pale o indexo katar ćire fajla; ćire tagura, notiti thaj grupe ačhen. |
| Jekh fajla si mukhlo ke ela “but pelo” | O genipe lija maj but sar o limito le vramako (sar si 120 sekundi), but data jekh bari vaj phagli PDF vaj jekh but baro scan. | Bararde o limito, vaš misal `CARTACOLIBRI_EXTRACT_TIMEOUT=600`, pale **Update index**. Vaj čhin / ankal pale o fajla. O sebepo si sikado tele “Files skipped”. |
| “AI engine not running … (404)” | E adresa sikavel pe khanči so na si o engine, vaj naj thodo khanči model. | Putar ⚙, dab “Find the engine” thaj alos e adresa so sikavel; sa duj `…:8000` thaj `…:8000/v1` kerena buti. Dikh te si thodo jekh model ando Colibri Companion. |

## Glosaro le sade lavenqo

- **Indexo** — Jekh katalogo le lavengo ande ćire fajla, ačhardo ađes o rodipe lel jekh dikhipe ando jakh ando than te genel sa pale.
- **RAG** — “Retrieval-augmented generation”: anglal arakh e pasaji save si kerde buti ande ćire fajla, pale mukh e AI te del răspunso numa kolenca.
- **Citacia [S1]** — Jekh markero sar [S1] vaj [S2] ando răspunso. Sikavel o izvoro fajla katar avilas e propozicia, ađes šaj dikhes les.
- **Grupa** — Jekh lista le anavesa le fajlengiri (jekh projekto, jekh tema) so šaj rodes vaj pućhes pa lende pale thaj pale.
- **Gateway** — E cini web adresa (sar si `http://127.0.0.1:8000`) prik savi CartaColibri vorbil le engineosa Colibrì.
- **Snapshot** — Jekh thodi HTML kopia jekhe web paginake, ćerdi sako data kana thos la le web-grabeha, ađes ačhes so phenelas ađi dživ.
- **Watch** — Duj gindura: `cartacolibri watch` ačhel ćiro indexo nevo, thaj `cartacolibri webwatch` ankalel pale e paginji save džas pala lende thaj sikavel so ašilo aver.

## Privatnost thaj sigurancia

- **Kaj si thode e gindura.** Sa so pisinel CartaColibri trajil ande jekh foldero, `<home>`: sar si `~/.cartacolibri`, vaj o foldero ando `CARTACOLIBRI_HOME`. Andre: `index.sqlite` (o indexo le rodipasqo), `groups.json`, `library/uploads/` (fajla so ankales), `outputs/` (rezultatura so alosardan te thos), `snapshots/` thaj `web.json` (thode web paginji), `highlights.json`, `watch.json`, `settings.json` thaj `clip.token` (jekh garavdo vaš o bookmarklet: na del les ka aver).
- **Ćire originalura si numa vaš genipe.** CartaColibri genel ćire dokumentura thaj nikana na ćerel len aver, na ašavel len thaj na našavel len.
- **E pagina si numa lokali.** O server šunel numa pe `127.0.0.1`, ađes aver kompjuterura ande ćiri rjeta na šaj aresen la. Vi refuzinel e rodipa save adresa vaj origin na si lokalo.
- **O header `X-Colibri-UI`.** Sako kidipe so kerel e pagina ko peskoro server si lesa kado header. Jekh web pagina so dikhes ande aver tabo na šaj thol les, ađes na šaj ćerel ćiro brauzeri te mothol e lokali aplikacia palal ćiri dumo.
- **Khanci na džal pal `127.0.0.1` ma kodo so tu mangas.** Naj telemetria, naj analitika, naj cloud. web-grab ankalel numa e adresi save del les (thaj e paginji save alosardan te dikhes), thaj `cartacolibri doctor --check-update` mangel katar api.github.com e lista le versiengi numa kana tu keres les. E pagina sikavipasqi na lel khanci vi katar aver serverura.
- **E istorija si mukhli sar si.** E istorija le brauzereskoro web-grab si numa te putres la (`cartacolibri history on`), ačhel ando ćiro disko, thaj `cartacolibri history clear` ašavel la.

## Čačo status

CartaColibri si ki versia **0.2** (o pervo stabilo lašardipe): kerel buti, ali ažutisar bokhale koća thaj ruk backup vaš sa so si vaćeso. Linux si e platforma maj lačhe testirime: o browseri web-grab odothe testil pes korkoro ando CI. Pe **Windows thaj macOS** o browseri kompilil pe ando CI, ali **ni jekh data nane ćerdo pe vast**. E automatikane dikhipnasa ko GitHub (CI) nakhen pe Linux, Windows thaj macOS. Ćire dokumentura si siguro vi ke jekh vi ke aver, ke len numa genel pe. E portabila tele-lipe vaš Linux, Windows thaj macOS si ko GitHub **Releases**.

## Sigurancia

Arakhlan jekh slabipe ando sigurancia? Mangav, phen o privatnones, sar si pisime ando [SECURITY.md](../../SECURITY.md); mangav na putar anglal jekh publiko issue. Sar o server arakhel pe korkoro (numa loopback, o header `X-Colibri-UI`, naj privatne adresi ando web-grab, originalura numa vaš genipe) si pisime ando [docs/threat-model.md](../threat-model.md).

## Licenca thaj mulatimata

CartaColibri si ankaldo tela **Apache-2.0 licenca**. Si jekh clean-room Rust implementacia: vorbil le engineosa [Colibrì](https://github.com/JustVugg/colibri) (JustVugg, Apache-2.0) numa prik lako putardo HTTP gateway thaj naj ande leste khanci lesko kodo. O indexo thaj o rodipe džan pal o ćirdipe so si pisime ando putardo manualo le DocFetcheresko; naj hasnavdo khanci DocFetcher kodo. O brauzeri web-grab si ćerdo pe o webview le operacionalo sistemosko korkoro thaj naj ande leste khanci Falkon kodo.

**Alexandru-Ionuț Chiuță** · **Alexandru Dumbrava** (kolautori)

## Maj but

[Full documentation](../cartacolibri.md) · [Colibrì engine](https://github.com/JustVugg/colibri) · [Contributing](../../CONTRIBUTING.md) · [📄 Ilustrime PDF tutorial](CartaColibri-Tutorial.rmy.pdf)

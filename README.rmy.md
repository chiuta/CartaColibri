<p align="center"><img src="assets/cartacolibri-logo.png" width="320" alt="CartaColibri — Lokali bibliotek'a AI"></p>

<p align="center"><b>Ê dokumentură ťire, so šaj rodes len thaj sikaves len — 100 % lokalo.</b></p>

<p align="center">[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · <b>Romani čhib</b> · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)</p>

CartaColibri si jekh lokali bibliotek'a AI, kerdi pe motoris Colibrì. Indexil e folderură save ašaves, mukel tut te rodes len ande jekh akhar, thaj pale pučel jekhe lokale čhibaqe modelos te kerel rezumato, te ladel avri datură vaj te kerel sintezo e grupendar ando fajlură ťire — sebe sikavel o fajlo-izvoris. Ništo na džal avri katar ťiro kompjuteri, thaj ťire originalură na ȟi ginon ladne.

## Ťire angle 5 minuturi

Na trebul ništo te džanes. Trin pašutne pasuri thaj ka rodes thaj ka kereš rezumato ande ťire fajlură.

1. **Startuin les.** Phutr o portabilo zip thaj startuin o launcher, vaj ťip `cartacolibri start` ande jekh terminalo. O browseri ťiro sikavel e lokali pagina, `http://127.0.0.1:8765/`.
2. **Thov jekh folderi.** Ande pagina putr **Library**, ťip jekh drom e folderiski sar `~/Documents` thaj kliknin pe **Add folder**. O ilo indexuimos jekhe bare folderiskoro šaj leol varesave minuturi. Ťire fajlură si samo ginde, ni kana ladne.
3. **Rod, pale puč.** Putr **RAG-fetch**, rod jekh lav, markuin varesave fajlură thaj kerr jekh grupa. Pale putr **RAG-CARTA**, ašav **Summarize** thaj kliknin pe **Run**. Si te na si instalimo ni jekh model AI? Markuin **Offline mode (no model)** thaj probuin sa jekh.

Kamel o terminalo? Sa o ađaleste trin pasuri:

```bash
cartacolibri start                 # step 1 - leave this window open (use a second one for the rest)
cartacolibri add ~/Documents       # step 2
cartacolibri group set Demo ~/Documents
cartacolibri summarize "main points" --group Demo --mock   # step 3 - --mock = no AI model needed
```

## So kerel

- **Library** — sa o lokalo dokumento, lesko than; thov vaj lel avri folderură, ladin fajlură, dikh len, thaj sar kames pharuv o tekst OCR.
- **RAG-fetch** — indexo kompleto a tekstoskoro ande stilo DocFetcher, inkrementalo (lava, “frazi”, prefikso*, AND/OR/NOT, filtri pe tipo, mereto thaj than) thaj **grupi** e fajluronge so šaj ker kinen len palpale.
- **RAG-CARTA** — trin lokale buća pe jekh grupa: **summarize** (rezumato), **extract** (tabela vaj JSON, “NOT FOUND” ando than e gindiskoro), **synthesize** (temi, jekhutne punktură, kontradikcii). Sa o gindalo ćićinel [S1], [S2]… thaj sikavel e izvoră peske.
- **Privato katar o kerdipe** — ni cloud, ni telemetria; e originalură si samo ginde. 27 čhiba: EN, RO, FR, IT, ES, PT, DE, HU, UK, TR, CRH, RU, SR, SK, BG, HR, EL, YI, CS, PL, HY, RUE, SQ, MK, RMY, EO, LA.
- **web-grab** — jekh cikno browseri ande Rust (clean-room) save tabură save džanel ťiri bibliotek'a: jekh bedžo kana e pagina si ladni dija (thaj kana ašilo ćhindo), dokumentură save si pašes e pagina dok dikhes, ladipe jekhe klikosa, puči pe ťiro lokalo Colibrì palal jekh pagina — vaj pe sa e putrde taburi, save ćićinena. Jekh komanda thaj jekh bookmarklet si pale aver browseră. Taj: 🖍 highlighturi ladne e pagina, 👁 paginî dikhle e diff-esa so ćhindilo (`cartacolibri webwatch`), jekh HTML snapshot sako ladipe, jekh istorikoo so šaj rodes les, kana kames (`cartacolibri history on`), 🗂📝📊 rezumato vaj extractia pe taburi, thaj `?question` ando adresa te puces ti sa bibliotek'a.

## Putere zurale

- **Find** — jekh bara progresiake dok indexil; “dikhljan…?” pe greșală, e čipură sugestiake kana ništo na si; duplikaturi ginde, thaj jekh sasto motiv pale sako fajlo ćhivdo pașal. Ťip e filtri ando čuti (`ext:pdf`, `path:`, `size:>1mb`, datură `after:`/`before:`, `re:` regularé expresii), markuin **Smart search** te thos pașale lava, thaj dikh kozom hituri si pale sako tipo fajliskoro.
- **Organize** — taguri, jekh stelă thaj jekh privato notă pe sako dokumento; ašen pale indexuipe. Dikh pašutne dokumentură, so putrdan nakhli, thaj so putrdan maj but, thaj ladin rodiba sar inteligentne kolekcii.
- **14 buća** — compare, timeline, glossary, outline, actions, FAQ, flashcards, quiz, translate, explain, contradictions, thaj summarize, extract thaj synthesize. Markuin **verify citations** te markines e propozicie save e izvoră na ćićinen len, thaj ašav i čhib e gindiskiri.
- **Chat** — puč maj dur puči ande sa ťiri bibliotek'a vaj ande jekh grupa. E gindalură ćićinen e izvoră peske, vaj phenen sasto “na si arakhlo ande ťire dokumentură” ando than te gindinen. Sako gindalo sikavel jekh skoro **Grounding** thaj markinel e propozicie vaj e numere save e izvoră na ćićinen len. Markuin “Each question on its own” te na ovel memoria, vaj limitin e dokumentură pe jekh perioda.
- **Share and safeguard** — export jekh grupa, tag vaj rodiba sar Markdown, CSV, JSON vaj zip, e ćićinipesa; jekh Stats view e grafikurenca thaj jekh timeline; jekh Backup ando jekh fajlo e checksumenca; Check/Repair pale index.
- **Bring things in** — import e bookmarkură katar browseri, jekh folderi Obsidian, Zotero/BibTeX, CSV katar Pocket/Raindrop vaj exportură katar Evernote, thaj ples feedură RSS/Atom (OPML andre thaj avri): ovel notură so šaj rodes len. Email, kalendari, subtitluri thaj notebooks si indexuime sa.
- **Insight** — “Conflicts” (i ista propozicia, aver numero vaj data), “Topic map” (bubble), “What's new” katar jekh data, “Compare 2” dokumentură, “Names & numbers” (emailură, linkură, sumi, datură, telefonură), “Dossier” pe jekh nav, thaj “Fact-check my text” pe ťiri bibliotek'a.
- **Automate and connect** — `digest` pale kerel jekh ladno rodipe thaj sikavel samo so si nevo (repeat, append ando jekh fajlo, summarize, vaj ladin jekh fajlo email); `mcp` mukel avre aplikacie AI te rodel, te ginel, te puchel, te kerel fact-check thaj te rodel dossierură ande ťiri bibliotek'a, samo ginipe.
- **Copies and dates** — “Duplicates” (dokumentură so si kopie vaj paše kopie, e kozom si pašes jekh averesa) thaj “Chronology” (sako propozicia e datasa ande rig e vaxtosko).

## Nevo ande 0.2.0-alpha.13

- **Xandiripe: e pagini kalli, ćhivde ando kopilo thaj e linii si maj šukar ginde** — Jekh pagina fotografimi ando pašlipe si ćhivdi sasto, e linii e notebookoske si lende avri, thaj e măsa thaj e kenarură bosh si ćhinde, te ovel o xandiripe sa o foto. Te e prima rindi na ginjol sar čhib, e pagina si probuime ćhidi pe jekh štarto, jekh jumătate thaj trin štarturi, thaj o maj šukar than si ašado: jekh foto lino ando rig vaj jekh scan ćhivdo ando kopilo na ale palpale sar ćindipe. E pagini bară si ćhinde maškar e rânduri e tekstoskere, ni ando jekh, thaj e ginipe sako rindake si sa pe peste, vaj jekh bari pagina si dikhli rând pal rând. E nava katar `handwriting-words.txt` si ćhivde palpale ande ťiri ortografia kana o ginipe ćhinelas len bi diakritike vaj jekh litera pharuvde, e ș thaj ț romane ale sa e virgulasa (ni kana cedilla), e vorbe e modeloskere, e repetipe bi agor thaj e karakterură na dikhle si ladne avri, thaj o prompt dživdel akana o skripto thaj e purani ortografia e čhibako (Kurrent pale nemcika, e purane romane). Pale o maj bun ginipe ašav `COLI_HANDWRITING_QUALITY=max`: jekh trito ginipe, e kontrasto baro, sako e trin puchlo averčhand (litera pal litera, e cifre thaj datură angle), thaj jekh votuipe.

## Nevo katar 0.2.0-alpha.3 dži ke alpha.12

- **Filtri ando čuti e rodibasko** — Ťip `ext:pdf`, `path:contracts`, `size:>1mb`, `after:2025-01`, `before:2025-06-30` vaj `re:INV-\d+` (regularé expresia) paše ťire lava thaj e rezultati ašen maj cike. Kerena bući ande pagina web, ande komanda thaj pe API.
- **Smart search** — Markuin “Smart search” thaj ťiro lokalo AI thovel varesave sinonime thaj pašutne lava (sar jekh OR sasto, te e exacte rezultati ašen angle). E lava thovde si sikade tele katar i čuti. Bi motoreski ka dikhes o normalo rodipe.
- **Chat e jekha pučiba** — Markuin “Each question on its own” thaj o chat bisterel e purane pučiba: sako gindalo avel samo katar ťire dokumentură, e izvorenca.
- **Jekh server MCP pale avre aplikacie AI** — `cartacolibri mcp` mukel avre aplikacie AI te rodel ande ťiri bibliotek'a, te ginel jekh dokumento thaj te pučel pe lesko Model Context Protocol. Si samo ginipe, kerel bući pe ťiro kompjuteri thaj ale samo ke e dokumentură save o rodipe ađukerda len.
- **Jekh digest pale so si nevo** — `cartacolibri digest NAME` pale kerel jekh ladno rodipe thaj sikavel samo e dokumentură save aven katar i palutni data. Thov `--every 60` te repetines sako sati, `--out report.md` te thos ando jekh fajlo thaj `--summarize` te lel jekh cikno rezumato katar ťiro lokalo AI.
- **Džan dži kaj te pačas jekh gindalo** — Sako gindalo ando chat sikavel akana jekh skoro “Grounding”: kozom katar sako propozicia si čače arakhlo ande e izvoră save ćićinel len, e propozicie te dikhes dui var thaj e numere save si ni ando jekh izvoro.
- **Compare dui dokumentură, thaj dikh sako nav thaj sako numero** — Markuin dui dokumentură thaj thab “Compare 2” te dikhes, propozicia pal propozicia, so si averčhand maškar duj versii. “Names & numbers” sikavel sako email, link, suma love, data thaj numero telefonosko ande ťiri bibliotek'a, thaj kaj si. Ando rând komandako: `compare` thaj `entities`.
- **Arakh kontradikcii, dikh i harta e temendi, ladin so ašilo averčhand** — “Conflicts” sikavel propozicie ande averčhande dokumentură save si jekh avereha maj ćhuča jekh numero vaj jekh data (500 vs 550). “Topic map” grupil ťire dokumentură pal so si pe lende. “What's new” sikavel so ašilo averčhand katar jekh data. Ando rând komandako: `conflicts`, `topics`, `changes --since`.
- **Fact-check ťiro tekst pe ťiri bibliotek'a** — Ćhiv jekh draft ande “Fact-check my text” thaj sako propozicia si markime sar suportime, partial suportime, numere averčhande vaj na arakhli, e maj šukar dokazesa katar ťire dokumentură. “Dossier” kidel sa so phenel ťiri bibliotek'a pe jekh nav vaj jekh termino, e datură thaj e sumi peske. E avre aplikacie AI lena duj katar o server MCP.
- **Puč pe jekh perioda, thaj le digestură sar fajlo email** — Ando chat ašav “Documents from … to …” thaj o gindalo avel samo katar e dokumentură averčhande ande kodi perioda (CLI: `chat --since --until`). I harta e temendi si akana jekh dikhipe e bubblenca save šaj klikines. `digest --mail-to you@example.org` ladel sako raporto sar fajlo email ando folderi e outbox-eskoro; thov `--sendmail` te del les ando programa email ťire kompjuteriskoro. Ništo aver na džal avri katar ťiro kompjuteri.
- **Ladin e servicie chat save džanes len, thaj compare len** — `cartacolibri providers` sikavel Ollama, LM Studio, Mistral, OpenAI, Gemini, Cohere, NVIDIA, Claude thaj Meta; `--provider NAME:MODEL` lel jekh pe chat thaj pe buća, thaj `versus` puchel maj but len i ista pučiba pe e iste pasaje. Servicie cloud trebun `--allow-cloud` thaj jekh čhavo, sebe ťire pasaje si bičhade lenge.
- **Istorikoo chat-esko, thaj jekh buton ke browseri web-grab** — Tele katar chat si akana jekh lista ťire purane vorbi: rod ande lende, putr jekh te ginel les thaj te ašes kaj sijan, ćhin jekh vaj sa. Si ladne samo ande ťiro browseri. Ande “Bring things in” jekh nevo buton putrel o browseri web-grab pe i ista bibliotek'a. Šaj ladines sa o istorikoo sar jekh fajlo thaj te ladines les palpale; si o isto formato putrdo save Colibri Companion lel les ([docs/CHAT-HISTORY.md](../CHAT-HISTORY.md)).
- **OCR e LegatorOCR-esa, “Delete selected”, motivură ginde sar vakeripe** — Scanură thaj fotură šaj ginon akana prin LegatorOCR, o isto programa save Colibri Companion lel les (tesseract kerel buća sa jekh). Jekh nevo buton “Delete selected”, `cartacolibri forget` thaj jekh ✕ paše e fajlură ćhivde pașal lel len avri katar i bibliotek'a pale sa, bi te aćhel pe lende. E motivură ando so jekh fajlo si ćhivdo pașal sikaven pe akana ande ťiri čhib, thaj o limit e mereskoro 80 MB šaj bargjol e CARTACOLIBRI_MAX_FILE_MB.
- **Arakh kopie, thaj ginin ťiri bibliotek'a sar jekh timeline** — “Duplicates” sikavel dokumentură save si kopie vaj paše kopie jekh averesa, e kozom si pašes jekh averesa. “Chronology” ćhivel sako propozicia e datasa katar ťiri bibliotek'a ande rig e vaxtosko, e dokumentosa katar ale. Ando rând komandako: `dupes`, `chronology`.
- **Rod pal o gindipe, mesur ťiro rodipe, maj but formati** — `embed` kerel o rodipe pal o gindipe e embedding modelosa katar ťiro lokalo motoris; `search --mode hybrid` arakhel pale teksturi save lena aver lava sar ťiri pučiba, thaj `eval` mesurel kozom šukar arakhel sako mod so ašaves. Nevo formati: tar thaj tar.gz, tabeli thaj slajduri OpenDocument, fajlură Office e macrosa, thaj e purane doc, xls thaj ppt prin antiword, catdoc vaj LibreOffice. Sa e instrumentură e bibliotek'aske (nava thaj numere, kopie, kontradikcii, temi) gele katar minuturi tele katar jekh sekunda pe 20 000 dokumentură, thaj e filtri dikhen akana i sasti bibliotek'a.
- **Butoane save phenen e čačipe, thaj ni maj 10 minuturi dži ke ćhinipe** — “Open the web-grab browser” dikhel akana kaj o browseri putrdilo čače thaj, te na, sikavel e motivo so dija. Jekh nevo buton “Open LegatorOCR” paše e opcie OCR putrel o prozoro LegatorOCR. Jekh bari buti vaj chat (jekh bară model pe jekh bari grupa šaj leol but minuturi) na si ni maj ćhindo katar i pagina pale 10 minuturi e “The operation was aborted”: ginel samo o limit e motoreskoro, thaj jekh timer sikavel kozom vaxt si so kerel buća.
- **LegatorOCR arakhel peskoro drom, thaj ginel e bare scanură sasti** — CartaColibri rodel akana LegatorOCR paše pe peste, ande jekh folderi `App` thaj ande e folderură e jekhe download phutrdo, thaj dikhel jekh kopia so thos bi te startuines palpale. E bare scanură JPG na si ni ćhinde ande duj, te na našel ni jekh rând, thaj e PDF-ură scanuime si ginde e OCR sa kana si instalimo poppler. “Open LegatorOCR” kerel sa jekh folderi `from-legatorocr` save si e bibliotek'aki: ladin odori jekh PDF vaj tekst thaj ale ande bibliotek'a ke o aver indexuipe.
- **Ladin katar LegatorOCR dojekhe ande ťiri bibliotek'a** — Kana LegatorOCR si putrdo katar CartaColibri, lesko meniu File del akana “Save PDF to the CartaColibri library”. O PDF džal ando folderi `from-legatorocr` e bibliotek'aki bi dialog e fajlosko (jekh nav so si dija ćhivel -2, -3, … te na ovel ništo pharuvdo) thaj si indexuimo e averenca. Kado kamel jekh build LegatorOCR save si lesko nevo punkto e meniuske; e purane kerena buća sa jekh, tu ladines pe than e vastesa.
- **Sortuin e bibliotek'a thaj e rezultati pal sako kolona** — Kliknin pe jekh antet e kolonake ande lista e bibliotek'aki vaj ande e rezultati e rodibasko te sortines: nav A dži ke Z, tipo, mereto (o maj baro angle) vaj than. O dujto klik pharuvel o rând, o trito ladel pale o purano rând (pale e rezultati: pal relevanca). I ćhiv ando antet sikavel e rig, e anteturi kerena buća e klaviatura (Tab, pale Enter vaj Space) thaj e ekranură ginitorură phenen o rând.
- **So ladel LegatorOCR ola ale ande bibliotek'a korkoro, thaj šaj pharuves o nav e dokumentură** — E fajlură ladne katar LegatorOCR ando folderi `from-legatorocr` e bibliotek'ako si akana lende korkoro: ande varesave sekunde pale so o fajlo si kompleto, si indexuimo thaj dikhel pe ande lista, thaj jekh mesaj phenel kozom ale. Na trebul te thabes “Update index”. Jekh nevo buton Rename paše o Delete selected pharuvel o nav e fajloskoro korkoro ando peskoro folderi (o extension ašel, jekh nav lino si na ladino) thaj o dokumento ande bibliotek'a thaj sako grupa so ćhivel les džan pal leste, te na ovel ništo indexuimo palpale.
- **Ginin e lila e vastesa ćhinde thaj ašav samo e ćhimbi** — Putrav “Read handwriting” (ando panelo ando rig, vaj `--handwriting`, vaj `CARTACOLIBRI_HANDWRITING=1`) thaj e fotură vaj scanură e lilenge ćhinde e vastesa si bičhade ke ťiro korkoro motoris AI, so dikhel e foto thaj ćhinel o tekst tele; kodo tekst si indexuimo thaj šaj rodes les sar sako dokumento. Te o model na dikhel e foturen, si lino o OCR normalo. Jekh nevi buti, Letters: events only (`cartacolibri task letters`), ćhinel pale jekh rezumato save ašavel samo so ćhinilo — kon, so, kana, kaj — thaj mukhel avri e dojenă, e simțiri thaj e gindi; jekh lav so o model na šajindas te ginel ašel [illegible] thaj na si ni kana gindino. O model si o angluno save ťiro motoris sikavel les, vaj `COLI_VISION_MODEL`. Te ginel sa o maj šukar, e foto si ćhivdi sasti angle thaj e savsurură ćhivde ekal, e pagini bară si ćhinde ande bucăță save si pe jekh averestar, sako pagina si ginđi duj var (maj šukar thaj sima) thaj e duj ginipe si compare lav pal lav; e lava e doubtosa si markime [?word], thaj e nava, e numere thaj e datură na si ni kana gindine. O maj šukar model vision save ťiro motoris sikavel les si ašado korkoro, jekh lista e navengiri thaj e thanengiri ande `handwriting-words.txt` (jekh sako rând, ando folderi e datură CartaColibri) zuravel o model te ćhinel len šukar, `COLI_HANDWRITING_LANG` phenel les i čhib, thaj sako ginipe si ladno te na ginel pe jekh pagina duj var. TIFF thaj BMP kerena buća sa. `COLI_HANDWRITING_QUALITY=fast` del e grijo pale zoral. E foti džan samo ke jekh motoris pe kado kompjuteri vaj ande ťiri lokali rețea (averthe kamel `COLI_ALLOW_CLOUD=1`), jekh pagina bosh na si ni kana bičhadi ke o model, thaj jekh pagina so našti ando maškar džal maj dur kaj ašilo.

## Nevo ande 0.2.0-alpha.2

- **O drom e motoreskoro kerel buća** — `http://127.0.0.1:8000` thaj `http://127.0.0.1:8000/v1` si duj šukar. CartaColibri ginel i lista e modelendi katar `/v1/models`, ašavel korkoro o model ladno thaj na kamel maj but jekh pagina `/health`. Kado dromarel o mesaj “AI engine not running (404)”.
- **Arakhel korkoro ťiro AI** — CartaColibri rodel jekh motoris so kerel buća pe kado kompjuteri: e settinguri katar Colibri Companion, jekh fajlo discovery, pale e portură lokale sar si (8000, 8080, 11434, 1234, 8001, 5000). Si probuime samo e adresi loopback. Putr ⚙ te dikhes so si arakhlo, vaj thab “Start Colibri Companion”.
- **Status ando dživdo thaj zoralipe** — O antet sikavel o model so kerel buća thaj te si arakhlo korkoro, ladino pale sako varesave sekunde. Tele katar sako gindalo dikhes e tokenură nakhle thaj e zoralipe; pašal 3 tokenură/s lines jekh ćhiv te ašes jekh maj cikno model. E kerele si bičhade ke motoris jekh jekhestar.
- **Paginî web katar o dialog andre** — Ande “Bring things in” e feedură e xabaren ćhidine than ke web-grab: ćhiv jekh adresa thaj ladin e pagina sar jekh fajlo HTML vaj MHTML sasto ande ťiri bibliotek'a. E feedură si odori, ćhivde ande jekh rig.
- **Trin butoane ando browseri web-grab** — “Save to folder” ašavel e kopia e tekstoskiri ande ťiri bibliotek'a, “Grab website HTML” ladel e pagina (Shift+klik pale MHTML), “PDF” printil les ando PDF. O PDF si ćhuč pe Linux; pe Windows thaj macOS putrel o dialog e printipeskoro thaj ašes “Save as PDF”.
- **Pagini ladne si rodine** — Fajlură `.mhtml` thaj `.html` si indexuime e čačo set e karakterengoro, te jekh pagina ladni arakhel pe sar sako dokumento. Bucătă e paginake save si pe adresi privato na si ni kana ladne vaj linkuime.

## Startuipe lokalo

Kerr les (vaj lel o portabilo zip) thaj startuin i lokali pagina. Pale e buća AI startuin sa o motoris Colibrì e jekh model so ašel ande ťiri RAM (dikh lesko dokumento):

```bash
git clone https://github.com/chiuta/CartaColibri
cd CartaColibri
cargo build --release                       # Rust 1.90+, or use the portable zip
./target/release/cartacolibri serve         # then open http://127.0.0.1:8765/
coli web --model ~/colibri-models/<model>   # Colibrì engine, only for the AI tasks
```

Vaj lel i komanda, bi model te probuines (`--mock` si jekh palpale offline):

```bash
cartacolibri add ~/Documents
cartacolibri search "contract*" --ext pdf,docx
cartacolibri group set Contracts ~/Documents/contracts
cartacolibri synthesize "payment terms" --group Contracts --save --mock
cartacolibri grab https://example.org/article      # web-grab (command line)
cartacolibri-browser https://example.org           # web-grab (browser)
```

## Maj but komandi

| Komanda | So kerel |
|---|---|
| `start [--folder F] [--port N] [--no-open] [--no-serve]` | Start e vodimasa: ašavel jekh folderi, indexil les, putrel e pagina web. |
| `doctor` | Dikhel o motoris, o OCR, e instrumentură PDF, o disko thaj o port, thaj phenel e čačo remedio pale sako problema. |
| `add FOLDER`, `remove FOLDER`, `folders`, `index [FOLDER]`, `problems` | Registril vaj bisterel jekh folderi (e fajlură na ȟi ginon ladne), ćhivel i lista e folderengiri, indexil palpale, thaj ćhivel i lista e fajlurengiri save našti ginon. |
| `watch [--interval S]` | Ašavel o index nevo: skanil e folderură palpale sako S sekunde. |
| `search QUERY [--ext pdf,txt] [--min-kb N] [--max-kb N] [--path P] [--group G] [--mode bm25\|semantic\|hybrid] [--json]` | Rodel ande bibliotek'a. Lava, "frazi", prefikso*, AND/OR/NOT, thaj filtri direkt ando rodipe: `ext:pdf` `path:contracts` `size:>1mb` `after:2025-01` `before:2025-06-30` `re:INV-\d+`. |
| `list [--group G] [--json]`, `group set/list/show/rm/from-search` | Ćhivel i lista e dokumentengiri; e grupi si e dokumentură save si peske nava, save šaj rodes vaj puces pe lende. |
| `summarize`, `extract`, `synthesize` (e iste opcii sar `task`, e `--fields`) | Shortcuturi pale e trin bare buća: rezumato pe sako dokumento, extract e fieldură, vaj jekh gindalo katar maj but. |
| `grab URL`, `bookmarklet` | Ladel jekh pagina web ande bibliotek'a (HTML, MHTML vaj PDF); o bookmarklet kerel les katar sako browseri. |
| `serve [--port N] [--url ENGINE]` | Startuil i pagina web pe kado kompjuteri (http://127.0.0.1:PORT). |
| `completions bash\|zsh\|fish\|powershell`, `import-json FILE` | Printil jekh skripto tab-completion pale ťiro shell; import palpale taguri, stelă, notură thaj grupi exportime sar JSON. |
| `task NAME [request] --group G \| --tag T \| --query Q [--mock] [--verify] [--lang xx] [--save md\|html\|txt]` | e 14 buća (compare, timeline, glossary, outline, actions, faq, flashcards, quiz, translate, explain, contradictions, summarize, extract, synthesize); `--verify` markinel e propozicie save o `[S#]` e tekstosko na ćićinel len |
| `chat [--group G] [--since DATE] [--until DATE] [--lang xx] [--fallback]` | puči maj but var pe ťiri bibliotek'a; e gindalură si ćićinime, vaj phenen “na si arakhlo ande ťire dokumentură” |
| `tag add/rm/list/show`, `star [--off]`, `note` | ťiri korkori organizacia, ašel pale indexuipe |
| `saved add/list/run/rm` | rodiba ladne / inteligentne kolekcii |
| `recent`, `related PATH` | so putrdan nakhli; dokumentură pašutne |
| `export [--saved NAME] --format md\|csv\|json\|zip` | del jekh grupa, tag vaj rodipe ladno e ćićinipesa |
| `backup OUT [--index]`, `backup-check ZIP`, `restore ZIP` | backup ando jekh fajlo e checksumenca; dikh les; ćhiv les palpale |
| `verify [--repair]` | dikhel o index; e `--repair` kerel les palpale katar ťire fajlură |
| `stats`, `timeline` | numere pe ťiri bibliotek'a; dokumentură pe masek |
| `import PATH` | bookmarkură `.html`, folderi Obsidian, `.bib`, `.csv` Pocket/Raindrop, `.enex` Evernote |
| `feeds add/list/rm/poll`, `feeds opml-import/opml-export` | abonamenturi RSS/Atom ladne sar notură |
| `webwatch`, `history` | paginî web dikhle e diff-esa; istorikoo e browsingosko kana kames |
| `forget PATH… \| --list \| --undo PATH…` | Lel e fajlură avri katar i bibliotek'a pale sa (sar “Delete selected” ande pagina web): e fajlură korkore na ȟi ginon ladne thaj jekh indexuipe palpale na anel len palpale. `--list` sikavel len, `--undo` mukel len te aven palpale. |
| `providers [--json]` | Ćhivel i lista e serviciengiri chat save šaj ladines len (Ollama, LM Studio, Mistral, OpenAI, Gemini, Cohere, NVIDIA, Claude, Meta) thaj save si gata. Lel jekh e `--provider NAME[:MODEL]` pe `chat`, `task`, `summarize`…; e cloud kamen sa `--allow-cloud` thaj jekh čhavo, sebe ťire pasaje si bičhade lenge. |
| `versus "QUESTION" [--providers mock,colibri,ollama:llama3.2,mistral:MODEL…] [--group G] [--lang xx] [--allow-cloud] [--json]` | Puchel maj but modele i ista pučiba pe e iste pasaje thaj compare len: vaxt, lungo, ćićinipe thaj kozom ćićinipe si dikhle bi suporto, pale sako gindalo. |
| `digest NAME [--every MIN] [--out FILE.md] [--summarize] [--all] [--mail-to ADDR [--sendmail]]` | Pale kerel jekh rodipe ladno thaj sikavel samo e dokumentură save si nevi katar i palutni data; repetil, thovel ando jekh fajlo, kerel rezumato e ťire lokale AI-esa, vaj ladel jekh fajlo email ando folderi outbox. |
| `entities [--kind email\|url\|money\|date\|phone] [--group G] [--json]` | Sako email, link, suma love, data thaj numero telefonosko so ťire dokumentură phenen len, e dokumentosa kaj si. |
| `compare A B [--json]` | Compare dui dokumentură propozicia pal propozicia: kozom si pašes jekh averesa thaj so si samo ande jekh (A thaj B si dromură vaj lengo agor). |
| `conflicts [--group G] [--json]` | Perechi propozicion ande averčhande dokumentură save si jekh avereha maj ćhuča jekh numero vaj jekh data (500 vs 550): kandidati pale te dikhes, na vakeripe. |
| `dupes [--group G] [--min 0.6] [--json]` | Arakhel dokumentură save si kopie vaj paše kopie jekh averesa (exportură, drafturi, o isto fajlo ladno duj var), e kozom si pašes thaj kozom katar o maj cikno si ando aver. |
| `chronology [--group G] [--limit N] [--json]` | Sako propozicia e datasa katar i bibliotek'a ande rig e vaxtosko, e dokumentosa katar ale (datură sar 2025-03-12, 12.03.2025 vaj 12/03/2025, o đes angle; vaj e nav e masekoro ande sako katar e 8 čhiba: 12 March 2025, 12 martie 2025). O numero e dokumentengoro pe masek si `timeline`. |
| `embed [--embed-model M] [--batch 32] [--limit N] [--reset] [--mock] [--json]` | Kerel o rodipe pal o gindipe: o model embedding katar ťiro lokalo motoris ćhivel sako pasaj ande jekh vektori ladno ande o korkoro index e bibliotek'ako. Inkrementalo (samo e pasaje nevo vaj averčhande), startuime palpale (`--limit`), thaj ništo na džal avri katar ťiro kompjuteri. Pale `search --mode semantic` vaj `--mode hybrid` (lava thaj gindipe jekhe) arakhel teksturi save lena aver lava sar ťiri pučiba. |
| `eval FILE [--modes bm25,semantic,hybrid] [--json]` | Mesurel kozom šukar o rodipe arakhel so ašaves. FILE si jekh pučiba pe rând e fajlură save ašaves (`question<TAB>file1,file2`) vaj si JSON (`[{"q": "...", "expect": ["lease.txt"]}]`). Printil hit@1, hit@5, hit@10 thaj MRR pe sako mod, thaj e pučiba na arakhle. |
| `topics [--json]` | Grupil e dokumentură pal so si pe lende (e lava lengere maj bară). |
| `dossier TERM [--json]` | Sa so phenel i bibliotek'a pe jekh nav vaj termino: pasaje pe dokumento, thaj e datură thaj e sumi arakhle ande lende. |
| `changes --since DATE [--json]` | Dokumentură averčhande katar jekh data (YYYY, YYYY-MM vaj YYYY-MM-DD), o maj nevo angle. |
| `factcheck FILE\|- [--json]` | Dikhel jekh tekst ťiro pe i bibliotek'a: sako propozicia si markimi sar suportimi, partial, numere averčhande vaj na arakhli, e maj šukar dokazesa. |
| `mcp [--url ENGINE] [--mock]` | Server MCP pe stdio te šaj e avre aplikacie AI te rodel, te ginel, te puchel, te kerel fact-check thaj te rodel dossierură ande ťiri bibliotek'a (samo ginipe). |

## Sar si jekhetane

Nivelo 0 — ťire folderură (samo ginipe) → RAG-fetch — index, rodipe, grupi → RAG-CARTA — buća AI prin o motoris Colibrì.

## Pučiba so si pučle but var

**So si “lokalo”?**  
Sa kerel buća pe ťiro korkoro kompjuteri: i pagina, o index e rodibasko thaj o model AI. Kerel buća ni kana o kablo e rețeaskoro si ćhidino avri. O jekh excepcia si web-grab, save anel e paginî web save puces les.

**Si bičhade ťire datură varekaj?**  
Na. Ni cloud, ni konto, ni telemetria thaj ni analitika. O jekh trafiko so džal avri katar ťiro kompjuteri si e paginî web save puces web-grab te anel len. E detaliură si ande “Privato thaj siguranca”.

**Colibrì na kerel buća. Šaj lav les sa jekh?**  
Va. I Library thaj o rodipe na kamen ni kana model. Pale summarize, extract thaj synthesize, markuin **Offline mode (no model)** (`--mock` ando rând komandako): lines jekh gindalo sasto kerdo katar ťire fajlură, e ćićinipesa, bi lava čače AI. Pale gindalură čače startuin o motoris Colibrì.

**So si Colibrì, thaj kamel les?**  
[Colibrì](https://github.com/JustVugg/colibri) si jekh motoris lokalo averčhando so kerel buća o model e čhibako. Kamel les samo pale e gindalură AI. Ašav jekh model save fajlo si maj cikno sar ťiri RAM so si ćhuči, thaj startuin jekh cikno. Dikh e dokumentură katar Colibrì korkoro.

**Save fajlură šaj ginel?**  
Tekst thaj notură (txt, md, rst, log, csv, json, yaml, html, rtf), PDF, Word, OpenDocument, PowerPoint thaj Excel fajlură (docx, odt, pptx, xlsx), epub, thaj, e OCR putrdo, imaginură thaj PDF scanuime. Sa email (eml, mbox), kalendari thaj kontaktură (ics, vcf), arhive zip, tar thaj tar.gz, tabeli thaj slajduri OpenDocument (ods, odp), thaj e purane fajlură doc, xls thaj ppt kana si instalimo antiword, catdoc vaj LibreOffice.

**Thaj e scanură thaj e fotură e dokumentengere?**  
Putr o OCR (`--ocr`, vaj `CARTACOLIBRI_OCR=1`). Kamel `tesseract` instalimo pe ťiro kompjuteri, thaj `pdftoppm` pale PDF scanuime. I pagina phenel kana tesseract našti si.

**Sar nevoines?**  
Versia portabili: ladin o nevo zip thaj phutr les. Katar o kod: `git pull`, pale `cargo build --release`. Ťire datură ande `~/.cartacolibri` ašen kaj si, thaj o index nevoil korkoro, samo pale so averčhando.

**Sar lav avri sa?**  
Ćhin o folderi e programako, pale ćhin o folderi e starea `~/.cartacolibri` (vaj kaj arăta `CARTACOLIBRI_HOME`). Kado si sa: ťire korkore dokumentură na si ni kana ginde ladne.

**Si varesavo specialo pe Windows vaj macOS?**  
O zip portabilo si pale duj, ale Linux si o maj šukar probuimo. O browseri web-grab si kerdo ando CI pale Windows thaj macOS thaj na si ni kana startuimo e vastesa odori. Windows kamel o runtime WebView2 pale leste. Te ťiro sistemo puchel tut te konfirmines o putripe jekhe programake ladnes, konfirmin samo te lijan les katar i pagina e projektoski.

**Sebe “alpha”?**  
Sebe si terno: o centro kerel buća thaj si probuime, ale na pe sako sistemo, thaj e kontrole automatike pe GitHub na si ješi verifikuime. Ašar pe te ovel durimata, thaj phen amen pe lende.

**Šaj rodel pal o gindipe, na samo pal e lava?**  
Va, kana kames. Startuin `cartacolibri embed` jekh var: o model embedding katar ťiro lokalo motoris ćhivel sako pasaj ande numere, ladne ande ťiro korkoro fajlo index (palal samo e pasaje nevo vaj averčhande kerenpe palpale). Pale `search --mode hybrid` (vaj `semantic`) arakhel jekh tekst sa kana lel aver lava sar ťiri pučiba. Kamel jekh model embedding ando motoris (pale Ollama: `ollama pull nomic-embed-text`). Bi lesko o rodipe e lavenca kerel buća sar angle. `cartacolibri eval` mesurel kozom šukar arakhel sako mod so ašaves.

**So na šaj te kerel?**  
Na si lesko agenti save keren korkoro, ni rodipe pe web, ni konturi e userengere, ni aplikacia pe telefono thaj ni sync maškar kompjuterură. O rodipe e lavenca si exacto, ale e instrumentură insight (kontradikcii, duplicaturi, chronology, nava thaj numere) lena e regule pe lava thaj numere, na e haćaripe: sikaven so te dikhes, na si vakeripe. E gindalură si samo sar o model so startuines les lokal. E 8 prevodură na si dikhle katar e manuša save vakeren e čhiba korkoro, thaj o projekto si alpha. O posta ande .msg thaj .pst na si ginđi (exportuin la ando .eml vaj .mbox), thaj o audio thaj o video na si transkribuime.

**Sar ašen e taguri, e stelă thaj e notură pale indexuipe?**  
Na si ladne ando index e rodibasko. Dživen ande jekh cikno fajlo peskoro, `organize.json`, ande ťiro folderi `<home>`, phandle pe drom sako dokumentoske. Te **Update index**, jekh indexuipe sasto thaj sa **Check/Repair** (so kerel o index palpale) na ćhuven len. Te pharuves o nav vaj ćhives jekh fajlo averthe, ginel pe sar nevo dokumento, te e taguri ašen pe purano drom.

**Sar kerav backup thaj ladav palpale?**  
Putr **Stats** thaj thab **Download a backup** (markuin i čuti te ćhives sa o index) vaj startuin `cartacolibri backup my.zip`. Si jekh zip e checksumenca, so ašavel ťire taguri, notură, grupi, rodiba ladne thaj notură importime, ni kana ťire originale dokumentură. `cartacolibri backup-check my.zip` probuil les, thaj `cartacolibri restore my.zip` ćhivel sa palpale. Ašav o zip varekaj averthe sar kado kompjuteri.

**Sar importil bookmarkură, Obsidian vaj Zotero?**  
Kliknin pe **Bring things in** ande Library, vaj startuin `cartacolibri import PATH`. Haćarel jekh export e bookmarkurengoro katar browseri (`.html`), jekh folderi vault Obsidian, jekh fajlo Zotero/BibTeX `.bib`, fajlură `.csv` katar Pocket vaj Raindrop thaj exportură `.enex` katar Evernote. Sako element ovel jekh cikni notă ande ťiri bibliotek'a so šaj rodes la, taguines la thaj ćićines la. Ťire originalură si samo ginde.

**Sar kerenpe buća e feedură?**  
Ande **Bring things in → News feeds**, ćhiv jekh adresa RSS vaj Atom thaj thab **Subscribe**. Kana thabes **Check now** (vaj startuines `cartacolibri feeds poll`), e elementură nevo si ladne sar notură thaj indexuime, te šaj rodes ande lende thaj te puces pe lende. Ništo na kerel buća korkoro ando fundo. Šaj anes e abonamentură ťire thaj te lel len avri sar OPML.

**So kerel “verify citations”?**  
Palal so o AI del o gindalo, CartaColibri ginel palpale sako propozicia. Te jekh propozicia na si e ćićinipe `[S#]`, vaj o izvoro ćićinime čače na ašavel so phenel i propozicia, si markimi `[unsupported]`. Si jekh plasa lokalo e sigurancake, na si garancia: putr sa jekh o izvoro pale sa so si baro.

**Sebe jekh pagina web si refuzime?**  
web-grab anel samo e paginî publike. E adresi pe ťiro korkoro kompjuteri vaj ande ťiri rețea privati (`localhost`, `192.168.x.x`, `10.x.x.x` thaj avere sar lende) si refuzime, te jekh pagina web na šaj te phagel les te ginel ťire servicie interne. Te čače kames kado, sar pale ťiri intranet, startuin CartaColibri e `CARTACOLIBRI_GRAB_LOCAL=1`.

## Kana džal kuć sa kharabo

Angle probuin `cartacolibri doctor`: dikhel ťiro setup thaj phenel so te thos šukar.

| Simptoma | Šaj motiv | So te kerel |
|---|---|---|
| `cartacolibri: command not found` | O folderi e programako na si ando PATH. | Startuin les e sasto drom, sar `./target/release/cartacolibri`, vaj lel o launcher katar o zip portabilo. |
| I pagina na putrel pe `http://127.0.0.1:8765/` | I lokali pagina na kerel buća, vaj o port si lino. | Startuin `cartacolibri start`. Te o port si lino, startuin `cartacolibri serve --port 8766` thaj putr kodi adresa. |
| Na džanes so si ćhuča | Ništo ando setup si našti. | Startuin `cartacolibri doctor`: dikhel o setup thaj phenel so te thos šukar. |
| E buća AI phenen kaj na šaj ale ke Colibrì | O motoris Colibrì na kerel buća, vaj ašunel pe aver adresa (sar si `http://127.0.0.1:8000`). | Startuin les (`coli web --model ~/colibri-models/<model>`), vaj del lesko adresa e `--url`. Dok kado, markuin **Offline mode (no model)**. |
| E fajlură nevo na dikhen pe ando rodipe | O index na dikhla len ješi. | Kliknin pe **Update index**, vaj startuin `cartacolibri index`. `cartacolibri watch` ašavel les nevo korkoro. |
| Varesave fajlură si ando “Files skipped” | Si phagine, aračhle, na si suportime vaj si scanură. | Startuin `cartacolibri problems` te dikhes sebe. Pale scanură putr o OCR. |
| E scanură thaj e imaginură na den tekst | O OCR si phanglo, vaj `tesseract` na si instalimo. | Instalin `tesseract` (thaj `pdftoppm` pale PDF) thaj thov `--ocr`, vaj ašav `CARTACOLIBRI_OCR=1`. |
| O gindalo phenel NOT FOUND | E fajlură ašade na ašaven kodo. Kado si e kerdipesa: ni kana na gindinel. | Dikh kaj si ašadi i čačuni grupa, phen i pučiba averčhand, vaj thov e fajlură so nane ande i grupa. |
| O browseri web-grab na putrel | Jekh component e sistemosko si našti. | Linux: instalin `libwebkit2gtk-4.1`. Windows: instalin o runtime WebView2. Dok kado `cartacolibri grab URL` kerel buća bi leste. |
| Ťiro skripto korkoro lel `403 missing X-Colibri-UI header` | Kado si jekh kontrola sigurancake, na si greșală. | Bičhad o header `X-Colibri-UI: 1` e sako kerele ke `/carta/*`. |
| O index dikhel pe phagino: rezultati ćhute, fajlură našti, jekh greșală pe baza e datengiri | O fajlo index si phagino (sar jekh crash vaj jekh disko pherdo), vaj na si jekh e ťire folderurenca. | Putr **Stats**, thab **Check the index** thaj pale **Repair the index**, vaj startuin `cartacolibri verify --repair`. Kerel o index palpale katar ťire fajlură; ťire taguri, notură thaj grupi ašen. |
| Jekh fajlo si ćhivdo pașal sebe si “zeo ćikno” | O ginipe lija maj but sar o limit e vaxtosko (sar si 120 sekunde), pal pal jekh PDF baro vaj phagino vaj jekh scan but baro. | Barav o limit, sar `CARTACOLIBRI_EXTRACT_TIMEOUT=600`, pale **Update index**. Vaj ćhin / exportuin palpale o fajlo. O motiv si sikado tele katar “Files skipped”. |
| “AI engine not running … (404)” | I adresa sikavel varesoske so na si o motoris, vaj ni jekh model na si ladno. | Putr ⚙, thab “Find the engine” thaj ašav i adresa so sikavel; kerena buća sa `…:8000` sa `…:8000/v1`. Dikh kaj si ladno jekh model ande Colibri Companion. |

## Glosari e lavenca simple

- **Index** — Jekh katalogo e lavengoro andar ťire fajlură, ašado te leol o rodipe jekh akhar, ni te ginel sa palpale.
- **RAG** — “Retrieval-augmented generation”: angle arakh e pasaje e jekhe ande ťire fajlură, pale mukh o AI te del gindalo samo lendar.
- **Citation [S1]** — Jekh marka sar [S1] vaj [S2] ande jekh gindalo. Sikavel o fajlo-izvoro katar ale i propozicia, te šaj dikhes la.
- **Group** — Jekh lista e fajlurengiri (jekh projekto, jekh tema) so šaj rodes la vaj te puces pe late but var.
- **Gateway** — I cikni adresa web (sar si `http://127.0.0.1:8000`) prin save CartaColibri vakerel e motoriseja Colibrì.
- **Snapshot** — Jekh kopia HTML ladni e jekhe paginake, kerdi sako var kana ladines la e web-grab, te ašavel so phenelas ande kodi đes.
- **Watch** — Duj ćhuvdi: `cartacolibri watch` ašavel ťiro index nevo, thaj `cartacolibri webwatch` anel palpale e paginî save džas pal lende thaj sikavel so averčhando.

## Privato thaj siguranca

- **Kaj si ašade e ćhuvdi.** Sa so CartaColibri ćhinel dživel ande jekh folderi, `<home>`: sar si `~/.cartacolibri`, vaj o folderi ande `CARTACOLIBRI_HOME`. Andre: `index.sqlite` (o index e rodibasko), `groups.json`, `library/uploads/` (e fajlură so ladines), `outputs/` (e rezultati so ašavine te ladines), `snapshots/` thaj `web.json` (paginî web ladne), `highlights.json`, `watch.json`, `settings.json` thaj `clip.token` (jekh garavdo pale bookmarklet: na ces les).
- **Ťire originalură si samo ginde.** CartaColibri ginel ťire dokumentură thaj na pharuvel len, na ćhivel len averthe, thaj na ćhinel len ni kana.
- **I pagina si samo lokali.** O server ašunel samo pe `127.0.0.1`, te e avre kompjuteri ande ťiri rețea na šaj te ale ke lesko. Refuzil sa e kerele save adresa vaj orijina na si lokali.
- **O header `X-Colibri-UI`.** Sako kerele so kerel i pagina ke peskoro server si e kado header. Jekh pagina web so dikhes la ande aver tab na šaj te thol les, te na šaj te kerel ťiro browseri te ćhuvel i aplikacia lokali palal ťiro dumo.
- **Ništo na džal avri katar `127.0.0.1` ke e paginî save puces te anel len.** Ni telemetria, ni analitika, ni cloud. web-grab anel samo e adresi save del les (thaj e paginî save ašaves te dikhel len). I pagina e prezentaciake na ladel ni ništo katar aver servere.
- **O istorikoo si phanglo sar si.** O istorikoo e browserosko web-grab si samo te putres les (`cartacolibri history on`), ašel pe ťiro disko, thaj `cartacolibri history clear` ćhinel les.

## Čačo status

CartaColibri si software **alpha** (versia 0.2.0-alpha): kerel buća, ale ašar pe te ovel durimata thaj ašav backupură pale sa so si baro. Linux si o platformo maj šukar probuimo: o browseri web-grab si probuimo korkoro odori ande CI. Pe **Windows thaj macOS** o browseri si kerdo ando CI ale **na si ni kana startuimo e vastesa**. E kontrole automatike pe GitHub (CI) nakhen pe Linux, Windows thaj macOS. Ťire dokumentură si sigura ando duj dromă, sebe si samo ginde. Download-ură portabile pale Linux, Windows thaj macOS si pe pagina **Releases** katar GitHub (markime sar pre-release).

## Siguranca

Arakhlan jekh vulnerabilitate? Mangav tut te phenes la privat, sar si phendo ande [SECURITY.md](SECURITY.md); mangav tut te na putres angle jekh issue publiko. Sar lel pe o server (samo loopback, o header `X-Colibri-UI`, ni adresi privati ande web-grab, originalură samo ginde) si ćhindo ande [docs/threat-model.md](docs/threat-model.md).

## Licenca thaj mulatimata

CartaColibri si del avri e **licenca MIT**. Si jekh implementacia Rust clean-room: vakerel e motoriseja [Colibrì](https://github.com/JustVugg/colibri) (JustVugg, Apache-2.0) samo prin lesko gateway HTTP publiko thaj na si ni jekh kod katar leste. O index thaj o nivelo e rodibasko džal pal o kerdipe sikado ande manualo publiko katar DocFetcher; ni jekh kod katar DocFetcher na si lino. O browseri web-grab si kerdo pe webview e sistemosko e operatingosko thaj na si ni jekh kod katar Falkon.

**Alexandru-Ionuț Chiuță** · **Alexandru Dumbrava** (ko-autori)

## Maj but

[Dokumentacia sasti](docs/cartacolibri.md) · [Motoris Colibrì](https://github.com/JustVugg/colibri) · [Te del jekh vast](CONTRIBUTING.md) · [📄 Tutorial ilustrimo PDF](docs/cartacolibri/CartaColibri-Tutorial.en.pdf)

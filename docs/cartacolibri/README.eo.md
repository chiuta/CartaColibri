<p align="center"><img src="../../assets/cartacolibri-logo.png" width="320" alt="CartaColibri — Local AI Library"></p>

<p align="center"><b>Viaj dokumentoj, serĉeblaj kaj klarigitaj — 100 % lokaj.</b></p>

<p align="center"><a href="README.en.md">English</a> · <a href="README.ro.md">Română</a> · <a href="README.fr.md">Français</a> · <a href="README.it.md">Italiano</a> · <a href="README.es.md">Español</a> · <a href="README.pt.md">Português</a> · <a href="README.de.md">Deutsch</a> · <a href="README.hu.md">Magyar</a> · <a href="README.uk.md">Українська</a> · <a href="README.tr.md">Türkçe</a> · <a href="README.crh.md">Qırımtatarca</a> · <a href="README.ru.md">Русский</a> · <a href="README.sr.md">Српски</a> · <a href="README.sk.md">Slovenčina</a> · <a href="README.bg.md">Български</a> · <a href="README.hr.md">Hrvatski</a> · <a href="README.el.md">Ελληνικά</a> · <a href="README.yi.md">ייִדיש</a> · <a href="README.cs.md">Čeština</a> · <a href="README.pl.md">Polski</a> · <a href="README.hy.md">Հայերեն</a> · <a href="README.rue.md">Русиньскый</a> · <a href="README.sq.md">Shqip</a> · <a href="README.mk.md">Македонски</a> · <a href="README.rmy.md">Romani (Vlax)</a> · <b>Esperanto</b> · <a href="README.la.md">Latina</a></p>

CartaColibri estas loka AI-biblioteko konstruita sur la motoro Colibrì. Ĝi indeksas la dosierujojn, kiujn vi elektas, lasas vin serĉi en ili en momento, kaj poste petas lokan lingvomodelon resumi, ĉerpi datumojn el, aŭ sintezi grupojn de viaj dosieroj — ĉiam citante la fontdosieron. Nenio forlasas vian komputilon, kaj viaj originaloj neniam estas modifataj.

## Viaj unuaj 5 minutoj

Neniu sperto necesas. Tri paŝoj kaj vi serĉos kaj resumos viajn proprajn dosierojn.

1. **Startu ĝin.** Malpaku la portablan zip-on kaj lanĉu la startilon, aŭ tajpu `cartacolibri start` en terminalo. Via retumilo montras la lokan paĝon, `http://127.0.0.1:8765/`.
2. **Aldonu dosierujon.** Sur la paĝo malfermu **Biblioteko**, tajpu dosierujan vojon kiel `~/Documents` kaj alklaku **Aldoni dosierujon**. La unua indeksado de granda dosierujo povas daŭri kelkajn minutojn. Viaj dosieroj estas nur legataj, neniam ŝanĝataj.
3. **Serĉu, poste demandu.** Malfermu **RAG-fetch**, serĉu vorton, marku kelkajn dosierojn kaj kreu grupon. Poste malfermu **RAG-CARTA**, elektu **Resumi** kaj alklaku **Ruli**. Ankoraŭ neniu AI-modelo instalita? Marku **Senreta reĝimo (sen modelo)** kaj provu tamen.

Ĉu vi preferas la terminalon? La samaj tri paŝoj:

```bash
cartacolibri start                 # step 1 - leave this window open (use a second one for the rest)
cartacolibri add ~/Documents       # step 2
cartacolibri group set Demo ~/Documents
cartacolibri summarize "main points" --group Demo --mock   # step 3 - --mock = no AI model needed
```

## Kion ĝi faras

- **Biblioteko** — ĉiu loka dokumento kun sia loko; aldonu aŭ forigu dosierujojn, alŝutu dosierojn, rigardu ilin, laŭvole konservu OCR-tekston.
- **RAG-fetch** — inkrementa plentekst-indekso laŭ la stilo de DocFetcher (vortoj, “frazoj”, prefikso*, AND/OR/NOT, filtriloj laŭ tipo, grando, loko) kaj reuzeblaj **grupoj** de dosieroj.
- **RAG-CARTA** — tri lokaj taskoj super grupo: **resumi**, **ĉerpi** (tabelo aŭ JSON, “NOT FOUND” anstataŭ divenoj), **sintezi** (temoj, komunaj punktoj, kontraŭdiroj). Ĉiu respondo citas [S1], [S2]… kaj listigas siajn fontojn.
- **Privata laŭ dezajno** — neniu nubo, neniu telemetrio; originaloj estas nur legataj. 27 lingvoj: EN, RO, FR, IT, ES, PT, DE, HU, UK, TR, CRH, RU, SR, SK, BG, HR, EL, YI, CS, PL, HY, RUE, SQ, MK, RMY, EO, LA.
- **web-grab** — malgranda Rust-retumilo (clean-room) kun langetoj, kiu konas vian bibliotekon: insigno, kiam paĝo jam estas konservita (kaj kiam ĝi ŝanĝiĝis), rilataj dokumentoj dum vi retumas, konservo per unu alklako, demandoj al via loka Colibrì pri paĝo — aŭ tra ĉiuj malfermitaj langetoj, kun citaĵoj. Komando kaj legosigno kovras aliajn retumilojn. Ankaŭ: 🖍 emfazoj konservitaj kun la paĝo, 👁 observataj paĝoj kun diff de tio, kio ŝanĝiĝis (`cartacolibri webwatch`), HTML-momentkopio de ĉiu konservo, laŭvola serĉebla historio (`cartacolibri history on`), 🗂📝📊 resumi aŭ ĉerpi tra langetoj, kaj `?question` en la adresbreto por demandi vian tutan bibliotekon.

## Potencaj funkcioj

- **Find** — a live progress bar while indexing; “did you mean…?” for typos, with suggestion chips when nothing matches; duplicates listed, and a plain reason for every skipped file. Tajpu filtrilojn rekte en la kesto (`ext:pdf`, `path:`, `size:>1mb`, datoj `after:`/`before:`, regulaj esprimoj `re:`), marku **Inteligenta serĉo** por aldoni rilatajn vortojn, kaj vidu, kiom da trafoj havas ĉiu dosiertipo.
- **Organizi** — etikedoj, stelo kaj privata noto sur ĉiu dokumento; ili postvivas reindeksadon. Vidu rilatajn dokumentojn, kion vi malfermis lastatempe kaj plej ofte, kaj konservu serĉojn kiel inteligentajn kolektojn.
- **14 taskoj** — compare, timeline, glossary, outline, actions, FAQ, flashcards, quiz, translate, explain, contradictions, plus summarize, extract kaj synthesize. Marku **kontroli citaĵojn** por marki frazojn, kiujn la fontoj ne subtenas, kaj elektu la respondan lingvon.
- **Chat** — ask follow-up questions across your whole library or one group. Answers cite their sources, or honestly say “not found in your documents” instead of guessing. Ĉiu respondo montras **Fundamiĝon** kaj markas frazojn aŭ nombrojn, kiujn la fontoj ne subtenas. Marku “Ĉiu demando aparte” por neniu memoro, aŭ limigu la dokumentojn al tempodaŭro.
- **Dividi kaj gardi** — eksportu grupon, etikedon aŭ serĉon kiel Markdown, CSV, JSON aŭ zip, kun citaĵoj; Statistika vido kun diagramoj kaj templinio; unudosiera Sekurkopio kun kontrolsumoj; Kontroli/Ripari por la indekso.
- **Alporti aferojn** — enportu retumilajn legosignojn, dosierujon de Obsidian, Zotero/BibTeX, Pocket/Raindrop CSV aŭ Evernote-eksportojn, kaj sekvu RSS/Atom-fluojn (OPML enen kaj eksteren): ili iĝas serĉeblaj notoj. Retpoŝto, kalendaro, subtekstoj kaj kajeroj ankaŭ estas indeksataj.
- **Kompreno** — “Konfliktoj” (sama frazo, malsama nombro aŭ dato), “Mapo de temoj” (veziketoj), “Kio novas” ekde dato, “Kompari 2” dokumentojn, “Nomoj kaj nombroj” (retpoŝtoj, ligiloj, sumoj, datoj, telefonoj), “Dosiero” pri nomo, kaj “Kontroli mian tekston” per via biblioteko.
- **Aŭtomatigi kaj konekti** — `digest` rekurigas konservitan serĉon kaj raportas nur tion, kio estas nova (ripeti, aldoni al dosiero, resumi, aŭ konservi retpoŝtan dosieron); `mcp` lasas aliajn AI-aplikaĵojn serĉi, legi, demandi, faktokontroli kaj trovi dosierojn en via biblioteko, nurlege.
- **Kopioj kaj datoj** — “Duplikatoj” (dokumentoj, kiuj estas kopioj aŭ preskaŭ-kopioj, kun ilia simileco) kaj “Kronologio” (ĉiu datita frazo en tempa ordo).
- **Pliaj analizoj** — la ekzameno de la biblioteko, kio mankas, la ŝtupetaro de respondoj, la nokta deĵoro, kvitancoj, daŭraj demandoj, la advokato de la diablo, serĉo en ĉiuj lingvoj, korektoj de manskribo kaj pruntado inter bibliotekoj; krome la fadeno de ĉiu dokumento kaj “Montri sur la paĝo” por pasaĵoj cititaj el skanaĵoj.

## Nova en 0.2.0-alpha.15

- **La ekzameno de la biblioteko** — CartaColibri nun notas sin mem per viaj dokumentoj. `cartacolibri exam` (aŭ “Pliaj analizoj” → “Ekzameno de la biblioteko”) faras demandojn el frazoj de viaj propraj dosieroj, do la dokumento, kiu devas reveni, estas konata, kaj diras al vi, kiom ofte ĉiu serĉreĝimo trovas ĝin, kun noto de 1 ĝis 10 kaj konsiloj. Ĝi mezuras la serĉadon; ĝi ne juĝas, ĉu la vortumo de modelo estas vera.
- **Kio mankas** — `gaps` listigas, sen ia ajn AI, kion via biblioteko ne havas: dokumentojn menciitajn sed forestantajn (“Aneksaĵo 3”, “nr. 412/2025”), truojn en numeritaj dosiernomoj (inv-101, inv-102, inv-104 → 103 mankas) kaj monatojn sen dokumento en alie konstanta fluo.
- **La ŝtupetaro de respondoj** — Demando nun grimpas nur tiom alten, kiom necesas. `ladder` respondas unue senrete, tuj, sen modelo; la modelo estas demandata nur kiam tiu respondo ne kovras la demandon. Vi vidas, kiu ŝtupo respondis kaj kiom da tempo ĉiu bezonis.
- **La nokta deĵoro** — `night run` faras slipon por ĉiu nova dokumento, dum vi ne bezonas la komputilon: resumon, la demandojn, kiujn ĝi respondas, datojn, sumojn kaj kontaktojn. Tage, `night ask` (aŭ “Nokta deĵoro” en la paĝo) respondas el la slipoj tuj, kaj la malrapida modelo necesas nur por tio, kion la slipoj ne kovras.
- **Kvitancoj por respondoj** — Ĉiu respondo povas esti konservita kiel kvitanco: la demando, la cititaj pasaĵoj kaj kontrolsumo SHA-256 de ĉiu fontdosiero. `receipt check` diras al ĉiu, kiu havas la samajn dosierojn — sen AI kaj sen biblioteko — ĉu la dosieroj estas neŝanĝitaj kaj ĉu ĉiu pasaĵo vere troviĝas en sia dosiero. Kvitanco montras, ke respondo kongruas kun certaj dosieroj; ĝi ne estas subskribo kaj ne pruvas, kiu faris ĝin.
- **Daŭraj demandoj** — Konservu demandon, ne serĉon. `standing run` respondas ĝin denove post la alveno de novaj dokumentoj kaj raportas nur tion, kio ŝanĝiĝis en la respondo: la frazojn, kiuj estas novaj, tiujn, kiuj malaperis, kaj la dokumentojn, kiuj estas novaj inter ĝiaj fontoj.
- **La advokato de la diablo** — Skribu aserton, kaj `devil` listigas, kio en via biblioteko subtenas ĝin kaj kio parolas kontraŭ ĝi — frazo pri la sama afero kun alia nombro aŭ kun neado — kaj kiom da sendependaj dokumentoj havas ĉiu flanko. Neniu modelo estas uzata. Ĝi estas listo de legindaj lokoj, ne verdikto.
- **Demandu en unu lingvo, trovu en ĉiuj** — `xsearch` tradukas vian demandon, per via propra motoro, al la lingvoj, en kiuj viaj dokumentoj estas skribitaj, kaj serĉas per ĉiu versio; ĉiu rezulto diras, kiu lingvo trovis ĝin, kaj la pasaĵoj restas en sia originalo. Vi povas mem tajpi la tradukojn (`--tr`), do ĝi funkcias ankaŭ sen motoro.
- **Citaĵoj ĝis la milimetro** — Por pasaĵo citita el skanaĵo aŭ foto, “Montri sur la paĝo” desegnas ortangulojn sur la bildo ĝuste tie, kie la pasaĵo troviĝas; por PDF kun teksta tavolo ĝi donas la paĝon. En la komandlinio: `locate`. Bildoj bezonas tesseract, PDF-dosieroj bezonas poppler.
- **Via manskribo, lernata el korektoj** — Kiam manskribita vorto estis mislegita, registru ĝin per `hand correct WRONG RIGHT` (aŭ “Korektoj de manskribo”). La ĝusta literumo estas donata al la modelo por la sekvaj paĝoj de la sama skribanto, kaj la sama mislego estas poste korektata. Ĉiu skribanto povas havi propran profilon. Nenio estas trejnata kaj nenio forlasas la komputilon.
- **La fadeno de dokumento** — `trail PATH` (aŭ “Fadeno de la dokumento” en la vidigilo) montras, kiel dokumento envenis kaj kio okazis al ĝi de tiam: alŝutita, konservita el la reto, alveninta el LegatorOCR, indeksita, alinomita, citita en respondo. Paŝoj, kiuj estas nur deduktitaj el la loko aŭ la nomo de la dosiero, estas markitaj kiel konjektoj.
- **Pruntado inter bibliotekoj** — Per `lend serve`, alia CartaColibri en via reto povas starigi demandon al via biblioteko per `borrow`. Via biblioteko elserĉas la pasaĵojn, kaj ili atendas vin; nur tiuj, kiujn vi aprobas, estas transdonataj — dosiernomo kaj la teksto, neniam dosiero aŭ vojo de dosierujo. Ĝi estas malŝaltita, ĝis vi startigas ĝin, bezonas vian ĵetonon kaj uzas simplan HTTP: uzu ĝin en reto, kiun vi fidas.

## Nova en 0.2.0-alpha.3 ĝis alpha.14

- **Filtriloj rekte en la serĉkesto** — Skribu `ext:pdf`, `path:contracts`, `size:>1mb`, `after:2025-01`, `before:2025-06-30` aŭ `re:INV-\d+` (regula esprimo) apud viaj vortoj kaj la rezultoj mallarĝiĝas. Ili funkcias en la TTT-paĝo, en la komandlinio kaj per la API.
- **Inteligenta serĉo** — Marku “Inteligenta serĉo” kaj via loka AI aldonas kelkajn sinonimojn kaj rilatajn vortojn (kiel simplan OR, do precizaj kongruoj ankoraŭ rangas unue). La aldonitaj vortoj montriĝas sub la kesto. Sen funkcianta motoro vi simple ricevas la normalan serĉon.
- **Babilo kun unuopaj demandoj** — Marku “Ĉiu demando aparte” kaj la babilo forgesas pli fruajn demandojn: ĉiu respondo venas nur el viaj dokumentoj, kun ĝiaj fontoj.
- **MCP-servilo por aliaj AI-aplikaĵoj** — `cartacolibri mcp` lasas aliajn AI-aplikaĵojn serĉi en via biblioteko, legi dokumenton kaj fari demandojn pri ĝi per la Model Context Protocol. Ĝi estas nurlega, funkcias en via komputilo kaj atingas nur dokumentojn, kiujn la serĉo redonis.
- **Resumo pri tio, kio estas nova** — `cartacolibri digest NAME` rekurigas konservitan serĉon kaj raportas nur la dokumentojn, kiuj aperis ekde la lasta fojo. Aldonu `--every 60` por ripeti ĉiuhore, `--out report.md` por aldoni al dosiero kaj `--summarize` por ricevi mallongan resumon de via loka AI.
- **Sciu, kiom fidi respondon** — Ĉiu babila respondo nun montras “Fundamiĝon”: kiom de ĉiu frazo vere troviĝas en la fontoj, kiujn ĝi citas, kun frazoj kontrolindaj kaj nombroj, kiuj aperas en neniu fonto.
- **Komparu du dokumentojn kaj vidu ĉiun nomon kaj nombron** — Marku du dokumentojn kaj premu “Kompari 2” por vidi, frazo post frazo, kio malsamas inter du versioj. “Nomoj kaj nombroj” listigas ĉiun retpoŝtadreson, ligilon, monsumon, daton kaj telefonnumeron tra via biblioteko, kaj kie ĝi aperas. En la komandlinio: `compare` kaj `entities`.
- **Trovu kontraŭdirojn, vidu la mapon de temoj, sekvu la ŝanĝojn** — “Konfliktoj” listigas frazojn en malsamaj dokumentoj, kiuj konsentas krom nombro aŭ dato (500 kontraŭ 550). “Mapo de temoj” grupigas viajn dokumentojn laŭ tio, pri kio ili temas. “Kio novas” listigas, kio ŝanĝiĝis ekde dato. En la komandlinio: `conflicts`, `topics`, `changes --since`.
- **Kontrolu viajn proprajn tekstojn per via biblioteko** — Algluu malnetan tekston en “Kontroli mian tekston” kaj ĉiu frazo estas markita kiel subtenata, parte subtenata, nombroj malsamas aŭ ne trovita, kun la plej bona pruvo el viaj dokumentoj. “Dosiero” kolektas ĉion, kion via biblioteko diras pri nomo aŭ termino, kun ĝiaj datoj kaj sumoj. Aliaj AI-aplikaĵoj ricevas ambaŭ per la MCP-servilo.
- **Demandu pri tempodaŭro kaj ricevu resumojn kiel retpoŝtajn dosierojn** — En la babilo elektu “Dokumentoj de … ĝis …” kaj la respondo venas nur el dokumentoj modifitaj en tiu periodo (CLI: `chat --since --until`). La mapo de temoj nun estas bildo de veziketoj, sur kiuj vi povas alklaki. `digest --mail-to you@example.org` ankaŭ konservas ĉiun raporton kiel retpoŝtan dosieron en la dosierujo outbox; aldonu `--sendmail` por transdoni ĝin al la propra retpoŝtprogramo de via komputilo. Nenio alia forlasas vian komputilon.
- **Konektu la babilservojn, kiujn vi konas, kaj komparu ilin** — `cartacolibri providers` listigas Ollama, LM Studio, openset-llm, Locally Uncensored, Mistral, OpenAI, Gemini, Cohere, NVIDIA, Claude kaj Meta; `--provider NAME:MODEL` uzas unu en babilo kaj taskoj, kaj `versus` demandas plurajn la saman demandon pri la samaj eltiraĵoj. Nubaj servoj bezonas `--allow-cloud` kaj ŝlosilon, ĉar viaj eltiraĵoj estas sendataj al ili.
- **Babila historio kaj butono al la TTT-kaptila retumilo** — Sub la babilo nun estas listo de viaj pasintaj konversacioj: serĉu en ili, malfermu unu por legi ĝin kaj daŭrigi, kie vi haltis, forigu unu aŭ ĉiujn. Ili estas konservitaj nur en via retumilo. En “Alporti aferojn” nova butono malfermas la TTT-kaptilan retumilon sur la sama biblioteko. Vi ankaŭ povas konservi la tutan historion kiel unu dosieron kaj reenporti ĝin; ĝi estas la sama malferma formato, kiun uzas Colibri Companion ([docs/CHAT-HISTORY.eo.md](../CHAT-HISTORY.eo.md)).
- **OCR per LegatorOCR, “Forigi elektitajn”, legeblaj kialoj de preterlaso** — Skanaĵoj kaj fotoj nun povas esti legataj per LegatorOCR, la sama programo, kiun uzas Colibri Companion (tesseract ankoraŭ funkcias). Nova butono “Forigi elektitajn”, `cartacolibri forget` kaj ✕ apud preterlasitaj dosieroj forprenas ilin el la biblioteko definitive, sen tuŝi la dosierojn. La kialoj, pro kiuj dosiero estis preterlasita, nun aperas en via lingvo, kaj la limo de 80 MB por grando povas esti altigita per CARTACOLIBRI_MAX_FILE_MB.
- **Trovu kopiojn kaj legu vian bibliotekon kiel templinion** — “Duplikatoj” listigas dokumentojn, kiuj estas kopioj aŭ preskaŭ-kopioj de unu la alia, kun ilia simileco. “Kronologio” metas ĉiun datitan frazon de via biblioteko en tempa ordo, kun la dokumento, el kiu ĝi venas. En la komandlinio: `dupes`, `chronology`.
- **Serĉu laŭ senco, mezuru vian serĉon, pli da formatoj** — `embed` pretigas serĉon laŭ senco per la enkorpigmodelo de via loka motoro; `search --mode hybrid` tiam trovas tekstojn, kiuj uzas aliajn vortojn ol via demando, kaj `eval` mezuras, kiom bone ĉiu reĝimo trovas tion, kion vi atendas. Novaj formatoj: tar kaj tar.gz, OpenDocument-kalkultabeloj kaj -prezentoj, Office-dosieroj kun makrooj, kaj malnovaj doc, xls kaj ppt per antiword, catdoc aŭ LibreOffice. La iloj por la tuta biblioteko (nomoj kaj nombroj, kopioj, konfliktoj, temoj) iĝis de minutoj al malpli ol sekundo pri 20 000 dokumentoj, kaj filtriloj nun vidas la tutan bibliotekon.
- **Butonoj, kiuj diras la veron, kaj ne plu 10-minuta limo** — “Malfermi la TTT-kaptilan retumilon” nun kontrolas, ke la retumilo vere malfermiĝis, kaj se ne, montras la kialon, kiun ĝi donis. Nova butono “Malfermi LegatorOCR” apud la OCR-elektoj malfermas la LegatorOCR-fenestron. Longa tasko aŭ babilo (granda modelo sur granda grupo povas daŭri multajn minutojn) ne plu estas haltigata de la paĝo post 10 minutoj kun “La operacio estis ĉesigita”: nur la propra limo de la motoro validas, kaj tempilo montras, kiom longe ĝi funkcias.
- **LegatorOCR trovas sian vojon kaj legas larĝajn skanaĵojn tutajn** — CartaColibri nun serĉas LegatorOCR apud si mem, en dosierujo `App` kaj en la dosierujoj de malpakita elŝuto, kaj rimarkas kopion, kiun vi aldonas, sen restartigo. Larĝaj JPG-skanaĵoj ne plu estas tranĉataj en du, do neniu linio perdiĝas, kaj skanitaj PDF-oj estas legataj per OCR eĉ kiam poppler estas instalita. “Malfermi LegatorOCR” ankaŭ kreas dosierujon `from-legatorocr`, kiu apartenas al via biblioteko: konservu PDF-on aŭ tekston tie kaj ĝi aliĝas al la biblioteko ĉe la sekva indeksado.
- **Konservu el LegatorOCR rekte en vian bibliotekon** — Kiam LegatorOCR estas malfermita el CartaColibri, ĝia menuo Dosiero nun proponas “Konservi PDF-on en la CartaColibri-bibliotekon”. La PDF iras en la dosierujon `from-legatorocr` de via biblioteko sen dosierdialogo (ekzistanta nomo ricevas -2, -3, … do nenio estas anstataŭigita) kaj estas indeksita kun la ceteraj. Tio bezonas version de LegatorOCR, kiu enhavas la novan menueron; pli malnovaj ankoraŭ funkcias, vi nur konservas mane en tiun dosierujon.
- **Ordigu la bibliotekon kaj la rezultojn laŭ ajna kolumno** — Alklaku kolumnan titolon en la biblioteka listo aŭ en la serĉrezultoj por ordigi: nomo de A ĝis Z, tipo, grando (plej granda unue) aŭ loko. Dua alklako renversas la ordon, tria restarigas la originan ordon (por rezultoj: laŭ graveco). La sago en la titolo montras la direkton, la titoloj funkcias per la klavaro (Tab, poste Enter aŭ Space) kaj ekranlegiloj anoncas la ordon.
- **Kion LegatorOCR konservas, aliĝas al la biblioteko mem, kaj vi povas alinomi dokumentojn** — Dosieroj konservitaj de LegatorOCR en la dosierujo `from-legatorocr` de la biblioteko nun estas kaptataj aŭtomate: ene de kelkaj sekundoj post kiam la dosiero estas kompleta, ĝi estas indeksita kaj aperas en la listo, kaj mesaĝo diras, kiom alvenis. Ne necesas premi “Ĝisdatigi indekson”. Nova butono Alinomi apud Forigi elektitajn alinomas la dosieron mem en ĝia propra dosierujo (la finaĵo estas konservita, jam uzata nomo estas rifuzita) kaj la biblioteka ero kaj ĉiu grupo, kiu listigas ĝin, sekvas, do nenio estas reindeksita.
- **Legu manskribitajn leterojn kaj konservu nur la eventojn** — Ŝaltu “Legi manskribaĵon” (en la flanka panelo, aŭ `--handwriting`, aŭ `CARTACOLIBRI_HANDWRITING=1`) kaj fotoj aŭ skanaĵoj de manskribitaj leteroj estas senditaj al via propra AI-motoro, kiu rigardas la bildon kaj skribas la tekston; tiu teksto estas indeksita kaj serĉebla kiel ĉiu dokumento. Se la modelo ne povas vidi bildojn, la ordinara OCR estas uzata. Nova tasko, Leteroj: nur eventoj (`cartacolibri task letters`), tiam verkas resumon, kiu konservas nur tion, kio okazis — kiu, kio, kiam, kie — kaj preterlasas salutojn, sentojn kaj opiniojn; vorto, kiun la modelo ne povis legi, restas [illegible] kaj neniam estas diveno. La modelo estas la unua, kiun via motoro listigas, aŭ `COLI_VISION_MODEL`. Por legi kiel eble plej bone, la bildo unue estas rektigita kaj ĝiaj ombroj egaligitaj, altaj paĝoj estas tranĉataj en interkovrantajn striojn, ĉiu paĝo estas legata dufoje (plibonigita kaj simpla) kaj la du legadoj estas komparataj vorto post vorto; dubindaj vortoj estas markitaj [?word], kaj nomoj, nombroj kaj datoj neniam estas divenataj. La plej bona vidmodelo, kiun via motoro listigas, estas elektita aŭtomate, listo de nomoj kaj lokoj en `handwriting-words.txt` (unu po linio, en la datumdosierujo de CartaColibri) helpas la modelon literumi ilin, `COLI_HANDWRITING_LANG` diras al ĝi la lingvon, kaj ĉiu legado estas konservita, do paĝo neniam estas legata dufoje. TIFF- kaj BMP-bildoj ankaŭ funkcias, kaj `COLI_HANDWRITING_QUALITY=fast` interŝanĝas zorgon kontraŭ rapideco. La bildoj iras nur al motoro en ĉi tiu komputilo aŭ en via loka reto (aliloke bezonas `COLI_ALLOW_CLOUD=1`), malplena paĝo neniam estas sendata al la modelo, kaj paĝo, kiu malsukcesas duonvoje, rekomencas, kie ĝi haltis.
- **Manskribaĵo: torditaj, renversitaj kaj liniitaj paĝoj legiĝas pli bone** — Oblikve fotita paĝo estas unue rektigita, la liniaro de kajero estas forigita, kaj tablo kaj malplenaj marĝenoj estas detranĉitaj, do la skribaĵo plenigas la bildon. Se la unua strio ne legiĝas kiel lingvo, la paĝo estas provata turnita je kvarono, duono kaj tri kvaronoj kaj la plej bona pozicio estas konservita: flanke prenita foto aŭ renverse enigita skanaĵo ne plu revenas kiel sensencaĵo. Altaj paĝoj estas tranĉataj inter la linioj de teksto, neniam tra unu, kaj la legadoj de ĉiu strio estas komparataj aparte, do longa paĝo estas kontrolata linio post linio. Nomoj el `handwriting-words.txt` estas revenigitaj al via literumo, kiam la legado skribis ilin sen supersignoj aŭ per unu litero malĝusta, rumanaj ș kaj ț ĉiam aperas kun la komo (neniam kun la cedilo), la babilado de la modelo, senfina ripetado kaj nevideblaj signoj estas forigitaj, kaj la instigo nun konas la skribon kaj malnovan literumon de la lingvo (Kurrent por la germana, pli malnova rumana). Por la plej zorga legado agordu `COLI_HANDWRITING_QUALITY=max`: tria, alt-kontrasta legado, ĉiu el la tri petita alimaniere (litero post litero, ciferoj kaj datoj unue), kaj voĉdono.
- **Flankaj butonoj por LegatorOCR, babilhistorio kaj sekurkopio de la biblioteko; pli rapide kun grandaj bibliotekoj** — Tri novaj butonoj en la flanka strio: “Malfermi LegatorOCR” (movita tien el la panelo de la biblioteko), “Babilhistorio” (malfermas la babilon ĉe viaj antaŭaj konversacioj) kaj “Sekurkopio de la biblioteko”. La fenestro de sekurkopio elŝutas kopion kaj nun ankaŭ povas remeti ĝin: elektu la zip-dosieron, ĝi estas tuj kontrolata kaj restaŭrata je la sekva starto de CartaColibri; ĝis tiam vi povas nuligi. Biblioteko kun miloj da dokumentoj malfermiĝas pli rapide: la listo konstruas la unuajn 300 vicojn kaj aldonas pliajn dum vi rulumas, kaj la du bildoj de la paĝo estas multe pli malgrandaj.

## Nova en 0.2.0-alpha.2

- **La adreso de la motoro simple funkcias** — `http://127.0.0.1:8000` kaj `http://127.0.0.1:8000/v1` ambaŭ taŭgas. CartaColibri legas la liston de modeloj el `/v1/models`, mem elektas la ŝargitan modelon kaj ne plu bezonas paĝon `/health`. Tio riparas la mesaĝon “AI-motoro ne funkcias (404)”.
- **Ĝi mem trovas vian AI** — CartaColibri serĉas funkciantan motoron en ĉi tiu komputilo: la propraj agordoj de Colibri Companion, malkovran dosieron, poste la kutimajn lokajn pordojn (8000, 8080, 11434, 1234, 8001, 5000). Nur loopback-adresoj iam estas sondataj. Malfermu ⚙ por vidi, kio estis trovita, aŭ premu “Lanĉi Colibri Companion”.
- **Viva stato kaj rapido** — La kapo montras la funkciantan modelon kaj ĉu ĝi estis trovita aŭtomate, refreŝigite ĉiujn kelkajn sekundojn. Sub ĉiu respondo vi vidas la uzitajn ĵetonojn kaj la rapidon; sub 3 ĵetonoj/s vi ricevas aludon elekti pli malgrandan modelon. Petoj iras al la motoro unu post la alia.
- **TTT-paĝoj el la enporta dialogo** — En “Alporti aferojn” la novaĵfluoj cedis lokon al web-grab: algluu adreson kaj konservu la paĝon kiel unu mem-enhavan HTML- aŭ MHTML-dosieron en via biblioteko. La fluoj ankoraŭ ekzistas, kunfaldite.
- **Tri butonoj en la retumilo web-grab** — “Konservi en dosierujon” konservas la tekstan kopion en via biblioteko, “Kapti retejan HTML” konservas la paĝon (Shift+alklako por MHTML), “PDF” presas ĝin al PDF. PDF estas silenta en Linux; en Windows kaj macOS malfermiĝas la presdialogo kaj vi elektas “Konservi kiel PDF”.
- **Konservitaj paĝoj estas serĉeblaj** — `.mhtml`- kaj `.html`-dosieroj estas indeksataj kun la ĝusta signaro, do konservita paĝo troviĝas kiel ĉiu dokumento. Partoj de paĝo, kiuj loĝas ĉe privataj adresoj, neniam estas elŝutataj aŭ ligataj.

## Rapida komenco

Konstruu ĝin (aŭ prenu la portablan zip-on) kaj startu la lokan paĝon. Por la AI-taskoj ankaŭ lanĉu la motoron Colibrì kun modelo, kiu taŭgas por via RAM (vidu ĝiajn dokumentojn):

```bash
git clone https://github.com/chiuta/CartaColibri
cd CartaColibri
cargo build --release                       # Rust 1.90+, or use the portable zip
./target/release/cartacolibri serve         # then open http://127.0.0.1:8765/
coli web --model ~/colibri-models/<model>   # Colibrì engine, only for the AI tasks
```

Aŭ uzu la komandlinion, sen bezono de modelo por provi ĝin (`--mock` estas senreta rezerva solvo):

```bash
cartacolibri add ~/Documents
cartacolibri search "contract*" --ext pdf,docx
cartacolibri group set Contracts ~/Documents/contracts
cartacolibri synthesize "payment terms" --group Contracts --save --mock
cartacolibri grab https://example.org/article      # web-grab (command line)
cartacolibri-browser https://example.org           # web-grab (browser)
```

## Pliaj komandoj

| Komando | Kion ĝi faras |
|---|---|
| `start [--folder F] [--port N] [--no-open] [--no-serve]` | Gvidata komenco: elektu dosierujon, indeksu ĝin, malfermu la TTT-paĝon. |
| `doctor` | Kontrolas la motoron, OCR, PDF-ilojn, diskon kaj pordon, kaj presas la ĝustan riparon por ĉiu problemo. |
| `add FOLDER`, `remove FOLDER`, `folders`, `index [FOLDER]`, `problems` | Registri aŭ forgesi dosierujon (dosieroj neniam estas tuŝitaj), listigi dosierujojn, reindeksi, kaj listigi dosierojn, kiuj ne povis esti legitaj. |
| `watch [--interval S]` | Tenas la indekson aktuala: reskanas la dosierujojn ĉiujn S sekundojn. |
| `search QUERY [--ext pdf,txt] [--min-kb N] [--max-kb N] [--path P] [--group G] [--mode bm25\|semantic\|hybrid] [--json]` | Serĉas en la biblioteko. Vortoj, "frazoj", prefikso*, AND/OR/NOT, kaj filtriloj rekte en la serĉfrazo: `ext:pdf` `path:contracts` `size:>1mb` `after:2025-01` `before:2025-06-30` `re:INV-\d+`. |
| `list [--group G] [--json]`, `group set/list/show/rm/from-search` | Listigas dokumentojn; grupoj estas nomitaj aroj de dokumentoj, en kiuj vi povas serĉi aŭ pri kiuj vi povas demandi. |
| `summarize`, `extract`, `synthesize` (same options as `task`, with `--fields`) | Fulmvojoj por la tri ĉefaj taskoj: resumi ĉiun dokumenton, ĉerpi kampojn, aŭ kombini plurajn en unu respondon. |
| `grab URL`, `bookmarklet` | Konservas TTT-paĝon en la bibliotekon (HTML, MHTML aŭ PDF); la legosigno faras tion el ajna retumilo. |
| `serve [--port N] [--url ENGINE]` | Startas la TTT-paĝon en ĉi tiu komputilo (http://127.0.0.1:PORT). |
| `completions bash\|zsh\|fish\|powershell`, `import-json FILE` | Presas tabulatoran kompletigan skripton por via ŝelo; reenportas etikedojn, stelojn, notojn kaj grupojn eksportitajn kiel JSON. |
| `task NAME [request] --group G \| --tag T \| --query Q [--mock] [--verify] [--lang xx] [--save md\|html\|txt]` | la 14 taskoj (compare, timeline, glossary, outline, actions, faq, flashcards, quiz, translate, explain, contradictions, summarize, extract, synthesize); `--verify` markas frazojn, kies `[S#]` la teksto ne subtenas |
| `chat [--group G] [--since DATE] [--until DATE] [--lang xx] [--fallback]` | plurvicaj demandoj pri via biblioteko; respondoj estas citataj, aŭ diras “ne trovita en viaj dokumentoj” |
| `tag add/rm/list/show`, `star [--off]`, `note` | via propra organizo, konservita tra reindeksadoj |
| `saved add/list/run/rm` | konservitaj serĉoj / inteligentaj kolektoj |
| `recent`, `related PATH` | kion vi malfermis lastatempe; similaj dokumentoj |
| `export [--saved NAME] --format md\|csv\|json\|zip` | dividi grupon, etikedon aŭ konservitan serĉon kun citaĵoj |
| `backup OUT [--index]`, `backup-check ZIP`, `restore ZIP` | unudosiera sekurkopio kun kontrolsumoj; kontroli ĝin; restarigi ĝin |
| `verify [--repair]` | kontroli la indekson; kun `--repair`, rekonstrui ĝin el viaj dosieroj |
| `stats`, `timeline` | nombroj pri via biblioteko; dokumentoj laŭ monato |
| `import PATH` | legosignoj `.html`, dosierujo de Obsidian, `.bib`, Pocket/Raindrop `.csv`, Evernote `.enex` |
| `feeds add/list/rm/poll`, `feeds opml-import/opml-export` | RSS/Atom-abonoj konservitaj kiel notoj |
| `webwatch`, `history` | observataj TTT-paĝoj kun diff; laŭvola retuma historio |
| `forget PATH… \| --list \| --undo PATH…` | Forprenas dosierojn el la biblioteko definitive (same kiel “Forigi elektitajn” en la TTT-paĝo): la dosieroj mem neniam estas tuŝitaj kaj reindeksado ne revenigas ilin. `--list` montras ilin, `--undo` enlasas ilin denove. |
| `providers [--json]` | Listigas la babilservojn, kiujn vi povas konekti (Ollama, LM Studio, openset-llm, Locally Uncensored, Mistral, OpenAI, Gemini, Cohere, NVIDIA, Claude, Meta) kaj kiuj estas pretaj. Uzu unu per `--provider NAME[:MODEL]` ĉe `chat`, `task`, `summarize`…; nubaj ankaŭ bezonas `--allow-cloud` kaj ŝlosilon, ĉar viaj eltiraĵoj estas sendataj al ili. |
| `versus "QUESTION" [--providers mock,colibri,ollama:llama3.2,mistral:MODEL…] [--group G] [--lang xx] [--allow-cloud] [--json]` | Demandas plurajn modelojn la saman demandon pri la samaj eltiraĵoj kaj komparas ilin: tempo, longo, citaĵoj kaj kiom da citaĵoj ŝajnas nesubtenataj, poste ĉiu respondo. |
| `digest NAME [--every MIN] [--out FILE.md] [--summarize] [--all] [--mail-to ADDR [--sendmail]]` | Rekurigas konservitan serĉon kaj raportas nur la dokumentojn, kiuj estas novaj ekde la lasta fojo; ripetas, aldonas al dosiero, resumas per via loka AI, aŭ konservas retpoŝtan dosieron en la dosierujo outbox. |
| `entities [--kind email\|url\|money\|date\|phone] [--group G] [--json]` | Ĉiu retpoŝtadreso, ligilo, monsumo, dato kaj telefonnumero menciita de viaj dokumentoj, kun la dokumentoj, en kiuj ili aperas. |
| `compare A B [--json]` | Komparas du dokumentojn frazo post frazo: kiom similaj ili estas kaj kio estas nur en unu el ili (A kaj B estas vojoj aŭ iliaj finaĵoj). |
| `conflicts [--group G] [--json]` | Paroj de frazoj en malsamaj dokumentoj, kiuj konsentas krom nombro aŭ dato (500 kontraŭ 550): kandidatoj por kontrolo, ne verdiktoj. |
| `dupes [--group G] [--min 0.6] [--json]` | Trovas dokumentojn, kiuj estas kopioj aŭ preskaŭ-kopioj de unu la alia (eksportoj, malnetoj, la sama dosiero konservita dufoje), kun ilia simileco kaj kiom de la pli malgranda estas en la alia. |
| `chronology [--group G] [--limit N] [--json]` | Ĉiu datita frazo de la biblioteko en tempa ordo, kun la dokumento, el kiu ĝi venas (datoj kiel 2025-03-12, 12.03.2025 aŭ 12/03/2025, tago unue; aŭ kun monata nomo en ajna el la 8 lingvoj: 12 March 2025, 12 martie 2025). La monata nombro de dokumentoj estas `timeline`. |
| `embed [--embed-model M] [--batch 32] [--limit N] [--reset] [--mock] [--json]` | Pretigas serĉon laŭ senco: la enkorpigmodelo de via loka motoro ŝanĝas ĉiun eltiraĵon en vektoron konservitan en la propra indekso de la biblioteko. Inkrementa (nur novaj aŭ ŝanĝitaj eltiraĵoj), restartigebla (`--limit`), kaj nenio forlasas vian maŝinon. Poste `search --mode semantic` aŭ `--mode hybrid` (vortoj kaj senco kunfanditaj) trovas tekstojn, kiuj uzas aliajn vortojn ol via demando. |
| `eval FILE [--modes bm25,semantic,hybrid] [--json]` | Mezuras, kiom bone la serĉo trovas tion, kion vi atendas. FILE havas unu demandon po linio kun la atendataj dosieroj (`question<TAB>file1,file2`) aŭ estas JSON (`[{"q": "...", "expect": ["lease.txt"]}]`). Presas hit@1, hit@5, hit@10 kaj MRR por ĉiu reĝimo, kaj la demandojn, kiuj ne estis trovitaj. |
| `topics [--json]` | Grupigas la dokumentojn laŭ tio, pri kio ili temas (iliaj plej karakterizaj vortoj). |
| `dossier TERM [--json]` | Ĉio, kion la biblioteko diras pri nomo aŭ termino: eltiraĵoj laŭ dokumento, plus la datoj kaj sumoj trovitaj en ili. |
| `changes --since DATE [--json]` | Dokumentoj modifitaj ekde dato (YYYY, YYYY-MM aŭ YYYY-MM-DD), plej novaj unue. |
| `factcheck FILE\|- [--json]` | Kontrolas vian tekston per la biblioteko: ĉiu frazo estas markita kiel subtenata, parta, nombroj malsamas aŭ ne trovita, kun la plej bona pruvo. |
| `mcp [--url ENGINE] [--mock]` | MCP-servilo per stdio, por ke aliaj AI-aplikaĵoj povu serĉi, legi, demandi, faktokontroli kaj trovi dosierojn en via biblioteko (nurlege). |
| `exam [--n 40] [--group G] [--modes bm25,semantic,hybrid] [--answers N] [--json]` | La propra ekzameno de la biblioteko: demandoj faritaj el frazoj de viaj dokumentoj notas ĉiun serĉreĝimon, kun noto de 1 ĝis 10 kaj konsiloj. `--answers N` krome starigas N demandojn al la babilejo kaj raportas, kiom bone la respondoj estas bazitaj sur la fontoj. |
| `gaps [--group G] [--json]` | Kio mankas, sen AI: dokumentoj menciitaj sed forestantaj, truoj en numeritaj dosiernomoj, monatoj sen dokumento. |
| `ladder "QUESTION" [--small NAME:MODEL]… [--min 60] [--group G] [--lang xx] [--receipt FILE] [--json]` | Respondoj, kiuj grimpas nur tiom alten, kiom necesas: unue senrete sen modelo, poste la modeloj `--small`, poste la ĉefa; ĝi diras, kiu ŝtupo respondis. |
| `night status`, `night run [--max N] [--minutes M] [--quick]`, `night show PATH`, `night ask "QUESTION"` | La nokta deĵoro: slipo por ĉiu nova dokumento (resumo, la demandoj, kiujn ĝi respondas, datoj, sumoj, kontaktoj); `night ask` respondas el la slipoj tuj, sen modelo. |
| `receipt make "QUESTION" [--out FILE]`, `receipt check FILE [--root DIR] [--json]` | Kvitanco enhavas la demandon, la cititajn pasaĵojn kaj kontrolsumon SHA-256 de ĉiu fontdosiero; `receipt check` kontrolas ĝin sen AI kaj sen biblioteko. Ĝi ne estas subskribo. |
| `standing add NAME "QUESTION"`, `standing list`, `standing rm NAME`, `standing run [NAME] [--every MIN] [--json]` | Daŭraj demandoj: `run` respondas ilin denove kaj raportas nur tion, kio ŝanĝiĝis en la respondo. |
| `devil "STATEMENT" [--group G] [--json]` | La advokato de la diablo: kio subtenas aserton kaj kio parolas kontraŭ ĝi (alia nombro, neado), kun la sendependaj dokumentoj de ĉiu flanko. Sen modelo; ne verdikto. |
| `xsearch "QUESTION" [--langs hu,de] [--tr "hu: …; de: …"] [--gloss] [--group G] [--json]` | Demandu en unu lingvo, trovu en ĉiuj: la demando estas serĉata en ĉiu lingvo de viaj dokumentoj, tradukita de via motoro aŭ de vi (`--tr`); `--gloss` tradukas la trovitajn pasaĵojn. |
| `locate PATH "PASSAGE" [--json]` | Kie sur la paĝo troviĝas pasaĵo: la paĝo kaj po unu ortangulo por linio. Bildoj bezonas tesseract, PDF-dosieroj kun teksta tavolo bezonas poppler. |
| `hand correct WRONG RIGHT [--hand NAME]`, `hand assign PATH NAME`, `hand forget WRONG`, `hand list`, `hand reread PATH` | Profiloj de manskribo: korektita vorto estas uzata por la sekvaj paĝoj de la sama skribanto; `reread` igas dokumenton legata denove ĉe la sekva `index`. |
| `trail PATH [--json]` | La fadeno de dokumento: kiel ĝi envenis kaj kio okazis al ĝi de tiam; deduktitaj paŝoj estas markitaj kiel konjektoj. |
| `lend serve [--port 8766] [--bind 127.0.0.1]`, `lend token`, `lend pending`, `lend approve ID [--only 1,3]`, `lend deny ID` | Ebligas al alia CartaColibri en via reto demandi vian bibliotekon; nur la pasaĵoj, kiujn vi aprobas, estas transdonataj, neniam dosiero aŭ vojo de dosierujo. Simpla HTTP: uzu ĝin en reto, kiun vi fidas. |
| `borrow URL "QUESTION" --token TOKEN [--wait 120] [--json]` | Starigas demandon al alia biblioteko CartaColibri kaj atendas la pasaĵojn, kiujn ĝia posedanto aprobas. |

## Kiel ĉio kuniĝas

Tavolo 0 — viaj dosierujoj (nurlegaj) → RAG-fetch — indekso, serĉo, grupoj → RAG-CARTA — AI-taskoj per la motoro Colibrì.

## Oftaj demandoj

**Kion signifas “loka”?**  
Ĉio funkcias en via propra komputilo: la paĝo, la serĉa indekso kaj la AI-modelo. Ĝi funkcias eĉ kun malkonektita reta kablo. La solaj esceptoj estas web-grab, kiu elŝutas la TTT-paĝojn, kiujn vi petas, kaj la nedeviga kontrolo pri nova versio (`cartacolibri doctor --check-update`), kiu okazas nur kiam vi petas ĝin.

**Ĉu miaj datumoj estas sendataj ien?**  
Ne. Ne ekzistas nubo, konto, telemetrio nek analizado. La sola trafiko forlasanta vian maŝinon estas tio, kion vi eksplicite petas: ekzemple la TTT-paĝoj, kiujn web-grab elŝutas, aŭ, per `cartacolibri doctor --check-update`, peto al api.github.com (kiu vidas vian IP-adreson) por serĉi novan version. Detaloj troviĝas en “Privateco kaj sekureco”.

**Colibrì ne funkcias. Ĉu mi tamen povas uzi ĝin?**  
Jes. La Biblioteko kaj la serĉado neniam bezonas modelon. Por resumi, ĉerpi kaj sintezi, marku **Senreta reĝimo (sen modelo)** (`--mock` en la komandlinio): vi ricevas simplan respondon konstruitan el viaj dosieroj, kun citaĵoj, sed sen vera AI-vortumo. Por veraj respondoj, startu la motoron Colibrì.

**Kio estas Colibrì, kaj ĉu mi bezonas ĝin?**  
[Colibrì](https://github.com/JustVugg/colibri) estas aparta loka motoro, kiu ruligas la lingvomodelon. Vi bezonas ĝin nur por la AI-respondoj. Elektu modelon, kies dosiero estas pli malgranda ol via libera RAM, kaj komencu per malgranda. Vidu la proprajn dokumentojn de Colibrì.

**Kiujn dosierojn ĝi povas legi?**  
Tekstojn kaj notojn (txt, md, rst, log, csv, json, yaml, html, rtf), PDF-, Word-, OpenDocument-, PowerPoint- kaj Excel-dosierojn (docx, odt, pptx, xlsx), epub, kaj, kun ŝaltita OCR, bildojn kaj skanitajn PDF-ojn. Ankaŭ retpoŝton (eml, mbox), kalendarojn kaj kontaktojn (ics, vcf), zip-, tar- kaj tar.gz-arkivojn, OpenDocument-kalkultabelojn kaj -prezentojn (ods, odp), kaj la malnovajn doc-, xls- kaj ppt-dosierojn, kiam antiword, catdoc aŭ LibreOffice estas instalita.

**Kio pri skanaĵoj kaj fotoj de dokumentoj?**  
Ŝaltu OCR (`--ocr`, aŭ `CARTACOLIBRI_OCR=1`). Ĝi bezonas `tesseract` instalitan en via komputilo, plus `pdftoppm` por skanitaj PDF-oj. La paĝo diras al vi, kiam tesseract mankas.

**Kiel mi ĝisdatigu?**  
Portabla versio: elŝutu la pli novan zip-on kaj malpaku ĝin. El fonto: `git pull`, poste `cargo build --release`. Viaj datumoj en `~/.cartacolibri` restas, kie ili estas, kaj la indekso refreŝiĝas mem, nur por tio, kio ŝanĝiĝis.

**Kiel mi forigu ĉion?**  
Forigu la programan dosierujon, poste forigu la statan dosierujon `~/.cartacolibri` (aŭ kien ajn montras `CARTACOLIBRI_HOME`). Tio estas ĉio: viaj propraj dokumentoj neniam estis tuŝitaj.

**Ĉu io speciala en Windows aŭ macOS?**  
La portabla zip ekzistas por ambaŭ, sed Linux estas la plej bone testita sistemo. La retumilo web-grab estas kompilata en CI por Windows kaj macOS kaj neniam estis lanĉita mane tie. Windows bezonas por ĝi la ruligan medion WebView2. Se via sistemo petas, ke vi konfirmu malfermon de elŝutita programo, konfirmu nur se vi ricevis ĝin de la paĝo de la projekto.

**Ĉu ĝi estas stabila?**  
0.2.0 estas la unua stabila versio: la kerno funkcias kaj estas testita, kaj la aŭtomataj kontroloj ĉe GitHub sukcesas sur Linux, Windows kaj macOS. La retumilo web-grab ankoraŭ neniam estis ruligita permane sur Windows aŭ macOS. Atendu iujn malglataĵojn, kaj sciigu nin pri ili.

**Ĉu ĝi povas serĉi laŭ senco, ne nur laŭ vortoj?**  
Jes, laŭvole. Lanĉu `cartacolibri embed` unufoje: la enkorpigmodelo de via loka motoro ŝanĝas ĉiun eltiraĵon en nombrojn, konservitajn en via propra indeksdosiero (poste nur novaj aŭ ŝanĝitaj eltiraĵoj estas refaritaj). Poste `search --mode hybrid` (aŭ `semantic`) trovas tekston eĉ kiam ĝi uzas aliajn vortojn ol via demando. Ĝi bezonas enkorpigmodelon en la motoro (por Ollama: `ollama pull nomic-embed-text`). Sen unu, vortserĉo funkcias precize kiel antaŭe. `cartacolibri eval` mezuras, kiom bone ĉiu reĝimo trovas tion, kion vi atendas.

**Kion ĝi ne povas fari?**  
Ĝi ne havas agentojn, kiuj agas mem, nek retan serĉon, nek uzantokontojn, nek telefonan aplikaĵon, nek sinkronigon inter komputiloj. La vortoserĉo estas preciza, sed la komprenaj iloj (konfliktoj, duoblaĵoj, kronologio, nomoj kaj nombroj) uzas regulojn pri vortoj kaj nombroj, ne komprenon: ili montras aferojn por kontroli, ne estas verdiktoj. La respondoj estas nur tiel bonaj, kiel la modelo, kiun vi ruligas loke. La 8 tradukojn ne kontrolis denaskaj parolantoj, kaj la projekto estas juna. Poŝto en .msg kaj .pst ne estas legata (eksportu ĝin al .eml aŭ .mbox), kaj sono kaj video ne estas transskribataj.

**Kiel etikedoj, steloj kaj notoj postvivas reindeksadon?**  
Ili ne estas konservitaj en la serĉa indekso. Ili loĝas en malgranda propra dosiero, `organize.json`, en via dosierujo `<home>`, ligitaj al la vojo de ĉiu dokumento. Do **Ĝisdatigi indekson**, plena reindeksado kaj eĉ **Kontroli/Ripari** (kiu rekonstruas la indekson) lasas ilin netuŝitaj. Se vi alinomas aŭ movas dosieron, ĝi kalkuliĝas kiel nova dokumento, do la etikedoj restas ĉe la malnova vojo.

**Kiel mi sekurkopiu kaj restarigu?**  
Malfermu **Statistikoj** kaj premu **Elŝuti sekurkopion** (marku la skatolon por inkluzivi la indekson), aŭ lanĉu `cartacolibri backup my.zip`. Ĝi estas unu zip kun kontrolsumoj, enhavanta viajn etikedojn, notojn, grupojn, konservitajn serĉojn kaj enportitajn notojn, neniam viajn originalajn dokumentojn. `cartacolibri backup-check my.zip` testas ĝin, kaj `cartacolibri restore my.zip` metas ĉion reen. Konservu la zip-on iel alie ol en ĉi tiu komputilo.

**Kiel mi enportu legosignojn, Obsidian aŭ Zotero?**  
Alklaku **Alporti aferojn** en la Biblioteko, aŭ lanĉu `cartacolibri import PATH`. Ĝi komprenas eksporton de retumilaj legosignoj (`.html`), dosierujon de Obsidian-trezorejo, dosieron Zotero/BibTeX `.bib`, dosierojn Pocket aŭ Raindrop `.csv` kaj eksportojn Evernote `.enex`. Ĉiu ero iĝas malgranda noto en via biblioteko, kiun vi povas serĉi, etikedi kaj citi. Viaj originaloj estas nur legataj.

**Kiel funkcias fluoj?**  
En **Alporti aferojn → Novaĵfluoj**, algluu RSS- aŭ Atom-adreson kaj premu **Aboni**. Kiam vi premas **Kontroli nun** (aŭ lanĉas `cartacolibri feeds poll`), novaj eroj estas konservitaj kiel notoj kaj indeksitaj, do vi povas serĉi kaj demandi pri ili. Nenio funkcias mem en la fono. Vi povas enporti kaj eksporti viajn abonojn kiel OPML.

**Kion faras “kontroli citaĵojn”?**  
Post kiam la AI respondas, CartaColibri relegas ĉiun frazon. Se frazo ne havas citaĵon `[S#]`, aŭ la citita fonto fakte ne enhavas tion, kion la frazo diras, ĝi estas markita `[unsupported]`. Ĝi estas rapida sekureca reto, ne garantio: ankoraŭ malfermu la fonton por ĉio grava.

**Kial TTT-paĝo estis rifuzita?**  
web-grab nur elŝutas publikajn paĝojn. Adresoj en via propra maŝino aŭ privata reto (`localhost`, `192.168.x.x`, `10.x.x.x` kaj similaj) estas rifuzitaj, do TTT-paĝo neniam povas trompi ĝin legi viajn internajn servojn. Se vi vere volas tion, ekzemple por via propra intranet, startu CartaColibri kun `CARTACOLIBRI_GRAB_LOCAL=1`.

## Kiam io misfunkcias

Unue provu `cartacolibri doctor`: ĝi kontrolas vian agordon kaj diras, kion ripari.

| Simptomo | Verŝajna kaŭzo | Kion fari |
|---|---|---|
| `cartacolibri: command not found` | La dosierujo de la programo ne estas en via PATH. | Lanĉu ĝin per ĝia plena vojo, ekzemple `./target/release/cartacolibri`, aŭ uzu la startilon el la portabla zip. |
| La paĝo ne malfermiĝas ĉe `http://127.0.0.1:8765/` | La loka paĝo ne funkcias, aŭ la pordo estas okupita. | Lanĉu `cartacolibri start`. Se la pordo estas okupita, lanĉu `cartacolibri serve --port 8766` kaj malfermu tiun adreson. |
| Vi ne scias, kio misas | Io en la agordo mankas. | Lanĉu `cartacolibri doctor`: ĝi kontrolas la agordon kaj diras, kion ripari. |
| La AI-taskoj diras, ke ili ne povas atingi Colibrì | La motoro Colibrì ne funkcias, aŭ aŭskultas ĉe alia adreso (implicite `http://127.0.0.1:8000`). | Startu ĝin (`coli web --model ~/colibri-models/<model>`), aŭ donu ĝian adreson per `--url`. Dume marku **Senreta reĝimo (sen modelo)**. |
| Novaj dosieroj ne aperas en la serĉo | La indekso ankoraŭ ne vidis ilin. | Alklaku **Ĝisdatigi indekson**, aŭ lanĉu `cartacolibri index`. `cartacolibri watch` tenas ĝin aktuala aŭtomate. |
| Kelkaj dosieroj estas listigitaj sub “Preterlasitaj dosieroj” | Ili estas difektitaj, protektitaj, nesubtenataj aŭ skanaĵoj. | Lanĉu `cartacolibri problems` por vidi kial. Por skanaĵoj, ŝaltu OCR. |
| Skanaĵoj kaj bildoj donas neniun tekston | OCR estas malŝaltita, aŭ `tesseract` ne estas instalita. | Instalu `tesseract` (kaj `pdftoppm` por PDF-oj) kaj aldonu `--ocr`, aŭ agordu `CARTACOLIBRI_OCR=1`. |
| La respondo diras NOT FOUND | La elektitaj dosieroj ne enhavas ĝin. Tio estas intence: ĝi neniam divenas. | Kontrolu, ke la ĝusta grupo estas elektita, reformulu la demandon, aŭ aldonu la mankantajn dosierojn al la grupo. |
| La retumilo web-grab ne malfermiĝas | Sistema komponanto mankas. | Linux: instalu `libwebkit2gtk-4.1`. Windows: instalu la ruligan medion WebView2. Dume `cartacolibri grab URL` funkcias sen ĝi. |
| Via propra skripto ricevas `403 missing X-Colibri-UI header` | Ĉi tio estas sekureca kontrolo, ne eraro. | Sendu la kapon `X-Colibri-UI: 1` kun ĉiu voko al `/carta/*`. |
| La indekso ŝajnas rompita: strangaj rezultoj, mankantaj dosieroj, eraro pri la datumbazo | La indeksdosiero estis damaĝita (ekzemple per kraŝo aŭ plena disko), aŭ malsinkroniĝis kun viaj dosierujoj. | Malfermu **Statistikoj**, premu **Kontroli la indekson** kaj poste **Ripari la indekson**, aŭ lanĉu `cartacolibri verify --repair`. Ĝi rekonstruas la indekson el viaj dosieroj; viaj etikedoj, notoj kaj grupoj estas konservitaj. |
| Dosiero estis preterlasita ĉar ĝi estis “tro malrapida” | Ĝia legado daŭris pli longe ol la tempolimo (implicite 120 sekundoj), kutime pro grandega aŭ difektita PDF aŭ tre granda skanaĵo. | Altigu la limon, ekzemple `CARTACOLIBRI_EXTRACT_TIMEOUT=600`, poste **Ĝisdatigi indekson**. Aŭ dividu / reeksportu la dosieron. La kialo estas montrata sub “Preterlasitaj dosieroj”. |
| “AI-motoro ne funkcias … (404)” | La adreso montras al io, kio ne estas la motoro, aŭ neniu modelo estas ŝargita. | Malfermu ⚙, premu “Trovi la motoron” kaj elektu la adreson, kiun ĝi listigas; ambaŭ `…:8000` kaj `…:8000/v1` funkcias. Certigu, ke modelo estas ŝargita en Colibri Companion. |

## Glosaro per simplaj vortoj

- **Indekso** — Katalogo de la vortoj en viaj dosieroj, konservita por ke serĉoj daŭru palpebrumon anstataŭ relegi ĉion.
- **RAG** — “Retrieval-augmented generation” (generado plifortigita per trovado): unue trovi la gravajn eltiraĵojn en viaj dosieroj, poste lasi la AI respondi uzante nur ilin.
- **Citaĵo [S1]** — Marko kiel [S1] aŭ [S2] en respondo. Ĝi montras la fontdosieron, el kiu la frazo venis, por ke vi povu kontroli ĝin.
- **Grupo** — Nomita listo de dosieroj (projekto, temo), en kiu vi povas serĉi aŭ pri kiu vi povas demandi ree kaj ree.
- **Pordego** — La malgranda TTT-adreso (implicite `http://127.0.0.1:8000`), per kiu CartaColibri parolas kun la motoro Colibrì.
- **Momentkopio** — Konservita HTML-kopio de TTT-paĝo, farita ĉiufoje kiam vi konservas ĝin per web-grab, por ke vi konservu tion, kion ĝi diris tiun tagon.
- **Observi** — Du aferoj: `cartacolibri watch` tenas vian indekson aktuala, kaj `cartacolibri webwatch` reelŝutas paĝojn, kiujn vi sekvas, kaj montras, kio ŝanĝiĝis.

## Privateco kaj sekureco

- **Kie aferoj estas konservataj.** Ĉio, kion CartaColibri skribas, loĝas en unu dosierujo, `<home>`: implicite `~/.cartacolibri`, aŭ la dosierujo en `CARTACOLIBRI_HOME`. Interne: `index.sqlite` (la serĉa indekso), `groups.json`, `library/uploads/` (dosieroj, kiujn vi alŝutas), `outputs/` (rezultoj, kiujn vi elektis konservi), `snapshots/` kaj `web.json` (konservitaj TTT-paĝoj), `highlights.json`, `watch.json`, `settings.json` kaj `clip.token` (sekreto por la legosigno: ne dividu ĝin).
- **Viaj originaloj estas nurlegaj.** CartaColibri legas viajn dokumentojn kaj neniam ŝanĝas, movas aŭ forigas ilin.
- **La paĝo estas nur loka.** La servilo aŭskultas nur ĉe `127.0.0.1`, do aliaj komputiloj en via reto ne povas atingi ĝin. Ĝi ankaŭ rifuzas petojn, kies adreso aŭ origino ne estas loka.
- **La kapo `X-Colibri-UI`.** Ĉiu voko, kiun la paĝo faras al sia propra servilo, portas ĉi tiun kapon. TTT-paĝo, kiun vi vizitas en alia langeto, ne povas aldoni ĝin, do ĝi ne povas igi vian retumilon piki la lokan aplikaĵon malantaŭ via dorso.
- **Nenio forlasas `127.0.0.1` krom tio, kion vi petas.** Neniu telemetrio, neniu analizado, neniu nubo. web-grab nur elŝutas la adresojn, kiujn vi donas al ĝi (kaj la paĝojn, kiujn vi elektis observi), kaj `cartacolibri doctor --check-update` petas de api.github.com la liston de eldonoj nur kiam vi rulas ĝin. La prezenta retejo ankaŭ ŝargas nenion de aliaj serviloj.
- **Historio estas implicite malŝaltita.** La historio de la retumilo web-grab ekzistas nur se vi ŝaltas ĝin (`cartacolibri history on`), restas sur via disko, kaj `cartacolibri history clear` forviŝas ĝin.

## Honesta stato

CartaColibri estas ĉe versio **0.2** (la unua stabila versio): ĝi funkcias, sed atendu malglataĵojn kaj konservu sekurkopiojn de ĉio grava. Linukso estas la plej bone testita platformo: la retumilo web-grab tie estas mem-testata en CI. Sur **Windows kaj macOS** la retumilo estas kompilata en CI, sed **neniam estis ruligita permane**. La aŭtomataj kontroloj ĉe GitHub (CI) sukcesas sur Linux, Windows kaj macOS. Viaj dokumentoj estas sekuraj ĉiuokaze, ĉar ili estas nur legataj. Porteblaj elŝutoj por Linux, Windows kaj macOS troviĝas en la paĝo **Releases** de GitHub.

## Sekureco

Ĉu vi trovis vundeblecon? Bonvolu raporti ĝin private, kiel priskribite en [SECURITY.md](../../SECURITY.md); bonvolu ne unue malfermi publikan raporton. Kiel la servilo defendas sin (nur loopback, la kapo `X-Colibri-UI`, neniuj privataj adresoj en web-grab, nurlegaj originaloj) estas skribita en la [docs/threat-model.md](../threat-model.md).

## Licenco kaj dankoj

CartaColibri estas eldonita sub la **Apache-2.0-licenco**. Ĝi estas clean-room Rust-realigo: ĝi parolas kun la motoro [Colibrì](https://github.com/JustVugg/colibri) (JustVugg, Apache-2.0) nur tra ĝia publika HTTP-pordego kaj enhavas neniom da ĝia kodo. La indeksa kaj serĉa tavolo sekvas la konduton priskribitan en la publika manlibro de DocFetcher; neniu kodo de DocFetcher estas uzata. La retumilo web-grab estas konstruita sur la propra webview de la operaciumo kaj enhavas neniom da Falkon-kodo.

**Alexandru-Ionuț Chiuță** · **Alexandru Dumbrava** (kunaŭtoro)

## Pli

[Plena dokumentaro](../cartacolibri.md) · [Motoro Colibrì](https://github.com/JustVugg/colibri) · [Kontribui](../../CONTRIBUTING.md) · [📄 Ilustrita PDF-lernilo](CartaColibri-Tutorial.eo.pdf)

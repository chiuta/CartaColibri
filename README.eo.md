<p align="center"><img src="assets/cartacolibri-logo.png" width="320" alt="CartaColibri — Loka AI-biblioteko"></p>

<p align="center"><b>Viaj dokumentoj, serĉeblaj kaj klarigitaj — 100 % lokaj.</b></p>

<p align="center">[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · <b>Esperanto</b> · [Latina](README.la.md)</p>

CartaColibri estas loka AI-biblioteko konstruita sur la motoro Colibrì. Ĝi indeksas la dosierujojn, kiujn vi elektas, lasas vin serĉi en ili en unu momento, kaj poste petas lokan lingvomodelon resumi, ĉerpi datumojn el, aŭ sintezi grupojn de viaj dosieroj — ĉiam citante la fontan dosieron. Nenio forlasas vian komputilon, kaj viaj originaloj neniam estas modifataj.

## Viaj unuaj 5 minutoj

Neniu sperto necesas. Tri paŝoj kaj vi serĉos kaj resumos viajn proprajn dosierojn.

1. **Startigu ĝin.** Malpaku la porteblan zip-dosieron kaj lanĉu la lanĉilon, aŭ tajpu `cartacolibri start` en terminalo. Via retumilo montras la lokan paĝon, `http://127.0.0.1:8765/`.
2. **Aldonu dosierujon.** En la paĝo malfermu **Library**, tajpu dosierujan vojon kiel `~/Documents` kaj alklaku **Add folder**. La unua indeksado de granda dosierujo povas daŭri kelkajn minutojn. Viaj dosieroj estas nur legataj, neniam ŝanĝataj.
3. **Serĉu, poste demandu.** Malfermu **RAG-fetch**, serĉu vorton, marku kelkajn dosierojn kaj kreu grupon. Poste malfermu **RAG-CARTA**, elektu **Summarize** kaj alklaku **Run**. Ĉu ankoraŭ neniu AI-modelo instalita? Marku **Offline mode (no model)** kaj provu ĉiaokaze.

Ĉu vi preferas la terminalon? La samaj tri paŝoj:

```bash
cartacolibri start                 # step 1 - leave this window open (use a second one for the rest)
cartacolibri add ~/Documents       # step 2
cartacolibri group set Demo ~/Documents
cartacolibri summarize "main points" --group Demo --mock   # step 3 - --mock = no AI model needed
```

## Kion ĝi faras

- **Library** — ĉiu loka dokumento kun sia loko; aldonu aŭ forigu dosierujojn, alŝutu dosierojn, rigardu ilin, laŭvole konservu OCR-tekston.
- **RAG-fetch** — inkrementa plenteksta indekso laŭ la stilo de DocFetcher (vortoj, “frazoj”, prefikso*, AND/OR/NOT, filtriloj laŭ tipo, grandeco, loko) kaj reuzeblaj **grupoj** de dosieroj.
- **RAG-CARTA** — tri lokaj taskoj super grupo: **summarize** (resumi), **extract** (ĉerpi; tabelo aŭ JSON, “NOT FOUND” anstataŭ divenoj), **synthesize** (sintezi; temoj, komunaj punktoj, kontraŭdiroj). Ĉiu respondo citas [S1], [S2]… kaj listigas siajn fontojn.
- **Privata laŭ dezajno** — neniu nubo, neniu telemetrio; originaloj estas nur legataj. 27 lingvoj: EN, RO, FR, IT, ES, PT, DE, HU, UK, TR, CRH, RU, SR, SK, BG, HR, EL, YI, CS, PL, HY, RUE, SQ, MK, RMY, EO, LA.
- **web-grab** — eta retumilo en Rust (clean-room) kun langetoj, kiu konas vian bibliotekon: insigno kiam paĝo jam estas konservita (kaj kiam ĝi ŝanĝiĝis), rilataj dokumentoj dum vi retumas, konservo per unu alklako, demandoj al via loka Colibrì pri paĝo — aŭ tra ĉiuj malfermitaj langetoj, kun citaĵoj. Komando kaj legosigno-programeto (bookmarklet) kovras aliajn retumilojn. Ankaŭ: 🖍 emfazoj konservitaj kun la paĝo, 👁 observataj paĝoj kun diferenco de tio, kio ŝanĝiĝis (`cartacolibri webwatch`), HTML-momentfoto de ĉiu konservo, laŭvola serĉebla historio (`cartacolibri history on`), 🗂📝📊 resumi aŭ ĉerpi tra langetoj, kaj `?question` en la adresobreto por demandi vian tutan bibliotekon.

## Potencaj funkcioj

- **Find** — viva progresa stango dum indeksado; “ĉu vi celis…?” por tajperaroj, kun sugestaj ĉipoj kiam nenio kongruas; duplikatoj listigitaj, kaj klara kialo por ĉiu transsaltita dosiero. Tajpu filtrilojn rekte en la kampo (`ext:pdf`, `path:`, `size:>1mb`, datoj `after:`/`before:`, `re:` regulaj esprimoj), marku **Smart search** por aldoni rilatajn vortojn, kaj vidu kiom da trafoj havas ĉiu dosiertipo.
- **Organize** — etikedoj, stelo kaj privata noto sur ĉiu dokumento; ili postvivas reindeksadon. Vidu rilatajn dokumentojn, tion kion vi malfermis lastatempe kaj plej ofte, kaj konservu serĉojn kiel inteligentajn kolektojn.
- **14 tasks** — compare, timeline, glossary, outline, actions, FAQ, flashcards, quiz, translate, explain, contradictions, plus summarize, extract kaj synthesize. Marku **verify citations** por marki frazojn, kiujn la fontoj ne subtenas, kaj elektu la lingvon de la respondo.
- **Chat** — faru postdemandojn tra via tuta biblioteko aŭ unu grupo. Respondoj citas siajn fontojn, aŭ honeste diras “not found in your documents” anstataŭ diveni. Ĉiu respondo montras **Grounding**-poentaron kaj markas frazojn aŭ nombrojn, kiujn la fontoj ne subtenas. Marku “Each question on its own” por neniu memoro, aŭ limigu la dokumentojn al tempoperiodo.
- **Share and safeguard** — eksportu grupon, etikedon aŭ serĉon kiel Markdown, CSV, JSON aŭ zip, kun citaĵoj; Stats-vido kun diagramoj kaj templinio; unudosiera Backup kun kontrolsumoj; Check/Repair por la indekso.
- **Bring things in** — importu retumilajn legosignojn, Obsidian-dosierujon, Zotero/BibTeX, Pocket/Raindrop CSV aŭ Evernote-eksportojn, kaj sekvu RSS/Atom-fluojn (OPML enen kaj eksteren): ili fariĝas serĉeblaj notoj. Retpoŝto, kalendaro, subtekstoj kaj kajeroj ankaŭ estas indeksataj.
- **Insight** — “Conflicts” (sama frazo, malsama nombro aŭ dato), “Topic map” (veziketoj), “What's new” ekde dato, “Compare 2” dokumentoj, “Names & numbers” (retpoŝtadresoj, ligiloj, sumoj, datoj, telefonoj), “Dossier” pri nomo, kaj “Fact-check my text” kontraŭ via biblioteko.
- **Automate and connect** — `digest` reruligas konservitan serĉon kaj raportas nur tion, kio estas nova (ripeti, aldoni al dosiero, resumi, aŭ konservi retpoŝtan dosieron); `mcp` lasas aliajn AI-aplikaĵojn serĉi, legi, demandi, kontroli faktojn kaj konsulti dosierojn en via biblioteko, nur legeble.
- **Copies and dates** — “Duplicates” (dokumentoj, kiuj estas kopioj aŭ preskaŭ-kopioj, kun la grado de simileco) kaj “Chronology” (ĉiu datita frazo en tempo-ordo).

## Novaĵoj en 0.2.0-alpha.13

- **Mana skribo: kurbaj, renversitaj kaj liniitaj paĝoj legiĝas pli bone** — Oblikve fotita paĝo unue rektiĝas, la liniaro de kajero estas forigita, kaj tablo kaj malplenaj marĝenoj estas detranĉitaj, tiel ke la skribo plenigas la bildon. Se la unua strio ne legiĝas kiel lingvo, la paĝo estas provata turnita je kvarono, duono kaj tri kvaronoj, kaj la plej bona pozicio estas konservita: flanke farita foto aŭ renverse enigita skanaĵo ne plu revenas kiel sensencaĵo. Altaj paĝoj estas tranĉitaj inter tekstlinioj, neniam tra unu, kaj la legaĵoj de ĉiu strio estas komparataj aparte, tiel ke longa paĝo estas kontrolata linio post linio. Nomoj el `handwriting-words.txt` estas restarigitaj al via literumo kiam la legado skribis ilin sen diakritikoj aŭ kun unu litero erara, rumanaj ș kaj ț ĉiam aperas kun la komo (neniam kun la cedilo), la babilado de la modelo, senfina ripetado kaj nevideblaj signoj estas forigitaj, kaj la instigo nun konas la skribon kaj malnovan ortografion de la lingvo (Kurrent por la germana, pli malnova rumana). Por la plej zorga legado agordu `COLI_HANDWRITING_QUALITY=max`: tria, alt-kontrasta legado, ĉiu el la tri petita alimaniere (litero post litero, ciferoj kaj datoj unue), kaj voĉdono.

## Novaĵoj en 0.2.0-alpha.3 ĝis alpha.12

- **Filtriloj rekte en la serĉokampo** — Tajpu `ext:pdf`, `path:contracts`, `size:>1mb`, `after:2025-01`, `before:2025-06-30` aŭ `re:INV-\d+` (regula esprimo) apud viaj vortoj kaj la rezultoj mallarĝiĝas. Ili funkcias en la retpaĝo, en la komandlinio kaj tra la API.
- **Smart search** — Marku “Smart search” kaj via loka AI aldonas kelkajn sinonimojn kaj rilatajn vortojn (kiel simpla OR, tiel ke ĝustaj kongruoj ankoraŭ rangas unue). La aldonaj vortoj estas montrataj sub la kampo. Sen funkcianta motoro vi simple ricevas la ordinaran serĉon.
- **Unudemanda babilo** — Marku “Each question on its own” kaj la babilo forgesas pli fruajn demandojn: ĉiu respondo venas nur el viaj dokumentoj, kun siaj fontoj.
- **MCP-servilo por aliaj AI-aplikaĵoj** — `cartacolibri mcp` lasas aliajn AI-aplikaĵojn serĉi en via biblioteko, legi dokumenton kaj fari demandojn pri ĝi per la Model Context Protocol. Ĝi estas nur legebla, funkcias en via komputilo kaj atingas nur dokumentojn, kiujn serĉo liveris.
- **Kompendio de novaĵoj** — `cartacolibri digest NAME` reruligas konservitan serĉon kaj raportas nur la dokumentojn aperintajn ekde la lasta fojo. Aldonu `--every 60` por ripeti ĉiuhore, `--out report.md` por aldoni al dosiero kaj `--summarize` por ricevi mallongan resumon de via loka AI.
- **Sciu kiom fidi respondon** — Ĉiu babila respondo nun montras “Grounding”-poentaron: kiom de ĉiu frazo efektive troviĝas en la fontoj, kiujn ĝi citas, kun frazoj duoble kontrolendaj kaj nombroj, kiuj aperas en neniu fonto.
- **Komparu du dokumentojn, kaj vidu ĉiun nomon kaj nombron** — Marku du dokumentojn kaj premu “Compare 2” por vidi, frazo post frazo, kio diferencas inter du versioj. “Names & numbers” listigas ĉiun retpoŝtadreson, ligilon, monsumon, daton kaj telefonnumeron tra via biblioteko, kaj kie ĝi aperas. En la komandlinio: `compare` kaj `entities`.
- **Rimarku kontraŭdirojn, vidu la mapon de temoj, sekvu kio ŝanĝiĝis** — “Conflicts” listigas frazojn en malsamaj dokumentoj, kiuj konsentas krom nombro aŭ dato (500 kontraŭ 550). “Topic map” grupigas viajn dokumentojn laŭ tio, pri kio ili temas. “What's new” listigas kio ŝanĝiĝis ekde dato. En la komandlinio: `conflicts`, `topics`, `changes --since`.
- **Faktkontrolu vian propran tekston kontraŭ via biblioteko** — Algluu malneton en “Fact-check my text” kaj ĉiu frazo estas markita kiel subtenata, parte subtenata, nombroj malsamas aŭ ne trovita, kun la plej bona pruvo el viaj dokumentoj. “Dossier” kolektas ĉion, kion via biblioteko diras pri nomo aŭ termino, kun ĝiaj datoj kaj sumoj. Aliaj AI-aplikaĵoj ricevas ambaŭ per la MCP-servilo.
- **Demandu pri tempoperiodo, kaj ricevu kompendiojn per retpoŝta dosiero** — En la babilo elektu “Documents from … to …” kaj la respondo venas nur el dokumentoj modifitaj en tiu periodo (CLI: `chat --since --until`). La temmapo nun estas bildo de veziketoj, kiujn vi povas alklaki. `digest --mail-to you@example.org` ankaŭ konservas ĉiun raporton kiel retpoŝtan dosieron en la elirkesta dosierujo; aldonu `--sendmail` por transdoni ĝin al la propra retpoŝtprogramo de via komputilo. Nenio alia forlasas vian komputilon.
- **Konektu la babilservojn, kiujn vi konas, kaj komparu ilin** — `cartacolibri providers` listigas Ollama, LM Studio, Mistral, OpenAI, Gemini, Cohere, NVIDIA, Claude kaj Meta; `--provider NAME:MODEL` uzas unu en babilo kaj taskoj, kaj `versus` demandas plurajn la saman demandon super la samaj fragmentoj. Nubaj servoj bezonas `--allow-cloud` kaj ŝlosilon, ĉar viaj fragmentoj estas senditaj al ili.
- **Babila historio, kaj butono al la retumilo web-grab** — Sub la babilo nun troviĝas listo de viaj pasintaj konversacioj: serĉu ilin, malfermu unu por legi ĝin kaj daŭrigi kie vi haltis, forigu unu aŭ ĉiujn. Ili estas konservataj nur en via retumilo. En “Bring things in” nova butono malfermas la retumilon web-grab sur la sama biblioteko. Vi ankaŭ povas konservi la tutan historion kiel unu dosieron kaj reimporti ĝin; ĝi estas la sama malferma formato, kiun uzas Colibri Companion ([docs/CHAT-HISTORY.md](../CHAT-HISTORY.md)).
- **OCR per LegatorOCR, “Delete selected”, legeblaj kialoj de transsalto** — Skanaĵoj kaj fotoj nun povas esti legataj per LegatorOCR, la sama programo, kiun uzas Colibri Companion (tesseract ankoraŭ funkcias). Nova butono “Delete selected”, `cartacolibri forget` kaj ✕ apud transsaltitaj dosieroj forigas ilin definitive el la biblioteko, sen tuŝi la dosierojn. La kialoj, pro kiuj dosiero estis transsaltita, nun aperas en via lingvo, kaj la limo de 80 MB por grandeco povas esti altigita per CARTACOLIBRI_MAX_FILE_MB.
- **Trovu kopiojn, kaj legu vian bibliotekon kiel templinion** — “Duplicates” listigas dokumentojn, kiuj estas kopioj aŭ preskaŭ-kopioj unu de la alia, kun la grado de simileco. “Chronology” metas ĉiun datitan frazon de via biblioteko en tempo-ordon, kun la dokumento, de kiu ĝi venas. En la komandlinio: `dupes`, `chronology`.
- **Serĉo laŭ senco, mezuru vian serĉon, pli da formatoj** — `embed` preparas sencoserĉon per la enkorpigo-modelo (embedding model) de via loka motoro; `search --mode hybrid` poste trovas tekstojn, kiuj uzas aliajn vortojn ol via demando, kaj `eval` mezuras kiom bone ĉiu reĝimo trovas tion, kion vi atendas. Novaj formatoj: tar kaj tar.gz, OpenDocument-kalkultabeloj kaj prezentoj, makroebligitaj Office-dosieroj, kaj malnovaj doc, xls kaj ppt per antiword, catdoc aŭ LibreOffice. Ilaroj por la tuta biblioteko (nomoj kaj nombroj, kopioj, konfliktoj, temoj) iris de minutoj al malpli ol sekundo ĉe 20 000 dokumentoj, kaj filtriloj nun vidas la tutan bibliotekon.
- **Butonoj, kiuj diras la veron, kaj ne plu 10-minuta limo** — “Open the web-grab browser” nun kontrolas, ke la retumilo vere malfermiĝis kaj, se ne, montras la kialon, kiun ĝi donis. Nova butono “Open LegatorOCR” apud la OCR-opcioj malfermas la fenestron de LegatorOCR. Longa tasko aŭ babilo (granda modelo sur granda grupo povas daŭri multajn minutojn) ne plu estas haltigata de la paĝo post 10 minutoj kun “The operation was aborted”: nur la propra limo de la motoro validas, kaj tempilo montras kiom longe ĝi funkcias.
- **LegatorOCR trovas sian vojon, kaj legas larĝajn skanaĵojn tutajn** — CartaColibri nun serĉas LegatorOCR apud si mem, en dosierujo `App` kaj en la dosierujoj de malpakita elŝuto, kaj rimarkas kopion, kiun vi aldonas sen restartigo. Larĝaj JPG-skanaĵoj ne plu estas tranĉataj en du, tiel ke neniu linio perdiĝas, kaj skanitaj PDF-oj estas legataj per OCR eĉ kiam poppler estas instalita. “Open LegatorOCR” ankaŭ kreas dosierujon `from-legatorocr`, kiu apartenas al via biblioteko: konservu tie PDF aŭ tekston kaj ĝi aliĝas al la biblioteko ĉe la sekva indeksado.
- **Konservu de LegatorOCR rekte en vian bibliotekon** — Kiam LegatorOCR estas malfermita el CartaColibri, ĝia menuo File nun proponas “Save PDF to the CartaColibri library”. La PDF iras en la dosierujon `from-legatorocr` de via biblioteko sen dosiera dialogo (ekzistanta nomo ricevas -2, -3, … tiel ke nenio estas anstataŭigata) kaj estas indeksata kun la ceteraj. Tio bezonas version de LegatorOCR enhavantan la novan menueron; pli malnovaj versioj ankoraŭ funkcias, vi simple konservas mane en tiu dosierujo.
- **Ordigu la bibliotekon kaj la rezultojn laŭ ajna kolumno** — Alklaku kolumnan titolon en la biblioteka listo aŭ en la serĉrezultoj por ordigi: nomo de A al Z, tipo, grandeco (plej granda unue) aŭ loko. Dua alklako inversigas la ordon, tria restarigas la originalan ordon (por rezultoj: laŭ graveco). La sago en la titolo montras la direkton, la titoloj funkcias per la klavaro (Tab, poste Enter aŭ Space) kaj ekranlegiloj anoncas la ordon.
- **Kion LegatorOCR konservas, aliĝas al la biblioteko memstare, kaj vi povas renomi dokumentojn** — Dosieroj konservitaj de LegatorOCR en la dosierujon `from-legatorocr` de la biblioteko nun estas kaptataj aŭtomate: ene de kelkaj sekundoj post kiam la dosiero estas kompleta, ĝi estas indeksata kaj aperas en la listo, kaj mesaĝo diras kiom alvenis. Ne necesas premi “Update index”. Nova butono Rename apud Delete selected renomas la dosieron mem en ĝia propra dosierujo (la finaĵo estas konservata, jam uzata nomo estas rifuzata) kaj la biblioteka ero kaj ĉiu grupo, kiu ĝin listigas, sekvas, tiel ke nenio estas reindeksata.
- **Legu manskribitajn leterojn kaj konservu nur la eventojn** — Ŝaltu “Read handwriting” (en la flanka panelo, aŭ `--handwriting`, aŭ `CARTACOLIBRI_HANDWRITING=1`) kaj fotoj aŭ skanaĵoj de manskribitaj leteroj estas senditaj al via propra AI-motoro, kiu rigardas la bildon kaj skribas la tekston; tiu teksto estas indeksata kaj serĉebla kiel ĉiu dokumento. Se la modelo ne povas vidi bildojn, la ordinara OCR estas uzata. Nova tasko, Letters: events only (`cartacolibri task letters`), poste verkas resumon, kiu konservas nur kio okazis — kiu, kio, kiam, kie — kaj lasas for salutojn, sentojn kaj opiniojn; vorto, kiun la modelo ne povis legi, restas [illegible] kaj neniam estas divenata. La modelo estas la unua, kiun via motoro listigas, aŭ `COLI_VISION_MODEL`. Por legi kiel eble plej bone, la bildo unue estas rektigita kaj ĝiaj ombroj egaligitaj, altaj paĝoj estas tranĉitaj en interkovrantajn striojn, ĉiu paĝo estas legata dufoje (plibonigita kaj ordinara) kaj la du legaĵoj estas komparataj vorto post vorto; dubindaj vortoj estas markitaj [?word], kaj nomoj, nombroj kaj datoj neniam estas divenataj. La plej bona vidmodelo, kiun via motoro listigas, estas elektata memstare, listo de nomoj kaj lokoj en `handwriting-words.txt` (unu po linio, en la datuma dosierujo de CartaColibri) helpas la modelon literumi ilin, `COLI_HANDWRITING_LANG` diras al ĝi la lingvon, kaj ĉiu legado estas konservata tiel ke paĝo neniam estas legata dufoje. TIFF- kaj BMP-bildoj ankaŭ funkcias, kaj `COLI_HANDWRITING_QUALITY=fast` interŝanĝas zorgon kontraŭ rapideco. La bildoj iras nur al motoro en ĉi tiu komputilo aŭ via loka reto (ie alie bezonas `COLI_ALLOW_CLOUD=1`), malplena paĝo neniam estas sendata al la modelo, kaj paĝo, kiu malsukcesas duonvoje, rekomencas kie ĝi haltis.

## Novaĵoj en 0.2.0-alpha.2

- **La adreso de la motoro simple funkcias** — `http://127.0.0.1:8000` kaj `http://127.0.0.1:8000/v1` ambaŭ taŭgas. CartaColibri legas la liston de modeloj el `/v1/models`, memstare elektas la ŝargitan modelon kaj ne plu bezonas paĝon `/health`. Tio riparas la mesaĝon “AI engine not running (404)”.
- **Ĝi trovas vian AI memstare** — CartaColibri serĉas funkciantan motoron en ĉi tiu komputilo: la propraj agordoj de Colibri Companion, eltrova dosiero, poste la kutimaj lokaj pordoj (8000, 8080, 11434, 1234, 8001, 5000). Nur loopback-adresoj estas iam enketataj. Malfermu ⚙ por vidi kio estis trovita, aŭ premu “Start Colibri Companion”.
- **Viva stato kaj rapido** — La kaplinio montras la funkciantan modelon kaj ĉu ĝi estis trovita aŭtomate, refreŝigata ĉiujn kelkajn sekundojn. Sub ĉiu respondo vi vidas la uzitajn tokenojn kaj la rapidon; sub 3 tokenoj/s vi ricevas sugeston elekti pli malgrandan modelon. Petoj iras al la motoro unu post alia.
- **Retpaĝoj el la importa dialogo** — En “Bring things in” la novaĵfluoj cedis lokon al web-grab: algluu adreson kaj konservu la paĝon kiel unu mem-enhavan HTML- aŭ MHTML-dosieron en via biblioteko. Fluoj ankoraŭ estas tie, faldite for.
- **Tri butonoj en la retumilo web-grab** — “Save to folder” konservas la tekstan kopion en via biblioteko, “Grab website HTML” konservas la paĝon (Shift+klako por MHTML), “PDF” presas ĝin al PDF. PDF estas silenta en Linukso; en Windows kaj macOS la presa dialogo malfermiĝas kaj vi elektas “Save as PDF”.
- **Konservitaj paĝoj estas serĉeblaj** — `.mhtml`- kaj `.html`-dosieroj estas indeksataj kun la ĝusta signaro, tiel ke konservita paĝo estas trovata kiel ajna dokumento. Partoj de paĝo, kiuj loĝas ĉe privataj adresoj, neniam estas elŝutataj aŭ ligataj.

## Rapida komenco

Konstruu ĝin (aŭ prenu la porteblan zip-dosieron) kaj startigu la lokan paĝon. Por la AI-taskoj ruligu ankaŭ la motoron Colibrì kun modelo, kiu taŭgas por via RAM (vidu ĝiajn dokumentojn):

```bash
git clone https://github.com/chiuta/CartaColibri
cd CartaColibri
cargo build --release                       # Rust 1.90+, or use the portable zip
./target/release/cartacolibri serve         # then open http://127.0.0.1:8765/
coli web --model ~/colibri-models/<model>   # Colibrì engine, only for the AI tasks
```

Aŭ uzu la komandlinion, sen bezono de modelo por provi (`--mock` estas senreta rezerva reĝimo):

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
| `start [--folder F] [--port N] [--no-open] [--no-serve]` | Gvidata starto: elektu dosierujon, indeksu ĝin, malfermu la retpaĝon. |
| `doctor` | Kontrolas la motoron, OCR, PDF-ilojn, diskon kaj pordon, kaj presas la precizan riparon por ĉiu problemo. |
| `add FOLDER`, `remove FOLDER`, `folders`, `index [FOLDER]`, `problems` | Registru aŭ forgesu dosierujon (dosieroj neniam estas tuŝataj), listigu dosierujojn, reindeksu, kaj listigu dosierojn, kiuj ne povis esti legitaj. |
| `watch [--interval S]` | Tenas la indekson aktuala: reskanas la dosierujojn ĉiujn S sekundojn. |
| `search QUERY [--ext pdf,txt] [--min-kb N] [--max-kb N] [--path P] [--group G] [--mode bm25\|semantic\|hybrid] [--json]` | Serĉas en la biblioteko. Vortoj, "frazoj", prefikso*, AND/OR/NOT, kaj filtriloj rekte en la serĉo: `ext:pdf` `path:contracts` `size:>1mb` `after:2025-01` `before:2025-06-30` `re:INV-\d+`. |
| `list [--group G] [--json]`, `group set/list/show/rm/from-search` | Listigas dokumentojn; grupoj estas nomitaj aroj de dokumentoj, kiujn vi povas serĉi aŭ pri kiuj demandi. |
| `summarize`, `extract`, `synthesize` (same options as `task`, with `--fields`) | Mallongigoj por la tri ĉefaj taskoj: resumi ĉiun dokumenton, ĉerpi kampojn, aŭ kombini plurajn en unu respondon. |
| `grab URL`, `bookmarklet` | Konservas retpaĝon en la bibliotekon (HTML, MHTML aŭ PDF); la legosigno-programeto (bookmarklet) faras tion el ajna retumilo. |
| `serve [--port N] [--url ENGINE]` | Startigas la retpaĝon en ĉi tiu komputilo (http://127.0.0.1:PORT). |
| `completions bash\|zsh\|fish\|powershell`, `import-json FILE` | Presas skripton por tabuluma kompletigo por via ŝelo; reimportas etikedojn, stelojn, notojn kaj grupojn eksportitajn kiel JSON. |
| `task NAME [request] --group G \| --tag T \| --query Q [--mock] [--verify] [--lang xx] [--save md\|html\|txt]` | la 14 taskoj (compare, timeline, glossary, outline, actions, faq, flashcards, quiz, translate, explain, contradictions, summarize, extract, synthesize); `--verify` markas frazojn, kies `[S#]` la teksto ne subtenas |
| `chat [--group G] [--since DATE] [--until DATE] [--lang xx] [--fallback]` | plurvicaj demandoj super via biblioteko; respondoj estas citataj, aŭ diras “not found in your documents” |
| `tag add/rm/list/show`, `star [--off]`, `note` | via propra organizo, konservata tra reindeksadoj |
| `saved add/list/run/rm` | konservitaj serĉoj / inteligentaj kolektoj |
| `recent`, `related PATH` | kion vi malfermis lastatempe; similaj dokumentoj |
| `export [--saved NAME] --format md\|csv\|json\|zip` | kunhavigu grupon, etikedon aŭ konservitan serĉon kun citaĵoj |
| `backup OUT [--index]`, `backup-check ZIP`, `restore ZIP` | unudosiera sekurkopio kun kontrolsumoj; kontrolu ĝin; restarigu ĝin |
| `verify [--repair]` | kontrolu la indekson; kun `--repair`, rekonstruu ĝin el viaj dosieroj |
| `stats`, `timeline` | nombroj pri via biblioteko; dokumentoj laŭ monato |
| `import PATH` | legosignoj `.html`, Obsidian-dosierujo, `.bib`, Pocket/Raindrop `.csv`, Evernote `.enex` |
| `feeds add/list/rm/poll`, `feeds opml-import/opml-export` | RSS/Atom-abonoj konservitaj kiel notoj |
| `webwatch`, `history` | observataj retpaĝoj kun diferenco; laŭvola retuma historio |
| `forget PATH… \| --list \| --undo PATH…` | Forigas dosierojn definitive el la biblioteko (same kiel “Delete selected” en la retpaĝo): la dosieroj mem neniam estas tuŝataj kaj reindeksado ne revenigas ilin. `--list` montras ilin, `--undo` readmetas ilin. |
| `providers [--json]` | Listigas la babilservojn, kiujn vi povas konekti (Ollama, LM Studio, Mistral, OpenAI, Gemini, Cohere, NVIDIA, Claude, Meta) kaj kiuj estas pretaj. Uzu unu per `--provider NAME[:MODEL]` ĉe `chat`, `task`, `summarize`…; nubaj ankaŭ bezonas `--allow-cloud` kaj ŝlosilon, ĉar viaj fragmentoj estas senditaj al ili. |
| `versus "QUESTION" [--providers mock,colibri,ollama:llama3.2,mistral:MODEL…] [--group G] [--lang xx] [--allow-cloud] [--json]` | Demandas plurajn modelojn la saman demandon super la samaj fragmentoj kaj komparas ilin: tempo, longo, citaĵoj kaj kiom da citaĵoj ŝajnas nesubtenataj, poste ĉiu respondo. |
| `digest NAME [--every MIN] [--out FILE.md] [--summarize] [--all] [--mail-to ADDR [--sendmail]]` | Reruligas konservitan serĉon kaj raportas nur la dokumentojn novajn ekde la lasta fojo; ripetas, aldonas al dosiero, resumas per via loka AI, aŭ konservas retpoŝtan dosieron en la elirkesta dosierujo. |
| `entities [--kind email\|url\|money\|date\|phone] [--group G] [--json]` | Ĉiu retpoŝtadreso, ligilo, monsumo, dato kaj telefonnumero menciita en viaj dokumentoj, kun la dokumentoj, en kiuj ili aperas. |
| `compare A B [--json]` | Komparas du dokumentojn frazo post frazo: kiom similaj ili estas kaj kio estas nur en unu el ili (A kaj B estas vojoj aŭ iliaj finaĵoj). |
| `conflicts [--group G] [--json]` | Paroj de frazoj en malsamaj dokumentoj, kiuj konsentas krom nombro aŭ dato (500 kontraŭ 550): kandidatoj por kontrolo, ne verdiktoj. |
| `dupes [--group G] [--min 0.6] [--json]` | Trovas dokumentojn, kiuj estas kopioj aŭ preskaŭ-kopioj unu de la alia (eksportoj, malnetoj, sama dosiero konservita dufoje), kun la grado de simileco kaj kiom el la pli malgranda troviĝas en la alia. |
| `chronology [--group G] [--limit N] [--json]` | Ĉiu datita frazo de la biblioteko en tempo-ordo, kun la dokumento, de kiu ĝi venas (datoj kiel 2025-03-12, 12.03.2025 aŭ 12/03/2025, tago unue; aŭ kun monatnomo en ĉiu el la 8 lingvoj: 12 March 2025, 12 martie 2025). La monata dokumentnombro estas `timeline`. |
| `embed [--embed-model M] [--batch 32] [--limit N] [--reset] [--mock] [--json]` | Preparas sencoserĉon: la enkorpigo-modelo (embedding model) de via loka motoro igas ĉiun fragmenton vektoro konservita en la propra indekso de la biblioteko. Inkrementa (nur novaj aŭ ŝanĝitaj fragmentoj), rekomencebla (`--limit`), kaj nenio forlasas vian maŝinon. Poste `search --mode semantic` aŭ `--mode hybrid` (vortoj kaj senco kunfanditaj) trovas tekstojn, kiuj uzas aliajn vortojn ol via demando. |
| `eval FILE [--modes bm25,semantic,hybrid] [--json]` | Mezuras kiom bone la serĉo trovas tion, kion vi atendas. FILE havas unu demandon por linio kun la atendataj dosieroj (`question<TAB>file1,file2`) aŭ estas JSON (`[{"q": "...", "expect": ["lease.txt"]}]`). Presas hit@1, hit@5, hit@10 kaj MRR por ĉiu reĝimo, kaj la demandojn, kiuj ne estis trovitaj. |
| `topics [--json]` | Grupigas la dokumentojn laŭ tio, pri kio ili temas (iliaj plej karakterizaj vortoj). |
| `dossier TERM [--json]` | Ĉio, kion la biblioteko diras pri nomo aŭ termino: fragmentoj laŭ dokumento, plus la datoj kaj sumoj trovitaj en ili. |
| `changes --since DATE [--json]` | Dokumentoj modifitaj ekde dato (YYYY, YYYY-MM aŭ YYYY-MM-DD), plej novaj unue. |
| `factcheck FILE\|- [--json]` | Kontrolas vian tekston kontraŭ la biblioteko: ĉiu frazo estas markita kiel subtenata, parta, nombroj malsamas aŭ ne trovita, kun la plej bona pruvo. |
| `mcp [--url ENGINE] [--mock]` | MCP-servilo super stdio por ke aliaj AI-aplikaĵoj povu serĉi, legi, demandi, faktkontroli kaj konsulti dosierojn en via biblioteko (nur legeble). |

## Kiel ĉio kunfunkcias

Tavolo 0 — viaj dosierujoj (nur legeblaj) → RAG-fetch — indekso, serĉo, grupoj → RAG-CARTA — AI-taskoj per la motoro Colibrì.

## Oftaj demandoj

**Kion signifas “loka”?**  
Ĉio funkcias en via propra komputilo: la paĝo, la serĉa indekso kaj la AI-modelo. Ĝi funkcias kun malkonektita retkablo. La sola escepto estas web-grab, kiu elŝutas la retpaĝojn, kiujn vi petas.

**Ĉu miaj datumoj estas senditaj ien?**  
Ne. Ne ekzistas nubo, konto, telemetrio nek analizo. La sola trafiko forlasanta vian maŝinon estas la retpaĝoj, kiujn vi eksplicite petas al web-grab elŝuti. Detaloj estas en “Privacy and safety”.

**Colibrì ne funkcias. Ĉu mi tamen povas uzi ĝin?**  
Jes. La Library kaj serĉado neniam bezonas modelon. Por summarize, extract kaj synthesize marku **Offline mode (no model)** (`--mock` en la komandlinio): vi ricevas simplan respondon konstruitan el viaj dosieroj, kun citaĵoj, sed sen vera AI-esprimado. Por veraj respondoj startigu la motoron Colibrì.

**Kio estas Colibrì, kaj ĉu mi bezonas ĝin?**  
[Colibrì](https://github.com/JustVugg/colibri) estas aparta loka motoro, kiu ruligas la lingvomodelon. Vi bezonas ĝin nur por la AI-respondoj. Elektu modelon, kies dosiero estas pli malgranda ol via libera RAM, kaj komencu per malgranda. Vidu la proprajn dokumentojn de Colibrì.

**Kiujn dosierojn ĝi povas legi?**  
Tekston kaj notojn (txt, md, rst, log, csv, json, yaml, html, rtf), PDF, Word, OpenDocument, PowerPoint kaj Excel-dosierojn (docx, odt, pptx, xlsx), epub, kaj, kun OCR ŝaltita, bildojn kaj skanitajn PDF-ojn. Ankaŭ retpoŝton (eml, mbox), kalendarojn kaj kontaktojn (ics, vcf), zip-, tar- kaj tar.gz-arkivojn, OpenDocument-kalkultabelojn kaj prezentojn (ods, odp), kaj la malnovajn doc-, xls- kaj ppt-dosierojn kiam antiword, catdoc aŭ LibreOffice estas instalita.

**Kio pri skanaĵoj kaj fotoj de dokumentoj?**  
Ŝaltu OCR (`--ocr`, aŭ `CARTACOLIBRI_OCR=1`). Ĝi bezonas `tesseract` instalitan en via komputilo, plus `pdftoppm` por skanitaj PDF-oj. La paĝo diras al vi kiam tesseract mankas.

**Kiel mi ĝisdatigu?**  
Portebla versio: elŝutu la pli novan zip-dosieron kaj malpaku ĝin. El fontkodo: `git pull`, poste `cargo build --release`. Viaj datumoj en `~/.cartacolibri` restas kie ili estas, kaj la indekso refreŝiĝas memstare, nur por tio, kio ŝanĝiĝis.

**Kiel mi forigu ĉion?**  
Forigu la programan dosierujon, poste forigu la statan dosierujon `~/.cartacolibri` (aŭ kien ajn montras `CARTACOLIBRI_HOME`). Jen ĉio: viaj propraj dokumentoj neniam estis tuŝitaj.

**Ĉu io speciala en Windows aŭ macOS?**  
La portebla zip ekzistas por ambaŭ, sed Linukso estas la plej bone testita sistemo. La retumilo web-grab estas kompilata en CI por Windows kaj macOS kaj neniam estis ruligita mane tie. Windows bezonas por ĝi la ruldaŭron WebView2. Se via sistemo petas konfirmi malfermon de elŝutita programo, konfirmu nur se vi ricevis ĝin de la paĝo de la projekto.

**Kial “alpha”?**  
Ĉar ĝi estas juna: la kerno funkcias kaj estas testita, sed ne en ĉiu sistemo, kaj la aŭtomataj kontroloj en GitHub ankoraŭ ne estas kontrolitaj. Atendu malglataĵojn, kaj informu nin pri ili.

**Ĉu ĝi povas serĉi laŭ senco, ne nur laŭ vortoj?**  
Jes, laŭvole. Ruligu `cartacolibri embed` unufoje: la enkorpigo-modelo (embedding model) de via loka motoro igas ĉiun fragmenton nombroj, konservitaj en via propra indeksa dosiero (poste nur novaj aŭ ŝanĝitaj fragmentoj estas refaritaj). Poste `search --mode hybrid` (aŭ `semantic`) trovas tekston eĉ kiam ĝi uzas aliajn vortojn ol via demando. Ĝi bezonas enkorpigo-modelon en la motoro (por Ollama: `ollama pull nomic-embed-text`). Sen ĝi, vortoserĉo funkcias precize kiel antaŭe. `cartacolibri eval` mezuras kiom bone ĉiu reĝimo trovas tion, kion vi atendas.

**Kion ĝi ne povas fari?**  
Ĝi ne havas agentojn, kiuj agas memstare, nek retserĉon, nek uzantokontojn, nek telefonan aplikaĵon, nek sinkronigon inter komputiloj. Vortoserĉo estas preciza, sed la komprenaj iloj (konfliktoj, duplikatoj, kronologio, nomoj kaj nombroj) uzas regulojn pri vortoj kaj nombroj, ne komprenon: ili montras aferojn kontrolendajn, ne estas verdiktoj. Respondoj estas same bonaj kiel la modelo, kiun vi ruligas loke. La 8 tradukoj ne estis kontrolitaj de denaskaj parolantoj, kaj la projekto estas alpha. Retpoŝto en .msg kaj .pst ne estas legata (eksportu ĝin al .eml aŭ .mbox), kaj sono kaj video ne estas transskribataj.

**Kiel etikedoj, steloj kaj notoj postvivas reindeksadon?**  
Ili ne estas konservataj en la serĉa indekso. Ili loĝas en propra eta dosiero, `organize.json`, en via `<home>`-dosierujo, ligita al la vojo de ĉiu dokumento. Do **Update index**, plena reindeksado kaj eĉ **Check/Repair** (kiu rekonstruas la indekson) lasas ilin netuŝitaj. Se vi renomas aŭ movas dosieron, ĝi validas kiel nova dokumento, tiel ke la etikedoj restas ĉe la malnova vojo.

**Kiel mi sekurkopiu kaj restarigu?**  
Malfermu **Stats** kaj premu **Download a backup** (marku la skatolon por inkluzivi la indekson), aŭ ruligu `cartacolibri backup my.zip`. Ĝi estas unu zip kun kontrolsumoj, enhavanta viajn etikedojn, notojn, grupojn, konservitajn serĉojn kaj importitajn notojn, neniam viajn originalajn dokumentojn. `cartacolibri backup-check my.zip` testas ĝin, kaj `cartacolibri restore my.zip` remetas ĉion. Konservu la zip aliloke ol en ĉi tiu komputilo.

**Kiel mi importu legosignojn, Obsidian aŭ Zotero?**  
Alklaku **Bring things in** en la Library, aŭ ruligu `cartacolibri import PATH`. Ĝi komprenas eksporton de retumilaj legosignoj (`.html`), Obsidian-vault-dosierujon, Zotero/BibTeX-dosieron `.bib`, Pocket- aŭ Raindrop-dosierojn `.csv` kaj Evernote-eksportojn `.enex`. Ĉiu ero fariĝas eta noto en via biblioteko, kiun vi povas serĉi, etikedi kaj citi. Viaj originaloj estas nur legataj.

**Kiel funkcias fluoj?**  
En **Bring things in → News feeds** algluu RSS- aŭ Atom-adreson kaj premu **Subscribe**. Kiam vi premas **Check now** (aŭ ruligas `cartacolibri feeds poll`), novaj eroj estas konservataj kiel notoj kaj indeksataj, tiel ke vi povas serĉi kaj demandi pri ili. Nenio funkcias memstare en la fono. Vi povas enporti kaj elporti viajn abonojn kiel OPML.

**Kion faras “verify citations”?**  
Post kiam la AI respondas, CartaColibri relegas ĉiun frazon. Se frazo ne havas citaĵon `[S#]`, aŭ la citita fonto efektive ne enhavas tion, kion la frazo diras, ĝi estas markita `[unsupported]`. Ĝi estas rapida sekureca reto, ne garantio: tamen malfermu la fonton por ĉio grava.

**Kial retpaĝo estis rifuzita?**  
web-grab elŝutas nur publikajn paĝojn. Adresoj en via propra maŝino aŭ privata reto (`localhost`, `192.168.x.x`, `10.x.x.x` kaj similaj) estas rifuzataj, tiel ke retpaĝo neniam povas trompi ĝin legi viajn internajn servojn. Se vi vere volas tion, ekzemple por via propra intraneto, startigu CartaColibri per `CARTACOLIBRI_GRAB_LOCAL=1`.

## Kiam io misfunkcias

Unue provu `cartacolibri doctor`: ĝi kontrolas vian agordon kaj diras al vi kion ripari.

| Simptomo | Verŝajna kialo | Kion fari |
|---|---|---|
| `cartacolibri: command not found` | La dosierujo de la programo ne estas en via PATH. | Ruligu ĝin per ĝia plena vojo, ekzemple `./target/release/cartacolibri`, aŭ uzu la lanĉilon el la portebla zip. |
| La paĝo ne malfermiĝas ĉe `http://127.0.0.1:8765/` | La loka paĝo ne funkcias, aŭ la pordo estas okupita. | Ruligu `cartacolibri start`. Se la pordo estas okupita, ruligu `cartacolibri serve --port 8766` kaj malfermu tiun adreson. |
| Vi ne scias kio misas | Io en la agordo mankas. | Ruligu `cartacolibri doctor`: ĝi kontrolas la agordon kaj diras al vi kion ripari. |
| La AI-taskoj diras, ke ili ne povas atingi Colibrì | La motoro Colibrì ne funkcias, aŭ aŭskultas ĉe alia adreso (defaŭlte `http://127.0.0.1:8000`). | Startigu ĝin (`coli web --model ~/colibri-models/<model>`), aŭ donu ĝian adreson per `--url`. Intertempe marku **Offline mode (no model)**. |
| Novaj dosieroj ne aperas en la serĉo | La indekso ankoraŭ ne vidis ilin. | Alklaku **Update index**, aŭ ruligu `cartacolibri index`. `cartacolibri watch` tenas ĝin aktuala aŭtomate. |
| Kelkaj dosieroj estas listigitaj sub “Files skipped” | Ili estas difektitaj, protektitaj, nesubtenataj aŭ skanaĵoj. | Ruligu `cartacolibri problems` por vidi kial. Por skanaĵoj, ŝaltu OCR. |
| Skanaĵoj kaj bildoj ne donas tekston | OCR estas malŝaltita, aŭ `tesseract` ne estas instalita. | Instalu `tesseract` (kaj `pdftoppm` por PDF-oj) kaj aldonu `--ocr`, aŭ agordu `CARTACOLIBRI_OCR=1`. |
| La respondo diras NOT FOUND | La elektitaj dosieroj ne enhavas ĝin. Tio estas intence: ĝi neniam divenas. | Kontrolu, ke la ĝusta grupo estas elektita, reformulu la demandon, aŭ aldonu la mankantajn dosierojn al la grupo. |
| La retumilo web-grab ne malfermiĝas | Sistema komponanto mankas. | Linukso: instalu `libwebkit2gtk-4.1`. Windows: instalu la ruldaŭron WebView2. Intertempe `cartacolibri grab URL` funkcias sen ĝi. |
| Via propra skripto ricevas `403 missing X-Colibri-UI header` | Tio estas sekureca kontrolo, ne eraro. | Sendu la kapon `X-Colibri-UI: 1` kun ĉiu voko al `/carta/*`. |
| La indekso aspektas rompita: strangaj rezultoj, mankantaj dosieroj, eraro pri la datumbazo | La indeksa dosiero estis difektita (ekzemple per kraŝo aŭ plena disko), aŭ malsinkroniĝis de viaj dosierujoj. | Malfermu **Stats**, premu **Check the index** kaj poste **Repair the index**, aŭ ruligu `cartacolibri verify --repair`. Ĝi rekonstruas la indekson el viaj dosieroj; viaj etikedoj, notoj kaj grupoj restas. |
| Dosiero estis transsaltita ĉar ĝi estis “too slow” | Ĝia legado daŭris pli ol la tempolimo (defaŭlte 120 sekundoj), kutime ege granda aŭ difektita PDF aŭ tre granda skanaĵo. | Altigu la limon, ekzemple `CARTACOLIBRI_EXTRACT_TIMEOUT=600`, poste **Update index**. Aŭ dividu / reeksportu la dosieron. La kialo estas montrata sub “Files skipped”. |
| “AI engine not running … (404)” | La adreso montras ion, kio ne estas la motoro, aŭ neniu modelo estas ŝargita. | Malfermu ⚙, premu “Find the engine” kaj elektu la adreson, kiun ĝi listigas; ambaŭ `…:8000` kaj `…:8000/v1` funkcias. Certigu, ke modelo estas ŝargita en Colibri Companion. |

## Glosaro en simplaj vortoj

- **Index** — Katalogo de la vortoj ene de viaj dosieroj, tenata por ke serĉoj daŭru palpebrumon anstataŭ relegi ĉion.
- **RAG** — “Retrieval-augmented generation” (generado plibonigita per retrovo): unue trovi la signifajn fragmentojn en viaj dosieroj, poste lasi la AI respondi uzante nur ilin.
- **Citation [S1]** — Marko kiel [S1] aŭ [S2] en respondo. Ĝi montras la fontan dosieron, de kiu la frazo venis, por ke vi povu kontroli ĝin.
- **Group** — Nomita listo de dosieroj (projekto, temo), kiun vi povas serĉi aŭ pri kiu demandi ree kaj ree.
- **Gateway** — La eta retadreso (defaŭlte `http://127.0.0.1:8000`), tra kiu CartaColibri parolas kun la motoro Colibrì.
- **Snapshot** — Konservita HTML-kopio de retpaĝo, farita ĉiufoje kiam vi konservas per web-grab, por ke vi konservu tion, kion ĝi diris tiun tagon.
- **Watch** — Du aferoj: `cartacolibri watch` tenas vian indekson aktuala, kaj `cartacolibri webwatch` reelŝutas paĝojn, kiujn vi sekvas, kaj montras kio ŝanĝiĝis.

## Privateco kaj sekureco

- **Kie aferoj estas konservataj.** Ĉio, kion CartaColibri skribas, loĝas en unu dosierujo, `<home>`: defaŭlte `~/.cartacolibri`, aŭ la dosierujo en `CARTACOLIBRI_HOME`. Interne: `index.sqlite` (la serĉa indekso), `groups.json`, `library/uploads/` (dosieroj, kiujn vi alŝutas), `outputs/` (rezultoj, kiujn vi elektis konservi), `snapshots/` kaj `web.json` (konservitaj retpaĝoj), `highlights.json`, `watch.json`, `settings.json` kaj `clip.token` (sekreto por la legosigno-programeto: ne kunhavigu ĝin).
- **Viaj originaloj estas nur legeblaj.** CartaColibri legas viajn dokumentojn kaj neniam ŝanĝas, movas aŭ forigas ilin.
- **La paĝo estas nur loka.** La servilo aŭskultas nur ĉe `127.0.0.1`, tiel ke aliaj komputiloj en via reto ne povas atingi ĝin. Ĝi ankaŭ rifuzas petojn, kies adreso aŭ origino ne estas loka.
- **La kapo `X-Colibri-UI`.** Ĉiu voko, kiun la paĝo faras al sia propra servilo, portas ĉi tiun kapon. Retpaĝo, kiun vi vizitas en alia langeto, ne povas aldoni ĝin, do ĝi ne povas igi vian retumilon piki la lokan aplikaĵon malantaŭ via dorso.
- **Nenio forlasas `127.0.0.1` krom paĝoj, kiujn vi petas elŝuti.** Neniu telemetrio, neniu analizo, neniu nubo. web-grab elŝutas nur la adresojn, kiujn vi donas (kaj la paĝojn, kiujn vi elektis observi). La prezenta retejo ankaŭ ŝargas nenion de aliaj serviloj.
- **Historio estas malŝaltita defaŭlte.** La historio de la retumilo web-grab ekzistas nur se vi ŝaltas ĝin (`cartacolibri history on`), restas en via disko, kaj `cartacolibri history clear` viŝas ĝin.

## Honesta stato

CartaColibri estas **alpha**-programaro (versio 0.2.0-alpha): ĝi funkcias, sed atendu malglataĵojn kaj konservu sekurkopiojn de ĉio grava. Linukso estas la plej bone testita platformo: la retumilo web-grab estas mem-testata tie en CI. En **Windows kaj macOS** la retumilo estas kompilata en CI sed **neniam estis ruligita mane**. La aŭtomataj kontroloj en GitHub (CI) sukcesas en Linukso, Windows kaj macOS. Viaj dokumentoj estas sekuraj ĉiuokaze, ĉar ili estas nur legataj. Porteblaj elŝutoj por Linukso, Windows kaj macOS troviĝas en la paĝo **Releases** de GitHub (markitaj kiel antaŭeldono).

## Sekureco

Ĉu vi trovis vundeblecon? Bonvolu raporti ĝin private, kiel priskribite en [SECURITY.md](SECURITY.md); bonvolu ne malfermi publikan problemon (issue) unue. Kiel la servilo defendas sin (nur loopback, la kapo `X-Colibri-UI`, neniuj privataj adresoj en web-grab, nur legeblaj originaloj) estas skribita en [docs/threat-model.md](docs/threat-model.md).

## Licenco kaj dankoj

CartaColibri estas eldonita sub la **MIT-licenco**. Ĝi estas clean-room-realigo en Rust: ĝi parolas kun la motoro [Colibrì](https://github.com/JustVugg/colibri) (JustVugg, Apache-2.0) nur tra ĝia publika HTTP-pordego kaj enhavas neniom de ĝia kodo. La indeksa kaj serĉa tavolo sekvas la konduton priskribitan en la publika manlibro de DocFetcher; neniu kodo de DocFetcher estas uzata. La retumilo web-grab estas konstruita sur la propra webview de la operaciumo kaj enhavas neniom da kodo de Falkon.

**Alexandru-Ionuț Chiuță** · **Alexandru Dumbrava** (kunaŭtoro)

## Pli

[Plena dokumentaro](docs/cartacolibri.md) · [Motoro Colibrì](https://github.com/JustVugg/colibri) · [Kontribui](CONTRIBUTING.md) · [📄 Ilustrita PDF-lernilo](docs/cartacolibri/CartaColibri-Tutorial.en.pdf)

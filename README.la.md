<p align="center"><img src="assets/cartacolibri-logo.png" width="320" alt="CartaColibri — Bibliotheca localis AI"></p>

<p align="center"><b>Tua documenta, quaerenda et explicata — omnino 100 % localia.</b></p>

<p align="center">[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · <b>Latina</b></p>

CartaColibri est bibliotheca localis AI in machina Colibrì exstructa. Fasciculos a te electos indicat, te celerrime in eis quaerere sinit, deinde exemplar linguae locale rogat ut greges fasciculorum tuorum summatim referat, data ex eis excerpat, vel in unum conferat — semper fasciculum fontem citans. Nihil computatrum tuum relinquit, et exemplaria originalia numquam mutantur.

## Primae tuae 5 minutae

Nulla peritia requiritur. Tribus gradibus fasciculos tuos ipse quaesiveris et summatim rettuleris.

1. **Incipe.** Fasciculum zip portabilem expli et launcher (initiatorem) cursum da, aut `cartacolibri start` in terminali scribe. Navigatrum tuum paginam localem monstrat, `http://127.0.0.1:8765/`.
2. **Adde fasciculorum receptaculum.** In pagina **Library** aperi, viam receptaculi ut `~/Documents` scribe et **Add folder** preme. Prima receptaculi magni indicatio aliquot minutas durare potest. Fasciculi tui tantum leguntur, numquam mutantur.
3. **Quaere, deinde roga.** **RAG-fetch** aperi, verbum quaere, aliquot fasciculos nota et gregem crea. Deinde **RAG-CARTA** aperi, **Summarize** elige et **Run** preme. Nondum exemplar AI installatum? **Offline mode (no model)** nota et tamen tenta.

Terminale mavis? Idem tres gradus:

```bash
cartacolibri start                 # step 1 - leave this window open (use a second one for the rest)
cartacolibri add ~/Documents       # step 2
cartacolibri group set Demo ~/Documents
cartacolibri summarize "main points" --group Demo --mock   # step 3 - --mock = no AI model needed
```

## Quid faciat

- **Library** — omne documentum locale cum loco suo; receptacula adde vel remove, fasciculos impone, inspice, textum OCR, si vis, serva.
- **RAG-fetch** — index textus integri incrementalis more DocFetcheri (verba, “locutiones”, praefixum*, AND/OR/NOT, filtra secundum genus, magnitudinem, locum) et **greges** fasciculorum iterum usui.
- **RAG-CARTA** — tria opera localia in grege: **summarize** (summatim referre), **extract** (excerpere; tabula vel JSON, “NOT FOUND” pro coniecturis), **synthesize** (in unum conferre; themata, puncta communia, repugnantiae). Omne responsum [S1], [S2]… citat et fontes suos enumerat.
- **Secretum ex instituto** — nulla nubes, nulla telemetria; originalia tantum leguntur. 27 linguae: EN, RO, FR, IT, ES, PT, DE, HU, UK, TR, CRH, RU, SR, SK, BG, HR, EL, YI, CS, PL, HY, RUE, SQ, MK, RMY, EO, LA.
- **web-grab** — navigatrum parvum in Rust (clean-room) cum tabulis, quod bibliothecam tuam novit: insigne cum pagina iam servata est (et cum mutata est), documenta cognata dum navigas, servatio uno ictu, quaestiones ad Colibrì tuum locale de pagina — vel per omnes tabulas apertas, cum citationibus. Mandatum et bookmarklet (signum paginae) alia navigatra complectuntur. Item: 🖍 notae cum pagina servatae, 👁 paginae observatae cum differentia eorum quae mutata sunt (`cartacolibri webwatch`), imago HTML cuiusque servationis, historia quaerenda ex electione (`cartacolibri history on`), 🗂📝📊 summatim referre vel excerpere per tabulas, et `?question` in barra inscriptionis ad totam bibliothecam rogandam.

## Facultates potentes

- **Find** — vitta progressus viva dum indicatur; “num hoc voluisti…?” de erratis scribendi, cum suggestionibus cum nihil congruit; duplicata enumerata, et causa plana pro omni fasciculo praetermisso. Filtra in ipsa capsa scribe (`ext:pdf`, `path:`, `size:>1mb`, dies `after:`/`before:`, `re:` expressiones regulares), **Smart search** nota ut verba cognata addantur, et vide quot ictus quodque genus fasciculi habeat.
- **Organize** — tituli, stella et nota privata in omni documento; reindicationem superant. Vide documenta cognata, quae nuper et saepissime aperuisti, et quaestiones serva ut collectiones sagaces.
- **14 tasks** — compare, timeline, glossary, outline, actions, FAQ, flashcards, quiz, translate, explain, contradictions, praeterea summarize, extract et synthesize. **verify citations** nota ut sententiae signentur quas fontes non sustinent, et linguam responsi elige.
- **Chat** — quaestiones sequentes per totam bibliothecam vel unum gregem fac. Responsa fontes suos citant, aut sincere dicunt “not found in your documents” pro coniectura. Omne responsum **Grounding** (firmitudinis) censum monstrat et sententias vel numeros signat quos fontes non sustinent. “Each question on its own” nota ne memoria sit, vel documenta ad temporis spatium restringe.
- **Share and safeguard** — gregem, titulum vel quaestionem exporta ut Markdown, CSV, JSON vel zip, cum citationibus; conspectus Stats cum diagrammatis et linea temporis; Backup (exemplar securitatis) unius fasciculi cum summis probatoriis; Check/Repair pro indice.
- **Bring things in** — signa paginarum navigatri, receptaculum Obsidian, Zotero/BibTeX, CSV Pocket/Raindrop vel exportationes Evernote importa, et fontes RSS/Atom sequere (OPML intrans et exiens): fiunt notae quaerendae. Epistulae electronicae, kalendaria, subtituli et codices (notebooks) quoque indicantur.
- **Insight** — “Conflicts” (eadem sententia, alius numerus vel dies), “Topic map” (bullae), “What's new” ab certo die, “Compare 2” documenta, “Names & numbers” (inscriptiones electronicae, nexus, summae, dies, numeri telephonici), “Dossier” de nomine, et “Fact-check my text” contra bibliothecam tuam.
- **Automate and connect** — `digest` quaestionem servatam iterum agit et solum nova refert (repetere, ad fasciculum addere, summatim referre, vel fasciculum epistulae electronicae servare); `mcp` alias applicationes AI sinit in bibliotheca tua quaerere, legere, rogare, res probare et dossiers inspicere, lectione tantum.
- **Copies and dates** — “Duplicates” (documenta quae exempla vel paene exempla sunt, cum gradu similitudinis) et “Chronology” (omnis sententia diem habens ordine temporis).

## Nova in 0.2.0-alpha.13

- **Manuscripta: paginae obliquae, inversae et lineatae melius leguntur** — Pagina oblique photographata prius dirigitur, lineae ordinatae codicis tolluntur, et mensa vacuaeque margines resecantur, ut scriptura imaginem impleat. Si prima taenia ut lingua non legitur, pagina quadrante, dimidio et tribus quadrantibus conversa temptatur et optima positio servatur: photographia a latere facta vel scansio inversa inserta non iam ut nugae redit. Paginae altae inter lineas textus secantur, numquam per unam, et lectiones cuiusque taeniae seorsum comparantur, ut pagina longa linea per lineam examinetur. Nomina ex `handwriting-words.txt` ad orthographiam tuam restituuntur cum lectio ea sine diacriticis vel una littera erronea scripsit, ș et ț Romanica semper cum virgula (numquam cum cedilla) prodeunt, garrulitas exemplaris, repetitio infinita et signa invisibilia tolluntur, et admonitio nunc scripturam et orthographiam veterem linguae novit (Kurrent pro Germanica, Romanica vetustior). Ad lectionem diligentissimam `COLI_HANDWRITING_QUALITY=max` pone: tertia lectio, contrastu alto, quaeque ex tribus alio modo petita (littera per litteram, numeri et dies primum), et suffragium.

## Nova in 0.2.0-alpha.3 usque ad alpha.12

- **Filtra in ipsa capsa quaestionis** — `ext:pdf`, `path:contracts`, `size:>1mb`, `after:2025-01`, `before:2025-06-30` vel `re:INV-\d+` (expressio regularis) iuxta verba tua scribe et eventa coartantur. Operantur in pagina interretiali, in linea mandatorum et per API.
- **Smart search** — “Smart search” nota et AI tua localis pauca synonyma et verba cognata addit (ut simplex OR, ita ut congruentiae exactae primae maneant). Verba addita sub capsa monstrantur. Nulla machina currente, quaestio solita fit.
- **Colloquium unius quaestionis** — “Each question on its own” nota et colloquium priores quaestiones obliviscitur: omne responsum tantum ex documentis tuis venit, cum fontibus suis.
- **Servitor MCP pro aliis applicationibus AI** — `cartacolibri mcp` alias applicationes AI sinit bibliothecam tuam quaerere, documentum legere et de eo quaestiones facere per Model Context Protocol. Lectione tantum fit, in computatro tuo currit et solum documenta attingit quae quaestio reddidit.
- **Digestum novorum** — `cartacolibri digest NAME` quaestionem servatam iterum agit et solum documenta refert quae post ultimam vicem apparuerunt. Adde `--every 60` ad horarie repetendum, `--out report.md` ad fasciculo addendum et `--summarize` ad breve compendium ab AI tua locali accipiendum.
- **Scito quantum responso credas** — Omne responsum colloquii nunc censum “Grounding” monstrat: quantum cuiusque sententiae reapse in fontibus citatis inveniatur, cum sententiis iterum inspiciendis et numeris qui in nullo fonte apparent.
- **Duo documenta compara, et omne nomen numerumque vide** — Duo documenta nota et “Compare 2” preme ut sententia per sententiam videas quid inter duas versiones differat. “Names & numbers” omnem inscriptionem electronicam, nexum, summam pecuniae, diem et numerum telephonicum per bibliothecam tuam enumerat, et ubi appareat. In linea mandatorum: `compare` et `entities`.
- **Repugnantias deprehende, mappam thematum vide, mutata sequere** — “Conflicts” sententias in diversis documentis enumerat quae consentiunt praeter numerum vel diem (500 contra 550). “Topic map” documenta tua secundum argumentum dispescit. “What's new” enumerat quae post diem mutata sint. In linea mandatorum: `conflicts`, `topics`, `changes --since`.
- **Textum proprium contra bibliothecam tuam probare** — Schedam in “Fact-check my text” insere et omnis sententia signatur ut sustenta, ex parte sustenta, numeri differunt vel non inventa, cum optimo testimonio ex documentis tuis. “Dossier” omnia colligit quae bibliotheca tua de nomine vel termino dicit, cum diebus et summis suis. Aliae applicationes AI utrumque per servitorem MCP accipiunt.
- **De spatio temporis roga, et digesta per fasciculum epistulae accipe** — In colloquio “Documents from … to …” elige et responsum solum ex documentis eo tempore mutatis venit (CLI: `chat --since --until`). Mappa thematum nunc imago bullarum est quas premere potes. `digest --mail-to you@example.org` etiam omne relatum ut fasciculum epistulae in receptaculo exeuntium servat; adde `--sendmail` ut programmati epistularum computatri tui proprio tradatur. Nihil aliud computatrum tuum relinquit.
- **Servitia colloquii nota coniunge, et compara** — `cartacolibri providers` Ollama, LM Studio, Mistral, OpenAI, Gemini, Cohere, NVIDIA, Claude et Meta enumerat; `--provider NAME:MODEL` unum in colloquio et operibus adhibet, et `versus` plura eandem quaestionem de eisdem locis rogat. Servitia nubis `--allow-cloud` et clavem requirunt, quia loci tui ad ea mittuntur.
- **Historia colloquii, et pulsator ad navigatrum web-grab** — Sub colloquio nunc index colloquiorum praeteritorum est: quaere in eis, unum aperi ad legendum et ibi continuandum ubi destitisti, unum vel omnia dele. In navigatro tuo tantum servantur. In “Bring things in” novus pulsator navigatrum web-grab in eadem bibliotheca aperit. Totam historiam etiam ut unum fasciculum servare et rursus importare potes; est idem formatum apertum quo Colibri Companion utitur ([docs/CHAT-HISTORY.md](../CHAT-HISTORY.md)).
- **OCR per LegatorOCR, “Delete selected”, causae praetermissionis legibiles** — Scansiones et photographiae nunc per LegatorOCR legi possunt, idem programma quo Colibri Companion utitur (tesseract adhuc operatur). Novus pulsator “Delete selected”, `cartacolibri forget` et ✕ iuxta fasciculos praetermissos eos in perpetuum e bibliotheca tollunt, fasciculis non tactis. Causae cur fasciculus praetermissus sit nunc in lingua tua apparent, et terminus magnitudinis 80 MB per CARTACOLIBRI_MAX_FILE_MB augeri potest.
- **Exempla inveni, et bibliothecam ut lineam temporis lege** — “Duplicates” documenta enumerat quae exempla vel paene exempla inter se sunt, cum gradu similitudinis. “Chronology” omnem sententiam diem habentem ex bibliotheca tua ordine temporis ponit, cum documento unde venit. In linea mandatorum: `dupes`, `chronology`.
- **Quaere secundum sensum, quaestionem tuam metire, plura formata** — `embed` quaestionem secundum sensum parat per exemplar inclusionis (embedding model) machinae tuae localis; `search --mode hybrid` deinde textus invenit qui alia verba quam quaestio tua adhibent, et `eval` metitur quam bene quisque modus inveniat quod exspectas. Nova formata: tar et tar.gz, tabulae et praesentationes OpenDocument, fasciculi Office macros permittentes, et vetera doc, xls et ppt per antiword, catdoc vel LibreOffice. Instrumenta totius bibliothecae (nomina et numeri, exempla, repugnantiae, themata) a minutis ad minus quam secundam in 20 000 documentis venerunt, et filtra nunc totam bibliothecam vident.
- **Pulsatores qui verum dicunt, et nullus iam terminus 10 minutarum** — “Open the web-grab browser” nunc probat navigatrum vere apertum esse et, si non, causam quam dedit monstrat. Novus pulsator “Open LegatorOCR” iuxta optiones OCR fenestram LegatorOCR aperit. Opus longum vel colloquium (exemplar magnum in grege magno multas minutas durare potest) a pagina post 10 minutas non iam interrumpitur cum “The operation was aborted”: solus terminus machinae ipsius valet, et horologium monstrat quamdiu currat.
- **LegatorOCR viam suam invenit, et scansiones latas integras legit** — CartaColibri nunc LegatorOCR iuxta se quaerit, in receptaculo `App` et in receptaculis downloadationis expansae, et exemplar quod sine reinitio addis animadvertit. Scansiones JPG latae non iam in duas partes secantur, ita ut nullae lineae pereant, et PDF scansa per OCR leguntur etiam cum poppler installatum est. “Open LegatorOCR” etiam receptaculum `from-legatorocr` facit quod ad bibliothecam tuam pertinet: ibi PDF vel textum serva et ad bibliothecam in proxima indicatione accedit.
- **Ex LegatorOCR directe in bibliothecam tuam serva** — Cum LegatorOCR ex CartaColibri aperitur, eius menu File nunc offert “Save PDF to the CartaColibri library”. PDF in receptaculum `from-legatorocr` bibliothecae tuae sine dialogo fasciculi it (nomen iam exstans -2, -3, … accipit ne quid substituatur) et cum ceteris indicatur. Hoc aedificationem LegatorOCR requirit quae novum articulum menu continet; veteres adhuc operantur, tantum manu in illud receptaculum servas.
- **Bibliothecam et eventa secundum quamlibet columnam ordina** — Titulum columnae in indice bibliothecae vel in eventis quaestionis preme ad ordinandum: nomen ab A ad Z, genus, magnitudo (maxima prima) vel locus. Secundus ictus ordinem invertit, tertius ordinem originalem restituit (pro eventis: secundum pertinentiam). Sagitta in titulo directionem monstrat, tituli per claviaturam operantur (Tab, deinde Enter vel Space) et lectores scaenae ordinem nuntiant.
- **Quae LegatorOCR servat per se ad bibliothecam accedunt, et documenta renominare potes** — Fasciculi a LegatorOCR in receptaculum `from-legatorocr` bibliothecae servati nunc sponte excipiuntur: intra paucas secundas postquam fasciculus perfectus est, indicatur et in indice apparet, et nuntius dicit quot advenerint. Non necesse est “Update index” premere. Novus pulsator Rename iuxta Delete selected ipsum fasciculum in suo receptaculo renominat (extensio servatur, nomen iam occupatum recusatur) et elementum bibliothecae et omnis grex qui eum enumerat sequuntur, ita ut nihil iterum indicetur.
- **Epistulas manu scriptas lege et solum eventa serva** — “Read handwriting” accende (in tabula laterali, vel `--handwriting`, vel `CARTACOLIBRI_HANDWRITING=1`) et photographiae vel scansiones epistularum manu scriptarum ad machinam AI tuam propriam mittuntur, quae imaginem inspicit et textum scribit; is textus indicatur et quaeri potest sicut omne documentum. Si exemplar imagines videre non potest, OCR solitum adhibetur. Novum opus, Letters: events only (`cartacolibri task letters`), deinde summam scribit quae solum quae acciderunt servat — quis, quid, quando, ubi — et salutationes, adfectus et opiniones omittit; verbum quod exemplar legere non potuit [illegible] manet et numquam coniectatur. Exemplar est primum quod machina tua enumerat, vel `COLI_VISION_MODEL`. Ut optime legatur, imago prius dirigitur et umbrae eius aequantur, paginae altae in taenias se tegentes secantur, omnis pagina bis legitur (aucta et simplex) et duae lectiones verbum per verbum comparantur; verba dubia [?word] signantur, et nomina, numeri et dies numquam coniectantur. Optimum exemplar visus quod machina tua enumerat sponte eligitur, index nominum et locorum in `handwriting-words.txt` (unum in linea, in receptaculo datorum CartaColibri) exemplar iuvat ad ea scribenda, `COLI_HANDWRITING_LANG` linguam ei dicit, et omnis lectio servatur ut pagina numquam bis legatur. Imagines TIFF et BMP quoque operantur, et `COLI_HANDWRITING_QUALITY=fast` diligentiam pro celeritate permutat. Imagines solum ad machinam in hoc computatro vel in rete tuo locali eunt (alibi `COLI_ALLOW_CLOUD=1` requiritur), pagina vacua numquam ad exemplar mittitur, et pagina quae in medio deficit ibi reincipit ubi destitit.

## Nova in 0.2.0-alpha.2

- **Inscriptio machinae simpliciter operatur** — `http://127.0.0.1:8000` et `http://127.0.0.1:8000/v1` ambo bene sunt. CartaColibri indicem exemplarium ex `/v1/models` legit, exemplar onustum sponte eligit et paginam `/health` non iam requirit. Hoc nuntium “AI engine not running (404)” emendat.
- **AI tuam sponte invenit** — CartaColibri machinam currentem in hoc computatro quaerit: ipsa aptamenta Colibri Companion, fasciculum inventionis, deinde portas locales solitas (8000, 8080, 11434, 1234, 8001, 5000). Solae inscriptiones loopback umquam temptantur. ⚙ aperi ut quid inventum sit videas, vel “Start Colibri Companion” preme.
- **Status vivus et celeritas** — Caput exemplar currens monstrat et utrum sponte inventum sit, quod paucis secundis renovatur. Sub omni responso vides indicia (tokens) adhibita et celeritatem; infra 3 tokens/s admonitio datur ut exemplar minus eligas. Petitiones ad machinam una post alteram eunt.
- **Paginae interretiales ex dialogo importationis** — In “Bring things in” fontes nuntiorum web-grab cesserunt: inscriptionem insere et paginam ut unum fasciculum HTML vel MHTML sibi sufficientem in bibliotheca tua serva. Fontes adhuc ibi sunt, complicati.
- **Tres pulsatores in navigatro web-grab** — “Save to folder” exemplar textus in bibliotheca tua servat, “Grab website HTML” paginam servat (Shift+ictus pro MHTML), “PDF” in PDF imprimit. PDF in Linux tacite fit; in Windows et macOS dialogus impressionis aperitur et “Save as PDF” eligis.
- **Paginae servatae quaeri possunt** — Fasciculi `.mhtml` et `.html` cum recto charactere indicantur, ita ut pagina servata sicut omne documentum inveniatur. Partes paginae quae in inscriptionibus privatis habitant numquam afferuntur aut nectuntur.

## Initium celere

Exstrue (aut zip portabilem sume) et paginam localem incipe. Pro operibus AI etiam machinam Colibrì cum exemplari quod RAM tuae convenit curre (vide eius documenta):

```bash
git clone https://github.com/chiuta/CartaColibri
cd CartaColibri
cargo build --release                       # Rust 1.90+, or use the portable zip
./target/release/cartacolibri serve         # then open http://127.0.0.1:8765/
coli web --model ~/colibri-models/<model>   # Colibrì engine, only for the AI tasks
```

Aut lineam mandatorum adhibe, nullo exemplari ad temptandum necessario (`--mock` est subsidium sine rete):

```bash
cartacolibri add ~/Documents
cartacolibri search "contract*" --ext pdf,docx
cartacolibri group set Contracts ~/Documents/contracts
cartacolibri synthesize "payment terms" --group Contracts --save --mock
cartacolibri grab https://example.org/article      # web-grab (command line)
cartacolibri-browser https://example.org           # web-grab (browser)
```

## Plura mandata

| Mandatum | Quid faciat |
|---|---|
| `start [--folder F] [--port N] [--no-open] [--no-serve]` | Initium ductum: receptaculum elige, indica, paginam interretialem aperi. |
| `doctor` | Machinam, OCR, instrumenta PDF, discum et portam probat, et remedium exactum pro omni problemate imprimit. |
| `add FOLDER`, `remove FOLDER`, `folders`, `index [FOLDER]`, `problems` | Receptaculum inscribe vel obliviscere (fasciculi numquam tanguntur), receptacula enumera, iterum indica, et fasciculos qui legi non potuerunt enumera. |
| `watch [--interval S]` | Indicem recentem servat: receptacula omnibus S secundis iterum perlustrat. |
| `search QUERY [--ext pdf,txt] [--min-kb N] [--max-kb N] [--path P] [--group G] [--mode bm25\|semantic\|hybrid] [--json]` | Bibliothecam quaerit. Verba, "locutiones", praefixum*, AND/OR/NOT, et filtra in ipsa quaestione: `ext:pdf` `path:contracts` `size:>1mb` `after:2025-01` `before:2025-06-30` `re:INV-\d+`. |
| `list [--group G] [--json]`, `group set/list/show/rm/from-search` | Documenta enumerat; greges sunt copiae documentorum nominatae quas quaerere vel de quibus rogare potes. |
| `summarize`, `extract`, `synthesize` (same options as `task`, with `--fields`) | Compendia trium operum principalium: unumquodque documentum summatim referre, campos excerpere, vel plura in unum responsum conferre. |
| `grab URL`, `bookmarklet` | Paginam interretialem in bibliothecam servat (HTML, MHTML vel PDF); bookmarklet id ex quovis navigatro facit. |
| `serve [--port N] [--url ENGINE]` | Paginam interretialem in hoc computatro incipit (http://127.0.0.1:PORT). |
| `completions bash\|zsh\|fish\|powershell`, `import-json FILE` | Scriptum completionis tabulae pro concha tua imprimit; titulos, stellas, notas et greges ut JSON exportatos iterum importat. |
| `task NAME [request] --group G \| --tag T \| --query Q [--mock] [--verify] [--lang xx] [--save md\|html\|txt]` | 14 opera (compare, timeline, glossary, outline, actions, faq, flashcards, quiz, translate, explain, contradictions, summarize, extract, synthesize); `--verify` sententias signat quarum `[S#]` textus non sustinet |
| `chat [--group G] [--since DATE] [--until DATE] [--lang xx] [--fallback]` | quaestiones multorum vicium de bibliotheca tua; responsa citantur, aut dicunt “not found in your documents” |
| `tag add/rm/list/show`, `star [--off]`, `note` | tua propria ordinatio, per reindicationes servata |
| `saved add/list/run/rm` | quaestiones servatae / collectiones sagaces |
| `recent`, `related PATH` | quae nuper aperuisti; documenta similia |
| `export [--saved NAME] --format md\|csv\|json\|zip` | gregem, titulum vel quaestionem servatam cum citationibus communica |
| `backup OUT [--index]`, `backup-check ZIP`, `restore ZIP` | exemplar securitatis unius fasciculi cum summis probatoriis; id proba; id restitue |
| `verify [--repair]` | indicem proba; cum `--repair`, eum ex fasciculis tuis reaedifica |
| `stats`, `timeline` | numeri de bibliotheca tua; documenta per menses |
| `import PATH` | signa paginarum `.html`, receptaculum Obsidian, `.bib`, Pocket/Raindrop `.csv`, Evernote `.enex` |
| `feeds add/list/rm/poll`, `feeds opml-import/opml-export` | subscriptiones RSS/Atom ut notae servatae |
| `webwatch`, `history` | paginae interretiales observatae cum differentia; historia navigationis ex electione |
| `forget PATH… \| --list \| --undo PATH…` | Fasciculos in perpetuum e bibliotheca tollit (idem quod “Delete selected” in pagina interretiali): ipsi fasciculi numquam tanguntur et reindicatio eos non reducit. `--list` eos monstrat, `--undo` eos iterum admittit. |
| `providers [--json]` | Servitia colloquii quae coniungere potes enumerat (Ollama, LM Studio, Mistral, OpenAI, Gemini, Cohere, NVIDIA, Claude, Meta) et quae parata sint. Unum adhibe per `--provider NAME[:MODEL]` in `chat`, `task`, `summarize`…; servitia nubis etiam `--allow-cloud` et clavem requirunt, quia loci tui ad ea mittuntur. |
| `versus "QUESTION" [--providers mock,colibri,ollama:llama3.2,mistral:MODEL…] [--group G] [--lang xx] [--allow-cloud] [--json]` | Plura exemplaria eandem quaestionem de eisdem locis rogat et ea comparat: tempus, longitudo, citationes et quot citationes non sustentae videantur, deinde omnia responsa. |
| `digest NAME [--every MIN] [--out FILE.md] [--summarize] [--all] [--mail-to ADDR [--sendmail]]` | Quaestionem servatam iterum agit et solum documenta refert quae post ultimam vicem nova sunt; repetit, ad fasciculum addit, per AI tuam localem summatim refert, vel fasciculum epistulae in receptaculo exeuntium servat. |
| `entities [--kind email\|url\|money\|date\|phone] [--group G] [--json]` | Omnis inscriptio electronica, nexus, summa pecuniae, dies et numerus telephonicus quos documenta tua memorant, cum documentis in quibus apparent. |
| `compare A B [--json]` | Duo documenta sententia per sententiam comparat: quam similia sint et quid in uno tantum sit (A et B sunt viae vel earum fines). |
| `conflicts [--group G] [--json]` | Paria sententiarum in diversis documentis quae consentiunt praeter numerum vel diem (500 contra 550): candidata ad probandum, non sententiae. |
| `dupes [--group G] [--min 0.6] [--json]` | Documenta invenit quae exempla vel paene exempla inter se sunt (exportationes, schedae, idem fasciculus bis servatus), cum gradu similitudinis et quantum minoris in altero insit. |
| `chronology [--group G] [--limit N] [--json]` | Omnis sententia bibliothecae diem habens ordine temporis, cum documento unde venit (dies ut 2025-03-12, 12.03.2025 vel 12/03/2025, dies primus; vel cum nomine mensis in quavis ex 8 linguis: 12 March 2025, 12 martie 2025). Numerus documentorum menstruus est `timeline`. |
| `embed [--embed-model M] [--batch 32] [--limit N] [--reset] [--mock] [--json]` | Quaestionem secundum sensum parat: exemplar inclusionis (embedding model) machinae tuae localis omnem locum in vectorem vertit in indice proprio bibliothecae servatum. Incrementale (solum loci novi vel mutati), reincipiendum (`--limit`), et nihil machinam tuam relinquit. Deinde `search --mode semantic` vel `--mode hybrid` (verba et sensus conflata) textus invenit qui alia verba quam quaestio tua adhibent. |
| `eval FILE [--modes bm25,semantic,hybrid] [--json]` | Metitur quam bene quaestio inveniat quod exspectas. FILE unam quaestionem in linea habet cum fasciculis exspectatis (`question<TAB>file1,file2`) vel est JSON (`[{"q": "...", "expect": ["lease.txt"]}]`). Imprimit hit@1, hit@5, hit@10 et MRR pro quoque modo, et quaestiones quae non inventae sunt. |
| `topics [--json]` | Documenta secundum argumentum dispescit (verba eorum maxime propria). |
| `dossier TERM [--json]` | Omnia quae bibliotheca de nomine vel termino dicit: loci per documentum, praeterea dies et summae in eis inventae. |
| `changes --since DATE [--json]` | Documenta post diem mutata (YYYY, YYYY-MM vel YYYY-MM-DD), recentissima prima. |
| `factcheck FILE\|- [--json]` | Textum tuum contra bibliothecam probat: omnis sententia signatur ut sustenta, partialis, numeri differunt vel non inventa, cum optimo testimonio. |
| `mcp [--url ENGINE] [--mock]` | Servitor MCP per stdio ut aliae applicationes AI in bibliotheca tua quaerere, legere, rogare, res probare et dossiers inspicere possint (lectione tantum). |

## Quomodo omnia cohaereant

Stratum 0 — receptacula tua (lectione tantum) → RAG-fetch — index, quaestio, greges → RAG-CARTA — opera AI per machinam Colibrì.

## Quaestiones frequentes

**Quid “locale” significat?**  
Omnia in computatro tuo ipsius currunt: pagina, index quaestionis et exemplar AI. Operatur etiam fune retis extracto. Sola exceptio est web-grab, quod paginas interretiales quas petis affert.

**Num data mea usquam mittuntur?**  
Minime. Nulla nubes, nullus ratio, nulla telemetria, nulla analytica est. Sola commercia quae machinam tuam relinquunt sunt paginae interretiales quas web-grab afferre expresse iubes. Singula in “Privacy and safety” sunt.

**Colibrì non currit. Num tamen eo uti possum?**  
Ita. Library et quaestio numquam exemplar requirunt. Pro summarize, extract et synthesize **Offline mode (no model)** nota (`--mock` in linea mandatorum): responsum simplex ex fasciculis tuis structum accipis, cum citationibus, sed sine vero AI sermone. Pro veris responsis machinam Colibrì incipe.

**Quid est Colibrì, et num eo egeo?**  
[Colibrì](https://github.com/JustVugg/colibri) est machina localis separata quae exemplar linguae agit. Eo solum pro responsis AI eges. Exemplar elige cuius fasciculus minor est quam RAM tua libera, et a parvo incipe. Vide documenta Colibrì ipsius.

**Quos fasciculos legere potest?**  
Textum et notas (txt, md, rst, log, csv, json, yaml, html, rtf), PDF, Word, OpenDocument, PowerPoint et Excel (docx, odt, pptx, xlsx), epub, et, cum OCR accensum est, imagines et PDF scansa. Item epistulas electronicas (eml, mbox), kalendaria et contacta (ics, vcf), archiva zip, tar et tar.gz, tabulas et praesentationes OpenDocument (ods, odp), et vetera fasciculos doc, xls et ppt cum antiword, catdoc vel LibreOffice installatum est.

**Quid de scansionibus et photographiis documentorum?**  
OCR accende (`--ocr`, vel `CARTACOLIBRI_OCR=1`). Requirit `tesseract` in computatro tuo installatum, praeterea `pdftoppm` pro PDF scansis. Pagina tibi dicit cum tesseract deest.

**Quomodo renovem?**  
Versio portabilis: zip novius deprome et expli. Ex fonte: `git pull`, deinde `cargo build --release`. Data tua in `~/.cartacolibri` ubi sunt manent, et index sponte renovatur, solum pro eis quae mutata sunt.

**Quomodo omnia tollam?**  
Receptaculum programmatis dele, deinde receptaculum status `~/.cartacolibri` dele (vel ubicumque `CARTACOLIBRI_HOME` monstrat). Hoc est omne: documenta tua propria numquam tacta sunt.

**Num quid speciale in Windows vel macOS?**  
Zip portabilis pro utroque exstat, sed Linux est systema optime probatum. Navigatrum web-grab in CI pro Windows et macOS compilatur et numquam illic manu cursum est. Windows ad id runtime WebView2 requirit. Si systema tuum rogat ut programma depromptum aperire confirmes, confirma solum si id ex pagina proiecti accepisti.

**Cur “alpha”?**  
Quia iuvenis est: nucleus operatur et probatur, sed non in omni systemate, et probationes automaticae in GitHub nondum comprobatae sunt. Asperitates exspecta, et nobis de eis nuntia.

**Num secundum sensum quaerere potest, non solum secundum verba?**  
Ita, ex electione. `cartacolibri embed` semel curre: exemplar inclusionis (embedding model) machinae tuae localis omnem locum in numeros vertit, in fasciculo indicis tui proprio servatos (postea solum loci novi vel mutati iterum fiunt). Deinde `search --mode hybrid` (vel `semantic`) textum invenit etiam cum alia verba quam quaestio tua adhibet. Exemplar inclusionis in machina requirit (pro Ollama: `ollama pull nomic-embed-text`). Sine eo, quaestio verborum exacte ut antea operatur. `cartacolibri eval` metitur quam bene quisque modus inveniat quod exspectas.

**Quid facere non potest?**  
Agentes qui sponte agant non habet, nec quaestionem interretialem, nec rationes usorum, nec applicationem telephoni, nec synchronizationem inter computatra. Quaestio verborum exacta est, sed instrumenta perspicientiae (repugnantiae, duplicata, chronologia, nomina et numeri) regulis verborum et numerorum utuntur, non intellectu: ad res probandas monstrant, sententiae non sunt. Responsa tam bona sunt quam exemplar quod localiter curris. 8 translationes a loquentibus nativis non probatae sunt, et proiectum est alpha. Epistulae in .msg et .pst non leguntur (in .eml vel .mbox exporta), et sonus et video non transcribuntur.

**Quomodo tituli, stellae et notae reindicationem superant?**  
In indice quaestionis non servantur. In fasciculo parvo suo, `organize.json`, in receptaculo tuo `<home>` habitant, ad viam cuiusque documenti ligati. Itaque **Update index**, plena reindicatio et etiam **Check/Repair** (quod indicem reaedificat) eos intactos relinquunt. Si fasciculum renominas vel moves, pro novo documento habetur, ita ut tituli apud veterem viam maneant.

**Quomodo exemplar securitatis facio et restituo?**  
**Stats** aperi et **Download a backup** preme (capsam nota ut index includatur), vel `cartacolibri backup my.zip` curre. Est unum zip cum summis probatoriis, titulos, notas, greges, quaestiones servatas et notas importatas tuas continens, numquam documenta tua originalia. `cartacolibri backup-check my.zip` id probat, et `cartacolibri restore my.zip` omnia reponit. Zip alibi quam in hoc computatro serva.

**Quomodo signa paginarum, Obsidian vel Zotero importem?**  
**Bring things in** in Library preme, vel `cartacolibri import PATH` curre. Intellegit exportationem signorum navigatri (`.html`), receptaculum thesauri Obsidian, fasciculum Zotero/BibTeX `.bib`, fasciculos Pocket vel Raindrop `.csv` et exportationes Evernote `.enex`. Quodque elementum fit nota parva in bibliotheca tua quam quaerere, titulo notare et citare potes. Originalia tua tantum leguntur.

**Quomodo fontes (feeds) operantur?**  
In **Bring things in → News feeds** inscriptionem RSS vel Atom insere et **Subscribe** preme. Cum **Check now** premis (vel `cartacolibri feeds poll` curris), nova elementa ut notae servantur et indicantur, ita ut de eis quaerere et rogare possis. Nihil sponte in tergo currit. Subscriptiones tuas ut OPML intro et extra ducere potes.

**Quid facit “verify citations”?**  
Postquam AI respondet, CartaColibri omnem sententiam relegit. Si sententia citationem `[S#]` non habet, vel fons citatus non reapse continet quod sententia dicit, signatur `[unsupported]`. Est rete securitatis celere, non garantia: tamen fontem aperi pro omni re gravi.

**Cur pagina interretialis recusata est?**  
web-grab solum paginas publicas affert. Inscriptiones in machina tua propria vel in rete privato (`localhost`, `192.168.x.x`, `10.x.x.x` et similes) recusantur, ita ut pagina interretialis numquam eum decipere possit ut servitia tua interna legat. Si id vere vis, exempli gratia pro intraneto tuo, CartaColibri cum `CARTACOLIBRI_GRAB_LOCAL=1` incipe.

## Cum quid male cedit

Primum `cartacolibri doctor` tempta: aptationem tuam probat et dicit quid emendandum sit.

| Signum | Causa verisimilis | Quid faciendum |
|---|---|---|
| `cartacolibri: command not found` | Receptaculum programmatis in PATH tuo non est. | Cum via plena curre, exempli gratia `./target/release/cartacolibri`, vel launcher ex zip portabili utere. |
| Pagina ad `http://127.0.0.1:8765/` non aperitur | Pagina localis non currit, vel porta occupata est. | `cartacolibri start` curre. Si porta occupata est, `cartacolibri serve --port 8766` curre et illam inscriptionem aperi. |
| Nescis quid male sit | Aliquid in aptatione deest. | `cartacolibri doctor` curre: aptationem probat et dicit quid emendandum sit. |
| Opera AI dicunt se Colibrì attingere non posse | Machina Colibrì non currit, vel ad aliam inscriptionem auscultat (praeter electionem `http://127.0.0.1:8000`). | Eam incipe (`coli web --model ~/colibri-models/<model>`), vel inscriptionem eius per `--url` praebe. Interim **Offline mode (no model)** nota. |
| Fasciculi novi in quaestione non apparent | Index eos nondum vidit. | **Update index** preme, vel `cartacolibri index` curre. `cartacolibri watch` eum sponte recentem servat. |
| Aliqui fasciculi sub “Files skipped” enumerantur | Corrupti, protecti, non sustenti vel scansiones sunt. | `cartacolibri problems` curre ut causam videas. Pro scansionibus OCR accende. |
| Scansiones et imagines nullum textum dant | OCR exstinctum est, vel `tesseract` installatum non est. | `tesseract` installa (et `pdftoppm` pro PDF) et adde `--ocr`, vel pone `CARTACOLIBRI_OCR=1`. |
| Responsum dicit NOT FOUND | Fasciculi electi id non continent. Hoc consulto fit: numquam coniectat. | Proba ut grex rectus electus sit, quaestionem aliter formula, vel fasciculos deficientes ad gregem adde. |
| Navigatrum web-grab non aperitur | Pars systematis deest. | Linux: `libwebkit2gtk-4.1` installa. Windows: runtime WebView2 installa. Interim `cartacolibri grab URL` sine eo operatur. |
| Scriptum tuum proprium `403 missing X-Colibri-UI header` accipit | Haec est probatio securitatis, non vitium. | Caput `X-Colibri-UI: 1` cum omni vocatione ad `/carta/*` mitte. |
| Index fractus videtur: eventa aliena, fasciculi absentes, error de base datorum | Fasciculus indicis laesus est (exempli gratia per ruinam vel discum plenum), vel a receptaculis tuis dissonat. | **Stats** aperi, **Check the index** et deinde **Repair the index** preme, vel `cartacolibri verify --repair` curre. Indicem ex fasciculis tuis reaedificat; tituli, notae et greges tui servantur. |
| Fasciculus praetermissus est quia “too slow” erat | Lectio eius terminum temporis (praeter electionem 120 secundae) excessit, plerumque PDF ingens vel laesum vel scansio maxima. | Terminum auge, exempli gratia `CARTACOLIBRI_EXTRACT_TIMEOUT=600`, deinde **Update index**. Vel fasciculum divide / iterum exporta. Causa sub “Files skipped” monstratur. |
| “AI engine not running … (404)” | Inscriptio ad aliquid quod machina non est monstrat, vel nullum exemplar onustum est. | ⚙ aperi, “Find the engine” preme et inscriptionem quam enumerat elige; tam `…:8000` quam `…:8000/v1` operantur. Cura ut exemplar in Colibri Companion onustum sit. |

## Glossarium verbis simplicibus

- **Index** — Catalogus verborum intra fasciculos tuos, servatus ut quaestiones in ictu oculi fiant pro eo ut omnia iterum legantur.
- **RAG** — “Retrieval-augmented generation” (generatio recuperatione aucta): primum locos pertinentes in fasciculis tuis invenire, deinde AI sinere eis solis utens respondere.
- **Citation [S1]** — Signum ut [S1] vel [S2] in responso. Fasciculum fontem unde sententia venit monstrat, ut eam probare possis.
- **Group** — Index fasciculorum nominatus (proiectum, thema) quem iterum atque iterum quaerere vel de quo rogare potes.
- **Gateway** — Inscriptio interretialis parva (praeter electionem `http://127.0.0.1:8000`) per quam CartaColibri cum machina Colibrì loquitur.
- **Snapshot** — Exemplar HTML paginae interretialis servatum, quotiens cum web-grab servas factum, ut serves quid illo die dixerit.
- **Watch** — Duo: `cartacolibri watch` indicem tuum recentem servat, et `cartacolibri webwatch` paginas quas sequeris iterum affert et quid mutatum sit monstrat.

## Secretum et securitas

- **Ubi res servantur.** Omne quod CartaColibri scribit in uno receptaculo habitat, `<home>`: praeter electionem `~/.cartacolibri`, vel receptaculum in `CARTACOLIBRI_HOME`. Intus: `index.sqlite` (index quaestionis), `groups.json`, `library/uploads/` (fasciculi quos imponis), `outputs/` (eventa quae servare elegisti), `snapshots/` et `web.json` (paginae interretiales servatae), `highlights.json`, `watch.json`, `settings.json` et `clip.token` (arcanum pro bookmarklet: noli communicare).
- **Originalia tua lectione tantum.** CartaColibri documenta tua legit et numquam mutat, movet aut delet.
- **Pagina localis tantum.** Servitor ad `127.0.0.1` solum auscultat, ita ut alia computatra in rete tuo eum attingere non possint. Petitiones quarum inscriptio vel origo localis non est quoque recusat.
- **Caput `X-Colibri-UI`.** Omnis vocatio quam pagina ad servitorem suum facit hoc caput gerit. Pagina interretialis quam in alia tabula visitas id addere non potest, ita ut navigatrum tuum applicationem localem clam pungere non possit.
- **Nihil `127.0.0.1` relinquit praeter paginas quas afferre iubes.** Nulla telemetria, nulla analytica, nulla nubes. web-grab solum inscriptiones quas das (et paginas quas observare elegisti) affert. Situs praesentationis nihil ex aliis servitoribus quoque onerat.
- **Historia praeter electionem exstincta est.** Historia navigatri web-grab solum exstat si eam accendis (`cartacolibri history on`), in disco tuo manet, et `cartacolibri history clear` eam delet.

## Status sincerus

CartaColibri est programma **alpha** (versio 0.2.0-alpha): operatur, sed asperitates exspecta et exemplaria securitatis omnium gravium serva. Linux est platforma optime probata: navigatrum web-grab ibi in CI se ipsum probat. In **Windows et macOS** navigatrum in CI compilatur sed **numquam manu cursum est**. Probationes automaticae in GitHub (CI) in Linux, Windows et macOS transeunt. Documenta tua utroque modo tuta sunt, quia tantum leguntur. Depromptiones portabiles pro Linux, Windows et macOS in pagina **Releases** GitHub sunt (ut praeemissio signatae).

## Securitas

Vulnerabilitatem invenisti? Quaeso privatim nuntia, ut in [SECURITY.md](SECURITY.md) describitur; quaeso ne prius quaestionem (issue) publicam aperias. Quomodo servitor se defendat (loopback tantum, caput `X-Colibri-UI`, nullae inscriptiones privatae in web-grab, originalia lectione tantum) in [docs/threat-model.md](docs/threat-model.md) scriptum est.

## Licentia et gratiae

CartaColibri sub **licentia MIT** editur. Est exsecutio clean-room in Rust: cum machina [Colibrì](https://github.com/JustVugg/colibri) (JustVugg, Apache-2.0) solum per portam HTTP publicam eius loquitur et nihil codicis eius continet. Stratum indicis et quaestionis morem in manuali publico DocFetcheri descriptum sequitur; nullus codex DocFetcheri adhibetur. Navigatrum web-grab in webview systematis operativi ipsius aedificatum est et nullum codicem Falkon continet.

**Alexandru-Ionuț Chiuță** · **Alexandru Dumbrava** (coauctor)

## Plura

[Documentatio plena](docs/cartacolibri.md) · [Machina Colibrì](https://github.com/JustVugg/colibri) · [Contribuere](CONTRIBUTING.md) · [📄 Tutorium PDF illustratum](docs/cartacolibri/CartaColibri-Tutorial.en.pdf)

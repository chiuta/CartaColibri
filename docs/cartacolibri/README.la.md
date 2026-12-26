<p align="center"><img src="../../assets/cartacolibri-logo.png" width="320" alt="CartaColibri — Local AI Library"></p>

<p align="center"><b>Documenta tua, quaesibilia et explicata — 100 % localia.</b></p>

<p align="center"><a href="README.en.md">English</a> · <a href="README.ro.md">Română</a> · <a href="README.fr.md">Français</a> · <a href="README.it.md">Italiano</a> · <a href="README.es.md">Español</a> · <a href="README.pt.md">Português</a> · <a href="README.de.md">Deutsch</a> · <a href="README.hu.md">Magyar</a> · <a href="README.uk.md">Українська</a> · <a href="README.tr.md">Türkçe</a> · <a href="README.crh.md">Qırımtatarca</a> · <a href="README.ru.md">Русский</a> · <a href="README.sr.md">Српски</a> · <a href="README.sk.md">Slovenčina</a> · <a href="README.bg.md">Български</a> · <a href="README.hr.md">Hrvatski</a> · <a href="README.el.md">Ελληνικά</a> · <a href="README.yi.md">ייִדיש</a> · <a href="README.cs.md">Čeština</a> · <a href="README.pl.md">Polski</a> · <a href="README.hy.md">Հայերեն</a> · <a href="README.rue.md">Русиньскый</a> · <a href="README.sq.md">Shqip</a> · <a href="README.mk.md">Македонски</a> · <a href="README.rmy.md">Romani (Vlax)</a> · <a href="README.eo.md">Esperanto</a> · <b>Latina</b></p>

CartaColibri bibliotheca AI localis est in instrumento Colibrì aedificata. Fasciculos quos eligis indicat, sinit eos in momento quaerere, deinde exemplar linguae locale rogat ut coetus fasciculorum tuorum summatim referat, data ex eis extrahat aut synthesin faciat — semper fasciculum fontis citans. Nihil computatrum tuum relinquit, et originalia tua numquam mutantur.

## Primae tuae 5 minutae

Nulla peritia necessaria. Tres gradus, et fasciculos tuos quaesivisti et summatim retulisti.

1. **Incipe.** Exsolve zip portabile et curre launcher, aut scribe `cartacolibri start` in terminali. Navigatrum tuum paginam localem ostendit, `http://127.0.0.1:8765/`.
2. **Adde fasciculum.** In pagina aperi **Library**, scribe viam fasciculi ut `~/Documents` et preme **Add folder**. Prima indicatio magni fasciculi aliquot minuta sumere potest. Fasciculi tui tantum leguntur, numquam mutantur.
3. **Quaere, deinde roga.** Aperi **RAG-fetch**, quaere verbum, nota aliquot fasciculos et crea coetum. Deinde aperi **RAG-CARTA**, elige **Summarize** et preme **Run**. Nondum exemplar AI installatum? Nota **Offline mode (no model)** et tamen tempta.

Terminale malis? Iidem tres gradus:

```bash
cartacolibri start                 # step 1 - leave this window open (use a second one for the rest)
cartacolibri add ~/Documents       # step 2
cartacolibri group set Demo ~/Documents
cartacolibri summarize "main points" --group Demo --mock   # step 3 - --mock = no AI model needed
```

## Quid faciat

- **Library** — omne documentum locale cum loco suo; adde aut tolle fasciculos, imple fasciculos, vide eos, textum OCR optione serva.
- **RAG-fetch** — index textus plenus incrementalis ad modum DocFetcher (verba, “locutiones”, prefixum*, AND/OR/NOT, filtra per genus, magnitudinem, locum) et **coetus** fasciculorum iterum usui.
- **RAG-CARTA** — tria mandata localia in coetu: **summatim refer**, **extrahe** (tabula aut JSON, “NOT FOUND” loco coniecturarum), **synthesin fac** (argumenta, puncta communia, repugnantiae). Omne responsum [S1], [S2]… citat et fontes suos enumerat.
- **Private by design** — nulla nubes, nulla telemetria; originalia tantum leguntur. 27 linguae: EN, RO, FR, IT, ES, PT, DE, HU, UK, TR, CRH, RU, SR, SK, BG, HR, EL, YI, CS, PL, HY, RUE, SQ, MK, RMY, EO, LA.
- **web-grab** — parvum navigatrum Rust (clean-room) cum tabulis quod bibliothecam tuam novit: insigne cum pagina iam servata est (et cum mutata est), documenta cognata dum navigas, servatio uno pressu, quaestiones ad Colibrì tuum locale de pagina — aut per omnes tabulas apertas, cum citationibus. Mandatum et bookmarklet alia navigatra tegunt. Item: 🖍 illuminationes cum pagina servatae, 👁 paginae observatae cum diff mutatorum (`cartacolibri webwatch`), instantanea HTML cuiusque servationis, historia quaesibilis ex optione (`cartacolibri history on`), 🗂📝📊 summatim refer aut extrahe per tabulas, et `?question` in sera inscriptionis ut totam bibliothecam tuam roges.

## Facultates potentes

- **Find** — a live progress bar while indexing; “did you mean…?” for typos, with suggestion chips when nothing matches; duplicates listed, and a plain reason for every skipped file. Scribe filtra in ipsa arca (`ext:pdf`, `path:`, `size:>1mb`, dies `after:`/`before:`, expressiones regulares `re:`), nota **Smart search** ut verba cognata addantur, et vide quot eventa quodque genus fasciculi habeat.
- **Organize** — tags, stella et nota privata in quoque documento; re-indicationem superant. Vide documenta cognata, quae nuper et saepissime aperuisti, et serva quaestiones ut collectiones sagaces.
- **14 mandata** — compare, timeline, glossary, outline, actions, FAQ, flashcards, quiz, translate, explain, contradictions, praeterea summarize, extract et synthesize. Nota **verify citations** ut sententiae quas fontes non suffulciunt signentur, et elige linguam responsi.
- **Chat** — ask follow-up questions across your whole library or one group. Answers cite their sources, or honestly say “not found in your documents” instead of guessing. Quodque responsum notam **Grounding** ostendit et sententias aut numeros quos fontes non suffulciunt signat. Nota “Each question on its own” ut memoria absit, aut documenta ad spatium temporis limita.
- **Share and safeguard** — exporta coetum, tag aut quaestionem ut Markdown, CSV, JSON aut zip, cum citationibus; conspectus Stats cum tabulis et linea temporis; Backup in uno fasciculo cum summis comprobationis; Check/Repair pro indice.
- **Bring things in** — importa signa paginarum navigatri, fasciculum Obsidian, Zotero/BibTeX, CSV Pocket/Raindrop aut exportationes Evernote, et sequere fontes RSS/Atom (OPML intrans et exiens): fiunt notae quaesibiles. Epistulae electronicae, kalendaria, subtituli et codices quoque indicantur.
- **Insight** — “Conflicts” (eadem sententia, alius numerus aut dies), “Topic map” (bullae), “What's new” post diem, “Compare 2” documenta, “Names & numbers” (inscriptiones electronicae, nexus, summae, dies, numeri telephonici), “Dossier” de nomine, et “Fact-check my text” cum bibliotheca tua.
- **Automate and connect** — `digest` quaestionem servatam iterum exsequitur et nova tantum refert (repete, ad fasciculum adice, summatim refer, aut fasciculum epistulae electronicae serva); `mcp` sinit alias applicationes AI in bibliotheca tua quaerere, legere, rogare, facta verificare et dossiers petere, legendi tantum.
- **Copies and dates** — “Duplicates” (documenta quae exemplaria aut paene exemplaria sunt, cum gradu similitudinis) et “Chronology” (omnis sententia data in ordine temporis).
- **Plures analyses** — examen bibliothecae, quid desit, scalae responsorum, vigilia nocturna, apochae, quaestiones perpetuae, advocatus diaboli, investigatio in omnibus linguis, correctiones manus et commodatio inter bibliothecas; praeterea filum cuiusque documenti et “Ostende in pagina” pro locis ex imaginibus lustratis citatis.

## Novum in 0.2.0-alpha.15

- **Examen bibliothecae** — CartaColibri nunc se ipsam in documentis tuis probat. `cartacolibri exam` (vel “Plures analyses” → “Examen bibliothecae”) quaestiones e sententiis fasciculorum tuorum fingit, ut notum sit quod documentum redire debeat, et tibi dicit quotiens quisque investigandi modus id inveniat, cum nota ab 1 ad 10 et consilio. Investigationem metitur; non iudicat num verba exemplaris vera sint.
- **Quid desit** — `gaps` sine ulla AI enumerat quae bibliotheca tua non habeat: documenta memorata sed absentia (“Annexum 3”, “nr. 412/2025”), lacunas in nominibus fasciculorum numeratis (inv-101, inv-102, inv-104 → 103 deest) et menses sine ullo documento in serie ceteroqui constanti.
- **Scalae responsorum** — Quaestio nunc tantum ascendit quantum necesse est. `ladder` primum sine reti, statim, sine exemplari respondet; exemplar tum demum rogatur cum id responsum quaestionem non complectitur. Vides quis gradus responderit et quantum temporis quisque consumpserit.
- **Vigilia nocturna** — `night run` schedam pro quoque documento novo conficit dum computatro non eges: summarium, quaestiones quibus respondet, dies, pecuniae summas et contactus. Interdiu `night ask` (vel “Vigilia nocturna” in pagina) e schedis statim respondet, et exemplari lento opus est tantum ad ea quae schedae non complectuntur.
- **Apochae responsorum** — Quodque responsum ut apocha servari potest: quaestio, loci citati et summa probatoria SHA-256 cuiusque fasciculi fontis. `receipt check` cuilibet eosdem fasciculos habenti — sine AI et sine bibliotheca — dicit num fasciculi immutati sint et quisque locus re vera in fasciculo suo stet. Apocha ostendit responsum certis fasciculis congruere; subscriptio non est nec probat quis eam fecerit.
- **Quaestiones perpetuae** — Quaestionem serva, non investigationem. `standing run` ei iterum respondet postquam nova documenta advenerunt et tantum refert quid in responso mutatum sit: sententias novas, eas quae evanuerunt, et documenta quae inter fontes eius nova sunt.
- **Advocatus diaboli** — Scribe affirmationem, et `devil` enumerat quid in bibliotheca tua eam sustineat et quid contra dicat — sententiam de eadem re cum alio numero vel negatione — et quot documenta sui iuris utraque pars habeat. Nullum exemplar adhibetur. Index est locorum legendorum, non iudicium.
- **Roga una lingua, inveni in omnibus** — `xsearch` quaestionem tuam machina tua propria in linguas vertit quibus documenta tua scripta sunt et quamque versionem investigat; quisque eventus dicit quae lingua eum invenerit, et loci in lingua originali manent. Versiones ipse scribere potes (`--tr`), itaque etiam sine machina operatur.
- **Citationes ad millimetrum** — Pro loco ex imagine lustrata vel photographica citato “Ostende in pagina” rectangula in imagine ducit ibi ipsum ubi locus stat; pro PDF cum strato textus paginam indicat. In linea mandatorum: `locate`. Imagines tesseract requirunt, fasciculi PDF poppler.
- **Manus tua, e correctionibus cognita** — Cum verbum manu scriptum perperam lectum est, id nota per `hand correct WRONG RIGHT` (vel “Correctiones manus”). Recta scriptura exemplari datur ad paginas sequentes eiusdem scriptoris, et idem error legendi postea emendatur. Quisque scriptor profilum suum habere potest. Nihil exercetur et nihil e computatro exit.
- **Filum documenti** — `trail PATH` (vel “Filum documenti” in inspectore) ostendit quomodo documentum intraverit et quid ei postea acciderit: immissum, e tela servatum, a LegatorOCR advectum, in indicem relatum, nomine mutato, in responso citatum. Passus qui tantum e loco vel nomine fasciculi colliguntur ut coniecturae notantur.
- **Commodatio inter bibliothecas** — Per `lend serve` alia CartaColibri in reti tuo quaestionem bibliothecae tuae per `borrow` ponere potest. Bibliotheca tua locos quaerit, et ii te exspectant; ei soli quos probas traduntur — nomen fasciculi et textus, numquam fasciculus neque via capsae. Non operatur donec eam excitaveris, tesseram tuam requirit, et HTTP nudo utitur: utere ea in reti cui confidis.

## Novum in 0.2.0-alpha.3 usque ad alpha.14

- **Filtra in ipsa quaestionis arca** — Scribe `ext:pdf`, `path:contracts`, `size:>1mb`, `after:2025-01`, `before:2025-06-30` vel `re:INV-\d+` (expressionem regularem) iuxta verba tua, et eventa arctantur. Operantur in pagina interretiali, in linea mandatorum et per API.
- **Quaestio sagax** — Nota “Quaestio sagax”, et intellegentia artificialis localis tua pauca synonyma et verba cognata addit (ut simplex OR, ita ut congruentiae exactae primum maneant). Verba addita sub arca monstrantur. Si nullum instrumentum currit, quaestio solita fit.
- **Colloquium unius quaestionis** — Nota “Quaeque quaestio per se”, et colloquium priores quaestiones obliviscitur: omne responsum ex solis documentis tuis venit, cum fontibus suis.
- **Servitor MCP aliis applicationibus AI** — `cartacolibri mcp` sinit alias applicationes intellegentiae artificialis bibliothecam tuam quaerere, documentum legere et de eo quaestiones ponere per Model Context Protocol. Legendi tantum est, in computatro tuo currit et ad ea tantum documenta pervenit quae quaestio reddidit.
- **Summarium novorum** — `cartacolibri digest NAME` quaestionem servatam denuo exsequitur et ea tantum documenta refert quae post ultimam vicem apparuerunt. Adde `--every 60` ut singulis horis repetatur, `--out report.md` ut ad fasciculum adiciatur et `--summarize` ut breve compendium ab AI locali tua accipias.
- **Disce quantum responso fidere debeas** — Omne responsum colloquii nunc “Grounding” notam ostendit: quantum cuiusque sententiae re vera in fontibus quos citat inveniatur, cum sententiis iterum inspiciendis et numeris qui in nullo fonte apparent.
- **Duo documenta confer, et omnia nomina numerosque vide** — Nota duo documenta et preme “Compare 2” ut sententiatim videas quid inter duas versiones differat. “Names & numbers” omnes inscriptiones electronicas, nexus, pecuniae summas, dies et numeros telephonicos per bibliothecam tuam enumerat, et ubi appareant. In linea mandatorum: `compare` et `entities`.
- **Repugnantias deprehende, tabulam argumentorum vide, mutata persequere** — “Conflicts” sententias in diversis documentis enumerat quae congruunt praeter numerum aut diem (500 vs 550). “Topic map” documenta tua secundum id quod tractant coniungit. “What's new” enumerat quae post diem aliquem mutata sint. In linea mandatorum: `conflicts`, `topics`, `changes --since`.
- **Textum tuum cum bibliotheca tua verifica** — Inscribe exemplar in “Fact-check my text”, et omnis sententia signatur ut suffulta, partim suffulta, numeri discrepant, aut non inventa, cum optimo testimonio e documentis tuis. “Dossier” colligit omnia quae bibliotheca tua de nomine vel termino dicit, cum diebus et summis suis. Aliae applicationes AI utrumque per servitorem MCP accipiunt.
- **Quaere de spatio temporis, et accipe summaria in fasciculo epistulae electronicae** — In colloquio elige “Documents from … to …”, et responsum ex solis documentis illo tempore mutatis venit (CLI: `chat --since --until`). Tabula argumentorum nunc imago est bullarum quas premere potes. `digest --mail-to you@example.org` etiam singula relata ut fasciculum epistulae electronicae in fasciculo “outbox” servat; adde `--sendmail` ut programmati epistularum computatri tui tradatur. Nihil aliud computatrum tuum relinquit.
- **Servitia colloquii nota coniunge, et compara** — `cartacolibri providers` enumerat Ollama, LM Studio, openset-llm, Locally Uncensored, Mistral, OpenAI, Gemini, Cohere, NVIDIA, Claude et Meta; `--provider NAME:MODEL` unum in colloquio et mandatis adhibet, et `versus` plura eandem quaestionem de iisdem locis rogat. Servitia nubis postulant `--allow-cloud` et clavem, quia loci tui ad ea mittuntur.
- **Historia colloquii, et bottonus ad navigatrum web-grab** — Sub colloquio nunc index est colloquiorum tuorum praeteritorum: quaere in iis, aperi unum ut legas et ibi pergas ubi destitisti, dele unum vel omnia. In navigatro tuo tantum servantur. In “Bring things in” novus bottonus navigatrum web-grab in eadem bibliotheca aperit. Etiam totam historiam ut unum fasciculum servare et rursus importare potes; idem formatum apertum est quo Colibri Companion utitur ([docs/CHAT-HISTORY.la.md](../CHAT-HISTORY.la.md)).
- **OCR cum LegatorOCR, “Delete selected”, causae praetermissionis legibiles** — Imagines scaneatae et photographiae nunc per LegatorOCR legi possunt, idem programma quo Colibri Companion utitur (tesseract adhuc operatur). Novus bottonus “Delete selected”, `cartacolibri forget` et ✕ iuxta fasciculos praetermissos eos in perpetuum e bibliotheca tollunt, fasciculis ipsis intactis. Causae cur fasciculus praetermissus sit nunc lingua tua apparent, et terminus magnitudinis 80 MB per CARTACOLIBRI_MAX_FILE_MB augeri potest.
- **Exemplaria inveni, et bibliothecam tuam ut lineam temporis lege** — “Duplicates” documenta enumerat quae exemplaria aut paene exemplaria inter se sunt, cum gradu similitudinis. “Chronology” omnem sententiam datam bibliothecae tuae in ordine temporis ponit, cum documento unde venit. In linea mandatorum: `dupes`, `chronology`.
- **Quaere per significationem, metire quaestionem tuam, plura formata** — `embed` quaestionem per significationem parat cum exemplari immersionis instrumenti tui localis; `search --mode hybrid` deinde textus invenit qui alia verba quam quaestio tua adhibent, et `eval` metitur quam bene quisque modus inveniat quod exspectas. Nova formata: tar et tar.gz, tabulae et pelliculae OpenDocument, fasciculi Office cum macro, et vetera doc, xls et ppt per antiword, catdoc aut LibreOffice. Instrumenta totius bibliothecae (nomina et numeri, exemplaria, repugnantiae, argumenta) a minutis ad minus quam secundum in 20.000 documentis reducta sunt, et filtra nunc totam bibliothecam vident.
- **Botton qui verum dicunt, et nullus terminus 10 minutorum amplius** — “Open the web-grab browser” nunc comprobat navigatrum re vera apertum esse et, si non est, causam quam dedit ostendit. Novus bottonus “Open LegatorOCR” iuxta optiones OCR fenestram LegatorOCR aperit. Longum mandatum aut colloquium (magnum exemplar in magno coetu multa minuta sumere potest) a pagina post 10 minuta cum “The operation was aborted” non iam interrumpitur: solus terminus instrumenti ipsius valet, et horologium monstrat quamdiu currat.
- **LegatorOCR viam suam invenit, et imagines latas totas legit** — CartaColibri nunc LegatorOCR iuxta se quaerit, in fasciculo `App` et in fasciculis downloadi exsoluti, et exemplar quod addis sine renovatione animadvertit. Imagines JPG latae non iam in duas partes secantur, ita ut nullae lineae pereant, et PDF scaneati per OCR leguntur etiam cum poppler installatum est. “Open LegatorOCR” etiam fasciculum `from-legatorocr` facit qui ad bibliothecam tuam pertinet: serva ibi PDF aut textum et bibliothecae proximo indice accedit.
- **Ex LegatorOCR directe in bibliothecam tuam serva** — Cum LegatorOCR ex CartaColibri aperitur, eius menu File nunc offert “Save PDF to the CartaColibri library”. PDF in fasciculum `from-legatorocr` bibliothecae tuae sine fenestra fasciculorum it (nomini iam existenti -2, -3, … additur ne quid substituatur) et cum ceteris indicatur. Hoc postulat aedificationem LegatorOCR quae novum articulum menu continet; veteres adhuc operantur, tantum in illum fasciculum manu servas.
- **Bibliothecam et eventa per quamvis columnam ordina** — Preme caput columnae in indice bibliothecae aut in eventis quaestionis ut ordines: nomen ab A ad Z, genus, magnitudo (maximum primum) aut locus. Secundus pressus ordinem invertit, tertius ordinem originalem restituit (in eventis: secundum pertinentiam). Sagitta in capite directionem monstrat, capita cum tabulario operantur (Tab, deinde Enter aut Space) et lectores scaenae ordinem nuntiant.
- **Quae LegatorOCR servat ultro bibliothecae accedunt, et documenta renominare potes** — Fasciculi a LegatorOCR in fasciculum `from-legatorocr` bibliothecae servati nunc sponte excipiuntur: intra paucas secundas postquam fasciculus completus est, indicatur et in indice apparet, et nuntius dicit quot advenerint. Non opus est premere “Update index”. Novus bottonus Rename iuxta Delete selected ipsum fasciculum in suo fasciculo renominat (extensio servatur, nomen iam occupatum recusatur), et ingressus bibliothecae et quivis coetus qui eum enumerat sequuntur, ita ut nihil iterum indicetur.
- **Epistulas manu scriptas lege et eventa tantum serva** — Accende “Read handwriting” (in tabula laterali, aut `--handwriting`, aut `CARTACOLIBRI_HANDWRITING=1`) et photographiae aut imagines scaneatae epistularum manu scriptarum ad tuum instrumentum AI mittuntur, quod imaginem inspicit et textum scribit; ille textus indicatur et quaeri potest sicut quodvis documentum. Si exemplar imagines videre non potest, OCR solitum adhibetur. Novum mandatum, Letters: events only (`cartacolibri task letters`), deinde compendium scribit quod ea tantum servat quae acciderunt — quis, quid, quando, ubi — et salutationes, adfectus et opiniones omittit; verbum quod exemplar legere non potuit manet [illegible] et numquam coniectatur. Exemplar est primum quod instrumentum tuum enumerat, aut `COLI_VISION_MODEL`. Ut quam optime legatur, imago prius dirigitur et umbrae eius aequantur, paginae altae in tenias se tegentes secantur, omnis pagina bis legitur (aucta et simplex) et duae lectiones verbatim comparantur; verba dubia [?word] signantur, et nomina, numeri et dies numquam coniectantur. Optimum exemplar visionis quod instrumentum tuum enumerat sponte eligitur, index nominum et locorum in `handwriting-words.txt` (unum in linea, in fasciculo datorum CartaColibri) exemplari adiuvat ut ea recte scribat, `COLI_HANDWRITING_LANG` ei linguam dicit, et omnis lectio servatur ita ut pagina numquam bis legatur. Imagines TIFF et BMP quoque operantur, et `COLI_HANDWRITING_QUALITY=fast` diligentiam pro celeritate permutat. Imagines ad instrumentum in hoc computatro aut in tua rete locali tantum eunt (alibi `COLI_ALLOW_CLOUD=1` postulat), pagina vacua numquam ad exemplar mittitur, et pagina quae in medio deficit ibi pergit ubi destitit.
- **Scriptura manu facta: paginae obliquae, inversae et lineatae melius leguntur** — Pagina oblique photographata prius dirigitur, lineae regulatae codicis tolluntur, et mensa et margines vacui resecantur, ita ut scriptura imaginem impleat. Si prima tenia non ut lingua legitur, pagina quarta, dimidia et tribus quartis parte versa temptatur et optimus situs servatur: photographia a latere capta aut scansio inversa inserta non iam ut nugae redit. Paginae altae inter lineas textus secantur, numquam per unam, et lectiones cuiusque teniae per se comparantur, ita ut pagina longa lineatim examinetur. Nomina ex `handwriting-words.txt` ad orthographiam tuam restituuntur cum lectio ea sine signis diacriticis aut una littera erroris scripsit, ș et ț Romanica semper cum virgula exeunt (numquam cum cedilla), garrulitas exemplaris, repetitio infinita et signa invisibilia tolluntur, et mandatum nunc scripturam et orthographiam veterem linguae novit (Kurrent pro Germanica, Romanica vetustior). Ad lectionem diligentissimam pone `COLI_HANDWRITING_QUALITY=max`: tertia lectio contrastu alto, quaeque ex tribus alio modo rogata (littera per litteram, numeri et dies primum), et suffragium.
- **Claves laterales pro LegatorOCR, historia colloquii et exemplari tutelae bibliothecae; celerius cum bibliothecis magnis** — Tres claves novae in taenia laterali: “LegatorOCR aperire” (illuc ex tabula bibliothecae translata), “Historia colloquii” (colloquium ad sermones tuos priores aperit) et “Exemplar tutelae bibliothecae”. Fenestra tutelae exemplar depromit et nunc etiam restituere potest: elige fasciculum zip, statim inspicitur et proximo CartaColibri initio restituitur; usque ad id tempus abrogare potes. Bibliotheca milium documentorum celerius aperitur: index primos 300 versus struit et plures addit dum volvis, et duae imagines paginae multo minores sunt.

## Novum in 0.2.0-alpha.2

- **Inscriptio instrumenti simpliciter operatur** — `http://127.0.0.1:8000` et `http://127.0.0.1:8000/v1` ambo recta sunt. CartaColibri indicem exemplarium ex `/v1/models` legit, exemplar onustum sponte eligit et paginam `/health` non iam requirit. Hoc nuntium “AI engine not running (404)” emendat.
- **Intellegentiam tuam ipse invenit** — CartaColibri instrumentum currens in hoc computatro quaerit: ipsas optiones Colibri Companion, fasciculum inventionis, deinde portas locales consuetas (8000, 8080, 11434, 1234, 8001, 5000). Solae inscriptiones loopback temptantur. Aperi ⚙ ut videas quid inventum sit, aut preme “Start Colibri Companion”.
- **Status vivus et celeritas** — Caput exemplar currens ostendit et utrum sponte inventum sit, per paucas secundas renovatum. Sub quoque responso vides tokens adhibitos et celeritatem; infra 3 tokens/s admonitio accipis ut exemplar minus eligas. Petitiones ad instrumentum una post alteram eunt.
- **Paginae interretiales ex dialogo importandi** — In “Bring things in” fontes novorum web-grab cesserunt: inscribe inscriptionem et serva paginam ut unum fasciculum HTML aut MHTML per se plenum in bibliotheca tua. Fontes adhuc adsunt, complicati.
- **Tres botton in navigatro web-grab** — “Save to folder” exemplar textus in bibliotheca tua servat, “Grab website HTML” paginam servat (Shift+preme pro MHTML), “PDF” eam in PDF imprimit. PDF in Linux tacite fit; in Windows et macOS dialogus impressionis aperitur et eligis “Save as PDF”.
- **Paginae servatae quaeri possunt** — Fasciculi `.mhtml` et `.html` cum recta serie characterum indicantur, ita ut pagina servata sicut quodvis documentum inveniatur. Partes paginae quae in inscriptionibus privatis sunt numquam capiuntur nec nectuntur.

## Initium celere

Aedifica (aut cape zip portabile) et incipe paginam localem. Ad mandata AI etiam instrumentum Colibrì cum exemplari quod memoriae RAM tuae convenit curre (vide eius documenta):

```bash
git clone https://github.com/chiuta/CartaColibri
cd CartaColibri
cargo build --release                       # Rust 1.90+, or use the portable zip
./target/release/cartacolibri serve         # then open http://127.0.0.1:8765/
coli web --model ~/colibri-models/<model>   # Colibrì engine, only for the AI tasks
```

Aut utere linea mandatorum, sine exemplari ad temptandum (`--mock` est subsidium offline):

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
| `start [--folder F] [--port N] [--no-open] [--no-serve]` | Initium ductum: elige fasciculum, indica eum, aperi paginam interretialem. |
| `doctor` | Instrumentum, OCR, instrumenta PDF, discum et portam comprobat, et emendationem exactam pro quoque problemate imprimit. |
| `add FOLDER`, `remove FOLDER`, `folders`, `index [FOLDER]`, `problems` | Fasciculum adscribe aut obliviscere (fasciculi numquam tanguntur), fasciculos enumera, iterum indica, et fasciculos qui legi non potuerunt enumera. |
| `watch [--interval S]` | Indicem recentem servat: fasciculos omni S secundis iterum perscrutatur. |
| `search QUERY [--ext pdf,txt] [--min-kb N] [--max-kb N] [--path P] [--group G] [--mode bm25\|semantic\|hybrid] [--json]` | Bibliothecam quaerit. Verba, "locutiones", prefixum*, AND/OR/NOT, et filtra in ipsa quaestione: `ext:pdf` `path:contracts` `size:>1mb` `after:2025-01` `before:2025-06-30` `re:INV-\d+`. |
| `list [--group G] [--json]`, `group set/list/show/rm/from-search` | Documenta enumerat; coetus sunt copiae documentorum nominatae quas quaerere aut de quibus rogare potes. |
| `summarize`, `extract`, `synthesize` (same options as `task`, with `--fields`) | Compendia trium mandatorum principalium: summatim refer singula documenta, extrahe campos, aut plura in unum responsum coniunge. |
| `grab URL`, `bookmarklet` | Paginam interretialem in bibliothecam servat (HTML, MHTML aut PDF); bookmarklet id ex quovis navigatro facit. |
| `serve [--port N] [--url ENGINE]` | Paginam interretialem in hoc computatro incipit (http://127.0.0.1:PORT). |
| `completions bash\|zsh\|fish\|powershell`, `import-json FILE` | Scriptum completionis per Tab pro conchula tua imprimit; tags, stellas, notas et coetus ut JSON exportatos iterum importat. |
| `task NAME [request] --group G \| --tag T \| --query Q [--mock] [--verify] [--lang xx] [--save md\|html\|txt]` | 14 mandata (compare, timeline, glossary, outline, actions, faq, flashcards, quiz, translate, explain, contradictions, summarize, extract, synthesize); `--verify` sententias signat quarum `[S#]` textus non suffulcit |
| `chat [--group G] [--since DATE] [--until DATE] [--lang xx] [--fallback]` | quaestiones multorum vicum de bibliotheca tua; responsa citantur, aut dicunt “not found in your documents” |
| `tag add/rm/list/show`, `star [--off]`, `note` | tua ipsius ordinatio, per re-indicationem servata |
| `saved add/list/run/rm` | quaestiones servatae / collectiones sagaces |
| `recent`, `related PATH` | quae nuper aperuisti; documenta similia |
| `export [--saved NAME] --format md\|csv\|json\|zip` | coetum, tag aut quaestionem servatam cum citationibus communica |
| `backup OUT [--index]`, `backup-check ZIP`, `restore ZIP` | copia in uno fasciculo cum summis comprobationis; eam comproba; eam restitue |
| `verify [--repair]` | indicem comproba; cum `--repair`, eum ex fasciculis tuis refice |
| `stats`, `timeline` | numeri de bibliotheca tua; documenta per mensem |
| `import PATH` | signa paginarum `.html`, fasciculus Obsidian, `.bib`, Pocket/Raindrop `.csv`, Evernote `.enex` |
| `feeds add/list/rm/poll`, `feeds opml-import/opml-export` | subscriptiones RSS/Atom ut notae servatae |
| `webwatch`, `history` | paginae interretiales observatae cum diff; historia navigationis ex optione |
| `forget PATH… \| --list \| --undo PATH…` | Fasciculos e bibliotheca in perpetuum tollit (idem ac “Delete selected” in pagina interretiali): fasciculi ipsi numquam tanguntur et re-indicatio eos non reducit. `--list` eos ostendit, `--undo` eos iterum admittit. |
| `providers [--json]` | Servitia colloquii quae coniungere potes (Ollama, LM Studio, openset-llm, Locally Uncensored, Mistral, OpenAI, Gemini, Cohere, NVIDIA, Claude, Meta) enumerat et quae parata sint. Utere uno cum `--provider NAME[:MODEL]` in `chat`, `task`, `summarize`…; ea in nube etiam `--allow-cloud` et clavem postulant, quia loci tui ad ea mittuntur. |
| `versus "QUESTION" [--providers mock,colibri,ollama:llama3.2,mistral:MODEL…] [--group G] [--lang xx] [--allow-cloud] [--json]` | Plura exemplaria eandem quaestionem de iisdem locis rogat et ea comparat: tempus, longitudinem, citationes et quot citationes non suffultae videantur, deinde omnia responsa. |
| `digest NAME [--every MIN] [--out FILE.md] [--summarize] [--all] [--mail-to ADDR [--sendmail]]` | Quaestionem servatam iterum exsequitur et ea tantum documenta refert quae post ultimam vicem nova sunt; repetit, ad fasciculum adicit, cum AI locali tua summatim refert, aut fasciculum epistulae electronicae in fasciculo outbox servat. |
| `entities [--kind email\|url\|money\|date\|phone] [--group G] [--json]` | Omnes inscriptiones electronicae, nexus, pecuniae summae, dies et numeri telephonici quos documenta tua commemorant, cum documentis in quibus apparent. |
| `compare A B [--json]` | Duo documenta sententiatim comparat: quam similia sint et quid in uno tantum sit (A et B sunt viae aut earum fines). |
| `conflicts [--group G] [--json]` | Paria sententiarum in diversis documentis quae congruunt praeter numerum aut diem (500 vs 550): candidati ad comprobandum, non sententiae. |
| `dupes [--group G] [--min 0.6] [--json]` | Documenta invenit quae exemplaria aut paene exemplaria inter se sunt (exportationes, exemplaria prima, idem fasciculus bis servatus), cum gradu similitudinis et quantum minoris in altero insit. |
| `chronology [--group G] [--limit N] [--json]` | Omnis sententia data bibliothecae in ordine temporis, cum documento unde venit (dies ut 2025-03-12, 12.03.2025 aut 12/03/2025, dies primus; aut cum nomine mensis in qualibet ex 8 linguis: 12 March 2025, 12 martie 2025). Numerus documentorum menstruus est `timeline`. |
| `embed [--embed-model M] [--batch 32] [--limit N] [--reset] [--mock] [--json]` | Quaestionem per significationem parat: exemplar immersionis instrumenti tui localis quemque locum in vectorem vertit in indice ipsius bibliothecae servatum. Incrementale (loci novi aut mutati tantum), resumibile (`--limit`), et nihil machinam tuam relinquit. Deinde `search --mode semantic` aut `--mode hybrid` (verba et significatio fusa) textus invenit qui alia verba quam quaestio tua adhibent. |
| `eval FILE [--modes bm25,semantic,hybrid] [--json]` | Metitur quam bene quaestio inveniat quod exspectas. FILE unam quaestionem per lineam cum fasciculis exspectatis habet (`question<TAB>file1,file2`) aut est JSON (`[{"q": "...", "expect": ["lease.txt"]}]`). Imprimit hit@1, hit@5, hit@10 et MRR pro quoque modo, et quaestiones quae non inventae sunt. |
| `topics [--json]` | Documenta secundum id quod tractant coniungit (verba eorum maxime propria). |
| `dossier TERM [--json]` | Omnia quae bibliotheca de nomine vel termino dicit: loci per documentum, et dies et summae in eis inventi. |
| `changes --since DATE [--json]` | Documenta post diem mutata (YYYY, YYYY-MM aut YYYY-MM-DD), novissima primum. |
| `factcheck FILE\|- [--json]` | Textum tuum cum bibliotheca comprobat: omnis sententia signatur ut suffulta, partialis, numeri discrepant, aut non inventa, cum optimo testimonio. |
| `mcp [--url ENGINE] [--mock]` | Servitor MCP per stdio ut aliae applicationes AI in bibliotheca tua quaerere, legere, rogare, facta verificare et dossiers petere possint (legendi tantum). |
| `exam [--n 40] [--group G] [--modes bm25,semantic,hybrid] [--answers N] [--json]` | Examen ipsius bibliothecae: quaestiones e sententiis documentorum tuorum factae quemque investigandi modum aestimant, cum nota ab 1 ad 10 et consilio. `--answers N` etiam N quaestiones colloquio ponit et refert quam firmum sit responsorum fundamentum. |
| `gaps [--group G] [--json]` | Quid desit, sine AI: documenta memorata sed absentia, lacunae in nominibus fasciculorum numeratis, menses sine ullo documento. |
| `ladder "QUESTION" [--small NAME:MODEL]… [--min 60] [--group G] [--lang xx] [--receipt FILE] [--json]` | Responsa tantum ascendentia quantum opus est: primum sine reti et sine exemplari, deinde exemplaria `--small`, deinde principale; dicit quis gradus responderit. |
| `night status`, `night run [--max N] [--minutes M] [--quick]`, `night show PATH`, `night ask "QUESTION"` | Vigilia nocturna: scheda pro quoque documento novo (summarium, quaestiones quibus respondet, dies, pecuniae summae, contactus); `night ask` e schedis statim respondet, sine exemplari. |
| `receipt make "QUESTION" [--out FILE]`, `receipt check FILE [--root DIR] [--json]` | Apocha quaestionem, locos citatos et summam probatoriam SHA-256 cuiusque fasciculi fontis continet; `receipt check` eam sine AI et sine bibliotheca recognoscit. Subscriptio non est. |
| `standing add NAME "QUESTION"`, `standing list`, `standing rm NAME`, `standing run [NAME] [--every MIN] [--json]` | Quaestiones perpetuae: `run` eis iterum respondet et tantum refert quid in responso mutatum sit. |
| `devil "STATEMENT" [--group G] [--json]` | Advocatus diaboli: quid affirmationem sustineat et quid contra dicat (alius numerus, negatio), cum documentis sui iuris in utraque parte. Sine exemplari; non iudicium. |
| `xsearch "QUESTION" [--langs hu,de] [--tr "hu: …; de: …"] [--gloss] [--group G] [--json]` | Roga una lingua, inveni in omnibus: quaestio in quaque lingua documentorum tuorum investigatur, a machina tua vel a te versa (`--tr`); `--gloss` locos inventos vertit. |
| `locate PATH "PASSAGE" [--json]` | Ubi in pagina locus stet: pagina et unum rectangulum pro quaque linea. Imagines tesseract requirunt, fasciculi PDF cum strato textus poppler. |
| `hand correct WRONG RIGHT [--hand NAME]`, `hand assign PATH NAME`, `hand forget WRONG`, `hand list`, `hand reread PATH` | Profila manuum: verbum correctum ad paginas sequentes eiusdem scriptoris adhibetur; `reread` facit ut documentum proximo `index` iterum legatur. |
| `trail PATH [--json]` | Filum documenti: quomodo intraverit et quid ei postea acciderit; passus collecti ut coniecturae notantur. |
| `lend serve [--port 8766] [--bind 127.0.0.1]`, `lend token`, `lend pending`, `lend approve ID [--only 1,3]`, `lend deny ID` | Sinit aliam CartaColibri in reti tuo bibliothecam tuam rogare; ei soli loci quos probas traduntur, numquam fasciculus neque via capsae. HTTP nudum: utere eo in reti cui confidis. |
| `borrow URL "QUESTION" --token TOKEN [--wait 120] [--json]` | Quaestionem alii bibliothecae CartaColibri ponit et locos exspectat quos dominus eius probat. |

## Quomodo cohaereant

Stratum 0 — fasciculi tui (legendi tantum) → RAG-fetch — index, quaestio, coetus → RAG-CARTA — mandata AI per instrumentum Colibrì.

## Quaestiones frequentes

**Quid significat “localis”?**  
Omnia in tuo ipsius computatro currunt: pagina, index quaestionis et exemplar AI. Operatur etiam funiculo retis extracto. Solae exceptiones sunt web-grab, quod paginas interretiales quas postulas capit, et inquisitio novae versionis (`cartacolibri doctor --check-update`), quae non nisi te iubente fit.

**Num data mea alicubi mittuntur?**  
Minime. Nulla nubes, nullus calculus, nulla telemetria, nullae analyticae. Solum commercium quod machinam tuam relinquit est id quod expresse iubes: exempli gratia paginae interretiales quas web-grab capit, aut, per `cartacolibri doctor --check-update`, postulatum ad api.github.com (quod inscriptionem IP tuam videt) ad novam versionem quaerendam. Singula in “Privacy and safety” sunt.

**Colibrì non currit. Possumne tamen uti?**  
Ita. Bibliotheca et quaestio numquam exemplar requirunt. Ad summatim referendum, extrahendum et synthesin faciendam nota **Offline mode (no model)** (`--mock` in linea mandatorum): responsum simplex ex fasciculis tuis aedificatum accipis, cum citationibus, sed sine verbis verae AI. Ad responsa vera, incipe instrumentum Colibrì.

**Quid est Colibrì, et num eo egeo?**  
[Colibrì](https://github.com/JustVugg/colibri) est instrumentum locale separatum quod exemplar linguae currit. Eo tantum ad responsa AI eges. Elige exemplar cuius fasciculus minor est quam RAM tua libera, et a parvo incipe. Vide ipsa documenta Colibrì.

**Quos fasciculos legere potest?**  
Textus et notas (txt, md, rst, log, csv, json, yaml, html, rtf), fasciculos PDF, Word, OpenDocument, PowerPoint et Excel (docx, odt, pptx, xlsx), epub, et, cum OCR accensum est, imagines et PDF scaneatos. Item epistulas electronicas (eml, mbox), kalendaria et contacta (ics, vcf), archiva zip, tar et tar.gz, tabulas et pelliculas OpenDocument (ods, odp), et vetera fasciculos doc, xls et ppt cum antiword, catdoc aut LibreOffice installatum est.

**Quid de imaginibus scaneatis et photographiis documentorum?**  
Accende OCR (`--ocr`, aut `CARTACOLIBRI_OCR=1`). `tesseract` in computatro tuo installatum requirit, et `pdftoppm` pro PDF scaneatis. Pagina tibi dicit cum tesseract deest.

**Quomodo renovo?**  
Versio portabilis: cape zip novius et exsolve. Ex fonte: `git pull`, deinde `cargo build --release`. Data tua in `~/.cartacolibri` ubi sunt manent, et index sponte renovatur, pro iis tantum quae mutata sunt.

**Quomodo omnia tollo?**  
Dele fasciculum programmatis, deinde dele fasciculum status `~/.cartacolibri` (aut quo `CARTACOLIBRI_HOME` monstrat). Hoc est omne: documenta tua numquam tacta sunt.

**Estne quid speciale in Windows aut macOS?**  
Zip portabile pro utroque exstat, sed Linux est systema optime probatum. Navigatrum web-grab in CI pro Windows et macOS compilatur et numquam ibi manu cursum est. Windows runtime WebView2 ei requirit. Si systema tuum te rogat ut aperiendum programma downloadatum confirmes, confirma tantum si id ex pagina proiecti accepisti.

**Estne stabile?**  
0.2.0 est prima editio stabilis: nucleus operatur et probatum est, et probationes automaticae in GitHub in Linux, Windows et macOS succedunt. Navigatrum web-grab nondum umquam manu in Windows aut macOS actum est. Exspecta aliquas asperitates, et nos de eis certiores fac.

**Potestne per significationem quaerere, non solum per verba?**  
Ita, ex optione. Curre `cartacolibri embed` semel: exemplar immersionis instrumenti tui localis omnem locum in numeros vertit, in fasciculo indicis tui servatos (postea soli loci novi aut mutati iterum fiunt). Deinde `search --mode hybrid` (aut `semantic`) textum invenit etiam cum alia verba quam quaestio tua adhibet. Exemplar immersionis in instrumento requirit (pro Ollama: `ollama pull nomic-embed-text`). Sine eo, quaestio per verba prorsus ut antea operatur. `cartacolibri eval` metitur quam bene quisque modus inveniat quod exspectas.

**Quid facere non potest?**  
Agentes qui per se agant non habet, neque quaestionem in interrete, neque rationes usorum, neque applicationem telephonicam, neque synchronizationem inter computatra. Quaestio verborum exacta est, sed instrumenta perspicientiae (discrepantiae, duplicata, chronologia, nomina et numeri) regulis verborum et numerorum utuntur, non intellectu: res inspiciendas monstrant, non sunt sententiae. Responsa tam bona sunt quam exemplar quod localiter agis. Octo translationes a nativis locutoribus non sunt probatae, et inceptum novum est. Epistulae in .msg et .pst non leguntur (exporta eas in .eml vel .mbox), et sonus et video non transcribuntur.

**Quomodo tags, stellae et notae re-indicationem superant?**  
In indice quaestionis non servantur. In parvo fasciculo proprio vivunt, `organize.json`, in fasciculo `<home>` tuo, ad viam cuiusque documenti ligatae. Itaque **Update index**, re-indicatio plena et etiam **Check/Repair** (quod indicem reficit) eas intactas relinquunt. Si fasciculum renominas aut moves, pro novo documento habetur, itaque tags cum via vetere manent.

**Quomodo copiam servo et restituo?**  
Aperi **Stats** et preme **Download a backup** (nota arculam ut indicem includas), aut curre `cartacolibri backup my.zip`. Est unum zip cum summis comprobationis, tenens tags, notas, coetus, quaestiones servatas et notas importatas tuas, numquam documenta tua originalia. `cartacolibri backup-check my.zip` eum probat, et `cartacolibri restore my.zip` omnia reponit. Serva zip alibi quam in hoc computatro.

**Quomodo signa paginarum, Obsidian aut Zotero importo?**  
Preme **Bring things in** in Library, aut curre `cartacolibri import PATH`. Intellegit exportationem signorum paginarum navigatri (`.html`), fasciculum vault Obsidian, fasciculum `.bib` Zotero/BibTeX, fasciculos `.csv` Pocket aut Raindrop et exportationes Evernote `.enex`. Quodque item fit parva nota in bibliotheca tua quam quaerere, tag signare et citare potes. Originalia tua tantum leguntur.

**Quomodo fontes novorum operantur?**  
In **Bring things in → News feeds**, inscribe inscriptionem RSS aut Atom et preme **Subscribe**. Cum premis **Check now** (aut curris `cartacolibri feeds poll`), nova item ut notae servantur et indicantur, ita ut de eis quaerere et rogare possis. Nihil per se in fundo currit. Subscriptiones tuas ut OPML importare et exportare potes.

**Quid facit “verify citations”?**  
Postquam AI respondit, CartaColibri omnem sententiam iterum legit. Si sententia citationem `[S#]` non habet, aut fons citatus re vera non continet quod sententia dicit, signatur `[unsupported]`. Est rete securitatis celere, non fides: pro quovis gravi fontem tamen aperi.

**Cur pagina interretialis recusata est?**  
web-grab paginas publicas tantum capit. Inscriptiones in tua ipsius machina aut rete privato (`localhost`, `192.168.x.x`, `10.x.x.x` et similes) recusantur, ita ut pagina interretialis numquam eum decipere possit ut servitia tua interna legat. Si id vere vis, exempli gratia pro tuo intraneto, incipe CartaColibri cum `CARTACOLIBRI_GRAB_LOCAL=1`.

## Cum quid male it

Primum tempta `cartacolibri doctor`: configurationem tuam comprobat et dicit quid emendandum sit.

| Signum | Causa verisimilis | Quid faciendum |
|---|---|---|
| `cartacolibri: command not found` | Fasciculus programmatis in PATH tua non est. | Curre eum cum via plena, exempli gratia `./target/release/cartacolibri`, aut utere launcher ex zip portabili. |
| Pagina in `http://127.0.0.1:8765/` non aperitur | Pagina localis non currit, aut porta occupata est. | Curre `cartacolibri start`. Si porta occupata est, curre `cartacolibri serve --port 8766` et aperi illam inscriptionem. |
| Nescis quid male sit | Aliquid in configuratione deest. | Curre `cartacolibri doctor`: configurationem comprobat et dicit quid emendandum sit. |
| Mandata AI dicunt se ad Colibrì pervenire non posse | Instrumentum Colibrì non currit, aut in alia inscriptione auscultat (sponte `http://127.0.0.1:8000`). | Incipe id (`coli web --model ~/colibri-models/<model>`), aut inscriptionem eius cum `--url` trade. Interim nota **Offline mode (no model)**. |
| Fasciculi novi in quaestione non apparent | Index eos nondum vidit. | Preme **Update index**, aut curre `cartacolibri index`. `cartacolibri watch` eum sponte recentem servat. |
| Aliqui fasciculi sub “Files skipped” enumerantur | Corrupti, protecti, non suffulti aut imagines scaneatae sunt. | Curre `cartacolibri problems` ut videas cur. Pro imaginibus scaneatis, accende OCR. |
| Imagines scaneatae et imagines nullum textum dant | OCR exstinctum est, aut `tesseract` non est installatum. | Installa `tesseract` (et `pdftoppm` pro PDF) et adde `--ocr`, aut pone `CARTACOLIBRI_OCR=1`. |
| Responsum dicit NOT FOUND | Fasciculi electi id non continent. Hoc consulto fit: numquam coniectat. | Comproba ut rectus coetus electus sit, quaestionem aliter formula, aut fasciculos deficientes ad coetum adde. |
| Navigatrum web-grab non aperitur | Pars systematis deest. | Linux: installa `libwebkit2gtk-4.1`. Windows: installa runtime WebView2. Interim `cartacolibri grab URL` sine eo operatur. |
| Tuum scriptum accipit `403 missing X-Colibri-UI header` | Haec est comprobatio securitatis, non error. | Mitte caput `X-Colibri-UI: 1` cum omni vocatione ad `/carta/*`. |
| Index fractus videtur: eventa singularia, fasciculi absentes, error de base datorum | Fasciculus indicis laesus est (exempli gratia casu aut disco pleno), aut a fasciculis tuis discrepat. | Aperi **Stats**, preme **Check the index** et deinde **Repair the index**, aut curre `cartacolibri verify --repair`. Indicem ex fasciculis tuis reficit; tags, notae et coetus tui servantur. |
| Fasciculus praetermissus est quia “nimis lentus” erat | Lectio eius terminum temporis excessit (sponte 120 secundae), plerumque PDF ingens aut laesum vel imago scaneata permagna. | Auge terminum, exempli gratia `CARTACOLIBRI_EXTRACT_TIMEOUT=600`, deinde **Update index**. Aut divide / iterum exporta fasciculum. Causa sub “Files skipped” monstratur. |
| “AI engine not running … (404)” | Inscriptio ad aliquid monstrat quod instrumentum non est, aut nullum exemplar onustum est. | Aperi ⚙, preme “Find the engine” et elige inscriptionem quam enumerat; et `…:8000` et `…:8000/v1` operantur. Cura ut exemplar in Colibri Companion onustum sit. |

## Glossarium verbis simplicibus

- **Index** — Catalogus verborum intra fasciculos tuos, servatus ut quaestiones in nictu oculi fiant neque omnia iterum legantur.
- **RAG** — “Retrieval-augmented generation”: primum loca pertinentia in fasciculis tuis inveni, deinde sine AI illis solis utens respondeat.
- **Citatio [S1]** — Signum ut [S1] vel [S2] in responso. Ad fasciculum fontis monstrat unde sententia venit, ut eam comprobare possis.
- **Coetus** — Index nominatus fasciculorum (proiectum, argumentum) quem iterum atque iterum quaerere vel de eo rogare potes.
- **Porta** — Parva inscriptio interretialis (sponte `http://127.0.0.1:8000`) per quam CartaColibri cum instrumento Colibrì loquitur.
- **Instantaneum** — Exemplar HTML servatum paginae interretialis, quoties eam cum web-grab servas factum, ut servares quid illo die diceret.
- **Observare** — Duo: `cartacolibri watch` indicem tuum recentem servat, et `cartacolibri webwatch` paginas quas sequeris iterum capit et mutata ostendit.

## Secretum et securitas

- **Ubi res servantur.** Omnia quae CartaColibri scribit in uno fasciculo vivunt, `<home>`: sponte `~/.cartacolibri`, aut fasciculus in `CARTACOLIBRI_HOME`. Intus: `index.sqlite` (index quaestionis), `groups.json`, `library/uploads/` (fasciculi quos imples), `outputs/` (eventa quae servare elegisti), `snapshots/` et `web.json` (paginae interretiales servatae), `highlights.json`, `watch.json`, `settings.json` et `clip.token` (secretum pro bookmarklet: noli communicare).
- **Originalia tua legendi tantum sunt.** CartaColibri documenta tua legit et numquam mutat, movet aut delet.
- **Pagina localis tantum est.** Servitor in `127.0.0.1` tantum auscultat, itaque alia computatra in rete tua ad eum pervenire non possunt. Etiam petitiones recusat quarum inscriptio aut origo localis non est.
- **Caput `X-Colibri-UI`.** Omnis vocatio quam pagina ad servitorem suum facit hoc caput gerit. Pagina interretialis quam in alia tabula visitas id addere non potest, itaque navigatrum tuum cogere non potest ut applicationem localem post tergum tuum pulset.
- **Nihil `127.0.0.1` relinquit praeter quae ipse iubes.** Nulla telemetria, nullae analyticae, nulla nubes. web-grab inscriptiones tantum capit quas ei das (et paginas quas observare elegisti), et `cartacolibri doctor --check-update` indicem editionum ab api.github.com petit tantum cum id exsequeris. Situs praesentationis nihil ex aliis servitoribus onerat.
- **Historia sponte exstincta est.** Historia navigatri web-grab tantum exstat si eam accendis (`cartacolibri history on`), in disco tuo manet, et `cartacolibri history clear` eam delet.

## Status sincerus

CartaColibri in versione **0.2** est (prima editio stabilis): operatur, sed exspecta asperitates et res graves in copiis subsidiariis serva. Linux est suggestus optime probatus: navigatrum web-grab ibi in CI se ipsum probat. In **Windows et macOS** navigatrum in CI compilatur, sed **numquam manu actum est**. Probationes automaticae in GitHub (CI) in Linux, Windows et macOS succedunt. Tua documenta utrimque tuta sunt, quia tantum leguntur. Onerationes portabiles pro Linux, Windows et macOS in pagina **Releases** GitHub sunt.

## Securitas

Vulnerabilitatem invenisti? Quaeso, eam privatim refer, ut in [SECURITY.md](../../SECURITY.md) describitur; quaeso, noli primum quaestionem publicam aperire. Quomodo servitor se defendat (loopback tantum, caput `X-Colibri-UI`, nullae inscriptiones privatae in web-grab, originalia legendi tantum) in [docs/threat-model.md](../threat-model.md) scriptum est.

## Licentia et grates

CartaColibri sub **licentia Apache-2.0** editur. Est exsecutio Rust clean-room: cum instrumento [Colibrì](https://github.com/JustVugg/colibri) (JustVugg, Apache-2.0) per solam portam HTTP publicam eius loquitur et nihil codicis eius continet. Stratum indicis et quaestionis morem in manuali publico DocFetcher descriptum sequitur; nullus codex DocFetcher adhibetur. Navigatrum web-grab in webview ipsius systematis operativi aedificatum est et nullum codicem Falkon continet.

**Alexandru-Ionuț Chiuță** · **Alexandru Dumbrava** (coauctor)

## Plura

[Full documentation](../cartacolibri.md) · [Colibrì engine](https://github.com/JustVugg/colibri) · [Contributing](../../CONTRIBUTING.md) · [📄 Tutorium PDF illustratum](CartaColibri-Tutorial.la.pdf)

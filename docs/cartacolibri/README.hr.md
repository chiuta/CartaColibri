<p align="center"><img src="../../assets/cartacolibri-logo.png" width="320" alt="CartaColibri — Local AI Library"></p>

<p align="center"><b>Tvoji dokumenti, pretraživi i objašnjeni — 100 % lokalno.</b></p>

<p align="center"><a href="README.en.md">English</a> · <a href="README.ro.md">Română</a> · <a href="README.fr.md">Français</a> · <a href="README.it.md">Italiano</a> · <a href="README.es.md">Español</a> · <a href="README.pt.md">Português</a> · <a href="README.de.md">Deutsch</a> · <a href="README.hu.md">Magyar</a> · <a href="README.uk.md">Українська</a> · <a href="README.tr.md">Türkçe</a> · <a href="README.crh.md">Qırımtatarca</a> · <a href="README.ru.md">Русский</a> · <a href="README.sr.md">Српски</a> · <a href="README.sk.md">Slovenčina</a> · <a href="README.bg.md">Български</a> · <b>Hrvatski</b> · <a href="README.el.md">Ελληνικά</a> · <a href="README.yi.md">ייִדיש</a> · <a href="README.cs.md">Čeština</a> · <a href="README.pl.md">Polski</a> · <a href="README.hy.md">Հայերեն</a> · <a href="README.rue.md">Русиньскый</a> · <a href="README.sq.md">Shqip</a> · <a href="README.mk.md">Македонски</a> · <a href="README.rmy.md">Romani (Vlax)</a> · <a href="README.eo.md">Esperanto</a> · <a href="README.la.md">Latina</a></p>

CartaColibri je lokalna AI knjižnica izgrađena na engineu Colibrì. Indeksira mape koje odabereš, omogućuje ti da ih pretražuješ u tren oka, a zatim traži od lokalnog jezičnog modela da sažme, izvuče podatke iz ili sintetizira grupe tvojih datoteka — uvijek navodeći izvornu datoteku. Ništa ne napušta tvoje računalo, a tvoji izvornici nikad se ne mijenjaju.

## Tvojih prvih 5 minuta

Iskustvo nije potrebno. Tri koraka i pretražit ćeš i sažeti vlastite datoteke.

1. **Pokreni ga.** Raspakiraj prijenosni zip i pokreni pokretač ili utipkaj `cartacolibri start` u terminalu. Tvoj preglednik prikazuje lokalnu stranicu, `http://127.0.0.1:8765/`.
2. **Dodaj mapu.** Na stranici otvori **Knjižnica**, upiši putanju mape poput `~/Documents` i klikni **Dodaj mapu**. Prvo indeksiranje velike mape može potrajati nekoliko minuta. Tvoje se datoteke samo čitaju, nikad ne mijenjaju.
3. **Pretraži, zatim pitaj.** Otvori **RAG-fetch**, pretraži riječ, označi nekoliko datoteka i stvori grupu. Zatim otvori **RAG-CARTA**, odaberi **Sažmi** i klikni **Pokreni**. Još nemaš instaliran AI model? Označi **Izvanmrežni način (bez modela)** i ipak probaj.

Voliš terminal? Ista tri koraka:

```bash
cartacolibri start                 # step 1 - leave this window open (use a second one for the rest)
cartacolibri add ~/Documents       # step 2
cartacolibri group set Demo ~/Documents
cartacolibri summarize "main points" --group Demo --mock   # step 3 - --mock = no AI model needed
```

## Što radi

- **Knjižnica** — svaki lokalni dokument s njegovom lokacijom; dodaj ili ukloni mape, učitaj datoteke, pogledaj ih, po želji spremi OCR tekst.
- **RAG-fetch** — inkrementalni indeks cjelovitog teksta u stilu DocFetchera (riječi, „fraze”, prefiks*, AND/OR/NOT, filtri po vrsti, veličini, lokaciji) i višekratno upotrebljive **grupe** datoteka.
- **RAG-CARTA** — tri lokalna zadatka nad grupom: **sažmi**, **izvuci** (tablica ili JSON, „NOT FOUND” umjesto nagađanja), **sintetiziraj** (teme, zajedničke točke, proturječja). Svaki odgovor navodi [S1], [S2]… i popisuje svoje izvore.
- **Privatno po dizajnu** — bez oblaka, bez telemetrije; izvornici se samo čitaju. 27 jezika: EN, RO, FR, IT, ES, PT, DE, HU, UK, TR, CRH, RU, SR, SK, BG, HR, EL, YI, CS, PL, HY, RUE, SQ, MK, RMY, EO, LA.
- **web-grab** — mali preglednik u Rustu (clean-room) s karticama koji poznaje tvoju knjižnicu: značka kad je stranica već spremljena (i kad se promijenila), srodni dokumenti dok pregledavaš, spremanje jednim klikom, pitanja tvojem lokalnom Colibrìju o stranici — ili o svim otvorenim karticama, s citatima. Naredba i bookmarklet pokrivaju druge preglednike. Također: 🖍 istaknuti dijelovi pohranjeni sa stranicom, 👁 praćene stranice s prikazom razlika što se promijenilo (`cartacolibri webwatch`), HTML snimka svakog spremanja, pretraživa povijest po izboru (`cartacolibri history on`), 🗂📝📊 sažimanje ili izvlačenje podataka kroz kartice i `?question` u adresnoj traci za pitanja cijeloj knjižnici.

## Napredne značajke

- **Find** — a live progress bar while indexing; “did you mean…?” for typos, with suggestion chips when nothing matches; duplicates listed, and a plain reason for every skipped file. Upiši filtre izravno u okvir (`ext:pdf`, `path:`, `size:>1mb`, datumi `after:`/`before:`, regularni izrazi `re:`), označi **Pametno pretraživanje** da dodaš srodne riječi i vidi koliko pogodaka ima svaka vrsta datoteke.
- **Organiziraj** — oznake, zvjezdica i privatna bilješka na svakom dokumentu; preživljavaju ponovno indeksiranje. Pogledaj srodne dokumente, što si nedavno i najčešće otvarao/otvarala te spremi pretraživanja kao pametne zbirke.
- **14 zadataka** — compare, timeline, glossary, outline, actions, FAQ, flashcards, quiz, translate, explain, contradictions, uz summarize, extract i synthesize. Označi **provjeri citate** da se označe rečenice koje izvori ne potkrepljuju i odaberi jezik odgovora.
- **Chat** — ask follow-up questions across your whole library or one group. Answers cite their sources, or honestly say “not found in your documents” instead of guessing. Svaki odgovor prikazuje ocjenu **Utemeljenost** i označava rečenice ili brojeve koje izvori ne potkrepljuju. Označi „Svako pitanje zasebno” za chat bez pamćenja ili ograniči dokumente na vremensko razdoblje.
- **Dijeli i čuvaj** — izvezi grupu, oznaku ili pretraživanje kao Markdown, CSV, JSON ili zip, s citatima; prikaz Statistike s grafikonima i vremenskom crtom; sigurnosna kopija u jednoj datoteci s kontrolnim zbrojevima; Provjera/Popravak za indeks.
- **Unesi sadržaj** — uvezi zabilješke preglednika, Obsidian mapu, Zotero/BibTeX, Pocket/Raindrop CSV ili Evernote izvoze i prati RSS/Atom kanale (OPML unutra i van): postaju bilješke koje se mogu pretraživati. Indeksiraju se i e-pošta, kalendar, titlovi i bilježnice.
- **Uvid** — “Proturječja” (ista rečenica, drukčiji broj ili datum), “Karta tema” (mjehurići), “Što je novo” od nekog datuma, “Usporedi 2” dokumenta, “Imena i brojevi” (e-adrese, poveznice, iznosi, datumi, telefoni), “Dosje” o nekom imenu i “Provjeri moj tekst” prema tvojoj knjižnici.
- **Automatiziraj i povezuj** — `digest` ponovno pokreće spremljeno pretraživanje i javlja samo ono što je novo (ponavljanje, dodavanje u datoteku, sažimanje ili spremanje datoteke e-pošte); `mcp` omogućuje drugim AI aplikacijama da pretražuju, čitaju, pitaju, provjeravaju činjenice i traže dosjee u tvojoj knjižnici, samo za čitanje.
- **Kopije i datumi** — “Duplikati” (dokumenti koji su kopije ili gotovo kopije, uz mjeru sličnosti) i “Kronologija” (svaka rečenica s datumom u vremenskom redoslijedu).
- **Više analiza** — ispit knjižnice, što nedostaje, ljestve odgovora, noćna smjena, potvrde, stalna pitanja, đavolji odvjetnik, pretraživanje na svim jezicima, ispravci rukopisa i posudba među knjižnicama; usto nit svakog dokumenta i „Prikaži na stranici” za odlomke citirane iz skenova.

## Novo u 0.2.0-alpha.15

- **Ispit knjižnice** — CartaColibri sada sam sebe ocjenjuje na tvojim dokumentima. `cartacolibri exam` (ili „Više analiza” → „Ispit knjižnice”) sastavlja pitanja od rečenica iz tvojih vlastitih datoteka, pa se zna koji se dokument mora vratiti, i govori ti koliko ga često svaki način pretraživanja pronalazi, uz ocjenu od 1 do 10 i savjet. Mjeri pretraživanje; ne prosuđuje je li ono što je model napisao istinito.
- **Što nedostaje** — `gaps` navodi, bez ikakvog AI-ja, ono čega u tvojoj knjižnici nema: dokumente koji se spominju, ali ih nema („Prilog 3”, „nr. 412/2025”), rupe u numeriranim nazivima datoteka (inv-101, inv-102, inv-104 → nedostaje 103) i mjesece bez ijednog dokumenta u inače ravnomjernom priljevu.
- **Ljestve odgovora** — Pitanje se sada penje samo onoliko koliko mora. `ladder` najprije odgovara izvanmrežno, odmah, bez modela; model se pita samo kada taj odgovor ne pokriva pitanje. Vidiš koja je prečka odgovorila i koliko je svaka trajala.
- **Noćna smjena** — `night run` izrađuje karticu za svaki novi dokument dok ti računalo ne treba: sažetak, pitanja na koja dokument odgovara, datume, iznose i kontakte. Danju `night ask` (ili „Noćna smjena” na stranici) odgovara iz kartica odmah, a spori model potreban je samo za ono što kartice ne pokrivaju.
- **Potvrde za odgovore** — Svaki se odgovor može spremiti kao potvrda: pitanje, citirani odlomci i SHA-256 kontrolni zbroj svake izvorne datoteke. `receipt check` svakome tko ima iste datoteke govori — bez AI-ja i bez knjižnice — jesu li datoteke nepromijenjene i stoji li svaki odlomak doista u svojoj datoteci. Potvrda pokazuje da odgovor odgovara određenim datotekama; ona nije potpis i ne dokazuje tko ju je izradio.
- **Stalna pitanja** — Spremi pitanje, a ne pretragu. `standing run` ponovno odgovara na njega nakon što stignu novi dokumenti i javlja samo ono što se u odgovoru promijenilo: rečenice koje su nove, one kojih više nema i dokumente koji su novi među njegovim izvorima.
- **Đavolji odvjetnik** — Napiši tvrdnju i `devil` navodi što je u tvojoj knjižnici podupire, a što govori protiv nje — rečenicu o istoj stvari s drukčijim brojem ili negacijom — te koliko neovisnih dokumenata ima svaka strana. Ne koristi se nikakav model. To je popis mjesta koja treba pročitati, a ne presuda.
- **Pitaj na jednom jeziku, nađi na svima** — `xsearch` prevodi tvoje pitanje, tvojim vlastitim mehanizmom, na jezike na kojima su napisani tvoji dokumenti i pretražuje svaku inačicu; svaki rezultat kaže koji ga je jezik pronašao, a odlomci ostaju u izvorniku. Prijevode možeš upisati i sam (`--tr`), pa radi i bez mehanizma.
- **Citati u milimetar** — Za odlomak citiran iz skena ili fotografije „Prikaži na stranici” crta pravokutnike na slici točno ondje gdje odlomak stoji; za PDF s tekstnim slojem daje stranicu. U naredbenom retku: `locate`. Za slike je potreban tesseract, za PDF datoteke poppler.
- **Tvoj rukopis, naučen iz ispravaka** — Kada je rukom pisana riječ pogrešno pročitana, zabilježi to naredbom `hand correct WRONG RIGHT` (ili „Ispravci rukopisa”). Ispravan zapis daje se modelu za sljedeće stranice istog pisca, a isto pogrešno čitanje naknadno se ispravlja. Svaki pisac može imati vlastiti profil. Ništa se ne trenira i ništa ne napušta računalo.
- **Nit dokumenta** — `trail PATH` (ili „Nit dokumenta” u pregledniku) pokazuje kako je dokument stigao i što se s njim otada događalo: učitan, spremljen s weba, stigao iz LegatorOCR-a, indeksiran, preimenovan, citiran u odgovoru. Koraci koji su samo izvedeni iz mjesta ili naziva datoteke označeni su kao pretpostavke.
- **Posudba među knjižnicama** — Uz `lend serve` drugi CartaColibri na tvojoj mreži može postaviti pitanje tvojoj knjižnici naredbom `borrow`. Tvoja knjižnica pronalazi odlomke i oni čekaju na tebe; predaju se samo oni koje odobriš — naziv datoteke i tekst, nikada datoteka ni putanja mape. Isključeno je dok ga ne pokreneš, traži tvoj token i koristi običan HTTP: koristi ga na mreži kojoj vjeruješ.

## Novo u 0.2.0-alpha.3 do alpha.14

- **Filtri izravno u okviru za pretraživanje** — Uz svoje riječi upiši `ext:pdf`, `path:contracts`, `size:>1mb`, `after:2025-01`, `before:2025-06-30` ili `re:INV-\d+` (regularni izraz) i rezultati će se sužiti. Rade na web-stranici, u naredbenom retku i putem API-ja.
- **Pametno pretraživanje** — Označi „Pametno pretraživanje” i tvoja lokalna umjetna inteligencija dodat će nekoliko sinonima i srodnih riječi (kao običan OR, pa točna podudaranja i dalje idu prva). Dodatne riječi prikazane su ispod okvira. Ako nijedan engine nije pokrenut, dobit ćeš obično pretraživanje.
- **Chat s jednim pitanjem** — Označi „Svako pitanje zasebno” i chat zaboravlja prethodna pitanja: svaki odgovor dolazi samo iz tvojih dokumenata, s izvorima.
- **MCP poslužitelj za druge aplikacije umjetne inteligencije** — `cartacolibri mcp` omogućuje drugim aplikacijama umjetne inteligencije da pretražuju tvoju knjižnicu, čitaju dokument i postavljaju pitanja o njemu putem Model Context Protocola. Samo je za čitanje, radi na tvojem računalu i dopire samo do dokumenata koje je vratilo pretraživanje.
- **Sažetak novosti** — `cartacolibri digest NAME` ponovno pokreće spremljeno pretraživanje i javlja samo dokumente koji su se pojavili od zadnjeg puta. Dodaj `--every 60` za ponavljanje svakog sata, `--out report.md` za dodavanje u datoteku i `--summarize` za kratak sažetak od tvoje lokalne umjetne inteligencije.
- **Znaj koliko možeš vjerovati odgovoru** — Svaki odgovor u chatu sada prikazuje ocjenu „Utemeljenost”: koliki se dio svake rečenice doista nalazi u izvorima koje navodi, uz rečenice koje valja provjeriti i brojeve koji se ne pojavljuju ni u jednom izvoru.
- **Usporedi dva dokumenta i vidi svako ime i broj** — Označi dva dokumenta i pritisni „Usporedi 2” da vidiš, rečenicu po rečenicu, po čemu se dvije verzije razlikuju. „Imena i brojevi” navodi svaku e-adresu, poveznicu, novčani iznos, datum i telefonski broj u tvojoj knjižnici te gdje se pojavljuju. U naredbenom retku: `compare` i `entities`.
- **Uoči proturječnosti, pogledaj kartu tema, prati što se promijenilo** — „Proturječja” navodi rečenice u različitim dokumentima koje se slažu osim u jednom broju ili datumu (500 prema 550). „Karta tema” grupira tvoje dokumente prema tome o čemu govore. „Što je novo” navodi što se promijenilo od nekog datuma. U naredbenom retku: `conflicts`, `topics`, `changes --since`.
- **Provjeri činjenice u vlastitom tekstu prema svojoj knjižnici** — Zalijepi nacrt u „Provjeri moj tekst” i svaka će rečenica biti označena kao potkrijepljena, djelomično potkrijepljena, brojevi se razlikuju ili nije pronađena, uz najbolji dokaz iz tvojih dokumenata. „Dosje” prikuplja sve što tvoja knjižnica kaže o nekom imenu ili pojmu, s datumima i iznosima. Druge aplikacije umjetne inteligencije dobivaju oboje putem MCP poslužitelja.
- **Pitaj za vremensko razdoblje i primaj sažetke kao e-poštu u datoteci** — U chatu odaberi „Dokumenti od … do …” i odgovor dolazi samo iz dokumenata izmijenjenih u tom razdoblju (CLI: `chat --since --until`). Karta tema sada je slika s mjehurićima na koje možeš kliknuti. `digest --mail-to you@example.org` također sprema svako izvješće kao datoteku e-pošte u mapu izlazne pošte; dodaj `--sendmail` da je predaš poštanskom programu svojeg računala. Ništa drugo ne napušta tvoje računalo.
- **Poveži chat usluge koje poznaješ i usporedi ih** — `cartacolibri providers` navodi Ollama, LM Studio, openset-llm, Locally Uncensored, Mistral, OpenAI, Gemini, Cohere, NVIDIA, Claude i Meta; `--provider NAME:MODEL` koristi jednu od njih za chat i zadatke, a `versus` postavlja isto pitanje većem broju njih nad istim odlomcima. Usluge u oblaku zahtijevaju `--allow-cloud` i ključ jer im se šalju tvoji odlomci.
- **Povijest chata i gumb za preglednik web-grab** — Ispod chata sada je popis tvojih prošlih razgovora: pretraži ih, otvori jedan da ga pročitaš i nastaviš gdje si stao/stala, izbriši jedan ili sve. Čuvaju se samo u tvojem pregledniku. U „Unesi sadržaj” novi gumb otvara preglednik web-grab nad istom knjižnicom. Cijelu povijest možeš spremiti kao jednu datoteku i uvesti je natrag; to je isti otvoreni format koji koristi Colibri Companion ([docs/CHAT-HISTORY.hr.md](../CHAT-HISTORY.hr.md)).
- **OCR s LegatorOCR-om, „Izbriši odabrano”, čitljivi razlozi preskakanja** — Skenovi i fotografije sada se mogu čitati putem LegatorOCR-a, istog programa koji koristi Colibri Companion (tesseract i dalje radi). Novi gumb „Izbriši odabrano”, `cartacolibri forget` i ✕ pokraj preskočenih datoteka trajno ih uklanjaju iz knjižnice, ne dirajući same datoteke. Razlozi zbog kojih je datoteka preskočena sada se prikazuju na tvojem jeziku, a ograničenje veličine od 80 MB može se podići pomoću CARTACOLIBRI_MAX_FILE_MB.
- **Pronađi kopije i čitaj svoju knjižnicu kao vremensku crtu** — „Duplikati” navodi dokumente koji su kopije ili gotovo kopije jedni drugih, uz mjeru njihove sličnosti. „Kronologija” stavlja svaku rečenicu s datumom iz tvoje knjižnice u vremenski redoslijed, uz dokument iz kojeg dolazi. U naredbenom retku: `dupes`, `chronology`.
- **Pretraživanje po značenju, mjerenje pretraživanja, više formata** — `embed` priprema pretraživanje po značenju pomoću modela ugradnje tvojeg lokalnog enginea; `search --mode hybrid` zatim pronalazi tekstove koji koriste druge riječi od tvojeg pitanja, a `eval` mjeri koliko dobro svaki način pronalazi ono što očekuješ. Novi formati: tar i tar.gz, OpenDocument tablice i prezentacije, Office datoteke s makronaredbama te stari doc, xls i ppt putem antiword, catdoc ili LibreOffice. Alati za cijelu knjižnicu (imena i brojevi, kopije, proturječja, teme) ubrzani su s nekoliko minuta na manje od sekunde na 20 000 dokumenata, a filtri sada vide cijelu knjižnicu.
- **Gumbi koji govore istinu i više nema prekida nakon 10 minuta** — „Otvori preglednik web-grab” sada provjerava je li se preglednik doista otvorio i, ako nije, prikazuje razlog koji je dao. Novi gumb „Otvori LegatorOCR” pokraj OCR opcija otvara prozor LegatorOCR-a. Dugotrajan zadatak ili chat (veliki model na velikoj grupi može trajati mnogo minuta) stranica više ne zaustavlja nakon 10 minuta uz poruku „The operation was aborted”: računa se samo vlastito ograničenje enginea, a mjerač vremena pokazuje koliko dugo traje.
- **LegatorOCR sam nalazi put i čita široke skenove u cijelosti** — CartaColibri sada traži LegatorOCR pokraj sebe, u mapi `App` i u mapama raspakiranog preuzimanja te primjećuje kopiju koju dodaš bez ponovnog pokretanja. Široki JPG skenovi više se ne režu na dva dijela pa se ne gube retci, a skenirani PDF-ovi čitaju se OCR-om čak i kad je poppler instaliran. „Otvori LegatorOCR” također stvara mapu `from-legatorocr` koja pripada tvojoj knjižnici: spremi ondje PDF ili tekst i on se pridružuje knjižnici pri sljedećem indeksiranju.
- **Spremaj iz LegatorOCR-a izravno u svoju knjižnicu** — Kad se LegatorOCR otvori iz CartaColibrija, njegov izbornik Datoteka sada nudi „Spremi PDF u knjižnicu CartaColibri”. PDF odlazi u mapu `from-legatorocr` tvoje knjižnice bez dijaloga za datoteke (postojeće ime dobiva -2, -3, … pa se ništa ne zamjenjuje) i indeksira se zajedno s ostalim. Za to je potrebna inačica LegatorOCR-a koja sadrži novu stavku izbornika; starije i dalje rade, samo spremaš u tu mapu ručno.
- **Sortiraj knjižnicu i rezultate po bilo kojem stupcu** — Klikni naslov stupca u popisu knjižnice ili u rezultatima pretraživanja da sortiraš: naziv od A do Ž, vrsta, veličina (najveće prvo) ili lokacija. Drugi klik obrće redoslijed, treći vraća izvorni redoslijed (za rezultate: po važnosti). Strelica u naslovu pokazuje smjer, naslovi rade s tipkovnicom (Tab, zatim Enter ili Space), a čitači zaslona najavljuju redoslijed.
- **Što LegatorOCR spremi samo se pridružuje knjižnici, a dokumente možeš preimenovati** — Datoteke koje LegatorOCR spremi u mapu `from-legatorocr` knjižnice sada se preuzimaju automatski: nekoliko sekundi nakon što je datoteka dovršena, indeksira se i pojavljuje u popisu, a poruka kaže koliko ih je stiglo. Ne treba pritiskati „Ažuriraj indeks”. Novi gumb Preimenuj pokraj gumba Izbriši odabrano preimenuje samu datoteku u njezinoj mapi (nastavak se zadržava, već zauzeto ime se odbija), a stavka u knjižnici i svaka grupa koja je navodi slijede promjenu, pa se ništa ne indeksira ponovno.
- **Čitaj rukom pisana pisma i zadrži samo događaje** — Uključi „Čitaj rukopis” (u bočnoj ploči, ili `--handwriting`, ili `CARTACOLIBRI_HANDWRITING=1`) i fotografije ili skenovi rukom pisanih pisama šalju se tvojem vlastitom AI engineu, koji gleda sliku i zapisuje tekst; taj se tekst indeksira i može se pretraživati kao svaki dokument. Ako model ne vidi slike, koristi se obični OCR. Novi zadatak, Pisma: samo događaji (`cartacolibri task letters`), zatim piše sažetak koji zadržava samo ono što se dogodilo — tko, što, kada, gdje — a izostavlja pozdrave, osjećaje i mišljenja; riječ koju model nije mogao pročitati ostaje [illegible] i nikad se ne pogađa. Model je prvi koji tvoj engine navodi ili `COLI_VISION_MODEL`. Da bi se čitalo što bolje, slika se prvo ispravlja i izravnavaju joj se sjene, visoke stranice režu se na preklapajuće trake, svaka se stranica čita dvaput (poboljšana i obična) i dva se očitanja uspoređuju riječ po riječ; sumnjive riječi označene su s [?word], a imena, brojevi i datumi nikad se ne pogađaju. Najbolji vizualni model koji tvoj engine navodi bira se sam, popis imena i mjesta u `handwriting-words.txt` (jedno po retku, u podatkovnoj mapi CartaColibrija) pomaže modelu da ih ispravno napiše, `COLI_HANDWRITING_LANG` mu govori jezik, a svako se očitanje čuva pa se stranica nikad ne čita dvaput. Rade i TIFF i BMP slike, a `COLI_HANDWRITING_QUALITY=fast` mijenja pažnju za brzinu. Slike idu samo engineu na ovom računalu ili u tvojoj lokalnoj mreži (bilo gdje drugdje treba `COLI_ALLOW_CLOUD=1`), prazna stranica nikad se ne šalje modelu, a stranica koja zakaže na pola puta nastavlja ondje gdje je stala.
- **Rukopis: iskrivljene, naopake i linirane stranice čitaju se bolje** — Stranica snimljena koso prvo se ispravlja, crte bilježnice se uklanjaju, a stol i prazne margine obrezuju, pa pismo ispunjava sliku. Ako prva traka ne izgleda kao jezik, stranica se pokušava zakrenuti za četvrtinu, pola i tri četvrtine kruga i zadržava se najbolji položaj: fotografija snimljena nabok ili sken uložen naopako više se ne vraća kao besmislica. Visoke stranice režu se između redaka teksta, nikad kroz redak, a očitanja svake trake uspoređuju se zasebno, pa se duga stranica provjerava redak po redak. Imena iz `handwriting-words.txt` vraćaju se na tvoj pravopis kad ih je očitanje napisalo bez dijakritika ili s jednim pogrešnim slovom, rumunjska slova ș i ț uvijek se ispisuju sa zarezom (nikad sa šedilom), modelovo brbljanje, beskrajno ponavljanje i nevidljivi znakovi uklanjaju se, a upit sada poznaje pismo i stari pravopis jezika (Kurrent za njemački, stariji rumunjski). Za najpažljivije čitanje postavi `COLI_HANDWRITING_QUALITY=max`: treće očitanje visokog kontrasta, svako od ta tri zatraženo na drukčiji način (slovo po slovo, prvo znamenke i datumi) i glasanje.
- **Bočni gumbi za LegatorOCR, povijest razgovora i sigurnosnu kopiju knjižnice; brže s velikim knjižnicama** — Tri nova gumba u bočnoj traci: „Otvori LegatorOCR” (premješten onamo iz ploče knjižnice), „Povijest razgovora” (otvara chat kod tvojih prijašnjih razgovora) i „Sigurnosna kopija knjižnice”. Prozor sigurnosne kopije preuzima kopiju, a sada je može i vratiti: odaberi zip, odmah se provjerava i vraća pri sljedećem pokretanju CartaColibrija; dotad možeš odustati. Knjižnica s tisućama dokumenata otvara se brže: popis gradi prvih 300 redaka i dodaje nove dok se pomičeš, a dvije slike stranice mnogo su manje.

## Novo u 0.2.0-alpha.2

- **Adresa enginea jednostavno radi** — `http://127.0.0.1:8000` i `http://127.0.0.1:8000/v1` obje su u redu. CartaColibri čita popis modela s `/v1/models`, sam bira učitani model i više ne treba stranicu `/health`. To ispravlja poruku „AI engine not running (404)”.
- **Sam pronalazi tvoju umjetnu inteligenciju** — CartaColibri traži pokrenut engine na ovom računalu: vlastite postavke Colibri Companiona, datoteku za otkrivanje, zatim uobičajene lokalne priključke (8000, 8080, 11434, 1234, 8001, 5000). Ispituju se isključivo loopback adrese. Otvori ⚙ da vidiš što je pronađeno ili pritisni „Pokreni Colibri Companion”.
- **Status uživo i brzina** — Zaglavlje prikazuje pokrenuti model i je li pronađen automatski, osvježeno svakih nekoliko sekundi. Ispod svakog odgovora vidiš potrošene tokene i brzinu; ispod 3 tokena/s dobivaš savjet da odabereš manji model. Zahtjevi idu engineu jedan po jedan.
- **Web-stranice iz dijaloga za uvoz** — U „Unesi sadržaj” novosni kanali ustupili su mjesto web-grabu: zalijepi adresu i spremi stranicu kao jednu samostalnu HTML ili MHTML datoteku u svoju knjižnicu. Kanali su i dalje ondje, sklopljeni.
- **Tri gumba u pregledniku web-grab** — „Spremi u mapu” čuva tekstualnu kopiju u tvojoj knjižnici, „Preuzmi HTML web-mjesta” sprema stranicu (Shift+klik za MHTML), „PDF” je ispisuje u PDF. PDF je nečujan na Linuxu; na Windowsima i macOS-u otvara se dijalog za ispis i odabereš „Spremi kao PDF”.
- **Spremljene stranice mogu se pretraživati** — Datoteke `.mhtml` i `.html` indeksiraju se s ispravnim skupom znakova, pa se spremljena stranica nalazi kao i svaki dokument. Dijelovi stranice koji se nalaze na privatnim adresama nikad se ne dohvaćaju niti povezuju.

## Brzi početak

Izgradi ga (ili preuzmi prijenosni zip) i pokreni lokalnu stranicu. Za AI zadatke pokreni i engine Colibrì s modelom koji stane u tvoj RAM (vidi njegovu dokumentaciju):

```bash
git clone https://github.com/chiuta/CartaColibri
cd CartaColibri
cargo build --release                       # Rust 1.90+, or use the portable zip
./target/release/cartacolibri serve         # then open http://127.0.0.1:8765/
coli web --model ~/colibri-models/<model>   # Colibrì engine, only for the AI tasks
```

Ili koristi naredbeni redak, bez potrebe za modelom da to isprobaš (`--mock` je izvanmrežna zamjena):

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
| `start [--folder F] [--port N] [--no-open] [--no-serve]` | Vođeni početak: odaberi mapu, indeksiraj je, otvori web-stranicu. |
| `doctor` | Provjerava engine, OCR, PDF alate, disk i priključak te ispisuje točan popravak za svaki problem. |
| `add FOLDER`, `remove FOLDER`, `folders`, `index [FOLDER]`, `problems` | Registrira ili zaboravlja mapu (datoteke se nikad ne diraju), navodi mape, ponovno indeksira i navodi datoteke koje nije bilo moguće pročitati. |
| `watch [--interval S]` | Održava indeks ažurnim: ponovno skenira mape svakih S sekundi. |
| `search QUERY [--ext pdf,txt] [--min-kb N] [--max-kb N] [--path P] [--group G] [--mode bm25\|semantic\|hybrid] [--json]` | Pretražuje knjižnicu. Riječi, "fraze", prefiks*, AND/OR/NOT i filtri izravno u upitu: `ext:pdf` `path:contracts` `size:>1mb` `after:2025-01` `before:2025-06-30` `re:INV-\d+`. |
| `list [--group G] [--json]`, `group set/list/show/rm/from-search` | Navodi dokumente; grupe su imenovani skupovi dokumenata koje možeš pretraživati ili o njima postavljati pitanja. |
| `summarize`, `extract`, `synthesize` (same options as `task`, with `--fields`) | Prečaci za tri glavna zadatka: sažmi svaki dokument, izvuci polja ili spoji više njih u jedan odgovor. |
| `grab URL`, `bookmarklet` | Sprema web-stranicu u knjižnicu (HTML, MHTML ili PDF); bookmarklet to radi iz bilo kojeg preglednika. |
| `serve [--port N] [--url ENGINE]` | Pokreće web-stranicu na ovom računalu (http://127.0.0.1:PORT). |
| `completions bash\|zsh\|fish\|powershell`, `import-json FILE` | Ispisuje skriptu za dovršavanje tabulatorom za tvoju ljusku; ponovno uvozi oznake, zvjezdice, bilješke i grupe izvezene kao JSON. |
| `task NAME [request] --group G \| --tag T \| --query Q [--mock] [--verify] [--lang xx] [--save md\|html\|txt]` | 14 zadataka (compare, timeline, glossary, outline, actions, faq, flashcards, quiz, translate, explain, contradictions, summarize, extract, synthesize); `--verify` označava rečenice čiji `[S#]` tekst ne potkrepljuje |
| `chat [--group G] [--since DATE] [--until DATE] [--lang xx] [--fallback]` | pitanja u više krugova nad tvojom knjižnicom; odgovori su citirani ili kažu „nije pronađeno u tvojim dokumentima” |
| `tag add/rm/list/show`, `star [--off]`, `note` | tvoja vlastita organizacija, sačuvana kroz ponovna indeksiranja |
| `saved add/list/run/rm` | spremljena pretraživanja / pametne zbirke |
| `recent`, `related PATH` | što si nedavno otvarao/otvarala; slični dokumenti |
| `export [--saved NAME] --format md\|csv\|json\|zip` | podijeli grupu, oznaku ili spremljeno pretraživanje s citatima |
| `backup OUT [--index]`, `backup-check ZIP`, `restore ZIP` | sigurnosna kopija u jednoj datoteci s kontrolnim zbrojevima; provjeri je; vrati je |
| `verify [--repair]` | provjeri indeks; s `--repair` ga iznova izgradi iz svojih datoteka |
| `stats`, `timeline` | brojke o tvojoj knjižnici; dokumenti po mjesecima |
| `import PATH` | zabilješke `.html`, Obsidian mapa, `.bib`, Pocket/Raindrop `.csv`, Evernote `.enex` |
| `feeds add/list/rm/poll`, `feeds opml-import/opml-export` | RSS/Atom pretplate spremljene kao bilješke |
| `webwatch`, `history` | praćene web-stranice s prikazom razlika; povijest pregledavanja po izboru |
| `forget PATH… \| --list \| --undo PATH…` | Trajno uklanja datoteke iz knjižnice (isto kao „Izbriši odabrano” na web-stranici): same datoteke se nikad ne diraju, a ponovno indeksiranje ih ne vraća. `--list` ih prikazuje, `--undo` ih ponovno pušta unutra. |
| `providers [--json]` | Navodi chat usluge koje možeš povezati (Ollama, LM Studio, openset-llm, Locally Uncensored, Mistral, OpenAI, Gemini, Cohere, NVIDIA, Claude, Meta) i koje su spremne. Koristi jednu pomoću `--provider NAME[:MODEL]` uz `chat`, `task`, `summarize`…; one u oblaku trebaju i `--allow-cloud` te ključ jer im se šalju tvoji odlomci. |
| `versus "QUESTION" [--providers mock,colibri,ollama:llama3.2,mistral:MODEL…] [--group G] [--lang xx] [--allow-cloud] [--json]` | Postavlja isto pitanje većem broju modela nad istim odlomcima i uspoređuje ih: vrijeme, duljinu, citate i koliko citata izgleda nepotkrijepljeno, zatim svaki odgovor. |
| `digest NAME [--every MIN] [--out FILE.md] [--summarize] [--all] [--mail-to ADDR [--sendmail]]` | Ponovno pokreće spremljeno pretraživanje i javlja samo dokumente koji su novi od zadnjeg puta; ponavlja, dodaje u datoteku, sažima tvojom lokalnom AI ili sprema datoteku e-pošte u mapu izlazne pošte. |
| `entities [--kind email\|url\|money\|date\|phone] [--group G] [--json]` | Svaka e-adresa, poveznica, novčani iznos, datum i telefonski broj koje tvoji dokumenti spominju, uz dokumente u kojima se pojavljuju. |
| `compare A B [--json]` | Uspoređuje dva dokumenta rečenicu po rečenicu: koliko su slični i što je samo u jednom od njih (A i B su putanje ili njihovi završetci). |
| `conflicts [--group G] [--json]` | Parovi rečenica u različitim dokumentima koje se slažu osim u jednom broju ili datumu (500 prema 550): kandidati za provjeru, a ne presude. |
| `dupes [--group G] [--min 0.6] [--json]` | Pronalazi dokumente koji su kopije ili gotovo kopije jedni drugih (izvozi, nacrti, ista datoteka spremljena dvaput), uz mjeru sličnosti i koliki je dio manjeg sadržan u drugom. |
| `chronology [--group G] [--limit N] [--json]` | Svaka rečenica s datumom iz knjižnice u vremenskom redoslijedu, uz dokument iz kojeg dolazi (datumi kao 2025-03-12, 12.03.2025 ili 12/03/2025, prvo dan; ili s imenom mjeseca na bilo kojem od 8 jezika: 12 March 2025, 12 martie 2025). Mjesečni broj dokumenata je `timeline`. |
| `embed [--embed-model M] [--batch 32] [--limit N] [--reset] [--mock] [--json]` | Priprema pretraživanje po značenju: model ugradnje tvojeg lokalnog enginea pretvara svaki odlomak u vektor pohranjen u vlastitom indeksu knjižnice. Inkrementalno (samo novi ili izmijenjeni odlomci), nastavljivo (`--limit`), a ništa ne napušta tvoj stroj. Zatim `search --mode semantic` ili `--mode hybrid` (riječi i značenje spojeni) pronalazi tekstove koji koriste druge riječi od tvojeg pitanja. |
| `eval FILE [--modes bm25,semantic,hybrid] [--json]` | Mjeri koliko dobro pretraživanje pronalazi ono što očekuješ. FILE ima jedno pitanje po retku s očekivanim datotekama (`question<TAB>file1,file2`) ili je JSON (`[{"q": "...", "expect": ["lease.txt"]}]`). Ispisuje hit@1, hit@5, hit@10 i MRR za svaki način te pitanja koja nisu pronađena. |
| `topics [--json]` | Grupira dokumente prema tome o čemu govore (njihovim najkarakterističnijim riječima). |
| `dossier TERM [--json]` | Sve što knjižnica kaže o nekom imenu ili pojmu: odlomci po dokumentu te datumi i iznosi pronađeni u njima. |
| `changes --since DATE [--json]` | Dokumenti izmijenjeni od nekog datuma (YYYY, YYYY-MM ili YYYY-MM-DD), najnoviji prvo. |
| `factcheck FILE\|- [--json]` | Provjerava tvoj tekst prema knjižnici: svaka je rečenica označena kao potkrijepljena, djelomična, brojevi se razlikuju ili nije pronađena, uz najbolji dokaz. |
| `mcp [--url ENGINE] [--mock]` | MCP poslužitelj preko stdio da druge AI aplikacije mogu pretraživati, čitati, pitati, provjeravati činjenice i tražiti dosjee u tvojoj knjižnici (samo za čitanje). |
| `exam [--n 40] [--group G] [--modes bm25,semantic,hybrid] [--answers N] [--json]` | Vlastiti ispit knjižnice: pitanja sastavljena od rečenica iz tvojih dokumenata ocjenjuju svaki način pretraživanja, uz ocjenu od 1 do 10 i savjet. `--answers N` usto postavlja N pitanja chatu i javlja koliko su odgovori utemeljeni. |
| `gaps [--group G] [--json]` | Što nedostaje, bez AI-ja: dokumenti koji se spominju, ali ih nema, rupe u numeriranim nazivima datoteka, mjeseci bez ijednog dokumenta. |
| `ladder "QUESTION" [--small NAME:MODEL]… [--min 60] [--group G] [--lang xx] [--receipt FILE] [--json]` | Odgovori koji se penju samo onoliko koliko treba: najprije izvanmrežno bez modela, zatim modeli `--small`, zatim glavni; kaže koja je prečka odgovorila. |
| `night status`, `night run [--max N] [--minutes M] [--quick]`, `night show PATH`, `night ask "QUESTION"` | Noćna smjena: kartica za svaki novi dokument (sažetak, pitanja na koja odgovara, datumi, iznosi, kontakti); `night ask` odgovara iz kartica odmah, bez modela. |
| `receipt make "QUESTION" [--out FILE]`, `receipt check FILE [--root DIR] [--json]` | Potvrda sadrži pitanje, citirane odlomke i SHA-256 kontrolni zbroj svake izvorne datoteke; `receipt check` provjerava je bez AI-ja i bez knjižnice. Ona nije potpis. |
| `standing add NAME "QUESTION"`, `standing list`, `standing rm NAME`, `standing run [NAME] [--every MIN] [--json]` | Stalna pitanja: `run` ponovno odgovara na njih i javlja samo ono što se u odgovoru promijenilo. |
| `devil "STATEMENT" [--group G] [--json]` | Đavolji odvjetnik: što podupire tvrdnju, a što govori protiv nje (drugi broj, negacija), s neovisnim dokumentima na svakoj strani. Bez modela; nije presuda. |
| `xsearch "QUESTION" [--langs hu,de] [--tr "hu: …; de: …"] [--gloss] [--group G] [--json]` | Pitaj na jednom jeziku, nađi na svima: pitanje se pretražuje na svakom jeziku tvojih dokumenata, u prijevodu tvojeg mehanizma ili tvojem vlastitom (`--tr`); `--gloss` prevodi pronađene odlomke. |
| `locate PATH "PASSAGE" [--json]` | Gdje na stranici stoji odlomak: stranica i po jedan pravokutnik za svaki redak. Za slike je potreban tesseract, za PDF datoteke s tekstnim slojem poppler. |
| `hand correct WRONG RIGHT [--hand NAME]`, `hand assign PATH NAME`, `hand forget WRONG`, `hand list`, `hand reread PATH` | Profili rukopisa: ispravljena riječ koristi se za sljedeće stranice istog pisca; `reread` daje da se dokument ponovno pročita pri sljedećem `index`. |
| `trail PATH [--json]` | Nit dokumenta: kako je stigao i što se s njim otada događalo; izvedeni koraci označeni su kao pretpostavke. |
| `lend serve [--port 8766] [--bind 127.0.0.1]`, `lend token`, `lend pending`, `lend approve ID [--only 1,3]`, `lend deny ID` | Omogućuje drugom CartaColibriju na tvojoj mreži da pita tvoju knjižnicu; predaju se samo odlomci koje odobriš, nikada datoteka ni putanja mape. Običan HTTP: koristi ga na mreži kojoj vjeruješ. |
| `borrow URL "QUESTION" --token TOKEN [--wait 120] [--json]` | Postavlja pitanje drugoj knjižnici CartaColibri i čeka odlomke koje odobri njezin vlasnik. |

## Kako se sve slaže

Sloj 0 — tvoje mape (samo za čitanje) → RAG-fetch — indeks, pretraživanje, grupe → RAG-CARTA — AI zadaci putem enginea Colibrì.

## Često postavljana pitanja

**Što znači „lokalno”?**  
Sve radi na tvojem vlastitom računalu: stranica, indeks pretraživanja i AI model. Radi i s isključenim mrežnim kabelom. Jedine su iznimke web-grab, koji dohvaća web-stranice koje zatražiš, i neobavezna provjera nove verzije (`cartacolibri doctor --check-update`), koja se pokreće samo kad to zatražiš.

**Šalju li se moji podaci igdje?**  
Ne. Nema oblaka, računa, telemetrije ni analitike. Jedini promet koji napušta tvoj stroj jest ono što izričito zatražiš: primjerice web-stranice koje web-grab dohvaća ili, uz `cartacolibri doctor --check-update`, zahtjev prema api.github.com (koji vidi tvoju IP adresu) radi provjere nove verzije. Pojedinosti su u „Privatnost i sigurnost”.

**Colibrì nije pokrenut. Mogu li ga i dalje koristiti?**  
Da. Knjižnica i pretraživanje nikad ne trebaju model. Za sažimanje, izvlačenje i sintezu označi **Izvanmrežni način (bez modela)** (`--mock` u naredbenom retku): dobit ćeš običan odgovor sastavljen od tvojih datoteka, s citatima, ali bez pravog AI izričaja. Za prave odgovore pokreni engine Colibrì.

**Što je Colibrì i treba li mi?**  
[Colibrì](https://github.com/JustVugg/colibri) je zaseban lokalni engine koji pokreće jezični model. Treba ti samo za AI odgovore. Odaberi model čija je datoteka manja od tvojeg slobodnog RAM-a i počni s malim. Pogledaj Colibrìjevu vlastitu dokumentaciju.

**Koje datoteke može čitati?**  
Tekst i bilješke (txt, md, rst, log, csv, json, yaml, html, rtf), PDF, Word, OpenDocument, PowerPoint i Excel datoteke (docx, odt, pptx, xlsx), epub i, uz uključen OCR, slike i skenirane PDF-ove. Također e-poštu (eml, mbox), kalendare i kontakte (ics, vcf), zip, tar i tar.gz arhive, OpenDocument tablice i prezentacije (ods, odp) te stare doc, xls i ppt datoteke kad su instalirani antiword, catdoc ili LibreOffice.

**A skenovi i fotografije dokumenata?**  
Uključi OCR (`--ocr` ili `CARTACOLIBRI_OCR=1`). Treba mu `tesseract` instaliran na tvojem računalu, a za skenirane PDF-ove i `pdftoppm`. Stranica ti kaže kad tesseract nedostaje.

**Kako ažuriram?**  
Prijenosna inačica: preuzmi noviji zip i raspakiraj ga. Iz izvornog koda: `git pull`, zatim `cargo build --release`. Tvoji podaci u `~/.cartacolibri` ostaju gdje jesu, a indeks se osvježava sam, samo za ono što se promijenilo.

**Kako uklanjam sve?**  
Izbriši mapu programa, zatim izbriši mapu stanja `~/.cartacolibri` (ili kamo god pokazuje `CARTACOLIBRI_HOME`). To je sve: tvoji vlastiti dokumenti nikad nisu dirani.

**Ima li nečeg posebnog na Windowsima ili macOS-u?**  
Prijenosni zip postoji za oba, ali Linux je najbolje testiran sustav. Preglednik web-grab prevodi se u CI-ju za Windows i macOS i ondje nikad nije ručno pokrenut. Windowsima za njega treba WebView2 runtime. Ako te sustav zatraži da potvrdiš otvaranje preuzetog programa, potvrdi samo ako si ga dobio/dobila sa stranice projekta.

**Je li stabilan?**  
0.2.0 je prvo stabilno izdanje: jezgra radi i testirana je, a automatske provjere na GitHub prolaze na sustavima Linux, Windows i macOS. Preglednik web-grab još nikada nije ručno pokrenut na sustavu Windows ili macOS. Očekuj poneke nedostatke i javi nam za njih.

**Može li pretraživati po značenju, a ne samo po riječima?**  
Da, po želji. Jednom pokreni `cartacolibri embed`: model ugradnje tvojeg lokalnog enginea pretvara svaki odlomak u brojeve, pohranjene u tvojoj vlastitoj datoteci indeksa (kasnije se ponavljaju samo novi ili izmijenjeni odlomci). Zatim `search --mode hybrid` (ili `semantic`) pronalazi tekst čak i kad koristi druge riječi od tvojeg pitanja. Treba model ugradnje u engineu (za Ollama: `ollama pull nomic-embed-text`). Bez njega pretraživanje po riječima radi točno kao prije. `cartacolibri eval` mjeri koliko dobro svaki način pronalazi ono što očekuješ.

**Što ne može?**  
Nema agenata koji djeluju sami, web pretraživanja, korisničkih računa, mobilne aplikacije ni sinkronizacije između računala. Pretraživanje riječi je točno, ali alati za uvide (sukobi, duplikati, kronologija, imena i brojevi) koriste pravila za riječi i brojeve, a ne razumijevanje: upućuju na stvari koje treba provjeriti, nisu presude. Odgovori su dobri onoliko koliko je dobar model koji pokrećeš lokalno. 8 prijevoda nisu provjerili izvorni govornici, a projekt je mlad. Pošta u formatu .msg i .pst ne čita se (izvezi je u .eml ili .mbox), a audio i video se ne transkribiraju.

**Kako oznake, zvjezdice i bilješke preživljavaju ponovno indeksiranje?**  
Nisu pohranjene u indeksu pretraživanja. Žive u maloj vlastitoj datoteci, `organize.json`, u tvojoj mapi `<home>`, vezane uz putanju svakog dokumenta. Stoga ih **Ažuriraj indeks**, potpuno ponovno indeksiranje, pa čak i **Provjeri/Popravi** (koje iznova gradi indeks) ne diraju. Ako preimenuješ ili premjestiš datoteku, ona se računa kao novi dokument, pa oznake ostaju uz staru putanju.

**Kako izrađujem sigurnosnu kopiju i vraćam je?**  
Otvori **Statistiku** i pritisni **Preuzmi sigurnosnu kopiju** (označi okvir da uključiš indeks) ili pokreni `cartacolibri backup my.zip`. To je jedan zip s kontrolnim zbrojevima, koji sadrži tvoje oznake, bilješke, grupe, spremljena pretraživanja i uvezene bilješke, nikad tvoje izvorne dokumente. `cartacolibri backup-check my.zip` ga testira, a `cartacolibri restore my.zip` vraća sve na mjesto. Čuvaj zip negdje drugdje, a ne na ovom računalu.

**Kako uvozim zabilješke, Obsidian ili Zotero?**  
Klikni **Unesi sadržaj** u Knjižnici ili pokreni `cartacolibri import PATH`. Razumije izvoz zabilješki preglednika (`.html`), mapu Obsidian trezora, Zotero/BibTeX datoteku `.bib`, Pocket ili Raindrop `.csv` datoteke i Evernote `.enex` izvoze. Svaka stavka postaje mala bilješka u tvojoj knjižnici koju možeš pretraživati, označavati i citirati. Tvoji se izvornici samo čitaju.

**Kako rade kanali?**  
U **Unesi sadržaj → Novosni kanali** zalijepi RSS ili Atom adresu i pritisni **Pretplati se**. Kad pritisneš **Provjeri sada** (ili pokreneš `cartacolibri feeds poll`), nove stavke spremaju se kao bilješke i indeksiraju, pa ih možeš pretraživati i pitati o njima. Ništa samo od sebe ne radi u pozadini. Pretplate možeš uvoziti i izvoziti kao OPML.

**Što radi „provjeri citate”?**  
Nakon što AI odgovori, CartaColibri ponovno čita svaku rečenicu. Ako rečenica nema citat `[S#]` ili navedeni izvor zapravo ne sadrži ono što rečenica kaže, označava se s `[unsupported]`. To je brza sigurnosna mreža, a ne jamstvo: za sve važno ipak otvori izvor.

**Zašto je web-stranica odbijena?**  
web-grab dohvaća samo javne stranice. Adrese na tvojem vlastitom stroju ili privatnoj mreži (`localhost`, `192.168.x.x`, `10.x.x.x` i slično) odbijaju se, pa ga web-stranica nikad ne može prevariti da čita tvoje unutarnje usluge. Ako to doista želiš, na primjer za vlastiti intranet, pokreni CartaColibri s `CARTACOLIBRI_GRAB_LOCAL=1`.

## Kad nešto pođe po zlu

Prvo probaj `cartacolibri doctor`: provjerava tvoju postavu i kaže ti što popraviti.

| Simptom | Vjerojatan uzrok | Što učiniti |
|---|---|---|
| `cartacolibri: command not found` | Mape programa nema u tvojem PATH-u. | Pokreni ga punom putanjom, na primjer `./target/release/cartacolibri`, ili koristi pokretač iz prijenosnog zipa. |
| Stranica se ne otvara na `http://127.0.0.1:8765/` | Lokalna stranica nije pokrenuta ili je priključak zauzet. | Pokreni `cartacolibri start`. Ako je priključak zauzet, pokreni `cartacolibri serve --port 8766` i otvori tu adresu. |
| Ne znaš što nije u redu | Nešto u postavi nedostaje. | Pokreni `cartacolibri doctor`: provjerava postavu i kaže ti što popraviti. |
| AI zadaci kažu da ne mogu doći do Colibrìja | Engine Colibrì nije pokrenut ili sluša na drugoj adresi (zadano `http://127.0.0.1:8000`). | Pokreni ga (`coli web --model ~/colibri-models/<model>`) ili zadaj njegovu adresu pomoću `--url`. U međuvremenu označi **Izvanmrežni način (bez modela)**. |
| Nove se datoteke ne pojavljuju u pretraživanju | Indeks ih još nije vidio. | Klikni **Ažuriraj indeks** ili pokreni `cartacolibri index`. `cartacolibri watch` ga automatski održava ažurnim. |
| Neke su datoteke navedene pod „Preskočene datoteke” | Oštećene su, zaštićene, nepodržane ili su skenovi. | Pokreni `cartacolibri problems` da vidiš zašto. Za skenove uključi OCR. |
| Skenovi i slike ne daju tekst | OCR je isključen ili `tesseract` nije instaliran. | Instaliraj `tesseract` (i `pdftoppm` za PDF-ove) i dodaj `--ocr` ili postavi `CARTACOLIBRI_OCR=1`. |
| Odgovor kaže NOT FOUND | Odabrane datoteke to ne sadrže. To je namjerno: nikad ne nagađa. | Provjeri je li odabrana prava grupa, preoblikuj pitanje ili dodaj grupi datoteke koje nedostaju. |
| Preglednik web-grab se ne otvara | Nedostaje sistemska komponenta. | Linux: instaliraj `libwebkit2gtk-4.1`. Windows: instaliraj WebView2 runtime. U međuvremenu `cartacolibri grab URL` radi i bez toga. |
| Tvoja vlastita skripta dobiva `403 missing X-Colibri-UI header` | Ovo je sigurnosna provjera, a ne greška. | Šalji zaglavlje `X-Colibri-UI: 1` sa svakim pozivom na `/carta/*`. |
| Indeks izgleda pokvareno: čudni rezultati, datoteke koje nedostaju, pogreška o bazi podataka | Datoteka indeksa je oštećena (na primjer zbog rušenja ili punog diska) ili se razišla s tvojim mapama. | Otvori **Statistiku**, pritisni **Provjeri indeks**, zatim **Popravi indeks** ili pokreni `cartacolibri verify --repair`. Indeks se iznova gradi iz tvojih datoteka; tvoje oznake, bilješke i grupe ostaju. |
| Datoteka je preskočena jer je bila „prespora” | Čitanje je trajalo dulje od vremenskog ograničenja (zadano 120 sekundi), obično zbog golemog ili oštećenog PDF-a ili vrlo velikog skena. | Podigni ograničenje, na primjer `CARTACOLIBRI_EXTRACT_TIMEOUT=600`, zatim **Ažuriraj indeks**. Ili podijeli / ponovno izvezi datoteku. Razlog se prikazuje pod „Preskočene datoteke”. |
| „AI engine not running … (404)” | Adresa pokazuje na nešto što nije engine ili nijedan model nije učitan. | Otvori ⚙, pritisni „Pronađi engine” i odaberi adresu koju navodi; rade i `…:8000` i `…:8000/v1`. Provjeri je li model učitan u Colibri Companionu. |

## Rječnik jednostavnim riječima

- **Indeks** — Katalog riječi unutar tvojih datoteka, čuvan da pretraživanje traje tren oka umjesto da se sve iznova čita.
- **RAG** — „Retrieval-augmented generation”: prvo pronađi relevantne odlomke u svojim datotekama, zatim neka AI odgovara koristeći samo njih.
- **Citat [S1]** — Oznaka poput [S1] ili [S2] u odgovoru. Upućuje na izvornu datoteku iz koje rečenica potječe, da je možeš provjeriti.
- **Grupa** — Imenovan popis datoteka (projekt, tema) koji možeš iznova pretraživati ili o njemu postavljati pitanja.
- **Pristupnik** — Mala web-adresa (zadano `http://127.0.0.1:8000`) preko koje CartaColibri razgovara s enginem Colibrì.
- **Snimka** — Spremljena HTML kopija web-stranice, napravljena svaki put kad je spremiš s web-grabom, da zadržiš što je pisalo tog dana.
- **Praćenje** — Dvije stvari: `cartacolibri watch` održava tvoj indeks ažurnim, a `cartacolibri webwatch` ponovno dohvaća stranice koje pratiš i pokazuje što se promijenilo.

## Privatnost i sigurnost

- **Gdje se što čuva.** Sve što CartaColibri zapisuje nalazi se u jednoj mapi, `<home>`: zadano `~/.cartacolibri` ili mapa iz `CARTACOLIBRI_HOME`. Unutra su: `index.sqlite` (indeks pretraživanja), `groups.json`, `library/uploads/` (datoteke koje učitaš), `outputs/` (rezultati koje si odlučio/odlučila spremiti), `snapshots/` i `web.json` (spremljene web-stranice), `highlights.json`, `watch.json`, `settings.json` i `clip.token` (tajna za bookmarklet: ne dijeli je).
- **Tvoji su izvornici samo za čitanje.** CartaColibri čita tvoje dokumente i nikad ih ne mijenja, ne premješta niti briše.
- **Stranica je samo lokalna.** Poslužitelj sluša samo na `127.0.0.1`, pa mu druga računala na tvojoj mreži ne mogu pristupiti. Također odbija zahtjeve čija adresa ili izvor nisu lokalni.
- **Zaglavlje `X-Colibri-UI`.** Svaki poziv koji stranica upućuje vlastitom poslužitelju nosi ovo zaglavlje. Web-stranica koju posjetiš u drugoj kartici ne može ga dodati, pa ne može natjerati tvoj preglednik da iza tvojih leđa zaviruje u lokalnu aplikaciju.
- **Ništa ne napušta `127.0.0.1` osim onoga što zatražiš.** Bez telemetrije, bez analitike, bez oblaka. web-grab dohvaća samo adrese koje mu zadaš (i stranice koje si odabrao/odabrala pratiti), a `cartacolibri doctor --check-update` traži od api.github.com popis izdanja samo kad ga pokreneš. Ni prezentacijsko web-mjesto ne učitava ništa s drugih poslužitelja.
- **Povijest je prema zadanim postavkama isključena.** Povijest preglednika web-grab postoji samo ako je uključiš (`cartacolibri history on`), ostaje na tvojem disku, a `cartacolibri history clear` je briše.

## Iskren status

CartaColibri je u verziji **0.2** (prvo stabilno izdanje): radi, ali očekuj poneke nedostatke i čuvaj sigurnosne kopije svega važnog. Linux je najbolje testirana platforma: preglednik web-grab tamo se samostalno testira u CI. Na sustavima **Windows i macOS** preglednik se u CI kompilira, ali **nikada nije ručno pokrenut**. Automatske provjere na GitHub (CI) prolaze na sustavima Linux, Windows i macOS. Tvoji su dokumenti u svakom slučaju sigurni jer se samo čitaju. Prijenosna preuzimanja za Linux, Windows i macOS nalaze se na stranici **Releases** na GitHub.

## Sigurnost

Jesi li pronašao/pronašla ranjivost? Prijavi je privatno, kako je opisano u [SECURITY.md](../../SECURITY.md); molimo te da prvo ne otvaraš javni issue. Kako se poslužitelj brani (samo loopback, zaglavlje `X-Colibri-UI`, bez privatnih adresa u web-grabu, izvornici samo za čitanje) zapisano je u [docs/threat-model.md](../threat-model.md).

## Licenca i zasluge

CartaColibri je objavljen pod **licencom Apache-2.0**. Riječ je o clean-room implementaciji u Rustu: s enginem [Colibrì](https://github.com/JustVugg/colibri) (JustVugg, Apache-2.0) razgovara samo preko njegova javnog HTTP pristupnika i ne sadrži nijedan njegov kod. Sloj indeksa i pretraživanja prati ponašanje opisano u javnom priručniku DocFetchera; nikakav kod DocFetchera nije korišten. Preglednik web-grab izgrađen je na vlastitom webviewu operacijskog sustava i ne sadrži kod Falkona.

**Alexandru-Ionuț Chiuță** · **Alexandru Dumbrava** (koautor)

## Više

[Cjelovita dokumentacija](../cartacolibri.md) · [Engine Colibrì](https://github.com/JustVugg/colibri) · [Doprinos](../../CONTRIBUTING.md) · [📄 Ilustrirani PDF vodič](CartaColibri-Tutorial.hr.pdf)

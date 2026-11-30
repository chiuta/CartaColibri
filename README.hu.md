<p align="center"><img src="assets/cartacolibri-logo.png" width="320" alt="CartaColibri — Helyi MI-könyvtár"></p>

<p align="center"><b>A dokumentumaid kereshetően és magyarázattal — 100 % helyben.</b></p>

<p align="center">[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · <b>Magyar</b> · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)</p>

A CartaColibri a Colibrì motorra épülő helyi MI-könyvtár. Indexeli az általad kiválasztott mappákat, egy pillanat alatt kereshetsz bennük, majd egy helyi nyelvi modellel összefoglaltathatsz, adatokat nyerethetsz ki belőlük, vagy fájlcsoportokat szintetizáltathatsz — mindig megjelölve a forrásfájlt. Semmi sem hagyja el a számítógépedet, az eredeti fájljaidat pedig soha nem módosítja.

## Az első 5 perced

Nem kell hozzá tapasztalat. Három lépés, és már kerestél és összefoglaltál a saját fájljaidban.

1. **Indítsd el.** Csomagold ki a hordozható zip-fájlt, és futtasd az indítót, vagy írd be a terminálba: `cartacolibri start`. A böngésződ megmutatja a helyi oldalt: `http://127.0.0.1:8765/`.
2. **Adj hozzá egy mappát.** Az oldalon nyisd meg a **Könyvtár** részt, írj be egy mappaútvonalat, például `~/Documents`, és kattints a **Mappa hozzáadása** gombra. Egy nagy mappa első indexelése eltarthat néhány percig. A fájljaidat csak olvassa, soha nem változtatja meg.
3. **Keress, aztán kérdezz.** Nyisd meg a **RAG-fetch** részt, keress egy szót, jelölj ki néhány fájlt, és hozz létre belőlük csoportot. Ezután nyisd meg a **RAG-CARTA** részt, válaszd az **Összefoglalás** feladatot, és kattints a **Futtatás** gombra. Még nincs telepítve MI-modell? Jelöld be az **Offline mód (modell nélkül)** négyzetet, és próbáld ki így.

A terminált kedveled? Ugyanez a három lépés:

```bash
cartacolibri start                 # step 1 - leave this window open (use a second one for the rest)
cartacolibri add ~/Documents       # step 2
cartacolibri group set Demo ~/Documents
cartacolibri summarize "main points" --group Demo --mock   # step 3 - --mock = no AI model needed
```

## Mit tud

- **Könyvtár** — minden helyi dokumentum a helyével együtt; mappák hozzáadása és eltávolítása, fájlok feltöltése, megtekintésük, igény szerint az OCR-szöveg mentése.
- **RAG-fetch** — DocFetcher-stílusú, inkrementális teljes szöveges index (szavak, „kifejezések”, előtag*, AND/OR/NOT, szűrők típus, méret és hely szerint) és újrahasználható fájl**csoportok**.
- **RAG-CARTA** — három helyi feladat egy csoporton: **összefoglalás**, **kinyerés** (táblázat vagy JSON, találgatás helyett „NOT FOUND”), **szintézis** (témák, közös pontok, ellentmondások). Minden válasz hivatkozik a [S1], [S2]… jelölésekkel, és felsorolja a forrásait.
- **Alapból privát** — nincs felhő, nincs telemetria; az eredeti fájlokat csak olvassa. 27 nyelv: EN, RO, FR, IT, ES, PT, DE, HU, UK, TR, CRH, RU, SR, SK, BG, HR, EL, YI, CS, PL, HY, RUE, SQ, MK, RMY, EO, LA.
- **web-grab** — egy apró, Rustban írt (clean-room) böngésző füles felülettel, amely ismeri a könyvtáradat: jelvény jelzi, ha az oldal már el van mentve (és ha megváltozott), böngészés közben kapcsolódó dokumentumokat mutat, egy kattintással menthetsz, kérdezhetsz a helyi Colibrìtól egy oldalról — vagy az összes megnyitott fülről, hivatkozásokkal. Egy parancs és egy bookmarklet a többi böngészőt fedi le. Továbbá: az oldallal együtt tárolt 🖍 kiemelések, 👁 figyelt oldalak a változások összevetésével (`cartacolibri webwatch`), minden mentésről HTML-pillanatkép, opcionális kereshető előzmények (`cartacolibri history on`), 🗂📝📊 összefoglalás vagy kinyerés több fülön át, és a címsorba írt `?kérdés` a teljes könyvtárad megkérdezésére.

## Haladó funkciók

- **Keresés** — élő folyamatjelző az indexelés alatt; „Erre gondoltál…?” elgépeléseknél, javaslat-chipekkel, ha nincs találat; a kettőzött fájlok listázva, és minden kihagyott fájlhoz közérthető ok. Szűrőket közvetlenül a mezőbe írhatsz (`ext:pdf`, `path:`, `size:>1mb`, `after:`/`before:` dátumok, `re:` reguláris kifejezések), a **Szmart keresés** bejelölésével rokon szavakat is hozzáadhatsz, és láthatod, hány találat jut az egyes fájltípusokra.
- **Rendszerezés** — címkék, csillag és privát jegyzet minden dokumentumhoz; ezek túlélik az újraindexelést. Megnézheted a kapcsolódó dokumentumokat, a nemrég és a leggyakrabban megnyitottakat, a keresésekből pedig okos gyűjteményeket menthetsz.
- **14 feladat** — összehasonlítás, idővonal, szójegyzék, vázlat, teendők, GYIK, tanulókártyák, kvíz, fordítás, magyarázat, ellentmondások, valamint összefoglalás, kinyerés és szintézis. Jelöld be a **hivatkozások ellenőrzése** négyzetet, hogy megjelölje azokat a mondatokat, amelyeket a források nem támasztanak alá, és válaszd ki a válasz nyelvét.
- **Csevegés** — tegyél fel követő kérdéseket a teljes könyvtáradra vagy egyetlen csoportra vonatkozóan. A válaszok megjelölik a forrásaikat, vagy őszintén azt mondják: „nem található a dokumentumaidban”, ahelyett hogy találgatnának. Minden válasz mutat egy **Megalapozottsági** pontszámot, és megjelöli azokat a mondatokat vagy számokat, amelyeket a források nem támasztanak alá. Jelöld be a „Minden kérdés önállóan” négyzetet, ha nem akarsz memóriát, vagy korlátozd a dokumentumokat egy időtartományra.
- **Megosztás és mentés** — csoport, címke vagy keresés exportálása Markdown, CSV, JSON vagy zip formátumban, hivatkozásokkal; Statisztika nézet diagramokkal és idővonallal; egyfájlos Biztonsági mentés ellenőrző összegekkel; Ellenőrzés/Javítás az indexhez.
- **Behozatal** — böngészőkönyvjelzők, Obsidian-mappa, Zotero/BibTeX, Pocket/Raindrop CSV vagy Evernote-exportok importálása, valamint RSS/Atom hírcsatornák követése (OPML be- és kivitel): kereshető jegyzetekké válnak. Az e-mailek, naptárak, feliratok és notebookok is indexelve vannak.
- **Betekintés** — „Ütközések” (ugyanaz a mondat, eltérő szám vagy dátum), „Témaháló” (buborékok), „Újdonságok” egy dátum óta, 2 dokumentum „Összehasonlítása”, „Nevek és számok” (e-mailek, hivatkozások, összegek, dátumok, telefonszámok), „Dosszié” egy névről, és „Saját szövegem tényellenőrzése” a könyvtáradhoz képest.
- **Automatizálás és kapcsolódás** — a `digest` újra lefuttat egy mentett keresést, és csak az újdonságokat jelenti (ismétlés, hozzáfűzés fájlhoz, összefoglalás, vagy e-mail-fájl mentése); az `mcp` lehetővé teszi más MI-alkalmazásoknak, hogy a könyvtáradban keressenek, olvassanak, kérdezzenek, tényeket ellenőrizzenek és dossziékat kérjenek le, csak olvasási joggal.
- **Másolatok és dátumok** — „Duplikátumok” (másolatok vagy közel-másolatok, a hasonlóság mértékével) és „Kronológia” (minden dátumozott mondat időrendben).

## Újdonságok a 0.2.0-alpha.13 verzióban

- **Kézírás: ferde, fejjel lefelé fordított és vonalas oldalak jobb olvasása** — A ferdén fényképezett oldalt először kiegyenesíti, a füzet vonalait eltávolítja, az asztalt és az üres margókat levágja, így az írás kitölti a képet. Ha az első sáv nem hasonlít nyelvre, az oldalt negyed, fél és háromnegyed fordulattal elforgatva is kipróbálja, és a legjobb állást tartja meg: az oldalra fordítva készült fotó vagy a fejjel lefelé betáplált lapolvasás többé nem jön vissza értelmetlen szövegként. A magas oldalakat a szövegsorok között vágja, soha nem egy soron át, és az egyes sávok leolvasatait külön hasonlítja össze, így a hosszú oldal soronként ellenőrzött. A `handwriting-words.txt` fájlban szereplő neveket visszaállítja a te írásmódodra, ha a leolvasás ékezetek nélkül vagy egy betűvel eltérően írta őket, a román ș és ț mindig vesszővel jön ki (soha nem cedillával), a modell fecsegését, a végtelen ismétlést és a láthatatlan karaktereket eltávolítja, a prompt pedig már ismeri a nyelv írását és régi helyesírását (német esetén Kurrent, román esetén régebbi írásmód). A legaprólékosabb olvasáshoz állítsd be: `COLI_HANDWRITING_QUALITY=max`: harmadik, nagy kontrasztú leolvasás, mind a három másként kérdezve (betűről betűre, számok és dátumok először), majd szavazás.

## Újdonságok a 0.2.0-alpha.3 – alpha.12 verziókban

- **Szűrők közvetlenül a keresőmezőben** — Írd a szavaid mellé: `ext:pdf`, `path:contracts`, `size:>1mb`, `after:2025-01`, `before:2025-06-30` vagy `re:INV-\d+` (reguláris kifejezés), és az eredmények szűkülnek. A weboldalon, a parancssorban és az API-n keresztül is működnek.
- **Szmart keresés** — Jelöld be a „Szmart keresés” négyzetet, és a helyi MI hozzáad néhány szinonimát és rokon szót (egyszerű OR-ként, így a pontos találatok továbbra is előrébb rangsorolódnak). A plusz szavakat a mező alatt láthatod. Ha nem fut motor, egyszerűen a megszokott keresést kapod.
- **Egykérdéses csevegés** — Jelöld be a „Minden kérdés önállóan” négyzetet, és a csevegés elfelejti a korábbi kérdéseket: minden válasz csak a dokumentumaidból származik, a forrásaival együtt.
- **MCP-kiszolgáló más MI-alkalmazásoknak** — a `cartacolibri mcp` lehetővé teszi más MI-alkalmazásoknak, hogy a Model Context Protocolon keresztül keressenek a könyvtáradban, dokumentumot olvassanak, és kérdezzenek róla. Csak olvasható, a számítógépeden fut, és csak a keresés által visszaadott dokumentumokat éri el.
- **Összefoglaló az újdonságokról** — a `cartacolibri digest NÉV` újra lefuttat egy mentett keresést, és csak a legutóbbi óta megjelent dokumentumokat jelenti. Add hozzá: `--every 60` óránkénti ismétléshez, `--out report.md` fájlhoz fűzéshez, `--summarize` rövid összefoglalóhoz a helyi MI-től.
- **Tudd, mennyire bízhatsz egy válaszban** — Minden csevegésválasz mostantól mutat egy „Megalapozottsági” pontszámot: az egyes mondatok mekkora része található meg valóban az általuk hivatkozott forrásokban, az újra ellenőrizendő mondatokkal és azokkal a számokkal együtt, amelyek egyetlen forrásban sem szerepelnek.
- **Két dokumentum összehasonlítása, minden név és szám megjelenítése** — Jelölj ki két dokumentumot, és nyomd meg a „2 összehasonlítása” gombot, hogy mondatról mondatra lásd, miben tér el két változat. A „Nevek és számok” felsorol minden e-mailt, hivatkozást, pénzösszeget, dátumot és telefonszámot a könyvtáradban, és hogy hol szerepel. A parancssorban: `compare` és `entities`.
- **Ellentmondások felderítése, a témák térképe, a változások követése** — Az „Ütközések” olyan mondatokat sorol fel különböző dokumentumokból, amelyek egy számtól vagy dátumtól eltekintve megegyeznek (500 vs 550). A „Témaháló” a dokumentumaidat tárgyuk szerint csoportosítja. Az „Újdonságok” egy dátum óta történt változásokat listáz. A parancssorban: `conflicts`, `topics`, `changes --since`.
- **Ellenőrizd a saját szövegedet a könyvtárad alapján** — Illessz be egy vázlatot a „Saját szövegem tényellenőrzése” részbe, és minden mondatot megjelöl: alátámasztott, részben alátámasztott, a számok eltérnek, vagy nem található, a dokumentumaidból vett legjobb bizonyítékkal. A „Dosszié” összegyűjt mindent, amit a könyvtárad egy névről vagy kifejezésről tud, a dátumaival és összegeivel együtt. A többi MI-alkalmazás mindkettőt az MCP-kiszolgálón keresztül éri el.
- **Kérdezz egy időtartományról, és kapj összefoglalót e-mail-fájlban** — A csevegésben válaszd a „Dokumentumok innentől … idáig” lehetőséget, és a válasz csak az adott időszakban módosított dokumentumokból származik (CLI: `chat --since --until`). A témaháló mostantól kattintható buborékokból álló kép. A `digest --mail-to you@example.org` minden jelentést e-mail-fájlként is elment a kimenő mappába; a `--sendmail` kapcsolóval átadhatod a számítógéped saját levelezőprogramjának. Más nem hagyja el a számítógépedet.
- **Kapcsold be az ismert csevegőszolgáltatásokat, és hasonlítsd össze őket** — a `cartacolibri providers` felsorolja az Ollamát, LM Studiót, Mistralt, OpenAI-t, Geminit, Coherét, NVIDIA-t, Claude-ot és Metát; a `--provider NÉV:MODELL` egyet használ a csevegéshez és a feladatokhoz, a `versus` pedig többet is megkérdez ugyanarról ugyanazon szövegrészletek alapján. A felhőszolgáltatásokhoz `--allow-cloud` és kulcs kell, mert a szövegrészleteid hozzájuk kerülnek.
- **Csevegési előzmények és egy gomb a web-grab böngészőhöz** — A csevegés alatt mostantól ott a korábbi beszélgetéseid listája: kereshetsz bennük, megnyithatsz egyet, hogy elolvasd és ott folytasd, ahol abbahagytad, törölhetsz egyet vagy mindet. Csak a böngésződben maradnak meg. A „Behozatal” részben egy új gomb megnyitja a web-grab böngészőt ugyanazon a könyvtáron. Az egész előzményt egyetlen fájlként is elmentheted és visszaimportálhatod; ez ugyanaz a nyílt formátum, amelyet a Colibri Companion használ ([docs/CHAT-HISTORY.md](../CHAT-HISTORY.md)).
- **OCR a LegatorOCR-rel, „Kijelöltek törlése”, olvasható kihagyási okok** — A szkenneléseket és fényképeket mostantól a LegatorOCR-en keresztül is olvashatod, ugyanazzal a programmal, amelyet a Colibri Companion használ (a tesseract továbbra is működik). Egy új „Kijelöltek törlése” gomb, a `cartacolibri forget` és a kihagyott fájlok melletti ✕ véglegesen kiveszi őket a könyvtárból, a fájlok érintése nélkül. A fájl kihagyásának okai most a te nyelveden jelennek meg, és a 80 MB-os méretkorlát a CARTACOLIBRI_MAX_FILE_MB beállítással emelhető.
- **Másolatok keresése, és a könyvtárad olvasása idővonalként** — A „Duplikátumok” felsorolja azokat a dokumentumokat, amelyek egymás másolatai vagy közel-másolatai, a hasonlóság mértékével. A „Kronológia” a könyvtárad minden dátumozott mondatát időrendbe teszi, a forrásdokumentummal együtt. A parancssorban: `dupes`, `chronology`.
- **Keresés jelentés szerint, a keresés mérése, több formátum** — az `embed` előkészíti a jelentés szerinti keresést a helyi motorod beágyazási (embedding) modelljével; a `search --mode hybrid` ezután a kérdésedtől eltérő szavakat használó szövegeket is megtalálja, az `eval` pedig méri, mennyire találja meg az egyes módok, amit vársz. Új formátumok: tar és tar.gz, OpenDocument táblázatok és diák, makróképes Office-fájlok, valamint a régi doc, xls és ppt az antiword, catdoc vagy LibreOffice segítségével. Az egész könyvtárat érintő eszközök (nevek és számok, másolatok, ütközések, témák) percekről egy másodperc alá gyorsultak 20 000 dokumentumon, és a szűrők már az egész könyvtárat látják.
- **Őszinte gombok, és nincs több 10 perces megszakítás** — A „Nyisd meg a web-grab böngészőt” most ellenőrzi, hogy a böngésző tényleg megnyílt-e, és ha nem, megmutatja az okot, amelyet kapott. Egy új „LegatorOCR megnyitása” gomb az OCR-beállítások mellett megnyitja a LegatorOCR ablakát. Egy hosszú feladatot vagy csevegést (egy nagy modell egy nagy csoporton sok percig is eltarthat) az oldal már nem szakít meg 10 perc után „The operation was aborted” üzenettel: csak a motor saját korlátja számít, és egy időzítő mutatja, mióta fut.
- **A LegatorOCR megtalálja az útját, és egészben olvassa a széles szkenneléseket** — A CartaColibri mostantól a LegatorOCR-t maga mellett, egy `App` mappában és a kicsomagolt letöltések mappáiban keresi, és újraindítás nélkül észreveszi a később hozzáadott példányt. A széles JPG-szkenneléseket már nem vágja ketté, így nem vesznek el sorok, a beszkennelt PDF-eket pedig OCR-rel olvassa akkor is, ha a poppler telepítve van. A „LegatorOCR megnyitása” egy `from-legatorocr` mappát is létrehoz, amely a könyvtárad része: ments oda PDF-et vagy szöveget, és a következő indexeléskor bekerül a könyvtárba.
- **Mentés a LegatorOCR-ből közvetlenül a könyvtárba** — Ha a LegatorOCR-t a CartaColibri nyitja meg, a Fájl menüje mostantól felkínálja a „PDF mentése a CartaColibri könyvtárába” parancsot. A PDF fájlpárbeszédablak nélkül a könyvtárad `from-legatorocr` mappájába kerül (egy már létező névhez -2, -3, … járul, hogy semmi se íródjon felül), és a többivel együtt indexelődik. Ehhez olyan LegatorOCR-build kell, amely tartalmazza az új menüpontot; a régebbiek továbbra is működnek, csak kézzel kell abba a mappába menteni.
- **A könyvtár és az eredmények rendezése bármelyik oszlop szerint** — Kattints egy oszlopfejlécre a könyvtárlistában vagy a keresési eredményekben a rendezéshez: név A–Z, típus, méret (a legnagyobb elöl) vagy hely. A második kattintás megfordítja a sorrendet, a harmadik visszaállítja az eredetit (az eredményeknél: relevancia szerint). A fejlécben lévő nyíl mutatja az irányt, a fejlécek billentyűzettel is működnek (Tab, majd Enter vagy Szóköz), a képernyőolvasók pedig bemondják a sorrendet.
- **Amit a LegatorOCR ment, magától bekerül a könyvtárba, és a dokumentumokat át is nevezheted** — A LegatorOCR által a könyvtár `from-legatorocr` mappájába mentett fájlokat mostantól automatikusan felveszi: a fájl elkészülte után pár másodpercen belül indexelődik és megjelenik a listában, egy üzenet pedig megmondja, hány érkezett. Nem kell megnyomnod az „Index frissítése” gombot. Egy új Átnevezés gomb a Kijelöltek törlése mellett magát a fájlt nevezi át a saját mappájában (a kiterjesztés megmarad, a már foglalt nevet visszautasítja), a könyvtárbejegyzés és az azt tartalmazó csoportok követik, így semmi sem indexelődik újra.
- **Kézzel írt levelek olvasása, és csak az események megtartása** — Kapcsold be a „Kézírás olvasása” lehetőséget (az oldalsó panelen, vagy `--handwriting`, vagy `CARTACOLIBRI_HANDWRITING=1`), és a kézzel írt levelek fényképei vagy szkennelései a saját MI-motorodhoz kerülnek, amely megnézi a képet és leírja a szöveget; ez a szöveg indexelődik és kereshető, mint bármely dokumentum. Ha a modell nem lát képeket, a hagyományos OCR-t használja. Egy új feladat, a Levelek: csak események (`cartacolibri task letters`), olyan összefoglalót ír, amely csak azt tartja meg, ami történt — ki, mi, mikor, hol —, a megszólításokat, érzéseket és véleményeket elhagyja; a modell számára olvashatatlan szó [illegible] marad, és soha nem találgatja. A modell a motorod által listázott első, vagy a `COLI_VISION_MODEL`. A lehető legjobb olvasás érdekében a képet először kiegyenesíti, és az árnyékait kiegyenlíti, a magas oldalakat egymást átfedő sávokra vágja, minden oldalt kétszer olvas (javítva és eredetiben), a két leolvasatot szóról szóra összeveti; a kétes szavakat [?szó] jelöli, a neveket, számokat és dátumokat soha nem találgatja. A motorod által listázott legjobb látómodellt magától kiválasztja, a `handwriting-words.txt` fájl (soronként egy, a CartaColibri adatmappájában) nevekkel és helyekkel segíti a modellt a helyesírásban, a `COLI_HANDWRITING_LANG` megmondja neki a nyelvet, és minden leolvasást megőriz, így egy oldalt soha nem olvas kétszer. A TIFF és BMP képek is működnek, a `COLI_HANDWRITING_QUALITY=fast` pedig a gondosságot cseréli sebességre. A képek csak az ezen a számítógépen vagy a helyi hálózaton lévő motorhoz kerülnek (máshová `COLI_ALLOW_CLOUD=1` kell), üres oldalt soha nem küld a modellnek, és a félúton elakadt oldal ott folytatódik, ahol megállt.

## Újdonságok a 0.2.0-alpha.2 verzióban

- **A motor címe egyszerűen működik** — Az `http://127.0.0.1:8000` és az `http://127.0.0.1:8000/v1` egyaránt jó. A CartaColibri a modelllistát a `/v1/models` címről olvassa, a betöltött modellt magától kiválasztja, és már nincs szüksége `/health` oldalra. Ez megszünteti az „AI engine not running (404)” üzenetet.
- **Magától megtalálja az MI-det** — A CartaColibri futó motort keres ezen a számítógépen: a Colibri Companion saját beállításait, egy felderítési fájlt, majd a szokásos helyi portokat (8000, 8080, 11434, 1234, 8001, 5000). Csak loopback címeket vizsgál. Nyisd meg a ⚙ ikont, hogy lásd, mit talált, vagy nyomd meg a „Colibri Companion indítása” gombot.
- **Élő állapot és sebesség** — A fejléc mutatja a futó modellt, és hogy automatikusan találta-e meg, néhány másodpercenként frissítve. Minden válasz alatt látod a felhasznált tokeneket és a sebességet; 3 token/s alatt javaslatot kapsz kisebb modell választására. A kérések egyenként mennek a motorhoz.
- **Weboldalak a behozatali ablakból** — A „Behozatal” részben a hírcsatornák átadták a helyüket a web-grabnak: illessz be egy címet, és mentsd az oldalt egyetlen önálló HTML- vagy MHTML-fájlként a könyvtáradba. A hírcsatornák továbbra is ott vannak, összecsukva.
- **Három gomb a web-grab böngészőben** — A „Mentés mappába” a szöveges másolatot a könyvtáradban tartja, a „Weboldal HTML mentése” az oldalt menti (Shift+kattintás: MHTML), a „PDF” PDF-be nyomtatja. A PDF Linuxon csendben készül; Windowson és macOS-en megnyílik a nyomtatási párbeszédablak, és te választod a „Mentés PDF-ként” lehetőséget.
- **A mentett oldalak kereshetők** — A `.mhtml` és `.html` fájlok a megfelelő karakterkészlettel indexelődnek, így a mentett oldal ugyanúgy megtalálható, mint bármely dokumentum. Az oldal magáncímeken élő darabjait soha nem tölti le és nem hivatkozza.

## Gyorsindítás

Fordítsd le (vagy töltsd le a hordozható zip-et), és indítsd el a helyi oldalt. Az MI-feladatokhoz futtasd a Colibrì motort is egy olyan modellel, amely belefér a RAM-odba (lásd a dokumentációját):

```bash
git clone https://github.com/chiuta/CartaColibri
cd CartaColibri
cargo build --release                       # Rust 1.90+, or use the portable zip
./target/release/cartacolibri serve         # then open http://127.0.0.1:8765/
coli web --model ~/colibri-models/<model>   # Colibrì engine, only for the AI tasks
```

Vagy használd a parancssort, kipróbáláshoz modell nélkül (a `--mock` egy offline tartalék):

```bash
cartacolibri add ~/Documents
cartacolibri search "contract*" --ext pdf,docx
cartacolibri group set Contracts ~/Documents/contracts
cartacolibri synthesize "payment terms" --group Contracts --save --mock
cartacolibri grab https://example.org/article      # web-grab (command line)
cartacolibri-browser https://example.org           # web-grab (browser)
```

## További parancsok

| Parancs | Mit csinál |
|---|---|
| `start [--folder F] [--port N] [--no-open] [--no-serve]` | Vezetett indítás: mappát választ, indexeli, megnyitja a weboldalt. |
| `doctor` | Ellenőrzi a motort, az OCR-t, a PDF-eszközöket, a lemezt és a portot, és minden problémához kiírja a pontos megoldást. |
| `add FOLDER`, `remove FOLDER`, `folders`, `index [FOLDER]`, `problems` | Mappa felvétele vagy elfelejtése (a fájlokhoz soha nem nyúl), mappák listázása, újraindexelés, és a nem olvasható fájlok listázása. |
| `watch [--interval S]` | Naprakészen tartja az indexet: S másodpercenként újraolvassa a mappákat. |
| `search QUERY [--ext pdf,txt] [--min-kb N] [--max-kb N] [--path P] [--group G] [--mode bm25\|semantic\|hybrid] [--json]` | Keres a könyvtárban. Szavak, "kifejezések", előtag*, AND/OR/NOT, és szűrők közvetlenül a lekérdezésben: `ext:pdf` `path:contracts` `size:>1mb` `after:2025-01` `before:2025-06-30` `re:INV-\d+`. |
| `list [--group G] [--json]`, `group set/list/show/rm/from-search` | Dokumentumokat listáz; a csoportok névvel ellátott dokumentumhalmazok, amelyekben kereshetsz vagy amelyekről kérdezhetsz. |
| `summarize`, `extract`, `synthesize` (ugyanazok a kapcsolók, mint a `task`-nál, plusz `--fields`) | Gyorsparancsok a három fő feladathoz: minden dokumentum összefoglalása, mezők kinyerése, vagy több dokumentum egyetlen válaszba egyesítése. |
| `grab URL`, `bookmarklet` | Weboldalt ment a könyvtárba (HTML, MHTML vagy PDF); a bookmarklet ugyanezt teszi bármely böngészőből. |
| `serve [--port N] [--url ENGINE]` | Elindítja a weboldalt ezen a számítógépen (http://127.0.0.1:PORT). |
| `completions bash\|zsh\|fish\|powershell`, `import-json FILE` | Kiírja a shelledhez való tabulátoros kiegészítő szkriptet; újraimportálja a JSON-ként exportált címkéket, csillagokat, jegyzeteket és csoportokat. |
| `task NAME [request] --group G \| --tag T \| --query Q [--mock] [--verify] [--lang xx] [--save md\|html\|txt]` | a 14 feladat (compare, timeline, glossary, outline, actions, faq, flashcards, quiz, translate, explain, contradictions, summarize, extract, synthesize); a `--verify` megjelöli azokat a mondatokat, amelyeknek az `[S#]` hivatkozását a szöveg nem támasztja alá |
| `chat [--group G] [--since DATE] [--until DATE] [--lang xx] [--fallback]` | többfordulós kérdések a könyvtáradról; a válaszok hivatkozással ellátottak, vagy azt mondják: „nem található a dokumentumaidban” |
| `tag add/rm/list/show`, `star [--off]`, `note` | a saját rendszerezésed, amely túléli az újraindexelést |
| `saved add/list/run/rm` | mentett keresések / okos gyűjtemények |
| `recent`, `related PATH` | mit nyitottál meg nemrég; hasonló dokumentumok |
| `export [--saved NAME] --format md\|csv\|json\|zip` | csoport, címke vagy mentett keresés megosztása hivatkozásokkal |
| `backup OUT [--index]`, `backup-check ZIP`, `restore ZIP` | egyfájlos biztonsági mentés ellenőrző összegekkel; ellenőrzése; visszaállítása |
| `verify [--repair]` | az index ellenőrzése; `--repair` esetén újraépíti a fájljaidból |
| `stats`, `timeline` | számok a könyvtáradról; dokumentumok hónapok szerint |
| `import PATH` | könyvjelzők `.html`, Obsidian-mappa, `.bib`, Pocket/Raindrop `.csv`, Evernote `.enex` |
| `feeds add/list/rm/poll`, `feeds opml-import/opml-export` | RSS/Atom feliratkozások jegyzetként mentve |
| `webwatch`, `history` | figyelt weboldalak a változások összevetésével; opcionális böngészési előzmények |
| `forget PATH… \| --list \| --undo PATH…` | Véglegesen kiveszi a fájlokat a könyvtárból (ugyanaz, mint a „Kijelöltek törlése” a weboldalon): maguk a fájlok érintetlenek maradnak, és az újraindexelés nem hozza vissza őket. A `--list` megmutatja őket, az `--undo` újra beengedi őket. |
| `providers [--json]` | Felsorolja a csatlakoztatható csevegőszolgáltatásokat (Ollama, LM Studio, Mistral, OpenAI, Gemini, Cohere, NVIDIA, Claude, Meta), és hogy melyik kész. Használd a `--provider NAME[:MODEL]` kapcsolóval a `chat`, `task`, `summarize`… parancsoknál; a felhőszolgáltatásokhoz `--allow-cloud` és kulcs is kell, mert a szövegrészleteid hozzájuk kerülnek. |
| `versus "QUESTION" [--providers mock,colibri,ollama:llama3.2,mistral:MODEL…] [--group G] [--lang xx] [--allow-cloud] [--json]` | Több modellt kérdez meg ugyanarról ugyanazon szövegrészletek alapján, és összehasonlítja őket: idő, hossz, hivatkozások és hány hivatkozás tűnik alátámasztatlannak, majd minden válasz. |
| `digest NAME [--every MIN] [--out FILE.md] [--summarize] [--all] [--mail-to ADDR [--sendmail]]` | Újra lefuttat egy mentett keresést, és csak a legutóbbi óta újdonságnak számító dokumentumokat jelenti; ismétel, fájlhoz fűz, a helyi MI-vel összefoglal, vagy e-mail-fájlt ment a kimenő mappába. |
| `entities [--kind email\|url\|money\|date\|phone] [--group G] [--json]` | Minden e-mail, hivatkozás, pénzösszeg, dátum és telefonszám, amelyet a dokumentumaid említenek, azzal a dokumentummal, amelyben szerepel. |
| `compare A B [--json]` | Két dokumentumot hasonlít össze mondatról mondatra: mennyire hasonlítanak, és mi szerepel csak az egyikben (A és B útvonalak vagy azok végződései). |
| `conflicts [--group G] [--json]` | Különböző dokumentumok olyan mondatpárjai, amelyek egy számtól vagy dátumtól eltekintve megegyeznek (500 vs 550): ellenőrzendő jelöltek, nem ítéletek. |
| `dupes [--group G] [--min 0.6] [--json]` | Egymás másolatai vagy közel-másolatai dokumentumokat talál (exportok, piszkozatok, kétszer mentett ugyanaz a fájl), a hasonlóság mértékével és azzal, hogy a kisebbik mekkora része van meg a másikban. |
| `chronology [--group G] [--limit N] [--json]` | A könyvtár minden dátumozott mondata időrendben, a forrásdokumentummal (a dátumok 2025-03-12, 12.03.2025 vagy 12/03/2025 alakban, nap elöl; vagy hónapnévvel a 8 nyelv bármelyikén: 12 March 2025, 12 martie 2025). A havi dokumentumszámot a `timeline` adja. |
| `embed [--embed-model M] [--batch 32] [--limit N] [--reset] [--mock] [--json]` | Előkészíti a jelentés szerinti keresést: a helyi motorod beágyazási modellje minden szövegrészletet vektorrá alakít, amely a könyvtár saját indexében tárolódik. Inkrementális (csak az új vagy megváltozott részletek), újraindítható (`--limit`), és semmi sem hagyja el a gépedet. Ezután a `search --mode semantic` vagy `--mode hybrid` (szavak és jelentés egyesítve) a kérdésedtől eltérő szavakat használó szövegeket is megtalálja. |
| `eval FILE [--modes bm25,semantic,hybrid] [--json]` | Méri, mennyire találja meg a keresés, amit vársz. A FILE soronként egy kérdést tartalmaz a várt fájlokkal (`question<TAB>file1,file2`), vagy JSON (`[{"q": "...", "expect": ["lease.txt"]}]`). Kiírja a hit@1, hit@5, hit@10 és MRR értékeket minden módra, és a meg nem talált kérdéseket. |
| `topics [--json]` | A dokumentumokat tárgyuk szerint csoportosítja (legjellemzőbb szavaik alapján). |
| `dossier TERM [--json]` | Minden, amit a könyvtár egy névről vagy kifejezésről tud: szövegrészletek dokumentumonként, valamint a bennük talált dátumok és összegek. |
| `changes --since DATE [--json]` | Egy dátum óta módosított dokumentumok (YYYY, YYYY-MM vagy YYYY-MM-DD), a legújabb elöl. |
| `factcheck FILE\|- [--json]` | A te szövegedet veti össze a könyvtárral: minden mondat megjelölve mint alátámasztott, részben alátámasztott, a számok eltérnek vagy nem található, a legjobb bizonyítékkal. |
| `mcp [--url ENGINE] [--mock]` | MCP-kiszolgáló stdio-n, hogy más MI-alkalmazások keressenek, olvassanak, kérdezzenek, tényeket ellenőrizzenek és dossziékat kérjenek le a könyvtáradban (csak olvasásra). |

## Hogyan áll össze

0. réteg — a mappáid (csak olvasható) → RAG-fetch — index, keresés, csoportok → RAG-CARTA — MI-feladatok a Colibrì motoron keresztül.

## Gyakran ismételt kérdések

**Mit jelent a „helyi”?**  
Minden a saját számítógépeden fut: az oldal, a keresési index és az MI-modell. Hálózati kábel nélkül is működik. Az egyetlen kivétel a web-grab, amely az általad kért weboldalakat tölti le.

**Elküldi valahová az adataimat?**  
Nem. Nincs felhő, nincs fiók, nincs telemetria és nincs analitika. A gépedet elhagyó egyetlen forgalom azok a weboldalak, amelyeket kifejezetten a web-grabbal töltetsz le. A részletek az „Adatvédelem és biztonság” részben vannak.

**A Colibrì nem fut. Használhatom így is?**  
Igen. A Könyvtárhoz és a kereséshez soha nincs szükség modellre. Összefoglaláshoz, kinyeréshez és szintézishez jelöld be az **Offline mód (modell nélkül)** négyzetet (`--mock` a parancssorban): egyszerű, a fájljaidból épített, hivatkozásokkal ellátott választ kapsz, de valódi MI-megfogalmazás nélkül. Valódi válaszokhoz indítsd el a Colibrì motort.

**Mi a Colibrì, és szükségem van rá?**  
A [Colibrì](https://github.com/JustVugg/colibri) egy különálló helyi motor, amely a nyelvi modellt futtatja. Csak az MI-válaszokhoz kell. Olyan modellt válassz, amelynek a fájlja kisebb a szabad RAM-nál, és kezdj egy kicsivel. Lásd a Colibrì saját dokumentációját.

**Milyen fájlokat tud olvasni?**  
Szöveg és jegyzetek (txt, md, rst, log, csv, json, yaml, html, rtf), PDF, Word, OpenDocument, PowerPoint és Excel fájlok (docx, odt, pptx, xlsx), epub, és bekapcsolt OCR mellett képek és beszkennelt PDF-ek. Továbbá e-mail (eml, mbox), naptárak és névjegyek (ics, vcf), zip, tar és tar.gz archívumok, OpenDocument táblázatok és diák (ods, odp), valamint a régi doc, xls és ppt fájlok, ha az antiword, a catdoc vagy a LibreOffice telepítve van.

**Mi a helyzet a szkennelt dokumentumokkal és fényképekkel?**  
Kapcsold be az OCR-t (`--ocr`, vagy `CARTACOLIBRI_OCR=1`). Ehhez telepíteni kell a számítógépedre a `tesseract`-ot, a beszkennelt PDF-ekhez pedig a `pdftoppm`-et. Az oldal jelzi, ha a tesseract hiányzik.

**Hogyan frissítsek?**  
Hordozható verzió: töltsd le az újabb zip-et, és csomagold ki. Forrásból: `git pull`, majd `cargo build --release`. A `~/.cartacolibri` mappában lévő adataid a helyükön maradnak, az index pedig magától frissül, csak ami megváltozott.

**Hogyan távolítsak el mindent?**  
Töröld a program mappáját, majd töröld az állapotmappát, a `~/.cartacolibri`-t (vagy ahová a `CARTACOLIBRI_HOME` mutat). Ennyi: a saját dokumentumaidhoz soha nem nyúltak.

**Van valami különleges Windowson vagy macOS-en?**  
A hordozható zip mindkettőhöz létezik, de a Linux a legjobban tesztelt rendszer. A web-grab böngészőt a CI Windowsra és macOS-re lefordítja, de ott kézzel soha nem futtatták. Windowson ehhez a WebView2 futtatókörnyezet kell. Ha a rendszered megerősítést kér egy letöltött program megnyitásához, csak akkor erősítsd meg, ha a projekt oldaláról szerezted.

**Miért „alpha”?**  
Mert fiatal: a mag működik és tesztelt, de nem minden rendszeren, és a GitHubon az automatikus ellenőrzések még nincsenek igazolva. Számíts döccenőkre, és szólj róluk.

**Tud jelentés szerint is keresni, nem csak szavak szerint?**  
Igen, opcionálisan. Futtasd egyszer a `cartacolibri embed` parancsot: a helyi motorod beágyazási modellje minden szövegrészletet számokká alakít, amelyek a saját index fájlodban tárolódnak (később csak az új vagy megváltozott részleteket dolgozza újra). Ezután a `search --mode hybrid` (vagy `semantic`) akkor is megtalál egy szöveget, ha a kérdésedtől eltérő szavakat használ. Ehhez a motorban beágyazási modell kell (Ollamához: `ollama pull nomic-embed-text`). Anélkül a szókeresés pontosan úgy működik, mint eddig. A `cartacolibri eval` méri, mennyire találja meg az egyes módok, amit vársz.

**Mit nem tud?**  
Nincsenek önállóan cselekvő ágensei, nincs webkeresés, nincsenek felhasználói fiókok, nincs telefonos alkalmazás, és nincs szinkron a számítógépek között. A szókeresés pontos, de a betekintő eszközök (ütközések, duplikátumok, kronológia, nevek és számok) szó- és számszabályokat használnak, nem megértést: ellenőrzendő dolgokra mutatnak rá, nem ítéletek. A válaszok csak annyira jók, amilyen a helyben futtatott modell. A 8 fordítást anyanyelvi beszélők nem ellenőrizték, és a projekt alpha. A .msg és .pst levelezést nem olvassa (exportáld .eml vagy .mbox formátumba), a hangot és videót pedig nem írja át szöveggé.

**Hogyan élik túl a címkék, csillagok és jegyzetek az újraindexelést?**  
Nem a keresési indexben tárolódnak. Egy saját kis fájlban élnek, az `organize.json`-ban, a `<home>` mappádban, minden dokumentum útvonalához kötve. Így az **Index frissítése**, a teljes újraindexelés, sőt az **Ellenőrzés/Javítás** (amely újraépíti az indexet) sem érinti őket. Ha átnevezel vagy áthelyezel egy fájlt, az új dokumentumnak számít, így a címkék a régi útvonalnál maradnak.

**Hogyan készítsek biztonsági mentést és állítsam vissza?**  
Nyisd meg a **Statisztika** részt, és nyomd meg a **Biztonsági mentés letöltése** gombot (jelöld be a négyzetet, ha az indexet is bele akarod venni), vagy futtasd: `cartacolibri backup my.zip`. Ez egyetlen, ellenőrző összegekkel ellátott zip, amely a címkéidet, jegyzeteidet, csoportjaidat, mentett kereséseidet és az importált jegyzeteket tartalmazza, az eredeti dokumentumaidat soha. A `cartacolibri backup-check my.zip` teszteli, a `cartacolibri restore my.zip` pedig mindent visszatesz. A zip-et tartsd máshol, ne ezen a számítógépen.

**Hogyan importáljak könyvjelzőket, Obsidiant vagy Zotero-t?**  
Kattints a Könyvtárban a **Behozatal** gombra, vagy futtasd: `cartacolibri import PATH`. Érti a böngészők könyvjelző-exportját (`.html`), az Obsidian vault mappát, a Zotero/BibTeX `.bib` fájlt, a Pocket vagy Raindrop `.csv` fájlokat és az Evernote `.enex` exportokat. Minden elemből egy kis jegyzet lesz a könyvtáradban, amelyben kereshetsz, címkézhetsz, és amelyre hivatkozhatsz. Az eredeti fájljaidat csak olvassa.

**Hogyan működnek a hírcsatornák?**  
A **Behozatal → Hírcsatornák** részben illessz be egy RSS- vagy Atom-címet, és nyomd meg a **Feliratkozás** gombot. Amikor megnyomod az **Ellenőrzés most** gombot (vagy futtatod: `cartacolibri feeds poll`), az új elemek jegyzetként mentődnek és indexelődnek, így kereshetsz bennük és kérdezhetsz róluk. A háttérben semmi sem fut magától. Az előfizetéseidet OPML-ként hozhatod be és viheted ki.

**Mit csinál a „hivatkozások ellenőrzése”?**  
Miután az MI válaszolt, a CartaColibri újraolvas minden mondatot. Ha egy mondatnak nincs `[S#]` hivatkozása, vagy a hivatkozott forrás valójában nem tartalmazza azt, amit a mondat állít, `[unsupported]` jelölést kap. Ez gyors biztonsági háló, nem garancia: bármi fontosnál nyisd meg a forrást.

**Miért utasítottak vissza egy weboldalt?**  
A web-grab csak nyilvános oldalakat tölt le. A saját gépeden vagy magánhálózaton lévő címeket (`localhost`, `192.168.x.x`, `10.x.x.x` és hasonlók) visszautasítja, így egy weboldal soha nem veheti rá, hogy a belső szolgáltatásaidat olvassa. Ha mégis ezt akarod, például a saját intranetedhez, indítsd a CartaColibrit a `CARTACOLIBRI_GRAB_LOCAL=1` beállítással.

## Ha valami elromlik

Először próbáld a `cartacolibri doctor` parancsot: ellenőrzi a beállításaidat, és megmondja, mit javíts.

| Tünet | Valószínű ok | Mit tegyél |
|---|---|---|
| `cartacolibri: command not found` | A program mappája nincs a PATH-on. | Futtasd a teljes útvonalával, például `./target/release/cartacolibri`, vagy használd a hordozható zip indítóját. |
| Az oldal nem nyílik meg az `http://127.0.0.1:8765/` címen | A helyi oldal nem fut, vagy a port foglalt. | Futtasd: `cartacolibri start`. Ha a port foglalt, futtasd: `cartacolibri serve --port 8766`, és nyisd meg azt a címet. |
| Nem tudod, mi a baj | A beállításokból valami hiányzik. | Futtasd: `cartacolibri doctor`: ellenőrzi a beállításokat, és megmondja, mit javíts. |
| Az MI-feladatok azt mondják, nem érik el a Colibrìt | A Colibrì motor nem fut, vagy más címen hallgat (alapértelmezés: `http://127.0.0.1:8000`). | Indítsd el (`coli web --model ~/colibri-models/<model>`), vagy add meg a címét a `--url` kapcsolóval. Addig jelöld be az **Offline mód (modell nélkül)** négyzetet. |
| Az új fájlok nem jelennek meg a keresésben | Az index még nem látta őket. | Kattints az **Index frissítése** gombra, vagy futtasd: `cartacolibri index`. A `cartacolibri watch` automatikusan naprakészen tartja. |
| Néhány fájl a „Kihagyott fájlok” alatt szerepel | Sérültek, védettek, nem támogatottak vagy szkennelések. | Futtasd a `cartacolibri problems` parancsot, hogy lásd az okot. Szkenneléseknél kapcsold be az OCR-t. |
| A szkennelések és képek nem adnak szöveget | Az OCR ki van kapcsolva, vagy a `tesseract` nincs telepítve. | Telepítsd a `tesseract`-ot (PDF-ekhez a `pdftoppm`-et is), és add hozzá: `--ocr`, vagy állítsd be: `CARTACOLIBRI_OCR=1`. |
| A válasz: NOT FOUND | A kiválasztott fájlok nem tartalmazzák. Ez szándékos: soha nem találgat. | Ellenőrizd, hogy a megfelelő csoport van-e kiválasztva, fogalmazd át a kérdést, vagy add hozzá a hiányzó fájlokat a csoporthoz. |
| A web-grab böngésző nem nyílik meg | Egy rendszerkomponens hiányzik. | Linux: telepítsd a `libwebkit2gtk-4.1` csomagot. Windows: telepítsd a WebView2 futtatókörnyezetet. Addig a `cartacolibri grab URL` nélküle is működik. |
| A saját szkripted `403 missing X-Colibri-UI header` választ kap | Ez biztonsági ellenőrzés, nem hiba. | Küldd el az `X-Colibri-UI: 1` fejlécet minden `/carta/*` hívással. |
| Az index hibásnak tűnik: furcsa eredmények, hiányzó fájlok, adatbázis-hiba | Az indexfájl megsérült (például összeomlástól vagy tele lemeztől), vagy kiesett a mappáiddal való szinkronból. | Nyisd meg a **Statisztika** részt, nyomd meg az **Index ellenőrzése**, majd az **Index javítása** gombot, vagy futtasd: `cartacolibri verify --repair`. A fájljaidból újraépíti az indexet; a címkéid, jegyzeteid és csoportjaid megmaradnak. |
| Egy fájlt kihagyott, mert „túl lassú” volt | Az olvasása hosszabb ideig tartott, mint az időkorlát (alapértelmezés 120 másodperc), általában egy hatalmas vagy sérült PDF, vagy egy nagyon nagy szkennelés. | Emeld a korlátot, például `CARTACOLIBRI_EXTRACT_TIMEOUT=600`, majd **Index frissítése**. Vagy oszd fel / exportáld újra a fájlt. Az ok a „Kihagyott fájlok” alatt látható. |
| „AI engine not running … (404)” | A cím valami másra mutat, ami nem a motor, vagy nincs modell betöltve. | Nyisd meg a ⚙ ikont, nyomd meg a „Motor keresése” gombot, és válaszd a felsorolt címet; az `…:8000` és az `…:8000/v1` is működik. Győződj meg róla, hogy a Colibri Companionban be van töltve egy modell. |

## Egyszerű szavakkal: szószedet

- **Index** — A fájljaidban lévő szavak katalógusa, hogy a keresés egy pillanatig tartson ahelyett, hogy mindent újra el kellene olvasni.
- **RAG** — „Retrieval-augmented generation” (visszakereséssel kiegészített generálás): előbb megkeresi a fájljaid releváns szakaszait, aztán az MI csak azok alapján válaszol.
- **Hivatkozás [S1]** — Egy [S1] vagy [S2] jellegű jelölés a válaszban. Arra a forrásfájlra mutat, amelyből a mondat származik, így ellenőrizheted.
- **Csoport** — Fájlok névvel ellátott listája (egy projekt, egy téma), amelyben újra és újra kereshetsz, vagy amelyről kérdezhetsz.
- **Átjáró (Gateway)** — Az a kis webcím (alapértelmezés: `http://127.0.0.1:8000`), amelyen keresztül a CartaColibri a Colibrì motorral beszél.
- **Pillanatkép (Snapshot)** — Egy weboldal mentett HTML-másolata, amely a web-grabbal való minden mentéskor készül, így megőrzöd, mit állított aznap.
- **Figyelés (Watch)** — Két dolog: a `cartacolibri watch` naprakészen tartja az indexedet, a `cartacolibri webwatch` pedig újra letölti a követett oldalakat, és megmutatja, mi változott.

## Adatvédelem és biztonság

- **Hol tárolódnak a dolgok.** Minden, amit a CartaColibri ír, egyetlen mappában él, a `<home>` mappában: alapértelmezés szerint `~/.cartacolibri`, vagy a `CARTACOLIBRI_HOME` által megadott mappa. Benne: `index.sqlite` (a keresési index), `groups.json`, `library/uploads/` (a feltöltött fájlok), `outputs/` (az általad elmentni választott eredmények), `snapshots/` és `web.json` (mentett weboldalak), `highlights.json`, `watch.json`, `settings.json` és `clip.token` (a bookmarklet titka: ne oszd meg).
- **Az eredetijeid csak olvashatók.** A CartaColibri olvassa a dokumentumaidat, és soha nem módosítja, mozgatja vagy törli őket.
- **Az oldal csak helyi.** A kiszolgáló csak a `127.0.0.1` címen hallgat, így a hálózatod többi számítógépe nem éri el. Azokat a kéréseket is visszautasítja, amelyek címe vagy eredete nem helyi.
- **Az `X-Colibri-UI` fejléc.** Az oldal minden, a saját kiszolgálójához intézett hívása tartalmazza ezt a fejlécet. Egy másik fülön meglátogatott weboldal nem tudja hozzáadni, így nem veheti rá a böngésződet, hogy a hátad mögött piszkálja a helyi alkalmazást.
- **Semmi sem hagyja el a `127.0.0.1` címet, kivéve az általad letöltetett oldalakat.** Nincs telemetria, nincs analitika, nincs felhő. A web-grab csak az általad megadott címeket tölti le (és a figyelésre kijelölt oldalakat). A bemutatóoldal sem tölt be semmit más kiszolgálókról.
- **Az előzmények alapból ki vannak kapcsolva.** A web-grab böngésző előzményei csak akkor léteznek, ha bekapcsolod (`cartacolibri history on`), a lemezeden maradnak, és a `cartacolibri history clear` letörli őket.

## Őszinte állapot

A CartaColibri **alpha** szoftver (0.2.0-alpha verzió): működik, de számíts döccenőkre, és minden fontosról tarts biztonsági mentést. A Linux a legjobban tesztelt platform: a web-grab böngészőt ott a CI önmagában teszteli. **Windowson és macOS-en** a böngészőt a CI lefordítja, de **kézzel soha nem futtatták**. A GitHub automatikus ellenőrzései (CI) Linuxon, Windowson és macOS-en átmennek. A dokumentumaid így is, úgy is biztonságban vannak, mert csak olvassa őket. A hordozható letöltések Linuxra, Windowsra és macOS-re a GitHub **Releases** oldalán vannak (előzetes kiadásként megjelölve).

## Biztonság

Sebezhetőséget találtál? Kérjük, privátan jelezd a [SECURITY.md](SECURITY.md) leírása szerint; kérjük, ne nyiss előbb nyilvános hibajegyet. Azt, hogy a kiszolgáló hogyan védekezik (csak loopback, az `X-Colibri-UI` fejléc, nincs magáncím a web-grabban, csak olvasható eredetik), a [docs/threat-model.md](docs/threat-model.md) írja le.

## Licenc és köszönetnyilvánítás

A CartaColibri az **MIT licenc** alatt jelent meg. Clean-room Rust implementáció: a [Colibrì](https://github.com/JustVugg/colibri) motorral (JustVugg, Apache-2.0) csak a nyilvános HTTP-átjárón keresztül beszél, és annak kódjából semmit sem tartalmaz. Az index- és keresőréteg a DocFetcher nyilvános kézikönyvében leírt viselkedést követi; DocFetcher-kód nincs felhasználva. A web-grab böngésző az operációs rendszer saját webview-jára épül, és Falkon-kódot nem tartalmaz.

**Alexandru-Ionuț Chiuță** · **Alexandru Dumbrava** (társszerző)

## Továbbiak

[Teljes dokumentáció](docs/cartacolibri.md) · [Colibrì motor](https://github.com/JustVugg/colibri) · [Közreműködés](CONTRIBUTING.md) · [📄 Illusztrált PDF-oktatóanyag](docs/cartacolibri/CartaColibri-Tutorial.en.pdf)

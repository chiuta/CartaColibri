<p align="center"><img src="assets/cartacolibri-logo.png" width="320" alt="CartaColibri — Lokálna knižnica s umelou inteligenciou"></p>

<p align="center"><b>Vaše dokumenty, vyhľadateľné a vysvetlené — 100 % lokálne.</b></p>

<p align="center">[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · <b>Slovenčina</b> · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)</p>

CartaColibri je lokálna knižnica s umelou inteligenciou postavená na engine Colibrì. Indexuje priečinky, ktoré si vyberiete, umožňuje vám ich bleskovo prehľadávať a potom požiada lokálny jazykový model, aby zhrnul, vyťažil údaje alebo syntetizoval skupiny vašich súborov — vždy s uvedením zdrojového súboru. Nič neopúšťa váš počítač a vaše originály sa nikdy nemenia.

## Vašich prvých 5 minút

Nie sú potrebné žiadne skúsenosti. Tri kroky a budete mať prehľadané a zhrnuté vlastné súbory.

1. **Spustite ho.** Rozbaľte prenosný zip a spustite spúšťač, alebo napíšte `cartacolibri start` do terminálu. Váš prehliadač zobrazí lokálnu stránku, `http://127.0.0.1:8765/`.
2. **Pridajte priečinok.** Na stránke otvorte **Knižnica**, napíšte cestu k priečinku, napríklad `~/Documents`, a kliknite na **Pridať priečinok**. Prvé indexovanie veľkého priečinka môže trvať niekoľko minút. Vaše súbory sa iba čítajú, nikdy sa nemenia.
3. **Hľadajte, potom sa pýtajte.** Otvorte **RAG-fetch**, vyhľadajte slovo, označte niekoľko súborov a vytvorte skupinu. Potom otvorte **RAG-CARTA**, vyberte **Zhrnúť** a kliknite na **Spustiť**. Ešte nemáte nainštalovaný model umelej inteligencie? Označte **Offline režim (bez modelu)** a skúste to aj tak.

Radšej terminál? Rovnaké tri kroky:

```bash
cartacolibri start                 # step 1 - leave this window open (use a second one for the rest)
cartacolibri add ~/Documents       # step 2
cartacolibri group set Demo ~/Documents
cartacolibri summarize "main points" --group Demo --mock   # step 3 - --mock = no AI model needed
```

## Čo robí

- **Knižnica** — každý lokálny dokument s jeho umiestnením; pridávajte alebo odstraňujte priečinky, nahrávajte súbory, zobrazujte ich, voliteľne ukladajte text z OCR.
- **RAG-fetch** — inkrementálny fulltextový index v štýle DocFetcher (slová, „frázy“, prefix*, AND/OR/NOT, filtre podľa typu, veľkosti, umiestnenia) a opakovane použiteľné **skupiny** súborov.
- **RAG-CARTA** — tri lokálne úlohy nad skupinou: **zhrnutie**, **vyťaženie** (tabuľka alebo JSON, „NOT FOUND“ namiesto hádania), **syntéza** (témy, spoločné body, rozpory). Každá odpoveď cituje [S1], [S2]… a uvádza svoje zdroje.
- **Súkromné už návrhom** — žiadny cloud, žiadna telemetria; originály sa iba čítajú. 27 jazykov: EN, RO, FR, IT, ES, PT, DE, HU, UK, TR, CRH, RU, SR, SK, BG, HR, EL, YI, CS, PL, HY, RUE, SQ, MK, RMY, EO, LA.
- **web-grab** — malý prehliadač v Ruste (clean-room) s kartami, ktorý pozná vašu knižnicu: odznak, keď je stránka už uložená (a keď sa zmenila), súvisiace dokumenty počas prehliadania, uloženie jedným kliknutím, otázky vášmu lokálnemu Colibrì o stránke — alebo naprieč všetkými otvorenými kartami, s citáciami. Príkaz a bookmarklet pokrývajú iné prehliadače. Ďalej: 🖍 zvýraznenia uložené so stránkou, 👁 sledované stránky s rozdielom toho, čo sa zmenilo (`cartacolibri webwatch`), HTML snímka každého uloženia, voliteľná prehľadávateľná história (`cartacolibri history on`), 🗂📝📊 zhrnutie alebo vyťaženie naprieč kartami a `?question` v paneli s adresou na otázky celej vašej knižnici.

## Pokročilé funkcie

- **Hľadanie** — živý indikátor priebehu pri indexovaní; „mali ste na mysli…?“ pri preklepoch, s návrhmi v podobe čipov, keď nič nevyhovuje; zoznam duplikátov a jasný dôvod pri každom preskočenom súbore. Filtre píšte priamo do poľa (`ext:pdf`, `path:`, `size:>1mb`, dátumy `after:`/`before:`, regulárne výrazy `re:`), označte **Inteligentné vyhľadávanie** na pridanie súvisiacich slov a pozrite sa, koľko zásahov má každý typ súboru.
- **Organizácia** — štítky, hviezdička a súkromná poznámka pri každom dokumente; prežijú opätovné indexovanie. Pozrite si súvisiace dokumenty, čo ste nedávno a najčastejšie otvárali, a ukladajte vyhľadávania ako inteligentné zbierky.
- **14 úloh** — porovnať, časová os, slovník, osnova, akcie, FAQ, kartičky, kvíz, preložiť, vysvetliť, rozpory, plus zhrnúť, vyťažiť a syntetizovať. Označte **overiť citácie** na označenie viet, ktoré zdroje nepodporujú, a vyberte jazyk odpovede.
- **Chat** — kladte doplňujúce otázky naprieč celou knižnicou alebo jednou skupinou. Odpovede citujú svoje zdroje, alebo úprimne povedia „vo vašich dokumentoch sa nenašlo“ namiesto hádania. Každá odpoveď zobrazuje skóre **Podloženosti** a označuje vety alebo čísla, ktoré zdroje nepodporujú. Označte „Každá otázka samostatne“ pre žiadnu pamäť, alebo obmedzte dokumenty na časové rozpätie.
- **Zdieľanie a zálohovanie** — exportujte skupinu, štítok alebo vyhľadávanie ako Markdown, CSV, JSON alebo zip, s citáciami; pohľad Štatistiky s grafmi a časovou osou; záloha v jednom súbore s kontrolnými súčtami; Kontrola/Oprava indexu.
- **Prineste si veci dnu** — importujte záložky prehliadača, priečinok Obsidian, Zotero/BibTeX, CSV z Pocket/Raindrop alebo exporty Evernote a sledujte RSS/Atom kanály (OPML dnu aj von): stanú sa prehľadávateľnými poznámkami. Indexuje sa aj e-mail, kalendár, titulky a zošity.
- **Prehľad** — „Konflikty“ (rovnaká veta, iné číslo alebo dátum), „Mapa tém“ (bubliny), „Čo je nové“ od určitého dátumu, „Porovnať 2“ dokumenty, „Mená a čísla“ (e-maily, odkazy, sumy, dátumy, telefóny), „Dosje“ o mene a „Overiť fakty môjho textu“ voči vašej knižnici.
- **Automatizujte a prepojte** — `digest` znovu spustí uložené vyhľadávanie a hlási iba to, čo je nové (opakovanie, pripojenie do súboru, zhrnutie alebo uloženie e-mailového súboru); `mcp` umožňuje iným aplikáciám s umelou inteligenciou vyhľadávať, čítať, pýtať sa, overovať fakty a vyhľadávať dosje vo vašej knižnici, iba na čítanie.
- **Kópie a dátumy** — „Duplikáty“ (dokumenty, ktoré sú kópiami alebo takmer kópiami, s mierou podobnosti) a „Chronológia“ (každá datovaná veta v časovom poradí).

## Novinky v 0.2.0-alpha.13

- **Rukopis: pokrivené, hore nohami a linajkové stránky sa čítajú lepšie** — Stránka odfotografovaná šikmo sa najprv vyrovná, linky zošita sa odstránia a stôl a prázdne okraje sa orežú, takže písmo vypĺňa obrázok. Ak prvý pás nevyzerá ako jazyk, stránka sa skúsi otočená o štvrtinu, polovicu a tri štvrtiny otáčky a ponechá sa najlepšia poloha: fotografia nasnímaná nabok alebo sken vložený hore nohami sa už nevráti ako nezmysel. Vysoké stránky sa režú medzi riadkami textu, nikdy cez riadok, a čítania každého pásu sa porovnávajú samostatne, takže dlhá stránka sa kontroluje riadok po riadku. Mená z `handwriting-words.txt` sa vrátia k vášmu pravopisu, keď ich čítanie napísalo bez diakritiky alebo s jedným nesprávnym písmenom, rumunské ș a ț vždy vychádzajú s čiarkou (nikdy s cedillou), táranie modelu, nekonečné opakovanie a neviditeľné znaky sa odstránia a výzva teraz pozná písmo a staré pravopisy jazyka (Kurrent pre nemčinu, staršia rumunčina). Pre najpozornejšie čítanie nastavte `COLI_HANDWRITING_QUALITY=max`: tretie, vysokokontrastné čítanie, pričom každé z troch sa pýta inak (písmeno po písmene, najprv číslice a dátumy), a hlasovanie.

## Novinky v 0.2.0-alpha.3 až alpha.12

- **Filtre priamo v poli vyhľadávania** — Napíšte `ext:pdf`, `path:contracts`, `size:>1mb`, `after:2025-01`, `before:2025-06-30` alebo `re:INV-\d+` (regulárny výraz) vedľa svojich slov a výsledky sa zúžia. Fungujú na webovej stránke, v príkazovom riadku aj cez API.
- **Inteligentné vyhľadávanie** — Označte „Inteligentné vyhľadávanie“ a vaša lokálna umelá inteligencia pridá niekoľko synoným a súvisiacich slov (ako obyčajné OR, takže presné zhody sa stále radia na prvé miesto). Dodatočné slová sa zobrazia pod poľom. Ak nebeží žiadny engine, dostanete bežné vyhľadávanie.
- **Chat s jednou otázkou** — Označte „Každá otázka samostatne“ a chat zabudne predchádzajúce otázky: každá odpoveď pochádza iba z vašich dokumentov, s jej zdrojmi.
- **Server MCP pre iné aplikácie s umelou inteligenciou** — `cartacolibri mcp` umožňuje iným aplikáciám s umelou inteligenciou prehľadávať vašu knižnicu, čítať dokument a klásť o ňom otázky cez Model Context Protocol. Je iba na čítanie, beží na vašom počítači a dosiahne iba dokumenty, ktoré vrátilo vyhľadávanie.
- **Prehľad toho, čo je nové** — `cartacolibri digest NAME` znovu spustí uložené vyhľadávanie a hlási iba dokumenty, ktoré pribudli od minulého razu. Pridajte `--every 60` na opakovanie každú hodinu, `--out report.md` na pripájanie do súboru a `--summarize` na krátke zhrnutie od vašej lokálnej umelej inteligencie.
- **Vedzte, nakoľko odpovedi dôverovať** — Každá odpoveď v chate teraz zobrazuje skóre „Podloženosti“: koľko z každej vety sa skutočne nachádza v zdrojoch, ktoré cituje, s vetami na dvojitú kontrolu a číslami, ktoré sa nevyskytujú v žiadnom zdroji.
- **Porovnajte dva dokumenty a pozrite si každé meno a číslo** — Označte dva dokumenty a stlačte „Porovnať 2“, aby ste videli, veta po vete, čím sa dve verzie líšia. „Mená a čísla“ uvádza každý e-mail, odkaz, peňažnú sumu, dátum a telefónne číslo vo vašej knižnici a kde sa vyskytuje. V príkazovom riadku: `compare` a `entities`.
- **Odhaľte rozpory, pozrite si mapu tém, sledujte, čo sa zmenilo** — „Konflikty“ uvádzajú vety v rôznych dokumentoch, ktoré sa zhodujú okrem čísla alebo dátumu (500 vs 550). „Mapa tém“ zoskupuje vaše dokumenty podľa toho, o čom sú. „Čo je nové“ uvádza, čo sa zmenilo od určitého dátumu. V príkazovom riadku: `conflicts`, `topics`, `changes --since`.
- **Overte fakty vlastného textu voči svojej knižnici** — Vložte návrh do „Overiť fakty môjho textu“ a každá veta sa označí ako podložená, čiastočne podložená, čísla sa líšia alebo nenájdená, s najlepším dôkazom z vašich dokumentov. „Dosje“ zhromaždí všetko, čo vaša knižnica hovorí o mene alebo pojme, s jeho dátumami a sumami. Iné aplikácie s umelou inteligenciou dostanú oboje cez server MCP.
- **Pýtajte sa na časové rozpätie a dostávajte prehľady ako e-mailové súbory** — V chate vyberte „Dokumenty od … do …“ a odpoveď pochádza iba z dokumentov zmenených v tomto období (CLI: `chat --since --until`). Mapa tém je teraz obrázok z bublín, na ktoré môžete klikať. `digest --mail-to you@example.org` tiež uloží každú správu ako e-mailový súbor do priečinka odchádzajúcej pošty; pridajte `--sendmail`, aby ste ho odovzdali poštovému programu vášho počítača. Nič iné neopúšťa váš počítač.
- **Pripojte chatovacie služby, ktoré poznáte, a porovnajte ich** — `cartacolibri providers` uvádza Ollama, LM Studio, Mistral, OpenAI, Gemini, Cohere, NVIDIA, Claude a Meta; `--provider NAME:MODEL` použije jednu v chate a úlohách a `versus` sa niekoľkých z nich opýta na rovnakú otázku nad tými istými pasážami. Cloudové služby potrebujú `--allow-cloud` a kľúč, pretože sa im odosielajú vaše pasáže.
- **História chatu a tlačidlo do prehliadača web-grab** — Pod chatom je teraz zoznam vašich minulých konverzácií: prehľadávajte ich, otvorte jednu na prečítanie a pokračujte tam, kde ste skončili, vymažte jednu alebo všetky. Uchovávajú sa iba vo vašom prehliadači. V „Prineste si veci dnu“ nové tlačidlo otvorí prehliadač web-grab nad tou istou knižnicou. Celú históriu môžete tiež uložiť ako jeden súbor a importovať ju späť; je to ten istý otvorený formát, aký používa Colibri Companion ([docs/CHAT-HISTORY.md](../CHAT-HISTORY.md)).
- **OCR cez LegatorOCR, „Odstrániť vybrané“, čitateľné dôvody preskočenia** — Skeny a fotografie sa teraz dajú čítať cez LegatorOCR, ten istý program, aký používa Colibri Companion (tesseract stále funguje). Nové tlačidlo „Odstrániť vybrané“, `cartacolibri forget` a ✕ vedľa preskočených súborov ich natrvalo odstránia z knižnice bez dotyku samotných súborov. Dôvody, prečo bol súbor preskočený, sa teraz zobrazujú vo vašom jazyku a limit veľkosti 80 MB sa dá zvýšiť pomocou CARTACOLIBRI_MAX_FILE_MB.
- **Nájdite kópie a čítajte svoju knižnicu ako časovú os** — „Duplikáty“ uvádzajú dokumenty, ktoré sú kópiami alebo takmer kópiami jeden druhého, s mierou podobnosti. „Chronológia“ radí každú datovanú vetu vašej knižnice v časovom poradí s dokumentom, z ktorého pochádza. V príkazovom riadku: `dupes`, `chronology`.
- **Hľadajte podľa významu, merajte svoje vyhľadávanie, viac formátov** — `embed` pripraví vyhľadávanie podľa významu pomocou embedding modelu vášho lokálneho enginu; `search --mode hybrid` potom nájde texty, ktoré používajú iné slová než vaša otázka, a `eval` meria, ako dobre každý režim nájde to, čo očakávate. Nové formáty: tar a tar.gz, tabuľky a prezentácie OpenDocument, súbory Office s makrami a staré doc, xls a ppt cez antiword, catdoc alebo LibreOffice. Nástroje pre celú knižnicu (mená a čísla, kópie, konflikty, témy) sa zrýchlili z minút na menej než sekundu pri 20 000 dokumentoch a filtre teraz vidia celú knižnicu.
- **Tlačidlá, ktoré hovoria pravdu, a koniec prerušenia po 10 minútach** — „Otvoriť prehliadač web-grab“ teraz kontroluje, či sa prehliadač naozaj otvoril, a ak nie, zobrazí dôvod, ktorý uviedol. Nové tlačidlo „Otvoriť LegatorOCR“ vedľa možností OCR otvorí okno LegatorOCR. Dlhá úloha alebo chat (veľký model na veľkej skupine môže trvať veľa minút) už stránka nezastaví po 10 minútach so správou „The operation was aborted“: počíta sa iba vlastný limit enginu a časovač ukazuje, ako dlho už beží.
- **LegatorOCR si nájde cestu a číta široké skeny celé** — CartaColibri teraz hľadá LegatorOCR vedľa seba, v priečinku `App` a v priečinkoch rozbaleného stiahnutého balíka a všimne si kópiu, ktorú pridáte bez reštartu. Široké skeny JPG sa už nerežú na dve časti, takže sa nestratia žiadne riadky, a skenované PDF sa čítajú cez OCR, aj keď je poppler nainštalovaný. „Otvoriť LegatorOCR“ tiež vytvorí priečinok `from-legatorocr`, ktorý patrí vašej knižnici: uložte tam PDF alebo text a pri ďalšom indexovaní sa pripojí ku knižnici.
- **Ukladajte z LegatorOCR priamo do svojej knižnice** — Keď sa LegatorOCR otvorí z CartaColibri, jeho ponuka Súbor teraz ponúka „Uložiť PDF do knižnice CartaColibri“. PDF ide do priečinka `from-legatorocr` vašej knižnice bez dialógu súboru (existujúci názov dostane -2, -3, … aby sa nič nenahradilo) a indexuje sa spolu s ostatnými. Vyžaduje to zostavu LegatorOCR, ktorá obsahuje novú položku ponuky; staršie stále fungujú, iba ukladáte do toho priečinka ručne.
- **Zoraďujte knižnicu a výsledky podľa ľubovoľného stĺpca** — Kliknite na hlavičku stĺpca v zozname knižnice alebo vo výsledkoch vyhľadávania a zoraďte: názov od A po Z, typ, veľkosť (najväčšie prvé) alebo umiestnenie. Druhé kliknutie obráti poradie, tretie obnoví pôvodné poradie (pri výsledkoch: podľa relevancie). Šípka v hlavičke ukazuje smer, hlavičky fungujú s klávesnicou (Tab, potom Enter alebo medzerník) a čítačky obrazovky oznamujú poradie.
- **Čo LegatorOCR uloží, sa pripojí ku knižnici samo, a dokumenty môžete premenovať** — Súbory uložené LegatorOCR do priečinka `from-legatorocr` knižnice sa teraz preberajú automaticky: do niekoľkých sekúnd po dokončení súboru sa indexuje a zobrazí v zozname a správa povie, koľko ich pribudlo. Netreba stláčať „Aktualizovať index“. Nové tlačidlo Premenovať vedľa Odstrániť vybrané premenuje samotný súbor v jeho vlastnom priečinku (prípona sa zachová, už obsadený názov sa odmietne) a položka knižnice a každá skupina, ktorá ho uvádza, ho nasledujú, takže sa nič nemusí indexovať znova.
- **Čítajte ručne písané listy a ponechajte iba udalosti** — Zapnite „Čítať rukopis“ (v bočnom paneli, alebo `--handwriting`, alebo `CARTACOLIBRI_HANDWRITING=1`) a fotografie alebo skeny ručne písaných listov sa odošlú vášmu vlastnému enginu umelej inteligencie, ktorý sa pozrie na obrázok a text zapíše; tento text sa indexuje a dá sa prehľadávať ako každý dokument. Ak model nevidí obrázky, použije sa bežné OCR. Nová úloha, Listy: iba udalosti (`cartacolibri task letters`), potom napíše zhrnutie, ktoré ponecháva iba to, čo sa stalo — kto, čo, kedy, kde — a vynecháva pozdravy, pocity a názory; slovo, ktoré model nedokázal prečítať, zostane [illegible] a nikdy sa neháda. Model je prvý, ktorý váš engine uvedie, alebo `COLI_VISION_MODEL`. Aby sa čítalo čo najlepšie, obrázok sa najprv vyrovná a jeho tiene sa vyrovnajú, vysoké stránky sa režú na prekrývajúce sa pásy, každá stránka sa číta dvakrát (vylepšená a obyčajná) a obe čítania sa porovnajú slovo po slove; pochybné slová sa označia ako [?word] a mená, čísla a dátumy sa nikdy neháda. Najlepší model s videním, ktorý váš engine uvádza, sa vyberie sám, zoznam mien a miest v `handwriting-words.txt` (jedno na riadok, v dátovom priečinku CartaColibri) pomáha modelu správne ich písať, `COLI_HANDWRITING_LANG` mu povie jazyk a každé čítanie sa uchováva, takže sa stránka nikdy nečíta dvakrát. TIFF a BMP obrázky fungujú tiež a `COLI_HANDWRITING_QUALITY=fast` vymieňa starostlivosť za rýchlosť. Obrázky idú iba enginu na tomto počítači alebo vo vašej lokálnej sieti (kdekoľvek inde vyžaduje `COLI_ALLOW_CLOUD=1`), prázdna stránka sa modelu nikdy neposiela a stránka, ktorá zlyhá v polovici, pokračuje tam, kde prestala.

## Novinky v 0.2.0-alpha.2

- **Adresa enginu jednoducho funguje** — `http://127.0.0.1:8000` aj `http://127.0.0.1:8000/v1` sú v poriadku. CartaColibri číta zoznam modelov z `/v1/models`, sám vyberie načítaný model a už nepotrebuje stránku `/health`. To opravuje správu „AI engine not running (404)“.
- **Nájde vašu umelú inteligenciu sám** — CartaColibri hľadá bežiaci engine na tomto počítači: vlastné nastavenia Colibri Companion, objavovací súbor, potom obvyklé lokálne porty (8000, 8080, 11434, 1234, 8001, 5000). Skúšajú sa iba loopback adresy. Otvorte ⚙, aby ste videli, čo sa našlo, alebo stlačte „Spustiť Colibri Companion“.
- **Stav a rýchlosť naživo** — Hlavička zobrazuje bežiaci model a či bol nájdený automaticky, obnovuje sa každých niekoľko sekúnd. Pod každou odpoveďou vidíte použité tokeny a rýchlosť; pod 3 tokeny/s dostanete tip vybrať menší model. Požiadavky idú enginu jedna po druhej.
- **Webové stránky z importného dialógu** — V „Prineste si veci dnu“ ustúpili spravodajské kanály web-grab: vložte adresu a uložte stránku ako jeden samostatný súbor HTML alebo MHTML do svojej knižnice. Kanály tam stále sú, zložené.
- **Tri tlačidlá v prehliadači web-grab** — „Uložiť do priečinka“ uchová textovú kópiu vo vašej knižnici, „Stiahnuť HTML webu“ uloží stránku (Shift+klik pre MHTML), „PDF“ ju vytlačí do PDF. PDF je na Linuxe tiché; na Windows a macOS sa otvorí tlačový dialóg a vyberiete „Uložiť ako PDF“.
- **Uložené stránky sa dajú prehľadávať** — Súbory `.mhtml` a `.html` sa indexujú so správnou znakovou sadou, takže uloženú stránku nájdete ako každý dokument. Časti stránky, ktoré žijú na súkromných adresách, sa nikdy nesťahujú ani neprepájajú.

## Rýchly štart

Zostavte ho (alebo si stiahnite prenosný zip) a spustite lokálnu stránku. Pre úlohy s umelou inteligenciou spustite aj engine Colibrì s modelom, ktorý sa zmestí do vašej RAM (pozrite jeho dokumentáciu):

```bash
git clone https://github.com/chiuta/CartaColibri
cd CartaColibri
cargo build --release                       # Rust 1.90+, or use the portable zip
./target/release/cartacolibri serve         # then open http://127.0.0.1:8765/
coli web --model ~/colibri-models/<model>   # Colibrì engine, only for the AI tasks
```

Alebo použite príkazový riadok, na vyskúšanie nie je potrebný žiadny model (`--mock` je offline náhrada):

```bash
cartacolibri add ~/Documents
cartacolibri search "contract*" --ext pdf,docx
cartacolibri group set Contracts ~/Documents/contracts
cartacolibri synthesize "payment terms" --group Contracts --save --mock
cartacolibri grab https://example.org/article      # web-grab (command line)
cartacolibri-browser https://example.org           # web-grab (browser)
```

## Ďalšie príkazy

| Príkaz | Čo robí |
|---|---|
| `start [--folder F] [--port N] [--no-open] [--no-serve]` | Sprevádzaný štart: vyberte priečinok, indexujte ho, otvorte webovú stránku. |
| `doctor` | Kontroluje engine, OCR, nástroje PDF, disk a port a vypíše presnú opravu pre každý problém. |
| `add FOLDER`, `remove FOLDER`, `folders`, `index [FOLDER]`, `problems` | Zaregistruje alebo zabudne priečinok (súbory sa nikdy neupravujú), vypíše priečinky, znovu indexuje a vypíše súbory, ktoré sa nepodarilo prečítať. |
| `watch [--interval S]` | Udržiava index aktuálny: znovu skenuje priečinky každých S sekúnd. |
| `search QUERY [--ext pdf,txt] [--min-kb N] [--max-kb N] [--path P] [--group G] [--mode bm25\|semantic\|hybrid] [--json]` | Prehľadáva knižnicu. Slová, „frázy“, prefix*, AND/OR/NOT a filtre priamo v dopyte: `ext:pdf` `path:contracts` `size:>1mb` `after:2025-01` `before:2025-06-30` `re:INV-\d+`. |
| `list [--group G] [--json]`, `group set/list/show/rm/from-search` | Vypíše dokumenty; skupiny sú pomenované množiny dokumentov, ktoré môžete prehľadávať alebo sa na ne pýtať. |
| `summarize`, `extract`, `synthesize` (rovnaké voľby ako `task`, s `--fields`) | Skratky pre tri hlavné úlohy: zhrnúť každý dokument, vyťažiť polia alebo spojiť niekoľko do jednej odpovede. |
| `grab URL`, `bookmarklet` | Uloží webovú stránku do knižnice (HTML, MHTML alebo PDF); bookmarklet to urobí z ľubovoľného prehliadača. |
| `serve [--port N] [--url ENGINE]` | Spustí webovú stránku na tomto počítači (http://127.0.0.1:PORT). |
| `completions bash\|zsh\|fish\|powershell`, `import-json FILE` | Vypíše skript dopĺňania tabulátorom pre váš shell; znovu importuje štítky, hviezdičky, poznámky a skupiny exportované ako JSON. |
| `task NAME [request] --group G \| --tag T \| --query Q [--mock] [--verify] [--lang xx] [--save md\|html\|txt]` | 14 úloh (compare, timeline, glossary, outline, actions, faq, flashcards, quiz, translate, explain, contradictions, summarize, extract, synthesize); `--verify` označí vety, ktorých `[S#]` text nepodporuje |
| `chat [--group G] [--since DATE] [--until DATE] [--lang xx] [--fallback]` | viackolové otázky nad vašou knižnicou; odpovede sú citované, alebo povedia „vo vašich dokumentoch sa nenašlo“ |
| `tag add/rm/list/show`, `star [--off]`, `note` | vaša vlastná organizácia, zachovaná pri opätovnom indexovaní |
| `saved add/list/run/rm` | uložené vyhľadávania / inteligentné zbierky |
| `recent`, `related PATH` | čo ste nedávno otvárali; podobné dokumenty |
| `export [--saved NAME] --format md\|csv\|json\|zip` | zdieľajte skupinu, štítok alebo uložené vyhľadávanie s citáciami |
| `backup OUT [--index]`, `backup-check ZIP`, `restore ZIP` | záloha v jednom súbore s kontrolnými súčtami; skontrolujte ju; obnovte ju |
| `verify [--repair]` | skontrolujte index; s `--repair` ho znovu zostavte z vašich súborov |
| `stats`, `timeline` | čísla o vašej knižnici; dokumenty podľa mesiacov |
| `import PATH` | záložky `.html`, priečinok Obsidian, `.bib`, Pocket/Raindrop `.csv`, Evernote `.enex` |
| `feeds add/list/rm/poll`, `feeds opml-import/opml-export` | predplatné RSS/Atom uložené ako poznámky |
| `webwatch`, `history` | sledované webové stránky s rozdielom; voliteľná história prehliadania |
| `forget PATH… \| --list \| --undo PATH…` | Natrvalo odstráni súbory z knižnice (rovnako ako „Odstrániť vybrané“ na webovej stránke): samotné súbory sa nikdy neupravujú a opätovné indexovanie ich nevráti. `--list` ich zobrazí, `--undo` ich znovu pustí dnu. |
| `providers [--json]` | Vypíše chatovacie služby, ktoré môžete pripojiť (Ollama, LM Studio, Mistral, OpenAI, Gemini, Cohere, NVIDIA, Claude, Meta), a ktoré sú pripravené. Použite jednu s `--provider NAME[:MODEL]` pri `chat`, `task`, `summarize`…; cloudové potrebujú aj `--allow-cloud` a kľúč, pretože sa im odosielajú vaše pasáže. |
| `versus "QUESTION" [--providers mock,colibri,ollama:llama3.2,mistral:MODEL…] [--group G] [--lang xx] [--allow-cloud] [--json]` | Položí viacerým modelom rovnakú otázku nad tými istými pasážami a porovná ich: čas, dĺžku, citácie a koľko citácií vyzerá nepodložene, potom každú odpoveď. |
| `digest NAME [--every MIN] [--out FILE.md] [--summarize] [--all] [--mail-to ADDR [--sendmail]]` | Znovu spustí uložené vyhľadávanie a hlási iba dokumenty, ktoré sú nové od minulého razu; opakuje, pripája do súboru, zhrnie vašou lokálnou umelou inteligenciou alebo uloží e-mailový súbor do priečinka odchádzajúcej pošty. |
| `entities [--kind email\|url\|money\|date\|phone] [--group G] [--json]` | Každý e-mail, odkaz, peňažná suma, dátum a telefónne číslo, ktoré vaše dokumenty spomínajú, s dokumentmi, v ktorých sa vyskytujú. |
| `compare A B [--json]` | Porovná dva dokumenty vetu po vete: ako sú podobné a čo je iba v jednom z nich (A a B sú cesty alebo ich koncovky). |
| `conflicts [--group G] [--json]` | Dvojice viet v rôznych dokumentoch, ktoré sa zhodujú okrem čísla alebo dátumu (500 vs 550): kandidáti na kontrolu, nie verdikty. |
| `dupes [--group G] [--min 0.6] [--json]` | Nájde dokumenty, ktoré sú kópiami alebo takmer kópiami jeden druhého (exporty, koncepty, ten istý súbor uložený dvakrát), s mierou podobnosti a koľko z menšieho je vnútri druhého. |
| `chronology [--group G] [--limit N] [--json]` | Každá datovaná veta knižnice v časovom poradí s dokumentom, z ktorého pochádza (dátumy ako 2025-03-12, 12.03.2025 alebo 12/03/2025, deň prvý; alebo s názvom mesiaca v ktoromkoľvek z 8 jazykov: 12 March 2025, 12 martie 2025). Mesačný počet dokumentov je `timeline`. |
| `embed [--embed-model M] [--batch 32] [--limit N] [--reset] [--mock] [--json]` | Pripraví vyhľadávanie podľa významu: embedding model vášho lokálneho enginu premení každú pasáž na vektor uložený vo vlastnom indexe knižnice. Inkrementálne (iba nové alebo zmenené pasáže), s možnosťou pokračovania (`--limit`) a nič neopúšťa váš stroj. Potom `search --mode semantic` alebo `--mode hybrid` (slová a význam spojené) nájde texty, ktoré používajú iné slová než vaša otázka. |
| `eval FILE [--modes bm25,semantic,hybrid] [--json]` | Meria, ako dobre vyhľadávanie nájde to, čo očakávate. FILE má jednu otázku na riadok s očakávanými súbormi (`question<TAB>file1,file2`) alebo je JSON (`[{"q": "...", "expect": ["lease.txt"]}]`). Vypíše hit@1, hit@5, hit@10 a MRR pre každý režim a otázky, ktoré sa nenašli. |
| `topics [--json]` | Zoskupí dokumenty podľa toho, o čom sú (ich najcharakteristickejšie slová). |
| `dossier TERM [--json]` | Všetko, čo knižnica hovorí o mene alebo pojme: pasáže podľa dokumentu plus dátumy a sumy v nich nájdené. |
| `changes --since DATE [--json]` | Dokumenty zmenené od určitého dátumu (YYYY, YYYY-MM alebo YYYY-MM-DD), najnovšie prvé. |
| `factcheck FILE\|- [--json]` | Skontroluje váš text voči knižnici: každá veta je označená ako podložená, čiastočná, čísla sa líšia alebo nenájdená, s najlepším dôkazom. |
| `mcp [--url ENGINE] [--mock]` | Server MCP cez stdio, aby iné aplikácie s umelou inteligenciou mohli vo vašej knižnici vyhľadávať, čítať, pýtať sa, overovať fakty a vyhľadávať dosje (iba na čítanie). |

## Ako to do seba zapadá

Vrstva 0 — vaše priečinky (iba na čítanie) → RAG-fetch — index, vyhľadávanie, skupiny → RAG-CARTA — úlohy umelej inteligencie cez engine Colibrì.

## Často kladené otázky

**Čo znamená „lokálne“?**  
Všetko beží na vašom vlastnom počítači: stránka, vyhľadávací index aj model umelej inteligencie. Funguje to aj s odpojeným sieťovým káblom. Jedinou výnimkou je web-grab, ktorý sťahuje webové stránky, o ktoré požiadate.

**Posielajú sa moje údaje niekam?**  
Nie. Neexistuje cloud, účet, telemetria ani analytika. Jedinou prevádzkou, ktorá opúšťa váš stroj, sú webové stránky, ktoré web-grab výslovne požiadate stiahnuť. Podrobnosti sú v „Súkromie a bezpečnosť“.

**Colibrì nebeží. Môžem ho aj tak používať?**  
Áno. Knižnica a vyhľadávanie nikdy nepotrebujú model. Pri zhrnutí, vyťažení a syntéze označte **Offline režim (bez modelu)** (`--mock` v príkazovom riadku): dostanete jednoduchú odpoveď zostavenú z vašich súborov, s citáciami, ale bez skutočného formulovania umelou inteligenciou. Pre skutočné odpovede spustite engine Colibrì.

**Čo je Colibrì a potrebujem ho?**  
[Colibrì](https://github.com/JustVugg/colibri) je samostatný lokálny engine, ktorý spúšťa jazykový model. Potrebujete ho iba pre odpovede umelej inteligencie. Vyberte model, ktorého súbor je menší než vaša voľná RAM, a začnite s malým. Pozrite si vlastnú dokumentáciu Colibrì.

**Aké súbory dokáže čítať?**  
Text a poznámky (txt, md, rst, log, csv, json, yaml, html, rtf), súbory PDF, Word, OpenDocument, PowerPoint a Excel (docx, odt, pptx, xlsx), epub a so zapnutým OCR aj obrázky a skenované PDF. Tiež e-mail (eml, mbox), kalendáre a kontakty (ics, vcf), archívy zip, tar a tar.gz, tabuľky a prezentácie OpenDocument (ods, odp) a staré súbory doc, xls a ppt, keď je nainštalovaný antiword, catdoc alebo LibreOffice.

**A čo skeny a fotografie dokumentov?**  
Zapnite OCR (`--ocr` alebo `CARTACOLIBRI_OCR=1`). Potrebuje nainštalovaný `tesseract` na vašom počítači a `pdftoppm` pre skenované PDF. Stránka vám povie, keď tesseract chýba.

**Ako aktualizujem?**  
Prenosná verzia: stiahnite novší zip a rozbaľte ho. Zo zdrojov: `git pull`, potom `cargo build --release`. Vaše údaje v `~/.cartacolibri` zostanú tam, kde sú, a index sa obnoví sám, iba pre to, čo sa zmenilo.

**Ako odstránim všetko?**  
Odstráňte priečinok programu, potom odstráňte priečinok stavu `~/.cartacolibri` (alebo kamkoľvek ukazuje `CARTACOLIBRI_HOME`). To je všetko: vaše vlastné dokumenty sa nikdy neupravovali.

**Je niečo zvláštne na Windows alebo macOS?**  
Prenosný zip existuje pre oba, ale Linux je najlepšie otestovaný systém. Prehliadač web-grab sa v CI kompiluje pre Windows a macOS a nikdy tam nebol spustený ručne. Windows pre neho potrebuje runtime WebView2. Ak vás systém požiada o potvrdenie otvorenia stiahnutého programu, potvrďte iba vtedy, ak ste ho získali zo stránky projektu.

**Prečo „alpha“?**  
Pretože je mladý: jadro funguje a je otestované, ale nie na každom systéme, a automatické kontroly na GitHube zatiaľ nie sú overené. Očakávajte drsné hrany a dajte nám o nich vedieť.

**Dokáže vyhľadávať podľa významu, nielen podľa slov?**  
Áno, voliteľne. Raz spustite `cartacolibri embed`: embedding model vášho lokálneho enginu premení každú pasáž na čísla uložené vo vašom vlastnom súbore indexu (neskôr sa opakujú iba nové alebo zmenené pasáže). Potom `search --mode hybrid` (alebo `semantic`) nájde text, aj keď používa iné slová než vaša otázka. Vyžaduje embedding model v engine (pre Ollama: `ollama pull nomic-embed-text`). Bez neho vyhľadávanie podľa slov funguje presne ako predtým. `cartacolibri eval` meria, ako dobre každý režim nájde to, čo očakávate.

**Čo nedokáže?**  
Nemá agentov, ktorí konajú sami, žiadne webové vyhľadávanie, žiadne používateľské účty, žiadnu aplikáciu pre telefón a žiadnu synchronizáciu medzi počítačmi. Vyhľadávanie slov je presné, ale nástroje prehľadu (konflikty, duplikáty, chronológia, mená a čísla) používajú pravidlá slov a čísel, nie porozumenie: ukazujú na veci na kontrolu, nie sú verdiktmi. Odpovede sú také dobré, aký je model, ktorý lokálne spúšťate. 8 prekladov neskontrolovali rodení hovoriaci a projekt je alpha. Pošta vo formátoch .msg a .pst sa nečíta (exportujte ju do .eml alebo .mbox) a zvuk a video sa neprepisujú.

**Ako štítky, hviezdičky a poznámky prežijú opätovné indexovanie?**  
Nie sú uložené vo vyhľadávacom indexe. Žijú vo vlastnom malom súbore, `organize.json`, vo vašom priečinku `<home>`, viazané na cestu každého dokumentu. Takže **Aktualizovať index**, úplné opätovné indexovanie a dokonca **Kontrola/Oprava** (ktorá index znovu zostavuje) ich nechajú nedotknuté. Ak súbor premenujete alebo presuniete, počíta sa ako nový dokument, takže štítky zostanú pri starej ceste.

**Ako zálohovať a obnoviť?**  
Otvorte **Štatistiky** a stlačte **Stiahnuť zálohu** (označte políčko na zahrnutie indexu), alebo spustite `cartacolibri backup my.zip`. Je to jediný zip s kontrolnými súčtami, ktorý obsahuje vaše štítky, poznámky, skupiny, uložené vyhľadávania a importované poznámky, nikdy vaše pôvodné dokumenty. `cartacolibri backup-check my.zip` ho otestuje a `cartacolibri restore my.zip` všetko vráti. Uchovávajte zip niekde inde než na tomto počítači.

**Ako importujem záložky, Obsidian alebo Zotero?**  
Kliknite na **Prineste si veci dnu** v Knižnici, alebo spustite `cartacolibri import PATH`. Rozumie exportu záložiek prehliadača (`.html`), priečinku Obsidian vault, súboru Zotero/BibTeX `.bib`, súborom Pocket alebo Raindrop `.csv` a exportom Evernote `.enex`. Každá položka sa stane malou poznámkou vo vašej knižnici, ktorú môžete prehľadávať, označovať a citovať. Vaše originály sa iba čítajú.

**Ako fungujú kanály?**  
V **Prineste si veci dnu → Spravodajské kanály** vložte adresu RSS alebo Atom a stlačte **Odoberať**. Keď stlačíte **Skontrolovať teraz** (alebo spustíte `cartacolibri feeds poll`), nové položky sa uložia ako poznámky a indexujú, takže ich môžete prehľadávať a pýtať sa na ne. Nič nebeží samo na pozadí. Svoje odbery môžete prinášať dnu aj von ako OPML.

**Čo robí „overiť citácie“?**  
Keď umelá inteligencia odpovie, CartaColibri znovu prečíta každú vetu. Ak veta nemá citáciu `[S#]` alebo citovaný zdroj v skutočnosti neobsahuje, čo veta hovorí, označí sa `[unsupported]`. Je to rýchla poistka, nie záruka: pri všetkom dôležitom aj tak otvorte zdroj.

**Prečo bola webová stránka odmietnutá?**  
web-grab sťahuje iba verejné stránky. Adresy na vašom vlastnom stroji alebo súkromnej sieti (`localhost`, `192.168.x.x`, `10.x.x.x` a podobne) sa odmietajú, takže ho webová stránka nikdy nemôže oklamať, aby čítal vaše interné služby. Ak to naozaj chcete, napríklad pre vlastný intranet, spustite CartaColibri s `CARTACOLIBRI_GRAB_LOCAL=1`.

## Keď sa niečo pokazí

Najprv skúste `cartacolibri doctor`: skontroluje vaše nastavenie a povie, čo opraviť.

| Príznak | Pravdepodobná príčina | Čo robiť |
|---|---|---|
| `cartacolibri: command not found` | Priečinok programu nie je vo vašej PATH. | Spustite ho s úplnou cestou, napríklad `./target/release/cartacolibri`, alebo použite spúšťač z prenosného zipu. |
| Stránka sa neotvorí na `http://127.0.0.1:8765/` | Lokálna stránka nebeží, alebo je port obsadený. | Spustite `cartacolibri start`. Ak je port obsadený, spustite `cartacolibri serve --port 8766` a otvorte túto adresu. |
| Neviete, čo je zlé | Niečo v nastavení chýba. | Spustite `cartacolibri doctor`: skontroluje nastavenie a povie, čo opraviť. |
| Úlohy umelej inteligencie hlásia, že sa nedokážu spojiť s Colibrì | Engine Colibrì nebeží, alebo počúva na inej adrese (predvolene `http://127.0.0.1:8000`). | Spustite ho (`coli web --model ~/colibri-models/<model>`), alebo zadajte jeho adresu cez `--url`. Medzitým označte **Offline režim (bez modelu)**. |
| Nové súbory sa vo vyhľadávaní nezobrazujú | Index ich ešte nevidel. | Kliknite na **Aktualizovať index**, alebo spustite `cartacolibri index`. `cartacolibri watch` ho udržiava aktuálny automaticky. |
| Niektoré súbory sú uvedené pod „Preskočené súbory“ | Sú poškodené, chránené, nepodporované alebo sú to skeny. | Spustite `cartacolibri problems`, aby ste videli prečo. Pri skenoch zapnite OCR. |
| Skeny a obrázky nedávajú žiadny text | OCR je vypnuté, alebo `tesseract` nie je nainštalovaný. | Nainštalujte `tesseract` (a `pdftoppm` pre PDF) a pridajte `--ocr`, alebo nastavte `CARTACOLIBRI_OCR=1`. |
| Odpoveď hovorí NOT FOUND | Vybrané súbory to neobsahujú. To je zámer: nikdy neháda. | Skontrolujte, či je vybraná správna skupina, preformulujte otázku, alebo pridajte chýbajúce súbory do skupiny. |
| Prehliadač web-grab sa neotvorí | Chýba systémový komponent. | Linux: nainštalujte `libwebkit2gtk-4.1`. Windows: nainštalujte runtime WebView2. Medzitým `cartacolibri grab URL` funguje bez neho. |
| Váš vlastný skript dostane `403 missing X-Colibri-UI header` | Ide o bezpečnostnú kontrolu, nie chybu. | Posielajte hlavičku `X-Colibri-UI: 1` pri každom volaní na `/carta/*`. |
| Index vyzerá pokazený: čudné výsledky, chýbajúce súbory, chyba o databáze | Súbor indexu sa poškodil (napríklad pádom alebo plným diskom), alebo sa rozišiel s vašimi priečinkami. | Otvorte **Štatistiky**, stlačte **Skontrolovať index** a potom **Opraviť index**, alebo spustite `cartacolibri verify --repair`. Index sa znovu zostaví z vašich súborov; vaše štítky, poznámky a skupiny zostanú. |
| Súbor bol preskočený, pretože bol „príliš pomalý“ | Jeho čítanie trvalo dlhšie než časový limit (predvolene 120 sekúnd), zvyčajne obrovské alebo poškodené PDF alebo veľmi veľký sken. | Zvýšte limit, napríklad `CARTACOLIBRI_EXTRACT_TIMEOUT=600`, potom **Aktualizovať index**. Alebo súbor rozdeľte / znovu exportujte. Dôvod sa zobrazí pod „Preskočené súbory“. |
| „AI engine not running … (404)“ | Adresa ukazuje na niečo, čo nie je engine, alebo nie je načítaný žiadny model. | Otvorte ⚙, stlačte „Nájsť engine“ a vyberte adresu, ktorú uvedie; fungujú `…:8000` aj `…:8000/v1`. Uistite sa, že v Colibri Companion je načítaný model. |

## Slovník jednoduchými slovami

- **Index** — Katalóg slov vo vašich súboroch, uchovávaný, aby vyhľadávanie trvalo okamih namiesto opätovného čítania všetkého.
- **RAG** — „Retrieval-augmented generation“ (generovanie rozšírené o vyhľadávanie): najprv nájsť relevantné pasáže vo vašich súboroch, potom nechať umelú inteligenciu odpovedať iba z nich.
- **Citácia [S1]** — Značka ako [S1] alebo [S2] v odpovedi. Ukazuje na zdrojový súbor, z ktorého veta pochádza, aby ste si ju mohli overiť.
- **Skupina** — Pomenovaný zoznam súborov (projekt, téma), ktorý môžete znova a znova prehľadávať alebo sa na neho pýtať.
- **Gateway (brána)** — Malá webová adresa (predvolene `http://127.0.0.1:8000`), cez ktorú CartaColibri komunikuje s enginom Colibrì.
- **Snímka (snapshot)** — Uložená HTML kópia webovej stránky, vytvorená pri každom uložení cez web-grab, aby ste si ponechali, čo na nej ten deň stálo.
- **Sledovanie (watch)** — Dve veci: `cartacolibri watch` udržiava váš index aktuálny a `cartacolibri webwatch` znovu sťahuje stránky, ktoré sledujete, a ukazuje, čo sa zmenilo.

## Súkromie a bezpečnosť

- **Kde sa veci uchovávajú.** Všetko, čo CartaColibri zapisuje, žije v jednom priečinku, `<home>`: predvolene `~/.cartacolibri`, alebo priečinok v `CARTACOLIBRI_HOME`. Vnútri: `index.sqlite` (vyhľadávací index), `groups.json`, `library/uploads/` (súbory, ktoré nahráte), `outputs/` (výsledky, ktoré ste sa rozhodli uložiť), `snapshots/` a `web.json` (uložené webové stránky), `highlights.json`, `watch.json`, `settings.json` a `clip.token` (tajomstvo pre bookmarklet: nezdieľajte ho).
- **Vaše originály sú iba na čítanie.** CartaColibri číta vaše dokumenty a nikdy ich nemení, nepresúva ani neodstraňuje.
- **Stránka je iba lokálna.** Server počúva iba na `127.0.0.1`, takže sa k nemu nedostanú iné počítače vo vašej sieti. Odmieta aj požiadavky, ktorých adresa alebo pôvod nie je lokálny.
- **Hlavička `X-Colibri-UI`.** Každé volanie, ktoré stránka urobí na vlastný server, nesie túto hlavičku. Webová stránka, ktorú navštívite na inej karte, ju nemôže pridať, takže nemôže prinútiť váš prehliadač, aby za vašim chrbtom šťuchal do lokálnej aplikácie.
- **Nič neopúšťa `127.0.0.1` okrem stránok, ktoré požiadate stiahnuť.** Žiadna telemetria, žiadna analytika, žiadny cloud. web-grab sťahuje iba adresy, ktoré mu zadáte (a stránky, ktoré ste si zvolili sledovať). Ani prezentačná stránka nenačítava nič z iných serverov.
- **História je predvolene vypnutá.** História prehliadača web-grab existuje, iba ak ju zapnete (`cartacolibri history on`), zostáva na vašom disku a `cartacolibri history clear` ju vymaže.

## Úprimný stav

CartaColibri je softvér vo fáze **alpha** (verzia 0.2.0-alpha): funguje, ale očakávajte drsné hrany a uchovávajte zálohy všetkého dôležitého. Linux je najlepšie otestovaná platforma: prehliadač web-grab sa tam v CI samotestuje. Na **Windows a macOS** sa prehliadač v CI kompiluje, ale **nikdy nebol ručne spustený**. Automatické kontroly na GitHube (CI) prechádzajú na Linuxe, Windows aj macOS. Vaše dokumenty sú v každom prípade v bezpečí, pretože sa iba čítajú. Prenosné stiahnutia pre Linux, Windows a macOS sú na stránke **Releases** na GitHube (označené ako predbežné vydanie).

## Bezpečnosť

Našli ste zraniteľnosť? Nahláste ju prosím súkromne, ako je opísané v [SECURITY.md](SECURITY.md); prosím, neotvárajte najprv verejné hlásenie. Ako sa server bráni (iba loopback, hlavička `X-Colibri-UI`, žiadne súkromné adresy vo web-grab, originály iba na čítanie) je zapísané v [docs/threat-model.md](docs/threat-model.md).

## Licencia a poďakovanie

CartaColibri je vydaný pod **licenciou MIT**. Je to implementácia v Ruste v režime clean-room: s enginom [Colibrì](https://github.com/JustVugg/colibri) (JustVugg, Apache-2.0) komunikuje iba cez jeho verejnú HTTP bránu a neobsahuje nič z jeho kódu. Vrstva indexu a vyhľadávania sleduje správanie opísané vo verejnej príručke DocFetcher; nepoužíva sa žiadny kód DocFetcher. Prehliadač web-grab je postavený na vlastnom webview operačného systému a neobsahuje kód Falkon.

**Alexandru-Ionuț Chiuță** · **Alexandru Dumbrava** (spoluautor)

## Ďalšie

[Úplná dokumentácia](docs/cartacolibri.md) · [Engine Colibrì](https://github.com/JustVugg/colibri) · [Prispievanie](CONTRIBUTING.md) · [📄 Ilustrovaný PDF návod](docs/cartacolibri/CartaColibri-Tutorial.en.pdf)

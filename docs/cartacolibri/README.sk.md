<p align="center"><img src="../../assets/cartacolibri-logo.png" width="320" alt="CartaColibri — Local AI Library"></p>

<p align="center"><b>Tvoje dokumenty, vyhľadateľné a vysvetlené — 100 % lokálne.</b></p>

<p align="center"><a href="README.en.md">English</a> · <a href="README.ro.md">Română</a> · <a href="README.fr.md">Français</a> · <a href="README.it.md">Italiano</a> · <a href="README.es.md">Español</a> · <a href="README.pt.md">Português</a> · <a href="README.de.md">Deutsch</a> · <a href="README.hu.md">Magyar</a> · <a href="README.uk.md">Українська</a> · <a href="README.tr.md">Türkçe</a> · <a href="README.crh.md">Qırımtatarca</a> · <a href="README.ru.md">Русский</a> · <a href="README.sr.md">Српски</a> · <b>Slovenčina</b> · <a href="README.bg.md">Български</a> · <a href="README.hr.md">Hrvatski</a> · <a href="README.el.md">Ελληνικά</a> · <a href="README.yi.md">ייִדיש</a> · <a href="README.cs.md">Čeština</a> · <a href="README.pl.md">Polski</a> · <a href="README.hy.md">Հայերեն</a> · <a href="README.rue.md">Русиньскый</a> · <a href="README.sq.md">Shqip</a> · <a href="README.mk.md">Македонски</a> · <a href="README.rmy.md">Romani (Vlax)</a> · <a href="README.eo.md">Esperanto</a> · <a href="README.la.md">Latina</a></p>

CartaColibri je lokálna AI knižnica postavená na engine Colibrì. Zaindexuje priečinky, ktoré si vyberieš, umožní ti v nich vyhľadávať bleskovo a potom požiada lokálny jazykový model, aby zhrnul, vytiahol údaje alebo syntetizoval skupiny tvojich súborov — vždy s uvedením zdrojového súboru. Nič neopúšťa tvoj počítač a tvoje originály sa nikdy nemenia.

## Tvojich prvých 5 minút

Netreba žiadne skúsenosti. Tri kroky a vyhľadáš a zhrnieš svoje vlastné súbory.

1. **Spusti ho.** Rozbaľ prenosný zip a spusti spúšťač, alebo napíš `cartacolibri start` do terminálu. Prehliadač zobrazí lokálnu stránku `http://127.0.0.1:8765/`.
2. **Pridaj priečinok.** Na stránke otvor **Knižnica**, napíš cestu k priečinku, napríklad `~/Documents`, a klikni na **Pridať priečinok**. Prvé indexovanie veľkého priečinka môže trvať niekoľko minút. Tvoje súbory sa iba čítajú, nikdy nemenia.
3. **Hľadaj, potom sa pýtaj.** Otvor **RAG-fetch**, vyhľadaj slovo, zaškrtni niekoľko súborov a vytvor skupinu. Potom otvor **RAG-CARTA**, vyber **Zhrnúť** a klikni na **Spustiť**. Ešte nemáš nainštalovaný model AI? Zaškrtni **Režim offline (bez modelu)** a skús to aj tak.

Uprednostňuješ terminál? Rovnaké tri kroky:

```bash
cartacolibri start                 # step 1 - leave this window open (use a second one for the rest)
cartacolibri add ~/Documents       # step 2
cartacolibri group set Demo ~/Documents
cartacolibri summarize "main points" --group Demo --mock   # step 3 - --mock = no AI model needed
```

## Čo robí

- **Knižnica** — každý lokálny dokument s jeho umiestnením; pridávaj alebo odstraňuj priečinky, nahrávaj súbory, prezeraj ich, voliteľne ulož text z OCR.
- **RAG-fetch** — inkrementálny fulltextový index v štýle DocFetcher (slová, „frázy“, prefix*, AND/OR/NOT, filtre podľa typu, veľkosti, umiestnenia) a opakovane použiteľné **skupiny** súborov.
- **RAG-CARTA** — tri lokálne úlohy nad skupinou: **zhrnúť**, **vytiahnuť** (tabuľka alebo JSON, „NOT FOUND“ namiesto dohadov), **syntetizovať** (témy, spoločné body, rozpory). Každá odpoveď cituje [S1], [S2]… a uvádza svoje zdroje.
- **Súkromie od základu** — žiadny cloud, žiadna telemetria; originály sa iba čítajú. 27 jazykov: EN, RO, FR, IT, ES, PT, DE, HU, UK, TR, CRH, RU, SR, SK, BG, HR, EL, YI, CS, PL, HY, RUE, SQ, MK, RMY, EO, LA.
- **web-grab** — malý prehliadač v Ruste (clean-room) s kartami, ktorý pozná tvoju knižnicu: odznak, keď je stránka už uložená (a keď sa zmenila), súvisiace dokumenty počas prehliadania, uloženie jedným klikom, otázky tvojmu lokálnemu Colibrì o stránke — alebo naprieč všetkými otvorenými kartami, s citáciami. Príkaz a bookmarklet pokrývajú iné prehliadače. Ďalej: 🖍 zvýraznenia uložené so stránkou, 👁 sledované stránky s rozdielom toho, čo sa zmenilo (`cartacolibri webwatch`), HTML snímka každého uloženia, voliteľná prehľadávateľná história (`cartacolibri history on`), 🗂📝📊 zhrnutie alebo vytiahnutie údajov naprieč kartami a `?question` v adresnom riadku na otázku celej tvojej knižnici.

## Pokročilé funkcie

- **Find** — a live progress bar while indexing; “did you mean…?” for typos, with suggestion chips when nothing matches; duplicates listed, and a plain reason for every skipped file. Filtre píš priamo do poľa (`ext:pdf`, `path:`, `size:>1mb`, dátumy `after:`/`before:`, regulárne výrazy `re:`), zaškrtni **Inteligentné vyhľadávanie** na pridanie súvisiacich slov a pozri, koľko zásahov má každý typ súboru.
- **Organizuj** — štítky, hviezdička a súkromná poznámka pri každom dokumente; prežijú opätovné indexovanie. Pozri si súvisiace dokumenty, čo sa otvára nedávno a najčastejšie, a ukladaj vyhľadávania ako inteligentné kolekcie.
- **14 úloh** — porovnať, časová os, slovník pojmov, osnova, akčné body, otázky a odpovede, kartičky, kvíz, preložiť, vysvetliť, rozpory, plus zhrnúť, vytiahnuť a syntetizovať. Zaškrtni **overiť citácie** na označenie viet, ktoré zdroje nepodporujú, a vyber jazyk odpovede.
- **Chat** — ask follow-up questions across your whole library or one group. Answers cite their sources, or honestly say “not found in your documents” instead of guessing. Každá odpoveď ukazuje skóre **Podloženie** a označuje vety alebo čísla, ktoré zdroje nepodporujú. Zaškrtni „Každá otázka osobitne“, aby chat nemal pamäť, alebo obmedz dokumenty na časové obdobie.
- **Zdieľaj a chráň** — exportuj skupinu, štítok alebo vyhľadávanie ako Markdown, CSV, JSON alebo zip, s citáciami; pohľad Štatistiky s grafmi a časovou osou; jednosúborová Záloha s kontrolnými súčtami; Skontrolovať/Opraviť pre index.
- **Pridať obsah** — importuj záložky prehliadača, priečinok Obsidian, Zotero/BibTeX, CSV z Pocket/Raindrop alebo exporty Evernote a sleduj kanály RSS/Atom (OPML dnu aj von): stanú sa z nich vyhľadateľné poznámky. Indexuje sa aj e-mail, kalendár, titulky a notebooky.
- **Analýza** — “Konflikty” (rovnaká veta, iné číslo alebo dátum), “Mapa tém” (bubliny), “Čo je nové” od určitého dátumu, “Porovnať 2” dokumenty, “Mená a čísla” (e-maily, odkazy, sumy, dátumy, telefóny), “Dosier” k menu a “Overenie faktov v mojom texte” oproti tvojej knižnici.
- **Automatizuj a prepájaj** — `digest` znova spustí uložené vyhľadávanie a ohlási iba to, čo je nové (opakovanie, pripojenie do súboru, zhrnutie alebo uloženie e-mailového súboru); `mcp` umožňuje iným AI aplikáciám vyhľadávať, čítať, pýtať sa, overovať fakty a vyhľadávať dosiere v tvojej knižnici, iba na čítanie.
- **Kópie a dátumy** — “Duplikáty” (dokumenty, ktoré sú kópiami alebo takmer kópiami, s mierou podobnosti) a “Chronológia” (každá datovaná veta v časovom poradí).
- **Ďalšie analýzy** — skúška knižnice, čo chýba, rebrík odpovedí, nočná zmena, potvrdenky, stále otázky, diablov advokát, hľadanie vo všetkých jazykoch, opravy rukopisu a požičiavanie medzi knižnicami; k tomu niť každého dokumentu a „Ukázať na strane“ pre pasáže citované zo skenov.

## Nové v 0.2.0-alpha.15

- **Skúška knižnice** — CartaColibri sa teraz sama známkuje na tvojich dokumentoch. `cartacolibri exam` (alebo „Ďalšie analýzy“ → „Skúška knižnice“) vytvorí otázky z viet tvojich vlastných súborov, takže je známe, ktorý dokument sa má vrátiť, a povie ti, ako často ho každý režim vyhľadávania nájde, so známkou od 1 do 10 a s radou. Meria vyhľadávanie; neposudzuje, či je formulácia modelu pravdivá.
- **Čo chýba** — `gaps` vypíše, bez akejkoľvek AI, čo tvoja knižnica nemá: dokumenty, ktoré sú spomenuté, ale chýbajú („Príloha 3“, „nr. 412/2025“), diery v číslovaných názvoch súborov (inv-101, inv-102, inv-104 → chýba 103) a mesiace bez dokumentu v inak pravidelnom toku.
- **Rebrík odpovedí** — Otázka teraz stúpa len tak vysoko, ako musí. `ladder` odpovie najprv offline, okamžite, bez modelu; model sa pýta až vtedy, keď táto odpoveď otázku nepokrýva. Vidíš, ktorá priečka odpovedala a ako dlho každá trvala.
- **Nočná zmena** — `night run` vytvorí kartu pre každý nový dokument, kým počítač nepotrebuješ: zhrnutie, otázky, na ktoré odpovedá, dátumy, sumy a kontakty. Cez deň `night ask` (alebo „Nočná zmena“ na stránke) odpovedá z kariet okamžite a pomalý model je potrebný len na to, čo karty nepokrývajú.
- **Potvrdenky k odpovediam** — Každú odpoveď možno uložiť ako potvrdenku: otázka, citované pasáže a kontrolný súčet SHA-256 každého zdrojového súboru. `receipt check` povie každému, kto má rovnaké súbory — bez AI a bez knižnice — či sú súbory nezmenené a či každá pasáž naozaj stojí vo svojom súbore. Potvrdenka ukazuje, že odpoveď zodpovedá určitým súborom; nie je to podpis a nedokazuje, kto ju vytvoril.
- **Stále otázky** — Ulož otázku, nie vyhľadávanie. `standing run` na ňu odpovie znova, keď pribudnú nové dokumenty, a oznámi len to, čo sa v odpovedi zmenilo: vety, ktoré sú nové, tie, ktoré zmizli, a dokumenty, ktoré sú medzi jej zdrojmi nové.
- **Diablov advokát** — Napíš tvrdenie a `devil` vypíše, čo ho v tvojej knižnici podporuje a čo hovorí proti nemu — veta o tej istej veci s iným číslom alebo so záporom — a koľko nezávislých dokumentov má každá strana. Nepoužíva sa žiadny model. Je to zoznam miest na prečítanie, nie verdikt.
- **Pýtaj sa v jednom jazyku, nájdi vo všetkých** — `xsearch` preloží tvoju otázku tvojím vlastným motorom do jazykov, v ktorých sú napísané tvoje dokumenty, a prehľadá každú verziu; pri každom výsledku je uvedené, ktorý jazyk ho našiel, a pasáže zostávajú v origináli. Preklady môžeš zadať aj ručne (`--tr`), takže to funguje aj bez motora.
- **Citácie na milimeter** — Pri pasáži citovanej zo skenu alebo fotografie nakreslí „Ukázať na strane“ na obrázok obdĺžniky presne tam, kde pasáž stojí; pri PDF s textovou vrstvou uvedie stranu. V príkazovom riadku: `locate`. Obrázky potrebujú tesseract, súbory PDF potrebujú poppler.
- **Tvoj rukopis, naučený z opráv** — Keď bolo rukou písané slovo prečítané nesprávne, zaznamenaj to pomocou `hand correct WRONG RIGHT` (alebo „Opravy rukopisu“). Správnu podobu slova dostane model pre ďalšie strany toho istého pisateľa a rovnaké chybné čítanie sa potom opraví. Každý pisateľ môže mať vlastný profil. Nič sa netrénuje a nič neopúšťa počítač.
- **Niť dokumentu** — `trail PATH` (alebo „Niť dokumentu“ v prehliadači dokumentov) ukáže, ako sa dokument dostal dnu a čo sa s ním odvtedy stalo: nahraný, uložený z webu, prišiel z LegatorOCR, indexovaný, premenovaný, citovaný v odpovedi. Kroky, ktoré sú len odvodené z umiestnenia alebo názvu súboru, sú označené ako odhady.
- **Požičiavanie medzi knižnicami** — Pomocou `lend serve` môže iná CartaColibri v tvojej sieti položiť tvojej knižnici otázku cez `borrow`. Tvoja knižnica vyhľadá pasáže a tie čakajú na teba; odovzdajú sa len tie, ktoré schváliš — názov súboru a text, nikdy nie súbor ani cesta k priečinku. Je to vypnuté, kým to nespustíš, vyžaduje tvoj token a používa obyčajné HTTP: používaj to v sieti, ktorej dôveruješ.

## Nové v 0.2.0-alpha.3 až alpha.14

- **Filtre priamo vo vyhľadávacom poli** — Napíš `ext:pdf`, `path:contracts`, `size:>1mb`, `after:2025-01`, `before:2025-06-30` alebo `re:INV-\d+` (regulárny výraz) vedľa svojich slov a výsledky sa zúžia. Fungujú na webovej stránke, v príkazovom riadku aj cez API.
- **Inteligentné vyhľadávanie** — Zaškrtni „Inteligentné vyhľadávanie“ a tvoja lokálna AI pridá niekoľko synoným a súvisiacich slov (ako obyčajné OR, takže presné zhody sa stále radia na prvé miesta). Pridané slová sa zobrazia pod poľom. Ak nebeží žiadny engine, jednoducho dostaneš bežné vyhľadávanie.
- **Chat s jednou otázkou** — Zaškrtni „Každá otázka osobitne“ a chat zabudne predchádzajúce otázky: každá odpoveď vychádza iba z tvojich dokumentov, spolu s jej zdrojmi.
- **Server MCP pre iné AI aplikácie** — `cartacolibri mcp` umožňuje iným AI aplikáciám prehľadávať tvoju knižnicu, čítať dokument a klásť na jeho tému otázky cez Model Context Protocol. Je iba na čítanie, beží na tvojom počítači a dosiahne iba dokumenty, ktoré vrátilo vyhľadávanie.
- **Prehľad noviniek** — `cartacolibri digest NAME` znova spustí uložené vyhľadávanie a ohlási iba dokumenty, ktoré pribudli od minulého razu. Pridaj `--every 60` na opakovanie každú hodinu, `--out report.md` na pripojenie do súboru a `--summarize` na krátke zhrnutie od tvojej lokálnej AI.
- **Vedz, nakoľko môžeš odpovedi dôverovať** — Každá odpoveď v chate teraz zobrazuje skóre „Podloženie“: koľko z každej vety sa skutočne nachádza v zdrojoch, ktoré cituje, spolu s vetami, ktoré treba ešte skontrolovať, a číslami, ktoré sa nenachádzajú v žiadnom zdroji.
- **Porovnaj dva dokumenty a pozri si každé meno a číslo** — Zaškrtni dva dokumenty a stlač „Porovnať 2“ a zobrazí sa veta po vete, čím sa dve verzie líšia. „Mená a čísla“ vypíše každý e-mail, odkaz, peňažnú sumu, dátum a telefónne číslo v celej tvojej knižnici a kde sa nachádza. V príkazovom riadku: `compare` a `entities`.
- **Odhaľ rozpory, pozri si mapu tém, sleduj, čo sa zmenilo** — „Konflikty“ vypíše vety v rôznych dokumentoch, ktoré sa zhodujú okrem čísla alebo dátumu (500 vs 550). „Mapa tém“ zoskupí tvoje dokumenty podľa toho, o čom sú. „Čo je nové“ vypíše, čo sa zmenilo od určitého dátumu. V príkazovom riadku: `conflicts`, `topics`, `changes --since`.
- **Over fakty vo vlastnom texte oproti svojej knižnici** — Vlož koncept do „Overenie faktov v mojom texte“ a každá veta sa označí ako podložená, čiastočne podložená, čísla sa líšia alebo nenájdená, spolu s najlepším dôkazom z tvojich dokumentov. „Dosier“ zhromaždí všetko, čo tvoja knižnica hovorí o mene alebo pojme, s jeho dátumami a sumami. Iné AI aplikácie získajú oboje cez server MCP.
- **Pýtaj sa na časové obdobie a dostávaj prehľady ako e-mailový súbor** — V chate vyber „Dokumenty od … do …“ a odpoveď vychádza iba z dokumentov zmenených v tom období (CLI: `chat --since --until`). Mapa tém je teraz obrázok z bublín, na ktoré môžeš klikať. `digest --mail-to you@example.org` uloží každú správu aj ako e-mailový súbor do priečinka outbox; pridaj `--sendmail`, aby ho prevzal poštový program tvojho počítača. Nič iné neopúšťa tvoj počítač.
- **Pripoj známe chatové služby a porovnaj ich** — `cartacolibri providers` vypíše Ollama, LM Studio, openset-llm, Locally Uncensored, Mistral, OpenAI, Gemini, Cohere, NVIDIA, Claude a Meta; `--provider NAME:MODEL` použije jednu z nich v chate a úlohách a `versus` položí viacerým tú istú otázku nad tými istými pasážami. Cloudové služby potrebujú `--allow-cloud` a kľúč, pretože sa do nich posielajú tvoje pasáže.
- **História chatu a tlačidlo do prehliadača web-grab** — Pod chatom je teraz zoznam tvojich minulých konverzácií: môžeš ich vyhľadávať, jednu otvoriť, prečítať si ju a pokračovať od miesta, kde sa skončila, vymazať jednu alebo všetky. Ukladajú sa iba v tvojom prehliadači. V sekcii „Pridať obsah“ nové tlačidlo otvorí prehliadač web-grab nad tou istou knižnicou. Celú históriu môžeš uložiť aj ako jeden súbor a naspäť ju importovať; je to ten istý otvorený formát, ktorý používa Colibri Companion ([docs/CHAT-HISTORY.sk.md](../CHAT-HISTORY.sk.md)).
- **OCR cez LegatorOCR, „Odstrániť vybrané“, čitateľné dôvody preskočenia** — Skeny a fotografie sa teraz dajú čítať cez LegatorOCR, ten istý program, ktorý používa Colibri Companion (tesseract stále funguje). Nové tlačidlo „Odstrániť vybrané“, `cartacolibri forget` a ✕ pri preskočených súboroch ich natrvalo odstránia z knižnice bez dotyku samotných súborov. Dôvody, prečo bol súbor preskočený, sa teraz zobrazujú v tvojom jazyku a limit veľkosti 80 MB sa dá zvýšiť pomocou CARTACOLIBRI_MAX_FILE_MB.
- **Nájdi kópie a čítaj svoju knižnicu ako časovú os** — „Duplikáty“ vypíše dokumenty, ktoré sú navzájom kópiami alebo takmer kópiami, s mierou ich podobnosti. „Chronológia“ zoradí každú datovanú vetu tvojej knižnice v časovom poradí, s dokumentom, z ktorého pochádza. V príkazovom riadku: `dupes`, `chronology`.
- **Vyhľadávanie podľa významu, meranie vyhľadávania, viac formátov** — `embed` pripraví vyhľadávanie podľa významu pomocou embedding modelu tvojho lokálneho enginu; `search --mode hybrid` potom nájde texty, ktoré používajú iné slová než tvoja otázka, a `eval` meria, ako dobre každý režim nájde to, čo očakávaš. Nové formáty: tar a tar.gz, tabuľky a prezentácie OpenDocument, súbory Office s makrami a staré doc, xls a ppt cez antiword, catdoc alebo LibreOffice. Nástroje pre celú knižnicu (mená a čísla, kópie, konflikty, témy) sa zrýchlili z minút na menej než sekundu pri 20 000 dokumentoch a filtre teraz vidia celú knižnicu.
- **Tlačidlá, ktoré hovoria pravdu, a koniec 10-minútového limitu** — „Otvoriť prehliadač web-grab“ teraz overí, že sa prehliadač naozaj otvoril, a ak nie, zobrazí dôvod, ktorý uviedol. Nové tlačidlo „Otvoriť LegatorOCR“ vedľa možností OCR otvorí okno LegatorOCR. Dlhú úlohu alebo chat (veľký model na veľkej skupine môže trvať mnoho minút) už stránka nezastaví po 10 minútach správou „The operation was aborted“: rozhoduje iba vlastný limit enginu a časovač ukazuje, ako dlho už beží.
- **LegatorOCR nájde svoju cestu a číta celé široké skeny** — CartaColibri teraz hľadá LegatorOCR vedľa seba, v priečinku `App` a v priečinkoch rozbaleného stiahnutého balíka a všimne si kópiu, ktorú pridáš, bez reštartu. Široké skeny JPG sa už nerežú na dve časti, takže sa nestrácajú riadky, a skenované PDF sa čítajú cez OCR, aj keď je nainštalovaný poppler. „Otvoriť LegatorOCR“ tiež vytvorí priečinok `from-legatorocr`, ktorý patrí k tvojej knižnici: ulož tam PDF alebo text a pri ďalšom indexovaní sa pripojí ku knižnici.
- **Ukladaj z LegatorOCR priamo do svojej knižnice** — Keď sa LegatorOCR otvorí z CartaColibri, jeho ponuka Súbor teraz ponúka „Uložiť PDF do knižnice CartaColibri“. PDF sa uloží do priečinka `from-legatorocr` tvojej knižnice bez dialógu súboru (ak názov už existuje, dostane -2, -3, … aby sa nič neprepísalo) a zaindexuje sa spolu s ostatnými. Vyžaduje to zostavenie LegatorOCR, ktoré obsahuje novú položku ponuky; staršie fungujú ďalej, len do toho priečinka ukladáš ručne.
- **Zoraď knižnicu a výsledky podľa ľubovoľného stĺpca** — Klikni na hlavičku stĺpca v zozname knižnice alebo vo výsledkoch vyhľadávania a zoradí sa: názov od A po Z, typ, veľkosť (najväčšie prvé) alebo umiestnenie. Druhé kliknutie obráti poradie, tretie obnoví pôvodné poradie (pri výsledkoch: podľa relevantnosti). Šípka v hlavičke ukazuje smer, hlavičky fungujú s klávesnicou (Tab, potom Enter alebo Space) a čítačky obrazovky poradie oznamujú.
- **Čo LegatorOCR uloží, sa do knižnice pripojí samo a dokumenty môžeš premenovať** — Súbory uložené LegatorOCR do priečinka `from-legatorocr` knižnice sa teraz preberajú automaticky: do niekoľkých sekúnd po dokončení súboru sa zaindexuje a objaví sa v zozname a správa povie, koľko ich pribudlo. Netreba stláčať „Aktualizovať index“. Nové tlačidlo Premenovať vedľa tlačidla Odstrániť vybrané premenuje samotný súbor v jeho vlastnom priečinku (prípona sa zachová, už obsadený názov sa odmietne) a záznam v knižnici aj každá skupina, ktorá ho uvádza, ho nasledujú, takže sa nič neindexuje znova.
- **Čítaj ručne písané listy a ponechaj iba udalosti** — Zapni „Čítať rukopis“ (v bočnom paneli, alebo `--handwriting`, alebo `CARTACOLIBRI_HANDWRITING=1`) a fotografie alebo skeny ručne písaných listov sa odošlú tvojmu vlastnému AI enginu, ktorý sa na obrázok pozrie a text zapíše; tento text sa zaindexuje a dá sa v ňom vyhľadávať ako v každom dokumente. Ak model nevidí obrázky, použije sa bežné OCR. Nová úloha, Listy: iba udalosti (`cartacolibri task letters`), potom napíše zhrnutie, ktoré ponechá iba to, čo sa stalo — kto, čo, kedy, kde — a vynechá pozdravy, pocity a názory; slovo, ktoré model nedokázal prečítať, zostane [illegible] a nikdy sa neuhádne. Model je prvý, ktorý tvoj engine uvádza, alebo `COLI_VISION_MODEL`. Aby sa čítalo čo najlepšie, obrázok sa najprv vyrovná a jeho tiene sa zjednotia, vysoké strany sa narežú na prekrývajúce sa pásy, každá strana sa číta dvakrát (vylepšená a obyčajná) a obe čítania sa porovnajú slovo po slove; pochybné slová sa označia [?slovo] a mená, čísla a dátumy sa nikdy neuhádnu. Najlepší model s videním, ktorý tvoj engine uvádza, sa zvolí sám, zoznam mien a miest v `handwriting-words.txt` (jedno na riadok, v dátovom priečinku CartaColibri) pomáha modelu správne ich písať, `COLI_HANDWRITING_LANG` mu povie jazyk a každé čítanie sa uchová, takže sa strana nikdy nečíta dvakrát. Fungujú aj obrázky TIFF a BMP a `COLI_HANDWRITING_QUALITY=fast` vymieňa dôkladnosť za rýchlosť. Obrázky idú iba do enginu na tomto počítači alebo v tvojej lokálnej sieti (kdekoľvek inde vyžaduje `COLI_ALLOW_CLOUD=1`), prázdna strana sa modelu nikdy neposiela a strana, ktorá zlyhá v polovici, pokračuje tam, kde sa zastavila.
- **Rukopis: šikmé, obrátené a linajkové strany sa čítajú lepšie** — Strana odfotografovaná našikmo sa najprv vyrovná, linajky zošita sa odstránia a stôl a prázdne okraje sa orežú, takže písmo vyplní obrázok. Ak prvý pás nevyzerá ako jazyk, strana sa vyskúša otočená o štvrtinu, polovicu a tri štvrtiny otáčky a zachová sa najlepšia poloha: fotografia nasnímaná zboku alebo sken vložený hore nohami sa už nevráti ako nezmysel. Vysoké strany sa režú medzi riadkami textu, nikdy cez riadok, a čítania každého pásu sa porovnávajú samostatne, takže dlhá strana sa kontroluje riadok po riadku. Mená z `handwriting-words.txt` sa vrátia do tvojho pravopisu, keď ich čítanie zapísalo bez diakritiky alebo s jedným nesprávnym písmenom, rumunské ș a ț vždy vyjdú s čiarkou (nikdy s cédillou), táranie modelu, nekonečné opakovanie a neviditeľné znaky sa odstránia a prompt teraz pozná písmo a starý pravopis jazyka (Kurrent pre nemčinu, staršia rumunčina). Na najdôkladnejšie čítanie nastav `COLI_HANDWRITING_QUALITY=max`: tretie, vysokokontrastné čítanie, každé z troch vykonané iným spôsobom (písmeno po písmene, najprv číslice a dátumy) a hlasovanie.
- **Bočné tlačidlá pre LegatorOCR, históriu chatu a zálohu knižnice; rýchlejšie pri veľkých knižniciach** — Tri nové tlačidlá v bočnom paneli: „Otvoriť LegatorOCR“ (presunuté tam z panela knižnice), „História chatu“ (otvorí chat pri tvojich predchádzajúcich rozhovoroch) a „Záloha knižnice“. Okno zálohy stiahne zálohu a teraz ju vie aj vrátiť: vyber zip, hneď sa skontroluje a obnoví sa pri ďalšom spustení CartaColibri; dovtedy môžeš obnovenie zrušiť. Knižnica s tisíckami dokumentov sa otvára rýchlejšie: zoznam vytvorí prvých 300 riadkov a ďalšie pridáva pri posúvaní, a dva obrázky stránky sú oveľa menšie.

## Novinky vo verzii 0.2.0-alpha.2

- **Adresa enginu jednoducho funguje** — `http://127.0.0.1:8000` aj `http://127.0.0.1:8000/v1` sú v poriadku. CartaColibri číta zoznam modelov z `/v1/models`, načítaný model si vyberie sám a už nepotrebuje stránku `/health`. Tým sa opravuje správa „AI engine nebeží (404)“.
- **Nájde tvoju AI sám** — CartaColibri hľadá bežiaci engine na tomto počítači: vlastné nastavenia Colibri Companion, súbor na zisťovanie, potom obvyklé lokálne porty (8000, 8080, 11434, 1234, 8001, 5000). Skúšajú sa iba adresy loopback. Otvor ⚙ a uvidíš, čo sa našlo, alebo stlač „Spustiť Colibri Companion“.
- **Stav a rýchlosť naživo** — Hlavička ukazuje bežiaci model a či bol nájdený automaticky, obnovuje sa každých pár sekúnd. Pod každou odpoveďou vidíš použité tokeny a rýchlosť; pri menej než 3 tokenoch/s dostaneš tip vybrať menší model. Požiadavky idú do enginu po jednej.
- **Webové stránky z dialógu na pridávanie** — V sekcii „Pridať obsah“ ustúpili spravodajské kanály nástroju web-grab: vlož adresu a ulož stránku ako jeden samostatný súbor HTML alebo MHTML do svojej knižnice. Kanály tam stále sú, zbalené.
- **Tri tlačidlá v prehliadači web-grab** — „Uložiť do priečinka“ uchová textovú kópiu vo tvojej knižnici, „Stiahnuť HTML webu“ uloží stránku (Shift+klik pre MHTML), „PDF“ ju vytlačí do PDF. PDF je na Linuxe tiché; vo Windowse a macOS sa otvorí dialóg tlače a ty vyberieš „Uložiť ako PDF“.
- **Uložené stránky sú vyhľadateľné** — Súbory `.mhtml` a `.html` sa indexujú so správnou znakovou sadou, takže uloženú stránku nájdeš ako každý dokument. Časti stránky, ktoré sídlia na súkromných adresách, sa nikdy nesťahujú ani nelinkujú.

## Rýchly štart

Zostav ho (alebo si stiahni prenosný zip) a spusti lokálnu stránku. Pre úlohy s AI spusti aj engine Colibrì s modelom, ktorý sa zmestí do tvojej RAM (pozri jeho dokumentáciu):

```bash
git clone https://github.com/chiuta/CartaColibri
cd CartaColibri
cargo build --release                       # Rust 1.90+, or use the portable zip
./target/release/cartacolibri serve         # then open http://127.0.0.1:8765/
coli web --model ~/colibri-models/<model>   # Colibrì engine, only for the AI tasks
```

Alebo použi príkazový riadok, na vyskúšanie netreba žiadny model (`--mock` je offline záloha):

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
| `start [--folder F] [--port N] [--no-open] [--no-serve]` | Sprievodný štart: vyber priečinok, zaindexuj ho, otvor webovú stránku. |
| `doctor` | Skontroluje engine, OCR, nástroje PDF, disk a port a vypíše presnú opravu pre každý problém. |
| `add FOLDER`, `remove FOLDER`, `folders`, `index [FOLDER]`, `problems` | Zaregistruje alebo zabudne priečinok (súbory sa nikdy nemenia), vypíše priečinky, znova zaindexuje a vypíše súbory, ktoré sa nepodarilo prečítať. |
| `watch [--interval S]` | Udržiava index aktuálny: každých S sekúnd znova prehľadá priečinky. |
| `search QUERY [--ext pdf,txt] [--min-kb N] [--max-kb N] [--path P] [--group G] [--mode bm25\|semantic\|hybrid] [--json]` | Vyhľadáva v knižnici. Slová, „frázy“, prefix*, AND/OR/NOT a filtre priamo v dopyte: `ext:pdf` `path:contracts` `size:>1mb` `after:2025-01` `before:2025-06-30` `re:INV-\d+`. |
| `list [--group G] [--json]`, `group set/list/show/rm/from-search` | Vypíše dokumenty; skupiny sú pomenované množiny dokumentov, v ktorých môžeš vyhľadávať alebo sa na ne pýtať. |
| `summarize`, `extract`, `synthesize` (same options as `task`, with `--fields`) | Skratky pre tri hlavné úlohy: zhrnúť každý dokument, vytiahnuť polia alebo spojiť niekoľko dokumentov do jednej odpovede. |
| `grab URL`, `bookmarklet` | Uloží webovú stránku do knižnice (HTML, MHTML alebo PDF); bookmarklet to urobí z ľubovoľného prehliadača. |
| `serve [--port N] [--url ENGINE]` | Spustí webovú stránku na tomto počítači (http://127.0.0.1:PORT). |
| `completions bash\|zsh\|fish\|powershell`, `import-json FILE` | Vypíše skript na dopĺňanie tabulátorom pre tvoj shell; znova importuje štítky, hviezdičky, poznámky a skupiny exportované ako JSON. |
| `task NAME [request] --group G \| --tag T \| --query Q [--mock] [--verify] [--lang xx] [--save md\|html\|txt]` | 14 úloh (compare, timeline, glossary, outline, actions, faq, flashcards, quiz, translate, explain, contradictions, summarize, extract, synthesize); `--verify` označí vety, ktorých `[S#]` text nepodporuje |
| `chat [--group G] [--since DATE] [--until DATE] [--lang xx] [--fallback]` | viackolové otázky nad tvojou knižnicou; odpovede sú citované alebo hovoria „nenájdené v tvojich dokumentoch“ |
| `tag add/rm/list/show`, `star [--off]`, `note` | tvoja vlastná organizácia, zachovaná pri opätovnom indexovaní |
| `saved add/list/run/rm` | uložené vyhľadávania / inteligentné kolekcie |
| `recent`, `related PATH` | nedávno otvorené; podobné dokumenty |
| `export [--saved NAME] --format md\|csv\|json\|zip` | zdieľaj skupinu, štítok alebo uložené vyhľadávanie s citáciami |
| `backup OUT [--index]`, `backup-check ZIP`, `restore ZIP` | záloha v jednom súbore s kontrolnými súčtami; skontroluj ju; obnov ju |
| `verify [--repair]` | skontroluj index; s `--repair` ho znova zostav z tvojich súborov |
| `stats`, `timeline` | čísla o tvojej knižnici; dokumenty podľa mesiacov |
| `import PATH` | záložky `.html`, priečinok Obsidian, `.bib`, Pocket/Raindrop `.csv`, Evernote `.enex` |
| `feeds add/list/rm/poll`, `feeds opml-import/opml-export` | odbery RSS/Atom uložené ako poznámky |
| `webwatch`, `history` | sledované webové stránky s rozdielmi; voliteľná história prehliadania |
| `forget PATH… \| --list \| --undo PATH…` | Natrvalo odstráni súbory z knižnice (rovnako ako „Odstrániť vybrané“ na webovej stránke): samotných súborov sa nikdy nedotkne a opätovné indexovanie ich nevráti. `--list` ich ukáže, `--undo` ich pustí späť. |
| `providers [--json]` | Vypíše chatové služby, ktoré môžeš pripojiť (Ollama, LM Studio, openset-llm, Locally Uncensored, Mistral, OpenAI, Gemini, Cohere, NVIDIA, Claude, Meta), a ktoré sú pripravené. Použi jednu cez `--provider NAME[:MODEL]` pri `chat`, `task`, `summarize`…; cloudové potrebujú aj `--allow-cloud` a kľúč, pretože sa do nich posielajú tvoje pasáže. |
| `versus "QUESTION" [--providers mock,colibri,ollama:llama3.2,mistral:MODEL…] [--group G] [--lang xx] [--allow-cloud] [--json]` | Položí viacerým modelom tú istú otázku nad tými istými pasážami a porovná ich: čas, dĺžku, citácie a koľko citácií vyzerá nepodložene, potom každú odpoveď. |
| `digest NAME [--every MIN] [--out FILE.md] [--summarize] [--all] [--mail-to ADDR [--sendmail]]` | Znova spustí uložené vyhľadávanie a ohlási iba dokumenty, ktoré sú nové od minulého razu; opakuje, pripája do súboru, zhrnie tvojou lokálnou AI alebo uloží e-mailový súbor do priečinka outbox. |
| `entities [--kind email\|url\|money\|date\|phone] [--group G] [--json]` | Každý e-mail, odkaz, peňažná suma, dátum a telefónne číslo, ktoré tvoje dokumenty uvádzajú, spolu s dokumentmi, v ktorých sa vyskytujú. |
| `compare A B [--json]` | Porovná dva dokumenty veta po vete: ako sú si podobné a čo je iba v jednom z nich (A a B sú cesty alebo ich konce). |
| `conflicts [--group G] [--json]` | Dvojice viet v rôznych dokumentoch, ktoré sa zhodujú okrem čísla alebo dátumu (500 vs 550): kandidáti na kontrolu, nie rozsudky. |
| `dupes [--group G] [--min 0.6] [--json]` | Nájde dokumenty, ktoré sú navzájom kópiami alebo takmer kópiami (exporty, koncepty, ten istý súbor uložený dvakrát), s mierou podobnosti a tým, koľko menšieho z nich je vo vnútri druhého. |
| `chronology [--group G] [--limit N] [--json]` | Každá datovaná veta knižnice v časovom poradí, s dokumentom, z ktorého pochádza (dátumy ako 2025-03-12, 12.03.2025 alebo 12/03/2025, najprv deň; alebo s názvom mesiaca v ktoromkoľvek z 8 jazykov: 12 March 2025, 12 martie 2025). Mesačný počet dokumentov dáva `timeline`. |
| `embed [--embed-model M] [--batch 32] [--limit N] [--reset] [--mock] [--json]` | Pripraví vyhľadávanie podľa významu: embedding model tvojho lokálneho enginu premení každú pasáž na vektor uložený vo vlastnom indexe knižnice. Inkrementálne (iba nové alebo zmenené pasáže), s možnosťou pokračovania (`--limit`) a nič neopúšťa tvoj stroj. Potom `search --mode semantic` alebo `--mode hybrid` (slová a význam spojené) nájde texty, ktoré používajú iné slová než tvoja otázka. |
| `eval FILE [--modes bm25,semantic,hybrid] [--json]` | Meria, ako dobre vyhľadávanie nájde to, čo očakávaš. FILE má jednu otázku na riadok s očakávanými súbormi (`question<TAB>file1,file2`) alebo je JSON (`[{"q": "...", "expect": ["lease.txt"]}]`). Vypíše hit@1, hit@5, hit@10 a MRR pre každý režim a otázky, ktoré sa nenašli. |
| `topics [--json]` | Zoskupí dokumenty podľa toho, o čom sú (ich najcharakteristickejšie slová). |
| `dossier TERM [--json]` | Všetko, čo knižnica hovorí o mene alebo pojme: pasáže podľa dokumentu plus dátumy a sumy, ktoré sa v nich našli. |
| `changes --since DATE [--json]` | Dokumenty zmenené od určitého dátumu (YYYY, YYYY-MM alebo YYYY-MM-DD), najnovšie prvé. |
| `factcheck FILE\|- [--json]` | Skontroluje tvoj text oproti knižnici: každá veta sa označí ako podložená, čiastočná, čísla sa líšia alebo nenájdená, s najlepším dôkazom. |
| `mcp [--url ENGINE] [--mock]` | Server MCP cez stdio, aby iné AI aplikácie mohli v tvojej knižnici vyhľadávať, čítať, pýtať sa, overovať fakty a vyhľadávať dosiere (iba na čítanie). |
| `exam [--n 40] [--group G] [--modes bm25,semantic,hybrid] [--answers N] [--json]` | Vlastná skúška knižnice: otázky vytvorené z viet tvojich dokumentov známkujú každý režim vyhľadávania, so známkou od 1 do 10 a s radou. `--answers N` navyše položí N otázok chatu a oznámi, ako dobre sú odpovede ukotvené. |
| `gaps [--group G] [--json]` | Čo chýba, bez AI: dokumenty spomenuté, ale chýbajúce, diery v číslovaných názvoch súborov, mesiace bez dokumentu. |
| `ladder "QUESTION" [--small NAME:MODEL]… [--min 60] [--group G] [--lang xx] [--receipt FILE] [--json]` | Odpovede, ktoré stúpajú len tak vysoko, ako treba: najprv offline bez modelu, potom modely `--small`, potom hlavný; povie, ktorá priečka odpovedala. |
| `night status`, `night run [--max N] [--minutes M] [--quick]`, `night show PATH`, `night ask "QUESTION"` | Nočná zmena: karta pre každý nový dokument (zhrnutie, otázky, na ktoré odpovedá, dátumy, sumy, kontakty); `night ask` odpovedá z kariet okamžite, bez modelu. |
| `receipt make "QUESTION" [--out FILE]`, `receipt check FILE [--root DIR] [--json]` | Potvrdenka obsahuje otázku, citované pasáže a kontrolný súčet SHA-256 každého zdrojového súboru; `receipt check` ju overí bez AI a bez knižnice. Nie je to podpis. |
| `standing add NAME "QUESTION"`, `standing list`, `standing rm NAME`, `standing run [NAME] [--every MIN] [--json]` | Stále otázky: `run` na ne odpovie znova a oznámi len to, čo sa v odpovedi zmenilo. |
| `devil "STATEMENT" [--group G] [--json]` | Diablov advokát: čo tvrdenie podporuje a čo hovorí proti nemu (iné číslo, zápor), s nezávislými dokumentmi na každej strane. Bez modelu; nie je to verdikt. |
| `xsearch "QUESTION" [--langs hu,de] [--tr "hu: …; de: …"] [--gloss] [--group G] [--json]` | Pýtaj sa v jednom jazyku, nájdi vo všetkých: otázka sa hľadá v každom jazyku tvojich dokumentov, preložená tvojím motorom alebo tebou (`--tr`); `--gloss` preloží nájdené pasáže. |
| `locate PATH "PASSAGE" [--json]` | Kde na strane pasáž stojí: strana a jeden obdĺžnik na riadok. Obrázky potrebujú tesseract, súbory PDF s textovou vrstvou potrebujú poppler. |
| `hand correct WRONG RIGHT [--hand NAME]`, `hand assign PATH NAME`, `hand forget WRONG`, `hand list`, `hand reread PATH` | Profily rukopisu: opravené slovo sa použije pre ďalšie strany toho istého pisateľa; `reread` dá dokument prečítať znova pri najbližšom `index`. |
| `trail PATH [--json]` | Niť dokumentu: ako sa dostal dnu a čo sa s ním odvtedy stalo; odvodené kroky sú označené ako odhady. |
| `lend serve [--port 8766] [--bind 127.0.0.1]`, `lend token`, `lend pending`, `lend approve ID [--only 1,3]`, `lend deny ID` | Umožní inej CartaColibri v tvojej sieti pýtať sa tvojej knižnice; odovzdajú sa len pasáže, ktoré schváliš, nikdy nie súbor ani cesta k priečinku. Obyčajné HTTP: používaj to v sieti, ktorej dôveruješ. |
| `borrow URL "QUESTION" --token TOKEN [--wait 120] [--json]` | Položí otázku inej knižnici CartaColibri a počká na pasáže, ktoré schváli jej vlastník. |

## Ako to do seba zapadá

Vrstva 0 — tvoje priečinky (iba na čítanie) → RAG-fetch — index, vyhľadávanie, skupiny → RAG-CARTA — úlohy AI cez engine Colibrì.

## Často kladené otázky

**Čo znamená „lokálne“?**  
Všetko beží na tvojom vlastnom počítači: stránka, vyhľadávací index aj model AI. Funguje to aj s odpojeným sieťovým káblom. Jedinými výnimkami sú web-grab, ktorý sťahuje webové stránky, o ktoré požiadaš, a voliteľná kontrola novej verzie (`cartacolibri doctor --check-update`), ktorá sa spustí len na tvoje požiadanie.

**Posielajú sa moje údaje niekam?**  
Nie. Nie je tu žiadny cloud, žiadny účet, žiadna telemetria ani analytika. Jediná prevádzka, ktorá opúšťa tvoj stroj, je to, o čo výslovne požiadaš: napríklad webové stránky, ktoré sťahuje web-grab, alebo pri `cartacolibri doctor --check-update` požiadavka na api.github.com (ktorý vidí tvoju IP adresu) na zistenie novej verzie. Podrobnosti sú v časti „Súkromie a bezpečnosť“.

**Colibrì nebeží. Môžem to napriek tomu používať?**  
Áno. Knižnica a vyhľadávanie nikdy nepotrebujú model. Pri zhrnutí, vytiahnutí údajov a syntéze zaškrtni **Režim offline (bez modelu)** (`--mock` v príkazovom riadku): dostaneš jednoduchú odpoveď zloženú z tvojich súborov, s citáciami, ale bez skutočného formulovania od AI. Pre skutočné odpovede spusti engine Colibrì.

**Čo je Colibrì a potrebujem ho?**  
[Colibrì](https://github.com/JustVugg/colibri) je samostatný lokálny engine, ktorý spúšťa jazykový model. Potrebuješ ho iba na odpovede od AI. Vyber model, ktorého súbor je menší než tvoja voľná RAM, a začni s malým. Pozri vlastnú dokumentáciu Colibrì.

**Aké súbory vie čítať?**  
Text a poznámky (txt, md, rst, log, csv, json, yaml, html, rtf), súbory PDF, Word, OpenDocument, PowerPoint a Excel (docx, odt, pptx, xlsx), epub a, so zapnutým OCR, obrázky a skenované PDF. Ďalej e-maily (eml, mbox), kalendáre a kontakty (ics, vcf), archívy zip, tar a tar.gz, tabuľky a prezentácie OpenDocument (ods, odp) a staré súbory doc, xls a ppt, ak je nainštalovaný antiword, catdoc alebo LibreOffice.

**A čo skeny a fotografie dokumentov?**  
Zapni OCR (`--ocr` alebo `CARTACOLIBRI_OCR=1`). Vyžaduje nainštalovaný `tesseract` na tvojom počítači, a pri skenovaných PDF aj `pdftoppm`. Stránka ti povie, keď tesseract chýba.

**Ako aktualizujem?**  
Prenosná verzia: stiahni novší zip a rozbaľ ho. Zo zdrojového kódu: `git pull`, potom `cargo build --release`. Tvoje údaje v `~/.cartacolibri` zostanú tam, kde sú, a index sa obnoví sám, iba pre to, čo sa zmenilo.

**Ako odstránim všetko?**  
Zmaž priečinok programu, potom zmaž priečinok stavu `~/.cartacolibri` (alebo kam ukazuje `CARTACOLIBRI_HOME`). To je všetko: tvojich vlastných dokumentov sa to nikdy nedotklo.

**Je niečo zvláštne vo Windowse alebo macOS?**  
Prenosný zip existuje pre oba, ale Linux je najlepšie otestovaný systém. Prehliadač web-grab sa v CI kompiluje pre Windows a macOS a nikdy tam nebol spustený ručne. Windows pre neho potrebuje runtime WebView2. Ak ťa systém požiada o potvrdenie otvorenia stiahnutého programu, potvrď len vtedy, ak si ho získal zo stránky projektu.

**Je to stabilné?**  
0.2.0 je prvé stabilné vydanie: jadro funguje a je otestované a automatické kontroly na GitHub prechádzajú na Linux, Windows aj macOS. Prehliadač web-grab sa ešte nikdy ručne nespustil na Windows ani macOS. Počítaj s drobnými nedostatkami a daj nám o nich vedieť.

**Vie hľadať podľa významu, nielen podľa slov?**  
Áno, voliteľne. Spusti raz `cartacolibri embed`: embedding model tvojho lokálneho enginu premení každú pasáž na čísla, uložené v tvojom vlastnom indexovom súbore (neskôr sa opakujú iba nové alebo zmenené pasáže). Potom `search --mode hybrid` (alebo `semantic`) nájde text, aj keď používa iné slová než tvoja otázka. Vyžaduje embedding model v engine (pre Ollama: `ollama pull nomic-embed-text`). Bez neho vyhľadávanie podľa slov funguje presne ako predtým. `cartacolibri eval` meria, ako dobre každý režim nájde to, čo očakávaš.

**Čo nedokáže?**  
Nemá agentov, ktorí konajú sami, vyhľadávanie na webe, používateľské účty, mobilnú aplikáciu ani synchronizáciu medzi počítačmi. Vyhľadávanie slov je presné, ale nástroje na vhľad (konflikty, duplikáty, chronológia, mená a čísla) používajú pravidlá pre slová a čísla, nie porozumenie: ukazujú na veci, ktoré treba skontrolovať, nie sú to verdikty. Odpovede sú také dobré, aký dobrý je model, ktorý spúšťaš lokálne. 8 prekladov nekontrolovali rodení hovoriaci a projekt je mladý. Pošta vo formátoch .msg a .pst sa nečíta (exportuj ju do .eml alebo .mbox) a zvuk a video sa neprepisujú.

**Ako prežijú štítky, hviezdičky a poznámky opätovné indexovanie?**  
Neukladajú sa vo vyhľadávacom indexe. Žijú vo vlastnom malom súbore `organize.json` v tvojom priečinku `<home>`, viazané na cestu každého dokumentu. Takže **Aktualizovať index**, úplné opätovné indexovanie a dokonca aj **Skontrolovať/Opraviť** (ktoré index znovu zostaví) ich nechajú nedotknuté. Ak súbor premenuješ alebo presunieš, počíta sa ako nový dokument, takže štítky zostanú pri starej ceste.

**Ako zálohujem a obnovujem?**  
Otvor **Štatistiky** a stlač **Stiahnuť zálohu** (zaškrtni políčko, ak chceš zahrnúť index), alebo spusti `cartacolibri backup my.zip`. Je to jediný zip s kontrolnými súčtami, ktorý obsahuje tvoje štítky, poznámky, skupiny, uložené vyhľadávania a importované poznámky, nikdy tvoje pôvodné dokumenty. `cartacolibri backup-check my.zip` ho otestuje a `cartacolibri restore my.zip` všetko vráti naspäť. Zip uchovávaj niekde inde než na tomto počítači.

**Ako importujem záložky, Obsidian alebo Zotero?**  
Klikni na **Pridať obsah** v Knižnici alebo spusti `cartacolibri import PATH`. Rozumie exportu záložiek prehliadača (`.html`), priečinku trezoru Obsidian, súboru Zotero/BibTeX `.bib`, súborom Pocket alebo Raindrop `.csv` a exportom Evernote `.enex`. Každá položka sa stane malou poznámkou v tvojej knižnici, ktorú môžeš vyhľadávať, označovať štítkami a citovať. Tvoje originály sa iba čítajú.

**Ako fungujú kanály?**  
V **Pridať obsah → Spravodajské kanály** vlož adresu RSS alebo Atom a stlač **Odoberať**. Keď stlačíš **Skontrolovať teraz** (alebo spustíš `cartacolibri feeds poll`), nové položky sa uložia ako poznámky a zaindexujú, takže v nich môžeš vyhľadávať a pýtať sa na ne. Nič nebeží samo na pozadí. Svoje odbery môžeš importovať a exportovať ako OPML.

**Čo robí „overiť citácie“?**  
Keď AI odpovie, CartaColibri znova prečíta každú vetu. Ak veta nemá citáciu `[S#]` alebo citovaný zdroj v skutočnosti neobsahuje to, čo veta hovorí, označí sa `[unsupported]`. Je to rýchla poistka, nie záruka: pri všetkom dôležitom si aj tak otvor zdroj.

**Prečo bola webová stránka odmietnutá?**  
web-grab sťahuje iba verejné stránky. Adresy na tvojom vlastnom stroji alebo v súkromnej sieti (`localhost`, `192.168.x.x`, `10.x.x.x` a podobne) sa odmietajú, takže ho webová stránka nikdy nemôže oklamať, aby čítal tvoje interné služby. Ak to naozaj chceš, napríklad pre vlastný intranet, spusti CartaColibri s `CARTACOLIBRI_GRAB_LOCAL=1`.

## Keď sa niečo pokazí

Najprv skús `cartacolibri doctor`: skontroluje tvoje nastavenie a povie ti, čo opraviť.

| Príznak | Pravdepodobná príčina | Čo robiť |
|---|---|---|
| `cartacolibri: command not found` | Priečinok programu nie je v tvojej premennej PATH. | Spusti ho s plnou cestou, napríklad `./target/release/cartacolibri`, alebo použi spúšťač z prenosného zipu. |
| Stránka sa neotvorí na `http://127.0.0.1:8765/` | Lokálna stránka nebeží alebo je port obsadený. | Spusti `cartacolibri start`. Ak je port obsadený, spusti `cartacolibri serve --port 8766` a otvor túto adresu. |
| Nevieš, čo je zle | V nastavení niečo chýba. | Spusti `cartacolibri doctor`: skontroluje nastavenie a povie ti, čo opraviť. |
| Úlohy AI hlásia, že sa nevedia spojiť s Colibrì | Engine Colibrì nebeží alebo počúva na inej adrese (predvolene `http://127.0.0.1:8000`). | Spusti ho (`coli web --model ~/colibri-models/<model>`) alebo zadaj jeho adresu cez `--url`. Medzitým zaškrtni **Režim offline (bez modelu)**. |
| Nové súbory sa nezobrazujú vo vyhľadávaní | Index ich ešte nevidel. | Klikni na **Aktualizovať index** alebo spusti `cartacolibri index`. `cartacolibri watch` ho udržiava aktuálny automaticky. |
| Niektoré súbory sú uvedené v časti „Preskočené súbory“ | Sú poškodené, chránené, nepodporované alebo ide o skeny. | Spusti `cartacolibri problems` a zistíš prečo. Pri skenoch zapni OCR. |
| Skeny a obrázky nedávajú žiadny text | OCR je vypnuté alebo `tesseract` nie je nainštalovaný. | Nainštaluj `tesseract` (a `pdftoppm` pre PDF) a pridaj `--ocr`, alebo nastav `CARTACOLIBRI_OCR=1`. |
| Odpoveď hovorí NOT FOUND | Zvolené súbory to neobsahujú. Je to zámer: nikdy nehádá. | Skontroluj, či je vybraná správna skupina, preformuluj otázku alebo pridaj do skupiny chýbajúce súbory. |
| Prehliadač web-grab sa neotvorí | Chýba systémový komponent. | Linux: nainštaluj `libwebkit2gtk-4.1`. Windows: nainštaluj runtime WebView2. Medzitým `cartacolibri grab URL` funguje aj bez neho. |
| Tvoj vlastný skript dostane `403 missing X-Colibri-UI header` | Ide o bezpečnostnú kontrolu, nie o chybu. | Pošli hlavičku `X-Colibri-UI: 1` pri každom volaní `/carta/*`. |
| Index vyzerá pokazený: čudné výsledky, chýbajúce súbory, chyba týkajúca sa databázy | Súbor indexu bol poškodený (napríklad pádom alebo plným diskom) alebo sa rozišiel s tvojimi priečinkami. | Otvor **Štatistiky**, stlač **Skontrolovať index** a potom **Opraviť index**, alebo spusti `cartacolibri verify --repair`. Index sa znova zostaví z tvojich súborov; tvoje štítky, poznámky a skupiny zostanú zachované. |
| Súbor bol preskočený, pretože bol „príliš pomalý“ | Jeho čítanie trvalo dlhšie než časový limit (predvolene 120 sekúnd), zvyčajne ide o obrovské alebo poškodené PDF alebo veľmi veľký sken. | Zvýš limit, napríklad `CARTACOLIBRI_EXTRACT_TIMEOUT=600`, potom **Aktualizovať index**. Alebo súbor rozdeľ / exportuj znova. Dôvod sa zobrazuje v časti „Preskočené súbory“. |
| „AI engine nebeží … (404)“ | Adresa ukazuje na niečo, čo nie je engine, alebo nie je načítaný žiadny model. | Otvor ⚙, stlač „Nájsť engine“ a vyber adresu, ktorú uvádza; fungujú `…:8000` aj `…:8000/v1`. Uisti sa, že v Colibri Companion je načítaný model. |

## Slovník jednoduchými slovami

- **Index** — Katalóg slov vo vnútri tvojich súborov, uchovávaný, aby vyhľadávanie trvalo okamih namiesto opätovného čítania všetkého.
- **RAG** — „Retrieval-augmented generation“ (generovanie rozšírené o vyhľadávanie): najprv nájdi relevantné pasáže v tvojich súboroch, potom nechaj AI odpovedať iba pomocou nich.
- **Citácia [S1]** — Značka ako [S1] alebo [S2] v odpovedi. Ukazuje na zdrojový súbor, z ktorého veta pochádza, takže si ju môžeš overiť.
- **Skupina** — Pomenovaný zoznam súborov (projekt, téma), v ktorom môžeš znova a znova vyhľadávať alebo sa na ne pýtať.
- **Brána** — Malá webová adresa (predvolene `http://127.0.0.1:8000`), cez ktorú CartaColibri komunikuje s enginom Colibrì.
- **Snímka** — Uložená HTML kópia webovej stránky, vytvorená pri každom uložení cez web-grab, takže si zachováš, čo na nej ten deň stálo.
- **Sledovanie** — Dve veci: `cartacolibri watch` udržiava tvoj index aktuálny a `cartacolibri webwatch` znova sťahuje stránky, ktoré sleduješ, a ukazuje, čo sa zmenilo.

## Súkromie a bezpečnosť

- **Kde sa veci ukladajú.** Všetko, čo CartaColibri zapisuje, žije v jednom priečinku, `<home>`: predvolene `~/.cartacolibri`, alebo v priečinku z `CARTACOLIBRI_HOME`. Vo vnútri: `index.sqlite` (vyhľadávací index), `groups.json`, `library/uploads/` (súbory, ktoré nahráš), `outputs/` (výsledky, ktoré si zvolíš uložiť), `snapshots/` a `web.json` (uložené webové stránky), `highlights.json`, `watch.json`, `settings.json` a `clip.token` (tajomstvo pre bookmarklet: nezdieľaj ho).
- **Tvoje originály sú iba na čítanie.** CartaColibri číta tvoje dokumenty a nikdy ich nemení, nepresúva ani nemaže.
- **Stránka je iba lokálna.** Server počúva iba na `127.0.0.1`, takže sa k nemu nedostanú iné počítače v tvojej sieti. Odmieta aj požiadavky, ktorých adresa alebo pôvod nie je lokálny.
- **Hlavička `X-Colibri-UI`.** Každé volanie, ktoré stránka robí na vlastný server, nesie túto hlavičku. Webová stránka, ktorú navštívíš v inej karte, ju nemôže pridať, takže nemôže prinútiť tvoj prehliadač, aby za tvojím chrbtom šťuchal do lokálnej aplikácie.
- **Nič neopustí `127.0.0.1` okrem toho, o čo požiadaš.** Žiadna telemetria, žiadna analytika, žiadny cloud. web-grab sťahuje iba adresy, ktoré mu zadáš (a stránky, ktoré sa rozhodneš sledovať), a `cartacolibri doctor --check-update` žiada od api.github.com zoznam vydaní len vtedy, keď ho spustíš. Prezentačná stránka tiež nenačítava nič z iných serverov.
- **História je predvolene vypnutá.** História prehliadača web-grab existuje, iba ak ju zapneš (`cartacolibri history on`), zostáva na tvojom disku a `cartacolibri history clear` ju vymaže.

## Úprimný stav

CartaColibri je vo verzii **0.2** (prvé stabilné vydanie): funguje, ale počítaj s drobnými nedostatkami a dôležité veci si zálohuj. Linux je najlepšie otestovaná platforma: prehliadač web-grab sa tam v CI testuje sám. Na **Windows a macOS** sa prehliadač v CI kompiluje, ale **nikdy sa nespúšťal ručne**. Automatické kontroly na GitHub (CI) prechádzajú na Linux, Windows aj macOS. Tvoje dokumenty sú v bezpečí v každom prípade, pretože sa vždy iba čítajú. Prenosné verzie na stiahnutie pre Linux, Windows a macOS nájdeš na stránke **Releases** na GitHub.

## Bezpečnosť

Ak objavíš zraniteľnosť, nahlás ju prosím súkromne, ako je opísané v [SECURITY.md](../../SECURITY.md); prosím, neotváraj najprv verejný issue. Ako sa server bráni (iba loopback, hlavička `X-Colibri-UI`, žiadne súkromné adresy vo web-grab, originály iba na čítanie) je zapísané v [docs/threat-model.md](../threat-model.md).

## Licencia a poďakovanie

CartaColibri je vydaný pod **licenciou Apache-2.0**. Je to implementácia v Ruste postavená clean-room: s enginom [Colibrì](https://github.com/JustVugg/colibri) (JustVugg, Apache-2.0) komunikuje iba cez jeho verejnú bránu HTTP a neobsahuje nič z jeho kódu. Vrstva indexu a vyhľadávania sa riadi správaním opísaným vo verejnej príručke DocFetcher; nepoužíva sa žiadny kód DocFetcher. Prehliadač web-grab je postavený na vlastnom webview operačného systému a neobsahuje žiadny kód Falkon.

**Alexandru-Ionuț Chiuță** · **Alexandru Dumbrava** (spoluautor)

## Viac

[Úplná dokumentácia](../cartacolibri.md) · [Engine Colibrì](https://github.com/JustVugg/colibri) · [Prispievanie](../../CONTRIBUTING.md) · [📄 Ilustrovaný PDF návod](CartaColibri-Tutorial.sk.pdf)

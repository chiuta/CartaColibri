<p align="center"><img src="../../assets/cartacolibri-logo.png" width="320" alt="CartaColibri — Local AI Library"></p>

<p align="center"><b>Tvé dokumenty, prohledávatelné a vysvětlené — 100 % lokálně.</b></p>

<p align="center"><a href="README.en.md">English</a> · <a href="README.ro.md">Română</a> · <a href="README.fr.md">Français</a> · <a href="README.it.md">Italiano</a> · <a href="README.es.md">Español</a> · <a href="README.pt.md">Português</a> · <a href="README.de.md">Deutsch</a> · <a href="README.hu.md">Magyar</a> · <a href="README.uk.md">Українська</a> · <a href="README.tr.md">Türkçe</a> · <a href="README.crh.md">Qırımtatarca</a> · <a href="README.ru.md">Русский</a> · <a href="README.sr.md">Српски</a> · <a href="README.sk.md">Slovenčina</a> · <a href="README.bg.md">Български</a> · <a href="README.hr.md">Hrvatski</a> · <a href="README.el.md">Ελληνικά</a> · <a href="README.yi.md">ייִדיש</a> · <b>Čeština</b> · <a href="README.pl.md">Polski</a> · <a href="README.hy.md">Հայերեն</a> · <a href="README.rue.md">Русиньскый</a> · <a href="README.sq.md">Shqip</a> · <a href="README.mk.md">Македонски</a> · <a href="README.rmy.md">Romani (Vlax)</a> · <a href="README.eo.md">Esperanto</a> · <a href="README.la.md">Latina</a></p>

CartaColibri je místní AI knihovna postavená na enginu Colibrì. Zaindexuje složky, které vybereš, umožní ti je bleskově prohledávat a pak požádá místní jazykový model, aby shrnul skupiny tvých souborů, vytáhl z nich data nebo je syntetizoval — vždy s uvedením zdrojového souboru. Nic neopustí tvůj počítač a tvé originály se nikdy nemění.

## Tvých prvních 5 minut

Není třeba žádných zkušeností. Tři kroky a budeš mít prohledané a shrnuté vlastní soubory.

1. **Spusť ji.** Rozbal přenosný zip a spusť spouštěč, nebo v terminálu napiš `cartacolibri start`. Prohlížeč zobrazí místní stránku `http://127.0.0.1:8765/`.
2. **Přidej složku.** Na stránce otevři **Knihovna**, napiš cestu ke složce, například `~/Documents`, a klikni na **Přidat složku**. První indexování velké složky může trvat několik minut. Tvé soubory se jen čtou, nikdy se nemění.
3. **Hledej, pak se ptej.** Otevři **RAG-fetch**, vyhledej slovo, zaškrtni pár souborů a vytvoř skupinu. Pak otevři **RAG-CARTA**, vyber **Shrnout** a klikni na **Spustit**. Ještě nemáš nainstalovaný model AI? Zaškrtni **Offline režim (bez modelu)** a zkus to i tak.

Raději terminál? Stejné tři kroky:

```bash
cartacolibri start                 # step 1 - leave this window open (use a second one for the rest)
cartacolibri add ~/Documents       # step 2
cartacolibri group set Demo ~/Documents
cartacolibri summarize "main points" --group Demo --mock   # step 3 - --mock = no AI model needed
```

## Co umí

- **Knihovna** — každý místní dokument s jeho umístěním; přidávej nebo odebírej složky, nahrávej soubory, prohlížej je, volitelně ukládej text z OCR.
- **RAG-fetch** — přírůstkový fulltextový index ve stylu DocFetcheru (slova, „fráze“, prefix*, AND/OR/NOT, filtry podle typu, velikosti, umístění) a opakovaně použitelné **skupiny** souborů.
- **RAG-CARTA** — tři místní úlohy nad skupinou: **shrnout**, **vytěžit** (tabulka nebo JSON, „NOT FOUND“ místo dohadů), **syntetizovat** (témata, společné body, rozpory). Každá odpověď cituje [S1], [S2]… a uvádí své zdroje.
- **Soukromí už v návrhu** — žádný cloud, žádná telemetrie; originály se jen čtou. 27 jazyků: EN, RO, FR, IT, ES, PT, DE, HU, UK, TR, CRH, RU, SR, SK, BG, HR, EL, YI, CS, PL, HY, RUE, SQ, MK, RMY, EO, LA.
- **web-grab** — malý prohlížeč v Rustu (clean-room) s kartami, který zná tvou knihovnu: odznak, když je stránka už uložena (a když se změnila), související dokumenty při procházení, uložení jedním klikem, otázky tvému místnímu Colibrì o stránce — nebo napříč všemi otevřenými kartami, s citacemi. Příkaz a bookmarklet pokrývají další prohlížeče. Dále: 🖍 zvýraznění uložená se stránkou, 👁 sledované stránky s rozdílem toho, co se změnilo (`cartacolibri webwatch`), HTML snímek každého uložení, volitelná prohledávatelná historie (`cartacolibri history on`), 🗂📝📊 shrnutí nebo vytěžení napříč kartami a `?question` v adresním řádku pro dotaz na celou knihovnu.

## Pokročilé funkce

- **Find** — a live progress bar while indexing; “did you mean…?” for typos, with suggestion chips when nothing matches; duplicates listed, and a plain reason for every skipped file. Filtry piš přímo do pole (`ext:pdf`, `path:`, `size:>1mb`, data `after:`/`before:`, regulární výrazy `re:`), zaškrtni **Chytré hledání** pro přidání příbuzných slov a podívej se, kolik zásahů má každý typ souboru.
- **Uspořádat** — štítky, hvězdička a soukromá poznámka u každého dokumentu; přežijí nové indexování. Prohlížej související dokumenty, co jsi nedávno a nejčastěji otevíral(a), a ukládej hledání jako chytré kolekce.
- **14 úloh** — porovnat, časová osa, slovníček, osnova, akce, FAQ, kartičky, kvíz, překlad, vysvětlení, rozpory, plus shrnout, vytěžit a syntetizovat. Zaškrtni **ověřit citace**, aby se označily věty, které zdroje nepodporují, a vyber jazyk odpovědi.
- **Chat** — ask follow-up questions across your whole library or one group. Answers cite their sources, or honestly say “not found in your documents” instead of guessing. Každá odpověď ukazuje skóre **Ukotvení** a označuje věty nebo čísla, která zdroje nepodporují. Zaškrtni „Každá otázka zvlášť“ pro chat bez paměti, nebo omez dokumenty na časové období.
- **Sdílet a chránit** — exportuj skupinu, štítek nebo hledání jako Markdown, CSV, JSON nebo zip, s citacemi; zobrazení Statistik s grafy a časovou osou; jednosouborová Záloha s kontrolními součty; Zkontrolovat/Opravit pro index.
- **Přinést věci dovnitř** — importuj záložky prohlížeče, složku Obsidian, Zotero/BibTeX, CSV z Pocket/Raindrop nebo exporty Evernote a sleduj kanály RSS/Atom (OPML dovnitř i ven): stanou se z nich prohledávatelné poznámky. Indexuje se také e-mail, kalendář, titulky a sešity.
- **Vhled** — “Rozpory” (stejná věta, jiné číslo nebo datum), “Mapa témat” (bubliny), “Co je nového” od data, “Porovnat 2” dokumenty, “Jména a čísla” (e-maily, odkazy, částky, data, telefony), “Spis” o jménu a “Ověřit fakta v mém textu” podle tvé knihovny.
- **Automatizovat a propojit** — `digest` znovu spustí uložené hledání a nahlásí jen to, co je nové (opakování, připojení do souboru, shrnutí nebo uložení e-mailového souboru); `mcp` umožní jiným aplikacím s AI v tvé knihovně hledat, číst, ptát se, ověřovat fakta a vyhledávat spisy, jen pro čtení.
- **Kopie a data** — “Duplikáty” (dokumenty, které jsou kopiemi nebo téměř kopiemi, s mírou podobnosti) a “Chronologie” (každá datovaná věta v časovém pořadí).
- **Další analýzy** — zkouška knihovny, co chybí, žebřík odpovědí, noční směna, stvrzenky, stálé otázky, ďáblův advokát, hledání ve všech jazycích, opravy rukopisu a půjčování mezi knihovnami; navíc nit každého dokumentu a „Ukázat na stránce“ u pasáží citovaných ze skenů.

## Nové v 0.2.0-alpha.15

- **Zkouška knihovny** — CartaColibri se teď sama známkuje na tvých dokumentech. `cartacolibri exam` (nebo „Další analýzy“ → „Zkouška knihovny“) vytvoří otázky z vět tvých vlastních souborů, takže je známo, který dokument se má vrátit, a řekne ti, jak často ho každý režim hledání najde, se známkou od 1 do 10 a s radou. Měří hledání; neposuzuje, jestli je formulace modelu pravdivá.
- **Co chybí** — `gaps` vypíše, bez jakékoli AI, co tvoje knihovna nemá: dokumenty, které jsou zmíněné, ale chybějí („Příloha 3“, „nr. 412/2025“), díry v číslovaných názvech souborů (inv-101, inv-102, inv-104 → 103 chybí) a měsíce bez jediného dokumentu v jinak pravidelném toku.
- **Žebřík odpovědí** — Otázka teď stoupá jen tak vysoko, jak musí. `ladder` odpoví nejdřív offline, okamžitě, bez modelu; model se ptá jen tehdy, když tato odpověď otázku nepokrývá. Vidíš, která příčka odpověděla a jak dlouho každá trvala.
- **Noční směna** — `night run` vytvoří kartu pro každý nový dokument, zatímco počítač nepotřebuješ: shrnutí, otázky, na které odpovídá, data, částky a kontakty. Ve dne `night ask` (nebo „Noční směna“ na stránce) odpovídá z karet okamžitě a pomalý model je potřeba jen na to, co karty nepokrývají.
- **Stvrzenky k odpovědím** — Každou odpověď lze uložit jako stvrzenku: otázka, citované pasáže a kontrolní součet SHA-256 každého zdrojového souboru. `receipt check` řekne komukoli, kdo má stejné soubory — bez AI a bez knihovny —, jestli jsou soubory nezměněné a jestli každá pasáž ve svém souboru opravdu stojí. Stvrzenka ukazuje, že odpověď odpovídá určitým souborům; není to podpis a nedokazuje, kdo ji vytvořil.
- **Stálé otázky** — Ulož otázku, ne hledání. `standing run` na ni odpoví znovu, když přibydou nové dokumenty, a ohlásí jen to, co se v odpovědi změnilo: věty, které jsou nové, ty, které zmizely, a dokumenty, které jsou mezi jejími zdroji nové.
- **Ďáblův advokát** — Napiš tvrzení a `devil` vypíše, co ho ve tvé knihovně podporuje a co mluví proti němu — věta o téže věci s jiným číslem nebo se záporem — a kolik nezávislých dokumentů má každá strana. Nepoužívá se žádný model. Je to seznam míst k přečtení, ne verdikt.
- **Zeptej se v jednom jazyce, najdi ve všech** — `xsearch` přeloží tvou otázku tvým vlastním enginem do jazyků, ve kterých jsou tvoje dokumenty napsané, a prohledá každou verzi; každý výsledek říká, který jazyk ho našel, a pasáže zůstávají v originále. Překlady můžeš napsat i sám (`--tr`), takže to funguje i bez enginu.
- **Citace na milimetr** — U pasáže citované ze skenu nebo z fotografie nakreslí „Ukázat na stránce“ na obrázek obdélníky přesně tam, kde pasáž stojí; u PDF s textovou vrstvou uvede stránku. Na příkazové řádce: `locate`. Obrázky potřebují tesseract, soubory PDF potřebují poppler.
- **Tvůj rukopis, naučený z oprav** — Když bylo ručně psané slovo přečteno špatně, zaznamenej to pomocí `hand correct WRONG RIGHT` (nebo „Opravy rukopisu“). Správný zápis se předá modelu pro další stránky téhož pisatele a stejné chybné čtení se poté opraví. Každý pisatel může mít vlastní profil. Nic se netrénuje a nic neopouští počítač.
- **Nit dokumentu** — `trail PATH` (nebo „Nit dokumentu“ v prohlížeči dokumentů) ukáže, jak se dokument dostal dovnitř a co se s ním od té doby stalo: nahrán, uložen z webu, dorazil z LegatorOCR, zaindexován, přejmenován, citován v odpovědi. Kroky, které jsou jen odvozené z umístění nebo názvu souboru, jsou označené jako odhady.
- **Půjčování mezi knihovnami** — S `lend serve` může jiná CartaColibri ve tvé síti položit tvé knihovně otázku pomocí `borrow`. Tvoje knihovna vyhledá pasáže a ty počkají na tebe; předají se jen ty, které schválíš — název souboru a text, nikdy soubor ani cesta ke složce. Je to vypnuté, dokud to nespustíš, vyžaduje to tvůj token a používá to prosté HTTP: používej to v síti, které důvěřuješ.

## Nové v 0.2.0-alpha.3 až alpha.14

- **Filtry přímo ve vyhledávacím poli** — Vedle svých slov napiš `ext:pdf`, `path:contracts`, `size:>1mb`, `after:2025-01`, `before:2025-06-30` nebo `re:INV-\d+` (regulární výraz) a výsledky se zúží. Fungují na webové stránce, v příkazové řádce i přes API.
- **Chytré hledání** — Zaškrtni „Chytré hledání“ a tvá místní AI přidá několik synonym a příbuzných slov (jako prosté OR, takže přesné shody se stále řadí první). Přidaná slova se zobrazí pod polem. Pokud neběží žádný model, dostaneš prostě běžné hledání.
- **Chat s jednotlivými otázkami** — Zaškrtni „Každá otázka zvlášť“ a chat zapomene předchozí otázky: každá odpověď vychází jen z tvých dokumentů a uvádí své zdroje.
- **Server MCP pro další aplikace s AI** — `cartacolibri mcp` umožní jiným aplikacím s AI prohledávat tvou knihovnu, číst dokument a klást k němu otázky přes Model Context Protocol. Je jen pro čtení, běží na tvém počítači a dostane se jen k dokumentům, které vrátilo hledání.
- **Přehled novinek** — `cartacolibri digest NAME` znovu spustí uložené hledání a nahlásí jen dokumenty, které se objevily od posledně. Přidej `--every 60` pro opakování každou hodinu, `--out report.md` pro připojení do souboru a `--summarize` pro krátké shrnutí od tvé místní AI.
- **Vědět, jak moc odpovědi věřit** — Každá odpověď v chatu nyní ukazuje skóre „Ukotvení“: kolik z každé věty se skutečně nachází ve zdrojích, které cituje, spolu s větami k překontrolování a čísly, která nejsou v žádném zdroji.
- **Porovnej dva dokumenty a podívej se na každé jméno a číslo** — Zaškrtni dva dokumenty a stiskni „Porovnat 2“, abys viděl(a) větu po větě, v čem se dvě verze liší. „Jména a čísla“ vypíše všechny e-maily, odkazy, peněžní částky, data a telefonní čísla napříč knihovnou a kde se objevují. V příkazové řádce: `compare` a `entities`.
- **Odhal rozpory, prohlédni si mapu témat, sleduj, co se změnilo** — „Rozpory“ vypíše věty v různých dokumentech, které se shodují kromě čísla nebo data (500 vs 550). „Mapa témat“ seskupí tvé dokumenty podle toho, o čem jsou. „Co je nového“ vypíše, co se změnilo od zvoleného data. V příkazové řádce: `conflicts`, `topics`, `changes --since`.
- **Ověř fakta ve vlastním textu podle své knihovny** — Vlož koncept do „Ověřit fakta v mém textu“ a každá věta se označí jako podložená, částečně podložená, čísla se liší nebo nenalezena, spolu s nejlepším dokladem z tvých dokumentů. „Spis“ shromáždí vše, co tvá knihovna říká o jménu nebo pojmu, včetně dat a částek. Další aplikace s AI získají obojí přes server MCP.
- **Ptej se na časové období a získej přehledy jako e-mailový soubor** — V chatu vyber „Dokumenty od … do …“ a odpověď vychází jen z dokumentů změněných v tomto období (CLI: `chat --since --until`). Mapa témat je nyní obrázek z bublin, na které můžeš klikat. `digest --mail-to you@example.org` také uloží každý přehled jako e-mailový soubor do složky odchozí pošty; přidej `--sendmail` a předáš ho poštovnímu programu svého počítače. Nic jiného tvůj počítač neopustí.
- **Připoj chatovací služby, které znáš, a porovnej je** — `cartacolibri providers` vypíše Ollama, LM Studio, openset-llm, Locally Uncensored, Mistral, OpenAI, Gemini, Cohere, NVIDIA, Claude a Meta; `--provider NAME:MODEL` použije jednu z nich pro chat a úlohy a `versus` zeptá se několika stejné otázky nad stejnými pasážemi. Cloudové služby vyžadují `--allow-cloud` a klíč, protože se jim tvé pasáže odesílají.
- **Historie chatu a tlačítko do prohlížeče web-grab** — Pod chatem je nově seznam tvých minulých konverzací: můžeš v nich hledat, otevřít jednu, přečíst si ji a pokračovat tam, kde jsi skončil(a), a smazat jednu nebo všechny. Uchovávají se jen v tvém prohlížeči. V části „Přinést věci dovnitř“ nové tlačítko otevře prohlížeč web-grab nad toutéž knihovnou. Celou historii můžeš také uložit do jednoho souboru a znovu ji importovat; je to stejný otevřený formát, který používá Colibri Companion ([docs/CHAT-HISTORY.cs.md](../CHAT-HISTORY.cs.md)).
- **OCR přes LegatorOCR, „Smazat vybrané“, srozumitelné důvody vynechání** — Skeny a fotografie lze nyní číst přes LegatorOCR, tentýž program, který používá Colibri Companion (tesseract stále funguje). Nové tlačítko „Smazat vybrané“, `cartacolibri forget` a ✕ vedle vynechaných souborů je odstraní z knihovny natrvalo, aniž by se dotkly samotných souborů. Důvody, proč byl soubor vynechán, se nyní zobrazují ve tvém jazyce a limit velikosti 80 MB lze zvýšit pomocí CARTACOLIBRI_MAX_FILE_MB.
- **Najdi kopie a čti svou knihovnu jako časovou osu** — „Duplikáty“ vypíše dokumenty, které jsou navzájem kopiemi nebo téměř kopiemi, s mírou jejich podobnosti. „Chronologie“ seřadí všechny datované věty tvé knihovny v čase spolu s dokumentem, z něhož pocházejí. V příkazové řádce: `dupes`, `chronology`.
- **Hledej podle významu, měř své hledání, další formáty** — `embed` připraví hledání podle významu pomocí embedding modelu tvého místního enginu; `search --mode hybrid` pak najde texty, které používají jiná slova než tvá otázka, a `eval` měří, jak dobře každý režim najde to, co očekáváš. Nové formáty: tar a tar.gz, tabulky a prezentace OpenDocument, soubory Office s makry a staré doc, xls a ppt přes antiword, catdoc nebo LibreOffice. Nástroje pro celou knihovnu (jména a čísla, kopie, rozpory, témata) se zrychlily z minut na méně než sekundu při 20 000 dokumentech a filtry nyní vidí celou knihovnu.
- **Tlačítka, která říkají pravdu, a konec desetiminutového limitu** — „Otevřít prohlížeč web-grab“ nyní ověří, že se prohlížeč skutečně otevřel, a pokud ne, ukáže důvod, který uvedl. Nové tlačítko „Otevřít LegatorOCR“ vedle možností OCR otevře okno LegatorOCR. Dlouhou úlohu nebo chat (velký model nad velkou skupinou může trvat mnoho minut) už stránka po 10 minutách nezastaví zprávou „Operace byla přerušena“: počítá se jen vlastní limit enginu a časovač ukazuje, jak dlouho už běží.
- **LegatorOCR si najde cestu a čte široké skeny celé** — CartaColibri nyní hledá LegatorOCR vedle sebe, ve složce `App` a ve složkách rozbaleného stažení a všimne si kopie, kterou přidáš, bez restartu. Široké skeny JPG se už nerozřezávají na dvě části, takže se neztrácejí řádky, a skenované PDF se čtou pomocí OCR, i když je nainstalován poppler. „Otevřít LegatorOCR“ také vytvoří složku `from-legatorocr`, která patří do tvé knihovny: ulož tam PDF nebo text a při příštím indexování se připojí ke knihovně.
- **Ukládej z LegatorOCR rovnou do své knihovny** — Když se LegatorOCR otevře z CartaColibri, jeho nabídka Soubor nyní nabízí „Uložit PDF do knihovny CartaColibri“. PDF se uloží do složky `from-legatorocr` tvé knihovny bez dialogu pro výběr souboru (existující název dostane -2, -3, … takže se nic nepřepíše) a zaindexuje se spolu s ostatními. To vyžaduje sestavení LegatorOCR, které novou položku nabídky obsahuje; starší verze stále fungují, jen do té složky ukládáš ručně.
- **Řaď knihovnu i výsledky podle libovolného sloupce** — Klikni na záhlaví sloupce v seznamu knihovny nebo ve výsledcích hledání a seřadíš je: název od A do Z, typ, velikost (největší první) nebo umístění. Druhé kliknutí pořadí obrátí, třetí obnoví původní pořadí (u výsledků: podle relevance). Šipka v záhlaví ukazuje směr, záhlaví fungují s klávesnicí (Tab, pak Enter nebo mezerník) a čtečky obrazovky pořadí oznamují.
- **Co uloží LegatorOCR, se do knihovny připojí samo, a dokumenty můžeš přejmenovat** — Soubory uložené LegatorOCR do složky `from-legatorocr` v knihovně se nyní zachytí automaticky: během několika sekund po dokončení souboru se zaindexuje, objeví se v seznamu a zpráva řekne, kolik jich přibylo. Není třeba mačkat „Aktualizovat index“. Nové tlačítko Přejmenovat vedle Smazat vybrané přejmenuje samotný soubor v jeho vlastní složce (přípona se zachová, už obsazený název se odmítne) a položka v knihovně i každá skupina, která ji uvádí, se přizpůsobí, takže se nic neindexuje znovu.
- **Čti ručně psané dopisy a ponech jen události** — Zapni „Číst rukopis“ (v bočním panelu nebo `--handwriting`, nebo `CARTACOLIBRI_HANDWRITING=1`) a fotografie či skeny ručně psaných dopisů se odešlou tvému vlastnímu AI enginu, který se na obrázek podívá a text zapíše; tento text se zaindexuje a lze v něm hledat jako v kterémkoli dokumentu. Pokud model obrázky nevidí, použije se běžné OCR. Nová úloha Dopisy: jen události (`cartacolibri task letters`) pak napíše shrnutí, které ponechá jen to, co se stalo — kdo, co, kdy, kde — a vynechá pozdravy, pocity a názory; slovo, které model nepřečetl, zůstane [illegible] a nikdy se nehádá. Model je první, který tvůj engine uvádí, nebo `COLI_VISION_MODEL`. Aby se četlo co nejlépe, obraz se nejprve vyrovná a jeho stíny se vyrovnají, vysoké stránky se rozřežou na překrývající se proužky, každá stránka se čte dvakrát (vylepšená a prostá) a obě čtení se porovnají slovo po slovu; pochybná slova se označí [?word] a jména, čísla a data se nikdy nehádají. Nejlepší vizuální model, který tvůj engine uvádí, se vybere sám, seznam jmen a míst v `handwriting-words.txt` (jedno na řádek, ve složce dat CartaColibri) modelu pomáhá je správně napsat, `COLI_HANDWRITING_LANG` mu sdělí jazyk a každé čtení se uchovává, takže se stránka nikdy nečte dvakrát. Fungují i obrázky TIFF a BMP a `COLI_HANDWRITING_QUALITY=fast` vyměňuje důkladnost za rychlost. Obrázky se odesílají jen enginu na tomto počítači nebo v tvé místní síti (kamkoli jinam je třeba `COLI_ALLOW_CLOUD=1`), prázdná stránka se modelu nikdy neodešle a stránka, která selže v polovině, pokračuje tam, kde skončila.
- **Rukopis: křivé, převrácené a linkované stránky se čtou lépe** — Stránka vyfocená našikmo se nejprve vyrovná, linky sešitu se odstraní a stůl i prázdné okraje se oříznou, takže písmo vyplní obrázek. Pokud první proužek nevypadá jako jazyk, vyzkouší se stránka otočená o čtvrt, půl a tři čtvrtě otáčky a ponechá se nejlepší poloha: fotografie pořízená na výšku či naležato nebo sken vložený vzhůru nohama se už nevrátí jako nesmysl. Vysoké stránky se řežou mezi řádky textu, nikdy skrz řádek, a čtení každého proužku se porovnávají samostatně, takže dlouhá stránka se kontroluje řádek po řádku. Jména z `handwriting-words.txt` se vrátí do tvého pravopisu, když je čtení napsalo bez diakritiky nebo o jedno písmeno vedle, rumunské ș a ț vždy vyjdou s čárkou (nikdy s cedillou), kecy modelu, nekonečné opakování a neviditelné znaky se odstraní a prompt nyní zná písmo a starý pravopis jazyka (Kurrent pro němčinu, starší rumunština). Pro nejpečlivější čtení nastav `COLI_HANDWRITING_QUALITY=max`: třetí, vysoce kontrastní čtení, každé ze tří zadané jiným způsobem (písmeno po písmenu, nejdřív číslice a data) a hlasování.
- **Postranní tlačítka pro LegatorOCR, historii chatu a zálohu knihovny; rychlejší u velkých knihoven** — Tři nová tlačítka v postranním panelu: „Otevřít LegatorOCR“ (přesunuto tam z panelu knihovny), „Historie chatu“ (otevře chat u tvých dřívějších konverzací) a „Záloha knihovny“. Okno zálohy stáhne zálohu a nově ji umí i vrátit: vyber zip, hned se zkontroluje a obnoví se při příštím spuštění CartaColibri; do té doby můžeš obnovení zrušit. Knihovna s tisíci dokumentů se otevírá rychleji: seznam vytvoří prvních 300 řádků a další přidává při posouvání, a dva obrázky stránky jsou mnohem menší.

## Novinky ve verzi 0.2.0-alpha.2

- **Adresa enginu prostě funguje** — `http://127.0.0.1:8000` i `http://127.0.0.1:8000/v1` jsou v pořádku. CartaColibri čte seznam modelů z `/v1/models`, načtený model si vybere sama a už nepotřebuje stránku `/health`. Tím se opravuje zpráva „AI engine neběží (404)“.
- **Tvou AI si najde sama** — CartaColibri hledá běžící engine na tomto počítači: vlastní nastavení Colibri Companion, soubor pro vyhledání, pak obvyklé místní porty (8000, 8080, 11434, 1234, 8001, 5000). Zkoušejí se jen adresy loopback. Otevři ⚙ a uvidíš, co se našlo, nebo stiskni „Spustit Colibri Companion“.
- **Živý stav a rychlost** — Záhlaví ukazuje běžící model a zda byl nalezen automaticky, obnovuje se každých pár sekund. Pod každou odpovědí vidíš využité tokeny a rychlost; pod 3 tokeny/s dostaneš tip vybrat menší model. Požadavky jdou enginu jeden po druhém.
- **Webové stránky z dialogu importu** — V části „Přinést věci dovnitř“ ustoupily novinkové kanály web-grabu: vlož adresu a ulož stránku jako jeden samostatný soubor HTML nebo MHTML do své knihovny. Kanály tam stále jsou, jen složené.
- **Tři tlačítka v prohlížeči web-grab** — „Uložit do složky“ uchová textovou kopii ve tvé knihovně, „Stáhnout HTML webu“ uloží stránku (Shift+klik pro MHTML), „PDF“ ji vytiskne do PDF. PDF je v Linuxu tiché; ve Windows a macOS se otevře dialog tisku a ty zvolíš „Uložit jako PDF“.
- **Uložené stránky jsou prohledávatelné** — Soubory `.mhtml` a `.html` se indexují se správnou znakovou sadou, takže uloženou stránku najdeš jako jakýkoli dokument. Části stránky, které leží na soukromých adresách, se nikdy nestahují ani neodkazují.

## Rychlý start

Sestav ji (nebo si stáhni přenosný zip) a spusť místní stránku. Pro úlohy s AI spusť také engine Colibrì s modelem, který se vejde do tvé RAM (viz jeho dokumentace):

```bash
git clone https://github.com/chiuta/CartaColibri
cd CartaColibri
cargo build --release                       # Rust 1.90+, or use the portable zip
./target/release/cartacolibri serve         # then open http://127.0.0.1:8765/
coli web --model ~/colibri-models/<model>   # Colibrì engine, only for the AI tasks
```

Nebo použij příkazovou řádku, bez modelu, abys to vyzkoušel(a) (`--mock` je offline záloha):

```bash
cartacolibri add ~/Documents
cartacolibri search "contract*" --ext pdf,docx
cartacolibri group set Contracts ~/Documents/contracts
cartacolibri synthesize "payment terms" --group Contracts --save --mock
cartacolibri grab https://example.org/article      # web-grab (command line)
cartacolibri-browser https://example.org           # web-grab (browser)
```

## Další příkazy

| Příkaz | Co umí |
|---|---|
| `start [--folder F] [--port N] [--no-open] [--no-serve]` | Vedený start: vyber složku, zaindexuj ji, otevři webovou stránku. |
| `doctor` | Zkontroluje engine, OCR, nástroje pro PDF, disk a port a vypíše přesnou nápravu každého problému. |
| `add FOLDER`, `remove FOLDER`, `folders`, `index [FOLDER]`, `problems` | Zaregistruje nebo zapomene složku (soubory se nikdy nedotknou), vypíše složky, znovu zaindexuje a vypíše soubory, které nešlo přečíst. |
| `watch [--interval S]` | Udržuje index aktuální: prochází složky znovu každých S sekund. |
| `search QUERY [--ext pdf,txt] [--min-kb N] [--max-kb N] [--path P] [--group G] [--mode bm25\|semantic\|hybrid] [--json]` | Prohledává knihovnu. Slova, „fráze“, prefix*, AND/OR/NOT a filtry přímo v dotazu: `ext:pdf` `path:contracts` `size:>1mb` `after:2025-01` `before:2025-06-30` `re:INV-\d+`. |
| `list [--group G] [--json]`, `group set/list/show/rm/from-search` | Vypisuje dokumenty; skupiny jsou pojmenované sady dokumentů, které můžeš prohledávat nebo se na ně ptát. |
| `summarize`, `extract`, `synthesize` (same options as `task`, with `--fields`) | Zkratky pro tři hlavní úlohy: shrnout každý dokument, vytěžit pole nebo spojit několik dokumentů do jedné odpovědi. |
| `grab URL`, `bookmarklet` | Uloží webovou stránku do knihovny (HTML, MHTML nebo PDF); bookmarklet to dokáže z jakéhokoli prohlížeče. |
| `serve [--port N] [--url ENGINE]` | Spustí webovou stránku na tomto počítači (http://127.0.0.1:PORT). |
| `completions bash\|zsh\|fish\|powershell`, `import-json FILE` | Vypíše skript pro doplňování tabulátorem pro tvůj shell; znovu importuje štítky, hvězdičky, poznámky a skupiny exportované jako JSON. |
| `task NAME [request] --group G \| --tag T \| --query Q [--mock] [--verify] [--lang xx] [--save md\|html\|txt]` | 14 úloh (compare, timeline, glossary, outline, actions, faq, flashcards, quiz, translate, explain, contradictions, summarize, extract, synthesize); `--verify` označí věty, jejichž `[S#]` text nepodporuje |
| `chat [--group G] [--since DATE] [--until DATE] [--lang xx] [--fallback]` | víceotáčkové otázky nad tvou knihovnou; odpovědi jsou citované, nebo řeknou „v tvých dokumentech nenalezeno“ |
| `tag add/rm/list/show`, `star [--off]`, `note` | tvá vlastní organizace, zachovaná i po novém indexování |
| `saved add/list/run/rm` | uložená hledání / chytré kolekce |
| `recent`, `related PATH` | co jsi nedávno otevřel(a); podobné dokumenty |
| `export [--saved NAME] --format md\|csv\|json\|zip` | sdílej skupinu, štítek nebo uložené hledání s citacemi |
| `backup OUT [--index]`, `backup-check ZIP`, `restore ZIP` | záloha v jednom souboru s kontrolními součty; zkontroluj ji; obnov ji |
| `verify [--repair]` | zkontroluje index; s `--repair` ho znovu sestaví z tvých souborů |
| `stats`, `timeline` | čísla o tvé knihovně; dokumenty podle měsíců |
| `import PATH` | záložky `.html`, složka Obsidian, `.bib`, Pocket/Raindrop `.csv`, Evernote `.enex` |
| `feeds add/list/rm/poll`, `feeds opml-import/opml-export` | odběry RSS/Atom uložené jako poznámky |
| `webwatch`, `history` | sledované webové stránky s rozdílem; volitelná historie procházení |
| `forget PATH… \| --list \| --undo PATH…` | Odstraní soubory z knihovny natrvalo (stejně jako „Smazat vybrané“ na webové stránce): samotných souborů se nikdo nedotkne a nové indexování je nevrátí. `--list` je zobrazí, `--undo` je pustí zpět. |
| `providers [--json]` | Vypíše chatovací služby, které můžeš připojit (Ollama, LM Studio, openset-llm, Locally Uncensored, Mistral, OpenAI, Gemini, Cohere, NVIDIA, Claude, Meta) a které jsou připravené. Použij jednu pomocí `--provider NAME[:MODEL]` u `chat`, `task`, `summarize`…; cloudové vyžadují také `--allow-cloud` a klíč, protože se jim tvé pasáže odesílají. |
| `versus "QUESTION" [--providers mock,colibri,ollama:llama3.2,mistral:MODEL…] [--group G] [--lang xx] [--allow-cloud] [--json]` | Zeptá se několika modelů na stejnou otázku nad stejnými pasážemi a porovná je: čas, délku, citace a kolik citací vypadá nepodloženě, pak každou odpověď. |
| `digest NAME [--every MIN] [--out FILE.md] [--summarize] [--all] [--mail-to ADDR [--sendmail]]` | Znovu spustí uložené hledání a nahlásí jen dokumenty, které jsou nové od posledně; opakuje, připojuje do souboru, shrnuje tvou místní AI nebo uloží e-mailový soubor do složky odchozí pošty. |
| `entities [--kind email\|url\|money\|date\|phone] [--group G] [--json]` | Každý e-mail, odkaz, peněžní částka, datum a telefonní číslo, které tvé dokumenty zmiňují, s dokumenty, v nichž se objevují. |
| `compare A B [--json]` | Porovná dva dokumenty větu po větě: jak jsou si podobné a co je jen v jednom z nich (A a B jsou cesty nebo jejich konce). |
| `conflicts [--group G] [--json]` | Dvojice vět v různých dokumentech, které se shodují kromě čísla nebo data (500 vs 550): kandidáti ke kontrole, ne verdikty. |
| `dupes [--group G] [--min 0.6] [--json]` | Najde dokumenty, které jsou navzájem kopiemi nebo téměř kopiemi (exporty, koncepty, tentýž soubor uložený dvakrát), s mírou podobnosti a tím, kolik menšího je uvnitř druhého. |
| `chronology [--group G] [--limit N] [--json]` | Každá datovaná věta knihovny v časovém pořadí s dokumentem, z něhož pochází (data jako 2025-03-12, 12.03.2025 nebo 12/03/2025, nejdřív den; nebo s názvem měsíce v kterémkoli z 8 jazyků: 12 March 2025, 12 martie 2025). Měsíční počet dokumentů je `timeline`. |
| `embed [--embed-model M] [--batch 32] [--limit N] [--reset] [--mock] [--json]` | Připraví hledání podle významu: embedding model tvého místního enginu převede každou pasáž na vektor uložený ve vlastním indexu knihovny. Přírůstkově (jen nové nebo změněné pasáže), s možností pokračovat (`--limit`) a nic neopustí tvůj počítač. Pak `search --mode semantic` nebo `--mode hybrid` (slova a význam spojené) najde texty, které používají jiná slova než tvá otázka. |
| `eval FILE [--modes bm25,semantic,hybrid] [--json]` | Měří, jak dobře hledání najde to, co očekáváš. FILE má jednu otázku na řádek s očekávanými soubory (`question<TAB>file1,file2`) nebo je JSON (`[{"q": "...", "expect": ["lease.txt"]}]`). Vypíše hit@1, hit@5, hit@10 a MRR pro každý režim a otázky, které nebyly nalezeny. |
| `topics [--json]` | Seskupí dokumenty podle toho, o čem jsou (jejich nejcharakterističtější slova). |
| `dossier TERM [--json]` | Vše, co knihovna říká o jménu nebo pojmu: pasáže podle dokumentů plus data a částky v nich nalezené. |
| `changes --since DATE [--json]` | Dokumenty změněné od data (YYYY, YYYY-MM nebo YYYY-MM-DD), nejnovější první. |
| `factcheck FILE\|- [--json]` | Zkontroluje tvůj text podle knihovny: každá věta se označí jako podložená, částečná, čísla se liší nebo nenalezena, s nejlepším dokladem. |
| `mcp [--url ENGINE] [--mock]` | Server MCP přes stdio, aby jiné aplikace s AI mohly v tvé knihovně hledat, číst, ptát se, ověřovat fakta a vyhledávat spisy (jen pro čtení). |
| `exam [--n 40] [--group G] [--modes bm25,semantic,hybrid] [--answers N] [--json]` | Vlastní zkouška knihovny: otázky vytvořené z vět tvých dokumentů oznámkují každý režim hledání, se známkou od 1 do 10 a s radou. `--answers N` navíc položí N otázek chatu a ohlásí, jak dobře jsou odpovědi podložené. |
| `gaps [--group G] [--json]` | Co chybí, bez AI: dokumenty zmíněné, ale chybějící, díry v číslovaných názvech souborů, měsíce bez jediného dokumentu. |
| `ladder "QUESTION" [--small NAME:MODEL]… [--min 60] [--group G] [--lang xx] [--receipt FILE] [--json]` | Odpovědi stoupající jen tak vysoko, jak je třeba: nejdřív offline bez modelu, pak modely `--small`, pak hlavní model; řekne, která příčka odpověděla. |
| `night status`, `night run [--max N] [--minutes M] [--quick]`, `night show PATH`, `night ask "QUESTION"` | Noční směna: karta pro každý nový dokument (shrnutí, otázky, na které odpovídá, data, částky, kontakty); `night ask` odpovídá z karet okamžitě, bez modelu. |
| `receipt make "QUESTION" [--out FILE]`, `receipt check FILE [--root DIR] [--json]` | Stvrzenka obsahuje otázku, citované pasáže a kontrolní součet SHA-256 každého zdrojového souboru; `receipt check` ji ověří bez AI a bez knihovny. Není to podpis. |
| `standing add NAME "QUESTION"`, `standing list`, `standing rm NAME`, `standing run [NAME] [--every MIN] [--json]` | Stálé otázky: `run` na ně odpoví znovu a ohlásí jen to, co se v odpovědi změnilo. |
| `devil "STATEMENT" [--group G] [--json]` | Ďáblův advokát: co tvrzení podporuje a co mluví proti němu (jiné číslo, zápor), s nezávislými dokumenty na každé straně. Bez modelu; není to verdikt. |
| `xsearch "QUESTION" [--langs hu,de] [--tr "hu: …; de: …"] [--gloss] [--group G] [--json]` | Zeptej se v jednom jazyce, najdi ve všech: otázka se hledá v každém jazyce tvých dokumentů, přeložená tvým enginem nebo tebou (`--tr`); `--gloss` přeloží nalezené pasáže. |
| `locate PATH "PASSAGE" [--json]` | Kde na stránce pasáž stojí: stránka a jeden obdélník na řádek. Obrázky potřebují tesseract, soubory PDF s textovou vrstvou potřebují poppler. |
| `hand correct WRONG RIGHT [--hand NAME]`, `hand assign PATH NAME`, `hand forget WRONG`, `hand list`, `hand reread PATH` | Profily rukopisu: opravené slovo se použije pro další stránky téhož pisatele; `reread` nechá dokument přečíst znovu při příštím `index`. |
| `trail PATH [--json]` | Nit dokumentu: jak se dostal dovnitř a co se s ním od té doby stalo; odvozené kroky jsou označené jako odhady. |
| `lend serve [--port 8766] [--bind 127.0.0.1]`, `lend token`, `lend pending`, `lend approve ID [--only 1,3]`, `lend deny ID` | Umožní jiné CartaColibri ve tvé síti zeptat se tvé knihovny; předají se jen pasáže, které schválíš, nikdy soubor ani cesta ke složce. Prosté HTTP: používej to v síti, které důvěřuješ. |
| `borrow URL "QUESTION" --token TOKEN [--wait 120] [--json]` | Položí otázku jiné knihovně CartaColibri a počká na pasáže, které její majitel schválí. |

## Jak do sebe vše zapadá

Vrstva 0 — tvé složky (jen pro čtení) → RAG-fetch — index, hledání, skupiny → RAG-CARTA — úlohy s AI přes engine Colibrì.

## Často kladené otázky

**Co znamená „lokální“?**  
Všechno běží na tvém vlastním počítači: stránka, vyhledávací index i model AI. Funguje to i s odpojeným síťovým kabelem. Jedinými výjimkami jsou web-grab, který stahuje webové stránky, o které požádáš, a volitelná kontrola nové verze (`cartacolibri doctor --check-update`), která se spustí jen na tvou žádost.

**Odesílají se mé údaje někam?**  
Ne. Žádný cloud, žádný účet, žádná telemetrie a žádná analytika. Z tvého počítače odchází jen to, o co výslovně požádáš: například webové stránky, které stahuje web-grab, nebo při `cartacolibri doctor --check-update` požadavek na api.github.com (který vidí tvou IP adresu) kvůli zjištění nové verze. Podrobnosti jsou v části „Soukromí a bezpečnost“.

**Colibrì neběží. Můžu to přesto používat?**  
Ano. Knihovna a hledání nikdy model nepotřebují. Pro shrnutí, vytěžení a syntézu zaškrtni **Offline režim (bez modelu)** (`--mock` v příkazové řádce): dostaneš prostou odpověď sestavenou z tvých souborů, s citacemi, ale bez skutečného vyjadřování AI. Pro skutečné odpovědi spusť engine Colibrì.

**Co je Colibrì a potřebuji ho?**  
[Colibrì](https://github.com/JustVugg/colibri) je samostatný místní engine, který spouští jazykový model. Potřebuješ ho jen pro odpovědi AI. Vyber model, jehož soubor je menší než tvá volná RAM, a začni s malým. Viz vlastní dokumentace Colibrì.

**Jaké soubory umí číst?**  
Texty a poznámky (txt, md, rst, log, csv, json, yaml, html, rtf), soubory PDF, Word, OpenDocument, PowerPoint a Excel (docx, odt, pptx, xlsx), epub a se zapnutým OCR také obrázky a skenovaná PDF. Dále e-maily (eml, mbox), kalendáře a kontakty (ics, vcf), archivy zip, tar a tar.gz, tabulky a prezentace OpenDocument (ods, odp) a staré soubory doc, xls a ppt, pokud je nainstalován antiword, catdoc nebo LibreOffice.

**A co skeny a fotografie dokumentů?**  
Zapni OCR (`--ocr` nebo `CARTACOLIBRI_OCR=1`). Vyžaduje nainstalovaný `tesseract` na tvém počítači a pro skenovaná PDF také `pdftoppm`. Stránka ti řekne, když tesseract chybí.

**Jak aktualizuji?**  
Přenosná verze: stáhni novější zip a rozbal ho. Ze zdrojového kódu: `git pull` a pak `cargo build --release`. Tvá data v `~/.cartacolibri` zůstanou, kde jsou, a index se obnoví sám, jen pro to, co se změnilo.

**Jak odstraním všechno?**  
Smaž složku programu a pak smaž složku stavu `~/.cartacolibri` (nebo kam ukazuje `CARTACOLIBRI_HOME`). To je vše: tvých vlastních dokumentů se nikdo nedotkl.

**Je něco zvláštního ve Windows nebo macOS?**  
Přenosný zip existuje pro obojí, ale nejlépe otestovaný je Linux. Prohlížeč web-grab se kompiluje v CI pro Windows a macOS a nikdy tam nebyl spuštěn ručně. Windows pro něj potřebuje runtime WebView2. Pokud tě systém požádá o potvrzení otevření staženého programu, potvrď jen tehdy, když jsi ho získal(a) ze stránky projektu.

**Je to stabilní?**  
0.2.0 je první stabilní vydání: jádro funguje a je otestované a automatické kontroly na GitHubu procházejí na Linuxu, Windows i macOS. Prohlížeč web-grab se ale na Windows ani macOS dosud nikdy nespouštěl ručně. Počítej s tím, že se mohou objevit drobné nedostatky, a dej nám o nich vědět.

**Umí hledat podle významu, nejen podle slov?**  
Ano, volitelně. Spusť jednou `cartacolibri embed`: embedding model tvého místního enginu převede každou pasáž na čísla, uložená v tvém vlastním indexovém souboru (později se předělají jen nové nebo změněné pasáže). Pak `search --mode hybrid` (nebo `semantic`) najde text, i když používá jiná slova než tvá otázka. Vyžaduje embedding model v enginu (pro Ollama: `ollama pull nomic-embed-text`). Bez něj hledání podle slov funguje úplně jako dřív. `cartacolibri eval` měří, jak dobře každý režim najde to, co očekáváš.

**Co neumí?**  
Nemá žádné agenty, kteří by jednali sami od sebe, žádné vyhledávání na webu, žádné uživatelské účty, žádnou mobilní aplikaci a žádnou synchronizaci mezi počítači. Vyhledávání slov je přesné, ale nástroje pro rozbor (rozpory, duplicity, chronologie, jména a čísla) fungují na pravidlech pro slova a čísla, ne na porozumění: ukazují, co zkontrolovat, nejsou to verdikty. Odpovědi jsou jen tak dobré, jak dobrý je model, který spouštíš lokálně. Těch 8 překladů nezkontrolovali rodilí mluvčí a projekt je mladý. Pošta ve formátech .msg a .pst se nečte (exportuj ji do .eml nebo .mbox) a audio ani video se nepřepisuje.

**Jak štítky, hvězdičky a poznámky přežijí nové indexování?**  
Neukládají se do vyhledávacího indexu. Žijí v malém vlastním souboru `organize.json` ve tvé složce `<home>`, svázané s cestou každého dokumentu. Takže **Aktualizovat index**, úplné přeindexování a dokonce i **Zkontrolovat/Opravit** (které index znovu sestaví) je nechají nedotčené. Pokud soubor přejmenuješ nebo přesuneš, počítá se jako nový dokument, takže štítky zůstanou u staré cesty.

**Jak zálohovat a obnovovat?**  
Otevři **Statistiky** a stiskni **Stáhnout zálohu** (zaškrtni políčko pro zahrnutí indexu) nebo spusť `cartacolibri backup my.zip`. Je to jediný zip s kontrolními součty, který obsahuje tvé štítky, poznámky, skupiny, uložená hledání a importované poznámky, nikdy tvé původní dokumenty. `cartacolibri backup-check my.zip` ho otestuje a `cartacolibri restore my.zip` vrátí všechno zpět. Zip uchovávej jinde než na tomto počítači.

**Jak importuji záložky, Obsidian nebo Zotero?**  
Klikni v Knihovně na **Přinést věci dovnitř** nebo spusť `cartacolibri import PATH`. Rozumí exportu záložek prohlížeče (`.html`), složce trezoru Obsidian, souboru Zotero/BibTeX `.bib`, souborům Pocket nebo Raindrop `.csv` a exportům Evernote `.enex`. Každá položka se stane malou poznámkou ve tvé knihovně, kterou můžeš prohledávat, označovat štítky a citovat. Tvé originály se jen čtou.

**Jak fungují kanály?**  
V **Přinést věci dovnitř → Novinkové kanály** vlož adresu RSS nebo Atom a stiskni **Odebírat**. Když stiskneš **Zkontrolovat teď** (nebo spustíš `cartacolibri feeds poll`), nové položky se uloží jako poznámky a zaindexují, takže v nich můžeš hledat a ptát se na ně. Nic neběží samo na pozadí. Své odběry můžeš importovat a exportovat jako OPML.

**Co dělá „ověřit citace“?**  
Poté, co AI odpoví, CartaColibri znovu přečte každou větu. Pokud věta nemá citaci `[S#]` nebo citovaný zdroj ve skutečnosti neobsahuje to, co věta říká, označí se `[unsupported]`. Je to rychlá záchranná síť, ne záruka: u všeho důležitého si zdroj stejně otevři.

**Proč byla webová stránka odmítnuta?**  
web-grab stahuje jen veřejné stránky. Adresy na tvém vlastním počítači nebo v soukromé síti (`localhost`, `192.168.x.x`, `10.x.x.x` a podobně) se odmítají, takže ho webová stránka nikdy nemůže napálit, aby četl tvé interní služby. Pokud to opravdu chceš, například pro svůj vlastní intranet, spusť CartaColibri s `CARTACOLIBRI_GRAB_LOCAL=1`.

## Když něco nejde

Nejprve zkus `cartacolibri doctor`: zkontroluje tvé nastavení a řekne ti, co opravit.

| Příznak | Pravděpodobná příčina | Co dělat |
|---|---|---|
| `cartacolibri: command not found` | Složka programu není ve tvé proměnné PATH. | Spusť ho s plnou cestou, například `./target/release/cartacolibri`, nebo použij spouštěč z přenosného zipu. |
| Stránka se neotevře na `http://127.0.0.1:8765/` | Místní stránka neběží, nebo je port obsazený. | Spusť `cartacolibri start`. Pokud je port zaneprázdněný, spusť `cartacolibri serve --port 8766` a otevři tuto adresu. |
| Nevíš, co je špatně | V nastavení něco chybí. | Spusť `cartacolibri doctor`: zkontroluje nastavení a řekne ti, co opravit. |
| Úlohy s AI hlásí, že se nemohou připojit ke Colibrì | Engine Colibrì neběží, nebo naslouchá na jiné adrese (výchozí `http://127.0.0.1:8000`). | Spusť ho (`coli web --model ~/colibri-models/<model>`) nebo zadej jeho adresu pomocí `--url`. Mezitím zaškrtni **Offline režim (bez modelu)**. |
| Nové soubory se ve vyhledávání neukazují | Index je zatím nevidí. | Klikni na **Aktualizovat index** nebo spusť `cartacolibri index`. `cartacolibri watch` ho udržuje aktuální automaticky. |
| Některé soubory jsou uvedeny pod „Vynechané soubory“ | Jsou poškozené, chráněné, nepodporované nebo jde o skeny. | Spusť `cartacolibri problems` a uvidíš proč. U skenů zapni OCR. |
| Skeny a obrázky nedávají žádný text | OCR je vypnuté, nebo není nainstalován `tesseract`. | Nainstaluj `tesseract` (a `pdftoppm` pro PDF) a přidej `--ocr`, nebo nastav `CARTACOLIBRI_OCR=1`. |
| Odpověď říká NOT FOUND | Vybrané soubory to neobsahují. Je to záměr: nikdy nehádá. | Zkontroluj, zda je vybrána správná skupina, přeformuluj otázku nebo přidej do skupiny chybějící soubory. |
| Prohlížeč web-grab se neotevře | Chybí součást systému. | Linux: nainstaluj `libwebkit2gtk-4.1`. Windows: nainstaluj runtime WebView2. Mezitím `cartacolibri grab URL` funguje i bez něj. |
| Tvůj vlastní skript dostane `403 missing X-Colibri-UI header` | Je to bezpečnostní kontrola, ne chyba. | Posílej hlavičku `X-Colibri-UI: 1` s každým voláním `/carta/*`. |
| Index vypadá rozbitě: divné výsledky, chybějící soubory, chyba týkající se databáze | Soubor indexu byl poškozen (například pádem nebo plným diskem), nebo se rozešel s tvými složkami. | Otevři **Statistiky**, stiskni **Zkontrolovat index** a pak **Opravit index**, nebo spusť `cartacolibri verify --repair`. Index se znovu sestaví z tvých souborů; tvé štítky, poznámky a skupiny zůstanou zachovány. |
| Soubor byl vynechán, protože byl „příliš pomalý“ | Čtení trvalo déle než časový limit (výchozí 120 sekund), obvykle jde o obří nebo poškozené PDF nebo velmi velký sken. | Zvyš limit, například `CARTACOLIBRI_EXTRACT_TIMEOUT=600`, a pak **Aktualizovat index**. Nebo soubor rozděl / znovu exportuj. Důvod je uveden pod „Vynechané soubory“. |
| „AI engine neběží … (404)“ | Adresa ukazuje na něco, co není engine, nebo není načten žádný model. | Otevři ⚙, stiskni „Najít engine“ a vyber adresu, kterou uvede; funguje `…:8000` i `…:8000/v1`. Ujisti se, že je v Colibri Companion načten model. |

## Slovníček jednoduše

- **Index** — Katalog slov uvnitř tvých souborů, vedený proto, aby hledání trvalo okamžik a nemuselo se znovu číst všechno.
- **RAG** — „Retrieval-augmented generation“: nejprve najít relevantní pasáže ve tvých souborech, pak nechat AI odpovídat jen podle nich.
- **Citace [S1]** — Značka jako [S1] nebo [S2] v odpovědi. Ukazuje na zdrojový soubor, z něhož věta pochází, takže ji můžeš ověřit.
- **Skupina** — Pojmenovaný seznam souborů (projekt, téma), který můžeš znovu a znovu prohledávat nebo se na něj ptát.
- **Brána** — Malá webová adresa (výchozí `http://127.0.0.1:8000`), přes kterou CartaColibri komunikuje s enginem Colibrì.
- **Snímek** — Uložená HTML kopie webové stránky, pořízená pokaždé, když ji uložíš pomocí web-grabu, takže si uchováš, co na ní ten den stálo.
- **Sledování** — Dvě věci: `cartacolibri watch` udržuje tvůj index aktuální a `cartacolibri webwatch` znovu stahuje stránky, které sleduješ, a ukazuje, co se změnilo.

## Soukromí a bezpečnost

- **Kde se věci ukládají.** Vše, co CartaColibri zapisuje, leží v jedné složce, `<home>`: ve výchozím nastavení `~/.cartacolibri`, nebo ve složce z `CARTACOLIBRI_HOME`. Uvnitř: `index.sqlite` (vyhledávací index), `groups.json`, `library/uploads/` (nahrané soubory), `outputs/` (výsledky, které jsi zvolil(a) uložit), `snapshots/` a `web.json` (uložené webové stránky), `highlights.json`, `watch.json`, `settings.json` a `clip.token` (tajemství pro bookmarklet: nesdílej ho).
- **Tvé originály jsou jen pro čtení.** CartaColibri tvé dokumenty čte a nikdy je nemění, nepřesouvá ani nemaže.
- **Stránka je jen lokální.** Server naslouchá pouze na `127.0.0.1`, takže se k němu jiné počítače v tvé síti nedostanou. Odmítá také požadavky, jejichž adresa nebo původ není lokální.
- **Hlavička `X-Colibri-UI`.** Každé volání, které stránka pošle vlastnímu serveru, nese tuto hlavičku. Webová stránka, kterou navštívíš na jiné kartě, ji přidat nemůže, takže nemůže přimět tvůj prohlížeč, aby za tvými zády šťouchal do místní aplikace.
- **Nic neopustí `127.0.0.1` kromě toho, o co požádáš.** Žádná telemetrie, žádná analytika, žádný cloud. web-grab stahuje jen adresy, které mu zadáš (a stránky, které jsi zvolil(a) sledovat), a `cartacolibri doctor --check-update` si od api.github.com vyžádá seznam vydání jen tehdy, když ho spustíš. Ani prezentační web nenačítá nic z jiných serverů.
- **Historie je ve výchozím stavu vypnutá.** Historie prohlížeče web-grab existuje, jen pokud ji zapneš (`cartacolibri history on`), zůstává na tvém disku a `cartacolibri history clear` ji smaže.

## Upřímný stav

CartaColibri je ve verzi **0.2** (první stabilní vydání): funguje, ale počítej s drobnými nedostatky a důležité věci si zálohuj. Linux je nejlépe otestovaná platforma: prohlížeč web-grab se tam v CI testuje sám. Na **Windows a macOS** se prohlížeč v CI sice sestaví, ale **nikdy nebyl ručně spuštěn**. Automatické kontroly na GitHubu (CI) procházejí na Linuxu, Windows i macOS. Tvé dokumenty jsou v bezpečí tak či tak, protože se pouze čtou. Přenosná stažení pro Linux, Windows a macOS najdeš na stránce **Releases** na GitHubu.

## Zabezpečení

Našel(a) jsi zranitelnost? Nahlas ji prosím soukromě, jak je popsáno v [SECURITY.md](../../SECURITY.md); neotvírej prosím nejdřív veřejné issue. Jak se server brání (jen loopback, hlavička `X-Colibri-UI`, žádné soukromé adresy ve web-grabu, originály jen pro čtení) je zapsáno v [docs/threat-model.md](../threat-model.md).

## Licence a poděkování

CartaColibri je vydána pod **licencí Apache-2.0**. Je to implementace v Rustu typu clean-room: s enginem [Colibrì](https://github.com/JustVugg/colibri) (JustVugg, Apache-2.0) komunikuje jen přes jeho veřejnou bránu HTTP a neobsahuje nic z jeho kódu. Vrstva indexu a hledání se řídí chováním popsaným ve veřejné příručce DocFetcheru; žádný kód z DocFetcheru se nepoužívá. Prohlížeč web-grab je postaven na vlastním webview operačního systému a neobsahuje žádný kód z Falkonu.

**Alexandru-Ionuț Chiuță** · **Alexandru Dumbrava** (spoluautor)

## Více

[Úplná dokumentace](../cartacolibri.md) · [Engine Colibrì](https://github.com/JustVugg/colibri) · [Přispívání](../../CONTRIBUTING.md) · [📄 Ilustrovaný návod v PDF](CartaColibri-Tutorial.cs.pdf)

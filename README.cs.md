<p align="center"><img src="assets/cartacolibri-logo.png" width="320" alt="CartaColibri — Místní AI knihovna"></p>

<p align="center"><b>Vaše dokumenty, prohledatelné a vysvětlené — 100 % lokálně.</b></p>

<p align="center">[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · <b>Čeština</b> · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)</p>

CartaColibri je místní AI knihovna postavená na enginu Colibrì. Indexuje složky, které si vyberete, umožňuje v nich vyhledávat bleskově a poté požádá místní jazykový model, aby shrnul, vytěžil z nich data nebo syntetizoval skupiny vašich souborů — vždy s odkazem na zdrojový soubor. Nic neopouští váš počítač a vaše originály se nikdy neupravují.

## Prvních 5 minut

Žádné zkušenosti nejsou potřeba. Tři kroky a budete mít prohledané a shrnuté vlastní soubory.

1. **Spusťte ji.** Rozbalte přenosný zip a spusťte spouštěč, nebo v terminálu zadejte `cartacolibri start`. Prohlížeč zobrazí místní stránku `http://127.0.0.1:8765/`.
2. **Přidejte složku.** Na stránce otevřete **Library**, zadejte cestu ke složce, například `~/Documents`, a klikněte na **Add folder**. První indexování velké složky může trvat několik minut. Vaše soubory se pouze čtou, nikdy se nemění.
3. **Hledejte, pak se ptejte.** Otevřete **RAG-fetch**, vyhledejte slovo, zaškrtněte několik souborů a vytvořte skupinu. Poté otevřete **RAG-CARTA**, zvolte **Summarize** a klikněte na **Run**. Nemáte ještě nainstalovaný žádný AI model? Zaškrtněte **Offline mode (no model)** a zkuste to i tak.

Dáváte přednost terminálu? Stejné tři kroky:

```bash
cartacolibri start                 # step 1 - leave this window open (use a second one for the rest)
cartacolibri add ~/Documents       # step 2
cartacolibri group set Demo ~/Documents
cartacolibri summarize "main points" --group Demo --mock   # step 3 - --mock = no AI model needed
```

## Co umí

- **Library** — každý místní dokument s jeho umístěním; přidávání a odebírání složek, nahrávání souborů, jejich prohlížení, volitelně uložení textu z OCR.
- **RAG-fetch** — inkrementální fulltextový index ve stylu DocFetcheru (slova, „fráze“, prefix*, AND/OR/NOT, filtry podle typu, velikosti, umístění) a opakovaně použitelné **skupiny** souborů.
- **RAG-CARTA** — tři místní úlohy nad skupinou: **summarize** (shrnout), **extract** (vytěžit; tabulka nebo JSON, „NOT FOUND“ místo domněnek), **synthesize** (syntetizovat; témata, společné body, rozpory). Každá odpověď cituje [S1], [S2]… a uvádí své zdroje.
- **Soukromí už v návrhu** — žádný cloud, žádná telemetrie; originály se pouze čtou. 27 jazyků: EN, RO, FR, IT, ES, PT, DE, HU, UK, TR, CRH, RU, SR, SK, BG, HR, EL, YI, CS, PL, HY, RUE, SQ, MK, RMY, EO, LA.
- **web-grab** — malý prohlížeč v Rustu (clean-room) s kartami, který zná vaši knihovnu: odznak, když je stránka už uložená (a když se změnila), související dokumenty při procházení, uložení jedním kliknutím, dotazy na váš místní Colibrì ohledně stránky — nebo napříč všemi otevřenými kartami, s citacemi. Příkaz a bookmarklet pokrývají další prohlížeče. Dále: 🖍 zvýrazněné pasáže uložené spolu se stránkou, 👁 sledované stránky s rozdílem toho, co se změnilo (`cartacolibri webwatch`), HTML snímek každého uložení, volitelná prohledatelná historie (`cartacolibri history on`), 🗂📝📊 shrnutí nebo vytěžení napříč kartami a `?question` v adresním řádku pro dotaz na celou vaši knihovnu.

## Pokročilé funkce

- **Find** — živý ukazatel průběhu při indexování; „měli jste na mysli…?“ při překlepech, s návrhy ve formě čipů, když nic nevyhovuje; seznam duplicit a srozumitelný důvod každého přeskočeného souboru. Filtry zadávejte přímo do pole (`ext:pdf`, `path:`, `size:>1mb`, data `after:`/`before:`, regulární výrazy `re:`), zaškrtnutím **Smart search** přidáte související slova a uvidíte, kolik nálezů má každý typ souboru.
- **Organize** — štítky, hvězdička a soukromá poznámka u každého dokumentu; přežijí opětovné indexování. Zobrazte související dokumenty, co jste nedávno otevřeli a nejčastěji, a ukládejte hledání jako chytré kolekce.
- **14 úloh** — compare, timeline, glossary, outline, actions, FAQ, flashcards, quiz, translate, explain, contradictions, plus summarize, extract a synthesize. Zaškrtněte **verify citations**, aby se označily věty, které zdroje nepodporují, a zvolte jazyk odpovědi.
- **Chat** — pokládejte doplňující otázky napříč celou knihovnou nebo jednou skupinou. Odpovědi citují své zdroje, nebo upřímně řeknou „not found in your documents“ místo hádání. Každá odpověď ukazuje skóre **Grounding** a označuje věty či čísla, které zdroje nepodporují. Zaškrtněte „Each question on its own“ pro režim bez paměti, nebo omezte dokumenty na časový rozsah.
- **Share and safeguard** — export skupiny, štítku nebo hledání jako Markdown, CSV, JSON nebo zip, s citacemi; pohled Stats s grafy a časovou osou; jednosouborová záloha (Backup) s kontrolními součty; Check/Repair pro index.
- **Bring things in** — import záložek prohlížeče, složky Obsidianu, Zotero/BibTeX, CSV z Pocket/Raindrop nebo exportů Evernote a sledování kanálů RSS/Atom (OPML dovnitř i ven): stanou se z nich prohledatelné poznámky. Indexují se také e-maily, kalendáře, titulky a notebooky.
- **Insight** — „Conflicts“ (stejná věta, jiné číslo nebo datum), „Topic map“ (bubliny), „What's new“ od určitého data, „Compare 2“ dokumenty, „Names & numbers“ (e-maily, odkazy, částky, data, telefony), „Dossier“ k určitému jménu a „Fact-check my text“ proti vaší knihovně.
- **Automate and connect** — `digest` znovu spustí uložené hledání a oznámí jen to, co je nové (opakování, připojení do souboru, shrnutí nebo uložení e-mailového souboru); `mcp` umožňuje jiným AI aplikacím ve vaší knihovně vyhledávat, číst, ptát se, ověřovat fakta a vyhledávat dossiery, pouze pro čtení.
- **Copies and dates** — „Duplicates“ (dokumenty, které jsou kopiemi nebo téměř kopiemi, s mírou podobnosti) a „Chronology“ (každá datovaná věta v časovém pořadí).

## Novinky ve verzi 0.2.0-alpha.13

- **Rukopis: šikmé, vzhůru nohama otočené a linkované stránky se čtou lépe** — Stránka vyfotografovaná našikmo se nejprve narovná, linky sešitu se odstraní a stůl i prázdné okraje se ořežou, takže písmo vyplní obrázek. Pokud první pruh nevypadá jako jazyk, stránka se vyzkouší otočená o čtvrt, půl a tři čtvrtě otáčky a ponechá se nejlepší poloha: fotografie pořízená na bok nebo sken založený obráceně se už nevrací jako nesmysl. Vysoké stránky se řežou mezi řádky textu, nikdy skrz řádek, a čtení každého pruhu se porovnává samostatně, takže dlouhá stránka se kontroluje řádek po řádku. Jména ze souboru `handwriting-words.txt` se vrátí k vašemu pravopisu, když je čtení napsalo bez diakritiky nebo s jedním chybným písmenem, rumunské ș a ț vždy vyjdou s čárkou (nikdy s cedillou), žvatlání modelu, nekonečné opakování a neviditelné znaky se odstraní a prompt nyní zná písmo a starší pravopis daného jazyka (Kurrent pro němčinu, starší rumunštinu). Pro nejpečlivější čtení nastavte `COLI_HANDWRITING_QUALITY=max`: třetí, vysoce kontrastní čtení, každé ze tří zadané jinak (písmeno po písmenu, nejprve číslice a data) a hlasování.

## Novinky ve verzích 0.2.0-alpha.3 až alpha.12

- **Filtry přímo v poli hledání** — Vedle svých slov napište `ext:pdf`, `path:contracts`, `size:>1mb`, `after:2025-01`, `before:2025-06-30` nebo `re:INV-\d+` (regulární výraz) a výsledky se zúží. Fungují na webové stránce, v příkazové řádce i přes API.
- **Smart search** — Zaškrtněte „Smart search“ a vaše místní AI přidá několik synonym a příbuzných slov (jako prosté OR, takže přesné shody se stále řadí první). Přidaná slova se zobrazí pod polem. Pokud neběží žádný engine, dostanete prostě běžné hledání.
- **Chat s jednou otázkou** — Zaškrtněte „Each question on its own“ a chat zapomene dřívější otázky: každá odpověď pochází pouze z vašich dokumentů, s jejich zdroji.
- **Server MCP pro jiné AI aplikace** — `cartacolibri mcp` umožňuje jiným AI aplikacím prohledávat vaši knihovnu, číst dokument a klást k němu otázky prostřednictvím Model Context Protocol. Je pouze pro čtení, běží na vašem počítači a dosáhne jen na dokumenty, které hledání vrátilo.
- **Přehled toho, co je nové** — `cartacolibri digest NAME` znovu spustí uložené hledání a oznámí jen dokumenty, které se objevily od minule. Přidejte `--every 60` pro hodinové opakování, `--out report.md` pro připojení do souboru a `--summarize` pro krátké shrnutí od vaší místní AI.
- **Vědět, jak moc odpovědi věřit** — Každá odpověď v chatu nyní ukazuje skóre „Grounding“: kolik z každé věty se skutečně nachází ve zdrojích, které cituje, spolu s větami k dvojí kontrole a čísly, která nejsou v žádném zdroji.
- **Porovnání dvou dokumentů a každé jméno a číslo** — Zaškrtněte dva dokumenty a stiskněte „Compare 2“, abyste viděli věta po větě, v čem se dvě verze liší. „Names & numbers“ vypíše každý e-mail, odkaz, peněžní částku, datum a telefonní číslo napříč vaší knihovnou a kde se vyskytuje. V příkazové řádce: `compare` a `entities`.
- **Odhalení rozporů, mapa témat, sledování změn** — „Conflicts“ vypíše věty v různých dokumentech, které se shodují kromě čísla nebo data (500 vs 550). „Topic map“ seskupí vaše dokumenty podle toho, o čem jsou. „What's new“ vypíše, co se změnilo od určitého data. V příkazové řádce: `conflicts`, `topics`, `changes --since`.
- **Ověřte fakta vlastního textu proti své knihovně** — Vložte koncept do „Fact-check my text“ a každá věta se označí jako podložená, částečně podložená, čísla se liší, nebo nenalezená, s nejlepším důkazem z vašich dokumentů. „Dossier“ shromáždí vše, co vaše knihovna říká o jménu nebo pojmu, s jeho daty a částkami. Jiné AI aplikace mají obojí k dispozici přes server MCP.
- **Dotaz na časové rozmezí a přehledy jako e-mailový soubor** — V chatu zvolte „Documents from … to …“ a odpověď pochází pouze z dokumentů změněných v tomto období (CLI: `chat --since --until`). Mapa témat je nyní obrázek z bublin, na které lze klikat. `digest --mail-to you@example.org` také uloží každý přehled jako e-mailový soubor do složky odchozích; přidejte `--sendmail`, abyste jej předali poštovnímu programu vašeho počítače. Nic jiného váš počítač neopouští.
- **Připojte známé chatovací služby a porovnejte je** — `cartacolibri providers` vypíše Ollama, LM Studio, Mistral, OpenAI, Gemini, Cohere, NVIDIA, Claude a Meta; `--provider NAME:MODEL` použije jednu z nich v chatu a úlohách a `versus` položí několika stejnou otázku nad stejnými pasážemi. Cloudové služby vyžadují `--allow-cloud` a klíč, protože se jim vaše pasáže odesílají.
- **Historie chatu a tlačítko k prohlížeči web-grab** — Pod chatem je nyní seznam vašich minulých konverzací: můžete v nich hledat, otevřít jednu a číst ji a pokračovat tam, kde jste skončili, nebo smazat jednu či všechny. Uchovávají se pouze ve vašem prohlížeči. V „Bring things in“ nové tlačítko otevře prohlížeč web-grab nad stejnou knihovnou. Můžete také uložit celou historii do jednoho souboru a znovu ji importovat; je to stejný otevřený formát, který používá Colibri Companion ([docs/CHAT-HISTORY.md](../CHAT-HISTORY.md)).
- **OCR přes LegatorOCR, „Delete selected“, srozumitelné důvody přeskočení** — Skeny a fotografie lze nyní číst přes LegatorOCR, stejný program, který používá Colibri Companion (tesseract stále funguje). Nové tlačítko „Delete selected“, `cartacolibri forget` a ✕ vedle přeskočených souborů je navždy odstraní z knihovny, aniž by se soubory dotkly. Důvody přeskočení souboru se nyní zobrazují ve vašem jazyce a limit velikosti 80 MB lze zvýšit pomocí CARTACOLIBRI_MAX_FILE_MB.
- **Hledání kopií a čtení knihovny jako časové osy** — „Duplicates“ vypíše dokumenty, které jsou kopiemi nebo téměř kopiemi, s mírou podobnosti. „Chronology“ seřadí každou datovanou větu vaší knihovny v čase, s dokumentem, z něhož pochází. V příkazové řádce: `dupes`, `chronology`.
- **Hledání podle významu, měření hledání, další formáty** — `embed` připraví vyhledávání podle významu pomocí embedding modelu vašeho místního enginu; `search --mode hybrid` pak najde texty, které používají jiná slova než váš dotaz, a `eval` měří, jak dobře každý režim nachází to, co očekáváte. Nové formáty: tar a tar.gz, tabulky a prezentace OpenDocument, soubory Office s makry a staré doc, xls a ppt přes antiword, catdoc nebo LibreOffice. Nástroje pro celou knihovnu (jména a čísla, kopie, rozpory, témata) se zrychlily z minut na méně než sekundu při 20 000 dokumentech a filtry nyní vidí celou knihovnu.
- **Tlačítka, která říkají pravdu, a konec 10minutového limitu** — „Open the web-grab browser“ nyní kontroluje, že se prohlížeč skutečně otevřel, a pokud ne, ukáže důvod, který uvedl. Nové tlačítko „Open LegatorOCR“ vedle voleb OCR otevře okno LegatorOCR. Dlouhá úloha nebo chat (velký model na velké skupině může trvat mnoho minut) už není stránkou zastaven po 10 minutách hlášením „The operation was aborted“: počítá se pouze vlastní limit enginu a časovač ukazuje, jak dlouho už běží.
- **LegatorOCR si najde cestu a čte široké skeny celé** — CartaColibri nyní hledá LegatorOCR vedle sebe, ve složce `App` a ve složkách rozbaleného stažení a všimne si kopie, kterou přidáte, bez restartu. Široké skeny JPG se už nerozřezávají na dvě části, takže se neztrácejí řádky, a skenované PDF se čtou přes OCR, i když je nainstalován poppler. „Open LegatorOCR“ také vytvoří složku `from-legatorocr`, která patří do vaší knihovny: uložte tam PDF nebo text a při dalším indexování se připojí ke knihovně.
- **Ukládání z LegatorOCR přímo do vaší knihovny** — Když se LegatorOCR otevře z CartaColibri, jeho menu File nyní nabízí „Save PDF to the CartaColibri library“. PDF se uloží do složky `from-legatorocr` vaší knihovny bez dialogu souboru (existující název dostane -2, -3, … takže se nic nepřepíše) a zaindexuje se spolu s ostatními. To vyžaduje sestavení LegatorOCR, které novou položku menu obsahuje; starší fungují dál, jen ukládáte do té složky ručně.
- **Třídění knihovny a výsledků podle libovolného sloupce** — Kliknutím na záhlaví sloupce v seznamu knihovny nebo ve výsledcích hledání je seřadíte: název A–Z, typ, velikost (největší první) nebo umístění. Druhé kliknutí pořadí obrátí, třetí obnoví původní pořadí (u výsledků: podle relevance). Šipka v záhlaví ukazuje směr, záhlaví fungují s klávesnicí (Tab, poté Enter nebo mezerník) a čtečky obrazovky pořadí oznamují.
- **Co LegatorOCR uloží, se do knihovny připojí samo, a dokumenty lze přejmenovat** — Soubory uložené LegatorOCR do složky `from-legatorocr` knihovny se nyní zpracují automaticky: během několika sekund po dokončení souboru se zaindexuje a objeví se v seznamu a zpráva řekne, kolik jich přibylo. Není třeba mačkat „Update index“. Nové tlačítko Rename vedle Delete selected přejmenuje samotný soubor v jeho vlastní složce (přípona se zachová, již obsazený název se odmítne) a záznam v knihovně i každá skupina, která jej uvádí, ho následují, takže se nic nezaindexuje znovu.
- **Čtení ručně psaných dopisů a ponechání jen událostí** — Zapněte „Read handwriting“ (v postranním panelu, nebo `--handwriting`, nebo `CARTACOLIBRI_HANDWRITING=1`) a fotografie či skeny ručně psaných dopisů se odešlou vašemu vlastnímu AI enginu, který se na obrázek podívá a text zapíše; tento text se zaindexuje a je prohledatelný jako každý dokument. Pokud model obrázky nevidí, použije se běžné OCR. Nová úloha Letters: events only (`cartacolibri task letters`) pak napíše shrnutí, které ponechá pouze to, co se stalo — kdo, co, kdy, kde — a vynechá pozdravy, pocity a názory; slovo, které model nepřečetl, zůstane [illegible] a nikdy se nehádá. Modelem je první, který váš engine uvádí, nebo `COLI_VISION_MODEL`. Aby se četlo co nejlépe, obrázek se nejprve narovná a vyrovnají se jeho stíny, vysoké stránky se řežou na překrývající se pruhy, každá stránka se čte dvakrát (vylepšená a prostá) a obě čtení se porovnávají slovo po slovu; pochybná slova se označí [?word] a jména, čísla a data se nikdy nehádají. Nejlepší vizuální model, který váš engine uvádí, se zvolí sám, seznam jmen a míst v `handwriting-words.txt` (jedno na řádek, v datové složce CartaColibri) pomáhá modelu je správně napsat, `COLI_HANDWRITING_LANG` mu sdělí jazyk a každé čtení se uchovává, takže se stránka nikdy nečte dvakrát. Fungují i obrázky TIFF a BMP a `COLI_HANDWRITING_QUALITY=fast` vymění pečlivost za rychlost. Obrázky jdou pouze enginu na tomto počítači nebo ve vaší místní síti (kamkoli jinam je třeba `COLI_ALLOW_CLOUD=1`), prázdná stránka se modelu nikdy neodešle a stránka, která selže v půli, pokračuje tam, kde skončila.

## Novinky ve verzi 0.2.0-alpha.2

- **Adresa enginu prostě funguje** — `http://127.0.0.1:8000` i `http://127.0.0.1:8000/v1` jsou v pořádku. CartaColibri čte seznam modelů z `/v1/models`, načtený model si zvolí sám a stránku `/health` už nepotřebuje. Tím je opravena zpráva „AI engine not running (404)“.
- **Najde vaši AI sám** — CartaColibri hledá na tomto počítači běžící engine: vlastní nastavení Colibri Companion, objevový soubor, poté obvyklé místní porty (8000, 8080, 11434, 1234, 8001, 5000). Zkoušejí se pouze loopback adresy. Otevřete ⚙, abyste viděli, co bylo nalezeno, nebo stiskněte „Start Colibri Companion“.
- **Živý stav a rychlost** — Záhlaví ukazuje běžící model a zda byl nalezen automaticky, obnovuje se každých několik sekund. Pod každou odpovědí vidíte použité tokeny a rychlost; pod 3 tokeny/s dostanete radu zvolit menší model. Požadavky jdou enginu po jednom.
- **Webové stránky z dialogu importu** — V „Bring things in“ ustoupily zpravodajské kanály web-grabu: vložte adresu a uložte stránku jako jediný samostatný soubor HTML nebo MHTML do své knihovny. Kanály tam stále jsou, jen sbalené.
- **Tři tlačítka v prohlížeči web-grab** — „Save to folder“ uloží textovou kopii do vaší knihovny, „Grab website HTML“ uloží stránku (Shift+klik pro MHTML), „PDF“ ji vytiskne do PDF. PDF je v Linuxu tiché; ve Windows a macOS se otevře tiskový dialog a vy zvolíte „Save as PDF“.
- **Uložené stránky jsou prohledatelné** — Soubory `.mhtml` a `.html` se indexují se správnou znakovou sadou, takže uložená stránka se najde jako každý dokument. Části stránky, které leží na soukromých adresách, se nikdy nestahují ani nepropojují.

## Rychlý start

Sestavte ji (nebo si stáhněte přenosný zip) a spusťte místní stránku. Pro úlohy AI spusťte také engine Colibrì s modelem, který se vejde do vaší RAM (viz jeho dokumentace):

```bash
git clone https://github.com/chiuta/CartaColibri
cd CartaColibri
cargo build --release                       # Rust 1.90+, or use the portable zip
./target/release/cartacolibri serve         # then open http://127.0.0.1:8765/
coli web --model ~/colibri-models/<model>   # Colibrì engine, only for the AI tasks
```

Nebo použijte příkazovou řádku, kde si to můžete vyzkoušet bez modelu (`--mock` je offline záloha):

```bash
cartacolibri add ~/Documents
cartacolibri search "contract*" --ext pdf,docx
cartacolibri group set Contracts ~/Documents/contracts
cartacolibri synthesize "payment terms" --group Contracts --save --mock
cartacolibri grab https://example.org/article      # web-grab (command line)
cartacolibri-browser https://example.org           # web-grab (browser)
```

## Další příkazy

| Příkaz | Co dělá |
|---|---|
| `start [--folder F] [--port N] [--no-open] [--no-serve]` | Řízený start: vyberte složku, zaindexujte ji, otevřete webovou stránku. |
| `doctor` | Zkontroluje engine, OCR, nástroje PDF, disk a port a vypíše přesné řešení každého problému. |
| `add FOLDER`, `remove FOLDER`, `folders`, `index [FOLDER]`, `problems` | Zaregistruje nebo zapomene složku (soubory se nikdy nedotknou), vypíše složky, znovu zaindexuje a vypíše soubory, které nešlo přečíst. |
| `watch [--interval S]` | Udržuje index aktuální: každých S sekund znovu prohledá složky. |
| `search QUERY [--ext pdf,txt] [--min-kb N] [--max-kb N] [--path P] [--group G] [--mode bm25\|semantic\|hybrid] [--json]` | Prohledá knihovnu. Slova, "fráze", prefix*, AND/OR/NOT a filtry přímo v dotazu: `ext:pdf` `path:contracts` `size:>1mb` `after:2025-01` `before:2025-06-30` `re:INV-\d+`. |
| `list [--group G] [--json]`, `group set/list/show/rm/from-search` | Vypíše dokumenty; skupiny jsou pojmenované množiny dokumentů, které můžete prohledávat nebo se na ně ptát. |
| `summarize`, `extract`, `synthesize` (stejné volby jako `task`, s `--fields`) | Zkratky pro tři hlavní úlohy: shrnout každý dokument, vytěžit pole, nebo spojit několik do jedné odpovědi. |
| `grab URL`, `bookmarklet` | Uloží webovou stránku do knihovny (HTML, MHTML nebo PDF); bookmarklet to udělá z libovolného prohlížeče. |
| `serve [--port N] [--url ENGINE]` | Spustí webovou stránku na tomto počítači (http://127.0.0.1:PORT). |
| `completions bash\|zsh\|fish\|powershell`, `import-json FILE` | Vypíše skript pro doplňování tabulátorem pro váš shell; znovu importuje štítky, hvězdičky, poznámky a skupiny exportované jako JSON. |
| `task NAME [request] --group G \| --tag T \| --query Q [--mock] [--verify] [--lang xx] [--save md\|html\|txt]` | 14 úloh (compare, timeline, glossary, outline, actions, faq, flashcards, quiz, translate, explain, contradictions, summarize, extract, synthesize); `--verify` označí věty, jejichž `[S#]` text nepodporuje |
| `chat [--group G] [--since DATE] [--until DATE] [--lang xx] [--fallback]` | vícekolové dotazy nad vaší knihovnou; odpovědi jsou citované, nebo řeknou „not found in your documents“ |
| `tag add/rm/list/show`, `star [--off]`, `note` | vaše vlastní organizace, zachovaná při opětovném indexování |
| `saved add/list/run/rm` | uložená hledání / chytré kolekce |
| `recent`, `related PATH` | co jste nedávno otevřeli; podobné dokumenty |
| `export [--saved NAME] --format md\|csv\|json\|zip` | sdílení skupiny, štítku nebo uloženého hledání s citacemi |
| `backup OUT [--index]`, `backup-check ZIP`, `restore ZIP` | jednosouborová záloha s kontrolními součty; její kontrola; její obnova |
| `verify [--repair]` | zkontroluje index; s `--repair` jej znovu sestaví z vašich souborů |
| `stats`, `timeline` | čísla o vaší knihovně; dokumenty podle měsíců |
| `import PATH` | záložky `.html`, složka Obsidianu, `.bib`, `.csv` z Pocket/Raindrop, `.enex` z Evernote |
| `feeds add/list/rm/poll`, `feeds opml-import/opml-export` | odběry RSS/Atom uložené jako poznámky |
| `webwatch`, `history` | sledované webové stránky s rozdílem; volitelná historie procházení |
| `forget PATH… \| --list \| --undo PATH…` | Navždy odstraní soubory z knihovny (totéž co „Delete selected“ na webové stránce): samotných souborů se nikdy nedotkne a opětovné indexování je nevrátí. `--list` je zobrazí, `--undo` je znovu pustí dovnitř. |
| `providers [--json]` | Vypíše chatovací služby, které můžete připojit (Ollama, LM Studio, Mistral, OpenAI, Gemini, Cohere, NVIDIA, Claude, Meta), a které jsou připraveny. Použijte jednu přes `--provider NAME[:MODEL]` u `chat`, `task`, `summarize`…; cloudové vyžadují také `--allow-cloud` a klíč, protože se jim vaše pasáže odesílají. |
| `versus "QUESTION" [--providers mock,colibri,ollama:llama3.2,mistral:MODEL…] [--group G] [--lang xx] [--allow-cloud] [--json]` | Položí několika modelům stejnou otázku nad stejnými pasážemi a porovná je: čas, délku, citace a kolik citací vypadá nepodloženě, poté každou odpověď. |
| `digest NAME [--every MIN] [--out FILE.md] [--summarize] [--all] [--mail-to ADDR [--sendmail]]` | Znovu spustí uložené hledání a oznámí jen dokumenty, které jsou nové od minula; opakuje, připojuje do souboru, shrnuje vaší místní AI, nebo uloží e-mailový soubor do složky odchozích. |
| `entities [--kind email\|url\|money\|date\|phone] [--group G] [--json]` | Každý e-mail, odkaz, peněžní částka, datum a telefonní číslo, které vaše dokumenty zmiňují, s dokumenty, v nichž se vyskytují. |
| `compare A B [--json]` | Porovná dva dokumenty větu po větě: jak jsou si podobné a co je jen v jednom z nich (A a B jsou cesty nebo jejich koncovky). |
| `conflicts [--group G] [--json]` | Dvojice vět v různých dokumentech, které se shodují kromě čísla nebo data (500 vs 550): kandidáti ke kontrole, ne verdikty. |
| `dupes [--group G] [--min 0.6] [--json]` | Najde dokumenty, které jsou kopiemi nebo téměř kopiemi (exporty, koncepty, stejný soubor uložený dvakrát), s mírou podobnosti a tím, jak velká část menšího z nich je uvnitř druhého. |
| `chronology [--group G] [--limit N] [--json]` | Každá datovaná věta knihovny v časovém pořadí, s dokumentem, z něhož pochází (data jako 2025-03-12, 12.03.2025 nebo 12/03/2025, nejprve den; nebo s názvem měsíce v kterémkoli z 8 jazyků: 12 March 2025, 12 martie 2025). Měsíční počet dokumentů je `timeline`. |
| `embed [--embed-model M] [--batch 32] [--limit N] [--reset] [--mock] [--json]` | Připraví vyhledávání podle významu: embedding model vašeho místního enginu promění každou pasáž ve vektor uložený ve vlastním indexu knihovny. Inkrementální (jen nové nebo změněné pasáže), s možností pokračování (`--limit`) a nic neopouští váš počítač. Poté `search --mode semantic` nebo `--mode hybrid` (slova a význam spojené) najde texty, které používají jiná slova než váš dotaz. |
| `eval FILE [--modes bm25,semantic,hybrid] [--json]` | Měří, jak dobře hledání nachází to, co očekáváte. FILE má jednu otázku na řádek s očekávanými soubory (`question<TAB>file1,file2`) nebo je JSON (`[{"q": "...", "expect": ["lease.txt"]}]`). Vypíše hit@1, hit@5, hit@10 a MRR pro každý režim a otázky, které nebyly nalezeny. |
| `topics [--json]` | Seskupí dokumenty podle toho, o čem jsou (jejich nejcharakterističtější slova). |
| `dossier TERM [--json]` | Vše, co knihovna říká o jménu nebo pojmu: pasáže podle dokumentů a také data a částky v nich nalezené. |
| `changes --since DATE [--json]` | Dokumenty změněné od určitého data (YYYY, YYYY-MM nebo YYYY-MM-DD), nejnovější první. |
| `factcheck FILE\|- [--json]` | Zkontroluje váš text proti knihovně: každá věta se označí jako podložená, částečně, čísla se liší nebo nenalezená, s nejlepším důkazem. |
| `mcp [--url ENGINE] [--mock]` | Server MCP přes stdio, aby jiné AI aplikace mohly ve vaší knihovně vyhledávat, číst, ptát se, ověřovat fakta a vyhledávat dossiery (pouze pro čtení). |

## Jak to do sebe zapadá

Vrstva 0 — vaše složky (pouze pro čtení) → RAG-fetch — index, hledání, skupiny → RAG-CARTA — úlohy AI přes engine Colibrì.

## Často kladené otázky

**Co znamená „lokální“?**  
Vše běží na vašem vlastním počítači: stránka, vyhledávací index i model AI. Funguje to i s vytaženým síťovým kabelem. Jedinou výjimkou je web-grab, který stahuje webové stránky, o které požádáte.

**Odesílají se moje data někam?**  
Ne. Žádný cloud, žádný účet, žádná telemetrie a žádná analytika. Jediný provoz opouštějící váš počítač jsou webové stránky, které web-grabu výslovně zadáte ke stažení. Podrobnosti jsou v části „Soukromí a bezpečnost“.

**Colibrì neběží. Mohu ji přesto používat?**  
Ano. Library a hledání nikdy model nepotřebují. Pro summarize, extract a synthesize zaškrtněte **Offline mode (no model)** (`--mock` v příkazové řádce): dostanete prostou odpověď sestavenou z vašich souborů, s citacemi, ale bez skutečné AI formulace. Pro skutečné odpovědi spusťte engine Colibrì.

**Co je Colibrì a potřebuji ho?**  
[Colibrì](https://github.com/JustVugg/colibri) je samostatný místní engine, který spouští jazykový model. Potřebujete ho jen pro odpovědi AI. Vyberte model, jehož soubor je menší než vaše volná RAM, a začněte s malým. Viz vlastní dokumentace Colibrì.

**Které soubory dokáže číst?**  
Texty a poznámky (txt, md, rst, log, csv, json, yaml, html, rtf), PDF, soubory Word, OpenDocument, PowerPoint a Excel (docx, odt, pptx, xlsx), epub a se zapnutým OCR také obrázky a skenovaná PDF. Dále e-maily (eml, mbox), kalendáře a kontakty (ics, vcf), archivy zip, tar a tar.gz, tabulky a prezentace OpenDocument (ods, odp) a staré soubory doc, xls a ppt, pokud je nainstalován antiword, catdoc nebo LibreOffice.

**A co skeny a fotografie dokumentů?**  
Zapněte OCR (`--ocr`, nebo `CARTACOLIBRI_OCR=1`). Vyžaduje nainstalovaný `tesseract` na vašem počítači, plus `pdftoppm` pro skenovaná PDF. Stránka vám řekne, když tesseract chybí.

**Jak aktualizovat?**  
Přenosná verze: stáhněte novější zip a rozbalte jej. Ze zdrojů: `git pull`, poté `cargo build --release`. Vaše data v `~/.cartacolibri` zůstávají, kde jsou, a index se obnoví sám, jen pro to, co se změnilo.

**Jak odstranit vše?**  
Smažte složku programu a poté smažte složku stavu `~/.cartacolibri` (nebo kam ukazuje `CARTACOLIBRI_HOME`). To je vše: vašich vlastních dokumentů se nikdo nedotkl.

**Je ve Windows nebo macOS něco zvláštního?**  
Přenosný zip existuje pro oba, ale Linux je nejlépe otestovaný systém. Prohlížeč web-grab se v CI kompiluje pro Windows a macOS a nikdy tam nebyl ručně spuštěn. Windows pro něj potřebuje runtime WebView2. Pokud vás systém požádá o potvrzení otevření staženého programu, potvrďte jen tehdy, pokud jste jej získali ze stránky projektu.

**Proč „alpha“?**  
Protože je mladá: jádro funguje a je otestované, ale ne na každém systému, a automatické kontroly na GitHubu zatím nejsou ověřeny. Počítejte s drsnými hranami a dejte nám o nich vědět.

**Umí hledat podle významu, nejen podle slov?**  
Ano, volitelně. Spusťte jednou `cartacolibri embed`: embedding model vašeho místního enginu promění každou pasáž v čísla uložená ve vašem vlastním souboru indexu (později se přepracují jen nové nebo změněné pasáže). Poté `search --mode hybrid` (nebo `semantic`) najde text, i když používá jiná slova než váš dotaz. Vyžaduje embedding model v enginu (pro Ollamu: `ollama pull nomic-embed-text`). Bez něj hledání podle slov funguje přesně jako dřív. `cartacolibri eval` měří, jak dobře každý režim nachází to, co očekáváte.

**Co neumí?**  
Nemá agenty jednající samostatně, žádné webové vyhledávání, žádné uživatelské účty, žádnou aplikaci pro telefon a žádnou synchronizaci mezi počítači. Hledání podle slov je přesné, ale nástroje pro vhled (rozpory, duplicity, chronologie, jména a čísla) používají pravidla pro slova a čísla, ne porozumění: ukazují na věci ke kontrole, nejsou to verdikty. Odpovědi jsou tak dobré, jak dobrý je model, který lokálně spouštíte. 8 překladů nezkontrolovali rodilí mluvčí a projekt je alpha. Pošta ve formátech .msg a .pst se nečte (exportujte ji do .eml nebo .mbox) a audio a video se nepřepisují.

**Jak štítky, hvězdičky a poznámky přežijí opětovné indexování?**  
Neukládají se do vyhledávacího indexu. Žijí v malém vlastním souboru `organize.json` ve vaší složce `<home>`, svázané s cestou každého dokumentu. Takže **Update index**, plné opětovné indexování a dokonce i **Check/Repair** (který index znovu sestavuje) je nechají nedotčené. Pokud soubor přejmenujete nebo přesunete, počítá se jako nový dokument, takže štítky zůstanou u staré cesty.

**Jak zálohovat a obnovovat?**  
Otevřete **Stats** a stiskněte **Download a backup** (zaškrtněte políčko pro zahrnutí indexu), nebo spusťte `cartacolibri backup my.zip`. Je to jediný zip s kontrolními součty, obsahující vaše štítky, poznámky, skupiny, uložená hledání a importované poznámky, nikdy vaše původní dokumenty. `cartacolibri backup-check my.zip` jej otestuje a `cartacolibri restore my.zip` vše vrátí zpět. Uchovávejte zip jinde než na tomto počítači.

**Jak importovat záložky, Obsidian nebo Zotero?**  
Klikněte v Library na **Bring things in**, nebo spusťte `cartacolibri import PATH`. Rozumí exportu záložek prohlížeče (`.html`), složce vaultu Obsidian, souboru Zotero/BibTeX `.bib`, souborům `.csv` z Pocket nebo Raindrop a exportům Evernote `.enex`. Každá položka se stane malou poznámkou ve vaší knihovně, kterou můžete prohledávat, označovat štítky a citovat. Vaše originály se pouze čtou.

**Jak fungují kanály?**  
V **Bring things in → News feeds** vložte adresu RSS nebo Atom a stiskněte **Subscribe**. Když stisknete **Check now** (nebo spustíte `cartacolibri feeds poll`), nové položky se uloží jako poznámky a zaindexují, takže v nich můžete hledat a ptát se na ně. Nic neběží samo na pozadí. Své odběry můžete přenášet dovnitř i ven jako OPML.

**Co dělá „verify citations“?**  
Poté, co AI odpoví, CartaColibri znovu přečte každou větu. Pokud věta nemá citaci `[S#]`, nebo citovaný zdroj ve skutečnosti neobsahuje to, co věta říká, označí se `[unsupported]`. Je to rychlá záchranná síť, ne záruka: u čehokoli důležitého si přesto otevřete zdroj.

**Proč byla webová stránka odmítnuta?**  
web-grab stahuje jen veřejné stránky. Adresy na vašem vlastním počítači nebo v soukromé síti (`localhost`, `192.168.x.x`, `10.x.x.x` a podobné) se odmítají, takže ho webová stránka nikdy nemůže napálit, aby četl vaše vnitřní služby. Pokud to opravdu chcete, například pro vlastní intranet, spusťte CartaColibri s `CARTACOLIBRI_GRAB_LOCAL=1`.

## Když se něco pokazí

Nejprve zkuste `cartacolibri doctor`: zkontroluje vaše nastavení a řekne vám, co opravit.

| Příznak | Pravděpodobná příčina | Co dělat |
|---|---|---|
| `cartacolibri: command not found` | Složka programu není ve vaší PATH. | Spusťte jej s úplnou cestou, například `./target/release/cartacolibri`, nebo použijte spouštěč z přenosného zipu. |
| Stránka se neotevře na `http://127.0.0.1:8765/` | Místní stránka neběží, nebo je port obsazen. | Spusťte `cartacolibri start`. Pokud je port zaneprázdněn, spusťte `cartacolibri serve --port 8766` a otevřete tu adresu. |
| Nevíte, co je špatně | V nastavení něco chybí. | Spusťte `cartacolibri doctor`: zkontroluje nastavení a řekne vám, co opravit. |
| Úlohy AI hlásí, že se nemohou spojit s Colibrì | Engine Colibrì neběží, nebo naslouchá na jiné adrese (výchozí `http://127.0.0.1:8000`). | Spusťte jej (`coli web --model ~/colibri-models/<model>`), nebo předejte jeho adresu přes `--url`. Mezitím zaškrtněte **Offline mode (no model)**. |
| Nové soubory se v hledání neobjevují | Index je ještě nezaznamenal. | Klikněte na **Update index**, nebo spusťte `cartacolibri index`. `cartacolibri watch` jej udržuje aktuální automaticky. |
| Některé soubory jsou uvedeny pod „Files skipped“ | Jsou poškozené, chráněné, nepodporované nebo jde o skeny. | Spusťte `cartacolibri problems`, abyste viděli proč. U skenů zapněte OCR. |
| Skeny a obrázky nedávají žádný text | OCR je vypnuté, nebo není nainstalován `tesseract`. | Nainstalujte `tesseract` (a `pdftoppm` pro PDF) a přidejte `--ocr`, nebo nastavte `CARTACOLIBRI_OCR=1`. |
| Odpověď říká NOT FOUND | Vybrané soubory to neobsahují. To je záměr: nikdy nehádá. | Zkontrolujte, že je vybrána správná skupina, přeformulujte otázku, nebo přidejte do skupiny chybějící soubory. |
| Prohlížeč web-grab se neotevře | Chybí systémová komponenta. | Linux: nainstalujte `libwebkit2gtk-4.1`. Windows: nainstalujte runtime WebView2. Mezitím `cartacolibri grab URL` funguje i bez něj. |
| Váš vlastní skript dostává `403 missing X-Colibri-UI header` | Jde o bezpečnostní kontrolu, ne chybu. | Posílejte hlavičku `X-Colibri-UI: 1` s každým voláním na `/carta/*`. |
| Index vypadá porušený: divné výsledky, chybějící soubory, chyba o databázi | Soubor indexu byl poškozen (například pádem nebo plným diskem), nebo se rozešel s vašimi složkami. | Otevřete **Stats**, stiskněte **Check the index** a poté **Repair the index**, nebo spusťte `cartacolibri verify --repair`. Index se znovu sestaví z vašich souborů; vaše štítky, poznámky a skupiny se zachovají. |
| Soubor byl přeskočen, protože byl „too slow“ | Jeho čtení trvalo déle než časový limit (výchozí 120 sekund), obvykle jde o obrovské nebo poškozené PDF nebo velmi velký sken. | Zvyšte limit, například `CARTACOLIBRI_EXTRACT_TIMEOUT=600`, poté **Update index**. Nebo soubor rozdělte / znovu exportujte. Důvod se zobrazuje pod „Files skipped“. |
| „AI engine not running … (404)“ | Adresa ukazuje na něco, co není engine, nebo není načten žádný model. | Otevřete ⚙, stiskněte „Find the engine“ a zvolte adresu, kterou uvede; fungují `…:8000` i `…:8000/v1`. Ujistěte se, že je v Colibri Companion načten model. |

## Slovníček jednoduše

- **Index** — Katalog slov uvnitř vašich souborů, uchovávaný proto, aby hledání trvalo okamžik místo opětovného čtení všeho.
- **RAG** — „Retrieval-augmented generation“ (generování rozšířené o vyhledávání): nejprve se ve vašich souborech najdou relevantní pasáže a pak AI odpoví jen na jejich základě.
- **Citace [S1]** — Značka jako [S1] nebo [S2] v odpovědi. Ukazuje na zdrojový soubor, z něhož věta pochází, abyste ji mohli ověřit.
- **Skupina (Group)** — Pojmenovaný seznam souborů (projekt, téma), který můžete znovu a znovu prohledávat nebo se na něj ptát.
- **Gateway (brána)** — Malá webová adresa (výchozí `http://127.0.0.1:8000`), přes kterou CartaColibri komunikuje s enginem Colibrì.
- **Snapshot (snímek)** — Uložená kopie webové stránky v HTML, pořízená při každém uložení přes web-grab, takže si uchováte, co stálo na stránce v ten den.
- **Watch (sledování)** — Dvě věci: `cartacolibri watch` udržuje váš index aktuální a `cartacolibri webwatch` znovu stahuje stránky, které sledujete, a ukazuje, co se změnilo.

## Soukromí a bezpečnost

- **Kde se věci uchovávají.** Vše, co CartaColibri zapisuje, žije v jedné složce, `<home>`: výchozí `~/.cartacolibri`, nebo složka v `CARTACOLIBRI_HOME`. Uvnitř: `index.sqlite` (vyhledávací index), `groups.json`, `library/uploads/` (soubory, které nahrajete), `outputs/` (výsledky, které jste se rozhodli uložit), `snapshots/` a `web.json` (uložené webové stránky), `highlights.json`, `watch.json`, `settings.json` a `clip.token` (tajemství pro bookmarklet: nesdílejte jej).
- **Vaše originály jsou pouze pro čtení.** CartaColibri čte vaše dokumenty a nikdy je nemění, nepřesouvá ani nemaže.
- **Stránka je pouze lokální.** Server naslouchá jen na `127.0.0.1`, takže jiné počítače ve vaší síti se k němu nedostanou. Odmítá také požadavky, jejichž adresa nebo původ není lokální.
- **Hlavička `X-Colibri-UI`.** Každé volání, které stránka posílá svému vlastnímu serveru, nese tuto hlavičku. Webová stránka, kterou navštívíte na jiné kartě, ji nemůže přidat, takže nemůže přimět váš prohlížeč, aby bez vašeho vědomí šťouchal do lokální aplikace.
- **Nic neopouští `127.0.0.1` kromě stránek, které požádáte stáhnout.** Žádná telemetrie, žádná analytika, žádný cloud. web-grab stahuje jen adresy, které mu zadáte (a stránky, které jste se rozhodli sledovat). Ani prezentační web nenačítá nic z jiných serverů.
- **Historie je ve výchozím stavu vypnutá.** Historie prohlížeče web-grab existuje, jen pokud ji zapnete (`cartacolibri history on`), zůstává na vašem disku a `cartacolibri history clear` ji smaže.

## Upřímný stav

CartaColibri je software ve fázi **alpha** (verze 0.2.0-alpha): funguje, ale počítejte s drsnými hranami a uchovávejte zálohy všeho důležitého. Linux je nejlépe otestovaná platforma: prohlížeč web-grab je tam v CI sám testován. Ve **Windows a macOS** se prohlížeč v CI kompiluje, ale **nikdy nebyl ručně spuštěn**. Automatické kontroly na GitHubu (CI) procházejí v Linuxu, Windows i macOS. Vaše dokumenty jsou v bezpečí v každém případě, protože se pouze čtou. Přenosná stažení pro Linux, Windows a macOS jsou na stránce **Releases** na GitHubu (označená jako pre-release).

## Zabezpečení

Našli jste zranitelnost? Nahlaste ji prosím soukromě, jak je popsáno v [SECURITY.md](SECURITY.md); nejprve prosím neotevírejte veřejné issue. Jak se server brání (pouze loopback, hlavička `X-Colibri-UI`, žádné soukromé adresy ve web-grabu, originály pouze pro čtení) je popsáno v [docs/threat-model.md](docs/threat-model.md).

## Licence a poděkování

CartaColibri je vydána pod **licencí MIT**. Je to implementace v Rustu metodou clean-room: s enginem [Colibrì](https://github.com/JustVugg/colibri) (JustVugg, Apache-2.0) komunikuje pouze přes jeho veřejnou HTTP bránu a neobsahuje nic z jeho kódu. Vrstva indexu a hledání se řídí chováním popsaným ve veřejné příručce DocFetcheru; žádný kód DocFetcheru se nepoužívá. Prohlížeč web-grab je postaven na vlastním webview operačního systému a neobsahuje žádný kód Falkonu.

**Alexandru-Ionuț Chiuță** · **Alexandru Dumbrava** (spoluautor)

## Více

[Úplná dokumentace](docs/cartacolibri.md) · [Engine Colibrì](https://github.com/JustVugg/colibri) · [Přispívání](CONTRIBUTING.md) · [📄 Ilustrovaný PDF návod](docs/cartacolibri/CartaColibri-Tutorial.en.pdf)

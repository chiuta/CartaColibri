<p align="center"><img src="assets/cartacolibri-logo.png" width="320" alt="CartaColibri — Lokalna biblioteka AI"></p>

<p align="center"><b>Twoje dokumenty, przeszukiwalne i wyjaśnione — w 100 % lokalnie.</b></p>

<p align="center">[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · <b>Polski</b> · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)</p>

CartaColibri to lokalna biblioteka AI zbudowana na silniku Colibrì. Indeksuje wybrane przez Ciebie foldery, pozwala błyskawicznie w nich szukać, a następnie prosi lokalny model językowy o streszczenie, wyodrębnienie danych lub syntezę grup Twoich plików — zawsze z podaniem pliku źródłowego. Nic nie opuszcza Twojego komputera, a oryginały nigdy nie są modyfikowane.

## Twoje pierwsze 5 minut

Nie potrzeba żadnego doświadczenia. Trzy kroki i przeszukasz oraz streścisz własne pliki.

1. **Uruchom program.** Rozpakuj przenośny plik zip i uruchom starter albo wpisz w terminalu `cartacolibri start`. Przeglądarka pokaże stronę lokalną `http://127.0.0.1:8765/`.
2. **Dodaj folder.** Na stronie otwórz **Library**, wpisz ścieżkę folderu, na przykład `~/Documents`, i kliknij **Add folder**. Pierwsze indeksowanie dużego folderu może potrwać kilka minut. Twoje pliki są tylko odczytywane, nigdy zmieniane.
3. **Szukaj, a potem pytaj.** Otwórz **RAG-fetch**, wyszukaj słowo, zaznacz kilka plików i utwórz grupę. Następnie otwórz **RAG-CARTA**, wybierz **Summarize** i kliknij **Run**. Nie masz jeszcze zainstalowanego modelu AI? Zaznacz **Offline mode (no model)** i spróbuj mimo to.

Wolisz terminal? Te same trzy kroki:

```bash
cartacolibri start                 # step 1 - leave this window open (use a second one for the rest)
cartacolibri add ~/Documents       # step 2
cartacolibri group set Demo ~/Documents
cartacolibri summarize "main points" --group Demo --mock   # step 3 - --mock = no AI model needed
```

## Co potrafi

- **Library** — każdy lokalny dokument wraz z jego lokalizacją; dodawanie i usuwanie folderów, przesyłanie plików, ich podgląd, opcjonalnie zapis tekstu z OCR.
- **RAG-fetch** — przyrostowy indeks pełnotekstowy w stylu DocFetchera (słowa, „frazy”, prefiks*, AND/OR/NOT, filtry według typu, rozmiaru, lokalizacji) oraz wielokrotnego użytku **grupy** plików.
- **RAG-CARTA** — trzy lokalne zadania na grupie: **summarize** (streszczanie), **extract** (wyodrębnianie; tabela lub JSON, „NOT FOUND” zamiast domysłów), **synthesize** (synteza; tematy, punkty wspólne, sprzeczności). Każda odpowiedź cytuje [S1], [S2]… i podaje swoje źródła.
- **Prywatność z założenia** — bez chmury, bez telemetrii; oryginały są tylko odczytywane. 27 języków: EN, RO, FR, IT, ES, PT, DE, HU, UK, TR, CRH, RU, SR, SK, BG, HR, EL, YI, CS, PL, HY, RUE, SQ, MK, RMY, EO, LA.
- **web-grab** — mała przeglądarka w Ruście (clean-room) z kartami, która zna Twoją bibliotekę: plakietka, gdy strona jest już zapisana (i gdy się zmieniła), powiązane dokumenty podczas przeglądania, zapis jednym kliknięciem, pytania do Twojego lokalnego Colibrì o stronę — lub o wszystkie otwarte karty, z cytatami. Polecenie i bookmarklet obsługują inne przeglądarki. Ponadto: 🖍 zakreślenia zapisywane razem ze stroną, 👁 obserwowane strony z różnicą pokazującą, co się zmieniło (`cartacolibri webwatch`), migawka HTML każdego zapisu, opcjonalna przeszukiwalna historia (`cartacolibri history on`), 🗂📝📊 streszczanie lub wyodrębnianie z wielu kart oraz `?question` w pasku adresu, by zapytać całą bibliotekę.

## Funkcje zaawansowane

- **Find** — na żywo pasek postępu podczas indeksowania; „czy chodziło o…?” przy literówkach, z podpowiedziami w postaci chipów, gdy nic nie pasuje; lista duplikatów i zrozumiały powód pominięcia każdego pliku. Filtry wpisuj prosto w pole (`ext:pdf`, `path:`, `size:>1mb`, daty `after:`/`before:`, wyrażenia regularne `re:`), zaznacz **Smart search**, by dodać powiązane słowa, i zobacz, ile trafień ma każdy typ pliku.
- **Organize** — tagi, gwiazdka i prywatna notatka przy każdym dokumencie; przetrwają ponowne indeksowanie. Zobacz powiązane dokumenty, to, co ostatnio i najczęściej otwierałeś, i zapisuj wyszukiwania jako inteligentne kolekcje.
- **14 zadań** — compare, timeline, glossary, outline, actions, FAQ, flashcards, quiz, translate, explain, contradictions, a także summarize, extract i synthesize. Zaznacz **verify citations**, by oznaczyć zdania, których źródła nie potwierdzają, i wybierz język odpowiedzi.
- **Chat** — zadawaj pytania uzupełniające w całej bibliotece lub w jednej grupie. Odpowiedzi cytują swoje źródła albo uczciwie mówią „not found in your documents” zamiast zgadywać. Każda odpowiedź pokazuje wynik **Grounding** i oznacza zdania lub liczby, których źródła nie potwierdzają. Zaznacz „Each question on its own”, by działać bez pamięci, lub ogranicz dokumenty do zakresu czasu.
- **Share and safeguard** — eksport grupy, tagu lub wyszukiwania jako Markdown, CSV, JSON lub zip, z cytatami; widok Stats z wykresami i osią czasu; jednoplikowa kopia zapasowa (Backup) z sumami kontrolnymi; Check/Repair dla indeksu.
- **Bring things in** — import zakładek przeglądarki, folderu Obsidiana, Zotero/BibTeX, CSV z Pocket/Raindrop lub eksportów Evernote oraz obserwowanie kanałów RSS/Atom (OPML w obie strony): stają się przeszukiwalnymi notatkami. Indeksowane są także e-maile, kalendarze, napisy i notatniki.
- **Insight** — „Conflicts” (to samo zdanie, inna liczba lub data), „Topic map” (bąbelki), „What's new” od danej daty, „Compare 2” dokumenty, „Names & numbers” (e-maile, linki, kwoty, daty, telefony), „Dossier” o danym nazwisku oraz „Fact-check my text” względem Twojej biblioteki.
- **Automate and connect** — `digest` ponownie uruchamia zapisane wyszukiwanie i zgłasza tylko to, co nowe (powtarzanie, dopisywanie do pliku, streszczanie lub zapis pliku e-mail); `mcp` pozwala innym aplikacjom AI przeszukiwać, czytać, zadawać pytania, sprawdzać fakty i wyszukiwać dossier w Twojej bibliotece, tylko do odczytu.
- **Copies and dates** — „Duplicates” (dokumenty będące kopiami lub niemal kopiami, ze stopniem podobieństwa) oraz „Chronology” (każde datowane zdanie w porządku czasowym).

## Nowości w 0.2.0-alpha.13

- **Pismo odręczne: strony krzywe, odwrócone i w linie czytane są lepiej** — Strona sfotografowana pod skosem jest najpierw prostowana, linie zeszytu są usuwane, a biurko i puste marginesy przycinane, tak że pismo wypełnia obraz. Jeśli pierwszy pasek nie wygląda jak język, strona jest próbowana obrócona o ćwierć, pół i trzy czwarte obrotu, a zachowywane jest najlepsze ustawienie: zdjęcie zrobione bokiem lub skan włożony do góry nogami nie wraca już jako bezsens. Wysokie strony są cięte między wierszami tekstu, nigdy przez wiersz, a odczyty każdego paska są porównywane osobno, więc długa strona jest sprawdzana wiersz po wierszu. Nazwy z `handwriting-words.txt` są przywracane do Twojej pisowni, gdy odczyt zapisał je bez znaków diakrytycznych lub z jedną błędną literą, rumuńskie ș i ț zawsze wychodzą z przecinkiem (nigdy z cedillą), paplanina modelu, niekończące się powtórzenia i niewidoczne znaki są usuwane, a prompt zna teraz pismo i dawną pisownię danego języka (Kurrent dla niemieckiego, starszy rumuński). Aby czytać najstaranniej, ustaw `COLI_HANDWRITING_QUALITY=max`: trzeci, wysokokontrastowy odczyt, każdy z trzech zadany inaczej (litera po literze, najpierw cyfry i daty) oraz głosowanie.

## Nowości w 0.2.0-alpha.3 do alpha.12

- **Filtry prosto w polu wyszukiwania** — Wpisz `ext:pdf`, `path:contracts`, `size:>1mb`, `after:2025-01`, `before:2025-06-30` lub `re:INV-\d+` (wyrażenie regularne) obok swoich słów, a wyniki się zawężą. Działają na stronie, w wierszu poleceń i przez API.
- **Smart search** — Zaznacz „Smart search”, a Twoja lokalna AI doda kilka synonimów i słów pokrewnych (jako zwykłe OR, więc dokładne trafienia nadal są pierwsze). Dodatkowe słowa są pokazane pod polem. Gdy żaden silnik nie działa, dostajesz po prostu zwykłe wyszukiwanie.
- **Czat z pojedynczym pytaniem** — Zaznacz „Each question on its own”, a czat zapomni wcześniejsze pytania: każda odpowiedź pochodzi wyłącznie z Twoich dokumentów, wraz ze źródłami.
- **Serwer MCP dla innych aplikacji AI** — `cartacolibri mcp` pozwala innym aplikacjom AI przeszukiwać Twoją bibliotekę, czytać dokument i zadawać o niego pytania przez Model Context Protocol. Jest tylko do odczytu, działa na Twoim komputerze i sięga jedynie po dokumenty, które zwróciło wyszukiwanie.
- **Zestawienie nowości** — `cartacolibri digest NAME` ponownie uruchamia zapisane wyszukiwanie i zgłasza tylko dokumenty, które pojawiły się od ostatniego razu. Dodaj `--every 60`, by powtarzać co godzinę, `--out report.md`, by dopisywać do pliku, i `--summarize`, by dostać krótkie streszczenie od lokalnej AI.
- **Wiedz, ile ufać odpowiedzi** — Każda odpowiedź czatu pokazuje teraz wynik „Grounding”: jaka część każdego zdania rzeczywiście znajduje się w cytowanych źródłach, wraz ze zdaniami do podwójnego sprawdzenia i liczbami, które nie występują w żadnym źródle.
- **Porównaj dwa dokumenty i zobacz każde nazwisko i liczbę** — Zaznacz dwa dokumenty i naciśnij „Compare 2”, by zobaczyć zdanie po zdaniu, czym różnią się dwie wersje. „Names & numbers” wypisuje każdy e-mail, link, kwotę, datę i numer telefonu w Twojej bibliotece oraz miejsce, w którym się pojawia. W wierszu poleceń: `compare` i `entities`.
- **Wychwyć sprzeczności, zobacz mapę tematów, śledź zmiany** — „Conflicts” wypisuje zdania w różnych dokumentach, które zgadzają się poza liczbą lub datą (500 vs 550). „Topic map” grupuje dokumenty według tego, o czym są. „What's new” wypisuje, co zmieniło się od danej daty. W wierszu poleceń: `conflicts`, `topics`, `changes --since`.
- **Sprawdź fakty we własnym tekście względem swojej biblioteki** — Wklej szkic do „Fact-check my text”, a każde zdanie zostanie oznaczone jako potwierdzone, częściowo potwierdzone, liczby się różnią lub nie znaleziono, wraz z najlepszym dowodem z Twoich dokumentów. „Dossier” zbiera wszystko, co Twoja biblioteka mówi o nazwisku lub terminie, wraz z datami i kwotami. Inne aplikacje AI mają oba narzędzia przez serwer MCP.
- **Pytaj o zakres czasu i otrzymuj zestawienia jako plik e-mail** — W czacie wybierz „Documents from … to …”, a odpowiedź pochodzi tylko z dokumentów zmienionych w tym okresie (CLI: `chat --since --until`). Mapa tematów jest teraz obrazem z bąbelków, w które można klikać. `digest --mail-to you@example.org` zapisuje też każdy raport jako plik e-mail w folderze skrzynki nadawczej; dodaj `--sendmail`, by przekazać go własnemu programowi pocztowemu komputera. Nic więcej nie opuszcza Twojego komputera.
- **Połącz znane usługi czatu i porównaj je** — `cartacolibri providers` wypisuje Ollama, LM Studio, Mistral, OpenAI, Gemini, Cohere, NVIDIA, Claude i Meta; `--provider NAME:MODEL` używa jednej z nich w czacie i zadaniach, a `versus` zadaje kilku to samo pytanie na tych samych fragmentach. Usługi chmurowe wymagają `--allow-cloud` i klucza, ponieważ Twoje fragmenty są do nich wysyłane.
- **Historia czatu i przycisk do przeglądarki web-grab** — Pod czatem jest teraz lista Twoich minionych rozmów: możesz je przeszukiwać, otworzyć jedną, by ją przeczytać i kontynuować od miejsca, w którym skończyłeś, usunąć jedną lub wszystkie. Są przechowywane tylko w Twojej przeglądarce. W „Bring things in” nowy przycisk otwiera przeglądarkę web-grab na tej samej bibliotece. Możesz też zapisać całą historię jako jeden plik i zaimportować ją z powrotem; to ten sam otwarty format, którego używa Colibri Companion ([docs/CHAT-HISTORY.md](../CHAT-HISTORY.md)).
- **OCR z LegatorOCR, „Delete selected”, czytelne powody pominięcia** — Skany i zdjęcia można teraz czytać przez LegatorOCR, ten sam program, którego używa Colibri Companion (tesseract nadal działa). Nowy przycisk „Delete selected”, `cartacolibri forget` i ✕ obok pominiętych plików usuwają je z biblioteki na stałe, nie dotykając samych plików. Powody pominięcia pliku są teraz pokazywane w Twoim języku, a limit rozmiaru 80 MB można podnieść przez CARTACOLIBRI_MAX_FILE_MB.
- **Znajdź kopie i czytaj bibliotekę jako oś czasu** — „Duplicates” wypisuje dokumenty będące kopiami lub niemal kopiami, ze stopniem podobieństwa. „Chronology” układa każde datowane zdanie Twojej biblioteki w porządku czasowym, z dokumentem, z którego pochodzi. W wierszu poleceń: `dupes`, `chronology`.
- **Szukaj według znaczenia, mierz swoje wyszukiwanie, więcej formatów** — `embed` przygotowuje wyszukiwanie według znaczenia za pomocą modelu embeddingów Twojego lokalnego silnika; `search --mode hybrid` znajduje wtedy teksty używające innych słów niż Twoje pytanie, a `eval` mierzy, jak dobrze każdy tryb znajduje to, czego oczekujesz. Nowe formaty: tar i tar.gz, arkusze i prezentacje OpenDocument, pliki Office z makrami oraz stare doc, xls i ppt przez antiword, catdoc lub LibreOffice. Narzędzia dla całej biblioteki (nazwiska i liczby, kopie, sprzeczności, tematy) przyspieszyły z minut do poniżej sekundy przy 20 000 dokumentów, a filtry widzą teraz całą bibliotekę.
- **Przyciski, które mówią prawdę, i koniec z 10-minutowym limitem** — „Open the web-grab browser” sprawdza teraz, czy przeglądarka naprawdę się otworzyła, a jeśli nie, pokazuje podany przez nią powód. Nowy przycisk „Open LegatorOCR” obok opcji OCR otwiera okno LegatorOCR. Długie zadanie lub czat (duży model na dużej grupie może trwać wiele minut) nie jest już przerywany przez stronę po 10 minutach komunikatem „The operation was aborted”: liczy się tylko własny limit silnika, a licznik czasu pokazuje, jak długo to trwa.
- **LegatorOCR sam trafia na miejsce i czyta szerokie skany w całości** — CartaColibri szuka teraz LegatorOCR obok siebie, w folderze `App` i w folderach rozpakowanego pobrania, i zauważa dodaną kopię bez ponownego uruchamiania. Szerokie skany JPG nie są już cięte na dwie części, więc żadne wiersze nie giną, a skanowane PDF-y są czytane przez OCR, nawet gdy zainstalowany jest poppler. „Open LegatorOCR” tworzy też folder `from-legatorocr`, który należy do Twojej biblioteki: zapisz tam PDF lub tekst, a dołączy do biblioteki przy następnym indeksowaniu.
- **Zapis z LegatorOCR prosto do Twojej biblioteki** — Gdy LegatorOCR jest otwarty z CartaColibri, jego menu File oferuje teraz „Save PDF to the CartaColibri library”. PDF trafia do folderu `from-legatorocr` Twojej biblioteki bez okna wyboru pliku (istniejąca nazwa dostaje -2, -3, … więc nic nie jest zastępowane) i jest indeksowany razem z resztą. Wymaga to wersji LegatorOCR zawierającej nową pozycję menu; starsze nadal działają, po prostu zapisujesz do tego folderu ręcznie.
- **Sortuj bibliotekę i wyniki według dowolnej kolumny** — Kliknij nagłówek kolumny na liście biblioteki lub w wynikach wyszukiwania, by sortować: nazwa A–Z, typ, rozmiar (największe pierwsze) lub lokalizacja. Drugie kliknięcie odwraca kolejność, trzecie przywraca pierwotną kolejność (dla wyników: według trafności). Strzałka w nagłówku pokazuje kierunek, nagłówki działają z klawiatury (Tab, potem Enter lub spacja), a czytniki ekranu ogłaszają kolejność.
- **To, co zapisze LegatorOCR, dołącza do biblioteki samo, a dokumenty można przemianowywać** — Pliki zapisane przez LegatorOCR w folderze `from-legatorocr` biblioteki są teraz podejmowane automatycznie: w ciągu kilku sekund po ukończeniu pliku jest on indeksowany i pojawia się na liście, a komunikat mówi, ile ich przybyło. Nie trzeba naciskać „Update index”. Nowy przycisk Rename obok Delete selected zmienia nazwę samego pliku w jego własnym folderze (rozszerzenie jest zachowane, zajęta nazwa jest odrzucana), a wpis w bibliotece i każda grupa, która go wymienia, podążają za nim, więc nic nie jest indeksowane ponownie.
- **Czytaj listy pisane ręcznie i zachowaj tylko wydarzenia** — Włącz „Read handwriting” (w panelu bocznym, lub `--handwriting`, lub `CARTACOLIBRI_HANDWRITING=1`), a zdjęcia lub skany ręcznie pisanych listów są wysyłane do Twojego własnego silnika AI, który patrzy na obraz i zapisuje tekst; ten tekst jest indeksowany i przeszukiwalny jak każdy dokument. Jeśli model nie widzi obrazów, używane jest zwykłe OCR. Nowe zadanie Letters: events only (`cartacolibri task letters`) pisze następnie streszczenie, które zachowuje tylko to, co się wydarzyło — kto, co, kiedy, gdzie — a pomija pozdrowienia, uczucia i opinie; słowo, którego model nie odczytał, pozostaje [illegible] i nigdy nie jest zgadywane. Modelem jest pierwszy wymieniony przez Twój silnik lub `COLI_VISION_MODEL`. Aby czytać jak najlepiej, obraz jest najpierw prostowany, a jego cienie wyrównywane, wysokie strony są cięte na zachodzące na siebie paski, każda strona jest czytana dwa razy (poprawiona i zwykła), a oba odczyty są porównywane słowo po słowie; wątpliwe słowa są oznaczane [?word], a nazwiska, liczby i daty nigdy nie są zgadywane. Najlepszy model wizyjny wymieniony przez Twój silnik jest wybierany automatycznie, lista nazwisk i miejsc w `handwriting-words.txt` (po jednym w wierszu, w folderze danych CartaColibri) pomaga modelowi je pisać, `COLI_HANDWRITING_LANG` podaje mu język, a każdy odczyt jest zachowywany, więc strona nigdy nie jest czytana dwa razy. Działają też obrazy TIFF i BMP, a `COLI_HANDWRITING_QUALITY=fast` zamienia staranność na szybkość. Obrazy trafiają tylko do silnika na tym komputerze lub w Twojej sieci lokalnej (gdziekolwiek indziej wymaga `COLI_ALLOW_CLOUD=1`), pusta strona nigdy nie jest wysyłana do modelu, a strona, która zawiedzie w połowie, jest wznawiana od miejsca przerwania.

## Nowości w 0.2.0-alpha.2

- **Adres silnika po prostu działa** — Zarówno `http://127.0.0.1:8000`, jak i `http://127.0.0.1:8000/v1` są w porządku. CartaColibri czyta listę modeli z `/v1/models`, sam wybiera załadowany model i nie potrzebuje już strony `/health`. To naprawia komunikat „AI engine not running (404)”.
- **Sam znajduje Twoją AI** — CartaColibri szuka działającego silnika na tym komputerze: własnych ustawień Colibri Companion, pliku wykrywania, a potem zwykłych portów lokalnych (8000, 8080, 11434, 1234, 8001, 5000). Sprawdzane są wyłącznie adresy loopback. Otwórz ⚙, by zobaczyć, co znaleziono, lub naciśnij „Start Colibri Companion”.
- **Stan na żywo i szybkość** — Nagłówek pokazuje działający model i to, czy został znaleziony automatycznie, odświeżany co kilka sekund. Pod każdą odpowiedzią widzisz zużyte tokeny i szybkość; poniżej 3 tokenów/s dostajesz wskazówkę, by wybrać mniejszy model. Żądania trafiają do silnika pojedynczo.
- **Strony internetowe z okna importu** — W „Bring things in” kanały wiadomości ustąpiły miejsca web-grab: wklej adres i zapisz stronę jako jeden samodzielny plik HTML lub MHTML w swojej bibliotece. Kanały nadal tam są, tylko zwinięte.
- **Trzy przyciski w przeglądarce web-grab** — „Save to folder” zachowuje kopię tekstową w Twojej bibliotece, „Grab website HTML” zapisuje stronę (Shift+klik dla MHTML), „PDF” drukuje ją do PDF. PDF jest w Linuksie bezgłośny; w Windows i macOS otwiera się okno drukowania i wybierasz „Save as PDF”.
- **Zapisane strony są przeszukiwalne** — Pliki `.mhtml` i `.html` są indeksowane z właściwym zestawem znaków, więc zapisana strona jest znajdowana jak każdy dokument. Elementy strony znajdujące się pod prywatnymi adresami nigdy nie są pobierane ani linkowane.

## Szybki start

Zbuduj program (lub pobierz przenośny zip) i uruchom stronę lokalną. Do zadań AI uruchom też silnik Colibrì z modelem, który mieści się w Twojej pamięci RAM (zob. jego dokumentację):

```bash
git clone https://github.com/chiuta/CartaColibri
cd CartaColibri
cargo build --release                       # Rust 1.90+, or use the portable zip
./target/release/cartacolibri serve         # then open http://127.0.0.1:8765/
coli web --model ~/colibri-models/<model>   # Colibrì engine, only for the AI tasks
```

Albo użyj wiersza poleceń, bez potrzeby modelu, by to wypróbować (`--mock` to rezerwa offline):

```bash
cartacolibri add ~/Documents
cartacolibri search "contract*" --ext pdf,docx
cartacolibri group set Contracts ~/Documents/contracts
cartacolibri synthesize "payment terms" --group Contracts --save --mock
cartacolibri grab https://example.org/article      # web-grab (command line)
cartacolibri-browser https://example.org           # web-grab (browser)
```

## Więcej poleceń

| Polecenie | Co robi |
|---|---|
| `start [--folder F] [--port N] [--no-open] [--no-serve]` | Start z przewodnikiem: wybierz folder, zaindeksuj go, otwórz stronę. |
| `doctor` | Sprawdza silnik, OCR, narzędzia PDF, dysk i port oraz wypisuje dokładne rozwiązanie każdego problemu. |
| `add FOLDER`, `remove FOLDER`, `folders`, `index [FOLDER]`, `problems` | Rejestruje lub zapomina folder (pliki nigdy nie są dotykane), wypisuje foldery, ponownie indeksuje i wypisuje pliki, których nie dało się odczytać. |
| `watch [--interval S]` | Utrzymuje indeks aktualny: co S sekund ponownie skanuje foldery. |
| `search QUERY [--ext pdf,txt] [--min-kb N] [--max-kb N] [--path P] [--group G] [--mode bm25\|semantic\|hybrid] [--json]` | Przeszukuje bibliotekę. Słowa, "frazy", prefiks*, AND/OR/NOT oraz filtry prosto w zapytaniu: `ext:pdf` `path:contracts` `size:>1mb` `after:2025-01` `before:2025-06-30` `re:INV-\d+`. |
| `list [--group G] [--json]`, `group set/list/show/rm/from-search` | Wypisuje dokumenty; grupy to nazwane zbiory dokumentów, które możesz przeszukiwać lub o które możesz pytać. |
| `summarize`, `extract`, `synthesize` (te same opcje co `task`, z `--fields`) | Skróty do trzech głównych zadań: streść każdy dokument, wyodrębnij pola lub połącz kilka w jedną odpowiedź. |
| `grab URL`, `bookmarklet` | Zapisuje stronę internetową w bibliotece (HTML, MHTML lub PDF); bookmarklet robi to z dowolnej przeglądarki. |
| `serve [--port N] [--url ENGINE]` | Uruchamia stronę na tym komputerze (http://127.0.0.1:PORT). |
| `completions bash\|zsh\|fish\|powershell`, `import-json FILE` | Wypisuje skrypt uzupełniania tabulatorem dla Twojej powłoki; ponownie importuje tagi, gwiazdki, notatki i grupy wyeksportowane jako JSON. |
| `task NAME [request] --group G \| --tag T \| --query Q [--mock] [--verify] [--lang xx] [--save md\|html\|txt]` | 14 zadań (compare, timeline, glossary, outline, actions, faq, flashcards, quiz, translate, explain, contradictions, summarize, extract, synthesize); `--verify` oznacza zdania, których `[S#]` tekst nie potwierdza |
| `chat [--group G] [--since DATE] [--until DATE] [--lang xx] [--fallback]` | wieloturowe pytania do Twojej biblioteki; odpowiedzi są cytowane albo mówią „not found in your documents” |
| `tag add/rm/list/show`, `star [--off]`, `note` | Twoja własna organizacja, zachowywana przy ponownym indeksowaniu |
| `saved add/list/run/rm` | zapisane wyszukiwania / inteligentne kolekcje |
| `recent`, `related PATH` | co ostatnio otwierałeś; podobne dokumenty |
| `export [--saved NAME] --format md\|csv\|json\|zip` | udostępnij grupę, tag lub zapisane wyszukiwanie z cytatami |
| `backup OUT [--index]`, `backup-check ZIP`, `restore ZIP` | jednoplikowa kopia zapasowa z sumami kontrolnymi; sprawdź ją; przywróć ją |
| `verify [--repair]` | sprawdź indeks; z `--repair` odbuduj go z Twoich plików |
| `stats`, `timeline` | liczby o Twojej bibliotece; dokumenty według miesięcy |
| `import PATH` | zakładki `.html`, folder Obsidiana, `.bib`, `.csv` z Pocket/Raindrop, `.enex` z Evernote |
| `feeds add/list/rm/poll`, `feeds opml-import/opml-export` | subskrypcje RSS/Atom zapisywane jako notatki |
| `webwatch`, `history` | obserwowane strony internetowe z różnicą; opcjonalna historia przeglądania |
| `forget PATH… \| --list \| --undo PATH…` | Usuwa pliki z biblioteki na stałe (tak samo jak „Delete selected” na stronie): same pliki nigdy nie są dotykane, a ponowne indeksowanie ich nie przywraca. `--list` je pokazuje, `--undo` wpuszcza je z powrotem. |
| `providers [--json]` | Wypisuje usługi czatu, które możesz podłączyć (Ollama, LM Studio, Mistral, OpenAI, Gemini, Cohere, NVIDIA, Claude, Meta), i które są gotowe. Użyj jednej przez `--provider NAME[:MODEL]` przy `chat`, `task`, `summarize`…; chmurowe wymagają też `--allow-cloud` i klucza, ponieważ Twoje fragmenty są do nich wysyłane. |
| `versus "QUESTION" [--providers mock,colibri,ollama:llama3.2,mistral:MODEL…] [--group G] [--lang xx] [--allow-cloud] [--json]` | Zadaje kilku modelom to samo pytanie na tych samych fragmentach i porównuje je: czas, długość, cytaty i ile cytatów wygląda na niepotwierdzone, a potem każdą odpowiedź. |
| `digest NAME [--every MIN] [--out FILE.md] [--summarize] [--all] [--mail-to ADDR [--sendmail]]` | Ponownie uruchamia zapisane wyszukiwanie i zgłasza tylko dokumenty nowe od ostatniego razu; powtarza, dopisuje do pliku, streszcza Twoją lokalną AI lub zapisuje plik e-mail w folderze skrzynki nadawczej. |
| `entities [--kind email\|url\|money\|date\|phone] [--group G] [--json]` | Każdy e-mail, link, kwota, data i numer telefonu, które wymieniają Twoje dokumenty, wraz z dokumentami, w których występują. |
| `compare A B [--json]` | Porównuje dwa dokumenty zdanie po zdaniu: jak są podobne i co jest tylko w jednym z nich (A i B to ścieżki lub ich końcówki). |
| `conflicts [--group G] [--json]` | Pary zdań w różnych dokumentach, które zgadzają się poza liczbą lub datą (500 vs 550): kandydaci do sprawdzenia, nie werdykty. |
| `dupes [--group G] [--min 0.6] [--json]` | Znajduje dokumenty będące kopiami lub niemal kopiami (eksporty, szkice, ten sam plik zapisany dwa razy), ze stopniem podobieństwa i tym, jaka część mniejszego mieści się w drugim. |
| `chronology [--group G] [--limit N] [--json]` | Każde datowane zdanie biblioteki w porządku czasowym, z dokumentem, z którego pochodzi (daty jako 2025-03-12, 12.03.2025 lub 12/03/2025, najpierw dzień; lub z nazwą miesiąca w dowolnym z 8 języków: 12 March 2025, 12 martie 2025). Miesięczną liczbę dokumentów podaje `timeline`. |
| `embed [--embed-model M] [--batch 32] [--limit N] [--reset] [--mock] [--json]` | Przygotowuje wyszukiwanie według znaczenia: model embeddingów Twojego lokalnego silnika zamienia każdy fragment w wektor zapisany we własnym indeksie biblioteki. Przyrostowe (tylko nowe lub zmienione fragmenty), wznawialne (`--limit`) i nic nie opuszcza Twojego komputera. Potem `search --mode semantic` lub `--mode hybrid` (słowa i znaczenie połączone) znajduje teksty używające innych słów niż Twoje pytanie. |
| `eval FILE [--modes bm25,semantic,hybrid] [--json]` | Mierzy, jak dobrze wyszukiwanie znajduje to, czego oczekujesz. FILE ma jedno pytanie w wierszu z oczekiwanymi plikami (`question<TAB>file1,file2`) lub jest JSON-em (`[{"q": "...", "expect": ["lease.txt"]}]`). Wypisuje hit@1, hit@5, hit@10 i MRR dla każdego trybu oraz pytania, które nie zostały znalezione. |
| `topics [--json]` | Grupuje dokumenty według tego, o czym są (ich najbardziej charakterystyczne słowa). |
| `dossier TERM [--json]` | Wszystko, co biblioteka mówi o nazwisku lub terminie: fragmenty według dokumentów oraz znalezione w nich daty i kwoty. |
| `changes --since DATE [--json]` | Dokumenty zmodyfikowane od danej daty (YYYY, YYYY-MM lub YYYY-MM-DD), najnowsze pierwsze. |
| `factcheck FILE\|- [--json]` | Sprawdza Twój tekst względem biblioteki: każde zdanie jest oznaczone jako potwierdzone, częściowo, liczby się różnią lub nie znaleziono, z najlepszym dowodem. |
| `mcp [--url ENGINE] [--mock]` | Serwer MCP przez stdio, aby inne aplikacje AI mogły przeszukiwać, czytać, zadawać pytania, sprawdzać fakty i wyszukiwać dossier w Twojej bibliotece (tylko do odczytu). |

## Jak to wszystko do siebie pasuje

Warstwa 0 — Twoje foldery (tylko do odczytu) → RAG-fetch — indeks, wyszukiwanie, grupy → RAG-CARTA — zadania AI przez silnik Colibrì.

## Często zadawane pytania

**Co znaczy „lokalnie”?**  
Wszystko działa na Twoim własnym komputerze: strona, indeks wyszukiwania i model AI. Działa nawet z wyciągniętym kablem sieciowym. Jedynym wyjątkiem jest web-grab, który pobiera strony internetowe, o które prosisz.

**Czy moje dane są dokądś wysyłane?**  
Nie. Nie ma chmury, konta, telemetrii ani analityki. Jedyny ruch opuszczający Twój komputer to strony internetowe, które wyraźnie każesz pobrać web-grabowi. Szczegóły są w „Prywatność i bezpieczeństwo”.

**Colibrì nie działa. Czy nadal mogę z tego korzystać?**  
Tak. Library i wyszukiwanie nigdy nie potrzebują modelu. Dla summarize, extract i synthesize zaznacz **Offline mode (no model)** (`--mock` w wierszu poleceń): dostaniesz prostą odpowiedź zbudowaną z Twoich plików, z cytatami, ale bez prawdziwego sformułowania AI. Aby uzyskać prawdziwe odpowiedzi, uruchom silnik Colibrì.

**Czym jest Colibrì i czy go potrzebuję?**  
[Colibrì](https://github.com/JustVugg/colibri) to osobny lokalny silnik uruchamiający model językowy. Potrzebujesz go tylko do odpowiedzi AI. Wybierz model, którego plik jest mniejszy niż Twoja wolna pamięć RAM, i zacznij od małego. Zobacz własną dokumentację Colibrì.

**Jakie pliki potrafi czytać?**  
Teksty i notatki (txt, md, rst, log, csv, json, yaml, html, rtf), PDF, pliki Word, OpenDocument, PowerPoint i Excel (docx, odt, pptx, xlsx), epub oraz, przy włączonym OCR, obrazy i skanowane PDF-y. Także e-maile (eml, mbox), kalendarze i kontakty (ics, vcf), archiwa zip, tar i tar.gz, arkusze i prezentacje OpenDocument (ods, odp) oraz stare pliki doc, xls i ppt, gdy zainstalowany jest antiword, catdoc lub LibreOffice.

**A co ze skanami i zdjęciami dokumentów?**  
Włącz OCR (`--ocr` lub `CARTACOLIBRI_OCR=1`). Wymaga zainstalowanego na Twoim komputerze `tesseract` oraz `pdftoppm` dla skanowanych PDF-ów. Strona informuje, gdy brakuje tesseracta.

**Jak zaktualizować?**  
Wersja przenośna: pobierz nowszy zip i rozpakuj go. Ze źródeł: `git pull`, potem `cargo build --release`. Twoje dane w `~/.cartacolibri` zostają tam, gdzie są, a indeks odświeża się sam, tylko dla tego, co się zmieniło.

**Jak usunąć wszystko?**  
Usuń folder programu, a potem usuń folder stanu `~/.cartacolibri` (lub tam, gdzie wskazuje `CARTACOLIBRI_HOME`). To wszystko: Twoje własne dokumenty nigdy nie zostały dotknięte.

**Czy jest coś szczególnego w Windows lub macOS?**  
Przenośny zip istnieje dla obu, ale Linux jest najlepiej przetestowanym systemem. Przeglądarka web-grab jest kompilowana w CI dla Windows i macOS i nigdy nie była tam uruchamiana ręcznie. Windows wymaga dla niej środowiska uruchomieniowego WebView2. Jeśli system prosi o potwierdzenie otwarcia pobranego programu, potwierdź tylko wtedy, gdy pobrałeś go ze strony projektu.

**Dlaczego „alpha”?**  
Ponieważ jest młody: rdzeń działa i jest przetestowany, ale nie na każdym systemie, a automatyczne kontrole na GitHubie nie są jeszcze zweryfikowane. Spodziewaj się szorstkich krawędzi i daj nam o nich znać.

**Czy potrafi szukać według znaczenia, nie tylko według słów?**  
Tak, opcjonalnie. Uruchom raz `cartacolibri embed`: model embeddingów Twojego lokalnego silnika zamienia każdy fragment w liczby zapisane w Twoim własnym pliku indeksu (później przetwarzane są ponownie tylko nowe lub zmienione fragmenty). Potem `search --mode hybrid` (lub `semantic`) znajduje tekst, nawet gdy używa innych słów niż Twoje pytanie. Wymaga modelu embeddingów w silniku (dla Ollamy: `ollama pull nomic-embed-text`). Bez niego wyszukiwanie słów działa dokładnie jak dotąd. `cartacolibri eval` mierzy, jak dobrze każdy tryb znajduje to, czego oczekujesz.

**Czego nie potrafi?**  
Nie ma agentów działających samodzielnie, wyszukiwania w sieci, kont użytkowników, aplikacji na telefon ani synchronizacji między komputerami. Wyszukiwanie słów jest dokładne, ale narzędzia wglądu (sprzeczności, duplikaty, chronologia, nazwiska i liczby) stosują reguły dla słów i liczb, nie rozumienie: wskazują rzeczy do sprawdzenia, nie są werdyktami. Odpowiedzi są tak dobre, jak model, który uruchamiasz lokalnie. 8 tłumaczeń nie zostało sprawdzonych przez rodzimych użytkowników języka, a projekt jest w fazie alpha. Poczta w formatach .msg i .pst nie jest czytana (wyeksportuj ją do .eml lub .mbox), a audio i wideo nie są transkrybowane.

**Jak tagi, gwiazdki i notatki przetrwają ponowne indeksowanie?**  
Nie są przechowywane w indeksie wyszukiwania. Żyją we własnym małym pliku `organize.json` w Twoim folderze `<home>`, powiązane ze ścieżką każdego dokumentu. Zatem **Update index**, pełne ponowne indeksowanie, a nawet **Check/Repair** (który odbudowuje indeks) zostawiają je nietknięte. Jeśli zmienisz nazwę pliku lub go przeniesiesz, liczy się jako nowy dokument, więc tagi zostają przy starej ścieżce.

**Jak zrobić kopię zapasową i ją przywrócić?**  
Otwórz **Stats** i naciśnij **Download a backup** (zaznacz pole, by dołączyć indeks) lub uruchom `cartacolibri backup my.zip`. To pojedynczy zip z sumami kontrolnymi, zawierający Twoje tagi, notatki, grupy, zapisane wyszukiwania i zaimportowane notatki, nigdy Twoje oryginalne dokumenty. `cartacolibri backup-check my.zip` go testuje, a `cartacolibri restore my.zip` przywraca wszystko. Trzymaj zip gdzieś indziej niż na tym komputerze.

**Jak zaimportować zakładki, Obsidiana lub Zotero?**  
Kliknij **Bring things in** w Library lub uruchom `cartacolibri import PATH`. Rozumie eksport zakładek przeglądarki (`.html`), folder vaulta Obsidiana, plik Zotero/BibTeX `.bib`, pliki `.csv` z Pocket lub Raindrop i eksporty Evernote `.enex`. Każda pozycja staje się małą notatką w Twojej bibliotece, którą można przeszukiwać, tagować i cytować. Twoje oryginały są tylko odczytywane.

**Jak działają kanały?**  
W **Bring things in → News feeds** wklej adres RSS lub Atom i naciśnij **Subscribe**. Gdy naciśniesz **Check now** (lub uruchomisz `cartacolibri feeds poll`), nowe pozycje są zapisywane jako notatki i indeksowane, więc możesz w nich szukać i o nie pytać. Nic nie działa samo w tle. Swoje subskrypcje możesz przenosić tam i z powrotem jako OPML.

**Co robi „verify citations”?**  
Gdy AI odpowie, CartaColibri ponownie czyta każde zdanie. Jeśli zdanie nie ma cytatu `[S#]` lub cytowane źródło w rzeczywistości nie zawiera tego, co mówi zdanie, jest oznaczane `[unsupported]`. To szybka siatka bezpieczeństwa, nie gwarancja: w przypadku czegokolwiek ważnego i tak otwórz źródło.

**Dlaczego strona internetowa została odrzucona?**  
web-grab pobiera tylko strony publiczne. Adresy na Twoim własnym komputerze lub w sieci prywatnej (`localhost`, `192.168.x.x`, `10.x.x.x` i podobne) są odrzucane, więc strona internetowa nigdy nie może go zmusić do czytania Twoich usług wewnętrznych. Jeśli naprawdę tego chcesz, na przykład dla własnego intranetu, uruchom CartaColibri z `CARTACOLIBRI_GRAB_LOCAL=1`.

## Gdy coś pójdzie nie tak

Najpierw spróbuj `cartacolibri doctor`: sprawdza Twoją konfigurację i mówi, co naprawić.

| Objaw | Prawdopodobna przyczyna | Co zrobić |
|---|---|---|
| `cartacolibri: command not found` | Folder programu nie jest w Twojej zmiennej PATH. | Uruchom go z pełną ścieżką, na przykład `./target/release/cartacolibri`, lub użyj startera z przenośnego zipa. |
| Strona nie otwiera się pod `http://127.0.0.1:8765/` | Strona lokalna nie działa lub port jest zajęty. | Uruchom `cartacolibri start`. Jeśli port jest zajęty, uruchom `cartacolibri serve --port 8766` i otwórz ten adres. |
| Nie wiesz, co jest nie tak | W konfiguracji czegoś brakuje. | Uruchom `cartacolibri doctor`: sprawdza konfigurację i mówi, co naprawić. |
| Zadania AI mówią, że nie mogą połączyć się z Colibrì | Silnik Colibrì nie działa lub nasłuchuje pod innym adresem (domyślnie `http://127.0.0.1:8000`). | Uruchom go (`coli web --model ~/colibri-models/<model>`) lub podaj jego adres przez `--url`. W międzyczasie zaznacz **Offline mode (no model)**. |
| Nowe pliki nie pojawiają się w wyszukiwaniu | Indeks jeszcze ich nie widział. | Kliknij **Update index** lub uruchom `cartacolibri index`. `cartacolibri watch` utrzymuje go aktualnym automatycznie. |
| Niektóre pliki są wymienione w „Files skipped” | Są uszkodzone, chronione, nieobsługiwane lub to skany. | Uruchom `cartacolibri problems`, by zobaczyć dlaczego. Dla skanów włącz OCR. |
| Skany i obrazy nie dają tekstu | OCR jest wyłączone lub `tesseract` nie jest zainstalowany. | Zainstaluj `tesseract` (oraz `pdftoppm` dla PDF-ów) i dodaj `--ocr` lub ustaw `CARTACOLIBRI_OCR=1`. |
| Odpowiedź mówi NOT FOUND | Wybrane pliki tego nie zawierają. To celowe: program nigdy nie zgaduje. | Sprawdź, czy wybrana jest właściwa grupa, przeformułuj pytanie lub dodaj brakujące pliki do grupy. |
| Przeglądarka web-grab nie otwiera się | Brakuje składnika systemowego. | Linux: zainstaluj `libwebkit2gtk-4.1`. Windows: zainstaluj środowisko WebView2. W międzyczasie `cartacolibri grab URL` działa bez niej. |
| Twój własny skrypt dostaje `403 missing X-Colibri-UI header` | To kontrola bezpieczeństwa, nie błąd. | Wysyłaj nagłówek `X-Colibri-UI: 1` przy każdym wywołaniu `/carta/*`. |
| Indeks wygląda na uszkodzony: dziwne wyniki, brakujące pliki, błąd dotyczący bazy danych | Plik indeksu został uszkodzony (na przykład przez awarię lub pełny dysk) albo rozjechał się z Twoimi folderami. | Otwórz **Stats**, naciśnij **Check the index**, a potem **Repair the index**, lub uruchom `cartacolibri verify --repair`. Odbudowuje indeks z Twoich plików; Twoje tagi, notatki i grupy zostają zachowane. |
| Plik został pominięty, bo był „too slow” | Jego odczyt trwał dłużej niż limit czasu (domyślnie 120 sekund), zwykle to ogromny lub uszkodzony PDF albo bardzo duży skan. | Podnieś limit, na przykład `CARTACOLIBRI_EXTRACT_TIMEOUT=600`, potem **Update index**. Albo podziel / wyeksportuj plik ponownie. Powód jest pokazany pod „Files skipped”. |
| „AI engine not running … (404)” | Adres wskazuje na coś, co nie jest silnikiem, lub nie załadowano żadnego modelu. | Otwórz ⚙, naciśnij „Find the engine” i wybierz podany adres; działają zarówno `…:8000`, jak i `…:8000/v1`. Upewnij się, że w Colibri Companion załadowano model. |

## Słowniczek prostymi słowami

- **Index (indeks)** — Katalog słów wewnątrz Twoich plików, utrzymywany po to, by wyszukiwanie trwało mgnienie oka zamiast ponownego czytania wszystkiego.
- **RAG** — „Retrieval-augmented generation” (generowanie wspomagane wyszukiwaniem): najpierw znajdź istotne fragmenty w swoich plikach, potem pozwól AI odpowiadać wyłącznie na ich podstawie.
- **Cytat [S1]** — Znacznik taki jak [S1] lub [S2] w odpowiedzi. Wskazuje plik źródłowy, z którego pochodzi zdanie, byś mógł je sprawdzić.
- **Grupa (Group)** — Nazwana lista plików (projekt, temat), którą możesz przeszukiwać lub o którą możesz pytać raz po raz.
- **Gateway (brama)** — Mały adres sieciowy (domyślnie `http://127.0.0.1:8000`), przez który CartaColibri rozmawia z silnikiem Colibrì.
- **Snapshot (migawka)** — Zapisana kopia HTML strony internetowej, tworzona przy każdym zapisie przez web-grab, abyś zachował to, co strona mówiła tego dnia.
- **Watch (obserwowanie)** — Dwie rzeczy: `cartacolibri watch` utrzymuje Twój indeks aktualny, a `cartacolibri webwatch` ponownie pobiera obserwowane strony i pokazuje, co się zmieniło.

## Prywatność i bezpieczeństwo

- **Gdzie przechowywane są dane.** Wszystko, co zapisuje CartaColibri, znajduje się w jednym folderze, `<home>`: domyślnie `~/.cartacolibri` lub folder wskazany w `CARTACOLIBRI_HOME`. W środku: `index.sqlite` (indeks wyszukiwania), `groups.json`, `library/uploads/` (pliki, które przesyłasz), `outputs/` (wyniki, które zdecydowałeś się zapisać), `snapshots/` i `web.json` (zapisane strony internetowe), `highlights.json`, `watch.json`, `settings.json` i `clip.token` (sekret dla bookmarkletu: nie udostępniaj go).
- **Twoje oryginały są tylko do odczytu.** CartaColibri czyta Twoje dokumenty i nigdy ich nie zmienia, nie przenosi ani nie usuwa.
- **Strona jest tylko lokalna.** Serwer nasłuchuje wyłącznie na `127.0.0.1`, więc inne komputery w Twojej sieci nie mają do niego dostępu. Odrzuca też żądania, których adres lub źródło nie jest lokalne.
- **Nagłówek `X-Colibri-UI`.** Każde wywołanie, które strona kieruje do własnego serwera, niesie ten nagłówek. Strona internetowa odwiedzana w innej karcie nie może go dodać, więc nie może sprawić, by Twoja przeglądarka za Twoimi plecami szturchała lokalną aplikację.
- **Nic nie opuszcza `127.0.0.1` poza stronami, które każesz pobrać.** Bez telemetrii, bez analityki, bez chmury. web-grab pobiera tylko adresy, które mu podasz (oraz strony, które zdecydowałeś się obserwować). Strona prezentacyjna też niczego nie ładuje z innych serwerów.
- **Historia jest domyślnie wyłączona.** Historia przeglądarki web-grab istnieje tylko wtedy, gdy ją włączysz (`cartacolibri history on`), pozostaje na Twoim dysku, a `cartacolibri history clear` ją czyści.

## Uczciwy status

CartaColibri to oprogramowanie w fazie **alpha** (wersja 0.2.0-alpha): działa, ale spodziewaj się szorstkich krawędzi i trzymaj kopie zapasowe wszystkiego, co ważne. Linux jest najlepiej przetestowaną platformą: przeglądarka web-grab jest tam samodzielnie testowana w CI. W **Windows i macOS** przeglądarka jest kompilowana w CI, ale **nigdy nie była uruchamiana ręcznie**. Automatyczne kontrole na GitHubie (CI) przechodzą w Linuksie, Windows i macOS. Twoje dokumenty są bezpieczne w każdym wypadku, ponieważ są tylko odczytywane. Przenośne pliki do pobrania dla Linuksa, Windows i macOS są na stronie **Releases** na GitHubie (oznaczone jako pre-release).

## Bezpieczeństwo

Znalazłeś lukę? Zgłoś ją prywatnie, jak opisano w [SECURITY.md](SECURITY.md); prosimy, nie otwieraj najpierw publicznego zgłoszenia (issue). Jak serwer się broni (tylko loopback, nagłówek `X-Colibri-UI`, brak adresów prywatnych w web-grab, oryginały tylko do odczytu) jest opisane w [docs/threat-model.md](docs/threat-model.md).

## Licencja i podziękowania

CartaColibri jest wydawany na **licencji MIT**. To implementacja w Ruście metodą clean-room: komunikuje się z silnikiem [Colibrì](https://github.com/JustVugg/colibri) (JustVugg, Apache-2.0) wyłącznie przez jego publiczną bramę HTTP i nie zawiera żadnego jego kodu. Warstwa indeksu i wyszukiwania opiera się na zachowaniu opisanym w publicznym podręczniku DocFetchera; kod DocFetchera nie jest używany. Przeglądarka web-grab jest zbudowana na własnym webview systemu operacyjnego i nie zawiera kodu Falkona.

**Alexandru-Ionuț Chiuță** · **Alexandru Dumbrava** (współautor)

## Więcej

[Pełna dokumentacja](docs/cartacolibri.md) · [Silnik Colibrì](https://github.com/JustVugg/colibri) · [Współtworzenie](CONTRIBUTING.md) · [📄 Ilustrowany samouczek PDF](docs/cartacolibri/CartaColibri-Tutorial.en.pdf)

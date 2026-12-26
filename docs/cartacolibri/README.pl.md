<p align="center"><img src="../../assets/cartacolibri-logo.png" width="320" alt="CartaColibri — Local AI Library"></p>

<p align="center"><b>Twoje dokumenty, przeszukiwalne i objaśnione — w 100 % lokalnie.</b></p>

<p align="center"><a href="README.en.md">English</a> · <a href="README.ro.md">Română</a> · <a href="README.fr.md">Français</a> · <a href="README.it.md">Italiano</a> · <a href="README.es.md">Español</a> · <a href="README.pt.md">Português</a> · <a href="README.de.md">Deutsch</a> · <a href="README.hu.md">Magyar</a> · <a href="README.uk.md">Українська</a> · <a href="README.tr.md">Türkçe</a> · <a href="README.crh.md">Qırımtatarca</a> · <a href="README.ru.md">Русский</a> · <a href="README.sr.md">Српски</a> · <a href="README.sk.md">Slovenčina</a> · <a href="README.bg.md">Български</a> · <a href="README.hr.md">Hrvatski</a> · <a href="README.el.md">Ελληνικά</a> · <a href="README.yi.md">ייִדיש</a> · <a href="README.cs.md">Čeština</a> · <b>Polski</b> · <a href="README.hy.md">Հայերեն</a> · <a href="README.rue.md">Русиньскый</a> · <a href="README.sq.md">Shqip</a> · <a href="README.mk.md">Македонски</a> · <a href="README.rmy.md">Romani (Vlax)</a> · <a href="README.eo.md">Esperanto</a> · <a href="README.la.md">Latina</a></p>

CartaColibri to lokalna biblioteka AI zbudowana na silniku Colibrì. Indeksuje wybrane przez Ciebie foldery, pozwala przeszukiwać je w mgnieniu oka, a potem prosi lokalny model językowy o streszczenie, wydobycie danych lub syntezę grup Twoich plików — zawsze z podaniem pliku źródłowego. Nic nie opuszcza Twojego komputera, a Twoje oryginały nigdy nie są modyfikowane.

## Twoje pierwsze 5 minut

Doświadczenie nie jest potrzebne. Trzy kroki i przeszukasz oraz streścisz własne pliki.

1. **Uruchom.** Rozpakuj przenośny zip i uruchom starter albo wpisz `cartacolibri start` w terminalu. Przeglądarka pokaże lokalną stronę, `http://127.0.0.1:8765/`.
2. **Dodaj folder.** Na stronie otwórz **Biblioteka**, wpisz ścieżkę folderu, na przykład `~/Documents`, i kliknij **Dodaj folder**. Pierwsze indeksowanie dużego folderu może potrwać kilka minut. Twoje pliki są tylko odczytywane, nigdy zmieniane.
3. **Szukaj, potem pytaj.** Otwórz **RAG-fetch**, wyszukaj słowo, zaznacz kilka plików i utwórz grupę. Następnie otwórz **RAG-CARTA**, wybierz **Streść** i kliknij **Uruchom**. Nie masz jeszcze zainstalowanego modelu AI? Zaznacz **Tryb offline (bez modelu)** i spróbuj mimo to.

Wolisz terminal? Te same trzy kroki:

```bash
cartacolibri start                 # step 1 - leave this window open (use a second one for the rest)
cartacolibri add ~/Documents       # step 2
cartacolibri group set Demo ~/Documents
cartacolibri summarize "main points" --group Demo --mock   # step 3 - --mock = no AI model needed
```

## Co robi

- **Biblioteka** — każdy lokalny dokument wraz z lokalizacją; dodawaj lub usuwaj foldery, przesyłaj pliki, przeglądaj je, opcjonalnie zapisuj tekst OCR.
- **RAG-fetch** — przyrostowy indeks pełnotekstowy w stylu DocFetcher (słowa, „frazy”, prefiks*, AND/OR/NOT, filtry według typu, rozmiaru, lokalizacji) i wielokrotnego użytku **grupy** plików.
- **RAG-CARTA** — trzy lokalne zadania na grupie: **streszczenie**, **wydobycie** (tabela lub JSON, „NOT FOUND” zamiast zgadywania), **synteza** (tematy, punkty wspólne, sprzeczności). Każda odpowiedź cytuje [S1], [S2]… i wymienia swoje źródła.
- **Prywatność z założenia** — bez chmury, bez telemetrii; oryginały są tylko odczytywane. 27 języków: EN, RO, FR, IT, ES, PT, DE, HU, UK, TR, CRH, RU, SR, SK, BG, HR, EL, YI, CS, PL, HY, RUE, SQ, MK, RMY, EO, LA.
- **web-grab** — mała przeglądarka w Rust (clean-room) z kartami, która zna Twoją bibliotekę: znaczek, gdy strona jest już zapisana (i gdy się zmieniła), powiązane dokumenty podczas przeglądania, zapis jednym kliknięciem, pytania do Twojego lokalnego Colibrì o stronę — lub o wszystkie otwarte karty, z cytatami. Polecenie i bookmarklet obsługują inne przeglądarki. Ponadto: 🖍 zakreślenia zapisane ze stroną, 👁 obserwowane strony z porównaniem zmian (`cartacolibri webwatch`), migawka HTML każdego zapisu, opcjonalna przeszukiwalna historia (`cartacolibri history on`), 🗂📝📊 streszczanie lub wydobywanie z wielu kart oraz `?question` w pasku adresu, aby zapytać całą bibliotekę.

## Zaawansowane funkcje

- **Find** — a live progress bar while indexing; “did you mean…?” for typos, with suggestion chips when nothing matches; duplicates listed, and a plain reason for every skipped file. Wpisuj filtry prosto w polu (`ext:pdf`, `path:`, `size:>1mb`, daty `after:`/`before:`, wyrażenia regularne `re:`), zaznacz **Inteligentne wyszukiwanie**, aby dodać słowa pokrewne, i zobacz, ile trafień ma każdy typ plików.
- **Porządkuj** — tagi, gwiazdka i prywatna notatka przy każdym dokumencie; przetrwają ponowne indeksowanie. Zobacz powiązane dokumenty, to, co ostatnio i najczęściej otwierałeś, i zapisuj wyszukiwania jako inteligentne kolekcje.
- **14 zadań** — compare, timeline, glossary, outline, actions, FAQ, flashcards, quiz, translate, explain, contradictions, a do tego summarize, extract i synthesize. Zaznacz **weryfikuj cytaty**, aby oznaczyć zdania, których źródła nie potwierdzają, i wybierz język odpowiedzi.
- **Chat** — ask follow-up questions across your whole library or one group. Answers cite their sources, or honestly say “not found in your documents” instead of guessing. Każda odpowiedź pokazuje wynik **Ugruntowanie** i oznacza zdania lub liczby, których źródła nie potwierdzają. Zaznacz „Każde pytanie osobno”, aby czat nie miał pamięci, lub ogranicz dokumenty do przedziału czasu.
- **Udostępniaj i zabezpieczaj** — eksportuj grupę, tag lub wyszukiwanie jako Markdown, CSV, JSON lub zip, z cytatami; widok Statystyk z wykresami i osią czasu; Kopia zapasowa w jednym pliku z sumami kontrolnymi; Sprawdź/Napraw dla indeksu.
- **Wczytaj dane** — importuj zakładki przeglądarki, folder Obsidian, Zotero/BibTeX, CSV z Pocket/Raindrop lub eksporty Evernote i śledź kanały RSS/Atom (OPML w obie strony): stają się przeszukiwalnymi notatkami. Indeksowane są też e-maile, kalendarze, napisy i notatniki.
- **Wgląd** — “Konflikty” (to samo zdanie, inna liczba lub data), “Mapa tematów” (bąbelki), “Co nowego” od daty, “Porównaj 2” dokumenty, “Nazwy i liczby” (e-maile, linki, kwoty, daty, telefony), “Teczka” o nazwisku oraz “Sprawdź mój tekst” z Twoją biblioteką.
- **Automatyzuj i łącz** — `digest` ponownie uruchamia zapisane wyszukiwanie i zgłasza tylko to, co nowe (powtarza, dopisuje do pliku, streszcza lub zapisuje plik e-mail); `mcp` pozwala innym aplikacjom AI przeszukiwać, czytać, pytać, sprawdzać fakty i wyszukiwać teczki w Twojej bibliotece, tylko do odczytu.
- **Kopie i daty** — “Duplikaty” (dokumenty będące kopiami lub prawie kopiami, z podobieństwem) i “Chronologia” (każde datowane zdanie w porządku czasowym).
- **Więcej analiz** — egzamin biblioteki, czego brakuje, drabina odpowiedzi, nocna zmiana, pokwitowania, stałe pytania, adwokat diabła, wyszukiwanie we wszystkich językach, poprawki pisma odręcznego i wypożyczanie między bibliotekami; do tego nić każdego dokumentu i „Pokaż na stronie” dla fragmentów cytowanych ze skanów.

## Nowość w 0.2.0-alpha.15

- **Egzamin biblioteki** — CartaColibri wystawia teraz sobie ocenę na Twoich dokumentach. `cartacolibri exam` (albo „Więcej analiz” → „Egzamin biblioteki”) układa pytania ze zdań z Twoich własnych plików, więc wiadomo, który dokument musi wrócić, i mówi Ci, jak często każdy tryb wyszukiwania go znajduje, z oceną od 1 do 10 i radami. Mierzy wyszukiwanie; nie ocenia, czy sformułowanie modelu jest prawdziwe.
- **Czego brakuje** — `gaps` wypisuje, bez żadnej AI, czego Twoja biblioteka nie ma: dokumenty, które są wspomniane, ale nieobecne („Załącznik 3”, „nr. 412/2025”), dziury w numerowanych nazwach plików (inv-101, inv-102, inv-104 → brakuje 103) oraz miesiące bez żadnego dokumentu w skądinąd równym strumieniu.
- **Drabina odpowiedzi** — Pytanie wspina się teraz tylko tak wysoko, jak musi. `ladder` odpowiada najpierw offline, od razu, bez modelu; model jest pytany tylko wtedy, gdy ta odpowiedź nie pokrywa pytania. Widzisz, który szczebel odpowiedział i ile czasu zajął każdy z nich.
- **Nocna zmiana** — `night run` tworzy kartę dla każdego nowego dokumentu, kiedy nie potrzebujesz komputera: streszczenie, pytania, na które dokument odpowiada, daty, kwoty i kontakty. W dzień `night ask` (albo „Nocna zmiana” na stronie) odpowiada z kart od razu, a powolny model jest potrzebny tylko do tego, czego karty nie pokrywają.
- **Pokwitowania odpowiedzi** — Każdą odpowiedź można zapisać jako pokwitowanie: pytanie, cytowane fragmenty i suma kontrolna SHA-256 każdego pliku źródłowego. `receipt check` mówi każdemu, kto ma te same pliki — bez AI i bez biblioteki — czy pliki są niezmienione i czy każdy fragment naprawdę znajduje się w swoim pliku. Pokwitowanie pokazuje, że odpowiedź pasuje do określonych plików; nie jest podpisem i nie dowodzi, kto je sporządził.
- **Stałe pytania** — Zapisz pytanie, a nie wyszukiwanie. `standing run` odpowiada na nie ponownie, gdy przybędą nowe dokumenty, i zgłasza tylko to, co zmieniło się w odpowiedzi: zdania, które są nowe, te, które zniknęły, oraz dokumenty, które są nowe wśród jej źródeł.
- **Adwokat diabła** — Napisz twierdzenie, a `devil` wypisze, co w Twojej bibliotece je popiera, a co przemawia przeciw niemu — zdanie o tej samej rzeczy z inną liczbą albo z przeczeniem — oraz ile niezależnych dokumentów ma każda strona. Nie używa się żadnego modelu. To lista miejsc do przeczytania, a nie werdykt.
- **Pytaj w jednym języku, znajduj we wszystkich** — `xsearch` tłumaczy Twoje pytanie, Twoim własnym silnikiem, na języki, w których napisane są Twoje dokumenty, i przeszukuje każdą wersję; każdy wynik mówi, który język go znalazł, a fragmenty zostają w oryginale. Możesz wpisać tłumaczenia samodzielnie (`--tr`), więc działa to także bez silnika.
- **Cytaty co do milimetra** — Dla fragmentu cytowanego ze skanu albo zdjęcia „Pokaż na stronie” rysuje na obrazie prostokąty dokładnie tam, gdzie znajduje się fragment; dla PDF z warstwą tekstową podaje stronę. W wierszu poleceń: `locate`. Obrazy wymagają tesseract, pliki PDF wymagają poppler.
- **Twoje pismo odręczne, wyuczone z poprawek** — Gdy odręcznie napisane słowo zostało źle odczytane, zapisz to przez `hand correct WRONG RIGHT` (albo „Poprawki pisma odręcznego”). Poprawna pisownia jest podawana modelowi przy następnych stronach tego samego piszącego, a ten sam błąd odczytu jest potem poprawiany. Każdy piszący może mieć własny profil. Nic nie jest trenowane i nic nie opuszcza komputera.
- **Nić dokumentu** — `trail PATH` (albo „Nić dokumentu” w podglądzie) pokazuje, jak dokument trafił do biblioteki i co się z nim od tego czasu działo: przesłany, zapisany z sieci, przybył z LegatorOCR, zindeksowany, przemianowany, cytowany w odpowiedzi. Kroki, które są tylko wywnioskowane z położenia albo nazwy pliku, są oznaczone jako domysły.
- **Wypożyczanie między bibliotekami** — Dzięki `lend serve` inna CartaColibri w Twojej sieci może zadać pytanie Twojej bibliotece za pomocą `borrow`. Twoja biblioteka wyszukuje fragmenty i czekają one na Ciebie; przekazywane są tylko te, które zatwierdzisz — nazwa pliku i tekst, nigdy plik ani ścieżka folderu. Jest wyłączone, dopóki tego nie uruchomisz, wymaga Twojego tokenu i używa zwykłego HTTP: używaj tego w sieci, której ufasz.

## Nowości od 0.2.0-alpha.3 do alpha.14

- **Filtry prosto w polu wyszukiwania** — Wpisz `ext:pdf`, `path:contracts`, `size:>1mb`, `after:2025-01`, `before:2025-06-30` lub `re:INV-\d+` (wyrażenie regularne) obok swoich słów, a wyniki się zawęzą. Działają na stronie internetowej, w wierszu poleceń i przez API.
- **Inteligentne wyszukiwanie** — Zaznacz „Inteligentne wyszukiwanie”, a Twoja lokalna AI doda kilka synonimów i słów pokrewnych (jako zwykłe OR, więc dokładne trafienia nadal są na początku). Dodatkowe słowa widać pod polem. Gdy żaden silnik nie działa, dostajesz po prostu zwykłe wyszukiwanie.
- **Czat z pojedynczymi pytaniami** — Zaznacz „Każde pytanie osobno”, a czat zapomni wcześniejsze pytania: każda odpowiedź pochodzi wyłącznie z Twoich dokumentów, razem z jej źródłami.
- **Serwer MCP dla innych aplikacji AI** — `cartacolibri mcp` pozwala innym aplikacjom AI przeszukiwać Twoją bibliotekę, czytać dokument i zadawać o nim pytania przez Model Context Protocol. Działa tylko do odczytu, na Twoim komputerze i sięga wyłącznie do dokumentów, które zwróciło wyszukiwanie.
- **Zestawienie nowości** — `cartacolibri digest NAME` ponownie uruchamia zapisane wyszukiwanie i zgłasza tylko dokumenty, które pojawiły się od ostatniego razu. Dodaj `--every 60`, by powtarzać co godzinę, `--out report.md`, by dopisywać do pliku, i `--summarize`, by dostać krótkie podsumowanie od lokalnej AI.
- **Wiedz, na ile ufać odpowiedzi** — Każda odpowiedź na czacie pokazuje teraz wynik „Ugruntowanie”: ile z każdego zdania rzeczywiście znajduje się w cytowanych źródłach, wraz ze zdaniami do sprawdzenia i liczbami, których nie ma w żadnym źródle.
- **Porównaj dwa dokumenty i zobacz każde nazwisko i liczbę** — Zaznacz dwa dokumenty i naciśnij „Porównaj 2”, aby zobaczyć zdanie po zdaniu, czym różnią się dwie wersje. „Nazwy i liczby” wyświetla każdy e-mail, link, kwotę, datę i numer telefonu w całej bibliotece oraz miejsce, w którym występuje. W wierszu poleceń: `compare` i `entities`.
- **Wykrywaj sprzeczności, oglądaj mapę tematów, śledź zmiany** — „Konflikty” wyświetla zdania w różnych dokumentach, które zgadzają się poza liczbą lub datą (500 vs 550). „Mapa tematów” grupuje dokumenty według tego, o czym są. „Co nowego” pokazuje, co zmieniło się od danej daty. W wierszu poleceń: `conflicts`, `topics`, `changes --since`.
- **Sprawdź własny tekst z Twoją biblioteką** — Wklej szkic do „Sprawdź mój tekst”, a każde zdanie zostanie oznaczone jako potwierdzone, częściowo potwierdzone, liczby się różnią lub nie znaleziono, wraz z najlepszymi dowodami z Twoich dokumentów. „Teczka” zbiera wszystko, co Twoja biblioteka mówi o danym nazwisku lub terminie, razem z datami i kwotami. Inne aplikacje AI dostają oba narzędzia przez serwer MCP.
- **Pytaj o przedział czasu i dostawaj zestawienia jako plik e-mail** — Na czacie wybierz „Dokumenty od … do …”, a odpowiedź pochodzi tylko z dokumentów zmodyfikowanych w tym okresie (CLI: `chat --since --until`). Mapa tematów jest teraz obrazem z bąbelków, które możesz klikać. `digest --mail-to you@example.org` zapisuje też każdy raport jako plik e-mail w folderze skrzynki nadawczej; dodaj `--sendmail`, aby przekazać go programowi pocztowemu Twojego komputera. Nic poza tym nie opuszcza Twojego komputera.
- **Podłącz znane Ci usługi czatu i porównuj je** — `cartacolibri providers` wyświetla Ollama, LM Studio, openset-llm, Locally Uncensored, Mistral, OpenAI, Gemini, Cohere, NVIDIA, Claude i Meta; `--provider NAME:MODEL` używa jednej z nich na czacie i w zadaniach, a `versus` zadaje kilku to samo pytanie na tych samych fragmentach. Usługi w chmurze wymagają `--allow-cloud` i klucza, ponieważ Twoje fragmenty są do nich wysyłane.
- **Historia czatu i przycisk do przeglądarki web-grab** — Pod czatem jest teraz lista Twoich dawnych rozmów: przeszukuj je, otwórz jedną, aby ją przeczytać i kontynuować od miejsca, w którym przerwano, usuń jedną lub wszystkie. Są przechowywane tylko w Twojej przeglądarce. W „Wczytaj dane” nowy przycisk otwiera przeglądarkę web-grab na tej samej bibliotece. Możesz też zapisać całą historię jako jeden plik i zaimportować ją z powrotem; to ten sam otwarty format, którego używa Colibri Companion ([docs/CHAT-HISTORY.pl.md](../CHAT-HISTORY.pl.md)).
- **OCR z LegatorOCR, „Usuń zaznaczone”, czytelne powody pominięcia** — Skany i zdjęcia można teraz czytać przez LegatorOCR, ten sam program, którego używa Colibri Companion (tesseract nadal działa). Nowy przycisk „Usuń zaznaczone”, `cartacolibri forget` i ✕ obok pominiętych plików usuwają je z biblioteki na stałe, nie ruszając samych plików. Powody pominięcia pliku pojawiają się teraz w Twoim języku, a limit rozmiaru 80 MB można podnieść przez CARTACOLIBRI_MAX_FILE_MB.
- **Znajdź kopie i czytaj bibliotekę jako oś czasu** — „Duplikaty” wyświetla dokumenty, które są kopiami lub prawie kopiami siebie nawzajem, z podobieństwem. „Chronologia” układa każde datowane zdanie Twojej biblioteki w porządku czasowym, z dokumentem, z którego pochodzi. W wierszu poleceń: `dupes`, `chronology`.
- **Szukaj po znaczeniu, mierz swoje wyszukiwanie, więcej formatów** — `embed` przygotowuje wyszukiwanie po znaczeniu za pomocą modelu embeddingów Twojego lokalnego silnika; `search --mode hybrid` znajduje wtedy teksty używające innych słów niż Twoje pytanie, a `eval` mierzy, jak dobrze każdy tryb znajduje to, czego oczekujesz. Nowe formaty: tar i tar.gz, arkusze i prezentacje OpenDocument, pliki Office z makrami oraz stare doc, xls i ppt przez antiword, catdoc lub LibreOffice. Narzędzia dla całej biblioteki (nazwy i liczby, kopie, konflikty, tematy) przyspieszyły z minut do poniżej sekundy na 20 000 dokumentów, a filtry widzą teraz całą bibliotekę.
- **Przyciski, które mówią prawdę, i koniec z limitem 10 minut** — „Otwórz przeglądarkę web-grab” sprawdza teraz, czy przeglądarka naprawdę się otworzyła, a jeśli nie, pokazuje podany przez nią powód. Nowy przycisk „Otwórz LegatorOCR” obok opcji OCR otwiera okno LegatorOCR. Długie zadanie lub czat (duży model na dużej grupie może trwać wiele minut) nie jest już przerywane przez stronę po 10 minutach komunikatem „The operation was aborted”: liczy się tylko własny limit silnika, a zegar pokazuje, jak długo to trwa.
- **LegatorOCR sam trafia na miejsce i czyta szerokie skany w całości** — CartaColibri szuka teraz LegatorOCR obok siebie, w folderze `App` i w folderach rozpakowanego pobrania oraz zauważa dodaną kopię bez ponownego uruchamiania. Szerokie skany JPG nie są już dzielone na dwie części, więc żadne linie nie giną, a zeskanowane PDF-y są czytane przez OCR nawet przy zainstalowanym poppler. „Otwórz LegatorOCR” tworzy też folder `from-legatorocr`, który należy do Twojej biblioteki: zapisz tam PDF lub tekst, a dołączy do biblioteki przy następnym indeksowaniu.
- **Zapisuj z LegatorOCR prosto do swojej biblioteki** — Gdy LegatorOCR jest otwarty z CartaColibri, jego menu Plik oferuje teraz „Zapisz PDF w bibliotece CartaColibri”. PDF trafia do folderu `from-legatorocr` Twojej biblioteki bez okna dialogowego pliku (istniejąca nazwa dostaje -2, -3, … żeby nic nie zostało zastąpione) i jest indeksowany razem z resztą. Wymaga to wersji LegatorOCR zawierającej nową pozycję menu; starsze nadal działają, tylko zapisujesz do tego folderu ręcznie.
- **Sortuj bibliotekę i wyniki według dowolnej kolumny** — Kliknij nagłówek kolumny na liście biblioteki lub w wynikach wyszukiwania, aby posortować: nazwa od A do Z, typ, rozmiar (największe najpierw) lub lokalizacja. Drugie kliknięcie odwraca kolejność, trzecie przywraca pierwotną kolejność (dla wyników: według trafności). Strzałka w nagłówku pokazuje kierunek, nagłówki działają z klawiatury (Tab, potem Enter lub Spacja), a czytniki ekranu zapowiadają kolejność.
- **To, co zapisze LegatorOCR, samo trafia do biblioteki, a dokumentom możesz zmieniać nazwy** — Pliki zapisane przez LegatorOCR w folderze biblioteki `from-legatorocr` są teraz wychwytywane automatycznie: w ciągu kilku sekund od ukończenia pliku jest on indeksowany i pojawia się na liście, a komunikat podaje, ile ich przybyło. Nie trzeba naciskać „Aktualizuj indeks”. Nowy przycisk Zmień nazwę obok Usuń zaznaczone zmienia nazwę samego pliku w jego własnym folderze (rozszerzenie zostaje, zajęta nazwa jest odrzucana), a wpis w bibliotece i każda grupa, która go zawiera, podążają za zmianą, więc nic nie jest indeksowane ponownie.
- **Czytaj ręcznie pisane listy i zachowaj tylko wydarzenia** — Włącz „Czytaj pismo odręczne” (w panelu bocznym, albo `--handwriting`, albo `CARTACOLIBRI_HANDWRITING=1`), a zdjęcia lub skany ręcznie pisanych listów są wysyłane do Twojego własnego silnika AI, który patrzy na obraz i zapisuje tekst; ten tekst jest indeksowany i można go przeszukiwać jak każdy dokument. Jeśli model nie widzi obrazów, używany jest zwykły OCR. Nowe zadanie, Listy: tylko wydarzenia (`cartacolibri task letters`), pisze potem streszczenie zachowujące tylko to, co się wydarzyło — kto, co, kiedy, gdzie — a pomija pozdrowienia, uczucia i opinie; słowo, którego model nie potrafił odczytać, pozostaje [illegible] i nigdy nie jest zgadywane. Modelem jest pierwszy wymieniony przez Twój silnik lub `COLI_VISION_MODEL`. Aby czytać jak najlepiej, obraz jest najpierw prostowany, a jego cienie wyrównywane, wysokie strony są cięte na zachodzące na siebie pasy, każda strona jest czytana dwa razy (poprawiona i zwykła), a oba odczyty są porównywane słowo po słowie; wątpliwe słowa są oznaczane [?word], a nazwy, liczby i daty nigdy nie są zgadywane. Najlepszy model wizyjny wymieniony przez Twój silnik jest wybierany sam, lista nazw i miejsc w `handwriting-words.txt` (po jednej w wierszu, w folderze danych CartaColibri) pomaga modelowi je zapisywać, `COLI_HANDWRITING_LANG` podaje mu język, a każdy odczyt jest zachowywany, więc strona nigdy nie jest czytana dwa razy. Działają też obrazy TIFF i BMP, a `COLI_HANDWRITING_QUALITY=fast` zamienia staranność na szybkość. Obrazy trafiają tylko do silnika na tym komputerze lub w Twojej sieci lokalnej (gdziekolwiek indziej wymaga `COLI_ALLOW_CLOUD=1`), pusta strona nigdy nie jest wysyłana do modelu, a strona, której przetwarzanie nie powiodło się w połowie, jest wznawiana od miejsca przerwania.
- **Pismo odręczne: krzywe, odwrócone i liniowane strony czytane lepiej** — Strona sfotografowana pod skosem jest najpierw prostowana, linie zeszytu są usuwane, a biurko i puste marginesy przycinane, tak że pismo wypełnia obraz. Jeśli pierwszy pas nie wygląda jak język, strona jest próbowana obrócona o ćwierć, pół i trzy czwarte obrotu, a zachowywane jest najlepsze ułożenie: zdjęcie zrobione bokiem lub skan włożony do góry nogami nie wraca już jako bezsens. Wysokie strony są cięte między wierszami tekstu, nigdy przez wiersz, a odczyty każdego pasa są porównywane osobno, więc długa strona jest sprawdzana wiersz po wierszu. Nazwy z `handwriting-words.txt` są przywracane do Twojej pisowni, gdy odczyt zapisał je bez znaków diakrytycznych lub z jedną literą niezgodną, rumuńskie ș i ț zawsze wychodzą z przecinkiem (nigdy z cedillą), gadanina modelu, niekończące się powtórzenia i niewidoczne znaki są usuwane, a prompt zna teraz pismo i dawną pisownię języka (Kurrent dla niemieckiego, starszy rumuński). Dla najstaranniejszego czytania ustaw `COLI_HANDWRITING_QUALITY=max`: trzeci odczyt o wysokim kontraście, każdy z trzech zadany w inny sposób (litera po literze, najpierw cyfry i daty), oraz głosowanie.
- **Boczne przyciski dla LegatorOCR, historii czatu i kopii zapasowej biblioteki; szybciej przy dużych bibliotekach** — Trzy nowe przyciski na pasku bocznym: „Otwórz LegatorOCR” (przeniesiony tam z panelu biblioteki), „Historia czatu” (otwiera czat przy twoich wcześniejszych rozmowach) i „Kopia zapasowa biblioteki”. Okno kopii pobiera kopię, a teraz potrafi ją też przywrócić: wybierz plik zip, zostanie od razu sprawdzony i przywrócony przy następnym uruchomieniu CartaColibri; do tego czasu możesz anulować. Biblioteka z tysiącami dokumentów otwiera się szybciej: lista buduje pierwsze 300 wierszy i dodaje kolejne podczas przewijania, a dwa obrazki strony są znacznie mniejsze.

## Nowości w 0.2.0-alpha.2

- **Adres silnika po prostu działa** — `http://127.0.0.1:8000` i `http://127.0.0.1:8000/v1` są oba w porządku. CartaColibri czyta listę modeli z `/v1/models`, sam wybiera załadowany model i nie potrzebuje już strony `/health`. To naprawia komunikat „AI engine not running (404)”.
- **Sam znajduje Twoją AI** — CartaColibri szuka działającego silnika na tym komputerze: we własnych ustawieniach Colibri Companion, w pliku wykrywania, a potem na zwykłych portach lokalnych (8000, 8080, 11434, 1234, 8001, 5000). Sprawdzane są wyłącznie adresy pętli zwrotnej. Otwórz ⚙, aby zobaczyć, co znaleziono, albo naciśnij „Uruchom Colibri Companion”.
- **Status na żywo i prędkość** — Nagłówek pokazuje działający model i informację, czy został znaleziony automatycznie, odświeżaną co kilka sekund. Pod każdą odpowiedzią widzisz zużyte tokeny i prędkość; poniżej 3 tokenów/s dostajesz podpowiedź, aby wybrać mniejszy model. Żądania trafiają do silnika pojedynczo.
- **Strony internetowe z okna importu** — W „Wczytaj dane” kanały wiadomości ustąpiły miejsca web-grab: wklej adres i zapisz stronę jako jeden samodzielny plik HTML lub MHTML w swojej bibliotece. Kanały nadal są, tylko schowane.
- **Trzy przyciski w przeglądarce web-grab** — „Zapisz do folderu” zachowuje kopię tekstową w Twojej bibliotece, „Pobierz HTML strony” zapisuje stronę (Shift+kliknięcie dla MHTML), „PDF” drukuje ją do PDF. PDF w Linuksie powstaje po cichu; w Windows i macOS otwiera się okno drukowania i wybierasz „Zapisz jako PDF”.
- **Zapisane strony są przeszukiwalne** — Pliki `.mhtml` i `.html` są indeksowane z właściwym zestawem znaków, więc zapisana strona jest znajdowana jak każdy dokument. Elementy strony znajdujące się pod adresami prywatnymi nigdy nie są pobierane ani linkowane.

## Szybki start

Zbuduj go (lub pobierz przenośny zip) i uruchom lokalną stronę. Do zadań AI uruchom też silnik Colibrì z modelem mieszczącym się w Twoim RAM (zobacz jego dokumentację):

```bash
git clone https://github.com/chiuta/CartaColibri
cd CartaColibri
cargo build --release                       # Rust 1.90+, or use the portable zip
./target/release/cartacolibri serve         # then open http://127.0.0.1:8765/
coli web --model ~/colibri-models/<model>   # Colibrì engine, only for the AI tasks
```

Albo użyj wiersza poleceń, bez potrzeby modelu, by to wypróbować (`--mock` to rozwiązanie awaryjne offline):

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
| `start [--folder F] [--port N] [--no-open] [--no-serve]` | Przewodnik startowy: wybierz folder, zaindeksuj go, otwórz stronę internetową. |
| `doctor` | Sprawdza silnik, OCR, narzędzia PDF, dysk i port oraz wypisuje dokładne rozwiązanie każdego problemu. |
| `add FOLDER`, `remove FOLDER`, `folders`, `index [FOLDER]`, `problems` | Rejestruje lub zapomina folder (pliki nigdy nie są ruszane), wyświetla foldery, indeksuje ponownie i wyświetla pliki, których nie dało się odczytać. |
| `watch [--interval S]` | Utrzymuje indeks na bieżąco: skanuje foldery ponownie co S sekund. |
| `search QUERY [--ext pdf,txt] [--min-kb N] [--max-kb N] [--path P] [--group G] [--mode bm25\|semantic\|hybrid] [--json]` | Przeszukuje bibliotekę. Słowa, „frazy”, prefiks*, AND/OR/NOT oraz filtry prosto w zapytaniu: `ext:pdf` `path:contracts` `size:>1mb` `after:2025-01` `before:2025-06-30` `re:INV-\d+`. |
| `list [--group G] [--json]`, `group set/list/show/rm/from-search` | Wyświetla dokumenty; grupy to nazwane zbiory dokumentów, które możesz przeszukiwać lub o które możesz pytać. |
| `summarize`, `extract`, `synthesize` (same options as `task`, with `--fields`) | Skróty do trzech głównych zadań: streść każdy dokument, wydobądź pola albo połącz kilka w jedną odpowiedź. |
| `grab URL`, `bookmarklet` | Zapisuje stronę internetową w bibliotece (HTML, MHTML lub PDF); bookmarklet robi to z dowolnej przeglądarki. |
| `serve [--port N] [--url ENGINE]` | Uruchamia stronę internetową na tym komputerze (http://127.0.0.1:PORT). |
| `completions bash\|zsh\|fish\|powershell`, `import-json FILE` | Wypisuje skrypt uzupełniania klawiszem Tab dla Twojej powłoki; ponownie importuje tagi, gwiazdki, notatki i grupy wyeksportowane jako JSON. |
| `task NAME [request] --group G \| --tag T \| --query Q [--mock] [--verify] [--lang xx] [--save md\|html\|txt]` | 14 zadań (compare, timeline, glossary, outline, actions, faq, flashcards, quiz, translate, explain, contradictions, summarize, extract, synthesize); `--verify` oznacza zdania, których `[S#]` tekst nie potwierdza |
| `chat [--group G] [--since DATE] [--until DATE] [--lang xx] [--fallback]` | wieloetapowe pytania do Twojej biblioteki; odpowiedzi są cytowane albo mówią „nie znaleziono w Twoich dokumentach” |
| `tag add/rm/list/show`, `star [--off]`, `note` | Twoja własna organizacja, zachowywana przy ponownym indeksowaniu |
| `saved add/list/run/rm` | zapisane wyszukiwania / inteligentne kolekcje |
| `recent`, `related PATH` | co ostatnio otwierałeś; podobne dokumenty |
| `export [--saved NAME] --format md\|csv\|json\|zip` | udostępnij grupę, tag lub zapisane wyszukiwanie z cytatami |
| `backup OUT [--index]`, `backup-check ZIP`, `restore ZIP` | kopia zapasowa w jednym pliku z sumami kontrolnymi; sprawdź ją; przywróć ją |
| `verify [--repair]` | sprawdź indeks; z `--repair` odbuduj go z Twoich plików |
| `stats`, `timeline` | liczby o Twojej bibliotece; dokumenty według miesięcy |
| `import PATH` | zakładki `.html`, folder Obsidian, `.bib`, Pocket/Raindrop `.csv`, Evernote `.enex` |
| `feeds add/list/rm/poll`, `feeds opml-import/opml-export` | subskrypcje RSS/Atom zapisywane jako notatki |
| `webwatch`, `history` | obserwowane strony internetowe z porównaniem zmian; opcjonalna historia przeglądania |
| `forget PATH… \| --list \| --undo PATH…` | Usuwa pliki z biblioteki na stałe (tak samo jak „Usuń zaznaczone” na stronie): same pliki nigdy nie są ruszane, a ponowne indeksowanie ich nie przywraca. `--list` je pokazuje, `--undo` wpuszcza je z powrotem. |
| `providers [--json]` | Wyświetla usługi czatu, które możesz podłączyć (Ollama, LM Studio, openset-llm, Locally Uncensored, Mistral, OpenAI, Gemini, Cohere, NVIDIA, Claude, Meta) i które są gotowe. Użyj jednej przez `--provider NAME[:MODEL]` w `chat`, `task`, `summarize`…; usługi w chmurze wymagają też `--allow-cloud` i klucza, ponieważ Twoje fragmenty są do nich wysyłane. |
| `versus "QUESTION" [--providers mock,colibri,ollama:llama3.2,mistral:MODEL…] [--group G] [--lang xx] [--allow-cloud] [--json]` | Zadaje kilku modelom to samo pytanie na tych samych fragmentach i porównuje je: czas, długość, cytaty i ile cytatów wygląda na niepotwierdzone, a potem każdą odpowiedź. |
| `digest NAME [--every MIN] [--out FILE.md] [--summarize] [--all] [--mail-to ADDR [--sendmail]]` | Ponownie uruchamia zapisane wyszukiwanie i zgłasza tylko dokumenty, które są nowe od ostatniego razu; powtarza, dopisuje do pliku, streszcza za pomocą Twojej lokalnej AI albo zapisuje plik e-mail w folderze skrzynki nadawczej. |
| `entities [--kind email\|url\|money\|date\|phone] [--group G] [--json]` | Każdy e-mail, link, kwota, data i numer telefonu wspomniane w Twoich dokumentach, z dokumentami, w których występują. |
| `compare A B [--json]` | Porównuje dwa dokumenty zdanie po zdaniu: jak bardzo są podobne i co jest tylko w jednym z nich (A i B to ścieżki lub ich końcówki). |
| `conflicts [--group G] [--json]` | Pary zdań w różnych dokumentach, które zgadzają się poza liczbą lub datą (500 vs 550): kandydaci do sprawdzenia, nie wyroki. |
| `dupes [--group G] [--min 0.6] [--json]` | Znajduje dokumenty, które są kopiami lub prawie kopiami siebie nawzajem (eksporty, szkice, ten sam plik zapisany dwa razy), z podobieństwem i tym, jaka część mniejszego mieści się w drugim. |
| `chronology [--group G] [--limit N] [--json]` | Każde datowane zdanie biblioteki w porządku czasowym, z dokumentem, z którego pochodzi (daty w postaci 2025-03-12, 12.03.2025 lub 12/03/2025, najpierw dzień; lub z nazwą miesiąca w jednym z 8 języków: 12 March 2025, 12 martie 2025). Miesięczną liczbę dokumentów podaje `timeline`. |
| `embed [--embed-model M] [--batch 32] [--limit N] [--reset] [--mock] [--json]` | Przygotowuje wyszukiwanie po znaczeniu: model embeddingów Twojego lokalnego silnika zamienia każdy fragment w wektor przechowywany we własnym indeksie biblioteki. Przyrostowe (tylko nowe lub zmienione fragmenty), wznawialne (`--limit`) i nic nie opuszcza Twojej maszyny. Potem `search --mode semantic` lub `--mode hybrid` (słowa i znaczenie połączone) znajduje teksty używające innych słów niż Twoje pytanie. |
| `eval FILE [--modes bm25,semantic,hybrid] [--json]` | Mierzy, jak dobrze wyszukiwanie znajduje to, czego oczekujesz. FILE ma jedno pytanie w wierszu z oczekiwanymi plikami (`question<TAB>file1,file2`) albo jest JSON-em (`[{"q": "...", "expect": ["lease.txt"]}]`). Wypisuje hit@1, hit@5, hit@10 i MRR dla każdego trybu oraz pytania, które nie zostały znalezione. |
| `topics [--json]` | Grupuje dokumenty według tego, o czym są (ich najbardziej charakterystyczne słowa). |
| `dossier TERM [--json]` | Wszystko, co biblioteka mówi o nazwisku lub terminie: fragmenty według dokumentu oraz znalezione w nich daty i kwoty. |
| `changes --since DATE [--json]` | Dokumenty zmodyfikowane od daty (RRRR, RRRR-MM lub RRRR-MM-DD), od najnowszych. |
| `factcheck FILE\|- [--json]` | Sprawdza Twój tekst z biblioteką: każde zdanie jest oznaczone jako potwierdzone, częściowe, liczby się różnią lub nie znaleziono, wraz z najlepszymi dowodami. |
| `mcp [--url ENGINE] [--mock]` | Serwer MCP przez stdio, aby inne aplikacje AI mogły przeszukiwać, czytać, pytać, sprawdzać fakty i wyszukiwać teczki w Twojej bibliotece (tylko do odczytu). |
| `exam [--n 40] [--group G] [--modes bm25,semantic,hybrid] [--answers N] [--json]` | Własny egzamin biblioteki: pytania ułożone ze zdań z Twoich dokumentów oceniają każdy tryb wyszukiwania, z oceną od 1 do 10 i radami. `--answers N` zadaje też N pytań czatowi i zgłasza, jak dobrze ugruntowane są odpowiedzi. |
| `gaps [--group G] [--json]` | Czego brakuje, bez AI: dokumenty wspomniane, ale nieobecne, dziury w numerowanych nazwach plików, miesiące bez żadnego dokumentu. |
| `ladder "QUESTION" [--small NAME:MODEL]… [--min 60] [--group G] [--lang xx] [--receipt FILE] [--json]` | Odpowiedzi, które wspinają się tylko tak wysoko, jak trzeba: najpierw offline bez modelu, potem modele `--small`, potem główny; mówi, który szczebel odpowiedział. |
| `night status`, `night run [--max N] [--minutes M] [--quick]`, `night show PATH`, `night ask "QUESTION"` | Nocna zmiana: karta dla każdego nowego dokumentu (streszczenie, pytania, na które odpowiada, daty, kwoty, kontakty); `night ask` odpowiada z kart od razu, bez modelu. |
| `receipt make "QUESTION" [--out FILE]`, `receipt check FILE [--root DIR] [--json]` | Pokwitowanie zawiera pytanie, cytowane fragmenty i sumę kontrolną SHA-256 każdego pliku źródłowego; `receipt check` sprawdza je bez AI i bez biblioteki. Nie jest podpisem. |
| `standing add NAME "QUESTION"`, `standing list`, `standing rm NAME`, `standing run [NAME] [--every MIN] [--json]` | Stałe pytania: `run` odpowiada na nie ponownie i zgłasza tylko to, co zmieniło się w odpowiedzi. |
| `devil "STATEMENT" [--group G] [--json]` | Adwokat diabła: co popiera twierdzenie, a co przemawia przeciw niemu (inna liczba, przeczenie), z niezależnymi dokumentami po każdej stronie. Bez modelu; to nie werdykt. |
| `xsearch "QUESTION" [--langs hu,de] [--tr "hu: …; de: …"] [--gloss] [--group G] [--json]` | Pytaj w jednym języku, znajduj we wszystkich: pytanie jest wyszukiwane w każdym języku Twoich dokumentów, przetłumaczone przez Twój silnik albo przez Ciebie (`--tr`); `--gloss` tłumaczy znalezione fragmenty. |
| `locate PATH "PASSAGE" [--json]` | Gdzie na stronie znajduje się fragment: strona i jeden prostokąt na każdy wiersz. Obrazy wymagają tesseract, pliki PDF z warstwą tekstową wymagają poppler. |
| `hand correct WRONG RIGHT [--hand NAME]`, `hand assign PATH NAME`, `hand forget WRONG`, `hand list`, `hand reread PATH` | Profile pisma odręcznego: poprawione słowo jest używane przy następnych stronach tego samego piszącego; `reread` sprawia, że dokument zostanie odczytany ponownie przy następnym `index`. |
| `trail PATH [--json]` | Nić dokumentu: jak trafił do biblioteki i co się z nim od tego czasu działo; wywnioskowane kroki są oznaczone jako domysły. |
| `lend serve [--port 8766] [--bind 127.0.0.1]`, `lend token`, `lend pending`, `lend approve ID [--only 1,3]`, `lend deny ID` | Pozwala innej CartaColibri w Twojej sieci pytać Twoją bibliotekę; przekazywane są tylko fragmenty, które zatwierdzisz, nigdy plik ani ścieżka folderu. Zwykłe HTTP: używaj tego w sieci, której ufasz. |
| `borrow URL "QUESTION" --token TOKEN [--wait 120] [--json]` | Zadaje pytanie innej bibliotece CartaColibri i czeka na fragmenty, które zatwierdzi jej właściciel. |

## Jak to się składa w całość

Warstwa 0 — Twoje foldery (tylko do odczytu) → RAG-fetch — indeks, wyszukiwanie, grupy → RAG-CARTA — zadania AI przez silnik Colibrì.

## Najczęściej zadawane pytania

**Co znaczy „lokalnie”?**  
Wszystko działa na Twoim własnym komputerze: strona, indeks wyszukiwania i model AI. Działa z odłączonym kablem sieciowym. Jedynymi wyjątkami są web-grab, który pobiera strony internetowe, o które prosisz, oraz opcjonalne sprawdzanie nowej wersji (`cartacolibri doctor --check-update`), które uruchamia się tylko na Twoją prośbę.

**Czy moje dane są dokądś wysyłane?**  
Nie. Nie ma chmury, konta, telemetrii ani analityki. Jedyny ruch opuszczający Twoją maszynę to ten, o który wyraźnie poprosisz: na przykład strony internetowe pobierane przez web-grab albo, przy `cartacolibri doctor --check-update`, zapytanie do api.github.com (który widzi Twój adres IP) w celu sprawdzenia, czy jest nowa wersja. Szczegóły są w „Prywatność i bezpieczeństwo”.

**Colibrì nie działa. Czy mogę mimo to używać programu?**  
Tak. Biblioteka i wyszukiwanie nigdy nie potrzebują modelu. Do streszczania, wydobywania i syntezy zaznacz **Tryb offline (bez modelu)** (`--mock` w wierszu poleceń): dostajesz zwykłą odpowiedź zbudowaną z Twoich plików, z cytatami, ale bez prawdziwego sformułowania AI. Aby uzyskać prawdziwe odpowiedzi, uruchom silnik Colibrì.

**Czym jest Colibrì i czy go potrzebuję?**  
[Colibrì](https://github.com/JustVugg/colibri) to osobny lokalny silnik, który uruchamia model językowy. Potrzebujesz go tylko do odpowiedzi AI. Wybierz model, którego plik jest mniejszy niż Twoja wolna pamięć RAM, i zacznij od małego. Zobacz własną dokumentację Colibrì.

**Jakie pliki potrafi czytać?**  
Teksty i notatki (txt, md, rst, log, csv, json, yaml, html, rtf), pliki PDF, Word, OpenDocument, PowerPoint i Excel (docx, odt, pptx, xlsx), epub oraz, przy włączonym OCR, obrazy i zeskanowane PDF-y. Także e-maile (eml, mbox), kalendarze i kontakty (ics, vcf), archiwa zip, tar i tar.gz, arkusze i prezentacje OpenDocument (ods, odp) oraz stare pliki doc, xls i ppt, gdy zainstalowany jest antiword, catdoc lub LibreOffice.

**A skany i zdjęcia dokumentów?**  
Włącz OCR (`--ocr` lub `CARTACOLIBRI_OCR=1`). Wymaga zainstalowanego na Twoim komputerze `tesseract` oraz `pdftoppm` dla zeskanowanych PDF-ów. Strona informuje, gdy brakuje tesseract.

**Jak zaktualizować?**  
Wersja przenośna: pobierz nowszy zip i rozpakuj go. Ze źródeł: `git pull`, potem `cargo build --release`. Twoje dane w `~/.cartacolibri` zostają tam, gdzie są, a indeks odświeża się sam, tylko dla tego, co się zmieniło.

**Jak usunąć wszystko?**  
Usuń folder programu, a potem folder stanu `~/.cartacolibri` (lub miejsce, na które wskazuje `CARTACOLIBRI_HOME`). To wszystko: Twoje własne dokumenty nigdy nie były ruszane.

**Czy w Windows lub macOS jest coś szczególnego?**  
Zip przenośny istnieje dla obu, ale Linux jest najlepiej przetestowanym systemem. Przeglądarka web-grab jest kompilowana w CI dla Windows i macOS i nigdy nie była tam uruchamiana ręcznie. Windows wymaga do niej środowiska WebView2. Jeśli system prosi o potwierdzenie otwarcia pobranego programu, potwierdź tylko wtedy, gdy pobrałeś go ze strony projektu.

**Czy jest stabilny?**  
0.2.0 to pierwsze stabilne wydanie: rdzeń działa i jest przetestowany, a automatyczne testy na GitHubie przechodzą na Linuksie, Windows i macOS. Przeglądarka web-grab nigdy jednak nie była uruchamiana ręcznie na Windows ani macOS. Spodziewaj się drobnych niedociągnięć i daj nam o nich znać.

**Czy potrafi szukać po znaczeniu, nie tylko po słowach?**  
Tak, opcjonalnie. Uruchom raz `cartacolibri embed`: model embeddingów Twojego lokalnego silnika zamienia każdy fragment w liczby, zapisywane w Twoim własnym pliku indeksu (później powtarzane są tylko nowe lub zmienione fragmenty). Wtedy `search --mode hybrid` (lub `semantic`) znajduje tekst, nawet gdy używa on innych słów niż Twoje pytanie. Wymaga modelu embeddingów w silniku (dla Ollama: `ollama pull nomic-embed-text`). Bez niego wyszukiwanie słów działa dokładnie jak dotąd. `cartacolibri eval` mierzy, jak dobrze każdy tryb znajduje to, czego oczekujesz.

**Czego nie potrafi?**  
Nie ma agentów działających samodzielnie, wyszukiwania w sieci, kont użytkowników, aplikacji mobilnej ani synchronizacji między komputerami. Wyszukiwanie słów jest dokładne, ale narzędzia analityczne (sprzeczności, duplikaty, chronologia, nazwy i liczby) opierają się na regułach dla słów i liczb, a nie na rozumieniu: wskazują rzeczy do sprawdzenia, nie są wyrokami. Odpowiedzi są tak dobre, jak model, który uruchamiasz lokalnie. 8 tłumaczeń nie zostało sprawdzonych przez rodzimych użytkowników języka, a projekt jest młody. Poczta w formatach .msg i .pst nie jest odczytywana (wyeksportuj ją do .eml lub .mbox), a audio i wideo nie są transkrybowane.

**Jak tagi, gwiazdki i notatki przetrwają ponowne indeksowanie?**  
Nie są przechowywane w indeksie wyszukiwania. Żyją we własnym małym pliku, `organize.json`, w Twoim folderze `<home>`, powiązane ze ścieżką każdego dokumentu. Dlatego **Aktualizuj indeks**, pełne ponowne indeksowanie, a nawet **Sprawdź/Napraw** (które przebudowuje indeks) ich nie ruszają. Jeśli zmienisz nazwę pliku lub go przeniesiesz, liczy się to jako nowy dokument, więc tagi zostają przy starej ścieżce.

**Jak zrobić kopię zapasową i ją przywrócić?**  
Otwórz **Statystyki** i naciśnij **Pobierz kopię zapasową** (zaznacz pole, aby dołączyć indeks) albo uruchom `cartacolibri backup my.zip`. To pojedynczy zip z sumami kontrolnymi, zawierający Twoje tagi, notatki, grupy, zapisane wyszukiwania i zaimportowane notatki, nigdy Twoje oryginalne dokumenty. `cartacolibri backup-check my.zip` go testuje, a `cartacolibri restore my.zip` przywraca wszystko. Trzymaj zip gdzie indziej niż na tym komputerze.

**Jak zaimportować zakładki, Obsidian lub Zotero?**  
Kliknij **Wczytaj dane** w Bibliotece lub uruchom `cartacolibri import PATH`. Rozumie eksport zakładek przeglądarki (`.html`), folder sejfu Obsidian, plik Zotero/BibTeX `.bib`, pliki `.csv` z Pocket lub Raindrop oraz eksporty Evernote `.enex`. Każdy element staje się małą notatką w Twojej bibliotece, którą możesz przeszukiwać, tagować i cytować. Twoje oryginały są tylko odczytywane.

**Jak działają kanały?**  
W **Wczytaj dane → Kanały wiadomości** wklej adres RSS lub Atom i naciśnij **Subskrybuj**. Gdy naciśniesz **Sprawdź teraz** (lub uruchomisz `cartacolibri feeds poll`), nowe pozycje są zapisywane jako notatki i indeksowane, więc możesz je przeszukiwać i o nie pytać. Nic nie działa samo w tle. Subskrypcje możesz importować i eksportować jako OPML.

**Co robi „weryfikuj cytaty”?**  
Gdy AI odpowie, CartaColibri ponownie czyta każde zdanie. Jeśli zdanie nie ma cytatu `[S#]` albo wskazane źródło w rzeczywistości nie zawiera tego, co mówi zdanie, jest oznaczane `[unsupported]`. To szybka siatka bezpieczeństwa, nie gwarancja: w przypadku czegokolwiek ważnego i tak otwórz źródło.

**Dlaczego strona internetowa została odrzucona?**  
web-grab pobiera tylko strony publiczne. Adresy na Twojej własnej maszynie lub w sieci prywatnej (`localhost`, `192.168.x.x`, `10.x.x.x` i podobne) są odrzucane, aby strona internetowa nigdy nie mogła go nakłonić do czytania Twoich usług wewnętrznych. Jeśli naprawdę tego chcesz, na przykład dla własnego intranetu, uruchom CartaColibri z `CARTACOLIBRI_GRAB_LOCAL=1`.

## Gdy coś pójdzie nie tak

Najpierw spróbuj `cartacolibri doctor`: sprawdza Twoją konfigurację i mówi, co naprawić.

| Objaw | Prawdopodobna przyczyna | Co zrobić |
|---|---|---|
| `cartacolibri: command not found` | Folder programu nie jest w Twojej zmiennej PATH. | Uruchom go pełną ścieżką, na przykład `./target/release/cartacolibri`, albo użyj startera z przenośnego zipa. |
| Strona nie otwiera się pod `http://127.0.0.1:8765/` | Lokalna strona nie działa albo port jest zajęty. | Uruchom `cartacolibri start`. Jeśli port jest zajęty, uruchom `cartacolibri serve --port 8766` i otwórz ten adres. |
| Nie wiesz, co jest nie tak | W konfiguracji czegoś brakuje. | Uruchom `cartacolibri doctor`: sprawdza konfigurację i mówi, co naprawić. |
| Zadania AI zgłaszają, że nie mogą połączyć się z Colibrì | Silnik Colibrì nie działa albo nasłuchuje pod innym adresem (domyślnie `http://127.0.0.1:8000`). | Uruchom go (`coli web --model ~/colibri-models/<model>`) albo podaj jego adres przez `--url`. W międzyczasie zaznacz **Tryb offline (bez modelu)**. |
| Nowe pliki nie pojawiają się w wyszukiwaniu | Indeks jeszcze ich nie widział. | Kliknij **Aktualizuj indeks** albo uruchom `cartacolibri index`. `cartacolibri watch` utrzymuje go na bieżąco automatycznie. |
| Niektóre pliki są wymienione w „Pominięte pliki” | Są uszkodzone, chronione, nieobsługiwane albo to skany. | Uruchom `cartacolibri problems`, aby zobaczyć dlaczego. W przypadku skanów włącz OCR. |
| Skany i obrazy nie dają tekstu | OCR jest wyłączony albo `tesseract` nie jest zainstalowany. | Zainstaluj `tesseract` (oraz `pdftoppm` dla PDF-ów) i dodaj `--ocr` albo ustaw `CARTACOLIBRI_OCR=1`. |
| Odpowiedź brzmi NOT FOUND | Wybrane pliki tego nie zawierają. To celowe: program nigdy nie zgaduje. | Sprawdź, czy wybrano właściwą grupę, przeformułuj pytanie albo dodaj brakujące pliki do grupy. |
| Przeglądarka web-grab się nie otwiera | Brakuje składnika systemu. | Linux: zainstaluj `libwebkit2gtk-4.1`. Windows: zainstaluj środowisko WebView2. W międzyczasie `cartacolibri grab URL` działa bez niego. |
| Twój własny skrypt dostaje `403 missing X-Colibri-UI header` | To kontrola bezpieczeństwa, nie błąd. | Wysyłaj nagłówek `X-Colibri-UI: 1` z każdym wywołaniem `/carta/*`. |
| Indeks wygląda na zepsuty: dziwne wyniki, brakujące pliki, błąd dotyczący bazy danych | Plik indeksu został uszkodzony (na przykład przez awarię lub pełny dysk) albo rozjechał się z Twoimi folderami. | Otwórz **Statystyki**, naciśnij **Sprawdź indeks**, a potem **Napraw indeks**, albo uruchom `cartacolibri verify --repair`. Odbudowuje indeks z Twoich plików; Twoje tagi, notatki i grupy zostają zachowane. |
| Plik został pominięty, bo był „zbyt wolny” | Odczyt trwał dłużej niż limit czasu (domyślnie 120 sekund), zwykle przez ogromny lub uszkodzony PDF albo bardzo duży skan. | Podnieś limit, na przykład `CARTACOLIBRI_EXTRACT_TIMEOUT=600`, potem **Aktualizuj indeks**. Albo podziel / wyeksportuj plik ponownie. Powód jest pokazany w „Pominięte pliki”. |
| „AI engine not running … (404)” | Adres wskazuje na coś, co nie jest silnikiem, albo nie załadowano żadnego modelu. | Otwórz ⚙, naciśnij „Znajdź silnik” i wybierz wymieniony adres; działają zarówno `…:8000`, jak i `…:8000/v1`. Upewnij się, że w Colibri Companion załadowano model. |

## Słownik prostymi słowami

- **Indeks** — Katalog słów wewnątrz Twoich plików, przechowywany, aby wyszukiwanie trwało mgnienie oka zamiast ponownego czytania wszystkiego.
- **RAG** — „Retrieval-augmented generation” (generowanie wzbogacone o wyszukiwanie): najpierw znajdź odpowiednie fragmenty w swoich plikach, potem pozwól AI odpowiadać wyłącznie na ich podstawie.
- **Cytat [S1]** — Znacznik w rodzaju [S1] lub [S2] w odpowiedzi. Wskazuje plik źródłowy, z którego pochodzi zdanie, abyś mógł je sprawdzić.
- **Grupa** — Nazwana lista plików (projekt, temat), którą możesz przeszukiwać lub o którą możesz pytać wielokrotnie.
- **Brama** — Mały adres internetowy (domyślnie `http://127.0.0.1:8000`), przez który CartaColibri rozmawia z silnikiem Colibrì.
- **Migawka** — Zapisana kopia HTML strony internetowej, tworzona przy każdym zapisie za pomocą web-grab, abyś zachował to, co strona mówiła tego dnia.
- **Obserwuj** — Dwie rzeczy: `cartacolibri watch` utrzymuje indeks na bieżąco, a `cartacolibri webwatch` ponownie pobiera strony, które śledzisz, i pokazuje, co się zmieniło.

## Prywatność i bezpieczeństwo

- **Gdzie co jest przechowywane.** Wszystko, co zapisuje CartaColibri, mieści się w jednym folderze, `<home>`: domyślnie `~/.cartacolibri` albo folder z `CARTACOLIBRI_HOME`. W środku: `index.sqlite` (indeks wyszukiwania), `groups.json`, `library/uploads/` (przesłane przez Ciebie pliki), `outputs/` (wyniki, które zdecydowałeś się zapisać), `snapshots/` i `web.json` (zapisane strony internetowe), `highlights.json`, `watch.json`, `settings.json` i `clip.token` (sekret bookmarkletu: nie udostępniaj go).
- **Twoje oryginały są tylko do odczytu.** CartaColibri czyta Twoje dokumenty i nigdy ich nie zmienia, nie przenosi ani nie usuwa.
- **Strona jest wyłącznie lokalna.** Serwer nasłuchuje tylko na `127.0.0.1`, więc inne komputery w Twojej sieci nie mogą się z nim połączyć. Odrzuca też żądania, których adres lub źródło nie jest lokalne.
- **Nagłówek `X-Colibri-UI`.** Każde wywołanie, które strona kieruje do własnego serwera, niesie ten nagłówek. Strona internetowa odwiedzana w innej karcie nie może go dodać, więc nie może sprawić, by Twoja przeglądarka po cichu zaglądała do lokalnej aplikacji.
- **Nic nie opuszcza `127.0.0.1` poza tym, o co poprosisz.** Bez telemetrii, bez analityki, bez chmury. web-grab pobiera tylko adresy, które mu podasz (oraz strony, które wybrałeś do obserwowania), a `cartacolibri doctor --check-update` prosi api.github.com o listę wydań tylko wtedy, gdy go uruchomisz. Strona prezentacji też niczego nie ładuje z innych serwerów.
- **Historia jest domyślnie wyłączona.** Historia przeglądarki web-grab istnieje tylko wtedy, gdy ją włączysz (`cartacolibri history on`), pozostaje na Twoim dysku, a `cartacolibri history clear` ją czyści.

## Uczciwy status

CartaColibri jest w wersji **0.2** (pierwsze stabilne wydanie): działa, ale spodziewaj się drobnych niedociągnięć i rób kopie zapasowe ważnych rzeczy. Linux jest najlepiej przetestowaną platformą: przeglądarka web-grab jest tam testowana automatycznie w CI. Na **Windows i macOS** przeglądarka jest w CI kompilowana, ale **nigdy nie była uruchamiana ręcznie**. Automatyczne testy na GitHubie (CI) przechodzą na Linuksie, Windows i macOS. Twoje dokumenty są bezpieczne w obu przypadkach, bo są tylko odczytywane. Przenośne wersje do pobrania dla Linuksa, Windows i macOS znajdziesz na stronie **Releases** na GitHubie.

## Bezpieczeństwo

Znalazłeś lukę w zabezpieczeniach? Zgłoś ją prywatnie, jak opisano w [SECURITY.md](../../SECURITY.md); prosimy, nie otwieraj najpierw publicznego zgłoszenia. Jak serwer się broni (tylko pętla zwrotna, nagłówek `X-Colibri-UI`, brak adresów prywatnych w web-grab, oryginały tylko do odczytu) jest opisane w [docs/threat-model.md](../threat-model.md).

## Licencja i podziękowania

CartaColibri jest wydany na **licencji Apache-2.0**. To implementacja w Rust typu clean-room: łączy się z silnikiem [Colibrì](https://github.com/JustVugg/colibri) (JustVugg, Apache-2.0) wyłącznie przez jego publiczną bramę HTTP i nie zawiera żadnego jego kodu. Warstwa indeksu i wyszukiwania opiera się na zachowaniu opisanym w publicznym podręczniku DocFetcher; kod DocFetcher nie jest używany. Przeglądarka web-grab jest zbudowana na własnym webview systemu operacyjnego i nie zawiera kodu Falkon.

**Alexandru-Ionuț Chiuță** · **Alexandru Dumbrava** (współautor)

## Więcej

[Pełna dokumentacja](../cartacolibri.md) · [Silnik Colibrì](https://github.com/JustVugg/colibri) · [Współtworzenie](../../CONTRIBUTING.md) · [📄 Ilustrowany samouczek w PDF](CartaColibri-Tutorial.pl.pdf)

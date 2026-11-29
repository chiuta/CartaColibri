# Paczki kontekstu

Dzięki własnemu silnikowi Colibri Companion (`corbul serve --packs DIR`) CartaColibri może wykorzystywać ponownie pracę wykonaną nad każdym źródłem w kolejnych wywołaniach: najpierw streszczenie, potem wyodrębnianie, potem porównanie na tych samych dokumentach, bez ponownego ich czytania.

- Włączysz to opcją `--packs` (w każdym poleceniu, które przyjmuje `--url`) lub zmienną `COLI_PACKS=1`.
- Każde źródło promptu staje się paczką opatrzoną nazwą i krótkim #tagiem zamiast etykiety [S#] (etykieta zależy od pozycji, więc ten sam tekst różniłby się między wywołaniami). Końcówka promptu przypisuje każdy #tag do etykiety [S#], dzięki czemu cytaty i ich sprawdzanie działają jak dotąd.
- Każdy silnik bez `/v1/packs/complete` (colibri, Ollama, usługi chmurowe) jest wykrywany jednorazowo i wtedy używany jest zwykły czat. Chmurowe backendy `--provider` nigdy nie otrzymują paczek.
- Odpowiedź jest zwykłym uzupełnieniem tekstu, bez szablonu czatu modelu: małe modele dostrojone do instrukcji mogą gorzej wykonywać polecenia niż w czacie. Sprawdź to opcją `--verify`.
- Nie zmierzono jeszcze na prawdziwych modelach.

Półkę można zmniejszyć o połowę i skompresować, uruchamiając corbul z `--packs-kv f16` i `--packs-compress` (zaokrąglenie F16 w każdym wierszu; kompresja jest bezstratna).

Jeśli źródła nie mieszczą się w oknie modelu, `--packs-shrink` (lub `COLI_PACKS_SHRINK=1`) pozwala corbulowi zmniejszyć je do najważniejszych wierszy zamiast zakończyć się błędem. Część informacji zostaje utracona; zobacz `docs/SHRINK-MAP.md` w Colibri Companion.

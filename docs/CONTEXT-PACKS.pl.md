# Pakiety kontekstu

Dzięki własnemu silnikowi Colibri Companion (`corbul serve --packs DIR`) CartaColibri może wykorzystywać pracę wykonaną nad każdym źródłem w kolejnych wywołaniach: najpierw streszczenie, potem wyodrębnianie, potem porównanie na tych samych dokumentach — bez ponownego ich czytania.

- Włącz to opcją `--packs` (dowolne polecenie przyjmujące `--url`) lub `COLI_PACKS=1`.
- Każde źródło promptu staje się pakietem z nagłówkiem złożonym z jego nazwy i krótkiego #tagu zamiast etykiety [S#] (etykieta zależy od pozycji, więc ten sam tekst różniłby się między wywołaniami). Końcówka promptu przyporządkowuje każdy #tag do jego etykiety [S#], dzięki czemu cytowania i ich weryfikacja działają jak dotąd.
- Każdy silnik bez `/v1/packs/complete` (colibri, Ollama, usługi chmurowe) jest wykrywany jednorazowo i używany jest zwykły czat. Backendy chmurowe `--provider` nigdy nie otrzymują pakietów.
- Odpowiedzią jest uzupełnienie w czystym tekście, bez szablonu czatu modelu: małe modele dostrojone do instrukcji mogą wykonywać polecenia gorzej niż w czacie. Sprawdzaj za pomocą `--verify`.
- Jeszcze nie zmierzono na prawdziwych modelach.

Półkę można utrzymywać w połowie rozmiaru i skompresowaną, uruchamiając corbul z `--packs-kv f16` i `--packs-compress` (zaokrąglenie F16 w każdym wierszu; kompresja jest bezstratna).

Jeśli źródła nie mieszczą się w oknie modelu, `--packs-shrink` (lub `COLI_PACKS_SHRINK=1`) pozwala corbulowi zmniejszyć je do najważniejszych wierszy zamiast zakończyć się błędem. Informacje zostają utracone; zob. `docs/SHRINK-MAP.md` w Colibri Companion.

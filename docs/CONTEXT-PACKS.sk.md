# Balíky kontextu

S vlastným enginom Colibri Companion (`corbul serve --packs DIR`) môže CartaColibri opätovne využiť prácu vykonanú na každom zdroji naprieč volaniami: zhrnúť, potom extrahovať, potom porovnať nad tými istými dokumentmi bez ich opakovaného čítania.

- Zapnite to pomocou `--packs` (ľubovoľný príkaz, ktorý berie `--url`) alebo `COLI_PACKS=1`.
- Každý zdroj promptu sa stane balíkom uvedeným svojím názvom a krátkym #tagom namiesto označenia [S#] (označenie závisí od poradia, takže by sa ten istý text od volania k volaniu líšil). Koniec promptu priradí každý #tag k jeho označeniu [S#], takže citácie a ich kontroly fungujú ako predtým.
- Každý engine bez `/v1/packs/complete` (colibri, Ollama, cloudové služby) sa zistí raz a použije sa bežný chat. Cloudové backendy `--provider` balíky nikdy nedostanú.
- Odpoveď je dokončenie obyčajného textu bez šablóny chatu modelu: malé modely vyladené na inštrukcie môžu inštrukcie plniť horšie ako v chate. Skontrolujte pomocou `--verify`.
- Zatiaľ nemerané na skutočných modeloch.

Polica sa dá udržať na polovičnej veľkosti a skomprimovať spustením corbul s `--packs-kv f16` a `--packs-compress` (zaokrúhlenie F16 na každom riadku; kompresia je bezstratová).

Ak sa zdroje nezmestia do okna modelu, `--packs-shrink` (alebo `COLI_PACKS_SHRINK=1`) umožní corbul zmenšiť ich na najdôležitejšie riadky namiesto zlyhania. Informácie sa strácajú; pozri `docs/SHRINK-MAP.md` v Colibri Companion.

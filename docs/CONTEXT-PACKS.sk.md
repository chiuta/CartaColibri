# Kontextové balíky

S vlastným enginom Colibri Companion (`corbul serve --packs DIR`) môže CartaColibri opätovne použiť prácu vykonanú na každom zdroji naprieč volaniami: zhrnúť, potom extrahovať, potom porovnať tie isté dokumenty bez toho, aby sa čítali znova.

- Zapneš to cez `--packs` (pri každom príkaze, ktorý berie `--url`) alebo cez `COLI_PACKS=1`.
- Každý zdroj promptu sa stane balíkom s hlavičkou tvorenou jeho názvom a krátkym #tagom namiesto označenia [S#] (označenie závisí od poradia, takže by sa ten istý text z volania na volanie líšil). Koniec promptu priraďuje každému #tagu jeho označenie [S#], takže citácie a ich kontroly fungujú ako predtým.
- Každý engine bez `/v1/packs/complete` (colibri, Ollama, cloudové služby) sa zistí jednorazovo a použije sa obyčajný chat. Cloudové backendy `--provider` balíky nikdy nedostanú.
- Odpoveďou je čistý textový completion bez chatovej šablóny modelu: malé modely vyladené na inštrukcie môžu inštrukcie plniť horšie než v chate. Over to pomocou `--verify`.
- Zatiaľ nemerané na reálnych modeloch.

Poličku možno udržať na polovičnej veľkosti a komprimovať spustením corbul s `--packs-kv f16` a `--packs-compress` (zaokrúhlenie F16 na každom riadku; kompresia je bezstratová).

Ak sa zdroje nezmestia do okna modelu, `--packs-shrink` (alebo `COLI_PACKS_SHRINK=1`) umožní corbulu zmenšiť ich na najdôležitejšie riadky namiesto zlyhania. Informácie sa tým strácajú; pozri `docs/SHRINK-MAP.md` v Colibri Companion.

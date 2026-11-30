# Paketi konteksta

Uz vlastiti pogon Colibri Companiona (`corbul serve --packs DIR`), CartaColibri može ponovno upotrijebiti rad obavljen na svakom izvoru kroz više poziva: sažimanje, zatim izdvajanje, zatim usporedba nad istim dokumentima bez ponovnog čitanja.

- Uključite s `--packs` (bilo koja naredba koja prima `--url`) ili `COLI_PACKS=1`.
- Svaki izvor upita postaje paket s naslovom od njegova imena i kratke #oznake umjesto njegove [S#] oznake (oznaka ovisi o položaju, pa bi se isti tekst razlikovao od poziva do poziva). Rep upita preslikava svaku #oznaku na njezinu [S#] oznaku, pa citati i njihove provjere rade kao prije.
- Svaki pogon bez `/v1/packs/complete` (colibri, Ollama, oblačne usluge) otkriva se jednom i koristi se običan chat. Oblačni `--provider` backendovi nikad ne primaju pakete.
- Odgovor je dovršetak običnog teksta, bez predloška chata modela: mali modeli podešeni za upute mogu slabije slijediti upute nego u chatu. Provjerite s `--verify`.
- Još nije mjereno na pravim modelima.

Polica se može držati na pola veličine i komprimirana pokretanjem corbula s `--packs-kv f16` i `--packs-compress` (F16 zaokruživanje svakog retka; kompresija je bez gubitaka).

Ako izvori ne stanu u prozor modela, `--packs-shrink` (ili `COLI_PACKS_SHRINK=1`) dopušta corbulu da ih smanji na retke koji su najvažniji umjesto da zakaže. Informacije se gube; vidi `docs/SHRINK-MAP.md` Colibri Companiona.

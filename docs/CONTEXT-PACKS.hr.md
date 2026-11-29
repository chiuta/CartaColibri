# Paketi konteksta

Uz vlastiti engine Colibri Companiona (`corbul serve --packs DIR`), CartaColibri može ponovno iskoristiti posao obavljen na svakom izvoru kroz više poziva: sažmi, zatim izvuci, zatim usporedi nad istim dokumentima, bez ponovnog čitanja.

- Uključi ga s `--packs` (bilo koja naredba koja prima `--url`) ili `COLI_PACKS=1`.
- Svaki izvor upita postaje paket s naslovom od svog imena i kratke oznake #tag umjesto oznake [S#] (oznaka ovisi o položaju, pa bi se isti tekst razlikovao od poziva do poziva). Kraj upita preslikava svaki #tag na njegovu oznaku [S#], tako da citati i njihove provjere rade kao prije.
- Svaki engine bez `/v1/packs/complete` (colibri, Ollama, oblačne usluge) prepoznaje se jednom i koristi se obični chat. Oblačni `--provider` backendovi nikad ne primaju pakete.
- Odgovor je običan tekstualni završetak, bez chat predloška modela: mali modeli podešeni za upute mogu slijediti upute slabije nego u chatu. Provjeri s `--verify`.
- Još nije izmjereno na stvarnim modelima.

Polica se može držati na pola veličine i komprimirati pokretanjem corbula s `--packs-kv f16` i `--packs-compress` (F16 zaokruživanje na svakom retku; kompresija je bez gubitaka).

Ako izvori ne stanu u prozor modela, `--packs-shrink` (ili `COLI_PACKS_SHRINK=1`) omogućuje corbulu da ih smanji na najvažnije retke umjesto da zakaže. Informacije se gube; vidi `docs/SHRINK-MAP.md` Colibri Companiona.

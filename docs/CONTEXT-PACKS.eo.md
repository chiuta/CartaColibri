# Kontekstaj pakoj

Per la propra motoro de Colibri Companion (`corbul serve --packs DIR`), CartaColibri povas reuzi la laboron faritan pri ĉiu fonto tra vokoj: resumi, poste ĉerpi, poste kompari super la samaj dokumentoj sen relegi ilin.

- Ŝaltu ĝin per `--packs` (ajna komando, kiu prenas `--url`) aŭ `COLI_PACKS=1`.
- Ĉiu fonto de prompto fariĝas pako kun la kapo de sia nomo kaj mallonga #etikedo anstataŭ ĝia etikedo [S#] (la etikedo dependas de la pozicio, do la sama teksto malsamus de voko al voko). La vosto de la prompto mapas ĉiun #etikedon al ĝia etikedo [S#], do la citaĵoj kaj iliaj kontroloj funkcias kiel antaŭe.
- Ĉiu motoro sen `/v1/packs/complete` (colibri, Ollama, nubaj servoj) estas detektata unufoje kaj la ordinara babilo estas uzata. Nubaj `--provider`-fonoj neniam ricevas pakojn.
- La respondo estas simpla tekstokompletigo, sen la babila ŝablono de la modelo: malgrandaj instru‑agorditaj modeloj povas sekvi la instrukciojn malpli bone ol en babilo. Kontrolu per `--verify`.
- Ankoraŭ ne mezurite sur realaj modeloj.

La breto povas esti tenata duone granda kaj kunpremata per startigo de corbul kun `--packs-kv f16` kaj `--packs-compress` (F16-rondigo sur ĉiu vico; la kunpremo estas senperda).

Se la fontoj ne ekkonvenas en la fenestron de la modelo, `--packs-shrink` (aŭ `COLI_PACKS_SHRINK=1`) lasas corbul ŝrumpigi ilin al la plej gravaj vicoj anstataŭ malsukcesi. Informo perdiĝas; vidu `docs/SHRINK-MAP.md` de Colibri Companion.

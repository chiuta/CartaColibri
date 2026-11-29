# Kuntekstaj pakoj

Per la propra motoro de Colibri Companion (`corbul serve --packs DIR`), CartaColibri povas reuzi la laboron faritan pri ĉiu fonto tra pluraj vokoj: resumi, poste ĉerpi, poste kompari super la samaj dokumentoj sen relegi ilin.

- Aktivigu ĝin per `--packs` (ajna komando, kiu akceptas `--url`) aŭ per `COLI_PACKS=1`.
- Ĉiu fonto de prompto fariĝas pako kun titolo el ĝia nomo kaj mallonga #etikedo anstataŭ ĝia [S#]-etikedo (la etikedo dependas de la pozicio, do la sama teksto diferencus de voko al voko). La vosto de la prompto kongruigas ĉiun #etikedon kun ĝia [S#]-etikedo, tiel ke la citaĵoj kaj iliaj kontroloj funkcias kiel antaŭe.
- Ĉiu motoro sen `/v1/packs/complete` (colibri, Ollama, nubaj servoj) estas detektata unufoje kaj oni uzas la ordinaran babilon. Nubaj `--provider`-fonaĵoj neniam ricevas pakojn.
- La respondo estas pura tekstoplenigo, sen la babila ŝablono de la modelo: malgrandaj instrukciaj modeloj eble sekvas la instrukciojn malpli bone ol en babilo. Kontrolu per `--verify`.
- Ankoraŭ ne mezurite per realaj modeloj.

La breton eblas teni duone tiel granda kaj densigita, startigante corbul per `--packs-kv f16` kaj `--packs-compress` (F16-rondigo sur ĉiu vico; la densigo estas senperda).

Se la fontoj ne enmetiĝas en la fenestron de la modelo, `--packs-shrink` (aŭ `COLI_PACKS_SHRINK=1`) permesas al corbul malgrandigi ilin ĝis la plej gravaj vicoj anstataŭ malsukcesi. Informoj perdiĝas; vidu `docs/SHRINK-MAP.md` de Colibri Companion.

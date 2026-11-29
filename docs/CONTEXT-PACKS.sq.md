# Paketat e kontekstit

Me motorin e vet të Colibri Companion (`corbul serve --packs DIR`), CartaColibri mund ta ripërdorë punën e bërë për secilin burim nga një thirrje te tjetra: përmblidh, pastaj nxirr, pastaj krahaso mbi të njëjtat dokumente pa i lexuar sërish.

- Aktivizoje me `--packs` (çdo komandë që merr `--url`) ose me `COLI_PACKS=1`.
- Çdo burim i një prompti bëhet një paketë me titull emrin e tij dhe një #tag të shkurtër në vend të etiketës [S#] (etiketa varet nga pozicioni, ndaj i njëjti tekst do të ndryshonte nga një thirrje te tjetra). Fundi i promptit lidh çdo #tag me etiketën e vet [S#], kështu që citimet dhe kontrollet e tyre punojnë si më parë.
- Çdo motor pa `/v1/packs/complete` (colibri, Ollama, shërbimet cloud) zbulohet një herë dhe përdoret biseda e zakonshme. Backend-et cloud të `--provider` nuk marrin kurrë paketa.
- Përgjigjja është një plotësim në tekst të thjeshtë, pa shabllonin e bisedës së modelit: modelet e vogla të stërvitura për udhëzime mund t’i ndjekin udhëzimet më keq se në bisedë. Kontrollo me `--verify`.
- Ende nuk është matur me modele reale.

Raftin mund ta mbash në gjysmën e madhësisë dhe të kompresuar duke nisur corbul me `--packs-kv f16` dhe `--packs-compress` (rrumbullakim F16 në çdo rresht; kompresimi është pa humbje).

Nëse burimet nuk hyjnë në dritaren e modelit, `--packs-shrink` (ose `COLI_PACKS_SHRINK=1`) e lejon corbul t’i zvogëlojë ato në rreshtat më të rëndësishëm në vend që të dështojë. Humbet informacion; shih `docs/SHRINK-MAP.md` të Colibri Companion.

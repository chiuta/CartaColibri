# Paketat e kontekstit

Me motorin e vet të Colibri Companion (`corbul serve --packs DIR`), CartaColibri mund ta ripërdorë punën e bërë për secilin burim nëpër thirrje: përmblidh, pastaj nxirr, pastaj krahaso mbi të njëjtat dokumente pa i lexuar përsëri.

- Aktivizojeni me `--packs` (çdo komandë që merr `--url`) ose `COLI_PACKS=1`.
- Çdo burim i një prompti bëhet një paketë me titull emrin e tij dhe një #tag të shkurtër në vend të etiketës së tij [S#] (etiketa varet nga pozicioni, kështu që i njëjti tekst do të ndryshonte nga thirrja në thirrje). Fundi i promptit lidh çdo #tag me etiketën e tij [S#], kështu që citimet dhe kontrollet e tyre funksionojnë si më parë.
- Çdo motor pa `/v1/packs/complete` (colibri, Ollama, shërbime cloud) zbulohet një herë dhe përdoret biseda e zakonshme. Backend-et cloud `--provider` nuk marrin kurrë paketa.
- Përgjigjja është një plotësim në tekst të thjeshtë, pa shabllonin e bisedës së modelit: modelet e vogla të përshtatura për udhëzime mund t'i ndjekin udhëzimet më keq se në bisedë. Kontrolloni me `--verify`.
- Ende nuk është matur në modele reale.

Rafti mund të mbahet në gjysmën e madhësisë dhe të kompresohet duke nisur corbul me `--packs-kv f16` dhe `--packs-compress` (rrumbullakim F16 në çdo rresht; kompresimi është pa humbje).

Nëse burimet nuk futen në dritaren e modelit, `--packs-shrink` (ose `COLI_PACKS_SHRINK=1`) e lejon corbul t'i zvogëlojë ato në rreshtat më të rëndësishëm në vend që të dështojë. Humbet informacion; shihni `docs/SHRINK-MAP.md` të Colibri Companion.

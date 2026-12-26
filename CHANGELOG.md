# Jurnal de modificări

Modificările importante din fiecare versiune. Versiunile mai vechi sunt descrise pe pagina [Releases](https://github.com/chiuta/CartaColibri/releases).

## [0.2.1] — 2026-12-26

### Adăugat
- `cartacolibri doctor --check-update`: spune, doar când ceri, dacă există o versiune mai nouă. Întreabă api.github.com (care îți vede adresa IP) lista versiunilor publicate; nu descarcă și nu instalează nimic. Fără acest indicator programul nu întreabă nimic. Versiunile de test sunt comparate corect (alpha.10 vine după alpha.9, iar 0.2.0 după toate versiunile 0.2.0-alpha).

### Modificat
- Textele despre confidențialitate (27 de limbi) și `SECURITY.md` pomenesc verificarea la cerere.

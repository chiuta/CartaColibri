# Plik historii czatu

Historia czatu to jeden zwykły plik JSON, dzięki czemu Colibri Companion, CartaColibri i dowolny skrypt mogą go ze sobą wymieniać. W aplikacji: pasek boczny, „History: export / import”.

```json
{
  "format": "colibri-chat-history",
  "version": 1,
  "app": "colibri-companion",
  "exported": 1790000000,
  "conversations": [
    {
      "id": "c1790000000-000000001",
      "title": "…",
      "created": 1790000000,
      "updated": 1790000500,
      "messages": [
        { "role": "user", "content": "…" },
        { "role": "assistant", "content": "…", "reasoning": "…", "sources": ["…"] }
      ]
    }
  ]
}
```

## Zasady dla zapisujących i odczytujących

- `format` musi mieć wartość `colibri-chat-history`, a `version` — `1`. Program odczytujący odrzuca wyższą wersję.
- Czas podaje się w sekundach od 1970 roku (UTC). `id` zawiera wyłącznie litery, cyfry, `-` i `_` (do 80 znaków); wszystko inne jest usuwane.
- `role` to `user`, `assistant` lub `system`. Opcjonalne pola wiadomości: `reasoning`, `display`, `sources` (lista tekstów), `stopped` (true), `images` (tylko adresy URL `data:image/…`, i to wyłącznie przy eksporcie „z obrazkami”).
- Nieznane pola są ignorowane, więc inne programy mogą dodawać własne.
- Import dodaje nowe identyfikatory, a znany identyfikator zastępuje tylko wtedy, gdy `updated` w pliku jest nowsze. Konwersacje bez wiadomości są pomijane.
- Limity przy odczycie: plik 128 MB, 20 000 konwersacji, 100 000 wiadomości w jednej konwersacji.

Upuszczenie pliku historii na okno importuje go.

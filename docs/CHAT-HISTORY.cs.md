# Soubor s historií chatu

Historie chatu je jeden prostý soubor JSON, aby si ji mohly vyměňovat Colibri Companion, CartaColibri i jakýkoli skript. V aplikaci: postranní panel, „Historie: export / import“.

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

## Pravidla pro zapisovatele a čtenáře

- `format` musí být `colibri-chat-history`; `version` je `1`. Čtenář odmítne vyšší verzi.
- Časy jsou v sekundách od roku 1970 (UTC). `id` používá jen písmena, číslice, `-` a `_` (nejvýše 80 znaků); cokoli jiného se zahodí.
- `role` je `user`, `assistant` nebo `system`. Volitelná pole zprávy: `reasoning`, `display`, `sources` (seznam textů), `stopped` (true), `images` (pouze URL `data:image/…` a jen při exportu „s obrázky“).
- Neznámá pole se ignorují, takže si do nich mohou ostatní programy přidávat vlastní údaje.
- Import přidá nová `id` a známé `id` nahradí, jen když je `updated` v souboru novější. Konverzace bez zpráv se přeskočí.
- Limity při čtení: soubor 128 MB, 20 000 konverzací, 100 000 zpráv v jedné konverzaci.

Přetažením souboru s historií do okna se naimportuje.

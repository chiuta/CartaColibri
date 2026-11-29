# Skedari i historisë së bisedave

Historia e bisedave është një skedar i vetëm JSON i thjeshtë, që Colibri Companion, CartaColibri dhe çdo skript ta shkëmbejnë me njëri-tjetrin. Në aplikacion: shiriti anësor, “History: export / import”.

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

## Rregullat për shkruesit dhe lexuesit

- `format` duhet të jetë `colibri-chat-history`; `version` është `1`. Lexuesi refuzon një version më të madh.
- Kohët janë sekonda që nga viti 1970 (UTC). `id` përdor vetëm shkronja, shifra, `-` dhe `_` (deri në 80); çdo gjë tjetër hiqet.
- `role` është `user`, `assistant` ose `system`. Fushat opsionale të mesazhit: `reasoning`, `display`, `sources` (listë tekstesh), `stopped` (true), `images` (vetëm URL-të `data:image/…`, dhe vetëm kur eksportohet “with pictures”).
- Fushat e panjohura shpërfillen, kështu që programet e tjera mund të shtojnë fushat e veta.
- Importimi shton id-të e reja dhe zëvendëson një id të njohur vetëm kur `updated` i skedarit është më i ri. Bisedat pa mesazhe anashkalohen.
- Kufijtë gjatë leximit: skedar 128 MB, 20,000 biseda, 100,000 mesazhe për bisedë.

Nëse e hedh një skedar historie mbi dritare, ai importohet.

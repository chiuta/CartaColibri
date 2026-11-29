# Fišiero e istorijako e vorbarimasqo

E istorija e vorbarimasqi si jek sade fišiero JSON, kaj te šaj te del-pe maškar Colibri Companion, CartaColibri thaj sako script. Ando aplikacija: o rigutno meniu, “Istorija: export / import”.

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

## Zakonija e ghelenge thaj e citinenge

- `format` si te avel `colibri-chat-history`; `version` si `1`. Jek citinitori či lel jek buteder bari versija.
- O vrjamurja si ande sekundi katar 1970 (UTC). `id` lel numa literi, cifre, `-` thaj `_` (dži ko 80); so si aver, thovela-pe avri.
- `role` si `user`, `assistant` vaj `system`. Opcionale cimpuri e mesajoske: `reasoning`, `display`, `sources` (lista e textongi), `stopped` (true), `images` (numa `data:image/…` URL-ja, thaj numa kana si eksportime “e kipenca”).
- O cimpuri save na džanel-pe si ignorime, vaj avera programi šaj te thon peske.
- O importo thol neve id-ura thaj paruvel jek id so džanel-pe numa kana o `updated` ando fišiero si buteder neve. E vorbarimata bi mesaji si užarde.
- Limiti kana citinel-pe: fišiero 128 MB, 20.000 vorbarimata, 100.000 mesaji ando jek vorbarimos.

Te čhives jek fišiero e istorijako pe fereastra, importil-pe.

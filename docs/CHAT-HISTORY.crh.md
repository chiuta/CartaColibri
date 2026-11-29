# Sohbet tarihi faylı

Sohbet tarihi — bir yalın JSON faylıdır; Colibri Companion, CartaColibri ve er bir skript onı biri-biri ile almaşa bilsin dep. İlovede: yan panel, “Tarih: ihraç / ithal”.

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

## Yazıcılar ve oqucılar içün qaideler

- `format` `colibri-chat-history` olmalı; `version` — `1`. Oqucı daa büyük versiyanı red eter.
- Vaqıtlar 1970-ten berli saniyelerle (UTC). `id` yalnız arifler, rakamlar, `-` ve `_` ile yazıla (80-ge qadar); qalğanı taşlana.
- `role` — `user`, `assistant` ya da `system`. Ihtiyariy mesaj saaları: `reasoning`, `display`, `sources` (metinler cedveli), `stopped` (true), `images` (yalnız `data:image/…` URL'leri, ve yalnız “resimlerle” ihraç etilgende).
- Belgisiz saalar közge alınmay, onıñ içün başqa programmalar öz saalarını ekley bilir.
- Ithal etüv yañı id'ler ekley, belli id'ni ise yalnız faylnıñ `updated` yañı olsa almaştıra. Mesajsız sohbetler atlana.
- Oquvda sıñırlar: fayl 128 MB, 20 000 sohbet, er sohbette 100 000 mesaj.

Tarih faylını pencereniñ üstüne taşlasañ, ol ithal etilir.

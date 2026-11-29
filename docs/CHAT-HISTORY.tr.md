# Sohbet geçmişi dosyası

Sohbet geçmişi tek bir düz JSON dosyasıdır; böylece Colibri Companion, CartaColibri ve herhangi bir betik bunu birbirleriyle paylaşabilir. Uygulamada: kenar çubuğu, “History: export / import”.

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

## Yazanlar ve okuyanlar için kurallar

- `format` değeri `colibri-chat-history` olmalıdır; `version` değeri `1`'dir. Okuyucu, daha büyük bir sürümü reddeder.
- Zamanlar 1970'ten beri geçen saniyedir (UTC). `id` yalnızca harf, rakam, `-` ve `_` içerir (en fazla 80); diğer her şey atılır.
- `role` değeri `user`, `assistant` veya `system`'dir. İsteğe bağlı ileti alanları: `reasoning`, `display`, `sources` (metin listesi), `stopped` (true), `images` (yalnızca `data:image/…` URL'leri ve yalnızca “resimlerle birlikte” dışa aktarıldığında).
- Bilinmeyen alanlar yok sayılır; bu yüzden başka programlar kendi alanlarını ekleyebilir.
- İçe aktarma yeni kimlikleri ekler; bilinen bir kimliği ise yalnızca dosyadaki `updated` daha yeniyse değiştirir. İleti içermeyen sohbetler atlanır.
- Okurken sınırlar: dosya 128 MB, 20.000 sohbet, sohbet başına 100.000 ileti.

Bir geçmiş dosyasını pencerenin üzerine bırakırsan içe aktarılır.

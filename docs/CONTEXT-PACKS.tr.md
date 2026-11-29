# Bağlam paketleri

Colibri Companion'ın kendi motoruyla (`corbul serve --packs DIR`) CartaColibri, her kaynak üzerinde yapılan işi çağrılar arasında yeniden kullanabilir: aynı belgeler üzerinde önce özetle, sonra çıkar, sonra karşılaştır; belgeleri yeniden okumaya gerek yok.

- `--packs` ile (`--url` alan herhangi bir komutta) veya `COLI_PACKS=1` ile aç.
- Bir istemin her kaynağı, [S#] etiketi yerine adını ve kısa bir #etiketi başlık olarak taşıyan bir pakete dönüşür (etiket konuma bağlıdır; bu yüzden aynı metin çağrıdan çağrıya farklı olurdu). İstemin kuyruk kısmı her #etiketi kendi [S#] etiketine eşler; böylece atıflar ve denetimleri eskisi gibi çalışır.
- `/v1/packs/complete` uç noktası olmayan her motor (colibri, Ollama, bulut hizmetleri) bir kez algılanır ve olağan sohbet kullanılır. Bulut `--provider` arka uçları hiçbir zaman paket almaz.
- Yanıt, modelin sohbet şablonu olmadan düz metin tamamlamasıdır: küçük, talimatla eğitilmiş modeller yönergeleri sohbettekinden daha az iyi izleyebilir. `--verify` ile kontrol et.
- Henüz gerçek modellerde ölçülmedi.

Raf, corbul'u `--packs-kv f16` ve `--packs-compress` ile başlatarak yarı boyutta tutulabilir ve sıkıştırılabilir (her satırda F16 yuvarlaması; sıkıştırma kayıpsızdır).

Kaynaklar modelin penceresine sığmazsa `--packs-shrink` (veya `COLI_PACKS_SHRINK=1`), corbul'un hata vermek yerine onları en önemli satırlara küçültmesini sağlar. Bilgi kaybolur; bkz. Colibri Companion'ın `docs/SHRINK-MAP.md` dosyası.

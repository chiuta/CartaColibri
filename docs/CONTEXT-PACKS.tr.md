# Bağlam paketleri

Colibri Companion'ın kendi motoruyla (`corbul serve --packs DIR`), CartaColibri her kaynak üzerinde yapılan işi çağrılar arasında yeniden kullanabilir: aynı belgeler üzerinde önce özetle, sonra çıkar, sonra karşılaştır; bunları yeniden okumaya gerek kalmaz.

- `--packs` ile (`--url` alan her komutta) veya `COLI_PACKS=1` ile açın.
- Bir isteminin her kaynağı, [S#] etiketi yerine adı ve kısa bir #etiket başlığı taşıyan bir pakete dönüşür ([S#] etiketi konuma bağlıdır; bu yüzden aynı metin çağrıdan çağrıya farklı olurdu). İstemin kuyruğu her #etiketi kendi [S#] etiketiyle eşler; böylece alıntılar ve denetimleri eskisi gibi çalışır.
- `/v1/packs/complete` desteği olmayan her motor (colibri, Ollama, bulut hizmetleri) bir kez algılanır ve olağan sohbet kullanılır. Bulut `--provider` arka uçları asla paket almaz.
- Yanıt, modelin sohbet şablonu olmadan düz metin tamamlamasıdır: küçük, talimatla ayarlanmış modeller talimatları sohbetteki kadar iyi izlemeyebilir. `--verify` ile denetleyin.
- Henüz gerçek modeller üzerinde ölçülmedi.

Raf, corbul'u `--packs-kv f16` ve `--packs-compress` ile başlatarak yarı boyutta tutulabilir ve sıkıştırılabilir (her satırda F16 yuvarlaması; sıkıştırma kayıpsızdır).

Kaynaklar modelin penceresine sığmazsa, `--packs-shrink` (veya `COLI_PACKS_SHRINK=1`), corbul'un başarısız olmak yerine bunları en önemli satırlara küçültmesine izin verir. Bilgi kaybolur; bkz. Colibri Companion'ın `docs/SHRINK-MAP.md` dosyası.

# Context pack'ler

Colibri Companion'nıñ öz motorı (`corbul serve --packs DIR`) ile CartaColibri er çağıruvda er çeşme üzerinde yapılğan işni tekrar qullana bilir: aynı hüjjetlerni tekrar oqumadan evel hulâsala, soñra çıqar, soñra ölçeştir.

- Onı `--packs` ile (`--url` qabul etken er hangi komanda) yaki `COLI_PACKS=1` ile aç.
- Soruvnıñ er çeşmesi [S#] etiketi yerine adı ve qısqa #tag ile başlanğan pack'ke aylana (etiket yerleşimge bağlı, bunıñ içün aynı metin çağıruvdan çağıruvğa farqlı olır edi). Soruvnıñ soñu er #tag'ni öz [S#] etiketine bağlay, bunıñ içün sitatalar ve olarnıñ tekşerüvleri evelki kibi çalışa.
- `/v1/packs/complete` olmağan er motor (colibri, Ollama, bulut hızmetleri) bir kere tapıla ve adetiy söhbet qullanıla. Bulut `--provider` backend'leri asla pack almaz.
- Cevap modelniñ söhbet şablonı olmadan oddiy metin tamamlanuvıdır: kiçik talimatqa köre ayarlanğan modeller talimatlarğa söhbettekinden daha zayıf ketebilir. `--verify` ile tekşer.
- Aqiqiy modellerde ögelenmegen.

Raf yarım ölçüde saqlanıp ve sıqıştırıla bilir: corbul'nı `--packs-kv f16` ve `--packs-compress` ile başlat (er satırda F16 yuvarlama; sıqıştıruv kayıpsızdır).

Eger çeşmeler modelniñ penceresine sığmasa, `--packs-shrink` (yaki `COLI_PACKS_SHRINK=1`) corbul'nıñ muvaffaqiyetsizlik yerine olarnı eñ ehemiyetli satırlarğa qadar kiçiltüvine izin bere. Malümat yoqola; Colibri Companion'nıñ `docs/SHRINK-MAP.md` dosyesine bak.

# Bağlam paketleri

Colibri Companion'nıñ öz motorı ile (`corbul serve --packs DIR`) CartaColibri er menba üzerinde yapılğan işni çağırıvlar arasında qaytadan qullana bile: qısqartmaq, soñra çıqarmaq, soñra qıyaslamaq — hepsi aynı vesiqalar üzerinde, olarnı qaytadan oqumadan.

- Qoşmaq içün `--packs` (`--url` qabul etken er bir komanda) yaki `COLI_PACKS=1` qullan.
- Promptnıñ er menbası [S#] etiketi yerine öz ismi ve qısqa #tag ile başlanğan paket ola (etiket mevqığa bağlı, onıñ içün aynı metin çağırıvdan çağırıvğa başqa ola edi). Promptnıñ quyruğı er #tag'nı [S#] etiketine bağlay, şuña köre sıtatalar ve olarnıñ teşkerüvi evelki kibi çalışa.
- `/v1/packs/complete` olmağan er bir motor (colibri, Ollama, bulut hizmetleri) bir kere añlanıla ve adiy sohbet qullanıla. Bulut `--provider` arqa tarafları paketlerni asla almay.
- Cevap — modelniñ sohbet şablonısız aşıq metin tamamlavıdır: kiçik talimatlarğa oqutılğan modeller talimatlarğa sohbettekinden az riayet etmesi mümkün. `--verify` ile teşker.
- Real modellerde daa ölçülmedi.

Raf yarım büyüklikte tutula ve sıqıştırıla bile, corbul'nı `--packs-kv f16` ve `--packs-compress` ile başlatsañ (er satırda F16 yuvarlaqlav; sıqıştırma ziyansız).

Eger menbalar modelniñ penceresine sıymasa, `--packs-shrink` (yaki `COLI_PACKS_SHRINK=1`) corbul'nı hata bermek yerine olarnı eñ añlamlı satırlarğa qadar kiçiltmege qoya. Malümat yoqola; Colibri Companion'nıñ `docs/SHRINK-MAP.md` faylına baq.

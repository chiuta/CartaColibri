# Pachete le kontekstoske

Le korkoro motoroha le Colibri Companion (`corbul serve --packs DIR`), CartaColibri šaj te isteminel palpale e buti kerdi pe sako izvor maškar e vičinipa: rezumil, pala kava ankalel, pala kava kerel kompariso pe e ista dokumentura bi te citinel len palpale.

- Ušťar les le `--packs` (sa komanda so lel `--url`) vaj `COLI_PACKS=1`.
- Sako izvor le promptosko kerel pes jekh pack le anglutno nav thaj jekh ṭhikno #tag ando than le [S#] etiketako (e etiketa dependil katar e pozicija, aj o ista text ka avel aver katar jekh vičinipe ko aver). O agor le promptosko mapil sako #tag ko [S#] etiketa, aj e citacije thaj lengi kontrola kamen sar angleder.
- Sa motoro bi `/v1/packs/complete` (colibri, Ollama, cloud servisurja) arakhel pes jekh drom thaj isteminel pes o normalo chat. E cloud `--provider` backends ni kana na primin pachete.
- O dovipe si jekh plain-text completion, bi chat template le modeloskero: ṭhikne instruction-tuned modelurja šaj te džan majnasul pala e instrukcije sar ando chat. Kontrolin le `--verify`.
- Na si ankhi mezurime pe čačipnaske modelurja.

O shelf šaj te ikerel pes ko jekh jekhto baripe thaj te compresil pes te startines o corbul le `--packs-kv f16` thaj `--packs-compress` (F16 rounding pe sako rig; i compresija si bi xasaripe).

Te o izvorja na džan ando prozor le modeloskero, `--packs-shrink` (vaj `COLI_PACKS_SHRINK=1`) mukhel le corbul te ciknjarel len dži ko e rigurja so si majbut vaznja, ando than te na ačhel. Xasol informacija; dikh o `docs/SHRINK-MAP.md` le Colibri Companion-oskoro.

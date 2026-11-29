# Pachete e kontekstosqe

Le motorosa e Colibri Companion korkoro (`corbul serve --packs DIR`), CartaColibri šaj te lel pale e butji so kerdža pe sako sursa maškar o akharimata: te kerel rezumat, pala kodola te ankalavel, pala kodola te pašavel, pe kodola dokumentura, bi te citinel len pale.

- Phandav les le `--packs` (sako komanda so lel `--url`) vaj le `COLI_PACKS=1`.
- Sako sursa e jek prompto bešel jek pachet so si les sar sero peskero nav thaj jek cikno #tag, ando than e etiketako [S#] (e etiketa tordjol pe than, vašoda o isto text avela aver katar akharipe ko akharipe). O agor e promptosko dičhol sako #tag le etiketasa [S#], aoleske e citacije thaj lengi kontrola kerela-pe sar angleder.
- Sako motori bi `/v1/packs/complete` (colibri, Ollama, cloud servisi) delą-pe duma jek drom thaj pale kerela-pe e sadi vorba (chat). O cloud `--provider` backendura ni jekh drom na lena pachete.
- O pharipe si jek sade kompletacija e textosqi, bi le chat template e modelosko: cikne modelja sikade le instrukciensa šaj te ker pharo so mangel-pe, buteder sar ando chat. Dikh le `--verify`.
- Ni jek drom na si merime pe čačutne modelja.

O raftos šaj te del-pe sar po-cikno dujto ko mero thaj kompresime te startil le corbul le `--packs-kv f16` thaj `--packs-compress` (F16 rotunžimos pe sako rjando; i kompresija si bi našalipe).

Te o sursa na ačhon ande fereastra e modelosqi, o `--packs-shrink` (vaj `COLI_PACKS_SHRINK=1`) mukhel le corbul te ciknjarel len dži ko rjandurja save si buteder importantne, na te našavel. Nakhel-pe informacija; dikh o `docs/SHRINK-MAP.md` e Colibri Companion.

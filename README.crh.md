<p align="center"><img src="assets/cartacolibri-logo.png" width="320" alt="CartaColibri — yerli suni zekâ kütüphanesi"></p>

<p align="center"><b>Belgeleriñiz, arama ve añlatma ile — 100 % yerli.</b></p>

<p align="center">[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · <b>Qırımtatarca</b> · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)</p>

CartaColibri — Colibrì motoru üzerinde qurulğan yerli suni zekâ kütüphanesidir. O, siz saylağan papkalarnı indeksley, olarda bir lâhzada qıdırmağa imkân bere, soñra yerli til modelinden fayllarıñızdan ibaret toparlarnıñ hulâsasını çıqarmasını, olardan malümat almasını yaki olarnı birleştirmesini ister — daima qaynaq faylnı kösterip. Kompyuterinizden hiç bir şey çıqmay, aslî nushaları ise asla deñiştirilmey.

## İlk 5 daqiqañız

Tecrübe kerek degil. Üç adım — ve öz fayllarıñıznı qıdırıp hulâsa etesiñiz.

1. **Başlatıñız.** Taşınabilir zip-arhivni açıñız ve başlatqıçnı çalıştırıñız yaki terminalda `cartacolibri start` yazıñız. Brauzeriñiz yerli sahifeni, `http://127.0.0.1:8765/`, kösterecek.
2. **Papka qoşuñız.** Sahifede **Library** bölümini açıñız, `~/Documents` kibi papka yolunı yazıñız ve **Add folder** düymesine basıñız. Büyük papkanıñ ilk indekslenmesi birkaç daqiqa alabilir. Fayllarıñız yalıñız oqula, asla deñiştirilmey.
3. **Qıdırıñız, soñra soraşıñız.** **RAG-fetch** bölümini açıñız, bir söz qıdırıñız, birkaç fayl işaretleñiz ve toparnı yaratıñız. Soñra **RAG-CARTA** bölümini açıñız, **Summarize** saylañız ve **Run** düymesine basıñız. Suni zekâ modeli daa quruldı degil mi? **Offline mode (no model)** işaretleñiz ve yine de deneñiz.

Terminalnı artıq körersiñiz? Aynı üç adım:

```bash
cartacolibri start                 # step 1 - leave this window open (use a second one for the rest)
cartacolibri add ~/Documents       # step 2
cartacolibri group set Demo ~/Documents
cartacolibri summarize "main points" --group Demo --mock   # step 3 - --mock = no AI model needed
```

## Ne yapa

- **Library** — er bir yerli belge, onıñ yeri ile; papkalarnı qoşmaq yaki çıqarmaq, fayllarnı yüklemek, baqmaq, istege köre OCR metnini saqlamaq.
- **RAG-fetch** — DocFetcher üslübinde artımlı tam metin indeksi (sözler, “cümleler”, ilk-qısım*, AND/OR/NOT, tür, ölçü, yer boyunca süzgeçler) ve fayllarnıñ tekrar qullanılğan **toparları**.
- **RAG-CARTA** — topar üzerinde üç yerli vazife: **summarize** (hulâsa), **extract** (malümat çıqarmaq: cedvel yaki JSON, tahminler yerine “NOT FOUND”), **synthesize** (birleştirmek: mevzular, ortaq noqtalar, qarşılıqlar). Er bir cevap [S1], [S2]… eşaret ete ve qaynaqlarını tizip kösterir.
- **Mahremiylik esas** — bulut yoq, telemetriya yoq; aslî nushaları yalıñız oqula. 27 til: EN, RO, FR, IT, ES, PT, DE, HU, UK, TR, CRH, RU, SR, SK, BG, HR, EL, YI, CS, PL, HY, RUE, SQ, MK, RMY, EO, LA.
- **web-grab** — Rust'ta (clean-room) yazılğan, sekmeli, kütüphaneñizni bilgen kiçik brauzer: sahife evelden saqlanğanda (ve deñişkende) nişan, baqqan sırada alâqalı belgeler, bir basuv ile saqlamaq, yerli Colibrì'ge sahife aqqında — yaki açıq olğan er bir sekme boyunca, qaynaqlar ile — sualler. Başqa brauzerler içün bir komanda ve bir bookmarklet bar. Ayrıca: sahife ile birlikte saqlanğan 🖍 vurğulamalar, deñişkenlerniñ farqı ile 👁 közetilgen sahifeler (`cartacolibri webwatch`), er saqlamanıñ HTML köçürmesi, istege köre açılğan qıdırılabilir tarih (`cartacolibri history on`), sekmeler boyunca 🗂📝📊 hulâsa yaki malümat çıqarmaq ve bütün kütüphaneñizden soramaq içün adres satırında `?sual`.

## Küçlü imkânlar

- **Find** — indekslev vaqtında canlı ilerleme çubuğı; yañlışlıqlar içün “maqsadıñız… edi?”, bir şey tapılmağanda tavsiye çiplerı ile; kopiyalarnıñ tizimi ve er atlanğan fayl içün añlaşılır sebep. Süzgeçlerni toğrudan-toğru qutuğa yazıñız (`ext:pdf`, `path:`, `size:>1mb`, `after:`/`before:` tarihleri, `re:` muntazam ifadeler), alâqalı sözlerni qoşmaq içün **Smart search** işaretleñiz ve er fayl türi içün qaç tapılğanını körüñiz.
- **Organize** — er belgede etiketler, yıldız ve şahsiy not; olar yañıdan indekslevden qurtula. Alâqalı belgelerni, yaqınlarda ve eñ çoq açqanıñıznı körüñiz ve qıdırmalarnı aqıllı kolleksiyalar olaraq saqlañız.
- **14 vazife** — compare, timeline, glossary, outline, actions, FAQ, flashcards, quiz, translate, explain, contradictions, ve de summarize, extract ve synthesize. Qaynaqlar tarafından desteklenmegen cümlelerni belgilemek içün **verify citations** işaretleñiz ve cevap tilini saylañız.
- **Chat** — bütün kütüphaneñiz yaki bir topar boyunca devam suallerini beriñiz. Cevaplar qaynaqlarına eşaret ete yaki tahmin etmek yerine açıq “belgeleriñizde tapılmadı” dey. Er cevap bir **Grounding** balını kösterir ve qaynaqlar tarafından desteklenmegen cümleler yaki sanlarnı belgiley. Hafızasız olmaq içün “Each question on its own” işaretleñiz yaki belgelerni bir zaman aralığı ile sıñırlañız.
- **Share and safeguard** — toparnı, etiketni yaki qıdırmanı Markdown, CSV, JSON yaki zip olaraq qaynaqlar ile ihraç etiñiz; diagrammalı ve zaman çizgili Stats körünişi; kontrol toplamlı bir fayllı Backup; indeks içün Check/Repair.
- **Bring things in** — brauzer işaretlerini, Obsidian papkasını, Zotero/BibTeX, Pocket/Raindrop CSV yaki Evernote ihraçlarını içeri alıñız ve RSS/Atom lentalarına yazılıñız (OPML kirüv ve çıqış): olar qıdırılabilir notlarğa çevrile. E-poçta, taqvim, subtitrlar ve defterler de indekslene.
- **Insight** — “Conflicts” (aynı cümle, amma başqa san yaki tarih), “Topic map” (köpükler), bir tarihten berli “What's new”, “Compare 2” belge, “Names & numbers” (e-poçtalar, bağlantılar, miqdarlar, tarihler, telefonlar), bir ad üzerinde “Dossier” ve kütüphaneñiz boyunca “Fact-check my text”.
- **Automate and connect** — `digest` saqlanğan qıdırmanı yañıdan çalıştıra ve yalıñız yañılıqlarnı bildire (tekrarlamaq, fayğa ilâve etmek, hulâsa yapmaq yaki e-poçta faylını saqlamaq); `mcp` başqa suni zekâ uyğulamalarına kütüphaneñizde qıdırmağa, oqumağa, soramağa, fact tekşermege ve dossier aramağa imkân bere, yalıñız oqumaq içün.
- **Copies and dates** — “Duplicates” (kopiya yaki yaqın kopiya olğan belgeler, ne qadar oşağanını kösterip) ve “Chronology” (er tarihli cümle zaman tertibinde).

## 0.2.0-alpha.13'te yañılıq

- **El yazısı: eğri, tersine ve çizgili sahifeler yahşı oqula** — Eğri çekilgen sahife evel toğrulana, defterniñ çizgileri çıqarıla, stol ve boş qenarlar kesile, boylece yazı resimni toldura. Birinci şerit til kibi oqulmasa, sahife çeyrek, yarım ve üç çeyrek burulıp deneyle ve eñ yahşı vaziyet saqlana: yan tarafından çekilgen foto yaki tersine bergen skan bundan soñ manasız çıqmay. Yüksek sahifeler metin satırları arasından kesile, hiç bir satırnıñ ortasından degil, ve er şeritniñ oquvları ayrı qıyaslana, boylece uzun sahife satır-satır tekşerile. `handwriting-words.txt`'teki adlar, oquv olarnı diakritiksiz yaki bir arif yañlış yazğanda, sizniñ yazuvıñızğa qaytarıla, romen ș ve ț daima vergül ile çıqa (asla cedilla ile degil), modelniñ laflaması, nihayetsiz tekrarlar ve körünmegen işaretler çıqarıla ve yardım metni endi tilniñ yazısını ve eski imlâsını bile (Almanca içün Kurrent, eski Romence). Eñ dikqatlı oquv içün `COLI_HANDWRITING_QUALITY=max` qoyuñız: üçüncü, yüksek kontrastlı oquv, üçüsiniñ er biri başqa türlü soralıp (arif-arif, evel sanlar ve tarihler) ve bir ses berüv.

## 0.2.0-alpha.3'ten alpha.12'ge qadar yañılıqlar

- **Süzgeçler toğrudan-toğru qıdırma qutusında** — Sözleriñizniñ yanına `ext:pdf`, `path:contracts`, `size:>1mb`, `after:2025-01`, `before:2025-06-30` yaki `re:INV-\d+` (muntazam ifade) yazıñız ve neticeler daralır. Olar web sahifede, komanda satırında ve API vasıtasından çalışa.
- **Smart search** — “Smart search” işaretleñiz ve yerli suni zekâñız birkaç sinonim ve alâqalı söz qoşa (añlaşılır OR olaraq, boylece aniq oşamalar evelki ernekte qala). İlâve sözler qutu astında kösterile. Motor çalışmağanda, siz adiy qıdırmanı alasıñız.
- **Bir sualli chat** — “Each question on its own” işaretleñiz ve chat evelki suallerni unuta: er cevap yalıñız belgeleriñizden, qaynaqları ile, kele.
- **Başqa suni zekâ uyğulamaları içün MCP serveri** — `cartacolibri mcp` başqa suni zekâ uyğulamalarına kütüphaneñizde qıdırmağa, belgeni oqumağa ve onıñ aqqında Model Context Protocol vasıtasından sual bermege imkân bere. O yalıñız oqumaq içün, kompyuterinizde çalışa ve yalıñız qıdırma qaytarğan belgelerge yete.
- **Yañılıqlarnıñ özeti (digest)** — `cartacolibri digest NAME` saqlanğan qıdırmanı yañıdan çalıştıra ve yalıñız soñki sefer'den berli peyda olğan belgelerni bildire. Saat başı tekrarlamaq içün `--every 60`, fayğa ilâve etmek içün `--out report.md` ve yerli suni zekâñızdan qısqa hulâsa almaq içün `--summarize` qoşuñız.
- **Cevapqa ne qadar inanmaq kerekligini biliñiz** — Er chat cevabı endi “Grounding” balını kösterir: er cümleniñ ne qadarı keltirilgen qaynaqlarda aqiqaten tapıla, eki kere tekşermek kerek olğan cümleler ve hiç bir qaynaqta olmağan sanlar ile.
- **Eki belgeni qıyaslañız ve er adnı ve sanını körüñiz** — Eki belgeni işaretleñiz ve eki nüshanıñ cümle-cümle ne ile farq etkenini körmek içün “Compare 2” düymesine basıñız. “Names & numbers” kütüphaneñiz boyunca er e-poçtanı, bağlantını, pul miqdarını, tarihni ve telefon numarasını ve olar nerede körüngenini tizip kösterir. Komanda satırında: `compare` ve `entities`.
- **Qarşılıqlarnı tapıñız, mevzular haritasını körüñiz, deñişikliklerni közetiñiz** — “Conflicts” başqa belgelerde san yaki tarihten (500 qarşı 550) maada oşağan cümleleri tizip kösterir. “Topic map” belgeleriñizni ne aqqında olğanına köre toparlay. “What's new” bir tarihten berli deñişkenlerni tizip kösterir. Komanda satırında: `conflicts`, `topics`, `changes --since`.
- **Öz metniñizni kütüphaneñizge qarşı tekşeriñiz** — Taslağıñıznı “Fact-check my text” içine qoyuñız ve er cümle desteklengen, qısmen desteklengen, sanlar farq ete yaki tapılmağan olaraq belgilene, belgeleriñizden eñ yahşı delil ile. “Dossier” kütüphaneñizniñ bir ad yaki terim aqqında aytqanınıñ ailesini, tarihleri ve miqdarları ile toplay. Başqa suni zekâ uyğulamaları ekisini de MCP serveri vasıtasından ala.
- **Bir zaman aralığı aqqında soruñız ve e-poçta faylı olaraq özetler alıñız** — Chat'ta “Documents from … to …” saylañız ve cevap yalıñız şu devirde deñiştirilgen belgelerden kele (CLI: `chat --since --until`). Mevzular haritası endi basılabilecek köpüklerniñ resimidir. `digest --mail-to you@example.org` ayrıca er raportnı çıqış papkasında e-poçta faylı olaraq saqlay; kompyuteriñizniñ öz poçta programmasına bermek içün `--sendmail` qoşuñız. Başqa hiç bir şey kompyuterinizden çıqmay.
- **Bilgen chat hızmetlerini bağlañız ve olarnı qıyaslañız** — `cartacolibri providers` Ollama, LM Studio, Mistral, OpenAI, Gemini, Cohere, NVIDIA, Claude ve Meta'nı tizip kösterir; `--provider NAME:MODEL` birini chat ve vazifelerde qullana, `versus` ise bir qaçını aynı parçalar üzerinde aynı suallı soray. Bulut hızmetleri `--allow-cloud` ve açar talap ete, çünki parçalarıñız olarğa yollana.
- **Chat tarihi ve web-grab brauzerine bir düyme** — Chat astında endi keçken söhbetleriñizniñ tizimi bar: olarnı qıdırıñız, birini oqumaq ve toqtağan yeriñizden devam etmek içün açıñız, birini yaki er birini silińiz. Olar yalıñız brauzeriñizde saqlana. “Bring things in” içinde yañı bir düyme web-grab brauzerini aynı kütüphane ile açar. Bütün tarihni bir fayl olaraq saqlap, onı qaytarıp içeri alabilirsiñiz; bu Colibri Companion qullanğan aynı açıq formattır ([docs/CHAT-HISTORY.md](../CHAT-HISTORY.md)).
- **LegatorOCR ile OCR, “Delete selected”, oqulışlı atlama sebepleri** — Skanlar ve fotolar endi LegatorOCR vasıtasından oqula bile, Colibri Companion qullanğan aynı programma (tesseract daa da çalışa). Yañı “Delete selected” düymesi, `cartacolibri forget` ve atlanğan fayllar yanındaki ✕ olarnı kütüphaneden ebediy çıqara, fayllarğa tokunmadan. Faylnıñ niçün atlanğanınıñ sebepleri endi öz tilinizde kösterile, 80 MB ölçü sıñırı ise CARTACOLIBRI_MAX_FILE_MB ile yükseltilebile.
- **Kopiyalarnı tapıñız ve kütüphaneñizni zaman çizgisi olaraq oquñız** — “Duplicates” biri-birinden kopiya yaki yaqın kopiya olğan belgelerni, ne qadar oşağanını kösterip, tizip kösterir. “Chronology” kütüphaneñizniñ er tarihli cümlesini zaman tertibinde, çıqqan belgesi ile bile, tizer. Komanda satırında: `dupes`, `chronology`.
- **Mana boyunca qıdırma, qıdırmañıznı ölçmek, daa çoq formatlar** — `embed` yerli motorıñıznıñ embedding modeli ile mana boyunca qıdırmanı azırlay; `search --mode hybrid` soñra sualiñizden başqa sözler qullanğan metinlerni tapa, `eval` ise er rejimniñ kütkenñizni ne qadar yahşı tapqanını ölçe. Yañı formatlar: tar ve tar.gz, OpenDocument cedvelleri ve slaydları, makro destekli Office fayları ve antiword, catdoc yaki LibreOffice vasıtasından eski doc, xls ve ppt. Bütün kütüphane içün vasıtalar (adlar ve sanlar, kopiyalar, qarşılıqlar, mevzular) 20 000 belgede daqiqalardan bir saniyeden azğa tüşti ve süzgeçler endi bütün kütüphaneni köre.
- **Doğrusını aytqan düymeler ve 10 daqiqalıq kesinti yoq** — “Open the web-grab browser” endi brauzerniñ aqiqaten açılğanını tekşere ve açılmağanda onıñ bergen sebebini kösterir. OCR parametrleri yanında yañı “Open LegatorOCR” düymesi LegatorOCR penceresini açar. Uzun vazife yaki chat (büyük toparda büyük model çoq daqiqa çalışabilir) endi sahife tarafından 10 daqiqadan soñ “The operation was aborted” ile toqtatılmay: yalıñız motorıñ öz sıñırı sayıla ve bir sayğıç ne qadardır çalışqanını kösterir.
- **LegatorOCR yolunı tapa ve keñ skanlarnı bütünley oqur** — CartaColibri endi LegatorOCR'nı öz yanında, `App` papkasında ve açılğan yüklemeniñ papkalarında qıdıra ve siz qoşqan nüshanı yañıdan başlatmadan añlay. Keñ JPG skanlar endi ekige kesilmey, boylece satırlar yoq olmay, ve skanlanğan PDF'ler poppler quruluy olsa da OCR ile oqula. “Open LegatorOCR” ayrıca kütüphaneñizge ait `from-legatorocr` papkasını yaratır: oña PDF yaki metin saqlañız ve o soñraki indekslevde kütüphaneğe qoşula.
- **LegatorOCR'dan toğrudan kütüphaneñizge saqlañız** — LegatorOCR CartaColibri'den açılğanda, onıñ File menüsi endi “Save PDF to the CartaColibri library” teklif ete. PDF fayl diyaloğısız kütüphaneñizniñ `from-legatorocr` papkasına tüşe (bar olğan ad -2, -3, … alır, hiç bir şey deñiştirilmesin dep) ve qalğanı ile indekslene. Bu yañı menü maddesi olğan LegatorOCR qurmasını talap ete; eskileri daa da çalışa, yalıñız bu papkağa elden saqlaysıñız.
- **Kütüphaneni ve neticelerni er sütun boyunca tertipleñiz** — Tertiplemek içün kütüphane tizimindeki yaki qıdırma neticelerindeki sütun başlığına basıñız: ad A'dan Z'ge, tür, ölçü (eñ büyügi evel) yaki yer. İkinci basuv tertipni tersine çevire, üçüncüsi asıl tertipni qaytara (neticeler içün: alâqalılıq boyunca). Başlıqtaki oq yönelişni kösterir, başlıqlar klaviatura ile çalışa (Tab, soñra Enter yaki Boşluq) ve ekran oquyıcıları tertipni ilân ete.
- **LegatorOCR saqlağanı kütüphaneğe özü qoşula ve belgelerni yañıdan adlandırabilirsiñiz** — LegatorOCR kütüphaneniñ `from-legatorocr` papkasına saqlağan fayllar endi avtomatik alına: fayl tamam olğandan birkaç saniye soñra o indekslene ve tizimde körüne, ve bir haber qaçı kelgenini ayta. “Update index”ke basmaq kerek degil. Delete selected yanındaki yañı Rename düymesi faylnıñ özünü öz papkasında yañıdan adlandıra (kenişleme saqlana, band ad red etile) ve kütüphane yazısı ve onı tizgen er topar ardından kele, boylece hiç bir şey yañıdan indekslenmey.
- **El yazısı mektuplarnı oquñız ve yalıñız vaqialarnı saqlañız** — “Read handwriting” (yan panelde, yaki `--handwriting`, yaki `CARTACOLIBRI_HANDWRITING=1`) açıñız ve el yazısı mektuplarnıñ fotoları yaki skanları öz suni zekâ motorıñızğa yollana, o resimge baqa ve metinni yaza; bu metin indekslene ve er belge kibi qıdırıla bile. Model resimlerni körmese, adiy OCR qullanıla. Yañı vazife, Letters: events only (`cartacolibri task letters`), soñra yalıñız olğan şeyni — kim, ne, ne vaqıt, nerede — saqlağan hulâsa yaza ve selâmlarnı, duyğularnı ve fikirlerni taşlay; modelniñ oqup olmağan sözü [illegible] olaraq qala ve asla tahmin etilmey. Model motorıñız tizgen birinci olur, yaki `COLI_VISION_MODEL`. Eñ yahşı oqumaq içün resim evel toğrulana ve kölgeleri tenglene, yüksek sahifeler üst-üste tüşken şeritlerge kesile, er sahife ekişer kere oqula (yahşılanğan ve adiy) ve eki oquv söz-söz qıyaslana; şübeli sözler [?söz] olaraq belgilene ve adlar, sanlar ve tarihler asla tahmin etilmey. Motorıñız tizgen eñ yahşı körüv modeli özü saylana, `handwriting-words.txt` içindeki adlar ve yerler tizimi (er satırda bir, CartaColibri veri papkasında) modelge olarnı yazmağa yardım ete, `COLI_HANDWRITING_LANG` oña tilni ayta ve er oquv saqlana, boylece sahife asla eki kere oqulmay. TIFF ve BMP resimler de çalışa, `COLI_HANDWRITING_QUALITY=fast` ise dikqatlılıqnı çabıqlıqqa deñiştire. Resimler yalıñız bu kompyuterdeki yaki yerli şebekeñizdeki motorğa yollana (başqa yerge `COLI_ALLOW_CLOUD=1` kerek), boş sahife asla modelge yollanmay ve yarısında qusurlı olğan sahife toqtağan yerinden devam ete.

## 0.2.0-alpha.2'de yañılıq

- **Motor adresi sadece çalışa** — `http://127.0.0.1:8000` ve `http://127.0.0.1:8000/v1` ekisi de yarey. CartaColibri model tizimini `/v1/models`'ten oqula, yüklengen modelni özü saylay ve endi `/health` sahifesine muhtac degil. Bu “AI engine not running (404)” haberini tüzete.
- **O suni zekâñıznı özü tapa** — CartaColibri bu kompyuterde çalışqan motornı qıdıra: Colibri Companion'nıñ öz ayarları, bir keşif faylı, soñra adiy yerli portlar (8000, 8080, 11434, 1234, 8001, 5000). Yalıñız loopback adresleri tekşerile. Tapılğanını körmek içün ⚙'nı açıñız yaki “Start Colibri Companion”'ğa basıñız.
- **Canlı vaziyet ve çabıqlıq** — Başlıq çalışqan modelni ve onıñ avtomatik tapılğanını yaki yoqunı kösterir, er birkaç saniyede yañartıla. Er cevap astında qullanılğan tokenlerni ve çabıqlıqnı körersiñiz; 3 token/s'den aşağıda daa kiçik model saylamaq içün tavsiye çıqa. Suallar motorğa birer-birer yollana.
- **İçeri alma diyaloğından web sahifeler** — “Bring things in” içinde haber lentaları web-grab'qa yer berdi: adresni yapıştırıñız ve sahifeni bir kendi-kendine yetken HTML yaki MHTML faylı olaraq kütüphaneñizge saqlañız. Lentalar daa da bar, amma qatlanğan.
- **web-grab brauzerinde üç düyme** — “Save to folder” metin nusxasını kütüphaneñizde saqlay, “Grab website HTML” sahifeni saqlay (Shift+basuv — MHTML), “PDF” onı PDF'ke bastıra. PDF Linux'ta sessizce yapıla; Windows ve macOS'ta bastırma diyaloğı açıla ve “Save as PDF” saylaysıñız.
- **Saqlanğan sahifeler qıdırıla** — `.mhtml` ve `.html` fayllar toğru simvol cedveli ile indekslene, boylece saqlanğan sahife er belge kibi tapıla. Sahifeniñ şahsiy adreslerde turğan parçaları asla yüklenmey ve bağlanmay.

## Tez başlanğıç

Programmanı qurıñız (yaki taşınabilir zip alıñız) ve yerli sahifeni başlatıñız. Suni zekâ vazifeleri içün ayrıca RAM'iñizge sığğan model ile Colibrì motorını çalıştırıñız (onıñ hujjetlerine baqıñız):

```bash
git clone https://github.com/chiuta/CartaColibri
cd CartaColibri
cargo build --release                       # Rust 1.90+, or use the portable zip
./target/release/cartacolibri serve         # then open http://127.0.0.1:8765/
coli web --model ~/colibri-models/<model>   # Colibrì engine, only for the AI tasks
```

Yaki komanda satırını qullanıñız, denemek içün model kerek degil (`--mock` — oflayn yedek yol):

```bash
cartacolibri add ~/Documents
cartacolibri search "contract*" --ext pdf,docx
cartacolibri group set Contracts ~/Documents/contracts
cartacolibri synthesize "payment terms" --group Contracts --save --mock
cartacolibri grab https://example.org/article      # web-grab (command line)
cartacolibri-browser https://example.org           # web-grab (browser)
```

## Daa çoq komandalar

| Komanda | Ne yapa |
|---|---|
| `start [--folder F] [--port N] [--no-open] [--no-serve]` | Yol kösterilgen başlanğıç: papka saylañız, onı indekslañız, web sahifeni açıñız. |
| `doctor` | Motornı, OCR'nı, PDF vasıtalarını, diskni ve portnı tekşere ve er mesele içün aniq tüzetmeni yaza. |
| `add FOLDER`, `remove FOLDER`, `folders`, `index [FOLDER]`, `problems` | Papkanı qayd etmek yaki unutmaq (fayllarğa asla tokunılmay), papkalarnı tizmek, yañıdan indekslemek ve oqulamağan fayllarnı tizmek. |
| `watch [--interval S]` | İndeksni yañı tuta: papkalarnı er S saniyede yañıdan skanlay. |
| `search QUERY [--ext pdf,txt] [--min-kb N] [--max-kb N] [--path P] [--group G] [--mode bm25\|semantic\|hybrid] [--json]` | Kütüphanede qıdıra. Sözler, "cümleler", ilk-qısım*, AND/OR/NOT ve süzgeçler toğrudan sorğuda: `ext:pdf` `path:contracts` `size:>1mb` `after:2025-01` `before:2025-06-30` `re:INV-\d+`. |
| `list [--group G] [--json]`, `group set/list/show/rm/from-search` | Belgelerni tize; toparlar — qıdırabilecek yaki soralabilecek adlı belge toplamlarıdır. |
| `summarize`, `extract`, `synthesize` (`task` ile aynı parametrler, `--fields` ile) | Üç esas vazife içün qısqa yollar: er belgeniñ hulâsasını çıqarmaq, alanlarnı çıqarmaq yaki bir qaçını bir cevapqa birleştirmek. |
| `grab URL`, `bookmarklet` | Web sahifeni kütüphaneğe saqlay (HTML, MHTML yaki PDF); bookmarklet onı er brauzerden yapa. |
| `serve [--port N] [--url ENGINE]` | Web sahifeni bu kompyuterde başlata (http://127.0.0.1:PORT). |
| `completions bash\|zsh\|fish\|powershell`, `import-json FILE` | Qabuqıñız içün Tab tamamlama skriptini çıqara; JSON olaraq ihraç etilgen etiketlerni, yıldızlarnı, notlarnı ve toparlarnı yañıdan içeri ala. |
| `task NAME [request] --group G \| --tag T \| --query Q [--mock] [--verify] [--lang xx] [--save md\|html\|txt]` | 14 vazife (compare, timeline, glossary, outline, actions, faq, flashcards, quiz, translate, explain, contradictions, summarize, extract, synthesize); `--verify` metinniñ `[S#]` ile desteklemegen cümlelerini belgiley |
| `chat [--group G] [--since DATE] [--until DATE] [--lang xx] [--fallback]` | kütüphaneñiz boyunca çoq adımlı suallar; cevaplarda qaynaqlar bar yaki “belgeleriñizde tapılmadı” dey |
| `tag add/rm/list/show`, `star [--off]`, `note` | öz tertibiñiz, yañıdan indekslevde saqlana |
| `saved add/list/run/rm` | saqlanğan qıdırmalar / aqıllı kolleksiyalar |
| `recent`, `related PATH` | yaqında açqanıñız; oşağan belgeler |
| `export [--saved NAME] --format md\|csv\|json\|zip` | toparnı, etiketni yaki saqlanğan qıdırmanı qaynaqlar ile paylaşmaq |
| `backup OUT [--index]`, `backup-check ZIP`, `restore ZIP` | kontrol toplamlı bir fayllı yedek; onı tekşermek; onı qaytarmaq |
| `verify [--repair]` | indeksni tekşermek; `--repair` ile onı fayllarıñızdan yañıdan qurmaq |
| `stats`, `timeline` | kütüphaneñiz aqqında sanlar; aylar boyunca belgeler |
| `import PATH` | `.html` işaretleri, Obsidian papkası, `.bib`, Pocket/Raindrop `.csv`, Evernote `.enex` |
| `feeds add/list/rm/poll`, `feeds opml-import/opml-export` | not olaraq saqlanğan RSS/Atom yazılmaları |
| `webwatch`, `history` | deñişiklik farqı ile közetilgen web sahifeler; istege köre açılğan gezinti tarihi |
| `forget PATH… \| --list \| --undo PATH…` | Fayllarnı kütüphaneden ebediy çıqara (web sahifedeki “Delete selected” kibi): fayllarnıñ özüne asla tokunılmay ve yañıdan indekslev olarnı qaytarmay. `--list` olarnı kösterir, `--undo` olarnı yañıdan qabul ete. |
| `providers [--json]` | Bağlanabilecek chat hızmetlerini (Ollama, LM Studio, Mistral, OpenAI, Gemini, Cohere, NVIDIA, Claude, Meta) ve qaysısınıñ azır olğanını tize. Birini `chat`, `task`, `summarize`… üzerinde `--provider NAME[:MODEL]` ile qullanıñız; bulut olğanlar ayrıca `--allow-cloud` ve açar talap ete, çünki parçalarıñız olarğa yollana. |
| `versus "QUESTION" [--providers mock,colibri,ollama:llama3.2,mistral:MODEL…] [--group G] [--lang xx] [--allow-cloud] [--json]` | Bir qaç modelge aynı sualni aynı parçalar üzerinde bere ve olarnı qıyaslay: vaqıt, uzunlıq, qaynaqlar ve qaç qaynaq desteklenmegendey körüngeni, soñra er cevap. |
| `digest NAME [--every MIN] [--out FILE.md] [--summarize] [--all] [--mail-to ADDR [--sendmail]]` | Saqlanğan qıdırmanı yañıdan çalıştıra ve yalıñız soñki sefer'den berli yañı belgelerni bildire; tekrarlay, fayğa ilâve ete, yerli suni zekâñız ile hulâsa yapa yaki çıqış papkasında e-poçta faylını saqlay. |
| `entities [--kind email\|url\|money\|date\|phone] [--group G] [--json]` | Belgeleriñizde añılğan er e-poçta, bağlantı, pul miqdarı, tarih ve telefon numarası, olar körüngen belgeler ile. |
| `compare A B [--json]` | Eki belgeni cümle-cümle qıyaslay: ne qadar oşağanını ve yalıñız birinde ne olğanını (A ve B yollar yaki olarnıñ soñları). |
| `conflicts [--group G] [--json]` | Başqa belgelerde san yaki tarihten (500 qarşı 550) maada oşağan cümle çiftleri: tekşerilecek namzetler, hükümler degil. |
| `dupes [--group G] [--min 0.6] [--json]` | Biri-biriniñ kopiyası yaki yaqın kopiyası olğan belgelerni tapa (ihraçlar, taslaqlar, eki kere saqlanğan aynı fayl), ne qadar oşağanını ve kiçiginiñ qaçı ekincisiniñ içinde olğanını kösterip. |
| `chronology [--group G] [--limit N] [--json]` | Kütüphaneniñ er tarihli cümlesi zaman tertibinde, çıqqan belgesi ile (tarihler 2025-03-12, 12.03.2025 yaki 12/03/2025 kibi, evel kün; yaki 8 tilniñ birinde ay adı ile: 12 March 2025, 12 martie 2025). Aylıq belge sanı — `timeline`. |
| `embed [--embed-model M] [--batch 32] [--limit N] [--reset] [--mock] [--json]` | Mana boyunca qıdırmanı azırlay: yerli motorıñıznıñ embedding modeli er parçanı kütüphaneniñ öz indeksinde saqlanğan vektorğa çevire. Artımlı (yalıñız yañı yaki deñişken parçalar), devam etilebilir (`--limit`) ve hiç bir şey makinañızdan çıqmay. Soñra `search --mode semantic` yaki `--mode hybrid` (sözler ve mana birleştirilgen) sualiñizden başqa sözler qullanğan metinlerni tapa. |
| `eval FILE [--modes bm25,semantic,hybrid] [--json]` | Qıdırmanıñ kütkeniñizni ne qadar yahşı tapqanını ölçe. FILE'da er satırda bir sual kütülgen fayllar ile (`question<TAB>file1,file2`) yaki JSON'dır (`[{"q": "...", "expect": ["lease.txt"]}]`). Er rejim içün hit@1, hit@5, hit@10 ve MRR'ni ve tapılmağan suallerni çıqara. |
| `topics [--json]` | Belgelerni ne aqqında olğanına köre toparlay (olarnıñ eñ hasiyetli sözlerine köre). |
| `dossier TERM [--json]` | Kütüphaneniñ bir ad yaki terim aqqında aytqanınıñ ailesi: belge başına parçalar ve olarda tapılğan tarihler ve miqdarlar. |
| `changes --since DATE [--json]` | Bir tarihten berli deñiştirilgen belgeler (YYYY, YYYY-MM yaki YYYY-MM-DD), eñ yañıları evel. |
| `factcheck FILE\|- [--json]` | Metniñizni kütüphane ile tekşere: er cümle desteklengen, qısmen, sanlar farq ete yaki tapılmağan olaraq belgilene, eñ yahşı delil ile. |
| `mcp [--url ENGINE] [--mock]` | stdio üzerinde MCP serveri, başqa suni zekâ uyğulamaları kütüphaneñizde qıdırıp, oqup, soraşıp, fact tekşerip ve dossier arap bilsin dep (yalıñız oqumaq içün). |

## Bu nasıl birleşe

Qat 0 — papkalarıñız (yalıñız oqumaq içün) → RAG-fetch — indeks, qıdırma, toparlar → RAG-CARTA — Colibrì motorı vasıtasından suni zekâ vazifeleri.

## Sıq berilgen suallar

**“Yerli” ne demek?**  
Er şey öz kompyuterinizde çalışa: sahife, qıdırma indeksi ve suni zekâ modeli. Bu şebeke kabeli çıqarılğanda da çalışa. Yalıñız istisna — web-grab, o siz soramış web sahifelerni yükley.

**Malümatlarım bir yerge yollanamı?**  
Yoq. Bulut yoq, hesap yoq, telemetriya yoq ve analitika yoq. Makinañızdan çıqqan yalıñız trafik — web-grab'tan açıq soramış web sahifelerdir. Tafsilâtı “Privacy and safety” içinde.

**Colibrì çalışmay. Yine de qullanabilirmenmi?**  
Evet. Library ve qıdırma asla model talap etmey. Summarize, extract ve synthesize içün **Offline mode (no model)** işaretleñiz (komanda satırında `--mock`): fayllarıñızdan qurulğan, qaynaqlı, amma aqiqiy suni zekâ üslübsız añlaşılır cevap alasıñız. Aqiqiy cevaplar içün Colibrì motorını çalıştırıñız.

**Colibrì nedir ve ona muhtacmenmi?**  
[Colibrì](https://github.com/JustVugg/colibri) — til modelini çalıştıra olğan ayrı yerli motor. Oña yalıñız suni zekâ cevapları içün muhtacsıñız. Faylı bos RAM'iñizden kiçik olğan model saylañız ve kiçigi ile başlañız. Colibrì'niñ öz hujjetlerine baqıñız.

**Qaysı fayllarnı oquy bile?**  
Metin ve notlar (txt, md, rst, log, csv, json, yaml, html, rtf), PDF, Word, OpenDocument, PowerPoint ve Excel fayları (docx, odt, pptx, xlsx), epub ve, OCR açıq olsa, resimler ve skanlanğan PDF'ler. Ayrıca e-poçta (eml, mbox), taqvimler ve kontaktlar (ics, vcf), zip, tar ve tar.gz arhivleri, OpenDocument cedvelleri ve slaydları (ods, odp) ve antiword, catdoc yaki LibreOffice quruluy olsa eski doc, xls ve ppt fayllar.

**Belgelerniñ skanları ve fotoları aqqında ne?**  
OCR'nı açıñız (`--ocr`, yaki `CARTACOLIBRI_OCR=1`). Oña kompyuteriñizde quruluy `tesseract`, ve skanlanğan PDF'ler içün `pdftoppm` kerek. Sahife tesseract yoq olğanda ayta.

**Nasıl yañartam?**  
Taşınabilir versiya: daa yañı zipni yükleñiz ve açıñız. Menbadan: `git pull`, soñra `cargo build --release`. `~/.cartacolibri` içindeki malümatıñız yerinde qala ve indeks yalıñız deñişkenler içün özü yañara.

**Er şeyni nasıl çıqararım?**  
Programma papkasını silińiz, soñra `~/.cartacolibri` hal papkasını (yaki `CARTACOLIBRI_HOME` kösterken yerni) silińiz. Bu qadar: öz belgeleriñizge asla tokunılmağan edi.

**Windows yaki macOS içün özel bir şey barmı?**  
Taşınabilir zip ekisi içün de bar, amma Linux — eñ yahşı sınalğan sistema. web-grab brauzeri CI'da Windows ve macOS içün derlene ve orada asla elden çalıştırılmağan. Windows'ta onıñ içün WebView2 runtime kerek. Sisteñiz yüklengen programmanı açmağa tasdıq istese, onı yalıñız proyektniñ sahifesinden alğan olsañız tasdıqlañız.

**Niçün “alpha”?**  
Çünki o yaş: yadro çalışa ve sınalğan, amma er sistemada degil, ve GitHub'taki avtomatik tekşermeler daa tasdıqlanmağan. Pürüzlerni kütüñiz ve bizge olar aqqında añlatıñız.

**Sözler ile degil de mana boyunca qıdıra bilemi?**  
Evet, istege köre. `cartacolibri embed` bir kere çalıştırıñız: yerli motorıñıznıñ embedding modeli er parçanı sanlarğa çevire, öz indeks faylıñızda saqlana (soñra yalıñız yañı yaki deñişken parçalar yañıdan yapıla). Soñra `search --mode hybrid` (yaki `semantic`) metin sualiñizden başqa sözler qullansa da onı tapa. Motorda embedding modeli kerek (Ollama içün: `ollama pull nomic-embed-text`). Ofsuz sözler boyunca qıdırma evelki kibi çalışa. `cartacolibri eval` er rejimniñ kütkenñizni ne qadar yahşı tapqanını ölçe.

**Ne yapa bilmey?**  
Öz-özüne iş yapqan agentler yoq, web qıdırması yoq, qullanıcı hesapları yoq, telefon uyğulaması yoq ve kompyuterler arasında sinkronizatsiya yoq. Söz boyunca qıdırma aniq, amma tahlil vasıtaları (qarşılıqlar, kopiyalar, xronologiya, adlar ve sanlar) añlayış degil, söz ve san qaideleri qullana: olar tekşerilecek şeylerni kösterir, hükümler degil. Cevaplar yerli çalıştırğan modelñiz qadar yahşıdır. 8 tercime ana tilli qullanıcılar tarafından tekşerilmedi ve proyekt alpha. .msg ve .pst poçtası oqulmay (onı .eml yaki .mbox'qa ihraç etiñiz), audio ve video ise yazığa çevirilmey.

**Etiketler, yıldızlar ve notlar yañıdan indekslevden nasıl qurtula?**  
Olar qıdırma indeksinde saqlanmay. Olar `<home>` papkañızdaki öz kiçik faylında, `organize.json`'da, er belgeniñ yoluna bağlı olaraq yaşay. Boylece **Update index**, tam yañıdan indeksleme ve hatta **Check/Repair** (indeksni yañıdan qura) olarğa tokunmay. Faylnıñ adını deñiştirseñiz yaki köçürseñiz, o yañı belge sayıla, boylece etiketler eski yolda qala.

**Yedek nasıl yapılır ve qaytarıla?**  
**Stats** bölümini açıñız ve **Download a backup**'ke basıñız (indeksni ilâve etmek içün qutuçıqnı işaretleñiz) yaki `cartacolibri backup my.zip` çalıştırıñız. Bu etiketleriñizni, notlarıñıznı, toparlarıñıznı, saqlanğan qıdırmalarnı ve içeri alınğan notlarnı, lâkin aslâ aslî belgeleriñizni toplağan, kontrol toplamlı bir zip. `cartacolibri backup-check my.zip` onı tekşere, `cartacolibri restore my.zip` ise er şeyni yerine qoya. Zipni bu kompyuterden başqa bir yerde saqlañız.

**İşaretlerni, Obsidian'nı yaki Zotero'nı nasıl içeri alam?**  
Library içinde **Bring things in**'ke basıñız yaki `cartacolibri import PATH` çalıştırıñız. O brauzer işaret ihraçını (`.html`), Obsidian vault papkasını, Zotero/BibTeX `.bib` faylını, Pocket yaki Raindrop `.csv` fayllarnı ve Evernote `.enex` ihraçlarını añlay. Er element kütüphaneñizde qıdırabilecegiñiz, etiketlep ve keltirebilecegiñiz kiçik nota ola. Aslî nusxalarıñız yalıñız oqula.

**Lentalar nasıl çalışa?**  
**Bring things in → News feeds** içinde RSS yaki Atom adresini yapıştırıñız ve **Subscribe**'ge basıñız. **Check now**'ğa bassañız (yaki `cartacolibri feeds poll` çalıştırsañız), yañı elementler not olaraq saqlana ve indekslene, boylece olar boyunca qıdırıp soraşabilirsiñiz. Arqa planda öz-özüne hiç bir şey çalışmay. Yazılmalarıñıznı OPML olaraq içeri ve dışarı alabilirsiñiz.

**“verify citations” ne yapa?**  
Suni zekâ cevap bergen soñ, CartaColibri er cümleni yañıdan oqula. Cümlede `[S#]` qaynaq eşareti yoqsa yaki keltirilgen qaynaq cümleniñ aytqanını aqiqaten ihtiva etmese, o `[unsupported]` olaraq belgilene. Bu çabıq emniyet toru, kafalet degil: ehemiyetli er şey içün qaynaqnı yine de açıñız.

**Niçün bir web sahife red etildi?**  
web-grab yalıñız ümumiy sahifelerni yükley. Öz makinañızdaki yaki şahsiy şebekedeki adresler (`localhost`, `192.168.x.x`, `10.x.x.x` ve oşağanları) red etile, boylece web sahife asla onı içki hızmetleriñizni oqumağa aldata bilmey. Aqiqaten isteseñiz, meselâ öz intranetiñiz içün, CartaColibri'ni `CARTACOLIBRI_GRAB_LOCAL=1` ile başlatıñız.

## Bir şey yañlış ketkende

Evel `cartacolibri doctor` deneñiz: o qurulışıñıznı tekşere ve ne tüzetmek kerekligini ayta.

| Alâmet | Mümkün sebep | Ne yapmaq kerek |
|---|---|---|
| `cartacolibri: command not found` | Programmanıñ papkası PATH'iñizde yoq. | Onı tam yolı ile çalıştırıñız, meselâ `./target/release/cartacolibri`, yaki taşınabilir zipten başlatqıçnı qullanıñız. |
| Sahife `http://127.0.0.1:8765/` adresinde açılmay | Yerli sahife çalışmay yaki port band. | `cartacolibri start` çalıştırıñız. Port band olsa, `cartacolibri serve --port 8766` çalıştırıñız ve o adresni açıñız. |
| Neniñ yañlış olğanını bilmeysiñiz | Qurulışta bir şey yoq. | `cartacolibri doctor` çalıştırıñız: o qurulışnı tekşere ve ne tüzetmek kerekligini ayta. |
| Suni zekâ vazifeleri Colibrì'ge yetişemegenini ayta | Colibrì motorı çalışmay yaki başqa adreste diñley (adetiy `http://127.0.0.1:8000`). | Onı başlatıñız (`coli web --model ~/colibri-models/<model>`) yaki adresini `--url` ile beriñiz. Bu arada **Offline mode (no model)** işaretleñiz. |
| Yañı fayllar qıdırmada körünmey | İndeks olarnı daa körmedi. | **Update index**'ke basıñız yaki `cartacolibri index` çalıştırıñız. `cartacolibri watch` onı avtomatik yañı tuta. |
| Bazı fayllar “Files skipped” astında tizilgen | Olar bozuq, qorçalanğan, desteklenmegen yaki skanlar. | Sebebini körmek içün `cartacolibri problems` çalıştırıñız. Skanlar içün OCR'nı açıñız. |
| Skanlar ve resimler metin bermey | OCR qapalı yaki `tesseract` quruluy degil. | `tesseract` (ve PDF'ler içün `pdftoppm`) qurıñız ve `--ocr` qoşuñız, yaki `CARTACOLIBRI_OCR=1` qoyuñız. |
| Cevap NOT FOUND dey | Saylanğan fayllarda o yoq. Bu bilerek: o asla tahmin etmey. | Doğru toparnıñ saylanğanını tekşeriñiz, sualni başqa türlü yazıñız yaki yetmegen fayllarnı toparğa qoşuñız. |
| web-grab brauzeri açılmay | Sistema komponenti yoq. | Linux: `libwebkit2gtk-4.1` qurıñız. Windows: WebView2 runtime qurıñız. Bu arada `cartacolibri grab URL` onsız çalışa. |
| Öz skriptiñiz `403 missing X-Colibri-UI header` ala | Bu emniyet tekşermesi, hata degil. | `/carta/*` içün er çağırıvda `X-Colibri-UI: 1` başlığını yollañız. |
| İndeks bozuq körüne: tuhaf neticeler, yoq fayllar, malümat bazası aqqında hata | İndeks faylı zarar kördi (meselâ çöküv yaki dolu disk sebebinden) yaki papkalarıñız ile sinxronlıqtan çıqtı. | **Stats**'nı açıñız, **Check the index**'ke ve soñra **Repair the index**'ke basıñız, yaki `cartacolibri verify --repair` çalıştırıñız. O indeksni fayllarıñızdan yañıdan qura; etiketleriñiz, notlarıñız ve toparlarıñız saqlana. |
| Fayl “too slow” olğanı içün atlandı | Onı oqumaq vaqıt sıñırından (adetiy 120 saniye) uzun alğan, adetince büyük yaki zarar körgen PDF yaki pek büyük skan. | Sıñırnı yükseltiñiz, meselâ `CARTACOLIBRI_EXTRACT_TIMEOUT=600`, soñra **Update index**. Yaki faylnı bölüñiz / yañıdan ihraç etiñiz. Sebep “Files skipped” astında kösterile. |
| “AI engine not running … (404)” | Adres motor olmağan bir şeyge işaret ete yaki model yüklenmegen. | ⚙'nı açıñız, “Find the engine”'ke basıñız ve tizilgen adresni saylañız; `…:8000` ve `…:8000/v1` ekisi de çalışa. Colibri Companion'da model yüklengenine emin olıñız. |

## Añlaşılır sözlerle luğat

- **Index** — Fayllarıñız içindeki sözlerniñ kataloğı, qıdırmalar er şeyni yañıdan oqumaq yerine bir közqırpım alsın dep saqlana.
- **RAG** — “Retrieval-augmented generation” (qıdırma ile quvetlendirilgen yaratma): evel fayllarıñızdan alâqalı parçalarnı tapmaq, soñra suni zekâğa yalıñız olarnı qullanıp cevap bermege izin bermek.
- **Citation [S1]** — Cevapta [S1] yaki [S2] kibi nişan. O cümleniñ alınğan qaynaq faylına eşaret ete, boylece onı tekşerebilirsiñiz.
- **Group** — Er vaqıt qıdırabilecegiñiz yaki soraşabilecegiñiz fayllarnıñ adlı tizimi (proyekt, mevzu).
- **Gateway** — CartaColibri'niñ Colibrì motorı ile añlaştığı kiçik web adresi (adetiy `http://127.0.0.1:8000`).
- **Snapshot** — web sahifeniñ saqlanğan HTML nusxası, onı web-grab ile er saqlağanıñızda yapıla, boylece o künü ne aytqanını saqlap qalasıñız.
- **Watch** — Eki şey: `cartacolibri watch` indeksiñizni yañı tuta, `cartacolibri webwatch` ise közetken sahifelerni yañıdan yükley ve ne deñişkenini kösterir.

## Mahremiylik ve emniyet

- **Şeylerniñ saqlanğan yeri.** CartaColibri yazğan er şey bir papkada, `<home>` içinde: adetiy `~/.cartacolibri`, yaki `CARTACOLIBRI_HOME` içindeki papka. İçinde: `index.sqlite` (qıdırma indeksi), `groups.json`, `library/uploads/` (yüklegen fayllarıñız), `outputs/` (saqlamağa qarar bergen neticeleriñiz), `snapshots/` ve `web.json` (saqlanğan web sahifeler), `highlights.json`, `watch.json`, `settings.json` ve `clip.token` (bookmarklet içün sır: paylaşmañız).
- **Aslî nusxalarıñız yalıñız oqumaq içün.** CartaColibri belgeleriñizni oqula ve asla deñiştirmey, köçürmey yaki silmey.
- **Sahife yalıñız yerli.** Server yalıñız `127.0.0.1`'de diñley, boylece şebekeñizdeki başqa kompyuterler oña yete bilmey. O ayrıca adresi yaki kelip çıqışı yerli olmağan istekleri red ete.
- **`X-Colibri-UI` başlığı.** Sahifeniñ öz serverine yapqan er çağırıvı bu başlıqnı taşıy. Başqa sekmede ziyaret etken web sahife onı qoşa bilmey, boylece brauzeriñizni arqañızdan yerli uyğulamağa tiktirgene bilmey.
- **`127.0.0.1`'den başqa hiç bir şey çıqmay, siz soramış sahifelerden maada.** Telemetriya yoq, analitika yoq, bulut yoq. web-grab yalıñız siz bergen adreslerni (ve közetmege saylağan sahifelerni) yükley. Taqdim sayti de başqa serverlerden hiç bir şey yüklemey.
- **Tarih adetiy qapalı.** web-grab brauzeriniñ tarihi yalıñız onı açsañız bar (`cartacolibri history on`), diskiñizde qala ve `cartacolibri history clear` onı sile.

## Açıq vaziyet

CartaColibri — **alpha** programma teminatıdır (versiya 0.2.0-alpha): o çalışa, amma pürüzlerni kütüñiz ve ehemiyetli er şeyniñ yedeklerini saqlañız. Linux — eñ yahşı sınalğan platforma: web-grab brauzeri orada CI'da öz-öziñe sınala. **Windows ve macOS**'ta brauzer CI'da derlene, amma **asla elden çalıştırılmağan**. GitHub'taki avtomatik tekşermeler (CI) Linux, Windows ve macOS'ta keçe. Belgeleriñiz er alda emniyette, çünki olar yalıñız oqula. Linux, Windows ve macOS içün taşınabilir yüklemeler GitHub **Releases** sahifesinde (ön-çıqarılış olaraq belgilengen).

## Emniyet

Zaiflik tapqansıñızmı? Lütfen onı [SECURITY.md](SECURITY.md) içinde tasvirlengeni kibi şahsen bildiriñiz; lütfen evel açıq issue açmañız. Serverniñ özünü nasıl qorçalağanı (yalıñız loopback, `X-Colibri-UI` başlığı, web-grab'ta şahsiy adresler yoq, aslî nusxalar yalıñız oqumaq içün) [docs/threat-model.md](docs/threat-model.md) içinde yazılğan.

## Lisenziya ve minnetdarlıq

CartaColibri **MIT lisenziyası** altında çıqarıla. Bu clean-room Rust icrası: o [Colibrì](https://github.com/JustVugg/colibri) motorı (JustVugg, Apache-2.0) ile yalıñız onıñ ümumiy HTTP gateway'i vasıtasından añlaşa ve onıñ kodunı ihtiva etmey. İndeks ve qıdırma qatı DocFetcher'niñ ümumiy qılavuzında tasvirlengen davranışnı taqip ete; DocFetcher kodu qullanılmay. web-grab brauzeri operatsion sistemanıñ öz webview'ı üzerine qurulğan ve Falkon kodunı ihtiva etmey.

**Alexandru-Ionuț Chiuță** · **Alexandru Dumbrava** (qoşma müellif)

## Daa

[Tam hujjet](docs/cartacolibri.md) · [Colibrì motorı](https://github.com/JustVugg/colibri) · [Qatılmaq](CONTRIBUTING.md) · [📄 Resimli PDF qılavuz](docs/cartacolibri/CartaColibri-Tutorial.en.pdf)

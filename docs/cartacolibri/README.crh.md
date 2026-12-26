<p align="center"><img src="../../assets/cartacolibri-logo.png" width="320" alt="CartaColibri — Local AI Library"></p>

<p align="center"><b>Belgeleriñ, qıdırılır ve añlatılğan — 100 % yerli.</b></p>

<p align="center"><a href="README.en.md">English</a> · <a href="README.ro.md">Română</a> · <a href="README.fr.md">Français</a> · <a href="README.it.md">Italiano</a> · <a href="README.es.md">Español</a> · <a href="README.pt.md">Português</a> · <a href="README.de.md">Deutsch</a> · <a href="README.hu.md">Magyar</a> · <a href="README.uk.md">Українська</a> · <a href="README.tr.md">Türkçe</a> · <b>Qırımtatarca</b> · <a href="README.ru.md">Русский</a> · <a href="README.sr.md">Српски</a> · <a href="README.sk.md">Slovenčina</a> · <a href="README.bg.md">Български</a> · <a href="README.hr.md">Hrvatski</a> · <a href="README.el.md">Ελληνικά</a> · <a href="README.yi.md">ייִדיש</a> · <a href="README.cs.md">Čeština</a> · <a href="README.pl.md">Polski</a> · <a href="README.hy.md">Հայերեն</a> · <a href="README.rue.md">Русиньскый</a> · <a href="README.sq.md">Shqip</a> · <a href="README.mk.md">Македонски</a> · <a href="README.rmy.md">Romani (Vlax)</a> · <a href="README.eo.md">Esperanto</a> · <a href="README.la.md">Latina</a></p>

CartaColibri — Colibrì motorı üzerine qurulğan yerli süni zekâ kitaphanesidir. O seniñ saylağan papkalarıñnı indeksley, olarda tez qıdırmağa imkân bere, soñra yerli til modelinden fayıllarıñ toparlarını qısqartmağa, olardan veri çıqarmağa yahut sintez etmege soray — daima menba fayılnı keltirip. Hiç bir şey kompyuterinden çıqmay ve asıl nushalarıñ asla deñiştirilmey.

## İlk 5 daqiqañ

Tecribe kerekmey. Üç adım ve öz fayıllarıñnı qıdırğan ve qısqartqan olursıñ.

1. **Başlat.** Portativ zipni aç ve başlatıcını çalıştır, yahut terminalde `cartacolibri start` yaz. Brauzeriñ yerli saifeni köstere, `http://127.0.0.1:8765/`.
2. **Papka ekle.** Saifede **Kitaphane**ni aç, `~/Documents` kibi papka yolunı yaz ve **Papka ekle**'ge bas. Büyük papkanıñ ilk indekslemesi birqaç daqiqa ala bile. Fayıllarıñ yalñız oqula, asla deñiştirilmey.
3. **Qıdır, soñra sora.** **RAG-fetch**ni aç, bir söz qıdır, birqaç fayılnı işaretle ve topar yarat. Soñra **RAG-CARTA**nı aç, **Qısqart**nı sayla ve **Çalıştır**'ğa bas. Süni zekâ modeli daha qurulmadımı? **Oflayn rejim (model yoq)**ni işaretle ve yine de dene.

Terminalni sevesiñmi? Aynı üç adım:

```bash
cartacolibri start                 # step 1 - leave this window open (use a second one for the rest)
cartacolibri add ~/Documents       # step 2
cartacolibri group set Demo ~/Documents
cartacolibri summarize "main points" --group Demo --mock   # step 3 - --mock = no AI model needed
```

## Ne yapa

- **Kitaphane** — er yerli belge yerleşimi ile; papkalar ekle yahut çıqar, fayıllar yükle, olarnı kör, istege köre OCR metinini saqla.
- **RAG-fetch** — DocFetcher tarzında artımlı tam metin indeksi (sözler, “ibareler”, prefiks*, AND/OR/NOT, tür, ölçü, yer boyunca süzgüçler) ve fayıllarnıñ qaytadan qullanıla bilgen **toparları**.
- **RAG-CARTA** — topar üzerinde üç yerli vazife: **qısqart**, **çıqar** (tahmin yerine cedvel yahut JSON, “TAPILMADI”), **sintez et** (mevzular, ortaq noqtalar, qarşılıqlar). Er cevap [S1], [S2]… keltire ve menbalarını sıralay.
- **Dizaynı ile hususiy** — bulut yoq, telemetriya yoq; asıl nushalar yalñız oqula. 27 til: EN, RO, FR, IT, ES, PT, DE, HU, UK, TR, CRH, RU, SR, SK, BG, HR, EL, YI, CS, PL, HY, RUE, SQ, MK, RMY, EO, LA.
- **web-grab** — sekmeli, kitaphaneni de bilgen kiçik Rust brauzeri (clean-room): saife evelden saqlanğanda (ve deñişkende) nişan, gezgende alâqalı belgeler, bir basuvda saqla, saife aqqında yerli Colibrì'ge sualler — yahut bütün açıq sekmeler boyunca, keltirmelerinen. Diger brauzerler içün bir komanda ve bir bookmarklet bar. Ayrıca: saife ile birlikte saqlanğan 🖍 işaretlemeler, deñişkenlerniñ farqı ile közetilgen 👁 saifeler (`cartacolibri webwatch`), er saqlamanıñ HTML ögdesi, qıdırıla bilgen tarih (isteñe köre açıla, `cartacolibri history on`), 🗂📝📊 sekmeler boyunca qısqartuv yahut çıqaruv, ve adres satırında bütün kitaphanege sualle soramaq içün `?question`.

## Quvetli imkânlar

- **Find** — a live progress bar while indexing; “did you mean…?” for typos, with suggestion chips when nothing matches; duplicates listed, and a plain reason for every skipped file. Süzgüçlerni tâ qutuğa yaz (`ext:pdf`, `path:`, `size:>1mb`, `after:`/`before:` tarihleri, `re:` muntazam ifadeler), alâqalı sözler eklemek içün **Aqıllı qıdıruv**nı işaretle ve er fayıl türünde ne qadar netice olğanını kör.
- **Teşkilât** — er belgede etiketler, yıldız ve hususiy not; olar qayta indekslemeden keçe saqlana. Alâqalı belgelerni, yaqında ve eñ sıq açqanıñnı kör, ve qıdıruvlarnı aqıllı toplamlar olaraq saqla.
- **14 vazife** — compare, timeline, glossary, outline, actions, FAQ, flashcards, quiz, translate, explain, contradictions, ayrıca summarize, extract ve synthesize. Menbalar desteklemegen cümlelerni işaretlemek içün **keltirmelerni teşker**'ni işaretle ve cevap tilini sayla.
- **Chat** — ask follow-up questions across your whole library or one group. Answers cite their sources, or honestly say “not found in your documents” instead of guessing. Er cevap **Dayanuv** balını köstere ve menbalar desteklemegen cümlelerni yahut sanlarnı işaretley. Hafızasız olmaq içün “Er sual ayrı”nı işaretle, yahut belgelerni vaqıt aralığı ile sıñırla.
- **Paylaş ve qoru** — toparnı, etiketni yahut qıdıruvnı Markdown, CSV, JSON yahut zip olaraq keltirmelerinen eksport et; diagrammalar ve vaqıt çizgisi olğan İstatistika körünişi; kontrol cemlerinen bir fayıllı Yedek; indeks içün Teşker/Tüzet.
- **Bir şeyler getir** — brauzer yer imlerini, Obsidian papkasını, Zotero/BibTeX'ni, Pocket/Raindrop CSV'ni yahut Evernote eksportlarını ithal et, ve RSS/Atom lentalarını taqip et (OPML içeri ve taşqarı): olar qıdırıla bilgen notlarğa çevrile. E-poçta, taqvim, subtitrler ve defterler de indekslene.
- **Añlayış** — “Qarşılıqlar” (aynı cümle, farqlı san yahut tarih), “Mevzular haritası” (köpükler), bir tarihten berli “Ne yañı”, “2 qıyasla” belge, “Adlar ve sanlar” (e-poçtalar, bağlantılar, miqdarlar, tarihler, telefonlar), bir ad aqqında “Dosye”, ve kitaphanene qarşı “Metnimni teşker”.
- **Avtomatlaştır ve bağla** — `digest` saqlanğan qıdıruvnı yañıdan çalıştıra ve yalñız yañını bildire (tekrarla, fayılğa ilâve et, qısqart, yahut e-poçta fayılı olaraq saqla); `mcp` diger süni zekâ ilovalarına kitaphanende qıdırmağa, oqumağa, sormağa, fakt teşkermege ve dosyelerni qıdırmağa imkân bere, yalñız oquv içün.
- **Nushalar ve tarihler** — “Tekrarlar” (nusha yahut yaqın nusha olğan belgeler, ne qadar benzegenleri ile) ve “Hronologiya” (er tarihli cümle vaqıt tertibinde).
- **Daha çoq talil** — kitaphaneniñ imtianı, ne yetişmey, cevap merdiveni, gece nevbeti, kvitantsiyalar, daimiy sualler, şeytannıñ advokatı, bütün tillerde qıdıruv, el yazısı tüzetüvleri ve kitaphaneler arasında ödünç berüv; bundan ğayrı er belgeniñ yipi ve taramalardan ketirilgen passajlar içün “Saifede köster”.

## 0.2.0-alpha.15'te yañı

- **Kitaphaneniñ imtianı** — CartaColibri endi belgeleriñ üzerinde öz-özüne baa qoya. `cartacolibri exam` (yahut “Daha çoq talil” → “Kitaphaneniñ imtianı”) öz fayıllarıñnıñ cümlelerinden sualler yasay, böylece qaytıp kelmesi kerek olğan belge belli ola, ve er qıdıruv usulınıñ onı ne qadar sıq tapqanını 1-den 10-ğa qadar baa ve tevsiyelernen ayta. O qıdıruvnı ölçey; modelniñ ifadesi doğru olıp olmağanına üküm çıqarmay.
- **Ne yetişmey** — `gaps` kitaphaneñde ne olmağanını iç bir AI olmadan sıralay: añılğan, amma olmağan belgeler (“3-ünci İlâve”, “nr. 412/2025”), nomeralı fayıl adlarındaki boşluqlar (inv-101, inv-102, inv-104 → 103 yetişmey) ve umumen muntazam aqımda iç bir belgesi olmağan aylar.
- **Cevap merdiveni** — Sual endi tek kerek olğanı qadar yuqarı köterile. `ladder` evelâ oflayn, derhal, modelsiz cevap bere; modelge tek o cevap sualni qaplamağanda sorala. Angi basamaqnıñ cevap bergenini ve er biriniñ ne qadar vaqıt alğanını köresiñ.
- **Gece nevbeti** — `night run` sen kompyuterge muhtac olmağanda er yañı belge içün bir kartoçka yasay: hulâsa, o cevap bergen sualler, tarihlar, meblâğlar ve kontaktlar. Kündüz `night ask` (yahut saifedeki “Gece nevbeti”) kartoçkalardan derhal cevap bere, yavaş model ise tek kartoçkalar qaplamağan şeyler içün kerek ola.
- **Cevaplar içün kvitantsiyalar** — Er cevapnı kvitantsiya olaraq saqlamaq mümkün: sual, ketirilgen passajlar ve er menba fayılınıñ SHA-256 nezaret cemi. `receipt check` aynı fayılları olğan er kimge — AI-sız ve kitaphanesiz — fayıllarnıñ deñişmegenini ve er passajnıñ kerçekten öz fayılında turğanını ayta. Kvitantsiya cevapnıñ belli fayıllarğa uyğanını köstere; o imza degil ve onı kim yasağanını isbatlamay.
- **Daimiy sualler** — Qıdıruvnı degil, sualni saqla. `standing run` yañı belgeler kelgen soñ oña kene cevap bere ve tek cevapta ne deñişkenini bildire: yañı cümleler, ğayıp olğan cümleler ve menbaları arasında yañı olğan belgeler.
- **Şeytannıñ advokatı** — Bir iddia yaz ve `devil` kitaphaneñde onı ne desteklegenini ve oña ne qarşı çıqqanını — aynı şey aqqında başqa sayınen yahut inkârnen bir cümle — ve er tarafnıñ qaç mustaqil belgesi olğanını sıralay. İç bir model qullanılmay. Bu — oquyacaq yerleriñniñ cedveli, üküm degil.
- **Bir tilde sora, episinde tap** — `xsearch` sualiñni öz motorıñnen belgeleriñ yazılğan tillerge tercime ete ve er variantnı qıdıra; er netice onı angi til tapqanını ayta, passajlar ise öz asılında qala. Tercimelerni özüñ de yazıp olasıñ (`--tr`), böylece o motorsız da çalışa.
- **Millimetrgece iqtibaslar** — Taramadan yahut fotoresimden ketirilgen passaj içün “Saifede köster” resimde tam passaj turğan yerde törtköşeler sıza; metin qatlamı olğan PDF içün saifeni bere. Emir satırında: `locate`. Resimlerge tesseract kerek, PDF fayıllarına poppler kerek.
- **Tüzetüvlerden ögrenilgen el yazıñ** — Elnen yazılğan söz yañlış oqulğanda, onı `hand correct WRONG RIGHT` (yahut “El yazısı tüzetüvleri”) ile qayd et. Doğru yazılış aynı yazğan kişiniñ soñraki saifeleri içün modelge berile, aynı yañlış oquv ise soñundan tüzetile. Er yazğan kişiniñ öz profili ola bile. İç bir şey ögretilmey ve iç bir şey kompyuterden çıqmay.
- **Belgeniñ yipi** — `trail PATH` (yahut baquv penceresindeki “Belgeniñ yipi”) belgeniñ nasıl kelgenini ve o vaqıttan berli onıñnen ne olğanını köstere: yüklendi, ağdan saqlandı, LegatorOCR-dan keldi, indekslendi, adı deñiştirildi, cevapta ketirildi. Tek fayılnıñ yerinden yahut adından çıqarılğan adımlar tahmin olaraq işaretlene.
- **Kitaphaneler arasında ödünç berüv** — `lend serve` ile şebekeñdeki başqa bir CartaColibri `borrow` qullanıp kitaphaneñe sual bere bile. Kitaphaneñ passajlarnı qıdırıp tapa ve olar seni bekley; tek sen tasdıqlağanları berile — fayıl adı ve metin, iç bir vaqıt fayıl yahut papka yolu degil. Sen başlatmağance o söndürilgen, seniñ tokeniñni talap ete ve adiy HTTP qullana: onı işanğan şebekeñde qullan.

## 0.2.0-alpha.3 – alpha.14 arasında yañı

- **Süzgüçler tâ añlatuv qutusında** — Sözleriñniñ yanına `ext:pdf`, `path:contracts`, `size:>1mb`, `after:2025-01`, `before:2025-06-30` yahut `re:INV-\d+` (muntazam ifade) yaz, netice daralır. Olar web saifesinde, komanda satırında ve API vasıtasınen işley.
- **Aqıllı qıdıruv** — “Aqıllı qıdıruv”nı işaretle, yerli süni zekâñ bir qaç sinonim ve yaqın söz ekler (sade OR kibi, yani tam uyğunlıqlar yine ögde tura). Ekstra sözler qutunıñ astında kösterile. Hiç bir motor çalışmasa, adetiy qıdıruvnı alırsıñ.
- **Bir suallı sohbet** — “Er sual ayrı”nı işaretle, sohbet evelki suallarnı unuta: er cevap yalñız senıñ belgelerinden, menbalarınen birlikte kele.
- **Diger süni zekâ ilovaları içün MCP serveri** — `cartacolibri mcp` diger süni zekâ ilovalarına Model Context Protocol vasıtasınen kitaphanende qıdırmağa, belgeni oqumağa ve onıñ aqqında sual bermege imkân bere. Bu yalñız oquv içündir, kompyuterinde çalışa ve yalñız qıdıruv qaytarğan belgelerge yetişe.
- **Yañılıqlarnıñ qısqa mecmuası** — `cartacolibri digest NAME` saqlanğan qıdıruvnı yañıdan çalıştıra ve keçken sefer ögünden berli peyda olğan belgelerni ğana bildire. Saatlıq tekrarlamaq içün `--every 60`, fayılğa ilâve etmek içün `--out report.md`, yerli süni zekâdan qısqa hulâsa almaq içün `--summarize` ekle.
- **Cevapqa ne qadar ışanmaq kerekligini bil** — Er sohbet cevabı endi “Dayanuv” balını köstere: er cümlenıñ ne qadarı keltirilgen menbalarda aqiqaten bulunğanını, ekilemeden teşkerilmesi kerek cümlelerni ve hiç bir menbada olmağan sanlarnı.
- **Eki belgeni qıyasla, er ad ve sanğa baq** — Eki belgeni işaretle ve “2 qıyasla”ğa bas: eki nusha arasında cümleme-cümle neniñ farqlı olğanını köresiñ. “Adlar ve sanlar” kitaphanendeki er e-poçtanı, bağlantını, para miqdarını, tarihnı ve telefon nomerini ve olarnıñ nerede kelgenini sıralay. Komanda satırında: `compare` ve `entities`.
- **Qarşılıqlarnı tap, mevzular haritasına baq, ne deñişkenini közet** — “Qarşılıqlar” farqlı belgelerde bir sanından yahut tarihinden (500 ve 550) başqa razı kelgen cümlelerni sıralay. “Mevzular haritası” belgelerniñ neden bahs etkenine köre toparlay. “Ne yañı” bir tarihten berli deñişkenlerni sıralay. Komanda satırında: `conflicts`, `topics`, `changes --since`.
- **Öz metniñni kitaphanenle teşker** — Taslağıñnı “Metnimni teşker”ge yapıştır: er cümle desteklengen, qısmen desteklengen, sanlar farqlı yahut tapılmağan dep işaretlene ve belgelerinden eñ yahşı delil kösterile. “Dosye” kitaphanenñıñ bir ad yahut termin aqqında bergen er şeyini, tarihleri ve miqdarlarınen birlikte topla. Diger süni zekâ ilovaları ekisini de MCP serveri vasıtasınen ala.
- **Vaqıt aralığı aqqında sora ve mecmualarnı e-poçta fayılı olaraq al** — Sohbette “… tan … ğa qadar belgeler”ni sayla, cevap yalñız o devirde deñiştirilgen belgelerden kele (CLI: `chat --since --until`). Mevzular haritası endi basılıp bolğan köpükler resmidir. `digest --mail-to you@example.org` er raportnı ayrıca outbox papkasında e-poçta fayılı olaraq saqlay; kompyuteriñniñ öz poçta programmasına berip yiberme içün `--sendmail` ekle. Başqa hiç bir şey kompyuterinden çıqmay.
- **Bilgen sohbet hızmetlerini bağla ve qıyasla** — `cartacolibri providers` Ollama, LM Studio, openset-llm, Locally Uncensored, Mistral, OpenAI, Gemini, Cohere, NVIDIA, Claude ve Meta'nı sıralay; `--provider NAME:MODEL` birini sohbette ve vazifelerde qullana, `versus` bir qaç hızmetke aynı passajlar üzerinden aynı sualni bere. Bulut hızmetleri `--allow-cloud` ve açar talap ete, çünki passajlarıñ olarğa yiberile.
- **Sohbet tarihı ve web-tutuv brauzerine bir tuğme** — Sohbetniñ astında endi keçken sohbetleriñniñ cedveli bar: olarnı qıdır, birini oqumaq içün aç ve toqtağan yeriñden devam et, birini yahut episini sil. Olar yalñız brauzeriñde saqlana. “Bir şeyler getir”de yañı tuğme web-tutuv brauzerini aynı kitaphanede aça. Bütün tarihnı bir fayıl olaraq saqlap, qayta ithal ete bilesiñ; bu Colibri Companion qullanğan aynı açıq formattır ([docs/CHAT-HISTORY.crh.md](../CHAT-HISTORY.crh.md)).
- **LegatorOCR ile OCR, “Saylanğanını sil”, añlaşılır atlama sebepleri** — Tarama ve fotoğraflar endi LegatorOCR vasıtasınen oqula, Colibri Companion qullanğan aynı programma (tesseract da yine işley). Yañı “Saylanğanını sil” tuğmesi, `cartacolibri forget` ve atlanğan fayıllarnıñ yanındaki ✕ olarnı fayıllarğa tiymey, kitaphanedan ebediyen çıqara. Fayılnıñ atlanuv sebepleri endi öz tilinde kösterile ve 80 MB ölçü sıñırı CARTACOLIBRI_MAX_FILE_MB ile köterile bile.
- **Nusha-nüshalarnı tap ve kitaphaneni zaman çizgisi olaraq oqu** — “Tekrarlar” bir-birinin nushası yahut yaqın nushası olğan belgelerni, ne qadar benzegenini kösterip, sıralay. “Hronologiya” kitaphanendeki er tarihli cümleni vaqıt tertibinde, kelgen belgesinen birlikte kirsete. Komanda satırında: `dupes`, `chronology`.
- **Manağa köre qıdır, qıdıruvnı ölç, daha çoq format** — `embed` yerli motorıñnıñ embedding modelinen mana qıdıruvını azırlay; `search --mode hybrid` soñra sualiñden başqa sözler qullanğan metinlerni tapa, `eval` ise er rejimniñ kütkenlerini ne qadar yahşı tapqanını ölçe. Yañı formatlar: tar ve tar.gz, OpenDocument cedvelleri ve slaydları, makrolı Office fayılları, ve eski doc, xls ve ppt antiword, catdoc yahut LibreOffice vasıtasınen. Kitaphanenıñ bütünini qamtığan araçlar (adlar ve sanlar, nushalar, qarşılıqlar, mevzular) 20 000 belgede daqiqalardan bir saniyeden azğa tüşti ve süzgüçler endi bütün kitaphanenı köre.
- **Doğrusını ayta tuğmeler ve 10 daqiqalıq kesim yoq** — “Web-tutuv brauzerini aç” endi brauzerniñ aqiqaten açılğanını teşkere ve açılmağan olsa, berilgen sebepni köstere. OCR secenekleriniñ yanındaki yañı “LegatorOCR'nı aç” tuğmesi LegatorOCR penceresini aça. Uzun vazife yahut sohbet (büyük topar üzerinde büyük model çoq daqiqa alabilir) endi saife tarafından 10 daqiqadan soñ “Operatsiya toqtatıldı” ile kesilmey: yalñız motorıñ öz sıñırı sayıla ve bir saat ne qadar çalışqanını köstere.
- **LegatorOCR yolunı tapa ve keniş taramalarnı bütün oquy** — CartaColibri endi LegatorOCR'nı öz yanında, `App` papkasında ve açılğan indirmeniñ papkalarında qıdıra ve ekleñen nüshanı qayta başlatmadan añlay. Keniş JPG taramalar endi eki parçağa kesilmey, şuña köre hiç bir satır yoğalmay, ve taranğan PDF'ler poppler qurulğan olsa da OCR ile oqula. “LegatorOCR'nı aç” ayrıca kitaphaneniñ bir parçası olğan `from-legatorocr` papkasını yarata: oraya PDF yahut metin saqla, ve o keleci indekslemede kitaphanege qoşula.
- **LegatorOCR'dan kitaphanege doğrudan saqla** — LegatorOCR CartaColibri'den açılğanda, onıñ Fayıl menyusı endi “PDF'ni CartaColibri kitaphanesine saqla” teklif ete. PDF fayıl diyalogısız kitaphaneniñ `from-legatorocr` papkasına tüşe (bar olğan ad -2, -3, … ala, hiç bir şey almaşmay) ve qalğanları ile birlikte indekslene. Bunıñ içün yañı menyu maddesi olğan LegatorOCR qurması kerek; eskileri yine işley, yalñız o papkağa elinen saqlaysıñ.
- **Kitaphanenı ve netice cedvelini er sütun boyunca tertiple** — Tertiplemek içün kitaphane cedvelinde yahut qıdıruv neticelerinde sütun başlığına bas: ad A-dan Z-ge, tür, ölçü (eñ büyügi evel) yahut yer. İkinci basuv tertipni tersine çevire, üçünci basuv asıl tertipni qaytara (netice içün: alâqalılıq boyunca). Başlıqtaki oq yönelişni köstere, başlıqlar klaviatura ile (Tab, soñra Enter yahut Space) işley ve ekran oquvcıları tertipni bildire.
- **LegatorOCR saqlağanı kitaphanege öz-özünden qoşula ve belgelerniñ adını deñiştire bilesiñ** — LegatorOCR'nıñ kitaphaneniñ `from-legatorocr` papkasına saqlağan fayılları endi avtomatik alına: fayıl tamam olğanından birqaç saniye soñ indekslene ve cedvelde peyda ola, ve bir haber qaç fayıl kelgenini ayta. “İndeksni yañart”qa basmaq lâzim degil. Saylanğanını sil'niñ yanındaki yañı Adını deñiştir tuğmesi fayılnıñ öz papkasında fayılnıñ özüniñ adını deñiştire (kenişletme saqlana, band olğan ad ret etile) ve kitaphane yazısı ile onı sayğan er topar onı ardınca bara, şuña köre hiç bir şey yañıdan indekslenmey.
- **El ile yazılğan mektuplarnı oqu ve yalñız vaqialarnı qaldır** — “El yazısını oqu”nı aç (yan panelde, yahut `--handwriting`, yahut `CARTACOLIBRI_HANDWRITING=1`), el ile yazılğan mektuplarnıñ fotoğrafları yahut taramaları öz süni zekâ motoruña yiberile, o resimge baqa ve metinni yaza; o metin indekslene ve er belge kibi qıdırıla bile. Model resimlerni köre bilmese, adetiy OCR qullanıla. Yañı vazife, Mektuplar: yalñız vaqialar (`cartacolibri task letters`), soñra yalñız ne olğanını — kim, ne, ne vaqıt, nerede — qaldırğan hulâsa yaza ve selâmlarnı, duyğularnı ve fikirlerni taşlay; model oqıyalmağan söz [illegible] olaraq qala ve asla tahmin etilmey. Model — motorıñ sıralağan birinci modeldir, yahut `COLI_VISION_MODEL`. Eñ yahşı oqumaq içün resim evel tüzetile ve kölgeleri tenkleştirile, uzun saifeler üst-üste tüşken şeritlerge kesile, er saife eki kere (yahşılaştırılğan ve adetiy) oqula ve eki oquv söz-söz qıyaslana; şübeli sözler [?söz] olaraq işaretlene, adlar, sanlar ve tarihler asla tahmin etilmey. Motorıñ sıralağan eñ yahşı körüv modeli öz-özünden saylana, `handwriting-words.txt` fayılındaki (er satırda bir, CartaColibri veri papkasında) ad ve yer cedveli modelge olarnı doğru yazmağa yardım ete, `COLI_HANDWRITING_LANG` ona tilni ayta ve er oquv saqlana, şuña köre saife asla eki kere oqulmay. TIFF ve BMP resimleri de işley, ve `COLI_HANDWRITING_QUALITY=fast` itinalıqnı tezlikke almaştıra. Resimler yalñız bu kompyuterdeki yahut yerli şebekeñdeki motorğa kete (başqa yerge `COLI_ALLOW_CLOUD=1` kerek), bos saife modelge asla yiberilmey, ve yarımda hata bergen saife toqtağan yerinden devam ete.
- **El yazısı: eğri, tersine ve çizgili saifeler daha yahşı oqula** — Eğri çekilgen saife evel tüzetile, defterniñ çizgileri çıqarıla, masa ve bos çetler kesile, şuña köre yazı resimni toldura. İlk şerit tilge oşamasa, saife çeyrek, yarım ve üç çeyrek burulıp denele ve eñ yahşı vaziyet saqlana: yan tarafından çekilgen fotoğraf yahut tersine bergen tarama endi manasız netice olaraq qaytmay. Uzun saifeler metin satırlarınıñ arasından kesile, hiç bir vaqıt birinden keçmey, ve er şeritniñ oquvları ayrı-ayrı qıyaslana, şuña köre uzun saife satır-satır teşkerile. `handwriting-words.txt` fayılındaki adlar, oquv olarnı diakritiksiz yahut bir arif yañlış yazğanda, seniñ yazuvıña qaytarıla, Romen ș ve ț er vaqıt virgül ile çıqa (asla sedil ile degil), modelniñ bos laflar, tükenmez tekrarlar ve körünmegen işaretler çıqarıla, ve prompt endi tilniñ yazısını ve eski imlâsını bile (Almancada Kurrent, eski Romence). Eñ itinalı oquv içün `COLI_HANDWRITING_QUALITY=max` qoy: üçünci, yüksek qontrastlı oquv, üçüsiniñ er biri başqa türlü soralğan (arif-arif, evel sanlar ve tarihler), ve bir ses berüv.
- **LegatorOCR, sohbet tarihi ve kitaphane yedegi içün yan dögmeler; büyük kitaphanelernen daa tez** — Yan çubuqta üç yañı dögme: “LegatorOCR'ni aç” (kitaphane panelinden anda avuştırıldı), “Sohbet tarihi” (sohbetni evelki laqırdılarıñda aça) ve “Kitaphane yedegi”. Yedek penceresi yedekni endire ve endi yedekni keri de qaytara bile: zip faylını sayla, o deral teşkerile ve CartaColibri kelecek sefer açılğanda keri qaytarıla; o vaqıtqace lâğu etip olasıñ. Biñlernen vesiqası olğan kitaphane daa tez açıla: cedvel ilk 300 satırnı qura ve aylandırğan sayın yañılarını qoşa, saifeniñ eki resimi de çoq daa kiçik.

## 0.2.0-alpha.2'de yañılıq

- **Motor adresi endi doğru işley** — `http://127.0.0.1:8000` ve `http://127.0.0.1:8000/v1` ekisi de yaray. CartaColibri model cedvelini `/v1/models`'den oquy, yüklengen modelni öz-özünden saylay ve endi `/health` saifesine muhtac degil. Bu “AI engine not running (404)” haberini tüzete.
- **O süni zekâñnı öz-özünden tapa** — CartaColibri bu kompyuterde çalışqan motornı qıdıra: Colibri Companion'nıñ öz sazlamaları, bir keşif fayılı, soñra adetiy yerli portlar (8000, 8080, 11434, 1234, 8001, 5000). Yalñız loopback adreslerı teşkerile. Tapılğanını körmek içün ⚙'nı aç yahut “Colibri Companion'nı başlat”qa bas.
- **Canlı alet ve tezlik** — Başlıq çalışqan modelni ve onıñ öz-özünden tapılğan-tapılmağanını köstere, er qaç saniyede bir yañarta. Er cevapnıñ astında qullanılğan tokenlerni ve tezlikni köresiñ; saniyede 3 tokenden aşağı olsa, daha kiçik model saylamağa ipucı çıqa. Sorular motorğa birer-birer kete.
- **İthal diyaloğından web saifeleri** — “Bir şeyler getir”de haber lentaları yerini web-grab'ğa berdi: adres yapıştır ve saifeni kitaphanende bir tam HTML yahut MHTML fayılı olaraq saqla. Lentalar yine oradadır, büklenip.
- **Web-grab brauzerinde üç tuğme** — “Papkağa saqla” metin nushasını kitaphanende saqlay, “Web saytı HTML'ini al” saifeni saqlay (MHTML içün Shift+bas), “PDF” onı PDF'ke bastıra. Linux'ta PDF sessiz işley; Windows ve macOS'ta baskı diyaloğı açıla ve “PDF olaraq saqla”nı saylaysıñ.
- **Saqlanğan saifeler qıdırıla** — `.mhtml` ve `.html` fayılları doğru arif kümesi ile indekslene, şuña köre saqlanğan saife er belge kibi tapıla. Saifeniñ hususiy adreslerde turğan parçaları asla alınmay ve bağlanmay.

## Tez başlañ

Onı qur (yahut portativ zipni al) ve yerli saifeni başlat. Süni zekâ vazifeleri içün ayrıca RAM'ıña sığğan modelinen Colibrì motorını çalıştır (onıñ belgelerine baq):

```bash
git clone https://github.com/chiuta/CartaColibri
cd CartaColibri
cargo build --release                       # Rust 1.90+, or use the portable zip
./target/release/cartacolibri serve         # then open http://127.0.0.1:8765/
coli web --model ~/colibri-models/<model>   # Colibrì engine, only for the AI tasks
```

Yahut komanda satırını qullan, denemek içün model kerekmey (`--mock` oflayn zapasıy variantıdır):

```bash
cartacolibri add ~/Documents
cartacolibri search "contract*" --ext pdf,docx
cartacolibri group set Contracts ~/Documents/contracts
cartacolibri synthesize "payment terms" --group Contracts --save --mock
cartacolibri grab https://example.org/article      # web-grab (command line)
cartacolibri-browser https://example.org           # web-grab (browser)
```

## Daha çoq komanda

| Komanda | Ne yapa |
|---|---|
| `start [--folder F] [--port N] [--no-open] [--no-serve]` | Yol köstergenli başlanğıç: papka sayla, indeksle, web saifeni aç. |
| `doctor` | Motornı, OCR'nı, PDF aletlerini, diskni ve portnı teşkere ve er mesele içün tam tüzetmeni bastıra. |
| `add FOLDER`, `remove FOLDER`, `folders`, `index [FOLDER]`, `problems` | Papkanı qayd et yahut unut (fayıllarğa asla tiyilmey), papkalarnı sırala, qayta indeksle ve oqulıp olmağan fayıllarnı sırala. |
| `watch [--interval S]` | İndeksni zamanında tuta: papkalarnı er S saniyede qayta taray. |
| `search QUERY [--ext pdf,txt] [--min-kb N] [--max-kb N] [--path P] [--group G] [--mode bm25\|semantic\|hybrid] [--json]` | Kitaphanede qıdıra. Sözler, "ibareler", prefiks*, AND/OR/NOT, ve süzgüçler tâ sualniñ ichinde: `ext:pdf` `path:contracts` `size:>1mb` `after:2025-01` `before:2025-06-30` `re:INV-\d+`. |
| `list [--group G] [--json]`, `group set/list/show/rm/from-search` | Belgelerni sırala; toparlar qıdıra yahut aqqında sora bilgen belgelerniñ adlı toplamlarıdır. |
| `summarize`, `extract`, `synthesize` (same options as `task`, with `--fields`) | Üç asıl vazife içün qısqa yollar: er belgeni qısqart, sahalarnı çıqar, yahut birqaçını bir cevapqa birleştir. |
| `grab URL`, `bookmarklet` | Web saifeni kitaphanege saqlay (HTML, MHTML yahut PDF); bookmarklet onı er brauzerden yapa. |
| `serve [--port N] [--url ENGINE]` | Web saifeni bu kompyuterde başlata (http://127.0.0.1:PORT). |
| `completions bash\|zsh\|fish\|powershell`, `import-json FILE` | Qabuqıñ içün tab-tamamlav skriptini bastıra; JSON olaraq eksport etilgen etiketlerni, yıldızlarnı, notlarnı ve toparlarnı qayta ithal ete. |
| `task NAME [request] --group G \| --tag T \| --query Q [--mock] [--verify] [--lang xx] [--save md\|html\|txt]` | 14 vazife (compare, timeline, glossary, outline, actions, faq, flashcards, quiz, translate, explain, contradictions, summarize, extract, synthesize); `--verify` metinniñ `[S#]`ini desteklemegen cümlelerni işaretley |
| `chat [--group G] [--since DATE] [--until DATE] [--lang xx] [--fallback]` | kitaphanende çoq adımlı suallar; cevaplar keltirilgen, yahut “belgelerinde tapılmadı” dep ayta |
| `tag add/rm/list/show`, `star [--off]`, `note` | öz teşkilâtıñ, qayta indekslemeden keçe saqlana |
| `saved add/list/run/rm` | saqlanğan qıdıruvlar / aqıllı toplamlar |
| `recent`, `related PATH` | yaqında açqanıñ; benzer belgeler |
| `export [--saved NAME] --format md\|csv\|json\|zip` | toparnı, etiketni yahut saqlanğan qıdıruvnı keltirmelerinen paylaş |
| `backup OUT [--index]`, `backup-check ZIP`, `restore ZIP` | kontrol cemlerinen bir fayıllı yedek; onı teşker; onı qaytar |
| `verify [--repair]` | indeksni teşker; `--repair` ile onı fayıllarıñdan qayta qur |
| `stats`, `timeline` | kitaphanen aqqında sanlar; aylar boyunca belgeler |
| `import PATH` | yer imleri `.html`, Obsidian papkası, `.bib`, Pocket/Raindrop `.csv`, Evernote `.enex` |
| `feeds add/list/rm/poll`, `feeds opml-import/opml-export` | RSS/Atom abuneleri not olaraq saqlana |
| `webwatch`, `history` | farqnen közetilgen web saifeler; isteñe köre açılğan gezinti tarihı |
| `forget PATH… \| --list \| --undo PATH…` | Fayıllarnı kitaphanedan ebediyen çıqara (web saifedeki “Saylanğanını sil” kibi): fayıllarnıñ özüne asla tiyilmey ve qayta indeksleme olarnı qaytarmay. `--list` olarnı köstere, `--undo` olarnı yañıdan qabul ete. |
| `providers [--json]` | Bağlay bilgen sohbet hızmetlerini (Ollama, LM Studio, openset-llm, Locally Uncensored, Mistral, OpenAI, Gemini, Cohere, NVIDIA, Claude, Meta) ve qaysısınıñ azır olğanını sırala. Birini `chat`, `task`, `summarize`… üzerinde `--provider NAME[:MODEL]` ile qullan; bulut olğanlarına ayrıca `--allow-cloud` ve açar kerek, çünki passajlarıñ olarğa yiberile. |
| `versus "QUESTION" [--providers mock,colibri,ollama:llama3.2,mistral:MODEL…] [--group G] [--lang xx] [--allow-cloud] [--json]` | Bir qaç modelge aynı passajlar üzerinden aynı sualni bere ve olarnı qıyasla: vaqıt, uzunlıq, keltirmeler ve ne qadar keltirme desteksiz körüngeni, soñra er cevap. |
| `digest NAME [--every MIN] [--out FILE.md] [--summarize] [--all] [--mail-to ADDR [--sendmail]]` | Saqlanğan qıdıruvnı yañıdan çalıştıra ve keçken seferden berli yañı olğan belgelerni ğana bildire; tekrarlay, fayılğa ilâve ete, yerli süni zekâñnen qısqarta, yahut outbox papkasında e-poçta fayılını saqlay. |
| `entities [--kind email\|url\|money\|date\|phone] [--group G] [--json]` | Belgeleriñ añğan er e-poçta, bağlantı, para miqdarı, tarih ve telefon nomeri, kelgen belgelerinen birlikte. |
| `compare A B [--json]` | Eki belgeni cümleme-cümle qıyasla: ne qadar benzegenini ve yalñız birinde neniñ olğanını (A ve B yollar yahut olarnıñ soñları). |
| `conflicts [--group G] [--json]` | Farqlı belgelerdeki bir sanından yahut tarihinden (500 ve 550) başqa razı kelgen cümle çiftleri: teşkerilecek namzetler, hükümler degil. |
| `dupes [--group G] [--min 0.6] [--json]` | Bir-birinin nushası yahut yaqın nushası olğan belgelerni taba (eksportlar, taslaqlar, eki kere saqlanğan aynı fayıl), ne qadar benzegenini ve kiçiginiñ ne qadarınıñ digeriniñ ichinde olğanını kösterip. |
| `chronology [--group G] [--limit N] [--json]` | Kitaphanedeki er tarihli cümle vaqıt tertibinde, kelgen belgesinen birlikte (tarihler 2025-03-12, 12.03.2025 yahut 12/03/2025 kibi, ögde kün; yahut 8 tilniñ er birinde ay adı ile: 12 March 2025, 12 martie 2025). Aylıq belge sayısı `timeline`dir. |
| `embed [--embed-model M] [--batch 32] [--limit N] [--reset] [--mock] [--json]` | Mana qıdıruvını azırlay: yerli motorıñnıñ embedding modeli er passajnı kitaphanenıñ öz indeksinde saqlanğan vektorğa çevire. Artımlı (yalñız yañı yahut deñişken passajlar), qayta başlana bilgen (`--limit`), ve hiç bir şey makinañdan çıqmay. Soñra `search --mode semantic` yahut `--mode hybrid` (sözler ve mana birleşken) sualiñden başqa sözler qullanğan metinlerni taba. |
| `eval FILE [--modes bm25,semantic,hybrid] [--json]` | Qıdıruvnıñ kütkeniñni ne qadar yahşı tapqanını ölçe. FILE'da er satırda bir sual ve kütilgen fayıllar bar (`question<TAB>file1,file2`) yahut JSON'dır (`[{"q": "...", "expect": ["lease.txt"]}]`). Er rejim içün hit@1, hit@5, hit@10 ve MRR'ni, ve tapılmağan suallarnı bastıra. |
| `topics [--json]` | Belgelerni neden bahs etkenine köre toparlay (olarnıñ eñ hususiy sözlerine köre). |
| `dossier TERM [--json]` | Kitaphanenıñ bir ad yahut terminge aytqan er şeyi: er belgeden passajlar, ve olarda tapılğan tarihler ile miqdarlar. |
| `changes --since DATE [--json]` | Bir tarihten berli deñiştirilgen belgeler (YYYY, YYYY-MM yahut YYYY-MM-DD), eñ yañıları ilk. |
| `factcheck FILE\|- [--json]` | Metniñni kitaphane ile teşkere: er cümle desteklengen, qısmen, sanlar farqlı yahut tapılmağan dep işaretlene, eñ yahşı delilinen. |
| `mcp [--url ENGINE] [--mock]` | Stdio üzerinde MCP serveri, şuña köre diger süni zekâ ilovaları kitaphanende qıdıra, oquy, sora, fakt teşkere ve dosyelerni qıdıra bile (yalñız oquv içün). |
| `exam [--n 40] [--group G] [--modes bm25,semantic,hybrid] [--answers N] [--json]` | Kitaphaneniñ öz imtianı: belgeleriñniñ cümlelerinden yasalğan sualler er qıdıruv usulına 1-den 10-ğa qadar baa ve tevsiyelernen baa qoya. `--answers N` ayrıca sohbetke N sual bere ve cevaplarnıñ ne qadar yahşı dayanğanını bildire. |
| `gaps [--group G] [--json]` | Ne yetişmey, AI-sız: añılğan, amma olmağan belgeler, nomeralı fayıl adlarındaki boşluqlar, iç bir belgesi olmağan aylar. |
| `ladder "QUESTION" [--small NAME:MODEL]… [--min 60] [--group G] [--lang xx] [--receipt FILE] [--json]` | Tek kerek olğanı qadar yuqarı köterilgen cevaplar: evelâ oflayn, modelsiz, soñra `--small` modelleri, soñra esas model; angi basamaqnıñ cevap bergenini ayta. |
| `night status`, `night run [--max N] [--minutes M] [--quick]`, `night show PATH`, `night ask "QUESTION"` | Gece nevbeti: er yañı belge içün bir kartoçka (hulâsa, o cevap bergen sualler, tarihlar, meblâğlar, kontaktlar); `night ask` kartoçkalardan derhal, modelsiz cevap bere. |
| `receipt make "QUESTION" [--out FILE]`, `receipt check FILE [--root DIR] [--json]` | Kvitantsiyada sual, ketirilgen passajlar ve er menba fayılınıñ SHA-256 nezaret cemi bar; `receipt check` onı AI-sız ve kitaphanesiz teşkere. O imza degil. |
| `standing add NAME "QUESTION"`, `standing list`, `standing rm NAME`, `standing run [NAME] [--every MIN] [--json]` | Daimiy sualler: `run` olarğa kene cevap bere ve tek cevapta ne deñişkenini bildire. |
| `devil "STATEMENT" [--group G] [--json]` | Şeytannıñ advokatı: iddianı ne destekley ve oña ne qarşı çıqa (başqa sayı, inkâr), er taraftaki mustaqil belgelernen. Modelsiz; üküm degil. |
| `xsearch "QUESTION" [--langs hu,de] [--tr "hu: …; de: …"] [--gloss] [--group G] [--json]` | Bir tilde sora, episinde tap: sual belgeleriñniñ er tilinde qıdırıla, motorıñ yahut özüñ tercime etesiñ (`--tr`); `--gloss` tapılğan passajlarnı tercime ete. |
| `locate PATH "PASSAGE" [--json]` | Passaj saifeniñ neresinde tura: saife ve er satırğa bir törtköşe. Resimlerge tesseract kerek, metin qatlamı olğan PDF fayıllarına poppler kerek. |
| `hand correct WRONG RIGHT [--hand NAME]`, `hand assign PATH NAME`, `hand forget WRONG`, `hand list`, `hand reread PATH` | El yazısı profilleri: tüzetilgen söz aynı yazğan kişiniñ soñraki saifeleri içün qullanıla; `reread` belgeni kelecek `index` vaqtında kene oquta. |
| `trail PATH [--json]` | Belgeniñ yipi: o nasıl keldi ve o vaqıttan berli onıñnen ne oldı; çıqarılğan adımlar tahmin olaraq işaretlene. |
| `lend serve [--port 8766] [--bind 127.0.0.1]`, `lend token`, `lend pending`, `lend approve ID [--only 1,3]`, `lend deny ID` | Şebekeñdeki başqa bir CartaColibri-ge kitaphaneñden soramağa imkân bere; tek sen tasdıqlağan passajlar berile, iç bir vaqıt fayıl yahut papka yolu degil. Adiy HTTP: onı işanğan şebekeñde qullan. |
| `borrow URL "QUESTION" --token TOKEN [--wait 120] [--json]` | Başqa bir CartaColibri kitaphanesine sual bere ve onıñ saibi tasdıqlağan passajlarnı bekley. |

## Er şey nasıl bir-birine bağlı

Qat 0 — papkaların (yalñız oquv) → RAG-fetch — indeks, qıdıruv, topar → RAG-CARTA — Colibrì motorı vasıtasınen süni zekâ vazifeleri.

## Sıq berilgen sualler

**“Yerli” ne demek?**  
Er şey öz kompyuterinde çalışa: saife, qıdıruv indeksi ve süni zekâ modeli. Şebeke kabeli çıqarılğanda da işley. Yalñız eki istisna bar: sen sorağan web saifelerini alğan web-grab ve tek sen istegende çalışqan, ihtiyariy yañı versiya teşkerüvi (`cartacolibri doctor --check-update`).

**Malümatım bir yerge yiberilemi?**  
Yoq. Bulut yoq, hesap yoq, telemetriya yoq ve analitika yoq. Makinañdan çıqqan yalñız trafik seniñ açıqça sorağan şeyiñdir: meselâ, web-grab alğan web saifeleri ya da `cartacolibri doctor --check-update` ile yañı versiyanı qıdırmaq içün api.github.com'ğa (o IP adresiñni köre) yiberilgen soratuv. Tafsilâtı “Hususiylik ve emniyet”te.

**Colibrì çalışmay. Yine de qullana bilemenmi?**  
Eyi. Kitaphane ve qıdıruv ögünden model talap etmey. Qısqartuv, çıqaruv ve sintez içün **Oflayn rejim (model yoq)** (komanda satırında `--mock`) işaretle: fayıllarıñdan qurulğan sade cevap alırsıñ, keltirmelerinen, amma aqiqiy süni zekâ ifadesi olmadan. Aqiqiy cevaplar içün Colibrì motorını başlat.

**Colibrì ne ve ona muhtacmenmi?**  
[Colibrì](https://github.com/JustVugg/colibri) til modelini çalıştırğan ayrı yerli motordır. Ona yalñız süni zekâ cevapları içün muhtacsıñ. Fayılı serbest RAM'ıñdan kiçik olğan modelni sayla ve kiçikten başla. Colibrì'niñ öz belgelerine baq.

**Qaysı fayıllarnı oquy bile?**  
Metin ve notlar (txt, md, rst, log, csv, json, yaml, html, rtf), PDF, Word, OpenDocument, PowerPoint ve Excel fayılları (docx, odt, pptx, xlsx), epub, ve OCR açıq olsa, resimler ve taranğan PDF'ler. Ayrıca e-poçta (eml, mbox), taqvimler ve kontaktlar (ics, vcf), zip, tar ve tar.gz arhivleri, OpenDocument cedvelleri ve slaydları (ods, odp), ve eski doc, xls ve ppt fayılları antiword, catdoc yahut LibreOffice qurulğan olsa.

**Belgelerniñ taramaları ve fotoğrafları nasıl?**  
OCR'nı aç (`--ocr`, yahut `CARTACOLIBRI_OCR=1`). Bunıñ içün kompyuterinde `tesseract` qurulğan olmalı, taranğan PDF'ler içün ayrıca `pdftoppm`. Tesseract yoq olsa, saife saña ayta.

**Nasıl yañartam?**  
Portativ versiya: yañı zipni yükle ve aç. Menbadan: `git pull`, soñra `cargo build --release`. `~/.cartacolibri`deki verileriñ yerinde qala, ve indeks öz-özünden, yalñız deñişkeni içün yañara.

**Er şeyni nasıl çıqararam?**  
Programma papkasını sil, soñra `~/.cartacolibri` hal papkasını (yahut `CARTACOLIBRI_HOME` kösterken yerni) sil. Bu qadar: öz belgelerine hiç tiyilmedi.

**Windows yahut macOS'ta bir hususiy şey barmı?**  
Portativ zip ekisi içün de bar, amma Linux eñ yahşı sınalğan sistemadır. Web-grab brauzeri CI'da Windows ve macOS içün derlene ve orada asla elinen çalıştırılmadı. Windows içün WebView2 runtime kerek. Sistemañ yüklengen programmanı açmanı tasdıqlamağa sorasa, yalñız onı projeniñ saifesinden alğan olsañ tasdıqla.

**O sabit mi?**  
0.2.0 ilk sabit neşirdir: özek işleydir ve sınalgandır, GitHub'taki özbaşına teşkerüvler de Linux, Windows ve macOS'ta keçe. web-grab tarayıcısı Windows'ta ve macOS'ta daha bir kere de qolnen çalıştırılmadı. Bazı pürüzlerni bekle ve olarnı bizge haber ber.

**Yalñız sözlerge degil, manağa köre de qıdıra bilemi?**  
Eyi, istege köre. `cartacolibri embed` komandasını bir kere çalıştır: yerli motorıñnıñ embedding modeli er passajnı sanlarğa çevire, olar öz indeks fayılında saqlana (soñra yalñız yañı yahut deñişken passajlar qayta yapıla). Soñra `search --mode hybrid` (yahut `semantic`) metin sualiñden başqa sözler qullansa da, onı tapa. Motorda embedding modeli kerek (Ollama içün: `ollama pull nomic-embed-text`). Olmasa, söz qıdıruvı evelkisi kibi tam işley. `cartacolibri eval` er rejimniñ kütkeniñni ne qadar yahşı tapqanını ölçe.

**Ne yapa bilmey?**  
Onda özbaşına areket etken ajanlar, web izlevi, qullanıcı hesapları, telefon ilovesi ve kompyuterler arasında eşleştirme yoq. Söz izlevi tamamen doğrudır, amma añlayış vasıtaları (çatışmalar, ikilemeler, hronologiya, adlar ve sayılar) añlayışqa degil, söz ve sayı qaidelerine dayanır: olar teşkerilmesi kerek şeylerni köstere, hüküm bermeyler. Cevaplar yerli çalıştırğan modelinen ayni qadar yahşıdır. 8 tercime ana tilinde laf etkenler tarafından teşkerilmedi ve proyekt yaştır. .msg ve .pst formatındaki poçta oqulmay (onı .eml yaki .mbox olaraq çıqar), audio ve video metinge çevrilmey.

**Etiketler, yıldızlar ve notlar qayta indekslemeden nasıl qurtula?**  
Olar qıdıruv indeksinde saqlanmay. Olar `<home>` papkañdaki öz kiçik fayılında, `organize.json`'da yaşay, er belgeniñ yoluna bağlı olaraq. Şuña köre **İndeksni yañart**, tam qayta indeksleme ve hatta **Teşker/Tüzet** (indeksni qayta quray) olarğa tiymey. Fayılnıñ adını deñiştirseñ yahut taşısañ, o yañı belge sayıla, şuña köre etiketler eski yolda qala.

**Nasıl yedek alam ve qaytaram?**  
**İstatistika**nı aç ve **Yedekni yükle**'ge bas (indeksni de qoşmaq içün qutuçıqnı işaretle), yahut `cartacolibri backup my.zip` çalıştır. Bu kontrol cemleri olğan bir zip, etiketleriñni, notlarıñnı, toparlarıñnı, saqlanğan qıdıruvlarıñnı ve ithal etilgen notlarıñnı ihtiva ete, asıl belgeleriñni asla. `cartacolibri backup-check my.zip` onı sına, ve `cartacolibri restore my.zip` er şeyni yerine qoya. Zipni bu kompyuterden başqa bir yerde sakla.

**Yer imlerini, Obsidian'nı yahut Zotero'nı nasıl ithal etem?**  
Kitaphanede **Bir şeyler getir**'ge bas yahut `cartacolibri import PATH` çalıştır. O brauzer yer imleri eksportını (`.html`), Obsidian vault papkasını, Zotero/BibTeX `.bib` fayılını, Pocket yahut Raindrop `.csv` fayıllarını ve Evernote `.enex` eksportlarını añlay. Er element kitaphanende qıdıra, etiketley ve keltire bilgen kiçik nota ola. Asıl nushalarıñ yalñız oqula.

**Lentalar nasıl işley?**  
**Bir şeyler getir → Haber lentaları**'nda RSS yahut Atom adresini yapıştır ve **Abune ol**'ğa bas. **Şimdi teşker**'ge bastığıñda (yahut `cartacolibri feeds poll` çalıştırğanda), yañı elementler not olaraq saqlana ve indekslene, şuña köre olarnı qıdıra ve olar aqqında sora bilesiñ. Fonda öz-özünden hiç bir şey çalışmay. Abuneleriñni OPML olaraq ithal ve eksport ete bilesiñ.

**“Keltirmelerni teşker” ne yapa?**  
Süni zekâ cevap bergen soñ, CartaColibri er cümleni qayta oquy. Cümlede `[S#]` keltirmesi olmasa yahut keltirilgen menba cümle aytqanını aqiqaten ihtiva etmese, o `[unsupported]` dep işaretlene. Bu tez emniyet ağıdır, kafalet degil: ehemiyetli er şey içün yine de menbanı aç.

**Web saife neden ret etildi?**  
web-grab yalñız ictimaiy saifelerni ala. Öz makinañdaki yahut hususiy şebekedeki adresler (`localhost`, `192.168.x.x`, `10.x.x.x` ve oşaşları) ret etile, şuña köre web saife onı iç hızmetleriñni oqumağa asla aldata bilmey. Bunı aqiqaten istesen, meselâ öz intranetiñ içün, CartaColibri'ni `CARTACOLIBRI_GRAB_LOCAL=1` ile başlat.

## Bir şey yañlış ketkende

Evel `cartacolibri doctor`nı dene: o sazlamañnı teşkere ve neni tüzetmek kerekligini ayta.

| Alâmet | Ehtimal sebep | Ne yapmalı |
|---|---|---|
| `cartacolibri: command not found` | Programmanıñ papkası PATH'ıñda yoq. | Onı tam yolı ile çalıştır, meselâ `./target/release/cartacolibri`, yahut portativ zipten başlatıcını qullan. |
| Saife `http://127.0.0.1:8765/`'de açılmay | Yerli saife çalışmay, yahut port band. | `cartacolibri start` çalıştır. Port band olsa, `cartacolibri serve --port 8766` çalıştır ve o adresni aç. |
| Neniñ yañlış olğanını bilmeysiñ | Sazlamada bir şey yoq. | `cartacolibri doctor` çalıştır: o sazlamanı teşkere ve neni tüzetmek kerekligini ayta. |
| Süni zekâ vazifeleri Colibrì'ge yetişe bilmegenini ayta | Colibrì motorı çalışmay, yahut başqa adreste diñley (adetiy `http://127.0.0.1:8000`). | Onı başlat (`coli web --model ~/colibri-models/<model>`), yahut adresini `--url` ile ber. Bu aralıqta **Oflayn rejim (model yoq)**ni işaretle. |
| Yañı fayıllar qıdıruvda körünmey | İndeks olarnı daha körmedi. | **İndeksni yañart**'qa bas, yahut `cartacolibri index` çalıştır. `cartacolibri watch` onı avtomatik zamanında tuta. |
| Bazı fayıllar “Atlanğan fayıllar” altında sıralana | Olar bozuq, qorçalanğan, desteklenmegen yahut taramalar. | Sebebini körmek içün `cartacolibri problems` çalıştır. Taramalar içün OCR'nı aç. |
| Taramalar ve resimler metin bermey | OCR qapalı, yahut `tesseract` qurulmağan. | `tesseract` (ve PDF'ler içün `pdftoppm`) qur ve `--ocr` ekle, yahut `CARTACOLIBRI_OCR=1` qoy. |
| Cevap TAPILMADI deye | Saylanğan fayıllarda o yoq. Bu qasıtlı: o asla tahmin etmey. | Doğru toparnıñ saylanğanını teşkere, sualni başqa türlü ifade et, yahut yoq fayıllarnı toparğa ekle. |
| Web-grab brauzeri açılmay | Sistema komponenti yoq. | Linux: `libwebkit2gtk-4.1` qur. Windows: WebView2 runtime qur. Bu aralıqta `cartacolibri grab URL` onsız işley. |
| Öz skriptiñ `403 missing X-Colibri-UI header` ala | Bu emniyet teşkerüvidir, hata degil. | `/carta/*`'ğa er çağırışnen `X-Colibri-UI: 1` başlığını yiber. |
| İndeks bozuq körüne: tuhaf neticeler, yoq fayıllar, malümat bazası aqqında hata | İndeks fayılı zarar kördi (meselâ çöküv yahut toldurğan disk sebebinden), yahut papkaların ile uyğunsız oldı. | **İstatistika**nı aç, **İndeksni teşker**'ge ve soñra **İndeksni tüzet**'ke bas, yahut `cartacolibri verify --repair` çalıştır. O indeksni fayıllarıñdan qayta quray; etiketleriñ, notlarıñ ve toparlarıñ saqlana. |
| Fayıl “pek yavaş” olğanı içün atlandı | Onı oqumaq vaqıt sıñırından (adetiy 120 saniye) uzunğa çekti, ekseriyetle büyük yahut bozuq PDF yahut pek büyük tarama. | Sıñırnı köter, meselâ `CARTACOLIBRI_EXTRACT_TIMEOUT=600`, soñra **İndeksni yañart**. Yahut fayılnı böl / qayta export et. Sebep “Atlanğan fayıllar” astında kösterile. |
| “AI engine not running … (404)” | Adres motor olmağan bir şeyge işaret ete, yahut hiç bir model yüklenmegen. | ⚙'nı aç, “Motornı tap”qa bas ve sıralanğan adresni sayla; `…:8000` de, `…:8000/v1` de işley. Colibri Companion'da modelniñ yüklengenine emin ol. |

## Sade sözlerlen luğat

- **İndeks** — Fayıllarıñ ichindeki sözlerniñ kataloğı; qıdıruvlar er şeyni qayta oqumaq yerine bir közni qırpuv alsın dep saqlana.
- **RAG** — “Retrieval-augmented generation”: evel fayıllarıñda alâqalı passajlarnı tap, soñra süni zekâ yalñız olardan qullanıp cevap bersin.
- **Keltirme [S1]** — Cevaptaki [S1] yahut [S2] kibi bir işaret. O cümleniñ qaysı menba fayıldan kelgenini köstere, şuña köre onı teşkere bilesiñ.
- **Topar** — Qıdıra yahut ayqaç kere soray bilgen fayıllarnıñ adlı cedveli (bir proje, bir mevzu).
- **Geytvey** — CartaColibri'niñ Colibrì motorı ile sözleşken kiçik web adresi (adetiy: `http://127.0.0.1:8000`).
- **Anlıq nusha** — Web-grab ile er saqlağanıñda yapılğan web saifeniñ saqlanğan HTML nushası, şuña köre o künde ne yazılğanını saqlarsıñ.
- **Közet** — Eki şey: `cartacolibri watch` indeksiñni zamanında tuta, ve `cartacolibri webwatch` taqip etkeniñ saifelerni qayta ala ve ne deñişkenini köstere.

## Hususiylik ve emniyet

- **Er şey qayda saqlana.** CartaColibri'niñ yazğan er şeyi bir papkada, `<home>`'da yaşay: adetiy `~/.cartacolibri`, yahut `CARTACOLIBRI_HOME`'daki papka. İçinde: `index.sqlite` (qıdıruv indeksi), `groups.json`, `library/uploads/` (yüklegen fayıllarıñ), `outputs/` (saqlamağa saylağan neticeleriñ), `snapshots/` ve `web.json` (saqlanğan web saifeler), `highlights.json`, `watch.json`, `settings.json` ve `clip.token` (bookmarklet içün bir sır: onı paylaşma).
- **Asıl nushalarıñ yalñız oquv içün.** CartaColibri belgelerini oquy ve olarnı asla deñiştirmey, taşımay yahut silmey.
- **Saife yalñız yerli.** Server yalñız `127.0.0.1`'de diñley, şuña köre şebekeñdeki diger kompyuterler oña yetişe bilmey. O ayrıca adresi yahut menbası yerli olmağan talaplarnı ret ete.
- **`X-Colibri-UI` başlığı.** Saifeniñ öz serverine yapqan er çağırış bu başlıqnı taşıy. Başqa sekmede açqan web saife onı ekley bilmey, şuña köre brauzeriñniñ arqañdan yerli ilovağa tiymesini sağlay bilmey.
- **`127.0.0.1`'den sen sorağanıñdan başqa hiç bir şey çıqmay.** Telemetriya yoq, analitika yoq, bulut yoq. web-grab yalñız oña bergen adreslerni (ve közetmege saylağan saifelerni) ala, `cartacolibri doctor --check-update` ise versiyalar cedvelini api.github.com'dan yalñız sen onı çalıştırğanda soray. Tanıtuv saytı da başqa serverlerden hiç bir şey yüklemey.
- **Tarih adetiy olaraq qapalı.** Web-grab brauzeriniñ tarihı yalñız onı açsañ (`cartacolibri history on`) bar, diskiñde qala, ve `cartacolibri history clear` onı sile.

## Dürüst vaziyet

CartaColibri **0.2** versiyasında (ilk sabit neşir): işley, amma bazı pürüzlerni bekle ve ehemmiyetli er şeyniñ yedek nusqasını al. Linux eñ yahşı sınalğan platformadır: web-grab tarayıcısı orada CI'da kendi kendini sınay. **Windows ve macOS**'ta tarayıcı CI'da derlene, amma **hiç qolnen çalıştırılmadı**. GitHub'taki özbaşına teşkerüvler (CI) Linux, Windows ve macOS'ta keçe. Vesiqaların er alda emniyettedir, çünki olar yalıñız oqulalar. Linux, Windows ve macOS içün taşınır yüklemeler GitHub **Releases** saifesindedir.

## Emniyet

Zayıflıq tapqan olsañ? Bildirmeñni [SECURITY.md](../../SECURITY.md)'te tasvirlengeni kibi hususiy olaraq yap; evel ictimaiy mesele açma. Serverniñ özünü nasıl qorağanı (yalñız loopback, `X-Colibri-UI` başlığı, web-grab'ta hususiy adresler yoq, yalñız oquv içün asıl nushalar) [docs/threat-model.md](../threat-model.md)'de yazılğandır.

## Lisenziya ve minnetdarlıqlar

CartaColibri **Apache-2.0 lisenziyası** altında çıqarıla. O clean-room Rust tatbiqatıdır: [Colibrì](https://github.com/JustVugg/colibri) motorı (JustVugg, Apache-2.0) ile yalñız onıñ açıq HTTP geytvey'i vasıtasınen sözleşe ve onıñ kodundan hiç birini ihtiva etmey. İndeks ve qıdıruv qatı DocFetcher'niñ açıq qullanma kitabında tasvirlengen davranışnı taqip ete; DocFetcher kodu qullanılmay. Web-grab brauzeri operatsion sistemanıñ öz webview'ı üzerine qurulğan ve Falkon kodunı ihtiva etmey.

**Alexandru-Ionuț Chiuță** · **Alexandru Dumbrava** (ortaq müellif)

## Daha çoq

[Tam belgeler](../cartacolibri.md) · [Colibrì motorı](https://github.com/JustVugg/colibri) · [Qatqı](../../CONTRIBUTING.md) · [📄 Resimli PDF qullanma](CartaColibri-Tutorial.crh.pdf)

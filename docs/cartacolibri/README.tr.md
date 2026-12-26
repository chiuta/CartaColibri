<p align="center"><img src="../../assets/cartacolibri-logo.png" width="320" alt="CartaColibri — Local AI Library"></p>

<p align="center"><b>Belgelerin, aranabilir ve açıklanmış — %100 yerel.</b></p>

<p align="center"><a href="README.en.md">English</a> · <a href="README.ro.md">Română</a> · <a href="README.fr.md">Français</a> · <a href="README.it.md">Italiano</a> · <a href="README.es.md">Español</a> · <a href="README.pt.md">Português</a> · <a href="README.de.md">Deutsch</a> · <a href="README.hu.md">Magyar</a> · <a href="README.uk.md">Українська</a> · <b>Türkçe</b> · <a href="README.crh.md">Qırımtatarca</a> · <a href="README.ru.md">Русский</a> · <a href="README.sr.md">Српски</a> · <a href="README.sk.md">Slovenčina</a> · <a href="README.bg.md">Български</a> · <a href="README.hr.md">Hrvatski</a> · <a href="README.el.md">Ελληνικά</a> · <a href="README.yi.md">ייִדיש</a> · <a href="README.cs.md">Čeština</a> · <a href="README.pl.md">Polski</a> · <a href="README.hy.md">Հայերեն</a> · <a href="README.rue.md">Русиньскый</a> · <a href="README.sq.md">Shqip</a> · <a href="README.mk.md">Македонски</a> · <a href="README.rmy.md">Romani (Vlax)</a> · <a href="README.eo.md">Esperanto</a> · <a href="README.la.md">Latina</a></p>

CartaColibri, Colibrì motoru üzerine kurulu yerel bir yapay zekâ kitaplığıdır. Seçtiğin klasörleri dizinler, onlarda göz açıp kapayıncaya kadar arama yapmanı sağlar, ardından yerel bir dil modelinden dosya gruplarını özetlemesini, onlardan veri çıkarmasını ya da sentezlemesini ister — her zaman kaynak dosyayı belirterek. Hiçbir şey bilgisayarından çıkmaz ve özgün dosyaların asla değiştirilmez.

## İlk 5 dakikan

Deneyim gerekmez. Üç adımda kendi dosyalarında arama yapmış ve onları özetlemiş olacaksın.

1. **Başlat.** Taşınabilir zip’i aç ve başlatıcıyı çalıştır ya da bir terminalde `cartacolibri start` yaz. Tarayıcın yerel sayfayı, `http://127.0.0.1:8765/` adresini gösterir.
2. **Bir klasör ekle.** Sayfada **Kitaplık**’ı aç, `~/Documents` gibi bir klasör yolu yaz ve **Klasör ekle**’ye tıkla. Büyük bir klasörün ilk dizinlenmesi birkaç dakika sürebilir. Dosyaların yalnızca okunur, asla değiştirilmez.
3. **Ara, sonra sor.** **RAG-fetch**’i aç, bir sözcük ara, birkaç dosya işaretle ve bir grup oluştur. Sonra **RAG-CARTA**’yı aç, **Özetle**’yi seç ve **Çalıştır**’a tıkla. Henüz yapay zekâ modeli kurulu değil mi? **Çevrimdışı kip (model yok)** kutusunu işaretle ve yine de dene.

Terminali mi seversin? Aynı üç adım:

```bash
cartacolibri start                 # step 1 - leave this window open (use a second one for the rest)
cartacolibri add ~/Documents       # step 2
cartacolibri group set Demo ~/Documents
cartacolibri summarize "main points" --group Demo --mock   # step 3 - --mock = no AI model needed
```

## Ne yapar

- **Kitaplık** — konumuyla birlikte her yerel belge; klasör ekle ya da kaldır, dosya yükle, görüntüle, istersen OCR metnini kaydet.
- **RAG-fetch** — DocFetcher tarzı artımlı tam metin dizini (sözcükler, “ifadeler”, önek*, AND/OR/NOT, tür, boyut, konuma göre filtreler) ve yeniden kullanılabilir dosya **grupları**.
- **RAG-CARTA** — bir grup üzerinde üç yerel görev: **özetle**, **çıkar** (tablo ya da JSON, tahmin yerine “BULUNAMADI”), **sentezle** (temalar, ortak noktalar, çelişkiler). Her yanıt [S1], [S2]… ile atıf yapar ve kaynaklarını listeler.
- **Tasarımdan gizli** — bulut yok, telemetri yok; özgün dosyalar yalnızca okunur. 27 dil: EN, RO, FR, IT, ES, PT, DE, HU, UK, TR, CRH, RU, SR, SK, BG, HR, EL, YI, CS, PL, HY, RUE, SQ, MK, RMY, EO, LA.
- **web-grab** — kitaplığını tanıyan, sekmeli küçük bir Rust tarayıcısı (clean-room): bir sayfa zaten kayıtlıysa (ve değiştiyse) rozet, gezinirken ilgili belgeler, tek tıkla kaydetme, bir sayfa hakkında — ya da açık tüm sekmeler genelinde — atıflı olarak yerel Colibrì’ne sorular. Diğer tarayıcıları bir komut ve bir yer imi betiği karşılar. Ayrıca: sayfayla birlikte saklanan 🖍 vurgular, nelerin değiştiğinin farkını gösteren 👁 izlenen sayfalar (`cartacolibri webwatch`), her kayıtta bir HTML anlık görüntüsü, isteğe bağlı aranabilir bir geçmiş (`cartacolibri history on`), sekmeler arasında 🗂📝📊 özetleme ya da çıkarma ve tüm kitaplığına soru sormak için adres çubuğunda `?question`.

## Güçlü özellikler

- **Find** — a live progress bar while indexing; “did you mean…?” for typos, with suggestion chips when nothing matches; duplicates listed, and a plain reason for every skipped file. Filtreleri doğrudan kutuya yaz (`ext:pdf`, `path:`, `size:>1mb`, `after:`/`before:` tarihleri, `re:` düzenli ifadeler), ilgili sözcükleri eklemek için **Akıllı arama**’yı işaretle ve her dosya türünün kaç sonucu olduğunu gör.
- **Düzenle** — her belgede etiketler, bir yıldız ve özel bir not; yeniden dizinlemeden sağ çıkarlar. İlgili belgeleri, son zamanlarda ve en sık açtıklarını gör ve aramaları akıllı koleksiyon olarak kaydet.
- **14 görev** — compare, timeline, glossary, outline, actions, FAQ, flashcards, quiz, translate, explain, contradictions, ayrıca summarize, extract ve synthesize. Kaynakların desteklemediği cümleleri işaretlemek için **atıfları doğrula**’yı işaretle ve yanıt dilini seç.
- **Chat** — ask follow-up questions across your whole library or one group. Answers cite their sources, or honestly say “not found in your documents” instead of guessing. Her yanıt bir **Dayanak** puanı gösterir ve kaynakların desteklemediği cümleleri ya da sayıları işaretler. Bellek olmasın diye “Her soru kendi başına”yı işaretle ya da belgeleri bir zaman aralığıyla sınırla.
- **Paylaş ve koru** — bir grubu, etiketi ya da aramayı atıflarla Markdown, CSV, JSON veya zip olarak dışa aktar; grafikli ve zaman çizelgeli bir İstatistikler görünümü; sağlama toplamlı tek dosyalık Yedek; dizin için Denetle/Onar.
- **İçeri aktar** — tarayıcı yer imlerini, bir Obsidian klasörünü, Zotero/BibTeX’i, Pocket/Raindrop CSV’sini ya da Evernote dışa aktarımlarını içeri aktar ve RSS/Atom akışlarını izle (OPML içeri ve dışarı): bunlar aranabilir notlara dönüşür. E-posta, takvim, altyazılar ve defterler de dizinlenir.
- **Kavrayış** — “Çelişkiler” (aynı cümle, farklı sayı ya da tarih), “Konu haritası” (baloncuklar), bir tarihten beri “Yenilikler”, 2 belgeyi “Karşılaştır”, “Adlar ve sayılar” (e-postalar, bağlantılar, tutarlar, tarihler, telefonlar), bir ad üzerine “Dosya” ve kitaplığına karşı “Metnimi doğrula”.
- **Otomatikleştir ve bağlan** — `digest` kayıtlı bir aramayı yeniden çalıştırır ve yalnızca yenileri bildirir (tekrarla, bir dosyaya ekle, özetle ya da bir e-posta dosyası kaydet); `mcp` diğer yapay zekâ uygulamalarının kitaplığında arama yapmasını, okumasını, sormasını, doğrulamasını ve dosyalara bakmasını sağlar, salt okunur.
- **Kopyalar ve tarihler** — “Yinelenenler” (kopya ya da kopyaya yakın belgeler, ne kadar benzedikleriyle) ve “Kronoloji” (tarihli her cümle zaman sırasıyla).
- **Diğer analizler** — kitaplık sınavı, eksik olanlar, yanıt merdiveni, gece vardiyası, makbuzlar, kalıcı sorular, şeytanın avukatı, tüm dillerde arama, el yazısı düzeltmeleri ve kitaplıklar arası ödünç verme; ayrıca her belgenin izi ve taramalardan alıntılanan pasajlar için “Sayfada göster”.

## 0.2.0-alpha.15’te yeni

- **Kitaplık sınavı** — CartaColibri artık kendi kendine not veriyor, senin belgelerin üzerinde. `cartacolibri exam` (ya da “Diğer analizler” → “Kitaplık sınavı”) kendi dosyalarındaki cümlelerden sorular üretir; böylece geri gelmesi gereken belge bilinir ve her arama modunun onu ne sıklıkla bulduğunu, 1 ile 10 arasında bir not ve önerilerle birlikte söyler. Aramayı ölçer; bir modelin ifadesinin doğru olup olmadığını yargılamaz.
- **Eksik olanlar** — `gaps`, hiçbir AI kullanmadan, kitaplığında olmayanları listeler: adı geçen ama bulunmayan belgeler (“Ek 3”, “nr. 412/2025”), numaralı dosya adlarındaki boşluklar (inv-101, inv-102, inv-104 → 103 eksik) ve normalde düzenli olan bir akışta hiç belgesi olmayan aylar.
- **Yanıt merdiveni** — Bir soru artık yalnızca gerektiği kadar yukarı tırmanıyor. `ladder` önce çevrimdışı, anında ve modelsiz yanıt verir; modele ancak bu yanıt soruyu karşılamadığında sorulur. Hangi basamağın yanıt verdiğini ve her birinin ne kadar sürdüğünü görürsün.
- **Gece vardiyası** — `night run`, bilgisayara ihtiyacın olmadığı sırada her yeni belge için bir kart hazırlar: bir özet, belgenin yanıtladığı sorular, tarihler, tutarlar ve kişiler. Gündüz `night ask` (ya da sayfadaki “Gece vardiyası”) kartlardan anında yanıt verir; yavaş model yalnızca kartların karşılamadığı şeyler için gerekir.
- **Yanıtlar için makbuzlar** — Her yanıt bir makbuz olarak kaydedilebilir: soru, alıntılanan pasajlar ve her kaynak dosyanın SHA-256 sağlama toplamı. `receipt check`, aynı dosyalara sahip olan herkese — AI olmadan ve kitaplık olmadan — dosyaların değişip değişmediğini ve her pasajın gerçekten dosyasında yer alıp almadığını söyler. Makbuz, bir yanıtın belirli dosyalara uyduğunu gösterir; imza değildir ve onu kimin hazırladığını kanıtlamaz.
- **Kalıcı sorular** — Bir arama değil, bir soru kaydet. `standing run`, yeni belgeler geldikten sonra soruyu yeniden yanıtlar ve yalnızca yanıtta neyin değiştiğini bildirir: yeni olan cümleler, artık olmayan cümleler ve kaynakları arasında yeni olan belgeler.
- **Şeytanın avukatı** — Bir ifade yaz; `devil` kitaplığında onu neyin desteklediğini ve neyin ona karşı çıktığını — aynı şey hakkında, farklı bir sayı ya da olumsuzlama içeren bir cümle — ve her tarafın kaç bağımsız belgesi olduğunu listeler. Hiçbir model kullanılmaz. Bu, okunacak yerlerin bir listesidir, bir hüküm değil.
- **Tek dilde sor, hepsinde bul** — `xsearch` sorunu kendi motorunla, belgelerinin yazıldığı dillere çevirir ve her sürümü arar; her sonuç onu hangi dilin bulduğunu söyler, pasajlar ise özgün dilinde kalır. Çevirileri kendin de yazabilirsin (`--tr`); böylece motor olmadan da çalışır.
- **Milimetresine kadar alıntılar** — Bir taramadan ya da fotoğraftan alıntılanan bir pasaj için “Sayfada göster”, görüntünün üzerine pasajın tam bulunduğu yere dikdörtgenler çizer; metin katmanı olan bir PDF için sayfayı verir. Komut satırında: `locate`. Görüntüler için tesseract, PDF dosyaları için poppler gerekir.
- **El yazın, düzeltmelerden öğrenilir** — El yazısıyla yazılmış bir sözcük yanlış okunduğunda bunu `hand correct WRONG RIGHT` ile (ya da “El yazısı düzeltmeleri” ile) kaydet. Doğru yazım, aynı yazarın sonraki sayfaları için modele verilir ve aynı yanlış okuma sonradan düzeltilir. Her yazarın kendi profili olabilir. Hiçbir şey eğitilmez ve hiçbir şey bilgisayardan çıkmaz.
- **Belgenin izi** — `trail PATH` (ya da görüntüleyicideki “Belgenin izi”), bir belgenin nasıl geldiğini ve o zamandan beri başına neler geldiğini gösterir: yüklendi, web’den kaydedildi, LegatorOCR üzerinden geldi, dizine eklendi, yeniden adlandırıldı, bir yanıtta alıntılandı. Yalnızca dosyanın yerinden ya da adından çıkarılan adımlar tahmin olarak işaretlenir.
- **Kitaplıklar arası ödünç verme** — `lend serve` ile ağındaki başka bir CartaColibri, `borrow` kullanarak kitaplığına bir soru yöneltebilir. Kitaplığın pasajları arar ve bunlar seni bekler; yalnızca onayladıkların teslim edilir — bir dosya adı ve metin, asla bir dosya ya da klasör yolu değil. Sen başlatana kadar kapalıdır, belirtecini gerektirir ve düz HTTP kullanır: onu güvendiğin bir ağda kullan.

## 0.2.0-alpha.3 – alpha.14 arasında yeni

- **Filtreler doğrudan arama kutusunda** — Sözcüklerinin yanına `ext:pdf`, `path:contracts`, `size:>1mb`, `after:2025-01`, `before:2025-06-30` ya da `re:INV-\d+` (bir düzenli ifade) yaz; sonuçlar daralır. Web sayfasında, komut satırında ve API üzerinden çalışırlar.
- **Akıllı arama** — “Akıllı arama” kutusunu işaretle; yerel yapay zekân birkaç eş anlamlı ve ilgili sözcük ekler (düz bir OR olarak, böylece tam eşleşmeler yine en üstte yer alır). Eklenen sözcükler kutunun altında gösterilir. Hiçbir motor çalışmıyorsa normal arama yapılır.
- **Tek soruluk sohbet** — “Her soru kendi başına” kutusunu işaretle; sohbet önceki soruları unutur: her yanıt yalnızca belgelerinden gelir ve kaynaklarıyla birlikte sunulur.
- **Diğer yapay zekâ uygulamaları için bir MCP sunucusu** — `cartacolibri mcp`, diğer yapay zekâ uygulamalarının Model Context Protocol üzerinden kitaplığında arama yapmasını, bir belgeyi okumasını ve onun hakkında soru sormasını sağlar. Salt okunurdur, bilgisayarında çalışır ve yalnızca aramanın döndürdüğü belgelere ulaşır.
- **Yeniliklerin özeti** — `cartacolibri digest NAME`, kayıtlı bir aramayı yeniden çalıştırır ve yalnızca son seferden beri ortaya çıkan belgeleri bildirir. Saatlik tekrar için `--every 60`, bir dosyaya eklemek için `--out report.md`, yerel yapay zekâdan kısa bir özet almak için `--summarize` ekle.
- **Bir yanıta ne kadar güveneceğini bil** — Artık her sohbet yanıtında bir “Dayanak” puanı görünür: her cümlenin ne kadarının atıf yaptığı kaynaklarda gerçekten bulunduğunu, tekrar kontrol edilmesi gereken cümleleri ve hiçbir kaynakta geçmeyen sayıları gösterir.
- **İki belgeyi karşılaştır; her ad ve sayıyı gör** — İki belgeyi işaretle ve “2’yi karşılaştır”a bas; iki sürüm arasında nelerin farklı olduğunu cümle cümle gör. “Adlar ve sayılar”, kitaplığındaki tüm e-postaları, bağlantıları, para tutarlarını, tarihleri ve telefon numaralarını, ayrıca nerede geçtiklerini listeler. Komut satırında: `compare` ve `entities`.
- **Çelişkileri yakala, konu haritasını gör, nelerin değiştiğini izle** — “Çelişkiler”, farklı belgelerde bir sayı ya da tarih dışında birbiriyle örtüşen cümleleri listeler (500 – 550). “Konu haritası” belgelerini ne hakkında olduklarına göre gruplar. “Yenilikler” bir tarihten beri nelerin değiştiğini listeler. Komut satırında: `conflicts`, `topics`, `changes --since`.
- **Kendi metnini kitaplığına karşı doğrula** — Bir taslağı “Metnimi doğrula” alanına yapıştır; her cümle, belgelerinden bulunan en iyi kanıtla birlikte desteklenen, kısmen desteklenen, sayıları farklı veya bulunamadı olarak işaretlenir. “Dosya”, kitaplığının bir ad ya da terim hakkında söylediği her şeyi tarihleri ve tutarlarıyla birlikte toplar. Diğer yapay zekâ uygulamaları ikisine de MCP sunucusu üzerinden ulaşır.
- **Bir zaman aralığı hakkında sor; özetleri e-posta dosyası olarak al** — Sohbette “… ile … arasındaki belgeler”i seç; yanıt yalnızca o dönemde değiştirilen belgelerden gelir (CLI: `chat --since --until`). Konu haritası artık tıklayabileceğin baloncuklardan oluşan bir resim. `digest --mail-to you@example.org` her raporu ayrıca giden kutusu klasörüne e-posta dosyası olarak kaydeder; bilgisayarının kendi posta programına teslim etmek için `--sendmail` ekle. Bunun dışında hiçbir şey bilgisayarından çıkmaz.
- **Bildiğin sohbet hizmetlerini bağla ve karşılaştır** — `cartacolibri providers` Ollama, LM Studio, openset-llm, Locally Uncensored, Mistral, OpenAI, Gemini, Cohere, NVIDIA, Claude ve Meta’yı listeler; `--provider NAME:MODEL` sohbette ve görevlerde birini kullanır, `versus` ise aynı pasajlar üzerinden aynı soruyu birkaç hizmete sorar. Bulut hizmetleri `--allow-cloud` ve bir anahtar gerektirir, çünkü pasajların onlara gönderilir.
- **Sohbet geçmişi ve web-grab tarayıcısına giden bir düğme** — Sohbetin altında artık geçmiş konuşmalarının bir listesi var: onlarda ara, birini okumak için aç ve kaldığın yerden devam et, birini ya da hepsini sil. Yalnızca tarayıcında saklanırlar. “İçeri aktar” bölümünde yeni bir düğme, web-grab tarayıcısını aynı kitaplıkta açar. Tüm geçmişi tek bir dosya olarak kaydedip geri de aktarabilirsin; bu, Colibri Companion’ın kullandığı açık biçimin aynısıdır ([docs/CHAT-HISTORY.tr.md](../CHAT-HISTORY.tr.md)).
- **LegatorOCR ile OCR, “Seçilenleri sil”, okunaklı atlama nedenleri** — Taramalar ve fotoğraflar artık Colibri Companion’ın kullandığı aynı program olan LegatorOCR ile okunabiliyor (tesseract hâlâ çalışıyor). Yeni bir “Seçilenleri sil” düğmesi, `cartacolibri forget` ve atlanan dosyaların yanındaki ✕ onları dosyalara dokunmadan kitaplıktan kalıcı olarak çıkarır. Bir dosyanın atlanma nedenleri artık senin dilinde görünüyor ve 80 MB boyut sınırı CARTACOLIBRI_MAX_FILE_MB ile yükseltilebiliyor.
- **Kopyaları bul ve kitaplığını bir zaman çizelgesi olarak oku** — “Yinelenenler”, birbirinin kopyası ya da kopyaya yakın belgeleri, ne kadar benzediklerini göstererek listeler. “Kronoloji”, kitaplığındaki tarihli her cümleyi, geldiği belgeyle birlikte zaman sırasına koyar. Komut satırında: `dupes`, `chronology`.
- **Anlama göre ara, aramanı ölç, daha fazla biçim** — `embed`, yerel motorunun gömme modeliyle anlam aramasını hazırlar; ardından `search --mode hybrid` sorunda geçenlerden başka sözcükler kullanan metinleri bulur, `eval` ise her kipin beklediğini ne kadar iyi bulduğunu ölçer. Yeni biçimler: tar ve tar.gz, OpenDocument tabloları ve sunumları, makro etkin Office dosyaları ve antiword, catdoc ya da LibreOffice üzerinden eski doc, xls ve ppt. Tüm kitaplık araçları (adlar ve sayılar, kopyalar, çelişkiler, konular) 20.000 belgede dakikalardan bir saniyenin altına indi ve filtreler artık tüm kitaplığı görüyor.
- **Doğruyu söyleyen düğmeler ve artık 10 dakikalık kesinti yok** — “web-grab tarayıcısını aç” artık tarayıcının gerçekten açıldığını denetliyor; açılmadıysa verdiği nedeni gösteriyor. OCR seçeneklerinin yanındaki yeni “LegatorOCR’yi aç” düğmesi LegatorOCR penceresini açar. Uzun bir görev ya da sohbet (büyük bir grupta büyük bir model dakikalarca sürebilir) artık 10 dakika sonra sayfa tarafından “İşlem iptal edildi” iletisiyle durdurulmuyor: yalnızca motorun kendi sınırı geçerli ve bir sayaç ne kadar süredir çalıştığını gösteriyor.
- **LegatorOCR yolunu buluyor ve geniş taramaları bütün okuyor** — CartaColibri artık LegatorOCR’yi kendi yanında, bir `App` klasöründe ve açılmış bir indirmenin klasörlerinde arıyor, yeniden başlatmadan eklediğin bir kopyayı da fark ediyor. Geniş JPG taramalar artık ikiye bölünmüyor, böylece hiçbir satır kaybolmuyor; poppler kurulu olsa bile taranmış PDF’ler OCR ile okunuyor. “LegatorOCR’yi aç” ayrıca kitaplığına ait bir `from-legatorocr` klasörü oluşturur: oraya bir PDF ya da metin kaydet, bir sonraki dizinlemede kitaplığa katılır.
- **LegatorOCR’den doğrudan kitaplığına kaydet** — LegatorOCR CartaColibri’den açıldığında, Dosya menüsü artık “PDF’yi CartaColibri kitaplığına kaydet” seçeneğini sunuyor. PDF, dosya penceresi olmadan kitaplığının `from-legatorocr` klasörüne gider (var olan bir ada -2, -3, … eklenir, böylece hiçbir şey ezilmez) ve diğerleriyle birlikte dizinlenir. Bunun için yeni menü öğesini içeren bir LegatorOCR sürümü gerekir; eskiler de çalışmaya devam eder, sadece o klasöre elle kaydedersin.
- **Kitaplığı ve sonuçları istediğin sütuna göre sırala** — Sıralamak için kitaplık listesinde ya da arama sonuçlarında bir sütun başlığına tıkla: ada göre A’dan Z’ye, türe, boyuta (en büyük önce) ya da konuma göre. İkinci tıklama sırayı ters çevirir, üçüncüsü özgün sırayı geri getirir (sonuçlarda: alaka düzeyine göre). Başlıktaki ok yönü gösterir, başlıklar klavyeyle çalışır (Tab, sonra Enter ya da Boşluk) ve ekran okuyucular sırayı duyurur.
- **LegatorOCR’nin kaydettikleri kitaplığa kendiliğinden katılır ve belgeleri yeniden adlandırabilirsin** — LegatorOCR’nin kitaplığın `from-legatorocr` klasörüne kaydettiği dosyalar artık otomatik olarak alınıyor: dosya tamamlandıktan birkaç saniye içinde dizinleniyor ve listede görünüyor, ayrıca kaç dosya geldiğini söyleyen bir ileti çıkıyor. “Dizini güncelle”ye basmana gerek yok. Seçilenleri sil’in yanındaki yeni Yeniden adlandır düğmesi, dosyanın kendisini kendi klasöründe yeniden adlandırır (uzantı korunur, alınmış bir ad reddedilir); kitaplık girdisi ve onu listeleyen tüm gruplar da buna uyar, dolayısıyla hiçbir şey yeniden dizinlenmez.
- **El yazısı mektupları oku ve yalnızca olayları tut** — “El yazısını oku”yu aç (yan panelde, ya da `--handwriting` veya `CARTACOLIBRI_HANDWRITING=1` ile); el yazısı mektupların fotoğrafları veya taramaları, resme bakıp metni yazan kendi yapay zekâ motoruna gönderilir; bu metin dizinlenir ve her belge gibi aranabilir. Model resimleri göremiyorsa olağan OCR kullanılır. Yeni bir görev olan Mektuplar: yalnızca olaylar (`cartacolibri task letters`) ise yalnızca olanları — kim, ne, ne zaman, nerede — tutan, selamlaşmaları, duyguları ve görüşleri dışarıda bırakan bir özet yazar; modelin okuyamadığı bir sözcük [illegible] olarak kalır ve asla tahmin edilmez. Model, motorunun listelediği ilk modeldir ya da `COLI_VISION_MODEL`. En iyi okumayı sağlamak için resim önce düzeltilir ve gölgeleri dengelenir, uzun sayfalar çakışan şeritlere kesilir, her sayfa iki kez (iyileştirilmiş ve düz) okunur ve iki okuma sözcük sözcük karşılaştırılır; kuşkulu sözcükler [?word] ile işaretlenir, adlar, sayılar ve tarihler asla tahmin edilmez. Motorunun listelediği en iyi görü modeli kendiliğinden seçilir, `handwriting-words.txt` içindeki (CartaColibri veri klasöründe, her satırda bir tane) ad ve yer listesi modelin onları doğru yazmasına yardım eder, `COLI_HANDWRITING_LANG` ona dili söyler ve her okuma saklanır, böylece bir sayfa asla iki kez okunmaz. TIFF ve BMP resimler de çalışır ve `COLI_HANDWRITING_QUALITY=fast` özeni hız ile takas eder. Resimler yalnızca bu bilgisayardaki ya da yerel ağındaki bir motora gider (başka her yer için `COLI_ALLOW_CLOUD=1` gerekir), boş bir sayfa asla modele gönderilmez ve yarıda başarısız olan bir sayfa kaldığı yerden devam eder.
- **El yazısı: eğri, ters ve çizgili sayfalar daha iyi okunur** — Eğik fotoğraflanmış bir sayfa önce düzeltilir, defterin çizgileri çıkarılır, masa ve boş kenar boşlukları kırpılır; böylece yazı resmi doldurur. İlk şerit dil gibi okunmuyorsa sayfa çeyrek, yarım ve dörtte üç döndürülerek denenir ve en iyi konum korunur: yan çekilmiş bir fotoğraf ya da ters beslenmiş bir tarama artık anlamsız çıkmaz. Uzun sayfalar metin satırlarının arasından kesilir, asla bir satırın ortasından değil; her şeridin okumaları kendi başına karşılaştırılır, böylece uzun bir sayfa satır satır denetlenir. `handwriting-words.txt` içindeki adlar, okuma onları aksansız ya da bir harf hatalı yazdığında senin yazımına geri döndürülür, Romence ș ve ț her zaman virgüllü çıkar (asla sedilli değil), modelin gevezeliği, bitmeyen tekrarlar ve görünmez karakterler temizlenir ve istem artık dilin yazısını ve eski yazımını biliyor (Almanca için Kurrent, daha eski Romence). En özenli okuma için `COLI_HANDWRITING_QUALITY=max` ayarla: üçüncü, yüksek kontrastlı bir okuma; üçü de farklı bir biçimde sorulur (harf harf, önce rakamlar ve tarihler) ve bir oylama yapılır.
- **LegatorOCR, sohbet geçmişi ve kitaplık yedeği için yan düğmeler; büyük kitaplıklarda daha hızlı** — Yan çubukta üç yeni düğme: “LegatorOCR'yi aç” (kitaplık panelinden oraya taşındı), “Sohbet geçmişi” (sohbeti önceki konuşmalarında açar) ve “Kitaplık yedeği”. Yedek penceresi bir yedek indirir ve artık bir yedeği geri de yükleyebilir: zip dosyasını seç, hemen denetlenir ve CartaColibri bir sonraki açılışında geri yüklenir; o zamana kadar iptal edebilirsin. Binlerce belgeli bir kitaplık daha hızlı açılır: liste ilk 300 satırı oluşturur ve kaydırdıkça yenilerini ekler, sayfanın iki resmi de çok daha küçüktür.

## 0.2.0-alpha.2’de yeni

- **Motor adresi artık sorunsuz çalışıyor** — `http://127.0.0.1:8000` ve `http://127.0.0.1:8000/v1` ikisi de olur. CartaColibri model listesini `/v1/models` adresinden okur, yüklü modeli kendisi seçer ve artık bir `/health` sayfasına ihtiyaç duymaz. Bu, “AI engine not running (404)” iletisini giderir.
- **Yapay zekânı kendisi bulur** — CartaColibri bu bilgisayarda çalışan bir motor arar: Colibri Companion’ın kendi ayarları, bir keşif dosyası, sonra olağan yerel portlar (8000, 8080, 11434, 1234, 8001, 5000). Yalnızca geri döngü (loopback) adreslerine bakılır. Bulunanı görmek için ⚙’ı aç ya da “Colibri Companion’ı başlat”a bas.
- **Canlı durum ve hız** — Üst bilgi, çalışan modeli ve otomatik bulunup bulunmadığını gösterir; birkaç saniyede bir yenilenir. Her yanıtın altında kullanılan belirteçleri ve hızı görürsün; saniyede 3 belirtecin altında daha küçük bir model seçmen için bir ipucu çıkar. İstekler motora tek tek gider.
- **İçeri aktarma penceresinden web sayfaları** — “İçeri aktar” bölümünde haber akışlarının yerini web-grab aldı: bir adres yapıştır ve sayfayı kitaplığında kendi içinde eksiksiz tek bir HTML ya da MHTML dosyası olarak kaydet. Akışlar hâlâ orada, katlanmış durumda.
- **web-grab tarayıcısında üç düğme** — “Klasöre kaydet” metin kopyasını kitaplığında tutar, “Web sitesi HTML’sini al” sayfayı kaydeder (MHTML için Shift+tıklama), “PDF” sayfayı PDF olarak yazdırır. PDF Linux’ta sessizce yapılır; Windows ve macOS’ta yazdırma penceresi açılır ve “PDF olarak kaydet”i seçersin.
- **Kaydedilen sayfalar aranabilir** — `.mhtml` ve `.html` dosyaları doğru karakter kümesiyle dizinlenir, böylece kaydedilmiş bir sayfa her belge gibi bulunur. Bir sayfanın özel adreslerde bulunan parçaları asla getirilmez ya da bağlanmaz.

## Hızlı başlangıç

Derle (ya da taşınabilir zip’i al) ve yerel sayfayı başlat. Yapay zekâ görevleri için ayrıca RAM’ine sığan bir modelle Colibrì motorunu çalıştır (belgelerine bak):

```bash
git clone https://github.com/chiuta/CartaColibri
cd CartaColibri
cargo build --release                       # Rust 1.90+, or use the portable zip
./target/release/cartacolibri serve         # then open http://127.0.0.1:8765/
coli web --model ~/colibri-models/<model>   # Colibrì engine, only for the AI tasks
```

Ya da komut satırını kullan; denemek için model gerekmez (`--mock` çevrimdışı bir yedektir):

```bash
cartacolibri add ~/Documents
cartacolibri search "contract*" --ext pdf,docx
cartacolibri group set Contracts ~/Documents/contracts
cartacolibri synthesize "payment terms" --group Contracts --save --mock
cartacolibri grab https://example.org/article      # web-grab (command line)
cartacolibri-browser https://example.org           # web-grab (browser)
```

## Daha fazla komut

| Komut | Ne yapar |
|---|---|
| `start [--folder F] [--port N] [--no-open] [--no-serve]` | Rehberli başlangıç: bir klasör seç, dizinle, web sayfasını aç. |
| `doctor` | Motoru, OCR’yi, PDF araçlarını, diski ve portu denetler ve her sorun için tam çözümü yazdırır. |
| `add FOLDER`, `remove FOLDER`, `folders`, `index [FOLDER]`, `problems` | Bir klasörü kaydet ya da unut (dosyalara asla dokunulmaz), klasörleri listele, yeniden dizinle ve okunamayan dosyaları listele. |
| `watch [--interval S]` | Dizini güncel tutar: klasörleri her S saniyede bir yeniden tarar. |
| `search QUERY [--ext pdf,txt] [--min-kb N] [--max-kb N] [--path P] [--group G] [--mode bm25\|semantic\|hybrid] [--json]` | Kitaplıkta arama yapar. Sözcükler, "ifadeler", önek*, AND/OR/NOT ve doğrudan sorgunun içinde filtreler: `ext:pdf` `path:contracts` `size:>1mb` `after:2025-01` `before:2025-06-30` `re:INV-\d+`. |
| `list [--group G] [--json]`, `group set/list/show/rm/from-search` | Belgeleri listeler; gruplar, arayabileceğin ya da hakkında soru sorabileceğin, adı olan belge kümeleridir. |
| `summarize`, `extract`, `synthesize` (same options as `task`, with `--fields`) | Üç ana görev için kısayollar: her belgeyi özetle, alanları çıkar ya da birkaçını tek bir yanıtta birleştir. |
| `grab URL`, `bookmarklet` | Bir web sayfasını kitaplığa kaydeder (HTML, MHTML ya da PDF); yer imi betiği bunu her tarayıcıdan yapar. |
| `serve [--port N] [--url ENGINE]` | Web sayfasını bu bilgisayarda başlatır (http://127.0.0.1:PORT). |
| `completions bash\|zsh\|fish\|powershell`, `import-json FILE` | Kabuğun için bir sekme tamamlama betiği yazdırır; JSON olarak dışa aktarılmış etiketleri, yıldızları, notları ve grupları yeniden içeri aktarır. |
| `task NAME [request] --group G \| --tag T \| --query Q [--mock] [--verify] [--lang xx] [--save md\|html\|txt]` | 14 görev (compare, timeline, glossary, outline, actions, faq, flashcards, quiz, translate, explain, contradictions, summarize, extract, synthesize); `--verify` metnin `[S#]` atfını desteklemediği cümleleri işaretler |
| `chat [--group G] [--since DATE] [--until DATE] [--lang xx] [--fallback]` | kitaplığın üzerinde çok turlu sorular; yanıtlar atıflıdır ya da “belgelerinde bulunamadı” der |
| `tag add/rm/list/show`, `star [--off]`, `note` | kendi düzenin, yeniden dizinlemeden sonra da korunur |
| `saved add/list/run/rm` | kayıtlı aramalar / akıllı koleksiyonlar |
| `recent`, `related PATH` | son zamanlarda açtıkların; benzer belgeler |
| `export [--saved NAME] --format md\|csv\|json\|zip` | bir grubu, etiketi ya da kayıtlı aramayı atıflarla paylaş |
| `backup OUT [--index]`, `backup-check ZIP`, `restore ZIP` | sağlama toplamlı tek dosyalık yedek; denetle; geri yükle |
| `verify [--repair]` | dizini denetle; `--repair` ile dosyalarından yeniden kur |
| `stats`, `timeline` | kitaplığın hakkında sayılar; aya göre belgeler |
| `import PATH` | yer imleri `.html`, Obsidian klasörü, `.bib`, Pocket/Raindrop `.csv`, Evernote `.enex` |
| `feeds add/list/rm/poll`, `feeds opml-import/opml-export` | not olarak kaydedilen RSS/Atom abonelikleri |
| `webwatch`, `history` | farkı gösterilen izlenen web sayfaları; isteğe bağlı gezinme geçmişi |
| `forget PATH… \| --list \| --undo PATH…` | Dosyaları kitaplıktan kalıcı olarak çıkarır (web sayfasındaki “Seçilenleri sil” ile aynı): dosyalara asla dokunulmaz ve yeniden dizinleme onları geri getirmez. `--list` onları gösterir, `--undo` onları yeniden içeri alır. |
| `providers [--json]` | Bağlayabileceğin sohbet hizmetlerini (Ollama, LM Studio, openset-llm, Locally Uncensored, Mistral, OpenAI, Gemini, Cohere, NVIDIA, Claude, Meta) ve hangilerinin hazır olduğunu listeler. Birini `chat`, `task`, `summarize`… üzerinde `--provider NAME[:MODEL]` ile kullan; bulut olanlar ayrıca `--allow-cloud` ve bir anahtar gerektirir, çünkü pasajların onlara gönderilir. |
| `versus "QUESTION" [--providers mock,colibri,ollama:llama3.2,mistral:MODEL…] [--group G] [--lang xx] [--allow-cloud] [--json]` | Aynı soruyu aynı pasajlar üzerinden birkaç modele sorar ve onları karşılaştırır: süre, uzunluk, atıflar ve kaç atfın desteksiz göründüğü, ardından her yanıt. |
| `digest NAME [--every MIN] [--out FILE.md] [--summarize] [--all] [--mail-to ADDR [--sendmail]]` | Kayıtlı bir aramayı yeniden çalıştırır ve yalnızca son seferden beri yeni olan belgeleri bildirir; tekrarlar, bir dosyaya ekler, yerel yapay zekânla özetler ya da giden kutusu klasörüne bir e-posta dosyası kaydeder. |
| `entities [--kind email\|url\|money\|date\|phone] [--group G] [--json]` | Belgelerinin andığı her e-posta, bağlantı, para tutarı, tarih ve telefon numarası, göründükleri belgelerle birlikte. |
| `compare A B [--json]` | İki belgeyi cümle cümle karşılaştırır: ne kadar benzedikleri ve yalnızca birinde olanlar (A ve B yollar ya da yolların sonlarıdır). |
| `conflicts [--group G] [--json]` | Farklı belgelerde bir sayı ya da tarih dışında örtüşen cümle çiftleri (500 – 550): denetlenecek adaylar, hüküm değil. |
| `dupes [--group G] [--min 0.6] [--json]` | Birbirinin kopyası ya da kopyaya yakın belgeleri bulur (dışa aktarımlar, taslaklar, iki kez kaydedilmiş aynı dosya); ne kadar benzedikleri ve küçük olanın ne kadarının diğerinin içinde olduğuyla birlikte. |
| `chronology [--group G] [--limit N] [--json]` | Kitaplığın tarihli her cümlesi zaman sırasıyla, geldiği belgeyle birlikte (tarihler 2025-03-12, 12.03.2025 ya da 12/03/2025 biçiminde, önce gün; ya da 8 dilden herhangi birinde ay adıyla: 12 March 2025, 12 martie 2025). Aylık belge sayısı `timeline`’dır. |
| `embed [--embed-model M] [--batch 32] [--limit N] [--reset] [--mock] [--json]` | Anlam aramasını hazırlar: yerel motorunun gömme modeli her pasajı kitaplığın kendi dizininde saklanan bir vektöre çevirir. Artımlıdır (yalnızca yeni ya da değişen pasajlar), yeniden başlatılabilir (`--limit`) ve hiçbir şey makinenden çıkmaz. Ardından `search --mode semantic` ya da `--mode hybrid` (sözcükler ve anlam kaynaştırılmış) sorunda geçenlerden başka sözcükler kullanan metinleri bulur. |
| `eval FILE [--modes bm25,semantic,hybrid] [--json]` | Aramanın beklediğini ne kadar iyi bulduğunu ölçer. FILE, her satırda beklenen dosyalarla bir soru içerir (`question<TAB>file1,file2`) ya da JSON’dur (`[{"q": "...", "expect": ["lease.txt"]}]`). Her kip için hit@1, hit@5, hit@10 ve MRR’yi ve bulunamayan soruları yazdırır. |
| `topics [--json]` | Belgeleri ne hakkında olduklarına göre gruplar (en karakteristik sözcükleri). |
| `dossier TERM [--json]` | Kitaplığın bir ad ya da terim hakkında söylediği her şey: belge başına pasajlar ve onlarda bulunan tarihler ile tutarlar. |
| `changes --since DATE [--json]` | Bir tarihten (YYYY, YYYY-MM ya da YYYY-MM-DD) beri değiştirilen belgeler, en yeni önce. |
| `factcheck FILE\|- [--json]` | Senin bir metnini kitaplığa karşı denetler: her cümle en iyi kanıtla birlikte desteklenen, kısmi, sayıları farklı veya bulunamadı olarak işaretlenir. |
| `mcp [--url ENGINE] [--mock]` | Diğer yapay zekâ uygulamalarının kitaplığında arama yapabilmesi, okuyabilmesi, sorabilmesi, doğrulayabilmesi ve dosyalara bakabilmesi için stdio üzerinde MCP sunucusu (salt okunur). |
| `exam [--n 40] [--group G] [--modes bm25,semantic,hybrid] [--answers N] [--json]` | Kitaplığın kendi sınavı: belgelerindeki cümlelerden üretilen sorular her arama moduna not verir; 1 ile 10 arasında bir not ve önerilerle. `--answers N` ayrıca sohbete N soru yöneltir ve yanıtların ne kadar iyi dayanağı olduğunu bildirir. |
| `gaps [--group G] [--json]` | Eksik olanlar, AI olmadan: adı geçen ama bulunmayan belgeler, numaralı dosya adlarındaki boşluklar, hiç belgesi olmayan aylar. |
| `ladder "QUESTION" [--small NAME:MODEL]… [--min 60] [--group G] [--lang xx] [--receipt FILE] [--json]` | Yalnızca gerektiği kadar tırmanan yanıtlar: önce çevrimdışı ve modelsiz, sonra `--small` modelleri, sonra ana model; hangi basamağın yanıt verdiğini söyler. |
| `night status`, `night run [--max N] [--minutes M] [--quick]`, `night show PATH`, `night ask "QUESTION"` | Gece vardiyası: her yeni belge için bir kart (özet, yanıtladığı sorular, tarihler, tutarlar, kişiler); `night ask` kartlardan anında, modelsiz yanıt verir. |
| `receipt make "QUESTION" [--out FILE]`, `receipt check FILE [--root DIR] [--json]` | Bir makbuz soruyu, alıntılanan pasajları ve her kaynak dosyanın SHA-256 sağlama toplamını içerir; `receipt check` onu AI olmadan ve kitaplık olmadan doğrular. İmza değildir. |
| `standing add NAME "QUESTION"`, `standing list`, `standing rm NAME`, `standing run [NAME] [--every MIN] [--json]` | Kalıcı sorular: `run` onları yeniden yanıtlar ve yalnızca yanıtta neyin değiştiğini bildirir. |
| `devil "STATEMENT" [--group G] [--json]` | Şeytanın avukatı: bir ifadeyi neyin desteklediği ve neyin ona karşı çıktığı (başka bir sayı, bir olumsuzlama), her taraftaki bağımsız belgelerle birlikte. Model yok; hüküm değil. |
| `xsearch "QUESTION" [--langs hu,de] [--tr "hu: …; de: …"] [--gloss] [--group G] [--json]` | Tek dilde sor, hepsinde bul: soru, motorunun ya da senin (`--tr`) çevirinle belgelerinin her dilinde aranır; `--gloss` bulunan pasajları çevirir. |
| `locate PATH "PASSAGE" [--json]` | Bir pasajın sayfada nerede durduğu: sayfa ve satır başına bir dikdörtgen. Görüntüler için tesseract, metin katmanı olan PDF dosyaları için poppler gerekir. |
| `hand correct WRONG RIGHT [--hand NAME]`, `hand assign PATH NAME`, `hand forget WRONG`, `hand list`, `hand reread PATH` | El yazısı profilleri: düzeltilen bir sözcük aynı yazarın sonraki sayfaları için kullanılır; `reread` bir belgeyi sonraki `index` sırasında yeniden okutur. |
| `trail PATH [--json]` | Belgenin izi: nasıl geldiği ve o zamandan beri başına neler geldiği; çıkarılan adımlar tahmin olarak işaretlenir. |
| `lend serve [--port 8766] [--bind 127.0.0.1]`, `lend token`, `lend pending`, `lend approve ID [--only 1,3]`, `lend deny ID` | Ağındaki başka bir CartaColibri’nin kitaplığına soru sormasına izin verir; yalnızca onayladığın pasajlar teslim edilir, asla bir dosya ya da klasör yolu değil. Düz HTTP: onu güvendiğin bir ağda kullan. |
| `borrow URL "QUESTION" --token TOKEN [--wait 120] [--json]` | Başka bir CartaColibri kitaplığına bir soru yöneltir ve sahibinin onayladığı pasajları bekler. |

## Parçalar nasıl bir araya gelir

Katman 0 — klasörlerin (salt okunur) → RAG-fetch — dizin, arama, gruplar → RAG-CARTA — Colibrì motoru üzerinden yapay zekâ görevleri.

## Sık sorulan sorular

**“Yerel” ne demek?**  
Her şey kendi bilgisayarında çalışır: sayfa, arama dizini ve yapay zekâ modeli. Ağ kablosu çekiliyken bile çalışır. Tek istisnalar, istediğin web sayfalarını getiren web-grab ile yalnızca sen istediğinde çalışan isteğe bağlı yeni sürüm denetimidir (`cartacolibri doctor --check-update`).

**Verilerim bir yere gönderiliyor mu?**  
Hayır. Bulut yok, hesap yok, telemetri yok, analitik yok. Makinenden çıkan tek trafik, senin açıkça istediğin şeydir: örneğin web-grab’ın getirdiği web sayfaları ya da `cartacolibri doctor --check-update` ile yeni sürüm aramak için api.github.com’a (IP adresini görür) gönderilen bir istek. Ayrıntılar “Gizlilik ve güvenlik” bölümünde.

**Colibrì çalışmıyor. Yine de kullanabilir miyim?**  
Evet. Kitaplık ve arama hiçbir zaman model gerektirmez. Özetleme, çıkarma ve sentezleme için **Çevrimdışı kip (model yok)** kutusunu işaretle (komut satırında `--mock`): dosyalarından oluşturulmuş, atıflı ama gerçek yapay zekâ üslubu olmayan düz bir yanıt alırsın. Gerçek yanıtlar için Colibrì motorunu başlat.

**Colibrì nedir ve ona ihtiyacım var mı?**  
[Colibrì](https://github.com/JustVugg/colibri), dil modelini çalıştıran ayrı bir yerel motordur. Ona yalnızca yapay zekâ yanıtları için ihtiyacın var. Dosyası boş RAM’inden küçük bir model seç ve küçük bir modelle başla. Colibrì’nin kendi belgelerine bak.

**Hangi dosyaları okuyabilir?**  
Metin ve notlar (txt, md, rst, log, csv, json, yaml, html, rtf), PDF, Word, OpenDocument, PowerPoint ve Excel dosyaları (docx, odt, pptx, xlsx), epub ve OCR açıkken resimler ile taranmış PDF’ler. Ayrıca e-posta (eml, mbox), takvimler ve kişiler (ics, vcf), zip, tar ve tar.gz arşivleri, OpenDocument tabloları ve sunumları (ods, odp) ve antiword, catdoc ya da LibreOffice kuruluysa eski doc, xls ve ppt dosyaları.

**Peki belge taramaları ve fotoğrafları?**  
OCR’yi aç (`--ocr` ya da `CARTACOLIBRI_OCR=1`). Bilgisayarında `tesseract` kurulu olmalı, taranmış PDF’ler için ayrıca `pdftoppm` gerekir. tesseract eksikse sayfa bunu söyler.

**Nasıl güncellerim?**  
Taşınabilir sürüm: daha yeni zip’i indir ve aç. Kaynaktan: `git pull`, ardından `cargo build --release`. `~/.cartacolibri` içindeki verilerin olduğu yerde kalır ve dizin kendiliğinden, yalnızca değişenler için yenilenir.

**Her şeyi nasıl kaldırırım?**  
Program klasörünü sil, sonra durum klasörü `~/.cartacolibri` ya da `CARTACOLIBRI_HOME`’un işaret ettiği yeri sil. Hepsi bu: kendi belgelerine hiç dokunulmadı.

**Windows veya macOS’ta özel bir durum var mı?**  
Taşınabilir zip ikisi için de var, ama en iyi sınanmış sistem Linux’tur. web-grab tarayıcısı CI’da Windows ve macOS için derlenir ve orada hiç elle çalıştırılmamıştır. Windows için WebView2 çalışma zamanı gerekir. Sisteminiz indirilmiş bir programı açmayı onaylamanı isterse, yalnızca projenin sayfasından aldıysan onayla.

**Kararlı mı?**  
0.2.0 ilk kararlı sürümdür: çekirdek çalışıyor ve test edildi, GitHub'daki otomatik denetimler de Linux, Windows ve macOS'ta geçiyor. web-grab tarayıcısı Windows'ta ve macOS'ta henüz hiç elle çalıştırılmadı. Bazı pürüzler bekle ve bunları bize bildir.

**Yalnızca sözcüklere göre değil, anlama göre de arayabilir mi?**  
Evet, isteğe bağlı olarak. `cartacolibri embed`’i bir kez çalıştır: yerel motorunun gömme modeli her pasajı sayılara çevirir ve bunlar kendi dizin dosyanda saklanır (sonradan yalnızca yeni ya da değişen pasajlar yeniden yapılır). Ardından `search --mode hybrid` (ya da `semantic`) sorunda geçenlerden başka sözcükler kullanan bir metni bile bulur. Motorda bir gömme modeli gerekir (Ollama için: `ollama pull nomic-embed-text`). Olmazsa sözcük araması tıpkı eskisi gibi çalışır. `cartacolibri eval` her kipin beklediğini ne kadar iyi bulduğunu ölçer.

**Neleri yapamaz?**  
Kendi kendine hareket eden ajanları, web araması, kullanıcı hesapları, telefon uygulaması ve bilgisayarlar arası eşitleme yok. Sözcük araması birebirdir, ama içgörü araçları (çelişkiler, yinelenenler, kronoloji, adlar ve sayılar) anlamaya değil, sözcük ve sayı kurallarına dayanır: kontrol etmen gereken yerleri gösterirler, hüküm vermezler. Yanıtlar, yerelde çalıştırdığın modelin kalitesi kadar iyidir. 8 çeviri anadili konuşanlar tarafından kontrol edilmedi ve proje yeni. .msg ve .pst biçimindeki e-postalar okunmaz (bunları .eml veya .mbox olarak dışa aktar), ses ve video da metne dökülmez.

**Etiketler, yıldızlar ve notlar yeniden dizinlemeden nasıl sağ çıkar?**  
Arama dizininde saklanmazlar. `<home>` klasöründeki, her belgenin yoluna bağlı, kendilerine ait küçük bir dosyada, `organize.json`’da dururlar. Bu yüzden **Dizini güncelle**, tam yeniden dizinleme ve hatta (dizini yeniden kuran) **Denetle/Onar** onlara dokunmaz. Bir dosyayı yeniden adlandırır ya da taşırsan yeni bir belge sayılır; bu yüzden etiketler eski yolda kalır.

**Nasıl yedeklenir ve geri yüklenir?**  
**İstatistikler**’i aç ve **Yedek indir**’e bas (dizini de eklemek için kutuyu işaretle) ya da `cartacolibri backup my.zip` çalıştır. Sağlama toplamlı tek bir zip’tir; etiketlerini, notlarını, gruplarını, kayıtlı aramalarını ve içeri aktarılan notları içerir, özgün belgelerini asla. `cartacolibri backup-check my.zip` onu sınar, `cartacolibri restore my.zip` her şeyi geri koyar. Zip’i bu bilgisayardan başka bir yerde sakla.

**Yer imlerini, Obsidian’ı ya da Zotero’yu nasıl içeri aktarırım?**  
Kitaplık’ta **İçeri aktar**’a tıkla ya da `cartacolibri import PATH` çalıştır. Bir tarayıcı yer imi dışa aktarımını (`.html`), bir Obsidian kasası klasörünü, bir Zotero/BibTeX `.bib` dosyasını, Pocket ya da Raindrop `.csv` dosyalarını ve Evernote `.enex` dışa aktarımlarını anlar. Her öğe kitaplığında aranabilen, etiketlenebilen ve atıf yapılabilen küçük bir not olur. Özgün dosyaların yalnızca okunur.

**Akışlar nasıl çalışır?**  
**İçeri aktar → Haber akışları** bölümünde bir RSS ya da Atom adresi yapıştır ve **Abone ol**’a bas. **Şimdi denetle**’ye bastığında (ya da `cartacolibri feeds poll` çalıştırdığında) yeni öğeler not olarak kaydedilir ve dizinlenir; böylece onlarda arama yapabilir ve onlar hakkında soru sorabilirsin. Arka planda kendiliğinden hiçbir şey çalışmaz. Aboneliklerini OPML olarak içeri ve dışarı aktarabilirsin.

**“Atıfları doğrula” ne yapar?**  
Yapay zekâ yanıt verdikten sonra CartaColibri her cümleyi yeniden okur. Bir cümlede `[S#]` atfı yoksa ya da atıf yapılan kaynak cümlenin söylediğini gerçekte içermiyorsa, cümle `[unsupported]` olarak işaretlenir. Bu hızlı bir güvenlik ağıdır, garanti değil: önemli her şey için yine de kaynağı aç.

**Bir web sayfası neden reddedildi?**  
web-grab yalnızca herkese açık sayfaları getirir. Kendi makinendeki ya da özel ağdaki adresler (`localhost`, `192.168.x.x`, `10.x.x.x` ve benzerleri) reddedilir; böylece bir web sayfası onu iç servislerini okumaya asla kandıramaz. Bunu gerçekten istiyorsan, örneğin kendi intranetin için, CartaColibri’yi `CARTACOLIBRI_GRAB_LOCAL=1` ile başlat.

## Bir şeyler ters gittiğinde

Önce `cartacolibri doctor`’ı dene: kurulumunu denetler ve neyi düzeltmen gerektiğini söyler.

| Belirti | Olası neden | Ne yapmalı |
|---|---|---|
| `cartacolibri: command not found` | Programın klasörü PATH’inde değil. | Tam yoluyla çalıştır, örneğin `./target/release/cartacolibri`, ya da taşınabilir zip’teki başlatıcıyı kullan. |
| Sayfa `http://127.0.0.1:8765/` adresinde açılmıyor | Yerel sayfa çalışmıyor ya da port alınmış. | `cartacolibri start` çalıştır. Port meşgulse `cartacolibri serve --port 8766` çalıştır ve o adresi aç. |
| Neyin yanlış olduğunu bilmiyorsun | Kurulumda bir şey eksik. | `cartacolibri doctor` çalıştır: kurulumu denetler ve neyi düzeltmen gerektiğini söyler. |
| Yapay zekâ görevleri Colibrì’ye ulaşamadıklarını söylüyor | Colibrì motoru çalışmıyor ya da başka bir adreste dinliyor (varsayılan `http://127.0.0.1:8000`). | Başlat (`coli web --model ~/colibri-models/<model>`) ya da adresini `--url` ile ver. Bu arada **Çevrimdışı kip (model yok)** kutusunu işaretle. |
| Yeni dosyalar aramada görünmüyor | Dizin onları henüz görmedi. | **Dizini güncelle**’ye tıkla ya da `cartacolibri index` çalıştır. `cartacolibri watch` onu otomatik olarak güncel tutar. |
| Bazı dosyalar “Atlanan dosyalar” altında listeleniyor | Bozuk, korumalı, desteklenmeyen ya da tarama. | Nedenini görmek için `cartacolibri problems` çalıştır. Taramalar için OCR’yi aç. |
| Taramalar ve resimler metin vermiyor | OCR kapalı ya da `tesseract` kurulu değil. | `tesseract`’ı (PDF’ler için `pdftoppm`’i de) kur ve `--ocr` ekle ya da `CARTACOLIBRI_OCR=1` ayarla. |
| Yanıt BULUNAMADI diyor | Seçilen dosyalar onu içermiyor. Bu bilerek böyle: asla tahmin yürütmez. | Doğru grubun seçili olduğunu denetle, soruyu yeniden ifade et ya da eksik dosyaları gruba ekle. |
| web-grab tarayıcısı açılmıyor | Bir sistem bileşeni eksik. | Linux: `libwebkit2gtk-4.1`’i kur. Windows: WebView2 çalışma zamanını kur. Bu arada `cartacolibri grab URL` onsuz da çalışır. |
| Kendi betiğin `403 missing X-Colibri-UI header` alıyor | Bu bir hata değil, bir güvenlik denetimidir. | `/carta/*` için yaptığın her çağrıyla birlikte `X-Colibri-UI: 1` üstbilgisini gönder. |
| Dizin bozuk görünüyor: tuhaf sonuçlar, eksik dosyalar, veri tabanıyla ilgili bir hata | Dizin dosyası hasar gördü (örneğin bir çökme ya da dolu bir disk yüzünden) ya da klasörlerinle uyumunu yitirdi. | **İstatistikler**’i aç, **Dizini denetle**’ye ve ardından **Dizini onar**’a bas ya da `cartacolibri verify --repair` çalıştır. Dizini dosyalarından yeniden kurar; etiketlerin, notların ve grupların korunur. |
| Bir dosya “çok yavaş” olduğu için atlandı | Okuması zaman sınırını (varsayılan 120 saniye) aştı; genellikle çok büyük ya da hasarlı bir PDF veya çok büyük bir tarama. | Sınırı yükselt, örneğin `CARTACOLIBRI_EXTRACT_TIMEOUT=600`, sonra **Dizini güncelle**. Ya da dosyayı böl / yeniden dışa aktar. Neden “Atlanan dosyalar” altında gösterilir. |
| “AI engine not running … (404)” | Adres motor olmayan bir şeye işaret ediyor ya da hiçbir model yüklü değil. | ⚙’ı aç, “Motoru bul”a bas ve listelediği adresi seç; hem `…:8000` hem `…:8000/v1` çalışır. Colibri Companion’da bir modelin yüklü olduğundan emin ol. |

## Sade sözcüklerle sözlük

- **Dizin** — Dosyalarındaki sözcüklerin bir kataloğu; aramalar her şeyi yeniden okumak yerine göz açıp kapayıncaya kadar sürsün diye tutulur.
- **RAG** — “Retrieval-augmented generation” (getirimle zenginleştirilmiş üretim): önce dosyalarındaki ilgili pasajları bul, sonra yapay zekânın yalnızca onları kullanarak yanıt vermesini sağla.
- **Atıf [S1]** — Bir yanıttaki [S1] ya da [S2] gibi bir işaret. Cümlenin geldiği kaynak dosyayı gösterir; böylece kontrol edebilirsin.
- **Grup** — Tekrar tekrar arayabileceğin ya da hakkında soru sorabileceğin, adı olan bir dosya listesi (bir proje, bir tema).
- **Ağ geçidi** — CartaColibri’nin Colibrì motoruyla konuştuğu küçük web adresi (varsayılan `http://127.0.0.1:8000`).
- **Anlık görüntü** — web-grab ile her kaydedişinde yapılan, bir web sayfasının kaydedilmiş HTML kopyası; böylece o gün ne dediğini saklarsın.
- **İzle** — İki şey: `cartacolibri watch` dizinini güncel tutar, `cartacolibri webwatch` ise takip ettiğin sayfaları yeniden getirir ve nelerin değiştiğini gösterir.

## Gizlilik ve güvenlik

- **Her şey nerede tutulur.** CartaColibri’nin yazdığı her şey tek bir klasörde, `<home>` içinde durur: varsayılan olarak `~/.cartacolibri` ya da `CARTACOLIBRI_HOME` içindeki klasör. İçinde: `index.sqlite` (arama dizini), `groups.json`, `library/uploads/` (yüklediğin dosyalar), `outputs/` (kaydetmeyi seçtiğin sonuçlar), `snapshots/` ve `web.json` (kaydedilen web sayfaları), `highlights.json`, `watch.json`, `settings.json` ve `clip.token` (yer imi betiği için bir sır: paylaşma).
- **Özgün dosyaların salt okunurdur.** CartaColibri belgelerini okur, asla değiştirmez, taşımaz ya da silmez.
- **Sayfa yalnızca yereldir.** Sunucu yalnızca `127.0.0.1` üzerinde dinler, bu yüzden ağındaki diğer bilgisayarlar ona ulaşamaz. Ayrıca adresi ya da kaynağı yerel olmayan istekleri de reddeder.
- **`X-Colibri-UI` üstbilgisi.** Sayfanın kendi sunucusuna yaptığı her çağrı bu üstbilgiyi taşır. Başka bir sekmede ziyaret ettiğin bir web sayfası onu ekleyemez, bu yüzden tarayıcının arkandan yerel uygulamayı kurcalamasını sağlayamaz.
- **İstediklerin dışında hiçbir şey `127.0.0.1`’den çıkmaz.** Telemetri yok, analitik yok, bulut yok. web-grab yalnızca verdiğin adresleri (ve izlemeyi seçtiğin sayfaları) getirir; `cartacolibri doctor --check-update` ise sürüm listesini api.github.com’dan yalnızca sen çalıştırdığında ister. Tanıtım sitesi de başka sunuculardan hiçbir şey yüklemez.
- **Geçmiş varsayılan olarak kapalıdır.** web-grab tarayıcı geçmişi yalnızca açarsan (`cartacolibri history on`) vardır, diskinde kalır ve `cartacolibri history clear` onu siler.

## Dürüst durum

CartaColibri **0.2** sürümünde (ilk kararlı sürüm): çalışıyor, ama bazı pürüzler bekle ve önemli her şeyin yedeğini al. Linux en iyi test edilen platform: web-grab tarayıcısı orada CI'da kendi kendini sınıyor. **Windows ve macOS**'ta tarayıcı CI'da derleniyor, ama **hiç elle çalıştırılmadı**. GitHub'daki otomatik denetimler (CI) Linux, Windows ve macOS'ta geçiyor. Belgelerin her durumda güvende, çünkü yalnızca okunuyorlar. Linux, Windows ve macOS için taşınabilir indirmeler GitHub **Releases** sayfasında.

## Güvenlik

Bir güvenlik açığı mı buldun? Lütfen [SECURITY.md](../../SECURITY.md) içinde anlatıldığı gibi özel olarak bildir; lütfen önce herkese açık bir sorun (issue) açma. Sunucunun kendini nasıl savunduğu (yalnızca geri döngü, `X-Colibri-UI` üstbilgisi, web-grab’da özel adres yok, salt okunur özgün dosyalar) [docs/threat-model.md](../threat-model.md) içinde yazılıdır.

## Lisans ve katkıda bulunanlar

CartaColibri **Apache-2.0 lisansı** ile yayımlanmıştır. Bu, clean-room bir Rust uygulamasıdır: [Colibrì](https://github.com/JustVugg/colibri) motoruyla (JustVugg, Apache-2.0) yalnızca herkese açık HTTP ağ geçidi üzerinden konuşur ve onun hiçbir kodunu içermez. Dizin ve arama katmanı DocFetcher’ın herkese açık kılavuzunda anlatılan davranışı izler; DocFetcher kodu kullanılmamıştır. web-grab tarayıcısı işletim sisteminin kendi webview bileşeni üzerine kuruludur ve hiçbir Falkon kodu içermez.

**Alexandru-Ionuț Chiuță** · **Alexandru Dumbrava** (ortak yazar)

## Daha fazla

[Tam belgeler](../cartacolibri.md) · [Colibrì motoru](https://github.com/JustVugg/colibri) · [Katkıda bulun](../../CONTRIBUTING.md) · [📄 Resimli PDF eğitimi](CartaColibri-Tutorial.tr.pdf)

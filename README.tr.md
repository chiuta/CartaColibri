<p align="center"><img src="assets/cartacolibri-logo.png" width="320" alt="CartaColibri — Yerel Yapay Zekâ Kütüphanesi"></p>

<p align="center"><b>Belgeleriniz, aranabilir ve açıklanmış — %100 yerel.</b></p>

<p align="center">[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · <b>Türkçe</b> · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)</p>

CartaColibri, Colibrì motoru üzerine kurulu yerel bir yapay zekâ kütüphanesidir. Seçtiğiniz klasörleri dizinler, bunlarda göz açıp kapayıncaya kadar arama yapmanızı sağlar, ardından yerel bir dil modelinden dosyalarınızı özetlemesini, bunlardan veri çıkarmasını ya da dosya gruplarını sentezlemesini ister — her zaman kaynak dosyayı belirterek. Hiçbir şey bilgisayarınızdan çıkmaz ve orijinal dosyalarınız asla değiştirilmez.

## İlk 5 dakikanız

Deneyim gerekmez. Üç adımda kendi dosyalarınızı arayıp özetlemiş olacaksınız.

1. **Başlatın.** Taşınabilir zip dosyasını açın ve başlatıcıyı çalıştırın ya da bir terminalde `cartacolibri start` yazın. Tarayıcınız yerel sayfayı gösterir: `http://127.0.0.1:8765/`.
2. **Bir klasör ekleyin.** Sayfada **Library** bölümünü açın, `~/Documents` gibi bir klasör yolu yazın ve **Add folder** düğmesine tıklayın. Büyük bir klasörün ilk dizinlenmesi birkaç dakika sürebilir. Dosyalarınız yalnızca okunur, asla değiştirilmez.
3. **Arayın, sonra sorun.** **RAG-fetch** bölümünü açın, bir sözcük arayın, birkaç dosya işaretleyin ve bir grup oluşturun. Sonra **RAG-CARTA** bölümünü açın, **Summarize** seçeneğini seçin ve **Run** düğmesine tıklayın. Henüz yapay zekâ modeli kurmadınız mı? **Offline mode (no model)** kutusunu işaretleyin ve yine de deneyin.

Terminali mi tercih ediyorsunuz? Aynı üç adım:

```bash
cartacolibri start                 # step 1 - leave this window open (use a second one for the rest)
cartacolibri add ~/Documents       # step 2
cartacolibri group set Demo ~/Documents
cartacolibri summarize "main points" --group Demo --mock   # step 3 - --mock = no AI model needed
```

## Ne yapar

- **Library** — yerel her belge konumuyla birlikte; klasör ekleyin veya kaldırın, dosya yükleyin, görüntüleyin, isteğe bağlı olarak OCR metnini kaydedin.
- **RAG-fetch** — DocFetcher tarzı artımlı tam metin dizini (sözcükler, “ifadeler”, önek*, AND/OR/NOT, tür, boyut ve konuma göre süzgeçler) ve yeniden kullanılabilir dosya **grupları**.
- **RAG-CARTA** — bir grup üzerinde üç yerel görev: **özetleme**, **çıkarma** (tablo veya JSON; tahmin yerine “NOT FOUND”), **sentezleme** (temalar, ortak noktalar, çelişkiler). Her yanıt [S1], [S2]… biçiminde atıf yapar ve kaynaklarını listeler.
- **Tasarım gereği gizli** — bulut yok, telemetri yok; orijinaller yalnızca okunur. 27 dil: EN, RO, FR, IT, ES, PT, DE, HU, UK, TR, CRH, RU, SR, SK, BG, HR, EL, YI, CS, PL, HY, RUE, SQ, MK, RMY, EO, LA.
- **web-grab** — kütüphanenizi tanıyan, sekmeli, Rust ile yazılmış küçük bir tarayıcı (clean-room): bir sayfa zaten kaydedilmişse (ve değişmişse) bir rozet, gezinirken ilgili belgeler, tek tıkla kaydetme, bir sayfa hakkında — ya da açık tüm sekmeler boyunca, atıflarla — yerel Colibrì’nize sorular. Diğer tarayıcılar için bir komut ve bir yer imi betiği (bookmarklet) vardır. Ayrıca: sayfayla birlikte saklanan 🖍 vurgular, nelerin değiştiğini fark (diff) olarak gösteren 👁 izlenen sayfalar (`cartacolibri webwatch`), her kayıt için bir HTML anlık görüntüsü, isteğe bağlı aranabilir bir geçmiş (`cartacolibri history on`), sekmeler arasında 🗂📝📊 özetleme veya çıkarma ve adres çubuğunda tüm kütüphanenize sormak için `?question`.

## Güçlü özellikler

- **Find** — dizinleme sırasında canlı bir ilerleme çubuğu; yazım hataları için “bunu mu demek istediniz…?”, hiçbir şey eşleşmediğinde öneri çipleri; kopyaların listesi ve atlanan her dosya için açık bir gerekçe. Süzgeçleri doğrudan kutuya yazın (`ext:pdf`, `path:`, `size:>1mb`, `after:`/`before:` tarihleri, `re:` düzenli ifadeler), ilgili sözcükleri eklemek için **Smart search** kutusunu işaretleyin ve her dosya türünde kaç sonuç olduğunu görün.
- **Organize** — her belgede etiketler, bir yıldız ve özel bir not; bunlar yeniden dizinlemeden etkilenmez. İlgili belgeleri, yakın zamanda ve en sık açtıklarınızı görün ve aramaları akıllı koleksiyonlar olarak kaydedin.
- **14 görev** — karşılaştırma (compare), zaman çizelgesi (timeline), sözlükçe (glossary), ana hat (outline), eylemler (actions), SSS (FAQ), bilgi kartları (flashcards), sınav (quiz), çeviri (translate), açıklama (explain), çelişkiler (contradictions) ve ayrıca özetleme (summarize), çıkarma (extract) ve sentezleme (synthesize). Kaynakların desteklemediği cümleleri işaretlemek için **verify citations** kutusunu işaretleyin ve yanıt dilini seçin.
- **Chat** — tüm kütüphaneniz ya da tek bir grup boyunca ek sorular sorun. Yanıtlar kaynaklarına atıf yapar ya da tahmin yürütmek yerine dürüstçe “belgelerinizde bulunamadı” der. Her yanıt bir **Grounding** puanı gösterir ve kaynakların desteklemediği cümleleri veya sayıları işaretler. Hafızasız olması için “Each question on its own” kutusunu işaretleyin ya da belgeleri bir zaman aralığıyla sınırlayın.
- **Share and safeguard** — bir grubu, etiketi veya aramayı atıflarla birlikte Markdown, CSV, JSON veya zip olarak dışa aktarın; grafikler ve bir zaman çizelgesi içeren bir Stats görünümü; sağlama toplamlı tek dosyalık bir Backup; dizin için Check/Repair.
- **Bring things in** — tarayıcı yer imlerini, bir Obsidian klasörünü, Zotero/BibTeX, Pocket/Raindrop CSV veya Evernote dışa aktarımlarını içe aktarın ve RSS/Atom akışlarını (OPML giriş ve çıkış) izleyin: bunlar aranabilir notlar olur. E-posta, takvim, altyazı ve not defterleri de dizinlenir.
- **Insight** — “Conflicts” (aynı cümle, farklı sayı veya tarih), “Topic map” (baloncuklar), bir tarihten bu yana “What's new”, “Compare 2” belge, “Names & numbers” (e-postalar, bağlantılar, tutarlar, tarihler, telefonlar), bir ad üzerine “Dossier” ve metninizi kütüphanenize karşı “Fact-check my text”.
- **Automate and connect** — `digest` kayıtlı bir aramayı yeniden çalıştırır ve yalnızca yeni olanı bildirir (tekrarlama, bir dosyaya ekleme, özetleme veya bir e-posta dosyası kaydetme); `mcp` diğer yapay zekâ uygulamalarının kütüphanenizde arama yapmasını, okumasını, sormasını, doğruluk denetimi yapmasını ve dosya (dossier) aramasını yalnızca okuma olarak sağlar.
- **Copies and dates** — “Duplicates” (kopya veya neredeyse kopya belgeler, ne kadar benzedikleriyle birlikte) ve “Chronology” (tarih içeren her cümle zaman sırasına göre).

## 0.2.0-alpha.13 sürümündeki yenilikler

- **El yazısı: eğri, ters ve çizgili sayfalar daha iyi okunuyor** — Eğik fotoğraflanmış bir sayfa önce düzeltilir, defterin çizgileri çıkarılır, masa ve boş kenar boşlukları kırpılır; böylece yazı resmi doldurur. İlk şerit bir dil gibi okunmuyorsa sayfa çeyrek, yarım ve dörtte üç çevrilerek denenir ve en iyi konum korunur: yan çekilmiş bir fotoğraf ya da ters beslenmiş bir tarama artık saçmalık olarak dönmez. Uzun sayfalar metin satırlarının arasından kesilir, hiçbirinin içinden değil ve her şeridin okumaları kendi başına karşılaştırılır; böylece uzun bir sayfa satır satır denetlenir. `handwriting-words.txt` içindeki adlar, okuma onları ayrık imlerle ya da bir harf hatalı yazdığında sizin yazımınıza geri döndürülür, Rumence ș ve ț her zaman virgüllü çıkar (asla çengelli değil), modelin gevezeliği, sonsuz tekrar ve görünmez karakterler kaldırılır ve istem artık dilin yazısını ve eski imlasını bilir (Almanca için Kurrent, daha eski Rumence). En dikkatli okuma için `COLI_HANDWRITING_QUALITY=max` ayarlayın: üçüncü, yüksek karşıtlıklı bir okuma; üçü de farklı biçimde istenir (harf harf, önce rakamlar ve tarihler) ve bir oylama yapılır.

## 0.2.0-alpha.3 ile alpha.12 arasındaki yenilikler

- **Süzgeçler doğrudan arama kutusunda** — Sözcüklerinizin yanına `ext:pdf`, `path:contracts`, `size:>1mb`, `after:2025-01`, `before:2025-06-30` veya `re:INV-\d+` (düzenli ifade) yazın; sonuçlar daralır. Web sayfasında, komut satırında ve API üzerinden çalışırlar.
- **Smart search** — “Smart search” kutusunu işaretleyin; yerel yapay zekânız birkaç eş anlamlı ve ilgili sözcük ekler (düz bir OR olarak, böylece tam eşleşmeler yine en üstte yer alır). Eklenen sözcükler kutunun altında gösterilir. Çalışan bir motor yoksa normal aramayı alırsınız.
- **Tek soruluk sohbet** — “Each question on its own” kutusunu işaretleyin; sohbet önceki soruları unutur: her yanıt yalnızca belgelerinizden, kaynaklarıyla birlikte gelir.
- **Diğer yapay zekâ uygulamaları için bir MCP sunucusu** — `cartacolibri mcp`, diğer yapay zekâ uygulamalarının kütüphanenizde arama yapmasını, bir belgeyi okumasını ve onun hakkında Model Context Protocol üzerinden soru sormasını sağlar. Yalnızca okuma yapar, bilgisayarınızda çalışır ve yalnızca aramanın döndürdüğü belgelere ulaşır.
- **Nelerin yeni olduğuna dair bir özet (digest)** — `cartacolibri digest NAME`, kayıtlı bir aramayı yeniden çalıştırır ve yalnızca geçen seferden beri ortaya çıkan belgeleri bildirir. Saatlik tekrar için `--every 60`, bir dosyaya eklemek için `--out report.md` ve yerel yapay zekâdan kısa bir özet almak için `--summarize` ekleyin.
- **Bir yanıta ne kadar güveneceğinizi bilin** — Her sohbet yanıtı artık bir “Grounding” puanı gösterir: her cümlenin atıf yaptığı kaynaklarda gerçekte ne kadarının bulunduğu; iki kez kontrol edilecek cümleler ve hiçbir kaynakta geçmeyen sayılarla birlikte.
- **İki belgeyi karşılaştırın, her adı ve sayıyı görün** — İki belge işaretleyip “Compare 2” düğmesine basın; iki sürüm arasında nelerin farklı olduğunu cümle cümle görün. “Names & numbers”, kütüphaneniz boyunca her e-postayı, bağlantıyı, para tutarını, tarihi ve telefon numarasını ve nerede göründüğünü listeler. Komut satırında: `compare` ve `entities`.
- **Çelişkileri yakalayın, konu haritasını görün, nelerin değiştiğini izleyin** — “Conflicts”, farklı belgelerde bir sayı veya tarih dışında uyuşan cümleleri listeler (500 ve 550). “Topic map” belgelerinizi ne hakkında olduklarına göre gruplar. “What's new” bir tarihten bu yana nelerin değiştiğini listeler. Komut satırında: `conflicts`, `topics`, `changes --since`.
- **Kendi metninizi kütüphanenize karşı doğrulayın** — Bir taslağı “Fact-check my text” içine yapıştırın; her cümle desteklenen, kısmen desteklenen, sayılar farklı veya bulunamadı olarak işaretlenir ve belgelerinizden en iyi kanıt gösterilir. “Dossier”, kütüphanenizin bir ad veya terim hakkında söylediği her şeyi tarihleri ve tutarlarıyla birlikte toplar. Diğer yapay zekâ uygulamaları ikisine de MCP sunucusu üzerinden ulaşır.
- **Bir zaman aralığı hakkında sorun ve özetleri e-posta dosyası olarak alın** — Sohbette “Documents from … to …” seçeneğini seçin; yanıt yalnızca o dönemde değiştirilen belgelerden gelir (CLI: `chat --since --until`). Konu haritası artık tıklayabileceğiniz bir baloncuk resmidir. `digest --mail-to you@example.org` her raporu ayrıca giden kutusu klasörüne bir e-posta dosyası olarak kaydeder; bilgisayarınızın kendi posta programına devretmek için `--sendmail` ekleyin. Bundan başka hiçbir şey bilgisayarınızdan çıkmaz.
- **Bildiğiniz sohbet hizmetlerini bağlayın ve karşılaştırın** — `cartacolibri providers` Ollama, LM Studio, Mistral, OpenAI, Gemini, Cohere, NVIDIA, Claude ve Meta’yı listeler; `--provider NAME:MODEL` sohbette ve görevlerde birini kullanır, `versus` ise aynı pasajlar üzerinde aynı soruyu birkaçına sorar. Bulut hizmetleri `--allow-cloud` ve bir anahtar gerektirir, çünkü pasajlarınız onlara gönderilir.
- **Sohbet geçmişi ve web-grab tarayıcısına bir düğme** — Sohbetin altında artık geçmiş konuşmalarınızın bir listesi var: bunlarda arama yapın, okumak için birini açın ve kaldığınız yerden sürdürün, birini ya da hepsini silin. Yalnızca tarayıcınızda saklanırlar. “Bring things in” içinde yeni bir düğme, web-grab tarayıcısını aynı kütüphane üzerinde açar. Tüm geçmişi tek dosya olarak kaydedip geri de aktarabilirsiniz; bu, Colibri Companion’un kullandığı açık biçimin aynısıdır ([docs/CHAT-HISTORY.md](../CHAT-HISTORY.md)).
- **LegatorOCR ile OCR, “Delete selected”, okunabilir atlama gerekçeleri** — Taramalar ve fotoğraflar artık Colibri Companion’un kullandığı aynı program olan LegatorOCR ile okunabiliyor (tesseract hâlâ çalışıyor). Yeni bir “Delete selected” düğmesi, `cartacolibri forget` ve atlanan dosyaların yanındaki bir ✕, dosyalara dokunmadan onları kütüphaneden kalıcı olarak çıkarır. Bir dosyanın atlanma gerekçeleri artık sizin dilinizde görünür ve 80 MB boyut sınırı CARTACOLIBRI_MAX_FILE_MB ile yükseltilebilir.
- **Kopyaları bulun ve kütüphanenizi bir zaman çizelgesi olarak okuyun** — “Duplicates”, birbirinin kopyası ya da neredeyse kopyası olan belgeleri, ne kadar benzediklerini göstererek listeler. “Chronology”, kütüphanenizin tarih içeren her cümlesini, geldiği belgeyle birlikte zaman sırasına koyar. Komut satırında: `dupes`, `chronology`.
- **Anlama göre arayın, aramanızı ölçün, daha fazla biçim** — `embed`, yerel motorunuzun gömme (embedding) modeliyle anlam aramasını hazırlar; ardından `search --mode hybrid` sorunuzdan farklı sözcükler kullanan metinleri bulur ve `eval` her kipin beklediğinizi ne kadar iyi bulduğunu ölçer. Yeni biçimler: tar ve tar.gz, OpenDocument sayfaları ve slaytları, makro etkin Office dosyaları ve antiword, catdoc veya LibreOffice üzerinden eski doc, xls ve ppt. Tüm kütüphane araçları (adlar ve sayılar, kopyalar, çelişkiler, konular) 20.000 belgede dakikalardan bir saniyenin altına indi ve süzgeçler artık tüm kütüphaneyi görüyor.
- **Doğruyu söyleyen düğmeler ve artık 10 dakikalık kesinti yok** — “Open the web-grab browser” artık tarayıcının gerçekten açıldığını denetler ve açılmadıysa verdiği gerekçeyi gösterir. OCR seçeneklerinin yanındaki yeni bir “Open LegatorOCR” düğmesi LegatorOCR penceresini açar. Uzun bir görev ya da sohbet (büyük bir grupta büyük bir model birçok dakika sürebilir) artık 10 dakika sonra sayfa tarafından “The operation was aborted” iletisiyle durdurulmuyor: yalnızca motorun kendi sınırı geçerli ve bir zamanlayıcı ne kadardır çalıştığını gösteriyor.
- **LegatorOCR yolunu bulur ve geniş taramaları bütün okur** — CartaColibri artık LegatorOCR’ı kendi yanında, bir `App` klasöründe ve açılmış bir indirmenin klasörlerinde arıyor ve yeniden başlatmadan eklediğiniz bir kopyayı fark ediyor. Geniş JPG taramalar artık ikiye kesilmiyor, böylece satır kaybı olmuyor ve taranmış PDF’ler poppler kurulu olsa bile OCR ile okunuyor. “Open LegatorOCR” ayrıca kütüphanenize ait bir `from-legatorocr` klasörü oluşturur: oraya bir PDF ya da metin kaydedin, bir sonraki dizinlemede kütüphaneye katılır.
- **LegatorOCR’dan doğrudan kütüphanenize kaydedin** — LegatorOCR CartaColibri’den açıldığında, File menüsü artık “Save PDF to the CartaColibri library” seçeneğini sunuyor. PDF, dosya iletişim kutusu olmadan kütüphanenizin `from-legatorocr` klasörüne gider (var olan bir ada -2, -3, … eklenir; böylece hiçbir şey ezilmez) ve diğerleriyle birlikte dizinlenir. Bunun için yeni menü öğesini içeren bir LegatorOCR sürümü gerekir; eskileri yine çalışır, yalnızca o klasöre elle kaydedersiniz.
- **Kütüphaneyi ve sonuçları herhangi bir sütuna göre sıralayın** — Sıralamak için kütüphane listesinde ya da arama sonuçlarında bir sütun başlığına tıklayın: ada göre A’dan Z’ye, türe, boyuta (en büyük önce) veya konuma göre. İkinci tıklama sırayı tersine çevirir, üçüncü tıklama özgün sırayı geri getirir (sonuçlar için: alaka düzeyine göre). Başlıktaki ok yönü gösterir, başlıklar klavyeyle çalışır (Tab, sonra Enter veya Boşluk) ve ekran okuyucular sırayı duyurur.
- **LegatorOCR’ın kaydettikleri kendiliğinden kütüphaneye katılır ve belgeleri yeniden adlandırabilirsiniz** — LegatorOCR’ın kütüphanenin `from-legatorocr` klasörüne kaydettiği dosyalar artık otomatik olarak alınır: dosya tamamlandıktan birkaç saniye sonra dizinlenir ve listede görünür, ve bir ileti kaç dosyanın geldiğini söyler. “Update index” düğmesine basmaya gerek yok. Delete selected yanındaki yeni bir Rename düğmesi dosyanın kendisini kendi klasöründe yeniden adlandırır (uzantı korunur, alınmış bir ad reddedilir) ve kütüphane girdisi ile onu listeleyen her grup bunu izler; böylece hiçbir şey yeniden dizinlenmez.
- **El yazısı mektupları okuyun ve yalnızca olayları tutun** — “Read handwriting” seçeneğini açın (yan panelde ya da `--handwriting` veya `CARTACOLIBRI_HANDWRITING=1` ile); el yazısı mektupların fotoğrafları veya taramaları sizin kendi yapay zekâ motorunuza gönderilir, o da resme bakıp metni yazar; bu metin dizinlenir ve herhangi bir belge gibi aranabilir. Model resimleri göremiyorsa olağan OCR kullanılır. Yeni bir görev olan Letters: events only (`cartacolibri task letters`), yalnızca olanları — kim, ne, ne zaman, nerede — tutan bir özet yazar ve selamları, duyguları ve görüşleri dışarıda bırakır; modelin okuyamadığı bir sözcük [illegible] olarak kalır ve asla tahmin edilmez. Model, motorunuzun listelediği ilk modeldir ya da `COLI_VISION_MODEL`. En iyi okumayı sağlamak için resim önce düzeltilir ve gölgeleri dengelenir, uzun sayfalar çakışan şeritlere kesilir, her sayfa iki kez okunur (iyileştirilmiş ve düz) ve iki okuma sözcük sözcük karşılaştırılır; kuşkulu sözcükler [?word] ile işaretlenir ve adlar, sayılar ve tarihler asla tahmin edilmez. Motorunuzun listelediği en iyi görüntü modeli kendiliğinden seçilir, `handwriting-words.txt` içindeki (CartaColibri veri klasöründe, her satırda bir tane) ad ve yer listesi modelin onları doğru yazmasına yardım eder, `COLI_HANDWRITING_LANG` ona dili söyler ve her okuma saklanır; böylece bir sayfa asla iki kez okunmaz. TIFF ve BMP resimleri de çalışır ve `COLI_HANDWRITING_QUALITY=fast` özeni hız ile takas eder. Resimler yalnızca bu bilgisayardaki ya da yerel ağınızdaki bir motora gider (başka her yer `COLI_ALLOW_CLOUD=1` gerektirir), boş bir sayfa asla modele gönderilmez ve yarıda başarısız olan bir sayfa kaldığı yerden sürer.

## 0.2.0-alpha.2 sürümündeki yenilikler

- **Motor adresi sorunsuz çalışıyor** — `http://127.0.0.1:8000` ve `http://127.0.0.1:8000/v1` ikisi de geçerlidir. CartaColibri model listesini `/v1/models` adresinden okur, yüklü modeli kendisi seçer ve artık bir `/health` sayfasına ihtiyaç duymaz. Bu, “AI engine not running (404)” iletisini giderir.
- **Yapay zekânızı kendisi bulur** — CartaColibri bu bilgisayarda çalışan bir motor arar: önce Colibri Companion’un kendi ayarlarına, bir keşif dosyasına, sonra olağan yerel bağlantı noktalarına (8000, 8080, 11434, 1234, 8001, 5000) bakar. Yalnızca geri döngü (loopback) adreslerine bakılır. Bulunanı görmek için ⚙ simgesini açın ya da “Start Colibri Companion” düğmesine basın.
- **Canlı durum ve hız** — Üst bilgi çalışan modeli ve otomatik bulunup bulunmadığını gösterir, birkaç saniyede bir yenilenir. Her yanıtın altında kullanılan belirteçleri (token) ve hızı görürsünüz; saniyede 3 belirtecin altında daha küçük bir model seçmeniz için bir ipucu çıkar. İstekler motora tek tek gider.
- **İçe aktarma iletişim kutusundan web sayfaları** — “Bring things in” içinde haber akışlarının yerini web-grab aldı: bir adres yapıştırın ve sayfayı kütüphanenizde kendi içinde tam tek bir HTML veya MHTML dosyası olarak kaydedin. Akışlar hâlâ orada, katlanmış durumda.
- **web-grab tarayıcısında üç düğme** — “Save to folder” metin kopyasını kütüphanenizde tutar, “Grab website HTML” sayfayı kaydeder (MHTML için Shift+tıklama), “PDF” sayfayı PDF olarak yazdırır. PDF, Linux’ta sessizdir; Windows ve macOS’ta yazdırma iletişim kutusu açılır ve “Save as PDF” seçeneğini seçersiniz.
- **Kaydedilen sayfalar aranabilir** — `.mhtml` ve `.html` dosyaları doğru karakter kümesiyle dizinlenir; böylece kaydedilmiş bir sayfa herhangi bir belge gibi bulunur. Bir sayfanın özel adreslerde bulunan parçaları asla getirilmez ya da bağlanmaz.

## Hızlı başlangıç

Derleyin (ya da taşınabilir zip dosyasını alın) ve yerel sayfayı başlatın. Yapay zekâ görevleri için ayrıca RAM’inize uyan bir modelle Colibrì motorunu çalıştırın (belgelerine bakın):

```bash
git clone https://github.com/chiuta/CartaColibri
cd CartaColibri
cargo build --release                       # Rust 1.90+, or use the portable zip
./target/release/cartacolibri serve         # then open http://127.0.0.1:8765/
coli web --model ~/colibri-models/<model>   # Colibrì engine, only for the AI tasks
```

Ya da komut satırını kullanın; denemek için model gerekmez (`--mock` çevrimdışı bir yedektir):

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
| `start [--folder F] [--port N] [--no-open] [--no-serve]` | Yönlendirmeli başlangıç: bir klasör seçer, dizinler, web sayfasını açar. |
| `doctor` | Motoru, OCR’ı, PDF araçlarını, diski ve bağlantı noktasını denetler ve her sorun için tam çözümü yazdırır. |
| `add FOLDER`, `remove FOLDER`, `folders`, `index [FOLDER]`, `problems` | Bir klasörü kaydeder veya unutturur (dosyalara asla dokunulmaz), klasörleri listeler, yeniden dizinler ve okunamayan dosyaları listeler. |
| `watch [--interval S]` | Dizini güncel tutar: klasörleri her S saniyede bir yeniden tarar. |
| `search QUERY [--ext pdf,txt] [--min-kb N] [--max-kb N] [--path P] [--group G] [--mode bm25\|semantic\|hybrid] [--json]` | Kütüphanede arama yapar. Sözcükler, "ifadeler", önek*, AND/OR/NOT ve doğrudan sorgunun içinde süzgeçler: `ext:pdf` `path:contracts` `size:>1mb` `after:2025-01` `before:2025-06-30` `re:INV-\d+`. |
| `list [--group G] [--json]`, `group set/list/show/rm/from-search` | Belgeleri listeler; gruplar, arayabileceğiniz ya da hakkında soru sorabileceğiniz adlandırılmış belge kümeleridir. |
| `summarize`, `extract`, `synthesize` (`task` ile aynı seçenekler, ayrıca `--fields`) | Üç ana görevin kısayolları: her belgeyi özetle, alanları çıkar veya birkaçını tek bir yanıtta birleştir. |
| `grab URL`, `bookmarklet` | Bir web sayfasını kütüphaneye kaydeder (HTML, MHTML veya PDF); yer imi betiği bunu herhangi bir tarayıcıdan yapar. |
| `serve [--port N] [--url ENGINE]` | Web sayfasını bu bilgisayarda başlatır (http://127.0.0.1:PORT). |
| `completions bash\|zsh\|fish\|powershell`, `import-json FILE` | Kabuğunuz için bir sekme tamamlama betiği yazdırır; JSON olarak dışa aktarılan etiketleri, yıldızları, notları ve grupları yeniden içe aktarır. |
| `task NAME [request] --group G \| --tag T \| --query Q [--mock] [--verify] [--lang xx] [--save md\|html\|txt]` | 14 görev (compare, timeline, glossary, outline, actions, faq, flashcards, quiz, translate, explain, contradictions, summarize, extract, synthesize); `--verify`, `[S#]` atfını metnin desteklemediği cümleleri işaretler |
| `chat [--group G] [--since DATE] [--until DATE] [--lang xx] [--fallback]` | kütüphaneniz üzerinde çok turlu sorular; yanıtlar atıflıdır ya da “belgelerinizde bulunamadı” der |
| `tag add/rm/list/show`, `star [--off]`, `note` | kendi düzenlemeniz, yeniden dizinlemeden etkilenmez |
| `saved add/list/run/rm` | kayıtlı aramalar / akıllı koleksiyonlar |
| `recent`, `related PATH` | yakın zamanda açtıklarınız; benzer belgeler |
| `export [--saved NAME] --format md\|csv\|json\|zip` | bir grubu, etiketi veya kayıtlı aramayı atıflarla paylaşır |
| `backup OUT [--index]`, `backup-check ZIP`, `restore ZIP` | sağlama toplamlı tek dosyalık yedek; denetle; geri yükle |
| `verify [--repair]` | dizini denetler; `--repair` ile dosyalarınızdan yeniden oluşturur |
| `stats`, `timeline` | kütüphaneniz hakkında sayılar; aya göre belgeler |
| `import PATH` | yer imleri `.html`, Obsidian klasörü, `.bib`, Pocket/Raindrop `.csv`, Evernote `.enex` |
| `feeds add/list/rm/poll`, `feeds opml-import/opml-export` | not olarak kaydedilen RSS/Atom abonelikleri |
| `webwatch`, `history` | fark gösteren izlenen web sayfaları; isteğe bağlı gezinti geçmişi |
| `forget PATH… \| --list \| --undo PATH…` | Dosyaları kütüphaneden kalıcı olarak çıkarır (web sayfasındaki “Delete selected” ile aynı): dosyalara asla dokunulmaz ve yeniden dizinleme onları geri getirmez. `--list` bunları gösterir, `--undo` onları yeniden içeri alır. |
| `providers [--json]` | Bağlayabileceğiniz sohbet hizmetlerini (Ollama, LM Studio, Mistral, OpenAI, Gemini, Cohere, NVIDIA, Claude, Meta) ve hangilerinin hazır olduğunu listeler. Birini `chat`, `task`, `summarize`… komutlarında `--provider NAME[:MODEL]` ile kullanın; bulut olanlar ayrıca `--allow-cloud` ve bir anahtar gerektirir, çünkü pasajlarınız onlara gönderilir. |
| `versus "QUESTION" [--providers mock,colibri,ollama:llama3.2,mistral:MODEL…] [--group G] [--lang xx] [--allow-cloud] [--json]` | Birkaç modele aynı pasajlar üzerinde aynı soruyu sorar ve bunları karşılaştırır: süre, uzunluk, atıflar ve kaç atfın desteksiz göründüğü, ardından her yanıt. |
| `digest NAME [--every MIN] [--out FILE.md] [--summarize] [--all] [--mail-to ADDR [--sendmail]]` | Kayıtlı bir aramayı yeniden çalıştırır ve yalnızca geçen seferden beri yeni olan belgeleri bildirir; tekrarlar, bir dosyaya ekler, yerel yapay zekânızla özetler ya da giden kutusu klasörüne bir e-posta dosyası kaydeder. |
| `entities [--kind email\|url\|money\|date\|phone] [--group G] [--json]` | Belgelerinizin andığı her e-posta, bağlantı, para tutarı, tarih ve telefon numarası, göründükleri belgelerle birlikte. |
| `compare A B [--json]` | İki belgeyi cümle cümle karşılaştırır: ne kadar benzedikleri ve yalnızca birinde olanlar (A ve B yollar ya da yollarının sonlarıdır). |
| `conflicts [--group G] [--json]` | Farklı belgelerde bir sayı veya tarih dışında uyuşan cümle çiftleri (500 ve 550): denetlenecek adaylar, hüküm değil. |
| `dupes [--group G] [--min 0.6] [--json]` | Birbirinin kopyası ya da neredeyse kopyası olan belgeleri (dışa aktarımlar, taslaklar, iki kez kaydedilmiş aynı dosya) bulur; ne kadar benzedikleri ve küçüğünün ne kadarının ötekinin içinde olduğuyla birlikte. |
| `chronology [--group G] [--limit N] [--json]` | Kütüphanenin tarih içeren her cümlesi zaman sırasıyla, geldiği belgeyle birlikte (tarihler 2025-03-12, 12.03.2025 veya 12/03/2025 biçiminde, önce gün; ya da 8 dilden herhangi birinde ay adıyla: 12 March 2025, 12 martie 2025). Aylık belge sayısı `timeline` komutudur. |
| `embed [--embed-model M] [--batch 32] [--limit N] [--reset] [--mock] [--json]` | Anlam aramasını hazırlar: yerel motorunuzun gömme modeli her pasajı kütüphanenin kendi dizininde saklanan bir vektöre dönüştürür. Artımlıdır (yalnızca yeni veya değişmiş pasajlar), yeniden başlatılabilir (`--limit`) ve hiçbir şey makinenizden çıkmaz. Ardından `search --mode semantic` veya `--mode hybrid` (sözcükler ve anlam kaynaştırılmış) sorunuzdan farklı sözcükler kullanan metinleri bulur. |
| `eval FILE [--modes bm25,semantic,hybrid] [--json]` | Aramanın beklediğinizi ne kadar iyi bulduğunu ölçer. FILE, beklenen dosyalarla birlikte satır başına bir soru içerir (`question<TAB>file1,file2`) ya da JSON’dur (`[{"q": "...", "expect": ["lease.txt"]}]`). Her kip için hit@1, hit@5, hit@10 ve MRR değerlerini ve bulunamayan soruları yazdırır. |
| `topics [--json]` | Belgeleri ne hakkında olduklarına göre (en belirgin sözcüklerine göre) gruplar. |
| `dossier TERM [--json]` | Kütüphanenin bir ad veya terim hakkında söylediği her şey: belge başına pasajlar ve bunlarda bulunan tarihler ile tutarlar. |
| `changes --since DATE [--json]` | Bir tarihten (YYYY, YYYY-MM veya YYYY-MM-DD) bu yana değiştirilen belgeler, en yeni önce. |
| `factcheck FILE\|- [--json]` | Kendi metninizi kütüphaneye karşı denetler: her cümle desteklenen, kısmen desteklenen, sayılar farklı veya bulunamadı olarak işaretlenir ve en iyi kanıt gösterilir. |
| `mcp [--url ENGINE] [--mock]` | Diğer yapay zekâ uygulamalarının kütüphanenizde arama yapıp okuyabilmesi, sorabilmesi, doğruluk denetimi yapabilmesi ve dossier arayabilmesi için stdio üzerinden MCP sunucusu (yalnızca okuma). |

## Nasıl bir araya gelir

Katman 0 — klasörleriniz (yalnızca okuma) → RAG-fetch — dizin, arama, gruplar → RAG-CARTA — Colibrì motoru üzerinden yapay zekâ görevleri.

## Sık sorulan sorular

**“Yerel” ne demek?**  
Her şey kendi bilgisayarınızda çalışır: sayfa, arama dizini ve yapay zekâ modeli. Ağ kablosu çekiliyken de çalışır. Tek istisna, istediğiniz web sayfalarını getiren web-grab’dır.

**Verilerim bir yere gönderiliyor mu?**  
Hayır. Bulut yok, hesap yok, telemetri yok ve analitik yok. Makinenizden çıkan tek trafik, web-grab’dan açıkça getirmesini istediğiniz web sayfalarıdır. Ayrıntılar “Gizlilik ve güvenlik” bölümünde.

**Colibrì çalışmıyor. Yine de kullanabilir miyim?**  
Evet. Library ve arama hiçbir zaman model gerektirmez. Özetleme, çıkarma ve sentezleme için **Offline mode (no model)** kutusunu işaretleyin (komut satırında `--mock`): dosyalarınızdan atıflarla birlikte oluşturulmuş sade bir yanıt alırsınız, ancak gerçek yapay zekâ anlatımı olmaz. Gerçek yanıtlar için Colibrì motorunu başlatın.

**Colibrì nedir ve ona ihtiyacım var mı?**  
[Colibrì](https://github.com/JustVugg/colibri), dil modelini çalıştıran ayrı bir yerel motordur. Ona yalnızca yapay zekâ yanıtları için ihtiyacınız var. Dosyası boş RAM’inizden küçük bir model seçin ve küçük bir modelle başlayın. Colibrì’nin kendi belgelerine bakın.

**Hangi dosyaları okuyabilir?**  
Metin ve notlar (txt, md, rst, log, csv, json, yaml, html, rtf), PDF, Word, OpenDocument, PowerPoint ve Excel dosyaları (docx, odt, pptx, xlsx), epub ve OCR açıkken görüntüler ile taranmış PDF’ler. Ayrıca e-posta (eml, mbox), takvimler ve kişiler (ics, vcf), zip, tar ve tar.gz arşivleri, OpenDocument sayfaları ve slaytları (ods, odp) ve antiword, catdoc veya LibreOffice kuruluysa eski doc, xls ve ppt dosyaları.

**Belge taramaları ve fotoğrafları ne olacak?**  
OCR’ı açın (`--ocr` veya `CARTACOLIBRI_OCR=1`). Bilgisayarınızda `tesseract` kurulu olmalı, taranmış PDF’ler için ayrıca `pdftoppm`. Sayfa, tesseract eksik olduğunda size söyler.

**Nasıl güncellerim?**  
Taşınabilir sürüm: daha yeni zip dosyasını indirip açın. Kaynaktan: `git pull`, ardından `cargo build --release`. `~/.cartacolibri` içindeki verileriniz yerinde kalır ve dizin kendiliğinden, yalnızca değişenler için yenilenir.

**Her şeyi nasıl kaldırırım?**  
Program klasörünü silin, sonra durum klasörü `~/.cartacolibri` dizinini (ya da `CARTACOLIBRI_HOME` nereyi gösteriyorsa orayı) silin. Hepsi bu: kendi belgelerinize hiç dokunulmadı.

**Windows veya macOS’ta özel bir şey var mı?**  
Taşınabilir zip ikisi için de var, ancak en iyi sınanmış sistem Linux’tur. web-grab tarayıcısı CI’da Windows ve macOS için derlenir ve orada hiç elle çalıştırılmamıştır. Windows için WebView2 çalışma zamanı gerekir. Sisteminiz indirilmiş bir programı açmayı onaylamanızı isterse, yalnızca onu projenin sayfasından aldıysanız onaylayın.

**Neden “alpha”?**  
Çünkü genç: çekirdek çalışır ve sınanmıştır, ama her sistemde değil ve GitHub’daki otomatik denetimler henüz doğrulanmış değil. Pürüzler bekleyin ve bize bildirin.

**Yalnızca sözcüklerle değil, anlama göre de arayabilir mi?**  
Evet, isteğe bağlı olarak. `cartacolibri embed` komutunu bir kez çalıştırın: yerel motorunuzun gömme modeli her pasajı sayılara dönüştürür ve kendi dizin dosyanızda saklar (sonradan yalnızca yeni veya değişmiş pasajlar yeniden yapılır). Ardından `search --mode hybrid` (ya da `semantic`) sorunuzdan farklı sözcükler kullanan bir metni bile bulur. Motorda bir gömme modeli gerekir (Ollama için: `ollama pull nomic-embed-text`). Biri yoksa sözcük araması tıpkı eskisi gibi çalışır. `cartacolibri eval` her kipin beklediğinizi ne kadar iyi bulduğunu ölçer.

**Neler yapamaz?**  
Kendi başına eylemde bulunan ajanları, web araması, kullanıcı hesapları, telefon uygulaması ve bilgisayarlar arasında eşitleme yoktur. Sözcük araması kesindir, ancak içgörü araçları (çelişkiler, kopyalar, kronoloji, adlar ve sayılar) anlayışa değil sözcük ve sayı kurallarına dayanır: kontrol edilecek şeylere işaret ederler, hüküm değillerdir. Yanıtlar, yerelde çalıştırdığınız model kadar iyidir. 8 çeviri anadili konuşanlarca denetlenmedi ve proje alpha aşamasındadır. .msg ve .pst biçimindeki posta okunmaz (.eml veya .mbox olarak dışa aktarın) ve ses ile video yazıya dökülmez.

**Etiketler, yıldızlar ve notlar yeniden dizinlemeden nasıl sağ çıkar?**  
Arama dizininde saklanmazlar. `<home>` klasörünüzde, her belgenin yoluna bağlı, `organize.json` adlı kendi küçük dosyalarında yaşarlar. Bu yüzden **Update index**, tam yeniden dizinleme ve hatta (dizini yeniden oluşturan) **Check/Repair** bile onlara dokunmaz. Bir dosyayı yeniden adlandırır ya da taşırsanız yeni bir belge sayılır; bu yüzden etiketler eski yolda kalır.

**Nasıl yedekler ve geri yüklerim?**  
**Stats** bölümünü açın ve **Download a backup** düğmesine basın (dizini de eklemek için kutuyu işaretleyin) ya da `cartacolibri backup my.zip` komutunu çalıştırın. Bu, etiketlerinizi, notlarınızı, gruplarınızı, kayıtlı aramalarınızı ve içe aktarılan notlarınızı içeren, sağlama toplamlı tek bir zip dosyasıdır; orijinal belgelerinizi asla içermez. `cartacolibri backup-check my.zip` onu sınar ve `cartacolibri restore my.zip` her şeyi yerine koyar. Zip dosyasını bu bilgisayardan başka bir yerde saklayın.

**Yer imlerini, Obsidian’ı veya Zotero’yu nasıl içe aktarırım?**  
Library içinde **Bring things in** düğmesine tıklayın ya da `cartacolibri import PATH` komutunu çalıştırın. Tarayıcı yer imi dışa aktarımını (`.html`), bir Obsidian kasası klasörünü, bir Zotero/BibTeX `.bib` dosyasını, Pocket veya Raindrop `.csv` dosyalarını ve Evernote `.enex` dışa aktarımlarını anlar. Her öğe, kütüphanenizde arayabileceğiniz, etiketleyebileceğiniz ve atıf yapabileceğiniz küçük bir not olur. Orijinalleriniz yalnızca okunur.

**Akışlar nasıl çalışır?**  
**Bring things in → News feeds** içinde bir RSS veya Atom adresi yapıştırın ve **Subscribe** düğmesine basın. **Check now** düğmesine bastığınızda (ya da `cartacolibri feeds poll` komutunu çalıştırdığınızda) yeni öğeler not olarak kaydedilir ve dizinlenir; böylece onlarda arama yapabilir ve onlar hakkında soru sorabilirsiniz. Arka planda kendiliğinden hiçbir şey çalışmaz. Aboneliklerinizi OPML olarak içeri ve dışarı aktarabilirsiniz.

**“verify citations” ne yapar?**  
Yapay zekâ yanıt verdikten sonra CartaColibri her cümleyi yeniden okur. Bir cümlenin `[S#]` atfı yoksa ya da atıf yapılan kaynak cümlenin söylediğini gerçekte içermiyorsa, cümle `[unsupported]` olarak işaretlenir. Bu hızlı bir güvenlik ağıdır, garanti değildir: önemli her şey için yine de kaynağı açın.

**Bir web sayfası neden reddedildi?**  
web-grab yalnızca herkese açık sayfaları getirir. Kendi makinenizdeki ya da özel ağınızdaki adresler (`localhost`, `192.168.x.x`, `10.x.x.x` ve benzerleri) reddedilir; böylece bir web sayfası onu iç hizmetlerinizi okumaya asla kandıramaz. Gerçekten istiyorsanız, örneğin kendi intranetiniz için, CartaColibri’yi `CARTACOLIBRI_GRAB_LOCAL=1` ile başlatın.

## Bir şeyler ters gittiğinde

Önce `cartacolibri doctor` komutunu deneyin: kurulumunuzu denetler ve neyi düzeltmeniz gerektiğini söyler.

| Belirti | Olası neden | Ne yapmalı |
|---|---|---|
| `cartacolibri: command not found` | Programın klasörü PATH’inizde değil. | Tam yoluyla çalıştırın, örneğin `./target/release/cartacolibri`, ya da taşınabilir zip dosyasındaki başlatıcıyı kullanın. |
| Sayfa `http://127.0.0.1:8765/` adresinde açılmıyor | Yerel sayfa çalışmıyor ya da bağlantı noktası dolu. | `cartacolibri start` komutunu çalıştırın. Bağlantı noktası meşgulse `cartacolibri serve --port 8766` komutunu çalıştırın ve o adresi açın. |
| Neyin yanlış olduğunu bilmiyorsunuz | Kurulumda bir şey eksik. | `cartacolibri doctor` komutunu çalıştırın: kurulumu denetler ve neyi düzeltmeniz gerektiğini söyler. |
| Yapay zekâ görevleri Colibrì’ye ulaşamadığını söylüyor | Colibrì motoru çalışmıyor ya da başka bir adreste dinliyor (varsayılan `http://127.0.0.1:8000`). | Başlatın (`coli web --model ~/colibri-models/<model>`) ya da adresini `--url` ile verin. Bu arada **Offline mode (no model)** kutusunu işaretleyin. |
| Yeni dosyalar aramada görünmüyor | Dizin onları henüz görmedi. | **Update index** düğmesine tıklayın ya da `cartacolibri index` komutunu çalıştırın. `cartacolibri watch` onu otomatik olarak güncel tutar. |
| Bazı dosyalar “Files skipped” altında listeleniyor | Bozuk, korumalı, desteklenmeyen ya da tarama olabilirler. | Nedenini görmek için `cartacolibri problems` komutunu çalıştırın. Taramalar için OCR’ı açın. |
| Taramalar ve görüntüler metin vermiyor | OCR kapalı ya da `tesseract` kurulu değil. | `tesseract` (ve PDF’ler için `pdftoppm`) kurun ve `--ocr` ekleyin ya da `CARTACOLIBRI_OCR=1` ayarlayın. |
| Yanıt NOT FOUND diyor | Seçilen dosyalar onu içermiyor. Bu kasıtlıdır: asla tahmin yürütmez. | Doğru grubun seçili olduğunu denetleyin, soruyu yeniden ifade edin ya da eksik dosyaları gruba ekleyin. |
| web-grab tarayıcısı açılmıyor | Bir sistem bileşeni eksik. | Linux: `libwebkit2gtk-4.1` kurun. Windows: WebView2 çalışma zamanını kurun. Bu arada `cartacolibri grab URL` onsuz çalışır. |
| Kendi betiğiniz `403 missing X-Colibri-UI header` alıyor | Bu bir güvenlik denetimidir, hata değil. | `/carta/*` adresine yaptığınız her çağrıyla `X-Colibri-UI: 1` başlığını gönderin. |
| Dizin bozuk görünüyor: tuhaf sonuçlar, eksik dosyalar, veritabanıyla ilgili bir hata | Dizin dosyası zarar gördü (örneğin bir çökme ya da dolu bir disk nedeniyle) ya da klasörlerinizle uyumsuz hale geldi. | **Stats** bölümünü açın, **Check the index** ve ardından **Repair the index** düğmesine basın ya da `cartacolibri verify --repair` komutunu çalıştırın. Dizini dosyalarınızdan yeniden oluşturur; etiketleriniz, notlarınız ve gruplarınız korunur. |
| Bir dosya “çok yavaş” olduğu için atlandı | Okuması zaman sınırından (varsayılan 120 saniye) uzun sürdü; genellikle çok büyük ya da bozuk bir PDF veya çok büyük bir tarama. | Sınırı yükseltin, örneğin `CARTACOLIBRI_EXTRACT_TIMEOUT=600`, sonra **Update index**. Ya da dosyayı bölün / yeniden dışa aktarın. Gerekçe “Files skipped” altında gösterilir. |
| “AI engine not running … (404)” | Adres motor olmayan bir şeye işaret ediyor ya da hiçbir model yüklü değil. | ⚙ simgesini açın, “Find the engine” düğmesine basın ve listelediği adresi seçin; hem `…:8000` hem de `…:8000/v1` çalışır. Colibri Companion’da bir modelin yüklü olduğundan emin olun. |

## Sade sözcüklerle sözlük

- **Index** — Dosyalarınızın içindeki sözcüklerin bir kataloğu; aramalar her şeyi yeniden okumak yerine göz açıp kapayıncaya kadar sürsün diye tutulur.
- **RAG** — “Retrieval-augmented generation” (almayla güçlendirilmiş üretim): önce dosyalarınızda ilgili pasajları bulun, sonra yapay zekânın yalnızca onları kullanarak yanıt vermesine izin verin.
- **Citation [S1]** — Bir yanıtta [S1] veya [S2] gibi bir işaret. Cümlenin geldiği kaynak dosyayı gösterir; böylece denetleyebilirsiniz.
- **Group** — Tekrar tekrar arayabileceğiniz ya da hakkında soru sorabileceğiniz, adlandırılmış bir dosya listesi (bir proje, bir tema).
- **Gateway** — CartaColibri’nin Colibrì motoruyla konuştuğu küçük web adresi (varsayılan `http://127.0.0.1:8000`).
- **Snapshot** — web-grab ile her kaydedişinizde yapılan bir web sayfasının kaydedilmiş HTML kopyası; böylece sayfanın o gün ne dediğini saklarsınız.
- **Watch** — İki şey: `cartacolibri watch` dizininizi güncel tutar ve `cartacolibri webwatch` takip ettiğiniz sayfaları yeniden getirir ve nelerin değiştiğini gösterir.

## Gizlilik ve güvenlik

- **Şeylerin saklandığı yer.** CartaColibri’nin yazdığı her şey tek bir klasörde, `<home>` içinde yaşar: varsayılan olarak `~/.cartacolibri` ya da `CARTACOLIBRI_HOME` içindeki klasör. İçinde: `index.sqlite` (arama dizini), `groups.json`, `library/uploads/` (yüklediğiniz dosyalar), `outputs/` (kaydetmeyi seçtiğiniz sonuçlar), `snapshots/` ve `web.json` (kaydedilen web sayfaları), `highlights.json`, `watch.json`, `settings.json` ve `clip.token` (yer imi betiği için bir sır: paylaşmayın).
- **Orijinalleriniz yalnızca okunur.** CartaColibri belgelerinizi okur ve asla değiştirmez, taşımaz ya da silmez.
- **Sayfa yalnızca yereldir.** Sunucu yalnızca `127.0.0.1` üzerinde dinler; bu yüzden ağınızdaki diğer bilgisayarlar ona ulaşamaz. Ayrıca adresi veya kökeni yerel olmayan istekleri reddeder.
- **`X-Colibri-UI` başlığı.** Sayfanın kendi sunucusuna yaptığı her çağrı bu başlığı taşır. Başka bir sekmede ziyaret ettiğiniz bir web sayfası onu ekleyemez; bu yüzden tarayıcınızın arkanızdan yerel uygulamayı dürtmesini sağlayamaz.
- **Getirmesini istediğiniz sayfalar dışında hiçbir şey `127.0.0.1` dışına çıkmaz.** Telemetri yok, analitik yok, bulut yok. web-grab yalnızca verdiğiniz adresleri (ve izlemeyi seçtiğiniz sayfaları) getirir. Tanıtım sitesi de başka sunuculardan hiçbir şey yüklemez.
- **Geçmiş varsayılan olarak kapalıdır.** web-grab tarayıcı geçmişi yalnızca açarsanız (`cartacolibri history on`) vardır, diskinizde kalır ve `cartacolibri history clear` onu siler.

## Dürüst durum

CartaColibri **alpha** yazılımdır (sürüm 0.2.0-alpha): çalışır, ama pürüzler bekleyin ve önemli her şeyin yedeğini tutun. Linux en iyi sınanmış platformdur: web-grab tarayıcısı orada CI’da kendi kendini sınar. **Windows ve macOS**’ta tarayıcı CI’da derlenir ancak **hiç elle çalıştırılmamıştır**. GitHub’daki otomatik denetimler (CI) Linux, Windows ve macOS’ta geçer. Belgeleriniz her iki durumda da güvendedir, çünkü yalnızca okunurlar. Linux, Windows ve macOS için taşınabilir indirmeler GitHub **Releases** sayfasındadır (ön sürüm olarak işaretli).

## Güvenlik

Bir güvenlik açığı mı buldunuz? Lütfen [SECURITY.md](SECURITY.md) dosyasında anlatıldığı gibi özel olarak bildirin; lütfen önce herkese açık bir sorun (issue) açmayın. Sunucunun kendini nasıl savunduğu (yalnızca geri döngü, `X-Colibri-UI` başlığı, web-grab’da özel adres yok, yalnızca okunur orijinaller) [docs/threat-model.md](docs/threat-model.md) dosyasında yazılıdır.

## Lisans ve katkıda bulunanlar

CartaColibri **MIT lisansı** altında yayımlanmıştır. Clean-room bir Rust uygulamasıdır: [Colibrì](https://github.com/JustVugg/colibri) motoruyla (JustVugg, Apache-2.0) yalnızca herkese açık HTTP ağ geçidi üzerinden konuşur ve onun hiçbir kodunu içermez. Dizin ve arama katmanı, DocFetcher’ın herkese açık kılavuzunda anlatılan davranışı izler; DocFetcher kodu kullanılmamıştır. web-grab tarayıcısı işletim sisteminin kendi webview’i üzerine kuruludur ve Falkon kodu içermez.

**Alexandru-Ionuț Chiuță** · **Alexandru Dumbrava** (yazar ortağı)

## Daha fazlası

[Tam belgeler](docs/cartacolibri.md) · [Colibrì motoru](https://github.com/JustVugg/colibri) · [Katkıda bulunma](CONTRIBUTING.md) · [📄 Resimli PDF eğitimi](docs/cartacolibri/CartaColibri-Tutorial.en.pdf)

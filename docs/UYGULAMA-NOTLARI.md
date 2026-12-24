# Uygulama notları

Bu belge, [TASARIM.md](TASARIM.md) uygulanırken verilen ve tasarım belgesinde ayrıntısı olmayan kararları
toplar. Tasarım belgesiyle çelişen bir şey yoktur; sapma olan yerde gerekçesi yazılıdır. Bir karar
değişirse önce burası, gerekiyorsa tasarım belgesi güncellenir.

Durum: `emanet-core`, `emanet-vault`, `emanet-platform`, `emanet-cli`, arayüzün hizmet katmanı
(`emanet-uygulama`) ve Tauri kabuğu (`masaustu/`) yazıldı. Sanal sürücü bu aşamanın dışında.

---

## 1. Kriptografi

- **Argon2id paralelliği her zaman 1.** Belge (§4.3) çekirdek sayısına göre 1–4 öneriyor. Kullanılan
  RustCrypto `argon2` sürümü şeritleri sırayla işler; p>1 burada hız kazandırmaz, yalnızca saldırganın
  paralel donanımına göre dengeyi onun lehine değiştirir. Ölçüm bu yüzden belleği (128 MiB–1 GiB, MiB
  katları) ve tekrarı (en çok 10) ayarlar.
- **Açarken kabul edilen üst sınır 4 GiB.** Kurulumda seçilen bellek en çok 1 GiB'tır, ama daha güçlü bir
  bilgisayarda "korumayı artır" yapılmış bir kasa da açılabilmeli. 4 GiB'ın üstü, tekrar 64'ün ve
  paralellik 16'nın üstü "bellek tüketme saldırısı" sayılır ve kasa açılmaz.
- **Başlık AAD'si.** §5.2'de yazıldığı gibi: şifre yuvası başlığın ilk 112 baytını, kurtarma yuvası ilk 24
  baytını doğrular; bayraklardaki kurtarma biti (bit 0) AAD'de maskelenir, böylece kurtarma anahtarı
  eklemek ya da kaldırmak şifre yuvasını yeniden yazmayı gerektirmez. Bit 1 boyut gizlemedir ve AAD'ye
  girer.
- **Boyut gizleme kurulumda seçilir, sonra değişmez.** Bayrak AAD'de olduğu için değiştirmek bütün
  nesnelerin yeniden yazılması demektir; v1'de bunun için komut yok.

## 2. Diskteki düzen ve atomik yazma

- **Nesne yolu** `n/<ilk iki harf>/<kimlik>.mkc`. Kimlik 16 bayt rastgele, küçük harf base32 (`a-z2-7`).
  Bir klasörde çok dosya biriktirmemek için iki harflik alt klasör kullanılır (exFAT büyük klasörlerde
  yavaşlar).
- **Dizin zinciri.** Her dizin kaydı alt nesnenin başlık özetini (SHA-256) tutar; böylece kökten aşağı her
  şey doğrulanır ve eski bir nesneyi geri koymak fark edilir (§5.6). Bunun bedeli: bir dosya değişince
  kökten o dosyaya kadar bütün dizinler yeniden yazılır.
- **Çökmeye dayanıklılık ve dizin zinciri.** §9'daki dört adımlı dizin yazma tek dizin için yeterli, ama
  zincirde birden çok dizin aynı anda değişir. Bu yüzden:
  1. Dizinler aşağıdan yukarı yazılır; her dizinin eski sürümü `.onceki` olarak **kök yazılana kadar**
     tutulur.
  2. Kökün yazılması işlemin bağlandığı (commit) andır. Sonra `.onceki` dosyaları silinir.
  3. Açılışta her dizin için `.mkc`, `.onceki` ve `.gecici` adaylarından **üst dizinin kaydettiği özete
     uyan** seçilir. Kök için sıra `.mkc`, `.gecici`, `.onceki`.
  Sonuç: çekilen USB kasayı ya işlemden önceki ya da sonraki hâlde bırakır; arası yoktur.
- **Silme günlüğü** (`silinecek.emanet`). Silinen dosyanın nesnesi kök yazıldıktan sonra silinir. Arada
  kesilirse nesne "sahipsiz" kalır ve onarım onu geri ekleyebilirdi; silinen dosya geri gelirdi. Bunu
  önlemek için silinecek kimlikler bağlanmadan önce bu günlüğe yazılır; açılışta günlükteki ve hiçbir
  dizinden erişilmeyen nesneler silinir.
- **Birden çok dizini değiştiren işlemler tek onaydır.** Klasörler arası taşıma hem kaynak hem hedef
  klasörü değiştirir. İki zincir birleştirilir; her dizin bir kez, en derindekinden köke doğru yazılır ve
  kök yine tek onay anıdır. Kesilirse dosya ya eski yerinde ya yeni yerindedir.
  *Geçmiş:* ilk sürüm önce hedefe ekleyip sonra kaynaktan çıkarıyordu ve arada kesilirse dosya iki yerde
  görünüyordu. `emanet usb-testi` ile yapılan öldürme denemesi bunun zararsız olmadığını gösterdi: iki
  kayıttan biri silinince ortak nesne de siliniyor, diğer kayıt "dosya nesnesi eksik" hâline düşüyordu.
  Taşıma tek onaya çevrildi. Eski bir kasada iki yerde kayıtlı nesne kalmışsa açılış bunu sayar
  (`AcilisRaporu::cift`) ve silme, başka bir kayıttan hâlâ erişilen nesneyi silmez.
- **Kabul edilen ara durum** (veri kaybı yok, kullanıcıya gösterilir): üstüne yazma ya da yeni dosya ekleme
  kesilirse yeni içerik sahipsiz kalabilir; `onar --ekle` onu geri ekler, ad doluysa "ad (2).uzantı"
  olarak (§7.3'teki davranış).
- **Bozuk nesne asla silinmez**, yalnızca raporlanır (§9).
- **Yer kalmadı** hatası (`ENOSPC`) ayrı bir hata türüdür; yarım kalan `.gecici` dosya silinir.

## 3. Anahtarı yenileme

"Anahtarı yenile" (§7.7) bütün nesneleri yeni ana anahtarla yeniden yazar ve saatler sürebilir; USB
arada çekilebilir. Tasarım:

- İşe başlarken `yenileme.emanet` yazılır: yeni ana anahtar (MK2), eski ana anahtardan HKDF ile türetilen
  bir anahtarla sarılı, ve MK2'den türetilen bir denetim değeri.
- Yeni nesne kimlikleri belirlenimcidir: `HKDF(MK2, eski kimlik)`. Bu sayede yarıda kalan iş, zaten
  yazılmış nesneleri atlayarak kaldığı yerden sürer.
- Bağlanma anı başlığın yeni ana anahtarla yazılmasıdır. Kurtarma anahtarı varsa bu anda **yenisi
  üretilir** ve kullanıcıya gösterilir; eski kurtarma anahtarı artık çalışmaz.
- Açılışta: denetim değeri mevcut ana anahtara uyuyorsa yenileme bağlanmıştır, eski nesneler temizlenir.
  Uymuyorsa iş yarımdır: kasa salt okunur açılır, "anahtar-yenile" ile tamamlanır ya da iptal edilir.
- Sahipsiz ya da bozuk nesne varken yenileme başlamaz (önce `onar`).
- **Bilinen uç durum:** başlık yazıldıktan hemen sonra, yeni kurtarma anahtarı kullanıcıya
  gösterilmeden program çökerse yeni kurtarma anahtarı kaybolur. Kasa şifreyle açılır; kullanıcı
  `kurtarma olustur` ile yenisini almalıdır. Bu durumu algılayıp uyarmak arayüz aşamasına bırakıldı.

## 4. Yanlış şifre kilidi

- Sayaç kasa klasöründeki `kilit.dat`'tadır (`"EKL\x01"`, yanlış deneme sayısı ve zaman damgaları).
- Bekleme: 5. yanlıştan sonra 5 dk, sonra her yanlışta iki katı (10, 20, 40…), en çok 60 dk. Belgedeki
  "5/10/20 dk, sonra ikiye katlanarak 60 dk tavan" ile aynıdır.
- Dosya bozuksa sayaç sıfır sayılır. Saat son denemeden geriye alınırsa bekleme o andan itibaren baştan
  başlar; saati geri almak beklemeyi kısaltmaz.
- Kilit dosyası yazılamazsa (salt okunur ortam) hata yutulur; kasa yine açılır.
- §8'de yazıldığı gibi bu kilit **yalnızca arayüz katmanıdır**: kasayı kopyalayan biri onu atlar. Asıl
  koruma Argon2id'dir.

## 5. Dosya adları

- Adlar NFC'ye çevrilir (macOS ve Linux'tan gelen ayrışık Unicode aynı ada denk gelsin).
- Reddedilenler: boş ad, `.`, `..`, denetim karakterleri, `< > : " | ? * / \`, sonda boşluk ya da nokta,
  Windows'un ayrılmış adları (`CON`, `NUL`, `COM1`–`COM9`, `LPT1`–`LPT9`; uzantılı hâlleri de) ve 255
  karakterden uzun adlar. Sebep: aynı kasanın Windows'ta da açılıp dışa aktarılabilmesi.
- Aynı klasörde büyük/küçük harf farkı dışında aynı iki ad olamaz (Windows'ta çakışırlar).

## 6. Komut satırı

- Kasa klasörü: `--kasa`, yoksa `EMANET_KASA`, yoksa programın yanındaki `../kasa` (USB düzeninde
  `Emanet/linux/emanet` → `Emanet/kasa`).
- Şifre terminalden görünmeden okunur. Betikler ve testler için `--sifre-stdin` şifreleri standart
  girdiden satır satır alır.
- Çıkış kodları: 0 başarı, 1 hata, 2 kullanım hatası, 3 yanlış şifre ya da kilit.
- `disa-aktar` var olan dosyanın üstüne yazmaz (`--ustune-yaz` gerekir); doğrulama ortada başarısız olursa
  yarım şifresiz dosyayı siler.
- `kur --usb USB_KÖKÜ` USB düzenini (§6) kurar: programın kendisini `Emanet/<sistem>/`'e kopyalar,
  `--windows-programi` / `--linux-programi` verilirse diğerini de koyar, `BENİOKU.txt` yazar.
- Zayıf şifre reddedilmez, yalnızca tahmini kırılma süresiyle uyarılır.
- `koruma-artir` (§4.3 "korumayı artır") o bilgisayarda yeniden ölçer ve yalnızca güçlendirir; yalnızca
  şifre yuvası yeniden yazılır, şifre aynı kalır.

## 7. Süreç sertleştirme ve bellek

- `emanet-platform` programın başında, şifre sorulmadan önce çalışır. Çalışma alanında `unsafe` yalnızca
  bu crate'tedir; her çağrının yanında gerekçesi yazılıdır.
- **Linux:** `RLIMIT_CORE=0` ve `PR_SET_DUMPABLE=0`. İkincisi aynı kullanıcının başka süreçlerinin bu
  sürecin belleğini `/proc/<pid>/mem` ya da `ptrace` ile okumasını da engeller.
- **Windows:** `SetErrorMode` ile çökme penceresi kapatılır, `WerSetFlags(NOHEAP)` ile Windows Hata
  Bildirimi'ne yığın belleğini dökümden çıkarması söylenir, yakalanmayan istisnada süreç rapor
  oluşmadan `TerminateProcess` ile sonlandırılır. Sınır: sistem yöneticisinin kayıt defterinden
  açtığı yerel döküm (LocalDumps) ayarı ve `__fastfail` ile biten çökmeler süreç tarafından tam
  engellenemez. Kayıt defterine yazmak (`WerAddExcludedApplication`) bilgisayarda iz bırakacağı için
  bilerek kullanılmadı.
- **Kilitli anahtar belleği:** 16 KiB'lık bir bölge ayrılıp kilitlenir (Linux `mlock` + `MADV_DONTDUMP`,
  Windows `VirtualLock`) ve 32 baytlık 512 yuvaya bölünür. Çekirdekteki her `Anahtar32` (ana anahtar,
  KEK, alt anahtarlar, kurtarma anahtarı) bir yuvada durur; yuva bırakılınca sıfırlanır. Çekirdek
  işletim sistemini bilmez: `emanet_core::kilitli` yalnızca bir arayüz tanımlar, platform katmanı
  havuzu oraya kaydeder. Havuz dolarsa ya da kilitleme reddedilirse anahtarlar sıradan yığında tutulur
  ve `emanet bilgi` bunu "Anahtar belleği" satırında gösterir.
- **Kapsam dışı kalanlar:** Argon2id'nin çalışma belleği (128 MiB–1 GiB) kilitlenemeyecek kadar büyük;
  `argon2` kütüphanesi işi bitince onu sıfırlar. Dosya başına şifreleyici durumu (XChaCha20 anahtarı)
  kısa ömürlüdür ve `chacha20poly1305` tarafından bırakılırken sıfırlanır, ama kilitli değildir.
  Şifre metni (`Sifre`) ve çözülmüş dosya içeriği sıfırlanır, kilitlenmez. `mlockall` kullanılmadı:
  Argon2id belleği varsayılan `RLIMIT_MEMLOCK` sınırını aşar ve bellek ayırma hatasına yol açar.

## 8. Masaüstü hizmet katmanı

Bütün davranış `emanet-uygulama`dadır ve Tauri'siz test edilir; `masaustu/src-tauri/src/main.rs` yalnızca
köprüdür.

**Eşzamanlılık (`hizmet.rs`).**

- Kasa tek bir kilidin arkasındadır. Bu kilidi bekleyebilecek her Tauri komutu `async`tir ve arka planda
  çalışır; eşzamanlı komut ana iş parçacığında bekler ve pencereyi dondurur.
- Ekleme kilidi **dosyalar arasında** bırakır ve bekleyen varsa sıra verir (`std::sync::Mutex` adil
  değildir). Tek bir dosya yazılırken kilit tutulur: açılış/onarım taraması `.gecici` dosyaları sildiği
  için yarım nesne varken başka işlem çalışamaz. **Sınır:** çok büyük tek bir dosya eklenirken klasör
  işlemleri ve yeni dosya açma o dosya bitene kadar bekler; açılmış medya beklemez.
- İptal ve kilitleme bir bayrakla iletilir; kaynak okuyucu her tamponda bakar, kasa katmanı `.gecici`
  dosyayı siler. O ana kadar eklenenler kalır (`iptal: true`). Araya kilitleme girdiyse ekleme bunu oturum
  numarasından anlar; kasa hemen yeniden açılsa bile sürmez. Günlüğe gerçekten eklenen sayı yazılır.
- Kilitleme tam taramayı, dışa aktarmayı ve anahtar yenilemeyi **kesmez**, bitmelerini bekler.
- Pencere kapanınca pencere hemen gizlenir, ekleme ve dışa aktarma kesilir (yarım şifresiz dosya silinir),
  kasa kilitlenir. Kilit 5 saniyede alınamazsa süreç yine de sonlandırılır: anahtarlar süreçle gider, kasa
  işlemleri kesintiye dayanıklıdır.

**Medya (`medya.rs`).** `medya_ac` dosyayı kasa kilidi altında bir kez açar ve rastgele bir jeton verir;
okuma sonra kasa kilidini beklemez. En çok 16 medya açık kalır, fazlasında en eskisi kapanır. Okuyucu
nesnenin anahtarını taşıdığı için kilitleme bütün okuyucuları bırakır; süren okuma en geç bir parça (64 KiB)
sonra durur. `emanet-medya` protokolü tek aralıklı `Range`, `HEAD` ve 416'yı destekler; bir 206 yanıtı en çok
4 MiB'tır, `Range`'siz istek 64 MiB'ı aşan dosyada 413 alır (yanıt bellekte kurulur).

- **WebKitGTK özel protokolden medya oynatmaz** (2.54'te denendi): GStreamer tarafı yalnızca bildiği
  şemaları kabul eder ve `emanet-medya` için kaynak öğesi yoktur; `<video>` hata 4 verir. Linux'ta arayüz
  `medya_oku` ile parçaları alıp Blob'dan oynatır; ileri sarma ve kare alma çalışır, ama dosyanın tamamı
  bellekte durur. Protokol Windows (WebView2) içindir.

**Küçük resim (`kucuk_resim.rs`).** PNG, JPEG, GIF, WebP, BMP; en uzun kenar en çok 512. Dosya güvenilmez
girdidir: en çok 64 MiB dosya, 20.000 piksel kenar, 64 megapiksel ve çözme için 384 MiB. Aynı anda en çok 3
resim, kasa kilidi dışında çözülür. Önbellek 32 MiB'lık LRU'dur; anahtarı nesnenin başlık özetidir, bu yüzden
içerik değişince eskir, taşıma ve yeniden adlandırmada geçerli kalır. Kilitlemede silinir; o sırada çözülen
resim sonucunu bırakamaz. Masaüstü `panic = "unwind"` ile derlenir ki bir çözücü paniği programı düşürmesin.

**Çöp kutusu (`cop.rs`).** Öğe `/.emanet/cop/<16 onaltılık>-<ad>` olarak taşınır; eski yol ve silinme zamanı
`/.emanet/cop.json`'dadır. Önce dizin yazılır, sonra öğe taşınır (tek onay). Arada kesilirse öğe eski
yerindedir ve öğesi olmayan dizin kaydı gösterilmez. Dizin kaybolsa da öğeler listede görünür: liste klasörün
kendisinden kurulur, ad kimlikten okunur, silinme zamanı 0 (bilinmiyor) döner.

**Toplu işlemler.** Taşıma, silme ve çöp işlemleri hata veren öğede durmaz; yapılanı ve yapılamayanı ayrı
döndürür, günlüğe ikisinin sayısını yazar. Üstü de seçili olan öğe üstüyle birlikte işlenir.

## 9. Testler

| Ne | Nerede | Komut |
|---|---|---|
| Kripto yapı taşları, biçim, kurcalama | `emanet-core` birim testleri | `cargo test -p emanet-core` |
| Ayrıştırıcı sağlamlığı (rastgele ve bozuk bayt) | `crates/emanet-core/tests/ayristirici.rs` | aynı |
| Kasa işlemleri | `crates/emanet-vault/tests/islemler.rs` | `cargo test -p emanet-vault` |
| Her yazma adımında kesinti | `crates/emanet-vault/tests/kesinti.rs` | aynı |
| Rastgele işlem dizileri, modelle karşılaştırma | `crates/emanet-vault/tests/model.rs` | aynı |
| Depodaki örnek kasa (biçim uyumluluğu) | `crates/emanet-vault/tests/uyumluluk.rs` | aynı |
| Rastgele erişim: sınır boyutları, kesik/bozuk nesne, ardışık okuyucuyla karşılaştırma | `crates/emanet-core/src/nesne/testler.rs` (`erisim_*`) | `cargo test -p emanet-core` |
| Hizmet katmanı: iptal, kilitleme, medya, küçük resim, çöp (her adımda kesinti dahil) | `crates/emanet-uygulama/src/testler.rs` | `cargo test -p emanet-uygulama` |
| Komut satırı uçtan uca | `crates/emanet-cli/tests/cli.rs` | `cargo test -p emanet-cli` |
| Yazan süreci rastgele anlarda öldürme (USB testinin otomatik benzeri) | `cli.rs`, `usb_testi_oldurme_sonrasi_tutarli` | aynı |
| Fuzz: kasa başlığı, üst veri ve dizin kayıtları, ham nesne, doğrulanmış düz metin akışı, kurtarma anahtarı | `fuzz/fuzz_targets/` | `cd fuzz && cargo +nightly fuzz run <hedef>` |
| Linux ve Windows | `.github/workflows/ci.yml` | her push'ta (fuzz hedefleri 30'ar saniye) |

Örnek kasa Linux'ta üretildi ve CI'da Windows'ta da açılıyor; bu, §13'teki çapraz platform maddesinin
ilk karşılığıdır. Gerçek USB çekme denemesi henüz yapılmadı; el kitabı ve yardımcı komut
(`emanet usb-testi`) [USB-TESTI.md](USB-TESTI.md)'de. Komutun otomatik öldürme denemesi (release derleme,
40 tur, yaklaşık 80 öldürme, sonunda 4.685 dosya) düzeltmeden sonra temiz geçti.

**Fuzz sonuçları (12 Aralık 2026, 4 çekirdek):** beş hedef ilk turda 4'er dakika, düzeltmeden sonra
2–5 dakika daha çalıştı (toplam yaklaşık 170 milyon deneme). Tek bulgu `nesne_duz` hedefinden geldi:
kimliği doğrulanmış bir nesnenin üst verisinde dev bir boyut yazıyorsa `hepsini_oku` o boyutta bellek
ayırmaya kalkıp süreci düşürüyordu. Doğru anahtar gerektirdiği için dışarıdan bir saldırı değil, ama
hatalı bir sürümün yazdığı tek bir dosya bütün kasayı açılmaz yapabilirdi. Okuyucu artık belleği
içerik geldikçe büyütüyor (eski tamponu sıfırlayarak); bulgu
`dev_boyutlu_ust_veri_bellek_ayirtmaz` testine dönüştürüldü. `nesne_duz` hedefi her girdiyi geçerli
bir anahtarla şifreleyip okuduğu için kimlik doğrulamasının arkasındaki ayrıştırıcıya da ulaşır;
ayrıca kesilmiş ya da tek biti çevrilmiş her nesnenin reddedildiğini denetler.

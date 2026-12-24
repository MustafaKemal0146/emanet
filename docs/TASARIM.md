# Emanet tasarım belgesi

| | |
|---|---|
| **Durum** | Taslak v0.1, onay bekliyor |
| **Tarih** | 12 Aralık 2026 |
| **Sahibi** | Mustafa Kemal Çıngıl |
| **Kapsam** | Kasa çekirdeği, dosya biçimi, kriptografi, USB düzeni, tehdit modeli, yol haritası |

Bu belge Emanet'in **nasıl çalışacağını** anlatır. Kod yazılmadan önce kararları tek yerde toplar, neden
alındıklarını yazar ve hâlâ açık olan soruları ayırır. Kod bu belgeye göre yazılır; belgeyle çelişen bir kod
değişikliği önce bu belgeyi günceller.

Belgede "**karar**" yazan yerler Mustafa Kemal'in onayladığı maddelerdir. "**Öneri**" yazan yerler henüz
onaylanmamış teknik tekliflerdir. "**Varsayılan karar**" yazan yerler önerinin varsayılan olarak
işlendiği maddelerdir; Mustafa Kemal değiştirebilir. "**Açık soru**" yazan yerler karar bekler ve
[Bölüm 16](#16-açık-sorular)'da toplanır.

---

## İçindekiler

1. [Amaç ve kapsam](#1-amaç-ve-kapsam)
2. [Kararların özeti](#2-kararların-özeti)
3. [Tehdit modeli](#3-tehdit-modeli)
4. [Kriptografi](#4-kriptografi)
5. [Dosya biçimi](#5-dosya-biçimi)
6. [USB ve kasa düzeni](#6-usb-ve-kasa-düzeni)
7. [Akışlar](#7-akışlar)
8. [Yanlış şifre kilidi](#8-yanlış-şifre-kilidi)
9. [Dayanıklılık: USB yazarken çekilirse](#9-dayanıklılık-usb-yazarken-çekilirse)
10. [Bilgisayarda kalan izler ve bellek](#10-bilgisayarda-kalan-izler-ve-bellek)
11. [Platformlar ve dağıtım](#11-platformlar-ve-dağıtım)
12. [Yazılım mimarisi](#12-yazılım-mimarisi)
13. [Test ve doğrulama planı](#13-test-ve-doğrulama-planı)
14. [Arayüz ilkeleri](#14-arayüz-ilkeleri)
15. [Lisans ve ad hakkı](#15-lisans-ve-ad-hakkı)
16. [Açık sorular](#16-açık-sorular)
17. [Kaynaklar](#17-kaynaklar)

---

## 1. Amaç ve kapsam

### 1.1 Ne yapmak istiyoruz?

Bir USB belleği tak, şifreni gir, dosyalarını gör ve kullan. USB kaybolursa, çalınırsa ya da biri eline
geçirirse, **şifre olmadan hiçbir dosya açılmasın**. Kaynak kod herkese açık olsa bile bu değişmesin.

Bu son cümle tasarımın temelidir (Kerckhoffs ilkesi): güvenlik, algoritmanın ya da dosya biçiminin gizli
kalmasına değil, yalnızca **şifrenin** gizli kalmasına dayanır. Saldırgan Emanet'in bütün kaynak kodunu,
bu belgeyi ve USB'nin tam bir kopyasını elinde tutuyor varsayılır.

### 1.2 Hedefler

- **H1. Gizlilik:** Şifre bilinmeden dosya içerikleri, dosya adları ve klasör yapısı öğrenilemez.
- **H2. Bütünlük:** Şifreli bir dosyada değişiklik, kesme ya da yer değiştirme fark edilir; bozuk veri sessizce
  "doğru" diye gösterilmez.
- **H3. Taşınabilirlik:** Her şey USB'de durur. İnternet, hesap, sunucu, kurulum ve yönetici izni gerekmez.
- **H4. Çapraz platform:** Aynı kasa Linux'ta ve Windows'ta açılır. macOS sonraki etaptır.
- **H5. Dayanıklılık:** USB yazma sırasında çekilse bile kasa açılabilir kalır; en kötü durumda yalnızca o an
  yazılan değişiklik kaybolur.
- **H6. Sadelik:** Kod bilmeyen biri kurulumu ve günlük kullanımı yardım almadan yapabilir.

### 1.3 Hedef olmayanlar

- Çalışan ve **ele geçirilmiş** bir bilgisayarda güvenlik (tuş kaydedici, ekran kaydı, bellek okuyan zararlı).
- Saldırganın USB'yi alıp **değiştirip geri bıraktığı** durumda programın kendisinin güvenliği
  (bkz. [3.4](#34-saldırgan-türleri)).
- İnkâr edilebilirlik / gizli kasa / panik şifresi. **Karar:** panik şifresi iptal edildi.
- Bulut eşitleme, paylaşım, çok kullanıcı.
- Flash bellekte "geri getirilemez silme" garantisi (bkz. [10.4](#104-silme-ve-flash-bellek)).

---

## 2. Kararların özeti

| Konu | Karar | Neden |
|---|---|---|
| Çalışma biçimi | Tamamen çevrimdışı, her şey USB'de | Hesap, sunucu ve abonelik yok; saldırı yüzeyi küçük |
| İlk platformlar | Linux + Windows, aynı kasa ikisinde açılır | Kullanıcının günlük ortamı; macOS sonra |
| Şifreleme yaklaşımı | Dosya başına şifreleme (Cryptomator tarzı) | Tek dosya bozulursa yalnızca o gider; sürücü gerektirmez; exFAT üzerinde çalışır |
| Dosya sistemi | exFAT | Linux ve Windows'ta kurulum gerektirmeden okunur/yazılır, 4 GB üstü dosya destekler |
| Simetrik şifreleme | XChaCha20-Poly1305 | Kimlik doğrulamalı şifreleme; 192 bit nonce rastgele üretilebilir; donanım hızlandırması olmayan eski işlemcide de hızlı |
| Şifreden anahtar | Argon2id | Belleği zorlayan, GPU/ASIC ile toplu tahmini pahalılaştıran güncel standart (RFC 9106) |
| Algoritma değişikliği | Başlıkta algoritma takımı alanı | Gelecekte algoritma değişirse eski kasalar okunmaya devam eder (kripto çevikliği) |
| Şifreli dosya uzantısı | `.mkc`, dosya başında `MKC` sihirli baytları | Mustafa Kemal Çıngıl'ın baş harfleri; dosya türü bir bakışta tanınır |
| Şifreli dosya adları | Yalnızca küçük harf ve rakam (`a-z`, `2-7`) | exFAT ve iki işletim sisteminde ad sorunu çıkmaz |
| Yanlış şifre | 5 hatadan sonra artan bekleme (5 / 10 / 20 dk, sonra ikiye katlanarak en çok 60 dk; varsayılan) | Elle deneme yapanı yavaşlatır; kopyalanmış kasaya karşı koruma **değildir** (dürüstçe belirtilir) |
| Zayıf şifre | Zorlanmaz, uyarılır | Kullanıcı kendi kararını verir |
| Kurtarma anahtarı | İsteğe bağlı, kurulumda sorulur | Şifre unutulursa tek çıkış yolu |
| Panik şifresi | İptal | Karmaşıklık getirir, gerçek koruması tartışmalı |
| Sanal sürücü | v1'de yok; v2'de isteğe bağlı (varsayılan) | Sürücü ve yönetici izni gerektirir; v1 dosyaları uygulama içinden açar |
| Boyut gizleme | İsteğe bağlı, kapalı başlar (varsayılan) | Yer kaplar; açanlar için boyuttan dosya tahminini zorlaştırır |
| Çözülmüş veri | Diske ve geçici klasöre yazılmaz | SanDisk SecureAccess 3.01'deki açık kopya hatasından ders (CVE-2017-16560) |
| Dil | Rust | Bellek güvenliği, tek dosyalık çalıştırılabilir, güçlü kripto kütüphaneleri |
| Arayüz | Tauri 2 (sonraki etap) | Küçük boyut, Rust çekirdekle doğrudan konuşur |
| Lisans | AGPL-3.0 + katkı sözleşmesi (CLA) + ad hakkı notu | Açık kaynak; ad ve ileride ticari lisanslama hakkı sahibinde kalır |

Algoritma seçimi Aralık 2026'da güncel zayıflık bulgularına karşı ana sohbette gözden geçirildi; bu seçimi
etkileyen bir bulgu görülmedi.

---

## 3. Tehdit modeli

### 3.1 Korunan varlıklar

1. Dosya içerikleri
2. Dosya ve klasör adları, klasör yapısı
3. Ana anahtar ve şifre

### 3.2 Saldırganın bildiği ve yapabildiği

- Emanet'in kaynak kodunu, bu belgeyi ve dosya biçimini bilir.
- USB'nin bit bit kopyasını alabilir, kopya üzerinde **sınırsız ve çevrimdışı** deneme yapabilir.
- Kopyayı istediği kadar güçlü donanımda (GPU, kiralık sunucu) çalıştırabilir.
- Şifreli dosyaları değiştirebilir, silebilir, eskisiyle değiştirebilir, yerlerini değiştirebilir.

### 3.3 Saldırganın bilmediği

- Şifre (ve varsa kurtarma anahtarı).

### 3.4 Saldırgan türleri

| Saldırgan | Örnek | Emanet ne yapar? |
|---|---|---|
| **Bulan / çalan kişi** | USB'yi otobüste bulan biri | Şifre yoksa hiçbir şey göremez. Elle deneme 5 hatadan sonra yavaşlar. |
| **Teknik bilgisi olan meraklı** | Kopyayı alıp şifre kırma aracı çalıştıran biri | Her tahmin Argon2id yüzünden pahalıdır. Güçlü şifreye karşı pratikte sonuç alamaz; zayıf şifreye karşı alabilir (bkz. [4.4](#44-şifre-gücü-ve-gerçekçi-beklenti)). |
| **Kurcalayan kişi** | Şifreli dosyayı bozan, eski sürümüyle değiştiren biri | Bozulma ve dosya değiştirme fark edilir, uyarı verilir. Kasanın tamamını eski bir kopyaya döndürmesi fark edilmez (bkz. [5.6](#56-geri-alma-ve-yer-değiştirme-saldırıları)). |
| **USB'yi alıp geri bırakan kişi** ("hizmetçi saldırısı") | USB'deki `emanet.exe`'yi casus yazılımlı bir kopyayla değiştirip geri koyan biri | **Korunamaz.** Program şifresiz durmak zorundadır. Bir sonraki açılışta şifre çalınabilir. Önlem: sürüm özetlerini başka bir bilgisayardan doğrulamak, şüphede programı yeniden indirmek. |
| **Ele geçirilmiş bilgisayar** | Tuş kaydedici, ekran kaydı, bellek okuyan zararlı | **Kapsam dışı.** Kasa o bilgisayarda açıldığı anda şifre ve açık dosyalar zararlının eline geçebilir. |

### 3.5 Neyi koruyoruz, neyi korumuyoruz

| Durum | Korunur mu? |
|---|---|
| USB kayboldu, çalındı, şifre bilinmiyor | ✅ Evet |
| Kaynak kod ve dosya biçimi biliniyor | ✅ Evet (Kerckhoffs) |
| Şifreli dosya değiştirildi ya da bozuldu | ✅ Fark edilir |
| Şifreli dosya başka bir dosyayla ya da eski sürümüyle değiştirildi | ✅ Fark edilir |
| Bütün kasa daha eski bir kopyasıyla değiştirildi | ❌ Fark edilmez |
| Zayıf ya da tahmin edilebilir şifre | ❌ Kırılabilir; Emanet yalnızca uyarır |
| Kasa açıkken bilgisayarda zararlı yazılım var | ❌ Kapsam dışı |
| USB'deki program değiştirilip geri bırakıldı | ❌ Korunamaz |
| Kasa kapandıktan sonra bilgisayarda iz (küçük resim önbelleği, takas alanı) | ⚠️ Azaltılır, garanti edilmez (bkz. [10](#10-bilgisayarda-kalan-izler-ve-bellek)) |
| Dosya sayısı, yaklaşık boyutları, değiştirilme zamanları | ⚠️ Görülebilir (bkz. [5.7](#57-sızan-bilgiler)) |
| Silinmiş bir dosyanın şifreli kopyasının flash bellekte kalması | ⚠️ Kalabilir; şifresi bilinmedikçe açılmaz |

---

## 4. Kriptografi

**Kural:** Kriptografik yapı taşları kendimiz yazılmaz. Yaygın kullanılan, test vektörleri olan Rust
kütüphaneleri kullanılır (RustCrypto: `chacha20poly1305`, `argon2`, `hkdf`, `sha2`; anahtar silme için
`zeroize`; rastgelelik için işletim sisteminin rastgele sayı kaynağı). Bizim yazdığımız şey bu yapı taşlarını
**doğru sırayla birleştiren** kısımdır ve en çok test edilen, en çok gözden geçirilen kısım da odur.

### 4.1 Algoritma takımı 1

| Görev | Algoritma | Parametre |
|---|---|---|
| Şifreden anahtar türetme | Argon2id (sürüm 0x13) | Tuz 16 bayt rastgele; bellek, tekrar ve paralellik kasa başlığında saklanır |
| Kimlik doğrulamalı şifreleme | XChaCha20-Poly1305 | 256 bit anahtar, 192 bit nonce, 128 bit etiket |
| Alt anahtar türetme | HKDF-SHA-256 | RFC 5869 |
| Özet | SHA-256 | Dizin kayıtlarındaki başlık özeti için |
| Rastgelelik | İşletim sistemi (Linux `getrandom`, Windows `BCryptGenRandom`) | Kendi rastgele sayı üretecimiz yok |

Başlıktaki **algoritma takımı** baytı `0x01` bu takımı gösterir. Yeni bir takım (örneğin ileride
kuantum sonrası bir yapı) yeni bir numara alır; eski numaralar okunmaya devam eder, böylece eski kasalar
açılabilir ve istenirse yeni takıma taşınabilir.

### 4.2 Anahtar hiyerarşisi

```
şifre (NFC, UTF-8) + tuz (16 bayt)
        │
        ▼  Argon2id (m, t, p başlıkta)
   KEK  (anahtar şifreleme anahtarı, 32 bayt, yalnızca bellekte)
        │
        ▼  XChaCha20-Poly1305 ile çöz  (başlıktaki "şifre yuvası")
   MK   (ana anahtar, 32 bayt, kurulumda rastgele üretilir, hiç değişmez*)
        │
        ├─ HKDF ─▶ K_dosya   ─ HKDF(dosya tuzu) ─▶ dosya başına anahtar ─▶ .mkc içerik
        ├─ HKDF ─▶ K_dizin   ─ HKDF(dizin tuzu) ─▶ dizin başına anahtar ─▶ dizin nesnesi
        └─ HKDF ─▶ kök dizin kimliği

kurtarma anahtarı (256 bit) ─ HKDF ─▶ KEK_k ─▶ aynı MK'yi çözen "kurtarma yuvası"
```

<sub>* "Anahtarı yenile" işlemi MK'yi değiştirir; bkz. [7.7](#77-şifre-değiştirme-ve-anahtarı-yenileme).</sub>

Neden iki katman (KEK ve MK)?

- Şifre değişince **dosyaların hiçbiri yeniden şifrelenmez**; yalnızca 72 baytlık şifre yuvası yeniden yazılır.
  Bu, saniyenin altında biter ve USB yazarken çekilse bile kasayı riske atmaz.
- Kurtarma anahtarı aynı MK'yi ayrı bir yuvada saklar; iki kapı, tek kasa.
- MK rastgeledir, yani kullanıcının şifresi zayıf olsa bile dosya anahtarları tahmin edilebilir değildir;
  zayıflık yalnızca "şifreyi tahmin et, yuvayı çöz" yolundadır ve o yol Argon2id ile pahalıdır.

HKDF bağlam metinleri (`info`) sabittir ve kasa kimliğini içerir, böylece iki farklı kasanın anahtarları
aynı MK'den türemiş olsa bile karışmaz:

| Alt anahtar | `info` |
|---|---|
| K_dosya | `"emanet/v1/dosya" ‖ kasa_kimliği` |
| K_dizin | `"emanet/v1/dizin" ‖ kasa_kimliği` |
| Kök dizin kimliği | `"emanet/v1/kok" ‖ kasa_kimliği` (ilk 16 bayt) |
| Nesne anahtarı | HKDF(K_tür, tuz = nesne tuzu, `info` = `"emanet/v1/nesne" ‖ kasa_kimliği ‖ nesne_kimliği`) → 64 bayt: ilk 32 bayt şifreleme anahtarı, son 32 bayt bağlılık değeri |
| KEK_k | HKDF(kurtarma anahtarı, tuz = kasa_kimliği, `info` = `"emanet/v1/kurtarma"`) |

### 4.3 Argon2id parametreleri

Hedef: **bir deneme yaklaşık 1 saniye** sürsün ve **eski bir dizüstünde de açılsın**.

**Öneri** (2. aşamada ölçümle kesinleşecek):

- Kurulumda program o bilgisayarda kısa bir ölçüm yapar ve ~1 saniyeye denk gelen parametreyi seçer.
- **Alt sınır:** bellek 128 MiB, tekrar 3, paralellik 1. Bunun altına inilmez.
- **Üst sınır:** bellek 1 GiB. 4 GB RAM'li eski bir bilgisayarın da kasayı açabilmesi için.
- Paralellik, kurulumu yapan bilgisayarın çekirdek sayısına göre 1 ile 4 arasında seçilir.
- Parametreler başlıkta saklanır. Kullanıcı daha güçlü bir bilgisayara geçtiğinde "korumayı artır" ile
  parametreler yükseltilebilir (yalnızca şifre yuvası yeniden yazılır).
- Başlık açılırken parametreler alt sınırın altındaysa ya da üst sınırın çok üstündeyse program uyarır ve
  çalışmayı reddeder. Bu, başlığı bozarak "zayıf parametre" ya da "bellek tüketme" saldırısını önler.

Parametreler şifre yuvasının ek doğrulanan verisine (AAD) girer: biri başlıkta belleği 128 MiB'den 1 MiB'ye
düşürürse yuva açılmaz.

### 4.4 Şifre gücü ve gerçekçi beklenti

Emanet'in güvenliği sonunda **şifrenin tahmin edilemezliğine** bağlıdır. Argon2id her tahmini pahalı yapar,
ama tahmin sayısını azaltmaz. Aşağıdaki tablo bir fikir vermek içindir.

**Varsayım:** Kararlı bir saldırgan, Argon2id'nin bellek maliyetine rağmen, toplamda **saniyede 1.000 tahmin**
yapabiliyor (birkaç güçlü GPU ya da kiralık sunucu). Bu sayı bir tahmindir, ölçüm değildir.

| Şifre türü | Yaklaşık olasılık sayısı | Hepsini denemek |
|---|---|---|
| Sözlükteki bir kelime + doğum yılı (`Mustafa2003`) | ~10⁸ | ~1 gün |
| 8 karakter, küçük harf + rakam, rastgele | 36⁸ ≈ 2,8 × 10¹² | ~90 yıl |
| Rastgele seçilmiş 5 kelime (7.776 kelimelik liste) | ≈ 2,8 × 10¹⁹ | ~900 milyon yıl |
| Rastgele seçilmiş 6 kelime | ≈ 2,2 × 10²³ | ~7 trilyon yıl, pratikte imkânsız |

**Karar:** Zayıf şifre zorla engellenmez. Kurulumda ve şifre değiştirirken şifrenin tahmini gücü gösterilir,
zayıfsa açıkça uyarılır ("Bu şifre birkaç saatte kırılabilir"). Önerilen biçim: rastgele seçilmiş 5–6 kelime.

### 4.5 Şifrenin işlenmesi

- Şifre Unicode **NFC** biçimine çevrilir, sonra UTF-8 baytları Argon2id'ye verilir. Böylece aynı şifre
  Linux'ta, Windows'ta ve ileride macOS'ta aynı baytları üretir (`ş`, `ı`, `ğ` gibi harfler farklı biçimlerde
  yazılabilir).
- Baştaki ve sondaki boşluklar **kırpılmaz**; şifre ne yazıldıysa odur.
- Şifre bellekte silinebilir bir tamponda tutulur ve iş biter bitmez sıfırlanır.

### 4.6 Kurtarma anahtarı

- Kurulumda "Kurtarma anahtarı oluşturulsun mu?" diye sorulur. Varsayılan seçim **evet**tir, ama atlanabilir.
- 256 bit rastgele değer, okunması kolay gruplar hâlinde gösterilir (öneri: Crockford base32, 4'lü gruplar,
  sonda bir kontrol grubu; örnek biçim `7K2M-9QXA-…`). Kontrol grubu yanlış yazımı yakalar.
- **Yalnızca bir kez** gösterilir. Kullanıcı yazdığını doğrulamak için iki rastgele grubu tekrar girer.
- Yüksek entropili olduğu için Argon2id gerekmez; HKDF ile KEK_k türetilir.
- Kurtarma anahtarıyla açılan kasada kullanıcıdan hemen yeni şifre belirlemesi istenir.
- Kurtarma anahtarı sonradan eklenebilir, yenilenebilir ya da kaldırılabilir (yalnızca kurtarma yuvası değişir).

### 4.7 Anahtar bağlılığı

XChaCha20-Poly1305 tek başına "bu şifreli metin yalnızca bu anahtarla açılır" garantisi vermez. Emanet'te
saldırganın anahtar seçtiği bir senaryo yok, ama yine de her nesne başlığına HKDF'den türeyen 32 baytlık bir
**bağlılık değeri** konur ve çözmeden önce sabit zamanlı olarak karşılaştırılır. Maliyeti 32 bayttır; yanlış
anahtarla açma denemesini de hızlıca yakalar.

---

## 5. Dosya biçimi

Bütün sayılar **küçük endian** (little-endian) yazılır. Bütün nesneler aynı 8 baytlık ortak başlıkla başlar.

### 5.1 Ortak başlık (8 bayt)

| Ofset | Boyut | Alan | Değer |
|---|---|---|---|
| 0 | 3 | Sihirli baytlar | `4D 4B 43` (`MKC`) |
| 3 | 1 | Biçim sürümü | `01` |
| 4 | 1 | Nesne türü | `01` kasa başlığı · `02` dosya · `03` dizin |
| 5 | 1 | Algoritma takımı | `01` (bkz. [4.1](#41-algoritma-takımı-1)) |
| 6 | 2 | Bayraklar | Tür'e göre; tanımsız bitler 0 olmak zorunda |

Okuyucu tanımadığı sürüm, tür ya da takım numarasında **açık bir hata** verir; tahmin yürütmez.

### 5.2 Kasa başlığı: `kasa.emanet` (184 bayt)

| Ofset | Boyut | Alan |
|---|---|---|
| 0 | 8 | Ortak başlık (tür `01`). Bayrak biti 0: kurtarma yuvası var. Bayrak biti 1: boyut gizleme açık |
| 8 | 16 | Kasa kimliği (rastgele) |
| 24 | 4 | Argon2id bellek (KiB) |
| 28 | 4 | Argon2id tekrar sayısı |
| 32 | 4 | Argon2id paralellik |
| 36 | 16 | Argon2id tuzu (rastgele) |
| 52 | 60 | Ayrılmış (sıfır); ileride ek alanlar için |
| 112 | 72 | **Şifre yuvası:** nonce (24) + sarılmış MK (32) + etiket (16) |
| 184 | 72 | **Kurtarma yuvası** (yalnızca bayrak biti 0 açıksa): nonce (24) + sarılmış MK (32) + etiket (16) |

- Kurtarma yuvası olan başlık 256 bayt, olmayan 184 bayttır.
- **Şifre yuvasının** AAD'si başlığın ilk 112 baytıdır. Kasa kimliği, parametreler ya da tuz değişirse yuva açılmaz.
- **Kurtarma yuvasının** AAD'si yalnızca ilk 24 bayttır (ortak başlık + kasa kimliği). İki AAD'de de bayrak
  biti 0 (kurtarma yuvası var) sıfır sayılır; yuvanın varlığı zaten başlığın uzunluğundan bellidir.
  *Neden (uygulama sırasında düzeltildi):* şifre değişince tuz da değişir. Kurtarma yuvasının AAD'si tuzu
  içerseydi, şifre değiştirmek kurtarma anahtarını bilmeden mümkün olmazdı. Aynı nedenle kurtarma anahtarı
  eklemek ya da kaldırmak şifre yuvasına dokunmaz. Boyut gizleme biti iki AAD'de de vardır ve kurulumda
  belirlenir, sonradan değişmez.
- Başlığın birebir kopyası `kasa.emanet.yedek` olarak tutulur. Yedek ek bir güvenlik riski değildir (aynı
  yuvaları içerir) ama başlık bozulursa kasayı kurtarır. Açılışta ikisi karşılaştırılır; biri bozuksa diğerinden
  onarılır.

### 5.3 Dosya nesnesi: `<kimlik>.mkc`

**Başlık (107 bayt):**

| Ofset | Boyut | Alan |
|---|---|---|
| 0 | 8 | Ortak başlık (tür `02`) |
| 8 | 16 | Nesne kimliği (rastgele; dosya adıyla aynı) |
| 24 | 32 | Nesne tuzu (rastgele; her yazımda yenilenir) |
| 56 | 19 | STREAM nonce öneki (rastgele) |
| 75 | 32 | Bağlılık değeri (bkz. [4.7](#47-anahtar-bağlılığı)) |

**Gövde:** düz metin şu sırayla tek bir akış olarak şifrelenir:

```
[üst veri uzunluğu: u32][üst veri][dosyanın baytları]
```

Üst veri (öneri: sabit alanlı ikili kayıt): özgün dosya adı (UTF-8), üst dizin kimliği, özgün boyut,
değiştirilme zamanı (UTC, Unix saniyesi). Dosya adı ve üst dizin, dosyanın içinde de saklandığı için dizin
nesnesi kaybolsa bile **kurtarma taraması** klasör yapısını yeniden kurabilir.

**Parçalama (STREAM yapısı):**

- Düz metin **64 KiB**'lık parçalara bölünür, her parça ayrı ayrı XChaCha20-Poly1305 ile şifrelenir
  (parça başına +16 bayt etiket).
- Her parçanın nonce'u: `önek (19 bayt) ‖ parça sayacı (4 bayt, büyük endian) ‖ son parça bayrağı (1 bayt)`.
  Bu, Hoang–Reyhanitabar–Rogaway–Vizár'ın STREAM yapısıdır.
- Sayaç, parçaların **yer değiştirmesini**; son parça bayrağı, dosyanın sondan **kesilmesini** fark ettirir.
- Her parçanın AAD'si 107 baytlık başlığın tamamıdır; başlıkta tek bit değişirse hiçbir parça açılmaz.
- Boş dosyalar da en az bir parça (yalnızca üst veri) içerir.
- Sayaç 32 bit olduğundan tek dosya en fazla 2³² × 64 KiB (256 TiB) olabilir; exFAT sınırının çok üstünde.

**Neden parçalı?** Büyük bir videoyu açmak için tamamını belleğe almak gerekmez; bozulma olduğunda hangi
parçanın bozulduğu bilinir; okuma sırasında sahte veri asla kullanıcıya ulaşmaz (her parça doğrulanmadan
gösterilmez).

### 5.4 Dizin nesnesi: `<kimlik>.mkc`

Dosya nesnesiyle aynı yapıdadır (tür `03`, anahtarı K_dizin'den türer). Gövdesi o klasördeki kayıtların
listesidir. Her kayıt:

| Alan | Açıklama |
|---|---|
| Tür | Dosya ya da alt dizin |
| Ad | Kullanıcının gördüğü ad (UTF-8) |
| Nesne kimliği | 16 bayt |
| Başlık özeti | Nesnenin 107 baytlık başlığının SHA-256 özeti |
| Boyut, değiştirilme zamanı | Listeyi her dosyayı açmadan göstermek için |

Kök dizinin kimliği MK'den türetilir (bkz. [4.2](#42-anahtar-hiyerarşisi)); başlıkta açıkça yazmaz.

### 5.5 Neden dosya adlarını şifrelemek yerine dizin nesnesi?

Cryptomator dosya adlarını belirlenimci (deterministik) şifreleyip dosya adı olarak kullanır. Emanet'te
dosya adları **rastgele kimlik**tir, gerçek adlar şifreli dizin nesnesinin içindedir. Artıları:

- Şifreli adlar uzunluk sızdırmaz ve exFAT'in 255 karakter sınırına takılmaz.
- Ad karakter kuralı (`a-z`, `2-7`) her zaman tutar.
- Yeniden adlandırma yalnızca dizin nesnesini değiştirir, dosyaya dokunmaz.

Eksisi: dizin nesnesi tek hata noktasıdır. Bunu atomik yazma ([9](#9-dayanıklılık-usb-yazarken-çekilirse)) ve
dosyaların içindeki üst veriden kurtarma taraması ile karşılıyoruz.

### 5.6 Geri alma ve yer değiştirme saldırıları

- **Bir dosyayı başka bir dosyayla değiştirmek:** nesne kimliği hem dosya adında hem AAD'li başlıkta var;
  ayrıca anahtar nesne kimliğinden türüyor. Başka bir dosya yerine konursa açılmaz.
- **Bir dosyayı kendi eski sürümüyle değiştirmek:** her yazımda nesne tuzu yenilenir, başlık değişir.
  Dizin kaydındaki başlık özeti tutmazsa uyarı verilir.
- **Bütün kasayı eski bir kopyaya döndürmek:** fark edilemez. USB dışında güvenilir bir saklama yeri olmadan
  bunu önlemenin yolu yok. Belgede ve README'de açıkça yazılır.

### 5.7 Sızan bilgiler

Şifre bilinmeden de görülebilenler:

- Dosya ve klasör **sayısı** (nesne sayısından).
- Dosyaların **yaklaşık boyutu** (şifreli boyut ≈ özgün boyut + üst veri + parça başına 16 bayt).
- Nesnelerin değiştirilme zamanları (dosya sisteminden).
- Kasanın oluşturulma zamanı ve Argon2id parametreleri.

**Varsayılan karar (Patron değiştirebilir):** "Boyut gizleme" isteğe bağlı bir ayar olarak gelir ve kapalı
başlar. Açılırsa dosyalar örneğin 4 KiB'ın ya da 2'nin kuvvetlerinin katına doldurulur. Yer kaplar, ama
boyuttan dosya tahminini zorlaştırır. Ayar kasa başlığındaki bayraklarda tutulur.

---

## 6. USB ve kasa düzeni

```
USB/
├─ BENİOKU.txt                 Ne olduğunu ve nasıl açılacağını anlatan düz metin
└─ Emanet/
   ├─ windows/
   │  └─ emanet.exe
   ├─ linux/
   │  └─ emanet
   └─ kasa/
      ├─ kasa.emanet            Kasa başlığı
      ├─ kasa.emanet.yedek      Başlığın yedeği
      ├─ kilit.dat              Yanlış deneme sayacı (şifresiz, bkz. 8)
      └─ n/
         ├─ ab/
         │  └─ abq7x…(26 karakter).mkc
         └─ k4/
            └─ k4m2c…(26 karakter).mkc
```

- **Karar:** Kurulumda kullanıcı Windows programını, Linux programını ya da ikisini birden seçer.
  Sonradan "Diğer sistemi ekle" ile eksik olan eklenir.
- Nesne kimliği 16 bayttır, RFC 4648 base32 alfabesiyle **küçük harf, dolgusuz** yazılır: 26 karakter,
  yalnızca `a-z` ve `2-7`.
- Nesneler kimliğin ilk iki karakterine göre alt klasörlere dağıtılır (`n/ab/`). exFAT'te tek klasörde on
  binlerce dosya olması listelemeyi yavaşlatır; 1.024 alt klasör bunu önler.
- Kasa klasörünün tamamı **şifreli olduğu için** olduğu gibi başka bir diske ya da buluta yedeklenebilir.
  Bu, USB'nin kendisinin bozulmasına karşı tek gerçek önlemdir ve kullanıcıya önerilir.

---

## 7. Akışlar

### 7.1 Kurulum (yeni kasa)

1. Kullanıcı USB'yi seçer. Dosya sistemi exFAT değilse uyarılır ("Bu USB FAT32: 4 GB'tan büyük dosyalar
   eklenemez" ya da "NTFS: Linux'ta yazma sorun çıkarabilir"). Biçimlendirme Emanet'in işi değildir; yalnızca
   nasıl yapılacağı anlatılır.
2. Hangi programların USB'ye konacağı seçilir: Windows, Linux ya da ikisi.
3. Şifre girilir, iki kez. Tahmini güç gösterilir.
4. Kurtarma anahtarı istenip istenmediği sorulur; istenirse gösterilir ve doğrulanır.
5. Argon2id ölçümü yapılır (bir iki saniye), parametreler seçilir.
6. MK, kasa kimliği, tuz rastgele üretilir; başlık, yedeği ve boş kök dizin yazılır.
7. `BENİOKU.txt` yazılır.

### 7.2 Kasayı açma

1. `kilit.dat` okunur; bekleme süresi dolmadıysa geri sayım gösterilir.
2. Başlık ve yedek okunur, karşılaştırılır, parametreler sınırlar içinde mi denetlenir.
3. Şifre → Argon2id → KEK → şifre yuvası çözülür. Çözülemezse hata sayacı artar.
4. MK'den alt anahtarlar türetilir, kök dizin okunur, dosya listesi gösterilir.
5. KEK ve şifre bellekten silinir; MK kasa açık kaldıkça kilitli bellekte tutulur.

### 7.3 Dosya ekleme

Kullanıcı dosyayı pencereye sürükler. Dosya parça parça okunur ve şifrelenir; düz metin hiçbir zaman diske
yazılmaz. Yazım sırası:

1. Yeni nesne `n/xx/<kimlik>.mkc.gecici` olarak yazılır, diske boşaltılır (fsync).
2. `.gecici` → `.mkc` adına çevrilir.
3. Dizin nesnesi yeni kayıtla birlikte atomik olarak güncellenir ([9](#9-dayanıklılık-usb-yazarken-çekilirse)).

Dizin güncellenmeden önce USB çekilirse yeni dosya "sahipsiz nesne" olarak kalır; bir sonraki açılışta
kurtarma taraması onu bulur ve kullanıcıya "Yarım kalan 1 dosya bulundu, eklensin mi?" diye sorar.

### 7.4 Dosyayı açma (v1)

**Karar:** Sanal sürücü v1'de yok. Dosyalar uygulamanın içinde açılır ve çözülmüş veri yalnızca bellekte durur.

- **Uygulama içinde görüntülenecek türler:** düz metin, resim (PNG, JPEG, WebP, GIF, BMP), PDF, ses ve
  video. Ses ve videonun gerçekten oynaması webview'ün çözücülerine bağlıdır (Linux'ta GStreamer
  eklentileri); oynamayan dosya dışa aktarılır.
- **Rastgele erişim.** Büyük dosya baştan çözülmeden ortasından okunabilir: STREAM parçaları ayrı ayrı
  doğrulanır. Sondan kesilme açılışta yakalanır, çünkü son parça "son" bayrağıyla, dosya uzunluğu da üst
  verideki boyutla (ve varsa dolguyla) karşılaştırılarak denetlenir. Ortadaki bir parçanın bozukluğu ancak
  o parça okunurken görülür; bozuk parçanın hiçbir baytı verilmez. Dosya biçimi değişmemiştir.
- **Küçük resimler** Rust tarafında üretilir ve yalnızca sınırlı bir bellek önbelleğinde durur; diske
  (kasaya ya da bilgisayara) yazılmaz, kasa kilitlenince silinir.
- **Diğer türler** (örneğin `.docx`, `.xlsx`): uygulama içinde açılamaz. Kullanıcıya "Dışa aktar" sunulur ve
  açıkça uyarılır: "Dosya bu bilgisayara şifresiz kaydedilecek."

Bu, v1'in en büyük kullanım kısıtıdır: Word dosyasını açıp düzenleyip geri kaydetmek dışa aktar → düzenle →
içe aktar → sil zinciri demektir. Bunu kökten çözecek olan, v2'de isteğe bağlı gelecek sanal sürücüdür (bkz. [16](#16-açık-sorular)).

### 7.5 Dışa aktarma

Kullanıcının seçtiği konuma şifresiz kopya yazılır. Bu bilinçli bir işlemdir; her seferinde nereye yazıldığı
gösterilir. Emanet, dışa aktarılan kopyayı izlemez ya da silmez.

### 7.6 Silme ve yeniden adlandırma

- Yeniden adlandırma ve taşıma yalnızca dizin nesnelerini değiştirir. Klasörler arası taşıma iki dizini
  değiştirir ama tek onayla yazılır (§9, kural 3): dosya hiçbir anda iki yerde ya da hiçbir yerde görünmez.
- Silme önce dizin kaydını kaldırır, sonra nesne dosyasını siler. Silinen şifreli veri flash bellekte fiziksel
  olarak kalabilir (bkz. [10.4](#104-silme-ve-flash-bellek)).
- **Çöp kutusu:** arayüzde silme önce çöpe taşır. Çöp kasanın içinde, ayrılmış `/.emanet` klasöründedir;
  yani şifrelidir, yer kaplamaya devam eder, bütünlük taramasına ve anahtar yenilemeye girer. Kalıcı silme
  ve çöpü boşaltma ayrı işlemlerdir. Çöp kendiliğinden boşalmaz. Komut satırındaki `sil` kalıcıdır.

### 7.7 Şifre değiştirme ve anahtarı yenileme

- **Şifre değiştirme:** yeni tuz, yeni Argon2id çıktısı, yeni şifre yuvası. Dosyalara dokunulmaz, saniyenin
  altında biter. Önce yedek başlık, sonra asıl başlık yazılır.
- **Önemli sınır:** Biri kasanın **eski bir kopyasını** almışsa ve **eski şifreyi** biliyorsa, şifre değiştirmek
  onu durdurmaz; eski kopyadaki yuva hâlâ aynı MK'yi açar ve MK değişmediği için yeni dosyalar da açılır.
- **Anahtarı yenile:** yeni MK üretilir ve **bütün nesneler yeniden şifrelenir**. Yavaştır (kasa boyutuyla
  orantılı), yarıda kesilirse kaldığı yerden devam edebilmelidir. Şifrenin sızdığından şüphelenildiğinde
  kullanılır. Arayüzde iki işlem açıkça ayrılır.

### 7.8 Kurtarma anahtarıyla açma

Kurtarma yuvası çözülür, MK elde edilir, kullanıcı yeni şifre belirlemeden kasa açılmaz. Hata sayacı
kurtarma denemelerinde de işler.

### 7.9 Diğer sistemi ekle

Örneğin kasa yalnızca Linux programıyla kurulduysa, Linux programı içinden "Windows programını da ekle" denir.
Program kendi gömülü kopyasını yazamaz (farklı derleme); bu yüzden v1'de iki seçenek var:
(a) Her sürüm paketi iki programı da içerir ve kurulumda hangilerinin USB'ye kopyalanacağı seçilir,
(b) eksik program ayrıca indirilip USB'ye kopyalanır. **Öneri:** (a). Kasa biçimi ikisinde aynı olduğu için
programı eklemek kasaya dokunmaz.

---

## 8. Yanlış şifre kilidi

**Karar:**

- Art arda **5 yanlış** denemeden sonra **5 dakika** beklenir.
- Bekleme bittikten sonraki ilk yanlış denemede **10 dakika**, bir sonrakinde **20 dakika**.
- Doğru şifre girilince sayaç sıfırlanır.
- 20 dakikadan sonra her yanlış denemede süre ikiye katlanır, en çok **60 dakika** (40, sonra 60, 60...).
  Bu varsayılan karardır, Patron değiştirebilir.

Uygulama:

- Sayaç ve bekleme bitiş zamanı `kasa/kilit.dat` dosyasında, **şifresiz** tutulur (kasa açılmadan önce
  okunması gerektiği için).
- Bilgisayarın saati geri alınırsa bekleme sıfırlanmaz: kaydedilen "son deneme zamanı"ndan geriye giden saat
  görülürse bekleme baştan başlar.

**Dürüst sınır:** Bu kilit yalnızca **Emanet arayüzünü** kullanan birini yavaşlatır. USB'yi kopyalayan,
`kilit.dat`'ı silen ya da kendi yazdığı bir programla doğrudan başlığa saldıran birini durdurmaz. Asıl koruma
Argon2id ve şifrenin gücüdür. Kilit, "arkadaşım USB'mi buldu, birkaç tahmin denedi" senaryosu içindir.
Bu, README'de ve arayüzde aynı açıklıkla söylenir.

---

## 9. Dayanıklılık: USB yazarken çekilirse

exFAT'in günlükleme (journaling) özelliği yoktur ve yazma sırasında çekilen USB'de yarım dosya, bozuk dizin
kaydı ya da "kirli" birim kalabilir. Bu yüzden Emanet hiçbir zaman bir dosyanın **üstüne yazmaz**.

**Yazma kuralları:**

1. **Yeni nesne:** önce `.gecici` adıyla yazılır, fsync, sonra asıl adına çevrilir.
2. **Dosya içeriği değişti:** yeni içerik **yeni kimlikle** yazılır; dizin güncellenir; eski nesne en son silinir.
3. **Dizin nesnesi güncellenir** (kimliği sabit olduğu için özel sıra):
   1. Yeni sürüm `<kimlik>.mkc.gecici` olarak yazılır, fsync.
   2. Mevcut sürüm `<kimlik>.mkc.onceki` adına çevrilir.
   3. `.gecici` → `.mkc`.
   4. `.onceki` silinir.
   Bir işlem birden çok dizini değiştiriyorsa (taşıma) hepsi bu sırayla, en derindekinden köke doğru
   ve her biri bir kez yazılır; kökün yazılması tek onay anıdır. Açılış her dizin için üst dizinin
   kaydettiği özete uyan sürümü seçtiğinden yarım kalan işlem bütünüyle geri alınır.
4. **Kasa başlığı:** önce `kasa.emanet.yedek`, sonra `kasa.emanet` aynı yöntemle yazılır. İkisi aynı anda bozuk
   olamaz.

**Açılışta onarım taraması:**

- `.mkc` yoksa ama `.gecici` ve `.onceki` varsa: `.gecici` tam ve doğrulanabiliyorsa o kullanılır, değilse
  `.onceki` geri yüklenir.
- Hiçbir dizinde kaydı olmayan nesneler "sahipsiz" olarak listelenir; içlerindeki üst veriden adları ve
  ait oldukları klasör bulunup kullanıcıya geri eklemek önerilir.
- Doğrulaması tutmayan nesneler silinmez, "bozuk" olarak işaretlenip kullanıcıya gösterilir.

**Kullanıcıya:** her yazma işleminin sonunda "Kaydedildi" durumu gösterilir. Kasa kapatılırken
"Güvenle çıkarabilirsin" denir. Yazma sürerken pencere kapatılmak istenirse uyarılır.

**Test:** bu bölüm en çok test edilecek bölümdür (bkz. [13](#13-test-ve-doğrulama-planı)): her yazma adımının
arasında süreci öldüren hata enjeksiyonu testleri ve gerçek USB çekme denemeleri
([USB-TESTI.md](USB-TESTI.md)).

---

## 10. Bilgisayarda kalan izler ve bellek

Emanet, USB'nin takıldığı bilgisayara mümkün olduğunca **iz bırakmamaya** çalışır, ama yüzde yüz garanti
veremez. Bu bölüm neyin yapıldığını ve neyin elde olmadığını ayırır.

### 10.1 Yapılanlar

- **Çözülmüş veri diske yazılmaz.** Geçici klasör (`%TEMP%`, `/tmp`) kullanılmaz. Bu kural SanDisk
  SecureAccess 3.01'deki hatadan doğar: o yazılım çözülmüş dosyaları geçici klasöre kopyalıyordu ve bu
  kopyalar bazı durumlarda (düzenleme sürerken çıkış, çökme) diskte kalıyordu (CVE-2017-16560).
- **Ayar ve önbellek USB'de.** Program bilgisayarın kullanıcı klasörüne ayar yazmaz.
- **Anahtarlar silinir.** Şifre, KEK ve MK `zeroize` ile işi bitince sıfırlanır.
- **Anahtarlar kilitli bellekte.** MK, işletim sisteminin takas alanına yazmaması için kilitli bellek
  sayfalarında tutulur (Linux `mlock`, Windows `VirtualLock`). Kilitleme başarısız olursa program çalışır ama
  bunu günlüğe yazar.
- **Bellek dökümü kapalı.** Linux'ta süreç başında çekirdek dökümü kapatılır (`PR_SET_DUMPABLE`).
- **Arayüz önbelleği.** (4. aşama) Tauri'nin web görünümü dosyaları kendi önbelleğine yazabilir. Çözülmüş
  içerik `no-store` başlığıyla sunulur; pencere gizli (incognito) kiptedir. Medya için yerel ağ sunucusu
  açılmaz: içerik ya komut yanıtıyla ya da yalnızca bu pencerenin görebildiği `emanet-medya` protokolüyle,
  rastgele 128 bitlik bir jetonla gider.
- **Otomatik kilit.** Belirli süre işlem yapılmazsa (öneri: 10 dakika) kasa kendini kapatır ve anahtarlar
  silinir.

### 10.2 Elde olmayanlar

- **Takas alanı ve uyku dosyası:** kasa açıkken bilgisayar uykuya ya da hazırda bekletmeye geçerse bellek
  içeriği diske yazılabilir. Kilitli bellek MK'yi korur, ama görüntülenen dosyanın içeriği arayüz tarafında
  kilitli bellekte değildir. Aynısı küçük resimler ve oynatılan medya için de geçerlidir: Emanet kendi
  kopyalarını kilitlemede bırakır, webview'e geçmiş baytların ne zaman silineceğini webview belirler.
- **İşletim sisteminin kendi izleri:** küçük resim önbelleği, "son açılanlar" listeleri, arama dizinleme.
  Uygulama içinde görüntüleme bunları büyük ölçüde önler; dışa aktarılan dosyalar için önlenemez.
- **Ekran görüntüsü, pano:** kullanıcının kopyaladığı metin panoda kalır.

### 10.3 Kapsam dışı

Tuş kaydedici, ekran kaydı, bellek okuyan zararlı yazılım. Ele geçirilmiş bir bilgisayarda Emanet açılmamalıdır.

### 10.4 Silme ve flash bellek

USB bellekler aşınma dengeleme (wear leveling) yapar; bir dosyanın "üstüne yazmak" eski bloğu fiziksel olarak
silmeyi garanti etmez. Bu yüzden Emanet "güvenli silme" vaat **etmez**. Silinen dosyaların şifreli artıkları
flash yongada kalabilir, ama şifre bilinmedikçe açılamaz. Şifrenin sızdığından şüphelenen kullanıcı için doğru
araç "Anahtarı yenile"dir ([7.7](#77-şifre-değiştirme-ve-anahtarı-yenileme)); o bile eski artıkları silmez,
yalnızca yeni anahtarla devam eder.

---

## 11. Platformlar ve dağıtım

### 11.1 Linux

- **Komut satırı programı:** musl ile **statik** derlenir. Hiçbir sistem kütüphanesine ihtiyaç duymaz;
  herhangi bir dağıtımda çalışır.
- **Arayüz (4. aşama):** Tauri, Linux'ta sistemdeki WebKitGTK kütüphanesini kullanır; bu yüzden arayüzlü
  program tam statik **olamaz**. **Açık soru:** sistemde WebKitGTK yoksa ne olacak? Seçenekler: (a) uyarıp komut
  satırına yönlendirmek, (b) kütüphaneleri içine alan AppImage (boyut büyür, ~80 MB+).
- USB'den çalıştırma: bazı dağıtımlar USB'yi `noexec` ile bağlar. Bu durumda program çalışmaz; `BENİOKU.txt`
  çözümünü anlatır.

### 11.2 Windows

- Tek `emanet.exe`, kurulum ve yönetici izni gerektirmez.
- Arayüz Microsoft Edge WebView2 ister. Windows 11'de hazır gelir, Windows 10'da çoğunlukla Edge ile gelmiştir.
  **Açık soru:** WebView2 yoksa ne olacak? Seçenekler: (a) uyarı, (b) sabit sürüm WebView2'yi pakete gömmek
  (boyut çok büyür).
- **İmza:** program başlangıçta imzasız olacak ve Windows SmartScreen "bilinmeyen yayıncı" uyarısı verecek.
  Açık kaynak projelere ücretsiz kod imzalama sağlayan SignPath Foundation'a başvurulacak; kabul garantisi yok.
  Kabul edilmezse README "Ek bilgi → Yine de çalıştır" adımını ve SHA-256 doğrulamasını anlatır.

### 11.3 Sürüm paketi

Her sürümde: Linux ve Windows programları, `BENİOKU.txt`, `SHA256SUMS`. İleride sürüm imzası (öneri: Ed25519 ya
da minisign). Kullanıcıya önerilen alışkanlık: programı USB'ye koymadan önce özeti başka bir bilgisayardan
doğrulamak.

---

## 12. Yazılım mimarisi

Rust çalışma alanı (workspace), bağımlılık yönü aşağıya doğru:

```
emanet-gui (Tauri)      emanet-cli
        \                 /
         \               /
          emanet-vault            emanet-drive (en son)
               │                        │
          emanet-core ◀─────────────────┘
```

| Crate | Sorumluluk | Bilmediği şey |
|---|---|---|
| `emanet-core` | Kripto, anahtar hiyerarşisi, ikili biçimler (başlık, nesne, dizin), STREAM okuma/yazma | Dosya sistemi, USB, arayüz. Bayt dizileri ve okuyucu/yazıcı arayüzleriyle çalışır |
| `emanet-vault` | Kasa işlemleri: kur, aç, ekle, sil, taşı, şifre değiştir, anahtar yenile, onarım taraması, kilit sayacı, atomik yazma | Arayüz. Platforma özgü kısımlar (fsync, mlock) küçük bir katmanda |
| `emanet-platform` | İşletim sistemine özgü süreç sertleştirme (çekirdek dökümü, `ptrace`, Windows hata raporu) ve anahtarlar için kilitli bellek havuzu. Çalışma alanında `unsafe` yalnızca burada, gerekçesiyle | Kasa işlemleri |
| `emanet-cli` | Komut satırı: `emanet kur`, `bilgi`, `listele`, `ekle`, `disa-aktar`, `oku`, `klasor`, `tasi`, `sil`, `sifre`, `koruma-artir`, `kurtar`, `kurtarma`, `anahtar-yenile`, `onar`, `usb-testi` (ayrıntı: `emanet --yardim`) | |
| `emanet-uygulama` + `masaustu/` (şemada `emanet-gui`) | Arayüzün hizmet katmanı (eşzamanlılık, medya, küçük resim, çöp kutusu) ve Tauri kabuğu | Kripto ayrıntısı |
| `emanet-drive` | Sanal sürücü: Linux FUSE, Windows WinFsp | Karar verilirse, en son |

İlkeler:

- `emanet-core`, `emanet-vault` ve `emanet-cli` içinde `unsafe` yok (`forbid`). İşletim sistemi çağrıları
  `emanet-platform`'da, her birinin yanında gerekçesiyle yazılır.
- Uygulama sırasında verilen ve belgede ayrıntısı olmayan kararlar [UYGULAMA-NOTLARI.md](UYGULAMA-NOTLARI.md)'dedir.
- Hata türleri açık: "yanlış şifre", "bozuk dosya", "bilinmeyen sürüm", "yer kalmadı" birbirinden ayrılır;
  kullanıcıya hiçbir zaman çiğ hata metni gösterilmez.
- Günlük kayıtlarına dosya adı, şifre, anahtar ya da içerik yazılmaz.

---

## 13. Test ve doğrulama planı

| Katman | Ne | Nasıl |
|---|---|---|
| Yapı taşları | XChaCha20-Poly1305, Argon2id, HKDF doğru mu? | Resmî test vektörleri (RFC 9106, RFC 5869, XChaCha taslağı) ve Wycheproof vektörleri |
| Biçim | Başlık ve nesneler belgeyle birebir mi? | Emanet'in **kendi test vektörleri**: sabit şifre, tuz ve anahtarla üretilmiş örnek kasa depoya konur; her sürüm onu açabilmek zorunda |
| Gidiş-dönüş | Şifrele → çöz aynı veriyi veriyor mu? | Özellik tabanlı testler (proptest): rastgele boyutlar, boş dosya, tam 64 KiB, 64 KiB + 1 |
| Kurcalama | Tek bit değişince, parça silinince, sırası değişince, sondan kesilince fark ediliyor mu? | Her baytı tek tek bozan testler |
| Ayrıştırıcı | Bozuk ya da kötü niyetli dosya çökertiyor mu? | Bulanıklaştırma (cargo-fuzz) başlık, nesne ve dizin ayrıştırıcılarında |
| Dayanıklılık | USB yazarken çekilirse kasa açılıyor mu? | Her yazma adımı arasında süreci öldüren hata enjeksiyonu; gerçek USB ile Linux ve Windows'ta çekme denemeleri |
| Çapraz platform | Linux'ta kurulan kasa Windows'ta açılıyor mu, tersi? | CI'da iki işletim sistemi; birinin ürettiği kasa diğerinde açılır |
| Performans | Argon2id gerçekten ~1 sn mi? Eski dizüstünde açılıyor mu? | Ölçüm komutu; en az bir eski bilgisayarda elle deneme |
| Gözden geçirme | Kripto birleştirme doğru mu? | Kripto çekirdeği satır satır gözden geçirilir; v1 öncesi bağımsız bir göz (topluluk ya da gönüllü denetim) aranır |

Her teslimde hangi testin hangi komutla çalıştırıldığı ve sonucu yazılır. Kırmızı test gizlenmez.

---

## 14. Arayüz ilkeleri

Hedef: **Kaspersky ciddiyetinde, kurumsal ama kolay** bir arayüz. Kopya değil, o duygu: güven veren, sade,
kalabalık olmayan.

- Az renk: koyu ya da açık nötr zemin, tek vurgu rengi, uyarılar için ayrı ve tutarlı bir renk.
- Net hiyerarşi: her ekranda tek bir ana eylem.
- İkon karmaşası yok, süs animasyonu yok, rastgele gradyan yok.
- Türkçe öncelikli, sade dil: "Kasayı aç", "Dosya ekle", "Şifreyi değiştir".
- Güvenlik durumunu dürüstçe gösteren küçük bir alan: "Kasa açık · 10 dk sonra otomatik kilitlenecek".

**Süreç:** Arayüz kodundan önce (1) tasarım sistemi (renk, yazı, boşluk, bileşenler) ve (2) tıklanabilir bir
maket hazırlanır. Mustafa Kemal "bu" demeden tek satır arayüz kodu yazılmaz.

---

## 15. Lisans ve ad hakkı

- **Karar:** Kod **GNU Affero Genel Kamu Lisansı sürüm 3 (AGPL-3.0)** ile yayımlanır.
- Her kaynak dosyanın başında: `Copyright © Mustafa Kemal Çıngıl` ve AGPL-3.0 bildirimi.
- **Katkı sözleşmesi (CLA):** Dışarıdan katkı kabul edilmeden önce katkıcıların imzalaması istenir. Amacı,
  Mustafa Kemal'in ileride projeyi farklı bir lisansla (örneğin ticari lisans) da sunabilmesidir. Metni
  ayrıca hazırlanacak.
- **Ad ve logo:** "Emanet adı ve logosu Mustafa Kemal Çıngıl'a aittir." AGPL-3.0'ın 7(e) maddesi, lisansın
  ticari ad ve marka hakkı vermediğini belirtmeye izin verir. Çatallar (fork) farklı bir ad kullanmalıdır.
  Bu not tescilli marka anlamına gelmez.

---

## 16. Açık sorular

İlk üç soru için önerilen seçenek **varsayılan karar** olarak belgeye işlendi. Bunlar Patron'un onayını
bekleyen varsayılanlardır; Patron değiştirirse belge güncellenir.

| # | Soru | Seçenekler | Varsayılan karar |
|---|---|---|---|
| 1 | Sanal sürücü olacak mı, ne zaman? | (a) Hiç, (b) v2'de isteğe bağlı, (c) v1'e al | (b). Word/Excel düzenlemeyi kökten çözer ama Windows'ta WinFsp kurulumu (yönetici izni) ister; taşınabilirlik hedefiyle çatışır, bu yüzden isteğe bağlı |
| 2 | 20 dakikadan sonraki kilit süresi | Sabit 20 dk / ikiye katlanarak sınırlı / sınırsız | İkiye katlanarak en çok 60 dk |
| 3 | Boyut gizleme | Kapalı / isteğe bağlı / hep açık | İsteğe bağlı, varsayılan kapalı |

Kalan sorular hâlâ açık:

| # | Soru | Seçenekler | Öneri |
|---|---|---|---|
| 4 | Linux arayüzünde WebKitGTK yoksa | Uyarı + komut satırı / AppImage | Önce uyarı + komut satırı, ilgi olursa AppImage |
| 5 | Windows'ta WebView2 yoksa | Uyarı / sabit sürüm gömme | Uyarı |
| 6 | Argon2id varsayılanları | Ölçümle | 2. aşamada ölçüp bu belgeye yazmak |
| 7 | Kurtarma anahtarı biçimi | Harf-rakam grupları / kelime listesi | Crockford base32 grupları (Türkçe kelime listesi ayrı bir iş) |
| 8 | Çöp kutusu | Yok / var | **Yapıldı:** kasa içinde, şifreli (§7.6) |
| 9 | Uygulama içinde açılacak türler | Metin, resim, PDF, ses/video | **Yapıldı:** hepsi (§7.4) |
| 10 | Otomatik kilit süresi | 5 / 10 / 30 dk / ayarlanabilir | 10 dk, ayarlanabilir |

---

## 17. Kaynaklar

- RFC 9106, *Argon2 Memory-Hard Function for Password Hashing and Proof-of-Work Applications* (2021).
- RFC 8439, *ChaCha20 and Poly1305 for IETF Protocols* (2018).
- draft-irtf-cfrg-xchacha, *XChaCha: eXtended-nonce ChaCha and AEAD_XChaCha20_Poly1305*.
- RFC 5869, *HMAC-based Extract-and-Expand Key Derivation Function (HKDF)* (2010).
- RFC 4648, *The Base16, Base32, and Base64 Data Encodings* (2006).
- V. T. Hoang, R. Reyhanitabar, P. Rogaway, D. Vizár, *Online Authenticated-Encryption and its Nonce-Reuse
  Misuse-Resistance*, CRYPTO 2015 (STREAM yapısı).
- J. Len, P. Grubbs, T. Ristenpart, *Partitioning Oracle Attacks*, USENIX Security 2021 (anahtar bağlılığı).
- Cryptomator, *Vault Format 8* belgeleri (dosya başına şifreleme yaklaşımı).
- CVE-2017-16560: SanDisk Secure Access 3.01, çözülmüş dosyaların geçici klasörde kalması.
- CVE-2021-36750: ENC DataVault (7.2 öncesi) ve onu kullanan SanDisk SecureAccess 3.02, zayıf anahtar türetme.
- Project Wycheproof, kripto kütüphaneleri için test vektörleri.
- GNU Affero General Public License v3, madde 7(e).

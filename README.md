<p align="center">
  <img src="docs/assets/banner.svg" alt="Emanet: şifren olmadan hiçbir şey açılmaz. Taşınabilir, çevrimdışı, şifreli USB kasası." width="100%">
</p>

<p align="center">
  <b>USB belleğine tak, şifreni gir, dosyaların açılsın. USB kaybolsa da çalınsa da şifren olmadan kimse içini göremez. İnternet, hesap ve abonelik istemez.</b>
</p>

<p align="center">
  <img alt="Durum: tasarım aşaması" src="https://img.shields.io/badge/durum-tasar%C4%B1m%20a%C5%9Famas%C4%B1-e5a23a">
  <img alt="Linux ve Windows" src="https://img.shields.io/badge/platform-Linux%20%7C%20Windows-20c497">
  <img alt="Rust" src="https://img.shields.io/badge/Rust-%C3%A7ekirdek-orange">
  <img alt="İnternet gerekmez" src="https://img.shields.io/badge/internet-gerekmez-2ea44f">
  <img alt="Lisans: AGPL-3.0" src="https://img.shields.io/badge/lisans-AGPL--3.0-blue">
</p>

<p align="center">
  <a href="#emanet-nedir">Emanet nedir?</a> ·
  <a href="#neler-yapacak">Neler yapacak?</a> ·
  <a href="#nasıl-korur">Nasıl korur?</a> ·
  <a href="#neyi-korumaz">Neyi korumaz?</a> ·
  <a href="#neden-emanet">Neden Emanet?</a> ·
  <a href="#durum-ve-yol-haritası">Durum</a> ·
  <a href="#geliştiriciler-için">Geliştiriciler</a>
</p>

> 🚧 **Emanet şu an tasarım aşamasında.** Bu sayfa planlanan ilk sürümü anlatır; henüz indirilebilir bir
> sürüm yok. Bütün kararlar ve gerekçeleri [tasarım belgesinde](docs/TASARIM.md).

---

## Emanet nedir?

USB belleğini hep yanında taşıyorsun: kimlik fotokopisi, sözleşmeler, ödevler, kişisel notlar. Bir gün
cebinden düşerse? Bulan kişi bilgisayarına takar ve her şeyi görür.

**Emanet bunun olmasını engeller.** USB'nin içinde küçük bir program ve şifreli bir kasa durur. Takarsın,
programı açarsın, şifreni girersin; dosyaların karşına gelir. Kasayı kapattığında USB'de yalnızca anlamsız
görünen şifreli dosyalar kalır.

- **Kurulum gerekmez:** program USB'den çalışır, yönetici izni istemez.
- **İnternet gerekmez:** hesap, sunucu, bulut, abonelik yok. Her şey USB'nin içinde.
- **Aynı kasa iki sistemde:** Linux'ta eklediğin dosyayı Windows'ta açarsın.

> **Kısaca:** USB'ni kaybetsen bile verin emanette kalır.

## Kimler için?

- USB'sinde kişisel ya da resmî belge taşıyanlar
- Okul, iş ve ev bilgisayarları arasında dosya taşıyıp iz bırakmak istemeyenler
- Hem Linux hem Windows kullananlar
- Abonelikli, buluta bağlı ve kapalı kaynak şifreleme araçlarından sıkılanlar

---

## Neler yapacak?

<p align="center">
  <img src="docs/assets/ozellikler.svg" alt="Planlanan ilk sürüm: şifresiz açılmaz, internet istemez, Linux ve Windows, açık kopya bırakmaz, yanlış şifre kilidi, kurtarma anahtarı" width="100%">
</p>

### 🔐 Kasa kur
USB'yi seçersin, şifreni iki kez yazarsın. Emanet şifrenin ne kadar güçlü olduğunu söyler; zayıfsa açıkça
uyarır ama seni zorlamaz. USB'ye hangi programın konacağını seçersin: Windows, Linux ya da ikisi. Sonradan
eksik olanı eklemek de mümkün.

### 📂 Dosya ekle, aç, dışa aktar
Dosyaları pencereye sürükle bırak; Emanet onları parça parça şifreleyip kasaya koyar. Metin, resim ve PDF
dosyalarını **uygulamanın içinde** açarsın: çözülen içerik yalnızca bellekte durur, bilgisayarın diskine ya da
geçici klasörüne yazılmaz. Başka türleri (örneğin Word dosyası) açmak için dışa aktarırsın; Emanet o zaman
dosyanın bilgisayara şifresiz kaydedileceğini açıkça söyler.

### 🐧 Linux ve 🪟 Windows
Kasa biçimi iki sistemde birebir aynıdır. USB exFAT biçimindeyse ikisinde de hiçbir şey kurmadan okunur ve
yazılır. macOS sonraki etapta.

### ⏳ Yanlış şifre kilidi
Art arda 5 yanlış denemeden sonra 5 dakika, sonra 10, sonra 20 dakika beklersin; sonrasında süre ikiye katlanarak en çok 60 dakikaya çıkar. USB'yi bulup birkaç tahmin
deneyen birini yavaşlatır. (Neyi durdurmadığını [aşağıda](#neyi-korumaz) dürüstçe yazdık.)

### 🔑 Şifre değiştirme ve kurtarma anahtarı
Şifreni saniyeler içinde değiştirirsin; dosyaların yeniden şifrelenmez. İstersen kurulumda bir **kurtarma
anahtarı** alırsın: yalnızca bir kez gösterilir, bir kâğıda yazıp saklarsın. Şifreni unutursan tek çıkış yolu
odur. Kurtarma anahtarı almadıysan ve şifreni unuttuysan, dosyaların **kimse tarafından** açılamaz; biz dahil.

### 🛟 USB yazarken çekilirse
Emanet hiçbir dosyanın üstüne doğrudan yazmaz: önce yenisini yazar, sonra yer değiştirir. USB o anda çekilirse
en fazla o an kaydedilen değişiklik kaybolur, kasa açılmaya devam eder. Yarım kalan dosyaları bir sonraki
açılışta bulup sana sorar.

---

## Nasıl korur?

<p align="center">
  <img src="docs/assets/anahtar-akisi.svg" alt="Anahtar akışı: şifre ve tuz Argon2id'den geçer, kapı anahtarı şifre yuvasını açar, ana anahtar elde edilir; isteğe bağlı kurtarma anahtarı aynı ana anahtarı ayrı bir yuvadan açar; ana anahtardan her dosyaya ayrı anahtar türetilir" width="100%">
</p>

- **Şifren hiçbir yerde saklanmaz.** Her açılışta şifrenden **Argon2id** ile bir anahtar türetilir. Argon2id
  bilerek yavaştır ve çok bellek ister: senin için bir saniye, şifreni tahmin etmeye çalışan biri için her
  tahminde bir saniye ve yüzlerce megabayt bellek.
- **Dosyalar rastgele bir ana anahtarla korunur.** Şifren yalnızca o ana anahtarın kilidini açar. Şifreni
  değiştirdiğinde yalnızca bu kilit değişir.
- **Her dosyanın kendi anahtarı vardır.** Dosyalar **XChaCha20-Poly1305** ile şifrelenir. Bu yöntem içeriği
  gizlemenin yanında değiştirilip değiştirilmediğini de denetler: tek bir bit bile oynanmışsa Emanet bunu fark
  eder ve bozuk veriyi sana "doğru" diye göstermez.
- **Dosya adları da gizlidir.** USB'de `k4m2c…q7x.mkc` gibi anlamsız adlar görünür; gerçek adlar ve klasör
  yapısı şifreli kayıtların içindedir.
- **Kaynak kodun açık olması bir şey değiştirmez.** Güvenlik algoritmanın gizliliğine değil, yalnızca şifrenin
  gizliliğine dayanır (Kerckhoffs ilkesi). Herkes kodu okuyabilir, denetleyebilir.

Şifreli her dosya `.mkc` uzantılıdır ve `MKC` baytlarıyla başlar. Dosya biçiminin bayt bayt tarifi
[tasarım belgesinde](docs/TASARIM.md#5-dosya-biçimi).

## Neyi korumaz?

Güvenlik yazılımında en tehlikeli şey abartılı vaattir. Emanet'in **koruyamadığı** durumlar:

> ⚠️ **Zayıf şifre.** Emanet her tahmini pahalı yapar, ama tahmin sayısını azaltamaz. `Mustafa2003` gibi bir
> şifre yaklaşık bir günde kırılabilir. Rastgele seçilmiş 5–6 kelimeden oluşan bir şifre pratikte kırılamaz.

- **Ele geçirilmiş bilgisayar.** Kasayı açtığın bilgisayarda tuş kaydedici ya da casus yazılım varsa şifren ve
  açtığın dosyalar çalınabilir. Güvenmediğin bilgisayarda kasanı açma.
- **USB'yi alıp geri bırakan biri.** Program USB'de şifresiz durmak zorunda. Biri programı casus yazılımlı bir
  kopyayla değiştirip USB'yi geri bırakırsa bir sonraki açılışta şifreni alabilir. Şüphelenirsen programı
  yeniden indir ve özetini doğrula.
- **Yanlış şifre kilidi** yalnızca Emanet'in kendi penceresini kullanan birini yavaşlatır. USB'yi kopyalayıp
  kendi aracıyla saldıran birini durdurmaz; oradaki asıl koruma Argon2id ve şifrenin gücüdür.
- **Bilgisayarda kalan izler.** Emanet geçici dosya yazmaz ve anahtarları bellekten siler, ama işletim
  sisteminin takas alanı, uyku dosyası ya da dışa aktardığın dosyalar üzerinde tam denetimi yoktur.
- **Kasanın tamamının eski bir kopyayla değiştirilmesi** fark edilmez. Tek tek dosyalarla oynanması ise fark edilir.
- **Görülebilenler:** dosya sayısı, yaklaşık boyutları ve değiştirilme zamanları. İçerikleri ve adları görülemez.
- **USB'nin kendisinin bozulması.** Flash bellekler bozulabilir. Kasa klasörü şifreli olduğu için olduğu gibi
  başka bir diske ya da buluta yedeklenebilir; yedek almanı öneririz.

Ayrıntılı tehdit modeli: [tasarım belgesi, bölüm 3](docs/TASARIM.md#3-tehdit-modeli).

---

## Neden Emanet?

Taşınabilir şifreleme için iyi araçlar zaten var. Emanet'in hedefi şu dördünü **aynı anda** sunmak:
kurulumsuz ve yönetici izni istemeden USB'den çalışma, Linux desteği, açık kaynak, abonelik ve bulut olmaması.

| | Emanet (hedef) | VeraCrypt | Cryptomator | OneSpace |
|---|---|---|---|---|
| Açık kaynak | ✅ | ✅ | ✅ | ❌ |
| Linux | ✅ | ✅ | ✅ | ❌ |
| Kurulumsuz, yönetici izni olmadan USB'den çalışma | ✅ | ❌ (kap bağlamak yönetici izni ister) | ➖ | ➖ |
| Abonelik ve hesap yok | ✅ | ✅ | ✅ (masaüstü) | ❌ |
| Bulut gerektirmez | ✅ | ✅ | ✅ | ❌ (bulut odaklı) |
| Dosya başına şifreleme | ✅ | ❌ (tek büyük kap dosyası) | ✅ | ➖ |
| Sanal sürücü | ⏳ v2'de, isteğe bağlı | ✅ | ✅ | ➖ |

<sub>Karşılaştırma Aralık 2026'daki bilgimize dayanır; diğer ürünler değişmiş olabilir. ➖: bu tablo için doğrulanmadı.</sub>

Ders aldığımız bir şey daha var: bu türden ürünlerde geçmişte **çözülmüş dosyaların geçici klasörde kalması**
(SanDisk Secure Access 3.01, CVE-2017-16560) ve **zayıf anahtar türetme** (ENC DataVault 7.2 öncesi ve onu
kullanan SanDisk SecureAccess 3.02, CVE-2021-36750) gibi hatalar bulundu. Emanet'in iki temel kuralı bu iki
hatanın tersidir: çözülmüş veri diske yazılmaz, şifreden anahtar güncel ve pahalı bir yöntemle türetilir.

---

## Durum ve yol haritası

| Aşama | İçerik | Durum |
|---|---|---|
| 1 | Tasarım belgesi: tehdit modeli, dosya biçimi, kriptografi, USB düzeni | 🟡 Taslak, onay bekliyor |
| 2 | Kasa çekirdeği + komut satırı + testler (test vektörleri, bozulma, USB çekme, Linux ↔ Windows) | ⏳ Sırada |
| 3 | Arayüz tasarım sistemi ve tıklanabilir maket; **onaydan önce arayüz kodu yazılmaz** | ⏳ |
| 4 | Tauri arayüzü (Linux + Windows) | ⏳ |
| 5 | Sanal sürücü (isteğe bağlı, v2) | ⏳ |
| — | macOS | ⏳ Sonraki etap |

**Arayüz hedefi:** kurumsal bir güvenlik ürününün ciddiyetinde, ama ilk kez kullanan birinin de yardım almadan
kullanabileceği sadelikte. Az renk, net hiyerarşi, her ekranda tek bir ana eylem. Süs ve gösteriş yok.

---

## Geliştiriciler için

Emanet'i kullanmak için bu bölümü okuman gerekmez.

<details>
<summary><b>Mimari</b></summary>

Rust çalışma alanı; bağımlılık yönü yukarıdan aşağıya:

```
emanet-gui (Tauri)      emanet-cli
        \                 /
          emanet-vault            emanet-drive (en son)
               │                        │
          emanet-core ◀─────────────────┘
```

- **`emanet-core`:** kripto, anahtar hiyerarşisi, ikili biçimler, parçalı şifreleme. Dosya sistemini bilmez.
- **`emanet-vault`:** kasa işlemleri, atomik yazma, onarım taraması, yanlış şifre sayacı.
- **`emanet-cli`:** komut satırı (`kur`, `ac`, `ekle`, `listele`, `disa-aktar`, `sifre`, `onar`).
- **`emanet-gui`:** Tauri arayüzü, maket onayından sonra.
- **`emanet-drive`:** Linux FUSE, Windows WinFsp; karar verilirse, en son.

Kriptografik yapı taşları kendimiz yazılmaz; RustCrypto kütüphaneleri kullanılır. Bizim yazdığımız birleştirme
katmanı satır satır gözden geçirilir.

</details>

<details>
<summary><b>Kriptografi özeti</b></summary>

| Görev | Seçim |
|---|---|
| Şifreden anahtar | Argon2id, rastgele 16 bayt tuz, ~1 sn/deneme (128 MiB – 1 GiB bellek, kurulumda ölçülür) |
| Şifreleme | XChaCha20-Poly1305, 64 KiB'lık parçalar, STREAM yapısı (sıra değiştirme ve kesme fark edilir) |
| Alt anahtarlar | HKDF-SHA-256; her dosyaya ayrı anahtar |
| Anahtar hiyerarşisi | Şifre → Argon2id → KEK → ana anahtar (MK) → dosya anahtarları |
| Kurtarma | İsteğe bağlı 256 bit kurtarma anahtarı, aynı MK'yi ayrı bir yuvadan açar |
| Kripto çevikliği | Başlıkta algoritma takımı alanı; eski kasalar yeni sürümlerde açılmaya devam eder |

Ayrıntı ve gerekçeler: [docs/TASARIM.md](docs/TASARIM.md#4-kriptografi).

</details>

<details>
<summary><b>USB düzeni</b></summary>

```
USB/
├─ BENİOKU.txt
└─ Emanet/
   ├─ windows/emanet.exe
   ├─ linux/emanet               (musl ile statik derlenmiş)
   └─ kasa/
      ├─ kasa.emanet             kasa başlığı (tuz, Argon2id ayarları, şifreli ana anahtar)
      ├─ kasa.emanet.yedek       başlığın yedeği
      ├─ kilit.dat               yanlış deneme sayacı
      └─ n/ab/abq7x….mkc         şifreli nesneler (dosyalar ve klasör kayıtları)
```

Şifreli nesne adları 26 karakterlik rastgele kimliklerdir ve yalnızca `a-z` ile `2-7` içerir; exFAT'te iki
işletim sisteminde de sorun çıkarmaz.

</details>

<details>
<summary><b>Test planı</b></summary>

- Resmî test vektörleri (RFC 9106, RFC 5869, XChaCha taslağı) ve Project Wycheproof
- Emanet'in kendi test vektörleri: depoda sabit bir örnek kasa; her sürüm onu açabilmek zorunda
- Özellik tabanlı gidiş-dönüş testleri (boş dosya, tam 64 KiB, 64 KiB + 1…)
- Her baytı tek tek bozan kurcalama testleri
- Ayrıştırıcılarda bulanıklaştırma (cargo-fuzz)
- Her yazma adımı arasında süreci öldüren hata enjeksiyonu ve gerçek USB çekme denemeleri
- CI'da Linux'ta kurulan kasanın Windows'ta açılması ve tersi

</details>

<details>
<summary><b>Katkı</b></summary>

Proje şu an tasarım aşamasında. Tasarım belgesine yorum ve itirazlar [issue](https://github.com/MustafaKemal0146/emanet/issues)
olarak açılabilir. Kod katkısı kabul edilmeye başladığında katkıcılardan bir **katkı sözleşmesi (CLA)**
imzalamaları istenecek; metni o zaman eklenecek.

Güvenlik açığı bulursan lütfen herkese açık issue yerine doğrudan proje sahibine yaz.

</details>

---

## Lisans

Emanet, [GNU Affero Genel Kamu Lisansı sürüm 3](LICENSE) (AGPL-3.0) ile yayımlanır. Kodu okuyabilir,
değiştirebilir ve paylaşabilirsin; değiştirdiğin sürümü dağıtırsan ya da ağ üzerinden kullandırırsan, kaynak
kodunu da aynı lisansla açman gerekir.

**Emanet adı ve logosu Mustafa Kemal Çıngıl'a aittir.** Lisans, ad ve logo üzerinde hak vermez
(AGPL-3.0, madde 7(e)); çatallar farklı bir ad kullanmalıdır. Ayrıntı: [NOTICE](NOTICE).

Copyright © 2026 Mustafa Kemal Çıngıl

---

<p align="center">
  <sub>Şifren sende, verin USB'de, anahtarı kimse saklamaz. · Çevrimdışı, aboneliksiz, açık kaynak.</sub>
</p>

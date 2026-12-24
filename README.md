<p align="center">
  <img src="docs/assets/banner.svg" alt="Emanet: şifren olmadan hiçbir şey açılmaz. Taşınabilir, çevrimdışı, şifreli USB kasası." width="100%">
</p>

<p align="center">
  <b>USB belleğine tak, şifreni gir, dosyaların açılsın. USB kaybolsa da çalınsa da şifren olmadan kimse içini göremez. İnternet, hesap ve abonelik istemez.</b>
</p>

<p align="center">
  <a href="https://github.com/MustafaKemal0146/emanet/releases/tag/v1.0.0"><img alt="Sürüm: v1.0.0" src="https://img.shields.io/badge/s%C3%BCr%C3%BCm-v1.0.0-e5a23a"></a>
  <img alt="Windows 10/11 ve Linux" src="https://img.shields.io/badge/platform-Windows%2010%2F11%20%7C%20Linux-20c497">
  <img alt="Rust ve Tauri" src="https://img.shields.io/badge/Rust%20%2B%20Tauri-masa%C3%BCst%C3%BC-orange">
  <img alt="İnternet gerekmez" src="https://img.shields.io/badge/internet-gerekmez-2ea44f">
  <img alt="Lisans: AGPL-3.0" src="https://img.shields.io/badge/lisans-AGPL--3.0-blue">
</p>

<p align="center">
  <a href="#emanet-nedir">Emanet nedir?</a> ·
  <a href="#ekran-görüntüleri">Ekranlar</a> ·
  <a href="#neler-yapar">Neler yapar?</a> ·
  <a href="#nasıl-korur">Nasıl korur?</a> ·
  <a href="#neyi-korumaz">Neyi korumaz?</a> ·
  <a href="#neden-emanet">Neden Emanet?</a> ·
  <a href="#nasıl-indirilir">İndirme</a> ·
  <a href="#durum-ve-yol-haritası">Durum</a> ·
  <a href="#geliştiriciler-için">Geliştiriciler</a>
</p>

> 📦 **İlk kararlı sürüm yayında: [Emanet v1.0.0](https://github.com/MustafaKemal0146/emanet/releases/tag/v1.0.0)**
> (Windows ve Linux). Genel kontroller yapıldı ve ilk sürüme çıkıldı. Yenilikler: dosya yöneticisi gibi çalışan
> dosya ekranı, resim ve video küçük resimleri, uygulama içinde video ve ses oynatma, şifreli çöp kutusu.
> Şifreleme henüz bağımsız bir denetimden geçmedi; gerçek verilerini koymadan önce yedek al. Ayrıntılar
> [indirme bölümünde](#nasıl-indirilir), bütün kararlar ve gerekçeleri [tasarım belgesinde](docs/TASARIM.md).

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

## Ekran görüntüleri

<p align="center">
  <img src="docs/assets/ekran/kilit.png" alt="Kilit ekranı: kasa şifresi sorulur, şifreli ızgara motifli sol panel" width="100%">
</p>

<table>
  <tr>
    <td width="50%"><img src="docs/assets/ekran/genel-bakis.png" alt="Genel bakış: kasa durumu, güvenlik göstergesi, kasadaki veri ve boş alan"></td>
    <td width="50%"><img src="docs/assets/ekran/goruntuleyici.png" alt="Uygulama içi görüntüleyici: PDF dosyası yalnızca bellekte açık, diske yazılmadı"></td>
  </tr>
  <tr>
    <td align="center"><sub>Genel bakış: kasanın durumu ve yedi güvenlik kontrolü</sub></td>
    <td align="center"><sub>Görüntüleyici: dosya yalnızca bellekte açılır, diske yazılmaz</sub></td>
  </tr>
</table>

<sub>Linux'ta deneme kasasıyla, ilk sürümden önce alınmıştır; görünüm sürümdekinden biraz farklı olabilir.</sub>

---

## Neler yapar?

<p align="center">
  <img src="docs/assets/ozellikler.svg" alt="İlk sürüm: şifresiz açılmaz, internet istemez, Linux ve Windows, açık kopya bırakmaz, yanlış şifre kilidi, kurtarma anahtarı" width="100%">
</p>

### 🔐 Kasa kur
USB'yi seçersin, şifreni iki kez yazarsın. Emanet şifrenin ne kadar güçlü olduğunu söyler; zayıfsa açıkça
uyarır ama seni zorlamaz. USB'ye hangi programın konacağını seçersin: Windows, Linux ya da ikisi. Sonradan
eksik olanı eklemek de mümkün. Kurtarma anahtarını yazdırabilir, panoya kopyalayabilir ya da sistemin kendi
"Kaydet" penceresiyle istediğin yere dosya olarak kaydedebilirsin.

### 📂 Dosya ekle, aç, dışa aktar
Dosyaları pencereye sürükle bırak; Emanet onları parça parça şifreleyip kasaya koyar. Metin, resim, PDF, video
ve ses dosyalarını **uygulamanın içinde** açarsın: çözülen içerik yalnızca bellekte durur, bilgisayarın diskine
ya da geçici klasörüne yazılmaz. Başka türleri (örneğin Word dosyası) açmak için dışa aktarırsın; Emanet o zaman
dosyanın bilgisayara şifresiz kaydedileceğini açıkça söyler.

### 🗂️ Dosya yöneticisi gibi
Resim ve videoların küçük resimlerini görürsün; Ctrl ve Shift ile çoklu seçer, sürükleyerek taşır, klavyeyle
gezersin (Enter aç, F2 yeniden adlandır, Delete çöpe at). Çöp kutusu da kasanın içinde ve şifrelidir; silineni
geri alabilirsin. Linux'ta videolar oynatılırken belleğe alındığı için uygulama içinde en çok 512 MB'lık dosya
oynar; hangi video biçimlerinin açılacağı da sistemdeki çözücülere (codec) bağlıdır.

### 🐧 Linux ve 🪟 Windows
Kasa biçimi iki sistemde birebir aynıdır. USB exFAT biçimindeyse ikisinde de hiçbir şey kurmadan okunur ve
yazılır. Hedeflenen sistemler: **Windows 10 (22H2)**, **Windows 11** ve 64 bit **Linux** dağıtımları
(Arch, Ubuntu, Debian, Fedora…). macOS sonraki etapta.

### ⌨️ Komut satırı
Masaüstü uygulamasının yaptığı her şey `emanet` komutuyla da yapılır. Linux sürümü statik derlenir; masaüstü
uygulaması açılmayan bir bilgisayarda bile kasaya ulaşırsın.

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

## Nasıl indirilir?

Son sürüm: **[Emanet v1.0.0](https://github.com/MustafaKemal0146/emanet/releases/tag/v1.0.0)**. Sürüm
sayfasında şu dosyalar var; her birinin SHA-256 özeti `SHA256SUMS.txt` içinde:

| Dosya | İçinde |
|---|---|
| `Emanet-v1.0.0-x86_64.AppImage` | Linux: masaüstü uygulaması, tek dosya |
| `Emanet-v1.0.0-windows-x86_64.exe` | Windows 10/11: masaüstü uygulaması, tek dosya |
| `Emanet-v1.0.0-birlesik.zip` | İki sistem birden: masaüstü ve komut satırı programları. USB'yi iki sistemde de kullanacaksan bunu indir |
| `Emanet-v1.0.0-linux-x86_64.tar.gz` | Yalnız Linux: `EmanetKasa.AppImage` ve statik `emanet` komut satırı |
| `Emanet-v1.0.0-windows-x86_64.zip` | Yalnız Windows: `EmanetKasa.exe` ve `emanet.exe` komut satırı |
| `SHA256SUMS.txt` | Yukarıdaki dosyaların SHA-256 özetleri |

Programı USB'ye kuracaksan arşivlerden birini indir: kurulum, programları arşivdeki klasörlerden kopyalar.

**Doğrulama:** indirdiğin dosyayı ve `SHA256SUMS.txt`'yi aynı klasöre koy. Linux'ta
`sha256sum -c --ignore-missing SHA256SUMS.txt` indirdiğin dosya için `OK` demeli. Windows'ta PowerShell'de
`Get-FileHash .\Emanet-v1.0.0-birlesik.zip -Algorithm SHA256` çıktısını dosyadaki değerle karşılaştır. Tutmayan dosyayı çalıştırma.

**İlk kurulum:** programı çalıştır ve "Yeni kasa kur" adımlarını izle. Kurulum, hangi sistemlerin programı
elindeyse onları seçenek olarak gösterir; olmayan sistem gri görünür. Emanet seçtiğin USB'ye kasayı ve
programları kopyalar; her dosyayı `SHA256SUMS.txt` özetiyle ve USB'ye yazıldıktan sonra yeniden okuyarak
denetler, tutmazsa kurulumu durdurur. Bundan sonra USB'yi hangi bilgisayara takarsan tak,
`Emanet/windows/EmanetKasa.exe` ya da `Emanet/linux/EmanetKasa.AppImage` yeterli.

- **Windows:** kurulum ve yönetici izni gerekmez. Program bilgisayarda kurulu WebView2'yi kullanır (Windows
  11'de hazır gelir, güncel Windows 10'da da çoğunlukla kuruludur).
- **Linux:** arşivi aç (`tar -xzf Emanet-v1.0.0-linux-x86_64.tar.gz`), sonra `Emanet/linux/EmanetKasa.AppImage`'ı
  çalıştır. FUSE yoksa `./EmanetKasa.AppImage --appimage-extract-and-run` ile de açılır.

> ⚠️ **v1.0.0'ın bilinen sınırları**
> - Şifreleme bağımsız bir güvenlik denetiminden **geçmedi**. Gerçek verilerini koymadan önce **yedek al**.
> - `.exe` dosyaları **imzasız**; ilk açılışta SmartScreen uyarı verebilir ("Ek bilgi → Yine de çalıştır").
>   Önce özetini doğrula.
> - Windows sürümü otomatik testlerden geçti; yeni dosya ekranı ve video oynatma Windows'ta henüz elle denenmedi.
> - Linux'ta uygulama içinde en çok 512 MB'lık video oynar.

---

## Neden Emanet?

Taşınabilir şifreleme için iyi araçlar zaten var. Emanet'in hedefi şu dördünü **aynı anda** sunmak:
kurulumsuz ve yönetici izni istemeden USB'den çalışma, Linux desteği, açık kaynak, abonelik ve bulut olmaması.

| | Emanet | VeraCrypt | Cryptomator | OneSpace |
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
| 1 | Tasarım belgesi: tehdit modeli, dosya biçimi, kriptografi, USB düzeni | ✅ |
| 2 | Kasa çekirdeği + komut satırı + testler (test vektörleri, kurcalama, bulanıklaştırma, USB çekme) | ✅ Testler yeşil; gerçek USB çekme denemesi bekliyor |
| 3 | Arayüz tasarım sistemi ve tıklanabilir maket | ✅ Onaylandı |
| 4 | Tauri masaüstü uygulaması (Linux + Windows) | ✅ v1.0.0'da yayında; Linux'ta gerçek kasayla denendi, Windows denemeleri sürüyor |
| 5 | İlk deneme sürümü | ✅ [v0.1.0](https://github.com/MustafaKemal0146/emanet/releases/tag/v0.1.0) |
| 5.1 | İlk kararlı sürüm: yeni dosya ekranı, video ve ses, çöp kutusu, birleşik paket, Ubuntu 22.04'te derlenen AppImage | ✅ [v1.0.0](https://github.com/MustafaKemal0146/emanet/releases/tag/v1.0.0) |
| 5.2 | WebView2'li Windows paketi, imzalı `.exe` | ⏳ Sıradaki |
| 6 | Sanal sürücü (isteğe bağlı, v2) | ⏳ |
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
masaustu/ (Tauri + React)        emanet-cli
          │                          │
   emanet-uygulama                   │
          └────────────┬─────────────┘
                 emanet-vault ── emanet-platform
                       │
                  emanet-core
```

- **`emanet-core`:** kripto, anahtar hiyerarşisi, ikili biçimler, parçalı şifreleme. Dosya sistemini bilmez.
- **`emanet-vault`:** kasa işlemleri, atomik yazma, onarım taraması, yanlış şifre sayacı.
- **`emanet-platform`:** işletim sistemine özel sertleştirme (anahtar belleğini kilitleme, çekirdek dökümünü
  kapatma). `unsafe` kod yalnızca bu crate'te bulunur.
- **`emanet-cli`:** komut satırı (`kur`, `listele`, `ekle`, `disa-aktar`, `oku`, `sifre`, `kurtar`, `onar`…;
  tam liste `emanet --help`).
- **`emanet-uygulama`:** masaüstü arayüzünün kullandığı hizmet katmanı (kurulum, açma, dosya işlemleri, USB
  hazırlama, ayarlar).
- **`masaustu/`:** Tauri v2 kabuğu ve React arayüzü. Şifreleme JavaScript'te yapılmaz; anahtarlar Rust
  tarafında kilitli bellekte kalır, arayüz yalnızca dosya adlarını ve açtığın dosyanın içeriğini görür.
- **Sanal sürücü** (Linux FUSE, Windows WinFsp): karar verilirse, v2'de.

Kriptografik yapı taşları kendimiz yazılmaz; RustCrypto kütüphaneleri kullanılır. Bizim yazdığımız birleştirme
katmanı satır satır gözden geçirilir.

</details>

<details>
<summary><b>Kaynaktan derleme</b></summary>

Adım adım sürüm derlemesi (Arch, Ubuntu 22.04 konteyneri, deneme komutları): [docs/DERLEME.md](docs/DERLEME.md)

Gerekenler: kararlı Rust (`rustup`), masaüstü uygulaması için ayrıca Node.js 22.

**Komut satırı ve testler:**

```bash
cargo test --workspace
cargo build --release -p emanet-cli                 # target/release/emanet
```

Linux'ta statik komut satırı:

```bash
rustup target add x86_64-unknown-linux-musl
cargo build --release --target x86_64-unknown-linux-musl -p emanet-cli
```

**Masaüstü uygulaması**, Linux'ta önce WebKitGTK:

```bash
# Arch
sudo pacman -S --needed webkit2gtk-4.1 gtk3 librsvg base-devel patchelf
# Ubuntu / Debian
sudo apt install libwebkit2gtk-4.1-dev libgtk-3-dev librsvg2-dev libxdo-dev libssl-dev patchelf
# AppImage'a gömülen ses/video çözücüleri (Ubuntu / Debian)
sudo apt install gstreamer1.0-plugins-base gstreamer1.0-plugins-good gstreamer1.0-libav gstreamer1.0-pulseaudio gstreamer1.0-alsa
```

Sonra (Windows'ta da aynı komutlar; WebView2 Windows 11'de hazır gelir, güncel Windows 10'da da çoğunlukla kuruludur):

```bash
cd masaustu
npm ci
npx tauri dev                          # geliştirme
npx tauri build --no-bundle            # src-tauri/target/release/EmanetKasa
npx tauri build --bundles appimage     # yalnız Linux: AppImage
```

Geliştirirken kasa klasörünü elle vermek için `EMANET_KASA=/yol/Emanet/kasa npx tauri dev`.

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
   ├─ windows/
   │  ├─ EmanetKasa.exe          masaüstü uygulaması
   │  ├─ emanet.exe              komut satırı
   │  ├─ webview2/               Microsoft WebView2 (sabit sürüm, paketle gelir)
   │  └─ SHA256SUMS.txt          programların özetleri (kurulumda doğrulanır)
   ├─ linux/
   │  ├─ EmanetKasa.AppImage     masaüstü uygulaması
   │  ├─ emanet                  komut satırı (musl ile statik derlenmiş)
   │  └─ SHA256SUMS.txt          programların özetleri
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
- Masaüstü: arayüz testleri (Vitest), Linux ve Windows'ta derleme; gerçek USB'de çekme denemesi
  ([docs/USB-TESTI.md](docs/USB-TESTI.md))

</details>

<details>
<summary><b>Katkı</b></summary>

İlk kararlı sürüm yayında (v1.0.0). Tasarım belgesine ve koda yorum ve itirazlar [issue](https://github.com/MustafaKemal0146/emanet/issues)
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

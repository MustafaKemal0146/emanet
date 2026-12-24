# Emanet'i kaynaktan derleme

Bu belge, sürüm dosyalarının elle nasıl derleneceğini anlatır. Normalde bu işi
`.github/workflows/surum.yml` yapar; Actions kullanılamadığında ya da yerel deneme
için aşağıdaki adımlar yeterlidir.

Çıkan dosyalar USB düzenine birebir uyar:

```
Emanet/
├─ linux/    emanet (statik komut satırı)  +  EmanetKasa.AppImage           + SHA256SUMS.txt
└─ windows/  emanet.exe                    +  EmanetKasa.exe  (+ webview2/) + SHA256SUMS.txt
```

Her klasördeki `SHA256SUMS.txt`, o klasörün dosyalarının özetidir. Kurulum sihirbazı programları
USB'ye kopyalarken bu özetle karşılaştırır; tutmazsa kurulum durur.

---

## Linux (Arch)

### 1. Paketler (bir kez)

```bash
sudo pacman -S --needed base-devel git github-cli rustup nodejs npm patchelf \
  webkit2gtk-4.1 gtk3 librsvg xdotool openssl file fuse2
rustup default stable
rustup target add x86_64-unknown-linux-musl
```

`fuse2`, AppImage aracını (linuxdeploy) çalıştırmak için. Betik ayrıca
`APPIMAGE_EXTRACT_AND_RUN=1` verdiği için FUSE olmadan da çalışır.

### 2. Kaynağı indir

```bash
git clone https://github.com/MustafaKemal0146/emanet.git
cd emanet
```

### 3. Derle

```bash
masaustu/arac/linux-paketle.sh
```

Betik sırasıyla şunları yapar:

1. Statik komut satırı: `cargo build --release --locked --target x86_64-unknown-linux-musl -p emanet-cli`
2. Masaüstü: `cd masaustu && npm ci && NO_STRIP=true npx tauri build --bundles appimage`
3. İkisini `cikti/Emanet/linux/` altına `emanet` ve `EmanetKasa.AppImage` adıyla koyar,
   aynı klasöre `SHA256SUMS.txt` yazar.

İlk derleme indirmeler yüzünden 10–20 dakika sürebilir.

### 4. Dene

```bash
cd cikti/Emanet/linux
./emanet --surum
rm -rf /tmp/emanet-deneme
echo 'deneme-sifresi-123' | ./emanet --kasa /tmp/emanet-deneme --sifre-stdin kur
echo 'merhaba emanet' > /tmp/not.txt
echo 'deneme-sifresi-123' | ./emanet --kasa /tmp/emanet-deneme --sifre-stdin ekle /tmp/not.txt
echo 'deneme-sifresi-123' | ./emanet --kasa /tmp/emanet-deneme --sifre-stdin listele
echo 'deneme-sifresi-123' | ./emanet --kasa /tmp/emanet-deneme --sifre-stdin oku /not.txt
echo 'yanlis' | ./emanet --kasa /tmp/emanet-deneme --sifre-stdin listele; echo "çıkış kodu: $?"   # 3 beklenir
EMANET_KASA=/tmp/emanet-deneme ./EmanetKasa.AppImage
```

Uygulama açılınca `deneme-sifresi-123` ile kilidi aç, `not.txt` görünmeli.
Deneme bitince: `rm -rf /tmp/emanet-deneme /tmp/not.txt`

### Arch'ta derlenen AppImage neden "sürüm dosyası" değil?

AppImage, derlendiği sistemin glibc sürümünü ister. Arch en yenisini kullandığı için
Arch'ta derlenen AppImage Ubuntu 22.04, Debian 12 gibi dağıtımlarda
`GLIBC_2.xx not found` hatası verir. Deneme için sorun yok. Herkese dağıtılacak
dosya Ubuntu 22.04 içinde derlenmeli:

```bash
sudo pacman -S --needed podman
masaustu/arac/linux-paketle.sh --konteyner
```

Aynı çıktıyı `cikti/` altına üretir ve Arch dahil bütün yeni dağıtımlarda açılır.
Komut satırı programı (`emanet`) statik olduğu için iki yolda da her yerde çalışır.

### AppImage'da ses ve video

WebKitGTK sesi ve videoyu GStreamer eklentileriyle çözer. AppImage başlatıcısı eklenti yolunu paketin
içine çevirdiği için **sistemde kurulu eklentiler kullanılmaz**; gömülmezlerse hiçbir medya oynamaz ve
sayfa ilk oynatmada takılır. Bu yüzden `tauri.conf.json` içinde `bundleMediaFramework` açıktır.

- AppImage, derleyen sistemde kurulu eklentileri taşır. `--konteyner` ve Actions plugins-base, plugins-good
  ve libav'ı kurar; H.264/AAC (MP4), VP9 (WebM) ve WAV denendi. Boyut yaklaşık 130 MB'tır.
- Konteynersiz derlemede `patchelf` gerekir, yoksa `failed to run linuxdeploy` hatası çıkar. Bu yolda
  hangi biçimlerin oynayacağı sizdeki `gst-*` paketlerine bağlıdır.
- AV1 ve HEVC denenmedi. Oynamayan dosya dışa aktarılıp açılabilir.
- GStreamer eklenti listesini `~/.cache/gstreamer-1.0/` altına yazar. Kasadan bir şey içermez, ama
  programın o bilgisayarda çalıştığını gösteren bir iz olabilir.
- Windows'ta ortamı WebView2 çözer; orada medya oynatma henüz denenmedi.

### Hata olursa

Komutu çıktısı kaydedilecek şekilde tekrar çalıştır ve son 30 satıra bak:

```bash
masaustu/arac/linux-paketle.sh 2>&1 | tee derleme.log
tail -n 30 derleme.log
```

Bilinen durumlar:

| Belirti | Çözüm |
|---|---|
| `failed to run linuxdeploy` / `strip` hatası | Betik zaten `NO_STRIP=true` verir; `fuse2` kurulu mu bak |
| `webkit2gtk-4.1 not found` | `sudo pacman -S webkit2gtk-4.1` |
| AppImage'da `failed to run linuxdeploy` (`--verbose` ile: `patchelf not found`) | `sudo pacman -S patchelf` |
| AppImage açılıyor ama pencere boş/siyah | `WEBKIT_DISABLE_DMABUF_RENDERER=1 ./EmanetKasa.AppImage` ile dene, sonucu bildir |
| `GLIBC_2.xx not found` (başka dağıtımda) | `--konteyner` ile derle |

---

## Windows (10 22H2 / 11)

Komutlar **PowerShell** içindir (Başlat → "PowerShell" yazın; Windows Terminal da olur).

### 1. Araçlar (bir kez)

```powershell
winget install --id Git.Git -e
winget install --id GitHub.cli -e
winget install --id OpenJS.NodeJS.LTS -e
winget install --id Rustlang.Rustup -e
winget install --id Microsoft.VisualStudio.2022.BuildTools -e --override "--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
```

Son komut Visual Studio C++ derleme araçlarını ve Windows SDK'yı kurar (birkaç GB,
10-20 dakika). Bitince **PowerShell'i kapatıp yeniden açın**, sonra:

```powershell
rustup default stable-msvc
cargo --version; node --version; gh --version
```

WebView2: Windows 11'de hazır gelir, güncel Windows 10 22H2'de de Edge ile birlikte gelir.
Uygulama açılmazsa: `winget install --id Microsoft.EdgeWebView2Runtime -e`

### 2. Kaynağı indir

```powershell
cd $HOME
git clone https://github.com/MustafaKemal0146/emanet.git
cd emanet
```

### 3. Derle

```powershell
powershell -ExecutionPolicy Bypass -File masaustu\arac\windows-paketle.ps1 2>&1 | Tee-Object -FilePath derleme.log
```

Betik sırasıyla şunları yapar:

1. Komut satırı: `cargo build --release --locked -p emanet-cli`
2. Arayüz: `cd masaustu; npm ci; npm run build`
3. Masaüstü: `cd src-tauri; cargo build --release --locked --features tauri/custom-protocol`
   (`tauri build --no-bundle` de aynısını yapar; Windows'ta o yoldan bağlayıcı hatası alındığı için doğrudan cargo kullanılıyor)
4. İkisini `cikti\Emanet\windows\` altına koyar, aynı klasöre `SHA256SUMS.txt` yazar (webview2 dahil).

`-ExecutionPolicy Bypass` yalnızca bu komut için geçerlidir, sistem ayarını değiştirmez.

### 4. Dene

```powershell
cd cikti\Emanet\windows
.\emanet.exe --surum
$k = "$env:TEMP\emanet-deneme"
Remove-Item -Recurse -Force $k -ErrorAction SilentlyContinue
'deneme-sifresi-123' | .\emanet.exe --kasa $k --sifre-stdin kur
'merhaba emanet' | Set-Content "$env:TEMP\not.txt"
'deneme-sifresi-123' | .\emanet.exe --kasa $k --sifre-stdin ekle "$env:TEMP\not.txt"
'deneme-sifresi-123' | .\emanet.exe --kasa $k --sifre-stdin listele
'deneme-sifresi-123' | .\emanet.exe --kasa $k --sifre-stdin oku /not.txt
'yanlis' | .\emanet.exe --kasa $k --sifre-stdin listele; "çıkış kodu: $LASTEXITCODE"   # 3 beklenir
$env:EMANET_KASA = $k; .\EmanetKasa.exe
```

Uygulamada `deneme-sifresi-123` ile kilidi açın, `not.txt` görünmeli. Not: Windows
PowerShell 5.1 boruyla gönderilen Türkçe karakterleri bozabilir; deneme şifresini bu yüzden
ASCII seçtik. Gerçek kasada şifre uygulamadan ya da `emanet` sorduğunda klavyeden girilir.

Özetleri görmek için: `Get-FileHash .\emanet.exe, .\EmanetKasa.exe -Algorithm SHA256`

Temizlik: `Remove-Item Env:EMANET_KASA; Remove-Item -Recurse -Force $k, "$env:TEMP\not.txt"`

### WebView2 klasörü ne oluyor?

Yerel derlemede `webview2\` klasörü eklenmez (GitHub'daki `WEBVIEW2_SABIT_URL` /
`WEBVIEW2_SABIT_SHA256` değişkenleri yalnızca Actions'ta kullanılır). Bu durumda
`EmanetKasa.exe` bilgisayarda kurulu WebView2'yi kullanır; Windows 10/11'de çalışır.
Sabit sürümlü WebView2 eklemek isterseniz Microsoft'un "Fixed Version" .cab dosyasını
indirip betiğe verin:

```powershell
powershell -ExecutionPolicy Bypass -File masaustu\arac\windows-paketle.ps1 -WebView2Cab C:\yol\webview2.cab -WebView2Sha256 <özet>
```

### Hata olursa

`Get-Content derleme.log -Tail 30` çıktısına bakın.

| Belirti | Çözüm |
|---|---|
| `cargo` / `npm.cmd` bulunamadı | Kurulumdan sonra PowerShell'i kapatıp açın |
| `link.exe not found` / `LNK1181` / Windows SDK hatası | Build Tools komutunu tekrar çalıştırın; "C++ derleme araçları" iş yükü kurulu olmalı |
| `LNK1181: cannot open input file 'dbghelp.lib'` | Betiğin güncel halini kullanın (`git pull`); uygulama artık doğrudan cargo ile derleniyor |
| `running scripts is disabled` | Komutu yukarıdaki gibi `-ExecutionPolicy Bypass` ile çalıştırın |
| Uygulama açılıyor, pencere boş ya da hiç açılmıyor | `winget install --id Microsoft.EdgeWebView2Runtime -e` |

---

## Sürüm yayımlama

Yayında üç paket olur:

| Arşiv | İçinde |
|---|---|
| `Emanet-<sürüm>-birlesik.zip` | `Emanet/linux/` + `Emanet/windows/` |
| `Emanet-<sürüm>-windows-x86_64.zip` | yalnız `Emanet/windows/` |
| `Emanet-<sürüm>-linux-x86_64.tar.gz` | yalnız `Emanet/linux/` |
| `SHA256SUMS.txt` | üç arşivin özeti |

Kurulum sihirbazı paketin içinde hangi klasör varsa o sistemi seçenek olarak gösterir; tek sistemlik
pakette diğer sistem gri görünür ve "birleşik paketi indir" der.

### Üç paketi üretmek

Birleşik paket iki klasörün aynı yerde olmasını ister. Windows'ta üretilen `cikti\Emanet\windows`
klasörünü (USB ya da başka bir yolla) Arch'taki depoda `cikti/Emanet/windows` olarak koyun; Linux
klasörü zaten `cikti/Emanet/linux` altında. Sonra Arch'ta:

```bash
cd ~/emanet
bash masaustu/arac/paketleri-hazirla.sh v1.0.1
```

Betik önce her klasörü kendi `SHA256SUMS.txt` dosyasıyla doğrular (kopyalarken bozulduysa durur), sonra
`cikti/yayin/` altına üç arşivi ve `SHA256SUMS.txt`'yi yazar. Yalnız bir klasör varsa yalnız onun paketi çıkar.
Actions'taki taslak sürüm de aynı betiği kullanır.

### Yayımlamak

Sürümler `main` dalından, `vX.Y.Z` etiketiyle GitHub Releases'a konur (ilk kararlı sürüm:
[v1.0.0](https://github.com/MustafaKemal0146/emanet/releases/tag/v1.0.0)).
Yayımlama yalnızca proje sahibinin onayıyla yapılır:

```bash
cd cikti/yayin
gh release create v1.0.1 --target main --title "Emanet v1.0.1" --notes-file surum-notu.md \
  Emanet-v1.0.1-birlesik.zip Emanet-v1.0.1-windows-x86_64.zip \
  Emanet-v1.0.1-linux-x86_64.tar.gz SHA256SUMS.txt
```

Sürüm notunda dosyaların SHA-256 özetleri ve bilinen sınırlar yer alır.

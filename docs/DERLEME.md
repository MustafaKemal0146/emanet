# Emanet'i kaynaktan derleme

Bu belge, sürüm dosyalarının elle nasıl derleneceğini anlatır. Normalde bu işi
`.github/workflows/surum.yml` yapar; Actions kullanılamadığında ya da yerel deneme
için aşağıdaki adımlar yeterlidir.

Çıkan dosyalar USB düzenine birebir uyar:

```
Emanet/
├─ linux/    emanet (statik komut satırı)  +  EmanetKasa.AppImage
└─ windows/  emanet.exe                    +  EmanetKasa.exe  (+ isteğe bağlı webview2/)
```

---

## Linux (Arch)

### 1. Paketler (bir kez)

```bash
sudo pacman -S --needed base-devel git github-cli rustup nodejs npm \
  webkit2gtk-4.1 gtk3 librsvg xdotool openssl file fuse2
rustup default stable
rustup target add x86_64-unknown-linux-musl
```

`fuse2`, AppImage aracını (linuxdeploy) çalıştırmak için. Betik ayrıca
`APPIMAGE_EXTRACT_AND_RUN=1` verdiği için FUSE olmadan da çalışır.

### 2. Kaynağı indir

Depo özel olduğu için önce GitHub'a giriş gerekir:

```bash
gh auth login            # GitHub.com → HTTPS → tarayıcıyla giriş
gh repo clone MustafaKemal0146/emanet -- -b demo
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
   `cikti/SHA256SUMS-linux.txt` yazar.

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
| AppImage açılıyor ama pencere boş/siyah | `WEBKIT_DISABLE_DMABUF_RENDERER=1 ./EmanetKasa.AppImage` ile dene, sonucu bildir |
| `GLIBC_2.xx not found` (başka dağıtımda) | `--konteyner` ile derle |

---

## Windows (10 22H2 / 11)

Windows adımları ayrıca eklenecek. Kısaca: Visual Studio Build Tools (C++),
rustup, Node.js LTS; ardından `cargo build --release -p emanet-cli` ve
`cd masaustu && npm ci && npx tauri build --no-bundle`.

---

## Sürüm yayımlama

Derlenen dosyalar GitHub Releases'a **ön sürüm** olarak, `demo` dalından konur.
Yayımlama yalnızca proje sahibinin onayıyla yapılır:

```bash
gh release create v0.1.0-demo.1 --target demo --prerelease \
  --title "Emanet 0.1.0 (demo)" --notes "Deneme sürümü." \
  emanet-linux-x86_64.tar.gz emanet-windows-x86_64.zip SHA256SUMS.txt
```

Tam sürüm `main` dalına birleştirildikten sonra `v0.1.0` etiketiyle çıkar.

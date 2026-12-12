# USB çekme testi (el kitabı)

Bu deneme, Emanet'in en önemli sözünü gerçek donanımda sınar: **USB yazma sırasında çekilse bile kasa
açılır ve kasada görünen her dosya tam ve doğrudur.** Son işlem kaybolabilir, bu beklenen bir durumdur.
Yarım yazılmış ya da bozuk bir dosya görünmesi ise hatadır.

Otomatik testler süreci öldürerek aynı şeyi her gün dener (`cargo test`). Ancak süreci öldürmek,
işletim sisteminin henüz USB'ye aktarmadığı önbelleği ve USB denetleyicisinin kendi davranışını sınamaz.
Bunlar ancak gerçek bir USB ile görülür.

## Ne gerekiyor

- Üzerindeki her şeyin silinmesini dert etmeyeceğin bir USB bellek. Deneme verileri silmez, ama denenen
  şey zaten "çekince ne olur" sorusu.
- exFAT ile biçimlendirilmiş olsun. Emanet'in hedefi exFAT'tir (TASARIM.md §3). İstersen aynı denemeyi
  FAT32 ve NTFS ile de yap.
- `emanet` programı: CI'daki `emanet-linux-x86_64` ya da `emanet-windows-x86_64` çıktısı, veya
  `cargo build --release -p emanet-cli`.
- 20–30 dakika.

## Hazırlık

Aşağıda USB'nin bağlandığı yer Linux'ta `/media/$USER/USB`, Windows'ta `E:` diye yazıldı. Kendi
yolunla değiştir.

**Linux:**

```sh
./emanet kur --usb /media/$USER/USB
```

**Windows (PowerShell):**

```powershell
.\emanet.exe kur --usb E:\
```

İki işletim sisteminde de deneyeceksen iki programı birden koy: Linux'tan
`--windows-programi emanet.exe`, Windows'tan `--linux-programi emanet` ekle (diğer sistemin programının
yolu).

Bu komut USB'de `Emanet/` klasörünü, programı ve boş kasayı oluşturur, bir şifre sorar. Deneme için
akılda kalan basit bir şifre yeterli. Bundan sonraki komutlar USB'deki programla çalıştırılır; program
kendi yanındaki kasayı bulur.

## Bir tur

Her tur dört adımdır. En az **10 tur** yap; bazılarını Linux'ta, bazılarını Windows'ta yaparsan çapraz
platform da sınanmış olur.

1. **Yazmayı başlat.**

   Linux:

   ```sh
   /media/$USER/USB/Emanet/linux/emanet usb-testi yaz
   ```

   Windows:

   ```powershell
   E:\Emanet\windows\emanet.exe usb-testi yaz
   ```

   Şifreyi gir. Ekrana `[12] ekle /usb-testi/a/3f9c….bin (184311 bayt)` gibi satırlar akmaya başlar:
   program durmadan dosya ekler, taşır ve siler.

2. **Birkaç saniye bekle, sonra USB'yi takılı olduğu yerden çek.** "Güvenle kaldır" deme, doğrudan çek.
   Her turda farklı bir an seç: bazen hemen, bazen 10–20 saniye sonra, bazen büyük bir dosyanın
   (`bayt` sayısı milyonlarda olan satırlar) yazıldığı sırada. Program bir hata verip durur; bu normal.

3. **USB'yi geri tak.** Windows "Tara ve düzelt" önerirse bir turda **hayır**, bir başka turda **evet**
   de, ikisini de dene. Linux'ta birim "kirli" diye salt okunur bağlanırsa çıkar, `sudo fsck.exfat -y
   /dev/sdX1` çalıştır ve yeniden bağla. Bunu ve ne yaptığını not et.

4. **Denetle.**

   ```sh
   /media/$USER/USB/Emanet/linux/emanet usb-testi denetle
   ```

   (Windows'ta `E:\Emanet\windows\emanet.exe usb-testi denetle`.)

   Program bütün kasayı baştan sona doğrular, sonra test dosyalarının her birini adından türetilen
   beklenen içerikle karşılaştırır. Son satır **`SONUÇ: GEÇTİ`** ya da **`SONUÇ: KALDI`** olur.

## Sonuçları okumak

| Çıktı | Anlamı | Ne yapmalı |
|---|---|---|
| `SONUÇ: GEÇTİ` | Kasa ve görünen bütün dosyalar sağlam | Sonraki tura geç |
| `Not: yarım kalmış bir yazma tamamlandı ya da geri alındı` | Çekme bir yazmanın ortasına denk geldi, açılış onu toparladı | Normal |
| `Yarım kalan ekleme: N` | Çekildiği anda yazılan dosya kasaya bağlanmadan kaldı | Normal. İstersen `emanet onar --ekle` ile geri eklenir, sonra yeniden `denetle` |
| `İki yerde kayıtlı` | Eski bir sürümün yarım bıraktığı taşıma | Bu sürümde görülmemeli; görürsen not et |
| `BOZUK: …` ya da `YANLIŞ İÇERİK: …` | **Hata.** Görünen bir dosya bozuk | Aşağıdaki "Hata bulursan" bölümüne bak |
| `şifre yanlış` ya da kasa hiç açılmıyor | **Ciddi hata** | Aşağıya bak |

## Hata bulursan

USB'ye **hiçbir şey yazma** ve şunları kaydet:

1. `denetle` çıktısının tamamı.
2. Hangi işletim sistemi, hangi dosya sistemi, "Tara ve düzelt"e ne dendiği.
3. Çekmeden hemen önce ekranda görünen son birkaç `[n] …` satırı (fotoğraf yeterli).
4. USB'deki `Emanet/kasa` klasörünün bir kopyası (şifreli olduğu için paylaşması güvenlidir; şifreyi
   paylaşma, gerekirse ayrıca sorulur).

## Bitirince

```sh
emanet usb-testi denetle --temizle
```

Son bir denetim yapar ve geçerse `/usb-testi` klasörünü kasadan siler. Deneme için kurduğun kasayı
tamamen kaldırmak istersen USB'deki `Emanet/` klasörünü silebilirsin.

## Neyi sınamıyor

- USB denetleyicisinin, gücün kesildiği anda daha önce "yazıldı" dediği veriyi kaybetmesi. Ucuz bazı
  bellekler bunu yapar ve hiçbir yazılım bunu tam engelleyemez. Bu deneme böyle bir belleği ortaya
  çıkarır: `BOZUK` satırları ancak bu durumda beklenir.
- Kasa başlığının (`kasa.emanet`) çekme anında yazılması. Bu yalnızca şifre değiştirme, kurtarma anahtarı
  ve `koruma-artir` sırasında olur. İstersen bir turda `emanet sifre` çalışırken çek; başlığın yedeği
  (`kasa.emanet.yedek`) sayesinde eski ya da yeni şifreyle açılmalı.

## Komutun ayrıntıları

- `usb-testi yaz [--sure SANİYE] [--tohum ONALTILIK]`: `--sure` verilmezse çekilene ya da durdurulana
  kadar yazar. `--tohum` aynı işlem dizisini yeniden üretmek içindir.
- Dosyaların adı içeriklerinin tohumudur (`<16 onaltılık hane>.bin`). İçerik ve boyut bu tohumdan
  SplitMix64 ile türetilir; boyutlar çoğunlukla 8 KiB'tan küçük, bir kısmı 300 KiB'a, ara sıra 4 MB'a
  kadardır. Böylece `denetle` hiçbir liste tutmadan her dosyanın doğru olup olmadığını bilir.
- İşlem dağılımı: yaklaşık %60 yeni dosya, %20 klasörler arası taşıma, %20 silme.
- `denetle` başarısız olursa çıkış kodu 1'dir, betiklerde kullanılabilir.

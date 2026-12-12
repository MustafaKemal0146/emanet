// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only

//! Emanet masaüstü uygulamasının hizmet katmanı.
//!
//! Tauri komutları bu katmanın ince bir sarmalayıcısıdır; bütün davranış burada ve burada
//! test edilir. İlkeler (TASARIM.md §10, §14):
//!
//! - Arayüz (JavaScript) hiçbir şifreleme yapmaz; anahtarlar yalnızca Rust tarafında,
//!   kilitli bellekte durur ([`emanet_vault::Kasa`]).
//! - Çözülmüş içerik ana makinenin geçici klasörüne yazılmaz. Önizleme baytları belleğe
//!   döner; dışa aktarma yalnızca kullanıcının seçtiği klasöre yapılır.
//! - Etkinlik günlüğü ve tercihler kasanın içinde, şifreli dosyalar olarak saklanır
//!   (ayrılmış `/.emanet` klasörü); ana makinede ayar dosyası tutulmaz.

#![forbid(unsafe_code)]

pub mod hata;
pub mod surucu;
pub mod usb;

use emanet_core::sifre_gucu;
use emanet_vault::kilit::Kilit;
use emanet_vault::{
    bekleme_suresi, kasa_var_mi, Ayarlar, Kasa, KayitTuru, KdfParametreleri, KurtarmaAnahtari,
    Kurulum, Sifre,
};
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use zeroize::Zeroizing;

pub use hata::{Sonuc, UygulamaHatasi};

/// Kasanın içinde uygulamaya ayrılmış klasör. Arayüzde gösterilmez.
pub const AYRILMIS: &str = "/.emanet";
const GUNLUK: &str = "/.emanet/etkinlik.json";
const TERCIHLER: &str = "/.emanet/tercihler.json";
/// Günlükte tutulan en çok kayıt.
pub const GUNLUK_SINIRI: usize = 500;
/// Uygulama içinde önizlenebilecek en büyük dosya.
pub const ONIZLEME_SINIRI: u64 = 64 * 1024 * 1024;

/// Koruma seviyesi (Argon2id parametreleri).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Seviye {
    /// 128 MiB, 3 tur (kabul edilen en düşük).
    Standart,
    /// 256 MiB, 3 tur (önerilen).
    Yuksek,
    /// 1 GiB, 3 tur.
    Cokyuksek,
}

impl Seviye {
    /// Argon2id parametreleri.
    pub fn kdf(self) -> KdfParametreleri {
        let bellek_kib = match self {
            Seviye::Standart => 128 * 1024,
            Seviye::Yuksek => 256 * 1024,
            Seviye::Cokyuksek => 1024 * 1024,
        };
        KdfParametreleri {
            bellek_kib,
            tekrar: 3,
            paralellik: 1,
        }
    }

    /// Parametrelerden en yakın seviye (kasa başka bir yöntemle kurulduysa).
    pub fn parametreden(p: KdfParametreleri) -> Self {
        if p.bellek_kib >= 1024 * 1024 {
            Seviye::Cokyuksek
        } else if p.bellek_kib >= 256 * 1024 {
            Seviye::Yuksek
        } else {
            Seviye::Standart
        }
    }
}

/// Bir seviyenin bu bilgisayardaki tahmini açılış süresi.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct SeviyeTahmini {
    /// Seviye.
    pub seviye: Seviye,
    /// Bellek (MiB).
    pub bellek_mib: u32,
    /// Tur.
    pub tur: u32,
    /// Tahmini süre (saniye).
    pub saniye: f64,
}

/// En düşük parametrelerle bir türetme yapıp üç seviyenin süresini tahmin eder. Süre bellek
/// × tur ile yaklaşık doğrusal büyür.
pub fn seviyeleri_olc() -> Sonuc<Vec<SeviyeTahmini>> {
    let sifre = Sifre::yeni("emanet ölçüm");
    let en_az = KdfParametreleri::EN_AZ;
    let bas = Instant::now();
    emanet_core::anahtar::kek_turet(
        &sifre,
        &[0x5a; 16],
        &en_az,
        &emanet_core::KdfSinirlari::default(),
    )
    .map_err(emanet_vault::KasaHatasi::from)?;
    Ok(seviye_tahminleri(bas.elapsed()))
}

/// Ölçülen en düşük süreden seviye tahminleri.
pub fn seviye_tahminleri(en_az_sure: Duration) -> Vec<SeviyeTahmini> {
    let en_az = KdfParametreleri::EN_AZ;
    let birim = f64::from(en_az.bellek_kib) * f64::from(en_az.tekrar);
    [Seviye::Standart, Seviye::Yuksek, Seviye::Cokyuksek]
        .into_iter()
        .map(|s| {
            let p = s.kdf();
            let oran = f64::from(p.bellek_kib) * f64::from(p.tekrar) / birim;
            SeviyeTahmini {
                seviye: s,
                bellek_mib: p.bellek_kib / 1024,
                tur: p.tekrar,
                saniye: en_az_sure.as_secs_f64() * oran,
            }
        })
        .collect()
}

/// Şifre gücü tahmini (arayüzdeki ölçer).
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct SifreGucu {
    /// 0–4: boş, çok zayıf, zayıf, orta, güçlü.
    pub puan: u8,
    /// Yaklaşık entropi (bit).
    pub bit: f64,
    /// "yaklaşık 3 gün" gibi kırılma süresi.
    pub sure: String,
}

/// Şifre gücünü tahmin eder.
pub fn sifre_gucu(sifre: &str) -> SifreGucu {
    if sifre.is_empty() {
        return SifreGucu {
            puan: 0,
            bit: 0.0,
            sure: String::new(),
        };
    }
    let t = sifre_gucu::tahmin(sifre);
    let puan = match t.seviye {
        sifre_gucu::Seviye::CokZayif => 1,
        sifre_gucu::Seviye::Zayif => 2,
        sifre_gucu::Seviye::Orta => 3,
        sifre_gucu::Seviye::Guclu => 4,
    };
    SifreGucu {
        puan,
        bit: t.bit,
        sure: sifre_gucu::sure_metni(t.saniye),
    }
}

/// Kasa dışındaki durum: kilit ekranının ve kurulumun ihtiyacı.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Durum {
    /// Seçili kasa klasörü.
    pub kasa_yolu: Option<String>,
    /// O klasörde kasa var mı?
    pub kasa_var: bool,
    /// Kasa açık mı?
    pub acik: bool,
    /// Art arda yanlış deneme sayısı.
    pub yanlis: u32,
    /// Bekleme sürüyorsa kalan saniye.
    pub bekleme_sn: Option<u64>,
    /// Bekleme eşiği (5).
    pub esik: u32,
    /// Uygulama sürümü.
    pub surum: String,
}

/// Kurulum isteği.
#[derive(Debug, Clone, Deserialize)]
pub struct KurIstegi {
    /// USB kökü. Verilirse `Emanet/` düzeni hazırlanır ve kasa `Emanet/kasa` olur.
    pub usb: Option<PathBuf>,
    /// Doğrudan kasa klasörü (USB düzeni olmadan).
    pub klasor: Option<PathBuf>,
    /// USB'ye kopyalanacak programlar.
    #[serde(default)]
    pub sistemler: Vec<usb::Sistem>,
    /// Şifre.
    pub sifre: String,
    /// Kurtarma anahtarı üretilsin mi?
    pub kurtarma: bool,
    /// Boyut gizleme.
    pub boyut_gizleme: bool,
    /// Koruma seviyesi.
    pub seviye: Seviye,
}

/// Kurulum sonucu.
#[derive(Debug, Clone, Serialize)]
pub struct KurSonucu {
    /// Kasa klasörü.
    pub kasa_yolu: String,
    /// Kurtarma anahtarı (14 grup); istenmediyse boş.
    pub kurtarma: Vec<String>,
}

/// Açılış özeti.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct AcilisOzeti {
    /// Yarım kalan yazmadan düzeltilen dizinler.
    pub duzeltilen: usize,
    /// Sahipsiz nesneler (onarımda geri eklenebilir).
    pub sahipsiz: usize,
    /// Okunamayan dizinler.
    pub bozuk: Vec<String>,
    /// Yarım kalmış anahtar yenileme.
    pub yenileme_yarim: bool,
    /// Açılıştan önce yapılan yanlış deneme sayısı.
    pub onceki_yanlis: u32,
}

/// Kasa içindeki bir kayıt (düz liste; arayüz ağacı kendisi kurar).
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Oge {
    /// Tam yol (`/belgeler/a.pdf`).
    pub yol: String,
    /// Ad.
    pub ad: String,
    /// Klasör mü?
    pub klasor: bool,
    /// Boyut (bayt).
    pub boyut: u64,
    /// Değiştirilme (Unix saniyesi).
    pub degistirilme: i64,
}

/// Kasanın özeti (genel bakış ve güvenlik ekranları).
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct KasaBilgisi {
    /// Kasa klasörü.
    pub kasa_yolu: String,
    /// Kasa kimliği.
    pub kimlik: String,
    /// Argon2id bellek (MiB).
    pub kdf_bellek_mib: u32,
    /// Argon2id tur.
    pub kdf_tur: u32,
    /// En yakın seviye.
    pub seviye: Seviye,
    /// Kurtarma anahtarı var mı?
    pub kurtarma: bool,
    /// Boyut gizleme açık mı?
    pub boyut_gizleme: bool,
    /// Kasanın diskte kapladığı alan (bayt).
    pub disk: u64,
    /// Kasanın bulunduğu sürücünün toplam ve boş alanı (bilinmiyorsa 0).
    pub surucu_toplam: u64,
    /// Boş alan.
    pub surucu_bos: u64,
}

/// Etkinlik günlüğü kaydı. Kasanın içinde, şifreli saklanır.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Etkinlik {
    /// Zaman (Unix saniyesi).
    pub zaman: i64,
    /// Tür: `acilis`, `kilit`, `ekle`, `aktar`, `sil`, `tasi`, `klasor`, `guvenlik`,
    /// `tarama`, `uyari`.
    pub tur: String,
    /// İleti.
    pub ileti: String,
    /// Olayın olduğu sistem ("Windows", "Linux", "macOS").
    #[serde(default)]
    pub sistem: String,
}

/// Kasanın içinde saklanan tercihler.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct Tercihler {
    /// Hareketsizlikte otomatik kilit (dakika; 0 = kapalı).
    pub otomatik_kilit_dk: u32,
    /// Bilgisayar uykudan dönünce kilitle.
    pub uykuda_kilitle: bool,
    /// Dosya uzantılarını göster.
    pub uzanti_goster: bool,
    /// Şifresiz dışa aktarmadan önce uyar.
    pub aktarma_uyarisi: bool,
    /// Tema: `acik`, `koyu`, `sistem`.
    pub tema: String,
    /// Şifrenin değiştirildiği zaman.
    pub sifre_tarihi: Option<i64>,
    /// Kurtarma anahtarının oluşturulduğu zaman.
    pub kurtarma_tarihi: Option<i64>,
    /// Son bütünlük taraması.
    pub son_tarama: Option<i64>,
    /// Son tam doğrulama.
    pub son_tam_tarama: Option<i64>,
}

impl Default for Tercihler {
    fn default() -> Self {
        Self {
            otomatik_kilit_dk: 10,
            uykuda_kilitle: true,
            uzanti_goster: true,
            aktarma_uyarisi: true,
            tema: "acik".into(),
            sifre_tarihi: None,
            kurtarma_tarihi: None,
            son_tarama: None,
            son_tam_tarama: None,
        }
    }
}

/// Ekleme ilerlemesi.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Ilerleme {
    /// Şu an işlenen dosyanın kasa içindeki yolu.
    pub dosya: String,
    /// İşlenen dosya sırası (1'den).
    pub sira: usize,
    /// Toplam dosya sayısı.
    pub adet: usize,
    /// Toplam işlenen bayt.
    pub yapilan: u64,
    /// Toplam bayt.
    pub toplam: u64,
}

/// Ekleme sonucu.
#[derive(Debug, Clone, Serialize, PartialEq, Eq, Default)]
pub struct EklemeSonucu {
    /// Eklenen dosyalar.
    pub eklenen: Vec<String>,
    /// Zaten var olduğu için atlananlar (üstüne yazma kapalıyken).
    pub atlanan: Vec<String>,
    /// Hata verenler (yol, neden).
    pub hatali: Vec<(String, String)>,
}

/// Bütünlük taraması sonucu.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct TaramaSonucu {
    /// Tam doğrulama mı (her nesnenin içeriği okundu mu)?
    pub tam: bool,
    /// Doğrulanan nesne sayısı.
    pub dogrulanan: usize,
    /// Bozuk kayıtlar (yol, neden).
    pub bozuk: Vec<(String, String)>,
    /// İki yerde kayıtlı nesneler.
    pub cift: Vec<String>,
    /// Geri eklenen sahipsiz dosyalar.
    pub geri_eklenen: Vec<String>,
}

/// Uygulama durumu. Tauri tarafında bir `Mutex` içinde tutulur.
pub struct Uygulama {
    kasa_yolu: Option<PathBuf>,
    kasa: Option<Kasa>,
    ayarlar: Ayarlar,
    gunluk: Vec<Etkinlik>,
    tercihler: Tercihler,
    /// Kurulumda ya da yeni kurtarma anahtarında üretilen, kullanıcı kaydedene ya da
    /// pencereyi kapatana kadar bellekte tutulan anahtar metni.
    bekleyen_kurtarma: Option<Zeroizing<String>>,
}

fn simdi() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

/// Kasa içi yolu normalleştirir: `/` ile başlar, sonda `/` yok, boş parça yok.
pub fn yol_normallestir(yol: &str) -> String {
    let parcalar: Vec<&str> = yol.split('/').filter(|p| !p.is_empty()).collect();
    format!("/{}", parcalar.join("/"))
}

fn birlestir(klasor: &str, ad: &str) -> String {
    let k = yol_normallestir(klasor);
    if k == "/" {
        format!("/{ad}")
    } else {
        format!("{k}/{ad}")
    }
}

fn ayrilmis_mi(yol: &str) -> bool {
    let y = yol_normallestir(yol);
    y == AYRILMIS || y.starts_with(&format!("{AYRILMIS}/"))
}

fn ayrilmis_engelle(yol: &str) -> Sonuc<()> {
    if ayrilmis_mi(yol) {
        return Err(UygulamaHatasi::yeni(
            "gecersiz_ad",
            "\".emanet\" adı uygulamaya ayrılmıştır",
        ));
    }
    Ok(())
}

/// Tek bir ad (yol değil) mı? Kasa adı kuralları da burada uygulanır.
fn tek_ad(ad: &str) -> Sonuc<String> {
    let ad = ad.trim();
    if ad.contains('/') || ad.contains('\\') {
        return Err(UygulamaHatasi::yeni(
            "gecersiz_ad",
            "ad \"/\" ya da \"\\\" içeremez",
        ));
    }
    Ok(emanet_vault::ad::denetle(ad)?)
}

fn ad_bolumu(yol: &str) -> String {
    yol_normallestir(yol)
        .rsplit('/')
        .next()
        .unwrap_or_default()
        .to_string()
}

fn ust_klasor(yol: &str) -> String {
    let y = yol_normallestir(yol);
    match y.rfind('/') {
        Some(0) | None => "/".into(),
        Some(i) => y[..i].to_string(),
    }
}

/// Ekleme sırasında okunan baytları sayan okuyucu.
struct SayanOkuyucu<'a, R: Read> {
    ic: R,
    sayac: &'a mut dyn FnMut(u64),
}

impl<R: Read> Read for SayanOkuyucu<'_, R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let n = self.ic.read(buf)?;
        (self.sayac)(n as u64);
        Ok(n)
    }
}

fn klasor_boyutu(yol: &Path) -> u64 {
    let Ok(rd) = std::fs::read_dir(yol) else {
        return 0;
    };
    rd.flatten()
        .map(|g| match g.file_type() {
            Ok(t) if t.is_dir() => klasor_boyutu(&g.path()),
            Ok(_) => g.metadata().map(|m| m.len()).unwrap_or(0),
            Err(_) => 0,
        })
        .sum()
}

impl Default for Uygulama {
    fn default() -> Self {
        Self::yeni(Ayarlar::default())
    }
}

impl Uygulama {
    /// Yeni durum (testlerde saat değiştirilebilsin diye ayarlarla).
    pub fn yeni(ayarlar: Ayarlar) -> Self {
        Self {
            kasa_yolu: None,
            kasa: None,
            ayarlar,
            gunluk: Vec::new(),
            tercihler: Tercihler::default(),
            bekleyen_kurtarma: None,
        }
    }

    /// Kasa klasörünü seçer (kasa kilitlenir).
    pub fn kasa_sec(&mut self, klasor: PathBuf) -> Durum {
        self.kilitle();
        self.kasa_yolu = Some(klasor);
        self.durum()
    }

    /// Seçili kasa klasörü.
    pub fn kasa_yolu(&self) -> Option<&Path> {
        self.kasa_yolu.as_deref()
    }

    /// Kasa açık mı?
    pub fn acik(&self) -> bool {
        self.kasa.is_some()
    }

    /// Güncel durum.
    pub fn durum(&self) -> Durum {
        let (kasa_var, yanlis, bekleme) = match &self.kasa_yolu {
            Some(k) => (
                kasa_var_mi(k),
                Kilit::yeni(k).oku().hata,
                bekleme_suresi(k, &self.ayarlar).map(|d| d.as_secs().max(1)),
            ),
            None => (false, 0, None),
        };
        Durum {
            kasa_yolu: self.kasa_yolu.as_ref().map(|k| k.display().to_string()),
            kasa_var,
            acik: self.kasa.is_some(),
            yanlis,
            bekleme_sn: bekleme,
            esik: emanet_vault::kilit::ESIK,
            surum: env!("CARGO_PKG_VERSION").into(),
        }
    }

    fn kasa_klasoru(&self) -> Sonuc<PathBuf> {
        self.kasa_yolu
            .clone()
            .ok_or_else(|| UygulamaHatasi::yeni("kasa_yok", "kasa klasörü seçilmedi"))
    }

    fn kasa(&self) -> Sonuc<&Kasa> {
        self.kasa.as_ref().ok_or_else(UygulamaHatasi::acik_degil)
    }

    fn kasa_mut(&mut self) -> Sonuc<&mut Kasa> {
        self.kasa.as_mut().ok_or_else(UygulamaHatasi::acik_degil)
    }

    /// Yeni kasa kurar ve açık hâlde bırakır.
    pub fn kur(&mut self, istek: KurIstegi, kaynak: Option<&Path>) -> Sonuc<KurSonucu> {
        if istek.sifre.is_empty() {
            return Err(UygulamaHatasi::yeni("gecersiz", "şifre boş olamaz"));
        }
        let klasor = match (&istek.usb, &istek.klasor) {
            (Some(usb), _) => {
                let kaynak = kaynak
                    .map(Path::to_path_buf)
                    .or_else(usb::kaynak_klasoru)
                    .unwrap_or_default();
                let kasa = usb.join("Emanet").join("kasa");
                if kasa_var_mi(&kasa) {
                    return Err(emanet_vault::KasaHatasi::KasaZatenVar.into());
                }
                usb::hazirla(usb, &kaynak, &istek.sistemler)?
            }
            (None, Some(k)) => k.clone(),
            (None, None) => {
                return Err(UygulamaHatasi::yeni(
                    "gecersiz",
                    "kasa için konum seçilmedi",
                ))
            }
        };
        self.kilitle();
        let sifre = Sifre::yeni(&istek.sifre);
        let (kasa, kurtarma) = Kasa::kur(
            &klasor,
            &sifre,
            Kurulum {
                kdf: istek.seviye.kdf(),
                boyut_gizleme: istek.boyut_gizleme,
                kurtarma: istek.kurtarma,
            },
            self.ayarlar.clone(),
        )?;
        self.kasa_yolu = Some(klasor.clone());
        self.kasa = Some(kasa);
        self.gunluk.clear();
        self.tercihler = Tercihler {
            sifre_tarihi: Some(simdi()),
            kurtarma_tarihi: kurtarma.as_ref().map(|_| simdi()),
            ..Tercihler::default()
        };
        let gruplar = kurtarma.as_ref().map(|k| k.gruplar()).unwrap_or_default();
        self.bekleyen_kurtarma = kurtarma.map(|k| k.goster());
        self.olay("guvenlik", "Kasa oluşturuldu");
        self.tercihleri_kaydet()?;
        Ok(KurSonucu {
            kasa_yolu: klasor.display().to_string(),
            kurtarma: gruplar,
        })
    }

    /// Şifreyle açar.
    pub fn ac(&mut self, sifre: &str) -> Sonuc<AcilisOzeti> {
        let klasor = self.kasa_klasoru()?;
        let onceki_yanlis = Kilit::yeni(&klasor).oku().hata;
        let kasa = Kasa::ac(&klasor, &Sifre::yeni(sifre), self.ayarlar.clone())?;
        self.acildi(kasa, onceki_yanlis, "Kasa şifreyle açıldı")
    }

    /// Kurtarma anahtarıyla açar ve şifreyi `yeni_sifre` yapar.
    pub fn kurtarma_ile_ac(&mut self, anahtar: &str, yeni_sifre: &str) -> Sonuc<AcilisOzeti> {
        if yeni_sifre.is_empty() {
            return Err(UygulamaHatasi::yeni("gecersiz", "yeni şifre boş olamaz"));
        }
        let klasor = self.kasa_klasoru()?;
        let k = KurtarmaAnahtari::ayristir(anahtar).map_err(|_| {
            UygulamaHatasi::yeni(
                "gecersiz",
                "kurtarma anahtarı geçersiz: 14 grup, harf ve rakam, denetim haneleri tutmuyor",
            )
        })?;
        let onceki_yanlis = Kilit::yeni(&klasor).oku().hata;
        let kasa = Kasa::kurtarma_ile_ac(
            &klasor,
            &k,
            &Sifre::yeni(yeni_sifre),
            None,
            self.ayarlar.clone(),
        )?;
        let ozet = self.acildi(
            kasa,
            onceki_yanlis,
            "Kasa kurtarma anahtarıyla açıldı; şifre yenilendi",
        )?;
        self.tercihler.sifre_tarihi = Some(simdi());
        self.tercihleri_kaydet()?;
        Ok(ozet)
    }

    fn acildi(&mut self, kasa: Kasa, onceki_yanlis: u32, ileti: &str) -> Sonuc<AcilisOzeti> {
        let r = kasa.acilis_raporu().clone();
        self.kasa = Some(kasa);
        self.gunluk = self.json_oku(GUNLUK).unwrap_or_default();
        self.tercihler = self.json_oku(TERCIHLER).unwrap_or_default();
        if onceki_yanlis > 0 {
            self.olay(
                "uyari",
                &format!("Bu açılıştan önce {onceki_yanlis} yanlış şifre denemesi yapıldı"),
            );
        }
        if r.duzeltilen > 0 {
            self.olay(
                "uyari",
                &format!("Yarım kalan yazma düzeltildi ({} klasör)", r.duzeltilen),
            );
        }
        self.olay("acilis", ileti);
        Ok(AcilisOzeti {
            duzeltilen: r.duzeltilen,
            sahipsiz: r.sahipsiz,
            bozuk: r.bozuk.into_iter().map(|(y, _)| y).collect(),
            yenileme_yarim: r.yenileme_yarim,
            onceki_yanlis,
        })
    }

    /// Kilitler: anahtarlar bellekten silinir (Kasa düşürülünce sıfırlanır).
    pub fn kilitle(&mut self) {
        if self.kasa.is_some() {
            self.olay("kilit", "Kasa kilitlendi");
        }
        self.kasa = None;
        self.gunluk.clear();
        self.tercihler = Tercihler::default();
        self.bekleyen_kurtarma = None;
    }

    /// Kasa klasörü hâlâ erişilebilir mi? (USB çekildi mi?)
    pub fn kasa_erisilebilir(&self) -> bool {
        self.kasa_yolu.as_ref().is_some_and(|k| kasa_var_mi(k))
    }

    /// USB çekildiğinde: yazmadan kilitler.
    pub fn zorla_kilitle(&mut self) {
        self.kasa = None;
        self.gunluk.clear();
        self.tercihler = Tercihler::default();
        self.bekleyen_kurtarma = None;
    }

    // ---- Okuma ----

    /// Bütün kayıtlar (ayrılmış klasör hariç), düz liste.
    pub fn agac(&self) -> Sonuc<Vec<Oge>> {
        let kasa = self.kasa()?;
        let mut liste = Vec::new();
        let mut yigin = vec!["/".to_string()];
        while let Some(k) = yigin.pop() {
            for g in kasa.listele(&k)? {
                let yol = birlestir(&k, &g.ad);
                if ayrilmis_mi(&yol) {
                    continue;
                }
                let klasor = g.tur == KayitTuru::Dizin;
                if klasor {
                    yigin.push(yol.clone());
                }
                liste.push(Oge {
                    yol,
                    ad: g.ad,
                    klasor,
                    boyut: g.boyut,
                    degistirilme: g.degistirilme,
                });
            }
        }
        liste.sort_by(|a, b| a.yol.cmp(&b.yol));
        Ok(liste)
    }

    /// Önizleme için dosya içeriği (bellekte; diske yazılmaz).
    pub fn onizle(&self, yol: &str) -> Sonuc<Zeroizing<Vec<u8>>> {
        ayrilmis_engelle(yol)?;
        let kasa = self.kasa()?;
        let b = kasa.bilgi(&yol_normallestir(yol))?;
        if b.boyut > ONIZLEME_SINIRI {
            return Err(UygulamaHatasi::yeni(
                "buyuk",
                "dosya uygulama içinde açmak için çok büyük; dışa aktararak aç",
            ));
        }
        Ok(kasa.oku(&yol_normallestir(yol))?)
    }

    /// Kasa bilgisi.
    pub fn bilgi(&self) -> Sonuc<KasaBilgisi> {
        let kasa = self.kasa()?;
        let k = self.kasa_klasoru()?;
        let p = kasa.kdf();
        let (toplam, bos) = surucu_alani(&k);
        Ok(KasaBilgisi {
            kasa_yolu: k.display().to_string(),
            kimlik: kasa.kimlik(),
            kdf_bellek_mib: p.bellek_kib / 1024,
            kdf_tur: p.tekrar,
            seviye: Seviye::parametreden(p),
            kurtarma: kasa.kurtarma_var(),
            boyut_gizleme: kasa.boyut_gizleme(),
            disk: klasor_boyutu(&k),
            surucu_toplam: toplam,
            surucu_bos: bos,
        })
    }

    /// Etkinlik günlüğü (yeniden eskiye).
    pub fn gunluk(&self) -> Sonuc<Vec<Etkinlik>> {
        self.kasa()?;
        Ok(self.gunluk.iter().rev().cloned().collect())
    }

    /// Tercihler.
    pub fn tercihler(&self) -> Tercihler {
        self.tercihler.clone()
    }

    /// Tercihleri değiştirir (tarih alanları korunur).
    pub fn tercihleri_ayarla(&mut self, yeni: Tercihler) -> Sonuc<Tercihler> {
        self.kasa()?;
        let eski = self.tercihler.clone();
        self.tercihler = Tercihler {
            sifre_tarihi: eski.sifre_tarihi,
            kurtarma_tarihi: eski.kurtarma_tarihi,
            son_tarama: eski.son_tarama,
            son_tam_tarama: eski.son_tam_tarama,
            ..yeni
        };
        self.tercihleri_kaydet()?;
        Ok(self.tercihler.clone())
    }

    // ---- Yazma ----

    /// Dosya ve klasörleri ekler. Klasörler alt klasörleriyle birlikte eklenir.
    pub fn ekle(
        &mut self,
        hedef: &str,
        kaynaklar: &[PathBuf],
        ustune_yaz: bool,
        ilerleme: &mut dyn FnMut(&Ilerleme),
    ) -> Sonuc<EklemeSonucu> {
        ayrilmis_engelle(hedef)?;
        self.kasa()?;
        let hedef = yol_normallestir(hedef);
        // (kaynak dosya, kasa içi yol, boyut) ve oluşturulacak klasörler.
        let mut dosyalar: Vec<(PathBuf, String, u64)> = Vec::new();
        let mut klasorler: Vec<String> = Vec::new();
        let mut hatali = Vec::new();
        for k in kaynaklar {
            let Some(ad) = k.file_name().and_then(|a| a.to_str()) else {
                hatali.push((k.display().to_string(), "ad UTF-8 değil".into()));
                continue;
            };
            let yol = birlestir(&hedef, ad);
            topla(k, &yol, &mut dosyalar, &mut klasorler, &mut hatali);
        }
        let toplam: u64 = dosyalar.iter().map(|d| d.2).sum();
        let kasa = self.kasa.as_mut().ok_or_else(UygulamaHatasi::acik_degil)?;
        for k in &klasorler {
            match kasa.klasor_olustur(k) {
                Ok(()) | Err(emanet_vault::KasaHatasi::ZatenVar(_)) => {}
                Err(e) => hatali.push((k.clone(), e.to_string())),
            }
        }
        let mut sonuc = EklemeSonucu {
            hatali,
            ..Default::default()
        };
        let adet = dosyalar.len();
        let mut yapilan = 0u64;
        for (i, (kaynak, yol, boyut)) in dosyalar.into_iter().enumerate() {
            let mut bilgi = Ilerleme {
                dosya: yol.clone(),
                sira: i + 1,
                adet,
                yapilan,
                toplam,
            };
            ilerleme(&bilgi);
            let sonuc_dosya = (|| -> Sonuc<()> {
                let f = File::open(&kaynak)?;
                let mtime = f
                    .metadata()
                    .and_then(|m| m.modified())
                    .ok()
                    .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                    .map(|d| d.as_secs() as i64)
                    .unwrap_or_else(simdi);
                let baslangic = yapilan;
                let mut son_bildirim = Instant::now();
                let mut sayac = |n: u64| {
                    bilgi.yapilan += n;
                    if son_bildirim.elapsed() >= Duration::from_millis(100) {
                        son_bildirim = Instant::now();
                        ilerleme(&bilgi);
                    }
                };
                let mut okuyucu = SayanOkuyucu {
                    ic: io::BufReader::new(f),
                    sayac: &mut sayac,
                };
                let r = kasa.ekle(&yol, &mut okuyucu, boyut, mtime, ustune_yaz);
                yapilan = baslangic + boyut;
                Ok(r?)
            })();
            match sonuc_dosya {
                Ok(()) => sonuc.eklenen.push(yol),
                Err(e) if e.kod == "zaten_var" => sonuc.atlanan.push(yol),
                Err(e) => sonuc.hatali.push((yol, e.mesaj)),
            }
        }
        ilerleme(&Ilerleme {
            dosya: String::new(),
            sira: adet,
            adet,
            yapilan: toplam,
            toplam,
        });
        if !sonuc.eklenen.is_empty() {
            self.olay(
                "ekle",
                &format!(
                    "{} dosya eklendi → {}",
                    sonuc.eklenen.len(),
                    if hedef == "/" { "Kasa" } else { &hedef }
                ),
            );
        }
        Ok(sonuc)
    }

    /// Seçilen kayıtları şifresiz olarak `hedef_klasor`e çıkarır. Klasörler alt
    /// klasörleriyle birlikte çıkar. Var olan dosyaların üstüne yazılmaz; ad sonuna sayı
    /// eklenir. Çıkarılan dosya yollarını döndürür.
    pub fn disa_aktar(&mut self, yollar: &[String], hedef_klasor: &Path) -> Sonuc<Vec<String>> {
        let kasa = self.kasa()?;
        if !hedef_klasor.is_dir() {
            return Err(UygulamaHatasi::yeni(
                "bulunamadi",
                "hedef klasör bulunamadı",
            ));
        }
        let mut cikan = Vec::new();
        for y in yollar {
            ayrilmis_engelle(y)?;
            aktar(kasa, &yol_normallestir(y), hedef_klasor, &mut cikan)?;
        }
        self.olay(
            "aktar",
            &format!(
                "{} dosya şifresiz olarak dışa aktarıldı → {}",
                cikan.len(),
                hedef_klasor.display()
            ),
        );
        Ok(cikan)
    }

    /// Yeni klasör.
    pub fn klasor_olustur(&mut self, ust: &str, ad: &str) -> Sonuc<String> {
        let yol = birlestir(ust, &tek_ad(ad)?);
        ayrilmis_engelle(&yol)?;
        self.kasa_mut()?.klasor_olustur(&yol)?;
        self.olay("klasor", &format!("Klasör oluşturuldu: {yol}"));
        Ok(yol)
    }

    /// Yeniden adlandırır.
    pub fn yeniden_adlandir(&mut self, yol: &str, yeni_ad: &str) -> Sonuc<String> {
        ayrilmis_engelle(yol)?;
        let yeni = birlestir(&ust_klasor(yol), &tek_ad(yeni_ad)?);
        ayrilmis_engelle(&yeni)?;
        let eski = yol_normallestir(yol);
        self.kasa_mut()?.tasi(&eski, &yeni)?;
        self.olay(
            "tasi",
            &format!(
                "Yeniden adlandırıldı: {} → {}",
                ad_bolumu(&eski),
                ad_bolumu(&yeni)
            ),
        );
        Ok(yeni)
    }

    /// Kayıtları başka bir klasöre taşır.
    pub fn tasi(&mut self, yollar: &[String], hedef_klasor: &str) -> Sonuc<Vec<String>> {
        ayrilmis_engelle(hedef_klasor)?;
        let kasa = self.kasa_mut()?;
        let mut yeni = Vec::new();
        for y in yollar {
            ayrilmis_engelle(y)?;
            let hedef = birlestir(hedef_klasor, &ad_bolumu(y));
            kasa.tasi(&yol_normallestir(y), &hedef)?;
            yeni.push(hedef);
        }
        self.olay(
            "tasi",
            &format!(
                "{} öğe taşındı → {}",
                yeni.len(),
                yol_normallestir(hedef_klasor)
            ),
        );
        Ok(yeni)
    }

    /// Kayıtları siler (klasörler içleriyle).
    pub fn sil(&mut self, yollar: &[String]) -> Sonuc<usize> {
        let kasa = self.kasa_mut()?;
        for y in yollar {
            ayrilmis_engelle(y)?;
            kasa.sil(&yol_normallestir(y), true)?;
        }
        self.olay(
            "sil",
            &format!("{} öğe kalıcı olarak silindi", yollar.len()),
        );
        Ok(yollar.len())
    }

    // ---- Bakım ----

    /// Bütünlük taraması. `tam` ise her dosyanın içeriği de doğrulanır. Sahipsiz nesneler
    /// "Kurtarılanlar" olarak geri eklenir.
    pub fn butunluk(&mut self, tam: bool) -> Sonuc<TaramaSonucu> {
        let r = self.kasa_mut()?.onar(tam, true)?;
        let zaman = simdi();
        if tam {
            self.tercihler.son_tam_tarama = Some(zaman);
        }
        self.tercihler.son_tarama = Some(zaman);
        let ileti = if r.bozuk.is_empty() {
            format!(
                "{} taraması: sorun yok ({} nesne)",
                if tam {
                    "Tam doğrulama"
                } else {
                    "Hızlı tarama"
                },
                r.dogrulanan
            )
        } else {
            format!("Tarama: {} bozuk kayıt bulundu", r.bozuk.len())
        };
        self.olay("tarama", &ileti);
        self.tercihleri_kaydet()?;
        Ok(TaramaSonucu {
            tam,
            dogrulanan: r.dogrulanan,
            bozuk: r.bozuk,
            cift: r.cift,
            geri_eklenen: r.geri_eklenen,
        })
    }

    fn sifreyi_dogrula(&self, sifre: &str) -> Sonuc<()> {
        // Doğrulama, ayrı bir açılış denemesidir: yanlışsa kilit sayacına yazılır.
        let klasor = self.kasa_klasoru()?;
        Kasa::ac(&klasor, &Sifre::yeni(sifre), self.ayarlar.clone())?;
        Ok(())
    }

    /// Şifreyi değiştirir (mevcut şifre doğrulanır).
    pub fn sifre_degistir(&mut self, eski: &str, yeni: &str) -> Sonuc<()> {
        if yeni.is_empty() {
            return Err(UygulamaHatasi::yeni("gecersiz", "yeni şifre boş olamaz"));
        }
        self.kasa()?;
        self.sifreyi_dogrula(eski)?;
        self.kasa_mut()?.sifre_degistir(&Sifre::yeni(yeni), None)?;
        self.tercihler.sifre_tarihi = Some(simdi());
        self.olay("guvenlik", "Şifre değiştirildi");
        self.tercihleri_kaydet()
    }

    /// Koruma seviyesini değiştirir. Şifre aynı kalır, yalnızca türetme parametreleri değişir.
    pub fn seviye_degistir(&mut self, sifre: &str, seviye: Seviye) -> Sonuc<()> {
        self.kasa()?;
        self.sifreyi_dogrula(sifre)?;
        self.kasa_mut()?
            .sifre_degistir(&Sifre::yeni(sifre), Some(seviye.kdf()))?;
        let p = seviye.kdf();
        self.olay(
            "guvenlik",
            &format!(
                "Koruma seviyesi değişti: Argon2id {} MiB, {} tur",
                p.bellek_kib / 1024,
                p.tekrar
            ),
        );
        Ok(())
    }

    /// Yeni kurtarma anahtarı üretir (eskisi geçersiz olur). Grupları döndürür.
    pub fn kurtarma_olustur(&mut self) -> Sonuc<Vec<String>> {
        let k = self.kasa_mut()?.kurtarma_olustur()?;
        let gruplar = k.gruplar();
        self.bekleyen_kurtarma = Some(k.goster());
        self.tercihler.kurtarma_tarihi = Some(simdi());
        self.olay(
            "guvenlik",
            "Yeni kurtarma anahtarı oluşturuldu; eskisi geçersiz",
        );
        self.tercihleri_kaydet()?;
        Ok(gruplar)
    }

    /// Kurtarma anahtarını kaldırır.
    pub fn kurtarma_kaldir(&mut self) -> Sonuc<()> {
        self.kasa_mut()?.kurtarma_kaldir()?;
        self.tercihler.kurtarma_tarihi = None;
        self.olay("guvenlik", "Kurtarma anahtarı kaldırıldı");
        self.tercihleri_kaydet()
    }

    /// Bütün anahtarları yeniler: her dosya yeni anahtarla yeniden şifrelenir. Kurtarma
    /// anahtarı varsa yenisi döner.
    pub fn anahtari_yenile(&mut self, sifre: &str) -> Sonuc<Vec<String>> {
        self.kasa()?;
        self.sifreyi_dogrula(sifre)?;
        let k = self.kasa_mut()?.anahtari_yenile(&Sifre::yeni(sifre))?;
        let gruplar = k.as_ref().map(|k| k.gruplar()).unwrap_or_default();
        if let Some(k) = k {
            self.bekleyen_kurtarma = Some(k.goster());
            self.tercihler.kurtarma_tarihi = Some(simdi());
        }
        // Anahtar yenilenince günlük ve tercihler de yeni anahtarla yeniden yazılmış olur.
        self.olay("guvenlik", "Bütün anahtarlar yenilendi");
        self.tercihleri_kaydet()?;
        Ok(gruplar)
    }

    /// Yarım kalmış anahtar yenilemeyi iptal eder.
    pub fn yenilemeyi_iptal_et(&mut self) -> Sonuc<()> {
        self.kasa_mut()?.yenilemeyi_iptal_et()?;
        self.olay("uyari", "Yarım kalan anahtar yenileme geri alındı");
        Ok(())
    }

    /// Bekleyen kurtarma anahtarını bir metin dosyasına yazar (kullanıcının seçtiği yere).
    pub fn kurtarma_kaydet(&self, hedef: &Path) -> Sonuc<()> {
        let anahtar = self.bekleyen_kurtarma.as_ref().ok_or_else(|| {
            UygulamaHatasi::yeni("gecersiz", "kaydedilecek kurtarma anahtarı yok")
        })?;
        let kimlik = self.kasa.as_ref().map(|k| k.kimlik()).unwrap_or_default();
        let metin = Zeroizing::new(kurtarma_metni(anahtar, &kimlik));
        let mut secenek = std::fs::OpenOptions::new();
        secenek.write(true).create(true).truncate(true);
        // Anahtar dosyasını yalnızca sahibi okuyabilsin (Windows'ta kullanıcı klasörünün izinleri geçerli).
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            secenek.mode(0o600);
        }
        let mut f = secenek.open(hedef)?;
        f.write_all(metin.as_bytes())?;
        f.sync_all()?;
        Ok(())
    }

    /// Bekleyen kurtarma anahtarını bellekten siler.
    pub fn kurtarma_unut(&mut self) {
        self.bekleyen_kurtarma = None;
    }

    // ---- Kasa içi dosyalar ----

    fn olay(&mut self, tur: &str, ileti: &str) {
        if self.kasa.is_none() {
            return;
        }
        self.gunluk.push(Etkinlik {
            zaman: (self.ayarlar.saat)(),
            tur: tur.into(),
            ileti: ileti.into(),
            sistem: sistem_adi().into(),
        });
        if self.gunluk.len() > GUNLUK_SINIRI {
            let fazla = self.gunluk.len() - GUNLUK_SINIRI;
            self.gunluk.drain(..fazla);
        }
        let json = serde_json::to_vec(&self.gunluk).unwrap_or_default();
        // Günlük yazılamazsa (dolu disk, salt okunur) asıl işlem başarısız sayılmaz.
        let _ = self.ic_dosya_yaz(GUNLUK, &json);
    }

    fn tercihleri_kaydet(&mut self) -> Sonuc<()> {
        let json = serde_json::to_vec(&self.tercihler).unwrap_or_default();
        self.ic_dosya_yaz(TERCIHLER, &json)
    }

    fn ic_dosya_yaz(&mut self, yol: &str, veri: &[u8]) -> Sonuc<()> {
        let saat = (self.ayarlar.saat)();
        let kasa = self.kasa_mut()?;
        match kasa.klasor_olustur(AYRILMIS) {
            Ok(()) | Err(emanet_vault::KasaHatasi::ZatenVar(_)) => {}
            Err(e) => return Err(e.into()),
        }
        let mut r = veri;
        kasa.ekle(yol, &mut r, veri.len() as u64, saat, true)?;
        Ok(())
    }

    fn json_oku<T: for<'de> Deserialize<'de>>(&self, yol: &str) -> Option<T> {
        let b = self.kasa.as_ref()?.oku(yol).ok()?;
        serde_json::from_slice(&b).ok()
    }
}

/// Bu programın çalıştığı sistemin görünen adı.
pub fn sistem_adi() -> &'static str {
    match std::env::consts::OS {
        "windows" => "Windows",
        "linux" => "Linux",
        "macos" => "macOS",
        _ => "Diğer",
    }
}

/// Kurtarma anahtarı dosyasının metni.
pub fn kurtarma_metni(anahtar: &str, kimlik: &str) -> String {
    format!(
        "EMANET KURTARMA ANAHTARI\r\n\
         ========================\r\n\r\n\
         {anahtar}\r\n\r\n\
         Kasa kimliği: {kimlik}\r\n\r\n\
         Şifreni unutursan kasayı yalnızca bu anahtarla açabilirsin.\r\n\
         - Bu dosyayı yazdır ya da USB belleğin DIŞINDA güvenli bir yerde sakla.\r\n\
         - Bu anahtarı bilen herkes kasayı açabilir; kimseyle paylaşma.\r\n\
         - Yeni bir kurtarma anahtarı oluşturursan bu anahtar geçersiz olur.\r\n"
    )
}

fn topla(
    kaynak: &Path,
    yol: &str,
    dosyalar: &mut Vec<(PathBuf, String, u64)>,
    klasorler: &mut Vec<String>,
    hatali: &mut Vec<(String, String)>,
) {
    let md = match std::fs::symlink_metadata(kaynak) {
        Ok(m) => m,
        Err(e) => {
            hatali.push((kaynak.display().to_string(), e.to_string()));
            return;
        }
    };
    if md.file_type().is_symlink() {
        // Bağlantılar izlenmez: kasaya beklenmedik bir yerin içeriği girmesin.
        hatali.push((
            kaynak.display().to_string(),
            "kısayol/bağlantı atlandı".into(),
        ));
    } else if md.is_dir() {
        klasorler.push(yol.to_string());
        let Ok(rd) = std::fs::read_dir(kaynak) else {
            hatali.push((kaynak.display().to_string(), "klasör okunamadı".into()));
            return;
        };
        let mut girdiler: Vec<_> = rd.flatten().collect();
        girdiler.sort_by_key(|g| g.file_name());
        for g in girdiler {
            match g.file_name().to_str() {
                Some(ad) => topla(&g.path(), &birlestir(yol, ad), dosyalar, klasorler, hatali),
                None => hatali.push((g.path().display().to_string(), "ad UTF-8 değil".into())),
            }
        }
    } else {
        dosyalar.push((kaynak.to_path_buf(), yol.to_string(), md.len()));
    }
}

fn bos_ad(klasor: &Path, ad: &str) -> PathBuf {
    let ilk = klasor.join(ad);
    if !ilk.exists() {
        return ilk;
    }
    let (kok, uzanti) = match ad.rfind('.') {
        Some(i) if i > 0 => (&ad[..i], &ad[i..]),
        _ => (ad, ""),
    };
    (2..)
        .map(|n| klasor.join(format!("{kok} ({n}){uzanti}")))
        .find(|p| !p.exists())
        .expect("sonsuz aralık")
}

fn aktar(kasa: &Kasa, yol: &str, hedef: &Path, cikan: &mut Vec<String>) -> Sonuc<()> {
    let g = kasa.bilgi(yol)?;
    let ad = ad_bolumu(yol);
    if g.tur == KayitTuru::Dizin {
        let alt = bos_ad(hedef, &ad);
        std::fs::create_dir_all(&alt)?;
        for c in kasa.listele(yol)? {
            aktar(kasa, &birlestir(yol, &c.ad), &alt, cikan)?;
        }
        return Ok(());
    }
    let dosya = bos_ad(hedef, &ad);
    let gecici = dosya.with_extension(format!(
        "{}emanet-yaziliyor",
        dosya
            .extension()
            .map(|e| format!("{}.", e.to_string_lossy()))
            .unwrap_or_default()
    ));
    let sonuc = (|| -> Sonuc<()> {
        let mut f = io::BufWriter::new(File::create(&gecici)?);
        kasa.disa_aktar(yol, &mut f)?;
        let f = f.into_inner().map_err(|e| e.into_error())?;
        f.sync_all()?;
        std::fs::rename(&gecici, &dosya)?;
        Ok(())
    })();
    if sonuc.is_err() {
        // Doğrulanamayan içerik yarım bırakılmaz.
        let _ = std::fs::remove_file(&gecici);
    }
    sonuc?;
    cikan.push(dosya.display().to_string());
    Ok(())
}

fn surucu_alani(yol: &Path) -> (u64, u64) {
    let diskler = sysinfo::Disks::new_with_refreshed_list();
    let yol = yol.canonicalize().unwrap_or_else(|_| yol.to_path_buf());
    diskler
        .iter()
        .filter(|d| yol.starts_with(d.mount_point()))
        .max_by_key(|d| d.mount_point().as_os_str().len())
        .map(|d| (d.total_space(), d.available_space()))
        .unwrap_or((0, 0))
}

#[cfg(test)]
mod testler;

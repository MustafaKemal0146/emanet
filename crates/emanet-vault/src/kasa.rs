// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only

//! Açık bir kasa ve üzerindeki işlemler.
//!
//! **Dizin zinciri ve tutarlılık.** Her dizin kaydı alt nesnenin başlık özetini taşır; bir
//! değişiklik kökten değişen dizine kadar bütün zinciri yeniden yazdırır. Zincir aşağıdan
//! yukarıya yazılır ve her dizinin eski sürümü `.onceki` olarak **kök yazılana kadar**
//! saklanır. Kökün yeni sürümü yerine oturduğu an işlemin onay anıdır. Yarıda kesilen bir
//! zincir açılışta şöyle çözülür: her dizin için üst dizinin kaydettiği özete uyan sürüm
//! (`.mkc`, `.onceki` ya da `.gecici`) seçilir. Böylece ya işlemin tamamı ya da hiçbiri
//! görünür (TASARIM.md §9'un dizin kuralının zincire genişletilmiş hâli).

use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use emanet_core::nesne::{nesne_yaz, nesne_yaz_bellekten};
use emanet_core::ustveri::{kayitlari_coz, kayitlari_kodla};
use emanet_core::{
    AltAnahtarlar, AnaAnahtar, DizinKaydi, KasaBasligi, KayitTuru, KdfParametreleri, KdfSinirlari,
    KurtarmaAnahtari, NesneErisim, NesneKimligi, NesneOkuyucu, NesneTuru, Sifre, UstVeri,
};
use zeroize::Zeroizing;

use crate::ad;
use crate::hata::{KasaHatasi, KasaSonuc};
use crate::kilit::{self, Kilit};
use crate::yazim::{self, adlandir, atomik_yaz, degistir, gecici_yaz, sonekli, Kesici};

/// Kasa başlığı dosyası.
pub const BASLIK: &str = "kasa.emanet";
/// Başlık yedeği.
pub const BASLIK_YEDEK: &str = "kasa.emanet.yedek";
/// Nesnelerin bulunduğu klasör.
pub const NESNELER: &str = "n";
/// Silinmesi bekleyen nesnelerin günlüğü (bkz. [`Kasa::sil`]).
pub const SILME_GUNLUGU: &str = "silinecek.emanet";
const SILME_SIHIRLI: &[u8; 4] = b"ESL\x01";

/// Zaman kaynağı (Unix saniyesi). Testlerde saat ileri geri oynatılabilsin diye değiştirilebilir.
pub type Saat = Arc<dyn Fn() -> i64 + Send + Sync>;

/// Kasayı açarken ve kurarken kullanılan ayarlar.
#[derive(Clone)]
pub struct Ayarlar {
    /// Kabul edilen Argon2id sınırları.
    pub sinirlar: KdfSinirlari,
    /// Zaman kaynağı.
    pub saat: Saat,
    /// Hata enjeksiyonu (yalnızca testler).
    #[doc(hidden)]
    pub kesici: Kesici,
}

impl Default for Ayarlar {
    fn default() -> Self {
        Self {
            sinirlar: KdfSinirlari::default(),
            saat: Arc::new(kilit::simdi),
            kesici: Kesici::yok(),
        }
    }
}

/// Yeni kasa kurulum seçenekleri.
#[derive(Debug, Clone, Copy)]
pub struct Kurulum {
    /// Argon2id parametreleri (genellikle [`crate::olcum::olc`] ile seçilir).
    pub kdf: KdfParametreleri,
    /// Boyut gizleme (Padmé dolgusu). Kurulumdan sonra değiştirilemez.
    pub boyut_gizleme: bool,
    /// Kurtarma anahtarı üretilsin mi?
    pub kurtarma: bool,
}

/// Bir klasördeki tek kayıt (arayüze gösterilen hâli).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Girdi {
    /// Ad.
    pub ad: String,
    /// Dosya mı klasör mü?
    pub tur: KayitTuru,
    /// Boyut (klasörler için 0).
    pub boyut: u64,
    /// Değiştirilme zamanı (Unix saniyesi).
    pub degistirilme: i64,
}

impl From<&DizinKaydi> for Girdi {
    fn from(k: &DizinKaydi) -> Self {
        Self {
            ad: k.ad.clone(),
            tur: k.tur,
            boyut: k.boyut,
            degistirilme: k.degistirilme,
        }
    }
}

/// Açılışta yapılan tutarlılık taramasının özeti.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AcilisRaporu {
    /// Yarım kalan bir yazmadan geri dönülen (ya da tamamlanan) dizin sayısı.
    pub duzeltilen: usize,
    /// Hiçbir dizinde kaydı olmayan nesneler (yarım kalmış eklemeler).
    pub sahipsiz: usize,
    /// Okunamayan ya da doğrulanamayan dizinler (yol, neden).
    pub bozuk: Vec<(String, String)>,
    /// Yarım kalmış "anahtarı yenile" işlemi var mı?
    pub yenileme_yarim: bool,
    /// İki klasörde birden kayıtlı nesne sayısı. Taşıma tek onaylı olduğundan yalnızca eski
    /// bir sürümün yarım bıraktığı taşımadan kalabilir; bu kayıtlar silinirken ortak nesne
    /// diğer kayıt yüzünden korunur.
    pub cift: usize,
}

/// Bellekteki bir dizin.
#[derive(Debug, Clone)]
pub(crate) struct Dizin {
    pub kimlik: NesneKimligi,
    /// Üst dizindeki adı (kök için boş).
    pub ad: String,
    /// Üst dizinin kimliği (kök için sıfır).
    pub ust: NesneKimligi,
    pub kayitlar: Vec<DizinKaydi>,
}

impl Dizin {
    pub fn bul(&self, ad: &str) -> Option<usize> {
        self.kayitlar.iter().position(|k| ad::ayni(&k.ad, ad))
    }
}

/// Açık kasa.
pub struct Kasa {
    pub(crate) klasor: PathBuf,
    pub(crate) baslik: KasaBasligi,
    pub(crate) mk: AnaAnahtar,
    pub(crate) alt: AltAnahtarlar,
    pub(crate) ayarlar: Ayarlar,
    pub(crate) rapor: AcilisRaporu,
}

/// Nesnenin diskteki yolu: `n/<ilk iki karakter>/<kimlik>.mkc`.
pub(crate) fn nesne_yolu(klasor: &Path, kimlik: &NesneKimligi) -> PathBuf {
    let ad = kimlik.ad();
    klasor
        .join(NESNELER)
        .join(&ad[..2])
        .join(format!("{ad}.{}", emanet_core::nesne::UZANTI))
}

/// Klasörde kasa var mı?
pub fn kasa_var_mi(klasor: &Path) -> bool {
    klasor.join(BASLIK).exists()
        || klasor.join(BASLIK_YEDEK).exists()
        || sonekli(&klasor.join(BASLIK), yazim::ONCEKI).exists()
}

/// Yanlış şifre beklemesi sürüyorsa kalan süre.
pub fn bekleme_suresi(klasor: &Path, ayarlar: &Ayarlar) -> Option<Duration> {
    Kilit::yeni(klasor).oku().kalan((ayarlar.saat)())
}

/// Başlık dosyasının yarım kalmış değişimini çözer ve okunabilen başlık adaylarını döndürür
/// (önce asıl, sonra yedek; aynıysa tek).
fn baslik_adaylari(klasor: &Path) -> KasaSonuc<Vec<KasaBasligi>> {
    let mut adaylar: Vec<KasaBasligi> = Vec::new();
    for ad in [BASLIK, BASLIK_YEDEK] {
        let yol = klasor.join(ad);
        let gecici = sonekli(&yol, yazim::GECICI);
        let onceki = sonekli(&yol, yazim::ONCEKI);
        // Yeniden adlandırma ortasında kesildiyse: tam olan `.gecici`, yoksa `.onceki`.
        if !yol.exists() {
            let gecici_iyi = fs::read(&gecici)
                .ok()
                .is_some_and(|b| KasaBasligi::ayristir(&b).is_ok());
            if gecici_iyi {
                fs::rename(&gecici, &yol)?;
            } else if onceki.exists() {
                fs::rename(&onceki, &yol)?;
            }
        }
        let _ = fs::remove_file(&gecici);
        let _ = fs::remove_file(&onceki);
        if let Ok(b) = fs::read(&yol) {
            if let Ok(baslik) = KasaBasligi::ayristir(&b) {
                if !adaylar.iter().any(|a| a.baytlar() == baslik.baytlar()) {
                    adaylar.push(baslik);
                }
            }
        }
    }
    if adaylar.is_empty() {
        if kasa_var_mi(klasor) {
            return Err(KasaHatasi::Bozuk(
                "kasa başlığı ve yedeği okunamıyor".into(),
            ));
        }
        return Err(KasaHatasi::KasaYok);
    }
    Ok(adaylar)
}

impl Kasa {
    /// Yeni kasa kurar. Klasör yoksa oluşturulur; içinde kasa varsa hata verir.
    /// Kurtarma anahtarı istendiyse döner; kullanıcıya **bir kez** gösterilmelidir.
    pub fn kur(
        klasor: &Path,
        sifre: &Sifre,
        kurulum: Kurulum,
        ayarlar: Ayarlar,
    ) -> KasaSonuc<(Kasa, Option<KurtarmaAnahtari>)> {
        if kasa_var_mi(klasor) {
            return Err(KasaHatasi::KasaZatenVar);
        }
        if sifre.bos_mu() {
            return Err(KasaHatasi::GecersizIslem("şifre boş olamaz"));
        }
        fs::create_dir_all(klasor.join(NESNELER))?;
        let kurtarma = kurulum.kurtarma.then(KurtarmaAnahtari::uret).transpose()?;
        let (baslik, mk) = KasaBasligi::olustur(
            sifre,
            kurulum.kdf,
            &ayarlar.sinirlar,
            kurulum.boyut_gizleme,
            kurtarma.as_ref(),
        )?;
        let alt = AltAnahtarlar::turet(&mk, &baslik.kasa_kimligi);
        let kasa = Kasa {
            klasor: klasor.to_path_buf(),
            baslik,
            mk,
            alt,
            ayarlar,
            rapor: AcilisRaporu::default(),
        };
        // Önce kök dizin, sonra başlık: başlık yazılmadan kesilirse ortada kasa yoktur.
        let kok = kasa.kok_bos();
        kasa.dizin_yaz(&kok)?;
        let _ = fs::remove_file(sonekli(
            &nesne_yolu(&kasa.klasor, &kok.kimlik),
            yazim::ONCEKI,
        ));
        kasa.baslik_yaz()?;
        Ok((kasa, kurtarma))
    }

    /// Kasayı şifreyle açar. Yanlış şifre sayacını işletir.
    pub fn ac(klasor: &Path, sifre: &Sifre, ayarlar: Ayarlar) -> KasaSonuc<Kasa> {
        Self::kilitle_ac(klasor, ayarlar, |adaylar, sinirlar| {
            for b in adaylar {
                match b.sifre_ile_ac(sifre, sinirlar) {
                    Ok(mk) => return Ok((b.clone(), mk)),
                    Err(emanet_core::Hata::YanlisSifre) => continue,
                    Err(e) => return Err(e.into()),
                }
            }
            Err(KasaHatasi::YanlisSifre)
        })
    }

    /// Kurtarma anahtarıyla açar; kasa ancak yeni şifre belirlenince açılır (TASARIM.md §7.8).
    /// Yanlış anahtar da hata sayacını işletir.
    pub fn kurtarma_ile_ac(
        klasor: &Path,
        anahtar: &KurtarmaAnahtari,
        yeni_sifre: &Sifre,
        kdf: Option<KdfParametreleri>,
        ayarlar: Ayarlar,
    ) -> KasaSonuc<Kasa> {
        if yeni_sifre.bos_mu() {
            return Err(KasaHatasi::GecersizIslem("şifre boş olamaz"));
        }
        let mut kasa = Self::kilitle_ac(klasor, ayarlar, |adaylar, _| {
            for b in adaylar {
                if !b.kurtarma_var() {
                    continue;
                }
                if let Ok(mk) = b.kurtarma_ile_ac(anahtar) {
                    return Ok((b.clone(), mk));
                }
            }
            if adaylar.iter().any(|b| b.kurtarma_var()) {
                Err(KasaHatasi::YanlisSifre)
            } else {
                Err(KasaHatasi::GecersizIslem("bu kasada kurtarma anahtarı yok"))
            }
        })?;
        kasa.sifre_degistir(yeni_sifre, kdf)?;
        Ok(kasa)
    }

    fn kilitle_ac(
        klasor: &Path,
        ayarlar: Ayarlar,
        ac: impl FnOnce(&[KasaBasligi], &KdfSinirlari) -> KasaSonuc<(KasaBasligi, AnaAnahtar)>,
    ) -> KasaSonuc<Kasa> {
        let kilit = Kilit::yeni(klasor);
        let simdi = (ayarlar.saat)();
        let mut durum = kilit.oku();
        let once = durum;
        if let Some(kalan) = durum.kalan(simdi) {
            if durum != once {
                // Kilit yalnızca kullanıcı deneyimi katmanıdır; yazılamazsa (salt okunur
                // ortam) açılışı engellemez.
                let _ = kilit.yaz(&durum, &Kesici::yok());
            }
            return Err(KasaHatasi::Kilitli { kalan });
        }
        let adaylar = baslik_adaylari(klasor)?;
        let (baslik, mk) = match ac(&adaylar, &ayarlar.sinirlar) {
            Ok(x) => x,
            Err(KasaHatasi::YanlisSifre) => {
                durum.hata_kaydet(simdi);
                let _ = kilit.yaz(&durum, &Kesici::yok());
                return Err(KasaHatasi::YanlisSifre);
            }
            Err(e) => return Err(e),
        };
        if durum.hata > 0 {
            let _ = kilit.sifirla();
        }
        let alt = AltAnahtarlar::turet(&mk, &baslik.kasa_kimligi);
        let mut kasa = Kasa {
            klasor: klasor.to_path_buf(),
            baslik,
            mk,
            alt,
            ayarlar,
            rapor: AcilisRaporu::default(),
        };
        // Başlık ile yedek farklıysa (şifre değiştirilirken kesilmiş) açılan sürümü ikisine de yaz.
        if adaylar.len() > 1 || !klasor.join(BASLIK_YEDEK).exists() || !klasor.join(BASLIK).exists()
        {
            kasa.baslik_yaz()?;
        }
        kasa.rapor = kasa.acilis_taramasi()?;
        Ok(kasa)
    }

    // ----- Durum -----

    /// Kasa klasörü.
    pub fn klasor(&self) -> &Path {
        &self.klasor
    }

    /// Açılış taraması özeti.
    pub fn acilis_raporu(&self) -> &AcilisRaporu {
        &self.rapor
    }

    /// Boyut gizleme açık mı?
    pub fn boyut_gizleme(&self) -> bool {
        self.baslik.boyut_gizleme
    }

    /// Kasada kurtarma anahtarı var mı?
    pub fn kurtarma_var(&self) -> bool {
        self.baslik.kurtarma_var()
    }

    /// Argon2id parametreleri.
    pub fn kdf(&self) -> KdfParametreleri {
        self.baslik.kdf
    }

    /// Kasa kimliği (onaltılık), tanılama için.
    pub fn kimlik(&self) -> String {
        self.baslik
            .kasa_kimligi
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    }

    pub(crate) fn simdi(&self) -> i64 {
        (self.ayarlar.saat)()
    }

    pub(crate) fn yazilabilir(&self) -> KasaSonuc<()> {
        if self.rapor.yenileme_yarim {
            return Err(KasaHatasi::YenilemeYarim);
        }
        Ok(())
    }

    // ----- Başlık -----

    /// Başlığı önce yedeğe, sonra asıla yazar (TASARIM.md §9, kural 4).
    pub(crate) fn baslik_yaz(&self) -> KasaSonuc<()> {
        let b = self.baslik.baytlar();
        for ad in [BASLIK_YEDEK, BASLIK] {
            degistir(&self.klasor.join(ad), &self.ayarlar.kesici, |w| {
                Ok(w.write_all(&b)?)
            })?;
        }
        Ok(())
    }

    /// Şifreyi değiştirir (yeni tuz, yeni yuva; dosyalara dokunmaz). `kdf` verilmezse mevcut
    /// parametreler korunur; daha güçlü parametre vermek "korumayı artır" işlemidir.
    pub fn sifre_degistir(&mut self, yeni: &Sifre, kdf: Option<KdfParametreleri>) -> KasaSonuc<()> {
        if yeni.bos_mu() {
            return Err(KasaHatasi::GecersizIslem("şifre boş olamaz"));
        }
        let mut b = self.baslik.clone();
        b.sifre_degistir(
            &self.mk,
            yeni,
            kdf.unwrap_or(self.baslik.kdf),
            &self.ayarlar.sinirlar,
        )?;
        let eski = std::mem::replace(&mut self.baslik, b);
        if let Err(e) = self.baslik_yaz() {
            self.baslik = eski;
            return Err(e);
        }
        Ok(())
    }

    /// Yeni kurtarma anahtarı üretir (varsa eskisi geçersiz olur). Kullanıcıya bir kez gösterilmeli.
    pub fn kurtarma_olustur(&mut self) -> KasaSonuc<KurtarmaAnahtari> {
        let k = KurtarmaAnahtari::uret()?;
        self.kurtarma_degistir(Some(&k))?;
        Ok(k)
    }

    /// Kurtarma anahtarını kaldırır.
    pub fn kurtarma_kaldir(&mut self) -> KasaSonuc<()> {
        self.kurtarma_degistir(None)
    }

    fn kurtarma_degistir(&mut self, k: Option<&KurtarmaAnahtari>) -> KasaSonuc<()> {
        let mut b = self.baslik.clone();
        b.kurtarma_ayarla(&self.mk, k)?;
        let eski = std::mem::replace(&mut self.baslik, b);
        if let Err(e) = self.baslik_yaz() {
            self.baslik = eski;
            return Err(e);
        }
        Ok(())
    }

    // ----- Dizinler -----

    pub(crate) fn kok_bos(&self) -> Dizin {
        Dizin {
            kimlik: self.alt.kok_kimlik,
            ad: String::new(),
            ust: NesneKimligi([0; 16]),
            kayitlar: Vec::new(),
        }
    }

    /// Bir dizin nesnesini dosyadan okur; (kayıtlar, başlık özeti).
    pub(crate) fn dizin_dosyasi_oku(
        &self,
        yol: &Path,
        kimlik: &NesneKimligi,
    ) -> KasaSonuc<(Vec<DizinKaydi>, [u8; 32])> {
        let f = File::open(yol)?;
        let r = NesneOkuyucu::ac(BufReader::new(f), &self.alt, NesneTuru::Dizin, Some(kimlik))?;
        let ozet = r.baslik().ozet();
        let icerik = r.hepsini_oku()?;
        Ok((kayitlari_coz(&icerik)?, ozet))
    }

    /// Dizini okur; `beklenen` verilirse başlık özetini denetler (geri alma koruması).
    pub(crate) fn dizin_oku(
        &self,
        kimlik: NesneKimligi,
        ad: &str,
        ust: NesneKimligi,
        beklenen: Option<&[u8; 32]>,
        gorunen_yol: &str,
    ) -> KasaSonuc<Dizin> {
        let yol = nesne_yolu(&self.klasor, &kimlik);
        let (kayitlar, ozet) = self.dizin_dosyasi_oku(&yol, &kimlik).map_err(|e| match e {
            KasaHatasi::Gc(e) if e.kind() == std::io::ErrorKind::NotFound => {
                KasaHatasi::Bozuk(format!("{gorunen_yol}: klasör nesnesi eksik"))
            }
            KasaHatasi::Cekirdek(h) => KasaHatasi::Bozuk(format!("{gorunen_yol}: {h}")),
            diger => diger,
        })?;
        if beklenen.is_some_and(|b| *b != ozet) {
            return Err(KasaHatasi::Bozuk(format!(
                "{gorunen_yol}: klasör nesnesi kayıtla tutmuyor (değiştirilmiş ya da eski sürüm)"
            )));
        }
        Ok(Dizin {
            kimlik,
            ad: ad.to_string(),
            ust,
            kayitlar,
        })
    }

    pub(crate) fn kok_oku(&self) -> KasaSonuc<Dizin> {
        self.dizin_oku(self.alt.kok_kimlik, "", NesneKimligi([0; 16]), None, "/")
    }

    /// Kökten başlayıp verilen klasörlere inen zincir.
    pub(crate) fn zincir(&self, klasorler: &[String]) -> KasaSonuc<Vec<Dizin>> {
        let mut z = vec![self.kok_oku()?];
        for (i, ad) in klasorler.iter().enumerate() {
            let son = z.last().expect("zincir boş değil");
            let gorunen = ad::birlestir(&klasorler[..=i]);
            let k = son
                .bul(ad)
                .map(|j| son.kayitlar[j].clone())
                .ok_or_else(|| KasaHatasi::Bulunamadi(gorunen.clone()))?;
            if k.tur != KayitTuru::Dizin {
                return Err(KasaHatasi::KlasorDegil(gorunen));
            }
            let d = self.dizin_oku(k.kimlik, &k.ad, son.kimlik, Some(&k.baslik_ozeti), &gorunen)?;
            z.push(d);
        }
        Ok(z)
    }

    /// Dizini `.gecici` → (eski sürüm `.onceki`) → `.mkc` sırasıyla yazar; `.onceki` silinmez
    /// (zincir onaylanınca [`Kasa::zinciri_yaz`] siler). Yeni başlık özetini döndürür.
    pub(crate) fn dizin_yaz(&self, d: &Dizin) -> KasaSonuc<[u8; 32]> {
        let kesici = &self.ayarlar.kesici;
        let yol = nesne_yolu(&self.klasor, &d.kimlik);
        fs::create_dir_all(yol.parent().expect("nesne yolunun üstü var"))?;
        let (gecici, ozet) = gecici_yaz(&yol, kesici, |w| self.dizin_nesnesi(&self.alt, d, w))?;
        if yol.exists() {
            adlandir(&yol, &sonekli(&yol, yazim::ONCEKI), kesici)?;
        }
        adlandir(&gecici, &yol, kesici)?;
        Ok(ozet)
    }

    /// Dizin nesnesini verilen anahtarlarla bir yazıcıya yazar; başlık özetini döndürür.
    pub(crate) fn dizin_nesnesi(
        &self,
        alt: &AltAnahtarlar,
        d: &Dizin,
        w: &mut dyn Write,
    ) -> KasaSonuc<[u8; 32]> {
        let uv = UstVeri {
            ad: d.ad.clone(),
            ust_dizin: d.ust,
            boyut: 0,
            degistirilme: self.simdi(),
        };
        let kodlu = Zeroizing::new(kayitlari_kodla(&d.kayitlar)?);
        let gizle = self.baslik.boyut_gizleme;
        let (_, b) = nesne_yaz_bellekten(w, alt, NesneTuru::Dizin, d.kimlik, &uv, &kodlu, gizle)?;
        Ok(b.ozet())
    }

    /// Zinciri (zincir[0] kök, son eleman değişen dizin) aşağıdan yukarı yazar. Kök yazıldığı
    /// an onay anıdır; ardından `.onceki` sürümler silinir. Hata olursa açılıştaki tutarlılık
    /// taraması yeniden çalıştırılır ki bellekteki görüntü diskle uyuşsun.
    pub(crate) fn zinciri_yaz(&mut self, zincir: Vec<Dizin>) -> KasaSonuc<()> {
        self.agaci_yaz(zincir.into_iter().enumerate().collect())
    }

    /// Değişen dizinleri (derinlik, dizin) tek onayla yazar: en derindekiler önce, her dizin bir
    /// kez, kök en son. Her dizinin içindeki alt dizin kayıtlarının özeti, o alt dizin bu
    /// turda yazıldıysa yenisiyle değiştirilir. Kök yazılmadan kesilirse açılış her dizin için
    /// üstünün beklediği eski sürümü (`.onceki`) seçer, yani ya hepsi ya hiçbiri.
    pub(crate) fn agaci_yaz(&mut self, dizinler: Vec<(usize, Dizin)>) -> KasaSonuc<()> {
        let sonuc = self.agaci_yaz_ic(dizinler);
        if sonuc.is_err() {
            if let Ok(r) = self.acilis_taramasi() {
                self.rapor = r;
            }
        }
        sonuc
    }

    fn agaci_yaz_ic(&self, mut dizinler: Vec<(usize, Dizin)>) -> KasaSonuc<()> {
        if !dizinler
            .iter()
            .any(|(_, d)| d.kimlik == self.alt.kok_kimlik)
        {
            return Err(KasaHatasi::GecersizIslem("zincir kökten başlamıyor"));
        }
        let simdi = self.simdi();
        dizinler.sort_by_key(|d| std::cmp::Reverse(d.0));
        let mut yazilan: HashMap<NesneKimligi, [u8; 32]> = HashMap::new();
        for (_, d) in dizinler.iter_mut() {
            for k in d.kayitlar.iter_mut() {
                if k.tur == KayitTuru::Dizin {
                    if let Some(ozet) = yazilan.get(&k.kimlik) {
                        k.baslik_ozeti = *ozet;
                        k.degistirilme = simdi;
                    }
                }
            }
            let ozet = self.dizin_yaz(d)?;
            if yazilan.insert(d.kimlik, ozet).is_some() {
                return Err(KasaHatasi::GecersizIslem("aynı dizin iki kez yazılacaktı"));
            }
        }
        // Yazılan her dizin (kök hariç) üstünde yazılmış olmalı; yoksa yeni sürümüne kökten
        // ulaşılamaz ve açılış onu geri alır.
        for (_, d) in &dizinler {
            if d.kimlik != self.alt.kok_kimlik && !yazilan.contains_key(&d.ust) {
                return Err(KasaHatasi::GecersizIslem("zincir bozuk"));
            }
        }
        // Onaylandı. Eski sürümleri temizle; temizlenemeyenleri bir sonraki açılış siler.
        for (_, d) in &dizinler {
            let _ = fs::remove_file(sonekli(&nesne_yolu(&self.klasor, &d.kimlik), yazim::ONCEKI));
        }
        Ok(())
    }

    /// Bir yolu (klasör zinciri, son ad) olarak çözer. Kök için hata verir.
    fn ogeye_zincir(&self, yol: &str) -> KasaSonuc<(Vec<Dizin>, String, Option<usize>)> {
        let mut p = ad::parcala(yol)?;
        let son = p.pop().ok_or(KasaHatasi::GecersizIslem(
            "kök klasör üzerinde bu işlem yapılamaz",
        ))?;
        let z = self.zincir(&p)?;
        let i = z.last().expect("zincir boş değil").bul(&son);
        Ok((z, son, i))
    }

    // ----- Okuma -----

    /// Klasördeki kayıtlar (klasörler önce, sonra ada göre).
    pub fn listele(&self, klasor: &str) -> KasaSonuc<Vec<Girdi>> {
        let p = ad::parcala(klasor)?;
        let z = self.zincir(&p)?;
        let mut v: Vec<Girdi> = z
            .last()
            .expect("zincir boş değil")
            .kayitlar
            .iter()
            .map(Girdi::from)
            .collect();
        v.sort_by(|a, b| {
            (a.tur != KayitTuru::Dizin)
                .cmp(&(b.tur != KayitTuru::Dizin))
                .then_with(|| a.ad.to_lowercase().cmp(&b.ad.to_lowercase()))
        });
        Ok(v)
    }

    /// Bir kaydın bilgisi.
    pub fn bilgi(&self, yol: &str) -> KasaSonuc<Girdi> {
        let (z, _, i) = self.ogeye_zincir(yol)?;
        let i = i.ok_or_else(|| KasaHatasi::Bulunamadi(yol.to_string()))?;
        Ok(Girdi::from(&z.last().expect("zincir").kayitlar[i]))
    }

    /// Dosya nesnesini açar; kimlik ve başlık özeti dizin kaydıyla denetlenmiş olarak.
    pub fn okuyucu(&self, yol: &str) -> KasaSonuc<NesneOkuyucu<BufReader<File>>> {
        self.dosya_nesnesi_ac(&self.dosya_kaydi(yol)?, yol)
    }

    /// Dosya nesnesini rastgele erişimle açar (video ileri sarma, resim küçültme). Kimlik,
    /// başlık özeti ve sondan kesilme açılışta denetlenir; her parça okunurken doğrulanır.
    /// Dönen okuyucu kasadan bağımsızdır: nesnenin kendi anahtarını taşır, kasa kilitlenince
    /// **çağıran bırakmalıdır**.
    pub fn erisim(&self, yol: &str) -> KasaSonuc<NesneErisim<File>> {
        let k = self.dosya_kaydi(yol)?;
        let f = self.nesne_dosyasi_ac(&k, yol)?;
        let r = NesneErisim::ac(f, &self.alt, NesneTuru::Dosya, Some(&k.kimlik))
            .map_err(|h| bozuk(yol, h))?;
        ozet_denetle(&k, r.baslik().ozet(), yol)?;
        Ok(r)
    }

    /// Dosyanın sürüm damgası: içerik her yazıldığında değişir, taşıma ve yeniden
    /// adlandırmada aynı kalır. Bellekteki önbelleklerin anahtarı olarak kullanılır.
    pub fn surum(&self, yol: &str) -> KasaSonuc<[u8; 32]> {
        Ok(self.dosya_kaydi(yol)?.baslik_ozeti)
    }

    fn dosya_kaydi(&self, yol: &str) -> KasaSonuc<DizinKaydi> {
        let (mut z, _, i) = self.ogeye_zincir(yol)?;
        let i = i.ok_or_else(|| KasaHatasi::Bulunamadi(yol.to_string()))?;
        let k = z.last_mut().expect("zincir").kayitlar.swap_remove(i);
        if k.tur != KayitTuru::Dosya {
            return Err(KasaHatasi::DosyaDegil(yol.to_string()));
        }
        Ok(k)
    }

    fn nesne_dosyasi_ac(&self, k: &DizinKaydi, gorunen: &str) -> KasaSonuc<File> {
        File::open(nesne_yolu(&self.klasor, &k.kimlik)).map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                KasaHatasi::Bozuk(format!("{gorunen}: dosya nesnesi eksik"))
            } else {
                e.into()
            }
        })
    }

    pub(crate) fn dosya_nesnesi_ac(
        &self,
        k: &DizinKaydi,
        gorunen: &str,
    ) -> KasaSonuc<NesneOkuyucu<BufReader<File>>> {
        let f = self.nesne_dosyasi_ac(k, gorunen)?;
        let r = NesneOkuyucu::ac(
            BufReader::new(f),
            &self.alt,
            NesneTuru::Dosya,
            Some(&k.kimlik),
        )
        .map_err(|h| bozuk(gorunen, h))?;
        ozet_denetle(k, r.baslik().ozet(), gorunen)?;
        Ok(r)
    }

    /// Dosyanın tamamını belleğe okur (doğrulanmış olarak).
    pub fn oku(&self, yol: &str) -> KasaSonuc<Zeroizing<Vec<u8>>> {
        self.okuyucu(yol)?.hepsini_oku().map_err(|h| bozuk(yol, h))
    }

    /// Dosyayı bir yazıcıya aktarır (dışa aktarma). Akış sonuna kadar doğrulanır; hata olursa
    /// çağıran yarım yazılmış hedefi silmelidir.
    pub fn disa_aktar(&self, yol: &str, hedef: &mut dyn Write) -> KasaSonuc<u64> {
        self.okuyucu(yol)?.aktar(hedef).map_err(|h| bozuk(yol, h))
    }

    // ----- Yazma -----

    /// Klasör oluşturur. Üst klasörler var olmalıdır.
    pub fn klasor_olustur(&mut self, yol: &str) -> KasaSonuc<()> {
        self.yazilabilir()?;
        let (mut z, ad, i) = self.ogeye_zincir(yol)?;
        if i.is_some() {
            return Err(KasaHatasi::ZatenVar(yol.to_string()));
        }
        let ust = z.last().expect("zincir").kimlik;
        let yeni = Dizin {
            kimlik: NesneKimligi::rastgele()?,
            ad: ad.clone(),
            ust,
            kayitlar: Vec::new(),
        };
        let ozet = self.dizin_yaz(&yeni)?;
        z.last_mut().expect("zincir").kayitlar.push(DizinKaydi {
            tur: KayitTuru::Dizin,
            ad,
            kimlik: yeni.kimlik,
            baslik_ozeti: ozet,
            boyut: 0,
            degistirilme: self.simdi(),
        });
        self.zinciri_yaz(z)
    }

    /// Bir akıştan dosya ekler. `boyut` akıştan okunacak bayt sayısıdır; akış daha kısa ya da
    /// uzunsa (dosya okunurken değiştiyse) işlem iptal edilir. `ustune_yaz` ise aynı adlı dosya
    /// yeni kimlikle yazılır, eski nesne en son silinir (TASARIM.md §9, kural 2).
    pub fn ekle(
        &mut self,
        yol: &str,
        kaynak: &mut dyn Read,
        boyut: u64,
        degistirilme: i64,
        ustune_yaz: bool,
    ) -> KasaSonuc<()> {
        self.yazilabilir()?;
        let (mut z, ad, i) = self.ogeye_zincir(yol)?;
        let eski = match i {
            Some(i) => {
                let k = &z.last().expect("zincir").kayitlar[i];
                if !ustune_yaz {
                    return Err(KasaHatasi::ZatenVar(yol.to_string()));
                }
                if k.tur != KayitTuru::Dosya {
                    return Err(KasaHatasi::DosyaDegil(yol.to_string()));
                }
                Some((i, k.kimlik))
            }
            None => None,
        };
        let ust = z.last().expect("zincir").kimlik;
        let kimlik = NesneKimligi::rastgele()?;
        let uv = UstVeri {
            ad: ad.clone(),
            ust_dizin: ust,
            boyut,
            degistirilme,
        };
        let ozet = self.dosya_nesnesi_yaz(kimlik, &uv, kaynak)?;
        let kayit = DizinKaydi {
            tur: KayitTuru::Dosya,
            ad,
            kimlik,
            baslik_ozeti: ozet,
            boyut,
            degistirilme,
        };
        let son = z.last_mut().expect("zincir");
        match eski {
            Some((i, eski_kimlik)) => {
                son.kayitlar[i] = kayit;
                self.gunlukle_sil(z, &[eski_kimlik])
            }
            None => {
                son.kayitlar.push(kayit);
                self.zinciri_yaz(z)
            }
        }
    }

    pub(crate) fn dosya_nesnesi_yaz(
        &self,
        kimlik: NesneKimligi,
        uv: &UstVeri,
        kaynak: &mut dyn Read,
    ) -> KasaSonuc<[u8; 32]> {
        let yol = nesne_yolu(&self.klasor, &kimlik);
        fs::create_dir_all(yol.parent().expect("nesne yolunun üstü var"))?;
        let gizle = self.baslik.boyut_gizleme;
        atomik_yaz(&yol, &self.ayarlar.kesici, |w| {
            let (_, b) = nesne_yaz(w, &self.alt, NesneTuru::Dosya, kimlik, uv, kaynak, gizle)?;
            Ok(b.ozet())
        })
    }

    /// Diskteki bir dosyayı kasadaki klasöre ekler; kasadaki yolunu döndürür.
    pub fn dosya_ekle(
        &mut self,
        klasor: &str,
        kaynak: &Path,
        ustune_yaz: bool,
    ) -> KasaSonuc<String> {
        let ad = kaynak
            .file_name()
            .and_then(|a| a.to_str())
            .ok_or(KasaHatasi::GecersizAd("dosya adı okunamıyor (UTF-8 değil)"))?;
        let ad = ad::denetle(ad)?;
        let f = File::open(kaynak)?;
        let md = f.metadata()?;
        if !md.is_file() {
            return Err(KasaHatasi::DosyaDegil(kaynak.display().to_string()));
        }
        let zaman = md
            .modified()
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_secs() as i64)
            .unwrap_or_else(|| self.simdi());
        let mut p = ad::parcala(klasor)?;
        p.push(ad);
        let hedef = ad::birlestir(&p);
        let mut r = BufReader::new(f);
        self.ekle(&hedef, &mut r, md.len(), zaman, ustune_yaz)?;
        Ok(hedef)
    }

    /// Siler. Klasör boş değilse `ozyineli` gerekir. Önce kayıt kaldırılır, sonra nesneler.
    pub fn sil(&mut self, yol: &str, ozyineli: bool) -> KasaSonuc<()> {
        self.yazilabilir()?;
        let (mut z, _, i) = self.ogeye_zincir(yol)?;
        let i = i.ok_or_else(|| KasaHatasi::Bulunamadi(yol.to_string()))?;
        let k = z.last().expect("zincir").kayitlar[i].clone();
        let mut silinecek = vec![k.kimlik];
        if k.tur == KayitTuru::Dizin {
            let d = self.dizin_oku(
                k.kimlik,
                &k.ad,
                z.last().expect("zincir").kimlik,
                Some(&k.baslik_ozeti),
                yol,
            )?;
            if !d.kayitlar.is_empty() && !ozyineli {
                return Err(KasaHatasi::KlasorBosDegil(yol.to_string()));
            }
            self.alt_nesneler(&d, yol, &mut silinecek)?;
        }
        z.last_mut().expect("zincir").kayitlar.remove(i);
        self.gunlukle_sil(z, &silinecek)
    }

    /// Silinecek nesneleri günlüğe yazar, zinciri onaylar, nesneleri siler, günlüğü kaldırır.
    /// Onaydan sonra kesilirse açılış taraması günlükteki (artık erişilemeyen) nesneleri siler;
    /// günlük olmasaydı bunlar "sahipsiz" sayılır ve onarım silinen dosyaları geri getirirdi.
    fn gunlukle_sil(&mut self, zincir: Vec<Dizin>, silinecek: &[NesneKimligi]) -> KasaSonuc<()> {
        self.silme_gunlugu_yaz(silinecek)?;
        self.zinciri_yaz(zincir)?;
        let mut silinecek = silinecek.to_vec();
        if self.rapor.cift > 0 {
            // Aynı nesne başka bir klasörde de kayıtlıysa nesne silinmez, yalnızca bu kayıt
            // gider. Tarama onaydan sonra yapıldığı için yalnızca hâlâ erişilenleri korur.
            let t = self.tara()?;
            silinecek.retain(|k| !t.erisilen.contains(k));
            self.rapor.cift = t.cift.len();
        }
        for kimlik in &silinecek {
            yazim::sil(&nesne_yolu(&self.klasor, kimlik), &self.ayarlar.kesici)?;
        }
        yazim::sil(&self.klasor.join(SILME_GUNLUGU), &self.ayarlar.kesici)
    }

    /// Günlükteki kimlikler (dosya yoksa ya da okunamıyorsa boş).
    pub(crate) fn silme_gunlugu_oku(&self) -> Vec<NesneKimligi> {
        let Ok(b) = fs::read(self.klasor.join(SILME_GUNLUGU)) else {
            return Vec::new();
        };
        if b.len() < 4 || &b[..4] != SILME_SIHIRLI || (b.len() - 4) % 16 != 0 {
            return Vec::new();
        }
        b[4..]
            .chunks_exact(16)
            .map(|c| NesneKimligi(c.try_into().expect("16 bayt")))
            .collect()
    }

    fn silme_gunlugu_yaz(&self, eklenecek: &[NesneKimligi]) -> KasaSonuc<()> {
        let mut hepsi = self.silme_gunlugu_oku();
        hepsi.extend_from_slice(eklenecek);
        atomik_yaz(
            &self.klasor.join(SILME_GUNLUGU),
            &self.ayarlar.kesici,
            |w| {
                w.write_all(SILME_SIHIRLI)?;
                for k in &hepsi {
                    w.write_all(&k.0)?;
                }
                Ok(())
            },
        )
    }

    fn alt_nesneler(
        &self,
        d: &Dizin,
        gorunen: &str,
        cikti: &mut Vec<NesneKimligi>,
    ) -> KasaSonuc<()> {
        for k in &d.kayitlar {
            cikti.push(k.kimlik);
            if k.tur == KayitTuru::Dizin {
                let g = format!("{}/{}", gorunen.trim_end_matches('/'), k.ad);
                let alt = self.dizin_oku(k.kimlik, &k.ad, d.kimlik, Some(&k.baslik_ozeti), &g)?;
                self.alt_nesneler(&alt, &g, cikti)?;
            }
        }
        Ok(())
    }

    /// Taşır ya da yeniden adlandırır; yalnızca dizin nesneleri değişir (TASARIM.md §7.6).
    /// Farklı klasörler arasında da tek onaydır: kesilirse kayıt ya eski yerinde ya yeni
    /// yerindedir, hiçbir zaman iki yerde birden ya da hiçbir yerde değildir.
    pub fn tasi(&mut self, kaynak: &str, hedef: &str) -> KasaSonuc<()> {
        self.yazilabilir()?;
        let kp = ad::parcala(kaynak)?;
        let hp = ad::parcala(hedef)?;
        if kp.is_empty() || hp.is_empty() {
            return Err(KasaHatasi::GecersizIslem("kök klasör taşınamaz"));
        }
        let (kz, _, ki) = self.ogeye_zincir(kaynak)?;
        let ki = ki.ok_or_else(|| KasaHatasi::Bulunamadi(kaynak.to_string()))?;
        let kayit = kz.last().expect("zincir").kayitlar[ki].clone();
        let (mut hz, hedef_ad, hi) = self.ogeye_zincir(hedef)?;
        let ayni_klasor = kp[..kp.len() - 1] == hp[..hp.len() - 1]
            || kz.last().expect("zincir").kimlik == hz.last().expect("zincir").kimlik;
        if let Some(hi) = hi {
            // Yalnızca harf değişikliği (dosya.txt → Dosya.txt) aynı kayda işaret eder.
            if !(ayni_klasor && hi == ki) {
                return Err(KasaHatasi::ZatenVar(hedef.to_string()));
            }
        }
        if kayit.tur == KayitTuru::Dizin && hz.iter().any(|d| d.kimlik == kayit.kimlik) {
            return Err(KasaHatasi::GecersizIslem("klasör kendi içine taşınamaz"));
        }
        if ayni_klasor {
            let son = hz.last_mut().expect("zincir");
            son.kayitlar[ki].ad = hedef_ad;
            son.kayitlar[ki].degistirilme = self.simdi();
            return self.zinciri_yaz(hz);
        }
        // Farklı klasörler: iki zincir birleştirilip tek onayla yazılır. Ortak üst dizinler
        // bir kez yazılır; kaynak klasör hedefin üstündeyse (ya da tersi) değişiklikler aynı
        // dizin üzerinde birleşir.
        let mut yeni = kayit.clone();
        yeni.ad = hedef_ad;
        let kaynak_kimlik = kz.last().expect("zincir").kimlik;
        hz.last_mut().expect("zincir").kayitlar.push(yeni);
        let mut dizinler: Vec<(usize, Dizin)> = hz.into_iter().enumerate().collect();
        for (derinlik, d) in kz.into_iter().enumerate() {
            if !dizinler.iter().any(|(_, x)| x.kimlik == d.kimlik) {
                dizinler.push((derinlik, d));
            }
        }
        let kaynak_dizin = dizinler
            .iter_mut()
            .find(|(_, d)| d.kimlik == kaynak_kimlik)
            .map(|(_, d)| d)
            .expect("kaynak klasör listede");
        let once = kaynak_dizin.kayitlar.len();
        kaynak_dizin
            .kayitlar
            .retain(|k| !(k.kimlik == kayit.kimlik && k.ad == kayit.ad));
        if kaynak_dizin.kayitlar.len() + 1 != once {
            return Err(KasaHatasi::GecersizIslem(
                "taşınacak kayıt kaynakta bulunamadı",
            ));
        }
        self.agaci_yaz(dizinler)
    }

    /// Bir dosya kaydını başka bir klasöre de ekler; eski sürümlerin yarım bıraktığı
    /// taşımanın sonucunu üretmek için (yalnızca testler).
    #[doc(hidden)]
    pub fn test_kaydi_ikile(&mut self, kaynak: &str, hedef_klasor: &str) -> KasaSonuc<()> {
        let (kz, _, ki) = self.ogeye_zincir(kaynak)?;
        let ki = ki.ok_or_else(|| KasaHatasi::Bulunamadi(kaynak.to_string()))?;
        let kayit = kz.last().expect("zincir").kayitlar[ki].clone();
        let mut hz = self.zincir(&ad::parcala(hedef_klasor)?)?;
        hz.last_mut().expect("zincir").kayitlar.push(kayit);
        self.zinciri_yaz(hz)?;
        self.rapor = self.acilis_taramasi()?;
        Ok(())
    }

    /// Hata enjeksiyonu kesicisini değiştirir (yalnızca testler).
    #[doc(hidden)]
    pub fn kesici_ayarla(&mut self, kesici: Kesici) {
        self.ayarlar.kesici = kesici;
    }
}

fn ozet_denetle(k: &DizinKaydi, ozet: [u8; 32], gorunen: &str) -> KasaSonuc<()> {
    if ozet != k.baslik_ozeti {
        return Err(KasaHatasi::Bozuk(format!(
            "{gorunen}: dosya nesnesi kayıtla tutmuyor (değiştirilmiş ya da eski sürüm)"
        )));
    }
    Ok(())
}

fn bozuk(yol: &str, h: emanet_core::Hata) -> KasaHatasi {
    match h {
        emanet_core::Hata::Gc(e) => KasaHatasi::from(e),
        h => KasaHatasi::Bozuk(format!("{yol}: {h}")),
    }
}

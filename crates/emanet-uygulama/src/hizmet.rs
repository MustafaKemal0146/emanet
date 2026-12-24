// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only

//! Eşzamanlılık katmanı: arayüzün aynı anda gelen komutları tek kasayı nasıl paylaşır.
//!
//! - Kasa ([`Uygulama`]) tek bir kilidin arkasındadır.
//! - **Ekleme** kilidi dosyalar arasında bırakır ve bekleyen varsa ona sıra verir. Tek bir
//!   dosya yazılırken kilit tutulur: tutarlılık taraması `.gecici` dosyaları sildiği için yarım
//!   nesne varken kasada başka işlem çalışmamalıdır.
//! - **Kilitleme** süren eklemeyi durdurur (okuyucu her parçada bayrağa bakar), sonra kilidi
//!   bekler. Ekleme araya giren kilitlemeyi oturum numarasından anlar ve kaldığı yerde biter.
//! - **Medya okuma ve resim çözme** kasa kilidini tutmaz; dosya bir kez kilit altında açılır.

use std::fs::File;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, TryLockError};
use std::time::{Duration, Instant};

use crate::kucuk_resim::{self, KucukResimler};
use crate::medya::{self, MedyaBilgisi, MedyaKaydi, MedyaYaniti};
use crate::{
    ayrilmis_engelle, birlestir, topla, yol_normallestir, Cakisma, Ekleme, EklemeSonucu,
    EklenecekDosya, Ilerleme, Sonuc, Uygulama, UygulamaHatasi,
};

/// Kasadan türeyen, kasa kilidi dışında kullanılan çözülmüş veri: açık medya okuyucuları ve
/// küçük resimler. Kasa hangi yoldan kilitlenirse kilitlensin [`Uygulama`] bunları temizler.
#[derive(Default)]
pub struct Oturum {
    /// Açık medyalar.
    pub medya: MedyaKaydi,
    /// Küçük resim önbelleği.
    pub resimler: KucukResimler,
    /// Program kapanıyor: dışa aktarma da kesilir.
    pub(crate) kapaniyor: AtomicBool,
}

impl Oturum {
    /// Çözülmüş her şeyi bırakır.
    pub fn temizle(&self) {
        self.medya.temizle();
        self.resimler.temizle();
    }
}

/// Arayüz komutlarının paylaştığı hizmet.
pub struct Hizmet {
    uyg: Mutex<Uygulama>,
    oturum: Arc<Oturum>,
    /// Kasa kilidini bekleyen iş sayısı; ekleme dosyalar arasında bunlara sıra verir.
    bekleyen: AtomicUsize,
    /// Sürmekte olan kilitleme isteği sayısı.
    kilitleniyor: AtomicUsize,
    /// Süren eklemelerin iptal bayrakları.
    eklemeler: Mutex<Vec<Arc<AtomicBool>>>,
}

/// Bir ekleme bitince bayrağını listeden çıkarır.
struct EklemeKaydi<'a> {
    hizmet: &'a Hizmet,
    iptal: Arc<AtomicBool>,
}

impl Drop for EklemeKaydi<'_> {
    fn drop(&mut self) {
        self.hizmet
            .eklemeler()
            .retain(|i| !Arc::ptr_eq(i, &self.iptal));
    }
}

/// Sürdüğü sürece eklemeleri durduran kilitleme isteği.
struct KilitIstegi<'a>(&'a AtomicUsize);

impl<'a> KilitIstegi<'a> {
    fn yeni(s: &'a AtomicUsize) -> Self {
        s.fetch_add(1, Ordering::SeqCst);
        Self(s)
    }
}

impl Drop for KilitIstegi<'_> {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}

impl Hizmet {
    /// Yeni hizmet.
    pub fn yeni(uyg: Uygulama) -> Self {
        Self {
            oturum: uyg.oturum(),
            uyg: Mutex::new(uyg),
            bekleyen: AtomicUsize::new(0),
            kilitleniyor: AtomicUsize::new(0),
            eklemeler: Mutex::new(Vec::new()),
        }
    }

    fn al(&self) -> MutexGuard<'_, Uygulama> {
        self.bekleyen.fetch_add(1, Ordering::SeqCst);
        // Bir iş parçacığı panik yaptıysa bile kasa durumu tutarlıdır (işlemler kasa
        // katmanında atomiktir); kilidi geri alıp devam ederiz.
        let g = self.uyg.lock().unwrap_or_else(|e| e.into_inner());
        self.bekleyen.fetch_sub(1, Ordering::SeqCst);
        g
    }

    /// Kasa üzerinde kısa bir iş yapar.
    pub fn ile<T>(&self, f: impl FnOnce(&mut Uygulama) -> T) -> T {
        f(&mut self.al())
    }

    /// Kilidi yeni bırakmış uzun işin, bekleyenlere sıra vermesi. `Mutex` adil değildir: hemen
    /// yeniden alınırsa bekleyenler aç kalabilir.
    fn yol_ver(&self) {
        let bas = Instant::now();
        while self.bekleyen.load(Ordering::SeqCst) > 0 && bas.elapsed() < Duration::from_millis(200)
        {
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    fn eklemeler(&self) -> MutexGuard<'_, Vec<Arc<AtomicBool>>> {
        self.eklemeler.lock().unwrap_or_else(|e| e.into_inner())
    }

    // ---- Kilitleme ----

    /// Süren eklemeleri durdurur, medya jetonlarını ve küçük resimleri siler, kasayı kilitler.
    pub fn kilitle(&self) {
        let _istek = KilitIstegi::yeni(&self.kilitleniyor);
        self.oturum.temizle();
        self.al().kilitle();
    }

    /// Başka bir kasa klasörü seçer (açık kasa kilitlenir).
    pub fn kasa_sec(&self, klasor: PathBuf) -> crate::Durum {
        let _istek = KilitIstegi::yeni(&self.kilitleniyor);
        self.al().kasa_sec(klasor)
    }

    /// Süren eklemeleri durdurur; eklenmiş dosyalar kalır.
    pub fn ekleme_iptal(&self) {
        for i in self.eklemeler().iter() {
            i.store(true, Ordering::SeqCst);
        }
    }

    /// Program kapanırken: her şeyi durdurup kilitler. `sure` içinde kasa kilidi alınamazsa
    /// `false` döner; o zaman anahtarların bellekte kalmaması için çağıran süreci
    /// sonlandırmalıdır (süren kasa işlemleri kesintiye dayanıklıdır).
    pub fn kapat(&self, sure: Duration) -> bool {
        // Bilerek geri alınmaz: kapanış başladıktan sonra yeni ekleme de başlamasın.
        std::mem::forget(KilitIstegi::yeni(&self.kilitleniyor));
        self.oturum.kapaniyor.store(true, Ordering::SeqCst);
        self.oturum.temizle();
        let bas = Instant::now();
        loop {
            match self.uyg.try_lock() {
                Ok(mut u) => {
                    u.kilitle();
                    return true;
                }
                Err(TryLockError::Poisoned(e)) => {
                    e.into_inner().kilitle();
                    return true;
                }
                Err(TryLockError::WouldBlock) if bas.elapsed() < sure => {
                    std::thread::sleep(Duration::from_millis(5));
                }
                Err(TryLockError::WouldBlock) => return false,
            }
        }
    }

    /// USB çekildiyse kasayı yazmadan kilitler ve `true` döner. Kasa meşgulse beklemez: süren
    /// işlem USB yoksa zaten hata verir ve bir sonraki yoklama yakalar.
    pub fn usb_denetle(&self) -> bool {
        let mut u = match self.uyg.try_lock() {
            Ok(u) => u,
            Err(TryLockError::Poisoned(e)) => e.into_inner(),
            Err(TryLockError::WouldBlock) => return false,
        };
        if u.acik() && !u.kasa_erisilebilir() {
            u.zorla_kilitle();
            return true;
        }
        false
    }

    // ---- Ekleme ----

    /// Dosya ve klasörleri ekler (klasörler alt klasörleriyle). İptalde ya da araya giren
    /// kilitlemede o ana kadar eklenenler kalır ve `iptal` işaretlenir.
    pub fn ekle(
        &self,
        hedef: &str,
        kaynaklar: &[PathBuf],
        cakisma: Cakisma,
        ilerleme: &mut dyn FnMut(&Ilerleme),
    ) -> Sonuc<EklemeSonucu> {
        ayrilmis_engelle(hedef)?;
        let hedef = yol_normallestir(hedef);
        let kayit = EklemeKaydi {
            hizmet: self,
            iptal: Arc::new(AtomicBool::new(false)),
        };
        self.eklemeler().push(Arc::clone(&kayit.iptal));
        let (oturum_no, ekleme_no) = {
            let mut u = self.al();
            u.kasa()?;
            (u.oturum_no(), u.ekleme_basladi(&hedef))
        };
        let dur =
            || kayit.iptal.load(Ordering::SeqCst) || self.kilitleniyor.load(Ordering::SeqCst) > 0;
        // Kilidi alır; iptal edilmişse ya da kasa bu arada kilitlenmişse `None`.
        let sirada = || {
            let u = self.al();
            (!dur() && u.oturum_no() == oturum_no).then_some(u)
        };

        // Kaynak klasörleri dolaşmak kasaya dokunmaz.
        let mut sonuc = EklemeSonucu::default();
        let mut dosyalar: Vec<EklenecekDosya> = Vec::new();
        let mut klasorler: Vec<String> = Vec::new();
        for k in kaynaklar {
            let Some(ad) = k.file_name().and_then(|a| a.to_str()) else {
                sonuc
                    .hatali
                    .push((k.display().to_string(), "ad UTF-8 değil".into()));
                continue;
            };
            let yol = birlestir(&hedef, ad);
            topla(k, &yol, &mut dosyalar, &mut klasorler, &mut sonuc.hatali);
        }
        let toplam: u64 = dosyalar.iter().map(|d| d.boyut).sum();
        let adet = dosyalar.len();
        let mut yapilan = 0u64;

        for k in klasorler {
            let Some(mut u) = sirada() else {
                sonuc.iptal = true;
                break;
            };
            if let Err(e) = u.ekleme_klasoru(&k) {
                sonuc.hatali.push((k, e.mesaj));
            }
            drop(u);
            self.yol_ver();
        }
        for (i, d) in dosyalar.into_iter().enumerate() {
            if sonuc.iptal {
                break;
            }
            let Some(mut u) = sirada() else {
                sonuc.iptal = true;
                break;
            };
            let mut bilgi = Ilerleme {
                dosya: d.yol.clone(),
                sira: i + 1,
                adet,
                yapilan,
                toplam,
            };
            ilerleme(&bilgi);
            let mut son_bildirim = Instant::now();
            let r = u.dosya_ekle(ekleme_no, &d, cakisma, &mut |n| {
                if dur() {
                    return false;
                }
                bilgi.yapilan += n;
                if son_bildirim.elapsed() >= Duration::from_millis(100) {
                    son_bildirim = Instant::now();
                    ilerleme(&bilgi);
                }
                true
            });
            drop(u);
            yapilan += d.boyut;
            match r {
                Ok(Ekleme::Eklendi(yol)) => sonuc.eklenen.push(yol),
                Ok(Ekleme::Atlandi) => sonuc.atlanan.push(d.yol),
                Err(_) if dur() => sonuc.iptal = true,
                Err(e) => sonuc.hatali.push((d.yol, e.mesaj)),
            }
            self.yol_ver();
        }
        if !sonuc.iptal {
            ilerleme(&Ilerleme {
                dosya: String::new(),
                sira: adet,
                adet,
                yapilan: toplam,
                toplam,
            });
        }
        self.al().ekleme_bitti(ekleme_no);
        Ok(sonuc)
    }

    // ---- Medya ----

    /// Ses ya da video açar.
    pub fn medya_ac(&self, yol: &str) -> Sonuc<MedyaBilgisi> {
        ayrilmis_engelle(yol)?;
        let yol = yol_normallestir(yol);
        let mime = medya::mime(&yol).ok_or_else(|| {
            UygulamaHatasi::yeni("desteklenmiyor", "bu dosya türü uygulamada oynatılamaz")
        })?;
        let u = self.al();
        let okuyucu = u.kasa()?.erisim(&yol)?;
        // Kayıt kasa kilidi altında yapılır (bkz. MedyaKaydi::ekle).
        self.oturum.medya.ekle(okuyucu, mime)
    }

    /// Açık medyadan okur; kasa kilidini beklemez.
    pub fn medya_oku(&self, jeton: &str, bas: u64, uzunluk: u64) -> Sonuc<Vec<u8>> {
        self.oturum.medya.oku(jeton, bas, uzunluk)
    }

    /// Medyayı kapatır.
    pub fn medya_kapat(&self, jeton: &str) {
        self.oturum.medya.kapat(jeton);
    }

    /// `emanet-medya` protokolünün yanıtı.
    pub fn medya_yaniti(&self, yontem: &str, yol: &str, aralik: Option<&str>) -> MedyaYaniti {
        self.oturum.medya.yanit(yontem, yol, aralik)
    }

    // ---- Küçük resim ----

    /// Resmin küçültülmüş hâli (JPEG ya da PNG). Çözme kasa kilidi dışında yapılır.
    pub fn kucuk_resim(&self, yol: &str, kenar: u32) -> Sonuc<Vec<u8>> {
        ayrilmis_engelle(yol)?;
        let yol = yol_normallestir(yol);
        if !kucuk_resim::desteklenir(&yol) {
            return Err(UygulamaHatasi::yeni(
                "desteklenmiyor",
                "bu dosya türünün küçük resmi yok",
            ));
        }
        let kenar = kenar.clamp(*kucuk_resim::KENAR.start(), *kucuk_resim::KENAR.end());
        let resimler = &self.oturum.resimler;
        let (anahtar, nesil, okuyucu) = {
            let u = self.al();
            let kasa = u.kasa()?;
            let anahtar = (kasa.surum(&yol)?, kenar);
            if let Some(v) = resimler.bul(&anahtar) {
                return Ok(v);
            }
            if kasa.bilgi(&yol)?.boyut > kucuk_resim::DOSYA_SINIRI {
                return Err(UygulamaHatasi::yeni(
                    "buyuk",
                    "resim küçük önizleme için çok büyük",
                ));
            }
            let okuyucu: emanet_core::NesneErisim<File> = kasa.erisim(&yol)?;
            (anahtar, resimler.nesil(), okuyucu)
        };
        resimler.uret(anahtar, nesil, okuyucu)
    }

    /// Çözülmüş verinin tutulduğu oturum (testler ve tanılama).
    pub fn oturum(&self) -> &Oturum {
        &self.oturum
    }

    /// Kasa klasörü.
    pub fn kasa_yolu(&self) -> Option<PathBuf> {
        self.al().kasa_yolu().map(Path::to_path_buf)
    }
}

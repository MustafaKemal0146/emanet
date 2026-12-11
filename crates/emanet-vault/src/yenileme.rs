// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only

//! "Anahtarı yenile" (TASARIM.md §7.7): yeni ana anahtar üretilir ve bütün nesneler yeniden
//! şifrelenir. Yarıda kesilirse kaldığı yerden devam eder.
//!
//! **Akış.**
//! 1. Yeni ana anahtar (MK2) üretilir ve `yenileme.emanet` dosyasına, eski ana anahtardan
//!    (MK1) türetilen bir anahtarla sarılmış olarak yazılır. Dosya ayrıca MK2'den türetilmiş
//!    bir denetim değeri taşır.
//! 2. Bütün nesneler MK2 altında **yeni kimliklerle** yeniden yazılır. Yeni kimlik eski
//!    kimlikten ve MK2'den belirlenimci olarak türetilir; devam ederken zaten yazılmış
//!    dosyalar atlanır. Eski nesnelere dokunulmaz.
//! 3. Onay anı: başlık MK2 ile yeniden yazılır (önce yedek, sonra asıl). Kasada kurtarma
//!    anahtarı varsa yenisi üretilir (eskisi MK1'i açtığı için artık işe yaramaz).
//! 4. Temizlik: yeni kökten erişilemeyen (eski) nesneler ve `yenileme.emanet` silinir.
//!
//! Açılışta `yenileme.emanet` varsa: açılan MK denetim değerini veriyorsa onay gerçekleşmiştir
//! ve temizlik bitirilir; dosya MK ile açılıyorsa işlem yarımdır ve kasa, işlem tamamlanana
//! ya da iptal edilene kadar yalnızca okunabilir.

use std::fs::{self, File};
use std::io::Read;
use std::path::PathBuf;

use emanet_core::anahtar::hkdf;
use emanet_core::kasa_basligi::{ac, sar, YUVA_UZUNLUK};
use emanet_core::nesne::{nesne_yaz, BASLIK_UZUNLUK};
use emanet_core::{
    AltAnahtarlar, AnaAnahtar, DizinKaydi, KasaBasligi, KayitTuru, KurtarmaAnahtari, NesneBasligi,
    NesneKimligi, NesneTuru, Sifre,
};

use crate::hata::{KasaHatasi, KasaSonuc};
use crate::kasa::{nesne_yolu, Dizin, Kasa};
use crate::yazim::{atomik_yaz, sil};

/// Yenileme durum dosyası.
pub const DOSYA: &str = "yenileme.emanet";
const SIHIRLI: &[u8; 4] = b"EYN\x01";
const UZUNLUK: usize = 4 + YUVA_UZUNLUK + 32;

/// Yenileme durumu.
pub(crate) enum YenilemeDurumu {
    Yok,
    Yarim(AnaAnahtar),
    Onaylanmis,
    Okunamiyor,
}

fn sarma_anahtari(mk: &AnaAnahtar, kasa: &[u8; 16]) -> emanet_core::anahtar::Anahtar32 {
    let mut b = zeroize::Zeroizing::new([0u8; 32]);
    hkdf(
        mk.baytlar(),
        Some(kasa),
        &[b"emanet/v1/yenileme"],
        &mut b[..],
    );
    emanet_core::anahtar::Anahtar32::yeni(*b)
}

fn denetim(mk: &AnaAnahtar, kasa: &[u8; 16]) -> [u8; 32] {
    let mut b = [0u8; 32];
    hkdf(
        mk.baytlar(),
        Some(kasa),
        &[b"emanet/v1/yenileme-denetim"],
        &mut b,
    );
    b
}

fn yeni_kimlik(mk2: &AnaAnahtar, kasa: &[u8; 16], eski: &NesneKimligi) -> NesneKimligi {
    let mut b = [0u8; 16];
    hkdf(
        mk2.baytlar(),
        Some(kasa),
        &[b"emanet/v1/yenileme-kimlik", &eski.0],
        &mut b,
    );
    NesneKimligi(b)
}

impl Kasa {
    fn yenileme_yolu(&self) -> PathBuf {
        self.klasor.join(DOSYA)
    }

    pub(crate) fn yenileme_durumu(&self) -> KasaSonuc<YenilemeDurumu> {
        let b = match fs::read(self.yenileme_yolu()) {
            Ok(b) => b,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(YenilemeDurumu::Yok),
            Err(e) => return Err(e.into()),
        };
        if b.len() != UZUNLUK || &b[..4] != SIHIRLI {
            return Ok(YenilemeDurumu::Okunamiyor);
        }
        let kasa = &self.baslik.kasa_kimligi;
        if b[4 + YUVA_UZUNLUK..] == denetim(&self.mk, kasa) {
            return Ok(YenilemeDurumu::Onaylanmis);
        }
        let yuva: [u8; YUVA_UZUNLUK] = b[4..4 + YUVA_UZUNLUK].try_into().expect("uzunluk");
        match ac(&sarma_anahtari(&self.mk, kasa), &yuva, SIHIRLI) {
            Ok(mk2) if b[4 + YUVA_UZUNLUK..] == denetim(&mk2, kasa) => {
                Ok(YenilemeDurumu::Yarim(mk2))
            }
            _ => Ok(YenilemeDurumu::Okunamiyor),
        }
    }

    /// Onaylanmış yenilemenin temizliği: eski nesneler ve durum dosyası.
    pub(crate) fn yenileme_temizle(&self, sahipsiz: &[NesneKimligi]) -> KasaSonuc<()> {
        for k in sahipsiz {
            sil(&nesne_yolu(&self.klasor, k), &self.ayarlar.kesici)?;
        }
        sil(&self.yenileme_yolu(), &self.ayarlar.kesici)
    }

    /// Yarım kalmış yenilemeyi iptal eder: yeni nesneler ve durum dosyası silinir, kasa eski
    /// anahtarıyla olduğu gibi kalır.
    pub fn yenilemeyi_iptal_et(&mut self) -> KasaSonuc<()> {
        if matches!(self.yenileme_durumu()?, YenilemeDurumu::Yok) {
            return Ok(());
        }
        let t = self.tara()?;
        for k in &t.sahipsiz {
            sil(&nesne_yolu(&self.klasor, k), &self.ayarlar.kesici)?;
        }
        sil(&self.yenileme_yolu(), &self.ayarlar.kesici)?;
        self.rapor = self.acilis_taramasi()?;
        Ok(())
    }

    /// Anahtarı yeniler. Yeni başlığı sarmak için şifre gerekir (açık kasada yalnızca ana
    /// anahtar bellekte durur). Kasada kurtarma anahtarı varsa yenisi döner; eskisi artık
    /// çalışmaz ve yenisi kullanıcıya bir kez gösterilmelidir.
    ///
    /// Yarım kalmış bir yenileme varsa kaldığı yerden devam eder.
    pub fn anahtari_yenile(&mut self, sifre: &Sifre) -> KasaSonuc<Option<KurtarmaAnahtari>> {
        let mk = self.baslik.sifre_ile_ac(sifre, &self.ayarlar.sinirlar)?;
        if mk.baytlar() != self.mk.baytlar() {
            return Err(KasaHatasi::YanlisSifre);
        }
        let kasa_kimligi = self.baslik.kasa_kimligi;
        let mk2 = match self.yenileme_durumu()? {
            YenilemeDurumu::Yarim(mk2) => mk2,
            YenilemeDurumu::Onaylanmis => {
                self.rapor = self.acilis_taramasi()?;
                return Ok(None);
            }
            durum => {
                if matches!(durum, YenilemeDurumu::Okunamiyor) {
                    self.yenilemeyi_iptal_et()?;
                }
                let t = self.tara()?;
                if !t.sahipsiz.is_empty() || !t.bozuk.is_empty() {
                    return Err(KasaHatasi::OnarimGerekli);
                }
                let mk2 = AnaAnahtar::rastgele()?;
                let yuva = sar(&sarma_anahtari(&self.mk, &kasa_kimligi), &mk2, SIHIRLI)?;
                let den = denetim(&mk2, &kasa_kimligi);
                atomik_yaz(&self.yenileme_yolu(), &self.ayarlar.kesici, |w| {
                    w.write_all(SIHIRLI)?;
                    w.write_all(&yuva)?;
                    w.write_all(&den)?;
                    Ok(())
                })?;
                self.rapor.yenileme_yarim = true;
                mk2
            }
        };
        let alt2 = AltAnahtarlar::turet(&mk2, &kasa_kimligi);
        let kok = self.kok_oku()?;
        self.yeniden_sifrele(
            &mk2,
            &alt2,
            &kok,
            alt2.kok_kimlik,
            NesneKimligi([0; 16]),
            "/",
        )?;
        // Onay anı.
        let yeni_kurtarma = self
            .baslik
            .kurtarma_var()
            .then(KurtarmaAnahtari::uret)
            .transpose()?;
        let yeni_baslik = KasaBasligi::ana_anahtarla(
            &mk2,
            kasa_kimligi,
            sifre,
            self.baslik.kdf,
            &self.ayarlar.sinirlar,
            self.baslik.boyut_gizleme,
            yeni_kurtarma.as_ref(),
        )?;
        let eski = std::mem::replace(&mut self.baslik, yeni_baslik);
        if let Err(e) = self.baslik_yaz() {
            self.baslik = eski;
            return Err(e);
        }
        self.mk = mk2;
        self.alt = alt2;
        // Temizlik en iyi çabayla yapılır; kalanını bir sonraki açılış bitirir.
        if let Ok(r) = self.acilis_taramasi() {
            self.rapor = r;
        }
        Ok(yeni_kurtarma)
    }

    fn yeniden_sifrele(
        &self,
        mk2: &AnaAnahtar,
        alt2: &AltAnahtarlar,
        eski: &Dizin,
        yeni_id: NesneKimligi,
        ust: NesneKimligi,
        gorunen: &str,
    ) -> KasaSonuc<[u8; 32]> {
        let kasa = &self.baslik.kasa_kimligi;
        let mut kayitlar = Vec::with_capacity(eski.kayitlar.len());
        for k in &eski.kayitlar {
            let g = format!("{}/{}", gorunen.trim_end_matches('/'), k.ad);
            let yid = yeni_kimlik(mk2, kasa, &k.kimlik);
            let ozet = match k.tur {
                KayitTuru::Dosya => self.dosyayi_yeniden_sifrele(alt2, k, yid, yeni_id, &g)?,
                KayitTuru::Dizin => {
                    let d =
                        self.dizin_oku(k.kimlik, &k.ad, eski.kimlik, Some(&k.baslik_ozeti), &g)?;
                    self.yeniden_sifrele(mk2, alt2, &d, yid, yeni_id, &g)?
                }
            };
            kayitlar.push(DizinKaydi {
                kimlik: yid,
                baslik_ozeti: ozet,
                ..k.clone()
            });
        }
        let d = Dizin {
            kimlik: yeni_id,
            ad: eski.ad.clone(),
            ust,
            kayitlar,
        };
        let yol = nesne_yolu(&self.klasor, &yeni_id);
        fs::create_dir_all(yol.parent().expect("üst"))?;
        atomik_yaz(&yol, &self.ayarlar.kesici, |w| {
            self.dizin_nesnesi(alt2, &d, w)
        })
    }

    fn dosyayi_yeniden_sifrele(
        &self,
        alt2: &AltAnahtarlar,
        k: &DizinKaydi,
        yid: NesneKimligi,
        ust: NesneKimligi,
        gorunen: &str,
    ) -> KasaSonuc<[u8; 32]> {
        let yol = nesne_yolu(&self.klasor, &yid);
        // Devam ederken: atomik yazıldığı için var olan nesne tamdır.
        if let Ok(mut f) = File::open(&yol) {
            let mut bas = [0u8; BASLIK_UZUNLUK];
            f.read_exact(&mut bas)?;
            return Ok(NesneBasligi::ayristir(&bas, NesneTuru::Dosya)?.ozet());
        }
        let mut r = self.dosya_nesnesi_ac(k, gorunen)?;
        let mut uv = r.ustveri().clone();
        uv.ust_dizin = ust;
        fs::create_dir_all(yol.parent().expect("üst"))?;
        let gizle = self.baslik.boyut_gizleme;
        atomik_yaz(&yol, &self.ayarlar.kesici, |w| {
            let (_, b) = nesne_yaz(w, alt2, NesneTuru::Dosya, yid, &uv, &mut r, gizle)?;
            Ok(b.ozet())
        })
    }
}

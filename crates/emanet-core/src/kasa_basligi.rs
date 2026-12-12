// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only

//! Kasa başlığı `kasa.emanet` (TASARIM.md §5.2): 184 bayt, kurtarma yuvasıyla 256 bayt.
//!
//! | Ofset | Boyut | Alan |
//! |---|---|---|
//! | 0 | 8 | Ortak başlık (tür 01). Bayrak 0: kurtarma yuvası var. Bayrak 1: boyut gizleme |
//! | 8 | 16 | Kasa kimliği |
//! | 24 | 4 | Argon2id bellek (KiB) |
//! | 28 | 4 | Argon2id tekrar |
//! | 32 | 4 | Argon2id paralellik |
//! | 36 | 16 | Argon2id tuzu |
//! | 52 | 60 | Ayrılmış (sıfır) |
//! | 112 | 72 | Şifre yuvası: nonce (24) + sarılmış MK (32) + etiket (16) |
//! | 184 | 72 | Kurtarma yuvası (bayrak 0 açıksa) |
//!
//! **Yuvaların AAD'si.** Kurtarma-yuvası bayrağı (bit 0) iki AAD'de de sıfır sayılır;
//! yuvanın varlığı zaten başlığın uzunluğundan bellidir. Şifre yuvasının AAD'si başlığın
//! ilk 112 baytıdır (parametreler ve tuz dahil: biri belleği düşürürse yuva açılmaz).
//! Kurtarma yuvasının AAD'si yalnızca ilk 24 bayttır (ortak başlık + kasa kimliği).
//! Neden: şifre değişince tuz da değişir; kurtarma yuvasının AAD'si tuzu içerseydi şifre
//! değiştirmek kurtarma anahtarını bilmeden mümkün olmazdı. Aynı şekilde kurtarma anahtarı
//! eklemek ya da kaldırmak şifre yuvasına dokunmaz.

use chacha20poly1305::aead::{AeadInPlace, KeyInit};
use chacha20poly1305::{Key, XChaCha20Poly1305, XNonce};
use zeroize::Zeroizing;

use crate::anahtar::{kek_turet, AnaAnahtar, Anahtar32, KdfParametreleri, KdfSinirlari, Sifre};
use crate::hata::{Hata, Sonuc};
use crate::kurtarma::KurtarmaAnahtari;
use crate::ortak::{OrtakBaslik, TUR_KASA};
use crate::rastgele;

/// Bayrak: kurtarma yuvası var.
pub const BAYRAK_KURTARMA: u16 = 1 << 0;
/// Bayrak: boyut gizleme açık (yeni nesneler dolgulu yazılır).
pub const BAYRAK_BOYUT_GIZLEME: u16 = 1 << 1;
const IZINLI_BAYRAKLAR: u16 = BAYRAK_KURTARMA | BAYRAK_BOYUT_GIZLEME;

/// Yuvasız başlık uzunluğu (AAD bölgesi).
pub const SABIT_UZUNLUK: usize = 112;
/// Yuva uzunluğu.
pub const YUVA_UZUNLUK: usize = 72;
/// Kurtarma yuvasız başlık.
pub const KISA_UZUNLUK: usize = SABIT_UZUNLUK + YUVA_UZUNLUK;
/// Kurtarma yuvalı başlık.
pub const UZUN_UZUNLUK: usize = KISA_UZUNLUK + YUVA_UZUNLUK;

/// Kasa başlığı.
#[derive(Clone, PartialEq, Eq)]
pub struct KasaBasligi {
    /// Kasa kimliği (rastgele).
    pub kasa_kimligi: [u8; 16],
    /// Argon2id parametreleri.
    pub kdf: KdfParametreleri,
    /// Argon2id tuzu.
    pub tuz: [u8; 16],
    /// Boyut gizleme açık mı?
    pub boyut_gizleme: bool,
    sifre_yuvasi: [u8; YUVA_UZUNLUK],
    kurtarma_yuvasi: Option<[u8; YUVA_UZUNLUK]>,
}

impl std::fmt::Debug for KasaBasligi {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("KasaBasligi")
            .field("kdf", &self.kdf)
            .field("boyut_gizleme", &self.boyut_gizleme)
            .field("kurtarma", &self.kurtarma_yuvasi.is_some())
            .finish_non_exhaustive()
    }
}

/// 32 baytlık bir anahtarı KEK ile sarar: `nonce(24) ‖ şifreli(32) ‖ etiket(16)`.
pub fn sar(kek: &Anahtar32, mk: &AnaAnahtar, aad: &[u8]) -> Sonuc<[u8; YUVA_UZUNLUK]> {
    let nonce: [u8; 24] = rastgele::dizi()?;
    let sifreleyici = XChaCha20Poly1305::new(Key::from_slice(kek.baytlar()));
    let mut tampon = Zeroizing::new(*mk.baytlar());
    let etiket = sifreleyici
        .encrypt_in_place_detached(XNonce::from_slice(&nonce), aad, &mut tampon[..])
        .map_err(|_| Hata::Dogrulanamadi)?;
    let mut yuva = [0u8; YUVA_UZUNLUK];
    yuva[..24].copy_from_slice(&nonce);
    yuva[24..56].copy_from_slice(&tampon[..]);
    yuva[56..].copy_from_slice(&etiket);
    Ok(yuva)
}

/// [`sar`] ile sarılmış anahtarı açar; tutmazsa [`Hata::YanlisSifre`].
pub fn ac(kek: &Anahtar32, yuva: &[u8; YUVA_UZUNLUK], aad: &[u8]) -> Sonuc<AnaAnahtar> {
    let sifreleyici = XChaCha20Poly1305::new(Key::from_slice(kek.baytlar()));
    let mut tampon = Zeroizing::new([0u8; 32]);
    tampon.copy_from_slice(&yuva[24..56]);
    sifreleyici
        .decrypt_in_place_detached(
            XNonce::from_slice(&yuva[..24]),
            aad,
            &mut tampon[..],
            yuva[56..].into(),
        )
        .map_err(|_| Hata::YanlisSifre)?;
    Ok(Anahtar32::yeni(*tampon))
}

impl KasaBasligi {
    /// Yeni kasa başlığı ve rastgele ana anahtar üretir.
    pub fn olustur(
        sifre: &Sifre,
        kdf: KdfParametreleri,
        sinirlar: &KdfSinirlari,
        boyut_gizleme: bool,
        kurtarma: Option<&KurtarmaAnahtari>,
    ) -> Sonuc<(Self, AnaAnahtar)> {
        let kimlik = rastgele::dizi()?;
        let mk = Anahtar32::rastgele()?;
        let baslik =
            Self::ana_anahtarla(&mk, kimlik, sifre, kdf, sinirlar, boyut_gizleme, kurtarma)?;
        Ok((baslik, mk))
    }

    /// Verilen ana anahtar ve kasa kimliğiyle başlık üretir ("Anahtarı yenile" için).
    pub fn ana_anahtarla(
        mk: &AnaAnahtar,
        kasa_kimligi: [u8; 16],
        sifre: &Sifre,
        kdf: KdfParametreleri,
        sinirlar: &KdfSinirlari,
        boyut_gizleme: bool,
        kurtarma: Option<&KurtarmaAnahtari>,
    ) -> Sonuc<Self> {
        let mut b = Self {
            kasa_kimligi,
            kdf,
            tuz: [0; 16],
            boyut_gizleme,
            sifre_yuvasi: [0; YUVA_UZUNLUK],
            kurtarma_yuvasi: None,
        };
        b.sifre_degistir(mk, sifre, kdf, sinirlar)?;
        b.kurtarma_ayarla(mk, kurtarma)?;
        Ok(b)
    }

    fn bayraklar(&self, kurtarma_biti: bool) -> u16 {
        let mut b = 0;
        if kurtarma_biti && self.kurtarma_yuvasi.is_some() {
            b |= BAYRAK_KURTARMA;
        }
        if self.boyut_gizleme {
            b |= BAYRAK_BOYUT_GIZLEME;
        }
        b
    }

    fn sabit_bolge(&self, kurtarma_biti: bool) -> [u8; SABIT_UZUNLUK] {
        let mut d = [0u8; SABIT_UZUNLUK];
        d[..8].copy_from_slice(
            &OrtakBaslik {
                tur: TUR_KASA,
                bayraklar: self.bayraklar(kurtarma_biti),
            }
            .baytlar(),
        );
        d[8..24].copy_from_slice(&self.kasa_kimligi);
        d[24..28].copy_from_slice(&self.kdf.bellek_kib.to_le_bytes());
        d[28..32].copy_from_slice(&self.kdf.tekrar.to_le_bytes());
        d[32..36].copy_from_slice(&self.kdf.paralellik.to_le_bytes());
        d[36..52].copy_from_slice(&self.tuz);
        d
    }

    fn sifre_aad(&self) -> [u8; SABIT_UZUNLUK] {
        self.sabit_bolge(false)
    }

    fn kurtarma_aad(&self) -> [u8; 24] {
        let mut a = [0u8; 24];
        a.copy_from_slice(&self.sabit_bolge(false)[..24]);
        a
    }

    /// Diskteki gösterim (184 ya da 256 bayt).
    pub fn baytlar(&self) -> Vec<u8> {
        let mut v = Vec::with_capacity(UZUN_UZUNLUK);
        v.extend_from_slice(&self.sabit_bolge(true));
        v.extend_from_slice(&self.sifre_yuvasi);
        if let Some(k) = &self.kurtarma_yuvasi {
            v.extend_from_slice(k);
        }
        v
    }

    /// Başlığı ayrıştırır. Yalnızca yapıyı denetler; parametre sınırları açarken denetlenir.
    pub fn ayristir(veri: &[u8]) -> Sonuc<Self> {
        let ortak = OrtakBaslik::ayristir(veri, TUR_KASA, IZINLI_BAYRAKLAR)?;
        let kurtarma_var = ortak.bayraklar & BAYRAK_KURTARMA != 0;
        let beklenen = if kurtarma_var {
            UZUN_UZUNLUK
        } else {
            KISA_UZUNLUK
        };
        if veri.len() < beklenen {
            return Err(Hata::Kesik);
        }
        if veri.len() > beklenen {
            return Err(Hata::BozukBicim("kasa başlığı uzunluğu"));
        }
        if veri[52..SABIT_UZUNLUK].iter().any(|&b| b != 0) {
            return Err(Hata::BozukBicim("ayrılmış alan sıfır değil"));
        }
        let u32_oku =
            |o: usize| u32::from_le_bytes([veri[o], veri[o + 1], veri[o + 2], veri[o + 3]]);
        let mut kasa_kimligi = [0u8; 16];
        kasa_kimligi.copy_from_slice(&veri[8..24]);
        let mut tuz = [0u8; 16];
        tuz.copy_from_slice(&veri[36..52]);
        let mut sifre_yuvasi = [0u8; YUVA_UZUNLUK];
        sifre_yuvasi.copy_from_slice(&veri[SABIT_UZUNLUK..KISA_UZUNLUK]);
        let kurtarma_yuvasi = kurtarma_var.then(|| {
            let mut y = [0u8; YUVA_UZUNLUK];
            y.copy_from_slice(&veri[KISA_UZUNLUK..UZUN_UZUNLUK]);
            y
        });
        Ok(Self {
            kasa_kimligi,
            kdf: KdfParametreleri {
                bellek_kib: u32_oku(24),
                tekrar: u32_oku(28),
                paralellik: u32_oku(32),
            },
            tuz,
            boyut_gizleme: ortak.bayraklar & BAYRAK_BOYUT_GIZLEME != 0,
            sifre_yuvasi,
            kurtarma_yuvasi,
        })
    }

    /// Kurtarma yuvası var mı?
    pub fn kurtarma_var(&self) -> bool {
        self.kurtarma_yuvasi.is_some()
    }

    /// Şifreyle ana anahtarı açar. Parametreler sınırlar dışındaysa Argon2id hiç çalışmaz.
    pub fn sifre_ile_ac(&self, sifre: &Sifre, sinirlar: &KdfSinirlari) -> Sonuc<AnaAnahtar> {
        let kek = kek_turet(sifre, &self.tuz, &self.kdf, sinirlar)?;
        ac(&kek, &self.sifre_yuvasi, &self.sifre_aad())
    }

    /// Kurtarma anahtarıyla ana anahtarı açar.
    pub fn kurtarma_ile_ac(&self, anahtar: &KurtarmaAnahtari) -> Sonuc<AnaAnahtar> {
        let yuva = self.kurtarma_yuvasi.as_ref().ok_or(Hata::YanlisSifre)?;
        ac(&anahtar.kek(&self.kasa_kimligi), yuva, &self.kurtarma_aad())
    }

    /// Yeni şifre ve (isteğe bağlı yeni) parametrelerle şifre yuvasını yeniden yazar.
    /// Tuz her seferinde yenilenir. Dosyalara ve kurtarma yuvasına dokunulmaz.
    pub fn sifre_degistir(
        &mut self,
        mk: &AnaAnahtar,
        yeni: &Sifre,
        kdf: KdfParametreleri,
        sinirlar: &KdfSinirlari,
    ) -> Sonuc<()> {
        kdf.denetle(sinirlar)?;
        self.kdf = kdf;
        self.tuz = rastgele::dizi()?;
        let kek = kek_turet(yeni, &self.tuz, &self.kdf, sinirlar)?;
        self.sifre_yuvasi = sar(&kek, mk, &self.sifre_aad())?;
        Ok(())
    }

    /// Kurtarma yuvasını ekler, yeniler (`Some`) ya da kaldırır (`None`).
    pub fn kurtarma_ayarla(
        &mut self,
        mk: &AnaAnahtar,
        anahtar: Option<&KurtarmaAnahtari>,
    ) -> Sonuc<()> {
        self.kurtarma_yuvasi = match anahtar {
            Some(k) => Some(sar(&k.kek(&self.kasa_kimligi), mk, &self.kurtarma_aad())?),
            None => None,
        };
        Ok(())
    }
}

#[cfg(test)]
mod testler {
    use super::*;

    fn yeni(kurtarma: Option<&KurtarmaAnahtari>) -> (KasaBasligi, AnaAnahtar) {
        KasaBasligi::olustur(
            &Sifre::yeni("doğru at pil zımba"),
            KdfParametreleri::EN_AZ,
            &KdfSinirlari::default(),
            false,
            kurtarma,
        )
        .unwrap()
    }

    #[test]
    fn olustur_ac_ve_uzunluklar() {
        let s = KdfSinirlari::default();
        let (b, mk) = yeni(None);
        let bayt = b.baytlar();
        assert_eq!(bayt.len(), KISA_UZUNLUK);
        assert_eq!(&bayt[..3], b"MKC");
        let b2 = KasaBasligi::ayristir(&bayt).unwrap();
        assert_eq!(b2, b);
        let mk2 = b2
            .sifre_ile_ac(&Sifre::yeni("doğru at pil zımba"), &s)
            .unwrap();
        assert_eq!(mk.baytlar(), mk2.baytlar());
        assert!(matches!(
            b2.sifre_ile_ac(&Sifre::yeni("yanlış"), &s),
            Err(Hata::YanlisSifre)
        ));
    }

    #[test]
    fn kurtarma_yuvasi_ve_sifre_degisimi_bagimsiz() {
        let s = KdfSinirlari::default();
        let ka = KurtarmaAnahtari::uret().unwrap();
        let (mut b, mk) = yeni(Some(&ka));
        assert_eq!(b.baytlar().len(), UZUN_UZUNLUK);
        assert_eq!(b.kurtarma_ile_ac(&ka).unwrap().baytlar(), mk.baytlar());
        // Şifre değişince kurtarma yuvası hâlâ açılır.
        b.sifre_degistir(&mk, &Sifre::yeni("yeni şifre"), KdfParametreleri::EN_AZ, &s)
            .unwrap();
        let b = KasaBasligi::ayristir(&b.baytlar()).unwrap();
        assert_eq!(b.kurtarma_ile_ac(&ka).unwrap().baytlar(), mk.baytlar());
        assert!(b
            .sifre_ile_ac(&Sifre::yeni("doğru at pil zımba"), &s)
            .is_err());
        assert!(b.sifre_ile_ac(&Sifre::yeni("yeni şifre"), &s).is_ok());
        // Başka bir kurtarma anahtarı açmaz.
        let baska = KurtarmaAnahtari::uret().unwrap();
        assert!(matches!(b.kurtarma_ile_ac(&baska), Err(Hata::YanlisSifre)));
    }

    #[test]
    fn kurtarma_ekle_kaldir_sifre_yuvasini_bozmaz() {
        let s = KdfSinirlari::default();
        let (mut b, mk) = yeni(None);
        let ka = KurtarmaAnahtari::uret().unwrap();
        b.kurtarma_ayarla(&mk, Some(&ka)).unwrap();
        let b2 = KasaBasligi::ayristir(&b.baytlar()).unwrap();
        assert!(b2
            .sifre_ile_ac(&Sifre::yeni("doğru at pil zımba"), &s)
            .is_ok());
        assert!(b2.kurtarma_ile_ac(&ka).is_ok());
        b.kurtarma_ayarla(&mk, None).unwrap();
        let b3 = KasaBasligi::ayristir(&b.baytlar()).unwrap();
        assert_eq!(b3.baytlar().len(), KISA_UZUNLUK);
        assert!(b3
            .sifre_ile_ac(&Sifre::yeni("doğru at pil zımba"), &s)
            .is_ok());
        assert!(b3.kurtarma_ile_ac(&ka).is_err());
    }

    #[test]
    fn her_sabit_bayti_bozmak_yuvayi_kapatir() {
        let s = KdfSinirlari::default();
        let (b, _) = yeni(None);
        let bayt = b.baytlar();
        // Parametre ve tuz baytları: tek bit değişince ya ayrıştırma ya açma başarısız olmalı.
        for i in [8usize, 20, 24, 27, 28, 32, 36, 51, 60, 111, 112, 140, 183] {
            let mut bozuk = bayt.clone();
            bozuk[i] ^= 0x01;
            let sonuc = KasaBasligi::ayristir(&bozuk)
                .and_then(|h| h.sifre_ile_ac(&Sifre::yeni("doğru at pil zımba"), &s));
            assert!(sonuc.is_err(), "bayt {i} bozulunca kasa açıldı");
        }
    }

    #[test]
    fn bellek_dusurme_saldirisi_reddedilir() {
        let s = KdfSinirlari::default();
        let (b, _) = yeni(None);
        let mut bayt = b.baytlar();
        bayt[24..28].copy_from_slice(&1024u32.to_le_bytes()); // 1 MiB
        let h = KasaBasligi::ayristir(&bayt).unwrap();
        assert!(matches!(
            h.sifre_ile_ac(&Sifre::yeni("doğru at pil zımba"), &s),
            Err(Hata::ZayifParametre)
        ));
        bayt[24..28].copy_from_slice(&u32::MAX.to_le_bytes());
        let h = KasaBasligi::ayristir(&bayt).unwrap();
        assert!(matches!(
            h.sifre_ile_ac(&Sifre::yeni("x"), &s),
            Err(Hata::AsiriParametre)
        ));
    }

    #[test]
    fn kesik_ve_uzun_baslik() {
        let (b, _) = yeni(None);
        let bayt = b.baytlar();
        assert!(matches!(
            KasaBasligi::ayristir(&bayt[..KISA_UZUNLUK - 1]),
            Err(Hata::Kesik)
        ));
        let mut uzun = bayt.clone();
        uzun.push(0);
        assert!(KasaBasligi::ayristir(&uzun).is_err());
        let mut bayrakli = bayt.clone();
        bayrakli[6] |= 1; // kurtarma var diyor ama yuva yok
        assert!(matches!(KasaBasligi::ayristir(&bayrakli), Err(Hata::Kesik)));
    }
}

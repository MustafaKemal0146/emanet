// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only

//! Anahtar hiyerarşisi (TASARIM.md §4.2–4.5).
//!
//! ```text
//! şifre (NFC, UTF-8) + tuz ── Argon2id ──▶ KEK ── yuvayı çöz ──▶ MK
//! MK ── HKDF ──▶ K_dosya, K_dizin, kök dizin kimliği
//! ```

use argon2::{Algorithm, Argon2, Params, Version};
use hkdf::Hkdf;
use sha2::Sha256;
use unicode_normalization::UnicodeNormalization;
use zeroize::{Zeroize, Zeroizing};

use crate::hata::{Hata, Sonuc};
use crate::kilitli::{self, AnahtarYuvasi};
use crate::nesne::NesneKimligi;
use crate::rastgele;

/// 32 baytlık gizli anahtar. Bellekten düşerken sıfırlanır; `Debug` içeriği göstermez.
/// Platform katmanı bir depo kaydetmişse kilitli bellekte durur (bkz. [`crate::kilitli`]).
pub struct Anahtar32(Ic);

enum Ic {
    Yigin(Box<Zeroizing<[u8; 32]>>),
    Kilitli(Box<dyn AnahtarYuvasi>),
}

impl Anahtar32 {
    /// Sıfırlanmış anahtar yeri: varsa kilitli bellekte, yoksa yığında.
    fn bos() -> Self {
        match kilitli::ayir() {
            Some(y) => Self(Ic::Kilitli(y)),
            None => Self(Ic::Yigin(Box::new(Zeroizing::new([0u8; 32])))),
        }
    }
    fn ic_mut(&mut self) -> &mut [u8; 32] {
        match &mut self.0 {
            Ic::Yigin(b) => b,
            Ic::Kilitli(y) => y.baytlar_mut(),
        }
    }
    /// Baytlardan anahtar. Verilen kopya sıfırlanır.
    pub fn yeni(b: [u8; 32]) -> Self {
        let mut a = Self::bos();
        a.ic_mut().copy_from_slice(&b);
        let mut b = b;
        b.zeroize();
        a
    }
    /// Rastgele anahtar.
    pub fn rastgele() -> Sonuc<Self> {
        let mut a = Self::bos();
        rastgele::doldur(&mut a.ic_mut()[..])?;
        Ok(a)
    }
    /// Ham baytlar. Yalnızca kripto yapı taşlarına verilmek içindir.
    pub fn baytlar(&self) -> &[u8; 32] {
        match &self.0 {
            Ic::Yigin(b) => b,
            Ic::Kilitli(y) => y.baytlar(),
        }
    }
    /// Anahtar kilitli bellekte mi?
    pub fn kilitli_mi(&self) -> bool {
        matches!(self.0, Ic::Kilitli(_))
    }
}

impl Clone for Anahtar32 {
    fn clone(&self) -> Self {
        let mut a = Self::bos();
        a.ic_mut().copy_from_slice(self.baytlar());
        a
    }
}

impl std::fmt::Debug for Anahtar32 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Anahtar32(<gizli>)")
    }
}

/// Ana anahtar (MK). Kurulumda rastgele üretilir.
pub type AnaAnahtar = Anahtar32;

/// Şifrenin Argon2id'ye verilecek baytları: Unicode NFC, UTF-8. Baş ve sondaki boşluklar
/// kırpılmaz. Bellekten düşerken sıfırlanır.
pub struct Sifre(Zeroizing<Vec<u8>>);

impl Sifre {
    /// Kullanıcının yazdığı metinden şifre. NFC'ye çevrilir (`ş` gibi harflerin farklı
    /// yazımları aynı baytları üretsin diye).
    pub fn yeni(metin: &str) -> Self {
        let mut nfc: String = metin.nfc().collect();
        let baytlar = Zeroizing::new(nfc.as_bytes().to_vec());
        nfc.zeroize();
        Self(baytlar)
    }
    /// Baytlar.
    pub fn baytlar(&self) -> &[u8] {
        &self.0
    }
    /// Boş mu?
    pub fn bos_mu(&self) -> bool {
        self.0.is_empty()
    }
}

impl std::fmt::Debug for Sifre {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Sifre(<gizli>)")
    }
}

/// Argon2id parametreleri. Kasa başlığında saklanır.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KdfParametreleri {
    /// Bellek, KiB.
    pub bellek_kib: u32,
    /// Tekrar sayısı.
    pub tekrar: u32,
    /// Paralellik (şerit sayısı).
    pub paralellik: u32,
}

/// Argon2id parametrelerinin kabul sınırları.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KdfSinirlari {
    /// En az bellek (KiB).
    pub en_az_bellek_kib: u32,
    /// En az tekrar.
    pub en_az_tekrar: u32,
    /// En çok bellek (KiB). Bellek tüketme saldırısına karşı.
    pub en_cok_bellek_kib: u32,
    /// En çok tekrar.
    pub en_cok_tekrar: u32,
    /// En çok paralellik.
    pub en_cok_paralellik: u32,
}

/// 128 MiB, KiB cinsinden.
pub const MIB_128: u32 = 128 * 1024;
/// 1 GiB, KiB cinsinden.
pub const GIB_1: u32 = 1024 * 1024;

impl Default for KdfSinirlari {
    /// TASARIM.md §4.3: alt sınır 128 MiB / 3 tekrar / 1 şerit. Seçim üst sınırı 1 GiB'tır;
    /// açarken 4 GiB'a kadar kabul edilir (daha güçlü bir bilgisayarda "korumayı artır"
    /// yapılmış olabilir), üstü bellek tüketme saldırısı sayılır.
    fn default() -> Self {
        Self {
            en_az_bellek_kib: MIB_128,
            en_az_tekrar: 3,
            en_cok_bellek_kib: 4 * GIB_1,
            en_cok_tekrar: 64,
            en_cok_paralellik: 16,
        }
    }
}

impl KdfParametreleri {
    /// Kabul edilen en düşük parametreler (128 MiB, 3, 1).
    pub const EN_AZ: Self = Self {
        bellek_kib: MIB_128,
        tekrar: 3,
        paralellik: 1,
    };

    /// Parametreleri sınırlara göre denetler.
    pub fn denetle(&self, s: &KdfSinirlari) -> Sonuc<()> {
        if self.bellek_kib < s.en_az_bellek_kib
            || self.tekrar < s.en_az_tekrar
            || self.paralellik < 1
        {
            return Err(Hata::ZayifParametre);
        }
        if self.bellek_kib > s.en_cok_bellek_kib
            || self.tekrar > s.en_cok_tekrar
            || self.paralellik > s.en_cok_paralellik
        {
            return Err(Hata::AsiriParametre);
        }
        // Argon2 kuralı: bellek en az 8 × paralellik KiB.
        if u64::from(self.bellek_kib) < 8 * u64::from(self.paralellik) {
            return Err(Hata::ZayifParametre);
        }
        Ok(())
    }
}

/// Argon2id ile şifreden 32 baytlık KEK türetir.
pub fn kek_turet(
    sifre: &Sifre,
    tuz: &[u8; 16],
    p: &KdfParametreleri,
    sinirlar: &KdfSinirlari,
) -> Sonuc<Anahtar32> {
    p.denetle(sinirlar)?;
    let params = Params::new(p.bellek_kib, p.tekrar, p.paralellik, Some(32))
        .map_err(|_| Hata::ZayifParametre)?;
    let argon = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
    let mut cikti = Anahtar32::bos();
    argon
        .hash_password_into(sifre.baytlar(), tuz, &mut cikti.ic_mut()[..])
        .map_err(|_| Hata::ZayifParametre)?;
    Ok(cikti)
}

/// HKDF-SHA-256: `ikm`, isteğe bağlı tuz ve parça parça `info` ile `cikti`yı doldurur.
pub fn hkdf(ikm: &[u8], tuz: Option<&[u8]>, info: &[&[u8]], cikti: &mut [u8]) {
    let hk = Hkdf::<Sha256>::new(tuz, ikm);
    // Çıktı uzunlukları sabit ve küçük (≤ 64 bayt); 255 × 32 sınırına hiç yaklaşılmaz.
    hk.expand_multi_info(info, cikti)
        .expect("HKDF çıktı uzunluğu sabit ve geçerli");
}

/// MK'den türeyen alt anahtarlar (kasa açık kaldıkça bellekte).
#[derive(Clone)]
pub struct AltAnahtarlar {
    /// Kasa kimliği.
    pub kasa_kimligi: [u8; 16],
    /// Dosya nesneleri için kök anahtar.
    pub k_dosya: Anahtar32,
    /// Dizin nesneleri için kök anahtar.
    pub k_dizin: Anahtar32,
    /// Kök dizinin nesne kimliği.
    pub kok_kimlik: NesneKimligi,
}

impl AltAnahtarlar {
    /// TASARIM.md §4.2 tablosundaki bağlam metinleriyle alt anahtarları türetir.
    pub fn turet(mk: &AnaAnahtar, kasa_kimligi: &[u8; 16]) -> Self {
        let mut k_dosya = Anahtar32::bos();
        hkdf(
            mk.baytlar(),
            None,
            &[b"emanet/v1/dosya", kasa_kimligi],
            &mut k_dosya.ic_mut()[..],
        );
        let mut k_dizin = Anahtar32::bos();
        hkdf(
            mk.baytlar(),
            None,
            &[b"emanet/v1/dizin", kasa_kimligi],
            &mut k_dizin.ic_mut()[..],
        );
        let mut kok = [0u8; 16];
        hkdf(
            mk.baytlar(),
            None,
            &[b"emanet/v1/kok", kasa_kimligi],
            &mut kok,
        );
        Self {
            kasa_kimligi: *kasa_kimligi,
            k_dosya,
            k_dizin,
            kok_kimlik: NesneKimligi(kok),
        }
    }
}

impl std::fmt::Debug for AltAnahtarlar {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("AltAnahtarlar(<gizli>)")
    }
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn nfc_ayni_baytlari_uretir() {
        // "ş" tek kod noktası (U+015F) ve "s" + birleşik çengel (U+0073 U+0327).
        let a = Sifre::yeni("ba\u{015F}");
        let b = Sifre::yeni("bas\u{0327}");
        assert_eq!(a.baytlar(), b.baytlar());
        // Boşluk kırpılmaz.
        assert_ne!(Sifre::yeni(" x").baytlar(), Sifre::yeni("x").baytlar());
    }

    #[test]
    fn parametre_sinirlari() {
        let s = KdfSinirlari::default();
        assert!(KdfParametreleri::EN_AZ.denetle(&s).is_ok());
        let mut p = KdfParametreleri::EN_AZ;
        p.bellek_kib -= 1;
        assert!(matches!(p.denetle(&s), Err(Hata::ZayifParametre)));
        let mut p = KdfParametreleri::EN_AZ;
        p.tekrar = 2;
        assert!(matches!(p.denetle(&s), Err(Hata::ZayifParametre)));
        let mut p = KdfParametreleri::EN_AZ;
        p.paralellik = 0;
        assert!(matches!(p.denetle(&s), Err(Hata::ZayifParametre)));
        let mut p = KdfParametreleri::EN_AZ;
        p.bellek_kib = 4 * GIB_1 + 1;
        assert!(matches!(p.denetle(&s), Err(Hata::AsiriParametre)));
        let mut p = KdfParametreleri::EN_AZ;
        p.tekrar = 65;
        assert!(matches!(p.denetle(&s), Err(Hata::AsiriParametre)));
    }

    #[test]
    fn alt_anahtarlar_kasa_kimligine_bagli() {
        let mk = Anahtar32::yeni([7u8; 32]);
        let a = AltAnahtarlar::turet(&mk, &[1u8; 16]);
        let b = AltAnahtarlar::turet(&mk, &[2u8; 16]);
        assert_ne!(a.k_dosya.baytlar(), b.k_dosya.baytlar());
        assert_ne!(a.k_dosya.baytlar(), a.k_dizin.baytlar());
        assert_ne!(a.kok_kimlik, b.kok_kimlik);
    }

    #[test]
    fn debug_gizli_degeri_gostermez() {
        let mk = Anahtar32::yeni([0xabu8; 32]);
        assert!(!format!("{mk:?}").contains("171"));
        assert!(!format!("{:?}", Sifre::yeni("parolam")).contains("parolam"));
    }
}

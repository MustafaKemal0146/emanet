// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only

//! Yanlış şifre kilidi (TASARIM.md §8).
//!
//! Art arda 5 yanlıştan sonra 5 dakika; bekleme bittikten sonraki ilk yanlışta 10, sonra
//! 20 dakika; sonrası ikiye katlanarak en çok 60 dakika (açık soru 2'deki öneri). Doğru
//! şifre sayacı sıfırlar. Saat geri alınırsa bekleme baştan başlar.
//!
//! **Dürüst sınır:** sayaç `kilit.dat` dosyasında şifresiz durur. Bu kilit yalnızca Emanet
//! programını kullanan birini yavaşlatır; dosyayı silen ya da başlığa kendi programıyla
//! saldıran birini durdurmaz. Asıl koruma Argon2id ve şifrenin gücüdür. Okunamayan (bozuk)
//! bir `kilit.dat` sıfır sayılır; bu dosya bir güvenlik sınırı olmadığı için kullanıcıyı
//! bozuk bir dosya yüzünden kilitlemeye değmez.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::hata::KasaSonuc;
use crate::yazim::{atomik_yaz, Kesici};

/// Kilit dosyasının adı.
pub const DOSYA: &str = "kilit.dat";
const SIHIRLI: &[u8; 4] = b"EKL\x01";
/// Beklemenin başladığı hata sayısı.
pub const ESIK: u32 = 5;
/// En uzun bekleme.
pub const EN_UZUN: Duration = Duration::from_secs(60 * 60);

/// Sayacın durumu.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct KilitDurumu {
    /// Art arda yanlış deneme sayısı.
    pub hata: u32,
    /// Son yanlış denemenin zamanı (Unix saniyesi).
    pub son_deneme: i64,
    /// Beklemenin bittiği zaman (Unix saniyesi); 0 ise bekleme yok.
    pub bitis: i64,
}

/// `hata` sayısındaki yanlıştan sonra beklenecek süre.
pub fn bekleme(hata: u32) -> Duration {
    if hata < ESIK {
        return Duration::ZERO;
    }
    let us = (hata - ESIK).min(16);
    let dk = 5u64.saturating_mul(1 << us).min(60);
    Duration::from_secs(dk * 60)
}

/// Şimdiki zaman (Unix saniyesi).
pub fn simdi() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

impl KilitDurumu {
    fn kodla(&self) -> [u8; 24] {
        let mut b = [0u8; 24];
        b[..4].copy_from_slice(SIHIRLI);
        b[4..8].copy_from_slice(&self.hata.to_le_bytes());
        b[8..16].copy_from_slice(&self.son_deneme.to_le_bytes());
        b[16..24].copy_from_slice(&self.bitis.to_le_bytes());
        b
    }

    fn coz(b: &[u8]) -> Option<Self> {
        if b.len() != 24 || &b[..4] != SIHIRLI {
            return None;
        }
        Some(Self {
            hata: u32::from_le_bytes(b[4..8].try_into().ok()?),
            son_deneme: i64::from_le_bytes(b[8..16].try_into().ok()?),
            bitis: i64::from_le_bytes(b[16..24].try_into().ok()?),
        })
    }

    /// `simdi` anında kalan bekleme. Saat son denemeden geriye gitmişse beklemeyi baştan
    /// başlatır (durum değişir; çağıran kaydetmelidir).
    pub fn kalan(&mut self, simdi: i64) -> Option<Duration> {
        if self.hata < ESIK {
            return None;
        }
        if simdi < self.son_deneme {
            // Saat geri alındı: bekleme şimdiden itibaren yeniden başlar.
            self.son_deneme = simdi;
            self.bitis = simdi + bekleme(self.hata).as_secs() as i64;
        }
        (simdi < self.bitis).then(|| Duration::from_secs((self.bitis - simdi) as u64))
    }

    /// Yanlış denemeyi kaydeder.
    pub fn hata_kaydet(&mut self, simdi: i64) {
        self.hata = self.hata.saturating_add(1);
        self.son_deneme = simdi;
        self.bitis = if self.hata >= ESIK {
            simdi + bekleme(self.hata).as_secs() as i64
        } else {
            0
        };
    }
}

/// `kilit.dat` dosyası.
pub struct Kilit {
    yol: PathBuf,
}

impl Kilit {
    /// Kasa klasöründeki kilit dosyası.
    pub fn yeni(kasa: &Path) -> Self {
        Self {
            yol: kasa.join(DOSYA),
        }
    }

    /// Durumu okur; dosya yoksa ya da bozuksa sıfır durum.
    pub fn oku(&self) -> KilitDurumu {
        std::fs::read(&self.yol)
            .ok()
            .and_then(|b| KilitDurumu::coz(&b))
            .unwrap_or_default()
    }

    /// Durumu atomik olarak yazar.
    pub fn yaz(&self, d: &KilitDurumu, kesici: &Kesici) -> KasaSonuc<()> {
        atomik_yaz(&self.yol, kesici, |w| Ok(w.write_all(&d.kodla())?))
    }

    /// Sayacı sıfırlar (dosyayı siler).
    pub fn sifirla(&self) -> KasaSonuc<()> {
        match std::fs::remove_file(&self.yol) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(e.into()),
        }
    }
}

#[cfg(test)]
mod testler {
    use super::*;

    const DK: i64 = 60;

    #[test]
    fn bekleme_tablosu() {
        assert_eq!(bekleme(4), Duration::ZERO);
        assert_eq!(bekleme(5).as_secs(), 5 * 60);
        assert_eq!(bekleme(6).as_secs(), 10 * 60);
        assert_eq!(bekleme(7).as_secs(), 20 * 60);
        assert_eq!(bekleme(8).as_secs(), 40 * 60);
        assert_eq!(bekleme(9).as_secs(), 60 * 60);
        assert_eq!(bekleme(1000).as_secs(), 60 * 60);
        assert_eq!(bekleme(u32::MAX).as_secs(), 60 * 60);
    }

    #[test]
    fn dort_hata_beklemesiz_besinci_bes_dakika() {
        let mut d = KilitDurumu::default();
        let t = 1_000_000;
        for i in 0..4 {
            d.hata_kaydet(t + i);
            assert_eq!(d.kalan(t + i), None);
        }
        d.hata_kaydet(t + 10);
        assert_eq!(d.kalan(t + 10), Some(Duration::from_secs(5 * 60)));
        assert_eq!(d.kalan(t + 10 + 5 * DK - 1), Some(Duration::from_secs(1)));
        assert_eq!(d.kalan(t + 10 + 5 * DK), None);
        // Bekleme bitti; bir sonraki yanlış 10 dakika.
        d.hata_kaydet(t + 10 + 5 * DK);
        assert_eq!(d.kalan(t + 10 + 5 * DK), Some(Duration::from_secs(10 * 60)));
    }

    #[test]
    fn saat_geri_alinirsa_bekleme_bastan() {
        let mut d = KilitDurumu::default();
        let t = 2_000_000;
        for _ in 0..5 {
            d.hata_kaydet(t);
        }
        // Saat bir gün geri alındı.
        let geri = t - 86_400;
        assert_eq!(d.kalan(geri), Some(Duration::from_secs(5 * 60)));
        assert_eq!(d.son_deneme, geri);
    }

    #[test]
    fn dosya_gidis_donus_ve_bozuk_dosya() {
        let tmp = tempfile::tempdir().unwrap();
        let k = Kilit::yeni(tmp.path());
        assert_eq!(k.oku(), KilitDurumu::default());
        let d = KilitDurumu {
            hata: 7,
            son_deneme: 5,
            bitis: 9,
        };
        k.yaz(&d, &Kesici::yok()).unwrap();
        assert_eq!(k.oku(), d);
        std::fs::write(tmp.path().join(DOSYA), b"bozuk").unwrap();
        assert_eq!(k.oku(), KilitDurumu::default());
        k.sifirla().unwrap();
        k.sifirla().unwrap();
        assert!(!tmp.path().join(DOSYA).exists());
    }
}

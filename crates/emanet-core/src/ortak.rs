// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only

//! Bütün nesnelerin başındaki 8 baytlık ortak başlık (TASARIM.md §5.1).
//!
//! | Ofset | Boyut | Alan |
//! |---|---|---|
//! | 0 | 3 | Sihirli baytlar `MKC` |
//! | 3 | 1 | Biçim sürümü `01` |
//! | 4 | 1 | Nesne türü |
//! | 5 | 1 | Algoritma takımı `01` |
//! | 6 | 2 | Bayraklar (küçük endian) |

use crate::hata::{Hata, Sonuc};

/// `MKC`: Mustafa Kemal Çıngıl'ın baş harfleri.
pub const SIHIRLI: [u8; 3] = *b"MKC";
/// Desteklenen tek biçim sürümü.
pub const BICIM_SURUMU: u8 = 1;
/// Algoritma takımı 1: Argon2id + XChaCha20-Poly1305 + HKDF-SHA-256 + SHA-256.
pub const TAKIM_1: u8 = 1;
/// Ortak başlığın uzunluğu.
pub const ORTAK_UZUNLUK: usize = 8;

/// Kasa başlığı türü.
pub const TUR_KASA: u8 = 1;
/// Dosya nesnesi türü.
pub const TUR_DOSYA: u8 = 2;
/// Dizin nesnesi türü.
pub const TUR_DIZIN: u8 = 3;

/// Çözülmüş ortak başlık.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OrtakBaslik {
    /// Nesne türü.
    pub tur: u8,
    /// Bayraklar.
    pub bayraklar: u16,
}

impl OrtakBaslik {
    /// 8 baytlık gösterim.
    pub fn baytlar(&self) -> [u8; ORTAK_UZUNLUK] {
        let b = self.bayraklar.to_le_bytes();
        [
            SIHIRLI[0],
            SIHIRLI[1],
            SIHIRLI[2],
            BICIM_SURUMU,
            self.tur,
            TAKIM_1,
            b[0],
            b[1],
        ]
    }

    /// Ortak başlığı ayrıştırır. Beklenen tür ve izin verilen bayrak maskesi denetlenir;
    /// tanınmayan her değerde açık bir hata verilir, tahmin yürütülmez.
    pub fn ayristir(veri: &[u8], beklenen_tur: u8, izinli_bayraklar: u16) -> Sonuc<Self> {
        if veri.len() < ORTAK_UZUNLUK {
            return Err(Hata::Kesik);
        }
        if veri[0..3] != SIHIRLI {
            return Err(Hata::SihirliBaytYanlis);
        }
        if veri[3] != BICIM_SURUMU {
            return Err(Hata::BilinmeyenSurum(veri[3]));
        }
        if veri[4] != beklenen_tur {
            return Err(Hata::BilinmeyenTur(veri[4]));
        }
        if veri[5] != TAKIM_1 {
            return Err(Hata::BilinmeyenTakim(veri[5]));
        }
        let bayraklar = u16::from_le_bytes([veri[6], veri[7]]);
        if bayraklar & !izinli_bayraklar != 0 {
            return Err(Hata::TanimsizBayrak);
        }
        Ok(Self {
            tur: veri[4],
            bayraklar,
        })
    }
}

/// Bir baytın hangi nesne türünü taşıdığına bakar (kurtarma taraması için).
pub fn tur_oku(veri: &[u8]) -> Sonuc<u8> {
    if veri.len() < ORTAK_UZUNLUK {
        return Err(Hata::Kesik);
    }
    if veri[0..3] != SIHIRLI {
        return Err(Hata::SihirliBaytYanlis);
    }
    Ok(veri[4])
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn gidis_donus() {
        let b = OrtakBaslik {
            tur: TUR_DOSYA,
            bayraklar: 0,
        };
        let bayt = b.baytlar();
        assert_eq!(&bayt, b"MKC\x01\x02\x01\x00\x00");
        assert_eq!(OrtakBaslik::ayristir(&bayt, TUR_DOSYA, 0).unwrap(), b);
    }

    #[test]
    fn hatali_alanlar() {
        let iyi = *b"MKC\x01\x02\x01\x00\x00";
        let mut b = iyi;
        b[0] = b'X';
        assert!(matches!(
            OrtakBaslik::ayristir(&b, 2, 0),
            Err(Hata::SihirliBaytYanlis)
        ));
        let mut b = iyi;
        b[3] = 2;
        assert!(matches!(
            OrtakBaslik::ayristir(&b, 2, 0),
            Err(Hata::BilinmeyenSurum(2))
        ));
        assert!(matches!(
            OrtakBaslik::ayristir(&iyi, 3, 0),
            Err(Hata::BilinmeyenTur(2))
        ));
        let mut b = iyi;
        b[5] = 9;
        assert!(matches!(
            OrtakBaslik::ayristir(&b, 2, 0),
            Err(Hata::BilinmeyenTakim(9))
        ));
        let mut b = iyi;
        b[6] = 1;
        assert!(matches!(
            OrtakBaslik::ayristir(&b, 2, 0),
            Err(Hata::TanimsizBayrak)
        ));
        assert!(matches!(
            OrtakBaslik::ayristir(&iyi[..7], 2, 0),
            Err(Hata::Kesik)
        ));
    }
}

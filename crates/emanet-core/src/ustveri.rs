// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only

//! Şifreli gövdenin içindeki üst veri ve dizin kayıtları (TASARIM.md §5.3–5.4).
//!
//! Gövde düz metni: `[üst veri uzunluğu: u32][üst veri][içerik][dolgu]`.
//!
//! Üst veri (sabit alanlı ikili kayıt, küçük endian):
//!
//! | Alan | Boyut |
//! |---|---|
//! | Kayıt sürümü (`01`) | 1 |
//! | Üst dizin kimliği (kök için sıfır) | 16 |
//! | İçerik boyutu (dolgu hariç) | 8 |
//! | Değiştirilme zamanı (UTC, Unix saniyesi) | 8 |
//! | Ad uzunluğu | 2 |
//! | Ad (UTF-8) | değişken |
//!
//! Dizin nesnesinin içeriği kayıt listesidir: `[kayıt sayısı: u32]` ve her kayıt için
//! `[tür: u8][kimlik: 16][başlık özeti: 32][boyut: u64][zaman: i64][ad uzunluğu: u16][ad]`.

use crate::hata::{Hata, Sonuc};
use crate::nesne::NesneKimligi;

/// Ad için üst sınır (bayt). exFAT'in 255 UTF-16 birimi sınırından bağımsızdır, çünkü
/// gerçek adlar USB'de değil şifreli dizin nesnesinde durur.
pub const EN_UZUN_AD: usize = 1024;
/// Üst veri için üst sınır.
pub const EN_BUYUK_USTVERI: u32 = 64 * 1024;
/// Bir dizindeki en fazla kayıt (bozuk ya da kötü niyetli girdide bellek koruması).
pub const EN_COK_KAYIT: u32 = 1_000_000;

/// Nesnenin üst verisi.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UstVeri {
    /// Kullanıcının gördüğü ad.
    pub ad: String,
    /// Bu nesneyi içeren dizinin kimliği (kök dizin için sıfır).
    pub ust_dizin: NesneKimligi,
    /// İçeriğin dolgusuz boyutu.
    pub boyut: u64,
    /// Değiştirilme zamanı (UTC, Unix saniyesi).
    pub degistirilme: i64,
}

struct Okuyucu<'a> {
    veri: &'a [u8],
    konum: usize,
}

impl<'a> Okuyucu<'a> {
    fn al(&mut self, n: usize) -> Sonuc<&'a [u8]> {
        let son = self.konum.checked_add(n).ok_or(Hata::BozukBicim("taşma"))?;
        if son > self.veri.len() {
            return Err(Hata::BozukBicim("kayıt beklenenden kısa"));
        }
        let p = &self.veri[self.konum..son];
        self.konum = son;
        Ok(p)
    }
    fn u8(&mut self) -> Sonuc<u8> {
        Ok(self.al(1)?[0])
    }
    fn u16(&mut self) -> Sonuc<u16> {
        let b = self.al(2)?;
        Ok(u16::from_le_bytes([b[0], b[1]]))
    }
    fn u32(&mut self) -> Sonuc<u32> {
        let b = self.al(4)?;
        Ok(u32::from_le_bytes(b.try_into().expect("4 bayt")))
    }
    fn u64(&mut self) -> Sonuc<u64> {
        let b = self.al(8)?;
        Ok(u64::from_le_bytes(b.try_into().expect("8 bayt")))
    }
    fn i64(&mut self) -> Sonuc<i64> {
        Ok(self.u64()? as i64)
    }
    fn kimlik(&mut self) -> Sonuc<NesneKimligi> {
        let mut k = [0u8; 16];
        k.copy_from_slice(self.al(16)?);
        Ok(NesneKimligi(k))
    }
    fn ad(&mut self) -> Sonuc<String> {
        let n = usize::from(self.u16()?);
        if n > EN_UZUN_AD {
            return Err(Hata::BozukBicim("ad çok uzun"));
        }
        String::from_utf8(self.al(n)?.to_vec()).map_err(|_| Hata::BozukBicim("ad UTF-8 değil"))
    }
    fn bitti_mi(&self) -> bool {
        self.konum == self.veri.len()
    }
}

fn ad_yaz(v: &mut Vec<u8>, ad: &str) -> Sonuc<()> {
    if ad.len() > EN_UZUN_AD {
        return Err(Hata::BozukBicim("ad çok uzun"));
    }
    v.extend_from_slice(&(ad.len() as u16).to_le_bytes());
    v.extend_from_slice(ad.as_bytes());
    Ok(())
}

impl UstVeri {
    /// İkili gösterim.
    pub fn kodla(&self) -> Sonuc<Vec<u8>> {
        let mut v = Vec::with_capacity(35 + self.ad.len());
        v.push(1);
        v.extend_from_slice(&self.ust_dizin.0);
        v.extend_from_slice(&self.boyut.to_le_bytes());
        v.extend_from_slice(&self.degistirilme.to_le_bytes());
        ad_yaz(&mut v, &self.ad)?;
        Ok(v)
    }

    /// İkili gösterimden çözer.
    pub fn coz(veri: &[u8]) -> Sonuc<Self> {
        let mut o = Okuyucu { veri, konum: 0 };
        if o.u8()? != 1 {
            return Err(Hata::BozukBicim("üst veri sürümü"));
        }
        let ust_dizin = o.kimlik()?;
        let boyut = o.u64()?;
        let degistirilme = o.i64()?;
        let ad = o.ad()?;
        if !o.bitti_mi() {
            return Err(Hata::BozukBicim("üst veride fazla bayt"));
        }
        Ok(Self {
            ad,
            ust_dizin,
            boyut,
            degistirilme,
        })
    }
}

/// Dizin kaydının türü.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KayitTuru {
    /// Dosya.
    Dosya,
    /// Alt dizin.
    Dizin,
}

/// Bir dizindeki tek kayıt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DizinKaydi {
    /// Tür.
    pub tur: KayitTuru,
    /// Kullanıcının gördüğü ad.
    pub ad: String,
    /// Nesne kimliği.
    pub kimlik: NesneKimligi,
    /// Nesnenin 107 baytlık başlığının SHA-256 özeti.
    pub baslik_ozeti: [u8; 32],
    /// Boyut (dizinler için 0).
    pub boyut: u64,
    /// Değiştirilme zamanı.
    pub degistirilme: i64,
}

/// Kayıt listesini kodlar.
pub fn kayitlari_kodla(kayitlar: &[DizinKaydi]) -> Sonuc<Vec<u8>> {
    let mut v = Vec::with_capacity(4 + kayitlar.len() * 80);
    let n = u32::try_from(kayitlar.len()).map_err(|_| Hata::CokBuyuk)?;
    if n > EN_COK_KAYIT {
        return Err(Hata::CokBuyuk);
    }
    v.extend_from_slice(&n.to_le_bytes());
    for k in kayitlar {
        v.push(match k.tur {
            KayitTuru::Dosya => 1,
            KayitTuru::Dizin => 2,
        });
        v.extend_from_slice(&k.kimlik.0);
        v.extend_from_slice(&k.baslik_ozeti);
        v.extend_from_slice(&k.boyut.to_le_bytes());
        v.extend_from_slice(&k.degistirilme.to_le_bytes());
        ad_yaz(&mut v, &k.ad)?;
    }
    Ok(v)
}

/// Kayıt listesini çözer.
pub fn kayitlari_coz(veri: &[u8]) -> Sonuc<Vec<DizinKaydi>> {
    let mut o = Okuyucu { veri, konum: 0 };
    let n = o.u32()?;
    if n > EN_COK_KAYIT {
        return Err(Hata::BozukBicim("çok fazla kayıt"));
    }
    // En küçük kayıt 67 bayttır; sayının veriyle tutarlı olduğunu baştan denetle.
    if (n as usize).saturating_mul(67) > veri.len() {
        return Err(Hata::BozukBicim("kayıt sayısı veriyle tutmuyor"));
    }
    let mut kayitlar = Vec::with_capacity(n as usize);
    for _ in 0..n {
        let tur = match o.u8()? {
            1 => KayitTuru::Dosya,
            2 => KayitTuru::Dizin,
            _ => return Err(Hata::BozukBicim("kayıt türü")),
        };
        let kimlik = o.kimlik()?;
        let mut baslik_ozeti = [0u8; 32];
        baslik_ozeti.copy_from_slice(o.al(32)?);
        let boyut = o.u64()?;
        let degistirilme = o.i64()?;
        let ad = o.ad()?;
        kayitlar.push(DizinKaydi {
            tur,
            ad,
            kimlik,
            baslik_ozeti,
            boyut,
            degistirilme,
        });
    }
    if !o.bitti_mi() {
        return Err(Hata::BozukBicim("dizinde fazla bayt"));
    }
    Ok(kayitlar)
}

#[cfg(test)]
mod testler {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn ustveri_gidis_donus() {
        let u = UstVeri {
            ad: "Çalışma Planı — İŞ (2026).pdf".into(),
            ust_dizin: NesneKimligi([3; 16]),
            boyut: 12345,
            degistirilme: -5,
        };
        assert_eq!(UstVeri::coz(&u.kodla().unwrap()).unwrap(), u);
    }

    #[test]
    fn bozuk_ustveri() {
        let u = UstVeri {
            ad: "a".into(),
            ust_dizin: NesneKimligi([0; 16]),
            boyut: 0,
            degistirilme: 0,
        };
        let k = u.kodla().unwrap();
        assert!(UstVeri::coz(&k[..k.len() - 1]).is_err());
        let mut fazla = k.clone();
        fazla.push(0);
        assert!(UstVeri::coz(&fazla).is_err());
        let mut surum = k.clone();
        surum[0] = 2;
        assert!(UstVeri::coz(&surum).is_err());
        let mut utf = k.clone();
        *utf.last_mut().unwrap() = 0xff;
        assert!(UstVeri::coz(&utf).is_err());
        assert!(UstVeri {
            ad: "x".repeat(EN_UZUN_AD + 1),
            ..u
        }
        .kodla()
        .is_err());
    }

    #[test]
    fn kayit_sayisi_yalan_soylerse() {
        let mut v = Vec::new();
        v.extend_from_slice(&u32::MAX.to_le_bytes());
        assert!(kayitlari_coz(&v).is_err());
        v.clear();
        v.extend_from_slice(&5u32.to_le_bytes());
        assert!(kayitlari_coz(&v).is_err());
    }

    fn kayit_strat() -> impl Strategy<Value = DizinKaydi> {
        (
            any::<bool>(),
            "\\PC{0,40}",
            any::<[u8; 16]>(),
            any::<[u8; 32]>(),
            any::<u64>(),
            any::<i64>(),
        )
            .prop_map(|(d, ad, k, o, b, z)| DizinKaydi {
                tur: if d {
                    KayitTuru::Dizin
                } else {
                    KayitTuru::Dosya
                },
                ad,
                kimlik: NesneKimligi(k),
                baslik_ozeti: o,
                boyut: b,
                degistirilme: z,
            })
    }

    proptest! {
        #[test]
        fn kayitlar_gidis_donus(kayitlar in proptest::collection::vec(kayit_strat(), 0..20)) {
            let k = kayitlari_kodla(&kayitlar).unwrap();
            prop_assert_eq!(kayitlari_coz(&k).unwrap(), kayitlar);
        }

        #[test]
        fn rastgele_girdi_cokertmez(v in proptest::collection::vec(any::<u8>(), 0..300)) {
            let _ = kayitlari_coz(&v);
            let _ = UstVeri::coz(&v);
        }
    }
}

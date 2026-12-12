// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only

//! Kurtarma anahtarı (TASARIM.md §4.6).
//!
//! 256 bit rastgele değer; Crockford base32 ile 52 karakter, 4'lü gruplar ve sonda
//! 4 karakterlik bir kontrol grubu: toplam 14 grup. Kontrol grubu yanlış yazımı yakalar.
//! Yüksek entropili olduğu için Argon2id gerekmez: `KEK_k = HKDF(anahtar, tuz = kasa
//! kimliği, info = "emanet/v1/kurtarma")`.

use sha2::{Digest, Sha256};
use zeroize::Zeroizing;

use crate::anahtar::{hkdf, Anahtar32};
use crate::base32;
use crate::hata::{Hata, Sonuc};

const VERI_KARAKTER: usize = 52;
const KONTROL_KARAKTER: usize = 4;

/// Kurtarma anahtarı.
#[derive(Clone)]
pub struct KurtarmaAnahtari(Anahtar32);

impl std::fmt::Debug for KurtarmaAnahtari {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("KurtarmaAnahtari(<gizli>)")
    }
}

fn kontrol(anahtar: &[u8; 32]) -> String {
    let ozet = Sha256::new()
        .chain_update(b"emanet/v1/kurtarma-kontrol")
        .chain_update(anahtar)
        .finalize();
    let mut k = base32::crockford_kodla(&ozet[..3]);
    k.truncate(KONTROL_KARAKTER);
    k
}

impl KurtarmaAnahtari {
    /// Yeni rastgele kurtarma anahtarı.
    pub fn uret() -> Sonuc<Self> {
        Ok(Self(Anahtar32::rastgele()?))
    }

    /// Baytlardan (testler ve sabit vektörler için).
    pub fn baytlardan(b: [u8; 32]) -> Self {
        Self(Anahtar32::yeni(b))
    }

    /// Kullanıcıya gösterilecek biçim: `XXXX-XXXX-…-KKKK` (14 grup).
    pub fn goster(&self) -> Zeroizing<String> {
        let mut duz = Zeroizing::new(base32::crockford_kodla(self.0.baytlar()));
        duz.push_str(&kontrol(self.0.baytlar()));
        let mut cikti = Zeroizing::new(String::with_capacity(70));
        for (i, c) in duz.chars().enumerate() {
            if i > 0 && i % 4 == 0 {
                cikti.push('-');
            }
            cikti.push(c);
        }
        cikti
    }

    /// Kullanıcının yazdığını ayrıştırır. Tire ve boşluklar yok sayılır, küçük harf kabul
    /// edilir, `I`/`L` → `1`, `O` → `0` okunur. Kontrol grubu tutmazsa hata verir.
    pub fn ayristir(metin: &str) -> Sonuc<Self> {
        let temiz: Zeroizing<String> = Zeroizing::new(
            metin
                .chars()
                .filter(|c| !c.is_whitespace() && *c != '-')
                .collect(),
        );
        if !temiz.is_ascii() {
            return Err(Hata::GecersizKurtarmaAnahtari("geçersiz karakter"));
        }
        if temiz.len() != VERI_KARAKTER + KONTROL_KARAKTER {
            return Err(Hata::GecersizKurtarmaAnahtari("uzunluk yanlış"));
        }
        let (veri, kontrol_grubu) = temiz.split_at(VERI_KARAKTER);
        let cozulmus = Zeroizing::new(
            base32::crockford_coz(veri)
                .ok_or(Hata::GecersizKurtarmaAnahtari("geçersiz karakter"))?,
        );
        if cozulmus.len() != 32 {
            return Err(Hata::GecersizKurtarmaAnahtari("uzunluk yanlış"));
        }
        let mut b = [0u8; 32];
        b.copy_from_slice(&cozulmus);
        let anahtar = Anahtar32::yeni(b);
        let beklenen = kontrol(anahtar.baytlar());
        let yazilan: Option<Vec<u8>> = kontrol_grubu.bytes().map(base32::crockford_deger).collect();
        let beklenen_d: Vec<u8> = beklenen
            .bytes()
            .map(|c| base32::crockford_deger(c).unwrap_or(255))
            .collect();
        match yazilan {
            Some(y) if y == beklenen_d => Ok(Self(anahtar)),
            Some(_) => Err(Hata::GecersizKurtarmaAnahtari("kontrol grubu tutmuyor")),
            None => Err(Hata::GecersizKurtarmaAnahtari("geçersiz karakter")),
        }
    }

    /// Kurtarma yuvasını açan `KEK_k`.
    pub fn kek(&self, kasa_kimligi: &[u8; 16]) -> Anahtar32 {
        let mut k = Zeroizing::new([0u8; 32]);
        hkdf(
            self.0.baytlar(),
            Some(kasa_kimligi),
            &[b"emanet/v1/kurtarma"],
            &mut k[..],
        );
        Anahtar32::yeni(*k)
    }

    /// Gösterilen biçimdeki gruplar (doğrulama sorusu için).
    pub fn gruplar(&self) -> Vec<String> {
        self.goster().split('-').map(str::to_owned).collect()
    }
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn gidis_donus_ve_bicim() {
        let k = KurtarmaAnahtari::uret().unwrap();
        let g = k.goster();
        assert_eq!(g.len(), 14 * 4 + 13);
        assert_eq!(g.split('-').count(), 14);
        let k2 = KurtarmaAnahtari::ayristir(&g).unwrap();
        assert_eq!(k.0.baytlar(), k2.0.baytlar());
        // Küçük harf, boşluk, ayraçsız yazım.
        let gevsek = g.to_lowercase().replace('-', " ");
        assert!(KurtarmaAnahtari::ayristir(&gevsek).is_ok());
    }

    #[test]
    fn karistirilabilir_harfler() {
        let k = KurtarmaAnahtari::baytlardan([0u8; 32]);
        let g = k.goster().to_string();
        // Hep sıfır anahtar 0'larla başlar; 0 yerine O yazılsa da okunur.
        let o_ile = g.replacen('0', "O", 3);
        assert!(KurtarmaAnahtari::ayristir(&o_ile).is_ok());
    }

    #[test]
    fn yanlis_yazim_yakalanir() {
        let k = KurtarmaAnahtari::uret().unwrap();
        let g = k.goster().to_string();
        let mut karakterler: Vec<char> = g.chars().collect();
        // İlk karakteri başka bir geçerli karakterle değiştir.
        karakterler[0] = if karakterler[0] == 'A' { 'B' } else { 'A' };
        let bozuk: String = karakterler.into_iter().collect();
        assert!(matches!(
            KurtarmaAnahtari::ayristir(&bozuk),
            Err(Hata::GecersizKurtarmaAnahtari(_))
        ));
        assert!(KurtarmaAnahtari::ayristir(&g[..g.len() - 1]).is_err());
        assert!(KurtarmaAnahtari::ayristir("ş").is_err());
        assert!(KurtarmaAnahtari::ayristir("").is_err());
    }

    #[test]
    fn kek_kasaya_bagli() {
        let k = KurtarmaAnahtari::baytlardan([9u8; 32]);
        assert_ne!(k.kek(&[1; 16]).baytlar(), k.kek(&[2; 16]).baytlar());
    }
}

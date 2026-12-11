// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only

//! Argon2id parametre ölçümü (TASARIM.md §4.3): kurulumda o bilgisayarda bir denemenin
//! yaklaşık hedef süreye (varsayılan 1 saniye) denk geldiği parametreler seçilir.
//!
//! **Belgeden sapma:** belge paralelliği çekirdek sayısına göre 1–4 arası öneriyor. Kullanılan
//! RustCrypto `argon2` sürümü şeritleri sırayla işler; p>1 burada hız kazandırmaz, yalnızca
//! saldırganın paralel donanımına göre dengeyi değiştirir. Bu yüzden p=1 seçilir.

use std::time::{Duration, Instant};

use emanet_core::anahtar::{kek_turet, GIB_1, MIB_128};
use emanet_core::{KdfParametreleri, KdfSinirlari, Sifre};

use crate::hata::KasaSonuc;

/// Varsayılan hedef süre.
pub const HEDEF: Duration = Duration::from_secs(1);
/// Seçimde en çok tekrar sayısı.
pub const EN_COK_TEKRAR: u32 = 10;

/// Bu bilgisayarda ölçüm yapar ve parametreleri seçer.
pub fn olc(hedef: Duration) -> KasaSonuc<KdfParametreleri> {
    let sifre = Sifre::yeni("emanet ölçüm");
    let tuz = [0x5au8; 16];
    let p = KdfParametreleri::EN_AZ;
    let bas = Instant::now();
    kek_turet(&sifre, &tuz, &p, &KdfSinirlari::default())?;
    Ok(olcumden(bas.elapsed(), hedef))
}

/// En düşük parametrelerle ölçülen süreden hedef süreye ölçekler. Süre bellek × tekrarla
/// yaklaşık doğrusal büyür: önce bellek (128 MiB–1 GiB) artırılır, tavana varılırsa tekrar.
pub fn olcumden(en_az_sure: Duration, hedef: Duration) -> KdfParametreleri {
    let en_az = KdfParametreleri::EN_AZ;
    let oran = hedef.as_secs_f64() / en_az_sure.as_secs_f64().max(0.001);
    let bellek = (f64::from(MIB_128) * oran).clamp(f64::from(MIB_128), f64::from(GIB_1));
    // 1 MiB katına yuvarla.
    let bellek_kib = ((bellek as u32) / 1024 * 1024).max(MIB_128);
    let kalan = oran * f64::from(MIB_128) / f64::from(bellek_kib);
    let tekrar =
        ((f64::from(en_az.tekrar) * kalan).floor() as u32).clamp(en_az.tekrar, EN_COK_TEKRAR);
    KdfParametreleri {
        bellek_kib,
        tekrar,
        paralellik: 1,
    }
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn olcekleme() {
        let ms = Duration::from_millis;
        // Yavaş bilgisayar: en düşük parametreler.
        assert_eq!(olcumden(ms(2000), HEDEF), KdfParametreleri::EN_AZ);
        // 250 ms: belleği 4 katına çıkar.
        let p = olcumden(ms(250), HEDEF);
        assert_eq!((p.bellek_kib, p.tekrar), (4 * MIB_128, 3));
        // Çok hızlı: bellek 1 GiB'de durur, tekrar artar ama 10'u geçmez.
        let p = olcumden(ms(50), HEDEF);
        assert_eq!(p.bellek_kib, GIB_1);
        assert_eq!(p.tekrar, 7);
        let p = olcumden(ms(1), HEDEF);
        assert_eq!((p.bellek_kib, p.tekrar), (GIB_1, EN_COK_TEKRAR));
        assert!(p.denetle(&KdfSinirlari::default()).is_ok());
    }
}

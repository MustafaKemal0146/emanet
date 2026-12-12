// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only

//! Şifresi çözülmüş üst veri ve dizin kaydı ayrıştırıcıları. Kimlik doğrulamasından sonra
//! çalıştıkları için asıl tehdit kasayı kendisi yazan saldırgan değil, hatalı bir sürümün
//! yazdığı veridir; yine de panik, aşırı bellek ve gidiş-dönüş hatası olmamalı.
#![no_main]

use emanet_core::ustveri::{kayitlari_coz, kayitlari_kodla, UstVeri};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|veri: &[u8]| {
    if let Ok(u) = UstVeri::coz(veri) {
        let k = u.kodla().expect("çözülen üst veri kodlanamadı");
        assert_eq!(UstVeri::coz(&k).expect("kodlanan üst veri çözülemedi"), u);
    }
    if let Ok(kayitlar) = kayitlari_coz(veri) {
        let k = kayitlari_kodla(&kayitlar).expect("çözülen kayıtlar kodlanamadı");
        assert_eq!(
            kayitlari_coz(&k).expect("kodlanan kayıtlar çözülemedi"),
            kayitlar
        );
    }
});

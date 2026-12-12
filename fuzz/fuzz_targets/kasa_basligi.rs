// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only

//! `kasa.emanet` başlık ayrıştırıcısı: rastgele baytlar paniğe yol açmamalı; ayrıştırılan
//! her başlık baytlarına geri yazılıp yeniden ayrıştırıldığında aynı çıkmalı.
#![no_main]

use emanet_core::kasa_basligi::KasaBasligi;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|veri: &[u8]| {
    if let Ok(b) = KasaBasligi::ayristir(veri) {
        let geri = b.baytlar();
        let tekrar = KasaBasligi::ayristir(&geri).expect("yazılan başlık ayrıştırılamadı");
        assert!(tekrar == b, "gidiş-dönüş tutmadı");
        let _ = b.kurtarma_var();
    }
});

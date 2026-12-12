// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only

//! Kurtarma anahtarı metni ve base32 çözücüler: kullanıcının yazdığı metin her biçimde
//! gelebilir. Panik olmamalı; kabul edilen anahtar gösterildiği metinden aynen geri okunmalı.
#![no_main]

use emanet_core::base32;
use emanet_core::kurtarma::KurtarmaAnahtari;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|veri: &[u8]| {
    let Ok(metin) = std::str::from_utf8(veri) else {
        return;
    };
    if let Ok(a) = KurtarmaAnahtari::ayristir(metin) {
        let g = a.goster();
        let b = KurtarmaAnahtari::ayristir(&g).expect("gösterilen anahtar okunamadı");
        assert_eq!(*b.goster(), *g);
    }
    if let Some(b) = base32::rfc4648_coz(metin) {
        assert_eq!(base32::rfc4648_coz(&base32::rfc4648_kodla(&b)), Some(b));
    }
    if let Some(b) = base32::crockford_coz(metin) {
        assert_eq!(base32::crockford_coz(&base32::crockford_kodla(&b)), Some(b));
    }
});

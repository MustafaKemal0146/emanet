// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only

//! `.mkc` nesnesi okuyucusu ham baytlarla: başlık ayrıştırma, bağlılık denetimi ve parça
//! sınırları. Rastgele girdi hiçbir zaman açılmamalı ve paniğe yol açmamalı.
#![no_main]

use emanet_core::anahtar::{AltAnahtarlar, Anahtar32};
use emanet_core::nesne::{NesneBasligi, NesneOkuyucu, NesneTuru};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|veri: &[u8]| {
    let mk = Anahtar32::yeni([7; 32]);
    let alt = AltAnahtarlar::turet(&mk, &[9; 16]);
    for tur in [NesneTuru::Dosya, NesneTuru::Dizin] {
        let _ = NesneBasligi::ayristir(veri, tur);
        if let Ok(o) = NesneOkuyucu::ac(veri, &alt, tur, None) {
            // Doğru anahtarla üretilmemiş bir nesne açılamaz.
            let _ = o.hepsini_oku();
            panic!("rastgele girdi bir nesne olarak açıldı");
        }
    }
});

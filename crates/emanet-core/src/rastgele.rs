// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only

//! İşletim sisteminin rastgele sayı kaynağı (Linux `getrandom`, Windows `BCryptGenRandom`).
//! Kendi rastgele sayı üretecimiz yoktur.

use crate::hata::{Hata, Sonuc};

/// Tamponu işletim sisteminden gelen rastgele baytlarla doldurur.
pub fn doldur(tampon: &mut [u8]) -> Sonuc<()> {
    getrandom::getrandom(tampon).map_err(|_| Hata::Rastgele)
}

/// `N` baytlık rastgele dizi.
pub fn dizi<const N: usize>() -> Sonuc<[u8; N]> {
    let mut d = [0u8; N];
    doldur(&mut d)?;
    Ok(d)
}

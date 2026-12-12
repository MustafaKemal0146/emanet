// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only

//! Emanet kasa katmanı: kasa klasörü, dizin ağacı, atomik yazma, yanlış şifre kilidi,
//! onarım ve anahtar yenileme. Kriptografi `emanet-core`'dadır; bu katman yalnızca onu
//! kullanır. Arayüz (Tauri) ve komut satırı bu katmanın üstünde durur.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod ad;
pub mod hata;
pub mod kasa;
pub mod kilit;
pub mod olcum;
pub mod onarim;
pub mod yazim;
pub mod yenileme;

pub use emanet_core::{KayitTuru, KdfParametreleri, KurtarmaAnahtari, Sifre};
pub use hata::{KasaHatasi, KasaSonuc};
pub use kasa::{bekleme_suresi, kasa_var_mi, AcilisRaporu, Ayarlar, Girdi, Kasa, Kurulum};
pub use onarim::OnarimRaporu;

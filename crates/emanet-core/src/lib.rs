// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only

//! # emanet-core
//!
//! Emanet'in kripto çekirdeği. Dosya sistemini, USB'yi ya da arayüzü bilmez; yalnızca
//! bayt dizileri ve `Read`/`Write` arayüzleriyle çalışır. Biçimin tanımı
//! `docs/TASARIM.md` belgesindedir; bu crate o belgenin 4. ve 5. bölümlerini uygular.
//!
//! Kriptografik yapı taşları burada yazılmaz: XChaCha20-Poly1305, Argon2id, HKDF ve
//! SHA-256 RustCrypto kütüphanelerinden gelir. Bu crate onları belgedeki sırayla birleştirir.

#![forbid(unsafe_code)]

pub mod anahtar;
pub mod base32;
pub mod dolgu;
pub mod hata;
pub mod kasa_basligi;
pub mod kilitli;
pub mod kurtarma;
pub mod nesne;
pub mod ortak;
pub mod rastgele;
pub mod sifre_gucu;
pub mod ustveri;

pub use anahtar::{AltAnahtarlar, AnaAnahtar, KdfParametreleri, KdfSinirlari, Sifre};
pub use hata::{Hata, Sonuc};
pub use kasa_basligi::KasaBasligi;
pub use kurtarma::KurtarmaAnahtari;
pub use nesne::{NesneBasligi, NesneErisim, NesneKimligi, NesneOkuyucu, NesneTuru, NesneYazici};
pub use ustveri::{DizinKaydi, KayitTuru, UstVeri};

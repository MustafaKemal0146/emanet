// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only

//! Anahtarların kilitli bellekte tutulması için soyutlama (TASARIM.md §10.1).
//!
//! Çekirdek işletim sistemini bilmez ve `unsafe` içermez. Program başında platform katmanı
//! (`emanet-platform`) bir [`AnahtarDeposu`] kaydeder; ondan sonra üretilen her [`Anahtar32`]
//! takas alanına yazılmayan ve döküme girmeyen sayfalarda durur. Kayıt yoksa ya da depo dolmuşsa
//! anahtar sıradan yığında tutulur; davranış aynıdır, yalnızca koruma zayıflar.
//!
//! [`Anahtar32`]: crate::anahtar::Anahtar32

use std::sync::OnceLock;

/// Kilitli bellekte 32 baytlık bir yer. Uygulayan, bırakılırken (`Drop`) içeriği sıfırlamakla
/// yükümlüdür.
pub trait AnahtarYuvasi: Send + Sync {
    /// İçerik.
    fn baytlar(&self) -> &[u8; 32];
    /// Yazılabilir içerik.
    fn baytlar_mut(&mut self) -> &mut [u8; 32];
}

/// Kilitli bellekten yer ayıran depo.
pub trait AnahtarDeposu: Send + Sync {
    /// Sıfırlanmış yeni bir yer; depo doluysa `None`.
    fn ayir(&self) -> Option<Box<dyn AnahtarYuvasi>>;
}

static DEPO: OnceLock<&'static dyn AnahtarDeposu> = OnceLock::new();

/// Depoyu kaydeder. Yalnızca bir kez yapılabilir; ikinci çağrı `false` döndürür.
/// Kayıttan önce üretilmiş anahtarlar yığında kalır, o yüzden program başında çağrılmalıdır.
pub fn depo_ayarla(depo: &'static dyn AnahtarDeposu) -> bool {
    DEPO.set(depo).is_ok()
}

/// Bir depo kayıtlı mı?
pub fn depo_var_mi() -> bool {
    DEPO.get().is_some()
}

pub(crate) fn ayir() -> Option<Box<dyn AnahtarYuvasi>> {
    DEPO.get()?.ayir()
}

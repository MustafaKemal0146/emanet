// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only

//! Kasa katmanının hata türleri. Arayüz bu türlere göre kendi Türkçe iletisini seçer;
//! kullanıcıya çiğ hata metni gösterilmez.

use std::io;
use std::time::Duration;

use emanet_core::Hata;

/// Kasa işlemlerinin sonucu.
pub type KasaSonuc<T> = Result<T, KasaHatasi>;

/// Kasa hataları.
#[derive(Debug, thiserror::Error)]
pub enum KasaHatasi {
    /// Şifre ya da kurtarma anahtarı yanlış.
    #[error("şifre yanlış")]
    YanlisSifre,
    /// Çok fazla yanlış denemeden sonra bekleme süresi dolmadı.
    #[error("çok fazla yanlış deneme; {} saniye sonra yeniden dene", kalan.as_secs())]
    Kilitli {
        /// Kalan bekleme süresi.
        kalan: Duration,
    },
    /// Belirtilen klasörde kasa yok.
    #[error("bu klasörde kasa bulunamadı")]
    KasaYok,
    /// Belirtilen klasörde zaten bir kasa var.
    #[error("bu klasörde zaten bir kasa var")]
    KasaZatenVar,
    /// Kasa içinde yol bulunamadı.
    #[error("bulunamadı: {0}")]
    Bulunamadi(String),
    /// Aynı adla bir kayıt zaten var.
    #[error("bu adla bir kayıt zaten var: {0}")]
    ZatenVar(String),
    /// Yol bir klasör değil.
    #[error("klasör değil: {0}")]
    KlasorDegil(String),
    /// Yol bir dosya değil.
    #[error("dosya değil: {0}")]
    DosyaDegil(String),
    /// Klasör boş değil.
    #[error("klasör boş değil: {0}")]
    KlasorBosDegil(String),
    /// Geçersiz ad.
    #[error("geçersiz ad: {0}")]
    GecersizAd(&'static str),
    /// Geçersiz işlem (örneğin klasörü kendi içine taşımak).
    #[error("geçersiz işlem: {0}")]
    GecersizIslem(&'static str),
    /// Nesne doğrulanamadı ya da dizin kaydıyla tutmuyor.
    #[error("bozuk ya da değiştirilmiş: {0}")]
    Bozuk(String),
    /// Yarım kalmış "anahtarı yenile" işlemi var.
    #[error("yarım kalmış bir anahtar yenileme işlemi var; önce onu tamamla")]
    YenilemeYarim,
    /// Kasada sahipsiz nesneler var; işlemden önce onarım gerekli.
    #[error("kasada sahipsiz nesneler var; önce onarım yap")]
    OnarimGerekli,
    /// Diskte yer kalmadı.
    #[error("diskte yer kalmadı")]
    YerKalmadi,
    /// Çekirdek hatası (biçim, sürüm, doğrulama).
    #[error(transparent)]
    Cekirdek(Hata),
    /// Giriş/çıkış hatası.
    #[error("giriş/çıkış hatası: {0}")]
    Gc(io::Error),
}

fn io_donustur(e: io::Error) -> KasaHatasi {
    if e.kind() == io::ErrorKind::StorageFull {
        KasaHatasi::YerKalmadi
    } else {
        KasaHatasi::Gc(e)
    }
}

impl From<io::Error> for KasaHatasi {
    fn from(e: io::Error) -> Self {
        io_donustur(e)
    }
}

impl From<Hata> for KasaHatasi {
    fn from(h: Hata) -> Self {
        match h {
            Hata::YanlisSifre => KasaHatasi::YanlisSifre,
            Hata::Gc(e) => io_donustur(e),
            diger => KasaHatasi::Cekirdek(diger),
        }
    }
}

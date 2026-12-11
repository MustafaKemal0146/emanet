// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only

//! Çekirdeğin hata türleri. Her hata ayrı bir durumdur; arayüz kullanıcıya çiğ metin
//! göstermek yerine bu türlere göre kendi iletisini seçer.

use std::io;

/// Çekirdek işlemlerinin sonucu.
pub type Sonuc<T> = Result<T, Hata>;

/// Çekirdek hataları. Hata metinleri dosya adı, şifre ya da anahtar içermez.
#[derive(Debug, thiserror::Error)]
pub enum Hata {
    /// Şifre ya da kurtarma anahtarı yuvayı açmadı.
    #[error("şifre yanlış")]
    YanlisSifre,
    /// Kurtarma anahtarı biçimi ya da kontrol grubu tutmuyor.
    #[error("kurtarma anahtarı geçersiz: {0}")]
    GecersizKurtarmaAnahtari(&'static str),
    /// Dosya `MKC` sihirli baytlarıyla başlamıyor.
    #[error("bu bir Emanet dosyası değil")]
    SihirliBaytYanlis,
    /// Tanınmayan biçim sürümü.
    #[error("bilinmeyen biçim sürümü: {0}")]
    BilinmeyenSurum(u8),
    /// Tanınmayan nesne türü ya da beklenenden farklı tür.
    #[error("beklenmeyen nesne türü: {0}")]
    BilinmeyenTur(u8),
    /// Tanınmayan algoritma takımı.
    #[error("bilinmeyen algoritma takımı: {0}")]
    BilinmeyenTakim(u8),
    /// Tanımsız bayrak biti açık.
    #[error("tanımsız bayrak biti")]
    TanimsizBayrak,
    /// Argon2id parametreleri güvenli alt sınırın altında.
    #[error("anahtar türetme parametreleri güvensiz derecede düşük")]
    ZayifParametre,
    /// Argon2id parametreleri makul üst sınırın üstünde (bellek tüketme koruması).
    #[error("anahtar türetme parametreleri makul sınırın üstünde")]
    AsiriParametre,
    /// Veri doğrulanamadı: değiştirilmiş, bozulmuş ya da yanlış anahtar.
    #[error("veri doğrulanamadı (bozuk ya da değiştirilmiş)")]
    Dogrulanamadi,
    /// Dosya beklenenden kısa (sondan kesilmiş).
    #[error("dosya eksik (kesilmiş)")]
    Kesik,
    /// Biçim içinde tutarsız bir alan.
    #[error("bozuk biçim: {0}")]
    BozukBicim(&'static str),
    /// Nesne kimliği beklenenle aynı değil (başka bir dosya yerine konmuş).
    #[error("nesne kimliği tutmuyor")]
    KimlikTutmuyor,
    /// Dosya biçimin izin verdiğinden büyük.
    #[error("dosya çok büyük")]
    CokBuyuk,
    /// İşletim sisteminin rastgele sayı kaynağı çalışmadı.
    #[error("rastgele sayı üretilemedi")]
    Rastgele,
    /// Giriş/çıkış hatası.
    #[error("giriş/çıkış hatası: {0}")]
    Gc(#[from] io::Error),
}

impl From<Hata> for io::Error {
    fn from(h: Hata) -> Self {
        match h {
            Hata::Gc(e) => e,
            Hata::Kesik => io::Error::new(io::ErrorKind::UnexpectedEof, h),
            diger => io::Error::new(io::ErrorKind::InvalidData, diger),
        }
    }
}

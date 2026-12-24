// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only

//! Arayüze giden hata biçimi: sabit bir kod (arayüz buna göre davranır) ve okunur bir ileti.

use emanet_vault::KasaHatasi;
use serde::Serialize;

/// Arayüze dönen hata.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct UygulamaHatasi {
    /// Sabit kod: `yanlis_sifre`, `kilitli`, `kasa_yok`, `kasa_var`, `acik_degil`,
    /// `bulunamadi`, `zaten_var`, `gecersiz_ad`, `gecersiz`, `bozuk`, `yer_yok`,
    /// `onarim_gerekli`, `yenileme_yarim`, `buyuk`, `dogrulama` (USB'ye kopyalanan program
    /// SHA-256 denetiminden geçmedi), `desteklenmiyor` (küçük resmi ya da oynatması olmayan
    /// tür), `jeton` (medya kapatılmış), `iptal`, `gc`, `diger`.
    pub kod: &'static str,
    /// Türkçe ileti.
    pub mesaj: String,
    /// `kilitli` ise kalan bekleme (saniye).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kalan_sn: Option<u64>,
}

/// Sonuç kısaltması.
pub type Sonuc<T> = Result<T, UygulamaHatasi>;

impl UygulamaHatasi {
    /// Yeni hata.
    pub fn yeni(kod: &'static str, mesaj: impl Into<String>) -> Self {
        Self {
            kod,
            mesaj: mesaj.into(),
            kalan_sn: None,
        }
    }

    /// Kasa açık değilken çağrılan komut.
    pub fn acik_degil() -> Self {
        Self::yeni("acik_degil", "kasa kilitli; önce şifreyle aç")
    }
}

impl From<KasaHatasi> for UygulamaHatasi {
    fn from(h: KasaHatasi) -> Self {
        let mesaj = h.to_string();
        let (kod, kalan_sn) = match &h {
            KasaHatasi::YanlisSifre => ("yanlis_sifre", None),
            KasaHatasi::Kilitli { kalan } => ("kilitli", Some(kalan.as_secs().max(1))),
            KasaHatasi::KasaYok => ("kasa_yok", None),
            KasaHatasi::KasaZatenVar => ("kasa_var", None),
            KasaHatasi::Bulunamadi(_) => ("bulunamadi", None),
            KasaHatasi::ZatenVar(_) => ("zaten_var", None),
            KasaHatasi::GecersizAd(_) => ("gecersiz_ad", None),
            KasaHatasi::KlasorDegil(_)
            | KasaHatasi::DosyaDegil(_)
            | KasaHatasi::KlasorBosDegil(_)
            | KasaHatasi::GecersizIslem(_) => ("gecersiz", None),
            KasaHatasi::Bozuk(_) => ("bozuk", None),
            KasaHatasi::YenilemeYarim => ("yenileme_yarim", None),
            KasaHatasi::OnarimGerekli => ("onarim_gerekli", None),
            KasaHatasi::YerKalmadi => ("yer_yok", None),
            KasaHatasi::Cekirdek(_) => ("bozuk", None),
            KasaHatasi::Gc(_) => ("gc", None),
        };
        Self {
            kod,
            mesaj,
            kalan_sn,
        }
    }
}

impl From<std::io::Error> for UygulamaHatasi {
    fn from(e: std::io::Error) -> Self {
        if e.kind() == std::io::ErrorKind::StorageFull {
            return Self::yeni("yer_yok", "diskte yer kalmadı");
        }
        if e.kind() == std::io::ErrorKind::InvalidData {
            // USB kurulumunda SHA-256 doğrulaması tutmadı; ileti kullanıcıya olduğu gibi gösterilir.
            return Self::yeni("dogrulama", e.to_string());
        }
        Self::yeni("gc", format!("giriş/çıkış hatası: {e}"))
    }
}

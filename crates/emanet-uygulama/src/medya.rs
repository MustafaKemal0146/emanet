// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only

//! Ses ve video oynatma: açık dosyaların jeton kaydı, parça okuma ve `emanet-medya`
//! protokolünün HTTP yanıtları.
//!
//! Dosya bir kez kasa kilidi altında açılır, sonra kasadan bağımsız okunur: uzun bir ekleme
//! sürerken video takılmaz. Her okuyucu nesnesinin anahtarını taşıdığı için kasa kilitlenince
//! hepsi [`MedyaKaydi::temizle`] ile bırakılır; bu çağrı döndüğünde hiçbir okuyucu kalmamıştır.

use std::collections::HashMap;
use std::fs::File;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

use emanet_core::nesne::PARCA;
use emanet_core::NesneErisim;
use serde::Serialize;

use crate::hata::{Sonuc, UygulamaHatasi};

/// Tek seferde okunabilecek en çok bayt ([`MedyaKaydi::oku`] ve tek bir 206 yanıtı).
pub const EN_COK_OKUMA: u64 = 4 * 1024 * 1024;
/// `Range` başlığı olmadan istenen dosya bundan büyükse yanıt verilmez (yanıt bellekte kurulur).
const TAM_YANIT_SINIRI: u64 = crate::ONIZLEME_SINIRI;
/// Aynı anda açık en çok medya; aşılırsa en eskisi kapanır (arayüz kapatmayı unutursa).
const EN_COK_ACIK: usize = 16;

/// Uzantıdan medya türü; desteklenmeyen uzantıda `None`. Biçimin gerçekten oynaması
/// webview'ün çözücülerine bağlıdır.
pub fn mime(ad: &str) -> Option<&'static str> {
    let (_, uzanti) = ad.rsplit_once('.')?;
    Some(match uzanti.to_ascii_lowercase().as_str() {
        "mp4" | "m4v" => "video/mp4",
        "webm" => "video/webm",
        "mkv" => "video/x-matroska",
        "mov" => "video/quicktime",
        "avi" => "video/x-msvideo",
        "ogv" => "video/ogg",
        "mp3" => "audio/mpeg",
        "wav" => "audio/wav",
        "flac" => "audio/flac",
        "ogg" | "opus" => "audio/ogg",
        "m4a" => "audio/mp4",
        "aac" => "audio/aac",
        _ => return None,
    })
}

/// Açılan medya (arayüze döner).
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct MedyaBilgisi {
    /// Rastgele, tahmin edilemez erişim jetonu (128 bit).
    pub jeton: String,
    /// MIME türü.
    pub mime: String,
    /// Boyut (bayt).
    pub boyut: u64,
}

struct Medya {
    okuyucu: Mutex<Option<NesneErisim<File>>>,
    kapali: AtomicBool,
    mime: &'static str,
    boyut: u64,
    sira: u64,
}

impl Medya {
    /// Süren okumayı durdurur ve okuyucuyu (anahtarıyla) bırakır.
    fn kapat(&self) {
        self.kapali.store(true, Ordering::SeqCst);
        *kilit(&self.okuyucu) = None;
    }

    fn oku(&self, bas: u64, uzunluk: u64) -> Sonuc<Vec<u8>> {
        let n = uzunluk.min(self.boyut.saturating_sub(bas)) as usize;
        let mut v = vec![0u8; n];
        let mut dolu = 0;
        let mut okuyucu = kilit(&self.okuyucu);
        while dolu < n {
            // Her parçadan önce bakılır ki kilitleme uzun bir okumayı beklemesin.
            if self.kapali.load(Ordering::SeqCst) {
                return Err(gecersiz_jeton());
            }
            let r = okuyucu.as_mut().ok_or_else(gecersiz_jeton)?;
            let son = n.min(dolu + PARCA);
            let k = r
                .oku_konumdan(bas + dolu as u64, &mut v[dolu..son])
                .map_err(emanet_vault::KasaHatasi::from)?;
            if k == 0 {
                return Err(UygulamaHatasi::yeni("bozuk", "dosya beklenenden kısa"));
            }
            dolu += k;
        }
        Ok(v)
    }
}

fn kilit<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

fn gecersiz_jeton() -> UygulamaHatasi {
    UygulamaHatasi::yeni("jeton", "medya kapatılmış ya da kasa kilitli")
}

#[derive(Default)]
struct Kayitlar {
    acik: HashMap<String, Arc<Medya>>,
    sayac: u64,
}

/// Açık medyaların kaydı. Kendi kilidi vardır, kasa kilidini beklemez.
#[derive(Default)]
pub struct MedyaKaydi {
    kayitlar: Mutex<Kayitlar>,
}

impl MedyaKaydi {
    /// Açılmış bir okuyucuyu kaydeder. Kasa kilidi tutulurken çağrılmalıdır; yoksa araya giren
    /// bir kilitleme bu okuyucuyu görmeden geçer.
    pub(crate) fn ekle(
        &self,
        okuyucu: NesneErisim<File>,
        mime: &'static str,
    ) -> Sonuc<MedyaBilgisi> {
        let ham: [u8; 16] =
            emanet_core::rastgele::dizi().map_err(emanet_vault::KasaHatasi::from)?;
        let jeton: String = ham.iter().map(|b| format!("{b:02x}")).collect();
        let boyut = okuyucu.boyut();
        let mut k = kilit(&self.kayitlar);
        if k.acik.len() >= EN_COK_ACIK {
            let eski = k.acik.iter().min_by_key(|(_, m)| m.sira);
            if let Some(eski) = eski.map(|(j, _)| j.clone()) {
                if let Some(m) = k.acik.remove(&eski) {
                    m.kapat();
                }
            }
        }
        k.sayac += 1;
        let sira = k.sayac;
        k.acik.insert(
            jeton.clone(),
            Arc::new(Medya {
                okuyucu: Mutex::new(Some(okuyucu)),
                kapali: AtomicBool::new(false),
                mime,
                boyut,
                sira,
            }),
        );
        Ok(MedyaBilgisi {
            jeton,
            mime: mime.into(),
            boyut,
        })
    }

    fn bul(&self, jeton: &str) -> Sonuc<Arc<Medya>> {
        kilit(&self.kayitlar)
            .acik
            .get(jeton)
            .cloned()
            .ok_or_else(gecersiz_jeton)
    }

    /// `bas`tan başlayarak okur; dosya sonunda kısa (ya da boş) döner.
    pub fn oku(&self, jeton: &str, bas: u64, uzunluk: u64) -> Sonuc<Vec<u8>> {
        if uzunluk > EN_COK_OKUMA {
            return Err(UygulamaHatasi::yeni(
                "gecersiz",
                "tek seferde en çok 4 MiB okunabilir",
            ));
        }
        self.bul(jeton)?.oku(bas, uzunluk)
    }

    /// Jetonu geçersiz kılar.
    pub fn kapat(&self, jeton: &str) {
        let m = kilit(&self.kayitlar).acik.remove(jeton);
        if let Some(m) = m {
            m.kapat();
        }
    }

    /// Bütün jetonları ve okuyucuları (anahtarlarıyla) bırakır.
    pub fn temizle(&self) {
        let hepsi: Vec<_> = kilit(&self.kayitlar).acik.drain().map(|(_, m)| m).collect();
        for m in &hepsi {
            m.kapali.store(true, Ordering::SeqCst);
        }
        for m in hepsi {
            m.kapat();
        }
    }

    /// Açık medya sayısı.
    pub fn acik_sayisi(&self) -> usize {
        kilit(&self.kayitlar).acik.len()
    }

    /// `emanet-medya` protokolüne gelen isteğin yanıtı.
    pub fn yanit(&self, yontem: &str, yol: &str, aralik: Option<&str>) -> MedyaYaniti {
        if yontem.eq_ignore_ascii_case("OPTIONS") {
            let mut y = MedyaYaniti::bos(204);
            y.ekle("Access-Control-Allow-Methods", "GET, HEAD, OPTIONS");
            y.ekle("Access-Control-Allow-Headers", "Range");
            return y;
        }
        let bas_istegi = yontem.eq_ignore_ascii_case("HEAD");
        if !bas_istegi && !yontem.eq_ignore_ascii_case("GET") {
            let mut y = MedyaYaniti::bos(405);
            y.ekle("Allow", "GET, HEAD, OPTIONS");
            return y;
        }
        let Ok(m) = self.bul(yol.trim_matches('/')) else {
            return MedyaYaniti::bos(404);
        };
        // HEAD'de Range yok sayılır (RFC 9110 §14.2: yalnız GET için tanımlı).
        let istek = if bas_istegi {
            Aralik::Tam
        } else {
            aralik_coz(aralik, m.boyut)
        };
        let (durum, bas, uzunluk) = match istek {
            Aralik::Karsilanamaz => {
                let mut y = MedyaYaniti::bos(416);
                y.ekle("Content-Range", format!("bytes */{}", m.boyut));
                return y;
            }
            Aralik::Parca { bas, son } => (206, bas, (son - bas + 1).min(EN_COK_OKUMA)),
            Aralik::Tam if !bas_istegi && m.boyut > TAM_YANIT_SINIRI => {
                return MedyaYaniti::bos(413)
            }
            Aralik::Tam => (200, 0, m.boyut),
        };
        let mut y = MedyaYaniti::bos(durum);
        if !bas_istegi {
            y.govde = match m.oku(bas, uzunluk) {
                Ok(v) => v,
                Err(h) if h.kod == "jeton" => return MedyaYaniti::bos(404),
                Err(_) => return MedyaYaniti::bos(500),
            };
        }
        y.ekle("Content-Type", m.mime);
        y.ekle("Content-Length", uzunluk.to_string());
        if durum == 206 {
            y.ekle(
                "Content-Range",
                format!("bytes {bas}-{}/{}", bas + uzunluk - 1, m.boyut),
            );
        }
        y
    }
}

/// Protokol yanıtı; Tauri'den bağımsız.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MedyaYaniti {
    /// HTTP durum kodu.
    pub durum: u16,
    /// Başlıklar.
    pub basliklar: Vec<(&'static str, String)>,
    /// Gövde.
    pub govde: Vec<u8>,
}

impl MedyaYaniti {
    fn bos(durum: u16) -> Self {
        Self {
            durum,
            basliklar: vec![
                ("Accept-Ranges", "bytes".into()),
                // Çözülmüş içerik webview önbelleğine yazılmasın.
                ("Cache-Control", "no-store".into()),
                ("X-Content-Type-Options", "nosniff".into()),
                // Videodan canvas'a kare çizilebilsin. Erişimi başlık değil jeton korur.
                ("Access-Control-Allow-Origin", "*".into()),
                (
                    "Access-Control-Expose-Headers",
                    "Accept-Ranges, Content-Length, Content-Range".into(),
                ),
            ],
            govde: Vec::new(),
        }
    }

    fn ekle(&mut self, ad: &'static str, deger: impl Into<String>) {
        self.basliklar.push((ad, deger.into()));
    }

    /// Başlığın değeri (büyük/küçük harf duyarsız).
    pub fn baslik(&self, ad: &str) -> Option<&str> {
        self.basliklar
            .iter()
            .find(|(a, _)| a.eq_ignore_ascii_case(ad))
            .map(|(_, d)| d.as_str())
    }
}

/// Çözülmüş `Range` başlığı.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Aralik {
    /// Başlık yok, tanınmıyor ya da birden çok aralık istiyor: dosyanın tamamı (RFC 9110
    /// §14.2 sunucunun başlığı yok saymasına izin verir).
    Tam,
    /// `bas..=son`; her zaman `bas <= son < boyut`.
    Parca {
        /// İlk bayt.
        bas: u64,
        /// Son bayt (dahil).
        son: u64,
    },
    /// Geçerli ama dosyanın dışında (416).
    Karsilanamaz,
}

/// HTTP `Range` başlığını çözer (RFC 9110 §14.1.2). Saf işlevdir.
pub fn aralik_coz(baslik: Option<&str>, boyut: u64) -> Aralik {
    let Some((birim, aralik)) = baslik.and_then(|b| b.split_once('=')) else {
        return Aralik::Tam;
    };
    if !birim.trim().eq_ignore_ascii_case("bytes") || aralik.contains(',') {
        return Aralik::Tam;
    }
    let Some((bas, son)) = aralik.trim().split_once('-') else {
        return Aralik::Tam;
    };
    // Yalnızca rakam: `parse` tek başına "+5"i de kabul ederdi. 64 biti aşan sayı doyurulur.
    let sayi = |s: &str| -> Option<u64> {
        let s = s.trim();
        (!s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))
            .then(|| s.parse().unwrap_or(u64::MAX))
    };
    match (sayi(bas), sayi(son)) {
        // Son N bayt.
        (None, Some(n)) if bas.trim().is_empty() => {
            if n == 0 || boyut == 0 {
                Aralik::Karsilanamaz
            } else {
                Aralik::Parca {
                    bas: boyut.saturating_sub(n),
                    son: boyut - 1,
                }
            }
        }
        (Some(b), s) if s.is_some() || son.trim().is_empty() => {
            let s = s.unwrap_or(u64::MAX);
            if s < b {
                Aralik::Tam
            } else if b >= boyut {
                Aralik::Karsilanamaz
            } else {
                Aralik::Parca {
                    bas: b,
                    son: s.min(boyut - 1),
                }
            }
        }
        _ => Aralik::Tam,
    }
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn aralik_cozumu() {
        use Aralik::*;
        let p = |bas, son| Parca { bas, son };
        for (baslik, boyut, beklenen) in [
            ("bytes=0-", 100, p(0, 99)),
            ("bytes=0-0", 100, p(0, 0)),
            ("bytes=10-19", 100, p(10, 19)),
            ("Bytes = 10 - 19 ", 100, p(10, 19)),
            ("bytes=90-500", 100, p(90, 99)),
            ("bytes=99-", 100, p(99, 99)),
            ("bytes=-10", 100, p(90, 99)),
            ("bytes=-500", 100, p(0, 99)),
            ("bytes=0-99999999999999999999999", 100, p(0, 99)),
            // Dosyanın dışında.
            ("bytes=100-", 100, Karsilanamaz),
            ("bytes=99999999999999999999999-", 100, Karsilanamaz),
            ("bytes=-0", 100, Karsilanamaz),
            ("bytes=0-", 0, Karsilanamaz),
            ("bytes=-5", 0, Karsilanamaz),
            // Tanınmayan: başlık yok sayılır.
            ("bytes=20-10", 100, Tam),
            ("bytes=-", 100, Tam),
            ("bytes=", 100, Tam),
            ("bytes", 100, Tam),
            ("", 100, Tam),
            ("satir=0-5", 100, Tam),
            ("bytes=a-b", 100, Tam),
            ("bytes=5-b", 100, Tam),
            ("bytes=a-5", 100, Tam),
            ("bytes=+5-9", 100, Tam),
            ("bytes=--5", 100, Tam),
            ("bytes=0-1,5-6", 100, Tam),
        ] {
            assert_eq!(aralik_coz(Some(baslik), boyut), beklenen, "{baslik:?}");
        }
        assert_eq!(aralik_coz(None, 100), Tam);
    }

    #[test]
    fn mime_turleri() {
        assert_eq!(mime("Film.MP4"), Some("video/mp4"));
        assert_eq!(mime("a.b.opus"), Some("audio/ogg"));
        for u in [
            "mp4", "m4v", "webm", "mkv", "mov", "avi", "ogv", "mp3", "wav", "flac", "ogg", "m4a",
            "opus", "aac",
        ] {
            assert!(mime(&format!("x.{u}")).is_some(), "{u}");
        }
        for y in ["mp4", "a.txt", "a.", ""] {
            assert_eq!(mime(y), None, "{y}");
        }
    }
}

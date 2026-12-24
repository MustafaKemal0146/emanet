// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only

//! Resim küçültme (ızgara görünümü).
//!
//! Küçük resimler çözülmüş içeriktir: diske yazılmaz, yalnızca sınırlı bir bellek önbelleğinde
//! durur ve kasa kilitlenince silinir. Dosya güvenilmez girdi sayılır; boyut, piksel ve bellek
//! sınırları çözmeden önce uygulanır.

use std::collections::HashMap;
use std::io::{self, BufReader, Cursor, Read, Seek, SeekFrom};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Condvar, Mutex, MutexGuard};

use image::codecs::jpeg::JpegEncoder;
use image::{DynamicImage, ImageDecoder, ImageError, ImageFormat, ImageReader, Limits};
use zeroize::{Zeroize, Zeroizing};

use crate::hata::{Sonuc, UygulamaHatasi};

/// En uzun kenar için sınırlar (piksel).
pub const KENAR: std::ops::RangeInclusive<u32> = 16..=512;
/// Küçültülecek en büyük dosya.
pub const DOSYA_SINIRI: u64 = crate::ONIZLEME_SINIRI;
/// Tek kenar ve toplam piksel sınırı ("sıkıştırma bombası" koruması).
const EN_COK_KENAR: u32 = 20_000;
const EN_COK_PIKSEL: u64 = 64_000_000;
const EN_COK_BELLEK: u64 = 384 * 1024 * 1024;
/// Önbellek sınırı.
const ONBELLEK_BAYT: usize = 32 * 1024 * 1024;
/// Aynı anda çözülen en çok resim (her biri en kötü durumda [`EN_COK_BELLEK`] kullanır).
const ES_ZAMANLI: usize = 3;

/// Küçük resmi üretilebilen bir uzantı mı? (İçerik ayrıca başlığından tanınır.)
pub fn desteklenir(ad: &str) -> bool {
    ad.rsplit_once('.').is_some_and(|(_, u)| {
        ["png", "jpg", "jpeg", "jfif", "gif", "webp", "bmp"]
            .iter()
            .any(|x| u.eq_ignore_ascii_case(x))
    })
}

/// Resmi çözüp en uzun kenarı `kenar`ı aşmayacak biçimde küçültür (büyütmez). Saydamlık varsa
/// PNG, yoksa JPEG döner. Hareketli resmin ilk karesi alınır; EXIF yönü uygulanır.
pub fn kucult<R: Read + Seek>(kaynak: R, kenar: u32) -> Sonuc<Zeroizing<Vec<u8>>> {
    let kenar = kenar.clamp(*KENAR.start(), *KENAR.end());
    let mut okuyucu = ImageReader::new(BufReader::new(kaynak)).with_guessed_format()?;
    let mut sinirlar = Limits::default();
    sinirlar.max_image_width = Some(EN_COK_KENAR);
    sinirlar.max_image_height = Some(EN_COK_KENAR);
    sinirlar.max_alloc = Some(EN_COK_BELLEK);
    okuyucu.limits(sinirlar);
    let mut cozucu = okuyucu.into_decoder().map_err(resim_hatasi)?;
    let (en, boy) = cozucu.dimensions();
    if u64::from(en) * u64::from(boy) > EN_COK_PIKSEL || cozucu.total_bytes() > EN_COK_BELLEK {
        return Err(cok_buyuk());
    }
    let yon = cozucu
        .orientation()
        .unwrap_or(image::metadata::Orientation::NoTransforms);
    let buyuk = DynamicImage::from_decoder(cozucu).map_err(resim_hatasi)?;
    let mut kucuk = if en > kenar || boy > kenar {
        let k = buyuk.thumbnail(kenar, kenar);
        sil(buyuk);
        k
    } else {
        buyuk
    };
    kucuk.apply_orientation(yon);
    let mut cikti = Zeroizing::new(Vec::with_capacity(64 * 1024));
    let sonuc = if kucuk.color().has_alpha() {
        let k = DynamicImage::ImageRgba8(kucuk.to_rgba8());
        let r = k.write_to(&mut Cursor::new(&mut *cikti), ImageFormat::Png);
        sil(k);
        r
    } else {
        let k = DynamicImage::ImageRgb8(kucuk.to_rgb8());
        let r = k.write_with_encoder(JpegEncoder::new_with_quality(&mut *cikti, 82));
        sil(k);
        r
    };
    sil(kucuk);
    sonuc.map_err(resim_hatasi)?;
    Ok(cikti)
}

/// Çözülmüş pikselleri sıfırlayarak bırakır.
fn sil(r: DynamicImage) {
    r.into_bytes().zeroize();
}

fn cok_buyuk() -> UygulamaHatasi {
    UygulamaHatasi::yeni("buyuk", "resim küçük önizleme için çok büyük")
}

fn resim_hatasi(h: ImageError) -> UygulamaHatasi {
    match h {
        ImageError::Limits(_) => cok_buyuk(),
        // Şifreli parça doğrulanamadı ya da USB okunamadı; bozuk resim değil.
        ImageError::IoError(e) if e.kind() != io::ErrorKind::UnexpectedEof => {
            UygulamaHatasi::yeni("bozuk", format!("resim okunamadı: {e}"))
        }
        h => UygulamaHatasi::yeni("desteklenmiyor", format!("resim çözülemedi: {h}")),
    }
}

/// Önbellek anahtarı: dosyanın sürüm damgası (içerik değişince değişir) ve istenen kenar.
type Anahtar = ([u8; 32], u32);

#[derive(Default)]
struct Onbellek {
    resimler: HashMap<Anahtar, (u64, Zeroizing<Vec<u8>>)>,
    bayt: usize,
    sayac: u64,
}

/// Küçük resim önbelleği (en az kullanılan önce atılır) ve çözme sırası.
#[derive(Default)]
pub struct KucukResimler {
    onbellek: Mutex<Onbellek>,
    /// Her temizlemede artar; daha eski nesilde başlamış işler sonuçlarını bırakamaz.
    nesil: AtomicU64,
    calisan: Mutex<usize>,
    bosaldi: Condvar,
}

fn kilit<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

impl KucukResimler {
    pub(crate) fn nesil(&self) -> u64 {
        self.nesil.load(Ordering::SeqCst)
    }

    pub(crate) fn bul(&self, anahtar: &Anahtar) -> Option<Vec<u8>> {
        let mut o = kilit(&self.onbellek);
        o.sayac += 1;
        let simdi = o.sayac;
        o.resimler.get_mut(anahtar).map(|(son, v)| {
            *son = simdi;
            v.to_vec()
        })
    }

    /// Resmi küçültüp önbelleğe koyar. Kasa kilidi tutulmadan çağrılır; arada kasa kilitlenirse
    /// okuma durur ve hata döner.
    pub(crate) fn uret<R: Read + Seek>(
        &self,
        anahtar: Anahtar,
        nesil: u64,
        kaynak: R,
    ) -> Sonuc<Vec<u8>> {
        let _sira = self.sira_al();
        if let Some(v) = self.bul(&anahtar) {
            return Ok(v);
        }
        let sonuc = kucult(
            Denetli {
                ic: kaynak,
                resimler: self,
                nesil,
            },
            anahtar.1,
        );
        let mut o = kilit(&self.onbellek);
        if self.nesil() != nesil {
            return Err(UygulamaHatasi::acik_degil());
        }
        let v = sonuc?;
        let cikti = v.to_vec();
        o.sayac += 1;
        let simdi = o.sayac;
        o.bayt += v.len();
        if let Some((_, eski)) = o.resimler.insert(anahtar, (simdi, v)) {
            o.bayt -= eski.len();
        }
        while o.bayt > ONBELLEK_BAYT {
            let Some(eski) = o
                .resimler
                .iter()
                .min_by_key(|(_, (son, _))| *son)
                .map(|(k, _)| *k)
            else {
                break;
            };
            if let Some((_, v)) = o.resimler.remove(&eski) {
                o.bayt -= v.len();
            }
        }
        Ok(cikti)
    }

    /// Önbelleği siler ve süren işleri geçersiz kılar.
    pub fn temizle(&self) {
        let mut o = kilit(&self.onbellek);
        self.nesil.fetch_add(1, Ordering::SeqCst);
        *o = Onbellek::default();
    }

    /// Önbellekteki resim sayısı.
    pub fn sayi(&self) -> usize {
        kilit(&self.onbellek).resimler.len()
    }

    fn sira_al(&self) -> Sira<'_> {
        let mut n = kilit(&self.calisan);
        while *n >= ES_ZAMANLI {
            n = self.bosaldi.wait(n).unwrap_or_else(|e| e.into_inner());
        }
        *n += 1;
        Sira(self)
    }
}

/// Çözme sırası; bırakılınca bir sonrakine geçer.
struct Sira<'a>(&'a KucukResimler);

impl Drop for Sira<'_> {
    fn drop(&mut self) {
        *kilit(&self.0.calisan) -= 1;
        self.0.bosaldi.notify_one();
    }
}

/// Kasa kilitlenince okumayı kesen sarmalayıcı.
struct Denetli<'a, R> {
    ic: R,
    resimler: &'a KucukResimler,
    nesil: u64,
}

impl<R: Read> Read for Denetli<'_, R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if self.resimler.nesil() != self.nesil {
            return Err(io::Error::other("kasa kilitlendi"));
        }
        self.ic.read(buf)
    }
}

impl<R: Seek> Seek for Denetli<'_, R> {
    fn seek(&mut self, yer: SeekFrom) -> io::Result<u64> {
        self.ic.seek(yer)
    }
}

#[cfg(test)]
pub(crate) mod testler {
    use super::*;
    use image::{GenericImageView, Rgb, RgbImage, Rgba, RgbaImage};

    pub(crate) fn kodla(r: &DynamicImage, b: ImageFormat) -> Vec<u8> {
        let mut v = Vec::new();
        r.write_to(&mut Cursor::new(&mut v), b).unwrap();
        v
    }

    /// Sol yarısı kırmızı, sağ yarısı mavi.
    pub(crate) fn iki_renk(en: u32, boy: u32) -> DynamicImage {
        DynamicImage::ImageRgb8(RgbImage::from_fn(en, boy, |x, _| {
            if x < en / 2 {
                Rgb([250, 0, 0])
            } else {
                Rgb([0, 0, 250])
            }
        }))
    }

    #[test]
    fn bicimler_ve_boyut() {
        let r = iki_renk(800, 400);
        for b in [
            ImageFormat::Png,
            ImageFormat::Jpeg,
            ImageFormat::Gif,
            ImageFormat::WebP,
            ImageFormat::Bmp,
        ] {
            let kaynak = match b {
                ImageFormat::Gif => DynamicImage::ImageRgba8(r.to_rgba8()),
                _ => r.clone(),
            };
            let v = kucult(Cursor::new(kodla(&kaynak, b)), 200).unwrap();
            let k = image::load_from_memory(&v).unwrap();
            assert_eq!(k.dimensions(), (200, 100), "{b:?}");
            let p = k.get_pixel(20, 50);
            assert!(p[0] > 200 && p[2] < 60, "{b:?} {p:?}");
        }
        // Büyütmez; istenen kenar sınırlanır.
        let v = kucult(Cursor::new(kodla(&iki_renk(40, 20), ImageFormat::Png)), 200).unwrap();
        assert_eq!(image::load_from_memory(&v).unwrap().dimensions(), (40, 20));
        let v = kucult(Cursor::new(kodla(&r, ImageFormat::Png)), 9999).unwrap();
        assert_eq!(
            image::load_from_memory(&v).unwrap().dimensions(),
            (512, 256)
        );
    }

    #[test]
    fn saydam_resim_png_kalir() {
        let r = DynamicImage::ImageRgba8(RgbaImage::from_pixel(300, 300, Rgba([1, 2, 3, 0])));
        let v = kucult(Cursor::new(kodla(&r, ImageFormat::Png)), 64).unwrap();
        assert_eq!(image::guess_format(&v).unwrap(), ImageFormat::Png);
        assert_eq!(image::load_from_memory(&v).unwrap().get_pixel(5, 5)[3], 0);
        let v = kucult(
            Cursor::new(kodla(&iki_renk(300, 300), ImageFormat::Png)),
            64,
        )
        .unwrap();
        assert_eq!(image::guess_format(&v).unwrap(), ImageFormat::Jpeg);
    }

    #[test]
    fn exif_yonu_uygulanir() {
        // JPEG'in SOI'sinden sonra Orientation=6 (90° saat yönünde) taşıyan APP1 bölümü.
        let j = kodla(&iki_renk(400, 200), ImageFormat::Jpeg);
        let tiff: &[u8] = &[
            b'M', b'M', 0, 42, 0, 0, 0, 8, 0, 1, 0x01, 0x12, 0, 3, 0, 0, 0, 1, 0, 6, 0, 0, 0, 0, 0,
            0,
        ];
        let mut v = j[..2].to_vec();
        v.extend([0xff, 0xe1]);
        v.extend((2 + 6 + tiff.len() as u16).to_be_bytes());
        v.extend(b"Exif\0\0");
        v.extend(tiff);
        v.extend(&j[2..]);
        let k = image::load_from_memory(&kucult(Cursor::new(v), 100).unwrap()).unwrap();
        assert_eq!(k.dimensions(), (50, 100));
        let (ust, alt) = (k.get_pixel(25, 10), k.get_pixel(25, 90));
        assert!(ust[0] > 200 && alt[2] > 200, "{ust:?} {alt:?}");
    }

    #[test]
    fn bomba_ve_bozuk_girdi() {
        // Başlığında 60000×60000 yazan küçük BMP.
        let mut b = kodla(&iki_renk(4, 4), ImageFormat::Bmp);
        b[18..22].copy_from_slice(&60_000i32.to_le_bytes());
        b[22..26].copy_from_slice(&60_000i32.to_le_bytes());
        assert_eq!(kucult(Cursor::new(b), 64).unwrap_err().kod, "buyuk");
        // Kenarlar sınırda ama piksel sayısı fazla.
        let mut b = kodla(&iki_renk(4, 4), ImageFormat::Bmp);
        b[18..22].copy_from_slice(&15_000i32.to_le_bytes());
        b[22..26].copy_from_slice(&15_000i32.to_le_bytes());
        assert_eq!(kucult(Cursor::new(b), 64).unwrap_err().kod, "buyuk");
        for v in [&b""[..], b"resim degil", b"\x89PNG\r\n\x1a\n"] {
            assert_eq!(
                kucult(Cursor::new(v), 64).unwrap_err().kod,
                "desteklenmiyor"
            );
        }
        let p = kodla(&iki_renk(200, 200), ImageFormat::Png);
        assert!(kucult(Cursor::new(&p[..p.len() / 2]), 64).is_err());
    }

    #[test]
    fn onbellek_sinirli_ve_nesilli() {
        let k = KucukResimler::default();
        let r = kodla(&iki_renk(64, 64), ImageFormat::Png);
        let n = k.nesil();
        let a = ([1; 32], 32);
        let v = k.uret(a, n, Cursor::new(&r)).unwrap();
        assert_eq!(k.bul(&a), Some(v));
        assert_eq!(k.bul(&([1; 32], 64)), None);
        k.temizle();
        assert_eq!((k.bul(&a), k.sayi()), (None, 0));
        // Kilitlemeden önce başlamış iş sonucunu önbelleğe koyamaz.
        assert_eq!(k.uret(a, n, Cursor::new(&r)).unwrap_err().kod, "acik_degil");
        assert_eq!(k.sayi(), 0);
        // Bayt sınırı aşılınca en az kullanılan gider.
        {
            let mut o = kilit(&k.onbellek);
            for i in 0..32u8 {
                o.sayac += 1;
                let s = o.sayac;
                let v = Zeroizing::new(vec![0; 1024 * 1024]);
                o.bayt += v.len();
                o.resimler.insert(([i + 10; 32], 1), (s, v));
            }
        }
        assert!(k.bul(&([10; 32], 1)).is_some());
        k.uret(a, k.nesil(), Cursor::new(&r)).unwrap();
        assert!(k.bul(&([10; 32], 1)).is_some(), "yeni kullanılan kaldı");
        assert!(k.bul(&([11; 32], 1)).is_none(), "en eskisi gitti");
        assert!(kilit(&k.onbellek).bayt <= ONBELLEK_BAYT);
    }
}

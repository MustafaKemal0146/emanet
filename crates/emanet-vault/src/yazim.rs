// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only

//! Atomik yazma (TASARIM.md §9). exFAT günlükleme yapmaz; Emanet bu yüzden hiçbir dosyanın
//! üstüne yazmaz. Yeni içerik önce `.gecici` adıyla yazılır, diske boşaltılır (fsync), sonra
//! asıl adına çevrilir.
//!
//! Testler için her yazma adımı bir [`Kesici`]den geçer: belirli bir adımda "süreç burada
//! öldü" hatası üretip USB'nin yazma sırasında çekilmesini taklit eder.

use std::fs::{self, File, OpenOptions};
use std::io::{self, BufWriter, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::Arc;

use crate::hata::KasaSonuc;

/// Geçici dosya soneki.
pub const GECICI: &str = "gecici";
/// Önceki sürüm soneki.
pub const ONCEKI: &str = "onceki";

/// Hata enjeksiyonu. Üretimde hep [`Kesici::yok`].
#[derive(Clone, Default)]
pub struct Kesici(Option<Arc<AtomicI64>>);

impl Kesici {
    /// Hiç kesmeyen kesici.
    pub fn yok() -> Self {
        Self(None)
    }

    /// `n`'inci adımda (1'den başlar) kesen kesici. Kesildikten sonra her adım hata verir.
    #[doc(hidden)]
    pub fn adimda(n: i64) -> Self {
        Self(Some(Arc::new(AtomicI64::new(n))))
    }

    /// Kesildi mi?
    #[doc(hidden)]
    pub fn kesildi_mi(&self) -> bool {
        self.0
            .as_ref()
            .is_some_and(|s| s.load(Ordering::SeqCst) <= 0)
    }

    /// Bir yazma adımı. Sıra gelmişse hata döner.
    pub fn adim(&self) -> io::Result<()> {
        match &self.0 {
            Some(sayac) if sayac.fetch_sub(1, Ordering::SeqCst) <= 1 => {
                Err(io::Error::other("hata enjeksiyonu: süreç burada kesildi"))
            }
            _ => Ok(()),
        }
    }
}

/// `yol` + `.sonek`.
pub fn sonekli(yol: &Path, sonek: &str) -> PathBuf {
    let mut s = yol.as_os_str().to_owned();
    s.push(".");
    s.push(sonek);
    PathBuf::from(s)
}

/// Klasörün kendisini diske boşaltır (yeniden adlandırmanın kalıcı olması için).
/// Windows'ta ve desteklemeyen dosya sistemlerinde sessizce atlanır.
pub fn klasoru_bosalt(klasor: &Path) {
    #[cfg(unix)]
    if let Ok(f) = File::open(klasor) {
        let _ = f.sync_all();
    }
    #[cfg(not(unix))]
    let _ = klasor;
}

/// Yeniden adlandırma + klasörü boşaltma, kesici adımıyla.
pub fn adlandir(eski: &Path, yeni: &Path, kesici: &Kesici) -> KasaSonuc<()> {
    kesici.adim()?;
    fs::rename(eski, yeni)?;
    if let Some(k) = yeni.parent() {
        klasoru_bosalt(k);
    }
    Ok(())
}

/// Silme, kesici adımıyla. Dosya yoksa hata değildir.
pub fn sil(yol: &Path, kesici: &Kesici) -> KasaSonuc<()> {
    kesici.adim()?;
    match fs::remove_file(yol) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e.into()),
    }
}

/// `yol.gecici` dosyasını yazar ve fsync eder. Yazıcı fonksiyonuna tamponlu bir yazıcı verir.
/// Kesici veri adımında keserse dosya yarım bırakılır (gerçek bir çekilmede olduğu gibi).
pub fn gecici_yaz<T>(
    yol: &Path,
    kesici: &Kesici,
    yazici: impl FnOnce(&mut dyn Write) -> KasaSonuc<T>,
) -> KasaSonuc<(PathBuf, T)> {
    let gecici = sonekli(yol, GECICI);
    kesici.adim()?;
    let dosya = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(&gecici)?;
    let mut tampon = BufWriter::new(dosya);
    let sonuc = match yazici(&mut tampon) {
        Ok(s) => s,
        Err(e) => {
            // Kaynak hatası (örneğin dosya okunurken değişti): yarım geçiciyi bırakma.
            drop(tampon);
            let _ = fs::remove_file(&gecici);
            return Err(e);
        }
    };
    let dosya = tampon.into_inner().map_err(|e| e.into_error())?;
    if let Err(e) = kesici.adim() {
        // Verinin yarısı diske ulaşmış gibi bırak.
        let uzunluk = dosya.metadata()?.len();
        dosya.set_len(uzunluk / 2)?;
        return Err(e.into());
    }
    dosya.sync_all()?;
    Ok((gecici, sonuc))
}

/// Yeni bir dosyayı atomik yazar: `.gecici` → fsync → asıl ad. Hedef varsa üstüne
/// çevrilir; üzerine yazılan dosyalar için [`gecici_yaz`] ve önceki-sürüm sırası kullanılmalı.
pub fn atomik_yaz<T>(
    yol: &Path,
    kesici: &Kesici,
    yazici: impl FnOnce(&mut dyn Write) -> KasaSonuc<T>,
) -> KasaSonuc<T> {
    let (gecici, sonuc) = gecici_yaz(yol, kesici, yazici)?;
    adlandir(&gecici, yol, kesici)?;
    Ok(sonuc)
}

/// Var olan bir dosyanın yerine yenisini koyar (TASARIM.md §9, kural 3):
/// `.gecici` yaz + fsync → mevcut `.onceki` olur → `.gecici` asıl ad olur → `.onceki` silinir.
pub fn degistir<T>(
    yol: &Path,
    kesici: &Kesici,
    yazici: impl FnOnce(&mut dyn Write) -> KasaSonuc<T>,
) -> KasaSonuc<T> {
    let (gecici, sonuc) = gecici_yaz(yol, kesici, yazici)?;
    let onceki = sonekli(yol, ONCEKI);
    let vardi = yol.exists();
    if vardi {
        adlandir(yol, &onceki, kesici)?;
    }
    adlandir(&gecici, yol, kesici)?;
    if vardi {
        sil(&onceki, kesici)?;
    }
    Ok(sonuc)
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn degistir_ve_kesinti_noktalari() {
        let tmp = tempfile::tempdir().unwrap();
        let yol = tmp.path().join("a.mkc");
        degistir(&yol, &Kesici::yok(), |w| Ok(w.write_all(b"bir")?)).unwrap();
        assert_eq!(fs::read(&yol).unwrap(), b"bir");
        // Her adımda kes: asıl dosya ya eski ya yeni olmalı, ya da .onceki/.gecici'den kurtarılabilmeli.
        for n in 1..=6 {
            let k = Kesici::adimda(n);
            let sonuc = degistir(&yol, &k, |w| Ok(w.write_all(b"iki")?));
            let asil = fs::read(&yol).ok();
            let onceki = fs::read(sonekli(&yol, ONCEKI)).ok();
            let gecici = fs::read(sonekli(&yol, GECICI)).ok();
            if sonuc.is_ok() {
                assert_eq!(asil.as_deref(), Some(&b"iki"[..]));
                break;
            }
            assert!(
                asil.is_some() || onceki.is_some(),
                "adım {n}: hem asıl hem önceki kayıp"
            );
            // Bir sonraki tur için temizle.
            let _ = fs::remove_file(sonekli(&yol, GECICI));
            if asil.is_none() {
                fs::rename(sonekli(&yol, ONCEKI), &yol).unwrap();
            }
            let _ = fs::remove_file(sonekli(&yol, ONCEKI));
            let _ = gecici;
            fs::write(&yol, b"bir").unwrap();
        }
    }
}

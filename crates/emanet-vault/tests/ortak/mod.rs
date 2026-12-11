// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only

//! Testlerin ortak yardımcıları.
#![allow(dead_code)]

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::Arc;

use emanet_core::{KdfParametreleri, KdfSinirlari};
use emanet_vault::{Ayarlar, Kasa, KayitTuru, Kurulum, Sifre};

/// Testler için hızlı Argon2id (8 MiB, t=1). Üretimdeki alt sınır kasa katmanında değil
/// `KdfSinirlari::default()`'ta durur; bir test gerçek sınırlarla da çalışır.
pub fn hizli_sinirlar() -> KdfSinirlari {
    KdfSinirlari {
        en_az_bellek_kib: 8 * 1024,
        en_az_tekrar: 1,
        ..KdfSinirlari::default()
    }
}

pub fn hizli_kdf() -> KdfParametreleri {
    KdfParametreleri {
        bellek_kib: 8 * 1024,
        tekrar: 1,
        paralellik: 1,
    }
}

pub fn ayarlar() -> Ayarlar {
    Ayarlar {
        sinirlar: hizli_sinirlar(),
        ..Ayarlar::default()
    }
}

/// Elle ilerletilen saat.
pub fn saatli_ayarlar() -> (Ayarlar, Arc<AtomicI64>) {
    let t = Arc::new(AtomicI64::new(1_800_000_000));
    let t2 = t.clone();
    let a = Ayarlar {
        saat: Arc::new(move || t2.load(Ordering::SeqCst)),
        ..ayarlar()
    };
    (a, t)
}

pub fn sifre() -> Sifre {
    Sifre::yeni("doğru at pil zımba")
}

pub fn kurulum(kurtarma: bool, boyut_gizleme: bool) -> Kurulum {
    Kurulum {
        kdf: hizli_kdf(),
        boyut_gizleme,
        kurtarma,
    }
}

pub fn yeni_kasa(klasor: &Path) -> Kasa {
    Kasa::kur(klasor, &sifre(), kurulum(false, false), ayarlar())
        .unwrap()
        .0
}

pub fn ac(klasor: &Path) -> Kasa {
    Kasa::ac(klasor, &sifre(), ayarlar()).unwrap()
}

pub fn ekle(k: &mut Kasa, yol: &str, icerik: &[u8]) {
    let mut r = icerik;
    k.ekle(yol, &mut r, icerik.len() as u64, 1_700_000_000, false)
        .unwrap();
}

/// Kasanın görünümü: yol → içerik (klasörler için `None`).
pub fn goruntu(k: &Kasa) -> BTreeMap<String, Option<Vec<u8>>> {
    let mut m = BTreeMap::new();
    gez(k, "/", &mut m);
    m
}

fn gez(k: &Kasa, klasor: &str, m: &mut BTreeMap<String, Option<Vec<u8>>>) {
    for g in k.listele(klasor).unwrap() {
        let yol = format!("{}/{}", klasor.trim_end_matches('/'), g.ad);
        match g.tur {
            KayitTuru::Dizin => {
                m.insert(yol.clone(), None);
                gez(k, &yol, m);
            }
            KayitTuru::Dosya => {
                m.insert(yol.clone(), Some(k.oku(&yol).unwrap().to_vec()));
            }
        }
    }
}

/// Klasörü özyineli kopyalar.
pub fn kopyala(kaynak: &Path, hedef: &Path) {
    std::fs::create_dir_all(hedef).unwrap();
    for g in std::fs::read_dir(kaynak).unwrap() {
        let g = g.unwrap();
        let h = hedef.join(g.file_name());
        if g.file_type().unwrap().is_dir() {
            kopyala(&g.path(), &h);
        } else {
            std::fs::copy(g.path(), h).unwrap();
        }
    }
}

/// Klasördeki `.mkc` nesne sayısı.
pub fn nesne_sayisi(klasor: &Path) -> usize {
    let mut n = 0;
    for alt in std::fs::read_dir(klasor.join("n")).unwrap() {
        for f in std::fs::read_dir(alt.unwrap().path()).unwrap() {
            if f.unwrap().file_name().to_string_lossy().ends_with(".mkc") {
                n += 1;
            }
        }
    }
    n
}

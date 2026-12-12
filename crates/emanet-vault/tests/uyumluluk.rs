// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only

//! Biçim uyumluluğu (TASARIM.md §13): depodaki örnek kasa, sabit şifre ve kurtarma anahtarıyla
//! her sürümde açılabilmek zorundadır. Bu test kırılırsa biçim değişmiştir: ya değişiklik
//! geri alınır ya da biçim sürümü artırılıp eski sürümü okuyan kod korunur.
//!
//! Örnek kasayı yeniden üretmek (yalnızca biçim bilerek değiştiğinde):
//! `EMANET_ORNEK_URET=1 cargo test -p emanet-vault --test uyumluluk -- --ignored`

mod ortak;

use std::path::{Path, PathBuf};

use emanet_core::KdfParametreleri;
use emanet_vault::{Ayarlar, Kasa, KurtarmaAnahtari, Kurulum, Sifre};

const SIFRE: &str = "Emanet örnek kasa 2026";
/// Depodaki örnek kasa. Üretilirken çıkan kurtarma anahtarı yanındaki `KURTARMA.txt`'dedir.
fn ornek_klasoru() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/veri/ornek-kasa-v1")
}

fn desen(n: usize) -> Vec<u8> {
    (0..n).map(|i| (i * 31 % 251) as u8).collect()
}

fn beklenen() -> Vec<(&'static str, Option<Vec<u8>>)> {
    vec![
        (
            "/okubeni.txt",
            Some(b"Emanet ornek kasa, bicim surumu 1.\n".to_vec()),
        ),
        ("/klasör", None),
        ("/klasör/boş.txt", Some(Vec::new())),
        ("/klasör/alt", None),
        ("/klasör/alt/desen.bin", Some(desen(65_537))),
        ("/日本語.txt", Some("こんにちは".as_bytes().to_vec())),
    ]
}

#[test]
#[ignore = "yalnızca biçim bilerek değiştiğinde çalıştırılır"]
fn ornek_kasayi_uret() {
    if std::env::var_os("EMANET_ORNEK_URET").is_none() {
        return;
    }
    let k = ornek_klasoru();
    let _ = std::fs::remove_dir_all(&k);
    std::fs::create_dir_all(k.parent().unwrap()).unwrap();
    let (mut kasa, ka) = Kasa::kur(
        &k,
        &Sifre::yeni(SIFRE),
        Kurulum {
            kdf: KdfParametreleri::EN_AZ,
            boyut_gizleme: false,
            kurtarma: true,
        },
        Ayarlar::default(),
    )
    .unwrap();
    for (yol, icerik) in beklenen() {
        match icerik {
            None => kasa.klasor_olustur(yol).unwrap(),
            Some(v) => {
                let mut r = &v[..];
                kasa.ekle(yol, &mut r, v.len() as u64, 1_765_000_000, false)
                    .unwrap();
            }
        }
    }
    drop(kasa);
    let _ = std::fs::remove_file(k.join("kilit.dat"));
    std::fs::write(
        k.join("KURTARMA.txt"),
        format!("{}\n", ka.unwrap().goster().as_str()),
    )
    .unwrap();
}

fn denetle(kasa: &Kasa) {
    let g = ortak::goruntu(kasa);
    let b = beklenen();
    assert_eq!(g.len(), b.len(), "{:?}", g.keys().collect::<Vec<_>>());
    for (yol, icerik) in b {
        assert_eq!(g.get(yol), Some(&icerik), "{yol}");
    }
    let bilgi = kasa.bilgi("/klasör/alt/desen.bin").unwrap();
    assert_eq!(bilgi.degistirilme, 1_765_000_000);
    assert_eq!(kasa.kdf(), KdfParametreleri::EN_AZ);
    assert!(kasa.kurtarma_var());
}

#[test]
fn ornek_kasa_sifreyle_acilir() {
    let d = tempfile::tempdir().unwrap();
    ortak::kopyala(&ornek_klasoru(), d.path());
    let kasa = Kasa::ac(d.path(), &Sifre::yeni(SIFRE), Ayarlar::default()).unwrap();
    assert_eq!(kasa.acilis_raporu().duzeltilen, 0);
    assert_eq!(kasa.acilis_raporu().sahipsiz, 0);
    denetle(&kasa);
}

#[test]
fn ornek_kasa_kurtarma_anahtariyla_acilir() {
    let d = tempfile::tempdir().unwrap();
    ortak::kopyala(&ornek_klasoru(), d.path());
    let metin = std::fs::read_to_string(d.path().join("KURTARMA.txt")).unwrap();
    let ka = KurtarmaAnahtari::ayristir(metin.trim()).unwrap();
    let yeni = Sifre::yeni("yeni bir şifre");
    let kasa = Kasa::kurtarma_ile_ac(d.path(), &ka, &yeni, None, Ayarlar::default()).unwrap();
    denetle(&kasa);
}

#[test]
fn ornek_kasa_yanlis_sifreyle_acilmaz() {
    let d = tempfile::tempdir().unwrap();
    ortak::kopyala(&ornek_klasoru(), d.path());
    assert!(Kasa::ac(d.path(), &Sifre::yeni("yanlış"), Ayarlar::default()).is_err());
}

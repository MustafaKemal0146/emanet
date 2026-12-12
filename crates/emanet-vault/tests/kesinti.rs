// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only

//! Hata enjeksiyonu: her yazma adımında "USB çekildi" (TASARIM.md §9, §13).
//!
//! Her işlem için kesme noktası 1'den başlayarak artırılır. Her kesintiden sonra kasa sıfırdan
//! açılır (yeni süreç gibi), sahipsizler onarımla geri eklenir ve görünüm ya işlemden önceki
//! ya da sonraki hâle eşit olmalıdır. Hiçbir denemede veri kaybolmamalı, kasa açılmaz hâle
//! gelmemelidir.

mod ortak;

use std::collections::BTreeMap;
use std::path::Path;

use emanet_vault::yazim::Kesici;
use emanet_vault::Kasa;
use ortak::*;

type Goruntu = BTreeMap<String, Option<Vec<u8>>>;

fn hazirla(kl: &Path) {
    let mut k = yeni_kasa(kl);
    k.klasor_olustur("/a").unwrap();
    k.klasor_olustur("/a/b").unwrap();
    k.klasor_olustur("/c").unwrap();
    ekle(&mut k, "/a/b/derin.txt", b"derin");
    ekle(&mut k, "/kok.txt", &[3u8; 70_000]);
    ekle(&mut k, "/c/x", b"x");
}

/// `islem`i her kesme noktasında dener. `birlesim`: yarım taşımada kaydın iki yerde
/// görünmesi kabul edilir.
fn her_adimda(ad: &str, islem: impl Fn(&mut Kasa), birlesim: bool) {
    her_adimda_ek(ad, islem, birlesim, &[]);
}

/// `ek`: işlemden önceki görünüme eklenince geçerli sayılan kayıtlar (yarım kalmış yeni
/// nesnenin onarımla "ad (2)" olarak geri eklenmesi gibi).
fn her_adimda_ek(ad: &str, islem: impl Fn(&mut Kasa), birlesim: bool, ek: &[(&str, &[u8])]) {
    let tmp = tempfile::tempdir().unwrap();
    let ana = tmp.path().join("ana");
    hazirla(&ana);
    let once = goruntu(&ac(&ana));
    let sonra = {
        let kopya = tmp.path().join("sonra");
        kopyala(&ana, &kopya);
        let mut k = ac(&kopya);
        islem(&mut k);
        goruntu(&k)
    };
    assert_ne!(once, sonra, "{ad}: işlem bir şey değiştirmeli");
    let mut birlesik: Goruntu = once.clone();
    birlesik.extend(sonra.clone());
    let mut once_ek = once.clone();
    once_ek.extend(ek.iter().map(|(y, v)| (y.to_string(), Some(v.to_vec()))));
    for n in 1.. {
        let kl = tmp.path().join(format!("d{n}"));
        kopyala(&ana, &kl);
        let mut k = ac(&kl);
        let kesici = Kesici::adimda(n);
        k.kesici_ayarla(kesici.clone());
        let sonuc = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| islem(&mut k)));
        let kesildi = kesici.kesildi_mi();
        drop(k);
        // Yeni süreç: kasa her durumda açılmalı.
        let mut k = ac(&kl);
        assert!(
            k.acilis_raporu().bozuk.is_empty(),
            "{ad} adım {n}: {:?}",
            k.acilis_raporu()
        );
        let r = k.onar(false, true).unwrap();
        assert!(r.bozuk.is_empty(), "{ad} adım {n}: {r:?}");
        let g = goruntu(&k);
        let gecerli = g == once
            || g == sonra
            || (birlesim && g == birlesik)
            || (!ek.is_empty() && g == once_ek);
        assert!(
            gecerli,
            "{ad} adım {n}: beklenmeyen görünüm {:?}",
            g.keys().collect::<Vec<_>>()
        );
        assert_eq!(k.acilis_raporu().sahipsiz, 0, "{ad} adım {n}");
        if !kesildi {
            assert!(sonuc.is_ok(), "{ad}: kesilmeden hata");
            assert_eq!(g, sonra);
            assert!(n > 2, "{ad}: en az birkaç yazma adımı olmalı");
            break;
        }
    }
}

// İşlemler hata döndürdüğünde panik üretmek yerine sonucu yok sayarız; doğrulama kasayı
// yeniden açarak yapılır.

#[test]
fn dosya_ekleme() {
    her_adimda(
        "ekle",
        |k| {
            let mut r: &[u8] = &[9u8; 150_000];
            let _ = k.ekle("/a/b/yeni.bin", &mut r, 150_000, 1, false);
        },
        false,
    );
}

#[test]
fn ustune_yazma() {
    // Yeni nesne yazılıp klasör güncellenmeden kesilirse eski içerik yerinde kalır, yeni
    // içerik sahipsiz nesne olarak onarımla "derin (2).txt" adıyla geri gelir: veri kaybı yok.
    her_adimda_ek(
        "üstüne yaz",
        |k| {
            let mut r: &[u8] = b"degisti";
            let _ = k.ekle("/a/b/derin.txt", &mut r, 7, 1, true);
        },
        false,
        &[("/a/b/derin (2).txt", b"degisti")],
    );
}

#[test]
fn klasor_olusturma() {
    her_adimda(
        "klasör",
        |k| drop(k.klasor_olustur("/a/b/yeni klasör")),
        false,
    );
}

#[test]
fn silme() {
    her_adimda("sil", |k| drop(k.sil("/a", true)), false);
}

#[test]
fn ayni_klasorde_yeniden_adlandirma() {
    her_adimda(
        "ad değiştir",
        |k| drop(k.tasi("/a/b/derin.txt", "/a/b/sığ.txt")),
        false,
    );
}

// Taşıma tek onaylıdır: hiçbir kesintide kayıt iki yerde birden görünmez (`birlesim` yok).
#[test]
fn klasorler_arasi_tasima() {
    her_adimda("taşı", |k| drop(k.tasi("/a/b", "/c/b2")), false);
}

#[test]
fn ust_klasore_tasima() {
    her_adimda(
        "üste taşı",
        |k| drop(k.tasi("/a/b/derin.txt", "/a/derin.txt")),
        false,
    );
}

#[test]
fn alt_klasore_tasima() {
    her_adimda(
        "alta taşı",
        |k| drop(k.tasi("/kok.txt", "/a/b/kok.txt")),
        false,
    );
}

#[test]
fn sifre_degistirme() {
    let tmp = tempfile::tempdir().unwrap();
    let ana = tmp.path().join("ana");
    hazirla(&ana);
    let yeni = emanet_vault::Sifre::yeni("başka bir şifre");
    for n in 1.. {
        let kl = tmp.path().join(format!("d{n}"));
        kopyala(&ana, &kl);
        let mut k = ac(&kl);
        let kesici = Kesici::adimda(n);
        k.kesici_ayarla(kesici.clone());
        let sonuc = k.sifre_degistir(&yeni, None);
        drop(k);
        // Eski ya da yeni şifreden tam olarak biri açmalı.
        let eski_acar = Kasa::ac(&kl, &sifre(), ayarlar()).is_ok();
        let yeni_acar = Kasa::ac(&kl, &yeni, ayarlar()).is_ok();
        assert!(eski_acar || yeni_acar, "adım {n}: hiçbir şifre açmıyor");
        if !kesici.kesildi_mi() {
            sonuc.unwrap();
            assert!(yeni_acar && !eski_acar);
            break;
        }
    }
}

#[test]
fn anahtar_yenileme_her_adimda_devam_eder() {
    let tmp = tempfile::tempdir().unwrap();
    let ana = tmp.path().join("ana");
    hazirla(&ana);
    let once = goruntu(&ac(&ana));
    let nesne_once = nesne_sayisi(&ana);
    for n in 1.. {
        let kl = tmp.path().join(format!("d{n}"));
        kopyala(&ana, &kl);
        let mut k = ac(&kl);
        let kesici = Kesici::adimda(n);
        k.kesici_ayarla(kesici.clone());
        let _ = k.anahtari_yenile(&sifre());
        let kesildi = kesici.kesildi_mi();
        drop(k);
        let mut k = ac(&kl);
        assert!(k.acilis_raporu().bozuk.is_empty(), "adım {n}");
        if k.acilis_raporu().yenileme_yarim {
            // Yarımken yazma yok, okuma var.
            assert!(k.klasor_olustur("/yasak").is_err());
            assert_eq!(goruntu(&k), once);
            k.anahtari_yenile(&sifre()).unwrap();
        }
        assert!(!k.acilis_raporu().yenileme_yarim);
        assert_eq!(goruntu(&k), once, "adım {n}");
        drop(k);
        let k = ac(&kl);
        assert_eq!(k.acilis_raporu().sahipsiz, 0, "adım {n}");
        assert_eq!(
            nesne_sayisi(&kl),
            nesne_once,
            "adım {n}: eski nesneler temizlenmeli"
        );
        assert!(!kl.join("yenileme.emanet").exists());
        if !kesildi {
            assert!(n > 10);
            break;
        }
    }
}

#[test]
fn anahtar_yenileme_nesneleri_degistirir_ve_kurtarmayi_yeniler() {
    let tmp = tempfile::tempdir().unwrap();
    let kl = tmp.path().join("kasa");
    let (mut k, ka) = Kasa::kur(&kl, &sifre(), kurulum(true, false), ayarlar()).unwrap();
    ekle(&mut k, "/f", b"veri");
    let eski_dosyalar: Vec<_> = std::fs::read_dir(kl.join("n"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    let eski_kopya = tmp.path().join("eski");
    kopyala(&kl, &eski_kopya);
    assert!(matches!(
        k.anahtari_yenile(&emanet_vault::Sifre::yeni("yanlış")),
        Err(emanet_vault::KasaHatasi::YanlisSifre)
    ));
    let yeni_ka = k
        .anahtari_yenile(&sifre())
        .unwrap()
        .expect("kurtarma yenilenmeli");
    assert_eq!(&k.oku("/f").unwrap()[..], b"veri");
    drop(k);
    // Eski kurtarma anahtarı artık açmaz, yenisi açar.
    let s = emanet_vault::Sifre::yeni("x y z");
    assert!(Kasa::kurtarma_ile_ac(&kl, &ka.unwrap(), &s, None, ayarlar()).is_err());
    Kasa::kurtarma_ile_ac(&kl, &yeni_ka, &s, None, ayarlar()).unwrap();
    // Eski nesneler gitti.
    let _ = eski_dosyalar;
    for alt in std::fs::read_dir(eski_kopya.join("n")).unwrap() {
        for f in std::fs::read_dir(alt.unwrap().path()).unwrap() {
            let rel = f
                .unwrap()
                .path()
                .strip_prefix(&eski_kopya)
                .unwrap()
                .to_path_buf();
            assert!(!kl.join(rel).exists());
        }
    }
}

#[test]
fn sahipsiz_nesne_geri_eklenir() {
    // Dosya nesnesi yazıldıktan sonra, klasör güncellenmeden kesilirse.
    let tmp = tempfile::tempdir().unwrap();
    let kl = tmp.path().join("kasa");
    hazirla(&kl);
    let mut k = ac(&kl);
    // Dosya nesnesi: oluştur + veri + yeniden adlandır = 3 adım; 4. adımda kes.
    k.kesici_ayarla(Kesici::adimda(4));
    let mut r: &[u8] = b"yarim kalan";
    assert!(k.ekle("/c/rapor.pdf", &mut r, 11, 5, false).is_err());
    drop(k);
    let mut k = ac(&kl);
    assert_eq!(k.acilis_raporu().sahipsiz, 1);
    // Aynı adla yeni bir dosya eklenmiş olsun: geri eklenen "rapor (2).pdf" olmalı.
    ekle(&mut k, "/c/rapor.pdf", b"yeni");
    let rapor = k.onar(false, true).unwrap();
    assert_eq!(rapor.geri_eklenen, vec!["/c/rapor (2).pdf".to_string()]);
    assert_eq!(&k.oku("/c/rapor (2).pdf").unwrap()[..], b"yarim kalan");
    assert_eq!(k.acilis_raporu().sahipsiz, 0);
}

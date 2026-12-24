// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only

//! Kasa işlemleri: kurulum, açma, ekleme, okuma, klasör, taşıma, silme, kilit, kurtarma.

mod ortak;

use std::time::Duration;

use emanet_vault::{bekleme_suresi, Kasa, KasaHatasi, KayitTuru, KurtarmaAnahtari, Sifre};
use ortak::*;

#[test]
fn kur_ac_ekle_oku_listele() {
    let tmp = tempfile::tempdir().unwrap();
    let kl = tmp.path().join("kasa");
    let mut k = yeni_kasa(&kl);
    assert!(k.listele("/").unwrap().is_empty());
    k.klasor_olustur("/Belgeler").unwrap();
    k.klasor_olustur("/Belgeler/Okul Ödevleri").unwrap();
    ekle(
        &mut k,
        "/Belgeler/Okul Ödevleri/Çığ şöğüt İĞDIR.txt",
        "merhaba dünya".as_bytes(),
    );
    ekle(&mut k, "/kök.bin", &[0u8; 0]);
    ekle(&mut k, "/日本語 ファイル.pdf", &[7u8; 70_000]);
    drop(k);
    // Kasa klasörünün içinde ad sızmaz.
    for g in walk(&kl) {
        let ad = g.file_name().unwrap().to_string_lossy().to_string();
        assert!(
            !ad.contains("Belge") && !ad.contains("Çığ") && !ad.contains("txt"),
            "{ad}"
        );
    }
    let k = ac(&kl);
    assert_eq!(k.acilis_raporu().sahipsiz, 0);
    let l = k.listele("/").unwrap();
    assert_eq!(
        l.iter().map(|g| (g.ad.as_str(), g.tur)).collect::<Vec<_>>(),
        vec![
            ("Belgeler", KayitTuru::Dizin),
            ("kök.bin", KayitTuru::Dosya),
            ("日本語 ファイル.pdf", KayitTuru::Dosya)
        ]
    );
    assert_eq!(
        &k.oku("/belgeler/okul ödevleri/Çığ şöğüt İĞDIR.txt")
            .unwrap()[..],
        "merhaba dünya".as_bytes()
    );
    assert!(k.oku("/kök.bin").unwrap().is_empty());
    assert_eq!(k.oku("/日本語 ファイル.pdf").unwrap().len(), 70_000);
    assert_eq!(k.bilgi("/日本語 ファイル.pdf").unwrap().boyut, 70_000);
}

fn walk(p: &std::path::Path) -> Vec<std::path::PathBuf> {
    let mut v = vec![];
    for g in std::fs::read_dir(p).unwrap() {
        let g = g.unwrap().path();
        if g.is_dir() {
            v.extend(walk(&g));
        }
        v.push(g);
    }
    v
}

#[test]
fn hatali_islemler() {
    let tmp = tempfile::tempdir().unwrap();
    let kl = tmp.path().join("kasa");
    let mut k = yeni_kasa(&kl);
    ekle(&mut k, "/a.txt", b"1");
    k.klasor_olustur("/d").unwrap();
    let mut r: &[u8] = b"2";
    assert!(matches!(
        k.ekle("/A.TXT", &mut r, 1, 0, false),
        Err(KasaHatasi::ZatenVar(_))
    ));
    assert!(matches!(
        k.klasor_olustur("/D"),
        Err(KasaHatasi::ZatenVar(_))
    ));
    assert!(matches!(
        k.klasor_olustur("/yok/x"),
        Err(KasaHatasi::Bulunamadi(_))
    ));
    assert!(matches!(
        k.klasor_olustur("/a.txt/x"),
        Err(KasaHatasi::KlasorDegil(_))
    ));
    assert!(matches!(k.oku("/d"), Err(KasaHatasi::DosyaDegil(_))));
    assert!(matches!(k.oku("/yok"), Err(KasaHatasi::Bulunamadi(_))));
    assert!(matches!(
        k.klasor_olustur("/CON"),
        Err(KasaHatasi::GecersizAd(_))
    ));
    assert!(matches!(
        k.klasor_olustur("/a:b"),
        Err(KasaHatasi::GecersizAd(_))
    ));
    assert!(matches!(
        k.sil("/", true),
        Err(KasaHatasi::GecersizIslem(_))
    ));
    // Kaynak bildirilen boyuttan kısa ya da uzunsa iptal, geride geçici dosya kalmaz.
    let mut kisa: &[u8] = b"abc";
    assert!(k.ekle("/kisa", &mut kisa, 10, 0, false).is_err());
    let mut uzun: &[u8] = b"abcdef";
    assert!(k.ekle("/uzun", &mut uzun, 3, 0, false).is_err());
    assert!(walk(&kl)
        .iter()
        .all(|p| !p.to_string_lossy().ends_with(".gecici")));
    // Üstüne yazma: yeni içerik, eski nesne silinir.
    let once = nesne_sayisi(&kl);
    let mut yeni: &[u8] = b"yeni";
    k.ekle("/a.txt", &mut yeni, 4, 0, true).unwrap();
    assert_eq!(&k.oku("/a.txt").unwrap()[..], b"yeni");
    assert_eq!(nesne_sayisi(&kl), once);
    let mut x: &[u8] = b"x";
    assert!(matches!(
        k.ekle("/d", &mut x, 1, 0, true),
        Err(KasaHatasi::DosyaDegil(_))
    ));
    // Kur: aynı klasöre ikinci kasa olmaz.
    assert!(matches!(
        Kasa::kur(&kl, &sifre(), kurulum(false, false), ayarlar()),
        Err(KasaHatasi::KasaZatenVar)
    ));
    assert!(matches!(
        Kasa::ac(&tmp.path().join("bos"), &sifre(), ayarlar()),
        Err(KasaHatasi::KasaYok)
    ));
}

#[test]
fn tasima_ve_yeniden_adlandirma() {
    let tmp = tempfile::tempdir().unwrap();
    let kl = tmp.path().join("kasa");
    let mut k = yeni_kasa(&kl);
    k.klasor_olustur("/a").unwrap();
    k.klasor_olustur("/a/b").unwrap();
    k.klasor_olustur("/c").unwrap();
    ekle(&mut k, "/a/b/dosya.txt", b"icerik");
    k.tasi("/a/b/dosya.txt", "/a/b/Dosya.txt").unwrap(); // yalnızca harf
    assert_eq!(k.listele("/a/b").unwrap()[0].ad, "Dosya.txt");
    k.tasi("/a/b/Dosya.txt", "/c/yeni ad.txt").unwrap();
    assert!(k.listele("/a/b").unwrap().is_empty());
    assert_eq!(&k.oku("/c/yeni ad.txt").unwrap()[..], b"icerik");
    k.tasi("/a", "/c/a").unwrap();
    assert!(matches!(
        k.tasi("/c", "/c/a/b/c"),
        Err(KasaHatasi::GecersizIslem(_))
    ));
    ekle(&mut k, "/x", b"x");
    assert!(matches!(
        k.tasi("/x", "/c/yeni ad.txt"),
        Err(KasaHatasi::ZatenVar(_))
    ));
    drop(k);
    let k = ac(&kl);
    let g = goruntu(&k);
    assert_eq!(
        g.keys().cloned().collect::<Vec<_>>(),
        vec!["/c", "/c/a", "/c/a/b", "/c/yeni ad.txt", "/x"]
    );
    assert_eq!(k.acilis_raporu().sahipsiz, 0);
}

#[test]
fn silme() {
    let tmp = tempfile::tempdir().unwrap();
    let kl = tmp.path().join("kasa");
    let mut k = yeni_kasa(&kl);
    k.klasor_olustur("/d").unwrap();
    k.klasor_olustur("/d/e").unwrap();
    ekle(&mut k, "/d/e/f", b"f");
    ekle(&mut k, "/d/g", b"g");
    ekle(&mut k, "/kalsin", b"k");
    assert!(matches!(
        k.sil("/d", false),
        Err(KasaHatasi::KlasorBosDegil(_))
    ));
    k.sil("/d", true).unwrap();
    k.sil("/kalsin", false).unwrap();
    assert!(k.listele("/").unwrap().is_empty());
    assert_eq!(nesne_sayisi(&kl), 1, "yalnızca kök kalmalı");
}

/// USB testinin bulduğu hata: eski sürümün yarım bıraktığı taşıma bir dosyayı iki klasörde
/// bırakmışsa, kayıtlardan birini silmek ortak nesneyi silip diğerini bozuyordu.
#[test]
fn iki_yerde_kayitli_dosyanin_birini_silmek_digerini_bozmaz() {
    let tmp = tempfile::tempdir().unwrap();
    let kl = tmp.path().join("kasa");
    let mut k = yeni_kasa(&kl);
    k.klasor_olustur("/a").unwrap();
    k.klasor_olustur("/b").unwrap();
    ekle(&mut k, "/a/x", b"ortak icerik");
    k.test_kaydi_ikile("/a/x", "/b").unwrap();
    drop(k);
    let mut k = ac(&kl);
    assert_eq!(k.acilis_raporu().cift, 1);
    k.sil("/a/x", false).unwrap();
    assert_eq!(&k.oku("/b/x").unwrap()[..], b"ortak icerik");
    assert_eq!(k.acilis_raporu().cift, 0);
    drop(k);
    // Yeni süreçte de sağlam ve artık tek kayıt.
    let mut k = ac(&kl);
    assert_eq!(k.acilis_raporu().cift, 0);
    assert_eq!(&k.oku("/b/x").unwrap()[..], b"ortak icerik");
    let r = k.onar(true, false).unwrap();
    assert!(r.bozuk.is_empty() && r.cift.is_empty(), "{r:?}");
    // Son kaydı silmek nesneyi de siler.
    let once = nesne_sayisi(&kl);
    k.sil("/b/x", false).unwrap();
    assert_eq!(nesne_sayisi(&kl), once - 1);
}

#[test]
fn klasorler_arasi_tasima_tek_onay() {
    let tmp = tempfile::tempdir().unwrap();
    let kl = tmp.path().join("kasa");
    let mut k = yeni_kasa(&kl);
    k.klasor_olustur("/a").unwrap();
    k.klasor_olustur("/a/b").unwrap();
    ekle(&mut k, "/a/b/x", b"x");
    ekle(&mut k, "/y", b"y");
    k.tasi("/a/b/x", "/a/x").unwrap();
    k.tasi("/y", "/a/b/y").unwrap();
    k.tasi("/a/b", "/b").unwrap();
    drop(k);
    let mut k = ac(&kl);
    assert_eq!(&k.oku("/a/x").unwrap()[..], b"x");
    assert_eq!(&k.oku("/b/y").unwrap()[..], b"y");
    let r = k.onar(true, false).unwrap();
    assert!(r.bozuk.is_empty() && r.cift.is_empty(), "{r:?}");
    assert_eq!(r.dogrulanan, 2);
}

#[test]
fn yanlis_sifre_kilidi() {
    let tmp = tempfile::tempdir().unwrap();
    let kl = tmp.path().join("kasa");
    let (a, saat) = saatli_ayarlar();
    Kasa::kur(&kl, &sifre(), kurulum(false, false), a.clone()).unwrap();
    let yanlis = Sifre::yeni("yanlış");
    for _ in 0..5 {
        assert!(matches!(
            Kasa::ac(&kl, &yanlis, a.clone()),
            Err(KasaHatasi::YanlisSifre)
        ));
    }
    // 5 yanlıştan sonra doğru şifre bile beklemeye takılır.
    match Kasa::ac(&kl, &sifre(), a.clone()) {
        Err(KasaHatasi::Kilitli { kalan }) => assert_eq!(kalan, Duration::from_secs(300)),
        x => panic!("{:?}", x.err()),
    }
    saat.fetch_add(299, std::sync::atomic::Ordering::SeqCst);
    assert_eq!(bekleme_suresi(&kl, &a), Some(Duration::from_secs(1)));
    saat.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    assert_eq!(bekleme_suresi(&kl, &a), None);
    // Bekleme bitti; bir yanlış daha 10 dakika.
    assert!(matches!(
        Kasa::ac(&kl, &yanlis, a.clone()),
        Err(KasaHatasi::YanlisSifre)
    ));
    assert_eq!(bekleme_suresi(&kl, &a), Some(Duration::from_secs(600)));
    saat.fetch_add(600, std::sync::atomic::Ordering::SeqCst);
    // Doğru şifre sayacı sıfırlar.
    Kasa::ac(&kl, &sifre(), a.clone()).unwrap();
    assert!(!kl.join("kilit.dat").exists());
    for _ in 0..4 {
        let _ = Kasa::ac(&kl, &yanlis, a.clone());
    }
    assert_eq!(bekleme_suresi(&kl, &a), None);
}

#[test]
fn kurtarma_anahtari_ve_sifre_degistirme() {
    let tmp = tempfile::tempdir().unwrap();
    let kl = tmp.path().join("kasa");
    let (mut k, ka) = Kasa::kur(&kl, &sifre(), kurulum(true, false), ayarlar()).unwrap();
    let ka = ka.unwrap();
    ekle(&mut k, "/gizli.txt", b"sir");
    drop(k);
    // Yazıldığı gibi (küçük harf, boşluklu) okunabilmeli.
    let metin = ka.goster().to_lowercase().replace('-', " ");
    let ka2 = KurtarmaAnahtari::ayristir(&metin).unwrap();
    let yeni = Sifre::yeni("yepyeni şifre");
    // Yanlış kurtarma anahtarı sayaca işler.
    let baska = KurtarmaAnahtari::uret().unwrap();
    assert!(matches!(
        Kasa::kurtarma_ile_ac(&kl, &baska, &yeni, None, ayarlar()),
        Err(KasaHatasi::YanlisSifre)
    ));
    let k = Kasa::kurtarma_ile_ac(&kl, &ka2, &yeni, None, ayarlar()).unwrap();
    assert_eq!(&k.oku("/gizli.txt").unwrap()[..], b"sir");
    drop(k);
    assert!(matches!(
        Kasa::ac(&kl, &sifre(), ayarlar()),
        Err(KasaHatasi::YanlisSifre)
    ));
    let mut k = Kasa::ac(&kl, &yeni, ayarlar()).unwrap();
    // Şifre değiştir, kurtarma anahtarını yenile, eskisi çalışmasın.
    k.sifre_degistir(&sifre(), None).unwrap();
    let ka3 = k.kurtarma_olustur().unwrap();
    drop(k);
    assert!(Kasa::kurtarma_ile_ac(&kl, &ka, &yeni, None, ayarlar()).is_err());
    let mut k = Kasa::kurtarma_ile_ac(&kl, &ka3, &sifre(), None, ayarlar()).unwrap();
    k.kurtarma_kaldir().unwrap();
    assert!(!k.kurtarma_var());
    drop(k);
    assert!(matches!(
        Kasa::kurtarma_ile_ac(&kl, &ka3, &yeni, None, ayarlar()),
        Err(KasaHatasi::GecersizIslem(_))
    ));
    Kasa::ac(&kl, &sifre(), ayarlar()).unwrap();
}

#[test]
fn bozulma_ve_geri_alma_algilanir() {
    let tmp = tempfile::tempdir().unwrap();
    let kl = tmp.path().join("kasa");
    let mut k = yeni_kasa(&kl);
    k.klasor_olustur("/d").unwrap();
    ekle(&mut k, "/d/f", b"birinci");
    let eski = tmp.path().join("eski");
    kopyala(&kl, &eski);
    ekle(&mut k, "/d/g", b"ikinci");
    drop(k);
    // Geri alma: /d klasörünün eski sürümü yeni kasaya konur.
    let mut fark = vec![];
    for alt in std::fs::read_dir(eski.join("n")).unwrap() {
        for f in std::fs::read_dir(alt.unwrap().path()).unwrap() {
            let f = f.unwrap().path();
            let rel = f.strip_prefix(&eski).unwrap().to_path_buf();
            let yeni = std::fs::read(kl.join(&rel)).ok();
            if yeni.as_deref() != Some(&std::fs::read(&f).unwrap()[..]) {
                fark.push(rel);
            }
        }
    }
    // Kök ve /d değişti.
    assert_eq!(fark.len(), 2);
    let k = ac(&kl);
    let d_nesnesi = fark
        .iter()
        .find(|r| {
            let mut kopya = tmp.path().join("deneme");
            let _ = std::fs::remove_dir_all(&kopya);
            kopyala(&kl, &kopya);
            std::fs::copy(eski.join(r), kopya.join(r)).unwrap();
            kopya = kopya.clone();
            let kk = ac(&kopya);
            kk.listele("/").is_ok() && kk.listele("/d").is_err()
        })
        .expect("/d nesnesinin eski sürümü yakalanmalı")
        .clone();
    let kopya = tmp.path().join("deneme2");
    kopyala(&kl, &kopya);
    std::fs::copy(eski.join(&d_nesnesi), kopya.join(&d_nesnesi)).unwrap();
    let kk = ac(&kopya);
    assert!(matches!(kk.listele("/d"), Err(KasaHatasi::Bozuk(_))));
    assert_eq!(kk.acilis_raporu().bozuk.len(), 1);
    // Bir dosya nesnesinde tek bit değişikliği.
    drop(k);
    let kopya3 = tmp.path().join("deneme3");
    kopyala(&kl, &kopya3);
    let mut k3 = ac(&kopya3);
    let r = k3.onar(true, false).unwrap();
    assert_eq!(r.dogrulanan, 2);
    drop(k3);
    // Kökten ve /d'den farklı bir nesne: dosyalardan biri.
    let dosya = walk(&kopya3.join("n"))
        .into_iter()
        .filter(|p| p.is_file())
        .find(|p| !fark.iter().any(|r| kopya3.join(r) == *p))
        .unwrap();
    let mut b = std::fs::read(&dosya).unwrap();
    let son = b.len() - 1;
    b[son] ^= 1;
    std::fs::write(&dosya, b).unwrap();
    let mut k3 = ac(&kopya3);
    let r = k3.onar(true, false).unwrap();
    assert_eq!(r.dogrulanan, 1);
    assert_eq!(r.bozuk.len(), 1);
    assert!(dosya.exists(), "bozuk nesne silinmez");
}

#[test]
fn buyuk_dosya_disaridan_ekle_ve_disa_aktar() {
    let tmp = tempfile::tempdir().unwrap();
    let kl = tmp.path().join("kasa");
    let mut k = yeni_kasa(&kl);
    let kaynak = tmp.path().join("büyük video.mp4");
    let veri: Vec<u8> = (0..3_000_017u32)
        .map(|i| (i.wrapping_mul(2_654_435_761) >> 13) as u8)
        .collect();
    std::fs::write(&kaynak, &veri).unwrap();
    let yol = k.dosya_ekle("/", &kaynak, false).unwrap();
    assert_eq!(yol, "/büyük video.mp4");
    let mut cikti = Vec::new();
    assert_eq!(k.disa_aktar(&yol, &mut cikti).unwrap(), veri.len() as u64);
    assert!(cikti == veri);
    assert!(matches!(
        k.dosya_ekle("/", &kaynak, false),
        Err(KasaHatasi::ZatenVar(_))
    ));
}

#[test]
fn boyut_gizleme() {
    let tmp = tempfile::tempdir().unwrap();
    let kl = tmp.path().join("kasa");
    let mut k = Kasa::kur(&kl, &sifre(), kurulum(false, true), ayarlar())
        .unwrap()
        .0;
    assert!(k.boyut_gizleme());
    ekle(&mut k, "/a", b"1");
    ekle(&mut k, "/b", &[1u8; 3000]);
    let boyutlar: Vec<u64> = walk(&kl.join("n"))
        .into_iter()
        .filter(|p| p.is_file())
        .map(|p| std::fs::metadata(p).unwrap().len())
        .collect();
    // Kök ve iki dosya aynı boyutta (4 KiB dolgu + başlık + etiketler).
    assert_eq!(boyutlar.len(), 3);
    assert!(boyutlar.iter().all(|b| *b == boyutlar[0]), "{boyutlar:?}");
    drop(k);
    let k = ac(&kl);
    assert!(k.boyut_gizleme());
    assert_eq!(k.oku("/b").unwrap().len(), 3000);
}

#[test]
fn gercek_sinirlarla_kurulum() {
    // Üretimdeki varsayılan sınırlar ve en düşük gerçek parametreler (128 MiB, t=3).
    let tmp = tempfile::tempdir().unwrap();
    let kl = tmp.path().join("kasa");
    let k = Kasa::kur(
        &kl,
        &sifre(),
        emanet_vault::Kurulum {
            kdf: emanet_vault::KdfParametreleri::EN_AZ,
            boyut_gizleme: false,
            kurtarma: false,
        },
        emanet_vault::Ayarlar::default(),
    )
    .unwrap()
    .0;
    drop(k);
    // Hızlı (zayıf) parametreli bir kasa varsayılan sınırlarla açılmaz.
    let zayif = tmp.path().join("zayif");
    drop(yeni_kasa(&zayif));
    assert!(matches!(
        Kasa::ac(&zayif, &sifre(), emanet_vault::Ayarlar::default()),
        Err(KasaHatasi::Cekirdek(emanet_core::Hata::ZayifParametre))
    ));
    Kasa::ac(&kl, &sifre(), emanet_vault::Ayarlar::default()).unwrap();
}

#[test]
fn rastgele_erisim_ve_surum() {
    use std::io::{Read, Seek, SeekFrom};
    for gizle in [false, true] {
        let tmp = tempfile::tempdir().unwrap();
        let kl = tmp.path().join("kasa");
        let mut k = Kasa::kur(&kl, &sifre(), kurulum(false, gizle), ayarlar())
            .unwrap()
            .0;
        k.klasor_olustur("/v").unwrap();
        let icerik: Vec<u8> = (0..300_000u32).map(|i| (i * 7 % 253) as u8).collect();
        ekle(&mut k, "/v/film.webm", &icerik);
        let mut e = k.erisim("/v/film.webm").unwrap();
        e.seek(SeekFrom::Start(200_000)).unwrap();
        let mut b = vec![0u8; 70_000];
        e.read_exact(&mut b).unwrap();
        assert_eq!(b, icerik[200_000..270_000]);

        // Sürüm taşımada aynı kalır, içerik değişince değişir.
        let s1 = k.surum("/v/film.webm").unwrap();
        k.tasi("/v/film.webm", "/f.webm").unwrap();
        assert_eq!(k.surum("/f.webm").unwrap(), s1);
        let mut r: &[u8] = &icerik;
        k.ekle("/f.webm", &mut r, icerik.len() as u64, 1, true)
            .unwrap();
        assert_ne!(k.surum("/f.webm").unwrap(), s1);

        assert!(matches!(k.erisim("/v"), Err(KasaHatasi::DosyaDegil(_))));
        assert!(matches!(k.erisim("/yok"), Err(KasaHatasi::Bulunamadi(_))));
    }
}

#[test]
fn rastgele_erisim_kesik_nesneyi_bildirir() {
    let tmp = tempfile::tempdir().unwrap();
    let kl = tmp.path().join("kasa");
    let mut k = yeni_kasa(&kl);
    ekle(&mut k, "/x.bin", &vec![5u8; 200_000]);
    // En büyük nesne dosyadır; tam parça sınırında kes.
    let mut en_buyuk = (0, std::path::PathBuf::new());
    for alt in std::fs::read_dir(kl.join("n")).unwrap() {
        for f in std::fs::read_dir(alt.unwrap().path()).unwrap() {
            let f = f.unwrap();
            en_buyuk = en_buyuk.max((f.metadata().unwrap().len(), f.path()));
        }
    }
    let f = std::fs::OpenOptions::new()
        .write(true)
        .open(&en_buyuk.1)
        .unwrap();
    f.set_len(107 + 2 * (65_536 + 16)).unwrap();
    drop(f);
    assert!(matches!(k.erisim("/x.bin"), Err(KasaHatasi::Bozuk(_))));
}

// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only

//! Hizmet katmanının testleri: arayüzün çağırdığı her komut gerçek bir kasa üzerinde.

use super::*;
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::Arc;

const SIFRE: &str = "doğru at pil zımba";

fn kurulu(t: &tempfile::TempDir, kurtarma: bool) -> (Uygulama, KurSonucu) {
    let mut u = Uygulama::default();
    let s = u
        .kur(
            KurIstegi {
                usb: None,
                klasor: Some(t.path().join("kasa")),
                sistemler: vec![],
                sifre: SIFRE.into(),
                kurtarma,
                boyut_gizleme: false,
                seviye: Seviye::Standart,
            },
            None,
        )
        .unwrap();
    (u, s)
}

fn kaynak_dosya(t: &tempfile::TempDir, ad: &str, icerik: &[u8]) -> PathBuf {
    let y = t.path().join("kaynak").join(ad);
    std::fs::create_dir_all(y.parent().unwrap()).unwrap();
    std::fs::write(&y, icerik).unwrap();
    y
}

#[test]
fn yol_yardimcilari() {
    assert_eq!(yol_normallestir(""), "/");
    assert_eq!(yol_normallestir("a//b/"), "/a/b");
    assert_eq!(birlestir("/", "x"), "/x");
    assert_eq!(birlestir("/a/", "x"), "/a/x");
    assert_eq!(ust_klasor("/a/b"), "/a");
    assert_eq!(ust_klasor("/a"), "/");
    assert_eq!(ad_bolumu("/a/b.txt"), "b.txt");
    assert!(ayrilmis_mi("/.emanet"));
    assert!(ayrilmis_mi("/.emanet/etkinlik.json"));
    assert!(!ayrilmis_mi("/.emanetler"));
}

#[test]
fn seviyeler_ve_tahmin() {
    assert_eq!(Seviye::Standart.kdf(), KdfParametreleri::EN_AZ);
    for s in [Seviye::Standart, Seviye::Yuksek, Seviye::Cokyuksek] {
        assert_eq!(Seviye::parametreden(s.kdf()), s);
        assert!(s
            .kdf()
            .denetle(&emanet_core::KdfSinirlari::default())
            .is_ok());
    }
    let t = seviye_tahminleri(Duration::from_millis(400));
    assert_eq!(t.len(), 3);
    assert!((t[0].saniye - 0.4).abs() < 1e-9);
    assert!((t[1].saniye - 0.8).abs() < 1e-9);
    assert!((t[2].saniye - 3.2).abs() < 1e-9);
    assert_eq!(t[2].bellek_mib, 1024);
}

#[test]
fn sifre_gucu_puanlari() {
    assert_eq!(sifre_gucu("").puan, 0);
    assert!(sifre_gucu("123456").puan <= 1);
    let g = sifre_gucu("Kuzey-Rüzgârı 7 Mavi Kayık! Dağ evinde 1923 sabahı");
    assert_eq!(g.puan, 4);
    assert!(!g.sure.is_empty());
}

#[test]
fn kur_ac_kilitle_ve_kurtarma_dosyasi() {
    let t = tempfile::tempdir().unwrap();
    let (mut u, s) = kurulu(&t, true);
    assert_eq!(s.kurtarma.len(), 14);
    assert!(s.kurtarma.iter().all(|g| g.len() == 4));
    assert!(u.acik());
    let d = u.durum();
    assert!(d.kasa_var && d.acik && d.yanlis == 0 && d.bekleme_sn.is_none());

    // Kurtarma anahtarı kullanıcının seçtiği yere yazılır.
    let dosya = t.path().join("kurtarma.txt");
    u.kurtarma_kaydet(&dosya).unwrap();
    let metin = std::fs::read_to_string(&dosya).unwrap();
    assert!(metin.contains(&s.kurtarma.join("-")));
    assert!(metin.contains("EMANET KURTARMA ANAHTARI"));
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let kip = std::fs::metadata(&dosya).unwrap().permissions().mode() & 0o777;
        assert_eq!(kip, 0o600, "kurtarma dosyası yalnız sahibine açık olmalı");
    }
    u.kurtarma_unut();
    assert_eq!(u.kurtarma_kaydet(&dosya).unwrap_err().kod, "gecersiz");

    let bilgi = u.bilgi().unwrap();
    assert!(bilgi.kurtarma);
    assert_eq!(bilgi.kdf_bellek_mib, 128);
    assert!(bilgi.disk > 0);

    u.kilitle();
    assert!(!u.acik());
    assert_eq!(u.agac().unwrap_err().kod, "acik_degil");
    let o = u.ac(SIFRE).unwrap();
    assert_eq!(o.onceki_yanlis, 0);
    // Günlük kasanın içinde şifreli saklanır ve yeniden açılınca geri gelir.
    let g = u.gunluk().unwrap();
    assert!(g.iter().any(|e| e.ileti == "Kasa oluşturuldu"));
    assert!(g.iter().any(|e| e.tur == "kilit"));
    assert_eq!(g[0].tur, "acilis");
}

#[test]
fn yanlis_sifre_sayaci_ve_bekleme() {
    let t = tempfile::tempdir().unwrap();
    let saat = Arc::new(AtomicI64::new(1_800_000_000));
    let s2 = saat.clone();
    let ayarlar = Ayarlar {
        saat: Arc::new(move || s2.load(Ordering::SeqCst)),
        ..Ayarlar::default()
    };
    let mut u = Uygulama::yeni(ayarlar);
    u.kur(
        KurIstegi {
            usb: None,
            klasor: Some(t.path().join("kasa")),
            sistemler: vec![],
            sifre: SIFRE.into(),
            kurtarma: false,
            boyut_gizleme: false,
            seviye: Seviye::Standart,
        },
        None,
    )
    .unwrap();
    u.kilitle();
    for i in 1..=5 {
        let h = u.ac("yanlış").unwrap_err();
        assert_eq!(h.kod, "yanlis_sifre", "deneme {i}");
        assert_eq!(u.durum().yanlis, i);
    }
    let d = u.durum();
    assert_eq!(d.bekleme_sn, Some(300));
    // Bekleme sürerken doğru şifre de reddedilir.
    let h = u.ac(SIFRE).unwrap_err();
    assert_eq!(h.kod, "kilitli");
    assert_eq!(h.kalan_sn, Some(300));
    saat.fetch_add(301, Ordering::SeqCst);
    let o = u.ac(SIFRE).unwrap();
    assert_eq!(o.onceki_yanlis, 5);
    assert_eq!(u.durum().yanlis, 0);
    assert!(u
        .gunluk()
        .unwrap()
        .iter()
        .any(|e| e.tur == "uyari" && e.ileti.contains("5 yanlış")));
}

#[test]
fn dosya_islemleri_ve_ayrilmis_klasor() {
    let t = tempfile::tempdir().unwrap();
    let (mut u, _) = kurulu(&t, false);
    let a = kaynak_dosya(&t, "rapor.txt", b"merhaba emanet");
    let b = kaynak_dosya(&t, "klasor/alt/foto.png", &[7u8; 300_000]);
    let c = kaynak_dosya(&t, "klasor/not.md", b"# not");
    let mut adimlar = Vec::new();
    let r = u
        .ekle(
            "/",
            &[a.clone(), t.path().join("kaynak/klasor")],
            false,
            &mut |i| adimlar.push(i.clone()),
        )
        .unwrap();
    assert_eq!(r.eklenen.len(), 3, "{r:?}");
    assert!(r.hatali.is_empty());
    let son = adimlar.last().unwrap();
    assert_eq!(son.yapilan, son.toplam);
    assert_eq!(son.toplam, 14 + 300_000 + 5);
    assert!(adimlar.windows(2).all(|w| w[0].yapilan <= w[1].yapilan));
    drop((b, c));

    // Ağaç ayrılmış klasörü göstermez.
    let agac = u.agac().unwrap();
    let yollar: Vec<_> = agac.iter().map(|o| o.yol.as_str()).collect();
    assert_eq!(
        yollar,
        [
            "/klasor",
            "/klasor/alt",
            "/klasor/alt/foto.png",
            "/klasor/not.md",
            "/rapor.txt"
        ]
    );
    assert!(u.klasor_olustur("/", ".emanet").is_err());
    assert_eq!(
        u.onizle("/.emanet/etkinlik.json").unwrap_err().kod,
        "gecersiz_ad"
    );
    assert!(u.sil(&["/.emanet".into()]).is_err());

    // Aynı dosya üstüne yazma kapalıyken atlanır.
    let r = u
        .ekle("/", std::slice::from_ref(&a), false, &mut |_| {})
        .unwrap();
    assert_eq!(r.atlanan, ["/rapor.txt"]);
    let r = u.ekle("/", &[a], true, &mut |_| {}).unwrap();
    assert_eq!(r.eklenen, ["/rapor.txt"]);

    // Önizleme bellekte.
    assert_eq!(&**u.onizle("/rapor.txt").unwrap(), b"merhaba emanet");

    // Klasör, yeniden adlandırma, taşıma.
    assert_eq!(u.klasor_olustur("/", "Belgeler").unwrap(), "/Belgeler");
    assert_eq!(
        u.yeniden_adlandir("/rapor.txt", "rapor-2026.txt").unwrap(),
        "/rapor-2026.txt"
    );
    assert_eq!(
        u.tasi(
            &["/rapor-2026.txt".into(), "/klasor/not.md".into()],
            "/Belgeler"
        )
        .unwrap(),
        ["/Belgeler/rapor-2026.txt", "/Belgeler/not.md"]
    );
    assert_eq!(
        u.yeniden_adlandir("/Belgeler/not.md", "a/b")
            .unwrap_err()
            .kod,
        "gecersiz_ad"
    );

    // Dışa aktarma: klasör alt klasörleriyle; çakışan ad sayıyla.
    let cikis = t.path().join("cikis");
    std::fs::create_dir(&cikis).unwrap();
    let c1 = u
        .disa_aktar(
            &["/klasor".into(), "/Belgeler/rapor-2026.txt".into()],
            &cikis,
        )
        .unwrap();
    assert_eq!(c1.len(), 2);
    assert_eq!(
        std::fs::read(cikis.join("klasor/alt/foto.png"))
            .unwrap()
            .len(),
        300_000
    );
    u.disa_aktar(&["/Belgeler/rapor-2026.txt".into()], &cikis)
        .unwrap();
    assert_eq!(
        std::fs::read(cikis.join("rapor-2026 (2).txt")).unwrap(),
        b"merhaba emanet"
    );
    assert!(!std::fs::read_dir(&cikis)
        .unwrap()
        .flatten()
        .any(|g| g.file_name().to_string_lossy().contains("emanet-yaziliyor")));
    assert_eq!(
        u.disa_aktar(&["/yok".into()], &cikis).unwrap_err().kod,
        "bulunamadi"
    );

    // Silme.
    assert_eq!(u.sil(&["/klasor".into()]).unwrap(), 1);
    assert!(u
        .agac()
        .unwrap()
        .iter()
        .all(|o| !o.yol.starts_with("/klasor")));

    let tur: Vec<_> = u.gunluk().unwrap().iter().map(|e| e.tur.clone()).collect();
    for beklenen in ["ekle", "aktar", "sil", "tasi", "klasor"] {
        assert!(tur.iter().any(|t| t == beklenen), "{beklenen} yok: {tur:?}");
    }
}

#[test]
fn tercihler_kasada_saklanir() {
    let t = tempfile::tempdir().unwrap();
    let (mut u, _) = kurulu(&t, false);
    let mut p = u.tercihler();
    assert_eq!(p.otomatik_kilit_dk, 10);
    p.otomatik_kilit_dk = 30;
    p.tema = "koyu".into();
    p.sifre_tarihi = Some(1); // tarih alanları arayüzden değiştirilemez
    let p2 = u.tercihleri_ayarla(p).unwrap();
    assert_ne!(p2.sifre_tarihi, Some(1));
    u.kilitle();
    assert_eq!(u.tercihler(), Tercihler::default());
    assert!(u.tercihleri_ayarla(Tercihler::default()).is_err());
    u.ac(SIFRE).unwrap();
    assert_eq!(u.tercihler().otomatik_kilit_dk, 30);
    assert_eq!(u.tercihler().tema, "koyu");
    // Ana makinede ayar dosyası yok: kasa klasörü dışında hiçbir şey yazılmadı.
    let disarida: Vec<_> = std::fs::read_dir(t.path())
        .unwrap()
        .flatten()
        .map(|g| g.file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(disarida, ["kasa"]);
}

#[test]
fn guvenlik_islemleri() {
    let t = tempfile::tempdir().unwrap();
    let (mut u, s) = kurulu(&t, true);
    let a = kaynak_dosya(&t, "gizli.txt", b"gizli veri");
    u.ekle("/", &[a], false, &mut |_| {}).unwrap();

    // Şifre değiştirme eski şifreyi ister.
    assert_eq!(
        u.sifre_degistir("yanlış", "yeni şifre 123")
            .unwrap_err()
            .kod,
        "yanlis_sifre"
    );
    u.sifre_degistir(SIFRE, "yeni şifre 123").unwrap();
    u.kilitle();
    assert_eq!(u.ac(SIFRE).unwrap_err().kod, "yanlis_sifre");
    u.ac("yeni şifre 123").unwrap();

    // Seviye değiştirme.
    u.seviye_degistir("yeni şifre 123", Seviye::Yuksek).unwrap();
    assert_eq!(u.bilgi().unwrap().seviye, Seviye::Yuksek);

    // Kurtarma anahtarıyla açma ve şifre yenileme.
    u.kilitle();
    let anahtar = s.kurtarma.join(" ");
    assert_eq!(
        u.kurtarma_ile_ac("AAAA-BBBB", "x").unwrap_err().kod,
        "gecersiz"
    );
    u.kurtarma_ile_ac(&anahtar, "kurtarılmış şifre").unwrap();
    assert_eq!(&**u.onizle("/gizli.txt").unwrap(), b"gizli veri");

    // Yeni kurtarma anahtarı eskisini geçersiz kılar.
    let yeni = u.kurtarma_olustur().unwrap();
    assert_ne!(yeni, s.kurtarma);
    u.kilitle();
    assert_eq!(
        u.kurtarma_ile_ac(&anahtar, "z").unwrap_err().kod,
        "yanlis_sifre"
    );
    u.kurtarma_ile_ac(&yeni.join(""), "son şifre").unwrap();

    // Anahtar yenileme: içerik korunur, kurtarma anahtarı yenilenir.
    let yenilenmis = u.anahtari_yenile("son şifre").unwrap();
    assert_eq!(yenilenmis.len(), 14);
    assert_eq!(&**u.onizle("/gizli.txt").unwrap(), b"gizli veri");

    u.kurtarma_kaldir().unwrap();
    assert!(!u.bilgi().unwrap().kurtarma);

    // Bütünlük taraması.
    let r = u.butunluk(true).unwrap();
    assert!(r.bozuk.is_empty());
    assert!(r.dogrulanan > 0);
    assert!(u.tercihler().son_tam_tarama.is_some());
}

#[test]
fn usb_ile_kurulum_ve_cekilme() {
    let t = tempfile::tempdir().unwrap();
    let usb = t.path().join("usb");
    std::fs::create_dir(&usb).unwrap();
    let kaynak = t.path().join("paket");
    std::fs::create_dir(&kaynak).unwrap();
    std::fs::write(
        kaynak.join(usb::dosyalar(usb::Sistem::bu())[0]),
        b"uygulama",
    )
    .unwrap();
    let mut u = Uygulama::default();
    let istek = KurIstegi {
        usb: Some(usb.clone()),
        klasor: None,
        sistemler: vec![usb::Sistem::Windows, usb::Sistem::Linux],
        sifre: SIFRE.into(),
        kurtarma: false,
        boyut_gizleme: true,
        seviye: Seviye::Standart,
    };
    let s = u.kur(istek.clone(), Some(&kaynak)).unwrap();
    assert!(s.kurtarma.is_empty());
    assert_eq!(PathBuf::from(&s.kasa_yolu), usb.join("Emanet").join("kasa"));
    assert!(u.bilgi().unwrap().boyut_gizleme);
    // Aynı USB'ye ikinci kurulum reddedilir.
    let mut u2 = Uygulama::default();
    assert_eq!(u2.kur(istek, Some(&kaynak)).unwrap_err().kod, "kasa_var");
    // Program USB düzeninde çalışırken varsayılan kasa bulunur.
    let calisan = usb.join("Emanet").join(usb::Sistem::bu().klasor());
    assert_eq!(
        usb::varsayilan_kasa(&calisan),
        Some(usb.join("Emanet").join("kasa"))
    );

    // USB çekildi.
    assert!(u.kasa_erisilebilir());
    std::fs::rename(&usb, t.path().join("cekildi")).unwrap();
    assert!(!u.kasa_erisilebilir());
    u.zorla_kilitle();
    assert!(!u.acik());
}

#[test]
fn bos_sifre_reddedilir() {
    let t = tempfile::tempdir().unwrap();
    let mut u = Uygulama::default();
    let h = u
        .kur(
            KurIstegi {
                usb: None,
                klasor: Some(t.path().join("k")),
                sistemler: vec![],
                sifre: String::new(),
                kurtarma: false,
                boyut_gizleme: false,
                seviye: Seviye::Standart,
            },
            None,
        )
        .unwrap_err();
    assert_eq!(h.kod, "gecersiz");
    assert_eq!(u.ac("x").unwrap_err().kod, "kasa_yok");
}

#[test]
fn hata_serilestirme() {
    let h: UygulamaHatasi = emanet_vault::KasaHatasi::Kilitli {
        kalan: Duration::from_secs(90),
    }
    .into();
    let j = serde_json::to_value(&h).unwrap();
    assert_eq!(j["kod"], "kilitli");
    assert_eq!(j["kalan_sn"], 90);
    let j = serde_json::to_value(UygulamaHatasi::acik_degil()).unwrap();
    assert!(j.get("kalan_sn").is_none());
}

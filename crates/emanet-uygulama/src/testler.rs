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

/// Eklemeyi arayüzün kullandığı yoldan ([`Hizmet`]) yapar.
fn ekle(
    u: &mut Uygulama,
    hedef: &str,
    kaynaklar: &[PathBuf],
    cakisma: Cakisma,
    ilerleme: &mut dyn FnMut(&Ilerleme),
) -> EklemeSonucu {
    let h = Hizmet::yeni(std::mem::take(u));
    let r = h.ekle(hedef, kaynaklar, cakisma, ilerleme).unwrap();
    h.ile(|x| std::mem::swap(x, u));
    r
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
    let r = ekle(
        &mut u,
        "/",
        &[a.clone(), t.path().join("kaynak/klasor")],
        Cakisma::Atla,
        &mut |i| adimlar.push(i.clone()),
    );
    assert!(!r.iptal);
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
    for r in [
        u.sil(&["/.emanet".into()]).unwrap(),
        u.cope_at(&["/.emanet/etkinlik.json".into()]).unwrap(),
        u.tasi(&["/.emanet".into()], "/klasor").unwrap(),
    ] {
        assert!(r.tamam.is_empty() && r.hatali.len() == 1, "{r:?}");
    }
    assert!(u.tasi(&["/rapor.txt".into()], "/.emanet").is_err());

    // Çakışma kipleri.
    let tek = std::slice::from_ref(&a);
    let r = ekle(&mut u, "/", tek, Cakisma::Atla, &mut |_| {});
    assert_eq!(r.atlanan, ["/rapor.txt"]);
    let r = ekle(&mut u, "/", tek, Cakisma::Degistir, &mut |_| {});
    assert_eq!(r.eklenen, ["/rapor.txt"]);
    let r = ekle(&mut u, "/", tek, Cakisma::Ikisi, &mut |_| {});
    assert_eq!(r.eklenen, ["/rapor (2).txt"]);
    let r = ekle(&mut u, "/", &[a.clone(), a], Cakisma::Ikisi, &mut |_| {});
    assert_eq!(r.eklenen, ["/rapor (3).txt", "/rapor (4).txt"]);
    // Klasör var olanla birleşir, içindeki dosyalar ayrı ad alır.
    let kl = [t.path().join("kaynak/klasor")];
    let r = ekle(&mut u, "/", &kl, Cakisma::Ikisi, &mut |_| {});
    assert_eq!(
        r.eklenen,
        ["/klasor/alt/foto (2).png", "/klasor/not (2).md"]
    );
    let r = u
        .sil(&[
            "/rapor (2).txt".into(),
            "/rapor (3).txt".into(),
            "/rapor (4).txt".into(),
            "/klasor/alt/foto (2).png".into(),
            "/klasor/not (2).md".into(),
        ])
        .unwrap();
    assert_eq!(r.tamam.len(), 5);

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
        .unwrap()
        .tamam,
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
    assert_eq!(u.sil(&["/klasor".into()]).unwrap().tamam, ["/klasor"]);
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
    ekle(&mut u, "/", &[a], Cakisma::Atla, &mut |_| {});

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

// ---- Toplu işlemler ve çöp kutusu ----

fn yollar(y: &[&str]) -> Vec<String> {
    y.iter().map(|y| y.to_string()).collect()
}

fn agac_yollari(u: &Uygulama) -> Vec<String> {
    u.agac().unwrap().into_iter().map(|o| o.yol).collect()
}

/// `/a.txt`, `/k/`, `/k/b.txt`, `/k/alt/`, `/k/alt/c.txt`.
fn dolu(t: &tempfile::TempDir) -> Uygulama {
    let (mut u, _) = kurulu(t, false);
    let a = kaynak_dosya(t, "a.txt", b"aaa");
    kaynak_dosya(t, "k/b.txt", b"bbbb");
    kaynak_dosya(t, "k/alt/c.txt", b"ccccc");
    let k = t.path().join("kaynak/k");
    let r = ekle(&mut u, "/", &[a, k], Cakisma::Atla, &mut |_| {});
    assert_eq!(r.eklenen.len(), 3);
    u
}

#[test]
fn ust_secim_ayiklama() {
    assert_eq!(
        ust_secimler(&yollar(&["/a/b", "/a", "/ab", "/a/", "/c/d"])),
        ["/a", "/ab", "/c/d"]
    );
}

#[test]
fn kismi_tasima_ve_silme() {
    let t = tempfile::tempdir().unwrap();
    let mut u = dolu(&t);
    // Ortadaki hata sonrakileri durdurmaz; günlük gerçekte olanı yazar.
    let r = u
        .tasi(&yollar(&["/k/b.txt", "/yok", "/k", "/a.txt"]), "/k/alt")
        .unwrap();
    // "/k/b.txt" üstü "/k" ile birlikte seçili sayılır; "/k" kendi içine taşınamaz.
    assert_eq!(r.tamam, ["/k/alt/a.txt"]);
    let hatali: Vec<_> = r.hatali.iter().map(|(y, _)| y.as_str()).collect();
    assert_eq!(hatali, ["/yok", "/k"]);
    assert_eq!(
        u.gunluk().unwrap()[0].ileti,
        "1 öğe taşındı → /k/alt; 2 öğe taşınamadı"
    );
    let r = u.sil(&yollar(&["/yok", "/k/b.txt"])).unwrap();
    assert_eq!(r.tamam, ["/k/b.txt"]);
    assert_eq!(r.hatali.len(), 1);
    assert_eq!(
        u.gunluk().unwrap()[0].ileti,
        "1 öğe kalıcı olarak silindi; 1 öğe silinemedi"
    );
    u.sil(&yollar(&["/yok"])).unwrap();
    assert_eq!(u.gunluk().unwrap()[0].tur, "uyari");
    u.kilitle();
    assert_eq!(u.sil(&[]).unwrap_err().kod, "acik_degil");
    assert_eq!(u.tasi(&[], "/").unwrap_err().kod, "acik_degil");
    assert_eq!(u.cope_at(&[]).unwrap_err().kod, "acik_degil");
}

#[test]
fn cop_kutusu() {
    let t = tempfile::tempdir().unwrap();
    let mut u = dolu(&t);
    assert!(u.cop_listesi().unwrap().is_empty());
    assert_eq!(u.copu_bosalt().unwrap(), 0);
    let r = u
        .cope_at(&yollar(&["/a.txt", "/k", "/k/b.txt", "/yok"]))
        .unwrap();
    assert_eq!(r.tamam, ["/a.txt", "/k"]);
    assert_eq!(r.hatali[0].0, "/yok");
    assert!(agac_yollari(&u).is_empty());
    let l = u.cop_listesi().unwrap();
    assert_eq!(l.len(), 2);
    let bul = |l: &[CopOgesi], ad: &str| l.iter().find(|o| o.ad == ad).unwrap().clone();
    let (a, k) = (bul(&l, "a.txt"), bul(&l, "k"));
    assert_eq!(
        (a.boyut, a.klasor, a.eski_yol.as_str()),
        (3, false, "/a.txt")
    );
    assert_eq!((k.boyut, k.klasor), (9, true));
    assert!(a.silinme > 1_700_000_000);

    // Çöp kasanın içindedir: kilitle/aç sonrası durur, tam tarama ve anahtar yenileme görür.
    u.kilitle();
    u.ac(SIFRE).unwrap();
    assert_eq!(u.cop_listesi().unwrap(), l);
    let r = u.butunluk(true).unwrap();
    assert!(r.bozuk.is_empty() && r.geri_eklenen.is_empty(), "{r:?}");
    assert!(r.dogrulanan >= 3);
    u.anahtari_yenile(SIFRE).unwrap();
    assert_eq!(u.cop_listesi().unwrap(), l);
    // Çöptekine arayüz yolundan erişilemez.
    assert!(u.onizle(&format!("/.emanet/cop/{}", a.id)).is_err());

    // Geri alma: ad doluysa "(2)"; klasör içeriğiyle döner.
    let yeni = kaynak_dosya(&t, "a.txt", b"yeni");
    ekle(&mut u, "/", &[yeni], Cakisma::Atla, &mut |_| {});
    let r = u
        .copten_geri_al(&[a.id.clone(), "olmayan".into(), k.id.clone()])
        .unwrap();
    assert_eq!(r.tamam, ["/a (2).txt", "/k"]);
    assert_eq!(r.hatali[0].0, "olmayan");
    assert_eq!(&**u.onizle("/a (2).txt").unwrap(), b"aaa");
    assert_eq!(&**u.onizle("/k/alt/c.txt").unwrap(), b"ccccc");
    assert!(u.cop_listesi().unwrap().is_empty());

    // Eski klasörü de silinmiş dosya: klasör yeniden oluşturulur.
    u.cope_at(&yollar(&["/k/alt/c.txt"])).unwrap();
    u.sil(&yollar(&["/k"])).unwrap();
    let id = u.cop_listesi().unwrap()[0].id.clone();
    assert_eq!(u.copten_geri_al(&[id]).unwrap().tamam, ["/k/alt/c.txt"]);

    // Tek tek kalıcı silme ve boşaltma.
    u.cope_at(&yollar(&["/a.txt", "/a (2).txt", "/k"])).unwrap();
    let id = bul(&u.cop_listesi().unwrap(), "a.txt").id;
    u.copten_sil(std::slice::from_ref(&id)).unwrap();
    assert_eq!(u.copten_sil(&[id]).unwrap_err().kod, "bulunamadi");
    // Kimlik bir yol değildir; çöpün dışına çıkılamaz.
    for kotu in ["../etkinlik.json", "", "/", ".."] {
        assert!(u.copten_sil(&[kotu.into()]).is_err());
        assert_eq!(u.copten_geri_al(&[kotu.into()]).unwrap().hatali.len(), 1);
    }
    assert_eq!(u.copu_bosalt().unwrap(), 2);
    assert!(u.cop_listesi().unwrap().is_empty());
    assert!(u.butunluk(true).unwrap().bozuk.is_empty());
}

#[test]
fn cop_uzun_ad_ve_kayip_dizin() {
    let t = tempfile::tempdir().unwrap();
    let (mut u, _) = kurulu(&t, false);
    let uzun = format!("{}.txt", "ş".repeat(250));
    for ad in [uzun.as_str(), "b.txt"] {
        let kasa = u.kasa_mut().unwrap();
        let mut r: &[u8] = b"x";
        kasa.ekle(&format!("/{ad}"), &mut r, 1, 1, false).unwrap();
    }
    u.cope_at(&[format!("/{uzun}"), "/b.txt".into()]).unwrap();
    // Dizin kaybolsa bile öğeler görünür ve geri alınabilir.
    let l = u.cop_listesi().unwrap();
    assert!(l.iter().any(|o| o.ad == uzun));
    u.kasa_mut()
        .unwrap()
        .sil("/.emanet/cop.json", false)
        .unwrap();
    let l = u.cop_listesi().unwrap();
    assert_eq!(l.len(), 2);
    let b = l.iter().find(|o| o.ad == "b.txt").unwrap();
    assert_eq!((b.eski_yol.as_str(), b.silinme), ("/b.txt", 0));
    let idler: Vec<_> = l.iter().map(|o| o.id.clone()).collect();
    // Dizin sonraki yazımda klasörden yeniden kurulur, eskiler kaybolmaz.
    let mut r: &[u8] = b"y";
    u.kasa_mut()
        .unwrap()
        .ekle("/c", &mut r, 1, 1, false)
        .unwrap();
    u.cope_at(&yollar(&["/c"])).unwrap();
    assert_eq!(u.cop_listesi().unwrap().len(), 3);
    assert_eq!(u.copten_geri_al(&idler).unwrap().tamam.len(), 2);
}

/// USB, çöpe atmanın ve geri almanın her yazma adımında çekilir: dosya ya eski yerindedir ya
/// çöp listesinde; ikisinde birden ya da hiçbirinde değildir ve içeriği aynıdır.
#[test]
fn cop_her_adimda_kesinti() {
    use emanet_vault::yazim::Kesici;
    fn kopyala(a: &Path, b: &Path) {
        std::fs::create_dir_all(b).unwrap();
        for g in std::fs::read_dir(a).unwrap().flatten() {
            let h = b.join(g.file_name());
            if g.file_type().unwrap().is_dir() {
                kopyala(&g.path(), &h);
            } else {
                std::fs::copy(g.path(), h).unwrap();
            }
        }
    }
    // Hızlı Argon2id: her adımda kasa yeniden açılır.
    let ayarlar = || Ayarlar {
        sinirlar: emanet_core::KdfSinirlari {
            en_az_bellek_kib: 8 * 1024,
            en_az_tekrar: 1,
            ..Default::default()
        },
        ..Ayarlar::default()
    };
    let t = tempfile::tempdir().unwrap();
    let ana = t.path().join("ana");
    let icerik = vec![9u8; 100_000];
    {
        let kurulum = Kurulum {
            kdf: KdfParametreleri {
                bellek_kib: 8 * 1024,
                tekrar: 1,
                paralellik: 1,
            },
            boyut_gizleme: false,
            kurtarma: false,
        };
        let (mut k, _) = Kasa::kur(&ana, &Sifre::yeni(SIFRE), kurulum, ayarlar()).unwrap();
        k.klasor_olustur("/d").unwrap();
        for y in ["/d/x.bin", "/y.bin"] {
            let mut r = &icerik[..];
            k.ekle(y, &mut r, icerik.len() as u64, 1, false).unwrap();
        }
    }
    let ac = |kl: &Path| {
        let mut u = Uygulama::yeni(ayarlar());
        u.kasa_sec(kl.to_path_buf());
        u.ac(SIFRE).unwrap();
        u
    };
    let hedefler = yollar(&["/d/x.bin", "/y.bin"]);
    for geri in [false, true] {
        let kaynak = if geri {
            let k = t.path().join("copte");
            kopyala(&ana, &k);
            ac(&k).cope_at(&hedefler).unwrap();
            k
        } else {
            ana.clone()
        };
        for n in 1.. {
            let kl = t.path().join(format!("{geri}{n}"));
            kopyala(&kaynak, &kl);
            let mut u = ac(&kl);
            let kesici = Kesici::adimda(n);
            u.kasa_mut().unwrap().kesici_ayarla(kesici.clone());
            if geri {
                let idler: Vec<_> = u.cop_listesi().unwrap().into_iter().map(|o| o.id).collect();
                let _ = u.copten_geri_al(&idler);
            } else {
                let _ = u.cope_at(&hedefler);
            }
            let kesildi = kesici.kesildi_mi();
            u.zorla_kilitle();
            let mut u = ac(&kl);
            // Onarım da çöptekini kaybetmez, ikilemez.
            let r = u.butunluk(true).unwrap();
            assert!(r.bozuk.is_empty() && r.cift.is_empty(), "{geri} {n}: {r:?}");
            let cop = u.cop_listesi().unwrap();
            let agac = agac_yollari(&u);
            for y in &hedefler {
                let agacta = agac.contains(y);
                let copte = cop.iter().any(|o| o.eski_yol == *y && o.silinme > 0);
                assert!(agacta ^ copte, "{geri} adım {n} {y}: {agac:?} {cop:?}");
            }
            let idler: Vec<_> = cop.into_iter().map(|o| o.id).collect();
            u.copten_geri_al(&idler).unwrap();
            for y in &hedefler {
                assert_eq!(**u.onizle(y).unwrap(), icerik, "{geri} adım {n} {y}");
            }
            std::fs::remove_dir_all(&kl).unwrap();
            if !kesildi {
                assert!(n > 5);
                break;
            }
        }
    }
}

// ---- Eşzamanlılık ----

fn hizmet(t: &tempfile::TempDir) -> Arc<Hizmet> {
    Arc::new(Hizmet::yeni(kurulu(t, false).0))
}

/// Kasa klasöründe yarım kalmış yazma var mı?
fn gecici_var(k: &Path) -> bool {
    std::fs::read_dir(k).unwrap().flatten().any(|g| {
        if g.file_type().unwrap().is_dir() {
            gecici_var(&g.path())
        } else {
            g.file_name().to_string_lossy().ends_with(".gecici")
        }
    })
}

#[test]
fn ekleme_iptali_yarim_nesne_birakmaz() {
    let t = tempfile::tempdir().unwrap();
    let h = hizmet(&t);
    let k: Vec<_> = (0..3)
        .map(|i| kaynak_dosya(&t, &format!("{i}.bin"), &vec![i as u8; 3_000_000]))
        .collect();
    let r = h
        .ekle("/", &k, Cakisma::Atla, &mut |i| {
            if i.sira == 2 {
                h.ekleme_iptal();
            }
        })
        .unwrap();
    assert!(r.iptal);
    assert_eq!(r.eklenen, ["/0.bin"]);
    assert!(r.hatali.is_empty() && r.atlanan.is_empty(), "{r:?}");
    let kasa = h.kasa_yolu().unwrap();
    assert!(!gecici_var(&kasa));
    let g = h.ile(|u| u.gunluk()).unwrap();
    assert_eq!(g[0].ileti, "1 dosya eklendi → Kasa");
    let b = h.ile(|u| u.butunluk(true)).unwrap();
    assert!(b.bozuk.is_empty() && b.geri_eklenen.is_empty());
    // İptal sonraki eklemeye taşmaz.
    let r = h.ekle("/", &k, Cakisma::Atla, &mut |_| {}).unwrap();
    assert!(!r.iptal);
    assert_eq!(r.eklenen, ["/1.bin", "/2.bin"]);
}

#[test]
fn kilitleme_suren_eklemeyi_durdurur() {
    let t = tempfile::tempdir().unwrap();
    let h = hizmet(&t);
    let k: Vec<_> = (0..40)
        .map(|i| kaynak_dosya(&t, &format!("{i:02}.bin"), &vec![1u8; 2_000_000]))
        .collect();
    let h2 = Arc::clone(&h);
    let mut kilitleyen = None;
    let r = h
        .ekle("/", &k, Cakisma::Atla, &mut |i| {
            if i.sira == 3 && kilitleyen.is_none() {
                let h2 = Arc::clone(&h2);
                kilitleyen = Some(std::thread::spawn(move || {
                    let bas = Instant::now();
                    h2.kilitle();
                    bas.elapsed()
                }));
            }
        })
        .unwrap();
    let sure = kilitleyen.unwrap().join().unwrap();
    assert!(sure < Duration::from_secs(5), "{sure:?}");
    assert!(r.iptal);
    assert!((2..40).contains(&r.eklenen.len()), "{}", r.eklenen.len());
    assert!(r.hatali.is_empty(), "{:?}", r.hatali);
    assert!(!h.ile(|u| u.acik()));
    assert!(!gecici_var(&h.kasa_yolu().unwrap()));
    // Kasa hemen yeniden açılsa bile eski ekleme sürmez; günlük gerçekte olanı yazar.
    h.ile(|u| u.ac(SIFRE)).unwrap();
    assert_eq!(h.ile(|u| u.agac()).unwrap().len(), r.eklenen.len());
    let g = h.ile(|u| u.gunluk()).unwrap();
    let beklenen = format!("{} dosya eklendi → Kasa", r.eklenen.len());
    assert!(g.iter().any(|e| e.ileti == beklenen), "{g:?}");
}

#[test]
fn ekleme_dosyalar_arasinda_kilidi_birakir() {
    let t = tempfile::tempdir().unwrap();
    let h = hizmet(&t);
    let k: Vec<_> = (0..60)
        .map(|i| kaynak_dosya(&t, &format!("{i:02}.bin"), &vec![1u8; 500_000]))
        .collect();
    let bitti = std::sync::atomic::AtomicBool::new(false);
    std::thread::scope(|s| {
        let okuyan = s.spawn(|| {
            let mut ara = 0;
            while !bitti.load(Ordering::SeqCst) {
                let n = h.ile(|u| u.agac()).unwrap().len();
                ara += usize::from(n > 0 && n < 60);
                std::thread::sleep(Duration::from_millis(1));
            }
            ara
        });
        let r = h.ekle("/", &k, Cakisma::Atla, &mut |_| {}).unwrap();
        bitti.store(true, Ordering::SeqCst);
        assert_eq!(r.eklenen.len(), 60);
        let ara = okuyan.join().unwrap();
        assert!(
            ara >= 5,
            "okuyan ekleme sürerken yalnız {ara} kez sıra aldı"
        );
    });
}

#[test]
fn kapanis_kilidi_beklemekle_sinirli() {
    let t = tempfile::tempdir().unwrap();
    let h = hizmet(&t);
    let (basladi, bekle) = std::sync::mpsc::channel();
    let h2 = Arc::clone(&h);
    let mesgul = std::thread::spawn(move || {
        h2.ile(|_| {
            basladi.send(()).unwrap();
            std::thread::sleep(Duration::from_millis(600));
        })
    });
    bekle.recv().unwrap();
    assert!(!h.kapat(Duration::from_millis(50)), "kilit alınamamalıydı");
    assert!(h.kapat(Duration::from_secs(10)));
    assert!(!h.ile(|u| u.acik()));
    mesgul.join().unwrap();
}

#[test]
fn kapanista_disa_aktarma_yarim_dosya_birakmaz() {
    let t = tempfile::tempdir().unwrap();
    let h = hizmet(&t);
    let a = kaynak_dosya(&t, "a.bin", &[1; 200_000]);
    h.ekle("/", &[a], Cakisma::Atla, &mut |_| {}).unwrap();
    h.oturum().kapaniyor.store(true, Ordering::SeqCst);
    let cikis = t.path().join("cikis");
    std::fs::create_dir(&cikis).unwrap();
    let e = h.ile(|u| u.disa_aktar(&yollar(&["/a.bin"]), &cikis));
    assert_eq!(e.unwrap_err().kod, "iptal");
    assert_eq!(std::fs::read_dir(&cikis).unwrap().count(), 0);
}

// ---- Medya ve küçük resim ----

#[test]
fn medya_okuma_ve_protokol() {
    let t = tempfile::tempdir().unwrap();
    let h = hizmet(&t);
    let icerik: Vec<u8> = (0..5_000_000u32).map(|i| (i * 13 % 251) as u8).collect();
    let v = kaynak_dosya(&t, "film.webm", &icerik);
    let m = kaynak_dosya(&t, "not.txt", b"x");
    let bos = kaynak_dosya(&t, "bos.mp3", b"");
    h.ekle("/", &[v, m, bos], Cakisma::Atla, &mut |_| {})
        .unwrap();
    assert_eq!(h.medya_ac("/not.txt").unwrap_err().kod, "desteklenmiyor");
    assert_eq!(h.medya_ac("/yok.mp4").unwrap_err().kod, "bulunamadi");
    assert_eq!(h.medya_ac("/.emanet/x.mp4").unwrap_err().kod, "gecersiz_ad");
    let b = h.medya_ac("/film.webm").unwrap();
    assert_eq!((b.boyut, b.mime.as_str()), (5_000_000, "video/webm"));
    assert_eq!(b.jeton.len(), 32);
    assert_ne!(h.medya_ac("/film.webm").unwrap().jeton, b.jeton);

    // Kasa kilidi başka bir işteyken de okunur (aksi hâlde burada kilitlenirdi).
    h.ile(|_| {
        let p = h.medya_oku(&b.jeton, 1_000_000, 200_000).unwrap();
        assert_eq!(p, icerik[1_000_000..1_200_000]);
    });
    assert_eq!(h.medya_oku(&b.jeton, 4_999_990, 100).unwrap().len(), 10);
    assert!(h.medya_oku(&b.jeton, 5_000_000, 100).unwrap().is_empty());
    assert!(h.medya_oku(&b.jeton, u64::MAX, 100).unwrap().is_empty());
    assert_eq!(
        h.medya_oku(&b.jeton, 0, medya::EN_COK_OKUMA + 1)
            .unwrap_err()
            .kod,
        "gecersiz"
    );

    let yol = format!("/{}", b.jeton);
    let y = h.medya_yaniti("GET", &yol, Some("bytes=100-199"));
    assert_eq!((y.durum, &y.govde[..]), (206, &icerik[100..200]));
    assert_eq!(y.baslik("content-range"), Some("bytes 100-199/5000000"));
    assert_eq!(y.baslik("content-length"), Some("100"));
    assert_eq!(y.baslik("cache-control"), Some("no-store"));
    assert_eq!(y.baslik("access-control-allow-origin"), Some("*"));
    // Açık uçlu istek en çok 4 MiB döner; tarayıcı devamını ister.
    let y = h.medya_yaniti("GET", &yol, Some("bytes=0-"));
    assert_eq!((y.durum, y.govde.len()), (206, 4 * 1024 * 1024));
    assert_eq!(y.baslik("Content-Range"), Some("bytes 0-4194303/5000000"));
    let y = h.medya_yaniti("GET", &yol, None);
    assert_eq!((y.durum, y.govde == icerik), (200, true));
    let y = h.medya_yaniti("HEAD", &yol, Some("bytes=0-9"));
    assert_eq!((y.durum, y.govde.len()), (200, 0));
    assert_eq!(y.baslik("Content-Length"), Some("5000000"));
    assert_eq!(y.baslik("Content-Type"), Some("video/webm"));
    let y = h.medya_yaniti("GET", &yol, Some("bytes=5000000-"));
    assert_eq!(y.durum, 416);
    assert_eq!(y.baslik("Content-Range"), Some("bytes */5000000"));
    assert_eq!(h.medya_yaniti("POST", &yol, None).durum, 405);
    assert_eq!(h.medya_yaniti("OPTIONS", &yol, None).durum, 204);
    assert_eq!(h.medya_yaniti("GET", "/film.webm", None).durum, 404);

    let bos = h.medya_ac("/bos.mp3").unwrap().jeton;
    assert_eq!(h.medya_yaniti("GET", &bos, None).durum, 200);
    assert_eq!(h.medya_yaniti("GET", &bos, Some("bytes=0-")).durum, 416);

    h.medya_kapat(&b.jeton);
    assert_eq!(h.medya_oku(&b.jeton, 0, 1).unwrap_err().kod, "jeton");
    assert_eq!(h.medya_yaniti("GET", &yol, None).durum, 404);

    // Unutulan jetonlar sınırsız birikmez.
    let ilk = h.medya_ac("/film.webm").unwrap().jeton;
    for _ in 0..16 {
        h.medya_ac("/film.webm").unwrap();
    }
    assert_eq!(h.oturum().medya.acik_sayisi(), 16);
    assert!(h.medya_oku(&ilk, 0, 1).is_err());
}

#[test]
fn kilitleme_cozulmus_her_seyi_birakir() {
    use image::ImageFormat;
    use kucuk_resim::testler::{iki_renk, kodla};
    let t = tempfile::tempdir().unwrap();
    let h = hizmet(&t);
    let v = kaynak_dosya(&t, "s.mp3", &[3; 500_000]);
    let r = kaynak_dosya(&t, "r.png", &kodla(&iki_renk(600, 300), ImageFormat::Png));
    h.ekle("/", &[v, r], Cakisma::Atla, &mut |_| {}).unwrap();
    // Kilitlemenin her yolu: açık istek, kasa değiştirme, USB çekilmesi, kapanış.
    for yol in 0..4 {
        let kasa = h.kasa_yolu().unwrap();
        if !h.ile(|u| u.acik()) {
            h.ile(|u| u.ac(SIFRE)).unwrap();
        }
        let j = h.medya_ac("/s.mp3").unwrap().jeton;
        h.kucuk_resim("/r.png", 64).unwrap();
        assert_eq!(h.oturum().resimler.sayi(), 1);
        match yol {
            0 => h.kilitle(),
            1 => {
                h.kasa_sec(kasa.clone());
            }
            2 => {
                assert!(!h.usb_denetle());
                if cfg!(windows) {
                    // Windows'ta açık dosyası olan klasör yeniden adlandırılamaz.
                    h.medya_kapat(&j);
                }
                let cekildi = t.path().join("cekildi");
                std::fs::rename(&kasa, &cekildi).unwrap();
                assert!(h.usb_denetle());
                assert!(!h.usb_denetle(), "yalnız bir kez bildirilir");
                std::fs::rename(&cekildi, &kasa).unwrap();
            }
            _ => assert!(h.kapat(Duration::from_secs(5))),
        }
        assert_eq!(h.oturum().medya.acik_sayisi(), 0, "yol {yol}");
        assert_eq!(h.oturum().resimler.sayi(), 0, "yol {yol}");
        assert_eq!(h.medya_oku(&j, 0, 1).unwrap_err().kod, "jeton");
        assert_eq!(h.medya_ac("/s.mp3").unwrap_err().kod, "acik_degil");
        assert_eq!(h.kucuk_resim("/r.png", 64).unwrap_err().kod, "acik_degil");
    }
}

#[test]
fn kucuk_resim_onbellegi_surume_bagli() {
    use image::{GenericImageView, ImageFormat};
    use kucuk_resim::testler::{iki_renk, kodla};
    let t = tempfile::tempdir().unwrap();
    let h = hizmet(&t);
    let png = |e, b| kodla(&iki_renk(e, b), ImageFormat::Png);
    let r = kaynak_dosya(&t, "r.png", &png(600, 300));
    let y = kaynak_dosya(&t, "sahte.jpg", b"resim degil");
    let m = kaynak_dosya(&t, "m.mp4", b"x");
    h.ekle("/", &[r, y, m], Cakisma::Atla, &mut |_| {}).unwrap();
    let boyut = |v: &[u8]| image::load_from_memory(v).unwrap().dimensions();
    let k = h.kucuk_resim("/r.png", 100).unwrap();
    assert_eq!(boyut(&k), (100, 50));
    assert_eq!(h.kucuk_resim("/r.png", 100).unwrap(), k);
    assert_eq!(h.oturum().resimler.sayi(), 1);
    // Yeniden adlandırma önbelleği korur, içerik değişince yenisi üretilir.
    h.ile(|u| u.yeniden_adlandir("/r.png", "r2.png")).unwrap();
    h.kucuk_resim("/r2.png", 100).unwrap();
    assert_eq!(h.oturum().resimler.sayi(), 1);
    let r2 = kaynak_dosya(&t, "r2.png", &png(300, 600));
    h.ekle("/", &[r2], Cakisma::Degistir, &mut |_| {}).unwrap();
    assert_eq!(boyut(&h.kucuk_resim("/r2.png", 100).unwrap()), (50, 100));
    for y in ["/sahte.jpg", "/m.mp4"] {
        assert_eq!(h.kucuk_resim(y, 100).unwrap_err().kod, "desteklenmiyor");
    }
}

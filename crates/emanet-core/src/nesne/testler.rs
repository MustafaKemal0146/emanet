// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only

use super::*;
use crate::anahtar::Anahtar32;
use proptest::prelude::*;

fn alt(tohum: u8) -> AltAnahtarlar {
    AltAnahtarlar::turet(&Anahtar32::yeni([tohum; 32]), &[tohum ^ 0x55; 16])
}

fn uv(ad: &str) -> UstVeri {
    UstVeri {
        ad: ad.into(),
        ust_dizin: NesneKimligi([1; 16]),
        boyut: 0,
        degistirilme: 1_765_000_000,
    }
}

fn yaz(a: &AltAnahtarlar, kimlik: NesneKimligi, icerik: &[u8], dolgulu: bool) -> Vec<u8> {
    nesne_yaz_bellekten(
        Vec::new(),
        a,
        NesneTuru::Dosya,
        kimlik,
        &uv("dosya.txt"),
        icerik,
        dolgulu,
    )
    .unwrap()
    .0
}

fn oku(a: &AltAnahtarlar, kimlik: &NesneKimligi, veri: &[u8]) -> Sonuc<Vec<u8>> {
    let o = NesneOkuyucu::ac(veri, a, NesneTuru::Dosya, Some(kimlik))?;
    Ok(o.hepsini_oku()?.to_vec())
}

/// Üst veri dahil düz metin akışının toplam uzunluğu `hedef` olsun diye içerik boyutu.
fn icerik_boyutu_toplam_icin(hedef: usize) -> usize {
    hedef - 4 - uv("dosya.txt").kodla().unwrap().len()
}

fn desen(n: usize) -> Vec<u8> {
    (0..n).map(|i| (i * 31 % 251) as u8).collect()
}

#[test]
fn sinir_boyutlari_gidis_donus() {
    let a = alt(1);
    let k = NesneKimligi::rastgele().unwrap();
    let mut boyutlar = vec![0, 1, 100];
    for toplam in [
        PARCA - 1,
        PARCA,
        PARCA + 1,
        2 * PARCA,
        2 * PARCA + 1,
        3 * PARCA,
    ] {
        boyutlar.push(icerik_boyutu_toplam_icin(toplam));
    }
    for n in boyutlar {
        let icerik = desen(n);
        let nesne = yaz(&a, k, &icerik, false);
        // Beklenen şifreli boyut: başlık + düz metin + parça başına etiket.
        let duz = n + 4 + uv("dosya.txt").kodla().unwrap().len();
        let parca_sayisi = duz.div_ceil(PARCA).max(1);
        assert_eq!(
            nesne.len(),
            BASLIK_UZUNLUK + duz + parca_sayisi * ETIKET,
            "boyut {n}"
        );
        assert_eq!(oku(&a, &k, &nesne).unwrap(), icerik, "boyut {n}");
    }
}

#[test]
fn ustveri_okunur() {
    let a = alt(2);
    let k = NesneKimligi::rastgele().unwrap();
    let nesne = yaz(&a, k, b"merhaba", false);
    let o = NesneOkuyucu::ac(&nesne[..], &a, NesneTuru::Dosya, Some(&k)).unwrap();
    assert_eq!(o.ustveri().ad, "dosya.txt");
    assert_eq!(o.ustveri().boyut, 7);
    assert_eq!(o.baslik().kimlik, k);
}

#[test]
fn her_bayti_bozmak_fark_edilir() {
    let a = alt(3);
    let k = NesneKimligi::rastgele().unwrap();
    let nesne = yaz(&a, k, b"gizli icerik", false);
    for i in 0..nesne.len() {
        for bit in [0x01u8, 0x80] {
            let mut bozuk = nesne.clone();
            bozuk[i] ^= bit;
            assert!(
                oku(&a, &k, &bozuk).is_err(),
                "bayt {i} bit {bit:#x} fark edilmedi"
            );
        }
    }
}

#[test]
fn cok_parcali_nesnede_kurcalama() {
    let a = alt(4);
    let k = NesneKimligi::rastgele().unwrap();
    let icerik = desen(3 * PARCA + 500);
    let nesne = yaz(&a, k, &icerik, false);
    let p = PARCA + ETIKET;
    let parca = |i: usize| BASLIK_UZUNLUK + i * p..BASLIK_UZUNLUK + (i + 1) * p;

    // Parçaların yer değiştirmesi.
    let mut takas = nesne.clone();
    let (b1, b2) = (nesne[parca(1)].to_vec(), nesne[parca(2)].to_vec());
    takas[parca(1)].copy_from_slice(&b2);
    takas[parca(2)].copy_from_slice(&b1);
    assert!(oku(&a, &k, &takas).is_err());

    // Ortadan parça silme.
    let mut silik = nesne[..parca(1).start].to_vec();
    silik.extend_from_slice(&nesne[parca(1).end..]);
    assert!(oku(&a, &k, &silik).is_err());

    // Parça çoğaltma.
    let mut cift = nesne[..parca(2).end].to_vec();
    cift.extend_from_slice(&nesne[parca(2)]);
    cift.extend_from_slice(&nesne[parca(2).end..]);
    assert!(oku(&a, &k, &cift).is_err());

    // Sondan kesme: her parça sınırında ve rastgele noktalarda.
    for son in [
        BASLIK_UZUNLUK,
        parca(0).end,
        parca(1).end,
        parca(2).end,
        nesne.len() - 1,
        nesne.len() - ETIKET,
        BASLIK_UZUNLUK + 10,
        0,
        50,
    ] {
        assert!(
            oku(&a, &k, &nesne[..son]).is_err(),
            "{son} baytta kesme fark edilmedi"
        );
    }

    // Sona çöp ekleme.
    let mut uzun = nesne.clone();
    uzun.push(0);
    assert!(oku(&a, &k, &uzun).is_err());
}

#[test]
fn kesme_okuma_sirasinda_da_yakalanir() {
    let a = alt(5);
    let k = NesneKimligi::rastgele().unwrap();
    let icerik = desen(3 * PARCA + 10);
    let nesne = yaz(&a, k, &icerik, false);
    // İlk iki parça sağlam, gerisi yok: açılış başarılı, okuma sonunda hata.
    let kesik = &nesne[..BASLIK_UZUNLUK + 2 * (PARCA + ETIKET)];
    let mut o = NesneOkuyucu::ac(kesik, &a, NesneTuru::Dosya, Some(&k)).unwrap();
    let mut cikti = Vec::new();
    assert!(io::copy(&mut o, &mut cikti).is_err());
}

#[test]
fn yanlis_anahtar_kimlik_ve_tur() {
    let a = alt(6);
    let b = alt(7);
    let k = NesneKimligi::rastgele().unwrap();
    let nesne = yaz(&a, k, b"veri", false);
    assert!(matches!(oku(&b, &k, &nesne), Err(Hata::Dogrulanamadi)));
    let baska = NesneKimligi::rastgele().unwrap();
    assert!(matches!(oku(&a, &baska, &nesne), Err(Hata::KimlikTutmuyor)));
    assert!(matches!(
        NesneOkuyucu::ac(&nesne[..], &a, NesneTuru::Dizin, None).map(|_| ()),
        Err(Hata::BilinmeyenTur(2))
    ));
}

#[test]
fn baska_nesnenin_basligini_takmak() {
    let a = alt(8);
    let k1 = NesneKimligi::rastgele().unwrap();
    let k2 = NesneKimligi::rastgele().unwrap();
    let n1 = yaz(&a, k1, b"birinci", false);
    let n2 = yaz(&a, k2, b"ikinci", false);
    let mut karisik = n2[..BASLIK_UZUNLUK].to_vec();
    karisik.extend_from_slice(&n1[BASLIK_UZUNLUK..]);
    assert!(oku(&a, &k2, &karisik).is_err());
    // Aynı kimlikle iki kez yazılan nesne: yeni tuz, farklı başlık özeti.
    let n1b = yaz(&a, k1, b"birinci", false);
    let o1 = NesneOkuyucu::ac(&n1[..], &a, NesneTuru::Dosya, None).unwrap();
    let o1b = NesneOkuyucu::ac(&n1b[..], &a, NesneTuru::Dosya, None).unwrap();
    assert_ne!(o1.baslik().ozet(), o1b.baslik().ozet());
}

#[test]
fn dolgu_boyutu_gizler_icerigi_bozmaz() {
    let a = alt(9);
    let k = NesneKimligi::rastgele().unwrap();
    let kisa = yaz(&a, k, b"a", true);
    let orta = yaz(&a, k, &desen(3000), true);
    assert_eq!(
        kisa.len(),
        orta.len(),
        "küçük dosyalar aynı boyutta görünmeli"
    );
    assert_eq!(oku(&a, &k, &kisa).unwrap(), b"a");
    assert_eq!(oku(&a, &k, &orta).unwrap(), desen(3000));
    let buyuk = desen(PARCA * 2 + 77);
    let n = yaz(&a, k, &buyuk, true);
    assert_eq!(oku(&a, &k, &n).unwrap(), buyuk);
}

#[test]
fn kaynak_boyutu_tutmazsa_hata() {
    let a = alt(10);
    let k = NesneKimligi::rastgele().unwrap();
    let mut u = uv("x");
    u.boyut = 10;
    let mut kisa: &[u8] = b"12345";
    assert!(nesne_yaz(Vec::new(), &a, NesneTuru::Dosya, k, &u, &mut kisa, false).is_err());
    let mut uzun: &[u8] = b"12345678901";
    assert!(nesne_yaz(Vec::new(), &a, NesneTuru::Dosya, k, &u, &mut uzun, false).is_err());
}

#[test]
fn bitirilmeyen_yazici_gecerli_nesne_birakmaz() {
    let a = alt(11);
    let k = NesneKimligi::rastgele().unwrap();
    let mut hedef = Vec::new();
    {
        let mut y = NesneYazici::yeni(&mut hedef, &a, NesneTuru::Dosya, k).unwrap();
        y.ekle(&desen(PARCA * 2)).unwrap();
        // bitir() çağrılmadı: süreç burada ölmüş gibi.
    }
    assert!(oku(&a, &k, &hedef).is_err());
}

#[test]
fn kimlik_adi_gidis_donus() {
    let k = NesneKimligi::rastgele().unwrap();
    let ad = k.ad();
    assert_eq!(ad.len(), 26);
    assert_eq!(NesneKimligi::addan(&ad), Some(k));
    assert_eq!(NesneKimligi::addan(&ad[..25]), None);
    assert_eq!(NesneKimligi::addan(&ad.to_uppercase()), None);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(24))]
    #[test]
    fn rastgele_icerik_gidis_donus(icerik in proptest::collection::vec(any::<u8>(), 0..200_000), dolgulu in any::<bool>()) {
        let a = alt(12);
        let k = NesneKimligi::rastgele().unwrap();
        let nesne = yaz(&a, k, &icerik, dolgulu);
        prop_assert_eq!(oku(&a, &k, &nesne).unwrap(), icerik);
    }

    #[test]
    fn rastgele_bozuk_girdi_cokertmez(v in proptest::collection::vec(any::<u8>(), 0..400)) {
        let a = alt(13);
        let mut v = v;
        if v.len() >= 8 { v[..8].copy_from_slice(b"MKC\x01\x02\x01\x00\x00"); }
        let _ = oku(&a, &NesneKimligi([0; 16]), &v);
    }
}

/// Fuzz bulgusu: üst veride dev bir boyut yazan (kimliği doğrulanmış) nesne, okuyucuya o
/// boyutta bellek ayırtıp süreci düşürmemeli; içerik kısa olduğu için hata vermeli.
#[test]
fn dev_boyutlu_ust_veri_bellek_ayirtmaz() {
    let a = alt(4);
    let k = NesneKimligi([8; 16]);
    let mut u = uv("dev.bin");
    u.boyut = 0xf337_0000_0000;
    let kod = u.kodla().unwrap();
    let mut y = NesneYazici::yeni(Vec::new(), &a, NesneTuru::Dosya, k).unwrap();
    y.ekle(&(kod.len() as u32).to_le_bytes()).unwrap();
    y.ekle(&kod).unwrap();
    y.ekle(b"yalnizca birkac bayt").unwrap();
    let veri = y.bitir().unwrap().0;
    assert!(matches!(oku(&a, &k, &veri), Err(Hata::BozukBicim(_))));
}

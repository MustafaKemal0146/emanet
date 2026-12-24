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

// ---- Rastgele erişim ----

use std::io::{Cursor, Seek, SeekFrom};

fn eris(
    a: &AltAnahtarlar,
    kimlik: &NesneKimligi,
    veri: &[u8],
) -> Sonuc<NesneErisim<Cursor<Vec<u8>>>> {
    NesneErisim::ac(
        Cursor::new(veri.to_vec()),
        a,
        NesneTuru::Dosya,
        Some(kimlik),
    )
}

fn eris_hepsi(e: &mut NesneErisim<Cursor<Vec<u8>>>) -> io::Result<Vec<u8>> {
    let mut v = Vec::new();
    e.seek(SeekFrom::Start(0))?;
    e.read_to_end(&mut v)?;
    Ok(v)
}

/// İçerik ve düz metin akışı için sınırdaki bütün boyutlar.
fn sinir_boyutlari() -> Vec<usize> {
    let mut b = vec![0, 1, 4000, PARCA - 1, PARCA, PARCA + 1, 2 * PARCA];
    for toplam in [PARCA, 2 * PARCA] {
        for fark in [-1i64, 0, 1] {
            b.push(icerik_boyutu_toplam_icin((toplam as i64 + fark) as usize));
        }
    }
    b
}

#[test]
fn erisim_sinir_boyutlari() {
    let a = alt(21);
    let k = NesneKimligi([4; 16]);
    for n in sinir_boyutlari() {
        for dolgulu in [false, true] {
            let icerik = desen(n);
            let nesne = yaz(&a, k, &icerik, dolgulu);
            let mut e = eris(&a, &k, &nesne).unwrap();
            assert_eq!(e.boyut(), n as u64);
            assert_eq!(e.ustveri().ad, "dosya.txt");
            assert_eq!(eris_hepsi(&mut e).unwrap(), icerik, "boyut {n} {dolgulu}");
            // Sondan bir bayt, sonun kendisi ve sonrası.
            let mut b = [0u8; 8];
            if n > 0 {
                e.seek(SeekFrom::End(-1)).unwrap();
                assert_eq!(e.read(&mut b).unwrap(), 1);
                assert_eq!(b[0], icerik[n - 1]);
            }
            assert_eq!(e.read(&mut b).unwrap(), 0, "dolgu içerik sayılmaz");
            e.seek(SeekFrom::Start(n as u64 + 1000)).unwrap();
            assert_eq!(e.read(&mut b).unwrap(), 0);
            assert!(e.seek(SeekFrom::End(-(n as i64) - 1)).is_err());
        }
    }
}

#[test]
fn erisim_kesik_dosyayi_acilista_reddeder() {
    let a = alt(22);
    let k = NesneKimligi([5; 16]);
    let parcali = PARCA + ETIKET;
    for dolgulu in [false, true] {
        let nesne = yaz(&a, k, &desen(3 * PARCA + 100), dolgulu);
        let mut kesimler = vec![0, 50, BASLIK_UZUNLUK, BASLIK_UZUNLUK + 1];
        for p in 1..=3 {
            let s = BASLIK_UZUNLUK + p * parcali;
            // Tam parça sınırında kesme: kalan parçaların hepsi tek başına geçerlidir.
            kesimler.extend([s - 1, s, s + 1, s + ETIKET - 1, s + ETIKET]);
        }
        kesimler.push(nesne.len() - 1);
        for kes in kesimler {
            assert!(eris(&a, &k, &nesne[..kes]).is_err(), "kesim {kes}");
        }
        // Sona eklenen bayt da kabul edilmez.
        let mut uzun = nesne.clone();
        uzun.push(0);
        assert!(eris(&a, &k, &uzun).is_err());
    }
}

#[test]
fn erisim_bozuk_parca_yalniz_kendisini_etkiler() {
    let a = alt(23);
    let k = NesneKimligi([6; 16]);
    let icerik = desen(3 * PARCA + 100);
    let mut nesne = yaz(&a, k, &icerik, false);
    // Ortadaki (ikinci) parçada tek bit.
    nesne[BASLIK_UZUNLUK + PARCA + ETIKET + 10] ^= 1;
    let mut e = eris(&a, &k, &nesne).unwrap();
    let mut b = vec![0u8; 100];
    e.read_exact(&mut b).unwrap();
    assert_eq!(b, icerik[..100]);
    e.seek(SeekFrom::Start(PARCA as u64 + 50)).unwrap();
    let h = e.read(&mut b).unwrap_err();
    assert_eq!(h.kind(), io::ErrorKind::InvalidData);
    // Hata tampona doğrulanmamış veri bırakmaz; yeniden deneme de hata verir.
    assert!(e.read(&mut b).is_err());
    let son = icerik.len() - 100;
    e.seek(SeekFrom::Start(son as u64)).unwrap();
    e.read_exact(&mut b).unwrap();
    assert_eq!(b, icerik[son..]);
    // İlk ve son parça açılışta doğrulanır.
    for i in [BASLIK_UZUNLUK + 3, nesne.len() - 1, 30] {
        let mut n2 = yaz(&a, k, &icerik, false);
        n2[i] ^= 0x80;
        assert!(eris(&a, &k, &n2).is_err(), "bayt {i}");
    }
}

#[test]
fn erisim_parca_yer_degistirme_ve_yanlis_kimlik() {
    let a = alt(24);
    let k = NesneKimligi([7; 16]);
    let mut nesne = yaz(&a, k, &desen(4 * PARCA), false);
    let p = PARCA + ETIKET;
    let (b1, b2) = (BASLIK_UZUNLUK + p, BASLIK_UZUNLUK + 2 * p);
    let ikinci = nesne[b1..b1 + p].to_vec();
    nesne.copy_within(b2..b2 + p, b1);
    nesne[b2..b2 + p].copy_from_slice(&ikinci);
    let mut e = eris(&a, &k, &nesne).unwrap();
    assert!(eris_hepsi(&mut e).is_err());
    let nesne = yaz(&a, k, b"x", false);
    assert!(matches!(
        eris(&a, &NesneKimligi([8; 16]), &nesne),
        Err(Hata::KimlikTutmuyor)
    ));
    assert!(matches!(
        eris(&alt(25), &k, &nesne),
        Err(Hata::Dogrulanamadi)
    ));
}

#[test]
fn erisim_uzunluk_ustveriyle_tutmali() {
    // Doğru anahtarla yazılmış ama boyutu içerikle tutmayan nesneler.
    let a = alt(26);
    let k = NesneKimligi([9; 16]);
    for (yazan, gercek) in [(10u64, 9usize), (10, 11), (u64::MAX, 10), (0, 1)] {
        let mut u = uv("a");
        u.boyut = yazan;
        let uv = u.kodla().unwrap();
        let mut y = NesneYazici::yeni(Vec::new(), &a, NesneTuru::Dosya, k).unwrap();
        y.ekle(&(uv.len() as u32).to_le_bytes()).unwrap();
        y.ekle(&uv).unwrap();
        y.ekle(&vec![1u8; gercek]).unwrap();
        let (nesne, _) = y.bitir().unwrap();
        assert!(
            matches!(eris(&a, &k, &nesne), Err(Hata::BozukBicim(_))),
            "{yazan} {gercek}"
        );
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(48))]
    /// Rastgele erişim her zaman ardışık okuyucunun verdiği baytları verir.
    #[test]
    fn erisim_ardisikla_ayni(
        n in 0usize..(3 * PARCA + 200),
        dolgulu: bool,
        okumalar in proptest::collection::vec((0usize..(3 * PARCA + 300), 0usize..(PARCA + 50)), 1..12),
    ) {
        let a = alt(27);
        let k = NesneKimligi([10; 16]);
        let nesne = yaz(&a, k, &desen(n), dolgulu);
        let ardisik = oku(&a, &k, &nesne).unwrap();
        let mut e = eris(&a, &k, &nesne).unwrap();
        for (bas, uzunluk) in okumalar {
            e.seek(SeekFrom::Start(bas as u64)).unwrap();
            let mut v = Vec::new();
            (&mut e).take(uzunluk as u64).read_to_end(&mut v).unwrap();
            let b = bas.min(n);
            prop_assert_eq!(&v[..], &ardisik[b..(b + uzunluk).min(n)]);
        }
        prop_assert_eq!(eris_hepsi(&mut e).unwrap(), ardisik);
    }

    /// Rastgele kesme ya da tek bit bozma hiçbir zaman yanlış veri verdirmez.
    #[test]
    fn erisim_bozulma_fark_edilir(n in 0usize..(2 * PARCA + 200), yer: u32, bit in 0u8..8, kes: bool) {
        let a = alt(28);
        let k = NesneKimligi([11; 16]);
        let mut nesne = yaz(&a, k, &desen(n), false);
        let i = yer as usize % nesne.len();
        if kes {
            nesne.truncate(i);
            prop_assert!(eris(&a, &k, &nesne).is_err());
        } else {
            nesne[i] ^= 1 << bit;
            let hepsi = eris(&a, &k, &nesne).map_err(io::Error::from).and_then(|mut e| eris_hepsi(&mut e));
            prop_assert!(hepsi.is_err());
        }
    }
}

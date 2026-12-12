// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only

//! Ayrıştırıcı sağlamlığı: rastgele ya da bozulmuş baytlar hiçbir ayrıştırıcıyı çökertmez
//! (TASARIM.md §13, bulanıklaştırma maddesinin kararlı Rust'ta çalışan karşılığı).
//! Geçerli bir nesnenin bozulmuş hâli ayrıca hiçbir zaman "geçerli" sayılmaz.

use emanet_core::anahtar::Anahtar32;
use emanet_core::nesne::nesne_yaz_bellekten;
use emanet_core::ortak::OrtakBaslik;
use emanet_core::ustveri::{kayitlari_coz, DizinKaydi};
use emanet_core::{
    AltAnahtarlar, KasaBasligi, KayitTuru, KdfParametreleri, KurtarmaAnahtari, NesneBasligi,
    NesneKimligi, NesneOkuyucu, NesneTuru, Sifre, UstVeri,
};
use proptest::prelude::*;

fn alt() -> AltAnahtarlar {
    AltAnahtarlar::turet(&Anahtar32::yeni([9; 32]), &[3; 16])
}

fn gecerli_nesne(tur: NesneTuru, icerik: &[u8]) -> (NesneKimligi, Vec<u8>) {
    let k = NesneKimligi([5; 16]);
    let uv = UstVeri {
        ad: "ağaç.txt".into(),
        ust_dizin: NesneKimligi([1; 16]),
        boyut: icerik.len() as u64,
        degistirilme: 1_765_000_000,
    };
    let v = nesne_yaz_bellekten(Vec::new(), &alt(), tur, k, &uv, icerik, false)
        .unwrap()
        .0;
    (k, v)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(512))]

    #[test]
    fn rastgele_baytlar_cokertmez(veri in proptest::collection::vec(any::<u8>(), 0..600)) {
        let _ = KasaBasligi::ayristir(&veri);
        let _ = NesneBasligi::ayristir(&veri, NesneTuru::Dosya);
        let _ = NesneBasligi::ayristir(&veri, NesneTuru::Dizin);
        let _ = OrtakBaslik::ayristir(&veri, 1, 0xffff);
        let _ = UstVeri::coz(&veri);
        let _ = kayitlari_coz(&veri);
        let _ = KurtarmaAnahtari::ayristir(&String::from_utf8_lossy(&veri));
        let _ = NesneOkuyucu::ac(&veri[..], &alt(), NesneTuru::Dosya, None)
            .and_then(|o| o.hepsini_oku());
    }

    #[test]
    fn mkc_onekli_rastgele_govde(govde in proptest::collection::vec(any::<u8>(), 0..400)) {
        // Sihirli baytları doğru olan, gerisi çöp veriler ayrıştırıcının derinine iner.
        let (_, gecerli) = gecerli_nesne(NesneTuru::Dosya, b"x");
        let mut v = gecerli[..8].to_vec();
        v.extend_from_slice(&govde);
        let _ = NesneBasligi::ayristir(&v, NesneTuru::Dosya);
        let _ = NesneOkuyucu::ac(&v[..], &alt(), NesneTuru::Dosya, None)
            .and_then(|o| o.hepsini_oku());
    }

    #[test]
    fn bozulmus_nesne_reddedilir(
        icerik in proptest::collection::vec(any::<u8>(), 0..3000),
        konum in any::<prop::sample::Index>(),
        xor in 1u8..=255,
        kes in any::<bool>(),
    ) {
        let (k, mut v) = gecerli_nesne(NesneTuru::Dosya, &icerik);
        let i = konum.index(v.len());
        if kes {
            v.truncate(i);
        } else {
            v[i] ^= xor;
        }
        let sonuc = NesneOkuyucu::ac(&v[..], &alt(), NesneTuru::Dosya, Some(&k))
            .and_then(|o| o.hepsini_oku());
        prop_assert!(sonuc.is_err(), "bozulmuş nesne kabul edildi (konum {i}, kes {kes})");
    }

    #[test]
    fn dizin_kayitlari_gidis_donus(adlar in proptest::collection::vec("[a-zçğıöşü0-9 ._-]{1,40}", 0..20)) {
        let kayitlar: Vec<DizinKaydi> = adlar
            .iter()
            .enumerate()
            .map(|(i, ad)| DizinKaydi {
                tur: if i % 2 == 0 { KayitTuru::Dosya } else { KayitTuru::Dizin },
                kimlik: NesneKimligi([i as u8 + 1; 16]),
                boyut: i as u64 * 1000,
                degistirilme: i as i64,
                baslik_ozeti: [i as u8; 32],
                ad: ad.clone(),
            })
            .collect();
        let kod = emanet_core::ustveri::kayitlari_kodla(&kayitlar).unwrap();
        prop_assert_eq!(kayitlari_coz(&kod).unwrap(), kayitlar);
    }
}

#[test]
fn kasa_basligi_her_bayt_bozulunca_acilmaz() {
    let p = KdfParametreleri {
        bellek_kib: 8 * 1024,
        tekrar: 1,
        paralellik: 1,
    };
    let sinir = emanet_core::KdfSinirlari {
        en_az_bellek_kib: 8 * 1024,
        en_az_tekrar: 1,
        en_cok_bellek_kib: 8 * 1024,
        en_cok_tekrar: 1,
        en_cok_paralellik: 1,
    };
    let sifre = Sifre::yeni("doğru at pil zımba");
    let (baslik, _mk) = KasaBasligi::olustur(&sifre, p, &sinir, false, None).unwrap();
    let b = baslik.baytlar();
    for i in 0..b.len() {
        let mut v = b.clone();
        v[i] ^= 0x01;
        let acildi = KasaBasligi::ayristir(&v)
            .and_then(|h| h.sifre_ile_ac(&sifre, &sinir))
            .is_ok();
        assert!(!acildi, "bayt {i} bozulduğu hâlde başlık açıldı");
    }
}

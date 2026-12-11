// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only

//! Özellik tabanlı test: rastgele işlem dizileri basit bir bellek modeliyle karşılaştırılır.

#![allow(clippy::map_entry)]

mod ortak;

use std::collections::BTreeMap;

use ortak::*;
use proptest::prelude::*;

type Model = BTreeMap<String, Option<Vec<u8>>>;

const ADLAR: &[&str] = &["a", "Belge.txt", "çiğ", "Şube 2", "x.y"];

#[derive(Debug, Clone)]
enum Islem {
    Ekle(usize, usize, usize),
    Klasor(usize, usize),
    Sil(usize),
    Tasi(usize, usize, usize),
    YenidenAc,
}

fn islem() -> impl Strategy<Value = Islem> {
    prop_oneof![
        3 => (0..8usize, 0..ADLAR.len(), 0..70_000usize).prop_map(|(d, a, b)| Islem::Ekle(d, a, b)),
        2 => (0..8usize, 0..ADLAR.len()).prop_map(|(d, a)| Islem::Klasor(d, a)),
        1 => (0..16usize).prop_map(Islem::Sil),
        2 => (0..16usize, 0..8usize, 0..ADLAR.len()).prop_map(|(s, d, a)| Islem::Tasi(s, d, a)),
        1 => Just(Islem::YenidenAc),
    ]
}

fn klasorler(m: &Model) -> Vec<String> {
    let mut v = vec!["/".to_string()];
    v.extend(
        m.iter()
            .filter(|(_, x)| x.is_none())
            .map(|(k, _)| k.clone()),
    );
    v
}

fn katil(d: &str, a: &str) -> String {
    format!("{}/{}", d.trim_end_matches('/'), a)
}

fn alti_mi(yol: &str, ust: &str) -> bool {
    yol == ust || yol.starts_with(&format!("{ust}/"))
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 12, ..ProptestConfig::default() })]

    #[test]
    fn rastgele_islemler_modelle_tutarli(islemler in prop::collection::vec(islem(), 1..14)) {
        let tmp = tempfile::tempdir().unwrap();
        let kl = tmp.path().join("kasa");
        let mut k = yeni_kasa(&kl);
        let mut m = Model::new();
        for (sira, i) in islemler.iter().enumerate() {
            match i {
                Islem::Ekle(d, a, boyut) => {
                    let ks = klasorler(&m);
                    let yol = katil(&ks[d % ks.len()], ADLAR[*a]);
                    let veri: Vec<u8> = (0..*boyut).map(|j| (j * 7 + sira) as u8).collect();
                    let mut r = &veri[..];
                    let s = k.ekle(&yol, &mut r, veri.len() as u64, 0, false);
                    if m.contains_key(&yol) {
                        prop_assert!(s.is_err());
                    } else {
                        s.unwrap();
                        m.insert(yol, Some(veri));
                    }
                }
                Islem::Klasor(d, a) => {
                    let ks = klasorler(&m);
                    let yol = katil(&ks[d % ks.len()], ADLAR[*a]);
                    let s = k.klasor_olustur(&yol);
                    if m.contains_key(&yol) {
                        prop_assert!(s.is_err());
                    } else {
                        s.unwrap();
                        m.insert(yol, None);
                    }
                }
                Islem::Sil(s) => {
                    if m.is_empty() { continue; }
                    let yol = m.keys().nth(s % m.len()).unwrap().clone();
                    k.sil(&yol, true).unwrap();
                    m.retain(|p, _| !alti_mi(p, &yol));
                }
                Islem::Tasi(s, d, a) => {
                    if m.is_empty() { continue; }
                    let kaynak = m.keys().nth(s % m.len()).unwrap().clone();
                    let ks = klasorler(&m);
                    let hedef = katil(&ks[d % ks.len()], ADLAR[*a]);
                    let sonuc = k.tasi(&kaynak, &hedef);
                    let kendi_icine = m[&kaynak].is_none() && alti_mi(&hedef, &kaynak);
                    if kaynak == hedef {
                        // Aynı yere taşımak: ya hata ya değişiklik yok.
                        continue;
                    }
                    if m.contains_key(&hedef) || kendi_icine {
                        prop_assert!(sonuc.is_err(), "{kaynak} -> {hedef}");
                    } else {
                        sonuc.unwrap();
                        let tasinan: Vec<_> = m.iter().filter(|(p, _)| alti_mi(p, &kaynak))
                            .map(|(p, v)| (p.clone(), v.clone())).collect();
                        for (p, v) in tasinan {
                            m.remove(&p);
                            m.insert(format!("{hedef}{}", &p[kaynak.len()..]), v);
                        }
                    }
                }
                Islem::YenidenAc => {
                    drop(k);
                    k = ac(&kl);
                    prop_assert_eq!(k.acilis_raporu().sahipsiz, 0);
                }
            }
            prop_assert_eq!(&goruntu(&k), &m, "işlem {}: {:?}", sira, i);
        }
        drop(k);
        let k = ac(&kl);
        prop_assert_eq!(&goruntu(&k), &m);
        prop_assert_eq!(k.acilis_raporu().sahipsiz, 0);
    }
}

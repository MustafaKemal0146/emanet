// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only

//! Kasa içi adlar ve yollar.
//!
//! Adlar NFC biçiminde saklanır (TASARIM.md §4.5'teki şifre kuralıyla aynı gerekçe: aynı
//! görünen ad Windows ve Linux'ta aynı baytlara dönüşsün). Bir dosya dışa aktarıldığında
//! hem Windows'ta hem Linux'ta yazılabilmesi için iki sistemin ortak kuralları uygulanır.
//! Aynı klasörde büyük/küçük harf farkıyla iki kayıt olamaz (exFAT ve NTFS harf duyarsızdır).

use unicode_normalization::UnicodeNormalization;

use crate::hata::{KasaHatasi, KasaSonuc};

/// Bir adın en çok karakter sayısı (exFAT sınırı).
pub const EN_UZUN: usize = 255;

const WINDOWS_YASAK: &[char] = &['<', '>', ':', '"', '|', '?', '*', '/', '\\'];
const WINDOWS_AYRILMIS: &[&str] = &[
    "con", "prn", "aux", "nul", "com1", "com2", "com3", "com4", "com5", "com6", "com7", "com8",
    "com9", "lpt1", "lpt2", "lpt3", "lpt4", "lpt5", "lpt6", "lpt7", "lpt8", "lpt9",
];

/// Adı denetler ve NFC biçimine çevirir.
pub fn denetle(ad: &str) -> KasaSonuc<String> {
    let ad: String = ad.nfc().collect();
    if ad.is_empty() {
        return Err(KasaHatasi::GecersizAd("ad boş olamaz"));
    }
    if ad == "." || ad == ".." {
        return Err(KasaHatasi::GecersizAd(
            "\".\" ve \"..\" ad olarak kullanılamaz",
        ));
    }
    if ad.chars().count() > EN_UZUN {
        return Err(KasaHatasi::GecersizAd("ad en çok 255 karakter olabilir"));
    }
    if ad.chars().any(|c| c.is_control()) {
        return Err(KasaHatasi::GecersizAd("ad denetim karakteri içeremez"));
    }
    if ad.chars().any(|c| WINDOWS_YASAK.contains(&c)) {
        return Err(KasaHatasi::GecersizAd(
            "ad şu karakterleri içeremez: < > : \" | ? * / \\",
        ));
    }
    if ad.ends_with(' ') || ad.ends_with('.') {
        return Err(KasaHatasi::GecersizAd("ad boşluk ya da nokta ile bitemez"));
    }
    let govde = ad.split('.').next().unwrap_or("").trim_end().to_lowercase();
    if WINDOWS_AYRILMIS.contains(&govde.as_str()) {
        return Err(KasaHatasi::GecersizAd(
            "bu ad Windows'ta ayrılmış (CON, NUL, COM1 gibi)",
        ));
    }
    Ok(ad)
}

/// İki ad aynı kayda mı işaret eder (harf duyarsız)?
pub fn ayni(a: &str, b: &str) -> bool {
    a == b || a.to_lowercase() == b.to_lowercase()
}

/// `/a/b/c` biçimindeki kasa yolunu parçalara ayırır. Boş parçalar yok sayılır; `""` ve
/// `"/"` kök klasördür (boş liste). Ters bölü de ayraç sayılır.
pub fn parcala(yol: &str) -> KasaSonuc<Vec<String>> {
    yol.split(['/', '\\'])
        .filter(|p| !p.is_empty())
        .map(denetle)
        .collect()
}

/// Parçalardan görüntülenecek yol üretir.
pub fn birlestir(parcalar: &[String]) -> String {
    format!("/{}", parcalar.join("/"))
}

/// Ad çakışırsa "ad (2).uzantı" biçiminde boş bir ad bulur.
pub fn bos_ad(ad: &str, var_mi: impl Fn(&str) -> bool) -> String {
    if !var_mi(ad) {
        return ad.to_string();
    }
    let (govde, uzanti) = match ad.rfind('.') {
        Some(i) if i > 0 => (&ad[..i], &ad[i..]),
        _ => (ad, ""),
    };
    (2..)
        .map(|n| format!("{govde} ({n}){uzanti}"))
        .find(|a| !var_mi(a))
        .unwrap_or_else(|| ad.to_string())
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn gecerli_ve_gecersiz_adlar() {
        for iyi in [
            "Belge.pdf",
            "Çiğdem'in ÖDEVİ şğü.txt",
            "日本語",
            "a b",
            ".gizli",
            "x",
        ] {
            assert!(denetle(iyi).is_ok(), "{iyi}");
        }
        for kotu in [
            "",
            ".",
            "..",
            "a/b",
            "a\\b",
            "a:b",
            "soru?",
            "yıldız*",
            "son.",
            "son ",
            "CON",
            "nul.txt",
            "Com1",
            "sat\nır",
            "nul\0",
            "a<b",
        ] {
            assert!(denetle(kotu).is_err(), "{kotu:?}");
        }
        assert!(denetle(&"a".repeat(255)).is_ok());
        assert!(denetle(&"ş".repeat(256)).is_err());
        assert!(denetle("console").is_ok());
    }

    #[test]
    fn nfc_ve_harf_duyarsizlik() {
        // "ş" ayrık biçimde (s + birleşik çengel) yazılmış.
        let ayrik = "s\u{0327}eker";
        assert_eq!(denetle(ayrik).unwrap(), "şeker");
        assert!(ayni("Belge.TXT", "belge.txt"));
        assert!(!ayni("a", "b"));
    }

    #[test]
    fn yol_parcalama() {
        assert!(parcala("/").unwrap().is_empty());
        assert!(parcala("").unwrap().is_empty());
        assert_eq!(parcala("/a//b/").unwrap(), vec!["a", "b"]);
        assert_eq!(parcala("a\\b").unwrap(), vec!["a", "b"]);
        assert!(parcala("/a/../b").is_err());
        assert_eq!(birlestir(&["a".into(), "b".into()]), "/a/b");
        assert_eq!(birlestir(&[]), "/");
    }

    #[test]
    fn bos_ad_bulma() {
        let var = ["rapor.pdf", "rapor (2).pdf"];
        assert_eq!(bos_ad("rapor.pdf", |a| var.contains(&a)), "rapor (3).pdf");
        assert_eq!(bos_ad("yeni", |_| false), "yeni");
        assert_eq!(bos_ad(".gizli", |a| a == ".gizli"), ".gizli (2)");
    }
}

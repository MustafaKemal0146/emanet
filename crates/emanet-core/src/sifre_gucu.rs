// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only

//! Şifre gücünün **kaba** tahmini (TASARIM.md §4.4). Zayıf şifre engellenmez, yalnızca
//! uyarılır. Bu tahmin bir ölçüm değildir: saldırganın saniyede 1.000 deneme yaptığı
//! varsayılır (belgedeki tabloyla aynı varsayım) ve bilinen kalıplar (yaygın şifreler,
//! "kelime + yıl", tekrar eden ya da sıralı karakterler) cezalandırılır.

/// Güç seviyesi.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Seviye {
    /// Dakikalar ya da saatler içinde kırılabilir.
    CokZayif,
    /// Günler ya da aylar içinde kırılabilir.
    Zayif,
    /// Yıllar sürer ama güçlü bir saldırgan için ulaşılabilir.
    Orta,
    /// Pratikte kırılamaz.
    Guclu,
}

/// Tahmin sonucu.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tahmin {
    /// Yaklaşık entropi (bit).
    pub bit: f64,
    /// Saniyede 1.000 denemeyle, olasılıkların yarısını denemek için gereken süre (saniye).
    pub saniye: f64,
    /// Seviye.
    pub seviye: Seviye,
}

/// Belgedeki varsayım: saniyede 1.000 deneme.
pub const SANIYEDE_DENEME: f64 = 1000.0;

const YAYGIN: &[&str] = &[
    "123456",
    "123456789",
    "12345678",
    "1234567890",
    "111111",
    "000000",
    "qwerty",
    "qwerty123",
    "password",
    "parola",
    "sifre",
    "şifre",
    "sifre123",
    "abc123",
    "asdasd",
    "asdfgh",
    "123123",
    "galatasaray",
    "fenerbahce",
    "fenerbahçe",
    "besiktas",
    "beşiktaş",
    "trabzonspor",
    "ankara",
    "istanbul",
    "türkiye",
    "turkiye",
    "mustafa",
    "mehmet",
    "ahmet",
    "ayşe",
    "fatma",
    "emanet",
    "iloveyou",
    "admin",
    "letmein",
    "welcome",
    "dragon",
    "monkey",
    "football",
];

fn havuz(sifre: &str) -> f64 {
    let (mut kucuk, mut buyuk, mut rakam, mut sembol, mut diger) =
        (false, false, false, false, false);
    for c in sifre.chars() {
        if c.is_ascii_lowercase() || "çğıöşü".contains(c) {
            kucuk = true;
        } else if c.is_ascii_uppercase() || "ÇĞİÖŞÜ".contains(c) {
            buyuk = true;
        } else if c.is_ascii_digit() {
            rakam = true;
        } else if c.is_ascii() {
            sembol = true;
        } else {
            diger = true;
        }
    }
    let mut h = 0.0;
    if kucuk {
        h += 32.0;
    }
    if buyuk {
        h += 32.0;
    }
    if rakam {
        h += 10.0;
    }
    if sembol {
        h += 33.0;
    }
    if diger {
        h += 100.0;
    }
    h
}

/// Şifrenin kaba güç tahmini.
pub fn tahmin(sifre: &str) -> Tahmin {
    let kucuk: String = sifre.to_lowercase();
    let karakterler: Vec<char> = sifre.chars().collect();
    let n = karakterler.len() as f64;

    let bit = if karakterler.is_empty() {
        0.0
    } else if YAYGIN.iter().any(|y| kucuk == *y) {
        // Yaygın şifre listelerinin başında: ilk birkaç bin denemede bulunur.
        10.0
    } else if karakterler.iter().all(|&c| c == karakterler[0]) {
        // "aaaaaaa": uzunluk ve tek karakter.
        (n.log2() + 7.0).max(1.0)
    } else if sirali(&karakterler) {
        n.log2() + 8.0
    } else if let Some(b) = kelime_ve_sayi(&kucuk) {
        b
    } else {
        let kelimeler = sifre
            .split(|c: char| c.is_whitespace() || c == '-' || c == '.' || c == '_')
            .filter(|k| !k.is_empty())
            .count();
        let karakter_tahmini = n * havuz(sifre).log2();
        if kelimeler >= 3 {
            // Kelimelerden oluşan parola: kelime başına ~11 bit (yaygın kelimeler varsayımı;
            // gerçekten rastgele seçilmiş 7.776'lık listede 12,9 bit). İhtiyatlı olan alınır.
            karakter_tahmini.min(kelimeler as f64 * 11.0)
        } else {
            // Karakter dağılımı insan seçimi olduğu için yarı yarıya indirim.
            karakter_tahmini * 0.6
        }
    };
    let saniye = 2f64.powf(bit) / 2.0 / SANIYEDE_DENEME;
    let seviye = if bit < 30.0 {
        Seviye::CokZayif
    } else if bit < 45.0 {
        Seviye::Zayif
    } else if bit < 60.0 {
        Seviye::Orta
    } else {
        Seviye::Guclu
    };
    Tahmin {
        bit,
        saniye,
        seviye,
    }
}

fn sirali(k: &[char]) -> bool {
    if k.len() < 3 {
        return false;
    }
    let artan = k.windows(2).all(|w| (w[1] as i64) - (w[0] as i64) == 1);
    let azalan = k.windows(2).all(|w| (w[0] as i64) - (w[1] as i64) == 1);
    artan || azalan
}

/// "mustafa2003", "Ankara06!" gibi: harflerden oluşan bir kelime, ardından en çok 4 rakam
/// ve en çok 1 sembol. Sözlük (~10⁵ kelime) × sayı × küçük değişiklikler ≈ 2²⁸.
fn kelime_ve_sayi(k: &str) -> Option<f64> {
    let harf_sonu = k.find(|c: char| !c.is_alphabetic())?;
    if harf_sonu < 3 {
        return None;
    }
    let geri = &k[harf_sonu..];
    let rakam = geri.chars().take_while(char::is_ascii_digit).count();
    let sembol = geri.chars().count() - rakam;
    if rakam <= 4 && sembol <= 1 && geri.chars().skip(rakam).all(|c| !c.is_alphanumeric()) {
        Some(28.0)
    } else {
        None
    }
}

/// Saniyeyi Türkçe, okunur bir süreye çevirir ("yaklaşık 3 gün").
pub fn sure_metni(saniye: f64) -> String {
    const DAKIKA: f64 = 60.0;
    const SAAT: f64 = 3600.0;
    const GUN: f64 = 86_400.0;
    const YIL: f64 = 31_557_600.0;
    if saniye < 1.0 {
        "bir saniyeden kısa".into()
    } else if saniye < DAKIKA {
        format!("yaklaşık {:.0} saniye", saniye)
    } else if saniye < SAAT {
        format!("yaklaşık {:.0} dakika", saniye / DAKIKA)
    } else if saniye < GUN {
        format!("yaklaşık {:.0} saat", saniye / SAAT)
    } else if saniye < YIL {
        format!("yaklaşık {:.0} gün", saniye / GUN)
    } else if saniye < YIL * 1e6 {
        format!("yaklaşık {:.0} yıl", saniye / YIL)
    } else {
        "milyonlarca yıl".into()
    }
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn belgedeki_ornekler() {
        assert_eq!(tahmin("Mustafa2003").seviye, Seviye::CokZayif);
        assert_eq!(tahmin("123456").seviye, Seviye::CokZayif);
        assert_eq!(tahmin("aaaaaaaaaaaa").seviye, Seviye::CokZayif);
        assert_eq!(tahmin("abcdefgh").seviye, Seviye::CokZayif);
        assert_eq!(tahmin("").seviye, Seviye::CokZayif);
        assert!(tahmin("kx7q2m9a").seviye <= Seviye::Zayif);
        assert_eq!(
            tahmin("kelebek masa yorgan çınar pusula").seviye,
            Seviye::Orta
        );
        assert_eq!(
            tahmin("kelebek masa yorgan çınar pusula fener").seviye,
            Seviye::Guclu
        );
        assert_eq!(tahmin("T9#vq!2Lp@8sWz4&").seviye, Seviye::Guclu);
    }

    #[test]
    fn sure_metinleri() {
        assert_eq!(sure_metni(0.5), "bir saniyeden kısa");
        assert_eq!(sure_metni(7200.0), "yaklaşık 2 saat");
        assert_eq!(sure_metni(1e30), "milyonlarca yıl");
    }
}

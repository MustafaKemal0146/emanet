// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only

//! İki base32 alfabesi:
//!
//! * RFC 4648, **küçük harf ve dolgusuz** (`a-z`, `2-7`): nesne dosya adları.
//! * Crockford base32 (`0-9`, `A-Z` eksi `I L O U`): kurtarma anahtarı.

const RFC4648: &[u8; 32] = b"abcdefghijklmnopqrstuvwxyz234567";
const CROCKFORD: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";

fn kodla(veri: &[u8], alfabe: &[u8; 32]) -> String {
    let mut cikti = String::with_capacity(veri.len().div_ceil(5) * 8);
    let mut tampon: u32 = 0;
    let mut bit = 0u32;
    for &b in veri {
        tampon = (tampon << 8) | u32::from(b);
        bit += 8;
        while bit >= 5 {
            bit -= 5;
            cikti.push(char::from(alfabe[((tampon >> bit) & 31) as usize]));
        }
        tampon &= (1 << bit) - 1;
    }
    if bit > 0 {
        cikti.push(char::from(alfabe[((tampon << (5 - bit)) & 31) as usize]));
    }
    cikti
}

fn coz(metin: &[u8], deger: impl Fn(u8) -> Option<u8>) -> Option<Vec<u8>> {
    let mut cikti = Vec::with_capacity(metin.len() * 5 / 8);
    let mut tampon: u32 = 0;
    let mut bit = 0u32;
    for &c in metin {
        tampon = (tampon << 5) | u32::from(deger(c)?);
        bit += 5;
        if bit >= 8 {
            bit -= 8;
            cikti.push((tampon >> bit) as u8);
        }
        tampon &= (1 << bit) - 1;
    }
    // Kalan bitler sıfır olmalı (tek bir doğru yazım olsun).
    if tampon != 0 {
        return None;
    }
    Some(cikti)
}

/// RFC 4648 base32, küçük harf, dolgusuz.
pub fn rfc4648_kodla(veri: &[u8]) -> String {
    kodla(veri, RFC4648)
}

/// RFC 4648 base32 (küçük harf, dolgusuz) çözümü. Büyük harf ve dolgu reddedilir.
pub fn rfc4648_coz(metin: &str) -> Option<Vec<u8>> {
    // Geçerli uzunluklar: 8 karakterlik bloğun 0,2,4,5,7 karakterlik kalanı.
    if matches!(metin.len() % 8, 1 | 3 | 6) {
        return None;
    }
    coz(metin.as_bytes(), |c| match c {
        b'a'..=b'z' => Some(c - b'a'),
        b'2'..=b'7' => Some(c - b'2' + 26),
        _ => None,
    })
}

/// Crockford base32, büyük harf.
pub fn crockford_kodla(veri: &[u8]) -> String {
    kodla(veri, CROCKFORD)
}

/// Crockford base32 karakterinin değeri. Küçük harf kabul edilir; `I`/`L` → 1, `O` → 0.
pub fn crockford_deger(c: u8) -> Option<u8> {
    let c = c.to_ascii_uppercase();
    match c {
        b'O' => Some(0),
        b'I' | b'L' => Some(1),
        _ => CROCKFORD.iter().position(|&a| a == c).map(|p| p as u8),
    }
}

/// Crockford base32 çözümü (ayraçlar önceden temizlenmiş olmalı).
pub fn crockford_coz(metin: &str) -> Option<Vec<u8>> {
    coz(metin.as_bytes(), crockford_deger)
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn rfc4648_test_vektorleri() {
        // RFC 4648 bölüm 10, küçük harfe çevrilmiş ve dolgusu atılmış.
        let vektorler = [
            ("", ""),
            ("f", "my"),
            ("fo", "mzxq"),
            ("foo", "mzxw6"),
            ("foob", "mzxw6yq"),
            ("fooba", "mzxw6ytb"),
            ("foobar", "mzxw6ytboi"),
        ];
        for (duz, kod) in vektorler {
            assert_eq!(rfc4648_kodla(duz.as_bytes()), kod);
            assert_eq!(rfc4648_coz(kod).unwrap(), duz.as_bytes());
        }
    }

    #[test]
    fn kimlik_26_karakter_ve_alfabe() {
        let k = rfc4648_kodla(&[0xffu8; 16]);
        assert_eq!(k.len(), 26);
        assert!(k
            .bytes()
            .all(|c| c.is_ascii_lowercase() || (b'2'..=b'7').contains(&c)));
    }

    #[test]
    fn gecersiz_girdiler_reddedilir() {
        assert!(rfc4648_coz("MZXW6").is_none()); // büyük harf
        assert!(rfc4648_coz("mzxw6=").is_none()); // dolgu
        assert!(rfc4648_coz("mzx1").is_none()); // alfabe dışı
        assert!(rfc4648_coz("my").is_some());
        assert!(rfc4648_coz("mz7").is_none()); // geçersiz uzunluk
        assert!(rfc4648_coz("my").is_some());
        assert!(rfc4648_coz("mzzz").is_none()); // kalan bitler sıfır değil
    }

    #[test]
    fn crockford_gidis_donus_ve_karisik_harfler() {
        let veri = [0x12u8, 0x34, 0x56, 0x78, 0x9a];
        let k = crockford_kodla(&veri);
        assert_eq!(crockford_coz(&k).unwrap(), veri);
        assert_eq!(crockford_coz(&k.to_ascii_lowercase()).unwrap(), veri);
        assert_eq!(crockford_deger(b'o'), Some(0));
        assert_eq!(crockford_deger(b'l'), Some(1));
        assert_eq!(crockford_deger(b'U'), None);
    }
}

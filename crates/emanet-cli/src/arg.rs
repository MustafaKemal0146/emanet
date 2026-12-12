// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only

//! Küçük bir argüman ayrıştırıcı: konumsal argümanlar, `--bayrak` ve `--secenek DEGER`.

use std::collections::HashMap;

/// Ayrıştırılmış argümanlar.
#[derive(Debug, Default)]
pub struct Argumanlar {
    pub konumsal: Vec<String>,
    bayraklar: Vec<String>,
    secenekler: HashMap<String, String>,
}

/// Değer alan seçenekler.
const DEGERLI: &[&str] = &[
    "--kasa",
    "--hedef",
    "--usb",
    "--windows-programi",
    "--linux-programi",
    "--kdf-bellek",
    "--kdf-tekrar",
    "--sure",
    "--tohum",
];

impl Argumanlar {
    pub fn ayristir(argumanlar: impl IntoIterator<Item = String>) -> Result<Self, String> {
        let mut a = Self::default();
        let mut it = argumanlar.into_iter();
        let mut yalniz_konumsal = false;
        while let Some(x) = it.next() {
            if yalniz_konumsal || !x.starts_with('-') || x == "-" {
                a.konumsal.push(x);
            } else if x == "--" {
                yalniz_konumsal = true;
            } else if let Some((ad, deger)) = x.split_once('=') {
                if !DEGERLI.contains(&ad) {
                    return Err(format!("bilinmeyen seçenek: {ad}"));
                }
                a.secenekler.insert(ad.to_string(), deger.to_string());
            } else if DEGERLI.contains(&x.as_str()) {
                let deger = it.next().ok_or_else(|| format!("{x} bir değer bekliyor"))?;
                a.secenekler.insert(x, deger);
            } else {
                let ad = match x.as_str() {
                    "-r" => "--ozyineli".to_string(),
                    "-y" => "--evet".to_string(),
                    "-h" => "--yardim".to_string(),
                    _ => x,
                };
                a.bayraklar.push(ad);
            }
        }
        Ok(a)
    }

    pub fn bayrak(&mut self, ad: &str) -> bool {
        if let Some(i) = self.bayraklar.iter().position(|b| b == ad) {
            self.bayraklar.remove(i);
            true
        } else {
            false
        }
    }

    pub fn secenek(&mut self, ad: &str) -> Option<String> {
        self.secenekler.remove(ad)
    }

    /// Kullanılmayan bayrak ya da seçenek kaldıysa hata.
    pub fn bitir(&self) -> Result<(), String> {
        if let Some(b) = self.bayraklar.first() {
            return Err(format!("bilinmeyen bayrak: {b}"));
        }
        if let Some(s) = self.secenekler.keys().next() {
            return Err(format!("bu komutta kullanılmayan seçenek: {s}"));
        }
        Ok(())
    }
}

#[cfg(test)]
mod testler {
    use super::*;

    fn a(v: &[&str]) -> Result<Argumanlar, String> {
        Argumanlar::ayristir(v.iter().map(|s| s.to_string()))
    }

    #[test]
    fn ayristirma() {
        let mut x = a(&[
            "ekle",
            "-r",
            "--kasa",
            "/k",
            "dosya",
            "--hedef=/d",
            "--",
            "-tire",
        ])
        .unwrap();
        assert_eq!(x.konumsal, vec!["ekle", "dosya", "-tire"]);
        assert!(x.bayrak("--ozyineli"));
        assert!(!x.bayrak("--ozyineli"));
        assert_eq!(x.secenek("--kasa").as_deref(), Some("/k"));
        assert_eq!(x.secenek("--hedef").as_deref(), Some("/d"));
        assert!(x.bitir().is_ok());
        assert!(a(&["--kasa"]).is_err());
        assert!(a(&["--yok=1"]).is_err());
        let x = a(&["--garip"]).unwrap();
        assert!(x.bitir().is_err());
    }
}

// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only

//! `emanet usb-testi`: gerçek bir USB bellek yazma sırasında çekildiğinde kasanın tutarlı
//! kaldığını elle denemek için yardımcı (docs/USB-TESTI.md).
//!
//! `yaz` kasanın `/usb-testi` klasörüne durmadan dosya ekler, taşır ve siler. Her dosyanın
//! içeriği adındaki 64 bitlik tohumdan türetilir (`<tohum>.bin`), boyutu da öyle. Böylece
//! `denetle` hiçbir liste tutmadan her dosyanın doğru olup olmadığını bilir. Kural: kasada
//! görünen her dosya ya tam ve doğrudur ya da hiç yoktur. Yarım kalan son işlem kaybolabilir;
//! bu beklenen davranıştır, bozulma değildir.

use std::io::{self, Read, Write};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use emanet_vault::{Kasa, KasaHatasi, KayitTuru};

/// Testin kasadaki klasörü.
pub const KLASOR: &str = "/usb-testi";
const ALT: [&str; 2] = ["a", "b"];

/// SplitMix64: küçük, hızlı, deterministik. Kripto için değil, yalnızca desen üretmek için.
#[derive(Clone)]
pub struct Rastgele(u64);

impl Rastgele {
    pub fn yeni(tohum: u64) -> Self {
        Self(tohum)
    }
    pub fn sonraki(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
}

/// Tohumdan dosya boyutu: çoğu küçük, bir kısmı birkaç parça (64 KiB) boyunca, ara sıra büyük.
pub fn boyut(tohum: u64) -> u64 {
    let mut r = Rastgele::yeni(tohum ^ 0x5A5A_5A5A_5A5A_5A5A);
    let secim = r.sonraki() % 100;
    let x = r.sonraki();
    match secim {
        0..=49 => x % 8_192,
        50..=89 => x % 300_000,
        _ => x % 4_000_000,
    }
}

/// Tohumdan içerik akışı.
pub struct Desen {
    r: Rastgele,
    kalan: u64,
    tampon: [u8; 8],
    konum: usize,
}

impl Desen {
    pub fn yeni(tohum: u64) -> Self {
        Self {
            r: Rastgele::yeni(tohum),
            kalan: boyut(tohum),
            tampon: [0; 8],
            konum: 8,
        }
    }
}

impl Read for Desen {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let n = (buf.len() as u64).min(self.kalan) as usize;
        for b in &mut buf[..n] {
            if self.konum == 8 {
                self.tampon = self.r.sonraki().to_le_bytes();
                self.konum = 0;
            }
            *b = self.tampon[self.konum];
            self.konum += 1;
        }
        self.kalan -= n as u64;
        Ok(n)
    }
}

fn ad(tohum: u64) -> String {
    format!("{tohum:016x}.bin")
}

/// Dosya adından tohum. Onarımın verdiği `"<tohum> (2).bin"` biçimini de kabul eder.
pub fn tohum_coz(ad: &str) -> Option<u64> {
    let govde = ad.strip_suffix(".bin")?;
    let hex = govde.get(..16)?;
    let kalan = &govde[16..];
    if !(kalan.is_empty() || (kalan.starts_with(" (") && kalan.ends_with(')'))) {
        return None;
    }
    u64::from_str_radix(hex, 16).ok()
}

fn simdi() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

fn klasorleri_hazirla(k: &mut Kasa) -> Result<(), KasaHatasi> {
    for yol in
        std::iter::once(KLASOR.to_string()).chain(ALT.iter().map(|a| format!("{KLASOR}/{a}")))
    {
        match k.klasor_olustur(&yol) {
            Ok(()) | Err(KasaHatasi::ZatenVar(_)) => {}
            Err(e) => return Err(e),
        }
    }
    Ok(())
}

/// Test klasöründeki dosyalar (yol, ad).
fn dosyalar(k: &Kasa) -> Result<Vec<(String, String)>, KasaHatasi> {
    let mut v = Vec::new();
    for a in ALT {
        let klasor = format!("{KLASOR}/{a}");
        match k.listele(&klasor) {
            Ok(g) => {
                for g in g.into_iter().filter(|g| g.tur == KayitTuru::Dosya) {
                    v.push((format!("{klasor}/{}", g.ad), g.ad));
                }
            }
            Err(KasaHatasi::Bulunamadi(_)) => {}
            Err(e) => return Err(e),
        }
    }
    Ok(v)
}

/// Durmadan yazar. `sure` verilmezse süreç öldürülene ya da USB çekilene kadar sürer.
pub fn yaz(k: &mut Kasa, sure: Option<Duration>, tohum: Option<u64>) -> Result<(), KasaHatasi> {
    klasorleri_hazirla(k)?;
    let tohum = tohum.unwrap_or_else(|| {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(1)
    });
    let mut r = Rastgele::yeni(tohum);
    let mut mevcut = dosyalar(k)?;
    let basla = Instant::now();
    let mut cikti = io::stdout().lock();
    let _ = writeln!(
        cikti,
        "Yazma başladı (tohum {tohum:016x}). USB'yi istediğin an çek."
    );
    let mut n: u64 = 0;
    while sure.is_none_or(|s| basla.elapsed() < s) {
        n += 1;
        let secim = r.sonraki() % 100;
        if secim < 20 && !mevcut.is_empty() {
            let i = (r.sonraki() % mevcut.len() as u64) as usize;
            let (yol, _) = mevcut.swap_remove(i);
            k.sil(&yol, false)?;
            let _ = writeln!(cikti, "[{n}] sil {yol}");
        } else if secim < 40 && !mevcut.is_empty() {
            let i = (r.sonraki() % mevcut.len() as u64) as usize;
            let (yol, ad) = mevcut[i].clone();
            let hedef_klasor = if yol.starts_with(&format!("{KLASOR}/a/")) {
                "b"
            } else {
                "a"
            };
            let hedef = format!("{KLASOR}/{hedef_klasor}/{ad}");
            match k.tasi(&yol, &hedef) {
                Ok(()) => mevcut[i] = (hedef.clone(), ad),
                // Aynı ad hedefte varsa (onarımla geri eklenmiş olabilir) bu turu atla.
                Err(KasaHatasi::ZatenVar(_)) => continue,
                Err(e) => return Err(e),
            }
            let _ = writeln!(cikti, "[{n}] taşı {yol} -> {hedef}");
        } else {
            let t = r.sonraki();
            let ad = ad(t);
            let yol = format!("{KLASOR}/{}/{ad}", ALT[(t & 1) as usize]);
            k.ekle(&yol, &mut Desen::yeni(t), boyut(t), simdi(), false)?;
            let _ = writeln!(cikti, "[{n}] ekle {yol} ({} bayt)", boyut(t));
            mevcut.push((yol, ad));
        }
        let _ = cikti.flush();
    }
    let _ = writeln!(cikti, "Süre doldu: {n} işlem yapıldı.");
    Ok(())
}

/// Denetimin sonucu.
#[derive(Default)]
pub struct Denetim {
    pub dogru: usize,
    pub yanlis: Vec<(String, String)>,
}

fn dosya_dogru_mu(k: &Kasa, yol: &str, ad: &str) -> Result<(), String> {
    let tohum = tohum_coz(ad).ok_or("ad testin biçiminde değil")?;
    let mut okuyucu = k.okuyucu(yol).map_err(|e| e.to_string())?;
    let beklenen_boyut = boyut(tohum);
    if okuyucu.ustveri().boyut != beklenen_boyut {
        return Err(format!(
            "boyut {} olmalıydı, {}",
            beklenen_boyut,
            okuyucu.ustveri().boyut
        ));
    }
    let mut desen = Desen::yeni(tohum);
    let mut a = vec![0u8; 64 * 1024];
    let mut b = vec![0u8; 64 * 1024];
    let mut konum: u64 = 0;
    loop {
        let n = okuyucu.read(&mut a).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        desen
            .read_exact(&mut b[..n])
            .map_err(|_| "içerik beklenenden uzun")?;
        if a[..n] != b[..n] {
            let fark = a[..n]
                .iter()
                .zip(&b[..n])
                .position(|(x, y)| x != y)
                .unwrap_or(0);
            return Err(format!("içerik {}. baytta farklı", konum + fark as u64));
        }
        konum += n as u64;
    }
    if konum != beklenen_boyut {
        return Err("içerik beklenenden kısa".into());
    }
    Ok(())
}

/// Test klasöründeki her dosyayı tohumuyla karşılaştırır.
pub fn denetle(k: &Kasa) -> Result<Denetim, KasaHatasi> {
    let mut d = Denetim::default();
    for (yol, ad) in dosyalar(k)? {
        match dosya_dogru_mu(k, &yol, &ad) {
            Ok(()) => d.dogru += 1,
            Err(neden) => d.yanlis.push((yol, neden)),
        }
    }
    Ok(d)
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn tohum_ve_ad() {
        assert_eq!(tohum_coz(&ad(0xdead_beef)), Some(0xdead_beef));
        assert_eq!(tohum_coz("00000000deadbeef (2).bin"), Some(0xdead_beef));
        assert_eq!(tohum_coz("00000000deadbeef.txt"), None);
        assert_eq!(tohum_coz("00000000deadbeefx.bin"), None);
        assert_eq!(tohum_coz("kısa.bin"), None);
    }

    #[test]
    fn desen_deterministik_ve_boyutu_dogru() {
        for t in [1u64, 2, 99, u64::MAX] {
            let mut a = Vec::new();
            Desen::yeni(t).read_to_end(&mut a).unwrap();
            let mut b = Vec::new();
            Desen::yeni(t).read_to_end(&mut b).unwrap();
            assert_eq!(a, b);
            assert_eq!(a.len() as u64, boyut(t));
        }
    }
}

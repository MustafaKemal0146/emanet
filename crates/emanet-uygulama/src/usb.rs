// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only

//! USB düzeni (TASARIM.md §6) ve programların USB'ye kopyalanması.
//!
//! İndirme paketi (Releases) şu düzendedir; kurulum, seçilen sistemlerin klasörlerini USB'ye
//! aynı adlarla kopyalar:
//!
//! ```text
//! Emanet/windows/EmanetKasa.exe   masaüstü uygulaması
//! Emanet/windows/emanet.exe       komut satırı (yedek)
//! Emanet/windows/webview2/        sabit sürüm WebView2 (Windows 10'da kurulu olmayabilir)
//! Emanet/linux/EmanetKasa.AppImage
//! Emanet/linux/emanet             statik komut satırı (yedek)
//! ```

use serde::{Deserialize, Serialize};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Bir sistemin klasöründe kopyalanan dosya ve klasör adları.
pub fn dosyalar(sistem: Sistem) -> &'static [&'static str] {
    match sistem {
        Sistem::Windows => &["EmanetKasa.exe", "emanet.exe", "webview2"],
        Sistem::Linux => &["EmanetKasa.AppImage", "emanet"],
    }
}

/// Hedef sistem.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Sistem {
    /// Windows 10/11.
    Windows,
    /// Linux.
    Linux,
}

impl Sistem {
    /// Klasör adı.
    pub fn klasor(self) -> &'static str {
        match self {
            Sistem::Windows => "windows",
            Sistem::Linux => "linux",
        }
    }

    /// Şu an çalışılan sistem.
    pub fn bu() -> Self {
        if cfg!(windows) {
            Sistem::Windows
        } else {
            Sistem::Linux
        }
    }
}

/// Programın kaynak klasörü: AppImage içinden çalışıyorsa AppImage dosyasının klasörü,
/// yoksa çalışan dosyanın klasörü.
pub fn kaynak_klasoru() -> Option<PathBuf> {
    if let Some(a) = std::env::var_os("APPIMAGE") {
        return PathBuf::from(a).parent().map(Path::to_path_buf);
    }
    std::env::current_exe()
        .ok()?
        .parent()
        .map(Path::to_path_buf)
}

/// Bir sistemin programlarının kaynakta bulunup bulunmadığı.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ProgramDurumu {
    /// Sistem.
    pub sistem: Sistem,
    /// Masaüstü uygulaması bulundu mu?
    pub uygulama: bool,
    /// Komut satırı bulundu mu?
    pub komut_satiri: bool,
}

/// `kaynak` klasöründe (ya da kardeş `../<sistem>` klasöründe) hangi programlar var?
pub fn programlar(kaynak: &Path) -> Vec<ProgramDurumu> {
    [Sistem::Windows, Sistem::Linux]
        .into_iter()
        .map(|s| {
            let k = sistem_kaynagi(kaynak, s);
            let d = dosyalar(s);
            ProgramDurumu {
                sistem: s,
                uygulama: k.as_ref().is_some_and(|k| k.join(d[0]).is_file()),
                komut_satiri: k.as_ref().is_some_and(|k| k.join(d[1]).is_file()),
            }
        })
        .collect()
}

/// Bir sistemin dosyalarının bulunduğu klasör: kaynağın kendisi bu sistemin klasörüyse ya da
/// içinde o sistemin uygulaması varsa kendisi, yoksa kardeş `../<sistem>`.
fn sistem_kaynagi(kaynak: &Path, sistem: Sistem) -> Option<PathBuf> {
    let ana = dosyalar(sistem)[0];
    if kaynak.join(ana).is_file() {
        return Some(kaynak.to_path_buf());
    }
    let kardes = kaynak.parent()?.join(sistem.klasor());
    kardes.join(ana).is_file().then_some(kardes)
}

const BENIOKU: &str = "\
EMANET — Şifreli kasa
=====================

Bu USB bellekte Emanet ile şifrelenmiş bir kasa var. Dosyalar \"Emanet/kasa\"
klasöründedir ve şifre olmadan okunamaz.

Açmak için:

  Windows 10/11:  Emanet\\windows\\EmanetKasa.exe
  Linux:          Emanet/linux/EmanetKasa.AppImage

Linux'ta açılmazsa:
  - Dosyaya çalıştırma izni ver ya da bir terminalde şunu dene:
      sh Emanet/linux/EmanetKasa.AppImage --appimage-extract-and-run
  - Masaüstü uygulaması hiç çalışmazsa komut satırı her zaman çalışır:
      sh -c 'cp Emanet/linux/emanet /tmp/ && chmod +x /tmp/emanet && /tmp/emanet --kasa Emanet/kasa listele'

Windows'ta masaüstü uygulaması açılmazsa komut satırı:
  Emanet\\windows\\emanet.exe --kasa Emanet\\kasa listele

Önemli:
- Şifreni unutursan ve kurtarma anahtarın yoksa kasayı kimse açamaz.
- Kasa klasörünün (Emanet/kasa) bir kopyasını başka bir diske ya da buluta
  almanı öneririz. Kopya da şifrelidir; USB bozulursa tek gerçek önlem budur.
- Yazma sürerken USB'yi çekme. Çekilirse Emanet bir sonraki açılışta kasayı
  tutarlı hâle getirir, ama yarım kalan işlemi yeniden yapman gerekebilir.

Emanet özgür yazılımdır (AGPL-3.0). Copyright © 2026 Mustafa Kemal Çıngıl.
";

/// USB'yi hazırlar: `Emanet/kasa` klasörünü açar, seçilen sistemlerin programlarını kopyalar,
/// `BENİOKU.txt` yazar. Kasa klasörünü döndürür. Kaynakta bulunmayan dosyalar atlanır.
pub fn hazirla(usb: &Path, kaynak: &Path, sistemler: &[Sistem]) -> io::Result<PathBuf> {
    if !usb.is_dir() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            format!("USB kökü bulunamadı: {}", usb.display()),
        ));
    }
    let emanet = usb.join("Emanet");
    let kasa = emanet.join("kasa");
    fs::create_dir_all(&kasa)?;
    for &s in sistemler {
        let Some(k) = sistem_kaynagi(kaynak, s) else {
            continue;
        };
        let hedef = emanet.join(s.klasor());
        for ad in dosyalar(s) {
            let kaynak_yolu = k.join(ad);
            if kaynak_yolu.exists() {
                kopyala(&kaynak_yolu, &hedef.join(ad))?;
            }
        }
    }
    let benioku = usb.join("BENİOKU.txt");
    if !benioku.exists() {
        // Windows Not Defteri için CRLF.
        fs::write(&benioku, BENIOKU.replace('\n', "\r\n"))?;
    }
    Ok(kasa)
}

fn ayni_mi(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(x), Ok(y)) => x == y,
        _ => false,
    }
}

fn kopyala(kaynak: &Path, hedef: &Path) -> io::Result<()> {
    if ayni_mi(kaynak, hedef) {
        return Ok(());
    }
    if kaynak.is_dir() {
        fs::create_dir_all(hedef)?;
        for g in fs::read_dir(kaynak)? {
            let g = g?;
            kopyala(&g.path(), &hedef.join(g.file_name()))?;
        }
        return Ok(());
    }
    if let Some(ust) = hedef.parent() {
        fs::create_dir_all(ust)?;
    }
    fs::copy(kaynak, hedef)?;
    Ok(())
}

/// Program USB düzeninde (`.../Emanet/<sistem>/`) çalışıyorsa varsayılan kasa klasörü.
pub fn varsayilan_kasa(kaynak: &Path) -> Option<PathBuf> {
    let k = kaynak.parent()?.join("kasa");
    emanet_vault::kasa_var_mi(&k).then_some(k)
}

#[cfg(test)]
mod testler {
    use super::*;

    fn paket(kok: &Path) -> PathBuf {
        let e = kok.join("paket").join("Emanet");
        for s in [Sistem::Windows, Sistem::Linux] {
            let k = e.join(s.klasor());
            fs::create_dir_all(&k).unwrap();
            for ad in dosyalar(s) {
                if *ad == "webview2" {
                    fs::create_dir_all(k.join(ad).join("alt")).unwrap();
                    fs::write(k.join(ad).join("alt").join("msedgewebview2.exe"), b"w").unwrap();
                } else {
                    fs::write(k.join(ad), ad.as_bytes()).unwrap();
                }
            }
        }
        e.join(Sistem::bu().klasor())
    }

    #[test]
    fn iki_sistem_de_kopyalanir() {
        let t = tempfile::tempdir().unwrap();
        let kaynak = paket(t.path());
        let usb = t.path().join("usb");
        fs::create_dir(&usb).unwrap();
        let kasa = hazirla(&usb, &kaynak, &[Sistem::Windows, Sistem::Linux]).unwrap();
        assert_eq!(kasa, usb.join("Emanet").join("kasa"));
        assert!(kasa.is_dir());
        assert!(usb.join("Emanet/windows/EmanetKasa.exe").is_file());
        assert!(usb.join("Emanet/windows/emanet.exe").is_file());
        assert!(usb
            .join("Emanet/windows/webview2/alt/msedgewebview2.exe")
            .is_file());
        assert!(usb.join("Emanet/linux/EmanetKasa.AppImage").is_file());
        assert!(usb.join("Emanet/linux/emanet").is_file());
        assert!(usb.join("BENİOKU.txt").is_file());
    }

    #[test]
    fn yalniz_secilen_sistem() {
        let t = tempfile::tempdir().unwrap();
        let kaynak = paket(t.path());
        let usb = t.path().join("usb");
        fs::create_dir(&usb).unwrap();
        hazirla(&usb, &kaynak, &[Sistem::Linux]).unwrap();
        assert!(!usb.join("Emanet/windows").exists());
        assert!(usb.join("Emanet/linux/emanet").is_file());
    }

    #[test]
    fn eksik_kaynak_atlanir_ve_program_durumu() {
        let t = tempfile::tempdir().unwrap();
        let kaynak = t.path().join("indirilenler");
        fs::create_dir(&kaynak).unwrap();
        fs::write(kaynak.join(dosyalar(Sistem::bu())[0]), b"x").unwrap();
        let d = programlar(&kaynak);
        let bu = d.iter().find(|p| p.sistem == Sistem::bu()).unwrap();
        assert!(bu.uygulama && !bu.komut_satiri);
        let diger = d.iter().find(|p| p.sistem != Sistem::bu()).unwrap();
        assert!(!diger.uygulama);
        let usb = t.path().join("usb");
        fs::create_dir(&usb).unwrap();
        hazirla(&usb, &kaynak, &[Sistem::Windows, Sistem::Linux]).unwrap();
        assert!(usb
            .join("Emanet")
            .join(Sistem::bu().klasor())
            .join(dosyalar(Sistem::bu())[0])
            .is_file());
    }

    #[test]
    fn usb_yoksa_hata() {
        let t = tempfile::tempdir().unwrap();
        assert!(hazirla(&t.path().join("yok"), t.path(), &[]).is_err());
    }

    #[test]
    fn usb_ustunde_calisirken_kendi_ustune_kopyalamaz() {
        let t = tempfile::tempdir().unwrap();
        let usb = t.path().join("usb");
        let kaynak = paket(&usb);
        // Program zaten USB'deki yerinde: paket/Emanet/<sistem>. USB kökü olarak "paket" verilir.
        let kok = usb.join("paket");
        hazirla(&kok, &kaynak, &[Sistem::bu()]).unwrap();
        assert!(kaynak.join(dosyalar(Sistem::bu())[0]).is_file());
    }
}

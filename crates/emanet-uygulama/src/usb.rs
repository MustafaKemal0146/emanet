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
//! Emanet/<sistem>/SHA256SUMS.txt  o klasördeki dosyaların SHA-256 özetleri
//! ```
//!
//! Üç paket yayımlanır: birleşik (iki klasör birden), yalnız Windows, yalnız Linux. Her sistem
//! klasörü kendi özet dosyasını taşıdığından iki tek sistemlik paket aynı klasöre açılsa da
//! birbirinin özetini ezmez.
//!
//! Kopyalarken her dosya iki kez denetlenir: kaynağın özeti paketteki özet dosyasıyla
//! karşılaştırılır (indirme ya da açma sırasında bozulma), USB'ye yazılan kopya yeniden okunup
//! kaynağın özetiyle karşılaştırılır (yazma hatası). Tutmazsa yarım dosya silinir ve kurulum
//! hata verir. Özet dosyası bütünlük denetimidir, imza değildir: paketi ve özet dosyasını
//! birlikte değiştiren birine karşı koruma sağlamaz.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

/// Her sistem klasöründeki özet dosyasının adı (`sha256sum` biçimi, yollar `/` ile).
pub const OZET_DOSYASI: &str = "SHA256SUMS.txt";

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
        if ayni_mi(&k, &hedef) {
            // Program zaten USB'deki yerinde çalışıyor; kendi üstüne kopyalanmaz.
            continue;
        }
        let ozet_yolu = k.join(OZET_DOSYASI);
        let ozetler = if ozet_yolu.is_file() {
            Some(ozetleri_oku(&ozet_yolu)?)
        } else {
            None
        };
        for ad in dosyalar(s) {
            let kaynak_yolu = k.join(ad);
            if kaynak_yolu.exists() {
                kopyala(&kaynak_yolu, &hedef.join(ad), ad, ozetler.as_ref())?;
            }
        }
        if ozetler.is_some() {
            // Özet dosyası da USB'ye gider; programı USB'den başka bir USB'ye eklerken kullanılır.
            kopyala(&ozet_yolu, &hedef.join(OZET_DOSYASI), OZET_DOSYASI, None)?;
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

/// `sha256sum` biçimli özet dosyasını okur: `<64 hex>  <yol>` ya da `<64 hex> *<yol>`.
/// Yollar `/` ile yazılır, sistem klasörüne görelidir. Boş ve `#` ile başlayan satırlar atlanır.
pub fn ozetleri_oku(yol: &Path) -> io::Result<HashMap<String, [u8; 32]>> {
    let metin = fs::read_to_string(yol)?;
    let mut m = HashMap::new();
    for (i, satir) in metin.lines().enumerate() {
        let satir = satir.trim_start_matches('\u{feff}').trim_end_matches('\r');
        if satir.trim().is_empty() || satir.starts_with('#') {
            continue;
        }
        let bozuk = || {
            io::Error::new(
                io::ErrorKind::InvalidData,
                format!("{} dosyasının {}. satırı okunamadı", OZET_DOSYASI, i + 1),
            )
        };
        let (hex, kalan) = satir.split_at_checked(64).ok_or_else(bozuk)?;
        let ad = kalan
            .strip_prefix("  ")
            .or_else(|| kalan.strip_prefix(" *"))
            .ok_or_else(bozuk)?;
        let ozet = hex_coz(hex).ok_or_else(bozuk)?;
        m.insert(
            ad.replace('\\', "/").trim_start_matches("./").to_owned(),
            ozet,
        );
    }
    Ok(m)
}

fn hex_coz(h: &str) -> Option<[u8; 32]> {
    let b = h.as_bytes();
    if b.len() != 64 {
        return None;
    }
    let mut o = [0u8; 32];
    for (i, c) in b.chunks(2).enumerate() {
        let d = |x: u8| (x as char).to_digit(16);
        o[i] = u8::try_from(d(c[0])? * 16 + d(c[1])?).ok()?;
    }
    Some(o)
}

/// Bir dosyanın SHA-256 özeti.
pub fn dosya_ozeti(yol: &Path) -> io::Result<[u8; 32]> {
    let mut f = fs::File::open(yol)?;
    let mut h = Sha256::new();
    let mut tampon = vec![0u8; 1 << 20];
    loop {
        let n = f.read(&mut tampon)?;
        if n == 0 {
            break;
        }
        h.update(&tampon[..n]);
    }
    Ok(h.finalize().into())
}

/// `kaynak`ı `hedef`e kopyalar. `goreli`, dosyanın sistem klasörüne göre yolu (`/` ile);
/// özet dosyasında karşılığı varsa kaynak onunla karşılaştırılır.
fn kopyala(
    kaynak: &Path,
    hedef: &Path,
    goreli: &str,
    ozetler: Option<&HashMap<String, [u8; 32]>>,
) -> io::Result<()> {
    if ayni_mi(kaynak, hedef) {
        return Ok(());
    }
    if kaynak.is_dir() {
        fs::create_dir_all(hedef)?;
        for g in fs::read_dir(kaynak)? {
            let g = g?;
            let ad = g.file_name();
            let alt = format!("{goreli}/{}", ad.to_string_lossy());
            kopyala(&g.path(), &hedef.join(&ad), &alt, ozetler)?;
        }
        return Ok(());
    }
    if let Some(ust) = hedef.parent() {
        fs::create_dir_all(ust)?;
    }
    let mut gecici_ad = hedef.file_name().unwrap_or_default().to_os_string();
    gecici_ad.push(".kopyalaniyor");
    let gecici = hedef.with_file_name(gecici_ad);
    let sonuc = dogrulayarak_yaz(kaynak, &gecici, goreli, ozetler.and_then(|m| m.get(goreli)));
    if let Err(e) = sonuc {
        let _ = fs::remove_file(&gecici);
        return Err(e);
    }
    fs::rename(&gecici, hedef).inspect_err(|_| {
        let _ = fs::remove_file(&gecici);
    })
}

fn dogrulayarak_yaz(
    kaynak: &Path,
    gecici: &Path,
    goreli: &str,
    beklenen: Option<&[u8; 32]>,
) -> io::Result<()> {
    let mut g = fs::File::open(kaynak)?;
    let izinler = g.metadata()?.permissions();
    let mut c = fs::File::create(gecici)?;
    let mut h = Sha256::new();
    let mut tampon = vec![0u8; 1 << 20];
    loop {
        let n = g.read(&mut tampon)?;
        if n == 0 {
            break;
        }
        h.update(&tampon[..n]);
        c.write_all(&tampon[..n])?;
    }
    c.sync_all()?;
    drop(c);
    let kaynak_ozeti: [u8; 32] = h.finalize().into();
    if let Some(b) = beklenen {
        if *b != kaynak_ozeti {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!(
                    "paketteki {goreli} dosyası bozuk (SHA-256 özeti tutmuyor). Paketi yeniden indir."
                ),
            ));
        }
    }
    if dosya_ozeti(gecici)? != kaynak_ozeti {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!(
                "{goreli} USB'ye yazıldı ama okununca aynı çıkmadı (SHA-256 tutmuyor). USB bozuk olabilir."
            ),
        ));
    }
    // Linux'ta çalıştırma izni korunur; exFAT gibi izin tutmayan disklerde hata önemsizdir.
    let _ = fs::set_permissions(gecici, izinler);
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

    fn hex(o: &[u8; 32]) -> String {
        o.iter().map(|b| format!("{b:02x}")).collect()
    }

    /// Paketteki her sistem klasörüne gerçek özetlerle SHA256SUMS.txt yazar.
    fn ozet_yaz(sistem_klasoru: &Path) {
        fn topla(kok: &Path, k: &Path, satirlar: &mut Vec<String>) {
            for g in fs::read_dir(k).unwrap() {
                let p = g.unwrap().path();
                if p.is_dir() {
                    topla(kok, &p, satirlar);
                } else if p.file_name().unwrap() != OZET_DOSYASI {
                    let rel = p
                        .strip_prefix(kok)
                        .unwrap()
                        .to_string_lossy()
                        .replace('\\', "/");
                    satirlar.push(format!("{}  {rel}", hex(&dosya_ozeti(&p).unwrap())));
                }
            }
        }
        let mut s = Vec::new();
        topla(sistem_klasoru, sistem_klasoru, &mut s);
        fs::write(sistem_klasoru.join(OZET_DOSYASI), s.join("\n") + "\n").unwrap();
    }

    #[test]
    fn sha256_bilinen_deger() {
        let t = tempfile::tempdir().unwrap();
        let p = t.path().join("abc");
        fs::write(&p, b"abc").unwrap();
        assert_eq!(
            hex(&dosya_ozeti(&p).unwrap()),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn ozet_dosyasi_okunur_crlf_yildiz_ve_bom() {
        let t = tempfile::tempdir().unwrap();
        let p = t.path().join(OZET_DOSYASI);
        let a = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
        fs::write(
            &p,
            format!(
                "\u{feff}{a}  emanet\r\n# yorum\r\n\r\n{} *webview2\\alt\\x.dll\r\n",
                a.to_uppercase()
            ),
        )
        .unwrap();
        let m = ozetleri_oku(&p).unwrap();
        assert_eq!(m.len(), 2);
        assert_eq!(hex(&m["emanet"]), a);
        assert_eq!(hex(&m["webview2/alt/x.dll"]), a);
        fs::write(&p, "kisa  emanet\n").unwrap();
        assert!(ozetleri_oku(&p).is_err());
        fs::write(&p, format!("{}  emanet\n", "zz".repeat(32))).unwrap();
        assert!(ozetleri_oku(&p).is_err());
    }

    #[test]
    fn ozetler_tutarsa_kopyalanir_ve_ozet_dosyasi_da_gider() {
        let t = tempfile::tempdir().unwrap();
        let kaynak = paket(t.path());
        let emanet = kaynak.parent().unwrap().to_path_buf();
        for s in [Sistem::Windows, Sistem::Linux] {
            ozet_yaz(&emanet.join(s.klasor()));
        }
        let usb = t.path().join("usb");
        fs::create_dir(&usb).unwrap();
        hazirla(&usb, &kaynak, &[Sistem::Windows, Sistem::Linux]).unwrap();
        for s in [Sistem::Windows, Sistem::Linux] {
            let h = usb.join("Emanet").join(s.klasor());
            assert!(h.join(OZET_DOSYASI).is_file());
            // USB'deki her dosya kendi özet dosyasıyla tutuyor.
            for (ad, o) in ozetleri_oku(&h.join(OZET_DOSYASI)).unwrap() {
                assert_eq!(dosya_ozeti(&h.join(&ad)).unwrap(), o, "{ad}");
            }
            // Geçici dosya kalmadı.
            assert!(!fs::read_dir(&h).unwrap().any(|g| g
                .unwrap()
                .file_name()
                .to_string_lossy()
                .ends_with(".kopyalaniyor")));
        }
    }

    #[test]
    fn bozuk_paket_dosyasi_reddedilir_ve_yarim_dosya_kalmaz() {
        let t = tempfile::tempdir().unwrap();
        let kaynak = paket(t.path());
        let lin = kaynak.parent().unwrap().join("linux");
        ozet_yaz(&lin);
        // İndirmede bozulmuş gibi: özet yazıldıktan sonra dosya değişir.
        fs::write(lin.join("emanet"), b"bozuk").unwrap();
        let usb = t.path().join("usb");
        fs::create_dir(&usb).unwrap();
        let e = hazirla(&usb, &kaynak, &[Sistem::Linux]).unwrap_err();
        assert_eq!(e.kind(), io::ErrorKind::InvalidData);
        assert!(e.to_string().contains("emanet"), "{e}");
        assert!(e.to_string().contains("SHA-256"), "{e}");
        let h = usb.join("Emanet/linux");
        assert!(!h.join("emanet").exists());
        assert!(!h.join("emanet.kopyalaniyor").exists());
        let u = crate::UygulamaHatasi::from(e);
        assert_eq!(u.kod, "dogrulama");
        assert!(!u.mesaj.starts_with("giriş/çıkış"), "{}", u.mesaj);
    }

    #[test]
    fn bozuk_webview2_dosyasi_da_yakalanir() {
        let t = tempfile::tempdir().unwrap();
        let kaynak = paket(t.path());
        let win = kaynak.parent().unwrap().join("windows");
        ozet_yaz(&win);
        fs::write(win.join("webview2/alt/msedgewebview2.exe"), b"degisti").unwrap();
        let usb = t.path().join("usb");
        fs::create_dir(&usb).unwrap();
        let e = hazirla(&usb, &kaynak, &[Sistem::Windows]).unwrap_err();
        assert!(
            e.to_string().contains("webview2/alt/msedgewebview2.exe"),
            "{e}"
        );
    }

    #[test]
    fn ozet_dosyasi_yoksa_yine_de_yazma_denetlenir() {
        // Özet dosyası olmayan (geliştirici) paketi: kopya yeniden okunup kaynakla karşılaştırılır.
        let t = tempfile::tempdir().unwrap();
        let kaynak = paket(t.path());
        let usb = t.path().join("usb");
        fs::create_dir(&usb).unwrap();
        hazirla(&usb, &kaynak, &[Sistem::Linux]).unwrap();
        let h = usb.join("Emanet/linux");
        assert!(!h.join(OZET_DOSYASI).exists());
        assert_eq!(fs::read(h.join("emanet")).unwrap(), b"emanet");
    }

    #[cfg(unix)]
    #[test]
    fn calistirma_izni_korunur() {
        use std::os::unix::fs::PermissionsExt;
        let t = tempfile::tempdir().unwrap();
        let kaynak = paket(t.path());
        let lin = kaynak.parent().unwrap().join("linux");
        fs::set_permissions(lin.join("emanet"), fs::Permissions::from_mode(0o755)).unwrap();
        let usb = t.path().join("usb");
        fs::create_dir(&usb).unwrap();
        hazirla(&usb, &kaynak, &[Sistem::Linux]).unwrap();
        let m = fs::metadata(usb.join("Emanet/linux/emanet"))
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(m & 0o111, 0o111);
    }

    #[test]
    fn var_olan_eski_program_guncellenir() {
        let t = tempfile::tempdir().unwrap();
        let kaynak = paket(t.path());
        let usb = t.path().join("usb");
        fs::create_dir_all(usb.join("Emanet/linux")).unwrap();
        fs::write(usb.join("Emanet/linux/emanet"), b"eski surum").unwrap();
        hazirla(&usb, &kaynak, &[Sistem::Linux]).unwrap();
        assert_eq!(
            fs::read(usb.join("Emanet/linux/emanet")).unwrap(),
            b"emanet"
        );
    }
}

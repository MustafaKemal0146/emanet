// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only

//! USB düzeni (TASARIM.md §6): `USB/BENİOKU.txt` ve `USB/Emanet/{windows,linux,kasa}/`.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

const BENIOKU: &str = "\
EMANET — Şifreli kasa
=====================

Bu USB bellekte Emanet ile şifrelenmiş bir kasa var. Dosyalar \"Emanet/kasa\"
klasöründedir ve şifre olmadan okunamaz.

Açmak için:

  Windows:  Emanet\\windows\\emanet.exe
  Linux:    Emanet/linux/emanet
            (Çalışmazsa: sh -c 'cp Emanet/linux/emanet /tmp/ && chmod +x /tmp/emanet && /tmp/emanet --kasa Emanet/kasa listele')

Komut satırı kullanımı:  emanet --yardim

Önemli:
- Şifreni unutursan ve kurtarma anahtarın yoksa kasayı kimse açamaz.
- Kasa klasörünün (Emanet/kasa) bir kopyasını başka bir diske ya da buluta
  almanı öneririz. Kopya da şifrelidir; USB bozulursa tek gerçek önlem budur.
- Yazma sürerken USB'yi çekme. Çekilirse Emanet bir sonraki açılışta kasayı
  tutarlı hâle getirir, ama yarım kalan işlemi yeniden yapman gerekebilir.

Emanet özgür yazılımdır (AGPL-3.0). Copyright © 2026 Mustafa Kemal Çıngıl.
";

/// USB düzenini hazırlar ve kasa klasörünü döndürür. Bu programı kendi sistem klasörüne,
/// verilen diğer programları da kendi klasörlerine kopyalar.
pub fn hazirla(usb: &Path, windows: Option<&Path>, linux: Option<&Path>) -> io::Result<PathBuf> {
    if !usb.is_dir() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            format!("USB kökü bulunamadı: {}", usb.display()),
        ));
    }
    let emanet = usb.join("Emanet");
    let kasa = emanet.join("kasa");
    fs::create_dir_all(&kasa)?;
    let kendi = std::env::current_exe()?;
    let (kendi_hedef, windows, linux) = if cfg!(windows) {
        (emanet.join("windows").join("emanet.exe"), None, linux)
    } else {
        (emanet.join("linux").join("emanet"), windows, None)
    };
    kopyala(&kendi, &kendi_hedef)?;
    if let Some(w) = windows {
        kopyala(w, &emanet.join("windows").join("emanet.exe"))?;
    }
    if let Some(l) = linux {
        kopyala(l, &emanet.join("linux").join("emanet"))?;
    }
    let benioku = usb.join("BENİOKU.txt");
    if !benioku.exists() {
        // Windows Not Defteri için CRLF.
        fs::write(&benioku, BENIOKU.replace('\n', "\r\n"))?;
    }
    Ok(kasa)
}

fn kopyala(kaynak: &Path, hedef: &Path) -> io::Result<()> {
    if let Some(ust) = hedef.parent() {
        fs::create_dir_all(ust)?;
    }
    if kaynak.canonicalize().ok() == hedef.canonicalize().ok() && hedef.exists() {
        return Ok(());
    }
    fs::copy(kaynak, hedef)?;
    Ok(())
}

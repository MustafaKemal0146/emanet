// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only

//! `emanet` programının uçtan uca testleri. Şifreler `--sifre-stdin` ile verilir.

use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Output, Stdio};

const SIFRE: &str = "mavi kedi yedi elma";

fn calistir(kasa: &Path, girdi: &str, argumanlar: &[&str]) -> Output {
    let mut c = Command::new(env!("CARGO_BIN_EXE_emanet"))
        .arg("--kasa")
        .arg(kasa)
        .arg("--sifre-stdin")
        .args(argumanlar)
        .env_remove("EMANET_KASA")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // Program şifre sormadan çıkabilir; o zaman yazma "broken pipe" verir, sorun değil.
    let _ = c.stdin.take().unwrap().write_all(girdi.as_bytes());
    c.wait_with_output().unwrap()
}

fn basarili(kasa: &Path, girdi: &str, argumanlar: &[&str]) -> String {
    let o = calistir(kasa, girdi, argumanlar);
    assert!(
        o.status.success(),
        "{argumanlar:?} başarısız: {}",
        String::from_utf8_lossy(&o.stderr)
    );
    String::from_utf8(o.stdout).unwrap()
}

fn sifreyle(s: &str) -> String {
    format!("{s}\n")
}

fn kur(kasa: &Path, ek: &[&str]) -> Output {
    let mut a = vec!["kur", "--kdf-bellek", "128", "--kdf-tekrar", "3"];
    a.extend_from_slice(ek);
    calistir(kasa, &sifreyle(SIFRE), &a)
}

#[test]
fn temel_akis() {
    let d = tempfile::tempdir().unwrap();
    let kasa = d.path().join("kasa");
    assert!(kur(&kasa, &[]).status.success());
    // İkinci kurulum reddedilir.
    assert_eq!(kur(&kasa, &[]).status.code(), Some(1));

    let kaynak = d.path().join("kaynak");
    fs::create_dir_all(kaynak.join("iç klasör")).unwrap();
    fs::write(kaynak.join("not.txt"), "gizli not").unwrap();
    fs::write(
        kaynak.join("iç klasör").join("ğüşıöç.bin"),
        vec![7u8; 200_000],
    )
    .unwrap();
    let p = sifreyle(SIFRE);
    basarili(&kasa, &p, &["ekle", kaynak.to_str().unwrap(), "-r"]);
    basarili(&kasa, &p, &["klasor", "/belgeler"]);
    basarili(&kasa, &p, &["tasi", "/kaynak/not.txt", "/belgeler/not.txt"]);

    let liste = basarili(&kasa, &p, &["listele", "/belgeler"]);
    assert!(liste.contains("not.txt"), "{liste}");
    assert_eq!(
        basarili(&kasa, &p, &["oku", "/belgeler/not.txt"]),
        "gizli not"
    );

    let hedef = d.path().join("dis");
    basarili(
        &kasa,
        &p,
        &["disa-aktar", "/kaynak", hedef.to_str().unwrap(), "-r"],
    );
    assert_eq!(
        fs::read(hedef.join("iç klasör").join("ğüşıöç.bin")).unwrap(),
        vec![7u8; 200_000]
    );
    // Var olan dosyanın üstüne izinsiz yazılmaz.
    let o = calistir(
        &kasa,
        &p,
        &[
            "disa-aktar",
            "/belgeler/not.txt",
            hedef.join("iç klasör").join("ğüşıöç.bin").to_str().unwrap(),
        ],
    );
    assert_eq!(o.status.code(), Some(1));
    assert_eq!(
        fs::read(hedef.join("iç klasör").join("ğüşıöç.bin"))
            .unwrap()
            .len(),
        200_000
    );

    // Silme onay ister; "h" ile vazgeçilir, -y ile sorulmaz.
    basarili(
        &kasa,
        &format!("{SIFRE}\nh\n"),
        &["sil", "/belgeler/not.txt"],
    );
    assert!(basarili(&kasa, &p, &["listele", "/belgeler"]).contains("not.txt"));
    basarili(
        &kasa,
        &format!("{SIFRE}\ne\n"),
        &["sil", "/belgeler/not.txt"],
    );
    assert!(!basarili(&kasa, &p, &["listele", "/belgeler"]).contains("not.txt"));
    basarili(&kasa, &p, &["sil", "/kaynak", "-r", "-y"]);
    assert!(!basarili(&kasa, &p, &["listele"]).contains("kaynak"));

    let bilgi = basarili(&kasa, &p, &["bilgi"]);
    assert!(bilgi.contains("128 MiB"), "{bilgi}");
    if cfg!(any(target_os = "linux", windows)) {
        assert!(bilgi.contains("Anahtar belleği: kilitli"), "{bilgi}");
    }
    // Korumayı artır: yalnızca güçlendirir, şifre aynı kalır.
    basarili(
        &kasa,
        &format!("{SIFRE}\n{SIFRE}\n"),
        &["koruma-artir", "--kdf-bellek", "160", "--kdf-tekrar", "3"],
    );
    assert!(basarili(&kasa, &p, &["bilgi"]).contains("160 MiB"));
    basarili(&kasa, &p, &["koruma-artir", "--kdf-bellek", "128"]);
    assert!(basarili(&kasa, &p, &["bilgi"]).contains("160 MiB"));
    // Alt sınırın altı reddedilir.
    assert_eq!(
        calistir(
            &kasa,
            &format!("{SIFRE}\n{SIFRE}\n"),
            &["koruma-artir", "--kdf-bellek", "200", "--kdf-tekrar", "1"]
        )
        .status
        .code(),
        Some(1)
    );
    assert!(basarili(&kasa, &p, &["onar", "--tam"]).contains("Sorun bulunmadı"));

    // Kasa klasöründe şifresiz içerik ya da dosya adı yoktur.
    for g in walk(&kasa) {
        let b = fs::read(&g).unwrap();
        assert!(!b.windows(9).any(|w| w == b"gizli not"));
        let ad = g.file_name().unwrap().to_string_lossy();
        assert!(!ad.contains("not") && !ad.contains("klas"), "{ad}");
    }
}

fn walk(p: &Path) -> Vec<std::path::PathBuf> {
    let mut v = Vec::new();
    for g in fs::read_dir(p).unwrap() {
        let g = g.unwrap().path();
        if g.is_dir() {
            v.extend(walk(&g));
        } else {
            v.push(g);
        }
    }
    v
}

#[test]
fn yanlis_sifre_ve_kilit() {
    let d = tempfile::tempdir().unwrap();
    let kasa = d.path().join("kasa");
    assert!(kur(&kasa, &[]).status.success());
    for _ in 0..5 {
        let o = calistir(&kasa, "yanlis\n", &["listele"]);
        assert_eq!(o.status.code(), Some(3));
    }
    // Beşinci yanlıştan sonra doğru şifre bile beklemeye takılır.
    let o = calistir(&kasa, &sifreyle(SIFRE), &["listele"]);
    assert_eq!(o.status.code(), Some(3));
    assert!(String::from_utf8_lossy(&o.stderr).contains("yanlış deneme"));
}

#[test]
fn kurtarma_sifre_ve_anahtar_yenileme() {
    let d = tempfile::tempdir().unwrap();
    let kasa = d.path().join("kasa");
    let o = kur(&kasa, &["--kurtarma", "--boyut-gizle"]);
    assert!(o.status.success());
    let cikti = String::from_utf8(o.stdout).unwrap();
    let anahtar = cikti
        .lines()
        .map(str::trim)
        .find(|l| l.len() > 40 && l.contains('-'))
        .expect("kurtarma anahtarı yazılmadı")
        .to_string();
    let dosya = d.path().join("a.txt");
    fs::write(&dosya, "içerik").unwrap();
    basarili(&kasa, &sifreyle(SIFRE), &["ekle", dosya.to_str().unwrap()]);

    // Şifre değiştir.
    basarili(
        &kasa,
        &format!("{SIFRE}\nyeni şifre bu olsun\n"),
        &["sifre"],
    );
    assert_eq!(
        calistir(&kasa, &sifreyle(SIFRE), &["listele"])
            .status
            .code(),
        Some(3)
    );
    let yeni = sifreyle("yeni şifre bu olsun");
    assert!(basarili(&kasa, &yeni, &["listele"]).contains("a.txt"));

    // Kurtarma anahtarıyla aç ve üçüncü şifreyi belirle.
    basarili(
        &kasa,
        &format!("{}\nüçüncü şifre burada\n", anahtar.to_lowercase()),
        &["kurtar"],
    );
    let ucuncu = sifreyle("üçüncü şifre burada");
    assert_eq!(basarili(&kasa, &ucuncu, &["oku", "/a.txt"]), "içerik");

    // Anahtar yenileme kurtarma anahtarını değiştirir.
    let o = calistir(
        &kasa,
        "üçüncü şifre burada\nüçüncü şifre burada\n",
        &["anahtar-yenile"],
    );
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let yeni_cikti = String::from_utf8(o.stdout).unwrap();
    assert!(yeni_cikti.contains("KURTARMA ANAHTARI"));
    let o = calistir(&kasa, &format!("{anahtar}\nx y z t\n"), &["kurtar"]);
    assert_eq!(
        o.status.code(),
        Some(3),
        "eski kurtarma anahtarı çalışmamalı"
    );
    assert_eq!(basarili(&kasa, &ucuncu, &["oku", "/a.txt"]), "içerik");

    basarili(&kasa, &ucuncu, &["kurtarma", "kaldir"]);
    assert!(basarili(&kasa, &ucuncu, &["bilgi"]).contains("Kurtarma anahtarı: yok"));
}

#[test]
fn usb_duzeni() {
    let d = tempfile::tempdir().unwrap();
    let usb = d.path().join("usb");
    fs::create_dir(&usb).unwrap();
    let o = Command::new(env!("CARGO_BIN_EXE_emanet"))
        .args([
            "--sifre-stdin",
            "kur",
            "--kdf-bellek",
            "128",
            "--kdf-tekrar",
            "3",
            "--usb",
        ])
        .arg(&usb)
        .env_remove("EMANET_KASA")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .and_then(|mut c| {
            c.stdin
                .take()
                .unwrap()
                .write_all(sifreyle(SIFRE).as_bytes())?;
            c.wait_with_output()
        })
        .unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    assert!(usb.join("BENİOKU.txt").is_file());
    assert!(usb.join("Emanet/kasa/kasa.emanet").is_file());
    let program = if cfg!(windows) {
        "Emanet/windows/emanet.exe"
    } else {
        "Emanet/linux/emanet"
    };
    assert!(usb.join(program).is_file());
    // Kopyalanan program, yanındaki ../kasa'yı varsayılan olarak açar.
    let o = Command::new(usb.join(program))
        .args(["--sifre-stdin", "bilgi"])
        .env_remove("EMANET_KASA")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .and_then(|mut c| {
            c.stdin
                .take()
                .unwrap()
                .write_all(sifreyle(SIFRE).as_bytes())?;
            c.wait_with_output()
        })
        .unwrap();
    assert!(o.status.success());
}

#[test]
fn kullanim_hatalari() {
    let d = tempfile::tempdir().unwrap();
    let kasa = d.path().join("yok");
    assert_eq!(calistir(&kasa, "", &["uydurma"]).status.code(), Some(2));
    assert_eq!(
        calistir(&kasa, "", &["listele", "--bilinmeyen"])
            .status
            .code(),
        Some(2)
    );
    assert_eq!(calistir(&kasa, "", &["oku"]).status.code(), Some(2));
    // Kasa yokken açılış hata verir, şifre sormaz.
    assert_eq!(calistir(&kasa, "", &["listele"]).status.code(), Some(1));
    assert!(calistir(&kasa, "", &["--yardim"]).status.success());
    // Sürüm, komut olmadan da yazılır.
    for b in ["--surum", "--version", "-V"] {
        let o = calistir(&kasa, "", &[b]);
        assert!(o.status.success());
        let cikti = String::from_utf8(o.stdout).unwrap();
        assert!(cikti.starts_with("emanet "), "{b}: {cikti}");
    }
}

/// USB çekme testinin otomatik benzeri: yazan süreç rastgele anlarda öldürülür (USB çekilince
/// program da yarıda kalır; işletim sistemi önbelleği ayrıca docs/USB-TESTI.md ile elle
/// denenir). Her öldürmeden sonra kasa açılmalı ve görünen her dosya tam ve doğru olmalı.
#[test]
fn usb_testi_oldurme_sonrasi_tutarli() {
    let d = tempfile::tempdir().unwrap();
    let kasa = d.path().join("kasa");
    assert!(kur(&kasa, &[]).status.success());
    let p = sifreyle(SIFRE);
    for (tur, bekle_ms) in [40u64, 230, 510, 90, 770, 330].into_iter().enumerate() {
        let mut c = Command::new(env!("CARGO_BIN_EXE_emanet"))
            .arg("--kasa")
            .arg(&kasa)
            .args(["--sifre-stdin", "usb-testi", "yaz", "--sure", "60"])
            .args(["--tohum", &format!("{:x}", 0xE0E0 + tur)])
            .env_remove("EMANET_KASA")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let _ = c.stdin.take().unwrap().write_all(p.as_bytes());
        // Şifre çözme (Argon2id) paralel testlerde yavaş olabilir: süreyi ilk işlemden say.
        let (gonder, al) = std::sync::mpsc::channel();
        let cikti = c.stdout.take().unwrap();
        let okuyucu = std::thread::spawn(move || {
            use std::io::BufRead;
            for satir in std::io::BufReader::new(cikti).lines().map_while(Result::ok) {
                if satir.starts_with('[') {
                    let _ = gonder.send(());
                }
            }
        });
        al.recv_timeout(std::time::Duration::from_secs(120))
            .expect("yazma başlamadı");
        std::thread::sleep(std::time::Duration::from_millis(bekle_ms));
        c.kill().unwrap();
        okuyucu.join().unwrap();
        c.wait().unwrap();

        let o = calistir(&kasa, &p, &["usb-testi", "denetle"]);
        let cikti = String::from_utf8_lossy(&o.stdout);
        assert!(
            o.status.success(),
            "{tur}. öldürmeden sonra denetim kaldı:\n{cikti}\n{}",
            String::from_utf8_lossy(&o.stderr)
        );
        assert!(cikti.contains("SONUÇ: GEÇTİ"), "{cikti}");
    }
    // En az bir şey yazılmış olmalı (yoksa test hiçbir şey denememiştir).
    let o = basarili(&kasa, &p, &["usb-testi", "denetle", "--temizle"]);
    let dogru: usize = o
        .lines()
        .find_map(|s| s.strip_prefix("Test dosyası doğru: "))
        .and_then(|s| s.trim().parse().ok())
        .unwrap();
    assert!(dogru > 0, "{o}");
    assert!(o.contains("Test klasörü silindi."), "{o}");
}

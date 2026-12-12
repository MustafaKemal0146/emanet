// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only

//! `emanet` komut satırı programı. Arayüzden önce kasayı uçtan uca kullanılabilir kılar;
//! betiklerden kullanım için şifreler `--sifre-stdin` ile standart girdiden okunabilir.

#![forbid(unsafe_code)]

mod arg;
mod usb;
mod usb_testi;

use std::fs;
use std::io::{self, BufRead, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Duration;

use emanet_core::sifre_gucu::{self, Seviye};
use emanet_vault::{
    bekleme_suresi, kasa_var_mi, olcum, Ayarlar, Kasa, KasaHatasi, KayitTuru, KdfParametreleri,
    KurtarmaAnahtari, Kurulum, Sifre,
};
use zeroize::Zeroizing;

use arg::Argumanlar;

const YARDIM: &str = "\
Emanet: USB bellek için taşınabilir, çevrimdışı şifreli kasa.

Kullanım: emanet [--kasa KLASÖR] [--sifre-stdin] KOMUT [ARGÜMANLAR]

Komutlar:
  kur [--kurtarma] [--boyut-gizle] [--usb USB_KÖKÜ]
                            Yeni kasa kurar. --usb verilirse USB/Emanet/ düzeni
                            (program, kasa/, BENİOKU.txt) oluşturulur.
  bilgi                     Kasa hakkında bilgi.
  listele [KLASÖR]          Klasördeki kayıtlar (varsayılan: /).
  ekle KAYNAK... [--hedef KLASÖR] [-r] [--ustune-yaz]
                            Dosya ya da klasör (-r) ekler.
  disa-aktar YOL HEDEF [-r] [--ustune-yaz]
                            Dosyayı ŞİFRESİZ olarak HEDEF'e yazar.
  oku YOL                   Dosyayı standart çıktıya yazar (şifresiz).
  klasor YOL                Klasör oluşturur.
  tasi KAYNAK HEDEF         Taşır ya da yeniden adlandırır.
  sil YOL [-r] [-y]         Siler (onay sorar; -y sormaz).
  sifre                     Şifreyi değiştirir.
  koruma-artir [--kdf-bellek MiB --kdf-tekrar N]
                            Bu bilgisayarda yeniden ölçüp şifre korumasını güçlendirir.
  kurtar                    Kurtarma anahtarıyla açar ve yeni şifre belirler.
  kurtarma olustur|kaldir   Kurtarma anahtarı üretir ya da kaldırır.
  anahtar-yenile            Yeni ana anahtar üretir, bütün dosyaları yeniden şifreler.
  onar [--tam] [--ekle]     Tarar; --tam her dosyayı doğrular, --ekle yarım kalan
                            dosyaları geri ekler.
  usb-testi yaz [--sure SANİYE] [--tohum ONALTILIK]
                            USB çekme testi: /usb-testi klasörüne durmadan yazar
                            (docs/USB-TESTI.md).
  usb-testi denetle [--temizle]
                            Çekme sonrası kasayı ve test dosyalarını doğrular.

Varsayılan kasa: EMANET_KASA ortam değişkeni, yoksa programın yanındaki ../kasa.
";

/// Çıkış kodları.
const HATA: u8 = 1;
const KULLANIM: u8 = 2;
const SIFRE: u8 = 3;

struct Baglam {
    kasa: PathBuf,
    sifre_stdin: bool,
    stdin_satirlari: Option<io::Lines<io::StdinLock<'static>>>,
}

impl Baglam {
    fn sifre_al(&mut self, istem: &str) -> Result<Sifre, Hata> {
        let metin = if self.sifre_stdin {
            let satirlar = self
                .stdin_satirlari
                .get_or_insert_with(|| io::stdin().lock().lines());
            Zeroizing::new(
                satirlar
                    .next()
                    .ok_or_else(|| Hata::Kullanim("standart girdide şifre yok".into()))??,
            )
        } else {
            Zeroizing::new(rpassword::prompt_password(istem)?)
        };
        let s = Sifre::yeni(metin.trim_end_matches(['\r', '\n']));
        if s.bos_mu() {
            return Err(Hata::Kullanim("şifre boş olamaz".into()));
        }
        Ok(s)
    }

    fn satir_al(&mut self, istem: &str) -> Result<Zeroizing<String>, Hata> {
        if !self.sifre_stdin {
            eprint!("{istem}");
            io::stderr().flush()?;
        }
        let satirlar = self
            .stdin_satirlari
            .get_or_insert_with(|| io::stdin().lock().lines());
        Ok(Zeroizing::new(
            satirlar.next().unwrap_or(Ok(String::new()))?,
        ))
    }

    /// Yeni şifreyi (gerekirse iki kez) alır ve gücünü bildirir; zayıf şifreyi reddetmez.
    fn yeni_sifre_al(&mut self) -> Result<Sifre, Hata> {
        let s = self.sifre_al("Yeni şifre: ")?;
        if !self.sifre_stdin {
            let t = self.sifre_al("Yeni şifre (tekrar): ")?;
            if s.baytlar() != t.baytlar() {
                return Err(Hata::Kullanim("şifreler aynı değil".into()));
            }
        }
        let metin = String::from_utf8_lossy(s.baytlar());
        let tahmin = sifre_gucu::tahmin(&metin);
        let seviye = match tahmin.seviye {
            Seviye::CokZayif => "çok zayıf",
            Seviye::Zayif => "zayıf",
            Seviye::Orta => "orta",
            Seviye::Guclu => "güçlü",
        };
        eprintln!(
            "Şifre gücü: {seviye}. USB'yi çalan biri bu şifreyi tek bilgisayarla tahminen {} içinde bulabilir.",
            sifre_gucu::sure_metni(tahmin.saniye)
        );
        if matches!(tahmin.seviye, Seviye::CokZayif | Seviye::Zayif) {
            eprintln!("Öneri: birbiriyle ilgisiz 4-5 kelimeden oluşan bir cümle kullan.");
        }
        Ok(s)
    }

    fn ac(&mut self) -> Result<Kasa, Hata> {
        if !kasa_var_mi(&self.kasa) {
            return Err(Hata::Kasa(KasaHatasi::KasaYok));
        }
        if let Some(kalan) = bekleme_suresi(&self.kasa, &Ayarlar::default()) {
            return Err(Hata::Kasa(KasaHatasi::Kilitli { kalan }));
        }
        let s = self.sifre_al("Şifre: ")?;
        let k = Kasa::ac(&self.kasa, &s, Ayarlar::default())?;
        rapor_yaz(&k);
        Ok(k)
    }
}

fn rapor_yaz(k: &Kasa) {
    let r = k.acilis_raporu();
    if r.duzeltilen > 0 {
        eprintln!(
            "Not: yarım kalmış bir yazma tamamlandı ya da geri alındı ({}).",
            r.duzeltilen
        );
    }
    if r.cift > 0 {
        eprintln!(
            "Uyarı: {} kayıt iki klasörde birden görünüyor. Ayrıntı için: emanet onar",
            r.cift
        );
    }
    if r.sahipsiz > 0 {
        eprintln!(
            "Uyarı: yarım kalan {} kayıt bulundu. Geri eklemek için: emanet onar --ekle",
            r.sahipsiz
        );
    }
    for (yol, neden) in &r.bozuk {
        eprintln!("Uyarı: {yol} okunamıyor: {neden}");
    }
    if r.yenileme_yarim {
        eprintln!(
            "Uyarı: yarım kalmış bir anahtar yenileme var. Tamamlamak için: emanet anahtar-yenile"
        );
    }
}

#[derive(Debug)]
enum Hata {
    Kullanim(String),
    Kasa(KasaHatasi),
    Gc(io::Error),
    /// İşlem çalıştı ama sonucu olumsuz (örneğin USB testi bozuk dosya buldu).
    Basarisiz(String),
}

impl From<KasaHatasi> for Hata {
    fn from(e: KasaHatasi) -> Self {
        Hata::Kasa(e)
    }
}
impl From<io::Error> for Hata {
    fn from(e: io::Error) -> Self {
        Hata::Gc(e)
    }
}
impl From<emanet_core::Hata> for Hata {
    fn from(e: emanet_core::Hata) -> Self {
        Hata::Kasa(e.into())
    }
}

fn sure(d: Duration) -> String {
    let s = d.as_secs();
    if s >= 60 {
        format!("{} dakika {} saniye", s / 60, s % 60)
    } else {
        format!("{s} saniye")
    }
}

fn main() -> ExitCode {
    // Şifre sorulmadan önce: çekirdek dökümü ve bellek okuma kapatılır (TASARIM.md §10.1).
    let _ = emanet_platform::sureci_sertlestir();
    match calistir(std::env::args().skip(1)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(Hata::Kullanim(m)) => {
            eprintln!("emanet: {m}\nYardım için: emanet --yardim");
            ExitCode::from(KULLANIM)
        }
        Err(Hata::Kasa(KasaHatasi::Kilitli { kalan })) => {
            eprintln!(
                "emanet: çok fazla yanlış deneme. {} sonra yeniden dene.",
                sure(kalan)
            );
            ExitCode::from(SIFRE)
        }
        Err(Hata::Kasa(KasaHatasi::YanlisSifre)) => {
            eprintln!("emanet: şifre yanlış.");
            ExitCode::from(SIFRE)
        }
        Err(Hata::Kasa(e)) => {
            eprintln!("emanet: {e}");
            ExitCode::from(HATA)
        }
        Err(Hata::Gc(e)) => {
            eprintln!("emanet: {e}");
            ExitCode::from(HATA)
        }
        Err(Hata::Basarisiz(m)) => {
            eprintln!("emanet: {m}");
            ExitCode::from(HATA)
        }
    }
}

fn varsayilan_kasa() -> PathBuf {
    if let Some(k) = std::env::var_os("EMANET_KASA") {
        return PathBuf::from(k);
    }
    std::env::current_exe()
        .ok()
        .and_then(|e| e.parent().and_then(|p| p.parent()).map(|p| p.join("kasa")))
        .unwrap_or_else(|| PathBuf::from("kasa"))
}

fn calistir(argumanlar: impl IntoIterator<Item = String>) -> Result<(), Hata> {
    let mut a = Argumanlar::ayristir(argumanlar).map_err(Hata::Kullanim)?;
    // Sürüm, komut verilmeden de sorulabilsin: `emanet --surum` / `emanet --version`.
    if a.bayrak("--surum") | a.bayrak("--version") | a.bayrak("-V") {
        println!("emanet {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    if a.bayrak("--yardim") | a.bayrak("--help") | a.bayrak("-h") || a.konumsal.is_empty() {
        print!("{YARDIM}");
        return Ok(());
    }
    let mut b = Baglam {
        kasa: a
            .secenek("--kasa")
            .map(PathBuf::from)
            .unwrap_or_else(varsayilan_kasa),
        sifre_stdin: a.bayrak("--sifre-stdin"),
        stdin_satirlari: None,
    };
    let komut = a.konumsal.remove(0);
    match komut.as_str() {
        "kur" => kur(&mut b, &mut a),
        "bilgi" => {
            a.bitir().map_err(Hata::Kullanim)?;
            let k = b.ac()?;
            println!("Kasa: {}", k.klasor().display());
            println!("Kimlik: {}", k.kimlik());
            let p = k.kdf();
            println!(
                "Argon2id: {} MiB bellek, {} tekrar, {} şerit",
                p.bellek_kib / 1024,
                p.tekrar,
                p.paralellik
            );
            println!(
                "Kurtarma anahtarı: {}",
                if k.kurtarma_var() { "var" } else { "yok" }
            );
            println!(
                "Boyut gizleme: {}",
                if k.boyut_gizleme() {
                    "açık"
                } else {
                    "kapalı"
                }
            );
            let bellek = match emanet_platform::havuz_durumu() {
                Some(d) if d.kilitli => "kilitli (takas alanına yazılmaz)",
                Some(_) => "kilitlenemedi (işletim sistemi izin vermedi)",
                None => "kilitli bellek ayrılamadı",
            };
            println!("Anahtar belleği: {bellek}");
            Ok(())
        }
        "listele" | "ls" => {
            let klasor = a.konumsal.first().cloned().unwrap_or_else(|| "/".into());
            a.bitir().map_err(Hata::Kullanim)?;
            let k = b.ac()?;
            for g in k.listele(&klasor)? {
                match g.tur {
                    KayitTuru::Dizin => {
                        println!("{:>10}  {}  {}/", "klasör", tarih(g.degistirilme), g.ad)
                    }
                    KayitTuru::Dosya => println!(
                        "{:>10}  {}  {}",
                        boyut(g.boyut),
                        tarih(g.degistirilme),
                        g.ad
                    ),
                }
            }
            Ok(())
        }
        "ekle" => ekle(&mut b, &mut a),
        "disa-aktar" => disa_aktar(&mut b, &mut a),
        "oku" => {
            let [yol] = konumsal::<1>(&a, "oku YOL")?;
            a.bitir().map_err(Hata::Kullanim)?;
            let k = b.ac()?;
            let mut cikti = io::stdout().lock();
            k.disa_aktar(&yol, &mut cikti)?;
            cikti.flush()?;
            Ok(())
        }
        "klasor" => {
            let [yol] = konumsal::<1>(&a, "klasor YOL")?;
            a.bitir().map_err(Hata::Kullanim)?;
            b.ac()?.klasor_olustur(&yol)?;
            Ok(())
        }
        "tasi" => {
            let [kaynak, hedef] = konumsal::<2>(&a, "tasi KAYNAK HEDEF")?;
            a.bitir().map_err(Hata::Kullanim)?;
            b.ac()?.tasi(&kaynak, &hedef)?;
            Ok(())
        }
        "sil" => {
            let [yol] = konumsal::<1>(&a, "sil YOL")?;
            let ozyineli = a.bayrak("--ozyineli");
            let evet = a.bayrak("--evet");
            a.bitir().map_err(Hata::Kullanim)?;
            let mut k = b.ac()?;
            let g = k.bilgi(&yol)?;
            if !evet {
                let tur = if g.tur == KayitTuru::Dizin {
                    "klasörü (içindekilerle birlikte)"
                } else {
                    "dosyasını"
                };
                let cevap = b.satir_al(&format!(
                    "\"{}\" {tur} silmek istiyor musun? Geri alınamaz. [e/H] ",
                    g.ad
                ))?;
                if !matches!(cevap.trim().to_lowercase().as_str(), "e" | "evet") {
                    eprintln!("Vazgeçildi.");
                    return Ok(());
                }
            }
            k.sil(&yol, ozyineli)?;
            eprintln!(
                "Silindi. Not: flash bellekte silinen şifreli veri fiziksel olarak kalabilir."
            );
            Ok(())
        }
        "sifre" => {
            a.bitir().map_err(Hata::Kullanim)?;
            let mut k = b.ac()?;
            let yeni = b.yeni_sifre_al()?;
            k.sifre_degistir(&yeni, None)?;
            eprintln!("Şifre değiştirildi.");
            eprintln!(
                "Not: kasanın eski bir kopyası eski şifreyle hâlâ açılır. Şifrenin sızdığından \
                 şüpheleniyorsan: emanet anahtar-yenile"
            );
            Ok(())
        }
        "koruma-artir" => {
            let kdf = kdf_secenekleri(&mut a)?;
            a.bitir().map_err(Hata::Kullanim)?;
            let mut k = b.ac()?;
            let eski = k.kdf();
            let yeni = match kdf {
                Some(p) => p,
                None => {
                    eprintln!("Bu bilgisayarda şifre koruması ölçülüyor...");
                    olcum::olc(olcum::HEDEF)?
                }
            };
            if yeni.bellek_kib <= eski.bellek_kib && yeni.tekrar <= eski.tekrar {
                eprintln!(
                    "Koruma zaten bu düzeyde ya da daha güçlü ({} MiB, {} tekrar); değişiklik yapılmadı.",
                    eski.bellek_kib / 1024,
                    eski.tekrar
                );
                return Ok(());
            }
            let s = b.sifre_al("Onay için şifre: ")?;
            k.sifre_degistir(&s, Some(yeni))?;
            eprintln!(
                "Koruma güçlendirildi: {} MiB, {} tekrar (önceki: {} MiB, {} tekrar).",
                yeni.bellek_kib / 1024,
                yeni.tekrar,
                eski.bellek_kib / 1024,
                eski.tekrar
            );
            eprintln!("Not: eski bilgisayarlarda kasanın açılması artık daha uzun sürebilir.");
            Ok(())
        }
        "kurtar" => {
            a.bitir().map_err(Hata::Kullanim)?;
            let metin = b.satir_al("Kurtarma anahtarı: ")?;
            let ka = KurtarmaAnahtari::ayristir(&metin)?;
            let yeni = b.yeni_sifre_al()?;
            let k = Kasa::kurtarma_ile_ac(&b.kasa, &ka, &yeni, None, Ayarlar::default())?;
            rapor_yaz(&k);
            eprintln!("Kasa açıldı ve yeni şifre belirlendi.");
            Ok(())
        }
        "kurtarma" => {
            let [alt] = konumsal::<1>(&a, "kurtarma olustur|kaldir")?;
            a.bitir().map_err(Hata::Kullanim)?;
            let mut k = b.ac()?;
            match alt.as_str() {
                "olustur" => {
                    let ka = k.kurtarma_olustur()?;
                    kurtarma_goster(&ka);
                }
                "kaldir" => {
                    k.kurtarma_kaldir()?;
                    eprintln!("Kurtarma anahtarı kaldırıldı. Şifreni unutursan kasa açılamaz.");
                }
                _ => return Err(Hata::Kullanim("kurtarma olustur|kaldir".into())),
            }
            Ok(())
        }
        "anahtar-yenile" => {
            a.bitir().map_err(Hata::Kullanim)?;
            let mut k = b.ac()?;
            let s = b.sifre_al("Onay için şifre: ")?;
            eprintln!("Bütün dosyalar yeniden şifreleniyor. Kesilirse aynı komutla devam edilir.");
            let ka = k.anahtari_yenile(&s)?;
            eprintln!("Anahtar yenilendi.");
            if let Some(ka) = ka {
                eprintln!("Eski kurtarma anahtarı artık çalışmıyor. Yenisi:");
                kurtarma_goster(&ka);
            }
            Ok(())
        }
        "usb-testi" => usb_testi_komutu(&mut b, &mut a),
        "onar" => {
            let tam = a.bayrak("--tam");
            let ekle = a.bayrak("--ekle");
            a.bitir().map_err(Hata::Kullanim)?;
            let mut k = b.ac()?;
            let r = k.onar(tam, ekle)?;
            for y in &r.geri_eklenen {
                println!("Geri eklendi: {y}");
            }
            for (y, n) in &r.bozuk {
                println!("Bozuk: {y}: {n}");
            }
            for y in &r.cift {
                println!("İki yerde kayıtlı: {y}");
            }
            if tam {
                println!("Doğrulanan dosya: {}", r.dogrulanan);
            }
            if r.bozuk.is_empty() && r.cift.is_empty() {
                println!("Sorun bulunmadı.");
            }
            Ok(())
        }
        diger => Err(Hata::Kullanim(format!("bilinmeyen komut: {diger}"))),
    }
}

fn usb_testi_komutu(b: &mut Baglam, a: &mut Argumanlar) -> Result<(), Hata> {
    let sure = a
        .secenek("--sure")
        .map(|s| {
            s.parse::<u64>()
                .map(Duration::from_secs)
                .map_err(|_| Hata::Kullanim("--sure saniye cinsinden sayı olmalı".into()))
        })
        .transpose()?;
    let tohum = a
        .secenek("--tohum")
        .map(|s| {
            u64::from_str_radix(&s, 16)
                .map_err(|_| Hata::Kullanim("--tohum onaltılık sayı olmalı".into()))
        })
        .transpose()?;
    let temizle = a.bayrak("--temizle");
    let [alt] = konumsal::<1>(a, "usb-testi yaz|denetle")?;
    a.bitir().map_err(Hata::Kullanim)?;
    match alt.as_str() {
        "yaz" => {
            let mut k = b.ac()?;
            usb_testi::yaz(&mut k, sure, tohum)?;
            Ok(())
        }
        "denetle" => {
            let mut k = b.ac()?;
            // Önce bütün kasa: dizin zinciri ve her dosyanın baştan sona doğrulanması.
            let r = k.onar(true, false)?;
            let d = usb_testi::denetle(&k)?;
            println!("Kasadaki dosyalar doğrulandı: {}", r.dogrulanan);
            println!("Test dosyası doğru: {}", d.dogru);
            for (y, n) in &r.bozuk {
                println!("BOZUK: {y}: {n}");
            }
            for y in &r.cift {
                println!("İki yerde kayıtlı: {y}");
            }
            for (y, n) in &d.yanlis {
                println!("YANLIŞ İÇERİK: {y}: {n}");
            }
            let sahipsiz = k.acilis_raporu().sahipsiz;
            if sahipsiz > 0 {
                println!(
                    "Yarım kalan ekleme: {sahipsiz} (beklenen; `emanet onar --ekle` ile geri eklenebilir)"
                );
            }
            if !r.bozuk.is_empty() || !d.yanlis.is_empty() {
                return Err(Hata::Basarisiz("SONUÇ: KALDI".into()));
            }
            // İki yerde kayıt bozulma değildir (yarım taşıma), ama onar ile giderilmeli.
            println!("SONUÇ: GEÇTİ");
            if temizle {
                match k.sil(usb_testi::KLASOR, true) {
                    Ok(()) => println!("Test klasörü silindi."),
                    Err(KasaHatasi::Bulunamadi(_)) => println!("Test klasörü zaten yok."),
                    Err(e) => return Err(e.into()),
                }
            }
            Ok(())
        }
        _ => Err(Hata::Kullanim(
            "kullanım: emanet usb-testi yaz|denetle".into(),
        )),
    }
}

fn konumsal<const N: usize>(a: &Argumanlar, kullanim: &str) -> Result<[String; N], Hata> {
    <[String; N]>::try_from(a.konumsal.clone())
        .map_err(|_| Hata::Kullanim(format!("kullanım: emanet {kullanim}")))
}

fn kurtarma_goster(ka: &KurtarmaAnahtari) {
    println!();
    println!("KURTARMA ANAHTARI (yalnızca şimdi gösteriliyor):");
    println!();
    println!("    {}", ka.goster().as_str());
    println!();
    println!("Bunu kâğıda yaz ve USB'den ayrı bir yerde sakla. Şifreni unutursan kasayı");
    println!("yalnızca bu anahtar açar. Kaybedersen ve şifreni unutursan kimse açamaz.");
}

fn kur(b: &mut Baglam, a: &mut Argumanlar) -> Result<(), Hata> {
    let kurtarma = a.bayrak("--kurtarma");
    let boyut_gizleme = a.bayrak("--boyut-gizle");
    let usb_koku = a.secenek("--usb").map(PathBuf::from);
    let windows = a.secenek("--windows-programi").map(PathBuf::from);
    let linux = a.secenek("--linux-programi").map(PathBuf::from);
    let kdf = kdf_secenekleri(a)?;
    a.bitir().map_err(Hata::Kullanim)?;
    if let Some(usb) = &usb_koku {
        b.kasa = usb::hazirla(usb, windows.as_deref(), linux.as_deref())?;
    }
    if kasa_var_mi(&b.kasa) {
        return Err(Hata::Kasa(KasaHatasi::KasaZatenVar));
    }
    let kdf = match kdf {
        Some(p) => p,
        None => {
            eprintln!("Bu bilgisayarda şifre koruması ölçülüyor...");
            olcum::olc(olcum::HEDEF)?
        }
    };
    let s = b.yeni_sifre_al()?;
    let (k, ka) = Kasa::kur(
        &b.kasa,
        &s,
        Kurulum {
            kdf,
            boyut_gizleme,
            kurtarma,
        },
        Ayarlar::default(),
    )?;
    eprintln!(
        "Kasa kuruldu: {} (Argon2id {} MiB, {} tekrar)",
        k.klasor().display(),
        kdf.bellek_kib / 1024,
        kdf.tekrar
    );
    if let Some(ka) = ka {
        kurtarma_goster(&ka);
    }
    Ok(())
}

/// `--kdf-bellek` / `--kdf-tekrar` verilmişse parametreleri döndürür (verilmeyen alt sınırdan).
fn kdf_secenekleri(a: &mut Argumanlar) -> Result<Option<KdfParametreleri>, Hata> {
    let bellek = a.secenek("--kdf-bellek");
    let tekrar = a.secenek("--kdf-tekrar");
    if bellek.is_none() && tekrar.is_none() {
        return Ok(None);
    }
    let bellek_kib = match bellek {
        None => KdfParametreleri::EN_AZ.bellek_kib,
        Some(m) => m
            .parse::<u32>()
            .ok()
            .and_then(|m| m.checked_mul(1024))
            .ok_or_else(|| Hata::Kullanim("--kdf-bellek MiB cinsinden sayı olmalı".into()))?,
    };
    let tekrar = match tekrar {
        None => KdfParametreleri::EN_AZ.tekrar,
        Some(t) => t
            .parse::<u32>()
            .map_err(|_| Hata::Kullanim("--kdf-tekrar sayı olmalı".into()))?,
    };
    Ok(Some(KdfParametreleri {
        bellek_kib,
        tekrar,
        paralellik: 1,
    }))
}

fn ekle(b: &mut Baglam, a: &mut Argumanlar) -> Result<(), Hata> {
    let hedef = a.secenek("--hedef").unwrap_or_else(|| "/".into());
    let ozyineli = a.bayrak("--ozyineli");
    let ustune_yaz = a.bayrak("--ustune-yaz");
    a.bitir().map_err(Hata::Kullanim)?;
    if a.konumsal.is_empty() {
        return Err(Hata::Kullanim(
            "kullanım: emanet ekle KAYNAK... [--hedef KLASÖR]".into(),
        ));
    }
    let mut k = b.ac()?;
    let mut sayi = 0usize;
    for kaynak in &a.konumsal {
        sayi += ekle_bir(&mut k, Path::new(kaynak), &hedef, ozyineli, ustune_yaz)?;
    }
    eprintln!("{sayi} dosya eklendi.");
    Ok(())
}

fn ekle_bir(
    k: &mut Kasa,
    kaynak: &Path,
    hedef: &str,
    ozyineli: bool,
    ustune_yaz: bool,
) -> Result<usize, Hata> {
    let md = fs::symlink_metadata(kaynak)?;
    if md.is_dir() {
        if !ozyineli {
            return Err(Hata::Kullanim(format!(
                "{} bir klasör; -r gerekli",
                kaynak.display()
            )));
        }
        let ad = kaynak
            .file_name()
            .and_then(|a| a.to_str())
            .ok_or_else(|| Hata::Kullanim(format!("{}: ad okunamıyor", kaynak.display())))?;
        let alt = format!("{}/{}", hedef.trim_end_matches('/'), ad);
        match k.klasor_olustur(&alt) {
            Ok(()) | Err(KasaHatasi::ZatenVar(_)) => {}
            Err(e) => return Err(e.into()),
        }
        let mut girdiler: Vec<_> = fs::read_dir(kaynak)?.collect::<Result<_, _>>()?;
        girdiler.sort_by_key(|g| g.file_name());
        let mut n = 0;
        for g in girdiler {
            n += ekle_bir(k, &g.path(), &alt, true, ustune_yaz)?;
        }
        Ok(n)
    } else if md.is_file() {
        let yol = k.dosya_ekle(hedef, kaynak, ustune_yaz)?;
        eprintln!("Eklendi: {yol}");
        Ok(1)
    } else {
        eprintln!("Atlandı (sıradan dosya değil): {}", kaynak.display());
        Ok(0)
    }
}

fn disa_aktar(b: &mut Baglam, a: &mut Argumanlar) -> Result<(), Hata> {
    let ozyineli = a.bayrak("--ozyineli");
    let ustune_yaz = a.bayrak("--ustune-yaz");
    a.bitir().map_err(Hata::Kullanim)?;
    let [yol, hedef] = konumsal::<2>(a, "disa-aktar YOL HEDEF")?;
    let k = b.ac()?;
    let mut hedef = PathBuf::from(hedef);
    let g = k.bilgi(&yol)?;
    if hedef.is_dir() {
        hedef = hedef.join(&g.ad);
    }
    let n = disa_aktar_bir(&k, &yol, &hedef, g.tur, ozyineli, ustune_yaz)?;
    eprintln!("{n} dosya şifresiz olarak yazıldı: {}", hedef.display());
    eprintln!("Not: Emanet dışa aktarılan kopyayı izlemez ve silmez.");
    Ok(())
}

fn disa_aktar_bir(
    k: &Kasa,
    yol: &str,
    hedef: &Path,
    tur: KayitTuru,
    ozyineli: bool,
    ustune_yaz: bool,
) -> Result<usize, Hata> {
    match tur {
        KayitTuru::Dizin => {
            if !ozyineli {
                return Err(Hata::Kullanim(format!("{yol} bir klasör; -r gerekli")));
            }
            fs::create_dir_all(hedef)?;
            let mut n = 0;
            for g in k.listele(yol)? {
                let alt = format!("{}/{}", yol.trim_end_matches('/'), g.ad);
                n += disa_aktar_bir(k, &alt, &hedef.join(&g.ad), g.tur, true, ustune_yaz)?;
            }
            Ok(n)
        }
        KayitTuru::Dosya => {
            let mut secenek = fs::OpenOptions::new();
            secenek.write(true);
            if ustune_yaz {
                secenek.create(true).truncate(true);
            } else {
                secenek.create_new(true);
            }
            let mut f = secenek.open(hedef).map_err(|e| {
                if e.kind() == io::ErrorKind::AlreadyExists {
                    Hata::Gc(io::Error::new(
                        io::ErrorKind::AlreadyExists,
                        format!(
                            "{} zaten var (--ustune-yaz ile üstüne yazılır)",
                            hedef.display()
                        ),
                    ))
                } else {
                    e.into()
                }
            })?;
            let sonuc = (|| -> Result<(), Hata> {
                let mut w = io::BufWriter::new(&mut f);
                k.disa_aktar(yol, &mut w)?;
                w.flush()?;
                drop(w);
                f.sync_all()?;
                Ok(())
            })();
            if let Err(e) = sonuc {
                // Doğrulanamayan ya da yarım kalan şifresiz veriyi bırakma.
                drop(f);
                let _ = fs::remove_file(hedef);
                return Err(e);
            }
            Ok(1)
        }
    }
}

fn boyut(b: u64) -> String {
    const BIRIMLER: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut x = b as f64;
    let mut i = 0;
    while x >= 1024.0 && i < BIRIMLER.len() - 1 {
        x /= 1024.0;
        i += 1;
    }
    if i == 0 {
        format!("{b} B")
    } else {
        format!("{x:.1} {}", BIRIMLER[i])
    }
}

/// Unix saniyesini UTC `YYYY-AA-GG SS:DD` biçimine çevirir (Howard Hinnant'ın algoritması).
fn tarih(t: i64) -> String {
    let gun = t.div_euclid(86_400);
    let sn = t.rem_euclid(86_400);
    let z = gun + 719_468;
    let cag = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let g = doy - (153 * mp + 2) / 5 + 1;
    let ay = if mp < 10 { mp + 3 } else { mp - 9 };
    let yil = yoe + cag * 400 + i64::from(ay <= 2);
    format!(
        "{yil:04}-{ay:02}-{g:02} {:02}:{:02}",
        sn / 3600,
        sn % 3600 / 60
    )
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn tarih_ve_boyut() {
        assert_eq!(tarih(0), "1970-01-01 00:00");
        assert_eq!(tarih(1_700_000_000), "2023-11-14 22:13");
        assert_eq!(tarih(951_782_400), "2000-02-29 00:00");
        assert_eq!(boyut(512), "512 B");
        assert_eq!(boyut(1536), "1.5 KB");
        assert_eq!(boyut(3 * 1024 * 1024 * 1024), "3.0 GB");
    }
}

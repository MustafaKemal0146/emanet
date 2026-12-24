// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only

//! Dosya ve dizin nesneleri: `<kimlik>.mkc` (TASARIM.md §5.3–5.4).
//!
//! **Başlık (107 bayt):**
//!
//! | Ofset | Boyut | Alan |
//! |---|---|---|
//! | 0 | 8 | Ortak başlık (tür 02 dosya, 03 dizin) |
//! | 8 | 16 | Nesne kimliği (dosya adıyla aynı) |
//! | 24 | 32 | Nesne tuzu (her yazımda yenilenir) |
//! | 56 | 19 | STREAM nonce öneki |
//! | 75 | 32 | Anahtar bağlılık değeri |
//!
//! **Gövde:** düz metin 64 KiB'lık parçalar hâlinde XChaCha20-Poly1305 ile şifrelenir.
//! Parça nonce'u `önek (19) ‖ sayaç (4, büyük endian) ‖ son parça bayrağı (1)`; her parçanın
//! AAD'si başlığın tamamıdır (STREAM, Hoang–Reyhanitabar–Rogaway–Vizár). Okuyucu bir parçanın
//! düz metnini ancak etiketi doğrulandıktan sonra verir.

use std::io::{self, Read, Write};

use chacha20poly1305::aead::{AeadInPlace, KeyInit};
use chacha20poly1305::{Key, XChaCha20Poly1305, XNonce};
use sha2::{Digest, Sha256};
use subtle::ConstantTimeEq;
use zeroize::Zeroizing;

use crate::anahtar::{hkdf, AltAnahtarlar};
use crate::base32;
use crate::dolgu;
use crate::hata::{Hata, Sonuc};
use crate::ortak::{OrtakBaslik, TUR_DIZIN, TUR_DOSYA};
use crate::rastgele;
use crate::ustveri::{UstVeri, EN_BUYUK_USTVERI};

/// Düz metin parça boyutu.
pub const PARCA: usize = 64 * 1024;
/// Poly1305 etiketi.
pub const ETIKET: usize = 16;
/// Nesne başlığı uzunluğu.
pub const BASLIK_UZUNLUK: usize = 107;
/// Nesne dosyası uzantısı.
pub const UZANTI: &str = "mkc";

/// 16 baytlık nesne kimliği. Dosya adında RFC 4648 base32 (küçük harf, dolgusuz, 26
/// karakter) olarak yazılır.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct NesneKimligi(pub [u8; 16]);

impl NesneKimligi {
    /// Rastgele kimlik.
    pub fn rastgele() -> Sonuc<Self> {
        Ok(Self(rastgele::dizi()?))
    }
    /// 26 karakterlik ad (uzantısız).
    pub fn ad(&self) -> String {
        base32::rfc4648_kodla(&self.0)
    }
    /// Addan kimlik. Yalnızca tam 26 karakterlik geçerli adlar kabul edilir.
    pub fn addan(ad: &str) -> Option<Self> {
        if ad.len() != 26 {
            return None;
        }
        let b = base32::rfc4648_coz(ad)?;
        Some(Self(b.try_into().ok()?))
    }
    /// Sıfır kimlik mi (kök dizinin üst dizini)?
    pub fn sifir_mi(&self) -> bool {
        self.0 == [0; 16]
    }
}

impl std::fmt::Debug for NesneKimligi {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "NesneKimligi({})", self.ad())
    }
}

impl std::fmt::Display for NesneKimligi {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.ad())
    }
}

/// Nesne türü.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NesneTuru {
    /// Dosya nesnesi (anahtarı K_dosya'dan türer).
    Dosya,
    /// Dizin nesnesi (anahtarı K_dizin'den türer).
    Dizin,
}

impl NesneTuru {
    fn bayt(self) -> u8 {
        match self {
            Self::Dosya => TUR_DOSYA,
            Self::Dizin => TUR_DIZIN,
        }
    }
    /// Ortak başlıktaki tür baytından.
    pub fn bayttan(b: u8) -> Option<Self> {
        match b {
            TUR_DOSYA => Some(Self::Dosya),
            TUR_DIZIN => Some(Self::Dizin),
            _ => None,
        }
    }
}

/// 107 baytlık nesne başlığı.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NesneBasligi {
    /// Tür.
    pub tur: NesneTuru,
    /// Kimlik.
    pub kimlik: NesneKimligi,
    /// Nesne tuzu.
    pub tuz: [u8; 32],
    /// STREAM nonce öneki.
    pub onek: [u8; 19],
    /// Anahtar bağlılık değeri.
    pub baglilik: [u8; 32],
}

impl NesneBasligi {
    /// Diskteki gösterim.
    pub fn baytlar(&self) -> [u8; BASLIK_UZUNLUK] {
        let mut b = [0u8; BASLIK_UZUNLUK];
        b[..8].copy_from_slice(
            &OrtakBaslik {
                tur: self.tur.bayt(),
                bayraklar: 0,
            }
            .baytlar(),
        );
        b[8..24].copy_from_slice(&self.kimlik.0);
        b[24..56].copy_from_slice(&self.tuz);
        b[56..75].copy_from_slice(&self.onek);
        b[75..].copy_from_slice(&self.baglilik);
        b
    }

    /// Ayrıştırır; tür beklenenle aynı olmalı.
    pub fn ayristir(veri: &[u8], beklenen: NesneTuru) -> Sonuc<Self> {
        OrtakBaslik::ayristir(veri, beklenen.bayt(), 0)?;
        if veri.len() < BASLIK_UZUNLUK {
            return Err(Hata::Kesik);
        }
        let mut kimlik = [0u8; 16];
        kimlik.copy_from_slice(&veri[8..24]);
        let mut tuz = [0u8; 32];
        tuz.copy_from_slice(&veri[24..56]);
        let mut onek = [0u8; 19];
        onek.copy_from_slice(&veri[56..75]);
        let mut baglilik = [0u8; 32];
        baglilik.copy_from_slice(&veri[75..BASLIK_UZUNLUK]);
        Ok(Self {
            tur: beklenen,
            kimlik: NesneKimligi(kimlik),
            tuz,
            onek,
            baglilik,
        })
    }

    /// Başlığın SHA-256 özeti (dizin kayıtlarında saklanır).
    pub fn ozet(&self) -> [u8; 32] {
        Sha256::digest(self.baytlar()).into()
    }
}

/// Nesne anahtarı: `HKDF(K_tür, tuz = nesne tuzu, info = "emanet/v1/nesne" ‖ kasa kimliği ‖
/// nesne kimliği)` → 64 bayt: ilk 32 şifreleme anahtarı, son 32 bağlılık değeri.
fn nesne_anahtari(
    alt: &AltAnahtarlar,
    tur: NesneTuru,
    kimlik: &NesneKimligi,
    tuz: &[u8; 32],
) -> (XChaCha20Poly1305, [u8; 32]) {
    let kok = match tur {
        NesneTuru::Dosya => &alt.k_dosya,
        NesneTuru::Dizin => &alt.k_dizin,
    };
    let mut okm = Zeroizing::new([0u8; 64]);
    hkdf(
        kok.baytlar(),
        Some(tuz),
        &[b"emanet/v1/nesne", &alt.kasa_kimligi, &kimlik.0],
        &mut okm[..],
    );
    let sifreleyici = XChaCha20Poly1305::new(Key::from_slice(&okm[..32]));
    let mut baglilik = [0u8; 32];
    baglilik.copy_from_slice(&okm[32..]);
    (sifreleyici, baglilik)
}

fn parca_nonce(onek: &[u8; 19], sayac: u32, son: bool) -> [u8; 24] {
    let mut n = [0u8; 24];
    n[..19].copy_from_slice(onek);
    n[19..23].copy_from_slice(&sayac.to_be_bytes());
    n[23] = u8::from(son);
    n
}

/// `şifreli metin ‖ etiket` tutan tamponu yerinde çözer; tamponda yalnızca düz metin kalır.
/// Doğrulanamazsa tampon boşaltılır. Tampon en az etiket kadar uzun olmalıdır.
fn parca_coz(
    sifreleyici: &XChaCha20Poly1305,
    onek: &[u8; 19],
    sayac: u32,
    son: bool,
    aad: &[u8; BASLIK_UZUNLUK],
    tampon: &mut Vec<u8>,
) -> Sonuc<()> {
    let etiket_baslangic = tampon
        .len()
        .checked_sub(ETIKET)
        .ok_or(Hata::Dogrulanamadi)?;
    let mut etiket = [0u8; ETIKET];
    etiket.copy_from_slice(&tampon[etiket_baslangic..]);
    tampon.truncate(etiket_baslangic);
    let nonce = parca_nonce(onek, sayac, son);
    if sifreleyici
        .decrypt_in_place_detached(
            XNonce::from_slice(&nonce),
            aad,
            &mut tampon[..],
            (&etiket).into(),
        )
        .is_err()
    {
        tampon.clear();
        return Err(Hata::Dogrulanamadi);
    }
    Ok(())
}

/// Nesne başlığını okur; kimliği ve anahtar bağlılığını denetler. Ham başlık (AAD), ayrıştırılmış
/// hâli ve nesnenin şifreleyicisi döner.
fn baslik_coz<R: Read>(
    kaynak: &mut R,
    alt: &AltAnahtarlar,
    tur: NesneTuru,
    beklenen_kimlik: Option<&NesneKimligi>,
) -> Sonuc<([u8; BASLIK_UZUNLUK], NesneBasligi, XChaCha20Poly1305)> {
    let mut bas = [0u8; BASLIK_UZUNLUK];
    let n = tam_oku(kaynak, &mut bas)?;
    let baslik = NesneBasligi::ayristir(&bas[..n], tur)?;
    if beklenen_kimlik.is_some_and(|k| *k != baslik.kimlik) {
        return Err(Hata::KimlikTutmuyor);
    }
    let (sifreleyici, baglilik) = nesne_anahtari(alt, tur, &baslik.kimlik, &baslik.tuz);
    if !bool::from(baglilik.ct_eq(&baslik.baglilik)) {
        return Err(Hata::Dogrulanamadi);
    }
    Ok((bas, baslik, sifreleyici))
}

/// Düz metni STREAM yapısıyla şifreleyip alttaki yazıcıya yazan nesne yazıcısı.
///
/// [`NesneYazici::bitir`] çağrılmadan bırakılırsa son parça yazılmaz ve nesne okunamaz;
/// bu bilinçlidir (yarım nesne asla geçerli sayılmaz).
pub struct NesneYazici<W: Write> {
    hedef: W,
    baslik: NesneBasligi,
    aad: [u8; BASLIK_UZUNLUK],
    sifreleyici: XChaCha20Poly1305,
    tampon: Zeroizing<Vec<u8>>,
    sayac: u32,
    yazilan: u64,
}

impl<W: Write> NesneYazici<W> {
    /// Yeni nesne başlatır: rastgele tuz ve önek üretir, başlığı yazar.
    pub fn yeni(
        mut hedef: W,
        alt: &AltAnahtarlar,
        tur: NesneTuru,
        kimlik: NesneKimligi,
    ) -> Sonuc<Self> {
        let tuz: [u8; 32] = rastgele::dizi()?;
        let onek: [u8; 19] = rastgele::dizi()?;
        let (sifreleyici, baglilik) = nesne_anahtari(alt, tur, &kimlik, &tuz);
        let baslik = NesneBasligi {
            tur,
            kimlik,
            tuz,
            onek,
            baglilik,
        };
        let aad = baslik.baytlar();
        hedef.write_all(&aad)?;
        Ok(Self {
            hedef,
            baslik,
            aad,
            sifreleyici,
            tampon: Zeroizing::new(Vec::with_capacity(PARCA + ETIKET)),
            sayac: 0,
            yazilan: 0,
        })
    }

    /// Nesnenin başlığı.
    pub fn baslik(&self) -> &NesneBasligi {
        &self.baslik
    }

    /// Şimdiye kadar yazılan düz metin baytı.
    pub fn yazilan(&self) -> u64 {
        self.yazilan
    }

    fn parca_yaz(&mut self, son: bool) -> Sonuc<()> {
        let nonce = parca_nonce(&self.baslik.onek, self.sayac, son);
        let etiket = self
            .sifreleyici
            .encrypt_in_place_detached(XNonce::from_slice(&nonce), &self.aad, &mut self.tampon[..])
            .map_err(|_| Hata::CokBuyuk)?;
        self.hedef.write_all(&self.tampon)?;
        self.hedef.write_all(&etiket)?;
        // Düz metin şifreli metinle yer değiştirdi; yine de tamponu sıfırlayarak boşalt.
        zeroize::Zeroize::zeroize(&mut *self.tampon);
        self.tampon.clear();
        if !son {
            self.sayac = self.sayac.checked_add(1).ok_or(Hata::CokBuyuk)?;
        }
        Ok(())
    }

    /// Düz metin ekler.
    pub fn ekle(&mut self, mut veri: &[u8]) -> Sonuc<()> {
        while !veri.is_empty() {
            // Dolu tampon yalnızca arkasından veri geldiğinde "son değil" diye yazılır;
            // böylece tam 64 KiB'lık bir dosyanın son parçası boş bir parça olmaz.
            if self.tampon.len() == PARCA {
                self.parca_yaz(false)?;
            }
            let n = (PARCA - self.tampon.len()).min(veri.len());
            self.tampon.extend_from_slice(&veri[..n]);
            veri = &veri[n..];
            self.yazilan += n as u64;
        }
        Ok(())
    }

    /// Son parçayı yazar, yazıcıyı boşaltır ve alttaki yazıcıyla başlığı döndürür.
    pub fn bitir(mut self) -> Sonuc<(W, NesneBasligi)> {
        self.parca_yaz(true)?;
        self.hedef.flush()?;
        Ok((self.hedef, self.baslik))
    }
}

impl<W: Write> Write for NesneYazici<W> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.ekle(buf)?;
        Ok(buf.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// Bir nesnenin düz metin akışını parça parça doğrulayarak veren iç okuyucu.
struct DuzAkis<R: Read> {
    kaynak: R,
    aad: [u8; BASLIK_UZUNLUK],
    onek: [u8; 19],
    sifreleyici: XChaCha20Poly1305,
    sayac: u32,
    tampon: Zeroizing<Vec<u8>>,
    konum: usize,
    bekleyen: Option<u8>,
    son_okundu: bool,
}

fn tam_oku<R: Read + ?Sized>(r: &mut R, tampon: &mut [u8]) -> io::Result<usize> {
    let mut n = 0;
    while n < tampon.len() {
        match r.read(&mut tampon[n..]) {
            Ok(0) => break,
            Ok(k) => n += k,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
            Err(e) => return Err(e),
        }
    }
    Ok(n)
}

impl<R: Read> DuzAkis<R> {
    fn sonraki_parca(&mut self) -> Sonuc<()> {
        self.tampon.clear();
        self.tampon.resize(PARCA + ETIKET, 0);
        let mut n = 0;
        if let Some(b) = self.bekleyen.take() {
            self.tampon[0] = b;
            n = 1;
        }
        n += tam_oku(&mut self.kaynak, &mut self.tampon[n..])?;
        if n < ETIKET {
            // Hiç parça yoksa ya da parça etiketten kısaysa dosya kesilmiştir.
            return Err(if n == 0 && self.sayac == 0 {
                Hata::Kesik
            } else {
                Hata::Dogrulanamadi
            });
        }
        let son = if n == PARCA + ETIKET {
            let mut bir = [0u8; 1];
            if tam_oku(&mut self.kaynak, &mut bir)? == 1 {
                self.bekleyen = Some(bir[0]);
                false
            } else {
                true
            }
        } else {
            true
        };
        self.tampon.truncate(n);
        parca_coz(
            &self.sifreleyici,
            &self.onek,
            self.sayac,
            son,
            &self.aad,
            &mut self.tampon,
        )?;
        self.konum = 0;
        if son {
            self.son_okundu = true;
        } else {
            self.sayac = self.sayac.checked_add(1).ok_or(Hata::CokBuyuk)?;
        }
        Ok(())
    }

    /// Doğrulanmış düz metin okur; akış sonunda 0 döner.
    fn oku(&mut self, cikti: &mut [u8]) -> Sonuc<usize> {
        while self.konum == self.tampon.len() {
            if self.son_okundu {
                return Ok(0);
            }
            self.sonraki_parca()?;
        }
        let n = (self.tampon.len() - self.konum).min(cikti.len());
        cikti[..n].copy_from_slice(&self.tampon[self.konum..self.konum + n]);
        self.konum += n;
        Ok(n)
    }

    fn tam(&mut self, cikti: &mut [u8]) -> Sonuc<()> {
        let mut n = 0;
        while n < cikti.len() {
            let k = self.oku(&mut cikti[n..])?;
            if k == 0 {
                return Err(Hata::BozukBicim("gövde beklenenden kısa"));
            }
            n += k;
        }
        Ok(())
    }

    /// Kalan parçaları sonuna kadar doğrular (sondan kesilmeyi yakalamak için).
    fn sonuna_kadar(&mut self) -> Sonuc<()> {
        let mut cop = Zeroizing::new(vec![0u8; 8192]);
        while self.oku(&mut cop)? != 0 {}
        Ok(())
    }
}

/// Bir nesneyi açıp üst verisini ve içeriğini doğrulayarak veren okuyucu.
///
/// İçerik `Read` ile okunur. Akış sonunda (okuma 0 döndüğünde) dolgu ve kalan parçalar da
/// doğrulanır; sondan kesilmiş bir dosya o noktada hata verir.
pub struct NesneOkuyucu<R: Read> {
    akis: DuzAkis<R>,
    baslik: NesneBasligi,
    ustveri: UstVeri,
    kalan: u64,
    dogrulandi: bool,
}

impl<R: Read> NesneOkuyucu<R> {
    /// Nesneyi açar: başlığı ayrıştırır, kimliği ve anahtar bağlılığını denetler,
    /// ilk parçayı çözüp üst veriyi okur.
    pub fn ac(
        mut kaynak: R,
        alt: &AltAnahtarlar,
        tur: NesneTuru,
        beklenen_kimlik: Option<&NesneKimligi>,
    ) -> Sonuc<Self> {
        let (bas, baslik, sifreleyici) = baslik_coz(&mut kaynak, alt, tur, beklenen_kimlik)?;
        let mut akis = DuzAkis {
            kaynak,
            aad: bas,
            onek: baslik.onek,
            sifreleyici,
            sayac: 0,
            tampon: Zeroizing::new(Vec::new()),
            konum: 0,
            bekleyen: None,
            son_okundu: false,
        };
        let mut uz = [0u8; 4];
        akis.tam(&mut uz)?;
        let uz = u32::from_le_bytes(uz);
        if uz > EN_BUYUK_USTVERI {
            return Err(Hata::BozukBicim("üst veri çok büyük"));
        }
        let mut uv = Zeroizing::new(vec![0u8; uz as usize]);
        akis.tam(&mut uv)?;
        let ustveri = UstVeri::coz(&uv)?;
        Ok(Self {
            akis,
            baslik,
            kalan: ustveri.boyut,
            ustveri,
            dogrulandi: false,
        })
    }

    /// Nesne başlığı.
    pub fn baslik(&self) -> &NesneBasligi {
        &self.baslik
    }

    /// Üst veri.
    pub fn ustveri(&self) -> &UstVeri {
        &self.ustveri
    }

    /// İçeriğin tamamını belleğe okur (sonuna kadar doğrulayarak).
    ///
    /// Üst verideki boyut kimliği doğrulanmış olsa da bellek ayırmak için güvenilmez (hatalı
    /// bir sürüm yazmış olabilir): tampon baştan o boyutta ayrılmaz, içerik geldikçe büyür.
    /// Büyürken eski tampon sıfırlanarak bırakılır, düz metnin kopyası bellekte kalmaz.
    pub fn hepsini_oku(mut self) -> Sonuc<Zeroizing<Vec<u8>>> {
        let boyut = usize::try_from(self.ustveri.boyut).map_err(|_| Hata::CokBuyuk)?;
        let mut v = Zeroizing::new(Vec::with_capacity(boyut.min(PARCA)));
        let mut tampon = Zeroizing::new(vec![0u8; PARCA]);
        loop {
            let n = self.icerik_oku(&mut tampon)?;
            if n == 0 {
                break;
            }
            if v.capacity() - v.len() < n {
                let yeni_kapasite = v.capacity().saturating_mul(2).min(boyut).max(v.len() + n);
                let mut yeni = Zeroizing::new(Vec::with_capacity(yeni_kapasite));
                yeni.extend_from_slice(&v);
                v = yeni;
            }
            v.extend_from_slice(&tampon[..n]);
        }
        Ok(v)
    }

    /// İçeriği okumadan geri kalanı sonuna kadar doğrular.
    pub fn dogrula(mut self) -> Sonuc<UstVeri> {
        self.akis.sonuna_kadar()?;
        Ok(self.ustveri)
    }

    /// İçeriği bir yazıcıya aktarır; dönüşten önce bütün akış doğrulanmış olur.
    pub fn aktar<W: Write + ?Sized>(mut self, hedef: &mut W) -> Sonuc<u64> {
        let mut tampon = Zeroizing::new(vec![0u8; PARCA]);
        let mut toplam = 0u64;
        loop {
            let n = self.icerik_oku(&mut tampon)?;
            if n == 0 {
                break;
            }
            hedef.write_all(&tampon[..n])?;
            toplam += n as u64;
        }
        Ok(toplam)
    }

    fn icerik_oku(&mut self, cikti: &mut [u8]) -> Sonuc<usize> {
        if self.kalan == 0 {
            if !self.dogrulandi {
                self.akis.sonuna_kadar()?;
                self.dogrulandi = true;
            }
            return Ok(0);
        }
        let istenen = (cikti.len() as u64).min(self.kalan) as usize;
        let n = self.akis.oku(&mut cikti[..istenen])?;
        if n == 0 {
            return Err(Hata::BozukBicim("içerik üst verideki boyuttan kısa"));
        }
        self.kalan -= n as u64;
        Ok(n)
    }
}

impl<R: Read> Read for NesneOkuyucu<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        Ok(self.icerik_oku(buf)?)
    }
}

/// Bir nesneyi tek seferde yazar: `[u32 üst veri uzunluğu][üst veri][içerik][dolgu]`.
/// İçerikten tam olarak `ustveri.boyut` bayt okunmalıdır; az ya da fazlaysa hata verir
/// (dosya okunurken değişmiş demektir).
pub fn nesne_yaz<W: Write, R: Read + ?Sized>(
    hedef: W,
    alt: &AltAnahtarlar,
    tur: NesneTuru,
    kimlik: NesneKimligi,
    ustveri: &UstVeri,
    icerik: &mut R,
    dolgulu: bool,
) -> Sonuc<(W, NesneBasligi)> {
    let uv = Zeroizing::new(ustveri.kodla()?);
    let mut y = NesneYazici::yeni(hedef, alt, tur, kimlik)?;
    y.ekle(&(uv.len() as u32).to_le_bytes())?;
    y.ekle(&uv)?;
    let mut tampon = Zeroizing::new(vec![0u8; PARCA]);
    let mut kalan = ustveri.boyut;
    while kalan > 0 {
        let istenen = (tampon.len() as u64).min(kalan) as usize;
        let n = tam_oku(icerik, &mut tampon[..istenen])?;
        if n == 0 {
            return Err(Hata::BozukBicim("kaynak beklenenden kısa"));
        }
        y.ekle(&tampon[..n])?;
        kalan -= n as u64;
    }
    let mut bir = [0u8; 1];
    if tam_oku(icerik, &mut bir)? != 0 {
        return Err(Hata::BozukBicim("kaynak beklenenden uzun"));
    }
    if dolgulu {
        let duz = y.yazilan();
        let mut kalan = dolgu::dolgulu_boyut(duz) - duz;
        tampon.fill(0);
        while kalan > 0 {
            let n = (tampon.len() as u64).min(kalan) as usize;
            y.ekle(&tampon[..n])?;
            kalan -= n as u64;
        }
    }
    y.bitir()
}

/// Bellekteki içerikten nesne yazar.
pub fn nesne_yaz_bellekten<W: Write>(
    hedef: W,
    alt: &AltAnahtarlar,
    tur: NesneTuru,
    kimlik: NesneKimligi,
    ustveri: &UstVeri,
    icerik: &[u8],
    dolgulu: bool,
) -> Sonuc<(W, NesneBasligi)> {
    let mut u = ustveri.clone();
    u.boyut = icerik.len() as u64;
    let mut r = icerik;
    nesne_yaz(hedef, alt, tur, kimlik, &u, &mut r, dolgulu)
}

mod erisim;
pub use erisim::NesneErisim;

#[cfg(test)]
mod testler;

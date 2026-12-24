// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only

//! Rastgele erişimli nesne okuyucusu: büyük bir dosyanın ortasından, baştan çözmeden okumak
//! için (video ileri sarma, resim küçültme).
//!
//! STREAM yapısında her parça kendi nonce'u ve etiketiyle ayrı doğrulanır; bu yüzden herhangi
//! bir parça tek başına çözülebilir ve sırası değişmiş, bozulmuş ya da başka bir nesneden
//! alınmış parça yine fark edilir. Ardışık okuyucudan farkı, sondan kesilmenin akış sonunda
//! değil **açılışta** yakalanmasıdır: parça sayısı dosya uzunluğundan hesaplanır, son parça
//! "son" bayrağıyla açılışta doğrulanır ve düz metin uzunluğu üst verideki boyutla
//! karşılaştırılır. Ortadaki bir parçanın bozukluğu ise ancak o parça okunurken görülür.

use std::io::{self, Read, Seek, SeekFrom};

use chacha20poly1305::XChaCha20Poly1305;
use zeroize::Zeroizing;

use super::{baslik_coz, parca_coz, tam_oku, NesneBasligi, NesneKimligi, NesneTuru};
use super::{BASLIK_UZUNLUK, ETIKET, PARCA};
use crate::anahtar::AltAnahtarlar;
use crate::dolgu;
use crate::hata::{Hata, Sonuc};
use crate::ustveri::{UstVeri, EN_BUYUK_USTVERI};

/// İçeriğin herhangi bir yerinden doğrulanmış düz metin veren okuyucu (`Read + Seek`).
///
/// Konumlar içeriğe göredir (üst veri ve dolgu görünmez). Bellekte en çok bir çözülmüş parça
/// tutulur ve bırakılırken sıfırlanır.
pub struct NesneErisim<R: Read + Seek> {
    kaynak: R,
    aad: [u8; BASLIK_UZUNLUK],
    baslik: NesneBasligi,
    sifreleyici: XChaCha20Poly1305,
    ustveri: UstVeri,
    /// Parça sayısı (en az 1).
    parca_sayisi: u64,
    /// Son parçanın düz metin uzunluğu.
    son_parca: usize,
    /// İçeriğin düz metin akışındaki başlangıcı (`4 + üst veri`).
    icerik_basi: u64,
    /// Çözülmüş parça ve sırası.
    tampon: Zeroizing<Vec<u8>>,
    tampondaki: Option<u64>,
    /// İçerik içindeki okuma konumu.
    konum: u64,
}

impl<R: Read + Seek> NesneErisim<R> {
    /// Nesneyi açar. Başlık, kimlik ve anahtar bağlılığı ardışık okuyucudaki gibi denetlenir;
    /// ayrıca son parça ve dosya uzunluğu doğrulanır, kesik dosya burada reddedilir.
    pub fn ac(
        mut kaynak: R,
        alt: &AltAnahtarlar,
        tur: NesneTuru,
        beklenen_kimlik: Option<&NesneKimligi>,
    ) -> Sonuc<Self> {
        kaynak.seek(SeekFrom::Start(0))?;
        let (aad, baslik, sifreleyici) = baslik_coz(&mut kaynak, alt, tur, beklenen_kimlik)?;
        let uzunluk = kaynak.seek(SeekFrom::End(0))?;
        let govde = uzunluk
            .checked_sub(BASLIK_UZUNLUK as u64)
            .filter(|g| *g > 0)
            .ok_or(Hata::Kesik)?;
        let tam = (PARCA + ETIKET) as u64;
        let parca_sayisi = govde.div_ceil(tam);
        let son_sifreli = (govde - (parca_sayisi - 1) * tam) as usize;
        let son_parca = son_sifreli.checked_sub(ETIKET).ok_or(Hata::Dogrulanamadi)?;
        // Sayaç 32 bittir; daha uzun bir dosya bu biçimde yazılmış olamaz.
        if parca_sayisi - 1 > u64::from(u32::MAX) {
            return Err(Hata::CokBuyuk);
        }
        let duz = govde - parca_sayisi * ETIKET as u64;
        let mut e = Self {
            kaynak,
            aad,
            baslik,
            sifreleyici,
            ustveri: UstVeri {
                ad: String::new(),
                ust_dizin: NesneKimligi::default(),
                boyut: 0,
                degistirilme: 0,
            },
            parca_sayisi,
            son_parca,
            icerik_basi: 0,
            tampon: Zeroizing::new(Vec::new()),
            tampondaki: None,
            konum: 0,
        };
        // Kesilmiş bir dosyanın son parçası "son" bayrağıyla şifrelenmemiştir.
        e.parca_yukle(parca_sayisi - 1)?;
        let mut uz = [0u8; 4];
        e.duz_tam(0, duz, &mut uz)?;
        let uz = u32::from_le_bytes(uz);
        if uz > EN_BUYUK_USTVERI {
            return Err(Hata::BozukBicim("üst veri çok büyük"));
        }
        if 4 + u64::from(uz) > duz {
            return Err(Hata::BozukBicim("gövde beklenenden kısa"));
        }
        let mut uv = Zeroizing::new(vec![0u8; uz as usize]);
        e.duz_tam(4, duz, &mut uv)?;
        e.ustveri = UstVeri::coz(&uv)?;
        e.icerik_basi = 4 + u64::from(uz);
        // Akış ya tam içerik kadardır ya da Padmé dolgusu kadar uzundur.
        let icerik_sonu = e
            .icerik_basi
            .checked_add(e.ustveri.boyut)
            .ok_or(Hata::BozukBicim("üst verideki boyut taşıyor"))?;
        if icerik_sonu > duz {
            return Err(Hata::BozukBicim("içerik üst verideki boyuttan kısa"));
        }
        if icerik_sonu != duz && dolgu::dolgulu_boyut(icerik_sonu) != duz {
            return Err(Hata::BozukBicim("dosya uzunluğu üst veriyle tutmuyor"));
        }
        Ok(e)
    }

    /// Nesne başlığı.
    pub fn baslik(&self) -> &NesneBasligi {
        &self.baslik
    }

    /// Üst veri.
    pub fn ustveri(&self) -> &UstVeri {
        &self.ustveri
    }

    /// İçeriğin boyutu (dolgu hariç).
    pub fn boyut(&self) -> u64 {
        self.ustveri.boyut
    }

    /// `konum`dan başlayarak okur; en çok bir parçanın kalanı kadar döner, sonda 0.
    /// `Read` konumunu değiştirmez.
    pub fn oku_konumdan(&mut self, konum: u64, cikti: &mut [u8]) -> Sonuc<usize> {
        let kalan = self.ustveri.boyut.saturating_sub(konum);
        let istenen = (cikti.len() as u64).min(kalan) as usize;
        if istenen == 0 {
            return Ok(0);
        }
        self.duz_oku(self.icerik_basi + konum, &mut cikti[..istenen])
    }

    /// Düz metin akışından (üst veri dahil) okur; `cikti` boş olmamalı, `ofset` akışın içinde
    /// olmalı.
    fn duz_oku(&mut self, ofset: u64, cikti: &mut [u8]) -> Sonuc<usize> {
        self.parca_yukle(ofset / PARCA as u64)?;
        let bas = (ofset % PARCA as u64) as usize;
        let var = self
            .tampon
            .get(bas..)
            .filter(|v| !v.is_empty())
            .ok_or(Hata::BozukBicim("gövde beklenenden kısa"))?;
        let n = var.len().min(cikti.len());
        cikti[..n].copy_from_slice(&var[..n]);
        Ok(n)
    }

    fn duz_tam(&mut self, mut ofset: u64, duz: u64, cikti: &mut [u8]) -> Sonuc<()> {
        let mut n = 0;
        while n < cikti.len() {
            if ofset >= duz {
                return Err(Hata::BozukBicim("gövde beklenenden kısa"));
            }
            let k = self.duz_oku(ofset, &mut cikti[n..])?;
            n += k;
            ofset += k as u64;
        }
        Ok(())
    }

    /// Parçayı okuyup doğrular ve tampona koyar. Doğrulanamazsa tampon boş kalır.
    fn parca_yukle(&mut self, sira: u64) -> Sonuc<()> {
        if self.tampondaki == Some(sira) {
            return Ok(());
        }
        if sira >= self.parca_sayisi {
            return Err(Hata::BozukBicim("gövde beklenenden kısa"));
        }
        self.tampondaki = None;
        let son = sira == self.parca_sayisi - 1;
        let uzunluk = if son { self.son_parca } else { PARCA } + ETIKET;
        self.tampon.clear();
        self.tampon.resize(uzunluk, 0);
        let yer = BASLIK_UZUNLUK as u64 + sira * (PARCA + ETIKET) as u64;
        self.kaynak.seek(SeekFrom::Start(yer))?;
        if tam_oku(&mut self.kaynak, &mut self.tampon)? != uzunluk {
            // Dosya açıldıktan sonra kısalmış.
            self.tampon.clear();
            return Err(Hata::Kesik);
        }
        let sayac = u32::try_from(sira).map_err(|_| Hata::CokBuyuk)?;
        parca_coz(
            &self.sifreleyici,
            &self.baslik.onek,
            sayac,
            son,
            &self.aad,
            &mut self.tampon,
        )?;
        self.tampondaki = Some(sira);
        Ok(())
    }
}

impl<R: Read + Seek> Read for NesneErisim<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let n = self.oku_konumdan(self.konum, buf)?;
        self.konum += n as u64;
        Ok(n)
    }
}

impl<R: Read + Seek> Seek for NesneErisim<R> {
    fn seek(&mut self, yer: SeekFrom) -> io::Result<u64> {
        let yeni = match yer {
            SeekFrom::Start(n) => Some(n),
            SeekFrom::End(n) => self.ustveri.boyut.checked_add_signed(n),
            SeekFrom::Current(n) => self.konum.checked_add_signed(n),
        };
        self.konum = yeni.ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidInput, "konum dosyanın başından önce")
        })?;
        Ok(self.konum)
    }
}

// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only

//! Açılış taraması ve onarım (TASARIM.md §9, "Açılışta onarım taraması").

use std::collections::{HashMap, HashSet};
use std::fs::{self, File};
use std::io::{BufReader, Read};

use emanet_core::ortak::{self, TUR_DIZIN, TUR_DOSYA};
use emanet_core::ustveri::kayitlari_coz;
use emanet_core::{DizinKaydi, KayitTuru, NesneKimligi, NesneOkuyucu, NesneTuru};

use crate::ad;
use crate::hata::{KasaHatasi, KasaSonuc};
use crate::kasa::{nesne_yolu, AcilisRaporu, Kasa, NESNELER, SILME_GUNLUGU};
use crate::yazim::{self, sonekli};
use crate::yenileme::YenilemeDurumu;

/// Ağaç taramasının sonucu.
#[derive(Default)]
pub(crate) struct Tarama {
    /// Kökten erişilen bütün nesneler.
    pub erisilen: HashSet<NesneKimligi>,
    /// Erişilen dizinlerin yolları (kök: boş liste).
    pub dizinler: HashMap<NesneKimligi, Vec<String>>,
    /// Erişilen dosyalar (görünen yol, kayıt).
    pub dosyalar: Vec<(String, DizinKaydi)>,
    /// Okunamayan dizinler (yol, neden).
    pub bozuk: Vec<(String, String)>,
    /// İki yerde kayıtlı nesneler (görünen yol).
    pub cift: Vec<String>,
    /// Yarım yazmadan dolayı sürümü seçilen dizin sayısı.
    pub duzeltilen: usize,
    /// Hiçbir yerden erişilmeyen `.mkc` nesneleri.
    pub sahipsiz: Vec<NesneKimligi>,
}

/// Onarımın sonucu.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OnarimRaporu {
    /// Geri eklenen sahipsiz kayıtların yeni yolları.
    pub geri_eklenen: Vec<String>,
    /// Bozuk bulunan nesneler (yol ya da kimlik, neden). Bozuk nesneler silinmez.
    pub bozuk: Vec<(String, String)>,
    /// İki yerde kayıtlı olan nesneler (yarım kalmış taşıma).
    pub cift: Vec<String>,
    /// Tam doğrulamada baştan sona çözülüp doğrulanan dosya sayısı.
    pub dogrulanan: usize,
}

impl Kasa {
    /// Bir dizin için üst dizinin beklediği sürümü seçer (`.mkc`, `.onceki`, `.gecici`) ve
    /// yerine oturtur. Kök için (beklenen yok) önce `.mkc`, sonra tam `.gecici`, sonra `.onceki`.
    fn dizin_sec(
        &self,
        kimlik: &NesneKimligi,
        beklenen: Option<&[u8; 32]>,
        duzeltilen: &mut usize,
    ) -> Option<Vec<DizinKaydi>> {
        let yol = nesne_yolu(&self.klasor, kimlik);
        let gecici = sonekli(&yol, yazim::GECICI);
        let onceki = sonekli(&yol, yazim::ONCEKI);
        let sira = if beklenen.is_none() {
            [&yol, &gecici, &onceki]
        } else {
            [&yol, &onceki, &gecici]
        };
        for aday in sira {
            if !aday.exists() {
                continue;
            }
            let Ok((kayitlar, ozet)) = self.dizin_dosyasi_oku(aday, kimlik) else {
                continue;
            };
            if beklenen.is_some_and(|b| *b != ozet) {
                continue;
            }
            if aday != &yol {
                if fs::rename(aday, &yol).is_err() {
                    return Some(kayitlar);
                }
                *duzeltilen += 1;
            }
            let _ = fs::remove_file(&gecici);
            let _ = fs::remove_file(&onceki);
            return Some(kayitlar);
        }
        None
    }

    /// Kökten bütün ağacı dolaşır, yarım kalmış dizin yazmalarını çözer, artık geçici
    /// dosyaları siler ve sahipsiz nesneleri listeler.
    pub(crate) fn tara(&self) -> KasaSonuc<Tarama> {
        let mut t = Tarama::default();
        let kok = self.alt.kok_kimlik;
        let mut yigin = Vec::new();
        match self.dizin_sec(&kok, None, &mut t.duzeltilen) {
            Some(k) => {
                t.erisilen.insert(kok);
                t.dizinler.insert(kok, Vec::new());
                yigin.push((Vec::<String>::new(), k));
            }
            None => t.bozuk.push(("/".into(), "kök klasör okunamıyor".into())),
        }
        while let Some((yol, kayitlar)) = yigin.pop() {
            for k in kayitlar {
                let mut alt_yol = yol.clone();
                alt_yol.push(k.ad.clone());
                let gorunen = ad::birlestir(&alt_yol);
                if !t.erisilen.insert(k.kimlik) {
                    t.cift.push(gorunen);
                    continue;
                }
                match k.tur {
                    KayitTuru::Dosya => t.dosyalar.push((gorunen, k)),
                    KayitTuru::Dizin => {
                        match self.dizin_sec(&k.kimlik, Some(&k.baslik_ozeti), &mut t.duzeltilen) {
                            Some(alt) => {
                                t.dizinler.insert(k.kimlik, alt_yol.clone());
                                yigin.push((alt_yol, alt));
                            }
                            None => t.bozuk.push((
                                gorunen,
                                "klasör nesnesi eksik, bozuk ya da kayıtla tutmuyor".into(),
                            )),
                        }
                    }
                }
            }
        }
        // Artık geçici dosyaları sil, sahipsizleri bul.
        let nesneler = self.klasor.join(NESNELER);
        if let Ok(alt_klasorler) = fs::read_dir(&nesneler) {
            for alt in alt_klasorler.flatten() {
                let Ok(dosyalar) = fs::read_dir(alt.path()) else {
                    continue;
                };
                for f in dosyalar.flatten() {
                    let ad = f.file_name();
                    let Some(ad) = ad.to_str() else { continue };
                    if ad.ends_with(&format!(".{}", yazim::GECICI))
                        || ad.ends_with(&format!(".{}", yazim::ONCEKI))
                    {
                        let _ = fs::remove_file(f.path());
                    } else if let Some(govde) = ad.strip_suffix(".mkc") {
                        if let Some(k) = NesneKimligi::addan(govde) {
                            if !t.erisilen.contains(&k) {
                                t.sahipsiz.push(k);
                            }
                        }
                    }
                }
            }
        }
        Ok(t)
    }

    /// Açılış taraması: ağacı tarar, onaylanmış bir anahtar yenilemenin temizliğini bitirir.
    pub(crate) fn acilis_taramasi(&self) -> KasaSonuc<AcilisRaporu> {
        let mut t = self.tara()?;
        // Onaylanmış silmelerin yarım kalan temizliği. Günlükte olup hâlâ erişilen bir nesne
        // (onaydan önce kesilmiş silme) silinmez.
        let gunluk = self.silme_gunlugu_oku();
        if !gunluk.is_empty() || self.klasor.join(SILME_GUNLUGU).exists() {
            for k in &gunluk {
                if !t.erisilen.contains(k) {
                    yazim::sil(&nesne_yolu(&self.klasor, k), &self.ayarlar.kesici)?;
                }
            }
            t.sahipsiz.retain(|k| !gunluk.contains(k));
            yazim::sil(&self.klasor.join(SILME_GUNLUGU), &self.ayarlar.kesici)?;
        }
        let mut yenileme_yarim = false;
        match self.yenileme_durumu()? {
            YenilemeDurumu::Yok => {}
            YenilemeDurumu::Onaylanmis => {
                self.yenileme_temizle(&t.sahipsiz)?;
                t.sahipsiz.clear();
            }
            YenilemeDurumu::Yarim(_) | YenilemeDurumu::Okunamiyor => yenileme_yarim = true,
        }
        Ok(AcilisRaporu {
            duzeltilen: t.duzeltilen,
            sahipsiz: t.sahipsiz.len(),
            cift: t.cift.len(),
            bozuk: t.bozuk,
            yenileme_yarim,
        })
    }

    /// Bir nesnenin türünü, üst verisini ve başlık özetini okur (tam doğrulayarak);
    /// dizinse alt kayıtlarını da döndürür.
    fn nesne_incele(
        &self,
        kimlik: &NesneKimligi,
    ) -> KasaSonuc<(NesneTuru, emanet_core::UstVeri, [u8; 32], Vec<DizinKaydi>)> {
        let yol = nesne_yolu(&self.klasor, kimlik);
        let mut bas = [0u8; ortak::ORTAK_UZUNLUK];
        File::open(&yol)?.read_exact(&mut bas)?;
        let tur = match ortak::tur_oku(&bas)? {
            TUR_DOSYA => NesneTuru::Dosya,
            TUR_DIZIN => NesneTuru::Dizin,
            t => return Err(emanet_core::Hata::BilinmeyenTur(t).into()),
        };
        let r = NesneOkuyucu::ac(
            BufReader::new(File::open(&yol)?),
            &self.alt,
            tur,
            Some(kimlik),
        )?;
        let ozet = r.baslik().ozet();
        let uv = r.ustveri().clone();
        let kayitlar = match tur {
            NesneTuru::Dizin => kayitlari_coz(&r.hepsini_oku()?)?,
            NesneTuru::Dosya => {
                r.dogrula()?;
                Vec::new()
            }
        };
        Ok((tur, uv, ozet, kayitlar))
    }

    /// Kasayı onarır.
    ///
    /// - `tam_dogrulama`: her dosya baştan sona çözülüp doğrulanır (yavaş; USB'deki bütün veriyi okur).
    /// - `sahipsizleri_ekle`: hiçbir klasörde kaydı olmayan nesneler (yarım kalmış eklemeler)
    ///   üst verilerindeki ad ve klasörle geri eklenir; klasör artık yoksa köke eklenir,
    ///   ad çakışırsa "ad (2)" biçiminde yeni ad alır.
    ///
    /// Bozuk nesneler hiçbir zaman silinmez, yalnızca raporlanır.
    pub fn onar(
        &mut self,
        tam_dogrulama: bool,
        sahipsizleri_ekle: bool,
    ) -> KasaSonuc<OnarimRaporu> {
        self.yazilabilir()?;
        let t = self.tara()?;
        let mut r = OnarimRaporu {
            bozuk: t.bozuk.clone(),
            cift: t.cift.clone(),
            ..Default::default()
        };
        if tam_dogrulama {
            for (yol, k) in &t.dosyalar {
                match self
                    .dosya_nesnesi_ac(k, yol)
                    .and_then(|o| o.dogrula().map_err(KasaHatasi::from))
                {
                    Ok(_) => r.dogrulanan += 1,
                    Err(e) => r.bozuk.push((yol.clone(), e.to_string())),
                }
            }
        }
        if sahipsizleri_ekle && !t.sahipsiz.is_empty() {
            self.sahipsizleri_ekle(&t, &mut r)?;
        }
        self.rapor = self.acilis_taramasi()?;
        Ok(r)
    }

    fn sahipsizleri_ekle(&mut self, t: &Tarama, r: &mut OnarimRaporu) -> KasaSonuc<()> {
        let mut incelenen = Vec::new();
        let mut alt_kimlikler = HashSet::new();
        for k in &t.sahipsiz {
            match self.nesne_incele(k) {
                Ok((tur, uv, ozet, kayitlar)) => {
                    alt_kimlikler.extend(kayitlar.iter().map(|x| x.kimlik));
                    incelenen.push((*k, tur, uv, ozet));
                }
                Err(e) => r
                    .bozuk
                    .push((format!("sahipsiz nesne {}", k.ad()), e.to_string())),
            }
        }
        // Başka bir sahipsiz klasörün içindekiler o klasörle birlikte gelir.
        incelenen.retain(|(k, ..)| !alt_kimlikler.contains(k));
        // Önce klasörler, sonra dosyalar (bir dosyanın klasörü de yarım kalmış olabilir).
        incelenen.sort_by_key(|(_, tur, ..)| *tur != NesneTuru::Dizin);
        let mut dizin_yollari = t.dizinler.clone();
        for (kimlik, tur, uv, ozet) in incelenen {
            let ust_yol = dizin_yollari
                .get(&uv.ust_dizin)
                .cloned()
                .unwrap_or_default();
            let mut z = self.zincir(&ust_yol)?;
            let ust = z.last_mut().expect("zincir");
            let istenen = ad::denetle(&uv.ad).unwrap_or_else(|_| "kurtarılan".to_string());
            let yeni_ad = ad::bos_ad(&istenen, |a| ust.bul(a).is_some());
            let kayit_turu = match tur {
                NesneTuru::Dosya => KayitTuru::Dosya,
                NesneTuru::Dizin => KayitTuru::Dizin,
            };
            ust.kayitlar.push(DizinKaydi {
                tur: kayit_turu,
                ad: yeni_ad.clone(),
                kimlik,
                baslik_ozeti: ozet,
                boyut: if tur == NesneTuru::Dosya { uv.boyut } else { 0 },
                degistirilme: uv.degistirilme,
            });
            let mut yeni_yol = ust_yol.clone();
            yeni_yol.push(yeni_ad);
            self.zinciri_yaz(z)?;
            r.geri_eklenen.push(ad::birlestir(&yeni_yol));
            if tur == NesneTuru::Dizin {
                dizin_yollari.insert(kimlik, yeni_yol);
            }
        }
        Ok(())
    }
}

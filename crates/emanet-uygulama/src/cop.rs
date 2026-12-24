// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only

//! Çöp kutusu. Çöpteki öğeler kasanın içinde, ayrılmış `/.emanet/cop` klasöründe durur; yani
//! diğer her şey gibi şifrelidir, bütünlük taramasına ve anahtar yenilemeye girer.
//!
//! **Düzen.** Her öğe `/.emanet/cop/<16 onaltılık>-<ad>` olarak taşınır; bu ad öğenin çöp
//! kimliğidir. Eski yol ve silinme zamanı `/.emanet/cop.json` dizinindedir.
//!
//! **Kesinti.** Önce dizin yazılır, sonra öğeler taşınır (her taşıma tek onaydır). Arada USB
//! çekilirse dizinde öğesi olmayan bir kayıt kalır: öğe hâlâ eski yerindedir, kayıt listede
//! gösterilmez ve bir sonraki yazımda atılır. Tersi (dizin kaybolmuş ya da okunamıyor) olsa da
//! öğe listede görünür, çünkü liste klasörün kendisinden kurulur; adı kimliğinden okunur.

use std::collections::HashMap;

use emanet_vault::{ad, Kasa, KasaHatasi, KayitTuru};
use serde::{Deserialize, Serialize};

use crate::hata::{Sonuc, UygulamaHatasi};
use crate::{
    ad_bolumu, ayrilmis_engelle, ayrilmis_mi, birlestir, ust_klasor, ust_secimler,
    yol_normallestir, KismiSonuc, Uygulama, AYRILMIS,
};

const COP: &str = "/.emanet/cop";
const COP_DIZINI: &str = "/.emanet/cop.json";
/// Kimlikteki rastgele bölüm (onaltılık karakter).
const ONEK: usize = 16;

/// Çöp dizinindeki kayıt.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct CopKaydi {
    id: String,
    eski_yol: String,
    silinme: i64,
}

/// Çöpteki öğe (arayüze döner).
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct CopOgesi {
    /// Çöp kimliği.
    pub id: String,
    /// Özgün ad.
    pub ad: String,
    /// Silinmeden önceki yol.
    pub eski_yol: String,
    /// Klasör mü?
    pub klasor: bool,
    /// Boyut; klasörde içindekilerin toplamı.
    pub boyut: u64,
    /// Silinme zamanı (Unix saniyesi); bilinmiyorsa 0.
    pub silinme: i64,
}

/// Öğenin çöpteki adı. Uzun adlarda ad kısaltılır (özgün ad dizinde durur).
fn cop_adi(onek: &str, ozgun: &str) -> String {
    let kisa: String = ozgun.chars().take(200).collect();
    ad::denetle(&format!("{onek}-{kisa}")).unwrap_or_else(|_| format!("{onek}-oge"))
}

/// Çöp kimliğinden öğenin adı (dizinde kaydı yoksa).
fn kimlikten_ad(id: &str) -> &str {
    match id.split_once('-') {
        Some((onek, ad)) if onek.len() == ONEK && !ad.is_empty() => ad,
        _ => id,
    }
}

fn klasor_toplami(kasa: &Kasa, yol: &str) -> Sonuc<u64> {
    let mut toplam = 0;
    let mut yigin = vec![yol.to_string()];
    while let Some(k) = yigin.pop() {
        for g in kasa.listele(&k)? {
            if g.tur == KayitTuru::Dizin {
                yigin.push(birlestir(&k, &g.ad));
            } else {
                toplam += g.boyut;
            }
        }
    }
    Ok(toplam)
}

fn klasor_sagla(kasa: &mut Kasa, yol: &str) -> Sonuc<()> {
    let mut simdiki = String::from("/");
    for p in yol.split('/').filter(|p| !p.is_empty()) {
        simdiki = birlestir(&simdiki, p);
        match kasa.bilgi(&simdiki) {
            Ok(g) if g.tur == KayitTuru::Dizin => {}
            Ok(_) => return Err(KasaHatasi::KlasorDegil(simdiki).into()),
            Err(KasaHatasi::Bulunamadi(_)) => kasa.klasor_olustur(&simdiki)?,
            Err(e) => return Err(e.into()),
        }
    }
    Ok(())
}

impl Uygulama {
    /// Çöp klasöründe gerçekten duran öğeler ve dizindeki kayıtları.
    fn cop_kayitlari(&self) -> Sonuc<Vec<(emanet_vault::Girdi, CopKaydi)>> {
        let girdiler = match self.kasa()?.listele(COP) {
            Ok(g) => g,
            Err(KasaHatasi::Bulunamadi(_)) => return Ok(Vec::new()),
            Err(e) => return Err(e.into()),
        };
        let mut dizin: HashMap<String, CopKaydi> = self
            .json_oku::<Vec<CopKaydi>>(COP_DIZINI)
            .unwrap_or_default()
            .into_iter()
            .map(|k| (k.id.clone(), k))
            .collect();
        Ok(girdiler
            .into_iter()
            .map(|g| {
                let kayit = dizin.remove(&g.ad).unwrap_or_else(|| CopKaydi {
                    id: g.ad.clone(),
                    eski_yol: birlestir("/", kimlikten_ad(&g.ad)),
                    silinme: 0,
                });
                (g, kayit)
            })
            .collect())
    }

    /// Çöpteki öğeler (son silinen önce).
    pub fn cop_listesi(&self) -> Sonuc<Vec<CopOgesi>> {
        let kasa = self.kasa()?;
        let mut liste = Vec::new();
        for (g, k) in self.cop_kayitlari()? {
            let klasor = g.tur == KayitTuru::Dizin;
            liste.push(CopOgesi {
                ad: ad_bolumu(&k.eski_yol),
                klasor,
                boyut: if klasor {
                    // Bozuk bir alt klasör bütün listeyi gizlemesin.
                    klasor_toplami(kasa, &birlestir(COP, &g.ad)).unwrap_or(0)
                } else {
                    g.boyut
                },
                id: k.id,
                eski_yol: k.eski_yol,
                silinme: k.silinme,
            });
        }
        liste.sort_by(|a, b| b.silinme.cmp(&a.silinme).then_with(|| a.ad.cmp(&b.ad)));
        Ok(liste)
    }

    /// Öğeleri çöpe taşır; içerik yeniden yazılmaz. Hata veren öğe diğerlerini durdurmaz.
    pub fn cope_at(&mut self, yollar: &[String]) -> Sonuc<KismiSonuc> {
        self.kasa()?;
        let mut sonuc = KismiSonuc::default();
        let mut dizin: Vec<CopKaydi> = self.cop_kayitlari()?.into_iter().map(|(_, k)| k).collect();
        let silinme = self.saat();
        let mut tasinacak = Vec::new();
        for y in ust_secimler(yollar) {
            let denetim = ayrilmis_engelle(&y)
                .and_then(|()| Ok(self.kasa()?.bilgi(&y)?))
                .and_then(|_| {
                    let ham: [u8; ONEK / 2] =
                        emanet_core::rastgele::dizi().map_err(KasaHatasi::from)?;
                    Ok(ham.iter().map(|b| format!("{b:02x}")).collect::<String>())
                });
            match denetim {
                Ok(onek) => {
                    let id = cop_adi(&onek, &ad_bolumu(&y));
                    dizin.push(CopKaydi {
                        id: id.clone(),
                        eski_yol: y.clone(),
                        silinme,
                    });
                    tasinacak.push((y, id));
                }
                Err(e) => sonuc.hatali.push((y, e.mesaj)),
            }
        }
        if !tasinacak.is_empty() {
            klasor_sagla(self.kasa_mut()?, COP)?;
            // Dizin taşımadan ÖNCE yazılır (bkz. modül açıklaması).
            self.cop_dizinini_yaz(&dizin)?;
        }
        for (y, id) in tasinacak {
            match self.kasa_mut()?.tasi(&y, &birlestir(COP, &id)) {
                Ok(()) => sonuc.tamam.push(y),
                Err(e) => sonuc.hatali.push((y, e.to_string())),
            }
        }
        self.toplu_olay("sil", "çöp kutusuna taşındı", "çöpe taşınamadı", &sonuc);
        Ok(sonuc)
    }

    /// Öğeleri eski yerlerine koyar. Eski klasör yoksa oluşturulur; ad doluysa "ad (2)" olur.
    /// `tamam` geri konan yollardır, `hatali` çöp kimlikleridir.
    pub fn copten_geri_al(&mut self, idler: &[String]) -> Sonuc<KismiSonuc> {
        let kayitlar = self.cop_kayitlari()?;
        let mut sonuc = KismiSonuc::default();
        for id in idler {
            let r = kayitlar
                .iter()
                .find(|(_, k)| k.id == *id)
                .ok_or_else(cop_yok)
                .and_then(|(_, k)| self.geri_koy(k));
            match r {
                Ok(yol) => sonuc.tamam.push(yol),
                Err(e) => sonuc.hatali.push((id.clone(), e.mesaj)),
            }
        }
        self.toplu_olay("tasi", "çöpten geri alındı", "geri alınamadı", &sonuc);
        Ok(sonuc)
    }

    fn geri_koy(&mut self, k: &CopKaydi) -> Sonuc<String> {
        let mut eski = yol_normallestir(&k.eski_yol);
        if eski == "/" || ayrilmis_mi(&eski) {
            eski = birlestir("/", kimlikten_ad(&k.id));
        }
        let ust = ust_klasor(&eski);
        let kasa = self.kasa_mut()?;
        klasor_sagla(kasa, &ust)?;
        let dolu = kasa.listele(&ust)?;
        let yeni = ad::bos_ad(&ad_bolumu(&eski), |a| {
            dolu.iter().any(|g| ad::ayni(&g.ad, a)) || ayrilmis_mi(&birlestir(&ust, a))
        });
        let hedef = birlestir(&ust, &yeni);
        kasa.tasi(&birlestir(COP, &k.id), &hedef)?;
        Ok(hedef)
    }

    /// Öğeleri çöpten kalıcı olarak siler.
    pub fn copten_sil(&mut self, idler: &[String]) -> Sonuc<()> {
        let kayitlar = self.cop_kayitlari()?;
        let mut sonuc = KismiSonuc::default();
        let mut ilk_hata = None;
        for id in idler {
            let r = if kayitlar.iter().any(|(_, k)| k.id == *id) {
                self.kalici_sil(&birlestir(COP, id))
            } else {
                Err(cop_yok())
            };
            match r {
                Ok(()) => sonuc.tamam.push(id.clone()),
                Err(e) => {
                    sonuc.hatali.push((id.clone(), e.mesaj.clone()));
                    ilk_hata.get_or_insert(e);
                }
            }
        }
        self.toplu_olay("sil", "çöpten kalıcı olarak silindi", "silinemedi", &sonuc);
        ilk_hata.map_or(Ok(()), Err)
    }

    /// Çöpü boşaltır (tek onay); silinen öğe sayısını döndürür.
    pub fn copu_bosalt(&mut self) -> Sonuc<usize> {
        let adet = self.cop_kayitlari()?.len();
        if adet == 0 {
            return Ok(0);
        }
        self.kalici_sil(COP)?;
        self.olay("sil", &format!("Çöp kutusu boşaltıldı ({adet} öğe)"));
        // Dizin yazılamazsa yalnızca öğesi olmayan kayıtlar kalır; onlar zaten gösterilmez.
        let _ = self.cop_dizinini_yaz(&[]);
        Ok(adet)
    }

    fn cop_dizinini_yaz(&mut self, dizin: &[CopKaydi]) -> Sonuc<()> {
        let json = serde_json::to_vec(dizin).unwrap_or_default();
        self.ic_dosya_yaz(COP_DIZINI, &json)
    }
}

fn cop_yok() -> UygulamaHatasi {
    UygulamaHatasi::yeni("bulunamadi", "öğe çöp kutusunda bulunamadı")
}

// `AYRILMIS` değişirse çöp yolları da değişmelidir.
const _: () = {
    let (a, c) = (AYRILMIS.as_bytes(), COP.as_bytes());
    let mut i = 0;
    while i < a.len() {
        assert!(a[i] == c[i]);
        i += 1;
    }
};

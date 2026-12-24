// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only

//! Kimlik doğrulamasının arkasındaki yolu dener: girdi geçerli bir anahtarla şifrelenmiş
//! düz metin akışı olarak yazılır (`[u32 üst veri uzunluğu][üst veri][içerik][dolgu]`
//! biçimine uymak zorunda değildir), sonra okunur. Ardından şifreli metin kesilir ya da
//! tek bir bit çevrilir; o hâliyle asla açılıp okunmamalıdır.
#![no_main]

use emanet_core::anahtar::{AltAnahtarlar, Anahtar32};
use emanet_core::nesne::{NesneErisim, NesneKimligi, NesneOkuyucu, NesneTuru, NesneYazici, BASLIK_UZUNLUK};
use emanet_core::ustveri::kayitlari_coz;
use libfuzzer_sys::fuzz_target;
use std::io::{Cursor, Read, Seek, SeekFrom};

fn oku(sifreli: &[u8], alt: &AltAnahtarlar, tur: NesneTuru, k: &NesneKimligi) -> Option<Vec<u8>> {
    let o = NesneOkuyucu::ac(sifreli, alt, tur, Some(k)).ok()?;
    Some(o.hepsini_oku().ok()?.to_vec())
}

/// Rastgele erişimli okuyucu; içerik sondan başa, parça parça okunur.
fn eris(sifreli: &[u8], alt: &AltAnahtarlar, tur: NesneTuru, k: &NesneKimligi) -> Option<Vec<u8>> {
    let mut e = NesneErisim::ac(Cursor::new(sifreli), alt, tur, Some(k)).ok()?;
    let mut v = vec![0u8; usize::try_from(e.boyut()).ok()?];
    let mut son = v.len();
    while son > 0 {
        let bas = son.saturating_sub(40_000);
        e.seek(SeekFrom::Start(bas as u64)).ok()?;
        e.read_exact(&mut v[bas..son]).ok()?;
        son = bas;
    }
    Some(v)
}

fuzz_target!(|girdi: &[u8]| {
    if girdi.len() < 5 {
        return;
    }
    let (ayar, duz) = girdi.split_at(5);
    let tur = if ayar[0] & 1 == 0 {
        NesneTuru::Dosya
    } else {
        NesneTuru::Dizin
    };
    // Birden çok parçayı denemek için düz metni çoğalt (64 KiB sınırını aşabilsin).
    let tekrar = usize::from(ayar[0] >> 1) % 4 + 1;
    let mut metin = Vec::with_capacity(duz.len() * tekrar);
    for _ in 0..tekrar {
        metin.extend_from_slice(duz);
    }
    let bozma = u32::from_le_bytes([ayar[1], ayar[2], ayar[3], ayar[4]]) as usize;

    let mk = Anahtar32::yeni([7; 32]);
    let alt = AltAnahtarlar::turet(&mk, &[9; 16]);
    let k = NesneKimligi([3; 16]);
    let mut y = NesneYazici::yeni(Vec::new(), &alt, tur, k).unwrap();
    y.ekle(&metin).unwrap();
    let (sifreli, _) = y.bitir().unwrap();

    let ilk = oku(&sifreli, &alt, tur, &k);
    if let Some(icerik) = &ilk {
        if tur == NesneTuru::Dizin {
            let _ = kayitlari_coz(icerik);
        }
        // Aynı nesne ikinci kez okunduğunda aynı sonuç.
        assert_eq!(oku(&sifreli, &alt, tur, &k).as_ref(), Some(icerik));
    }

    // Rastgele erişim daha sıkıdır (uzunluk denetimi) ama açtığı nesnede aynı içeriği verir.
    if let Some(v) = eris(&sifreli, &alt, tur, &k) {
        assert_eq!(Some(&v), ilk.as_ref());
    }

    // Kesme: başlıktan sonraki herhangi bir noktada kesilmiş nesne açılıp okunamaz.
    let kes = BASLIK_UZUNLUK + bozma % (sifreli.len() - BASLIK_UZUNLUK);
    assert!(
        oku(&sifreli[..kes], &alt, tur, &k).is_none(),
        "kesilmiş nesne okundu"
    );
    assert!(
        NesneErisim::ac(Cursor::new(&sifreli[..kes]), &alt, tur, Some(&k)).is_err(),
        "kesilmiş nesne rastgele erişimle açıldı"
    );

    // Tek bit çevirme: herhangi bir bayttaki değişiklik fark edilir.
    let mut b = sifreli.clone();
    let i = bozma % b.len();
    b[i] ^= 1 << (bozma >> 29);
    assert!(oku(&b, &alt, tur, &k).is_none(), "bozulmuş nesne okundu");
    if let Some(v) = eris(&b, &alt, tur, &k) {
        // Yalnızca okunmayan bölüm (dolgu) bozulduysa açılabilir; içerik asla farklı olamaz.
        assert_eq!(Some(&v), ilk.as_ref(), "bozulmuş içerik verildi");
    }
});

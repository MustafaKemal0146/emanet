// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only

// Bütünleştirme testi kendi sürecinde çalışır; sertleştirme başka testleri etkilemez.
// Kilitli havuz süreç geneli olduğu için hepsi tek testte, sırayla denetlenir.

use emanet_core::anahtar::{AltAnahtarlar, Anahtar32};

#[test]
fn sertlestirme_ve_kilitli_anahtarlar() {
    // Havuz kaydedilmeden önce üretilen anahtar yığındadır.
    let once = Anahtar32::rastgele().unwrap();
    assert!(!once.kilitli_mi());

    let r = emanet_platform::sureci_sertlestir();
    if cfg!(unix) {
        assert!(r.dokum_kapali, "{r:?}");
    }
    if cfg!(target_os = "linux") {
        assert!(r.izleme_kapali, "{r:?}");
        assert_eq!(emanet_platform::dokum_alinabilir_mi(), Some(false));
    }
    if cfg!(windows) {
        assert!(r.hata_raporu_kisitli, "{r:?}");
    }
    if cfg!(any(target_os = "linux", windows)) {
        assert!(r.anahtarlar_kilitli, "{r:?}");
    }
    // İkinci çağrı da sorunsuz ve aynı havuzu kullanır.
    let _ = emanet_platform::sureci_sertlestir();

    let durum = emanet_platform::havuz_durumu().expect("havuz açılmadı");
    assert_eq!(durum.kullanilan, 0);

    // Yeni anahtarlar ve türetilen alt anahtarlar havuzda.
    let mk = Anahtar32::rastgele().unwrap();
    assert!(mk.kilitli_mi());
    assert!(emanet_platform::havuzda_mi(mk.baytlar().as_ptr()));
    let alt = AltAnahtarlar::turet(&mk, &[7; 16]);
    assert!(alt.k_dosya.kilitli_mi() && alt.k_dizin.kilitli_mi());
    let kopya = mk.clone();
    assert!(kopya.kilitli_mi());
    assert_eq!(kopya.baytlar(), mk.baytlar());
    assert_ne!(kopya.baytlar().as_ptr(), mk.baytlar().as_ptr());
    assert_eq!(emanet_platform::havuz_durumu().unwrap().kullanilan, 4);

    // Yuva bırakılınca sıfırlanır ve yeniden kullanılır.
    let adres = kopya.baytlar().as_ptr();
    drop(kopya);
    let yeni = Anahtar32::yeni([0xAB; 32]);
    assert_eq!(
        yeni.baytlar().as_ptr(),
        adres,
        "boşalan yuva yeniden kullanılmalı"
    );
    drop(yeni);

    // Havuz dolunca anahtarlar yığına düşer; program çalışmaya devam eder.
    let toplam = durum.toplam;
    let cok: Vec<_> = (0..toplam + 10)
        .map(|_| Anahtar32::rastgele().unwrap())
        .collect();
    assert_eq!(cok.iter().filter(|a| !a.kilitli_mi()).count(), 10 + 3);
    drop(cok);
    drop((mk, alt));
    assert_eq!(emanet_platform::havuz_durumu().unwrap().kullanilan, 0);

    #[cfg(target_os = "linux")]
    {
        let status = std::fs::read_to_string("/proc/self/status").unwrap();
        let vmlck: u64 = status
            .lines()
            .find(|l| l.starts_with("VmLck:"))
            .and_then(|l| l.split_whitespace().nth(1))
            .and_then(|v| v.parse().ok())
            .unwrap();
        assert!(vmlck >= 16, "kilitli bellek {vmlck} kB");
    }
    drop(once);
}

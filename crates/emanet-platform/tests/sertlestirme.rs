// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only

// Bütünleştirme testi kendi sürecinde çalışır; sertleştirme başka testleri etkilemez.

#[test]
fn sertlestirme_uygulanir() {
    let r = emanet_platform::sureci_sertlestir();
    if cfg!(unix) {
        assert!(r.dokum_kapali, "{r:?}");
    }
    if cfg!(target_os = "linux") {
        assert!(r.izleme_kapali, "{r:?}");
        assert_eq!(emanet_platform::dokum_alinabilir_mi(), Some(false));
    }
    // İkinci çağrı da sorunsuz.
    let _ = emanet_platform::sureci_sertlestir();
}

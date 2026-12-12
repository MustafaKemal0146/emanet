// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only

//! İşletim sistemine özgü süreç sertleştirme (TASARIM.md §10.1).
//!
//! Çalışma alanında `unsafe` yalnızca bu crate'te bulunur; her çağrının yanında gerekçesi yazılıdır.
//! Buradaki adımlar en iyi çaba esasındadır: başarısız olan adım programı durdurmaz, raporda görünür.

/// Sertleştirme adımlarının sonucu.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SertlestirmeRaporu {
    /// Çekirdek dökümü (core dump) kapatıldı mı?
    pub dokum_kapali: bool,
    /// Süreç başka süreçlerce izlenmeye (ptrace) ve belleği okunmaya kapatıldı mı?
    pub izleme_kapali: bool,
}

/// Süreci sertleştirir. Programın en başında, şifre sorulmadan önce çağrılmalıdır.
///
/// - Linux: `RLIMIT_CORE` sıfırlanır ve `PR_SET_DUMPABLE` kapatılır. İkincisi aynı kullanıcının
///   başka süreçlerinin bu sürecin belleğini `/proc/<pid>/mem` ya da `ptrace` ile okumasını da engeller.
/// - Diğer Unix sistemleri: yalnızca `RLIMIT_CORE` sıfırlanır.
/// - Windows: şimdilik adım yok. Windows Hata Bildirimi dökümleri süreç düzeyinde güvenilir biçimde
///   kapatılamıyor; bu TASARIM.md §10.2'deki "elde olmayanlar" arasındadır.
pub fn sureci_sertlestir() -> SertlestirmeRaporu {
    #[allow(unused_mut)]
    let mut r = SertlestirmeRaporu::default();
    #[cfg(unix)]
    {
        let sifir = libc::rlimit {
            rlim_cur: 0,
            rlim_max: 0,
        };
        // SAFETY: `setrlimit` yalnızca verilen yapıyı okur; yapı yığında ve geçerli.
        r.dokum_kapali = unsafe { libc::setrlimit(libc::RLIMIT_CORE, &sifir) } == 0;
    }
    #[cfg(any(target_os = "linux", target_os = "android"))]
    {
        // SAFETY: PR_SET_DUMPABLE tamsayı argüman alır, bellek işaretçisi almaz.
        let tamam = unsafe { libc::prctl(libc::PR_SET_DUMPABLE, 0, 0, 0, 0) } == 0;
        r.izleme_kapali = tamam;
        r.dokum_kapali &= tamam;
    }
    r
}

/// Süreç şu an döküm alınabilir durumda mı? (Linux'ta `PR_GET_DUMPABLE`; diğerlerinde `None`.)
pub fn dokum_alinabilir_mi() -> Option<bool> {
    #[cfg(any(target_os = "linux", target_os = "android"))]
    {
        // SAFETY: PR_GET_DUMPABLE argüman almaz, durumu dönüş değeriyle bildirir.
        let d = unsafe { libc::prctl(libc::PR_GET_DUMPABLE, 0, 0, 0, 0) };
        return if d < 0 { None } else { Some(d != 0) };
    }
    #[allow(unreachable_code)]
    None
}

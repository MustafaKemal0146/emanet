// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only

//! İşletim sistemine özgü süreç sertleştirme (TASARIM.md §10.1).
//!
//! Çalışma alanında `unsafe` yalnızca bu crate'te bulunur; her çağrının yanında gerekçesi yazılıdır.
//! Buradaki adımlar en iyi çaba esasındadır: başarısız olan adım programı durdurmaz, raporda görünür.

pub mod havuz;

use std::sync::OnceLock;

use havuz::{Havuz, HavuzDurumu};

static HAVUZ: OnceLock<Option<&'static Havuz>> = OnceLock::new();

/// Kilitli anahtar havuzunu açar ve çekirdeğe kaydeder (ikinci çağrı aynı havuzu döndürür).
/// Bundan sonra üretilen bütün anahtarlar kilitli bellekte durur.
pub fn anahtar_bellegini_kilitle() -> Option<HavuzDurumu> {
    let h = *HAVUZ.get_or_init(|| {
        let h = Havuz::ac()?;
        emanet_core::kilitli::depo_ayarla(h);
        Some(h)
    });
    h.map(Havuz::durum)
}

/// Kilitli havuz açıldıysa durumu.
pub fn havuz_durumu() -> Option<HavuzDurumu> {
    HAVUZ.get().copied().flatten().map(Havuz::durum)
}

/// Adres kilitli havuzun içinde mi? (Testler için.)
pub fn havuzda_mi(adres: *const u8) -> bool {
    HAVUZ
        .get()
        .copied()
        .flatten()
        .is_some_and(|h| h.iceriyor_mu(adres))
}

/// Sertleştirme adımlarının sonucu.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SertlestirmeRaporu {
    /// Çekirdek dökümü (core dump) kapatıldı mı?
    pub dokum_kapali: bool,
    /// Süreç başka süreçlerce izlenmeye (ptrace) ve belleği okunmaya kapatıldı mı? (Linux)
    pub izleme_kapali: bool,
    /// Çökme penceresi ve hata raporu engellendi mi? (Windows)
    pub hata_raporu_kisitli: bool,
    /// Anahtarlar kilitli bellekte mi (takasa yazılmaz)?
    pub anahtarlar_kilitli: bool,
}

/// Süreci sertleştirir. Programın en başında, şifre sorulmadan önce çağrılmalıdır.
///
/// - Linux: `RLIMIT_CORE` sıfırlanır ve `PR_SET_DUMPABLE` kapatılır. İkincisi aynı kullanıcının
///   başka süreçlerinin bu sürecin belleğini `/proc/<pid>/mem` ya da `ptrace` ile okumasını da engeller.
/// - Diğer Unix sistemleri: yalnızca `RLIMIT_CORE` sıfırlanır.
/// - Windows: çökme penceresi kapatılır (`SetErrorMode`), Windows Hata Bildirimi'ne yığın belleğini
///   dökümden çıkarması söylenir (`WerSetFlags(NOHEAP)`) ve yakalanmayan bir istisnada süreç
///   hata raporu oluşmadan hemen sonlandırılır. Sistem yöneticisinin kayıt defterinden açtığı
///   yerel döküm ayarlarını süreç tam olarak engelleyemez (TASARIM.md §10.2).
/// - Her sistemde: anahtarlar için kilitli bellek havuzu açılır ([`anahtar_bellegini_kilitle`]).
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
    #[cfg(windows)]
    {
        r.hata_raporu_kisitli = windows::hata_raporunu_kisitla();
        r.dokum_kapali = r.hata_raporu_kisitli;
    }
    r.anahtarlar_kilitli = anahtar_bellegini_kilitle().is_some_and(|d| d.kilitli);
    r
}

#[cfg(windows)]
mod windows {
    use windows_sys::Win32::System::Diagnostics::Debug::{
        SetErrorMode, SetUnhandledExceptionFilter, EXCEPTION_POINTERS, SEM_FAILCRITICALERRORS,
        SEM_NOGPFAULTERRORBOX, SEM_NOOPENFILEERRORBOX,
    };
    use windows_sys::Win32::System::ErrorReporting::{
        WerSetFlags, WER_FAULT_REPORTING_FLAG_NOHEAP,
    };
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, TerminateProcess};

    /// Yakalanmayan istisnada süreci hata raporu oluşmadan sonlandırır.
    unsafe extern "system" fn son_care(_: *const EXCEPTION_POINTERS) -> i32 {
        // SAFETY: GetCurrentProcess sözde tanıtıcı döndürür; kendi sürecimizi sonlandırırız.
        unsafe {
            TerminateProcess(GetCurrentProcess(), 0xE000_0E0E);
        }
        1 // EXCEPTION_EXECUTE_HANDLER
    }

    pub fn hata_raporunu_kisitla() -> bool {
        // SAFETY: üç çağrı da yalnızca süreç ayarı değiştirir; işaretçi argümanı yok ya da
        // verilen işlev işaretçisi program boyunca geçerli bir `extern "system"` işlevdir.
        unsafe {
            SetErrorMode(SEM_FAILCRITICALERRORS | SEM_NOGPFAULTERRORBOX | SEM_NOOPENFILEERRORBOX);
            SetUnhandledExceptionFilter(Some(son_care));
            WerSetFlags(WER_FAULT_REPORTING_FLAG_NOHEAP) >= 0
        }
    }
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

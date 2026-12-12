// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only

//! Kilitli anahtar havuzu (TASARIM.md §10.1).
//!
//! Program başında birkaç sayfalık bir bölge ayrılır ve işletim sistemine kilitletilir
//! (Linux `mlock` + `MADV_DONTDUMP`, Windows `VirtualLock`). Bölge 32 baytlık yuvalara bölünür;
//! çekirdekteki her `Anahtar32` bir yuvada durur. Böylece ana anahtar ve ondan türeyen anahtarlar
//! takas alanına ve (Linux'ta) çekirdek dökümüne yazılmaz.
//!
//! Bölge program boyunca yaşar (bilerek `'static`); yuvalar bırakılırken sıfırlanır.

use std::sync::Mutex;

use emanet_core::kilitli::{AnahtarDeposu, AnahtarYuvasi};
use zeroize::Zeroize;

const YUVA: usize = 32;

/// Havuz boyutu: 16 KiB, 512 anahtar. Varsayılan `RLIMIT_MEMLOCK` (eski çekirdeklerde 64 KiB)
/// ve Windows'un en küçük çalışma kümesi bunu rahatça karşılar.
pub const HAVUZ_BAYT: usize = 16 * 1024;

/// Havuzun durumu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HavuzDurumu {
    /// Bölge işletim sistemince kilitlendi mi (takasa yazılmaz)?
    pub kilitli: bool,
    /// Bölge dökümlerden çıkarıldı mı (yalnızca Linux)?
    pub dokumden_haric: bool,
    /// Toplam yuva sayısı.
    pub toplam: usize,
    /// Şu an kullanılan yuva sayısı.
    pub kullanilan: usize,
}

/// Kilitli bölge ve boş yuva listesi.
pub struct Havuz {
    /// Bölgenin başlangıç adresi. Bölge hiç bırakılmadığı için adres program boyunca geçerlidir.
    taban: usize,
    kilitli: bool,
    dokumden_haric: bool,
    bos: Mutex<Vec<u16>>,
}

impl Havuz {
    /// Bölgeyi ayırır ve kilitler. Ayırma başarısızsa `None`. Kilitleme başarısızsa havuz yine
    /// kullanılır (`kilitli: false`); anahtarlar en azından tek yerde toplanır ve sıfırlanır.
    pub fn ac() -> Option<&'static Havuz> {
        let (taban, kilitli, dokumden_haric) = sistem::ayir(HAVUZ_BAYT)?;
        let sayi = HAVUZ_BAYT / YUVA;
        let bos = (0..sayi as u16).rev().collect();
        Some(Box::leak(Box::new(Havuz {
            taban,
            kilitli,
            dokumden_haric,
            bos: Mutex::new(bos),
        })))
    }

    /// Durum.
    pub fn durum(&self) -> HavuzDurumu {
        let toplam = HAVUZ_BAYT / YUVA;
        let bos = self.bos.lock().map(|b| b.len()).unwrap_or(0);
        HavuzDurumu {
            kilitli: self.kilitli,
            dokumden_haric: self.dokumden_haric,
            toplam,
            kullanilan: toplam - bos,
        }
    }

    /// Verilen adres havuzun içinde mi? (Testler için.)
    pub fn iceriyor_mu(&self, adres: *const u8) -> bool {
        let a = adres as usize;
        a >= self.taban && a < self.taban + HAVUZ_BAYT
    }
}

impl AnahtarDeposu for Havuz {
    fn ayir(&self) -> Option<Box<dyn AnahtarYuvasi>> {
        let indeks = self.bos.lock().ok()?.pop()?;
        // Havuz `ac` ile oluşturulduğu için her zaman `'static`; yine de türden bağımsız olsun diye
        // taban adresini taşırız.
        Some(Box::new(Yuva {
            adres: self.taban + usize::from(indeks) * YUVA,
            indeks,
            havuz: self as *const Havuz as usize,
        }))
    }
}

struct Yuva {
    adres: usize,
    indeks: u16,
    havuz: usize,
}

impl Yuva {
    fn havuz(&self) -> &Havuz {
        // SAFETY: yuvalar yalnızca `Havuz::ac`'ın sızdırdığı (`'static`) havuzdan üretilir;
        // havuz hiçbir zaman bırakılmaz.
        unsafe { &*(self.havuz as *const Havuz) }
    }
}

impl AnahtarYuvasi for Yuva {
    fn baytlar(&self) -> &[u8; 32] {
        // SAFETY: adres havuz bölgesinde, 32 bayt hizalı ve okunup yazılabilir; bölge program
        // boyunca yaşar. Bu indeks boş listeden çıkarıldığı için başka hiçbir yuva aynı adresi
        // tutmaz; ödünç alma `&self` ile sınırlıdır.
        unsafe { &*(self.adres as *const [u8; 32]) }
    }
    fn baytlar_mut(&mut self) -> &mut [u8; 32] {
        // SAFETY: yukarıdaki gibi; `&mut self` tekil erişimi garanti eder.
        unsafe { &mut *(self.adres as *mut [u8; 32]) }
    }
}

impl Drop for Yuva {
    fn drop(&mut self) {
        self.baytlar_mut().zeroize();
        if let Ok(mut b) = self.havuz().bos.lock() {
            b.push(self.indeks);
        }
    }
}

// SAFETY: yuva yalnızca kendine ait bir adresi tutar; erişim `&self`/`&mut self` kurallarıyla
// sınırlıdır. Havuzun ortak durumu `Mutex` arkasındadır.
unsafe impl Send for Yuva {}
unsafe impl Sync for Yuva {}

#[cfg(unix)]
mod sistem {
    pub fn ayir(boyut: usize) -> Option<(usize, bool, bool)> {
        // SAFETY: anonim, özel eşleme; dosya tanıtıcısı yok. Sonuç MAP_FAILED ile denetlenir.
        let p = unsafe {
            libc::mmap(
                std::ptr::null_mut(),
                boyut,
                libc::PROT_READ | libc::PROT_WRITE,
                libc::MAP_PRIVATE | libc::MAP_ANON,
                -1,
                0,
            )
        };
        if p == libc::MAP_FAILED {
            return None;
        }
        // SAFETY: `p`, az önce ayrılmış `boyut` baytlık bölgedir.
        let kilitli = unsafe { libc::mlock(p, boyut) } == 0;
        #[cfg(any(target_os = "linux", target_os = "android"))]
        // SAFETY: aynı bölge; MADV_DONTDUMP yalnızca döküm davranışını değiştirir.
        let haric = unsafe { libc::madvise(p, boyut, libc::MADV_DONTDUMP) } == 0;
        #[cfg(not(any(target_os = "linux", target_os = "android")))]
        let haric = false;
        Some((p as usize, kilitli, haric))
    }
}

#[cfg(windows)]
mod sistem {
    use windows_sys::Win32::System::Memory::{
        VirtualAlloc, VirtualLock, MEM_COMMIT, MEM_RESERVE, PAGE_READWRITE,
    };

    pub fn ayir(boyut: usize) -> Option<(usize, bool, bool)> {
        // SAFETY: yeni bir bölge ayrılır; dönüş değeri boş işaretçiye karşı denetlenir.
        let p = unsafe {
            VirtualAlloc(
                std::ptr::null(),
                boyut,
                MEM_COMMIT | MEM_RESERVE,
                PAGE_READWRITE,
            )
        };
        if p.is_null() {
            return None;
        }
        // SAFETY: `p`, az önce ayrılmış `boyut` baytlık bölgedir.
        let kilitli = unsafe { VirtualLock(p, boyut) } != 0;
        Some((p as usize, kilitli, false))
    }
}

#[cfg(not(any(unix, windows)))]
mod sistem {
    pub fn ayir(_: usize) -> Option<(usize, bool, bool)> {
        None
    }
}

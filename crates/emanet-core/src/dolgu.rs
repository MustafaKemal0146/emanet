// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only

//! İsteğe bağlı boyut gizleme (TASARIM.md §5.7, açık soru 3: isteğe bağlı, varsayılan
//! kapalı). Düz metin uzunluğu en az 4 KiB'a, üstünde Padmé kuralına göre yuvarlanır.
//! Padmé, uzunluğun yalnızca O(log log n) bitini sızdırır ve en fazla ~%12 yer kaybettirir
//! (Nikitin ve ark., "Reducing Metadata Leakage from Encrypted Files and Communication
//! with PURBs", PETS 2019).

/// Dolgunun en küçük birimi.
pub const EN_AZ: u64 = 4096;

/// Padmé yuvarlaması.
pub fn padme(l: u64) -> u64 {
    if l < 2 {
        return l;
    }
    let e = 63 - u64::from(l.leading_zeros()); // ⌊log2 l⌋
    let s = 64 - u64::from(e.leading_zeros()); // ⌊log2 e⌋ + 1
    let son_bitler = e - s;
    let maske = (1u64 << son_bitler) - 1;
    l.saturating_add(maske) & !maske
}

/// Düz metin uzunluğunun dolgulu hâli.
pub fn dolgulu_boyut(l: u64) -> u64 {
    if l <= EN_AZ {
        EN_AZ
    } else {
        padme(l)
    }
}

#[cfg(test)]
mod testler {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn bilinen_degerler() {
        assert_eq!(dolgulu_boyut(0), 4096);
        assert_eq!(dolgulu_boyut(4096), 4096);
        assert_eq!(padme(4097), 4352);
        assert_eq!(padme(1 << 20), 1 << 20);
        assert_eq!(padme(1_000_000), 1_015_808);
    }

    proptest! {
        #[test]
        fn hic_kucultmez_ve_az_buyutur(l in 0u64..(1u64 << 40)) {
            let d = dolgulu_boyut(l);
            prop_assert!(d >= l);
            if l > EN_AZ {
                prop_assert!(d - l <= l / 8, "fazla dolgu: {l} -> {d}");
            }
        }
    }
}

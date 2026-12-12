// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only

//! Kurulum ekranı için takılı sürücülerin listesi (çıkarılabilirler önce).

use serde::Serialize;
use std::path::Path;

/// Bir sürücü.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Surucu {
    /// Görünen ad (birim etiketi ya da bağlama noktası).
    pub ad: String,
    /// Bağlama noktası (Windows'ta `E:\`).
    pub yol: String,
    /// Dosya sistemi (`exfat`, `vfat`, `ntfs`...).
    pub dosya_sistemi: String,
    /// Toplam boyut (bayt).
    pub toplam: u64,
    /// Boş alan (bayt).
    pub bos: u64,
    /// İşletim sistemine göre çıkarılabilir mi?
    pub cikarilabilir: bool,
    /// FAT32: 4 GiB'tan büyük dosya alamaz.
    pub fat32: bool,
    /// Bu sürücüde zaten bir Emanet kasası var mı?
    pub kasa_var: bool,
}

/// Sistem dosya sistemleri ve sanal bağlamalar listelenmez.
fn gizli_mi(dosya_sistemi: &str, yol: &str) -> bool {
    const SISTEM: &[&str] = &[
        "tmpfs",
        "devtmpfs",
        "overlay",
        "squashfs",
        "proc",
        "sysfs",
        "cgroup",
        "cgroup2",
        "fuse.portal",
        "efivarfs",
        "ramfs",
        "autofs",
        "nsfs",
        "tracefs",
        "debugfs",
    ];
    if SISTEM.contains(&dosya_sistemi) {
        return true;
    }
    if cfg!(unix) {
        let y = yol.trim_end_matches('/');
        return y.is_empty()
            || [
                "/boot",
                "/boot/efi",
                "/efi",
                "/snap",
                "/var",
                "/usr",
                "/home",
                "/nix",
            ]
            .iter()
            .any(|s| y == *s || y.starts_with(&format!("{s}/")) && *s != "/home");
    }
    false
}

/// Bağlı sürücüleri listeler: önce çıkarılabilirler, sonra diğerleri.
pub fn listele() -> Vec<Surucu> {
    let diskler = sysinfo::Disks::new_with_refreshed_list();
    let mut liste: Vec<Surucu> = diskler
        .iter()
        .filter_map(|d| {
            let yol = d.mount_point().to_string_lossy().into_owned();
            let fs = d.file_system().to_string_lossy().to_lowercase();
            if gizli_mi(&fs, &yol) {
                return None;
            }
            let ad = {
                let n = d.name().to_string_lossy().into_owned();
                let son = Path::new(&yol)
                    .file_name()
                    .map(|s| s.to_string_lossy().into_owned());
                if !n.is_empty() && !n.starts_with("/dev/") {
                    n
                } else {
                    son.unwrap_or_else(|| yol.clone())
                }
            };
            let kasa_var = emanet_vault::kasa_var_mi(&Path::new(&yol).join("Emanet").join("kasa"));
            Some(Surucu {
                ad,
                fat32: fs == "vfat" || fs == "fat32" || fs == "msdos",
                dosya_sistemi: fs,
                toplam: d.total_space(),
                bos: d.available_space(),
                cikarilabilir: d.is_removable(),
                kasa_var,
                yol,
            })
        })
        .collect();
    liste.sort_by(|a, b| {
        b.cikarilabilir
            .cmp(&a.cikarilabilir)
            .then(a.yol.cmp(&b.yol))
    });
    liste.dedup_by(|a, b| a.yol == b.yol);
    liste
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn sistem_baglamalari_gizlenir() {
        assert!(gizli_mi("tmpfs", "/run"));
        assert!(gizli_mi("squashfs", "/snap/x"));
        if cfg!(unix) {
            assert!(gizli_mi("ext4", "/"));
            assert!(gizli_mi("vfat", "/boot/efi"));
            assert!(!gizli_mi("exfat", "/run/media/mk/USB"));
            assert!(!gizli_mi("exfat", "/media/mk/USB"));
        }
    }

    #[test]
    fn listeleme_patlamaz() {
        // Sürücü listesi ortama bağlı; yalnızca sıralamanın tutarlı olduğunu denetleriz.
        let l = listele();
        let ilk_sabit = l.iter().position(|s| !s.cikarilabilir).unwrap_or(l.len());
        assert!(l[ilk_sabit..].iter().all(|s| !s.cikarilabilir));
    }
}

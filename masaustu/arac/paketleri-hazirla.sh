#!/usr/bin/env bash
# Copyright © 2026 Mustafa Kemal Çıngıl
# SPDX-License-Identifier: AGPL-3.0-only
#
# Derlenmiş klasörlerden yayın paketlerini üretir (Linux'ta çalışır).
#
#   Girdi:  <cikti>/Emanet/linux/    (linux-paketle.sh çıktısı)
#           <cikti>/Emanet/windows/  (windows-paketle.ps1 çıktısı, Windows'tan kopyalanır)
#   Çıktı:  <cikti>/yayin/Emanet-<sürüm>-birlesik.zip          iki klasör birden
#           <cikti>/yayin/Emanet-<sürüm>-windows-x86_64.zip    yalnız Windows
#           <cikti>/yayin/Emanet-<sürüm>-linux-x86_64.tar.gz   yalnız Linux
#           <cikti>/yayin/SHA256SUMS.txt                       arşivlerin özetleri
#
# Hangi klasör varsa onun paketi çıkar; birleşik paket iki klasör de varken çıkar.
# Her klasörün SHA256SUMS.txt dosyası varsa önce doğrulanır (tutmazsa durur), yoksa yazılır.
# Kurulum sihirbazı USB'ye kopyalarken aynı dosyayla karşılaştırır.
#
# Kullanım:  bash masaustu/arac/paketleri-hazirla.sh v0.1.0-demo.1 [cikti-klasörü]

set -euo pipefail

SURUM="${1:-}"
if [ -z "$SURUM" ]; then
  echo "Kullanım: $0 <sürüm, ör. v0.1.0-demo.1> [cikti-klasörü]" >&2
  exit 2
fi
KOK="$(cd "$(dirname "$0")/../.." && pwd)"
CIKTI="$(cd "${2:-$KOK/cikti}" && pwd)"
YAYIN="$CIKTI/yayin"

for arac in sha256sum tar python3; do
  command -v "$arac" >/dev/null || { echo "Eksik araç: $arac" >&2; exit 1; }
done

zip_yap() { # zip_yap <arşiv> <klasör>...  (yollar CIKTI'ye göreli: Emanet/...; Unix izinleri korunur)
  local arsiv="$1"; shift
  (cd "$CIKTI" && python3 -I -c '
import os, sys, zipfile
with zipfile.ZipFile(sys.argv[1], "w", zipfile.ZIP_DEFLATED) as z:
    for kok in sys.argv[2:]:
        for d, alt, dosyalar in os.walk(kok):
            alt.sort()
            z.write(d)
            for f in sorted(dosyalar):
                z.write(os.path.join(d, f))
' "$arsiv" "$@")
}

ozet_hazirla() { # ozet_hazirla <sistem>
  local k="$CIKTI/Emanet/$1"
  if [ -f "$k/SHA256SUMS.txt" ]; then
    echo "==> $1: SHA256SUMS.txt doğrulanıyor"
    (cd "$k" && sha256sum --check --strict --quiet SHA256SUMS.txt) || {
      echo "HATA: $1 klasöründeki dosyalar özetle tutmuyor. Yeniden derleyin ya da kopyalayın." >&2
      exit 1
    }
  else
    echo "==> $1: SHA256SUMS.txt yazılıyor"
    (cd "$k" && find . -type f ! -name SHA256SUMS.txt -printf '%P\n' | LC_ALL=C sort \
      | while IFS= read -r f; do sha256sum -- "$f"; done > SHA256SUMS.txt)
  fi
}

LINUX=0; WINDOWS=0
[ -f "$CIKTI/Emanet/linux/EmanetKasa.AppImage" ] && LINUX=1
[ -f "$CIKTI/Emanet/windows/EmanetKasa.exe" ] && WINDOWS=1
if [ $LINUX = 0 ] && [ $WINDOWS = 0 ]; then
  echo "HATA: $CIKTI/Emanet/linux/EmanetKasa.AppImage ya da $CIKTI/Emanet/windows/EmanetKasa.exe yok." >&2
  exit 1
fi

[ $LINUX = 1 ] && { chmod +x "$CIKTI/Emanet/linux/emanet" "$CIKTI/Emanet/linux/EmanetKasa.AppImage"; ozet_hazirla linux; }
[ $WINDOWS = 1 ] && ozet_hazirla windows

rm -rf "$YAYIN" && mkdir -p "$YAYIN"
if [ $LINUX = 1 ]; then
  echo "==> Yalnız Linux paketi"
  tar -C "$CIKTI" -czf "$YAYIN/Emanet-$SURUM-linux-x86_64.tar.gz" Emanet/linux
fi
if [ $WINDOWS = 1 ]; then
  echo "==> Yalnız Windows paketi"
  zip_yap "$YAYIN/Emanet-$SURUM-windows-x86_64.zip" Emanet/windows
fi
if [ $LINUX = 1 ] && [ $WINDOWS = 1 ]; then
  echo "==> Birleşik paket"
  zip_yap "$YAYIN/Emanet-$SURUM-birlesik.zip" Emanet/linux Emanet/windows
else
  echo "Not: iki klasör birden olmadığı için birleşik paket üretilmedi."
fi

(cd "$YAYIN" && sha256sum Emanet-* > SHA256SUMS.txt)
echo
echo "Hazır: $YAYIN"
ls -lh "$YAYIN"
cat "$YAYIN/SHA256SUMS.txt"

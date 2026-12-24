#!/usr/bin/env bash
# Copyright © 2026 Mustafa Kemal Çıngıl
# SPDX-License-Identifier: AGPL-3.0-only
#
# Linux paketini derler: statik komut satırı (emanet) + masaüstü uygulaması (EmanetKasa.AppImage).
# Çıktı: cikti/Emanet/linux/ (içinde SHA256SUMS.txt), depo kökünde.
#
#   masaustu/arac/linux-paketle.sh              # bu bilgisayarda derler (deneme için)
#   masaustu/arac/linux-paketle.sh --konteyner  # Ubuntu 22.04 içinde derler (sürüm için önerilen)
#
# Neden konteyner: AppImage, derlendiği sistemin glibc sürümünü ister. Arch'ta derlenen AppImage
# eski glibc'li dağıtımlarda (Ubuntu 22.04, Debian 12…) "GLIBC_2.xx not found" der. Ubuntu 22.04'te
# derlenen ise Arch dahil daha yeni bütün dağıtımlarda açılır. Komut satırı programı statik olduğu
# için her iki yolda da her yerde çalışır.
set -euo pipefail

KOK="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
CIKTI="${CIKTI:-$KOK/cikti}"

derle() {
  cd "$KOK"
  # AppImage'a ses/video eklentilerini gömen linuxdeploy eklentisi ister; yoksa en sonda anlaşılmaz hata verir.
  command -v patchelf >/dev/null || { echo "patchelf bulunamadı (Arch: sudo pacman -S patchelf)" >&2; exit 1; }
  echo "==> Komut satırı (statik, musl)"
  rustup target add x86_64-unknown-linux-musl
  cargo build --release --locked --target x86_64-unknown-linux-musl -p emanet-cli

  echo "==> Masaüstü uygulaması (AppImage)"
  cd "$KOK/masaustu"
  npm ci
  # NO_STRIP: linuxdeploy'un eski strip'i yeni dağıtımlardaki kütüphanelerde hata verir.
  # APPIMAGE_EXTRACT_AND_RUN: linuxdeploy kendisi de AppImage; FUSE olmadan da çalışsın.
  NO_STRIP=true APPIMAGE_EXTRACT_AND_RUN=1 npx tauri build --bundles appimage

  echo "==> Çıktıyı topla"
  local hedef="$CIKTI/Emanet/linux"
  rm -rf "$hedef" && mkdir -p "$hedef"
  cp "$KOK/target/x86_64-unknown-linux-musl/release/emanet" "$hedef/emanet"
  local appimage
  appimage="$(ls -t "$KOK"/masaustu/src-tauri/target/release/bundle/appimage/*.AppImage | head -n1)"
  cp "$appimage" "$hedef/EmanetKasa.AppImage"
  chmod +x "$hedef"/*
  # Kurulum USB'ye kopyalarken bu özetle karşılaştırır (yollar klasöre göreli).
  (cd "$hedef" && sha256sum emanet EmanetKasa.AppImage > SHA256SUMS.txt)
  echo
  echo "Hazır:"
  ls -lh "$hedef"
  cat "$hedef/SHA256SUMS.txt"
}

konteyner() {
  local motor="${MOTOR:-}"
  if [ -z "$motor" ]; then
    if command -v podman >/dev/null; then motor=podman
    elif command -v docker >/dev/null; then motor=docker
    else echo "podman ya da docker bulunamadı (Arch: sudo pacman -S podman)" >&2; exit 1; fi
  fi
  mkdir -p "$CIKTI"
  # Rootless podman'da konteynerdeki root zaten sizsiniz; chown gerekmez (0 = dokunma).
  local uid=0 gid=0
  [ "$motor" = docker ] && uid="$(id -u)" gid="$(id -g)"
  echo "==> $motor ile Ubuntu 22.04 içinde derleniyor (ilk sefer indirmeler yüzünden uzun sürer)"
  # shellcheck disable=SC2086
  "$motor" run --rm ${EMANET_KONTEYNER_EK:-} \
    -v "$KOK:/kaynak:ro" -v "$CIKTI:/cikti" \
    -e HOST_UID="$uid" -e HOST_GID="$gid" \
    docker.io/library/ubuntu:22.04 bash -euo pipefail -c '
      export DEBIAN_FRONTEND=noninteractive
      apt-get update
      apt-get install -y --no-install-recommends ca-certificates curl wget file xz-utils git \
        build-essential pkg-config libwebkit2gtk-4.1-dev libgtk-3-dev librsvg2-dev libxdo-dev \
        libssl-dev patchelf \
        gstreamer1.0-plugins-base gstreamer1.0-plugins-good \
        gstreamer1.0-libav gstreamer1.0-pulseaudio gstreamer1.0-alsa
      curl -fsSL https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain stable
      . "$HOME/.cargo/env"
      surum=v22.12.0
      curl -fsSL "https://nodejs.org/dist/$surum/node-$surum-linux-x64.tar.xz" | tar -xJ -C /opt
      export PATH="/opt/node-$surum-linux-x64/bin:$PATH"
      mkdir -p /derle
      tar -C /kaynak --exclude=./target --exclude=./cikti --exclude=./masaustu/node_modules \
        --exclude=./masaustu/src-tauri/target --exclude=./masaustu/dist -cf - . | tar -C /derle -xf -
      CIKTI=/cikti bash /derle/masaustu/arac/linux-paketle.sh
      if [ "$HOST_UID" != 0 ]; then chown -R "$HOST_UID:$HOST_GID" /cikti; fi
    '
}

case "${1:-}" in
  --konteyner) konteyner ;;
  "") derle ;;
  *) echo "kullanım: $0 [--konteyner]" >&2; exit 2 ;;
esac

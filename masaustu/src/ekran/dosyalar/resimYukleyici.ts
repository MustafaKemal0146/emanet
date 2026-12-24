// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only
// Küçük resim deposu. Resimleri Rust küçültür, video karesi web görünümünde alınır. Sonuçlar
// yalnız bellekte, sınırlı bir önbellekte durur; kasa kilitlenince adreslerin tümü geri bırakılır.

import { api, hataYap } from "../../api";
import { CINS } from "../../bicim";
import type { Kalem } from "./dizin";
import { videoKaresi } from "./medya";
import { IsKuyrugu, SinirliOnbellek } from "./onbellek";

export const EN_BUYUK_KENAR = 512;

const onbellek = new SinirliOnbellek(600, 64 * 1048576, (a) => URL.revokeObjectURL(a));
const resimler = new IsKuyrugu(3);
const videolar = new IsKuyrugu(1);
let donem = new AbortController();

export function kucukResimOlur(k: Kalem): boolean {
  const c = CINS[k.tur];
  return !k.klasor && k.boyut > 0 && (c === "resim" || c === "video");
}

/** Ekran yoğunluğuna uyan, az sayıda basamağa yuvarlanmış kenar; önbellek boşuna bölünmez. */
export function kenarSec(css: number, yogunluk: number): number {
  const g = css * yogunluk;
  return g <= 128 ? 128 : g <= 256 ? 256 : EN_BUYUK_KENAR;
}

function anahtar(k: Kalem, kenar: number): string {
  return kenar + "|" + k.tarih + "|" + k.boyut + "|" + k.yol;
}

/** Hazırsa adres, küçük resmi yoksa null, henüz bilinmiyorsa undefined. */
export function hazirKucukResim(k: Kalem, kenar: number): string | null | undefined {
  return onbellek.al(anahtar(k, kenar))?.adres;
}

/** Küçük resmi sıraya koyar; `isaret` iptal edilirse başlamamış iş düşer. */
export function kucukResimIste(k: Kalem, kenar: number, isaret: AbortSignal, bitti: (adres: string | null) => void): void {
  const bu = donem.signal;
  const video = CINS[k.tur] === "video";
  (video ? videolar : resimler).ekle(async () => {
    const a = anahtar(k, kenar);
    const var_ = onbellek.al(a);
    if (var_) { bitti(var_.adres); return; }
    let blob: Blob | null = null;
    try {
      blob = video ? await videoKaresi(k.yol, kenar, AbortSignal.any ? AbortSignal.any([bu, isaret]) : bu) : new Blob([await api.kucukResim(k.yol, kenar)]);
    } catch (e) {
      // Yalnız kalıcı nedenler hatırlanır; geçici hata sonraki görünüşte yeniden denenir.
      if (hataYap(e).kod !== "desteklenmiyor") return;
    }
    if (bu.aborted || (video && !blob && isaret.aborted)) return; // kasa bu arada kilitlendi ya da vazgeçildi
    const adres = blob ? URL.createObjectURL(blob) : null;
    onbellek.koy(a, { adres, bayt: blob?.size ?? 0 });
    bitti(adres);
  }, isaret);
}

/** Kilitlenince: süren işler geçersiz, sıradakiler iptal, adresler bırakılır. */
export function kucukResimleriBirak(): void {
  donem.abort();
  donem = new AbortController();
  resimler.bosalt();
  videolar.bosalt();
  onbellek.bosalt();
}

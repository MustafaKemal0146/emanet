// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only
// Liste ve ızgaranın geometrisi (saf). Yalnız görünen satırların çizilmesi, ok tuşlarının iki
// boyutlu hareketi ve dikdörtgen seçim aynı hesaptan çıkar; hiçbiri DOM ölçümü istemez.

import type { OkTusu } from "./gezinme";

export interface Yerlesim {
  adet: number;
  sutun: number;
  /** Öğe kutusu. */
  en: number;
  boy: number;
  /** Öğeler arasındaki boşluk ve içeriğin kenar payı. */
  bosluk: number;
  kenar: number;
}
export interface Kutu { x: number; y: number; en: number; boy: number }

export const SATIR_BOYU = 45;
/** Izgarada küçük resmin altındaki ad ve boyut satırları. */
export const KART_ALTI = 56;

export function listeYerlesimi(genislik: number, adet: number): Yerlesim {
  return { adet, sutun: 1, en: genislik, boy: SATIR_BOYU, bosluk: 0, kenar: 0 };
}

export function izgaraYerlesimi(genislik: number, adet: number, resim: number): Yerlesim {
  const kenar = 14, bosluk = 10, enAz = resim + 20;
  const ic = Math.max(genislik - 2 * kenar, enAz);
  const sutun = Math.max(1, Math.floor((ic + bosluk) / (enAz + bosluk)));
  return { adet, sutun, en: Math.floor((ic - bosluk * (sutun - 1)) / sutun), boy: resim + KART_ALTI, bosluk, kenar };
}

export function satirSayisi(y: Yerlesim): number { return Math.ceil(y.adet / y.sutun); }

export function icerikBoyu(y: Yerlesim): number {
  const s = satirSayisi(y);
  return s ? 2 * y.kenar + s * y.boy + (s - 1) * y.bosluk : 0;
}

export function ogeKutusu(y: Yerlesim, i: number): Kutu {
  const satir = Math.floor(i / y.sutun), sutun = i % y.sutun;
  return { x: y.kenar + sutun * (y.en + y.bosluk), y: y.kenar + satir * (y.boy + y.bosluk), en: y.en, boy: y.boy };
}

/** Çizilecek öğeler [bas, son); `fazla` ekranın üstünde ve altında hazır tutulan satır sayısı. */
export function gorunenAralik(y: Yerlesim, kaydirma: number, pencere: number, fazla: number): [number, number] {
  const adim = y.boy + y.bosluk;
  const ilk = Math.max(0, Math.floor((kaydirma - y.kenar) / adim) - fazla);
  const son = Math.ceil((kaydirma + pencere - y.kenar) / adim) + fazla;
  return [Math.min(ilk * y.sutun, y.adet), Math.min(Math.max(son, 0) * y.sutun, y.adet)];
}

/** Dikdörtgene değen öğeler; binlerce öğede bile yalnız değen satırlar gezilir. */
export function dikdortgendekiler(y: Yerlesim, d: Kutu): number[] {
  const cikti: number[] = [];
  const adim = y.boy + y.bosluk;
  const ilk = Math.max(0, Math.floor((d.y - y.kenar) / adim));
  const son = Math.min(satirSayisi(y) - 1, Math.floor((d.y + d.boy - y.kenar) / adim));
  for (let s = ilk; s <= son; s++) {
    for (let c = 0; c < y.sutun; c++) {
      const i = s * y.sutun + c;
      if (i >= y.adet) break;
      const k = ogeKutusu(y, i);
      if (k.x < d.x + d.en && k.x + k.en > d.x && k.y < d.y + d.boy && k.y + k.boy > d.y) cikti.push(i);
    }
  }
  return cikti;
}

/** Ok tuşunun götürdüğü öğe. İmleç yoksa ilk (End'de son) öğe. */
export function okHedefi(y: Yerlesim, i: number, tus: OkTusu, sayfaSatiri: number): number {
  const son = y.adet - 1;
  if (son < 0) return -1;
  if (i < 0) return tus === "End" ? son : 0;
  const asagi = (adim: number): number => {
    const h = i + adim * y.sutun;
    if (h <= son) return h;
    // Son satır eksikse altında öğe olmayan sütundan son öğeye iner; zaten son satırdaysa kalır.
    return Math.floor(i / y.sutun) < Math.floor(son / y.sutun) ? son : i;
  };
  const yukari = (adim: number): number => {
    const satir = Math.max(0, Math.floor(i / y.sutun) - adim);
    return satir * y.sutun + (i % y.sutun);
  };
  switch (tus) {
    case "ArrowLeft": return y.sutun === 1 ? i : Math.max(0, i - 1);
    case "ArrowRight": return y.sutun === 1 ? i : Math.min(son, i + 1);
    case "ArrowUp": return yukari(1);
    case "ArrowDown": return asagi(1);
    case "PageUp": return yukari(Math.max(1, sayfaSatiri));
    case "PageDown": return asagi(Math.max(1, sayfaSatiri));
    case "Home": return 0;
    case "End": return son;
  }
}

/** Öğeyi görünür yapan en küçük kaydırma. */
export function gorunurKaydirma(y: Yerlesim, i: number, kaydirma: number, pencere: number): number {
  if (i < 0 || i >= y.adet) return kaydirma;
  const k = ogeKutusu(y, i);
  const pay = y.kenar;
  if (k.y - pay < kaydirma) return Math.max(0, k.y - pay);
  if (k.y + k.boy + pay > kaydirma + pencere) return k.y + k.boy + pay - pencere;
  return kaydirma;
}

export function kutuYap(x1: number, y1: number, x2: number, y2: number): Kutu {
  return { x: Math.min(x1, x2), y: Math.min(y1, y2), en: Math.abs(x2 - x1), boy: Math.abs(y2 - y1) };
}

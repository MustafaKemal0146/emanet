// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only
// Seçim modeli (saf). İmleç klavyenin bulunduğu öğe, çapa Shift ile seçilen aralığın sabit ucudur.

export interface Secim {
  readonly secili: ReadonlySet<string>;
  readonly imlec: string | null;
  readonly capa: string | null;
}

export const BOS_SECIM: Secim = { secili: new Set(), imlec: null, capa: null };

export function tekSec(yol: string): Secim {
  return { secili: new Set([yol]), imlec: yol, capa: yol };
}

/** Ctrl+tık: öğeyi seçime ekler ya da çıkarır. */
export function degistir(s: Secim, yol: string): Secim {
  const y = new Set(s.secili);
  if (!y.delete(yol)) y.add(yol);
  return { secili: y, imlec: yol, capa: yol };
}

/** Shift+tık: çapadan hedefe kadar. `ekle` (Ctrl+Shift) eski seçimi korur. */
export function aralik(s: Secim, sira: readonly string[], hedef: string, ekle = false): Secim {
  const h = sira.indexOf(hedef);
  if (h < 0) return s;
  const c = s.capa === null ? -1 : sira.indexOf(s.capa);
  const bas = c < 0 ? h : c;
  const y = new Set(ekle ? s.secili : undefined);
  for (let i = Math.min(bas, h); i <= Math.max(bas, h); i++) y.add(sira[i]);
  return { secili: y, imlec: hedef, capa: sira[bas] };
}

export function hepsi(s: Secim, sira: readonly string[]): Secim {
  return { secili: new Set(sira), imlec: s.imlec ?? sira[0] ?? null, capa: s.capa ?? sira[0] ?? null };
}

/** Seçimi bırakır; imleç yerinde kalır ki ok tuşları kaldığı yerden sürsün. */
export function temizle(s: Secim): Secim {
  return s.secili.size ? { secili: new Set(), imlec: s.imlec, capa: s.imlec } : s;
}

/** Ok tuşu: düz ok taşır ve seçer, Shift aralığı büyütür, Ctrl yalnız imleci taşır. */
export function okla(s: Secim, sira: readonly string[], hedef: number, shift: boolean, ctrl: boolean): Secim {
  const yol = sira[hedef];
  if (yol === undefined) return s;
  if (shift) return aralik(s, sira, yol, ctrl);
  if (ctrl) return { ...s, imlec: yol };
  return tekSec(yol);
}

/** Dikdörtgen seçim: `taban` Ctrl ile başlanmışsa önceki seçimdir ve dokunulan öğeler onda ters döner. */
export function dikdortgen(taban: ReadonlySet<string>, sira: readonly string[], dokunulan: readonly number[]): Secim {
  const y = new Set(taban);
  for (const i of dokunulan) {
    const yol = sira[i];
    if (taban.has(yol)) y.delete(yol); else y.add(yol);
  }
  const son = dokunulan.length ? sira[dokunulan[dokunulan.length - 1]] : null;
  return { secili: y, imlec: son, capa: dokunulan.length ? sira[dokunulan[0]] : null };
}

/** Liste değişince artık görünmeyen öğeleri seçimden düşürür; değişiklik yoksa aynı nesne döner. */
export function uzlastir(s: Secim, sira: readonly string[]): Secim {
  if (!s.secili.size && s.imlec === null && s.capa === null) return s;
  const var_ = new Set(sira);
  const secili = [...s.secili].filter((x) => var_.has(x));
  const imlec = s.imlec !== null && var_.has(s.imlec) ? s.imlec : null;
  const capa = s.capa !== null && var_.has(s.capa) ? s.capa : null;
  if (secili.length === s.secili.size && imlec === s.imlec && capa === s.capa) return s;
  return { secili: new Set(secili), imlec, capa };
}

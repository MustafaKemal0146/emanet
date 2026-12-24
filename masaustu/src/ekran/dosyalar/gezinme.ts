// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only
// Gezinme geçmişi ve klavye kısayolları (saf).

import { ust } from "../../bicim";

export interface Gecmis { readonly liste: readonly string[]; readonly konum: number }

export const ILK_GECMIS: Gecmis = { liste: ["/"], konum: 0 };
const EN_COK = 100;

export function simdiki(g: Gecmis): string { return g.liste[g.konum]; }
export function geriVar(g: Gecmis): boolean { return g.konum > 0; }
export function ileriVar(g: Gecmis): boolean { return g.konum < g.liste.length - 1; }

/** Klasöre gider; ilerideki kayıtlar düşer. */
export function git(g: Gecmis, yol: string): Gecmis {
  if (simdiki(g) === yol) return g;
  const liste = [...g.liste.slice(0, g.konum + 1), yol].slice(-EN_COK);
  return { liste, konum: liste.length - 1 };
}
export function geri(g: Gecmis): Gecmis { return geriVar(g) ? { ...g, konum: g.konum - 1 } : g; }
export function ileri(g: Gecmis): Gecmis { return ileriVar(g) ? { ...g, konum: g.konum + 1 } : g; }

/** Silinen ya da taşınan klasörleri var olan en yakın üst klasöre indirger, ardışık tekrarları atar. */
export function gecmisiOnar(g: Gecmis, enYakin: (yol: string) => string): Gecmis {
  const liste: string[] = [];
  let konum = 0, degisti = false;
  g.liste.forEach((y, i) => {
    const v = enYakin(y);
    if (v !== y) degisti = true;
    if (liste[liste.length - 1] !== v) liste.push(v); else degisti = true;
    if (i === g.konum) konum = liste.length - 1;
  });
  return degisti ? { liste, konum } : g;
}

/** Üst klasöre çıkınca seçilecek öğe: gelinen klasör. */
export function gelinenKlasor(eski: string, yeni: string): string | null {
  const on = yeni === "/" ? "/" : yeni + "/";
  if (eski === yeni || !eski.startsWith(on)) return null;
  return on + eski.slice(on.length).split("/")[0];
}

export function ustKlasor(yol: string): string | null { return yol === "/" ? null : ust(yol); }

export type OkTusu = "ArrowUp" | "ArrowDown" | "ArrowLeft" | "ArrowRight" | "Home" | "End" | "PageUp" | "PageDown";
const OKLAR = new Set<string>(["ArrowUp", "ArrowDown", "ArrowLeft", "ArrowRight", "Home", "End", "PageUp", "PageDown"]);

export type Komut =
  | { tur: "ok"; tus: OkTusu; shift: boolean; ctrl: boolean }
  | { tur: "ac" | "adlandir" | "cop" | "kaliciSil" | "hepsi" | "ust" | "geri" | "ileri" | "temizle" | "imleciSec" | "ara" | "yeniKlasor" };

export interface Tus { key: string; ctrlKey: boolean; shiftKey: boolean; altKey: boolean; metaKey: boolean }
export interface TusBaglami {
  /** Odak bir metin kutusunda, seçim listesinde ya da kaydırıcıda. */
  yaziyor: boolean;
  /** Açık bir pencere ya da menü var. */
  pencere: boolean;
  /** Odak listede ya da hiçbir yerde; değilse Enter, boşluk ve oklar odaktaki düğmenindir. */
  listede: boolean;
}

/** Tuş vuruşunu dosya ekranı komutuna çevirir; ekranı ilgilendirmiyorsa null. */
export function kisayol(t: Tus, b: TusBaglami): Komut | null {
  if (b.yaziyor || b.pencere) return null;
  const ctrl = t.ctrlKey || t.metaKey;
  const harf = t.key.length === 1 ? t.key.toLowerCase() : t.key;
  if (t.altKey) {
    if (ctrl || t.shiftKey) return null;
    if (t.key === "ArrowLeft") return { tur: "geri" };
    if (t.key === "ArrowRight") return { tur: "ileri" };
    if (t.key === "ArrowUp") return { tur: "ust" };
    return null;
  }
  if (OKLAR.has(t.key)) return b.listede ? { tur: "ok", tus: t.key as OkTusu, shift: t.shiftKey, ctrl } : null;
  if (ctrl) {
    if (harf === "a" && !t.shiftKey) return { tur: "hepsi" };
    if (harf === "f" && !t.shiftKey) return { tur: "ara" };
    if (harf === "n" && t.shiftKey) return { tur: "yeniKlasor" };
    if (harf === " " && b.listede) return { tur: "imleciSec" };
    return null;
  }
  switch (t.key) {
    case "Enter": return b.listede && !t.shiftKey ? { tur: "ac" } : null;
    case " ": return b.listede ? { tur: "imleciSec" } : null;
    case "F2": return { tur: "adlandir" };
    case "Delete": return { tur: t.shiftKey ? "kaliciSil" : "cop" };
    case "Backspace": return { tur: "ust" };
    case "BrowserBack": return { tur: "geri" };
    case "BrowserForward": return { tur: "ileri" };
    case "Escape": return { tur: "temizle" };
    default: return null;
  }
}

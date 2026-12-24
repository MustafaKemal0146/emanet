// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only
// Kasa ağacının dizini. Rust'tan gelen düz liste bir kez taranır; çocuk listeleri, klasör
// toplamları ve ağaç sırası hazır tutulur. Böylece binlerce öğede satır başına tarama yapılmaz.

import type { Oge } from "../../api";
import { CINS, kucuk, TUR, turu, ust } from "../../bicim";

export interface Kalem {
  yol: string;
  ad: string;
  /** Uzantıdan bulunan tür anahtarı; klasörde "klasor". */
  tur: string;
  klasor: boolean;
  boyut: number;
  tarih: number;
  ust: string;
}
export interface AgacDugumu { yol: string; ad: string; derinlik: number; adet: number }
export interface Toplam { boyut: number; dosya: number }
export type SiralamaAlani = "ad" | "tarih" | "boyut" | "tur";
export interface Siralama { alan: SiralamaAlani; azalan: boolean }
export type Suzgec = "hepsi" | "belge" | "resim" | "medya" | "diger";

/** Türkçe ve doğal sıra: "Resim 2", "Resim 10"dan önce gelir. */
const HARMAN = new Intl.Collator("tr", { numeric: true });
export const adSirasi = (a: string, b: string): number => HARMAN.compare(a, b);

const BOS: readonly Kalem[] = [];

export class KasaDizini {
  readonly kalemler: Kalem[];
  readonly dosyalar: Kalem[];
  readonly klasorler: Kalem[];
  readonly agac: AgacDugumu[];
  readonly cinsler = new Map<string, Toplam>();
  private readonly harita = new Map<string, Kalem>();
  private readonly cocuk = new Map<string, Kalem[]>();
  private readonly toplamlar = new Map<string, Toplam>();

  constructor(ogeler: readonly Oge[]) {
    this.kalemler = ogeler.map((o) => ({
      yol: o.yol, ad: o.ad, tur: o.klasor ? "klasor" : turu(o.ad), klasor: o.klasor, boyut: o.boyut, tarih: o.degistirilme, ust: ust(o.yol),
    }));
    this.dosyalar = this.kalemler.filter((k) => !k.klasor);
    this.klasorler = this.kalemler.filter((k) => k.klasor);
    for (const k of this.kalemler) {
      this.harita.set(k.yol, k);
      const kardes = this.cocuk.get(k.ust);
      if (kardes) kardes.push(k); else this.cocuk.set(k.ust, [k]);
    }
    for (const d of this.dosyalar) {
      topla(this.cinsler, CINS[d.tur] || "diger", d.boyut);
      for (let y = d.ust; ; y = ust(y)) {
        topla(this.toplamlar, y, d.boyut);
        if (y === "/") break;
      }
    }
    this.agac = this.agaciKur();
  }

  private agaciKur(): AgacDugumu[] {
    const cikti: AgacDugumu[] = [];
    const yigin: AgacDugumu[] = [{ yol: "/", ad: "Kasa", derinlik: 0, adet: this.adet("/") }];
    while (yigin.length) {
      const d = yigin.pop()!;
      cikti.push(d);
      const alt = this.cocuklar(d.yol).filter((k) => k.klasor).sort((a, b) => adSirasi(b.ad, a.ad));
      for (const k of alt) yigin.push({ yol: k.yol, ad: k.ad, derinlik: d.derinlik + 1, adet: this.adet(k.yol) });
    }
    return cikti;
  }

  bul(yol: string): Kalem | undefined { return this.harita.get(yol); }
  klasorVar(yol: string): boolean { return yol === "/" || !!this.harita.get(yol)?.klasor; }
  cocuklar(yol: string): readonly Kalem[] { return this.cocuk.get(yol) ?? BOS; }
  adet(yol: string): number { return this.cocuklar(yol).length; }
  /** Klasörün bütün alt klasörleriyle toplamı. */
  toplam(yol: string): Toplam { return this.toplamlar.get(yol) ?? { boyut: 0, dosya: 0 }; }
  boyutu(k: Kalem): number { return k.klasor ? this.toplam(k.yol).boyut : k.boyut; }

  /** Klasör silinmiş ya da taşınmışsa hâlâ var olan en yakın üst klasör. */
  enYakin(yol: string): string {
    let y = yol;
    while (!this.klasorVar(y)) y = ust(y);
    return y;
  }

  /** Ekranda gösterilecek öğeler: klasör içeriği ya da bütün kasada arama. */
  listele(klasor: string, arama: string, suzgec: Suzgec, s: Siralama): Kalem[] {
    const q = kucuk(arama.trim());
    let l: readonly Kalem[] = q ? this.kalemler.filter((k) => kucuk(k.ad).includes(q)) : this.cocuklar(klasor);
    if (suzgec !== "hepsi") l = l.filter((k) => !k.klasor && suzgecte(k.tur, suzgec));
    return this.sirala(l, s);
  }

  /** Klasörler her zaman önce; eşitlikte ada göre. */
  sirala(l: readonly Kalem[], s: Siralama): Kalem[] {
    const yon = s.azalan ? -1 : 1;
    return l.slice().sort((a, b) => {
      if (a.klasor !== b.klasor) return a.klasor ? -1 : 1;
      let f = 0;
      if (s.alan === "tarih") f = a.tarih - b.tarih;
      else if (s.alan === "boyut") f = this.boyutu(a) - this.boyutu(b);
      else if (s.alan === "tur") f = adSirasi(TUR[a.tur] || "", TUR[b.tur] || "");
      return f ? f * yon : adSirasi(a.ad, b.ad) * (s.alan === "ad" ? yon : 1);
    });
  }

  /** Seçimin toplam boyutu ve içindeki dosya sayısı. */
  secimToplami(kalemler: readonly Kalem[]): Toplam {
    const t = { boyut: 0, dosya: 0 };
    for (const k of kalemler) {
      const a = k.klasor ? this.toplam(k.yol) : { boyut: k.boyut, dosya: 1 };
      t.boyut += a.boyut; t.dosya += a.dosya;
    }
    return t;
  }
}

function topla(m: Map<string, Toplam>, anahtar: string, boyut: number): void {
  const t = m.get(anahtar);
  if (t) { t.boyut += boyut; t.dosya += 1; } else m.set(anahtar, { boyut, dosya: 1 });
}

function suzgecte(tur: string, s: Suzgec): boolean {
  const c = CINS[tur] || "diger";
  if (s === "medya") return c === "video" || c === "ses";
  if (s === "diger") return c === "arsiv" || c === "diger";
  return c === s;
}

/** Yeni sıralama alanı; aynı alan yeniden seçilirse yön döner. Tarih ve boyut büyükten başlar. */
export function siralamaSec(s: Siralama, alan: SiralamaAlani): Siralama {
  if (s.alan === alan) return { alan, azalan: !s.azalan };
  return { alan, azalan: alan === "tarih" || alan === "boyut" };
}

export function gorunenAd(k: Kalem, uzanti: boolean): string {
  if (k.klasor || uzanti) return k.ad;
  return uzantisiz(k.ad);
}

export function uzantisiz(ad: string): string {
  const i = ad.lastIndexOf(".");
  return i > 0 ? ad.slice(0, i) : ad;
}

export function klasorAdi(yol: string): string {
  return yol === "/" ? "Kasa" : yol.slice(yol.lastIndexOf("/") + 1);
}

/** "/a/b" → "Kasa / a / b". */
export function konumMetni(yol: string): string {
  return yol === "/" ? "Kasa" : "Kasa / " + yol.slice(1).split("/").join(" / ");
}

/** Yol çubuğu parçaları. */
export function kirintilar(yol: string): { ad: string; yol: string }[] {
  const p = yol === "/" ? [] : yol.slice(1).split("/");
  return [{ ad: "Kasa", yol: "/" }, ...p.map((ad, i) => ({ ad, yol: "/" + p.slice(0, i + 1).join("/") }))];
}

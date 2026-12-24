// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only
// Toplu işlemlerin kuralları (saf): nereye taşınabilir, kısmi sonuç nasıl anlatılır, eklemede
// çakışan dosyalar yeniden nasıl istenir, silinen öğeler çöpte nasıl bulunur.

import type { CopOgesi, KismiSonuc } from "../../api";
import { ust } from "../../bicim";

/** Hedefe gerçekten taşınacak yollar. Klasör kendi içine taşınamaz; o durumda liste boş döner. */
export function tasinacaklar(yollar: readonly string[], hedef: string): string[] {
  if (yollar.some((y) => hedef === y || hedef.startsWith(y + "/"))) return [];
  return yollar.filter((y) => ust(y) !== hedef);
}

/** Aramada hem klasör hem içindeki dosya seçilebilir; işlem yalnız en üstteki yollara uygulanır. */
export function enUsttekiler(yollar: readonly string[]): string[] {
  const kume = new Set(yollar);
  return yollar.filter((y) => {
    for (let u = ust(y); u !== "/"; u = ust(u)) if (kume.has(u)) return false;
    return true;
  });
}

/** "3 öğe taşındı. 1 öğe taşınamadı: rapor.pdf (Bu adda bir öğe zaten var.)" */
export function kismiIleti(s: Pick<KismiSonuc, "hatali"> & { tamam: readonly unknown[] }, oldu: string, olmadi: string): string {
  const p: string[] = [];
  if (s.tamam.length) p.push(s.tamam.length + " öğe " + oldu + ".");
  if (s.hatali.length) {
    const [yol, neden] = s.hatali[0];
    const ad = yol.slice(yol.lastIndexOf("/") + 1);
    p.push(s.hatali.length + " öğe " + olmadi + ": " + ad + " (" + neden + ")" + (s.hatali.length > 1 ? " ve " + (s.hatali.length - 1) + " öğe daha" : ""));
  }
  return p.join(" ") || "Değişiklik yapılmadı.";
}

export interface EklemeGrubu { hedef: string; kaynaklar: string[] }

/**
 * Atlanan kasa yollarını kaynak dosyalarına geri eşler. Çakışma sorusundan sonra yalnız bu dosyalar
 * yeniden istenir; ilk denemede eklenenler ikinci kez eklenmez.
 */
export function cakisanKaynaklar(hedef: string, kaynaklar: readonly string[], atlanan: readonly string[]): EklemeGrubu[] {
  const on = hedef === "/" ? "/" : hedef + "/";
  const kok = kaynaklar.map((k) => {
    const temiz = k.replace(/[\\/]+$/, "");
    const ad = temiz.split(/[\\/]/).pop() ?? "";
    return { yol: temiz, ayir: temiz.includes("\\") ? "\\" : "/", kasa: (on + ad).normalize("NFC") };
  });
  const sayim = new Map<string, number>();
  for (const a of atlanan) sayim.set(a, (sayim.get(a) ?? 0) + 1);
  const gruplar = new Map<string, string[]>();
  for (const [yol, kac] of sayim) {
    const y = yol.normalize("NFC");
    const adaylar = kok.filter((k) => y === k.kasa || y.startsWith(k.kasa + "/"));
    // Aynı adlı birkaç kaynak seçildiyse ilki eklenmiş, sonrakiler atlanmıştır.
    for (const k of adaylar.slice(-kac)) {
      const kaynak = k.yol + y.slice(k.kasa.length).split("/").join(k.ayir);
      const u = ust(yol);
      const g = gruplar.get(u);
      if (g) g.push(kaynak); else gruplar.set(u, [kaynak]);
    }
  }
  return [...gruplar].map(([h, k]) => ({ hedef: h, kaynaklar: k }));
}

/** Az önce çöpe atılan yolların çöpteki kimlikleri; aynı yol birkaç kez silinmişse en yenisi. */
export function coptekiKimlikler(liste: readonly CopOgesi[], yollar: readonly string[]): string[] {
  const enYeni = new Map<string, CopOgesi>();
  for (const c of liste) {
    const o = enYeni.get(c.eski_yol);
    if (!o || c.silinme >= o.silinme) enYeni.set(c.eski_yol, c);
  }
  return yollar.map((y) => enYeni.get(y)?.id).filter((x): x is string => x !== undefined);
}

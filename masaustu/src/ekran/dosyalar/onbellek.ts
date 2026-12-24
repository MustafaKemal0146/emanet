// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only
// Küçük resimlerin iki yapı taşı: sınırlı eşzamanlı iş kuyruğu ve bellek sınırlı önbellek (saf).

/** En çok `sinir` işi birlikte yürütür. Başlamamış iş, işareti iptal edilince sıradan düşer. */
export class IsKuyrugu {
  private bekleyen: { is: () => Promise<void>; isaret: AbortSignal }[] = [];
  private suren = 0;

  constructor(private readonly sinir: number) {}

  ekle(is: () => Promise<void>, isaret: AbortSignal): void {
    if (isaret.aborted) return;
    this.bekleyen.push({ is, isaret });
    this.yurut();
  }

  bosalt(): void { this.bekleyen = []; }

  private yurut(): void {
    while (this.suren < this.sinir) {
      const s = this.bekleyen.shift();
      if (!s) return;
      if (s.isaret.aborted) continue;
      this.suren++;
      void s.is().catch(() => undefined).finally(() => { this.suren--; this.yurut(); });
    }
  }
}

export interface Onbellekte { adres: string | null; bayt: number }

/** En son kullanılanları tutar; sınır aşılınca en eskiyi `birak` ile geri verir. */
export class SinirliOnbellek {
  private readonly m = new Map<string, Onbellekte>();
  private bayt = 0;

  constructor(private readonly enCokAdet: number, private readonly enCokBayt: number, private readonly birak: (adres: string) => void) {}

  get adet(): number { return this.m.size; }

  /** Yoksa undefined; `adres: null` o dosyanın küçük resmi olmadığını söyler. */
  al(anahtar: string): Onbellekte | undefined {
    const o = this.m.get(anahtar);
    if (o) { this.m.delete(anahtar); this.m.set(anahtar, o); }
    return o;
  }

  koy(anahtar: string, o: Onbellekte): void {
    this.cikar(anahtar);
    this.m.set(anahtar, o);
    this.bayt += o.bayt;
    for (const k of this.m.keys()) {
      if ((this.m.size <= this.enCokAdet && this.bayt <= this.enCokBayt) || k === anahtar) break;
      this.cikar(k);
    }
  }

  bosalt(): void { for (const k of [...this.m.keys()]) this.cikar(k); }

  private cikar(anahtar: string): void {
    const o = this.m.get(anahtar);
    if (!o) return;
    this.m.delete(anahtar);
    this.bayt -= o.bayt;
    if (o.adres) this.birak(o.adres);
  }
}

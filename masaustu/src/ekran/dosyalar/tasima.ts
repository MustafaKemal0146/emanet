// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only
// Öğeleri sürükleyerek taşıma. Pencerede dosya bırakma açık olduğundan (dragDropEnabled) HTML5
// sürükleme Windows'ta çalışmaz; bu yüzden işaretçi olayları kullanılır. Bırakılabilen yerler
// `data-birak="/klasor"`, kendiliğinden kayan kutular `data-kaydir` taşır. Her piksel hareketinde
// React yeniden çizilmesin diye etiket ve vurgu doğrudan DOM'da tutulur.

const ESIK = 6;
const KENAR = 36;

interface Tasima {
  /** Sürükleme başlayınca bir kez çağrılır; taşınacak yolları ve etiketi verir. */
  yollar: () => { yollar: string[]; etiket: string };
  gecerli: (yollar: string[], hedef: string) => boolean;
  birak: (yollar: string[], hedef: string) => void;
  /** Eşik aşılmadan bırakılırsa (düz tıklama). */
  tik?: () => void;
}

/** Kutunun kenarına yaklaşınca kaydırma hızı (piksel/kare). */
export function kenarHizi(konum: number, bas: number, son: number): number {
  if (konum < bas + KENAR) return -Math.ceil((bas + KENAR - konum) / 3);
  if (konum > son - KENAR) return Math.ceil((konum - son + KENAR) / 3);
  return 0;
}

/** Basılı işaretçiyi bırakılana dek izler; `bitir(true)` iptal demektir. */
export function isaretciIzle(hareket: (e: PointerEvent) => void, bitir: (iptal: boolean) => void): void {
  const son = (iptal: boolean) => {
    window.removeEventListener("pointermove", hareket);
    window.removeEventListener("pointerup", birak);
    window.removeEventListener("pointercancel", vazgec);
    window.removeEventListener("blur", vazgec);
    window.removeEventListener("keydown", tus, true);
    bitir(iptal);
  };
  const birak = () => son(false);
  const vazgec = () => son(true);
  const tus = (e: KeyboardEvent) => {
    if (e.key === "Escape") { e.preventDefault(); e.stopPropagation(); son(true); }
  };
  window.addEventListener("pointermove", hareket);
  window.addEventListener("pointerup", birak);
  window.addEventListener("pointercancel", vazgec);
  window.addEventListener("blur", vazgec);
  window.addEventListener("keydown", tus, true);
}

export function tasimaBaslat(bas: { clientX: number; clientY: number }, t: Tasima): void {
  let etiket: HTMLElement | null = null;
  let yollar: string[] = [];
  let hedefEl: HTMLElement | null = null;
  let x = bas.clientX, y = bas.clientY, kare = 0;

  const vurgula = (el: HTMLElement | null) => {
    if (el === hedefEl) return;
    if (hedefEl) delete hedefEl.dataset.hedef;
    hedefEl = el;
    if (el) el.dataset.hedef = "1";
    etiket?.classList.toggle("olur", !!el);
  };
  const bul = () => {
    const el = document.elementFromPoint(x, y)?.closest<HTMLElement>("[data-birak]") ?? null;
    vurgula(el && t.gecerli(yollar, el.dataset.birak!) ? el : null);
  };
  const dongu = () => {
    const k = document.elementFromPoint(x, y)?.closest<HTMLElement>("[data-kaydir]");
    if (k) {
      const r = k.getBoundingClientRect();
      const h = kenarHizi(y, r.top, r.bottom);
      if (h) { k.scrollTop += h; bul(); }
    }
    kare = requestAnimationFrame(dongu);
  };

  isaretciIzle((e) => {
    x = e.clientX; y = e.clientY;
    if (!etiket) {
      if (Math.hypot(x - bas.clientX, y - bas.clientY) < ESIK) return;
      const s = t.yollar();
      yollar = s.yollar;
      etiket = document.createElement("div");
      etiket.className = "tasimaEtiketi";
      etiket.textContent = s.etiket;
      document.body.append(etiket);
      document.body.classList.add("tasiniyor");
      kare = requestAnimationFrame(dongu);
    }
    etiket.style.transform = `translate(${x + 14}px, ${y + 12}px)`;
    bul();
  }, (iptal) => {
    cancelAnimationFrame(kare);
    const hedef = hedefEl?.isConnected ? hedefEl.dataset.birak : undefined;
    const suruklendi = !!etiket;
    vurgula(null);
    etiket?.remove();
    document.body.classList.remove("tasiniyor");
    if (iptal) return;
    if (!suruklendi) t.tik?.();
    else if (hedef !== undefined) t.birak(yollar, hedef);
  });
}

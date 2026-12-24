// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only
// Video ve ses kaynağı. Önce özel protokol denenir: Rust istenen aralığı çözer, dosyanın tamamı
// belleğe alınmaz. Web görünümü medyayı özel protokolden oynatamıyorsa (bazı WebKitGTK sürümleri)
// dosya parça parça okunup bellekte Blob yapılır. İki yolda da diske bir şey yazılmaz.

import { api, type AcikMedya } from "../../api";

export type Yol = "protokol" | "blob";
export type ProtokolDurumu = "bilinmiyor" | "calisiyor" | "calismiyor";

/** Blob yedeğinde belleğe alınacak en büyük dosya. */
export const BLOB_SINIRI = 512 * 1048576;
const PARCA = 4 * 1048576;

/** Oturumda bir kez öğrenilir; sonraki dosyalar doğru yoldan başlar. */
let durum: ProtokolDurumu = "bilinmiyor";
export function protokolDurumu(): ProtokolDurumu { return durum; }
export function protokolBildir(d: ProtokolDurumu): void { durum = d; }

export type Sonraki = "blob" | "codec" | "buyuk";

/** Oynatma hatasından sonra ne yapılacağı (saf). */
export function hataSonrasi(yol: Yol, d: ProtokolDurumu, taniniyor: boolean, boyut: number, sinir = BLOB_SINIRI): Sonraki {
  // Protokol bu oturumda çalıştıysa ya da veri zaten bellekteyse sorun dosyanın biçimindedir.
  if (yol === "blob" || d === "calisiyor" || !taniniyor) return "codec";
  return boyut > sinir ? "buyuk" : "blob";
}

/** Açık medyayı 4 MiB'lık parçalarla okur. İptal edilirse null döner. */
export async function blobOku(m: AcikMedya, isaret: AbortSignal, ilerleme?: (oran: number) => void): Promise<Blob | null> {
  const parcalar: Blob[] = [];
  for (let bas = 0; bas < m.boyut;) {
    if (isaret.aborted) return null;
    const veri = new Uint8Array(await api.medyaOku(m.jeton, bas, Math.min(PARCA, m.boyut - bas)));
    if (!veri.length) throw { kod: "kisa", mesaj: "Dosyanın sonu okunamadı." };
    parcalar.push(new Blob([veri]));
    bas += veri.length;
    veri.fill(0);
    ilerleme?.(bas / m.boyut);
  }
  return isaret.aborted ? null : new Blob(parcalar, { type: m.mime });
}

/** Oynatıcıyı durdurur ve çözülmüş veriyi bırakmasını sağlar. */
export function medyayiBirak(el: HTMLMediaElement): void {
  el.pause();
  el.removeAttribute("src");
  el.load();
}

/** Videonun başından bir kare, JPEG olarak. Oynatılamıyorsa null. */
export async function videoKaresi(yol: string, kenar: number, isaret: AbortSignal): Promise<Blob | null> {
  const KARE_SINIRI = 64 * 1048576;
  const m = await api.medyaAc(yol);
  try {
    if (durum !== "calismiyor") {
      const k = await kareAl(api.medyaAdresi(m.jeton), kenar, isaret);
      if (k) { durum = "calisiyor"; return k; }
      if (durum === "calisiyor") return null;
    }
    if (isaret.aborted || m.boyut > KARE_SINIRI || !document.createElement("video").canPlayType(m.mime)) return null;
    const blob = await blobOku(m, isaret);
    if (!blob) return null;
    const adres = URL.createObjectURL(blob);
    try {
      const k = await kareAl(adres, kenar, isaret);
      if (k && durum === "bilinmiyor") durum = "calismiyor";
      return k;
    } finally { URL.revokeObjectURL(adres); }
  } finally {
    void api.medyaKapat(m.jeton).catch(() => undefined);
  }
}

const KARE_DENEMESI = 12;

/** RGBA pikseller (neredeyse) tümüyle siyah ya da saydam mı? */
export function siyahMi(p: Uint8ClampedArray): boolean {
  for (let i = 0; i < p.length; i += 4) if (p[i + 3] > 0 && (p[i] > 20 || p[i + 1] > 20 || p[i + 2] > 20)) return false;
  return true;
}

function kareAl(adres: string, kenar: number, isaret: AbortSignal): Promise<Blob | null> {
  return new Promise((bitir) => {
    const v = document.createElement("video");
    let bitti = false;
    const son = (b: Blob | null) => {
      if (bitti) return;
      bitti = true;
      clearTimeout(sure);
      isaret.removeEventListener("abort", vazgec);
      v.onloadeddata = v.onseeked = v.onerror = null;
      medyayiBirak(v);
      v.remove();
      bitir(b);
    };
    const vazgec = () => son(null);
    const sure = window.setTimeout(vazgec, 8000);
    isaret.addEventListener("abort", vazgec);
    v.muted = true;
    v.preload = "auto";
    v.playsInline = true;
    v.crossOrigin = "anonymous"; // tuvale çizilen karenin okunabilmesi için
    v.onerror = vazgec;
    // WebKitGTK `seeked`i kare çizilmeye hazır olmadan verir ve tuvale siyah çizer. Bu yüzden
    // video sessizce oynatılır ve siyah olmayan ilk kare alınır (gerçekten siyahsa son deneme).
    let deneme = 0;
    const ciz = () => {
      if (bitti) return;
      if (!v.videoWidth) { vazgec(); return; }
      const o = Math.min(1, kenar / Math.max(v.videoWidth, v.videoHeight));
      const t = document.createElement("canvas");
      t.width = Math.max(1, Math.round(v.videoWidth * o));
      t.height = Math.max(1, Math.round(v.videoHeight * o));
      try {
        const c = t.getContext("2d", { willReadFrequently: true })!;
        c.drawImage(v, 0, 0, t.width, t.height);
        if (++deneme < KARE_DENEMESI && siyahMi(c.getImageData(0, 0, t.width, t.height).data)) {
          t.width = t.height = 0;
          window.setTimeout(ciz, 120);
          return;
        }
        t.toBlob((b) => { t.width = t.height = 0; son(b); }, "image/jpeg", 0.8);
      } catch { vazgec(); }
    };
    v.onloadeddata = () => {
      v.onloadeddata = null;
      // İlk kare çoğu zaman siyahtır; biraz ilerisi alınır.
      const hedef = Number.isFinite(v.duration) ? Math.min(1, v.duration / 10) : 0;
      const basla = () => { v.onseeked = null; void v.play().catch(() => undefined); ciz(); };
      if (hedef < 0.05) { basla(); return; }
      v.onseeked = basla;
      v.currentTime = hedef;
    };
    // WebKitGTK sayfada olmayan videonun karelerini üretmez; göze görünmeyecek biçimde eklenir.
    v.setAttribute("aria-hidden", "true");
    v.tabIndex = -1;
    v.style.cssText = "position:fixed;right:0;bottom:0;width:2px;height:2px;opacity:.01;pointer-events:none;z-index:-1";
    document.body.appendChild(v);
    v.src = adres;
  });
}

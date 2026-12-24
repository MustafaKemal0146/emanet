// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only
// Yalnız geliştirme: arayüzü Tauri olmadan tarayıcıda denemek için sahte arka uç.
//   npm run dev  →  http://127.0.0.1:5173/?sahte
// Seçenekler: &cok=5000 (kök klasöre o kadar dosya), &medya=<adres> (gerçek video dosyası; özel
// protokol yerine geçer), &protokol=0 (protokol çalışmıyormuş gibi; Blob yedeği denenir).
// main.tsx bunu import.meta.env.DEV koşuluyla yükler; üretim paketine girmez. Şifreleme yoktur.

import { mockIPC, mockWindows } from "@tauri-apps/api/mocks";
import { emit } from "@tauri-apps/api/event";
import type { Cakisma, CopOgesi, EklemeSonucu, KismiSonuc, Oge } from "../api";

const secenek = new URLSearchParams(location.search);
const simdi = Math.floor(Date.now() / 1000);
const GUN = 86400;

const ogeler = new Map<string, Oge>();
const cop = new Map<string, { bilgi: CopOgesi; icerik: Oge[] }>();
const jetonlar = new Map<string, string>();
let sayac = 0, iptal = false, acik = false;

const adi = (y: string) => y.slice(y.lastIndexOf("/") + 1);
const ustu = (y: string) => y.slice(0, y.lastIndexOf("/")) || "/";
const birlestir = (k: string, a: string) => (k === "/" ? "/" : k + "/") + a;
const altinda = (y: string, k: string) => y === k || y.startsWith(k + "/");
const hata = (kod: string, mesaj: string) => ({ kod, mesaj });

function koy(yol: string, klasor: boolean, boyut = 0, gunOnce = 0): void {
  ogeler.set(yol, { yol, ad: adi(yol), klasor, boyut, degistirilme: simdi - gunOnce * GUN });
}

function doldur(): void {
  for (const k of ["/Belgeler", "/Belgeler/Faturalar", "/Fotoğraflar", "/Fotoğraflar/Kapadokya 2026", "/Videolar", "/Müzik", "/Yedek"]) koy(k, true);
  koy("/Belgeler/Kira sözleşmesi.pdf", false, 284000, 12);
  koy("/Belgeler/notlar.txt", false, 1200, 2);
  koy("/Belgeler/Faturalar/Aralık 2026.pdf", false, 91000, 1);
  for (let i = 1; i <= 14; i++) koy(`/Fotoğraflar/Kapadokya 2026/IMG_${1000 + i}.jpg`, false, 2400000 + i * 91000, 30 + i);
  koy("/Videolar/Balon turu.webm", false, 1800000, 31);
  koy("/Videolar/Eski kamera.avi", false, 48000000, 400);
  koy("/Müzik/Deneme sesi.wav", false, 352844, 5);
  koy("/Balonlar.png", false, 1830000, 3);
  koy("/Gün batımı.JPG", false, 3120000, 8);
  koy("/Tatil videosu.webm", false, 1800000, 4);
  koy("/Pasaport taraması.pdf", false, 640000, 90);
  koy("/yapılacaklar.md", false, 900, 0);
  koy("/arşiv.zip", false, 18000000, 200);
  const cok = Number(secenek.get("cok") ?? 0);
  for (let i = 0; i < cok; i++) koy(`/Toplu ${i}.${["jpg", "pdf", "txt", "mp4"][i % 4]}`, false, 1000 + i * 37, i % 300);
}

/** Dosya adından üretilen, birbirinden ayırt edilebilir manzara. */
async function resim(yol: string, en: number, boy: number): Promise<ArrayBuffer> {
  const t = new OffscreenCanvas(en, boy), c = t.getContext("2d")!;
  let h = 7;
  for (const x of yol) h = (h * 31 + x.codePointAt(0)!) % 100003;
  const g = c.createLinearGradient(0, 0, 0, boy);
  g.addColorStop(0, `hsl(${200 + (h % 40)} 70% ${55 + (h % 25)}%)`); g.addColorStop(1, `hsl(${20 + (h % 30)} 80% 78%)`);
  c.fillStyle = g; c.fillRect(0, 0, en, boy);
  c.fillStyle = "#fff8e0"; c.beginPath(); c.arc(en * (0.2 + (h % 60) / 100), boy * 0.32, boy * 0.09, 0, 7); c.fill();
  for (let k = 0; k < 3; k++) {
    c.fillStyle = `hsl(${215 + k * 8} 45% ${46 - k * 12}%)`;
    c.beginPath(); c.moveTo(0, boy);
    for (let x = 0; x <= en; x += en / 24) c.lineTo(x, boy * (0.62 + k * 0.12) - Math.sin(x / en * (5 + k * 3) + h + k) * boy * 0.08);
    c.lineTo(en, boy); c.fill();
  }
  return (await t.convertToBlob({ type: "image/jpeg", quality: 0.85 })).arrayBuffer();
}

let video: Promise<Blob> | null = null;
/** Medya adresi verilmediyse tarayıcıda çekilen 2 saniyelik video. */
function videoYap(): Promise<Blob> {
  const adres = secenek.get("medya");
  return (video ??= adres ? fetch(adres).then((r) => r.blob()) : new Promise((bitti) => {
    const t = document.createElement("canvas");
    t.width = 640; t.height = 360;
    const c = t.getContext("2d")!, r = new MediaRecorder(t.captureStream(25)), p: Blob[] = [];
    let n = 0;
    const iv = setInterval(() => { c.fillStyle = "#123a7a"; c.fillRect(0, 0, 640, 360); c.fillStyle = "#fff"; c.beginPath(); c.arc(60 + n * 10, 180, 40, 0, 7); c.fill(); if (++n > 50) { clearInterval(iv); r.stop(); } }, 40);
    r.ondataavailable = (e) => p.push(e.data);
    r.onstop = () => bitti(new Blob(p, { type: "video/webm" }));
    r.start();
  }));
}

function sesYap(): Blob {
  const hiz = 22050, n = hiz * 8, v = new DataView(new ArrayBuffer(44 + n * 2));
  const yaz = (o: number, s: string) => [...s].forEach((x, i) => v.setUint8(o + i, x.charCodeAt(0)));
  yaz(0, "RIFF"); v.setUint32(4, 36 + n * 2, true); yaz(8, "WAVEfmt "); v.setUint32(16, 16, true); v.setUint16(20, 1, true); v.setUint16(22, 1, true);
  v.setUint32(24, hiz, true); v.setUint32(28, hiz * 2, true); v.setUint16(32, 2, true); v.setUint16(34, 16, true); yaz(36, "data"); v.setUint32(40, n * 2, true);
  for (let i = 0; i < n; i++) v.setInt16(44 + i * 2, Math.sin(i / hiz * 2 * Math.PI * (330 + 110 * Math.floor(i / hiz % 4))) * 6000, true);
  return new Blob([v], { type: "audio/wav" });
}

async function medya(yol: string): Promise<Blob> {
  if (/\.(wav|mp3|ogg|flac|m4a|opus|aac)$/i.test(yol)) return sesYap();
  if (/\.avi$/i.test(yol)) return new Blob(["bozuk"], { type: "video/x-msvideo" });
  return videoYap();
}

const bekle = (ms: number) => new Promise((r) => setTimeout(r, ms));

function bosAd(yol: string): string {
  const i = yol.lastIndexOf("."), nokta = i > yol.lastIndexOf("/") + 1 ? i : yol.length;
  for (let n = 2; ; n++) { const y = `${yol.slice(0, nokta)} (${n})${yol.slice(nokta)}`; if (!ogeler.has(y)) return y; }
}

function agacTasi(eski: string, yeni: string): void {
  for (const o of [...ogeler.values()].filter((x) => altinda(x.yol, eski))) {
    ogeler.delete(o.yol);
    const yol = yeni + o.yol.slice(eski.length);
    ogeler.set(yol, { ...o, yol, ad: adi(yol) });
  }
}

/** Her yola işlemi uygular; hatada durmaz. */
function hepsine(yollar: string[], f: (y: string) => string): KismiSonuc {
  const s: KismiSonuc = { tamam: [], hatali: [] };
  for (const y of yollar) try { s.tamam.push(f(y)); } catch (e) { s.hatali.push([y, String(e)]); }
  return s;
}
function bul(yol: string): Oge {
  const o = ogeler.get(yol);
  if (!o) throw "bulunamadı";
  return o;
}

const tercihler = { otomatik_kilit_dk: 10, uykuda_kilitle: true, uzanti_goster: true, aktarma_uyarisi: true, tema: "acik", sifre_tarihi: simdi - 40 * GUN, kurtarma_tarihi: simdi - 40 * GUN, son_tarama: simdi - 3 * GUN, son_tam_tarama: simdi - 3 * GUN };
const durum = () => ({ kasa_yolu: "/run/media/usb/Emanet/kasa", kasa_var: true, acik, yanlis: 0, bekleme_sn: null, esik: 5, surum: "sahte" });

const komutlar: Record<string, (a: any) => unknown> = {
  durum, sistem: () => (secenek.get("protokol") === "0" ? "Linux" : "Windows"),
  ac: () => { acik = true; return { duzeltilen: 0, sahipsiz: 0, bozuk: [], yenileme_yarim: false, onceki_yanlis: 0 }; },
  kilitle: async () => { acik = false; iptal = true; jetonlar.clear(); await bekle(150); },
  suruculer: () => [], programlar: () => [{ sistem: "windows", uygulama: true, komut_satiri: true }, { sistem: "linux", uygulama: true, komut_satiri: true }],
  seviyeler: () => [{ seviye: "standart", bellek_mib: 64, tur: 3, saniye: 0.1 }, { seviye: "yuksek", bellek_mib: 256, tur: 3, saniye: 0.5 }, { seviye: "cokyuksek", bellek_mib: 1024, tur: 4, saniye: 2.2 }],
  sifre_gucu: () => ({ puan: 3, bit: 60, sure: "yıllar" }), kurtarma_unut: () => null,
  tercihler: () => tercihler, tercihleri_ayarla: ({ tercihler: t }) => Object.assign(tercihler, t),
  gunluk: () => [{ zaman: simdi, tur: "acilis", ileti: "Kasa açıldı", sistem: "Linux" }],
  bilgi: () => ({ kasa_yolu: durum().kasa_yolu, kimlik: "sahte-kasa", kdf_bellek_mib: 256, kdf_tur: 3, seviye: "yuksek", kurtarma: true, boyut_gizleme: false, disk: 9e7, surucu_toplam: 31e9, surucu_bos: 22e9 }),
  agac: () => { if (!acik) throw hata("acik_degil", "Kasa açık değil."); return [...ogeler.values()]; },
  butunluk: async ({ tam }) => { await bekle(800); return { tam, dogrulanan: ogeler.size, bozuk: [], cift: [], geri_eklenen: [] }; },
  onizle: async ({ yol }) => {
    if (/\.(txt|md|csv|log|json)$/i.test(yol)) return new TextEncoder().encode(`# ${adi(yol)}\n\n${"Bu metin sahte arka uçtan gelir.\n".repeat(60)}`).buffer;
    if (/\.pdf$/i.test(yol)) throw hata("diger", "Sahte arka uçta PDF yok.");
    return resim(yol, 1600, 1067);
  },
  kucuk_resim: async ({ yol, kenar }) => { await bekle(60); return resim(yol, kenar, Math.round(kenar * 2 / 3)); },
  medya_ac: async ({ yol }) => {
    const b = await medya(yol), jeton = "jeton-" + ++sayac;
    jetonlar.set(jeton, yol);
    adresler.set(jeton, URL.createObjectURL(b));
    return { jeton, mime: b.type, boyut: b.size };
  },
  medya_oku: async ({ jeton, bas, uzunluk }) => { const y = jetonlar.get(jeton); if (!y) throw hata("jeton", "Jeton geçersiz."); await bekle(40); return (await medya(y)).slice(bas, bas + uzunluk).arrayBuffer(); },
  medya_kapat: ({ jeton }) => { jetonlar.delete(jeton); },
  klasor_olustur: ({ ust, ad }) => { const y = birlestir(ust, ad); if (ogeler.has(y)) throw hata("zaten_var", y); koy(y, true); return y; },
  yeniden_adlandir: ({ yol, ad }) => { const y = birlestir(ustu(yol), ad); if (ad.includes("/")) throw hata("gecersiz_ad", ad); if (ogeler.has(y)) throw hata("zaten_var", y); agacTasi(yol, y); return y; },
  tasi: ({ yollar, hedef }) => hepsine(yollar, (y) => { const yeni = birlestir(hedef, bul(y).ad); if (ogeler.has(yeni)) throw "bu adda bir öğe zaten var"; agacTasi(y, yeni); return yeni; }),
  sil: ({ yollar }) => hepsine(yollar, (y) => { bul(y); for (const o of [...ogeler.keys()]) if (altinda(o, y)) ogeler.delete(o); return y; }),
  cope_at: ({ yollar }) => hepsine(yollar, (y) => {
    const o = bul(y), icerik = [...ogeler.values()].filter((x) => altinda(x.yol, y)), id = "c" + ++sayac;
    icerik.forEach((x) => ogeler.delete(x.yol));
    cop.set(id, { icerik, bilgi: { id, ad: o.ad, eski_yol: y, klasor: o.klasor, boyut: icerik.reduce((a, x) => a + x.boyut, 0), silinme: Math.floor(Date.now() / 1000) } });
    return y;
  }),
  cop_listesi: () => [...cop.values()].map((x) => x.bilgi),
  copten_geri_al: ({ idler }) => hepsine(idler, (id) => {
    const c = cop.get(id);
    if (!c) throw "çöpte yok";
    const yol = ogeler.has(c.bilgi.eski_yol) ? bosAd(c.bilgi.eski_yol) : c.bilgi.eski_yol;
    for (let u = ustu(yol); u !== "/"; u = ustu(u)) if (!ogeler.has(u)) koy(u, true);
    for (const o of c.icerik) { const y = yol + o.yol.slice(c.bilgi.eski_yol.length); ogeler.set(y, { ...o, yol: y, ad: adi(y) }); }
    cop.delete(id);
    return yol;
  }),
  copten_sil: ({ idler }) => { for (const i of idler as string[]) cop.delete(i); },
  copu_bosalt: () => { const n = cop.size; cop.clear(); return n; },
  ekleme_iptal: () => { iptal = true; },
  ekle: async ({ hedef, kaynaklar, cakisma }: { hedef: string; kaynaklar: string[]; cakisma: Cakisma }) => {
    const s: EklemeSonucu = { eklenen: [], atlanan: [], hatali: [], iptal: false };
    iptal = false;
    for (const [i, k] of kaynaklar.entries()) {
      let yol = birlestir(hedef, k.split(/[\\/]/).pop()!);
      if (ogeler.has(yol)) {
        if (cakisma === "atla") { s.atlanan.push(yol); continue; }
        if (cakisma === "ikisi") yol = bosAd(yol);
      }
      for (let n = 0; n <= 10 && !iptal; n++) { await emit("ekleme-ilerleme", { dosya: yol, sira: i + 1, adet: kaynaklar.length, yapilan: i * 10 + n, toplam: kaynaklar.length * 10 }); await bekle(60); }
      if (iptal) { s.iptal = true; break; }
      koy(yol, false, 123456);
      s.eklenen.push(yol);
    }
    return s;
  },
  disa_aktar: async ({ yollar }) => { await bekle(500); return yollar; },
  "plugin:dialog|open": ({ options }) => (options.directory && !options.multiple ? "/home/deneme/Belgeler" : ["/home/deneme/Balonlar.png", "/home/deneme/yeni kayıt.txt"]),
  "plugin:path|resolve_directory": () => "/home/deneme/İndirilenler",
};

const adresler = new Map<string, string>();

export function sahteKur(): void {
  doldur();
  mockWindows("ana");
  mockIPC(async (komut, a) => {
    const f = komutlar[komut];
    if (f) return f(a ?? {});
    if (!komut.startsWith("plugin:")) throw hata("yok", "Sahte arka uçta bu komut yok: " + komut);
    return null;
  }, { shouldMockEvents: true });
  const ic = (window as any).__TAURI_INTERNALS__;
  ic.convertFileSrc = (jeton: string) => (secenek.get("protokol") === "0" ? "emanet-medya://localhost/" + jeton : secenek.get("medya") ?? adresler.get(jeton)!);
  // Denemelerin arka uç durumuna bakabilmesi için.
  (window as any).__sahte = { ogeler, cop, jetonlar, emit };
}

// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only
// Uygulama içi görüntüleyici: resim, PDF, metin, video ve ses. Çözülmüş veri yalnız bellektedir;
// başka dosyaya geçince ya da pencere kapanınca (kilit ve USB çıkışı dahil) bırakılır.

import { useEffect, useLayoutEffect, useRef, useState, type PointerEvent, type WheelEvent } from "react";
import { api, hataYap } from "../../api";
import { ICERIDE, MIME, SIMGE } from "../../bicim";
import { Pencere, type PencereTusu } from "../ortak/Pencere";
import { Simge } from "../ortak/Simge";
import type { Kalem } from "./dizin";
import { useSabit } from "./kancalar";
import { MedyaOynatici, type OynaticiKolu } from "./MedyaOynatici";
import { isaretciIzle } from "./tasima";

/** `null` sığdır demektir. */
type Olcek = number | null;
const EN_AZ = 0.1, EN_COK = 8;
const sinirla = (x: number) => Math.min(EN_COK, Math.max(EN_AZ, x));

interface Ozellik {
  kalem: Kalem;
  /** Aynı klasörde uygulama içinde açılabilen dosyalar. */
  dizi: Kalem[];
  git: (k: Kalem) => void;
  kapat: () => void;
  aktar: (k: Kalem) => void;
  oynatma: (suruyor: boolean) => void;
}

export function Goruntuleyici({ kalem, dizi, git, kapat, aktar, oynatma }: Ozellik) {
  const tur = ICERIDE[kalem.tur];
  const [olcek, setOlcek] = useState<Olcek>(null);
  const [gercek, setGercek] = useState(1);
  const [sayfa, setSayfa] = useState({ no: 1, adet: 1 });
  const [hata, setHata] = useState("");
  const govde = useRef<HTMLDivElement>(null);
  const kol = useRef<OynaticiKolu>(null);
  const medya = tur === "video" || tur === "ses";

  // Yeni dosyada ölçek, sayfa ve hata baştan başlar (çizimden önce).
  const [onceki, setOnceki] = useState(kalem.yol);
  if (onceki !== kalem.yol) { setOnceki(kalem.yol); setOlcek(null); setGercek(1); setSayfa({ no: 1, adet: 1 }); setHata(""); }

  const i = dizi.findIndex((x) => x.yol === kalem.yol);
  const komsu = (n: number) => { const k = dizi[i + n]; if (i >= 0 && k) git(k); };
  const yakinlas = (carpan: number) => setOlcek(sinirla((olcek ?? gercek) * carpan));
  const sayfaGit = (n: number) => setSayfa((s) => ({ ...s, no: Math.min(s.adet, Math.max(1, s.no + n)) }));
  const hataVer = useSabit(setHata);
  const tamEkran = () => {
    if (document.fullscreenElement) void document.exitFullscreen().catch(() => undefined);
    else void govde.current?.requestFullscreen?.().catch(() => undefined);
  };

  useEffect(() => {
    const degisti = () => govde.current?.focus({ preventScroll: true });
    document.addEventListener("fullscreenchange", degisti);
    return () => {
      document.removeEventListener("fullscreenchange", degisti);
      if (document.fullscreenElement) void document.exitFullscreen().catch(() => undefined);
    };
  }, []);

  const tus = (e: PencereTusu) => {
    const h = e.target as HTMLElement;
    if (e.key === "Escape" && document.fullscreenElement) { e.preventDefault(); void document.exitFullscreen().catch(() => undefined); return; }
    if (e.ctrlKey || e.altKey || e.metaKey || h.matches("select") || (h.matches("input") && /^(Arrow|Home|End|Page)/.test(e.key))) return;
    const yap = (f: () => void) => { e.preventDefault(); f(); };
    switch (e.key) {
      case "ArrowLeft": return yap(() => komsu(-1));
      case "ArrowRight": return yap(() => komsu(1));
      case "f": case "F": return yap(tamEkran);
    }
    if (medya) {
      switch (e.key.toLowerCase()) {
        case " ": if (!h.matches("button")) yap(() => kol.current?.oynat()); return;
        case "k": return yap(() => kol.current?.oynat());
        case "j": return yap(() => kol.current?.atla(-10));
        case "l": return yap(() => kol.current?.atla(10));
        case "m": return yap(() => kol.current?.sustur());
      }
      return;
    }
    switch (e.key) {
      case "+": case "=": return yap(() => yakinlas(1.25));
      case "-": return yap(() => yakinlas(0.8));
      case "0": return yap(() => setOlcek(null));
      case "PageUp": if (tur === "pdf") yap(() => sayfaGit(-1)); return;
      case "PageDown": if (tur === "pdf") yap(() => sayfaGit(1));
    }
  };

  const ortak = { kalem, hata: hataVer };
  return (
    <Pencere etiketId="gor-baslik" genislik={1120} kapat={kapat} sinif="goruntuleyici" tus={tus}>
      <div className="gorUst">
        <span className="rozet kucuk"><Simge ad={SIMGE[kalem.tur] || "file"} /></span>
        <div className="esnek kirp"><h2 id="gor-baslik" className="kirp">{kalem.ad}</h2><div className="soluk"><Simge ad="lock" stil={{ width: 12, height: 12 }} /> Yalnızca bellekte açık · diske yazılmadı</div></div>
        {tur === "pdf" && (
          <span className="gorGrup">
            <button className="ib" onClick={() => sayfaGit(-1)} disabled={sayfa.no <= 1} aria-label="Önceki sayfa" title="Önceki sayfa (Page Up)"><Simge ad="up" /></button>
            <span className="mono">{sayfa.no} / {sayfa.adet}</span>
            <button className="ib" onClick={() => sayfaGit(1)} disabled={sayfa.no >= sayfa.adet} aria-label="Sonraki sayfa" title="Sonraki sayfa (Page Down)"><Simge ad="up" stil={{ transform: "rotate(180deg)" }} /></button>
          </span>
        )}
        {!medya && !hata && (
          <span className="gorGrup">
            <button className="ib" onClick={() => yakinlas(0.8)} aria-label="Uzaklaştır" title="Uzaklaştır (−)"><Simge ad="minus" /></button>
            <span className="mono oranYazi">{Math.round((olcek ?? gercek) * 100)}%</span>
            <button className="ib" onClick={() => yakinlas(1.25)} aria-label="Yakınlaştır" title="Yakınlaştır (+)"><Simge ad="plus" /></button>
            <button className="ib" onClick={() => setOlcek(olcek === null && tur === "resim" ? 1 : null)} aria-pressed={olcek === null} aria-label="Sığdır" title="Sığdır (0)"><Simge ad="fit" /></button>
          </span>
        )}
        {!medya && <button className="ib" onClick={tamEkran} aria-label="Tam ekran" title="Tam ekran (F)"><Simge ad="full" /></button>}
        <button className="ib" onClick={kapat} aria-label="Kapat" title="Kapat (Esc)"><Simge ad="x" /></button>
      </div>
      <div ref={govde} tabIndex={-1} className={"gorGovde" + (tur === "video" || tur === "resim" ? " koyu" : "")}>
        {hata ? (
          <div className="gorHata" role="alert">
            <span className="rozet"><Simge ad={SIMGE[kalem.tur] || "file"} sinif="ic28" /></span>
            <p>{hata}</p>
            <button className="b bp bsm" onClick={() => aktar(kalem)}><Simge ad="download" />Dışa aktar</button>
          </div>
        ) : tur === "resim" ? <Resim key={kalem.yol} {...ortak} olcek={olcek} setOlcek={setOlcek} setGercek={setGercek} />
          : tur === "metin" ? <Metin key={kalem.yol} {...ortak} olcek={olcek ?? 1} />
          : tur === "pdf" ? <Pdf key={kalem.yol} {...ortak} olcek={olcek ?? 1} sayfa={sayfa.no} setAdet={(adet) => setSayfa({ no: 1, adet })} />
          : <MedyaOynatici key={kalem.yol} ref={kol} {...ortak} video={tur === "video"} oynatma={oynatma} tamEkran={tamEkran} />}
        {i > 0 && <button className="gorYan sol" onClick={() => komsu(-1)} aria-label="Önceki dosya" title="Önceki dosya (Sol ok)"><Simge ad="left" sinif="" /></button>}
        {i >= 0 && i < dizi.length - 1 && <button className="gorYan sagda" onClick={() => komsu(1)} aria-label="Sonraki dosya" title="Sonraki dosya (Sağ ok)"><Simge ad="chev" sinif="" /></button>}
      </div>
      <div className="gorAlt">
        <span>{i >= 0 && dizi.length > 1 ? i + 1 + " / " + dizi.length + " · " : ""}Pencereyi kapatınca bellekteki kopya silinir.</span>
        <button className="b bs bsm" onClick={() => aktar(kalem)}><Simge ad="download" />Dışa aktar</button>
      </div>
    </Pencere>
  );
}

function acmaHatasi(e: unknown): string {
  const h = hataYap(e);
  return h.kod === "buyuk" ? "64 MB'tan büyük dosyalar uygulama içinde açılmaz. Dışa aktararak açabilirsin." : "Dosya açılamadı: " + h.mesaj;
}

const Bekle = () => <div className="sahneBilgi" role="status"><span className="spin cark" />Açılıyor…</div>;

function Resim({ kalem, hata, olcek, setOlcek, setGercek }: { kalem: Kalem; hata: (m: string) => void; olcek: Olcek; setOlcek: (o: Olcek) => void; setGercek: (o: number) => void }) {
  const [adres, setAdres] = useState("");
  const [asil, setAsil] = useState<{ en: number; boy: number } | null>(null);
  const [alan, setAlan] = useState({ en: 0, boy: 0 });
  const kutu = useRef<HTMLDivElement>(null);
  /** Yakınlaştırmada imlecin altında kalacak nokta: resme oranı ve kutudaki yeri. */
  const capa = useRef<{ ox: number; oy: number; x: number; y: number } | null>(null);

  useEffect(() => {
    let a = "", iptal = false;
    api.onizle(kalem.yol).then((v) => {
      if (iptal) return;
      const veri = new Uint8Array(v);
      a = URL.createObjectURL(new Blob([veri], { type: MIME[kalem.tur] || "application/octet-stream" }));
      veri.fill(0);
      setAdres(a);
    }).catch((e) => { if (!iptal) hata(acmaHatasi(e)); });
    return () => { iptal = true; if (a) URL.revokeObjectURL(a); };
  }, [kalem.yol, kalem.tur, hata]);

  useLayoutEffect(() => {
    const k = kutu.current!;
    const g = new ResizeObserver(() => setAlan({ en: k.offsetWidth, boy: k.offsetHeight }));
    g.observe(k);
    return () => g.disconnect();
  }, []);

  const sigan = asil && alan.en ? Math.min(1, (alan.en - 32) / asil.en, (alan.boy - 32) / asil.boy) : 1;
  const o = olcek ?? sigan;
  useEffect(() => { setGercek(o); }, [o, setGercek]);

  const tut = (x: number, y: number) => {
    const r = kutu.current!.querySelector("img")?.getBoundingClientRect(), k = kutu.current!.getBoundingClientRect();
    if (r?.width) capa.current = { ox: (x - r.left) / r.width, oy: (y - r.top) / r.height, x: x - k.left, y: y - k.top };
  };
  useLayoutEffect(() => {
    const k = kutu.current!, img = k.querySelector("img");
    if (!img) return;
    const c = capa.current ?? { ox: 0.5, oy: 0.5, x: k.clientWidth / 2, y: k.clientHeight / 2 };
    capa.current = null;
    const r = img.getBoundingClientRect(), kr = k.getBoundingClientRect();
    k.scrollLeft += r.left + c.ox * r.width - kr.left - c.x;
    k.scrollTop += r.top + c.oy * r.height - kr.top - c.y;
  }, [o]);

  const teker = (e: WheelEvent) => {
    if (!asil) return;
    tut(e.clientX, e.clientY);
    setOlcek(sinirla(o * Math.exp(-Math.max(-100, Math.min(100, e.deltaY)) / 400)));
  };
  const surukle = (e: PointerEvent) => {
    const k = kutu.current!;
    if (e.button !== 0 || (k.scrollWidth <= k.clientWidth && k.scrollHeight <= k.clientHeight)) return;
    const x = e.clientX + k.scrollLeft, y = e.clientY + k.scrollTop;
    k.classList.add("tutuluyor");
    isaretciIzle((h) => { k.scrollLeft = x - h.clientX; k.scrollTop = y - h.clientY; }, () => k.classList.remove("tutuluyor"));
  };

  return (
    <div ref={kutu} className={"resimKutu" + (olcek !== null && o > sigan ? " kayar" : "")} onWheel={teker} onPointerDown={surukle} onDoubleClick={(e) => { tut(e.clientX, e.clientY); setOlcek(olcek === null ? (sigan < 1 ? 1 : 2) : null); }}>
      {!asil && <Bekle />}
      {adres && (
        <img
          src={adres} alt={kalem.ad} draggable={false} style={asil ? { width: asil.en * o, height: asil.boy * o } : { visibility: "hidden", position: "absolute" }}
          onLoad={(e) => setAsil({ en: e.currentTarget.naturalWidth || 300, boy: e.currentTarget.naturalHeight || 300 })} onError={() => hata("Resim çözülemedi; dosya bozuk olabilir. Dışa aktarıp başka bir programda deneyebilirsin.")}
        />
      )}
    </div>
  );
}

function Metin({ kalem, hata, olcek }: { kalem: Kalem; hata: (m: string) => void; olcek: number }) {
  const [metin, setMetin] = useState<string | null>(null);
  useEffect(() => {
    let iptal = false;
    api.onizle(kalem.yol).then((v) => {
      const veri = new Uint8Array(v);
      if (!iptal) setMetin(new TextDecoder("utf-8").decode(veri));
      veri.fill(0);
    }).catch((e) => { if (!iptal) hata(acmaHatasi(e)); });
    return () => { iptal = true; };
  }, [kalem.yol, hata]);
  return metin === null ? <Bekle /> : <div className="gorKaydir" tabIndex={0}><pre className="mono" style={{ fontSize: Math.round(14 * olcek) }}>{metin}</pre></div>;
}

interface PdfBelge { numPages: number; getPage: (n: number) => Promise<any> }

function Pdf({ kalem, hata, olcek, sayfa, setAdet }: { kalem: Kalem; hata: (m: string) => void; olcek: number; sayfa: number; setAdet: (n: number) => void }) {
  const [belge, setBelge] = useState<PdfBelge | null>(null);
  const tuval = useRef<HTMLCanvasElement>(null);
  const adet = useSabit(setAdet);

  useEffect(() => {
    let iptal = false;
    let gorev: { destroy: () => Promise<void> } | null = null;
    void (async () => {
      try {
        const veri = new Uint8Array(await api.onizle(kalem.yol));
        const pdfjs = await import("pdfjs-dist");
        pdfjs.GlobalWorkerOptions.workerSrc = (await import("pdfjs-dist/build/pdf.worker.min.mjs?url")).default;
        if (iptal) { veri.fill(0); return; }
        // Ağdan hiçbir şey çekilmez: yazı tipleri ve CMap'ler gömülü olanlarla sınırlı, XFA kapalı.
        const g = pdfjs.getDocument({ data: veri, useSystemFonts: false, enableXfa: false, isOffscreenCanvasSupported: false });
        gorev = g;
        const b = await g.promise;
        if (iptal) return;
        adet(b.numPages);
        setBelge(b as unknown as PdfBelge);
      } catch (e) { if (!iptal) hata(acmaHatasi(e)); }
    })();
    return () => { iptal = true; void gorev?.destroy(); };
  }, [kalem.yol, hata, adet]);

  useEffect(() => {
    const t = tuval.current;
    if (!belge || !t) return;
    let iptal = false;
    let cizim: { cancel: () => void; promise: Promise<void> } | null = null;
    void (async () => {
      try {
        const s = await belge.getPage(sayfa);
        const ctx = t.getContext("2d");
        if (iptal || !ctx) return;
        const g = s.getViewport({ scale: olcek * 1.25 }), dpr = window.devicePixelRatio || 1;
        t.width = Math.floor(g.width * dpr); t.height = Math.floor(g.height * dpr);
        t.style.width = Math.floor(g.width) + "px"; t.style.height = Math.floor(g.height) + "px";
        cizim = s.render({ canvasContext: ctx, canvas: t, viewport: g, transform: dpr !== 1 ? [dpr, 0, 0, dpr, 0, 0] : undefined });
        await cizim!.promise;
      } catch (e) {
        if (!iptal && (e as { name?: string })?.name !== "RenderingCancelledException") hata("PDF sayfası çizilemedi.");
      }
    })();
    return () => { iptal = true; cizim?.cancel(); };
  }, [belge, sayfa, olcek, hata]);

  // Kapanınca tuvaldeki sayfa da silinir.
  useEffect(() => { const t = tuval.current; return () => { if (t) t.width = t.height = 1; }; }, []);

  return <div className="gorKaydir" tabIndex={0}>{!belge && <Bekle />}<canvas ref={tuval} aria-label={kalem.ad + ", sayfa " + sayfa} style={belge ? undefined : { display: "none" }} /></div>;
}

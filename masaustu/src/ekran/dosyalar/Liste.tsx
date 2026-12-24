// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only
// Dosya listesi: aynı bileşen liste ve ızgara görünümünü çizer. Yalnız görünen satırlar DOM'dadır;
// seçim, sürükleme ve dikdörtgen seçim olay devriyle kutudan yönetilir.

import { memo, useEffect, useImperativeHandle, useMemo, useRef, type KeyboardEvent, type MouseEvent, type PointerEvent, type Ref } from "react";
import { boyut, gun, TUR } from "../../bicim";
import { Simge } from "../ortak/Simge";
import { gorunenAd, konumMetni, siralamaSec, type KasaDizini, type Kalem, type Siralama, type SiralamaAlani } from "./dizin";
import type { OkTusu } from "./gezinme";
import { useKaydirma, useSabit } from "./kancalar";
import { KucukResim } from "./KucukResim";
import { aralik, degistir, dikdortgen, tekSec, temizle, type Secim } from "./secim";
import { isaretciIzle, kenarHizi, tasimaBaslat } from "./tasima";
import { dikdortgendekiler, gorunenAralik, gorunurKaydirma, icerikBoyu, izgaraYerlesimi, kutuYap, listeYerlesimi, ogeKutusu, okHedefi, type Kutu } from "./yerlesim";

const BASLIK_BOYU = 35;
const SUTUNLAR: [SiralamaAlani, string][] = [["ad", "Ad"], ["tur", "Tür"], ["boyut", "Boyut"], ["tarih", "Değiştirilme"]];

export interface ListeKolu {
  /** Ok tuşunun götüreceği sıra numarası. */
  hedef: (simdi: number, tus: OkTusu) => number;
  goster: (i: number) => void;
  odaklan: () => void;
  /** Öğenin ekrandaki kutusu; klavyeyle açılan menünün yeri için. */
  yer: (i: number) => { x: number; y: number };
}

interface Ozellik {
  ref: Ref<ListeKolu>;
  kalemler: Kalem[];
  sira: string[];
  dizin: KasaDizini;
  izgara: boolean;
  resimBoyu: number;
  secim: Secim;
  aramada: boolean;
  uzanti: boolean;
  siralama: Siralama;
  klasor: string;
  setSecim: (f: (s: Secim) => Secim) => void;
  setSiralama: (s: Siralama) => void;
  ac: (k: Kalem) => void;
  menu: (x: number, y: number, k: Kalem | null) => void;
  tasinabilir: (yollar: string[], hedef: string) => boolean;
  tasi: (yollar: string[], hedef: string) => void;
  hepsiniDegistir: () => void;
}

const kimlik = (i: number) => "oge-" + i;

export const Liste = memo(function Liste(o: Ozellik) {
  const { kalemler, sira, izgara, resimBoyu, secim } = o;
  const kutu = useRef<HTMLDivElement>(null);
  const icerik = useRef<HTMLDivElement>(null);
  const cerceve = useRef<HTMLDivElement>(null);
  const olcu = useKaydirma(kutu);
  const baslik = izgara ? 0 : BASLIK_BOYU;
  const pencere = Math.max(0, olcu.boy - baslik);
  const y = useMemo(
    () => (izgara ? izgaraYerlesimi(olcu.en, kalemler.length, resimBoyu) : listeYerlesimi(olcu.en, kalemler.length)),
    [izgara, olcu.en, kalemler.length, resimBoyu],
  );
  const [bas, son] = gorunenAralik(y, olcu.ust, pencere, izgara ? 2 : 8);

  useEffect(() => { kutu.current!.scrollTop = 0; }, [o.klasor, izgara, o.aramada]);

  useImperativeHandle(o.ref, () => ({
    hedef: (i, tus) => okHedefi(y, i, tus, Math.floor(pencere / (y.boy + y.bosluk))),
    goster: (i) => { const k = kutu.current!; k.scrollTop = gorunurKaydirma(y, i, k.scrollTop, pencere); },
    odaklan: () => kutu.current?.focus({ preventScroll: true }),
    yer: (i) => {
      const r = icerik.current!.getBoundingClientRect();
      const k = i >= 0 ? ogeKutusu(y, i) : { x: 20, y: 20, en: 0, boy: 0 };
      return { x: r.left + k.x + Math.min(k.en / 2, 120), y: r.top + k.y + k.boy / 2 };
    },
  }), [y, pencere]);

  const ogesi = (e: { target: EventTarget }): number => {
    const el = (e.target as HTMLElement).closest<HTMLElement>("[data-i]");
    return el ? Number(el.dataset.i) : -1;
  };

  /** Boş alanda dikdörtgen seçim. Koordinatlar içeriğe göredir; kaydırınca bozulmaz. */
  const cerceveBaslat = (e: PointerEvent, taban: ReadonlySet<string>, tik: () => void) => {
    const k = kutu.current!, ic = icerik.current!, c = cerceve.current!;
    let mx = e.clientX, my = e.clientY, kare = 0, suruyor = false, onceki = "";
    const r0 = ic.getBoundingClientRect();
    const x0 = mx - r0.left, y0 = my - r0.top;
    const ciz = () => {
      const r = ic.getBoundingClientRect();
      const x1 = Math.min(Math.max(mx - r.left, 0), r.width), y1 = Math.min(Math.max(my - r.top, 0), Math.max(r.height, k.clientHeight - baslik));
      const d: Kutu = kutuYap(x0, y0, x1, y1);
      c.style.cssText = `display:block;left:${d.x}px;top:${d.y}px;width:${d.en}px;height:${d.boy}px`;
      const l = dikdortgendekiler(y, d);
      const imza = l.join();
      if (imza !== onceki) { onceki = imza; o.setSecim(() => dikdortgen(taban, sira, l)); }
    };
    const dongu = () => {
      const r = k.getBoundingClientRect();
      const h = kenarHizi(my, r.top + baslik, r.bottom);
      if (h) { k.scrollTop += h; ciz(); }
      kare = requestAnimationFrame(dongu);
    };
    isaretciIzle((h) => {
      mx = h.clientX; my = h.clientY;
      if (!suruyor) {
        if (Math.hypot(mx - e.clientX, my - e.clientY) < 5) return;
        suruyor = true;
        kare = requestAnimationFrame(dongu);
      }
      ciz();
    }, () => {
      cancelAnimationFrame(kare);
      c.style.display = "none";
      if (!suruyor) tik();
    });
  };

  const bas_ = useSabit((e: PointerEvent) => {
    const hedef = e.target as HTMLElement;
    if (e.button !== 0 || hedef.closest(".lbaslik, .cb")) return;
    // Kaydırma çubuğuna basılınca hedef kutunun kendisidir ve içerik alanının dışındadır.
    const kr = kutu.current!.getBoundingClientRect();
    if (e.clientX > kr.left + kutu.current!.clientWidth) return;
    const i = ogesi(e), ctrl = e.ctrlKey || e.metaKey;
    const dokunma = e.pointerType === "touch";
    if (i < 0) {
      if (dokunma) { o.setSecim(temizle); return; }
      const taban = ctrl ? secim.secili : new Set<string>();
      cerceveBaslat(e, taban, () => { if (!ctrl) o.setSecim(temizle); });
      return;
    }
    const yol = sira[i];
    if (e.shiftKey) { o.setSecim((s) => aralik(s, sira, yol, ctrl)); return; }
    const secili = secim.secili.has(yol);
    const tik = () => o.setSecim((s) => (ctrl ? degistir(s, yol) : tekSec(yol)));
    if (dokunma) { tik(); return; }
    // Listede adın dışındaki sütunlardan başlayan sürükleme, öğe seçili değilse çerçeve çizer.
    if (!izgara && !secili && !ctrl && !hedef.closest(".ladi")) {
      cerceveBaslat(e, new Set(), tik);
      return;
    }
    if (!secili && !ctrl) tik();
    tasimaBaslat(e, {
      yollar: () => {
        const yollar = secili ? [...secim.secili] : ctrl ? [...secim.secili, yol] : [yol];
        return { yollar, etiket: yollar.length === 1 ? kalemler[i].ad : yollar.length + " öğe" };
      },
      gecerli: o.tasinabilir,
      birak: o.tasi,
      tik: secili || ctrl ? tik : undefined,
    });
  });

  const cift = (e: MouseEvent) => {
    if ((e.target as HTMLElement).closest(".cb") || e.ctrlKey || e.shiftKey) return;
    const i = ogesi(e);
    if (i >= 0) o.ac(kalemler[i]);
  };
  const sagTik = (e: MouseEvent) => {
    e.preventDefault();
    if (e.button !== 2) { o.menu(0, 0, null); return; } // klavyeden geldi
    if ((e.target as HTMLElement).closest(".lbaslik")) return;
    const i = ogesi(e);
    o.menu(e.clientX, e.clientY, i >= 0 ? kalemler[i] : null);
  };
  const menuTusu = (e: KeyboardEvent) => {
    if (e.key !== "ContextMenu" && !(e.key === "F10" && e.shiftKey)) return;
    e.preventDefault();
    o.menu(0, 0, null);
  };
  const kutucuk = useSabit((yol: string) => o.setSecim((s) => degistir(s, yol)));

  const imlecI = useMemo(() => (secim.imlec === null ? -1 : sira.indexOf(secim.imlec)), [secim.imlec, sira]);
  const cizilen = [];
  for (let i = bas; i < son; i++) {
    const k = kalemler[i];
    const ortak = { i, kalem: k, adet: k.klasor ? o.dizin.adet(k.yol) : 0, secili: secim.secili.has(k.yol), imlec: i === imlecI, uzanti: o.uzanti, kutucuk, ...ogeKutusu(y, i) };
    cizilen.push(izgara ? <Kart key={k.yol} {...ortak} toplam={kalemler.length} resimBoyu={resimBoyu} /> : <Satir key={k.yol} {...ortak} aramada={o.aramada} />);
  }
  const hepsi = kalemler.length > 0 && secim.secili.size >= kalemler.length;

  return (
    <div
      ref={kutu} className="liste" tabIndex={0} data-kaydir="" data-liste=""
      role={izgara ? "listbox" : "grid"} aria-label="Dosyalar" aria-multiselectable="true"
      aria-rowcount={izgara ? undefined : kalemler.length + 1}
      aria-activedescendant={imlecI >= bas && imlecI < son ? kimlik(imlecI) : undefined}
      onPointerDown={bas_} onDoubleClick={cift} onContextMenu={sagTik} onKeyDown={menuTusu} onDragStart={(e) => e.preventDefault()}
    >
      {!izgara && (
        <div className="lbaslik" role="row" aria-rowindex={1}>
          <span role="columnheader"><input type="checkbox" className="cb" checked={hepsi} onChange={o.hepsiniDegistir} aria-label="Tümünü seç" /></span>
          {SUTUNLAR.map(([alan, ad]) => {
            const bu = o.siralama.alan === alan;
            return (
              <span key={alan} role="columnheader" aria-sort={bu ? (o.siralama.azalan ? "descending" : "ascending") : "none"} className={alan === "boyut" ? "sag" : ""}>
                <button onClick={() => o.setSiralama(siralamaSec(o.siralama, alan))}>
                  {ad}{bu && <Simge ad="chev" sinif="ok" stil={{ transform: o.siralama.azalan ? "rotate(90deg)" : "rotate(-90deg)" }} />}
                </button>
              </span>
            );
          })}
        </div>
      )}
      <div ref={icerik} className="licerik" role={izgara ? "presentation" : "rowgroup"} style={{ height: Math.max(icerikBoyu(y), pencere) }}>
        {cizilen}
        <div ref={cerceve} className="cerceve" />
      </div>
    </div>
  );
});

interface OgeOzellik extends Kutu {
  i: number;
  kalem: Kalem;
  adet: number;
  secili: boolean;
  imlec: boolean;
  uzanti: boolean;
  kutucuk: (yol: string) => void;
}

const sinif = (ad: string, o: OgeOzellik) => ad + (o.secili ? " secili" : "") + (o.imlec ? " imlec" : "");

const Satir = memo(function Satir(o: OgeOzellik & { aramada: boolean }) {
  const k = o.kalem;
  return (
    <div
      id={kimlik(o.i)} data-i={o.i} data-birak={k.klasor ? k.yol : undefined} className={sinif("lsatir", o)} style={{ top: o.y, height: o.boy }}
      role="row" aria-rowindex={o.i + 2} aria-selected={o.secili}
    >
      <span role="gridcell"><input type="checkbox" className="cb" tabIndex={-1} checked={o.secili} onChange={() => o.kutucuk(k.yol)} aria-label={"Seç: " + k.ad} /></span>
      <span role="gridcell" className="ladi">
        <span className="lresim"><KucukResim kalem={k} boyut={30} simge="ic16" /></span>
        <span className="lmetin">
          <span className="kirp" title={k.ad}>{gorunenAd(k, o.uzanti)}</span>
          {o.aramada && <span className="kirp lyer">{konumMetni(k.ust)}</span>}
        </span>
      </span>
      <span role="gridcell">{TUR[k.tur] || "Dosya"}</span>
      <span role="gridcell" className="sag">{k.klasor ? o.adet + " öğe" : boyut(k.boyut)}</span>
      <span role="gridcell">{k.klasor ? "" : gun(k.tarih)}</span>
    </div>
  );
});

const Kart = memo(function Kart(o: OgeOzellik & { toplam: number; resimBoyu: number }) {
  const k = o.kalem;
  const buyuk = o.resimBoyu >= 150;
  return (
    <div
      id={kimlik(o.i)} data-i={o.i} data-birak={k.klasor ? k.yol : undefined} className={sinif("kart", o)} style={{ left: o.x, top: o.y, width: o.en, height: o.boy }}
      role="option" aria-selected={o.secili} aria-posinset={o.i + 1} aria-setsize={o.toplam} title={k.ad}
    >
      <input type="checkbox" className="cb" tabIndex={-1} checked={o.secili} onChange={() => o.kutucuk(k.yol)} aria-label={"Seç: " + k.ad} />
      <span className="kartResim" style={{ height: o.resimBoyu - 4 }}><KucukResim kalem={k} boyut={o.resimBoyu} simge={buyuk ? "ic40" : "ic28"} /></span>
      <span className="kirp kartAd">{gorunenAd(k, o.uzanti)}</span>
      <span className="kartAlt">{k.klasor ? o.adet + " öğe" : boyut(k.boyut)}</span>
    </div>
  );
});

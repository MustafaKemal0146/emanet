// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only
// Bir öğenin küçük resmi; hazır olana dek ya da hiç yoksa türünün simgesi durur. İstek, kutu
// görünür alana girince yapılır (IntersectionObserver), çıkınca sıradan düşer.

import { useEffect, useRef, useState } from "react";
import { CINS, SIMGE } from "../../bicim";
import { Simge } from "../ortak/Simge";
import type { Kalem } from "./dizin";
import { hazirKucukResim, kenarSec, kucukResimIste, kucukResimOlur } from "./resimYukleyici";

export function KucukResim({ kalem, boyut, simge = "ic28" }: { kalem: Kalem; boyut: number; simge?: string }) {
  const kutu = useRef<HTMLSpanElement>(null);
  const olur = kucukResimOlur(kalem);
  const kenar = kenarSec(boyut, window.devicePixelRatio || 1);
  const [adres, setAdres] = useState<string | null>(() => (olur ? hazirKucukResim(kalem, kenar) ?? null : null));

  useEffect(() => {
    if (!olur) { setAdres(null); return; }
    const hazir = hazirKucukResim(kalem, kenar);
    setAdres(hazir ?? null);
    if (hazir !== undefined) return;
    let iptal: AbortController | null = null;
    const g = new IntersectionObserver(([e]) => {
      if (e.isIntersecting && !iptal) {
        const bu = (iptal = new AbortController());
        kucukResimIste(kalem, kenar, bu.signal, (a) => { if (!bu.signal.aborted) setAdres(a); });
      } else if (!e.isIntersecting && iptal) { iptal.abort(); iptal = null; }
    });
    g.observe(kutu.current!);
    return () => { g.disconnect(); iptal?.abort(); };
  }, [kalem.yol, kalem.tarih, kalem.boyut, kenar, olur]);

  const cins = kalem.klasor ? "klasor" : CINS[kalem.tur] || "diger";
  return (
    <span ref={kutu} className={"kresim" + (adres ? " dolu" : "")} data-cins={cins}>
      {adres
        ? <img src={adres} alt="" draggable={false} decoding="async" onError={() => setAdres(null)} />
        : <Simge ad={SIMGE[kalem.tur] || "file"} sinif={simge} />}
      {adres && cins === "video" && <span className="kresimOynat"><Simge ad="play" sinif="dolgu" /></span>}
    </span>
  );
}

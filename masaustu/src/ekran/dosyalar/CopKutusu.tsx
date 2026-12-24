// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only
// Çöp kutusu: silinen öğeler kasanın içinde, şifreli olarak durur.

import { useMemo, useRef, useState, type MouseEvent } from "react";
import { api, type CopOgesi, type KismiSonuc } from "../../api";
import { boyut, SIMGE, turu, ust, zaman } from "../../bicim";
import { Simge } from "../ortak/Simge";
import { adSirasi, konumMetni } from "./dizin";
import { kismiIleti } from "./islemler";
import { useKaydirma } from "./kancalar";
import { hataMetni, SilmeOnayi } from "./Pencereler";
import { aralik, BOS_SECIM, degistir, hepsi, tekSec, temizle, uzlastir } from "./secim";
import type { DosyaEylemleri } from "./turler";
import { gorunenAralik, listeYerlesimi } from "./yerlesim";

const BASLIK_BOYU = 35;

export function CopKutusu({ cop, eylem }: { cop: CopOgesi[]; eylem: DosyaEylemleri }) {
  const ogeler = useMemo(() => cop.slice().sort((a, b) => b.silinme - a.silinme || adSirasi(a.ad, b.ad)), [cop]);
  const sira = useMemo(() => ogeler.map((x) => x.id), [ogeler]);
  const [ham, setSecim] = useState(BOS_SECIM);
  const secim = useMemo(() => uzlastir(ham, sira), [ham, sira]);
  const [onay, setOnay] = useState<"sil" | "bosalt" | null>(null);
  const [mesgul, setMesgul] = useState(false);
  const kutu = useRef<HTMLDivElement>(null);
  const olcu = useKaydirma(kutu);
  const y = listeYerlesimi(olcu.en, ogeler.length);
  const [bas, son] = gorunenAralik(y, olcu.ust, Math.max(0, olcu.boy - BASLIK_BOYU), 8);
  const secili = [...secim.secili];

  const geriAl = async (idler: string[]) => {
    if (mesgul || !idler.length) return;
    setMesgul(true);
    let ileti: string;
    try {
      const s: KismiSonuc = await api.coptenGeriAl(idler);
      ileti = kismiIleti(s, "geri alındı", "geri alınamadı");
    } catch (e) { ileti = "Geri alınamadı: " + hataMetni(e); }
    await eylem.yenile();
    setMesgul(false);
    eylem.bildir({ ileti });
  };
  const sil = async (f: () => Promise<unknown>, ileti: string) => {
    try { await f(); eylem.bildir({ ileti }); } finally { await eylem.yenile(); }
  };
  const tikla = (e: MouseEvent, id: string) => {
    if ((e.target as HTMLElement).closest("button,.cb")) return;
    setSecim((s) => (e.shiftKey ? aralik(s, sira, id, e.ctrlKey) : e.ctrlKey || e.metaKey ? degistir(s, id) : tekSec(id)));
  };
  const toplam = ogeler.reduce((a, x) => a + x.boyut, 0);
  const tumu = sira.length > 0 && secili.length === sira.length;

  return (
    <div className="orta">
      <div className="arac">
        <div className="aracSatir">
          <h2 className="copBaslik">Çöp kutusu</h2>
          <button className="b bs bsm" disabled={!secili.length || mesgul} onClick={() => void geriAl(secili)}><Simge ad="undo" />Geri al</button>
          <button className="b bs bsm kirmizi" disabled={!secili.length || mesgul} onClick={() => setOnay("sil")}><Simge ad="trash" />Kalıcı sil</button>
          <button className="b bs bsm" disabled={!ogeler.length || mesgul} onClick={() => setOnay("bosalt")}>Çöpü boşalt</button>
        </div>
        <p className="soluk">Buradakiler kasanın içinde şifreli durur ve USB'de yer kaplar. Kalıcı silinen öğe geri gelmez.</p>
      </div>
      <div ref={kutu} className="liste cop" role="grid" aria-label="Çöp kutusu" aria-multiselectable="true" aria-rowcount={ogeler.length + 1}>
        {ogeler.length > 0 ? <>
          <div className="lbaslik" role="row" aria-rowindex={1}>
            <span role="columnheader"><input type="checkbox" className="cb" checked={tumu} onChange={() => setSecim((s) => (tumu ? temizle(s) : hepsi(s, sira)))} aria-label="Tümünü seç" /></span>
            <span role="columnheader">Ad</span><span role="columnheader">Eski yeri</span><span role="columnheader" className="sag">Boyut</span><span role="columnheader">Silinme</span><span role="columnheader"><span className="gizli">İşlem</span></span>
          </div>
          <div className="licerik" role="rowgroup" style={{ height: ogeler.length * y.boy }}>
            {ogeler.slice(bas, son).map((x, n) => {
              const i = bas + n, sec = secim.secili.has(x.id), yer = konumMetni(ust(x.eski_yol));
              return (
                <div key={x.id} className={"lsatir" + (sec ? " secili" : "")} role="row" aria-rowindex={i + 2} aria-selected={sec} style={{ top: i * y.boy, height: y.boy }} onClick={(e) => tikla(e, x.id)}>
                  <span role="gridcell"><input type="checkbox" className="cb" checked={sec} onChange={() => setSecim((s) => degistir(s, x.id))} aria-label={"Seç: " + x.ad} /></span>
                  <span role="gridcell" className="ladi"><span className="lresim"><span className="kresim" data-cins={x.klasor ? "klasor" : ""}><Simge ad={x.klasor ? "folder" : SIMGE[turu(x.ad)] || "file"} /></span></span><span className="kirp" title={x.ad}>{x.ad}</span></span>
                  <span role="gridcell" className="kirp" title={yer}>{yer}</span>
                  <span role="gridcell" className="sag">{boyut(x.boyut)}</span>
                  <span role="gridcell">{x.silinme ? zaman(x.silinme) : "Bilinmiyor"}</span>
                  <span role="gridcell"><button className="lnk" disabled={mesgul} onClick={() => void geriAl([x.id])} aria-label={"Geri al: " + x.ad}>Geri al</button></span>
                </div>
              );
            })}
          </div>
        </> : (
          <div className="bos"><span className="rozet"><Simge ad="trash" sinif="ic28" /></span><b>Çöp kutusu boş</b><span>Sildiğin dosyalar önce buraya gelir; istersen geri alırsın.</span></div>
        )}
      </div>
      <div className="durumCubugu"><span>{ogeler.length} öğe · {boyut(toplam)}</span>{secili.length > 0 && <span>{secili.length} seçili</span>}</div>
      {onay === "sil" && (
        <SilmeOnayi baslik={(secili.length === 1 ? ogeler.find((x) => x.id === secili[0])?.ad : secili.length + " öğe") + " kalıcı olarak silinsin mi?"} dugme="Kalıcı olarak sil" kapat={() => setOnay(null)} onayla={() => sil(() => api.coptenSil(secili), secili.length + " öğe kalıcı olarak silindi.")}>
          Şifreli kopyası USB'den kaldırılır ve geri getirilemez.
        </SilmeOnayi>
      )}
      {onay === "bosalt" && (
        <SilmeOnayi baslik="Çöp kutusu boşaltılsın mı?" dugme="Boşalt" kapat={() => setOnay(null)} onayla={() => sil(() => api.copuBosalt(), "Çöp kutusu boşaltıldı.")}>
          {ogeler.length} öğe ({boyut(toplam)}) USB'den kaldırılır ve geri getirilemez.
        </SilmeOnayi>
      )}
    </div>
  );
}

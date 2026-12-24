// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only
import { useState } from "react";
import { Simge } from "../ortak/Simge";
import type { KuyrukSatiri } from "./turler";

interface Ozellik { satirlar: KuyrukSatiri[]; ekleniyor: boolean; iptalEdiliyor: boolean; iptal: () => void }

/** Süren ekleme ve dışa aktarmalar. */
export function Kuyruk({ satirlar, ekleniyor, iptalEdiliyor, iptal }: Ozellik) {
  const [acik, setAcik] = useState(true);
  if (!satirlar.length) return null;
  const suren = satirlar.filter((x) => x.yuzde < 100).length;
  return (
    <div className="kuyruk pop" role="region" aria-label="İşlemler">
      <div className="kuyrukBaslik">
        {suren ? <span className="spin cark" /> : <Simge ad="check" stil={{ color: "#1D5BD8" }} />}
        <b>İşlemler</b><span className="soluk" role="status">{suren ? "Sürüyor" : "Tümü tamamlandı"}</span>
        {ekleniyor && <button className="b bs bsm" onClick={iptal} disabled={iptalEdiliyor}>{iptalEdiliyor ? "İptal ediliyor…" : "Eklemeyi iptal et"}</button>}
        <button className="lnk" onClick={() => setAcik(!acik)} aria-expanded={acik}>{acik ? "Gizle" : "Göster"}</button>
      </div>
      {acik && <div className="kuyrukIc">{satirlar.map((x) => <Satir key={x.id} x={x} />)}</div>}
    </div>
  );
}

function Satir({ x }: { x: KuyrukSatiri }) {
  const bitti = x.yuzde >= 100, aktar = x.tur === "aktar", hazir = x.id === "hazirlik";
  const durum = bitti ? (aktar ? "Dışa aktarıldı · şifresiz kopya" : "Şifrelendi") : aktar ? "Şifre çözülüp dışa aktarılıyor" : hazir ? "Hazırlanıyor" : "Şifreleniyor";
  return (
    <div className={"kuyrukSatir" + (aktar && !bitti ? " turuncu" : "")}>
      <Simge ad={bitti ? "check" : aktar ? "download" : "lock"} />
      <span className="kirp"><span className="kirp kuyrukAd">{x.ad}</span><span className="soluk">{durum}</span></span>
      <span className="bar"><span className={bitti ? "bitti" : aktar ? "stripeA" : "stripe"} style={{ width: (hazir ? 100 : x.yuzde) + "%" }} /></span>
      <span className="mono">{hazir ? "…" : x.yuzde + "%"}</span>
    </div>
  );
}

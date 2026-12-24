// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only
import { Simge } from "../ortak/Simge";
import { kirintilar, type SiralamaAlani, type Suzgec } from "./dizin";
import type { DosyaEylemleri, Gorunus } from "./turler";

const SUZGECLER: [Suzgec, string][] = [["hepsi", "Tümü"], ["belge", "Belgeler"], ["resim", "Resimler"], ["medya", "Video ve ses"], ["diger", "Diğer"]];

interface Ozellik {
  klasor: string;
  geriVar: boolean;
  ileriVar: boolean;
  gorunus: Gorunus;
  suzgec: Suzgec;
  setSuzgec: (s: Suzgec) => void;
  secili: number;
  acilir: boolean;
  ayrinti: boolean;
  eylem: DosyaEylemleri;
  yeniKlasor: () => void;
  ac: () => void;
  aktar: () => void;
  tasi: () => void;
  adlandir: () => void;
  copeAt: () => void;
}

/** Yol çubuğu, görünüm seçenekleri ve işlem düğmeleri. */
export function AracCubugu(o: Ozellik) {
  const { gorunus: g, eylem } = o;
  const k = kirintilar(o.klasor);
  return (
    <div className="arac">
      <div className="aracSatir">
        <button className="ib" onClick={eylem.geri} disabled={!o.geriVar} aria-label="Geri" title="Geri (Alt+Sol)"><Simge ad="arrL" /></button>
        <button className="ib" onClick={eylem.ileri} disabled={!o.ileriVar} aria-label="İleri" title="İleri (Alt+Sağ)"><Simge ad="arrR" /></button>
        <button className="ib" onClick={() => eylem.git(k[k.length - 2].yol)} disabled={k.length < 2} aria-label="Üst klasör" title="Üst klasör (Alt+Yukarı)"><Simge ad="up" /></button>
        <nav aria-label="Konum" className="kirinti">
          {k.map((x, i) => (
            <span key={x.yol}>
              {i > 0 && <Simge ad="chev" />}
              <button className="crumb" data-birak={x.yol} aria-current={i === k.length - 1 ? "location" : undefined} onClick={() => eylem.git(x.yol)}>{x.ad}</button>
            </span>
          ))}
        </nav>
        <div className="seg" role="radiogroup" aria-label="Görünüm">
          <button role="radio" aria-checked={!g.izgara} aria-label="Liste" title="Liste" onClick={() => eylem.gorunusSec({ izgara: false })}><Simge ad="list" /></button>
          <button role="radio" aria-checked={g.izgara} aria-label="Izgara" title="Izgara" onClick={() => eylem.gorunusSec({ izgara: true })}><Simge ad="gridv" /></button>
        </div>
        <select
          className="in sirala" aria-label="Sırala" value={g.siralama.alan}
          onChange={(e) => { const alan = e.target.value as SiralamaAlani; eylem.gorunusSec({ siralama: { alan, azalan: alan === "tarih" || alan === "boyut" } }); }}
        >
          <option value="ad">Ada göre</option><option value="tarih">Tarihe göre</option><option value="boyut">Boyuta göre</option><option value="tur">Türe göre</option>
        </select>
        <button className="ib" onClick={() => eylem.gorunusSec({ siralama: { ...g.siralama, azalan: !g.siralama.azalan } })} aria-label={g.siralama.azalan ? "Azalan sıra; artana çevir" : "Artan sıra; azalana çevir"} title={g.siralama.azalan ? "Azalan sıra" : "Artan sıra"}>
          <Simge ad={g.siralama.azalan ? "sortDesc" : "sortAsc"} />
        </button>
        <button className="ib" onClick={() => eylem.gorunusSec({ ayrinti: !o.ayrinti })} aria-pressed={o.ayrinti} aria-label="Ayrıntı paneli" title={o.ayrinti ? "Ayrıntı panelini gizle" : "Ayrıntı panelini göster"}><Simge ad="panel" /></button>
      </div>
      <div className="aracSatir sarar">
        <button className="b bp bsm" onClick={() => eylem.ekle(false)}><Simge ad="upload" />Dosya ekle</button>
        <button className="b bs bsm" onClick={() => eylem.ekle(true)}><Simge ad="folderUp" />Klasör ekle</button>
        <button className="ib" onClick={o.yeniKlasor} aria-label="Yeni klasör" title="Yeni klasör (Ctrl+Shift+N)"><Simge ad="folderPlus" /></button>
        <span aria-hidden="true" className="ayrac" />
        <button className="ib" onClick={o.ac} disabled={!o.acilir} aria-label="Aç" title="Aç (Enter)"><Simge ad="eye" /></button>
        <button className="ib" onClick={o.aktar} disabled={!o.secili} aria-label="Dışa aktar" title="Dışa aktar"><Simge ad="download" /></button>
        <button className="ib" onClick={o.tasi} disabled={!o.secili} aria-label="Taşı" title="Taşı"><Simge ad="move" /></button>
        <button className="ib" onClick={o.adlandir} disabled={o.secili !== 1} aria-label="Yeniden adlandır" title="Yeniden adlandır (F2)"><Simge ad="pencil" /></button>
        <button className="ib ibd" onClick={o.copeAt} disabled={!o.secili} aria-label="Çöp kutusuna at" title="Çöp kutusuna at (Delete)"><Simge ad="trash" /></button>
        <div className="suzgecler" role="group" aria-label="Süzgeç">
          {SUZGECLER.map(([s, ad]) => <button key={s} className="chip" aria-pressed={o.suzgec === s} onClick={() => o.setSuzgec(s)}>{ad}</button>)}
        </div>
      </div>
    </div>
  );
}

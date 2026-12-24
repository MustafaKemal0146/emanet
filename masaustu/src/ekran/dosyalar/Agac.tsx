// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only
import { memo } from "react";
import { Simge } from "../ortak/Simge";
import type { AgacDugumu } from "./dizin";

interface Ozellik { agac: AgacDugumu[]; klasor: string | null; copte: boolean; copAdedi: number; git: (yol: string) => void; copuGoster: () => void }

/** Sol paneldeki klasör ağacı ve çöp kutusu. Klasörlere öğe bırakılabilir. */
export const Agac = memo(function Agac({ agac, klasor, copte, copAdedi, git, copuGoster }: Ozellik) {
  return (
    <nav className="agac" aria-label="Klasörler" data-kaydir="">
      <div className="agacBaslik">Klasörler</div>
      {agac.map((d) => {
        const bu = d.yol === klasor;
        return (
          <button key={d.yol} className={"tree" + (bu ? " secili" : "")} data-birak={d.yol} aria-current={bu ? "page" : undefined} onClick={() => git(d.yol)} style={{ paddingLeft: 8 + d.derinlik * 16 }} title={d.ad}>
            <Simge ad={d.yol === "/" ? "vault" : "folder"} />
            <span className="kirp esnek">{d.ad}</span>
            <span className="sayi">{d.adet}</span>
          </button>
        );
      })}
      <div className="agacAlt">
        <button className={"tree" + (copte ? " secili" : "")} aria-current={copte ? "page" : undefined} onClick={copuGoster} style={{ paddingLeft: 8 }}>
          <Simge ad="trash" />
          <span className="kirp esnek">Çöp kutusu</span>
          {copAdedi > 0 && <span className="sayi">{copAdedi}</span>}
        </button>
        <p>Klasör adları da şifrelidir; USB'de yalnızca .mkc dosyaları görünür.</p>
      </div>
    </nav>
  );
});

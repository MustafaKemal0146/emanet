// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only
import { Simge } from "../ortak/Simge";

/** Şifreli hücre motifi: 9×4 ızgara; ortası simgeye ayrılmıştır. 1 dolu, 0 soluk, boşluk yok. */
const DESEN = ["111001010", "000   000", "000   110", "000010100"];

export function BosKlasor({ arama, suzgec, kasaBos, ekle }: { arama: boolean; suzgec: boolean; kasaBos: boolean; ekle: () => void }) {
  const baslik = arama ? "Sonuç yok" : suzgec ? "Bu süzgeçte dosya yok" : kasaBos ? "Kasan boş" : "Bu klasör boş";
  return (
    <div className="bos an">
      <span className="bosDesen">
        <svg width="244" height="104" viewBox="0 0 244 104" aria-hidden="true">
          {DESEN.flatMap((satir, y) => [...satir].map((h, x) => h === " " ? null : (
            <rect key={x + "-" + y} x={x * 28} y={y * 28} width="20" height="20" rx="5" fill={h === "1" ? "#1D5BD8" : "#E3EDFF"} fillOpacity={h === "1" ? 0.55 : 1} />
          )))}
        </svg>
        <span className="bosSimge"><Simge ad={arama ? "search" : "folder"} sinif="ic40" /></span>
      </span>
      <b>{baslik}</b>
      <span>{arama ? "Başka bir kelime dene. Arama dosya adlarında yapılır, içerikte değil." : "Dosyaları buraya sürükle ya da Dosya ekle düğmesini kullan. Eklenen her dosya ayrı anahtarla şifrelenir."}</span>
      {!arama && <button className="b bp bsm" onClick={ekle}><Simge ad="upload" />Dosya ekle</button>}
    </div>
  );
}

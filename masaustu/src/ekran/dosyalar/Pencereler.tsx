// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only
// Dosya ekranının küçük pencereleri. İşlem hatası pencerede gösterilir; pencere ancak iş bitince kapanır.

import { useState, type FormEvent, type ReactNode } from "react";
import { hataYap, type Cakisma } from "../../api";
import { Pencere } from "../ortak/Pencere";
import { Simge } from "../ortak/Simge";
import { klasorAdi, uzantisiz, type AgacDugumu } from "./dizin";

/** Hata kodunun kullanıcıya görünen metni. */
export function hataMetni(e: unknown): string {
  const h = hataYap(e);
  if (h.kod === "zaten_var") return "Bu adda bir öğe zaten var.";
  if (h.kod === "gecersiz_ad") return "Bu ad kullanılamaz. / ve \\ işaretleri olmamalı.";
  return h.mesaj;
}

function useIslem(kapat: () => void) {
  const [mesgul, setMesgul] = useState(false);
  const [hata, setHata] = useState("");
  const yap = async (f: () => Promise<unknown>) => {
    if (mesgul) return;
    setMesgul(true); setHata("");
    try { await f(); kapat(); } catch (e) { setHata(hataMetni(e)); setMesgul(false); }
  };
  return { mesgul, hata, setHata, yap };
}

const Hata = ({ metin }: { metin: string }) => (metin ? <span role="alert" className="hata">{metin}</span> : null);

interface AdOzellik { baslik: string; etiket: string; ilk: string; not: string; dugme: string; kapat: () => void; kaydet: (ad: string) => Promise<unknown> }

/** Yeni klasör ve yeniden adlandırma. Uzantı korunsun diye yalnız ad kısmı seçili gelir. */
export function AdPenceresi(o: AdOzellik) {
  const [ad, setAd] = useState(o.ilk);
  const { mesgul, hata, setHata, yap } = useIslem(o.kapat);
  const kapali = mesgul || !ad.trim() || ad.trim() === o.ilk;
  const gonder = (e: FormEvent) => { e.preventDefault(); if (!kapali) void yap(() => o.kaydet(ad.trim())); };
  return (
    <Pencere etiketId="ad-baslik" genislik={470} kapat={o.kapat}>
      <form className="pencereIc" onSubmit={gonder}>
        <h2 id="ad-baslik">{o.baslik}</h2>
        <label><span className="lbl">{o.etiket}</span>
          <input
            className="in" data-ilk="" value={ad} spellCheck={false} autoComplete="off" onChange={(e) => { setAd(e.target.value); setHata(""); }}
            onFocus={(e) => e.target.setSelectionRange(0, uzantisiz(e.target.value).length)}
          />
        </label>
        <div className="soluk">{o.not}</div>
        <Hata metin={hata} />
        <div className="dugmeler"><button type="button" className="b bs" onClick={o.kapat}>Vazgeç</button><button className="b bp" disabled={kapali}>{o.dugme}</button></div>
      </form>
    </Pencere>
  );
}

/** Geri alınamayan işlem onayı; odak "Vazgeç"te başlar. */
export function SilmeOnayi({ baslik, children, dugme, kapat, onayla }: { baslik: string; children: ReactNode; dugme: string; kapat: () => void; onayla: () => Promise<unknown> }) {
  const { mesgul, hata, yap } = useIslem(kapat);
  return (
    <Pencere etiketId="sil-baslik" genislik={470} kapat={kapat}>
      <div className="pencereIc">
        <span className="yuvarlak kirmizi"><Simge ad="trash" sinif="" /></span>
        <h2 id="sil-baslik">{baslik}</h2>
        <p>{children}</p>
        <Hata metin={hata} />
        <div className="dugmeler"><button className="b bs" data-ilk="" onClick={kapat}>Vazgeç</button><button className="b bd" disabled={mesgul} onClick={() => void yap(onayla)}>{dugme}</button></div>
      </div>
    </Pencere>
  );
}

export function AktarmaPenceresi({ ne, hedef, hedefSec, kapat, onayla }: { ne: string; hedef: string; hedefSec: () => void; kapat: () => void; onayla: () => void }) {
  return (
    <Pencere etiketId="aktar-baslik" genislik={470} kapat={kapat}>
      <div className="pencereIc">
        <h2 id="aktar-baslik">Şifresiz kopya olarak dışa aktar</h2>
        <p>{ne} bu bilgisayara şifresiz olarak kaydedilecek.</p>
        <div className="uyari"><Simge ad="alert" sinif="" /><span>Dışa aktarılan kopya kasanın koruması dışındadır. İşin bitince silmeyi unutma.</span></div>
        <div><span className="lbl">Hedef klasör</span><div className="yanyana"><span className="in mono hedef">{hedef || "Seçilmedi"}</span><button className="b bs bsm" onClick={hedefSec}>Değiştir</button></div></div>
        <div className="dugmeler"><button className="b bs" onClick={kapat}>Vazgeç</button><button className="b bp" data-ilk="" onClick={() => { kapat(); onayla(); }}>Dışa aktar</button></div>
      </div>
    </Pencere>
  );
}

export function TasimaPenceresi({ baslik, agac, tasinabilir, kapat, tasi }: { baslik: string; agac: AgacDugumu[]; tasinabilir: (hedef: string) => boolean; kapat: () => void; tasi: (hedef: string) => Promise<unknown> }) {
  const [hedef, setHedef] = useState<string | null>(null);
  const { mesgul, hata, yap } = useIslem(kapat);
  return (
    <Pencere etiketId="tasi-baslik" genislik={470} kapat={kapat}>
      <div className="pencereIc">
        <h2 id="tasi-baslik">{baslik}</h2>
        <div role="radiogroup" aria-label="Hedef klasör" className="hedefler">
          {agac.map((d) => {
            const olur = tasinabilir(d.yol);
            return (
              <label key={d.yol} className={(hedef === d.yol ? "secili" : "") + (olur ? "" : " kapali")} style={{ paddingLeft: 8 + d.derinlik * 18 }}>
                <input type="radio" name="hedef" checked={hedef === d.yol} disabled={!olur} onChange={() => setHedef(d.yol)} />
                <Simge ad={d.yol === "/" ? "vault" : "folder"} /><span className="kirp">{d.ad}</span>
              </label>
            );
          })}
        </div>
        <Hata metin={hata} />
        <div className="dugmeler"><button className="b bs" onClick={kapat}>Vazgeç</button><button className="b bp" disabled={mesgul || hedef === null} onClick={() => void yap(() => tasi(hedef!))}>Buraya taşı</button></div>
      </div>
    </Pencere>
  );
}

const SECENEKLER: [Cakisma, string, string][] = [
  ["ikisi", "İkisini de tut", "Yeni dosyanın adına (2) eklenir."],
  ["degistir", "Kasadakini değiştir", "Kasadaki dosyanın yerine yenisi geçer; eskisi geri gelmez."],
  ["atla", "Atla", "Kasadaki dosya olduğu gibi kalır."],
];

/** Eklemede aynı adlı dosyalar çıkınca sorulur; o ana kadar çakışmayanlar eklenmiştir. */
export function CakismaPenceresi({ adlar, bitti }: { adlar: string[]; bitti: (c: Cakisma) => void }) {
  const [secim, setSecim] = useState<Cakisma>("ikisi");
  const ilk = adlar.slice(0, 4).map(klasorAdi);
  return (
    <Pencere etiketId="cakisma-baslik" genislik={490} kapat={() => bitti("atla")}>
      <div className="pencereIc">
        <h2 id="cakisma-baslik">{adlar.length === 1 ? ilk[0] + " kasada zaten var" : adlar.length + " dosya kasada zaten var"}</h2>
        {adlar.length > 1 && <p>{ilk.join(", ")}{adlar.length > ilk.length ? " ve " + (adlar.length - ilk.length) + " dosya daha" : ""}</p>}
        <div role="radiogroup" aria-labelledby="cakisma-baslik" className="secenekler">
          {SECENEKLER.map(([c, ad, not], i) => (
            <label key={c} className={secim === c ? "secili" : ""}>
              <input type="radio" name="cakisma" checked={secim === c} data-ilk={i === 0 ? "" : undefined} onChange={() => setSecim(c)} />
              <span><b>{ad}</b><span className="soluk">{not}</span></span>
            </label>
          ))}
        </div>
        <div className="dugmeler"><button className="b bp" onClick={() => bitti(secim)}>Devam et</button></div>
      </div>
    </Pencere>
  );
}

// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only
import { memo } from "react";
import type { KasaBilgisi, Tercihler } from "../../api";
import { boyut, gun, ICERIDE, SIMGE, TUR } from "../../bicim";
import { Simge } from "../ortak/Simge";
import { klasorAdi, konumMetni, type KasaDizini, type Kalem } from "./dizin";
import { KucukResim } from "./KucukResim";
import { kucukResimOlur } from "./resimYukleyici";

interface Ozellik {
  secilen: Kalem[];
  dizin: KasaDizini;
  klasor: string;
  bilgi: KasaBilgisi | null;
  tercihler: Tercihler | null;
  ac: () => void;
  aktar: () => void;
  tasi: () => void;
  adlandir: () => void;
  copeAt: () => void;
  temizle: () => void;
}

/** Şifreli dosyanın diskteki boyutu: 64 KiB'lık her parça 16 bayt etiket, başlık 40 bayt. */
function diskBoyutu(b: number, gizle: boolean): number {
  return gizle ? Math.ceil((b + 40) / 65536) * 65536 : b + 40 + Math.ceil(Math.max(b, 1) / 65536) * 16;
}

/** Sağ panel: seçim yoksa klasör, tek öğede önizleme ve bilgiler, çok öğede toplu işlemler. */
export const AyrintiPaneli = memo(function AyrintiPaneli(o: Ozellik) {
  return <aside className="ayrinti" aria-label="Ayrıntılar">{icerik(o)}</aside>;
});

function icerik(o: Ozellik) {
  const { secilen, dizin } = o;
  if (!secilen.length) {
    return (
      <div className="ayrintiIc">
        <span className="rozet"><Simge ad="folder" sinif="ic28" /></span>
        <div><div className="ayrintiAd">{klasorAdi(o.klasor)}</div><div className="soluk">{dizin.adet(o.klasor)} öğe · {boyut(dizin.toplam(o.klasor).boyut)}</div></div>
        <div className="birakKutusu">
          <Simge ad="upload" sinif="ic28" />
          <b>Dosyaları buraya sürükle</b>
          <span>Bırakılan dosyalar şifrelenerek bu klasöre eklenir. Asılları yerinde kalır.</span>
        </div>
        <dl className="kisayollar">
          <dt>Çift tık, Enter</dt><dd>Aç</dd>
          <dt>Ctrl, Shift + tık</dt><dd>Çoklu seçim</dd>
          <dt>Sürükle</dt><dd>Klasöre taşı</dd>
          <dt>F2</dt><dd>Yeniden adlandır</dd>
          <dt>Delete</dt><dd>Çöp kutusuna at</dd>
          <dt>Shift + Delete</dt><dd>Kalıcı sil</dd>
        </dl>
      </div>
    );
  }
  if (secilen.length > 1) {
    return (
      <div className="ayrintiIc">
        <span className="rozet dolu">{secilen.length}</span>
        <div><div className="ayrintiAd">{secilen.length} öğe seçildi</div><div className="soluk">Toplam {boyut(dizin.secimToplami(secilen).boyut)}</div></div>
        <button className="b bs bsm" onClick={o.aktar}><Simge ad="download" />Seçilenleri dışa aktar</button>
        <button className="b bs bsm" onClick={o.tasi}><Simge ad="move" />Başka klasöre taşı</button>
        <button className="b bs bsm kirmizi" onClick={o.copeAt}><Simge ad="trash" />Çöp kutusuna at</button>
        <button className="lnk" onClick={o.temizle}>Seçimi kaldır</button>
      </div>
    );
  }
  const k = secilen[0];
  if (k.klasor) {
    const t = dizin.toplam(k.yol);
    return (
      <div className="ayrintiIc">
        <span className="rozet"><Simge ad="folder" sinif="ic28" /></span>
        <div><div className="ayrintiAd">{k.ad}</div><div className="soluk">{dizin.adet(k.yol)} öğe · {t.dosya} dosya · {boyut(t.boyut)}</div></div>
        <div className="ikili"><button className="b bp bsm" onClick={o.ac}>Klasörü aç</button><button className="b bs bsm" onClick={o.adlandir}>Yeniden adlandır</button></div>
        <button className="b bs bsm" onClick={o.aktar}><Simge ad="download" />Klasörü dışa aktar</button>
        <div className="ikili altli">
          <button className="b bg bsm" onClick={o.tasi}><Simge ad="move" />Taşı</button>
          <button className="b bg bsm kirmizi" onClick={o.copeAt}><Simge ad="trash" />Sil</button>
        </div>
      </div>
    );
  }
  const acilir = !!ICERIDE[k.tur], tur = TUR[k.tur] || "Dosya", td = o.tercihler?.son_tarama;
  return (
    <div className="ayrintiIc">
      <button className="onizleme" onClick={o.ac} disabled={!acilir} aria-label={"Aç: " + k.ad}>
        {kucukResimOlur(k) ? <KucukResim key={k.yol} kalem={k} boyut={258} simge="ic40" /> : <Simge ad={SIMGE[k.tur] || "file"} sinif="ic40" />}
      </button>
      <div><div className="ayrintiAd">{k.ad}</div><div className="soluk">{tur} · {boyut(k.boyut)}</div></div>
      <div className="ikili">
        <button className="b bp bsm" onClick={o.ac} disabled={!acilir}><Simge ad="eye" />Aç</button>
        <button className="b bs bsm" onClick={o.aktar}><Simge ad="download" />Dışa aktar</button>
      </div>
      {!acilir && <div className="not">Bu tür uygulama içinde açılmaz. Dışa aktarıp kendi programında açabilirsin.</div>}
      <dl className="kv dar">
        <dt>Konum</dt><dd>{konumMetni(k.ust)}</dd>
        <dt>Değiştirilme</dt><dd>{gun(k.tarih)}</dd>
        <dt>Kasadaki boyutu</dt><dd>{boyut(diskBoyutu(k.boyut, !!o.bilgi?.boyut_gizleme))}</dd>
        <dt>Şifreleme</dt><dd>XChaCha20-Poly1305; adı da şifreli</dd>
        <dt>Bütünlük</dt><dd>{td ? "Son denetim · " + gun(td) : "Henüz denetlenmedi"}</dd>
      </dl>
      <div className="ikili altli">
        <button className="b bg bsm" onClick={o.adlandir}><Simge ad="pencil" />Ad</button>
        <button className="b bg bsm" onClick={o.tasi}><Simge ad="move" />Taşı</button>
        <button className="b bg bsm kirmizi" onClick={o.copeAt}><Simge ad="trash" />Sil</button>
      </div>
    </div>
  );
}

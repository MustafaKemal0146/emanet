// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only
// Dosya ekranı: ağaç, araç çubuğu, liste, ayrıntı paneli, çöp kutusu ve pencereler. Mantığın saf
// parçaları dizin, secim, gezinme, yerlesim ve islemler dosyalarındadır.

import { memo, useCallback, useEffect, useMemo, useRef, useState } from "react";
import { api } from "../../api";
import { boyut, ICERIDE, TUR } from "../../bicim";
import { pencereAcik } from "../ortak/Pencere";
import { Simge } from "../ortak/Simge";
import { Agac } from "./Agac";
import { AracCubugu } from "./AracCubugu";
import { AyrintiPaneli } from "./AyrintiPaneli";
import { BosKlasor } from "./BosKlasor";
import { CopKutusu } from "./CopKutusu";
import { klasorAdi, type Kalem, type Suzgec } from "./dizin";
import { gelinenKlasor, kisayol, ustKlasor, type Komut } from "./gezinme";
import { Goruntuleyici } from "./Goruntuleyici";
import { coptekiKimlikler, enUsttekiler, kismiIleti, tasinacaklar } from "./islemler";
import { useGenis, useSabit } from "./kancalar";
import { Kuyruk } from "./Kuyruk";
import { Liste, type ListeKolu } from "./Liste";
import { AdPenceresi, AktarmaPenceresi, hataMetni, SilmeOnayi, TasimaPenceresi } from "./Pencereler";
import { SagTikMenusu, type MenuOgesi } from "./SagTikMenusu";
import { BOS_SECIM, degistir, hepsi, okla, tekSec, temizle, uzlastir, type Secim } from "./secim";
import type { DosyaEkraniOzellikleri } from "./turler";
import "./dosyalar.css";

type PencereDurumu =
  | { tur: "goruntule" | "adlandir"; yol: string }
  | { tur: "aktar" | "kaliciSil" | "tasi"; yollar: string[] }
  | { tur: "yeniKlasor" }
  | null;

const tasinabilir = (yollar: string[], hedef: string) => tasinacaklar(yollar, hedef).length > 0;

export const DosyaEkrani = memo(function DosyaEkrani(o: DosyaEkraniOzellikleri) {
  const { dizin, klasor, arama, copte, gorunus, eylem } = o;
  const [suzgec, setSuzgec] = useState<Suzgec>("hepsi");
  const [ham, setHam] = useState<Secim>(BOS_SECIM);
  const [pencere, setPencere] = useState<PencereDurumu>(null);
  const [menu, setMenu] = useState<{ x: number; y: number; bos: boolean } | null>(null);
  const liste = useRef<ListeKolu>(null);
  const mesgul = useRef(false);
  const aramada = !!arama.trim();
  const genis = useGenis();
  const ayrinti = gorunus.ayrinti ?? genis;

  const kalemler = useMemo(() => dizin.listele(klasor, arama, suzgec, gorunus.siralama), [dizin, klasor, arama, suzgec, gorunus.siralama]);
  const sira = useMemo(() => kalemler.map((k) => k.yol), [kalemler]);
  // Silinen ya da süzgeçle gizlenen öğe seçili kalmaz: görünmeyen bir şeye işlem yapılmaz.
  const secim = useMemo(() => uzlastir(ham, sira), [ham, sira]);
  const setSecim = useCallback((f: (s: Secim) => Secim) => setHam((s) => f(uzlastir(s, sira))), [sira]);
  const secilen = useMemo(() => [...secim.secili].map((y) => dizin.bul(y)).filter((k): k is Kalem => !!k), [secim.secili, dizin]);
  const yollar = useMemo(() => enUsttekiler(secilen.map((k) => k.yol)), [secilen]);
  const tek = secilen.length === 1 ? secilen[0] : null;

  // Klasör ya da arama değişince seçim boşalır; üst klasöre çıkıldıysa gelinen klasör seçilir.
  const oncekiKlasor = useRef(klasor);
  const secilecek = useRef<string | null>(null);
  useEffect(() => {
    const gelinen = aramada ? null : gelinenKlasor(oncekiKlasor.current, klasor);
    oncekiKlasor.current = klasor;
    setHam(gelinen ? tekSec(gelinen) : BOS_SECIM);
    secilecek.current = gelinen;
    setMenu(null);
  }, [klasor, arama, aramada, copte]);
  useEffect(() => {
    const y = secilecek.current;
    if (y === null) return;
    const i = sira.indexOf(y);
    if (i < 0) return;
    secilecek.current = null;
    setHam(tekSec(y));
    liste.current?.goster(i);
  }, [sira, ham]);

  // ── işlemler ────────────────────────────────────────────────────────────

  /** Toplu işlem: başarısız olsa da liste yenilenir, sonuç bildirilir. Süren iş varken yenisi başlamaz. */
  const yurut = async (is: () => Promise<{ ileti: string; geriAl?: () => void }>, ne: string) => {
    if (mesgul.current) return;
    mesgul.current = true;
    try {
      let b: { ileti: string; geriAl?: () => void };
      try { b = await is(); } catch (e) { b = { ileti: ne + ": " + hataMetni(e) }; }
      await eylem.yenile();
      eylem.bildir({ ileti: b.ileti, eylem: b.geriAl && { etiket: "Geri al", yap: b.geriAl } });
    } finally { mesgul.current = false; }
  };

  const copeAt = (y: string[]) => {
    if (!y.length) return;
    void yurut(async () => {
      const s = await api.copeAt(y);
      return { ileti: kismiIleti(s, "çöp kutusuna atıldı", "çöpe atılamadı"), geriAl: s.tamam.length ? () => geriAl(s.tamam) : undefined };
    }, "Çöpe atılamadı");
  };
  const geriAl = (y: string[]) => void yurut(async () => {
    const idler = coptekiKimlikler(await api.copListesi(), y);
    if (!idler.length) return { ileti: "Öğeler çöp kutusunda bulunamadı." };
    return { ileti: kismiIleti(await api.coptenGeriAl(idler), "geri alındı", "geri alınamadı") };
  }, "Geri alınamadı");
  const tasi = useSabit((y: string[], hedef: string) => {
    const t = tasinacaklar(enUsttekiler(y), hedef);
    if (!t.length) return Promise.resolve();
    return yurut(async () => ({ ileti: kismiIleti(await api.tasi(t, hedef), klasorAdi(hedef) + " klasörüne taşındı", "taşınamadı") }), "Taşınamadı");
  });
  const kaliciSil = (y: string[]) => yurut(async () => ({ ileti: kismiIleti(await api.sil(y), "kalıcı olarak silindi", "silinemedi") }), "Silinemedi");
  const aktar = (y: string[]) => {
    if (!y.length) return;
    if (o.tercihler?.aktarma_uyarisi !== false) setPencere({ tur: "aktar", yollar: y });
    else { setPencere(null); eylem.disaAktar(y); }
  };
  const ac = useSabit((k: Kalem) => {
    if (k.klasor) eylem.git(k.yol);
    else if (ICERIDE[k.tur]) { setHam(tekSec(k.yol)); setPencere({ tur: "goruntule", yol: k.yol }); }
    else eylem.bildir({ ileti: (k.tur === "bin" ? "Bu tür" : TUR[k.tur]) + " dosyalar uygulama içinde açılmaz. Dışa aktararak açabilirsin." });
  });
  const adlandir = () => { if (tek) setPencere({ tur: "adlandir", yol: tek.yol }); };
  const yeniKlasor = () => { if (!aramada) setPencere({ tur: "yeniKlasor" }); else { eylem.aramayiTemizle(); setPencere({ tur: "yeniKlasor" }); } };
  const pencereKapat = useCallback(() => setPencere(null), []);
  const menuKapat = useCallback(() => setMenu(null), []);
  /** Yeni ya da adı değişen öğe, liste yenilenince seçilip gösterilir. */
  const sonraSec = async (f: () => Promise<string>) => {
    try { secilecek.current = await f(); } finally { await eylem.yenile(); }
  };

  // ── klavye ve fare düğmeleri ────────────────────────────────────────────

  const uygula = (k: Komut): boolean => {
    switch (k.tur) {
      case "ok": {
        if (!liste.current) return false;
        const i = liste.current.hedef(secim.imlec === null ? -1 : sira.indexOf(secim.imlec), k.tus);
        setSecim((s) => okla(s, sira, i, k.shift, k.ctrl));
        liste.current.goster(i);
        liste.current.odaklan();
        return true;
      }
      case "ac": {
        const x = tek ?? (secim.imlec ? dizin.bul(secim.imlec) : undefined);
        if (x && secilen.length <= 1) ac(x);
        return true;
      }
      case "imleciSec": if (secim.imlec) setSecim((s) => degistir(s, s.imlec!)); return true;
      case "adlandir": adlandir(); return true;
      case "cop": copeAt(yollar); return true;
      case "kaliciSil": if (yollar.length) setPencere({ tur: "kaliciSil", yollar }); return true;
      case "hepsi": setSecim((s) => hepsi(s, sira)); return true;
      case "temizle": setSecim(temizle); return true;
      case "yeniKlasor": yeniKlasor(); return true;
      case "ust": {
        if (aramada) { eylem.aramayiTemizle(); return true; }
        const u = ustKlasor(klasor);
        if (u !== null) eylem.git(u);
        return true;
      }
      default: return ortakKomut(k);
    }
  };
  const ortakKomut = (k: Komut): boolean => {
    if (k.tur === "geri") eylem.geri();
    else if (k.tur === "ileri") eylem.ileri();
    else if (k.tur === "ara") { const q = document.getElementById("q") as HTMLInputElement | null; q?.focus(); q?.select(); }
    else return false;
    return true;
  };
  const tusla = useSabit((e: KeyboardEvent) => {
    if (e.defaultPrevented) return;
    const h = e.target as HTMLElement;
    const yaziyor = !!h.closest?.("textarea,select,[contenteditable='true'],input:not([type=checkbox]):not([type=radio])");
    const k = kisayol(e, { yaziyor, pencere: menu !== null || pencereAcik(), listede: h === document.body || !!h.closest?.("[data-liste]") });
    if (k && (copte ? ortakKomut(k) : uygula(k))) e.preventDefault();
  });
  const fareDugmesi = useSabit((e: MouseEvent) => {
    if (e.button !== 3 && e.button !== 4) return;
    e.preventDefault(); // web görünümünün kendi geri/ilerisi çalışmasın
    if (e.type !== "mouseup" || pencereAcik()) return;
    if (e.button === 3) eylem.geri(); else eylem.ileri();
  });
  useEffect(() => {
    window.addEventListener("keydown", tusla);
    window.addEventListener("mousedown", fareDugmesi);
    window.addEventListener("mouseup", fareDugmesi);
    return () => {
      window.removeEventListener("keydown", tusla);
      window.removeEventListener("mousedown", fareDugmesi);
      window.removeEventListener("mouseup", fareDugmesi);
    };
  }, [tusla, fareDugmesi]);

  // ── menü ────────────────────────────────────────────────────────────────

  const menuAc = useSabit((x: number, y: number, k: Kalem | null) => {
    if (k && !secim.secili.has(k.yol)) setSecim(() => tekSec(k.yol));
    if (!k) {
      // Klavyenin menü tuşu imleçteki öğe için açar.
      const i = x === 0 && y === 0 && secilen.length ? sira.indexOf(secilen[0].yol) : -1;
      if (i >= 0) { const p = liste.current!.yer(i); setMenu({ ...p, bos: false }); return; }
      setSecim(temizle);
    }
    setMenu({ x, y, bos: !k });
  });
  const menuOgeleri = (): MenuOgesi[] => {
    if (menu?.bos) {
      return [
        { ad: "Dosya ekle…", simge: "upload", yap: () => eylem.ekle(false) },
        { ad: "Klasör ekle…", simge: "folderUp", yap: () => eylem.ekle(true) },
        { ad: "Yeni klasör…", simge: "folderPlus", yap: yeniKlasor },
        "ayrac",
        { ad: "Tümünü seç", simge: "check", tus: "Ctrl+A", kapali: !sira.length, yap: () => setSecim((s) => hepsi(s, sira)) },
      ];
    }
    return [
      { ad: "Aç", simge: "eye", tus: "Enter", kapali: !tek || !(tek.klasor || ICERIDE[tek.tur]), yap: () => { if (tek) ac(tek); } },
      { ad: "Dışa aktar…", simge: "download", yap: () => aktar(yollar) },
      { ad: "Taşı…", simge: "move", yap: () => setPencere({ tur: "tasi", yollar }) },
      { ad: "Yeniden adlandır", simge: "pencil", tus: "F2", kapali: !tek, yap: adlandir },
      "ayrac",
      { ad: "Çöp kutusuna at", simge: "trash", tus: "Del", yap: () => copeAt(yollar) },
      { ad: "Kalıcı sil…", simge: "trash", kirmizi: true, yap: () => setPencere({ tur: "kaliciSil", yollar }) },
    ];
  };

  // ── çizim ───────────────────────────────────────────────────────────────

  const gosterilen = pencere?.tur === "goruntule" ? dizin.bul(pencere.yol) : undefined;
  const acilabilen = useMemo(() => kalemler.filter((k) => ICERIDE[k.tur]), [kalemler]);
  const adlar = (y: string[]) => (y.length === 1 ? klasorAdi(y[0]) : y.length + " öğe");
  const paneldekiler = {
    ac: useSabit(() => { if (tek) ac(tek); }), aktar: useSabit(() => aktar(yollar)), tasi: useSabit(() => { if (yollar.length) setPencere({ tur: "tasi", yollar }); }),
    adlandir: useSabit(adlandir), copeAt: useSabit(() => copeAt(yollar)),
  };
  const secimiTemizle = useSabit(() => setSecim(temizle));
  const hepsiniDegistir = useSabit(() => setSecim((s) => (s.secili.size >= sira.length ? temizle(s) : hepsi(s, sira))));
  const setSiralama = useSabit((siralama: typeof gorunus.siralama) => eylem.gorunusSec({ siralama }));

  return (
    <div className="dosyaEkrani">
      <Agac agac={dizin.agac} klasor={aramada || copte ? null : klasor} copte={copte} copAdedi={o.cop.length} git={eylem.git} copuGoster={eylem.copuGoster} />
      {copte ? <CopKutusu cop={o.cop} eylem={eylem} /> : <>
        <div className="orta">
          <AracCubugu
            klasor={klasor} geriVar={o.geriVar} ileriVar={o.ileriVar} gorunus={gorunus} suzgec={suzgec} setSuzgec={setSuzgec}
            secili={secilen.length} acilir={!!tek && (tek.klasor || !!ICERIDE[tek.tur])} ayrinti={ayrinti} eylem={eylem} yeniKlasor={yeniKlasor} {...paneldekiler}
          />
          {o.yarim > 0 && !aramada && klasor === "/" && (
            <div className="bant pop">
              <Simge ad="info" sinif="" />
              <span className="esnek"><b>Yarım kalan {o.yarim} işlem bulundu.</b> Bir ekleme ya da silme sırasında USB çıkarılmış olabilir. Tam denetim yarım kalanları toparlar.</span>
              <button className="b bp bsm" onClick={eylem.tamDenetim}>Tam denetim yap</button>
            </div>
          )}
          {aramada && <div className="aramaBilgi"><span>“{arama}” için <b>{kalemler.length}</b> sonuç, tüm kasada</span><button className="lnk" onClick={eylem.aramayiTemizle}>Aramayı temizle</button></div>}
          <div className="listeKabi">
            <Liste
              ref={liste} kalemler={kalemler} sira={sira} dizin={dizin} izgara={gorunus.izgara} resimBoyu={gorunus.resimBoyu} secim={secim} aramada={aramada}
              uzanti={o.tercihler?.uzanti_goster !== false} siralama={gorunus.siralama} klasor={klasor} setSecim={setSecim} setSiralama={setSiralama}
              ac={ac} menu={menuAc} tasinabilir={tasinabilir} tasi={tasi} hepsiniDegistir={hepsiniDegistir}
            />
            {!kalemler.length && <BosKlasor arama={aramada} suzgec={suzgec !== "hepsi"} kasaBos={!dizin.kalemler.length} ekle={() => eylem.ekle(false)} />}
          </div>
          <div className="durumCubugu">
            <span>{kalemler.length} {aramada ? "sonuç" : "öğe"}</span>
            {secilen.length > 0 && <span role="status">{secilen.length} seçili · {boyut(dizin.secimToplami(secilen).boyut)}</span>}
            <span className="sonda"><Simge ad="shield" />Tümü XChaCha20-Poly1305 ile şifreli</span>
            {gorunus.izgara && (
              <input
                type="range" className="kaydirici" min={72} max={256} step={8} value={gorunus.resimBoyu}
                onChange={(e) => eylem.gorunusSec({ resimBoyu: Number(e.target.value) })} aria-label="Küçük resim boyutu" title="Küçük resim boyutu"
              />
            )}
          </div>
          <Kuyruk satirlar={o.kuyruk} ekleniyor={o.ekleniyor} iptalEdiliyor={o.iptalEdiliyor} iptal={eylem.eklemeyiIptalEt} />
          {o.disaridan && (
            <div className="birakPerde fd">
              <span className="yuvarlak dolu"><Simge ad="upload" sinif="ic28" /></span>
              <b>Bırak, şifreleyip kasaya ekleyelim</b><span>Hedef: {klasorAdi(klasor)}</span>
            </div>
          )}
        </div>
        {ayrinti && <AyrintiPaneli secilen={secilen} dizin={dizin} klasor={klasor} bilgi={o.bilgi} tercihler={o.tercihler} temizle={secimiTemizle} {...paneldekiler} />}
      </>}

      {menu && <SagTikMenusu x={menu.x} y={menu.y} baslik={menu.bos ? klasorAdi(klasor) : tek ? tek.ad : secilen.length + " öğe seçili"} ogeler={menuOgeleri()} kapat={menuKapat} />}
      {gosterilen && (
        <Goruntuleyici kalem={gosterilen} dizi={acilabilen} kapat={pencereKapat} aktar={(k) => aktar([k.yol])} oynatma={eylem.oynatma}
          git={(k) => { setHam(tekSec(k.yol)); setPencere({ tur: "goruntule", yol: k.yol }); liste.current?.goster(sira.indexOf(k.yol)); }} />
      )}
      {pencere?.tur === "aktar" && <AktarmaPenceresi ne={adlar(pencere.yollar)} hedef={o.aktarmaKlasoru} hedefSec={eylem.aktarmaKlasoruSec} kapat={pencereKapat} onayla={() => eylem.disaAktar(pencere.yollar)} />}
      {pencere?.tur === "kaliciSil" && (
        <SilmeOnayi baslik={adlar(pencere.yollar) + " kalıcı olarak silinsin mi?"} dugme="Kalıcı olarak sil" kapat={pencereKapat} onayla={() => kaliciSil(pencere.yollar)}>
          Çöp kutusuna gitmez: şifreli kopyası USB'den kaldırılır ve geri getirilemez.
        </SilmeOnayi>
      )}
      {pencere?.tur === "tasi" && <TasimaPenceresi baslik={adlar(pencere.yollar) + " nereye taşınsın?"} agac={dizin.agac} tasinabilir={(h) => tasinabilir(pencere.yollar, h)} kapat={pencereKapat} tasi={(h) => tasi(pencere.yollar, h)} />}
      {pencere?.tur === "adlandir" && (
        <AdPenceresi baslik="Yeniden adlandır" etiket="Yeni ad" ilk={klasorAdi(pencere.yol)} not="Ad kasanın içinde şifreli tutulur; USB'deki .mkc dosyasının adı değişmez." dugme="Kaydet" kapat={pencereKapat}
          kaydet={(ad) => sonraSec(() => api.yenidenAdlandir(pencere.yol, ad))} />
      )}
      {pencere?.tur === "yeniKlasor" && (
        <AdPenceresi baslik="Yeni klasör" etiket="Klasör adı" ilk="" not={"Konum: " + klasorAdi(klasor)} dugme="Oluştur" kapat={pencereKapat}
          kaydet={(ad) => sonraSec(() => api.klasorOlustur(klasor, ad))} />
      )}
    </div>
  );
});

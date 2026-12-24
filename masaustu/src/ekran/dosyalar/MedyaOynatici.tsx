// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only
// Video ve ses oynatıcı. Kaynak yolu ve hata kararları medya.ts'tedir.

import { useEffect, useImperativeHandle, useRef, useState, type Ref } from "react";
import { api, hataYap, type AcikMedya } from "../../api";
import { boyut, oynatmaSuresi } from "../../bicim";
import { Simge } from "../ortak/Simge";
import type { Kalem } from "./dizin";
import { useSabit } from "./kancalar";
import { BLOB_SINIRI, blobOku, hataSonrasi, medyayiBirak, protokolBildir, protokolDurumu, type Yol } from "./medya";

const HIZLAR = [0.5, 0.75, 1, 1.25, 1.5, 2];

export interface OynaticiKolu { oynat: () => void; atla: (sn: number) => void; sustur: () => void }

interface Ozellik {
  ref: Ref<OynaticiKolu>;
  kalem: Kalem;
  video: boolean;
  oynatma: (suruyor: boolean) => void;
  hata: (metin: string) => void;
  tamEkran: () => void;
}

/** Bir video ya da ses dosyası; başka dosyaya geçilince `key` ile baştan kurulur. */
export function MedyaOynatici({ ref, kalem, video, oynatma, hata, tamEkran }: Ozellik) {
  const el = useRef<HTMLMediaElement | null>(null);
  const [kaynak, setKaynak] = useState<{ adres: string; yol: Yol } | null>(null);
  const [oran, setOran] = useState<number | null>(null);
  const [oynuyor, setOynuyor] = useState(false);
  const [zaman, setZaman] = useState(0);
  const [sure, setSure] = useState(NaN);
  const [ses, setSes] = useState(1);
  const [sessiz, setSessiz] = useState(false);
  const [hiz, setHiz] = useState(1);
  const acik = useRef<{ medya: AcikMedya; iptal: AbortController } | null>(null);
  const bildir = useSabit(oynatma);
  const hataVer = useSabit(hata);

  const blobaGec = useSabit(async (): Promise<void> => {
    const a = acik.current;
    if (!a) return;
    setOran(0);
    try {
      const b = await blobOku(a.medya, a.iptal.signal, setOran);
      if (!b) return;
      setOran(null);
      setKaynak({ adres: URL.createObjectURL(b), yol: "blob" });
    } catch (e) {
      if (!a.iptal.signal.aborted) hataVer("Dosya okunamadı: " + hataYap(e).mesaj);
    }
  });

  useEffect(() => {
    const iptal = new AbortController();
    api.medyaAc(kalem.yol).then((m) => {
      if (iptal.signal.aborted) { void api.medyaKapat(m.jeton).catch(() => undefined); return; }
      acik.current = { medya: m, iptal };
      if (protokolDurumu() !== "calismiyor") setKaynak({ adres: api.medyaAdresi(m.jeton), yol: "protokol" });
      else if (m.boyut > BLOB_SINIRI) hataVer(buyukMetni(m.boyut));
      else void blobaGec();
    }).catch((e) => { if (!iptal.signal.aborted) hataVer("Dosya açılamadı: " + hataYap(e).mesaj); });
    return () => {
      iptal.abort();
      bildir(false);
      if (acik.current) void api.medyaKapat(acik.current.medya.jeton).catch(() => undefined);
      acik.current = null;
    };
  }, [kalem.yol, blobaGec, bildir, hataVer]);

  // Kaynak değişince ya da oynatıcı kapanınca eski veri durdurulup bırakılır.
  useEffect(() => {
    const e = el.current;
    if (!kaynak || !e) return;
    e.src = kaynak.adres;
    void e.play().catch(() => undefined);
    return () => {
      medyayiBirak(e);
      if (kaynak.yol === "blob") URL.revokeObjectURL(kaynak.adres);
    };
  }, [kaynak]);

  const hatada = () => {
    const a = acik.current, e = el.current;
    if (!a || !e || !kaynak || !e.getAttribute("src")) return;
    durdu();
    const s = hataSonrasi(kaynak.yol, protokolDurumu(), !!e.canPlayType(a.medya.mime), a.medya.boyut);
    if (s === "blob") { setKaynak(null); void blobaGec(); }
    else hataVer(s === "buyuk" ? buyukMetni(a.medya.boyut) : codecMetni(video));
  };
  const hazir = () => {
    const e = el.current!;
    setSure(e.duration);
    e.playbackRate = hiz;
    if (kaynak) protokolBildir(kaynak.yol === "protokol" ? "calisiyor" : protokolDurumu() === "calisiyor" ? "calisiyor" : "calismiyor");
    // Sesi çözülen ama görüntüsü çözülemeyen video siyah ekranla oynamasın.
    if (video && !(e as HTMLVideoElement).videoWidth) hataVer(codecMetni(true));
  };
  const durdu = () => { setOynuyor(false); bildir(false); };
  const oynat = () => {
    const e = el.current;
    if (!e || !kaynak) return;
    if (e.paused) void e.play().catch(() => undefined); else e.pause();
  };
  const git = (sn: number) => {
    const e = el.current;
    if (!e || !kaynak) return;
    e.currentTime = Math.max(0, Number.isFinite(e.duration) ? Math.min(sn, e.duration) : sn);
    setZaman(e.currentTime);
  };
  const atla = (sn: number) => { if (el.current) git(el.current.currentTime + sn); };
  const sustur = () => { const e = el.current; if (e) e.muted = !e.muted; };
  useImperativeHandle(ref, () => ({ oynat, atla, sustur }));

  const olaylar = {
    ref: (e: HTMLMediaElement | null) => { if (e) el.current = e; },
    onError: hatada, onLoadedMetadata: hazir,
    onDurationChange: () => setSure(el.current!.duration),
    onTimeUpdate: () => setZaman(el.current!.currentTime),
    onPlaying: () => { setOynuyor(true); bildir(true); },
    onPause: durdu, onEnded: durdu,
    onVolumeChange: () => { setSes(el.current!.volume); setSessiz(el.current!.muted); },
  };
  const bilinen = Number.isFinite(sure) && sure > 0;

  return (
    <div className="oynatici">
      <div className="sahne" onClick={oynat} onDoubleClick={video ? tamEkran : undefined}>
        {video
          ? <video {...olaylar} playsInline disablePictureInPicture disableRemotePlayback aria-label={kalem.ad} />
          : <><audio {...olaylar} aria-label={kalem.ad} /><span className="sesSimge"><Simge ad="note" sinif="ic40" /></span></>}
        {!kaynak && (
          <div className="sahneBilgi" role="status">
            <span className="spin cark" />
            {oran === null ? "Açılıyor…" : <>Belleğe alınıyor · %{Math.round(oran * 100)}<span className="bar"><span className="stripe" style={{ width: oran * 100 + "%" }} /></span></>}
          </div>
        )}
      </div>
      <div className="denetim">
        <button className="od" onClick={oynat} disabled={!kaynak} aria-label={oynuyor ? "Duraklat" : "Oynat"} title={oynuyor ? "Duraklat (Boşluk)" : "Oynat (Boşluk)"}><Simge ad={oynuyor ? "pause" : "play"} sinif="" /></button>
        <button className="od" onClick={() => atla(-10)} disabled={!kaynak} aria-label="10 saniye geri" title="10 saniye geri (J)"><Simge ad="back10" sinif="" /></button>
        <button className="od" onClick={() => atla(10)} disabled={!kaynak} aria-label="10 saniye ileri" title="10 saniye ileri (L)"><Simge ad="fwd10" sinif="" /></button>
        <span className="mono sureler">{oynatmaSuresi(zaman)} / {oynatmaSuresi(sure)}</span>
        <input type="range" className="kaydirici esnek" min={0} max={bilinen ? sure : 1} step={0.1} value={bilinen ? Math.min(zaman, sure) : 0} disabled={!bilinen} onChange={(e) => git(Number(e.target.value))} aria-label="Konum" aria-valuetext={oynatmaSuresi(zaman)} />
        <button className="od" onClick={sustur} aria-label={sessiz ? "Sesi aç" : "Sesi kapat"} title="Sesi aç/kapat (M)"><Simge ad={sessiz || ses === 0 ? "volX" : "vol"} sinif="" /></button>
        <input type="range" className="kaydirici sesK" min={0} max={1} step={0.05} value={sessiz ? 0 : ses} onChange={(e) => { const m = el.current; if (m) { m.volume = Number(e.target.value); m.muted = false; } }} aria-label="Ses düzeyi" />
        <select className="hizSec" value={hiz} aria-label="Oynatma hızı" title="Oynatma hızı" onChange={(e) => { const h = Number(e.target.value); setHiz(h); if (el.current) el.current.playbackRate = h; }}>
          {HIZLAR.map((h) => <option key={h} value={h}>{String(h).replace(".", ",")}×</option>)}
        </select>
        {video && <button className="od" onClick={tamEkran} aria-label="Tam ekran" title="Tam ekran (F)"><Simge ad="full" sinif="" /></button>}
      </div>
    </div>
  );
}

function codecMetni(video: boolean): string {
  return "Bu " + (video ? "videoyu" : "ses dosyasını") + " çözecek bileşen (codec) bu bilgisayarda yok ya da dosya bozuk. Dışa aktarıp kendi oynatıcında açabilirsin.";
}
function buyukMetni(b: number): string {
  return "Bu sistemde medya oynatılırken belleğe alınıyor; " + boyut(b) + " bunun için çok büyük (en çok " + boyut(BLOB_SINIRI) + "). Dışa aktarıp kendi oynatıcında açabilirsin.";
}

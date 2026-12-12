// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only
// Uygulamanın bütün ekran mantığı. Görünüm onaylı maketten üretilen Gorunum.tsx'tir; burada
// yalnızca durum tutulur ve Rust komutları çağrılır. Şifreleme, anahtarlar ve şifreler
// JavaScript'te işlenmez: şifre girildiği anda Rust'a gönderilir ve alan temizlenir.

import { Component } from "react";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { downloadDir } from "@tauri-apps/api/path";
import { open as acPenceresi, save as kaydetPenceresi } from "@tauri-apps/plugin-dialog";
import {
  api, hataYap, type AcilisOzeti, type Durum, type Etkinlik, type Ilerleme, type KasaBilgisi,
  type Oge, type ProgramDurumu, type Seviye, type SeviyeTahmini, type SifreGucu, type Sistem,
  type Surucu, type Tercihler,
} from "../api";
import { anahtarTemiz, boyut, CINS, gun, ICERIDE, kisaSure, kucuk, MIME, SIMGE, TUR, turu, ust, zaman } from "../bicim";
import { Gorunum } from "./Gorunum";
import { IC } from "./simgeler";

const LV = [5, 10, 20, 40, 60];
const APP = ["genel", "dosya", "etkinlik", "guvenlik", "bakim", "ayar"];
const ML = ["Çok zayıf", "Zayıf", "Orta", "İyi", "Güçlü"];
const MCo = ["#B42318", "#B45309", "#B45309", "#1D5BD8", "#1D5BD8"];
const MH = [
  "Kısa sürede tahmin edilebilir. 4-5 kelimelik bir cümle öneririm.",
  "Kısa sürede tahmin edilebilir. 4-5 kelimelik bir cümle öneririm.",
  "Kabul edilebilir. Birkaç kelime daha eklersen çok daha güçlü olur.",
  "İyi bir şifre. Unutursan dosyalar yalnızca kurtarma anahtarıyla açılır.",
  "Güçlü bir şifre. Unutursan dosyalar yalnızca kurtarma anahtarıyla açılır.",
];
const SEVIYE_AD: Record<Seviye, string> = { standart: "Standart", yuksek: "Yüksek", cokyuksek: "Çok yüksek" };
const DOGRULAMA_GRUBU = 5; // kullanıcıdan 6. grubu yazması istenir
const KATEGORI: Record<string, string> = {
  acilis: "erisim", kilit: "erisim", ekle: "dosya", aktar: "dosya", sil: "dosya", tasi: "dosya",
  klasor: "dosya", adlandir: "dosya", guvenlik: "guvenlik", uyari: "guvenlik", tarama: "bakim", bakim: "bakim",
  kurulum: "guvenlik",
};
const KATEGORI_SIMGE: Record<string, string> = { erisim: "unlock", dosya: "file", guvenlik: "shield", bakim: "tool" };

type Ekran = "yukleniyor" | "kur1" | "kur2" | "kur3" | "kur4" | "kur5" | "kur6" | "kuruluyor" | "kilit" | "kilitli" | "kurtar"
  | "genel" | "dosya" | "etkinlik" | "guvenlik" | "bakim" | "ayar";
type Pencere = null | "viewer" | "aktar" | "sil" | "adlandir" | "yeniKlasor" | "tasi" | "sifre" | "rekey" | "recYeni" | "recKaldir" | "seviye";

interface Kalem { id: string; n: string; t: string; b: number; ts: number; f: string; to?: string }
interface Sira { id: string; n: string; kind: "ekle" | "aktar"; pct: number; b: number }

interface S {
  scr: Ekran;
  durum: Durum | null;
  sistemAdi: string;
  drives: Surucu[];
  usb: string | null;
  paket: ProgramDurumu[];
  seviyeler: SeviyeTahmini[];
  win: boolean; lin: boolean;
  p1: string; p2: string; guc1: SifreGucu | null;
  rec: "evet" | "hayir"; recIn: string; recGroups: string[]; recShown: boolean; kuruldu: boolean;
  kStep: number; caps: boolean;
  pw: string; show: boolean; err: string; wrong: number; shake: number; opening: number;
  lockSec: number; lockTotal: number; level: number;
  rkIn: string; np1: string; np2: string;
  ogeler: Oge[]; bilgi: KasaBilgisi | null; tercihler: Tercihler | null; gunluk: Etkinlik[]; ozet: AcilisOzeti | null;
  folder: string; sel: Record<string, true>; view: "liste" | "izgara"; sort: string; filt: string; q: string;
  dlg: Pencere; dlgErr: string; mesgul: boolean; toast: string; menu: { x: number; y: number } | null; drag: boolean;
  queue: Sira[]; qOpen: boolean; logFilt: string;
  scan: { mode: "hizli" | "tam"; total: number } | null; scanRes: string;
  s0: string; s1: string; s2: string; guc2: SifreGucu | null;
  rekey: "calisiyor" | "bitti" | null; rkPw: string; svPw: string; seviyeHedef: Seviye;
  newKeyGroups: string[]; newKeyIn: string;
  renameIn: string; newDirIn: string; moveTo: string;
  vPage: number; vPages: number; zoom: number; vText: string; vImgSrc: string; vBusy: boolean;
  exportDir: string; idle: number;
  /** Kasa klasörü önceden verilmiş (EMANET_KASA): kurulum USB yerine doğrudan o klasöre yapılır. */
  klasorModu: boolean;
  acilis: number;
}

function sinir(n: number, a: number, b: number): number { return Math.max(a, Math.min(b, n)); }

export class Uygulama extends Component<object, S> {
  state: S = {
    scr: "yukleniyor", durum: null, sistemAdi: "", drives: [], usb: null, paket: [], seviyeler: [],
    win: true, lin: true, p1: "", p2: "", guc1: null,
    rec: "evet", recIn: "", recGroups: [], recShown: false, kuruldu: false, kStep: 0, caps: false,
    pw: "", show: false, err: "", wrong: 0, shake: 0, opening: 0, lockSec: 0, lockTotal: 300, level: 0,
    rkIn: "", np1: "", np2: "",
    ogeler: [], bilgi: null, tercihler: null, gunluk: [], ozet: null,
    folder: "/", sel: {}, view: "liste", sort: "ad", filt: "hepsi", q: "",
    dlg: null, dlgErr: "", mesgul: false, toast: "", menu: null, drag: false, queue: [], qOpen: true, logFilt: "hepsi",
    scan: null, scanRes: "", s0: "", s1: "", s2: "", guc2: null,
    rekey: null, rkPw: "", svPw: "", seviyeHedef: "yuksek", newKeyGroups: [], newKeyIn: "",
    renameIn: "", newDirIn: "", moveTo: "/", vPage: 1, vPages: 1, zoom: 100, vText: "", vImgSrc: "", vBusy: false,
    exportDir: "", idle: 600, klasorModu: false, acilis: 0,
  };

  private win: HTMLElement | null = null;
  private pdfTuval: HTMLCanvasElement | null = null;
  private pdfBelge: { numPages: number; getPage: (n: number) => Promise<any> } | null = null;
  private pdfGorev: { destroy: () => Promise<void> } | null = null;
  private pdfCizim: { cancel: () => void } | null = null;
  private kapatanlar: Array<UnlistenFn | (() => void)> = [];
  private saatIv = 0; private bekIv = 0; private acIv = 0; private kurIv = 0;
  private tt = 0; private qt = 0; private panoT = 0; private gucT = 0;
  private sonTik = Date.now();
  private eklemeSurer = false;

  // ── yaşam döngüsü ──────────────────────────────────────────────────────

  componentDidMount(): void {
    void this.basla();
    this.saatIv = window.setInterval(() => this.tik(), 1000);
    const kayit = (p: Promise<UnlistenFn>) => p.then((f) => this.kapatanlar.push(f)).catch(() => undefined);
    kayit(listen<Ilerleme>("ekleme-ilerleme", (e) => this.ilerleme(e.payload)));
    kayit(listen("kasa-cikarildi", () => this.cikarildi()));
    kayit(getCurrentWebview().onDragDropEvent((e) => this.surukle(e.payload as any)));
    const tus = (e: KeyboardEvent) => {
      if (e.key === "Escape" && this.state.dlg && this.state.dlg !== "recYeni") this.pencereyiKapat();
      if (e.key === "Escape" && this.state.menu) this.setState({ menu: null });
    };
    window.addEventListener("keydown", tus);
    this.kapatanlar.push(() => window.removeEventListener("keydown", tus));
    const bas = () => this.hareket();
    window.addEventListener("pointerdown", bas);
    window.addEventListener("keydown", bas);
    this.kapatanlar.push(() => { window.removeEventListener("pointerdown", bas); window.removeEventListener("keydown", bas); });
  }

  componentWillUnmount(): void {
    this.kapatanlar.forEach((f) => f());
    [this.saatIv, this.bekIv, this.acIv, this.kurIv].forEach((x) => clearInterval(x));
    [this.tt, this.qt, this.panoT, this.gucT].forEach((x) => clearTimeout(x));
    this.onizlemeyiBirak();
  }

  componentDidUpdate(_: object, onceki: S): void {
    if (this.state.dlg === "viewer" && this.pdfBelge && (onceki.vPage !== this.state.vPage || onceki.zoom !== this.state.zoom)) {
      void this.pdfCiz();
    }
  }

  private async basla(): Promise<void> {
    try {
      const [d, sis] = await Promise.all([api.durum(), api.sistem()]);
      const indir = await downloadDir().catch(() => "");
      this.setState({ durum: d, sistemAdi: sis, exportDir: indir });
      if (d.kasa_var) this.kilideGec(d);
      else await this.kurulumaGec(d);
    } catch (e) {
      this.setState({ scr: "kilit", err: hataYap(e).mesaj });
    }
  }

  // ── yardımcılar ────────────────────────────────────────────────────────

  private say(msg: string): void {
    clearTimeout(this.tt);
    this.setState({ toast: msg });
    this.tt = window.setTimeout(() => this.setState({ toast: "" }), 3600);
  }

  private uygulamada(): boolean { return APP.indexOf(this.state.scr) >= 0; }

  private otoKilitSn(): number { return (this.state.tercihler?.otomatik_kilit_dk ?? 10) * 60; }

  private hareket(): void {
    if (this.uygulamada() && this.state.idle !== this.otoKilitSn()) this.setState({ idle: this.otoKilitSn() });
  }

  /** Saniyede bir: otomatik kilit sayacı ve uyku sezgisi. */
  private tik(): void {
    const simdi = Date.now();
    const bosluk = simdi - this.sonTik;
    this.sonTik = simdi;
    if (!this.uygulamada()) return;
    if (bosluk > 30000 && this.state.tercihler?.uykuda_kilitle) {
      void this.kilitle("Bilgisayar uykudan döndü; kasa kilitlendi.");
      return;
    }
    if (this.state.scan || this.state.rekey === "calisiyor" || this.eklemeSurer) return;
    const s = this.state.idle - 1;
    if (s <= 0) void this.kilitle("Kasa otomatik kilitlendi. Anahtarlar bellekten silindi.");
    else this.setState({ idle: s });
  }

  private ayirici(): string { return this.state.sistemAdi === "Windows" ? "\\" : "/"; }

  private kasaYoluUsb(kok: string): string {
    const a = this.ayirici();
    const k = kok.endsWith(a) ? kok : kok + a;
    return k + "Emanet" + a + "kasa";
  }

  private guclendir(alan: "guc1" | "guc2", sifre: string): void {
    clearTimeout(this.gucT);
    if (!sifre) { this.setState({ [alan]: null } as any); return; }
    this.gucT = window.setTimeout(() => {
      api.sifreGucu(sifre).then((g) => this.setState({ [alan]: g } as any)).catch(() => undefined);
    }, 120);
  }

  // ── kurulum ────────────────────────────────────────────────────────────

  private async kurulumaGec(d: Durum | null = this.state.durum): Promise<void> {
    const klasorModu = !!d?.kasa_yolu;
    this.setState({ scr: "kur1", p1: "", p2: "", recIn: "", rec: "evet", recShown: false, recGroups: [], kuruldu: false, kStep: 0, guc1: null, klasorModu });
    await this.suruculeriYenile(false);
    api.programlar().then((p) => {
      const var_ = (s: Sistem) => p.some((x) => x.sistem === s && (x.uygulama || x.komut_satiri));
      this.setState({ paket: p, win: var_("windows") || !p.length, lin: var_("linux") || !p.length });
    }).catch(() => undefined);
    api.seviyeler().then((s) => this.setState({ seviyeler: s })).catch(() => undefined);
  }

  private async suruculeriYenile(bildir: boolean): Promise<void> {
    try {
      const d = await api.suruculer();
      const secili = d.find((x) => x.yol === this.state.usb) ? this.state.usb : (d.find((x) => !x.fat32) ?? d[0])?.yol ?? null;
      this.setState({ drives: d, usb: secili });
      if (bildir) this.say(d.length ? d.length + " USB bellek bulundu." : "USB bellek bulunamadı.");
    } catch (e) {
      this.say(hataYap(e).mesaj);
    }
  }

  private paketteVar(s: Sistem): boolean {
    const p = this.state.paket;
    if (!p.length) return true;
    return p.some((x) => x.sistem === s && (x.uygulama || x.komut_satiri));
  }

  private async kurulumIleri(step: number): Promise<void> {
    const st = this.state;
    if (step === 1) {
      const dr = st.drives.find((x) => x.yol === st.usb);
      if (dr && dr.kasa_var) {
        try {
          const d = await api.kasaSec(this.kasaYoluUsb(dr.yol));
          this.setState({ durum: d });
          this.say("Bu bellekte zaten bir Emanet kasası var; şifrenle açabilirsin.");
          this.kilideGec(d);
        } catch (e) { this.say(hataYap(e).mesaj); }
        return;
      }
      this.setState({ scr: "kur2" });
    } else if (step === 4 && st.recShown) {
      this.setState({ scr: "kur6" });
    } else if (step < 5) {
      this.setState({ scr: ("kur" + (step + 1)) as Ekran });
    } else if (step === 5) {
      await this.kur();
    } else {
      await this.uygulamayaGir(null, "genel");
      this.say("Kasan hazır. Dosya eklemek için Dosyalar bölümünü kullan.");
    }
  }

  private async kur(): Promise<void> {
    const st = this.state;
    const sistemler: Sistem[] = [];
    if (st.win && this.paketteVar("windows")) sistemler.push("windows");
    if (st.lin && this.paketteVar("linux")) sistemler.push("linux");
    const klasorModu = st.klasorModu;
    this.setState({ scr: "kuruluyor", kStep: 0 });
    clearInterval(this.kurIv);
    this.kurIv = window.setInterval(() => {
      if (this.state.kStep < 3) this.setState({ kStep: this.state.kStep + 1 });
    }, 700);
    try {
      const sonuc = await api.kur({
        usb: klasorModu ? null : st.usb, klasor: klasorModu ? st.durum!.kasa_yolu : null, sistemler,
        sifre: st.p1, kurtarma: st.rec === "evet", boyut_gizleme: false, seviye: "yuksek",
      });
      clearInterval(this.kurIv);
      this.setState({ kStep: 5, p1: "", p2: "", guc1: null, kuruldu: true });
      const d = await api.durum();
      this.setState({ durum: d });
      window.setTimeout(() => {
        if (sonuc.kurtarma.length) this.setState({ scr: "kur4", recGroups: sonuc.kurtarma, recShown: true, recIn: "" });
        else this.setState({ scr: "kur6" });
      }, 450);
    } catch (e) {
      clearInterval(this.kurIv);
      this.setState({ scr: "kur5" });
      this.say("Kasa oluşturulamadı: " + hataYap(e).mesaj);
    }
  }

  // ── kilit ──────────────────────────────────────────────────────────────

  private kilideGec(d: Durum): void {
    if (d.bekleme_sn) this.beklemeBaslat(d.bekleme_sn, d.yanlis);
    else this.setState({ scr: "kilit", wrong: d.yanlis, err: "", pw: "", opening: 0 });
  }

  private beklemeBaslat(sn: number, yanlis: number): void {
    clearInterval(this.bekIv);
    let lv = LV.findIndex((m) => m * 60 >= sn);
    if (lv < 0) lv = LV.length - 1;
    this.setState({ scr: "kilitli", lockSec: sn, lockTotal: Math.max(LV[lv] * 60, sn), level: lv, wrong: yanlis, pw: "", opening: 0, dlg: null, menu: null });
    this.bekIv = window.setInterval(() => {
      const s = this.state.lockSec - 1;
      if (s <= 0) { clearInterval(this.bekIv); this.setState({ scr: "kilit", lockSec: 0, err: "" }); }
      else this.setState({ lockSec: s });
    }, 1000);
  }

  private async ac(): Promise<void> {
    const st = this.state;
    if (st.opening) return;
    if (!st.pw) { this.setState({ err: "Şifreni yaz.", shake: st.shake + 1 }); return; }
    const sifre = st.pw;
    this.setState({ opening: 1, err: "", pw: "" });
    clearInterval(this.acIv);
    this.acIv = window.setInterval(() => { if (this.state.opening && this.state.opening < 3) this.setState({ opening: this.state.opening + 1 }); }, 450);
    try {
      const oz = await api.ac(sifre);
      clearInterval(this.acIv);
      this.setState({ opening: 4 });
      await this.uygulamayaGir(oz, "genel");
      if (oz.onceki_yanlis > 0) this.say("Son açılıştan bu yana " + oz.onceki_yanlis + " yanlış şifre denemesi oldu. Ayrıntısı Etkinlik bölümünde.");
    } catch (e) {
      clearInterval(this.acIv);
      const h = hataYap(e);
      const d = await api.durum().catch(() => null);
      if (d) this.setState({ durum: d });
      if (h.kod === "kilitli" || d?.bekleme_sn) {
        this.beklemeBaslat(h.kalan_sn ?? d?.bekleme_sn ?? 300, d?.yanlis ?? st.wrong);
      } else if (h.kod === "yanlis_sifre") {
        const w = d?.yanlis ?? st.wrong + 1;
        const esik = d?.esik ?? 5;
        const kalan = esik - w;
        this.setState({
          opening: 0, wrong: w, shake: this.state.shake + 1,
          err: kalan > 0 ? "Şifre yanlış. " + kalan + " deneme hakkın kaldı, sonra 5 dakika beklemen gerekecek." : "Şifre yanlış.",
        });
      } else {
        this.setState({ opening: 0, err: h.mesaj, shake: this.state.shake + 1 });
      }
    }
  }

  private async kurtarmaIleAc(): Promise<void> {
    const st = this.state;
    this.setState({ mesgul: true, err: "" });
    try {
      const oz = await api.kurtarmaIleAc(st.rkIn, st.np1);
      this.setState({ rkIn: "", np1: "", np2: "" });
      await this.uygulamayaGir(oz, "genel");
      this.say("Yeni şifre kaydedildi. Kurtarma anahtarın hâlâ geçerli.");
    } catch (e) {
      const h = hataYap(e);
      this.setState({ err: h.kod === "yanlis_sifre" ? "Kurtarma anahtarı bu kasaya ait değil ya da yanlış yazıldı." : h.mesaj, shake: st.shake + 1 });
    } finally {
      this.setState({ mesgul: false });
    }
  }

  private async uygulamayaGir(oz: AcilisOzeti | null, ekran: Ekran): Promise<void> {
    await api.kurtarmaUnut().catch(() => undefined);
    const [ogeler, bilgi, gunluk, tercihler, d] = await Promise.all([api.agac(), api.bilgi(), api.gunluk(), api.tercihler(), api.durum()]);
    this.setState({
      ogeler, bilgi, gunluk, tercihler, durum: d, ozet: oz, scr: ekran, folder: "/", sel: {}, q: "", opening: 0, err: "",
      wrong: 0, level: 0, idle: tercihler.otomatik_kilit_dk * 60, acilis: Math.floor(Date.now() / 1000), recGroups: [], recIn: "", recShown: false, dlg: null, menu: null,
      scanRes: "", queue: [],
    });
  }

  private async yenile(): Promise<void> {
    try {
      const [ogeler, bilgi, gunluk] = await Promise.all([api.agac(), api.bilgi(), api.gunluk()]);
      const var_ = new Set(ogeler.map((o) => o.yol));
      const sel: Record<string, true> = {};
      Object.keys(this.state.sel).forEach((k) => { if (var_.has(k)) sel[k] = true; });
      const folder = this.state.folder === "/" || var_.has(this.state.folder) ? this.state.folder : "/";
      this.setState({ ogeler, bilgi, gunluk, sel, folder });
    } catch (e) {
      const h = hataYap(e);
      if (h.kod === "acik_degil") void this.kilitle("Kasa kilitlendi.");
      else this.say(h.mesaj);
    }
  }

  private async kilitle(msg?: string): Promise<void> {
    clearInterval(this.acIv);
    this.onizlemeyiBirak();
    await api.kilitle().catch(() => undefined);
    const d = await api.durum().catch(() => this.state.durum);
    this.setState({
      scr: "kilit", durum: d, pw: "", err: "", sel: {}, folder: "/", queue: [], scan: null, rekey: null, opening: 0, q: "",
      ogeler: [], bilgi: null, gunluk: [], ozet: null, dlg: null, menu: null, s0: "", s1: "", s2: "", rkPw: "", svPw: "",
      newKeyGroups: [], newKeyIn: "", drag: false,
    });
    this.say(msg || "Kasa kilitlendi. Anahtarlar bellekten silindi.");
  }

  private cikarildi(): void {
    this.onizlemeyiBirak();
    api.durum().then((d) => this.setState({ durum: d })).catch(() => undefined);
    this.setState({ scr: "kilit", pw: "", sel: {}, queue: [], scan: null, rekey: null, ogeler: [], bilgi: null, gunluk: [], dlg: null, menu: null });
    this.say("USB bellek çıkarıldı. Kasa kilitlendi ve anahtarlar bellekten silindi.");
  }

  // ── dosyalar ───────────────────────────────────────────────────────────

  private kalemler(): Kalem[] {
    return this.state.ogeler.map((o) => ({
      id: o.yol, n: o.ad, t: o.klasor ? "klasor" : turu(o.ad), b: o.boyut, ts: o.degistirilme, f: ust(o.yol), to: o.klasor ? o.yol : undefined,
    }));
  }

  private gorunenAd(x: Kalem): string {
    if (x.t === "klasor" || this.state.tercihler?.uzanti_goster !== false) return x.n;
    const i = x.n.lastIndexOf(".");
    return i > 0 ? x.n.slice(0, i) : x.n;
  }

  private etiket(yol: string): string {
    if (yol === "/") return "Kasa";
    return yol.slice(yol.lastIndexOf("/") + 1);
  }

  private konum(f: string): string {
    if (f === "/") return "Kasa";
    return "Kasa / " + f.slice(1).split("/").join(" / ");
  }

  private ac_(x: Kalem): void {
    if (x.t === "klasor") this.setState({ folder: x.to!, sel: {}, q: "", menu: null });
    else if (ICERIDE[x.t]) void this.onizle(x);
    else {
      this.setState({ sel: { [x.id]: true }, menu: null });
      this.say((TUR[x.t] || "Bu tür") + " dosyalar uygulama içinde açılmaz. Dışa aktararak açabilirsin.");
    }
  }

  private async onizle(x: Kalem): Promise<void> {
    this.onizlemeyiBirak();
    this.setState({ sel: { [x.id]: true }, dlg: "viewer", vPage: 1, vPages: 1, zoom: 100, menu: null, vBusy: true, vText: "", vImgSrc: "" });
    try {
      const veri = new Uint8Array(await api.onizle(x.id));
      const tur = ICERIDE[x.t];
      if (tur === "metin") {
        this.setState({ vText: new TextDecoder("utf-8").decode(veri), vBusy: false });
        veri.fill(0);
      } else if (tur === "resim") {
        const url = URL.createObjectURL(new Blob([veri], { type: MIME[x.t] || "application/octet-stream" }));
        veri.fill(0);
        this.setState({ vImgSrc: url, vBusy: false });
      } else {
        const pdfjs = await import("pdfjs-dist");
        const isci = (await import("pdfjs-dist/build/pdf.worker.min.mjs?url")).default;
        pdfjs.GlobalWorkerOptions.workerSrc = isci;
        // Ağdan hiçbir şey çekilmez: yazı tipleri ve CMap'ler gömülü olanlarla sınırlı, XFA kapalı.
        const gorev = pdfjs.getDocument({ data: veri, useSystemFonts: false, enableXfa: false, isOffscreenCanvasSupported: false });
        this.pdfGorev = gorev;
        const belge = await gorev.promise;
        if (this.state.dlg !== "viewer") { void gorev.destroy(); this.pdfGorev = null; return; }
        this.pdfBelge = belge as any;
        this.setState({ vPages: belge.numPages });
        await this.pdfCiz();
      }
    } catch (e) {
      const h = hataYap(e);
      this.setState({ dlg: null, vBusy: false });
      this.say(h.kod === "buyuk" ? "64 MB'tan büyük dosyalar uygulama içinde açılmaz. Dışa aktararak açabilirsin." : "Dosya açılamadı: " + h.mesaj);
    }
  }

  private pdfRef = (el: HTMLCanvasElement | null): void => {
    this.pdfTuval = el;
    if (el && this.pdfBelge) void this.pdfCiz();
  };

  private async pdfCiz(): Promise<void> {
    const belge = this.pdfBelge, tuval = this.pdfTuval;
    if (!belge || !tuval) return;
    this.setState({ vBusy: true });
    try {
      this.pdfCizim?.cancel();
      const sayfa = await belge.getPage(this.state.vPage);
      const olcek = (this.state.zoom / 100) * 1.25;
      const gorunum = sayfa.getViewport({ scale: olcek });
      const dpr = window.devicePixelRatio || 1;
      tuval.width = Math.floor(gorunum.width * dpr);
      tuval.height = Math.floor(gorunum.height * dpr);
      tuval.style.width = Math.floor(gorunum.width) + "px";
      tuval.style.height = Math.floor(gorunum.height) + "px";
      const ctx = tuval.getContext("2d");
      if (!ctx) return;
      const is = sayfa.render({ canvasContext: ctx, canvas: tuval, viewport: gorunum, transform: dpr !== 1 ? [dpr, 0, 0, dpr, 0, 0] : undefined });
      this.pdfCizim = is;
      await is.promise;
    } catch (e) {
      if ((e as { name?: string })?.name !== "RenderingCancelledException") this.say("PDF sayfası çizilemedi.");
    } finally {
      this.setState({ vBusy: false });
    }
  }

  private onizlemeyiBirak(): void {
    if (this.state.vImgSrc) URL.revokeObjectURL(this.state.vImgSrc);
    this.pdfCizim?.cancel();
    this.pdfCizim = null;
    this.pdfBelge = null;
    if (this.pdfGorev) { void this.pdfGorev.destroy(); this.pdfGorev = null; }
    if (this.pdfTuval) {
      const c = this.pdfTuval.getContext("2d");
      c?.clearRect(0, 0, this.pdfTuval.width, this.pdfTuval.height);
      this.pdfTuval.width = 1; this.pdfTuval.height = 1;
    }
    if (this.state.vText || this.state.vImgSrc) this.setState({ vText: "", vImgSrc: "" });
  }

  private pencereyiKapat(): void {
    if (this.state.dlg === "viewer") this.onizlemeyiBirak();
    if (this.state.dlg === "rekey" && this.state.rekey === "calisiyor") return;
    if (this.state.dlg === "recYeni" && this.state.newKeyGroups.length) return; // anahtar doğrulanmadan kapanmaz
    this.setState({ dlg: null, dlgErr: "", rekey: null, rkPw: "", svPw: "", s0: "", s1: "", s2: "", guc2: null, newKeyIn: "" });
  }

  private async dosyaSecVeEkle(klasor: boolean): Promise<void> {
    const secim = await acPenceresi({ multiple: true, directory: klasor, title: klasor ? "Kasaya eklenecek klasörler" : "Kasaya eklenecek dosyalar" }).catch(() => null);
    if (!secim) return;
    const yollar = Array.isArray(secim) ? secim : [secim];
    if (yollar.length) void this.ekle(yollar);
  }

  private async ekle(kaynaklar: string[]): Promise<void> {
    if (this.eklemeSurer) { this.say("Önceki ekleme sürüyor; bitince tekrar dene."); return; }
    this.eklemeSurer = true;
    clearTimeout(this.qt);
    const hedef = this.state.folder;
    const bekleyen: Sira = { id: "hazirlik", n: kaynaklar.length === 1 ? kaynaklar[0].split(/[\\/]/).pop() || "dosya" : kaynaklar.length + " öğe", kind: "ekle", pct: 0, b: 0 };
    this.setState({ queue: this.state.queue.filter((x) => x.pct < 100).concat([bekleyen]), qOpen: true });
    try {
      const r = await api.ekle(hedef, kaynaklar, false);
      this.setState({ queue: this.state.queue.filter((x) => x.id !== "hazirlik").map((x) => (x.kind === "ekle" ? { ...x, pct: 100 } : x)) });
      const parca: string[] = [];
      if (r.eklenen.length) parca.push(r.eklenen.length + " dosya şifrelendi ve kasaya eklendi.");
      if (r.atlanan.length) parca.push(r.atlanan.length + " dosya kasada zaten vardı, atlandı.");
      if (r.hatali.length) parca.push(r.hatali.length + " dosya eklenemedi: " + r.hatali[0][1]);
      this.say(parca.join(" ") || "Eklenecek dosya bulunamadı.");
    } catch (e) {
      this.setState({ queue: this.state.queue.filter((x) => x.id !== "hazirlik" && x.pct >= 100) });
      this.say("Ekleme durdu: " + hataYap(e).mesaj);
    } finally {
      this.eklemeSurer = false;
      await this.yenile();
      this.qt = window.setTimeout(() => this.setState({ queue: this.state.queue.filter((x) => x.pct < 100) }), 4000);
    }
  }

  private ilerleme(p: Ilerleme): void {
    const pct = p.toplam ? Math.min(99, Math.round((p.yapilan * 100) / p.toplam)) : 0;
    const ad = p.dosya.slice(p.dosya.lastIndexOf("/") + 1);
    const q = this.state.queue.filter((x) => x.id !== "hazirlik").map((x) => (x.kind === "ekle" && x.pct < 100 && x.id !== p.dosya ? { ...x, pct: 100 } : x));
    const i = q.findIndex((x) => x.id === p.dosya);
    const satir: Sira = { id: p.dosya, n: ad, kind: "ekle", pct, b: 0 };
    if (i >= 0) q[i] = satir; else q.push(satir);
    this.setState({ queue: q.slice(-40) });
  }

  private surukle(p: { type: string; paths?: string[] }): void {
    if (!this.uygulamada() || this.state.dlg) return;
    if (p.type === "enter" || p.type === "over") { if (!this.state.drag) this.setState({ drag: true }); return; }
    if (p.type === "leave") { this.setState({ drag: false }); return; }
    if (p.type === "drop") {
      this.setState({ drag: false });
      const yollar = p.paths ?? [];
      if (!yollar.length) return;
      if (this.state.scr !== "dosya") this.setState({ scr: "dosya", q: "" });
      void this.ekle(yollar);
    }
  }

  private async disaAktar(): Promise<void> {
    const yollar = Object.keys(this.state.sel);
    if (!yollar.length) return;
    let hedef = this.state.exportDir;
    if (!hedef) {
      const d = await acPenceresi({ directory: true, multiple: false, title: "Dışa aktarma klasörü" }).catch(() => null);
      if (typeof d !== "string") return;
      hedef = d;
      this.setState({ exportDir: d });
    }
    const sira: Sira[] = yollar.map((y) => ({ id: "aktar:" + y, n: y.slice(y.lastIndexOf("/") + 1), kind: "aktar", pct: 50, b: 0 }));
    clearTimeout(this.qt);
    if (this.state.dlg === "viewer") this.onizlemeyiBirak();
    this.setState({ dlg: null, queue: this.state.queue.filter((x) => x.pct < 100).concat(sira), qOpen: true, menu: null });
    try {
      const cikan = await api.disaAktar(yollar, hedef);
      this.setState({ queue: this.state.queue.map((x) => (x.kind === "aktar" ? { ...x, pct: 100 } : x)) });
      this.say(cikan.length + " dosya şifresiz kopya olarak dışa aktarıldı: " + hedef);
    } catch (e) {
      this.setState({ queue: this.state.queue.filter((x) => x.kind !== "aktar" || x.pct >= 100) });
      this.say("Dışa aktarma durdu: " + hataYap(e).mesaj);
    } finally {
      await this.yenile();
      this.qt = window.setTimeout(() => this.setState({ queue: this.state.queue.filter((x) => x.pct < 100) }), 4000);
    }
  }

  /** Pencere işlemi: hata olursa pencerede gösterir, başarılıysa kapatır ve yeniler. */
  private async islem(f: () => Promise<unknown>, basari: string, ek: Partial<S> = {}): Promise<boolean> {
    if (this.state.mesgul) return false;
    this.setState({ mesgul: true, dlgErr: "" });
    try {
      await f();
      this.setState({ ...(ek as S), dlg: null, dlgErr: "" });
      if (basari) this.say(basari);
      await this.yenile();
      return true;
    } catch (e) {
      const h = hataYap(e);
      const ileti = h.kod === "yanlis_sifre" ? "Şifre yanlış." : h.kod === "zaten_var" ? "Bu adda bir öğe zaten var." : h.kod === "gecersiz_ad" ? "Bu ad kullanılamaz. / ve \\ işaretleri olmamalı." : h.mesaj;
      this.setState({ dlgErr: ileti });
      return false;
    } finally {
      this.setState({ mesgul: false });
    }
  }

  // ── bakım ve güvenlik ──────────────────────────────────────────────────

  private async tara(mode: "hizli" | "tam"): Promise<void> {
    if (this.state.scan) return;
    const toplam = this.state.ogeler.filter((o) => !o.klasor).length;
    this.setState({ scan: { mode, total: toplam }, scanRes: "" });
    try {
      const r = await api.butunluk(mode === "tam");
      const p: string[] = [r.dogrulanan + " dosya doğrulandı"];
      p.push(r.bozuk.length ? r.bozuk.length + " bozuk dosya bulundu: " + r.bozuk.map((b) => b[0]).slice(0, 3).join(", ") : "bozuk dosya yok");
      if (r.geri_eklenen.length) p.push(r.geri_eklenen.length + " yarım kalan dosya kasaya geri eklendi");
      if (r.cift.length) p.push(r.cift.length + " çift kayıt düzeltildi");
      const t = await api.tercihler();
      this.setState({ scan: null, scanRes: p.join(", ") + ".", tercihler: t, ozet: this.state.ozet ? { ...this.state.ozet, sahipsiz: 0, duzeltilen: 0 } : null });
      this.say(r.bozuk.length ? "Denetim bitti: " + r.bozuk.length + " dosya bozuk." : "Denetim tamamlandı: " + r.dogrulanan + " dosya sağlam.");
      await this.yenile();
    } catch (e) {
      this.setState({ scan: null });
      this.say("Denetim durdu: " + hataYap(e).mesaj);
    }
  }

  private async tercihDegistir(d: Partial<Tercihler>, msg?: string): Promise<void> {
    const t = this.state.tercihler;
    if (!t) return;
    try {
      const yeni = await api.tercihleriAyarla({ ...t, ...d });
      this.setState({ tercihler: yeni, idle: yeni.otomatik_kilit_dk * 60 });
      if (msg) this.say(msg);
    } catch (e) { this.say(hataYap(e).mesaj); }
  }

  private async anahtarYenile(): Promise<void> {
    const sifre = this.state.rkPw;
    this.setState({ rekey: "calisiyor", rkPw: "", dlgErr: "" });
    try {
      const gruplar = await api.anahtariYenile(sifre);
      await this.yenile();
      if (gruplar.length) {
        this.setState({ rekey: null, dlg: "recYeni", newKeyGroups: gruplar, newKeyIn: "" });
        this.say("Ana anahtar yenilendi. Kurtarma anahtarın da değişti; yenisini yaz ve doğrula.");
      } else {
        this.setState({ rekey: "bitti" });
      }
    } catch (e) {
      const h = hataYap(e);
      this.setState({ rekey: null, dlgErr: h.kod === "yanlis_sifre" ? "Şifre yanlış." : h.mesaj });
    }
  }

  private async kurtarmaOlustur(): Promise<void> {
    this.setState({ mesgul: true, dlgErr: "" });
    try {
      const g = await api.kurtarmaOlustur();
      this.setState({ newKeyGroups: g, newKeyIn: "" });
      await this.yenile();
      this.setState({ tercihler: await api.tercihler() });
    } catch (e) {
      this.setState({ dlgErr: hataYap(e).mesaj });
    } finally {
      this.setState({ mesgul: false });
    }
  }

  private async anahtariKaydet(): Promise<void> {
    const hedef = await kaydetPenceresi({
      title: "Kurtarma anahtarını kaydet",
      defaultPath: "Emanet-kurtarma-anahtari.txt",
      filters: [{ name: "Metin dosyası", extensions: ["txt"] }],
    }).catch(() => null);
    if (!hedef) return;
    try {
      await api.kurtarmaKaydet(hedef);
      this.say("Kurtarma anahtarı kaydedildi. Bu dosyayı USB'den ayrı bir yerde sakla.");
    } catch (e) {
      this.say("Kaydedilemedi: " + hataYap(e).mesaj);
    }
  }

  private async anahtariKopyala(gruplar: string[]): Promise<void> {
    try {
      await navigator.clipboard.writeText(gruplar.join("-"));
      clearTimeout(this.panoT);
      this.panoT = window.setTimeout(() => { void navigator.clipboard.writeText("").catch(() => undefined); }, 60000);
      this.say("Anahtar panoya kopyalandı. 60 saniye sonra panodan silinecek.");
    } catch {
      this.say("Panoya kopyalanamadı.");
    }
  }

  private anahtariYazdir(gruplar: string[]): void {
    const el = document.getElementById("yazdir");
    if (!el) return;
    el.textContent = "";
    const h = document.createElement("h1");
    h.textContent = "Emanet kurtarma anahtarı";
    const p = document.createElement("p");
    p.className = "anahtar";
    p.textContent = gruplar.join("  ");
    const a = document.createElement("p");
    a.textContent = "Şifreni unutursan kasayı bu anahtarla açarsın. USB'den ayrı, güvenli bir yerde sakla. Anahtarı bilen herkes kasayı açabilir.";
    el.append(h, p, a);
    window.print();
    window.setTimeout(() => { el.textContent = ""; }, 1000);
  }

  // ── görünüm modeli ─────────────────────────────────────────────────────

  render() {
    return <><Gorunum v={this.gorunum()} /><div id="yazdir" aria-hidden="true" /></>;
  }

  private gorunum(): Record<string, unknown> {
    const st = this.state;
    const self = this;
    const set = (o: Partial<S>) => () => self.setState(o as S);
    const scr = st.scr;
    const app = APP.indexOf(scr) >= 0;
    const isSetup = scr.indexOf("kur") === 0 && scr !== "kurtar";
    const step = scr === "kuruluyor" ? 5 : scr === "kur6" ? 6 : isSetup ? Number(scr.slice(3)) : 0;
    const puan = (g: SifreGucu | null, s: string) => (s ? (g ? sinir(g.puan, 0, 4) : 0) : -1);
    const sc = puan(st.guc1, st.p1);
    const segsFor = (s: number) => [0, 1, 2, 3, 4].map((i) => ({ bg: i <= s ? MCo[Math.max(s, 0)] : "#D8E3F3" }));
    const bilgi = st.bilgi;
    const t = st.tercihler;
    const durum = st.durum;
    const all = this.kalemler();
    const filesAll = all.filter((x) => x.t !== "klasor");
    const dirsAll = all.filter((x) => x.t === "klasor");
    const totalBytes = filesAll.reduce((a, x) => a + x.b, 0);
    const sec = st.drives.find((x) => x.yol === st.usb) || null;
    const usbToplam = bilgi?.surucu_toplam || sec?.toplam || 0;
    const usbBos = bilgi?.surucu_bos ?? sec?.bos ?? 0;
    const kasaDisk = bilgi?.disk ?? totalBytes;
    const pct = (v: number) => (Math.max(v, 0) * 100).toFixed(2) + "%";
    const kasaKonum = bilgi?.kasa_yolu || durum?.kasa_yolu || "";
    const kokYol = kasaKonum.replace(/[\\/]Emanet[\\/]kasa[\\/]?$/i, "");
    const usbName = sec ? sec.ad : kokYol ? (kokYol.length > 28 ? "…" + kokYol.slice(-26) : kokYol) : "Kasa";
    const kasaSurucu = st.drives.filter((d) => kasaKonum.startsWith(d.yol)).sort((a, b) => b.yol.length - a.yol.length)[0];
    const usbFs = (st.klasorModu ? kasaSurucu : sec)?.dosya_sistemi || kasaSurucu?.dosya_sistemi || "—";
    const seviye: Seviye = bilgi?.seviye ?? "yuksek";
    const tahmin = (s: Seviye) => st.seviyeler.find((x) => x.seviye === s);
    const kdfMem = bilgi ? (bilgi.kdf_bellek_mib >= 1024 ? bilgi.kdf_bellek_mib / 1024 + " GiB" : bilgi.kdf_bellek_mib + " MiB") : "256 MiB";
    const ew = st.win && this.paketteVar("windows"), el = st.lin && this.paketteVar("linux");
    const progText = ew && el ? "Windows ve Linux" : ew ? "Windows" : el ? "Linux" : "Program kopyalanmayacak";

    // kurulum
    const steps = ["USB bellek", "Programlar", "Şifre", "Kurtarma anahtarı", "Özet"].map((l, i) => {
      const no = i + 1, done = no < step || (st.recShown && no === 5), cur = no === step;
      return {
        l, no: String(no), done, notDone: !done, cur: cur ? "step" : "false", w: done ? "100%" : cur ? "50%" : "0%",
        c: done || cur ? "#0B1B33" : "#5A6A80", fw: cur ? "600" : "500", dotBg: done || cur ? "#1D5BD8" : "#E3EDFF", dotC: done || cur ? "#fff" : "#44546B",
      };
    });
    const drives = st.klasorModu ? [{
      id: "klasor", n: "Belirtilen klasör", d: kasaKonum, used: "0%", tag: "Klasör", tc: "#1749B0", tbg: "#E3EDFF",
      on: true, bd: "#1D5BD8", bg: "#F2F7FF", pick: () => undefined,
    }] : st.drives.map((d) => {
      const on = st.usb === d.yol;
      const dolu = d.toplam ? (d.toplam - d.bos) / d.toplam : 0;
      const tag = d.kasa_var ? "Kasa var" : d.fat32 ? "Sınırlı" : d.cikarilabilir ? "Uygun" : "Sabit disk";
      const uyar = (d.fat32 || !d.cikarilabilir) && !d.kasa_var;
      return {
        id: d.yol, n: d.ad, d: boyut(d.toplam) + " · " + (d.dosya_sistemi || "?") + " · " + boyut(d.toplam - d.bos) + " dolu",
        used: pct(dolu), tag, tc: uyar ? "#6B3A06" : "#1749B0", tbg: uyar ? "#FDF3E3" : "#E3EDFF",
        on, bd: on ? "#1D5BD8" : "#D8E3F3", bg: on ? "#F2F7FF" : "#fff", pick: set({ usb: d.yol }),
      };
    });
    const grp = st.recGroups;
    const keyGroups = grp.map((g, i) => ({ g, no: String(i + 1).padStart(2, "0"), c: i === grp.length - 1 ? "#5A6A80" : "#0B1B33", bg: i === DOGRULAMA_GRUBU ? "#E3EDFF" : "#fff" }));
    const nk = st.newKeyGroups;
    const newKeyGroups = nk.map((g, i) => ({ g, c: i === nk.length - 1 ? "#5A6A80" : "#0B1B33", bg: i === DOGRULAMA_GRUBU ? "#E3EDFF" : "#fff" }));
    const klasorModu = st.klasorModu;
    const nextOff = (scr === "kur1" && !st.usb && !klasorModu)
      || (scr === "kur2" && (this.paketteVar("windows") || this.paketteVar("linux")) && !(st.win && this.paketteVar("windows")) && !(st.lin && this.paketteVar("linux")))
      || (scr === "kur3" && (!st.p1 || st.p1 !== st.p2))
      || (scr === "kur4" && st.recShown && st.recIn.trim().toUpperCase() !== (grp[DOGRULAMA_GRUBU] || "").toUpperCase());
    const ty = tahmin("yuksek");
    const KS = ["Şifreden anahtar türetiliyor (Argon2id)", "Ana anahtar oluşturuluyor", "Kasa başlığı yazılıyor", (ew || el ? progText + " programı kopyalanıyor" : "Kasa klasörü hazırlanıyor"), "Kasa doğrulanıyor"];
    const KD = [ty ? ty.bellek_mib + " MiB · " + ty.tur + " tur" : "Argon2id", "256 bit", "biçim sürümü 1", "tamam", "tamam"];
    const kSteps = KS.map((l, i) => ({ l, d: i < st.kStep ? KD[i] : "", done: i < st.kStep, run: i === st.kStep, wait: i > st.kStep, c: i <= st.kStep ? "#0B1B33" : "#5A6A80" }));
    const OS = ["Şifre doğrulanıyor (Argon2id)", "Ana anahtar çözülüyor", "Kasa dizini okunuyor"];
    const openSteps = OS.map((l, i) => ({ l, done: i + 1 < st.opening, run: i + 1 === st.opening, wait: i + 1 > st.opening, c: i + 1 <= st.opening ? "#0B1B33" : "#5A6A80" }));
    const esik = durum?.esik ?? 5;
    const mm = Math.floor(st.lockSec / 60), ss = st.lockSec % 60;
    const lvChips = LV.map((m, i) => ({ t: m + " dk", bg: i === st.level ? "#1D5BD8" : i < st.level ? "#C7DAFD" : "#fff", c: i === st.level ? "#fff" : "#26364D", bd: i === st.level ? "#1D5BD8" : "#D8E3F3" }));
    const tries = Array.from({ length: esik }, (_, i) => ({ bg: i < esik - st.wrong ? "#1D5BD8" : "#F0B8B3" }));
    const rkClean = anahtarTemiz(st.rkIn);
    const idleText = String(Math.floor(st.idle / 60)).padStart(2, "0") + ":" + String(st.idle % 60).padStart(2, "0");
    const winVar = this.paketteVar("windows"), linVar = this.paketteVar("linux");
    const ayir = this.ayirici();
    const usbRoot = sec ? sec.yol : kokYol || (ayir === "\\" ? "E:\\" : "/run/media/usb/");

    // dosyalar
    const searching = !!st.q.trim();
    const ql = kucuk(st.q.trim());
    let list = searching ? all.filter((x) => kucuk(x.n).indexOf(ql) >= 0) : all.filter((x) => x.f === st.folder);
    if (st.filt !== "hepsi") list = list.filter((x) => x.t !== "klasor" && (CINS[x.t] === st.filt || (st.filt === "diger" && (CINS[x.t] === "video" || CINS[x.t] === "arsiv"))));
    const sk = st.sort;
    list = list.slice().sort((a, b) => {
      const da = a.t === "klasor" ? 0 : 1, db = b.t === "klasor" ? 0 : 1;
      if (da !== db) return da - db;
      if (sk === "tarih") return (b.ts || 0) - (a.ts || 0);
      if (sk === "boyut") return (b.b || 0) - (a.b || 0);
      if (sk === "tur") return (TUR[a.t] || "").localeCompare(TUR[b.t] || "", "tr") || a.n.localeCompare(b.n, "tr");
      return a.n.localeCompare(b.n, "tr");
    });
    const dirCount = (p: string) => all.filter((x) => x.f === p).length;
    const underFiles = (p: string) => filesAll.filter((x) => x.f === p || x.f.indexOf(p + "/") === 0);
    const selObjs = all.filter((x) => st.sel[x.id]);
    const one = selObjs.length === 1 ? selObjs[0] : null;
    const oneFile = one && one.t !== "klasor" ? one : null;
    const oneDir = one && one.t === "klasor" ? one : null;
    const rows = list.map((x, i) => {
      const on = !!st.sel[x.id];
      const cins = CINS[x.t];
      return {
        n: this.gorunenAd(x), typ: TUR[x.t] || "Dosya", s: x.t === "klasor" ? dirCount(x.to!) + " öğe" : boyut(x.b), d: x.t === "klasor" ? "" : gun(x.ts),
        ic: IC[SIMGE[x.t] || "file"], icBg: x.t === "klasor" ? "#E3EDFF" : cins === "resim" ? "#EAF1FF" : "#F1F5FB", icC: x.t === "klasor" ? "#1D5BD8" : cins === "resim" ? "#2F6BE0" : "#33435A",
        fw: x.t === "klasor" ? "600" : "400", chk: on, on: on ? "true" : "false", bg: on ? "#E3EDFF" : "transparent", gBd: on ? "#1D5BD8" : "#D8E3F3",
        dl: Math.min(i, 12) * 25 + "ms", cbl: "Seç: " + x.n, hasLoc: searching, loc: this.konum(x.f),
        click: () => self.setState({ sel: { [x.id]: true }, menu: null }),
        toggle: () => { const s = { ...self.state.sel }; if (s[x.id]) delete s[x.id]; else s[x.id] = true; self.setState({ sel: s }); },
        dbl: () => self.ac_(x),
        ctx: (e: MouseEvent) => {
          e.preventDefault();
          let px = e.clientX, py = e.clientY;
          if (self.win) {
            const r = self.win.getBoundingClientRect();
            px = Math.min(e.clientX - r.left, r.width - 230); py = Math.min(e.clientY - r.top, r.height - 260);
          }
          self.setState({ menu: { x: Math.round(px), y: Math.round(py) }, sel: self.state.sel[x.id] ? self.state.sel : { [x.id]: true } });
        },
      };
    });
    const treeBase = [{ p: "/", n: "Kasa" }].concat(dirsAll.map((d) => ({ p: d.to!, n: d.n })));
    treeBase.sort((a, b) => (a.p === "/" ? -1 : b.p === "/" ? 1 : a.p.localeCompare(b.p, "tr")));
    const tree = treeBase.map((tb) => {
      const dep = tb.p === "/" ? 0 : tb.p.split("/").length - 1;
      const cur = !searching && tb.p === st.folder;
      return {
        n: tb.n, pad: 8 + dep * 16 + "px", cnt: String(dirCount(tb.p)), cur: cur ? "page" : "false", bg: cur ? "#DCE8FD" : "transparent", c: cur ? "#0A1F44" : "#26364D", fw: cur ? "600" : "400",
        ic: tb.p === "/" ? IC.vault : IC.folder, icC: cur ? "#1D5BD8" : "#5A6A80", pick: () => self.setState({ folder: tb.p, sel: {}, q: "" }),
      };
    });
    const segs = st.folder === "/" ? [] : st.folder.slice(1).split("/");
    const crumbs = [{ n: "Kasa", p: "/" }].concat(segs.map((s, i) => ({ n: s, p: "/" + segs.slice(0, i + 1).join("/") })))
      .map((c, i, arr) => ({ n: c.n, sep: i > 0, fw: i === arr.length - 1 ? "600" : "400", c: i === arr.length - 1 ? "#0B1B33" : "#44546B", go: () => self.setState({ folder: c.p, sel: {}, q: "" }) }));
    const FL = [["hepsi", "Tümü"], ["belge", "Belgeler"], ["resim", "Resimler"], ["diger", "Video ve arşiv"]];
    const filts = FL.map((f) => ({ l: f[1], on: st.filt === f[0] ? "true" : "false", bg: st.filt === f[0] ? "#0A1F44" : "#fff", c: st.filt === f[0] ? "#fff" : "#26364D", bd: st.filt === f[0] ? "#0A1F44" : "#D8E3F3", pick: set({ filt: f[0], sel: {} }) }));
    const qRows = st.queue.map((x) => {
      const done = x.pct >= 100, exp = x.kind === "aktar", hazir = x.id === "hazirlik";
      return {
        n: x.n, ic: done ? IC.check : exp ? IC.download : IC.lock, icC: done ? "#1D5BD8" : exp ? "#B45309" : "#1D5BD8",
        lab: done ? (exp ? "Dışa aktarıldı · şifresiz kopya" : "Şifrelendi") : exp ? "Şifre çözülüp dışa aktarılıyor" : hazir ? "Hazırlanıyor" : "Şifreleniyor",
        lc: exp && !done ? "#6B3A06" : "#5A6A80", cls: done ? "qdone" : exp ? "stripeA" : "stripe", w: (hazir ? 100 : x.pct) + "%", p: hazir ? "…" : x.pct + "%",
      };
    });
    const qLeft = st.queue.filter((x) => x.pct < 100).length;
    const detSelSize = selObjs.reduce((a, x) => a + (x.t === "klasor" ? underFiles(x.to!).reduce((s, y) => s + y.b, 0) : x.b), 0);
    const exportTargets = selObjs.reduce<Kalem[]>((a, x) => a.concat(x.t === "klasor" ? underFiles(x.to!) : [x]), []);
    const folderBytes = underFiles(st.folder).reduce((a, x) => a + x.b, 0);
    const emptyFolder = !searching && list.length === 0 && st.filt === "hepsi";
    const selCount = selObjs.length;
    const resultCount = searching ? list.length : 0;
    const icinde = (x: Kalem | null) => !!x && (x.t === "klasor" || !!ICERIDE[x.t]);

    // genel bakış
    const kindDef = [["belge", "Belgeler", "#1D5BD8"], ["resim", "Resimler", "#4F86EE"], ["video", "Videolar", "#7FA8F5"], ["arsiv", "Arşivler", "#B8CFF8"]];
    const kinds = kindDef.map((k, i) => {
      const fs = filesAll.filter((x) => (CINS[x.t] || "arsiv") === k[0]);
      const b = fs.reduce((a, x) => a + x.b, 0);
      return { l: k[1], col: k[2], n: fs.length + " dosya", s: boyut(b), p: totalBytes ? Math.round((b * 100) / totalBytes) + "%" : "0%", w: totalBytes ? pct(b / totalBytes) : "0%", dl: i * 120 + "ms" };
    });
    const recKey = !!bilgi?.kurtarma;
    const pwDate = t?.sifre_tarihi ? gun(t.sifre_tarihi) : "kurulumda";
    const recDate = t?.kurtarma_tarihi ? gun(t.kurtarma_tarihi) : "";
    const lastScanStr = t?.son_tarama ? zaman(t.son_tarama) + (t.son_tam_tarama && t.son_tam_tarama === t.son_tarama ? " · tam denetim" : " · hızlı denetim") : "Henüz yok";
    const fullDone = !!t?.son_tam_tarama && Date.now() / 1000 - t.son_tam_tarama < 30 * 86400;
    const programlar = st.paket;
    const usbProg = (s: Sistem) => {
      const p = programlar.find((x) => x.sistem === s);
      return !!p && (p.uygulama || p.komut_satiri);
    };
    const ikiSistem = usbProg("windows") && usbProg("linux");
    const checks = [
      { ok: true, t: "Şifre koruması", d: "Son değişiklik " + pwDate },
      recKey ? { ok: true, t: "Kurtarma anahtarı", d: "Oluşturuldu" + (recDate ? " · " + recDate : "") } : { ok: false, t: "Kurtarma anahtarı yok", d: "Şifreni unutursan dosyalar açılamaz", al: "Oluştur", act: set({ dlg: "recYeni", newKeyIn: "", newKeyGroups: [], dlgErr: "" }) },
      seviye !== "standart" ? { ok: true, t: "Şifre koruma düzeyi", d: SEVIYE_AD[seviye] + " · Argon2id " + kdfMem } : { ok: false, t: "Şifre koruma düzeyi düşük", d: "Standart · " + kdfMem, al: "Yükselt", act: () => self.setState({ scr: "guvenlik" }) },
      { ok: true, t: "Otomatik kilit", d: (t?.otomatik_kilit_dk ?? 10) + " dk işlem yoksa kilitlenir" },
      { ok: true, t: "Yanlış şifre koruması", d: esik + " deneme, sonra 5 dk ile 60 dk arası bekleme" },
      fullDone ? { ok: true, t: "Tam bütünlük denetimi", d: zaman(t!.son_tam_tarama!) } : { ok: false, t: "Tam denetim yapılmadı", d: t?.son_tam_tarama ? "Son tam denetim " + gun(t.son_tam_tarama) : "Bu kasada henüz tam denetim yok", al: "Denetle", act: () => { self.setState({ scr: "bakim" }); void self.tara("tam"); } },
      ikiSistem ? { ok: true, t: "İki sistem programı", d: "Windows ve Linux USB'de" } : { ok: false, t: "Tek sistem programı", d: "USB'de iki sistemin programı yok", al: "Ekle", act: () => self.setState({ scr: "bakim" }) },
    ].map((c: any) => ({ ...c, ic: c.ok ? IC.check : IC.alert, bg: c.ok ? "#E3EDFF" : "#FDF3E3", fg: c.ok ? "#1D5BD8" : "#B45309", hasAct: !c.ok, al: c.al || "", act: c.act || null }));
    const okCount = checks.filter((c) => c.ok).length;

    // etkinlik
    const logAll = st.gunluk.map((e) => {
      const cat = KATEGORI[e.tur] || "guvenlik";
      return { t: zaman(e.zaman), cat, ev: e.ileti, det: "", sys: e.sistem || "", warn: e.tur === "uyari", amber: e.tur === "aktar", tur: e.tur, yeni: Date.now() / 1000 - e.zaman < 60 };
    });
    const logDeco = (e: (typeof logAll)[number], i: number) => ({
      t: e.t, ev: e.ev, det: e.det, sys: e.sys, ic: e.warn ? IC.alert : e.amber ? IC.download : IC[KATEGORI_SIMGE[e.cat]],
      bg: e.warn ? "#FDECEC" : e.amber ? "#FDF3E3" : "#E3EDFF", fg: e.warn ? "#A61B1B" : e.amber ? "#B45309" : "#1D5BD8", dl: Math.min(i, 14) * 20 + "ms", rowBg: e.yeni ? "#F5F9FF" : "transparent",
    });
    const recentLog = logAll.slice(0, 6).map(logDeco);
    const LF = [["hepsi", "Tümü"], ["erisim", "Erişim"], ["dosya", "Dosya"], ["guvenlik", "Güvenlik"], ["bakim", "Bakım"]];
    const logFilts = LF.map((f) => ({
      l: f[1], n: String(f[0] === "hepsi" ? logAll.length : logAll.filter((e) => e.cat === f[0]).length), on: st.logFilt === f[0] ? "true" : "false",
      bg: st.logFilt === f[0] ? "#0A1F44" : "#fff", c: st.logFilt === f[0] ? "#fff" : "#26364D", bd: st.logFilt === f[0] ? "#0A1F44" : "#D8E3F3", pick: set({ logFilt: f[0] }),
    }));
    const logRows = logAll.filter((e) => st.logFilt === "hepsi" || e.cat === st.logFilt).map(logDeco);
    const wrongN = logAll.filter((e) => e.warn).length;
    const logStats = [
      { v: String(logAll.filter((e) => e.tur === "acilis").length), l: "Açılış", ic: IC.unlock },
      { v: String(wrongN), l: "Güvenlik uyarısı", ic: IC.alert, warn: true },
      { v: String(logAll.filter((e) => e.cat === "dosya").length), l: "Dosya işlemi", ic: IC.file },
      { v: String(logAll.filter((e) => e.amber).length), l: "Şifresiz dışa aktarma", ic: IC.download, amber: true },
    ].map((s: any, i) => ({ ...s, bg: s.warn ? "#FDECEC" : s.amber ? "#FDF3E3" : "#E3EDFF", fg: s.warn ? "#A61B1B" : s.amber ? "#B45309" : "#1D5BD8", dl: i * 40 + "ms" }));
    const tiles = [
      { v: String(filesAll.length), l: "Şifreli dosya", s: dirsAll.length + " klasörde", ic: IC.file },
      { v: boyut(totalBytes), l: "Kasadaki veri", s: "Her dosya ayrı anahtarla", ic: IC.lock },
      { v: usbToplam ? boyut(usbBos) : "—", l: "USB'de boş alan", s: usbName + (usbToplam ? " · " + boyut(usbToplam) : ""), ic: IC.usb },
      { v: t?.son_tarama ? gun(t.son_tarama) : "Yok", l: "Son denetim", s: t?.son_tarama ? (lastScanStr.split(" · ")[1] || "") : "Bakım bölümünden başlat", ic: IC.scan },
    ].map((x, i) => ({ ...x, dl: 80 + i * 40 + "ms" }));
    const partialN = (st.ozet?.sahipsiz ?? 0) + (st.ozet?.bozuk.length ?? 0);
    const navDef = [["genel", "Genel bakış", "dash"], ["dosya", "Dosyalar", "folder"], ["etkinlik", "Etkinlik", "act"], ["guvenlik", "Güvenlik", "shield"], ["bakim", "Kasa bakımı", "tool"], ["ayar", "Ayarlar", "gear"]];
    const secWarn = !recKey || seviye === "standart";
    const navs = navDef.map((n) => {
      const on = scr === n[0];
      let badge = "", bBg = "#163A73", bC = "#CFDCF2";
      if (n[0] === "dosya") badge = String(filesAll.length);
      if (n[0] === "etkinlik" && wrongN) { badge = String(wrongN); bBg = "#5C1F2A"; bC = "#FFD9D6"; }
      if (n[0] === "guvenlik" && secWarn) { badge = "!"; bBg = "#6B3A06"; bC = "#FDE7C4"; }
      if (n[0] === "bakim" && partialN) badge = String(partialN);
      return {
        l: n[1], ic: IC[n[2]], cur: on ? "page" : "false", bg: on ? "#1D5BD8" : "transparent", c: on ? "#fff" : "#CFDCF2", sh: on ? "0 6px 16px rgba(29,91,216,.35)" : "none",
        hasBadge: !!badge, badge, bBg: on ? "#1749B0" : bBg, bC: on ? "#fff" : bC, go: () => self.setState({ scr: n[0] as Ekran, sel: {}, menu: null, dlg: null }),
      };
    });
    const PT: Record<string, [string, string]> = {
      genel: ["Genel bakış", "Kasanın durumu ve güvenlik özeti"], dosya: ["Dosyalar", ""], etkinlik: ["Etkinlik", "Kasada olan her şeyin kaydı"],
      guvenlik: ["Güvenlik", "Şifre, kurtarma anahtarı ve kilit ayarları"], bakim: ["Kasa bakımı", "Denetim, onarım ve USB'deki programlar"], ayar: ["Ayarlar", "Görünüm ve dosya tercihleri"],
    };
    const pt = PT[scr] || ["", ""];
    const kdfs = (["standart", "yuksek", "cokyuksek"] as Seviye[]).map((k) => {
      const ta = tahmin(k);
      const bellek = ta ? (ta.bellek_mib >= 1024 ? ta.bellek_mib / 1024 + " GiB" : ta.bellek_mib + " MiB") : { standart: "64 MiB", yuksek: "256 MiB", cokyuksek: "1 GiB" }[k];
      return {
        l: SEVIYE_AD[k], m: bellek, t: ta ? kisaSure(ta.saniye) : "", rec: k === "yuksek", on: seviye === k, bd: seviye === k ? "#1D5BD8" : "#D8E3F3", bg: seviye === k ? "#F2F7FF" : "#fff",
        pick: () => { if (seviye !== k) self.setState({ dlg: "seviye", seviyeHedef: k, svPw: "", dlgErr: "" }); },
      };
    });
    const autos = [5, 10, 30].map((m) => ({
      l: m + " dk", on: t?.otomatik_kilit_dk === m ? "true" : "false", bg: t?.otomatik_kilit_dk === m ? "#1D5BD8" : "#fff", c: t?.otomatik_kilit_dk === m ? "#fff" : "#0B1B33",
      pick: () => void self.tercihDegistir({ otomatik_kilit_dk: m }, "Otomatik kilit " + m + " dakika olarak ayarlandı."),
    }));
    const tg = (on: boolean, l: string, d: string, tikla: () => void, kilitli = false) => ({ l, d, on: on ? "true" : "false", cls: (on ? "tgOn" : "tgOff") + (kilitli ? " tgLock" : ""), click: tikla });
    const herZaman = (msg: string) => () => self.say(msg);
    const lockToggles = [
      tg(!!t?.uykuda_kilitle, "Bilgisayar uykuya geçince kilitle", "Kapak kapanınca da geçerli", () => void self.tercihDegistir({ uykuda_kilitle: !t?.uykuda_kilitle })),
      tg(true, "USB çıkarılınca anahtarları sil", "Her zaman açık", herZaman("Bu ayar güvenlik için her zaman açıktır."), true),
      tg(true, "Pencere kapanınca kilitle", "Her zaman açık", herZaman("Bu ayar güvenlik için her zaman açıktır."), true),
    ];
    const genToggles = [
      tg(t?.uzanti_goster !== false, "Dosya uzantılarını göster", "Örneğin .pdf, .jpg", () => void self.tercihDegistir({ uzanti_goster: !(t?.uzanti_goster !== false) })),
    ];
    const fileToggles = [
      tg(t?.aktarma_uyarisi !== false, "Dışa aktarmadan önce uyar", "Şifresiz kopya oluşacağını her seferinde hatırlat", () => void self.tercihDegistir({ aktarma_uyarisi: !(t?.aktarma_uyarisi !== false) })),
      tg(true, "Silmeden önce sor", "Çöp kutusu olmadığı için her zaman açık", herZaman("Bu ayar her zaman açıktır, çünkü silinen dosya geri gelmez."), true),
    ];
    const lvSteps = LV.map((m, i) => ({ t: m + " dk", bg: ["#E3EDFF", "#C7DAFD", "#9DB8E3", "#2F6BE0", "#1749B0"][i], c: i >= 3 ? "#fff" : "#0A1F44" }));
    const progs = (["windows", "linux"] as Sistem[]).map((s) => {
      const p = programlar.find((x) => x.sistem === s);
      const ok = !!p && (p.uygulama || p.komut_satiri);
      const parca = p ? [p.uygulama ? "uygulama" : "", p.komut_satiri ? "komut satırı" : ""].filter(Boolean).join(" + ") : "";
      return {
        n: s === "windows" ? "Windows" : "Linux",
        d: s === "windows" ? "windows\\EmanetKasa.exe, emanet.exe" : "linux/EmanetKasa.AppImage, emanet",
        ok, missing: !ok, durum: ok ? "Yüklü · " + parca : "",
        add: async () => {
          try {
            const yeni = await api.programEkle(s);
            self.setState({ paket: yeni });
            const var_ = yeni.some((x) => x.sistem === s && (x.uygulama || x.komut_satiri));
            self.say(var_ ? (s === "windows" ? "Windows" : "Linux") + " programı USB'ye kopyalandı." : "Bu pakette o sistemin programı yok. Releases sayfasından birleşik paketi indir.");
            void self.yenile();
          } catch (e) { self.say(hataYap(e).mesaj); }
        },
      };
    });
    const moveSkip = selObjs.filter((x) => x.t === "klasor").map((x) => x.to!);
    const moveTargets = treeBase.filter((tb) => !moveSkip.some((p) => tb.p === p || tb.p.indexOf(p + "/") === 0)).map((tb) => {
      const dep = tb.p === "/" ? 0 : tb.p.split("/").length - 1;
      return { n: tb.n, pad: 8 + dep * 18 + "px", on: st.moveTo === tb.p, bg: st.moveTo === tb.p ? "#E3EDFF" : "transparent", pick: set({ moveTo: tb.p }) };
    });
    const s1sc = puan(st.guc2, st.s1);
    const dlgW = st.dlg === "viewer" ? "780px" : st.dlg === "recYeni" ? "560px" : "470px";
    const vZoom = st.zoom / 100;
    const yeniKurtarmaHazir = st.newKeyGroups.length > 0;
    const hedefSeviye = tahmin(st.seviyeHedef);

    const winRef = (el: HTMLElement | null) => { self.win = el; };
    const pencere = getCurrentWindow();

    return {
      ic: IC, winRef,
      winClick: () => { if (self.state.menu) self.setState({ menu: null }); },
      winDrag: (e: MouseEvent) => {
        if (e.button !== 0 || (e.target as HTMLElement).closest("button")) return;
        if (e.detail === 2) return;
        void pencere.startDragging().catch(() => undefined);
      },
      winMin: () => void pencere.minimize().catch(() => undefined),
      winMax: (e?: MouseEvent) => { if (e && (e.target as HTMLElement).closest?.("button") && e.type === "dblclick") return; void pencere.toggleMaximize().catch(() => undefined); },
      winClose: async () => { await api.kilitle().catch(() => undefined); void pencere.close().catch(() => undefined); },
      usbName, sistemAdi: st.sistemAdi || "—", version: durum?.surum ? "v" + durum.surum : "",
      versionNote: "Çevrimdışı şifreli kasa · " + (st.sistemAdi || "") + " sürümü",
      appMode: app, centerMode: !app,
      topState: scr === "kilitli" ? "Bekleme süresi" : isSetup ? "Kurulum" : scr === "yukleniyor" ? "Hazırlanıyor" : "Kasa kilitli", idleText,
      heroIcon: isSetup ? IC.usb : IC.lock, isSetup, isLockish: !isSetup,
      steps,
      isKur1: scr === "kur1", isKur2: scr === "kur2", isKur3: scr === "kur3", isKur4: scr === "kur4", isKur5: scr === "kur5", isKuruluyor: scr === "kuruluyor", isKur6: scr === "kur6",
      isKilit: scr === "kilit", isKilitli: scr === "kilitli", isKurtar: scr === "kurtar",
      drives, noDrives: !st.klasorModu && !st.drives.length, fatWarn: !!sec && sec.fat32 && !sec.kasa_var, refreshDrives: () => void self.suruculeriYenile(true),
      win: st.win && winVar, lin: st.lin && linVar,
      togWin: () => { if (winVar) self.setState({ win: !st.win }); else self.say("Bu pakette Windows programı yok. İkisini birden kurmak için birleşik paketi indir."); },
      togLin: () => { if (linVar) self.setState({ lin: !st.lin }); else self.say("Bu pakette Linux programı yok. İkisini birden kurmak için birleşik paketi indir."); },
      noProg: (winVar || linVar) && !(st.win && winVar) && !(st.lin && linVar),
      winBd: st.win && winVar ? "#1D5BD8" : "#D8E3F3", winBg: !winVar ? "#F3F5F8" : st.win ? "#F2F7FF" : "#fff", linBd: st.lin && linVar ? "#1D5BD8" : "#D8E3F3", linBg: !linVar ? "#F3F5F8" : st.lin ? "#F2F7FF" : "#fff",
      winNote: winVar ? "Windows 10 (22H2) ve Windows 11 · yaklaşık 150 MB" : "Bu pakette Windows programı yok. İkisini birden kurmak için birleşik paketi indir.",
      winNoteC: winVar ? "#5A6A80" : "#7A5A1F",
      winDis: !winVar, linDis: !linVar,
      sysIntro: winVar && linVar
        ? "Seçtiğin programlar USB'ye kopyalanır. Aynı kasa ikisinde de açılır, sonradan diğerini de ekleyebilirsin."
        : "Bu paket yalnız " + (winVar ? "Windows" : "Linux") + " programını taşıyor. Aynı kasayı iki sistemde de açmak istersen Releases sayfasından birleşik paketi indir.",
      linNote: linVar ? "Arch, Ubuntu, Fedora ve diğerleri · kurulum gerekmez" : "Bu pakette Linux programı yok. İkisini birden kurmak için birleşik paketi indir.",
      linNoteC: linVar ? "#5A6A80" : "#7A5A1F",
      usbRoot,
      p1: st.p1, p2: st.p2,
      onP1: (e: any) => { self.setState({ p1: e.target.value }); self.guclendir("guc1", e.target.value); },
      onP2: (e: any) => self.setState({ p2: e.target.value }),
      onCaps: (e: KeyboardEvent) => { const c = !!e.getModifierState?.("CapsLock"); if (c !== self.state.caps) self.setState({ caps: c }); }, caps: st.caps,
      hasP1: sc >= 0, meterSegs: segsFor(sc), meterC: MCo[Math.max(sc, 0)], meterL: ML[Math.max(sc, 0)], meterH: MH[Math.max(sc, 0)], meterT: st.guc1?.sure || "…",
      mismatch: !!st.p2 && st.p1 !== st.p2,
      recChoose: !st.recShown, recPending: !st.recShown && st.rec === "evet", recShown: st.recShown,
      recOn: st.rec === "evet", recOff: st.rec === "hayir", recOnS: st.rec === "evet" ? "true" : "false", recOffS: st.rec === "hayir" ? "true" : "false",
      recYes: set({ rec: "evet" }), recNo: set({ rec: "hayir" }),
      recYesBg: st.rec === "evet" ? "#1D5BD8" : "#fff", recYesC: st.rec === "evet" ? "#fff" : "#0B1B33", recNoBg: st.rec === "hayir" ? "#1D5BD8" : "#fff", recNoC: st.rec === "hayir" ? "#fff" : "#0B1B33",
      keyGroups, recIn: st.recIn, onRecIn: (e: any) => self.setState({ recIn: e.target.value }),
      copyKey: () => void self.anahtariKopyala(st.newKeyGroups.length ? st.newKeyGroups : st.recGroups),
      printKey: () => self.anahtariYazdir(st.newKeyGroups.length ? st.newKeyGroups : st.recGroups),
      saveKey: () => void self.anahtariKaydet(),
      progDone: ew || el ? progText + " programı USB'ye kopyalandı" : "Program kopyalanmadı; sonra Bakım bölümünden eklenebilir",
      recDone: st.recGroups.length || st.recShown ? "Kurtarma anahtarı oluşturuldu ve doğrulandı" : "Kurtarma anahtarı oluşturulmadı",
      acilisZaman: st.acilis ? zaman(st.acilis).replace(/^Bugün/, "bugün") : "—", esik: String(esik),
      usbOtherText: usbToplam ? boyut(Math.max(usbToplam - usbBos - kasaDisk, 0)) : "—",
      progText, sumUsb: sec ? sec.ad + " · " + sec.dosya_sistemi : klasorModu ? kasaKonum : "Seçilmedi",
      sumPw: sc >= 0 ? ML[sc] + " · " + st.p1.length + " karakter" : "Belirlenmedi",
      sumRec: st.rec === "evet" ? "Kasa oluşturulunca anahtar gösterilecek ve doğrulanacak" : "Kurtarma anahtarı yok",
      kSteps, kPct: Math.min(100, st.kStep * 20) + "%",
      showSetupNav: scr !== "kuruluyor", showBack: step > 1 && step < 6 && !st.kuruldu, back: () => self.setState({ scr: ("kur" + (step - 1)) as Ekran }),
      nextOff, nextLabel: step === 5 ? "Kasayı oluştur" : step === 6 ? "Kasayı aç" : "Devam",
      next: () => { if (!nextOff) void self.kurulumIleri(step); },
      pw: st.pw, onPw: (e: any) => self.setState({ pw: e.target.value, err: "" }), pwType: st.show ? "text" : "password",
      showLabel: st.show ? "Şifreyi gizle" : "Şifreyi göster", showIcon: st.show ? IC.eyeOff : IC.eye, togShow: () => self.setState({ show: !st.show }),
      submitPw: (e: Event) => { e.preventDefault(); void self.ac(); }, notOpening: !st.opening, isOpening: !!st.opening, openSteps,
      hasErr: !!st.err, err: st.err, showTries: st.wrong > 0 && st.wrong < esik, tries,
      goKurtar: () => self.setState({ scr: "kurtar", rkIn: "", np1: "", np2: "", err: "" }),
      shakeCls: st.shake ? (st.shake % 2 ? "shA" : "shB") : "",
      ringOff: String(351.9 * (1 - st.lockSec / (st.lockTotal || 1))), countdown: String(mm).padStart(2, "0") + ":" + String(ss).padStart(2, "0"),
      nextMin: LV[Math.min(st.level + 1, 4)], lvChips,
      rkIn: st.rkIn, onRk: (e: any) => self.setState({ rkIn: e.target.value, err: "" }), rkHint: rkClean.length + " / 56 karakter · tireler ve boşluklar önemsizdir",
      np1: st.np1, np2: st.np2, onNp1: (e: any) => self.setState({ np1: e.target.value }), onNp2: (e: any) => self.setState({ np2: e.target.value }), npMismatch: !!st.np2 && st.np1 !== st.np2,
      kurtarOff: st.mesgul || rkClean.length < 56 || !st.np1 || st.np1 !== st.np2,
      kurtarOk: () => void self.kurtarmaIleAc(),
      jumpKilit: () => self.setState({ scr: "kilit", err: "", pw: "", opening: 0 }),
      goDosya: () => self.setState({ scr: "dosya" }), goGuvenlik: () => self.setState({ scr: "guvenlik" }), goEtkinlik: () => self.setState({ scr: "etkinlik" }),
      navs, totalFilesText: filesAll.length + " dosya", kasaSize: boyut(totalBytes), kasaSizeAll: boyut(kasaDisk),
      usbKasaW: usbToplam ? pct(Math.max(kasaDisk / usbToplam, 0.012)) : "0%", usbOtherW: usbToplam ? pct(Math.max(usbToplam - usbBos - kasaDisk, 0) / usbToplam) : "0%",
      usbFree: boyut(usbBos), usbTotalText: usbToplam ? boyut(usbToplam) : "—", usbFs,
      eject: () => void self.kilitle("Kasa kilitlendi. USB belleği artık güvenle çıkarabilirsin."),
      lockNow: () => void self.kilitle(),
      pageTitle: pt[0], pageSub: scr === "dosya" ? this.konum(st.folder) + " · " + filesAll.length + " şifreli dosya" : pt[1],
      q: st.q, onQ: (e: any) => { const v: string = e.target.value; if (v && self.state.scr !== "dosya") self.setState({ q: v, sel: {}, scr: "dosya" }); else self.setState({ q: v, sel: {} }); },
      clearQ: set({ q: "", sel: {} }),
      addFiles: () => { if (self.state.scr !== "dosya") self.setState({ scr: "dosya" }); void self.dosyaSecVeEkle(false); },
      addFolder: () => { if (self.state.scr !== "dosya") self.setState({ scr: "dosya" }); void self.dosyaSecVeEkle(true); },
      isGenel: scr === "genel", isDosya: scr === "dosya", isEtkinlik: scr === "etkinlik", isGuvenlik: scr === "guvenlik", isBakim: scr === "bakim", isAyar: scr === "ayar",
      gaugeOff: String(339.3 * (1 - okCount / checks.length)), okCount: String(okCount),
      gaugeNote: okCount === checks.length ? "Her şey yolunda. Önerilen tüm ayarlar açık." : checks.length - okCount + " öneri var. Aşağıdaki listeden tek tıkla düzeltebilirsin.",
      tiles, kinds, checks, recentLog, kdfMem, kdfTur: String(bilgi?.kdf_tur ?? 3),
      kdfTime: (tahmin(seviye) ? kisaSure(tahmin(seviye)!.saniye) : "ölçülüyor") + " (bu bilgisayarda)",
      kasaKonum: kasaKonum || "—", kasaKimlik: bilgi?.kimlik || "—",
      tree, crumbs,
      vList: set({ view: "liste" }), vGrid: set({ view: "izgara" }), vListS: st.view === "liste" ? "true" : "false", vGridS: st.view === "izgara" ? "true" : "false",
      vListBg: st.view === "liste" ? "#1D5BD8" : "#fff", vListC: st.view === "liste" ? "#fff" : "#26364D", vGridBg: st.view === "izgara" ? "#1D5BD8" : "#fff", vGridC: st.view === "izgara" ? "#fff" : "#26364D",
      sort: st.sort, onSort: (e: any) => self.setState({ sort: e.target.value }),
      dlgNewDir: set({ dlg: "yeniKlasor", newDirIn: "", dlgErr: "" }),
      openOff: !(one && icinde(one)), noSel: selCount === 0, notOne: selCount !== 1,
      openSel: () => { if (one) self.ac_(one); },
      exportSel: () => { if (!selCount) return; if (t?.aktarma_uyarisi !== false) self.setState({ dlg: "aktar", menu: null, dlgErr: "" }); else void self.disaAktar(); },
      exportFromViewer: () => { self.onizlemeyiBirak(); self.setState({ dlg: "aktar", dlgErr: "" }); },
      moveSel: () => { if (selCount) self.setState({ dlg: "tasi", moveTo: "/", menu: null, dlgErr: "" }); },
      renameSel: () => { if (one) self.setState({ dlg: "adlandir", renameIn: one.n, menu: null, dlgErr: "" }); },
      deleteSel: () => { if (selCount) self.setState({ dlg: "sil", menu: null, dlgErr: "" }); },
      filts,
      showBanner: partialN > 0 && !searching && st.folder === "/",
      partialTitle: partialN ? "Yarım kalan " + partialN + " işlem bulundu." : "",
      partialText: "Bir ekleme ya da silme sırasında USB çıkarılmış olabilir. Tam denetim yarım kalanları toparlar.",
      partial: partialN > 0, noPartial: partialN === 0,
      bannerAdd: () => { self.setState({ scr: "bakim" }); void self.tara("tam"); },
      bannerDrop: () => undefined,
      searching, resultCount: String(resultCount),
      listView: st.view === "liste", gridView: st.view === "izgara",
      hasRows: rows.length > 0, noRows: rows.length === 0, rows,
      allSel: rows.length > 0 && list.every((x) => st.sel[x.id]),
      toggleAll: () => { const s: Record<string, true> = {}; if (!list.every((x) => st.sel[x.id])) list.forEach((x) => { s[x.id] = true; }); self.setState({ sel: s }); },
      emptyIc: searching ? IC.search : IC.folder,
      emptyTitle: searching ? "Sonuç yok" : emptyFolder ? (st.folder === "/" && !all.length ? "Kasan boş" : "Bu klasör boş") : "Bu filtrede dosya yok",
      emptyText: searching ? "Başka bir kelime dene. Arama dosya adlarında yapılır, içerikte değil." : "Dosyaları buraya sürükle ya da Dosya ekle düğmesini kullan. Eklenen her dosya ayrı anahtarla şifrelenir.",
      emptyCta: !searching,
      countText: searching ? resultCount + " sonuç" : list.length + " öğe", selText: selCount ? selCount + " seçili · " + boyut(detSelSize) : "",
      hasQueue: st.queue.length > 0, qRunning: qLeft > 0, qIdle: qLeft === 0, qOpen: st.qOpen, toggleQ: () => self.setState({ qOpen: !st.qOpen }), qToggleL: st.qOpen ? "Gizle" : "Göster",
      qSummary: qLeft ? qLeft + " işlem sürüyor" : "Tümü tamamlandı", queueRows: qRows,
      drag: st.drag, folderTitle: this.etiket(st.folder), folderInfo: dirCount(st.folder) + " öğe · " + boyut(folderBytes),
      onDragOver: (e: DragEvent) => e.preventDefault(), onDragLeave: () => undefined, onDrop: (e: DragEvent) => e.preventDefault(),
      detNone: selCount === 0, detFile: !!oneFile, detDir: !!oneDir, detMulti: selCount > 1,
      dName: one ? one.n : "", dType: oneFile ? TUR[oneFile.t] || "Dosya" : "", dSize: oneFile ? boyut(oneFile.b) : "", dIc: oneFile ? IC[SIMGE[oneFile.t] || "file"] : IC.file,
      dIsImg: !!oneFile && CINS[oneFile.t] === "resim", dIsDoc: !!oneFile && CINS[oneFile.t] === "belge", dIsOther: !!oneFile && CINS[oneFile.t] !== "resim" && CINS[oneFile.t] !== "belge",
      dPrevBg: oneFile && CINS[oneFile.t] === "resim" ? "#C7DAFD" : "#EEF4FF", dNoOpen: !!oneFile && !ICERIDE[oneFile.t],
      dLoc: oneFile ? this.konum(oneFile.f) : "", dDate: oneFile ? gun(oneFile.ts) : "",
      dEncSize: oneFile ? boyut(bilgi?.boyut_gizleme ? Math.ceil((oneFile.b + 40) / 65536) * 65536 : oneFile.b + 40 + Math.ceil(Math.max(oneFile.b, 1) / 65536) * 16) : "",
      dEnc: "Adı ve içeriği şifreli .mkc", dInteg: t?.son_tarama ? "Son denetim · " + gun(t.son_tarama) : "Henüz denetlenmedi",
      dDirInfo: oneDir ? dirCount(oneDir.to!) + " öğe · " + boyut(underFiles(oneDir.to!).reduce((a, x) => a + x.b, 0)) : "",
      selCount: String(selCount), selSize: boyut(detSelSize), clearSel: set({ sel: {} }),
      hasMenu: !!st.menu && app, menuX: (st.menu ? st.menu.x : 0) + "px", menuY: (st.menu ? st.menu.y : 0) + "px", menuTitle: one ? one.n : selCount + " öğe seçili",
      menuOpenOp: !icinde(one) ? ".45" : "1", menuOneOp: selCount !== 1 ? ".45" : "1",
      logFilts, logRows, logStats,
      pwDate, dlgSifre: set({ dlg: "sifre", s0: "", s1: "", s2: "", guc2: null, dlgErr: "" }),
      recKey, noRecKey: !recKey, recStatus: recKey ? "Oluşturuldu" + (recDate ? " · " + recDate : "") + " · 14 grup" : "Oluşturulmadı", recNewL: recKey ? "Yenisini oluştur" : "Oluştur",
      recIcBg: recKey ? "#E3EDFF" : "#FDF3E3", recIcC: recKey ? "#1D5BD8" : "#B45309",
      dlgRecNew: set({ dlg: "recYeni", newKeyIn: "", newKeyGroups: [], dlgErr: "" }), dlgRecDel: set({ dlg: "recKaldir", dlgErr: "" }), dlgRekey: set({ dlg: "rekey", rekey: null, rkPw: "", dlgErr: "" }),
      kdfs, autos, lockToggles, lvSteps,
      lastScan: lastScanStr, scanIdle: !st.scan, scanning: !!st.scan, scanLabel: st.scan ? (st.scan.mode === "tam" ? "Tam denetim sürüyor…" : "Hızlı denetim sürüyor…") : "",
      scanDone: "", scanTotal: st.scan ? String(st.scan.total) : "0", scanW: "100%",
      scanCur: st.scan ? (st.scan.mode === "tam" ? "Her dosya baştan sona okunup doğrulanıyor" : "Dizin ve dosya başlıkları denetleniyor") : "",
      hasScanRes: !!st.scanRes && !st.scan, scanResText: st.scanRes,
      scanQuick: () => void self.tara("hizli"), scanFull: () => void self.tara("tam"),
      sizeHideCls: bilgi?.boyut_gizleme ? "tgOn tgLock" : "tgOff tgLock", sizeHideS: bilgi?.boyut_gizleme ? "true" : "false",
      togSizeHide: () => self.say("Boyut gizleme kasa kurulurken seçilir; sonradan değiştirilemez."),
      progs,
      usbTest: () => self.say("USB testi kasa kilitliyken komut satırından çalışır: emanet usb-testi. Ayrıntısı docs/USB-TESTI.md dosyasında."),
      genToggles, fileToggles, exportDir: st.exportDir || "Seçilmedi",
      pickExport: async () => {
        const d = await acPenceresi({ directory: true, multiple: false, title: "Dışa aktarma klasörü", defaultPath: st.exportDir || undefined }).catch(() => null);
        if (typeof d === "string") self.setState({ exportDir: d });
      },
      hasDlg: !!st.dlg && app, dlgW, closeDlg: () => self.pencereyiKapat(),
      hasDlgErr: !!st.dlgErr, dlgErr: st.dlgErr,
      dViewer: st.dlg === "viewer", dAktar: st.dlg === "aktar", dSil: st.dlg === "sil", dAdlandir: st.dlg === "adlandir", dYeniKlasor: st.dlg === "yeniKlasor", dTasi: st.dlg === "tasi",
      dSifre: st.dlg === "sifre", dRekey: st.dlg === "rekey", dRecYeni: st.dlg === "recYeni", dRecKaldir: st.dlg === "recKaldir", dSeviye: st.dlg === "seviye",
      vIsText: !!oneFile && ICERIDE[oneFile.t] === "metin", vIsPdf: !!oneFile && ICERIDE[oneFile.t] === "pdf", vIsImg: !!oneFile && ICERIDE[oneFile.t] === "resim",
      vText: st.vText, vFont: Math.round(14 * vZoom) + "px", vPdfW: Math.round(320 * vZoom) + "px", vImgW: Math.round(560 * vZoom) + "px", vImgSrc: st.vImgSrc,
      vPage: String(st.vPage), vPages: String(st.vPages), vBusy: st.vBusy, pdfRef: this.pdfRef, zoomText: st.zoom + "%",
      zoomIn: () => self.setState({ zoom: Math.min(200, st.zoom + 20) }), zoomOut: () => self.setState({ zoom: Math.max(60, st.zoom - 20) }),
      pgPrev: () => self.setState({ vPage: Math.max(1, st.vPage - 1) }), pgNext: () => self.setState({ vPage: Math.min(st.vPages, st.vPage + 1) }),
      exportWhat: exportTargets.length === 1 ? exportTargets[0].n : exportTargets.length + " dosya",
      exportOk: () => void self.disaAktar(),
      delTitle: selCount === 1 && one ? one.n + " kalıcı olarak silinsin mi?" : selCount + " öğe kalıcı olarak silinsin mi?",
      deleteOk: () => void self.islem(() => api.sil(Object.keys(self.state.sel)), selCount === 1 ? "Silindi." : selCount + " öğe silindi.", { sel: {} }),
      renameIn: st.renameIn, onRename: (e: any) => self.setState({ renameIn: e.target.value, dlgErr: "" }), renameOff: st.mesgul || !st.renameIn.trim() || (!!one && st.renameIn.trim() === one.n),
      renameOk: () => { if (one) void self.islem(() => api.yenidenAdlandir(one.id, st.renameIn.trim()), "Ad değiştirildi.", { sel: {} }); },
      newDirIn: st.newDirIn, onNewDir: (e: any) => self.setState({ newDirIn: e.target.value, dlgErr: "" }), newDirOff: st.mesgul || !st.newDirIn.trim(),
      newDirOk: () => void self.islem(() => api.klasorOlustur(st.folder, st.newDirIn.trim()), st.newDirIn.trim() + " klasörü oluşturuldu."),
      moveTitle: selCount === 1 && one ? one.n + " nereye taşınsın?" : selCount + " öğe nereye taşınsın?", moveTargets,
      moveOk: () => {
        const yollar = selObjs.filter((x) => x.f !== st.moveTo).map((x) => x.id);
        if (!yollar.length) { self.setState({ dlg: null }); self.say("Öğeler zaten bu klasörde."); return; }
        void self.islem(() => api.tasi(yollar, st.moveTo), yollar.length + " öğe " + self.etiket(st.moveTo) + " klasörüne taşındı.", { sel: {} });
      },
      s0: st.s0, s1: st.s1, s2: st.s2, onS0: (e: any) => self.setState({ s0: e.target.value, dlgErr: "" }),
      onS1: (e: any) => { self.setState({ s1: e.target.value }); self.guclendir("guc2", e.target.value); }, onS2: (e: any) => self.setState({ s2: e.target.value }),
      hasS1: s1sc >= 0, s1Segs: segsFor(s1sc), s1C: MCo[Math.max(s1sc, 0)], s1L: ML[Math.max(s1sc, 0)], sMismatch: !!st.s2 && st.s1 !== st.s2,
      sifreOff: st.mesgul || !st.s0 || !st.s1 || st.s1 !== st.s2,
      sifreOk: () => void self.islem(async () => { await api.sifreDegistir(st.s0, st.s1); self.setState({ tercihler: await api.tercihler() }); },
        "Şifre değiştirildi. Kurtarma anahtarın geçerli kalmaya devam ediyor.", { s0: "", s1: "", s2: "", guc2: null }),
      rkPw: st.rkPw, onRkPw: (e: any) => self.setState({ rkPw: e.target.value, dlgErr: "" }), rekeyOff: !st.rkPw,
      rekeyIdle: !st.rekey, rekeyRun: st.rekey === "calisiyor", rekeyFin: st.rekey === "bitti",
      rekeyDone: "", rekeyTotal: String(filesAll.length), rekeyW: "100%",
      rekeyStart: () => { if (st.rkPw) void self.anahtarYenile(); },
      svPw: st.svPw, onSvPw: (e: any) => self.setState({ svPw: e.target.value, dlgErr: "" }),
      seviyeAd: SEVIYE_AD[st.seviyeHedef], seviyeOff: st.mesgul || !st.svPw, seviyeBtn: st.mesgul ? "Değiştiriliyor…" : "Değiştir",
      seviyeMetin: "Şifren bu düzeyle yeniden korunur" + (hedefSeviye ? ": Argon2id " + (hedefSeviye.bellek_mib >= 1024 ? hedefSeviye.bellek_mib / 1024 + " GiB" : hedefSeviye.bellek_mib + " MiB") + ", açılış bu bilgisayarda " + kisaSure(hedefSeviye.saniye) : "") + ". Dosyalar yeniden şifrelenmez. Onaylamak için şifreni gir.",
      seviyeOk: () => void self.islem(async () => { await api.seviyeDegistir(st.svPw, st.seviyeHedef); }, "Şifre koruma düzeyi " + SEVIYE_AD[st.seviyeHedef] + " oldu.", { svPw: "" }),
      recNewIdle: !yeniKurtarmaHazir, recNewReady: yeniKurtarmaHazir, recNewStart: () => void self.kurtarmaOlustur(),
      newKeyGroups, newKeyIn: st.newKeyIn, onNewKey: (e: any) => self.setState({ newKeyIn: e.target.value }),
      recNewOff: st.newKeyIn.trim().toUpperCase() !== (nk[DOGRULAMA_GRUBU] || "").toUpperCase(),
      recNewOk: async () => {
        await api.kurtarmaUnut().catch(() => undefined);
        self.setState({ dlg: null, newKeyGroups: [], newKeyIn: "" });
        self.say("Yeni kurtarma anahtarı doğrulandı.");
      },
      recDelOk: () => void self.islem(async () => { await api.kurtarmaKaldir(); }, "Kurtarma anahtarı kaldırıldı. Kasa artık yalnızca şifreyle açılır."),
      hasToast: !!st.toast, toast: st.toast,
    };
  }
}

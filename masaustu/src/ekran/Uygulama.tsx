// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only
// Kasa durumu, kilit, ekleme kuyruğu ve bakım ekranları. Görünüm onaylı maketten üretilen
// Gorunum.tsx'tir; dosya ekranı (dosyalar/) maketteki yuvaya yerleşir. Burada yalnızca durum
// tutulur ve Rust komutları çağrılır. Şifreleme, anahtarlar ve şifreler
// JavaScript'te işlenmez: şifre girildiği anda Rust'a gönderilir ve alan temizlenir.

import { Component } from "react";
import { flushSync } from "react-dom";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { downloadDir } from "@tauri-apps/api/path";
import { open as acPenceresi, save as kaydetPenceresi } from "@tauri-apps/plugin-dialog";
import {
  api, hataYap, type AcilisOzeti, type Cakisma, type CopOgesi, type Durum, type EklemeSonucu, type Etkinlik, type Ilerleme, type KasaBilgisi,
  type ProgramDurumu, type Seviye, type SeviyeTahmini, type SifreGucu, type Sistem,
  type Surucu, type Tercihler,
} from "../api";
import { anahtarTemiz, boyut, gun, kisaSure, zaman } from "../bicim";
import { KasaDizini, konumMetni } from "./dosyalar/dizin";
import { DosyaEkrani } from "./dosyalar/DosyaEkrani";
import { gecmisiOnar, geri, geriVar, git, ILK_GECMIS, ileri, ileriVar, simdiki, type Gecmis } from "./dosyalar/gezinme";
import { cakisanKaynaklar } from "./dosyalar/islemler";
import { kucukResimleriBirak } from "./dosyalar/resimYukleyici";
import { protokolBildir } from "./dosyalar/medya";
import { CakismaPenceresi } from "./dosyalar/Pencereler";
import type { Bildirim, DosyaEylemleri, Gorunus, KuyrukSatiri } from "./dosyalar/turler";
import { pencereAcik } from "./ortak/Pencere";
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
type Pencere = null | "sifre" | "rekey" | "recYeni" | "recKaldir" | "seviye";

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
  dizin: KasaDizini; cop: CopOgesi[]; bilgi: KasaBilgisi | null; tercihler: Tercihler | null; gunluk: Etkinlik[]; ozet: AcilisOzeti | null;
  gecmis: Gecmis; copte: boolean; gorunus: Gorunus; q: string;
  dlg: Pencere; dlgErr: string; mesgul: boolean; bildirim: Bildirim | null; drag: boolean;
  queue: KuyrukSatiri[]; ekleniyor: boolean; iptalEdiliyor: boolean; logFilt: string;
  /** Eklemede aynı adlı dosyalar çıktı; kullanıcının seçimi beklenir. */
  cakisma: { adlar: string[]; bitti: (c: Cakisma) => void } | null;
  scan: { mode: "hizli" | "tam"; total: number } | null; scanRes: string;
  s0: string; s1: string; s2: string; guc2: SifreGucu | null;
  rekey: "calisiyor" | "bitti" | null; rkPw: string; svPw: string; seviyeHedef: Seviye;
  newKeyGroups: string[]; newKeyIn: string;
  exportDir: string; idle: number;
  /** Kasa klasörü önceden verilmiş (EMANET_KASA): kurulum USB yerine doğrudan o klasöre yapılır. */
  klasorModu: boolean;
  acilis: number;
}

const BOS_DIZIN = new KasaDizini([]);
/** Kilitlenince arayüzde kasadan hiçbir ad, liste ya da pencere kalmaz. */
const KILITLI = {
  dizin: BOS_DIZIN, cop: [] as CopOgesi[], bilgi: null, gunluk: [] as Etkinlik[], ozet: null, gecmis: ILK_GECMIS, copte: false, q: "", queue: [] as KuyrukSatiri[],
  cakisma: null, scan: null, rekey: null, dlg: null, dlgErr: "", drag: false, pw: "", err: "", opening: 0,
  s0: "", s1: "", s2: "", guc2: null, rkPw: "", svPw: "", newKeyGroups: [] as string[], newKeyIn: "", scanRes: "",
};

function sinir(n: number, a: number, b: number): number { return Math.max(a, Math.min(b, n)); }

export class Uygulama extends Component<object, S> {
  state: S = {
    scr: "yukleniyor", durum: null, sistemAdi: "", drives: [], usb: null, paket: [], seviyeler: [],
    win: true, lin: true, p1: "", p2: "", guc1: null,
    rec: "evet", recIn: "", recGroups: [], recShown: false, kuruldu: false, kStep: 0, caps: false,
    pw: "", show: false, err: "", wrong: 0, shake: 0, opening: 0, lockSec: 0, lockTotal: 300, level: 0,
    rkIn: "", np1: "", np2: "",
    dizin: BOS_DIZIN, cop: [], bilgi: null, tercihler: null, gunluk: [], ozet: null,
    gecmis: ILK_GECMIS, copte: false, gorunus: { izgara: false, resimBoyu: 120, siralama: { alan: "ad", azalan: false }, ayrinti: null }, q: "",
    dlg: null, dlgErr: "", mesgul: false, bildirim: null, drag: false, queue: [], ekleniyor: false, iptalEdiliyor: false, logFilt: "hepsi", cakisma: null,
    scan: null, scanRes: "", s0: "", s1: "", s2: "", guc2: null,
    rekey: null, rkPw: "", svPw: "", seviyeHedef: "yuksek", newKeyGroups: [], newKeyIn: "",
    exportDir: "", idle: 600, klasorModu: false, acilis: 0,
  };

  private kapatanlar: Array<UnlistenFn | (() => void)> = [];
  private saatIv = 0; private bekIv = 0; private acIv = 0; private kurIv = 0;
  private tt = 0; private qt = 0; private panoT = 0; private gucT = 0;
  private sonTik = Date.now();
  private eklemeSurer = false;
  /** Video ya da ses oynuyor: kullanıcı ekran başında sayılır, otomatik kilit sayacı durur. */
  private oynuyor = false;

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
    kucukResimleriBirak();
  }

  private async basla(): Promise<void> {
    try {
      const [d, sis] = await Promise.all([api.durum(), api.sistem()]);
      // WebKitGTK medyayı özel protokolden oynatamaz; orada doğrudan bellekteki kopya kullanılır.
      if (sis !== "Windows") protokolBildir("calismiyor");
      const indir = await downloadDir().catch(() => "");
      this.setState({ durum: d, sistemAdi: sis, exportDir: indir });
      if (d.kasa_var) this.kilideGec(d);
      else await this.kurulumaGec(d);
    } catch (e) {
      this.setState({ scr: "kilit", err: hataYap(e).mesaj });
    }
  }

  // ── yardımcılar ────────────────────────────────────────────────────────

  private say(ileti: string): void { this.bildir({ ileti }); }

  private bildir(b: Bildirim): void {
    clearTimeout(this.tt);
    this.setState({ bildirim: b });
    this.tt = window.setTimeout(() => this.setState({ bildirim: null }), b.eylem ? 8000 : 3600);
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
    if (this.state.scan || this.state.rekey === "calisiyor" || this.eklemeSurer || this.oynuyor) return;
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
    this.setState({ scr: "kilitli", lockSec: sn, lockTotal: Math.max(LV[lv] * 60, sn), level: lv, wrong: yanlis, pw: "", opening: 0, dlg: null });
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
    const [ogeler, bilgi, gunluk, tercihler, d, cop] = await Promise.all([api.agac(), api.bilgi(), api.gunluk(), api.tercihler(), api.durum(), this.copOku()]);
    this.setState({
      ...KILITLI, dizin: new KasaDizini(ogeler), cop, bilgi, gunluk, tercihler, durum: d, ozet: oz, scr: ekran,
      wrong: 0, level: 0, idle: tercihler.otomatik_kilit_dk * 60, acilis: Math.floor(Date.now() / 1000), recGroups: [], recIn: "", recShown: false,
    });
  }

  /** Çöp okunamazsa kasa yine açılır; çöp boş görünür. */
  private copOku(): Promise<CopOgesi[]> { return api.copListesi().catch(() => []); }

  private async yenile(): Promise<void> {
    if (!this.uygulamada()) return;
    try {
      const [ogeler, bilgi, gunluk, cop] = await Promise.all([api.agac(), api.bilgi(), api.gunluk(), this.copOku()]);
      if (!this.uygulamada()) return; // bu arada kilitlendi: okunan adlar ekrana dönmesin
      const dizin = new KasaDizini(ogeler);
      this.setState({ dizin, cop, bilgi, gunluk, gecmis: gecmisiOnar(this.state.gecmis, (y) => dizin.enYakin(y)) });
    } catch (e) {
      const h = hataYap(e);
      if (h.kod === "acik_degil") void this.kilitle("Kasa kilitlendi.");
      else this.say(h.mesaj);
    }
  }

  /** Kasaya ait her şeyi ekrandan ve bellekten bırakır; açık video durur, jetonu ve adresi kapanır. */
  private ekraniBosalt(scr: Ekran): void {
    clearInterval(this.acIv);
    this.oynuyor = false;
    this.cakismaBekleyen?.("atla"); // bekleyen ekleme sorusu sonuçlansın, yarım kalmasın
    flushSync(() => this.setState({ ...KILITLI, scr }));
    kucukResimleriBirak();
  }

  private async kilitle(msg?: string): Promise<void> {
    if (!this.uygulamada()) return;
    this.ekraniBosalt("yukleniyor");
    await api.kilitle().catch(() => undefined);
    const d = await api.durum().catch(() => this.state.durum);
    this.setState({ scr: "kilit", durum: d });
    this.say(msg || "Kasa kilitlendi. Anahtarlar bellekten silindi.");
  }

  private cikarildi(): void {
    this.ekraniBosalt("kilit");
    api.durum().then((d) => this.setState({ durum: d })).catch(() => undefined);
    this.say("USB bellek çıkarıldı. Kasa kilitlendi ve anahtarlar bellekten silindi.");
  }

  // ── dosyalar ───────────────────────────────────────────────────────────

  /** Dosya ekranına verilen eylemler; nesne hiç değişmez, ekran yalnız verisi değişince çizilir. */
  private readonly dosyaEylemleri: DosyaEylemleri = {
    git: (k) => this.setState((s) => ({ gecmis: git(s.gecmis, k), q: "", copte: false })),
    // Çöp kutusundan geri dönmek, açılmadan önceki klasörü gösterir.
    geri: () => this.setState((s) => (s.copte ? { copte: false, q: "", gecmis: s.gecmis } : { gecmis: geri(s.gecmis), q: "", copte: false })),
    ileri: () => this.setState((s) => ({ gecmis: ileri(s.gecmis), q: "", copte: false })),
    copuGoster: () => this.setState({ copte: true, q: "" }),
    aramayiTemizle: () => this.setState({ q: "" }),
    gorunusSec: (g) => this.setState((s) => ({ gorunus: { ...s.gorunus, ...g } })),
    ekle: (klasor) => void this.dosyaSecVeEkle(klasor),
    eklemeyiIptalEt: () => {
      this.setState({ iptalEdiliyor: true });
      api.eklemeIptal().catch((e) => { this.setState({ iptalEdiliyor: false }); this.say(hataYap(e).mesaj); });
    },
    disaAktar: (yollar) => void this.disaAktar(yollar),
    aktarmaKlasoruSec: () => void this.aktarmaKlasoruSec(),
    yenile: () => this.yenile(),
    bildir: (b) => this.bildir(b),
    oynatma: (suruyor) => { this.oynuyor = suruyor; if (!suruyor) this.hareket(); },
    tamDenetim: () => { this.setState({ scr: "bakim" }); void this.tara("tam"); },
  };

  private pencereyiKapat(): void {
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
    const hedef = simdiki(this.state.gecmis);
    const bekleyen: KuyrukSatiri = { id: "hazirlik", ad: kaynaklar.length === 1 ? kaynaklar[0].split(/[\\/]/).pop() || "dosya" : kaynaklar.length + " öğe", tur: "ekle", yuzde: 0 };
    this.setState((s) => ({ queue: s.queue.filter((x) => x.yuzde < 100).concat([bekleyen]), ekleniyor: true, iptalEdiliyor: false, copte: false }));
    const t: EklemeSonucu = { eklenen: [], atlanan: [], hatali: [] };
    const kat = (r: EklemeSonucu) => { t.eklenen.push(...r.eklenen); t.hatali.push(...r.hatali); t.iptal = t.iptal || r.iptal; };
    try {
      const r = await api.ekle(hedef, kaynaklar, "atla");
      kat(r);
      t.atlanan = r.atlanan;
      if (r.atlanan.length && !r.iptal) {
        await this.yenile();
        this.eklemeSurer = false; // soru beklerken otomatik kilit sayacı işlesin
        this.setState((s) => ({ ekleniyor: false, queue: s.queue.filter((x) => x.id !== "hazirlik").map((x) => (x.tur === "ekle" ? { ...x, yuzde: 100 } : x)) }));
        const secim = await this.cakismaSor(r.atlanan);
        this.eklemeSurer = true;
        if (secim !== "atla" && this.uygulamada()) this.setState({ ekleniyor: true });
        if (secim !== "atla" && this.uygulamada()) {
          t.atlanan = [];
          for (const g of cakisanKaynaklar(hedef, kaynaklar, r.atlanan)) {
            if (t.iptal) break;
            const r2 = await api.ekle(g.hedef, g.kaynaklar, secim);
            kat(r2);
            t.atlanan.push(...r2.atlanan);
          }
        }
      }
      this.setState((s) => ({ queue: s.queue.filter((x) => x.id !== "hazirlik").map((x) => (x.tur === "ekle" && !t.iptal ? { ...x, yuzde: 100 } : x)).filter((x) => x.tur !== "ekle" || x.yuzde >= 100) }));
      if (this.uygulamada()) this.say(eklemeIletisi(t));
    } catch (e) {
      this.setState((s) => ({ queue: s.queue.filter((x) => x.tur !== "ekle" || (x.id !== "hazirlik" && x.yuzde >= 100)) }));
      if (this.uygulamada()) this.say("Ekleme durdu: " + hataYap(e).mesaj);
    } finally {
      this.eklemeSurer = false;
      this.setState({ ekleniyor: false, iptalEdiliyor: false });
      await this.yenile();
      this.kuyruguTemizle();
    }
  }

  private cakismaBekleyen: ((c: Cakisma) => void) | null = null;

  private cakismaSor(adlar: string[]): Promise<Cakisma> {
    return new Promise((bitti) => {
      this.cakismaBekleyen = (c) => { this.cakismaBekleyen = null; this.setState({ cakisma: null }); bitti(c); };
      this.setState({ cakisma: { adlar, bitti: this.cakismaBekleyen } });
    });
  }

  private kuyruguTemizle(): void {
    clearTimeout(this.qt);
    this.qt = window.setTimeout(() => this.setState((s) => ({ queue: s.queue.filter((x) => x.yuzde < 100) })), 4000);
  }

  private ilerleme(p: Ilerleme): void {
    if (!this.uygulamada()) return;
    const yuzde = p.toplam ? Math.min(99, Math.round((p.yapilan * 100) / p.toplam)) : 0;
    const satir: KuyrukSatiri = { id: p.dosya, ad: p.dosya.slice(p.dosya.lastIndexOf("/") + 1), tur: "ekle", yuzde };
    this.setState((s) => {
      const q = s.queue.filter((x) => x.id !== "hazirlik").map((x) => (x.tur === "ekle" && x.yuzde < 100 && x.id !== p.dosya ? { ...x, yuzde: 100 } : x));
      const i = q.findIndex((x) => x.id === p.dosya);
      if (i >= 0) q[i] = satir; else q.push(satir);
      return { queue: q.slice(-40) };
    });
  }

  private surukle(p: { type: string; paths?: string[] }): void {
    if (!this.uygulamada() || pencereAcik()) { if (this.state.drag) this.setState({ drag: false }); return; }
    if (p.type === "enter" || p.type === "over") { if (!this.state.drag) this.setState({ drag: true, copte: false }); return; }
    if (p.type === "leave") { this.setState({ drag: false }); return; }
    if (p.type === "drop") {
      this.setState({ drag: false });
      const yollar = p.paths ?? [];
      if (!yollar.length) return;
      if (this.state.scr !== "dosya") this.setState({ scr: "dosya", q: "" });
      void this.ekle(yollar);
    }
  }

  private async aktarmaKlasoruSec(): Promise<string | null> {
    const d = await acPenceresi({ directory: true, multiple: false, title: "Dışa aktarma klasörü", defaultPath: this.state.exportDir || undefined }).catch(() => null);
    if (typeof d !== "string") return null;
    this.setState({ exportDir: d });
    return d;
  }

  private async disaAktar(yollar: string[]): Promise<void> {
    const hedef = this.state.exportDir || (await this.aktarmaKlasoruSec());
    if (!hedef || !yollar.length) return;
    const sira: KuyrukSatiri[] = yollar.map((y) => ({ id: "aktar:" + y, ad: y.slice(y.lastIndexOf("/") + 1), tur: "aktar", yuzde: 50 }));
    clearTimeout(this.qt);
    this.setState((s) => ({ queue: s.queue.filter((x) => x.yuzde < 100).concat(sira) }));
    try {
      const cikan = await api.disaAktar(yollar, hedef);
      this.setState((s) => ({ queue: s.queue.map((x) => (x.tur === "aktar" ? { ...x, yuzde: 100 } : x)) }));
      this.say(cikan.length + " dosya şifresiz kopya olarak dışa aktarıldı: " + hedef);
    } catch (e) {
      this.setState((s) => ({ queue: s.queue.filter((x) => x.tur !== "aktar" || x.yuzde >= 100) }));
      this.say("Dışa aktarma durdu: " + hataYap(e).mesaj);
    } finally {
      await this.yenile();
      this.kuyruguTemizle();
    }
  }

  /** Pencere işlemi: hata olursa pencerede gösterir, başarılıysa kapatır. Sonuç ne olursa olsun kasayı yeniden okur. */
  private async islem(f: () => Promise<unknown>, basari: string, ek: Partial<S> = {}): Promise<boolean> {
    if (this.state.mesgul) return false;
    this.setState({ mesgul: true, dlgErr: "" });
    try {
      await f();
      this.setState({ ...(ek as S), dlg: null, dlgErr: "" });
      if (basari) this.say(basari);
      return true;
    } catch (e) {
      const h = hataYap(e);
      this.setState({ dlgErr: h.kod === "yanlis_sifre" ? "Şifre yanlış." : h.mesaj });
      return false;
    } finally {
      await this.yenile();
      this.setState({ mesgul: false });
    }
  }

  // ── bakım ve güvenlik ──────────────────────────────────────────────────

  private async tara(mode: "hizli" | "tam"): Promise<void> {
    if (this.state.scan) return;
    const toplam = this.state.dizin.dosyalar.length;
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
    const c = this.state.cakisma;
    return <><Gorunum v={this.gorunum()} />{c && <CakismaPenceresi adlar={c.adlar} bitti={c.bitti} />}<div id="yazdir" aria-hidden="true" /></>;
  }

  private dosyaEkrani() {
    const st = this.state;
    return (
      <DosyaEkrani
        dizin={st.dizin} klasor={simdiki(st.gecmis)} geriVar={geriVar(st.gecmis)} ileriVar={ileriVar(st.gecmis)} arama={st.q} copte={st.copte} cop={st.cop}
        bilgi={st.bilgi} tercihler={st.tercihler} yarim={(st.ozet?.sahipsiz ?? 0) + (st.ozet?.bozuk.length ?? 0)} gorunus={st.gorunus} disaridan={st.drag}
        kuyruk={st.queue} ekleniyor={st.ekleniyor} iptalEdiliyor={st.iptalEdiliyor} aktarmaKlasoru={st.exportDir} eylem={this.dosyaEylemleri}
      />
    );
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
    const { dosyalar: filesAll, klasorler: dirsAll, cinsler } = st.dizin;
    const totalBytes = st.dizin.toplam("/").boyut;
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

    // genel bakış
    const kindDef = [["belge", "Belgeler", "#1D5BD8"], ["resim", "Resimler", "#4F86EE"], ["video", "Video ve ses", "#7FA8F5"], ["diger", "Arşiv ve diğer", "#B8CFF8"]];
    const cinsToplami = (k: string) => (k === "video" ? ["video", "ses"] : k === "diger" ? ["arsiv", "diger"] : [k])
      .reduce((a, c) => ({ boyut: a.boyut + (cinsler.get(c)?.boyut ?? 0), dosya: a.dosya + (cinsler.get(c)?.dosya ?? 0) }), { boyut: 0, dosya: 0 });
    const kinds = kindDef.map((k, i) => {
      const { boyut: b, dosya: adet } = cinsToplami(k[0]);
      return { l: k[1], col: k[2], n: adet + " dosya", s: boyut(b), p: totalBytes ? Math.round((b * 100) / totalBytes) + "%" : "0%", w: totalBytes ? pct(b / totalBytes) : "0%", dl: i * 120 + "ms" };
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
        hasBadge: !!badge, badge, bBg: on ? "#1749B0" : bBg, bC: on ? "#fff" : bC, go: () => self.setState({ scr: n[0] as Ekran, dlg: null }),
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
      tg(true, "Kalıcı silmeden önce sor", "Delete çöp kutusuna atar; kalıcı silme her zaman sorulur", herZaman("Bu ayar her zaman açıktır, çünkü kalıcı silinen dosya geri gelmez."), true),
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
    const s1sc = puan(st.guc2, st.s1);
    const dlgW = st.dlg === "recYeni" ? "560px" : "470px";
    const yeniKurtarmaHazir = st.newKeyGroups.length > 0;
    const hedefSeviye = tahmin(st.seviyeHedef);

    const pencere = getCurrentWindow();

    return {
      ic: IC, winRef: undefined, winClick: undefined,
      winDrag: (e: MouseEvent) => {
        if (e.button !== 0 || (e.target as HTMLElement).closest("button")) return;
        if (e.detail === 2) return;
        void pencere.startDragging().catch(() => undefined);
      },
      winMin: () => void pencere.minimize().catch(() => undefined),
      winMax: (e?: MouseEvent) => { if (e && (e.target as HTMLElement).closest?.("button") && e.type === "dblclick") return; void pencere.toggleMaximize().catch(() => undefined); },
      // Kilitleme arka uçta (CloseRequested): süren iş iptal edilir, kapanış beklemeye takılmaz.
      winClose: () => { if (self.uygulamada()) self.ekraniBosalt("yukleniyor"); void pencere.close().catch(() => undefined); },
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
      pageTitle: pt[0], pageSub: scr === "dosya" ? (st.copte ? "Çöp kutusu" : konumMetni(simdiki(st.gecmis))) + " · " + filesAll.length + " şifreli dosya" : pt[1],
      q: st.q, onQ: (e: any) => { const v: string = e.target.value; if (v) self.setState({ q: v, scr: "dosya", copte: false }); else self.setState({ q: v }); },
      addFiles: () => { if (self.state.scr !== "dosya") self.setState({ scr: "dosya" }); void self.dosyaSecVeEkle(false); },
      isGenel: scr === "genel", isDosya: scr === "dosya", isEtkinlik: scr === "etkinlik", isGuvenlik: scr === "guvenlik", isBakim: scr === "bakim", isAyar: scr === "ayar",
      gaugeOff: String(339.3 * (1 - okCount / checks.length)), okCount: String(okCount),
      gaugeNote: okCount === checks.length ? "Her şey yolunda. Önerilen tüm ayarlar açık." : checks.length - okCount + " öneri var. Aşağıdaki listeden tek tıkla düzeltebilirsin.",
      tiles, kinds, checks, recentLog, kdfMem, kdfTur: String(bilgi?.kdf_tur ?? 3),
      kdfTime: (tahmin(seviye) ? kisaSure(tahmin(seviye)!.saniye) : "ölçülüyor") + " (bu bilgisayarda)",
      kasaKonum: kasaKonum || "—", kasaKimlik: bilgi?.kimlik || "—",
      dosyaEkrani: scr === "dosya" ? this.dosyaEkrani() : null,
      vList: () => self.dosyaEylemleri.gorunusSec({ izgara: false }), vGrid: () => self.dosyaEylemleri.gorunusSec({ izgara: true }),
      vListS: st.gorunus.izgara ? "false" : "true", vGridS: st.gorunus.izgara ? "true" : "false",
      vListBg: st.gorunus.izgara ? "#fff" : "#1D5BD8", vListC: st.gorunus.izgara ? "#26364D" : "#fff", vGridBg: st.gorunus.izgara ? "#1D5BD8" : "#fff", vGridC: st.gorunus.izgara ? "#fff" : "#26364D",
      partial: partialN > 0, noPartial: partialN === 0,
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
      pickExport: () => void self.aktarmaKlasoruSec(),
      hasDlg: !!st.dlg && app, dlgW, closeDlg: () => self.pencereyiKapat(),
      hasDlgErr: !!st.dlgErr, dlgErr: st.dlgErr,
      dSifre: st.dlg === "sifre", dRekey: st.dlg === "rekey", dRecYeni: st.dlg === "recYeni", dRecKaldir: st.dlg === "recKaldir", dSeviye: st.dlg === "seviye",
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
      hasToast: !!st.bildirim, toast: st.bildirim?.ileti ?? "", hasToastAct: !!st.bildirim?.eylem, toastActL: st.bildirim?.eylem?.etiket ?? "",
      toastAct: () => { const e = st.bildirim?.eylem; self.setState({ bildirim: null }); e?.yap(); },
    };
  }
}

function eklemeIletisi(r: EklemeSonucu): string {
  const p: string[] = [];
  if (r.iptal) p.push("Ekleme iptal edildi.");
  if (r.eklenen.length) p.push(r.eklenen.length + " dosya şifrelendi ve kasaya eklendi.");
  if (r.atlanan.length) p.push(r.atlanan.length + " dosya kasada zaten vardı, atlandı.");
  if (r.hatali.length) p.push(r.hatali.length + " dosya eklenemedi: " + r.hatali[0][1]);
  return p.join(" ") || "Eklenecek dosya bulunamadı.";
}

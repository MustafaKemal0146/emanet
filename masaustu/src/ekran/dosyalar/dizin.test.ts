import { describe, expect, it } from "vitest";
import type { Oge } from "../../api";
import { gorunenAd, KasaDizini, kirintilar, konumMetni, siralamaSec, type Siralama } from "./dizin";

const k = (yol: string): Oge => ({ yol, ad: yol.slice(yol.lastIndexOf("/") + 1), klasor: true, boyut: 0, degistirilme: 0 });
const d = (yol: string, boyut = 1, degistirilme = 1): Oge => ({ yol, ad: yol.slice(yol.lastIndexOf("/") + 1), klasor: false, boyut, degistirilme });
const AD: Siralama = { alan: "ad", azalan: false };

const dizin = new KasaDizini([
  k("/b"), k("/a"), k("/a/ic"), k("/a b"),
  d("/Resim 10.jpg", 5, 3), d("/Resim 2.JPG", 9, 1), d("/a/x.mp4", 100), d("/a/ic/y.mp3", 20), d("/çizim.pdf", 7, 2), d("/z.zip", 1, 9),
]);
const adlar = (l: { ad: string }[]) => l.map((x) => x.ad);

describe("kasa dizini", () => {
  it("klasör toplamları bütün altları kapsar", () => {
    expect(dizin.toplam("/a")).toEqual({ boyut: 120, dosya: 2 });
    expect(dizin.toplam("/b")).toEqual({ boyut: 0, dosya: 0 });
    expect(dizin.toplam("/").dosya).toBe(6);
    expect(dizin.adet("/a")).toBe(2);
  });
  it("ağaçta alt klasör üstünün hemen ardından gelir", () => {
    expect(dizin.agac.map((x) => x.yol + ":" + x.derinlik)).toEqual(["/:0", "/a:1", "/a/ic:2", "/a b:1", "/b:1"]);
  });
  it("doğal ve Türkçe sıra, klasörler önce, yön yalnız kendi grubunda", () => {
    expect(adlar(dizin.listele("/", "", "hepsi", AD))).toEqual(["a", "a b", "b", "çizim.pdf", "Resim 2.JPG", "Resim 10.jpg", "z.zip"]);
    expect(adlar(dizin.listele("/", "", "hepsi", { alan: "ad", azalan: true }))).toEqual(["b", "a b", "a", "z.zip", "Resim 10.jpg", "Resim 2.JPG", "çizim.pdf"]);
    expect(adlar(dizin.listele("/", "", "hepsi", { alan: "tarih", azalan: true })).slice(3)).toEqual(["z.zip", "Resim 10.jpg", "çizim.pdf", "Resim 2.JPG"]);
    expect(adlar(dizin.listele("/", "", "hepsi", { alan: "boyut", azalan: true })).slice(0, 4)).toEqual(["a", "a b", "b", "Resim 2.JPG"]);
  });
  it("arama bütün kasada, süzgeç yalnız dosyalarda", () => {
    expect(adlar(dizin.listele("/b", "Y", "hepsi", AD))).toEqual(["y.mp3"]);
    expect(adlar(dizin.listele("/a", "", "medya", AD))).toEqual(["x.mp4"]);
    expect(adlar(dizin.listele("/", "", "diger", AD))).toEqual(["z.zip"]);
  });
  it("silinen klasörden en yakın üste döner", () => {
    expect(dizin.enYakin("/a/ic/yok/daha")).toBe("/a/ic");
    expect(dizin.enYakin("/yok")).toBe("/");
    expect(dizin.enYakin("/z.zip")).toBe("/");
  });
  it("seçim toplamı", () => {
    expect(dizin.secimToplami([dizin.bul("/a")!, dizin.bul("/z.zip")!])).toEqual({ boyut: 121, dosya: 3 });
  });
  it("sıralama seçimi ve görünen ad", () => {
    expect(siralamaSec(AD, "ad")).toEqual({ alan: "ad", azalan: true });
    expect(siralamaSec(AD, "boyut")).toEqual({ alan: "boyut", azalan: true });
    expect(gorunenAd(dizin.bul("/z.zip")!, false)).toBe("z");
    expect(gorunenAd(dizin.bul("/a b")!, false)).toBe("a b");
    expect(konumMetni("/a/ic")).toBe("Kasa / a / ic");
    expect(kirintilar("/a/ic").map((x) => x.yol)).toEqual(["/", "/a", "/a/ic"]);
  });
  it("20 bin öğe takılmadan dizinlenir", () => {
    const cok: Oge[] = [];
    for (let i = 0; i < 200; i++) { cok.push(k("/k" + i)); for (let j = 0; j < 100; j++) cok.push(d(`/k${i}/d${j}.txt`)); }
    const t = performance.now();
    const b = new KasaDizini(cok);
    b.listele("/", "d", "hepsi", AD);
    expect(b.toplam("/").dosya).toBe(20000);
    expect(performance.now() - t).toBeLessThan(3000);
  });
});

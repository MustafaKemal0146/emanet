import { describe, expect, it } from "vitest";
import { cakisanKaynaklar, coptekiKimlikler, enUsttekiler, kismiIleti, tasinacaklar } from "./islemler";

describe("toplu işlemler", () => {
  it("klasör kendi içine ya da altına taşınamaz", () => {
    expect(tasinacaklar(["/a"], "/a")).toEqual([]);
    expect(tasinacaklar(["/x.txt", "/a"], "/a/b")).toEqual([]);
    expect(tasinacaklar(["/a"], "/ab")).toEqual(["/a"]);
    expect(tasinacaklar(["/x.txt", "/b/y.txt"], "/b")).toEqual(["/x.txt"]);
    expect(tasinacaklar(["/x.txt"], "/")).toEqual([]);
  });
  it("içindekiler klasörle birlikte seçildiyse yalnız klasör işlenir", () => {
    expect(enUsttekiler(["/a", "/a/b/c.txt", "/ab.txt"])).toEqual(["/a", "/ab.txt"]);
  });
  it("kısmi sonuç iki tarafı da söyler", () => {
    expect(kismiIleti({ tamam: ["/a"], hatali: [] }, "taşındı", "taşınamadı")).toBe("1 öğe taşındı.");
    expect(kismiIleti({ tamam: ["/a"], hatali: [["/k/b.txt", "zaten var"], ["/c", "x"]] }, "taşındı", "taşınamadı"))
      .toBe("1 öğe taşındı. 2 öğe taşınamadı: b.txt (zaten var) ve 1 öğe daha");
    expect(kismiIleti({ tamam: [], hatali: [] }, "a", "b")).toBe("Değişiklik yapılmadı.");
  });
  it("çakışanlar kaynak dosyalarına eşlenir", () => {
    expect(cakisanKaynaklar("/", ["/home/u/rapor.pdf", "/home/u/foto"], ["/rapor.pdf", "/foto/2026/a.jpg", "/foto/2026/b.jpg"])).toEqual([
      { hedef: "/", kaynaklar: ["/home/u/rapor.pdf"] },
      { hedef: "/foto/2026", kaynaklar: ["/home/u/foto/2026/a.jpg", "/home/u/foto/2026/b.jpg"] },
    ]);
    expect(cakisanKaynaklar("/k", ["C:\\B\\foto\\"], ["/k/foto/a.jpg"])).toEqual([{ hedef: "/k/foto", kaynaklar: ["C:\\B\\foto\\a.jpg"] }]);
  });
  it("aynı adlı iki kaynaktan atlanan sonraki olandır", () => {
    expect(cakisanKaynaklar("/", ["/1/a.txt", "/2/a.txt"], ["/a.txt"])).toEqual([{ hedef: "/", kaynaklar: ["/2/a.txt"] }]);
    expect(cakisanKaynaklar("/", ["/1/a.txt", "/2/a.txt"], ["/a.txt", "/a.txt"])[0].kaynaklar).toEqual(["/1/a.txt", "/2/a.txt"]);
  });
  it("geri alma aynı yolun en son silinenini bulur", () => {
    const c = (id: string, eski_yol: string, silinme: number) => ({ id, eski_yol, silinme, ad: "", klasor: false, boyut: 0 });
    expect(coptekiKimlikler([c("1", "/a", 10), c("2", "/a", 20), c("3", "/b", 5)], ["/a", "/yok"])).toEqual(["2"]);
  });
});

import { describe, expect, it } from "vitest";
import { gecmisiOnar, gelinenKlasor, geri, git, ILK_GECMIS, ileri, ileriVar, kisayol, simdiki, type Tus } from "./gezinme";

describe("geçmiş", () => {
  it("geri, ileri ve dallanma", () => {
    let g = git(git(ILK_GECMIS, "/a"), "/a/b");
    g = geri(g);
    expect(simdiki(g)).toBe("/a");
    expect(simdiki(ileri(g))).toBe("/a/b");
    g = git(g, "/c");
    expect(ileriVar(g)).toBe(false);
    expect(g.liste).toEqual(["/", "/a", "/c"]);
    expect(git(g, "/c")).toBe(g);
    expect(simdiki(geri(geri(geri(g))))).toBe("/");
  });
  it("silinen klasörler geçmişten düşer", () => {
    const g = git(git(git(ILK_GECMIS, "/a"), "/a/b"), "/c");
    const o = gecmisiOnar(g, (y) => (y === "/a/b" ? "/a" : y));
    expect(o).toEqual({ liste: ["/", "/a", "/c"], konum: 2 });
    expect(gecmisiOnar(g, (y) => y)).toBe(g);
    expect(simdiki(gecmisiOnar(g, () => "/"))).toBe("/");
  });
  it("üst klasöre çıkınca gelinen klasör seçilir", () => {
    expect(gelinenKlasor("/a/b/c", "/a")).toBe("/a/b");
    expect(gelinenKlasor("/a/b", "/")).toBe("/a");
    expect(gelinenKlasor("/ab", "/a")).toBeNull();
    expect(gelinenKlasor("/a", "/a")).toBeNull();
  });
});

describe("kısayollar", () => {
  const t = (key: string, o: Partial<Tus> = {}): Tus => ({ key, ctrlKey: false, shiftKey: false, altKey: false, metaKey: false, ...o });
  const L = { yaziyor: false, pencere: false, listede: true };
  it("temel eşlemeler", () => {
    expect(kisayol(t("Enter"), L)).toEqual({ tur: "ac" });
    expect(kisayol(t("F2"), L)).toEqual({ tur: "adlandir" });
    expect(kisayol(t("Delete"), L)).toEqual({ tur: "cop" });
    expect(kisayol(t("Delete", { shiftKey: true }), L)).toEqual({ tur: "kaliciSil" });
    expect(kisayol(t("A", { ctrlKey: true }), L)).toEqual({ tur: "hepsi" });
    expect(kisayol(t("Backspace"), L)).toEqual({ tur: "ust" });
    expect(kisayol(t("ArrowUp", { altKey: true }), L)).toEqual({ tur: "ust" });
    expect(kisayol(t("ArrowLeft", { altKey: true }), L)).toEqual({ tur: "geri" });
    expect(kisayol(t("ArrowRight", { altKey: true }), L)).toEqual({ tur: "ileri" });
    expect(kisayol(t("Escape"), L)).toEqual({ tur: "temizle" });
    expect(kisayol(t("ArrowDown", { shiftKey: true }), L)).toEqual({ tur: "ok", tus: "ArrowDown", shift: true, ctrl: false });
    expect(kisayol(t("k"), L)).toBeNull();
  });
  it("metin kutusunda ve pencere açıkken çalışmaz", () => {
    for (const k of ["Enter", "Delete", "Backspace", "ArrowDown", "Escape", "F2"]) {
      expect(kisayol(t(k), { ...L, yaziyor: true })).toBeNull();
      expect(kisayol(t(k), { ...L, pencere: true })).toBeNull();
    }
  });
  it("odak bir düğmedeyken Enter, boşluk ve oklar düğmenindir", () => {
    const d = { ...L, listede: false };
    expect(kisayol(t("Enter"), d)).toBeNull();
    expect(kisayol(t(" "), d)).toBeNull();
    expect(kisayol(t("ArrowDown"), d)).toBeNull();
    expect(kisayol(t("Delete"), d)).toEqual({ tur: "cop" });
  });
});

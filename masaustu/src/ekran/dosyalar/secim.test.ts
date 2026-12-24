import { describe, expect, it } from "vitest";
import { aralik, BOS_SECIM, degistir, dikdortgen, hepsi, okla, tekSec, temizle, uzlastir } from "./secim";

const S = ["a", "b", "c", "d", "e"];
const l = (s: { secili: ReadonlySet<string> }) => [...s.secili].sort().join("");

describe("seçim", () => {
  it("Ctrl+tık ekler ve çıkarır", () => {
    const s = degistir(tekSec("a"), "c");
    expect(l(s)).toBe("ac");
    expect(l(degistir(s, "a"))).toBe("c");
  });
  it("Shift+tık çapadan aralık seçer; çapa sabit kalır", () => {
    let s = aralik(tekSec("b"), S, "d");
    expect(l(s)).toBe("bcd");
    s = aralik(s, S, "a");
    expect(l(s)).toBe("ab");
    expect(s.capa).toBe("b");
  });
  it("Ctrl+Shift eski seçimi korur; çapa yoksa hedef seçilir", () => {
    expect(l(aralik(degistir(tekSec("a"), "c"), S, "d", true))).toBe("acd");
    expect(l(aralik(BOS_SECIM, S, "c"))).toBe("c");
    expect(aralik(BOS_SECIM, S, "yok")).toBe(BOS_SECIM);
  });
  it("oklar", () => {
    let s = okla(tekSec("b"), S, 2, false, false);
    expect(l(s)).toBe("c");
    s = okla(okla(s, S, 3, true, false), S, 4, true, false);
    expect(l(s)).toBe("cde");
    expect(l(okla(s, S, 3, true, false))).toBe("cd");
    const c = okla(s, S, 0, false, true);
    expect(l(c)).toBe("cde");
    expect(c.imlec).toBe("a");
    expect(okla(s, S, -1, false, false)).toBe(s);
  });
  it("hepsi ve temizle", () => {
    expect(l(hepsi(BOS_SECIM, S))).toBe("abcde");
    const t = temizle(tekSec("c"));
    expect(l(t)).toBe("");
    expect(t.imlec).toBe("c");
  });
  it("dikdörtgen; Ctrl ile var olan seçim ters döner", () => {
    expect(l(dikdortgen(new Set(), S, [1, 2]))).toBe("bc");
    expect(l(dikdortgen(new Set(["b", "e"]), S, [1, 2]))).toBe("ce");
  });
  it("uzlaştırma yalnız gerekince yeni nesne üretir", () => {
    const s = aralik(tekSec("a"), S, "c");
    expect(uzlastir(s, S)).toBe(s);
    expect(uzlastir(BOS_SECIM, [])).toBe(BOS_SECIM);
    const y = uzlastir(s, ["b", "e"]);
    expect(l(y)).toBe("b");
    expect(y.capa).toBeNull();
  });
});

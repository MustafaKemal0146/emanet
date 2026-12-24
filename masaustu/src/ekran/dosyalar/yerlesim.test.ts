import { describe, expect, it } from "vitest";
import { dikdortgendekiler, gorunenAralik, gorunurKaydirma, icerikBoyu, izgaraYerlesimi, kutuYap, listeYerlesimi, ogeKutusu, okHedefi, SATIR_BOYU } from "./yerlesim";

// 4 sütun, 10 öğe: son satırda 2 öğe.
const I = izgaraYerlesimi(2 * 14 + 4 * 120 + 3 * 10, 10, 100);

describe("yerleşim", () => {
  it("sütun sayısı genişliğe ve küçük resim boyuna uyar", () => {
    expect(I.sutun).toBe(4);
    expect(izgaraYerlesimi(50, 3, 256).sutun).toBe(1);
    expect(ogeKutusu(I, 5)).toEqual({ x: 14 + 130, y: 14 + I.boy + 10, en: 120, boy: I.boy });
    expect(icerikBoyu(izgaraYerlesimi(500, 0, 100))).toBe(0);
  });
  it("ızgarada oklar iki boyutlu", () => {
    expect(okHedefi(I, 5, "ArrowRight", 2)).toBe(6);
    expect(okHedefi(I, 3, "ArrowRight", 2)).toBe(4);
    expect(okHedefi(I, 5, "ArrowUp", 2)).toBe(1);
    expect(okHedefi(I, 1, "ArrowUp", 2)).toBe(1);
    expect(okHedefi(I, 5, "ArrowDown", 2)).toBe(9);
    expect(okHedefi(I, 7, "ArrowDown", 2)).toBe(9); // altı boş: son öğe
    expect(okHedefi(I, 8, "ArrowDown", 2)).toBe(8);
    expect(okHedefi(I, 9, "ArrowRight", 2)).toBe(9);
    expect(okHedefi(I, 1, "PageDown", 2)).toBe(9);
    expect(okHedefi(I, 9, "PageUp", 5)).toBe(1);
    expect(okHedefi(I, 4, "Home", 2)).toBe(0);
    expect(okHedefi(I, 4, "End", 2)).toBe(9);
  });
  it("listede sağ ve sol ok yerinde kalır; imleç yoksa baştan başlar", () => {
    const L = listeYerlesimi(600, 5);
    expect(okHedefi(L, 2, "ArrowRight", 3)).toBe(2);
    expect(okHedefi(L, 2, "ArrowDown", 3)).toBe(3);
    expect(okHedefi(L, -1, "ArrowDown", 3)).toBe(0);
    expect(okHedefi(L, -1, "End", 3)).toBe(4);
    expect(okHedefi(listeYerlesimi(600, 0), -1, "ArrowDown", 3)).toBe(-1);
  });
  it("yalnız görünen satırlar çizilir", () => {
    const L = listeYerlesimi(600, 10000);
    expect(gorunenAralik(L, 0, 450, 5)).toEqual([0, 15]);
    expect(gorunenAralik(L, 1000 * SATIR_BOYU, 450, 5)).toEqual([995, 1015]);
    expect(gorunenAralik(L, 1e9, 450, 5)).toEqual([10000, 10000]);
    expect(gorunenAralik(I, 0, 1, 0)).toEqual([0, 0]);
    expect(gorunenAralik(I, 0, 100, 0)).toEqual([0, 4]);
  });
  it("dikdörtgen değdiği öğeleri bulur", () => {
    const a = ogeKutusu(I, 1), b = ogeKutusu(I, 6);
    expect(dikdortgendekiler(I, kutuYap(b.x + 5, b.y + 5, a.x + 5, a.y + 5))).toEqual([1, 2, 5, 6]);
    expect(dikdortgendekiler(I, kutuYap(0, 0, 10, 10))).toEqual([]);
    expect(dikdortgendekiler(I, kutuYap(0, 0, 1e5, 1e5))).toHaveLength(10);
  });
  it("öğeyi görünür yapan kaydırma en küçük olandır", () => {
    const L = listeYerlesimi(600, 100);
    expect(gorunurKaydirma(L, 3, 0, 450)).toBe(0);
    expect(gorunurKaydirma(L, 10, 0, 450)).toBe(45);
    expect(gorunurKaydirma(L, 2, 450, 450)).toBe(90);
    expect(gorunurKaydirma(L, -1, 77, 450)).toBe(77);
  });
});

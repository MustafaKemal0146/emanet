import { describe, expect, it } from "vitest";
import { IsKuyrugu, SinirliOnbellek } from "./onbellek";
import { hataSonrasi } from "./medya";
import { kenarSec } from "./resimYukleyici";

const bekle = () => new Promise((r) => setTimeout(r, 0));

describe("iş kuyruğu", () => {
  it("eşzamanlılığı sınırlar, iptal edileni başlatmaz, hatadan sonra sürer", async () => {
    const q = new IsKuyrugu(2);
    const bitir: (() => void)[] = [];
    const baslayan: number[] = [];
    const iptal = new AbortController();
    const is = (n: number) => () => new Promise<void>((r, h) => { baslayan.push(n); bitir[n] = n === 0 ? () => h(new Error("x")) : r; });
    const yasar = new AbortController().signal;
    q.ekle(is(0), yasar); q.ekle(is(1), yasar); q.ekle(is(2), iptal.signal); q.ekle(is(3), yasar);
    expect(baslayan).toEqual([0, 1]);
    iptal.abort();
    bitir[0]();
    await bekle();
    expect(baslayan).toEqual([0, 1, 3]);
  });
});

describe("sınırlı önbellek", () => {
  it("en eski kullanılanı bırakır", () => {
    const birakilan: string[] = [];
    const o = new SinirliOnbellek(2, 100, (a) => birakilan.push(a));
    o.koy("a", { adres: "A", bayt: 10 });
    o.koy("b", { adres: "B", bayt: 10 });
    o.al("a");
    o.koy("c", { adres: "C", bayt: 10 });
    expect(birakilan).toEqual(["B"]);
    o.koy("d", { adres: "D", bayt: 95 });
    expect(birakilan).toEqual(["B", "A", "C"]);
    o.koy("e", { adres: null, bayt: 0 });
    expect(o.al("e")).toEqual({ adres: null, bayt: 0 });
    o.bosalt();
    expect(birakilan).toEqual(["B", "A", "C", "D"]);
    expect(o.adet).toBe(0);
  });
  it("sınırdan büyük tek öğe tutulur, aynı anahtar eskisini bırakır", () => {
    const birakilan: string[] = [];
    const o = new SinirliOnbellek(2, 100, (a) => birakilan.push(a));
    o.koy("a", { adres: "A", bayt: 500 });
    expect(o.al("a")?.adres).toBe("A");
    o.koy("a", { adres: "A2", bayt: 5 });
    expect(birakilan).toEqual(["A"]);
  });
});

describe("medya kararları", () => {
  it("hata sonrası yol", () => {
    expect(hataSonrasi("protokol", "bilinmiyor", true, 10)).toBe("blob");
    expect(hataSonrasi("protokol", "calisiyor", true, 10)).toBe("codec");
    expect(hataSonrasi("protokol", "bilinmiyor", false, 10)).toBe("codec");
    expect(hataSonrasi("protokol", "bilinmiyor", true, 10, 5)).toBe("buyuk");
    expect(hataSonrasi("blob", "calismiyor", true, 10)).toBe("codec");
  });
  it("küçük resim kenarı basamaklı", () => {
    expect([kenarSec(96, 1), kenarSec(96, 2), kenarSec(200, 2), kenarSec(300, 3)]).toEqual([128, 256, 512, 512]);
  });
});

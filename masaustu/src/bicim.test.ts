import { describe, expect, it } from "vitest";
import { anahtarTemiz, boyut, gun, kisaSure, kucuk, oynatmaSuresi, sure, turu, ust, zaman } from "./bicim";

describe("biçimler", () => {
  it("boyut", () => {
    expect(boyut(0)).toBe("0 B");
    expect(boyut(1023)).toBe("1023 B");
    expect(boyut(3277)).toBe("3 KB");
    expect(boyut(1258291)).toBe("1,2 MB");
    expect(boyut(30709016576)).toBe("28,6 GB");
    expect(boyut(-5)).toBe("0 B");
    expect(boyut(NaN)).toBe("0 B");
  });
  it("gün ve zaman", () => {
    const simdi = new Date(2026, 11, 12, 10, 0);
    const sn = (d: Date) => Math.floor(d.getTime() / 1000);
    expect(gun(0, simdi)).toBe("");
    expect(gun(sn(new Date(2026, 11, 12, 1, 0)), simdi)).toBe("Bugün");
    expect(gun(sn(new Date(2026, 11, 11, 23, 59)), simdi)).toBe("Dün");
    expect(gun(sn(new Date(2026, 11, 9, 12, 0)), simdi)).toBe("9 Ara 2026");
    expect(zaman(sn(new Date(2026, 11, 12, 8, 5)), simdi)).toBe("Bugün 08:05");
    expect(zaman(sn(new Date(2026, 11, 10, 19, 30)), simdi)).toBe("10 Ara 19:30");
    expect(zaman(sn(new Date(2025, 0, 3, 9, 0)), simdi)).toBe("3 Oca 2025 09:00");
  });
  it("süre", () => {
    expect(sure(12)).toBe("12 sn");
    expect(sure(252)).toBe("4 dk 12 sn");
    expect(kisaSure(0.42)).toBe("~0,4 sn");
    expect(kisaSure(12.4)).toBe("~12 sn");
  });
  it("oynatma süresi", () => {
    expect(oynatmaSuresi(0)).toBe("0:00");
    expect(oynatmaSuresi(75.9)).toBe("1:15");
    expect(oynatmaSuresi(3661)).toBe("1:01:01");
    expect(oynatmaSuresi(Infinity)).toBe("–:––");
    expect(oynatmaSuresi(NaN)).toBe("–:––");
  });
  it("tür", () => {
    expect(turu("a.PDF")).toBe("pdf");
    expect(turu("foto.jpeg")).toBe("jpg");
    expect(turu("TATIL.GIF")).toBe("gif");
    expect(turu("ARSIV.ZIP")).toBe("zip");
    expect(turu("Film.AVI")).toBe("avi");
    expect(turu("README")).toBe("bin");
    expect(turu(".gizli")).toBe("bin");
    expect(turu("x.exe")).toBe("bin");
  });
  it("aramada I, ı, İ ve i birdir", () => {
    expect(kucuk("IMG_10")).toBe(kucuk("img_10"));
    expect(kucuk("İSTANBUL")).toBe("istanbul");
    expect(kucuk("Şırnak")).toBe(kucuk("ŞIRNAK"));
  });
  it("yol ve anahtar", () => {
    expect(ust("/a/b")).toBe("/a");
    expect(ust("/a")).toBe("/");
    expect(ust("/")).toBe("/");
    expect(anahtarTemiz("7H2K-Q9XM 4tvd")).toBe("7H2KQ9XM4tvd");
  });
});

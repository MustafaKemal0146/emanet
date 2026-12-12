// Kurulum sihirbazındaki Windows/Linux kartlarının, pakette olmayan sistemi gri ve seçilemez
// göstermesi (birleşik / yalnız Windows / yalnız Linux paketleri).
import { describe, expect, it } from "vitest";
import { renderToStaticMarkup } from "react-dom/server";
import { Gorunum } from "./Gorunum";

// Görünüm yalnız sistem kartlarının ekranını (kur2) çizsin; diğer alanlar boş dönsün.
function v(ek: Record<string, unknown>) {
  const temel: Record<string, unknown> = { isKur2: true, centerMode: true, isSetup: true, steps: [], drives: [] };
  return new Proxy({ ...temel, ...ek }, {
    get: (h, k: string) => (k in h ? h[k] : k.startsWith("is") || k.startsWith("no") || k.endsWith("Mode") ? false : ""),
  });
}

function kartlar(html: string) {
  const parca = html.split("<label").slice(1).map((x) => "<label" + x.split("</label>")[0]);
  const win = parca.find((x) => x.includes(">Windows<"))!;
  const lin = parca.find((x) => x.includes(">Linux<"))!;
  return { win, lin };
}

describe("kurulumda sistem seçimi", () => {
  it("birleşik pakette iki kart da seçilebilir", () => {
    const html = renderToStaticMarkup(<Gorunum v={v({ win: true, lin: true, winDis: false, linDis: false, sysIntro: "Aynı kasa ikisinde de açılır" })} />);
    const { win, lin } = kartlar(html);
    expect(win).not.toContain("disabled=\"\"");
    expect(lin).not.toContain("disabled=\"\"");
    expect(win).toContain('aria-disabled="false"');
    expect(html).toContain("Aynı kasa ikisinde de açılır");
  });

  it("yalnız Linux paketinde Windows kartı gri, seçilemez ve birleşik paketi önerir", () => {
    const not = "Bu pakette Windows programı yok. İkisini birden kurmak için birleşik paketi indir.";
    const html = renderToStaticMarkup(<Gorunum v={v({ win: false, lin: true, winDis: true, linDis: false, winNote: not, winBg: "#F3F5F8" })} />);
    const { win, lin } = kartlar(html);
    expect(win).toContain('disabled=""');
    expect(win).toContain('aria-disabled="true"');
    expect(win).toContain("dashed");
    expect(win).toContain("not-allowed");
    expect(win).toContain("opacity:0.62");
    expect(win).toContain("birleşik paketi indir");
    expect(lin).not.toContain("disabled=\"\"");
  });
});

#!/usr/bin/env python3
# Copyright © 2026 Mustafa Kemal Çıngıl
# SPDX-License-Identifier: AGPL-3.0-only
"""Onaylı maketin şablonunu (maket/sablon.html) React bileşenine çevirir.

Şablon sözdizimi: {{ yol }} yerleştirme, {{ yol ? 'a' : 'b' }} koşullu değer (dallar: tek
tırnaklı dize, sayı, yol ya da undefined), <sc-if value>, <sc-for list as> ve <sc-yuva ad>
bileşen yuvası. Yuvanın yerine görünüm modelindeki hazır React öğesi (v.<ad>) konur; böylece
elle yazılan bileşenler (ör. src/ekran/dosyalar) üretilen dosyaya dokunmadan yerleşir. Çıktı:
src/ekran/Gorunum.tsx (görünüm, `v` görünüm modelinden okur) ve src/ekran/maket.css
(helmet içindeki stil). Yazı tipleri yerel paketlerden gelir; Google Fonts bağlantısı atılır.

Kullanım: python3 arac/maket_donustur.py
"""
import html
import json
import re
import sys
from pathlib import Path

KOK = Path(__file__).resolve().parent.parent
GIRDI = KOK / "maket" / "sablon.html"
CIKTI = KOK / "src" / "ekran" / "Gorunum.tsx"
CSS = KOK / "src" / "ekran" / "maket.css"

VOID = {"input", "img", "br", "hr", "meta", "link", "source", "col", "wbr"}
BOSLUKSUZ = {"svg", "table", "thead", "tbody", "tr", "select", "colgroup", "ul", "ol", "dl"}
ADLAR = {
    "class": "className", "for": "htmlFor", "tabindex": "tabIndex", "maxlength": "maxLength",
    "autocomplete": "autoComplete", "readonly": "readOnly", "autofocus": "autoFocus",
    "spellcheck": "spellCheck", "stroke-width": "strokeWidth", "stroke-linecap": "strokeLinecap",
    "stroke-linejoin": "strokeLinejoin", "stroke-dasharray": "strokeDasharray",
    "stroke-dashoffset": "strokeDashoffset", "fill-rule": "fillRule", "clip-rule": "clipRule",
    "text-anchor": "textAnchor", "font-size": "fontSize", "font-weight": "fontWeight",
    "font-family": "fontFamily", "letter-spacing": "letterSpacing", "stop-color": "stopColor",
    "stop-opacity": "stopOpacity", "dominant-baseline": "dominantBaseline",
    "stroke-opacity": "strokeOpacity", "fill-opacity": "fillOpacity",
}
ATILAN = {"hint-placeholder-val", "hint-placeholder-count", "xmlns:xlink"}
YOL = r"[A-Za-z_$][\w$]*(?:\.[\w$]+)*"
DAL = rf"'[^']*'|-?\d+(?:\.\d+)?|{YOL}"
IFADE = re.compile(rf"\{{\{{\s*({YOL})(?:\s*\?\s*({DAL})\s*:\s*({DAL}))?\s*\}}\}}")
ETIKET = re.compile(r"<(/?)([a-zA-Z][\w-]*)((?:\s+[^\s=>/]+(?:\s*=\s*\"[^\"]*\")?)*)\s*(/?)>", re.S)
OZNITELIK = re.compile(r"([^\s=>/]+)(?:\s*=\s*\"([^\"]*)\")?", re.S)


class Dugum:
    def __init__(self, ad, oz=None):
        self.ad, self.oz, self.cocuk = ad, oz or [], []


def ayristir(metin):
    kok = Dugum("#kok")
    yigin = [kok]
    i = 0
    while True:
        m = ETIKET.search(metin, i)
        if m is None:
            break
        if m.start() > i:
            yigin[-1].cocuk.append(metin[i:m.start()])
        i = m.end()
        kapanis, ad, ozm, kendi = m.group(1), m.group(2), m.group(3), m.group(4)
        if kapanis:
            while yigin[-1].ad != ad:
                if len(yigin) == 1:
                    sys.exit(f"eşleşmeyen kapanış: </{ad}>")
                yigin.pop()
            yigin.pop()
            continue
        oz = [(a, d) for a, d in OZNITELIK.findall(ozm)] if ozm else []
        oz = [(a, d if f'{a}="' in ozm or d else None) for a, d in oz]
        d = Dugum(ad, oz)
        yigin[-1].cocuk.append(d)
        if not kendi and ad not in VOID:
            if ad in ("style", "script"):
                son = metin.index(f"</{ad}>", i)
                d.cocuk.append(metin[i:son])
                i = son + len(ad) + 3
                continue
            yigin.append(d)
    if i < len(metin):
        yigin[-1].cocuk.append(metin[i:])
    return kok


def yol_ifadesi(yol, dongu):
    kok = yol.split(".")[0]
    return yol if kok in dongu else f"v.{yol}"


def dal_ifadesi(dal, dongu):
    if dal.startswith("'"):
        return json.dumps(html.unescape(dal[1:-1]), ensure_ascii=False)
    if dal == "undefined" or re.fullmatch(r"-?\d+(\.\d+)?", dal):
        return dal
    return yol_ifadesi(dal, dongu)


def ifade(m, dongu):
    """IFADE eşleşmesi → JavaScript ifadesi."""
    kosul = yol_ifadesi(m.group(1), dongu)
    if m.group(2) is None:
        return kosul
    return f"{kosul} ? {dal_ifadesi(m.group(2), dongu)} : {dal_ifadesi(m.group(3), dongu)}"


def sablon_degeri(deger, dongu):
    """Öznitelik değeri: tamamen {{x}} ise ifade, karışıksa şablon dizesi."""
    tam = IFADE.fullmatch(deger.strip())
    if tam:
        return ifade(tam, dongu), True
    if not IFADE.search(deger):
        return json.dumps(html.unescape(deger), ensure_ascii=False), False
    parcalar = []
    son = 0
    for m in IFADE.finditer(deger):
        parcalar.append(html.unescape(deger[son:m.start()]).replace("\\", "\\\\").replace("`", "\\`").replace("${", "\\${"))
        parcalar.append("${" + ifade(m, dongu) + "}")
        son = m.end()
    parcalar.append(html.unescape(deger[son:]).replace("\\", "\\\\").replace("`", "\\`"))
    return "`" + "".join(parcalar) + "`", True


def deve(ad):
    if ad.startswith("--"):
        return json.dumps(ad)
    p = ad.split("-")
    if p[0] == "":  # -webkit-...
        p = p[1:]
        p[0] = p[0].capitalize() if p[0] != "ms" else "ms"
    s = p[0] + "".join(x.capitalize() for x in p[1:])
    return s


def stil(deger, dongu):
    # Değerin içindeki ';' yalnızca bildirim ayırıcıdır (şablonda url(...) yok).
    bildirimler = []
    for parca in re.split(r";(?![^(]*\))", html.unescape(deger)):
        if ":" not in parca:
            continue
        ad, d = parca.split(":", 1)
        ad, d = ad.strip(), " ".join(d.split())
        if not ad:
            continue
        ifd, _ = sablon_degeri(d, dongu)
        bildirimler.append(f"{deve(ad)}: {ifd}")
    return "{{" + ", ".join(bildirimler) + "}}"


def metin_parcalari(metin, dongu):
    cikti = []
    son = 0
    for m in IFADE.finditer(metin):
        if m.start() > son:
            cikti.append("{" + json.dumps(html.unescape(metin[son:m.start()]), ensure_ascii=False) + "}")
        cikti.append("{" + ifade(m, dongu) + "}")
        son = m.end()
    if son < len(metin):
        cikti.append("{" + json.dumps(html.unescape(metin[son:]), ensure_ascii=False) + "}")
    return "".join(cikti)


def cevir(d, dongu, ust_bosluksuz, girinti):
    g = "  " * girinti
    if isinstance(d, str):
        if not d.strip():
            return "" if ust_bosluksuz or not d else g + '{" "}\n'
        tek = re.sub(r"\s+", " ", d)
        return g + metin_parcalari(tek, dongu) + "\n"
    oz = dict(d.oz)
    if d.ad == "sc-if":
        deger, _ = sablon_degeri(oz["value"], dongu)
        ic = "".join(cevir(c, dongu, ust_bosluksuz, girinti + 1) for c in d.cocuk)
        return f"{g}{{{deger} ? (\n{g}  <>\n{ic}{g}  </>\n{g}) : null}}\n"
    if d.ad == "sc-for":
        liste, _ = sablon_degeri(oz["list"], dongu)
        degisken = oz["as"]
        sayac = "i" + str(len(dongu))
        ic = "".join(cevir(c, dongu | {degisken}, ust_bosluksuz, girinti + 2) for c in d.cocuk)
        return (f"{g}{{({liste} || []).map(({degisken}: any, {sayac}: number) => (\n"
                f"{g}  <Fragment key={{{sayac}}}>\n{ic}{g}  </Fragment>\n{g}))}}\n")
    if d.ad == "sc-yuva":
        ad = oz.get("ad") or ""
        if not re.fullmatch(YOL, ad):
            sys.exit(f"geçersiz yuva adı: {ad!r}")
        return f"{g}{{{yol_ifadesi(ad, dongu)}}}\n"
    parcalar = [d.ad]
    adlar = set(a for a, _ in d.oz)
    for a, deger in d.oz:
        if a in ATILAN:
            continue
        jsx = ADLAR.get(a, a)
        if deger is None:
            parcalar.append(jsx)
        elif a == "style":
            parcalar.append(f"style={stil(deger, dongu)}")
        elif jsx in ("maxLength", "tabIndex", "rows", "cols", "size") and deger.lstrip("-").isdigit():
            parcalar.append(f"{jsx}={{{deger}}}")
        else:
            ifd, dinamik = sablon_degeri(deger, dongu)
            parcalar.append(f"{jsx}={{{ifd}}}" if dinamik else f"{jsx}={ifd}")
    if d.ad in ("input", "select", "textarea") and ("value" in adlar or "checked" in adlar) and "onChange" not in adlar:
        parcalar.append("readOnly")
    acilis = "<" + " ".join(parcalar)
    if d.ad in VOID or not d.cocuk:
        return f"{g}{acilis} />\n"
    bosluksuz = ust_bosluksuz or d.ad in BOSLUKSUZ
    ic = "".join(cevir(c, dongu, bosluksuz, girinti + 1) for c in d.cocuk)
    return f"{g}{acilis}>\n{ic}{g}</{d.ad}>\n"


def bul(d, kosul):
    if isinstance(d, str):
        return None
    if kosul(d):
        return d
    for c in d.cocuk:
        r = bul(c, kosul)
        if r is not None:
            return r
    return None


def main():
    kok = ayristir(GIRDI.read_text(encoding="utf-8"))
    stil_d = bul(kok, lambda d: d.ad == "style")
    css = stil_d.cocuk[0] if stil_d else ""
    pencere = bul(kok, lambda d: dict(d.oz).get("ref") == "{{ winRef }}")
    if pencere is None:
        sys.exit("pencere kökü (ref=winRef) bulunamadı")
    # Maketteki çerçeve (gölge, kenarlık, sabit yükseklik) gerçek pencerede yok: tam ekran.
    oz = []
    for a, deger in pencere.oz:
        if a == "style":
            deger = re.sub(r"height: 820px", "height: 100vh", deger)
            deger = re.sub(r"\s*border(-radius)?: [^;]+;", "", deger)
            deger = re.sub(r";\s*box-shadow: .*$", "", deger)
        oz.append((a, deger))
    pencere.oz = oz
    govde = cevir(pencere, frozenset(), False, 2)
    CIKTI.parent.mkdir(parents=True, exist_ok=True)
    CIKTI.write_text(
        "// Copyright © 2026 Mustafa Kemal Çıngıl\n"
        "// SPDX-License-Identifier: AGPL-3.0-only\n"
        "// Bu dosya arac/maket_donustur.py ile maket/sablon.html'den üretilir; elle düzenleme.\n"
        "/* eslint-disable */\n"
        "import { Fragment } from 'react';\n\n"
        "export function Gorunum({ v }: { v: any }) {\n"
        "  return (\n" + govde + "  );\n}\n",
        encoding="utf-8",
    )
    CSS.write_text(
        "/* maket/sablon.html'den üretilir. */\n" + css.strip() + "\n", encoding="utf-8")
    print(f"{CIKTI.relative_to(KOK)}: {len(govde.splitlines())} satır; {CSS.relative_to(KOK)}")


if __name__ == "__main__":
    main()

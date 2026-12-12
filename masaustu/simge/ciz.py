"""Uygulama simgesini PIL ile çizer (emanet.svg ile aynı tasarım)."""
from PIL import Image, ImageDraw
S = 4
N = 1024 * S
def g(v): return int(v * S)
def degrade(w, h, c1, c2, capraz=True):
    im = Image.new("RGBA", (w, h))
    px = im.load()
    for y in range(h):
        for x in range(0, w):
            t = ((x + y) / (w + h)) if capraz else y / h
            px[x, y] = tuple(int(c1[i] + (c2[i] - c1[i]) * t) for i in range(3)) + (255,)
    return im
def hex2(h): return tuple(int(h[i:i+2], 16) for i in (1, 3, 5))
im = Image.new("RGBA", (N, N), (0, 0, 0, 0))
zemin = degrade(256, 256, hex2("#0E2A5C"), hex2("#071733")).resize((N, N), Image.BILINEAR)
maske = Image.new("L", (N, N), 0)
ImageDraw.Draw(maske).rounded_rectangle([g(40), g(40), g(984), g(984)], radius=g(210), fill=255)
im.paste(zemin, (0, 0), maske)
kat = Image.new("RGBA", (N, N), (0, 0, 0, 0))
d = ImageDraw.Draw(kat)
d.rounded_rectangle([g(40), g(40), g(984), g(984)], radius=g(210), outline=(255, 255, 255, 26), width=g(3))
for x, y in [(120,120),(210,120),(834,120),(120,834),(744,834),(834,834)]:
    d.rounded_rectangle([g(x), g(y), g(x+70), g(y+70)], radius=g(16), fill=(255,255,255,13))
for x, y in [(744,120),(210,834)]:
    d.rounded_rectangle([g(x), g(y), g(x+70), g(y+70)], radius=g(16), fill=(29,91,216,217))
d.rounded_rectangle([g(262), g(262), g(762), g(762)], radius=g(130), fill=(29,91,216,41))
im = Image.alpha_composite(im, kat)
# Degrade çerçeve
cerceve = degrade(64, 64, hex2("#4F86EE"), hex2("#1D5BD8"), capraz=False).resize((N, N), Image.BILINEAR)
cm = Image.new("L", (N, N), 0)
cd = ImageDraw.Draw(cm)
cd.rounded_rectangle([g(249), g(249), g(775), g(775)], radius=g(143), fill=255)
cd.rounded_rectangle([g(275), g(275), g(749), g(749)], radius=g(117), fill=0)
im.paste(cerceve, (0, 0), cm)
d = ImageDraw.Draw(im, "RGBA")
d.ellipse([g(446), g(394), g(578), g(526)], fill="white")
d.polygon([(g(482), g(488)), (g(542), g(488)), (g(566), g(640)), (g(458), g(640))], fill="white")
im.resize((1024, 1024), Image.LANCZOS).save("emanet-1024.png")

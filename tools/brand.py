"""Logo, banner ve simgeler: Blender ham çekimlerini (blender/brand.py) PS2 gibi
işler, erimiş altın başlığı ekler.

Çıktılar:
  brand/banner.png         1280×640, README ve GitHub sosyal önizleme
  brand/logo.png           şeffaf zeminli logo (simge + yazı)
  brand/icon-256.png       AppImage / masaüstü simgesi (+ icon-512.png)
  packaging/infernal-till.ico          Windows exe ve kurulum simgesi
  packaging/wizard.bmp, wizard-small.bmp  Inno Setup sihirbaz resimleri
"""

import os

from PIL import Image, ImageChops, ImageDraw, ImageFilter, ImageFont

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
TITLE = "/usr/share/fonts/noto/NotoSerifDisplay-Black.ttf"
SANS = "/usr/share/fonts/noto/NotoSans-Bold.ttf"
BAYER = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]]
EMBER = (255, 214, 120)  # başlığın üstü: akkor
LAVA = (214, 52, 10)  # başlığın altı: lav
BONE = (238, 214, 170)


def ps2(img, k):
    """1/k çözünürlüğe in, 5 bit renk + Bayer dither, sonra keskin büyüt."""
    w, h = img.size
    small = img.convert("RGB").resize((w // k, h // k), Image.BOX)
    px = small.load()
    for y in range(small.height):
        for x in range(small.width):
            b = BAYER[y % 4][x % 4] / 16 - 0.5
            px[x, y] = tuple(max(0, min(255, round((c / 255 * 31 + b)) * 255 // 31)) for c in px[x, y])
    return small.resize((w, h), Image.NEAREST)


def molten(size, top, bottom):
    """Dikey akkor → lav renk geçişi."""
    w, h = size
    grad = Image.new("RGBA", size)
    d = ImageDraw.Draw(grad)
    for y in range(h):
        t = y / max(1, h - 1)
        d.line([(0, y), (w, y)], fill=tuple(round(a + (b - a) * t) for a, b in zip(top, bottom)) + (255,))
    return grad


def title(size, k, text, px, cy, sub=None, sub_px=0, sub_y=0, cx=None):
    """Başlığı düşük çözünürlükte çizer: siyah kontur, lav parıltısı, akkor dolgu."""
    w, h = size[0] // k, size[1] // k
    layer = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    font = ImageFont.truetype(TITLE, px // k)
    mask = Image.new("L", (w, h), 0)
    md = ImageDraw.Draw(mask)
    box = md.textbbox((0, 0), text, font=font)
    tw, th = box[2] - box[0], box[3] - box[1]
    x = (cx // k if cx is not None else w // 2) - tw // 2 - box[0]
    y = cy // k - th // 2 - box[1]
    md.text((x, y), text, font=font, fill=255)
    # parıltı
    glow = Image.new("RGBA", (w, h), (255, 70, 0, 0))
    glow.putalpha(mask.filter(ImageFilter.GaussianBlur(max(2, px // k // 6))).point(lambda v: min(255, v * 2)))
    layer.alpha_composite(glow)
    # kontur
    outline = mask.filter(ImageFilter.MaxFilter(3 if px // k < 60 else 5))
    black = Image.new("RGBA", (w, h), (12, 2, 0, 255))
    black.putalpha(outline)
    layer.alpha_composite(black)
    # dolgu: harflerin boyunca akkor → lav
    top = y + box[1]
    fill = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    fill.paste(molten((w, th), EMBER, LAVA), (0, top))
    fill.putalpha(ImageChops.multiply(mask, fill.getchannel("A")))
    layer.alpha_composite(fill)
    if sub:
        sf = ImageFont.truetype(SANS, sub_px // k)
        d = ImageDraw.Draw(layer)
        sb = d.textbbox((0, 0), sub, font=sf)
        sx = (cx // k if cx is not None else w // 2) - (sb[2] - sb[0]) // 2 - sb[0]
        sy = sub_y // k - (sb[3] - sb[1]) // 2 - sb[1]
        d.text((sx + 1, sy + 1), sub, font=sf, fill=(0, 0, 0, 255))
        d.text((sx, sy), sub, font=sf, fill=BONE + (255,))
    return layer.resize(size, Image.NEAREST)


def fade(img, start, end=None, top=False):
    """Alt (ya da üst) kısmı karartır: yazı okunsun."""
    w, h = img.size
    end = end or h
    shade = Image.new("L", (w, h), 0)
    d = ImageDraw.Draw(shade)
    for y in range(h):
        t = (start - y) / start if top else (y - start) / max(1, end - start)
        d.line([(0, y), (w, y)], fill=int(230 * max(0.0, min(1.0, t * 1.5))))
    return Image.composite(Image.new("RGB", (w, h), (6, 1, 0)), img, shade)


def rounded(img, radius):
    mask = Image.new("L", img.size, 0)
    ImageDraw.Draw(mask).rounded_rectangle([0, 0, img.width - 1, img.height - 1], radius, fill=255)
    out = img.convert("RGBA")
    out.putalpha(mask)
    return out


def path(*p):
    return os.path.join(ROOT, *p)


def main():
    os.makedirs(path("brand"), exist_ok=True)

    # banner
    raw = Image.open(path("renders", "banner_raw.png")).convert("RGB")
    out = ps2(fade(raw, 400), 2).convert("RGBA")
    out.alpha_composite(title(out.size, 2, "INFERNAL TILL", 128, 522,
                              "CEHENNEMİN TEZGÂHINDA · PS2 DÜKKÂN OYUNU", 30, 604))
    out.convert("RGB").save(path("brand", "banner.png"))

    # simge: iblis yüzü, yuvarlatılmış kare
    raw = Image.open(path("renders", "icon_raw.png")).convert("RGB")
    icon = ps2(raw, 4)
    ring = ImageDraw.Draw(icon)
    ring.rectangle([0, 0, icon.width - 1, icon.height - 1], outline=(255, 120, 20), width=12)
    icon = rounded(icon, 80)
    icon.save(path("brand", "icon-512.png"))
    icon.resize((256, 256), Image.LANCZOS).save(path("brand", "icon-256.png"))
    icon.save(path("packaging", "infernal-till.ico"), sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)])

    # logo: şeffaf zemin, solda simge, sağda başlık
    logo = Image.new("RGBA", (1400, 400), (0, 0, 0, 0))
    logo.alpha_composite(icon.resize((320, 320), Image.LANCZOS), (40, 40))
    logo.alpha_composite(title((1000, 400), 2, "INFERNAL", 150, 140, cx=500), (390, 0))
    logo.alpha_composite(title((1000, 400), 2, "TILL", 150, 292, cx=500), (390, 0))
    logo.save(path("brand", "logo.png"))

    # Inno Setup sihirbazı: 164×314 dikey (ölçek 2x: 328×628), 55×55 küçük
    raw = Image.open(path("renders", "side_raw.png")).convert("RGB")
    side = ps2(fade(raw, 430), 2).convert("RGBA")
    side.alpha_composite(title(side.size, 2, "INFERNAL", 50, 524, cx=164))
    side.alpha_composite(title(side.size, 2, "TILL", 50, 578, cx=164))
    side.convert("RGB").resize((164, 314), Image.LANCZOS).save(path("packaging", "wizard.bmp"))
    side.convert("RGB").save(path("packaging", "wizard-2x.bmp"))
    small = Image.new("RGB", (55, 55), (255, 255, 255))
    small.paste(icon.resize((55, 55), Image.LANCZOS), (0, 0), icon.resize((55, 55), Image.LANCZOS))
    small.save(path("packaging", "wizard-small.bmp"))
    print("brand/ ve packaging/ hazır")


if __name__ == "__main__":
    main()

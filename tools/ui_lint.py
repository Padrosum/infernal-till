"""DESIGN.md teslim kapısının otomatik kısmı:
- oyuncunun gördüğü metinde (src/lang.rs, story.rs, menu.rs) uzun tire yok (anti-slop R-02),
- hud.rs renk sabitleri DESIGN.md paletinin dışına çıkmıyor (R-29),
- yazı/zemin çiftleri WCAG AA (4.5:1) üstünde (R-25).

    python3 tools/ui_lint.py
"""

import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

# yazı rengi, zemin (ortalama doku tonu), ad
PAIRS = [
    ((236, 220, 188), (40, 25, 18), "kemik / kömür levha"),
    ((244, 168, 58), (40, 25, 18), "akkor / kömür levha"),
    ((255, 90, 60), (40, 25, 18), "kan / kömür levha"),
    ((42, 23, 16), (200, 178, 137), "mürekkep / parşömen"),
    ((130, 22, 16), (200, 178, 137), "kan / parşömen"),
    ((42, 23, 16), (236, 220, 188), "mürekkep / tuş başlığı"),
]
PALETTE = {"BONE", "INK", "EMBER", "BLOOD", "BLOOD_INK", "SHADOW"}


def lum(c):
    def ch(v):
        v /= 255
        return v / 12.92 if v <= 0.03928 else ((v + 0.055) / 1.055) ** 2.4
    r, g, b = (ch(v) for v in c)
    return 0.2126 * r + 0.7152 * g + 0.0722 * b


def ratio(a, b):
    la, lb = sorted((lum(a), lum(b)), reverse=True)
    return (la + 0.05) / (lb + 0.05)


def main():
    fail = 0
    for name in ("lang.rs", "story.rs", "menu.rs"):
        text = open(os.path.join(ROOT, "src", name), encoding="utf-8").read()
        for i, line in enumerate(text.splitlines(), 1):
            # yorumlar ve testteki denetim satırı hariç
            if "—" in line and not line.strip().startswith("//") and "contains('—')" not in line:
                print(f"FAIL R-02 uzun tire: src/{name}:{i}")
                fail += 1
    hud = open(os.path.join(ROOT, "src", "hud.rs"), encoding="utf-8").read()
    for name in re.findall(r"^(?:pub\(crate\) )?const (\w+): Color", hud, re.M):
        if name not in PALETTE:
            print(f"FAIL R-29 palet dışı renk: {name}")
            fail += 1
    for fg, bg, name in PAIRS:
        r = ratio(fg, bg)
        ok = r >= 4.5
        print(f"{'PASS' if ok else 'FAIL'} R-25 {name}: {r:.1f}:1")
        fail += not ok
    print("sonuç:", "temiz" if not fail else f"{fail} hata")
    sys.exit(1 if fail else 0)


if __name__ == "__main__":
    main()

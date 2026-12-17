"""Dükkân ve mağara: kulübe, tezgâh, fiyat tabelası, yazar kasa, topuz,
lav nehri ve şelaleleri, sarkıtlar. Ayrıca eller ve üç ürün.

Eksen: Blender Z yukarı. Oyuncu Blender'da -Y tarafında, mağara +Y'ye
uzanır (glTF/Bevy'de -Z ileri). Oyun koordinatı (x, y, z) = Blender (x, -z... )
yerine kısaca: Blender (x, y, z) -> Bevy (x, z, -y).

Çıktılar: assets/models/{shop,cave,hands,soul_jar,lava_potion,cursed_skull}.glb

Adrian Padros, Ablası için canını bile verir.
"""

import math
import os
import random
import sys

import bpy
from mathutils import Vector

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import lib  # noqa: E402
import ps2  # noqa: E402

V = Vector
FONT = "/usr/share/fonts/noto/NotoSans-Bold.ttf"
COUNTER_Y = 0.72  # tezgâh ortası (Bevy z = -0.72)
COUNTER_Z = 1.02  # tezgâh üstü


# ---------------------------------------------------------------- dokular

def tex_planks(seed=21, tint=(0.62, 0.42, 0.24), size=64, boards=4):
    """Açık, sıcak tahta: tahta araları koyu, damar dalgalı, ara sıra budak."""
    def paint(u, v):
        b = math.floor(v * boards)
        bv = (v * boards) % 1.0
        shade = 0.8 + ps2._hash(b, 0, seed) * 0.35
        g = ps2.fbm(u * 0.3, v, seed + b, 4, 3)
        ring = 0.5 + 0.5 * math.sin((u * 24 + g * 9 + b * 3) * math.pi)
        k = (0.55 + ring * 0.22 + g * 0.3) * shade
        c = tuple(t * k for t in tint)
        if bv < 0.07 or bv > 0.95:
            c = tuple(t * 0.25 for t in tint)
        knot = ps2.fbm(u, v, seed + 40, 6, 2)
        if knot > 0.8:
            c = ps2.mix(c, (0.12, 0.06, 0.03), 0.6)
        return c
    return ps2.image(f"planks{seed}", size, paint)


def tex_rock(seed=31, size=64):
    """Kızıl kahve mağara kayası, çatlaklı."""
    def paint(u, v):
        n = ps2.fbm(u, v, seed, 4, 4)
        c = ps2.mix((0.22, 0.09, 0.05), (0.62, 0.32, 0.18), n)
        crack = abs(((ps2.fbm(u, v, seed + 3, 3, 3) * 6) % 1.0) - 0.5)
        if crack < 0.04:
            c = ps2.mix(c, (0.08, 0.03, 0.02), 0.8)
        if ps2.fbm(u, v, seed + 9, 8, 2) > 0.72:  # sıcak parıltı lekesi
            c = ps2.mix(c, (0.85, 0.35, 0.1), 0.35)
        return c
    return ps2.image(f"rock{seed}", size, paint)


def tex_lava(seed=41, size=64):
    def paint(u, v):
        n = ps2.fbm(u, v, seed, 4, 4)
        vein = abs(((ps2.fbm(u, v, seed + 5, 3, 3) * 5) % 1.0) - 0.5)
        hot = ps2.clamp01(n * 1.5 - 0.3 + (0.35 if vein < 0.1 else 0.0))
        return ps2.mix((0.55, 0.06, 0.0), (1.0, 0.82, 0.3), hot * hot)
    return ps2.image(f"lava{seed}", size, paint)


def lava_mat(name, strength=3.0):
    return ps2.tmat(name, tex_lava(), emit="tex", strength=strength)


# ---------------------------------------------------------------- yardımcılar

def text_mesh(name, body, loc, size, material, rot=(math.pi / 2, 0, 0)):
    bpy.ops.object.text_add(location=loc, rotation=rot)
    ob = bpy.context.active_object
    ob.data.body = body
    ob.data.font = bpy.data.fonts.load(FONT, check_existing=True)
    ob.data.size = size
    ob.data.extrude = 0.004
    ob.data.resolution_u = 2  # varsayılan eğri çözünürlüğü yazıyı on binlerce üçgene şişiriyor
    ob.data.align_x = "LEFT"
    ob.data.align_y = "CENTER"
    bpy.ops.object.convert(target="MESH")
    ob = bpy.context.active_object
    ob.name = name
    ob.data.materials.clear()
    ob.data.materials.append(material)
    return ob


def rock(name, loc, scale, material, seed, sub=2, amount=0.25):
    bpy.ops.mesh.primitive_ico_sphere_add(subdivisions=sub, radius=1.0, location=loc)
    ob = bpy.context.active_object
    ob.name = name
    ob.scale = scale
    ob.data.materials.append(material)
    ps2.jitter(ob, amount, seed)
    return ob


def export(name, objects):
    root = lib.empty(name)
    for o in objects:
        o.parent = root
    print(name, "üçgen:", ps2.tri_count(root))
    lib.export_glb(os.path.join(lib.MODELS, f"{name}.glb"), root)


# ---------------------------------------------------------------- kulübe

def build_shop():
    wood = ps2.tmat("planks", tex_planks())
    wood_dark = ps2.tmat("planks-dark", tex_planks(22, (0.42, 0.27, 0.15)))
    beam = ps2.tmat("beam", tex_planks(23, (0.5, 0.33, 0.18), boards=1))
    sign_wood = ps2.tmat("sign", tex_planks(24, (0.85, 0.68, 0.45), boards=3))
    ink = ps2.flat("ink", (0.02, 0.01, 0.0))
    iron = ps2.tmat("iron", ps2.tex_metal(25, (0.28, 0.27, 0.27), 32, 0.35), rough=0.5, metal=0.5)
    steel = ps2.tmat("steel", ps2.tex_metal(26, (0.5, 0.5, 0.52), 32, 0.15), rough=0.45, metal=0.6)
    plastic = ps2.tmat("register", ps2.tex_metal(27, (0.55, 0.53, 0.48), 32, 0.08), rough=0.7)
    keycap = ps2.flat("key", (0.78, 0.74, 0.66))
    keyred = ps2.flat("keyred", (0.6, 0.12, 0.08))
    screen = ps2.flat("screen", (0.05, 0.1, 0.06), emit=(0.35, 1.0, 0.45), strength=1.5)

    parts = []
    cy, cz = COUNTER_Y, COUNTER_Z
    front = cy + 0.38  # tezgâhın müşteri tarafı
    # tezgâh: kalın üst tabla, önde dikey tahtalar, içte raf
    top = ps2.box("top", (0, cy, cz - 0.045), (3.4, 0.82, 0.09), wood)
    ps2.box_uv(top, 0.9)
    parts.append(top)
    lip = ps2.box("lip", (0, cy - 0.42, cz - 0.06), (3.4, 0.05, 0.12), beam)
    ps2.box_uv(lip, 0.9)
    parts.append(lip)
    for i in range(17):
        x = -1.6 + i * 0.2
        p = ps2.box(f"fp{i}", (x, front, (cz - 0.09) / 2), (0.19, 0.05, cz - 0.09), wood_dark)
        ps2.jitter(p, 0.004, i)
        ps2.box_uv(p, 1.2)
        parts.append(p)
    shelf = ps2.box("shelf", (0, cy + 0.05, 0.45), (3.2, 0.6, 0.05), wood_dark)
    ps2.box_uv(shelf, 1.2)
    parts.append(shelf)
    # sandık tezgâh altında
    for k, (x, y) in enumerate([(-1.0, 0.55), (-0.45, 0.6)]):
        c = ps2.box(f"crate{k}", (x, y, 0.2), (0.5, 0.45, 0.4), wood_dark, rot=(0, 0, 0.1 * k))
        ps2.box_uv(c, 2.5)
        parts.append(c)

    # direkler, kirişler, payandalar, çatı
    for sx in (-1, 1):
        for y in (front + 0.02, -1.25):
            p = ps2.box(f"post{sx}{y:.1f}", (sx * 1.66, y, 1.45), (0.18, 0.18, 2.9), beam)
            ps2.jitter(p, 0.006, int(y * 10) + sx)
            ps2.box_uv(p, 1.0)
            parts.append(p)
        side = ps2.box(f"side{sx}", (sx * 1.74, (front - 1.25) / 2, 1.45), (0.06, front + 1.25, 2.9), wood_dark)
        ps2.box_uv(side, 1.1)
        parts.append(side)
        brace = ps2.box(f"brace{sx}", (sx * 1.38, front + 0.02, 2.55), (0.12, 0.12, 0.75), beam, rot=(0, sx * -0.8, 0))
        parts.append(brace)
    tb = ps2.box("topbeam", (0, front + 0.02, 2.82), (3.6, 0.22, 0.24), beam)
    ps2.box_uv(tb, 1.0)
    parts.append(tb)
    for i in range(9):
        r = ps2.box(f"roof{i}", (0, -1.25 + i * 0.3, 3.02 + (i % 2) * 0.01), (3.7, 0.29, 0.05), wood_dark)
        ps2.jitter(r, 0.01, 50 + i)
        parts.append(r)
    back = ps2.box("back", (0, -1.3, 1.45), (3.4, 0.05, 2.9), wood_dark)
    ps2.box_uv(back, 1.1)
    parts.append(back)
    floor = ps2.box("floor", (0, (front - 1.25) / 2, 0.01), (3.4, front + 1.25, 0.03), wood_dark)
    ps2.box_uv(floor, 1.1)
    parts.append(floor)

    # fiyat tabelası: zincirle kirişten sarkar
    sx, sy, sz = -0.85, front + 0.06, 2.12
    board = ps2.box("signboard", (sx, sy, sz), (1.12, 0.05, 0.54), sign_wood, rot=(0, 0.03, 0))
    ps2.jitter(board, 0.008, 77)
    parts.append(board)
    for k in range(3):
        parts.append(ps2.box(f"signrim{k}", (sx, sy - 0.026, sz + 0.24 - k * 0.165), (1.0, 0.01, 0.012), ink))
    for side in (-1, 1):
        for k in range(4):
            bpy.ops.mesh.primitive_torus_add(major_radius=0.04, minor_radius=0.01, major_segments=6, minor_segments=3,
                                             location=(sx + side * 0.42, sy, sz + 0.29 + k * 0.1),
                                             rotation=(0, math.pi / 2 * (k % 2), 0))
            o = bpy.context.active_object
            o.data.materials.append(iron)
            parts.append(o)
    for k, line in enumerate(["RUH KAVANOZU: 50", "LAV İKSİRİ: 20", "LANETLİ KAFATASI: 100"]):
        parts.append(text_mesh(f"signtext{k}", line, (sx - 0.49, sy - 0.03, sz + 0.16 - k * 0.16), 0.1, ink,
                               rot=(math.pi / 2, 0, 0)))

    # arka duvar rafı (oyuncunun arkası; oyunda BACK_SHELF) ve ikinci tabela
    for k, z in enumerate((1.055, 2.0)):
        shelf_b = ps2.box(f"bshelf{k}", (0, -1.14, z), (2.5, 0.34, 0.05), wood)
        ps2.box_uv(shelf_b, 1.0)
        parts.append(shelf_b)
        for bx in (-1.1, 0.0, 1.1):
            parts.append(ps2.box(f"bbrk{k}{bx}", (bx, -1.2, z - 0.1), (0.05, 0.2, 0.16), beam))
    rnd_b = random.Random(9)
    for k in range(9):  # üst rafta süs: eski kitaplar ve mumlar
        x = -1.1 + k * 0.27
        if k % 3 == 2:
            parts.append(ps2.tube(f"candle{k}", (x, -1.12, 2.02), (x, -1.12, 2.02 + rnd_b.uniform(0.08, 0.18)), 0.025, 0.025,
                                  ps2.flat("wax", (0.85, 0.8, 0.65)), seg=6))
        else:
            h = rnd_b.uniform(0.16, 0.24)
            parts.append(ps2.box(f"book{k}", (x, -1.12, 2.02 + h / 2), (0.07, 0.2, h),
                                 ps2.flat(f"book{k}", (rnd_b.uniform(0.2, 0.5), rnd_b.uniform(0.05, 0.15), 0.05)),
                                 rot=(0, rnd_b.uniform(-0.15, 0.15), 0)))
    bx, by, bz = 0.0, -1.25, 1.62
    # küçük tabelada tahta dokusunun derzleri yazının üstüne düşüyor; düz boyalı levha
    parts.append(ps2.box("sign2", (bx, by, bz), (0.62, 0.04, 0.34), ps2.flat("sign2", (0.62, 0.42, 0.24), rough=0.9)))
    parts.append(ps2.box("sign2frame", (bx, by - 0.015, bz), (0.68, 0.03, 0.4), beam))
    for k, line in enumerate(["KÜKÜRT KİBRİTİ: 15", "LANET PARŞÖMENİ: 70", "ŞEYTAN BİBERİ: 35"]):
        parts.append(text_mesh(f"sign2text{k}", line, (bx + 0.24, by + 0.025, bz + 0.09 - k * 0.1), 0.06, ink,
                               rot=(math.pi / 2, 0, math.pi)))

    # yazar kasa
    rx, ry = 1.05, cy - 0.02
    base = ps2.box("regbase", (rx, ry, cz + 0.07), (0.5, 0.44, 0.14), plastic)
    parts.append(base)
    drawer = ps2.box("drawer", (rx, ry - 0.225, cz + 0.06), (0.44, 0.02, 0.08), iron)
    parts.append(drawer)
    parts.append(ps2.box("handle", (rx, ry - 0.24, cz + 0.06), (0.08, 0.02, 0.02), steel))
    body = ps2.box("regbody", (rx, ry + 0.05, cz + 0.2), (0.46, 0.3, 0.14), plastic, rot=(-0.35, 0, 0))
    parts.append(body)
    for i in range(5):
        for j in range(4):
            mat = keyred if (i == 4 and j > 1) else keycap
            k = ps2.box(f"key{i}{j}", (rx - 0.16 + i * 0.07, ry - 0.05 + j * 0.055, cz + 0.255 + j * 0.02), (0.05, 0.04, 0.02), mat,
                        rot=(-0.35, 0, 0))
            parts.append(k)
    tower = ps2.box("tower", (rx, ry + 0.17, cz + 0.36), (0.36, 0.12, 0.2), plastic)
    parts.append(tower)
    parts.append(ps2.box("screen", (rx, ry + 0.105, cz + 0.39), (0.28, 0.01, 0.09), screen))

    # topuz: tezgâhta yatar
    mx, my = -0.15, cy - 0.12
    parts.append(ps2.tube("macehandle", (mx - 0.38, my - 0.1, cz + 0.03), (mx, my, cz + 0.06), 0.02, 0.025, beam, seg=6))
    parts.append(ps2.ball("maceball", (mx + 0.04, my + 0.01, cz + 0.08), (0.075, 0.075, 0.075), iron, seg=8, rings=6))
    rnd = random.Random(5)
    for k in range(12):
        d = V((rnd.uniform(-1, 1), rnd.uniform(-1, 1), rnd.uniform(-0.3, 1))).normalized()
        c = V((mx + 0.04, my + 0.01, cz + 0.08))
        parts.append(ps2.spike(f"macesp{k}", c + d * 0.06, c + d * 0.13, 0.022, steel, seg=4))

    export("shop", parts)


# ---------------------------------------------------------------- mağara

def build_cave():
    rk = ps2.tmat("rock", tex_rock())
    rk_dark = ps2.tmat("rock-dark", tex_rock(32))
    lava = lava_mat("lava", 3.0)
    fall = lava_mat("lavafall", 4.0)
    wood = ps2.tmat("torchwood", tex_planks(29, (0.4, 0.26, 0.14), boards=1))
    fire = ps2.flat("fire", (1.0, 0.45, 0.08), emit=(1.0, 0.4, 0.05), strength=3.0)

    parts = []
    # zemin: alçak tepecikli, kayalık
    bpy.ops.mesh.primitive_grid_add(x_subdivisions=28, y_subdivisions=28, size=34, location=(0, 12, 0))
    fl = bpy.context.active_object
    fl.data.materials.append(rk)
    rnd = random.Random(3)
    for v in fl.data.vertices:
        x, y = v.co.x, v.co.y + 12
        lava_zone = -11 < x < -3.5 and 2 < y < 20
        path = abs(x) < 2.2 and y < 14
        if lava_zone:
            v.co.z = -0.35
        elif not path:
            v.co.z = rnd.uniform(0.0, 0.35) + max(0, abs(x) - 8) * 0.25
    ps2.box_uv(fl, 0.5)
    parts.append(fl)
    # lav nehri (solda) ve ortada uzak bir göl
    bpy.ops.mesh.primitive_plane_add(size=1, location=(-7.2, 11, -0.08))
    lv = bpy.context.active_object
    lv.scale = (7.5, 18, 1)
    lv.data.materials.append(lava)
    ps2.box_uv(lv, 0.35)
    parts.append(lv)

    # duvarlar: iç içe kaya yığınları
    walls = [(-12, y, 4.5) for y in range(0, 30, 4)] + [(12, y, 4.5) for y in range(0, 30, 4)] + [(x, 26, 4.5) for x in range(-12, 13, 4)]
    for k, (x, y, z) in enumerate(walls):
        s = 3.2 + rnd.uniform(0, 1.2)
        parts.append(rock(f"wall{k}", (x + rnd.uniform(-0.8, 0.8), y, z), (s, s, 6.0), rk_dark, k, sub=2, amount=0.35))
    for k in range(10):  # ortadaki kaya kemerleri ve tümsekler
        x = rnd.choice([-1, 1]) * rnd.uniform(3, 8)
        y = rnd.uniform(5, 22)
        parts.append(rock(f"boulder{k}", (x, y, 0.4), (rnd.uniform(0.6, 1.6), rnd.uniform(0.6, 1.4), rnd.uniform(0.6, 1.6)), rk, 100 + k))
    # tavan
    bpy.ops.mesh.primitive_grid_add(x_subdivisions=16, y_subdivisions=16, size=34, location=(0, 12, 8.2))
    ce = bpy.context.active_object
    ce.rotation_euler = (math.pi, 0, 0)
    ce.data.materials.append(rk_dark)
    for v in ce.data.vertices:
        v.co.z += rnd.uniform(-0.8, 0.8)
    ps2.box_uv(ce, 0.5)
    parts.append(ce)
    # sarkıtlar ve dikitler
    for k in range(40):
        x = rnd.uniform(-11, 11)
        y = rnd.uniform(3, 25)
        L = rnd.uniform(0.8, 2.8)
        r = rnd.uniform(0.18, 0.45)
        parts.append(ps2.spike(f"stal{k}", (x, y, 8.0), (x + rnd.uniform(-0.2, 0.2), y, 8.0 - L), r, rk, seg=6))
    for k in range(18):
        x = rnd.choice([-1, 1]) * rnd.uniform(2.6, 10)
        y = rnd.uniform(2.5, 24)
        L = rnd.uniform(0.6, 2.2)
        parts.append(ps2.spike(f"stag{k}", (x, y, 0.0), (x, y + rnd.uniform(-0.2, 0.2), L), rnd.uniform(0.2, 0.4), rk, seg=6))
    # lav şelaleleri: biri kulübeye yakın solda, biri uzakta ortada, biri sağ derinde
    for k, (x, y, w) in enumerate([(-5.2, 5.5, 1.6), (0.8, 22.5, 1.3), (6.5, 18.0, 0.9)]):
        bpy.ops.mesh.primitive_grid_add(x_subdivisions=3, y_subdivisions=8, size=1, location=(x, y, 4.0))
        f = bpy.context.active_object
        f.rotation_euler = (math.pi / 2, 0, 0)
        f.scale = (w, 8.2, 1)
        f.data.materials.append(fall)
        ps2.jitter(f, 0.05, 200 + k)
        ps2.scale_uv(f, 1.0, 4.0)
        parts.append(f)
        parts.append(rock(f"fallrock{k}", (x, y + 0.6, 0.1), (w * 1.2, 0.8, 0.5), rk_dark, 300 + k, sub=1))
    # meşaleler: yol kenarında
    for k, (x, y) in enumerate([(-2.6, 5.5), (2.8, 6.5), (-1.8, 12.0), (2.6, 13.0), (-2.2, 19.0)]):
        parts.append(ps2.tube(f"tstick{k}", (x, y, 0), (x, y, 1.7), 0.04, 0.035, wood, seg=5))
        parts.append(ps2.tube(f"tcup{k}", (x, y, 1.6), (x, y, 1.75), 0.05, 0.09, wood, seg=6))
        parts.append(ps2.spike(f"tfire{k}", (x, y, 1.72), (x, y, 2.0), 0.08, fire, seg=5))
    export("cave", parts)


# ---------------------------------------------------------------- eller

def build_hands():
    """Kameraya bağlı iki el, ortada tutulan şey için boşluk. Kamera başlangıçta,
    Blender +Y ileri, +Z yukarı. Tutulan nesnenin merkezi HOLD noktasındadır."""
    skin = ps2.tmat("hand-skin", ps2.tex_skin(61, (0.95, 0.74, 0.62), (0.8, 0.55, 0.5), 64))
    sleeve = ps2.tmat("sleeve", ps2.tex_cloth(62, (0.35, 0.22, 0.14), (0.2, 0.1, 0.05), 64, 0.2))
    nail = ps2.flat("nail", (0.9, 0.75, 0.68))
    hold = V((0.08, 0.45, -0.21))
    parts = []
    lengths = [0.07, 0.078, 0.074, 0.062]  # işaret, orta, yüzük, serçe
    for sx in (-1, 1):
        palm_c = hold + V((sx * 0.082, 0.005, -0.055))
        parts.append(ps2.ball(f"palm{sx}", palm_c, (0.02, 0.046, 0.052), skin, seg=8, rings=6))
        # parmaklar kavanozun yanından yukarı uzanır, uçları içe kıvrılır
        for f in range(4):
            yo = -0.033 + f * 0.022
            L = lengths[f]
            base = palm_c + V((0, yo, 0.045))
            mid = hold + V((sx * 0.08, yo * 1.05, -0.01 + L * 0.55))
            tip = hold + V((sx * 0.068, yo * 1.1 - 0.004, -0.01 + L))
            parts += ps2.limb(f"fng{sx}{f}", [base, mid, tip], [0.0105, 0.0095, 0.008], skin, seg=6)
            parts.append(ps2.ball(f"nail{sx}{f}", tip + V((sx * 0.004, 0, 0.002)), (0.006, 0.007, 0.004), nail, seg=5, rings=3))
        # başparmak önden çapraz
        tb = palm_c + V((0, -0.04, -0.01))
        parts += ps2.limb(f"thumb{sx}", [tb, hold + V((sx * 0.066, -0.075, -0.03)), hold + V((sx * 0.028, -0.079, -0.005))],
                          [0.014, 0.012, 0.0095], skin, seg=6)
        parts.append(ps2.ball(f"tnail{sx}", hold + V((sx * 0.026, -0.086, -0.004)), (0.007, 0.004, 0.006), nail, seg=5, rings=3))
        wrist = palm_c + V((sx * 0.006, 0.01, -0.065))
        elbow = V((hold.x + sx * 0.2, 0.14, -0.7))
        parts.append(ps2.ball(f"wrist{sx}", wrist, (0.03, 0.035, 0.035), skin, seg=7, rings=5))
        parts += ps2.limb(f"fore{sx}", [wrist, elbow], [0.031, 0.045], skin, seg=8)
        parts.append(ps2.tube(f"cuff{sx}", wrist + (elbow - wrist) * 0.5, elbow + (elbow - wrist) * 0.3, 0.05, 0.062, sleeve, seg=8))
    export("hands", parts)


# ---------------------------------------------------------------- ürünler (taban orijinde)

def product_mats():
    glass = lib.mat("jar-glass", (0.75, 0.95, 1.0), rough=0.15, emit=(0.25, 0.55, 0.7), strength=0.6, double=False)
    if hasattr(glass, "surface_render_method"):
        glass.surface_render_method = "BLENDED"
    bsdf = glass.node_tree.nodes["Principled BSDF"]
    bsdf.inputs["Alpha"].default_value = 0.35
    soul = ps2.flat("soul", (0.2, 0.6, 1.0), emit=(0.15, 0.55, 1.0), strength=1.6)
    cork = ps2.tmat("cork", tex_planks(71, (0.55, 0.38, 0.2), boards=1))
    potion = ps2.flat("potion", (0.75, 0.08, 0.02), emit=(1.0, 0.18, 0.02), strength=1.2)
    bone = ps2.tmat("skull-bone", ps2.tex_bone(72, 64, 0.6))
    void = ps2.flat("void", (0.0, 0.0, 0.0))
    ember = ps2.flat("ember", (0.4, 1.0, 0.2), emit=(0.3, 1.0, 0.15), strength=5.0)
    return glass, soul, cork, potion, bone, void, ember


def build_products():
    glass, soul, cork, potion, bone, void, ember = product_mats()
    # ruh kavanozu: 0.2 boy, içinde dönen ruh alevi
    jar = []
    jar.append(ps2.tube("jarbody", (0, 0, 0.0), (0, 0, 0.17), 0.07, 0.068, glass, seg=10))
    jar.append(ps2.tube("jarneck", (0, 0, 0.17), (0, 0, 0.19), 0.055, 0.055, glass, seg=10))
    jar.append(ps2.tube("jarlid", (0, 0, 0.185), (0, 0, 0.215), 0.064, 0.06, cork, seg=10))
    jar.append(ps2.ball("soulcore", (0, 0, 0.07), (0.035, 0.035, 0.04), soul, seg=7, rings=5))
    jar.append(ps2.spike("soulflame", (0, 0, 0.09), (0.012, 0.0, 0.14), 0.018, soul, seg=5))
    export("soul_jar", jar)

    lib.reset()
    glass, soul, cork, potion, bone, void, ember = product_mats()
    p = []
    p.append(ps2.ball("flask", (0, 0, 0.065), (0.065, 0.065, 0.065), potion, seg=10, rings=7))
    p.append(ps2.tube("pneck", (0, 0, 0.11), (0, 0, 0.18), 0.022, 0.02, glass, seg=8))
    p.append(ps2.tube("pcork", (0, 0, 0.175), (0, 0, 0.205), 0.024, 0.02, cork, seg=8))
    export("lava_potion", p)

    lib.reset()
    glass, soul, cork, potion, bone, void, ember = product_mats()
    s = []
    cran = ps2.ball("cranium", (0, 0.01, 0.085), (0.07, 0.08, 0.07), bone, seg=9, rings=7)
    s.append(cran)
    s.append(ps2.box("maxilla", (0, -0.045, 0.04), (0.07, 0.05, 0.04), bone))
    s.append(ps2.box("jaw", (0, -0.03, 0.012), (0.065, 0.06, 0.024), bone))
    for sx in (-1, 1):
        s.append(ps2.ball(f"sock{sx}", (sx * 0.027, -0.058, 0.085), (0.02, 0.012, 0.022), void, seg=6, rings=4))
        s.append(ps2.ball(f"glow{sx}", (sx * 0.027, -0.066, 0.085), (0.008, 0.004, 0.008), ember, seg=5, rings=3))
    s.append(ps2.box("nose", (0, -0.07, 0.06), (0.012, 0.01, 0.02), void))
    for k in range(6):
        s.append(ps2.box(f"tooth{k}", (-0.025 + k * 0.01, -0.07, 0.028), (0.008, 0.006, 0.012), bone))
    export("cursed_skull", s)

    # kükürt kibriti: kutu, içinde kırmızı başlı çöpler
    lib.reset()
    box_m = ps2.tmat("matchbox", ps2.tex_cloth(81, (0.75, 0.62, 0.2), (0.5, 0.1, 0.05), 32, 0.3))
    stick = ps2.flat("stick", (0.85, 0.72, 0.45))
    head = ps2.flat("matchhead", (0.85, 0.12, 0.05), emit=(0.6, 0.08, 0.02), strength=0.6)
    m = [ps2.box("mbox", (0, 0, 0.03), (0.11, 0.07, 0.06), box_m),
         ps2.box("mtray", (0.035, 0, 0.055), (0.1, 0.065, 0.02), stick)]
    for k in range(5):
        x = -0.03 + k * 0.018
        m.append(ps2.tube(f"mstick{k}", (x, -0.01, 0.06), (x + 0.005, -0.04, 0.13), 0.004, 0.004, stick, seg=4))
        m.append(ps2.ball(f"mhead{k}", (x + 0.005, -0.04, 0.133), (0.008, 0.008, 0.011), head, seg=5, rings=3))
    export("matches", m)

    # lanet parşömeni: rulo, kırmızı mühür
    lib.reset()
    parch = ps2.tmat("parchment", ps2.tex_bone(82, 64, 0.7))
    seal = ps2.flat("seal", (0.6, 0.03, 0.03), rough=0.4)
    rib = ps2.flat("ribbon", (0.15, 0.02, 0.02))
    sc = [ps2.tube("roll", (-0.09, 0, 0.035), (0.09, 0, 0.035), 0.035, 0.035, parch, seg=10),
          ps2.tube("ribbon", (-0.01, 0, 0.035), (0.01, 0, 0.035), 0.038, 0.038, rib, seg=10),
          ps2.ball("seal", (0, -0.038, 0.035), (0.02, 0.008, 0.02), seal, seg=7, rings=4)]
    for sx in (-1, 1):
        sc.append(ps2.tube(f"rod{sx}", (sx * 0.09, 0, 0.035), (sx * 0.11, 0, 0.035), 0.012, 0.012, rib, seg=6))
    export("scroll", sc)

    # şeytan biberi: kıvrık kırmızı biber, yeşil sap
    lib.reset()
    red = ps2.flat("pepper", (0.8, 0.06, 0.03), rough=0.35, emit=(0.4, 0.02, 0.0), strength=0.4)
    green = ps2.flat("stem", (0.15, 0.4, 0.1))
    pts = [V((0, 0, 0.03)), V((0.03, 0, 0.06)), V((0.05, 0, 0.11)), V((0.035, 0, 0.16)), V((0.0, 0, 0.18))]
    pp = ps2.limb("pep", pts, [0.0, 0.022, 0.026, 0.02, 0.012], red, seg=7)
    pp.append(ps2.tube("stem", (0.0, 0, 0.18), (-0.02, 0, 0.21), 0.008, 0.005, green, seg=4))
    pp.append(ps2.ball("cap", (0.0, 0, 0.18), (0.016, 0.016, 0.01), green, seg=6, rings=3))
    export("pepper", pp)


def build_orbs():
    """Ruh küresi: pirinç kaide üstünde mavi parlayan küre, içinde yüz. Sahteler:
    yeşilimsi ışık, çatlak kabuk, "LİMBO" damgası (titreme kodda)."""
    variants = [("soul_orb", None), ("soul_orb_green", "green"), ("soul_orb_cracked", "crack"), ("soul_orb_stamped", "stamp")]
    for name, flaw in variants:
        lib.reset()
        brass = ps2.flat("orb-brass", (0.62, 0.45, 0.18), metal=0.7, rough=0.4)
        if flaw == "green":
            glow = ps2.flat("orb-glow-bad", (0.45, 0.75, 0.3), emit=(0.35, 0.7, 0.15), strength=1.1)
        else:
            glow = ps2.flat("orb-glow", (0.3, 0.7, 1.0), emit=(0.2, 0.6, 1.0), strength=1.8)
        face = ps2.flat("orb-face", (0.9, 0.97, 1.0), emit=(0.8, 0.95, 1.0), strength=2.2)
        dark = ps2.flat("orb-dark", (0.03, 0.02, 0.02))
        o = [ps2.tube("base", (0, 0, 0.0), (0, 0, 0.025), 0.05, 0.042, brass, seg=8),
             ps2.tube("neck", (0, 0, 0.025), (0, 0, 0.04), 0.03, 0.04, brass, seg=8)]
        for k in range(3):  # kaidenin pençeleri küreyi tutar
            a = k * 2 * math.pi / 3
            o.append(ps2.tube(f"claw{k}", (math.cos(a) * 0.035, math.sin(a) * 0.035, 0.035),
                              (math.cos(a) * 0.05, math.sin(a) * 0.05, 0.08), 0.006, 0.004, brass, seg=4))
        o.append(ps2.ball("orb", (0, 0, 0.085), (0.055, 0.055, 0.055), glow, seg=12, rings=9))
        # içindeki ruhun yüzü (oyuncuya, -Y'ye bakar): iki göz, açık ağız
        for sx in (-1, 1):
            o.append(ps2.ball(f"eye{sx}", (sx * 0.015, -0.05, 0.095), (0.008, 0.006, 0.01), face, seg=5, rings=3))
        o.append(ps2.ball("mouth", (0, -0.052, 0.07), (0.01, 0.006, 0.014), face, seg=5, rings=3))
        if flaw == "crack":
            for k, (a, b) in enumerate([((-0.03, -0.047, 0.12), (0.0, -0.056, 0.09)), ((0.0, -0.056, 0.09), (0.02, -0.052, 0.065)),
                                        ((0.0, -0.056, 0.09), (0.035, -0.045, 0.105)), ((0.02, -0.052, 0.065), (0.04, -0.04, 0.06))]):
                o.append(ps2.tube(f"crack{k}", a, b, 0.004, 0.003, dark, seg=3))
        if flaw == "stamp":
            ink = ps2.flat("orb-stamp", (0.6, 0.05, 0.03))
            o.append(text_mesh("stamp", "LİMBO", (-0.034, -0.052, 0.043), 0.02, ink, rot=(math.pi / 2, 0, 0)))
        export(name, o)


def main():
    lib.reset()
    build_shop()
    lib.reset()
    build_cave()
    lib.reset()
    build_hands()
    lib.reset()
    build_products()
    build_orbs()


if __name__ == "__main__":
    main()

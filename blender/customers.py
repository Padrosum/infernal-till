"""Müşteriler: kızıl iblis, çok gözlü, kukuletalı. Ayakları orijinde,
yüzleri -Y'ye (oyuncuya) dönük. Tezgâhın ön kenarı -0.69'da, üstü 1.02'de;
kızıl iblis ve çok gözlü pençelerini tezgâha dayar.

Her birinde "Body" örgüsü ve oyunda sallanan "Head" eklemi vardır.

Adrian Padros, Ablası için canını bile verir.
"""

import math
import os
import sys

import bmesh
import bpy
from mathutils import Vector

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import lib  # noqa: E402
import ps2  # noqa: E402
from rigkit import eye, finger_claws, horn, rig, teeth  # noqa: E402

V = Vector
EDGE = -0.69
TOP = 1.02


def membrane(name, pts, material):
    """Ardışık noktalar arasında üçgen yelpaze: kanat zarı."""
    me = bpy.data.meshes.new(name)
    bm = bmesh.new()
    verts = [bm.verts.new(V(p)) for p in pts]
    for i in range(1, len(verts) - 1):
        bm.faces.new((verts[0], verts[i], verts[i + 1]))
    bm.to_mesh(me)
    bm.free()
    me.uv_layers.new(name="UVMap")
    for poly in me.polygons:
        for k, li in enumerate(poly.loop_indices):
            co = me.vertices[me.loops[li].vertex_index].co
            me.uv_layers[0].data[li].uv = (co.x * 1.5, co.z * 1.5)
    ob = bpy.data.objects.new(name, me)
    bpy.context.scene.collection.objects.link(ob)
    ob.data.materials.append(material)
    return ob


def build_red_demon(root):
    skin = ps2.tmat("red-skin", ps2.tex_skin(11, (0.78, 0.2, 0.15), (0.42, 0.05, 0.05), 64))
    skin_dark = ps2.tmat("red-dark", ps2.tex_skin(12, (0.5, 0.1, 0.08), (0.25, 0.03, 0.03), 64))
    wing = ps2.tmat("red-wing", ps2.tex_skin(13, (0.55, 0.1, 0.07), (0.3, 0.02, 0.02), 64), double=True)
    horn_m = ps2.tmat("red-horn", ps2.tex_bone(14, 64, 0.4))
    iron = ps2.tmat("red-iron", ps2.tex_metal(15, (0.42, 0.42, 0.44), 32, 0.2), rough=0.45, metal=0.6)
    leather = ps2.tmat("red-leather", ps2.tex_cloth(16, (0.3, 0.17, 0.1), (0.15, 0.05, 0.02), 64, 0.3))
    cloth = ps2.tmat("red-cloth", ps2.tex_cloth(17, (0.45, 0.32, 0.2), (0.2, 0.08, 0.04), 64, 0.4), double=True)
    eyem = ps2.flat("red-eye", (1.0, 0.85, 0.2), emit=(1.0, 0.75, 0.1), strength=4.0)
    void = ps2.flat("red-void", (0.08, 0.0, 0.0))
    tooth = ps2.flat("red-tooth", (0.92, 0.88, 0.76))
    gem = ps2.flat("red-gem", (0.8, 0.05, 0.05), emit=(0.8, 0.05, 0.02), strength=2.0)

    body = []
    for sx in (-1, 1):
        body += ps2.limb(f"leg{sx}", [(sx * 0.17, 0.08, 0.98), (sx * 0.24, -0.06, 0.52), (sx * 0.22, 0.06, 0.08)],
                         [0.12, 0.09, 0.07], skin, seg=7)
        body.append(ps2.box(f"foot{sx}", (sx * 0.22, -0.04, 0.04), (0.14, 0.26, 0.08), skin_dark))
    body.append(ps2.box("loin", (0, -0.18, 0.75), (0.36, 0.03, 0.42), cloth, rot=(0.05, 0, 0)))
    body.append(ps2.ball("hips", (0, 0.05, 0.98), (0.27, 0.2, 0.16), leather, seg=9, rings=6))
    body.append(ps2.tube("belt", (0, 0.04, 1.03), (0, 0.04, 1.1), 0.28, 0.28, leather, seg=10))
    body.append(ps2.ball("buckle", (0, -0.24, 1.07), (0.06, 0.03, 0.06), iron, seg=7, rings=5))
    body.append(ps2.ball("gem", (0, -0.27, 1.07), (0.025, 0.012, 0.025), gem, seg=6, rings=4))
    # gövde öne eğik
    body.append(ps2.ball("belly", (0, -0.02, 1.25), (0.26, 0.2, 0.2), skin, seg=10, rings=7))
    for k in range(6):  # karın kasları
        sx = -1 if k % 2 == 0 else 1
        body.append(ps2.ball(f"abs{k}", (sx * 0.065, -0.19 + (k // 2) * -0.015, 1.17 + (k // 2) * 0.1), (0.06, 0.03, 0.045),
                             skin, seg=6, rings=4))
    body.append(ps2.ball("chest", (0, 0.0, 1.55), (0.42, 0.26, 0.28), skin, seg=10, rings=7))
    for sx in (-1, 1):
        body.append(ps2.ball(f"pec{sx}", (sx * 0.15, -0.17, 1.57), (0.17, 0.09, 0.13), skin, seg=8, rings=6))
    # çapraz kayış ve ortada demir halka
    body.append(ps2.box("strap", (0, -0.24, 1.5), (0.08, 0.03, 0.75), leather, rot=(0.15, 0.75, 0)))
    bpy.ops.mesh.primitive_torus_add(major_radius=0.06, minor_radius=0.016, major_segments=8, minor_segments=4,
                                     location=(0, -0.27, 1.48), rotation=(math.pi / 2, 0, 0))
    o = bpy.context.active_object
    o.data.materials.append(iron)
    body.append(o)
    for sx in (-1, 1):
        sh = V((sx * 0.46, 0.0, 1.66))
        body.append(ps2.ball(f"delt{sx}", sh, (0.17, 0.17, 0.16), skin))
        pa = ps2.ball(f"paul{sx}", sh + V((sx * 0.03, 0, 0.07)), (0.22, 0.22, 0.15), iron, seg=8, rings=5)
        body.append(pa)
        for k in range(3):
            base = sh + V((sx * (0.02 + k * 0.08), -0.05 + k * 0.05, 0.17))
            body.append(ps2.spike(f"pspk{sx}{k}", base, base + V((sx * 0.05, 0, 0.16)), 0.035, iron, seg=4))
        # kol: dirsek dışa, pençe tezgâhta
        wrist = V((sx * 0.5, EDGE - 0.12, TOP + 0.06))
        elbow = V((sx * 0.66, -0.25, 1.28))
        body += ps2.limb(f"arm{sx}", [sh + V((sx * 0.02, 0, -0.04)), elbow, wrist], [0.11, 0.09, 0.07], skin, seg=7)
        brace = ps2.tube(f"armbr{sx}", elbow + (wrist - elbow) * 0.3, elbow + (wrist - elbow) * 0.85, 0.09, 0.08, leather, seg=7)
        body.append(brace)
        for k in range(3):
            c = elbow + (wrist - elbow) * (0.4 + k * 0.17)
            body.append(ps2.spike(f"armsp{sx}{k}", c + V((sx * 0.07, 0, 0.02)), c + V((sx * 0.18, 0.02, 0.06)), 0.025, iron, seg=4))
        body.append(ps2.ball(f"fist{sx}", wrist, (0.075, 0.09, 0.05), skin, seg=7, rings=5))
        body += finger_claws(f"cl{sx}", wrist + V((0, -0.04, -0.01)), (sx * 0.15, -1, -0.35), 0.9, 0.16, 4, skin, tooth)
    # kanatlar: sırttan çıkan kemikler ve zar
    for sx in (-1, 1):
        root_pt = V((sx * 0.2, 0.22, 1.72))
        joint = V((sx * 0.72, 0.42, 2.25))
        tips = [V((sx * 1.2, 0.5, 2.55)), V((sx * 1.35, 0.55, 2.0)), V((sx * 1.2, 0.5, 1.45)), V((sx * 0.85, 0.42, 1.15))]
        body += ps2.limb(f"wbone{sx}", [root_pt, joint], [0.05, 0.035], skin_dark, seg=5)
        for k, tip in enumerate(tips):
            body.append(ps2.tube(f"wf{sx}{k}", joint, tip, 0.025, 0.008, skin_dark, seg=4))
        body.append(ps2.spike(f"wclaw{sx}", joint, joint + V((sx * 0.02, 0, 0.14)), 0.025, horn_m, seg=4))
        body.append(membrane(f"wing{sx}", [joint + V((0, 0.01, 0))] + [t + V((0, 0.01, 0)) for t in tips] + [root_pt + V((0, 0.02, -0.2))], wing))

    neck = V((0, -0.06, 1.78))
    head = [
        ps2.tube("neck", (0, 0.0, 1.7), (0, -0.1, 1.88), 0.13, 0.11, skin),
        ps2.ball("skull", (0, -0.1, 2.0), (0.15, 0.15, 0.16), skin, seg=9, rings=7),
        ps2.ball("jaw", (0, -0.17, 1.9), (0.12, 0.11, 0.07), skin, seg=8, rings=5),
        ps2.box("brow", (0, -0.24, 2.03), (0.22, 0.05, 0.04), skin_dark, rot=(0.25, 0, 0)),
        ps2.ball("nose", (0, -0.26, 1.97), (0.03, 0.03, 0.035), skin, seg=6, rings=4),
        ps2.box("mouth", (0, -0.255, 1.9), (0.12, 0.02, 0.03), void),
        eye("eyeL", (-0.06, -0.245, 2.0), 0.022, eyem), eye("eyeR", (0.06, -0.245, 2.0), 0.022, eyem),
    ]
    head += teeth("tu", (0, -0.262, 1.912), 0.11, 6, 0.025, tooth, down=True)
    head += teeth("tl", (0, -0.262, 1.888), 0.1, 5, 0.022, tooth, down=False)
    for sx in (-1, 1):
        head.append(ps2.spike(f"fang{sx}", (sx * 0.045, -0.262, 1.91), (sx * 0.045, -0.27, 1.85), 0.012, tooth, seg=4))
        head.append(ps2.spike(f"ear{sx}", (sx * 0.13, -0.08, 2.0), (sx * 0.28, -0.02, 2.08), 0.04, skin, seg=4))
        head.append(ps2.ball(f"cheek{sx}", (sx * 0.09, -0.19, 1.96), (0.05, 0.04, 0.04), skin, seg=6, rings=4))
        head += horn(f"horn{sx}", (sx * 0.09, -0.12, 2.12),
                     [(sx * 0.07, 0.02, 0.1), (sx * 0.06, 0.04, 0.12), (sx * 0.0, 0.04, 0.14), (sx * -0.03, 0.02, 0.1)],
                     0.05, horn_m, seg=6)
    rig(root, body, head, neck)


def build_eye_beast(root):
    hide = ps2.tmat("eb-hide", ps2.tex_skin(21, (0.5, 0.32, 0.5), (0.3, 0.12, 0.3), 64, spots=0.25))
    belly = ps2.tmat("eb-belly", ps2.tex_skin(22, (0.62, 0.5, 0.55), (0.4, 0.25, 0.3), 64))
    white = ps2.flat("eb-white", (0.92, 0.88, 0.7))
    iris = ps2.flat("eb-iris", (1.0, 0.7, 0.1), emit=(1.0, 0.6, 0.05), strength=2.0)
    pupil = ps2.flat("eb-pupil", (0.0, 0.0, 0.0))
    void = ps2.flat("eb-mouth", (0.15, 0.0, 0.02))
    tooth = ps2.flat("eb-tooth", (0.95, 0.92, 0.8))
    claw = ps2.flat("eb-claw", (0.15, 0.1, 0.1))

    body = [ps2.ball("bulk", (0, 0.05, 0.95), (0.55, 0.5, 0.5), hide, seg=12, rings=9)]
    body.append(ps2.ball("belly", (0, -0.25, 0.85), (0.4, 0.25, 0.35), belly, seg=10, rings=7))
    for k in range(9):  # sırt dikenleri
        a = (k / 8 - 0.5) * 2.4
        base = V((math.sin(a) * 0.45, 0.25 + math.cos(a) * 0.1, 1.15 + math.cos(a) * 0.25))
        body.append(ps2.spike(f"spk{k}", base, base + V((math.sin(a) * 0.2, 0.2, 0.22)), 0.06, claw, seg=4))
    for sx in (-1, 1):
        for fy in (-0.1, 0.25):
            body += ps2.limb(f"leg{sx}{fy}", [(sx * 0.35, fy, 0.6), (sx * 0.5, fy, 0.3), (sx * 0.45, fy - 0.05, 0.0)],
                             [0.1, 0.08, 0.07], hide, seg=6)
        wrist = V((sx * 0.38, EDGE - 0.1, TOP + 0.05))
        body += ps2.limb(f"arm{sx}", [(sx * 0.45, -0.15, 1.0), (sx * 0.55, -0.45, 1.05), wrist], [0.08, 0.065, 0.055], hide, seg=6)
        body += finger_claws(f"cl{sx}", wrist, (sx * 0.1, -1, -0.3), 0.8, 0.14, 3, hide, claw)

    neck = V((0, -0.2, 1.05))
    head = [ps2.ball("mouth", (0, -0.45, 0.82), (0.3, 0.06, 0.1), void, seg=10, rings=5)]
    head += teeth("tu", (0, -0.5, 0.9), 0.5, 11, 0.06, tooth, down=True, curve=0.25)
    head += teeth("tl", (0, -0.5, 0.74), 0.46, 10, 0.05, tooth, down=False, curve=0.25)
    eyes = [(-0.24, 1.08, 0.085), (0.0, 1.16, 0.1), (0.24, 1.08, 0.085), (-0.38, 0.95, 0.06), (0.38, 0.95, 0.06),
            (-0.12, 1.0, 0.07), (0.12, 1.0, 0.07), (-0.16, 1.27, 0.055), (0.16, 1.27, 0.055)]
    for k, (x, z, r) in enumerate(eyes):
        y = -0.5 + abs(x) * 0.35 + (z - 1.0) * 0.4
        head.append(ps2.ball(f"ew{k}", (x, y, z), (r, r * 0.8, r), white, seg=8, rings=6))
        head.append(ps2.ball(f"ei{k}", (x, y - r * 0.7, z), (r * 0.55, r * 0.2, r * 0.55), iris, seg=6, rings=4))
        head.append(ps2.ball(f"ep{k}", (x, y - r * 0.85, z), (r * 0.25, r * 0.12, r * 0.4), pupil, seg=5, rings=3))
    rig(root, body, head, neck)


def build_hooded(root):
    robe = ps2.tmat("hd-robe", ps2.tex_cloth(31, (0.2, 0.2, 0.2), (0.05, 0.05, 0.05), 64, 0.3), double=True)
    void = ps2.flat("hd-void", (0.0, 0.0, 0.0))
    glow = ps2.flat("hd-eye", (0.5, 0.9, 1.0), emit=(0.4, 0.85, 1.0), strength=7.0)
    bone = ps2.tmat("hd-bone", ps2.tex_bone(32, 64, 0.8))

    body = []
    r = ps2.tube("robe", (0, 0.05, 0.0), (0, 0.0, 1.6), 0.5, 0.26, robe, seg=11)
    ps2.jitter(r, 0.03, 31)
    body.append(r)
    for k in range(7):  # yırtık etek uçları
        a = k / 7 * math.tau
        p = V((math.cos(a) * 0.48, math.sin(a) * 0.48 + 0.05, 0.05))
        body.append(ps2.spike(f"rag{k}", p + V((0, 0, 0.15)), p + V((0, 0, -0.04)), 0.12, robe, seg=3))
    body.append(ps2.ball("shoulders", (0, 0.0, 1.58), (0.34, 0.24, 0.16), robe, seg=9, rings=6))
    for sx in (-1, 1):
        wrist = V((sx * 0.22, EDGE + 0.05, TOP + 0.08))
        body += ps2.limb(f"arm{sx}", [(sx * 0.32, 0.0, 1.5), (sx * 0.38, -0.25, 1.2), wrist], [0.1, 0.1, 0.12], robe, seg=6)
        body += finger_claws(f"cl{sx}", wrist + V((0, -0.05, 0)), (sx * 0.2, -1, -0.4), 0.7, 0.13, 4, bone, bone)

    neck = V((0, -0.02, 1.68))
    head = [
        ps2.ball("hood", (0, 0.02, 1.86), (0.2, 0.22, 0.24), robe, seg=9, rings=7),
        ps2.spike("hoodtip", (0, 0.1, 1.98), (0, 0.32, 2.12), 0.12, robe, seg=5),
        ps2.ball("face", (0, -0.12, 1.84), (0.13, 0.08, 0.16), void, seg=8, rings=6),
        eye("eyeL", (-0.045, -0.19, 1.87), 0.014, glow), eye("eyeR", (0.045, -0.19, 1.87), 0.014, glow),
    ]
    rig(root, body, head, neck)


def export(name, builder):
    lib.reset()
    root = lib.empty(name)
    builder(root)
    print(name, "üçgen:", ps2.tri_count(root))
    lib.export_glb(os.path.join(lib.MODELS, f"{name}.glb"), root)


def main():
    only = os.environ.get("INFERNAL_ONLY")
    builders = {"red_demon": build_red_demon, "eye_beast": build_eye_beast, "hooded": build_hooded}
    for name, b in builders.items():
        if not only or only == name:
            export(name, b)


if __name__ == "__main__":
    main()

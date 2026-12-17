"""Arayüz için ham çekimler (şeffaf zemin): renders/ui/<ad>.png.
PS2 dither'ı ve boyutlandırma `tools/ui.py` ile yapılır, çıktı assets/ui/.

Simgeler oyunun kendi nesneleridir (DESIGN.md "Simgeler"): ruh kavanozu, mum,
mühürlü defter, lavlı kum saati, kafatası, altı ürün ve yedi müşteri portresi.
"""

import math
import os
import sys

import bpy
from mathutils import Vector

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import lib  # noqa: E402
import ps2  # noqa: E402

OUT = os.path.join(lib.ROOT, "renders", "ui")


def scene(size):
    lib.reset()
    sc = bpy.context.scene
    sc.render.engine = "BLENDER_EEVEE"
    sc.render.resolution_x = sc.render.resolution_y = size
    sc.render.film_transparent = True
    world = bpy.data.worlds.new("w")
    sc.world = world
    world.use_nodes = True
    world.node_tree.nodes["Background"].inputs[0].default_value = (0.08, 0.04, 0.03, 1)
    sc.view_settings.view_transform = "Standard"
    return sc


def load(name):
    before = set(bpy.data.objects)
    bpy.ops.import_scene.gltf(filepath=os.path.join(lib.MODELS, f"{name}.glb"))
    return [o for o in set(bpy.data.objects) - before]


def light(loc, energy, color, size=0.3):
    bpy.ops.object.light_add(type="POINT", location=loc)
    L = bpy.context.active_object
    L.data.energy = energy
    L.data.color = color
    L.data.shadow_soft_size = size


def bbox(objs):
    pts = [o.matrix_world @ Vector(c) for o in objs if o.type == "MESH" for c in o.bound_box]
    lo = Vector((min(p.x for p in pts), min(p.y for p in pts), min(p.z for p in pts)))
    hi = Vector((max(p.x for p in pts), max(p.y for p in pts), max(p.z for p in pts)))
    return lo, hi


def shoot(name, objs, size=160, tilt=12.0, margin=1.3, warm=1.0):
    """Ortografik kamera nesneleri önden (−Y), hafif yukarıdan çerçeveler."""
    bpy.context.view_layer.update()
    lo, hi = bbox(objs)
    c = (lo + hi) / 2
    ext = max(hi.x - lo.x, (hi.z - lo.z) + (hi.y - lo.y) * math.sin(math.radians(tilt))) * margin
    t = math.radians(tilt)
    dist = 4.0
    loc = c + Vector((0, -math.cos(t) * dist, math.sin(t) * dist))
    bpy.ops.object.camera_add(location=loc, rotation=(math.pi / 2 - t, 0, 0))
    cam = bpy.context.active_object
    cam.data.type = "ORTHO"
    cam.data.ortho_scale = ext
    bpy.context.scene.camera = cam
    r = ext
    light(c + Vector((-r * 1.2, -r * 2.0, r * 1.4)), 14 * r * r * 40 * warm, (1.0, 0.78, 0.55), r * 0.4)
    light(c + Vector((r * 1.4, r * 0.8, r * 0.6)), 9 * r * r * 40, (1.0, 0.3, 0.1), r * 0.4)
    light(c + Vector((0, -r * 2.0, -r * 0.6)), 3 * r * r * 40, (1.0, 0.5, 0.25), r * 0.4)
    sc = bpy.context.scene
    sc.render.resolution_x = sc.render.resolution_y = size
    sc.render.filepath = os.path.join(OUT, f"{name}.png")
    bpy.ops.render.render(write_still=True)


# ------------------------------------------------------------ yeni nesneler

def candle():
    wax = ps2.flat("ui-wax", (0.82, 0.74, 0.58), rough=0.6)
    holder = ps2.flat("ui-iron", (0.18, 0.16, 0.15), metal=0.7, rough=0.5)
    flame = ps2.flat("ui-flame", (1.0, 0.6, 0.2), emit=(1.0, 0.55, 0.15), strength=3.0)
    wick = ps2.flat("ui-wick", (0.05, 0.03, 0.02))
    o = [ps2.tube("dish", (0, 0, 0), (0, 0, 0.02), 0.09, 0.085, holder, seg=10),
         ps2.tube("candle", (0, 0, 0.02), (0, 0, 0.17), 0.035, 0.032, wax, seg=8)]
    for k, (x, z0, z1) in enumerate([(0.03, 0.16, 0.09), (-0.028, 0.15, 0.11), (0.0, 0.165, 0.07)]):
        o.append(ps2.tube(f"drip{k}", (x, -0.02, z0), (x * 1.05, -0.022, z1), 0.009, 0.006, wax, seg=4))
    o.append(ps2.tube("wick", (0, 0, 0.17), (0, 0, 0.19), 0.003, 0.003, wick, seg=3))
    o.append(ps2.spike("flame", (0, 0, 0.18), (0.005, 0, 0.26), 0.02, flame, seg=6))
    o.append(ps2.tube("handle", (0.085, 0, 0.012), (0.13, 0, 0.05), 0.008, 0.008, holder, seg=4))
    return o


def ledger():
    cover = ps2.flat("ui-cover", (0.32, 0.08, 0.05), rough=0.8)
    pages = ps2.flat("ui-pages", (0.86, 0.78, 0.6), rough=0.9)
    seal = ps2.flat("ui-seal", (0.62, 0.05, 0.03), rough=0.4)
    iron = ps2.flat("ui-iron2", (0.2, 0.18, 0.16), metal=0.7, rough=0.5)
    o = [ps2.box("cover", (0, 0, 0.1), (0.15, 0.035, 0.2), cover),
         ps2.box("pages", (0.006, -0.002, 0.1), (0.14, 0.03, 0.19), pages),
         ps2.box("front", (0, -0.019, 0.1), (0.15, 0.004, 0.2), cover)]
    for z in (0.03, 0.17):
        o.append(ps2.box(f"strap{z}", (0, -0.023, z), (0.152, 0.004, 0.018), iron))
    o.append(ps2.tube("seal", (0, -0.022, 0.1), (0, -0.034, 0.1), 0.035, 0.032, seal, seg=10))
    o.append(ps2.ball("sealmark", (0, -0.035, 0.1), (0.016, 0.004, 0.016), cover, seg=6, rings=3))
    return o


def hourglass():
    wood = ps2.flat("ui-wood", (0.3, 0.17, 0.08), rough=0.8)
    glass = ps2.flat("ui-glass", (0.75, 0.85, 0.9), rough=0.1)
    lava = ps2.flat("ui-lava", (1.0, 0.35, 0.05), emit=(1.0, 0.3, 0.03), strength=2.0)
    o = [ps2.tube("base", (0, 0, 0), (0, 0, 0.025), 0.08, 0.08, wood, seg=8),
         ps2.tube("top", (0, 0, 0.235), (0, 0, 0.26), 0.08, 0.08, wood, seg=8)]
    for k in range(3):
        a = k * 2 * math.pi / 3 + 0.4
        o.append(ps2.tube(f"post{k}", (math.cos(a) * 0.065, math.sin(a) * 0.065, 0.02),
                          (math.cos(a) * 0.065, math.sin(a) * 0.065, 0.24), 0.008, 0.008, wood, seg=4))
    o.append(ps2.tube("bulbB", (0, 0, 0.025), (0, 0, 0.13), 0.05, 0.008, glass, seg=10))
    o.append(ps2.tube("bulbT", (0, 0, 0.13), (0, 0, 0.235), 0.008, 0.05, glass, seg=10))
    o.append(ps2.tube("lavaB", (0, 0, 0.026), (0, 0, 0.07), 0.046, 0.03, lava, seg=10))
    o.append(ps2.tube("lavaT", (0, 0, 0.15), (0, 0, 0.19), 0.016, 0.036, lava, seg=10))
    o.append(ps2.tube("stream", (0, 0, 0.07), (0, 0, 0.15), 0.003, 0.003, lava, seg=4))
    return o


def head_of(objs):
    """Portre için müşterinin kafa örgüsü (rig'in HeadMesh'i) ve gövdenin üstü."""
    heads = [o for o in objs if o.name.startswith("HeadMesh")]
    return heads or objs


def main():
    os.makedirs(OUT, exist_ok=True)
    scene(160)
    shoot("soul", load("soul_jar"))
    scene(160)
    shoot("day", candle())
    scene(160)
    shoot("quota", ledger())
    scene(160)
    shoot("clock", hourglass())
    scene(160)
    shoot("strike", load("cursed_skull"))
    for p in ["soul_jar", "lava_potion", "cursed_skull", "matches", "scroll", "pepper"]:
        scene(160)
        shoot(f"item_{p}", load(p))
    for k in ["red_demon", "eye_beast", "hooded", "imp", "accountant", "skeleton", "glutton"]:
        scene(256)
        objs = load(k)
        heads = head_of(objs)
        bpy.context.view_layer.update()
        lo, hi = bbox(heads)
        # çerçeveye kafanın biraz altını da al (omuz başlangıcı), boynuzlar sığsın
        pad = (hi.z - lo.z) * 0.25
        frame = [o for o in heads]
        bpy.ops.mesh.primitive_cube_add(size=0.001, location=((lo.x + hi.x) / 2, (lo.y + hi.y) / 2, lo.z - pad))
        marker = bpy.context.active_object
        marker.hide_render = True
        shoot(f"portrait_{k}", frame + [marker], size=256, tilt=4.0, margin=1.1, warm=1.2)


if __name__ == "__main__":
    main()

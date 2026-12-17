"""Logo ve banner için ham sahneler: renders/banner_raw.png, renders/icon_raw.png,
renders/side_raw.png. PS2 görünümü ve yazı `tools/brand.py` ile eklenir.

Banner oyunun kendi kadrajıdır: tezgâhın arkasından bakılır, kızıl iblis
tezgâhta, öteki altı müşteri arkasında kuyrukta bekler.
"""

import math
import os
import sys

import bpy
from mathutils import Euler

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import lib  # noqa: E402


def load(name, loc, rot_z=0.0, scale=1.0):
    before = set(bpy.data.objects)
    bpy.ops.import_scene.gltf(filepath=os.path.join(lib.MODELS, f"{name}.glb"))
    for o in set(bpy.data.objects) - before:
        if o.parent is None:
            o.location = loc
            o.rotation_mode = "XYZ"
            o.rotation_euler = Euler((o.rotation_euler.x, o.rotation_euler.y, rot_z))
            o.scale = (scale,) * 3


def light(loc, energy, color, size=0.3):
    bpy.ops.object.light_add(type="POINT", location=loc)
    L = bpy.context.active_object
    L.data.energy = energy
    L.data.color = color
    L.data.shadow_soft_size = size
    return L


def bevy(x, y, z):
    """Oyun (Bevy) koordinatını Blender'a çevirir."""
    return (x, -z, y)


def scene(w, h, bg=(0.02, 0.005, 0.003)):
    lib.reset()
    sc = bpy.context.scene
    sc.render.engine = "BLENDER_EEVEE"
    sc.render.resolution_x, sc.render.resolution_y = w, h
    world = bpy.data.worlds.new("w")
    sc.world = world
    world.use_nodes = True
    bgn = world.node_tree.nodes["Background"]
    bgn.inputs[0].default_value = bg + (1,)
    bgn.inputs[1].default_value = 1.0
    sc.view_settings.view_transform = "Standard"
    return sc


def camera(loc, rot_deg, lens):
    bpy.ops.object.camera_add(location=loc, rotation=tuple(math.radians(a) for a in rot_deg))
    cam = bpy.context.active_object
    cam.data.lens = lens
    cam.data.clip_start = 0.05
    bpy.context.scene.camera = cam


def render(sc, name):
    os.makedirs(os.path.join(lib.ROOT, "renders"), exist_ok=True)
    sc.render.filepath = os.path.join(lib.ROOT, "renders", name)
    bpy.ops.render.render(write_still=True)


def shop_lights():
    """`src/world.rs` ışıklarının Blender karşılığı (güçler gözle ayarlı)."""
    for x, y, z in [(-2.6, 2.0, -5.5), (2.8, 2.0, -6.5), (-1.8, 2.0, -12.0), (2.6, 2.0, -13.0)]:
        light(bevy(x, y, z), 400, (1.0, 0.6, 0.3))
    for x, y, z, p in [(-5.0, 1.2, -5.5, 1500), (-7.0, 1.0, -12.0, 1500), (0.8, 2.0, -21.5, 1800), (6.5, 2.0, -17.0, 900)]:
        light(bevy(x, y, z), p, (1.0, 0.42, 0.12), 0.8)
    light(bevy(0.0, 2.6, -0.4), 160, (1.0, 0.72, 0.45), 0.1)  # tezgâh lambası
    light(bevy(0.0, 2.2, -4.0), 450, (1.0, 0.5, 0.25), 1.0)  # kuyruğu aydınlatan dolgu
    light(bevy(0.0, 1.6, 0.4), 60, (1.0, 0.7, 0.5), 0.5)  # ön dolgu


def queue_scene():
    load("cave", (0, 0, 0))
    load("shop", (0, 0, 0))
    # tezgâhtaki ürünler
    for name, x in [("soul_jar", -1.25), ("soul_jar", -1.1), ("lava_potion", -0.9), ("cursed_skull", -0.6),
                    ("pepper", 0.95), ("scroll", 0.7)]:
        load(name, bevy(x, 1.02, -0.62), rot_z=x * 2)
    # müşteriler: Bevy +z oyuncuya bakar; glb kökü zaten öyle döndürülmüş gelir
    load("red_demon", bevy(0.0, 0.0, -1.75))
    queue = [("imp", -1.75, -3.0), ("accountant", 1.85, -3.3), ("skeleton", -2.7, -4.4),
             ("glutton", 2.9, -4.9), ("eye_beast", -3.6, -5.8), ("hooded", 3.8, -6.4)]
    for name, x, z in queue:
        load(name, bevy(x, 0.0, z), rot_z=-x * 0.12)
    shop_lights()


def banner():
    sc = scene(1280, 640)
    queue_scene()
    camera(bevy(0.0, 1.62, 1.1), (88, 0, 0), 17)
    render(sc, "banner_raw.png")


def side():
    """Windows kurulum sihirbazının dikey resmi."""
    sc = scene(328, 628)
    queue_scene()
    camera(bevy(0.0, 1.55, 0.9), (88, 0, 0), 22)
    render(sc, "side_raw.png")


def icon():
    """Uygulama simgesi: kızıl iblisin yüzü, koyu kızıl zemin."""
    sc = scene(512, 512, bg=(0.06, 0.004, 0.002))
    load("red_demon", (0, 0, 0))
    light((0.0, -1.2, 2.2), 120, (1.0, 0.7, 0.45), 0.2)
    light((-0.9, 0.4, 2.0), 250, (1.0, 0.25, 0.05), 0.3)
    light((0.9, 0.4, 2.0), 250, (1.0, 0.25, 0.05), 0.3)
    light((0.0, -0.6, 1.3), 40, (1.0, 0.35, 0.1), 0.3)
    camera((0.0, -1.6, 2.1), (90, 0, 0), 62)
    render(sc, "icon_raw.png")


if __name__ == "__main__":
    banner()
    side()
    icon()

"""Elleri ve kavanozu oyundaki kamera açısından çeker: renders/eller.png"""
import math, os, sys
import bpy
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import lib  # noqa: E402
lib.reset()
sc = bpy.context.scene
sc.render.engine = "BLENDER_EEVEE"
sc.render.resolution_x, sc.render.resolution_y = 800, 600
w = bpy.data.worlds.new("w"); sc.world = w; w.use_nodes = True
w.node_tree.nodes["Background"].inputs[0].default_value = (0.3, 0.12, 0.05, 1)
bpy.ops.import_scene.gltf(filepath=os.path.join(lib.MODELS, "hands.glb"))
bpy.ops.import_scene.gltf(filepath=os.path.join(lib.MODELS, "soul_jar.glb"))
for o in bpy.context.selected_objects:
    if o.parent is None:
        o.location = (0.1, 0.45, -0.37)
bpy.ops.object.light_add(type="SUN", location=(0, 0, 2)); bpy.context.active_object.data.energy = 3
bpy.ops.object.camera_add(location=(0, 0, 0), rotation=(math.radians(90 - 8), 0, 0))
cam = bpy.context.active_object; cam.data.sensor_fit = "VERTICAL"; cam.data.angle = math.radians(70); sc.camera = cam
os.makedirs(os.path.join(lib.ROOT, "renders"), exist_ok=True)
sc.render.filepath = os.path.join(lib.ROOT, "renders", "eller.png")
bpy.ops.render.render(write_still=True)

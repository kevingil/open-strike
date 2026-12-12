"""blender --background --factory-startup --python tools/render_district_cards.py"""

from pathlib import Path

import bpy  # ty: ignore[unresolved-import]  # Bundled by Blender.
from mathutils import Vector  # ty: ignore[unresolved-import]  # Bundled by Blender.

ROOT = Path(__file__).resolve().parents[1] / "assets" / "maps"


def render(key, camera, target, sun):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    directory = ROOT / key
    bpy.ops.import_scene.gltf(filepath=str(directory / f"{key}.glb"))
    scene = bpy.context.scene
    scene.render.engine = "CYCLES"
    scene.cycles.samples = 12
    scene.cycles.max_bounces = 3
    scene.cycles.use_denoising = True
    scene.render.resolution_x, scene.render.resolution_y = 360, 640
    scene.render.resolution_percentage = 100
    scene.world = bpy.data.worlds.new("Sky")
    scene.world.use_nodes = True
    sky = scene.world.node_tree.nodes["Background"]
    sky.inputs[0].default_value = (0.27, 0.55, 1, 1)
    sky.inputs[1].default_value = 1.25
    scene.view_settings.look = "AgX - Medium High Contrast"
    bpy.ops.object.light_add(type="SUN")
    light = bpy.context.object
    light.rotation_euler = Vector(sun).to_track_quat("Z", "Y").to_euler()
    light.data.energy = 6.0
    light.data.color = (1, 0.82, 0.63)
    bpy.ops.object.camera_add(location=camera)
    scene.camera = bpy.context.object
    scene.camera.rotation_euler = (
        (Vector(target) - Vector(camera)).to_track_quat("-Z", "Y").to_euler()
    )
    scene.camera.data.lens = 23
    scene.render.filepath = str(directory / "card.png")
    bpy.ops.render.render(write_still=True)


render("inferno", (1.5, 21.1, 2.2), (-3.8, 31.5, 5.2), (0.57, -0.46, 1))
render("solstice", (0, -3.85, 3.2), (6, 10, 5.5), (-0.45, -0.46, 1))

"""Bake Inferno with blender -b --factory-startup -P tools/bake_inferno_probe.py.

Append -- mirage to bake the supplied Mirage map instead.
"""

import json
import sys
from math import pi
from pathlib import Path
from struct import pack
from tempfile import TemporaryDirectory

import bpy  # ty: ignore[unresolved-import]  # Blender's interpreter.
import numpy as np
from mathutils import Vector  # ty: ignore[unresolved-import]

ASSETS = Path(__file__).resolve().parents[1] / "assets"


def panorama(model, eye, direction):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(model))
    if model.stem == "mirage":
        bpy.ops.import_scene.gltf(filepath=str(ASSETS / "maps/de_mirage/details.glb"))
    scene = bpy.context.scene
    scene.render.engine = "CYCLES"
    scene.cycles.samples = 12
    scene.cycles.max_bounces = 3
    scene.cycles.use_denoising = True
    scene.world = bpy.data.worlds.new("Courtyard")
    scene.world.use_nodes = True
    sky = scene.world.node_tree.nodes["Background"]
    sky.inputs[0].default_value = (0.27, 0.55, 1.0, 1.0)
    sky.inputs[1].default_value = 1.25
    bpy.ops.object.light_add(type="SUN")
    sun = bpy.context.object
    # Blender (X,Y,Z) = game (X,-Z,Y). Panorama faces game -Z at its center.
    sx, sy, sz = direction
    sun.rotation_euler = Vector((sx, -sz, sy)).to_track_quat("Z", "Y").to_euler()
    sun.data.energy = 6.0
    sun.data.color = (1, 0.82, 0.63)
    x, y, z = eye
    bpy.ops.object.camera_add(location=(x, -z, y), rotation=(pi / 2, 0, 0))
    scene.camera = bpy.context.object
    scene.camera.data.type = "PANO"
    scene.camera.data.panorama_type = "EQUIRECTANGULAR"
    scene.render.resolution_x, scene.render.resolution_y = 1024, 512
    scene.render.resolution_percentage = 100
    scene.render.image_settings.file_format = "OPEN_EXR"
    with TemporaryDirectory() as folder:
        scene.render.filepath = str(Path(folder) / "probe.exr")
        bpy.ops.render.render(write_still=True)
        image = bpy.data.images.load(scene.render.filepath)
        pixels = np.empty((512, 1024, 4), dtype=np.float32)
        image.pixels.foreach_get(pixels.ravel())
        return pixels[:, :, :3]


def directions(side):
    # Face order and Z flip match Bevy's environment_map.wgsl sampling.
    v, u = (np.indices((side, side), dtype=np.float32) + 0.5) * (2 / side) - 1
    w = np.ones_like(u)
    faces = [(w, -v, u), (-w, -v, -u), (u, w, -v), (u, -w, v), (u, -v, -w), (-u, -v, w)]
    rays = np.stack(faces, axis=0).transpose((0, 2, 3, 1))
    return rays / np.linalg.norm(rays, axis=-1, keepdims=True)


def desert_sky(side):
    """Thin cloud banks projected onto a plane above a dusty horizon."""
    rays = directions(side)
    x, y, z = np.moveaxis(rays, -1, 0)
    altitude = y.clip(0, 1)
    haze = np.exp(-4.5 * altitude)[..., None]
    blue = np.array([0.065, 0.27, 0.64])
    horizon = np.array([1.25, 1.19, 1.05])
    sky = blue + (horizon - blue) * haze
    sun = np.array([0.35, 1, 0.4])
    cosine = (rays @ (sun / np.linalg.norm(sun))).clip(0, 1)
    sky += (cosine**12 * 0.66 + cosine**600 * 9)[..., None] * [1, 0.88, 0.64]
    rng = np.random.default_rng(4182)
    u, v = x / (0.22 + altitude), 2 * z / (0.22 + altitude)
    field = np.zeros_like(y)
    for i in range(7):
        grid = rng.standard_normal((256, 256))
        row, col = np.floor(u).astype(int), np.floor(v).astype(int)
        a, b = u - row, v - col
        a, b = a * a * (3 - 2 * a), b * b * (3 - 2 * b)
        left = (1 - b) * grid[row % 256, col % 256] + b * grid[
            row % 256, (col + 1) % 256
        ]
        right = (1 - b) * grid[(row + 1) % 256, col % 256] + b * grid[
            (row + 1) % 256, (col + 1) % 256
        ]
        field += ((1 - a) * left + a * right) * 0.58**i
        u, v = u * 1.64 + v * 1.21, v * 1.64 - u * 1.21
    veil = (field - 0.32).clip(0, 1) * 0.5 * (altitude * 6).clip(0, 1)
    return sky + veil[..., None] * (np.array([1.6, 1.54, 1.42]) - sky)


def sample(sky, rays):
    x, y, z = np.moveaxis(rays, -1, 0)
    u = (np.arctan2(x, -z) / (2 * pi) + 0.5) * sky.shape[1]
    v = (np.arcsin(np.clip(y, -1, 1)) / pi + 0.5) * sky.shape[0]
    return sky[
        np.minimum(v.astype(int), sky.shape[0] - 1), u.astype(int) % sky.shape[1]
    ]


def convolve(sky, side, roughness=None):
    normals = directions(side)
    if roughness == 0:
        return sample(sky, normals)
    # Cosine-weighted diffuse or GGX half vectors with view along the normal.
    tangent = np.cross(normals, np.array([0, 1, 0], dtype=np.float32))
    tangent /= np.linalg.norm(tangent, axis=-1, keepdims=True).clip(min=1e-7)
    tangent[np.abs(normals[..., 1]) == 1] = [1, 0, 0]
    bitangent = np.cross(normals, tangent)
    count = 512 if side <= 16 else 96
    total = np.zeros_like(normals)
    weight = 0.0
    for i in range(count):
        t = (i + 0.5) / count
        phi = i * pi * (3 - 5**0.5)
        if roughness is None:
            cosine, w = (1 - t) ** 0.5, 1.0
        else:
            cosine = 2 * (1 - t) / (1 - t + t * roughness**4) - 1
            if cosine <= 0:
                break
            w = cosine
        ring = np.cos(phi) * tangent + np.sin(phi) * bitangent
        rays = cosine * normals + (1 - cosine**2) ** 0.5 * ring
        total += sample(sky, rays) * w
        weight += w
    return total / weight


def write_cube(filename, levels):
    """Uncompressed linear VK_FORMAT_R16G16B16A16_SFLOAT cubemap in KTX2."""
    size = levels[0].shape[1]
    # Basic data format descriptor, four signed float samples in an 8-byte texel.
    dfd = pack("<IIHH4BIQ", 92, 0, 2, 88, 1, 1, 1, 0, 0, 8)
    for i, channel in enumerate((0, 1, 2, 15)):
        dfd += pack("<HBBIff", 16 * i, 15, 0xC0 | channel, 0, -1, 1)
    offset = 80 + len(levels) * 24
    header = b"\xabKTX 20\xbb\r\n\x1a\n" + pack(
        "<13I2Q",
        97,
        2,
        size,
        size,
        0,
        0,
        6,
        len(levels),
        0,
        offset,
        len(dfd),
        0,
        0,
        0,
        0,
    )
    # Store smaller levels first, index the largest first.
    offset += len(dfd) + 4
    indices, blocks = [], []
    for level in reversed(levels):
        rgba = np.ones((*level.shape[:-1], 4), dtype="<f2")
        rgba[:, :, :, :3] = level
        indices.append(pack("<3Q", offset, rgba.nbytes, rgba.nbytes))
        blocks.append(rgba.tobytes())
        offset += rgba.nbytes
    filename.write_bytes(
        header + b"".join(reversed(indices)) + dfd + bytes(4) + b"".join(blocks)
    )


if __name__ == "__main__":
    args = sys.argv[sys.argv.index("--") + 1 :] if "--" in sys.argv else []
    if args == ["mirage"]:
        output = ASSETS / "maps/de_mirage"
        write_cube(output / "sky.ktx2", [desert_sky(256)])
        manifest = ASSETS / "generated/menu/mirage-manifest.json"
        x, y, z = json.loads(manifest.read_text())["source_anchor"]
        sky = panorama(ASSETS / "generated/mirage.glb", (x, y + 1.8, z), (0.35, 1, 0.4))
    elif args in ([], ["inferno"]):
        output = ASSETS / "maps/inferno"
        sky = panorama(output / "inferno.glb", (-2, 2, -22), (0.57, 1, 0.46))
    else:
        raise ValueError("Expected -- inferno or -- mirage")
    write_cube(
        output / "specular.ktx2", [convolve(sky, 128 >> i, i / 7) for i in range(8)]
    )
    # The map's existing ambient fill supplies most diffuse light.
    write_cube(output / "diffuse.ktx2", [convolve(sky, 16) * 0.12])

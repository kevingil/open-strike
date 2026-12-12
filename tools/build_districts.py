"""Bake Open Strike's original districts. Run with Python 3.9+, numpy and Pillow.

Geometry uses metres, Y up. Static triangle meshes double as Rapier colliders.
"""

import io
import json
import struct
from collections import defaultdict
from math import cos, pi, sin
from pathlib import Path

import inferno
from district_materials import surface
import village_plan
import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parents[1] / "assets" / "maps"


# Linear tints multiply the same neutral material maps within each GLB.
FINISH = {
    "plaster": ("lime", [1, 0.87, 0.64]),
    "ochre": ("lime", [1, 0.54, 0.26]),
    "rose": ("lime", [0.9, 0.31, 0.17]),
    "blue": ("lime", [0.13, 0.42, 0.53]),
    "stone": ("ashlar", [0.63, 0.54, 0.42]),
    "marble": ("travertine", [1, 0.93, 0.79]),
    "street": ("flagstone", [0.56, 0.52, 0.46]),
    "sand": ("flagstone", [0.89, 0.72, 0.49]),
    "roof": ("tile", [0.63, 0.15, 0.052]),
    "ceramic": ("tile", [0.05, 0.41, 0.4]),
    "shutter": ("timber", [0.043, 0.19, 0.17]),
    "oak": ("timber", [0.55, 0.32, 0.17]),
    "door": ("timber", [0.23, 0.1, 0.045]),
    "iron": (None, [0.04, 0.05, 0.062]),
    "glass": ("glass", [0.38, 0.51, 0.61]),
    "leaf": ("foliage", [0.087, 0.21, 0.045]),
    "sage": ("foliage", [0.23, 0.38, 0.068]),
    "copper": (None, [0.52, 0.18, 0.055]),
    "stream": (None, [0.50, 0.78, 0.84]),
    "water": (None, [0.12, 0.40, 0.44]),
    "ivory": (None, [0.91, 0.84, 0.64]),
    "scarlet": (None, [0.74, 0.045, 0.022]),
    "orange": (None, [0.96, 0.28, 0.018]),
    "chalk": (None, [0.019, 0.052, 0.044]),
    "lamp": (None, [1, 0.67, 0.26]),
    "brass": (None, [0.81, 0.45, 0.11]),
}


class District:
    def __init__(self, name):
        self.name = name
        self.path = ROOT / name
        self.path.mkdir(parents=True, exist_ok=True)
        self.desert = name == "solstice"
        self.faces = defaultdict(list)
        self.art: dict[str, bytes] = {}
        self.rng = np.random.default_rng(270 if self.desert else 172)

    def box(self, material, x, y, z, w, h, d):
        """Centre in plan, height measured from the bottom."""
        a, b, c, e, f = x - w / 2, x + w / 2, z - d / 2, z + d / 2, y + h
        self.faces[material].extend(
            [
                [(a, y, e), (b, y, e), (b, f, e), (a, f, e)],
                [(b, y, c), (a, y, c), (a, f, c), (b, f, c)],
                [(b, y, e), (b, y, c), (b, f, c), (b, f, e)],
                [(a, y, c), (a, y, e), (a, f, e), (a, f, c)],
                [(a, f, e), (b, f, e), (b, f, c), (a, f, c)],
                [(a, y, c), (b, y, c), (b, y, e), (a, y, e)],
            ]
        )

    def lathe(self, material, x, z, profile, segments=16):
        for i in range(segments):
            a, b = (i * 2 * pi / segments, (i + 1) * 2 * pi / segments)
            for (low, r), (high, s) in zip(profile, profile[1:]):
                self.faces[material].append(
                    [
                        (x + r * cos(b), low, z + r * sin(b)),
                        (x + r * cos(a), low, z + r * sin(a)),
                        (x + s * cos(a), high, z + s * sin(a)),
                        (x + s * cos(b), high, z + s * sin(b)),
                    ]
                )

    def arch(self, x, z, radius, bottom, depth, floor=0):
        for i in range(16):

            def ring(t, r, side):
                return x + r * cos(t), bottom + r * sin(t), z + side * depth / 2

            a, b = i * pi / 16, (i + 1) * pi / 16
            r, s = radius, radius + 0.42
            stone = "stone" if i % 2 else "marble"
            for side in [-1, 1]:
                face = [
                    ring(a, r, side),
                    ring(a, s, side),
                    ring(b, s, side),
                    ring(b, r, side),
                ]
                self.faces[stone].append(face if side == 1 else face[::-1])
            self.faces[stone].extend(
                [
                    [ring(a, r, -1), ring(a, r, 1), ring(b, r, 1), ring(b, r, -1)],
                    [ring(a, s, 1), ring(a, s, -1), ring(b, s, -1), ring(b, s, 1)],
                ]
            )
        for dx in (-radius - 0.21, radius + 0.21):
            self.box("marble", x + dx, floor, z, 0.42, bottom - floor, depth)
            for y in [floor, bottom - 0.16]:
                self.box("stone", x + dx, y, z, 0.62, 0.18, depth + 0.18)

    def house(self, x, z, w, d, h, material):
        self.box(material, x, 0, z, w, h, d)
        self.box("stone", x, 0, z, w + 0.12, 0.63, d + 0.12)
        self.box("marble", x, h - 0.28, z, w + 0.3, 0.25, d + 0.3)
        if self.desert:
            for sign in [-1, 1]:
                self.box(material, x, h, z + sign * (d / 2 - 0.08), w, 0.53, 0.16)
                self.box(material, x + sign * (w / 2 - 0.08), h, z, 0.16, 0.53, d)
            self.box("ceramic", x, h - 0.53, z, w + 0.12, 0.2, d + 0.12)
        else:
            top = h + min(2, d * 0.22)
            a, b = x - w / 2 - 0.37, x + w / 2 + 0.37
            for sign in [-1, 1]:
                edge = z + sign * (d / 2 + 0.35)
                roof = [(a, h, edge), (b, h, edge), (b, top, z), (a, top, z)]
                self.faces["roof"].append(roof if sign == 1 else roof[::-1])
                self.box("door", x, h - 0.12, edge, b - a, 0.14, 0.14)
                # Make the gable end as a trapezoid capped by the ridge beam.
                end = x + sign * w / 2
                face = [
                    (end, h, z + d / 2),
                    (end, h, z - d / 2),
                    (end, top, z - 0.05),
                    (end, top, z + 0.05),
                ]
                self.faces[material].append(face if sign == 1 else face[::-1])
            self.box("roof", x, top - 0.04, z, w + 0.8, 0.14, 0.16)
            self.box("stone", x + w / 4, h, z, 0.65, top - h + 0.9, 0.72)
            self.box("roof", x + w / 4, top + 0.9, z, 0.86, 0.14, 0.91)

        for side in range(4):
            sign = 1 if side < 2 else -1
            length = d if side % 2 else w

            def detail(mat, offset, y, out, width, height, thickness):
                if side % 2:
                    self.box(
                        mat,
                        x + sign * (w / 2 + out),
                        y,
                        z + offset,
                        thickness,
                        height,
                        width,
                    )
                else:
                    self.box(
                        mat,
                        x + offset,
                        y,
                        z + sign * (d / 2 + out),
                        width,
                        height,
                        thickness,
                    )

            n = max(1, int(length / 3.5))
            for i in range(n):
                u = ((i + 0.5) / n - 0.5) * length
                if i == n // 2:
                    detail("door", u, 0, 0.09, 1.57, 2.55, 0.12)
                    detail("iron", u, 0, 0.16, 0.035, 2.55, 0.05)
                    detail("marble", u, 2.55, 0.1, 1.95, 0.17, 0.36)
                    for offset in [-0.83, 0.83]:
                        detail("stone", u + offset, 0, 0.085, 0.15, 2.55, 0.2)
                for row in range(int((h - 2.7) / 2.9)):
                    base = 3.37 + row * 2.9
                    detail("glass", u, base, 0.04, 1.24, 1.58, 0.11)
                    detail("marble", u, base - 0.14, 0.16, 1.64, 0.14, 0.46)
                    detail("oak", u, base, 0.105, 0.065, 1.58, 0.065)
                    detail("oak", u, base + 0.96, 0.105, 1.22, 0.065, 0.065)
                    for offset in [-0.95, 0.95]:
                        detail("shutter", u + offset, base, 0.06, 0.54, 1.58, 0.12)
                    if row == 0 and (i + side) % 3 == 0:
                        detail("stone", u, base - 0.29, 0.47, 2.34, 0.23, 1.05)
                        detail("iron", u, base + 0.69, 0.95, 2.25, 0.065, 0.06)
                        for k in range(9):
                            detail(
                                "iron",
                                u + k * 0.27 - 1.08,
                                base - 0.07,
                                0.95,
                                0.044,
                                0.76,
                                0.044,
                            )

    def crate(self, x, z, levels=1):
        for y in range(levels):
            self.box("oak", x, y * 1.27, z, 1.56, 1.25, 1.56)
            for sign in [-1, 1]:
                self.box("iron", x + sign * 0.55, y * 1.27, z, 0.075, 1.27, 1.58)
                self.box("door", x, y * 1.27 + 0.54 + sign * 0.49, z, 1.61, 0.14, 1.61)

    def plant(self, x, z):
        if not self.desert:
            # Overlapping whorls give each cypress an uneven, tapered outline.
            self.lathe("door", x, z, [(0, 0.19), (2.2, 0.12)], 10)
            top = self.rng.uniform(6.3, 7.6)
            for layer in range(14):
                t = layer / 14
                low = 0.67 + (top - 0.67) * t
                radius = (0.79 - 0.63 * t**2) * self.rng.uniform(0.88, 1.05)
                self.lathe(
                    "leaf" if layer % 4 else "sage",
                    x + self.rng.uniform(-0.08, 0.08),
                    z + self.rng.uniform(-0.08, 0.08),
                    [
                        (low, radius * 0.58),
                        (low + 0.18, radius),
                        (low + 0.67, radius * 0.9),
                        (low + 1.06, 0.02),
                    ],
                    12,
                )
            return
        self.lathe("door", x, z, [(0, 0.28), (5.6, 0.18), (6, 0.44)], 10)
        for i in range(15):
            a = i * 2 * pi / 15
            dx, dz = cos(a), sin(a)
            reach = 2.1 + self.rng.random()
            lift = self.rng.uniform(-1.1, 1.8)

            def end(t, side):
                r = reach * t
                across = side * (0.018 + 0.34 * sin(t * pi))
                return (
                    x + dx * r - dz * across,
                    6 + lift * t + 0.87 * sin(t * pi),
                    z + dz * r + dx * across,
                )

            for j in range(10):
                a1, b1 = j / 10, (j + 1) / 10
                self.faces["sage" if i % 3 == 0 else "leaf"].append(
                    [end(a1, -1), end(a1, 1), end(b1, 1), end(b1, -1)]
                )
                for side in (-1, 1):
                    if j == 9:
                        continue
                    tip = end(b1, side)
                    span = 0.38 * sin(pi * b1)
                    self.faces["leaf"].append(
                        [
                            end(a1, side),
                            tip,
                            (
                                tip[0] - dz * side * span + dx * 0.29,
                                tip[1] - span,
                                tip[2] + dx * side * span + dz * 0.29,
                            ),
                            (
                                tip[0] - dz * side * span,
                                tip[1] - span,
                                tip[2] + dx * side * span,
                            ),
                        ]
                    )

    def bunting(self, left, right, z, y):
        for i in range(32):

            def point(t, dy=0):
                return left + (right - left) * t, y - 1.24 * sin(pi * t) + dy, z

            a, b = i / 32, (i + 1) / 32
            self.faces["iron"].append(
                [point(a), point(b), point(b, 0.03), point(a, 0.03)]
            )
            if i % 2:
                self.faces[("rose", "plaster", "blue")[i % 3]].append(
                    [
                        point(a),
                        point(a + 0.011, -0.51),
                        point(b - 0.011, -0.51),
                        point(b),
                    ]
                )

    def district(self):
        if not self.desert:
            inferno.village(self)
            return
        self.box("sand", 0, -0.32, 0, 46, 0.32, 56)
        # Continuous perimeter behind varied frontages.
        for sign in (-1, 1):
            self.box("stone", sign * 22, 0, 0, 1, 6, 56)
            self.box("stone", 0, 0, sign * 27, 44, 6, 1)
            for i in range(5):
                self.house(
                    sign * 22,
                    10.6 * (i - 2),
                    float(self.rng.integers(5, 10)),
                    10.58,
                    float(self.rng.integers(6, 13)),
                    self.rng.choice(
                        ["plaster", "ochre", "blue" if self.desert else "rose"]
                    ),
                )
            for i in range(3):
                self.house(
                    12 * (i - 1),
                    sign * 27,
                    11.98,
                    6,
                    float(self.rng.integers(7, 13)),
                    ["ochre", "plaster", "rose"][i],
                )
        self.house(-8, -9, 7, 10, 7, "ochre")
        self.house(8, -13, 9, 7, 9, "plaster")
        self.house(-10, 10, 6, 12, 9, "blue")
        self.house(7, 9, 9, 7, 6, "ochre")
        self.house(10, -2, 5, 6, 7, "rose")
        self.lathe(
            "ceramic",
            8,
            -13,
            [(9, 3.1)]
            + [
                (9 + 3.1 * sin(i * pi / 16), 3.1 * cos(i * pi / 16))
                for i in range(1, 8)
            ]
            + [(12.1, 0.1)],
            32,
        )
        self.box("brass", 8, 12, -13, 0.12, 1.55, 0.12)
        self.house(-10, 13, 4, 4, 16, "plaster")
        self.lathe("ceramic", -10, 13, [(16, 2.08), (18, 0.12)])
        for x in (-10.16, -5.08, 0, 5.08):
            self.arch(x, -3.1, 2, 2.8, 1.1)
        self.arch(0, 15, 2.25, 2.7, 1.8)
        self.arch(-0.5, -17.5, 2, 2.7, 1.8)
        for x, z in [(14, 3), (-13, -4), (-5, 13), (4, -8), (-14, 19), (13, -19)]:
            self.plant(x, z)
        self.bunting(-18, 18, 4.4, 6)
        self.bunting(-18, 18, -7, 6.5)
        self.box("ceramic", -5, 0, 0, 3.2, 0.99, 3.2)
        self.box("marble", -5, 0.99, 0, 3.5, 0.15, 3.5)
        self.lathe(
            "marble", -5, 0, [(1.13, 0.54), (2.66, 0.26), (3.2, 1.22), (3.37, 1.22)]
        )
        crates = [
            (1, 18, 2),
            (-8, 19, 1),
            (10, 16, 2),
            (1, 7, 1),
            (-15, 2, 2),
            (4, 0, 2),
            (16, -7, 1),
            (-1, -12, 2),
            (-9, -17, 1),
            (7, -19, 1),
        ]
        for x, z, n in crates:
            self.crate(x, z, n)
            if n > 1:
                self.crate(x + 1.75, z)

    def bake(self, filename=None):
        data = bytearray()
        views, accessors, images, materials, primitives = [], [], [], [], []
        maps = {}

        def view(buf):
            data.extend(bytes(-len(data) % 4))
            views.append({"buffer": 0, "byteOffset": len(data), "byteLength": len(buf)})
            data.extend(buf)
            return len(views) - 1

        def accessor(array, type_name):
            values = array.reshape((-1, array.shape[-1]))
            packed = values.astype("<u4" if type_name == "SCALAR" else "<f4")
            entry = {
                "bufferView": view(packed.tobytes()),
                "componentType": 5125 if type_name == "SCALAR" else 5126,
                "count": len(values),
                "type": type_name,
            }
            if type_name == "VEC3":
                entry.update(
                    min=packed.min(axis=0).tolist(), max=packed.max(axis=0).tolist()
                )
            accessors.append(entry)
            return len(accessors) - 1

        for material, faces in self.faces.items():
            kind, tint = (None, [1, 1, 1]) if material in self.art else FINISH[material]
            if filename == "hen":
                kind = None
            pbr: dict[str, object] = {
                "baseColorFactor": [*tint, 1],
                "metallicFactor": 0.62 if material in ("iron", "brass") else 0,
                "roughnessFactor": 0.28
                if material in ("glass", "ceramic", "brass")
                else 0.82,
            }
            spec = {"name": material, "pbrMetallicRoughness": pbr, "doubleSided": True}
            if material in self.art:
                pbr["baseColorTexture"] = {"index": len(images)}
                images.append(
                    {"bufferView": view(self.art[material]), "mimeType": "image/png"}
                )
                if material == "screen":
                    spec["alphaMode"] = "MASK"
                    spec["emissiveTexture"] = pbr["baseColorTexture"]
                    spec["emissiveFactor"] = [1, 1, 1]
            if material == "stream":
                spec["alphaMode"] = "BLEND"
                pbr.update(
                    baseColorFactor=[*tint, 0.43],
                    roughnessFactor=0.085,
                    metallicFactor=0.48,
                )
            if material == "lamp":
                spec["emissiveFactor"] = [1, 0.68, 0.36]
            if material in ("glass", "water"):
                pbr["roughnessFactor"] = 0.12
                pbr["metallicFactor"] = 0.93 if material == "glass" else 0.78
            if kind:
                if kind not in maps:
                    maps[kind] = len(images)
                    for pixels in surface(kind, 129 + len(maps)):
                        png = io.BytesIO()
                        Image.fromarray(np.clip(pixels, 0, 255).astype("uint8")).save(
                            png, format="PNG"
                        )
                        images.append(
                            {
                                "bufferView": view(png.getvalue()),
                                "mimeType": "image/png",
                            }
                        )
                pbr["baseColorTexture"] = {"index": maps[kind]}
                spec["normalTexture"] = {"index": maps[kind] + 1}
            materials.append(spec)
            pts = np.array(faces)
            along = pts[:, 1] - pts[:, 0]
            up = pts[:, 3] - pts[:, 0]
            normal = np.cross(along, up)
            normal /= np.linalg.norm(normal, axis=1)[:, None]
            tangent = along / np.linalg.norm(along, axis=1)[:, None]
            # glTF's V axis points down. Project in metres to keep texel density consistent.
            axes = np.stack((tangent, np.cross(tangent, normal)), axis=2)
            coords = pts @ axes / 3
            if material in self.art:
                coords = np.tile([[0, 1], [1, 1], [1, 0], [0, 0]], (len(pts), 1, 1))
            tangent = np.column_stack((tangent, -np.ones(len(pts))))
            indices = (
                np.arange(len(pts))[:, None] * 4 + np.array([0, 1, 2, 0, 2, 3])
            ).reshape((-1, 1))
            attrs = {
                "POSITION": accessor(pts, "VEC3"),
                "NORMAL": accessor(normal.repeat(4, axis=0), "VEC3"),
                "TANGENT": accessor(tangent.repeat(4, axis=0), "VEC4"),
                "TEXCOORD_0": accessor(coords, "VEC2"),
            }
            primitives.append(
                {
                    "attributes": attrs,
                    "indices": accessor(indices, "SCALAR"),
                    "material": len(materials) - 1,
                }
            )
        data.extend(bytes(-len(data) % 4))
        doc = {
            "asset": {"version": "2.0", "generator": "Open Strike Districts"},
            "scene": 0,
            "scenes": [{"nodes": [0]}],
            "nodes": [{"mesh": 0, "name": self.name}],
            "meshes": [{"primitives": primitives}],
            "accessors": accessors,
            "bufferViews": views,
            "buffers": [{"byteLength": len(data)}],
            "materials": materials,
            "images": images,
            "textures": [{"source": i} for i in range(len(images))],
        }
        header = json.dumps(doc, allow_nan=False, separators=(",", ":")).encode()
        header += b" " * (-len(header) % 4)
        with (self.path / f"{filename or self.name}.glb").open("wb") as out:
            out.write(
                struct.pack(
                    "<4sIII4s",
                    b"glTF",
                    2,
                    28 + len(header) + len(data),
                    len(header),
                    b"JSON",
                )
            )
            out.write(header)
            out.write(struct.pack("<I4s", len(data), b"BIN\0"))
            out.write(data)

    def config(self):
        # Interleave team spawns for local free-for-all.
        starts = [
            (0, 22),
            (0, -22),
            (-13, 20),
            (13, -21),
            (14, 21),
            (-14, -21),
            (-16, 10),
            (16, -3),
        ]
        destinations = [
            (0, 0),
            (-15, -11),
            (15, 10),
            (-2, 6),
            (0, -9),
            (-15, 0),
            (15, -14),
            (0, 20),
            (0, -20),
        ]
        names = [
            "Arcade",
            "Spice Lane",
            "Dyers",
            "Silk Hall",
            "Oasis",
            "West Gate",
            "Dome",
            "South",
            "North",
        ]
        objectives = ""
        if not self.desert:
            names = list(village_plan.LOCATIONS)
            destinations = list(village_plan.LOCATIONS.values())
            objectives = "\n    objective_destinations: Some((0, 1)),"
            starts = village_plan.STARTS
        yaw = (0.0, 180.0) if self.desert else (-119.0, 38.0)
        max_x, max_z = (21.0, 25.2) if self.desert else (47.0, 46.0)

        def point(x, z):
            return f"(x: {x:.1f}, y: 0.0, z: {z:.1f})"

        spawns = "\n".join(
            f"        (position: {point(x, z)}, rotation: {yaw[i % 2]}, team: Some({'Defender' if i % 2 else 'Attacker'})),"
            for i, (x, z) in enumerate(starts)
        )
        nav = "\n".join(f"        (position: {point(x, z)})," for x, z in destinations)
        callouts = "\n".join(
            f'        (name: "{name}", position: {point(x, z)}, radius: 10.0),'
            for name, (x, z) in zip(names, destinations)
        )
        (self.path / "config.map.ron").write_text(f"""(
    name: "{self.name.title()}",
    model: "{self.name}.glb",
    transform: (position: {point(0, 0)}, scale: 1.0),
    lighting: (
        ambient_color: (r: 0.85, g: 0.90, b: 1.0),
        ambient_brightness: {5100.0 if self.desert else 6600.0},
        point_lights: [],
        directional_lights: [(
            direction: (x: {-0.45 if self.desert else 0.57}, y: 1.0, z: 0.46),
            color: (r: 1.0, g: 0.91, b: {0.74 if self.desert else 0.80}),
            illuminance: {86000.0 if self.desert else 78000.0},
            shadows: true,
        )],
    ),
    camera: (exposure_ev100: {13.6 if self.desert else 13.25}, fov: 90.0),
    fog: Some((color: (r: 0.86, g: 0.83, b: 0.76, a: 1.0), density: 0.003)),
    post_process: (bloom_intensity: 0.02, tonemapping: TonyMcMapface),
    clear_color: Some((r: 0.54, g: 0.76, b: 0.93)),
    spawn_points: [
{spawns}
    ],
    navigation_bounds: Some(((x: {-max_x}, y: -0.2, z: {-max_z}), (x: {max_x}, y: 1.0, z: {max_z}))),
    navigation: [
{nav}
    ],
    patrol_destinations: [0, 1, 2, 3, 4, 5, 6],{objectives}
    callouts: [
{callouts}
    ],
)
""")


if __name__ == "__main__":
    for key in ("inferno", "solstice"):
        scene = District(key)
        scene.district()
        scene.bake()
        scene.config()
        if key == "inferno":
            hen = District(key)
            inferno.hen(hen)
            hen.bake("hen")
            inferno.chimes(scene.path / "bells.wav")

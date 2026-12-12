"""Festa delle Campane. All coordinates in metres in the village street plan."""

from collections import defaultdict
from contextlib import contextmanager
import io
from math import hypot
import village_plan
import wave
from math import cos, sin, pi
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFont

TOOLS = Path(__file__).resolve().parent
ASSETS = TOOLS.parent / "assets"


def placard(s, title, x, y, z, width, height, facing=1, color="#742823", ink="#ffedd1"):
    """A painted enamel sign or a framed picture on a north/south wall."""
    if title not in s.art:
        w, h = 512, max(64, int(512 * height / width))
        im = Image.new("RGB", (w, h), color)
        draw = ImageDraw.Draw(im)
        draw.rectangle((5, 5, w - 6, h - 6), outline=ink, width=3)
        font = ASSETS / "fonts/RobotoCondensed.ttf"
        size = ImageFont.truetype(str(font), 100).getlength(title)
        face = ImageFont.truetype(str(font), int(min(h * 0.72, 45000 / size)))
        draw.text(
            (w / 2, h / 2), title, fill=ink, font=face, anchor="mm", stroke_width=1
        )
        buf = io.BytesIO()
        im.save(buf, format="PNG")
        s.art[title] = buf.getvalue()
    a, b = x - facing * width / 2, x + facing * width / 2
    s.faces[title].append(
        [(a, y, z), (b, y, z), (b, y + height, z), (a, y + height, z)]
    )


def oval(s, material, x, y, z, rx, ry, rz, n=10):
    """Ellipsoid with tiny flat polar caps, avoiding degenerate tangent frames."""

    def point(angle, lat):
        return (
            x + rx * cos(angle) * cos(lat),
            y + ry * sin(lat),
            z + rz * sin(angle) * cos(lat),
        )

    for i in range(n):
        a, b = 2 * pi * i / n, 2 * pi * (i + 1) / n
        for j in range(6):
            low, high = (j - 3) * 0.52, (j - 2) * 0.52
            s.faces[material].append(
                [point(b, low), point(a, low), point(a, high), point(b, high)]
            )


def hen(s):
    oval(s, "ivory", 0, 0.22, 0, 0.132, 0.15, 0.203, 16)
    oval(s, "ivory", 0, 0.335, 0.13, 0.084, 0.155, 0.082)
    oval(s, "ivory", 0, 0.46, 0.155, 0.074, 0.08, 0.076)
    oval(s, "orange", 0, 0.452, 0.235, 0.036, 0.022, 0.052)
    oval(s, "scarlet", 0, 0.40, 0.218, 0.02, 0.042, 0.022)
    for i in range(3):
        oval(s, "scarlet", 0, 0.529, 0.12 + 0.032 * i, 0.017, 0.034, 0.019)
    for side in [-1, 1]:
        oval(s, "glass", side * 0.066, 0.479, 0.18, 0.012, 0.012, 0.012)
        oval(s, "ochre", side * 0.113, 0.23, -0.028, 0.036, 0.093, 0.145)
        oval(s, "iron", side * 0.04, 0.303, -0.17, 0.051, 0.12, 0.056)
        s.box("orange", side * 0.046, 0.0, -0.017, 0.017, 0.164, 0.018)
        s.box("orange", side * 0.046, 0.0, 0.02, 0.024, 0.016, 0.095)


def chimes(path):
    rate = 24000
    t = np.arange(5 * rate) / rate
    mix = np.zeros_like(t)
    for start, freq in [(0.0, 523.25), (0.56, 659.26), (1.17, 392.0), (2.0, 784.0)]:
        u = np.maximum(t - start, 0)
        for ratio, amp, decay in [
            (1, 1, 1.7),
            (2.01, 0.35, 2.5),
            (2.72, 0.17, 3.2),
            (4.08, 0.1, 4.5),
        ]:
            mix += (
                amp
                * np.sin(2 * pi * freq * ratio * u)
                * np.exp(-decay * u)
                * np.minimum(1, u * 150)
            )
    with wave.open(str(path), "wb") as out:
        out.setparams((1, 2, rate, 0, "NONE", ""))
        out.writeframes((mix * (27000 / np.max(np.abs(mix)))).astype("<i2").tobytes())


def barrel(s, x, z):
    s.lathe("oak", x, z, [(0, 0.39), (0.52, 0.46), (1.05, 0.39), (1.05, 0.008)], 16)
    for y, r in [(0.08, 0.41), (0.48, 0.47), (0.92, 0.416)]:
        s.lathe("iron", x, z, [(y, r), (y + 0.055, r)], 16)


def bell(s, x, y, z, r):
    s.lathe(
        "brass",
        x,
        z,
        [
            (y, r),
            (y + 0.12 * r, 0.98 * r),
            (y + 0.44 * r, 0.72 * r),
            (y + 1.28 * r, 0.58 * r),
            (y + 1.5 * r, 0.28 * r),
            (y + 1.7 * r, 0.12 * r),
        ],
        20,
    )
    oval(s, "iron", x, y - 0.05, z, 0.17 * r, 0.24 * r, 0.17 * r)
    s.box("iron", x, y + 1.67 * r, z, 0.11, 0.52, 0.11)


def chapel(s):
    # The western side room faces the fountain through a half-open pair of shutters.
    s.box("plaster", -7, 0, -15, 10, 8.6, 6)
    s.box("rose", -7, 0, -11.93, 8.8, 6.7, 0.24)
    for level, width in [(0, 10), (6.55, 10.3), (8.46, 10.4)]:
        s.box("marble", -7, level, -15, width, 0.28, 6.67)
    for x in [-11.36, -9.14, -4.86, -2.64]:
        s.box("marble", x, 0, -11.62, 0.44, 6.65, 0.54)
        for y in [0, 0.44, 5.97, 6.24]:
            s.box("stone", x, y, -11.60, 0.68, 0.24, 0.72)
    s.arch(-7, -11.44, 1.52, 3.1, 0.6)
    s.box("door", -7, 0, -11.60, 3.03, 3.12, 0.31)
    for x in [-7.74, -6.26]:
        for y in (0.36, 1.75):
            s.box("oak", x, y, -11.42, 1.19, 1.12, 0.06)
    placard(s, "SANTA LUCIA", -7, 5.14, -11.76, 4, 0.78)
    for x in [-10.26, -3.74]:
        s.box("glass", x, 1.25, -11.72, 1.23, 3.9, 0.22)
        for i in range(5):
            s.box(
                ("ceramic", "brass", "blue")[i % 3],
                x + 0.23 * (i - 2),
                1.4,
                -11.585,
                0.17,
                3.57,
                0.045,
            )
    for x in [-10.2, -7, -3.8]:
        s.box("glass", x, 7.02, -11.91, 1.6, 1.25, 0.24)
        bell(s, x, 7.18, -11.48, 0.51)
    # An open belfry, with a tucked-away old monitor on the ground floor.
    s.box("ochre", -14, 0, -15, 4, 12.2, 4)
    s.box("stone", -14, 2.72, -12.5, 4, 9.47, 1)
    for x in (-15.65, -12.35):
        s.box("stone", x, 0, -12.5, 0.7, 2.72, 1)
    for y in (3.0, 9.5, 12.1, 15.4):
        s.box("marble", -14, y, -14.5, 4.5, 0.33, 5.5)
    for z in [-12.3, -16.7]:
        for x in [-15.7, -12.3]:
            s.box("ochre", x, 12.32, z, 0.55, 3.12, 0.55)
    s.arch(-14, -12.34, 1.27, 13.66, 0.45, floor=12.35)
    bell(s, -14, 12.85, -12.82, 1.03)
    s.lathe("roof", -14, -14.5, [(15.68, 3.56), (19, 0.14)], 8)
    s.box("brass", -14, 19, -14.5, 0.09, 1.14, 0.09)
    s.box("brass", -14, 19.7, -14.5, 0.8, 0.08, 0.09)
    # Shuttered alcove with a CRT, keyboard and the game's old title treatment.
    s.box("oak", -14, 0.78, -12.55, 2.6, 0.12, 0.88)
    s.box("iron", -14, 0.9, -12.6, 1.31, 0.96, 0.57)
    s.box("glass", -14, 1.03, -12.29, 1.17, 0.69, 0.08)
    s.art["screen"] = (ASSETS / "generated/ui/wordmark.png").read_bytes()
    placard(s, "screen", -14, 1.15, -12.24, 0.90, 0.46)
    s.box("ivory", -14, 0.9, -12.135, 0.89, 0.055, 0.24)
    for i in range(10):
        s.box("iron", -14.36 + i * 0.08, 0.951, -12.15, 0.064, 0.013, 0.11)
    for x in (-14.97, -13.03):
        s.box("shutter", x, 0, -11.97, 0.7, 2.71, 0.13)
    for i in range(5):
        s.box("oak", -14, i * 0.148, -11.92, 2.6, 0.12, 0.12)


def basin(s):
    # Tiered basin with a tiled rim, a shallow pool and a brass finial.
    s.lathe(
        "marble",
        -9,
        -7,
        [
            (0, 1.71),
            (0.17, 1.71),
            (0.23, 1.49),
            (0.68, 1.49),
            (0.73, 1.62),
            (0.81, 1.62),
            (0.81, 1.37),
            (0.63, 1.37),
        ],
        24,
    )
    s.lathe("ceramic", -9, -7, [(0.32, 1.51), (0.57, 1.51)], 24)
    s.lathe("water", -9, -7, [(0.69, 1.38), (0.69, 0.12)], 24)
    s.lathe(
        "marble",
        -9,
        -7,
        [
            (0.67, 0.46),
            (0.96, 0.27),
            (1.6, 0.19),
            (1.95, 0.88),
            (2.07, 0.88),
            (2.07, 0.14),
            (2.54, 0.14),
        ],
        24,
    )
    s.lathe("brass", -9, -7, [(0.92, 0.32), (0.96, 0.32), (0.985, 0.277)], 32)
    s.lathe("brass", -9, -7, [(1.988, 0.884), (2.018, 0.884)], 32)
    oval(s, "brass", -9, 2.58, -7, 0.20, 0.24, 0.20, 18)

    # Narrow, curved ribbons of falling water around the fountain bowl.
    for k in range(10):
        angle = k * 2 * pi / 10

        def flow(t, w):
            r = 0.85 + 0.32 * t
            return (
                -9 + r * cos(angle) - w * sin(angle),
                2.08 + 0.23 * t - 1.62 * t * t,
                -7 + r * sin(angle) + w * cos(angle),
            )

        for i in range(9):
            a, b = i / 9, (i + 1) / 9
            s.faces["stream"].append(
                [flow(a, -0.019), flow(a, 0.019), flow(b, 0.019), flow(b, -0.019)]
            )


def awning(s, x, z, width, stripes):
    for i in range(stripes):
        a = x - width / 2 + width * i / stripes
        b = a + width / stripes
        mat = "ivory" if i % 2 else "scarlet"
        s.faces[mat].append(
            [(a, 2.52, z + 1.46), (b, 2.52, z + 1.46), (b, 3.18, z), (a, 3.18, z)]
        )
        s.box(mat, (a + b) / 2, 2.29, z + 1.46, b - a, 0.24, 0.052)


def market(s):
    for x in (7.0, 13.4):
        s.box("door", x, 0, -3.14, 0.095, 2.51, 0.095)
    awning(s, 10.2, -4.6, 7.1, 15)
    placard(s, "MERCATO   •   AGRUMI", 10.2, 3.29, -3.48, 5.6, 0.76, color="#123c35")
    s.box("door", 10.2, 3.23, -3.55, 5.76, 0.86, 0.09)
    for i in range(4):
        x = 7.9 + i * 1.49
        s.box("oak", x, 0, -3.42, 1.38, 0.76, 1.04)
        for y in (0.12, 0.69, 0.88):
            s.box("door", x, y, -3.42, 1.41, 0.09, 1.12)
        for j in range(5):
            for k in range(3):
                oval(
                    s,
                    ["orange", "scarlet", "sage", "orange"][i],
                    x - 0.51 + 0.25 * j,
                    0.99,
                    -3.68 + 0.25 * k,
                    0.123,
                    0.128,
                    0.12,
                    6,
                )


def oranges(s):
    s.box("stone", 15.6, 0, 1.75, 3.7, 0.9, 0.62)
    s.box("marble", 15.6, 0.9, 1.75, 3.88, 0.13, 0.73)
    s.plant(16, 0.83)
    # The pair of oranges and the year are a local tribute to the 2017 final.
    placard(s, "DUE ARANCE   •   2017", 15.6, 0.28, 2.08, 2.24, 0.44)
    for x in [15.35, 15.78]:
        oval(s, "orange", x, 1.2, 1.75, 0.19, 0.18, 0.18)
        oval(s, "leaf", x + 0.084, 1.39, 1.75, 0.116, 0.036, 0.053)


def cafe(s):
    # A small local game of noughts and crosses on the front of the kiosk.
    s.box("ochre", -3, 0, 17.33, 4.47, 3.18, 2.44)
    s.box("stone", -3, 0, 17.33, 4.52, 0.35, 2.49)
    s.box("roof", -3, 3.18, 17.33, 4.9, 0.24, 2.91)
    s.box("oak", -3, 0.78, 18.58, 1.35, 1.36, 0.105)
    s.box("chalk", -3, 0.85, 18.62, 1.19, 1.2, 0.04)
    for sign in [-1, 1]:
        s.box("ivory", -3 + sign * 0.18, 0.91, 18.647, 0.012, 1.08, 0.007)
        s.box("ivory", -3, 1.45 + sign * 0.18, 18.647, 1.08, 0.012, 0.007)
    placard(s, "TRIS   [ E ]", -3, 0.43, 18.585, 1.3, 0.28, color="#123c35")
    placard(s, "CAFFÈ   TRE CAMPANE", -3, 2.23, 18.57, 3.78, 0.68)
    awning(s, -3, 18.51, 4.63, 11)
    for x in (-4.53, -1.47):
        s.box("glass", x, 0.74, 18.57, 0.98, 1.39, 0.13)
        s.box("oak", x, 0.68, 18.74, 1.09, 0.14, 0.47)
        s.box("ivory", x, 0.74, 18.65, 0.044, 1.39, 0.035)
    for x in [-2.28, -1.89, -1.5]:
        bell(s, x, 2.0, 19.87, 0.14)


def flower_box(s, x, y, z):
    s.box("copper", x, y, z, 1.34, 0.23, 0.32)
    s.box("roof", x, y + 0.18, z, 1.43, 0.08, 0.35)
    for i in range(7):
        u = x + (i - 3) * 0.186
        oval(s, "leaf", u, y + 0.31, z, 0.155, 0.095, 0.18, 6)
        oval(
            s,
            "ivory" if i % 3 == 0 else "scarlet",
            u,
            y + 0.38 + 0.05 * sin(4 * i),
            z + 0.1,
            0.078,
            0.076,
            0.08,
            6,
        )


def clock(s):
    # The clock reads 12:03, the map number.
    s.box("ochre", 0, 4.54, -14.5, 4.42, 2.93, 1.07)
    s.box("roof", 0, 7.44, -14.5, 4.68, 0.23, 1.45)
    for face in [-1, 1]:
        z = -14.5 + face * 0.59
        oval(s, "iron", 0, 5.97, z, 1.22, 1.22, 0.11, 24)
        oval(s, "ivory", 0, 5.97, z + 0.12 * face, 1.11, 1.11, 0.08, 24)
        for i in range(12):
            a = 2 * pi * i / 12
            s.box(
                "iron",
                0.93 * sin(a),
                5.91 + 0.93 * cos(a),
                z + 0.22 * face,
                0.069,
                0.14,
                0.044,
            )
        s.box("iron", 0, 5.97, z + 0.22 * face, 0.07, 0.61, 0.044)
        s.faces["iron"].append(
            [
                (x * face, y, z + 0.24 * face)
                for x, y in [(-0.032, 5.97), (0.032, 5.95), (0.29, 6.75), (0.23, 6.77)]
            ]
        )


def lantern(s, x, z):
    s.lathe(
        "iron",
        x,
        z,
        [(0, 0.22), (0.25, 0.22), (0.58, 0.087), (2.75, 0.056), (2.86, 0.19)],
    )
    s.lathe("lamp", x, z, [(2.86, 0.137), (3.32, 0.21)], 6)
    s.lathe("iron", x, z, [(3.31, 0.28), (3.56, 0.04), (3.65, 0.04)], 6)
    for dx in [-0.12, 0.12]:
        s.box("iron", x + dx, 2.84, z + 0.113, 0.027, 0.51, 0.027)


@contextmanager
def frame(s, x, z, dx=1, dz=0, scale=1):
    """Model in local space, with +Z pointing out from a shopfront."""
    world = s.faces
    s.faces = defaultdict(list)
    try:
        yield
        for mat, faces in s.faces.items():
            world[mat].extend(
                [
                    [
                        (x + u * dx * scale - v * dz, y, z + v * dx + u * dz * scale)
                        for u, y, v in face
                    ]
                    for face in faces
                ]
            )
    finally:
        s.faces = world


def window(s, x, y, style):
    # Recessed jambs, painted shutters, stone sill and brass latch.
    s.box("stone", x, y - 0.09, 0.04, 1.36, 1.86, 0.14)
    s.box("glass", x, y, 0.114, 1.12, 1.62, 0.035)
    for u in [-0.56, 0, 0.56]:
        s.box("ivory", x + u, y, 0.15, 0.043, 1.65, 0.055)
    for v in [0.52, 1.09]:
        s.box("ivory", x, y + v, 0.15, 1.14, 0.045, 0.054)
    s.box("marble", x, y - 0.12, 0.13, 1.51, 0.13, 0.36)
    if style == "blue":
        s.box("shutter", x - 0.28, y, 0.207, 0.56, 1.65, 0.062)
        for j in range(10):
            s.box("door", x - 0.28, y + 0.04 + j * 0.16, 0.25, 0.5, 0.05, 0.05)
    if style:
        for d in [-1, 1]:
            s.box(style, x + d * 0.86, y, 0.087, 0.50, 1.66, 0.134)
            for h in [0.15, 1.44]:
                s.box("iron", x + d * 0.86, y + h, 0.162, 0.41, 0.046, 0.027)


def ivy(s, corner, top):
    """Trailing vines draped over selected cornices."""
    for strand in range(7):
        length = 9 + int(6 * cos(2 * strand) + 4 * sin(3 * strand))
        for i in range(length):
            u = corner + 0.19 * strand + 0.065 * sin(i + strand)
            v = top - 0.133 * i + 0.06 * cos(strand)
            out = 0.29 + 0.043 * cos(i + strand * 3)
            for side in (-1, 1):
                leaf = "leaf" if (strand + i + side) % 4 else "sage"
                tip = u + side * (0.087 + 0.044 * sin(2 * i + strand))
                s.faces[leaf].append(
                    [
                        (u, v, out),
                        (tip, v + 0.03, out + 0.08),
                        (tip + 0.038 * side, v - 0.147, out + 0.14),
                        (u, v - 0.09, out + 0.062),
                    ]
                )


def frontage(s, x, z, ex, ez):
    length = hypot(ex - x, ez - z)
    count = max(1, round(length / 7.8))
    w = length / count
    for i in range(count):
        u = (i + 0.5) / count
        with frame(
            s, x + (ex - x) * u, z + (ez - z) * u, (ex - x) / length, (ez - z) / length
        ):
            floors = int(s.rng.choice([2, 2, 3, 3, 4]))
            h = 3.04 * floors + 0.23
            mat = str(s.rng.choice(["ochre", "plaster", "plaster", "rose", "blue"]))
            s.box(mat, 0, 0, -0.14, w, h, 0.28)
            s.box("stone", 0, 0, 0.018, w, 0.65, 0.072)
            s.box("marble", 0, 0.64, 0.042, w, 0.075, 0.098)
            s.box("stone", 0, -0.09, 0.18, w, 0.135, 0.38)
            s.box("oak", 0, h - 0.18, 0, w, 0.18, 0.58)
            s.box("roof", 0, h, 0, w + 0.045, 0.17, 0.86)
            if w < 1.9:
                continue
            s.box("copper", w / 2 - 0.19, 0, 0.071, 0.082, h, 0.13)
            s.box("marble", 0, 2.9, 0.052, w, 0.12, 0.16)
            if w > 4 and (i + round(length * 5)) % 3 == 1:
                ivy(s, -w / 2 + 0.14, 3.26)
            if w > 4:
                s.box("stone", -w / 2 + 0.18, h, -0.28, 0.54, 1.08, 0.48)
                s.box("roof", -w / 2 + 0.18, h + 0.98, -0.28, 0.68, 0.18, 0.66)
            n = max(1, int(w / 2.37))
            door = int(s.rng.integers(0, n))
            style = s.rng.choice(["shutter", "door", "shutter", "blue"])
            for j in range(n):
                a = (j + 0.5) * w / n - w / 2
                if j == door:
                    s.box("stone", a, 0, 0.055, 1.67, 2.63, 0.15)
                    s.box("door", a, 0, 0.14, 1.4, 2.47, 0.078)
                    for sign in (-1, 1):
                        for y in [0.17, 1.31]:
                            s.box(
                                "door" if mat in ("ochre", "rose") else "shutter",
                                a + 0.32 * sign,
                                y,
                                0.19,
                                0.54,
                                1,
                                0.058,
                            )
                    s.box("brass", a - 0.09, 1.13, 0.22, 0.062, 0.17, 0.069)
                    if w > 4.3 and s.rng.random() < 0.26:
                        awning(s, a, 0.12, 2.39, 7)
                else:
                    window(s, a, 0.82, None)
                for level in range(1, floors):
                    sill = level * 3.04 + 0.48
                    window(s, a, sill, style if w / n > 2.34 else None)
                    if level == 1 and s.rng.random() < 0.16:
                        flower_box(s, a, sill - 0.1, 0.37)


def gallery(s, x, z, w, d):
    s.box("plaster", x, 3.1, z, w, 2.65, d)
    s.box("roof", x, 5.75, z, w + 0.24, 0.21, d + 0.37)
    for k in range(int(d / 1.5) + 1):
        s.box("oak", x, 2.91, z - d / 2 + k * 1.5, w, 0.19, 0.17)
    for face in [-1, 1]:
        with frame(s, x, z + face * d / 2, face, 0):
            window(s, 0, 3.56, "shutter")
            s.box("stone", 0, 3.08, 0.34, w, 0.14, 0.89)
            s.box("iron", 0, 4.08, 0.75, w, 0.06, 0.05)
            for j in range(17):
                s.box("iron", w * (j / 16 - 0.5), 3.22, 0.75, 0.037, 0.86, 0.037)


def village(s):
    village_plan.streets(s, frontage)
    landmarks(s)
    with frame(s, 0.85, -22.2, scale=0.58):
        chapel(s)
    with frame(s, 7.4, -20.4):
        basin(s)
    with frame(s, -37, -3.42):
        cafe(s)
    with frame(s, 22.2, 18.63):
        market(s)
    with frame(s, -18.8, -23.53):
        oranges(s)
    with frame(s, 28.74, 14.75):
        s.arch(0, -14.5, 1.54, 2.6, 0.83)
        clock(s)
    for x, z, r in [
        (7, -20.9, 1.9),
        (-5.5, 8, 1.95),
        (25.5, -20, 1.49),
        (34, 28, 2.18),
        (2.9, -35.5, 2.23),
    ]:
        s.arch(x, z, r, 2.6, 0.68)
    for x, z in [
        (-6.9, -25.5),
        (8.22, -23.9),
        (29, 23.2),
        (39.85, 24.4),
        (-37.28, 23.17),
        (9.9, 15),
    ]:
        lantern(s, x, z)
    for x, z in [
        (-7.5, -29.7),
        (8.3, -34.6),
        (4, -43.3),
        (29.1, 19.8),
        (36.9, 15.4),
        (44.4, 19.2),
        (28, -28.9),
        (37.5, -23),
        (-25, 13.38),
    ]:
        s.plant(x, z)
    for x, z, n in [
        (-7.32, -22.35, 2),
        (30.5, 20.7, 2),
        (32.2, 20.7, 1),
        (37.5, 25, 1),
        (42.1, 38.7, 2),
        (-18.8, 14.09, 1),
        (-23.32, 19, 2),
        (-43.0, 21.21, 1),
        (31, -8, 1),
    ]:
        s.crate(x, z, n)
    for x, z in [
        (-6.28, -21.08),
        (-6.25, -22.12),
        (-22.61, 17.21),
        (39.2, -1.4),
        (39.2, -0.43),
        (40.21, -1.4),
        (39.3, 10),
        (29.11, 22.13),
    ]:
        barrel(s, x, z)
    for left, r, z, y in [
        (-8.7, 9.5, -24.2, 6.8),
        (-8.7, 9.5, -31.1, 7.5),
        (28, 41, 19.3, 6),
        (-8.2, -2.9, 8.9, 5.4),
        (-44, -37.5, 21.3, 5.36),
        (26.65, 41.05, -20.57, 6.65),
    ]:
        s.bunting(left, r, z, y)
    s.box("oak", -0.83, 1.42, -33.7, 1.06, 1.24, 0.36)
    placard(s, "B", -0.83, 1.48, -33.51, 0.98, 1.12, color="#16445c")
    placard(s, "A", 30.5, 1.13, 21.53, 0.92, 1.06)
    # Well and the east reading room.
    s.lathe(
        "stone",
        31,
        -23,
        [(0, 1.21), (0.91, 1.21), (1, 1.27), (1.14, 1.27), (1.14, 0.87), (0.27, 0.87)],
        20,
    )
    s.lathe("water", 31, -23, [(0.45, 0.89), (0.45, 0.01)], 20)
    for dx in [-1, 1]:
        s.box("oak", 31 + dx, 1.09, -23, 0.16, 1.52, 0.16)
    s.box("roof", 31, 2.56, -23, 2.74, 0.19, 1.72)
    gallery(s, 43.41, 4.86, 6.12, 6.83)
    placard(s, "BIBLIOTECA", 43.45, 2.35, 1.46, 3.64, 0.52, color="#183833")
    for j in range(3):
        u = 45.91
        v = 2.81 + 1.8 * j
        s.box("door", u, 0, v, 0.43, 2.62, 1.78)
        for shelf in range(5):
            s.box("oak", u - 0.19, 0.21 + 0.47 * shelf, v, 0.36, 0.08, 1.8)
            for k in range(10):
                s.box(
                    ("blue", "roof", "shutter", "ochre")[(j + 2 * shelf + k) % 4],
                    u - 0.23,
                    0.29 + 0.47 * shelf,
                    v - 0.74 + k * 0.16,
                    0.18,
                    s.rng.uniform(0.21, 0.38),
                    0.146,
                )
    # Apartment passage and service doors, linked to second mid and Hall.
    gallery(s, 16.2, 32.4, 3.75, 15.8)
    gallery(s, -16.3, 29.9, 4.34, 6.1)
    gallery(s, 13.28, -35.61, 10.8, 5.43)
    s.art["postcard"] = (TOOLS / "cinder-postcard.png").read_bytes()
    with frame(s, 14.72, 26.4, 0, -1):
        s.box("door", 0, 0, 0, 1.6, 2.55, 0.24)
        placard(s, "postcard", 0, 0.57, 0.13, 0.98, 1.74)
        placard(s, "CINDER   /   03", 0, 0.31, 0.14, 1.36, 0.19, color="#19353b")
    for z in (27, 31, 35, 38):
        s.box("brass", 16.2, 2.79, z, 0.58, 0.14, 0.58)
        s.box("lamp", 16.2, 2.71, z, 0.5, 0.09, 0.5)
    for z in (21.71, 25.9):
        s.box("iron", 9.8, 5.65, z, 3.66, 0.035, 0.035)
        for k in range(4):
            s.box(
                ("ivory", "rose", "blue")[k % 3],
                8.67 + 0.77 * k,
                4.45 + 0.16 * (k % 2),
                z,
                0.63,
                1.21 - 0.16 * (k % 2),
                0.04,
            )


def service_van(s):
    """Small flower delivery van beside the well, local front facing +Z."""
    s.box("shutter", 0, 0.33, 0, 1.78, 0.68, 3.98)
    s.box("ivory", 0, 1, -0.68, 1.82, 1.23, 2.58)
    s.box("shutter", 0, 1, 0.66, 1.76, 0.39, 2.61)
    s.box("glass", 0, 1.35, 1.1, 1.72, 0.73, 1.17)
    s.box("shutter", 0, 2.08, 1.07, 1.81, 0.14, 1.39)
    for side in (-1, 1):
        for z in [0.61, 1.64]:
            s.box("shutter", side * 0.836, 1.35, z, 0.08, 0.76, 0.1)
        s.box("iron", side * 0.70, 0.55, 2.01, 0.41, 0.36, 0.12)
        oval(s, "lamp", side * 0.70, 0.73, 2.08, 0.134, 0.134, 0.056)
        for z in [-1.21, 1.22]:
            oval(s, "iron", 0.83 * side, 0.37, z, 0.25, 0.392, 0.392, 14)
            oval(s, "marble", 1.034 * side, 0.37, z, 0.057, 0.222, 0.222, 12)
        with frame(s, side * 0.915, -0.68, 0, -side):
            placard(s, "FIORI  •  03", 0, 1.39, 0, 1.77, 0.51, color="#126256")
    s.box("iron", 0, 0.37, 2.02, 1.92, 0.14, 0.2)
    for i in range(4):
        s.box("iron", 0, 0.57 + 0.075 * i, 2.003, 0.83, 0.036, 0.047)
    s.box("brass", 0, 0.96, 2, 0.11, 0.11, 0.05)
    placard(s, "OS  1972", 0, 0.28, 2.13, 0.53, 0.135, ink="#161E23", color="#EEE9DD")


def landmarks(s):
    with frame(s, 36.32, -29.6, 0, 1):
        service_van(s)
    for x, z, dx, dz in [
        (5.04, -35.8, 1, 0),
        (-8.59, -27, 0, -1),
        (28.26, 17.0, 0, -1),
        (38.0, -16.15, -1, 0),
    ]:
        with frame(s, x, z, dx, dz):
            s.box("oak", 0, 0, 0, 1.45, 0.57, 0.57)
            s.box("copper", 0, 0.48, 0, 1.49, 0.095, 0.61)
            for i in range(5):
                u = (i - 2) * 0.247
                v = 0.74 + 0.25 * cos(i * 4)
                oval(s, "leaf", u, 0.66, 0, 0.275, v * 0.36, 0.232, 7)
                oval(s, "sage", u, 0.87, 0, 0.18, v * 0.34, 0.17, 6)
    # A curved apse with a way through Ruins around its back.
    for i in range(12):
        angle = pi * (i + 0.5) / 12
        with frame(
            s,
            8.42 - 3.03 * sin(angle),
            -35.8 - 3.03 * cos(angle),
            -cos(angle),
            sin(angle),
        ):
            s.box("stone", 0, 0, 0, 0.86, 4.13, 0.47)
            s.box("marble", 0, 3.97, 0, 0.93, 0.25, 0.65)
            if i % 3 == 0:
                s.box("marble", 0, 0, 0.26, 0.22, 4.15, 0.2)
    for x in [1.86, 2.9]:
        s.box("stone", x, 0, -31.8, 0.95, 0.86, 2.17)
        s.box("marble", x, 0.86, -31.8, 1, 0.19, 2.24)
        s.box("brass", x, 1.05, -31.8, 0.083, 0.02, 1.2)
        s.box("brass", x, 1.05, -32.1, 0.55, 0.02, 0.085)
    for i in range(4):
        s.box("marble", 44.88, 0, 20.12 + 1.73 * i, 0.51, 1.03, 1.38)
        s.box("stone", 44.88, 1, 20.12 + 1.73 * i, 0.6, 0.16, 1.47)
        s.box("marble", 44.88, 1.16, 20.12 + 1.73 * i, 0.14, 0.71, 0.18)
        s.box("marble", 44.88, 1.57, 20.12 + 1.73 * i, 0.14, 0.16, 0.6)
    # Bench slats, ties and the timber stack at the bend.
    for x in [2.38, 4.68]:
        s.box("iron", x, 0, 14.82, 0.111, 0.48, 0.56)
        s.box("iron", x, 0.41, 14.54, 0.111, 0.63, 0.08)
    for j in range(4):
        s.box("oak", 3.53, 0.46, 14.58 + j * 0.15, 2.56, 0.06, 0.13)
        s.box("oak", 3.53, 0.57 + j * 0.14, 14.62, 2.56, 0.117, 0.055)
    for j in range(3):
        for i in range(4 - j):
            x = -9.21 + 0.34 * i + 0.17 * j
            y = 0.186 + 0.303 * j
            for k in range(10):
                a, b = k * pi / 5, (k + 1) * pi / 5
                p, q = x + 0.175 * cos(a), y + 0.175 * sin(a)
                u, v = x + 0.175 * cos(b), y + 0.175 * sin(b)
                s.faces["door"].append(
                    [(p, q, 0.22), (u, v, 0.22), (u, v, 3.92), (p, q, 3.92)]
                )
            for end in [0.22, 3.92]:
                oval(s, "oak", x, y, end, 0.169, 0.17, 0.018, 8)
    for j in range(4):
        for i in range(5):
            oval(
                s,
                "sand",
                7.27 + i * 0.82 + 0.28 * (j % 2),
                0.17 + 0.288 * j,
                -8.94,
                0.536,
                0.199,
                0.418,
            )
    for x in (1.16, 2.35):
        barrel(s, x, -13.78)
    s.bunting(0.48, 10.2, -11.35, 5.3)
    # Road signs mark the two branches out of Mid and the winery entrance.
    for title, x, z, dx, dz in [
        ("B   ↑", -2.89, 12.4, 0, 1),
        ("A   →", 5.01, 14.55, 1, 0),
        ("VINI   •   1972", 44.0, -2.8, 0, 1),
        ("VIA  LUNGA", 24.64, 3.66, 1, 0),
        ("PIAZZA  A", 29.31, 25.84, 1, 0),
        ("B   ←", 25.48, -31.44, 1, 0),
    ]:
        with frame(s, x, z, dx, dz):
            s.box("iron", 0, 2.16, -0.25, 1.72, 0.58, 0.53)
            placard(
                s,
                title,
                0,
                2.2,
                0.025,
                1.65,
                0.5,
                color="#16445c" if "B" in title else "#853e21",
            )

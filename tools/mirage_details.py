"""Bake original, non-colliding market decorations in Mirage's world space."""

from io import BytesIO
from math import cos, sin, tau

import numpy as np
from PIL import Image, ImageDraw

from build_districts import District
from inferno import frame, placard


def pendant(s, x, y, z, size):
    """Cut brass lantern with a cast finial and eight ribs around amber glass."""

    def shell(mat, profile):
        s.lathe(
            mat, x, z, [(y - drop * size, r * size) for drop, r in reversed(profile)], 8
        )

    shell("iron", [(0, 0.014), (0.2, 0.014)])
    shell(
        "brass", [(0.15, 0.035), (0.21, 0.05), (0.33, 0.19), (0.37, 0.19), (0.38, 0.12)]
    )
    shell("lamp", [(0.37, 0.143), (0.64, 0.143)])
    shell(
        "brass",
        [
            (0.63, 0.17),
            (0.67, 0.17),
            (0.76, 0.046),
            (0.83, 0.021),
            (0.86, 0.046),
            (0.91, 0.008),
        ],
    )
    for i in range(8):
        a = i * tau / 8
        s.box(
            "brass",
            x + cos(a) * 0.144 * size,
            y - 0.65 * size,
            z + sin(a) * 0.144 * size,
            0.019 * size,
            0.29 * size,
            0.019 * size,
        )


def cord(s, start, end, sag, count):
    """Suspend lamps along a bowed wire. Two strips keep the line visible from below."""

    def point(t):
        p = (1 - t) * np.array(start) + t * np.array(end)
        p[1] -= 4 * sag * t * (1 - t)
        return p

    direction = point(1) - point(0)
    side = np.cross(direction, (0, 1, 0))
    # Put wire vertices exactly at the hooks and leave clearance at both walls.
    segments = max(2, 24 // (count + 1)) * (count + 1)
    for i in range(segments):
        a, b = point(i / segments), point((i + 1) / segments)
        for delta in (np.array([0, 0.012, 0]), 0.012 * side / np.linalg.norm(side)):
            s.faces["iron"].append([a - delta, b - delta, b + delta, a + delta])
    for i in range(count):
        x, y, z = point((i + 1) / (count + 1))
        pendant(s, x, y, z, 1.06 if i % 2 == 0 else 0.74)


def textile(s, x, bottom, width, height, dye):
    """Loomed diamonds with a stepped medallion, bullion border and knotted fringe."""
    if dye not in s.art:
        gold, bone, indigo = "#e5a551", "#ffe1ae", "#172633"
        cloth = Image.new("RGB", (384, 576), dye)
        draw = ImageDraw.Draw(cloth)

        def diamond(u, v, d, fill):
            draw.polygon([(u - d, v), (u, v - d), (u + d, v), (u, v + d)], fill)

        for i in range(4, 380, 24):
            for v in range(12, 576, 24):
                diamond(i, v, 7, indigo)
                diamond(i, v, 3, bone)
        for inset, ink, stroke in [
            (0, indigo, 12),
            (11, gold, 6),
            (16, indigo, 20),
            (36, bone, 5),
            (44, indigo, 7),
        ]:
            draw.rectangle(
                [inset, inset, 383 - inset, 575 - inset], outline=ink, width=stroke
            )
        for i in range(24, 575, 24):
            for u in (26, 357):
                diamond(u, i, 7, gold)
            if i < 384:
                for v in (26, 549):
                    diamond(i, v, 7, gold)
        for v, r in [(100, 44), (288, 133), (476, 44)]:
            for j, ink in enumerate([bone, dye, indigo, gold, indigo, dye, bone]):
                d = int(r * (1 - j * 0.148))
                diamond(192, v, d, ink)
                draw.rectangle(
                    (192 - d * 0.68, v - d * 0.68, 192 + d * 0.68, v + d * 0.68),
                    fill=ink,
                )
        # Alternating warp and weft with a little yarn variation.
        pixels = np.asarray(cloth).astype(float)
        pixels[::2] *= 0.86
        pixels[:, ::3] *= 0.93
        pixels += s.rng.normal(0, 5, (*pixels.shape[:2], 1))
        buf = BytesIO()
        Image.fromarray(pixels.clip(0, 255).astype("uint8")).save(buf, format="PNG")
        s.art[dye] = buf.getvalue()
    top = bottom + height
    left, right = x - width / 2, x + width / 2
    s.box("door", x, top - 0.035, 0.07, width + 0.24, 0.075, 0.2)
    s.faces[dye].append(
        [
            (left, bottom, 0.16),
            (right, bottom, 0.16),
            (right, top, 0.172),
            (left, top, 0.172),
        ]
    )
    for i in range(31):
        u = left + width * (i + 0.5) / 31
        length = width * (0.046 if i % 2 else 0.06)
        s.faces["ivory"].append(
            [
                (u - 0.008, bottom - length, 0.168),
                (u + 0.008, bottom - length, 0.168),
                (u + 0.018, bottom, 0.16),
                (u - 0.018, bottom, 0.16),
            ]
        )


def plant(s, x, y, z, r):
    """Band-painted terracotta pots with curved, tapered agave leaves."""
    s.lathe(
        "copper",
        x,
        z,
        [
            (y, 0.6 * r),
            (y + 1.3 * r, r),
            (y + 1.56 * r, 0.9 * r),
            (y + 1.55 * r, 0.04 * r),
        ],
        12,
    )
    s.lathe("ivory", x, z, [(y + 1.12 * r, 0.97 * r), (y + 1.27 * r, 1.01 * r)], 12)
    for i in range(21):
        a = tau * i * 0.382
        side = np.array([sin(a), 0, -cos(a)]) * r
        up = s.rng.uniform(1.8, 3.1)
        reach = s.rng.uniform(0.5, 1.6)

        def tip(t):
            return np.array(
                [
                    x + cos(a) * reach * r * t * t,
                    y + r * (1.55 + t * up - t * t * reach),
                    z + sin(a) * reach * r * t * t,
                ]
            )

        for t, u, w, h in [(0, 0.55, 0.12, 0.24), (0.55, 1, 0.24, 0.012)]:
            s.faces["leaf" if i % 3 else "sage"].append(
                [
                    tip(t) - w * side,
                    tip(t) + w * side,
                    tip(u) + h * side,
                    tip(u) - h * side,
                ]
            )


def shelf(s, x, y):
    s.box("door", x, y - 0.09, 0.23, 1.5, 0.09, 0.53)
    for dx, r in [(-0.47, 0.16), (0, 0.22), (0.47, 0.18)]:
        plant(s, x + dx, y, 0.25, r)
    for dx in [-0.54, 0.54]:
        s.box("iron", x + dx, y - 0.38, 0.117, 0.055, 0.29, 0.24)


def canopy(s, y, color):
    """Striped cotton with dipped edges and a curved valance."""
    for i in range(13):
        a = (i - 6.5) * 0.3
        b = a + 0.3
        mat = color if i % 2 == 0 else "ivory"
        for v, w in [(0, 0.5), (0.5, 1)]:

            def edge(x, t):
                return (x, y - 0.48 * t - 0.085 * sin(t * tau / 2), 1.1 * t)

            s.faces[mat].append([edge(a, w), edge(b, w), edge(b, v), edge(a, v)])
        for j in range(4):
            u = a + j * 0.075

            def drop(t):
                return y - 0.63 - 0.115 * sin(t * tau / 8)

            s.faces[mat].append(
                [
                    (u, drop(j), 1.1),
                    (u + 0.075, drop(j + 1), 1.1),
                    (u + 0.075, y - 0.48, 1.1),
                    (u, y - 0.48, 1.1),
                ]
            )
    s.box("iron", 0, y - 0.52, 1.075, 3.95, 0.04, 0.04)
    for x in (-1.84, 1.84):
        s.box("iron", x, y - 0.53, 0.53, 0.035, 0.045, 1.13)


def shop(s, base, title, dye, stripe, fruit=False):
    """Wall-mounted display. Keep the street clear below the ledge."""
    s.box("door", 0, base + 0.86, 0.035, 3.45, 2.1, 0.11)
    for i in range(19):
        s.box("shutter", 0.178 * (i - 9), base + 0.98, 0.11, 0.166, 1.93, 0.065)
    s.box("oak", 0, base + 0.94, 0.224, 3.57, 0.085, 0.48)
    for x in (-1.6, -0.6, 0.6, 1.6):
        s.box("door", x, base + 0.68, 0.16, 0.1, 0.27, 0.34)
    s.box("brass", 0, base + 1.72, 0.147, 2.44, 0.6, 0.08)
    placard(s, title, 0, base + 1.737, 0.192, 2.4, 0.564, color=dye)
    canopy(s, base + 3.16, stripe)
    s.box("iron", 0, base + 2.65, 0.79, 3.71, 0.036, 0.036)
    for x in (-1.52, 1.52):
        pendant(s, x, base + 2.67, 0.79, 0.72)
    for i in range(4):
        x = (i - 1.5) * 0.8
        y = base + 1.025
        if fruit:
            s.box("door", x, y, 0.299, 0.74, 0.1, 0.302)
            for side in [-1, 1]:
                s.box("oak", x + side * 0.362, y, 0.3, 0.029, 0.195, 0.32)
            for j in range(2):
                s.box("oak", x, y + 0.096 * j, 0.45, 0.72, 0.074, 0.03)
            for j in range(3):
                for k in range(7 - j):
                    u = x + 0.096 * (k - 3 + j * 0.5)
                    v = y + 0.15 + j * 0.082
                    s.lathe(
                        ["orange", "sage", "scarlet", "brass"][i],
                        u,
                        0.325 + s.rng.uniform(-0.018, 0.018),
                        [
                            (v - 0.05, 0.012),
                            (v - 0.033, 0.041),
                            (v, 0.051),
                            (v + 0.033, 0.041),
                            (v + 0.05, 0.012),
                        ],
                        8,
                    )
        else:
            for dx in (-0.19, 0.19):
                r = s.rng.uniform(0.112, 0.148)
                h = s.rng.uniform(0.36, 0.57)
                s.lathe(
                    "ivory" if i % 2 else "copper",
                    x + dx,
                    0.3,
                    [
                        (y, 0.076),
                        (y + h * 0.5, r),
                        (y + h * 0.75, 0.096),
                        (y + h * 0.88, 0.043),
                        (y + h, 0.069),
                        (y + h - 0.02, 0.016),
                    ],
                    12,
                )
                s.lathe(
                    "brass",
                    x + dx,
                    0.3,
                    [(y + h * 0.42, r), (y + h * 0.51, r + 0.003)],
                    12,
                )


def plaza(s):
    # Framed by the stone arch and the stair landing. Keep the A wall marking clear.
    with frame(s, -8, 38.39):
        textile(s, 0, 0.14, 2.45, 3.53, "#9c2633")
        # The recessed door to the left of the arch needs open headroom.
        shelf(s, 2.44, 0.44)
        for x in [-2.84, 2.44]:
            s.box("iron", x, 2.53, 0.32, 0.07, 0.07, 0.77)
            pendant(s, x, 2.53, 0.63, 1.24)
    with frame(s, 1.63, 46.44, 0, 1):
        textile(s, 0, -0.87, 1.94, 3.05, "#076468")
    with frame(s, 0.07, 35.57):
        shelf(s, 0.13, 0.14)
        textile(s, 2.08, -0.35, 1.35, 2.12, "#9c2633")
    cord(s, (-22.85, 2.47, 43.28), (1.72, 1.86, 45.4), 1.47, 11)
    cord(s, (-22.89, 2.47, 48.55), (-4.81, 3.56, 38.3), 1.65, 0)
    cord(s, (-12.1, 2.85, 38.21), (4.34, 2.8, 49.1), 1.34, 6)


def bazaar(s):
    with frame(s, 2, 6.92, 2 / 5**0.5, -1 / 5**0.5):
        shop(s, -4.52, "SOUK CITRON", "#005153", "copper", fruit=True)
    with frame(s, -8, 7.93):
        shelf(s, 1, -2.58)
        textile(s, -1.9, -3.26, 1.42, 2.14, "#9c2633")
    with frame(s, 3.66, -1, 0, -1):
        textile(s, 0, -3.94, 1.69, 2.6, "#9c2633")
    # The blue wall sign reaches y=-1.626, below the recessed window.
    with frame(s, 10.56, -1.87, 0, 1):
        shelf(s, 0, -1.11)
    with frame(s, 12, 1.23):
        textile(s, 0, -3.65, 1.45, 2.22, "#076468")
    cord(s, (5.35, -0.96, -6.4), (10.67, -0.87, -6.4), 0.37, 3)
    cord(s, (3.62, 0.66, -0.32), (10.68, 0.77, 0), 0.65, 3)
    cord(s, (4, 0.89, 3.68), (13.25, 0.43, 4.1), 0.73, 4)
    cord(s, (2, 0.7, 6.83), (6, 1, 24.28), 1, 7)


def courtyard(s):
    with frame(s, -44, -16.45):
        shop(s, -4.3, "DAR SAFRAN", "#772b24", "shutter")
        textile(s, 0.3, -0.23, 1.4, 2.28, "#9c2633")
    with frame(s, -42.62, 7.01, -1, 0):
        s.box("door", 0, -1.37, 0.12, 2.77, 0.66, 0.26)
        placard(s, "RIAD AZUR", 0, -1.35, 0.255, 2.7, 0.62, color="#0e4757")
        canopy(s, -0.14, "copper")
    cord(s, (-44, 1.12, -16.56), (-41.4, 1.5, 7), 1.29, 9)
    with frame(s, -43.5, 18.08, -1, 0):
        textile(s, 0, -3.77, 1.42, 2.19, "#076468")
    pendant(s, -45.7, -0.18, 14.5, 1.2)


if __name__ == "__main__":
    scene = District("de_mirage")
    plaza(scene)
    bazaar(scene)
    courtyard(scene)
    scene.bake("details")

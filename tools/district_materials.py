"""Original, seamless three-metre albedo and relief maps for Open Strike."""

from math import tau

import numpy as np


def _smooth(t):
    t = np.clip(t, 0, 1)
    return t * t * (3 - 2 * t)


class _Tile:
    def __init__(self, seed, size):
        self.rng = np.random.default_rng(seed)
        self.y, self.x = np.indices((size, size), dtype=np.float32) / size
        self.dust = self.rng.standard_normal(self.x.shape, dtype=np.float32)
        self.cloud = self.noise(4) + 0.55 * self.noise(10) + 0.3 * self.noise(23)
        self.grit = self.noise(77) + 0.55 * self.noise(171) + 0.24 * self.dust

    def noise(self, cols, rows=None):
        """Smooth periodic value noise. Separate frequencies allow directional grain."""
        rows = rows or cols
        lattice = self.rng.standard_normal((rows, cols), dtype=np.float32)
        # Interpolate each axis separately so the lookups stay one-dimensional.
        for n in (cols, rows):
            p = self.x[0] * n
            i = p.astype(np.int32)
            lattice = (
                lattice[:, i]
                + (lattice[:, (i + 1) % n] - lattice[:, i]) * _smooth(p % 1)
            ).T
        return lattice

    def stone(self, paving):
        rows, columns = (10, 7) if paving else (7, 4)
        # Jitter the courses, then stagger and independently cut each row.
        v = self.y + 0.003 * self.noise(9) + 0.001 * self.grit
        u = self.x + 0.004 * self.noise(15) + 0.0012 * self.grit
        heights = self.rng.uniform(0.82, 1.18, rows).astype("f")
        edges = np.r_[0.0, np.cumsum(heights) / heights.sum()].astype("f")
        row = np.searchsorted(edges[1:-1], v % 1, side="right")
        bottom, top = edges[row], edges[row + 1]
        start = self.rng.random(rows, dtype=np.float32)
        phase = (u + start[row]) % 1
        widths = self.rng.uniform(0.61, 1.39, (rows, columns)).astype("f")
        cuts = np.cumsum(widths, axis=1)
        cuts /= cuts[:, -1:]
        left, right = np.zeros_like(u), np.ones_like(u)
        column = np.zeros_like(row)
        for cut in cuts.T[:-1]:
            boundary = cut[row]
            past = phase >= boundary
            left = np.where(past, boundary, left)
            right = np.where(past, right, np.minimum(boundary, right))
            column += past

        def per_stone():
            return self.rng.standard_normal((rows, columns), dtype=np.float32)[
                row, column
            ]

        x = phase - (left + right) / 2
        y = v % 1 - (top + bottom) / 2
        r = (0.011 if paving else 0.006) * np.clip(1 + 0.4 * per_stone(), 0.3, 1.6)
        dx = np.abs(x) - (right - left) / 2 + r
        dy = np.abs(y) - (top - bottom) / 2 + r
        inset = (
            r
            - np.minimum(np.maximum(dx, dy), 0)
            - np.hypot(np.maximum(dx, 0), np.maximum(dy, 0))
        )
        chips = _smooth((self.noise(45) + self.grit * 0.6 - 0.88) * 1.9)
        inset -= chips * 0.005
        rim = _smooth((inset - 0.0005) / 0.0065)
        face = _smooth(inset / (0.014 if paving else 0.009))
        # Hairline fractures stop at joints. Cut into the relief and fill them with dust.
        seam = y + 0.6 * x * per_stone() + 0.008 * self.noise(31) + 0.0018 * self.grit
        fissure = _smooth(1 - np.abs(seam) * 480) * (per_stone() > 0.95) * face
        salt = _smooth((self.grit - 1.45) * 3)
        hue = per_stone() * 6 * rim + 3 * self.cloud
        rock = 209 + 13 * per_stone() + 7 * self.cloud + 4 * self.grit + 17 * salt
        mortar = 123 + 13 * self.grit + 9 * self.cloud
        tone = (
            mortar
            + rim * (rock - mortar)
            - 20 * (1 - face)
            - 69 * fissure
            + 4 * self.dust
        )
        relief = face * (1.05 + 0.13 * per_stone()) + 0.46 * rim - 0.38 * fissure
        relief += 0.06 * self.grit + 0.11 * self.noise(20) - 0.13 * salt
        return tone, relief, hue + (4 if paving else 1)

    def travertine(self):
        # Flowing bands with fine mineral deposits and isolated cavities.
        warp = 0.021 * self.cloud + 0.005 * self.noise(15) + 0.002 * self.grit
        layer = self.y + warp
        strata = np.sin(tau * layer * 8) + 0.47 * np.cos(tau * layer * 36)
        veins = _smooth(1 - np.abs(np.sin(tau * layer * 3)) * 9)
        pores = _smooth((self.noise(158, 233) + 0.27 * self.grit - 1.72) * 3)
        tone = (
            213 + 6 * self.cloud + 5 * strata - 14 * veins - 60 * pores + 3 * self.dust
        )
        return tone, 0.09 * strata - 0.42 * pores + 0.023 * self.grit, 7 + 3 * strata

    def timber(self):
        boards = 13
        u = self.x * boards + 0.009 * self.noise(45, 8)
        board = np.floor(u).astype(int) % boards
        gap = np.abs(u - np.round(u))
        bevel = _smooth((gap - 0.012) * 22)
        # Growth rings curve around a displaced pith, with an occasional darker knot.
        offset = self.rng.uniform(0.27, 0.73, boards).astype("f")[board]
        dx = u % 1 - offset
        dy = ((self.y + self.rng.random(boards, dtype=np.float32)[board]) % 1 - 0.5) * 8
        scale = self.rng.uniform(0.25, 1.35, boards).astype("f")[board]
        distance = np.hypot(dx, dy) / scale
        bend = dx * np.exp(-distance * 5.5) * 1.8
        knot = _smooth((0.17 - distance) * 12)
        grain = self.noise(80, 6)
        fiber = self.noise(222, 11)
        rings = tau * (u * 6 + bend * 5 + grain * 0.14 + self.cloud * 0.16)
        summer = (0.5 + 0.5 * np.sin(rings)) ** 4
        split = _smooth((fiber - 1.35) * 2.1)
        faded = self.rng.standard_normal(boards, dtype=np.float32)[board]
        tone = 214 + 12 * faded + 7 * self.cloud + 8 * fiber + 6 * grain + 4 * self.dust
        tone -= 27 * summer + 65 * knot + 36 * split + 90 * (1 - bevel)
        relief = 0.83 * bevel - 0.06 * summer - 0.2 * knot - 0.12 * split + 0.04 * fiber
        return tone, relief, 4 + 4 * faded + 5 * summer

    def lime(self):
        flecks = self.noise(295)
        # Oxide runs form elongated deposits below small worn patches.
        stain = _smooth((self.noise(65, 6) * 0.55 + self.cloud - 0.75) * 0.95)
        substrate = (
            self.noise(15) + self.noise(38) * 0.55 + self.grit * 0.44 + flecks * 0.18
        )
        peeling = _smooth((substrate + self.cloud * 0.6 - 1.46) * 4)
        holes = _smooth((flecks + self.dust * 0.3 - 1.53) * 3)
        chalk = _smooth((self.noise(24) - self.cloud - 1.7) * 1.4)
        tone = 219 + 6 * self.cloud + 5 * self.grit + 5 * self.dust + 17 * chalk
        tone -= 18 * stain + 32 * holes + peeling * (35 + 8 * self.grit)
        relief = 0.12 * self.noise(17) + 0.052 * self.grit + 0.025 * self.dust
        relief -= 0.26 * holes + peeling * (0.46 + 0.14 * flecks)
        return tone, relief, 7 * stain + 9 * peeling - 4 * chalk

    def tile(self):
        u = self.x * 17 + self.noise(7) * 0.035
        v = self.y * 9 + self.noise(17, 6) * 0.021
        roof = self.rng.standard_normal((9, 17), dtype=np.float32)[
            np.floor(v).astype(int) % 9, np.floor(u).astype(int) % 17
        ]
        roll = (1 + np.cos(tau * u)) * 0.5
        overlap = _smooth((v % 1) / 0.09)
        oxide = _smooth((self.grit + self.cloud - 1.2) * 1.5)
        tone = 199 + 14 * roof + 22 * roll + 7 * self.grit + 4 * self.dust
        tone -= 62 * (1 - overlap) + oxide * 21
        relief = 2.7 * roll + (v % 1) * 0.81 + 0.04 * self.grit
        return tone, relief, 4 * roof + 6 * oxide

    def foliage(self):
        # Overlapping leaf sprays, each with a folded blade and a raised midrib.
        tone = 106 + self.cloud * 13
        relief = self.grit * 0.04
        hue = self.cloud * 5
        for n in (17, 24, 32):
            x = self.x * n + self.noise(8) * 0.19
            y = self.y * n + self.noise(8) * 0.19
            angle = self.rng.uniform(0, tau, (n, n)).astype("f")[
                np.floor(y).astype(int) % n, np.floor(x).astype(int) % n
            ]
            u, v = x % 1 - 0.5, y % 1 - 0.5
            a, b = np.cos(angle), np.sin(angle)
            along, across = u * a + v * b, u * b - v * a
            blade = (1 - (along / 0.49) ** 2) * 0.28 - np.abs(across)
            mask = _smooth(blade * 30)
            vein = _smooth(1 - np.abs(across) * 16)
            tone += (182 + 26 * a + 47 * along + 23 * vein - tone) * mask
            relief += (blade + 0.21 + 0.08 * vein) * mask
            hue += (13 * b - hue) * mask
        return tone + 5 * self.dust, relief, hue

    def glass(self):
        # Quiet interiors behind the real-time reflections, with narrow runoff marks.
        u, v = self.x * 5, self.y * 4
        pane = self.rng.standard_normal((4, 5), dtype=np.float32)[
            v.astype(int), u.astype(int)
        ]
        edge = np.minimum(np.abs(u - np.round(u)), np.abs(v - np.round(v)))
        seal = 1 - _smooth(edge * 41)
        streak = _smooth((self.noise(205, 6) + 0.5 * self.cloud - 1.1) * 1.5)
        film = self.noise(48, 4)
        dust = _smooth((self.grit - 1.56) * 4)
        tone = (
            170
            + 19 * pane
            + 5 * self.cloud
            + 4 * film
            + 13 * streak
            + 18 * dust
            - 49 * seal
        )
        relief = 0.04 * self.cloud + 0.008 * streak - 0.055 * seal + 0.003 * film
        return tone, relief, -12 + 5 * pane


def surface(kind: str, seed: int) -> tuple[np.ndarray, np.ndarray]:
    """Return RGB albedo and OpenGL tangent-space normals in the range 0 to 255."""
    size = 1024 if kind in ("lime", "flagstone") else 512
    tile = _Tile(seed, size)
    if kind in ("flagstone", "ashlar"):
        tone, height, warmth = tile.stone(kind == "flagstone")
    else:
        tone, height, warmth = {
            "lime": tile.lime,
            "timber": tile.timber,
            "tile": tile.tile,
            "foliage": tile.foliage,
            "glass": tile.glass,
            "travertine": tile.travertine,
        }[kind]()
    albedo = np.stack((tone + warmth, tone, tone - warmth), axis=-1)
    dx, dy = (np.roll(height, -1, axis=i) - np.roll(height, 1, axis=i) for i in (1, 0))
    normal = np.stack((-dx, dy, np.ones_like(dx)), axis=-1)
    normal /= np.linalg.norm(normal, axis=-1, keepdims=True)
    return np.clip(albedo, 0, 255), (normal + 1) * 127.5

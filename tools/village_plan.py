"""Street footprint traced by eye from the supplied overhead. One unit = 10 cm."""

from collections import defaultdict
from itertools import groupby

# Adjacent rectangles describe connected areas, not separate rooms. Only the
# outside of their union gets walls. Leave both ends of the hillside lane open.
ROOMS = [
    # Fountain, ruins, church, flowers
    (424, 142, 604, 296),
    (507, 55, 595, 155),
    (584, 73, 645, 114),
    (593, 105, 695, 176),
    (651, 163, 722, 229),
    (558, 214, 798, 253),
    (557, 282, 606, 369),
    (503, 354, 625, 415),
    (606, 393, 641, 415),
    # Well, terrace, speedway, arch and library
    (732, 181, 894, 237),
    (778, 221, 919, 340),
    (887, 285, 947, 434),
    (747, 222, 783, 448),
    (750, 393, 925, 466),
    (779, 440, 816, 556),
    (890, 451, 958, 538),
    (916, 512, 974, 584),
    (681, 533, 927, 587),
    # Top mid, short, A, graveyard and pit
    (868, 567, 920, 771),
    (695, 575, 738, 766),
    (792, 640, 886, 765),
    (687, 755, 934, 814),
    (917, 675, 964, 877),
    (845, 795, 950, 900),
    # Hall, apartments and the southern loop
    (658, 835, 821, 870),
    (791, 803, 822, 864),
    (654, 716, 690, 937),
    (592, 879, 683, 937),
    (591, 677, 625, 850),
    (607, 778, 668, 840),
    (470, 899, 622, 943),
    (468, 810, 510, 933),
    (337, 873, 499, 909),
    # Mid, Mexico, second mid, bridge and kitchen
    (430, 495, 479, 705),
    (412, 498, 489, 542),
    (430, 642, 624, 706),
    (595, 668, 718, 706),
    (448, 687, 490, 801),
    (334, 783, 621, 837),
    (326, 709, 433, 767),
    (327, 731, 368, 919),
    (364, 845, 387, 900),
    # T ramp, market, trash, radio and spawn
    (304, 601, 458, 642),
    (247, 623, 352, 700),
    (247, 676, 294, 868),
    (211, 741, 281, 882),
    (203, 792, 357, 850),
    (154, 661, 192, 772),
    (162, 661, 263, 699),
    (70, 626, 134, 810),
    (70, 738, 178, 774),
    (99, 799, 225, 839),
    (156, 826, 239, 882),
]
CONNECTOR = [(430, 495), (479, 495), (552, 415), (503, 415)]

LOCATIONS = {
    "B • Fountain": (1, -26),
    "A • Piazza": (33, 21),
    "Banana": (-2, -5),
    "Apartments": (16, 31),
    "Mid": (7, 18),
    "Arch": (28.7, 0),
    "Church": (13, -36),
    "Ruins": (3, -41),
    "Coffins": (3, -33),
    "Dark": (-7, -34),
    "Triple": (-6, -24),
    "Second Orange": (-2, -22),
    "Flowers": (15, -26.5),
    "Car": (1, -12),
    "Sandbags": (8, -11),
    "Logs": (-8, 2),
    "Broom": (-3, 2),
    "CT": (25, -29),
    "Truck": (36, -29),
    "Well": (30, -23),
    "Terrace": (33, -18),
    "CT Spawn": (40, -14),
    "Speedway": (25.5, -17),
    "Wine": (41, -1),
    "Library": (44, 5),
    "Long": (28, 6),
    "Cubby": (19, 5.5),
    "Moto": (38, 12),
    "Top Mid": (20, 18),
    "Short": (27, 28),
    "Graveyard": (43, 21),
    "Pit": (42, 34),
    "Mini Pit": (36, 36),
    "Balcony": (30, 32),
    "Hall": (23, 35),
    "Stairs": (14, 41),
    "Window": (10, 31),
    "Lower Mid": (-6, 17),
    "Bench": (4, 16),
    "Mexico": (-4, 24),
    "2nd Mid": (3, 31),
    "Kitchen": (-12, 24),
    "T Balcony": (-9, 30),
    "Bridge": (-16, 32),
    "T Apps": (-16, 38),
    "Doors": (-2, 35),
    "Squeaky": (-2, 42),
    "T Ramp": (-12, 12),
    "Trash": (-34, 21),
    "Market": (-26, 30),
    "Radio": (-35, 32),
    "T Spawn": (-40, 21),
}
STARTS = [
    (-40, 23),
    (41, -14),
    (-42, 19),
    (39, -18),
    (-39, 26),
    (41, -10),
    (-41, 29),
    (40, -21),
]


def streets(s, frontage):
    xs = sorted({x for left, _, r, _ in ROOMS for x in (left, r)})
    zs = sorted({z for _, t, _, b in ROOMS for z in (t, b)} | {800, 920})
    cells = {
        (i, j)
        for i, x in enumerate(xs)
        for j, z in enumerate(zs)
        if any(left <= x < r and t <= z < b for left, t, r, b in ROOMS)
    }
    edges = defaultdict(list)

    def floor(points):
        # Raise Hall and the south end of the apartments. Shallow ramps lead
        # down to the balcony, second mid and the stairwell.
        def rise(x, z):
            return 0.68 * max(
                0,
                min(1, (z - 800) / 35, (920 - z) / 50, (x - 625) / 29, (845 - x) / 23),
            )

        surface = (
            "oak"
            if all(654 <= x <= 822 and 835 <= z <= 870 for x, z in points)
            else "street"
        )
        s.faces[surface].append(
            [((x - 510) / 10, rise(x, z), (z - 500) / 10) for x, z in points]
        )

    for j, z in enumerate(zs[:-1]):
        # Join consecutive paving strips so that the collision mesh stays small.
        for open_lane, indices in groupby(
            range(len(xs) - 1), lambda i: (i, j) in cells
        ):
            if not open_lane:
                continue
            run = list(indices)
            left, r, b = xs[run[0]], xs[run[-1] + 1], zs[j + 1]
            divisions = [
                left,
                *(v for v in (625, 654, 822, 845) if left < v < r and 800 <= z < 920),
                r,
            ]
            for start, end in zip(divisions, divisions[1:]):
                floor([(start, b), (end, b), (end, z), (start, z)])
            edges["west", left].append((z, b))
            edges["east", r].append((z, b))
            for i in run:
                x = xs[i]
                if (i, j - 1) not in cells and not (z == 495 and 430 <= x < 479):
                    edges["north", z].append((x, xs[i + 1]))
                if (i, j + 1) not in cells and not (b == 415 and 503 <= x < 552):
                    edges["south", b].append((x, xs[i + 1]))

    def wall(a, b):
        frontage(
            s,
            (a[0] - 510) / 10,
            (a[1] - 500) / 10,
            (b[0] - 510) / 10,
            (b[1] - 500) / 10,
        )

    for (side, axis), spans in edges.items():
        merged = []
        for start, end in spans:
            if merged and merged[-1][1] == start:
                merged[-1][1] = end
            else:
                merged.append([start, end])
        for start, end in merged:
            if side in ("west", "south"):
                start, end = end, start
            if side in ("north", "south"):
                wall((start, axis), (end, axis))
            else:
                wall((axis, start), (axis, end))
    floor(CONNECTOR)
    wall(CONNECTOR[0], CONNECTOR[3])
    wall(CONNECTOR[2], CONNECTOR[1])

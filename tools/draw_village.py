"""Regenerate the Inferno street guide with python3 tools/draw_village.py."""

from html import escape
from pathlib import Path

from village_plan import CONNECTOR, LOCATIONS, ROOMS, STARTS

OUTPUT = Path(__file__).resolve().parents[1] / "docs/screenshots/inferno-layout.svg"
INK = "#0a1420"
IVORY = "#fff5e6"
MINT = "#71eee1"
CORAL = "#ff8066"
GOLD = "#ffc752"

# Hand-set label centers leave narrow doorways and intersections visible.
# The other labels sit directly over their named points in the floor plan.
LABELS = {
    "Dark": (380, 157),
    "Triple": (378, 253),
    "Second Orange": (404, 321),
    "Car": (457, 375),
    "Sandbags": (626, 445),
    "Banana": (390, 450),
    "Logs": (362, 520),
    "Broom": (543, 520),
    "Speedway": (677, 324),
    "CT Spawn": (993, 407),
    "Arch": (731, 499),
    "Library": (1009, 549),
    "Graveyard": (998, 711),
    "Pit": (996, 840),
    "Mini Pit": (911, 933),
    "Balcony": (855, 837),
    "Apartments": (717, 742),
    "Hall": (750, 907),
    "Window": (562, 747),
    "Bench": (551, 607),
    "Squeaky": (413, 937),
    "Lower Mid": (358, 670),
    "T Balcony": (417, 769),
    "Bridge": (328, 790),
    "Doors": (550, 870),
    "Trash": (184, 629),
    "Radio": (120, 867),
    "Market": (223, 730),
    "T Spawn": (109, 594),
}


def pixel(x: float, z: float) -> tuple[float, float]:
    return 510 + 10 * x, 500 + 10 * z


def footprint() -> str:
    # Stroke the whole footprint before filling it to hide internal seams.
    rooms = [
        f"M{left} {top}H{right}V{bottom}H{left}Z" for left, top, right, bottom in ROOMS
    ]
    connector = "M" + "L".join(f"{x} {y}" for x, y in reversed(CONNECTOR)) + "Z"
    return " ".join([*rooms, connector])


def guide() -> str:
    parts = [
        f"""<svg xmlns="http://www.w3.org/2000/svg" width="1620" height="1500" viewBox="0 0 1080 1000" font-family="Arial, sans-serif">
<title>Inferno street guide · Open Strike</title>
<desc>Plan of the streets and rooms with named callouts. The fountain at B is in the north and the piazza at A is in the southeast. Mint dots show starting positions. Small objects and cover are omitted.</desc>
<defs>
<pattern id="grid" width="50" height="50" patternUnits="userSpaceOnUse">
<path d="M0 50V0H50" fill="none" stroke="#1b2a38" stroke-width="1.25"/>
</pattern>
</defs>
<rect width="1080" height="1000" fill="{INK}"/>
<rect x="24" y="24" width="1032" height="952" rx="4" fill="url(#grid)" stroke="#304256"/>
<path d="M43 69V43H69M1011 43H1037V69M43 931V957H69M1011 957H1037V931" fill="none" stroke="#7692a4" stroke-width="2"/>
<g transform="translate(72 95)">
<path d="M0 -15h10l-6 16h-10zM15 -15h10l-6 16H9z" fill="{CORAL}"/>
<text x="38" fill="{MINT}" font-size="15" font-weight="bold" letter-spacing="3.5">OPEN STRIKE</text>
<text y="67" fill="{IVORY}" font-size="61" font-weight="900" letter-spacing="-1">INFERNO</text>
<text y="101" fill="#aec3d3" font-size="16" letter-spacing="3.5">STREET GUIDE</text>
<path d="M0 128H218" stroke="#41566a"/>
<g font-size="17" font-weight="bold" fill="{IVORY}">
<rect y="157" width="22" height="15" fill="#47647c" stroke="#a0bbcf" stroke-width="2"/>
<text x="40" y="171">Streets and rooms</text>
<circle cx="11" cy="208" r="6" fill="{MINT}"/>
<text x="40" y="214">Spawn points</text>
<circle cx="5" cy="249" r="7" fill="{CORAL}"/>
<circle cx="21" cy="249" r="7" fill="{GOLD}"/>
<text x="40" y="255">Round objectives</text>
</g>
<g transform="translate(0 334)" fill="#b7cbd8" font-size="14" font-weight="bold">
<path d="M0 0H100M0 -6V6M50 -3V3M100 -6V6" stroke="#b7cbd8" stroke-width="2"/>
<text x="112" y="5">10 m</text>
<path d="M209 -24l-10 27 10-6 10 6Z" fill="{IVORY}"/>
<text x="209" y="22" text-anchor="middle">N</text>
</g></g>"""
    ]
    floor = footprint()
    parts.append(
        f'<path d="{floor}" stroke="#a0bbcf" stroke-width="5" fill="none" stroke-linejoin="round"/>'
    )
    parts.append(f'<path d="{floor}" fill="#405d75"/>')
    for x, z in STARTS:
        px, py = pixel(x, z)
        parts.append(
            f'<circle cx="{px:g}" cy="{py:g}" r="5.5" fill="{MINT}" stroke="{INK}" stroke-width="2"/>'
        )

    labels = []
    for name, point in LOCATIONS.items():
        px, py = pixel(*point)
        if " • " in name:
            letter, location = name.split(" • ", 1)
            color = CORAL if letter == "A" else GOLD
            labels.append(f"""<g transform="translate({px:g} {py:g})" text-anchor="middle" font-weight="bold">
<circle r="31" stroke="{color}" stroke-width="2" fill="{INK}"/>
<circle r="26" fill="{color}"/>
<text y="11" font-size="31" fill="{INK}">{letter}</text>
<text y="{-40 if letter == "B" else 50}" font-size="17" fill="{IVORY}">{escape(location)}</text>
</g>""")
            continue
        x, y = LABELS.get(name, (px, py))
        if name in LABELS:
            parts.append(f"""<path d="M{px:g} {py:g}L{x:g} {y:g}" stroke="#bbd3e1" stroke-width="1.5"/>
<circle cx="{px:g}" cy="{py:g}" r="3" fill="{IVORY}" stroke="{INK}"/>""")
        color = MINT if name.endswith("Spawn") else IVORY
        labels.append(f"""<g transform="translate({x:g} {y + 5:g})" text-anchor="middle" font-size="16" font-weight="bold" stroke-linejoin="round">
<text aria-hidden="true" stroke="{INK}" stroke-width="4">{escape(name)}</text>
<text fill="{color}">{escape(name)}</text></g>""")
    return "\n".join([*parts, *labels, "</svg>", ""])


if __name__ == "__main__":
    OUTPUT.write_text(guide(), encoding="utf-8")

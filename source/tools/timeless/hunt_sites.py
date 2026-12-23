"""Player-facing loot sources. Only label a search area for mapped surface spawns."""
from collections import defaultdict
from functools import lru_cache
from pathlib import Path
import re

BLOCK = re.compile(r'^  ([\w-]+):[ \t]*\n(.*?)(?=^  \S|^\S|\Z)', re.M | re.S)
POINT = re.compile(r'\[(-?[\d.]+),\s*-?[\d.]+,\s*(-?[\d.]+)\]')


def inside_patch(block):
    """Find an interior point of a region, avoiding its cutouts and concave bays."""
    exterior, _, holes = block.partition('    holes:')
    rings = []
    for ring in [exterior, *re.split(r'^      -\s+-(?= \[)', holes, flags=re.M)]:
        points = [(float(x), float(z)) for x, z in POINT.findall(ring)]
        if len(points) >= 3:
            rings.append(points)
    if not rings or 'poly:' not in exterior:
        return None
    zs = [z for x, z in rings[0]]
    low, high = min(zs), max(zs)
    best = (0, None)
    for n in (5, 3, 7, 1, 9):
        z = low + (high - low) * n / 10
        cuts = sorted(x1 + (x2 - x1) * (z - z1) / (z2 - z1)
                      for pts in rings for (x1, z1), (x2, z2) in zip(pts, pts[1:] + pts[:1])
                      if (z1 > z) != (z2 > z))
        for left, right in zip(cuts[::2], cuts[1::2]):
            if right - left > best[0]:
                best = right - left, [round((left + right) * 0.5, 2), round(z, 2)]
    return best[1]


def field(block, key):
    m = re.search(r'^    ' + key + r':[ \t]+([^\n#]+)', block, re.M)
    return m[1].strip().strip("'\"") if m else ''


@lru_cache(maxsize=1)
def collect(directory, zone_numbers, item_numbers):
    zones, items = dict(zone_numbers), dict(item_numbers)
    drops = defaultdict(list)
    for path in sorted(Path(directory).glob('*/mobs.yaml')):
        z = zones.get(path.parent.name.upper())
        if not z:
            continue
        body = path.read_text(encoding='utf-8-sig')
        templates, _, spawns = body.partition('\nspawns:\n')
        active = defaultdict(list)
        for _, record in BLOCK.findall(spawns.partition('\nslots:')[0]):
            name = field(record, 'template')
            levels = re.fullmatch(r'\[(\d+),\s*(\d+)\]', field(record, 'level'))
            # Exclude high-level replacements, including Grounds of Valor and exemplar mobs.
            if not name or not levels or int(levels[1]) < 1 or int(levels[2]) > 95:
                continue
            active[name].append((field(record, 'region'), field(record, 'script'), int(levels[1])))
        regions = None
        pins = {}
        for name, block in BLOCK.findall(templates):
            if name not in active or re.match(r'(Locus|Apex|Idle_Drifter)_', name):
                continue
            kinds = field(block, 'type')
            if any(k in kinds for k in ('fished', 'event', 'battlefield')):
                continue
            loot = re.search(r'^      drops:\n((?:^        .*\n)+)', block, re.M)
            if not loot:
                continue
            ids = {items[s.upper()] for s in re.findall(r'^          item: +(\w+)', loot[1], re.M)
                   if s.upper() in items}
            if not ids:
                continue
            spots = active[name]
            display = field(block, 'display_name') or spots[0][1] or re.sub(r'_\d+$', '', name)
            display = display.replace('_', ' ').strip()
            nm = 'notorious' in kinds
            pin = None
            # Use the most common walking area. Script-only spawns and special
            # encounters get a zone hint without claiming a known position.
            if 'scripted' not in block and any(s[0] for s in spots):
                if regions is None:
                    region_file = path.with_name('regions.yaml')
                    regions = dict(BLOCK.findall(region_file.read_text(encoding='utf-8-sig'))) if region_file.exists() else {}
                counts = defaultdict(int)
                for key, _, _ in spots:
                    if key in regions:
                        counts[key] += 1
                for key in sorted(counts, key=lambda k: (-counts[k], k)):
                    if key not in pins:
                        pins[key] = inside_patch(regions[key])
                    pin = pins[key]
                    if pin:
                        break
            row = [z, display, nm, pin, min(s[2] for s in spots)]
            for iid in sorted(ids):
                if not any(other[:3] == row[:3] for other in drops[iid]):
                    drops[iid].append(row)
    return drops


def in_era(zones, era, items):
    return collect('data/zones', tuple((name, z) for name, z in zones.items() if era(z)), tuple(items.items()))

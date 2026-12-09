"""The Vanity Mirror (item 78): an ornate wall mirror for the Mog House, where players change their look.

Owner 2026-12-09: "Mirror in Mog House ... ornate and fun to look at." Timeless's own dress: champagne gilt and
pewter, the logo hourglass and its star crystal.

- An arched oval of silvered glass (its reflection baked: the warm room behind you, a window's glow, a soft sheen).
- A gilt frame swept round it: an inner bead, a carved ogee with acanthus leaves, a pewter cove and an outer rim.
- The crest: a gilt sunburst behind a pewter hourglass medallion, the star crystal above it spinning slowly.
- C-scrolls at either side, a scrolled apron below with a small star crystal.
- Two sconces on curling arms, their candle flames bobbing.

Art space: y up from the floor, x across, z out of the wall toward the room; the wall is z = 0. Furniture space (what
the client draws): origin at the wall slot (3.0 above a 1F floor), -y up, turned 180 degrees about x like the
aquarium (so -z is the room). The whole piece is also drawn mirrored through the wall plane, so it faces the room
whichever way the wall slot turns it (the back half stays inside the wall).
"""
import os, sys
import numpy as np
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, '..', 'aquarium'))
import r3d
from r3d import Mesh, normalize, C, mix, fbm, grid_tris, grid_normals, tube, sphere, flat_poly, render, save, _n
from tank2 import box, lathe, octa, star_crystal

GLASS, GILT, PEWTER, CRYSTAL, WAX, FLAME, HGGLASS, HGSAND, BACKBOARD, CARVED, BEAD, STARBAND = range(2000, 2012)
NAMES = {GLASS: 'glass', GILT: 'gilt', PEWTER: 'pewter', CRYSTAL: 'crystal', WAX: 'wax', FLAME: 'flame',
         HGGLASS: 'hgglass', HGSAND: 'hgsand', BACKBOARD: 'back', CARVED: 'carved', BEAD: 'bead', STARBAND: 'stars'}

SLOT_H = 3.0                    # the 1F wall slots' height above the floor (client furniture.rs WALL_1F)
CY = 1.78                       # the glass's centre height
GA, GB = 0.53, 1.02             # the glass's half width and half height (an oval)
CREST_Y = CY + GB + 0.33        # the crest medallion's centre
CRYSTAL_Y = CREST_Y + 0.36      # the spinning star crystal's centre
SCONCE_X, SCONCE_Y = 0.98, 1.52 # the candle cups


# ----------------------------------------------------------------------------- shapes

def ellipse(t, a, b, cy=CY):
    return np.stack([a * np.sin(t), cy + b * np.cos(t)], -1)


def ring_sweep(m, profile, part, a=GA, b=GB, cy=CY, n=_n(220), layer=0):
    """A profile swept round the oval: profile = [(out, z), ...] in metres beyond the glass edge (out) and in front
    of the wall (z). Its uv: (round the oval 0..1, along the profile 0..1)."""
    prof = np.asarray(profile, float)
    t = np.linspace(0, 2 * np.pi, n + 1)
    e = ellipse(t, a, b, cy)
    d = np.stack([a * np.cos(t), -b * np.sin(t)], -1)          # tangent
    out = normalize(np.stack([-d[:, 1], d[:, 0]], -1))          # outward normal in the wall plane
    out *= np.sign(np.sum(out * (e - [0, cy]), -1, keepdims=True))
    P = e[:, None, :] + out[:, None, :] * prof[None, :, 0:1]
    P = np.concatenate([P, np.broadcast_to(prof[None, :, 1:2], (len(t), len(prof), 1))], -1).reshape(-1, 3)
    L = np.r_[0, np.cumsum(np.linalg.norm(np.diff(prof, axis=0), axis=1))]
    UV = np.stack(np.meshgrid(t / (2 * np.pi), L / L[-1], indexing='ij'), -1).reshape(-1, 2)
    T = grid_tris(len(t), len(prof))
    N = grid_normals(P, len(t), len(prof))
    # face away from the oval's middle line / the wall
    c = np.stack([np.zeros(len(P)), np.full(len(P), cy), np.full(len(P), -0.2)], 1)
    flip = np.sum(N * (P - c), 1) < 0
    N[flip] *= -1
    m.add(P, N, UV, T, part, layer)


def oval_disc(m, a, b, z, part, cy=CY, n_r=_n(8), n_t=_n(160), layer=0):
    rs = np.linspace(0, 1, n_r); t = np.linspace(0, 2 * np.pi, n_t + 1)
    R, Tt = np.meshgrid(rs, t, indexing='ij')
    X, Y = a * R * np.sin(Tt), cy + b * R * np.cos(Tt)
    P = np.stack([X, Y, np.full_like(X, z)], -1).reshape(-1, 3)
    UV = np.stack([(X / a + 1) / 2, (Y - cy) / b * 0.5 + 0.5], -1).reshape(-1, 2)
    m.add(P, np.tile([0, 0, 1.0], (len(P), 1)), UV, grid_tris(n_r, n_t + 1), part, layer)


def ray(m, base_c, ang, length, w0, z, part):
    """One sunburst ray: a flat, slightly bevelled spike in the wall plane."""
    d = np.array([np.sin(ang), np.cos(ang)]); s = np.array([-d[1], d[0]])
    b = np.asarray(base_c, float)
    tip = b + d * length
    pts = [np.r_[b + s * w0, z], np.r_[b + d * length * 0.55 + s * w0 * 0.45, z + 0.012], np.r_[tip, z + 0.004],
           np.r_[b + d * length * 0.55 - s * w0 * 0.45, z + 0.012], np.r_[b - s * w0, z]]
    m.add(*_fan(pts, part))


def _fan(pts, part):
    pts = np.asarray(pts, float); c = pts.mean(0) + [0, 0, 0.01]
    P = np.vstack([c, pts]); n = len(pts)
    T = np.array([(0, 1 + i, 1 + (i + 1) % n) for i in range(n - 1)])
    N = np.tile([0, 0, 1.0], (len(P), 1))
    UV = (P[:, :2] - P[:, :2].min(0)) / np.maximum(np.ptp(P[:, :2], 0), 1e-6)
    return P, N, UV, T, part


def scroll(m, c, sign, size, part, z=0.07, turns=1.6):
    """A C-scroll: a spiral tube, thick at its root and curling in to a small volute."""
    def curve(u):
        th = u * turns * 2 * np.pi
        r = size * (1 - 0.78 * u)
        x = c[0] + sign * (r * np.sin(th) * 0.55)
        y = c[1] + r * np.cos(th) - size * (1 - u) * 0.9
        return np.stack([x, y, np.full_like(u, z) + 0.03 * np.sin(u * np.pi)], 1)
    m.add(*tube(curve, lambda u: 0.032 * (1 - 0.6 * u) + 0.007, n=80, nv=12), part)


def leaf(m, c, ang, size, z, part):
    """A small acanthus leaf (cast relief on the apron and crest)."""
    d = np.array([np.sin(ang), np.cos(ang)]); s = np.array([-d[1], d[0]]); c = np.asarray(c, float)
    pts = []
    for k in np.linspace(0, 1, 9):
        w = np.sin(np.pi * k) * (0.42 + 0.12 * np.cos(k * 14)) * size
        pts.append(np.r_[c + d * size * k + s * w, z + 0.02 * np.sin(np.pi * k)])
    for k in np.linspace(1, 0, 9)[1:-1]:
        w = np.sin(np.pi * k) * (0.42 + 0.12 * np.cos(k * 14)) * size
        pts.append(np.r_[c + d * size * k - s * w, z + 0.02 * np.sin(np.pi * k)])
    m.add(*_fan(pts, part))


def candle(m, x, y):
    """A sconce: an arm curling out of the frame, a drip pan, a cup and a candle (the flame is its own group)."""
    side = np.sign(x)
    cz = 0.30
    p0 = np.array([side * (GA + 0.27), y - 0.3, 0.07]); p3 = np.array([x, y - 0.07, cz])
    p1 = p0 + [side * 0.22, -0.06, 0.02]; p2 = p3 + [0.0, -0.22, -0.02]
    def arm(u):
        u = u[:, None]
        return (1 - u) ** 3 * p0 + 3 * (1 - u) ** 2 * u * p1 + 3 * (1 - u) * u ** 2 * p2 + u ** 3 * p3
    m.add(*tube(arm, lambda u: 0.024 - 0.008 * u, n=40, nv=12), GILT)
    sphere_part(m, p0 + [side * 0.01, 0, 0.0], 0.04, GILT)
    lathe(m, lambda yy: 0.11 - 0.07 * ((yy - (y - 0.06)) / 0.04) ** 2, y - 0.06, y - 0.02, GILT, n=8, nr=28, cx=x, cz=cz)
    lathe(m, lambda yy: 0.045 + 0.02 * (yy - (y - 0.02)) / 0.09, y - 0.02, y + 0.07, GILT, n=8, nr=24, cx=x, cz=cz)
    lathe(m, lambda yy: np.full_like(yy, 0.028), y + 0.07, y + 0.27, WAX, n=10, nr=20, cx=x, cz=cz)


def rosette(m, c, r, z):
    """A gilt rosette: a domed boss ringed by eight petals."""
    cx, cy = c
    for k in range(8):
        a = k * np.pi / 4
        d = np.array([np.sin(a), np.cos(a)])
        pts = [np.r_[cx + d[0] * r * 0.35 + d[1] * r * 0.22, cy + d[1] * r * 0.35 - d[0] * r * 0.22, z + 0.01],
               np.r_[cx + d[0] * r, cy + d[1] * r, z + 0.005],
               np.r_[cx + d[0] * r * 0.35 - d[1] * r * 0.22, cy + d[1] * r * 0.35 + d[0] * r * 0.22, z + 0.01]]
        m.add(*_fan(pts, GILT))
    m.add(*sphere((cx, cy, z + 0.01), r * 0.42, n=10, scale=(1, 1, 0.6)), GILT)


def scallop(m, c, r, z, ribs=13):
    """A scallop shell fanning down from c: ribbed, domed, its rim scalloped."""
    cx, cy = c
    rs = np.linspace(0.04, 1, _n(14)); th = np.linspace(np.radians(-80), np.radians(80), _n(60))
    R, TH = np.meshgrid(rs, th, indexing='ij')
    edge = 1 - 0.07 * np.abs(np.cos(TH * ribs / 2 * 2)) ** 0.5
    Rr = R * edge
    X = cx + r * Rr * np.sin(TH); Y = cy - r * Rr * np.cos(TH) * 0.85
    Z = z + 0.07 * (1 - R ** 2) + 0.014 * np.cos(TH * ribs) ** 2 * R
    P = np.stack([X, Y, Z], -1).reshape(-1, 3)
    UV = np.stack([R, (TH - TH.min()) / np.ptp(TH)], -1).reshape(-1, 2)
    T = grid_tris(len(rs), len(th)); N = grid_normals(P, len(rs), len(th))
    N[N[:, 2] < 0] *= -1
    m.add(P, N, UV, T, GILT)


def sphere_part(m, c, r, part):
    m.add(*sphere(c, r, n=12), part)


def hourglass(m, c, s, z):
    """The logo hourglass, small: pewter caps and posts, glass bulbs with sand."""
    cx, cy = c
    for yy in (cy - s * 0.52, cy + s * 0.44):
        lathe(m, lambda q: np.full_like(q, s * 0.3), yy, yy + s * 0.08, PEWTER, n=4, nr=24, cx=cx, cz=z)
    for dx in (-1, 1):
        lathe(m, lambda q: np.full_like(q, s * 0.03), cy - s * 0.46, cy + s * 0.46, PEWTER, n=6, nr=10, cx=cx + dx * s * 0.25, cz=z)
    prof = lambda q: s * (0.04 + 0.19 * np.abs(np.sin(np.clip((q - (cy - s * 0.44)) / (s * 0.88), 0, 1) * np.pi)) ** 0.8)
    lathe(m, prof, cy - s * 0.44, cy + s * 0.44, HGGLASS, n=24, nr=24, cx=cx, cz=z, layer=1)
    sand = lambda q: s * (0.03 + 0.15 * np.sin(np.clip((q - (cy - s * 0.42)) / (s * 0.3), 0, 1) * np.pi / 2))
    lathe(m, sand, cy - s * 0.42, cy - s * 0.12, HGSAND, n=10, nr=20, cx=cx, cz=z)


# ----------------------------------------------------------------------------- the groups

def group_frame():
    m = Mesh()
    # the backboard: a pewter oval behind everything, so no wall shows through gaps
    oval_disc(m, GA + 0.28, GB + 0.28, 0.012, BACKBOARD)
    # the glass, a hair proud of the bead
    oval_disc(m, GA + 0.01, GB + 0.01, 0.055, GLASS)
    # the frame's profile, inside to outside: bead, fillet, ogee (carved), cove (pewter), outer rim
    ring_sweep(m, [(-0.005, 0.05), (0.0, 0.085), (0.02, 0.095), (0.035, 0.08), (0.04, 0.07)], BEAD)          # bead
    ring_sweep(m, [(0.04, 0.07), (0.07, 0.11), (0.11, 0.135), (0.15, 0.12), (0.17, 0.09)], CARVED)           # ogee
    ring_sweep(m, [(0.17, 0.09), (0.19, 0.066), (0.215, 0.066), (0.23, 0.08)], STARBAND)                      # night-sky enamel
    ring_sweep(m, [(0.23, 0.08), (0.245, 0.105), (0.265, 0.1), (0.28, 0.05), (0.285, 0.012)], GILT)          # rim
    # the crest: a sunburst of 15 rays behind a round medallion with the hourglass
    cc = np.array([0.0, CREST_Y])
    for k in range(15):
        ang = np.radians(-84 + k * 12)
        ray(m, cc, ang, 0.36 if k % 2 == 0 else 0.25, 0.055 if k % 2 == 0 else 0.04, 0.03, GILT)
    ring_sweep(m, [(-0.005, 0.07), (0.02, 0.11), (0.04, 0.1), (0.05, 0.06)], GILT, a=0.15, b=0.15, cy=CREST_Y, n=_n(64))
    oval_disc(m, 0.15, 0.15, 0.065, PEWTER, cy=CREST_Y, n_t=_n(64))
    hourglass(m, (0.0, CREST_Y), 0.22, 0.12)
    # the crystal's little gilt cradle
    lathe(m, lambda q: 0.03 + 0.05 * (q - (CRYSTAL_Y - 0.2)) / 0.08, CRYSTAL_Y - 0.2, CRYSTAL_Y - 0.12, GILT, n=6, nr=20, cz=0.1)
    # C-scrolls at the sides, curling outward, and leaves where they meet the frame
    for sgn in (-1, 1):
        scroll(m, (sgn * (GA + 0.3), CY + 0.38), sgn, 0.2, GILT)
        scroll(m, (sgn * (GA + 0.27), CY - 0.42), sgn, 0.16, GILT, turns=1.3)
        rosette(m, (sgn * (GA + 0.285), CY + 0.02), 0.075, 0.09)
        rosette(m, (sgn * 0.2, CREST_Y - 0.2), 0.05, 0.1)
    # the apron below: a scallop shell, a pewter cartouche with a star crystal, and a crystal drop hanging from it
    ac = np.array([0.0, CY - GB - 0.25])
    scallop(m, (0.0, CY - GB - 0.2), 0.26, 0.03)
    ring_sweep(m, [(-0.005, 0.07), (0.015, 0.1), (0.03, 0.07)], GILT, a=0.085, b=0.07, cy=ac[1], n=_n(48))
    oval_disc(m, 0.085, 0.07, 0.08, STARBAND, cy=ac[1], n_t=_n(48))
    star_crystal(m, (0.0, ac[1], 0.12), 0.04, CRYSTAL)
    lathe(m, lambda q: np.full_like(q, 0.006), ac[1] - 0.15, ac[1] - 0.07, GILT, n=4, nr=8, cz=0.08)
    octa(m, (0.0, ac[1] - 0.21, 0.08), 0.035, 0.075, 0.035, CRYSTAL, 45)
    # the sconces
    for sgn in (-1, 1):
        candle(m, sgn * SCONCE_X, SCONCE_Y)
    return m


def group_crystal():
    m = Mesh()
    star_crystal(m, (0.0, CRYSTAL_Y, 0.1), 0.085, CRYSTAL)
    return m, ('spin', (0.0, CRYSTAL_Y, 0.1), (0, 1, 0), 14.0)


def flame(m, x, y):
    """A flame: two crossed cards (alpha), the shape in the texture."""
    cz = 0.30; h = 0.16; w = 0.055
    for ang in (0.0, np.pi / 2):
        d = np.array([np.cos(ang), 0, np.sin(ang)]) * w
        b = np.array([x, y + 0.27, cz])
        P = np.array([b - d, b + d, b + d + [0, h, 0], b - d + [0, h, 0]])
        m.add(P, np.tile(np.cross(d, [0, 1, 0]) / w, (4, 1)), np.array([[0, 0], [1, 0], [1, 1], [0, 1]], float),
              [(0, 1, 2), (0, 2, 3)], FLAME, 1)


def group_flames():
    m = Mesh()
    for sgn in (-1, 1):
        flame(m, sgn * SCONCE_X, SCONCE_Y)
    return m, ('bob', (0.0, SCONCE_Y + 0.3, 0.3), 0.006, 1.7, 0.0, 0.0)


# ----------------------------------------------------------------------------- materials

def gilt(p):
    """Champagne gilt: soft cast tone, a fine grain, no stripes."""
    g = fbm(p[:, 0] * 9 + p[:, 2] * 9, p[:, 1] * 9) * 0.7 + fbm(p[:, 0] * 60, p[:, 1] * 60) * 0.3
    return mix(C('#6e4c18'), C('#f2d58a'), np.clip(g * 1.1 - 0.05, 0, 1))


def acanthus(uv, leaves=72):
    """Carved leaves along the ogee: u round the oval, v across the moulding."""
    u, v = uv[:, 0] * leaves, np.clip(uv[:, 1], 0, 1)
    c = u - np.floor(u)
    # each leaf: a pointed lobe from the inner edge, curling over at the top, with a central vein and two side lobes
    width = 0.46 * np.sin(np.pi * v) ** 0.7 * (1 - 0.35 * v)
    lobe = np.clip(1 - np.abs(c - 0.5) / np.maximum(width, 1e-3), 0, 1) ** 0.8
    side = np.clip(1 - np.abs(np.abs(c - 0.5) - 0.3) * 9, 0, 1) * np.clip(1 - np.abs(v - 0.35) * 4, 0, 1) * 0.6
    vein = np.clip(1 - np.abs(c - 0.5) * 22, 0, 1) * np.clip(v * 1.5, 0, 1)
    return np.clip(lobe * 0.9 + side - vein * 0.5, 0, 1)


def glass_reflection(uv):
    """The baked reflection: warm room light, a soft window glow up-left, a vignette and two faint streaks."""
    x, y = uv[:, 0] * 2 - 1, uv[:, 1] * 2 - 1           # -1..1 across, -1 bottom .. 1 top
    wall = mix(C('#3a2a1e'), C('#6b4d34'), np.clip(0.55 - y * 0.35, 0, 1))
    floor = mix(C('#2a1d14'), C('#4a3424'), np.clip(-y - 0.2, 0, 1))
    room = np.where((y < -0.35)[:, None], floor, wall)
    win = np.exp(-((x + 0.35) ** 2 * 6 + (y - 0.42) ** 2 * 4))[:, None] * C('#ffe2b0') * 0.55
    lamp = np.exp(-((x - 0.55) ** 2 * 18 + (y - 0.05) ** 2 * 10))[:, None] * C('#ffb870') * 0.25
    tint = C('#c8d4e6')
    col = room * 0.55 * tint + win + lamp + 0.06 * tint
    streak = np.clip(1 - np.abs((x + y * 0.55) - 0.25) * 7, 0, 1) ** 2 * 0.16 \
        + np.clip(1 - np.abs((x + y * 0.55) - 0.48) * 16, 0, 1) ** 2 * 0.1
    col = col + streak[:, None] * C('#f4f8ff')
    vig = np.clip(1 - (x ** 2 * 0.8 + y ** 2 * 0.6) ** 1.6 * 0.55, 0.35, 1)
    return np.clip(col * vig[:, None], 0, 1)


def material(part, uv, p, n):
    N = len(uv)
    if part == GLASS:
        col = glass_reflection(uv)
        return dict(albedo=col * 0.35, spec=2.2, gloss=160, emit=col * 0.8)
    if part == GILT:
        return dict(albedo=gilt(p), spec=1.8, gloss=80, emit=np.tile(C('#3a2e14'), (N, 1)) * 0.22)
    if part == CARVED:
        h = acanthus(uv)
        alb = gilt(p) * (0.45 + 0.75 * h[:, None])
        return dict(albedo=alb, spec=1.8, gloss=80, height=h, emit=np.tile(C('#3a2e14'), (N, 1)) * 0.22)
    if part == BEAD:
        # a string of pearls round the glass
        c = uv[:, 0] * 260 - np.floor(uv[:, 0] * 260)
        h = np.sqrt(np.clip(1 - ((c - 0.5) * 2.2) ** 2, 0, 1)) * np.sin(np.clip(uv[:, 1], 0, 1) * np.pi)
        alb = gilt(p) * (0.5 + 0.65 * h[:, None])
        return dict(albedo=alb, spec=2.0, gloss=90, height=h, emit=np.tile(C('#3a2e14'), (N, 1)) * 0.22)
    if part == STARBAND:
        # deep blue enamel with gilt stars, the logo's night
        u, v = uv[:, 0] * 90, uv[:, 1]
        cell = np.floor(u); f = u - cell
        rnd = np.sin(cell * 12.9898) * 43758.5453; rnd = rnd - np.floor(rnd)
        cy = 0.3 + 0.4 * rnd
        d = np.hypot((f - 0.5) * 1.0, (v - cy) * 1.6)
        star = np.clip(1 - d / (0.08 + 0.1 * (rnd > 0.7)), 0, 1) ** 1.5
        sparkle = np.clip(1 - np.minimum(np.abs(f - 0.5) * 9, np.abs(v - cy) * 14) - d * 3, 0, 1) * (rnd > 0.7)
        base = mix(C('#0b1430'), C('#1c2c58'), fbm(u * 0.3, v * 4) * 0.8)
        st = np.clip(star + sparkle, 0, 1)[:, None]
        return dict(albedo=base * (1 - st) + C('#f2dc9c') * st, spec=1.6, gloss=110,
                    emit=np.tile(C('#e8c880'), (N, 1)) * st * 0.5)
    if part in (PEWTER, BACKBOARD):
        brush = fbm(p[:, 0] * 90, p[:, 1] * 5)
        if part == BACKBOARD:
            return dict(albedo=mix(C('#1a120c'), C('#2c2018'), brush), spec=0.4, gloss=30)
        return dict(albedo=mix(C('#3c424e'), C('#8d96a6'), brush), spec=1.2, gloss=60)
    if part == CRYSTAL:
        f = fbm(p[:, 0] * 30, p[:, 1] * 30 + p[:, 2] * 30)
        alb = mix(C('#a8d8ff'), C('#f0f8ff'), f)
        return dict(albedo=alb, spec=2.0, gloss=120, emit=np.tile(C('#5ab0ff'), (N, 1)) * 1.6 * (0.8 + 0.4 * f[:, None]))
    if part == WAX:
        g = fbm(p[:, 1] * 40, p[:, 0] * 40)
        return dict(albedo=mix(C('#d8ccb0'), C('#f4ecd8'), g), spec=0.3, gloss=20, sss=0.6,
                    emit=np.tile(C('#ffb060'), (N, 1)) * np.clip((p[:, 1] - (SCONCE_Y + 0.17)) / 0.1, 0, 1)[:, None] * 0.4)
    if part == FLAME:
        x, y = uv[:, 0] * 2 - 1, uv[:, 1]
        shape = np.clip(1 - np.abs(x) / np.maximum(0.05, 0.85 * np.sin(np.clip(y, 0, 1) * np.pi * 0.95) * (1 - y * 0.55)), 0, 1)
        core = np.clip(1 - np.abs(x) * 3 - np.abs(y - 0.3) * 2.2, 0, 1)
        col = mix(C('#ff8a2a'), C('#fff1c0'), np.clip(core * 1.6, 0, 1))
        a = np.clip(shape * 1.6, 0, 1) * np.clip(y * 6, 0, 1)
        return dict(albedo=col, spec=0, emit=col * 1.4, alpha=a)
    if part == HGGLASS:
        fres = 0.18 + 0.5 * (1 - np.abs(n[:, 2])) ** 2
        return dict(albedo=np.tile(C('#cfe6ff'), (N, 1)), spec=1.8, gloss=120, alpha=np.clip(fres * 0.8, 0.14, 0.55),
                    emit=np.outer(fres * 0.25, C('#8fb8ff')))
    if part == HGSAND:
        g = fbm(uv[:, 0] * 20, uv[:, 1] * 20)
        return dict(albedo=mix(C('#c8a868'), C('#f0dca0'), g), spec=0.4, gloss=40, emit=np.tile(C('#6a5020'), (N, 1)) * 0.3)
    return dict(albedo=np.tile([1, 0, 1.0], (N, 1)))


# ----------------------------------------------------------------------------- previews

def scene():
    """Every group together (for the previews), with the piece mirrored through the wall as the client draws it."""
    parts = [group_frame(), group_crystal()[0], group_flames()[0]]
    P, N, UV, T, part, layer = [], [], [], [], [], []
    base = 0
    for mm in parts:
        p, n, uv, t, pa, la = mm.build()
        P.append(p); N.append(n); UV.append(uv); T.append(t + base); part.append(pa); layer.append(la); base += len(p)
    return tuple(np.concatenate(x) for x in (P, N, UV, T, part, layer))


def wall_bg(H, W):
    y = np.linspace(1, 0, H)[:, None, None]
    return mix(C('#2a1c12'), C('#5a3e28'), y).reshape(1, 1, 3) * np.ones((H, W, 1)) if False else \
        (C('#2a1c12') * (1 - y) + C('#5c4029') * y) * np.ones((H, W, 1))


if __name__ == '__main__':
    out = sys.argv[1] if len(sys.argv) > 1 else '/home/claude/mirror/out'
    os.makedirs(out, exist_ok=True)
    mesh = scene()
    lights = [((-0.4, 0.9, 0.8), (1.15, 1.02, 0.85)), ((0.8, 0.2, 0.6), (0.3, 0.32, 0.4)), ((0.0, 0.3, 1.0), (0.35, 0.3, 0.25))]
    for tag, eye, target, fov in (('front', (0.0, 1.9, 5.2), (0.0, 1.9, 0.0), 38),
                                  ('three_quarter', (2.6, 2.1, 4.2), (0.0, 1.85, 0.0), 40),
                                  ('crest', (0.6, 3.2, 1.6), (0.0, 3.0, 0.0), 34)):
        img = render(mesh, material, 900, 1100 if tag != 'crest' else 700, eye=eye, target=target, fov=fov, bloom=0.5,
                     ss=2, lights=lights, bg=wall_bg, env_up=(0.42, 0.36, 0.3), env_down=(0.18, 0.13, 0.1))
        save(img, f'{out}/mirror_{tag}.png')
        print('saved', tag, flush=True)

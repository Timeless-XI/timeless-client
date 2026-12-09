"""Export the Vanity Mirror (mirror_art.py) for the Timeless client: assets/timeless/mirror/mirror.bin.

The aquarium's bundle, version 3 (tools/timeless/aquarium/export_aquarium3.py; read by client/timeless/mirror.rs):
b"TLAQ", u32 3, u32 entries; entry = u8 kind (0 mesh, 1 png, 2 raw), u16 name length, name, u32 length, bytes.
Mesh = one group: u8 anim kind, u16 parameter count, f32 parameters, u32 models; model = u16 texture-name length,
name, u16 blending (0x8000 blended, 0x2000 two-sided), u8 variant (0), u32 vertices, u32 indices, vertices (pos
f32x3, normal f32x3, colour u32 BGRA 0x80 = 1.0, uv f32x2), indices u16.

Groups: `frame` (still), `crystal` / `crystalb` (the crest's star crystal, spinning: kind 1 pivot, axis, period),
`flames` / `flamesb` (the candle flames, bobbing: kind 2 pivot, amplitude, period, phase, yaw). The `b` groups and
the back half of `frame` are the piece mirrored through the wall plane, so it faces the room whichever way its
wall slot turns it. `icon32`: the item icon in the item DAT layout.
"""
import os, sys, struct
import numpy as np
from PIL import Image
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, '..', 'aquarium'))
import r3d
from r3d import normalize, C, render, save
from export_aquarium import bake, png, model_bytes, split, icon_raw
import mirror_art as A

OUT = sys.argv[1] if len(sys.argv) > 1 else os.path.join(HERE, '..', '..', '..', 'source', 'crates', 'vana-client',
                                                         'assets', 'timeless', 'mirror', 'mirror.bin')
SIZES = {A.GLASS: (512, 512), A.CARVED: (2048, 64), A.BEAD: (2048, 32), A.STARBAND: (2048, 32), A.GILT: (512, 512),
         A.PEWTER: (128, 128), A.BACKBOARD: (64, 64), A.CRYSTAL: (64, 64), A.WAX: (64, 64), A.FLAME: (64, 128),
         A.HGGLASS: (64, 64), A.HGSAND: (32, 32)}
GLOW = {A.CRYSTAL, A.FLAME}
FLAT = {A.GLASS}
TEX = {}


def to_f(P, N, back):
    """Art space -> furniture space (origin at the wall slot, -y up, turned about x); `back` mirrors through the wall."""
    zs = 1.0 if back else -1.0
    P2 = np.stack([P[:, 0], -(P[:, 1] - A.SLOT_H), zs * P[:, 2]], 1)
    N2 = np.stack([N[:, 0], -N[:, 1], zs * N[:, 2]], 1)
    return P2.astype(np.float32), N2.astype(np.float32)


def vcol(n, part, back):
    if part in GLOW:
        return np.full(len(n), 0x80FFFFFF, np.uint32)
    if part in FLAT:
        return np.full(len(n), 0x80808080, np.uint32)
    # lit from above-left in front of the wall (art space), both sides alike
    key = n @ normalize(np.array([-0.35, 0.8, 0.5])); fill = n @ normalize(np.array([0.7, 0.1, 0.7]))
    light = 0.55 + 0.5 * np.clip(key, 0, 1) + 0.18 * np.clip(fill, 0, 1) + 0.1 * (n[:, 1] * 0.5 + 0.5)
    col = np.repeat(light[:, None], 3, 1) * np.array([1.0, 0.97, 0.92])
    col = np.clip(col, 0, 1.99) * 128
    return (np.clip(col[:, 2], 0, 255).astype(np.uint32) | (np.clip(col[:, 1], 0, 255).astype(np.uint32) << 8)
            | (np.clip(col[:, 0], 0, 255).astype(np.uint32) << 16) | (np.uint32(0x80) << 24))


def header(kind, prm):
    return struct.pack('<BH', kind, len(prm)) + struct.pack(f'<{len(prm)}f', *[float(x) for x in prm])


def anim_header(anim, back):
    if anim is None:
        return header(0, [])
    pivot = np.asarray(anim[1], float)[None, :]
    pc, _ = to_f(pivot, np.zeros((1, 3)), back)
    if anim[0] == 'spin':
        ax = np.asarray(anim[2], float)
        ax = np.array([ax[0], -ax[1], (1 if back else -1) * ax[2]])
        return header(1, [*pc[0], *normalize(ax), anim[3]])
    if anim[0] == 'bob':
        _, _, amp, period, phase, yaw = anim
        return header(2, [*pc[0], amp, period, phase, yaw])
    raise ValueError(anim[0])


def group_bytes(gname, mesh, anim, back):
    P, N, UV, Tr, part, layer = mesh
    models = []; tris = 0
    for pid, lay, p, n, uv, tri in split(P, N, UV, Tr, part, layer):
        tex = f'tlmr{A.NAMES[pid][:6]}'
        if tex not in TEX:
            W, H = SIZES.get(pid, (64, 64))
            rgba, tuv = bake(p, n, uv, tri, A.material, pid, W, H)
            TEX[tex] = (png(rgba), (rgba[..., 3] < 250).any())
        # the uv the bake normalised to (same rule as bake: min..max of this part's uv)
        lo = uv.min(0); span = np.maximum(uv.max(0) - lo, 1e-6); tuv = (uv - lo) / span
        fp, fn = to_f(p, n, back)
        blend = 0x2000 | (0x8000 if TEX[tex][1] else 0)
        models.append(model_bytes(tex, blend, 0, fp, fn, vcol(n, pid, back), tuv.astype(np.float32), tri))
        tris += len(tri)
    print(f'{gname}: {len(models)} models, {tris} triangles', flush=True)
    return anim_header(anim, back) + struct.pack('<I', len(models)) + b''.join(models)


def icon(path32):
    mesh = A.scene()
    lights = [((-0.3, 0.9, 0.8), (1.3, 1.18, 1.0)), ((0.8, 0.2, 0.6), (0.35, 0.38, 0.45))]
    img = render(mesh, A.material, 512, 512, eye=(0.0, 1.95, 6.4), target=(0.0, 1.95, 0.0), fov=36, bloom=0.4, ss=2,
                 lights=lights, env_up=(0.45, 0.42, 0.38))
    master = path32.replace('32.png', '_master.png')
    save(img, master)
    m = Image.open(master).convert('RGBA'); m = m.crop(m.getbbox())
    side = max(m.size); sq = Image.new('RGBA', (side, side)); sq.alpha_composite(m, ((side - m.size[0]) // 2, (side - m.size[1]) // 2))
    s = sq.resize((30, 30), Image.LANCZOS); p = Image.new('RGBA', (32, 32)); p.alpha_composite(s, (1, 1))
    p.save(path32)
    return path32


def main():
    r3d.SEAM = True
    entries = []
    frame = A.group_frame().build()
    crystal, crystal_anim = A.group_crystal()
    flames, flames_anim = A.group_flames()
    crystal, flames = crystal.build(), flames.build()
    # the frame, front and back as one group (still)
    fb = group_bytes('frame', frame, None, False)
    bb = group_bytes('frame (back)', frame, None, True)
    nf = struct.unpack('<I', fb[3:7])[0]; nb = struct.unpack('<I', bb[3:7])[0]
    entries.append((0, 'frame', fb[:3] + struct.pack('<I', nf + nb) + fb[7:] + bb[7:]))
    entries.append((0, 'crystal', group_bytes('crystal', crystal, crystal_anim, False)))
    entries.append((0, 'crystalb', group_bytes('crystalb', crystal, crystal_anim, True)))
    entries.append((0, 'flames', group_bytes('flames', flames, flames_anim, False)))
    entries.append((0, 'flamesb', group_bytes('flamesb', flames, flames_anim, True)))
    for name, (data, _) in TEX.items():
        entries.append((1, name, data))
    work = os.path.join(os.path.dirname(os.path.abspath(OUT)), '_work')
    os.makedirs(work, exist_ok=True)
    entries.append((2, 'icon32', icon_raw(icon(os.path.join(work, 'mirror_icon32.png')))))
    out = b'TLAQ' + struct.pack('<II', 3, len(entries))
    for kind, name, data in entries:
        nb_ = name.encode()
        out += struct.pack('<BH', kind, len(nb_)) + nb_ + struct.pack('<I', len(data)) + data
    os.makedirs(os.path.dirname(os.path.abspath(OUT)), exist_ok=True)
    open(OUT, 'wb').write(out)
    print(f'{OUT}: {len(out) / 1e6:.2f} MB, {len(TEX)} textures', flush=True)


if __name__ == '__main__':
    main()

"""Timeless XI: Seam (Blender add-on). Designs a seamless border's join in Blender, with Blender's own tools.

Sidebar (N) > Timeless:
  1. Pick the border, Load: both zones near the line come in, the zone you stand in fixed, the other zone under one
     empty ("Zone N - move me") that moves and turns the whole of it (the fit).
  2. Work with Blender's tools: G / R / S on any piece, H to hide, X to delete, Shift+D to copy, Add (Shift+A) any new
     shape. A piece's textures can be switched off one by one (Models, below). New shapes take a zone texture from
     Texture; walls and floors from the Add buttons are made at the 3D cursor.
  3. Send to game: the changes are written into the test client's borders file; the running test client takes them
     at once (both zones rebuilt where you stand).

What goes back: the other zone's turn and offset (border yaw / offset); pieces hidden, moved / turned / scaled,
copied; textures switched off per piece; the dressings' own walls and floors deleted, or moved (they become shapes);
new shapes. Everything sent goes into one dressing per zone named for Blender ("_blender"); the others are only
trimmed. Coordinates: the game's (x, y down, z) is Blender's (x, z, -y).
"""

bl_info = {
    "name": "Timeless XI Seam",
    "author": "Timeless XI",
    "version": (1, 0, 0),
    "blender": (4, 0, 0),
    "location": "View3D > Sidebar > Timeless",
    "description": "Design Timeless XI's seamless borders and send them to the test client",
    "category": "3D View",
}

import json
import math
import os
import struct
import subprocess

import bpy
import bmesh
from mathutils import Matrix, Vector

G2B = Matrix(((1, 0, 0, 0), (0, 0, 1, 0), (0, -1, 0, 0), (0, 0, 0, 1)))
B2G = G2B.inverted()
ROOT = "Timeless Seam"


def g2b_point(p):
    return Vector((p[0], p[2], -p[1]))


def gmat(cols):
    """A game matrix (16 floats, by columns) as a Matrix."""
    return Matrix([[cols[c * 4 + r] for c in range(4)] for r in range(4)])


def to_blender(m):
    return G2B @ m @ B2G


def to_game(m):
    return B2G @ m @ G2B


def rnd(x, k=4):
    v = round(float(x), k)
    return 0.0 if v == 0 else v


# ---------------------------------------------------------------------------------------------------------------- load


def manifest_path(work):
    return os.path.join(work, "manifest.json")


def read_bin(path):
    with open(path, "rb") as f:
        return f.read()


def mesh_hash(me):
    n = len(me.vertices)
    s = 0.0
    for i, v in enumerate(me.vertices):
        s += v.co.x * (1 + i % 7) + v.co.y * 3.1 + v.co.z * 7.3
    return "%d:%.3f:%d" % (n, s, len(me.polygons))


def make_material(key, tex, work):
    name = "TS " + key
    mat = bpy.data.materials.get(name)
    if mat:
        return mat
    mat = bpy.data.materials.new(name)
    mat.use_nodes = True
    mat["ts_key"] = key
    if tex.get("src"):
        mat["ts_src"] = json.dumps(tex["src"])
    nt = mat.node_tree
    for n in list(nt.nodes):
        nt.nodes.remove(n)
    out = nt.nodes.new("ShaderNodeOutputMaterial")
    out.location = (600, 0)
    bsdf = nt.nodes.new("ShaderNodeBsdfPrincipled")
    bsdf.location = (300, 0)
    try:
        bsdf.inputs["Roughness"].default_value = 0.9
    except Exception:
        pass
    img = nt.nodes.new("ShaderNodeTexImage")
    img.location = (-400, 100)
    path = os.path.join(work, tex["file"])
    try:
        img.image = bpy.data.images.load(path, check_existing=True)
    except Exception:
        pass
    col = nt.nodes.new("ShaderNodeVertexColor")
    col.location = (-400, -150)
    col.layer_name = "Col"
    mul = nt.nodes.new("ShaderNodeVectorMath")
    mul.operation = "MULTIPLY"
    mul.location = (-150, 50)
    two = nt.nodes.new("ShaderNodeVectorMath")
    two.operation = "SCALE"
    two.location = (60, 50)
    two.inputs[3].default_value = 2.0
    nt.links.new(img.outputs["Color"], mul.inputs[0])
    nt.links.new(col.outputs["Color"], mul.inputs[1])
    nt.links.new(mul.outputs[0], two.inputs[0])
    nt.links.new(two.outputs[0], bsdf.inputs["Base Color"])
    nt.links.new(bsdf.outputs[0], out.inputs[0])
    if tex.get("alpha"):
        nt.links.new(img.outputs["Alpha"], bsdf.inputs["Alpha"])
        for attr, val in (("blend_method", "CLIP"), ("surface_render_method", "DITHERED")):
            try:
                setattr(mat, attr, val)
            except Exception:
                pass
    try:
        mat.use_backface_culling = False
    except Exception:
        pass
    return mat


def build_mesh(name, models, blob, textures, work, zone):
    """One Blender mesh from a game mesh's models (a material each)."""
    me = bpy.data.meshes.get(name)
    if me:
        return me
    verts, faces, uvs, cols, mats = [], [], [], [], []
    slots = []
    for md in models:
        n = md["n"]
        base = len(verts)
        pos = struct.unpack_from("<%df" % (n * 3), blob, md["pos"])
        uv = struct.unpack_from("<%df" % (n * 2), blob, md["uv"])
        cl = struct.unpack_from("<%dB" % (n * 4), blob, md["col"])
        tr = struct.unpack_from("<%dI" % (md["ntris"] * 3), blob, md["tris"])
        for i in range(n):
            verts.append((pos[i * 3], pos[i * 3 + 2], -pos[i * 3 + 1]))
        key = md.get("tex")
        slot = len(slots)
        slots.append(key)
        for t in range(md["ntris"]):
            a, b, c = tr[t * 3], tr[t * 3 + 1], tr[t * 3 + 2]
            if max(a, b, c) >= n:
                continue
            faces.append((base + a, base + b, base + c))
            for q in (a, b, c):
                uvs.append((uv[q * 2], 1.0 - uv[q * 2 + 1]))
                cols.append((cl[q * 4] / 255.0, cl[q * 4 + 1] / 255.0, cl[q * 4 + 2] / 255.0, 1.0))
            mats.append(slot)
    me = bpy.data.meshes.new(name)
    me.from_pydata(verts, [], faces)
    me.update()
    uvl = me.uv_layers.new(name="UVMap")
    uvl.data.foreach_set("uv", [x for p in uvs for x in p])
    ca = me.color_attributes.new("Col", "FLOAT_COLOR", "CORNER")
    ca.data.foreach_set("color", [x for c in cols for x in c])
    for key in slots:
        if key and key in textures:
            me.materials.append(make_material(key, textures[key], work))
        else:
            me.materials.append(None)
    me.polygons.foreach_set("material_index", mats)
    me.update()
    me["ts_zone"] = zone
    me["ts_hash"] = mesh_hash(me)
    return me


def collection(name, parent):
    c = bpy.data.collections.get(name)
    if not c:
        c = bpy.data.collections.new(name)
        parent.children.link(c)
    return c


def clear_root():
    root = bpy.data.collections.get(ROOT)
    if root:
        for o in list(root.all_objects):
            bpy.data.objects.remove(o, do_unlink=True)
        def drop(c):
            for ch in list(c.children):
                drop(ch)
                bpy.data.collections.remove(ch)
        drop(root)
    for me in list(bpy.data.meshes):
        if me.name.startswith("TS ") and me.users == 0:
            bpy.data.meshes.remove(me)
    return root


def load_scene(work):
    man = json.load(open(manifest_path(work)))
    blob = read_bin(os.path.join(work, "geo.bin"))
    textures = man["textures"]
    root = clear_root()
    if not root:
        root = bpy.data.collections.new(ROOT)
        bpy.context.scene.collection.children.link(root)
    a, b = man["a"], man["b"]
    a_to_b = gmat(man["a_to_b"])
    # The zone across: everything under one empty, B's coordinates carried into A's.
    empty = bpy.data.objects.new("Zone %d - move me" % b, None)
    empty.empty_display_type = "ARROWS"
    empty.empty_display_size = 3.0
    root.objects.link(empty)
    empty.matrix_world = to_blender(a_to_b.inverted())
    empty["ts_kind"] = "zone"
    empty["ts_zone"] = b
    empty["ts_start"] = [x for row in empty.matrix_world for x in row]
    hide_later = []
    for z in man["zones"]:
        zone = z["zone"]
        here = zone == a
        zc = collection("Zone %d%s" % (zone, " (fixed)" if here else " (moves)"), root)
        for p in z["placements"]:
            if p.get("door"):
                continue
            mesh_name = "TS %d %s" % (zone, p["mesh"])
            me = build_mesh(mesh_name, z["meshes"][p["mesh"]], blob, textures, work, zone)
            cut = list(p.get("cut") or [])
            if cut:
                me = cut_variant(me, cut)
            kc = collection("%d %s" % (zone, p.get("kind", "Props")), zc)
            o = bpy.data.objects.new("%d #%d %s" % (zone, p["index"], p["mesh"]), me)
            kc.objects.link(o)
            o["ts_kind"] = "place"
            o["ts_zone"] = zone
            o["ts_index"] = p["index"]
            o["ts_mesh"] = p["mesh"]
            o["ts_name"] = o.name
            o["ts_raw"] = json.dumps([p["translate"], p["rotate"], p["scale"]])
            o["ts_cut"] = cut
            m = to_blender(gmat(p["matrix"]))
            if not here:
                o.parent = empty
                o.matrix_parent_inverse = Matrix.Identity(4)
                o.matrix_basis = m
            else:
                o.matrix_world = m
            o["ts_start"] = [x for row in o.matrix_basis for x in row]
            if p.get("hidden"):
                hide_later.append(o)
        mc = collection("%d Made by dressings" % zone, zc)
        for d in z["made"]:
            me = build_mesh("TS %d %s" % (zone, d["mesh"]), z["meshes"][d["mesh"]], blob, textures, work, zone)
            o = bpy.data.objects.new("%d %s %d" % (zone, d["kind"], d["k"]), me)
            mc.objects.link(o)
            o["ts_kind"] = "made"
            o["ts_zone"] = zone
            o["ts_made"] = json.dumps({"origin": d["origin"], "kind": d["kind"], "k": d["k"]})
            m = to_blender(gmat(d["matrix"]))
            if not here:
                o.parent = empty
                o.matrix_parent_inverse = Matrix.Identity(4)
                o.matrix_basis = m
            else:
                o.matrix_world = m
            o["ts_start"] = [x for row in o.matrix_basis for x in row]
        # The line: a thin upright marker (a guide; not sent).
        if here:
            n = Vector(z["face"]["normal"])
            c = Vector(z["face"]["point"])
            side = Vector((-n.z, 0, n.x))
            pts = [c + side * 8 + Vector((0, -12, 0)), c - side * 8 + Vector((0, -12, 0)), c - side * 8 + Vector((0, 6, 0)), c + side * 8 + Vector((0, 6, 0))]
            gm = bpy.data.meshes.new("TS seam line")
            gm.from_pydata([tuple(g2b_point(p)) for p in pts], [], [(0, 1, 2, 3)])
            g = bpy.data.objects.new("Seam line (guide)", gm)
            root.objects.link(g)
            g["ts_kind"] = "guide"
            g.display_type = "WIRE"
            g.hide_select = True
            g.hide_render = True
    bpy.context.view_layer.update()
    for o in hide_later:
        try:
            o.hide_set(True)
        except Exception:
            pass
    s = bpy.context.scene
    s["ts_manifest"] = manifest_path(work)
    # A view of the line.
    zc = man["zones"][0]["centre"]
    cur = g2b_point(zc)
    s.cursor.location = cur
    for area in bpy.context.screen.areas if bpy.context.screen else []:
        if area.type == "VIEW_3D":
            for sp in area.spaces:
                if sp.type == "VIEW_3D":
                    sp.clip_end = 2000.0
                    sp.shading.type = "MATERIAL"
                    r3 = sp.region_3d
                    r3.view_location = cur
                    r3.view_distance = 30.0
    return man


def cut_variant(full, cut):
    """The mesh without the models (material slots) in `cut`."""
    key = ",".join(str(k) for k in sorted(cut))
    base = full.get("ts_base", full.name)
    name = "%s ~cut %s" % (base, key)
    me = bpy.data.meshes.get(name)
    if me:
        return me
    src = bpy.data.meshes.get(base) or full
    me = src.copy()
    me.name = name
    bm = bmesh.new()
    bm.from_mesh(me)
    gone = [f for f in bm.faces if f.material_index in cut]
    bmesh.ops.delete(bm, geom=gone, context="FACES")
    bm.to_mesh(me)
    bm.free()
    me["ts_base"] = base
    me["ts_hash"] = mesh_hash(me)
    return me


# ---------------------------------------------------------------------------------------------------------------- send


def decompose(m):
    """A game matrix as the MZB keeps a placement: translate, rotate (FUN_10179430's order), scale."""
    c0, c1, c2 = Vector(m.col[0][:3]), Vector(m.col[1][:3]), Vector(m.col[2][:3])
    kx, ky, kz = c0.length, c1.length, c2.length
    if c0.cross(c1).dot(c2) < 0:
        kx = -kx
    c0, c1, c2 = c0 / kx, c1 / ky, c2 / kz
    sy = max(-1.0, min(1.0, -c0.z))
    ry = math.asin(sy)
    rz = math.atan2(c0.y, c0.x)
    rx = math.atan2(c1.z, c2.z)
    t = m.col[3][:3]
    return [rnd(t[0]), rnd(t[1]), rnd(t[2])], [rnd(rx, 5), rnd(ry, 5), rnd(rz, 5)], [rnd(kx), rnd(ky), rnd(kz)]


def compose(t, r, k):
    """A placement's game matrix (dat/zone.rs Placement::matrix)."""
    rx, ry, rz = r
    sx, cx, sy, cy, sz, cz = math.sin(rx), math.cos(rx), math.sin(ry), math.cos(ry), math.sin(rz), math.cos(rz)
    cols = [
        [cy * cz * k[0], cy * sz * k[0], -sy * k[0], 0.0],
        [(cz * sx * sy - cx * sz) * k[1], (cx * cz + sx * sy * sz) * k[1], cy * sx * k[1], 0.0],
        [(cx * cz * sy + sx * sz) * k[2], (-cz * sx + cx * sy * sz) * k[2], cx * cy * k[2], 0.0],
        [t[0], t[1], t[2], 1.0],
    ]
    return Matrix([[cols[c][r_] for c in range(4)] for r_ in range(4)])


def same_matrix(a, b, eps=1e-4):
    return all(abs(a[i][j] - b[i][j]) < eps for i in range(4) for j in range(4))


def start_matrix(o):
    v = list(o.get("ts_start", []))
    if len(v) != 16:
        return None
    return Matrix([v[0:4], v[4:8], v[8:12], v[12:16]])


def game_matrix(o, to_zone):
    """An object's matrix in its zone's game coordinates."""
    return to_zone @ to_game(o.matrix_world)


def same_origin(a, b):
    try:
        return all(abs(float(a[i]) - float(b[i])) < 1e-3 for i in range(3))
    except Exception:
        return False


def shape_parts(o, to_zone, textures):
    """An object's faces as a dressing shape's parts, in its zone's game coordinates (one part per texture)."""
    deps = bpy.context.evaluated_depsgraph_get()
    ev = o.evaluated_get(deps)
    me = ev.to_mesh()
    me.calc_loop_triangles()
    uvl = me.uv_layers.active
    own_uv = bool(o.get("ts_uv_own", False)) and uvl is not None
    per = float(o.get("ts_per", 0.1))
    mw = to_zone @ to_game(o.matrix_world)
    nm = mw.to_3x3()
    parts = {}
    for t in me.loop_triangles:
        mat = o.material_slots[t.material_index].material if t.material_index < len(o.material_slots) else None
        src = json.loads(mat["ts_src"]) if (mat and mat.get("ts_src")) else None
        if not src:
            continue
        key = tuple(src)
        part = parts.setdefault(key, {"zone": src[0], "mesh": src[1], "model": src[2], "pos": [], "uv": [], "tris": []})
        # Its face's way, for box-mapped texture coordinates.
        gpts = []
        for li, vi in zip(t.loops, t.vertices):
            co = B2G @ me.vertices[vi].co.to_4d()
            gp = mw @ Vector((co.x, co.y, co.z, 1.0))
            gpts.append(gp.to_3d())
        fn = (gpts[1] - gpts[0]).cross(gpts[2] - gpts[0])
        ax = max(range(3), key=lambda i: abs(fn[i]))
        for k, (li, vi) in enumerate(zip(t.loops, t.vertices)):
            gp = gpts[k]
            part["pos"] += [rnd(gp.x), rnd(gp.y), rnd(gp.z)]
            if own_uv:
                u, v = uvl.data[li].uv
                part["uv"] += [rnd(u), rnd(1.0 - v)]
            else:
                a, b = [(1, 2), (0, 2), (0, 1)][ax]
                part["uv"] += [rnd(gp[a] * per), rnd(gp[b] * per)]
            part["tris"].append(len(part["pos"]) // 3 - 1)
    ev.to_mesh_clear()
    return [p for p in parts.values() if p["tris"]]


def find_dress(doc, zone, name, man_zone, off):
    for i, d in enumerate(doc.get("dress", [])):
        if d.get("zone") == zone and d.get("_blender") == name:
            return i
    centre = man_zone["centre"]
    out = man_zone.get("out") or [1, 0, 0]
    like = man_zone["placements"][0]["index"] if man_zone["placements"] else 0
    best = None
    for p in man_zone["placements"]:
        d2 = (p["translate"][0] - centre[0]) ** 2 + (p["translate"][2] - centre[2]) ** 2
        if not p.get("hidden") and (best is None or d2 < best):
            best, like = d2, p["index"]
    doc.setdefault("dress", []).append({
        "_comment": "Made in Blender (tools/blender/timeless_seam.py): %s, zone %d's side." % (name, zone),
        "_blender": name,
        "off": off,
        "zone": zone,
        "origin": [rnd(centre[0]), rnd(centre[1]), rnd(centre[2])],
        "along": [rnd(out[0]), 0.0, rnd(out[2])],
        "like": like,
    })
    return len(doc["dress"]) - 1


def send(context):
    s = context.scene
    context.view_layer.update()
    man = json.load(open(s["ts_manifest"]))
    path = s.ts_borders
    with open(path, encoding="utf-8") as f:
        doc = json.load(f)
    name = man["border"]
    border = next(b for b in doc["borders"] if b["name"] == name)
    off = bool(border.get("off", False))
    a, b = man["a"], man["b"]
    empty = next((o for o in bpy.data.objects if o.get("ts_kind") == "zone"), None)
    report = []
    # The fit: B's coordinates into A's is the empty; the border keeps A into B.
    if empty:
        m_ba = to_game(empty.matrix_world)
        m_ab = m_ba.inverted()
        yaw = math.atan2(m_ab[2][0], m_ab[0][0])
        off_v = [m_ab[0][3], m_ab[1][3], m_ab[2][3]]
        if abs(yaw - border["yaw"]) > 1e-5 or any(abs(off_v[i] - border["offset"][i]) > 1e-4 for i in range(3)):
            border["yaw"] = rnd(yaw, 6)
            border["offset"] = [rnd(x) for x in off_v]
            report.append("fit: yaw %.4f, offset %.3f %.3f %.3f" % (yaw, *off_v))
        if abs(m_ab[1][0]) > 1e-3 or abs(m_ab[0][1]) > 1e-3 or abs(m_ab[2][1]) > 1e-3:
            report.append("the other zone was tilted: only its turn about up is kept")
    zones = {z["zone"]: z for z in man["zones"]}
    a_inv = Matrix.Identity(4)
    for zone in (a, b):
        mz = zones[zone]
        to_zone = to_game(empty.matrix_world).inverted() if (zone == b and empty) else Matrix.Identity(4)
        dress = doc.setdefault("dress", [])
        di = next((i for i, d in enumerate(dress) if d.get("zone") == zone and d.get("_blender") == name), None)
        mine = dress[di] if di is not None else {}
        objs = [o for o in bpy.data.objects if o.get("ts_zone") == zone and o.get("ts_kind") in ("place", "made")]
        present = {o.get("ts_index") for o in objs if o.get("ts_kind") == "place"}
        listed = {p["index"]: p for p in mz["placements"] if not p.get("door")}
        hide, cut, place, copies, shapes = set(), {}, {}, [], []
        # The zone's own pieces.
        for o in objs:
            if o.get("ts_kind") != "place":
                continue
            i = o["ts_index"]
            original = o.name == o.get("ts_name")
            gm = game_matrix(o, to_zone)
            edited = o.data.get("ts_hash") != mesh_hash(o.data) or o.data.get("ts_zone") != zone
            if not original:
                if edited:
                    shapes.append({"name": o.name, "parts": shape_parts(o, to_zone, None)})
                else:
                    t, r, sc = decompose(gm)
                    copies.append({"mesh": o["ts_mesh"], "translate": t, "rotate": r, "scale": sc})
                continue
            hidden = not o.visible_get() if o.name in context.view_layer.objects else True
            if hidden:
                hide.add(i)
                continue
            if edited:
                hide.add(i)
                shapes.append({"name": o.name, "parts": shape_parts(o, to_zone, None)})
                continue
            if o.get("ts_cut"):
                cut[i] = sorted(int(k) for k in o["ts_cut"])
            raw = json.loads(o["ts_raw"])
            t, r, sc = decompose(gm)
            moved = not same_matrix(gm, compose(*raw), 2e-3)
            if moved:
                place[i] = (t, r, sc)
        # Deleted pieces: hidden.
        for i in listed:
            if i not in present:
                hide.add(i)
        # Other dressings: their hides, cuts and moves of these pieces are now ours.
        for k, d in enumerate(dress):
            if d.get("zone") != zone or k == di:
                continue
            if "hide" in d:
                d["hide"] = [h for h in d["hide"] if h not in listed or h in hide]
                hide -= set(d["hide"])
            for key in ("hide_models", "place", "shift"):
                if key in d:
                    d[key] = [e for e in d[key] if e.get("placement") not in listed]
        # The dressings' own pieces: deleted or hidden ones go; moved or reshaped ones become shapes.
        removals = []
        made_here = [o for o in objs if o.get("ts_kind") == "made"]
        ours_before = {"copies": list(mine.get("copies", [])), "shapes": list(mine.get("shapes", []))}
        seen = set()
        for o in made_here:
            info = json.loads(o["ts_made"])
            tag = (tuple(info["origin"]), info["kind"], info["k"])
            seen.add(tag)
            hidden = not o.visible_get() if o.name in context.view_layer.objects else True
            st = start_matrix(o)
            moved = st is None or not same_matrix(st, o.matrix_basis) or o.data.get("ts_hash") != mesh_hash(o.data)
            ours = same_origin(info["origin"], mine.get("origin")) and info["kind"] in ("copies", "shapes")
            if ours:
                # Our own copies and shapes are made again below from what Blender holds.
                old = ours_before[info["kind"]][info["k"]] if info["k"] < len(ours_before[info["kind"]]) else None
                if hidden or old is None:
                    continue
                if info["kind"] == "copies" and o.data.get("ts_hash") == mesh_hash(o.data):
                    m = game_matrix(o, to_zone)
                    # The made mesh is the copy's own (its placement's matrix): as placed.
                    t, r, sc = decompose(m)
                    copies.append({"mesh": old["mesh"], "translate": t, "rotate": r, "scale": sc})
                elif not moved:
                    shapes.append(old)
                else:
                    shapes.append({"name": old.get("name", o.name), "parts": shape_parts(o, to_zone, None)})
                continue
            if hidden:
                removals.append(tag)
            elif moved:
                removals.append(tag)
                shapes.append({"name": o.name, "parts": shape_parts(o, to_zone, None)})
        for m in mz["made"]:
            tag = (tuple(m["origin"]), m["kind"], m["k"])
            if tag not in seen and not (same_origin(m["origin"], mine.get("origin")) and m["kind"] in ("copies", "shapes")):
                removals.append(tag)
        for origin, kind, k in sorted(removals, key=lambda t: -t[2]):
            for d in dress:
                if d.get("zone") == zone and same_origin(d.get("origin"), origin) and isinstance(d.get(kind), list) and k < len(d[kind]):
                    d[kind].pop(k)
                    break
        # New shapes (no tag): those of this zone's side.
        root = bpy.data.collections.get(ROOT)
        for o in (root.all_objects if root else []):
            if o.type != "MESH" or o.get("ts_kind") or not o.visible_get():
                continue
            under_b = o.parent == empty
            if not under_b:
                fp = zones[a]["face"]
                n, c = Vector(fp["normal"]), Vector(fp["point"])
                gp = to_game(o.matrix_world).col[3].to_3d()
                under_b = n.dot(gp - c) > 0
            if (zone == b) != under_b:
                continue
            parts = shape_parts(o, to_zone, None)
            if parts:
                shapes.append({"name": o.name, "parts": parts})
            else:
                report.append("%s has no zone texture (Texture panel): left out" % o.name)
        # Ours, from scratch (made only when there is something to keep).
        if di is None and (hide or cut or place or copies or shapes):
            di = find_dress(doc, zone, name, mz, off)
            mine = dress[di]
        for key in ("hide", "hide_models", "place", "copies", "shapes"):
            mine.pop(key, None)
        if hide:
            mine["hide"] = sorted(hide)
        if cut:
            mine["hide_models"] = [{"placement": i, "models": m} for i, m in sorted(cut.items())]
        if place:
            mine["place"] = [{"placement": i, "translate": t, "rotate": r, "scale": sc} for i, (t, r, sc) in sorted(place.items())]
        if copies:
            mine["copies"] = copies
        if shapes:
            mine["shapes"] = shapes
        report.append("zone %d: %d hidden, %d cut, %d moved, %d copies, %d shapes" % (zone, len(hide), len(cut), len(place), len(copies), len(shapes)))
    text = json.dumps(doc, indent=1, ensure_ascii=False) + "\n"
    with open(path, "w", encoding="utf-8", newline="\n") as f:
        f.write(text)
    return report


# ------------------------------------------------------------------------------------------------------------------ UI


def border_items(self, context):
    path = context.scene.ts_borders
    try:
        doc = json.load(open(path, encoding="utf-8"))
        names = [b["name"] for b in doc["borders"]]
    except Exception:
        names = []
    return [(n, n, "") for n in names] or [("", "(borders file not found)", "")]


def texture_items(self, context):
    items = []
    for m in bpy.data.materials:
        if m.name.startswith("TS ") and m.get("ts_src"):
            items.append((m.name, m.name[3:], ""))
    return items or [("", "(load a border first)", "")]


class TS_OT_load(bpy.types.Operator):
    bl_idname = "timeless.seam_load"
    bl_label = "Load border"
    bl_description = "Exports the border's two zones near the line from the game files and builds them here"

    def execute(self, context):
        s = context.scene
        work = bpy.path.abspath(s.ts_work)
        os.makedirs(work, exist_ok=True)
        env = dict(os.environ)
        env["FFXI_SEAMLESS_ALL"] = "1"
        env["FFXI_BORDERS"] = s.ts_borders
        if s.ts_config:
            env["FFXI_CONFIG"] = os.path.expandvars(s.ts_config)
        cmd = [s.ts_exe, "seam-export", s.ts_border, work, "--reach", str(s.ts_reach)]
        try:
            r = subprocess.run(cmd, env=env, capture_output=True, text=True, timeout=300, creationflags=getattr(subprocess, "CREATE_NO_WINDOW", 0))
        except Exception as e:
            self.report({"ERROR"}, "Couldn't run the exporter: %s" % e)
            return {"CANCELLED"}
        if r.returncode != 0:
            self.report({"ERROR"}, (r.stderr or r.stdout or "export failed").strip().splitlines()[-1])
            return {"CANCELLED"}
        load_scene(work)
        self.report({"INFO"}, "Loaded %s" % s.ts_border)
        return {"FINISHED"}


class TS_OT_send(bpy.types.Operator):
    bl_idname = "timeless.seam_send"
    bl_label = "Send to game"
    bl_description = "Writes the changes into the test client's borders file; the running test client takes them at once"

    def execute(self, context):
        if not context.scene.get("ts_manifest"):
            self.report({"ERROR"}, "Load a border first")
            return {"CANCELLED"}
        try:
            rep = send(context)
        except Exception as e:
            self.report({"ERROR"}, "Send failed: %s" % e)
            raise
        context.scene["ts_last"] = " | ".join(rep)
        self.report({"INFO"}, "Sent: " + "; ".join(rep))
        return {"FINISHED"}


class TS_OT_toggle_model(bpy.types.Operator):
    bl_idname = "timeless.seam_toggle_model"
    bl_label = "Switch a texture of this piece on or off"
    slot: bpy.props.IntProperty()

    def execute(self, context):
        o = context.active_object
        if not o or o.get("ts_kind") != "place":
            return {"CANCELLED"}
        cut = set(int(k) for k in o.get("ts_cut", []))
        cut ^= {self.slot}
        full = bpy.data.meshes.get(o.data.get("ts_base", o.data.name)) or o.data
        o.data = cut_variant(full, sorted(cut)) if cut else full
        o["ts_cut"] = sorted(cut)
        return {"FINISHED"}


class TS_OT_assign(bpy.types.Operator):
    bl_idname = "timeless.seam_assign"
    bl_label = "Give the selected this texture"

    def execute(self, context):
        mat = bpy.data.materials.get(context.scene.ts_texture)
        if not mat:
            return {"CANCELLED"}
        for o in context.selected_objects:
            if o.type != "MESH" or o.get("ts_kind"):
                continue
            if context.mode == "EDIT_MESH" and o == context.edit_object:
                if mat.name not in [m.name for m in o.data.materials if m]:
                    o.data.materials.append(mat)
                o.active_material_index = [m.name if m else "" for m in o.data.materials].index(mat.name)
                bpy.ops.object.material_slot_assign()
            else:
                o.data.materials.clear()
                o.data.materials.append(mat)
        return {"FINISHED"}


def add_plane(context, w, h, upright):
    me = bpy.data.meshes.new("TS new")
    if upright:
        v = [(-w / 2, 0, 0), (w / 2, 0, 0), (w / 2, 0, h), (-w / 2, 0, h)]
    else:
        v = [(-w / 2, -h / 2, 0.08), (w / 2, -h / 2, 0.08), (w / 2, h / 2, 0.08), (-w / 2, h / 2, 0.08)]
    me.from_pydata(v, [], [(0, 1, 2, 3)])
    o = bpy.data.objects.new("Wall" if upright else "Floor", me)
    root = bpy.data.collections.get(ROOT)
    (root or context.scene.collection).objects.link(o)
    o.location = context.scene.cursor.location
    mat = bpy.data.materials.get(context.scene.ts_texture)
    if mat:
        me.materials.append(mat)
    for x in context.selected_objects:
        x.select_set(False)
    o.select_set(True)
    context.view_layer.objects.active = o
    return o


class TS_OT_add_wall(bpy.types.Operator):
    bl_idname = "timeless.seam_add_wall"
    bl_label = "Add a wall at the cursor"

    def execute(self, context):
        add_plane(context, 4.0, 5.0, True)
        return {"FINISHED"}


class TS_OT_add_floor(bpy.types.Operator):
    bl_idname = "timeless.seam_add_floor"
    bl_label = "Add a floor at the cursor"

    def execute(self, context):
        add_plane(context, 3.0, 6.0, False)
        return {"FINISHED"}


class TS_OT_reset_fit(bpy.types.Operator):
    bl_idname = "timeless.seam_reset_fit"
    bl_label = "Put the other zone back"

    def execute(self, context):
        e = next((o for o in bpy.data.objects if o.get("ts_kind") == "zone"), None)
        if e:
            v = list(e["ts_start"])
            e.matrix_world = Matrix([v[0:4], v[4:8], v[8:12], v[12:16]])
        return {"FINISHED"}


class TS_PT_panel(bpy.types.Panel):
    bl_label = "Timeless Seam"
    bl_idname = "TS_PT_panel"
    bl_space_type = "VIEW_3D"
    bl_region_type = "UI"
    bl_category = "Timeless"

    def draw(self, context):
        s = context.scene
        l = self.layout
        box = l.box()
        box.label(text="1. Border")
        box.prop(s, "ts_border", text="")
        box.prop(s, "ts_reach")
        box.operator("timeless.seam_load", icon="IMPORT")
        o = context.active_object
        box = l.box()
        box.label(text="2. Selected")
        if o and o.get("ts_kind") == "place":
            box.label(text="Zone %d, piece #%d: %s" % (o["ts_zone"], o["ts_index"], o["ts_mesh"]))
            full = bpy.data.meshes.get(o.data.get("ts_base", o.data.name)) or o.data
            cut = set(int(k) for k in o.get("ts_cut", []))
            box.label(text="Its textures (untick to drop near the line):")
            for i, m in enumerate(full.materials):
                row = box.row()
                on = i not in cut
                row.operator("timeless.seam_toggle_model", text=("%s" % (m.name[3:] if m else "model %d" % i)), icon="CHECKBOX_HLT" if on else "CHECKBOX_DEHLT", depress=False).slot = i
        elif o and o.get("ts_kind") == "made":
            box.label(text="Made by a dressing: move it to reshape, hide or delete to drop")
        elif o and o.get("ts_kind") == "zone":
            box.label(text="The other zone: move / turn it about up (R Z)")
            box.operator("timeless.seam_reset_fit")
        elif o and o.type == "MESH":
            box.label(text="New shape: give it a zone texture below")
        else:
            box.label(text="Pick a piece")
        box = l.box()
        box.label(text="3. New walls and floors")
        box.prop(s, "ts_texture", text="Texture")
        box.operator("timeless.seam_assign")
        row = box.row()
        row.operator("timeless.seam_add_wall")
        row.operator("timeless.seam_add_floor")
        box.label(text="Any mesh you add works too (Shift+A)")
        box = l.box()
        box.label(text="4. Game")
        box.operator("timeless.seam_send", icon="EXPORT")
        if s.get("ts_last"):
            for part in s["ts_last"].split(" | "):
                box.label(text=part)
        box = l.box()
        box.label(text="Files")
        box.prop(s, "ts_exe")
        box.prop(s, "ts_borders")
        box.prop(s, "ts_config")
        box.prop(s, "ts_work")


CLASSES = (TS_OT_load, TS_OT_send, TS_OT_toggle_model, TS_OT_assign, TS_OT_add_wall, TS_OT_add_floor, TS_OT_reset_fit, TS_PT_panel)


def register():
    S = bpy.types.Scene
    S.ts_exe = bpy.props.StringProperty(name="Client", subtype="FILE_PATH", default=r"C:\FFXILocal\TimelessClient-Seamless\target\release\vana-client.exe")
    S.ts_borders = bpy.props.StringProperty(name="Borders file", subtype="FILE_PATH", default=r"C:\FFXILocal\_work\studio_borders.json")
    S.ts_config = bpy.props.StringProperty(name="Game config", default=r"%APPDATA%\TimelessXI\config-local.json")
    S.ts_work = bpy.props.StringProperty(name="Work folder", subtype="DIR_PATH", default=r"C:\FFXILocal\_work\seam_blender")
    S.ts_border = bpy.props.EnumProperty(name="Border", items=border_items)
    S.ts_reach = bpy.props.FloatProperty(name="Reach (yalms)", default=45.0, min=10.0, max=150.0)
    S.ts_texture = bpy.props.EnumProperty(name="Texture", items=texture_items)
    for c in CLASSES:
        bpy.utils.register_class(c)


def unregister():
    for c in reversed(CLASSES):
        bpy.utils.unregister_class(c)
    S = bpy.types.Scene
    for p in ("ts_exe", "ts_borders", "ts_config", "ts_work", "ts_border", "ts_reach", "ts_texture"):
        if hasattr(S, p):
            delattr(S, p)


if __name__ == "__main__":
    register()

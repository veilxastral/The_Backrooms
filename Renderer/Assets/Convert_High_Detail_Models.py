#!/usr/bin/env python3
"""Offline CC0 glTF 2.0 / GLB -> compact optimized .bmesh v1 converter (Phase 2).

Supports both external .gltf+.bin (Poly Haven) and embedded binary .glb (Grab3D).
Reuses the exact .bmesh v1 binary layout consumed by Renderer/Mesh_Loader.rs.
"""

import argparse
from collections import defaultdict, deque
import gzip
import io
import json
import math
import os
import struct
from PIL import Image

import sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from Convert_Models_To_Mesh import (
    COMP_TYPE_MAP,
    TYPE_COUNT,
    mat4_identity,
    mat4_mul,
    mat4_from_node,
    mat3_inverse_transpose,
    transform_point,
    transform_normal,
    compute_tangents,
    tri_area,
)


def read_glb(path):
    with open(path, "rb") as f:
        magic, version, length = struct.unpack("<4sII", f.read(12))
        if magic != b"glTF" or version != 2:
            raise ValueError(f"Unsupported GLB header in {path}")
        gltf = None
        bin_data = b""
        while f.tell() < length:
            hdr = f.read(8)
            if len(hdr) < 8:
                break
            clen, ctype = struct.unpack("<II", hdr)
            chunk = f.read(clen)
            if ctype == 0x4E4F534A:  # JSON
                gltf = json.loads(chunk.decode("utf-8"))
            elif ctype == 0x004E4942:  # BIN
                bin_data = chunk
    if gltf is None:
        raise ValueError(f"Missing JSON chunk in {path}")
    return gltf, bin_data, None


def read_gltf_external(path):
    base_dir = os.path.dirname(path)
    with open(path, "r", encoding="utf-8") as f:
        gltf = json.load(f)
    buf_uri = gltf["buffers"][0]["uri"]
    with open(os.path.join(base_dir, buf_uri), "rb") as f:
        bin_data = f.read()
    return gltf, bin_data, base_dir


def read_accessor_fast(gltf, bin_data, acc_idx):
    acc = gltf["accessors"][acc_idx]
    bv = gltf["bufferViews"][acc["bufferView"]]
    fmt_c, comp_sz = COMP_TYPE_MAP[acc["componentType"]]
    ncomp = TYPE_COUNT[acc["type"]]
    count = acc["count"]
    elem_sz = comp_sz * ncomp
    stride = bv.get("byteStride", elem_sz)
    base = bv.get("byteOffset", 0) + acc.get("byteOffset", 0)
    unpack_fmt = "<" + fmt_c * ncomp

    if stride == elem_sz:
        end = base + count * elem_sz
        if ncomp == 1:
            return [v[0] for v in struct.iter_unpack(unpack_fmt, bin_data[base:end])]
        return list(struct.iter_unpack(unpack_fmt, bin_data[base:end]))

    out = []
    for i in range(count):
        vals = struct.unpack_from(unpack_fmt, bin_data, base + i * stride)
        out.append(vals if ncomp > 1 else vals[0])
    return out


def extract_image(gltf, bin_data, base_dir, img_idx):
    img_def = gltf["images"][img_idx]
    if "uri" in img_def and base_dir is not None:
        p = os.path.join(base_dir, img_def["uri"])
        if os.path.exists(p):
            return Image.open(p)
        return None
    if "bufferView" in img_def:
        bv = gltf["bufferViews"][img_def["bufferView"]]
        off = bv.get("byteOffset", 0)
        ln = bv["byteLength"]
        raw = bin_data[off : off + ln]
        return Image.open(io.BytesIO(raw))
    return None


def fast_cluster_decimate(positions, normals, uvs, indices, target_tris, use_uv_islands=True):
    orig_tris = len(indices) // 3
    if target_tris <= 0 or orig_tris <= target_tris:
        return positions, normals, uvs, indices, orig_tris

    n_verts = len(positions)
    min_x = min(p[0] for p in positions)
    max_x = max(p[0] for p in positions)
    min_y = min(p[1] for p in positions)
    max_y = max(p[1] for p in positions)
    min_z = min(p[2] for p in positions)
    max_z = max(p[2] for p in positions)
    span = max(max_x - min_x, max_y - min_y, max_z - min_z, 1e-4)

    # Lightweight vertex area estimate (skip only for ultra-dense if needed, still fast in Python)
    vert_areas = [0.0] * n_verts
    for t in range(0, len(indices), 3):
        i0, i1, i2 = indices[t], indices[t + 1], indices[t + 2]
        a = tri_area(positions[i0], positions[i1], positions[i2]) / 3.0
        vert_areas[i0] += a
        vert_areas[i1] += a
        vert_areas[i2] += a

    if use_uv_islands and orig_tris <= 60000:
        parent = list(range(n_verts))
        for t in range(0, len(indices), 3):
            i0, i1, i2 = indices[t], indices[t + 1], indices[t + 2]
            r0 = i0
            while parent[r0] != r0:
                parent[r0] = parent[parent[r0]]
                r0 = parent[r0]
            for j in (i1, i2):
                rj = j
                while parent[rj] != rj:
                    parent[rj] = parent[parent[rj]]
                    rj = parent[rj]
                if r0 != rj:
                    if r0 < rj:
                        parent[rj] = r0
                    else:
                        parent[r0] = rj
                        r0 = rj
        islands = [0] * n_verts
        for i in range(n_verts):
            r = i
            while parent[r] != r:
                r = parent[r]
            islands[i] = r
    else:
        islands = None

    # Binary search grid cell size to land cleanly near target_tris
    lo = span / 260.0
    hi = span / 8.0
    best = None
    best_diff = 10**9

    for _ in range(9):
        cell = math.sqrt(lo * hi)
        inv = 1.0 / max(cell, 1e-6)
        buckets = {}
        clusters = []
        remap = [0] * n_verts

        for i in range(n_verts):
            px, py, pz = positions[i]
            nx, ny, nz = normals[i]
            u, v = uvs[i]
            w = vert_areas[i] if vert_areas[i] > 1e-8 else 1e-8
            gx = int((px - min_x) * inv)
            gy = int((py - min_y) * inv)
            gz = int((pz - min_z) * inv)
            key = (gx, gy, gz, islands[i]) if islands is not None else (gx, gy, gz)
            ci = buckets.get(key)
            if ci is None:
                ci = len(clusters)
                buckets[key] = ci
                clusters.append([w, px * w, py * w, pz * w, nx * w, ny * w, nz * w, u * w, v * w])
            else:
                c = clusters[ci]
                c[0] += w
                c[1] += px * w
                c[2] += py * w
                c[3] += pz * w
                c[4] += nx * w
                c[5] += ny * w
                c[6] += nz * w
                c[7] += u * w
                c[8] += v * w
            remap[i] = ci

        new_idx = []
        seen_tris = set()
        for t in range(0, len(indices), 3):
            a = remap[indices[t]]
            b = remap[indices[t + 1]]
            c = remap[indices[t + 2]]
            if a == b or b == c or a == c:
                continue
            # Canonical winding deduplication
            tri_key = (a, b, c) if (a < b and a < c) else ((b, c, a) if (b < c) else (c, a, b))
            if tri_key in seen_tris:
                continue
            seen_tris.add(tri_key)
            new_idx.extend((a, b, c))

        ntris = len(new_idx) // 3
        diff = abs(ntris - target_tris)
        if diff < best_diff and ntris >= 12:
            best_diff = diff
            best = (clusters, new_idx)
        if ntris > target_tris:
            lo = cell
        else:
            hi = cell
        if ntris > 0 and abs(ntris - target_tris) / target_tris < 0.08:
            break

    if best is None:
        return positions, normals, uvs, indices, orig_tris

    clusters, new_idx = best
    # Compact unused vertices
    used = {}
    out_pos, out_nrm, out_uv, out_idx = [], [], [], []
    for i in new_idx:
        ni = used.get(i)
        if ni is None:
            ni = len(out_pos)
            used[i] = ni
            c = clusters[i]
            iw = 1.0 / c[0]
            out_pos.append((c[1] * iw, c[2] * iw, c[3] * iw))
            nx, ny, nz = c[4], c[5], c[6]
            nl = math.sqrt(nx * nx + ny * ny + nz * nz)
            out_nrm.append((nx / nl, ny / nl, nz / nl) if nl > 1e-8 else (0.0, 1.0, 0.0))
            out_uv.append((c[7] * iw, c[8] * iw))
        out_idx.append(ni)

    return out_pos, out_nrm, out_uv, out_idx, orig_tris


def convert_asset(
    src_path,
    out_path,
    target_tris=1200,
    albedo_sz=192,
    normal_sz=96,
    orm_sz=64,
    only_material=0,
    skip_blend=True,
    target_height=0.0,
    scale=1.0,
    rot_y_deg=0.0,
):
    ext = os.path.splitext(src_path)[1].lower()
    if ext == ".glb":
        gltf, bin_data, base_dir = read_glb(src_path)
    else:
        gltf, bin_data, base_dir = read_gltf_external(src_path)

    nodes = gltf.get("nodes", [])
    meshes = gltf.get("meshes", [])
    materials = gltf.get("materials", [])

    positions, normals, uvs, indices = [], [], [], []
    visited = set()

    def visit(ni, parent_xf):
        if ni in visited:
            return
        visited.add(ni)
        node = nodes[ni]
        world_xf = mat4_mul(parent_xf, mat4_from_node(node))
        nrm_xf = mat3_inverse_transpose(world_xf)
        if "mesh" in node:
            mesh = meshes[node["mesh"]]
            for prim in mesh.get("primitives", []):
                if prim.get("mode", 4) != 4:
                    continue
                midx = prim.get("material", 0)
                if only_material is not None and midx != only_material:
                    continue
                if skip_blend and midx < len(materials):
                    if materials[midx].get("alphaMode", "OPAQUE") == "BLEND":
                        continue
                attrs = prim.get("attributes", {})
                if "POSITION" not in attrs:
                    continue
                p_raw = read_accessor_fast(gltf, bin_data, attrs["POSITION"])
                n_raw = (
                    read_accessor_fast(gltf, bin_data, attrs["NORMAL"])
                    if "NORMAL" in attrs
                    else [(0.0, 1.0, 0.0)] * len(p_raw)
                )
                uv_raw = (
                    read_accessor_fast(gltf, bin_data, attrs["TEXCOORD_0"])
                    if "TEXCOORD_0" in attrs
                    else [(0.0, 0.0)] * len(p_raw)
                )
                base_v = len(positions)
                for i in range(len(p_raw)):
                    positions.append(transform_point(world_xf, p_raw[i]))
                    normals.append(transform_normal(nrm_xf, n_raw[i]))
                    u, v = uv_raw[i]
                    uvs.append((u, 1.0 - v))
                if "indices" in prim:
                    idx_raw = read_accessor_fast(gltf, bin_data, prim["indices"])
                    indices.extend(base_v + k for k in idx_raw)
                else:
                    indices.extend(base_v + k for k in range(len(p_raw)))
        for ch in node.get("children", []):
            visit(ch, world_xf)

    scenes = gltf.get("scenes", [])
    if scenes:
        for ni in scenes[gltf.get("scene", 0)].get("nodes", []):
            visit(ni, mat4_identity())
    else:
        for ni in range(len(nodes)):
            visit(ni, mat4_identity())

    if not positions or not indices:
        raise ValueError(f"No geometry extracted from {src_path}")

    # Optional Y rotation to align forward direction to -Z
    if abs(rot_y_deg) > 1e-3:
        rad = math.radians(rot_y_deg)
        cs, sn = math.cos(rad), math.sin(rad)
        positions = [(p[0] * cs + p[2] * sn, p[1], -p[0] * sn + p[2] * cs) for p in positions]
        normals = [(n[0] * cs + n[2] * sn, n[1], -n[0] * sn + n[2] * cs) for n in normals]

    # Decimate high-poly meshes cleanly
    use_islands = (len(indices) // 3) <= 50000
    positions, normals, uvs, indices, orig_tris = fast_cluster_decimate(
        positions, normals, uvs, indices, target_tris, use_uv_islands=use_islands
    )

    # Compute bounds and normalize pivot to floor (min_y == 0), centered X/Z
    min_x = min(p[0] for p in positions)
    max_x = max(p[0] for p in positions)
    min_y = min(p[1] for p in positions)
    max_y = max(p[1] for p in positions)
    min_z = min(p[2] for p in positions)
    max_z = max(p[2] for p in positions)
    raw_h = max(max_y - min_y, 1e-4)
    eff_scale = (target_height / raw_h) if target_height > 0.0 else scale
    cx = (min_x + max_x) * 0.5
    cz = (min_z + max_z) * 0.5
    positions = [
        ((p[0] - cx) * eff_scale, (p[1] - min_y) * eff_scale, (p[2] - cz) * eff_scale)
        for p in positions
    ]
    w = (max_x - min_x) * eff_scale
    h = (max_y - min_y) * eff_scale
    d = (max_z - min_z) * eff_scale

    tangents = compute_tangents(positions, normals, uvs, indices)

    mat = materials[only_material if (only_material is not None and only_material < len(materials)) else 0]
    pmr = mat.get("pbrMetallicRoughness", {})
    texs = gltf.get("textures", [])

    def get_img(tex_info):
        if not tex_info:
            return None
        tidx = tex_info["index"]
        if tidx >= len(texs):
            return None
        src = texs[tidx].get("source")
        if src is None:
            return None
        return extract_image(gltf, bin_data, base_dir, src)

    flags = 0
    use_u32 = len(positions) > 65535
    if use_u32:
        flags |= 0x08

    albedo_blob = b""
    tw, th = 0, 0
    im_bc = get_img(pmr.get("baseColorTexture"))
    if im_bc is not None and albedo_sz > 0:
        im = im_bc.convert("RGB").transpose(Image.FLIP_TOP_BOTTOM)
        im = im.resize((albedo_sz, albedo_sz), Image.Resampling.LANCZOS)
        q = im.quantize(colors=256, method=Image.Quantize.MEDIANCUT, dither=Image.Dither.NONE)
        pal = q.getpalette()[: 256 * 3]
        if len(pal) < 256 * 3:
            pal += [0] * (256 * 3 - len(pal))
        albedo_blob = bytes(pal) + q.tobytes()
        tw, th = albedo_sz, albedo_sz
        flags |= 0x01

    norm_blob = b""
    im_nrm = get_img(mat.get("normalTexture"))
    if im_nrm is not None and normal_sz > 0:
        im = im_nrm.convert("RGB").transpose(Image.FLIP_TOP_BOTTOM)
        im = im.resize((normal_sz, normal_sz), Image.Resampling.LANCZOS)
        px = list(im.get_flattened_data() if hasattr(im, "get_flattened_data") else im.getdata())
        buf = bytearray(len(px) * 2)
        for i, (r, g, _b) in enumerate(px):
            buf[i * 2] = r
            buf[i * 2 + 1] = g
        norm_blob = struct.pack("<HH", normal_sz, normal_sz) + bytes(buf)
        flags |= 0x02

    orm_blob = b""
    im_mr = get_img(pmr.get("metallicRoughnessTexture"))
    if im_mr is not None and orm_sz > 0:
        im = im_mr.convert("RGB").transpose(Image.FLIP_TOP_BOTTOM)
        im = im.resize((orm_sz, orm_sz), Image.Resampling.LANCZOS)
        px = list(im.get_flattened_data() if hasattr(im, "get_flattened_data") else im.getdata())
        mean_r = sum(p[0] for p in px) / max(len(px), 1)
        # If red channel (AO) is blank/zero (standard glTF MR without baked AO), fill AO=255
        fill_ao = mean_r < 24.0
        buf = bytearray(len(px) * 3)
        for i, (r, rough, metal) in enumerate(px):
            buf[i * 3] = rough
            buf[i * 3 + 1] = metal
            buf[i * 3 + 2] = 255 if fill_ao else r
        orm_blob = struct.pack("<HH", orm_sz, orm_sz) + bytes(buf)
        flags |= 0x04

    with open(out_path, "wb") as f:
        f.write(struct.pack("<4sHHIIHHI", b"BMSH", 1, flags, len(positions), len(indices), tw, th, 0))
        for i in range(len(positions)):
            f.write(
                struct.pack(
                    "<11f",
                    positions[i][0], positions[i][1], positions[i][2],
                    normals[i][0], normals[i][1], normals[i][2],
                    uvs[i][0], uvs[i][1],
                    tangents[i][0], tangents[i][1], tangents[i][2],
                )
            )
        fmt_i = "I" if use_u32 else "H"
        f.write(struct.pack(f"<{len(indices)}{fmt_i}", *indices))
        f.write(albedo_blob)
        f.write(norm_blob)
        f.write(orm_blob)

    raw = open(out_path, "rb").read()
    kb = len(raw) / 1024.0
    gz = len(gzip.compress(raw, compresslevel=9)) / 1024.0
    opt_tris = len(indices) // 3
    print(
        f"{os.path.basename(out_path):28s} v={len(positions):4d} t={orig_tris:6d}->{opt_tris:4d} "
        f"raw={kb:6.1f}KB gz={gz:5.1f}KB bbox=({w:.2f},{h:.2f},{d:.2f}) flags=0x{flags:02x}"
    )
    return {"file": os.path.basename(out_path), "orig_tris": orig_tris, "opt_tris": opt_tris, "raw_kb": kb, "gz_kb": gz, "bbox": (w, h, d)}


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("staging_dir")
    parser.add_argument("out_dir")
    args = parser.parse_args()
    os.makedirs(args.out_dir, exist_ok=True)
    ph = os.path.join(args.staging_dir, "polyhaven_props_cc0")
    g3 = os.path.join(args.staging_dir, "highdetail_cc0", "models")

    jobs = [
        # 12 Poly Haven CC0 1.0 horror photogrammetry props
        (f"{ph}/wheelchair_01/wheelchair_01_1k.gltf", "Wheelchair_One.bmesh", 1300, 160, 96, 64, 0, True, 0.96, 1.0, 0.0),
        (f"{ph}/power_box_01/power_box_01_1k.gltf", "Power_Box_One.bmesh", 1100, 160, 96, 64, 0, True, 0.85, 1.0, 0.0),
        (f"{ph}/korean_public_payphone_01/korean_public_payphone_01_1k.gltf", "Payphone_One.bmesh", 1200, 160, 96, 64, 0, True, 1.65, 1.0, 0.0),
        (f"{ph}/boombox/boombox_1k.gltf", "Boombox_One.bmesh", 1000, 160, 96, 64, 0, True, 0.34, 1.0, 0.0),
        (f"{ph}/portable_generator/portable_generator_1k.gltf", "Portable_Generator.bmesh", 1200, 160, 96, 64, 0, True, 0.72, 1.0, 0.0),
        (f"{ph}/rollershutter_door/rollershutter_door_1k.gltf", "Roller_Shutter_Door.bmesh", 1000, 160, 96, 64, 0, True, 2.40, 1.0, 0.0),
        (f"{ph}/worn_metal_rack/worn_metal_rack_1k.gltf", "Worn_Metal_Rack.bmesh", 1200, 160, 96, 64, 0, True, 2.05, 1.0, 0.0),
        (f"{ph}/hanging_industrial_lamp/hanging_industrial_lamp_1k.gltf", "Industrial_Lamp.bmesh", 900, 128, 96, 64, 0, True, 0.65, 1.0, 0.0),
        (f"{ph}/wall_clock/wall_clock_1k.gltf", "Wall_Clock.bmesh", 800, 160, 96, 64, 0, True, 0.42, 1.0, 0.0),
        (f"{ph}/concrete_road_barrier/concrete_road_barrier_1k.gltf", "Road_Barrier.bmesh", 800, 160, 96, 64, 0, True, 0.90, 1.0, 0.0),
        (f"{ph}/tool_cart/tool_cart_1k.gltf", "Tool_Cart.bmesh", 1300, 160, 96, 64, 0, True, 0.94, 1.0, 0.0),
        (f"{ph}/Megaphone_01/Megaphone_01_1k.gltf", "Megaphone_One.bmesh", 800, 128, 96, 64, 0, True, 0.32, 1.0, 0.0),
        # 6 Grab3D CC0 1.0 horror props (only_material=0 skips cobweb overlays)
        (f"{g3}/hospital-gurney.glb", "Hospital_Gurney.bmesh", 1300, 160, 96, 64, 0, True, 1.02, 1.0, 0.0),
        (f"{g3}/barricaded-door.glb", "Barricaded_Door.bmesh", 1200, 160, 96, 64, 0, True, 2.28, 1.0, 0.0),
        (f"{g3}/dress-form-mannequin.glb", "Dress_Mannequin.bmesh", 1100, 160, 96, 64, 0, True, 1.72, 1.0, 0.0),
        (f"{g3}/old-camcorder.glb", "Old_Camcorder.bmesh", 1000, 160, 96, 64, 0, True, 0.28, 1.0, 0.0),
        (f"{g3}/porcelain-mask.glb", "Porcelain_Mask.bmesh", 900, 160, 96, 64, 0, True, 0.30, 1.0, 0.0),
        (f"{g3}/creepy-puppet.glb", "Creepy_Puppet.bmesh", 1100, 160, 96, 64, 0, True, 0.88, 1.0, 0.0),
        # 3 Grab3D CC0 1.0 sculpted horror entities (decimated from 159k-400k tris!)
        (f"{g3}/backrooms-entity.glb", "Backrooms_Entity.bmesh", 3200, 224, 128, 64, 0, True, 2.75, 1.0, 180.0),
        (f"{g3}/horror-monster.glb", "Horror_Monster.bmesh", 2800, 224, 128, 64, 0, True, 2.15, 1.0, 180.0),
        (f"{g3}/dire-wolf.glb", "Dire_Wolf.bmesh", 2500, 224, 128, 64, 0, True, 1.05, 1.0, 180.0),
    ]

    tot_raw = 0.0
    tot_gz = 0.0
    for src, out_name, ttris, asz, nsz, osz, omat, skb, th, sc, ry in jobs:
        st = convert_asset(
            src,
            os.path.join(args.out_dir, out_name),
            target_tris=ttris,
            albedo_sz=asz,
            normal_sz=nsz,
            orm_sz=osz,
            only_material=omat,
            skip_blend=skb,
            target_height=th,
            scale=sc,
            rot_y_deg=ry,
        )
        tot_raw += st["raw_kb"]
        tot_gz += st["gz_kb"]
    print(f"TOTAL NEW (21 models): raw={tot_raw:.1f}KB ({tot_raw/1024:.2f}MB) gz={tot_gz:.1f}KB ({tot_gz/1024:.2f}MB)")


if __name__ == "__main__":
    main()

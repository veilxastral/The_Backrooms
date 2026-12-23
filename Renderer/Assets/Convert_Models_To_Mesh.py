#!/usr/bin/env python3
"""Offline CC0 glTF 2.0 -> compact optimized .bmesh v1 converter for backrooms-renderer.

Zero external Rust runtime deps: outputs a compact binary mesh (.bmesh v1) with:
  - Header (24 bytes LE): magic "BMSH", u16 version=1, u16 flags, u32 vcount,
    u32 icount, u16 tex_w, u16 tex_h, u32 reserved=0
  - Vertices: vcount * 44 bytes (pos: 3xf32, normal: 3xf32, uv: 2xf32, tangent: 3xf32)
  - Indices: icount * 2 bytes (u16) if flags & 0x08 == 0, else icount * 4 bytes (u32)
  - Optional Albedo (flags & 0x01): 256*3 RGB palette + tex_w*tex_h palette indices (u8)
  - Optional Normal XY (flags & 0x02): u16 nw, u16 nh, nw*nh*2 bytes (OpenGL tangent XY; Z reconstructed)
  - Optional ORM (flags & 0x04): u16 ow, u16 oh, ow*oh*3 bytes (R=rough, G=metal, B=AO matching SCENE_FS)

Features (v3 optimizer):
  - Hierarchical glTF node transform traversal (TRS / 4x4 matrix) with inverse-transpose normals.
  - Optional node whitelist (--include-nodes) and BLEND material filtering (--skip-blend) for clean
    single-material extraction from multi-object or glass-overlay Poly Haven assets.
  - Seam-safe, crease-preserving spatial-hash vertex clustering decimation (preserves exact UV
    islands via Union-Find + normal-cone splitting, area-weighted centroid & normal averaging).
  - Degenerate triangle removal, unused vertex compaction, and FIFO post-transform vertex-cache
    friendly triangle + vertex reordering.
  - Flips image vertically and sets v = 1 - v so OpenGL (0,0)=bottom-left and Poly Haven
    nor_gl (+Y up) align identically with computed Gram-Schmidt tangents.
"""

import argparse
from collections import defaultdict, deque
import gzip
import json
import math
import os
import struct
import sys
from PIL import Image

COMP_TYPE_MAP = {
    5120: ("b", 1),
    5121: ("B", 1),
    5122: ("h", 2),
    5123: ("H", 2),
    5125: ("I", 4),
    5126: ("f", 4),
}

TYPE_COUNT = {
    "SCALAR": 1,
    "VEC2": 2,
    "VEC3": 3,
    "VEC4": 4,
}


# ---------------------------------------------------------------------------
# Minimal 4x4 matrix math (column-major glTF order, stored row-major here)
# ---------------------------------------------------------------------------

def mat4_identity():
    return [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ]


def mat4_mul(a, b):
    out = [[0.0] * 4 for _ in range(4)]
    for r in range(4):
        for c in range(4):
            out[r][c] = (
                a[r][0] * b[0][c]
                + a[r][1] * b[1][c]
                + a[r][2] * b[2][c]
                + a[r][3] * b[3][c]
            )
    return out


def mat4_from_node(node):
    if "matrix" in node:
        m = node["matrix"]  # column-major 16 floats
        return [
            [m[0], m[4], m[8], m[12]],
            [m[1], m[5], m[9], m[13]],
            [m[2], m[6], m[10], m[14]],
            [m[3], m[7], m[11], m[15]],
        ]
    tx, ty, tz = node.get("translation", (0.0, 0.0, 0.0))
    qx, qy, qz, qw = node.get("rotation", (0.0, 0.0, 0.0, 1.0))
    sx, sy, sz = node.get("scale", (1.0, 1.0, 1.0))

    ql = math.sqrt(qx * qx + qy * qy + qz * qz + qw * qw) or 1.0
    qx, qy, qz, qw = qx / ql, qy / ql, qz / ql, qw / ql

    xx, yy, zz = qx * qx, qy * qy, qz * qz
    xy, xz, yz = qx * qy, qx * qz, qy * qz
    wx, wy, wz = qw * qx, qw * qy, qw * qz

    return [
        [(1.0 - 2.0 * (yy + zz)) * sx, (2.0 * (xy - wz)) * sy, (2.0 * (xz + wy)) * sz, tx],
        [(2.0 * (xy + wz)) * sx, (1.0 - 2.0 * (xx + zz)) * sy, (2.0 * (yz - wx)) * sz, ty],
        [(2.0 * (xz - wy)) * sx, (2.0 * (yz + wx)) * sy, (1.0 - 2.0 * (xx + yy)) * sz, tz],
        [0.0, 0.0, 0.0, 1.0],
    ]


def mat3_inverse_transpose(m):
    a00, a01, a02 = m[0][0], m[0][1], m[0][2]
    a10, a11, a12 = m[1][0], m[1][1], m[1][2]
    a20, a21, a22 = m[2][0], m[2][1], m[2][2]

    c00 = a11 * a22 - a12 * a21
    c01 = -(a10 * a22 - a12 * a20)
    c02 = a10 * a21 - a11 * a20
    c10 = -(a01 * a22 - a02 * a21)
    c11 = a00 * a22 - a02 * a20
    c12 = -(a00 * a21 - a01 * a20)
    c20 = a01 * a12 - a02 * a11
    c21 = -(a00 * a12 - a02 * a10)
    c22 = a00 * a11 - a01 * a10

    det = a00 * c00 + a01 * c01 + a02 * c02
    if abs(det) < 1e-12:
        return [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]
    inv_det = 1.0 / det
    # Cofactor matrix divided by det IS inverse-transpose
    return [
        [c00 * inv_det, c01 * inv_det, c02 * inv_det],
        [c10 * inv_det, c11 * inv_det, c12 * inv_det],
        [c20 * inv_det, c21 * inv_det, c22 * inv_det],
    ]


def transform_point(m, p):
    x, y, z = p
    return (
        m[0][0] * x + m[0][1] * y + m[0][2] * z + m[0][3],
        m[1][0] * x + m[1][1] * y + m[1][2] * z + m[1][3],
        m[2][0] * x + m[2][1] * y + m[2][2] * z + m[2][3],
    )


def transform_normal(nm, n):
    x, y, z = n
    nx = nm[0][0] * x + nm[0][1] * y + nm[0][2] * z
    ny = nm[1][0] * x + nm[1][1] * y + nm[1][2] * z
    nz = nm[2][0] * x + nm[2][1] * y + nm[2][2] * z
    nl = math.sqrt(nx * nx + ny * ny + nz * nz)
    if nl > 1e-8:
        return (nx / nl, ny / nl, nz / nl)
    return (0.0, 1.0, 0.0)


# ---------------------------------------------------------------------------
# glTF binary reading
# ---------------------------------------------------------------------------

def read_accessor(gltf, bin_data, acc_idx):
    acc = gltf["accessors"][acc_idx]
    bv = gltf["bufferViews"][acc["bufferView"]]
    fmt_c, comp_sz = COMP_TYPE_MAP[acc["componentType"]]
    ncomp = TYPE_COUNT[acc["type"]]
    count = acc["count"]
    stride = bv.get("byteStride", comp_sz * ncomp)
    base = bv.get("byteOffset", 0) + acc.get("byteOffset", 0)
    unpack_fmt = "<" + fmt_c * ncomp
    out = []
    for i in range(count):
        off = base + i * stride
        vals = struct.unpack_from(unpack_fmt, bin_data, off)
        out.append(vals if ncomp > 1 else vals[0])
    return out


# ---------------------------------------------------------------------------
# Geometry cleanup, seam-safe vertex clustering & cache optimization
# ---------------------------------------------------------------------------

def tri_area(p0, p1, p2):
    e1x, e1y, e1z = p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]
    e2x, e2y, e2z = p2[0] - p0[0], p2[1] - p0[1], p2[2] - p0[2]
    cx = e1y * e2z - e1z * e2y
    cy = e1z * e2x - e1x * e2z
    cz = e1x * e2y - e1y * e2x
    return 0.5 * math.sqrt(cx * cx + cy * cy + cz * cz)


def compute_vertex_areas(positions, indices):
    areas = [0.0] * len(positions)
    for t in range(0, len(indices), 3):
        i0, i1, i2 = indices[t], indices[t + 1], indices[t + 2]
        a = tri_area(positions[i0], positions[i1], positions[i2]) / 3.0
        areas[i0] += a
        areas[i1] += a
        areas[i2] += a
    return areas


def compute_uv_islands(n_verts, indices):
    parent = list(range(n_verts))

    def find(x):
        while parent[x] != x:
            parent[x] = parent[parent[x]]
            x = parent[x]
        return x

    def union(a, b):
        ra, rb = find(a), find(b)
        if ra != rb:
            if ra < rb:
                parent[rb] = ra
            else:
                parent[ra] = rb

    for t in range(0, len(indices), 3):
        i0, i1, i2 = indices[t], indices[t + 1], indices[t + 2]
        union(i0, i1)
        union(i1, i2)

    return [find(i) for i in range(n_verts)]


def cluster_decimate_once(positions, normals, uvs, indices, islands, vert_areas,
                          min_p, cell_size, normal_cos_thresh=0.45):
    """One pass of seam-safe, crease-preserving spatial-hash vertex clustering."""
    inv_cell = 1.0 / max(cell_size, 1e-6)
    min_x, min_y, min_z = min_p

    # Map (gx, gy, gz, island_id) -> list of sub-cluster indices
    buckets = {}
    # Sub-cluster accumulators: [wsum, px, py, pz, nx, ny, nz, u, v, ref_nx, ref_ny, ref_nz]
    clusters = []
    remap = [0] * len(positions)

    for i in range(len(positions)):
        px, py, pz = positions[i]
        nx, ny, nz = normals[i]
        u, v = uvs[i]
        w = max(vert_areas[i], 1e-8)

        gx = int(math.floor((px - min_x) * inv_cell))
        gy = int(math.floor((py - min_y) * inv_cell))
        gz = int(math.floor((pz - min_z) * inv_cell))
        key = (gx, gy, gz, islands[i])

        sub_list = buckets.get(key)
        chosen = -1
        if sub_list is not None:
            best_dot = normal_cos_thresh
            for ci in sub_list:
                c = clusters[ci]
                dot = nx * c[9] + ny * c[10] + nz * c[11]
                if dot >= best_dot:
                    best_dot = dot
                    chosen = ci
        if chosen == -1:
            chosen = len(clusters)
            clusters.append([w, px * w, py * w, pz * w, nx * w, ny * w, nz * w, u * w, v * w, nx, ny, nz])
            if sub_list is None:
                buckets[key] = [chosen]
            else:
                sub_list.append(chosen)
        else:
            c = clusters[chosen]
            c[0] += w
            c[1] += px * w
            c[2] += py * w
            c[3] += pz * w
            c[4] += nx * w
            c[5] += ny * w
            c[6] += nz * w
            c[7] += u * w
            c[8] += v * w
        remap[i] = chosen

    new_pos = []
    new_nrm = []
    new_uv = []
    for c in clusters:
        inv_w = 1.0 / c[0]
        new_pos.append((c[1] * inv_w, c[2] * inv_w, c[3] * inv_w))
        nx, ny, nz = c[4], c[5], c[6]
        nl = math.sqrt(nx * nx + ny * ny + nz * nz)
        if nl > 1e-8:
            new_nrm.append((nx / nl, ny / nl, nz / nl))
        else:
            new_nrm.append((c[9], c[10], c[11]))
        new_uv.append((c[7] * inv_w, c[8] * inv_w))

    new_idx = []
    for t in range(0, len(indices), 3):
        a = remap[indices[t]]
        b = remap[indices[t + 1]]
        c = remap[indices[t + 2]]
        if a == b or b == c or a == c:
            continue
        if tri_area(new_pos[a], new_pos[b], new_pos[c]) < 1e-9:
            continue
        new_idx.extend((a, b, c))

    return new_pos, new_nrm, new_uv, new_idx


def compact_mesh(positions, normals, uvs, indices):
    used = {}
    out_p, out_n, out_u, out_i = [], [], [], []
    for ii in indices:
        ni = used.get(ii)
        if ni is None:
            ni = len(out_p)
            used[ii] = ni
            out_p.append(positions[ii])
            out_n.append(normals[ii])
            out_u.append(uvs[ii])
        out_i.append(ni)
    return out_p, out_n, out_u, out_i


def reorder_vertex_cache(positions, normals, uvs, indices, cache_size=32):
    """Greedy FIFO-cache aware triangle reordering + first-use vertex reindexing."""
    n_verts = len(positions)
    n_tris = len(indices) // 3
    if n_tris <= 1:
        return positions, normals, uvs, indices

    adj = [[] for _ in range(n_verts)]
    for t in range(n_tris):
        b = t * 3
        adj[indices[b]].append(t)
        adj[indices[b + 1]].append(t)
        adj[indices[b + 2]].append(t)

    emitted = [False] * n_tris
    in_cache = set()
    cache_q = deque()
    tri_order = []
    scan_cursor = 0

    while len(tri_order) < n_tris:
        best_tri = -1
        best_hits = -1
        # Check triangles incident to vertices currently in cache
        candidates = set()
        for v in cache_q:
            for t in adj[v]:
                if not emitted[t]:
                    candidates.add(t)
        if candidates:
            for t in candidates:
                b = t * 3
                hits = (
                    (indices[b] in in_cache)
                    + (indices[b + 1] in in_cache)
                    + (indices[b + 2] in in_cache)
                )
                if hits > best_hits:
                    best_hits = hits
                    best_tri = t
        else:
            while scan_cursor < n_tris and emitted[scan_cursor]:
                scan_cursor += 1
            best_tri = scan_cursor

        emitted[best_tri] = True
        tri_order.append(best_tri)
        b = best_tri * 3
        for v in (indices[b], indices[b + 1], indices[b + 2]):
            if v not in in_cache:
                cache_q.append(v)
                in_cache.add(v)
                while len(cache_q) > cache_size:
                    old = cache_q.popleft()
                    in_cache.discard(old)

    reordered_idx = []
    for t in tri_order:
        b = t * 3
        reordered_idx.extend((indices[b], indices[b + 1], indices[b + 2]))
    return compact_mesh(positions, normals, uvs, reordered_idx)


def remove_degenerate_tris(positions, indices):
    out = []
    for t in range(0, len(indices), 3):
        a, b, c = indices[t], indices[t + 1], indices[t + 2]
        if a == b or b == c or a == c:
            continue
        if tri_area(positions[a], positions[b], positions[c]) < 1e-9:
            continue
        out.extend((a, b, c))
    return out


def optimize_mesh(positions, normals, uvs, indices, target_tris):
    # Clean initial degenerates and unused vertices
    indices = remove_degenerate_tris(positions, indices)
    positions, normals, uvs, indices = compact_mesh(positions, normals, uvs, indices)
    orig_tris = len(indices) // 3

    if target_tris > 0 and orig_tris > target_tris:
        min_x = min(p[0] for p in positions)
        max_x = max(p[0] for p in positions)
        min_y = min(p[1] for p in positions)
        max_y = max(p[1] for p in positions)
        min_z = min(p[2] for p in positions)
        max_z = max(p[2] for p in positions)
        max_ext = max(max_x - min_x, max_y - min_y, max_z - min_z, 1e-4)
        min_p = (min_x, min_y, min_z)

        islands = compute_uv_islands(len(positions), indices)
        vert_areas = compute_vertex_areas(positions, indices)

        # Binary search grid resolution for best match <= ~1.05 * target_tris
        lo, hi = 4, 240
        best = None
        for cos_thresh in (0.45, 0.25):
            lo, hi = 4, 240
            for _ in range(14):
                mid = (lo + hi) // 2
                cell = max_ext / float(mid)
                np_, nn_, nu_, ni_ = cluster_decimate_once(
                    positions, normals, uvs, indices, islands, vert_areas, min_p, cell, cos_thresh
                )
                nt = len(ni_) // 3
                if nt == 0:
                    lo = mid + 1
                    continue
                if best is None or (
                    (nt <= int(target_tris * 1.06) and (best[0] > int(target_tris * 1.06) or abs(nt - target_tris) < abs(best[0] - target_tris)))
                    or (best[0] > int(target_tris * 1.06) and nt < best[0])
                ):
                    best = (nt, mid, cos_thresh, np_, nn_, nu_, ni_)
                if nt > target_tris:
                    hi = mid - 1
                else:
                    lo = mid + 1
                if lo > hi:
                    break
            if best is not None and 0.60 * target_tris <= best[0] <= int(target_tris * 1.06):
                break

        if best is not None and best[0] >= 12:
            _, _, _, positions, normals, uvs, indices = best

    positions, normals, uvs, indices = reorder_vertex_cache(positions, normals, uvs, indices)
    return positions, normals, uvs, indices, orig_tris


def compute_tangents(positions, normals, uvs, indices):
    n = len(positions)
    tx = [0.0] * n
    ty = [0.0] * n
    tz = [0.0] * n

    for t in range(0, len(indices), 3):
        i0, i1, i2 = indices[t], indices[t + 1], indices[t + 2]
        p0, p1, p2 = positions[i0], positions[i1], positions[i2]
        u0, u1, u2 = uvs[i0], uvs[i1], uvs[i2]
        e1x, e1y, e1z = p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]
        e2x, e2y, e2z = p2[0] - p0[0], p2[1] - p0[1], p2[2] - p0[2]
        du1, dv1 = u1[0] - u0[0], u1[1] - u0[1]
        du2, dv2 = u2[0] - u0[0], u2[1] - u0[1]
        det = du1 * dv2 - du2 * dv1
        if abs(det) < 1e-8:
            continue
        inv = 1.0 / det
        rx = (e1x * dv2 - e2x * dv1) * inv
        ry = (e1y * dv2 - e2y * dv1) * inv
        rz = (e1z * dv2 - e2z * dv1) * inv
        for ii in (i0, i1, i2):
            tx[ii] += rx
            ty[ii] += ry
            tz[ii] += rz

    tangents = []
    for i in range(n):
        nx, ny, nz = normals[i]
        vx, vy, vz = tx[i], ty[i], tz[i]
        dot = nx * vx + ny * vy + nz * vz
        vx -= nx * dot
        vy -= ny * dot
        vz -= nz * dot
        length = math.sqrt(vx * vx + vy * vy + vz * vz)
        if length > 1e-6:
            tangents.append((vx / length, vy / length, vz / length))
        else:
            if abs(ny) < 0.9:
                ax, ay, az = 0.0, 1.0, 0.0
            else:
                ax, ay, az = 1.0, 0.0, 0.0
            cx = ay * nz - az * ny
            cy = az * nx - ax * nz
            cz = ax * ny - ay * nx
            cl = math.sqrt(cx * cx + cy * cy + cz * cz) or 1.0
            tangents.append((cx / cl, cy / cl, cz / cl))
    return tangents


# ---------------------------------------------------------------------------
# Main glTF -> .bmesh v1 conversion
# ---------------------------------------------------------------------------

def convert_gltf(
    gltf_path,
    out_path,
    albedo_sz=256,
    normal_sz=128,
    orm_sz=64,
    norm_y_min=True,
    target_tris=0,
    include_nodes=None,
    skip_blend=True,
    mat_index=0,
    scale=1.0,
):
    base_dir = os.path.dirname(gltf_path)
    gltf = json.load(open(gltf_path, "r", encoding="utf-8"))
    buf_uri = gltf["buffers"][0]["uri"]
    bin_data = open(os.path.join(base_dir, buf_uri), "rb").read()
    materials = gltf.get("materials", [])
    nodes = gltf.get("nodes", [])

    positions = []
    normals = []
    uvs = []
    indices = []

    include_set = set(include_nodes) if include_nodes else None

    def visit_node(node_idx, parent_xf):
        node = nodes[node_idx]
        world_xf = mat4_mul(parent_xf, mat4_from_node(node))
        nrm_xf = mat3_inverse_transpose(world_xf)
        node_name = node.get("name", "")
        if "mesh" in node and (include_set is None or node_name in include_set):
            mesh = gltf["meshes"][node["mesh"]]
            for prim in mesh["primitives"]:
                pm_idx = prim.get("material", 0)
                if skip_blend and pm_idx < len(materials):
                    if materials[pm_idx].get("alphaMode", "OPAQUE") == "BLEND":
                        continue
                # Skip primitives from mismatched material texture sets if include_nodes is unset
                if pm_idx != mat_index and include_set is None:
                    # Allow secondary primitives only when they share the same baseColor image
                    if mat_index < len(materials) and pm_idx < len(materials):
                        m0 = materials[mat_index].get("pbrMetallicRoughness", {}).get("baseColorTexture", {})
                        mp = materials[pm_idx].get("pbrMetallicRoughness", {}).get("baseColorTexture", {})
                        texs = gltf.get("textures", [])
                        s0 = texs[m0["index"]]["source"] if "index" in m0 else -1
                        sp = texs[mp["index"]]["source"] if "index" in mp else -2
                        if s0 != sp:
                            continue

                v_off = len(positions)
                p_list = read_accessor(gltf, bin_data, prim["attributes"]["POSITION"])
                if "NORMAL" in prim["attributes"]:
                    n_list = read_accessor(gltf, bin_data, prim["attributes"]["NORMAL"])
                else:
                    n_list = [(0.0, 1.0, 0.0)] * len(p_list)
                if "TEXCOORD_0" in prim["attributes"]:
                    uv_list = [
                        (u, 1.0 - v)
                        for (u, v) in read_accessor(gltf, bin_data, prim["attributes"]["TEXCOORD_0"])
                    ]
                else:
                    uv_list = [(0.0, 0.0)] * len(p_list)

                for i in range(len(p_list)):
                    positions.append(transform_point(world_xf, p_list[i]))
                    normals.append(transform_normal(nrm_xf, n_list[i]))
                    uvs.append(uv_list[i])

                if "indices" in prim:
                    raw_idx = read_accessor(gltf, bin_data, prim["indices"])
                    indices.extend([v_off + int(ii) for ii in raw_idx])
                else:
                    indices.extend(range(v_off, v_off + len(p_list)))

        for child_idx in node.get("children", []):
            visit_node(child_idx, world_xf)

    scenes = gltf.get("scenes", [])
    if scenes:
        root_scene = gltf.get("scene", 0)
        for ni in scenes[root_scene].get("nodes", []):
            visit_node(ni, mat4_identity())
    else:
        for ni in range(len(nodes)):
            visit_node(ni, mat4_identity())

    if not positions or not indices:
        raise ValueError(f"No geometry extracted from {gltf_path}")

    if scale != 1.0:
        positions = [(p[0] * scale, p[1] * scale, p[2] * scale) for p in positions]

    positions, normals, uvs, indices, orig_tris = optimize_mesh(
        positions, normals, uvs, indices, target_tris
    )

    # Normalize floor contact Y = 0 and center X/Z on mesh centroid bounds
    min_x = min(p[0] for p in positions)
    max_x = max(p[0] for p in positions)
    min_y = min(p[1] for p in positions)
    max_y = max(p[1] for p in positions)
    min_z = min(p[2] for p in positions)
    max_z = max(p[2] for p in positions)
    cx = (min_x + max_x) * 0.5
    cz = (min_z + max_z) * 0.5
    dy = min_y if norm_y_min else 0.0
    positions = [(p[0] - cx, p[1] - dy, p[2] - cz) for p in positions]

    tangents = compute_tangents(positions, normals, uvs, indices)

    # Extract Poly Haven PBR textures from chosen material index
    mat = materials[mat_index]
    imgs = gltf.get("images", [])
    texs = gltf.get("textures", [])

    def img_path_for_tex(tex_info):
        if not tex_info:
            return None
        tidx = tex_info["index"]
        src = texs[tidx]["source"]
        return os.path.join(base_dir, imgs[src]["uri"])

    diff_path = img_path_for_tex(mat.get("pbrMetallicRoughness", {}).get("baseColorTexture"))
    norm_path = img_path_for_tex(mat.get("normalTexture"))
    arm_path = img_path_for_tex(mat.get("pbrMetallicRoughness", {}).get("metallicRoughnessTexture"))

    flags = 0
    use_u32 = len(positions) > 65535
    if use_u32:
        flags |= 0x08

    albedo_blob = b""
    tw, th = 0, 0
    if diff_path and os.path.exists(diff_path) and albedo_sz > 0:
        im = Image.open(diff_path).convert("RGB").transpose(Image.FLIP_TOP_BOTTOM)
        im = im.resize((albedo_sz, albedo_sz), Image.Resampling.LANCZOS)
        q = im.quantize(colors=256, method=Image.Quantize.MEDIANCUT, dither=Image.Dither.NONE)
        pal = q.getpalette()[: 256 * 3]
        if len(pal) < 256 * 3:
            pal += [0] * (256 * 3 - len(pal))
        albedo_blob = bytes(pal) + q.tobytes()
        tw, th = albedo_sz, albedo_sz
        flags |= 0x01

    norm_blob = b""
    if norm_path and os.path.exists(norm_path) and normal_sz > 0:
        im = Image.open(norm_path).convert("RGB").transpose(Image.FLIP_TOP_BOTTOM)
        im = im.resize((normal_sz, normal_sz), Image.Resampling.LANCZOS)
        px = list(im.get_flattened_data() if hasattr(im, "get_flattened_data") else im.getdata())
        buf = bytearray(len(px) * 2)
        for i, (r, g, _b) in enumerate(px):
            buf[i * 2] = r
            buf[i * 2 + 1] = g
        norm_blob = struct.pack("<HH", normal_sz, normal_sz) + bytes(buf)
        flags |= 0x02

    orm_blob = b""
    if arm_path and os.path.exists(arm_path) and orm_sz > 0:
        im = Image.open(arm_path).convert("RGB").transpose(Image.FLIP_TOP_BOTTOM)
        im = im.resize((orm_sz, orm_sz), Image.Resampling.LANCZOS)
        px = list(im.get_flattened_data() if hasattr(im, "get_flattened_data") else im.getdata())
        buf = bytearray(len(px) * 3)
        # Poly Haven ARM: R=AO, G=Roughness, B=Metalness -> SCENE_FS ORM: R=Rough, G=Metal, B=AO
        for i, (ao, rough, metal) in enumerate(px):
            buf[i * 3] = rough
            buf[i * 3 + 1] = metal
            buf[i * 3 + 2] = ao
        orm_blob = struct.pack("<HH", orm_sz, orm_sz) + bytes(buf)
        flags |= 0x04

    with open(out_path, "wb") as f:
        f.write(
            struct.pack(
                "<4sHHIIHHI",
                b"BMSH",
                1,
                flags,
                len(positions),
                len(indices),
                tw,
                th,
                0,
            )
        )
        for i in range(len(positions)):
            f.write(
                struct.pack(
                    "<11f",
                    positions[i][0],
                    positions[i][1],
                    positions[i][2],
                    normals[i][0],
                    normals[i][1],
                    normals[i][2],
                    uvs[i][0],
                    uvs[i][1],
                    tangents[i][0],
                    tangents[i][1],
                    tangents[i][2],
                )
            )
        if use_u32:
            f.write(struct.pack(f"<{len(indices)}I", *indices))
        else:
            f.write(struct.pack(f"<{len(indices)}H", *indices))
        f.write(albedo_blob)
        f.write(norm_blob)
        f.write(orm_blob)

    raw = open(out_path, "rb").read()
    size_kb = len(raw) / 1024.0
    gz_kb = len(gzip.compress(raw, compresslevel=9)) / 1024.0
    opt_tris = len(indices) // 3
    w, h, d = max_x - min_x, max_y - min_y, max_z - min_z
    print(
        f"{os.path.basename(out_path):28s} verts={len(positions):4d} "
        f"tris={orig_tris:5d}->{opt_tris:4d} raw={size_kb:6.1f}KB gz={gz_kb:5.1f}KB "
        f"bbox=({w:.3f},{h:.3f},{d:.3f})"
    )
    return {
        "file": os.path.basename(out_path),
        "vcount": len(positions),
        "icount": len(indices),
        "orig_tris": orig_tris,
        "opt_tris": opt_tris,
        "raw_kb": size_kb,
        "gz_kb": gz_kb,
        "bbox": (w, h, d),
        "albedo_sz": albedo_sz,
        "normal_sz": normal_sz,
        "orm_sz": orm_sz,
    }


def main():
    parser = argparse.ArgumentParser(description="Convert CC0 glTF 2.0 assets to .bmesh v1")
    parser.add_argument("raw_dir", help="Root directory containing downloaded glTF folders")
    parser.add_argument("out_dir", help="Output directory for .bmesh files")
    parser.add_argument(
        "--pack",
        choices=["v2", "v3", "all"],
        default="v3",
        help="Which asset pack to build (default: v3; v2 keeps original 5 untouched when using v3)",
    )
    parser.add_argument("--stats-json", default="", help="Optional path to dump JSON conversion stats")
    args = parser.parse_args()
    os.makedirs(args.out_dir, exist_ok=True)

    jobs_v2 = [
        dict(rel="WetFloorSign_01/WetFloorSign_01_1k.gltf", out="wet_floor_sign.bmesh", albedo=256, normal=128, orm=64, tris=0),
        dict(rel="Television_01/Television_01_1k.gltf", out="television_01.bmesh", albedo=256, normal=128, orm=64, tris=0),
        dict(rel="Barrel_01/Barrel_01_1k.gltf", out="barrel_01.bmesh", albedo=256, normal=128, orm=64, tris=0),
        dict(rel="wooden_table_02/wooden_table_02_1k.gltf", out="wooden_table_02.bmesh", albedo=256, normal=128, orm=64, tris=0),
        dict(rel="Shelf_01/Shelf_01_1k.gltf", out="shelf_01.bmesh", albedo=256, normal=128, orm=64, tris=0),
    ]

    # Curated BACKROOMS: LIMINAL v3.0.0 CC0 1.0 Expansion Pack (12 verified Poly Haven models)
    jobs_v3 = [
        dict(id="plastic_thermos", rel="plastic_thermos/plastic_thermos_1k.gltf", out="plastic_thermos.bmesh",
             albedo=192, normal=128, orm=64, tris=1400, include=None, mat=0),
        dict(id="korean_fire_extinguisher_01", rel="korean_fire_extinguisher_01/korean_fire_extinguisher_01_1k.gltf", out="fire_extinguisher_01.bmesh",
             albedo=256, normal=128, orm=64, tris=1400, include=None, mat=0),
        dict(id="cardboard_box_01", rel="cardboard_box_01/cardboard_box_01_1k.gltf", out="cardboard_box_01.bmesh",
             albedo=192, normal=128, orm=64, tris=1500, include=None, mat=0),
        dict(id="wooden_crate_01", rel="wooden_crate_01/wooden_crate_01_1k.gltf", out="wooden_crate_01.bmesh",
             albedo=256, normal=128, orm=64, tris=1100, include=None, mat=0),
        dict(id="plastic_monobloc_chair_01", rel="plastic_monobloc_chair_01/plastic_monobloc_chair_01_1k.gltf", out="monobloc_chair_01.bmesh",
             albedo=192, normal=128, orm=64, tris=2400, include=None, mat=0),
        dict(id="SchoolChair_01", rel="SchoolChair_01/SchoolChair_01_1k.gltf", out="school_chair_01.bmesh",
             albedo=192, normal=128, orm=64, tris=1200, include=None, mat=0),
        dict(id="portable_cassette_player", rel="portable_cassette_player/portable_cassette_player_1k.gltf", out="cassette_player.bmesh",
             albedo=256, normal=128, orm=64, tris=1200, include=None, mat=0),
        dict(id="metal_trash_can", rel="metal_trash_can/metal_trash_can_1k.gltf", out="metal_trash_can.bmesh",
             albedo=192, normal=128, orm=64, tris=1300,
             include=["metal_trash_can", "metal_trash_can_lid", "metal_trash_can_handle_left", "metal_trash_can_handle_right"],
             mat=0),
        dict(id="vintage_flashlight", rel="vintage_flashlight/vintage_flashlight_1k.gltf", out="vintage_flashlight.bmesh",
             albedo=256, normal=128, orm=64, tris=1100, include=None, mat=0),
        dict(id="ClassicNightstand_01", rel="ClassicNightstand_01/ClassicNightstand_01_1k.gltf", out="classic_nightstand_01.bmesh",
             albedo=192, normal=128, orm=64, tris=1800, include=None, mat=0),
        dict(id="security_camera_01", rel="security_camera_01/security_camera_01_1k.gltf", out="security_camera_01.bmesh",
             albedo=192, normal=128, orm=64, tris=1200, include=None, mat=0),
        dict(id="steel_frame_shelves_01", rel="steel_frame_shelves_01/steel_frame_shelves_01_1k.gltf", out="steel_frame_shelves_01.bmesh",
             albedo=192, normal=128, orm=64, tris=1400, include=None, mat=0, scale=0.1),
    ]

    jobs = []
    if args.pack in ("v2", "all"):
        jobs.extend(jobs_v2)
    if args.pack in ("v3", "all"):
        jobs.extend(jobs_v3)

    stats = []
    for j in jobs:
        st = convert_gltf(
            os.path.join(args.raw_dir, j["rel"]),
            os.path.join(args.out_dir, j["out"]),
            albedo_sz=j["albedo"],
            normal_sz=j["normal"],
            orm_sz=j["orm"],
            target_tris=j["tris"],
            include_nodes=j.get("include"),
            mat_index=j.get("mat", 0),
            scale=j.get("scale", 1.0),
        )
        if "id" in j:
            st["source_id"] = j["id"]
        stats.append(st)

    if args.stats_json:
        with open(args.stats_json, "w", encoding="utf-8") as f:
            json.dump(stats, f, indent=2)


if __name__ == "__main__":
    main()

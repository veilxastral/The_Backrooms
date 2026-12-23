# BACKROOMS: LIMINAL v3.0.0 — `.bmesh` Asset Manifest

All files verified `BMSH` v1, `flags=0x07` (embedded Albedo + Normal XY + ORM), `minY == 0.000`, all triangle indices `< vcount`.

| File | Verts | Tris | Albedo | BBox (W × H × D) m | Raw KB | Gzip KB | Suggested Integration |
|---|---:|---:|---|---|---:|---:|---|
| `barrel_01.bmesh` | 2,052 | 2,682 | 256×256 | 0.56 × 0.88 × 0.56 | 212.7 | 154.7 | `PropKind::Barrel` |
| `cardboard_box_01.bmesh` | 357 | 788 | 192×192 | 0.39 × 0.33 × 0.51 | 100.7 | 75.7 | Stacked storage in `SupplyCrate` / `OfficeDesk` |
| `cassette_player.bmesh` | 1,627 | 1,196 | 256×256 | 0.17 × 0.13 × 0.04 | 185.7 | 118.0 | `SpawnItemKind::LoreNote` hero prop (scaled ~2.2×) & `OfficeDesk`/`CrtTerminal` |
| `classic_nightstand_01.bmesh` | 1,059 | 1,184 | 192×192 | 0.56 × 0.70 × 0.42 | 133.2 | 94.9 | `PropKind::MetalCabinet` / L5/L906 accent |
| `fire_extinguisher_01.bmesh` | 996 | 1,385 | 256×256 | 0.28 × 0.66 × 0.37 | 159.7 | 109.4 | Placed beside `HazardSign`, `FuseBox`, `ExitGate`, `LevelRun` |
| `metal_trash_can.bmesh` | 980 | 1,210 | 192×192 | 0.77 × 0.91 × 0.55 | 130.0 | 103.8 | `OfficeDesk` / `SchoolLocker` / `StreetLamp` cluster |
| `monobloc_chair_01.bmesh` | 1,322 | 1,202 | 192×192 | 0.64 × 0.88 × 0.63 | 144.6 | 118.3 | Poolrooms / `PoolLadder` / `PartyTable` / `Level188` |
| `plastic_thermos.bmesh` | 834 | 928 | 192×192 | 0.14 × 0.32 × 0.11 | 122.1 | 65.5 | Extra Almond Water reserve canteen beside `OfficeDesk` / `SupplyCrate` |
| `school_chair_01.bmesh` | 800 | 1,244 | 192×192 | 0.56 × 1.00 × 0.66 | 122.4 | 83.9 | `OfficeDesk` chair & `SchoolLocker` companion |
| `security_camera_01.bmesh` | 1,159 | 1,120 | 192×192 | 0.17 × 0.28 × 0.55 | 137.1 | 104.4 | Ceiling/wall-mounted above `ExitGate` / `FuseBox` |
| `shelf_01.bmesh` | 362 | 182 | 256×256 | 1.00 × 2.08 × 0.26 | 125.4 | 91.0 | `PropKind::Bookshelf` |
| `steel_frame_shelves_01.bmesh` | 1,568 | 1,406 | 192×192 | 1.10 × 2.14 × 0.50 | 156.4 | 99.9 | `PropKind::MetalCabinet` industrial warehouse rack |
| `television_01.bmesh` | 1,976 | 1,918 | 256×256 | 0.60 × 0.46 × 0.47 | 204.9 | 124.5 | `PropKind::CrtTerminal` |
| `vintage_flashlight.bmesh` | 952 | 1,137 | 256×256 | 0.10 × 0.14 × 0.30 | 156.3 | 94.9 | On `SupplyCrate` / `OfficeDesk` / `Battery` pickup display |
| `wet_floor_sign.bmesh` | 254 | 228 | 256×256 | 0.30 × 0.63 × 0.36 | 121.0 | 36.4 | `PropKind::WetFloorSign` |
| `wooden_crate_01.bmesh` | 848 | 1,070 | 256×256 | 0.82 × 0.35 × 0.41 | 151.5 | 120.7 | `PropKind::SupplyCrate` |
| `wooden_table_02.bmesh` | 200 | 196 | 256×256 | 1.13 × 0.80 × 0.71 | 118.5 | 89.8 | `PropKind::OfficeDesk` & `PropKind::PartyTable` |

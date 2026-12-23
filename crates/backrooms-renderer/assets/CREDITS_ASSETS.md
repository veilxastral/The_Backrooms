# BACKROOMS: LIMINAL v3.0.0 — 3D Asset Credits & License Audit

All 17 external 3D assets bundled under `crates/backrooms-renderer/assets/` are verified **CC0 1.0 Universal (Public Domain Dedication)** (`https://creativecommons.org/publicdomain/zero/1.0/`). Downloaded directly from Poly Haven's public unauthenticated API (`api.polyhaven.com/files/<id>`) without logins, CAPTCHAs, or bot-check workarounds on **December 23, 2026**.

Offline optimizer & converter: [`convert_cc0_to_bmesh.py`](./convert_cc0_to_bmesh.py) — outputs compact `.bmesh` v1 files (44-byte vertices, `u16` indices, spatial-hash decimation on high-poly props, median-cut 256-color RGB albedo, OpenGL tangent-space XY normal map, repacked ORM `(R=Roughness, G=Metalness, B=AO)`).

## Bundled Poly Haven CC0 1.0 Models (17 Assets)

| Bundled File | Source Asset ID | Author(s) | License | Source Tris → Opt Tris | Raw Size | Gzip Size | Used For |
|---|---|---|---|---:|---:|---:|---|
| `wet_floor_sign.bmesh` | `WetFloorSign_01` | Fran Calvente | **CC0 1.0** | 228 → 228 | 121.0 KB | 36.4 KB | `PropKind::WetFloorSign` |
| `television_01.bmesh` | `Television_01` | Gabriel Radić | **CC0 1.0** | 1,918 → 1,918 | 204.9 KB | 124.5 KB | `PropKind::CrtTerminal` |
| `barrel_01.bmesh` | `Barrel_01` | Jorge Camacho | **CC0 1.0** | 2,682 → 2,682 | 212.7 KB | 154.7 KB | `PropKind::Barrel` |
| `wooden_table_02.bmesh` | `wooden_table_02` | Serhii Khromov | **CC0 1.0** | 196 → 196 | 118.5 KB | 89.8 KB | `PropKind::OfficeDesk`, `PropKind::PartyTable` |
| `shelf_01.bmesh` | `Shelf_01` | Gabriel Radić | **CC0 1.0** | 182 → 182 | 125.4 KB | 91.0 KB | `PropKind::Bookshelf` |
| `cardboard_box_01.bmesh` | `cardboard_box_01` | Rahul Chaudhary | **CC0 1.0** | 16,952 → 788 | 100.7 KB | 75.7 KB | `SupplyCrate` variant / L0–L4 storage |
| `wooden_crate_01.bmesh` | `wooden_crate_01` | James Ray Cock | **CC0 1.0** | 6,576 → 1,070 | 151.5 KB | 120.7 KB | `PropKind::SupplyCrate` (L1/L7/L10) |
| `steel_frame_shelves_01.bmesh` | `steel_frame_shelves_01` | James Ray Cock | **CC0 1.0** | 4,348 → 1,406 | 156.4 KB | 99.9 KB | `PropKind::MetalCabinet` / L1–L3 warehouse racks |
| `fire_extinguisher_01.bmesh` | `korean_fire_extinguisher_01` | UM JOORIN | **CC0 1.0** | 9,913 → 1,385 | 159.7 KB | 109.4 KB | `HazardSign` / hallway safety prop |
| `monobloc_chair_01.bmesh` | `plastic_monobloc_chair_01` | Kuutti Siitonen | **CC0 1.0** | 3,356 → 1,202 | 144.6 KB | 118.3 KB | Poolrooms / Suburbs / Courtyard seating |
| `school_chair_01.bmesh` | `SchoolChair_01` | Ethan Place | **CC0 1.0** | 5,072 → 1,244 | 122.4 KB | 83.9 KB | Level 52 School / Level 18 Daycare / Desk |
| `classic_nightstand_01.bmesh` | `ClassicNightstand_01` | Kirill Sannikov | **CC0 1.0** | 2,002 → 1,184 | 133.2 KB | 94.9 KB | Level 5 Hotel / Level 906 Archive |
| `metal_trash_can.bmesh` | `metal_trash_can` | GurJas Studios | **CC0 1.0** | 13,960 → 1,210 | 130.0 KB | 103.8 KB | Level 4 Office / Level 11 City / Level 52 / Level 9 |
| `security_camera_01.bmesh` | `security_camera_01` | Alexander Otterbeck, Yann Kervran | **CC0 1.0** | 13,571 → 1,120 | 137.1 KB | 104.4 KB | L0–L4 / L11 / Level `!` surveillance ceiling/wall |
| `cassette_player.bmesh` | `cassette_player` | Oday Abuzaeed | **CC0 1.0** | 4,830 → 1,196 | 185.7 KB | 118.0 KB | `SpawnItemKind::LoreNote` desk companion / audio log |
| `vintage_flashlight.bmesh` | `vintage_flashlight` | Omar M. El-Safy | **CC0 1.0** | 10,562 → 1,137 | 156.3 KB | 94.9 KB | Collectible / prop accent (L6/L8/L97) |
| `plastic_thermos.bmesh` | `plastic_thermos` | PierreB3D | **CC0 1.0** | 5,514 → 928 | 122.1 KB | 65.5 KB | Secondary Almond Water canteen / Level 1/18 prop |

**Total External Asset Footprint (17 models):** **2,482.4 KB raw (2.42 MB)** / **1,685.7 KB gzipped (1.65 MB)**.
All models verified from `https://polyhaven.com/a/<Source_Asset_ID>` (CC0 1.0).

## Original Procedural Studio Assets
- **Almond Water (Badem Suyu) Hero Bottle:** Custom lathed translucent/glass silhouette + liquid interior + cap ring + wrapped `MaterialId::AlmondLabel` (`M.E.G. · ALMOND WATER / BADEM SUYU` crisp 5×7 bitmap label texture).
- **9V Battery, Glowstick w/ lanyard cap & glass ampoule, VHS Field Report (`MaterialId::NotePaper`), Fuse Box, Exit Elevator.**
- **Rigged Characters & Entities:** Hazmat Explorer + all 6 canonical entities (`Bacteria`, `Smiler`, `Hound`, `Partygoer`, `SkinStealer`, `PlushDino`).

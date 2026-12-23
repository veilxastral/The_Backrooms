# BACKROOMS: LIMINAL v3.0.0 — 3D & Audio Asset Credits & License Audit

All **38 external 3D models** under `Renderer/Assets/` and **32 studio audio SFX clips** under `Audio/Assets/` are verified **CC0 1.0 Universal (Public Domain Dedication)** (`https://creativecommons.org/publicdomain/zero/1.0/`). Downloaded directly from public unauthenticated endpoints (Poly Haven API, Grab3D public CC0 pages, Kenney, OpenGameArt, and receptron/Stable Audio 3 Small SFX) on **December 23, 2026**.

- Phase 1 Offline Optimizer: [`Convert_Models_To_Mesh.py`](./Convert_Models_To_Mesh.py)
- Phase 2 High-Detail Optimizer: [`Convert_High_Detail_Models.py`](./Convert_High_Detail_Models.py)
- Audio ADPCM Encoder: [`Convert_Audio_Samples.py`](../../Audio/Convert_Audio_Samples.py) (`16 kHz` mono 4-bit IMA-ADPCM, zero runtime dependencies)

## 1. Poly Haven CC0 1.0 Photogrammetry Props (29 Models)

| Bundled File | Source Asset ID | Author(s) | License | Source Tris → Opt Tris | Raw Size | Gzip Size | Used For |
|---|---|---|---|---:|---:|---:|---|
| `Wet_Floor_Sign.bmesh` | `WetFloorSign_01` | Fran Calvente | **CC0 1.0** | 228 → 228 | 121.0 KB | 36.4 KB | `PropKind::WetFloorSign` |
| `Television_One.bmesh` | `Television_01` | Gabriel Radić | **CC0 1.0** | 1,918 → 1,918 | 204.9 KB | 124.5 KB | `PropKind::CrtTerminal` |
| `Barrel_One.bmesh` | `Barrel_01` | Jorge Camacho | **CC0 1.0** | 2,682 → 2,682 | 212.7 KB | 154.7 KB | `PropKind::Barrel` |
| `Wooden_Table_Two.bmesh` | `wooden_table_02` | Serhii Khromov | **CC0 1.0** | 196 → 196 | 118.5 KB | 89.8 KB | `OfficeDesk`, `PartyTable` |
| `Shelf_One.bmesh` | `Shelf_01` | Gabriel Radić | **CC0 1.0** | 182 → 182 | 125.4 KB | 91.0 KB | `PropKind::Bookshelf` |
| `Cardboard_Box_One.bmesh` | `cardboard_box_01` | Rahul Chaudhary | **CC0 1.0** | 16,952 → 788 | 100.7 KB | 75.7 KB | `SupplyCrate`, `MetalCabinet` |
| `Wooden_Crate_One.bmesh` | `wooden_crate_01` | James Ray Cock | **CC0 1.0** | 6,576 → 1,070 | 151.5 KB | 120.7 KB | `PropKind::SupplyCrate` |
| `Steel_Frame_Shelves_One.bmesh` | `steel_frame_shelves_01` | James Ray Cock | **CC0 1.0** | 4,348 → 1,406 | 156.4 KB | 99.9 KB | `PropKind::MetalCabinet` |
| `Fire_Extinguisher_One.bmesh` | `korean_fire_extinguisher_01` | UM JOORIN | **CC0 1.0** | 9,913 → 1,385 | 159.7 KB | 109.4 KB | `HazardSign`, `HospitalGurney` |
| `Monobloc_Chair_One.bmesh` | `plastic_monobloc_chair_01` | Kuutti Siitonen | **CC0 1.0** | 3,356 → 1,202 | 144.6 KB | 118.3 KB | `PartyTable`, `PoolLadder` |
| `School_Chair_One.bmesh` | `SchoolChair_01` | Ethan Place | **CC0 1.0** | 5,072 → 1,244 | 122.4 KB | 83.9 KB | `OfficeDesk`, `SchoolLocker` |
| `Classic_Nightstand_One.bmesh` | `ClassicNightstand_01` | Kirill Sannikov | **CC0 1.0** | 2,002 → 1,184 | 133.2 KB | 94.9 KB | `Bookshelf` variant |
| `Metal_Trash_Can.bmesh` | `metal_trash_can` | GurJas Studios | **CC0 1.0** | 13,960 → 1,210 | 130.0 KB | 103.8 KB | `OfficeDesk`, `SchoolLocker`, `StreetLamp`, `VendingMachine` |
| `Security_Camera_One.bmesh` | `security_camera_01` | Alexander Otterbeck, Yann Kervran | **CC0 1.0** | 13,571 → 1,120 | 137.1 KB | 104.4 KB | `WallVent`, Fuse Box, Exit Gate |
| `Cassette_Player.bmesh` | `cassette_player` | Oday Abuzaeed | **CC0 1.0** | 4,830 → 1,196 | 185.7 KB | 118.0 KB | `LoreNote`, `CrtTerminal`, `OfficeDesk` |
| `Vintage_Flashlight.bmesh` | `vintage_flashlight` | Omar M. El-Safy | **CC0 1.0** | 10,562 → 1,137 | 156.3 KB | 94.9 KB | `CrtTerminal`, `SupplyCrate` |
| `Plastic_Thermos.bmesh` | `plastic_thermos` | PierreB3D | **CC0 1.0** | 5,514 → 928 | 122.1 KB | 65.5 KB | `AlmondWater` canteen, `MetalCabinet` |
| `Wheelchair_One.bmesh` | `wheelchair_01` | Garreth Dean | **CC0 1.0** | — → 1,384 | 115.6 KB | 95.3 KB | `SchoolLocker`, `HospitalGurney` |
| `Power_Box_One.bmesh` | `power_box_01` | Rico Cilliers, Yann Kervran | **CC0 1.0** | — → 1,010 | 117.4 KB | 75.6 KB | Fuse Box objective, `WallVent` |
| `Payphone_One.bmesh` | `korean_public_payphone_01` | UM JOORIN | **CC0 1.0** | — → 1,136 | 202.1 KB | 133.9 KB | `WallVent` variant |
| `Boombox_One.bmesh` | `boombox` | Thomas Paul Mouilleron | **CC0 1.0** | — → 1,060 | 108.3 KB | 72.0 KB | `PartyTable`, `OfficeDesk` |
| `Portable_Generator.bmesh` | `portable_generator` | James Ray Cock | **CC0 1.0** | — → 1,193 | 134.9 KB | 109.1 KB | `SupplyCrate` variant |
| `Roller_Shutter_Door.bmesh` | `rollershutter_door` | MP | **CC0 1.0** | — → 552 | 87.8 KB | 48.6 KB | `MetalCabinet` variant |
| `Worn_Metal_Rack.bmesh` | `worn_metal_rack` | Luca B | **CC0 1.0** | — → 1,242 | 124.2 KB | 76.6 KB | `MetalCabinet` variant |
| `Industrial_Lamp.bmesh` | `hanging_industrial_lamp` | Kuutti Siitonen | **CC0 1.0** | — → 1,028 | 105.7 KB | 82.4 KB | `OverheadPipeX/Z` |
| `Wall_Clock.bmesh` | `wall_clock` | PierreB3D | **CC0 1.0** | — → 773 | 97.4 KB | 61.1 KB | `WallVent` variant |
| `Road_Barrier.bmesh` | `concrete_road_barrier` | Amal Kumar | **CC0 1.0** | — → 762 | 76.4 KB | 59.9 KB | `HazardSign`, locked Exit Gate |
| `Tool_Cart.bmesh` | `tool_cart` | Savva Zakharov | **CC0 1.0** | — → 1,228 | 115.3 KB | 92.4 KB | `SupplyCrate` variant |
| `Megaphone_One.bmesh` | `Megaphone_01` | Ethan Simon-Law | **CC0 1.0** | — → 742 | 75.4 KB | 56.3 KB | `SupplyCrate`, `HazardSign`, Exit Gate PA |

## 2. Grab3D CC0 1.0 Horror Props & Sculpted Entities (9 Models)

Downloaded directly from `https://grab3d.com/models/...` (**CC0 1.0 Universal**). Multi-material cobweb overlays stripped during conversion; AO blank red-channels auto-filled to `255` in `.bmesh` ORM maps.

| Bundled File | Source Slug | License | Source Tris → Opt Tris | Raw Size | Gzip Size | Used For |
|---|---|---|---|---:|---:|---|
| `Hospital_Gurney.bmesh` | `hospital-gurney` | **CC0 1.0** | 12,179 → 1,339 | 100.7 KB | 81.1 KB | `PropKind::HospitalGurney` |
| `Barricaded_Door.bmesh` | `barricaded-door` | **CC0 1.0** | 11,478 → 1,248 | 132.0 KB | 85.6 KB | `PropKind::MetalCabinet` variant |
| `Dress_Mannequin.bmesh` | `dress-form-mannequin` | **CC0 1.0** | 14,446 → 1,183 | 116.8 KB | 80.1 KB | `PropKind::Bookshelf` variant |
| `Old_Camcorder.bmesh` | `old-camcorder` | **CC0 1.0** | 9,561 → 1,030 | 110.2 KB | 63.6 KB | `LoreNote`, `OfficeDesk`, `HospitalGurney` |
| `Porcelain_Mask.bmesh` | `porcelain-mask` | **CC0 1.0** | 12,682 → 926 | 101.9 KB | 67.2 KB | `OfficeDesk` variant |
| `Creepy_Puppet.bmesh` | `creepy-puppet` | **CC0 1.0** | 12,210 → 1,136 | 121.9 KB | 81.3 KB | `Bookshelf`, `PartyTable` |
| `Backrooms_Entity.bmesh` | `backrooms-entity` | **CC0 1.0** | 159,580 → 3,146 | 175.5 KB | 127.9 KB | `EntityKind::Bacteria` |
| `Horror_Monster.bmesh` | `horror-monster` | **CC0 1.0** | 400,000 → 2,588 | 123.8 KB | 107.2 KB | `EntityKind::SkinStealer` |
| `Dire_Wolf.bmesh` | `dire-wolf` | **CC0 1.0** | 400,000 → 2,388 | 117.6 KB | 100.7 KB | `EntityKind::Hound` |

**Total 3D Model Footprint (38 `.bmesh` models):** **4,943.3 KB raw (4.83 MB)** / **3,443.8 KB gzipped (3.36 MB)**.

## 3. Studio Audio Sample Bank — CC0 1.0 (32 IMA-ADPCM Clips)

Encoded into `Audio/Assets/*.adpcm` (**92,997 B / 90.8 KB raw**, **73.7 KB gzipped**) and blended with real-time 48 kHz procedural horror DSP in `Audio/Sound_Effects.rs`:

- **Kenney Impact Sounds 1.0** (`kenney.nl/assets/impact-sounds`, **CC0 1.0**): 3 carpet, 3 concrete, 3 wood, 2 grass footsteps; heavy/light metal impacts; glass impact; soft & wood landing thuds.
- **Kenney RPG Audio** (`kenney.nl/assets/rpg-audio`, **CC0 1.0**): 2 hard footsteps; 2 cloth rustles; 2 corridor creaks; door open/close; fuse latch; metal click; page flip.
- **Kenney UI Audio** (`kenney.nl/assets/ui-audio`, **CC0 1.0**): interface click; flashlight switch on/off.
- **receptron / Stable Audio 3 Small SFX** (**CC0 1.0**; non-foundation-model training restriction noted upstream): `Water_Drop_One.adpcm`, `Camera_Shutter_One.adpcm`.

## 4. Original Procedural Studio Assets
- **Almond Water (Badem Suyu) Hero Bottle:** Custom lathed glass silhouette + translucent liquid + cap ring + `MaterialId::AlmondLabel` (`M.E.G. · ALMOND WATER / BADEM SUYU`).
- **9V Battery, Chemical Glowstick, VHS Field Report (`MaterialId::NotePaper`), Smiler, Partygoer, Plush Dino, Hazmat Explorer.**

> **Excluded Non-CC0 Staging References:** `astronaut_realistic_pbr.glb` (CC-BY 4.0), `damaged_helmet_pbr.glb` (CC-BY 4.0), and `soldier_rigged_anim.glb` (Mixamo sample) are intentionally excluded from shipped builds.

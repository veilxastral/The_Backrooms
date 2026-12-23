# BACKROOMS: LIMINAL v2.0 — Canonical Lore & Open-License 3D Asset Research

> **Status:** Research Complete (no source code modified)
> **Date Verified:** December 23, 2026
> **Sources:** The Backrooms Wiki (Wikidot, CC BY-SA 3.0), The Backrooms Fandom / Archive / Escape the Backrooms Community Wikis, Poly Haven API, KayKit Official GitHub, KhronosGroup/glTF-Sample-Assets, OpenGameArt (Quaternius CC0), AmritusG/MoveEhr-public, ambientCG API v2, Mint Free 3D Models.
> **Target:** Android 11–17 (`arm64-v8a` / `x86_64`, 16 KB page-aligned), `< 15–20 MB` APK budget (current v1.0.0 APK: **5.1 MB**).

---

## Canon Disambiguation Note (Wikidot 2026 vs. Classic / Fandom)

Between 2022 and 2026, the Wikidot Backrooms Wiki rewrote several classic articles, retitled others, and migrated a few iconic Fandom/classic levels (e.g., *Level Fun* and *Level !*). To maximize player recognition **and** wiki accuracy, each entry below states:
- **Official Wikidot Title (2026)** where active, plus
- **Classic / Fandom Alias** widely recognized by players (YouTube, *Escape the Backrooms*, Roblox/indie fandom).

Notable canon splits:
| Slot | Classic / Fandom Canon | Wikidot Live Canon (Dec 2026) | Choice in v2.0 |
|---|---|---|---|
| Level 0 | "The Lobby" | "Threshold" (rewritten Nov 2026) | Label `"Threshold / The Lobby"` |
| Level 2 | "Pipe Dreams" | "Abandoned Utility Halls" (Oct 2026) | Label `"Abandoned Utility Halls / Pipe Dreams"` |
| Level 11 | "The Endless City" | "The City That Never Sleeps" (Nov 2026) | Label `"The City That Never Sleeps / Endless City"` |
| Level 37 | "The Poolrooms" | "Sublimity" (Nov 2026; subtitle "Poolrooms") | Label `"Sublimity / The Poolrooms"` |
| Level 52 | "School Halls" (Class 1) | "DESTINATION REACHED" (cavern, Sep 2026) | Use iconic **"School Halls"** with canon footnote |
| Level 92 | "Vertical Isolation" (apartments) | "Fallout Shelter" (Oct 2026; prev. "Crimson Glow") | **Excluded** from main 25 (see Honorable Mentions) |
| Level Fun | "Level Fun =)" (Party Rooms) | Moved to Level 26 `"The SS Fun =)"` & Partygoers | Use iconic **Level Fun (`=)`)** with Wikidot footnote |
| Level ! | "Run For Your Life!" (Class 5) | Replaced/referenced via archive & *ALFE* | Use iconic **Level `!` ("Run For Your Life!")** |
| The End | Enigmatic Level "The End" | **Level 601** `"The End"` (Aug 2026) | Include as **The End (Level 601)** |
| Level 3999 | "The True Ending" (Neon Arcade) | Fandom / Archive iconic ending level | Include as **Level 3999 ("The True Ending")** |

*(Licensing reminder: Wikidot text is CC BY-SA 3.0. All game UI summaries below are **original short summaries** written from verified lore facts—do not copy verbatim wiki paragraphs into the game without CC BY-SA 3.0 compliance.)*

---

# Part 1 — 25 Canonical, Visually Diverse Backrooms Levels

## Master Quick-Reference Table

| # | ID | Canonical Title (Alias) | SD Class | Biome / Visual Archetype | Signature Entities | v1.0 Status |
|---|---|---|---|---|---|---|
| 1 | `L0` | **Level 0** — "Threshold" (*The Lobby*) | **Class 1** | Mono-yellow office/retail maze, damp Berber carpet | Unconfirmed / Isolation Effect | Implemented (`Çürük Lobi`) |
| 2 | `L1` | **Level 1** — "Habitable Zone" | **Class 1** | Brutalist concrete warehouse & parking garage | Hounds, Smilers, Skin-Stealers, Dullers | Implemented (`Yaşanabilir Bölge`) |
| 3 | `L2` | **Level 2** — "Abandoned Utility Halls" (*Pipe Dreams*) | **Class 3** | Narrow sweltering maintenance tunnels & rusted pipes | Smilers, Clumps, Deathmoths, Nguithr'xurhs | Implemented (`Boru Düşleri`) |
| 4 | `L3` | **Level 3** — "Electrical Station" | **Class 4** | Brick breaker halls, indestructible bars, black sludge | Hyper-intelligent Hounds/Facelings/Deathmoths/Smilers | New |
| 5 | `L4` | **Level 4** — "Abandoned Office" | **Class 1** | Empty sunlit-fake corporate offices & water coolers | Mostly devoid (rare Hounds, Dullers, Window traps) | New |
| 6 | `L5` | **Level 5** — "Terror Hotel" | **Class 2** | 1930s Art Deco grand hotel, ballroom & boiler room | Deathmoths, Hounds, Skin-Stealers, Watchers, Beast | New |
| 7 | `L6` | **Level 6** — "Lights Out" | **Pending** *(Classic 5)* | Pitch-black soundproof concrete labyrinth | None confirmed (paranoia / Mimicry humans) | New |
| 8 | `L7` | **Level 7** — "Thalassophobia" | **Class 4** | Sideways entrance room over an infinite dark ocean | *The Thing on Level 7*, *Tiny* | New |
| 9 | `L8` | **Level 8** — "Cave Systems" | **Class 4/5** *(4/5 Env/Ent/Exit)* | Craggy subterranean caves, tidal floods, crimson moss | Cave Arachnids, Hounds, Light Guides | New |
| 10 | `L9` | **Level 9** — "The Suburbs" (*Darkened Suburbs*) | **Class 5** | Midnight wet-asphalt suburbia choked in fog | *The Mangled*, *Neighborhood Watch*, *Observer* | New |
| 11 | `L10` | **Level 10** — "Bumper Crop" (*Field of Wheat*) | **Class 1** | Endless golden wheat/barley fields, overcast sky, barns | Subterranean soil worms (minor) | New |
| 12 | `L11` | **Level 11** — "The City That Never Sleeps" (*Endless City*) | **Class 2** *(Arch. 1)* | Infinite quiet metropolis, skyscrapers, neon signs | Pacified Facelings, Hounds, foreign entities | New |
| 13 | `L14` | **Level 14** — "Paradise" | **Class 5** | Starlit crimson forest, waterfalls, memetic paradise | Hypnotic level entity / "guests" | New |
| 14 | `L18` | **Level 18** — "Memories" | **Class 1** | Nostalgic pastel childhood daycare / bedroom | *The Plush Dino* (helpful guide) | New |
| 15 | `L37` | **Level 37** — "Sublimity" (*The Poolrooms*) | **Class 0** *(Fandom 1)* | White/cyan tiled aquatic halls & caustic light shafts | Devoid *(game optional: Hydrolitis dark zones)* | Implemented (`Havuz Odaları`) |
| 16 | `L52` | **Level 52** — "School Halls" *(Classic)* | **Class 1** | Endless retro school corridors, lockers, chalkboards | Minimal / nostalgic whispers | New |
| 17 | `L69` | **Level 69** — "The Road Trip of Affliction" | **Pending** *(?)* | Fog-drenched infinite concrete-walled night highway | *Beings From Above*, Smilers, Wretches | New |
| 18 | `L94` | **Level 94** — "Motion" | **Class 3** | Rolling green hills, stop-motion town, floating castle | *Animations*, *Robo-Men*, *The Animated King* | New |
| 19 | `L97` | **Level 97** — "Lighthouse" | **Class 3** | Starless moonlit island, white lighthouse, 17 graves | *Ghouls* + lethal sweeping lighthouse beam | New |
| 20 | `L188` | **Level 188** — "The Courtyard of Windows" | **Class 5** | Circular white brutalist hotel atrium, inward windows | *Windows* (Entity 2), Pink-dress Facelings, Skin-Stealers | New |
| 21 | `L906` | **Level 906** — "The Cygnus Archive" | **Class 1** | Endless Victorian/astral library, stained-glass dome | *Blanche* (Entity 140), Light Guides | New |
| 22 | `LFUN` | **Level Fun (`=)`)** — *The Party Never Ends* | **Class 5** *(Fake "0")* | Bright kids' party rooms, balloons, confetti, meat cake | *Partygoers* (Entity 67), *Partypoopers* (rare ally) | New |
| 23 | `LRUN` | **Level `!`** — "Run For Your Life!" | **Class 5** | 10 km flashing crimson hospital corridor chase | Massive hostile horde (Smilers, Hounds, etc.) | New |
| 24 | `LEND` | **The End** (*Level 601*) | **Unknown / Undetermined** | Silent modern library + buzzing `REALITY.EXE` terminal | Undocumented / Isolation & Fake Realities | New |
| 25 | `L3999` | **Level 3999** — "The True Ending" | **Habitable / Class 0** | Infinite neon retro arcade & glass exit doors | Devoid of hostile entities | New |

---

## Detailed Canonical Profiles (25 Levels)

### 1. Level 0 — "Threshold" (*Classic: "The Lobby"*)
- **Source:** [Wikidot Level 0](https://backrooms-wiki.wikidot.com/level-0) *(Photo credit: Bob Mazza, CC0 1.0)*
- **Survival Difficulty:** **Class 1** — *Safe · Secure · Unconfirmed Entities*
- **Visual Architecture & Props:** Non-linear segmented retail/office backrooms. Moist brown-beige Berber carpet (appears yellow under harsh lighting), peeling mono-yellow wallpaper, acoustic drop-ceiling tiles, inconsistently placed buzzing fluorescent fixtures. Five canonical sub-variants: **Archway Rooms**, **Pillar Grids**, **Floor Pit/Hole Grids**, **Blackout Zones**, and **Red Rooms** (peeling crimson wallpaper, sticky coarse carpet — closed loop trap).
- **Lighting & Fog Palette:** Walls `#D8C87A`, Damp Carpet `#8E793B`, Ceiling `#CFC5A0`, Fluorescent `#FFF8C4`, Fog `#9C8D4A` (medium exponential fog). Red Room override: `#6E1818` / `#2A0505`.
- **Ambient Sounds:** 60/120/180 Hz fluorescent hum-buzz with random painful volume spikes; squelching damp carpet footsteps; distant wall scratching and faint indistinct whispers.
- **Signature Entities:** Officially *unconfirmed* due to the **Isolation Effect** (players separated in solo lore, though multiplayer v2.0 can treat it as unstable phasing/echoes or optional Bacteria/Howler hunt in Escape mode).
- **Gameplay Rules, Hazards & Exits:**
  - *Peripheral Shift:* Rooms behind the player may reshuffle when out of sight.
  - *Carpet Moisture:* Do not drink/consume liquid from floor puddles (tainted / Liquid Pain risk).
  - *Blackout Zones:* Sprint toward light/buzzing immediately; *Red Rooms:* turn back immediately.
  - *Exit:* Locate a flickering/off-color wall glitch and noclip through → **Level 1** (also Manila Room safe-note pocket).
- **Short Rule Summary (EN):** Follow the buzzing lights, mark intersections, avoid dark zones and Red Rooms, and noclip through flickering walls to reach Level 1.
- **Kısa Kural Özeti (TR):** Cızırdayan ışıkları takip edin, kavşakları işaretleyin, karanlık bölgelerden ve Kırmızı Odalardan uzak durun; Seviye 1'e geçmek için titreyen duvarlardan geçin (noclip).

---

### 2. Level 1 — "Habitable Zone"
- **Source:** [Wikidot Level 1](https://backrooms-wiki.wikidot.com/level-1)
- **Survival Difficulty:** **Class 1** — *Safe · Secure · Presence of Anomalous Resources*
- **Visual Architecture & Props:** Vast hybrid of underground concrete parking deck and abandoned industrial warehouse. Square/round concrete pillars, yellow-black hazard striping, leaking ceiling pipes, puddles of non-potable water, wooden/metal supply crates that randomly appear/vanish when unobserved. Canonical sectors: *Aquila* (parking garage), *Gild* (high crate density), *Gothic* (arched pillars), *Ouroboros* (construction shadows), *Garden* (overgrown hazard), *Fabled* (neon cables over antique wood).
- **Lighting & Fog Palette:** Concrete `#6F7378`, Wet Floor `#3F4347`, Hazard Stripe `#C9A426`, Overhead Tube `#DCE4EC`, Fog `#3B4046`.
- **Ambient Sounds:** Low industrial ventilation drone, metallic pipe clangs, echoing concrete footsteps, dripping water, fluorescent flicker relay clicks.
- **Signature Entities:** Hounds, Skin-Stealers, Smilers, Dullers, Deathmoths (emerge mainly during periodic **Flickering / Blackouts**).
- **Gameplay Rules, Hazards & Exits:**
  - *Non-Euclidean Landmarks:* Track distinct pillars/colored cloths to avoid looping.
  - *Blackout Cycle:* Lights periodically flicker and die; equip flashlight/glowstick and hide/group up as entities spawn.
  - *Crates:* Lootable Almond Water, batteries, crowbars, rations (may despawn behind your back).
  - *Exits:* Unlocked corridor double-doors → **Level 2**; rare ceiling/wall glitches → **The Hub** or **Level Fun** (trap!).
- **Short Rule Summary (EN):** Scavenge wooden crates for Almond Water and batteries during lighted phases; when the fluorescents blackout, stick together and reach the exit doors to Level 2.
- **Kısa Kural Özeti (TR):** Işıklar yanarken kasalardan Badem Suyu ve pil toplayın; floresanlar karardığında bir arada kalın ve Seviye 2'ye açılan çıkış kapılarına yönelin.

---

### 3. Level 2 — "Abandoned Utility Halls" (*Classic: "Pipe Dreams"*)
- **Source:** [Wikidot Level 2](https://backrooms-wiki.wikidot.com/level-2)
- **Survival Difficulty:** **Class 3** — *Unsafe · Unsecure · Medium Entity Count*
- **Visual Architecture & Props:** Tight, claustrophobic concrete-and-steel maintenance tunnels lined with dense rusted steel/copper steam pipes, valves, pressure gauges, metal floor grating, industrial electrical boxes, and rows of mostly locked service doors (some peeking into pitch-black voids). Occasional warmer steamy brownout sections.
- **Lighting & Fog Palette:** Wall Concrete `#4D4842`, Rusted Pipe `#7A4329`, Copper `#8F5A35`, Emergency Light `#E05B2B` / `#CC2E22`, Steam Fog `#2B221D`.
- **Ambient Sounds:** Pressurized hissing steam vents, rhythmic low boiler rumble, metallic grate footsteps, echoing water drops, sudden valve screeches.
- **Signature Entities:** **Smilers** (heavily populated after the historic blackout), **Clumps** (ambush around tight bends), Deathmoths, Nguithr'xurhs (ceiling ambushers), rare Death Rats & Hounds.
- **Gameplay Rules, Hazards & Exits:**
  - *Heat & Exhaustion:* Elevated heat zones increase stamina drain unless cooled with Almond Water.
  - *Tight Corners:* Clumps ambush intersections; listen before turning blind corners.
  - *Locked Void Doors:* Do not enter open doors revealing pure black void space.
  - *Exits:* Unlocked fire doors → **Level 3** (common) or **Level 4** (rare); *Office Space EL3A* safe-zone marker.
- **Short Rule Summary (EN):** Watch blind corners for Clumps, shine light carefully against Smilers in brownout stretches, avoid extreme steam vents, and try unlocked service doors to reach Level 3 or 4.
- **Kısa Kural Özeti (TR):** Kör köşelerde Clump pusularına dikkat edin, karanlık bölümlerde Smiler'lara karşı dikkatli olun, aşırı sıcak buhar borularından kaçının ve Seviye 3 veya 4 için kilitsiz kapıları deneyin.

---

### 4. Level 3 — "Electrical Station"
- **Source:** [Wikidot Level 3](https://backrooms-wiki.wikidot.com/level-3)
- **Survival Difficulty:** **Class 4** — *Unsafe · Unsecure · High Entity Count*
- **Visual Architecture & Props:** Labyrinth of brown/grey/red brick corridors and dusty concrete floors wrapped in exposed wiring, sparking breaker boxes, booming generators, assembly-line conveyor rooms, and **indestructible white/rusted metal bars** blocking large sectors. Contains eerie *black sludge* pipes and rare cathedral-like **Sanctums** featuring an angelic stone statue (safe zone).
- **Lighting & Fog Palette:** Brick `#5B372B`, Dusty Concrete `#4A4945`, Metal Bars `#8A8D91`, Spark Arc `#76D7FF`, Dim Tube `#C5C8A0`, Fog `#231E1C`.
- **Ambient Sounds:** Loud generator hum, crackling electrical arcs, distant humming machinery, muffled metallic gates, eerie paranoia hotspot crying/whispering, rushes of viscous fluid inside pipes.
- **Signature Entities:** **Hyper-intelligent** variants of **Hounds** (coordinated flanking barks), **Facelings** (armed with bricks/tools), **Deathmoths** (aggressive swarms), **Skin-Stealers** (deceptive disguises), Smilers, Clumps.
- **Gameplay Rules, Hazards & Exits:**
  - *High Loot / High Risk:* Abundant Almond Water, Firesalt, fuses, and batteries inside Generator/Assembly Rooms.
  - *Sanctum Safe Havens:* Entities visibly refuse to enter angelic statue rooms—use to recover sanity/revive.
  - *Hazards:* Sparking wires, exploding panels, toxic *black sludge* puddles, and *Purpification* anomalies (purple radiation corners).
  - *Exits:* Working **elevators** → **Level 4** or **Level 5**; mysterious parked cars in sealed rooms → **Level 69**.
- **Short Rule Summary (EN):** Repair or scavenge around buzzing generators while avoiding black sludge and sparking panels; retreat into Angel Sanctums to shake pursuing smart-packs, and take elevators to Level 4 or 5.
- **Kısa Kural Özeti (TR):** Siyah zehirli çamurdan ve kıvılcım atan panellerden kaçınarak jeneratör odalarından malzeme toplayın; akıllı sürülerden kurtulmak için Melek Sığınaklarına girin ve asansörlerle Seviye 4 veya 5'e geçin.

---

### 5. Level 4 — "Abandoned Office"
- **Source:** [Wikidot Level 4](https://backrooms-wiki.wikidot.com/level-4)
- **Survival Difficulty:** **Class 1** — *Safe · Secure · Minimal Entity Count*
- **Visual Architecture & Props:** Clean, mostly empty multi-room corporate office building with white paneled walls, dry worn low-pile grey carpet, suspended ceiling tiles, rain-streaked or blacked-out windows, scattered 1990s PCs/printers, filing cabinets, plastic water coolers, and vending machines stocked with **Almond Water**.
- **Lighting & Fog Palette:** Drywall `#D9DCE0`, Office Carpet `#7E858C`, Cool Fluorescent `#E8F0F8`, Rainy Window `#536578`, Fog `#9BA5AE` (light haze).
- **Ambient Sounds:** Gentle HVAC air conditioning whisper, soft steady rain tapping on glass, faint office fluorescent hum, water cooler bubble glugs, distant muffled footsteps.
- **Signature Entities:** Very low threat—rare **Hounds** and **Dullers**; **un-blacked-out windows** are lethal *Entity 2 ("Windows")* traps!
- **Gameplay Rules, Hazards & Exits:**
  - *Resupply Hub:* Best level to refill Almond Water & restore Sanity before entering Levels 5–6.
  - *Window Rule:* Never approach or interact with clear/un-blacked-out windows (only blacked-out panes are safe).
  - *Exits:* Office stairwells → **Level 5** (old-fashioned stairs) or **Level 6** (near Base Omega); elevators → **Level 3**; rare basement stairs → **Level 71**.
- **Short Rule Summary (EN):** Stock up on Almond Water from vending machines and water coolers while staying strictly away from un-blacked-out windows; take office stairs to Level 5 or elevators back to Level 3.
- **Kısa Kural Özeti (TR):** Otomatlardan ve sebillerden bolca Badem Suyu depolayın, karartılmamış pencerelerden kesinlikle uzak durun; Seviye 5'e merdivenlerle veya Seviye 3'e asansörlerle geçin.

---

### 6. Level 5 — "Terror Hotel"
- **Source:** [Wikidot Level 5](https://backrooms-wiki.wikidot.com/level-5)
- **Survival Difficulty:** **Class 2** — *Unsafe · Secure · Low Entity Count*
- **Visual Architecture & Props:** Opulent 1920s–1930s Art Deco grand hotel kept eerily spotless. Three distinct zones: **The Main Hall** (mahogany-red & gold wallpaper, walnut floors, marble, chandeliers, antique brass elevator cages numbered 1–382), **The Beverly Room** (*Eternal Ballroom* — hundreds of doors on walls/floor/ceiling, central table with unfinished Mahjong game), and **The Boiler Room** (cramped antique iron boilers, leaking Almond Water pipes, dense steam).
- **Lighting & Fog Palette:** Mahogany Wallpaper `#5E1D1E`, Gold Trim `#C49B46`, Walnut Floor `#3B2418`, Warm Sconce `#FFB85C`, Boiler Steam Fog `#261812`.
- **Ambient Sounds:** Quiet looping 1930s smooth jazz from vintage speakers, muffled party chatter behind walls, ticking antique clocks, brass elevator chimes, heavy furnace hiss in Boiler Room.
- **Signature Entities:** Major **Deathmoth** hive (males swarm dark rooms), Hounds, Skin-Stealers, **Watchers**, Woodlins, Deathrats, *Samantha* (cat — calm if given meat), and *The Beast of Level 5* (lore stalker).
- **Gameplay Rules, Hazards & Exits:**
  - *Elevator Rule:* Floors **1–12** relocate horizontally inside Level 5; pressing **13+** causes death/disappearance!
  - *Beverly Room:* Do not touch the Mahjong game on the central table.
  - *Boiler Room:* High heat drains stamina; leaky pipes dispense usable Almond Water.
  - *Exits:* Elevator → **Level 3**; stairs → **Level 4**; deep Boiler Room → **Level 6**; dark wooden door → **Level 9**.
- **Short Rule Summary (EN):** Enjoy the eerie 1930s halls but avoid dark Deathmoth nests and never press elevator floor 13 or higher; push deep through the Boiler Room to reach Level 6 or take a dark wooden door to Level 9.
- **Kısa Kural Özeti (TR):** Ürkütücü 1930'lar otelinde karanlık Ölüm Güvesi yuvalarından kaçının ve asansörde 13 ve üzeri katlara asla basmayın; Seviye 6 için Kazan Dairesinin derinliklerine veya Seviye 9 için koyu ahşap kapıya gidin.

---

### 7. Level 6 — "Lights Out"
- **Source:** [Wikidot Level 6](https://backrooms-wiki.wikidot.com/level-6)
- **Survival Difficulty:** **Pending** *(Classic/Fandom: Class 5)* — *Total Darkness · Sensory Deprivation*
- **Visual Architecture & Props:** Tight, smooth cold-concrete hallways shrouded in **absolute, physics-defying darkness**. Brought-in flashlights, flares, and lanterns fail or emit near-zero radius *(gameplay design: ultra-short tactile rim/echo-outline shader or 1.5m dim static outline so navigation remains playable on mobile!)*. Features rumors of a lone **light switch** (*"The World's Quietest Room"*).
- **Lighting & Fog Palette:** Concrete `#08080A`, Rim Echo Pulse `#242C36`, Darkness Fog `#020203` (near-zero draw distance; audio-visual sonar cues only).
- **Ambient Sounds:** Near-total anechoic silence; own heartbeat, heavy breathing, hands scraping cold concrete, phantom scuttling, and deceptive voice-mimicking whispers (*Mimicry* group).
- **Signature Entities:** **None confirmed** on Wikidot—the danger is **acute paranoia, hallucinations, and friendly-fire/isolation madness** (plus hostile *Mimicry* humans).
- **Gameplay Rules, Hazards & Exits:**
  - *Light Suppression:* Flashlights cut out to minimal glow/flicker; players navigate by wall-hugging and directional 3D audio cues (sonar ping / footsteps).
  - *Sanity Drain:* Rapid continuous sanity drop; stay calm, listen carefully, and **do not flip the light switch**!
  - *Exits:* Listen for faint **ocean waves** to locate the descending stairwell → **Level 7**; tripping over a floor wire → **Level 6.1 (*Snackrooms*)**; icy metal door → **Level 129**.
- **Short Rule Summary (EN):** External light fails here—hug the walls, ignore phantom whispers and the tempting light switch, keep sanity steady, and follow the faint sound of ocean waves downward to Level 7.
- **Kısa Kural Özeti (TR):** Işık kaynakları burada işlevsizleşir; duvarlara tutunarak ilerleyin, sahte fısıltıları ve ışık anahtarını görmezden gelin, Seviye 7'ye inen merdiveni bulmak için okyanus dalgalarının sesini takip edin.

---

### 8. Level 7 — "Thalassophobia"
- **Source:** [Wikidot Level 7](https://backrooms-wiki.wikidot.com/level-7)
- **Survival Difficulty:** **Class 4** — *Unsafe · Unsecure · Low Entity Count (Apex Predators)*
- **Visual Architecture & Props:** Starts in a flooded carpeted **Entrance Room** (bookcase, chair, coffee table, humming bulb) **rotated 90° on the concrete ceiling**, with its doorway opening straight down **4.5 m above an infinite frigid ocean** of carpet-lined depths (*Daylight*, *Twilight*, *Midnight*, and *Abyss* zones), scattered jagged stone islands, tar-wood outpost (*Fort Surrender*), and submerged bone piles / stone pipe rings.
- **Lighting & Fog Palette:** Surface Sky/Ceiling `#5C6F7D`, Frigid Ocean `#132B3A`, Deep Abyss `#040B12`, Entrance Bulb `#EBD8A8`, Underwater Fog `#0A1D29`.
- **Ambient Sounds:** Sloshing waves echoing beneath a concrete ceiling, deep resonant underwater groans, rushing cold wind over open water, creaking tar-wood shelter, muffled sonar-like predator calls.
- **Signature Entities:** ***The Thing on Level 7*** (Midnight/Abyss apex stalker — light-sensitive eyes!) and ***Tiny*** (Daylight/Twilight hunter — sensitive to loud noises!).
- **Gameplay Rules, Hazards & Exits:**
  - *Gravity Drop:* Stepping through the Entrance Room door drops you straight into the ocean—deploy a rope/ladder to return.
  - *Breath Anomaly:* Surface air lets wanderers hold their breath far longer (gameplay: extended O₂ bar!).
  - *Predator Counterplay:* Flash bright light to deter *The Thing* in deep zones; use noise distractors or stealth near *Tiny* near the surface.
  - *Exits:* Deep underwater cave on the mountain below the entrance → **Level 8**; submerged stone-pipe wooden door (150 m west) → **Level 9**.
- **Short Rule Summary (EN):** Use the sideways entrance room as your base, manage your extended breath underwater, dazzle *The Thing* with light and stay quiet around *Tiny*, and dive into the underwater mountain cave to reach Level 8.
- **Kısa Kural Özeti (TR):** Yan duran giriş odasını üs olarak kullanın, su altında nefesinizi dikkatli yönetin; *The Thing*'i ışıkla uzaklaştırıp *Tiny*'ye karşı sessiz kalın ve Seviye 8 için su altı dağ mağarasına dalın.

---

### 9. Level 8 — "Cave Systems"
- **Source:** [Wikidot Level 8](https://backrooms-wiki.wikidot.com/level-8)
- **Survival Difficulty:** **Class 4/5** *(Exit: 4/5 · Environment: 4/5 · Entities: 4/5)*
- **Visual Architecture & Props:** Sprawling, suffocating subterranean cavern network with sharp stalactites/stalagmites, breakdown boulder chambers (some floating due to gravity anomalies), flooded streams of Almond Water, hand-shaped petrified spikes covered in glowing **crimson moss**, tight crawlspaces, and weathered numbered trail markers (`#73`, `#78`) degraded by entropy.
- **Lighting & Fog Palette:** Limestone `#3A3734`, Wet Basalt `#1E2022`, Crimson Moss `#A8242C`, Bioluminescent Light Guide `#39E0C8`, Cavern Fog `#121417`.
- **Ambient Sounds:** Echoing stone drips, distant insectoid chittering & clicking, rushing underground rapids, sudden rock-collapse rumbles, muffled cries bouncing through tunnels.
- **Signature Entities:** **Cave Arachnids** (*The Frayed* / venomous giant spiders), Hounds, Deathmoths, toxic spores/gas pockets, and helpful **Light Guides** (glowing blue-green floating orbs).
- **Gameplay Rules, Hazards & Exits:**
  - *Entropy Drain:* Batteries drain faster and markers fade when unobserved.
  - *Environmental Hazards:* Sudden tidal **flash floods**, toxic gas pockets (CO₂ / H₂S), hypothermia, loose scree slips.
  - *Follow Light Guides:* Cautiously follow blue-green orbs toward safer passages while avoiding spider webs and crimson spike pits.
  - *Exits:* Falling through unstable cave floor patches → **Level 9**; rare flooded sinkholes → **Level 7**.
- **Short Rule Summary (EN):** Conserve rapidly draining batteries, climb to ledges before sudden cavern floods, avoid venomous arachnids and toxic gas pockets, and drop through shifting floor cracks to reach Level 9.
- **Kısa Kural Özeti (TR):** Hızla tükenen pillerinizi idareli kullanın, ani mağara sellerinde yüksek kayalıklara çıkın; zehirli örümceklerden ve gazlardan kaçınarak Seviye 9'a düşen zemin yarıklarını arayın.

---

### 10. Level 9 — "The Suburbs" (*Classic: "Darkened Suburbs"*)
- **Source:** [Wikidot Level 9](https://backrooms-wiki.wikidot.com/level-9)
- **Survival Difficulty:** **Class 5** — *Unsafe · Unsecure · Entity Infestation*
- **Visual Architecture & Props:** Infinite midnight American suburban neighborhood bathed in wet post-rain gloom. Unpainted wet asphalt streets strewn with dead leaves, stone sidewalks, dark timber/vinyl houses (unreliable interiors), dead gnarled trees, flickering sparse sodium streetlamps, power lines, and playground tunnels.
- **Lighting & Fog Palette:** Night Sky `#0A0F1A`, Wet Asphalt `#1F242C`, Foggy Mist `#2E3542`, House Siding `#464A50`, Flickering Streetlamp `#F0A94A`.
- **Ambient Sounds:** Crickets abruptly cutting silent, cold wind rustling dead branches, distant rhythmic mechanical thumping (*Neighborhood Watch*), TV static hums from windows, wet footsteps.
- **Signature Entities:** ***The Neighborhood Watch*** (towering street-patrolling eye/limbed horrors), ***The Mangled*** (spawns inside thick fog!), ***The Observer***, Smilers, Skin-Stealers, Hounds, Wretches, Deathmoths.
- **Gameplay Rules, Hazards & Exits:**
  - *Street vs. Fog:* Avoid entering dense rolling mist where *The Mangled* spawns; stay low behind fences/hedges near flickering lamps.
  - *Do Not Linger in Random Houses:* Entering houses risks psychological fuzziness or teleportation into traps (e.g., Level 53).
  - *Exits:* **Follow arrow street signs** straight onward → **Level 11**; wander off grass walkways into open fields → **Level 10**; glowing playground tube → Level 283.
- **Short Rule Summary (EN):** Stay out of thick mist where *The Mangled* spawns, avoid street-sweeping entities, skip entering random houses, and strictly follow arrow street signs to reach Level 11—or walk into grassy fields for Level 10.
- **Kısa Kural Özeti (TR):** *The Mangled*'ın belirdiği yoğun sise girmeyin, sokak devriyelerinden saklanın ve rastgele evlere dalmayın; Seviye 11 için oklu tabelaları takip edin veya Seviye 10 için çimenlik alanlara yürüyün.

---

### 11. Level 10 — "Bumper Crop" (*Classic: "Field of Wheat"*)
- **Source:** [Wikidot Level 10](https://backrooms-wiki.wikidot.com/level-10)
- **Survival Difficulty:** **Class 1** — *Safe · Secure · Minimal Entity Count*
- **Visual Architecture & Props:** Expansive endless golden wheat and barley fields partitioned by uniform-height hedgerows and tree lines. Always under a leaden, overcast grey sky with occasional light drizzle and mist. Dotted with weathered wooden barns, stables, sheds, tire-tracked dirt roads, and shallow hydrophobic-soil ponds/lakes.
- **Lighting & Fog Palette:** Overcast Sky `#8C949B`, Wheat Gold `#B89C4E`, Hedgerow `#425433`, Dirt Road `#6B5842`, Mist Fog `#A4ACB3`.
- **Ambient Sounds:** Gentle wind rustling endless grain stalks, soft distant thunder, light intermittent rain, wooden barn creaks, quiet birdless stillness.
- **Signature Entities:** Almost devoid of major threats; **subterranean soil worms** emerge if ground is excavated deeper than 1 m.
- **Gameplay Rules, Hazards & Exits:**
  - *Respite & Stamina:* Calm outdoor recovery level—barns provide dry shelter and minor loot.
  - *Crop Warning:* Wheat is non-rotting and nutritionally poor; avoid digging deep trenches (burrowing worms).
  - *Exits:* Follow a **dirt tire-track road** persistently → **Level 11**; swim into a pond/lake → aquatic levels (e.g., Level 37/7 variants); canola patch → Level 184.
- **Short Rule Summary (EN):** Catch your breath in wooden barns and gather supplies, but don't dig into the soil or rely solely on the wheat; follow the dirt tire-track roads onward to Level 11.
- **Kısa Kural Özeti (TR):** Ahşap ahırlarda dinlenip malzeme toplayın ancak toprağı derin kazmayın ve sadece buğdaya güvenmeyin; Seviye 11'e ulaşmak için tekerlek izli toprak yolları takip edin.

---

### 12. Level 11 — "The City That Never Sleeps" (*Classic: "The Endless City"*)
- **Source:** [Wikidot Level 11](https://backrooms-wiki.wikidot.com/level-11)
- **Survival Difficulty:** **Class 2** *(Archived Classic: Class 1)* — *Safe/Varied · Unsecure · Low/Foreign Entity Count*
- **Visual Architecture & Props:** Monumental, seemingly infinite city blending New York, Chicago, and Toronto skylines—skyscrapers, asphalt avenues, crosswalks, storefronts, glowing signs, abandoned vehicles, subway stairs, and distant inactive-yet-radioactive nuclear cooling towers (avoid!). Bright perpetual daylight or cool twilight variants.
- **Lighting & Fog Palette:** Sky `#9DB4C9`, Asphalt `#3B3E44`, Concrete/Glass `#6E7884`, Neon/Storefront Sign `#FF9E44` / `#4ADEDE`, Urban Haze `#B2C0CC`.
- **Ambient Sounds:** Eerie muffled city wind whistling between towers, distant faint traffic phantoms without cars, humming crosswalk beacons, loose newspaper blowing on concrete.
- **Signature Entities:** Massive melting pot of **mostly pacified foreign entities**—**Facelings** strolling sidewalks, calmer **Hounds**, occasional aggressive stragglers near portal hotspots (*The Level 11 Effect* calms most entities, though Wikidot 2026 warns players not to be complacent!).
- **Gameplay Rules, Hazards & Exits:**
  - *Central Nexus Hub:* Safe trading/gathering hub connecting nearly every cluster—enter open shops for rations & batteries.
  - *Radiation Zones:* Steer clear of inactive nuclear power plants (~800 km interval markers; drone/HUD static).
  - *Exits:* Back roads → **Level 10**; unstable purple wall → **Level 3999**; high-school door → **Level 52**; subway stairs → transit levels; glitchy tinted doors → **Level 0/1/3**.
- **Short Rule Summary (EN):** Explore storefronts for supplies in this vast metropolis, steer clear of radioactive power-plant districts, and watch for purple unstable walls (Level 3999) or transit doors to other levels.
- **Kısa Kural Özeti (TR):** Bu dev metropolde dükkanlardan erzak toplayın, radyasyonlu santral bölgelerinden uzak durun ve diğer seviyelere ya da Seviye 3999'a açılan mor dengesiz duvarları kollayın.

---

### 13. Level 14 — "Paradise"
- **Source:** [Wikidot Level 14](https://backrooms-wiki.wikidot.com/level-14)
- **Survival Difficulty:** **Class 5** — *Unsafe · Unsecure · Severe Memetic / Cognitohazard*
- **Visual Architecture & Props:** Deceptively gorgeous nocturnal forest oasis—**blood-crimson grass glistening with dew**, towering dark gnarled trees reaching toward an **eternally starlit night sky** with a pale/crimson moon, crashing moonlit waterfalls, and skeletal "guests" resting serenely in the soil.
- **Lighting & Fog Palette:** Starlit Indigo Sky `#0B0F26`, Crimson Grass `#8C1628`, Bark Silhouette `#1A0E14`, Moon Glow `#FFD6DC`, Ethereal Mist `#381224`.
- **Ambient Sounds:** Lush rushing waterfalls, soft night breeze, alluring hypnotic harmonic choir/singing whispers urging the player to lie down and never leave.
- **Signature Entities:** **The Level Itself** (memetic siren-voice entity) and entranced "guests" / echoing silhouettes.
- **Gameplay Rules, Hazards & Exits:**
  - *Cognitohazard Sanity Trap:* Staring at the sky, moon, or peaceful resting bodies rapidly drains **Free Will / Sanity** and slows movement as the level tries to seduce the player into surrendering.
  - *Visual Inversion:* Screen saturation shifts warmer/rosier as danger rises; Almond Water temporarily clears auditory sirens.
  - *Exits:* Resist the whispers and sprint away from the moonlit clearing toward hidden dark root/cave holes → escape back to indoor levels (e.g., Level 19 / Level 11).
- **Short Rule Summary (EN):** Don't let the crimson forest's beauty or singing voices slow you down—drink Almond Water to resist the trance and flee the moonlit clearing before the paradise claims you.
- **Kısa Kural Özeti (TR):** Kızıl ormanın güzelliğine ve büyüleyici şarkılara aldanıp yavaşlamayın; hipnoza direnmek için Badem Suyu için ve bu sahte cennet sizi yutmadan ay ışıklı açıklıktan kaçın.

---

### 14. Level 18 — "Memories"
- **Source:** [Wikidot Level 18](https://backrooms-wiki.wikidot.com/level-18)
- **Survival Difficulty:** **Class 1** — *Safe · Secure · Devoid of Hostile Entities*
- **Visual Architecture & Props:** Soft, dreamlike childhood daycare, preschool, or bedroom tailored to the wanderer's earliest memories (ages 2–5): pastel painted walls, wooden alphabet blocks, tiny plastic chairs, colorful play mats, crayon drawings, warm afternoon dust motes, and scattered nostalgic photos.
- **Lighting & Fog Palette:** Pastel Wall `#F2DEC6`, Sky Blue Accent `#9BCBE3`, Playmat Yellow `#F5D97D`, Warm Sunbeam `#FFF1CC`, Nostalgia Haze `#EEDFD2`.
- **Ambient Sounds:** Faint echoing music-box lullaby, distant muffled playground laughter, soft crayon scribbling, gentle whispering voices recounting forgotten regrets.
- **Signature Entities:** ***The Plush Dino*** — rare, sentient, **friendly** dinosaur plushie that gifts food/water and guides willing wanderers to their desired exit.
- **Gameplay Rules, Hazards & Exits:**
  - *Psychological Pull:* Voices whisper personal regrets; prolonged idling creates an addictive reluctance to leave (movement inertia / mild vignette).
  - *Friendly Guide:* Follow **The Plush Dino** to unlock targeted level exits and bonus Almond Water / supplies.
  - *Exits:* Simply **turn around and leave** via the entry door → **Level 19**; follow The Plush Dino → chosen connected level.
- **Short Rule Summary (EN):** Catch your breath safely and ignore the nostalgic regret whispers; look for the friendly Plush Dino to guide you to supplies and a chosen exit, or turn back through the door to leave.
- **Kısa Kural Özeti (TR):** Güvenle soluklanın ancak geçmiş pişmanlıkları fısıldayan seslere kapılmayın; erzak ve istediğiniz bir çıkış için dost canlısı Peluş Dinozor'u takip edin ya da kapıdan geri dönün.

---

### 15. Level 37 — "Sublimity" (*Classic: "The Poolrooms"*)
- **Source:** [Wikidot Level 37](https://backrooms-wiki.wikidot.com/level-37)
- **Survival Difficulty:** **Class 0** *(Fandom/Games: Class 1)* — *Safe · Unsecure · Devoid of Entities*
- **Visual Architecture & Props:** Vast labyrinth of pristine white and turquoise porcelain-tiled chambers, curved arches, recessed stairways, pillars, skylights, and looping corridors submerged ankle-to-waist-deep in undulating lukewarm water with shimmering dynamic caustics. Optional **Dark-Tiled Deep Rooms** (iconic *Escape the Backrooms* hazard zones) with deep murky basins.
- **Lighting & Fog Palette:** White Tile `#EAEFF2`, Pool Turquoise `#3CB8C4`, Deep Basin `#144854`, Skylight Shaft `#E6FCFF`, Humid Mist `#B9DDE2`.
- **Ambient Sounds:** Resonant cathedral-like water ripples, slow dripping echoes, gentle wading splashes, airy distant skylight hum, peaceful silence.
- **Signature Entities:** **Officially devoid of entities** on Wikidot *(optional gameplay mode: Dark-Tiled Rooms harbor the **Hydrolitis Plague** hazard water, boiling-water wells, or rare lurking silhouettes)*.
- **Gameplay Rules, Hazards & Exits:**
  - *Sanity Recovery:* Bright open sunlit pools steadily restore player Sanity and slow stress.
  - *Deep/Dark Hazards:* Avoid descending into unlit deep pits (drowning risk) and dark-tiled plague pools.
  - *Exits:* Enclosed dark maintenance tunnels → **Level 43** (*Water World*) or **Level `!`** (*high-tension game route!*); submerged porcelain portals → Level 130 / 233 / The Hub.
- **Short Rule Summary (EN):** Restore your sanity in the sunlit turquoise halls, stay out of unlit deep basins and dark-tiled pools, and look for submerged tunnels or red-lit doorways to move onward.
- **Kısa Kural Özeti (TR):** Güneşli turkuaz havuz salonlarında akıl sağlığınızı yenileyin, karanlık derin çukurlardan ve koyu fayanslı sulardan uzak durun; ilerlemek için loş tünelleri veya kırmızı ışıklı kapıyı arayın.

---

### 16. Level 52 — "School Halls" *(Classic / Community Canon)*
- **Source:** [Backrooms Archives / Classic Level 52](https://backrooms-arch.wikidot.com/level-52) *(Note: Wikidot main slot rewritten Sep 2026 to `"DESTINATION REACHED"`, a subterranean cavern — gameplay uses the iconic **"School Halls"** popularized across community archives & *Escape the Backrooms*!)*
- **Survival Difficulty:** **Class 1** *(Classic / Archive)* — *Safe · Secure · Minimal Entity Count*
- **Visual Architecture & Props:** Seemingly endless retro American high-school corridor with speckled linoleum tile floors, rows of painted metal lockers, drinking fountains, trophy cases, chalkboards/greenboards inside open classrooms, wooden student desks, wall clocks stuck near dismissal time, and warm-cool fluorescent tube grids.
- **Lighting & Fog Palette:** Linoleum Floor `#C8C2B4`, Cinderblock Wall `#DFDBD0`, Metal Locker `#496580`, Chalkboard `#294435`, Tube Light `#F2F4DA`, Fog `#A8A79B`.
- **Ambient Sounds:** Echoing squeaky rubber sneakers on wax tile, metallic locker latch rattles, distant phantom hallway chatter, abrupt muffled PA chime / school bell ringing.
- **Signature Entities:** Mostly minimal/empty in classic lore; occasional stray Facelings, locker whispers, or rare Partygoer ambush references (*The Fun War* lore in fan adaptations).
- **Gameplay Rules, Hazards & Exits:**
  - *Classroom Loot:* Check unlocked classroom desks and lockers for Almond Water, batteries, keys, and VHS notes.
  - *Locker Hiding:* Metal lockers provide natural stealth cover against rare roaming entities.
  - *Exits:* Double gymnasium/exit doors → **Level 11** or **Level Fun** trap; dark janitor closets → **Level 2 / 3**.
- **Short Rule Summary (EN):** Search unlocked classrooms and lockers for notes and supplies while avoiding phantom bell alerts; watch out for suspicious confetti doors and exit via the hallway double doors.
- **Kısa Kural Özeti (TR):** Not ve malzeme için açık sınıfları ve dolapları arayın, yankılanan zil seslerine karşı tetikte olun; şüpheli konfetili kapılardan kaçının ve koridor çift kapılarından çıkış yapın.

---

### 17. Level 69 — "The Road Trip of Affliction"
- **Source:** [Wikidot Level 69](https://backrooms-wiki.wikidot.com/level-69)
- **Survival Difficulty:** **Pending (`sd-class-?`)** — *Stay Inside Your Vehicle or Perish*
- **Visual Architecture & Props:** Endless, abandoned multi-lane asphalt highway flanked by tall weathered concrete barrier walls under an impenetrable dark void sky. Thick low-lying mist chokes visibility to headlight distance. Player spawns inside a battered, fuel-less retro sedan/hatchback (headlights, interior dash glow, cracked windshield).
- **Lighting & Fog Palette:** Void Sky `#040508`, Wet Road `#1C1E22`, Concrete Wall `#4E5054`, Headlight Cone `#FFF1B8`, Dense Fog `#191D24`.
- **Ambient Sounds:** Low rumbling engine idle (no gas needed), tires humming over asphalt seams, eerie wind howling past cracked windows, intrusive telepathic *"Whispers"* echoing inside the cabin, heavy metallic scraping from above.
- **Signature Entities:** ***The Beings From Above*** (indestructible spider/crab-like void appendages that descend instantly if you step outside the car!), ultra-hostile **Smilers** & **Wretches** lurking in fog.
- **Gameplay Rules, Hazards & Exits:**
  - *Golden Rule:* **Do NOT exit the car** on the open highway—if forced out, sprint straight back inside or under cover before appendages spear/grab you.
  - *Driving Risk vs. Speed:* Fast driving closes distance quickly but crashing into fog-hidden wrecks/entities is fatal; parked too long draws Smilers/Wretches.
  - *Exits:* Drive to the tunnel breakdown landmark (engine fails & smokes—sprint on foot out the tunnel!) → **Level 11**; rare concrete wall noclip → **Level 22**.
- **Short Rule Summary (EN):** Stay inside your vehicle on the foggy highway—exiting summons the *Beings From Above*. Drive cautiously around wrecks until you reach the exit tunnel leading on foot to Level 11.
- **Kısa Kural Özeti (TR):** Sisli otoyolda aracınızın içinde kalın; dışarı çıkmak *Yukarıdaki Varlıklar*ı çağırır. Enkazlara çarpmadan ilerleyin ve Seviye 11'e açılan çıkış tüneline ulaştığınızda yürüyerek kaçın.

---

### 18. Level 94 — "Motion"
- **Source:** [Wikidot Level 94](https://backrooms-wiki.wikidot.com/level-94)
- **Survival Difficulty:** **Class 3** — *Unsafe · Unsecure · Day/Night Entity Surge*
- **Visual Architecture & Props:** Surreal stop-motion claymation/miniature world: endless rolling emerald-green hills dotted with identical flat-faced 1930s–1950s off-white suburban houses (vivid children's-show interiors with glowing CRT TVs), winding roads, vintage milk vans, a King-chess-piece town fountain flowing with Almond Water, water towers, and a **floating funhouse Castle on a Transparent Mountain** in the sky.
- **Lighting & Fog Palette:** Day Sky `#7EC4F2`, Hill Grass `#4BA64F`, House Off-White `#EDEAE0`, Castle Pastel `#D67B9C`, Night Indigo `#0E1124`, Night Fog `#1D1B38`.
- **Ambient Sounds:** Daytime cheerful cartoon music from town siren poles; sudden dead silence at nightfall replaced by uncanny rapid clay footsteps, distorted laugh tracks, and CRT static.
- **Signature Entities:** ***Animations*** (docile/weird by day; merge into rabid, lethal shambling monsters at night!), ***Robo-Men*** (1930s wind-up guards inside the castle), and ***The Animated King*** (boss/trial entity in Throne Room).
- **Gameplay Rules, Hazards & Exits:**
  - *Day/Night Cycle:* Loot **Almond Milk/Water** from milk vans & town fountain by day; **hide indoors (no TVs!) or sprint to the floating Castle** the moment music stops at sunset!
  - *CRT TV Trap:* Standing near static TVs hypnotizes wanderers until starvation.
  - *Exits:* Pass **The Animated King's** nightmare trial in the Castle Throne Room → burst of light to **Level 11** or main levels.
- **Short Rule Summary (EN):** Gather Almond Milk during the cheerful daytime, never stare into static CRT TVs, and shelter indoors or flee up to the Floating Castle before nightfall turns the Animations hostile.
- **Kısa Kural Özeti (TR):** Neşeli gündüz saatlerinde Badem Sütü toplayın, parazitli tüplü TV'lere asla bakmayın; gece çöküp Animasyonlar saldırganlaşmadan içeri saklanın veya Uçan Kaleye kaçın.

---

### 19. Level 97 — "Lighthouse"
- **Source:** [Wikidot Level 97](https://backrooms-wiki.wikidot.com/level-97)
- **Survival Difficulty:** **Class 3** — *Unsafe · Unsecure · Environmental Beam Hazard*
- **Visual Architecture & Props:** Small grass-and-moss island surrounded by a boundless dark saltwater ocean beneath a **starless night sky with a large permanent crescent moon**. Features **17 weathered gravestones** ringed with flowers, an offshore **frozen 18th-century sailboat wreck** (safe M.E.G. outpost), and a towering **ruined white lighthouse** at center spinning a blinding lethal beam.
- **Lighting & Fog Palette:** Starless Night `#090E1A`, Crescent Moon `#DCE6F5`, Sea Foam `#142636`, Lighthouse White `#D4D6D9`, Lethal Beam `#FFFBE0`, Island Grass `#2D4030`.
- **Ambient Sounds:** Endless calm lap of saltwater against rocks, looping **Morse code radio transmission** (*"A LIGHT IN THE DARKNESS..."*), heavy wet footsteps of creeping Ghouls, low foghorn/heartbeat pulse when beam locks on.
- **Signature Entities:** ***Ghouls*** (decomposed humanoids that shamble forward and pin you in place so the lighthouse beam stops spinning and **locks downward to disintegrate you!**).
- **Gameplay Rules, Hazards & Exits:**
  - *Stealth & Cover:* Never get pinned in the open—use gravestones and moss boulders to break Ghoul line-of-sight and dodge the sweeping lighthouse beam.
  - *Safe Haven:* The frozen offshore **18th-century sailboat** serves as spawn/resupply safe zone.
  - *Exits:* Sailboat cabin door → Level 372 (or ship wall noclip → Level 100); lighthouse hatch (high risk!) → Level 522 / oceanic exits.
- **Short Rule Summary (EN):** Use the offshore sailboat as cover, weave past slow Ghouls around the 17 gravestones, and avoid the sweeping lighthouse beam—if a Ghoul pins you, the beam will lock onto your position.
- **Kısa Kural Özeti (TR):** Kıyıdaki gemi enkazını güvenli nokta olarak kullanın, 17 mezar taşının etrafından Gulyabanilere yakalanmadan geçin; bir Gulyabani sizi yakalarsa dönen deniz feneri ışığı üzerinize kilitlenir.

---

### 20. Level 188 — "The Courtyard of Windows"
- **Source:** [Wikidot Level 188](https://backrooms-wiki.wikidot.com/level-188)
- **Survival Difficulty:** **Class 5** — *Exit: 5/5 Dead End · Environment: 4/5 Extreme · Entities: 5/5 Hostile Infestation*
- **Visual Architecture & Props:** Iconic stark-white concrete inward-facing hotel atrium (~45 m wide × 30 m high, reminiscent of Heathrow's Holiday Inn atrium), surrounded by perfectly spaced dark hotel windows staring down into the courtyard. Includes a central **hollow wooden circle** with a clock, a corner table holding a vintage gramophone (*"Daisy Bell"*), and blank white concrete shifting corridors behind rare doors.
- **Lighting & Fog Palette:** Stark White Concrete `#DCE0E4`, Glass Pane Dark `#10161D`, Skylight Diffused `#BAC6D1`, Wooden Circle `#66452F`, Cold Fog `#B8C1C9`.
- **Ambient Sounds:** Heavy, suffocating ghostly silence; rhythmic booming knocks from behind windows; warped vintage gramophone playing *"Daisy, Daisy..."*; dry frigid 13.8°C air-conditioning chill.
- **Signature Entities:** ***Windows*** (Entity 2 — shadowy figures lurking behind glass panes), **Pink-Dress Facelings**, Skin-Stealers, peripheral corridor silhouettes.
- **Gameplay Rules, Hazards & Exits:**
  - *Neuro-Visual/Auditory Traps:* **Avoid approaching ANY window** except the initial entry window (closes in 2–3 min), and **do not step on/pry the central wooden circle**.
  - *Look-Away Rule:* Do not stare directly at shadowy silhouettes behind windows or hallway corners.
  - *Exits:* Immediately backtrack through your **entry window** before it seals; rare vacant dark windows lead to hazardous Level 1.5 (or *Escape the Backrooms* hub link: numbered door 37 → **Level 37**).
- **Short Rule Summary (EN):** Do not step onto the central wooden circle or stare at the shadowy figures behind the courtyard windows; leave immediately through your entry window or a verified corridor exit before the atrium traps you.
- **Kısa Kural Özeti (TR):** Merkezdeki ahşap çembere basmayın ve avludaki pencerelerin ardındaki gölge figürlere bakmayın; avlu sizi hapsetmeden giriş pencerenizden veya doğrulanmış koridor çıkışından hemen ayrılın.

---

### 21. Level 906 — "The Cygnus Archive"
- **Source:** [Wikidot Level 906](https://backrooms-wiki.wikidot.com/level-906)
- **Survival Difficulty:** **Class 1** *(Archive / Safe)* — *Safe · Polite Etiquette Required · Unique Guardian*
- **Visual Architecture & Props:** Infinite grand **Victorian/astral library** (inspired by Trinity College Long Room & Glasgow City Chambers). Towering dark oak bookshelves—some **floating gently in zero gravity**—wooden rolling ladders, blue velvet carpets with gold trim, stained-glass dome ceiling that recedes forever upward, warm hanging candelabras, a cozy **Tea Room**, and Blanche's central writing desk.
- **Lighting & Fog Palette:** Dark Oak `#3B281E`, Blue Velvet Carpet `#1C335E`, Gold Trim `#D4AF4E`, Candelabra Warm `#FFCC78`, Stained-Glass Indigo `#485A99`.
- **Ambient Sounds:** Warm crackling hearth/teakettle hum, soft page turns, distant quill scratching, delicate porcelain cup clinks, echoing serene library acoustics. *(Cameras/VHS static malfunctions here!)*
- **Signature Entities:** ***Blanche*** (Entity 140 — welcoming, pale Victorian librarian with telekinetic authority) and flickering **Light Guides**.
- **Gameplay Rules, Hazards & Exits:**
  - *Etiquette Mechanic:* Running/breaking props or acting hostile triggers warnings → telekinetic freeze → forced teleport ejection! Acting politely restores full HP/Sanity and grants Tea Room buffs.
  - *Entrance:* Touch/swipe across **Blanche's signature** inside hidden books in Levels 0, 4, 5, or 18.
  - *Exits:* **Politely ask Blanche** at the desk to open a portal to any **safe level** of your choice (e.g., Level 4, 10, 11, 37, or 3999!).
- **Short Rule Summary (EN):** Respect the silence of Blanche's library—she heals wounded wanderers and serves calming tea, while rudeness causes telekinetic ejection. Politely request a passage at her desk to jump to any safe level.
- **Kısa Kural Özeti (TR):** Blanche'ın kütüphanesinin düzenine saygı gösterin; nezaket gösterenleri iyileştirip çay ikram eder, kabalık yapanları ise telekineziyle dışarı atar. Güvenli bir seviyeye geçmek için masasından kibarca izin isteyin.

---

### 22. Level Fun (`=)`) — *"The Party Never Ends"*
- **Source:** [Classic / Fandom & Partyverse Archives](https://the-actual-backrooms.fandom.com/wiki/Level_Fun) *(Note: Wikidot retired classic Level Fun into **Level 26 "The SS Fun =)"** and **Entity 67 "Partygoers =)"**!)*
- **Survival Difficulty:** **Class 5** *(Falsely advertised as "Class 0 / Safe =)" by hacked wiki text!)* — *Unsafe · Unsecure · Entity Infestation*
- **Visual Architecture & Props:** Deceptively cheerful endless complex of kids' birthday/party rooms: primary-colored wallpaper, striped party banners, tiled playroom floors, floating latex balloons, plastic tablecloths laden with **suspicious meat cakes & juice**, confetti piles, crawl tunnels, and hidden *"STAFF ONLY"* back corridors.
- **Lighting & Fog Palette:** Party Yellow `#F5D547`, Coral Red `#E64852`, Cyan Trim `#34B7E8`, Warm Party Bulb `#FFF2C2`, Shadow Backroom `#26181A`.
- **Ambient Sounds:** Warped, echoing cheerful birthday calliope / organ music, squeaking balloon rubber, sudden skittering footsteps behind confetti curtains, unsettling wet giggles.
- **Signature Entities:** ***Partygoers (`=)`)*** (yellow humanoid ambushers with stitched smiles & fang-lined arm mouths—turning victims into more Partygoers!) and rare ***Partypoopers (`=(`)*** (blue-masked allies who guide survivors out).
- **Gameplay Rules, Hazards & Exits:**
  - *Trust Nothing:* Never touch balloons (knockout/infection hazard) or eat the "cake" (poison/meat cake trap), and distrust overly cheerful `=)` notes!
  - *Stealth Puzzle:* Hide under tables or pop color-sequenced signal balloons (*Escape the Backrooms* homage) to slip past patrolling Partygoers.
  - *Exits:* Find rare hidden **Partypooper escape doors** or slide tunnels → **Level 37 (*Poolrooms*)** or **Level 1** / **Level 11**.
- **Short Rule Summary (EN):** Ignore cheerful `=)` messages—never touch balloons or eat the cake. Hide from smiling Partygoers behind tables and follow Partypooper clues toward slides or back doors leading to Level 37.
- **Kısa Kural Özeti (TR):** Neşeli `=)` mesajlarına aldanmayın; balonlara asla dokunmayın ve pastaları yemeyin. Masaların arkasına saklanarak Parti Katılımcılarından kaçın ve Seviye 37'ye açılan kaydırak veya arka kapıları bulun.

---

### 23. Level `!` — "Run For Your Life!"
- **Source:** [Classic / Fandom Archives & Escape the Backrooms](https://escapethebackrooms.fandom.com/wiki/Level_!) *(Iconic oddball chase level; archived/homaged on Wikidot via "A Long Forgotten Exclamation...")*
- **Survival Difficulty:** **Class 5** — *Unsafe · Unsecure · Extreme Entity Infestation*
- **Visual Architecture & Props:** High-adrenaline, dead-straight **10 km endless hospital corridor** (*scaled to an intense 600–900m sprint gauntlet for mobile multiplayer!*) lined with gleaming checkered/linoleum floors, locked steel hospital doors, scattered tipped gurneys, overturned wheelchairs, overhead pipes, exit signs, and **rapidly flashing crimson strobe lights**.
- **Lighting & Fog Palette:** Sterile Wall `#593535`, Crimson Strobe `#FF1818` ↔ `#380505`, Exit Sign Green `#19E86A`, Dark Chase Fog `#240404`.
- **Ambient Sounds:** Deafening looping hospital emergency siren, echoing metallic door slams, shattering glass, thunderous horde of pounding footsteps accelerating from directly behind, player hyperventilation & heartbeat.
- **Signature Entities:** Massive unstoppable **mixed horde** (*Smilers, Hounds, Skin-Stealers, Clumps, Partygoers*) surging behind the player with zero mercy.
- **Gameplay Rules, Hazards & Exits:**
  - *Pure Sprint Gauntlet:* **Stop running = instant catch.** Vault/dodge tipped wheelchairs & hospital beds without losing momentum!
  - *Energy Pickups:* Grab glowing **Energy Bars / Almond Water** along the corridor walls to keep Stamina topped up.
  - *Exits:* Sprint all the way to the glowing green **EXIT** double-door at the end → safely escapes back to entry level (**Level 37 / Level 11 / Level 3999** reward route!).
- **Short Rule Summary (EN):** Do not look back and never stop running! Dodge overturned gurneys, grab stamina pickups along the crimson corridor, and crash through the green-lit EXIT door at the end before the horde catches you.
- **Kısa Kural Özeti (TR):** Arkana bakma ve asla durma! Devrilmiş sedyelerden sıyrıl, kızıl koridor boyunca enerji içeceklerini topla ve sürü seni yakalamadan sondaki yeşil ışıklı ÇIKIŞ kapısına atıl.

---

### 24. The End (*Wikidot: Level 601*)
- **Source:** [Wikidot Level 601 — "The End"](https://backrooms-wiki.wikidot.com/level-601)
- **Survival Difficulty:** **Unknown / Undetermined** — *Mysterious Properties · Trap Level · Isolation*
- **Visual Architecture & Props:** Deceptively peaceful modern public library with neat rows of beige/oak bookshelves, carpeted silent reading aisles, harsh white fluorescent strips, central area bearing metallic wall letters spelling **"THE END"** (*or "the end is near"*), old beige CRT **computer terminals** buzzing loudly (`REALITY.EXE`), and locked metal exit doors leading to **Fake Realities**.
- **Lighting & Fog Palette:** Library Wall `#DDD7C8`, Carpet `#7A7269`, Wood Shelf `#5E4632`, Cool Tube `#F5F6FA`, CRT Green Glow `#3CFF7A`, Haze `#BDB9AE`.
- **Ambient Sounds:** Unnaturally dead anechoic silence (**-6.2 dB**) broken ONLY by the harsh electric buzz and fan whine of central CRT computer terminals and crisp footsteps.
- **Signature Entities:** Officially *undocumented*—the danger is **non-Euclidean looping geometry, isolation, and psychological Fake Realities** (deceptive suburban/forest worlds that degrade into nightmare glitches).
- **Gameplay Rules, Hazards & Exits:**
  - *Fake Escape Trap:* Entering unlabeled doors drops players into deceptive *"Frontrooms"* dioramas—find hidden anomalies/numbers in the sky to unlock the terminal code!
  - *Terminal Puzzle:* Interact with the central CRT computer using collected **VHS Tapes / Passcodes** (`REALITY.EXE` / `TRUEEND`) to avoid getting looped.
  - *Exits:* Correct terminal sequence unlocks **Level 3999 (*The True Ending*)** or routes safely to **Level 11**; blind wandering loops endlessly.
- **Short Rule Summary (EN):** This quiet library is a trap—don't trust the "escape" doors blindly. Decode the clues inside the buzzing central computer terminal to break the loop and unlock Level 3999.
- **Kısa Kural Özeti (TR):** Bu sessiz kütüphane aslında bir tuzaktır; "çıkış" kapılarına körü körüne güvenmeyin. Döngüyü kırmak ve Seviye 3999'u açmak için vızıldayan merkezi bilgisayar terminalindeki şifreyi çözün.

---

### 25. Level 3999 — "The True Ending"
- **Source:** [Backrooms Archives — Level 3999 (Fandom)](https://backrooms-arch.wikidot.com/level-3999-fandom)
- **Survival Difficulty:** **Class Habitable / Class 0** — *Safe · Secure · Devoid of Hostile Entities*
- **Visual Architecture & Props:** Jaw-dropping, nostalgic **infinite retro 1980s–1990s neon arcade**: patterned starry-neon black carpet, glowing magenta/cyan/violet overhead neon strips, rows of humming CRT arcade cabinets (playable mini-consoles!), claw machines, prize counter/cafe, indoor skylights, and monumental **shining sunlit glass exit doors** (*"THE FRONTROOMS"*) at the grand atrium wall.
- **Lighting & Fog Palette:** Arcade Carpet `#16122B`, Neon Magenta `#FF3EA5`, Neon Cyan `#2CF6F6`, Warm Gold Prize Light `#FFD966`, Frontrooms Daylight Door `#FFFFFF` / `#FFE8B3`, Haze `#24143D`.
- **Ambient Sounds:** Cheerful blended 8-bit chiptune arcade bleeps, nostalgic distant mall muzak, gentle coin clinks, soft soda-machine hum, uplifting warm breeze glowing near the glass doors.
- **Signature Entities:** **Completely devoid of hostile entities** (peaceful finale lobby / victory celebration zone).
- **Gameplay Rules, Hazards & Exits:**
  - *Finale Checklist:* Complete a short set of nostalgic **personal arcade tasks** (e.g., insert tokens, clear 3 cabinets, collect prize ticket) and hand them to the counter!
  - *Warning:* Do not randomly noclip into dark arcade walls/puddles (may send you back to hazardous sub-levels).
  - *True Exit:* Walk together through the blinding sunlit **glass doors** → **The Frontrooms (True Escape Victory!)** + post-game endless replay unlock.
- **Short Rule Summary (EN):** You're almost home—complete the glowing arcade machine tasks, claim your ticket at the counter, and step through the sunlit glass doors to escape to the Frontrooms!
- **Kısa Kural Özeti (TR):** Eve dönmeye çok yaklaştınız! Parlayan atari makinelerindeki görevleri tamamlayın, bankodan biletinizi alın ve Gerçek Dünyaya (Frontrooms) kaçmak için güneşli cam kapılardan yürüyün.

---

## Canonical Level Transition Graph (Campaign & Escape Flow)

```mermaid
flowchart LR
    L0["L0: Threshold"] -->|Flickering Wall| L1["L1: Habitable Zone"]
    L1 -->|Service Door| L2["L2: Pipe Dreams"]
    L1 -.->|Trap Ceiling| LFUN["Level Fun =)"]
    L2 -->|Fire Door| L3["L3: Electrical Station"]
    L2 -->|Rare Door| L4["L4: Abandoned Office"]
    L3 -->|Elevator| L4
    L3 -->|Elevator| L5["L5: Terror Hotel"]
    L3 -.->|Parked Car| L69["L69: Road Trip"]
    L4 -->|Stairs| L5
    L4 -->|Base Omega| L6["L6: Lights Out"]
    L5 -->|Deep Boiler| L6
    L5 -->|Dark Wood Door| L9["L9: The Suburbs"]
    L6 -->|Follow Waves| L7["L7: Thalassophobia"]
    L7 -->|Underwater Cave| L8["L8: Cave Systems"]
    L8 -->|Floor Drop| L9
    L9 -->|Arrow Signs| L11["L11: Endless City"]
    L9 -->|Grass Walkway| L10["L10: Bumper Crop"]
    L10 -->|Dirt Road| L11
    L69 -->|Exit Tunnel| L11
    L11 -->|High School Door| L52["L52: School Halls"]
    L11 -->|Purple Wall| L3999["L3999: True Ending"]
    L188["L188: Courtyard"] -->|Door 37| L37["L37: Poolrooms"]
    LFUN -->|Partypooper Slide| L37
    L37 -->|Red Hallway| LRUN["Level ! (Run)"]
    LRUN -->|Green EXIT| LEND["The End (L601)"]
    L18["L18: Memories"] -.->|Plush Dino| L906["L906: Cygnus Archive"]
    L906 -->|Ask Blanche| L11
    L94["L94: Motion"] -->|Castle King| L11
    L97["L97: Lighthouse"] -.->|Hatch / Wreck| L14["L14: Paradise"]
    LEND -->|CRT Code TRUEEND| L3999
    L3999 -->|Glass Doors| WIN["THE FRONTROOMS (Escape!)"]
```

## Core Reusable Entity Roster (for 3D / AI Consolidation)
To keep APK size `< 15–20 MB` and maximize visual variety across 25 levels, **8–10 modular entity rigs** cover almost every iconic encounter:
1. **Bacteria / Howler** *(existing v1.0)* — L0 (Escape), L1, L2
2. **Smiler** *(existing v1.0)* — L1, L2, L3, L9, L69, L!
3. **Hound** *(quadruped stalker)* — L1, L3, L4, L5, L8, L9, L11 (calm), L!
4. **Skin-Stealer / Faceling** *(humanoid rigged base, texture/head variants)* — L1, L3, L5, L11, L52, L97 (Ghoul), L188 (Window/Pink Faceling), L906 (Blanche)
5. **Clump** *(multi-limb corner ambush cluster)* — L2, L3, L!
6. **Deathmoth / Winged** *(glow-attracted flier)* — L2, L3, L5, L9, L94
7. **Partygoer (`=)`)** *(balloon-yellow stitched smiling biped)* — Level Fun, L52 (trap), L!
8. **Plush Dino** *(small friendly glowing guide mascot)* — L18, L906 (easter egg)
9. **Apex / Boss Silhouettes** *(procedural shader/tentacle/spotlight actors)* — *The Thing on L7*, *Beings From Above* (L69), *Neighborhood Watch* (L9), *Animated King* (L94), *Lighthouse Beam* (L97).

## Honorable Mentions (Excluded from Top 25)
- **Level 92**: Rewritten 3+ times across wikis (*Vertical Isolation* → *Crimson Glow* → *Fallout Shelter* Oct 2026); skipped in favor of more stable/iconic locales.
- **Level 154** (*"The Laser Game"* / Fandom *"Neon Express"* subway): Strong runner-up for a future transit DLC alongside **Level 36 (*Timeless Airport*)**.
- **Level 9223372036854775807**: Iconic endless spiral staircase meme—great as a secret Easter egg inside Level 3999!

---

# Part 2 — Open-License (CC0 / Public Domain) 3D Model & PBR Audit

All URLs below were **empirically tested on December 23, 2026** via plain unauthenticated `curl` from this VM without spoofing User-Agents, logins, or bypassing CAPTCHAs/anti-bot rules.

## Repository Accessibility & Licensing Matrix

| Source | License | Bare `curl` Status (Dec 23, 2026) | Auth / CAPTCHA? | Formats | Size Profile | Recommendation |
|---|---|---|---|---|---|---|
| **Poly Haven API** (`api.polyhaven.com` / `dl.polyhaven.org`) | **CC0 1.0** (verified) | **HTTP 200** (JSON API + CDN) | **None** | `.gltf` + 1K–4K textures | **266 KB – 2.7 MB** / prop (1K) | **PRIMARY** for realistic props & 877 PBR textures |
| **KayKit Official GitHub** (`github.com/KayKit-Game-Assets`) | **CC0 1.0** (`LICENSE.txt` verified) | **HTTP 302 → 200** (raw ZIP) | **None** | `.gltf`, `.obj`, `.fbx` | **668 KB – 6.66 MB** / full pack! | **PRIMARY** for tiny low-poly furniture/city/character kits |
| **MoveEhr-public GitHub** (`AmritusG/MoveEhr-public`) | **Unlicense** repo + **CC0 1.0** Quaternius models | **HTTP 200** (`raw.githubusercontent.com`) | **None** | `.glb` (split moves) & `.fbx` (52 chars) | **285–322 KB** / `.glb`; **~1.5 MB** / `.fbx` | **PRIMARY** for CC0 Quaternius rigged characters (convert FBX→GLB offline) |
| **OpenGameArt (Quaternius packs)** (`opengameart.org`) | **CC0 1.0** (verified) | **HTTP 200** (direct ZIP links) | **None** | `.zip` (`.fbx`/`.blend`/`.obj`) | 2.1 MB (Animals) – 48.4 MB (52 chars) | **Good** upstream source for Quaternius animals/mechs/chars |
| **Mint Free 3D Models** (`mint.gg`) | **CC0 1.0** (verified on page) | **HTTP 307 → 200** (`model/gltf-binary`) | **None** | `.glb` (direct) | Individual props (9,251 catalog) | **Secondary** source for single quick GLB props |
| **ambientCG API v2** (`ambientcg.com/api/v2`) | **CC0 1.0** | **HTTP 200** (JSON API) | **None** | PBR texture ZIPs | Scalable (`1K-JPG`+) | **Bonus** for procedural wall/carpet/tile PBR maps |
| **Khronos glTF-Sample-Assets** (`KhronosGroup/glTF-Sample-Assets`) | **Mixed!** (CC0, CC-BY 4.0, **CC-BY-NC 4.0**) | **HTTP 200** (`raw.githubusercontent.com`) | **None** | `.glb`, `.gltf` | **8.9 – 17.5 MB** / model (raw!) | **Avoid raw** in APK (huge textures; license check per asset mandatory!) |
| **Quaternius Official Site** (`quaternius.com`) | **CC0 1.0** | **HTTP 200** (GitHub Pages) | JS modal download flow | `.zip` (varies by pack) | Varies | Use OpenGameArt / `MoveEhr-public` for scriptable `curl` |
| **Kenney** (`kenney.nl`) | **CC0 1.0** | **HTTP 403** (nginx blocks bare curl) | No account, **bot header block** | `.zip` (`.glb`/`.obj`/`.fbx`) | Small kits (~1–10 MB) | **Manual browser download only** (do NOT bypass 403) |

---

## 1. Poly Haven REST API (CC0 1.0 — Verified Live)
- **Catalog:** **522 3D models** & **877 PBR texture sets**
- **Endpoints:**
  - Model list: `https://api.polyhaven.com/assets?t=models`
  - Texture list: `https://api.polyhaven.com/assets?t=textures`
  - File manifest: `https://api.polyhaven.com/files/<asset_id>`
  - Direct CDN: `https://dl.polyhaven.org/file/ph-assets/...` (`access-control-allow-origin: *`, HTTP 200)
- **Verified Mobile-Friendly Backrooms Props (1K glTF + included textures):**

| Asset ID | Triangles | glTF JSON | 1K Texture Bundle | Total (1K Raw) | Ideal Backrooms Levels |
|---|---:|---:|---:|---:|---|
| `WetFloorSign_01` | **228** | 2.6 KB | 263.8 KB | **~266 KB** | L0, L4, L37, L52 |
| `SchoolChair_01` | 5,072 | 2.7 KB | 482.0 KB | **~485 KB** | L52, L18 |
| `wooden_table_02` | **196** | 2.7 KB | 482.6 KB | **~485 KB** | L1, L4, L5, L18 |
| `Television_01` | 1,918 | 2.9 KB | 528.4 KB | **~531 KB** | L9, L94 (CRT trap!), LEND |
| `Shelf_01` | **182** | 2.6 KB | 602.8 KB | **~605 KB** | L1, L4, L906, LEND |
| `Barrel_01` | 2,682 | 2.7 KB | 690.2 KB | **~693 KB** | L1, L2, L3, L8 |
| `bleach_bottle` | 4,052 | 2.8 KB | 1.27 MB | **~1.27 MB** | L1, L4, L37 (Almond Water base prop!) |
| `Chandelier_01` | 26,860 | 4.4 KB | 1.30 MB | **~1.31 MB** | L5 (Terror Hotel), L906 *(decimate tris!)* |
| `office_notepads` | **666** | 15.6 KB | 1.32 MB | **~1.33 MB** | L0, L4, L52, L906 |
| `wall_clock` | 3,658 | 9.0 KB | 1.56 MB | **~1.56 MB** | L4, L5, L52, L188 |
| `korean_fire_extinguisher_01` | 9,913 | 7.5 KB | 1.61 MB | **~1.62 MB** | L1, L2, L3, L52, L! |
| `plastic_crate_02` | 5,840 | 2.9 KB | 1.84 MB | **~1.84 MB** | L1, L3, L10 |
| `fire_alarm` | 2,705 | 4.3 KB | 1.95 MB | **~1.95 MB** | L2, L3, L52, L! (red chase light!) |
| `plastic_monobloc_chair_01` | 3,356 | 2.9 KB | 1.95 MB | **~1.95 MB** | L37 (Poolrooms!), L188 |
| `medical_box` | 3,718 | 8.8 KB | 1.97 MB | **~1.98 MB** | L1, L4, L! (medkit!) |
| `signal_flashlight` | 9,730 | 18.0 KB | 2.02 MB | **~2.04 MB** | Player / pickup prop |
| `wooden_crate_02` | 5,176 | 4.2 KB | 2.23 MB | **~2.24 MB** | L1, L10, L97 |
| `rollershutter_door` | **1,104** | 5.4 KB | 2.34 MB | **~2.34 MB** | L1, L11, L3999 |
| `old_military_crate` | 10,476 | 10.1 KB | 2.49 MB | **~2.50 MB** | L1, L3, L8 |
| `vintage_video_camera` | 18,682 | 4.6 KB | 2.71 MB | **~2.71 MB** | Found-footage VHS pickup *(decimate!)* |
| `wooden_bookshelf_worn` | 10,106 | 2.8 KB | 2.77 MB | **~2.78 MB** | L906, LEND |

*Note on APK sizing:* Downscaling Poly Haven 1K textures (`1024×1024`) to `256×256` or `512×512` JPEG/WebP/ETC2 inside packed `.glb` files shrinks a typical `~600 KB–2 MB` texture bundle down to **`~40–150 KB` per prop**!

*Example clean `curl` download:*
```bash
# Inspect 1K glTF + included texture URLs for WetFloorSign_01 (CC0)
curl -fsSL "https://api.polyhaven.com/files/WetFloorSign_01" | jq '.gltf."1k".gltf'
```

*Verified sample PBR textures (877 total):* `blue_floor_tiles_01` (`diff_1k.jpg` = 583 KB), `asphalt_01..07`, `brick_4`, `anti_skid_tiles`, `anti_slip_concrete`, `blue_plaster_weathered`, `box_profile_metal_sheet`.

---

## 2. KayKit Game Assets — Official GitHub (CC0 1.0 — Verified Live)
All verified repositories ship `LICENSE.txt` with **Creative Commons Zero (CC0 1.0)** (`http://creativecommons.org/publicdomain/zero/1.0/`). Every model in a pack shares a **single `1024×1024` gradient atlas** that Kay Lousberg explicitly notes can be downsampled to **`128×128`** for mobile with virtually zero visual loss!

| Repository Direct ZIP URL | HTTP Status | Full ZIP Size | Contents & Backrooms Fit |
|---|---|---:|---|
| `https://github.com/KayKit-Game-Assets/KayKit-Furniture-Bits-1.0/archive/refs/heads/main.zip` | **200** | **668 KB** | 50+ `.gltf` models (`armchair`, `bed_single/double`, `book_set`, `cabinet`, desks, lamps) — L4, L5, L18, L906, LEND |
| `https://github.com/KayKit-Game-Assets/KayKit-City-Builder-Bits-1.0/archive/refs/heads/main.zip` | **200** | **959 KB** | Modular city buildings, streetlights, roads, benches — L9, L11, L94 |
| `https://github.com/KayKit-Game-Assets/KayKit-Dungeon-Remastered-1.0/archive/refs/heads/main.zip` | **200** | **6.31 MB** | 200+ walls, barrels, grates, crates, stairs, pillars — L3, L8, L94 Castle |
| `https://github.com/KayKit-Game-Assets/KayKit-Character-Pack-Adventures-1.0/archive/refs/heads/main.zip` | **200** | **6.14 MB** | 4 rigged characters + **75 animations** — Faceling/NPC/animation source |
| `https://github.com/KayKit-Game-Assets/KayKit-Character-Pack-Skeletons-1.0/archive/refs/heads/main.zip` | **200** | **6.66 MB** | 4 rigged skeleton characters — L14 "guests", L97 Ghouls, Horror props |

*(Inside `KayKit-Furniture-Bits-1.0.zip`, glTF paths live under `addons/kaykit_furniture_bits/Assets/gltf/*.gltf` — e.g. `armchair.gltf` = 3 KB, `book_set.gltf` = 3 KB.)*

---

## 3. Quaternius CC0 Characters, Mechs & Animals (Verified Live)
- **Upstream OpenGameArt (HTTP 200, CC0 1.0):**
  - `https://opengameart.org/content/animated-characters-pack` → direct ZIP: `https://opengameart.org/sites/default/files/ultimate_animated_character_pack_by_quaternius.zip` (48.4 MB full archive; 52 rigged animated characters)
  - `https://opengameart.org/content/animated-mech-pack` (26.4 MB; George, Leela, Mike, Stan — great reference/base for L94 *Robo-Men*!)
  - `https://opengameart.org/content/animated-animales-low-poly` (2.1 MB; Cat/Dog/Wolf/Eagle/Piranha — Dog/Wolf base for *Hounds* & *Samantha*!)
- **GitHub Individual-File Access (`AmritusG/MoveEhr-public`, Unlicense repo bundling verified Quaternius CC0 files, HTTP 200):**
  - Pre-split **`.glb`** animation samples (`models/moves_glb/`):
    - `Knight.glb` — **284.6 KB** (`https://raw.githubusercontent.com/AmritusG/MoveEhr-public/main/models/moves_glb/Knight.glb`)
    - `Idle.glb` — **322.4 KB**
    - `Walk.glb` — **315.4 KB**
  - Individual rigged **`.fbx`** characters (`models/quaternius/characters/FBX/` — ideal to convert offline to low-size `.glb` with Blender):
    - `BaseCharacter.fbx` — **1.49 MB** (Faceling base!)
    - `Worker_Male.fbx` — **1.50 MB** (Hazmat / maintenance worker base!)
    - `Zombie_Male.fbx` — **1.53 MB** (Ghoul / Wretch / Skin-Stealer base!)
    - `Doctor_Male_Old.fbx` — **1.57 MB** (Level `!` hospital NPC!)
    - `Suit_Male.fbx` — **1.61 MB** (Office Faceling / L5 hotel staff!)
- **Official Site:** `https://quaternius.com/` returns HTTP 200 (GitHub Pages), though its interactive download buttons use JS modals (`lity`). Use OpenGameArt or `MoveEhr-public` for clean scriptable downloads.

---

## 4. Mint Free 3D Models (`mint.gg`) — CC0 1.0 (Verified Live)
- Catalog claims **9,251 free CC0 `.glb` downloads** with zero sign-up.
- **Verified sample test:** `https://mint.gg/free-3d-models/download/yellow-6v-torch.glb` → HTTP `307 → 200`, `content-type: model/gltf-binary`, page explicitly states **CC0 / Public Domain**.
- Good for picking individual missing niche props (flashlight, megaphone, retro radio, etc.) without pulling a large pack. *(Verify each asset's license tag individually on its page before bundling.)*

---

## 5. KhronosGroup / `glTF-Sample-Assets` — Mixed Licenses Warning!
Raw GitHub access (`https://raw.githubusercontent.com/KhronosGroup/glTF-Sample-Assets/main/Models/<Name>/glTF-Binary/<Name>.glb`) returns **HTTP 200** cleanly, **BUT** two caveats make raw files unsuitable for direct Android APK inclusion:
1. **Huge raw sizes** due to embedded uncompressed 2K/4K PNG textures.
2. **Mixed licenses** — you MUST inspect `Models/<Name>/README.md` individually!

| Model | License (Verified in README.md) | Raw `.glb` Size | Safe for Commercial CC0 APK? |
|---|---|---:|---|
| `Lantern` | **CC0 1.0** (Microsoft / Frank Galligan) | 9.56 MB | Yes *(only if downscaled to 512px)* |
| `WaterBottle` | **CC0 1.0** (Microsoft) | 8.97 MB | Yes *(Almond Water prototype, downscale!)* |
| `BoomBox` | **CC0 1.0** (Microsoft) | 10.61 MB | Yes *(too heavy raw)* |
| `AntiqueCamera` | **CC0 1.0** (UX3D) | 17.54 MB | Yes *(too heavy raw)* |
| `ToyCar` | **CC0 1.0** (Guido Odendahl) | *(varies)* | Yes *(check variant)* |
| `Box` | **CC-BY 4.0** (Cesium) | tiny | Attribution required (NOT CC0) |
| `CommercialRefrigerator` | **CC-BY 4.0** (Sean Thomas / DGG) | 10.13 MB | Attribution required (NOT CC0) |
| `GlassHurricaneCandleHolder` | **CC-BY 4.0** (Wayfair LLC) | 2.71 MB | Attribution required (NOT CC0) |
| `DamagedHelmet` | **CC-BY-NC 4.0** (theblueturtle_) | 3.77 MB | **NO! Non-Commercial!** |

---

## 6. ambientCG API v2 (CC0 1.0 PBR Textures — Verified Live)
- `https://ambientcg.com/api/v2/full_json?limit=1&type=Material` returned **HTTP 200** (`application/json`).
- Strictly textures/HDRIs/materials (no rigged characters), great complement to Poly Haven's 877 PBR textures if replacing procedural textures in key showcase levels (e.g., L0 carpet, L37 ceramic tile, L5 mahogany wallpaper).

---

## 7. Kenney (`kenney.nl`) — Blocked for Bare `curl`
- Probing `https://kenney.nl/assets/furniture-kit` via bare `curl -sI` returned **`HTTP/2 403`** (`nginx`).
- **Compliance note:** Do **not** attempt User-Agent spoofing or bypassing the 403. Kenney assets remain genuinely CC0 1.0 and require no account, so if specific Kenney packs (*Furniture Kit*, *Retro Urban Kit*, *Car Kit*) are wanted later, a developer should download them manually in a desktop browser (`Download → Continue without donating`) and commit the curated subset under `assets/models/`.

---

## Recommended `< 15 MB` v2.0 Android APK Asset Budget Plan

Keep **level architecture procedural** (fast infinite chunk streaming, crisp 16 KB APK footprint, custom GLSL caustics/flicker/stop-motion shaders) and spend APK budget on **high-impact CC0 props + rigged entities**:

| Layer | Source | Optimization | Target APK Footprint |
|---|---|---|---:|
| v1.0.0 Native Rust (`arm64-v8a` + `x86_64`), Kotlin Compose UI, Procedural Audio | Existing codebase | Already 16 KB aligned | **5.10 MB** |
| **Furniture & Interior Pack** (50+ props for L4, L5, L18, L52, L906, LEND) | KayKit `Furniture-Bits-1.0` (CC0) | Atlas `1024 → 256` PNG/WebP + packed binary `.glb` | **~0.40 MB** |
| **City / Suburb Props** (houses, lamps, benches, roads for L9, L11, L94) | KayKit `City-Builder-Bits-1.0` (CC0) | Atlas `1024 → 256` + only needed meshes | **~0.45 MB** |
| **Hero Realistic Backrooms Props** (`WetFloorSign_01`, `Television_01`, `Barrel_01`, `Shelf_01`, `SchoolChair_01`, `bleach_bottle`, `medical_box`, `fire_alarm`, `office_notepads`, `wall_clock`) | Poly Haven API (CC0) | Resize 1K maps → `256`/`512` JPEG/WebP (`q=78`) inside `.glb` | **~1.40 MB** |
| **Rigged Entities** (Base Faceling, Ghoul/Wretch, Hound/Wolf, Suit Staff, Robo-Man base) | Quaternius CC0 (`MoveEhr-public` / OpenGameArt) | Export quantized GLB, single `256` palette texture, shared clip set | **~1.80 MB** |
| **25-Level Compact PBR Accent Atlas** (wallpaper, carpet, brick, mahogany, pool tile, neon arcade, crimson grass, concrete) | Poly Haven / ambientCG (CC0) or procedural shaders | `512×512` JPEG/WebP seamless albedo + normal | **~1.50 MB** |
| **Estimated Total v2.0 Signed APK** | — | **~4.3 MB under 15 MB!** | **~10.65 MB** |

### Offline Pipeline Recommendations (for `backrooms-renderer` GLES 3.0)
1. **Parse `.glb` only at runtime** (via the lightweight Rust `gltf` crate — zero C++ runtime bloat, preserves 16 KB page alignment cleanly).
2. **Pre-bake offline**: Convert Quaternius `.fbx` / KayKit `.gltf` / Poly Haven `.gltf` into single-file **`.glb`** assets with embedded `256px`–`512px` textures using headless Blender or `gltfpack` / `gltf-transform`.
3. **Skip `KHR_materials_transmission` / `dispersion` / `pbrSpecularGlossiness`** extensions on mobile GLES 3.0—stick to standard **glTF 2.0 core Metallic-Roughness PBR** so every Android GPU (Adreno, Mali, SwiftShader) renders identically at 60 FPS.
4. **Keep `CREDITS_ASSETS.md`** tracking source URLs and `CC0-1.0` verification dates for store compliance (Play Store / F-Droid review).

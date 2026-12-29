# Hollowpeak native handoff

Branch `experimental/renderer-optimization`. Java remains canonical. The native client now runs live survival and creative worlds with a Java generation and meshing worker. No runtime HPF1 snapshot. No Java player saves opened.

## Build and run

From the repository root on Windows with PowerShell 7, JDK 25 on PATH, Rust 1.100 MSVC and Vulkan. First Cargo build needs registry access.

```powershell
./native/prepare.ps1
Set-Location native
cargo build --release --locked
cargo test --release --locked -- --include-ignored
cargo clippy --release --locked --all-targets -- -D warnings
./target/release/hollowpeak.exe --seed=1337
./target/release/hollowpeak.exe --smoke
./target/release/hollowpeak.exe --bench --traverse
./target/release/hollowpeak.exe --bench --furniture
Set-Location ..
./native/reference.ps1
```

Keep the checkout and Java classes available. The exe resolves paths from its compile-time crate directory. Preparation rebuilds Java, isolated Gen and Mesher adapters, a Rust kernels.dll built by rustc, a test fixture and generated packs under native/target. Run it again after upstream changes. Use ./native/bridge.ps1 alone for changes to Live.java after preparation. Re-run bridge.ps1 after changes to kernels.rs or noise.rs too. Close running clients before replacing the DLL. Keep the original Java build and art untouched. Seven LFS pointers remain under docs/pictures only.

Run native/Play.cmd for Windows world selection (PowerShell 7). Continue uses the latest modified native journal. New worlds default to survival. Numeric or Java-hashed text seeds identify worlds within each mode, so reusing one resumes it. Blank seeds randomize. Direct launch defaults to creative. For survival from native run `./target/release/hollowpeak.exe --survival --seed=1337`. Re-run prepare.ps1 on older installs for rules.hp1 and the updated icons.

Survival controls — click to capture, hold left to gather, hold right to eat, right-click to place or open a workbench. E toggles inventory. Select a stack then left-click a destination or right-click to transfer one. Wheel through recipes and click to craft. Start with logs, planks and a workbench. Enter respawns with inventory. Native saves/survival-<seed>.hps uses HPS1 checksummed 184-byte records combining edits with bag, health, stamina, breath, EP and loot RNG. Existing HPS1 and creative HPE1 load. Extended HPS1 records use the high Y bit, 304 bytes and tag 1 for atomic container + player transactions or 2 for travel + player. Older executables cannot safely read upgraded saves. Back up before downgrading. Travel autosaves every 30 active seconds, on bed use and normal close. An abrupt exit can roll back position, view, selected slot, rest and day clock independently of inventory. No Java save conversion.

Rebuild rules.hp1 with prepare.ps1 after updating from the old client. The HPR2 pack is already generated locally. For rule-only edits run `javac -d out-test -cp 'out;lib/*' native/Rules.java` then `java -cp 'out;out-test;lib/*' hp.Rules` from the root.

Right-click a workbench and click Forge in its title. Cycle parts with left or right clicks, then click Forge below the cost. The starting pick needs three planks and a stick. Move to hotbar to wield. Gather three cobble and a stick for a stone pick. For storage select a bag stack then click a container slot, or click stored items to retrieve. Furnace slots are input, fuel, output. Empty before mining. Right-click a bed to set respawn, heal and rest at night. Shift sprints on foot, Ctrl slows or dives, Space jumps or swims up.

Creative controls — click to capture. WASD moves, Space jumps, F toggles flight and left Shift descends. Left digs, right places. E opens the creative block grid, click assigns the highlighted slot, Y picks a block and digits 1–9 or wheel select slots. R cycles the 29 shapes, Shift+R reverses. See the title bar for selection. Esc releases the mouse. Default seed 1337. Each seed has a native/saves/wild-<seed>.hpe edit journal outside target. Only block edits persist. Smoke and benchmark runs use memory-only edits.

## Feature parity checklist

[System index](PARITY.md) groups all 197 Java source files. This is a source coverage checklist, not a claim of behavioral equivalence.

| Java reference | Native implementation | Status and next work |
|---|---|---|
| Noise.Rng, Noise.n3, Gen.generate | src/noise.rs, bridge.ps1 | Rust supplies all four 4 m fields and interpolates 1024 columns via Kernels.java and src/kernels.rs. Test mode checks interpolated samples bitwise. Port column, biome, river, island and feature generation next. |
| World, Chunk.pack, Gen, Mesher | src/stream.rs, world.rs, Live.java | Rust schedules a moving 7×7 window, prioritizes edits, drops stale replies, and decodes packed chunks. Rust propagates sky, warm and cool light with bytewise verification. Java still seeds light and generates the remaining world and meshes from 3×3 neighborhoods. One request in flight and 100 generated chunks cached. No distant terrain yet. |
| World.set, Game save | src/journal.rs | HPE1 locked append log with seed, checksum and partial-tail recovery. Synchronous flush per edit. New records use the reserved byte for shape and orientation (nonzero words XOR 0x8000). Existing HPE1 records load, older clients reject extended records. No HPE1 compaction, creative player state, legacy import or Java save writes. |
| MeshWriter, mesh.vert, foliage.vert, gbuf.frag | src/gpu.rs, terrain.wgsl | Indexed smooth terrain, building shapes, plants, animated grass and leaf instances. CPU frustum culling. Ground material sampled per vertex. HPL5 separates water indices. Alpha blend uses column depth, wave normals, Fresnel sky, sunlight and foam. No scene-depth refraction, underwater view or SSR. Restore GPU visibility, voxel material blending, water and postprocessing. |
| Air, Sky, lighting.glsl, shadow.frag | src/sky.rs, terrain.wgsl | Native atmospheric light integration and 1200 s cycle, single 2048² sun shadow map and vertex light channels. Sky background approximate. Missing cascades, clouds, weather, volumetrics, AO and optional voxel RT. |
| Textures, Art, Grounds, Surfaces | Bake.java, src/gpu.rs | HPM3 deduplicated 37×512 and 96×1024 layers with mip chains, face mappings and UV turns. Includes 99 authored pictures. Block relief and surface maps incomplete. |
| Gear, Furniture, Models, Bodies | Furnish.java, src/furniture.rs | HPO1 stores ten fitted GLBs, two LODs and one pair of color/material sheets. Instancing, normal detail and shadows. No hinged animation, moving bodies, complete model set or model mip chains. |
| Key, Player, Game.kit, Hud, Items | Icons.java, src/creative.rs, player.rs | Nine slots, six creative starting blocks, 199 placeable entries, 82 pictures and text fallback. Slots 1–3 reserved for unported tools. Forms.java compiles Build.voxel and Shapes.form into HPB1. Native oriented placement uses voxel face intersections, with approximate smooth-ground targeting. Shape collision still uses full cells. Basic fixed-step AABB locomotion and voxel targeting. Restore shape-aware physics, placement rules, menus and interaction semantics. |
| Items, Bag, Menu.craft | Rules.java, src/bag.rs, survival.rs, Icons.java | 36 slots including hotbar. Java stack caps, food, loot tables, ingredient substitutions and 167 recipes. Workbench gating. Native layout differs from Java. Forged stacks reserve IDs 1024 + type × 2048 + head × 96 + handle × 8 + gem. Count stores remaining uses. Keep existing Java ordinals stable. 18 shapes, 17 heads, 10 handles, 6 gem choices. Common stats only. Missing rarity, powers, full gem effects, hammer area, weapon combat, equipment slots and original gear icons. |
| Player, Game, Hud | src/survival.rs, player.rs, journal.rs | Timed bare-hand mining, placement consumption, food, regeneration, drowning, fall damage, EP accrual, death and respawn. Tiered blocks can break without drops. Tool fit, speed, tier, wear, mending and ruby smelting implemented. Sprint, steering, variable jump, swim and dive use Java base constants. Missing level spending, full stamina system and death loot. |
| Game.smelt, Openings.storage, Game.sleep | storage.rs, travel.rs, journal.rs, survival.rs | 27 storage slots, fuel, background smelting, cooking, bed spawn, day clock, rest healing and EP/dig bonus. No generated loot, nearby enemy check, comfort scaling, seat or hinge logic. Storage classification uses base block IDs. Active ovens tick at 10 Hz and flush on stack changes and close. |
| Menu.worlds, fresh | Play.ps1 | Windows launcher with native journals sorted by modification time. Still need in-engine title, named worlds, hero, pause and settings. |
| Game, Mob, Battle, engine.anim/audio | Pending | No creatures, combat, character animation or audio. Preserve original playtests as acceptance criteria. |
| Platform and mods | Pending | Retain shared PBR, directional UVs, LOD automation, alternative lighting, hardware RT, DLSS and frame generation, modular gameplay and WASM, OpenXR VR and independent mobile backends after parity. |

## Latest validation

Local checkpoints f83ace6, b5ae72f, 238f3bb. Offline locked release build, cargo fmt, strict all-target Clippy and all 17 release tests including ignored passed. Includes wood to stone progression, broken tools, forge to chest clicks, furnace, mixed journal records with interrupted tail, travel, swimming, jumping and worker reference. Hidden Vulkan survival smoke passed at 2560×1440 seed 1337 on RTX 3070 Ti. This exercises spawn, water, edit remeshing and inventory drawing. No prolonged manual play, real-world resume across distant chunks or matched performance comparison yet.

## Prior inventory validation

Release build, fmt, strict Clippy and all 12 release tests including ignored passed. Includes survival gathering through bench placement and eating, HPS1 replay, HPE1 recovery and Java live reference. Vulkan RTX 3070 Ti survival smoke at seed 1337 verified edits and water, inventory capture inspected. Play.ps1 -Check constructed controls and tested seed parsing. Interactive launcher and prolonged survival play untested. No new performance comparison.

## Earlier validation

Release build, fmt, Clippy and nine tests passed including live parity, shape direction and journal recovery. Default smoke added a 3×3 pool and checked water geometry and Vulkan submission. No manual visual check of water or controls yet. Rebuilt bridge and forms separately this pass. Same 1440p setup below measured 426.1 FPS, p99 2.847 ms, p99.9 3.214 ms. Traversal p99 3.894 ms, max 8.688 ms over 1470 frames, slower than prior single run. Investigate worker latency before claiming regression or improvement.

## Previous baseline

Full prepare.ps1, release build, fmt, Clippy with warnings denied, eight tests, default spawn smoke, Vulkan captures and traversal passed. Live seed 5 center chunk matched Java HPF1 block words and densities. Negative seed and coordinates also passed lattice checks. Sky colors matched Java within 1e-6 at three times. Journal test checks locking, seed mismatch, partial tail and replay. Captured chest, chair and anvil with --bench --furniture. Add --show-blocks to --bench for the grid capture. Manual input and long-running play remain unverified.

RTX 3070 Ti 617.42, hidden 2560×1440 Immediate, seed 5 B1 Whisperwood, eye (2089.7073,159.7,1858.2665), yaw 40°, pitch −8°, time .42. Final run loaded 49 live chunks in 5.10 s, first GPU-complete frame at 9.08 s including startup. After 90 warmups, 1200 frame intervals including final drain averaged 2.332 ms (428.8 FPS), p50 2.318, p95 2.561, p99 2.736, p99.9 3.672 ms. Peak sampled client working set 655 MB excluding Java and VRAM. Throughput varies substantially between runs. Same HPM3 scene before bounded uploads and culling peaked at 1642 MB, immediately after at 646 MB. No sustained FPS gain established.

Traversal moved four chunks east and back in 32 m steps, waiting for settlement while drawing. Verified eviction and replay of one edit, 1347 frames over 2.70 s, p50 2.013, p99 2.940, p99.9 5.117, max 5.533 ms. No disk flush in this test. Neither run measures display latency. Reference Java preset 2 RT 0 previously measured 12.32 ms mean and 13.889 ms p99. Java has more distant geometry, lighting and gameplay. **No equivalent-quality performance comparison yet.** Capture paths are native/target/forest.ppm and out-test/reference/forest.png.

## Next gates

1. Extend tool persistence for Items.Tool.make rarity, powers and charms, then Wear, armor slots, Growth and perks. Test old records and real close/reopen across chunk boundaries. Next port Harvest tree and hammer behavior, generated containers, Openings and seating. Follow with Actor, Cast, Person, Rig, Fighter and Mob plus menus and audio. Keep original Java as oracle. Preserve shared PBR and Tripo3D/Blender asset updates, WASM access to modular rules, low latency PC, optional DLSS/frame generation, hardware RT, alternate lighting, OpenXR and independent mobile optimization as deferred goals.
2. Expand paired Java and Rust frame and generation tests across a village, cave, water and negative coordinates. Port Gen.column, vertical density evaluation and light seeding behind the same verification hook. Preserve Java as an independent oracle.
3. Match material, water, lighting and view-distance passes. Profile GPU timestamps and traversal with disk edits. Provisional 1440p desktop budgets at 120 Hz are CPU ≤5 ms and GPU ≤8 ms overlapping, p99 ≤8.33 ms, total RAM ≤6 GiB and VRAM ≤5 GiB.

# Hollowpeak native handoff

Branch `experimental/renderer-optimization`. Java remains canonical. The native client now runs a live creative world with a Java generation and meshing worker. No runtime HPF1 snapshot. No Java player saves opened.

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

Keep the checkout and Java classes available. The exe resolves paths from its compile-time crate directory. Preparation rebuilds Java, isolated Gen and Mesher adapters, a Rust kernels.dll built by rustc, a test fixture and three packs under native/target. Run it again after upstream changes. Use ./native/bridge.ps1 alone for changes to Live.java after preparation. Re-run bridge.ps1 after changes to kernels.rs or noise.rs too. Close running clients before replacing the DLL. Keep the original Java build and art untouched. Seven LFS pointers remain under docs/pictures only.

Click to capture. WASD moves, Space jumps, F toggles flight and left Shift descends. Left digs, right places. E opens the creative block grid, click assigns the highlighted slot, Y picks a block and digits 1–9 or wheel select slots. R cycles the 29 shapes, Shift+R reverses. See the title bar for selection. Esc releases the mouse. Default seed 1337. Each seed has a native/saves/wild-<seed>.hpe edit journal outside target. Only block edits persist. Smoke and benchmark runs use memory-only edits.

## Feature parity checklist

| Java reference | Native implementation | Status and next work |
|---|---|---|
| Noise.Rng, Noise.n3, Gen.generate | src/noise.rs, bridge.ps1 | Rust supplies all four 4 m fields and interpolates 1024 columns via Kernels.java and src/kernels.rs. Test mode checks interpolated samples bitwise. Port column, biome, river, island and feature generation next. |
| World, Chunk.pack, Gen, Mesher | src/stream.rs, world.rs, Live.java | Rust schedules a moving 7×7 window, prioritizes edits, drops stale replies, and decodes packed chunks. Rust propagates sky, warm and cool light with bytewise verification. Java still seeds light and generates the remaining world and meshes from 3×3 neighborhoods. One request in flight and 100 generated chunks cached. No distant terrain yet. |
| World.set, Game save | src/journal.rs | HPE1 locked append log with seed, checksum and partial-tail recovery. Synchronous flush per edit. New records use the reserved byte for shape and orientation (nonzero words XOR 0x8000). Existing HPE1 records load, older clients reject extended records. No compaction, player state, legacy import or Java save writes. |
| MeshWriter, mesh.vert, foliage.vert, gbuf.frag | src/gpu.rs, terrain.wgsl | Indexed smooth terrain, building shapes, plants, animated grass and leaf instances. CPU frustum culling. Ground material sampled per vertex. HPL5 separates water indices. Alpha blend uses column depth, wave normals, Fresnel sky, sunlight and foam. No scene-depth refraction, underwater view or SSR. Restore GPU visibility, voxel material blending, water and postprocessing. |
| Air, Sky, lighting.glsl, shadow.frag | src/sky.rs, terrain.wgsl | Native atmospheric light integration and 1200 s cycle, single 2048² sun shadow map and vertex light channels. Sky background approximate. Missing cascades, clouds, weather, volumetrics, AO and optional voxel RT. |
| Textures, Art, Grounds, Surfaces | Bake.java, src/gpu.rs | HPM3 deduplicated 37×512 and 96×1024 layers with mip chains, face mappings and UV turns. Includes 99 authored pictures. Block relief and surface maps incomplete. |
| Gear, Furniture, Models, Bodies | Furnish.java, src/furniture.rs | HPO1 stores ten fitted GLBs, two LODs and one pair of color/material sheets. Instancing, normal detail and shadows. No hinged animation, moving bodies, complete model set or model mip chains. |
| Key, Player, Game.kit, Hud, Items | Icons.java, src/creative.rs, player.rs | Nine slots, six creative starting blocks, 199 placeable entries, 82 pictures and text fallback. Slots 1–3 reserved for unported tools. Forms.java compiles Build.voxel and Shapes.form into HPB1. Native oriented placement uses voxel face intersections, with approximate smooth-ground targeting. Shape collision still uses full cells. Basic fixed-step AABB locomotion and voxel targeting. Restore shape-aware physics, placement rules, inventory, menus and interaction semantics. |
| Game, Mob, Battle, engine.anim/audio | Pending | No survival, crafting, creatures, combat, character animation or audio. Preserve original playtests as acceptance criteria. |
| Platform and mods | Pending | Defer SDKs, WASM, XR and mobile until baseline parity. |

## Latest validation

Release build, fmt, Clippy and nine tests passed including live parity, shape direction and journal recovery. Default smoke added a 3×3 pool and checked water geometry and Vulkan submission. No manual visual check of water or controls yet. Rebuilt bridge and forms separately this pass. Same 1440p setup below measured 426.1 FPS, p99 2.847 ms, p99.9 3.214 ms. Traversal p99 3.894 ms, max 8.688 ms over 1470 frames, slower than prior single run. Investigate worker latency before claiming regression or improvement.

## Previous baseline

Full prepare.ps1, release build, fmt, Clippy with warnings denied, eight tests, default spawn smoke, Vulkan captures and traversal passed. Live seed 5 center chunk matched Java HPF1 block words and densities. Negative seed and coordinates also passed lattice checks. Sky colors matched Java within 1e-6 at three times. Journal test checks locking, seed mismatch, partial tail and replay. Captured chest, chair and anvil with --bench --furniture. Add --show-blocks to --bench for the grid capture. Manual input and long-running play remain unverified.

RTX 3070 Ti 617.42, hidden 2560×1440 Immediate, seed 5 B1 Whisperwood, eye (2089.7073,159.7,1858.2665), yaw 40°, pitch −8°, time .42. Final run loaded 49 live chunks in 5.10 s, first GPU-complete frame at 9.08 s including startup. After 90 warmups, 1200 frame intervals including final drain averaged 2.332 ms (428.8 FPS), p50 2.318, p95 2.561, p99 2.736, p99.9 3.672 ms. Peak sampled client working set 655 MB excluding Java and VRAM. Throughput varies substantially between runs. Same HPM3 scene before bounded uploads and culling peaked at 1642 MB, immediately after at 646 MB. No sustained FPS gain established.

Traversal moved four chunks east and back in 32 m steps, waiting for settlement while drawing. Verified eviction and replay of one edit, 1347 frames over 2.70 s, p50 2.013, p99 2.940, p99.9 5.117, max 5.533 ms. No disk flush in this test. Neither run measures display latency. Reference Java preset 2 RT 0 previously measured 12.32 ms mean and 13.889 ms p99. Java has more distant geometry, lighting and gameplay. **No equivalent-quality performance comparison yet.** Capture paths are native/target/forest.ppm and out-test/reference/forest.png.

## Next gates

1. Expand paired Java and Rust frame and generation tests across a village, cave, water and negative coordinates. Port Gen.column, vertical density evaluation and light seeding behind the same verification hook. Preserve Java as an independent oracle.
2. Match material, water, lighting and view-distance passes. Profile GPU timestamps and traversal with disk edits. Provisional 1440p desktop budgets at 120 Hz are CPU ≤5 ms and GPU ≤8 ms overlapping, p99 ≤8.33 ms, total RAM ≤6 GiB and VRAM ≤5 GiB.
3. Restore shape collision, survival inventory and crafting, menus and save round trips against disposable worlds. Test crash recovery before enabling legacy writes.

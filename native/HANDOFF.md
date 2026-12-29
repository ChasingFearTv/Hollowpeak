# Native checkpoint

## Run from the repository root

Windows, PowerShell 7, JDK 25, Rust 1.100 MSVC, Vulkan driver. The first Cargo build needs registry access.

```powershell
./native/prepare.ps1
cargo test --release --locked --manifest-path native/Cargo.toml -- --include-ignored
cargo run --release --locked --manifest-path native/Cargo.toml
cargo run --release --locked --manifest-path native/Cargo.toml -- --bench
./native/reference.ps1
```

Click to capture the mouse. Escape releases it. WASD moves, Space jumps, F toggles flight, left Shift descends in flight. Left click digs and right click places oak planks. Close the window to exit. **Edits are temporary.** No player worlds are opened. The executable currently resolves data relative to its build-time crate directory.

## Architecture and asset contract

- Export.java follows test/View.java's B1 search for seed 5. HPF1 stores big-endian dimensions and local camera X/Z, 256 RGB/flag entries, then 7×7 Java Chunk.pack streams in Z-major order. Each contains 32×512×32 cells, Y contiguous. world.rs bounds-checks RLE and retains packed block words and signed densities. This interchange format is separate from game saves.
- Bake.java invokes Java's own painter, surface detail, finishing and mip routines offline. Reflection is isolated here and sensitive to upstream method changes. HPM1 carries 256 top/side/bottom layer triples then 16 layer-major 512² sRGB RGBA mip chains down to 1². Alpha carries height or foliage coverage. Edit source art in art/materials and rerun preparation. Layer zero falls back to the average palette. Preserve original files, units and UV direction. Version incompatible changes.
- main.rs schedules bounded parallel chunk meshing and uploads. world.rs emits eight-byte face instances and probes vertical visibility. gpu.rs uses wgpu's Vulkan backend and WGSL with an sRGB swapchain. player.rs advances AABB motion at 120 Hz. The view is finite. Edits synchronously rebuild nearby chunks.
- Keep the original Java renderer intact. Smooth terrain, shaped blocks, vegetation, weather, water, lighting and GPU culling still need parity. No native persistence, streaming, survival systems, mod runtime, RT, upscaling, mobile or XR yet.

## Validation and measurements

Java build.sh compiled game and tests with JB pointing to installed JDK 25. Java View reported zero errors. prepare.ps1 generated 4,282,994-byte HPF1 and 22,370,372-byte HPM1. Release build, four tests including fixtures, and release Clippy with warnings denied passed. Inspected GPU readback against the Java screenshot. Manual mouse and keyboard play remains unverified. Dynamic vertex indexing of local WGSL arrays crashed pipeline creation on this driver. Direct vertex calculations passed.

Windows RTX 3070 Ti driver 617.42, hidden 2560×1440 windows, Whisperwood (2089.707, 159.7, 1858.266), yaw 40°, pitch −8°, 90 warmup and 1,200 timed frames. One sample run per path. Times include submission and final GPU drain. These are throughput intervals, not display latency. P99.9 is noisy at this length.

| Workload | FPS | mean ms | p50 | p95 | p99 | p99.9 |
|---|---:|---:|---:|---:|---:|---:|
| Java preset 2, RT 0 | 81 | 12.32 | 12.263 | 13.332 | 13.889 | 16.888 |
| Rust simplified cubic fixture, Immediate | 1106.9 | 0.903 | 0.900 | 1.022 | 1.204 | 1.583 |

**Different workloads and visual quality. No speedup established.** Java built the live scene, renderer ready in 57,481 ms, scene settled in 21,596 ms. Surface pass 7.14 ms, shadows 0.95 ms, 7.90M triangles. Java reported cloud cover 0.15 despite requesting 0.45. Rust loaded prebaked data in 35.3 ms, meshed and uploaded in 36.8 ms, first completed frame at 401 ms excluding offline preparation. 1,038,263 faces, 8.31 MB instance payload. Sampled peak process working set 348 MiB including benchmark readback. Actual VRAM, Java peak RAM, moving-camera streaming and input latency remain unmeasured. Captures in out-test/reference/forest.png and native/target/forest.ppm when surface copy is supported.

Git LFS reported 7,944 populated entries and seven pointers in docs/pictures only (castle, cave_hud, lamps, map_cave, map_land, place_castle1, wind2 PNGs). No fetch performed.

## Next gates

1. Match Java geometry and surface shading in the same camera. Start with hp/Mesher and res/shaders. Compare captures and GPU timestamps before tuning. Recheck transparent faces, canopy shade and frame tails during edits.
2. Add a bounded chunk stream with generation cancellation and dirty mesh revisions. Measure a fixed traversal and edit burst. Provisional 1440p desktop targets at 120 Hz are CPU ≤5 ms and GPU ≤8 ms overlapping, p99 ≤8.33 ms, RAM ≤6 GiB and VRAM ≤5 GiB. Validate on target hardware.
3. Port Java save semantics behind read-only golden fixtures first. Test recovery and compatibility on copies before enabling writes. Expand survival, inventory and crafting against existing Java playtests.
4. Defer WIT permissions and resource limits, PBR import tooling, optional graphics SDKs and platform work until core parity is testable.

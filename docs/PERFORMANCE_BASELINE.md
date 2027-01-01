# Performance baseline

The original game at `f389fbf6` (v1.0.5), measured on 2026-12-29. A new engine has to beat these numbers in the same conditions. **This is a first baseline: one PC, one run per row, and several required measurements are still missing.**

Ryzen 9 7950X3D, RTX 4070 Ti (driver 621.01), 31 GB RAM, Windows 11, JDK 25. 2560x1440, 100% render scale, dynamic resolution off, no other game running. Ordinary desktop programs were open.

## Fixed view: forest

Whisperwood, seed 5, `View` at `B1,g+1.7,0,40,-8,.42`. Graphics card time in milliseconds.

| Quality, ray tracing | Frame | Surfaces | Ray tracing | Lighting | Shadows | Resolve | Other |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Low, off | 6.05 (165 fps, **monitor limit**) | 2.54 | 0 | 0.45 | 0.21 | 0.44 | 0.33 |
| Medium, off | 6.81 (147 fps) | 2.88 | 0 | 0.46 | 0.50 | 0.44 | 0.60 |
| High, level 1 | 8.15 (123 fps) | 3.07 | 1.44 | 0.58 | 0.48 | 0.45 | 0.69 |
| Ultra, level 2 | 9.70 (103 fps) | 3.37 | 1.72 | 0.63 | 0.83 | 0.46 | 0.87 |

The High view contains 8.23 million triangles.

## Moving through the world

`Play pace`, seed 1337, High, ray tracing level 1, 1,200 frames each.

| Route | Mean | Middle frame | 1% slowest above | Slowest | Processor | Graphics card | Creatures |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Walking through a town | 11.8 ms (85 fps) | 11.7 ms | 17.8 ms | 45.9 ms | 2.6 ms | 8.4 ms | 31 |
| Sprinting across land | 8.6 ms (116 fps) | 8.2 ms | 20.7 ms | 66.6 ms | 1.8 ms | 6.0 ms | 19 |

**These two rows were single runs and too slow.** Three runs on the next day gave the original 120 fps in the same town and 161 on land. Use the numbers below.

## Final build against the original, 2026-12-30

Same route, seed 1337, 2560x1440, High, ray tracing level 1, full resolution, 8 GB of Java memory, one game at a time, versions alternating. Mean frame time in milliseconds.

| | Town | 1% slowest above | Land | 1% slowest above | Runs |
| --- | --- | --- | --- | --- | --- |
| Original 1.0.5, OpenGL | 8.3 (120 fps) | 11.7 | 6.2 (161 fps) | 11.5 | 3 |
| This branch, OpenGL, **same world** | 8.5 (118 fps) | 14.1 | 6.3 (160 fps) | 11.7 | 2 |
| This branch, Vulkan, **same world** | 7.4 (136 fps) | 10.3 | 5.3 (190 fps) | 9.3 | 2 |
| This branch, OpenGL, new world | 9.1 (110 fps) | 16.9 | 6.2 (160 fps) | 10.5 | 3 |
| This branch, Vulkan, new world | 8.0 (124 fps) | 11.9 | 5.4 (185 fps) | 9.6 | 3 |

- **In the same world Vulkan needs 11 to 15% less time per frame than the original.** Ray tracing and surfaces gain the most. The view distance is the same.
- The new towns have more in view, which costs about 0.6 ms on both renderers. With OpenGL their slowest 1% is clearly slower than before. Uploading the voxel window (`Voxels.upload`) is the largest pause there.
- Making item pictures (`Renderer.iconPass`, `finishIcon`) still causes the longest single pauses, on all versions.
- An earlier comparison of 131 with 85 fps in town was too favourable to Vulkan. The 85 was the single slow run above.

"Same world" is a test build whose new worlds use the `ECOLOGY` generator of 1.0.5.

| Start-up (`hp.Main --check`) | Original | OpenGL | Vulkan |
| --- | --- | --- | --- |
| Nothing prepared yet | 31.5 s | 32.8 s | 31.0 s |
| Afterwards, two runs | 18.0, 17.2 s | 18.6, 17.9 s | 17.6, 17.8 s |

Memory at High in one place: 7.4 GB in all with Vulkan, 6.6 before the material library. On the graphics card 5.3 GB, plus 1.4 GB shared.

| Loading on 30 threads, warmed up (`MeshTest`), 2026-12-30 | Java | Rust, 59fd7056 | Rust, 659d2a99 | Rust, 4487cad7 |
| --- | --- | --- | --- | --- |
| Generate 729 chunks | 692 to 726 ms | 596 ms | 648, 674 ms | 347 to 553 ms |
| Mesh 625 chunks | 1,078 to 1,102 ms | 1,177 ms | 947, 881 ms | 867 to 938 ms |
| Rebuild one chunk after an edit | 10.2 to 11.2 ms | 8.5 ms | 7.9, 7.9 ms | 8.4 to 8.6 ms |

One to four runs each, so read small differences as noise. Generation did not change between the first two Rust versions.

| Far land, 24 threads (`hp.LodProf 500 500`), two runs | Java | Rust |
| --- | --- | --- |
| 49 tiles, 64 m steps | 0.41, 0.38 s | 0.37, 0.35 s |
| 121 tiles, 16 m steps | 1.20, 1.17 s | 0.86, 0.82 s |
| 121 tiles, 4 m steps | 2.85, 2.64 s | 2.53, 2.49 s |

| 2560x1440, High, full resolution, Vulkan, new world. Two runs each, alternating | `4487cad7` | `0513f7ab` |
| --- | --- | --- |
| Town, mean | 8.3, 8.2 ms | 8.0, 8.3 ms |
| Town, 1% slowest above | 14.6, 11.8 ms | 12.5, 12.5 ms |
| Town, slowest frame | 42.6, 45.0 ms | 29.2, 36.9 ms |
| Land, mean | 5.4, 5.4 ms | 5.5, 5.6 ms |
| Land, 1% slowest above | 10.6, 11.6 ms | 13.3, 13.4 ms |
| Land, slowest frame | 35.2, 35.5 ms | 21.2, 22.0 ms |

Moving streaming, collision and bodies to Rust did not change the average. The longest pauses are shorter, but the slowest 1% on open land got about 2 ms worse. Not looked into yet.

Saving a world with 20,000 changed blocks (`-Dtime=true Play save`), middle of nine: Java 42 ms, Rust 19 ms.

`hp.RustCheck` prints averages that include Java's warm-up and flatter Rust. Use `MeshTest` to judge speed.

## LabPBR and the waters against 1.1.0, 2026-12-31

2560 x 1440, High, ray tracing Low, 100% size, same seed and places, versions in turns, two runs each at the waters and three elsewhere, nothing else running. Mean frames a second:

| Place | 1.1.0 | Now |
| --- | --- | --- |
| Town (seed 1) | 120, 120, 115 | 115, 114, 113 |
| Open land (seed 1) | 117, 116, 111 | 116, 118, 110 |
| Lake from above, under water (seed 5) | 146, 146 and 172, 172 | 128, 129 and 150, 149 |
| River | 129, 128 and 159, 155 | 114, 114 and 135, 139 |
| Lagoon | 127, 119 and 152, 145 | 100, 104 and 124, 125 |
| Tall fall | 132, 133 and 166, 159 | 121, 114 and 155, 145 |

Graphics memory of the town and land run fell from 6.6 to 5.6 GB, because every material is compressed and only those near the player are there in full size. The waters cost more because they now show plants, real grounds, rings and light on the bed. The first start after an update prepares 266 materials and takes about 31 instead of 16 seconds.

## Living weather against the materials version, 2026-12-31

`facebf79` against `68fa6e33`, release builds. 2560x1440, High, full resolution, ray tracing level 1, no frame limit, seed 1337, the same three cameras. Three runs of 20 seconds at every place. Nothing else ran, no second game and no build. The materials version was measured first and last, and both runs agree within 0.25 ms. All times in ms.

| Place | Weather | Frame, mean | Slowest 1% above | Graphics card p50 / p95 / p99 | Processor p50 / p95 / p99 | Slowest frame |
| --- | --- | --- | --- | --- | --- | --- |
| Town | none (materials version) | 8.5 (118 fps) | 10.0, 10.1 | 8.3 / 9.1 / 9.4 | 2.5 / 3.0 / 3.6 | 12.3, 28.4 |
| Town | clear | 8.7 (115 fps) | 10.3 | 8.6 / 9.5 / 9.7 | 2.6 / 3.4 / 4.0 | 25.8 |
| Town | downpour | 8.9 (112 fps) | 10.5 | 8.9 / 9.6 / 9.9 | 3.3 / 4.2 / 5.1 | 59.2 |
| Town | blizzard | 8.6 (116 fps) | 10.3 | 8.6 / 9.3 / 9.5 | 2.9 / 3.5 / 3.8 | 29.6 |
| Coast | none | 7.4 (135 fps) | 8.0, 8.3 | 7.4 / 7.5 / 7.5 | 0.7 / 1.0 / 1.1 | 22.4, 10.5 |
| Coast | clear | 7.7 (130 fps) | 8.2 | 7.7 / 7.7 / 7.8 | 0.8 / 1.3 / 1.7 | 10.5 |
| Coast | downpour | 7.9 (127 fps) | 8.7 | 7.9 / 8.0 / 8.0 | 1.0 / 1.6 / 1.8 | 22.9 |
| Coast | blizzard | 7.7 (130 fps) | 8.5 | 7.7 / 7.8 / 7.8 | 1.2 / 1.7 / 1.8 | 28.0 |
| Forest | none | 7.5 (133 fps) | 8.1, 8.4 | 7.5 / 7.6 / 7.6 | 0.8 / 1.1 / 1.2 | 22.0, 23.5 |
| Forest | clear | 7.8 (128 fps) | 8.4 | 7.8 / 7.9 / 7.9 | 0.8 / 1.2 / 1.5 | 8.5 |
| Forest | downpour | 8.0 (125 fps) | 8.9 | 8.0 / 8.1 / 8.2 | 1.1 / 1.6 / 1.8 | 9.2 |
| Forest | blizzard | 7.7 (130 fps) | 8.6 | 7.7 / 7.8 / 7.8 | 1.2 / 1.6 / 1.8 | 9.0 |

- The weather costs at most 0.5 ms of graphics card time at the 95th percentile. The goal was 2.5 ms.
- It costs 0.2 to 0.4 ms of processor time in clear weather, and 0.4 to 1.1 ms in a downpour or blizzard. **The goal of 0.5 ms is missed**, most in a downpour in the town. The graphics card is the slower of the two at every place, so this costs no frames here. It may on a PC with a slow processor.
- One frame of 59 ms in the downpour in the town, the only one above 33 ms in about 113,000 frames.
- An earlier set from the same evening was thrown away, because other games and builds ran beside it.

Repeat it: `HP_CASE=<name> HP_SECONDS=20 HP_WEATHER=<state>` with `--run Play weatherproof -Dw=2560 -Dh=1440 -Dpreset=2 -Drt=1 -Dfull=true`. It writes every frame to `build/wx/<name>.csv`.

## What this means

1. **Drawing is already efficient.** The graphics card culls and issues its own draws. Drawing surfaces and tracing light take most of its time. That shader work should cost about the same in Vulkan, which the trial must confirm. **Do not promise a large frame rate gain from Vulkan alone.**
2. **Stutter comes from the processor.** The main thread stalls while updating the voxel window (`Voxels.update`), creating chunks (`Chunk`), uploading textures and planning towns (`Town`, called from the main thread). These can be fixed in the current game.
3. **Vulkan can help with** uploads on a separate queue, fewer driver stalls and more control over frame pacing. The trial should measure each of these.
4. **Rust can help with** terrain generation and meshing, which limit loading.

## The port's figures are not comparable

The port's own notes report about 660 fps offscreen. That scene has 49 chunks and no distant land, ray tracing, volumetric fog, bloom, anti-aliasing or particles. The original draws far more. **Do not quote the two side by side.**

Its loading figures are useful. With terrain kernels in Rust, one Java process produced 51 to 59 chunks per second on ecology terrain using four threads. Source: `native/PERFORMANCE.md`.

## Rules for comparisons

- Same seed, place, time, weather, resolution, quality and creatures.
- **Same view distance and distant land.**
- 100% render scale, dynamic resolution off, and above the monitor limit or measured on the graphics card.
- Nothing else running. At least three runs of each version, alternating.
- Report the mean, 1% slowest, 95th and 99th percentile, and the slowest frame.

## Still to measure

| Measurement | Needs |
| --- | --- |
| 95th percentile frame times | A small addition to `Play pace` |
| Processor and graphics card use | Sampling during `pace` |
| Generation, meshing and upload time per chunk | Timers in `World` and `Mesher` |
| Long sessions | One hour of scripted travel |
| Low and Medium above 165 fps | Synchronization off in the driver, or an offscreen test |
| AMD, Intel and weaker NVIDIA cards | Other PCs |

## Repeat it

```bash
W=2560 H=1440 ./measure.sh 0:0 1:0 2:1 3:2
T=200 ./run-test.sh -Dw=2560 -Dh=1440 -Dpreset=2 -Drt=1 -Dfull=true Play pace
```

`-Dfull=true` is essential. Without it, `pace` draws at 20% resolution.

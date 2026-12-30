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

**The town misses the test's own goal of 90 fps** on this PC at these settings.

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
| 95th and 99th percentile frame times | A small addition to `Play pace` |
| Processor and graphics card use, memory, video memory | Sampling during `pace` |
| Generation, meshing and upload time per chunk | Timers in `World` and `Mesher` |
| Startup time, cold and warm | `hp.Main --check` with an empty and a filled cache |
| Long sessions | One hour of scripted travel |
| Low and Medium above 165 fps | Synchronization off in the driver, or an offscreen test |
| AMD, Intel and weaker NVIDIA cards | Other PCs |

## Repeat it

```bash
W=2560 H=1440 ./measure.sh 0:0 1:0 2:1 3:2
T=200 ./run-test.sh -Dw=2560 -Dh=1440 -Dpreset=2 -Drt=1 -Dfull=true Play pace
```

`-Dfull=true` is essential. Without it, `pace` draws at 20% resolution.

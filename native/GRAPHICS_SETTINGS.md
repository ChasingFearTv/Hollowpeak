# CP25 native graphics controls (source candidate)

Launch `native\Play.cmd` after building the release executable. The existing world launcher now has render distance, vertical FOV, window resolution, shadow resolution/off, volumetric clouds, grass distance, and existing frame pacing controls. Selections made in the launcher are stored in `%LOCALAPPDATA%\Hollowpeak\native-graphics.json`. Invalid preferences are ignored. Runtime hotkeys are session-only; use the launcher to persist preferences. Existing worlds use the same save paths and terrain modes.

| Control | Behavior |
|---|---|
| F5 / F6 | Decrease / increase chunk radius (2..5; each chunk is 32 blocks) |
| F7 | Toggle sun-shadow rendering and shadow sampling |
| F8 | Toggle volumetric-cloud compute, sky composition and cloud shadows |
| F9 | Cycle grass draw distance: Off, Low, Normal, High |
| [ / ] | Decrease / increase vertical FOV by 5 degrees (50..110) |
| F11 | Toggle borderless fullscreen |
| F10 | Existing audio toggle (Survival) |

Current settings appear in the window title and console. Resolution, shadow-map size and frame pacing are chosen in the launcher (restart to change them). Toggling shadows/clouds disables the relevant work but does not release their existing textures. Material quality selection and the upstream shared-material pipeline are **not** implemented in CP25. The initial default matches CP24: radius 3, FOV 68, 1280x720 window, 2048 sun depth, clouds on, grass 119 blocks, uncapped. Existing fixed-view benchmarks remain 2560x1440 and uncapped unless the benchmark mode itself changes in future. Explicit radius/FOV/feature flags change the workload; report them with results.

## Radius and memory

| Radius | Maximum resident chunk count | Raw cell/density arrays only |
|---|---:|---:|
| 2 | 25 | 37.5 MiB |
| 3 | 49 | 73.5 MiB |
| 4 | 81 | 121.5 MiB |
| 5 | 121 | 181.5 MiB |

The worker remains single-flight with a fixed 100-entry Java cache and 2 GiB heap limit. This is **not** a far-terrain LOD renderer. Radius 5 is experimental and may increase startup, traversal time, RAM and VRAM substantially. Fog is scaled with radius for opaque terrain, foliage, furniture and actors; far clipping scales too. Water and shadow range retain their existing presentation rules. Lowering radius immediately evicts out-of-range CPU chunks, GPU batches and dirty keys on the next pump, even if a request is outstanding. Edits remain in the journal and are replayed when reloaded. The pending packet is drained and accepted only if still in range and not stale. Do not expand the radius cap before measuring dense worlds and completing a proper memory/streaming/LOD budget.

## Direct CLI (PowerShell from repo root)

```
.\native\target\release\hollowpeak.exe --seed=1337 --survival --render-distance=4 --fov=75 --resolution=1920x1080 --shadow-size=2048 --grass=normal --fps=144
.\native\target\release\hollowpeak.exe --bench --traverse --mute --render-distance=2 --no-clouds --no-shadows --grass=off
```

The second command intentionally measures reduced quality; never compare it as an equivalent-quality performance gain. `--profile` writes `native/target/runtime-profile.txt`. Benchmark/profile output includes raw resident CPU array capacity and allocated terrain GPU mesh-buffer capacity; these are **not** whole-process RAM or VRAM totals. Benchmark traversal length depends on radius to ensure the edited chunk actually leaves residency.

## Qualification

Run the CP25 package `VALIDATE.cmd` (or `-Benchmark`) on Windows. Check F5/F6 while moving and editing, including a shrink while a packet is outstanding; check F7/F8 then re-enable and inspect cloud history/shadows; check F9 foliage, brackets, F11, launcher reopening and resolution/FPS settings. Use disposable worlds first. Existing save format and worker protocol are unchanged by CP25; prior extended saves must not be downgraded. CP25 introduces no new dependencies. Rust/WGSL, Windows UI and real Vulkan runtime were not executed in the browser environment.


CP33 adds restart-time terrain texture Full/Half/Quarter and anisotropy 1/2/4/8/16; see TERRAIN_GRAPHICS.md. Defaults Full/1.

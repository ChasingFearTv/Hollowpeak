# CP47 performance findings, 2026-12-29

**World loading is the bottleneck, not drawing.** In CP47, one Java thread built one chunk at a time. [Parallel loading](#parallel-loading) has since made loading about twice as fast. All other sections describe CP47.

Measured on a Ryzen 9 7950X3D, RTX 4070 Ti (driver 621.01), 31 GB RAM, Windows 11, JDK 25, at 2560x1440. The game was the original CP47 executable, `--bench --traverse --mute`, seed 5, three runs. No engine code was changed. Stage timings used temporary programs that call the real worker classes. They are not in the repository.

## Drawing

| Scene (radius 3 unless noted) | Frame rate |
| --- | --- |
| Built-in benchmark | 165 FPS, **capped by the 165 Hz monitor** |
| Same scene, drawn offscreen with no cap | about 660 FPS (1.52 ms) |
| Without shadows | 911 FPS |
| Without grass | 857 FPS |
| Without clouds | 741 FPS |
| Without all three | 1,794 FPS |
| Radius 5 | 562 FPS |

- The built-in benchmark requests uncapped output but does not get it here. **Do not use its FPS figure to compare builds on this PC.** It needs an offscreen or GPU-timed mode.
- Shadows are the largest single drawing cost, at about 0.4 ms. Preparing a frame takes about 0.3 ms of CPU time.
- This is one still view on a fast graphics card. Weaker cards, water, crowds and combat were not measured.

## World loading

| Measurement | Result |
| --- | --- |
| First 49 chunks | 2.6 s |
| Start to first frame | 5.3 to 5.6 s |
| Generate one chunk, warmed up | 5.4 ms median, 7.6 ms mean |
| Mesh one chunk | 8.4 ms median, 8.6 ms mean |
| Resolve and pack one chunk | 0.6 ms |
| Upload one chunk to the GPU | 0.35 ms |
| New row of 7 chunks while travelling | 72 to 129 ms median, up to 620 ms |
| New row of 11 chunks (radius 5) | 188 ms median, up to 744 ms |

- **Normal travel keeps up on this PC.** Sprinting covers a 32-block chunk in about 4 s, and the slowest new row took under 1 s. The cost shows at startup, during rare stalls, and as a limit on view distance. A slower CPU has less margin.
- **Meshing costs as much as terrain generation.** Porting only generation to Rust removes about half of the work.
- **A few chunks cause most of the long stalls.** In two of three walks, about 1% of chunks used 18% and 24% of generation time. Stack samples point to planning towns, dungeons and other structures (`Town`, `Houses`, `Blueprint`, `Deepwell`, `Craters`), not to terrain or rivers.
- Requests are handled one at a time, so a block edit made during a long stall must wait for it. This follows from the code and was not timed directly.
- Garbage collection was minor: 117 ms in total, with a worst pause of 8 ms.

## Would more workers help?

Separate Java processes, all doing identical work. Two repeats agreed within 2%.

| Workers | Chunks per second | Speedup |
| --- | --- | --- |
| 1 | 59 | 1.0x |
| 2 | 104 | 1.8x |
| 4 | 167 | 2.8x |
| 8 | 185 | 3.1x |

Four is the sensible limit here. A process used about 920 MB in the game, so use threads inside one worker rather than more processes. Thread scaling is measured below.

## Parallel loading

Measured the same day on the same PC, old and new versions alternating. See [PARALLEL_LOADING.md](PARALLEL_LOADING.md) for how it works.

**In the game** (`--bench --traverse --mute`, seed 5, two runs each):

| Measurement | Before | After |
| --- | --- | --- |
| First 49 chunks | 2.5 to 2.6 s | 1.5 s |
| Start to first frame | 5.6 to 5.7 s | 4.6 s |
| Travel and return | 1.72 to 1.74 s | 0.66 to 0.68 s |
| First 121 chunks (radius 5) | 4.6 s | 2.3 s |
| Travel and return (radius 5) | 4.6 to 4.7 s | 2.1 s |
| Slowest 1% of frames while travelling | 157 to 158 FPS | 149 to 151 FPS |
| Same, radius 5 | 142 to 157 FPS | 148 to 151 FPS |
| Worker memory | 0.9 GB | 1.3 GB |
| Worker memory (radius 5) | 1.05 GB | 1.9 GB |

**Placing blocks while flying at 128 m/s into new terrain** (seeds 5 and 1337, one 20 s flight each, no drawing). The old version could not keep up at this speed:

| Measurement | Before | After |
| --- | --- | --- |
| Block appears, median | 33 to 39 ms | 29 to 31 ms |
| Block appears, slowest | 121 and 411 ms | 46 ms |
| All 4 affected chunks rebuilt, median | 82 to 88 ms | 39 ms |
| New rows of 7 completed in time | 28 to 35 | 69 to 70 |
| New row complete, median | 158 to 180 ms | 79 ms |

Standing still, a block appears after 29 to 34 ms instead of 22 ms, and all 4 chunks are done after 34 instead of 66 to 72 ms.

**Threads in one worker**, 441 chunks including start-up costs, seed 5, one run each:

| Loading threads | 1 | 2 | 3 | 4 | 5 | 6 | 8 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Chunks per second | 36 | 58 | 75 | 87 | 96 | 102 | 103 |

The slowest single chunk stayed at about 1 s, so towns and dungeons are the next thing to fix. Processors with fewer cores were not tested.

## Ecology terrain

Measured on the same PC after merging `main` at `f389fbf6`. **The new terrain loads slower than the old one.** Travel is still at least twice as fast as in CP47 (1.72 to 1.74 s). The first load is now about as long as in CP47 (2.5 to 2.6 s).

| Measurement | Frontier terrain | Ecology terrain |
| --- | --- | --- |
| 1 loading thread, 441 chunks | 36 chunks/s | 28 to 29 chunks/s |
| 4 loading threads, 441 chunks | 83 to 92 chunks/s | 51 to 59 chunks/s |
| First 49 chunks, in the game | 1.5 s | 2.0 and 2.8 s |
| Travel and return, in the game | 0.66 to 0.68 s | 0.68 to 0.87 s |

The first two rows switch only `-Dhp.generation` in one build. The game rows compare with the build before the merge. Game rows are two runs per build, and the first load varied widely.

- **Main cause:** ecology changed surface materials, soil layers, plants and trees. The Rust kernels for these implement the older rules, so ecology runs the original Java. In a profile, the ground loop and its per-column density calls made up about two thirds of the extra samples.
- **Not the cause:** garbage collection paused for 0.16 s in total. A 4 GB heap gave 65 chunks/s in a single run.
- **Fix:** port `Ecology.surface`, `snow` and `layer` to `ground_chunk`, then the plants.

## View distance

Radius 5 is the current maximum. Chunk meshes reserve about 4.5 MB of video memory each (222 MB for 49). At that rate, radius 16 would need about 4.9 GB for meshes and roughly 20 s to load. **A long view distance needs simplified distant terrain as well as faster loading.**

## Recommended order

1. Done: load chunks in parallel and let block edits skip the queue.
2. Plan towns and dungeons ahead of time, away from the thread that delivers chunks.
3. Port the ecology ground materials, then plants, to Rust.
4. Port meshing together with generation, not after it.
5. Add simplified distant terrain, then raise the view distance.
6. Fix the capped benchmark before any drawing work.

# Parallel chunk loading

The Java worker builds several chunks at once, and chunks the player changed never wait for new terrain. Terrain and meshes are unchanged.

## How it works

- **Lanes.** A lane is one thread with its own `Gen`, `Mesher` and buffers ([Live.java](Live.java)). `stream.rs` picks half the processor's threads minus one, from 1 to 4, for loading. **One more lane only rebuilds edited chunks.**
- **Wire format HPL9.** This is HPL8 with a request number in front of every request and reply. Replies arrive in any order. Nothing in the chunk or mesh data changed.
- **Shared chunks are read-only.** The worker keeps the last 196 generated chunks, each generated once. A request with edits works on private copies, so edits cannot leak into another lane.
- **Rivers.** Tracing a river used to lock the cache of all rivers. `DrainageCache.once` now makes other lanes wait only for the same river.
- **Edits during a build.** The chunk is requested again at once and the outdated reply is dropped by its number.
- **Main thread.** Finished chunks are published until 2 ms are spent in a frame, and always at least one.

Rules for changing this: never write to a chunk from `Chunks`, never share a `Gen` or `Mesher` between lanes, and keep static fields in worker classes constant after startup.

## Checks

- `compare_worker.ps1` compares one lane with the original Java, byte for byte.
- `live_lanes_build_identical_chunks` compares eight lanes with one, with and without overlapping edits.
- `headless_residency_edit_and_inflight_shrink` covers eviction, radius changes and closing a world while chunks are being built.

## Limits

- **Planning a town or dungeon still takes up to about 1 s.** It now holds up one lane, plus any lane that needs the same structure. The first chunk of a world also still takes about 1 s.
- **The worker uses more memory.** See [PERFORMANCE.md](PERFORMANCE.md#parallel-loading). Its heap limit is still 2 GB.
- Before the merge with `main`, town and structure plans were never discarded, and memory in use grew from 0.7 to 0.95 GB over a 14 km flight. `main` now drops old plans (`Gen.Shared.remember`). The flight has not been repeated since.
- With nothing loading, an edited chunk appears slightly later than before (about 30 instead of 22 ms), because all affected chunks are rebuilt together. The whole edit finishes sooner.

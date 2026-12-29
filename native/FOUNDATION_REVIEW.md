# Foundation review — CP14

Goal: a complete, native Rust/Vulkan Hollowpeak that is beautiful, smooth, maintainable, moddable and extensible. Java remains the independent canonical gameplay/visual reference during migration. This is not a general-purpose game engine and there is no promise of zero technical debt or future compatibility without qualification.

| Risk | Current reality | Required next action |
|---|---|---|
| Critical: hybrid generation | Java process owns remaining world generation and face/material/feature emission; native kernels alone do not replace it | Port coherent complete stages and compare full chunk/mesh outputs; only remove worker after qualified native equivalent |
| Critical: parity | Many gameplay, animation, menu, lighting, distant terrain, and content systems incomplete | Finish integrated original gameplay and visual flows on actual Windows hardware |
| High: simulation/render coupling | CP13 removes actor/hero timing from Gpu; CP14 removes Creative/Survival and introduces FrameView; Stream still uploads directly to Gpu, gameplay and host event dispatch remain coupled, actor catalog construction still part of loading renderer packs | Next finish gameplay flows, then separate streaming CPU completion from renderer uploads and narrow host event dispatch where justified. Do not introduce speculative ECS or network abstraction |
| High: persistence stalls | Durable synchronous write/flush and full append history, no compaction | Profile stalls. Implement bounded durable transactions with actual barrier acknowledgements and safe replay/compaction; never acknowledge enqueue as durability |
| High: asset pipeline | CP13 validates actor packs and streams mesh upload; CP14 validates UI/material headers and cumulative furniture geometry bounds; lazy equipment decode/upload still on render path, no aggregate GPU/CPU budget | Separate offline asset identity/material/cooking, then budgeted async staging and upload with lifetime tests. See ASSET_PIPELINE.md |
| High: frame pacing | CP12 fixed step/interpolation and CPU profiling unqualified; actual GPU timing and device/surface loss recovery incomplete | Validate CP12–14 interactively and benchmark CPU/GPU at matched quality, add GPU timestamp instrumentation, capture p99/p99.9/max and memory |
| High: entity scale | Existing simulation limit 32; pairwise collision and simplistic AI | Do not increase until representative scenes show cost. Plan stable entity IDs, spatial partition and behavior parity as gameplay demands |
| High: streaming concurrency | Single Java worker and in-flight request; bounded residency/watchdog | Profile queue/generation stalls and define safe cancellation, backpressure and ownership before increasing concurrency |
| Medium: mod and future platforms | No complete mod SDK/PBR/RT vendor integration/OpenXR/mobile | Complete core game first; keep data/behavior, renderer and host seams explicit. Optional WASM capabilities, alternate lighting, RT and upscaling/FG/Reflex must use supported SDKs, no PC compromises for mobile |

## Performance acceptance

Never compare the earlier ~426 FPS native prototype against the ~81 FPS Java result as an equivalent speedup. Render resolution, actual geometry/visibility range, visual quality, light/weather, gameplay load, hardware, presentation mode and capture path must match. Record frame-time distribution, startup, stream traversal, durability stalls, CPU working set (including Java worker until eliminated), VRAM and generated versus native-rendered frames separately. CP13 reduces draw-call count analytically when mesh+LOD groups contain multiple creatures and removes an entire-file CPU staging allocation, but no actual FPS/RAM improvement is measured. Full preflight adds startup scan work; measure the tradeoff. Do not silently disable checks to obtain a better benchmark.

## Stop and integration gates

CP08 remains latest owner-compiled regression pass (44/44, strict Clippy blocked before GPU). CP09–14 are source candidates. Validate CP14 before more migrations. Fix real compile, pack, regression or Clippy errors. Do not use non-disposable worlds until save and interactive acceptance succeeds. Keep cumulative source and exact evidence; use local Git checkpoints on experimental/renderer-optimization. No push/merge without permission.

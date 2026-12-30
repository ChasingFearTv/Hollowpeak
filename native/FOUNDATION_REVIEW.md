# Hollowpeak CP29 — native mesh output and furniture placement

Published baseline CP26 `9a4b3bcf5dca4f5e7df10f5e663d20dbdf626b71` remains the latest owner-qualified checkpoint. CP27–29 are cumulative source candidates; no new Windows feedback supplied. CP29 ports the transitional `Live.resolve` final material remapping, smooth-ground material selection, water depth (48-cell cap), leaf layer remapping and `Live.instances` furniture placement/orientation/lift/light output to pure Rust (`mesh_output.rs`). Both are called by the Java bridge via checked FFM extents; no copied nine-chunk voxel arrays and no retained Java pointers. The instance buffer is reusable, grows to the exact required count, and retries instead of truncating. Canonical tables are built from the original Java registrations after furniture registration and material loading. Only the currently exported furniture model IDs are affected; this is not a full furniture renderer or shared PBR integration. The original Java routines remain independent comparison oracles; verification returns original outputs after exact word comparisons. HPL8 wire format, original Java source under src/, assets, saves, dynamic-structure direction and dependencies unchanged.

Local validation: CP28 manifest verified, 12 extracted Java oracle scripts executed successfully (11 existing + new synthetic output fixture: 2 vertices, 1 leaf, 3 ordered instances, all 16 facing patterns). FFI descriptor argument counts and pointer/scalar types checked statically. Three standalone Rust tests and a real-table Java/Rust integration check (4,800 packed vertices, 144 leaf cards, >1,024 furniture instances, reuse/empty output) are added to the cumulative Windows gate, not executed here. No Rust/Cargo, JDK25, Windows PowerShell, full assets or GPU available. No measured performance improvement or full Java independence claimed. This removes two remaining Java-side postprocessing algorithms, not Java orchestration or all non-cube face emission.

Apply/validate CP29 before another broad source pass. Upload `native/target/browser-cp29/feedback.zip`; optional `VALIDATE.cmd -Benchmark` measures traversal. Installer accepts known CP26/27/28 file hashes and refuses unrelated edits. Publish only after successful validation and review. Remaining critical work: complete native world orchestration and remaining mesh emission, original gameplay/visual parity, integrate upstream shared PBR, then profile equivalent workloads. Preserve moving-assembly design in `native/DYNAMIC_STRUCTURES.md`. Do not mistake a kernel port for full runtime migration.

---

# CP28 current update

CP26 remains published/owner-qualified. CP27/28 source-only. Character motion now uses a read-only `MotionScene` seam and shared axis sweep. Static World remains the only production provider. Dynamic player-built structures are a long-term requirement; see DYNAMIC_STRUCTURES.md. Current static address, collision result, save and renderer assumptions are explicit debt for that feature. No rotating or moving assembly implementation or measured speedup. Qualify CP28 before further changes. Original parity and Java independence remain critical.

# Hollowpeak CP27 — gameplay integration and remesh batching

Baseline: published CP26 `9a4b3bcf5dca4f5e7df10f5e663d20dbdf626b71` on `experimental/renderer-optimization`. Owner log confirms publication and remote verification; main untouched. CP26 owner log directly shows 71 ordinary tests, release compilation and byte-identical cubic/smooth comparisons. Successful publishing receipt indicates the gate returned success; full final live/Clippy/GPU logs were not supplied. CP27 is a new source-only candidate; no CP27 Rust compilation or GPU acceptance yet.

## Implemented in CP27
- Original `Harvest.above` support classification (all 256 IDs), cactus-column and supported-object removal plans, shared Creative/Survival path. Native direct-to-inventory rewards and RNG rollback if any reward cannot fit; one existing durable multi-cell record. Preserve hanging props and special plants. Existing native tree-felling path remains separate; loose drops, full support cascade after felling and exact original tool/perk behavior remain open. Above a paired door, use its topmost cell intentionally.
- Seven original Home furniture aliases: three cookstoves use the native furnace, two beds use the existing sleep/respawn path, two mirrors/vanities open appearance settings. Existing storage export remains in use. No claim of complete Home parity, seating, daily rewards, magic, animations or full menus.
- Door safety subset of upstream main 1.0.2: reject a toggle when the proposed collision panel overlaps the player or a living creature, including either half. Unlike upstream, do not slide an occupant aside yet; no unsafe movement or journal mutation on refusal. Original toggle encoding, paired transaction and sounds retained.
- Batch world-edit remesh invalidation by four quadrant bits per touched chunk. Same +/-16-cell halo as prior code, including diagonals and negative coordinates; avoid repeated dirty/residency checks for large trees or cascades. No measured FPS gain yet. Water wake also covers ordinary multi-cell removals; tree felling behavior retained.
- No new dependencies, save formats, worker protocols or original Java/asset changes. CP27 requires published CP26 history; installer refuses unknown file changes, backs up and rolls back ordinary failures. Cumulative source snapshot includes previous reference-only fixtures; only Update.json paths install/publish.

## Validation and continuation
Eleven extracted Java reference suites reproduced under local JDK21, including 256 support classifications. Source-derived Home role fixture covers all 256 IDs (54 Home registrations). Independent Python models verify 16,384 single-cell and 1,000 randomized multi-cell halo comparisons, plus support and role tables. New Rust tests cover support planning, occupied doors, halo union, Home roles and live rewards/reopen/furniture interaction. They require Windows Rust/Cargo and prepared assets. No actual CP27 compilation, strict Clippy, PowerShell or GPU validation in browser.

Extract outside repo, close game/Codex, back up saves. Run APPLY.cmd then VALIDATE.cmd; upload native/target/browser-cp27/feedback.zip. Run PUBLISH.cmd only after success and review; it commits allowlisted files and pushes only the experimental branch with explicit confirmation, never main or force-push. If remote has advanced, coordinate integration; do not overwrite collaborator work. For feature branches use native/Validate.cmd. Use disposable worlds for interactive acceptance. Existing native save downgrade restrictions still apply.


Current priorities: see AI_HANDOFF.md.

---

# CP26 update (current)

The native renderer now has deterministic chunk-level draw ordering, avoids empty terrain binds and suppresses identical furniture instance uploads. Streaming reuses compressed input scratch and reports worker round trip, ready wait and CPU upload/publication separately when profiling. These are source candidates, not measured wins. Water ordering is chunk-level only; exact transparency, GPU timestamp profiling, furniture aggregate memory budgets and shared material integration remain open. The two CPU instance vectors retain capacity intentionally; benchmark memory tradeoffs. The CPU streaming scheduler is now decoupled from Gpu through MeshSink; real headless worker tests can exercise the same pump. The Java worker remains single-flight. Prioritize parity and qualification before changing backends or adding speculative architecture.

# CP25 update (current)

The historical CP14 table below is useful for risks, but its acceptance state is obsolete. Codex validated CP14 and later CP23 (64 ordinary, 23 live, strict Clippy and five Vulkan smokes). CP24/25 are uncompiled source candidates. CP25 removes a hardcoded graphics/streaming radius and repeated frustum passes. The 2..5 radius bound deliberately avoids unbounded dense residency; the current dense chunk representation and one Java worker will not scale to enormous distances without further architecture work. Separate CPU chunk availability from render/LOD residency, use explicit memory and upload budgets and measured scheduling, qualify Java independence and complete gameplay/visual parity before introducing distant LOD or more backends. Preserve crash-safe durability. Profile actual GPU timestamps, render quality and identical workloads. Shadow/cloud off currently retains allocated textures. No measured performance improvement claimed. See GRAPHICS_SETTINGS.md.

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

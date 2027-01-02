# CP47 — integrated engine + gameplay candidate (2026-12-29)

**Read [CURRENT_HANDOFF.md](CURRENT_HANDOFF.md) first.** CP47 integrates ENGINE r003 (CP45/46) and GAMEPLAY r003 (GP01–03), both based on CP44c. CP44c is the last independently confirmed complete Windows automated pass. CP47 local Java/reference/model checks passed; actual Rust, JDK25 FFM, Windows and Vulkan qualification, manual acceptance and matched benchmarks remain pending. The last confirmed remote is CP26 `9a4b3bc`; inspect the actual branch tip and commit evidence rather than assuming a push. Older statuses below are history, not current instructions.


---

# Historical notes (superseded by the current handoff)

## CP44 current status

Water, atmosphere and emissive presentation source candidate. Fast/Detailed/Depth-aware water options; validation generates paint.hp1. CP35 fully qualified, CP41 functional only, CP42–44 pending. See WATER_PRESENTATION.md and AI_HANDOFF.md. Run native/Validate.cmd or package VALIDATE.cmd before publishing.

## CP43 current status

Native river segment emission and ordered river indexing are implemented in source. CP41 passed functional tests but not strict Clippy; CP42 fixes the reported import. CP35 remains the latest fully qualified Windows build. Validate CP43 before publishing. See AI_HANDOFF.md and RIVER_SEGMENTS.md.

## CP42 current status

CP41 passed 115 ordinary/live tests and complete terrain comparisons, but strict Clippy failed on one test-only import; CP42 fixes it and ports waterfall planning. Full CP42 validation pending. CP35 remains latest fully qualified. See AI_HANDOFF.md.

## CP41 current status (supersedes historical CP40 status)

CP40 Windows gate stopped at E0433 in `density_field.rs`; CP41 corrects the type reference and adds a demand-filled bounded native drainage cache. Full CP41 Windows validation is pending. CP35 remains latest fully qualified. See `AI_HANDOFF.md` and `DRAINAGE_PIPELINE.md` for exact evidence, limitations and next steps. Use `native/Validate.cmd` or the package `VALIDATE.cmd`; do not publish until the full gate passes.

# CP40 current status

Latest owner-qualified checkpoint remains CP35 (88 ordinary + 26 live tests, release, strict Clippy and Vulkan gate). CP36–40 are cumulative source candidates; last confirmed remote publication CP26 9a4b3bc. CP40 ports two more river orchestration stages, not complete Java independence.

Implementation: `drainage.rs` is the reusable JVM/GPU-independent priority-flood search, matching Java's signed coordinate tie ordering, mark-on-discovery parent, .04 descent threshold, +11 height cutoff, 420-pop cap and ordered parent reconstruction. Scratch vectors, heap and visited map are reused and bounded by 3,361 discovered points. `drainage_cache.rs` shares a lazy 64-block (1 MiB height payload) LRU between the native flood and native block preparation, keyed by seed/style/frontier, with deterministic recomputation after eviction. `springs.rs` selects the ordered mountain/ordinary source candidates with original climate and hash rules, including break on moisture rejection; Java still decides whether a traced river is long enough and constructs its bends, waterfalls, segments and joins. The generated adapter's Java caches are now synchronized access-order bounded maps (256 height blocks/4 MiB payload, 32,768 edges, 1,024 spring traces, 512 tiles). Variable-size river/edge/tile payloads do not have an exact byte budget. Native and Java height caches can coexist; limits are not a total memory claim. Original src/ and assets are unchanged; no new runtime dependencies, save or HPL8 wire changes. ABI 40 requires a rebuilt bridge. Native drainage and spring selection are limited to native-base opt-in; -Dhp.scalarDrainage=true forces both original stages without disabling CP39 batching. -Dhp.scalarColumns=true also disables them. Default base path continues original search and candidate rules; precomputes the ordered spring list and uses bounded caches. Verification compares exact candidates and edge contents with the original algorithms.

Local evidence: actual original Rivers.next extracted into an independent Java harness plus Python heap model matched 256 cases / 156,413 discoveries / 1,011 ordered steps / 97 closed basins / 65 cap cases. Original Gen.land/Planet/Noise and spring-selection logic produced 960 ordered spring fixtures (1,317 candidates; count histogram 361/197/157/174/71). Original 5,120 base-land rows reproduced. Actual Java bounded-cache check passed 100,000 operations plus eviction recency/capacity checks. Full generated Rivers, extracted changed Kernels methods and DrainageCheck compiled with JDK21 and FFM/game stubs. That is not native Rust execution or JDK25 FFM validation. New standalone Rust search and column-grid (including spring fixtures and height cache eviction) tests, real FFM verification of 120 searches/60 spring squares, and complete-worker scalar-drainage fallback comparison are wired into the Windows gate. No GPU or measured throughput claim. Cache evictions may increase recomputation; eager spring candidate enumeration can do some extra land queries before a successful trace; benchmark realistic traversals. Avoid raising capacities without evidence. Rust/Cargo, JDK25, PowerShell and Vulkan unavailable locally.

Next: APPLY.cmd then VALIDATE.cmd, upload native/target/browser-cp40/feedback.zip; optionally -Benchmark after correctness. Publish only after exact-source gate and explicit approval. Prioritize integrated river segment construction/joins and complete native world producer, remaining feature/mesh orchestration, original gameplay/menus/visuals, parallel streaming, asynchronous durable persistence and matched performance qualification. Keep original parity and save invariants, retain moving player-built structures, high-quality terrain/PBR graphics, modular gameplay and eventual sandboxed modding, optional RT/DLSS/FG, VR and independently optimized mobile. Coordinate shared material work with cousin; no runtime AI; no main merge or force-push. Maintain latest source ZIP plus AI_HANDOFF and PROJECT_START_HERE in ChatGPT Project. Historical sections below are not current qualification claims.

---

# CP39 current status

Latest owner-qualified baseline remains CP35 (88 ordinary + 26 live tests, release, strict Clippy, Vulkan gate). CP36–39 are cumulative source candidates; last confirmed remote publication CP26 9a4b3bc. This pass integrates the padded climate, river shaping and drainage-height stages; it does not yet remove Java orchestration.

Implementation: `column_grid.rs` provides JVM/GPU-independent padded base-land sampling, tile-local ordered river rows, and canonical jittered drainage height blocks. `Kernels.java`, `GridRows.java`, and generated Gen/Rivers adapters in `bridge.ps1` reuse the original Java river discovery/cache ownership and preserve row traversal, dry-column skipping, tile transitions and wrapping integer coordinates. ABI 39 prevents mixed native library and generated adapter versions. CP38 stale imports in islands/river are corrected by using the shared density functions. Existing default original-base path remains unchanged; native-base opt-in uses batching unless `-Dhp.scalarColumns=true` selects the previous scalar candidate. VERIFY compares the candidate with original values and retains the original output. No new runtime dependencies or changes to saves, worker wire format, original Java source, assets or shared material formats.

Cost model: the eligible padded 34x34 stage now uses one base batch plus at most 68 river row batches rather than up to 2,312 scalar native calls; newly populated 64x64 drainage blocks use one call rather than 4,096. These counts exclude river discovery and other land queries. New reusable staging: 129,472 bytes for grid and 2,720 for river row output, plus verification-only drainage scratch. Not a total memory or measured speedup claim. Java still owns river discovery/tracing, cache lifecycle, sites/islands and complete chunk production; native feature/mesh integration and independent producer remain open. See native/COLUMN_PIPELINE.md.

Actual local evidence: GridRowsCheck passed 4,096 padded windows / 4,734,976 column positions / 175,338 row segments including wrapped coordinates and dry masks, preserving original tile-transition order. Extracted original Java drainage oracle reproduced 10 blocks (40,960 float words; five styles, two frontier settings); synthetic ordered tile shape model reproduced 9,248 original Java columns (3,740 wet, 2,404 bank, 3,104 dry, 57 falls, 747 lake). Prior original Java 8 full terrestrial chunks / 4,194,304 block-density pairs and 5,120 base-land rows reproduced. Checked FFM arities 6/6/9 and compiled generated changed Java hooks and direct FFM test against JDK21 stubs. This is not real JDK25 FFM, native Rust compilation, or Vulkan execution. CP39 gate includes new standalone Rust grid/river test, actual ColumnGridCheck, and complete worker comparison with scalar-column fallback. Rust/Cargo, JDK25, PowerShell and GPU are unavailable locally. Do not claim native parity, runtime performance or full Java independence before real qualification.

Next: run APPLY.cmd then VALIDATE.cmd and upload native/target/browser-cp39/feedback.zip. Optional -Benchmark after correctness. Publish only after exact-source gate and explicit approval. Prioritize full integrated native world producer, remaining feature/mesh work, original gameplay and visuals, then bounded parallel streaming, durable asynchronous persistence and matched frame-time profiling. Coordinate shared PBR materials with cousin; preserve high-quality graphics, moving player-built structures, extensive eventual sandboxed modding, optional RT/DLSS/FG and future VR/mobile without PC compromise. No runtime AI. Keep latest ZIP and both handoff/index files in ChatGPT Project. No main merge or force-push. Historical sections below are not current qualification claims.

---

# CP38 current status

Latest owner-qualified checkpoint remains CP35 (88 ordinary + 26 live tests, release, strict Clippy and Vulkan gate). CP36–38 are cumulative source candidates. Last confirmed remote publication CP26 9a4b3bc; later pushes not confirmed. This checkpoint integrates existing native kernels into a complete terrestrial ground-stage producer; it does not yet remove the Java world worker.

Implementation: `density_field.rs` shares compact noise interpolation and density evaluation between native ground production and the island-compatible per-column path. `ground_chunk.rs` takes borrowed prepared column metadata, water flow, holds, chasms and the canonical palette; it fills caller-owned cell/density arrays, biome, tint, map, water/current/foam and globally ordered capped cave-wall indices. It has no JVM/GPU dependency. `Kernels.java` and the generated Gen adapter in `bridge.ps1` choose one native call when the existing floating-island list is empty; otherwise retain the island-compatible path. VERIFY executes the independent original per-column generation and compares all arrays, wall count and order before ore placement. `-Dhp.columnGround=true` forces the diagnostic fallback. ABI 38 rejects mixed Java/native kernel versions. Original Java source and assets untouched. No new runtime dependencies or save/wire/material format changes.

Performance design: replaces 2,049 native boundary calls (one lattice, 1,024 density and 1,024 material calls) with one for the eligible ground stage, not the entire chunk pipeline. Maximum compact lattice 336,960 bytes vs expanded 4,259,840 bytes (~92% smaller for that scratch). Native reusable scratch plus Java column and flow staging (180,224 bytes) and island-fallback buffers can coexist; not total RAM savings. FFM critical-call duration/GC interaction and real throughput need measurement. Native noise arithmetic now wraps coordinate sums as Java does. The compact island path eliminates production material staging copies; verification retains independent buffers. Prepared columns, island union, sites/river orchestration, ores/features and remaining mesh emission still depend on Java coordination. See GROUND_PIPELINE.md for integration boundaries and remaining work.

Local evidence: original Gen/Chunk/Noise extraction ran eight whole terrestrial fixtures (8,192 columns, 4,194,304 cell/density pairs, map, tint, biome, water metadata, ordered cave walls; one fills all 8,192 cave-wall slots). Independent compact-lattice Java model reproduced exact original interpolation and output digests. Prior column, terrain-material, and open-water Java oracles reproduced. FFM method layouts/arity checked; changed Java methods and direct FFM test source compiled against JDK21 stubs, not actual FFM. Rust standalone full-chunk oracle, actual JDK25 FFM test, and four-way worker comparison including forced column fallback are wired into CP38 gate but not executed here. Rust/Cargo, JDK25, PowerShell and GPU unavailable. No measured FPS, visual acceptance or full Java independence claim.

Next: APPLY.cmd then VALIDATE.cmd, upload native/target/browser-cp38/feedback.zip. Optional -Benchmark for measured comparison; publish only after exact-source gate and explicit approval. Prioritize integrated native orchestration, remaining features and mesh emission, original gameplay/menu/visual parity, measured streaming/frame pacing and durable asynchronous persistence. Coordinate shared PBR materials with cousin, preserve high-quality terrain, moving player-built assemblies, extensive eventual sandboxed modding, optional RT/DLSS/FG and future VR/mobile without PC compromise. Read DYNAMIC_STRUCTURES.md and TERRAIN_GRAPHICS.md. No runtime AI; no main merge/force-push. Keep latest ZIP, AI_HANDOFF.md and PROJECT_START_HERE.md in ChatGPT Project. Historical sections below are not current qualification claims.

---

# Hollowpeak CP37 — streaming transport and edit-snapshot integrity

Latest owner-qualified baseline remains CP35 (88 ordinary + 26 live tests, strict Clippy, release and Vulkan gate). CP36 and CP37 are cumulative source candidates. Last confirmed remote receipt CP26 9a4b3bc; do not assume later pushes. This pass deliberately focuses on the native-world integration boundary rather than another individual meshing kernel.

Implementation: `chunk_wire.rs` owns HPL8 handshake, packet validation, mesh assembly and edit-snapshot encoding. `java_worker.rs` owns child process, pipe thread, bounded one-slot request and response channels, deadlines, shutdown and buffer recycling. `stream.rs` owns residency, priority, stale-response rejection, journal and GPU-independent MeshSink publication. No new runtime dependency, no wire/save/asset format change, no extra worker or speculative trait hierarchy. Existing single-flight scheduling and production terrain selection remain unchanged. Request preflight validates index bounds and checked neighborhood coordinates; removes repeated neighborhood map lookups. Existing shallow/deep validation retained. The extra index preflight is a cost; benchmark rather than assuming a gain.

Worker cache correctness: Live now generates all nine pristine chunks before applying the full request's temporary edits, restores original cell and density words in reverse order in a finally block, and reuses the neighborhood array. An omitted edit cannot leak from a prior cached request. Duplicate indices preserve last-write semantics. Retained undo storage <=144 KiB (nine slots * 4096 words); transient maximum 18 MiB if every cell in every slot is edited. Restoring adds work on edited chunks; no performance gain claimed. No original src/ Java or assets modified. Complete worker comparison now includes an edited center followed by an empty snapshot of the same center and verifies first/third packet SHA256 for each original/verify/production worker, as well as cross-worker whole-stream equality. Real Windows check pending.

Local evidence: JDK21 compiled and ran actual EditRequest.java and EditRequestCheck.java: 200 parser requests, 454966 edits, 203 malformed cases, plus 240 overlay snapshots with 271680 writes, exact cell/density restoration. CP36 original Java water emission 12 fixtures reproduced. CP36 ZIP CRC and all 1096 manifest hashes verified. Rust/Cargo, JDK25 FFM, PowerShell and Vulkan unavailable here. New Rust codec tests and full live snapshot restoration require Windows. No native Java independence, performance gain, or new gameplay claim.

Next: APPLY.cmd then VALIDATE.cmd (optional -Benchmark), upload native/target/browser-cp37/feedback.zip. Publish only after successful exact-source gate and explicit approval. Prioritize integrated native generation/meshing producer (not another series of isolated ports), original gameplay/menus/graphics parity, measured frame pacing and durable asynchronous persistence. Keep shared PBR materials coordinated with cousin. Preserve dynamic assemblies, high-quality PBR terrain, modular sandboxed modding, optional RT/DLSS/FG and future VR/mobile without PC compromise. No runtime AI. Do not merge main or force-push. Keep latest ZIP, AI_HANDOFF.md and PROJECT_START_HERE.md in ChatGPT Project; new chat resumes exact source. Historical sections below are historical, not current qualification claims.

---

# CP36 current status

Current owner-qualified baseline: CP35, supplied Windows feedback 20261230-010932: 88 ordinary + 26 live tests, release build, strict Clippy, all gate checks including cubic/smooth/native-base complete chunk comparisons and Vulkan smokes passed. Quarter terrain mip payload 36,787,364 bytes vs full 588,600,484 bytes; requested/effective anisotropy 16. These are texture payloads, not total VRAM or FPS. Manual gameplay and equivalent-workload performance remain open. Last confirmed remote receipt remains CP26 9a4b3bc; newer publication is not confirmed. CP36 is a source-only candidate.

Implemented: `water_emit.rs` batches the original Mesher.surface packed vertices, coordinates, normals, UV/current, foam and eight-voxel light averaging after CP34's water preparation. Fixed caller-owned slots, no retained native pointers, preserve original order relative to all other geometry. The adapter appends the same quad indices and restores the final raw ls/lw/lc values. Verification compares packed words, float coordinates, indices and raw light state against originalSurface, and independent complete worker comparisons remain mandatory. The original Java files under src/ remain untouched. Adds 232 KiB scratch per mesher; extra staging copies and native batch may or may not improve measured performance. No changes to assets, shared materials, saves, wire format or runtime dependencies. Cave water, lava, waterfalls and other non-cube emission remain Java; no full native mesher or Java independence claim.

Local evidence: extracted original Mesher.lightAt and surface tail with unchanged MeshWriter, 12 reference digests reproduced under JDK21. Independent Python model matched 9,831 wet quads, 39,324 vertices, 540,705 packed/coordinate/light words. Java FFM check source syntax compiled against a stub only. New Rust standalone oracle and real JDK25 FFM test are wired into CP36 gate, not executed here. No Rust/Cargo, JDK25 FFM, Windows PowerShell or GPU validation in this environment. No measured speedup.

Next: APPLY.cmd then VALIDATE.cmd; upload native/target/browser-cp36/feedback.zip; optional -Benchmark. Publish only after exact-source gate and explicit approval. Prioritize integrated native world orchestration and remaining non-cube emission, full gameplay/menus/graphics parity, bounded parallel streaming, durable asynchronous persistence and matched CPU/GPU profiling. Do not mistake individual kernel ports for full migration. Keep shared materials coordinated with cousin; preserve PBR terrain, movable assemblies, modular sandboxed modding, optional advanced lighting/RT/DLSS/FG, future VR/mobile without PC compromise. No runtime AI. No main merge or force-push. Read native/DYNAMIC_STRUCTURES.md and TERRAIN_GRAPHICS.md. Keep latest ZIP, AI_HANDOFF.md and PROJECT_START_HERE.md in ChatGPT Project; new chat reads them and resumes exact source.

---

# CP35 candidate

Run `native/Validate.cmd` on the experimental branch or native feature branch. CP35 ports final daylight/deep mesh split and compaction and preserves daylight-only sun-shadow submission. CP29 is the latest owner-qualified build; CP30–35 require validation. Read AI_HANDOFF.md for the current state; earlier sections below are historical.

# CP34 candidate

Run `native/Validate.cmd` on the experimental branch or native feature branch. CP34 adds batched native water surface preparation. CP29 remains the latest supplied owner-qualified build; CP30–34 require validation. See AI_HANDOFF.md.

# CP32 candidate

Run `native/Validate.cmd` on the experimental branch or native feature branch. CP32 adds native mesh details and lighting scratch reuse. Latest supplied owner qualification remains CP29; CP30–32 require validation. See AI_HANDOFF.md.

# Hollowpeak native development — CP31

**Experimental, not a release or replacement for the Java game yet.** Rust + Vulkan through wgpu is the intended permanent runtime. The current client still requires Java for remaining generation/meshing and offline asset preparation.

## Get started (Windows)

1. Clone the experimental branch with Git LFS enabled after the owner publishes it. Do not use GitHub Download ZIP for the complete assets. Obtain permission to access the repository and LFS data.

   ```powershell
   git lfs install
   git clone --branch experimental/renderer-optimization https://github.com/ChasingFearTv/Hollowpeak.git Hollowpeak-Native
   cd Hollowpeak-Native
   git lfs pull
   ```
2. Install JDK 25, current stable Rust/Cargo with the MSVC toolchain, Windows C++ build tools and a Vulkan-capable driver. The original Java build dependencies in `lib/` must also be present; follow the original build instructions if missing. Keep original art and prepared packs separate.
3. From the repository root run `native\Validate.cmd -FullPrepare` for a fresh checkout; subsequent source-only changes can use `native\Validate.cmd`. Use `-FullPrepare` again when original assets or exporters change. `-Benchmark` adds traversal tests. The gate uses disposable worlds, not your saves.
4. Launch `native\Play.cmd`. Use `-Profile` to collect CPU and streaming timing. See [graphics controls](GRAPHICS_SETTINGS.md).

The validation gate targets Windows PowerShell 5.1; CP29 passed on the owner PC, CP30/31 remain unqualified. Logs: `native/target/browser-cp29/feedback.zip`. Generated builds, packs, logs and saves are ignored; never commit them.

## Read next

- [Team workflow](TEAM_WORKFLOW.md): branches, asset coordination and publication.
- [Current handoff](HANDOFF.md): source-of-truth progress and evidence.
- [Parity inventory](PARITY.md): original game coverage and gaps.
- [Foundation review](FOUNDATION_REVIEW.md): technical debt and risks.
- [Asset pipeline](ASSET_PIPELINE.md): model and material contracts.
- [Codex continuation](CODEX_NEXT.md): next implementation priorities.

CP26 was published; CP29 passed 106 ordinary/live tests and its complete gate. CP31 requires real compilation and GPU/audio validation. Do not use old executables on extended native saves. Back up saves and use disposable worlds for acceptance. No measured CP31 performance gain or full parity claim.

Dynamic construction direction: see `DYNAMIC_STRUCTURES.md`. CP28 adds a character-motion query seam, not a rigid-body solver.

CP31 moves final material/depth and furniture instance output into Rust; the worker remains Java-hosted.


Current source candidate CP33; native/Validate.cmd runs cumulative gate. Terrain texture quality settings documented in TERRAIN_GRAPHICS.md.

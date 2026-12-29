# Hollowpeak CP26 — collaboration and rendering/streaming foundation

**Source candidate, not a release.** Baseline: Codex CP23 `219d2e1d2a7bc9512d70f994b2205c47c73e3ef5`, branch `experimental/renderer-optimization`, plus recovered CP24 clouds and CP25 graphics/CP25.1 workflow. Full original assets, LFS data, JDK25, Rust and prepared binaries are not included. Preserve the owner's real checkout. The source snapshot includes reference-only fixtures restored from CP14; the installer only copies `Update.json` paths. The original Java engine and original assets remain unchanged. No new dependencies, save formats, worker protocol or generation defaults.

## CP26 implementation

- Bounded stable near-to-far terrain draw ordering, reverse chunk-level water order, empty terrain/shadow batch bind suppression. Water still uses existing depth semantics; no exact per-triangle transparency claim. Compare GPU timings and screenshots on real hardware.
- Furniture instance lists staged and compared before GPU upload; unchanged exact LOD assignments do not transfer again. Two reusable CPU vectors retain capacity; measure the memory tradeoff.
- Reusable compressed chunk receive buffer (up to existing 4 MiB packet cap); safe direct run-length decoding initializes dense arrays from runs instead of zero-filling and overwriting 1.5 MiB per chunk. Decoded arrays remain independently owned.
- CPU streaming scheduler no longer depends directly on Gpu: statically dispatched MeshSink, shared radius predicate, headless real-worker test for 25-chunk residency, in-flight shrink and edit/remesh. Existing single-flight worker, stale-response checks and durable edit ordering retained.
- Opt-in streaming metrics: worker round-trip (generation + pipe + decode), ready-packet wait, CPU upload/publication, accepted/discarded packets. Not GPU timestamps. Use `native/Play.cmd -Profile` or benchmark mode.
- Stable in-repository `native/Validate.cmd`, Windows PowerShell 5.1 comparison harness, independent complete chunk output comparisons in both cubic and smooth modes, strict gate retained. Native feature branches descended from CP23 may validate; publication wrapper still only allows experimental branch.
- Contributor entry point `native/README.md`, `native/TEAM_WORKFLOW.md`, current handoff and parity docs; original main 1.0.2 integration remains pending.

## Install, validate, publish

Extract outside the repository, close game/Codex and back up saves. Run APPLY.cmd, VALIDATE.cmd, then PUBLISH.cmd only after validation and owner approval. APPLY accepts known CP23/24/25 source hashes, preflights all paths, backs up and rolls back ordinary errors. Unknown edits are refused. VALIDATE checks exact package files, branch, base history, clean index and no unrelated edits; logs `native/target/browser-cp26/feedback.zip`. `-FullPrepare` regenerates packs, `-Benchmark` adds traversal measurements. PUBLISH checks receipt, branch, expected origin and hashes, prompts for PUBLISH, stages explicit allowlisted source paths, commits locally and pushes only `experimental/renderer-optimization` without force or merge. Existing local commits will also be published. If validation fails or branch diverges, do not bypass it. Upload feedback.zip. No GitHub mutation has been performed here.

After publishing, contributors clone the experimental branch with Git LFS and read native/README.md. Work on separate feature branches and coordinate integration. Do not open a ready-to-merge PR to main: upstream may auto-merge/publish. Keep main playable and record new upstream changes for migration.

## Evidence and limits

Latest owner-qualified build remains CP23: 64 ordinary + 23 live tests, strict Clippy, five Vulkan smokes; default/native-base fixed view 375.9/397.3 FPS at 1440p, 1% low 266.2/281.0. Different/incomplete workloads, not full-game speedup. CP24–26 Windows compilation, Clippy, actual PowerShell execution, GPU and manual gameplay remain pending. CP26 local checks are independent Java extracted reference suites and Python behavioral models/static checks; see LOCAL_VALIDATION.txt in package. No measured CP26 speedup or full parity claim.

## Next priorities

Read native/HANDOFF.md, PARITY.md, FOUNDATION_REVIEW.md, ASSET_PIPELINE.md, GRAPHICS_SETTINGS.md, TEAM_WORKFLOW.md and CODEX_NEXT.md. Qualify CP26 first. Complete Java-owned world orchestration and non-cube meshing, original gameplay/UI/graphics, upstream shared prop materials and door changes. Keep native-base opt-in and ordinary save generation stable. Profile and resolve real streaming, persistence, memory and GPU bottlenecks; implement safe asynchronous durability and scalable LODs as evidence warrants. Keep Rust/Vulkan through wgpu, no needless OpenGL fallback. Later: shared PBR/asset tooling, extensive WASM/WIT modding, optional RT/upscaling/FG, OpenXR and independent mobile. No runtime AI. Preserve original art, stable identifiers, compatibility and durable Git/AI handoffs.

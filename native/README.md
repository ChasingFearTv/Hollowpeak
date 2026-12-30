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

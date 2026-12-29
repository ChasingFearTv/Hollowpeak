# Hollowpeak native development — CP26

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

The validation gate is Windows PowerShell 5.1 compatible in source; actual CP26 Windows execution remains pending. Logs: `native/target/browser-cp26/feedback.zip`. Generated builds, packs, logs and saves are ignored; never commit them.

## Read next

- [Team workflow](TEAM_WORKFLOW.md): branches, asset coordination and publication.
- [Current handoff](HANDOFF.md): source-of-truth progress and evidence.
- [Parity inventory](PARITY.md): original game coverage and gaps.
- [Foundation review](FOUNDATION_REVIEW.md): technical debt and risks.
- [Asset pipeline](ASSET_PIPELINE.md): model and material contracts.
- [Codex continuation](CODEX_NEXT.md): next implementation priorities.

CP23 is the last owner-qualified checkpoint. CP24–26 require real compilation and GPU validation. Do not use old executables on extended native saves. Back up saves and use disposable worlds for acceptance. No measured CP26 performance gain or full parity claim.

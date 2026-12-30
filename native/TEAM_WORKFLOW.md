# CP47 — integrated engine + gameplay candidate (2026-12-29)

**Read [CURRENT_HANDOFF.md](CURRENT_HANDOFF.md) first.** CP47 integrates ENGINE r003 (CP45/46) and GAMEPLAY r003 (GP01–03), both based on CP44c. CP44c is the last independently confirmed complete Windows automated pass. CP47 local Java/reference/model checks passed; actual Rust, JDK25 FFM, Windows and Vulkan qualification, manual acceptance and matched benchmarks remain pending. The last confirmed remote is CP26 `9a4b3bc`; inspect the actual branch tip and commit evidence rather than assuming a push. Older statuses below are history, not current instructions.


---

# Historical notes (superseded by the current handoff)

# CP35 collaboration update

Validate CP35 before publishing. The cumulative installer checks all changed source paths against their exact accepted predecessor hashes and refuses unknown collaborator changes. `PUBLISH.cmd` requires exact-source validation and explicit confirmation; no push to main, force-push or automatic PR. Coordinate shared materials with cousin and avoid overwriting their source. Read AI_HANDOFF.md.

# CP32

Coordinate shared materials with the collaborator. CP32 source candidate is cumulative; validate before publishing. Use `native/Validate.cmd` for feature branches.

# CP31 collaboration update

CP29 passed its owner gate; CP30/31 await validation. CP26 is the last confirmed remote receipt. Coordinate shared materials with the asset contributor; do not implement a competing registry. CP31 adds Git identity preflight before staging. See AI_HANDOFF.md.

# CP29 collaboration update

CP26 is published. CP27 and CP29 are source candidates. Validate before publishing. See DYNAMIC_STRUCTURES.md for future movable player-built structures.

# CP27 current collaboration note

CP26 is published at `9a4b3bc`. Coordinate new native feature branches from the remote experimental tip; CP27 installer requires CP26 ancestry and refuses unknown changes. Do not overwrite or force-push collaborator work. See AI_HANDOFF.md.

# Team workflow — experimental native engine

The original `main` remains the playable reference. The native migration lives on `experimental/renderer-optimization`. The owner may publish that branch after validation; no automatic merge, force-push, release or ready-to-merge PR. Upstream main 1.0.2 has automated workflows that may merge/publish eligible PRs; keep any integration PR draft until explicitly approved.

## Work in parallel

- Engine owner: native parity, profiling, integration and validated checkpoints.
- Asset/game contributors: continue original gameplay or asset improvements on their own feature branches. Coordinate stable model IDs, dimensions, pivots, UVs, skeletons, animations and collision. Prefer shared PBR materials with unique details where necessary. Record new Java gameplay changes in the parity inventory so they can be ported.
- Native contributors: branch from the published experimental tip, e.g. `git switch -c feature/native-furniture`. Do not modify the shared experimental branch directly without coordination. The validation gate requires the experimental branch or a feature branch rooted in the native checkpoint; see note below. Review changes before merging back into experimental. Do not merge to main yet.

## Build and test

See README.md. On feature branches, use the same validation script; it refuses main and detached HEAD. Validate on the actual PC with prepared packs. Compare equivalent graphics and workloads, include native FPS, 1% lows and frame-time tails. Preserve exact generation/save compatibility; keep experimental native-base off for ordinary worlds. `Play.cmd -Profile` reports CPU frame, worker, ready wait, upload and durability timings (not GPU timestamps). Record limitations and manual checks.

## Publishing

For this source-only package use APPLY.cmd, VALIDATE.cmd, then PUBLISH.cmd. PUBLISH checks exact installed file hashes, the validation receipt, clean index, expected branch and GitHub destination; it requires typing PUBLISH. It commits only allowlisted source files and pushes all local experimental commits. It never touches main. If the branch diverges, coordinate and integrate normally; never force-push. On subsequent developer commits, review `git status`, stage explicit source paths, validate and commit locally, then push only the authorized branch. Do not stage `native/target`, `native/saves`, compiled Java output, LFS payload copies or credentials.

## AI continuation

Read HANDOFF.md, PARITY.md, FOUNDATION_REVIEW.md, ASSET_PIPELINE.md and CODEX_NEXT.md. Update current status and evidence, keep buildable commits, and distinguish source implementation from tested behavior. Use the original Java source as the oracle until parity. Preserve the game's artistic identity, avoid needless abstraction, and use mature libraries only with justified benefit. No runtime AI. Prioritize a playable replacement before optional WASM modding, DLSS/FG, RT, VR and mobile.


CP33: coordinate shared terrain and furniture PBR with cousin; no independent material format rewrite.

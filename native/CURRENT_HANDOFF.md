# Hollowpeak: current handoff — CP47

## Policy update, 2026-12-29: read first

[BETA_POLICY.md](BETA_POLICY.md) supersedes every instruction here and in ROADMAP.md, PARITY.md and TEAM_WORKFLOW.md to preserve old worlds, old saves or bit-exact Java terrain. Gameplay parity and safe handling of player files still apply. World saves now carry versions: see [SAVE_VERSIONS.md](SAVE_VERSIONS.md).

### Save versions: status and evidence

Local work on `feature/native-foundation`, based on CP47 `b8e8ebc7`. Not published. Run on Windows 11, RTX 4070 Ti, JDK 25, Rust 1.101.0.

- **CP47 baseline:** the first `-FullPrepare` run failed only its two actor-pack checks, because two LFS fixtures in `native/tools` had not been downloaded. Both passed on unchanged source after `git lfs checkout native/tools`. Everything else passed in that run.
- **With save versions:** the complete gate passed, with 99 ordinary and 37 live tests, strict Clippy, chunk comparisons and Vulkan smokes.
- **Release executable:** refused newer terrain, newer save format and damaged headers without changing the files. It kept a CP47 world and a new world open for 12 seconds. The CP47 executable refused a new world without changing it.
- **Not done:** interactive play, clicking through the launcher message, benchmarks. No performance change is claimed.

### Parallel loading: status and evidence

Also local and unpublished. See [PARALLEL_LOADING.md](PARALLEL_LOADING.md) for the design and [PERFORMANCE.md](PERFORMANCE.md#parallel-loading) for timings.

- **Complete gate passed:** 99 ordinary and 38 live tests, strict Clippy, chunk comparisons and Vulkan smokes. Start it with `powershell.exe`. From PowerShell 7 the chunk comparisons fail because `Get-FileHash` is not found.
- **Same output:** the 7-chunk comparison at seed -123 is byte-identical to a recording made with CP47. Over 441 chunks, 2 to 8 lanes matched one lane at seed 5, and 8 lanes matched at seeds 1337 (41 town chunks) and 67.
- **Not done:** interactive play, and any PC with fewer cores or less memory.

### Merge with main: status and evidence

Branch `integration/native-on-main`, local and unpublished. It contains `main` at `f389fbf6`. Everything outside `native/` matches `main`, except seven added lines in the root `AGENTS.md`.

- **New worlds use the ecology terrain.** The worker's `-Dhp.generation=FRONTIER` or `CLASSIC` selects older terrain for checks only.
- **Rust or Java.** River tracing, ores, banks, caves, rocks, floating island shapes and all meshing still use Rust. Ground materials, plants and sized trees (`Grove`) run the original Java under ecology, because their kernels implement the older rules.
- **`GENERATION` and `STRUCTURES` are now 2.** Worlds from earlier native builds are refused and left unchanged.
- **Same output:** 528 chunks in four worlds (cubic and smooth, with and without native base) match the original Java. Eight lanes match one at seeds 5 and 1337, over 441 chunks each. The Frontier terrain is still byte-identical to the CP47 recording.
- **Complete gate:** passed on the final code, with 99 ordinary and 38 live tests, strict Clippy, chunk comparisons for both terrains and Vulkan smokes. The release executable refused a CP47 world, a native world from before the merge, newer terrain and a damaged header without changing the files. It opened a new world.
- **Two checks were corrected after the first gate run.** `ColumnGridCheck` compared ecology fields that older terrain never sets. `IslandCheck` tested the older island material kernel against ecology rules. Both now cover more than before.
- **Slower loading:** see [PERFORMANCE.md](PERFORMANCE.md#ecology-terrain).
- **Seen in the renderer:** one forest view, the benchmark scene. It looked correct.
- **Not done:** interactive play, looking at the other new biomes, and porting `main`'s newer gameplay changes such as doors that slide a player aside.

Next: port the ecology ground materials to Rust, plan towns and dungeons ahead of time (they still take up to 1 s, see [PERFORMANCE.md](PERFORMANCE.md)), and add a check that fails when terrain changes without a `GENERATION` raise.

## Start here (for the next human or coding AI)

This branch is the experimental native engine, not the original playable `main`. Read this file, then [ROADMAP.md](ROADMAP.md), [PARITY.md](PARITY.md), [RIVER_FINALIZATION.md](RIVER_FINALIZATION.md), [GAMEPLAY_PARITY_CP47.md](GAMEPLAY_PARITY_CP47.md), [GP04_PROGRESSION_CONTRACT.md](GP04_PROGRESSION_CONTRACT.md), [ASSET_PIPELINE.md](ASSET_PIPELINE.md), [DYNAMIC_STRUCTURES.md](DYNAMIC_STRUCTURES.md), and relevant actual source. Root AGENTS.md points to native/HANDOFF.md, which leads here. Other handoffs retain historical details; this file supersedes their old status and next steps. No ChatGPT project archives are required once the branch is checked out.

## Exact status and evidence

- CP44c was fully qualified on the owner's Windows RTX 3070 Ti PC (91 ordinary, 26 live Rust tests, 30 standalone programs, strict Clippy, release, full worker comparisons, JDK25 FFM and Vulkan including active depth-aware water). See [CP44c_OWNER_VALIDATION_SUMMARY.txt](evidence/CP44c_OWNER_VALIDATION_SUMMARY.txt).
- CP47 combines exact ENGINE r003 / CP45–46 and GAMEPLAY r003 / GP01–03. Both preimages matched CP44c source tree `b2ddfec0cb35360d3e4963c2b6256aec3e035387347b427601738d7e10d67fb0`; 13 engine + 4 gameplay replacements, no overlap. Original Java, authored assets, runtime dependencies, HPL8, HPR3, save schema and shader code unchanged in this integration. See evidence/CP47_TRACKS.json, CP47_LOCAL_CHECKS.txt and the track reports.
- All six local JDK21/Python reference suites reran on the combined source. The Java engine helpers and reduced adapters actually compiled and ran; gameplay checks execute original Java and compare independent models, not the changed Rust. No Rust compiler, PowerShell, JDK25 FFM or Vulkan in the integration environment. Full CP47 owner gate **pending at packaging time**. Expected 95 ordinary + 37 ignored/live Cargo tests and 30 standalone programs; verify actual counts. Do not confuse expected counts with results.
- If you obtained this from a published CP47 commit created by the package workflow, inspect `git log -1 --format=full` (or the CP47 integration commit) for the successful gate attestation. It is generated only after the exact-source gate succeeds. Request the associated feedback ZIP if needed. Update this file with actual test evidence and commit identity at the next milestone. Last independently confirmed remote before integration: CP26 9a4b3bc; actual Git history is authoritative.
- No new end-to-end performance, complete gameplay parity, manual visual approval or independent native world producer claim.

## Build, test and continue directly from Git

1. Clone/fetch the authorized repository and check out `experimental/renderer-optimization` at its actual published tip. Create a feature branch for your work. Check `git status --short --branch`, `git log -8 --oneline`; preserve any contributor changes. Never reset someone else's work or force-push. Do not merge/publish main or open an auto-merging PR.
2. Use Windows, JDK 25, stable Rust/Cargo MSVC (owner used 1.100.0), C++ build tools, Vulkan driver, original Java build dependencies and real original assets. Follow root README and native/README.md; a source-only ZIP does not supply large assets or dependencies. First run from repo root `native\Validate.cmd -FullPrepare` (fresh checkout); subsequent run `native\Validate.cmd`. `-Benchmark` optionally adds traversal profiling. Logs: `native/target/browser-cp47/feedback.zip` (future gates may use new checkpoint names). Run baseline before altering it.
3. Fix actual failures, keep strict `cargo clippy --release --locked --all-targets -- -D warnings`, full `cargo test --release --locked` and `cargo test --release --locked -- --ignored` (with prepared packs), complete reference/FFM comparisons and Vulkan checks. No suppressed lints, weakened assertions or stale executables. Existing gate is `native/tools/verify_browser_cp44.ps1` (historical filename, now CP47). `native/Validate.cmd` is the stable entry point. Manual tests below complement automation.
4. Launch `native\Play.cmd` in a disposable world. Back up real saves before upgrading; never test with irreplaceable saves. Keep native-base experimental/opt-in until exact full parity. `-Profile` reports CPU/stream timings; do not mistake them for GPU timestamps. Record seed, settings, resolution, scene, warmed/cold state, driver and build commit.
5. For contributors using Git: review diff, stage only intended source/test/docs, commit on feature branch, coordinate integration with owner. Avoid saves, native/target, out, out-test, prepared packs, credentials and large asset copies. The owner-only outer APPLY/VALIDATE/PUBLISH scripts are for the cumulative ZIP; feature branches do not need them. Publishing requires explicit owner authorization. If the owner permits a branch push, do not push other refs.

## CP47 manual acceptance checklist

- World: compare river junctions, waterfalls, lake outlets, negative-coordinate generation, smooth and cubic terrain, above/below-water presentation; verify edits restore after streaming and reopen.
- Survival: full/partial chest Take all / Put the same in, no furnace bulk actions, backpack sort leaves hotbar unchanged, gear durability conserved. Quick move/store, right-click one ordinary item, furnace input/fuel routing, output refusal. Craft one and bulk up to capacity, missing materials, station restriction. Hotbar refill only on successful consumption (last food/block/tool), not manual movement.
- Forge and anvil: upgrade via bench tab and anvil, select alternative materials/branches, verify cost, durability, gear identity, EP, worn slot and full-bag in-place replacement; reject insufficient ingredients, stale selection, invalid station and right-click confirmation. Verify shield and starter restrictions, close/reopen save, return to other tabs; resize and inspect readable UI. XP/levels, perks, terminal gear and full metadata are not implemented.
- Graphics: default/fast/depth-aware water, resize/toggles, foliage, cave haze, emissive materials, character/creature presentation and manual movement timing. No full visual parity assertion yet.
- Performance: profile equivalent quality/visibility/scene and measure native fps, 1% lows, p99/p99.9 frame time, CPU/GPU, RAM/VRAM, generation/ready/upload latency and persistence stalls. Do not claim end-to-end gains from operation counts or generated frames.

## Reproduce local reference checks (optional, no GPU)

From repository root with Python 3 and JDK21+ on PATH:

```
python native/tools/river_tile_sourcecheck.py
python native/tools/river_path_sourcecheck.py
python native/tools/river_pipeline_sourcecheck.py
python native/tools/gameplay_chest_oracle.py .
python native/tools/gameplay_inventory_oracle.py .
python native/tools/gameplay_upgrade_oracle.py .
```

These are source/reference checks; they are not a substitute for the real Windows gate. See the evidence text and script comments for reduced/synthetic fixtures and deliberate native policy differences.

## Nonnegotiable invariants

Original Java source and authored assets remain canonical; no runtime AI, no permanently simplified game. Preserve deterministic seeds, world/edit/save compatibility and transactional item/world changes; coordinate shared material IDs/formats, ABI and registries. No speculative dependency or competing PBR format. Maintain clear evidence, current handoff and parity table after each small reviewable milestone. See ROADMAP.md for ordering and durable goals.

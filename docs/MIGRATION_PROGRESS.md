# Migration progress

> The audit of 2026-12-29. Current state and next steps are in [HOLLOWPEAK_RECOVERY_PROGRESS.md](HOLLOWPEAK_RECOVERY_PROGRESS.md).

Newest entry first. Record facts: commits, what ran, what failed, what was decided and by whom. The plan is in [MIGRATION_RECOVERY_PLAN.md](MIGRATION_RECOVERY_PLAN.md).

## Current state

| | |
| --- | --- |
| Phase | Audit finished, full scene baseline still running. Waiting for the owner to choose the architecture (Milestone 4) |
| Branch | `recovery/feature-preservation`, from `main` at `f389fbf6`. Local only |
| Engine code changed | None |
| Published, merged or pushed | Approved by the owner for `main` on 2026-12-30, as 1.0.6 |

## Owner decisions

| Date | Decision |
| --- | --- |
| 2026-12-29 | The goal is a new engine under the existing game, not a new game |
| 2026-12-29 | Old beta worlds need not load, but must never be damaged |
| 2026-12-29 | **Keep the original view distance** |
| 2026-12-29 | Do not import Material Library V2 |
| Open | Strategy B with C, new build tools, pushing the archive tags |

## 2026-12-30: world, streaming, movement and bodies in Rust

- `12774f2f` to `0513f7ab`: rivers, distant land, all of world generation, chunk storage, saves, streaming, collision, path-finding, skeletons, fighting moves, soft bodies and hit tests.
- `f2749d05` lets arms hang naturally. `c1d9bb70` repairs a crash of the Vulkan renderer.
- Creatures, their minds and fights, damage and things on the ground are Rust since `4b5c057f`. Still Java: powers of single species, villagers' days, companions, spells, the bag and crafting.

## 2026-12-30: chunk mesher and land in Rust

- `659d2a99` builds whole chunk meshes in Rust, `4487cad7` works out the land there. Java stays as fallback and reference.
- `357f5654` corrects a wait in the scene tests.
- Next: rivers and banks. See [the progress file](HOLLOWPEAK_RECOVERY_PROGRESS.md).

## 2026-12-29: recovery audit

- Confirmed that `main` holds the complete original game and that no branch deletes any of it.
- Created five local `archive/*` tags for both versions.
- Compared features by reading code, assets by file hash, and both builds by their automated tests.
- Measured the original renderer. See [PERFORMANCE_BASELINE.md](PERFORMANCE_BASELINE.md).
- Ran the original's checks and started its gameplay scenes. See [REGRESSION_TEST_RESULTS.md](REGRESSION_TEST_RESULTS.md).

**Left alone on purpose:** uncommitted documentation in the main checkout (`docs/ai-onboarding`), the port branches, PR 12, and `asset_import/` in the textures checkout.

## Known defects found

| Defect | Where |
| --- | --- |
| Main-thread stalls while travelling | `Voxels.update`, `Town` planning, `Chunk` creation |
| Four scripted scenes at once use up 31 GB of memory and time out | `playtest.sh` runs four by default |
| `Play pace` measures at 20% resolution unless `-Dfull=true` is given | `test/Play.java` |
| `measure.sh` cannot tell the monitor's limit from the renderer's. Low quality read 165 FPS on a 165 Hz screen | `test/View.java` |

## Next

1. Owner reviews the plan and both matrices.
2. Agree on direction with the port's author.
3. Run the trial described in [RUST_VULKAN_ARCHITECTURE.md](RUST_VULKAN_ARCHITECTURE.md#trial-go-or-stop).

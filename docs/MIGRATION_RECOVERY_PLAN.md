# Migration recovery plan

**Status: proposed. The owner has not approved the architecture yet, and no engine code has changed.** Audit date: 2026-12-29.

Hollowpeak is an existing game getting a new engine. It is not being remade. The original Java game decides how gameplay, content and visuals should be, and nothing in it is dropped without the owner's approval.

## Findings

1. **The original game is intact.** `main` contains no Rust. Compared with `main`, `integration/native-on-main` adds 265 files, modifies one (`AGENTS.md`) and deletes none. Nothing has to be recovered from history.
2. **The port is a second, much smaller game.** It rewrites gameplay in Rust instead of replacing the engine under the existing game. Quests, townspeople, magic, perks, bosses, companions, music and most combat are absent. See the [feature parity matrix](FEATURE_PARITY_MATRIX.md).
3. **The engine can be swapped without touching gameplay.** Almost all OpenGL code is in `src/engine`. The game itself makes 18 small OpenGL calls in eight files. See [the original architecture](ORIGINAL_GAME_ARCHITECTURE.md).
4. **A working Java-to-Rust link already exists.** The port's terrain worker calls a Rust library from Java, and its output matches the Java terrain exactly. The original game can use the same method.
5. **Vulkan alone will not fix the stutter.** The slowest frames come from work on the main processor thread. See the [performance baseline](PERFORMANCE_BASELINE.md).

## Repository state

| Item | Commit | Local tag |
| --- | --- | --- |
| Last complete original game, released as v1.0.5 | `f389fbf6` | `archive/original-complete-1.0.5` |
| Common ancestor, the last commit before the port began | `222467c3` | `archive/original-pre-migration` |
| First port commit | `01905a74` | |
| Port at CP47, `experimental/renderer-optimization` | `b8e8ebc7` | `archive/rust-vulkan-cp47` |
| Port on current `main`, `integration/native-on-main` | `29ace47c` | `archive/rust-vulkan-on-main` |
| Port material work, `feature/material-pipeline` | `b4eb99d6` | `archive/rust-vulkan-materials` |

- `experimental/renderer-optimization` has 44 commits that are not on `main`. `integration/native-on-main` adds five more: world versions, parallel loading, a merge of `main`, ecology terrain and a launcher fix.
- `29ace47c` and `b4eb99d6` exist only on the owner's PC. **So do the tags.** Push them to protect against losing that disk.
- [PR 12](https://github.com/ChasingFearTv/Hollowpeak/pull/12) is an open draft that would add the port to `main`. It should stay a draft.

## Strategies compared

| | A. Java game, Vulkan from Java | B. Java game, Rust engine library | C. Port subsystems one at a time | D. Finish the Rust game |
| --- | --- | --- | --- | --- |
| Gameplay preserved | Yes, unchanged | Yes, unchanged | Yes, if each step is verified | Only after rewriting about 19,000 dense lines |
| Assets preserved | Yes | Yes | Yes | Each type needs a new converter |
| Uses the Rust work | No | Yes | Yes | Yes |
| Playable during the work | Always | Always | Always | Not as the full game |
| Main risk | Rust work is lost | Data crossing between Java and Rust | Many boundaries to maintain | Years of divergence and missing content |
| Performance potential | Good | Best for the effort | Good | Highest in theory, unproven |

## Recommendation: B, with C for terrain work

Keep `src/hp` as the game. Put a Rust library with a Vulkan renderer beneath `engine.gfx`, and move heavy terrain and meshing work to Rust one verified step at a time.

- **B** delivers the Rust and Vulkan engine without rewriting a single gameplay rule.
- **C** already works for terrain and helps where loading time is actually spent.
- **D is not recommended.** It spends most of its effort recreating what already works.
- **A is the fallback** if the first trial shows the Java-to-Rust boundary costs too much.

OpenGL stays available behind a setting until Vulkan matches it. Both renderers then draw the same running game, so pictures and speed can be compared directly.

Details and open technical questions are in the [Rust and Vulkan architecture](RUST_VULKAN_ARCHITECTURE.md).

## What the existing port contributes

| Component | Source | Verdict |
| --- | --- | --- |
| Terrain and meshing kernels | `native/src/kernels.rs` and modules | **Reuse.** They already run from Java and match it. Ecology materials, plants and trees still need porting |
| Java-to-Rust bridge | `native/Kernels.java` | **Reuse the method.** Replace `bridge.ps1`, which patches Java source text at build time |
| Parallel chunk loading, edits first | `native/src/stream.rs`, `Live.java` | **Reuse the ideas.** The Java game already loads in parallel through `Jobs` |
| Comparison tests | `native/tools` | **Reuse** as regression tests |
| Offscreen capture and GPU smoke tests | `capture.rs`, `gpu.rs` | **Reuse the approach** |
| World version checks | `world_id.rs`, `SAVE_VERSIONS.md` | **Keep as reference.** The Java game has its own save headers |
| Crash-safe journal | `journal.rs` | **Consider later** for Java saves. Not needed for the engine swap |
| Renderer and shaders | `gpu.rs`, `*.wgsl` | **Reference only.** It draws a simpler picture with rewritten shaders |
| Gameplay in Rust | `survival.rs`, `bag.rs`, `fauna.rs`, `player.rs` | **Do not integrate.** The Java versions are complete |

## Milestones

| # | Milestone | State | Done when |
| --- | --- | --- | --- |
| 0 | Preserve both versions | Done locally | Tags are pushed |
| 1 | Identify the last complete game | Done | `f389fbf6`, v1.0.5 |
| 2 | Feature and asset audit | First pass done | Owner has reviewed both matrices |
| 3 | Identify reusable work | Done | Table above |
| 4 | Choose the architecture | **Waiting for the owner** | Strategy approved and agreed with the port's author |
| 5 | Core gameplay | Nothing to restore under B | Standard scenes still pass |
| 6 | Assets, animation, audio, interface | Nothing to restore under B | Standard scenes still pass |
| 7 | World generation | Nothing to restore under B | Rust kernels match Java on every generation |
| 8 | Renderer parity | Not started | Every row in the renderer checklist passes |
| 9 | Regression testing | Baseline started | [Results](REGRESSION_TEST_RESULTS.md) match the original |
| 10 | Optimize and benchmark | Baseline started | Faster than the original in equal conditions |
| 11 | Windows packaging and updates | Not started | Package installs, updates and runs on a clean PC |
| 12 | Production pull request | Not started | Acceptance criteria below are met |

### First steps after approval

1. **Trial, before any commitment.** Compile all 27 shader programs for Vulkan. Draw one real chunk scene from the Java game through a Rust library. Measure the cost of crossing the boundary. Stop and report if this fails.
2. **Close the seam.** Route the 18 OpenGL calls in `src/hp` through `engine.gfx`. No visible change.
3. **Fix the stutters** in the Java game. They hurt players today and would survive a renderer swap.
4. **Build the renderer pass by pass**, comparing each with OpenGL.

## Acceptance criteria

The new engine is not ready for `main` until all of these hold:

- [ ] Gameplay, assets, animation, audio, menus, settings and biomes match the original.
- [ ] **View distance matches the original at every preset** (owner requirement, 2026-12-29):

  | Preset | Detailed terrain | Distant land |
  | --- | --- | --- |
  | Low | 7 chunks, 224 m | 4 km |
  | Medium | 10 chunks, 320 m | 8 km |
  | High | 12 chunks, 384 m | 12 km |
  | Ultra | 16 chunks, 512 m | 16 km |

- [ ] New worlds can be created, saved and loaded.
- [ ] Vulkan is stable on NVIDIA, AMD and Intel hardware.
- [ ] Speed is compared at equal view distance, quality, resolution and scene.
- [ ] Windows packaging, updating and CI work.
- [ ] Remaining limitations are documented and approved by the owner.

Old beta worlds do not have to load. They must be detected and left unchanged.

## Decisions needed

1. **Approve strategy B with C.**
2. **Agree the change of direction with the port's author** (`ItzAngel90` in the commit history), whose work it builds on.
3. **Approve new build tools:** a shader compiler and a Rust Vulkan library. Both must be downloaded.
4. **Allow pushing** the tags and this branch.

## Instructions that contradict this policy

These are on branches this audit did not modify. Correct them when their owners agree.

| File | Problem |
| --- | --- |
| `native/ROADMAP.md`, opening goal | Describes a "native" "replacement" with Rust simulation and keeps Java as a reference only |
| `AGENTS.md` on both port branches | Treats Java gameplay as reference material rather than the game being shipped |
| `docs/DEVELOPMENT_ROADMAP.md`, uncommitted on `docs/ai-onboarding` | Plans for the port in `native/` to become the default |

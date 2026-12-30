# Hollowpeak recovery progress

Start here to continue the work. Newest facts replace old ones; the history is in Git. The audit behind it is in [MIGRATION_RECOVERY_PLAN.md](MIGRATION_RECOVERY_PLAN.md).

**The rule above all others:** Hollowpeak is an existing game that gets a new engine. Its gameplay, assets, world and full view distance stay. Never start a second game, a second game loop or placeholder assets.

## Where things are

| | |
| --- | --- |
| Branch | `recovery/feature-preservation`, worktree `hollowpeak-recovery`. Local only: nothing pushed, merged or published |
| Base | `f389fbf6` = release 1.0.5, the last complete game. Contains PR 11, checked with Git |
| Renderer in use | OpenGL stays the default. Vulkan needs `-Dengine.backend=vulkan` |
| Rust in use | `vulkan/` (renderer, `hpvulkan.dll`) and `core/` (game systems, `hpcore.dll`, `-Dhp.core=<file>`, `off` plays with Java) |
| Owner's import folder | `asset_import/` is not tracked. Never commit it. Never import Material Library V2 |

## Owner decisions

| Date | Decision |
| --- | --- |
| 2026-12-29 | New engine under the existing game, original view distance kept at every quality level |
| 2026-12-29 | Trial approved: Vulkan in Rust behind the renderer boundary, OpenGL selectable until parity is proven |
| 2026-12-29 | End goal: all Java rewritten in Rust, one system at a time with the same behavior. Java stays playable until then |
| 2026-12-29 | Old beta worlds may be incompatible, but their files must never be damaged |
| 2026-12-29 | Import the 100-material library, a 256/512/1024 texture setting and both world generation skills |
| 2026-12-29 | A renderer of its own for glass, crystal and ice |
| Always | Merging to `main` and publishing need the owner's approval |

## Milestones and commits

| # | Milestone | Commits | State |
| --- | --- | --- | --- |
| 0 | Audit | `4aa49792` | Done |
| 1 | Vulkan behind the renderer boundary | `d95b0f8a` `20e8128a` `bef7900e` | Draws the whole game. See what is not there yet, below |
| 2 | Missing original functionality | | Nothing was missing: this branch is the original game |
| 3 | Biomes: woodland, Glassroot, Frostveil | `06d0789e` | Done. Whisperwood was measured, not photographed |
| 4, 5 | Terrain-aware large towns with districts and roads | `bcc762da` | Done. Largest size is a large town, there is no bigger city class |
| 6 | Forsaken villages and ruins | `085afa0d` | Done. Fortresses are the game's existing castles and forts |
| 7 | Old bunkers | `1ef09fb9` | One bunker kind with puzzles the game supports. The skill lists twelve kinds and twenty puzzles |
| 8, 9 | 100 materials, texture size setting, used in new buildings | `5e205b6b` `cfbcfe70` `fd8de622` | Done. Blocks, slabs and stairs; natural ground does not use them |
| Glass | Glass, crystal and ice | `57557bc9` | Done |
| Rust | Light spreading, terrain density | `c7868a72` | Done |
| Rust | Block faces, smooth ground, mesh finishing | `c76a936f` `0e79c7d6` `78b11a14` | Part of the mesher |
| 10 | Integrated testing | | See [REGRESSION_TEST_RESULTS.md](REGRESSION_TEST_RESULTS.md#final-build-2026-12-30) |

## How the Vulkan renderer works

- `engine.gfx.Gl` has the same functions as OpenGL. It hands them to OpenGL, or through `engine.gfx.Vk` to the Rust library in `vulkan/`.
- The game's shaders are the originals. `vulkan/shaders/SpirvBuild.java` translates and compiles them, 28 of 28. New programs go into `vulkan/shaders/programs.txt`, new blend modes into `pipelines.txt` and `text.rs`.
- **One texture slot holds one texture.** OpenGL keeps a 2D array and a 3D texture side by side in the same slot, Vulkan does not. Bind whatever a pass reads right before it. The glass pass once read a fog texture as its normal map because of this.
- Build with `bash vulkan/build.sh`. It prints the options that start the game with Vulkan.
- Not there yet: live shader reload, primitive-count queries, packaging, tests on AMD and Intel, a run with Khronos validation layers (not installed here), vertical sync, resizing and full screen in a visible window.

## Rust systems of the game

`core/` is built with `cargo build --release`. `src/hp/Core.java` loads it. Each function replaces a piece of Java that stays beside it as the fallback and as the reference. `hp.RustCheck` compares both bit for bit. Raise the version in `lib.rs` and `Core.java` together when a function changes its meaning.

| System | Java | Rust | Speed |
| --- | --- | --- | --- |
| Daylight and lamplight in a chunk | `Mesher.light` | `light.rs` | 3.02 to 1.74 ms |
| Rock, caves, crags and chasms | grids and column loop of `Gen.generate` | `terrain.rs`, `noise.rs` | whole chunk 6.66 to 5.88 ms |
| Whole blocks, smooth ground, packed light, splitting lit from dark | `Mesher.fullCube`, `ground`, `MeshWriter.finish` | `cube.rs`, `ground.rs`, `mesh_stage.rs`, `mesh_finish.rs` | rebuilding a chunk 10.5 to 7.7 ms, loading on all threads unchanged |

**Reuse the native port first.** The four mesher files are ItzAngel90's, from the tag `archive/rust-vulkan-materials`, folder `native/src`. `water_mesh.rs`, `water_emit.rs`, `mesh_detail.rs`, `mesh_output.rs`, `trees.rs`, `plants.rs` and the river and drainage kernels are there too, with tests. Adapt them to glass, library blocks and `WILDS`. Agree with their author before this is published.

**Avoid many small calls.** One call for each block made loading 30% slower than Java. Hand over whole lists. Measure with `MeshTest`, warmed up and on all threads: the averages of `hp.RustCheck` hide such losses.

Order for the rest, each with a comparison like `RustCheck`:

1. The rest of the mesher: water, grass, leaves and plants, then `Props` and `Shapes`.
2. The rest of `Gen`: land, rivers, trees, plants, then buildings (`Blueprint`, `Houses`, `Town`, `Dungeon`).
3. Chunk storage, saves and world streaming (`Chunk`, `World`, `Store`). Worlds from 1.0.5 have to stay readable.
4. Movement, creatures, combat, items and the rules between them.
5. Animation, sound, interface, window and start-up. After that Java is gone.

About 23,000 dense lines of Java are left. Light, terrain density and part of the mesher are done. All gameplay is still Java.

## Glass, crystal and ice

- `Library.see(...)` says how a material lets light through: clear, stained, frosted, frozen, jewel or grate. This only changes how it looks. Collision, hardness and tools are untouched.
- `glass.frag` runs three times over the same faces: bodies that hide things, then the light all panes let through (multiplied), then their reflections (added). The last two need no sorting.
- `through()` in `trace.glsl` follows a ray through glass. It colours sunlight and the reflections of panes that stand behind others.
- The mesher leaves out faces between pieces of the same material.
- Settings: Glass and ice (plain, refracting, coloured light) and Glass reflections (sky, screen, ray traced). Auto follows the quality preset.
- Natural ice looks as before. Glass does not cast light from lamps in its own colour; only sunlight is coloured.

## Generators and saves

New worlds use `WILDS` and save `HPP6`. Worlds from 1.0.5 (`HPP5`) keep `ECOLOGY`, older ones keep theirs. An older world that receives library blocks gets the number `0x48505037` in front, so that an older game refuses it instead of misreading it. `WILDS` is unreleased and may still change. Raise the version again once it has been published.

`LegacyTerrainCheck` compares 90 chunks with the released games. It did not notice wrong house posts, because none of its chunks had such a house. After any change to `Blueprint`, `Houses` or `Town`, compare the planned buildings with 1.0.5 as well.

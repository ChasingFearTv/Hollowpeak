# Hollowpeak recovery progress

Start here to continue the work. Taking over from somebody else? Read [HANDOFF.md](HANDOFF.md) first. Newest facts replace old ones; the history is in Git. The audit behind it is in [MIGRATION_RECOVERY_PLAN.md](MIGRATION_RECOVERY_PLAN.md).

**The rule above all others:** Hollowpeak is an existing game that gets a new engine. Its gameplay, assets, world and full view distance stay. Never start a second game, a second game loop or placeholder assets.

## Where things are

| | |
| --- | --- |
| Branch | `recovery/feature-preservation`, worktree `hollowpeak-recovery`. The owner approved it for `main` on 2026-12-30 |
| Base | `f389fbf6` = release 1.0.5, the last complete game. Contains PR 11, checked with Git |
| Renderer in use | The packaged game starts with Vulkan and falls back to OpenGL, see `hp.Backend`. A game started from classes uses OpenGL unless it gets `-Dengine.backend=vulkan` |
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
| 2026-12-30 | Rust first: chunk building, then world generation, then gameplay. Bigger cities, the other bunker kinds and more puzzles come after that and are written in Rust only |
| 2026-12-30 | Do steps 1 to 5 of the Rust order below, then stop. Arms have to hang naturally (done, `f2749d05`) |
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
| Rust | Block faces, smooth ground, mesh finishing | `c76a936f` `0e79c7d6` `78b11a14` | Replaced by the next one |
| Rust | The whole chunk mesh in one call | `659d2a99` | Done |
| Rust | Height and climate of the land | `4487cad7` | Done |
| Rust | Rivers, lakes, falls, banks, woods, single places | `12774f2f` | Done |
| Rust | Distant land | `8c5d3816` | Done |
| Rust | Whole chunks: rock, caves, ore, plants, trees, buildings, towns, dungeons, the start | `997d647c` `df933544` `9716cd03` `7f238867` `7decf56b` `5091f2f9` `3b018e5c` | Done |
| Rust | Chunk storage, streaming, saves | `35b5c530` | Done. Rust owns the chunks |
| Rust | Collision, walking, rays, path-finding, limp bodies | `e8f15b48` | Done |
| Fix | Arms hang at edges and when crouching | `f2749d05` | Done |
| Rust | Skeletons, walking, played movements, the fighter, hair, capes, flesh, hit tests | `b3cea957` `3be75ede` `0513f7ab` | Done. `b3cea957` alone crashes at start, the next commit repairs it |
| Settings | One Graphics page, new options | `b2c3d272` | Done |
| Rust | Records of creatures, their movement, swimming, minds and fights, damage, things on the ground | `aca7a6fa` `4b5c057f` | Done. Special powers, villagers' days, companions, spells and the bag are still Java |
| 10 | Integrated testing | | See [REGRESSION_TEST_RESULTS.md](REGRESSION_TEST_RESULTS.md#final-build-2026-12-30) |

## How the Vulkan renderer works

- `engine.gfx.Gl` has the same functions as OpenGL. It hands them to OpenGL, or through `engine.gfx.Vk` to the Rust library in `vulkan/`.
- The game's shaders are the originals. `vulkan/shaders/SpirvBuild.java` translates and compiles them, 28 of 28. New programs go into `vulkan/shaders/programs.txt`, new blend modes into `pipelines.txt` and `text.rs`.
- **One texture slot holds one texture.** OpenGL keeps a 2D array and a 3D texture side by side in the same slot, Vulkan does not. Bind whatever a pass reads right before it. The glass pass once read a fog texture as its normal map because of this.
- Build with `bash vulkan/build.sh`. It prints the options that start the game with Vulkan.
- Not there yet: live shader reload, primitive-count queries, packaging, tests on AMD and Intel, a run with Khronos validation layers (not installed here).

## Rust systems of the game

`core/` is built with `cargo build --release`. `src/hp/Core.java` loads it. Each function replaces a piece of Java that stays beside it as the fallback and as the reference. `hp.RustCheck` compares both bit for bit. Raise the version in `lib.rs` and `Core.java` together when a function changes its meaning.

| System | Java | Rust | Speed |
| --- | --- | --- | --- |
| Height, climate and colour of the land, for whole grids: chunks, river heights, far tiles | `Gen.land`, `Planet.coast`, called through `Gen.lands` | `land.rs`, `exact.rs` | 1,000 places 1.6 to 1.9 ms, now 1.1 to 1.2 ms; generating chunks on all threads 20 to 50% faster |
| Rock, caves, crags and chasms | grids and column loop of `Gen.generate` | `terrain.rs`, `noise.rs` | whole chunk 6.66 to 5.88 ms |
| The mesh of a chunk: light, ground, blocks, shapes, water, falls, grass, plants, panes, furnishings | `Mesher.mesh`, `MeshWriter` | `mesher.rs` calls `light.rs`, `ground.rs`, `cube.rs`, `water_mesh.rs`, `mesh_detail.rs`, `mesh_finish.rs`; `writer.rs`, `rules.rs` | rebuilding a chunk 10.4 to 11.2 ms, now 7.9 to 8.6 ms; loading on all threads 12 to 20% faster |
| Rivers, banks, woods | `Rivers`, `Ecology`, `Gen.column` | `rivers.rs`, `drainage.rs`, `ecology.rs`, `route.rs` | about a third less time |
| Distant land | `Mesher.lod` | `far.rs`, `grove.rs`, `cover.rs` | a tile 565 to 354 ms while Java warms up |
| Whole chunks and all buildings | `Gen`, `Blueprint`, `Houses`, `Town`, `Dungeon`, `Lair`, `Place`, `Summit`, `Deepwell`, `Forsaken` | `world.rs`, `chunk.rs`, `trees.rs`, `build/` | 729 chunks on all threads 737 to 346 ms |
| Chunks, streaming, saves | `Chunk`, `World` | `stream.rs`, `stream_api.rs`, `gzip.rs` | see [PERFORMANCE_BASELINE.md](PERFORMANCE_BASELINE.md) |
| Collision, rays, paths, limp bodies | `Mover`, `Space`, `Ragdoll` | `body.rs`, `body_api.rs` | a move 2.3 to 1.6 us. **A ray 1.8 to 2.8 us, slower** |
| Skeletons | `Pose`, `Quad`, `Crawler`, `Fingers`, `Motion.solve` | `anim/` | a body 7.6 to 6.6 us |
| Walking, clips, fighter | `Motion.travel`, `Motion.Clip`, `Fighter` | `anim/walk.rs`, `channels.rs`, `fighter.rs` | **a fighter 0.68 to 0.81 us, slower** |
| Hair, capes, tails, flesh | `Strand`, `Soft`, `Flesh` | `anim/soft.rs`, `flesh.rs` | a body 16.1 to 9.2 us |
| Creatures and things on the ground as records that both sides read | `Body`, `Dice`, accessors of `Mover`, `Actor`, `Mob`, `Swim`, `Game.Drop` | `creature.rs`, `items.rs` | nothing is copied |
| Movement, swimming, whom to hunt, fear and follow, wandering, fighting | `Mob.go`, `mind`, `roam`, `duel`, `maul`, `Swim` | `life.rs`, `mind.rs`, called through `Minds` | a frame of 30 creatures about the same |
| Damage, guards, fire, poison, wounds | `Actor.wound`, `hit`, `ails` | `harm.rs` | not measured alone |
| Things that fall, float, burn, gather and are picked up | `Game.items` | `items.rs` | not measured alone |
| What a blade or bullet touches | `Hits` | `anim/hits.rs` | **two tests 2.3 to 3.0 us, slower** |

The three slower ones are single short calls whose numbers have to be copied each way. They stop being slower once Rust owns the creatures, because then nothing has to be copied.

**Sums have to round alike.** Java's `Math.exp`, `sin`, `cos`, `pow`, `hypot` and `atan2` differ from Rust's in the last bit in 0.06 to 18% of cases, which would shift the land. Use `exact.rs` in Rust and `StrictMath` in Java, or let Java pass the value in. `Math.exp` in the land became `StrictMath.exp` for this reason. 1,600 chunks and the fingerprints of the released games did not change.

**Reuse the native port first.** The files `cube.rs`, `ground.rs`, `mesh_stage.rs`, `mesh_finish.rs`, `water_mesh.rs`, `mesh_detail.rs` and `gen_rng.rs` are ItzAngel90's, adapted, from the tag `archive/rust-vulkan-materials`, folder `native/src`. `trees.rs`, `plants.rs` and the river and drainage kernels are there too, with tests. Adapt them to glass, library blocks and `WILDS`. Agree with their author before this is published.

**Avoid many small calls.** One call for each block made loading 30% slower than Java. Hand over whole lists.

**How the mesher call works.** Short calls copy the nine chunks in and the finished mesh out. The long call between them (`hp_mesh`) must stay an ordinary one: a "critical" call makes every Java thread wait for it. Rust skips the empty sky above the highest block (`cover`), which gained more than any faster loop. The block, shape, prop and furniture tables come from Java (`Core.numbers`, read by `rules.rs` in the same order) and are sent again when they change. If Rust refuses a mesh, Java builds it and the log says "is built with Java". That line should never appear in play.

Measure with `MeshTest`, warmed up and on all threads: the averages of `hp.RustCheck` hide such losses.

**Animation may differ in the last digit, the world may not.** `RustCheck` parts `bones`, `fights` and `swinging` allow 1e-6. Hair in contact makes a last digit grow ten billion times in 300 frames. Java nudged by 1e-15 drifts from itself just as fast, so the test starts hair afresh every 60 frames.

**The engine may not know the game.** `engine.anim.Solver` is the door between the two. `hp.Bones` fills it when `Core` loads, null means Java.

**How creatures work.** Every creature, the hero and every thing on the ground is a record of eight-byte slots that Rust hands out. Java reads and writes the same memory through `m.x()` and `m.x(value)`. The names of the slots are compared when the library loads, so a slot added on one side only stops Rust from being used. `Minds` fills in a scene (who is there, what the hero does), calls Rust, and then plays the events that come back: sounds, sparks, blows. When a rule needs something only Java knows, Rust stops, says so and goes on after Java's answer: a fall, a special power, room in the bag. `-Dhp.minds=off` lets Java think while the rest stays in Rust.

`MindCheck` records 14 scenes with every kind of creature and compares two builds number by number. Rust and Java have to give the same digits. The scene `folk` alone differs in the tenth decimal between two runs of the same build, from frame 92 on. The reason is not known, and it was so before.

What is left, in order:

1. The rest of what creatures and people do: the powers of single species (`Fiend`, `Wild.feat`, `Wild.power`), villagers' days (`Folk`, `Road`), companions (`Tame`, `Pet`, `Horse`), spells (`Magic`), the bag, cards and crafting. They read quests, menus, sounds and saves in nearly every line and move best together with those.
2. Skeleton shapes and clothing (`Sculpt`, `Models`, `Dress`, `Suit`, `Gear`), sound, interface, quests, window and start-up. After that Java is gone.
3. Then the postponed world content, in Rust only: bigger cities, the other bunker kinds, more puzzles.

By size, about a quarter of the game's Java has a Rust version in use. It stays as fallback and reference until the end. **Change both when you change a rule.**

## Glass, crystal and ice

- `Library.see(...)` says how a material lets light through: clear, stained, frosted, frozen, jewel or grate. This only changes how it looks. Collision, hardness and tools are untouched.
- `glass.frag` runs three times over the same faces: bodies that hide things, then the light all panes let through (multiplied), then their reflections (added). The last two need no sorting.
- `through()` in `trace.glsl` follows a ray through glass. It colours sunlight and the reflections of panes that stand behind others.
- The mesher leaves out faces between pieces of the same material.
- Settings: Glass and ice (plain, refracting, coloured light) and Glass reflections (sky, screen, ray traced). Auto follows the quality preset.
- Natural ice looks as before. Glass does not cast light from lamps in its own colour; only sunlight is coloured.

## Before this can be released

A push to `main` that touches the game builds and publishes a release by itself (`publish.yml`). "Check for updates" then replaces the whole game folder. Worlds and settings live elsewhere and stay.

1. Done: `tools/native_build.py` builds the Rust libraries and shaders for `package.sh` and `tools/windows_release.py`. They lie in `app/native`, and the start options name them. `NativeCheck` tests them without a graphics card. The step has not run on GitHub's machine yet: use the workflow's dry run first.
2. Done: **Options > Graphics > Renderer** offers Automatic, Vulkan and OpenGL. Automatic means Vulkan. If Vulkan does not start, or the game dies before the title, OpenGL is used until the next version or until the player chooses again. The owner has to agree to Vulkan as the default.
3. The download was 1.75 GiB for 1.0.5 and grows by about 0.24. GitHub allows 2 GiB. The release tool leaves out prepared pictures when space runs out, which makes the first start slower.
4. A game inside a folder called `dist` reads the pictures of the project next to it (`Pictures.find`). The owner's own copy does, so that project has to be brought up to date as well, or the new materials are missing there.
5. Done on 2026-12-30: the owner's test and approval. The changelog is still open.

## Generators and saves

New worlds use `WILDS` and save `HPP6`. Worlds from 1.0.5 (`HPP5`) keep `ECOLOGY`, older ones keep theirs. An older world that receives library blocks gets the number `0x48505037` in front, so that an older game refuses it instead of misreading it. `WILDS` is unreleased and may still change. Raise the version again once it has been published.

`LegacyTerrainCheck` compares 90 chunks with the released games. It did not notice wrong house posts, because none of its chunks had such a house. After any change to `Blueprint`, `Houses` or `Town`, compare the planned buildings with 1.0.5 as well.

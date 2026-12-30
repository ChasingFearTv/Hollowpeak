# Regression test results

The original game's results at `f389fbf6` on 2026-12-29, then those of the [final build](#final-build-2026-12-30). After every engine change, run the same tests and compare. Development PC as in the [performance baseline](PERFORMANCE_BASELINE.md).

## Checks without a window

| Check | Result |
| --- | --- |
| Compile game and tests | Passed |
| `hp.StartupCheck` | Passed |
| `hp.StoryCheck` | Passed: 24 achievements, 40 voiced lines |
| `hp.LauncherCheck` | Passed |
| `hp.InstallerCheck` | Passed |
| `hp.LegacyTerrainCheck` | Passed: 60 chunks match 1.0.4 |
| `hp.EcologyCheck` | Passed |
| `hp.GripCheck` | Passed: 360 tool variants, 17 bow poses |
| `engine.anim.MaterialCheck` | Passed: 216 props, 159 rigged models excluded |

## The port's own tests

At `29ace47c`: 99 ordinary and 38 prepared tests passed, none failed. They compare Rust with Java for terrain, meshing, items and saves. **They do not cover the features the port lacks.**

## Scripted gameplay scenes

The original game's own set (`playtest.sh`), run on OpenGL at `f389fbf6`, is the baseline. Fifteen or so of its checks fail in the original as well, and some vary from run to run. Judge a new build by comparing with it, not by expecting zero failures.

Do not run more than two scenes at once: each game takes about 5.3 GB of graphics memory at High. Four at once ran the PC out of memory, three at once made scenes time out. Give each at least 4 GB of Java memory (`-Xmx4g`). With 3 GB they fail with `OutOfMemoryError`. The released game uses 8 GB.

## Final build, 2026-12-30

Vulkan with Rust light and terrain (`c7868a72`), all 53 scene groups plus `library` and `glass`: **614 of 638 checks passed on the first run.** No failure is new. Every one was compared with the original game:

| Scene | Fails | In the original game |
| --- | --- | --- |
| `arts` | Polymorph does nothing | Same |
| `dungeon -Dtype=10` | The vault holds something rare | Same |
| `fiends1` | A mimic bites | Same |
| `guide_label` | The guide knows where everything comes from | Same |
| `habitat` | No animals in Golden Steppe. Some sheep and horses in the wrong land | Same, repeated on both with `-Dbiomes=5` and `6`. The baseline had stopped earlier for lack of memory |
| `hero` | Older saves' people, two buttons, features back to the middle | Same |
| `level cards title` | Health grew by ten and nothing else | Same |
| `mats armor` | Worn out clothes fall apart | Same |
| `nature hearts` | Content after the meal, two lines of hearts, wolves hunt sheep | Same |
| `places -Dkind=1` | Who holds it, and that it is free | Same |
| `road` | The last one gives up | Same |
| `routine village` | People around the square at noon | Same. Passed in one earlier run |
| `soft eyes` | Everything soft moves with the body | Same |
| `bares kit` | Stops: no person found to look at | Same, a fault in the test |
| `sounds` | Stops: needs a folder with the source code | Same. Run from a folder that holds `src`: 10 of 10 |
| `grave travel` | The hero falls | Varies. Repeated: 19 of 19 |
| `siege` | Stopped: the test expected every villager to belong to a town | Test corrected in `c76a936f`. Repeated: 10 of 10 |

The mesher moved to Rust after this run. The full set has **not** been repeated since. Meshes were compared with Java instead, and these scenes ran again on 78b11a14: `faces ground`, `library`, `glass`, `siege` on Vulkan and `start`, `keys` on OpenGL. All passed except `a blow hurts` in `faces ground`. That check also failed in the original and depends on chance: the scene then passed 3 of 3 times.

| Check | Result |
| --- | --- |
| `hp.RustCheck`, all generators, both ground styles | 1,080 chunks, 360 lit regions and 1,440 meshes, 0 different |
| `hp.LegacyTerrainCheck`, with Java and with Rust | 90 chunks match the released games |
| Planned buildings compared with 1.0.5 | 63 sets, all identical |
| `hp.WorldUpgradeCheck` | 4 old worlds and 1 new world saved and opened again. The original files did not change |
| `hp.StartupCheck` `StoryCheck` `EcologyCheck` `DungeonTest` `LargeTownCheck` `PlaceTest` | Passed |
| `Play glass`, `Play library` | 5 of 5 and 11 of 11. Glass also 5 of 5 on OpenGL |

## Not tested

- Play by hand, on either version.
- Sound by ear.
- Old saves from other players. Four test worlds passed.
- Vulkan in a visible window: vertical sync, resizing, full screen.
- The packaged Windows game and a real update.
- Hardware other than the development PC.
- The 71 scenes that `playtest.sh` leaves out unless named.

## Repeat it

Run at most two scenes at once on a PC with 32 GB of memory and a 12 GB graphics card.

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

The mesher moved to Rust after this run. Meshes were compared with Java instead, and these scenes ran again on 78b11a14: `faces ground`, `library`, `glass`, `siege` on Vulkan and `start`, `keys` on OpenGL. All passed except `a blow hurts` in `faces ground`. That check also failed in the original and depends on chance: the scene then passed 3 of 3 times.

| Check | Result |
| --- | --- |
| `hp.RustCheck`, all generators, both ground styles | 1,080 chunks, 360 lit regions and 1,440 meshes, 0 different |
| `hp.LegacyTerrainCheck`, with Java and with Rust | 90 chunks match the released games |
| Planned buildings compared with 1.0.5 | 63 sets, all identical |
| `hp.WorldUpgradeCheck` | 4 old worlds and 1 new world saved and opened again. The original files did not change |
| `hp.StartupCheck` `StoryCheck` `EcologyCheck` `DungeonTest` `LargeTownCheck` `PlaceTest` | Passed |
| `Play glass`, `Play library` | 5 of 5 and 11 of 11. Glass also 5 of 5 on OpenGL |

## After the mesher and the land moved to Rust, 2026-12-30

The full set ran again on Vulkan with `659d2a99`: 607 of 641 checks passed. No chunk fell back to Java. Scenes that did worse than in the run before were repeated:

| Scene | Finding |
| --- | --- |
| `sail build` | A fault in the test: it waited a number of steps, not for the ground. Corrected in `357f5654`, then 8 of 8 runs passed |
| `strip` | Depends on how the body falls. Failed in 3 of 6 runs with Java, 1 of 2 with Rust, and in the original |
| `summit`, kind 2 | `and fights` fails the same with Java, and in the original |
| `level cards title` | `strength hits harder` failed once by a hair and passed when repeated. `health grew by ten` fails in the original too |
| `habitat` | Needs more than the 4 GB of memory the tests give it, now and then. With 6 GB: 4 of 6 with Java and with Rust, as before |

The land (`4487cad7`) came after that run. With it these ran again: 10 scenes on Vulkan and 6 on OpenGL. New failures: none. The full set has **not** been repeated since.

| Check on `4487cad7` | Result |
| --- | --- |
| `hp.RustCheck` | 1,080 chunks, 480 world meshes, 128 meshes with every number a voxel can have, 3,276,800 places, 60 far tiles: 0 different |
| 1,600 chunks of `ECOLOGY` and `WILDS` against `659d2a99` | 0 different |
| `hp.LegacyTerrainCheck`, with Java and with Rust | 90 chunks match the released games |
| `hp.WorldUpgradeCheck` | 4 old worlds and 1 new world saved and opened again. The original files did not change |

## After buildings, streaming, movement and bodies moved to Rust, 2026-12-30

All 55 scene groups on Vulkan with `0513f7ab`: **609 of 636 checks passed.** No line says that Java had to step in. Three groups did worse than in the run before and were repeated:

| Scene | Finding |
| --- | --- |
| `fight2 pets` | `they keep up on a run` depends on chance. Failed in 1 of 2 repeats with Rust and in 1 of 2 with Java |
| `keys` | `Esc cancels` failed once, then passed 2 of 2 with Rust and with Java. It failed once in the original too |
| `level cards title` | `the phoenix rises once` failed once, and the two checks after it because the hero was dead. **Not explained.** 8 repeats with Rust and 8 with Java passed. The check now prints the hero's state |

| Check | Result |
| --- | --- |
| `hp.RustCheck bones` | 33 bodies, 23,100 frames, at most 4.5e-13 apart |
| `hp.RustCheck fights` | Every weapon, 204,000 frames, 3,028 attacks, at most 5e-14 apart |
| `hp.RustCheck swinging` | 21,000 frames of hair, capes and flesh, 42,000 blades and bullets, at most 1.2e-08 apart |
| `hp.RustCheck bodies`, 4 generators | 230,400 moves, 64,000 rays, 640 ways, 480 limp bodies: 0 different |
| `hp.RustCheck` for the world, `stream` | 0 different. 1,600 chunks match the build before |
| `hp.LegacyTerrainCheck`, with Java and with Rust | 90 chunks match the released games |
| `hp.WorldUpgradeCheck` on `c1d9bb70` | 4 old worlds and 1 new world saved and opened again. The original files did not change |
| `StartupCheck` `StoryCheck` `GripCheck` `EcologyCheck` `LargeTownCheck` `FrontierCheck` `ArmTest` | Passed |
| `hp.WindowCheck`, Vulkan in a visible window | Passed: waiting for the screen, resizing, minimizing, full screen at 2560x1440. One PC, NVIDIA |

**Found and fixed:** changing about 20,000 blocks in one frame stopped the game on Vulkan, because uploads were kept without a limit (`c1d9bb70`). `save`, `siege` and `glass` passed afterwards. The full set has not been repeated on `c1d9bb70`.

## After creatures, damage and items moved to Rust, 2026-12-30

All 55 scene groups on Vulkan with `a894a122`: **602 of 633 checks passed.** No line says that Java had to step in. Three groups did worse than in the run before and were repeated:

| Scene | Finding |
| --- | --- |
| `grave travel` | A fault in the test, now corrected. It struck before the robber's clothes were loaded, and somebody undressed may not attack. It failed 4 of 9 times with Rust and 1 of 5 with Java, then passed 8 of 8 |
| `guns limbs` | `Iron Pistol hits at a distance` failed once, then passed 2 of 2 with Rust and once with Java. Not explained |
| `siege` | Guards and raiders never met. Passed 2 of 2 afterwards |

The other failures are the known ones above.

| Check | Result |
| --- | --- |
| `MindCheck`, Rust against Java, 14 scenes with every creature, 200 things and 900 guarded blows | 13 scenes: every digit the same. `folk` differs from frame 92 on, as it does between two runs of one build |
| `hp.RustCheck`, all parts | 0 different |
| 1,600 chunks of `ECOLOGY` and `WILDS`, with Rust and Java, `hp.LegacyTerrainCheck` | Same as before, released worlds match |
| `hp.WorldUpgradeCheck` | 4 old worlds and 1 new world saved and opened again. The original files did not change |
| `StartupCheck` `StoryCheck` `GripCheck` `EcologyCheck` `LargeTownCheck` `FrontierCheck`, Rust unit tests | Passed |
| `settings`, `menus` | 23 of 23, 13 of 13 |
| Speed at 1440p, High, one run | Town 124 fps, land 179 fps, slowest 1% above 11.0 and 11.5 ms |
| `tools/windows_release.py --version 1.0.6`, on this PC | ZIP of 1,947,670,162 bytes, below the limit of 2 GiB. The game from it passed `--check` with Vulkan |

## LabPBR and the waters, 2026-12-31

- All 53 groups: **612 checks passed, 20 failed.** 1.1.0 had 605 and 24. 18 of the 20 failed in 1.1.0 as well. The other two belong to the dungeon keeper of type 10, which passed three times when repeated, while 1.1.0 failed once in three.
- New scenes `labpbr` 4 of 4, `beds` 6 of 6, `waters` 8 of 8 on seeds 1 and 5. `glass` 5 of 5, `library` 11 of 11. `settings` 22 of 25: the three look for the OpenGL button that is gone, as in 1.1.0.
- `LegacyTerrainCheck`: 290 chunks of the five released generators are unchanged. The numbers of the two newer ones come from a build of the untouched 1.1.0 source.
- `WorldUpgradeCheck`: one world of each kind of save (35, 36, 38, 39, 41) opened, saved and opened again as a copy. The originals did not change.
- A pack dropped into `art/packs` replaced a block without code. The smooth land shows the new grounds too.

## Living weather, 2026-12-31

All 53 groups with the materials and the weather together: **591 of 614 checks passed on the first run**, without `grave travel`, which stopped early and then passed 19 of 19. The failures, compared with the lists above and with a build of `facebf79`:

| Scene | Finding |
| --- | --- |
| `arts`, `hero`, `level cards title`, `mats armor`, `guide label`, `routine village`, `nature hearts`, `road`, `soft eyes`, `habitat`, `summit` kind 2, `places` kind 1 | Known, see above |
| `siege` | Some of 4 raiders are left, one guard fought. The same with `facebf79`, so not from the weather |
| `decor rooms` | **Open.** The Iron Cuirass is not put down, and the next checks count one thing too few. 2 of 11 runs with the weather, 0 of 10 without. Could not be repeated on purpose. The scene now prints what the player sees when it happens |

| Check | Result |
| --- | --- |
| Weather unit tests | 9 of 9 |
| `-DweatherProbe=true`, then `=again`, with the **packaged game** | Passed. Rain, snow and melting snow are the same after saving and opening, and after a new start of the program: at most 0.0036 apart in 4,893 to 10,077 columns |
| `weatherproof`: `storm`, `shelter`, `thaw`, `pages`, `survey` | Passed: 1 of 1, 7 of 7, 3 of 3, 22 of 22, 1 of 1 |
| `labpbr`, `beds`, `waters`, `glass`, `library` | 4 of 4, 6 of 6, 8 of 8, 5 of 5, 11 of 11 |
| `settings` | 22 of 25. The three look for the OpenGL button that is gone, as before |
| `LegacyTerrainCheck` | 290 chunks match the released games |
| `WorldUpgradeCheck` | Copies of worlds of version 35, 36, 38, 39 and 41 and one new world. The originals did not change |
| `StartupCheck` `StoryCheck` `LauncherCheck` `InstallerCheck` `GripCheck` `EcologyCheck` `MaterialCheck` `DungeonTest` `FrontierCheck` `PlaceTest` | Passed |
| Release ZIP | About 2,050,600,000 bytes, estimated from the test copy. The limit is 2,147,483,648 |

`LargeTownCheck` was not carried over to Rust and did not run.

**Found and fixed:** the packaged check failed because it asked for rain at a place that is so high that it snows there. It now looks for rain, snow and melting snow at places that have them. The game could also hang when it closed, with a process that could not be ended (also in 1.1.1): 10 stuck in a stress test before, 0 of 300 now.

## Gameplay checks, 2027-01-01

Checks that had failed since the Java version were gone through one by one on top of `facebf79`. Two were faults of the game and are repaired. The others were faults of the tests. All results below come from one build. Repeats are complete runs of the scene.

| Scene | Result | What was wrong |
| --- | --- | --- |
| `settings` | 23 of 23, twice | **Game:** the options crashed when an old settings file had OpenGL chosen, which only 1.0.6 offered. Such a file now means Vulkan |
| `guide label` | 19 of 19 | **Game:** the guide did not say where obsidian comes from |
| `arts` | 16 of 16 | Test: Polymorph was never told to attack |
| `hearts`, `mats armor` | 3 of 3, 21 of 21 | Tests: expected the old number of hearts in a line, and a blow from somebody already gone |
| `level cards title` | 39 of 39, twice | Test: expected ten health for a level instead of half a heart |
| `hero` | 13 of 13 | Test: old button names, and saves from before voices could be chosen |
| `places -Dkind=1 -Dlife=true` | 7 of 7 | Test: the dead of a shrine rise only after dark |
| `road` | 22 of 22, three times | Test: clothes stop part of a blow, so the robber was never below the 30% at which he gives up |
| `soft eyes` | 19 of 19, twice | Test: `eyes` left a stone wall standing in front of the hero. In `soft` he could then neither run nor be struck |
| `habitat`, also `-Dbiomes=5` and `-Dbiomes=27,0,15,20` | 6 of 6, 3 of 3, 6 of 6 | Test: counted before the sun was up and did not know lands 20 to 30. Golden Steppe has more than 400 animals in 30 tries |
| `bares kit` | 1 of 1, three times | Test: stopped when the game found no free spot for a robber at the first try |
| `fiends1` | 13 of 13, three times | Nothing. The mimic bites |
| `dungeon -Dtype=10` | 10 of 10, twice | Nothing |
| `sounds -Dsound=true` | 10 of 10 | Nothing. Without `-Dsound=true` or away from the source folder it cannot pass |
| `StartupCheck` `StoryCheck` `LauncherCheck` `InstallerCheck` | Passed | |

Two more were faults of the game. The owner approved both changes to how it plays:

- **Wolves, `nature hearts`:** a wolf stood still for the first 0.16 s of a bite while the sheep ran on. It now keeps running when it bites prey that flees. Other animals, and wolves that attack people, are as before.

  | Hunts of 30 s that end in a meal | Before | After |
  | --- | --- | --- |
  | 60 frames a second | 5 of 16 | 16 of 16 |
  | 20 frames a second | 0 of 8 | 8 of 8 |

  The scene gave up after 16 s, but 36 hunts took 10 to 22 s. It now waits 30 s. With the old wolves it still failed in 2 of 3 runs, with the new ones it passed 6 of 6.

- **Noon, `routine village`:** people went to the spots nearest their bed, and 19 of 43 spots are inside buildings. Around noon, half of those who choose a spot within 80 m of the square now choose one on the square. In a town of 42 people there were 18 to 26 around it in ten runs, before 13 to 19 in five. 17 are needed. As many people as before are in bed at night.

These scenes were played again with both changes and passed: `herd stock`, `fight2 pets`, `start fight1`, `mobs`, `mobs -Dseed=77`, `houses`, `quests`, `tame wild`, `feud toil visit`, `soft eyes`, `road`, `habitat`. `siege` (raiders are left over) and `folk choir` (the choir) fail one check each, with and without the changes.

**Together with the living weather of 1.1.2:** `nature hearts` passed 3 of 3 and `nature` 8 of 8, with `-Dhp.minds=off` 8 of 9 (once no sheep was caught in 30 s). `routine village` passed 4 of 4 with 20 to 24 people around the square. `weatherproof` passed `storm`, `shelter` (needs `-Dsound=true`), `thaw`, `pages` and `survey`. The scenes corrected above, `herd stock`, `fight2 pets`, `start fight1`, `mobs`, `houses`, `quests`, `feud toil visit`, `sounds -Dsound=true` and the four checks without a window passed too. `siege` and `folk choir` fail as before. Three scenes fail now and then, and two of them on `main` as well:

- `tame wild`: 2 of 8 runs of `main`, 8 of 13 with these changes. Companions wake the sleeping weaver or hydra, or it lies out of reach. None of the changed code runs there: no prey is near.
- `decor rooms`: the Iron Cuirass again, once in 13 runs. The item fits and is still held, but the game is not placing it.
- `level cards title`: strength 16 must hit 10 % harder than 10, but the blows scatter by more than that: 3 of 16 runs, also without the weather. `title` fails when more than six worlds of earlier runs are left in `test-home`, also on `main`.

The other scene groups were not played again on this build.

## Damaged villager voices, 2026-12-30

The owner heard villagers that were far too loud and distorted. `res/voices/m3.qoa` and `w3.qoa`, used by about two in five villagers, were 15 dB louder than all others and full of samples at the limit. They were already so in 1.0.5. The files had been packed wrongly. The unpacking is right.

Both were packed again with `engine.audio.Qoa.pack` from the clean recordings of the same length, each line at the volume of the other villagers. Texts and times are unchanged.

| Check | Before | After |
| --- | --- | --- |
| Loudness of a line, other villagers about -22 LUFS | -6 to -8 | -22 to -25 |
| Samples at the limit, both voices | 195,094 | 0 |
| Offline speech recognition hears the written line | 0 of 40 | 26 of 40. The sound voice `m1` gets 16 of 20 |

`hp.StoryCheck` now refuses a recording that is too loud or cut off, in all 14 voices. It refuses the old files.

## Not tested

- Play by hand, on either version.
- Sound by ear.
- Old saves from other players. Four test worlds passed.
- A real update from one version to the next, and the release step on GitHub's machine.
- Hardware other than the development PC.
- The 71 scenes that `playtest.sh` leaves out unless named.

## Repeat it

Run at most two scenes at once on a PC with 32 GB of memory and a 12 GB graphics card.

# Regression test results

The original game's results at `f389fbf6` on 2026-12-29. After every engine change, run the same tests and compare. Development PC as in the [performance baseline](PERFORMANCE_BASELINE.md).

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

The standard `playtest.sh` set has 52 groups. **The full run is still in progress**, so there is no complete baseline yet. A first attempt with four scenes at once ran the PC out of memory and timed out. Those results were discarded.

First results of the second run, three at a time:

| Scenes | Result |
| --- | --- |
| `start fight1` | 14 of 14 passed |
| `keys` | 12 of 13 passed. One failure, not yet investigated |
| `pace` at full resolution | 2 of 3 passed. The town ran at 85 fps, below the goal of 90 |

## Not tested

- Play by hand, on either version.
- Sound by ear.
- Old saves from real players (`hp.WorldUpgradeCheck`).
- The packaged Windows game and a real update.
- Hardware other than the development PC.
- The 71 scenes that `playtest.sh` leaves out unless named.

## Repeat it

Run at most three scenes at once on a PC with 32 GB of memory. Each needs about 5 GB.

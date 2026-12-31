# Parity checklist: the Java game and the Rust game

The goal is a game that needs no Java at all, with everything the Java game has. The Java sources in `src` stay as the reference until every row here is proven.

## How the move is done

1. **Translate.** `tools/port/Port.java` reads the Java sources with the compiler's own parser and writes them as Rust into `game/src`, keeping names, comments and arithmetic. So the first Rust version is machine-translated, not rewritten. It behaves like the original because it is the original, line by line. It is not yet the Rust one would write by hand.
2. **Write by hand** what Java or its libraries did: `game/rt` (strings, lists, numbers, threads, files, errors with Java's behavior), window, sound, pictures, drawing of text and shapes, start window, updates.
3. **Prove.** The same checks run in both versions (below), and generated files are compared byte by byte.
4. **Freeze.** From then on `game/src` is the source and is improved by hand. The translator and the Java build go.

Fixes to translated code belong in `Port.java`, `tools/port/hand` or `tools/port/tests.py` until step 4: running the translator again overwrites `game/src`.

## How each part is proven

| Proof | What it compares |
| --- | --- |
| **Assets** | The 949 generated files of a first start (painted textures, sculpted models): Rust against Java, byte by byte |
| **Scenes** | `test/Play.java` plays the real game with keys and mouse and checks what happens. Its translation plays the Rust game. Same scenes, same checks, results side by side |
| **Checks** | The other tests in `test`, translated the same way |
| **Pictures** | The same place, seed and time in both |
| **Files** | Worlds, options and graphics settings written by one version and read by the other |
| **Hand** | The owner plays it |

A row is **proven** only when its proof has run and agreed. **Runs** means it works in the Rust game but was not compared. **Open** means it is missing or a stand-in.

## Status

As of 2026-12-31, branch `feature/rust-game`. The converter has no gaps left in the game itself, and no place in `game/src` outside the checks stops with "not yet". Step 3, proving, is under way. Step 4, freezing, has not begun.

| Part | State | Proof |
| --- | --- | --- |
| Generated textures and models | Proven, two small differences | Assets: 946 of 948 the same byte for byte. `blocks.bin` differs in edge pixels of one window glass layer, `model_hair0.bin` in a few vertices. The model `bare1true` differs between two Java runs too |
| World generation, all generations | Proven | `LegacyTerrainCheck` against 1.0.4 and 1.0.5, `EcologyCheck`, `FrontierCheck`, `RiverTest`, `OreTest`, `IsleTest`, `GenTest` with pixel-identical maps |
| Places, dungeons, summits | Proven | `PlaceTest`, `DungeonTest`, `SummitTest`: no differing line. `TownTest` stops with the same error in both |
| The six puzzles | Proven to be solvable | `RealmPlay vault` for all six families, with saving and loading in the middle |
| Saves | Proven | `WorldUpgradeCheck`: four old worlds and a new one open, save and load again, originals unchanged |
| Movement, animation, grips | Proven | `StrideTest`, `GripCheck`, `LegTest`: no differing line. `ArmTest`: four lines differ by 0.1 mm |
| Models from files | Proven | `ModelTest`: same shapes. The pictures inside the files are packed differently |
| Story and quests | Proven | `StoryCheck`, scene group `quests` |
| Combat, magic, creatures, people, building, crafting, menus | Proven by scenes | See below |
| Start window, update check, installer | Runs | `StartupCheck`, `LauncherCheck`, `InstallerCheck`. A real update from start to end was not tried |
| Memory | Proven | Closed worlds are let go. Objects after five worlds: 1,562 MB, Java 1,502 MB |
| Packaged game without Java | Runs | `tools/rust_package.sh`. It passed its own check |
| Pictures of the same place | Open | Only a few were compared by eye |
| Files written by one version and read by the other | Open | |
| Frame times | Open | |
| Played by hand | Open | The owner |

### Scenes

All 53 groups of `playtest.sh` were played in Rust with Vulkan at 960 x 540: 602 checks passed, 30 failed, and nothing crashed. Every group with a failure was also played in Java.

@@SCENES@@

## Differences that will stay

- Vulkan only. OpenGL ended with the Java version.
- Two tables count as equal when they hold the same, as in Java. Until 2026-12-31 the Rust game compared them by identity.
- An emoji splits into one sign in Rust and two halves in Java.

## Left

1. The open rows above.
2. A real update from an installed Java version. Versions 1.0.5 and 1.0.6 only accept a package with `app/hollowpeak.jar` and `runtime/bin/server/jvm.dll` in it, so the first Rust release needs small stand-in files with these names.
3. `package.sh`, `tools/windows_release.py` and the workflows still build the Java game.
4. Freeze the translation, then the renderer features of the requirement in `PROGRESS.md`, LabPBR first.

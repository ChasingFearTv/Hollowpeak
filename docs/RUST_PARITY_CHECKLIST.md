# Parity checklist: the Java game and the Rust game

The goal is a game that needs no Java at all, with everything the Java game has. The Java sources in `src` stay as the reference until every row here is proven.

## How the move is done

1. **Translate.** `tools/port/Port.java` reads the Java sources with the compiler's own parser and writes them as Rust into `game/src`, keeping names, comments and arithmetic. So the first Rust version is machine-translated, not rewritten. It behaves like the original because it is the original, line by line. It is not yet the Rust one would write by hand.
2. **Write by hand** what Java or its libraries did: `game/rt` (strings, lists, numbers, threads, files, errors with Java's behavior), window, sound, pictures, drawing of text and shapes, start window, updates.
3. **Prove.** The same checks run in both versions (below), and generated files are compared byte by byte.
4. **Freeze.** From then on `game/src` is the source and is improved by hand. The translator and the Java build go.

**Step 4 is done: since the material work after 1.1.0, `game/src` is edited by hand and the translator must not run again.** Before that, fixes to translated code belonged in `Port.java`, `tools/port/hand` or `tools/port/tests.py` until step 4: running the translator again overwrites `game/src`.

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
| New player character | Played and approved by the owner on 2027-01-01 | Not in the Java game. `Play newbody`, both bodies, all choices of the editor, half of the grown villagers. The old body is the reference and stays behind a switch. See [Player character](PLAYER_CHARACTER.md) |
| Models from files | Proven | `ModelTest`: same shapes. The pictures inside the files are packed differently |
| Story and quests | Proven | `StoryCheck`, scene group `quests` |
| Combat, magic, creatures, people, building, crafting, menus | Proven by scenes | See below |
| Start window, update check, installer | Runs | `StartupCheck`, `LauncherCheck`, `InstallerCheck`. On 2026-12-31 a copy labelled 1.1.0 was offered 1.1.1 by GitHub, then updated itself from a rebuilt 1.1.1 ZIP read from disk: verified, unpacked, swapped, restarted to the menu, a file of the player kept. The download from GitHub itself was not tried |
| Memory | Proven | Closed worlds are let go. Objects after five worlds: 1,562 MB, Java 1,502 MB |
| Packaged game without Java | Runs | `tools/rust_package.sh`. It passed its own check |
| Pictures of the same place | Compared | 233 pairs from the scenes, average brightness 130.3 and 131.0. The 20 pairs that differ most or show most were looked at: clouds, chance and loading differ, nothing else was seen |
| Files written by one version and read by the other | Proven | `SaveCopy`: 27 worlds, two of them with chests, options and graphics settings opened and saved in both. All files are the same byte for byte once unpacked |
| Frame times | Same | `Play pace`, see below |
| Lasting changes | Proven | `RealmPlay keep`: door, blocks, chest, bag and 41 people the same after a long way and after a restart |
| Played by hand | Open | The owner |

### Scenes

All 53 groups of `playtest.sh` were played in Rust with Vulkan at 960 x 540: 602 checks passed, 30 failed, and nothing crashed. Every group with a failure was also played in Java.

| What failed in Rust | What came of it |
| --- | --- |
| Most of the 30 | The same check fails in Java |
| `worlds`, `memory climb cave` | Faults of the Rust game, repaired: worlds with guards or pets in them were kept in memory, and the memory figure counted more than Java's does. Both pass now |
| `mobs` with seed 77 | A fault of the check. A new world stays quiet for 50 seconds, and Rust loads in fewer frames, so the check ended before the first enemy could come. Counted over 20,000 tries (`Play risers`), 1,450 enemies came by night in Rust and 1,478 in Java. The check no longer waits, and passes in both |
| `herd stock` | Chance: Java fails it too now and then. Counted (`Play honey`): the same 12 of 12 and 6 of 12 bears take the honey in both |
| `habitat` | The same check fails in Java, with other numbers of animals |

Most checks that failed in both versions were faults of the tests and are corrected since. See [Gameplay checks](REGRESSION_TEST_RESULTS.md#gameplay-checks-2027-01-01). Two things differ from Java on purpose, as the owner decided: wolves catch fleeing prey more often, and more people meet on the square at noon.

### Speed

GeForce RTX 4070 Ti, 2560 x 1440, High, full resolution, Vulkan in both, seed 1337, three runs each in turns with nothing else running:

| | Java | Rust |
| --- | --- | --- |
| Town | 112 to 113 fps, slowest frame 13.0 to 13.9 ms | 114 to 116 fps, 11.6 to 13.3 ms |
| Open land | 162 to 163 fps, slowest frame 12.2 to 33.2 ms | 161 to 165 fps, 11.2 to 11.7 ms |
| Processor time in a frame, town | 2.1 to 2.4 ms | 3.2 to 3.3 ms |
| A world opens | 1.4 to 2.0 s | 1.3 s |

The graphics card sets the pace in both, so the move alone does not raise the frame rate. The higher processor time in towns is spread thinly over reference counting and list locks. It is the first thing to improve by hand after freezing.

## Differences that will stay

- Vulkan only. OpenGL ended with the Java version.
- Two tables count as equal when they hold the same, as in Java. Until 2026-12-31 the Rust game compared them by identity.
- Regional voices (`m3`, `w3`) have no songs in `res/sing`. These people sing and hum with the voices of `m1` and `w1` (`Choir::tune`, checked by `StoryCheck`). The original asks for the missing files: these people stay silent, and a village song that one of them should begin never starts.
- An emoji splits into one sign in Rust and two halves in Java.

## Left

1. The open rows above.
2. AMD and Intel graphics cards.
3. Freeze the translation: `game/src` becomes the source, the converter goes. Then the renderer features the owner asked for, LabPBR first.

Done since: `tools/windows_release.py` and both workflows build and check the Rust game without Java. A copy of an installed 1.0.5 was updated with the finished ZIP. The package keeps two stand-in files for this (`app/hollowpeak.jar`, `runtime/bin/server/jvm.dll`), because versions up to 1.0.6 refuse an update without them. Their updater also closes the output of the game it starts, so the game must never fail when it cannot print.

## Perks of the Veil · native expansion

The [70 new cards](PERKS_OF_THE_VEIL.md) follow the original 126 IDs. The deck still saves by name. New guardians use six Blender meshes under `art/models/spirits` and the existing spectral shader.

- `Play veil cards` passed 42/42 checks, including all paintings, save round trips, representative perk triggers and six guardian powers with cooldowns. Journal and combat captures were reviewed at 1280 × 720.
- `WorldUpgradeCheck` saved and reopened four disposable copies of Frontier worlds and one new world. Startup, Story, Launcher and Installer checks passed.
- All 28 shader programs compiled. The weather tests passed all 480 forecast vectors. The packaged preview and restart probes passed, as did 240 frames of the installed executable with an isolated profile.
- The 64 passive effects have not all been exercised individually or tested in every combination. Full balance testing remains open.
- The guardians have bones since 2027-01-01 (`wraith.rs`, `tools/guardians.py`): `Play guardians` passed 19/19 with arms, hands, cloth and a blow of their own, and the colours of their models. Judged from pictures at 1600 × 900; not yet by eye in motion.

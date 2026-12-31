# Handoff, 2026-12-30

> From before the whole game moved to Rust. For the state since 1.1.0 read the [parity checklist](RUST_PARITY_CHECKLIST.md).

For whoever continues the Rust and Vulkan work, with any assistant. Read this, then [HOLLOWPEAK_RECOVERY_PROGRESS.md](HOLLOWPEAK_RECOVERY_PROGRESS.md), which holds the milestones, how each system works and the owner's decisions.

## Where it stands

| | |
| --- | --- |
| Branch | `recovery/feature-preservation` in the worktree `C:\Users\marti\hollowpeak-recovery`, from `f389fbf6` (1.0.5). Game code ends at `909c75f5` |
| Shared? | The owner played the test copy on 2026-12-30 and asked for it on `main`, as 1.0.6. The `archive/*` tags exist only on this PC |
| Playable copy | `dist/Hollowpeak-1.0.6-Test`, not in Git: the real release package from `8e6802e4` and its ZIP. `Play the test.cmd` gives it worlds and settings of its own. Starting `Hollowpeak.exe` directly uses the player's real ones. The owner played it: it plays well, but some villagers were loud and distorted. Repaired in `909c75f5`, which this copy does not have |
| Other checkouts | `C:\Users\marti\hollowpeak` holds the owner's uncommitted documents and pictures. `hollowpeak-native` and `hollowpeak-textures` are other work. None of it was changed |

Done in Rust: world generation, distant land, chunk meshes, chunk storage, streaming, saves, collision, movement, path-finding, skeletons, fighting moves, soft bodies, hit tests, creatures with their minds and fights, damage, things on the ground. Vulkan draws the whole game. The packaged game starts with it and falls back to OpenGL.

Steps 1 to 5 are finished. What stays Java for now is in [the progress file](HOLLOWPEAK_RECOVERY_PROGRESS.md#rust-systems-of-the-game).

## What is open

1. **Watch the release of 1.0.6**: the build on GitHub, the ZIP with its checksum, and an update from 1.0.5.
2. After Rust: bigger cities, the other bunker kinds and more puzzles, in Rust only.

Loose ends:

- `the phoenix rises once` failed one time out of 17 and is not explained. The check prints the hero's state now.
- The slowest 1% of frames on open land went from about 11 to 13 ms.
- The full set of scenes last ran on `a894a122`. After it only the choice of renderer and one test changed.
- Rays, hit tests and the fighter are slightly slower in Rust than in Java, because each call copies its numbers.
- Not tested: the repaired voices by ear, AMD and Intel cards, long sessions, an update from 1.0.5, the release step on GitHub.

## What the owner has set

- The game stays as it is: gameplay, assets, world and full view distance. It gets a new engine, not a remake.
- Rust first, new world content afterwards. Steps 1 to 5, then stop.
- `main` and publishing wait for the owner's test and approval. A push to `main` that touches the game releases it to all players, and a ready pull request can merge by itself.
- Old worlds may stop working, but their files are never damaged.
- Do not import Material Library V2. `asset_import/` is not committed.

ItzAngel90's code is reused in `core/`, with credit. The owner decided on 2026-12-30 that the release does not wait for them.

## Build and test

```bash
cd /c/Users/marti/hollowpeak-recovery
(cd core && ~/.cargo/bin/cargo build --release --offline)
PATH="$HOME/.cargo/bin:$PATH" bash vulkan/build.sh
bash dist/handoff/setup.sh /c/some/new/empty/folder   # test workshop, about 20 seconds
```

The setup script was tried and works on this PC. It prints the folder, called `N` here. The scripts in it:

| Script | What it does |
| --- | --- |
| `build.sh` | Compiles the Java code and tests into `N/new`. Copy `out`, `out-test` and the libraries into a build folder such as `N/rs` before running scenes |
| `rc.sh <parts>` | Compares Rust with Java: `blocks smooth voxels land rivers bones swinging fights`, `bodies:0123`, `stream:0123` |
| `verify.sh <parts>` | The same, plus the released worlds of 1.0.4 and 1.0.5 |
| `re.sh rs <tag> <rust or off> <times> <scene>` | One scene on Vulkan. `reg.sh` does it on OpenGL |
| `mind.sh <build> <tag> <rust or off>`, `minds.sh <a> <b>` | Records what creatures and things do in 14 scenes, and compares two recordings. `X="-Dhp.minds=off"` lets Java think. Scene `folk` differs from frame 92 on between any two runs |
| `scenes-rs.sh` | All 55 scene groups, about 15 minutes. It skips those that already have a result |
| `pace.sh rs <tag> rust` | Frame times. Set `X="-Dpreset=2 -Drt=1 -Dfull=true"` first and run nothing else |
| `j2r.sh` | Translates dense Java into a first draft of Rust |

Earlier results are in `dist/handoff/logs`. `hp.WindowCheck` tests Vulkan in a window that can be seen.

## Traps

- Folders inside `N/assets` are links to the real game files. **Never delete that folder recursively.** Remove the links first.
- Two games at once at most. More has used up the memory of this PC.
- The pictures in this worktree are Git LFS placeholders. Use `N/assets`. A game in `dist/<name>/app` reads the pictures of the project beside it, which is why the test copy calls that folder `game`.
- When a Rust function changes its meaning, raise the version in `core/src/lib.rs` and `src/hp/Core.java`, and change the Java version beside it as well.
- The words "with Java" in a log mean that Rust gave up on something. That should not appear in play.
- Many files have Windows line endings. Keep them.
- `rustfmt` and `gh` are not installed.

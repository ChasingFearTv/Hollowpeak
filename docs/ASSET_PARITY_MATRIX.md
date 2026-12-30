# Asset parity matrix

Original: `main` at `f389fbf6`. Port: `integration/native-on-main` at `29ace47c`. Audited 2026-12-29.

## Result

**No asset has been lost.** Every file in `res`, `art`, `sources`, `package`, `lib`, `src` and `test` on `main` is byte-identical on `integration/native-on-main`. That covers 6,859 files. `experimental/renderer-optimization` differs only because it began before recent work on `main`.

**The port uses only part of them.** Unused does not mean unneeded: never delete an asset because the port does not load it.

## What the game uses

| Asset | Files | Original reader | Port | Port status |
| --- | --- | --- | --- | --- |
| Block and ground pictures | `art/blocks`, 99 | `Art`, `Surfaces` | Converted by `Bake.java` to `materials.hp3` | Preserved, different |
| Material pictures | `art/materials`, 64 | `Surfaces` | Same pack | Preserved, different |
| Shared prop materials | `res/surfaces.png` | `PropMaterial`, `surfaces.comp` | None | Missing |
| Models | `art/models`, 375 GLB | `Models`, `Gear`, `Furniture`, `Cast` | 10 furniture models through `Furnish.java`. Others appear only as icons | Partial |
| Model skeletons | `art/models`, 159 `.skin` | `Models` | Only through the exported creatures | Partial |
| Creatures and hero | Sculpted in code, plus models | `Cast`, `Herd`, `Beasts` | 17 kinds and the hero, with sampled animation | Partial |
| Movement clips | `res/moves`, 83 | `Moves`, `Motion` | Not loaded | Missing |
| Bodies and hair | `res/bodies` 6, `res/hair` 5 | `Body`, `Hair` | Exported with the hero | Partial |
| Weapons and armor from pictures | `res/gear`, 14 | `Relief`, `Suit` | Through exported gear and icons | Partial |
| Item pictures | `art/items`, 131 | `Art` | `icons.hp2` | Preserved, different |
| Perk paintings | `art/cards`, 123 | `CardArt` | None | Missing |
| Enchantment pictures | `art/enchantments`, 20 | `Art` | None | Missing |
| Effect pictures | `art/effects`, 42 | `Fx` | None | Missing |
| Interface pictures | `art/gui`, 19 | `Art`, `Ui` | Slots and icons only | Partial |
| Sound effects | `res/sounds`, 984 | `Sounds` | 294 recordings, `effects.hp1` | Partial |
| Songs | `res/sing`, 160 | `Choir` | None | Missing |
| Voices | `res/voices`, 14, with subtitles | `Voices` | None | Missing |
| Shaders | `res/shaders`, 41 | `Gpu` | Four rewritten WGSL shaders | Partial |
| Fonts | Drawn by `Ui` at startup | `Ui` | `ui_pack.rs` | Preserved, different |

`art/reference` (concept pictures) and `sources` (originals and recordings) are not loaded by either game. Both must be kept.

## Git LFS

Nearly 8,000 files on `main` are stored in LFS. A checkout made without LFS holds small text pointers instead. Run `git lfs pull` before building.

## Rules for the migration

1. The files in `art` and `res` stay the single source. Converted packs are temporary and never committed.
2. Under the recommended strategy, the Java loaders keep reading them. The Vulkan renderer receives the same textures and meshes that OpenGL receives, so names, UVs, skeletons and materials do not change.
3. Replacing any asset needs the owner's approval.
4. The procedural Material Library V2 was rejected by the owner and must not be imported.

## How to verify

| Check | Confirms |
| --- | --- |
| `git diff --stat origin/main -- art res sources` | Nothing changed or disappeared. Expect no output |
| `engine.anim.MaterialCheck` | Models, materials and UVs |
| `hp.GripCheck` | Held weapons and tools |
| `hp.StoryCheck` | Voices and subtitles |
| `hp.StartupCheck` | Missing or pointer files are reported |

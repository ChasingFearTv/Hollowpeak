# Early beta policy

Set by the maintainer on 2026-12-29. **Compatibility with existing beta worlds is not required.** This replaces earlier instructions to keep old worlds and saves working, including those in `native/` on the Rust branch. It covers the Rust and Vulkan migration and all world-generation work.

Players are expected to start new worlds after major engine or generation updates.

## What this allows

Save formats, chunk size and storage, world height, block and item registries, seeds, noise, biomes, terrain, structures and lighting may all be redesigned. Do not reject a real improvement only because it breaks old worlds, and do not spend significant time on converters or legacy generators.

Support the change with reasoning, tests or measurements. This is not a reason to rewrite things that work.

## What still applies

- **Never damage a player's files.** If a world is incompatible, detect it, explain that a new world is needed, leave the files unchanged and let the player create a new one. Never delete or silently convert.
- **Never load an incompatible world as if it were current.** Raise the relevant version when a format or generator changes.
- **Keep gameplay.** Preserve or improve existing features. Document intended removals and ask the maintainer before a substantial gameplay change.
- **New worlds must be dependable.** They must generate the same way from the same seed, save, reload and survive a crash during saving.

## Long-term goals to keep possible

These are **future goals, not current features**. They do not need to be built now, but a redesign should not make them impractical. If one would, raise it with the maintainer first.

| Goal | What to protect now |
| --- | --- |
| Safe modding | Stable, versioned content IDs and clear module boundaries, so mods can later run in a sandbox (WASM is the planned route) without access to a player's files |
| Physics, including moving player-built ships, vehicles and machines | Collision and block storage that are not tied to one fixed world grid |
| Ray tracing | Always optional. The game must look good and run well without it |
| AI upscaling and frame generation, such as DLSS | Always optional. Rendering resolution separate from display resolution, with depth and motion data available |
| VR | Camera, input and interface not tied to one flat screen |
| Mobile | Scalable quality, memory use and input. Optimized separately, without lowering PC quality |

DLSS-style upscaling is a graphics option. The rule against depending on AI services or AI-generated content while the game runs still applies.

Report native frame rates separately from upscaled or generated ones.

## Versions a world should record

Game, save format, world generation and registry, each separate, plus structure generation where useful. None may depend on the graphics backend.

The native game records all of them in the save header. See [SAVE_VERSIONS.md](SAVE_VERSIONS.md) and raise the matching number with every breaking change. The Java game on `main` records its save format and terrain generation, but not its registries.

## Before the Rust version moves to `main`

It must build, launch on Windows and pass Vulkan validation without critical errors. New worlds must generate, stream, save and reload correctly, with supported gameplay preserved. Performance must be measured, incompatible saves handled safely, and packaging, updates and CI working. No known critical crash or unbounded memory growth may remain. Loading old beta worlds is **not** a requirement.

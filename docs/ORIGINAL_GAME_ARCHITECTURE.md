# Original game architecture

What the engine migration must keep working. Source: `main` at `f389fbf6` (v1.0.5). The game is Java 25 with OpenGL 4.6.

## Layers

| Layer | Folder | Size | Role in the migration |
| --- | --- | --- | --- |
| Game | `src/hp` | 146 files, 19,323 lines | **Stays as it is.** Rules, content, creatures, world, menus, saves |
| Engine | `src/engine` | 57 files, 3,438 lines | Drawing, window, animation, combat timing, physics, sound |
| Shaders | `res/shaders` | 41 files, 1,359 lines | Kept as the source for both renderers |
| Libraries | `lib` | LWJGL 3.4.1 | Window, OpenGL, OpenAL, image loading |

Lines are dense, often holding several statements. Line counts understate the amount of code.

The engine must not depend on the game. `starter.sh` checks this by compiling the engine alone.

## Where OpenGL is used

| Place | OpenGL calls | Purpose |
| --- | --- | --- |
| `engine/gfx/Renderer` | 172 | The frame |
| `engine/gfx/Gpu` | 62 | Shaders, textures, buffers, timing |
| `engine/gfx/Voxels` | 35 | World data for ray tracing |
| `engine/gfx/Scene` | 31 | Terrain geometry |
| `engine/ui/Ui` | 22 | Interface |
| `engine/gfx/Bodies`, `Fx`, `Paint`, `engine/core/Window` | 19 | Characters, particles, noise textures, context |
| `src/hp`: `Startup` | 4 | Reads the graphics card's name and memory |
| `src/hp`: `Atlas`, `CardArt`, `Caverns`, `Grounds`, `Hud`, `Surfaces`, `Textures` | 14 | Uploads painted textures |

**This is the seam.** Replacing what is behind `engine.gfx` and `engine.ui`, and moving the 18 game calls behind it, changes the graphics API without touching gameplay.

## What the game asks of the renderer

| Interface | Used for |
| --- | --- |
| `scene.add`, `force`, `remove`, `beginFrame` | Terrain and buildings, within an upload budget |
| `bodies.draw` | Characters, creatures, tools and dropped items |
| `fx.add`, `glow` | Particles and moving lights |
| `vox.upload`, `setLights`, `palette`, `forget` | Voxels for ray-traced light |
| `ui.*` | HUD and menus |
| `icon`, `portrait`, `screenshot` | Item pictures, the hero in menus, captures |
| `sky`, `cam`, `mist`, `tread`, `cut`, `Quality` | Atmosphere, camera, grass, resets, settings |

## Frame order

Culling and shadows, surfaces in two passes with occlusion, sky, clouds, fog, ambient occlusion, ray tracing, lighting, water and particles, then anti-aliasing, bloom and interface. It is already driven by the GPU: compute shaders decide what to draw. The renderer uses 27 shader programs.

## Threads

OpenGL, simulation, edits and saving run on the main thread. `engine.core.Jobs` workers generate and mesh terrain and build models. Workers never call OpenGL.

## Behavior that must not change

- `Mover` for movement, `Fighter` and `Style` for attack timing, `Motion` and `Pose` for animation.
- World size, voxel layout and the three terrain generations: Classic, Frontier and Ecology.
- Saves: `player.dat`, `world.dat`, `decor.dat`, `home.dat`, `pets.dat`.
- The names of settings in `graphics.txt` and `options.txt`.
- View distance, as listed in the [recovery plan](MIGRATION_RECOVERY_PLAN.md#acceptance-criteria).

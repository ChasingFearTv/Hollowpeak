# Rust and Vulkan architecture

**Part 1 describes the port as it is. Part 2 is a proposal that needs the owner's approval** and a successful trial. See the [recovery plan](MIGRATION_RECOVERY_PLAN.md).

## Part 1: the existing port

Source: `native/` on `integration/native-on-main` at `29ace47c`. About 18,300 lines of Rust.

```text
hollowpeak.exe (Rust)                 java.exe (worker process)
  window, input, gameplay, sound        original terrain generator and mesher
  wgpu renderer, WGSL shaders   <--->     |  direct calls
  own save format               pipe      v
                                        kernels.dll (Rust terrain kernels)
```

- The game runs in Rust. Java only supplies terrain and buildings.
- Original art is converted beforehand into packs such as `materials.hp3` and `hero.hp1`.
- Drawing uses the `wgpu` 24 library on Vulkan with its default device features, and four rewritten shaders.
- `kernels.dll` is called from Java and is the most reusable part.
- `bridge.ps1` creates a modified copy of `Gen` and `Mesher` by replacing source text. It stops with an error if the original changes, so it is safe, but it is hard to maintain.

## Part 2: proposed target

```text
Hollowpeak.exe (Java)
  src/hp            the original game, unchanged
  src/engine        animation, combat, physics, sound: unchanged
  engine.gfx        same methods, two implementations
     |-- OpenGL     existing renderer, kept until Vulkan matches it
     |-- Vulkan  -> hollowpeak_engine.dll (Rust)
                      Vulkan renderer
                      terrain and meshing kernels
```

### Principles

1. **One game.** Gameplay exists once, in Java.
2. **Both renderers run the same game,** so pictures and speed can be compared directly.
3. **Few, large calls across the boundary.** Java fills shared memory for characters, particles and interface, then makes a handful of calls per frame. Never one call per object.
4. **Reuse the original shaders.** Compile the existing GLSL for Vulkan instead of rewriting it.
5. **Java can always fall back.** If the library fails to load, the game uses OpenGL and says so.

### Changes the shaders need

| OpenGL habit | Vulkan needs |
| --- | --- |
| Loose `uniform` values, about 24 names | Push constants or a small buffer |
| One numbering for textures, another for buffers and images | One combined numbering per set |
| `gl_VertexID`, `gl_InstanceID`, `gl_BaseInstance` | `gl_VertexIndex`, `gl_InstanceIndex`, which already includes the base |
| Lower-left origin, with reversed depth from 1 to 0 | Flipped viewport. The depth range already fits |
| Global `glMemoryBarrier` calls | Explicit barriers for each resource |

No shader was compiled for Vulkan during this audit, because no compiler is installed. That is the first task of the trial.

### Choice of Vulkan library

**Proposed: `ash`,** which exposes Vulkan directly. The original renderer depends on drawing with a GPU-written count, many bound textures and exact control over memory and barriers. Keep `wgpu` if the trial shows it can run the original shaders and these features. Decide with the port's author.

### Trial: go or stop

| Question | Go if |
| --- | --- |
| Do the original shaders compile? | All 27 programs, with mechanical edits only |
| Does the picture match? | One terrain scene looks the same as OpenGL at the same camera |
| Is crossing the boundary cheap? | Under 0.3 ms per frame with a busy town's characters |
| Does the window work? | Resize, minimize, full screen and device loss are handled |

These limits are proposals, not measurements.

### Risks

| Risk | Answer |
| --- | --- |
| A Rust crash ends the whole game | Validate at the boundary, test with Vulkan validation, save as often as today |
| Two renderers to maintain | Freeze OpenGL features during the work. Remove it only with approval |
| Driver differences | Test on NVIDIA, AMD and Intel before release |
| Little gain in frame rate | Expected on fast cards. See the [baseline](PERFORMANCE_BASELINE.md). Fix processor stalls in parallel |

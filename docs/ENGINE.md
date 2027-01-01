# The engine

The code is in two layers. `src/engine` is the engine: it knows nothing about Hollowpeak and can carry another game. `src/hp` is Hollowpeak itself.
`examples/Starter.java` is a complete small game made with the engine alone. It is the best place to begin something new.

| Command (Git Bash, in the project folder) | What it does |
| --- | --- |
| `./b.sh` | Builds the game and the tests. No output means no errors. |
| `./starter.sh` | Plays the starter game. `./starter.sh test` lets a script play it and checks the outcome. |
| `./playtest.sh` | Plays every scene of Hollowpeak by script, four hidden windows at a time, and lists what failed. |
| `./playtest.sh "craft save"` | Plays only these scenes. |
| `./check.sh "guide" "label"` | The same with full output. |
| `./views.sh "name:B1,g+1.7,0,40,-8,.42"` | Takes a picture of a place: land type 1, 1.7 m above ground, looking 40° right and 8° down, time of day .42. |
| `./run-test.sh ShaderCheck` | Compiles every shader and reports errors. |
| `./shoot.sh name ...` | Photos of characters, armor and weapons in a studio. |
| `./reel.sh` | Pictures of arm movements in first person, several moments each. |
| `./sounds.sh` | Makes the sounds in `res/sounds` from the recordings in `sources/sounds`. |
| `./run-test.sh hp.Names` | Writes `art/names.txt`: what pictures and models may be called. |
| `./package.sh` | Makes the game to double-click: `dist/Hollowpeak/Hollowpeak.exe`. |

## Conventions

- Metres and seconds. `y` is up. Positions are doubles; the graphics card only sees positions relative to the camera, so worlds may be endless.
- Camera and player: yaw 0 looks towards −z, turning right is positive. Bodies: yaw 0 faces +z, so a body looks along `(sin yaw, cos yaw)`.
- Rotations are quaternions `{x, y, z, w}`, see `Q`.
- Depth is reversed: 1 is near, 0 is infinitely far.
- Colours in Java are `0xRRGGBB`. `MeshWriter` stores them the other way round, so pass them through `hex()` there.

## Packages

| Package | Classes |
| --- | --- |
| `engine.core` | `Window` (window, keyboard, mouse, and fake input for tests), `Jobs` (worker threads with priorities), `Store` (finished work kept on disk), `Log`, `M4` |
| `engine.gfx` | `Renderer`, `Quality`, `Scene`, `MeshWriter`, `MeshData`, `Bodies`, `Fx`, `Sky`, `Voxels`, `Camera`, `Gpu`, `Pictures` (reads, cuts out, levels and scales pictures) |
| `engine.anim` | `Rig`, `Biped`, `Quad`, `Crawler`, `Wings`, `Pose`, `Motion`, `Sculpt`, `Shape`, `Face`, `Gesture`, `Soft`, `Ragdoll`, `Q`, `Models` (reads GLB models), `Relief` (solid things made from pictures), `Hair` |
| `engine.combat` | `Fighter`, `Style`, `Attack`, `Weapon`, `Gun`, `Hits`, `FirstPerson` (what the hero's own arms do) |
| `engine.phys` | `Mover` |
| `engine.ui` | `Ui` |
| `engine.audio` | `Audio`, `Qoa` (packed recordings), `Synth` |

## One frame

```java
window.poll();
// 1. move the world: Mover, Fighter, Ragdoll ...
renderer.fx.begin(renderer.cam, dt);      // particles and light trails of this frame
// 2. draw: renderer.bodies.draw(...), renderer.fx.add(...), renderer.glow(...)
renderer.ui.begin(window.w, window.h, scale);
// 3. interface: renderer.ui.panel(...), renderer.ui.text(...)
renderer.frame(dt);
window.swap();
```

## Land and buildings: `MeshWriter`, `Scene`

Extend `MeshWriter`, call `begin(1024)`, add vertices with `V(...)`, triangles with `tri` or `quad`, grass with `tuft`, leaves with `leaf`, and return `finish()`.
This may run on worker threads, with one writer per thread. Then, on the main thread and between `scene.beginFrame(bytes)` and `scene.endFrame()`, call
`scene.add(mesh, x, y, z, 1024, 0)`. It returns a number for `scene.remove`, or −1 when this frame's upload budget is spent: try again in the next frame.

- `flag` says how a surface is painted: `F_GROUND` (natural ground), `F_BLOCK` (building textures), `F_CRYSTAL`, `F_PLAIN`, `F_BARK`, `F_LAVA`, `F_CUT` (plants), `F_WATER`, `F_FALL` (waterfalls).
- For `F_GROUND` the `mat` value holds four weights, one byte each: turf, rock, sand or snow, bark.
- `ls, lw, lc` are daylight, warm lamp light and cool light from 0 to 1. **Triangles with no daylight at all are kept as a separate object.** Such caves cost
  nothing while they are out of sight and cast no sun shadows.
- Rings of coarser land around the near land use `lod` 1 to 3. They give way by themselves where finer land is present.
- Drawing is decided on the graphics card: what is outside the view or hidden behind something is skipped, and the rest is drawn from near to far.

For ray-traced light a game also fills `renderer.vox` (`Voxels`) with its blocks, ground density and light, 32 × 512 × 32 at a time.

## People and animals: `Rig`, `Sculpt`, `Motion`

`new Biped().rig()` gives the standard two-legged skeleton with any proportions; `Quad` does the same for four legs. `Sculpt` builds the skin from volumes
that melt together (`ball`, `cone`, `box`, `sheet`), each tied to a bone. `Shape` builds hard things such as swords.

Movement is a list of numbers called channels, so walking, fighting, aiming and gestures can be mixed freely:

| Channel | Meaning |
| --- | --- |
| `hx hy hz` | shift of the hips in metres |
| `hyaw hpit hrol`, `cyaw cpit crol`, `nyaw npit nrol` | turn of hips, chest and head in radians: sideways, forwards, tilted |
| `r=x,y,z`, `l=x,y,z` | place of the right and the left hand |
| `b=x,y,z`, `o=x,y,z` | direction of the main and the second weapon |
| `lon` | 1 when the left hand also holds the weapon |
| `fl=x,y,z`, `fr=x,y,z`, `flw`, `frw`, `flp`, `frp` | place of the feet, their turn and pitch |
| `er`, `el` | how far the elbows stick out |
| `tuck` | how much the body rolls up |

Numbers are for a body 1.72 m tall and are adapted to other sizes.

`Ragdoll` takes over from the last pose. Parts that were cut off become ragdolls of their own (`Rig.Cut`, the `mask` of `Bodies.draw`).

## Fighting: `Fighter`, `Style`, `Weapon`

`Fighter` turns button presses into flowing moves: `press(1)` light, `press(2)` heavy, `guard`, `dodge`, `aiming`, `shot`. The player and computer-controlled
characters use the same class. Every step, call `update(dt, sprinting, airborne)`, pass the channels to `Motion.solve`, then place the body with `Pose.solve`.
While `live()` is true, test the blade with `Hits.sweep`. `hitId()` changes with every swing, so nobody is struck twice by one.

**Adding a fighting style.** In `Style`, copy a block and change it. A style has a ready stance, a guard, and attacks for `light` (a chain), `heavy`, `sprint` and `air`:

```java
Style s = add(new Style("Duelist", "Light on the feet.", "hy=-.09 hyaw=-.85 r=-.22,1.18,.42 b=.10,.22,.97", "r=-.16,1.20,.40 b=.45,.86,.1"));
s.light = new Attack[]{s.a("Probe", .10, .18, .24,      // it hurts from .10 s to .18 s, the next move may follow from .24 s
    "0:", ".07: r=-.24,1.18,.20", ".13: hyaw=-.6 r=-.08,1.32,.76 b=.02,.05,1", ".44: end").damage(.75).step(3)};
```

**Adding a kind of weapon.** Add a line to `Weapon.Kind`: its styles, where the blade starts and ends, where the second hand holds it, speed, how easily it
severs, and whether it takes two hands. For guns, also give the weapon a `Gun` (rate, spread, kick, magazine, reload time, pellets, speed, range).

## Newer parts, in short

- Fingers: `Fingers` bends every finger; clip keys `rf rp rw` / `lf lp lw` (fingers, spread, wrist) and `rs ls` belong to `Style` and `Gesture` clips.
- Hair and cloth: `Strand` chains hang from bones (`hangs`), `Soft` and `Flesh` move soft parts.
- Clothes: `Figure.over` pushes each layer outward by some millimetres in `body.vert` (bits 20-24 of the hidden zones), so boots lie over trousers and tunics over both.
- Bodies from Tripo: `python -I tools/body.py woman|man [picture.png]` turns the T-pose GLB in `sources/models` into `res/bodies/<name>.bin` (distance to the skin on a grid, in our rest pose). `Body` reads it, `Sculpt.given` makes it the surface of a group; the volumes in `Bare` only say which bone, zone and colour belongs where. Faces the same way: `tools/body.py woman_head|man_head`, laid over the drawn head by `Bare.face` (scalp, long ears and hands are still our own, because hair is rooted there and fingers are animated). `HEAD`/`BODY` in the tool hold the landmarks; describe bodies to Tripo as plain dolls WITHOUT any clothes shape and with hanging arms. Face sliders (headShape in the shader) work on any head. Villagers' bodies are still sculpted. Low shoulders and long neck: `Person.joints`.
- `ROUGH` in `gbuf.frag`: depth and strength of the relief of all blocks (.5 since the user found 1 too rough). `Play rough` takes pictures of it.
- `Sculpt.like(skin)`: cloth moves exactly like the skin right below it, so skin cannot come through at any body shape. Use it for everything tight.
- Credits: Options > Credits reads the names from `res/sounds/CREDITS.txt`; `package/CREDITS.txt` plus that list is put beside the exe.
- Lock on: `Player.lock`, `lockOn`, `choose`, `held`. Attacks, talk, spells and guns go to whoever is locked. Keys `LOCK` and `PICK`.
- Water: `Swim` lets everybody but the hero swim, avoid deep water, or drown. `Swim.swims(kind)` says who can.
- Enchantments: `Charm` (20 with levels), paid with Enchantment Points in `Growth.ep`; page in `Journal.charms`.
- Death: `Marks` puts everything, worn things too, into the tombstone.
- Far mountains: `crags` in `gbuf.frag` draws rock and snow at a detail that keeps its size on the screen; `Gen.white` says how deep in the snow a place lies.
- Music comes and goes: `Tunes`, `Audio.track`. `Gpu.Stream` keeps six buffers with fences.
- `python tools/missing.py` (after `./run-test.sh hp.Names`) writes `art/CHATGPT LIST.txt`, the pictures still missing.
- `./package.sh` builds into `dist/next` and swaps when the game is closed; `./package.sh swap` does the swap later.

### Living creatures: `hp.Wild`, `Quad`, `tools/jaw.py`

* `tools/jaw.py` cuts a mouth into a bound model: lining, tongue, teeth and a bone `jaw` in its `.skin` (`joints.jaw`, `size.gape` = widest opening in radians). Run it after `bind.py` or `kin.py`; the uncut files are in `sources/tripo/mute`. `Models.bound` adds the bone to the rig when a skin brings one.
* `Wild.live` runs just before a pose is solved: jaws, the turn of the head, breath in the cold. `Wild.gait` is the carriage of a species on four legs, `Wild.stand` of everybody on two; people stand by age, work and mood.
* `Quad.State.kind`: 0 bite, 1 ram, 2 stomp, 3 claw, 4 tail, 5 grab and shake, 7 call. `Wild.blow` chooses, `Wild.lands` says when it hurts, `Wild.power` is what only this species does, `Wild.feat` the same for two legs.

### Pets, trinkets, lairs, comforts

* `Tame` and `Kin`: every creature can be tamed; `Kin.ALL` holds the companions and small relatives (`tools/kin.py`). `Trinket`: nine, three worn. `Lair`: twenty homes of the great creatures, drawn with `ball` and `curve`.
* `Home`: furniture that does something. `tools/split.py` cuts a sheet of many things into models, `tools/home.py` sizes them.
* `Ease`: crafting from chests nearby (`Bag.near`), the filled hand, the right tool, walking on, the quiet screen (`Ui.veil`).

## Pictures and models from outside: the folder `art`

Whatever lies in `art` replaces what the game would show otherwise. Names decide what a file belongs to; `art/names.txt` lists them all. Nothing has to be
registered, and a missing file changes nothing. The log says how many pictures are in use and which names nobody knows.

| Folder | Read by | What it becomes |
| --- | --- | --- |
| `art/materials` | `Surfaces` | the surface of blocks, ground, leaves and flowers, blended with what the game paints |
| `art/blocks`, `art/ground` | `Art` | a whole block or ground of its own; comes before `materials` |
| `art/packs/<any name>` | `labpbr` | complete LabPBR pictures for blocks, before all others; see [Materials](MATERIALS.md) |
| `art/library`, `art/aquatic` | `labpbr` | the building materials, and the beds, plants and effects of the waters |
| `art/cards` | `CardArt` | the paintings on the perk cards |
| `art/items` | `Art` | pictures in the bag |
| `art/gui` | `Art`, `Ui.skin` | windows, buttons, slots, hearts, bars, logo, title background |
| `art/models` | `Models` | things in the hand, on the ground, worn, in the world, animals and monsters |

`Pictures` does the general work: `clear` removes a plain background, `trim`, `scale`, `seamless` (no edges when repeated), `even` (no bright or dark side),
`height` (relief from brightness). `Surfaces.upload` makes slope, shine and glow from the finished surface. `Ui.part` draws a painted part at any size, its
corners keep their shape. A model is scaled and turned by what it stands for; animals and monsters get their bones from the game's own body of that kind.

`res/gear` holds weapons and armor that were made from pictures by `tools/art`; `Relief` builds them, `Suit` bends flat pictures around a body.

## Shapes of blocks

A voxel holds the block (8 bits) and its shape (7 bits). `Shapes` is the only place that knows them: the faces, the boxes to bump into, whether light passes,
how a shape turns, and which one a click on a side, corner or upper half means. A new shape needs an entry there and nothing else. `Blocks.look(true or false)`
chooses blocks or smooth ground; `Game.look()` changes it while a world is open.

`Decor` keeps things that players put down anywhere, at any size and turn, in `decor.dat` of the world.

## Sound: `Audio`

`define(name, takes)` gives a sound one or more takes; they alternate without repeating one at once. `stream(name, files)` is for long recordings and music,
which are read while they play. `ui`, `at` and `loop` play them. A sound `voice_f` that does not exist falls back to `voice`.

`Sounds` loads everything in `res/sounds`. Which recording becomes which sound, how it is cut and how loud it is stands in `tools/snd/plan.txt`; run
`./sounds.sh` after a change. `Tunes` chooses music, wind, water, birds and far calls by place, hour and danger. `res/sounds/CREDITS.txt` says where every
recording comes from.

## Physics: `Mover`

`Mover` moves an upright box through smooth ground and blocks at once: gravity, slopes, steps, walls, ceilings, water, currents, ladders. A game answers its
questions about the world through `Mover.Space`; Hollowpeak does so in `Space`.

## Work that is kept: `Store`

Painted textures and sculpted models take several seconds to work out and always come out the same, so `Store` keeps them in the folder `made` next to
the saved games. `Store.get(name, code, make)` returns what is on disk, or calls `make` and keeps the result. `code` is a number for whatever the result
depends on: `Store.code(classes...)` for code, and `Sculpt.build(name, ...)` adds up all shapes of the model. Change one of them and the entry is made anew.
The folder can be deleted at any time. `./package.sh` packs the finished work along with the game (`-Dengine.made`), so that a player's first start is quick.

## Sky, air and quality

`sky.set(t)` sets sun, moon and light for a time of day (0 midnight, .5 noon). Clouds, haze, mist and wind are public fields of `Sky`; the player's wishes are
factors in `Quality`. `quality.preset(0..3)` and `quality.rt(0..4)` choose levels. With `dynamic` on, the render size drops by itself to hold `targetFps`.
All public fields of `Quality` are saved and loaded by name, so a new setting only needs a new field.

## Shaders

They are in `res/shaders` and are read when the game starts; `Gpu.reload()` reads them again while it runs. With `-Dengine.res=<folder>` a copy can be tried next
to the original. Two rules prevent errors that are hard to find:

- Take `dFdx`/`dFdy` before any `discard` or branch, and use `textureGrad` inside branches.
- Never create a buffer in every frame (`Gpu.put` does): the processor then waits for the driver. Use `Gpu.Stream`, or `glNamedBufferSubData` on a `Gpu.buffer`.
- Leave out texture reads whose weight is 0. In the ground shader this alone saved 3 ms per frame at 2560 × 1440.

## Adding to Hollowpeak

- **Blocks**: `Blocks`, `Textures` (paint a layer; `Patina` weathers it by material), `Props` for furniture. `Facts` gives the name, tool and origin that the label and the guide show.
- **Items and recipes**: `Items`. The recipe guide lists them by itself.
- **Creatures**: `Actor.Kind` (with its everyday drops), a model in `Cast`, `Herd` or `Beasts`, behaviour in `Mob` or `Fiend`, special finds in `Loot`, advice in `Facts.beast`.
- **Buildings**: `Houses` (town houses), `Place` (castles, towers, inns and other buildings that stand alone), `Dungeon`, `Summit`. Each draws itself into a `Blueprint` or a `Vol`. What happens there at run time is in `Folk` and `Watch`, `Places`, `Delve` and `Heights`.
- **People on the road**: `Road` has travellers, peddlers, pickpockets and robbers. `Choice` asks the player something with a few answers.
- **Map**: `Atlas` paints the land, `Caverns` the caves, `Marks` keeps marks and tombstones and does the travelling, `Chart` is the page.
- **Lands**: `Gen` for shape and biomes, `Lands` for the world styles, `Growth` for plants.
- Lists such as `Items.HEADS`, `Power`, `Spell` and `Job` are stored in saves by position. **Only add at the end.**

After a change run `./playtest.sh`. A scene can get settings: `./playtest.sh "summit@-Dkind=1,-Dpay=true"`. Between pictures the test windows draw very small
(`Renderer.sketch`), so that four of them do not wait for the graphics card; `-Dfull=true` turns that off. Measure frame times with nothing else running.

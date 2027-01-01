# Materials: LabPBR from picture to screen

Every block, plant and bed is drawn from three pictures. The game makes them from what it has, or takes them as they are from a pack.

| Picture | Red | Green | Blue | Alpha |
| --- | --- | --- | --- | --- |
| `<name>.png` | colour | colour | colour | opacity |
| `<name>_n.png` | slope across | slope up | occlusion, 255 open | height, 255 flush with the face |
| `<name>_s.png` | smoothness, roughness is `1 - r` | below 230 reflectance `/ 255`; 230 to 237 iron, gold, aluminium, chrome, copper, lead, platinum, silver; 255 a metal in the colour of the picture | 0 to 64 porosity, 65 to 255 light inside | glow, 1 to 254; 0 and 255 are off |

`_n` and `_s` are plain numbers, only the colour is sRGB. Slopes point **up** in the files. The older pictures of the game point down and are turned while loading.

## Where it happens

| Part | Place |
| --- | --- |
| Reading, converting, smaller copies, compression, loading by distance | `game/src/hp/labpbr.rs` |
| Which materials there are | `labpbr::blocks()`, `waterbeds.rs` for the aquatic pack |
| Compression into BC7 and BC5 | `game/src/engine/gfx/bcn.rs` |
| Reading the channels | `res/shaders/labpbr.glsl`, used by `gbuf.frag` |
| Rings, falls, foam and light on the beds | `res/shaders/ripple.glsl`, `water.frag`, `light.frag` |

Smaller copies are made by hand: colour in linear light, slopes as directions, lost slope turned into roughness, opacity so that leaves keep their cover, and metal numbers and the two halves of the blue channel never mixed.

## Memory

Each material lies in graphics memory once at 256 pixels. Up to 64 materials near the player also lie there in full size. A thread of its own prepares them and they fade in. **Terrain textures** in Options sets what full size means: 256, 512 or 1024. Finished pictures are kept in the folder `made` and are worked out again when a source or `EDITION` changes. Sources in `art/` are never written to.

## Adding pictures without code

Put the three pictures into any folder under `art/packs`, named like one of the painted layers in `NAMES` in `labpbr.rs`, for example `stone.png`, `stone_n.png` and `stone_s.png`. All three have to be there. [MATERIAL_AUDIT.md](MATERIAL_AUDIT.md) lists which layers would gain most.

## Adding the aquatic pack again

`python -I tools/aquatic.py <folder of Hollowpeak_Aquatic_V2>` checks the pack and writes the 180 pictures to `art/aquatic` (Git LFS). The order of the beds in `waterbeds.rs` and `core/src/waters.rs` is their number in saves. Never change it.

## Settings

Rain, wetness, puddles and snow come from the [weather](WEATHER.md) alone. A material only says how it reacts.

**Surface depth** is how far away stone and soil still have real depth. **Surface shine** is what metal and wet ground reflect: the sky, the picture on screen, or traced rays. Both follow the quality setting on Auto.

## Checks

| Run | Shows |
| --- | --- |
| `cargo test --lib labpbr`, `bcn` in `game` | Channels, smaller copies, compression |
| `--run Play labpbr` | Metal, wet stone, glow, ice, loading near the player |
| `--run Play beds` | All beds and plants together, digging, rings, rain |
| `--run Play waters -Dseed=5` | Lake, river, lagoon, shelf, deep sea, cold lake and three falls in a real world |
| `python -I tools/material_audit.py <audit folder>` | Writes the material report |

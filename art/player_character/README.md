# Player character

One body for the man and the woman, one skeleton, 23 clips, sockets, and a script that fits clothes and armour to both bodies. Drawn after the sheets in `refs/`.

**In the game, waiting for the owner's review.** `game/src/hp/avatar.rs` loads `export/player_character.glb`, the lighter body and the woman's textures (`game/src/engine/anim/skinned.rs` reads weights, shape key and clips). Settings, Graphics, "New character" switches back to the old body. Nothing here replaces a file of the old one. What does not work on this body yet is listed in `docs/PLAYER_CHARACTER.md`.

| File | What it is |
| --- | --- |
| `player_character.blend` | The source: body, skeleton with IK, clips, lighter body, sheets as planes |
| `export/player_character.glb` | Body, worn things, skeleton, sockets, clips, textures of the man |
| `export/player_character_lod1.glb` | The lighter body on the same skeleton, no clips |
| `export/textures_female/` | Textures of the woman. Same UVs: swap the pictures when `Body_Female` is 1 |
| `export/player_character.json` | Regions, sockets and clips (length, loop, marks, ground speed) for the code |
| `export/gear/` | The three fitted samples, each a `.glb` with a `.gear.json` |
| `export/player_head.bin` | The head the game shows: the old one with its sliders, bent onto this body. `scripts/face_map.py` |
| `export/player_cloth_male.png`, `_female.png` | The skin below the painted clothes, and where those are. `scripts/skin_map.py` |
| `export/player_tattoos.png` | 42 tattoos cut out of the four sheets in `tattoos/`. `scripts/skin_map.py` |
| `tattoos/` | Four sheets of tattoo designs, supplied by the owner on 2027-01-01 for this game |
| `gear_samples/` | The samples before fitting, and `autofit.json` with their options |
| `previews/` | Pictures in the light of the game |

## Scale, axes and mesh

- Metres, soles at 0. In the GLB: Y up, looking along +Z, left at +X. In Blender: Z up, looking along -Y, left at +X.
- The rest pose is the T-pose of sheet 2. Height 1.728 m, arm span 1.725 m for both.
- The body has 32,032 corners and 63,968 triangles (80,276 with hair, belt and the rest), LOD1 16,112. In the GLB corners at texture seams and region borders count more than once.
- `Body_Female` (0 man, 1 woman) keeps number and order of the corners. Everything worn has the same shape key, so set it on all meshes together.
- Both shapes share the bones. Her elbow, wrist and knuckles lie where his are; `verify.sh` checks it, because otherwise her fingers fold beside their joints.

## Regions that can be hidden

Each is a material of its own, so a primitive of its own in the GLB: `body_head`, `body_torso`, `body_arms`, `body_hands`, `body_legs`, `body_feet`. Leave away what armour covers.
Worn meshes can be left away too: `Hair_Short`, `Eyes`, `Brows_Lashes`, `Belt_Strap`, `Wristbands`, `Anklebands`.

First person: hide `body_head`, `Hair_Short`, `Eyes` and `Brows_Lashes`, show `Neck_Lid_1P` (only then), and put the camera on the bone `Camera_1P`.

## Skeleton and sockets

79 bones in the `.blend`, 71 in the GLB (the aids for IK stay out), 57 of them move the skin, at most four for a corner. Names are those of `biped.rs` (`hips`, `spine`, `chest`, `armL`, `foreL`, `handR`, `legL`, `indexAL` ...), with `root`, `neck`, `clav`, `armHalf` and `toe` added. The hands are `handL` and `handR`.

| Socket | On | For |
| --- | --- | --- |
| `grip_socket_R`, `grip_socket_L` | hands | Handles. The shaft runs along +Z |
| `float_socket_R` | right hand | Things above the open palm, standing along +Y |
| `Head`, `Chest`, `Back`, `Belt`, `Hip_L`, `Hip_R`, `Wrist_L`, `Wrist_R` | their bones | Armour and things carried. In the T-pose Y is up and Z forward on the first four |
| `Camera_1P` | head | The camera |

In the `.blend` the properties `IK_hand_L`, `IK_hand_R`, `IK_foot_L`, `IK_foot_R` and `IK_grip_L` on `Player_Rig` switch a limb from its keys (0) to IK (1).

## Clips, 30 pictures a second

- Third person: `Idle_Relaxed`, `Idle_Ready`, `Run_Stride`, `Crouch_Idle`, `Sneak_Walk`, `Jump_Airborne`, `Swing_Reach`.
- First person: `1P_Idle`, `1P_Combat_Ready`, `1P_Reach_Swing`.
- Holds: `Hold_Grip`, `Hold_TwoHanded`, `Hold_Polearm`, `Hold_Staff`, `Hold_PalmUp`, and each as `1P_Hold_...`.

**Feet.** Run and sneak stay on the spot. The ground has to pass at `ground_speed` (3.3 and 0.85 m/s), so play a clip at real speed / `ground_speed`, or the feet slide. The `_RM` clips move `root` instead. `Jump_Airborne` has no height in it, the game lifts it; `Jump_Airborne_RM` does.

**Holds.** The third person ones have keys for the arms only: lay them over any other clip. `Hold_Grip` and `Hold_PalmUp` move the right arm and leave the left one alone. The first person ones are whole clips.
For `Hold_TwoHanded` and `Hold_Polearm` the bone `ik_grip_L` below `grip_socket_R` says where `handL` belongs on the weapon. Aim the left arm there with two-bone IK to keep the hand on it while the body moves.
The polearm follows the written brief, right hand near the axe head; the drawing has the hands the other way round.

## Weapons and tools

They need no fitting, only the right origin: (0, 0, 0) in the middle of the handle where the right fist closes, the shaft along +Z of the GLB towards the blade (-Y in Blender), the edge along X, metres, a grip of 14.5 mm radius as in `Grips.java`. Put the model on `grip_socket_R` without any offset, for both bodies. The weapons now in `art/models` do not follow this: the previews turn and scale a copy.

## Fitting clothes and armour

```bash
"/c/Program Files/Blender Foundation/Blender 5.3/blender.exe" -b --factory-startup --python art/player_character/scripts/autofit_gear.py -- --hide body_torso my_tunic.blend
"/c/Program Files/Blender Foundation/Blender 5.3/blender.exe" -b --factory-startup --python art/player_character/scripts/autofit_gear.py -- --rigid --socket Head --hide Hair_Short my_helmet.glb
```

Model the piece around the man in T-pose (`.blend`, `.glb`, `.gltf`, `.fbx`, `.obj`). The result goes to `export/gear`, or to `--out <folder>`; give a folder to do all pieces in it.

- **Soft** (default) for cloth and leather: takes the weights of the skin below and a shape key for every one on the body.
- **Rigid** (`--rigid`) for helmets, plates, buckles: hangs whole on one bone, never stretches, and moves as one piece with the body shape. `--attach node` makes it a plain node below the socket instead of a skinned mesh.
- `--at-socket` when the piece was modelled around (0, 0, 0) in the axes of its socket (for `Head`, `Chest`, `Back` and `Belt`: upright and looking forward), instead of in place.

Every option is explained at the top of the script. It tests each piece in nine poses on both bodies and writes what came through into the `.gear.json`.

Known limit: a short skirt tucks into the fold between belly and thigh in a deep crouch, and up to 193 of about 3,360 covered corners of the body count as coming through there. Weights alone cannot drape cloth; a long skirt needs bones of its own.

## Building it again

Git Bash, in `scripts/`; `<tmp>` is any folder outside the repository. Blender 5.3, and Python with numpy, numba and Pillow.

| Command | Does |
| --- | --- |
| `bash make.sh <tmp>` | Everything in the `.blend` and the textures, about 90 s |
| `bash anim.sh` | Only the clips (`clips.py`), a few seconds |
| `bash export.sh <tmp>` | `export/`, with the fitted samples |
| `bash verify.sh <tmp>` | Checks mesh, clips and GLB files |
| `bash samples.sh <tmp>` | Makes and fits the samples |
| `bash previews.sh <tmp> <folder of samples.sh>` | All pictures of `previews/` |
| `bash shots.sh <folder> male:front ...` | Single pictures; the views are listed in `beauty.py` |

Run `export.sh` and `verify.sh` after every change.

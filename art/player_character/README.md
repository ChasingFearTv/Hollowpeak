# Player character: base bodies (step 1 of 4)

`hollowpeak_mannequins.blend` holds `Body_Male` and `Body_Female` (LOD0), lighter bodies in `LOD1_*`, hair, eyes, brows, belt, bands, and the reference sheets as planes.
Metres, feet on 0. In Blender the character looks along -Y, left is +X; the glTF export turns that into the axes of the game (Y up, looking along +Z).

- The bodies stand in the T-pose of sheet 2. The shape `Relaxed_Stance` is the stance of sheet 1.
- Both bodies have the same corners, faces, groups and texture layout, so weights, clothes and animations fit either.
- First person: hide the materials `*_Skin_Head`, `*_Skin_Neck`, `*_Lips`, `*_Mouth_Inside` and the hair, eyes and brows. `Neck_Lid_1P_*` closes the neck.
- Clothes meet the body at closed loops: groups `Seam_Neck`, `Seam_Waist`, `Seam_Armhole_*`, `Seam_Wrist_*`, `Seam_Hem_*`, `Seam_Ankle_*`.

Everything is made by `scripts/`: `make.sh <tmp>` builds and paints (about a minute), `verify_mannequins.py` checks, `shots.sh <folder> male:front ...` renders in the light of the game, `compare_refs.py` lays the result over the sheets.

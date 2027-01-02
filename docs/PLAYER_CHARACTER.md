# The new player character in the game

The art and its rules are in [art/player_character](../art/player_character/README.md). This page says how the game uses it, and what is missing.

## How it works

- `game/src/engine/anim/skinned.rs` reads the GLB: four weights per corner, the shape key `Body_Female`, the clips.
- `game/src/hp/avatar.rs` does the rest. The old skeleton still decides what happens in the game. Every frame the clips turn the new bones; where there is no clip, the new bones follow the old pose. Then the old bones are laid along the new ones, so old clothes, armour, shields, blows and falling bodies fit what is seen.
- The pictures are painted once into one sheet of 4096 x 4096 and kept in the `made` folder. Count up `PAINTED` in `avatar.rs` when the painting changes.
- The shaders know two new surfaces, used by this body only: living painted skin (25) and its eyes (26), both in `res/shaders/avatar.glsl`. No old model or file was replaced.
- Switch: Settings, Graphics, "New character" (`newBody` in the options), or `-Dhp.body=old` at the start, which does not load the new body at all.

| What the hero does | Where the movement comes from |
| --- | --- |
| Standing, ready, running, crouching, sneaking, jumping | The clips. Steps follow the real speed; the ball of the foot stays where it stands |
| Digging with empty hands, placing | `Swing_Reach`, `1P_Reach_Swing` |
| Holding weapons, tools, things | The five holds, laid over everything else |
| Blows, guarding, aiming, guns, bow, daggers, digging with a tool, magic, eating, rolling | The old movements on the new body: there are no clips for them |
| Swimming, climbing, gliding, riding, boats, sitting, sleeping, falling down | The same |

In first person an empty left hand stays out of view, whatever the right one holds. It comes back for shields, two-handed things, pairs of daggers, bows, guns, casting, fists in a fight, climbing, swimming and riding.

Things that lie on the open hand are about as large as the hand. Blocks turn slowly all the way round, other things sway a little (`Hands::idle`), in first and third person. The old body keeps its sizes.

An empty right hand waits at the lower edge of the picture. The body itself does not show in first person: it was tried and the owner did not like it.

Every stroke in first person goes through the middle of the view while it hurts (`FirstPerson::meets`): the motion is turned about the eyes by what it would miss. Tools that dig do the same. `Play newbody -Dpart=strikes` measures every attack of every weapon.

`Swing_Reach` is a reach of the open hand. A tool lies across the view in it, so tools keep their own stroke. A shovel is held like a polearm.

## Looks: everything in the editor works on this body

Every corner of the new body also knows where it was on the old one. So the face, the sliders and the old tattoos are measured as before, and looks from old saves come out alike.

- **Head.** The shape, nose and ears of the old head, bent onto the new one, with its sliders, expressions, blinking and talking. `export/player_head.bin`, made by `scripts/face_map.py`. All sliders in the middle show the approved face.
- **Hair, beards, jewellery.** The old models, moved onto the new head when they are first needed (`Avatar::onto`). Hair is grown with its own hairline, which goes close around the new ears (`Hair.close`). Jewellery for the ears moves as a whole to the lobe and rim of each kind of ears (`Avatar::hang`), so rings stay round. "Painted short" is the cut the model came with; the old body shows "Cropped" for it.
- **Body.** Weight, muscle and limbs move the new skin and the clothes over it. Abs and muscles are a second set of normals.
- **Underwear.** The first kind is painted on. The others are the old models, laid around the new body (`Avatar::wrap`); the skin below them gives way, and lies 4 mm deeper where the painted clothes were. Along the end of the painted clothes the skin takes its direction from what lies around it (`Hems`), or their edge would show on bare skin. What the skin looks like there is in `export/player_cloth_*.png`, made by `scripts/skin_map.py`.
- **Tattoos.** Page "Tattoos": 18 places, 42 pictures (`export/player_tattoos.png`, also from `skin_map.py`), size, turn, mirror. They are in the save behind a flag, older saves load as before. The old body does not show them. Pictures 1 to 35 are squares, 36 to 42 strips: never change their order, saves hold the numbers.
- **Eyes.** Both eyes turn by the same amount now, on the old heads too. Before, each was turned in its own mirrored measure and they drifted apart.

## Lost limbs

- **Clean cuts.** While it is read, the skin gets corners along a plane at every shoulder, elbow, hip and knee (`Avatar::joints`, `Skinned::split`). Its shape stays the same. An arm takes no chest along, a leg no hips.
- **Closed ends.** Flesh and bone close both sides of every cut (`Net::close`). They use the very corners of the skin around them, so they fit every build and pose. They are only drawn when something was cut off.
- **Nothing drawn out.** Bones of what is gone go along at rest beside what is left (`Kit::stay`, `Ragdoll.apply`). Before, skin and clothes near a cut were stretched back to the place where it happened, for the old body and for creatures too.
- **Clothes.** Cloth above the cut of a leg, or beside the arm below the armpit, stays on the body (`Avatar::trim`).
- **Checks.** `-Dpart=wounds --run Play newbody` looks for open edges in all 1023 combinations of parts, near and far, and photographs every cut (`-Dstyles="plain bare big worn"` chooses some). Checked on 2027-01-01 for both bodies; not played by the owner yet.

## Villagers

With the switch on, every second grown villager has the new body, always the same ones (`Avatar::one_of`, from their number). The others, children and lizard folk keep the old one. 30 villagers take the same time per frame either way.

## Not working on the new body yet

- The samples in `export/gear` cannot be worn in the game. Old armour is fitted in code.

## Checks

```bash
game/target/quick/hollowpeak.exe -Dhp.home=test-home/check -Dengine.spirv=vulkan/spirv -Dtag=nb_ --run Play newbody
```

`-Dsex=man` or `woman` for one alone, `-Dpart=` for some of `stand,move,hold,work,suit,first,fall`, or `held` (things in the hand), `strikes` (attacks in first person), `look`, `editor` and `crowd`, which only run when named. `-Dlook=` picks from `face,gaze,ears,lobe,head,paint,ink,hair,sides,gems,beard,body,under,art`, `-Dbefore=true` for the same pictures of the old body. It measures how far standing feet slide: 0.00 to 0.07 m/s at 2.0 to 7.7 m/s, both bodies.

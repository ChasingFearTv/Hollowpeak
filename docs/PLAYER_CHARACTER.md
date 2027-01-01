# The new player character in the game

The art and its rules are in [art/player_character](../art/player_character/README.md). This page says how the game uses it, and what is missing.

## How it works

- `game/src/engine/anim/skinned.rs` reads the GLB: four weights per corner, the shape key `Body_Female`, the clips.
- `game/src/hp/avatar.rs` does the rest. The old skeleton still decides what happens in the game. Every frame the clips turn the new bones; where there is no clip, the new bones follow the old pose. Then the old bones are laid along the new ones, so old clothes, armour, shields, blows and falling bodies fit what is seen.
- The pictures are painted once into one sheet of 4096 x 4096 and kept in the `made` folder. Count up `PAINTED` in `avatar.rs` when the painting changes.
- No shader was changed. No old model or file was replaced.
- Switch: Settings, Graphics, "New character" (`newBody` in the options), or `-Dhp.body=old` at the start, which does not load the new body at all.

| What the hero does | Where the movement comes from |
| --- | --- |
| Standing, ready, running, crouching, sneaking, jumping | The clips. Steps follow the real speed; the ball of the foot stays where it stands |
| Digging with empty hands, placing | `Swing_Reach`, `1P_Reach_Swing` |
| Holding weapons, tools, things | The five holds, laid over everything else |
| Blows, guarding, aiming, guns, bow, daggers, digging with a tool, magic, eating, rolling | The old movements on the new body: there are no clips for them |
| Swimming, climbing, gliding, riding, boats, sitting, sleeping, falling down | The same |

In first person an empty left hand stays out of view while the right one holds something meant for one hand. It comes back for shields, two-handed things, pairs of daggers, guns and casting.

`Swing_Reach` is a reach of the open hand. A tool lies across the view in it, so tools keep their own stroke. A shovel is held like a polearm.

## Not working on the new body yet

- Hair: everybody has the short cut of the model. The other hairstyles and beards are not shown. Hair colour works.
- Face: the sliders and presets for head, cheeks, eyes and nose, ear shapes, expressions, blinking and talking. Skin and eye colour work, eyes in the eight colours of the editor only (any other takes the nearest).
- Body: the sliders for weight, muscle and limbs. Size works.
- Make-up, tattoos and piercings.
- Underwear: everybody has the vest and shorts of the model.
- Wounds: a lost limb has no closed end.
- First person shows the arms only, not the body when looking down. So did the old one.
- The samples in `export/gear` cannot be worn in the game. Old armour is fitted in code.
- Villagers and other people keep the old body.

## Checks

```bash
game/target/quick/hollowpeak.exe -Dhp.home=test-home/check -Dengine.spirv=vulkan/spirv -Dtag=nb_ --run Play newbody
```

`-Dsex=man` or `woman` for one alone, `-Dpart=` for some of `stand,move,hold,work,suit,first,fall`, `-Dbefore=true` for the same pictures of the old body. It measures how far standing feet slide: 0.00 to 0.07 m/s at 2.0 to 7.7 m/s, both bodies.

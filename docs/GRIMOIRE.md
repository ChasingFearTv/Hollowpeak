# Spell grimoire and elemental effects

35 spells from the list plus five older ones, 17 animated effects, fire on torches, braziers and lanterns, wind in the open.

## Existing spells

Spells that match one on the list keep their name, number, cost, rest and aim. Their look and sound are new.

| Existing spell | Counts as |
| --- | --- |
| Fireball | Fireball |
| Ice Lance | Ice Spike |
| Frost Ring | Blizzard Nova |
| Chain Lightning | Chain Lightning |
| Tempest | Tempest Call |
| Mend | Healing Aura |
| Lantern Wisp | Summon Wisp |
| Blink | Arcane Blink |
| Starfall (still a shower of nine) | Infernal Meteor |

Spark Bolt, Stoneskin, Gale Leap, Stillness and Purify are not on the list. They stay and got matching effects.

## New spells (26)

Appended after `PURIFY`, so that saved numbers do not move.

| School | Spells |
| --- | --- |
| Fire | Firebolt, Flames, Flame Cloak, Fire Wall, Fire Rune |
| Frost | Frostbite, Ice Storm, Frost Cloak, Ice Wall, Frost Rune |
| Storm | Lightning Bolt, Sparks, Lightning Cloak, Storm Rune, Thunderbolt |
| Restoration and wind | Fast Heal, Radiant Ward, Sunburst, Turn Undead, Gale Push, Whirlwind Dash |
| Conjuration | Shadow Bolt, Soul Trap, Void Rift, Telekinesis, Detect Life |

Flames, Frostbite and Sparks go on for as long as the cast key is held and the magic lasts. Ice Wall and Fire Wall never place or remove blocks.

Spell books of the old spells keep item numbers 303 to 316. The new books use 420 to 445. New item numbers change the item registry, so the release that ships them needs a version bump.

## Files

| File | Holds |
| --- | --- |
| `art/effects/*.png` | the animations (Git LFS): for each effect 16 frames in a square of 4 by 4 |
| `sources/effects/` | the 16 sliced pictures they are made from, and `grimoire_fx.blend` |
| `tools/vfx_blender.py` | animates the pictures in Blender and writes the sheets |
| `game/src/engine/gfx/fx.rs` | the new sheets, free-standing picture quads, a second additive pass |
| `game/src/hp/vfx.rs` | timed effects: how a picture stands, fades and moves, lights, layered sounds |
| `game/src/hp/grimoire.rs` | how each spell behaves, looks and sounds |
| `game/src/hp/magic.rs` | casting, bolts in flight, meteors |
| `game/src/hp/spell.rs`, `items.rs` | definitions and books |
| `game/src/hp/player.rs`, `mob.rs`, `actor.rs` | charge-ups, the ward, weapon trails, hard landings |
| `game/src/hp/furniture.rs` | flames on torches, braziers and lanterns |
| `game/src/hp/radial.rs`, `hud.rs` | a second ring on the spell wheel, the storm tint, Detect Life marks |
| `game/src/test/play.rs` | `Play grimoire` casts every spell and takes pictures |
| `vulkan/shaders/pipelines.txt` | prepares the additive pipeline in advance |

## Drawing

Fire, lightning, healing spirals and arcane circles are added to the picture behind them. Wind, ice and void are blended over it. Additive blending is one more draw in `fx.rs` with another blend function, so there is no new shader. The dark sky of Tempest is a tint drawn by the HUD.

## Animation

Every spell picture is animated in Blender from its painted still: flowing and tearing fire, crackling lightning, a funnel with real bands turning round it, ice cut into shards that fly apart. Five play once over the life of their card (explosion, the two slashes, the strike, the ice); the rest go round. `fire_orb`, the body of a fire bolt in flight, is made from the explosion picture.

To change one, open `sources/effects/grimoire_fx.blend`, pick its scene (`fx_<name>`) and press play, or change the script and run it:

```sh
blender --background --python tools/vfx_blender.py -- fire_plume wind_tornado
```

The script builds the scenes anew, so a change made by hand in the .blend has to go into the script to last. In the game, `Card::play` in `vfx.rs` holds an animation at a chosen point (the ice wall stands formed and bursts when it ends), and `rate` sets how fast each one goes round.

The sheets take about 80 MB more video memory than the stills did (four layers of 512 by 512 each).

## Trails

Fireball, Firebolt, Ice Lance, Spark Bolt, Shadow Bolt, the blade of wind and the meteors leave a trail of their element (`game/src/hp/wake.rs`). The path of each is remembered and drawn as ribbons and winding strands that stay where they were made, curl, drift with the weather's wind and thin out, also after the spell has struck. Smoke climbs, frost sinks, lightning crackles. Their three sheets (`trail_smoke`, `trail_wisp`, `trail_flame`) join up end to end and are made from noise by `tools/vfx_blender.py`; they add about 22 MB of video memory. Which layers an element has, how wide, how long and how strongly the wind takes them is a table at the top of `wake.rs`.

`bash run-test.sh hp.Play trails` shows each from the side and from the caster's eyes.

## Sound

Every spell layers a transient, a body and a tail from the recordings already in `res/sounds`, each cast with a slightly different pitch and volume. There are no recordings made for these spells yet. To give a spell its own, add the file to `res/sounds` and name it in the spell's layer list in `magic.rs` or `grimoire.rs`.

## Rig anchors

`Hold_Staff`, `grip_socket_R` and `float_socket_R` are not on `main`. Charge-ups sit at the caster's right hand, from `Actor::hand`.

# Spell grimoire and elemental effects

35 spells from the list plus five older ones, 16 painted effects, fire on torches, braziers and lanterns, wind in the open.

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
| `art/effects/*.png` | the 16 sliced pictures (Git LFS), the folder the game loads effects from |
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

## Sound

Every spell layers a transient, a body and a tail from the recordings already in `res/sounds`, each cast with a slightly different pitch and volume. There are no recordings made for these spells yet. To give a spell its own, add the file to `res/sounds` and name it in the spell's layer list in `magic.rs` or `grimoire.rs`.

## Rig anchors

`Hold_Staff`, `grip_socket_R` and `float_socket_R` are not on `main`. Charge-ups sit at the caster's right hand, from `Actor::hand`.

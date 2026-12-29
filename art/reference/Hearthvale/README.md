# Hollowpeak · Hearthvale

## Handoff for Claude

`Hearthvale.html` is a searchable offline preview. `catalog.json` records every PNG path, its source, pixel width and SHA-256 hash. Paths are relative to the project root. The catalog separates existing game data from design suggestions. Open the PNGs themselves for full detail.

## Cave settlement

The five villagers are **concept art only**. Each is a sentient adult bipedal beaded lizard, 7 ft (2.1336 metres) to the top of the skull. Use that standing height for all five. Preserve the pebbled scales, broad head, visible clawed hands, thick tail and woven wrap. Keep the tail clear of the cloth and give it independent joints. Test door clearance in a cave with three blocks of headroom. The settlement should read as a working village. Treat its inhabitants as peaceful traders rather than members of the enemy families.

| Reference in art/reference | Work and location | Suggested trade |
|---|---|---|
| Basalt Mason.png | Repairs the steps at the entrance | Stone carving and repairs |
| Glowcap Tender.png | Cultivates blue mushrooms at the drip wall | Edible fungi and lamp caps |
| Cistern Keeper.png | Maintains the reservoir and channels | Water flasks and directions |
| Ember Potter.png | Tends the clay kiln | Bowls and sealed storage jars |
| Echo Elder.png | Listens for unstable rock in the council chamber | Beadwork and safe routes |

The six optional 512 px transparent craft icons in `Cave-icons` and the Cavern Storage Jar model reference support these trades. They are outside the runtime inventory.

## Existing encounters

The project already supplied all 90 monster GLBs, 18 companions and 41 cottage models. This delivery puts the matching PNG references alongside the existing collection. No GLBs, skins, world data or gameplay code are replaced.

- Each of the 18 monster families has five variants. `Kin.pick` gives the five tiers weights of 5, 4, 3, 2 and 1. With all five models installed, their shares within a selected family are 33.33%, 26.67%, 20%, 13.33% and 6.67%. Biome, time, family selection, population caps and free space affect actual frequency.
- `Kin.java`, `Wilds.java`, `Game.java`, `Delve.java` and `Places.java` control selection. Individual attack ideas and companion pairings in the catalog are proposals. Companions do not count as enemy variants.
- 38 cottage pieces have Home registrations. Quilt Ladder, Mending Basket and Teacup Shelf are inventory items. The other 55 village fixtures fill the gaps in the original model list.
- In an isolated live-source copy, the game found all 108 bodies. Combat passed for one member per family and the population test produced 88 small monsters and 30 companions. Pilgrim Cot sleep failed during the combined run. All 15 checks passed on a separate home-use run. A nearby enemy can prevent sleep. The cause of the first failure is unconfirmed.

## Optional size patch • not installed

The live `Mob.kin` calculation doubles the nominal model height before applying up to 6% random variation. At the mean multiplier 42 of the 90 relatives are taller than their base family model. See `liveRatio` in the JSON. Values compare model height to the ordinary parent before any boss-specific enlargement.

`Smaller-kin.patch` is for Claude to review. It caps growth for hostiles at 60%, 66%, 72%, 78% or 84% of the parent's model height by tier before random variation. Smaller originals stay small. Companion scaling stays unchanged. The collision width and height follow the new scale. Health, damage formulas, loot and encounter weights are unchanged. No patch has been applied to the project. The test build kept all 90 below the base height even at maximum variation and passed 23 of 23 creature checks. Check save/load behavior before adopting it.

## Checklist and export

All 10 new bag icons are in `art/items`. A loader test matched every file and the 514-icon visibility suite passed. The five fresh item modeling refs and four sets of empty armor are in `art/reference`, with a bonus shield per set. Keep the original unpunctuated Compass and Satchel references as earlier versions. Their item names normalize to the same keys as the new apostrophe spellings. Use the new exact filenames from the catalog for the revised art.

The five cave inhabitants were generated individually. The other new concept art was generated on plates, isolated and scaled for separate files. These are single-view images. The 528 equipment studies show game geometry rendered at 1024 px in a separate copy using the common rarity, with varied handles for guns and flails. They include 168 worn-gear parts and 360 weapons and tools. The 114 neutral-background inventory studies reuse the existing transparent art. All supplemental studies are in subfolders to keep them distinct from fresh model inputs. A rendered study and a concept can intentionally have the same leaf filename.

The game uses 3D files in `art/models`, with one embedded-texture GLB per approved design. The game’s package script excludes `art/reference`, including the catalog, art prompts and review patch. A game restart reloads newly installed bag art.

# Hollowpeak · Darkfall

The collection contains 24 furniture and fixture references, 18 items and 18 monsters. Each image is a square 1024 px PNG, staged on pale grey for use as a single-view modeling reference. 59 are isolated and rescaled from original six-subject plates. Vesper Lich has a separate higher-resolution source. Hidden surfaces, moving parts, joint clearances and material maps still need an artist's judgment.

## Files for Claude

- `art/reference/Darkfall/catalog.json` lists each source PNG, a suggested GLB filename, dimensions in metres, a modeling note and an interaction or encounter idea. All paths start at the Hollowpeak project root.
- `key` is a catalog identifier only. Preserve game IDs and existing save data. Use the explicit path fields for filenames, since some display names include apostrophes.
- `existingProp` identifies the four entries that already have a named model target in `art/names.txt`. All other entries need new registrations or deliberate variants. All gameplay notes and drops are suggestions, including those for existing props.
- The PNGs stay in `art/reference`. The game uses a model from `art/models` after the model is made and its name is recognized. This pack supplies no meshes or gameplay changes.

## A first encounter to try

1. **Crypt entrance** — A Brazier lights the hall. A Lectern shows a sketch of the Tollkeeper lifting its bell. The same sketch marks a safe place inside its shockwave.
2. **Guard room** — Defeat the Tollkeeper to find the Gravebell. Ring it to locate a hollow wall. Crypt Hounds can hear it too. Let players see the wall through a crack if the bell is lost.
3. **Inner chamber** — The Bone Altar accepts a Cinder Chalice heated at the entrance. The offering disables one ward on the Vesper Lich. Keep the fight winnable without it.
4. **Vault** — After the fight, place the Hollow Crown in the vault. Wearing it on the Throne reveals the shortcut back to the entrance.

For a separate fort puzzle, link the Chain Winch to the Vault Portcullis and put the Vault Key on a Gutterkin before the gate. Persist the open state. Test the blocked gate and the raised gate separately so collision follows the bars. Keep an alternate path if the control is destroyed.

## Implementation notes

- **Furniture** — Start with `Props.THRONE`, `Props.LECTERN`, `Props.COFFIN` and `Props.BRAZIER` in `src/hp/Props.java`. Preserve the current dimensions and collision for these. A single name replacement affects every use of that prop. Make a separate variant for dungeon-only visuals. Treat larger dimensions as clearance estimates and check neighboring cells in all four rotations.
- **Models** — Follow `art/names.txt` and `src/engine/anim/Models.java`. Export one upright, front-facing GLB with embedded textures per approved model. Props face +Z and one block spans one metre. Aim below the existing approximate 90,000 triangle import limit. Use a base pivot for scenery, grip for weapons, and separate rigid parts where movement is proposed. Check model fit against the game's existing shape and bones.
- **Items** — Check `Items.java`, `Gear.java`, `Wear.java`, `Loot.java` and `Facts.java` for registration, equipment, drop tables and guide text as applicable. The grey reference backgrounds are for modeling. Inventory icons need a separate transparent export.
- **Creatures** — Review `Actor.Kind`, `Mob.java`, `Cast.java` and `Beasts.java` for body shape, behavior and rig support. Try an existing humanoid for the Tollkeeper before custom rigs. The Hydra needs three neck chains. The Drake has two arms, two legs and separate wings. Measure wing clearance in a test chamber.
- **Encounters** — The dungeon and room names correspond to `Dungeon.Type` and `Dungeon.Use` in `src/hp/Dungeon.java`. Test a single room first, including entry, exit, save and reload. Keep the sketch catalog outside gameplay registries.

## Index

| Reference | Type | Dungeon | Room | Existing target |
|---|---|---|---|---|
| [Throne](../Throne.png) | Seat | CRYPT | HEART | Props.THRONE |
| [Vesper Wardrobe](../Vesper%20Wardrobe.png) | Wardrobe | TOWER | STORE | New concept |
| [Raven Bureau](../Raven%20Bureau.png) | Writing desk | TOWER | HALL | New concept |
| [Abbot's Bookcase](../Abbot%20Bookcase.png) | Secret door | TOWER | HALL | New concept |
| [Mourning Settee](../Mourning%20Settee.png) | Double seat | FORT | HALL | New concept |
| [Pilgrim Cot](../Pilgrim%20Cot.png) | Rest point | FORT | ENTRY | New concept |
| [Bone Altar](../Bone%20Altar.png) | Ritual station | CRYPT | HEART | New concept |
| [Vigil Kneeler](../Vigil%20Kneeler.png) | Prayer bench | TEMPLE | HALL | New concept |
| [Saint Reliquary](../Saint%20Reliquary.png) | Treasure shrine | TEMPLE | VAULT | New concept |
| [Tithe Coffer](../Tithe%20Coffer.png) | Coin vault | CRYPT | STORE | New concept |
| [Lectern](../Lectern.png) | Lore stand | CRYPT | HALL | Props.LECTERN |
| [Stone Coffin](../Stone%20Coffin.png) | Sarcophagus | CRYPT | HEART | Props.COFFIN |
| [Stillroom Bench](../Stillroom%20Bench.png) | Alchemy bench | TEMPLE | STORE | New concept |
| [Apothecary Drawers](../Apothecary%20Drawers.png) | Ingredient storage | TEMPLE | STORE | New concept |
| [Iron Cookstove](../Iron%20Cookstove.png) | Kitchen stove | FORGE | ENTRY | New concept |
| [Tavern Tap](../Tavern%20Tap.png) | Drinks cask | FORT | HALL | New concept |
| [Tanner's Frame](../Tanners%20Frame.png) | Leatherworking | FORT | STORE | New concept |
| [Fletcher's Rack](../Fletchers%20Rack.png) | Ammunition rack | FORT | GUARD | New concept |
| [Vault Portcullis](../Vault%20Portcullis.png) | Rising gate | FORT | GUARD | New concept |
| [Chain Winch](../Chain%20Winch.png) | Gate control | FORT | GUARD | New concept |
| [Jailer's Cage](../Jailers%20Cage.png) | Cage | FORT | GUARD | New concept |
| [Brazier](../Brazier.png) | Fire source | CRYPT | ENTRY | Props.BRAZIER |
| [Crypt Mirror](../Crypt%20Mirror.png) | Puzzle mirror | TEMPLE | HEART | New concept |
| [Ossuary Urn](../Ossuary%20Urn.png) | Breakable vessel | CRYPT | HALL | New concept |
| [Gravebell](../Gravebell.png) | Hand tool | CRYPT | GUARD | New concept |
| [Vault Key](../Vault%20Key.png) | Key | FORT | STORE | New concept |
| [Hush Lantern](../Hush%20Lantern.png) | Offhand light | CRYPT | ENTRY | New concept |
| [Cartographer's Compass](../Cartographers%20Compass.png) | Navigation tool | MINE | HALL | New concept |
| [Delver's Satchel](../Delvers%20Satchel.png) | Travel gear | MINE | ENTRY | New concept |
| [Ashen Rope](../Ashen%20Rope.png) | Climbing tool | MINE | GUARD | New concept |
| [Cinder Chalice](../Cinder%20Chalice.png) | Ritual vessel | CRYPT | HEART | New concept |
| [Waking Draught](../Waking%20Draught.png) | Potion | ROOTS | STORE | New concept |
| [Hollow Crown](../Hollow%20Crown.png) | Head relic | CRYPT | VAULT | New concept |
| [Moth Grimoire](../Moth%20Grimoire.png) | Spellbook | TOWER | HALL | New concept |
| [Frost Reliquary](../Frost%20Reliquary.png) | Focus | ICE | VAULT | New concept |
| [Vow Ring](../Vow%20Ring.png) | Ring | TEMPLE | VAULT | New concept |
| [Warden's Buckler](../Wardens%20Buckler.png) | Shield | FORT | GUARD | New concept |
| [Rook Crossbow](../Rook%20Crossbow.png) | Ranged weapon | FORT | GUARD | New concept |
| [Dusk Falchion](../Dusk%20Falchion.png) | Sword | DEN | GUARD | New concept |
| [Censer Flail](../Censer%20Flail.png) | Flail | CRYPT | HEART | New concept |
| [Ashwood Wand](../Ashwood%20Wand.png) | Wand | ROOTS | HALL | New concept |
| [Shrike Helm](../Shrike%20Helm.png) | Helmet | CRYSTAL | VAULT | New concept |
| [Tollkeeper](../Tollkeeper.png) | Armored sentinel | CRYPT | GUARD | New concept |
| [Pale Sexton](../Pale%20Sexton.png) | Undead support | CRYPT | HALL | New concept |
| [Gutterkin](../Gutterkin.png) | Ratfolk scout | FORT | STORE | New concept |
| [Saltbound](../Saltbound.png) | Drowned brute | TEMPLE | GUARD | New concept |
| [Wax Pilgrim](../Wax%20Pilgrim.png) | Wax ambusher | CRYPT | HALL | New concept |
| [Briar Hag](../Briar%20Hag.png) | Woodland hexer | ROOTS | HEART | New concept |
| [Crypt Hound](../Crypt%20Hound.png) | Pack hunter | CRYPT | GUARD | New concept |
| [Glass Basilisk](../Glass%20Basilisk.png) | Gaze hunter | CRYSTAL | HEART | New concept |
| [Cave Manticore](../Cave%20Manticore.png) | Winged predator | DEN | BOSS | New concept |
| [Mire Toad](../Mire%20Toad.png) | Swamp ambusher | TEMPLE | HALL | New concept |
| [Barrow Boar](../Barrow%20Boar.png) | Graveyard charger | ROOTS | GUARD | New concept |
| [Rime Lynx](../Rime%20Lynx.png) | Frost stalker | ICE | HEART | New concept |
| [Vesper Lich](../Vesper%20Lich.png) | Undead sovereign | CRYPT | BOSS | New concept |
| [Root Colossus](../Root%20Colossus.png) | Shrine guardian | ROOTS | BOSS | New concept |
| [Catacomb Hydra](../Catacomb%20Hydra.png) | Three-headed reptile | TEMPLE | BOSS | New concept |
| [Belfry Drake](../Belfry%20Drake.png) | Horned flier | TOWER | BOSS | New concept |
| [Moon Eater](../Moon%20Eater.png) | Dream moth | HIVE | BOSS | New concept |
| [Iron Widow](../Iron%20Widow.png) | Clockwork arachnid | FORGE | BOSS | New concept |

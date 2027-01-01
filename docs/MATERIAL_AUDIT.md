# Material audit

Written by `tools/material_audit.py` from the files in this repository and from the owner's texture audit. Every single material is in [material_audit.csv](material_audit.csv). Do not edit by hand.

## What the game uses

| Materials | Number | Maps they come with | In the game |
| --- | --- | --- | --- |
| Library, `art/library` | 100 | colour, normal, roughness, metal, occlusion, height, some glow | Converted to LabPBR while loading. Sources unchanged |
| Aquatic pack, `art/aquatic` | 60 | complete LabPBR | 24 beds, 24 plants, 12 effects |
| Painted blocks and plants, `art/blocks` | 85 | **one painting each** | Converted, but slope, height and roughness are worked out from the painting |
| Models, `art/models` | 375 | 352 complete, 23 colour only | The 23 are flat cloth and paintings and take the shared material maps |
| Shared model materials, `art/materials` | 64 pictures | packed channels | Used on props and furniture |

Missing files: none.

## What needs new artwork

Nothing is missing or broken. These would look better with hand-made maps. Put `<name>.png`, `<name>_n.png` and `<name>_s.png` into a folder under `art/packs`, and the game uses them without any change to its code.

1. **Normal, height and roughness for all 85 painted layers.** Most visible on the ones a player always stands on: `turf_top`, `dirt`, `stone`, `sand`, `slate`, `snow`, `redrock`, `cobble` and the barks and planks.
2. **Opacity by hand:** `ice`, `glass`.
2. **Glow by hand:** `crystal`, `rune`, `lamp`.
2. **Metal mask by hand:** `ore`, `metal`, `coins`, `deepore`.
2. **Light through leaves by hand:** `leafcube`, `leaf`, `needle`, `blossom`, `tallgrass`, `fl_red`, `fl_yellow`, `fl_blue`, `fl_white`, `reed`, `fern`, `frond`, `sapling`, `lily`, `moonbloom`, `heather`, `leafb`, `needleb`, `blossomb`.

Ores share the two layers `ore` and `deepore`, so one mask has to suit all metals. Separate layers would be needed to give every ore its own metal.

## What the audit asked to check in the library

| Remark | Materials | Done |
| --- | --- | --- |
| Metal | `bridge_deck`, `bronze_grate`, `diamond_tread`, `gilded_trim`, `gold_inlaid_stone`, `hazard_plating`, `oxidized_copper`, `riveted_steel`, `service_panel`, `signal_lights`, `stained_glass`, `ventilation_slats` | Gold, copper or iron by name. Green copper and painted metal are not bare metal |
| Glow | `aquamarine_ore`, `crystal_crust`, `emberstone`, `enchanted_masonry`, `glassroot_bedrock`, `lava_crust`, `luminous_root_bark`, `runic_tiles`, `shelf_fungus`, `signal_lights` | Strength is kept. One number cannot hold a colour of its own, so light takes the colour of the picture |
| Light inside | `blue_ice_crystals`, `compressed_snow`, `forest_moss`, `fractured_ice`, `frostveil_ice`, `mossbound_ruins`, `reed_thatch`, `service_panel`, `shelf_fungus`, `turquoise_moss` | Ice, snow, fungus and crystal let light in, moss and thatch soak up rain |
| Holes | `blue_ice_crystals`, `bronze_grate`, `fractured_ice`, `frostveil_ice`, `stained_glass`, `ventilation_slats` | Only the grate has holes, taken from its dark parts. Glass and ice are drawn by the glass renderer. The slats stay closed: their picture does not tell where they are open |

## Archives that are not used

| State | Entries | Why |
| --- | --- | --- |
| Not imported | 96 | V2_01 to V2_12: the owner rejected this set |
| Duplicate | 13 | Same name as a library material, which is used instead |
| Not in the game | 27 | The rest of PBR_Blocks, only 256 pixels wide |

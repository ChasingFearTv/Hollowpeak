# Deepwell • Hollowpeak village art handoff

**The beaded lizard villagers spend roughly 90% of their time underground.** Their homes, work, food production, water supply, trade and gatherings belong inside the cave. The remaining time can include short trips to the surface. This describes how they live. It does not set a spawn rate.

Deepwell is a proposed village name. Open `Settlement.png` for the atmosphere and layout. Follow the individual references in `art/reference` for shapes and the files in `Textures` for final patterns. The scene is a concept painting, so details like the pointed flag in the foreground can differ from the mesh.

## A walk through the village

Enter through the Memory Arch. Five stones above the opening represent the five trades. A mineral inlay leads past the Mushroom Stall and Bead Exchange to the spring. From the well, a visitor can find their way home by the warm light above each doorway.

- **Dry upper ledges** hold homes with Warmstone Beds, split chairs, clay pantries and woven partitions. Leave an open tail lane behind seats. Place carpets on dry, level stone.
- **The spring** feeds the reservoir and fountain. Give the Resting Pool its own lower basin. Repeat the blue droplet at the beacon and on the Spring Banner so players can find water even in dim light.
- **Damp alcoves** shelter glowcap trays. Carry their cool light out to the stairs with sconces. Reserve bright emission for the gills, beacon core and live embers. Beads catch reflected light.
- **The workshop tunnel** houses the mason and potter. Place a Vent Crown over the kiln flue, clear of beds and cloth. Hang chimes where moving air marks an opening.
- **The council chamber** faces the market across the spring. Put the Echo Seat on a low dais with a clear path behind it. Hang the Commons Painting here. It tells of a rare walk into daylight.

## Six families of art

Each group has one vertical flag, one bordered carpet and one framed painting. The silhouettes double as wayfinding in low light.

| Area | Keeper | Flag | Painting story |
| --- | --- | --- | --- |
| Quarry | Basalt Mason | Crossed tools under a lintel | Raising the first arch |
| Nursery | Glowcap Tender | A trio of turquoise caps | Gathering light from a mushroom bed |
| Spring | Cistern Keeper | A pale drop above waves | Finding the underground cascade |
| Kiln | Ember Potter | A flame over a spiral jar | Firing clay vessels |
| Council | Echo Elder | A crystal inside rings | Listening to the stone |
| Commons | Whole village | A curled lizard and a droplet | The dawn expedition |

## Modeling for the villagers

Adults stand about seven feet tall (2.134 m) and have long, heavy tails. Start with a clear opening of 1.65 m wide by 2.65 m high in the Memory Arch. Widen busy routes for two villagers to pass. Test a seated pose on the 0.53 m high Splitback Chair before duplicating seats. Carry the back gap all the way to the cushion. Keep bench backs and bed ends open. Avoid blocking tails with table legs, walls or hanging beads.

For the first room, model the Splitback Chair, Hearth Table, Warmstone Bed and Glowcap Sconce. Add a Commons Carpet and wall painting to test the scale and lighting. Walk a villager through the doorway, turn them around the table and test the seat and bed. Keep the arch opening clear in collision. Use simple collision for solid furniture and keep fringe, banners and paintings out of navigation.

## Files for Claude

All paths in `catalog.json` start at the Hollowpeak project root. Dimensions are in metres. Use the exact names to match images and models.

- `art/reference/Deepwell <name>.png` holds 42 individual 1024 × 1024 reference views. The 24 household, craft and village props are concept images for modeling. Their dimensions are suggestions. The other 18 views were rendered from the included geometry.
- `art/reference/Deepwell/Models` holds 18 static GLB 2.0 meshes, each with an embedded color texture. The catalog gives their measured extents. Y is up. +Z faces the room. Wall pieces have a lower rear pivot, with the back at Z = 0. Rugs have a floor pivot at the center. Check the engine's import scale and pivot before placement.
- `Textures` contains the matching full color PNGs. Use a single UV fit for each complete design. Flags are 1024 × 1536, rugs are 1254 × 1254 and paintings are 1536 × 1024. Keep each border intact.
- `Weaves` holds three 2048 × 2048 repeating carpet fields for corridors, cushions or larger textile surfaces. Use repeat wrapping on both axes. Start at about 2 m per repeat and adjust to suit the room. The matching Normal PNGs are optional OpenGL +Y tangent normals derived from local color contrast. Sample them as linear data and the color PNGs as sRGB. These maps are separate from the GLBs.
- `Art-prompts.txt` records the original image directions. Use the finished assets as the visual authority.

The 18 GLBs passed an isolated load through Hollowpeak’s model loader. The reference library is separate from active game models. This package does not register objects, change villager behavior or place a village in the world.

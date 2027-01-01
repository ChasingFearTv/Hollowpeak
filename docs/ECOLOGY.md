# World generation and ecology

New worlds use the ecology generator. To compare the same seed with a previous release, create a separate new world. Keep old worlds and their entire save folders together. A copy of a new world needs the ecology release or a newer reader.

| Player header | Other evidence | Generator |
| --- | --- | --- |
| HPP2 through HPP4 | No frontier.v1 | Classic |
| HPP2 through HPP4 | frontier.v1 present | Frontier |
| HPP5 | Version travels with the seed | Ecology |
| HPP6 | Version travels with the seed | Wilds (unreleased) |
| HPP8 | Version travels with the seed | Realms (unreleased), see [Settlements, ruins and deep places](SETTLEMENTS.md) |

Player saves are atomically replaced. Both legacy variants continue writing HPP4 with their original marker rules. The terrain file carries a second copy of the seed. An unknown header or mismatched seed must stop loading before the game can autosave over the original. Keep the generator choice immutable for the lifetime of the shared world, including its map and distant tiles. If another change would alter existing seed output, assign another generator version first.

## Wilds

New worlds use `WILDS`. Terrain of released worlds does not change; `LegacyTerrainCheck` compares 90 stored chunks of Classic, Frontier and Ecology.

- `Ecology.WOODS` sets density, clearings and crown spacing of each wooded region. `hp.BiomeSurvey` measures the canopy the generator really grows against the wanted range and fails when a region leaves it. Run it after every change to trees.
- Glassroot Basin has hollows with pools at sea level, raised rims and crystal ribs only along those rims. Frostveil Steps has level snow benches with risers, a third of it on natural slopes so that there is always a way up. Both shapes are in `Ecology.basin` and `Ecology.benches`, before rivers.
- Tree places numbered below zero hold young trees and edge scrub between the old ones.

## Adding a habitat

Keep biome numbers, climate row order, world preset order and the save format stable. Ecology.of indexes the named region table. The 26 climate rows supply the dominant and adjacent species, understory, rock and fog palettes. Peaks, coast, deep chambers, other caves and islands use five special profiles. Caverns is a vertical habitat. It has no new discovery trigger.

- Keep Gen.land independent of river queries. Sample bank moisture only after Rivers.shape. Keep undergrowth, weather and tree candidates on the same column fields.
- Size trees with Grove.size. Use independent, world-coordinate noise salts. The accepted tree list is a deterministic thinning of raw candidates, including competitors across cell edges. Check Grove.halo if maximum crown size changes. Respect the 16-block replay margin and all structure reservations.
- Keep branches face-connected and avoid consuming different random sequences when clipping to a chunk. Reference existing block IDs and registered leaf colours. Check map, near mesh, medium tree cards and distant climate colouring together.
- Use independent tests for ecological changes and gameplay. Do not change the legacy fixtures to mask changed terrain.

## Reproducing the checks

Run from the repository root after building with the project JDK. These tests do not require a network connection.

```sh
bash build.sh
T=420 bash run-test.sh hp.LegacyTerrainCheck
T=420 bash run-test.sh hp.EcologyCheck
T=420 bash run-test.sh hp.EcologyBench
T=420 bash run-test.sh hp.BiomeSurvey
T=420 bash run-test.sh hp.RiverTest 1337
T=420 bash run-test.sh hp.IsleTest 1337
T=420 bash run-test.sh hp.TownTest 1337 8
T=420 bash run-test.sh hp.DungeonTest 1337 4
T=420 bash run-test.sh hp.PlaceTest 1337 7
T=420 bash run-test.sh hp.FrontierCheck
T=420 bash run-test.sh Play frontier
T=600 bash run-test.sh hp.WorldUpgradeCheck "$HOME/Saved Games/Hollowpeak/worlds"
T=1200 bash run-test.sh -Dstill=6 BiomeGallery
```

WorldUpgradeCheck copies saves into a temporary game home and also creates a new ecology world. BiomeGallery uses a hidden game window and a separate profile. It writes PNGs to shots. For a smaller selection pass a region regex and a seed regex after the class name, for example `BiomeGallery '20|21|24|27' 1337`. The site table includes camera coordinates, special underground and island views, three seeds, smooth and cubic terrain and preset panoramas. The same gallery can be compiled against 1.0.4 for comparison. A sampled site can be inside a building or tree. Inspect the other views before drawing conclusions.

## Validation on the development PC

- 60 stored 1.0.4 fingerprints cover Classic and Frontier across all five presets. The checks include both voxel bytes, density, biome, tint, map, level, flow and foam.
- 34 additional chunks matched across forward, reversed with cleared vegetation caches, and parallel generation. These comparisons include people, waterfalls and tree descriptors. A separate test traced the wood of 660 trees across 11 species.
- Seed 1337 had 142 rivers and 607 waterfalls. Across 260 sampled chunks, all 84,371 water columns passed the bank checks. The 400-chunk island sample included 678 sky silver blocks. The island test sums independent worker results and counts only natural terrain for density checks.
- A paired development run across seven scenes, with 36 warmup and 36 measured chunks per scene per generator, recorded median generation of 11.03 ms for Frontier and 11.09 ms for Ecology. Combined p95 was 60.85 and 32.81 ms respectively. Results vary with cache fills and scheduling. The initial comparison before optimization was 10.50 and 10.30 ms median, 21.52 and 24.88 ms p95. These are generation timings, not predicted frame rates.
- Use the shipping 8 GB Java heap for visual tests. Artificially low limits failed during travel and full gameplay checks. The 700-chunk ore stress test also passed at 2.8 GB after limiting retention of distant structure plans. This does not establish a lower memory requirement for the renderer.

## How large regions are

Since the `VAST` generation (save number `0x48505039`) the climate of a place is looked up on a stretched map: `broad()` in `core/src/land.rs`, and the same in `Gen.landInJava`. The stretch itself changes slowly from place to place, from 2.54 to 3.93 times in the eight worlds measured, 3.1 on average, and the mean area of a region grew 8.4 times. Shares of the regions, hills, rivers and settlements did not change.

Measure it with `REALM_DUMP=<folder of hp.RealmDump> cargo test --release --lib check::regions -- --nocapture` in `core`; `MAP=<seed> ... check::region_map` draws a world before and after.

## What lies and grows under water

Since the `TIDES` generation (save number `0x48505041`) the ground under water is one of 24 beds and carries 24 kinds of plants and corals. Older worlds keep sand, clay and stone. `core/src/waters.rs` decides both from the place alone, so chunks agree at their borders and the land seen from afar matches.

| Water | Beds | Plants |
| --- | --- | --- |
| Sea | dune sand, shell grit, reef, black lava, silt in the deep | kelp, dulse, wrack, eelgrass, and on reefs sea fans and violet coral |
| Warm, shallow sea | pearl sand, coral rubble, limestone, turquoise gravel | staghorn, pink fan, sea lettuce, turtle grass |
| Lakes | reed sand, peat, leaf litter, blue clay, glacial silt in the cold | pondweed, milfoil, hornwort, tape grass, quillwort |
| Rivers | pebbles, slate, ochre, rippled sand, red clay in dry land | crowfoot, starwort, water moss, current grass |
| Falls | granite, plunge pool gravel, mossy cobbles | spray fern, rock tuft, cascade moss on the ledges |

A plant is kept in the upper half of the water cell it roots in, so water stays water for swimming, boats and physics. It goes when its bed is dug away. Beds have the numbers 198 to 221 and the three plants beside falls 70 to 72.

`LegacyTerrainCheck` compares 290 chunks of all released generators. Look at the waters with `--run Play waters -Dseed=5`.

# Settlements, ruins and deep places

New worlds use the `VAST` generation, save number `0x48505039` (HPP9): the settlements described here, in regions 2.5 to 4 times as wide. `REALMS`, `0x48505038` (HPP8), is the same with the smaller regions. It is planned by Rust alone, in `core/src/realm`. Without `hpcore.dll` such a world does not open and stays unharmed. Older worlds keep their own generator.

## What there is

| Kind | Grid | Size | Plan number |
| --- | ---: | --- | ---: |
| Hamlet, village, town, large town | 570 | 4 to 7, 12 to 20, 32 to 52, 80 to 120 buildings | 0 |
| Ashen Crypt, Rootbound Abbey, Flooded Mint | 820 | at least 12, 12 and 14 rooms | 11 |
| Silent Refuge, Emberworks, White Signal | 1180 | at least 24, 20 and 18 rooms | 12 |
| Drowned Quay, Bellfall, Briar Crown | 1060 | a village of at least 12 buildings, then broken | 13 |
| Trail between settlements | 570 | | 14 |
| Broken road to a ruin | 1060 | | 15 |

Every village, town and large town has a merchant. In worlds from before 1.1.0 (`Generation.REALMS`) only some villages do.

| File | What it does |
| --- | --- |
| `region.rs` | Where places lie and who keeps clear of whom |
| `town.rs`, `arch.rs`, `kit.rs` | Streets, plots, houses, rooms and furniture |
| `lattice.rs`, `puzzle.rs`, `vault.rs` | Layout, rules with a solver, and building of deep places |
| `ruin.rs` | Breaks a planned village and proves that chest and pages can be reached |
| `trail.rs` | Trails, forks, signposts, bridges and broken roads |
| `check.rs` | Tests on finished chunks |

## Rules to keep

- A plan depends only on the seed and its cell, never on the order of loading. Trails ask where places are, not for their finished plans. Town plans ask `arrivals` where a trail comes in.
- The ground of a place is claimed before anything grows. Farms, inns, lairs, wells and the older dungeons ask `ruins_near` and the town reach first.
- Walls are closed right after the roofs, before doors and windows (`Kit::close`). What a tower without a roof holds counts as inside, or its passages get walled up. Run `walks` after every change to it.
- Every house, chest and puzzle part must be reachable for a walker who cannot climb furniture or fences. A site that fails gives way to another one.
- Raise the save number when the land changes after a release, and the library version in `lib.rs` and `Core.java` when a Rust function changes its meaning.

## Find a place while developing

Start the game with `-Dhp.finder=true`. Without it these keys do nothing.

| Key | Effect |
| --- | --- |
| F6 | Chooses the kind: hamlet, village, town, large_town, ruin, dungeon, bunker |
| F7 | Shows the nearest one: name, stable ID, coordinates, distance and generation |
| F8 | Goes there and lands in a safe spot |

## Tests

The Rust tests read land that `hp.RealmDump <folder> <seeds>` has written. **Without `REALM_DUMP` they return at once and prove nothing.**

```sh
export REALM_DUMP=/path/to/dump REALM_OUT=/path/to/out
cargo test --release --offline --lib realm::check::towns -- --exact --nocapture
COVERAGE=1 FIRST=0 SEEDS=4 cargo test --release --offline --lib realm::check::coverage -- --exact --nocapture
```

| Test | Shows |
| --- | --- |
| `towns` | Building counts, rooms, people, market stalls, and that every building is whole |
| `houses`, `landmarks` | Every kind of house and public building: beds, work and stairs can be reached. They fail when one cannot |
| `tight` | No air from outside gets to a bed while the doors are shut. Barns, watchtowers, domes and cloisters are open on purpose |
| `walks` | Every villager from bed to work, bed to meeting place and back |
| `trails`, `ruins`, `delves` | Roads, ruins and deep places walked on finished chunks |
| `orders` (`ORDERS=1`) | The same chunks forward, backward, shuffled and at the same time |
| `coverage` (`COVERAGE=1`) | The nearest place of every kind for 20 seeds, as CSV |
| `RealmPlay vault`, `ruins`, `journey`, `keep`, `visit` | The same in the running game, with keys, saving and restarting |
| `RealmPace`, `hp.RealmBench` | Frame times on a route, and time per chunk against the older generation. Run alone |

## CP43 update

Native segment emission follows CP42 waterfall planning. Exact Java hypot/pow inputs and lake/join/trace orchestration remain. Hybrid river cache uses ordered whole/group bounds; no tile ordering change. See RIVER_SEGMENTS.md for ABI 43, bounds, memory and qualification.

## CP42 waterfall planning

Native `river_profile.rs` consumes canonical resting IDs, original polyline lengths and levels; produces flattened levels, great falls, widths and cumulative distances. Width contributions use local upstream updates and a downstream prefix maximum. Java retains segment construction and lake joins. Native-base opt-in, scalar fallback, exact verification, ABI 42. 192 synthetic original-Java profiles, 47,356 exact model output words; real FFM pending.

# CP41 update — demand-filled native height cache

The CP40 native height cache eagerly generated 4096 samples on its first point query. CP41 stores a 4096-bit validity mask per slot, fills only requested points, and completes missing samples on dense block requests. Validity resets on eviction and world changes. Native height payload stays bounded to 1 MiB, with 32 KiB additional masks and small metadata. The canonical height function is shared; Java block/cache behavior and ABI 40 remain unchanged. The independent cost model shows fewer evaluations on cold sparse searches, not a measured speedup. Rust and real FFM validation are pending. See current AI handoff. Historical CP40 description follows.

# Native drainage pipeline — CP40

## Responsibilities and contracts

`springs::select` returns the ordered eligible source grid points in a nine-word caller-owned packet. Mountain meltwater search, grid rounding, land eligibility and moisture termination use original rules. Trace success remains decided by original Java tracing. `drainage::Search` accepts a height closure and a fixed caller-owned output. It reproduces the Java priority flood, including lexicographic signed ties, floating threshold comparisons and mark-on-discovery parent selection. A nonfinite height leaves success unset; no partial path is accepted. Maximum discovered nodes 3361, maximum path 420, no unbounded queue. Java validates the output path adjacency, endpoint and count. Neither module depends on a JVM or GPU.

`HeightCache` bounds per-thread native drainage heights to 64 lazy 64x64 float blocks. The seed/style/frontier tuple invalidates all slots on change. Native block and flood functions share this provider; other terrain kernels retain their own current ownership. Java still owns trace, segment and tile caches; generated bridge bounds their entry counts with synchronized access-order maps (heights 256, edges 32768, rivers 1024, tiles 512). Heights in both caches may coexist (5 MiB maximum resident block payload between those caches per worker/thread pairing; not total memory). Variable-size edge, river and tile payloads are not byte-budgeted. Evictions can recompute deterministic values; no edits live in these caches. The original Java sources are untouched. No save/wire/material change.

## Qualification

ABI 40. The native path is opt-in with native-base. `-Dhp.scalarDrainage=true` uses original search and spring selection while retaining CP39 column batching. `-Dhp.scalarColumns=true` also disables native drainage. Verify mode retains the original edge, and requires identical ordered spring candidates before tracing. Mandatory tests: standalone Rust oracle (256 search fixtures), spring fixtures (960 squares), native height cache world/eviction tests, actual FFM DrainageCheck and complete worker comparisons including both diagnostic fallbacks. CP40 locally reproduced Java and independent models only; no real Rust, JDK25 FFM or GPU execution. Eager candidate enumeration and cache limits have performance tradeoffs; compare cold/warm traversal, memory, frame-time and parity before promoting native-base. No measured FPS claim.

## Remaining

Native river path-to-segment construction, fall and lake finalization, joins/tile discovery, site/island and complete chunk/mesh producer integration. Avoid replacing the functioning renderer or shared material format while these dependencies are being eliminated. Preserve stable IDs, independently movable structure design, asset contracts and original behavior. Continue with large integrated milestones, not another speculative generic engine framework.

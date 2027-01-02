# CP39 update

See COLUMN_PIPELINE.md for native padded column and drainage production, ABI 39 and scalar-column diagnostic fallback. The CP38 ground-stage contract below remains applicable; its ABI 38 reference is historical.

# Native ground producer: CP38 contract

## Ownership and flow
Java still prepares the canonical 32x32 column data, chasms, bank holds, seed, origin, vertical extent and palette. `ground_chunk::Scratch::generate` consumes borrowed typed views and writes the original preinitialized 512-high chunk arrays in original traversal order. Output includes terrain words and signed densities, RGB map and tint, biome byte, water level/current/foam, and globally capped ordered cave-wall indices. The original initialization/sentinel and cave-wall cap are part of compatibility, not optional optimization. No save or network layout changes. No retained FFM pointers. The reusable lattice is producer-local, not global shared mutable state.

The compact `density_field` module owns noise interpolation, column parameter derivation and density evaluation; `terrain_material` owns material classification. Ground production is independent of JVM and GPU; the Java adapter is transitional. Floating-island intersections continue through the compact per-column path. ABI 38 prevents loading an old library into a new adapter. Only the generated adapter changes; original Java is the oracle. In VERIFY, original ground generation still runs and the candidate is compared before ore placement. `-Dhp.columnGround=true` selects the old scheduling path for diagnosis.

## Cost and qualification
The eligible stage replaces 2049 boundary calls with one. Maximum lattice payload falls from 4259840 to 336960 bytes; Java staging and mixed fallback memory may coexist. Longer critical FFM duration may affect JVM GC and requires profiling. No FPS or whole-process memory claim. Run native ground_chunk_test, direct GroundChunkCheck and full worker original/verify/production/forced-column comparisons from the CP38 Windows gate. Compare throughput and frame-time distributions with matched seed, settings, cache state and scene. Preserve fallback on any parity mismatch; do not hide it by updating digests.

## Remaining integration
1. Qualify CP36–38 on owner hardware. Resolve exact mismatches before expanding eligibility.
2. Move prepared-column, site/river/island ownership and complete feature/ore orchestration into a native producer with the same deterministic output contract. Preserve ordering and cross-chunk neighborhoods; avoid independent replacement of cousin's shared materials.
3. Finish lighting and remaining geometry, integrate a native producer at the CP37 transport boundary. Do not equate terrestrial ground-stage migration with complete JVM removal.
4. Only after end-to-end parity, qualify bounded parallel scheduling, persistence durability and matched CPU/GPU measurements. Preserve dynamic-assembly seams, scalable high-quality rendering and modular future modding.

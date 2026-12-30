# CP40 update

See DRAINAGE_PIPELINE.md for ABI 40, native spring and downhill search, bounded caches and diagnostic fallback. The CP39 column contract below remains applicable; its ABI 39 reference is historical.

# Native column pipeline — CP39 contract

## Boundaries
`column_grid.rs` consumes origin, seed/noise and prepared river tile data. Base land writes 34x34 padded column records; drainage computes a 64x64 block with the original hash-jittered positions. Java retains ownership of river discovery, tracing and cache lifetime. `GridRows` splits each padded row at the original 128-column tile boundary and preserves scalar traversal and dry-column semantics. Each row segment has at most 34 entries. The native river stage operates only on the selected tile and caller-owned result buffer. No FFM pointer is retained. No save, worker wire or material schema changes. Default original base path is untouched. Native-base is opt-in; `-Dhp.scalarColumns=true` restores previous scalar native-base sampling for diagnosis. VERIFY uses independent original results as the authority. CP38 `-Dhp.columnGround=true` remains available independently.

## Performance model and qualification
Eligible padded climate/river stage: <=69 direct native calls vs <=2312; drainage cache block: 1 vs 4096. Excludes discovery, tracing and secondary land calls. Grid staging 129472 bytes, river row staging 2720 bytes; verify-only drainage scratch 16384 bytes. Critical downcall length and staging tradeoffs need measured real throughput. Do not equate call reduction with FPS. CP39 corrects CP38 shared density helper imports in island and river modules. Run standalone Rust grid tests, GridRowsCheck, real ColumnGridCheck, and full native-base worker comparisons including forced scalar columns. Preserve the original fallback if parity fails; fix mismatches rather than refreshing expected hashes.

## Remaining orchestration
Port river tracing/cache and site/island orchestration with ordering and cross-chunk compatibility, then integrate feature/ore and mesh production behind CP37 worker transport seam. Preserve moving-structure and graphics requirements, and coordinate shared materials with cousin. Qualify native parity and bounded parallel production before retiring the Java process. Do not claim full Java independence from these batched kernels.

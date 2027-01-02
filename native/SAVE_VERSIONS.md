# Save versions

`src/world_id.rs` owns the identity of a saved world. `src/journal.rs` owns the records after it.

## When to raise a number

| Constant | Raise it when |
| --- | --- |
| `SAVE_FORMAT` | The journal records or the header layout change incompatibly |
| `GENERATION` | Any generated voxel changes for the same seed |
| `REGISTRY` | A stored block, shape or item number changes meaning |
| `STRUCTURES` | Generated structures move or change shape |

Saves hold only edits. **Without the raise, a player's edits are applied to different terrain with no warning.** Nothing detects a forgotten raise automatically yet.

## Header

32 bytes, little-endian:

| Bytes | Content |
| --- | --- |
| 0-3 | `HPW1` |
| 4 | 1 for Survival, 0 for Creative |
| 6-13 | Save format, generation, registry, structures (`u16` each) |
| 16-19 | Seed |
| 20-25 | Game version, for support only. Never decides compatibility |
| 28-31 | Checksum of bytes 0-27 |

The other bytes are reserved and zero.

## Opening a world

- **CP47 and earlier** wrote only `HPS1` or `HPE1` and the seed. These worlds count as version 1 of everything. **They are refused since `GENERATION` and `STRUCTURES` were raised to 2** for the ecology terrain from `main`. The file is not modified.
- **Another version** is refused with exit code 3, and a damaged, locked or foreign file with code 4. The file is not modified. `Play.ps1` explains the problem and returns to the world list.
- **An interrupted creation**, where the header is incomplete, is finished on the next start.
- Executables from CP47 or earlier refuse the new header without changing the file.

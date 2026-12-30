# Hollowpeak roadmap — permanent direction and next milestones

Goal: a genuinely native, high-performance fantasy sandbox RPG replacement preserving original gameplay, procedural world identity, art and content. Rust 2024 simulation/client, wgpu Vulkan/WGSL renderer; Java reference stays for deterministic verification and asset preparation even after the runtime worker is removed. Do not confuse isolated Rust kernels with full runtime independence.

> **Policy update, 2026-12-29:** [BETA_POLICY.md](BETA_POLICY.md) no longer requires old saves or bit-exact Java terrain. Where P1 below asks for exact Java equality, the native producer needs only to be deterministic, tested and good. Raise the numbers in [SAVE_VERSIONS.md](SAVE_VERSIONS.md) when output changes.

## P0 — qualify integrated CP47 before more changes

Run the exact full Windows gate; fix failures with complete feedback, preserve CP44c fallback, perform disposable-world manual acceptance in CURRENT_HANDOFF.md. Record actual commit and evidence. Do not enlarge the pending batch until qualification. The Git commit created by package publishing attests the gate, not visual or performance acceptance.

## P1 — complete native world producer (engine)

- `RiverPath.java`, `RiverTileAssembly.java`, `RiverTraceFinish.java` isolate ordered stages; Rust ports are still missing. Use canonical Rivers.java and the new Java suites as oracles. Preserve IEEE bit behavior, Java hypot/float narrowing, tie/order and HashMap endpoint iteration, lake/tributary/waterfall ownership, bounded cache lifecycle and fallback. Add raw fixtures and independently verify full chunks before enabling by default.
- Integrate existing Rust `terrain_base`, `column_grid`, `drainage`, `springs`, `ground_chunk`, `river_profile`, `river_segments`, `mesh_*`, `water_emit` and remaining Java site/island/feature/geometry orchestration into an independent producer. Identify the smallest next stage by inspecting actual bridge.ps1 and Gen/Mesher/Rivers. Preserve HPL9 and deterministic output across cubic/smooth/native-base; avoid redesigning wire or save format without coordinated need.
- Acceptance: complete reference chunk/mesh/lighting/edits equality across seeds and negative coordinates, native-base opt-in until qualified; demonstrate native runtime works with Java worker unavailable, not just faster FFM calls.

## P1 — gameplay parity (can run in parallel with pure engine work)

- CP47 adds chest/bag organization, quick transfer, bulk craft, hotbar refill, nonterminal anvil upgrades. See GAMEPLAY_PARITY_CP47.md for deliberate limitations. Prioritize manual acceptance and real Rust replay checks.
- Next GP04: review GP04_PROGRESSION_CONTRACT.md; coordinate versioned journal and player/gear schema before persistent XP, levels, choices, perks, RNG or terminal upgrades. EP != XP. Preserve old saves, torn-write semantics, atomic world/player/gear state; no sidecar transaction or rarity hidden in durability bits. Implement migration and fault tests before exposing UI.
- Restore original specialty crafting, nearby-storage crafting (atomic multi-container transactions), combat, weapons, magic, alchemy, equipment identity, skills, NPCs/dialogue/trading/quests, settlements, creatures/mounts/pets, menus/HUD/character creation, music/ambience and full original content. Use actual Java behavior/assets as reference; avoid invented simplified replacement mechanics.

## P2 — streaming, persistence and frame pacing

- Profile first. `stream.rs`, `java_worker.rs`, `working_set.rs`, `journal.rs`, `gpu.rs`, `profile.rs`: bounded parallel generation is done, see [PARALLEL_LOADING.md](PARALLEL_LOADING.md). Next, port the ecology ground materials (see [PERFORMANCE.md](PERFORMANCE.md#ecology-terrain)), then plan towns and dungeons before the player reaches them. GPU ownership and resource lifetimes explicit. Test eviction, edit races, rapid travel, cancellation and memory bounds.
- Asynchronous crash-safe persistence: one ordered writer, bounded backpressure, durable acknowledgements, atomic transaction ordering, recovery/compaction, fail-stop on ambiguous I/O. Never trade away durability to report faster frames.
- Match render distance, quality, seed/scene, resolution and gameplay load; measure native fps and tail latencies, CPU/GPU timing and memory. Benchmark cold/warm generation and real traversal separately. No performance targets invented from synthetic workloads.

## P2 — graphics and shared materials (coordinate with cousin)

Preserve artistic style and original visual richness. Coordinate one versioned PBR material/asset pipeline: texture arrays/atlases, albedo/normal/roughness/metalness/emission, color space, UVs, IDs, pivots, collision, LOD and memory budgets. Do not fork formats or clobber upstream assets. Improve lighting/shadows, HDR/tone mapping, water/refraction, atmospheric effects, clouds, vegetation, particles and animation with matched quality. Existing water quality settings and fallback are useful; actual physical currents, exact natural water levels and complete PBR are not yet finished. Add GPU timing/validation and manual comparisons. Optional hardware ray tracing, DLSS/upscaling/frame generation only after solid baseline; distinguish native fps from generated fps.

## P3 — player-built dynamic structures

Read DYNAMIC_STRUCTURES.md and motion_scene.rs. Build ships, airships, houses, vehicles, elevators and machines from ordinary building components with stable assembly IDs, local block grids, local meshes/compound colliders, transforms, relative player movement, interactions and persistent state. Do not move static world chunks every frame or create a rigid body for every block. Plan stable local inventory addresses, rotating collision, joints, precision, networking-friendly identities and saves before a large implementation. Acceptance includes player riding/standing on moving/rotating assemblies, furniture interaction, save/reopen and bounded rendering/physics costs.

## P4 — extensibility and additional platforms

Modular gameplay and stable versioned interfaces for eventual sandboxed WASM mods, no runtime AI. Version asset and content IDs, limit mod resources and preserve compatibility. Optional rendering backends/RT/DLSS/FG, OpenXR VR and separately optimized mobile path without reducing PC capability or quality. These are future goals, not present capabilities.

## Working contract

Engine and gameplay may advance on independent feature branches; coordinate `main.rs`, journal/save, registry/exporter, world addressing, collision, input and shared materials before edits. Review and merge into experimental only with owner approval; keep main as reference. Small buildable commits, no force-push, no automatic releases. Update CURRENT_HANDOFF, parity, actual evidence and next focused task each milestone. If a test environment is missing, state that explicitly; do not claim it passed.

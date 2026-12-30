# Hollowpeak CP29 — native mesh output and furniture placement

Published baseline CP26 `9a4b3bcf5dca4f5e7df10f5e663d20dbdf626b71` remains the latest owner-qualified checkpoint. CP27–29 are cumulative source candidates; no new Windows feedback supplied. CP29 ports the transitional `Live.resolve` final material remapping, smooth-ground material selection, water depth (48-cell cap), leaf layer remapping and `Live.instances` furniture placement/orientation/lift/light output to pure Rust (`mesh_output.rs`). Both are called by the Java bridge via checked FFM extents; no copied nine-chunk voxel arrays and no retained Java pointers. The instance buffer is reusable, grows to the exact required count, and retries instead of truncating. Canonical tables are built from the original Java registrations after furniture registration and material loading. Only the currently exported furniture model IDs are affected; this is not a full furniture renderer or shared PBR integration. The original Java routines remain independent comparison oracles; verification returns original outputs after exact word comparisons. HPL8 wire format, original Java source under src/, assets, saves, dynamic-structure direction and dependencies unchanged.

Local validation: CP28 manifest verified, 12 extracted Java oracle scripts executed successfully (11 existing + new synthetic output fixture: 2 vertices, 1 leaf, 3 ordered instances, all 16 facing patterns). FFI descriptor argument counts and pointer/scalar types checked statically. Three standalone Rust tests and a real-table Java/Rust integration check (4,800 packed vertices, 144 leaf cards, >1,024 furniture instances, reuse/empty output) are added to the cumulative Windows gate, not executed here. No Rust/Cargo, JDK25, Windows PowerShell, full assets or GPU available. No measured performance improvement or full Java independence claimed. This removes two remaining Java-side postprocessing algorithms, not Java orchestration or all non-cube face emission.

Apply/validate CP29 before another broad source pass. Upload `native/target/browser-cp29/feedback.zip`; optional `VALIDATE.cmd -Benchmark` measures traversal. Installer accepts known CP26/27/28 file hashes and refuses unrelated edits. Publish only after successful validation and review. Remaining critical work: complete native world orchestration and remaining mesh emission, original gameplay/visual parity, integrate upstream shared PBR, then profile equivalent workloads. Preserve moving-assembly design in `native/DYNAMIC_STRUCTURES.md`. Do not mistake a kernel port for full runtime migration.

---

# CP28 current update

CP26 remains published/owner-qualified. CP27/28 source-only. Character motion now uses a read-only `MotionScene` seam and shared axis sweep. Static World remains the only production provider. Dynamic player-built structures are a long-term requirement; see DYNAMIC_STRUCTURES.md. Current static address, collision result, save and renderer assumptions are explicit debt for that feature. No rotating or moving assembly implementation or measured speedup. Qualify CP28 before further changes. Original parity and Java independence remain critical.

# Hollowpeak CP27 — gameplay integration and remesh batching

Baseline: published CP26 `9a4b3bcf5dca4f5e7df10f5e663d20dbdf626b71` on `experimental/renderer-optimization`. Owner log confirms publication and remote verification; main untouched. CP26 owner log directly shows 71 ordinary tests, release compilation and byte-identical cubic/smooth comparisons. Successful publishing receipt indicates the gate returned success; full final live/Clippy/GPU logs were not supplied. CP27 is a new source-only candidate; no CP27 Rust compilation or GPU acceptance yet.

## Implemented in CP27
- Original `Harvest.above` support classification (all 256 IDs), cactus-column and supported-object removal plans, shared Creative/Survival path. Native direct-to-inventory rewards and RNG rollback if any reward cannot fit; one existing durable multi-cell record. Preserve hanging props and special plants. Existing native tree-felling path remains separate; loose drops, full support cascade after felling and exact original tool/perk behavior remain open. Above a paired door, use its topmost cell intentionally.
- Seven original Home furniture aliases: three cookstoves use the native furnace, two beds use the existing sleep/respawn path, two mirrors/vanities open appearance settings. Existing storage export remains in use. No claim of complete Home parity, seating, daily rewards, magic, animations or full menus.
- Door safety subset of upstream main 1.0.2: reject a toggle when the proposed collision panel overlaps the player or a living creature, including either half. Unlike upstream, do not slide an occupant aside yet; no unsafe movement or journal mutation on refusal. Original toggle encoding, paired transaction and sounds retained.
- Batch world-edit remesh invalidation by four quadrant bits per touched chunk. Same +/-16-cell halo as prior code, including diagonals and negative coordinates; avoid repeated dirty/residency checks for large trees or cascades. No measured FPS gain yet. Water wake also covers ordinary multi-cell removals; tree felling behavior retained.
- No new dependencies, save formats, worker protocols or original Java/asset changes. CP27 requires published CP26 history; installer refuses unknown file changes, backs up and rolls back ordinary failures. Cumulative source snapshot includes previous reference-only fixtures; only Update.json paths install/publish.

## Validation and continuation
Eleven extracted Java reference suites reproduced under local JDK21, including 256 support classifications. Source-derived Home role fixture covers all 256 IDs (54 Home registrations). Independent Python models verify 16,384 single-cell and 1,000 randomized multi-cell halo comparisons, plus support and role tables. New Rust tests cover support planning, occupied doors, halo union, Home roles and live rewards/reopen/furniture interaction. They require Windows Rust/Cargo and prepared assets. No actual CP27 compilation, strict Clippy, PowerShell or GPU validation in browser.

Extract outside repo, close game/Codex, back up saves. Run APPLY.cmd then VALIDATE.cmd; upload native/target/browser-cp27/feedback.zip. Run PUBLISH.cmd only after success and review; it commits allowlisted files and pushes only the experimental branch with explicit confirmation, never main or force-push. If remote has advanced, coordinate integration; do not overwrite collaborator work. For feature branches use native/Validate.cmd. Use disposable worlds for interactive acceptance. Existing native save downgrade restrictions still apply.


Current priorities: see AI_HANDOFF.md.

---

# CP26 current status

CP26 is a rendering/streaming efficiency and collaboration pass, not additional gameplay parity. Latest owner-qualified evidence is CP23 (64 ordinary and 23 live tests, strict Clippy, five Vulkan smokes); CP24–26 source pending. Full native world orchestration, non-cube mesh emission, original gameplay/UI/graphics, shared prop materials and Java independence remain open. See HANDOFF.md and TEAM_WORKFLOW.md for the current gate; historical checkpoint notes below are not current acceptance claims.

# CP25 current status (supersedes historical status below)

Native graphics controls are now implemented in source (see GRAPHICS_SETTINGS.md): bounded live distance, camera/fog, shadows, volumetric clouds, grass, FOV, window size, FPS/VSync and fullscreen. This is not yet the original full options/menu system; material quality, true distant LOD, advanced graphics and complete native world orchestration remain open. CP25 adds no changes to generation, game rules, save format or original assets. CP23 remains the latest owner-validated milestone before interrupted clouds; CP24/25 qualification pending.

# CP24 current status (supersedes historical status below)

Codex CP23 adds native smooth/cube face emission, rivers, tree felling, bounded water flow, planted saplings, all 22 feature generators, island sampling/materials, and batched ground/cave vegetation placement. Latest Windows evidence: 64 ordinary + 23 live tests, strict Clippy and five Vulkan smokes passed before the interrupted rendering edits. CP24 is a source-only cloud correctness and validation update. Complete Java independence, full gameplay/UI/audio, original deferred/voxel-RT graphics, shared prop materials and full modding remain open. The table below is a partial coverage inventory, not a completion percentage. Upstream main 1.0.2 changes have not been merged.

# Native parity inventory

CP15–16 partial Mesher and MeshWriter port. ground.rs and cube.rs emit smooth ground and standard cubes, validated against Java HPL8 streams including negative coordinates and border edits. Dense overflow and non-cube geometry still use Java.

Local CP14 gate cleared the build, 81 Cargo tests, strict Clippy and five Vulkan smokes. The candidate entries below describe partial coverage. Manual interactive and full Java visual checks remain open.

CP14 candidate: application-owned Creative/Survival state; immutable frame description for camera, HUD, environment and actor rendering; bounded UI/material validation, cumulative furniture mesh bounds, adaptive HUD instance buffer and dimension-correct screenshot capture. No new full gameplay/world generation/graphics parity claim. Ten inherited Java suites reproduced; Rust and real asset/GPU checks pending. CP08 remains latest owner-compiled regression pass. See HANDOFF.md.

CP13 candidate: CPU-owned Fauna gameplay/hero clocks, read-only actor renderer, same-kind/LOD instancing with unchanged shader palette slots, checked streaming HPA2/HPH2 asset loading and unchanged-appearance gear cache, empty-spawn and invalid-gear guards. No new original world-generation or full gameplay/rendering parity claim. Original nine Java oracle suites plus synthetic exporter fixture oracle pass; real Rust/pack/GPU/manual checks pending. CP08 remains latest owner-compiled 44/44 regression pass. See HANDOFF.md, FOUNDATION_REVIEW.md and ASSET_PIPELINE.md.

CP12 candidate: bounded 60 Hz simulation clock with existing 120 Hz player substeps, render interpolation, optional FPS cap/VSync, focus/pause handling, nonblocking respawn and durable revival/travel snapshot, rig-cache fix, unchanged UI upload suppression and bounded CPU/journal instrumentation. This is not full original timing, gameplay or animation parity. No save layout or worker protocol change. All nine Java oracle suites reproduced; new Rust and real interactive tests pending. Latest owner-confirmed release/test evidence remains CP08 (44/44); CP09–12 not owner-qualified. See HANDOFF.md.

CP11 source candidate: two-cell door placement/removal/toggle for Creative and Survival, single survival item charge/loot, original mode-specific reach, door cues, bounded checksummed multi-cell persistence in both native save modes. Nine Java reference suites reproduced (16 new door actions). All CP11 Rust/live/Windows gates remain pending; CP08 is latest owner-reported release and 44/44 Cargo test pass. Existing native records readable by new source in principle, new batch records unsafe to downgrade. Original full openings/interaction rules, camera, furniture, creatures, menus, renderer and Java-dependent world generation remain partial. No new full generation stage or measured performance gain. See HANDOFF.md.

CP10 source candidate: original Mover density-contact kernel, adapted native player smooth collision response, natural cubic steps, shape/density-aware creature floor and camera/LOS, experimental smooth world mode with separate saves. Eight Java reference suites reproduced, including 216 new contact cases. CP08 remains latest owner-reported release and 44/44 Cargo test pass; strict Clippy blocked smoke. CP09/10 Windows gates pending. Still hybrid Java generation/meshing; complete Mover, gameplay, GUI, rendering and asset parity outstanding. See HANDOFF.md.

CP09 source candidate: CP08 owner release/standalone/27 ordinary+17 live tests PASS, strict Clippy fails one lint, final Vulkan smoke not reached. CP09 fixes reported lint; HPL8 metadata + native shape-aware selection and original density ray, plant offsets and liquids; stream residency/near-player request policy improved. Movement density, original placement/reach/camera and creature semantics still partial. No new terrain generation stage or full parity/performance claim. See HANDOFF.md and CODEX_NEXT.md.


CP08 recovery candidate: owner CP07 standalone Rust oracle/adapter/release build passed; Cargo regressions failed with missing detailed output. CP08 captures full test output, adds travel checkpoint publication and mesh index staging corrections. No new gameplay or world generation parity claimed. CP04 remains last reported full Windows pass. See HANDOFF.md.

CP07 source candidate: original block-shape collision boxes exported once via HPL7, native swept player body motion and automatic step-up/contact heights; prepared-tree path resolution replaces baked absolute paths. Player natural-ground density, shape-accurate targeting, multi-block interactions, creatures, complete world generation and rendering remain partial. No additional Java generation stage ported. CP04 latest owner-reported Windows validation; cumulative CP05–07 Windows compilation and live tests pending. See HANDOFF.md.

CP06 source candidate (CP04 latest owner-reported validation): survival snapshot/equipment and one block/container action now share a durable tag-4 journal record; stale storage is removed on block edit, saved inventory and furnace data validated, failed inventory insertion atomic. Runtime candidates: settled-center stream skip, GPU remesh reuse, static furniture reuse, precomputed frustum planes, streamed HPO1 CPU staging. No additional original Java gameplay/world/rendering parity claimed; CP05 remains cumulative and its native base-land candidate opt-in. CP06 extended native saves cannot be downgraded. Windows gate pending. See HANDOFF.md.

CP05 source candidate: CP04 owner transcript reports successful validation; manual gameplay still pending. Base climate/continent/biome calculation now has a Rust candidate (all five styles, 26 climate rows, 5120 Java reference inputs), kept opt-in for disposable smoke/bench only. Mesh density window, packed light and ordered surface-net positions/normals now use Rust in the hybrid worker; original shading, face/object emission and full overflow fallback remain Java. Worker startup/reply watchdog and lazy Gen scratch added. CP05 compilation/live tests pending. Do not infer complete world or rendering parity. See HANDOFF.md for remaining concrete replacement gates.

CP04 historical checkpoint (owner-reported validation passed): foundation reliability only (bounded journal replay, write-error poison, worker ownership and mesh checks, invalid ray guard). At CP04 packaging CP02/03 runtime verification was outstanding; the subsequent cumulative CP04 gate reported success. No new gameplay or rendering parity claimed. See HANDOFF.md for deferred architecture debt.

CP03 source candidate: ordinary non-island terrain material/density selection, surface cover, deep fluids, cave-wall lists and map colors ported to Rust with Java verification; shared original 2D simplex noise also used for cloud cover. Floating islands and all remaining base column/biome/river/feature/meshing stages remain Java. CP01.1 is latest owner Windows success; CP02 and CP03 runtime validation pending. 12 new Java fixture hashes over 768 columns reproduce locally; Rust tests are not yet executed.

CP02 source candidate: CP01.1 owner validation reports success. Ore veins and cave-wall ores, final cubic-bank sealing, and unlit worker RLE packing now have Rust implementations and independent Java fixture expectations; CP02 compilation and runtime validation pending. Java remains necessary for base columns, material selection, decorations and meshing. No new gameplay or rendering parity claim.

CP01.1: Windows PowerShell compatibility and validation preflight only; no additional feature-parity claims. CP01 source remains uncompiled in this environment.

**Browser CP01 source review:** status below incorporates recovered commits through `662610a` and the four interrupted working-tree edits. Newly added CP01 code is source-only; Windows compile and oracle verification are pending. Partial never means feature-complete.

Coverage index for src/hp and src/engine, grouped by Java source stem. Partial means only the named paths exist. Worker means the Java bridge still owns generation or meshing and does not guarantee every feature runs. Missing means no equivalent native gameplay or render path. Tests and controls are in HANDOFF.md.

| Java source group | Native coverage | Remaining |
|---|---|---|
| Main Startup Game, core Jobs Json Log M4 Store Window | Partial, main stream journal, winit glam | Full game lifecycle, options, Java save formats, job scheduling and diagnostics |
| Noise Gen Planet Lands Rivers Isles Craters Caverns Deepwell Frontier Wild Wilds Heights Summit Lair Dungeon Delve | Partial, Rust lattice/density, banks, ores, material classification, plant placement and tree geometry. Candidate base land, river shaping and island sampling | Java spring routing, island construction and dressing, tree sites, frontier, structures, landmarks, dungeons and alternate world features |
| Blueprint Houses Road Settle Town Place Places Den Home Props | Worker, Live | Native settlement generation, population, authored site state |
| Blocks Chunk World Mesher Space | Partial, world, stream, journal, ray, collision, smooth_contact, Rust unlit RLE, light, smooth ground and cube emission | Java assembly, water, grass expansion, props, plant and shape geometry, dense fallback, distant terrain, live simulation |
| Build Chooser Shapes | Partial, creative Forms | Placement UI, orientation and shape collision |
| Bag Items Materials Harvest Handcraft Tree | Partial, Rules, bag, survival, felling, garden, flow. Common tools, base recipes, loaded saplings and tree transactions | Area mining, loose drops, support cascades, full growth/skill effects, specialty crafting, flow at unloaded boundaries |
| Player Actor Swim, phys Mover | Partial, player survival travel and contact solvers | Controller, sprint and swim subset. Full slope movement, ledges, climbing, dodge, gliding, ladders, currents, hazards, status effects and death loot |
| Furniture Openings Decor Gear Arms Patina | Partial, furniture Furnish storage survival | Storage, bed, bench, furnace and two-cell doors operational in part. Hinges, seats, decor, generated contents and complete weapon visuals remain |
| Wear Suit Dress Trinket Charm Rarity Power Rune Ward | Partial, six equipment slots, armor mitigation/durability, starter clothing and persistence | Complete equipment, random quality, powers, charms, runes, accessories |
| Growth Skill Perk Perks Lore Achievement Marks Fallen Epitaph | Partial, survival travel | EP and base rest only. Level spending, perks, graves, discovery, achievements |
| Spell Magic Brew Spirit Deck CardArt | Missing | Magic, alchemy, cards and ability progression |
| Mob Beasts Fiend Herd Horse Lizard Pet Tame Riding Boat Route Separation Kin Folk Moods Watch | Partial, fauna biome/night spawning, basic movement, melee and loot | Full actor simulation, original navigation, threats, followers, mounts, vehicles |
| Ask Choice Court Dialogue Gossip Job Quests Shop Peso Loot Meat | Missing | NPC interaction, trading, quest and loot state |
| Bow Flail Hands Bare, combat Attack Fighter FirstPerson Gun Hits Style Weapon | Partial, melee timing, fist damage comparison reported, weapon meshes and damage | Full attack styles, targeting, guard, stamina, projectiles, recoil and hit reactions |
| Cast Person Maker Figure Morph Styles, anim Biped Body Crawler Face Fingers Flesh Gesture GroundStride Hair Models Motion Moves Pose Q Quad Ragdoll Relief Rig Sculpt Shape Soft Strand Visage Wings | Partial, exported original animal/hero meshes, skeletal skinning, starter clothing and appearance controls | Complete character creator, body/motion coverage, facial and procedural animation, ragdolls |
| Menu Hud Key Options Settings Radial Ease, ui Ui | Partial, Play.ps1 main creative survival, native pause/options/appearance subset | Original title, full menus, rebinding, controller, HUD, prompts, full inventory and crafting layouts |
| Atlas Book Chart Facts Guide Journal | Missing | Books, maps, tracking, field guide and journal |
| Sounds Music Tunes Voices Choir, audio Audio Qoa Synth | Partial, original effect samples through OpenAL | Full spatial/environmental and UI sound, voices and music |
| Textures Art Grounds Surfaces Finish Leaves, gfx Paint Pictures | Partial, Bake Icons terrain.wgsl | Relief, PBR maps, foliage variation and authored asset coverage |
| Air Weather FluidEffects, gfx Air Sky Fx | Partial, sky/water, weather maps, volumetric cloud march, moving cloud shadows and temporal filtering | Full atmosphere, particles, fog, underwater, reflections and visual parity |
| gfx Bodies Camera Gpu MeshData MeshWriter Quality Renderer Scene Voxels | Partial, gpu terrain.wgsl furniture | Original deferred passes, camera modes, culling, shadow cascades, AO, TAA, bloom, post, optional voxel RT and quality controls |

Shader references live in res/shaders. Compare mesh, foliage, gbuf, lighting, water, sky and shadow first, then cloudlib, clouds, cloudsh, fogvol and post. No equivalent workload performance claim.

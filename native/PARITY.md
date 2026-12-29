# Native parity inventory

Coverage index for src/hp and src/engine, grouped by Java source stem. Partial means only the named paths exist. Worker means the Java bridge still owns generation or meshing and does not guarantee every feature runs. Missing means no equivalent native gameplay or render path. Tests and controls are in HANDOFF.md.

| Java source group | Native coverage | Remaining |
|---|---|---|
| Main Startup Game, core Jobs Json Log M4 Store Window | Partial, main stream journal, winit glam | Full game lifecycle, options, Java save formats, job scheduling and diagnostics |
| Noise Gen Planet Lands Rivers Isles Craters Caverns Deepwell Frontier Wild Wilds Heights Summit Lair Dungeon Delve | Worker, noise kernels Live | Native terrain, biome, liquids, decoration, caves, landmarks, dungeons and world types |
| Blueprint Houses Road Settle Town Place Places Den Home Props | Worker, Live | Native settlement generation, population, authored site state |
| Blocks Chunk World Mesher Space | Partial, world stream journal + worker | Native meshes, density collision, lighting seeds, distant terrain, simulation |
| Build Chooser Shapes | Partial, creative Forms | Placement UI, orientation and shape collision |
| Bag Items Materials Harvest Handcraft Tree | Partial, Rules bag survival | Common tools and base recipes only. Tree felling, area mining, loose drops, specialty crafting, advanced trees |
| Player Actor Swim, phys Mover | Partial, player survival travel | Controller, sprint and swim subset. Smooth slopes, ledges, climbing, dodge, gliding, ladders, currents, hazards, status effects and death loot |
| Furniture Openings Decor Gear Arms Patina | Partial, furniture Furnish storage survival | Storage, bed, bench, furnace subset. Doors, hinges, seats, decor, generated contents, tool and weapon visuals |
| Wear Suit Dress Trinket Charm Rarity Power Rune Ward | Missing | Equipment slots, armor, random quality, powers, charms, runes, accessories |
| Growth Skill Perk Perks Lore Achievement Marks Fallen Epitaph | Partial, survival travel | EP and base rest only. Level spending, perks, graves, discovery, achievements |
| Spell Magic Brew Spirit Deck CardArt | Missing | Magic, alchemy, cards and ability progression |
| Mob Beasts Fiend Herd Horse Lizard Pet Tame Riding Boat Route Separation Kin Folk Moods Watch | Missing | Actor simulation, navigation, threats, animals, followers, mounts, vehicles |
| Ask Choice Court Dialogue Gossip Job Quests Shop Peso Loot Meat | Missing | NPC interaction, trading, quest and loot state |
| Bow Flail Hands Bare, combat Attack Fighter FirstPerson Gun Hits Style Weapon | Missing | Attacks, targeting, guard, stamina costs, projectiles, recoil, damage, hit reactions |
| Cast Person Maker Figure Morph Styles, anim Biped Body Crawler Face Fingers Flesh Gesture GroundStride Hair Models Motion Moves Pose Q Quad Ragdoll Relief Rig Sculpt Shape Soft Strand Visage Wings | Missing | Character creator, bodies, poses, skinning, hair, procedural animation, ragdolls |
| Menu Hud Key Options Settings Radial Ease, ui Ui | Partial, Play.ps1 main creative survival | Original title, pause, options, rebinding, controller, HUD, prompts, full inventory and crafting layouts |
| Atlas Book Chart Facts Guide Journal | Missing | Books, maps, tracking, field guide and journal |
| Sounds Music Tunes Voices Choir, audio Audio Qoa Synth | Missing | Audio engine, environmental and UI sound, voices and music |
| Textures Art Grounds Surfaces Finish Leaves, gfx Paint Pictures | Partial, Bake Icons terrain.wgsl | Relief, PBR maps, foliage variation and authored asset coverage |
| Air Weather FluidEffects, gfx Air Sky Fx | Partial, sky terrain.wgsl | Atmospheric integration and water subset. Weather, particles, clouds, volumetric fog, underwater and screen reflections |
| gfx Bodies Camera Gpu MeshData MeshWriter Quality Renderer Scene Voxels | Partial, gpu terrain.wgsl furniture | Original deferred passes, camera modes, culling, shadow cascades, AO, TAA, bloom, post, optional voxel RT and quality controls |

Shader references live in res/shaders. Compare mesh, foliage, gbuf, lighting, water, sky and shadow first, then cloudlib, clouds, cloudsh, fogvol and post. No equivalent workload performance claim.

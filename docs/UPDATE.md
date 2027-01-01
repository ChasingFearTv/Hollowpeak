# Hollowpeak update

## New: Perks of the Veil

* 70 new perk cards, each with its own painting. Many work with the weather, food, mining or your other cards.
* Six new guardian spirits: Varg of the Fjord, the Hollow Prior, the Queen of Thorns, the Sun Jackal, the Drowned King and the Red Oracle. Each ghost has its own colours, moves its arms and hands, and strikes in its own way.
* Do not go back to an older version with a character who owns new cards: it would remove them.

## Since 1.1.2: wolves, towns and a fix

* Wolves no longer stop to bite while their prey runs on, so their hunts succeed far more often. Keep your sheep behind a fence. How wolves attack you and villagers has not changed.
* More people meet on the town square around noon.
* **Fixed:** Options crashed for players who had chosen OpenGL in version 1.0.6.

## Since 1.1.1: living weather

* The weather now changes by itself in every world, old and new: clear and broken skies, drizzle, rain, downpours, thunderstorms, mist, fog, gusts, sleet, snow and blizzards. Dry lands have dust, volcanic land has ash, enchanted land has its own lights.
* It moves across the land. You can see rain coming, and mountains can have snow while it rains in the valley.
* Streets and roofs get wet, puddles fill and dry, snow settles and melts. Under a roof it stays dry. This is only for the eye: lightning does no damage and no snow blocks stay behind.
* Rain sounds different in the open, under a roof and in a cave. Thunder follows lightning after a moment.
* Options > Graphics has the new parts **Weather** and **Storms and preview**. You can turn lightning down or off, and look at any weather without changing your world. The volumes of rain and thunder are in Options > Game.
* **Fixed:** the game could stay behind unseen after closing and keep one processor core busy.

## Since 1.1.0: surfaces and waters

* Stone, wood, metal, soil and leaves now have real depth, shine and wear. Gold, copper and iron reflect like metal, leaves and ice let light through, and rain soaks soil but only wets metal.
* Water has the colour of its region: clear in warm lagoons, brown over peat, pale blue below glaciers. Rings spread from whoever wades, from shots, falling things and rain. Falls are made of strands and throw spray.
* Options > Graphics has two new settings, **Surface depth** and **Surface shine**. Auto follows your quality setting. Lower them first if your graphics card is slow.
* **In new worlds:** lakes, rivers and the sea have 24 kinds of ground, from reed sand and peat to coral rubble and black lava, and 24 kinds of plants and corals. Your existing worlds keep their land.
* The new grounds are also building blocks in Creative. In Survival, natural ones give the ordinary sand, clay or stone.
* A new world made with this version cannot be opened in 1.1.0.

## A new engine under the same game

* The whole game now runs as a **Rust** program and draws with **Vulkan**. It no longer contains or needs Java. Gameplay, content, your saves and how far you can see stay as they were.
* **Check for Update** in an older version brings you here. Your worlds and settings stay in `Saved Games\Hollowpeak`.
* The game now needs a graphics card and driver with **Vulkan 1.3**. OpenGL is no longer available. If the game cannot start, update your graphics driver first.

## One page for graphics

* Everything that changes the picture is on one page, **Options > Graphics**. **See the land** moves it to the side, so that you can watch what each option does.
* New options: frame pacing, render distance, window resolution, sun shadows, anisotropic filtering and water quality.

## Glass, crystal and ice

* Glass now lets you see through it. There are clear, smoke, rose, amber, leaf, sky and violet glass, frosted glass and stained glass, as blocks, slabs and panes. Panes in front of each other mix their colors.
* Sunlight that falls through stained glass colors the floor. Frosted glass blurs what is behind it. Ice and crystal bend it.
* Options > Graphics has two new settings, **Glass and ice** and **Glass reflections**. Auto follows your quality setting.

## Building materials

* 100 new building materials: stone, brick, wood, metal, roofs, crystal and more, as blocks, slabs and stairs. All are in Creative and can be crafted.
* **Block textures** in Options > Graphics sets the texture size to 256, 512 or 1024. Lower it if your graphics card runs short of memory.
* An older world stays readable in older versions of the game until you place one of these materials in it.

## New worlds

These need a new world. Your existing worlds keep their land.

* **Biomes are much larger.** Each is 2.5 to 4 times as wide as before, so it covers about 6 to 16 times the ground. Hills, rivers and settlements keep their size.
* Woods have clearings, thickets, young trees and scrub along their edges. Glassroot Basin has pools with crystal rims. Frostveil has level snow benches.
* People live in hamlets, villages, towns and large towns, from 4 to more than 100 buildings. There are six building styles. Everybody has a bed, and grown people have a place to work. Traders stand at market stalls in towns.
* Trails lead from where you start to the nearest settlement. Signposts at gates and forks name the next places and point the way.
* Three kinds of ruined towns: Drowned Quay, Bellfall and Briar Crown. Old broken roads lead there, and each hides a chest and the pages of somebody who saw it happen.
* Six new kinds of deep places, each with its own puzzle and a second way out: Ashen Crypt, Rootbound Abbey, Flooded Mint, Silent Refuge, Emberworks and White Signal. The last three are bunkers with small entrances. Look for what does not belong in the wild.

## Doorways

You can open or close either half of a door while standing in the doorway. If the panel needs a little room, your character steps aside. If there is no space, the door stays in place and shows “Door blocked”.

## Villagers and achievements

* Open **Journal > Achievements** to see all 24 milestones, their goals and base XP. Felling your first tree earns 15 XP, breeding a foal earns 80 XP and defeating a dragon earns 200 XP. Each milestone pays once per world. Previously completed goals stay unlocked. Creative mode and characters at the level cap can unlock achievements without earning more XP.
* Villagers have six different temperaments and two new regional voices with 40 recorded lines between them. Listen for changes as you make friends, turn up wounded or wear out your welcome. Other conversations use written replies.
* Both regional voices are clear now. Their recordings were damaged, so about two in five villagers spoke far too loudly and distorted.

## Launcher

After loading, select **PLAY GAME** or press Enter to start. **Check for Update** contacts GitHub only when you ask. If a newer Windows ZIP is available, the button changes to **Update**. Select it to download, verify and restart the game. If GitHub provides no checksum, the launcher opens the release page for a manual download. You can play offline.

## Windows startup fix

Extract the entire ZIP into a new folder and open Hollowpeak.exe. A small loading window shows the current step and elapsed time. The game chooses first-launch graphics settings from the GPU and CPU. Existing settings take priority.

If startup still stalls, open **Hollowpeak Safe Mode.cmd** in the same folder. It uses a smaller window, low graphics and no sound for this session. Game saves still work. Your graphics and controls stay unchanged after you close it.

If you need to report a startup problem, copy `%USERPROFILE%\Saved Games\Hollowpeak\log.txt` before restarting. Each launch replaces the log. Include the last loading step and how long you waited.

## Shoulders, Creative mode and liquid effects

* The shoulders slope smoothly into both arms. Tunics and cuirasses include fitted leggings when the leg slot is empty. Those leggings are cosmetic. Rare and higher plate pieces have rolled edges and raised ridges.
* Ground sprinting is 12% faster. The field of view widens as you gain speed and streaks fade in at the edges of the screen.
* Creative characters have unlimited health, stamina, mana, XP and enchantment points. Use Character > Level up to train for free, even after reaching level 50.
* Open Character > All cards to choose any perk. Click to equip or raise its rank. Right-click to remove a rank. All 30 slots are open in Creative, and each card keeps its usual maximum rank.
* Water rolls in small waves. Molten rock flows between drifting plates of crust, throwing up sparks and smoke. Look for blue water drops or glowing orange lava drops under ceilings one or two blocks thick. These are warnings and do no damage.

## Character update

* The player and adult humanoid villagers have new male and female body shapes, softer elbow and knee bends, and a smoother jaw and nape. The editor shows a more upright stance. Your saved sliders and hairstyle numbers still work.
* The Hair tab adds Tidal waves and Wind swept. Short locks follow the head more closely. Shirts, leggings, boots and armor follow the new body underneath.
* Tool and melee grips are narrower. The fingers close around the finished handle.
* At biome borders, local patches of plants and ground now overlap. Look for snow on the crowns of trees in cold regions and on snowy slopes.

The adult bodies use adapted CC0 geometry and shape targets from the [MakeHuman community](https://github.com/makehumancommunity/mpfb2/tree/master/src/mpfb/data). Hollowpeak retains its own skeleton, face controls and animations.

## Frontier Plus

Start a new world for more settlements and winding travel routes. Existing worlds keep their original layout. Watch for toppled pillars in the Ruins of Caldris and explore Gloam Barrows, Dawnspire Gardens, March of the Keep, Glassroot Basin, Cinder March, Moonlit Sanctuary, Briar Court, Ivory Reach, Frostveil Steps and Saffron Bazaar. Most travelers are peaceful. Their notes point to local destinations.

* Craft a bow at a bench with 4 sticks and 3 fiber. Make 8 flint arrows with 2 sticks, 1 feather and 1 stone. At the bench, add coals, ice or a venom fang to upgrade arrows. Right-click to switch tips. Hold left-click to draw and release to fire.
* Try Bowyer for more arrow damage or Thornblood for shorter poison effects. With Polymorph equipped, press X to transform, scroll to change form, left-click to attack and right-click for a special power. Press X again to return early. Forms last up to 24 seconds. Use R for a heavy attack. Each of the 33 forms has its own special power. Switching forms cancels pending impacts and summoned allies. It keeps your current cooldown.
* Look for Ice Lance, Tempest and Purify. Watch the lower left for timed effects. Check the character sheet for details.
* Base health is one row of ten hearts. Each health upgrade adds half a heart. Existing characters use the new health scale. Pesogems move from inventory slots into a wallet that stays with you after death.
* Outdoor encounters are less frequent. Roaming undead rise at night. Skeletons also rise at night in dungeons and at shrines. If a site is quiet, come back after dark. Creatures that have already emerged can survive sunrise. Monster sizes vary, stronger enemies have more health and ordinary enemies can drop up to four loot stacks. Pesogems and enchanting points are scarcer.
* On the road, thieves are uncommon. Starting on your second night, a lone Nightblade may challenge you. Watch for the warning before the attack.
* In Options > Game, choose **Hide current song** during a recording to remove it from rotation. **Restore hidden songs** undoes your choices. These controls leave your music files untouched.
* First-person guns have adjusted sights. Windows have clear openings even at close range. Cobwebs cross diagonally to fill a block. The game handles missing shape names when displaying items.

### Polymorph field notes

* A dragon breathes a stream of flame, frost, lightning or poison. A hydra strikes in three beats. A drake uses its wings to push enemies back.
* The queen hatches a brood. The lich raises spectral allies. The tollkeeper rings a bell and calls reinforcements. These temporary allies leave no loot.
* The toad's tongue and the salt captain's hook can pull a target into melee range. The weaver throws a web and the widow's barbs cause bleeding.
* The troll regenerates unless it is burning. The wraith siphons magic. A gutter thief takes a small amount from an enemy's existing purse.

## Default controls

| Action | Control |
| --- | --- |
| Learn a spell or improve it | Hold its book and right-click |
| Cast the selected spell | G |
| Cycle spells | Tap T |
| Cycle equipped guardian spirits | Tap H |
| Choose from a wheel | Hold T or H, point with the mouse, then release. Release in the center to cancel. |
| Cycle backward | Hold Shift while tapping T or H |
| Dual wield | Put swords, rapiers, one-handed axes or maces in adjacent hotbar slots. Select the first, remove your shield and press Ctrl + F. Repeat to switch back. |
| Use a shield | Equip a shield with a one-handed weapon |
| Change style | F with a melee weapon that has an alternate style |
| Heavy attack | R with a melee weapon. Try a greatsword spin or hammer slam. |
| Open or close a window or door | Point at the frame or door and right-click |
| Search a container | Right-click. For the Raven Bureau and Saint Reliquary, use Ctrl + right-click to access storage. |

The Controls screen shows your current bindings. Spells need enough magic power and time to recharge. Equip spirit cards before opening the guardian wheel. The next choice appears in the lower left after switching.

## Characters and combat

* The Identity tab offers optional pronouns and LGBTQ+ identity. Pick a suggestion, type your own or leave either field blank.
* Horses avoid combat and stay near where you leave them. The riding pose places the rider higher and spreads the knees around the horse.
* Characters push apart when they have room. Lizard tails swing from their resting pose. Villager greetings stay put while the conversation is open.
* Residents return home, close nearby doors and lie down when a bed is available. Guards still keep watch and alarms wake the village.
* Weapon families have different opening moves and combos. Large melee weapons use both hands. Sharp swings cut grass, and the first-person staff sits lower.
* Starter weapons deal less damage, and damage increases as you progress. Legendary equipment is rarer. Ordinary wildlife gives species-specific materials.

## Exploring and building

* The royal barrows beneath the giant stone swords now have undead kings and boar guards. In combat worlds, undefeated bosses can return if they were missing while their guards remained. Cleared sites stay cleared.
* Natural lava turns to hard obsidian where it touches water. Bring a tier-four pick or better.
* Barrels, crates, coffins, sacks and other storage pieces hold items. Naturally generated containers can contain loot. Placing one yourself starts it empty.
* Lay matching rugs side by side in a rectangle for one centered design. Different colors remain separate.
* Furniture bases sit level, and smooth soil meets the edges of built paths more closely. Window frames now have clear openings. Near structures replace their distant meshes when you approach.

## Saves

Existing characters can leave the new identity fields blank. Keep a backup before opening a valued world. Older builds may not understand new blocks or identity data saved by this update.

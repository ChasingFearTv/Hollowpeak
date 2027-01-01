# Weather

The weather is a forecast, not a dice roll per frame. It follows from the seed, the place and the time of the world, so the same world has the same weather on every PC and after every start. It only changes what you see and hear: no damage, no fires, no floods, no snow blocks.

## How it works

| Part | File in `game/weather` |
| --- | --- |
| 21 states, 13 kinds of sequences, 10 climates | `weather.json`. `tools/weather_table.py` makes `table.rs` from it |
| The forecast for a place and a time. A sequence takes 420 seconds and moves across the land | `forecast.rs` |
| Regions, preview, sky and light, numbers for the shaders | `mod.rs` |
| Wet ground, puddles, snow, roofs, saving | `ground.rs` |
| Rain, snow, dust and ash in the air, lightning | `effects.rs` |
| Sound in the open, under a roof and in caves | `audio.rs` |
| F9 panel, settings, preview | `panel.rs` |
| Checks in the running game | `probe.rs`, `survey.rs`, `bench.rs` |

**The weather is the only source of rain, wetness, puddles and snow.** The materials only say how a surface reacts: soil soaks it up, metal gets a film of water. `Renderer.wet` and `puddles` are there for test scenes and are 0 in the game.

- Near the player, 48 by 48 columns each have their own wetness, puddles and snow, and their own roof. A roof, a tree or a bridge keeps them dry.
- Land further away uses one value for every 128 blocks (`wxLand`), for two heights. That is why distant mountains turn white too.
- Precipitation falls as snow when it is cold: 0.055 degrees less for every block upwards. A mountain can have a blizzard while it rains in the valley.
- The block of numbers for the shaders is almost full: 16,288 of 16,384 bytes. Anything new has to replace something.

Every world keeps `weather-v1.dat` beside its other files. A world without it, or with a damaged one, works: the last 20 minutes are worked out from the forecast. Older versions ignore the file. The settings lie in `weather-v1.cfg` in the folder of the game's own files.

## Look at it

**Options > Graphics > Storms and preview** shows any state, or all 21 in two minutes. A preview never changes the world.

| Key | Does |
| --- | --- |
| F10 | Starts the tour through all states |
| F9 | Opens the small weather panel |
| F4 | Pauses the preview |
| F2 | Next state |
| F5 | Back to the natural weather |

A natural storm you can see coming: seed 1337, X -1309, Z 273, Day 14 at 15:00. Look west-northwest. The rain arrives about a minute later and is gone after five and a half.

## Checks

| Check | Proves |
| --- | --- |
| `cargo test --features tests --lib weather` | 480 given forecasts, no jumps, the same film at every frame rate, saving, loops of sound |
| `-DweatherProbe=true --check <folder>` | All states, settings, no flashes, roof, and rain, snow and melting snow before and after opening the world again. Works with the packaged game |
| `-DweatherProbe=again --check <same folder>` | The same three after a new start of the program |
| `--run Play weatherproof`, `HP_CASE=storm` | Finds a natural storm with an open view and follows it. With `HP_KEEP=<new folder>` it saves the world at that moment instead, so that a person can watch |
| `HP_CASE=shelter` | The open, a house, no roof, a bridge, a cave: what is dry and what is heard |
| `HP_CASE=thaw` | Natural snow that falls, lies and melts |
| `HP_CASE=pages` | Every weather option, with the mouse |
| `HP_CASE=survey` | Dust, ash, magic, tundra, jungle, coast, night and sunrise |
| `--run Play wxlook`, `HP_LOOK=town:rain,coast:clear` | Pictures of any state at any place |

Always give `-Dhp.home=<test folder>`.

## Limits

- Ground that gets a new roof is dry at once.
- Only the highest surface of a column can be wet or white. Ground below a bridge stays dry even when the wind drives the rain.
- Distant rain is drawn in front of the sky. Hills in front of it only fade in the mist.

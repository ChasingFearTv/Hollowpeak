# Weather recordings

Created for Hollowpeak in the owner's ElevenLabs account using Sound Effects v2, one generation per prompt. Rights depend on the account plan and applicable ElevenLabs terms. The owner was asked to check them and approved the release with these sounds on 2027-01-01.

| Files | Generation ID | Source prompt |
| --- | --- | --- |
| rain.wav, shower.wav, eaves.wav, drips.wav | bRYjfIQB9e3B9ruMbvPJ | Steady soft outdoor rainfall pattering on grass and broad leaves, distinct gentle droplets against a diffuse distant shower, quiet countryside field recording, rain alone. |
| wind.wav | uzZr5p1f4ynEbZ0dHsaE | Cold mountain wind gusts breathing through distant pine branches, soft low hollow swells and airy rustling needles, clean natural field recording of wind alone. |
| thunder.wav | 4ppLxTGvBPxcPOFFLXBt | Single thunderclap over a broad valley, crisp onset then deep rolling echoes rumbling away to silence, isolated natural thunder. |

Prepared offline as 44.1 kHz stereo signed PCM16. Rain variants use layered drops, filtered room tone and isolated impacts. Wind and rain have equal-power loop joins. The one-shot thunder has a tapered tail. The executable needs no network service or API keys.

These recordings are Git LFS files and the compiler puts them into the program. A build needs the real files: `git lfs pull --include="game/weather/audio/*.wav"`. `tools/windows_release.py` and the team checks fetch them.

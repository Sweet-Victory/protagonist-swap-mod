# NPC tattoo filter evidence

The menu filters exact kit and variant pairs for the selected donor model. A pair can be absent from an outfit. The experimental entries come from a limited outfit sample and need game testing.

| Donor model | Kit and variant | Evidence |
| --- | --- | --- |
| `cs_vicki` | `9349b1d7:44e21c90`, `56c8472f:44e21c90` | Removing the two together worked in a Lucia-to-Vicki game test. Both are in the head appearance. [Vicki test build](https://github.com/PairRoc/protagonist-swap-mod/commit/917fd841e2b68764354e570faad8817b9b23557b) |
| `cs_doug` | `3023b721:44e21c90` | Save Garage preset and Modmee outfit sample. Modmee labels the kit as a chest tattoo. |
| `cs_marcel` | `0335443c:44e21c90` | Save Garage NPC appearance. Modmee labels the kit as a stomach tattoo. |
| `cs_raymond` | `598b2a1e:44e21c90` | Save Garage NPC appearance and Modmee outfit sample. Modmee labels the kit as a back tattoo. SixNG also documents a chest tattoo whose exact pair remains unknown. [SixNG upper-body renders](https://github.com/holdmysocks/SixNG/pull/561) |

The pairs come from the [Save Garage presets](https://github.com/NotHGM/save-garage/blob/8f4a7f3c96e5f958f61621b8471b07e8d2c0a1f6/engine/charlooksdata.py), [generated NPC appearances](https://github.com/NotHGM/save-garage/blob/8f4a7f3c96e5f958f61621b8471b07e8d2c0a1f6/engine/charlooksnpc.py) and [Modmee outfit samples](https://github.com/Modmee/modmee-character-editor/blob/v0.31.2/source/src/people_pieces.inc). Modmee stores the [appearance kit IDs](https://github.com/Modmee/modmee-character-editor/blob/v0.31.2/source/src/zrox_tables.hpp) and [tattoo categories](https://github.com/Modmee/modmee-character-editor/blob/v0.31.2/source/src/zrox_appear.hpp) in aligned tables.

## Documented tattoos awaiting exact pairs

| Donor model | Documented area | Evidence |
| --- | --- | --- |
| `cs_abel`, `cs_monalisa`, `cs_zeek` | Upper body | [SixNG decoration set findings](https://github.com/holdmysocks/SixNG/issues/385#issuecomment-7248529070) |
| `cs_andy` | Both arms | [SixNG projection findings](https://github.com/holdmysocks/SixNG/issues/385#issuecomment-7226723476) |
| `cs_bledar`, `cs_diego_lamora`, `cs_gabriel`, `cs_santiago_lamora`, `cs_shane` | Neck | [SixNG head and neck renders](https://github.com/holdmysocks/SixNG/pull/558) |
| `cs_mario_the_dancer` | Arms and chest | [SixNG upper-body renders](https://github.com/holdmysocks/SixNG/pull/561) |
| `cs_viper` | Face, neck, chest and both arms | [SixNG projection findings](https://github.com/holdmysocks/SixNG/issues/385#issuecomment-7226723476) |

For a game check, choose a donor and an outfit where the relevant tattoo is visible. Set **Original tattoos (test)** to **Off** in F5 and compare the same outfit. A log line containing `decoration filter kept out` reports the exact pair the mod removed. Repeat with **On** to check that the original appearance returns.

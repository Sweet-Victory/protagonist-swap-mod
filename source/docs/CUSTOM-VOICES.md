# Custom voice packs

You can give Lucia, Jason or both a different recorded voice while keeping their current models, outfits and moves. A pack follows the **original speaking role**. For example, Lucia can play as Mandy and still use the same custom lines she uses as herself.

## Try a pack

1. Close the game. Keep one active copy of Protagonist Swap. Back up your mod, settings and any previous packs outside the mods folder.
2. Place one or both verified [VVPK v1.0](PACK-FORMAT.md) files beside the loaded mod DLL. Use the exact names below. A source build contains no recordings.
3. Start the game. Open **Page Up** or your configured menu key. Leave **Mod** on and check **Use custom voice if available** below it. The checkbox starts on, including with an older INI. Enter, Left, Right or controller A changes it.
4. Trigger a line you know is covered. To compare voices, uncheck the box and reload the scene. The setting affects new reads. Already buffered audio can outlast the switch.

If the voice changes in gameplay but sounds original in a cutscene, [check that scene separately](#when-only-a-cutscene-sounds-original). A pack can cover one version of a line and leave another untouched.

| Filename | Original speaking role | Appearance |
| --- | --- | --- |
| `fem-protag-voice.pack` | Lucia | Any, including Lucia herself |
| `male-protag-voice.pack` | Jason | Any, including Jason himself |

One checkbox controls both files. The mod saves `use_custom_voice = on` or `off` in `protagonist-swap.ini`. To remove just one voice, move that file outside the mods folder while the game is closed. Restart after adding, removing or replacing packs. The game needs no inference software or model weights.

### How the Vicki option works

| Female file at startup | Lucia's dialogue |
| --- | --- |
| Missing | The existing **Vicki voice** option applies only while Lucia plays as Vicki and Vicki audio is available. All other appearances keep the original voice. |
| Valid, custom voices on | Covered lines use the custom voice on every model. Other lines keep the original voice. |
| Present, custom voices off | Original dialogue, even while playing as Vicki. |
| Present but unreadable, invalid or for the wrong archive | Original dialogue. The log records the failure. Remove the file and restart to restore fallback eligibility. |

The Vicki option is separate from the shared checkbox. It needs `vicki_voice = on` and uses the existing external pack if present (`pack=` in `vicki-voice.ini`, normally `vicki-voice.pack`). Otherwise it looks for the release's embedded voice. The row appears when the fallback has loaded and Lucia plays as Vicki. A valid Jason pack can coexist with that fallback.

Jason keeps his original voice when his pack is missing, rejected or switched off. If **two validated packs overlap in archive bytes**, both are refused. Keep each shared scene edit in a single pack. Turning **Mod** off stops all replacements on new reads. The existing `enabled=0` setting and separate voice mod checks still take precedence.

## What a pack contains

A pack stores equal-length replacements for precise byte ranges in one edition of `story000.rpf`. The loader checks candidate files independently against the same archive, combines their range indexes at startup and keeps their audio data separate. A single completed read can include ranges from both speakers. Replacement happens in the read buffer. The archive stays unchanged.

VVPK has no trusted speaker tag. The filename chooses the slot and the author chooses the ranges. Renaming a pack cannot move its lines to another character. A pack for the wrong role may pass structural checks and still change the wrong person's dialogue.

### A small authoring pilot

Start with a few isolated lines for one speaker. Use original performances or recordings and models you have permission to use. The [format specification](PACK-FORMAT.md) describes the binary tables. Keep recordings, indexes, packs and listening exports private. The code licence grants no rights to the game or release audio.

1. Match the exact archive, bank offset, stream number and line ID to a verified speaker map. Keep an ID for each take. Hold ambiguous lines aside. A subtitle alone cannot establish the bank or speaker.
2. Decode a reference and prepare one performance per ID. Match its sample count, pauses, speech onset and level. Compare a normal sentence, a quiet line, a shout and a whisper. Listen for lost consonants and clipped endings.
3. For standalone dialogue, encode to the original packet layout. Preserve the stream length, silence slots and padding. Compare the source, edited WAV and decoded replacement. Record source, settings and output hashes after each successful job so interrupted batches can resume.
4. For a cinematic mix, locate the exact speaker window. Preserve room sound and other actors. Listen to the original mix, isolated voice, replacement and remix. Keep untouched channels intact. When both roles share packets, produce one reviewed edit or leave those packets original. An edit that contains both voices follows the one pack that owns it.
5. Check every original range against the archive before installation. Test the pilot in game before rendering a larger batch. Record excluded IDs and keep them original.

This change covers playback. It ships no dialogue index, conversion queue, trained model or pack. Existing authoring scripts under [voice-pack-tools](../voice-pack-tools/) and [cutscene-voice](../tools/cutscene-voice/) have their own input and environment requirements.

## Verify the build

On Windows x64 with Rust MSVC, the Windows SDK and C++ build tools, start at the repository root. The default tests use synthetic voice data.

~~~powershell
Set-Location .\source
cargo test --locked -- --test-threads=1
cargo build --release --locked
~~~

For an optional read-only check, set these paths to one local pack and its matching archive. Repeat for the other speaker if needed. This checks pack structure, audio data CRC, archive guards and the original CRC of each range. Check the two packs together in the runtime for cross-pack conflicts.

~~~powershell
$env:VV_PACK = 'D:\Voices\fem-protag-voice.pack'
$env:VV_ARCHIVE = 'D:\Game\pack\story000\story000.rpf'
cargo test --locked real_startup_checks -- --ignored --nocapture
~~~

## If the original voice still plays

Read the **latest startup** in `protagonist-swap.log` and `vicki-voice.log` beside the active DLL.

| Look for | What it tells you |
| --- | --- |
| `audio reads via` | Which host module the voice worker selected. Check for a separate mod or duplicate DLL if the worker did not start. |
| `VOICE Lucia=custom Jason=original` or another pairing | Which sources loaded. The current model and toggles still control eligibility. |
| `PACK FAIL`, `GUARD FAIL`, `RANGES FAIL`, `STATE OFF` | Check filenames, pack integrity, edition and overlapping ranges. Keep verification enabled. |
| `STATE ARMED` | Validation succeeded. With `dry_run=1`, the log instead reports `DRYRUN` and audio stays unchanged. Restore `dry_run=0` and restart to hear edits. |
| `HOOK H1 ReadFile darner_native.dll ok` | On Darner Native, the synchronous read handler is installed. Other runtimes can use H2. |
| Increasing `story000` reads, then `SPLICE` with the expected role | The game reached covered bytes. Compare `spliced` and `missed` in `STATS`. One spoken line can span multiple reads or ranges. |

On Darner Native a successful H2 install can still show zero story reads. Check H1 after the world loads. A settings message such as `custom=true` alone only confirms that the checkbox permits custom voices.

### When only a cutscene sounds original

Some packs only cover standalone dialogue. **If the voice changes halfway through a conversation, check individual replies.** A pack can replace the opening and closing lines of a recording while leaving the middle untouched. In one test, the game read all 82 replacement ranges in a recording with zero misses. Together they covered just three passages.

1. **Repeat the same route.** Restart after replacing a pack. Confirm the pack ID and role in the latest session, then enable custom voices before loading the scene. A scene reached through a save load, normal play or a replay can use a different recording even when the subtitles match.
2. **Listen for a pair of lines.** Pick the first reply that sounds original and the nearest one that sounds custom. Note their approximate times from the start of the scene. If the entire scene sounds original, check a familiar gameplay line too. For a comparison, turn custom voices off, reload the same way, then restore the setting.
3. **Read the counters in context.** `missed=0` tells you about attempted replacements. Dialogue omitted from the pack produces no missed replacement. The optional `cut_splices` counter counts writes inside a configured diagnostic byte window. With `cut_window` unset, zero is normal even when cinematic dialogue changes.

When reporting a gap, include the pack ID, role, checkpoint, how you reached it and whether the problem repeats. For example, “Loading a save at the checkpoint, the first reply at about 8 seconds sounds custom, the next at 12 seconds sounds original. Same result after restarting.” A short excerpt with relevant `SPLICE` byte intervals can help. Remove personal paths and keep saves, dialogue and game audio private.

For authors, match the read intervals to the actual packets for each reply. Decode both replies from the finished pack and listen to the transition. The [companion authoring guide in PR #84](https://github.com/Sweet-Victory/protagonist-swap-mod/pull/84) explains how to check gaps inside edited recordings, recover missing timings and preserve earlier edits.

### Regression checks

For a regression pass, test both stock models, a swapped model, both packs together, one pack alone, the Vicki fallback with both checkbox states, a missing line and Mod Off. Restart once to check persistence. Listen to familiar dialogue as well as reading the log.

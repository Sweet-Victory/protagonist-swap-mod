# Make a custom voice pack for Lucia or Jason

Build a small dialogue pack, listen to what the game will decode, then scale up. You can perform the lines yourself or use a voice converter. **The builder takes finished WAVs.** The game reads a [VVPK v1.0 file](PACK-FORMAT.md) and needs no voice model or inference software.

- **New to this?** Try [the offline example](#try-it-without-the-game) first. It generates two tones, one per role, and a comparison page.
- **Starting with your own game files?** [Prepare a five-line project](#1-identify-the-speaker-and-the-exact-stream), [record or convert the lines](#2-preserve-timing-and-delivery), then [build and verify](#3-build-and-verify-isolated-dialogue).
- **Already have indexes and audio?** Check the [input formats](#manual-inputs) and [command reference](../voice-pack-tools/buildpack/README.md).
- **Hearing the original actor in a cutscene?** [Find the recording and recover its timing](CINEMATIC-TIMING.md). If only some replies changed, [check for gaps inside edited recordings](CINEMATIC-TIMING.md#check-coverage-inside-a-recording).
- **Ready to play?** [Installation](#5-check-the-pack-in-the-game) needs a compatible runtime such as [PR #83](https://github.com/Sweet-Victory/protagonist-swap-mod/pull/83). This tooling works independently. It leaves the mod DLL and game files unchanged.

Use only audio, performances and models you have permission to use. Keep the project outside the repository and the game directory. Original audio, dialogue tables, generated packs and HTML listening pages can contain material you may not redistribute. The code licence covers code only.

## Try it without the game

Use 64-bit Windows, PowerShell, the .NET Framework 4.8 C# compiler, and an FFmpeg build with the `libopus` encoder on PATH. The example, optional metadata helper and listening page use Python 3.9+ with only its standard library. Run `ffmpeg -encoders | Select-String libopus` and `python --version` to check your tools. The compiled builder itself needs no Python.

Start at the repository root, the directory containing `source`. The example creates a fresh project under your temporary directory. It uses no game, model or microphone.

~~~powershell
$tools = Join-Path (Get-Location) 'source\voice-pack-tools\buildpack'
& "$tools\build.ps1"
$demo = Join-Path $env:TEMP ("voice demo " + [guid]::NewGuid().ToString('N'))
python -B "$tools\smoke_test.py" --example $demo
if ($LASTEXITCODE) { throw 'Example generation failed' }
Push-Location -LiteralPath $demo -ErrorAction Stop
try {
    $inputs = @('--archive', '.\test.rpf', '--awc', '.\banks.csv', '--wavs', '.\converted')
    foreach ($role in 'lucia', 'jason') {
        & "$tools\buildpack.exe" build --speaker $role --lines .\jobs.tsv @inputs
        if ($LASTEXITCODE) { throw "Build failed for $role" }
        & "$tools\buildpack.exe" verify --speaker $role @inputs --lines .\jobs.tsv --listen ".\review-$role"
        if ($LASTEXITCODE) { throw "Verification failed for $role" }
    }
    python -B "$tools\review.py" .\review-lucia\listen.tsv .\review-jason\listen.tsv --out .\compare.html
    if ($LASTEXITCODE) { throw 'Could not make the review page' }
    (Resolve-Path .\compare.html).Path
} finally {
    Pop-Location
}
~~~

Open the printed path in your browser. The **Source** tone should have a different pitch from **Converted**. **Packed and decoded** should sound close to **Converted**. The first role goes up in pitch and the second goes down. Both checks should print `ALL CHECKS PASS`. Inspect `$demo` for two packs, the WAVs and the two input tables. Keep those toy packs out of the game. Their guards match only `test.rpf`.

For the full set of automated checks, start again in the repository root.

~~~powershell
Push-Location .\source\voice-pack-tools\buildpack -ErrorAction Stop
try {
    .\build.ps1
    python -B -m unittest -v test_prepare
    if ($LASTEXITCODE) { throw 'Metadata tests failed' }
    python -B .\smoke_test.py
    if ($LASTEXITCODE) { throw 'Builder tests failed' }
} finally {
    Pop-Location
}
~~~

## 1. Identify the speaker and the exact stream

A pack targets **one specific** `story000.rpf`. Record the game build, archive size and a content hash. Rebuild the index when the archive changes. An address from another build can point at unrelated bytes. The builder handles standalone mono dialogue streams. Leave shared scenes and effects aside for now.

### Prepare a project from SixNG metadata

This is one route to the two manifests. For other tools, use [manual inputs](#manual-inputs). The optional [prepare.py](../voice-pack-tools/buildpack/prepare.py) reads the metadata layout from SixNG 0.56.0. SixNG is a separate tool. Add its executable to PATH or set `$six` to its absolute path. Use a new private work directory. Start in the repository root. Replace the sample paths. Indexing and the metadata exports can take time and disk space.

~~~powershell
$repo = (Get-Location).Path
$tools = Join-Path $repo 'source\voice-pack-tools\buildpack'
$six = (Get-Command sixng.exe -ErrorAction Stop).Source
$env:SIXNG_GAME = 'D:\Game'
$env:SIXNG_WORK = 'D:\Voices\index-work'
$story = 'pack/story000/story000.rpf'
$archive = (Resolve-Path (Join-Path $env:SIXNG_GAME $story) -ErrorAction Stop).Path
$links = Join-Path $env:SIXNG_WORK 'story-links.json'
$index = Join-Path $env:SIXNG_WORK 'index\audio_pack_story000_story000.json.gz'
& $six index $story audio.rpf
if ($LASTEXITCODE) { throw 'Archive indexing failed' }
foreach ($name in $story, 'audio.rpf') {
    & $six audio $name --limit 1
    if ($LASTEXITCODE) { throw "Audio index failed for $name" }
    & $six audio-meta $name --out (Join-Path $env:SIXNG_WORK 'metadata')
    if ($LASTEXITCODE) { throw "Metadata export failed for $name" }
}
& $six dialogue-links --conversations $story --out $links
if ($LASTEXITCODE) { throw 'Dialogue linking failed' }
python -B "$tools\prepare.py" --index $index --links $links --list-speakers --limit 10
if ($LASTEXITCODE) { throw 'Check the index and link paths' }
~~~

If you already have the matching SixNG files, supply their paths to `--index` and `--links` directly. The index is the gzipped **audio** index for the story archive. A conversation may refer to a stream in another archive. Only references to `pack/story000/story000.rpf` enter these packs. For additional speech links you can generate a second JSON with `& $six dialogue-links --ambient $story --out $ambient` after assigning `$ambient` a new file path. Pass both files together as `--links $links $ambient` at each step. This lets the helper detect conflicts between them.

**Choose a candidate and check it by ear.** The table shows speaker hashes with the most candidate lines first. A label may itself be a hash. Neither the order nor the number of lines proves which protagonist it is. Use the speaker information and conversation context in your local index. Set `$role` to `lucia` or `jason` for the **original speaker** you are checking. Keep using the same PowerShell session.

~~~powershell
$role = 'lucia'
$hash = Read-Host 'Candidate speaker hash (eight hex digits)'
$work = 'D:\Voices\first-pilot'
python -B "$tools\prepare.py" --index $index --links $links --speaker $role --speaker-hash $hash --limit 5 --out $work
if ($LASTEXITCODE) { throw 'Check the speaker hash and choose a new project directory' }
Set-Location -LiteralPath $work -ErrorAction Stop
~~~

The helper creates `banks.csv`, `jobs.tsv` and two empty audio directories. It deduplicates identical links, holds conflicting speaker or stream assignments, and checks offsets, stream IDs and the mono Opus format against the bank index. It cannot identify a voice by listening. Review held counts. A large mismatch can mean the indexes belong to different installations.

### Export a few originals

Run the following inside the new project from the preceding step. Use a fresh project for another attempt. The loop is intended for a **small pilot**. SixNG's `--stream` takes the hexadecimal **line ID**. The decimal stream index is a separate column used by the builder.

~~~powershell
$story = 'pack/story000/story000.rpf'
foreach ($row in Import-Csv -LiteralPath .\jobs.tsv -Delimiter ([char]9)) {
    $out = Join-Path '.\exports' $row.id
    $dest = Join-Path (Get-Location) $row.source
    if (Test-Path -LiteralPath $dest) { throw "Original already exists for $($row.id)" }
    if (Test-Path -LiteralPath $out) { throw "Choose a fresh export folder for $($row.id)" }
    & $six audio-export --archive $story --bank $row.awc_abs --stream $row.line_id --format wav --out $out
    if ($LASTEXITCODE) { throw "Export failed for $($row.id)" }
    $wav = @(Get-ChildItem -LiteralPath $out -Filter '*.wav' -File -Recurse)
    if ($wav.Count -ne 1) { throw "Expected one WAV for $($row.id)" }
    Copy-Item -LiteralPath $wav[0].FullName -Destination $dest -ErrorAction Stop
}
~~~

Listen to every pilot file in `originals`. If it is the wrong speaker, try a different hash in a fresh project. If you hear multiple actors, remove that row from the approved list. Keep a separate inventory of exclusions. Once the role is confirmed, use `--limit 0` with a **new** `--out` folder for the full selection. For a large project, batch exports by bank with your own tools and keep the same ID-to-file mapping.

### Manual inputs

Create `originals` and `converted` inside a private work folder. With another indexer, find the bank start in the **outer archive**, the full bank size, the 29-bit stream ID and the stream's zero-based position in the bank. Verify the stream, speaker and duration. For SixNG data these are `audio.bank_offset`, the matching bank's `size`, `audio.stream_id` and `audio.stream_index`. Convert the offset and ID integers to hex. The audio chunk's `data_offset` is a different address.

Use UTF-8 for both manifests. The sample values below belong to the synthetic example.

**`banks.csv`** has one row per bank. Use the absolute archive offset in lowercase hexadecimal without `0x` and the entire bank length in decimal bytes.

~~~csv
awc_abs,size
1000,8320
~~~

**`jobs.tsv`** uses literal tabs. Each row represents one role's performance.

~~~tsv
id	source	awc_abs	line_id	stream
lucia_1000_00000001	originals\one.wav	1000	00000001	0
jason_1000_00000002	originals\two.wav	1000	00000002	1
~~~

- Form `id` as `<role>_<awc_abs>_<line_id>`. Use `lucia` or `jason` for the original speaking role, regardless of the character's appearance.
- Write the 29-bit `line_id` as eight lowercase hex digits, at most `1fffffff`. Use a zero-based decimal AWC stream index. Confirm that the stream's header carries that line ID.
- Assign each bank and line pair to one role. Resolve `source` relative to the manifest. Name the replacement `converted\<id>.wav`.
- Keep a complete inventory and a separate list of held IDs with reasons. Export only approved rows to the builder's `jobs.tsv`. A stale WAV left over from an earlier attempt must stay out of the build.

The builder reads `id`, `awc_abs`, `line_id` and `stream`. Keep `source` for the listening review. The combination `verify --lines ... --listen ...` checks that every packed line belongs to the selected role in that manifest, and that each sampled source WAV exists. For old single-role tables without `id`, see [the CLI reference](../voice-pack-tools/buildpack/README.md).

## 2. Preserve timing and delivery

The following two routes both end with one new WAV per job inside `converted`. For the example Lucia row, the output is `converted\lucia_1000_00000001.wav`. Keep the original in `originals`. The ID and exact name connect the replacement with the archive.

**Recording a new performance**

1. Import the original WAV into a 48 kHz mono session in an audio editor. Keep the start of the clip at zero. Mark the first sound, pauses, stressed syllables and last sound.
2. Record a separate track through headphones. Match the pace and intensity. Align the new track with the markers. Keep the original duration including silence at either end. Listen for clipped breaths and words in the old pauses, where the game can have fixed silence packets.
3. Mute the source. Export only the replacement over the exact original selection as mono 48 kHz PCM16 WAV. Check that the exported track is neither silent nor clipped. A dry recording usually works best when the game adds effects.

**Using a converter**

1. Choose a clean reference you have permission to use. Convert each source as a separate take. Preserve pitch movement and duration. Keep a second reference for animated speech if needed.
2. Compare the output against the original. Check whispers, strong S sounds, laughs, shouts and pauses. Try another take or leave difficult clips original. Avoid trying to convert a second actor at the same time.
3. Export with the same timing and naming rules as for a recorded performance. Keep the exact WAVs that go to the builder, including manual timing fixes. The builder encodes audio and checks alignment. It does not record, train or convert voices.

For a first attempt, continue to [building a pilot](#3-build-and-verify-isolated-dialogue). The two sections below describe optional production techniques for larger projects. The builder ships without a conversion queue or model weights.

### Reference conversion settings for large jobs

The local project used two clean target recordings with different delivery. **A** was animated and **B** conversational. It estimated voicing from periodicity and combined median and 85th-percentile pitch, high-to-low frequency energy, level and weak asset-name cues. Speech recognition helped screen low-voicing clips. It assigned one recipe per take, with an editable override keyed by job ID. Tune those thresholds for each source speaker. A change of emotion within a take can require a manual edit.

| Estimated delivery | Converter | Reference | Jobs in the example |
|---|---|---|---:|
| Normal | Seed-VC v2 | B | 19,733 |
| Quiet | Seed-VC v2 | B | 9,981 |
| Excited | Seed-VC v2 | A | 3,082 |
| Angry | Seed-VC v2 | A | 5,746 |
| Whisper | Chatterbox VC | A | 125 |
| Effect | Keep original | — | 174 |
| Uncertain | Hold for review | — | 202 |

Seed-VC v2 ran in FP16 with 32 diffusion steps, length adjustment 1.0, intelligibility guidance 0.7, similarity guidance 0.8 and style conversion off. Chatterbox VC used the animated reference as its target. The workers reset random seeds to 123 per line. Record model revisions and hashes too. A fixed seed alone cannot guarantee identical output across GPU and library versions.

Resample once to 48 kHz using a high-quality resampler. The reference worker rejected non-finite, empty or silent output and any duration discrepancy greater than the larger of 100 ms and 4% of the original duration. It trimmed or zero-padded smaller differences to exactly the source frame count, matched the source RMS level and limited the pre-encode peak to 0.97 of full scale. Check the last word before accepting a trimmed take. The packer applies its own active-speech and codec checks later.

### Resume safely after a power loss

Use one coordinator per output directory. In the reference run, two Seed-VC workers shared one RTX 3090 and used separate scratch directories. The small whisper batch ran separately with one Chatterbox worker. Benchmark representative lines on your own hardware, including file writes and validation.

The following is a queue design for implementers. Its flags describe the local worker interface.

1. Acquire the output lock. Load jobs in a stable order. Store the job ID, source hash, recipe hash, output hash, expected frames and completion timestamp in a durable SQLite database. Include the model, reference, settings, processing code and any manual override in the recipe fingerprint.
2. On an explicit `--redo`, invalidate the selected receipts in a single transaction **before** dispatching any work. A normal restart skips that step.
3. Skip a job only when the receipt matches the current source and recipe **and** the final WAV passes format, frame-count and hash checks. Queue every other selected job. A read-only status check should apply the same test.
4. Render to a private temporary file on the destination volume. Validate, flush and close it. Atomically replace the final WAV, then commit the receipt in its own transaction. Let only the coordinator publish files and commit results.
5. On failure, record the affected ID and reason. Keep the job pending. Resume using the same output directory without `--redo`. A crash between file replacement and commit costs one repeat render for that job. Other committed work remains reusable.

With parallel workers, a later ID can finish first. A single “last completed ID” can skip unfinished work. For multistage scenes, keep a separate receipt for each stage with its input fingerprint and hashes of every output. Validate dependencies on restart and rerun invalid stages. Preserve accepted retakes and their receipts separately.

## 3. Build and verify isolated dialogue

Start a new PowerShell session at the repository root. Set the project, archive and speaker to your own values. The builder validates the manifest before applying `--limit`, then takes the first five rows for that role. Use a new listening directory and HTML filename on each pass.

~~~powershell
$repo = (Get-Location).Path
$tools = Join-Path $repo 'source\voice-pack-tools\buildpack'
& "$tools\build.ps1"
$builder = Join-Path $tools 'buildpack.exe'
$work = 'D:\Voices\first-pilot'
$archive = (Resolve-Path 'D:\Game\pack\story000\story000.rpf' -ErrorAction Stop).Path
$role = 'lucia'
Set-Location -LiteralPath $work -ErrorAction Stop
$common = @('--speaker', $role, '--archive', $archive,
            '--awc', '.\banks.csv', '--wavs', '.\converted')
& $builder build @common --lines .\jobs.tsv --limit 5 --out .\pilot.pack
if ($LASTEXITCODE) { throw 'Review the pilot build report' }
& $builder verify @common --pack .\pilot.pack --sample 5 --lines .\jobs.tsv --listen .\pilot-review
if ($LASTEXITCODE) { throw 'Review the pilot verification report' }
python -B "$tools\review.py" .\pilot-review\listen.tsv --out .\pilot.html
if ($LASTEXITCODE) { throw 'Check the three WAV paths in listen.tsv' }
~~~

Open `pilot.html`. Compare the three stages of each line at a similar volume. The page embeds the recordings and works offline. Keep it private. Without Python, use the paths in `pilot-review\listen.tsv` directly. Confirm the selected voice, the word endings and the sound after Opus encoding. A pilot that passes the checks can be installed under the correct name in [step 5](#5-check-the-pack-in-the-game).

### Build the approved list

After the pilot works, prepare the full project using the same structure. Include only approved rows in its `jobs.tsv`. Confirm that every listed WAV exists under `converted`. In the **same** PowerShell session, point `$work` to that project. The relative paths in `$common` now refer to this folder.

~~~powershell
$work = 'D:\Voices\approved-lines'
Set-Location -LiteralPath $work -ErrorAction Stop
& $builder build @common --lines .\jobs.tsv
if ($LASTEXITCODE) { throw 'Check the build log and report' }
& $builder verify @common --sample 50 --lines .\jobs.tsv --listen .\full-review
if ($LASTEXITCODE) { throw 'Check the verification log and report' }
$pack = if ($role -eq 'lucia') { '.\fem-protag-voice.pack' } else { '.\male-protag-voice.pack' }
~~~

For the second speaker, repeat from the pilot with `$role` changed and rebuild `$common`. Use a separate project per role or one merged manifest with unique IDs. Give each review directory its own name. The default names keep the two packs separate. To make a pilot for one role without replacing a full pack, always pair `build --out pilot.pack` with `verify --pack pilot.pack`.

### Resolve a failure

| Symptom | Next check |
| --- | --- |
| Missing lines or skipped jobs | Inspect `*.report.tsv` and the build log. Check filenames, the selected role and the bank index. A strict build keeps the previous pack if any selected job fails. |
| Timing or gain rejection | Compare the start, pauses and end in the editor. Fix the WAV and repeat. Limit `--allow-partial` to a reviewed list of exclusions. Zero accepted lines always fail. |
| Stream, format or archive mismatch | Recheck the archive version, hexadecimal bank and line ID, decimal stream position and full bank size. Keep incompatible and mixed streams out of this builder. |
| Range checks pass but a decoded comparison fails | Use the **exact final WAVs** supplied at build time. In one 50-line review, four earlier takes failed after timing edits. All 50 passed with the final aligned WAVs. Also check the peak and level columns in `*.verify.tsv`. |
| Verification finds the wrong role | Check `--speaker` and the matching `--lines` file. VVPK carries no trusted speaker identity. A successful CRC cannot tell you who spoke. |

### What the checks measure

The supported active packets are 20 ms of mono Opus at 48 kHz, 960 samples and 160 bytes per packet at 64 kb/s CBR. Preserve original silence slots, packet lengths, page layout and chunk size. The low-delay encoder uses a 120-sample lookahead. Check that value before compensating for it. Keep input decoding delay and encoder lookahead separate.

The builder compares log-RMS envelopes at 2.5 ms intervals. Its default timing check rejects an offset over 10 ms when envelope correlation is at least 0.6. A weak correlation makes the offset less reliable and merits listening. Verify checks every gameplay range against the source chunk and its original CRC. Its decode sample checks duration, packet sizes, peak, active level and whether the result follows the converted WAV more closely than the original.

The reference project also used a local direct-libopus encoder with guarded alignment and post-encode level retries. That extension is separate from the included FFmpeg builder. Exact acceptance counts can differ.

## 4. Handle cinematic mixes separately

For a gameplay-only pack, go straight to [step 5](#5-check-the-pack-in-the-game). This advanced section describes a separate editing workflow. The builder cannot separate voices or generate cinematic swaps. A cinematic subtitle can span several people, and several metadata rows can refer to one performance. Editing the full mix as one voice can change the other actors and leave the old voice audible in reflections.

### Map, separate and audition

**If the scene has only local subtitle times**, follow [Recover missing cinematic dialogue](CINEMATIC-TIMING.md) before separating voices. It covers conflicting bank assignments, finding the section by its dialogue, checking the actual speech boundaries and adding edits without losing previous work.

**If you already have a pack**, keep its accepted timeline and the exact file you tested. Check each speaking turn, including previously rejected cues and replies inside another actor's subtitle. The [coverage example](CINEMATIC-TIMING.md#check-coverage-inside-a-recording) sorts these into a listening list. A bank with one successful replacement can still contain many original lines.

1. **Map the recording.** Resolve the scene and master clock to an absolute bank time. Match channel IDs to center, left and right from the bank header. Deduplicate identical bank windows. Record the closest neighboring cues for every speaker. Hold any cue with an uncertain bank or clock. Local subtitle time alone is insufficient.
2. **Decode context.** The reference pipeline read the three dialogue channels at 48 kHz with 4.18 seconds of context on each side, padding at bank boundaries. It retained every other channel unchanged. It separated vocals per channel using BS-RoFormer (epoch 317) at 44.1 kHz with half-window Hann overlap, then resampled and restored exact 48 kHz lengths.
3. **Convert the intended turn.** The default center vocal included 180 ms of padding at each end. Restrict the turn where neighbors intrude. Route it as in step 2. Save the original stem and the material left behind for inspection.
4. **Compare words.** The reference run used faster-whisper large-v3, English, FP16, word timestamps and beam size 5. Compare normalized word sequences for the isolated source and processed replacement. The first pass held empty results and similarity below 0.80 and flagged smaller discrepancies. Final selection also considered source agreement, speaker overlap and reviewed exceptions. Recognition can miss bad edits or mishear good takes.
5. **Keep four aligned auditions.** Export the original mix, removed vocal, replacement vocal and final remix using identical gain and fades. Confirm that `original − removed + replacement = remix` within quantization error. Keep unfaded per-channel differences for export. The audition fades and playback gain belong only to the listening copies.

### Retain the room and neighboring actors

Use a smooth removal mask bounded by adjacent turns. Cover the original speaker's breaths inside that mask. Gate the replacement separately to suppress generated noise in pauses. A single tight speech gate on both tracks can leave a second breath audible.

The reference mix used a 94 Hz high-pass filter, a mild reduction in the 1.95–5.1 kHz band and a smoothed 175 ms level envelope followed by RMS matching. These were starting values for this recording. Check for dull consonants and preserve intentional telephone or broadcast filtering.

Estimate a center-to-left and center-to-right response from the surrounding scene. Average the cross-spectrum between center and each side and divide by center power with a small regularizer. Transform back to a short impulse response and fade the tail. Convolve the replacement with those responses. Where prediction is reliable, reconstruct the side ambience from the retained center before adding the new reflections. Where it is weak, subtract only separated side vocals and limit the replacement reflection level. Leave unrelated effects or broadcast channels intact.

For alternating speakers, hand-mark turns and gaps. For simultaneous speech, the reference project used two-speaker Conv-TasNet estimates at 8 kHz to derive soft time-frequency masks on the original 48 kHz stem. Apply masks only during overlap. Listen to the removed and retained audio separately to check which speaker the model selected. Keep uncertain material original. If two role packs would touch the same packet, create one reviewed joint remix and assign those bytes to a single pack. Document that dependency for anyone installing only one role.

### Rebuild and merge

Group edits by bank and channel. Apply the unfaded differences to a fresh decode of the original. Reconcile adjacent edits before encoding. Map every physical copy of a packet timestamp, including repeated preroll at block boundaries. Decode each timestamp once and patch all corresponding copies. Preserve three-byte silence slots and check the frame duration and byte length of every replacement. Decode the result again and compare it with the intended mix. Check that packets outside the edited spans and their surrounding headers are byte-identical.

The existing [merge_pack.py](../tools/cutscene-voice/merge_pack.py) accepts a working directory containing `<bank-hex>\swap.bin` for each edited bank. The local exporter wrote consecutive little-endian records, each with a 20-byte `<QIiI` header followed by exactly `length` replacement bytes.

| Header field | Type | Meaning |
|---|---|---|
| Offset | uint64 | Absolute byte offset in the archive |
| Length | uint32 | Original and replacement byte count |
| Channel | int32 | Bank channel index |
| CRC | uint32 | CRC32 of the original bytes at this offset |

Use a clean directory containing the **complete set of approved swaps**. The merger reads `<root>\*\swap.bin`. If two passes touch the same bank, reconcile both sets of edits on the original timeline and export one `swap.bin` for that bank. Copying the latest file over the earlier one can silently drop earlier dialogue. Check that the input folder includes banks untouched by this pass too.

Run the gameplay verification in step 3 **before merging**. Its whole-stream checks apply to isolated gameplay chunks. The cinematic merger adds smaller ranges with synthetic IDs. Use the verified gameplay-only pack as `$pack` when merging the complete set of swaps and choose a new output file. Feeding the previous combined pack back in with those same swaps causes overlapping ranges.

~~~powershell
$merge = Join-Path $repo 'source\tools\cutscene-voice\merge_pack.py'
python -E -s $merge $pack $archive .\scene-swaps .\combined.pack
if ($LASTEXITCODE) { throw 'Review the cinematic merge' }
~~~

The merger checks original bytes and rejects overlapping ranges. Confirm the reported number of added ranges is plausible and nonzero. Verify the combined pack with the runtime parser and archive checks. Independently decode the edited scenes from the final ranges. A valid CRC cannot establish speaker identity or mix quality.

## 5. Check the pack in the game

Use a mod build with the two custom pack slots from [PR #83](https://github.com/Sweet-Victory/protagonist-swap-mod/pull/83) or equivalent support. Stock 3.1.1 uses its Vicki-specific loader. Adding this builder alone does not give that release a custom voice checkbox.

**Optional offline check with the runtime source.** Use a checkout containing the `VV_ARCHIVE` test option from #83. Set the paths to that checkout, the completed pack and its original archive. For a cinematic merge choose `combined.pack`. This check requires Rust MSVC and the Windows build tools. It reads the archive and all covered ranges.

~~~powershell
$runtimeRepo = 'D:\Source\protagonist-swap-with-custom-voices'
$env:VV_PACK = (Resolve-Path 'D:\Voices\first-pilot\pilot.pack' -ErrorAction Stop).Path
$env:VV_ARCHIVE = (Resolve-Path 'D:\Game\pack\story000\story000.rpf' -ErrorAction Stop).Path
Push-Location (Join-Path $runtimeRepo 'source') -ErrorAction Stop
try {
    cargo test --locked real_startup_checks -- --ignored --nocapture
    if ($LASTEXITCODE) { throw 'The runtime archive check failed' }
} finally {
    Pop-Location
}
~~~

Confirm that one test ran and the expected pack and range count appeared. Then check playback.

1. Close the game and back up your previous packs outside the mods folder. Copy your verified pack beside the active mod DLL. Name the copy `fem-protag-voice.pack` for Lucia or `male-protag-voice.pack` for Jason. Use one or both. Restart after changing files.
2. Open **Page Up**. Enable **Mod** and **Use custom voice if available**. Play a known covered line. Check the original model and a different appearance. Unlisted lines should stay original.
3. In the latest session of `vicki-voice.log`, find the loaded role, `STATE ARMED`, increasing `story000` reads and `SPLICE` for the expected role. On Darner Native, look for `HOOK H1 ReadFile darner_native.dll ok`. Check the missed count. A successful startup alone cannot confirm playback.
4. Toggle custom voices off and reload before comparing. Already buffered audio can outlast the switch. Check the other protagonist and cinematics separately. Test the fallback by removing the female file with the game closed, restarting and selecting Vicki with **Vicki voice** on if available.
5. If the mod reports an overlap, check for shared ranges between the packs. A mixed scene must have one owner. To roll back, close the game, move the new pack out of the mods folder, restore the previous file and restart.

### When gameplay works but a scene sounds original

Check the pack ID and role in the latest session. Reproduce the same route into the scene, including whether it played on load or during normal play. Note the first original reply and a nearby custom reply, then [check both in the finished recording](CINEMATIC-TIMING.md#check-coverage-inside-a-recording). With the runtime in #83, `missed=0` can coexist with missing dialogue because the counter only sees attempted replacements. The optional `cut_splices` counter tracks writes inside a configured `cut_window`. It can stay at zero during successful cinematic playback when that diagnostic window is off. Use matching `SPLICE` byte intervals and an actual listening test.

## Reference run and limits

| Measurement | Result |
|---|---|
| Indexed story takes | 39,043 for one role. Another 158 effects in the separate audio archive stayed outside the pack. |
| Routed and held | 38,667 rendered, 376 held before conversion |
| Gameplay acceptance | 38,503 included. The encoder excluded 150 timing, 12 gain and 2 codec-level failures. In total 540 indexed takes stayed original. |
| Gameplay verification | All 38,503 ranges matched the archive. An independent FFmpeg decode sample passed 50 of 50 checks. |
| Mapped cinematic windows | 710 distinct windows across the pilots and full run. Another 1,723 metadata rows lacked reliable mappings and may include repeats. |
| Initial cinematic acceptance | 494 initial selections, 31 further edits and 58 follow-up edits. At this stage 583 windows across 70 banks were included and 127 mapped windows stayed unchanged. |
| Before timing recovery | 38,503 gameplay ranges plus 16,418 cinematic ranges. The runtime checked 64 archive guards and 54,921 original range CRCs. |
| After one targeted repair | 28 additional edits across three banks added 642 ranges. The new pack preserved all 54,921 earlier replacement payloads. The runtime verified 64 guards and all 55,563 original range CRCs. |
| After timing recovery | Two batches of 27 and 231 selected lines yielded 257 clips because two lines formed one sentence. The pack had 38,503 gameplay and 23,656 cinematic ranges, for 62,159 total. |
| After checking a scene played on load | One bank already contained three edited passages. Adding 17 more edits preserved all 62,159 earlier ranges and added 513. The offline loader checked 64 guards and all 62,672 original range CRCs. In-game confirmation of this repair is pending. |

A [follow-up audit](CINEMATIC-TIMING.md#check-coverage-inside-a-recording) found 595 distinct candidate time windows across 136 banks. **417 were in banks that already had edits.** Of the 595, 110 were prioritized for listening. The center audio there still matched the original. These are leads for speaker and timing review. They cannot tell you how many unique lines or scenes remain, and they are excluded from the repair totals above.

The mixed-speaker follow-up found 57 target turns among 58 flagged entries. One was another speaker's reply. A separate continuation supplied the 58th edit. Two whistles stayed original and one reviewed laugh used the conversion. Packet checks preserved the gameplay payload during that follow-up.

These figures describe one archive and one role using a wider set of indexes, manual decisions and local encoding tools. The five-line helper and the FFmpeg builder do not reproduce those totals automatically. A cinematic edit can span many archive ranges, and the game can read a range more than once. Keep counts of metadata rows, accepted performances, ranges and runtime reads separate. Successful in-game playback in the reference run covered a sample of the finished pack. Other roles, mixed scenes and models still need listening tests.

# Pack one protagonist's dialogue

Start with the [complete walkthrough](../../docs/VOICE-AUTHORING.md) or [try two synthetic lines without the game](../../docs/VOICE-AUTHORING.md#try-it-without-the-game). This page covers the command-line options and input tables. For playback, see the [runtime requirements](../../docs/VOICE-AUTHORING.md#5-check-the-pack-in-the-game).

Build and check a [VVPK v1.0](../../docs/PACK-FORMAT.md) file for Lucia or Jason. Run once per speaker. Each pack targets one exact edition of `story000.rpf`, opened read-only. You supply an index and converted dialogue. The builder cannot infer bank offsets or speaker identity from audio.

This tool covers dedicated dialogue streams with a single AWC data chunk per line. Mixed cinematic tracks require a separate editing and packing workflow. The package contains no dialogue, game indexes, voice models or recordings.

## Inputs

* Use Windows x64, the .NET Framework 4.8 compiler, and FFmpeg with `libopus` on PATH. You can also pass `--ffmpeg` and the executable path to both commands. The optional smoke test and listening page generator use Python 3.9 or later.
* Supply the archive, bank index and line index from the same game build. The optional [prepare.py](prepare.py) helper creates both tables from SixNG 0.56.0 metadata. It reads no audio. Confirm the speaker yourself before preparing new takes. Work from data you have permission to use. The examples below are **synthetic**.
* Put each completed WAV directly in one folder named by its job ID plus `.wav`. For example, `converted\lucia_1000_00000001.wav`. Keep the original dialogue timing. The builder converts audio to 48 kHz mono.

`banks.csv` is UTF-8 with a header. `awc_abs` is the absolute bank offset in the archive in hexadecimal, without `0x`. `size` is the whole bank length in decimal bytes. The older CSV layout with address and length in columns 3 and 4 also works.

```csv
awc_abs,size
1000,8320
```

`jobs.tsv` is UTF-8 with **tab separators**. A list with only `id` and `source` needs the three index columns added before packing.

```tsv
id	source	awc_abs	line_id	stream
lucia_1000_00000001	originals\one.wav	1000	00000001	0
jason_1000_00000002	originals\two.wav	1000	00000002	1
```

* Use lowercase unpadded hex for `awc_abs`, eight lowercase hex digits for `line_id` (maximum `1fffffff`) and the zero-based decimal AWC stream index for `stream`. Each bank and line pair must be unique across both speakers.
* The `id` column selects the speaker and must exactly match `lucia_<awc_abs>_<line_id>` or `jason_<awc_abs>_<line_id>`. For old single-speaker TSV files without `id`, the builder treats all rows as the requested speaker. A build ignores `source`, extra columns and unlisted WAVs. The optional listening index uses `id` and `source`.

## Build and verify

In PowerShell, start in this directory. Set `$work` to an existing private directory containing your inputs outside the repository. The commands below put the resulting packs, logs and reports there too. To build just one role, keep only its name in the loop.

```powershell
.\build.ps1
$tools = (Get-Location).Path
$work = Read-Host 'Directory containing jobs.tsv, banks.csv and converted'
$archive = Read-Host 'Absolute path to story000.rpf'
Set-Location -LiteralPath $work -ErrorAction Stop
$common = @('--archive', $archive, '--awc', '.\banks.csv', '--wavs', '.\converted')
foreach ($speaker in 'lucia', 'jason') {
    & "$tools\buildpack.exe" build --speaker $speaker --lines .\jobs.tsv @common
    if ($LASTEXITCODE -ne 0) { throw "Build failed for $speaker" }
    & "$tools\buildpack.exe" verify --speaker $speaker @common
    if ($LASTEXITCODE -ne 0) { throw "Verification failed for $speaker" }
}
```

Lucia produces `fem-protag-voice.pack`. Jason produces `male-protag-voice.pack`. For a pilot, pass `--limit 5 --out pilot.pack` when building and `--pack pilot.pack` when verifying. The limit selects the first five rows for that speaker. Use a separate output for pilots to preserve your full pack.

## Listen to the packed dialogue

After building, use the same `$common` paths from above. Pick a **new folder** for each review. For a pilot, add the same `--pack pilot.pack` used for verification.

```powershell
& "$tools\buildpack.exe" verify --speaker lucia --sample 5 --lines .\jobs.tsv --listen .\review-lucia @common
if ($LASTEXITCODE) { throw 'Lucia review failed' }
& "$tools\buildpack.exe" verify --speaker jason --sample 5 --lines .\jobs.tsv --listen .\review-jason @common
if ($LASTEXITCODE) { throw 'Jason review failed' }
```

Open `listen.tsv` in the review folder. Each passing line has its job ID and three local paths for listening in sequence.

| Column | Listen for |
| --- | --- |
| `source` | Original delivery, pauses and emphasis. Resolved relative to the location of `jobs.tsv`. |
| `converted` | The replacement voice before packing. Check consonants, breaths and pitch here. |
| `packed` | The decoded replacement from the pack, including its adjusted level, silence slots and Opus compression. Check for clipped endings or distortion. |

The only audio written to the review folder is one 48 kHz mono PCM16 WAV per passing job, named `<id>.wav`. No original audio is copied there. If a sample fails, verification returns a failure code and leaves that recording out of the review. Check `*.verify.tsv` for its results. The same pack and sample count select the same lines on subsequent runs.

With `--lines` the verifier matches **every packed line** to a row for the requested speaker and stream. Only sampled rows need to have existing source WAVs. Use `--listen` without `--lines` for a pack without a shared index. The `source` column then stays empty and the verifier cannot check speaker membership. The exported dialogue precedes in-game mixing, effects and ambient noise. A line can pass the numeric checks and still sound unnatural.

To hear all three stages on one offline page, pass the trusted local reports to the optional comparison tool. It embeds the WAVs, including source material. Keep the result private and use a new output filename.

~~~powershell
python "$tools\review.py" .\review-lucia\listen.tsv .\review-jason\listen.tsv --out .\review.html
if ($LASTEXITCODE) { throw 'Comparison page failed' }
~~~

The default is five rows per report. Adjust with `--limit`. Keep the combined audio below 64 MiB per page.

## Troubleshooting

* Check `*.report.tsv` and `*.build.log` for rejected or missing lines. The default build requires all selected lines. Use `--allow-partial` to publish only accepted lines. Zero accepted lines always fail. The builder checks the completed temporary file before replacing a previous pack.
* Only indexed AWC dialogue with the supported 20 ms, 64 kb/s mono Opus packet layout can be packed. The builder retains the original packet sizes and silence slots. Incompatible streams, mismatched stream numbers, bad levels and large timing errors can reject a line.
* Verification checks every line's range ownership, stream position, chunk length and original CRC. By default it compares up to 50 decoded lines against the converted WAVs and the originals. See `*.verify.tsv` and `*.verify.log`. Increase `--sample` for larger checks. An unchanged original or an incorrect WAV can fail this comparison. Listen to a sample before installing.
* `buildpack.exe --help` lists the options. Use `--workers 1` for low memory systems. Build and verify return zero on success.
* After compiling, run `python .\smoke_test.py` from the tool directory with FFmpeg on PATH to exercise both roles, invalid range mappings, incomplete builds and file replacement using temporary test signals. This test needs no game files.

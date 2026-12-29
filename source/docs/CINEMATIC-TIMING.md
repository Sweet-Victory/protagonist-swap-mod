# Recover missing cinematic dialogue

A custom voice can work in gameplay and switch back during a cutscene. The same words can exist as an isolated line and as part of a shared recording. A pack that edits one copy leaves the other copy alone.

First check the [loaded pack and role](VOICE-AUTHORING.md#5-check-the-pack-in-the-game). Then pick **one missing line and one nearby line you know works**. Record how you reached the scene, the variant, the speaker and a short cue for each in your private notes. Compare both against the list of edits actually included in the pack. If you already have bank times, [start with the coverage check](#check-coverage-inside-a-recording).

| What you find | Next check |
| --- | --- |
| The recording has no edits | Find the bank and time for that variant below. A bank is a container for recorded audio. |
| The bank has other edits | Match this turn to a time and channel. Check rejected takes, alternate performances and silent separation results. |
| The pack includes the right time | Decode the final packed audio. Listen for the intended voice, original speech in other channels and a nearby actor accidentally included in the replacement. |
| The decoded mix sounds right | Restart, replay the same branch, then compare the runtime log with the **archive byte intervals** for that turn. A read may start before an edited interval or cover only part of it. |

This is a method for authors building their own cinematic tools. The [gameplay builder](../voice-pack-tools/buildpack/README.md) accepts finished standalone streams. It does not perform the transcription, alignment, separation or cinematic encoding described here.

## 1. Find the recording

Use the indexed game edition from [step 1 of the walkthrough](VOICE-AUTHORING.md#1-identify-the-speaker-and-the-exact-stream). In the same PowerShell session, this example uses SixNG 0.56.0 and Python to count subtitle rows with a candidate master time. It prints only totals and keeps the catalog in memory.

~~~powershell
@'
import json, subprocess, sys
from collections import Counter

def catalog(*flags):
    cmd = [sys.argv[1], "cutscenes", "--limit", "0", "--quiet", *flags]
    return json.loads(subprocess.check_output(cmd))

masters = {m["id"]: (m.get("bank") or {}).get("bank")
           for m in catalog("--masters")["masters"]}
counts = Counter()
for scene in catalog()["scenes"]:
    bank = (scene.get("audio") or {}).get("bank")
    for cue in scene.get("subtitles") or []:
        times = cue.get("bank_times") or []
        if not bank:
            counts["no scene bank"] += 1
        elif not times:
            counts["scene time only"] += 1
        elif any(masters.get(t.get("master")) != bank for t in times):
            counts["check master or bank"] += 1
        else:
            counts["candidate master time"] += 1
print(dict(counts))
'@ | python -B - $six
if ($LASTEXITCODE) { throw 'Check the SixNG paths and indexes' }
~~~

These counts cover **all speakers**. For a working list, retain each scene name, section, take, subtitle label, speaker, local start and end, scene bank, and every candidate master and bank time. Keep surrounding speakers for alignment. Resolve labels to subtitles from your own matching edition. A matching bank still needs a speaker check. Flag conflicts, missing speaker evidence, and times outside the recording.

Use the archive index to find the bank start and size. Match the center stream ID from the channel metadata to the physical bank header. Confirm the sample rate, channel order and block clocks. Skip a layout you cannot verify. Local subtitle time, bank time in seconds and byte position in the archive are three different measurements.

Check the recording for **the route that failed**. A save load, normal play and a replay may reach different masters. When you have a read log, intersect each read with the bank's archive interval. Two half-open intervals overlap when `read_start < bank_end` and `bank_start < read_end`. A read touching a bank is a clue. Use the channel's packet timestamps and an audition to identify the actual speech. Never estimate time by dividing the byte position by the file size.

## 2. Recover a missing clock

1. **Transcribe the original center channel once per bank.** Keep word starts, ends and confidence. The reference pass used faster-whisper large-v3, English, FP16, beam size 5 and word timestamps, with conditioning on the previous segment disabled. Cache each finished transcript by archive identity, bank, channel and recognizer settings. Write a temporary file, validate and flush it, then replace the completed file atomically. Resume from valid files after interruption.
2. **Find the section.** Normalize case, punctuation and contractions consistently. Match distinctive phrases from any speaker in the same scene section. Prefer a few longer phrases to repeated one-word replies. If the bank is unknown, search other transcripts for distinctive sequences of four or more words. Require independent neighboring matches before accepting a new bank. Keep competing takes separate.
3. **Estimate the offset.** For each matched phrase, subtract its local subtitle start from its recognized bank start. Cluster similar offsets for this section only. Use the median of a consistent cluster supported by at least two distinct phrases, including a phrase other than the target. Hold conflicting clusters and implausible durations. Apply the offset to both local endpoints and check the predicted words against the recording.
4. **Listen around the estimate.** Compare against known timed cues in the same bank. Find real speech edges in the waveform, including quiet consonants. Check the preceding and following speakers. If the isolated vocal is silent, listen to the original center before discarding the turn. Use it directly only if the intended voice is already isolated. Keep uncertain speech original.

**Worked example.** Two cues start at 2.00 and 8.00 seconds locally. Their words start at 22.10 and 28.30 seconds in the bank. The offsets are 20.10 and 20.30 seconds. Their median is 20.20 seconds, so a local cue at 4.00–5.30 seconds has an estimated bank window of 24.20–25.50 seconds. Listen on either side before cutting. Recompute the offset when the section or take changes.

## 3. Decide what to edit

Keep separate fields for the estimated window, matched word times, reviewed speech boundaries, and the final packet ranges. Sort by bank, channel and time. Collapse duplicate placements only when they use the same physical speech. Identical words in another take can require a separate edit.

### Check coverage inside a recording

**Keep every bank in the search, even if it already has edits.** In one recording all 82 listed ranges were replaced with zero misses. They covered only three passages. Listening through the recording revealed 17 more edits, including replies outside the expected speaker's captions.

1. **Freeze the baseline.** Save the tested pack, its hash, the matching archive identity and the final accepted edit list. A render folder can include rejected takes. Use the cuts that reached this pack.
2. **Build the listening list.** Include timed cues that were skipped or rejected, recovered word matches, alternate takes and captions shared with other speakers. Listen through gaps in the original center channel for short or uncaptioned replies. Keep unlocated cues in a separate list. These groups can overlap.
3. **Compare intervals for one role at a time.** Use the same bank, channel and clock for both lists. Split edits at gaps that deliberately retain the original. A word can straddle two edits. Flag partial coverage, including clipped starts and tails. A nearby edit can share codec packets even when the words do not overlap.
4. **Confirm on the packed audio.** In memory, apply the pack's replacement bytes to a copy of the original bank and decode with the same preroll and timing as the original. Compare center packets and listen at the same gain across the whole exchange. An unchanged center confirms where to listen. A changed packet may contain only a neighboring voice or a sound effect. Check left and right for residual dialogue too.

#### Try the interval check

This example uses Python 3.9+ and two small CSV files in a private working folder. Each file describes **one role in one archive version**. Use consistent bank and channel IDs. The times are integer milliseconds from the start of the bank, with the end excluded. The files are your own timeline exports. The gameplay builder does not create them.

Save these fictional word windows as `candidates.csv`.

~~~csv
id,bank,channel,start_ms,end_ms
first,ab00,c,1000,1800
middle,ab00,c,3000,3800
last,ab00,c,5000,5900
reply,ab00,c,6000,6500
~~~

Save the accepted speech intervals as `edits.csv`.

~~~csv
id,bank,channel,start_ms,end_ms
take1,ab00,c,900,1400
take2,ab00,c,1400,1900
take3,ab00,c,5100,5900
~~~

Run this in PowerShell from that folder. It only reads the two files.

~~~powershell
@'
import csv
from collections import defaultdict

def intervals(filename):
    with open(filename, encoding="utf-8-sig", newline="") as f:
        for r in csv.DictReader(f):
            a, b = int(r["start_ms"]), int(r["end_ms"])
            if not (0 <= a < b and r["bank"] and r["channel"] and r["id"]):
                raise ValueError((filename, r))
            yield (r["bank"], r["channel"]), a, b, r["id"]

edits = defaultdict(list)
for key, a, b, _ in sorted(intervals("edits.csv")):
    spans = edits[key]
    if spans and a <= spans[-1][1]:
        spans[-1] = (spans[-1][0], max(b, spans[-1][1]))
    else:
        spans.append((a, b))

for key, a, b, cue in intervals("candidates.csv"):
    spans = edits[key]
    covered = sum(max(0, min(b, y) - max(a, x)) for x, y in spans)
    if covered == b - a:
        status = "inside"
    elif covered:
        status = "partial"
    elif any(max(a - y, x - b) < 250 for x, y in spans):
        status = "near"
    else:
        status = "clear"
    print(cue, status, b - a - covered, "ms outside edits")
'@ | python -B -
if ($LASTEXITCODE) { throw 'Check the timeline files' }
~~~

Expect `first inside` (0 ms outside), `middle clear` (800 ms), `last partial` (100 ms) and `reply near` (500 ms). Listen to the middle reply and the start of the last one. Check the join before editing the nearby reply. **Inside** means that the accepted time spans cover the words. It cannot confirm which actor was changed.

The 250 ms threshold only sets listening priority. Before encoding, repeat the check with the **actual changed packet intervals** in place of speech intervals, using IDs for the packets. One candidate that looked clear on the speech timeline was only 233 ms from a changed packet. Use this second pass to find shared packets and close joins. Keep the two reports separate so packet padding never counts as dialogue coverage.

For a long list, listen first to exact multiword matches with an indexed bank, supporting neighboring phrases and unchanged original audio. Then revisit the short, mixed or less certain cues. Preserve evidence for each decision, including alternatives that refer to the same performance.

### Cut one speaker at a time

Flag neighboring speech, conflicting speaker tags, overlaps with previous edits, large timing errors and alternate takes. One conservative check looks for at least 70 ms of quiet on both sides and compares **all** words inside those gaps with the expected phrase. Even a perfect text match can include another actor's breath, a click or a room effect. Listen to the material that would be removed and to the audio that would remain.

| What you hear | What to do |
| --- | --- |
| The recognizer joins two replies or clips a word | Inspect the separated voice before and after the timestamp. Move the fade into a local quiet spot. Listen for an initial consonant, a repeated start and the last syllable. Keep a continuous sentence together even if it spans two cues. |
| The target pauses for another speaker or an effect | Mark the gap as protected in the removal and replacement masks. Compare the retained sound with the original. |
| Both speakers talk at once | Check both [speaker estimates](VOICE-AUTHORING.md#retain-the-room-and-neighboring-actors) against clean examples of the target role. Listen to the removed and retained voices separately. Hold the turn if words from the other actor would be converted or muted. |
| A phone or radio line sounds too close | Compare with the original in context. Match the original bandwidth on the new voice before adding it back into the room. Keep other channels and effects intact. |

For an automated batch, keep the first hold reason when retrying a cut. Save the reviewed window, protected gaps, role, source hash, conversion settings and output hashes for each take. [Resume only from verified stages](VOICE-AUTHORING.md#resume-safely-after-a-power-loss). A new cut invalidates its conversion, remix and checks. A change to the tested pack requires a fresh coverage comparison. Keep drafts and listening flags separate from the approved list.

In one small test, 42 of 59 speech candidates had a supported clock estimate. A separate control returned estimates for 21 of 23 known cues, with a median start error of 200 ms early. These tests show why a timing estimate needs review. Do not apply a fixed 200 ms correction to other recordings.

## 4. Verify the repair

Return to [separation and audition](VOICE-AUTHORING.md#map-separate-and-audition). Keep a copy of the previous pack and its accepted edits. Rebuild from the verified gameplay pack with the complete set of approved cinematic swaps. When adding to an edited bank, reconcile the old and new changes on the original timeline. Preserve unchanged packets even in short gaps between nearby edits.

After [merging](VOICE-AUTHORING.md#rebuild-and-merge), match prior ranges by absolute archive offset and length. Synthetic line numbers can move. For an additive repair, compare **every** prior replacement payload byte for byte. The merge script samples old ranges. If an intentional recut changes a shared packet, record the affected intervals and check both turns together. Investigate every other difference before installation.

Decode from the **finished pack**, compare the repaired line with the intended remix and listen across both boundaries. Verify the gameplay ranges and untouched channels too. Restart and replay the missing line and the known working line by the same route. Record offline checks and in-game confirmation separately.

A pack can pass every checksum while omitting a scene. Track which takes were included, held, left original or never located. Report coverage per performance separately from the number of subtitle rows, byte ranges or logged reads.

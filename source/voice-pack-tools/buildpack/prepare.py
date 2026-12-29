"""Turn local SixNG 0.56.0 dialogue links and a story audio index into buildpack inputs.

Reads metadata only. The caller must confirm the speaker's identity by listening.
"""
import argparse
from collections import Counter, defaultdict
import csv
import gzip
import json
from pathlib import Path
import re

STORY = "pack/story000/story000.rpf"


def candidates(index, links):
    """Deduplicate by bank and line. Hold conflicting claims, even across link files."""
    with gzip.open(index, "rt", encoding="utf-8") as f:
        audio_index = json.load(f)
    if audio_index["archive"] != STORY:
        raise ValueError(f"Expected the audio index for {STORY}")
    banks = {b["off"]: b for b in audio_index["banks"]}
    if len(banks) != len(audio_index["banks"]):
        raise ValueError("Duplicate bank offset in the audio index")
    claims = defaultdict(set)
    for path in links:
        with path.open(encoding="utf-8-sig") as f:
            rows = json.load(f)["links"]
        for row in rows:
            a = row.get("audio")
            if not a or a["archive"] != STORY:
                continue
            speaker = (row.get("speaker") or {}).get("hash")
            if speaker is None:
                continue
            key = a["bank_offset"], a["stream_id"]
            claim = speaker, a["stream_index"], a["data_offset"], a["data_size"]
            if not all(type(n) is int and n >= 0 for n in key + claim):
                raise ValueError("Expected nonnegative integers in the dialogue link")
            claims[key].add(claim)
        del rows
    counts, held, jobs = Counter(), Counter(), []
    for (offset, line), owners in sorted(claims.items()):
        if len(owners) != 1:
            held["conflicting links"] += 1
            continue
        speaker, stream, start, length = next(iter(owners))
        bank = banks.get(offset)
        if not bank or stream >= len(bank["streams"]):
            held["missing bank or stream"] += 1
            continue
        s = bank["streams"][stream]
        if (len(s) < 8 or s[0] != line or line > 0x1fffffff or
                offset + s[6] != start or s[7] != length or length <= 0 or
                not 0 < s[6] < s[6] + length <= bank["size"] or
                offset + bank["size"] > audio_index["archive_size"]):
            held["index mismatch"] += 1
            continue
        if bank["flags"] != 0xff020001 or s[1] <= 0 or s[2:6] != [48000, 11, 1, 1]:
            held["unsupported format"] += 1
            continue
        counts[speaker] += 1
        jobs.append((speaker, offset, bank["size"], line, stream))
    return counts, held, jobs


def write_project(folder, jobs, role):
    """Refuse an existing workspace. Never take an output path from link metadata."""
    folder.mkdir(parents=True, exist_ok=False)
    (folder / "originals").mkdir()
    (folder / "converted").mkdir()
    seen = set()
    with (folder / "banks.csv").open("x", encoding="utf-8", newline="") as bf, \
            (folder / "jobs.tsv").open("x", encoding="utf-8", newline="") as jf:
        banks = csv.writer(bf)
        lines = csv.writer(jf, delimiter="\t")
        banks.writerow(["awc_abs", "size"])
        lines.writerow(["id", "source", "awc_abs", "line_id", "stream"])
        for _, offset, size, line, stream in jobs:
            key = f"{role}_{offset:x}_{line:08x}"
            if offset not in seen:
                banks.writerow([f"{offset:x}", size])
                seen.add(offset)
            lines.writerow([key, f"originals/{key}.wav", f"{offset:x}", f"{line:08x}", stream])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--index", type=Path, required=True, help="SixNG story audio index (.json.gz)")
    parser.add_argument("--links", type=Path, required=True, nargs="+", help="Dialogue link JSON file(s)")
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--list-speakers", action="store_true", help="Show candidate speaker hashes and counts")
    mode.add_argument("--speaker-hash", help="Eight hex digits from --list-speakers")
    parser.add_argument("--speaker", choices=("lucia", "jason"), help="Original speaking role for the selected hash")
    parser.add_argument("--out", type=Path, help="New project directory")
    parser.add_argument("--limit", type=int, default=5, help="Maximum speakers or lines, default 5. Use 0 for all.")
    args = parser.parse_args()
    if args.limit < 0:
        parser.error("--limit cannot be negative")
    if args.list_speakers:
        if args.out or args.speaker:
            parser.error("--list-speakers does not write projects, omit --out and --speaker")
    elif not (args.out and args.speaker and re.fullmatch("[0-9a-fA-F]{8}", args.speaker_hash)):
        parser.error("Provide --speaker, an eight-digit --speaker-hash and --out")
    try:
        counts, held, jobs = candidates(args.index, args.links)
        if not counts:
            raise ValueError("No compatible story dialogue found. Check the index and link files.")
        for reason, count in sorted(held.items()):
            print(f"Held across all speakers ({reason}): {count}")
        if args.list_speakers:
            print("speaker_hash\tcandidate_lines")
            for speaker, n in counts.most_common(args.limit or None):
                print(f"{speaker:08x}\t{n}")
            return
        selected = [j for j in jobs if j[0] == int(args.speaker_hash, 16)]
        if not selected:
            raise ValueError("No matching dialogue for that hash")
        pilot = selected[:args.limit or None]
        write_project(args.out, pilot, args.speaker)
        print(f"Wrote {len(pilot)} of {len(selected)} candidate rows to {args.out}")
        print("Export the originals and confirm speaker identity before recording or converting.")
    except (OSError, EOFError, ValueError, KeyError, TypeError, IndexError) as err:
        parser.error(f"Cannot prepare project. {err}")


if __name__ == "__main__":
    main()

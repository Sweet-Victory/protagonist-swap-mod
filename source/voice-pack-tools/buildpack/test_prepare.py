"""Tiny SixNG-style input tables. No game files or FFmpeg needed."""
import csv
import gzip
import json
from pathlib import Path
import tempfile
import unittest

import prepare


def link(i, speaker=0xabcdef01):
    return dict(speaker={"hash": speaker}, audio=dict(
        archive=prepare.STORY, bank_offset=4096, stream_index=i,
        stream_id=i+1, data_offset=4096+128+4096*i, data_size=4096))


class PrepareTest(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.index = self.root / "audio.json.gz"
        self.links = self.root / "story.json"
        self.bank = dict(off=4096, size=8320, flags=0xff020001, streams=[
            [1, 19200, 48000, 11, 1, 1, 128, 4096],
            [2, 19200, 48000, 11, 1, 1, 4224, 4096],
        ])
        self.save_index()
        self.links.write_text(json.dumps({"links": [link(0), link(1)]}), encoding="utf-8")

    def save_index(self):
        with gzip.open(self.index, "wt", encoding="utf-8") as f:
            json.dump(dict(archive=prepare.STORY, archive_size=12416, banks=[self.bank]), f)

    def test_pilot(self):
        counts, held, jobs = prepare.candidates(self.index, [self.links])
        self.assertEqual(counts, {0xabcdef01: 2})
        self.assertFalse(held)
        out = self.root / "pilot"
        prepare.write_project(out, jobs[:1], "jason")
        with (out / "jobs.tsv").open(encoding="utf-8") as f:
            rows = list(csv.DictReader(f, delimiter="\t"))
        self.assertEqual(rows, [dict(id="jason_1000_00000001", source="originals/jason_1000_00000001.wav",
                                     awc_abs="1000", line_id="00000001", stream="0")])
        self.assertEqual((out / "banks.csv").read_text().splitlines(), ["awc_abs,size", "1000,8320"])
        self.assertTrue((out / "converted").is_dir() and (out / "originals").is_dir())
        with self.assertRaises(FileExistsError):
            prepare.write_project(out, jobs, "lucia")

    def test_mixed_and_duplicate_links(self):
        other = self.root / "ambient.json"
        other.write_text(json.dumps({"links": [link(0, 7), link(1), {}]}))
        counts, held, jobs = prepare.candidates(self.index, [self.links, other])
        self.assertEqual(counts, {0xabcdef01: 1})
        self.assertEqual(held, {"conflicting links": 1})
        self.assertEqual(jobs, [(0xabcdef01, 4096, 8320, 2, 1)])

    def test_mismatched_metadata(self):
        self.bank["streams"][0][6] += 1
        self.bank["streams"][1][4] = 2
        self.save_index()
        counts, held, jobs = prepare.candidates(self.index, [self.links])
        self.assertFalse(jobs or counts)
        self.assertEqual(held, {"index mismatch": 1, "unsupported format": 1})


if __name__ == "__main__":
    unittest.main()

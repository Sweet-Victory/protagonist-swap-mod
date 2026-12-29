"""Test both speaker packs or create a synthetic project. Requires FFmpeg on PATH."""
import argparse
import array
import csv
import math
import shutil
import struct
import subprocess
import tempfile
import wave
import zlib
from pathlib import Path

import review


BUILDER = Path(__file__).with_name("buildpack.exe").resolve()
FRAMES = 20
OFFSET = 0x1000


def tone(path, frequency):
    """Amplitude-modulated test signal. Each frame has 960 samples."""
    samples = array.array("h")
    for n in range(FRAMES * 960):
        envelope = 0.6 - 0.5 * math.cos(2 * math.pi * n / (FRAMES * 960))
        samples.append(round(7500 * envelope * math.sin(2 * math.pi * n * frequency / 48000)))
    with wave.open(str(path), "wb") as out:
        out.setparams((1, 2, 48000, 0, "NONE", ""))
        out.writeframes(samples.tobytes())


def data_chunk(original):
    data = subprocess.check_output([
        "ffmpeg.exe", "-nostdin", "-v", "error", "-i", str(original),
        "-c:a", "libopus", "-b:a", "64k", "-vbr", "off", "-application", "lowdelay",
        "-frame_duration", "20", "-f", "opus", "pipe:1",
    ])
    # The fixture has short, one-segment packets, including the two Opus headers.
    packets = []
    pos = 0
    while pos < len(data):
        assert data[pos:pos + 4] == b"OggS"
        count = data[pos + 26]
        lengths = data[pos + 27:pos + 27 + count]
        pos += 27 + count
        for size in lengths:
            assert size < 255
            packets.append(data[pos:pos + size])
            pos += size
    audio = packets[2:2 + FRAMES]
    assert len(audio) == FRAMES and all(len(p) == 160 for p in audio)
    blocks = []
    for i in range(0, FRAMES, 10):
        block = b"".join(struct.pack("<H", len(p)) + p for p in audio[i:i + 10])
        blocks.append(block.ljust(2048, b"\x00"))
    return b"".join(blocks)


def archive(original):
    """Create one small, synthetic two-stream bank without opening game files."""
    chunk = data_chunk(original)
    fmt = bytearray(32)
    struct.pack_into("<I", fmt, 0, FRAMES * 960)
    fmt[28] = 11
    bank = bytearray(128 + 2 * len(chunk))
    struct.pack_into("<4sHHIIII", bank, 0, b"ADAT", 1, 0xff02, 2, 0, 0x40000001, 0x40000002)
    for i in range(2):
        fmt_at = 64 + i * len(fmt)
        data_at = 128 + i * len(chunk)
        struct.pack_into("<QQ", bank, 24 + i * 16,
                         (0x76 << 56) | (len(fmt) << 28) | fmt_at,
                         (0x55 << 56) | (len(chunk) << 28) | data_at)
        bank[fmt_at:fmt_at + len(fmt)] = fmt
        bank[data_at:data_at + len(chunk)] = chunk
    return bytes(OFFSET) + bank


def example(folder):
    """Write only reusable project inputs. Never merge into a previous project."""
    folder.mkdir(parents=True, exist_ok=False)
    originals = folder / "originals"
    originals.mkdir()
    for source in ("one.wav", "two.wav"):
        tone(originals / source, 480)
    data = archive(originals / "one.wav")
    (folder / "test.rpf").write_bytes(data)
    (folder / "banks.csv").write_text(f"awc_abs,size\n1000,{len(data) - OFFSET}\n", encoding="utf-8")
    rows = (
        "id\tsource\tawc_abs\tline_id\tstream\n"
        "lucia_1000_00000001\toriginals/one.wav\t1000\t00000001\t0\n"
        "jason_1000_00000002\toriginals/two.wav\t1000\t00000002\t1\n"
    )
    (folder / "jobs.tsv").write_text(rows, encoding="utf-8-sig")
    wavs = folder / "converted"
    wavs.mkdir()
    tone(wavs / "lucia_1000_00000001.wav", 750)
    tone(wavs / "jason_1000_00000002.wav", 340)
    return data, rows


def smoke(folder):
    data, rows = example(folder)
    archive_path = folder / "test.rpf"
    jobs = folder / "jobs.tsv"
    wavs = folder / "converted"
    voice = wavs / "lucia_1000_00000001.wav"
    (folder / "legacy.csv").write_text(
        f'path,name,address,bytes\n"test,dir",bank,1000,{len(data) - OFFSET}\n', encoding="utf-8")
    (wavs / "lucia_unlisted.wav").write_bytes(b"ignored")
    try:
        example(folder)
    except FileExistsError:
        pass
    else:
        raise AssertionError("Example should refuse a pre-existing directory")

    def run(mode, speaker, *extra, fail=False, bank="banks.csv"):
        command = [str(BUILDER), mode, "--speaker", speaker, "--wavs", str(wavs),
                   "--archive", str(archive_path), "--awc", bank]
        if mode == "build":
            command.extend(["--lines", str(jobs)])
        result = subprocess.run(command + list(extra), cwd=folder, capture_output=True, timeout=30)
        if bool(result.returncode) != fail:
            raise AssertionError((result.args, result.returncode, result.stdout, result.stderr))
        return result.stdout

    for speaker, prefix, line in (("lucia", "fem", 1), ("jason", "male", 2)):
        pack = folder / (prefix + "-protag-voice.pack")
        run("build", speaker)
        raw = pack.read_bytes()
        assert raw[:4] == b"VVPK" and struct.unpack_from("<I", raw, 32)[0] == 1
        table = struct.unpack_from("<Q", raw, 56)[0]
        assert struct.unpack_from("<IIQ", raw, table) == (line, line - 1, OFFSET)
        run("verify", speaker, bank="legacy.csv")
        listen = folder / ("audition " + speaker)
        run("verify", speaker, "--listen", str(listen), "--lines", str(jobs), "--sample", "1")
        stem = f"{speaker}_1000_{line:08x}"
        packed = listen / (stem + ".wav")
        source = folder / "originals" / ("one.wav" if line == 1 else "two.wav")
        converted = wavs / packed.name
        assert set(listen.iterdir()) == {listen / "listen.tsv", packed}
        with (listen / "listen.tsv").open(encoding="utf8", newline="") as index:
            assert list(csv.DictReader(index, delimiter="\t")) == [
                dict(id=stem, source=str(source), converted=str(converted), packed=str(packed))
            ]
        def pcm(path):
            with wave.open(str(path), "rb") as wav:
                assert (wav.getframerate(), wav.getnchannels(), wav.getsampwidth()) == (48000, 1, 2)
                assert wav.getnframes() == FRAMES * 960
                return array.array("h", wav.readframes(wav.getnframes()))
        out, pre, original = pcm(packed), pcm(converted), pcm(source)
        # Re-encoding changes the waveform while preserving the converted signal.
        assert out != pre and out != original
        def correlation(x, y):
            return sum(a*b for a, b in zip(x, y)) / math.sqrt(sum(a*a for a in x) * sum(b*b for b in y))
        assert correlation(out, pre) > 0.90 and abs(correlation(out, original)) < 0.10
        run("verify", speaker, "--listen", str(listen), fail=True)
        assert pcm(packed) == out
        print(speaker, "build and verification passed")

    tables = [folder / ("audition " + role) / "listen.tsv" for role in ("lucia", "jason")]
    page = review.build(tables, "Original < converted", 5)
    assert page.count("data:audio/wav;base64,") == 6 and "Original &lt; converted" in page
    print("Offline comparison embeds both roles and all three listening stages")
    run("verify", "lucia", "--listen", "no-index")
    assert (folder / "no-index" / voice.name).is_file()
    tone(voice, 480)
    run("verify", "lucia", "--listen", "rejected", "--lines", str(jobs), fail=True)
    assert list((folder / "rejected").glob("*.wav")) == []
    tone(voice, 750)
    run("verify", "lucia", "--listen", "wrong-index", "--lines", str(jobs),
        "--pack", "male-protag-voice.pack", fail=True)
    assert not (folder / "wrong-index").exists()
    jobs.write_text(rows.replace("one.wav", "absent.wav"), encoding="utf-8")
    error = run("verify", "lucia", "--lines", str(jobs), "--listen", "missing-source", fail=True)
    assert b"Missing source WAV for lucia_1000_00000001" in error, error
    assert not (folder / "missing-source").exists()
    jobs.write_text(rows, encoding="utf-8-sig")
    (folder / "short.csv").write_text("awc_abs,size\n1000,128\n", encoding="utf-8")
    error = run("verify", "lucia", bank="short.csv", fail=True)
    assert b"chunk outside awc" in error, error
    print("Decoded sample, source reference, overwrite and rejected audio checks passed")
    pack = folder / "fem-protag-voice.pack"
    run("build", "lucia", "--workers", "1", "--ffmpeg", shutil.which("ffmpeg.exe"))
    before = pack.read_bytes()
    run("build", "lucia", "--report", str(jobs), fail=True)
    assert jobs.read_text(encoding="utf-8-sig") == rows
    run("build", "lucia", "--speaker", "jason", fail=True)
    run("build", "unknown", fail=True)
    # A mono IEEE float WAV with the target sample rate passes through FFmpeg
    # without resampling. A single NaN must fail before gain or timing checks.
    raw = bytearray(FRAMES * 960 * 4)
    struct.pack_into("<f", raw, 128, float("nan"))
    header = struct.pack("<4sI4s4sIHHIIHH4sI", b"RIFF", 36 + len(raw), b"WAVE", b"fmt ",
                         16, 3, 1, 48000, 48000 * 4, 4, 32, b"data", len(raw))
    voice.write_bytes(header + raw)
    error = run("build", "lucia", fail=True)
    assert b"non-finite sample" in error, error
    tone(voice, 750)
    jobs.write_text(rows.replace("00000001\t0", "00000001\t1"), encoding="utf-8")
    run("build", "lucia", fail=True)
    jobs.write_text(rows.replace("jason_", "lucia_"), encoding="utf-8")
    run("build", "lucia", fail=True)
    assert pack.read_bytes() == before

    # Give both streams to one role to test the line/range mapping independently of CRCs.
    second_voice = wavs / "lucia_1000_00000002.wav"
    tone(second_voice, 340)
    run("build", "lucia", "--out", "pair.pack")
    run("verify", "lucia", "--pack", "pair.pack")
    # Find the one sampled line, then mislabel only the other row as Jason.
    # Verification must check membership of both packed lines in Lucia's jobs.
    verify_pair = ("--pack", "pair.pack", "--sample", "1", "--lines", str(jobs))
    run("verify", "lucia", *verify_pair, "--listen", "one-of-two")
    with (folder / "one-of-two" / "listen.tsv").open(encoding="utf-8", newline="") as index:
        sampled = next(csv.DictReader(index, delimiter="\t"))["id"]
    unsampled, = {"lucia_1000_00000001", "lucia_1000_00000002"} - {sampled}
    both_rows = rows.replace("jason_", "lucia_")
    jobs.write_text(both_rows.replace(unsampled, unsampled.replace("lucia", "jason")), encoding="utf-8")
    error = run("verify", "lucia", *verify_pair, "--listen", "bad-membership", fail=True)
    assert b"No matching source row for " + unsampled.encode() in error, error
    assert not (folder / "bad-membership").exists()
    jobs.write_text(both_rows, encoding="utf-8")
    pair = (folder / "pair.pack").read_bytes()
    ranges, lines = struct.unpack_from("<QQ", pair, 0x30)
    blob = struct.unpack_from("<Q", pair, 0x58)[0]
    for offset, fmt, value, reason in (
        (0x18, "<I", 0, b"guard table empty"),
        (0x24, "<I", 1, b"expected one range and index"),
        (lines + 20, "<H", 0, b"line rindex"),
        (ranges + 16, "<I", 1, b"range owner mismatch"),
        (ranges, "<Q", 2**64 - 1, b"range past archive"),
    ):
        changed = bytearray(pair)
        struct.pack_into(fmt, changed, offset, value)
        if offset == 0x18:
            changed[0x80:ranges] = bytes(ranges - 0x80)
        struct.pack_into("<I", changed, 0x74, zlib.crc32(changed[0x80:blob]))
        struct.pack_into("<I", changed, 0x7C, zlib.crc32(changed[:0x7C]))
        (folder / "bad.pack").write_bytes(changed)
        result = run("verify", "lucia", "--pack", "bad.pack", fail=True)
        assert b"PACK FAIL " + reason in result, result
    print("Line counts, range ownership and archive bounds checked with valid CRCs")
    second_voice.unlink()
    run("build", "lucia", "--allow-partial")
    run("verify", "lucia")
    voice.unlink()
    before = pack.read_bytes()
    run("build", "lucia", "--allow-partial", fail=True)
    assert pack.read_bytes() == before
    assert archive_path.read_bytes() == data
    assert not list(folder.glob("*.tmp"))
    print("Bad input, partial build, existing pack and read-only input checks passed")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--example", type=Path, metavar="NEW_DIRECTORY",
                        help="Write synthetic inputs to a new folder. No compiled builder needed.")
    args = parser.parse_args()
    if args.example is not None:
        try:
            example(args.example)
        except FileExistsError:
            parser.error("Choose a new directory. That path already exists.")
        print("Created synthetic project in", args.example.resolve())
        print("Follow the buildpack README using test.rpf as the archive and converted as the WAV folder.")
        print("These test tones are for offline verification only. Do not install the sample packs.")
    else:
        with tempfile.TemporaryDirectory(prefix="voice pack test ") as temp:
            smoke(Path(temp) / "synthetic project")

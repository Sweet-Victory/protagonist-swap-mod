"""Build a small offline listening comparison from buildpack verify --listen output."""
import argparse
import base64
import csv
from html import escape
from pathlib import Path


PAGE = """<!doctype html>
<html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>Dialogue check</title>
<style>
*{box-sizing:border-box}
body{margin:0 auto;padding:clamp(20px,5vw,68px);max-width:1280px;background:#101517;color:#eef6f5;font:16px/1.5 system-ui,sans-serif}
header{margin-bottom:36px}header b{color:#8fddc2;font-size:12px;letter-spacing:2px}
h1{font-size:clamp(30px,5vw,52px);letter-spacing:-.04em;margin:8px 0}
p,small,footer{margin:0;color:#aabdc1}p{max-width:70ch}
article{border-top:1px solid #344448;padding:18px 0 24px}
h2{font-size:19px;margin:0 12px 0 0;display:inline}
small{font:13px monospace;overflow-wrap:anywhere}
section{display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:16px;margin-top:12px}
label{display:block;color:#cadadf;font-size:14px;font-weight:600}
label:last-child{color:#8fddc2}
audio{margin-top:7px;display:block;width:100%;height:42px}
footer{padding-top:12px;font-size:14px}
@media(max-width:900px){section{grid-template-columns:1fr;gap:12px}small{display:block}}
</style>
<header><b>PROTAGONIST SWAP &nbsp; / &nbsp; LISTENING TEST</b><h1>Dialogue check</h1>
<p>__NOTE__</p></header>
<main>__LINES__</main>
<footer>Original timing and levels. The last column is decoded Opus before any in-game effects.</footer>
<script>
document.addEventListener("play",event=>{
  document.querySelectorAll("audio").forEach(player=>{
    if(player!==event.target && !player.paused) player.pause();
  });
},true);
</script>
</html>
"""


def build(lists, note, limit):
    rows = []
    total = 0
    for table in lists:
        with table.open(encoding="utf-8-sig", newline="") as file:
            for i, row in enumerate(csv.DictReader(file, delimiter="\t")):
                if i >= limit:
                    break
                key = row["id"]
                title = key.split("_", 1)[0].title()
                if row["source"]:
                    title += " / " + Path(row["source"]).stem
                players = []
                for field, caption in (("source", "1. Source"), ("converted", "2. Converted"),
                                       ("packed", "3. Packed and decoded")):
                    if not row[field]:
                        players.append("<label>Source unavailable</label>")
                        continue
                    path = Path(row[field])
                    if not path.is_absolute():
                        path = table.parent / path
                    if path.suffix.lower() != ".wav":
                        raise ValueError(f"Expected a WAV file for {key}")
                    total += path.stat().st_size
                    if total > 64 * 1024 * 1024:
                        raise ValueError("Over 64 MiB of audio. Reduce --limit for a smaller page.")
                    data = path.read_bytes()
                    if data[:4] != b"RIFF" or data[8:12] != b"WAVE":
                        raise ValueError(f"Invalid WAV at {path}")
                    encoded = base64.b64encode(data).decode("ascii")
                    players.append(f'<label>{caption}<audio controls preload="metadata" '
                                   f'aria-label="{escape(title)} {caption}" '
                                   f'src="data:audio/wav;base64,{encoded}"></audio></label>')
                rows.append(f"<article><h2>{escape(title)}</h2><small>{escape(key)}</small>"
                            f"<section>{''.join(players)}</section></article>")
    if not rows:
        raise ValueError("No verified samples")
    return PAGE.replace("__NOTE__", escape(note)).replace("__LINES__", "\n".join(rows))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("tables", type=Path, nargs="+", help="One or more trusted local listen.tsv files")
    parser.add_argument("--out", type=Path, required=True, help="New .html file")
    parser.add_argument("--limit", type=int, default=5, help="Lines per table")
    parser.add_argument("--note", default="Compare the performance, conversion and final codec. Playing a clip pauses the others.")
    args = parser.parse_args()
    if args.out.suffix.lower() != ".html" or args.limit < 1:
        parser.error("Choose a new .html file and a positive limit")
    page = build(args.tables, args.note, args.limit)
    with args.out.open("x", encoding="utf-8") as file:
        file.write(page)
    print(args.out.resolve())


if __name__ == "__main__":
    main()

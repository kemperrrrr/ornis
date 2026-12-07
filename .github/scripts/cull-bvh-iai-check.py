#!/usr/bin/env python3
"""#337 F8 gate over the gungraun output of `benches/cull_bvh_iai.rs`.

Reads the bench log (stdin or a path), collects the Callgrind instruction
count (`Ir`) of every `cull_f8::<path> <id>` cell, and checks the BVH against
the linear pass of the same scene and share inside this one run (instruction
counts are deterministic, so no stored baseline is needed):

- `bvh_query` at most RATIO_QUERY of `linear` for every cell;
- `bvh_frame` (1 % dirty sync plus the query) at most RATIO_FRAME of
  `linear` at 1 % visible.

Prints a Markdown table (for $GITHUB_STEP_SUMMARY) and one `::notice::` with
the counts, plus one `::error::` per failed check. Exit code 1 on a failed
check or when no cell was parsed.
"""

import re
import sys

# Largest bvh_query / linear Ir ratio per visible share (percent -> ratio):
# about 1.5x the worst measured ratio (#337 review R10; CI 47754679613 measured
# 0.16-0.19 at 1 % and 0.27-0.48 at 10 % over the uniform, clustered, and
# spread scenes).
RATIO_QUERY = {1: 0.3, 10: 0.7}
# Largest bvh_frame / linear Ir ratio at 1 % visible (measured 0.32-0.49).
RATIO_FRAME = 0.75

ANSI = re.compile(r"\x1b\[[0-9;]*m")
HEADER = re.compile(r"cull_f8::(linear|bvh_query|bvh_frame)\s+(\w+?)_(\d+)\b")
INSTRUCTIONS = re.compile(r"^\s+Instructions:\s+([0-9][0-9,_]*)")


def parse(lines):
    """Ir per (path, scene, percent)."""
    counts = {}
    current = None
    for raw in lines:
        line = ANSI.sub("", raw.rstrip("\n"))
        header = HEADER.search(line)
        if header and not line.startswith(" "):
            path, scene, percent = header.groups()
            current = (path, scene, int(percent))
            continue
        found = INSTRUCTIONS.match(line)
        if found and current is not None:
            counts[current] = int(re.sub(r"[,_]", "", found.group(1)))
            current = None
    return counts


def check(counts):
    """Table rows and failure messages."""
    rows, failures = [], []
    cells = sorted({(scene, percent) for (_, scene, percent) in counts})
    for scene, percent in cells:
        linear = counts.get(("linear", scene, percent))
        query = counts.get(("bvh_query", scene, percent))
        frame = counts.get(("bvh_frame", scene, percent))
        if None in (linear, query, frame):
            failures.append(f"{scene}/{percent}%: missing cell in the bench output")
            continue
        rows.append((scene, percent, linear, query, frame))
        limit = RATIO_QUERY.get(percent)
        if limit is not None and query > linear * limit:
            failures.append(
                f"{scene}/{percent}%: bvh_query {query} Ir > {limit} x linear {linear} Ir"
            )
        if percent == 1 and frame > linear * RATIO_FRAME:
            failures.append(
                f"{scene}/{percent}%: bvh_frame {frame} Ir > {RATIO_FRAME} x linear {linear} Ir"
            )
    return rows, failures


def main():
    source = open(sys.argv[1]) if len(sys.argv) > 1 else sys.stdin
    counts = parse(source)
    rows, failures = check(counts)
    print("| scene | visible | linear Ir | bvh_query Ir | bvh_frame Ir | query/linear |")
    print("|---|---|---|---|---|---|")
    for scene, percent, linear, query, frame in rows:
        print(f"| {scene} | {percent} % | {linear} | {query} | {frame} | {query / linear:.3f} |")
    summary = "; ".join(
        f"{scene}/{percent}%: linear {linear} query {query} frame {frame}"
        for scene, percent, linear, query, frame in rows
    )
    print(f"::notice title=F8 instruction counts::{summary or 'no cells parsed'}")
    for failure in failures:
        print(f"::error title=F8 gate::{failure}")
    if not rows:
        print("::error title=F8 gate::no cull_f8 cell parsed from the bench output")
        return 1
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())

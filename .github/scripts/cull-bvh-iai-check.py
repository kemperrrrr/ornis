#!/usr/bin/env python3
"""#337 F8 report over the gungraun output of `benches/cull_bvh_iai.rs`.

Reads the bench log (stdin or a path) and collects the Callgrind instruction
count (`Ir`) of every `cull_f8::<path> <scene>_<percent>` cell. Every path
reads the same prepared sphere mirror (#337 review F-05); the baseline is
`linear`, the renderer's `Linear` / `Auto` scan (`SphereLanes`), and every
other path is reported as a ratio to it:

- `scalar`: the per-sphere scan of an array-of-structs mirror;
- `bvh_query`: one BVH query;
- `linear_frame` / `bvh_frame`: the staged 1 % jitter written into the
  lanes, or dirty-synced into the tree, plus the scan or the query.

Instruction counts ignore branch mispredictions and memory stalls, the very
costs the vectorized scan removes, so they gate nothing between paths: the
in-run gates are wall-clock ratios (`cull-bvh-wall-check.py`,
`frame-cull-ab-check.py`). This script fails only when a cell is missing;
the bench itself fails on an `Ir` growth past its soft limit.

Prints a Markdown table (for $GITHUB_STEP_SUMMARY) and one `::notice::` with
the counts. Exit code 1 when a cell is missing or nothing was parsed.
"""

import re
import sys

PATHS = ("linear", "scalar", "bvh_query", "linear_frame", "bvh_frame")

ANSI = re.compile(r"\x1b\[[0-9;]*m")
HEADER = re.compile(r"cull_f8::(" + "|".join(PATHS) + r")\s+(\w+?)_(\d+)\b")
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


def rows_of(counts):
    """One row per cell (`Ir` of every path in PATHS order) and the missing cells."""
    rows, missing = [], []
    cells = sorted({(scene, percent) for (_, scene, percent) in counts})
    for scene, percent in cells:
        values = [counts.get((path, scene, percent)) for path in PATHS]
        absent = [path for path, value in zip(PATHS, values) if value is None]
        if absent:
            missing.append(f"{scene}/{percent}%: missing {', '.join(absent)}")
            continue
        rows.append((scene, percent, values))
    return rows, missing


def main():
    source = open(sys.argv[1]) if len(sys.argv) > 1 else sys.stdin
    rows, missing = rows_of(parse(source))
    ratios = " | ".join(f"{path}/linear" for path in PATHS[1:])
    print(f"| scene | visible | {' | '.join(f'{path} Ir' for path in PATHS)} | {ratios} |")
    print("|---|---|" + "---|" * (2 * len(PATHS) - 1))
    for scene, percent, values in rows:
        linear = values[0]
        cells = " | ".join(str(value) for value in values)
        shares = " | ".join(f"{value / linear:.2f}" for value in values[1:])
        print(f"| {scene} | {percent} % | {cells} | {shares} |")
    summary = "; ".join(
        f"{scene}/{percent}%: " + " ".join(f"{p} {v}" for p, v in zip(PATHS, values))
        for scene, percent, values in rows
    )
    print(f"::notice title=F8 instruction counts::{summary or 'no cells parsed'}")
    for cell in missing:
        print(f"::error title=F8 report::{cell}")
    if not rows:
        print("::error title=F8 report::no cull_f8 cell parsed from the bench output")
        return 1
    return 1 if missing else 0


if __name__ == "__main__":
    sys.exit(main())

#!/usr/bin/env python3
"""#337 review F-02 / F-07 in-run gate over the frame A/B of
`crates/render/tests/frame_cull_ab.rs`.

Reads the `frame ab <scene> <mode>: cpu <p50> <p99> gbuffer <p50> <p99>
shadows <p50> <p99> gbuffer_gpu ... shadows_gpu ... samples ... views ...
listed ... culled ...` lines (milliseconds) of one run, prints them as a
Markdown table (for $GITHUB_STEP_SUMMARY), and gates on ratios between the
modes of the same run, which interleave on one renderer (absolute times of
a shared runner are reference only):

- `auto` CPU p50 at most RATIO_AUTO x `linear` CPU p50 (Auto is the linear
  scan; a mode flip to the BVH or a slower Auto path fails this);
- `linear` frame p50 (cpu + gbuffer + shadows wall clock) at most
  RATIO_FRAME x `off`: culling must pay for itself on the frame;
- `off` CPU p50 at most RATIO_UPLOAD x `off_full` CPU p50 (#337 review
  F-03): the dirty-run instance upload is never slower than the
  whole-frame write it replaced, beyond the noise of paired blocks.

Exit code 1 on a failed check, or when no line was parsed.
"""

import re
import sys

RATIO_AUTO = 1.25
RATIO_FRAME = 1.0
RATIO_UPLOAD = 1.15

NUM = r"([0-9.]+)"
PAIR = rf"{NUM} {NUM}"
LINE = re.compile(
    rf"frame ab (\w+) (\w+): cpu {PAIR} gbuffer {PAIR} shadows {PAIR} "
    rf"gbuffer_gpu (?:{PAIR}|unmeasured) shadows_gpu (?:{PAIR}|unmeasured) "
    r"samples (\d+) views (\d+) listed (\d+) culled (\d+)"
)
STAMPS = re.compile(r"frame ab (\w+) timestamps: (.*)")


def parse(lines, notes):
    """Row per (scene, mode): the ten timings (None when unmeasured) and
    the four counters; the timestamp support line of every scene goes to
    `notes`."""
    rows = {}
    for line in lines:
        stamps = STAMPS.search(line)
        if stamps:
            notes.append(f"{stamps.group(1)}: {stamps.group(2).strip()}")
        found = LINE.search(line)
        if not found:
            continue
        groups = found.groups()
        scene, mode = groups[0], groups[1]
        times = [None if g is None else float(g) for g in groups[2:12]]
        counters = [int(g) for g in groups[12:16]]
        rows[(scene, mode)] = (times, counters)
    return rows


def fmt(value):
    return "-" if value is None else f"{value:.3f}"


def main():
    source = open(sys.argv[1], encoding="utf-8") if len(sys.argv) > 1 else sys.stdin
    title = sys.argv[2] if len(sys.argv) > 2 else "frame A/B"
    notes = []
    rows = parse(source, notes)
    print(f"#### {title} (ms, p50 / p99)")
    print()
    print("| scene | mode | cpu | gbuffer wall | shadows wall | gbuffer gpu | shadows gpu "
          "| frame p50 | views | listed | culled |")
    print("|---|---|---|---|---|---|---|---|---|---|---|")
    for (scene, mode), (t, c) in rows.items():
        pairs = [f"{fmt(t[i])} / {fmt(t[i + 1])}" for i in range(0, 10, 2)]
        frame = t[0] + t[2] + t[4]
        print(f"| {scene} | {mode} | {' | '.join(pairs)} | {frame:.3f} | "
              f"{c[1]} | {c[2]} | {c[3]} |")
    failures = []
    for scene in sorted({scene for (scene, _) in rows}):
        get = lambda mode: rows.get((scene, mode))
        off, linear, auto = get("off"), get("linear"), get("auto")
        if None in (off, linear, auto):
            failures.append(f"{scene}: off, linear, or auto missing")
            continue
        if auto[0][0] > RATIO_AUTO * linear[0][0]:
            failures.append(
                f"{scene}: auto cpu p50 {auto[0][0]:.3f} ms > {RATIO_AUTO} x linear "
                f"{linear[0][0]:.3f} ms"
            )
        full = get("off_full")
        if full is None:
            failures.append(f"{scene}: off_full missing")
        elif off[0][0] > RATIO_UPLOAD * full[0][0]:
            failures.append(
                f"{scene}: off cpu p50 {off[0][0]:.3f} ms > {RATIO_UPLOAD} x off_full "
                f"{full[0][0]:.3f} ms"
            )
        frame = lambda row: row[0][0] + row[0][2] + row[0][4]
        if frame(linear) > RATIO_FRAME * frame(off):
            failures.append(
                f"{scene}: linear frame p50 {frame(linear):.3f} ms > {RATIO_FRAME} x off "
                f"{frame(off):.3f} ms"
            )
    summary = "; ".join(
        f"{scene} {mode}: cpu {fmt(t[0])} gbuffer {fmt(t[2])} shadows {fmt(t[4])} "
        f"gpu {fmt(t[6])}/{fmt(t[8])}"
        for (scene, mode), (t, _) in rows.items()
    )
    print(f"::notice title={title}::{summary or 'no frame ab line parsed'}")
    if notes:
        print(f"::notice title={title} timestamps::{'; '.join(notes)}")
    for failure in failures:
        print(f"::error title={title} gate::{failure}")
    if not rows:
        print(f"::error title={title} gate::no frame ab line parsed")
        return 1
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())

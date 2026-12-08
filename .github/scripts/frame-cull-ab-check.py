#!/usr/bin/env python3
"""#337 in-run gate over the frame A/B of
`crates/render/tests/frame_cull_ab.rs`.

Reads the `frame ab <scene> <mode>: cpu <p50> <p99> upload <p50> <p99>
gbuffer <p50> <p99> shadows <p50> <p99> gbuffer_gpu ... shadows_gpu ...
samples ... views ... listed ... culled ...` lines (milliseconds) of one
run, prints them as a Markdown table (for $GITHUB_STEP_SUMMARY), and gates
on ratios between the modes of the same run, which interleave on one
renderer (absolute times of a shared runner are reference only):

- `auto` CPU p50 at most RATIO_AUTO x `linear` CPU p50 (Auto is the linear
  scan spread over the rayon pool; a mode flip to the BVH or a parallel
  scan slower than the single-thread one fails this). Not on the scenes
  of AUTO_UNGATED: `occluded` is the #233 occlusion measurement, a
  250k-instance cut of the `vertex` view whose sub-millisecond scans
  flip the ratio on runner noise (0.647 vs 0.467 ms on M1); `vertex`
  gates the same view at 1M instances;
- `linear` and `auto` frame p50 (cpu + gbuffer + shadows wall clock) at
  most RATIO_FRAME x `off`: culling, on by default as `auto` (#233), must
  pay for itself on the frame;
- `off` upload p50 at most RATIO_UPLOAD[scene] x `off_full` upload p50:
  the dirty-run instance upload against the whole-frame write it
  replaced. Strict where the runs are sparse (`vertex` and `occluded`
  static: nothing to write; `cluster`: ten short runs, with room for the
  lavapipe runner, which measured 0.52-0.53 against 0.5 on unrelated
  changes and passed on re-run), noise-wide where they merge into nearly
  the whole buffer (`cpu`, a 1 % stride);
- `off` frame p50 at most RATIO_UPLOAD_FRAME x `off_full`: the transfer
  of the written bytes happens at submit (inside `gbuffer` wall), so the
  frame must not lose what the upload column wins.

`write cost` lines (`tests/write_buffer_cost.rs`) and the `armed` lines of
the `indirect` and `occlusion` arms (the latter with the Hi-Z
early/deferred/late/culled counts, #233) are copied into the summary as
they are; `indirect` and `occlusion` themselves are reported, not gated.

Exit code 1 on a failed check, or when no line was parsed.
"""

import re
import sys

RATIO_AUTO = 1.25
AUTO_UNGATED = {"occluded"}
RATIO_FRAME = 1.0
RATIO_UPLOAD = {"vertex": 0.25, "occluded": 0.25, "cluster": 0.6}
RATIO_UPLOAD_DEFAULT = 1.15
RATIO_UPLOAD_FRAME = 1.15

NUM = r"([0-9.]+)"
PAIR = rf"{NUM} {NUM}"
LINE = re.compile(
    rf"frame ab (\w+) (\w+): cpu {PAIR} upload {PAIR} gbuffer {PAIR} shadows {PAIR} "
    rf"gbuffer_gpu (?:{PAIR}|unmeasured) shadows_gpu (?:{PAIR}|unmeasured) "
    r"samples (\d+) views (\d+) listed (\d+) culled (\d+)"
)
STAMPS = re.compile(r"frame ab (\w+) timestamps: (.*)")
WRITE_COST = re.compile(r"(write cost .*|frame ab \w+ \w+ armed: .*)")

# Timing columns of a parsed row (p50 at the index, p99 right after it).
CPU, UPLOAD, GBUFFER, SHADOWS, GBUFFER_GPU, SHADOWS_GPU = 0, 2, 4, 6, 8, 10


def parse(lines, notes, costs):
    """Row per (scene, mode): the twelve timings (None when unmeasured)
    and the four counters; the timestamp support line of every scene goes
    to `notes`, the `write cost` lines to `costs`."""
    rows = {}
    for line in lines:
        stamps = STAMPS.search(line)
        if stamps:
            notes.append(f"{stamps.group(1)}: {stamps.group(2).strip()}")
        cost = WRITE_COST.search(line)
        if cost:
            costs.append(cost.group(1).strip())
        found = LINE.search(line)
        if not found:
            continue
        groups = found.groups()
        scene, mode = groups[0], groups[1]
        times = [None if g is None else float(g) for g in groups[2:14]]
        counters = [int(g) for g in groups[14:18]]
        rows[(scene, mode)] = (times, counters)
    return rows


def frame_p50(row):
    """cpu + gbuffer + shadows wall-clock p50 of a row."""
    return row[0][CPU] + row[0][GBUFFER] + row[0][SHADOWS]


def gate_upload(scene, get, failures):
    """The `off` / `off_full` upload and frame checks of one scene."""
    off, full = get("off"), get("off_full")
    if off is None or full is None:
        failures.append(f"{scene}: off or off_full missing")
        return
    ratio = RATIO_UPLOAD.get(scene, RATIO_UPLOAD_DEFAULT)
    if off[0][UPLOAD] > ratio * full[0][UPLOAD]:
        failures.append(
            f"{scene}: off upload p50 {off[0][UPLOAD]:.3f} ms > {ratio} x off_full "
            f"{full[0][UPLOAD]:.3f} ms"
        )
    if frame_p50(off) > RATIO_UPLOAD_FRAME * frame_p50(full):
        failures.append(
            f"{scene}: off frame p50 {frame_p50(off):.3f} ms > {RATIO_UPLOAD_FRAME} x "
            f"off_full {frame_p50(full):.3f} ms"
        )


def fmt(value):
    return "-" if value is None else f"{value:.3f}"


def main():
    source = open(sys.argv[1], encoding="utf-8") if len(sys.argv) > 1 else sys.stdin
    title = sys.argv[2] if len(sys.argv) > 2 else "frame A/B"
    notes, costs = [], []
    rows = parse(source, notes, costs)
    print(f"#### {title} (ms, p50 / p99)")
    print()
    print("| scene | mode | cpu | upload | gbuffer wall | shadows wall | gbuffer gpu "
          "| shadows gpu | frame p50 | views | listed | culled |")
    print("|---|---|---|---|---|---|---|---|---|---|---|---|")
    for (scene, mode), (t, c) in rows.items():
        pairs = [f"{fmt(t[i])} / {fmt(t[i + 1])}" for i in range(0, 12, 2)]
        frame = frame_p50((t, c))
        print(f"| {scene} | {mode} | {' | '.join(pairs)} | {frame:.3f} | "
              f"{c[1]} | {c[2]} | {c[3]} |")
    if costs:
        print()
        for cost in costs:
            print(f"- {cost}")
    failures = []
    for scene in sorted({scene for (scene, _) in rows}):
        get = lambda mode: rows.get((scene, mode))
        off, linear, auto = get("off"), get("linear"), get("auto")
        if None in (off, linear, auto):
            failures.append(f"{scene}: off, linear, or auto missing")
            continue
        if scene not in AUTO_UNGATED and auto[0][CPU] > RATIO_AUTO * linear[0][CPU]:
            failures.append(
                f"{scene}: auto cpu p50 {auto[0][CPU]:.3f} ms > {RATIO_AUTO} x linear "
                f"{linear[0][CPU]:.3f} ms"
            )
        gate_upload(scene, get, failures)
        for name, row in (("linear", linear), ("auto", auto)):
            if frame_p50(row) > RATIO_FRAME * frame_p50(off):
                failures.append(
                    f"{scene}: {name} frame p50 {frame_p50(row):.3f} ms > {RATIO_FRAME} x off "
                    f"{frame_p50(off):.3f} ms"
                )
    summary = "; ".join(
        f"{scene} {mode}: cpu {fmt(t[CPU])} upload {fmt(t[UPLOAD])} "
        f"gbuffer {fmt(t[GBUFFER])} shadows {fmt(t[SHADOWS])} "
        f"gpu {fmt(t[GBUFFER_GPU])}/{fmt(t[SHADOWS_GPU])}"
        for (scene, mode), (t, _) in rows.items()
    )
    print(f"::notice title={title}::{summary or 'no frame ab line parsed'}")
    if notes:
        print(f"::notice title={title} timestamps::{'; '.join(notes)}")
    if costs:
        print(f"::notice title={title} notes::{'; '.join(costs)}")
    for failure in failures:
        print(f"::error title={title} gate::{failure}")
    if not rows:
        print(f"::error title={title} gate::no frame ab line parsed")
        return 1
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())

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
- the dirty-run instance upload against the whole-frame write it
  replaced (`off` against `off_full`), on what it writes (#361): the
  `writes` / `bytes` columns count the `queue.write_buffer` calls and
  bytes into the per-object buffer, so these gates do not depend on the
  runner's clock. On every scene `off_full` writes the frame in one call
  per frame and `off` never writes more bytes than that. Where the runs
  are sparse (WRITE_GATED: `vertex` and `occluded` static, nothing to
  write; `cluster`, ten short blocks moving) `off` stays within
  WRITE_GATED[scene] = (calls, share of the `off_full` bytes) on every
  frame. Upload time is gated only on the dense scenes, where the runs
  merge into nearly the whole buffer (`cpu`, a 1 % stride): `off` upload
  p50 at most RATIO_UPLOAD x `off_full`, noise-wide. The sparse scenes'
  upload time is reported only: `cluster` at 0.5 failed on runner noise
  (#361);
- `off` frame p50 at most RATIO_UPLOAD_FRAME x `off_full`: the transfer
  of the written bytes happens at submit (inside `gbuffer` wall), so the
  frame must not lose what the upload column wins.

The five ratios are read from the `frame ab <scene> ratios:` line when
the test prints it: the median over the rounds of the per-round p50 ratio
(each compared pair runs back to back in a round, so a load spike moves
one round, not the ratio). The p50 columns above are the fallback for a
log without that line.

`write cost` lines (`tests/write_buffer_cost.rs`), the `armed` lines of
the `indirect`, `meshlet_nopx`, `meshlet`, `meshlet_stream`,
`meshlet_lod_stream`, `meshlet_lod`, `indirect_lod`, `occlusion`,
`meshlet_hiz`, `meshlet_lod_hiz`, the three `_dag` arms and their `_flat`
references (`occlusion` with the Hi-Z
early/deferred/late/culled counts, #233), the `meshlets` lines of the
meshlet arms (the kept pairs of the block's last readback and that
frame's meshlet draws, #235, the `_stream` arms with their triangle
stream's pairs and triangles),
the `triangles` lines of `lod_full`, `lod`, and `linear` (camera and
shadow triangles per mesh level, #126, #373), and the `gbuffer pairs`,
`select`, and `quality` lines of the `dag` scene (#385) are copied into the summary
as they are; `indirect`, the meshlet arms, `indirect_lod`,
`occlusion`, the `_hiz` arms, `lod_full`, and `lod` themselves are
reported, not gated.
So is the `custom` scene (REPORTED, #126 step 3): rigid custom meshes
drawn at their source mesh (`off`) and at their per-entity LOD (`lod`,
and `lod_full` with level 0 shadows, #373), both also with the
per-triangle culling of #235 (`off_tri`, `lod_tri`), with its
`triangles` lines; it has no culling modes to gate.
The `dense` scene (REPORTED, #235 stage 2b) is the meshlet measurement:
finely tessellated spheres whose back halves the meshlet culling drops.
The `dag` scene (REPORTED, #385) is the cluster DAG measurement: the
GPU LOD cut of the `_dag` arms against the mesh LOD chain (`meshlet_lod`,
`indirect_lod`), against their `_flat` arms (every pair tested instead
of the hierarchy walk, #385 step 5c) and the CPU selection, with its `gbuffer pairs`,
`select`, and `quality` lines; it runs no CPU-list arm to gate, so it
prints no `ratios` line (the gates read `ratios` of the gated scenes only:
a REPORTED scene may lack it). So is `dag_large` (REPORTED, #385 step
5d): the `dag` scene at 8× the size, its spheres straddling the frame's
edges, where the walk's frustum test of a node drops parts of the cut.
So is `dag_fine` (REPORTED, #385 step 5e): spheres about the frustum's
size over a finer DAG, enough pairs for the automatic choice to walk.
So is the `entry` scene (REPORTED, #385): GPU-skinned custom entries
whose registered cluster DAGs cull through the custom-entry meshlet
draw (`meshlet`) against the whole draw (`whole`), with its
`triangles` lines (drawn triangles and recorded entry meshlets).

Exit code 1 on a failed check, or when no line was parsed.
"""

import re
import sys

RATIO_AUTO = 1.25
AUTO_UNGATED = {"occluded"}
RATIO_FRAME = 1.0
# Sparse scenes: (most `off` write calls per frame, most `off` bytes per
# frame as a share of the `off_full` frame write). `cluster` moves ten
# blocks of 100 records; with last frame's movers settling next to them
# each block is one run (two at the phase wrap), about 2 % of the frame.
WRITE_GATED = {"vertex": (0, 0.0), "occluded": (0, 0.0), "cluster": (20, 0.1)}
# Largest off/off_full upload ratio on the dense scene. Why not 1.15: both
# paths write the same bytes in the same calls there (the runs merge into
# the whole frame), so the ratio is bookkeeping plus runner noise. On the CI
# runner of #410 the paired round medians were 1.117 while the pooled p50s
# were 1.202, and a historical pooled run failed at 1.19 - a 15 % bound was
# inside the noise.
RATIO_UPLOAD = 1.25
RATIO_UPLOAD_FRAME = 1.15
# Notices GitHub keeps per step, and the characters it keeps of each.
NOTICES = 10
NOTICE_CHARS = 4096
# Scenes in the table but outside the gates.
REPORTED = {"custom", "dag", "dag_fine", "dag_large", "dense", "entry"}

NUM = r"([0-9.]+)"
PAIR = rf"{NUM} {NUM}"
LINE = re.compile(
    rf"frame ab (\w+) (\w+): cpu {PAIR} upload {PAIR} gbuffer {PAIR} shadows {PAIR} "
    rf"gbuffer_gpu (?:{PAIR}|unmeasured) shadows_gpu (?:{PAIR}|unmeasured) "
    r"samples (\d+) views (\d+) listed (\d+) culled (\d+) "
    r"writes (\d+) (\d+) bytes (\d+) (\d+)"
)
STAMPS = re.compile(r"frame ab (\w+) timestamps: (.*)")
WRITE_COST = re.compile(r"(write cost .*|frame ab \w+ \w+ (?:armed|triangles|meshlets|select|pairs|quality): .*)")
# Median-of-rounds ratios: auto/linear CPU, off/off_full upload,
# linear/off frame, auto/off frame, off/off_full frame.
RATIOS = re.compile(
    r"frame ab (\w+) ratios: auto/linear cpu ([0-9.]+); off/off_full upload ([0-9.]+); "
    r"linear/off frame ([0-9.]+); auto/off frame ([0-9.]+); off/off_full frame ([0-9.]+)"
)

# Timing columns of a parsed row (p50 at the index, p99 right after it).
CPU, UPLOAD, GBUFFER, SHADOWS, GBUFFER_GPU, SHADOWS_GPU = 0, 2, 4, 6, 8, 10
# Counter columns: samples, views, listed, culled, then the write calls
# and bytes of the upload (p50 at the index, max right after it).
VIEWS, LISTED, CULLED, CALLS, BYTES = 1, 2, 3, 4, 6


def parse(lines, notes, costs, ratios):
    """Row per (scene, mode): the twelve timings (None when unmeasured)
    and the eight counters; the timestamp support line of every scene goes
    to `notes`, the `write cost` lines to `costs`, the median-of-rounds
    ratio line to `ratios`."""
    rows = {}
    for line in lines:
        stamps = STAMPS.search(line)
        if stamps:
            notes.append(f"{stamps.group(1)}: {stamps.group(2).strip()}")
        cost = WRITE_COST.search(line)
        if cost:
            costs.append(cost.group(1).strip())
        ratio = RATIOS.search(line)
        if ratio:
            ratios[ratio.group(1)] = tuple(float(value) for value in ratio.groups()[1:])
        found = LINE.search(line)
        if not found:
            continue
        groups = found.groups()
        scene, mode = groups[0], groups[1]
        times = [None if g is None else float(g) for g in groups[2:14]]
        counters = [int(g) for g in groups[14:22]]
        rows[(scene, mode)] = (times, counters)
    return rows


def frame_p50(row):
    """cpu + gbuffer + shadows wall-clock p50 of a row."""
    return row[0][CPU] + row[0][GBUFFER] + row[0][SHADOWS]


def gate_writes(scene, off, full, failures):
    """The clock-free `off` / `off_full` write checks of one scene (#361)."""
    full_calls, full_bytes = full[1][CALLS], full[1][BYTES]
    if full_calls != 1 or full[1][CALLS + 1] != 1 or full_bytes == 0:
        failures.append(
            f"{scene}: off_full writes {full_calls}..{full[1][CALLS + 1]} calls of "
            f"{full_bytes} B per frame, expected one whole-frame write"
        )
        return
    off_calls, off_bytes = off[1][CALLS + 1], off[1][BYTES + 1]
    if off_bytes > full_bytes:
        failures.append(
            f"{scene}: off writes up to {off_bytes} B per frame > off_full {full_bytes} B"
        )
    if scene not in WRITE_GATED:
        return
    max_calls, share = WRITE_GATED[scene]
    if off_calls > max_calls:
        failures.append(f"{scene}: off writes up to {off_calls} calls per frame > {max_calls}")
    if off_bytes > share * full_bytes:
        failures.append(
            f"{scene}: off writes up to {off_bytes} B per frame > {share} x off_full "
            f"{full_bytes} B"
        )


def gate_upload(scene, get, ratio, failures):
    """The `off` / `off_full` write, upload, and frame checks of one scene."""
    off, full = get("off"), get("off_full")
    if off is None or full is None:
        failures.append(f"{scene}: off or off_full missing")
        return
    gate_writes(scene, off, full, failures)
    if scene not in WRITE_GATED:
        measured = ratio[1] if ratio else off[0][UPLOAD] / full[0][UPLOAD]
        if measured > RATIO_UPLOAD:
            failures.append(
                f"{scene}: off/off_full upload ratio {measured:.3} > {RATIO_UPLOAD} "
                f"(off p50 {off[0][UPLOAD]:.3f} ms, off_full {full[0][UPLOAD]:.3f} ms)"
            )
    measured = ratio[4] if ratio else frame_p50(off) / frame_p50(full)
    if measured > RATIO_UPLOAD_FRAME:
        failures.append(
            f"{scene}: off/off_full frame ratio {measured:.3} > {RATIO_UPLOAD_FRAME} "
            f"(off p50 {frame_p50(off):.3f} ms, off_full {frame_p50(full):.3f} ms)"
        )


# Order of a scene's extra lines in its notice: the DAG measurement and the
# kept meshlets first, the `armed` and `triangles` lines last (the first
# past the cut). `sorted` is stable, so lines of one rank keep their order.
NOTICE_ORDER = (" pairs: ", " quality: ", " select: ", " meshlets: ")


def notice_rank(line):
    """Rank of `line` in a scene's notice (NOTICE_ORDER, the rest last)."""
    return next((rank for rank, key in enumerate(NOTICE_ORDER) if key in line), len(NOTICE_ORDER))


def fit_notice(parts):
    """`parts` joined by `; `, cut at a part boundary to NOTICE_CHARS, with
    the parts left out counted at the end."""
    kept, length = [], 0
    for part in parts:
        if length + len(part) + 2 > NOTICE_CHARS - 40:
            return "; ".join(kept) + f"; ... {len(parts) - len(kept)} more in the summary"
        kept.append(part)
        length += len(part) + 2
    return "; ".join(kept)


def fmt(value):
    return "-" if value is None else f"{value:.3f}"


def main():
    source = open(sys.argv[1], encoding="utf-8") if len(sys.argv) > 1 else sys.stdin
    title = sys.argv[2] if len(sys.argv) > 2 else "frame A/B"
    notes, costs, ratios = [], [], {}
    rows = parse(source, notes, costs, ratios)
    print(f"#### {title} (ms, p50 / p99; writes and bytes per frame, p50 / max)")
    print()
    print("| scene | mode | cpu | upload | gbuffer wall | shadows wall | gbuffer gpu "
          "| shadows gpu | frame p50 | views | listed | culled | writes | bytes |")
    print("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
    for (scene, mode), (t, c) in rows.items():
        pairs = [f"{fmt(t[i])} / {fmt(t[i + 1])}" for i in range(0, 12, 2)]
        frame = frame_p50((t, c))
        print(f"| {scene} | {mode} | {' | '.join(pairs)} | {frame:.3f} | "
              f"{c[VIEWS]} | {c[LISTED]} | {c[CULLED]} | {c[CALLS]} / {c[CALLS + 1]} | "
              f"{c[BYTES]} / {c[BYTES + 1]} |")
    if costs:
        print()
        for cost in costs:
            print(f"- {cost}")
    failures = []
    for scene in sorted({scene for (scene, _) in rows} - REPORTED):
        get = lambda mode: rows.get((scene, mode))
        off, linear, auto = get("off"), get("linear"), get("auto")
        if None in (off, linear, auto):
            failures.append(f"{scene}: off, linear, or auto missing")
            continue
        ratio = ratios.get(scene)
        if scene not in AUTO_UNGATED:
            measured = ratio[0] if ratio else auto[0][CPU] / linear[0][CPU]
            if measured > RATIO_AUTO:
                failures.append(
                    f"{scene}: auto/linear cpu ratio {measured:.3} > {RATIO_AUTO} "
                    f"(auto p50 {auto[0][CPU]:.3f} ms, linear {linear[0][CPU]:.3f} ms)"
                )
        gate_upload(scene, get, ratio, failures)
        for name, row, index in (("linear", linear, 2), ("auto", auto, 3)):
            measured = ratio[index] if ratio else frame_p50(row) / frame_p50(off)
            if measured > RATIO_FRAME:
                failures.append(
                    f"{scene}: {name}/off frame ratio {measured:.3} > {RATIO_FRAME} "
                    f"({name} p50 {frame_p50(row):.3f} ms, off {frame_p50(off):.3f} ms)"
                )
    # One notice per scene, and at most NOTICES in all: GitHub keeps ten
    # notices of a step and cuts each at NOTICE_CHARS. A scene's notice
    # carries its arms, then its `meshlets` and `select` lines, then its
    # `armed` and `triangles` lines (the first to go past the cut); the
    # timestamps and the `write cost` lines get one notice each.
    summaries = {}
    for (scene, mode), (t, c) in rows.items():
        summaries.setdefault(scene, []).append(
            f"{scene} {mode}: cpu {fmt(t[CPU])} upload {fmt(t[UPLOAD])} "
            f"gbuffer {fmt(t[GBUFFER])} shadows {fmt(t[SHADOWS])} "
            f"gpu {fmt(t[GBUFFER_GPU])}/{fmt(t[SHADOWS_GPU])} "
            f"writes {c[CALLS + 1]} bytes {c[BYTES + 1]}"
        )
    scene_costs = [cost for cost in costs if cost.startswith("frame ab ")]
    for cost in sorted(scene_costs, key=notice_rank):
        summaries.setdefault(cost.split()[2], []).append(cost)
    for scene, summary in summaries.items():
        print(f"::notice title={title} {scene}::{fit_notice(summary)}")
    if not summaries:
        print(f"::notice title={title}::no frame ab line parsed")
    if notes:
        print(f"::notice title={title} timestamps::{fit_notice(notes)}")
    notes_only = [cost for cost in costs if not cost.startswith("frame ab ")]
    if notes_only:
        print(f"::notice title={title} notes::{fit_notice(notes_only)}")
    count = len(summaries) + bool(notes) + bool(notes_only)
    if count > NOTICES:
        print(f"::warning title={title}::{count} notices, GitHub shows {NOTICES}")
    for failure in failures:
        print(f"::error title={title} gate::{failure}")
    if not rows:
        print(f"::error title={title} gate::no frame ab line parsed")
        return 1
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())

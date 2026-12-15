#!/usr/bin/env python3
"""#337 review F-05 / F-07 and #233 review F1 in-run gate over the
wall-clock series of `tests/cull_bvh_scenes.rs`
(`cull scenes <scene>/<size>/<p>pct <path>: p50 ...`).

Absolute times of a shared runner are noise; the ratio of two paths timed
frame by frame in the same process is not. The gate keeps:

- the renderer's linear scan (`linear`, `SphereLanes`) ahead of the
  per-sphere scan of the same mirror (`scalar`) by RATIO_SCALAR of the p50
  per visible share (about 1/7 measured locally at 1 % and 10 %; the dense
  share only must not lose), where the cell has a `scalar` series;
- the default `auto` scan (the rayon pool once the kept groups hold two
  chunks) no slower than RATIO_AUTO x `linear` in every cell, and ahead of
  it by RATIO_AUTO_WIN on the million cells at MIN_WIN_SHARE % visible and
  more (the case the pool is for), when the runner has two CPUs or more.
  The `cull scenes <label> auto tasks: <engaged> of <frames>` line says how
  often the pool actually ran: when it did not run every frame the cell is
  the single-thread scan plus the kept-groups pass, so only the wide
  RATIO_AUTO_IDLE overhead bound applies (the tight bound would gate the
  cost of deciding not to parallelize).

Every other path (and the `tighten` refit) is reported as a ratio to
`linear`. The `ratio <path>/<reference>: p50 ...` lines are the paired
per-frame ratios of two paths timed back to back: the gate reads their
p50 instead of the ratio of two pooled p50s, so a machine drifting
between the paths cannot skew it.

Prints a Markdown table (for $GITHUB_STEP_SUMMARY), one `::error::` per
failed check; exit code 1 on a failed check or when no series was parsed.
"""

import re
import sys

# Largest linear / scalar ratio per visible share (percent -> ratio); the
# ratio is the paired per-frame p50 when the series prints it.
RATIO_SCALAR = {1: 0.5, 10: 0.5, 100: 1.0}
# Largest auto / linear ratio of any cell (paired per-frame p50 when
# printed, else the ratio of the p50s).
RATIO_AUTO = 1.25
# Largest auto / linear ratio of a cell whose scan never ran on the
# pool: the same single-thread scan plus the kept-groups pass, so only a
# pathological overhead fails.
RATIO_AUTO_IDLE = 2.0
# Largest auto / linear ratio of a large dense cell on a multi-core runner.
RATIO_AUTO_WIN = 0.8
# Smallest size and visible share of the cells that must show the pool's win.
MIN_WIN_SIZE = 1_000_000
MIN_WIN_SHARE = 50
PATHS = ("linear", "scalar", "auto", "bvh", "matrices", "tighten")

LINE = re.compile(r"cull scenes (\w+)/(\d+)/(\d+)pct\s+(\w+)\s*: p50 ([0-9.]+)(ns|µs|us|ms|s)\b")
TASKS = re.compile(r"cull scenes (\w+)/(\d+)/(\d+)pct\s+auto tasks: (\d+) of (\d+)")
PAIRED = re.compile(r"cull scenes (\w+)/(\d+)/(\d+)pct\s+ratio (\w+)/(\w+): p50 ([0-9.]+)")
CPUS = re.compile(r"^cpus: (\d+)")
UNIT_MS = {"ns": 1e-6, "µs": 1e-3, "us": 1e-3, "ms": 1.0, "s": 1e3}


def parse(lines):
    """p50 in milliseconds per (scene, size, percent, path), the CPU count,
    the frames the auto path ran on the pool per cell, and the paired
    per-frame p50 ratio per (cell, path, reference)."""
    p50, cpus, tasks, paired = {}, None, {}, {}
    for line in lines:
        found = LINE.search(line)
        if found:
            scene, size, percent, path, value, unit = found.groups()
            p50[(scene, int(size), int(percent), path)] = float(value) * UNIT_MS[unit]
        counted = CPUS.match(line)
        if counted:
            cpus = int(counted.group(1))
        engaged = TASKS.search(line)
        if engaged:
            scene, size, percent, ran, frames = engaged.groups()
            tasks[(scene, int(size), int(percent))] = (int(ran), int(frames))
        pair = PAIRED.search(line)
        if pair:
            scene, size, percent, path, reference, value = pair.groups()
            paired[((scene, int(size), int(percent)), path, reference)] = float(value)
    return p50, cpus, tasks, paired


def check_cell(cell, values, cpus, tasks, paired):
    """Failed checks of one (scene, size, percent) cell: the paired
    per-frame p50 ratio when the series printed it, else the ratio of the
    p50s."""
    scene, size, percent = cell
    name = f"{scene}/{size}/{percent}%"
    linear, scalar, auto = values["linear"], values["scalar"], values["auto"]
    failures = []
    limit = RATIO_SCALAR.get(percent)
    if scalar is not None and limit is not None:
        measured = paired.get((cell, "linear", "scalar"), linear / scalar)
        if measured > limit:
            failures.append(
                f"{name}: linear/scalar ratio {measured:.3} > {limit} "
                f"(linear p50 {linear:.3f} ms, scalar {scalar:.3f} ms)"
            )
    if auto is None:
        failures.append(f"{name}: auto series missing")
        return failures
    engaged = tasks.get(cell)
    parallel = engaged is None or engaged[0] == engaged[1]
    limit = RATIO_AUTO if parallel else RATIO_AUTO_IDLE
    measured = paired.get((cell, "auto", "linear"), auto / linear)
    if measured > limit:
        note = "" if parallel else " (the pool did not run every frame: overhead bound only)"
        failures.append(
            f"{name}: auto/linear ratio {measured:.3} > {limit}{note} "
            f"(auto p50 {auto:.3f} ms, linear {linear:.3f} ms)"
        )
    wins = size >= MIN_WIN_SIZE and percent >= MIN_WIN_SHARE and (cpus or 0) >= 2
    if wins and measured > RATIO_AUTO_WIN:
        failures.append(
            f"{name}: auto/linear ratio {measured:.3} > {RATIO_AUTO_WIN} "
            f"on {cpus} CPUs (the pool does not pay off)"
        )
    return failures


def main():
    source = open(sys.argv[1], encoding="utf-8") if len(sys.argv) > 1 else sys.stdin
    p50, cpus, tasks, paired = parse(source)
    cells = sorted({key[:3] for key in p50})
    failures = []
    print("| scene | size | visible | " + " | ".join(f"{p} p50 ms" for p in PATHS) + " | "
          + " | ".join(f"{p}/linear" for p in PATHS[1:]) + " |")
    print("|---|---|---|" + "---|" * (2 * len(PATHS) - 1))
    for cell in cells:
        values = {path: p50.get(cell + (path,)) for path in PATHS}
        linear = values["linear"]
        if linear is None:
            failures.append(f"{cell[0]}/{cell[1]}/{cell[2]}%: linear series missing")
            continue
        times = " | ".join("-" if v is None else f"{v:.3f}" for v in values.values())
        ratios = " | ".join(
            "-" if values[p] is None else f"{values[p] / linear:.2f}" for p in PATHS[1:]
        )
        print(f"| {cell[0]} | {cell[1]} | {cell[2]} % | {times} | {ratios} |")
        failures.extend(check_cell(cell, values, cpus, tasks, paired))
    for failure in failures:
        print(f"::error title=F8 wall-clock gate::{failure}")
    if not cells:
        print("::error title=F8 wall-clock gate::no cull scenes series parsed")
        return 1
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())

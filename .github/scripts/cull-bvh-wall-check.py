#!/usr/bin/env python3
"""#337 review F-05 / F-07 in-run gate over the wall-clock F8 series of
`tests/cull_bvh_scenes.rs` (`cull scenes <scene>/<size>/<p>pct <path>: p50 ...`).

Absolute times of a shared runner are noise; the ratio of two paths timed
frame by frame in the same process is not. The gate keeps the renderer's
linear scan (`linear`, `SphereLanes`) ahead of the per-sphere scan of the
same mirror (`scalar`) by RATIO_SCALAR of the p50 per visible share (about
1/7 measured locally at 1 % and 10 %; the dense share only must not lose).
Every other path is reported as a ratio to `linear`.

Prints a Markdown table (for $GITHUB_STEP_SUMMARY), one `::error::` per
failed check; exit code 1 on a failed check or when no series was parsed.
"""

import re
import sys

# Largest linear / scalar p50 ratio per visible share (percent -> ratio).
RATIO_SCALAR = {1: 0.5, 10: 0.5, 100: 1.0}
PATHS = ("linear", "scalar", "parallel", "bvh", "matrices")

LINE = re.compile(r"cull scenes (\w+)/(\d+)/(\d+)pct\s+(\w+)\s*: p50 ([0-9.]+)(ns|µs|us|ms|s)\b")
UNIT_MS = {"ns": 1e-6, "µs": 1e-3, "us": 1e-3, "ms": 1.0, "s": 1e3}


def parse(lines):
    """p50 in milliseconds per (scene, percent, path)."""
    p50 = {}
    for line in lines:
        found = LINE.search(line)
        if found:
            scene, _, percent, path, value, unit = found.groups()
            p50[(scene, int(percent), path)] = float(value) * UNIT_MS[unit]
    return p50


def main():
    source = open(sys.argv[1], encoding="utf-8") if len(sys.argv) > 1 else sys.stdin
    p50 = parse(source)
    cells = sorted({(scene, percent) for (scene, percent, _) in p50})
    failures = []
    print("| scene | visible | " + " | ".join(f"{p} p50 ms" for p in PATHS) + " | "
          + " | ".join(f"{p}/linear" for p in PATHS[1:]) + " |")
    print("|---|---|" + "---|" * (2 * len(PATHS) - 1))
    for scene, percent in cells:
        values = [p50.get((scene, percent, path)) for path in PATHS]
        linear, scalar = values[0], values[1]
        if linear is None or scalar is None:
            failures.append(f"{scene}/{percent}%: linear or scalar series missing")
            continue
        times = " | ".join("-" if v is None else f"{v:.3f}" for v in values)
        ratios = " | ".join("-" if v is None else f"{v / linear:.2f}" for v in values[1:])
        print(f"| {scene} | {percent} % | {times} | {ratios} |")
        limit = RATIO_SCALAR.get(percent)
        if limit is not None and linear > scalar * limit:
            failures.append(
                f"{scene}/{percent}%: linear p50 {linear:.3f} ms > {limit} x scalar {scalar:.3f} ms"
            )
    for failure in failures:
        print(f"::error title=F8 wall-clock gate::{failure}")
    if not cells:
        print("::error title=F8 wall-clock gate::no cull scenes series parsed")
        return 1
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())

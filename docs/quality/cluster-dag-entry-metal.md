# The custom-entry meshlet draw on Metal: where the 260 ms go (#385)

The frame A/B `entry` scene measures the custom-entry meshlet draw (256
GPU-skinned entries over one shared cluster DAG) against the same scene
drawn whole. On `macos-latest` (Apple Paravirtual Metal) the meshlet arm
lost the whole arm by an order of magnitude, and the recorded numbers could
not say why: one arm, no decomposition. This note is the decomposition —
measured, not estimated — and what it implies for the path's design.

The measurement is a CI run on a **paravirtual** GPU, not an M1. It answers
"what in this arm is expensive" (which is a code question and does not need
real hardware), not "would a real M1 tolerate it" (which does, see the
protocol at the end).

## The measured decomposition

Frame A/B `entry` scene, three arms interleaved over three rounds, 60 frames
each, medians; `gbuffer` is submit → device idle, `cpu` is the recording
part, `shadows` is the shadow pass (`whole`/`cull`/`meshlet` differ only in
whether the entry culling runs and whether the per-meshlet draws run):

| arm | macos-latest g-buffer | macos-latest cpu | macos-latest shadows | ubuntu-latest (lavapipe) g-buffer |
|---|---|---|---|---|
| `whole` — entries drawn whole, no meshlet culling | 11.510 ms | 26.891 ms | 7.002 ms | 172.155 ms |
| `cull` — per-entry culling recorded, the entries then drawn whole | 274.362 ms | 54.644 ms | 13.676 ms | 53.672 ms |
| `meshlet` — culling and per-meshlet draws | 350.067 ms | 59.968 ms | 10.697 ms | 147.378 ms |

All three arms stage the same scene: 1 540 096 camera triangles, 256 entries
recorded, and the two meshlet arms cull the same meshlets — 54 016 per frame
on macOS (211 clusters per entry), 54 528 on lavapipe. The arms' assertion is
in `assert_entry` (`crates/render-tests/tests/gpu/frame_cull_ab/entry.rs`).

Two runs of this code give the same shape at a runner-dependent magnitude
(run A is the table; run B is the next `frame-ab (macos-latest)` job,
164158776714, green): A `whole` 11.510 / `cull` 274.362 / `meshlet` 350.067 ms
→ draws 75.7 ms (1.40 µs each), culling 262.9 ms (1.03 ms/entry); B 13.226 /
348.136 / 402.769 ms → draws 54.6 ms (1.01 µs each), culling 334.9 ms
(1.31 ms/entry). The draw : culling ratio is 1 : 5 in both, so what follows
does not depend on which run is quoted, only the absolute magnitude does.

Derived, macOS (run A):

* **the per-meshlet draws** — `meshlet − cull` = 75.7 ms for 54 016
  (list rebind + `draw_indexed_indirect`) pairs ≈ **1.40 µs per meshlet**,
  including the 256 per-entry bind groups (they are created in
  `draw_entry_meshlets`, which `cull` skips);
* **the per-entry culling** — `cull − whole` = 262.9 ms ≈ **1.03 ms per
  entry** per frame, plus 6.7 ms in the shadow pass; `cull` creates no bind
  group and issues no draw, so this is 256 × (one compute pass with its
  `set_bind_group`s and dispatch args + the per-object copy + the staging
  `write_buffer`s) and nothing else;
* **the CPU part** — 26.9 → 54.6 ms (`+27.8 ms`, 0.11 ms/entry) for the
  culling, +5.3 ms more for the draws.

And on lavapipe in the same run:

* the draws cost 93.7 ms for 54 528 pairs ≈ **1.72 µs per meshlet** — *more*
  than on Metal, so per-meshlet draws carry no Metal-specific penalty at all;
* the culling (`cull`'s GPU time 42.8 ms over 256 entries) ≈ **0.167 ms per
  entry**, 6× cheaper than on the paravirtual runner — that is where the
  virtualization shows, and it is a multiplier on a cost that is too large
  on *both* backends.

## What that refutes and what it confirms

The note this one replaces ranked five hypotheses. The measured split
settles three of them:

| # | hypothesis | verdict |
|---|---|---|
| H1 | per-meshlet indirect draws dominate | **refuted**: the draws are 1.40 µs each, *below* lavapipe's 1.72 µs, and 22 % of the arm's extra time |
| H2 | the per-meshlet `set_bind_group` dominates | **refuted with H1**: it is inside the same 1.40 µs pair, and the cull arm rebinds nothing while still paying 262.9 ms |
| H3 | 256 per-entry compute passes dominate | **confirmed**: 262.9 ms of the 338.6 ms extra, in the arm that does nothing but cull |
| H4 | `create_bind_group` per entry per frame | **bounded**: 256 creations live inside the 75.7 ms draws delta, so at most ~0.3 µs each — not the story |
| H5 | the pose refresh | **excluded by design**: static palettes, one posed upload per entry; `posed_meshlet_uploads()` would have shown otherwise |

So the arm is not slow because it draws per meshlet; it is slow because it
**culls per entry**. The earlier reading of the same numbers ("one indirect
draw and bind group per meshlet/entry costs far more there than the whole
draw's multi-draw") was a guess the decomposition does not support: the
multi-draw form would win back ~75 ms of 350, the culling batch ~263 ms.

That also reshapes the fix order:

1. **one cull over all entries**, not 256 culls (the batch's own
   `MeshletCull` over a culler that holds every entry's instances) — the
   262.9 ms;
2. **one multi-draw over the combined lists** instead of a draw per meshlet
   — the 75.7 ms.

Both land on the same requirement: the skinned vertex stage must read its
per-object record from the *list*, exactly as `vs_main_indirect` does for
the shared path. See the next section.

## What the `meshlet` arm does per frame

Read off the code, per entry (256 entries):

1. `stage_entry_candidate` (`entry.rs`): `Culler::compact` (uploads only:
   the params/args `queue.write_buffer`s and any dirty instance run) and
   `MeshletCull::stage` — per entry, one `queue.write_buffer` of the level
   records (`crates/render/src/meshlet_cull/gpu.rs`, `stage_records`) and,
   with the DAG walk on, the walk's seeding writes.
2. `record_entry`: a `copy_buffer_to_buffer` of the entry's 208-byte
   per-object record into the entry's one-record copy, then
   `Culler::record_compact` and `MeshletCull::record` — one compute pass
   with the cull dispatch, the args dispatch and (walk on) one dispatch per
   hierarchy depth below the seeds
   (`crates/render/src/meshlet_cull/gpu/walk.rs`). **256 separate compute
   passes per frame**, each with its own `set_bind_group`es: the 262.9 ms.
3. `draw_entry_meshlets`: a new bind group per entry per frame
   (`device.create_bind_group`, the skinned layout with the palette slot and
   the per-object copy), then `MeshletDraws::draw` → with
   `force_each_draws` the `draw_each` branch
   (`crates/render/src/meshlet_cull/gpu/draw.rs`): per drawn meshlet, one
   `set_bind_group(1, …)` and one `draw_indexed_indirect`. 54 016 pairs:
   the 75.7 ms.

The `whole` arm pays one multi-draw per level over a compact instance list;
the shared (non-entry) path pays one cull and one multi-draw for the whole
batch — `dense` and `dag` in the same run show what that costs on the same
runner (a few ms), which is the shape the entry path should converge to.

## Why per-meshlet draws at all, and what the fix is

`force_each_draws` exists because the skinned vertex stage is
`vs_main_skinned` (`crates/gpu-skinning/src/vertex.rs`), which indexes the
`per_objects` storage buffer by **`instance_index()`**, and the entry's
per-object record must be read at index 0 of a one-record copy the draw
binds (a `slot · 208` byte offset into the shared buffer would not meet the
storage offset alignment). A multi-draw over many lists gives
`instance_index` the *list* index, which the stage would read as an object
index — wrong. The shared (non-skinned) path does not have this problem:
`vs_main_indirect` (`crates/gpu-gbuffer/src/vertex.rs`) reads
`indices.load(instance_index())` — the list — and takes the object index
from it, which is why the shared path can `multi_draw_indexed_indirect`
(`draw_at_once`) and the entry path cannot. And the entry path walks *every
meshlet of the culled levels*, kept pairs or not (`draw.rs`: "every meshlet
is drawn, kept pairs or not"), so 211 clusters per entry become 54 016
draws.

The structural fix is therefore **one shader entry**: a
`vs_main_skinned_indirect` that does `shade(indices.load(instance_index()),
…)` over the two-group layout the entry draws already use. It removes the
per-meshlet draw *and* the one-record per-object copy (the list carries the
slot; a whole-buffer storage read has no offset-alignment constraint), and
it is what lets the entries share a single cull — a combined culler's lists
need the list to name the object, which is exactly what the new stage reads.
It needs `cargo xtask build-shaders --package ornis-gpu-skinning --entry
vs_main_skinned_indirect` and the checked-in artifact, i.e. a machine with a
toolchain.

The culling batch is host work on top of it: `stage_entry_candidate` and
`record_entry` currently take one `MeshletCull` per entry; the batch path
already culls a whole culler's instances in one pass, and the entries are
just more instances of one shared DAG geometry.

## Is it the paravirtual runner

Partly, and measurably:

* the per-entry culling is 6× more expensive on the paravirtual runner than
  on lavapipe (0.167 vs 1.03 ms), which is what per-command virtualization
  looks like: every dispatch, bind and encoder boundary is marshalled into
  the host;
* the per-meshlet draws are *not* inflated (1.40 vs 1.72 µs), so the runner
  does not charge more per draw than a CPU rasterizer's driver — the
  "one indirect draw per meshlet is expensive on Metal" reading is wrong on
  this runner too.

The conclusion that survives both facts is about structure, not about the
API: 256 compute passes plus 54 016 draws per frame is too much per-command
work for any backend; the virtualized runner only makes the culling half
6× worse. A real M1 run is still needed to say what the absolute numbers
are on hardware — and, in particular, whether the 262.9 ms becomes ~40 ms
there (in which case the batch may be a smaller win than it looks here, but
still the right shape).

## Protocol for a real M1 run

On an M1 (any macOS machine with a real GPU):

```sh
# the entry scene alone, three arms, three interleaved rounds
ORNIS_REQUIRE_GPU=1 ORNIS_FRAME_AB_SCENES=entry \
  cargo test --locked --release -p ornis-render-tests --test gpu frame_cull_ab:: -- \
  --include-ignored --nocapture --test-threads=1 | tee entry-m1.log
```

What to keep from the log, and paste into the issue:

1. the adapter's name/backend/type — the test's first lines print it; without
   it the number is unattributable;
2. the three `frame ab entry …: cpu … gbuffer …` lines (`whole`, `cull`,
   `meshlet`; `gbuffer_gpu` too when `TIMESTAMP_QUERY` is available);
3. the `frame ab entry … triangles:` lines (equal triangles, recorded 256
   vs 0) and the `frame ab entry … meshlets:` lines (0, and the same count
   in both meshlet arms) — the denominators of the two derived costs;
4. the machine (`sysctl -n machdep.cpu.brand_string`, macOS version).

Decision rule once the numbers exist:

* if the M1 shows the same shape (culling ≫ draws) — land the combined cull
  plus `vs_main_skinned_indirect`/`draw_at_once`, then re-measure; the path
  can be on by default where the multi-draw form wins, which is the shape
  the shared path already has.
* if the M1 shows the draws dominating — the shader entry alone is the fix
  and the default can follow it.
* if the M1 wins or ties with the whole arm — the default can stay opt-in
  with the entry scene as the regression arm, and the module doc of
  `entry.rs` gets the M1 numbers appended.

## How these numbers are read from CI

The `frame-ab` job's "Frame A/B numbers (notices)" step (`if: always()`)
republishes every `frame ab …` line as a check-run **annotation**, so the
numbers can be read with
`gh api repos/<owner>/<repo>/check-runs/<job>/annotations` without opening
the job's log — including from a sandbox where the log download fails, and on
runs that failed for an unrelated reason (one of the runs above died on the
`vertex` CPU-ratio gate, and its `entry` numbers were still readable). The
annotations are a convenience, not a workaround for a missing API: the same
lines are in the log.

## What must not be concluded yet

That the custom-entry path is a bad design, or that meshlets lose on Metal.
The comparison as measured is "one cull and one multipass draw per entry"
versus "one multi-draw for the whole scene"; the shared `dense`/`dag` scenes
in the same run show the multi-draw form costs a few ms on the same runner,
so the arm's loss is the per-entry structure, not cluster-level culling. The
measurement that decides is the batched form of the same arm, which is the
work above.

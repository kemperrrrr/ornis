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

Frame A/B `entry` scene, three arms, `ROUNDS = 6` rounds of `BLOCK_FRAMES =
10` frames each with the first `WARM_FRAMES = 2` as warm-up, so 48 measured
samples per arm, medians over them; the arms rotate through the round so
none keeps one position (with the rotation, each arm sits in each of the
three positions twice). `gbuffer` is submit → device idle, `cpu` is the
recording part, `shadows` is the shadow pass. All three arms stage the same
1 540 096 camera triangles and 256 entries, and the meshlet arms list the
same 54 016 meshlets on macOS (211 per entry) and 54 528 on lavapipe; they
do **not** rasterize the same triangles — see the two differences below.

| arm | macos-latest g-buffer | macos-latest cpu | macos-latest shadows | ubuntu-latest (llvmpipe) g-buffer |
|---|---|---|---|---|
| `whole` — entries drawn whole, no meshlet culling | 11.337 ms | 27.928 ms | 6.323 ms | 158.847 ms |
| `cull` — per-entry culling recorded, the entries then drawn whole | 268.380 ms | 54.646 ms | 11.601 ms | 198.332 ms |
| `meshlet` — culling and per-meshlet draws | 322.753 ms | 59.633 ms | 10.041 ms | 128.291 ms |

Run `53143348514`'s frame-ab jobs (`macos-latest`, `ubuntu-latest`), commit
`61dc8503`, both green. The arms' invariants are asserted in `assert_entry`
(`crates/render-tests/tests/gpu/frame_cull_ab/entry.rs`) — including the one
that makes the switch itself testable: the line `meshlets: listed N drawn M`
reads 0/0 for `whole`, 54 016 drawn **0** for `cull`, and 54 016/54 016 for
`meshlet` on macOS (54 528 on llvmpipe).

Two earlier runs of the same code put the same shape at smaller magnitudes
(`53034726980` at `43603bad`: macOS `whole` 7.408 / `cull` 150.677 /
`meshlet` 190.916 → culling 143.3 ms, net draws 40.2 ms; `53037346369` at
`405df64b`: 9.985 / 220.769 / 288.465 → 210.8 ms and 67.7 ms). The
**shares** agree across the three runs — 78/22, 76/24 and 82/18 — while the
absolute values move by up to ~1.8×, so what is stable is the proportion, not
the milliseconds: the runner is noisy, and the numbers here are quoted per
run with their ids rather than as "the" cost of the arm. The first two were
measured before the arms rotated through the round (with `cull` always in the
middle); the run in the table is the rotating one the scene does now.

Derived, macOS:

* **the per-entry culling** — `cull − whole` = **257.0 ms**, 1.00 ms per
  entry per frame. A `cull` frame records the culling (one compute pass per
  entry with its `set_bind_group`s and dispatch args, the per-object copy,
  the staging `write_buffer`s) and draws the entries whole, exactly as
  `whole` does, so the difference is the culling and nothing else. The
  shadow column moves by 3–5 ms across the arms, but it is a submit → idle
  measurement taken on a queue that still holds the neighbouring pass, so it
  is not additive with the g-buffer's difference and is quoted for
  completeness only;
* **the per-meshlet draws, net** — `meshlet − cull` = **54.4 ms** for
  54 016 (list rebind + `draw_indexed_indirect`) pairs ≈ **1.01 µs per
  meshlet**. This is a **net** figure: the `meshlet` arm rasterizes only the
  DAG cut while `cull` rasterizes every entry's full level-0 geometry, so
  the difference is the draws *minus* the rasterization they save. The
  draws' gross cost is the net plus those savings, and this arm alone cannot
  say how large they are (on llvmpipe the net is negative, which is the same
  effect with the sign the other way). The 256 per-entry bind groups are in
  it too — but so they are in `whole`/`cull`, which create one per entry on
  the classic skinned path, so they largely cancel;
* **the CPU part** — 27.9 → 54.6 ms for the culling (`+26.7 ms`,
  0.10 ms/entry), +5.0 ms more for the draws.

And on lavapipe (llvmpipe, a CPU rasterizer) in the same run:

* the per-entry culling is **39.5 ms** (`cull − whole`), 0.15 ms per entry —
  **6.5× cheaper** than on the paravirtual runner, which is where that
  runner's per-command marshalling shows;
* the meshlet arm is **30.6 ms faster** than `whole` (128.3 vs 158.8 ms):
  there the per-meshlet draws plus their culling cost less than rasterizing
  every sphere whole, so `meshlet − cull` is negative and per-draw cost
  cannot be read off it — the draws carry the meshlet store's win, not a
  cost.

The ordering is therefore backend-dependent in a way worth stating plainly:
on the paravirtual Metal runner the culling is 82 % of the path's 311.4 ms
extra and the net draws 18 %; on a CPU rasterizer the same structure *wins*.

An earlier version of this note quoted three runs of the arm **before** it
was fixed: the switch then skipped the entries' whole draw as well, so the
`cull` frame rasterized no entry geometry and `cull − whole` was not the
culling's cost (`cull` came out *cheaper* than `whole` on lavapipe for that
reason alone, and the shadow column differed by 6.7 ms for the same one).
Those runs (macOS 11.510/274.362/350.067, 13.226/348.136/402.769 and
7.158/143.817/208.525) are only kept here as the reason the arm was fixed;
their per-arm differences do not decompose anything.

## What that refutes and what it confirms

The note this one replaces ranked five hypotheses. The split settles some of
them and leaves one open (percentages of the 311.4 ms extra on macOS; the
three runs put the culling at 76-82 %):

| # | hypothesis | verdict |
|---|---|---|
| H1 | per-meshlet indirect draws dominate | **not the dominant term**: the net is 54.4 ms, 18 % of the extra. Not "refuted" outright — the gross cost is higher than the net by the rasterization the meshlet arm saves, and this arm does not separate them |
| H2 | the per-meshlet `set_bind_group` dominates | **not the dominant term**: it sits inside the same net 1.01 µs pair, while the `cull` arm rebinds nothing and still pays 257.0 ms |
| H3 | the per-entry culling dominates | **confirmed for the path as a whole**: 257.0 ms, 82 % of the extra. The arm does not apportion that between the 256 pass boundaries and the useful culling work (54 016 clusters, the staging writes, the per-object copies, the list groups), so 257.0 ms is the **upper bound** of what batching could win |
| H4 | `create_bind_group` per entry per frame | **not measured**: `whole` and `cull` create one per entry on the classic skinned path and `meshlet` one in `draw_entry_meshlets`, so the cost is in all three arms and cancels in every difference |
| H5 | the pose refresh | **excluded by design**: static palettes, one posed upload per entry; `posed_meshlet_uploads()` would have shown otherwise |

So the arm is not slow because it draws per meshlet; it is slow because it
**culls per entry**. The earlier reading of the same numbers ("one indirect
draw and bind group per meshlet/entry costs far more there than the whole
draw's multi-draw") was a guess the decomposition does not support: the
multi-draw form would win back ~40 ms of the 184, the culling batch ~143 ms.

That also reshapes the fix order:

1. **one cull over all entries**, not 256 culls (the batch's own
   `MeshletCull` over a culler that holds every entry's instances) — worth at
   most the 257.0 ms, since the arm bounds the whole culling path rather than
   its pass overhead alone;
2. **one multi-draw over the combined lists** instead of a draw per meshlet
   — worth the draws' gross cost, which this arm only bounds from below by
   the 54.4 ms net.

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
   passes per frame**, each with its own `set_bind_group`es: the 257.0 ms,
   jointly with the staging writes above.
3. `draw_entry_meshlets`: a new bind group per entry per frame
   (`device.create_bind_group`, the skinned layout with the palette slot and
   the per-object copy), then `MeshletDraws::draw` → with
   `force_each_draws` the `draw_each` branch
   (`crates/render/src/meshlet_cull/gpu/draw.rs`): per drawn meshlet, one
   `set_bind_group(1, …)` and one `draw_indexed_indirect`. 54 016 pairs:
   the net 54.4 ms.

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

* the per-entry culling is 6.5× more expensive on the paravirtual runner
  than on llvmpipe (1.00 vs 0.15 ms per entry), which is what per-command
  virtualization looks like: every dispatch, bind and encoder boundary is
  marshalled into the host;
* the per-meshlet draws net 1.01 µs each against a CPU rasterizer that
  cannot isolate them at all (there the same draws *save* 30.6 ms by
  replacing the whole-entry rasterization), so nothing suggests the runner
  charges a premium per draw — the "one indirect draw per meshlet is
  expensive on Metal" reading is wrong here too.

The conclusion that survives both facts is about structure, not about the
API: 256 compute passes plus 54 016 draws per frame is too much per-command
work for any backend; the virtualized runner multiplies the culling half by
6.5. A real M1 run is still needed to say what the absolute numbers are on
hardware — in particular, whether the 257.0 ms becomes ~40 ms there, which
would make the batch a smaller win than it looks here but still the right
shape.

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

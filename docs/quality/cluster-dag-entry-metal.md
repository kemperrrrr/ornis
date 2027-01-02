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
same 54 016 meshlets on macOS (211 per entry) and 54 528 on lavapipe. They
do **not** rasterize the same triangles: `whole` and `cull` draw every
entry's full level-0 geometry, `meshlet` only the DAG cut — see the two
differences below.

| arm | macos-latest g-buffer | macos-latest cpu | macos-latest shadows | ubuntu-latest (llvmpipe) g-buffer |
|---|---|---|---|---|
| `whole` — entries drawn whole, no meshlet culling | 10.097 ms | 23.246 ms | 6.099 ms | 313.541 ms |
| `cull` — per-entry culling recorded, the entries then drawn whole | 190.485 ms | 47.092 ms | 9.180 ms | 390.472 ms |
| `meshlet` — culling and per-meshlet draws | 269.137 ms | 51.049 ms | 9.290 ms | 193.659 ms |

Run `53147849274`'s frame-ab jobs (`macos-latest`, `ubuntu-latest`), commit
`1626b41f`, both green. The arms' invariants are asserted in `assert_entry`
(`crates/render-tests/tests/gpu/frame_cull_ab/entry.rs`) — including the one
that makes the switch itself testable: the line `meshlets: listed N drawn M`
reads 0/0 for `whole`, 54 016 drawn **0** for `cull`, and 54 016/54 016 for
`meshlet` on macOS (54 528 on llvmpipe).

Seven runs of this code, macOS g-buffer medians and the two differences they
imply (the share is the culling's part of `meshlet − whole`, i.e. of
`cull − whole` plus `meshlet − cull`):

| run | commit | `whole` / `cull` / `meshlet` | culling | net draws | culling share |
|---|---|---|---|---|---|
| `53034726980` | `43603bad` | 7.408 / 150.677 / 190.916 ms | 143.3 ms | 40.2 ms | 78.1 % |
| `53037346369` | `405df64b` | 9.985 / 220.769 / 288.465 ms | 210.8 ms | 67.7 ms | 75.7 % |
| `53143348514` | `61dc8503` | 11.337 / 268.380 / 322.753 ms | 257.0 ms | 54.4 ms | 82.5 % |
| `53147849274` | `1626b41f` | 10.097 / 190.485 / 269.137 ms | 180.4 ms | 78.7 ms | 69.6 % |
| `53272288654` | `ab40b027` | 8.933 / 165.706 / 232.729 ms | 156.8 ms | 67.0 ms | 70.1 % |
| `53275778858` | `2f94a196` | 10.487 / 190.273 / 279.701 ms | 179.8 ms | 89.4 ms | 66.8 % |
| `53302408723` | `0aac0877` | 10.929 / 255.476 / 300.997 ms | 244.5 ms | 45.5 ms | 84.3 % |

The spread is the honest part of this note: across these seven runs of the
same code the culling's magnitude moves by 1.8× (143.3–257.0 ms) and its
share by seventeen points (66.8–84.3 %), so no share is a constant and this
note does not quote one — the range is scoped to the rows above and it
widened with both the oldest and the newest run in it, so it is a sample of
the runner, not a property of the code.

What holds in **every** run is the ordering — on the paravirtual runner the
culling costs more than the net per-meshlet draws — and the llvmpipe side
(where the meshlet arm wins `whole` in all six: at `2f94a196` 142.7 against
163.4 ms, with the culling 55.1 ms). The first two runs also
predate the arms rotating through the round, which is one more reason to
quote them per run id rather than as "the" cost of an arm.

Derived, macOS:

* **the per-entry culling** — `cull − whole` = **180.4 ms**, 0.70 ms per
  entry per frame. A `cull` frame records the culling (one compute pass per
  entry with its `set_bind_group`s and dispatch args, the per-object copy,
  the staging `write_buffer`s) and draws the entries whole, exactly as
  `whole` does, so the difference is the culling and nothing else. The
  shadow column moves by ~3 ms across the arms, but it is a submit → idle
  measurement taken on a queue that still holds the neighbouring pass, so it
  is not additive with the g-buffer's difference and is quoted for
  completeness only;
* **the per-meshlet draws, net** — `meshlet − cull` = **78.7 ms** for
  54 016 (list rebind + `draw_indexed_indirect`) pairs ≈ **1.46 µs per
  meshlet**. This is a **net** figure: the `meshlet` arm rasterizes only the
  DAG cut while `cull` rasterizes every entry's full level-0 geometry, so
  the difference is the draws *minus* the rasterization they save. The
  draws' gross cost is the net plus those savings, and this arm alone cannot
  say how large they are (on llvmpipe the net is negative, which is the same
  effect with the sign the other way). The 256 per-entry bind groups are in
  it too — but so they are in `whole`/`cull`, which create one per entry on
  the classic skinned path, so they largely cancel;
* **the CPU part** — 23.2 → 47.1 ms for the culling (`+23.8 ms`,
  0.09 ms/entry), +4.0 ms more for the draws.

And on lavapipe (llvmpipe, a CPU rasterizer) in the same run:

* the per-entry culling is **76.9 ms** (`cull − whole`), 0.30 ms per entry —
  **2.3× cheaper** than on the paravirtual runner in this run (the ratio
  ranged 2.3–6.5× across the five), which is where that runner's per-command
  marshalling shows;
* the meshlet arm is **119.9 ms faster** than `whole` (193.7 vs 313.5 ms):
  there the per-meshlet draws plus their culling cost less than rasterizing
  every sphere whole, so `meshlet − cull` is negative and per-draw cost
  cannot be read off it — the draws carry the meshlet store's win, not a
  cost.

The ordering is therefore backend-dependent in a way worth stating plainly:
on the paravirtual Metal runner the culling is 69.6 % of the path's 259.0 ms
extra in this run (66.8–84.3 % across the seven) and the net draws the rest; on
a CPU rasterizer the same structure *wins*, by 120 ms here.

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
them and leaves one open (percentages of the 259.0 ms extra in the run of the
table; across the seven runs the culling is 66.8–84.3 % of it):

| # | hypothesis | verdict |
|---|---|---|
| H1 | per-meshlet indirect draws dominate | **not the dominant term**: the net is 78.7 ms, 30.4 % of the extra in this run (15.7–33.2 % across the seven). Not "refuted" outright — the gross cost is higher than the net by the rasterization the meshlet arm saves, and this arm does not separate them |
| H2 | the per-meshlet `set_bind_group` dominates | **not the dominant term**: it sits inside the same net 1.46 µs pair, while the `cull` arm rebinds nothing and still pays 180.4 ms |
| H3 | the per-entry culling dominates | **confirmed for the path as a whole**: 180.4 ms, 69.6 % of the extra in this run (66.8–84.3 % across the seven). The arm does not apportion that between the 256 pass boundaries and the useful culling work (54 016 clusters, the staging writes, the per-object copies, the list groups), so 180.4 ms is the **upper bound** of what batching could win |
| H4 | `create_bind_group` per entry per frame | **not measured**: `whole` and `cull` create one per entry on the classic skinned path and `meshlet` one in `draw_entry_meshlets`, so the cost is in all three arms and cancels in every difference |
| H5 | the pose refresh | **excluded by design**: static palettes, one posed upload per entry; `posed_meshlet_uploads()` would have shown otherwise |

So the arm is not slow because it draws per meshlet; it is slow because it
**culls per entry**. The earlier reading of the same numbers ("one indirect
draw and bind group per meshlet/entry costs far more there than the whole
draw's multi-draw") was a guess the decomposition does not support: the
multi-draw form would win back ~79 ms of the 259, the culling batch ~180 ms.

That also reshapes the fix order:

1. **one cull over all entries**, not 256 culls (the batch's own
   `MeshletCull` over a culler that holds every entry's instances) — worth at
   most the 180.4 ms, since the arm bounds the whole culling path rather than
   its pass overhead alone;
2. **one multi-draw over the combined lists** instead of a draw per meshlet
   — worth the draws' gross cost, which this arm only bounds from **below**
   by the 78.7 ms net (the net is the gross minus the rasterization the cut
   saves).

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
   passes per frame**, each with its own `set_bind_group`es: the 180.4 ms,
   jointly with the staging writes above.
3. `draw_entry_meshlets`: a new bind group per entry per frame
   (`device.create_bind_group`, the skinned layout with the palette slot and
   the per-object copy), then `MeshletDraws::draw` → with
   `force_each_draws` the `draw_each` branch
   (`crates/render/src/meshlet_cull/gpu/draw.rs`): per drawn meshlet, one
   `set_bind_group(1, …)` and one `draw_indexed_indirect`. 54 016 pairs:
   the net 78.7 ms.

What the `whole` arm pays is *not* one multi-draw for the scene: it is the
shared batch's own multi-draw plus **one whole draw per entry** (256 of them,
the classic skinned pipeline, `gbuffer.rs`'s `SkinnedDraw::Gpu` branch) — and
that is what the 10 ms shows, a per-entry draw being cheap on its own. The
shared batch's path is the cheap shape: one cull and one multi-draw over a
compact instance list; `dense` and `dag` in the same run show what that costs
on the same runner (a few ms), which is the shape the entry path should
converge to.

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

* the per-entry culling is 2.3× more expensive on the paravirtual runner
  than on llvmpipe in this run (0.70 vs 0.30 ms per entry; 2.3–6.5× across
  the seven), which is what per-command virtualization looks like: every
  dispatch, bind and encoder boundary is marshalled into the host;
* the per-meshlet draws net 1.46 µs each against a CPU rasterizer that
  cannot isolate them at all (there the same draws *save* 119.9 ms by
  replacing the whole-entry rasterization), so nothing suggests the runner
  charges a premium per draw — the "one indirect draw per meshlet is
  expensive on Metal" reading is wrong here too.

The conclusion that survives both facts is about structure, not about the
API: 256 compute passes plus 54 016 draws per frame is too much per-command
work for any backend; the virtualized runner multiplies the culling half by
2.3–6.5. A real M1 run is still needed to say what the absolute numbers are
on hardware — in particular, whether the 180 ms becomes ~40 ms there, which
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
What the arms measured is **256 per-entry culls plus 256 per-entry whole
draws** (`whole`/`cull`) against **the same 256 culls plus per-meshlet draws
over the cut** (`meshlet`) — not "multi-draw versus per-meshlet draws", since
no arm here draws the entries with one multi-draw. The shared batch's path,
which does exactly that, is what the `dense`/`dag` scenes in the same run
measure (a few ms on the same runner), and that path is the one the entry
side should converge to. The measurement that decides is the batched form of
the same arm, which is the work above.

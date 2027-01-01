# Visibility buffer with a compute software rasterizer (#385)

This is a **design note**, not an implemented feature: no renderer code was
changed for it. It fixes the shape of the next step of #385 — a visibility
buffer filled by a compute rasterizer for the micro triangles (1–2 px) the
hardware rasterizer loses to its 2×2 pixel quads — against what the
repository already has, and lists the pieces in the order they must land.

## Why the hardware path plateaus

The g-buffer today draws the kept triangles of a cluster through
`ornis-gpu-gbuffer`'s stream entry (`crates/gpu-gbuffer/src/stream.rs`,
`vs_main_stream`) or the indirect entry, i.e. by the **hardware
rasterizer**. Every covered pixel starts a 2×2 quad: a triangle smaller than
a pixel still occupies four shading lanes, and a triangle that covers one
pixel centre still shades a quad that mostly misses. At the sizes the DAG's
cut settles on for a distant or finely tessellated mesh (the `dag_fine`
frame A/B scene draws clusters whose projected triangles are a pixel or
less) the quad waste dominates: fragment work grows with the *quad* area,
not with the covered area, while the vertex path already pulls and shades
every corner anyway.

A compute rasterizer writes one visibility record per pixel from the
triangle side, so a triangle pays only for the pixels it covers (usually
one). The cost model of the two paths is in the last section.

## What is already there

The input a compute rasterizer needs is produced by the meshlet culling's
triangle stream (`crates/gpu-meshlet-cull/src/stream.rs`,
`cs_main_meshlet_triangles`): one invocation per triangle slot of a kept
pair, projecting the corners exactly as the g-buffer's vertex stage does,
dropping degenerate, off-screen, back-facing and pixel-less triangles
(`ornis-gpu-triangle-cull`'s tests), and appending the kept ones as
`pair · PAIR_VERTICES + corner` to one index stream.

The screen-space arithmetic is there too, in
`crates/gpu-triangle-cull/src/lib.rs`: `to_pixel` (clip → pixel, the
perspective divide), `facing_margin` (signed screen area in pixels², with
the rounding slack), `guard_band`, `nearest_w`. A rasterizer's bounding box,
edge functions and fill rule are a few dozen lines over those.

So the rasterizer's job is: **replace the append with a fill**. Instead of
writing three indices, an invocation walks its triangle's pixel bounding box,
tests each pixel centre against the three edges with a top-left fill rule,
interpolates the depth, and leaves a visibility record.

## Buffer layout

WGSL atomics are 32-bit (`atomic<u32>` / `atomic<i32>`): the 64-bit packed
"depth in the high bits, triangle id in the low bits, one `atomicMax`"
record Nanite uses **cannot be expressed**. The honest layout is two
buffers, written by two passes:

| buffer | element | purpose |
|---|---|---|
| depth | `array<atomic<u32>>`, `width · height` | packed depth, monotonically ordered (below) |
| visibility | `array<u32>`, `width · height` | `object`/`triangle` record, written by the second pass |
| bbox/args | a small uniform + the stream's draw record | dispatch sizing |

Packing: the depth the pass compares is the clip `z/w` under the frame's
convention (reverse-Z is the renderer's default for the large-world depth —
`large_world.depth.is_reverse()`). Either way it is packed into a `u32`
whose order matches the frame's: `(clamp(depth, 0.0, 1.0) * 4294967040.0)
as u32` for reverse-Z, the complement (or `atomicMin`) otherwise. The
multiplier is the largest `f32` below 2^32, not `2^32 - 1`: `4294967295.0` is
not representable and rounds *up* to 2^32, so `depth == 1.0` would leave the
`u32` range — where Rust's `as` saturates but the `fptoui` this lowers to is
poison (undefined behaviour), and clamping the input does not help because
the product, not the input, is what overflows. The float → `u32`
conversion lowers today (`fptoui`, `crates/llvm2gpu/src/lower/casts.rs`);
an exact `f32` → `u32` *bit* cast does not — `bitcast_float` is the
`u32` → `f32` direction and `bitcast_sint`/`bitcast_uint` stay inside the
integers (`crates/llvm2gpu/src/lower/expr.rs`) — so either the first
version quantizes linearly (a fixed step of `2⁻³²` of the depth range, the
same value in both passes, which is what the id pass compares against) or
the bit cast is added to the lowerer with a test. Quantizing is cheaper
and honest; it does cost the f32 bit pattern's non-uniform spacing, which
matters only where the depth range is compressed (a very small far/near
ratio).

Passes:

1. **Depth.** One invocation per kept triangle (the stream's own dispatch
   shape, one workgroup row per pair, `WORKGROUP` triangle slots): for each
   pixel centre in the bounding box grown by one pixel, compute the three
   edge functions with the top-left rule, and on coverage interpolate the
   depth and `atomicMax` it into `depth[pixel]`.
2. **Id.** A second dispatch over the same triangles, after the depth pass
   has completed in the same compute pass chain (a separate dispatch is
   enough; no barrier is needed between dispatches of one encoder):
   recompute the coverage, and where `depth[pixel]` still equals the
   triangle's own packed depth, store the record into `visibility[pixel]`.
3. **Resolve.** One invocation per pixel: read the record, recompute the
   barycentrics from the triangle's screen coordinates (the edge functions
   are affine in screen space, so this is exact — no interpolants are
   stored), pull the attributes the g-buffer needs (world position, normal,
   uv, material) and write the g-buffer lanes, or write a deferred-material
   record.

Step 2's equality test is where the two-pass scheme's honesty must be
stated: two coplanar triangles at the same packed depth can both pass, and
the winner is then whichever stored last — **not deterministic** between
runs. Nanite hides that inside the 64-bit id tie-break. Options, in order of
cost: (a) document it and keep tests on non-coplanar geometry; (b) add a
second `atomicMax` on a word keyed by depth (a 32-bit `depth` and a 32-bit
id in *two* buffers cannot be atomic together, so this only narrows the
window); (c) move to the hardware depth test for the depth pass and keep
only the id pass in compute (loses the point of the exercise for
sub-pixel triangles). The first version should pick (a) and make the gate
scene avoid coplanar overlap.

## Depth for later passes

The lighting and composite passes read a **depth texture** attachment
written by the hardware pass. A compute pass cannot write a depth
attachment, so switching the g-buffer to a visibility buffer moves the
depth into a storage texture (`r32float` or `r32uint`) that the resolve
pass fills, and every later pass that samples the depth switches to it —
or the resolve pass draws a fullscreen triangle into the existing depth
attachment with depth writes, which keeps the sampling code and pays one
fullscreen pass. The fullscreen resolve is the smaller first step and is
what the design below assumes.

## Work the DSL needs

| piece | where | note |
|---|---|---|
| `storage_atomic_max_u32` | `crates/gpu-shader/src/abi.rs` + `crates/llvm2gpu/src/lower/calls.rs` + `crates/wasm2gpu` (`Imp::*`, `ops/compute.rs`, `ty/sigs.rs`) | mirrors `storage_atomic_add_u32`; needs a naga `atomicMax` emission and a unit test on both emitters |
| `f32` → `u32` bit cast | absent (`bitcast_float` is `u32` → `f32`) | only needed for exact bit packing; the `fptoui` scaling above avoids it |
| pixel loop over a bounding box | new kernel code | loops with a dynamic trip count are already used by the walk (`crates/gpu-cluster-lod/src/walk.rs`) |

Adding an intrinsic is a `crates/llvm2gpu` change with tests, per
`AGENTS.md`, not a hand-written WGSL addition.

## Where it plugs in

* Kernel: a new entry beside `cs_main_meshlet_triangles` in
  `crates/gpu-meshlet-cull/src/stream.rs` (or a new `visbuffer` module in the
  same crate: it needs the same bindings — pairs, topology, vertex rows,
  compute's uniforms), plus the resolve entry.
* Artifacts: `cargo xtask build-shaders --package ornis-gpu-meshlet-cull
  --entry cs_main_visbuffer --artifact …` — the generated WGSL is
  checked in and `cargo xtask quality --ci` fails if it drifts, so the
  artifact must be produced by a machine with a toolchain, not edited by
  hand.
* Host: `crates/render/src/renderer/meshlet_draw/stream.rs` gains the
  pipeline(s) and the per-frame dispatch after the triangle pass; the
  g-buffer pass (`crates/render/src/renderer/gbuffer.rs`) records the resolve
  instead of `draw_indexed_indirect` when the visibility path is armed.
* Switch: opt-in beside `set_meshlet_culling` (a `set_visibility_buffer`
  sibling), off by default until it wins a frame A/B arm.

## Gates

1. **Pixel parity against the hardware path** on the existing `dense` and
   `dag` scenes: same image within the same tolerance the other
   rasterizer-facing parity tests use (edges only, silhouette and interior
   identical). Depth must match closely enough that no later pass differs.
2. **Micro-triangle A/B**: a new frame A/B arm (`visbuffer`) on a scene whose
   triangles are 1–2 px (the `dag_fine` camera, or a mesh whose cut is
   forced fine), reported, not gated — like the existing `entry` scene.
3. **No-op cost**: with the arm off, the frame is byte-identical to today
   (the parity tests of the existing path already pin that).

## Cost model, to be measured not assumed

Per triangle of the cut, with `A` its projected area in pixels, `Q` the quad
area hardware shades (`4 · ceil` of the covered 2×2 quads), and `px` the
pixels it covers:

* hardware: vertex work per corner + fragment work per shaded lane + quad
  waste; at `A ≪ 1` one triangle still shades ≥ 1 quad (4 lanes).
* compute: one invocation, `ceil(A)` pixel tests plus the bounding box's
  empty tests; at `A ≈ 1` about one atomic and one edge-test set.

The crossover is one to a few pixels: below it compute wins, above it the
hardware's parallel setup and hierarchical depth win. A visibility buffer
draws the whole g-buffer through it, so a mixed scene pays compute's
per-pixel cost on big triangles too — the honest first target is therefore
**not** "replace the g-buffer" but "route the sub-pixel triangles to the
compute raster while the hardware keeps the rest", which needs a screen
area split in the culling (the pixel test in
`crates/gpu-meshlet-cull/src/geometry.rs` already computes the screen
rectangle). That split is the part worth designing before writing the
kernel: it is the difference between a win and a wash.

## Risks

* No hierarchical/early depth in a compute raster: with heavy overdraw the
  atomic traffic can cost more than the quads it saves (mitigation: sort
  pairs front to back, or a coarse 8×8 max-depth pre-pass).
* Two-pass id write doubles the edge setup (mitigation: store the barycentric
  weights in the record and skip the recompute in the resolve).
* The depth hand-off to later passes is real integration work (above).
* No MSAA: the path must stay off for multisampled targets, as the pixel
  test already is (`meshlet_screen` returns `None` at `sample_count > 1`).

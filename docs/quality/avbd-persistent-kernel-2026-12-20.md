# AVBD persistent kernel: design assessment (issue #296)

> **Status:** design only — no kernel in this change.
> **Date:** 2026-12-20 · **Base:** `origin/master` `f3859d43`.
> **Inputs:** the perf re-probe on #296 (master `97222d79`, M1/Metal),
> #434 (pre-loop benchmark), #476 (device-resident loop), #479 (one pass per
> iteration), #482 (contact-stamp unrolling), #488 (merged scene dual).

## 1. Recommendation

- A persistent kernel is **implementable and sound only as a single-workgroup
  kernel, i.e. for `n <= 64`**, using workgroup barriers.
- Its ceiling is the **dispatch/pass floor**: ~1.1–1.7 ms of a 6–10 ms step at
  33 bodies (best measured step after #479: 6.5 ms). Best case ≈ 5 ms
  (−25 %), realistic −15…−20 %. It does not move the CPU/GPU crossover: the
  CPU does the same 33-body step in 0.41–0.57 ms.
- The multi-workgroup variant — the only one that applies where the GPU is
  competitive (`n >= 65`) — needs a **software grid barrier**, which
  **WGSL/wgpu cannot express soundly today**: no residency guarantee, no
  forward-progress guarantee, no device-scope memory fence. It must not be
  built.
- **Verdict: do not implement the persistent kernel now.** Keep the dispatch
  chain and spend the effort on the remaining cheap dispatch-chain wins and on
  per-pass kernel cost (contact assembly), which help every `n`. Revisit only
  if wgpu exposes a device-scope barrier or cooperative launch, or if a
  re-measurement shows the pass floor is a much larger share than measured.

## 2. Problem statement

The rung-3 AVBD device path is correct and opt-in: all colours, both dual
domains and all `ITERS` iterations run in one submission with one pose
readback per step, 0/605 fallbacks, and 180-step parity drift within the
committed limits (0.05 m position, 0.02 quaternion). It is still not
competitive with the CPU solver.

At 33 bodies the step is 6–10 ms (median ~9, best ~6) against a CPU step of
0.41–0.57 ms, and 86–89 % of the wall time is submit+wait. The step is ~30
serialized dispatches of tiny kernels, each dispatch covering a single
workgroup at this size. The question of this document: can a *persistent
kernel* — one dispatch for the whole step, with barriers instead of dispatch
boundaries — remove that cost, and what is the honest ceiling?

## 3. Measured baseline

All numbers below come from the #296 probe on M1/Metal unless marked
otherwise. The machine is shared, so run-to-run noise is ±40 %; structural
facts (dispatch counts, workgroup counts, profile split) are relied on more
than sub-ms deltas.

Scene: 4×8 box stack, 33 bodies, greedy chromatic number C = 2, 64 directed
pair records, 0 joints.

| quantity | value |
|---|---|
| compute dispatches per step | 30 = 10 iterations × (2 primal + 1 scene dual) |
| compute passes per step | 10 (one per iteration, #479) |
| submissions per step | 1 (#476) |
| workgroups per dispatch | 1 (`ceil(33/64)`; dual `max(64, 0)/64`) |
| engine step | 6–10 ms (median ~9, best ~6) |
| CPU step | 0.41–0.57 ms |
| submit+wait | 86–89 % |
| host staging | 10–13 % (0.7–0.9 ms) |
| readback + apply | ~1 % |
| awake bodies | 7–11 of 33 (forcing all 33 through the gate shows no resolvable change) |
| scaling 33 → 65 → 129 bodies | ~9 → 11 → 15 ms, ~0.05 ms/body marginal |

Rough 33-body budget from the probe (sums into the measured step):

| component | ms |
|---|---|
| pass/encoder floor | 1.1–1.7 |
| inertial + dense LDL | 0.5–1.5 |
| contact row assembly | 2.2 |
| dual | 1.0–1.5 |
| submission/readback | ~1 |
| staging | 0.4–0.9 |

Cross-check for the pass floor: #479 merged 30 passes into 10 and measured a
paired median 7.509 → 6.498 ms (−13.5 %, 20 pass boundaries removed ≈ 0.05 ms
each). The 29 remaining dispatch boundaries are cheaper than pass boundaries
but of the same order, so ~1.1–1.7 ms for the whole dispatch chain is
consistent.

Structural facts that scope the options:

- `MULTI_WORKGROUP = 64` and one invocation per body
  (`crates/gpu-avbd/src/lib.rs:274`), so at 33 bodies every primal dispatch is
  exactly one workgroup of 64 lanes.
- The scene dual covers `max(pairs, joints)` lanes
  (`crates/physics/src/gpu/avbd/multi_dual.rs:44`), also one workgroup here.
- One workgroup occupies one GPU core. On an 8-core M1 the whole solver at
  `n <= 64` therefore uses one core, whether it is 30 dispatches or one
  persistent dispatch. A persistent kernel does not change the parallelism
  ceiling at `n <= 64`.

## 4. What a persistent kernel changes, and what it does not

Removed:

- the 29 dispatch boundaries (and the pipeline/storage barriers wgpu-core
  emits between them) per step;
- per-dispatch encoding, bind-group switches and uniform writes;
- the per-colour duplicate body reads: today `ITERS · C · n` primal
  invocations run (660 at 33 bodies: 10 iterations × 2 colours × 33) while
  only `1/C` of them are solve-enabled
  (`crates/physics/src/gpu/avbd/multi_colors.rs`, `encode_color_iterations`).
  A persistent kernel with one systems array and a per-body colour index
  would read each body once per iteration. The disabled invocations are cheap
  early-outs, though, so this saves little.

Not removed:

- the kernel work itself (contact assembly, dense LDL, dual);
- the one submission + device wait (submit+wait is the *GPU execution*, not
  API overhead);
- staging (0.4–0.9 ms) and readback (~1 %);
- the single-workgroup parallelism limit at `n <= 64`.

So the ceiling of the sound variant is the pass floor: 6.5 ms − (1.1…1.7) ms
≈ **4.8–5.4 ms**, before paying for the barriers. Call it ~5–5.5 ms, i.e.
**−15…−25 %**, still ~10× slower than the CPU at 33 bodies.

## 5. Options

### 5.1 Option A: single-workgroup persistent kernel (`n <= 64`) with workgroup barriers

**Shape.** One entry `cs_main_persistent`, `threads(64)`, one workgroup:

```text
lane = global_invocation_lane()          // 0..63
for iter in 0..ITERS {                   // both bounds are uniform fields
    for colour in 0..colours {
        if lane < n && body_colour[lane] == colour {
            solve body lane              // today's cs_main_multi body
        }
        storageBarrier()                 // replaces the dispatch boundary
    }
    for i = lane; i < pairs;  i += 64 { contact dual }
    for i = lane; i < joints; i += 64 { joint dual }
    storageBarrier()                     // dual state visible to next iter
}
```

Under the hood it is the current `cs_main_multi` body plus the scene-dual
lane loops, wrapped in a uniform loop.

**Required changes.**

1. **Toolchain (small).** `workgroup_barrier` exists in the DSL
   (`crates/gpu-shader/src/workgroup.rs:90`) and is lowered with a uniformity
   check (`crates/llvm2gpu/src/lower/stage_out.rs:34`). `storage_barrier` is
   *not* exported by `gpu-shader` and is *not* lowered: `is_barrier` knows the
   name (`crates/llvm2gpu/src/lower/stage.rs:258`) but `call_void` handles only
   `workgroup_barrier`. The kernel needs `storageBarrier` for storage-buffer
   visibility; `workgroupBarrier` only fences workgroup memory. Lowering it is
   a branch emitting `naga::Barrier::STORAGE`, plus the DSL export.
2. **Uniformity (medium, enforced at translation).** `cs_main_multi`
   early-returns when `index >= count` (`crates/gpu-avbd/src/lib.rs:3308`);
   a return before a barrier is divergent control flow and llvm2gpu rejects
   it. The kernel must guard *work*, never the barrier, and the iteration /
   colour bounds must come from uniform fields. The translator already has
   tests for barriers in uniform loops and rejections of divergent ones
   (`crates/llvm2gpu/tests/llvm_e2e.rs`, `barrier_in_a_uniform_loop_is_allowed`
   and neighbours).
3. **ABI (medium).** Today each colour is its own bind group over a buffer
   range (`ColorSlots`, `crates/physics/src/gpu/avbd.rs:1537`), and a dispatch
   can switch bind groups. One persistent dispatch cannot. Minimal variant:
   bind the full systems/rows buffers once and pass per-colour base offsets
   (a uniform array of at most 64 entries). Cleaner long-term variant: one
   systems array with a per-body colour index and a global CSR row list, which
   also removes the `C · n` duplicate staging.
4. **Dual lane loops.** `pairs` can exceed 64 even at `n <= 64` in a dense
   pile, so the dual must loop per lane instead of mapping one lane per pair.

**Correctness.**

- A workgroup barrier is a hardware primitive that guarantees every
  invocation of the workgroup reaches it together; all invocations of one
  workgroup are co-resident by definition. There is no forward-progress
  problem in Option A.
- Memory model: within a workgroup, `storageBarrier()` orders storage
  reads/writes; `workgroupBarrier()` alone orders only workgroup memory. Both
  are workgroup-scoped, which is exactly the scope of the kernel.
- The only real hazard is uniformity, and it is a compile-time check in this
  toolchain, not a runtime hope.
- Parity is gated by the existing device suite and the 180-step bench drift.

**Expected gain.** Pass floor only: −15…−25 % at 33 bodies, less as `n` grows
(the floor is fixed, the kernel work grows). At `n <= 64` the GPU path is
10–25× slower than the CPU, so this does not create a useful path.

**Effort / risk.** Medium–large / low correctness risk, high payoff
uncertainty.

### 5.2 Option B: multi-workgroup persistent kernel with a software grid barrier (`n > 64`)

This is the only variant that could matter where the GPU wins, and it requires
all of the following:

1. **All workgroups resident.** The grid must cover both phases:
   `max(ceil(n/64), ceil(max(pairs, joints)/64))` — a handful (2–4) at
   65–129 bodies. On M1 that is almost certainly resident (8 cores, each able
   to host many 64-thread workgroups), but:
   - wgpu exposes no occupancy query, and occupancy depends on registers,
     shared memory and the driver's scheduler;
   - WGSL guarantees progress within a workgroup, not across workgroups;
     a conformant implementation may run workgroups one at a time;
   - a non-resident workgroup spins forever: GPU hang, device lost, possibly
     a system-level watchdog kill. This cannot be made fail-safe from inside
     the kernel; a "give up after N spins" path still leaves the other
     workgroups' writes unusable and the whole dispatch must be discarded.
2. **A device-scope fence.** WGSL synchronizes invocations through barriers
   (workgroup scope) and dispatch/pass boundaries (device scope). Storage
   atomics are indivisible, but they do not order surrounding non-atomic
   accesses, and WGSL has no acquire/release annotations. A barrier built from
   `atomicAdd`/`atomicLoad` therefore does not establish that workgroup A's
   pose/row/dual writes are visible to workgroup B. Making all shared state
   atomic is prohibitive and changes the whole ABI.
3. **A platform primitive.** Metal has no cross-threadgroup barrier in a
   dispatch (`threadgroup_barrier` is workgroup-scoped), Vulkan has no
   portable grid sync, and WebGPU exposes none. wgpu cannot offer one
   portably.

**Conclusion: reject.** Option B is unsound in WGSL today and unsafe in
practice (hang risk), for a fixed saving of the same ~1–1.7 ms that shrinks
relatively as `n` grows.

### 5.3 Option C: keep the dispatch chain

Already captured: one pass per iteration (#479, −13.5 %), contact-stamp
unrolling (#482, −9…−11 % on the primal batch), merged contact+joint dual
(#488, small). Remaining from the probe's ranked list:

| item | expected | effort |
|---|---|---|
| staging cache (systems/scene immutable prefix) | ~5 % | S–M |
| `MULTI_WORKGROUP` 64 → 32 | 0–5 % | S |
| contact assembly optimisation (unroll, hoist) | ~15–25 % if contact cost halves | M |

These help every `n`, need no new synchronization semantics, and the contact
work is the only item that can actually move the crossover. Colour
compaction, Jacobi and better colouring are deferred (expected ≈ 0 at
`C = 2`, or high risk).

## 6. Comparison

| option | `n` scope | sound in WGSL? | expected at 33 bodies | effort | risk | verdict |
|---|---|---|---|---|---|---|
| A: one workgroup, barriers | ≤ 64 | yes | −15…−25 % (~5–5.5 ms) | M–L | low correctness, low payoff | not now |
| B: grid barrier | > 64 | **no** | ~−10 % at 129 if it worked | XL | hang / device loss | reject |
| C: dispatch chain | any | yes | remaining ~5–10 % + contact work | S–M | low | keep |

## 7. What must be proven first

For any future green light:

1. **Residency** (B only): a platform guarantee that all workgroups of a grid
   are co-resident. Not provable through wgpu today → B is closed.
2. **Barrier safety** (A): `storageBarrier` available in the DSL and lowered,
   and the kernel translates with barriers in uniform control flow only.
   llvm2gpu already enforces the latter.
3. **Parity**: existing device parity suite plus 180-step drift within
   0.05 m / 0.02 quaternion, 0 fallbacks.
4. **Gain above noise**: paired A/B median, given ±40 % run-to-run noise;
   a ≥ 10–15 % step reduction at 33 bodies and no regression at 129.

## 8. Staged milestones (only if green-lit)

| milestone | work | exit criterion |
|---|---|---|
| **M0** | expose `storage_barrier` in `gpu-shader`, lower it in llvm2gpu, add a translation test for a barrier in a uniform loop shaped like the kernel | translation test green; no production change |
| **M1** | single-workgroup persistent primal-only kernel behind a bench-only flag; keep the dispatch chain as default | device parity suite green; paired A/B median ≥ 10 % better at 33 bodies, else stop |
| **M2** | fuse all colours + the scene dual into the same workgroup loop (the full fold the dispatch chain cannot do without grid sync) | parity incl. dual state; A/B ≥ 15 %, else stop |
| **M3** | repeat the A/B on Linux/lavapipe, decide go/no-go | no regression on either backend |
| **M4** | multi-workgroup variant | **blocked** until a device-scope barrier and a residency guarantee exist in wgpu |

The first milestone if implementation is ever green-lit is **M0**
(toolchain proof), then **M1** (primal-only persistent kernel with a paired
A/B gate).

## 9. Stop criteria

- Stop M1/M2 if the pass floor turns out to be < 10 % of the step (gain
  < ~0.7 ms) or parity drifts beyond the committed limits.
- Never ship the grid-barrier variant without a wgpu-exposed device-scope
  barrier *and* a residency guarantee. A spin lock with a timeout is not
  acceptable: it can lose the device for the whole process.
- If the only target is `n <= 64`, remember the GPU is 10–25× slower than the
  CPU there; a persistent kernel does not change that.

## 10. Assumptions

- Scene and numbers are the canonical 4×8 settled stack on M1/Metal from the
  #296 probe; no Linux numbers were re-measured for this document.
- `n <= 64` scope follows from `MULTI_WORKGROUP = 64` and one invocation per
  body; a single workgroup could cover more bodies with per-lane loops, but
  that serializes the work of several cores onto one and is not considered.
- C = 2 and ≤ 64 colours for the stack; the colour cap is a separate accepted
  limit.
- The design targets the current rung-3 kernel (`cs_main_multi` +
  `cs_main_scene_dual`); rung-1/rung-2 reference kernels are not in scope.

## Appendix A: relevant code

| path | role |
|---|---|
| `crates/gpu-avbd/src/lib.rs:3296` | `cs_main_multi` primal kernel |
| `crates/gpu-avbd/src/lib.rs:3222` | `cs_main_scene_dual` dual kernel |
| `crates/gpu-avbd/src/lib.rs:274` | `MULTI_WORKGROUP = 64` |
| `crates/gpu-shader/src/workgroup.rs` | workgroup memory, atomics, `workgroup_barrier` |
| `crates/llvm2gpu/src/lower/stage_out.rs` | barrier lowering + uniformity rejection |
| `crates/llvm2gpu/src/lower/stage.rs` | `is_barrier` (knows `storage_barrier`) |
| `crates/physics/src/gpu/avbd/multi_colors.rs` | fused colour iteration encoding |
| `crates/physics/src/gpu/avbd/multi_dual.rs` | scene-dual dispatch and readback |
| `crates/physics/src/gpu/avbd.rs:1537` | `ColorSlots` (per-colour bind groups) |
| `crates/physics/src/gpu/avbd.rs:1776` | `multi_workgroups` = `ceil(n/64)` |

## Appendix B: why a grid barrier cannot be trusted in WGSL

- **Scope of fences.** `workgroupBarrier()` orders workgroup memory;
  `storageBarrier()` orders storage memory, both *within* a workgroup. No
  device-scope fence is exposed.
- **Atomics.** An atomic read-modify-write is indivisible, but WGSL gives no
  acquire/release semantics tying it to non-atomic accesses. A spin barrier
  made of atomics orders the counter, not the data.
- **Forward progress.** Nothing requires two workgroups of one dispatch to be
  scheduled at the same time. Residency is hardware/driver behaviour, not a
  contract.
- **Failure mode.** A wrong guess fails either as a hung device or as a
  silent data race between workgroups — the two worst failure modes for a
  library.

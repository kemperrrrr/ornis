//! E2E for the LLVM IR spike: embedded IR, a real rustc build, and GPU parity.
use ornis_llvm2gpu::{translate, translate_with_meta, translate_with_types};
use std::path::PathBuf;
use std::process::Command;

const UNIFORM_FIELD_IR: &str = r#"
declare float @uniform_field_f32(i32 noundef, i32 noundef, i32 noundef, i32 noundef)
declare i32 @uniform_field_u32(i32 noundef, i32 noundef, i32 noundef, i32 noundef)
declare void @storage_write_f32(i32 noundef, i32 noundef, i32 noundef, float noundef)
declare void @storage_write_u32(i32 noundef, i32 noundef, i32 noundef, i32 noundef)
define dso_local void @cs_main(i32 noundef %id) unnamed_addr #1 {
start:
  %f = call float @uniform_field_f32(i32 0, i32 0, i32 0, i32 1)
  %u = call i32 @uniform_field_u32(i32 0, i32 0, i32 0, i32 2)
  call void @storage_write_f32(i32 0, i32 2, i32 %id, float %f)
  call void @storage_write_u32(i32 0, i32 3, i32 %id, i32 %u)
  ret void
}
"#;

const SCALAR_IR: &str = r#"
; ModuleID = 'toy'
source_filename = "toy"
target triple = "wasm32-unknown-unknown"
define dso_local noundef float @cs_main(i32 noundef %id) unnamed_addr #1 {
start:
  %_4 = uitofp i32 %id to float
  %_3 = fmul float %_4, 2.000000e+00
  %x = fadd float %_3, 1.000000e+00
  %_8 = fmul float %x, %x
  %x2 = fadd float %_8, 1.000000e+00
  %c = fcmp olt float %x2, 1.000000e+01
  %y = select i1 %c, float %x2, float 0.000000e+00
  %out = fadd float %y, %x2
  ret float %out
}
"#;

#[test]
fn loop_value_used_after_exit_and_umin_lower() {
    let ir = r#"
declare i32 @llvm.umin.i32(i32, i32)
define dso_local float @cs_main(i32 %id) {
start:
  br label %header
header:
  %i = phi i32 [ 0, %start ], [ %next, %latch ]
  %next = add i32 %i, 1
  %done = icmp ugt i32 %next, %id
  br i1 %done, label %exit, label %latch
latch:
  br label %header
exit:
  %capped = call i32 @llvm.umin.i32(i32 %next, i32 4)
  %flag = icmp ult i32 %id, 2
  %wide = zext i1 %flag to i32
  %as_float = uitofp nneg i32 %wide to float
  %scaled = fmul float %as_float, 0x3FB99999A0000000
  %mixed = fadd float %scaled, %as_float
  %from_cap = uitofp i32 %capped to float
  %out = fadd float %mixed, %from_cap
  ret float %out
}
"#;
    let translated = translate(ir).expect("loop live-out lowers");
    assert!(translated.wgsl.contains("min("), "{}", translated.wgsl);
    assert!(translated.wgsl.contains("select("), "{}", translated.wgsl);
}

#[test]
fn fragment_position_is_a_builtin() {
    let ir = r#"
declare float @fragment_position_lane(i32)
declare void @fragment_store_f32x4(float, float, float, float)
define dso_local void @fs_main() {
start:
  %x = call float @fragment_position_lane(i32 0)
  %y = call float @fragment_position_lane(i32 1)
  call void @fragment_store_f32x4(float %x, float %y, float 0.000000e+00, float 1.000000e+00)
  ret void
}
"#;
    let translated = translate(ir).expect("fragment position");
    assert!(
        translated.wgsl.contains("@builtin(position)"),
        "{}",
        translated.wgsl
    );
    assert!(translated.wgsl.contains(".x"), "{}", translated.wgsl);
    assert!(translated.wgsl.contains(".y"), "{}", translated.wgsl);
}

#[test]
fn fragment_sample_index_is_a_builtin_only_when_multisampled() {
    let ir = r#"
declare i32 @fragment_sample_index()
declare void @fragment_store_f32x4(float, float, float, float)
define dso_local void @fs_main() {
start:
  %sample = call i32 @fragment_sample_index()
  %as_float = uitofp i32 %sample to float
  call void @fragment_store_f32x4(float %as_float, float 0.000000e+00, float 0.000000e+00, float 1.000000e+00)
  ret void
}
"#;
    // A multisampled build declares the builtin: per-sample shading.
    let msaa = ornis_llvm2gpu::translate_entry_with_sampling(
        ir,
        "fs_main",
        ornis_llvm2gpu::TextureSampling::Multisampled,
    )
    .expect("4x sample index");
    assert!(
        msaa.wgsl.contains("@builtin(sample_index)"),
        "{}",
        msaa.wgsl
    );
    // A 1x build has one sample: the index is the constant 0 and no builtin
    // (hence no MULTISAMPLED_SHADING capability) is declared.
    let single = ornis_llvm2gpu::translate_entry_with_sampling(
        ir,
        "fs_main",
        ornis_llvm2gpu::TextureSampling::SingleSample,
    )
    .expect("1x constant");
    assert!(!single.wgsl.contains("sample_index"), "{}", single.wgsl);
    assert!(single.wgsl.contains("0u"), "{}", single.wgsl);
}

/// The tail of a panic path inside an inlined pointer helper ends the
/// invocation, exactly as it does in the entry's own body.
///
/// The inliner used to rewrite `unreachable` into a branch to the continuation,
/// so a failed bounds check in a helper let the caller continue with the zero it
/// had reserved for the result — writing a wrong value where the kernel meant to
/// stop.
#[test]
fn unreachable_in_an_inlined_helper_ends_the_invocation() {
    let ir = r#"
declare void @storage_write_f32(i32, i32, i32, float)
define dso_local float @_RNvNtCs1a2b_6kernel16load_checked(ptr %p, i32 %i) {
start:
  %too_big = icmp ugt i32 %i, 3
  br i1 %too_big, label %panic, label %read
panic:
  unreachable
read:
  %q = getelementptr i32, ptr %p, i32 %i
  %v = load float, ptr %q
  ret float %v
}
define dso_local void @cs_main(i32 %id) {
start:
  %a = alloca [4 x i32]
  %v = call float @_RNvNtCs1a2b_6kernel16load_checked(ptr %a, i32 %id)
  call void @storage_write_f32(i32 0, i32 0, i32 %id, float %v)
  ret void
}
"#;
    let translated = translate(ir).expect("a bounds-checked helper");
    let body = translated.wgsl.as_str();
    // The failing arm leaves the invocation; the write sits in the other arm.
    let (before, after) = body.split_once("} else {").expect("two arms");
    let panic_arm = before.rsplit('{').next().unwrap_or(before);
    assert!(
        panic_arm.contains("return;"),
        "the panic arm must leave the invocation: {body}"
    );
    assert!(
        !panic_arm.contains("storage_"),
        "the panic arm must not write anything: {body}"
    );
    assert!(
        after.contains("storage_0_0_"),
        "the read arm still writes the value it loaded: {body}"
    );
}

/// The result type of a call comes from the IR, not from the callee's name.
///
/// It used to be guessed from substrings (`umin`, `_u32`, `fptoui`, …), so an
/// intrinsic the list did not know — `llvm.fptosi.sat` — was taken for `f32` and
/// a value carried out of a loop failed to spill with "type doesn't match".
#[test]
fn a_call_result_type_comes_from_the_ir() {
    let ir = r#"
declare i32 @llvm.fptosi.sat.i32.f32(float)
declare void @storage_write_u32(i32, i32, i32, i32)
define dso_local void @cs_main(i32 %id) {
start:
  %f = uitofp i32 %id to float
  %i = call noundef i32 @llvm.fptosi.sat.i32.f32(float %f)
  call void @storage_write_u32(i32 0, i32 0, i32 %id, i32 %i)
  ret void
}
"#;
    let translated = translate(ir).expect("a saturating float-to-int intrinsic");
    assert!(
        translated.wgsl.contains("i32") || translated.wgsl.contains("u32"),
        "{}",
        translated.wgsl
    );
}

/// `select` carries the type of the values it chooses between, so a selected
/// value can be spilled out of a loop.
#[test]
fn a_selected_value_spills_out_of_a_loop() {
    let ir = r#"
declare void @storage_write_f32(i32, i32, i32, float)
define dso_local void @cs_main(i32 %id) {
start:
  %zero = uitofp i32 %id to float
  br label %header
header:
  %i = phi i32 [ 0, %start ], [ %next, %latch ]
  %acc = phi float [ %zero, %start ], [ %picked, %latch ]
  %next = add i32 %i, 1
  %done = icmp ugt i32 %next, 3
  br i1 %done, label %exit, label %latch
latch:
  %large = fcmp ogt float %acc, 1.000000e+00
  %picked = select i1 %large, float %acc, float 2.000000e+00
  br label %header
exit:
  call void @storage_write_f32(i32 0, i32 0, i32 %id, float %acc)
  ret void
}
"#;
    let translated = translate(ir).expect("a selected accumulator");
    // The selected value leaves the loop through its own slot instead of being
    // rejected as a value of unknown type.
    assert!(
        translated.wgsl.contains("out_u002e_acc"),
        "the selected accumulator is not spilled: {}",
        translated.wgsl
    );
}

/// Two calls of the same pointer helper, one per branch, at the same position
/// in each block: the inlined namespaces must not collide.
///
/// The prefix used to be the instruction index alone, which counts inside a
/// block, so both calls produced the same labels and the caller was rejected as
/// having a duplicate block — on valid code.
#[test]
fn two_calls_in_different_blocks_get_distinct_namespaces() {
    let ir = r#"
define internal float @pick(ptr %p, i32 %offset) {
start:
  %at = getelementptr inbounds nuw float, ptr %p, i32 %offset
  %value = load float, ptr %at, align 4
  ret float %value
}
declare void @storage_write_f32(i32, i32, i32, float)
define dso_local void @cs_main(i32 %id) {
start:
  %buf = alloca [4 x float], align 4
  store float 1.000000e+00, ptr %buf, align 4
  %even = icmp eq i32 %id, 0
  br i1 %even, label %left, label %right
left:
  %a = call float @pick(ptr %buf, i32 0)
  br label %merge
right:
  %b = call float @pick(ptr %buf, i32 1)
  br label %merge
merge:
  %r = phi float [ %a, %left ], [ %b, %right ]
  call void @storage_write_f32(i32 0, i32 0, i32 %id, float %r)
  ret void
}
"#;
    let translated = translate(ir).expect("two calls of one pointer helper");
    assert!(
        !translated.wgsl.contains("fn pick"),
        "the helper is inlined: {}",
        translated.wgsl
    );
}

/// A `phi` inside an inlined pointer helper must have its predecessor labels
/// moved into the helper's namespace together with the values: the edge from
/// the prefixed latch is otherwise unfindable when the merge is lowered.
#[test]
fn a_phi_inside_an_inlined_helper_keeps_its_prefixed_predecessors() {
    let ir = r#"
define internal float @pick(ptr %p, i32 %offset) {
start:
  %at = getelementptr inbounds nuw float, ptr %p, i32 %offset
  %value = load float, ptr %at, align 4
  %positive = fcmp ogt float %value, 0.000000e+00
  br i1 %positive, label %keep, label %flip
keep:
  br label %merge
flip:
  %negated = fsub float -0.000000e+00, %value
  br label %merge
merge:
  %result = phi float [ %value, %keep ], [ %negated, %flip ]
  ret float %result
}
declare void @storage_write_f32(i32, i32, i32, float)
define dso_local void @cs_main(i32 %id) {
start:
  %buf = alloca [4 x float], align 4
  store float 1.000000e+00, ptr %buf, align 4
  %r = call float @pick(ptr %buf, i32 0)
  call void @storage_write_f32(i32 0, i32 0, i32 %id, float %r)
  ret void
}
"#;
    let translated = translate(ir).expect("a phi inside an inlined helper lowers");
    assert!(!translated.wgsl.contains("fn pick"));
    let module = naga::front::wgsl::parse_str(&translated.wgsl).expect("valid WGSL");
    let mut validator = naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::all(),
    );
    validator.validate(&module).expect("valid module");
}

/// Many inlines in one function are not recursion.
///
/// The cap used to be the recursion check, so a kernel with more than 256
/// inlined calls was reported as a cycle that did not exist.
#[test]
fn many_inlines_are_not_reported_as_recursion() {
    let calls: String = (0..300)
        .map(|_| "  %v = call float @pick(ptr %buf, i32 0)\n  store float %v, ptr %buf, align 4\n")
        .collect();
    let ir = format!(
        r#"
define internal float @pick(ptr %p, i32 %offset) {{
start:
  %at = getelementptr inbounds nuw float, ptr %p, i32 %offset
  %value = load float, ptr %at, align 4
  ret float %value
}}
declare void @storage_write_f32(i32, i32, i32, float)
define dso_local void @cs_main(i32 %id) {{
start:
  %buf = alloca [4 x float], align 4
{calls}  ret void
}}
"#
    );
    let translated = translate(&ir).expect("300 inlined calls are not a cycle");
    assert!(!translated.wgsl.contains("fn pick"));
}

/// A helper that reaches a barrier may not be called in divergent control
/// flow: the check has to follow the call, not only the body being lowered.
#[test]
fn a_barrier_reached_through_a_helper_is_rejected_under_a_branch() {
    let ir = r#"
declare void @workgroup_barrier()
declare void @workgroup_store_u32(i32, i32)
define void @_RNvNtCs1a2b_6kernel10sync_group(i32 %slot) {
start:
  call void @workgroup_barrier()
  tail call void @workgroup_store_u32(i32 %slot, i32 1)
  ret void
}
define void @cs_main(i32 %id) {
start:
  %lt = icmp ult i32 %id, 2
  br i1 %lt, label %inside, label %merge
inside:
  tail call void @_RNvNtCs1a2b_6kernel10sync_group(i32 %id)
  br label %merge
merge:
  ret void
}
"#;
    let error = translate(ir).expect_err("the barrier is reached by one arm only");
    let message = error.to_string();
    assert!(
        message.contains("divergent"),
        "the rejection must say the call is divergent: {message}"
    );

    // The same helper called from straight-line code is fine: uniformity is a
    // property of the call site, not of the helper.
    let straight = r#"
declare void @workgroup_barrier()
declare void @workgroup_store_u32(i32, i32)
define void @_RNvNtCs1a2b_6kernel10sync_group(i32 %slot) {
start:
  call void @workgroup_barrier()
  tail call void @workgroup_store_u32(i32 %slot, i32 1)
  ret void
}
define void @cs_main(i32 %id) {
start:
  tail call void @_RNvNtCs1a2b_6kernel10sync_group(i32 %id)
  ret void
}
"#;
    translate(straight).expect("a barrier every invocation reaches is uniform");
}

/// A second `getelementptr` index selects inside the element, and the
/// instruction carries one stride and one index: dropping the index would
/// address `buf[2j]` where the IR said `buf[2j + 1]`.
#[test]
fn a_gep_with_two_indices_is_rejected_not_truncated() {
    let ir = r#"
declare void @storage_write_f32(i32, i32, i32, float)
define dso_local void @cs_main(i32 %id) {
start:
  %p = getelementptr [2 x float], ptr null, i32 %id, i32 1
  %v = load float, ptr %p
  call void @storage_write_f32(i32 0, i32 0, i32 %id, float %v)
  ret void
}
"#;
    let error = translate(ir).expect_err("two GEP indices are outside the subset");
    let message = error.to_string();
    assert!(
        message.contains("2 indices"),
        "the rejection must say how many indices it refused: {message}"
    );
}

/// `gep [N x T], ptr, i32 0, i32 %i` is `gep T, ptr, i32 %i`: the leading
/// constant zero dereferences the array itself.
///
/// rustc emits this form for `a[i]` and leaves it to instcombine to flatten,
/// so a kernel that reads an array anywhere outside an optimized block reached
/// the translator in it. The stride has to be the element's, and a stride of
/// the whole array reads a different element — which is why the check fills a
/// four-element array and reads it back on the GPU instead of looking at the
/// printed index.
#[test]
fn a_gep_with_a_leading_zero_walks_the_element_stride() {
    let ir = r#"
declare void @storage_write_f32(i32, i32, i32, float)
define dso_local void @cs_main(i32 %id) {
start:
  %a = alloca [4 x float]
  %p0 = getelementptr [4 x float], ptr %a, i32 0, i32 0
  store float 1.0, ptr %p0
  %p1 = getelementptr [4 x float], ptr %a, i32 0, i32 1
  store float 2.0, ptr %p1
  %p2 = getelementptr [4 x float], ptr %a, i32 0, i32 2
  store float 3.0, ptr %p2
  %p3 = getelementptr [4 x float], ptr %a, i32 0, i32 3
  store float 4.0, ptr %p3
  %p = getelementptr [4 x float], ptr %a, i32 0, i32 %id
  %v = load float, ptr %p
  call void @storage_write_f32(i32 0, i32 0, i32 %id, float %v)
  ret void
}
"#;
    let translated = translate(ir).expect("a leading-zero getelementptr");
    let Some(outputs) = gpu_outputs(&translated) else {
        return;
    };
    assert_eq!(
        outputs,
        vec![1.0, 2.0, 3.0, 4.0],
        "each lane must read the element the index names: {}
{}",
        translated.wgsl,
        translated.wgsl
    );
}

/// A second index that is not a leading `0` still names a field offset the
/// instruction cannot carry, and a third index is still two levels too deep.
#[test]
fn a_gep_with_a_non_zero_second_index_stays_rejected() {
    let ir = r#"
declare void @storage_write_f32(i32, i32, i32, float)
define dso_local void @cs_main(i32 %id) {
start:
  %p = getelementptr [2 x float], ptr null, i32 %id, i32 1
  %v = load float, ptr %p
  call void @storage_write_f32(i32 0, i32 0, i32 %id, float %v)
  ret void
}
"#;
    let error = translate(ir).expect_err("a field offset is outside the subset");
    assert!(
        error.to_string().contains("one index"),
        "the rejection must name the form it folds: {error}"
    );
}

/// The single-index form the translated kernels actually use still parses.
#[test]
fn a_gep_with_one_index_still_walks_the_element_stride() {
    let ir = r#"
declare i32 @global_invocation_lane(i32)
declare void @storage_write_u32(i32, i32, i32, i32)
define dso_local void @cs_main(i32 %id) {
start:
  %a = alloca [4 x i32]
  %p = getelementptr i32, ptr %a, i32 %id
  %v = load i32, ptr %p
  call void @storage_write_u32(i32 0, i32 0, i32 %id, i32 %v)
  ret void
}
"#;
    translate(ir).expect("a single-index getelementptr");
}

/// A helper whose body leaves the subset is an error at its call site, never a
/// builtin that the helper's name happens to spell.
///
/// The import dispatch used to ask `callee.contains("local_invocation_index")`,
/// so a helper that failed to lower was silently replaced by the builtin its
/// name contained — right answer for the wrong reason, and wrong for any other
/// helper with a similar name.
#[test]
fn a_helper_that_failed_to_lower_is_not_silently_a_builtin() {
    let ir = r#"
declare i32 @local_invocation_index()
declare i32 @mystery_import(i32)
declare void @storage_write_u32(i32, i32, i32, i32)
define dso_local i32 @_RNvNtCs1a2b_6kernel28local_invocation_index_plus(i32 %x) {
start:
  %v = call i32 @mystery_import(i32 %x)
  ret i32 %v
}
define dso_local void @cs_main(i32 %id) {
start:
  %c = call i32 @_RNvNtCs1a2b_6kernel28local_invocation_index_plus(i32 %id)
  call void @storage_write_u32(i32 0, i32 0, i32 %id, i32 %c)
  ret void
}
"#;
    let error = translate(ir).expect_err("the helper cannot be lowered");
    let message = error.to_string();
    assert!(
        message.contains("local_invocation_index_plus"),
        "the rejection must name the helper it could not lower: {message}"
    );
    assert!(
        !error_is_only_a_missing_builtin(&message),
        "the helper was substituted by the builtin its name spells: {message}"
    );
}

/// Whether the rejection is the bare "no such builtin" of a dispatch miss,
/// which is what a silently skipped helper used to produce.
fn error_is_only_a_missing_builtin(message: &str) -> bool {
    message.contains("outside the supported subset") && !message.contains("cannot be lowered")
}

/// A vertex stage that writes only `@builtin(position)` — no `@location`
/// varying — is a legal WGSL entry with a one-member output struct. The stats
/// blit is exactly that shape: it maps framebuffer pixels to texels itself, so
/// it has nothing to interpolate.
#[test]
fn vertex_position_alone_is_a_stage_output() {
    let ir = r#"
declare i32 @vertex_index()
declare void @vertex_position(float, float, float, float)
define dso_local void @vs_main() {
start:
  %i = call i32 @vertex_index()
  %shifted = shl i32 %i, 1
  %x = sitofp i32 %shifted to float
  %y = sitofp i32 %i to float
  call void @vertex_position(float %x, float %y, float 0.000000e+00, float 1.000000e+00)
  ret void
}
"#;
    let translated = translate(ir).expect("position-only vertex entry");
    assert!(
        translated.wgsl.contains("@builtin(position)"),
        "{}",
        translated.wgsl
    );
    assert!(
        !translated.wgsl.contains("@location(0)"),
        "a position-only vertex must not grow a located output: {}",
        translated.wgsl
    );
}

/// The same shape on a fragment entry writes nothing at all, so it stays
/// rejected rather than lowering to an empty output struct.
#[test]
fn fragment_without_an_output_is_rejected() {
    let ir = r#"
declare float @fragment_position_lane(i32)
define dso_local void @fs_main() {
start:
  %x = call float @fragment_position_lane(i32 0)
  ret void
}
"#;
    assert!(
        translate(ir).is_err(),
        "a fragment entry with no @location write must be rejected"
    );
}

#[test]
fn workgroup_memory_barrier_and_atomic() {
    let ir = r#"
declare void @workgroup_store_u32(i32, i32)
declare i32 @workgroup_load_u32(i32)
declare void @workgroup_barrier()
declare i32 @workgroup_atomic_add_u32(i32, i32)
declare void @workgroup_atomic_store_u32(i32, i32)
declare i32 @workgroup_atomic_load_u32(i32)
declare void @storage_write_u32(i32, i32, i32, i32)
define dso_local void @cs_main(i32 %id) {
start:
  call void @workgroup_store_u32(i32 0, i32 %id)
  call void @workgroup_atomic_store_u32(i32 2, i32 0)
  call void @workgroup_barrier()
  %word = call i32 @workgroup_load_u32(i32 0)
  %old = call i32 @workgroup_atomic_add_u32(i32 1, i32 %word)
  %seen = call i32 @workgroup_atomic_load_u32(i32 2)
  %sum = add i32 %old, %seen
  call void @storage_write_u32(i32 0, i32 0, i32 %id, i32 %sum)
  ret void
}
"#;
    let translated = translate(ir).expect("workgroup");
    assert!(
        translated.wgsl.contains("var<workgroup>"),
        "{}",
        translated.wgsl
    );
    assert!(
        translated.wgsl.contains("workgroupBarrier()"),
        "{}",
        translated.wgsl
    );
    assert!(
        translated.wgsl.contains("atomicAdd("),
        "{}",
        translated.wgsl
    );
    assert!(
        translated.wgsl.contains("atomicStore("),
        "{}",
        translated.wgsl
    );
    assert!(
        translated.wgsl.contains("atomicLoad("),
        "{}",
        translated.wgsl
    );
}

/// Signed `i32` path: `sub 0, id` then `ashr`/`sdiv`/`smin`/`sitofp`/`icmp slt`
/// must keep the two's-complement sign instead of reinterpreting as `u32`.
const SIGNED_IR: &str = r#"
declare i32 @llvm.smin.i32(i32, i32)
define dso_local noundef float @cs_main(i32 noundef %id) unnamed_addr #1 {
start:
  %neg = sub i32 0, %id
  %shift = ashr i32 %neg, 1
  %div = sdiv i32 %neg, 2
  %low = call i32 @llvm.smin.i32(i32 %neg, i32 0)
  %cmp = icmp slt i32 %neg, 0
  %flag = select i1 %cmp, float 1.000000e+00, float 0.000000e+00
  %shift_f = sitofp i32 %shift to float
  %div_f = sitofp i32 %div to float
  %low_f = sitofp i32 %low to float
  %a = fmul float %shift_f, 1.000000e+01
  %b = fmul float %div_f, 1.000000e+02
  %c = fmul float %low_f, 1.000000e+03
  %d = fadd float %a, %b
  %e = fadd float %d, %c
  %out = fadd float %e, %flag
  ret float %out
}
"#;

fn signed_reference(id: u32) -> f32 {
    let neg = 0i32.wrapping_sub(id as i32);
    let shift = neg >> 1;
    let div = neg / 2;
    let low = neg.min(0);
    let flag = f32::from(u8::from(neg < 0));
    shift as f32 * 10.0 + div as f32 * 100.0 + low as f32 * 1000.0 + flag
}

#[test]
fn signed_integer_ops_match_the_cpu_on_gpu() {
    let translated = translate(SIGNED_IR).expect("signed ops lower");
    assert!(
        translated.wgsl.contains("bitcast<i32>"),
        "signed ops must bitcast to i32:\n{}",
        translated.wgsl
    );
    let Some(outputs) = gpu_outputs(&translated) else {
        return;
    };
    for (id, actual) in outputs.iter().enumerate() {
        let expected = signed_reference(id as u32);
        assert!(
            (actual - expected).abs() < 1e-3,
            "id {id}: gpu {actual} cpu {expected}"
        );
    }
}

/// Build runtime operands for the four-lane harness. Exceptional integer
/// divisions are legal WGSL at runtime but rejected as constant expressions.
fn integer_div_rem_ir(op: &str, numerators: [i32; 4], divisors: [i32; 4]) -> String {
    let mut ir = String::from("define float @cs_main(i32 %id) {\nstart:\n");
    ir.push_str(&format!(
        "  %a0 = add i32 %id, {}\n  %b0 = add i32 %id, {}\n",
        numerators[0], divisors[0]
    ));
    // Override every lane, including lane 0, so operands remain runtime SSA
    // values without relying on arithmetic to synthesize zero or INT_MIN.
    let mut a = String::from("%a0");
    let mut b = String::from("%b0");
    for lane in 0..4 {
        ir.push_str(&format!(
            "  %lane{lane} = icmp eq i32 %id, {lane}\n  %a{lane}_selected = select i1 %lane{lane}, i32 {}, i32 {a}\n  %b{lane}_selected = select i1 %lane{lane}, i32 {}, i32 {b}\n",
            numerators[lane], divisors[lane]
        ));
        a = format!("%a{lane}_selected");
        b = format!("%b{lane}_selected");
    }
    let cast = if op.starts_with('s') {
        "sitofp"
    } else {
        "uitofp"
    };
    ir.push_str(&format!(
        "  %result = {op} i32 {a}, {b}\n  %out = {cast} i32 %result to float\n  ret float %out\n}}\n"
    ));
    ir
}

/// LLVM leaves zero divisors and signed division overflow undefined. The
/// translator deliberately emits WGSL operators: quotient is the numerator
/// for zero/overflow, remainder is zero, not Rust's panicking `/` or `%`.
#[test]
fn signed_div_rem_corner_cases_match_wgsl_on_gpu() {
    for (numerators, divisors) in [
        ([i32::MIN, -7, 0, 7], [-1, 0, 0, 0]),
        ([i32::MIN, -7, 7, -7], [1, 2, -2, -2]),
    ] {
        for op in ["sdiv", "srem"] {
            let translated = translate(&integer_div_rem_ir(op, numerators, divisors))
                .expect("signed corner cases lower to WGSL");
            assert!(
                translated.wgsl.contains("bitcast<i32>"),
                "{}",
                translated.wgsl
            );
            let operator = if op == "sdiv" { " / " } else { " % " };
            assert!(translated.wgsl.contains(operator), "{}", translated.wgsl);
            let Some(outputs) = gpu_outputs(&translated) else {
                return;
            };
            for (lane, actual) in outputs.iter().enumerate() {
                let (a, b) = (numerators[lane], divisors[lane]);
                let expected = if op == "sdiv" {
                    a.checked_div(b).unwrap_or(a)
                } else {
                    a.checked_rem(b).unwrap_or(0)
                } as f32;
                assert_eq!(
                    actual.to_bits(),
                    expected.to_bits(),
                    "lane {lane}: {op} {a}, {b}: GPU {actual}, WGSL {expected}"
                );
            }
        }
    }
}

#[test]
fn unsigned_div_rem_by_zero_matches_wgsl_on_gpu() {
    let numerators = [0, 1, 7, 65535];
    for op in ["udiv", "urem"] {
        let translated = translate(&integer_div_rem_ir(op, numerators, [0; 4]))
            .expect("unsigned zero divisors lower to WGSL");
        let Some(outputs) = gpu_outputs(&translated) else {
            return;
        };
        for (lane, actual) in outputs.iter().enumerate() {
            let expected = if op == "udiv" { numerators[lane] } else { 0 } as f32;
            assert_eq!(
                actual.to_bits(),
                expected.to_bits(),
                "lane {lane}: {op} by zero: GPU {actual}, WGSL {expected}"
            );
        }
    }
}

/// Encode nine comparison results into one bit mask (bits 0..8).
fn compare_mask_ir(operands: &str) -> String {
    let mut ir = String::from(
        "define dso_local noundef float @cs_main(i32 noundef %id) unnamed_addr #1 {\nstart:\n",
    );
    ir.push_str(operands);
    const PREDS: [&str; 9] = [
        "ueq", "une", "ult", "ule", "ugt", "uge", "one", "ord", "uno",
    ];
    let mut accum: Option<String> = None;
    for (bit, pred) in PREDS.iter().enumerate() {
        let name = format!("%{pred}");
        ir.push_str(&format!(
            "  {name} = fcmp {pred} float %a, %b\n  %{pred}_i = zext i1 {name} to i32\n"
        ));
        accum = Some(match accum {
            None => format!("%{pred}_i"),
            Some(prev) => {
                let shifted = format!("%{pred}_s");
                ir.push_str(&format!(
                    "  {shifted} = shl i32 %{pred}_i, {bit}\n  %{pred}_or = or i32 {prev}, {shifted}\n"
                ));
                format!("%{pred}_or")
            }
        });
    }
    let mask = accum.expect("at least one predicate");
    ir.push_str(&format!(
        "  %mask_f = uitofp i32 {mask} to float\n  ret float %mask_f\n}}\n"
    ));
    ir
}

/// `fcmp` masks follow IEEE: on NaN every unordered predicate is true, so
/// bits 0,1,2,3,4,5,8 set (1+2+4+8+16+32+256 = 319) while `one`/`ord` stay
/// false; on finite `1 < 2` only `une`, `ult`, `ule`, `one`, `ord` hold
/// (2+4+8+64+128 = 206).
#[test]
fn float_compare_masks_follow_ieee_on_gpu() {
    // NaN is derived at runtime: a literal `0f / 0f` is constant-folded into
    // a rejected `nan` literal by naga's WGSL front end.
    let nan_operands = "  %x = uitofp i32 %id to float\n  %zero = fsub float %x, %x\n  %a = fdiv float %zero, %zero\n  %b = fadd float 1.000000e+00, %zero\n";
    let finite_operands = "  %a = fadd float 1.000000e+00, 0.000000e+00\n  %b = fadd float 2.000000e+00, 0.000000e+00\n";
    for (label, operands, expected) in [
        ("NaN", nan_operands, 319.0),
        ("ordered", finite_operands, 206.0),
    ] {
        let translated = translate(&compare_mask_ir(operands)).expect("fcmp comparisons lower");
        // naga lowers float `!=` to `OpFOrdNotEqual` (false for NaN), so the
        // mask must be built from ordered comparisons on every backend.
        assert!(
            !translated.wgsl.contains(" != "),
            "{label} compares must not use float `!=`:\n{}",
            translated.wgsl
        );
        let Some(outputs) = gpu_outputs(&translated) else {
            return;
        };
        for (id, actual) in outputs.iter().enumerate() {
            assert!(
                (actual - expected).abs() < 1e-3,
                "id {id}: {label} mask {actual}"
            );
        }
    }
}

#[test]
fn barrier_inside_a_branch_is_rejected() {
    let ir = r#"
declare void @workgroup_barrier()
define dso_local void @cs_main(i32 noundef %id) {
start:
  %lt = icmp ult i32 %id, 3
  br i1 %lt, label %inside, label %outside
inside:
  call void @workgroup_barrier()
  br label %merge
outside:
  br label %merge
merge:
  ret void
}
"#;
    assert!(
        translate(ir).is_err(),
        "a barrier only some invocations reach must be rejected"
    );
}

#[test]
fn barrier_after_a_nonuniform_return_is_rejected() {
    for (true_label, false_label) in [("early", "merge"), ("merge", "early")] {
        let ir = format!(
            r#"
declare void @workgroup_barrier()
define void @cs_main(i32 %id) {{
start:
  %lt = icmp ult i32 %id, 3
  br i1 %lt, label %{true_label}, label %{false_label}
early:
  ret void
merge:
  call void @workgroup_barrier()
  ret void
}}
"#
        );
        let without_barrier = ir.replace("  call void @workgroup_barrier()", "");
        translate(&without_barrier).expect("the early-return CFG itself is supported");
        assert!(
            matches!(
                translate(&ir),
                Err(ornis_llvm2gpu::TranslateError::Unsupported(_))
            ),
            "a top-level barrier skipped by a returning arm must be rejected"
        );
    }
}

#[test]
fn barrier_inside_a_loop_is_rejected() {
    let ir = r#"
declare void @workgroup_barrier()
define dso_local void @cs_main(i32 noundef %id) {
start:
  br label %header
header:
  %i = phi i32 [ 0, %start ], [ %next, %latch ]
  %next = add i32 %i, 1
  call void @workgroup_barrier()
  %done = icmp ugt i32 %next, %id
  br i1 %done, label %exit, label %latch
latch:
  br label %header
exit:
  ret void
}
"#;
    assert!(
        translate(ir).is_err(),
        "a barrier in a loop is rejected until trip-count uniformity is proved"
    );
}

#[test]
fn barrier_after_a_reconverged_diamond_is_allowed() {
    let ir = r#"
declare void @workgroup_barrier()
define dso_local void @cs_main(i32 noundef %id) {
start:
  %lt = icmp ult i32 %id, 3
  br i1 %lt, label %left, label %right
left:
  br label %merge
right:
  br label %merge
merge:
  call void @workgroup_barrier()
  ret void
}
"#;
    let translated = translate(ir).expect("a top-level barrier after reconvergence lowers");
    assert!(
        translated.wgsl.contains("workgroupBarrier()"),
        "{}",
        translated.wgsl
    );
}

/// Stage interface of the first entry point of `wgsl`.
///
/// The assertions read the parsed module, not the printed text: naga's writer
/// renames identifiers (a trailing digit grows an underscore), so matching
/// strings would pin the writer instead of the interface.
fn stage_interface(wgsl: &str) -> StageInterface {
    use naga::TypeInner;
    let module = naga::front::wgsl::parse_str(wgsl).expect("emitted WGSL parses");
    let entry = module.entry_points.first().expect("one entry point");
    let args = entry
        .function
        .arguments
        .iter()
        .map(|argument| {
            let lanes = match &module.types[argument.ty].inner {
                TypeInner::Vector { size, .. } => *size as u32,
                _ => 1,
            };
            (argument.binding.clone().expect("bound argument"), lanes)
        })
        .collect();
    StageInterface {
        stage: entry.stage,
        inputs: args,
        outputs: result_members(&module, &entry.function),
    }
}

/// Result members of `function`: binding, lane count, and byte offset.
fn result_members(
    module: &naga::Module,
    function: &naga::Function,
) -> Vec<(naga::Binding, (u32, u32))> {
    use naga::TypeInner;
    let Some(result) = &function.result else {
        return Vec::new();
    };
    let TypeInner::Struct { members, .. } = &module.types[result.ty].inner else {
        return Vec::new();
    };
    members
        .iter()
        .map(|member| {
            let binding = member.binding.clone().expect("bound output");
            let lanes = match &module.types[member.ty].inner {
                TypeInner::Vector { size, .. } => *size as u32,
                _ => 1,
            };
            (binding, (lanes, member.offset))
        })
        .collect()
}

/// Stage interface of one entry point.
struct StageInterface {
    /// Stage of the entry point.
    stage: naga::ShaderStage,
    /// Entry arguments: binding and declared lane count.
    inputs: Vec<(naga::Binding, u32)>,
    /// Result members: binding, lane count, and byte offset.
    outputs: Vec<(naga::Binding, (u32, u32))>,
}

/// Whether `binding` is `@location(location)`.
fn at_location(binding: &naga::Binding, location: u32) -> bool {
    matches!(binding, naga::Binding::Location { location: at, .. } if *at == location)
}

/// Whether `binding` is the named builtin.
fn at_builtin(binding: &naga::Binding, built_in: naga::BuiltIn) -> bool {
    matches!(binding, naga::Binding::BuiltIn(found) if *found == built_in)
}

#[test]
fn vertex_entry_declares_position_builtins_and_locations() {
    let ir = r#"
declare i32 @vertex_index()
declare i32 @instance_index()
declare float @vertex_input_lane(i32, i32, i32)
declare void @vertex_position(float, float, float, float)
declare void @vertex_store_f32x2(i32, float, float)
define dso_local void @vs_main() {
start:
  %vi = call i32 @vertex_index()
  %ii = call i32 @instance_index()
  %ux = call float @vertex_input_lane(i32 0, i32 2, i32 0)
  %uy = call float @vertex_input_lane(i32 0, i32 2, i32 1)
  %vif = uitofp i32 %vi to float
  %iif = uitofp i32 %ii to float
  %x = fadd float %vif, %iif
  call void @vertex_position(float %x, float %ux, float %uy, float 1.000000e+00)
  call void @vertex_store_f32x2(i32 0, float %ux, float %uy)
  ret void
}
"#;
    let translated = translate(ir).expect("vertex entry");
    let wgsl = &translated.wgsl;
    assert!(wgsl.contains("@vertex"), "{wgsl}");
    let interface = stage_interface(wgsl);
    assert_eq!(interface.stage, naga::ShaderStage::Vertex);
    let args = &interface.inputs;
    let outputs = &interface.outputs;
    assert_eq!(args.len(), 3, "{wgsl}");
    assert!(at_builtin(&args[0].0, naga::BuiltIn::VertexIndex), "{wgsl}");
    assert!(
        at_builtin(&args[1].0, naga::BuiltIn::InstanceIndex),
        "{wgsl}"
    );
    assert!(at_location(&args[2].0, 0), "{wgsl}");
    assert_eq!(args[2].1, 2, "{wgsl}");
    // A vertex result must carry the clip position, and the two `vec2` lanes
    // the body wrote become one located `vec2` member.
    assert_eq!(outputs.len(), 2, "{wgsl}");
    assert!(
        at_builtin(&outputs[0].0, naga::BuiltIn::Position { invariant: false }),
        "{wgsl}"
    );
    assert!(at_location(&outputs[1].0, 0), "{wgsl}");
    assert_eq!(outputs[1].1.0, 2, "{wgsl}");
}

#[test]
fn fragment_entry_infers_interface_widths_from_the_lanes_used() {
    let ir = r#"
declare float @fragment_input_lane(i32, i32, i32)
declare void @fragment_store_location(i32, float, float, float, float)
define dso_local void @fs_main() {
start:
  %a = call float @fragment_input_lane(i32 0, i32 3, i32 0)
  %b = call float @fragment_input_lane(i32 0, i32 3, i32 1)
  %c = call float @fragment_input_lane(i32 0, i32 3, i32 2)
  call void @fragment_store_location(i32 0, float %a, float %b, float %c, float 1.000000e+00)
  call void @fragment_store_location(i32 1, float %b, float %a, float %c, float 1.000000e+00)
  ret void
}
"#;
    let translated = translate(ir).expect("fragment entry");
    let wgsl = &translated.wgsl;
    // Two targets become an output struct instead of the bare location-0 vec4.
    assert!(wgsl.contains("-> FragmentOut"), "{wgsl}");
    let interface = stage_interface(wgsl);
    assert_eq!(interface.stage, naga::ShaderStage::Fragment);
    let args = &interface.inputs;
    let outputs = &interface.outputs;
    // The fragment's `@builtin(position)` is always declared, then the inputs.
    assert_eq!(args.len(), 2, "{wgsl}");
    assert!(at_builtin(
        &args[0].0,
        naga::BuiltIn::Position { invariant: false }
    ));
    assert!(at_location(&args[1].0, 0), "{wgsl}");
    assert_eq!(args[1].1, 3, "{wgsl}");
    assert_eq!(outputs.len(), 2, "{wgsl}");
    assert!(at_location(&outputs[0].0, 0), "{wgsl}");
    assert!(at_location(&outputs[1].0, 1), "{wgsl}");
    assert_eq!(outputs[0].1.0, 4, "{wgsl}");
    assert!(outputs[1].1.1 >= outputs[0].1.1 + 16, "{wgsl}");
}

/// The G-buffer shape: three-lane varyings, a flat `u32` index, and integer
/// and two-lane attachments.
#[test]
fn gbuffer_interface_declares_vec3_flat_u32_and_integer_targets() {
    let ir = r#"
declare float @vertex_input_lane(i32, i32, i32)
declare void @vertex_position(float, float, float, float)
declare void @vertex_store_f32x3(i32, float, float, float)
declare void @vertex_store_u32(i32, i32)
define dso_local void @vs_main() {
start:
  %x = call float @vertex_input_lane(i32 0, i32 3, i32 0)
  %y = call float @vertex_input_lane(i32 0, i32 3, i32 1)
  %z = call float @vertex_input_lane(i32 0, i32 3, i32 2)
  call void @vertex_position(float %x, float %y, float %z, float 1.000000e+00)
  call void @vertex_store_f32x3(i32 0, float %x, float %y, float %z)
  call void @vertex_store_u32(i32 4, i32 7)
  ret void
}
"#;
    let translated = translate(ir).expect("vertex entry with vec3 and flat u32");
    let wgsl = &translated.wgsl;
    assert!(wgsl.contains("@interpolate(flat)"), "{wgsl}");
    let interface = stage_interface(wgsl);
    let outputs = &interface.outputs;
    assert_eq!(outputs.len(), 3, "{wgsl}");
    assert!(at_builtin(
        &outputs[0].0,
        naga::BuiltIn::Position { invariant: false }
    ));
    assert!(at_location(&outputs[1].0, 0), "{wgsl}");
    assert_eq!(
        outputs[1].1.0, 3,
        "a vec3 varying keeps three lanes: {wgsl}"
    );
    assert!(at_location(&outputs[2].0, 4), "{wgsl}");
    assert_eq!(outputs[2].1.0, 1, "the flat index is one word: {wgsl}");

    let fragment = r#"
declare float @fragment_input_lane(i32, i32, i32)
declare i32 @fragment_input_u32(i32)
declare void @fragment_store_location(i32, float, float, float, float)
declare void @fragment_store_f32x2_location(i32, float, float)
declare void @fragment_store_u32_location(i32, i32)
define dso_local void @fs_main() {
start:
  %x = call float @fragment_input_lane(i32 0, i32 3, i32 0)
  %id = call i32 @fragment_input_u32(i32 4)
  call void @fragment_store_location(i32 0, float %x, float %x, float %x, float 1.000000e+00)
  call void @fragment_store_f32x2_location(i32 1, float %x, float %x)
  call void @fragment_store_u32_location(i32 2, i32 %id)
  ret void
}
"#;
    let translated = translate(fragment).expect("fragment entry with integer target");
    let wgsl = &translated.wgsl;
    assert!(wgsl.contains("-> FragmentOut"), "{wgsl}");
    let interface = stage_interface(wgsl);
    let outputs = &interface.outputs;
    assert_eq!(outputs.len(), 3, "{wgsl}");
    assert_eq!(outputs[0].1.0, 4, "{wgsl}");
    assert_eq!(outputs[1].1.0, 2, "the vec2 target stays two lanes: {wgsl}");
    assert_eq!(outputs[2].1.0, 1, "the u32 target is one word: {wgsl}");
    // Only the varying input is flat: a fragment output is never interpolated.
    assert_eq!(
        wgsl.matches("@interpolate(flat)").count(),
        1,
        "the integer target must not be interpolated: {wgsl}"
    );
}

#[test]
fn one_location_cannot_have_two_widths() {
    let ir = r#"
declare float @vertex_input_lane(i32, i32, i32)
declare void @vertex_position(float, float, float, float)
define dso_local void @vs_main() {
start:
  %ux = call float @vertex_input_lane(i32 0, i32 2, i32 0)
  %uz = call float @vertex_input_lane(i32 0, i32 2)
  call void @vertex_position(float %ux, float %uz, float 0.000000e+00, float 1.000000e+00)
  ret void
}
"#;
    // Location 0 is declared two-wide and three-wide by the same body; a shader
    // that disagrees with itself is rejected instead of padded.
    assert!(translate(ir).is_err());
}

#[test]
fn vertex_entry_rejects_fragment_io() {
    let ir = r#"
declare void @fragment_store_f32x4(float, float, float, float)
define dso_local void @vs_main() {
start:
  call void @fragment_store_f32x4(float 1.000000e+00, float 0.000000e+00, float 0.000000e+00, float 1.000000e+00)
  ret void
}
"#;
    assert!(translate(ir).is_err());
}

#[test]
fn vertex_entry_without_position_is_rejected() {
    let ir = r#"
declare void @vertex_store_f32x2(i32, float, float)
define dso_local void @vs_main() {
start:
  call void @vertex_store_f32x2(i32 0, float 1.000000e+00, float 0.000000e+00)
  ret void
}
"#;
    // A vertex result must carry `@builtin(position)`; guessing it would emit
    // a module naga refuses.
    assert!(translate(ir).is_err());
}

#[test]
fn fragment_entry_returns_location_zero_vec4() {
    let ir = r#"
declare void @fragment_store_f32x4(float, float, float, float)
define dso_local void @fs_main() {
start:
  call void @fragment_store_f32x4(float 1.000000e+00, float 0.000000e+00, float 0.000000e+00, float 1.000000e+00)
  ret void
}
"#;
    let translated = translate(ir).expect("fragment entry");
    assert!(translated.wgsl.contains("@fragment"), "{}", translated.wgsl);
    assert!(
        translated.wgsl.contains("@location(0)"),
        "{}",
        translated.wgsl
    );
    assert!(translated.wgsl.contains("vec4<f32>"), "{}", translated.wgsl);
    assert!(
        translated.wgsl.contains("fn fs_main"),
        "{}",
        translated.wgsl
    );
}

#[test]
fn depth_texture_load_and_dimensions_lower() {
    let ir = r#"
declare float @texture_load_2d_f32(i32, i32, i32, i32)
declare i32 @texture_width_2d(i32, i32)
declare i32 @texture_height_2d(i32, i32)
declare void @storage_write_f32(i32, i32, i32, float)
define dso_local void @cs_main(i32 %id) {
start:
  %w = call i32 @texture_width_2d(i32 0, i32 1)
  %h = call i32 @texture_height_2d(i32 0, i32 1)
  %d = call float @texture_load_2d_f32(i32 0, i32 1, i32 %id, i32 0)
  %span = add i32 %w, %h
  %span_f = uitofp nneg i32 %span to float
  %sum = fadd float %d, %span_f
  call void @storage_write_f32(i32 0, i32 2, i32 %id, float %sum)
  ret void
}
"#;
    let translated = translate(ir).expect("depth textureLoad");
    assert!(
        translated.wgsl.contains("textureLoad("),
        "{}",
        translated.wgsl
    );
    assert!(
        translated.wgsl.contains("textureDimensions("),
        "{}",
        translated.wgsl
    );
    assert!(
        translated.wgsl.contains("texture_depth_2d"),
        "{}",
        translated.wgsl
    );
}

#[test]
fn a_volume_samples_loads_and_reports_its_three_axes() {
    // texture_3d: vec3 coordinate for the sample, vec3<i32> texel for the
    // load, and a three-axis size.
    let ir = r#"
declare float @texture_sample_level_3d_f32x4(i32, i32, i32, i32, float, float, float, i32)
declare float @texture_load_3d_f32x4(i32, i32, i32, i32, i32, i32)
declare i32 @texture_width_3d_f32x4(i32, i32)
declare i32 @texture_height_3d_f32x4(i32, i32)
declare i32 @texture_depth_3d_f32x4(i32, i32)
declare void @storage_write_f32(i32, i32, i32, float)
define dso_local void @cs_main(i32 %id) {
start:
  %s = call float @texture_sample_level_3d_f32x4(i32 0, i32 1, i32 0, i32 2, float 5.000000e-01, float 5.000000e-01, float 5.000000e-01, i32 0)
  %l = call float @texture_load_3d_f32x4(i32 0, i32 1, i32 %id, i32 0, i32 0, i32 1)
  %w = call i32 @texture_width_3d_f32x4(i32 0, i32 1)
  %h = call i32 @texture_height_3d_f32x4(i32 0, i32 1)
  %d = call i32 @texture_depth_3d_f32x4(i32 0, i32 1)
  %wf = uitofp nneg i32 %w to float
  %hf = uitofp nneg i32 %h to float
  %df = uitofp nneg i32 %d to float
  %sum1 = fadd float %s, %l
  %sum2 = fadd float %sum1, %wf
  %sum3 = fadd float %sum2, %hf
  %sum4 = fadd float %sum3, %df
  call void @storage_write_f32(i32 0, i32 3, i32 %id, float %sum4)
  ret void
}
"#;
    let translated = translate(ir).expect("a volume lowers");
    let wgsl = &translated.wgsl;
    assert!(wgsl.contains("texture_3d<f32>"), "{wgsl}");
    assert!(wgsl.contains("textureSampleLevel("), "{wgsl}");
    assert!(wgsl.contains("textureLoad("), "{wgsl}");
    // The size query is a vec3: it comes from textureDimensions and the
    // depth axis is its third component.
    assert!(wgsl.contains("textureDimensions("), "{wgsl}");
    assert!(wgsl.contains(".z"), "the depth axis is read: {wgsl}");
}

#[test]
fn a_volume_storage_store_lowers_to_texture_store() {
    let ir = r#"
declare void @texture_store_3d_f32x4(i32, i32, i32, i32, i32, float, float, float, float)
define dso_local void @cs_main(i32 %id) {
start:
  call void @texture_store_3d_f32x4(i32 0, i32 1, i32 4, i32 2, i32 3, float 1.000000e+00, float 5.000000e-01, float 2.500000e-01, float 7.500000e-01)
  ret void
}
"#;
    let translated = translate(ir).expect("a storage volume store lowers");
    assert!(
        translated
            .wgsl
            .contains("texture_storage_3d<rgba16float,write>"),
        "{}",
        translated.wgsl
    );
    assert!(
        translated.wgsl.contains("textureStore("),
        "{}",
        translated.wgsl
    );
    assert!(translated.wgsl.contains("vec3<i32>"), "{}", translated.wgsl);
    assert!(translated.wgsl.contains("vec4<f32>"), "{}", translated.wgsl);
}

#[test]
fn a_volume_storage_store_rejects_bad_operands() {
    let prefix = "declare float @texture_load_3d_f32x4(i32, i32, i32, i32, i32, i32)\n\
                  declare void @texture_store_3d_f32x4(i32, i32, i32, i32, i32, float, float, float, float)\n\
                  define dso_local void @cs_main(i32 %id) {\nstart:\n";
    let suffix = "\n  ret void\n}\n";
    let cases = [
        // Wrong operand count.
        "  call void @texture_store_3d_f32x4(i32 0, i32 1, i32 %id, i32 0, i32 0, float 1.000000e+00, float 1.000000e+00, float 1.000000e+00)",
        // Runtime binding index (the second operand, not the group).
        "  call void @texture_store_3d_f32x4(i32 0, i32 %id, i32 0, i32 0, i32 0, float 1.000000e+00, float 1.000000e+00, float 1.000000e+00, float 1.000000e+00)",
        // One binding cannot be both sampled and storage in one module.
        "  %v = call float @texture_load_3d_f32x4(i32 0, i32 1, i32 0, i32 0, i32 0, i32 0)\n  call void @texture_store_3d_f32x4(i32 0, i32 1, i32 0, i32 0, i32 0, float 1.000000e+00, float 1.000000e+00, float 1.000000e+00, float 1.000000e+00)",
    ];
    for body in cases {
        let ir = format!("{prefix}{body}{suffix}");
        assert!(translate(&ir).is_err(), "must reject: {body}");
    }
}

fn resource_conflict_message(ir: &str) -> String {
    match translate(ir) {
        Ok(translated) => translated
            .failures
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join("\n"),
        Err(error) => error.to_string(),
    }
}

/// Declarations of the texture-and-sampler alias case.
const TEXTURE_SAMPLER_ALIAS_DECLARATIONS: &str = r#"
declare float @texture_load_3d_f32x4(i32, i32, i32, i32, i32, i32)
declare float @texture_sample_level_3d_f32x4(i32, i32, i32, i32, float, float, float, i32)
declare void @storage_write_f32(i32, i32, i32, float)
"#;

/// The sampled-texture entry of the texture-and-sampler alias case.
const TEXTURE_SAMPLER_ALIAS_TEXTURE: &str = r#"
define dso_local void @cs_main(i32 %id) {
start:
  %v = call float @texture_load_3d_f32x4(i32 0, i32 1, i32 0, i32 0, i32 0, i32 0)
  call void @storage_write_f32(i32 0, i32 2, i32 %id, float %v)
  ret void
}
"#;

/// The sampler entry of the texture-and-sampler alias case.
const TEXTURE_SAMPLER_ALIAS_SAMPLER: &str = r#"
define dso_local void @cs_main_other(i32 %id) {
start:
  %v = call float @texture_sample_level_3d_f32x4(i32 0, i32 0, i32 0, i32 1, float 0.000000e+00, float 0.000000e+00, float 0.000000e+00, i32 0)
  call void @storage_write_f32(i32 0, i32 3, i32 %id, float %v)
  ret void
}
"#;

/// Declarations of the storage-texture-and-buffer alias case.
const STORAGE_BUFFER_ALIAS_DECLARATIONS: &str = r#"
declare void @texture_store_3d_f32x4(i32, i32, i32, i32, i32, float, float, float, float)
declare void @storage_write_f32(i32, i32, i32, float)
"#;

/// The storage-texture entry of the storage-texture-and-buffer alias case.
const STORAGE_BUFFER_ALIAS_STORE: &str = r#"
define dso_local void @cs_main(i32 %id) {
start:
  call void @texture_store_3d_f32x4(i32 0, i32 1, i32 0, i32 0, i32 0, float 1.000000e+00, float 0.500000e+00, float 0.250000e+00, float 1.000000e+00)
  ret void
}
"#;

/// The storage-buffer entry of the storage-texture-and-buffer alias case.
const STORAGE_BUFFER_ALIAS_BUFFER: &str = r#"
define dso_local void @cs_main_other(i32 %id) {
start:
  call void @storage_write_f32(i32 0, i32 1, i32 %id, float 1.000000e+00)
  ret void
}
"#;

/// Asserts that two entries cannot share one bind-group slot, in either order.
///
/// The order matters: the translator caches resources per `(group, binding)`,
/// so whichever entry is lowered first must not let the second one alias it.
fn assert_binding_conflict(declarations: &str, first: &str, second: &str) {
    for ir in [
        format!("{declarations}\n{first}\n{second}"),
        format!("{declarations}\n{second}\n{first}"),
    ] {
        let message = resource_conflict_message(&ir);
        assert!(
            message.contains("used as both"),
            "expected a binding-class conflict, got: {message}\n{ir}"
        );
    }
}

#[test]
fn multi_entry_texture_and_sampler_bindings_cannot_alias() {
    assert_binding_conflict(
        TEXTURE_SAMPLER_ALIAS_DECLARATIONS,
        TEXTURE_SAMPLER_ALIAS_TEXTURE,
        TEXTURE_SAMPLER_ALIAS_SAMPLER,
    );
}

#[test]
fn multi_entry_storage_texture_and_buffer_bindings_cannot_alias() {
    assert_binding_conflict(
        STORAGE_BUFFER_ALIAS_DECLARATIONS,
        STORAGE_BUFFER_ALIAS_STORE,
        STORAGE_BUFFER_ALIAS_BUFFER,
    );
}

// qual:allow(complexity, max_function_lines=170) reason: "one end-to-end store→load GPU scenario; shader setup and readback stay together"
#[test]
fn storage_volume_store_is_visible_to_a_sampled_load_on_gpu() {
    let store_ir = r#"
declare void @texture_store_3d_f32x4(i32, i32, i32, i32, i32, float, float, float, float)
define dso_local void @cs_main(i32 %id) {
start:
  call void @texture_store_3d_f32x4(i32 0, i32 0, i32 1, i32 2, i32 3, float 1.000000e+00, float 5.000000e-01, float 2.500000e-01, float 7.500000e-01)
  ret void
}
"#;
    let load_ir = r#"
declare float @texture_load_3d_f32x4(i32, i32, i32, i32, i32, i32)
declare void @storage_write_f32(i32, i32, i32, float)
define dso_local void @cs_main(i32 %id) {
start:
  %r = call float @texture_load_3d_f32x4(i32 0, i32 0, i32 1, i32 2, i32 3, i32 0)
  %g = call float @texture_load_3d_f32x4(i32 0, i32 0, i32 1, i32 2, i32 3, i32 1)
  %b = call float @texture_load_3d_f32x4(i32 0, i32 0, i32 1, i32 2, i32 3, i32 2)
  %a = call float @texture_load_3d_f32x4(i32 0, i32 0, i32 1, i32 2, i32 3, i32 3)
  call void @storage_write_f32(i32 0, i32 1, i32 0, float %r)
  call void @storage_write_f32(i32 0, i32 1, i32 1, float %g)
  call void @storage_write_f32(i32 0, i32 1, i32 2, float %b)
  call void @storage_write_f32(i32 0, i32 1, i32 3, float %a)
  ret void
}
"#;
    let store = ornis_llvm2gpu::translate_with_types_and_workgroup(store_ir, &[], [1, 1, 1])
        .expect("store kernel translates");
    let load = ornis_llvm2gpu::translate_with_types_and_workgroup(load_ir, &[], [1, 1, 1])
        .expect("load kernel translates");
    let Some((device, queue)) = device() else {
        assert!(
            !gpu_required(),
            "ORNIS_REQUIRE_GPU is set but no wgpu device"
        );
        eprintln!("SKIPPED (no wgpu device)");
        return;
    };

    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("storage volume"),
        size: wgpu::Extent3d {
            width: 4,
            height: 4,
            depth_or_array_layers: 4,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D3,
        format: wgpu::TextureFormat::Rgba16Float,
        usage: wgpu::TextureUsages::STORAGE_BINDING | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let view = texture.create_view(&wgpu::TextureViewDescriptor {
        label: Some("storage volume view"),
        dimension: Some(wgpu::TextureViewDimension::D3),
        ..Default::default()
    });
    let output = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("storage volume readback source"),
        size: 16,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    });
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("storage volume readback"),
        size: 16,
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });

    let store_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("storage volume store"),
        source: wgpu::ShaderSource::Wgsl(store.wgsl.into()),
    });
    let store_pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("storage volume store pipeline"),
        layout: None,
        module: &store_shader,
        entry_point: Some("cs_main"),
        compilation_options: Default::default(),
        cache: None,
    });
    let store_bind_group_layout = store_pipeline.get_bind_group_layout(0);
    let store_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("storage volume store bindings"),
        layout: &store_bind_group_layout,
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: wgpu::BindingResource::TextureView(&view),
        }],
    });

    let load_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("storage volume load"),
        source: wgpu::ShaderSource::Wgsl(load.wgsl.into()),
    });
    let load_pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("storage volume load pipeline"),
        layout: None,
        module: &load_shader,
        entry_point: Some("cs_main"),
        compilation_options: Default::default(),
        cache: None,
    });
    let load_bind_group_layout = load_pipeline.get_bind_group_layout(0);
    let load_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("storage volume load bindings"),
        layout: &load_bind_group_layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(&view),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: output.as_entire_binding(),
            },
        ],
    });

    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("storage volume encoder"),
    });
    {
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("storage volume store pass"),
            timestamp_writes: None,
        });
        pass.set_pipeline(&store_pipeline);
        pass.set_bind_group(0, &store_bind_group, &[]);
        pass.dispatch_workgroups(1, 1, 1);
    }
    {
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("storage volume load pass"),
            timestamp_writes: None,
        });
        pass.set_pipeline(&load_pipeline);
        pass.set_bind_group(0, &load_bind_group, &[]);
        pass.dispatch_workgroups(1, 1, 1);
    }
    encoder.copy_buffer_to_buffer(&output, 0, &readback, 0, 16);
    queue.submit([encoder.finish()]);

    let bytes = map_bytes(&device, &readback);
    let actual: Vec<f32> = bytes
        .chunks_exact(4)
        .map(|word| f32::from_le_bytes(word.try_into().expect("four bytes")))
        .collect();
    let expected = [1.0, 0.5, 0.25, 0.75];
    assert_eq!(actual.len(), expected.len());
    for (index, (got, want)) in actual.iter().zip(expected).enumerate() {
        assert!(
            (*got - want).abs() < 1.0e-6,
            "RGBA lane {index}: got {got}, expected {want}"
        );
    }
}

#[test]
fn a_volume_with_a_bad_operand_or_binding_is_rejected() {
    let prefix = "declare float @texture_load_3d_f32x4(i32, i32, i32, i32, i32, i32)\n\
                  declare i32 @texture_width_2d_f32x4(i32, i32)\n\
                  declare i32 @texture_width_3d_f32x4(i32, i32)\n\
                  define dso_local void @cs_main(i32 %id) {\nstart:\n";
    let suffix = "\n  ret void\n}\n";
    let cases = [
        // Wrong operand count.
        "  %a = call float @texture_load_3d_f32x4(i32 0, i32 1, i32 %id, i32 0, i32 0)",
        // Lane past vec4.
        "  %a = call float @texture_load_3d_f32x4(i32 0, i32 1, i32 %id, i32 0, i32 0, i32 4)",
        // Runtime binding index.
        "  %a = call float @texture_load_3d_f32x4(i32 %id, i32 1, i32 0, i32 0, i32 0, i32 0)",
        // One binding requested as both 2D and 3D.
        "  %w = call i32 @texture_width_2d_f32x4(i32 0, i32 1)\n  %v = call i32 @texture_width_3d_f32x4(i32 0, i32 1)",
    ];
    for body in cases {
        let ir = format!("{prefix}{body}{suffix}");
        assert!(translate(&ir).is_err(), "must reject: {body}");
    }
}

#[test]
fn sampled_texture_load_reads_one_lane() {
    let ir = r#"
declare float @texture_load_2d_f32x4(i32, i32, i32, i32, i32)
declare i32 @texture_width_2d_f32x4(i32, i32)
declare void @storage_write_f32(i32, i32, i32, float)
define dso_local void @cs_main(i32 %id) {
start:
  %w = call i32 @texture_width_2d_f32x4(i32 0, i32 1)
  %r = call float @texture_load_2d_f32x4(i32 0, i32 1, i32 %id, i32 0, i32 0)
  %g = call float @texture_load_2d_f32x4(i32 0, i32 1, i32 %id, i32 0, i32 1)
  %wf = uitofp nneg i32 %w to float
  %sum = fadd float %r, %g
  %out = fadd float %sum, %wf
  call void @storage_write_f32(i32 0, i32 2, i32 %id, float %out)
  ret void
}
"#;
    let translated = translate(ir).expect("sampled textureLoad");
    assert!(
        translated.wgsl.contains("texture_2d<f32>"),
        "{}",
        translated.wgsl
    );
    assert!(
        translated.wgsl.contains("textureLoad("),
        "{}",
        translated.wgsl
    );
    assert!(translated.wgsl.contains(".x"), "{}", translated.wgsl);
    assert!(translated.wgsl.contains(".y"), "{}", translated.wgsl);
    assert!(
        !translated.wgsl.contains("texture_depth_2d"),
        "{}",
        translated.wgsl
    );
}

/// A resolve reads one sample per texel, so the sample index is an operand and
/// the image has to be declared multisampled — a plain image has mip levels
/// where a multisampled one has samples.
#[test]
fn a_per_sample_texture_load_takes_the_sample_operand() {
    let ir = r#"
declare float @texture_load_2d_f32_sample(i32, i32, i32, i32, i32)
declare i32 @texture_load_2d_u32_sample(i32, i32, i32, i32, i32)
declare float @llvm.fabs.f32(float)
declare void @storage_write_f32(i32, i32, i32, float)
define dso_local void @cs_main(i32 %id) {
start:
  %sample = and i32 %id, 3
  %d = call float @texture_load_2d_f32_sample(i32 0, i32 1, i32 %id, i32 0, i32 %sample)
  %w = call i32 @texture_load_2d_u32_sample(i32 0, i32 2, i32 %id, i32 0, i32 %sample)
  %wf = uitofp nneg i32 %w to float
  %sum = fadd float %d, %wf
  %abs = call float @llvm.fabs.f32(float %sum)
  call void @storage_write_f32(i32 0, i32 3, i32 %id, float %abs)
  ret void
}
"#;
    let translated = ornis_llvm2gpu::translate_entry_with_sampling(
        ir,
        "cs_main",
        ornis_llvm2gpu::TextureSampling::Listed(vec![(0, 1), (0, 2)]),
    )
    .expect("per-sample loads");
    let wgsl = &translated.wgsl;
    assert!(wgsl.contains("texture_depth_multisampled_2d"), "{wgsl}");
    assert!(wgsl.contains("texture_multisampled_2d<u32>"), "{wgsl}");
    // The loaded sample is the operand, not a literal zero.
    assert!(wgsl.contains("textureLoad(tex_0_1_"), "{wgsl}");
    assert!(
        !wgsl.contains(", 0u)"),
        "sample 0 is not hard-coded: {wgsl}"
    );
    // `abs` arrives as the intrinsic, which the translator maps to `abs`.
    assert!(wgsl.contains("abs("), "{wgsl}");
    // Without the flag the same call cannot be lowered: the image has no
    // samples to index.
    assert!(
        ornis_llvm2gpu::translate_entry_with_sampling(
            ir,
            "cs_main",
            ornis_llvm2gpu::TextureSampling::SingleSample,
        )
        .is_err(),
        "a per-sample load needs a multisampled binding"
    );
}

/// Asserts a sample-aware load reads the sample at 4x and mip 0 at 1x.
fn assert_sample_aware_fallback(ir: &str, multisampled_type: &str, single_type: &str) {
    let msaa = ornis_llvm2gpu::translate_entry_with_sampling(
        ir,
        "cs_main",
        ornis_llvm2gpu::TextureSampling::Listed(vec![(0, 1)]),
    )
    .expect("4x sample-aware load");
    assert!(msaa.wgsl.contains(multisampled_type), "{}", msaa.wgsl);
    assert!(
        msaa.wgsl.contains("textureLoad(tex_0_1_") && !msaa.wgsl.contains(", 0u)"),
        "the sample operand is the index: {}",
        msaa.wgsl
    );
    let single = ornis_llvm2gpu::translate_entry_with_sampling(
        ir,
        "cs_main",
        ornis_llvm2gpu::TextureSampling::SingleSample,
    )
    .expect("1x falls back to mip 0");
    assert!(single.wgsl.contains(single_type), "{}", single.wgsl);
    assert!(
        single.wgsl.contains(", 0i)"),
        "the sample operand is ignored: {}",
        single.wgsl
    );
}

#[test]
fn a_max_f32_literal_is_written_in_a_tint_safe_form() {
    // Naga prints f32::MAX as a long integer literal; Tint rejects an integer
    // that is not exactly representable, so the emitter rewrites it.
    let ir = r#"
declare void @storage_write_f32(i32, i32, i32, float)
define dso_local void @cs_main(i32 %id) {
start:
  call void @storage_write_f32(i32 0, i32 0, i32 %id, float 0x47EFFFFFE0000000)
  ret void
}
"#;
    let translated = translate(ir).expect("f32::MAX lowers");
    assert!(
        translated.wgsl.contains("3.4028234e38f"),
        "{}",
        translated.wgsl
    );
    assert!(
        !translated
            .wgsl
            .contains("340282350000000000000000000000000000000f"),
        "the unrepresentable integer form is gone: {}",
        translated.wgsl
    );
}

#[test]
fn a_sample_aware_load_falls_back_to_mip_zero_at_1x() {
    // The decal kernel: one source, `@builtin(sample_index)` passed as the
    // sample. At 4x the image has samples; at 1x the operand is ignored and
    // mip 0 is read, so the same kernel builds both artifacts.
    let ir = r#"
declare float @texture_load_2d_f32_sample_auto(i32, i32, i32, i32, i32)
declare void @storage_write_f32(i32, i32, i32, float)
define dso_local void @cs_main(i32 %id) {
start:
  %sample = and i32 %id, 3
  %d = call float @texture_load_2d_f32_sample_auto(i32 0, i32 1, i32 %id, i32 0, i32 %sample)
  call void @storage_write_f32(i32 0, i32 3, i32 %id, float %d)
  ret void
}
"#;
    assert_sample_aware_fallback(ir, "texture_depth_multisampled_2d", "texture_depth_2d");
}

#[test]
fn a_sample_aware_u32_load_falls_back_to_mip_zero_at_1x() {
    // Same contract for the integer material-id target.
    let ir = r#"
declare i32 @texture_load_2d_u32_sample_auto(i32, i32, i32, i32, i32)
declare void @storage_write_u32(i32, i32, i32, i32)
define dso_local void @cs_main(i32 %id) {
start:
  %sample = and i32 %id, 3
  %d = call i32 @texture_load_2d_u32_sample_auto(i32 0, i32 1, i32 %id, i32 0, i32 %sample)
  call void @storage_write_u32(i32 0, i32 3, i32 %id, i32 %d)
  ret void
}
"#;
    assert_sample_aware_fallback(ir, "texture_multisampled_2d<u32>", "texture_2d<u32>");
}

#[test]
fn one_texture_binding_cannot_be_depth_and_sampled() {
    let ir = r#"
declare float @texture_load_2d_f32(i32, i32, i32, i32)
declare float @texture_load_2d_f32x4(i32, i32, i32, i32, i32)
declare void @storage_write_f32(i32, i32, i32, float)
define dso_local void @cs_main(i32 %id) {
start:
  %d = call float @texture_load_2d_f32(i32 0, i32 1, i32 %id, i32 0)
  %r = call float @texture_load_2d_f32x4(i32 0, i32 1, i32 %id, i32 0, i32 0)
  %sum = fadd float %d, %r
  call void @storage_write_f32(i32 0, i32 2, i32 %id, float %sum)
  ret void
}
"#;
    let err = translate(ir).expect_err("two texture kinds");
    let text = err.to_string();
    assert!(text.contains("two kinds"), "{text}");
}

#[test]
fn gtao_math_and_log2_lower() {
    let ir = r#"
declare float @gpu_acos(float)
declare float @gpu_clamp(float, float, float)
declare float @gpu_mix(float, float, float)
declare float @gpu_sign(float)
declare float @gpu_abs(float)
declare float @gpu_log2(float)
declare float @gpu_cross3_lane(float, float, float, float, float, float, i32)
declare float @gpu_normalize3_lane(float, float, float, i32)
declare void @storage_write_f32(i32, i32, i32, float)
define dso_local void @cs_main(i32 %id) {
start:
  %a = call float @gpu_acos(float 1.000000e+00)
  %c = call float @gpu_clamp(float 2.000000e+00, float 0.000000e+00, float 1.000000e+00)
  %m = call float @gpu_mix(float 0.000000e+00, float 1.000000e+00, float 5.000000e-01)
  %s = call float @gpu_sign(float -1.000000e+00)
  %b = call float @gpu_abs(float -2.000000e+00)
  %l = call float @gpu_log2(float 2.000000e+00)
  %x = call float @gpu_cross3_lane(float 1.000000e+00, float 0.000000e+00, float 0.000000e+00, float 0.000000e+00, float 1.000000e+00, float 0.000000e+00, i32 2)
  %n = call float @gpu_normalize3_lane(float 0.000000e+00, float 1.000000e+00, float 0.000000e+00, i32 1)
  %sum = fadd float %a, %c
  %sum2 = fadd float %sum, %m
  %sum3 = fadd float %sum2, %s
  %sum4 = fadd float %sum3, %b
  %sum5 = fadd float %sum4, %l
  %sum6 = fadd float %sum5, %x
  %out = fadd float %sum6, %n
  call void @storage_write_f32(i32 0, i32 2, i32 %id, float %out)
  ret void
}
"#;
    let translated = translate(ir).expect("gtao math");
    for needle in [
        "acos(",
        "clamp(",
        "mix(",
        "sign(",
        "abs(",
        "log2(",
        "cross(",
        "normalize(",
    ] {
        assert!(
            translated.wgsl.contains(needle),
            "{needle}\n{}",
            translated.wgsl
        );
    }
}

#[test]
fn nested_uniform_struct_field_loads_the_inner_scalar() {
    let ir = r#"
@ornis_gpu_shader_meta = private constant [42 x i8] c"entry=cs_main;workgroup=1,1,1;uniform=0:671,1:1", section "ornis_gpu.shader_meta", align 1
declare float @uniform_nested_field_f32(i32, i32, i32, i32, i32)
declare void @storage_write_f32(i32, i32, i32, float)
define dso_local void @cs_main(i32 %id) {
start:
  %v = call float @uniform_nested_field_f32(i32 0, i32 0, i32 0, i32 1, i32 0)
  call void @storage_write_f32(i32 0, i32 1, i32 %id, float %v)
  ret void
}
"#;
    let translated = ornis_llvm2gpu::translate_with_meta(ir).expect("nested struct");
    assert!(
        translated.wgsl.contains("UniformStruct1"),
        "{}",
        translated.wgsl
    );
    assert!(!translated.compute_spirv.is_empty());
}

#[test]
fn readonly_storage_bindings_stay_read_only() {
    let ir = r#"
declare float @storage_read_f32(i32, i32, i32)
define dso_local float @cs_main(i32 %id) {
start:
  %a = call float @storage_read_f32(i32 0, i32 1, i32 %id)
  %b = call float @storage_read_f32(i32 0, i32 2, i32 %id)
  %sum = fadd float %a, %b
  ret float %sum
}
"#;
    let translated = translate(ir).expect("two readonly bindings");
    let readonly = translated.wgsl.matches("var<storage> storage_0_").count();
    assert!(readonly >= 2, "{}", translated.wgsl);
    assert!(
        !translated.wgsl.contains("storage_0_1_")
            || !translated.wgsl.contains("read_write> storage_0_1_"),
        "{}",
        translated.wgsl
    );
}

#[test]
fn one_storage_binding_cannot_have_two_types() {
    let ir = r#"
declare float @storage_read_f32(i32, i32, i32)
declare i32 @storage_read_u32(i32, i32, i32)
define dso_local void @cs_main(i32 %id) {
start:
  %a = call float @storage_read_f32(i32 0, i32 1, i32 0)
  %b = call i32 @storage_read_u32(i32 0, i32 1, i32 0)
  ret void
}
"#;
    let error = translate(ir).expect_err("two types at one binding");
    let message = error.to_string();
    assert!(message.contains("two types"), "{message}");
}

#[test]
fn shader_meta_drives_workgroup_and_types() {
    let ir = r#"
@ornis_gpu_shader_meta = private constant [47 x i8] c"entry=cs_main;workgroup=32,2,1;types=6,2", section "ornis_gpu.shader_meta", align 1
define dso_local noundef float @cs_main(i32 noundef %id) unnamed_addr #1 {
start:
  %x = uitofp i32 %id to float
  ret float %x
}
"#;
    let meta = ornis_llvm2gpu::extract_meta(ir)
        .expect("metadata parses")
        .pop()
        .expect("metadata present");
    assert_eq!(meta.entry, "cs_main");
    assert_eq!(meta.workgroup, [32, 2, 1]);
    assert_eq!(meta.tags(0), Some([6, 2].as_slice()));
    let translated = ornis_llvm2gpu::translate_with_meta(ir).expect("translate");
    assert!(
        translated.wgsl.contains("@workgroup_size(32, 2, 1)"),
        "{}",
        translated.wgsl
    );
}

#[test]
fn scalar_subset_lowesr_and_validates() {
    let translated = translate(SCALAR_IR).expect("translate scalar kernel");
    assert!(translated.wgsl.contains("@compute"), "{}", translated.wgsl);
    assert!(
        translated.wgsl.contains("storage_0_0_"),
        "{}",
        translated.wgsl
    );
    assert!(translated.wgsl.contains("f32("), "{}", translated.wgsl);
    assert!(!translated.compute_spirv.is_empty());
}

/// A volatile access is a plain access: the marker changes nothing.
///
/// The GPU has no volatile memory for this subset, so the parser erases the
/// marker and the lowerer sees the same instruction. Translating IR that
/// differs only by `volatile` must therefore produce the same module, not a
/// module that merely happens to validate.
#[test]
fn volatile_load_and_store_are_plain_memory_accesses() {
    let plain = r#"
define dso_local noundef float @cs_main(i32 noundef %id) {
start:
  %slot = alloca float, align 4
  %x = uitofp i32 %id to float
  store float %x, ptr %slot, align 4
  %v = load float, ptr %slot, align 4
  ret float %v
}
"#;
    let volatile = r#"
define dso_local noundef float @cs_main(i32 noundef %id) {
start:
  %slot = alloca float, align 4
  %x = uitofp i32 %id to float
  store volatile float %x, ptr %slot, align 4
  %v = load volatile float, ptr %slot, align 4
  ret float %v
}
"#;
    let plain = translate(plain).expect("plain memory translates");
    let volatile = translate(volatile).expect("volatile memory translates");
    assert_eq!(
        volatile.wgsl, plain.wgsl,
        "erasing the volatile marker must not change the emitted WGSL"
    );
    assert_eq!(
        volatile.compute_spirv, plain.compute_spirv,
        "erasing the volatile marker must not change the emitted SPIR-V"
    );
    assert!(
        !volatile.compute_spirv.is_empty(),
        "the volatile kernel must still emit SPIR-V"
    );
    naga::front::wgsl::parse_str(&volatile.wgsl).expect("the volatile kernel's WGSL parses");
}

/// Atomic accesses are a different boundary from `volatile` and must stay
/// rejected.
///
/// `strip_volatile` erases only the exact `volatile ` prefix, so an `atomic`
/// marker remains and is rejected before the type parser sees it. The loop
/// covers both access kinds, each with and without `volatile`, so a later
/// widening of the strip cannot silently make an atomic access look plain.
#[test]
fn atomic_memory_is_rejected_not_stripped_as_volatile() {
    let cases = [
        (
            "load atomic volatile",
            r#"
define dso_local void @cs_main(i32 %id) {
start:
  %slot = alloca float, align 4
  store float 1.000000e+00, ptr %slot, align 4
  %v = load atomic volatile float, ptr %slot unordered, align 4
  ret void
}
"#,
        ),
        (
            "load atomic",
            r#"
define dso_local void @cs_main(i32 %id) {
start:
  %slot = alloca float, align 4
  store float 1.000000e+00, ptr %slot, align 4
  %v = load atomic float, ptr %slot seq_cst, align 4
  ret void
}
"#,
        ),
        (
            "store atomic volatile",
            r#"
define dso_local void @cs_main(i32 %id) {
start:
  %slot = alloca float, align 4
  store atomic volatile float 1.000000e+00, ptr %slot unordered, align 4
  ret void
}
"#,
        ),
        (
            "store atomic",
            r#"
define dso_local void @cs_main(i32 %id) {
start:
  %slot = alloca float, align 4
  store atomic float 1.000000e+00, ptr %slot seq_cst, align 4
  ret void
}
"#,
        ),
    ];
    for (what, ir) in cases {
        let error = translate(ir).expect_err(what);
        let message = error.to_string();
        assert!(
            message.contains("atomic memory is outside the supported subset"),
            "{what}: {message}"
        );
        assert!(
            message.contains("plain and volatile"),
            "{what}: the error must name the accepted alternatives: {message}"
        );
    }
}

/// A volatile marker does not widen the accepted value type or address space.
///
/// `i8` and vectors have no scalar lowering, and a non-default address space
/// cannot name an alloca or a private constant. Each case must fail with its
/// own message instead of being mistaken for a supported volatile access.
#[test]
fn volatile_accesses_outside_the_subset_are_rejected() {
    let cases = [
        (
            "i8 load",
            r#"
define dso_local void @cs_main(i32 %id) {
start:
  %slot = alloca float, align 4
  %v = load volatile i8, ptr %slot, align 4
  ret void
}
"#,
            "load i8",
        ),
        (
            "vector load",
            r#"
define dso_local void @cs_main(i32 %id) {
start:
  %slot = alloca float, align 4
  %v = load volatile <4 x float>, ptr %slot, align 4
  ret void
}
"#,
            "unknown llvm type <4 x float>",
        ),
        (
            "address-space load",
            r#"
define dso_local void @cs_main(i32 %id) {
start:
  %slot = alloca float, align 4
  %v = load volatile float, ptr addrspace(3) %slot, align 4
  ret void
}
"#,
            "non-default pointer address spaces",
        ),
    ];
    for (what, ir, expected) in cases {
        let error = translate(ir).expect_err(what);
        let message = error.to_string();
        assert!(
            message.contains(expected),
            "{what}: expected `{expected}` in `{message}`"
        );
    }
}

/// `addrspace(0)` is LLVM's default address space spelled explicitly.
///
/// LLVM's printer normally omits it, but hand-written IR may keep it; the
/// parser must treat it exactly like a bare `ptr`, for both loads and stores.
#[test]
fn addrspace_zero_is_the_default_pointer() {
    let ir = r#"
define dso_local void @cs_main(i32 %id) {
start:
  %slot = alloca float, align 4
  store volatile float 1.000000e+00, ptr addrspace(0) %slot, align 4
  %v = load volatile float, ptr addrspace(0) %slot, align 4
  ret void
}
"#;
    let translated = translate(ir).expect("addrspace(0) is the default pointer");
    assert!(
        translated.wgsl.contains("var slot: array<u32, 1>;"),
        "{}",
        translated.wgsl
    );
    assert!(!translated.compute_spirv.is_empty());
}

/// `addrspace(0)` is also the default on a `getelementptr` base.
#[test]
fn addrspace_zero_is_stripped_from_a_gep_base() {
    let ir = r#"
define dso_local void @cs_main(i32 %id) {
start:
  %buf = alloca [4 x float], align 4
  %at = getelementptr float, ptr addrspace(0) %buf, i32 0
  %v = load float, ptr %at, align 4
  ret void
}
"#;
    let translated = translate(ir).expect("addrspace(0) is stripped from the GEP base");
    assert!(
        translated.wgsl.contains("var buf: array<u32, 4>;"),
        "{}",
        translated.wgsl
    );
    assert!(!translated.compute_spirv.is_empty());
}

/// A `define` header may spell the default address space on a pointer
/// parameter, exactly like the instructions in its body.
#[test]
fn addrspace_zero_is_stripped_from_a_define_header() {
    let ir = r#"
define internal float @first(ptr addrspace(0) %p) {
start:
  %at = getelementptr float, ptr %p, i32 0
  %value = load float, ptr %at, align 4
  ret float %value
}
declare void @storage_write_f32(i32, i32, i32, float)
define dso_local void @cs_main(i32 %id) {
start:
  %buf = alloca [4 x float], align 4
  store float 1.000000e+00, ptr %buf, align 4
  %v = call float @first(ptr %buf)
  call void @storage_write_f32(i32 0, i32 0, i32 %id, float %v)
  ret void
}
"#;
    let translated = translate(ir).expect("addrspace(0) is stripped from a define header");
    assert!(!translated.wgsl.contains("fn first"), "{}", translated.wgsl);
    assert!(
        translated.wgsl.contains("storage_0_0_"),
        "{}",
        translated.wgsl
    );
    assert!(!translated.compute_spirv.is_empty());
}

/// A call argument may spell the default address space on its pointer type.
#[test]
fn addrspace_zero_is_stripped_from_a_call_argument() {
    let ir = r#"
define internal float @first(ptr %p) {
start:
  %at = getelementptr float, ptr %p, i32 0
  %value = load float, ptr %at, align 4
  ret float %value
}
declare void @storage_write_f32(i32, i32, i32, float)
define dso_local void @cs_main(i32 %id) {
start:
  %buf = alloca [4 x float], align 4
  store float 1.000000e+00, ptr %buf, align 4
  %v = call float @first(ptr addrspace(0) %buf)
  call void @storage_write_f32(i32 0, i32 0, i32 %id, float %v)
  ret void
}
"#;
    let translated = translate(ir).expect("addrspace(0) is stripped from a call argument");
    assert!(!translated.wgsl.contains("fn first"), "{}", translated.wgsl);
    assert!(
        translated.wgsl.contains("storage_0_0_"),
        "{}",
        translated.wgsl
    );
    assert!(!translated.compute_spirv.is_empty());
}

/// `llvm.memset` takes its destination as a pointer argument.
#[test]
fn addrspace_zero_is_stripped_from_memset() {
    let ir = r#"
define dso_local void @cs_main(i32 %id) {
start:
  %a = alloca [4 x i32], align 4
  call void @llvm.memset.p0.i64(ptr addrspace(0) align 4 %a, i8 0, i64 16, i1 false)
  ret void
}
"#;
    let translated = translate(ir).expect("addrspace(0) is stripped from memset");
    assert!(
        translated.wgsl.contains("a[0u] = 0u;"),
        "{}",
        translated.wgsl
    );
    assert!(!translated.compute_spirv.is_empty());
}

/// `llvm.memcpy` takes both source and destination as pointer arguments.
#[test]
fn addrspace_zero_is_stripped_from_memcpy() {
    let ir = r#"
define dso_local void @cs_main(i32 %id) {
start:
  %a = alloca [4 x i32], align 4
  %b = alloca [4 x i32], align 4
  call void @llvm.memset.p0.i64(ptr align 4 %a, i8 0, i64 16, i1 false)
  call void @llvm.memcpy.p0.p0.i64(ptr addrspace(0) align 4 %b, ptr addrspace(0) align 4 %a, i64 16, i1 false)
  ret void
}
"#;
    let translated = translate(ir).expect("addrspace(0) is stripped from memcpy");
    let wgsl = &translated.wgsl;
    assert_eq!(wgsl.matches(" = a[").count(), 4, "{wgsl}");
    assert_eq!(wgsl.matches("b[").count(), 4, "{wgsl}");
    assert!(!translated.compute_spirv.is_empty());
}

/// A non-default space is named, not left for a generic type error, on the
/// pointer operands this branch added.
#[test]
fn non_default_address_space_is_rejected_on_pointer_operands() {
    let cases = [
        (
            "getelementptr base",
            r#"
define dso_local void @cs_main(i32 %id) {
start:
  %buf = alloca [4 x float], align 4
  %at = getelementptr float, ptr addrspace(3) %buf, i32 0
  ret void
}
"#,
        ),
        (
            "call argument",
            r#"
define internal float @first(ptr %p) {
start:
  %at = getelementptr float, ptr %p, i32 0
  %value = load float, ptr %at, align 4
  ret float %value
}
define dso_local void @cs_main(i32 %id) {
start:
  %buf = alloca [4 x float], align 4
  %v = call float @first(ptr addrspace(3) %buf)
  ret void
}
"#,
        ),
        (
            "phi pointer",
            r#"
define dso_local void @cs_main(i32 %id) {
start:
  %p = phi ptr addrspace(3) [ %a, %left ]
  ret void
}
"#,
        ),
        (
            "select pointer",
            r#"
define dso_local void @cs_main(i32 %id) {
start:
  %s = select i1 true, ptr addrspace(3) %a, ptr %b
  ret void
}
"#,
        ),
        (
            "icmp pointer",
            r#"
define dso_local void @cs_main(i32 %id) {
start:
  %c = icmp eq ptr addrspace(3) %a, %b
  ret void
}
"#,
        ),
        (
            "stored pointer value",
            r#"
define dso_local void @cs_main(i32 %id) {
start:
  store ptr addrspace(3) %v, ptr %slot
  ret void
}
"#,
        ),
        (
            "terminator",
            r#"
define dso_local void @cs_main(i32 %id) {
start:
  ret ptr addrspace(3) %p
}
"#,
        ),
    ];
    for (what, ir) in cases {
        let error = translate(ir).expect_err(what);
        let message = error.to_string();
        assert!(
            message.contains("non-default pointer address spaces"),
            "{what}: {message}"
        );
    }
}

/// A missing `)` after an address space is a parse error, not a pointer name.
#[test]
fn malformed_pointer_address_space_is_rejected() {
    let ir = r#"
define dso_local void @cs_main(i32 %id) {
start:
  %a = alloca [4 x i32], align 4
  call void @llvm.memset.p0.i64(ptr addrspace(0 align 4 %a, i8 0, i64 16, i1 false)
  ret void
}
"#;
    let error = translate(ir).expect_err("a missing address-space close is malformed");
    let message = error.to_string();
    assert!(
        message.contains("malformed pointer address space"),
        "{message}"
    );
}

#[test]
fn infinite_loop_is_rejected_not_mistranslated() {
    let ir = r#"
define dso_local noundef float @cs_main(i32 noundef %id) unnamed_addr #1 {
start:
  br label %loop
loop:
  br label %loop
exit:
  ret float 0.000000e+00
}
"#;
    assert!(translate(ir).is_err());
}

#[test]
fn diamond_if_with_phi_lowers() {
    let ir = r#"
define dso_local noundef float @cs_main(i32 noundef %id) unnamed_addr #1 {
start:
  %x = uitofp i32 %id to float
  %c = fcmp olt float %x, 5.000000e+00
  br i1 %c, label %then, label %otherwise

then:
  %a = fadd float %x, 1.000000e+00
  br label %merge

otherwise:
  %b = fsub float %x, 1.000000e+00
  br label %merge

merge:
  %p = phi float [ %a, %then ], [ %b, %otherwise ]
  ret float %p
}
"#;
    let translated = translate(ir).expect("diamond");
    assert!(translated.wgsl.contains("if "), "{}", translated.wgsl);
    assert!(!translated.wgsl.contains("loop {"), "{}", translated.wgsl);
    assert!(!translated.compute_spirv.is_empty());
}

#[test]
fn while_loop_with_phi_lowers_to_naga_loop() {
    let ir = r#"
define dso_local noundef float @cs_main(i32 noundef %id) unnamed_addr #1 {
start:
  %x0 = uitofp i32 %id to float
  %n = and i32 %id, 7
  br label %header

header:
  %x = phi float [ %x0, %start ], [ %next, %body ]
  %i = phi i32 [ 0, %start ], [ %i.next, %body ]
  %c = icmp ult i32 %i, %n
  br i1 %c, label %body, label %exit

body:
  %m = fmul float %x, 1.500000e+00
  %next = fadd float %m, 2.000000e+00
  %i.next = add nuw i32 %i, 1
  br label %header

exit:
  %result = phi float [ %x, %header ]
  ret float %result
}
"#;
    let translated = translate(ir).expect("while loop");
    assert!(translated.wgsl.contains("loop {"), "{}", translated.wgsl);
    assert!(!translated.compute_spirv.is_empty());
}

#[test]
fn nested_loops_lower_to_two_naga_loops() {
    let ir = r#"
define dso_local noundef float @cs_main(i32 noundef %id) {
start:
  br label %outer
outer:
  %i = phi i32 [ 0, %start ], [ %i.next, %outer.latch ]
  %acc = phi float [ 0.000000e+00, %start ], [ %acc.out, %outer.latch ]
  %o.done = icmp uge i32 %i, %id
  br i1 %o.done, label %exit, label %inner
inner:
  %j = phi i32 [ 0, %outer ], [ %j.next, %inner.step ]
  %acc.i = phi float [ %acc, %outer ], [ %acc.next, %inner.step ]
  %i.done = icmp uge i32 %j, %id
  br i1 %i.done, label %outer.latch, label %inner.step
inner.step:
  %acc.next = fadd float %acc.i, 1.000000e+00
  %j.next = add i32 %j, 1
  br label %inner
outer.latch:
  %acc.out = phi float [ %acc.i, %inner ]
  %i.next = add i32 %i, 1
  br label %outer
exit:
  %result = phi float [ %acc, %outer ]
  ret float %result
}
"#;
    let translated = translate(ir).expect("nested loops");
    assert_eq!(
        translated.wgsl.matches("loop {").count(),
        2,
        "{}",
        translated.wgsl
    );
    assert!(!translated.compute_spirv.is_empty());
}

#[test]
fn sqrt_maps_to_wgsl_sqrt() {
    let ir = r#"
define dso_local noundef float @cs_main(i32 noundef %id) unnamed_addr #1 {
start:
  %_4 = uitofp i32 %id to float
  %r = call float @llvm.sqrt.f32(float %_4)
  ret float %r
}
"#;
    let translated = translate(ir).expect("sqrt");
    assert!(translated.wgsl.contains("sqrt("), "{}", translated.wgsl);
}

#[test]
fn dot_and_length_via_compose() {
    let ir = r#"
define dso_local noundef float @cs_main(i32 noundef %id) unnamed_addr #1 {
start:
  %_4 = uitofp i32 %id to float
  %d = call float @gpu_dot3_xyz(float %_4, float %_4, float %_4, float %_4, float %_4, float %_4)
  %l = call float @gpu_length3_xyz(float %_4, float %_4, float %_4)
  %s = fadd float %d, %l
  ret float %s
}
"#;
    let translated = translate(ir).expect("dot/length");
    assert!(translated.wgsl.contains("dot("), "{}", translated.wgsl);
    assert!(translated.wgsl.contains("length("), "{}", translated.wgsl);
}

#[test]
fn dot2_lowers_to_vec2_dot() {
    let ir = r#"
define dso_local noundef float @cs_main(i32 noundef %id) unnamed_addr #1 {
start:
  %_4 = uitofp i32 %id to float
  %d = call float @gpu_dot2_xy(float %_4, float 2.000000e+00, float 3.000000e+00, float 4.000000e+00)
  ret float %d
}
"#;
    let translated = translate(ir).expect("dot2");
    assert!(
        translated.wgsl.contains("dot(vec2"),
        "vec2 dot must stay a builtin, not a scalar sum: {}",
        translated.wgsl
    );
}

#[test]
fn storage_f32_copy_lowes_to_two_globals() {
    let ir = r#"
declare float @storage_read_f32(i32 noundef, i32 noundef, i32 noundef)
declare void @storage_write_f32(i32 noundef, i32 noundef, i32 noundef, float noundef)
define dso_local void @cs_main(i32 noundef %id) unnamed_addr #1 {
start:
  %v = call float @storage_read_f32(i32 0, i32 1, i32 %id)
  call void @storage_write_f32(i32 0, i32 2, i32 %id, float %v)
  ret void
}
"#;
    let translated = translate(ir).expect("copy");
    assert!(
        translated.wgsl.contains("storage_0_1_"),
        "{}",
        translated.wgsl
    );
    assert!(
        translated.wgsl.contains("storage_0_2_"),
        "{}",
        translated.wgsl
    );
    assert!(!translated.compute_spirv.is_empty());
}

#[test]
fn storage_u32_and_atomic_lowes() {
    let ir = r#"
declare i32 @storage_read_u32(i32 noundef, i32 noundef, i32 noundef)
declare i32 @storage_atomic_add_u32(i32 noundef, i32 noundef, i32 noundef, i32 noundef)
declare void @storage_write_u32(i32 noundef, i32 noundef, i32 noundef, i32 noundef)
define dso_local void @cs_main(i32 noundef %id) unnamed_addr #1 {
start:
  %c = call i32 @storage_read_u32(i32 0, i32 4, i32 0)
  %slot = call i32 @storage_atomic_add_u32(i32 0, i32 3, i32 1, i32 1)
  call void @storage_write_u32(i32 0, i32 2, i32 %slot, i32 %c)
  ret void
}
"#;
    let translated = translate(ir).expect("u32/atomic");
    assert!(translated.wgsl.contains("atomic"), "{}", translated.wgsl);
    assert!(
        translated.wgsl.contains("storage_0_2_"),
        "{}",
        translated.wgsl
    );
}

#[test]
fn uniform_f32_array_lowes_to_lane_struct() {
    let ir = r#"
declare float @uniform_read_f32(i32 noundef, i32 noundef, i32 noundef, i32 noundef)
declare void @storage_write_f32(i32 noundef, i32 noundef, i32 noundef, float noundef)
define dso_local void @cs_main(i32 noundef %id) unnamed_addr #1 {
start:
  %v = call float @uniform_read_f32(i32 0, i32 0, i32 24, i32 %id)
  call void @storage_write_f32(i32 0, i32 2, i32 %id, float %v)
  ret void
}
"#;
    let translated = translate(ir).expect("uniform");
    assert!(
        translated.wgsl.contains("uniform_0_0_"),
        "{}",
        translated.wgsl
    );
    assert!(translated.wgsl.contains("a["), "{}", translated.wgsl);
    assert!(translated.wgsl.contains(".v"), "{}", translated.wgsl);
    assert!(!translated.compute_spirv.is_empty());
}

#[test]
fn vec4_copy_lane_read_and_len_lower() {
    let ir = r#"
declare i32 @storage_len_u32x4(i32 noundef, i32 noundef)
declare i32 @storage_read_u32_lane(i32 noundef, i32 noundef, i32 noundef, i32 noundef)
declare void @storage_copy_u32x4(i32 noundef, i32 noundef, i32 noundef, i32 noundef, i32 noundef, i32 noundef)
define dso_local noundef float @cs_main(i32 noundef %id) unnamed_addr #1 {
start:
  %len = call i32 @storage_len_u32x4(i32 0, i32 1)
  %word = call i32 @storage_read_u32_lane(i32 0, i32 1, i32 %id, i32 3)
  %value = bitcast i32 %word to float
  %ok = icmp ult i32 %id, %len
  br i1 %ok, label %copy, label %done

copy:
  call void @storage_copy_u32x4(i32 0, i32 1, i32 %id, i32 0, i32 2, i32 %id)
  br label %done

done:
  %result = phi float [ 0.000000e+00, %start ], [ %value, %copy ]
  ret float %result
}
"#;
    let translated = translate(ir).expect("vec4 ABI");
    assert!(
        translated.wgsl.contains("arrayLength"),
        "{}",
        translated.wgsl
    );
    assert!(
        translated.wgsl.contains("bitcast<f32>"),
        "{}",
        translated.wgsl
    );
    assert!(
        translated.wgsl.contains("storage_0_1_"),
        "{}",
        translated.wgsl
    );
    assert!(!translated.compute_spirv.is_empty());
}

#[test]
fn vec4_scalar_write_lowers_to_one_store() {
    let ir = r#"
declare void @storage_write_u32x4(i32 noundef, i32 noundef, i32 noundef, i32 noundef, i32 noundef, i32 noundef, i32 noundef)
define dso_local void @cs_main(i32 noundef %id) unnamed_addr #1 {
start:
  %x = and i32 %id, 7
  call void @storage_write_u32x4(i32 0, i32 2, i32 %id, i32 %x, i32 %x, i32 %x, i32 %x)
  ret void
}
"#;
    let translated = translate(ir).expect("vec4 scalar write");
    assert!(
        translated.wgsl.contains("storage_0_2_"),
        "{}",
        translated.wgsl
    );
    assert!(translated.wgsl.contains("vec4<u32>"), "{}", translated.wgsl);
    assert!(!translated.compute_spirv.is_empty());
}

#[test]
fn uniform_field_uses_place_fields_layout() {
    use ornis_gpu_abi::{TYPE_TAG_F32, TYPE_TAG_U32, TYPE_TAG_VEC3};
    // vec3 at 0, f32 at 12, u32 at 16 (uniform span 32).
    let structs: &[&[u8]] = &[&[TYPE_TAG_VEC3, TYPE_TAG_F32, TYPE_TAG_U32]];
    let translated = translate_with_types(UNIFORM_FIELD_IR, structs).expect("uniform fields");
    assert!(
        translated.wgsl.contains("uniform_struct_0_0_"),
        "{}",
        translated.wgsl
    );
    assert!(translated.wgsl.contains("vec3<f32>"), "{}", translated.wgsl);
    assert!(translated.wgsl.contains("f1_: f32"), "{}", translated.wgsl);
    assert!(translated.wgsl.contains("f2_: u32"), "{}", translated.wgsl);
    assert!(!translated.compute_spirv.is_empty());
}

#[test]
fn uniform_field_requires_types_metadata() {
    assert!(translate(UNIFORM_FIELD_IR).is_err());
}

#[test]
fn uniform_field_rejects_type_mismatch() {
    use ornis_gpu_abi::TYPE_TAG_VEC3;
    // Field 1 is declared as vec3 but read through uniform_field_f32.
    let structs: &[&[u8]] = &[&[TYPE_TAG_VEC3, TYPE_TAG_VEC3, TYPE_TAG_VEC3]];
    assert!(translate_with_types(UNIFORM_FIELD_IR, structs).is_err());
}

const KERNEL_RS: &str = r#"
#![no_std]
#![no_main]
use core::panic::PanicInfo;
#[panic_handler]
fn panic(_: &PanicInfo) -> ! { core::arch::wasm32::unreachable() }
#[no_mangle]
pub extern "C" fn cs_main(id: u32) -> f32 {
    let mut x = (id as f32) * 2.0 + 1.0;
    let mut i = 0u32;
    while i < 4 {
        x = x * x + 1.0;
        i += 1;
    }
    (if x < 10.0 { x } else { 0.0 }) + x
}
"#;

/// Compile a `no_std` kernel with `rustc --emit=llvm-ir`; skip when the
/// wasm32 target is missing (CI without the target still passes).
fn compile_ir(source: &str) -> Option<String> {
    compile_ir_opt(source, "3")
}

/// Same as [`compile_ir`] with an explicit `opt-level`. `s` keeps dynamic
/// loops structured instead of fully unrolling them at `opt-level=3`.
/// Compile a workspace shader crate the way `xtask build-shaders` does.
///
/// The kernel depends on `ornis-gpu-shader`, so a lone `rustc` of its source
/// cannot see the SDK. The IR goes to an explicit, unique path: the emit path
/// is part of cargo's fingerprint, so rustc always runs and always writes it,
/// and the test never has to guess which `.ll` in `deps` is current.
fn compile_package(package: &str) -> String {
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let root = manifest
        .parent()
        .and_then(|path| path.parent())
        .expect("workspace root");
    let ll = std::env::temp_dir().join(format!("llvm2gpu-e2e-{package}-{}.ll", std::process::id()));
    let ll = unique_ir_path(&ll);
    cargo_rustc_llvm_ir(root, package, &ll);
    assert!(
        ll.exists(),
        "cargo produced no LLVM IR for {package} at {}",
        ll.display()
    );
    let text = std::fs::read_to_string(&ll)
        .unwrap_or_else(|error| panic!("read {}: {error}", ll.display()));
    let _ = std::fs::remove_file(&ll);
    text
}

/// Adds a per-run suffix so cargo cannot reuse an earlier build of this crate.
fn unique_ir_path(base: &std::path::Path) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::SystemTime::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos())
        .unwrap_or_default();
    let stem = base
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or("kernel");
    base.with_file_name(format!("{stem}-{nanos}.ll"))
}

/// Strip the coverage and cache environment from a nested `wasm32` build.
///
/// The list and the flag stripping live in `ornis-gpu-abi` next to the other
/// nested builds (`xtask`, the testkit, `abi_parity`), so all of them remove the
/// same variables. `cargo llvm-cov` instruments through its own wrapper, not
/// only through `RUSTFLAGS`, and wasm32 has no `profiler_builtins`.
fn without_coverage(command: &mut Command) -> &mut Command {
    ornis_gpu_abi::coverage::scrub(command);
    command
}

/// Runs `cargo rustc` and asks rustc to emit LLVM IR at `ll`.
/// LLVM IR of the workspace `libm`, compiled on its own.
///
/// `cargo rustc -p libm` uses the lockfile version. The shader closure no
/// longer contains `powf`'s software body: #297 replaces that call with a
/// WGSL builtin, so a test of the body has to compile the crate directly.
///
/// Returns `None` only when the `wasm32` target is missing.
fn compile_libm_ir() -> Option<String> {
    if !ornis_gpu_abi::coverage::wasm32_installed() {
        assert!(
            !ornis_gpu_abi::coverage::wasm32_required(),
            "ORNIS_REQUIRE_GPU/ORNIS_REQUIRE_WASM is set but the wasm32-unknown-unknown \
             target is not installed, so libm cannot be compiled; \
             run `rustup target add wasm32-unknown-unknown`"
        );
        eprintln!("SKIPPED (wasm32 target missing)");
        return None;
    }
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let root = manifest
        .parent()
        .and_then(|path| path.parent())
        .expect("workspace root");
    let scratch = ScratchDir::new("libm");
    let ll = scratch.path().join("libm.ll");
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let mut command = Command::new(&cargo);
    without_coverage(&mut command);
    let status = command
        .current_dir(root)
        .env("CARGO_TARGET_DIR", scratch.path().join("target"))
        .env("CARGO_BUILD_RUSTC_WRAPPER", "/usr/bin/env")
        .args(["rustc", "-p", "libm"])
        .args([
            "--target",
            "wasm32-unknown-unknown",
            "--release",
            "--",
            "-C",
            "opt-level=1",
            "-C",
            "panic=abort",
            "-C",
            "target-cpu=mvp",
            "-C",
            "codegen-units=1",
        ])
        .arg(format!("--emit=llvm-ir={}", ll.display()))
        .status()
        .unwrap_or_else(|error| panic!("spawn cargo rustc -p libm: {error}"));
    assert!(status.success(), "cargo rustc -p libm failed");
    Some(
        std::fs::read_to_string(&ll)
            .unwrap_or_else(|error| panic!("read {}: {error}", ll.display())),
    )
}

fn cargo_rustc_llvm_ir(root: &std::path::Path, package: &str, ll: &std::path::Path) {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let mut command = Command::new(cargo);
    without_coverage(&mut command);
    let status = command
        .current_dir(root)
        .env("CARGO_BUILD_RUSTC_WRAPPER", "/usr/bin/env")
        .args([
            "rustc",
            "-p",
            package,
            "--target",
            "wasm32-unknown-unknown",
            "--release",
            "--",
            "-C",
            "opt-level=1",
            "-C",
            "panic=abort",
            "-C",
            "target-cpu=mvp",
            "-C",
            "codegen-units=1",
        ])
        .arg(format!("--emit=llvm-ir={}", ll.display()))
        .status()
        .unwrap_or_else(|error| panic!("spawn cargo rustc -p {package}: {error}"));
    assert!(status.success(), "cargo rustc -p {package} failed");
}

/// The mangled name `ir` defines for the libm function whose symbol ends with
/// `suffix` (for example `4expf4expf`).
fn defined_symbol(ir: &str, suffix: &str) -> String {
    ir.lines()
        .filter_map(|line| line.strip_prefix("define "))
        .filter_map(|rest| rest.split_once('@'))
        .filter_map(|(_, tail)| tail.split_once('('))
        .map(|(name, _)| name)
        .find(|name| name.contains(suffix))
        .unwrap_or_else(|| panic!("the IR defines no symbol containing {suffix}"))
        .to_string()
}

fn compile_ir_opt(source: &str, opt: &str) -> Option<String> {
    compile_ir_opt_kind(source, opt, false)
}

fn compile_ir_opt_kind(source: &str, opt: &str, library: bool) -> Option<String> {
    let dir = std::env::temp_dir().join(format!(
        "llvm2gpu-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .ok()?
            .as_nanos()
    ));
    std::fs::create_dir_all(&dir).ok()?;
    let rs_path = dir.join("kernel.rs");
    let ll_path = dir.join("kernel.ll");
    std::fs::write(&rs_path, source).ok()?;
    let mut command = Command::new("rustc");
    without_coverage(&mut command);
    let out = command
        .args([
            "--target",
            "wasm32-unknown-unknown",
            "-C",
            &format!("opt-level={opt}"),
            "-C",
            "panic=abort",
            "-C",
            "target-cpu=mvp",
            "--emit=llvm-ir",
        ])
        .args(
            library
                .then_some(["--edition", "2024"])
                .into_iter()
                .flatten(),
        )
        .args(
            library
                .then_some(["--crate-type", "lib"])
                .into_iter()
                .flatten(),
        )
        .arg(&rs_path)
        .arg("--out-dir")
        .arg(&dir)
        .output()
        .ok()?;
    if !out.status.success() {
        eprintln!(
            "rustc failed (maybe missing target): {}",
            String::from_utf8_lossy(&out.stderr)
        );
        return None;
    }
    let ll_file = dir.join("kernel.ll");
    let ll_file = if ll_file.exists() {
        ll_file
    } else {
        // rustc names it after source file stem.
        dir.join("kernel").with_extension("ll")
    };
    let _ = ll_path;
    let text = std::fs::read_to_string(ll_file).ok()?;
    // Keep dir for debugging on failure.
    let _ = PathBuf::from(&dir);
    Some(text)
}

#[test]
fn rustc_to_llvm_ir_to_wgsl() {
    let Some(ir) = compile_ir(KERNEL_RS) else {
        eprintln!("SKIPPED (wasm32 target missing)");
        return;
    };
    let translated = translate(&ir).expect("translate rustc output");
    assert!(translated.wgsl.contains("@compute"), "{}", translated.wgsl);
    assert!(!translated.compute_spirv.is_empty());
}

/// One crate, two entry points: a vertex and a fragment stage of one pass.
const RASTER_PASS_RS: &str = r#"
#![no_std]
#![no_main]
use core::panic::PanicInfo;
#[panic_handler]
fn panic(_: &PanicInfo) -> ! { core::arch::wasm32::unreachable() }
extern "C" {
    fn vertex_index() -> u32;
    fn vertex_input_lane(location: u32, lanes: u32, lane: u32) -> f32;
    fn vertex_position(x: f32, y: f32, z: f32, w: f32);
    fn vertex_store_f32x2(location: u32, x: f32, y: f32);
    fn fragment_input_lane(location: u32, lanes: u32, lane: u32) -> f32;
    fn fragment_store_f32x4(r: f32, g: f32, b: f32, a: f32);
}
#[no_mangle]
pub extern "C" fn vs_main() {
    let index = unsafe { vertex_index() };
    let x = unsafe { vertex_input_lane(0, 2, 0) };
    let y = unsafe { vertex_input_lane(0, 2, 1) };
    unsafe {
        vertex_position(index as f32, x, y, 1.0);
        vertex_store_f32x2(0, x, y);
    }
}
#[no_mangle]
pub extern "C" fn fs_main() {
    let u = unsafe { fragment_input_lane(0, 2, 0) };
    let v = unsafe { fragment_input_lane(0, 2, 1) };
    unsafe { fragment_store_f32x4(u, v, 0.0, 1.0) };
}
"#;

/// Both entries of one crate lower into one module and share its bindings.
#[test]
fn rustc_two_raster_entries_lower_into_one_module() {
    let Some(ir) = compile_ir(RASTER_PASS_RS) else {
        eprintln!("SKIPPED (wasm32 target missing)");
        return;
    };
    let translated = translate(&ir).expect("translate both entries");
    // rustc emits the two entries in its own order; both have to be there.
    let mut entries = translated.entries.clone();
    entries.sort();
    assert_eq!(entries, ["fs_main", "vs_main"]);
    assert!(translated.wgsl.contains("@vertex"), "{}", translated.wgsl);
    assert!(
        translated.wgsl.contains("fn fs_main"),
        "{}",
        translated.wgsl
    );
    // One translation per entry still works on the same IR.
    let only = ornis_llvm2gpu::translate_entry_with_sampling(
        &ir,
        "fs_main",
        ornis_llvm2gpu::TextureSampling::SingleSample,
    )
    .expect("fragment only");
    assert_eq!(only.entries, ["fs_main"]);
    assert!(!only.wgsl.contains("@vertex"), "{}", only.wgsl);
    assert!(
        ornis_llvm2gpu::translate_entry_with_sampling(
            &ir,
            "cs_main",
            ornis_llvm2gpu::TextureSampling::SingleSample,
        )
        .is_err(),
        "a missing entry is an error, not an empty module"
    );
}

/// A `switch`-terminated block: rustc emits one for `match` on integers.
const SWITCH_IR: &str = r#"
define dso_local float @cs_main(i32 %id) {
start:
  switch i32 %id, label %other [ i32 0, label %zero i32 1, label %one i32 2, label %zero ]
zero:
  br label %merge
one:
  br label %merge
other:
  br label %merge
merge:
  %value = phi float [ 1.000000e+00, %zero ], [ 2.000000e+00, %one ], [ 3.000000e+00, %other ]
  ret float %value
}
"#;

#[test]
fn switch_lowers_to_a_naga_switch() {
    let translated = translate(SWITCH_IR).expect("switch entry");
    let wgsl = &translated.wgsl;
    assert!(wgsl.contains("switch "), "{wgsl}");
    assert!(wgsl.contains("default"), "{wgsl}");
    // The two values that share a target share one body: naga prints them as
    // one case label list.
    assert!(
        wgsl.contains("case 0u, 2u") || wgsl.contains("case 0, 2"),
        "{wgsl}"
    );
    assert!(wgsl.contains("case 1"), "{wgsl}");
}

#[test]
fn switch_lowers_through_rustc_match() {
    const MATCH_RS: &str = r#"
#![no_std]
#![no_main]
use core::panic::PanicInfo;
#[panic_handler]
fn panic(_: &PanicInfo) -> ! { core::arch::wasm32::unreachable() }
#[no_mangle]
pub extern "C" fn cs_main(id: u32) -> f32 {
    // Sparse values keep rustc on a `switch` instead of a lookup table.
    match id {
        0 => 1.0,
        10 => 2.0,
        20 | 30 => 4.0,
        _ => 0.5,
    }
}
"#;
    let Some(ir) = compile_ir_opt(MATCH_RS, "s") else {
        eprintln!("SKIPPED (wasm32 target missing)");
        return;
    };
    let translated = translate(&ir).expect("match lowers");
    assert!(translated.wgsl.contains("switch "), "{}", translated.wgsl);
    assert!(translated.wgsl.contains("20u, 30u"), "{}", translated.wgsl);
}

/// `nneg` on a `zext` is an attribute, not the operand's type.
///
/// `libm` emits `zext nneg i32 %x to i64`; reading the word after `zext` as the
/// type used to fail with `unknown llvm type nneg`.
const NNEG_WIDE_ZEXT_IR: &str = r#"
define dso_local float @cs_main(i32 %id) {
start:
  %wide = zext nneg i32 %id to i64
  %back = trunc i64 %wide to i32
  %value = sitofp i32 %back to float
  ret float %value
}
"#;

#[test]
fn a_nneg_hint_on_zext_is_skipped_not_read_as_a_type() {
    let error = translate(NNEG_WIDE_ZEXT_IR).expect_err("i64 is still outside the subset");
    let message = error.to_string();
    assert!(
        message.contains("i64"),
        "the message must name the width: {message}"
    );
    assert!(
        !message.contains("unknown llvm type nneg"),
        "`nneg` is a hint, not a type: {message}"
    );
}

const NNEG_BOOL_ZEXT_IR: &str = r#"
define dso_local float @cs_main(i32 %id) {
start:
  %is_zero = icmp eq i32 %id, 0
  %zero = zext nneg i1 %is_zero to i32
  %value = uitofp i32 %zero to float
  ret float %value
}
"#;

#[test]
fn a_nneg_hint_on_a_bool_zext_still_lowers() {
    let translated = translate(NNEG_BOOL_ZEXT_IR).expect("nneg is only a hint");
    assert!(translated.wgsl.contains("select("), "{}", translated.wgsl);
}

/// `icmp` on a pointer is not the byte arithmetic the integer path accepts.
const PTR_COMPARE_IR: &str = r#"
define dso_local float @cs_main(i32 %id) {
start:
  %same = icmp eq ptr %left, %right
  %value = uitofp i1 %same to float
  ret float %value
}
"#;

#[test]
fn comparing_pointers_names_the_pointer_rule() {
    let error = translate(PTR_COMPARE_IR).expect_err("pointer identity is outside the subset");
    let message = error.to_string();
    assert!(message.contains("`icmp` on `ptr`"), "{message}");
    assert!(
        !message.contains("unknown llvm type"),
        "the pointer type is recognised: {message}"
    );
}

/// A vector comparison is not scalar; the message must name the shape, not `<4`.
const VECTOR_FCMP_IR: &str = r#"
define dso_local float @cs_main(i32 %id) {
start:
  %less = fcmp olt <4 x float> %left, %right
  %value = uitofp i1 %less to float
  ret float %value
}
"#;

#[test]
fn comparing_vectors_says_lane_by_lane() {
    let error = translate(VECTOR_FCMP_IR).expect_err("vector comparison is outside the subset");
    let message = error.to_string();
    assert!(message.contains("`fcmp` on a vector"), "{message}");
    assert!(
        !message.contains("unknown llvm type"),
        "the vector shape is named: {message}"
    );
}

/// `freeze` only promises a stable value; every value here is already stable.
const FREEZE_IR: &str = r#"
define dso_local float @cs_main(i32 %id) {
start:
  %as_float = sitofp i32 %id to float
  %stable_float = freeze float %as_float
  %stable_id = freeze i32 %id
  %next = add i32 %stable_id, 1
  %next_float = sitofp i32 %next to float
  %sum = fadd float %stable_float, %next_float
  ret float %sum
}
"#;

#[test]
fn freeze_keeps_the_value_and_lowers_to_nothing() {
    let translated = translate(FREEZE_IR).expect("freeze lowers");
    assert!(!translated.wgsl.contains("freeze"), "{}", translated.wgsl);
    let Some(outputs) = gpu_outputs(&translated) else {
        return;
    };
    for (id, got) in outputs.iter().enumerate() {
        let want = id as f32 + (id as f32 + 1.0);
        assert!(
            (got - want).abs() < 1e-6,
            "id {id}: gpu {got} expected {want}"
        );
    }
}

/// `xor i1` is a boolean xor: `x ^ true` is `!x` and `x ^ y` is `x != y`.
///
/// WGSL has no `^` on `bool`, so the bitwise lowering emitted a shader naga
/// refuses. The result branches (the `!` value) and selects (the `!=` one), so
/// both paths a bool takes are exercised.
const BOOL_XOR_IR: &str = r#"
define dso_local float @cs_main(i32 %id) {
start:
  %is_zero = icmp eq i32 %id, 0
  %in_range = icmp ult i32 %id, 3
  %not_zero = xor i1 %is_zero, true
  %either = xor i1 %is_zero, %in_range
  %either_f = select i1 %either, float 2.000000e+00, float 0.000000e+00
  br i1 %not_zero, label %nonzero, label %zero
nonzero:
  br label %merge
zero:
  br label %merge
merge:
  %neg_f = phi float [ 1.000000e+00, %nonzero ], [ 0.000000e+00, %zero ]
  %sum = fadd float %neg_f, %either_f
  ret float %sum
}
"#;

#[test]
fn boolean_xor_lowers_to_not_and_not_equal() {
    let translated = translate(BOOL_XOR_IR).expect("a boolean xor lowers");
    let wgsl = &translated.wgsl;
    assert!(
        wgsl.contains('!'),
        "the xor with true is a negation: {wgsl}"
    );
    assert!(wgsl.contains("!="), "the xor of two bools is `!=`: {wgsl}");
    assert!(!wgsl.contains('^'), "no bitwise xor is left: {wgsl}");
    let Some(outputs) = gpu_outputs(&translated) else {
        return;
    };
    // 1·!is_zero + 2·(is_zero ^ in_range), ids 0..3.
    assert_eq!(outputs, vec![0.0, 3.0, 3.0, 1.0], "{wgsl}");
}

/// A bool xor result that leaves a loop is spilled into a `bool` slot.
///
/// The spill's type comes from the defining instruction; while `xor` claimed
/// `i32`, the slot was a `u32` and storing the bool into it failed validation.
#[test]
fn a_boolean_xor_spills_out_of_a_loop_as_a_bool() {
    let ir = r#"
define dso_local float @cs_main(i32 %id) {
start:
  br label %header
header:
  %i = phi i32 [ 0, %start ], [ %next, %latch ]
  %flag = phi i1 [ false, %start ], [ %flipped, %latch ]
  %next = add i32 %i, 1
  %odd = icmp eq i32 %next, 2
  %flipped = xor i1 %flag, %odd
  %done = icmp ugt i32 %next, 3
  br i1 %done, label %exit, label %latch
latch:
  br label %header
exit:
  %value = select i1 %flipped, float 1.000000e+00, float 0.000000e+00
  ret float %value
}
"#;
    let translated = translate(ir).expect("a bool xor live out of a loop");
    assert!(translated.wgsl.contains("bool"), "{}", translated.wgsl);
    let Some(outputs) = gpu_outputs(&translated) else {
        return;
    };
    assert_eq!(outputs, vec![1.0, 1.0, 1.0, 1.0], "{}", translated.wgsl);
}

/// Integer xor keeps the bitwise operator: `i1` is the only boolean width.
#[test]
fn integer_xor_stays_bitwise() {
    let ir = r#"
define dso_local float @cs_main(i32 %id) {
start:
  %masked = xor i32 %id, 1
  %value = uitofp i32 %masked to float
  ret float %value
}
"#;
    let translated = translate(ir).expect("an integer xor lowers");
    assert!(translated.wgsl.contains('^'), "{}", translated.wgsl);
    let Some(outputs) = gpu_outputs(&translated) else {
        return;
    };
    assert_eq!(outputs, vec![1.0, 0.0, 3.0, 2.0], "{}", translated.wgsl);
}

/// LLVM narrows a bit reverse of a small index to `i24`. The translator
/// carries that width as a masked word and shifts `reverseBits` back.
const I24_BITREVERSE_IR: &str = r#"
define dso_local float @cs_main(i32 %id) {
start:
  %narrow = trunc i32 %id to i24
  %rev = call i24 @llvm.bitreverse.i24(i24 %narrow)
  %wide = zext i24 %rev to i32
  %shifted = shl i32 %wide, 8
  %as_float = uitofp i32 %shifted to float
  ret float %as_float
}
declare i24 @llvm.bitreverse.i24(i24)
"#;

#[test]
fn i24_bitreverse_matches_a_32_bit_reverse_of_a_small_index() {
    let translated = translate(I24_BITREVERSE_IR).expect("i24 bitreverse lowers");
    assert!(
        translated.wgsl.contains("reverseBits"),
        "the reverse is the WGSL builtin: {}",
        translated.wgsl
    );
    let Some(outputs) = gpu_outputs(&translated) else {
        return;
    };
    for (id, got) in outputs.iter().enumerate() {
        let expect = (id as u32).reverse_bits() as f32;
        assert_eq!(*got, expect, "id {id}");
    }
}

/// An `i8` is carried as the low byte of a zero-extended word.
///
/// `trunc` drops the upper bytes, `zext` masks to the byte and `sext` copies
/// the byte's sign bit; the arithmetic itself stays in `i32`. The four
/// invocation ids are the boundaries: `-128`, `127`, `-1` and `0`.
const I8_CASTS_IR: &str = r#"
define dso_local float @cs_main(i32 %id) {
start:
  %is_zero = icmp eq i32 %id, 0
  %is_one = icmp eq i32 %id, 1
  %is_two = icmp eq i32 %id, 2
  %tail = select i1 %is_two, i32 255, i32 0
  %mid = select i1 %is_one, i32 127, i32 %tail
  %raw = select i1 %is_zero, i32 128, i32 %mid
  %byte = trunc i32 %raw to i8
  %zero = zext i8 %byte to i32
  %sign = sext i8 %byte to i32
  %zero_float = uitofp i32 %zero to float
  %sign_float = sitofp i32 %sign to float
  %sum = fadd float %zero_float, %sign_float
  ret float %sum
}
"#;

#[test]
fn i8_values_are_carried_as_masked_words() {
    let translated = translate(I8_CASTS_IR).expect("the byte casts lower");
    assert!(
        !translated.wgsl.contains("i8"),
        "WGSL has no byte type: {}",
        translated.wgsl
    );
    assert!(
        translated.wgsl.contains("255u"),
        "the byte is kept by masking: {}",
        translated.wgsl
    );
    let Some(outputs) = gpu_outputs(&translated) else {
        return;
    };
    let boundaries = [128u32, 127, 255, 0];
    for (id, got) in outputs.iter().enumerate() {
        let byte = boundaries[id] as u8;
        let sign = (byte as i32) << 24 >> 24;
        let want = byte as f32 + sign as f32;
        assert!(
            (got - want).abs() < 1e-6,
            "id {id}: gpu {got} expected {want}"
        );
    }
}

/// `i8 -1` is the byte `0xFF`, not the `i32` word `0xFFFFFFFF`.
const I8_NEGATIVE_LITERAL_IR: &str = r#"
define dso_local float @cs_main(i32 %id) {
start:
  %odd = and i32 %id, 1
  %is_odd = icmp eq i32 %odd, 1
  %byte = select i1 %is_odd, i8 -1, i8 1
  %sign = sext i8 %byte to i32
  %zero = zext i8 %byte to i32
  %sign_float = sitofp i32 %sign to float
  %zero_float = uitofp i32 %zero to float
  %sum = fadd float %sign_float, %zero_float
  ret float %sum
}
"#;

#[test]
fn a_negative_i8_literal_is_folded_into_the_byte() {
    let translated = translate(I8_NEGATIVE_LITERAL_IR).expect("the byte select lowers");
    assert!(
        !translated.wgsl.contains("4294967295u"),
        "`i8 -1` is the byte 255, not a full i32 word: {}",
        translated.wgsl
    );
    let Some(outputs) = gpu_outputs(&translated) else {
        return;
    };
    for (id, got) in outputs.iter().enumerate() {
        let want = if id % 2 == 1 { 254.0 } else { 2.0 };
        assert!(
            (got - want).abs() < 1e-6,
            "id {id}: gpu {got} expected {want}"
        );
    }
}

const I8_ARITHMETIC_IR: &str = r#"
define dso_local float @cs_main(i32 %id) {
start:
  %byte = trunc i32 %id to i8
  %sum = add i8 %byte, 1
  %word = zext i8 %sum to i32
  %value = uitofp i32 %word to float
  ret float %value
}
"#;

#[test]
fn i8_arithmetic_names_the_widening_fix() {
    let error = translate(I8_ARITHMETIC_IR).expect_err("i8 arithmetic is outside the subset");
    let message = error.to_string();
    assert!(message.contains("`add` on `i8`"), "{message}");
    assert!(message.contains("zext"), "{message}");
}

/// The byte boundaries the float conversions have to read: `-128`, `-1`, `0`
/// and `127` (as `0x80`, `0xFF`, `0x00`, `0x7F`).
const I8_FLOAT_CONVERSION_IR: &str = r#"
define dso_local float @cs_main(i32 %id) {
start:
  %is_zero = icmp eq i32 %id, 0
  %is_one = icmp eq i32 %id, 1
  %is_two = icmp eq i32 %id, 2
  %tail = select i1 %is_two, i32 0, i32 127
  %mid = select i1 %is_one, i32 255, i32 %tail
  %raw = select i1 %is_zero, i32 128, i32 %mid
  %byte = trunc i32 %raw to i8
  %sign = sitofp i8 %byte to float
  %zero = uitofp i8 %byte to float
  %scaled = fmul float %zero, 1.000000e+03
  %sum = fadd float %sign, %scaled
  ret float %sum
}
"#;

/// A negative byte literal converts as the byte, not as its carrier word.
///
/// The literal is folded to `0xFF`; `uitofp i8 -1` is `255.0`, so a conversion
/// that reads the whole word (`4294967295.0`) fails the GPU comparison.
const I8_LITERAL_CONVERSION_IR: &str = r#"
define dso_local float @cs_main(i32 %id) {
start:
  %signed = sitofp i8 -1 to float
  %unsigned = uitofp i8 -1 to float
  %scaled = fmul float %unsigned, 1.000000e+03
  %sum = fadd float %signed, %scaled
  ret float %sum
}
"#;

#[test]
fn a_negative_byte_literal_converts_as_the_byte() {
    let translated = translate(I8_LITERAL_CONVERSION_IR).expect("the literal conversions lower");
    assert!(
        !translated.wgsl.contains("4294967295u"),
        "{}",
        translated.wgsl
    );
    let Some(outputs) = gpu_outputs(&translated) else {
        return;
    };
    assert_gpu_floats(&outputs, &[254999.0; 4], "literal");
}

/// A negative byte literal reaches a word-wide consumer as the byte.
///
/// `llvm.memset` repeats its `i8` fill across a word, so the carrier is
/// observable: `-2i8` must produce `0xFEFE_FEFE`, not `0xFFFF_FFFE`. If
/// literal folding stops masking the byte, the GPU comparison fails.
const I8_LITERAL_MEMSET_IR: &str = r#"
define dso_local float @cs_main(i32 %id) {
start:
  %buf = alloca [1 x i32], align 4
  call void @llvm.memset.p0.i32(ptr align 4 %buf, i8 -2, i32 4, i1 false)
  %word = load i32, ptr %buf, align 4
  %value = sitofp i32 %word to float
  ret float %value
}
"#;

#[test]
fn a_negative_byte_literal_fills_the_whole_word() {
    let translated = translate(I8_LITERAL_MEMSET_IR).expect("the literal fill canonicalizes");
    let Some(outputs) = gpu_outputs(&translated) else {
        return;
    };
    let want = 0xFEFE_FEFEu32 as i32 as f32;
    assert_gpu_floats(&outputs, &[want; 4], "literal memset");
}

/// `fptosi`/`fptoui` to `i8` land in the canonical byte, not a full word.
const I8_FLOAT_BACK_IR: &str = r#"
define dso_local float @cs_main(i32 %id) {
start:
  %is_zero = icmp eq i32 %id, 0
  %is_one = icmp eq i32 %id, 1
  %is_two = icmp eq i32 %id, 2
  %tail = select i1 %is_two, i32 0, i32 127
  %mid = select i1 %is_one, i32 255, i32 %tail
  %raw = select i1 %is_zero, i32 128, i32 %mid
  %byte = trunc i32 %raw to i8
  %sign = sitofp i8 %byte to float
  %zero = uitofp i8 %byte to float
  %back_signed = fptosi float %sign to i8
  %back_unsigned = fptoui float %zero to i8
  %signed_word = sext i8 %back_signed to i32
  %unsigned_word = zext i8 %back_unsigned to i32
  %signed_float = sitofp i32 %signed_word to float
  %unsigned_float = uitofp i32 %unsigned_word to float
  %scaled = fmul float %unsigned_float, 1.000000e+03
  %sum = fadd float %signed_float, %scaled
  ret float %sum
}
"#;

/// The float conversions read and land in the byte, not in its carrier word.
///
/// `0xFF` is `-1i8`, so `sitofp i8` gives `-1.0` while `uitofp i8` gives
/// `255.0`; `fptosi`/`fptoui` to `i8` return the same bytes. Reading or
/// returning the whole word shows up in the GPU results below.
#[test]
fn byte_float_conversions_keep_the_byte_width() {
    let cases = [
        ("sitofp/uitofp", I8_FLOAT_CONVERSION_IR),
        ("fptosi/fptoui", I8_FLOAT_BACK_IR),
    ];
    let mut translated = Vec::new();
    for (case, ir) in cases {
        let module = translate(ir).expect(case);
        assert!(!module.wgsl.contains("i8"), "{case}: {}", module.wgsl);
        translated.push((case, module));
    }
    for (case, module) in translated {
        let Some(outputs) = gpu_outputs(&module) else {
            continue;
        };
        let want = [127872.0, 254999.0, 0.0, 127127.0];
        assert_gpu_floats(&outputs, &want, case);
    }
}

/// Out-of-range float-to-byte conversions wrap into the canonical byte.
///
/// LLVM makes an out-of-range `fptosi`/`fptoui` poison, so wrapping is a
/// valid lowering: `300.0` → `44`, `-200.0` → `56`, unsigned `300.0` →
/// `44`, `-129.0` → `127`. Each result must still be a masked byte.
const I8_FLOAT_OVERFLOW_IR: &str = r#"
define dso_local float @cs_main(i32 %id) {
start:
  %is_zero = icmp eq i32 %id, 0
  %is_one = icmp eq i32 %id, 1
  %is_two = icmp eq i32 %id, 2
  %signed_high = fptosi float 3.000000e+02 to i8
  %signed_low = fptosi float -2.000000e+02 to i8
  %unsigned_high = fptoui float 3.000000e+02 to i8
  %signed_negative = fptosi float -1.290000e+02 to i8
  %zero_or_negative = select i1 %is_zero, i8 %signed_high, i8 %signed_negative
  %one_or_zero = select i1 %is_one, i8 %signed_low, i8 %zero_or_negative
  %two_or_rest = select i1 %is_two, i8 %unsigned_high, i8 %one_or_zero
  %word = zext i8 %two_or_rest to i32
  %value = uitofp i32 %word to float
  ret float %value
}
"#;

#[test]
fn byte_float_conversions_wrap_out_of_range_values() {
    let translated = translate(I8_FLOAT_OVERFLOW_IR).expect("out-of-range conversions lower");
    assert!(!translated.wgsl.contains("i8"), "{}", translated.wgsl);
    let Some(outputs) = gpu_outputs(&translated) else {
        return;
    };
    let want = [44.0, 56.0, 44.0, 127.0];
    for value in &outputs {
        assert!((0.0..=255.0).contains(value), "not a byte: {value}");
    }
    assert_gpu_floats(&outputs, &want, "overflow");
}

/// The byte instructions the subset refuses, and the rule each error names.
const I8_REJECTIONS: &[(&str, &str, &str)] = &[
    (
        "icmp",
        r#"
define dso_local float @cs_main(i32 %id) {
start:
  %byte = trunc i32 %id to i8
  %same = icmp eq i8 %byte, %byte
  %value = uitofp i1 %same to float
  ret float %value
}
"#,
        "`icmp` on `i8`",
    ),
    (
        "shl",
        r#"
define dso_local float @cs_main(i32 %id) {
start:
  %byte = trunc i32 %id to i8
  %shifted = shl i8 %byte, 1
  %value = uitofp i8 %shifted to float
  ret float %value
}
"#,
        "`shl` on `i8`",
    ),
    (
        "sdiv",
        r#"
define dso_local float @cs_main(i32 %id) {
start:
  %byte = trunc i32 %id to i8
  %quotient = sdiv i8 %byte, 2
  %value = uitofp i8 %quotient to float
  ret float %value
}
"#,
        "`sdiv` on `i8`",
    ),
    (
        "load",
        r#"
define dso_local float @cs_main(i32 %id) {
start:
  %p = alloca i32
  %value = load i8, ptr %p
  %flat = uitofp i8 %value to float
  ret float %flat
}
"#,
        "`load i8`",
    ),
    (
        "store",
        r#"
define dso_local float @cs_main(i32 %id) {
start:
  %p = alloca i32
  store i8 1, ptr %p
  ret float 0.000000e+00
}
"#,
        "`store i8`",
    ),
];

#[test]
fn byte_operations_name_the_widening_fix() {
    for (case, ir, want) in I8_REJECTIONS {
        let error = translate(ir).expect_err(case);
        assert!(error.to_string().contains(want), "{case}: {error}");
    }
}

#[test]
fn float_conversions_reject_a_wide_integer_by_name() {
    let cases = [
        (
            "sitofp",
            r#"
define dso_local float @cs_main(i32 %id) {
start:
  %wide = sitofp i64 %id to float
  ret float %wide
}
"#,
        ),
        (
            "fptosi",
            r#"
define dso_local float @cs_main(i32 %id) {
start:
  %float = sitofp i32 %id to float
  %wide = fptosi float %float to i64
  ret float %float
}
"#,
        ),
    ];
    for (case, ir) in cases {
        let error = translate(ir).expect_err(case);
        let message = error.to_string();
        assert!(message.contains("`i64`"), "{case}: {message}");
        assert!(message.contains("32-bit word"), "{case}: {message}");
    }
}

/// `llvm.scmp`/`llvm.ucmp` turn a comparison into `-1`, `0` or `1`.
///
/// `libm`'s `powf` starts with `call i8 @llvm.scmp.i8.i32` and switches on the
/// result, so both the intrinsic and the `i8` result have to lower.
const SCMP_IR: &str = r#"
define dso_local float @cs_main(i32 %id) {
start:
  %a = add i32 %id, -1
  %signed = call i8 @llvm.scmp.i8.i32(i32 %a, i32 0)
  %unsigned = call i8 @llvm.ucmp.i8.i32(i32 %a, i32 0)
  %signed_word = sext i8 %signed to i32
  %unsigned_word = zext i8 %unsigned to i32
  %signed_float = sitofp i32 %signed_word to float
  %unsigned_float = uitofp i32 %unsigned_word to float
  %scaled = fmul float %unsigned_float, 1.000000e+02
  %sum = fadd float %signed_float, %scaled
  ret float %sum
}
"#;

#[test]
fn scmp_and_ucmp_produce_minus_one_zero_or_one() {
    let translated = translate(SCMP_IR).expect("the sign comparisons lower");
    assert!(
        translated.wgsl.contains("select("),
        "the sign result is two selects: {}",
        translated.wgsl
    );
    let Some(outputs) = gpu_outputs(&translated) else {
        return;
    };
    for (id, got) in outputs.iter().enumerate() {
        let a = id as i32 - 1;
        let signed = a.signum() as f32;
        // `ucmp` reads the same bits unsigned: `-1` is the largest word.
        let unsigned = if (a as u32) > 0 { 1.0 } else { 0.0 };
        let want = signed + unsigned * 100.0;
        assert!(
            (got - want).abs() < 1e-6,
            "id {id}: gpu {got} expected {want}"
        );
    }
}

/// A `switch` on an `i8` selector, as `libm`'s `powf` emits for the sign.
const SWITCH_I8_IR: &str = r#"
define dso_local float @cs_main(i32 %id) {
start:
  %biased = add i32 %id, 255
  %byte = trunc i32 %biased to i8
  switch i8 %byte, label %other [ i8 -1, label %negative i8 0, label %zero i8 1, label %one ]
negative:
  br label %merge
zero:
  br label %merge
one:
  br label %merge
other:
  br label %merge
merge:
  %value = phi float [ 1.000000e+00, %negative ], [ 2.000000e+00, %zero ], [ 3.000000e+00, %one ], [ 4.000000e+00, %other ]
  ret float %value
}
"#;

#[test]
fn switch_on_an_i8_selector_masks_the_case_values() {
    let translated = translate(SWITCH_I8_IR).expect("the byte switch lowers");
    assert!(
        translated.wgsl.contains("case 255"),
        "`i8 -1` is the byte 255: {}",
        translated.wgsl
    );
    let Some(outputs) = gpu_outputs(&translated) else {
        return;
    };
    for (id, got) in outputs.iter().enumerate() {
        let want = id as f32 + 1.0;
        assert!(
            (got - want).abs() < 1e-6,
            "id {id}: gpu {got} expected {want}"
        );
    }
}

/// A `switch` whose every arm returns has no merge block; the `switch`
/// itself is terminal, which is how `libm`'s `powf` ends one of its own.
const TERMINAL_SWITCH_IR: &str = r#"
define dso_local float @cs_main(i32 %id) {
start:
  switch i32 %id, label %other [ i32 0, label %zero i32 1, label %one ]
zero:
  ret float 1.000000e+00
one:
  ret float 2.000000e+00
other:
  ret float 3.000000e+00
}
"#;

#[test]
fn a_switch_whose_arms_all_return_is_terminal() {
    let translated = translate(TERMINAL_SWITCH_IR).expect("the terminal switch lowers");
    let Some(outputs) = gpu_outputs(&translated) else {
        return;
    };
    for (id, got) in outputs.iter().enumerate() {
        let want = match id {
            0 => 1.0,
            1 => 2.0,
            _ => 3.0,
        };
        assert!(
            (got - want).abs() < 1e-6,
            "id {id}: gpu {got} expected {want}"
        );
    }
}

const LOOP_KERNEL_RS: &str = r#"
#![no_std]
#![no_main]
use core::panic::PanicInfo;
#[panic_handler]
fn panic(_: &PanicInfo) -> ! { core::arch::wasm32::unreachable() }
extern "C" { fn storage_read_u32(group: u32, binding: u32, index: u32) -> u32; }
#[no_mangle]
pub extern "C" fn cs_main(id: u32) -> f32 {
    let mut x = id as f32;
    let mut i = 0u32;
    let n = unsafe { storage_read_u32(0, 4, 0) };
    while i < n {
        x = x * 1.5 + 2.0;
        i += 1;
    }
    x
}
"#;

#[test]
fn rustc_dynamic_loop_to_wgsl() {
    let Some(ir) = compile_ir_opt(LOOP_KERNEL_RS, "s") else {
        eprintln!("SKIPPED (wasm32 target missing)");
        return;
    };
    let translated = translate(&ir).expect("translate dynamic loop");
    assert!(translated.wgsl.contains("loop {"), "{}", translated.wgsl);
    assert!(!translated.compute_spirv.is_empty());
}

const NESTED_LOOP_KERNEL_RS: &str = r#"
#![no_std]
#![no_main]
use core::panic::PanicInfo;
#[panic_handler]
fn panic(_: &PanicInfo) -> ! { core::arch::wasm32::unreachable() }
extern "C" {
    fn storage_read_f32(group: u32, binding: u32, index: u32) -> f32;
}
#[no_mangle]
pub extern "C" fn cs_main(id: u32) -> f32 {
    let mut acc = 0.0f32;
    let mut i = 0u32;
    while i < id {
        let mut j = 0u32;
        while j < id {
            // A call stops rustc from unrolling the inner loop at opt-level 1.
            acc += unsafe { storage_read_f32(0, 0, j) };
            j += 1;
        }
        i += 1;
    }
    acc
}
"#;

#[test]
fn rustc_gtao_arc_to_wgsl() {
    let Some(ir) = compile_ir_opt(GTAO_ARC_KERNEL_RS, "1") else {
        eprintln!("SKIPPED (wasm32 target missing)");
        return;
    };
    let translated = translate(&ir).expect("gtao arc");
    assert!(translated.wgsl.contains("cos("), "{}", translated.wgsl);
    assert!(translated.wgsl.contains("sin("), "{}", translated.wgsl);
}

#[test]
fn rustc_gtao_horizon_march_to_wgsl() {
    let ir = compile_package("ornis-gpu-gtao");
    let translated = translate_with_meta(&ir).expect("gtao horizon march failed");
    assert!(translated.wgsl.contains("@fragment"), "{}", translated.wgsl);
    assert!(
        translated.wgsl.contains("@builtin(position)"),
        "{}",
        translated.wgsl
    );
    assert!(
        translated.wgsl.contains("texture_depth_2d"),
        "{}",
        translated.wgsl
    );
    assert!(
        translated.wgsl.contains("texture_2d<f32>"),
        "{}",
        translated.wgsl
    );
    for needle in [
        "textureLoad(",
        "dot(vec2",
        "acos(",
        "cross(",
        "normalize(",
        "loop",
        "var<uniform>",
        "@location(0)",
    ] {
        assert!(
            translated.wgsl.contains(needle),
            "{needle}\n{}",
            translated.wgsl
        );
    }
}

#[test]
fn rustc_histogram_to_wgsl() {
    let ir = compile_package("ornis-gpu-histogram");
    let translated = translate_with_meta(&ir).expect("histogram");
    for needle in [
        "textureLoad(",
        "texture_2d<f32>",
        "log2(",
        "workgroupBarrier()",
        "atomicStore(",
        "atomicLoad(",
        "atomicAdd(",
        "local_invocation_index",
        "global_invocation_id",
    ] {
        assert!(
            translated.wgsl.contains(needle),
            "{needle}\n{}",
            translated.wgsl
        );
    }
}

#[test]
fn shader_kernels_do_not_declare_extern_imports() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    for relative in [
        "../gpu-histogram/src/lib.rs",
        "../gpu-adapt/src/lib.rs",
        "../gpu-gtao/src/lib.rs",
    ] {
        let source = std::fs::read_to_string(root.join(relative))
            .unwrap_or_else(|error| panic!("read {relative}: {error}"));
        assert!(
            !source.contains("extern \"C\" {"),
            "{relative} declares an import; add the operation to ornis-gpu-shader instead"
        );
    }
}

#[test]
fn rustc_adapt_to_wgsl() {
    let ir = compile_package("ornis-gpu-adapt");
    let translated = translate_with_meta(&ir).expect("adapt");
    for needle in [
        "exp2(",
        "log2(",
        "array<u32, 256>",
        "var<workgroup>",
        "@workgroup_size(1, 1, 1)",
        "loop {",
    ] {
        assert!(
            translated.wgsl.contains(needle),
            "{needle}\n{}",
            translated.wgsl
        );
    }
}

const GTAO_ARC_KERNEL_RS: &str = r#"
#![no_std]
#![no_main]
use core::panic::PanicInfo;
#[panic_handler]
fn panic(_: &PanicInfo) -> ! { core::arch::wasm32::unreachable() }
extern "C" {
    fn gpu_cos(value: f32) -> f32;
    fn gpu_sin(value: f32) -> f32;
}
#[no_mangle]
pub extern "C" fn cs_main(id: u32) -> f32 {
    // XeGTAO cosine-weighted arc, the same closed form as `gtao_arc`.
    // `no_std` has no `f32::cos`, so the kernel calls the imports the
    // translator already lowers to WGSL `cos` / `sin`.
    let horizon = (id as f32) * 0.01;
    let normal = 0.0f32;
    let two_h = 2.0 * horizon;
    unsafe { 0.25 * (-gpu_cos(two_h - normal) + gpu_cos(normal) + two_h * gpu_sin(normal)) }
}
"#;

#[test]
fn rustc_nested_loop_to_wgsl() {
    let Some(ir) = compile_ir_opt(NESTED_LOOP_KERNEL_RS, "1") else {
        eprintln!("SKIPPED (wasm32 target missing)");
        return;
    };
    let translated = translate(&ir).expect("translate nested rustc loop");
    assert!(
        translated.wgsl.matches("loop {").count() >= 2,
        "{}",
        translated.wgsl
    );
}

/// Screen quad from `vertex_index` alone: positions and UVs are `select`s.
const QUAD_VERTEX_IR: &str = r#"
declare i32 @vertex_index()
declare void @vertex_position(float, float, float, float)
declare void @vertex_store_f32x2(i32, float, float)
define dso_local void @vs_main() {
start:
  %vi = call i32 @vertex_index()
  %right = icmp ugt i32 %vi, 1
  %is_one = icmp eq i32 %vi, 1
  %is_three = icmp eq i32 %vi, 3
  %top_or_bottom = select i1 %is_one, float 1.000000e+00, float -1.000000e+00
  %y = select i1 %is_three, float 1.000000e+00, float %top_or_bottom
  %x = select i1 %right, float 1.000000e+00, float -1.000000e+00
  %u = select i1 %right, float 1.000000e+00, float 0.000000e+00
  %odd_v = select i1 %is_one, float 0.000000e+00, float 1.000000e+00
  %v = select i1 %is_three, float 0.000000e+00, float %odd_v
  call void @vertex_position(float %x, float %y, float 0.000000e+00, float 1.000000e+00)
  call void @vertex_store_f32x2(i32 0, float %u, float %v)
  ret void
}
"#;

/// Fragment stage that writes the interpolated UV into the color target.
const UV_FRAGMENT_IR: &str = r#"
declare float @fragment_input_lane(i32, i32, i32)
declare void @fragment_store_location(i32, float, float, float, float)
define dso_local void @fs_main() {
start:
  %u = call float @fragment_input_lane(i32 0, i32 2, i32 0)
  %v = call float @fragment_input_lane(i32 0, i32 2, i32 1)
  call void @fragment_store_location(i32 0, float %u, float %v, float 0.000000e+00, float 1.000000e+00)
  ret void
}
"#;

/// Both raster stages translated from IR, then drawn as one pipeline.
///
/// The vertex module alone is not proof: the location the vertex stage writes
/// and the one the fragment stage reads have to agree, and the clip position
/// has to land where `@builtin(vertex_index)` said it would. Reading the UV
/// back from the color target pins all three at once.
#[test]
fn translated_vertex_and_fragment_stages_draw_the_screen_uv() {
    let vs = translate(QUAD_VERTEX_IR).expect("vertex stage");
    let fs = translate(UV_FRAGMENT_IR).expect("fragment stage");
    // Two independent modules: the vertex one declares no globals, so the two
    // WGSL texts concatenate into one module with both entry points.
    let wgsl = format!("{}\n{}", vs.wgsl, fs.wgsl);
    let Some((device, queue)) = device() else {
        assert!(
            !gpu_required(),
            "ORNIS_REQUIRE_GPU is set but no wgpu device"
        );
        eprintln!("SKIPPED (no wgpu device)");
        return;
    };
    const SIZE: u32 = 8;
    let pixels = render_quad(&device, &queue, &wgsl, SIZE);
    for y in 0..SIZE {
        for x in 0..SIZE {
            let index = ((y * SIZE + x) * 4) as usize;
            let expected_u = ((x as f32 + 0.5) / SIZE as f32 * 255.0).round() as u8;
            let expected_v = ((y as f32 + 0.5) / SIZE as f32 * 255.0).round() as u8;
            assert_eq!(
                (pixels[index], pixels[index + 1], pixels[index + 2]),
                (expected_u, expected_v, 0),
                "pixel ({x}, {y})"
            );
        }
    }
}

/// Draw a `TriangleStrip` quad from `wgsl` into an `Rgba8Unorm` target.
fn render_quad(device: &wgpu::Device, queue: &wgpu::Queue, wgsl: &str, size: u32) -> Vec<u8> {
    const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("llvm2gpu raster"),
        source: wgpu::ShaderSource::Wgsl(wgsl.into()),
    });
    let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("llvm2gpu raster"),
        layout: None,
        vertex: wgpu::VertexState {
            module: &shader,
            entry_point: Some("vs_main"),
            buffers: &[],
            compilation_options: Default::default(),
        },
        fragment: Some(wgpu::FragmentState {
            module: &shader,
            entry_point: Some("fs_main"),
            targets: &[Some(wgpu::ColorTargetState {
                format: FORMAT,
                blend: None,
                write_mask: wgpu::ColorWrites::ALL,
            })],
            compilation_options: Default::default(),
        }),
        primitive: wgpu::PrimitiveState {
            topology: wgpu::PrimitiveTopology::TriangleStrip,
            ..Default::default()
        },
        depth_stencil: None,
        multisample: Default::default(),
        multiview_mask: None,
        cache: None,
    });
    let target = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("llvm2gpu target"),
        size: wgpu::Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: FORMAT,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let view = target.create_view(&wgpu::TextureViewDescriptor::default());
    let mut encoder =
        device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("enc") });
    {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("quad"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_pipeline(&pipeline);
        pass.draw(0..4, 0..1);
    }
    read_back(device, queue, encoder, &target, size)
}

/// Copy the rendered target into host memory, one unpadded RGBA row per line.
fn read_back(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    mut encoder: wgpu::CommandEncoder,
    target: &wgpu::Texture,
    size: u32,
) -> Vec<u8> {
    /// `copy_texture_to_buffer` row alignment.
    const ROW_ALIGN: u32 = 256;
    let unpadded = size * 4;
    let padded = unpadded.div_ceil(ROW_ALIGN) * ROW_ALIGN;
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("readback"),
        size: u64::from(padded * size),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture: target,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &readback,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(padded),
                rows_per_image: Some(size),
            },
        },
        wgpu::Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 1,
        },
    );
    queue.submit([encoder.finish()]);
    let data = map_bytes(device, &readback);
    let mut pixels = vec![0u8; (unpadded * size) as usize];
    for row in 0..size as usize {
        pixels[row * unpadded as usize..][..unpadded as usize]
            .copy_from_slice(&data[row * padded as usize..][..unpadded as usize]);
    }
    pixels
}

/// Map `buffer` for reading and return its contents.
fn map_bytes(device: &wgpu::Device, buffer: &wgpu::Buffer) -> Vec<u8> {
    let slice = buffer.slice(..);
    let (tx, rx) = std::sync::mpsc::channel();
    slice.map_async(wgpu::MapMode::Read, move |result| {
        let _ = tx.send(result);
    });
    let _ = device.poll(wgpu::PollType::Wait {
        submission_index: None,
        timeout: None,
    });
    rx.recv().expect("map callback").expect("map buffer");
    let data = slice.get_mapped_range().expect("mapped range");
    data.to_vec()
}

#[test]
fn llvm_ir_scalar_matches_cpu_reference_on_gpu() {
    let Some((_, outputs)) = gpu_run(KERNEL_RS) else {
        return;
    };
    for (id, actual) in outputs.iter().enumerate() {
        let expected = cpu_reference(id as u32);
        // FMA contraction differs between CPU Rust and Metal WGSL;
        // allow a few ulps, as the staged-doc prescribes.
        let diff = (actual - expected).abs();
        let scale = expected.abs().max(1.0);
        assert!(
            diff / scale < 1e-4,
            "id {id}: gpu {actual} cpu {expected} diff {diff}"
        );
    }
}

/// CPU reference: the same arithmetic as `KERNEL_RS` without the unroll.
fn cpu_reference(id: u32) -> f32 {
    let mut x = (id as f32) * 2.0 + 1.0;
    let mut i = 0u32;
    while i < 4 {
        x = x * x + 1.0;
        i += 1;
    }
    (if x < 10.0 { x } else { 0.0 }) + x
}

/// Compile `source` and translate it, or skip when the target is missing.
fn translate_source(source: &str) -> Option<ornis_llvm2gpu::Translated> {
    let ir = compile_ir(source)?;
    Some(translate(&ir).expect("translate"))
}

/// Compile `source`, translate it, and run it on the GPU.
///
/// `None` when the wasm32 target or a GPU is missing; the CI GPU shard sets
/// `ORNIS_REQUIRE_GPU`, which turns a missing device into a failure.
fn gpu_run(source: &str) -> Option<(ornis_llvm2gpu::Translated, Vec<f32>)> {
    let ir = compile_ir(source)?;
    let translated = translate(&ir).expect("translate");
    let outputs = gpu_outputs(&translated)?;
    Some((translated, outputs))
}

/// Compare the four invocation results with their expected boundary values.
fn assert_gpu_floats(outputs: &[f32], want: &[f32], case: &str) {
    assert_eq!(outputs.len(), want.len(), "{case}: invocation count");
    for (id, (got, want)) in outputs.iter().zip(want).enumerate() {
        assert!(
            (got - want).abs() < 1e-3,
            "{case} id {id}: gpu {got} expected {want}"
        );
    }
}

/// Run a translated compute entry and return the four `storage_0_0` lanes.
///
/// `None` when the host has no adapter, unless `ORNIS_REQUIRE_GPU` turns the
/// skip into a failure (the CI GPU shard sets it).
fn gpu_outputs(translated: &ornis_llvm2gpu::Translated) -> Option<Vec<f32>> {
    let Some((device, queue)) = device() else {
        assert!(
            !gpu_required(),
            "ORNIS_REQUIRE_GPU is set but no wgpu device"
        );
        eprintln!("SKIPPED (no wgpu device)");
        return None;
    };
    Some(run_compute(&device, &queue, &translated.wgsl))
}

/// Backends the GPU gates run on.
///
/// Vulkan and Metal only: the integer division gates below compare against the
/// CPU, and the GL polyfill for division by zero is not implemented by every
/// backend behind `Backends::all()` — on llvmpipe they failed for a reason that
/// has nothing to do with the translation.
const GATE_BACKENDS: wgpu::Backends = wgpu::Backends::VULKAN.union(wgpu::Backends::METAL);

/// Whether `ORNIS_REQUIRE_GPU` turns a missing GPU or wasm target into a
/// failure instead of a skip (the contract lives in
/// `ornis_gpu_abi::gpu_env`).
fn gpu_required() -> bool {
    ornis_gpu_abi::gpu_env::gpu_required()
}

fn device() -> Option<(wgpu::Device, wgpu::Queue)> {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
        backends: GATE_BACKENDS,
        flags: wgpu::InstanceFlags::empty(),
        memory_budget_thresholds: Default::default(),
        backend_options: Default::default(),
        display: None,
    });
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance,
        force_fallback_adapter: false,
        compatible_surface: None,
        apply_limit_buckets: false,
    }))
    .ok()?;
    pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        label: Some("llvm2gpu"),
        default_queue: wgpu::QueueDescriptor { label: None },
        required_features: wgpu::Features::empty(),
        required_limits: wgpu::Limits::default(),
        memory_hints: Default::default(),
        trace: Default::default(),
        experimental_features: Default::default(),
    }))
    .ok()
}

fn run_compute(device: &wgpu::Device, queue: &wgpu::Queue, wgsl: &str) -> Vec<f32> {
    run_compute_with_input(device, queue, wgsl, &[0; 4])
}

/// Configuration for dispatching a compute kernel.
struct ComputeKernelSetup<'a> {
    device: &'a wgpu::Device,
    queue: &'a wgpu::Queue,
    shader: &'a wgpu::ShaderModule,
    layout: &'a wgpu::BindGroupLayout,
    entries: &'a [wgpu::BindGroupEntry<'a>],
    source: &'a wgpu::Buffer,
    readback_size: u64,
}

/// Set up and dispatch a compute kernel: bind group, pipeline, dispatch, and readback.
fn run_compute_kernel(setup: &ComputeKernelSetup) -> Vec<u8> {
    let bind_group = setup.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: setup.layout,
        entries: setup.entries,
    });
    let pipeline_layout = setup
        .device
        .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[Some(setup.layout)],
            immediate_size: 0,
        });
    let pipeline = setup
        .device
        .create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: None,
            layout: Some(&pipeline_layout),
            module: setup.shader,
            entry_point: Some("cs_main"),
            compilation_options: Default::default(),
            cache: None,
        });
    let readback = setup.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("readback"),
        size: setup.readback_size,
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let mut encoder = setup
        .device
        .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("enc") });
    {
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("pass"),
            timestamp_writes: None,
        });
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &bind_group, &[]);
        pass.dispatch_workgroups(1, 1, 1);
    }
    encoder.copy_buffer_to_buffer(setup.source, 0, &readback, 0, setup.readback_size);
    setup.queue.submit([encoder.finish()]);
    map_bytes(setup.device, &readback)
}

/// Run a compute entry with a read-only `u32` input at binding 1.
fn run_compute_with_input(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    wgsl: &str,
    input: &[u32],
) -> Vec<f32> {
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("llvm2gpu"),
        source: wgpu::ShaderSource::Wgsl(wgsl.into()),
    });
    let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("llvm2gpu layout"),
        entries: &[
            wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::COMPUTE,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Storage { read_only: false },
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 1,
                visibility: wgpu::ShaderStages::COMPUTE,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Storage { read_only: true },
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            },
        ],
    });
    let storage = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("storage"),
        size: 4 * 4,
        usage: wgpu::BufferUsages::STORAGE
            | wgpu::BufferUsages::COPY_SRC
            | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    queue.write_buffer(&storage, 0, &[0u8; 16]);
    let input_buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("input"),
        size: 4 * input.len() as u64,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let input_bytes: Vec<u8> = input.iter().flat_map(|word| word.to_le_bytes()).collect();
    queue.write_buffer(&input_buffer, 0, &input_bytes);
    let bytes = run_compute_kernel(&ComputeKernelSetup {
        device,
        queue,
        shader: &shader,
        layout: &layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: storage.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: input_buffer.as_entire_binding(),
            },
        ],
        source: &storage,
        readback_size: 16,
    });
    let mut out = vec![0f32; 4];
    for (i, chunk) in bytes.chunks_exact(4).enumerate() {
        out[i] = f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
    }
    out
}

#[test]
fn a_vertex_entry_reads_a_flat_u32_input() {
    // Joint indices arrive as a `vec4<u32>` varying: an integer interface
    // value is flat, so each location carries one word and the entry declares
    // it from the `u32` import rather than from a float lane count.
    let ir = r#"
declare i32 @vertex_input_u32(i32)
declare void @vertex_store_u32(i32, i32)
declare void @vertex_position(float, float, float, float)
define dso_local void @vs_main() {
start:
  %joint = call i32 @vertex_input_u32(i32 6)
  call void @vertex_store_u32(i32 2, i32 %joint)
  call void @vertex_position(float 0.000000e+00, float 0.000000e+00, float 0.000000e+00, float 1.000000e+00)
  ret void
}
"#;
    let translated = translate(ir).expect("flat u32 vertex input");
    // Both sides of the interface declare the word flat: an integer varying
    // is never interpolated, in or out.
    assert!(
        translated
            .wgsl
            .contains("fn vs_main(@location(6) @interpolate(flat) in6_: u32)"),
        "{}",
        translated.wgsl
    );
    assert!(
        translated
            .wgsl
            .contains("@location(2) @interpolate(flat) o2_: u32"),
        "{}",
        translated.wgsl
    );
}

#[test]
fn a_fragment_entry_discards_an_invocation() {
    // Alpha-tested materials cut pixels out below the cutoff: the fragment
    // body branches to a `discard` and the store after the merge then never
    // runs for those pixels.
    let ir = r#"
declare void @fragment_discard()
declare void @fragment_store_f32x4(float, float, float, float)
define dso_local void @fs_main() {
start:
  %alpha = fadd float 1.000000e+00, 0.000000e+00
  %cut = fcmp olt float %alpha, 5.000000e-01
  br i1 %cut, label %drop, label %keep
drop:
  call void @fragment_discard()
  br label %merge
keep:
  br label %merge
merge:
  call void @fragment_store_f32x4(float 1.000000e+00, float 0.000000e+00, float 0.000000e+00, float %alpha)
  ret void
}
"#;
    let translated = translate(ir).expect("discard lowers");
    assert!(translated.wgsl.contains("discard;"), "{}", translated.wgsl);
    assert!(translated.wgsl.contains("if ("), "{}", translated.wgsl);
}

#[test]
fn barrier_in_uniform_control_flow_is_allowed() {
    // The condition is a uniform field, so every invocation takes the same
    // arm and the barrier is reached by the whole workgroup.
    let ir = r#"
declare void @workgroup_barrier()
declare i32 @uniform_field_u32(i32, i32, i32, i32)
declare void @storage_write_u32(i32, i32, i32, i32)
define dso_local void @cs_main(i32 noundef %id) {
start:
  %mode = call i32 @uniform_field_u32(i32 0, i32 0, i32 0, i32 0)
  %enter = icmp eq i32 %mode, 1
  br i1 %enter, label %inside, label %outside
inside:
  call void @workgroup_barrier()
  br label %merge
outside:
  br label %merge
merge:
  call void @storage_write_u32(i32 0, i32 1, i32 %id, i32 %mode)
  ret void
}
"#;
    let translated = translate_with_types(ir, &[&[2]]).expect("uniform barrier");
    assert!(
        translated.wgsl.contains("workgroupBarrier()"),
        "{}",
        translated.wgsl
    );
}

#[test]
fn barrier_in_a_uniform_loop_is_allowed() {
    // `for i in 0..4`-shaped loop: the counter is a phi of uniform values and
    // the bound came from a uniform field, so the trip count is the same for
    // every invocation.
    let ir = r#"
declare void @workgroup_barrier()
declare i32 @uniform_field_u32(i32, i32, i32, i32)
declare i32 @workgroup_load_u32(i32)
declare void @workgroup_store_u32(i32, i32)
define dso_local void @cs_main(i32 noundef %id) {
start:
  %n = call i32 @uniform_field_u32(i32 0, i32 0, i32 0, i32 1)
  br label %header
header:
  %i = phi i32 [ 0, %start ], [ %next, %latch ]
  %more = icmp ult i32 %i, %n
  br i1 %more, label %body, label %exit
body:
  call void @workgroup_store_u32(i32 0, i32 %i)
  call void @workgroup_barrier()
  %seen = call i32 @workgroup_load_u32(i32 0)
  br label %latch
latch:
  %next = add i32 %i, 1
  br label %header
exit:
  ret void
}
"#;
    let translated = translate_with_types(ir, &[&[2, 2]]).expect("uniform loop barrier");
    assert!(
        translated.wgsl.contains("workgroupBarrier()"),
        "{}",
        translated.wgsl
    );
}

#[test]
fn barrier_in_a_nonuniform_loop_is_rejected() {
    // The bound is a storage read: invocations may iterate a different number
    // of times, so a barrier inside would split the workgroup.
    let ir = r#"
declare void @workgroup_barrier()
declare i32 @storage_read_u32(i32, i32, i32)
define dso_local void @cs_main(i32 noundef %id) {
start:
  %n = call i32 @storage_read_u32(i32 0, i32 1, i32 0)
  br label %header
header:
  %i = phi i32 [ 0, %start ], [ %next, %latch ]
  %more = icmp ult i32 %i, %n
  br i1 %more, label %body, label %exit
body:
  call void @workgroup_barrier()
  br label %latch
latch:
  %next = add i32 %i, 1
  br label %header
exit:
  ret void
}
"#;
    assert!(translate(ir).is_err());
}

#[test]
fn barrier_after_a_nonuniform_break_stays_rejected() {
    // One invocation can leave the loop early, so a barrier in the loop body
    // is divergent even though the counted condition is uniform.
    let ir = r#"
declare void @workgroup_barrier()
declare i32 @uniform_field_u32(i32, i32, i32, i32)
declare i32 @storage_read_u32(i32, i32, i32)
define dso_local void @cs_main(i32 noundef %id) {
start:
  %n = call i32 @uniform_field_u32(i32 0, i32 0, i32 0, i32 1)
  br label %header
header:
  %i = phi i32 [ 0, %start ], [ %next, %latch ]
  %more = icmp ult i32 %i, %n
  br i1 %more, label %body, label %exit
body:
  %flag = call i32 @storage_read_u32(i32 0, i32 1, i32 %id)
  %stop = icmp eq i32 %flag, 0
  br i1 %stop, label %exit, label %latch
latch:
  %next = add i32 %i, 1
  call void @workgroup_barrier()
  br label %header
exit:
  ret void
}
"#;
    assert!(translate(ir).is_err());
}

/// A loop with two exits to different blocks that rejoin afterwards.
const LOOP_TWO_EXITS_IR: &str = r#"
define dso_local float @cs_main(i32 %id) {
start:
  br label %header
header:
  %i = phi i32 [ 0, %start ], [ %next, %latch ]
  %more = icmp ult i32 %i, %id
  br i1 %more, label %body, label %exit_a
body:
  %hit = icmp eq i32 %i, 3
  br i1 %hit, label %exit_b, label %latch
latch:
  %next = add i32 %i, 1
  br label %header
exit_a:
  br label %merge
exit_b:
  br label %merge
merge:
  %value = phi float [ 1.000000e+00, %exit_a ], [ 2.000000e+00, %exit_b ]
  ret float %value
}
"#;

#[test]
fn loop_with_two_exits_dispatches_on_the_selector() {
    let translated = translate(LOOP_TWO_EXITS_IR).expect("two exits");
    let wgsl = &translated.wgsl;
    assert!(wgsl.contains("var exit_id: u32;"), "{wgsl}");
    // One selector store per exit edge, and the code after the loop once.
    assert_eq!(wgsl.matches("exit_id = ").count(), 2, "{wgsl}");
    assert_eq!(wgsl.matches("value = 1f;").count(), 1, "{wgsl}");
    assert_eq!(wgsl.matches("value = 2f;").count(), 1, "{wgsl}");
    assert!(wgsl.contains("loop {"), "{wgsl}");
}

/// `break 'outer`: the inner loop's exit leaves the outer loop as well.
const BREAK_OUTER_IR: &str = r#"
define dso_local float @cs_main(i32 %id) {
start:
  br label %outer
outer:
  %i = phi i32 [ 0, %start ], [ %next_outer, %outer_latch ]
  %more_outer = icmp ult i32 %i, %id
  br i1 %more_outer, label %outer_body, label %done
outer_body:
  br label %inner
inner:
  %j = phi i32 [ 0, %outer_body ], [ %next_inner, %inner_latch ]
  %more_inner = icmp ult i32 %j, 4
  br i1 %more_inner, label %inner_body, label %inner_exit
inner_body:
  %hit = icmp eq i32 %j, 2
  br i1 %hit, label %done, label %inner_latch
inner_latch:
  %next_inner = add i32 %j, 1
  br label %inner
inner_exit:
  br label %outer_latch
outer_latch:
  %next_outer = add i32 %i, 1
  br label %outer
done:
  ret float 1.000000e+00
}
"#;

#[test]
fn break_out_of_two_loops_breaks_each_level() {
    let translated = translate(BREAK_OUTER_IR).expect("break 'outer");
    let wgsl = &translated.wgsl;
    // Two `loop` statements and a `break` for each level the edge unwinds.
    assert_eq!(wgsl.matches("loop {").count(), 2, "{wgsl}");
    assert!(wgsl.contains("exit_id ="), "{wgsl}");
}

/// A module constant table plus a local array, both indexed dynamically.
const MEMORY_RS: &str = r#"
#![no_std]
#![no_main]
use core::panic::PanicInfo;
#[panic_handler]
fn panic(_: &PanicInfo) -> ! { core::arch::wasm32::unreachable() }

static QUAD: [[f32; 4]; 4] = [
    [-1.0, -1.0, 0.0, 1.0],
    [-1.0, 1.0, 0.0, 1.0],
    [1.0, -1.0, 0.0, 1.0],
    [1.0, 1.0, 0.0, 1.0],
];

#[no_mangle]
pub extern "C" fn cs_main(id: u32) -> f32 {
    let mut acc = [0.0f32; 4];
    let mut i = 0u32;
    while i < 4 {
        acc[i as usize] = QUAD[id as usize & 3][i as usize] * 2.0;
        i += 1;
    }
    acc[0] + acc[1] + acc[2] + acc[3]
}
"#;

#[test]
fn constant_table_and_local_array_lower_through_memory() {
    let Some(translated) = translate_source(MEMORY_RS) else {
        return;
    };
    let wgsl = &translated.wgsl;
    // The constant becomes a private word array; the local array is a function
    // scope one; both are indexed by the loop counter and the invocation id.
    assert!(wgsl.contains("var<private> const_"), "{wgsl}");
    assert!(wgsl.contains("array<u32"), "{wgsl}");
    assert!(wgsl.contains("bitcast<f32>"), "{wgsl}");
}

/// Every parsed function carries its module's globals, but the helper build
/// used to leave the previous function's table in place (empty for the first
/// helper). A helper that read a constant table then failed at its
/// `getelementptr`, even though the instruction itself is supported.
#[test]
fn a_helper_indexes_a_module_constant_by_a_runtime_value() {
    let ir = r#"
@table = private unnamed_addr constant [8 x i8] c"\00\00\80?\00\00\00@", align 4

define dso_local float @lookup(i32 %i) {
start:
  %p = getelementptr inbounds float, ptr @table, i32 %i
  %v = load float, ptr %p, align 4
  ret float %v
}

define dso_local float @cs_main(i32 %id) {
start:
  %v = call float @lookup(i32 %id)
  ret float %v
}
"#;
    let translated = translate(ir).expect("a helper reads a module constant");
    assert!(
        translated.wgsl.contains("var<private> const_table"),
        "{}",
        translated.wgsl
    );
    assert!(
        translated.wgsl.contains("bitcast<f32>"),
        "{}",
        translated.wgsl
    );
    assert!(!translated.compute_spirv.is_empty());
}

/// A `[N x float]` table, the shape rustc emits for a switch lookup.
///
/// LLVM writes the elements as hexadecimal doubles or decimals, which have to
/// keep their exact bits: the table is addressed as words and the load
/// bitcasts to `f32`.
#[test]
fn a_float_constant_table_indexes_by_a_runtime_value() {
    let ir = r#"
@table = private unnamed_addr constant [2 x float] [float 0x3FE921FB60000000, float -0.000000e+00], align 4

define dso_local float @lookup(i32 %i) {
start:
  %p = getelementptr inbounds float, ptr @table, i32 %i
  %v = load float, ptr %p, align 4
  ret float %v
}

define dso_local float @cs_main(i32 %id) {
start:
  %i = and i32 %id, 1
  %v = call float @lookup(i32 %i)
  ret float %v
}
"#;
    let translated = translate(ir).expect("a helper reads a float table");
    assert!(
        translated.wgsl.contains("var<private> const_table"),
        "{}",
        translated.wgsl
    );
    assert!(
        translated.wgsl.contains("array<u32, 2>"),
        "{}",
        translated.wgsl
    );
    assert!(
        translated.wgsl.contains("1061752795u"),
        "the hex double keeps the f32 bits of pi/4: {}",
        translated.wgsl
    );
    assert!(
        translated.wgsl.contains("2147483648u"),
        "the decimal -0.0 keeps its sign bit: {}",
        translated.wgsl
    );
    assert!(
        translated.wgsl.contains("bitcast<f32>"),
        "{}",
        translated.wgsl
    );
    assert!(!translated.compute_spirv.is_empty());
}

/// A `switch` whose default arm is `unreachable`, as rustc emits for an
/// exhaustive match with no valid fallback.
///
/// The unreachable default makes the common post-dominator `EXIT`; every other
/// arm still returns through the merge, so the switch itself has to return.
/// The helper's default also needs a spelled return value because Naga rejects
/// a value-less `return` in a function with a result type.
#[test]
fn a_switch_with_an_unreachable_default_lowers_its_returning_arms() {
    let ir = r#"
define dso_local float @choose(i32 %x) {
start:
  switch i32 %x, label %bad [
    i32 0, label %zero
    i32 1, label %one
  ]
bad:
  unreachable
zero:
  br label %merge
one:
  br label %merge
merge:
  ret float 2.000000e+00
}

define dso_local float @cs_main(i32 %id) {
start:
  %v = call float @choose(i32 %id)
  ret float %v
}
"#;
    let translated = translate(ir).expect("a switch default may be unreachable");
    assert!(translated.wgsl.contains("switch"), "{}", translated.wgsl);
    assert!(
        translated.wgsl.contains("return 0f"),
        "the unreachable arm still returns a value of the result type: {}",
        translated.wgsl
    );
    assert!(!translated.compute_spirv.is_empty());
}

/// The same kernel on the GPU: the constant table and the local array have to
/// produce the value the CPU reference computes.
#[test]
fn constant_table_and_local_array_match_the_cpu_on_gpu() {
    let Some((_, outputs)) = gpu_run(MEMORY_RS) else {
        return;
    };
    let quad = [
        [-1.0f32, -1.0, 0.0, 1.0],
        [-1.0, 1.0, 0.0, 1.0],
        [1.0, -1.0, 0.0, 1.0],
        [1.0, 1.0, 0.0, 1.0],
    ];
    for (id, actual) in outputs.iter().enumerate() {
        let row = quad[id & 3];
        let expected: f32 = row.iter().map(|value| value * 2.0).sum();
        assert!(
            (actual - expected).abs() < 1e-6,
            "id {id}: gpu {actual} cpu {expected}"
        );
    }
}

/// A local array that survives `SROA`: `alloca` + dynamic `getelementptr`.
const LOCAL_ARRAY_RS: &str = r#"
#![no_std]
#![no_main]
use core::panic::PanicInfo;
#[panic_handler]
fn panic(_: &PanicInfo) -> ! { core::arch::wasm32::unreachable() }
#[no_mangle]
pub extern "C" fn cs_main(id: u32) -> f32 {
    let mut acc = [1.0f32, 2.0, 3.0, 4.0];
    let i = (id & 3) as usize;
    acc[i] = acc[i] * 2.0;
    acc[0] + acc[1] + acc[2] + acc[3] + acc[i]
}
"#;

#[test]
fn local_array_lowers_through_alloca_and_gep() {
    let Some(translated) = translate_source(LOCAL_ARRAY_RS) else {
        return;
    };
    let wgsl = &translated.wgsl;
    assert!(wgsl.contains("var acc: array<u32, 4>;"), "{wgsl}");
    assert!(wgsl.contains("bitcast<f32>"), "{wgsl}");
}

#[test]
fn local_array_matches_the_cpu_on_gpu() {
    let Some((_, outputs)) = gpu_run(LOCAL_ARRAY_RS) else {
        return;
    };
    for (id, actual) in outputs.iter().enumerate() {
        let mut acc = [1.0f32, 2.0, 3.0, 4.0];
        let i = id & 3;
        acc[i] *= 2.0;
        let expected = acc[0] + acc[1] + acc[2] + acc[3] + acc[i];
        assert!(
            (actual - expected).abs() < 1e-6,
            "id {id}: gpu {actual} cpu {expected}"
        );
    }
}

#[test]
fn unreachable_ends_the_invocation_instead_of_failing() {
    // The panic path of a kernel: LLVM calls it undefined behaviour, so the
    // translator ends the invocation there.
    let ir = r#"
define dso_local float @cs_main(i32 %id) {
start:
  %bad = icmp eq i32 %id, 0
  br i1 %bad, label %panic, label %ok
panic:
  unreachable
ok:
  ret float 1.000000e+00
}
"#;
    let translated = translate(ir).expect("unreachable path");
    assert!(translated.wgsl.contains("return;"), "{}", translated.wgsl);
}

/// A local array zeroed by `llvm.memset` and filled in a dynamic loop.
const DYNAMIC_ARRAY_RS: &str = r#"
#![no_std]
#![no_main]
use core::panic::PanicInfo;
#[panic_handler]
fn panic(_: &PanicInfo) -> ! { core::arch::wasm32::unreachable() }
extern "C" { fn storage_read_u32(group: u32, binding: u32, index: u32) -> u32; }
#[no_mangle]
pub extern "C" fn cs_main(id: u32) -> f32 {
    let mut acc = [0.0f32; 4];
    let n = unsafe { storage_read_u32(0, 1, 0) };
    let mut i = 0u32;
    while i < n {
        let slot = (i & 3) as usize;
        acc[slot] = acc[slot] + (i as f32);
        i += 1;
    }
    acc[0] + acc[1] + acc[2] + acc[3]
}
"#;

#[test]
fn memset_zeroes_a_local_array_before_a_dynamic_loop() {
    let Some(translated) = translate_source(DYNAMIC_ARRAY_RS) else {
        return;
    };
    let wgsl = &translated.wgsl;
    // `[0.0; 4]` becomes four word stores, and the loop indexes the array.
    assert!(wgsl.contains("var acc: array<u32, 4>;"), "{wgsl}");
    assert!(wgsl.contains("acc[0u] = 0u;"), "{wgsl}");
    assert!(wgsl.contains("acc[(0u + 3u)] = 0u;"), "{wgsl}");
}

/// The volatile flag of `llvm.memset`/`llvm.memcpy` is ignored, just like
/// the load/store marker.
///
/// Both intrinsics address allocas or private constants through the same
/// `MemoryBase`, so an `i1 true` argument cannot add cross-invocation ordering
/// here. The calls stay word copies; the flag must not make them unsupported.
#[test]
fn volatile_memcpy_and_memset_lower_as_plain_word_copies() {
    let ir = r#"
define dso_local void @cs_main(i32 %id) {
start:
  %a = alloca [4 x i32], align 4
  %b = alloca [4 x i32], align 4
  call void @llvm.memset.p0.i64(ptr align 4 %a, i8 0, i64 16, i1 true)
  call void @llvm.memcpy.p0.p0.i64(ptr align 4 %b, ptr align 4 %a, i64 16, i1 true)
  ret void
}
"#;
    let translated = translate(ir).expect("volatile memory intrinsics lower");
    let wgsl = &translated.wgsl;
    assert!(wgsl.contains("var a: array<u32, 4>;"), "{wgsl}");
    assert!(wgsl.contains("var b: array<u32, 4>;"), "{wgsl}");
    assert!(wgsl.contains("a[0u] = 0u;"), "{wgsl}");
    assert_eq!(
        wgsl.matches(" = a[").count(),
        4,
        "memcpy reads all four words: {wgsl}"
    );
    assert_eq!(
        wgsl.matches("b[").count(),
        4,
        "memcpy writes all four words: {wgsl}"
    );
    assert!(!translated.compute_spirv.is_empty());
}

#[test]
fn memset_zeroed_array_matches_the_cpu_on_gpu() {
    let Some(ir) = compile_ir(DYNAMIC_ARRAY_RS) else {
        eprintln!("SKIPPED (wasm32 target missing)");
        return;
    };
    let translated = translate(&ir).expect("dynamic array");
    let Some((device, queue)) = device() else {
        assert!(
            !gpu_required(),
            "ORNIS_REQUIRE_GPU is set but no wgpu device"
        );
        eprintln!("SKIPPED (no wgpu device)");
        return;
    };
    for n in [0u32, 1, 3, 4, 7, 9] {
        let outputs = run_compute_with_input(&device, &queue, &translated.wgsl, &[n, 0, 0, 0]);
        for (id, actual) in outputs.iter().enumerate() {
            let mut acc = [0.0f32; 4];
            for i in 0..n {
                let slot = (i & 3) as usize;
                acc[slot] += i as f32;
            }
            let expected = acc.iter().sum::<f32>();
            assert!(
                (actual - expected).abs() < 1e-5,
                "n {n} id {id}: gpu {actual} cpu {expected}"
            );
        }
    }
}

/// Two helpers the entry calls; `#[inline(never)]` keeps them as calls.
const HELPER_RS: &str = r#"
#![no_std]
#![no_main]
use core::panic::PanicInfo;
#[panic_handler]
fn panic(_: &PanicInfo) -> ! { core::arch::wasm32::unreachable() }

#[inline(never)]
fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

#[inline(never)]
fn square(x: f32) -> f32 {
    x * x
}

#[no_mangle]
pub extern "C" fn cs_main(id: u32) -> f32 {
    let t = (id & 3) as f32 * 0.25;
    square(lerp(1.0, 9.0, t))
}
"#;

#[test]
fn helper_functions_lower_into_module_functions() {
    let Some(translated) = translate_source(HELPER_RS) else {
        return;
    };
    let wgsl = &translated.wgsl;
    // Two `fn`s before the entry and two calls in its body.
    assert_eq!(wgsl.matches("-> f32 {").count(), 2, "{wgsl}");
    assert_eq!(wgsl.matches("lerp(").count(), 2, "{wgsl}");
    assert!(wgsl.contains("square("), "{wgsl}");
    assert!(wgsl.contains("fn cs_main"), "{wgsl}");
}

/// `unreachable` outside a `switch` is the same panic path as its default.
///
/// A helper with a result type has to return a value from every path Naga
/// sees, so the panic block returns the result type's zero. The path itself is
/// undefined behaviour in LLVM; the point is that the helper still lowers and
/// validates instead of failing with a value-less return.
#[test]
fn a_helper_unreachable_outside_switch_returns_a_zero() {
    let ir = r#"
define dso_local float @guarded(i32 %x) {
start:
  %bad = icmp slt i32 %x, 0
  br i1 %bad, label %panic, label %ok
panic:
  unreachable
ok:
  ret float 1.000000e+00
}

define dso_local float @cs_main(i32 %id) {
start:
  %v = call float @guarded(i32 %id)
  ret float %v
}
"#;
    let translated = translate(ir).expect("a helper panic block returns its zero");
    let wgsl = &translated.wgsl;
    assert!(
        wgsl.contains("return 0f"),
        "the panic block returns the result type's zero: {wgsl}"
    );
    assert!(wgsl.contains("fn guarded("), "{wgsl}");
    let main_start = wgsl.find("fn cs_main(").expect("cs_main is emitted");
    let main_rest = &wgsl[main_start..];
    let main_end = main_rest[1..]
        .find("\nfn ")
        .map_or(main_rest.len(), |offset| offset + 1);
    let main = &main_rest[..main_end];
    let call = main
        .lines()
        .find(|line| line.contains("= guarded("))
        .expect("cs_main calls guarded");
    let result = call
        .split('=')
        .next()
        .and_then(|lhs| lhs.trim().strip_prefix("let "))
        .expect("the call result is bound to a name");
    let stored = format!("= {result};");
    let returned = format!("return {result};");
    assert!(
        main.lines()
            .any(|line| line.trim_end().ends_with(&stored) || line.trim() == returned),
        "cs_main uses the helper result: {main}"
    );
    assert!(!translated.compute_spirv.is_empty());
}

/// A helper returning `i1` lowers as a WGSL `bool`.
///
/// `libm`'s `Float::biteq` is such a helper; without a bool result type the
/// translator skipped it, and `atan2f` could not call the skipped helper.
#[test]
fn a_helper_returning_i1_lowers_as_a_wgsl_bool() {
    let ir = r#"
define dso_local i1 @same(float %a, float %b) {
start:
  %ai = bitcast float %a to i32
  %bi = bitcast float %b to i32
  %eq = icmp eq i32 %ai, %bi
  ret i1 %eq
}

define dso_local float @cs_main(i32 %id) {
start:
  %x = uitofp i32 %id to float
  %same = call i1 @same(float %x, float 1.000000e+00)
  %v = select i1 %same, float 1.000000e+00, float 0.000000e+00
  ret float %v
}
"#;
    let translated = translate(ir).expect("an i1 helper lowers");
    assert!(translated.wgsl.contains("fn same("), "{}", translated.wgsl);
    assert!(translated.wgsl.contains("-> bool"), "{}", translated.wgsl);
    assert!(!translated.compute_spirv.is_empty());
}

/// A helper accepts `i1` as a parameter, the same bool mapping used for its
/// result.
#[test]
fn a_helper_accepting_i1_lowers_as_a_wgsl_bool() {
    let ir = r#"
define dso_local float @pick(i1 %flag, float %a, float %b) {
start:
  %v = select i1 %flag, float %a, float %b
  ret float %v
}

define dso_local float @cs_main(i32 %id) {
start:
  %is_zero = icmp eq i32 %id, 0
  %v = call float @pick(i1 %is_zero, float 1.000000e+00, float 2.000000e+00)
  ret float %v
}
"#;
    let translated = translate(ir).expect("an i1 parameter lowers");
    assert!(
        translated.wgsl.contains("flag: bool"),
        "the parameter keeps its bool type: {}",
        translated.wgsl
    );
    assert!(!translated.compute_spirv.is_empty());
}

#[test]
fn helper_functions_match_the_cpu_on_gpu() {
    let Some((_, outputs)) = gpu_run(HELPER_RS) else {
        return;
    };
    for (id, actual) in outputs.iter().enumerate() {
        let t = (id as u32 & 3) as f32 * 0.25;
        let mixed = 1.0 + (9.0 - 1.0) * t;
        let expected = mixed * mixed;
        assert!(
            (actual - expected).abs() < 1e-5,
            "id {id}: gpu {actual} cpu {expected}"
        );
    }
}

#[test]
fn recursive_helpers_are_rejected() {
    let ir = r#"
define internal float @down(i32 %n) {
start:
  %done = icmp ult i32 %n, 1
  br i1 %done, label %one, label %more
one:
  ret float 1.000000e+00
more:
  %next = sub i32 %n, 1
  %rest = call float @down(i32 %next)
  %value = fadd float %rest, 1.000000e+00
  ret float %value
}
define dso_local float @cs_main(i32 %id) {
start:
  %value = call float @down(i32 %id)
  ret float %value
}
"#;
    // A shader cannot recurse, so the dependency order never resolves.
    assert!(translate(ir).is_err());
}

#[test]
fn pointer_phi_walks_one_allocation() {
    // `p = phi(ptr)` over the same `alloca`: the lowerer keeps the base and
    // phis the word offset, so a pointer chase stays a single array access.
    let ir = r#"
define dso_local float @cs_main(i32 %id) {
start:
  %buf = alloca [4 x float], align 4
  store float 1.000000e+00, ptr %buf, align 4
  %one = getelementptr inbounds nuw i8, ptr %buf, i32 4
  store float 2.000000e+00, ptr %one, align 4
  %two = getelementptr inbounds nuw i8, ptr %buf, i32 8
  store float 3.000000e+00, ptr %two, align 4
  %three = getelementptr inbounds nuw i8, ptr %buf, i32 12
  store float 4.000000e+00, ptr %three, align 4
  br label %header
header:
  %p = phi ptr [ %buf, %start ], [ %next_ptr, %latch ]
  %i = phi i32 [ 0, %start ], [ %step, %latch ]
  %done = icmp ugt i32 %i, 2
  br i1 %done, label %exit, label %body
body:
  %value = load float, ptr %p, align 4
  %next_ptr = getelementptr inbounds nuw float, ptr %p, i32 1
  br label %latch
latch:
  %step = add i32 %i, 1
  br label %header
exit:
  ret float %value
}
"#;
    let translated = translate(ir).expect("pointer phi");
    let wgsl = &translated.wgsl;
    assert!(wgsl.contains("var buf: array<u32, 4>;"), "{wgsl}");
    // The chase is an offset phi, not a second pointer value.
    assert!(wgsl.contains("loop {"), "{wgsl}");
}

#[test]
fn pointer_phi_across_two_allocations_is_rejected() {
    // Two different bases would need a pointer value Naga does not have.
    let ir = r#"
define dso_local float @cs_main(i32 %id) {
start:
  %left = alloca [4 x float], align 4
  %right = alloca [4 x float], align 4
  %pick = icmp eq i32 %id, 0
  br i1 %pick, label %a, label %b
a:
  br label %merge
b:
  br label %merge
merge:
  %p = phi ptr [ %left, %a ], [ %right, %b ]
  %value = load float, ptr %p, align 4
  ret float %value
}
"#;
    assert!(translate(ir).is_err());
}

/// Helpers that take pointers, which WGSL cannot put in a function signature.
const POINTER_HELPER_RS: &str = r#"
#![no_std]
#![no_main]
use core::panic::PanicInfo;
#[panic_handler]
fn panic(_: &PanicInfo) -> ! { core::arch::wasm32::unreachable() }

#[inline(never)]
fn add(a: &f32, b: &f32) -> f32 {
    *a + *b
}

#[inline(never)]
fn scale(value: &mut f32, factor: f32) {
    *value = *value * factor;
}

#[inline(never)]
fn clamped(value: f32) -> f32 {
    if value > 8.0 {
        return 8.0;
    }
    if value < 0.0 {
        return 0.0;
    }
    value
}

#[no_mangle]
pub extern "C" fn cs_main(id: u32) -> f32 {
    let mut left = 1.0f32;
    let right = 2.0f32;
    scale(&mut left, id as f32);
    clamped(add(&left, &right))
}
"#;

#[test]
fn pointer_helpers_are_inlined() {
    let Some(translated) = translate_source(POINTER_HELPER_RS) else {
        return;
    };
    let wgsl = &translated.wgsl;
    // rustc may already inline the helpers at this level; either way the
    // pointer never crosses a function boundary, and the early returns of
    // `clamped` collapse into selects.
    assert!(wgsl.contains("fn cs_main"), "{wgsl}");
    assert!(wgsl.contains("select("), "{wgsl}");
}

#[test]
fn pointer_helper_with_a_gep_is_inlined_at_the_call_site() {
    // Hand-written IR keeps the pointer in the signature, which is the shape
    // WGSL cannot express: the body has to run in the caller.
    let ir = r#"
define internal float @first(ptr %p, i32 %offset) {
start:
  %at = getelementptr inbounds nuw float, ptr %p, i32 %offset
  %value = load float, ptr %at, align 4
  ret float %value
}
define dso_local float @cs_main(i32 %id) {
start:
  %buf = alloca [4 x float], align 4
  store float 1.000000e+00, ptr %buf, align 4
  %one = getelementptr inbounds nuw i8, ptr %buf, i32 4
  store float 2.000000e+00, ptr %one, align 4
  %two = getelementptr inbounds nuw i8, ptr %buf, i32 8
  store float 3.000000e+00, ptr %two, align 4
  %three = getelementptr inbounds nuw i8, ptr %buf, i32 12
  store float 4.000000e+00, ptr %three, align 4
  %slot = and i32 %id, 3
  %value = call float @first(ptr %buf, i32 %slot)
  ret float %value
}
"#;
    let translated = translate(ir).expect("pointer helper");
    let wgsl = &translated.wgsl;
    // The helper is gone and its load indexes the caller's array.
    assert!(!wgsl.contains("fn first"), "{wgsl}");
    assert!(wgsl.contains("var buf: array<u32, 4>;"), "{wgsl}");
    assert!(wgsl.contains("buf["), "{wgsl}");
}

#[test]
fn pointer_helpers_match_the_cpu_on_gpu() {
    let Some((_, outputs)) = gpu_run(POINTER_HELPER_RS) else {
        return;
    };
    for (id, actual) in outputs.iter().enumerate() {
        let left = 1.0f32 * id as f32;
        let expected = (left + 2.0).clamp(0.0, 8.0);
        assert!(
            (actual - expected).abs() < 1e-6,
            "id {id}: gpu {actual} cpu {expected}"
        );
    }
}

/// A `&mut` record accumulated across loop iterations.
///
/// This is the shape a deferred-lighting walk would like: the loop cannot
/// return three sums, so it writes them into a caller-owned struct through a
/// pointer WGSL cannot name. The pointer inliner follows the alloca through
/// the loop phi, so the walk may be split into helpers.
const POINTER_ACCUMULATOR_RS: &str = r#"
#![no_std]
#![no_main]
use core::panic::PanicInfo;
#[panic_handler]
fn panic(_: &PanicInfo) -> ! { core::arch::wasm32::unreachable() }

#[derive(Clone, Copy)]
struct Sums {
    lit: f32,
    specular: f32,
    lowest: f32,
}

#[inline(always)]
fn accumulate(sums: &mut Sums, lit: f32, specular: f32) {
    sums.lit += lit;
    sums.specular += specular;
    if lit < sums.lowest {
        sums.lowest = lit;
    }
}

#[inline(never)]
fn walk(count: u32, sums: &mut Sums) {
    let mut k = 0u32;
    while k < count {
        let value = k as f32 * 0.25 - 0.5;
        accumulate(sums, value, value * 0.5);
        k += 1;
    }
}

#[no_mangle]
pub extern "C" fn cs_main(id: u32) -> f32 {
    let mut sums = Sums { lit: 0.0, specular: 1.0, lowest: 1.5 };
    walk(id & 7, &mut sums);
    sums.lit + sums.specular + sums.lowest
}
"#;

#[test]
fn a_pointer_accumulated_across_a_loop_lowers() {
    let Some(ir) = compile_ir(POINTER_ACCUMULATOR_RS) else {
        return;
    };
    // The alloca stays the same base across iterations; the phi carries its
    // word offset. The lowered module must still be valid WGSL.
    let translated = translate(&ir).expect("a loop-carried `&mut` record lowers");
    let module = naga::front::wgsl::parse_str(&translated.wgsl).expect("valid WGSL");
    let mut validator = naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::all(),
    );
    validator.validate(&module).expect("valid module");
}

/// A slice parameter: rustc passes the data pointer, the length is constant.
const SLICE_HELPER_RS: &str = r#"
#![no_std]
#![no_main]
use core::panic::PanicInfo;
#[panic_handler]
fn panic(_: &PanicInfo) -> ! { core::arch::wasm32::unreachable() }
extern "C" { fn storage_read_f32(group: u32, binding: u32, index: u32) -> f32; }

#[inline(never)]
fn sum(values: &[f32]) -> f32 {
    let mut total = 0.0f32;
    for value in values {
        total += *value;
    }
    total
}

#[no_mangle]
pub extern "C" fn cs_main(id: u32) -> f32 {
    let mut values = [0.0f32; 4];
    let mut i = 0u32;
    while i < 4 {
        values[i as usize] = unsafe { storage_read_f32(0, 1, i) };
        i += 1;
    }
    let _ = id;
    sum(&values)
}
"#;

#[test]
fn slice_helper_inlines_over_the_callers_array() {
    let Some(translated) = translate_source(SLICE_HELPER_RS) else {
        return;
    };
    let wgsl = &translated.wgsl;
    assert!(wgsl.contains("var values: array<u32, 4>;"), "{wgsl}");
    assert!(!wgsl.contains("fn _R"), "{wgsl}");
}

#[test]
fn slice_helper_matches_the_cpu_on_gpu() {
    let Some((_, outputs)) = gpu_run(SLICE_HELPER_RS) else {
        return;
    };
    // The harness does not fill binding 1, so the slice sums zeros.
    for (id, actual) in outputs.iter().enumerate() {
        assert!(actual.abs() < 1e-6, "id {id}: gpu {actual}");
    }
}

#[test]
fn recursive_pointer_helper_reports_recursion() {
    let ir = r#"
define internal float @walk(ptr %p, i32 %n) {
start:
  %done = icmp ult i32 %n, 1
  br i1 %done, label %one, label %more
one:
  %head = load float, ptr %p, align 4
  ret float %head
more:
  %next = getelementptr inbounds nuw float, ptr %p, i32 1
  %step = sub i32 %n, 1
  %rest = call float @walk(ptr %next, i32 %step)
  ret float %rest
}
define dso_local float @cs_main(i32 %id) {
start:
  %buf = alloca [4 x float], align 4
  %value = call float @walk(ptr %buf, i32 %id)
  ret float %value
}
"#;
    let error = translate(ir).expect_err("recursion is not representable");
    let message = format!("{error}");
    assert!(message.contains("recurse"), "{message}");
}

#[test]
fn pointer_select_picks_an_offset_in_one_allocation() {
    // `select i1, ptr, ptr` over the same `alloca`: the words are selected and
    // the base stays, which is the shape a slice walk produces.
    let ir = r#"
define dso_local float @cs_main(i32 %id) {
start:
  %buf = alloca [8 x float], align 4
  store float 1.000000e+00, ptr %buf, align 4
  %one = getelementptr inbounds nuw i8, ptr %buf, i32 4
  store float 2.000000e+00, ptr %one, align 4
  %pick = icmp eq i32 %id, 0
  %chosen = select i1 %pick, ptr %buf, ptr %one
  %value = load float, ptr %chosen, align 4
  ret float %value
}
"#;
    let translated = translate(ir).expect("pointer select");
    let wgsl = &translated.wgsl;
    assert!(wgsl.contains("select("), "{wgsl}");
    assert!(wgsl.contains("var buf: array<u32, 8>;"), "{wgsl}");
}

#[test]
fn poison_becomes_a_zero_of_the_expected_type() {
    // LLVM marks values it proved unobservable as `poison`; a phi still has to
    // carry something, and any value is as good as another.
    let ir = r#"
define dso_local float @cs_main(i32 %id) {
start:
  %skip = icmp eq i32 %id, 0
  br i1 %skip, label %left, label %right
left:
  br label %merge
right:
  br label %merge
merge:
  %value = phi float [ poison, %left ], [ 2.000000e+00, %right ]
  ret float %value
}
"#;
    let translated = translate(ir).expect("poison phi");
    assert!(translated.wgsl.contains("0f"), "{}", translated.wgsl);
}

#[test]
fn a_helper_outside_the_subset_names_the_fix() {
    // A helper the translator cannot lower is only an error where it is called,
    // and the message says what to do about it.
    let ir = r#"
define internal float @opaque(i64 %wide) {
start:
  ret float 1.000000e+00
}
define dso_local float @cs_main(i32 %id) {
start:
  %value = call float @opaque(i64 7)
  ret float %value
}
"#;
    let error = translate(ir).expect_err("helper outside the subset");
    let message = format!("{error}");
    assert!(message.contains("cannot be lowered"), "{message}");
    assert!(message.contains("#[inline(always)]"), "{message}");
}

#[test]
fn pointer_casts_name_the_fix() {
    let ir = r#"
define dso_local float @cs_main(i32 %id) {
start:
  %buf = alloca [4 x float], align 4
  %addr = ptrtoint ptr %buf to i32
  %back = inttoptr i32 %addr to ptr
  %value = load float, ptr %back, align 4
  ret float %value
}
"#;
    let error = translate(ir).expect_err("pointer cast");
    let message = format!("{error}");
    assert!(message.contains("ptrtoint"), "{message}");
    assert!(message.contains("index the buffer"), "{message}");
}

/// A pointer result used to be swallowed by the call-attribute filter, which
/// produced "call without a result type" before the lowerer saw the call.
/// Both the value form and the discarded-result form now reject by name, and a
/// declaration of the callee does not change the rejection.
#[test]
fn pointer_returning_call_is_rejected_at_its_call_site() {
    let cases = [
        (
            "assigned result",
            r#"
define dso_local void @cs_main(i32 %id) {
start:
  %p = call ptr @f()
  ret void
}
"#,
        ),
        (
            "declared, assigned result",
            r#"
declare ptr @f()
define dso_local void @cs_main(i32 %id) {
start:
  %p = call ptr @f()
  ret void
}
"#,
        ),
        (
            "declared, discarded result",
            r#"
declare ptr @f()
define dso_local void @cs_main(i32 %id) {
start:
  call ptr @f()
  ret void
}
"#,
        ),
        (
            "declared, discarded result behind a tail marker",
            r#"
declare ptr @f()
define dso_local void @cs_main(i32 %id) {
start:
  tail call ptr @f()
  ret void
}
"#,
        ),
        (
            "declared, discarded result behind a musttail marker",
            r#"
declare ptr @f()
define dso_local void @cs_main(i32 %id) {
start:
  musttail call ptr @f()
  ret void
}
"#,
        ),
        (
            "declared, discarded result behind a notail marker",
            r#"
declare ptr @f()
define dso_local void @cs_main(i32 %id) {
start:
  notail call ptr @f()
  ret void
}
"#,
        ),
        (
            "declared, assigned result behind a tail marker",
            r#"
declare ptr @f()
define dso_local void @cs_main(i32 %id) {
start:
  %p = tail call ptr @f()
  ret void
}
"#,
        ),
    ];
    for (case, ir) in cases {
        let error = translate(ir).expect_err(case);
        let message = error.to_string();
        assert!(
            message.contains("outside the supported subset"),
            "{case}: the rejection must be the named unsupported error: {message}"
        );
        assert!(
            message.contains("call to `f` returns a pointer") && message.contains("cs_main"),
            "{case}: the rejection must name the callee and the function: {message}"
        );
    }
}

/// A rejection has to point at the IR line it rejected, not just at the
/// existence of a subset: the whole module is one bisection away from a
/// `cargo rustc`, and "outside the supported subset" alone says nothing about
/// which of a kernel's fifty instructions to look at.
#[test]
fn a_rejection_names_the_instruction_it_refused() {
    let ir = r#"
define dso_local void @cs_main(i32 noundef %id) {
start:
  %ok = icmp ult i32 %id, 4
  br i1 %ok, label %body, label %done
body:
  ; unreachable is supported; a floating-point remainder is not
  %r = frem float 1.000000e+00, 3.000000e+00
  ret void
done:
  ret void
}
"#;
    let error = translate(ir).expect_err("frem is outside the subset");
    let message = error.to_string();
    assert!(
        message.contains("cs_main"),
        "the message must name the function: {message}"
    );
    assert!(
        message.contains("body"),
        "the message must name the block: {message}"
    );
    assert!(
        message.contains("frem"),
        "the message must quote the instruction: {message}"
    );
}

/// IR of the cross-crate fixture with a symbol two modules define differently.
///
/// The closure merge must reject that, because picking one body would translate
/// a different program than the linker would — a silent substitution.
const CONFLICTING_CLOSURE: (&str, &str) = (
    r#"
declare void @storage_write_f32(i32, i32, i32, float)
define dso_local noundef float @ornis_conflict(float noundef %x) {
start:
  %r = fmul float %x, 2.000000e+00
  ret float %r
}
define dso_local void @cs_main(i32 noundef %id) {
start:
  %v = call float @ornis_conflict(float 1.000000e+00)
  call void @storage_write_f32(i32 0, i32 0, i32 %id, float %v)
  ret void
}
"#,
    r#"
define dso_local noundef float @ornis_conflict(float noundef %x) {
start:
  %r = fmul float %x, 3.000000e+00
  ret float %r
}
"#,
);

/// A scratch directory removed on drop, whether the test passed or panicked.
struct ScratchDir(std::path::PathBuf);

impl ScratchDir {
    fn new(label: &str) -> Self {
        let path = std::env::temp_dir().join(format!(
            "llvm2gpu-{label}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|elapsed| elapsed.as_nanos())
                .unwrap_or_default()
        ));
        std::fs::create_dir_all(&path).expect("create scratch dir");
        Self(path)
    }

    fn path(&self) -> &std::path::Path {
        &self.0
    }
}

impl Drop for ScratchDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Compile a whole dependency closure of `package` the way `build-shaders`
/// does, and return the IR text of every module it translated.
///
/// This runs the real `xtask build-shaders` binary. That is the point: the
/// closure build, its `RUSTFLAGS` handling and its artifact mapping are the
/// code under review, and a test that re-told cargo what to do would keep
/// passing if they regressed. The IR is read back from the directory `xtask`
/// wrote it to, which is the same `--out`.
///
/// Returns `None` only when the wasm32 target is not installed; any other
/// failure panics with the xtask output.
fn compile_closure_modules(package: &str) -> Option<Vec<String>> {
    if !ornis_gpu_abi::coverage::wasm32_installed() {
        assert!(
            !ornis_gpu_abi::coverage::wasm32_required(),
            "ORNIS_REQUIRE_GPU/ORNIS_REQUIRE_WASM is set but the wasm32-unknown-unknown \
             target is not installed, so the cross-crate shader cannot be compiled; \
             run `rustup target add wasm32-unknown-unknown`"
        );
        eprintln!("SKIPPED (wasm32 target missing)");
        return None;
    }
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let root = manifest
        .parent()
        .and_then(|path| path.parent())
        .expect("workspace root");
    let scratch = ScratchDir::new("closure");
    let out = scratch.path().join("shaders");
    // `xtask` is a binary of another package, so cargo runs it (`CARGO_BIN_EXE_*`
    // only exists for a test's own package). `-q` keeps its build chatter off
    // stderr; the lines this test reads are printed by the task itself.
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    // Building `xtask` itself under coverage would instrument it, and the
    // nested wasm32 builds it spawns would then inherit the instrumentation
    // through the wrapper. A coverage run measures this test, not the shader
    // compiler.
    let mut command = Command::new(cargo);
    without_coverage(&mut command);
    let output = command
        .current_dir(root)
        .args(["run", "-q", "--package", "xtask", "--", "build-shaders"])
        .args(["--package", package, "--out"])
        .arg(&out)
        .output()
        .expect("run xtask build-shaders");
    assert!(
        output.status.success(),
        "xtask build-shaders failed for {package}:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    // `xtask` keys the emitted IR by a per-run fingerprint and prunes the
    // directory to this run's file, so exactly one `.ll` is expected there.
    // The directory is a fresh scratch path, so there is no ambiguity to sort
    // out: anything other than one file means the pruning broke.
    let ir_dir = out.join("ir");
    let mut shader_ir: Vec<PathBuf> = std::fs::read_dir(&ir_dir)
        .unwrap_or_else(|error| panic!("xtask wrote no ir/ at {}: {error}", ir_dir.display()))
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().and_then(|ext| ext.to_str()) == Some("ll"))
        .collect();
    assert_eq!(
        shader_ir.len(),
        1,
        "xtask left {} `.ll` files in {}, expected exactly one for the shader crate",
        shader_ir.len(),
        ir_dir.display()
    );
    let own = shader_ir
        .pop()
        .expect("xtask wrote no LLVM IR for the shader crate");
    let mut modules = vec![
        std::fs::read_to_string(&own)
            .unwrap_or_else(|error| panic!("read {}: {error}", own.display())),
    ];
    let dependencies = xtask_linked_modules(&output.stderr);
    assert!(
        !dependencies.is_empty(),
        "xtask linked no dependency module for {package}; the fixture no longer proves a \
         cross-crate call:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    modules.extend(dependencies.into_iter().map(|(_, text)| text));
    Some(modules)
}

/// The dependency modules `xtask build-shaders` linked, by crate name, as IR
/// text.
///
/// `xtask` names every module it passed to the translator, so this reads the
/// real closure — the same files the shipping translation used — instead of
/// re-deriving it here and risking a test that agrees with itself.
fn xtask_linked_modules(stderr: &[u8]) -> Vec<(String, String)> {
    let text = String::from_utf8_lossy(stderr);
    let mut out = Vec::new();
    for line in text.lines() {
        let Some(rest) = line.strip_prefix("xtask build-shaders: linked module ") else {
            continue;
        };
        let path = rest.split_whitespace().next().unwrap_or("");
        if path.is_empty() {
            continue;
        }
        let name = std::path::Path::new(path)
            .file_stem()
            .and_then(|stem| stem.to_str())
            .unwrap_or("")
            .rsplit_once('-')
            .map(|(crate_name, _hash)| crate_name.to_string())
            .unwrap_or_default();
        let contents =
            std::fs::read_to_string(path).unwrap_or_else(|error| panic!("read {path}: {error}"));
        out.push((name, contents));
    }
    out.sort();
    out
}

/// The checked-in WGSL of the cross-crate fixture, regenerated here.
///
/// `xtask build-shaders --check` gates the same file in CI; comparing it here
/// too means a translator change that broke cross-crate calls fails a unit test
/// as well, not only the artifact stage.
const CROSS_CRATE_ARTIFACT: &str =
    include_str!("../../gpu-shaders-cross-crate/src/cross_crate_generated.wgsl");

/// A shader whose calls cross a crate boundary must translate, and its WGSL
/// must be the checked-in artifact.
///
/// Before the closure was linked, the first call to a non-`#[inline]` function
/// of another crate was an external `declare` and the translator rejected the
/// module. This test pins both halves: the calls lower, and the module is
/// byte-for-byte what the fixture ships.
#[test]
fn a_shader_calling_another_crate_translates_to_the_artifact() {
    let Some(modules) = compile_closure_modules("ornis-gpu-shaders-cross-crate") else {
        return;
    };
    let refs: Vec<&str> = modules.iter().map(String::as_str).collect();
    let translated =
        ornis_llvm2gpu::translate_modules_with_meta_and_sampling(&refs, Default::default())
            .expect("the linked closure translates");
    assert_eq!(translated.entries, ["cs_main"]);
    assert_eq!(
        translated.wgsl, CROSS_CRATE_ARTIFACT,
        "the cross-crate artifact drifted from a fresh build of the fixture"
    );
    // The bodies of the foreign functions are in the module: a `declare` left
    // behind would have failed the translation, and a call to an import would
    // not name the crate.
    assert!(
        translated.wgsl.contains("ornis_gpu_wave4wave"),
        "the workspace crate's function must be lowered into the module:\n{}",
        translated.wgsl
    );
    // The third-party math calls are the exception: they lower to WGSL
    // builtins, so their software bodies must not appear even though the
    // closure linked them in.
    assert!(
        translated.wgsl.contains("floor(") && translated.wgsl.contains("sin("),
        "libm math must lower to builtins:\n{}",
        translated.wgsl
    );
    assert!(
        !translated.wgsl.contains("4libm4math5floor6floorf")
            && !translated.wgsl.contains("4libm4math4sinf4sinf"),
        "libm software bodies must not be lowered:\n{}",
        translated.wgsl
    );
    assert!(
        translated.wgsl.contains("FloatPair") && translated.wgsl.contains("split_pair"),
        "the libm pair must cross a helper boundary as a struct:\n{}",
        translated.wgsl
    );
    assert!(
        translated.failures.is_empty(),
        "the fixture must translate every entry: {:?}",
        translated.failures
    );
    // naga has already validated the module in `emit`; a second WGSL parse makes
    // the check explicit for a reader.
    naga::front::wgsl::parse_str(&translated.wgsl).expect("the WGSL artifact parses");
}

/// A checked-in artifact must not depend on rustc's build-environment hash.
///
/// The two inputs differ only in the v0 disambiguator (`Cs…_`) that rustc
/// derives from the build environment; naming helpers when the module is built
/// must make the WGSL identical.
#[test]
fn emitted_wgsl_is_independent_of_crate_hashes() {
    fn with_hash(hash: &str) -> String {
        const IR: &str = r#"
declare void @storage_write_f32(i32, i32, i32, float)
define float @_RNvNtNtCsHASH_4libm4math8copysign9copysignf(float %x) {
start:
  %y = fadd float %x, 1.000000e+00
  ret float %y
}
define void @cs_main(i32 %id) {
start:
  %v = call float @_RNvNtNtCsHASH_4libm4math8copysign9copysignf(float 1.000000e+00)
  call void @storage_write_f32(i32 0, i32 0, i32 %id, float %v)
  ret void
}
"#;
        IR.replace("HASH", hash)
    }
    let first = translate(&with_hash("gbZAWc0afCF")).expect("first hash translates");
    let second = translate(&with_hash("2xIMOK3TZhz")).expect("second hash translates");
    assert_eq!(first.wgsl, second.wgsl);
    assert!(
        first
            .wgsl
            .contains("_RNvNtNtCs_4libm4math8copysign9copysignf"),
        "the emitted name keeps the symbol path without the hash:\n{}",
        first.wgsl
    );
}

/// Every libm `f32` math function of the issue lowers to its WGSL builtin.
///
/// The declarations are the v0 symbols libm 0.2 emits on this toolchain — the
/// same names `xtask build-shaders` links into the cross-crate fixture — and
/// they carry no body: a missed mapping is an unresolved `declare` and the
/// translation fails here.
#[test]
fn libm_f32_math_calls_lower_to_wgsl_builtins() {
    let ir = r#"
declare void @storage_write_f32(i32, i32, i32, float)
declare float @_RNvNtNtCsgbZAWc0afCF_4libm4math4sinf4sinf(float)
declare float @_RNvNtNtCsgbZAWc0afCF_4libm4math4cosf4cosf(float)
declare float @_RNvNtNtCsgbZAWc0afCF_4libm4math4tanf4tanf(float)
declare float @_RNvNtNtCsgbZAWc0afCF_4libm4math4expf4expf(float)
declare float @_RNvNtNtCsgbZAWc0afCF_4libm4math4logf4logf(float)
declare float @_RNvNtNtCsgbZAWc0afCF_4libm4math4sqrt5sqrtf(float)
declare float @_RNvNtNtCsgbZAWc0afCF_4libm4math4powf4powf(float, float)
declare float @_RNvNtNtCsgbZAWc0afCF_4libm4math6atan2f6atan2f(float, float)
declare float @_RNvNtNtCsgbZAWc0afCF_4libm4math4fmod5fmodf(float, float)
declare float @_RNvNtNtCsgbZAWc0afCF_4libm4math5floor6floorf(float)
define dso_local void @cs_main(i32 %id) {
start:
  %sin = call float @_RNvNtNtCsgbZAWc0afCF_4libm4math4sinf4sinf(float 5.000000e-01)
  %cos = call float @_RNvNtNtCsgbZAWc0afCF_4libm4math4cosf4cosf(float 5.000000e-01)
  %tan = call float @_RNvNtNtCsgbZAWc0afCF_4libm4math4tanf4tanf(float 5.000000e-01)
  %exp = call float @_RNvNtNtCsgbZAWc0afCF_4libm4math4expf4expf(float 5.000000e-01)
  %log = call float @_RNvNtNtCsgbZAWc0afCF_4libm4math4logf4logf(float 5.000000e-01)
  %sqrt = call float @_RNvNtNtCsgbZAWc0afCF_4libm4math4sqrt5sqrtf(float 2.000000e+00)
  %pow = call float @_RNvNtNtCsgbZAWc0afCF_4libm4math4powf4powf(float 2.000000e+00, float 3.000000e+00)
  %atan2 = call float @_RNvNtNtCsgbZAWc0afCF_4libm4math6atan2f6atan2f(float 1.000000e+00, float 2.000000e+00)
  %fmod = call float @_RNvNtNtCsgbZAWc0afCF_4libm4math4fmod5fmodf(float 5.500000e+00, float 2.000000e+00)
  %floor = call float @_RNvNtNtCsgbZAWc0afCF_4libm4math5floor6floorf(float 1.500000e+00)
  %s0 = fadd float %sin, %cos
  %s1 = fadd float %s0, %tan
  %s2 = fadd float %s1, %exp
  %s3 = fadd float %s2, %log
  %s4 = fadd float %s3, %sqrt
  %s5 = fadd float %s4, %pow
  %s6 = fadd float %s5, %atan2
  %s7 = fadd float %s6, %fmod
  %s8 = fadd float %s7, %floor
  call void @storage_write_f32(i32 0, i32 0, i32 %id, float %s8)
  ret void
}
"#;
    let translated = translate(ir).expect("libm math calls lower to builtins");
    for builtin in [
        "sin(", "cos(", "tan(", "exp(", "log(", "sqrt(", "pow(", "atan2(", "floor(",
    ] {
        assert!(
            translated.wgsl.contains(builtin),
            "the WGSL must call {builtin}:\n{}",
            translated.wgsl
        );
    }
    // `fmodf` has no builtin: it is the exact bit-level remainder, not
    // `x - y * trunc(x / y)`. The reduction loads the divisor into a local, so
    // the remainder reads a variable rather than the field directly.
    assert!(
        translated.wgsl.contains("fmod_u002e_divisor") && translated.wgsl.contains('%'),
        "fmodf reduces the significands with an integer remainder:\n{}",
        translated.wgsl
    );
    assert!(
        !translated.wgsl.contains("trunc("),
        "fmodf must not go through the rounded quotient:\n{}",
        translated.wgsl
    );
    assert!(
        !translated.wgsl.contains("4libm4math"),
        "no libm body may be lowered:\n{}",
        translated.wgsl
    );
    assert!(
        !translated.compute_spirv.is_empty(),
        "the compute entry emits SPIR-V"
    );
}

/// The LLVM math intrinsics of the same operations lower to the same builtins.
///
/// LLVM `frem` is the `f32` remainder instruction; rustc emits it for the `%`
/// operator on `f32`, and it matches C's `fmodf`. Intrinsics `llvm.fmod.f32`
/// and `llvm.frem.f32` do not exist. The `frem` instruction is still unsupported.
#[test]
fn llvm_math_intrinsics_lower_to_wgsl_builtins() {
    let ir = r#"
declare void @storage_write_f32(i32, i32, i32, float)
declare float @llvm.sin.f32(float)
declare float @llvm.cos.f32(float)
declare float @llvm.tan.f32(float)
declare float @llvm.exp.f32(float)
declare float @llvm.log.f32(float)
declare float @llvm.sqrt.f32(float)
declare float @llvm.pow.f32(float, float)
declare float @llvm.atan2.f32(float, float)
declare float @llvm.floor.f32(float)
define dso_local void @cs_main(i32 %id) {
start:
  %sin = call float @llvm.sin.f32(float 5.000000e-01)
  %cos = call float @llvm.cos.f32(float 5.000000e-01)
  %tan = call float @llvm.tan.f32(float 5.000000e-01)
  %exp = call float @llvm.exp.f32(float 5.000000e-01)
  %log = call float @llvm.log.f32(float 5.000000e-01)
  %sqrt = call float @llvm.sqrt.f32(float 2.000000e+00)
  %pow = call float @llvm.pow.f32(float 2.000000e+00, float 3.000000e+00)
  %atan2 = call float @llvm.atan2.f32(float 1.000000e+00, float 2.000000e+00)
  %floor = call float @llvm.floor.f32(float 1.500000e+00)
  %s0 = fadd float %sin, %cos
  %s1 = fadd float %s0, %tan
  %s2 = fadd float %s1, %exp
  %s3 = fadd float %s2, %log
  %s4 = fadd float %s3, %sqrt
  %s5 = fadd float %s4, %pow
  %s6 = fadd float %s5, %atan2
  %s7 = fadd float %s6, %floor
  call void @storage_write_f32(i32 0, i32 0, i32 %id, float %s7)
  ret void
}
"#;
    let translated = translate(ir).expect("LLVM math intrinsics lower to builtins");
    for builtin in [
        "sin(", "cos(", "tan(", "exp(", "log(", "sqrt(", "pow(", "atan2(", "floor(",
    ] {
        assert!(
            translated.wgsl.contains(builtin),
            "the WGSL must call {builtin}:\n{}",
            translated.wgsl
        );
    }
    assert!(
        !translated.compute_spirv.is_empty(),
        "the compute entry emits SPIR-V"
    );
}

/// Intrinsics `llvm.fmod.f32` and `llvm.frem.f32` are rejected.
///
/// These intrinsics do not exist in LLVM; rustc only uses the `frem` instruction
/// for the `%` operator. A module that calls one is rejected with the callee named.
#[test]
fn the_llvm_fmod_and_frem_intrinsics_are_rejected() {
    for callee in ["llvm.fmod.f32", "llvm.frem.f32"] {
        let ir = format!(
            r#"
declare void @storage_write_f32(i32, i32, i32, float)
declare float @{callee}(float, float)
define dso_local void @cs_main(i32 %id) {{
start:
  %r = call float @{callee}(float 5.500000e+00, float 2.000000e+00)
  call void @storage_write_f32(i32 0, i32 0, i32 %id, float %r)
  ret void
}}
"#
        );
        let error = translate(&ir).expect_err("an unmapped remainder intrinsic cannot be lowered");
        let message = error.to_string();
        assert!(
            message.contains(callee),
            "the rejection must name the callee: {message}"
        );
    }
}

/// A constant `pow` exponent needs no runtime branch on the exponent.
///
/// `pow(x, 2.0)` is `x * x`, a constant integer exponent on a possibly-negative
/// base is `select(pow(abs(x), c), -pow(abs(x), c), x < 0)` for an odd `c`
/// (one `select`, not a branch), a constant non-integer exponent on such a base
/// is a plain `pow`, and a base that is already non-negative (`max(x, 0)`)
/// keeps the builtin without any repair. Only a runtime exponent can still hit
/// the negative-base domain in full, so only that path emits the parity branch.
#[test]
fn constant_pow_does_not_expand_the_sign_branch() {
    let ir = r#"
declare void @storage_write_f32(i32, i32, i32, float)
define dso_local float @square(float %x) {
start:
  %p = call float @llvm.pow.f32(float %x, float 2.000000e+00)
  ret float %p
}
define dso_local float @non_integer(float %x) {
start:
  %p = call float @llvm.pow.f32(float %x, float 2.500000e+00)
  ret float %p
}
define dso_local float @non_negative(float %x, float %y) {
start:
  %m = call float @llvm.maxnum.f32(float %x, float 0.000000e+00)
  %p = call float @llvm.pow.f32(float %m, float %y)
  ret float %p
}
define dso_local float @max_then_square(float %x) {
start:
  %m = call float @llvm.maxnum.f32(float %x, float 0.000000e+00)
  %p = call float @llvm.pow.f32(float %m, float 2.000000e+00)
  ret float %p
}
define dso_local float @abs_then_square(float %x) {
start:
  %a = call float @llvm.fabs.f32(float %x)
  %p = call float @llvm.pow.f32(float %a, float 2.000000e+00)
  ret float %p
}
define dso_local float @cube(float %x) {
start:
  %p = call float @llvm.pow.f32(float %x, float 3.000000e+00)
  ret float %p
}
define dso_local float @fourth(float %x) {
start:
  %p = call float @llvm.pow.f32(float %x, float 4.000000e+00)
  ret float %p
}
define dso_local void @cs_main(i32 %id) {
start:
  %a = call float @square(float 2.000000e+00)
  %b = call float @non_integer(float 2.000000e+00)
  %c = call float @non_negative(float -2.000000e+00, float 3.000000e+00)
  %d = call float @max_then_square(float -2.000000e+00)
  %e = call float @abs_then_square(float -2.000000e+00)
  %f = call float @cube(float -2.000000e+00)
  %g = call float @fourth(float -2.000000e+00)
  %s = fadd float %a, %b
  %t = fadd float %s, %c
  %u = fadd float %t, %d
  %v = fadd float %u, %e
  %w = fadd float %v, %f
  %z = fadd float %w, %g
  call void @storage_write_f32(i32 0, i32 0, i32 %id, float %z)
  ret void
}
"#;
    let translated = translate(ir).expect("constant pow lowers");
    let wgsl = &translated.wgsl;
    let extract_function = |name: &str| {
        let msg = format!("{name} helper is emitted");
        wgsl.split(&format!("fn {name}"))
            .nth(1)
            .and_then(|rest| rest.split("fn ").next())
            .expect(&msg)
    };
    let square = extract_function("square");
    assert!(square.contains('*'), "pow(x, 2.0) becomes x * x:\n{wgsl}");
    let max_then_square = extract_function("max_then_square");
    assert!(
        max_then_square.contains('*') && !max_then_square.contains("pow("),
        "pow(max(x,0), 2.0) must become * not pow:\n{max_then_square}"
    );
    let abs_then_square = extract_function("abs_then_square");
    assert!(
        abs_then_square.contains('*') && !abs_then_square.contains("pow("),
        "pow(abs(x), 2.0) must become * not pow:\n{abs_then_square}"
    );
    // No runtime parity branch (`floor`/`fract` on the exponent) anywhere: the
    // exponent is a constant in every helper but `non_negative`, which is a
    // plain `pow` because the base is non-negative.
    assert!(
        !wgsl.contains("floor(") && !wgsl.contains("fract("),
        "no constant or non-negative power may emit the parity branch:\n{wgsl}"
    );
    assert!(
        !wgsl.contains("atan2(") && !wgsl.contains("min("),
        "no unexpected builtin:\n{wgsl}"
    );
    // An odd constant exponent on a possibly-negative base is one `select` over
    // `pow(abs(x), c)`; an even one needs no sign repair at all.
    let cube = wgsl.split("fn cube").nth(1).expect("cube helper");
    assert!(
        cube.contains("select(") && cube.contains("abs("),
        "pow(x, 3.0) repairs the sign of a negative base:\n{cube}"
    );
    let fourth = wgsl.split("fn fourth").nth(1).expect("fourth helper");
    assert!(
        !fourth.contains("select("),
        "an even exponent needs no sign repair:\n{fourth}"
    );
    assert!(
        wgsl.contains("pow("),
        "non-integer constant keeps plain pow:\n{wgsl}"
    );
}

/// `powf(-2.0, 3.0)` is `-8` both for a constant and for a runtime exponent.
///
/// The reviewer's point: a constant exponent used to stay in WGSL's undefined
/// domain while the same value arriving at runtime was exact, which is a trap
/// for a shader author. Both forms now follow C. The GPU side proves it on the
/// hardware; this pins the emitted shape, and the GPU half runs the same inputs
/// through the runtime path.
#[test]
fn pow_of_a_negative_base_is_signed_for_constant_and_runtime_exponents() {
    const IR: &str = r#"
declare i32 @storage_read_u32(i32, i32, i32)
declare void @storage_write_f32(i32, i32, i32, float)
define dso_local void @cs_main(i32 %id) {
start:
  %slot = mul i32 %id, 2
  %x_bits = call i32 @storage_read_u32(i32 0, i32 1, i32 %slot)
  %next = add i32 %slot, 1
  %y_bits = call i32 @storage_read_u32(i32 0, i32 1, i32 %next)
  %x = bitcast i32 %x_bits to float
  %y = bitcast i32 %y_bits to float
  %r = call float @llvm.pow.f32(float %x, float %y)
  call void @storage_write_f32(i32 0, i32 2, i32 %id, float %r)
  ret void
}
"#;
    let translated = translate(IR).expect("pow lowers");
    // The constant form: `pow(-2, 3)` in hand-written IR keeps the literal
    // exponent and must still be signed.
    let constant = r#"
declare void @storage_write_f32(i32, i32, i32, float)
define dso_local void @cs_main(i32 %id) {
start:
  %p = call float @llvm.pow.f32(float -2.000000e+00, float 3.000000e+00)
  call void @storage_write_f32(i32 0, i32 0, i32 %id, float %p)
  ret void
}
"#;
    let constant_translated = translate(constant).expect("constant pow lowers");
    assert!(
        constant_translated.wgsl.contains("select(") && constant_translated.wgsl.contains("abs("),
        "powf(-2.0, 3.0) must repair the sign:\n{}",
        constant_translated.wgsl
    );

    let Some((device, queue)) = device() else {
        assert!(
            !gpu_required(),
            "ORNIS_REQUIRE_GPU is set but no wgpu device"
        );
        eprintln!("SKIPPED (no wgpu device)");
        return;
    };
    for &(x, y) in POW_CASES {
        let words = [x.to_bits(), y.to_bits()];
        let actual = run_two_word_kernel(&device, &queue, &translated.wgsl, &words);
        let got = f32::from_bits(actual);
        let want = x.powf(y);
        assert!(
            if want.is_nan() {
                got.is_nan()
            } else {
                got.to_bits() == want.to_bits()
            },
            "powf({x:e}, {y:e}): gpu {got:e}, C {want:e}"
        );
    }
}

/// The `powf` inputs [`pow_of_a_negative_base_is_signed_for_constant_and_runtime_exponents`]
/// dispatches: odd and even integer exponents on a negative base, a
/// non-integer exponent, and `0` raised to a negative power.
const POW_CASES: &[(f32, f32)] = &[
    (-2.0, 3.0),
    (-2.0, 2.0),
    (-2.0, 5.0),
    (-2.0, 0.5),
    (2.0, 3.0),
    (0.0, -2.0),
    (0.0, -3.0),
];

/// Constant negative integer exponent on negative base computes correctly.
#[test]
fn pow_constant_negative_base() {
    // Constant form: `pow(-2, 3)` and `pow(-2, -3)` with literal operands must emit sign repair.
    let ir_neg3 = r#"
declare void @storage_write_f32(i32, i32, i32, float)
define dso_local void @cs_main(i32 %id) {
start:
  %p1 = call float @llvm.pow.f32(float -2.0, float 3.0)
  call void @storage_write_f32(i32 0, i32 0, i32 0, float %p1)
  %p2 = call float @llvm.pow.f32(float -2.0, float -3.0)
  call void @storage_write_f32(i32 0, i32 0, i32 1, float %p2)
  ret void
}
"#;
    let translated = translate(ir_neg3).expect("constant pow lowers");
    assert!(
        translated.wgsl.contains("select(") && translated.wgsl.contains("abs("),
        "constant pow(-2.0, 3.0) and pow(-2.0, -3.0) must emit sign repair"
    );
    let Some(results) = gpu_outputs(&translated) else {
        return;
    };
    // The IR writes two f32 results to storage_0_0 at lanes 0 and 1
    assert!(
        results.len() >= 2,
        "expected at least 2 f32 results, got {}",
        results.len()
    );
    let result1_bits = results[0].to_bits();
    let result2_bits = results[1].to_bits();
    assert_eq!(
        result1_bits,
        (-8.0_f32).to_bits(),
        "pow(-2.0, 3.0): got {:#010x}, want {:#010x}",
        result1_bits,
        (-8.0_f32).to_bits()
    );
    // libm::powf(-2.0, -3.0) = -0.125
    assert_eq!(
        result2_bits,
        (-0.125_f32).to_bits(),
        "pow(-2.0, -3.0): got {:#010x}, want {:#010x}",
        result2_bits,
        (-0.125_f32).to_bits()
    );
}

/// Constant `pow(0.0, -n)` emits plain `pow`, which is undefined in WGSL.
/// The test verifies the constant form does NOT emit the runtime `+inf` select.
#[test]
fn pow_constant_zero_to_negative_exponent_emits_undefined_pow() {
    // Verify that a constant negative integer exponent on a zero base does not
    // emit the runtime `+inf` select. The lowering should recognize the const form
    // and emit plain `pow`, which is left undefined in WGSL (the documented behavior).
    // Use abs(0.0) to get a 0.0 known to be non-negative, with const exponent.
    let ir_const = r#"
declare void @storage_write_f32(i32, i32, i32, float)
define dso_local void @cs_main(i32 %id) {
start:
  %zero = call float @llvm.fabs.f32(float -0.0)
  %p1 = call float @llvm.pow.f32(float %zero, float -2.0)
  call void @storage_write_f32(i32 0, i32 0, i32 0, float %p1)
  %p2 = call float @llvm.pow.f32(float %zero, float -3.0)
  call void @storage_write_f32(i32 0, i32 0, i32 1, float %p2)
  ret void
}
"#;
    let translated_const = translate(ir_const).expect("const pow(abs(0), -n) lowers");
    // The const form should emit plain pow, not the runtime +inf select.
    // The runtime +inf select is emitted as bitcast<f32>(opaque_zero ^ 2139095040u)
    // (0x7f800000), XOR-ed with a private zero so Tint cannot fold it to +inf.
    assert!(
        translated_const.wgsl.contains("pow("),
        "const pow(abs(0), -n) must include plain pow; got:\n{}",
        translated_const.wgsl
    );
    assert!(
        !translated_const.wgsl.contains("2139095040u"),
        "const pow(abs(0), -n) must NOT emit +inf select bitcast; got:\n{}",
        translated_const.wgsl
    );

    // Contrast: IR with runtime base and runtime exponent should emit the +inf
    // select for zero base with negative exponent. This proves the bitcast pattern
    // is the real runtime +inf select.
    let ir_runtime = r#"
declare i32 @storage_read_u32(i32, i32, i32)
declare void @storage_write_f32(i32, i32, i32, float)
define dso_local void @cs_main(i32 %id) {
start:
  %base_bits = call i32 @storage_read_u32(i32 0, i32 1, i32 0)
  %exp_bits = call i32 @storage_read_u32(i32 0, i32 1, i32 1)
  %base = bitcast i32 %base_bits to float
  %exp = bitcast i32 %exp_bits to float
  %r = call float @llvm.pow.f32(float %base, float %exp)
  call void @storage_write_f32(i32 0, i32 0, i32 0, float %r)
  ret void
}
"#;
    let translated_runtime = translate(ir_runtime).expect("runtime pow(base, exp) lowers");
    // The runtime form *must* emit the +inf select for zero base with negative exponent.
    assert!(
        translated_runtime.wgsl.contains("2139095040u"),
        "runtime pow(base, exp) must emit +inf select bitcast for zero handling; got:\n{}",
        translated_runtime.wgsl
    );
}

/// A linked libm body is dead code: the call lowers to the builtin and the
/// software implementation stays out of the WGSL.
#[test]
fn a_defined_libm_body_is_not_translated() {
    let ir = r#"
declare void @storage_write_f32(i32, i32, i32, float)
define dso_local float @_RNvNtNtCsgbZAWc0afCF_4libm4math4sinf4sinf(float %x) {
start:
  %wrong = fmul float %x, 2.000000e+00
  ret float %wrong
}
define dso_local void @cs_main(i32 %id) {
start:
  %v = call float @_RNvNtNtCsgbZAWc0afCF_4libm4math4sinf4sinf(float 5.000000e-01)
  call void @storage_write_f32(i32 0, i32 0, i32 %id, float %v)
  ret void
}
"#;
    let translated = translate(ir).expect("the call is a builtin even with a body present");
    assert!(
        translated.wgsl.contains("sin("),
        "the builtin is emitted:\n{}",
        translated.wgsl
    );
    assert!(
        !translated.wgsl.contains("4libm4math"),
        "the body is not lowered:\n{}",
        translated.wgsl
    );
}

/// Two modules defining one symbol differently is an error, not a coin flip.
#[test]
fn two_modules_defining_one_symbol_differently_are_rejected() {
    let (first, second) = CONFLICTING_CLOSURE;
    let error = ornis_llvm2gpu::translate_modules_with_meta_and_sampling(
        &[first, second],
        Default::default(),
    )
    .expect_err("a conflicting symbol cannot be translated");
    let message = error.to_string();
    assert!(message.contains("ornis_conflict"), "{message}");
    assert!(
        message.contains("different bodies"),
        "the message must say why: {message}"
    );
}

/// The same symbol defined the same way in two modules is folded, not rejected.
///
/// A generic instantiation two crates share is emitted in both modules; the
/// linker folds such a `linkonce_odr` copy, and so does this merge.
#[test]
fn identical_definitions_in_two_modules_are_folded() {
    let (first, _) = CONFLICTING_CLOSURE;
    let translated = ornis_llvm2gpu::translate_modules_with_meta_and_sampling(
        &[first, first],
        Default::default(),
    )
    .expect("an identical duplicate is folded");
    assert_eq!(translated.entries, ["cs_main"]);
}

/// One input record of the cross-crate fixture: `(x, y, z, phase)`.
const CROSS_CRATE_INPUT: [[f32; 4]; 8] = [
    [-0.75, 0.25, -0.5, 0.125],
    [0.0, 0.5, 0.0, 0.0],
    [0.5, -0.25, 0.75, -0.125],
    [1.75, 1.5, -1.0, 0.25],
    [-2.0, 0.0, 0.5, 0.5],
    [0.125, 0.125, -0.125, -0.5],
    [3.0, -1.5, 1.25, 0.0],
    [-0.5, 2.0, -2.0, 0.75],
];

/// The uniform the parity gate binds: `(unused vec4, weight, terms)`.
const CROSS_CRATE_WEIGHT: f32 = 0.75;
/// The loop trip counts the parity gate binds.
///
/// rustc partially unrolls `weighted_sum` by four, so the generated WGSL has a
/// `n < 4` prologue, a ×4 body loop and a remainder loop. One value would only
/// exercise one of those paths: `0` and `3` stay in the prologue, `4` runs the
/// ×4 body exactly once with no remainder, and `7` runs it once plus a
/// three-iteration remainder. Together they cover every branch of the lowered
/// loop, on the GPU.
const CROSS_CRATE_TERMS_SWEEP: [u32; 4] = [0, 3, 4, 7];

/// The relative tolerance of the parity gate: `1e-4 * expected.abs().max(1.0)`.
///
/// This is applied to the whole summed expression. WGSL binds `sin`, `cos`, `tan`,
/// `exp`, `log`, `pow` and `atan2` only to *inherited* accuracy — "as accurate as
/// the implementation's `f32` library" — without a ulp budget. The tolerance is
/// approximately 840 times the `f32` epsilon (`1.19e-7`) and above the spread of
/// the libm bodies this crate replaces. A wrong builtin would swap one function for
/// another and not land inside the bound; a zero substituted for a call shows up as
/// a full-expression difference. The summed test does NOT compare fmodf bit-exact;
/// see the dedicated `fmod_on_the_gpu_matches_c_bit_for_bit` test for that.
const CROSS_CRATE_RELATIVE_TOLERANCE: f32 = 1e-4;

/// The cross-crate shader's result on the GPU equals the CPU evaluation of the
/// same expression.
/// This is the parity gate the issue asks for: the *same* arithmetic, spelled
/// once in `ornis_gpu_shaders_cross_crate::evaluate`, runs on the CPU through
/// the workspace crate's plain `pub fn`s and `libm`, and on the GPU through the
/// linked closure the translator lowered. A cross-crate call that lowered to
/// something else — or to nothing, with a zero substituted — shows up here as a
/// mismatch on at least one record.
///
/// Every term is compared at `1e-4` relative, which is the tolerance derived in
/// [`CROSS_CRATE_RELATIVE_TOLERANCE`]. The comparison is bit-exact for `fmodf`
/// only in the dedicated `fmod_on_the_gpu_matches_c_bit_for_bit` test.
///
/// `None` (a logged skip) when the wasm32 target or a GPU adapter is missing;
/// the CI GPU shard sets `ORNIS_REQUIRE_GPU`, which turns a missing adapter into
/// a failure.
#[test]
fn the_cross_crate_shader_matches_the_cpu_on_gpu() {
    let Some(modules) = compile_closure_modules("ornis-gpu-shaders-cross-crate") else {
        return;
    };
    let refs: Vec<&str> = modules.iter().map(String::as_str).collect();
    let translated =
        ornis_llvm2gpu::translate_modules_with_meta_and_sampling(&refs, Default::default())
            .expect("the linked closure translates");
    let Some((device, queue)) = device() else {
        assert!(
            !gpu_required(),
            "ORNIS_REQUIRE_GPU is set but no wgpu device"
        );
        eprintln!("SKIPPED (no wgpu device)");
        return;
    };
    for terms in CROSS_CRATE_TERMS_SWEEP {
        let actual = run_cross_crate_kernel(&device, &queue, &translated.wgsl, terms);
        assert_eq!(
            actual.len(),
            CROSS_CRATE_INPUT.len(),
            "the kernel must write one word per record"
        );
        for (index, (got, record)) in actual.iter().zip(CROSS_CRATE_INPUT.iter()).enumerate() {
            let [x, y, z, phase] = *record;
            let expected =
                ornis_gpu_shaders_cross_crate::evaluate(x, y, z, phase, CROSS_CRATE_WEIGHT, terms);
            // `-inf - -inf` is NaN, so a shared non-finite result has to be
            // compared by identity. Finite values keep the relative allowance.
            let finite = got.is_finite() && expected.is_finite();
            let difference = if finite { (got - expected).abs() } else { 0.0 };
            let allowance = CROSS_CRATE_RELATIVE_TOLERANCE * expected.abs().max(1.0);
            let matches = if finite {
                difference <= allowance
            } else {
                got.to_bits() == expected.to_bits()
            };
            assert!(
                matches,
                "terms {terms} record {index} ({record:?}): gpu {got}, cpu {expected}, \
                 difference {difference} over the {allowance} allowance"
            );
        }
    }
}

/// `f32` words in one cross-crate input record: `(x, y, z, phase)`.
const CROSS_CRATE_RECORD_WORDS: usize = 4;
/// The uniform block: a `vec4<f32>` and the weight at its 16-byte boundary.
const CROSS_CRATE_UNIFORM_BYTES: u64 = 32;
/// `f32` slots in that block; the weight is the first scalar after the vector.
const CROSS_CRATE_UNIFORM_SLOTS: usize = 8;
/// Index of the weight slot in the block above.
const CROSS_CRATE_WEIGHT_SLOT: usize = 4;
/// Index of the loop trip count, the `u32` field after the weight.
const CROSS_CRATE_TERMS_SLOT: usize = 5;
/// Bytes one `f32` occupies in a buffer.
const WORD_BYTES: usize = 4;

/// A `(group, binding)` storage buffer description for the parity kernel.
fn storage_entry(binding: u32, read_only: bool) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::COMPUTE,
        ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Storage { read_only },
            has_dynamic_offset: false,
            min_binding_size: None,
        },
        count: None,
    }
}

/// A buffer the parity kernel binds, written once before the dispatch.
fn filled_buffer(
    device: &wgpu::Device,
    label: &str,
    size: u64,
    usage: wgpu::BufferUsages,
) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size,
        usage: usage | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

/// Write `contents` into `buffer` before the dispatch.
fn upload(queue: &wgpu::Queue, buffer: &wgpu::Buffer, contents: &[u8]) {
    queue.write_buffer(buffer, 0, contents);
}

/// Bindings the cross-crate parity kernel expects: a uniform and two storage
/// buffers, which the scalar `run_compute_with_input` harness does not cover.
fn run_cross_crate_kernel(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    wgsl: &str,
    terms: u32,
) -> Vec<f32> {
    const RECORDS: usize = CROSS_CRATE_INPUT.len();
    let bytes = (RECORDS * CROSS_CRATE_RECORD_WORDS * WORD_BYTES) as u64;
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("cross-crate"),
        source: wgpu::ShaderSource::Wgsl(wgsl.into()),
    });
    let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("cross-crate layout"),
        entries: &[
            wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::COMPUTE,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            },
            storage_entry(1, true),
            storage_entry(2, false),
        ],
    });
    // The uniform is `vec4<f32>` then `f32` at 16 bytes, std140.
    let mut uniform = [0f32; CROSS_CRATE_UNIFORM_SLOTS];
    uniform[CROSS_CRATE_WEIGHT_SLOT] = CROSS_CRATE_WEIGHT;
    // The trip count is a `u32` field; the words are uploaded as raw bits, so
    // reinterpreting the integer as an `f32` slot keeps its bit pattern.
    uniform[CROSS_CRATE_TERMS_SLOT] = f32::from_bits(terms);
    let uniform_bytes: Vec<u8> = uniform.iter().flat_map(|word| word.to_le_bytes()).collect();
    let uniform_buffer = filled_buffer(
        device,
        "cross-crate uniform",
        CROSS_CRATE_UNIFORM_BYTES,
        wgpu::BufferUsages::UNIFORM,
    );
    upload(queue, &uniform_buffer, &uniform_bytes);
    let input_bytes: Vec<u8> = CROSS_CRATE_INPUT
        .iter()
        .flatten()
        .flat_map(|value| value.to_le_bytes())
        .collect();
    let input_buffer = filled_buffer(
        device,
        "cross-crate input",
        bytes,
        wgpu::BufferUsages::STORAGE,
    );
    upload(queue, &input_buffer, &input_bytes);
    let output_buffer = filled_buffer(
        device,
        "cross-crate output",
        bytes,
        wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
    );
    upload(queue, &output_buffer, &vec![0u8; bytes as usize]);
    let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("cross-crate bg"),
        layout: &layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform_buffer.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: input_buffer.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: output_buffer.as_entire_binding(),
            },
        ],
    });
    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("cross-crate pl"),
        bind_group_layouts: &[Some(&layout)],
        immediate_size: 0,
    });
    let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("cross-crate pipeline"),
        layout: Some(&pipeline_layout),
        module: &shader,
        entry_point: Some("cs_main"),
        compilation_options: Default::default(),
        cache: None,
    });
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("cross-crate readback"),
        size: bytes,
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let mut encoder =
        device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("enc") });
    {
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("cross-crate pass"),
            timestamp_writes: None,
        });
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &bind_group, &[]);
        pass.dispatch_workgroups(1, 1, 1);
    }
    encoder.copy_buffer_to_buffer(&output_buffer, 0, &readback, 0, bytes);
    queue.submit([encoder.finish()]);
    map_bytes(device, &readback)
        .chunks_exact(WORD_BYTES)
        .take(RECORDS)
        .map(|chunk| f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]))
        .collect()
}

/// `fmodf` on the GPU matches C bit for bit on every documented corner.
///
/// This is the gate the contract needs and the old `x - y * trunc(x / y)`
/// spelling failed: a large quotient (`fmodf(1e8, 3)` used to be `0`), the sign
/// of a zero (`fmodf(-0, y)` used to be `+0`), an infinite divisor (`NaN`
/// instead of `x`), and the cases that must be `NaN`. The dividend and the
/// divisor arrive through the input buffer, so both are runtime values — the
/// lowering cannot constant-fold any of them.
#[test]
fn fmod_on_the_gpu_matches_c_bit_for_bit() {
    const IR: &str = r#"
declare i32 @storage_read_u32(i32, i32, i32)
declare void @storage_write_f32(i32, i32, i32, float)
declare float @_RNvNtNtCsgbZAWc0afCF_4libm4math4fmod5fmodf(float, float)
define dso_local void @cs_main(i32 %id) {
start:
  %slot = mul i32 %id, 2
  %x_bits = call i32 @storage_read_u32(i32 0, i32 1, i32 %slot)
  %next = add i32 %slot, 1
  %y_bits = call i32 @storage_read_u32(i32 0, i32 1, i32 %next)
  %x = bitcast i32 %x_bits to float
  %y = bitcast i32 %y_bits to float
  %r = call float @_RNvNtNtCsgbZAWc0afCF_4libm4math4fmod5fmodf(float %x, float %y)
  call void @storage_write_f32(i32 0, i32 2, i32 %id, float %r)
  ret void
}
"#;
    let translated = translate(IR).expect("fmodf lowers");
    assert!(
        translated.wgsl.contains("select(") && translated.wgsl.contains("fmod"),
        "fmodf WGSL must contain the loop guard (select with invalid||keep_x condition)"
    );
    let Some((device, queue)) = device() else {
        assert!(
            !gpu_required(),
            "ORNIS_REQUIRE_GPU is set but no wgpu device"
        );
        eprintln!("SKIPPED (no wgpu device)");
        return;
    };
    for &(x, y) in FMOD_CASES {
        let words = [x.to_bits(), y.to_bits()];
        let actual = run_two_word_kernel(&device, &queue, &translated.wgsl, &words);
        let got = f32::from_bits(actual);
        let want = x % y;
        // The host reference mirrors the emitted WGSL, so this also proves the
        // shader implements the algorithm that copy documents.
        assert_eq!(
            ornis_llvm2gpu::fmod_reference(x, y).to_bits(),
            if want.is_nan() {
                f32::NAN.to_bits()
            } else {
                want.to_bits()
            },
            "the host reference disagrees with C for fmodf({x:e}, {y:e})"
        );
        assert!(
            if want.is_nan() {
                got.is_nan()
            } else {
                got.to_bits() == want.to_bits()
            },
            "fmodf({x:e} [{:#010x}], {y:e} [{:#010x}]): gpu {got:e} [{:#010x}], \
             C {want:e} [{:#010x}]",
            x.to_bits(),
            y.to_bits(),
            got.to_bits(),
            want.to_bits()
        );
    }
}

/// The `fmodf` inputs [`fmod_on_the_gpu_matches_c_bit_for_bit`] dispatches.
///
/// One of each case the contract names, including the sign of a zero and the
/// quotient past `2^24` the rounded formula got wrong.
const FMOD_CASES: &[(f32, f32)] = &[
    (1e8, 3.0),
    (1e8, 7.0),
    (-1e8, 3.0),
    (1e7, 3.0),
    (-0.0, 3.0),
    (0.0, -3.0),
    (-6.0, 3.0),
    (6.0, 3.0),
    (1.0, f32::INFINITY),
    (1.0, f32::NEG_INFINITY),
    (-2.5, f32::INFINITY),
    (f32::INFINITY, 3.0),
    (f32::NEG_INFINITY, 3.0),
    (3.0, 0.0),
    (0.0, 0.0),
    (-0.0, 0.0),
    (3.0, f32::NAN),
    (f32::NAN, 3.0),
    (5.5, 2.0),
    (-5.5, 2.0),
    (1.0, 3.0),
    (0.5, 0.25),
    (f32::MAX, f32::MIN_POSITIVE),
    (1e-38, 1e-45),
];

/// fmodf reduction loop guard prevents infinite iterations on wrapping shifts.
///
/// Edge cases like `|x| < |y|`, ±0, ±∞ divisor, and NaN divisor trigger the
/// guard that initializes shift to 0, so the loop never runs (or runs only once
/// for initial remainder). Without the guard, wrapping u32 subtraction would
/// produce a huge u32 value, causing the loop to iterate ~6e8 times and timeout
/// (exceeding wall-clock bounds that would fail on that many iterations).
#[test]
fn fmod_reduction_loop_guard_prevents_timeout_on_edge_cases() {
    const IR: &str = r#"
declare i32 @storage_read_u32(i32, i32, i32)
declare void @storage_write_f32(i32, i32, i32, float)
declare float @_RNvNtNtCsgbZAWc0afCF_4libm4math4fmod5fmodf(float, float)
define dso_local void @cs_main(i32 %id) {
start:
  %slot = mul i32 %id, 2
  %x_bits = call i32 @storage_read_u32(i32 0, i32 1, i32 %slot)
  %next = add i32 %slot, 1
  %y_bits = call i32 @storage_read_u32(i32 0, i32 1, i32 %next)
  %x = bitcast i32 %x_bits to float
  %y = bitcast i32 %y_bits to float
  %r = call float @_RNvNtNtCsgbZAWc0afCF_4libm4math4fmod5fmodf(float %x, float %y)
  call void @storage_write_f32(i32 0, i32 2, i32 %id, float %r)
  ret void
}
"#;
    let translated = translate(IR).expect("fmodf edge cases lower");
    // Check the shift guard is emitted: a line with shift assignment select(..., 0u, (... || ...))
    let has_shift_guard = translated.wgsl.lines().any(|line| {
        let trimmed = line.trim();
        trimmed.contains("shift")
            && trimmed.contains("= select(")
            && trimmed.contains("0u")
            && trimmed.contains("||")
    });
    assert!(
        has_shift_guard,
        "fmodf WGSL must emit shift guard line: shift = select(..., 0u, (... || ...)); got:\n{}",
        translated.wgsl
    );
    let Some((device, queue)) = device() else {
        eprintln!("SKIPPED (no wgpu device)");
        return;
    };
    const EDGE_CASES: &[(f32, f32)] = &[
        (1.0, 3.0),
        (-0.0, 3.0),
        (1.0, f32::INFINITY),
        (1.0, f32::NEG_INFINITY),
        (1.0, f32::NAN),
    ];
    for &(x, y) in EDGE_CASES {
        let start = std::time::Instant::now();
        let words = [x.to_bits(), y.to_bits()];
        let actual = run_two_word_kernel(&device, &queue, &translated.wgsl, &words);
        let elapsed = start.elapsed();
        let got = f32::from_bits(actual);
        let want = x % y;
        assert!(
            elapsed.as_secs_f32() < 2.0,
            "fmodf({x:e}, {y:e}) dispatched in {elapsed:?}, must finish within 2s (guard prevents 6e8 iterations)"
        );
        assert!(
            if want.is_nan() {
                got.is_nan()
            } else {
                got.to_bits() == want.to_bits()
            },
            "fmodf({x:e}, {y:e}): gpu {got:e}, C {want:e}"
        );
    }
}

/// Create a bind group from storage buffers at bindings 1 and 2.
/// Dispatch `cs_main` over one input pair and read the single `f32` result.
///
/// The kernel writes one word per invocation, so the result is the first word
/// of the output buffer; `run_compute_with_input` binds storage at group 0 and
/// a `u32` input at binding 1, which is the same layout with the read-only and
/// writable roles swapped, so this builds its own group.
fn run_two_word_kernel(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    wgsl: &str,
    words: &[u32; 2],
) -> u32 {
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("fmod"),
        source: wgpu::ShaderSource::Wgsl(wgsl.into()),
    });
    let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("fmod layout"),
        entries: &[storage_entry(1, true), storage_entry(2, false)],
    });
    let input_bytes: Vec<u8> = words.iter().flat_map(|word| word.to_le_bytes()).collect();
    let input = filled_buffer(device, "fmod input", 8, wgpu::BufferUsages::STORAGE);
    upload(queue, &input, &input_bytes);
    let output = filled_buffer(
        device,
        "fmod output",
        4,
        wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
    );
    upload(queue, &output, &[0u8; 4]);
    let bytes = run_compute_kernel(&ComputeKernelSetup {
        device,
        queue,
        shader: &shader,
        layout: &layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 1,
                resource: input.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: output.as_entire_binding(),
            },
        ],
        source: &output,
        readback_size: 4,
    });
    u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])
}

/// Calls the translator must refuse rather than guess.
///
/// Every one of these is a libm-shaped name the lowering deliberately does not
/// map, and the failure has to name the callee so a kernel author knows what
/// happened instead of facing "outside the supported subset".
#[test]
fn libm_shapes_outside_the_mapping_are_rejected_by_name() {
    // `sincosf` returns a `{ float, float }` pair (#292): a call with a body or
    // without one must both be rejected, and the intrinsic that rustc spells
    // for it must not be swallowed by the `llvm.sin` prefix.
    let sincos_body = r#"
declare void @storage_write_f32(i32, i32, i32, float)
define dso_local { float, float } @_RNvNtNtCsgbZAWc0afCF_4libm4math7sincosf7sincosf(float %x) {
start:
  %r = insertvalue { float, float } zeroinitializer, float %x, 0
  ret { float, float } %r
}
define dso_local void @cs_main(i32 %id) {
start:
  %v = call float @_RNvNtNtCsgbZAWc0afCF_4libm4math7sincosf7sincosf(float 5.000000e-01)
  call void @storage_write_f32(i32 0, i32 0, i32 %id, float %v)
  ret void
}
"#;
    let error = translate(sincos_body).expect_err("sincosf has no aggregate return yet");
    let error_str = error.to_string();
    assert!(
        error_str.contains("sincosf"),
        "the rejection must name sincosf: {error}"
    );

    let sincos_intrinsic = r#"
declare void @storage_write_f32(i32, i32, i32, float)
declare { float, float } @llvm.sincos.f32(float)
define dso_local void @cs_main(i32 %id) {
start:
  %v = call float @llvm.sincos.f32(float 5.000000e-01)
  call void @storage_write_f32(i32 0, i32 0, i32 %id, float %v)
  ret void
}
"#;
    let error = translate(sincos_intrinsic).expect_err("llvm.sincos is not a sin call");
    assert!(
        error.to_string().contains("sincos"),
        "`llvm.sin` must not swallow `llvm.sincos`: {error}"
    );

    // `llvm.powi.f32` takes an `i32` exponent: `pow` over an integer is a
    // different operation from `powf`, so it is not mapped to one.
    let powi = r#"
declare void @storage_write_f32(i32, i32, i32, float)
declare float @llvm.powi.f32(float, i32)
define dso_local void @cs_main(i32 %id) {
start:
  %v = call float @llvm.powi.f32(float 2.000000e+00, i32 3)
  call void @storage_write_f32(i32 0, i32 0, i32 %id, float %v)
  ret void
}
"#;
    let error = translate(powi).expect_err("llvm.powi is not llvm.pow");
    assert!(
        error.to_string().contains("powi"),
        "the rejection must name powi: {error}"
    );

    // An arity the C prototype does not have: `powf` is binary and `sqrtf`
    // unary, so a three-argument or one-argument call is not a libm call.
    for (callee, args) in [
        (
            "_RNvNtNtCsgbZAWc0afCF_4libm4math4powf4powf",
            "float, float, float",
        ),
        (
            "_RNvNtNtCsgbZAWc0afCF_4libm4math4sqrt5sqrtf",
            "float, float",
        ),
        ("_RNvNtNtCsgbZAWc0afCF_4libm4math6atan2f6atan2f", "float"),
    ] {
        let values = args
            .split(", ")
            .map(|ty| format!("{ty} 1.000000e+00"))
            .collect::<Vec<_>>()
            .join(", ");
        let ir = format!(
            r#"
declare void @storage_write_f32(i32, i32, i32, float)
declare float @{callee}({args})
define dso_local void @cs_main(i32 %id) {{
start:
  %v = call float @{callee}({values})
  call void @storage_write_f32(i32 0, i32 0, i32 %id, float %v)
  ret void
}}
"#
        );
        let error = translate(&ir).expect_err("a wrong arity cannot be a libm call");
        assert!(
            error.to_string().contains(callee),
            "the rejection must name {callee}: {error}"
        );
    }
}

/// The closure's WGSL must not depend on the order its modules arrive in.
///
/// `xtask build-shaders` collects the per-crate IR from cargo's artifact list,
/// and cargo reports artifacts in build-completion order — which a parallel
/// build does not keep stable between machines. The checked-in artifact drifted
/// for exactly that reason, so the merge sorts its functions by name and this
/// test pins it with three hand-written modules: the root defines the entry and
/// each dependency owns one helper, so only their order varies.
#[test]
fn the_linked_wgsl_does_not_depend_on_module_order() {
    let root = r#"
declare void @storage_write_f32(i32, i32, i32, float)
declare float @ornis_alpha(float)
declare float @ornis_beta(float)
define dso_local void @cs_main(i32 %id) {
start:
  %a = call float @ornis_alpha(float 1.000000e+00)
  %b = call float @ornis_beta(float %a)
  call void @storage_write_f32(i32 0, i32 0, i32 %id, float %b)
  ret void
}
"#;
    let alpha = r#"
define dso_local float @ornis_alpha(float %x) {
start:
  %r = fmul float %x, 2.000000e+00
  ret float %r
}
"#;
    let beta = r#"
define dso_local float @ornis_beta(float %x) {
start:
  %r = fadd float %x, 1.000000e+00
  ret float %r
}
"#;
    let forward = ornis_llvm2gpu::translate_modules_with_meta_and_sampling(
        &[root, alpha, beta],
        Default::default(),
    )
    .expect("the closure translates");
    let swapped = ornis_llvm2gpu::translate_modules_with_meta_and_sampling(
        &[root, beta, alpha],
        Default::default(),
    )
    .expect("the swapped closure translates");
    assert_eq!(
        forward.wgsl, swapped.wgsl,
        "swapping two dependency modules changed the emitted WGSL"
    );
    assert_eq!(forward.entries, swapped.entries);
}

/// Two symbols that differ only in a crate hash must stay two WGSL functions.
///
/// A hash is exactly what normalisation drops, so two versions of a crate (or
/// two legacy monomorphizations) can collapse to one name. The body fingerprint
/// has to keep them apart without reintroducing the environment-dependent
/// hash, and the result must not change when the hashes do.
#[test]
fn colliding_stable_names_stay_distinct_and_deterministic() {
    fn with_hashes(first: &str, second: &str) -> String {
        const IR: &str = r#"
declare void @storage_write_f32(i32, i32, i32, float)
define float @_RNvNtNtCsFIRST_4demo4math3add3add(float %x, float %y) {
start:
  %r = fadd float %x, %y
  ret float %r
}
define float @_RNvNtNtCsSECOND_4demo4math3add3add(float %x, float %y) {
start:
  %r = fmul float %x, %y
  ret float %r
}
define void @cs_main(i32 %id) {
start:
  %a = call float @_RNvNtNtCsFIRST_4demo4math3add3add(float 1.000000e+00, float 2.000000e+00)
  %b = call float @_RNvNtNtCsSECOND_4demo4math3add3add(float %a, float 3.000000e+00)
  call void @storage_write_f32(i32 0, i32 0, i32 %id, float %b)
  ret void
}
"#;
        IR.replace("FIRST", first).replace("SECOND", second)
    }
    let forward = translate(&with_hashes("aaa", "bbb")).expect("the collision translates");
    let swapped = translate(&with_hashes("ccc", "ddd")).expect("the swapped hashes translate");
    assert_eq!(
        forward.wgsl, swapped.wgsl,
        "changing only the crate hashes changed the emitted WGSL"
    );
    let parsed = naga::front::wgsl::parse_str(&forward.wgsl).expect("the WGSL parses");
    let mut names: Vec<String> = parsed
        .functions
        .iter()
        .filter_map(|(_, function)| function.name.clone())
        .filter(|name| name.starts_with("_RNvNtNtCs_4demo4math3add3add"))
        .collect();
    names.sort();
    assert_eq!(
        names.len(),
        2,
        "both helpers must be in the module: {names:?}"
    );
    assert_ne!(
        names[0], names[1],
        "the two helpers collapsed to one WGSL name"
    );
}

/// The real `libm` crate still translates when its bodies contain `load volatile`.
///
/// These were the functions #291 named: their C sources force evaluation with
/// `read_volatile`, and the translator used to reject the resulting
/// `load volatile`. `expf` and `atan2f` are now WGSL builtins, so the call is
/// substituted and the software body is not lowered. `atanf` is not in that
/// mapping, so its real body — volatile loads and `switch` tables — is lowered
/// and the mangled name, with the build hash normalised away, stays in the module.
#[test]
fn libm_expf_atanf_atan2f_translate_from_the_real_crate() {
    let Some(libm) = compile_libm_ir() else {
        return;
    };
    assert!(
        libm.contains("load volatile"),
        "the compiled libm IR no longer exercises the volatile path this test pins"
    );
    let expf = defined_symbol(&libm, "4expf4expf");
    let atanf = defined_symbol(&libm, "5atanf5atanf");
    let atan2f = defined_symbol(&libm, "6atan2f6atan2f");
    let root = format!(
        r#"
declare float @{expf}(float)
declare float @{atanf}(float)
declare float @{atan2f}(float, float)
define dso_local noundef float @cs_main(i32 noundef %id) {{
start:
  %x = uitofp i32 %id to float
  %e = call float @{expf}(float %x)
  %a = call float @{atanf}(float %x)
  %t = call float @{atan2f}(float %x, float 2.000000e+00)
  %ea = fadd float %e, %a
  %out = fadd float %ea, %t
  ret float %out
}}
"#
    );
    let translated = ornis_llvm2gpu::translate_types_modules_and_workgroup(
        &[root.as_str(), libm.as_str()],
        &[],
        ornis_gpu_abi::symbols::CS_WORKGROUP,
    )
    .expect("the real libm volatile paths translate");
    assert_eq!(translated.entries, ["cs_main"]);
    assert!(
        translated.wgsl.contains("exp(") && translated.wgsl.contains("atan2("),
        "expf and atan2f must lower to WGSL builtins:\n{}",
        translated.wgsl
    );
    assert!(
        !translated.wgsl.contains("4expf4expf") && !translated.wgsl.contains("6atan2f6atan2f"),
        "builtin libm bodies must not be lowered:\n{}",
        translated.wgsl
    );
    assert!(
        translated.wgsl.contains("5atanf5atanf"),
        "atanf is not a builtin and must be lowered from its real body:\n{}",
        translated.wgsl
    );
    // `emit` already validated the module; parsing the text again keeps the
    // requirement visible in the test and catches a writer/parser disagreement.
    naga::front::wgsl::parse_str(&translated.wgsl).expect("the emitted WGSL parses");
    assert!(
        !translated.compute_spirv.is_empty(),
        "the volatile kernel must emit SPIR-V"
    );
}
/// The closure survives a warm target and a global `RUSTFLAGS`, through the
/// shipping `xtask` code path.
///
/// The CI test shard runs `cargo test --workspace` first (deps fresh, compiled
/// with no `--emit=llvm-ir`) and exports `RUSTFLAGS`; the docs shard runs with
/// no `RUSTFLAGS` at all. Both used to disagree about the closure, because cargo
/// ignores `CARGO_TARGET_*_RUSTFLAGS` once `RUSTFLAGS` is set. This test builds
/// that exact state on a scratch target dir and then runs `xtask build-shaders`
/// with a global `RUSTFLAGS`, asserting the modules it linked. It fails when the
/// emit flag goes back into a target-scoped variable, which the xtask unit
/// tests pin from the other side.
#[test]
fn the_closure_survives_a_warm_target_and_a_global_rustflags() {
    if !ornis_gpu_abi::coverage::wasm32_installed() {
        assert!(
            !ornis_gpu_abi::coverage::wasm32_required(),
            "ORNIS_REQUIRE_GPU/ORNIS_REQUIRE_WASM is set but the wasm32-unknown-unknown \
             target is not installed; run `rustup target add wasm32-unknown-unknown`"
        );
        eprintln!("SKIPPED (wasm32 target missing)");
        return;
    }
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let root = manifest
        .parent()
        .and_then(|path| path.parent())
        .expect("workspace root");
    let scratch = ScratchDir::new("warm");
    let target = scratch.path();
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());

    // 1. A plain build, the way `cargo test --workspace` leaves the deps.
    let mut warm_command = Command::new(&cargo);
    without_coverage(&mut warm_command);
    let warm = warm_command
        .current_dir(root)
        .env("CARGO_TARGET_DIR", target)
        .args([
            "build",
            "-p",
            "ornis-gpu-shaders-cross-crate",
            "--target",
            "wasm32-unknown-unknown",
            "--release",
        ])
        .output()
        .expect("warm build");
    assert!(
        warm.status.success(),
        "the warm build failed:\n{}",
        String::from_utf8_lossy(&warm.stderr)
    );
    let deps = target.join("wasm32-unknown-unknown/release/deps");
    // The dependency `.ll` files, by crate: `libm-<hash>.ll`, `ornis_gpu_wave-…`.
    let emitted = |dir: &std::path::Path| -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(dir)
            .map(|entries| {
                entries
                    .flatten()
                    .filter_map(|entry| {
                        let path = entry.path();
                        (path.extension().and_then(|ext| ext.to_str()) == Some("ll"))
                            .then(|| path.file_name()?.to_str().map(str::to_string))?
                    })
                    .collect()
            })
            .unwrap_or_default();
        names.sort();
        names
    };
    assert!(
        emitted(&deps).is_empty(),
        "the warm build must not have written any .ll, or the test proves nothing: {:?}",
        emitted(&deps)
    );

    // 2. The shipping command, with the shape of the CI environment.
    let out = scratch.path().join("shaders");
    let mut closure_command = Command::new(&cargo);
    // `xtask` itself is built here; a coverage run must not instrument it, and
    // its nested wasm32 builds must not inherit the instrumentation either.
    without_coverage(&mut closure_command);
    let closure = closure_command
        .current_dir(root)
        .env("CARGO_TARGET_DIR", target)
        // Only its presence matters: the closure build must append
        // `--emit=llvm-ir` to a non-empty global `RUSTFLAGS`. The value is
        // deliberately platform-neutral — a linker flag would also apply to
        // the host build of xtask itself, and `-fuse-ld=lld` needs a shim that
        // Apple clang does not have.
        .env("RUSTFLAGS", "--cfg ornis_closure_probe")
        .args(["run", "-q", "--package", "xtask", "--", "build-shaders"])
        .args(["--package", "ornis-gpu-shaders-cross-crate", "--out"])
        .arg(&out)
        .output()
        .expect("closure build");
    let stderr = String::from_utf8_lossy(&closure.stderr);
    assert!(
        closure.status.success(),
        "xtask build-shaders failed:\n{stderr}"
    );
    let linked = xtask_linked_modules(&closure.stderr);
    let names: Vec<&str> = linked.iter().map(|(name, _)| name.as_str()).collect();
    assert!(
        names.contains(&"ornis_gpu_wave"),
        "xtask linked {names:?}, expected the workspace crate; stderr:\n{stderr}"
    );
    assert!(
        names.contains(&"libm"),
        "xtask linked {names:?}, expected libm; stderr:\n{stderr}"
    );
    // And the files exist next to the `.rmeta` they came from, which is what the
    // old target-scoped form failed to produce.
    let written = emitted(&deps);
    assert!(
        written
            .iter()
            .any(|name| name.starts_with("ornis_gpu_wave")),
        "no .ll for the workspace crate in {deps:?}; wrote {written:?}"
    );
    assert!(
        written.iter().any(|name| name.starts_with("libm")),
        "no .ll for libm in {deps:?}; wrote {written:?}"
    );
}

/// The fixture's own module alone leaves the cross-crate calls unresolved.
///
/// This is what the closure link fixes, and the test keeps it honest: without
/// the dependencies, translating only the shader crate's IR reports the foreign
/// callee by name. A test that only showed "the closure translates" would keep
/// passing if the translator silently substituted a zero for the foreign body.
#[test]
fn a_cross_crate_call_without_the_closure_names_the_missing_body() {
    let Some(modules) = compile_closure_modules("ornis-gpu-shaders-cross-crate") else {
        return;
    };
    let alone: Vec<&str> = modules[..1].iter().map(String::as_str).collect();
    let error =
        ornis_llvm2gpu::translate_modules_with_meta_and_sampling(&alone, Default::default())
            .expect_err("the shader crate alone cannot lower a foreign call");
    let message = error.to_string();
    let names_callee = message.contains("ornis_gpu_wave4wave") || message.contains("4libm");
    assert!(
        names_callee,
        "the message must name the foreign callee: {message}"
    );
    assert!(
        message.contains("outside the supported subset") || message.contains("cannot be lowered"),
        "the message must say the call is unsupported: {message}"
    );
}

/// `libm`'s `powf` and `fmodf` are the two functions #293 started from.
///
/// #297 lowers a mangled `libm` call to a WGSL builtin and never enters the
/// software body, and the shader closure therefore no longer links that body.
/// The crate name is rewritten in place (`4libm` → `4notm`, same length) so
/// this test still walks the real IR. `powf` lowers through its `llvm.scmp`
/// call, its `switch i8` and the terminal `switch` after it, and stops only
/// at `sqrtf`, which needs `i16`; `fmodf` still stops at its first `i64`
/// value. Neither message may be about the constructs this change added.
#[test]
fn libm_powf_and_fmodf_stop_at_their_integer_widths() {
    let Some(libm_ir) = compile_libm_ir() else {
        return;
    };
    let libm = libm_ir.replace("4libm", "4notm");
    let powf = defined_symbol(&libm, "4powf4powf");
    let fmodf = defined_symbol(&libm, "4fmod5fmodf");
    let error = |symbol: &str| {
        let wrapper = format!(
            "define dso_local float @cs_main(i32 %id) {{\nstart:\n  %value = call float \
             @{symbol}(float 2.000000e+00, float 3.000000e+00)\n  ret float %value\n}}\n"
        );
        ornis_llvm2gpu::translate_modules_with_meta_and_sampling(
            &[wrapper.as_str(), libm.as_str()],
            Default::default(),
        )
        .expect_err("neither function is fully supported yet")
        .to_string()
    };

    let message = error(&powf);
    assert!(
        message.contains("5sqrtf"),
        "powf lowers into its body and reaches sqrtf: {message}"
    );
    for stale in ["unknown llvm type", "nneg", "freeze", "scmp", "switch"] {
        assert!(
            !message.contains(stale),
            "`{stale}` must not block powf: {message}"
        );
    }

    let message = error(&fmodf);
    assert!(
        message.contains(&format!("`{fmodf}` cannot be lowered")),
        "fmodf is still skipped as a whole: {message}"
    );
    assert!(message.contains("i64"), "the width is named: {message}");
    assert!(
        !message.contains("unknown llvm type"),
        "the type is recognised, only its width is out of reach: {message}"
    );
    assert!(
        !message.contains("freeze"),
        "the parse stops at the i64 cast, not at the freeze: {message}"
    );
}

/// The shader crate's own IR asks for the closure; a fully resolved module does
/// not.
///
/// `xtask` uses this to skip the second cargo invocation for the many shaders
/// that only call `ornis_gpu` imports, so a false `false` would translate a
/// kernel with an unresolved call and a false `true` would cost every shader an
/// extra build.
#[test]
fn the_fixture_module_asks_for_the_closure_and_a_resolved_one_does_not() {
    let Some(modules) = compile_closure_modules("ornis-gpu-shaders-cross-crate") else {
        return;
    };
    assert!(
        ornis_llvm2gpu::needs_dependency_closure(&modules[0]),
        "the shader crate's own module calls a dependency it does not define"
    );
    // Hand-written IR that defines everything it calls and only uses the ABI.
    let resolved = r#"
declare void @storage_write_f32(i32, i32, i32, float)
define dso_local float @local(float %x) {
start:
  %r = fmul float %x, 2.000000e+00
  ret float %r
}
define dso_local void @cs_main(i32 %id) {
start:
  %v = call float @local(float 1.000000e+00)
  call void @storage_write_f32(i32 0, i32 0, i32 %id, float %v)
  ret void
}
"#;
    assert!(
        !ornis_llvm2gpu::needs_dependency_closure(resolved),
        "a module that defines what it calls and only uses the ABI needs no closure"
    );
}

/// Asymmetric pair arithmetic: swapping the two struct fields changes the
/// result, so a mis-ordered `insertvalue`/`extractvalue` cannot pass.
const PAIR_GPU_RS: &str = r#"
#![no_std]
#![no_main]
use core::panic::PanicInfo;
#[panic_handler]
fn panic(_: &PanicInfo) -> ! { core::arch::wasm32::unreachable() }
#[inline(never)]
fn pair(x: f32) -> (f32, f32) {
    (x + 1.0, x + 2.0)
}
#[no_mangle]
pub extern "C" fn cs_main(id: u32) -> f32 {
    let (a, b) = pair(id as f32);
    a - 2.0 * b
}
"#;

/// Run the asymmetric pair on the GPU and compare every lane with the CPU.
#[test]
fn aggregate_pair_fields_keep_their_order_on_gpu() {
    let Some((translated, outputs)) = gpu_run(PAIR_GPU_RS) else {
        return;
    };
    assert!(
        translated.wgsl.contains("FloatPair"),
        "the pair struct is missing from:\n{}",
        translated.wgsl
    );
    assert!(translated.failures.is_empty(), "{:?}", translated.failures);
    for (id, actual) in outputs.iter().enumerate() {
        let x = id as f32;
        let expected = (x + 1.0) - 2.0 * (x + 2.0);
        assert!(
            (actual - expected).abs() < 1e-6,
            "id {id}: gpu {actual}, cpu {expected}"
        );
    }
}

/// A helper may return a literal `{ float, float }` and the caller may read
/// its members back: the shape `libm::sincosf`/`modff` produce.
#[test]
fn a_float_pair_round_trips_through_a_helper() {
    let ir = r#"
define dso_local { float, float } @pair(float %x) {
start:
  %a = fadd float %x, 1.000000e+00
  %b = fadd float %x, 2.000000e+00
  %first = insertvalue { float, float } undef, float %a, 0
  %both = insertvalue { float, float } %first, float %b, 1
  ret { float, float } %both
}
define dso_local float @cs_main(i32 noundef %id) {
start:
  %x = uitofp i32 %id to float
  %p = call { float, float } @pair(float %x)
  %a = extractvalue { float, float } %p, 0
  %b = extractvalue { float, float } %p, 1
  %scaled = fmul float %b, 2.000000e+00
  %sum = fsub float %a, %scaled
  ret float %sum
}
"#;
    let translated = translate(ir).expect("a pair return and both inserts lower");
    assert!(
        translated.wgsl.contains("FloatPair"),
        "the pair struct is missing from:\n{}",
        translated.wgsl
    );
    assert!(
        !translated.compute_spirv.is_empty(),
        "the compute entry must emit SPIR-V"
    );
    assert!(translated.failures.is_empty());
}

/// Overwriting a member of an already complete pair must replace that member,
/// not rebuild only the `undef` base. The GPU checks the resulting value.
#[test]
fn insertvalue_overwrites_a_field_of_a_complete_pair() {
    let ir = r#"
declare void @storage_write_f32(i32, i32, i32, float)
define dso_local { float, float } @pair(float %x) {
start:
  %a = fadd float %x, 1.000000e+00
  %b = fadd float %x, 2.000000e+00
  %first = insertvalue { float, float } undef, float %a, 0
  %both = insertvalue { float, float } %first, float %b, 1
  %c = fadd float %x, 1.000000e+01
  %over = insertvalue { float, float } %both, float %c, 1
  ret { float, float } %over
}
define dso_local void @cs_main(i32 %id) {
start:
  %x = uitofp i32 %id to float
  %p = call { float, float } @pair(float %x)
  %a = extractvalue { float, float } %p, 0
  %b = extractvalue { float, float } %p, 1
  %twob = fmul float %b, 2.000000e+00
  %sum = fsub float %a, %twob
  call void @storage_write_f32(i32 0, i32 0, i32 %id, float %sum)
  ret void
}
"#;
    let translated = translate(ir).expect("the overwritten pair lowers");
    assert!(
        !translated.compute_spirv.is_empty(),
        "the compute entry must emit SPIR-V"
    );
    let Some(outputs) = gpu_outputs(&translated) else {
        return;
    };
    let expected: Vec<f32> = (0..4).map(|id| -19.0 - id as f32).collect();
    assert_eq!(outputs, expected, "{}", translated.wgsl);
}

/// An aggregate `ret` on a branch, the other common spelling in libm.
#[test]
fn an_early_aggregate_return_lowers() {
    let ir = r#"
define dso_local { float, float } @split(float %x) {
start:
  %zero = fcmp oeq float %x, 0.000000e+00
  br i1 %zero, label %at_zero, label %nonzero
at_zero:
  %z = insertvalue { float, float } undef, float %x, 0
  %z1 = insertvalue { float, float } %z, float 0.000000e+00, 1
  ret { float, float } %z1
nonzero:
  %one = insertvalue { float, float } undef, float %x, 0
  %one1 = insertvalue { float, float } %one, float 1.000000e+00, 1
  ret { float, float } %one1
}
define dso_local float @cs_main(i32 %id) {
start:
  %x = uitofp i32 %id to float
  %p = call { float, float } @split(float %x)
  %a = extractvalue { float, float } %p, 0
  %b = extractvalue { float, float } %p, 1
  %scaled = fmul float %b, 2.000000e+00
  %sum = fsub float %a, %scaled
  ret float %sum
}
"#;
    let translated = translate(ir).expect("both aggregate returns lower");
    assert!(translated.wgsl.contains(".x"), "{}", translated.wgsl);
    assert!(translated.wgsl.contains(".y"), "{}", translated.wgsl);
}

/// The same closure must print the same WGSL on machines whose rustc metadata
/// hashes differ: the v0 crate disambiguator never reaches a function name.
#[test]
fn emitted_names_do_not_depend_on_the_crate_hash() {
    let module = |hash: &str| {
        format!(
            r#"declare void @storage_write_f32(i32, i32, i32, float)
define dso_local float @_RNvCs{hash}_6kernel5twice(float %x) {{
start:
  %r = fmul float %x, %x
  ret float %r
}}
define dso_local void @cs_main(i32 noundef %id) {{
start:
  %x = uitofp i32 %id to float
  %v = call float @_RNvCs{hash}_6kernel5twice(float %x)
  call void @storage_write_f32(i32 0, i32 2, i32 %id, float %v)
  ret void
}}
"#,
        )
    };
    let first = translate(&module("aaaaaaaa")).expect("the first hash translates");
    let second = translate(&module("bbbbbbbb")).expect("the second hash translates");
    assert_eq!(
        first.wgsl, second.wgsl,
        "a crate hash must not move the emitted WGSL"
    );
    assert!(
        first.wgsl.contains("_RNvCs_6kernel5twice"),
        "{}",
        first.wgsl
    );
    assert!(!first.wgsl.contains("Csaaaaaaaa"), "{}", first.wgsl);
    assert!(!second.wgsl.contains("Csbbbbbbbb"), "{}", second.wgsl);
}

/// One entry outside the subset must not hide the entry next to it.
#[test]
fn one_bad_entry_does_not_hide_another() {
    let ir = r#"
define dso_local float @cs_main(i32 noundef %id) {
start:
  %x = uitofp i32 %id to float
  %y = fadd float %x, 1.000000e+00
  ret float %y
}
define dso_local void @fs_main() {
start:
  %x = extractvalue { i32, i32 } undef, 0
  ret void
}
"#;
    let translated = translate(ir).expect("the compute entry survives the raster entry");
    assert_eq!(
        translated.failures.len(),
        1,
        "exactly the bad entry is reported: {:?}",
        translated.failures
    );
    assert_eq!(translated.failures[0].entry, "fs_main");
    assert!(
        !translated.compute_spirv.is_empty(),
        "the surviving compute entry must emit SPIR-V"
    );
    let err = ornis_llvm2gpu::translate_entry_with_sampling(
        ir,
        "fs_main",
        ornis_llvm2gpu::TextureSampling::SingleSample,
    )
    .expect_err("selecting the bad entry reports it");
    let message = err.to_string();
    assert!(message.contains("fs_main"), "{message}");
    assert!(
        message.contains("struct") || message.contains("literal struct"),
        "{message}"
    );
}

/// The `sincosf` shape: a pair-returning helper whose body is outside the
/// subset must not fail the module, only the entry that calls it.
#[test]
fn a_sincosf_shaped_helper_fails_only_its_caller() {
    let ir = r#"
define dso_local { float, float } @sincosf(float %x) {
start:
  %d = bitcast double 1.000000e+00 to i64
  %a = insertvalue { float, float } poison, float %x, 0
  %b = insertvalue { float, float } %a, float %x, 1
  ret { float, float } %b
}
define dso_local float @cs_main(i32 %id) {
start:
  %x = uitofp i32 %id to float
  ret float %x
}
define dso_local void @fs_main() {
start:
  %p = call { float, float } @sincosf(float 0.000000e+00)
  %s = extractvalue { float, float } %p, 0
  %c = extractvalue { float, float } %p, 1
  %sum = fadd float %s, %c
  call void @storage_write_f32(i32 0, i32 2, i32 0, float %sum)
  call void @fragment_store_f32x4(float 0.000000e+00, float 0.000000e+00, float 0.000000e+00, float 1.000000e+00)
  ret void
}
declare void @storage_write_f32(i32, i32, i32, float)
declare void @fragment_store_f32x4(float, float, float, float)
"#;
    let translated = translate(ir).expect("the compute entry survives a skipped helper");
    assert_eq!(translated.entries, ["cs_main"]);
    assert_eq!(translated.failures.len(), 1, "{:?}", translated.failures);
    assert_eq!(translated.failures[0].entry, "fs_main");
    let message = translated.failures[0].error.to_string();
    assert!(message.contains("sincosf"), "{message}");
    assert!(
        message.contains("double") || message.contains("f64"),
        "{message}"
    );

    let err = ornis_llvm2gpu::translate_entry_with_sampling(
        ir,
        "fs_main",
        ornis_llvm2gpu::TextureSampling::SingleSample,
    )
    .expect_err("selecting the lowering failure reports it");
    let message = err.to_string();
    assert!(message.contains("fs_main"), "{message}");
    assert!(message.contains("sincosf"), "{message}");
}

/// The dead helper comes before the live one in the function arena, so every
/// surviving call has to be remapped: a value call in the entry, a void call in
/// the entry, and a void call inside an `if` in the live helper.
///
/// Runs the result on the GPU: a stale handle would either fail validation or
/// call the wrong function, and the storage value would show it.
#[test]
fn pruning_a_dead_helper_keeps_live_calls_intact() {
    let ir = r#"
declare void @storage_write_f32(i32, i32, i32, float)
define dso_local float @dead(float %x) {
start:
  %r = fmul float %x, 3.000000e+00
  ret float %r
}
define dso_local void @mark() {
start:
  ret void
}
define dso_local float @live(float %x) {
start:
  %r = fadd float %x, 1.000000e+00
  %small = fcmp olt float %x, 1.000000e+01
  br i1 %small, label %then, label %done
then:
  call void @mark()
  br label %done
done:
  ret float %r
}
define dso_local void @sink(float %v, i32 %id) {
start:
  call void @storage_write_f32(i32 0, i32 0, i32 %id, float %v)
  ret void
}
define dso_local void @fs_main() {
start:
  %v = call float @dead(float 2.000000e+00)
  %p = insertvalue { float, float } undef, float 1.000000e+00, 0
  %q = insertvalue { float, float } %p, float 2.000000e+00, 1
  %bad = extractvalue { float, float } %q, 2
  ret void
}
define dso_local void @cs_main(i32 %id) {
start:
  %x = uitofp i32 %id to float
  %v = call float @live(float %x)
  call void @sink(float %v, i32 %id)
  ret void
}
"#;
    let translated = translate(ir).expect("a dead helper must not break the live entry");
    assert_eq!(translated.entries, ["cs_main"]);
    assert_eq!(translated.failures.len(), 1, "{:?}", translated.failures);
    assert_eq!(translated.failures[0].entry, "fs_main");
    assert!(
        !matches!(
            translated.failures[0].error,
            ornis_llvm2gpu::TranslateError::Parse(_)
        ),
        "fs_main must parse so its call adds `dead` before lowering fails: {:?}",
        translated.failures[0].error
    );
    let error = translated.failures[0].error.to_string();
    assert!(error.contains("no member 2"), "{error}");
    assert!(!translated.wgsl.contains("dead"), "{}", translated.wgsl);
    assert!(!translated.wgsl.contains("* 3f"), "{}", translated.wgsl);
    assert!(translated.wgsl.contains("live"), "{}", translated.wgsl);
    assert!(translated.wgsl.contains("mark"), "{}", translated.wgsl);
    assert!(
        !translated.compute_spirv.is_empty(),
        "the surviving compute entry must emit SPIR-V"
    );
    let Some(outputs) = gpu_outputs(&translated) else {
        return;
    };
    assert_eq!(
        outputs,
        vec![1.0, 2.0, 3.0, 4.0],
        "live(x) = x + 1, called for each lane: {}",
        translated.wgsl
    );
}

/// After pruning, a stale handle can point to the new occupant of its old
/// arena slot. The remap corrects the target.
///
/// Helpers are lowered in rounds (`lower/mod.rs::add_helpers`): each round
/// lowers functions whose callees are already in the module, in file order
/// within the round. `dead`, `live`, `twin` call nothing, so round 1 makes the
/// arena `dead`#0, `live`#1, `twin`#2.
///
/// `fs_main` has to *parse*: its call to `dead` makes the helper reachable.
/// It then fails during entry lowering for returning an aggregate, so the
/// rollback leaves `dead` for pruning to drop. After removing `dead`, the
/// arena is `live`#0, `twin`#1, with mapping `dead#0→None`, `live#1→new_live#0`,
/// `twin#2→new_twin#1`.
///
/// A stale `twin#2` without remap is out-of-bounds (new arena has 2 entries),
/// so translation fails at Naga validation without ever reaching the GPU.
/// The substitution-by-index case (old_live#1 → new_twin#1 without remap) is
/// tested in the remap unit test. This e2e checks that remap succeeds and
/// the WGSL is valid: `-99 = live(x) - twin(x)` verifies the targets are
/// correct after remap.
#[test]
fn pruning_remaps_stale_same_signature_entry_calls() {
    let ir = r#"
declare void @storage_write_f32(i32, i32, i32, float)
define dso_local float @dead(float %x) {
start:
  %r = fmul float %x, 3.000000e+00
  ret float %r
}
define dso_local float @live(float %x) {
start:
  %r = fadd float %x, 1.000000e+00
  ret float %r
}
define dso_local float @twin(float %x) {
start:
  %r = fadd float %x, 1.000000e+02
  ret float %r
}
define dso_local { float, float } @fs_main() {
start:
  %v = call float @dead(float 2.000000e+00)
  %p = insertvalue { float, float } undef, float %v, 0
  %q = insertvalue { float, float } %p, float %v, 1
  ret { float, float } %q
}
define dso_local void @cs_main(i32 %id) {
start:
  %x = uitofp i32 %id to float
  %a = call float @live(float %x)
  %b = call float @twin(float %x)
  %d = fsub float %a, %b
  call void @storage_write_f32(i32 0, i32 0, i32 %id, float %d)
  ret void
}
"#;
    let translated = translate(ir).expect("the live entry must survive pruning");
    assert_eq!(translated.entries, ["cs_main"]);
    assert_eq!(translated.failures.len(), 1, "{:?}", translated.failures);
    assert_eq!(translated.failures[0].entry, "fs_main");
    assert!(
        !matches!(
            translated.failures[0].error,
            ornis_llvm2gpu::TranslateError::Parse(_)
        ),
        "fs_main must parse so its call puts `dead` in the arena: {:?}",
        translated.failures[0].error
    );
    assert!(
        translated.failures[0]
            .error
            .to_string()
            .contains("returns a literal aggregate"),
        "{:?}",
        translated.failures[0].error
    );
    assert!(!translated.wgsl.contains("dead"), "{}", translated.wgsl);
    assert!(!translated.wgsl.contains("* 3f"), "{}", translated.wgsl);
    // The remap must have succeeded and the WGSL must be valid. Both calls
    // must name their targets: `live` and `twin`.
    let entry = translated
        .wgsl
        .split("fn cs_main")
        .nth(1)
        .expect("cs_main in WGSL");
    let entry = entry.split("\nfn ").next().expect("entry body");
    assert!(entry.contains("live("), "{entry}");
    assert!(entry.contains("twin("), "{entry}");
    let Some(outputs) = gpu_outputs(&translated) else {
        return;
    };
    assert_eq!(
        outputs,
        vec![-99.0, -99.0, -99.0, -99.0],
        "live(x) - twin(x) = -99; verifies targets are correct after remap: {}",
        translated.wgsl
    );
}

/// Nested-block Call statements inside switch cases and loop bodies are
/// remapped after pruning.
///
/// The remap walk must recursively handle `switch` cases and loop bodies
/// so a `Statement::Call` nested anywhere in the tree is corrected.
#[test]
fn pruning_remaps_nested_block_call_statements() {
    let ir = r#"
declare void @storage_write_f32(i32, i32, i32, float)
define dso_local float @dead(float %x) {
start:
  %r = fmul float %x, 3.000000e+00
  ret float %r
}
define dso_local float @live(float %x) {
start:
  %r = fadd float %x, 1.000000e+00
  ret float %r
}
define dso_local void @mark() {
start:
  ret void
}
define dso_local void @route(i32 %id) {
start:
  switch i32 %id, label %loop [ i32 0, label %zero ]
zero:
  call void @mark()
  br label %done
loop:
  %i = phi i32 [ 0, %start ], [ %next, %latch ]
  call void @mark()
  %next = add i32 %i, 1
  %again = icmp ult i32 %next, 2
  br i1 %again, label %latch, label %done
latch:
  br label %loop
done:
  ret void
}
define dso_local { float, float } @fs_main() {
start:
  %v = call float @dead(float 2.000000e+00)
  %p = insertvalue { float, float } undef, float %v, 0
  %q = insertvalue { float, float } %p, float %v, 1
  ret { float, float } %q
}
define dso_local void @cs_main(i32 %id) {
start:
  %x = uitofp i32 %id to float
  %a = call float @live(float %x)
  call void @storage_write_f32(i32 0, i32 0, i32 %id, float %a)
  call void @route(i32 1)
  ret void
}
"#;
    let translated = translate(ir).expect("the live entry must survive pruning");
    assert_eq!(translated.entries, ["cs_main"]);
    assert_eq!(translated.failures.len(), 1, "{:?}", translated.failures);
    assert_eq!(translated.failures[0].entry, "fs_main");
    assert!(!translated.wgsl.contains("dead"), "{}", translated.wgsl);
    // `switch` and loop must be present and must have been remapped to still
    // call `mark`, which would have been out of bounds if unreachable.
    assert!(translated.wgsl.contains("switch "), "{}", translated.wgsl);
    assert!(translated.wgsl.contains("loop "), "{}", translated.wgsl);
    let entry = translated
        .wgsl
        .split("fn cs_main")
        .nth(1)
        .expect("cs_main in WGSL");
    let entry = entry.split("\nfn ").next().expect("entry body");
    assert!(entry.contains("live("), "{entry}");
    assert!(entry.contains("route("), "{entry}");
    let route_body = translated
        .wgsl
        .split("fn route")
        .nth(1)
        .expect("route in WGSL");
    let route_body = route_body
        .split("\nfn ")
        .next()
        .expect("route function body");
    // `mark` must be called in both the switch case and the loop body, so two
    // occurrences. This verifies that Statement::Call in nested blocks was
    // remapped correctly.
    let mark_count = route_body.matches("mark(").count();
    assert!(
        mark_count >= 2,
        "mark must be called at least twice in route (switch case and loop), got {}",
        mark_count
    );
}

/// A literal aggregate in a helper signature fails before entry isolation can
/// hide it, and the message says which parameter is outside the subset.
#[test]
fn an_aggregate_helper_parameter_names_the_parameter() {
    let ir = r#"
define dso_local { float, float } @pair(float %x) {
start:
  %a = insertvalue { float, float } undef, float %x, 0
  %b = insertvalue { float, float } %a, float %x, 1
  ret { float, float } %b
}
define dso_local float @take_pair({ float, float } %p) {
start:
  %a = extractvalue { float, float } %p, 0
  ret float %a
}
define dso_local float @cs_main(i32 %id) {
start:
  %x = uitofp i32 %id to float
  %p = call { float, float } @pair(float %x)
  %v = call float @take_pair({ float, float } %p)
  ret float %v
}
"#;
    let message = translate(ir)
        .expect_err("an aggregate parameter is outside the subset")
        .to_string();
    assert!(message.contains("take_pair"), "{message}");
    assert!(message.contains("parameter"), "{message}");
    assert!(message.contains("aggregate"), "{message}");
}

/// Aggregate `phi` and `select` are rejected by name, not by the struct-type
/// parser's unterminated-type error.
#[test]
fn aggregate_phi_and_select_are_named() {
    let phi = r#"
define dso_local float @cs_main(i32 %id) {
entry:
  br label %merge
merge:
  %p = phi { float, float } [ undef, %entry ]
  ret float 0.000000e+00
}
"#;
    let message = translate(phi)
        .expect_err("aggregate phi is outside the subset")
        .to_string();
    assert!(message.contains("aggregate phi"), "{message}");

    let select = r#"
define dso_local float @cs_main(i32 %id) {
entry:
  %p = select i1 true, { float, float } undef, { float, float } undef
  ret float 0.000000e+00
}
"#;
    let message = translate(select)
        .expect_err("aggregate select is outside the subset")
        .to_string();
    assert!(message.contains("aggregate select"), "{message}");
}

/// The edges of the one aggregate the subset carries: a bad member index, a
/// composite index, a nested struct and an aggregate poison all fail with a
/// message that names the rule.
#[test]
fn aggregate_edge_cases_are_rejected() {
    let with_body = |body: &str| {
        format!(
            r#"define dso_local {{float, float}} @pair(float %x) {{
start:
  %a = insertvalue {{ float, float }} undef, float %x, 0
  %b = insertvalue {{ float, float }} %a, float %x, 1
  ret {{ float, float }} %b
}}
define dso_local float @cs_main(i32 %id) {{
start:
  %x = uitofp i32 %id to float
  %p = call {{ float, float }} @pair(float %x)
{body}
  ret float 0.000000e+00
}}
"#
        )
    };
    let index = with_body("  %x = extractvalue { float, float } %p, 2");
    let message = translate(&index)
        .expect_err("a two-field struct has no member 2")
        .to_string();
    assert!(message.contains("no member 2"), "{message}");

    let composite = with_body("  %x = extractvalue { float, float } %p, 0, 1");
    let message = translate(&composite)
        .expect_err("a composite index is not one member")
        .to_string();
    assert!(message.contains("extractvalue takes"), "{message}");

    let nested = with_body("  %x = extractvalue { { float, float }, float } %p, 0");
    let message = translate(&nested)
        .expect_err("a nested struct is outside the subset")
        .to_string();
    assert!(message.contains("only `{ float, float }`"), "{message}");

    let poison = r#"
define dso_local { float, float } @cs_main(i32 %id) {
start:
  ret { float, float } poison
}
"#;
    let message = translate(poison)
        .expect_err("an aggregate poison has no scalar zero")
        .to_string();
    assert!(message.contains("aggregate"), "{message}");
    assert!(message.contains("poison"), "{message}");

    // The entry check rejects a pair result before this body is lowered, so
    // put the undef in a reachable helper: libm can return one from a helper.
    let undef = r#"
define dso_local { float, float } @undef_pair() {
start:
  ret { float, float } undef
}
define dso_local float @cs_main(i32 %id) {
start:
  %p = call { float, float } @undef_pair()
  %a = extractvalue { float, float } %p, 0
  ret float %a
}
"#;
    let message = translate(undef)
        .expect_err("an aggregate undef in a helper has no scalar zero")
        .to_string();
    assert!(message.contains("aggregate"), "{message}");
    assert!(message.contains("undef"), "{message}");
    assert!(
        !message.contains("returns a literal aggregate"),
        "{message}"
    );
}

/// Only `{ float, float }` is carried; a different member type is rejected in
/// both positions where an aggregate can appear.
#[test]
fn non_pair_structs_are_rejected_in_ret_and_call() {
    let cases = [
        (
            "ret",
            r#"
define dso_local { float, float } @pair(float %x) {
start:
  ret { float, i32 } undef
}
define dso_local float @cs_main(i32 %id) {
start:
  %p = call { float, float } @pair(float 1.000000e+00)
  ret float 0.000000e+00
}
"#,
        ),
        (
            "call",
            r#"
declare { float, float } @pair(float)
define dso_local float @cs_main(i32 %id) {
start:
  %p = call { float, i32 } @pair(float 1.000000e+00)
  ret float 0.000000e+00
}
"#,
        ),
    ];
    for (position, ir) in cases {
        let message = translate(ir)
            .expect_err("a mixed struct is not the carried pair")
            .to_string();
        assert!(
            message.contains("only `{ float, float }`"),
            "{position}: {message}"
        );
    }
}

/// An entry cannot return the pair: the error names the entry and the required
/// result shape instead of falling through to a lowering error.
#[test]
fn an_aggregate_entry_result_is_named() {
    let ir = r#"
define dso_local { float, float } @cs_main(i32 %id) {
start:
  %a = insertvalue { float, float } undef, float 1.000000e+00, 0
  %b = insertvalue { float, float } %a, float 2.000000e+00, 1
  ret { float, float } %b
}
"#;
    let message = translate(ir)
        .expect_err("an entry result cannot be a literal aggregate")
        .to_string();
    assert!(message.contains("cs_main"), "{message}");
    assert!(message.contains("entry"), "{message}");
    assert!(message.contains("literal aggregate"), "{message}");
    assert!(
        message.contains("float") && message.contains("void"),
        "{message}"
    );
}

// The `ornis_gpu` module the editor's viewport wasm imports.
//
// `ornis-gpu-shader` and `ornis-gpu-abi` declare these imports under
// `target_arch = "wasm32"`: they are the ABI of the wasm2gpu translator, which
// lowers a shader guest to WGSL. The editor's viewport links those crates
// (through `ornis-render` and `ornis-physics`), so the browser has to provide
// a module with this name or instantiation fails with
// "Failed to resolve module specifier "ornis_gpu"".
//
// The viewport never runs a shader guest — the guest is translated offline by
// `xtask build-shaders` — so no entry point here has a browser-side meaning.
// Each one throws instead of returning a plausible value: a silent zero would
// hide a real call into the guest ABI.
const unavailable = (name) => () => {
  throw new Error(
    `ornis_gpu.${name} is not available in the browser: shader guests run through the wasm2gpu translator, not in the page`,
  );
};

export const global_invocation_lane = unavailable("global_invocation_lane");
export const gpu_abs = unavailable("gpu_abs");
export const gpu_acos = unavailable("gpu_acos");
export const gpu_atan2 = unavailable("gpu_atan2");
export const gpu_clamp = unavailable("gpu_clamp");
export const gpu_cos = unavailable("gpu_cos");
export const gpu_cross3_lane = unavailable("gpu_cross3_lane");
export const gpu_dot2_xy = unavailable("gpu_dot2_xy");
export const gpu_dot3_xyz = unavailable("gpu_dot3_xyz");
export const gpu_floor = unavailable("gpu_floor");
export const gpu_length3_xyz = unavailable("gpu_length3_xyz");
export const gpu_sin = unavailable("gpu_sin");
export const gpu_sqrt = unavailable("gpu_sqrt");
export const local_invocation_index = unavailable("local_invocation_index");
export const storage_read_f32 = unavailable("storage_read_f32");
export const storage_write_f32 = unavailable("storage_write_f32");
export const storage_read_u32 = unavailable("storage_read_u32");
export const storage_write_u32 = unavailable("storage_write_u32");
export const storage_atomic_add_u32 = unavailable("storage_atomic_add_u32");
export const gpu_exp = unavailable("gpu_exp");
export const uniform_field_f32 = unavailable("uniform_field_f32");
export const uniform_field_u32 = unavailable("uniform_field_u32");

struct UniformStruct3_ {
    f0_: u32,
    f1_: u32,
    f2_: u32,
    f3_: u32,
    f4_: u32,
    f5_: u32,
    f6_: u32,
    f7_: u32,
}

@group(0) @binding(0)
var<uniform> uniform_struct_0_0_: UniformStruct3_;
@group(0) @binding(1)
var<storage, read_write> atomic_storage_0_1_: array<atomic<u32>>;
@group(0) @binding(2)
var<storage> storage_0_2_: array<f32>;

@compute @workgroup_size(1, 1, 1)
fn cs_main_bp_init(@builtin(global_invocation_id) global_invocation_id: vec3<u32>) {
    var hi0_u002e_sroa_u002e_0_u002e_048_: f32;
    var hi0_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var hi1_u002e_sroa_u002e_0_u002e_047_: f32;
    var hi1_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var hi2_u002e_sroa_u002e_0_u002e_046_: f32;
    var hi2_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var lo0_u002e_sroa_u002e_0_u002e_051_: f32;
    var lo0_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var lo1_u002e_sroa_u002e_0_u002e_050_: f32;
    var lo1_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var lo2_u002e_sroa_u002e_0_u002e_049_: f32;
    var lo2_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var max_reach_u002e_sroa_u002e_0_u002e_045_: f32;
    var max_reach_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var out_u002e_10_: f32;
    var out_u002e_4_: f32;
    var out_u002e_5_: f32;
    var out_u002e_6_: f32;
    var out_u002e_7_: f32;
    var out_u002e_8_: f32;
    var out_u002e_9_: f32;
    var sroa_u002e_0_u002e_044_: u32;
    var w_u002e_sroa_u002e_0_u002e_040_: u32;
    var w_u002e_sroa_u002e_0_u002e_142_: u32;

    let _e4 = uniform_struct_0_0_.f3_;
    w_u002e_sroa_u002e_0_u002e_040_ = 0u;
    loop {
        let _e8 = w_u002e_sroa_u002e_0_u002e_040_;
        let _e12 = atomicAdd((&atomic_storage_0_1_[_e8]), 0u);
        let _e17 = atomicAdd((&atomic_storage_0_1_[_e8]), (0u - _e12));
        let _e19 = (_e8 + 1u);
        if (_e19 == 16u) {
            break;
        } else {
            w_u002e_sroa_u002e_0_u002e_040_ = _e19;
            continue;
        }
    }
    if (_e4 == 0u) {
    } else {
        w_u002e_sroa_u002e_0_u002e_142_ = 0u;
        loop {
            let _e28 = w_u002e_sroa_u002e_0_u002e_142_;
            let _e30 = (_e28 + 16u);
            let _e34 = atomicAdd((&atomic_storage_0_1_[_e30]), 0u);
            let _e39 = atomicAdd((&atomic_storage_0_1_[_e30]), (0u - _e34));
            let _e41 = (_e28 + 1u);
            if (_e41 == _e4) {
                break;
            } else {
                w_u002e_sroa_u002e_0_u002e_142_ = _e41;
                continue;
            }
        }
    }
    let _e46 = uniform_struct_0_0_.f0_;
    if (_e46 == 0u) {
        max_reach_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = 0f;
        hi2_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = -3.4e38f;
        hi1_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = -3.4e38f;
        hi0_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = -3.4e38f;
        lo2_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = 3.4e38f;
        lo1_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = 3.4e38f;
        lo0_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = 3.4e38f;
        let _e64 = max_reach_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e66 = hi2_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e68 = hi1_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e70 = hi0_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e72 = lo2_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e74 = lo1_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e76 = lo0_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
        let _e77 = (_e70 - _e76);
        let _e78 = (_e68 - _e74);
        let _e79 = (_e66 - _e72);
        let _e80 = (_e78 > _e77);
        let _e84 = select(_e77, _e78, _e80);
        let _e86 = (_e79 > _e84);
        let _e92 = (_e64 * 2f);
        let _e107 = atomicAdd((&atomic_storage_0_1_[3u]), select(select(0u, 1u, _e80), 2u, _e86));
        let _e112 = atomicAdd((&atomic_storage_0_1_[4u]), bitcast<u32>(((select(select(_e76, _e74, _e80), _e72, _e86) - _e64) + -0.05f)));
        let _e117 = atomicAdd((&atomic_storage_0_1_[5u]), bitcast<u32>(max((_e92 + 0.05f), (((_e92 + select(_e84, _e79, _e86)) + 0.05f) / f32(_e4)))));
        let _e121 = atomicAdd((&atomic_storage_0_1_[6u]), _e4);
        return;
    } else {
        lo0_u002e_sroa_u002e_0_u002e_051_ = 3.4e38f;
        lo1_u002e_sroa_u002e_0_u002e_050_ = 3.4e38f;
        lo2_u002e_sroa_u002e_0_u002e_049_ = 3.4e38f;
        hi0_u002e_sroa_u002e_0_u002e_048_ = -3.4e38f;
        hi1_u002e_sroa_u002e_0_u002e_047_ = -3.4e38f;
        hi2_u002e_sroa_u002e_0_u002e_046_ = -3.4e38f;
        max_reach_u002e_sroa_u002e_0_u002e_045_ = 0f;
        sroa_u002e_0_u002e_044_ = 0u;
    }
    loop {
        let _e139 = lo0_u002e_sroa_u002e_0_u002e_051_;
        let _e141 = lo1_u002e_sroa_u002e_0_u002e_050_;
        let _e143 = lo2_u002e_sroa_u002e_0_u002e_049_;
        let _e145 = hi0_u002e_sroa_u002e_0_u002e_048_;
        let _e147 = hi1_u002e_sroa_u002e_0_u002e_047_;
        let _e149 = hi2_u002e_sroa_u002e_0_u002e_046_;
        let _e151 = max_reach_u002e_sroa_u002e_0_u002e_045_;
        let _e153 = sroa_u002e_0_u002e_044_;
        let _e155 = (_e153 * 24u);
        let _e158 = storage_0_2_[_e155];
        let _e163 = storage_0_2_[(_e155 | 1u)];
        let _e168 = storage_0_2_[(_e155 | 2u)];
        let _e173 = storage_0_2_[(_e155 | 3u)];
        let _e174 = min(_e139, _e158);
        out_u002e_4_ = _e174;
        let _e176 = min(_e141, _e163);
        out_u002e_5_ = _e176;
        let _e178 = min(_e143, _e168);
        out_u002e_6_ = _e178;
        let _e180 = max(_e145, _e158);
        out_u002e_7_ = _e180;
        let _e182 = max(_e147, _e163);
        out_u002e_8_ = _e182;
        let _e184 = max(_e149, _e168);
        out_u002e_9_ = _e184;
        let _e186 = max(_e151, _e173);
        out_u002e_10_ = _e186;
        let _e189 = (_e153 + 1u);
        if (_e189 == _e46) {
            max_reach_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e186;
            hi2_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e184;
            hi1_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e182;
            hi0_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e180;
            lo2_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e178;
            lo1_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e176;
            lo0_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e174;
            break;
        } else {
            lo0_u002e_sroa_u002e_0_u002e_051_ = _e174;
            lo1_u002e_sroa_u002e_0_u002e_050_ = _e176;
            lo2_u002e_sroa_u002e_0_u002e_049_ = _e178;
            hi0_u002e_sroa_u002e_0_u002e_048_ = _e180;
            hi1_u002e_sroa_u002e_0_u002e_047_ = _e182;
            hi2_u002e_sroa_u002e_0_u002e_046_ = _e184;
            max_reach_u002e_sroa_u002e_0_u002e_045_ = _e186;
            sroa_u002e_0_u002e_044_ = _e189;
            continue;
        }
    }
    let _e221 = max_reach_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e223 = hi2_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e225 = hi1_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e227 = hi0_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e229 = lo2_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e231 = lo1_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e233 = lo0_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
    let _e234 = (_e227 - _e233);
    let _e235 = (_e225 - _e231);
    let _e236 = (_e223 - _e229);
    let _e237 = (_e235 > _e234);
    let _e241 = select(_e234, _e235, _e237);
    let _e243 = (_e236 > _e241);
    let _e249 = (_e221 * 2f);
    let _e264 = atomicAdd((&atomic_storage_0_1_[3u]), select(select(0u, 1u, _e237), 2u, _e243));
    let _e269 = atomicAdd((&atomic_storage_0_1_[4u]), bitcast<u32>(((select(select(_e233, _e231, _e237), _e229, _e243) - _e221) + -0.05f)));
    let _e274 = atomicAdd((&atomic_storage_0_1_[5u]), bitcast<u32>(max((_e249 + 0.05f), (((_e249 + select(_e241, _e236, _e243)) + 0.05f) / f32(_e4)))));
    let _e278 = atomicAdd((&atomic_storage_0_1_[6u]), _e4);
    return;
}

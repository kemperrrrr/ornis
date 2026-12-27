struct UniformStruct0_ {
    f0_: u32,
    f1_: u32,
    f2_: f32,
    f3_: u32,
}

struct UniformStruct1_ {
    f0_: vec4<f32>,
    f1_: vec4<f32>,
}

@group(0) @binding(2)
var<uniform> uniform_struct_0_2_: UniformStruct0_;
@group(0) @binding(0)
var tex_0_0_: texture_2d<f32>;
@group(0) @binding(1)
var sampler_0_1_: sampler;
@group(0) @binding(3)
var<storage, read_write> storage_0_3_: array<f32>;
@group(0) @binding(5)
var tex_0_5_: texture_cube<f32>;
@group(0) @binding(4)
var<uniform> uniform_struct_0_4_: UniformStruct1_;

@compute @workgroup_size(8, 8, 1)
fn cs_main_equirect(@builtin(global_invocation_id) global_invocation_id: vec3<u32>) {
    var raw_u002e_sroa_u002e_0_u002e_0_: f32;
    var raw_u002e_sroa_u002e_16_u002e_0_: f32;
    var raw_u002e_sroa_u002e_9_u002e_0_: f32;

    let _e7 = uniform_struct_0_2_.f0_;
    if ((global_invocation_id.z < 6u) & ((global_invocation_id.x < _e7) & (global_invocation_id.y < _e7))) {
    } else {
        return;
    }
    let _e17 = f32(_e7);
    let _e22 = ((((f32(global_invocation_id.x) + 0.5f) / _e17) * 2f) + -1f);
    let _e30 = ((((f32(global_invocation_id.y) + 0.5f) / _e17) * 2f) + -1f);
    switch global_invocation_id.z {
        case 0u: {
            raw_u002e_sroa_u002e_0_u002e_0_ = 1f;
            raw_u002e_sroa_u002e_9_u002e_0_ = -(_e30);
            raw_u002e_sroa_u002e_16_u002e_0_ = -(_e22);
        }
        case 1u: {
            raw_u002e_sroa_u002e_0_u002e_0_ = -1f;
            raw_u002e_sroa_u002e_9_u002e_0_ = -(_e30);
            raw_u002e_sroa_u002e_16_u002e_0_ = _e22;
        }
        case 2u: {
            raw_u002e_sroa_u002e_0_u002e_0_ = _e22;
            raw_u002e_sroa_u002e_9_u002e_0_ = 1f;
            raw_u002e_sroa_u002e_16_u002e_0_ = _e30;
        }
        case 3u: {
            raw_u002e_sroa_u002e_0_u002e_0_ = _e22;
            raw_u002e_sroa_u002e_9_u002e_0_ = -1f;
            raw_u002e_sroa_u002e_16_u002e_0_ = -(_e30);
        }
        case 4u: {
            raw_u002e_sroa_u002e_0_u002e_0_ = _e22;
            raw_u002e_sroa_u002e_9_u002e_0_ = -(_e30);
            raw_u002e_sroa_u002e_16_u002e_0_ = 1f;
        }
        default: {
            raw_u002e_sroa_u002e_0_u002e_0_ = -(_e22);
            raw_u002e_sroa_u002e_9_u002e_0_ = -(_e30);
            raw_u002e_sroa_u002e_16_u002e_0_ = -1f;
        }
    }
    let _e63 = raw_u002e_sroa_u002e_0_u002e_0_;
    let _e65 = raw_u002e_sroa_u002e_9_u002e_0_;
    let _e67 = raw_u002e_sroa_u002e_16_u002e_0_;
    let _e81 = ((atan2(normalize(vec3<f32>(_e63, _e65, _e67)).z, normalize(vec3<f32>(_e63, _e65, _e67)).x) / 6.2831855f) + 0.5f);
    let _e83 = (_e81 - floor(_e81));
    let _e102 = textureSampleLevel(tex_0_0_, sampler_0_1_, vec2<f32>(select(0f, _e83, !((_e83 >= 1f))), clamp((acos(clamp(normalize(vec3<f32>(_e63, _e65, _e67)).y, -1f, 1f)) / 3.1415927f), 0f, 1f)), 0f);
    let _e113 = (((((_e7 * global_invocation_id.z) + global_invocation_id.y) * _e7) + global_invocation_id.x) * 3u);
    storage_0_3_[_e113] = _e102.x;
    storage_0_3_[(_e113 + 1u)] = _e102.y;
    storage_0_3_[(_e113 + 2u)] = _e102.z;
    return;
}

@compute @workgroup_size(8, 8, 1)
fn cs_main_irradiance(@builtin(global_invocation_id) global_invocation_id_1: vec3<u32>) {
    var bits_u002e_sroa_u002e_0_u002e_0_: u32;
    var out_u002e_11_: f32;
    var out_u002e_12_: f32;
    var out_u002e_13_: f32;
    var out_u002e_6_: u32;
    var raw_u002e_sroa_u002e_0_u002e_0_1: f32;
    var raw_u002e_sroa_u002e_16_u002e_0_1: f32;
    var raw_u002e_sroa_u002e_9_u002e_0_1: f32;
    var reversed_u002e_sroa_u002e_0_u002e_0_: u32;
    var sb_u002e_sroa_u002e_0_u002e_0_: f32;
    var sg_u002e_sroa_u002e_0_u002e_0_: f32;
    var sr_u002e_sroa_u002e_0_u002e_0_: f32;
    var sroa_u002e_0_u002e_0_: u32;
    var sroa_u002e_0_u002e_0_1: u32;

    let _e7 = uniform_struct_0_2_.f0_;
    if ((global_invocation_id_1.z < 6u) & ((global_invocation_id_1.x < _e7) & (global_invocation_id_1.y < _e7))) {
    } else {
        return;
    }
    let _e17 = f32(_e7);
    let _e22 = ((((f32(global_invocation_id_1.x) + 0.5f) / _e17) * 2f) + -1f);
    let _e30 = ((((f32(global_invocation_id_1.y) + 0.5f) / _e17) * 2f) + -1f);
    switch global_invocation_id_1.z {
        case 0u: {
            raw_u002e_sroa_u002e_0_u002e_0_1 = 1f;
            raw_u002e_sroa_u002e_9_u002e_0_1 = -(_e30);
            raw_u002e_sroa_u002e_16_u002e_0_1 = -(_e22);
        }
        case 1u: {
            raw_u002e_sroa_u002e_0_u002e_0_1 = -1f;
            raw_u002e_sroa_u002e_9_u002e_0_1 = -(_e30);
            raw_u002e_sroa_u002e_16_u002e_0_1 = _e22;
        }
        case 2u: {
            raw_u002e_sroa_u002e_0_u002e_0_1 = _e22;
            raw_u002e_sroa_u002e_9_u002e_0_1 = 1f;
            raw_u002e_sroa_u002e_16_u002e_0_1 = _e30;
        }
        case 3u: {
            raw_u002e_sroa_u002e_0_u002e_0_1 = _e22;
            raw_u002e_sroa_u002e_9_u002e_0_1 = -1f;
            raw_u002e_sroa_u002e_16_u002e_0_1 = -(_e30);
        }
        case 4u: {
            raw_u002e_sroa_u002e_0_u002e_0_1 = _e22;
            raw_u002e_sroa_u002e_9_u002e_0_1 = -(_e30);
            raw_u002e_sroa_u002e_16_u002e_0_1 = 1f;
        }
        default: {
            raw_u002e_sroa_u002e_0_u002e_0_1 = -(_e22);
            raw_u002e_sroa_u002e_9_u002e_0_1 = -(_e30);
            raw_u002e_sroa_u002e_16_u002e_0_1 = -1f;
        }
    }
    let _e63 = raw_u002e_sroa_u002e_0_u002e_0_1;
    let _e65 = raw_u002e_sroa_u002e_9_u002e_0_1;
    let _e67 = raw_u002e_sroa_u002e_16_u002e_0_1;
    sr_u002e_sroa_u002e_0_u002e_0_ = 0f;
    sg_u002e_sroa_u002e_0_u002e_0_ = 0f;
    sb_u002e_sroa_u002e_0_u002e_0_ = 0f;
    sroa_u002e_0_u002e_0_ = 0u;
    loop {
        let _e90 = sr_u002e_sroa_u002e_0_u002e_0_;
        let _e92 = sg_u002e_sroa_u002e_0_u002e_0_;
        let _e94 = sb_u002e_sroa_u002e_0_u002e_0_;
        let _e96 = sroa_u002e_0_u002e_0_;
        bits_u002e_sroa_u002e_0_u002e_0_ = _e96;
        reversed_u002e_sroa_u002e_0_u002e_0_ = 0u;
        sroa_u002e_0_u002e_0_1 = 0u;
        loop {
            let _e103 = bits_u002e_sroa_u002e_0_u002e_0_;
            let _e105 = reversed_u002e_sroa_u002e_0_u002e_0_;
            let _e107 = sroa_u002e_0_u002e_0_1;
            let _e129 = (((_e103 >> 3u) & 1u) | ((((_e103 >> 2u) & 1u) | ((_e103 & 2u) | ((_e105 << 3u) | ((_e103 << 2u) & 4u)))) << 1u));
            out_u002e_6_ = _e129;
            let _e134 = (_e107 + 4u);
            if (_e134 == 32u) {
                break;
            } else {
                bits_u002e_sroa_u002e_0_u002e_0_ = (_e103 >> 4u);
                reversed_u002e_sroa_u002e_0_u002e_0_ = _e129;
                sroa_u002e_0_u002e_0_1 = _e134;
                continue;
            }
        }
        let _e147 = out_u002e_6_;
        let _e152 = ((f32(_e96) * 0.03125f) * 6.2831855f);
        let _e156 = sqrt((f32(_e147) * 0.00000000023283064f));
        let _e162 = sqrt(max((1f - (_e156 * _e156)), 0f));
        let _e164 = (_e162 * cos(_e152));
        let _e166 = (_e162 * sin(_e152));
        let _e170 = !((abs(normalize(vec3<f32>(_e63, _e65, _e67)).z) >= 0.999f));
        let _e173 = select(1f, 0f, _e170);
        let _e176 = select(0f, 1f, _e170);
        let _e178 = ((normalize(vec3<f32>(_e63, _e65, _e67)).z * 0f) - (normalize(vec3<f32>(_e63, _e65, _e67)).y * _e176));
        let _e181 = ((normalize(vec3<f32>(_e63, _e65, _e67)).x * _e176) - (normalize(vec3<f32>(_e63, _e65, _e67)).z * _e173));
        let _e183 = ((normalize(vec3<f32>(_e63, _e65, _e67)).y * _e173) - (normalize(vec3<f32>(_e63, _e65, _e67)).x * 0f));
        let _e187 = max(length(vec3<f32>(_e178, _e181, _e183)), 0.000001f);
        let _e188 = (_e178 / _e187);
        let _e189 = (_e181 / _e187);
        let _e190 = (_e183 / _e187);
        let _e215 = vec3<f32>(((normalize(vec3<f32>(_e63, _e65, _e67)).x * _e156) + ((_e164 * _e188) + (_e166 * ((normalize(vec3<f32>(_e63, _e65, _e67)).y * _e190) - (normalize(vec3<f32>(_e63, _e65, _e67)).z * _e189))))), ((normalize(vec3<f32>(_e63, _e65, _e67)).y * _e156) + ((_e164 * _e189) + (_e166 * ((normalize(vec3<f32>(_e63, _e65, _e67)).z * _e188) - (normalize(vec3<f32>(_e63, _e65, _e67)).x * _e190))))), ((normalize(vec3<f32>(_e63, _e65, _e67)).z * _e156) + ((_e164 * _e190) + (_e166 * ((normalize(vec3<f32>(_e63, _e65, _e67)).x * _e189) - (normalize(vec3<f32>(_e63, _e65, _e67)).y * _e188))))));
        let _e219 = textureSampleLevel(tex_0_5_, sampler_0_1_, _e215, 0f);
        let _e221 = (_e90 + _e219.x);
        out_u002e_11_ = _e221;
        let _e224 = textureSampleLevel(tex_0_5_, sampler_0_1_, _e215, 0f);
        let _e226 = (_e92 + _e224.y);
        out_u002e_12_ = _e226;
        let _e229 = textureSampleLevel(tex_0_5_, sampler_0_1_, _e215, 0f);
        let _e231 = (_e94 + _e229.z);
        out_u002e_13_ = _e231;
        let _e234 = (_e96 + 1u);
        if (_e234 == 32u) {
            break;
        } else {
            sr_u002e_sroa_u002e_0_u002e_0_ = _e221;
            sg_u002e_sroa_u002e_0_u002e_0_ = _e226;
            sb_u002e_sroa_u002e_0_u002e_0_ = _e231;
            sroa_u002e_0_u002e_0_ = _e234;
            continue;
        }
    }
    let _e242 = out_u002e_11_;
    let _e244 = out_u002e_12_;
    let _e246 = out_u002e_13_;
    let _e258 = (((((_e7 * global_invocation_id_1.z) + global_invocation_id_1.y) * _e7) + global_invocation_id_1.x) * 3u);
    storage_0_3_[_e258] = (_e242 * 0.03125f);
    storage_0_3_[(_e258 + 1u)] = (_e244 * 0.03125f);
    storage_0_3_[(_e258 + 2u)] = (_e246 * 0.03125f);
    return;
}

@compute @workgroup_size(8, 8, 1)
fn cs_main_prefilter(@builtin(global_invocation_id) global_invocation_id_2: vec3<u32>) {
    var bits_u002e_sroa_u002e_0_u002e_0_1: u32;
    var out_u002e_6_1: u32;
    var out_u002e_sb_u002e_sroa_u002e_0_u002e_1_: f32;
    var out_u002e_sg_u002e_sroa_u002e_0_u002e_1_: f32;
    var out_u002e_sr_u002e_sroa_u002e_0_u002e_1_: f32;
    var out_u002e_sw_u002e_sroa_u002e_0_u002e_1_: f32;
    var raw_u002e_sroa_u002e_0_u002e_0_2: f32;
    var raw_u002e_sroa_u002e_16_u002e_0_2: f32;
    var raw_u002e_sroa_u002e_9_u002e_0_2: f32;
    var reversed_u002e_sroa_u002e_0_u002e_0_1: u32;
    var rgb_u002e_sroa_u002e_0_u002e_0_: f32;
    var rgb_u002e_sroa_u002e_10_u002e_0_: f32;
    var rgb_u002e_sroa_u002e_6_u002e_0_: f32;
    var sb_u002e_sroa_u002e_0_u002e_0_1: f32;
    var sb_u002e_sroa_u002e_0_u002e_1_: f32;
    var sg_u002e_sroa_u002e_0_u002e_0_1: f32;
    var sg_u002e_sroa_u002e_0_u002e_1_: f32;
    var sr_u002e_sroa_u002e_0_u002e_0_1: f32;
    var sr_u002e_sroa_u002e_0_u002e_1_: f32;
    var sroa_u002e_0_u002e_0_2: u32;
    var sroa_u002e_0_u002e_0_3: u32;
    var sw_u002e_sroa_u002e_0_u002e_0_: f32;
    var sw_u002e_sroa_u002e_0_u002e_1_: f32;

    let _e7 = uniform_struct_0_2_.f0_;
    let _e10 = uniform_struct_0_2_.f2_;
    if ((global_invocation_id_2.z < 6u) & ((global_invocation_id_2.x < _e7) & (global_invocation_id_2.y < _e7))) {
    } else {
        return;
    }
    let _e20 = f32(_e7);
    let _e25 = ((((f32(global_invocation_id_2.x) + 0.5f) / _e20) * 2f) + -1f);
    let _e33 = ((((f32(global_invocation_id_2.y) + 0.5f) / _e20) * 2f) + -1f);
    switch global_invocation_id_2.z {
        case 0u: {
            raw_u002e_sroa_u002e_16_u002e_0_2 = -(_e25);
            raw_u002e_sroa_u002e_9_u002e_0_2 = -(_e33);
            raw_u002e_sroa_u002e_0_u002e_0_2 = 1f;
        }
        case 1u: {
            raw_u002e_sroa_u002e_16_u002e_0_2 = _e25;
            raw_u002e_sroa_u002e_9_u002e_0_2 = -(_e33);
            raw_u002e_sroa_u002e_0_u002e_0_2 = -1f;
        }
        case 2u: {
            raw_u002e_sroa_u002e_16_u002e_0_2 = _e33;
            raw_u002e_sroa_u002e_9_u002e_0_2 = 1f;
            raw_u002e_sroa_u002e_0_u002e_0_2 = _e25;
        }
        case 3u: {
            raw_u002e_sroa_u002e_16_u002e_0_2 = -(_e33);
            raw_u002e_sroa_u002e_9_u002e_0_2 = -1f;
            raw_u002e_sroa_u002e_0_u002e_0_2 = _e25;
        }
        case 4u: {
            raw_u002e_sroa_u002e_16_u002e_0_2 = 1f;
            raw_u002e_sroa_u002e_9_u002e_0_2 = -(_e33);
            raw_u002e_sroa_u002e_0_u002e_0_2 = _e25;
        }
        default: {
            raw_u002e_sroa_u002e_16_u002e_0_2 = -1f;
            raw_u002e_sroa_u002e_9_u002e_0_2 = -(_e33);
            raw_u002e_sroa_u002e_0_u002e_0_2 = -(_e25);
        }
    }
    let _e66 = raw_u002e_sroa_u002e_16_u002e_0_2;
    let _e68 = raw_u002e_sroa_u002e_9_u002e_0_2;
    let _e70 = raw_u002e_sroa_u002e_0_u002e_0_2;
    if !((_e10 <= 0.0001f)) {
        let _e83 = (_e10 * _e10);
        sr_u002e_sroa_u002e_0_u002e_0_1 = 0f;
        sg_u002e_sroa_u002e_0_u002e_0_1 = 0f;
        sb_u002e_sroa_u002e_0_u002e_0_1 = 0f;
        sw_u002e_sroa_u002e_0_u002e_0_ = 0f;
        sroa_u002e_0_u002e_0_3 = 0u;
        loop {
            let _e102 = sr_u002e_sroa_u002e_0_u002e_0_1;
            let _e104 = sg_u002e_sroa_u002e_0_u002e_0_1;
            let _e106 = sb_u002e_sroa_u002e_0_u002e_0_1;
            let _e108 = sw_u002e_sroa_u002e_0_u002e_0_;
            let _e110 = sroa_u002e_0_u002e_0_3;
            bits_u002e_sroa_u002e_0_u002e_0_1 = _e110;
            reversed_u002e_sroa_u002e_0_u002e_0_1 = 0u;
            sroa_u002e_0_u002e_0_2 = 0u;
            loop {
                let _e117 = bits_u002e_sroa_u002e_0_u002e_0_1;
                let _e119 = reversed_u002e_sroa_u002e_0_u002e_0_1;
                let _e121 = sroa_u002e_0_u002e_0_2;
                let _e143 = (((_e117 >> 3u) & 1u) | ((((_e117 >> 2u) & 1u) | ((_e117 & 2u) | ((_e119 << 3u) | ((_e117 << 2u) & 4u)))) << 1u));
                out_u002e_6_1 = _e143;
                let _e148 = (_e121 + 4u);
                if (_e148 == 32u) {
                    break;
                } else {
                    bits_u002e_sroa_u002e_0_u002e_0_1 = (_e117 >> 4u);
                    reversed_u002e_sroa_u002e_0_u002e_0_1 = _e143;
                    sroa_u002e_0_u002e_0_2 = _e148;
                    continue;
                }
            }
            let _e163 = out_u002e_6_1;
            let _e169 = (f32(_e163) * 0.00000000023283064f);
            let _e173 = select(0.999999f, _e169, (_e169 < 0.999999f));
            let _e175 = ((f32(_e110) * 0.03125f) * 6.2831855f);
            let _e182 = sqrt(((1f - _e173) / ((((_e83 * _e83) + -1f) * _e173) + 1f)));
            let _e188 = sqrt(max((1f - (_e182 * _e182)), 0f));
            let _e190 = (_e188 * cos(_e175));
            let _e192 = (_e188 * sin(_e175));
            let _e196 = !((abs(normalize(vec3<f32>(_e70, _e68, _e66)).z) >= 0.999f));
            let _e199 = select(1f, 0f, _e196);
            let _e202 = select(0f, 1f, _e196);
            let _e204 = ((normalize(vec3<f32>(_e70, _e68, _e66)).z * 0f) - (normalize(vec3<f32>(_e70, _e68, _e66)).y * _e202));
            let _e207 = ((normalize(vec3<f32>(_e70, _e68, _e66)).x * _e202) - (normalize(vec3<f32>(_e70, _e68, _e66)).z * _e199));
            let _e209 = ((normalize(vec3<f32>(_e70, _e68, _e66)).y * _e199) - (normalize(vec3<f32>(_e70, _e68, _e66)).x * 0f));
            let _e213 = max(length(vec3<f32>(_e204, _e207, _e209)), 0.000001f);
            let _e214 = (_e204 / _e213);
            let _e215 = (_e207 / _e213);
            let _e216 = (_e209 / _e213);
            let _e230 = ((normalize(vec3<f32>(_e70, _e68, _e66)).x * _e182) + ((_e190 * _e214) + (_e192 * ((normalize(vec3<f32>(_e70, _e68, _e66)).y * _e216) - (normalize(vec3<f32>(_e70, _e68, _e66)).z * _e215)))));
            let _e235 = ((normalize(vec3<f32>(_e70, _e68, _e66)).y * _e182) + ((_e190 * _e215) + (_e192 * ((normalize(vec3<f32>(_e70, _e68, _e66)).z * _e214) - (normalize(vec3<f32>(_e70, _e68, _e66)).x * _e216)))));
            let _e240 = ((normalize(vec3<f32>(_e70, _e68, _e66)).z * _e182) + ((_e190 * _e216) + (_e192 * ((normalize(vec3<f32>(_e70, _e68, _e66)).x * _e215) - (normalize(vec3<f32>(_e70, _e68, _e66)).y * _e214)))));
            let _e243 = dot(vec3<f32>(normalize(vec3<f32>(_e70, _e68, _e66)).x, normalize(vec3<f32>(_e70, _e68, _e66)).y, normalize(vec3<f32>(_e70, _e68, _e66)).z), vec3<f32>(_e230, _e235, _e240));
            let _e247 = (((_e243 * _e230) * 2f) - normalize(vec3<f32>(_e70, _e68, _e66)).x);
            let _e251 = (((_e243 * _e235) * 2f) - normalize(vec3<f32>(_e70, _e68, _e66)).y);
            let _e255 = (((_e243 * _e240) * 2f) - normalize(vec3<f32>(_e70, _e68, _e66)).z);
            let _e258 = dot(vec3<f32>(normalize(vec3<f32>(_e70, _e68, _e66)).x, normalize(vec3<f32>(_e70, _e68, _e66)).y, normalize(vec3<f32>(_e70, _e68, _e66)).z), vec3<f32>(_e247, _e251, _e255));
            if (_e258 > 0f) {
                let _e261 = vec3<f32>(_e247, _e251, _e255);
                let _e265 = textureSampleLevel(tex_0_5_, sampler_0_1_, _e261, 0f);
                let _e270 = textureSampleLevel(tex_0_5_, sampler_0_1_, _e261, 0f);
                let _e275 = textureSampleLevel(tex_0_5_, sampler_0_1_, _e261, 0f);
                sw_u002e_sroa_u002e_0_u002e_1_ = (_e108 + _e258);
                sb_u002e_sroa_u002e_0_u002e_1_ = (_e106 + (_e258 * _e275.z));
                sg_u002e_sroa_u002e_0_u002e_1_ = (_e104 + (_e258 * _e270.y));
                sr_u002e_sroa_u002e_0_u002e_1_ = (_e102 + (_e258 * _e265.x));
            } else {
                sw_u002e_sroa_u002e_0_u002e_1_ = _e108;
                sb_u002e_sroa_u002e_0_u002e_1_ = _e106;
                sg_u002e_sroa_u002e_0_u002e_1_ = _e104;
                sr_u002e_sroa_u002e_0_u002e_1_ = _e102;
            }
            let _e289 = sw_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_sw_u002e_sroa_u002e_0_u002e_1_ = _e289;
            let _e292 = sb_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_sb_u002e_sroa_u002e_0_u002e_1_ = _e292;
            let _e295 = sg_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_sg_u002e_sroa_u002e_0_u002e_1_ = _e295;
            let _e298 = sr_u002e_sroa_u002e_0_u002e_1_;
            out_u002e_sr_u002e_sroa_u002e_0_u002e_1_ = _e298;
            let _e301 = (_e110 + 1u);
            if (_e301 == 32u) {
                break;
            } else {
                sr_u002e_sroa_u002e_0_u002e_0_1 = _e298;
                sg_u002e_sroa_u002e_0_u002e_0_1 = _e295;
                sb_u002e_sroa_u002e_0_u002e_0_1 = _e292;
                sw_u002e_sroa_u002e_0_u002e_0_ = _e289;
                sroa_u002e_0_u002e_0_3 = _e301;
                continue;
            }
        }
        let _e310 = out_u002e_sw_u002e_sroa_u002e_0_u002e_1_;
        let _e312 = out_u002e_sr_u002e_sroa_u002e_0_u002e_1_;
        let _e314 = out_u002e_sg_u002e_sroa_u002e_0_u002e_1_;
        let _e316 = out_u002e_sb_u002e_sroa_u002e_0_u002e_1_;
        if !((_e310 <= 0f)) {
            rgb_u002e_sroa_u002e_10_u002e_0_ = (_e316 / _e310);
            rgb_u002e_sroa_u002e_6_u002e_0_ = (_e314 / _e310);
            rgb_u002e_sroa_u002e_0_u002e_0_ = (_e312 / _e310);
        } else {
            rgb_u002e_sroa_u002e_10_u002e_0_ = 0f;
            rgb_u002e_sroa_u002e_6_u002e_0_ = 0f;
            rgb_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
    } else {
        let _e332 = vec3<f32>(normalize(vec3<f32>(_e70, _e68, _e66)).x, normalize(vec3<f32>(_e70, _e68, _e66)).y, normalize(vec3<f32>(_e70, _e68, _e66)).z);
        let _e336 = textureSampleLevel(tex_0_5_, sampler_0_1_, _e332, 0f);
        let _e339 = textureSampleLevel(tex_0_5_, sampler_0_1_, _e332, 0f);
        let _e342 = textureSampleLevel(tex_0_5_, sampler_0_1_, _e332, 0f);
        rgb_u002e_sroa_u002e_10_u002e_0_ = _e342.z;
        rgb_u002e_sroa_u002e_6_u002e_0_ = _e339.y;
        rgb_u002e_sroa_u002e_0_u002e_0_ = _e336.x;
    }
    let _e348 = rgb_u002e_sroa_u002e_10_u002e_0_;
    let _e350 = rgb_u002e_sroa_u002e_6_u002e_0_;
    let _e352 = rgb_u002e_sroa_u002e_0_u002e_0_;
    let _e358 = (((((_e7 * global_invocation_id_2.z) + global_invocation_id_2.y) * _e7) + global_invocation_id_2.x) * 3u);
    storage_0_3_[_e358] = _e352;
    storage_0_3_[(_e358 + 1u)] = _e350;
    storage_0_3_[(_e358 + 2u)] = _e348;
    return;
}

@compute @workgroup_size(8, 8, 1)
fn cs_main_procedural(@builtin(global_invocation_id) global_invocation_id_3: vec3<u32>) {
    var raw_u002e_sroa_u002e_0_u002e_0_3: f32;
    var raw_u002e_sroa_u002e_16_u002e_0_3: f32;
    var raw_u002e_sroa_u002e_9_u002e_0_3: f32;
    var rgb_u002e_sroa_u002e_0_u002e_0_1: f32;
    var rgb_u002e_sroa_u002e_0_u002e_0_2: f32;
    var rgb_u002e_sroa_u002e_5_u002e_0_: f32;
    var rgb_u002e_sroa_u002e_5_u002e_0_1: f32;
    var rgb_u002e_sroa_u002e_8_u002e_0_: f32;
    var rgb_u002e_sroa_u002e_8_u002e_0_1: f32;

    let _e7 = uniform_struct_0_2_.f0_;
    if ((global_invocation_id_3.z < 6u) & ((global_invocation_id_3.x < _e7) & (global_invocation_id_3.y < _e7))) {
    } else {
        return;
    }
    let _e17 = f32(_e7);
    let _e22 = ((((f32(global_invocation_id_3.x) + 0.5f) / _e17) * 2f) + -1f);
    let _e30 = ((((f32(global_invocation_id_3.y) + 0.5f) / _e17) * 2f) + -1f);
    switch global_invocation_id_3.z {
        case 0u: {
            raw_u002e_sroa_u002e_0_u002e_0_3 = 1f;
            raw_u002e_sroa_u002e_9_u002e_0_3 = -(_e30);
            raw_u002e_sroa_u002e_16_u002e_0_3 = -(_e22);
        }
        case 1u: {
            raw_u002e_sroa_u002e_0_u002e_0_3 = -1f;
            raw_u002e_sroa_u002e_9_u002e_0_3 = -(_e30);
            raw_u002e_sroa_u002e_16_u002e_0_3 = _e22;
        }
        case 2u: {
            raw_u002e_sroa_u002e_0_u002e_0_3 = _e22;
            raw_u002e_sroa_u002e_9_u002e_0_3 = 1f;
            raw_u002e_sroa_u002e_16_u002e_0_3 = _e30;
        }
        case 3u: {
            raw_u002e_sroa_u002e_0_u002e_0_3 = _e22;
            raw_u002e_sroa_u002e_9_u002e_0_3 = -1f;
            raw_u002e_sroa_u002e_16_u002e_0_3 = -(_e30);
        }
        case 4u: {
            raw_u002e_sroa_u002e_0_u002e_0_3 = _e22;
            raw_u002e_sroa_u002e_9_u002e_0_3 = -(_e30);
            raw_u002e_sroa_u002e_16_u002e_0_3 = 1f;
        }
        default: {
            raw_u002e_sroa_u002e_0_u002e_0_3 = -(_e22);
            raw_u002e_sroa_u002e_9_u002e_0_3 = -(_e30);
            raw_u002e_sroa_u002e_16_u002e_0_3 = -1f;
        }
    }
    let _e63 = raw_u002e_sroa_u002e_0_u002e_0_3;
    let _e65 = raw_u002e_sroa_u002e_9_u002e_0_3;
    let _e67 = raw_u002e_sroa_u002e_16_u002e_0_3;
    let _e80 = uniform_struct_0_4_.f0_.x;
    let _e84 = uniform_struct_0_4_.f0_.y;
    let _e88 = uniform_struct_0_4_.f0_.z;
    let _e92 = uniform_struct_0_4_.f0_.w;
    let _e94 = max(_e92, 1f);
    let _e98 = uniform_struct_0_4_.f1_.x;
    let _e100 = max(_e98, 0f);
    if (normalize(vec3<f32>(_e63, _e65, _e67)).y < 0f) {
        let _e105 = ((0.04f / _e94) * _e100);
        rgb_u002e_sroa_u002e_8_u002e_0_1 = _e105;
        rgb_u002e_sroa_u002e_5_u002e_0_1 = _e105;
        rgb_u002e_sroa_u002e_0_u002e_0_2 = _e105;
    } else {
        let _e112 = acos(clamp(normalize(vec3<f32>(_e63, _e65, _e67)).y, -1f, 1f));
        let _e116 = acos(clamp(_e84, -1f, 1f));
        let _e123 = acos(clamp(dot(vec3<f32>(normalize(vec3<f32>(_e63, _e65, _e67)).x, normalize(vec3<f32>(_e63, _e65, _e67)).y, normalize(vec3<f32>(_e63, _e65, _e67)).z), vec3<f32>(_e80, _e84, _e88)), -1f, 1f));
        let _e127 = (0.4275f - (_e94 * 0.3554f));
        let _e131 = ((_e94 * 0.1206f) + -2.5771f);
        let _e145 = cos(_e123);
        let _e154 = cos(_e116);
        let _e162 = (0.0008f - (_e94 * 0.0665f));
        let _e166 = (-0.8989f - (_e94 * 0.0641f));
        let _e167 = (_e94 * _e94);
        let _e168 = (_e116 * _e116);
        let _e169 = (_e116 * _e168);
        let _e173 = cos(_e123);
        let _e182 = cos(_e116);
        let _e190 = (-0.2608f - (_e94 * 0.0167f));
        let _e194 = (0.0092f - (_e94 * 0.095f));
        let _e198 = (0.2102f - (_e94 * 0.0079f));
        let _e202 = (-1.6537f - (_e94 * 0.0441f));
        let _e206 = (0.0529f - (_e94 * 0.0109f));
        let _e242 = cos(_e123);
        let _e261 = cos(_e116);
        let _e279 = ((((((_e116 * 0.0667f) + ((_e169 * 0.15346f) - (_e168 * 0.26756f))) + 0.26688f) + ((_e167 * ((_e116 * 0.00317f) + ((_e169 * 0.00275f) - (_e168 * 0.0061f)))) + (_e94 * ((((_e168 * 0.0897f) - (_e169 * 0.04214f)) - (_e116 * 0.04153f)) + 0.00516f)))) * (((_e190 * exp((_e194 / max(cos(_e112), 0.0001f)))) + 1f) * ((_e242 * (_e206 * _e242)) + ((_e198 * exp((_e202 * _e123))) + 1f)))) / max((((_e190 * exp((_e194 / max(cos(0f), 0.0001f)))) + 1f) * ((_e261 * (_e206 * _e261)) + ((_e198 * exp((_e202 * _e116))) + 1f))), 0.0001f));
        if (abs(_e279) < 0.0001f) {
            rgb_u002e_sroa_u002e_0_u002e_0_1 = 0f;
            rgb_u002e_sroa_u002e_5_u002e_0_ = 0f;
            rgb_u002e_sroa_u002e_8_u002e_0_ = 0f;
        } else {
            let _e324 = (-0.2592f - (_e94 * 0.0193f));
            let _e331 = (0.2125f - (_e94 * 0.0004f));
            let _e338 = (0.0452f - (_e94 * 0.0033f));
            let _e356 = ((((((_e116 * 0.06052f) + ((_e169 * 0.11693f) - (_e168 * 0.21196f))) + 0.25886f) + ((_e167 * ((_e116 * 0.00209f) + ((_e169 * 0.00166f) - (_e168 * 0.00375f)))) + (_e94 * ((((_e168 * 0.06377f) - (_e169 * 0.02903f)) - (_e116 * 0.03202f)) + 0.00394f)))) * (((_e324 * exp((_e162 / max(cos(_e112), 0.0001f)))) + 1f) * ((_e173 * (_e338 * _e173)) + ((_e331 * exp((_e166 * _e123))) + 1f)))) / max((((_e324 * exp((_e162 / max(cos(0f), 0.0001f)))) + 1f) * ((_e182 * (_e338 * _e182)) + ((_e331 * exp((_e166 * _e116))) + 1f))), 0.0001f));
            let _e372 = ((_e94 * 0.1787f) + -1.463f);
            let _e379 = (5.3251f - (_e94 * 0.0227f));
            let _e386 = (0.3703f - (_e94 * 0.067f));
            let _e406 = max(((max((((((_e94 * 4.0453f) + -4.971f) * tan(((0.44444445f - (_e94 / 120f)) * (3.1415927f - (_e116 * 2f))))) - (_e94 * 0.2155f)) + 2.4192f), 0f) * (((_e372 * exp((_e127 / max(cos(_e112), 0.0001f)))) + 1f) * ((_e145 * (_e386 * _e145)) + ((_e379 * exp((_e131 * _e123))) + 1f)))) / max((((_e372 * exp((_e127 / max(cos(0f), 0.0001f)))) + 1f) * ((_e154 * (_e386 * _e154)) + ((_e379 * exp((_e131 * _e116))) + 1f))), 0.0001f)), 0f);
            let _e408 = ((_e406 * _e356) / _e279);
            let _e413 = ((_e406 * ((1f - _e356) - _e279)) / _e279);
            rgb_u002e_sroa_u002e_0_u002e_0_1 = max((((_e408 * 3.2406f) - (_e406 * 1.5372f)) - (_e413 * 0.4986f)), 0f);
            rgb_u002e_sroa_u002e_5_u002e_0_ = max((((_e406 * 1.8758f) - (_e408 * 0.9689f)) + (_e413 * 0.0415f)), 0f);
            rgb_u002e_sroa_u002e_8_u002e_0_ = max((((_e408 * 0.0557f) - (_e406 * 0.204f)) + (_e413 * 1.057f)), 0f);
        }
        let _e448 = rgb_u002e_sroa_u002e_0_u002e_0_1;
        let _e450 = rgb_u002e_sroa_u002e_5_u002e_0_;
        let _e452 = rgb_u002e_sroa_u002e_8_u002e_0_;
        rgb_u002e_sroa_u002e_8_u002e_0_1 = (_e100 * _e452);
        rgb_u002e_sroa_u002e_5_u002e_0_1 = (_e100 * _e450);
        rgb_u002e_sroa_u002e_0_u002e_0_2 = (_e100 * _e448);
    }
    let _e460 = rgb_u002e_sroa_u002e_8_u002e_0_1;
    let _e462 = rgb_u002e_sroa_u002e_5_u002e_0_1;
    let _e464 = rgb_u002e_sroa_u002e_0_u002e_0_2;
    let _e470 = (((((_e7 * global_invocation_id_3.z) + global_invocation_id_3.y) * _e7) + global_invocation_id_3.x) * 3u);
    storage_0_3_[_e470] = _e464;
    storage_0_3_[(_e470 + 1u)] = _e462;
    storage_0_3_[(_e470 + 2u)] = _e460;
    return;
}

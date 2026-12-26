struct FragmentOut {
    @location(0) o0_: vec4<f32>,
    @location(1) o1_: vec4<f32>,
}

struct UniformStruct0_ {
    f0_: f32,
    f1_: f32,
    f2_: f32,
    f3_: f32,
    f4_: u32,
    f5_: f32,
    f6_: f32,
    f7_: f32,
}

struct VertexOut {
    @builtin(position) position: vec4<f32>,
    @location(0) o0_: vec2<f32>,
}

@group(0) @binding(0)
var tex_0_0_: texture_2d<f32>;
@group(0) @binding(1)
var sampler_0_1_: sampler;
@group(0) @binding(2)
var tex_0_2_: texture_depth_multisampled_2d;
@group(0) @binding(6)
var<uniform> uniform_struct_0_6_: UniformStruct0_;
@group(0) @binding(3)
var tex_0_3_: texture_2d<f32>;
@group(0) @binding(4)
var tex_0_4_: texture_2d<u32>;
@group(0) @binding(5)
var tex_0_5_: texture_2d<f32>;

@fragment
fn fs_main(@builtin(position) position: vec4<f32>, @location(0) uv: vec2<f32>) -> FragmentOut {
    var bounds_u002e_sroa_u002e_0_u002e_096_: f32;
    var bounds_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var bounds_u002e_sroa_u002e_0_u002e_169_: f32;
    var bounds_u002e_sroa_u002e_10_u002e_098_: f32;
    var bounds_u002e_sroa_u002e_10_u002e_0_u002e_lcssa: f32;
    var bounds_u002e_sroa_u002e_10_u002e_171_: f32;
    var bounds_u002e_sroa_u002e_14_u002e_099_: f32;
    var bounds_u002e_sroa_u002e_14_u002e_0_u002e_lcssa: f32;
    var bounds_u002e_sroa_u002e_14_u002e_172_: f32;
    var bounds_u002e_sroa_u002e_18_: f32;
    var bounds_u002e_sroa_u002e_18_u002e_0_u002e_lcssa: f32;
    var bounds_u002e_sroa_u002e_18_u002e_173_: f32;
    var bounds_u002e_sroa_u002e_22_: f32;
    var bounds_u002e_sroa_u002e_22_u002e_0_u002e_lcssa: f32;
    var bounds_u002e_sroa_u002e_22_u002e_174_: f32;
    var bounds_u002e_sroa_u002e_6_u002e_097_: f32;
    var bounds_u002e_sroa_u002e_6_u002e_0_u002e_lcssa: f32;
    var bounds_u002e_sroa_u002e_6_u002e_170_: f32;
    var count_u002e_sroa_u002e_0_u002e_0_: f32;
    var count_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var count_u002e_sroa_u002e_0_u002e_1_: f32;
    var dx_u002e_sroa_u002e_0_u002e_0_: u32;
    var dy_u002e_sroa_u002e_0_u002e_0_: u32;
    var fragment_out: FragmentOut;
    var out_u002e_10_: f32;
    var out_u002e_11_: f32;
    var out_u002e_12_: f32;
    var out_u002e_13_: f32;
    var out_u002e_14_: f32;
    var out_u002e_15_: f32;
    var out_u002e_16_: f32;
    var out_u002e_17_: f32;
    var out_u002e_18_: f32;
    var out_u002e_19_: f32;
    var out_u002e_20_: f32;
    var out_u002e_8_: f32;
    var out_u002e_9_: f32;
    var result_b_u002e_sroa_u002e_0_u002e_0_: f32;
    var result_g_u002e_sroa_u002e_0_u002e_0_: f32;
    var result_r_u002e_sroa_u002e_0_u002e_0_: f32;
    var sum_cg_u002e_sroa_u002e_0_u002e_0_: f32;
    var sum_cg_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var sum_cg_u002e_sroa_u002e_0_u002e_1_: f32;
    var sum_co_u002e_sroa_u002e_0_u002e_0_: f32;
    var sum_co_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var sum_co_u002e_sroa_u002e_0_u002e_1_: f32;
    var sum_sq_cg_u002e_sroa_u002e_0_u002e_0_: f32;
    var sum_sq_cg_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var sum_sq_cg_u002e_sroa_u002e_0_u002e_1_: f32;
    var sum_sq_co_u002e_sroa_u002e_0_u002e_0_: f32;
    var sum_sq_co_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var sum_sq_co_u002e_sroa_u002e_0_u002e_1_: f32;
    var sum_sq_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var sum_sq_y_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var sum_sq_y_u002e_sroa_u002e_0_u002e_1_: f32;
    var sum_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var sum_y_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var sum_y_u002e_sroa_u002e_0_u002e_1_: f32;

    let _e5 = textureDimensions(tex_0_0_);
    let _e8 = f32(bitcast<i32>(_e5.x));
    let _e11 = f32(bitcast<i32>(_e5.y));
    let _e13 = u32((uv.x * _e8));
    let _e15 = u32((uv.y * _e11));
    let _e19 = textureSampleLevel(tex_0_0_, sampler_0_1_, vec2<f32>(uv.x, uv.y), 0f);
    let _e30 = textureLoad(tex_0_2_, vec2<i32>(bitcast<i32>(_e13), bitcast<i32>(_e15)), 0u);
    let _e33 = uniform_struct_0_6_.f5_;
    if select((_e30 >= 1f), (_e30 <= 0f), (_e33 > 0.5f)) {
        fragment_out.o0_ = vec4<f32>(_e19.x, _e19.y, _e19.z, 1f);
        fragment_out.o1_ = vec4<f32>(_e19.x, _e19.y, _e19.z, 1f);
    } else {
        let _e54 = textureLoad(tex_0_3_, vec2<i32>(bitcast<i32>(_e13), bitcast<i32>(_e15)), 0i);
        let _e60 = textureLoad(tex_0_3_, vec2<i32>(bitcast<i32>(_e13), bitcast<i32>(_e15)), 0i);
        let _e67 = textureLoad(tex_0_4_, vec2<i32>(bitcast<i32>(_e13), bitcast<i32>(_e15)), 0i);
        let _e69 = (uv.x - _e54.x);
        let _e70 = (uv.y - _e60.y);
        if ((_e69 >= 0f) & (_e69 <= 1f)) {
            if ((_e67.x != 65535u) & ((_e70 >= 0f) & (_e70 <= 1f))) {
                let _e89 = uniform_struct_0_6_.f2_;
                let _e91 = bitcast<u32>(i32(_e89));
                let _e93 = (0u - _e91);
                if (bitcast<i32>(_e91) < bitcast<i32>(_e93)) {
                    bounds_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = 3.4028234e38f;
                    bounds_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = 3.4028234e38f;
                    bounds_u002e_sroa_u002e_10_u002e_0_u002e_lcssa = 3.4028234e38f;
                    bounds_u002e_sroa_u002e_14_u002e_0_u002e_lcssa = -3.4028234e38f;
                    bounds_u002e_sroa_u002e_18_u002e_0_u002e_lcssa = -3.4028234e38f;
                    bounds_u002e_sroa_u002e_22_u002e_0_u002e_lcssa = -3.4028234e38f;
                    count_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = 0f;
                    sum_sq_cg_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = 0f;
                    sum_sq_co_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = 0f;
                    sum_sq_y_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = 0f;
                    sum_cg_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = 0f;
                    sum_co_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = 0f;
                    sum_y_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = 0f;
                } else {
                    sum_y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    sum_co_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    sum_cg_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    sum_sq_y_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    sum_sq_co_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    sum_sq_cg_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    count_u002e_sroa_u002e_0_u002e_0_ = 0f;
                    dy_u002e_sroa_u002e_0_u002e_0_ = _e93;
                    bounds_u002e_sroa_u002e_22_ = -3.4028234e38f;
                    bounds_u002e_sroa_u002e_18_ = -3.4028234e38f;
                    bounds_u002e_sroa_u002e_14_u002e_099_ = -3.4028234e38f;
                    bounds_u002e_sroa_u002e_10_u002e_098_ = 3.4028234e38f;
                    bounds_u002e_sroa_u002e_6_u002e_097_ = 3.4028234e38f;
                    bounds_u002e_sroa_u002e_0_u002e_096_ = 3.4028234e38f;
                    loop {
                        let _e151 = sum_y_u002e_sroa_u002e_0_u002e_0_;
                        let _e153 = sum_co_u002e_sroa_u002e_0_u002e_0_;
                        let _e155 = sum_cg_u002e_sroa_u002e_0_u002e_0_;
                        let _e157 = sum_sq_y_u002e_sroa_u002e_0_u002e_0_;
                        let _e159 = sum_sq_co_u002e_sroa_u002e_0_u002e_0_;
                        let _e161 = sum_sq_cg_u002e_sroa_u002e_0_u002e_0_;
                        let _e163 = count_u002e_sroa_u002e_0_u002e_0_;
                        let _e165 = dy_u002e_sroa_u002e_0_u002e_0_;
                        let _e167 = bounds_u002e_sroa_u002e_22_;
                        let _e169 = bounds_u002e_sroa_u002e_18_;
                        let _e171 = bounds_u002e_sroa_u002e_14_u002e_099_;
                        let _e173 = bounds_u002e_sroa_u002e_10_u002e_098_;
                        let _e175 = bounds_u002e_sroa_u002e_6_u002e_097_;
                        let _e177 = bounds_u002e_sroa_u002e_0_u002e_096_;
                        sum_y_u002e_sroa_u002e_0_u002e_1_ = _e151;
                        sum_co_u002e_sroa_u002e_0_u002e_1_ = _e153;
                        sum_cg_u002e_sroa_u002e_0_u002e_1_ = _e155;
                        sum_sq_y_u002e_sroa_u002e_0_u002e_1_ = _e157;
                        sum_sq_co_u002e_sroa_u002e_0_u002e_1_ = _e159;
                        sum_sq_cg_u002e_sroa_u002e_0_u002e_1_ = _e161;
                        count_u002e_sroa_u002e_0_u002e_1_ = _e163;
                        dx_u002e_sroa_u002e_0_u002e_0_ = _e93;
                        bounds_u002e_sroa_u002e_22_u002e_174_ = _e167;
                        bounds_u002e_sroa_u002e_18_u002e_173_ = _e169;
                        bounds_u002e_sroa_u002e_14_u002e_172_ = _e171;
                        bounds_u002e_sroa_u002e_10_u002e_171_ = _e173;
                        bounds_u002e_sroa_u002e_6_u002e_170_ = _e175;
                        bounds_u002e_sroa_u002e_0_u002e_169_ = _e177;
                        loop {
                            let _e197 = sum_y_u002e_sroa_u002e_0_u002e_1_;
                            let _e199 = sum_co_u002e_sroa_u002e_0_u002e_1_;
                            let _e201 = sum_cg_u002e_sroa_u002e_0_u002e_1_;
                            let _e203 = sum_sq_y_u002e_sroa_u002e_0_u002e_1_;
                            let _e205 = sum_sq_co_u002e_sroa_u002e_0_u002e_1_;
                            let _e207 = sum_sq_cg_u002e_sroa_u002e_0_u002e_1_;
                            let _e209 = count_u002e_sroa_u002e_0_u002e_1_;
                            let _e211 = dx_u002e_sroa_u002e_0_u002e_0_;
                            let _e213 = bounds_u002e_sroa_u002e_22_u002e_174_;
                            let _e215 = bounds_u002e_sroa_u002e_18_u002e_173_;
                            let _e217 = bounds_u002e_sroa_u002e_14_u002e_172_;
                            let _e219 = bounds_u002e_sroa_u002e_10_u002e_171_;
                            let _e221 = bounds_u002e_sroa_u002e_6_u002e_170_;
                            let _e223 = bounds_u002e_sroa_u002e_0_u002e_169_;
                            let _e238 = textureSampleLevel(tex_0_0_, sampler_0_1_, vec2<f32>(clamp((uv.x + (f32(bitcast<i32>(_e211)) / _e8)), 0f, 1f), clamp((uv.y + (f32(bitcast<i32>(_e165)) / _e11)), 0f, 1f)), 0f);
                            let _e247 = (_e238.y * 0.5f);
                            let _e250 = (_e238.z * 0.25f);
                            let _e251 = (((_e238.x * 0.25f) + _e247) + _e250);
                            let _e256 = ((_e238.x * 0.5f) - (_e238.z * 0.5f));
                            let _e260 = ((_e247 - (_e238.x * 0.25f)) - _e250);
                            let _e261 = min(_e223, _e251);
                            out_u002e_8_ = _e261;
                            let _e263 = min(_e221, _e256);
                            out_u002e_9_ = _e263;
                            let _e265 = min(_e219, _e260);
                            out_u002e_10_ = _e265;
                            let _e267 = max(_e217, _e251);
                            out_u002e_11_ = _e267;
                            let _e269 = max(_e215, _e256);
                            out_u002e_12_ = _e269;
                            let _e271 = max(_e213, _e260);
                            out_u002e_13_ = _e271;
                            let _e273 = (_e197 + _e251);
                            out_u002e_14_ = _e273;
                            let _e275 = (_e199 + _e256);
                            out_u002e_15_ = _e275;
                            let _e277 = (_e201 + _e260);
                            out_u002e_16_ = _e277;
                            let _e280 = (_e203 + (_e251 * _e251));
                            out_u002e_17_ = _e280;
                            let _e283 = (_e205 + (_e256 * _e256));
                            out_u002e_18_ = _e283;
                            let _e286 = (_e207 + (_e260 * _e260));
                            out_u002e_19_ = _e286;
                            let _e289 = (_e209 + 1f);
                            out_u002e_20_ = _e289;
                            let _e292 = (_e211 + 1u);
                            if (bitcast<i32>(_e292) > bitcast<i32>(_e91)) {
                                break;
                            } else {
                                sum_y_u002e_sroa_u002e_0_u002e_1_ = _e273;
                                sum_co_u002e_sroa_u002e_0_u002e_1_ = _e275;
                                sum_cg_u002e_sroa_u002e_0_u002e_1_ = _e277;
                                sum_sq_y_u002e_sroa_u002e_0_u002e_1_ = _e280;
                                sum_sq_co_u002e_sroa_u002e_0_u002e_1_ = _e283;
                                sum_sq_cg_u002e_sroa_u002e_0_u002e_1_ = _e286;
                                count_u002e_sroa_u002e_0_u002e_1_ = _e289;
                                dx_u002e_sroa_u002e_0_u002e_0_ = _e292;
                                bounds_u002e_sroa_u002e_22_u002e_174_ = _e271;
                                bounds_u002e_sroa_u002e_18_u002e_173_ = _e269;
                                bounds_u002e_sroa_u002e_14_u002e_172_ = _e267;
                                bounds_u002e_sroa_u002e_10_u002e_171_ = _e265;
                                bounds_u002e_sroa_u002e_6_u002e_170_ = _e263;
                                bounds_u002e_sroa_u002e_0_u002e_169_ = _e261;
                                continue;
                            }
                        }
                        let _e311 = out_u002e_14_;
                        let _e313 = out_u002e_15_;
                        let _e315 = out_u002e_16_;
                        let _e317 = out_u002e_17_;
                        let _e319 = out_u002e_18_;
                        let _e321 = out_u002e_19_;
                        let _e323 = out_u002e_20_;
                        let _e325 = out_u002e_13_;
                        let _e327 = out_u002e_12_;
                        let _e329 = out_u002e_11_;
                        let _e331 = out_u002e_10_;
                        let _e333 = out_u002e_9_;
                        let _e335 = out_u002e_8_;
                        let _e337 = (_e165 + 1u);
                        if (bitcast<i32>(_e337) > bitcast<i32>(_e91)) {
                            bounds_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e335;
                            bounds_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e333;
                            bounds_u002e_sroa_u002e_10_u002e_0_u002e_lcssa = _e331;
                            bounds_u002e_sroa_u002e_14_u002e_0_u002e_lcssa = _e329;
                            bounds_u002e_sroa_u002e_18_u002e_0_u002e_lcssa = _e327;
                            bounds_u002e_sroa_u002e_22_u002e_0_u002e_lcssa = _e325;
                            count_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e323;
                            sum_sq_cg_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e321;
                            sum_sq_co_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e319;
                            sum_sq_y_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e317;
                            sum_cg_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e315;
                            sum_co_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e313;
                            sum_y_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e311;
                            break;
                        } else {
                            sum_y_u002e_sroa_u002e_0_u002e_0_ = _e311;
                            sum_co_u002e_sroa_u002e_0_u002e_0_ = _e313;
                            sum_cg_u002e_sroa_u002e_0_u002e_0_ = _e315;
                            sum_sq_y_u002e_sroa_u002e_0_u002e_0_ = _e317;
                            sum_sq_co_u002e_sroa_u002e_0_u002e_0_ = _e319;
                            sum_sq_cg_u002e_sroa_u002e_0_u002e_0_ = _e321;
                            count_u002e_sroa_u002e_0_u002e_0_ = _e323;
                            dy_u002e_sroa_u002e_0_u002e_0_ = _e337;
                            bounds_u002e_sroa_u002e_22_ = _e325;
                            bounds_u002e_sroa_u002e_18_ = _e327;
                            bounds_u002e_sroa_u002e_14_u002e_099_ = _e329;
                            bounds_u002e_sroa_u002e_10_u002e_098_ = _e331;
                            bounds_u002e_sroa_u002e_6_u002e_097_ = _e333;
                            bounds_u002e_sroa_u002e_0_u002e_096_ = _e335;
                            continue;
                        }
                    }
                }
                let _e395 = bounds_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
                let _e397 = bounds_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
                let _e399 = bounds_u002e_sroa_u002e_10_u002e_0_u002e_lcssa;
                let _e401 = bounds_u002e_sroa_u002e_14_u002e_0_u002e_lcssa;
                let _e403 = bounds_u002e_sroa_u002e_18_u002e_0_u002e_lcssa;
                let _e405 = bounds_u002e_sroa_u002e_22_u002e_0_u002e_lcssa;
                let _e407 = count_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
                let _e409 = sum_sq_cg_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
                let _e411 = sum_sq_co_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
                let _e413 = sum_sq_y_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
                let _e415 = sum_cg_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
                let _e417 = sum_co_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
                let _e419 = sum_y_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
                let _e420 = (_e419 / _e407);
                let _e421 = (_e417 / _e407);
                let _e422 = (_e415 / _e407);
                let _e442 = (sqrt(max(((_e413 / _e407) - (_e420 * _e420)), 0f)) * 1.25f);
                let _e446 = (sqrt(max(((_e411 / _e407) - (_e421 * _e421)), 0f)) * 1.25f);
                let _e450 = (sqrt(max(((_e409 / _e407) - (_e422 * _e422)), 0f)) * 1.25f);
                let _e461 = uniform_struct_0_6_.f3_;
                if (_e461 > 0.5f) {
                    let _e468 = textureSampleLevel(tex_0_5_, sampler_0_1_, vec2<f32>(_e69, _e70), 0f);
                    if (abs((_e468.w - (f32(_e67.x) / 65534f))) < 0.002f) {
                        let _e483 = (_e468.y * 0.5f);
                        let _e486 = (_e468.z * 0.25f);
                        let _e488 = clamp((((_e468.x * 0.25f) + _e483) + _e486), max(_e395, (_e420 - _e442)), min(_e401, (_e420 + _e442)));
                        let _e494 = clamp(((_e468.x * 0.5f) - (_e468.z * 0.5f)), max(_e397, (_e421 - _e446)), min(_e403, (_e421 + _e446)));
                        let _e499 = clamp(((_e483 - (_e468.x * 0.25f)) - _e486), max(_e399, (_e422 - _e450)), min(_e405, (_e422 + _e450)));
                        let _e502 = uniform_struct_0_6_.f0_;
                        result_b_u002e_sroa_u002e_0_u002e_0_ = mix(_e19.z, ((_e488 - _e494) - _e499), _e502);
                        result_g_u002e_sroa_u002e_0_u002e_0_ = mix(_e19.y, (_e488 + _e499), _e502);
                        result_r_u002e_sroa_u002e_0_u002e_0_ = mix(_e19.x, ((_e488 + _e494) - _e499), _e502);
                    } else {
                        result_b_u002e_sroa_u002e_0_u002e_0_ = _e19.z;
                        result_g_u002e_sroa_u002e_0_u002e_0_ = _e19.y;
                        result_r_u002e_sroa_u002e_0_u002e_0_ = _e19.x;
                    }
                } else {
                    result_b_u002e_sroa_u002e_0_u002e_0_ = _e19.z;
                    result_g_u002e_sroa_u002e_0_u002e_0_ = _e19.y;
                    result_r_u002e_sroa_u002e_0_u002e_0_ = _e19.x;
                }
                let _e521 = result_b_u002e_sroa_u002e_0_u002e_0_;
                let _e523 = result_g_u002e_sroa_u002e_0_u002e_0_;
                let _e525 = result_r_u002e_sroa_u002e_0_u002e_0_;
                fragment_out.o0_ = vec4<f32>(_e525, _e523, _e521, 1f);
                fragment_out.o1_ = vec4<f32>(_e525, _e523, _e521, _e30);
            } else {
                fragment_out.o0_ = vec4<f32>(_e19.x, _e19.y, _e19.z, 1f);
                fragment_out.o1_ = vec4<f32>(_e19.x, _e19.y, _e19.z, _e30);
            }
        } else {
            fragment_out.o0_ = vec4<f32>(_e19.x, _e19.y, _e19.z, 1f);
            fragment_out.o1_ = vec4<f32>(_e19.x, _e19.y, _e19.z, _e30);
        }
    }
    let _e548 = fragment_out;
    return _e548;
}

@vertex
fn vs_main(@builtin(vertex_index) vertex_index: u32) -> VertexOut {
    var _10_u002e_sroa_u002e_0_u002e_2_: f32;
    var _11_u002e_sroa_u002e_0_u002e_0_: f32;
    var vertex_out: VertexOut;

    let _e6 = ((vertex_index & 2u) == 0u);
    if ((vertex_index & 1u) == 0u) {
        if _e6 {
            vertex_out.position = vec4<f32>(-1f, -1f, 0f, 1f);
            _11_u002e_sroa_u002e_0_u002e_0_ = 1f;
            _10_u002e_sroa_u002e_0_u002e_2_ = 0f;
        } else {
            vertex_out.position = vec4<f32>(-1f, 1f, 0f, 1f);
            _11_u002e_sroa_u002e_0_u002e_0_ = 0f;
            _10_u002e_sroa_u002e_0_u002e_2_ = 0f;
        }
    } else {
        if _e6 {
            vertex_out.position = vec4<f32>(1f, -1f, 0f, 1f);
            _11_u002e_sroa_u002e_0_u002e_0_ = 1f;
            _10_u002e_sroa_u002e_0_u002e_2_ = 1f;
        } else {
            vertex_out.position = vec4<f32>(1f, 1f, 0f, 1f);
            _11_u002e_sroa_u002e_0_u002e_0_ = 0f;
            _10_u002e_sroa_u002e_0_u002e_2_ = 1f;
        }
    }
    let _e54 = _11_u002e_sroa_u002e_0_u002e_0_;
    let _e56 = _10_u002e_sroa_u002e_0_u002e_2_;
    vertex_out.o0_ = vec2<f32>(_e56, _e54);
    let _e61 = vertex_out;
    return _e61;
}

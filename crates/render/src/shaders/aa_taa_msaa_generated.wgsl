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
    var bounds_u002e_sroa_u002e_0_u002e_097_: f32;
    var bounds_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var bounds_u002e_sroa_u002e_0_u002e_170_: f32;
    var bounds_u002e_sroa_u002e_10_u002e_099_: f32;
    var bounds_u002e_sroa_u002e_10_u002e_0_u002e_lcssa: f32;
    var bounds_u002e_sroa_u002e_10_u002e_172_: f32;
    var bounds_u002e_sroa_u002e_14_: f32;
    var bounds_u002e_sroa_u002e_14_u002e_0_u002e_lcssa: f32;
    var bounds_u002e_sroa_u002e_14_u002e_173_: f32;
    var bounds_u002e_sroa_u002e_18_: f32;
    var bounds_u002e_sroa_u002e_18_u002e_0_u002e_lcssa: f32;
    var bounds_u002e_sroa_u002e_18_u002e_174_: f32;
    var bounds_u002e_sroa_u002e_22_: f32;
    var bounds_u002e_sroa_u002e_22_u002e_0_u002e_lcssa: f32;
    var bounds_u002e_sroa_u002e_22_u002e_175_: f32;
    var bounds_u002e_sroa_u002e_6_u002e_098_: f32;
    var bounds_u002e_sroa_u002e_6_u002e_0_u002e_lcssa: f32;
    var bounds_u002e_sroa_u002e_6_u002e_171_: f32;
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
        let _e43 = uniform_struct_0_6_.f5_;
        fragment_out.o0_ = vec4<f32>(_e19.x, _e19.y, _e19.z, 1f);
        fragment_out.o1_ = vec4<f32>(_e19.x, _e19.y, _e19.z, select(1f, 0f, (_e43 > 0.5f)));
    } else {
        let _e61 = textureLoad(tex_0_3_, vec2<i32>(bitcast<i32>(_e13), bitcast<i32>(_e15)), 0i);
        let _e67 = textureLoad(tex_0_3_, vec2<i32>(bitcast<i32>(_e13), bitcast<i32>(_e15)), 0i);
        let _e74 = textureLoad(tex_0_4_, vec2<i32>(bitcast<i32>(_e13), bitcast<i32>(_e15)), 0i);
        let _e76 = (uv.x - _e61.x);
        let _e77 = (uv.y - _e67.y);
        if ((_e76 >= 0f) & (_e76 <= 1f)) {
            if ((_e74.x != 65535u) & ((_e77 >= 0f) & (_e77 <= 1f))) {
                let _e96 = uniform_struct_0_6_.f2_;
                let _e98 = bitcast<u32>(i32(_e96));
                let _e100 = (0u - _e98);
                if (bitcast<i32>(_e98) < bitcast<i32>(_e100)) {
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
                    dy_u002e_sroa_u002e_0_u002e_0_ = _e100;
                    bounds_u002e_sroa_u002e_22_ = -3.4028234e38f;
                    bounds_u002e_sroa_u002e_18_ = -3.4028234e38f;
                    bounds_u002e_sroa_u002e_14_ = -3.4028234e38f;
                    bounds_u002e_sroa_u002e_10_u002e_099_ = 3.4028234e38f;
                    bounds_u002e_sroa_u002e_6_u002e_098_ = 3.4028234e38f;
                    bounds_u002e_sroa_u002e_0_u002e_097_ = 3.4028234e38f;
                    loop {
                        let _e158 = sum_y_u002e_sroa_u002e_0_u002e_0_;
                        let _e160 = sum_co_u002e_sroa_u002e_0_u002e_0_;
                        let _e162 = sum_cg_u002e_sroa_u002e_0_u002e_0_;
                        let _e164 = sum_sq_y_u002e_sroa_u002e_0_u002e_0_;
                        let _e166 = sum_sq_co_u002e_sroa_u002e_0_u002e_0_;
                        let _e168 = sum_sq_cg_u002e_sroa_u002e_0_u002e_0_;
                        let _e170 = count_u002e_sroa_u002e_0_u002e_0_;
                        let _e172 = dy_u002e_sroa_u002e_0_u002e_0_;
                        let _e174 = bounds_u002e_sroa_u002e_22_;
                        let _e176 = bounds_u002e_sroa_u002e_18_;
                        let _e178 = bounds_u002e_sroa_u002e_14_;
                        let _e180 = bounds_u002e_sroa_u002e_10_u002e_099_;
                        let _e182 = bounds_u002e_sroa_u002e_6_u002e_098_;
                        let _e184 = bounds_u002e_sroa_u002e_0_u002e_097_;
                        sum_y_u002e_sroa_u002e_0_u002e_1_ = _e158;
                        sum_co_u002e_sroa_u002e_0_u002e_1_ = _e160;
                        sum_cg_u002e_sroa_u002e_0_u002e_1_ = _e162;
                        sum_sq_y_u002e_sroa_u002e_0_u002e_1_ = _e164;
                        sum_sq_co_u002e_sroa_u002e_0_u002e_1_ = _e166;
                        sum_sq_cg_u002e_sroa_u002e_0_u002e_1_ = _e168;
                        count_u002e_sroa_u002e_0_u002e_1_ = _e170;
                        dx_u002e_sroa_u002e_0_u002e_0_ = _e100;
                        bounds_u002e_sroa_u002e_22_u002e_175_ = _e174;
                        bounds_u002e_sroa_u002e_18_u002e_174_ = _e176;
                        bounds_u002e_sroa_u002e_14_u002e_173_ = _e178;
                        bounds_u002e_sroa_u002e_10_u002e_172_ = _e180;
                        bounds_u002e_sroa_u002e_6_u002e_171_ = _e182;
                        bounds_u002e_sroa_u002e_0_u002e_170_ = _e184;
                        loop {
                            let _e204 = sum_y_u002e_sroa_u002e_0_u002e_1_;
                            let _e206 = sum_co_u002e_sroa_u002e_0_u002e_1_;
                            let _e208 = sum_cg_u002e_sroa_u002e_0_u002e_1_;
                            let _e210 = sum_sq_y_u002e_sroa_u002e_0_u002e_1_;
                            let _e212 = sum_sq_co_u002e_sroa_u002e_0_u002e_1_;
                            let _e214 = sum_sq_cg_u002e_sroa_u002e_0_u002e_1_;
                            let _e216 = count_u002e_sroa_u002e_0_u002e_1_;
                            let _e218 = dx_u002e_sroa_u002e_0_u002e_0_;
                            let _e220 = bounds_u002e_sroa_u002e_22_u002e_175_;
                            let _e222 = bounds_u002e_sroa_u002e_18_u002e_174_;
                            let _e224 = bounds_u002e_sroa_u002e_14_u002e_173_;
                            let _e226 = bounds_u002e_sroa_u002e_10_u002e_172_;
                            let _e228 = bounds_u002e_sroa_u002e_6_u002e_171_;
                            let _e230 = bounds_u002e_sroa_u002e_0_u002e_170_;
                            let _e245 = textureSampleLevel(tex_0_0_, sampler_0_1_, vec2<f32>(clamp((uv.x + (f32(bitcast<i32>(_e218)) / _e8)), 0f, 1f), clamp((uv.y + (f32(bitcast<i32>(_e172)) / _e11)), 0f, 1f)), 0f);
                            let _e254 = (_e245.y * 0.5f);
                            let _e257 = (_e245.z * 0.25f);
                            let _e258 = (((_e245.x * 0.25f) + _e254) + _e257);
                            let _e263 = ((_e245.x * 0.5f) - (_e245.z * 0.5f));
                            let _e267 = ((_e254 - (_e245.x * 0.25f)) - _e257);
                            let _e268 = min(_e230, _e258);
                            out_u002e_8_ = _e268;
                            let _e270 = min(_e228, _e263);
                            out_u002e_9_ = _e270;
                            let _e272 = min(_e226, _e267);
                            out_u002e_10_ = _e272;
                            let _e274 = max(_e224, _e258);
                            out_u002e_11_ = _e274;
                            let _e276 = max(_e222, _e263);
                            out_u002e_12_ = _e276;
                            let _e278 = max(_e220, _e267);
                            out_u002e_13_ = _e278;
                            let _e280 = (_e204 + _e258);
                            out_u002e_14_ = _e280;
                            let _e282 = (_e206 + _e263);
                            out_u002e_15_ = _e282;
                            let _e284 = (_e208 + _e267);
                            out_u002e_16_ = _e284;
                            let _e287 = (_e210 + (_e258 * _e258));
                            out_u002e_17_ = _e287;
                            let _e290 = (_e212 + (_e263 * _e263));
                            out_u002e_18_ = _e290;
                            let _e293 = (_e214 + (_e267 * _e267));
                            out_u002e_19_ = _e293;
                            let _e296 = (_e216 + 1f);
                            out_u002e_20_ = _e296;
                            let _e299 = (_e218 + 1u);
                            if (bitcast<i32>(_e299) > bitcast<i32>(_e98)) {
                                break;
                            } else {
                                sum_y_u002e_sroa_u002e_0_u002e_1_ = _e280;
                                sum_co_u002e_sroa_u002e_0_u002e_1_ = _e282;
                                sum_cg_u002e_sroa_u002e_0_u002e_1_ = _e284;
                                sum_sq_y_u002e_sroa_u002e_0_u002e_1_ = _e287;
                                sum_sq_co_u002e_sroa_u002e_0_u002e_1_ = _e290;
                                sum_sq_cg_u002e_sroa_u002e_0_u002e_1_ = _e293;
                                count_u002e_sroa_u002e_0_u002e_1_ = _e296;
                                dx_u002e_sroa_u002e_0_u002e_0_ = _e299;
                                bounds_u002e_sroa_u002e_22_u002e_175_ = _e278;
                                bounds_u002e_sroa_u002e_18_u002e_174_ = _e276;
                                bounds_u002e_sroa_u002e_14_u002e_173_ = _e274;
                                bounds_u002e_sroa_u002e_10_u002e_172_ = _e272;
                                bounds_u002e_sroa_u002e_6_u002e_171_ = _e270;
                                bounds_u002e_sroa_u002e_0_u002e_170_ = _e268;
                                continue;
                            }
                        }
                        let _e318 = out_u002e_14_;
                        let _e320 = out_u002e_15_;
                        let _e322 = out_u002e_16_;
                        let _e324 = out_u002e_17_;
                        let _e326 = out_u002e_18_;
                        let _e328 = out_u002e_19_;
                        let _e330 = out_u002e_20_;
                        let _e332 = out_u002e_13_;
                        let _e334 = out_u002e_12_;
                        let _e336 = out_u002e_11_;
                        let _e338 = out_u002e_10_;
                        let _e340 = out_u002e_9_;
                        let _e342 = out_u002e_8_;
                        let _e344 = (_e172 + 1u);
                        if (bitcast<i32>(_e344) > bitcast<i32>(_e98)) {
                            bounds_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e342;
                            bounds_u002e_sroa_u002e_6_u002e_0_u002e_lcssa = _e340;
                            bounds_u002e_sroa_u002e_10_u002e_0_u002e_lcssa = _e338;
                            bounds_u002e_sroa_u002e_14_u002e_0_u002e_lcssa = _e336;
                            bounds_u002e_sroa_u002e_18_u002e_0_u002e_lcssa = _e334;
                            bounds_u002e_sroa_u002e_22_u002e_0_u002e_lcssa = _e332;
                            count_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e330;
                            sum_sq_cg_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e328;
                            sum_sq_co_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e326;
                            sum_sq_y_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e324;
                            sum_cg_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e322;
                            sum_co_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e320;
                            sum_y_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e318;
                            break;
                        } else {
                            sum_y_u002e_sroa_u002e_0_u002e_0_ = _e318;
                            sum_co_u002e_sroa_u002e_0_u002e_0_ = _e320;
                            sum_cg_u002e_sroa_u002e_0_u002e_0_ = _e322;
                            sum_sq_y_u002e_sroa_u002e_0_u002e_0_ = _e324;
                            sum_sq_co_u002e_sroa_u002e_0_u002e_0_ = _e326;
                            sum_sq_cg_u002e_sroa_u002e_0_u002e_0_ = _e328;
                            count_u002e_sroa_u002e_0_u002e_0_ = _e330;
                            dy_u002e_sroa_u002e_0_u002e_0_ = _e344;
                            bounds_u002e_sroa_u002e_22_ = _e332;
                            bounds_u002e_sroa_u002e_18_ = _e334;
                            bounds_u002e_sroa_u002e_14_ = _e336;
                            bounds_u002e_sroa_u002e_10_u002e_099_ = _e338;
                            bounds_u002e_sroa_u002e_6_u002e_098_ = _e340;
                            bounds_u002e_sroa_u002e_0_u002e_097_ = _e342;
                            continue;
                        }
                    }
                }
                let _e402 = bounds_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
                let _e404 = bounds_u002e_sroa_u002e_6_u002e_0_u002e_lcssa;
                let _e406 = bounds_u002e_sroa_u002e_10_u002e_0_u002e_lcssa;
                let _e408 = bounds_u002e_sroa_u002e_14_u002e_0_u002e_lcssa;
                let _e410 = bounds_u002e_sroa_u002e_18_u002e_0_u002e_lcssa;
                let _e412 = bounds_u002e_sroa_u002e_22_u002e_0_u002e_lcssa;
                let _e414 = count_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
                let _e416 = sum_sq_cg_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
                let _e418 = sum_sq_co_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
                let _e420 = sum_sq_y_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
                let _e422 = sum_cg_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
                let _e424 = sum_co_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
                let _e426 = sum_y_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
                let _e427 = (_e426 / _e414);
                let _e428 = (_e424 / _e414);
                let _e429 = (_e422 / _e414);
                let _e449 = (sqrt(max(((_e420 / _e414) - (_e427 * _e427)), 0f)) * 1.25f);
                let _e453 = (sqrt(max(((_e418 / _e414) - (_e428 * _e428)), 0f)) * 1.25f);
                let _e457 = (sqrt(max(((_e416 / _e414) - (_e429 * _e429)), 0f)) * 1.25f);
                let _e468 = uniform_struct_0_6_.f3_;
                if (_e468 > 0.5f) {
                    let _e475 = textureSampleLevel(tex_0_5_, sampler_0_1_, vec2<f32>(_e76, _e77), 0f);
                    if (abs((_e475.w - (f32(_e74.x) / 65534f))) < 0.002f) {
                        let _e490 = (_e475.y * 0.5f);
                        let _e493 = (_e475.z * 0.25f);
                        let _e495 = clamp((((_e475.x * 0.25f) + _e490) + _e493), max(_e402, (_e427 - _e449)), min(_e408, (_e427 + _e449)));
                        let _e501 = clamp(((_e475.x * 0.5f) - (_e475.z * 0.5f)), max(_e404, (_e428 - _e453)), min(_e410, (_e428 + _e453)));
                        let _e506 = clamp(((_e490 - (_e475.x * 0.25f)) - _e493), max(_e406, (_e429 - _e457)), min(_e412, (_e429 + _e457)));
                        let _e509 = uniform_struct_0_6_.f0_;
                        result_b_u002e_sroa_u002e_0_u002e_0_ = mix(_e19.z, ((_e495 - _e501) - _e506), _e509);
                        result_g_u002e_sroa_u002e_0_u002e_0_ = mix(_e19.y, (_e495 + _e506), _e509);
                        result_r_u002e_sroa_u002e_0_u002e_0_ = mix(_e19.x, ((_e495 + _e501) - _e506), _e509);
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
                let _e528 = result_b_u002e_sroa_u002e_0_u002e_0_;
                let _e530 = result_g_u002e_sroa_u002e_0_u002e_0_;
                let _e532 = result_r_u002e_sroa_u002e_0_u002e_0_;
                fragment_out.o0_ = vec4<f32>(_e532, _e530, _e528, 1f);
                fragment_out.o1_ = vec4<f32>(_e532, _e530, _e528, _e30);
            } else {
                fragment_out.o0_ = vec4<f32>(_e19.x, _e19.y, _e19.z, 1f);
                fragment_out.o1_ = vec4<f32>(_e19.x, _e19.y, _e19.z, _e30);
            }
        } else {
            fragment_out.o0_ = vec4<f32>(_e19.x, _e19.y, _e19.z, 1f);
            fragment_out.o1_ = vec4<f32>(_e19.x, _e19.y, _e19.z, _e30);
        }
    }
    let _e555 = fragment_out;
    return _e555;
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

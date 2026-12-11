struct FragmentOut {
    @location(0) o0_: vec4<f32>,
    @location(4) o4_: vec4<f32>,
}

struct UniformStruct0_ {
    f0_: vec4<f32>,
    f1_: vec4<f32>,
    f2_: vec4<f32>,
    f3_: vec4<f32>,
    f4_: vec4<f32>,
    f5_: vec4<f32>,
    f6_: vec4<f32>,
    f7_: vec4<f32>,
    f8_: vec4<f32>,
    f9_: vec4<f32>,
    f10_: vec4<f32>,
    f11_: vec4<f32>,
    f12_: vec4<f32>,
}

struct VertexOut {
    @builtin(position) position: vec4<f32>,
    @location(0) o0_: vec2<f32>,
    @location(1) @interpolate(flat) o1_: u32,
}

@group(0) @binding(0)
var tex_0_0_: texture_depth_multisampled_2d;
@group(0) @binding(1)
var<uniform> uniform_struct_0_1_: UniformStruct0_;
@group(0) @binding(2)
var<storage> storage_0_2_: array<f32>;

@fragment
fn fs_main(@builtin(position) position: vec4<f32>, @builtin(sample_index) sample_index: u32, @location(0) uv: vec2<f32>, @location(1) @interpolate(flat) in1_: u32) -> FragmentOut {
    var depth_left_u002e_sroa_u002e_0_u002e_0_: f32;
    var depth_up_u002e_sroa_u002e_0_u002e_0_: f32;
    var fragment_out: FragmentOut;
    var inverse_u002e_sroa_u002e_0_u002e_0_: f32;
    var inverse_u002e_sroa_u002e_0_u002e_0_1: f32;
    var inverse_u002e_sroa_u002e_0_u002e_0_2: f32;
    var left_x_u002e_sroa_u002e_0_u002e_2_: u32;
    var up_y_u002e_sroa_u002e_0_u002e_2_: u32;

    let _e7 = textureDimensions(tex_0_0_);
    let _e10 = f32(_e7.x);
    let _e12 = u32((uv.x * _e10));
    let _e13 = f32(_e7.y);
    let _e15 = u32((uv.y * _e13));
    let _e19 = textureLoad(tex_0_0_, vec2<i32>(bitcast<i32>(_e12), bitcast<i32>(_e15)), sample_index);
    let _e24 = select(0f, 1f, (_e19 < 1f));
    let _e28 = ((uv.x * 2f) + -1f);
    let _e32 = (1f - (uv.y * 2f));
    let _e36 = uniform_struct_0_1_.f4_.w;
    let _e41 = uniform_struct_0_1_.f5_.w;
    let _e47 = uniform_struct_0_1_.f6_.w;
    let _e53 = uniform_struct_0_1_.f7_.w;
    let _e56 = max((_e53 + (((_e28 * _e36) + (_e32 * _e41)) + (_e19 * _e47))), 0.000001f);
    let _e60 = uniform_struct_0_1_.f4_.x;
    let _e65 = uniform_struct_0_1_.f5_.x;
    let _e71 = uniform_struct_0_1_.f6_.x;
    let _e77 = uniform_struct_0_1_.f7_.x;
    let _e79 = ((_e77 + (((_e28 * _e60) + (_e32 * _e65)) + (_e19 * _e71))) / _e56);
    let _e83 = uniform_struct_0_1_.f4_.y;
    let _e88 = uniform_struct_0_1_.f5_.y;
    let _e94 = uniform_struct_0_1_.f6_.y;
    let _e100 = uniform_struct_0_1_.f7_.y;
    let _e102 = ((_e100 + (((_e28 * _e83) + (_e32 * _e88)) + (_e19 * _e94))) / _e56);
    let _e106 = uniform_struct_0_1_.f4_.z;
    let _e111 = uniform_struct_0_1_.f5_.z;
    let _e117 = uniform_struct_0_1_.f6_.z;
    let _e123 = uniform_struct_0_1_.f7_.z;
    let _e125 = ((_e123 + (((_e28 * _e106) + (_e32 * _e111)) + (_e19 * _e117))) / _e56);
    let _e127 = (in1_ * 24u);
    let _e130 = storage_0_2_[_e127];
    let _e135 = storage_0_2_[(_e127 | 1u)];
    let _e140 = storage_0_2_[(_e127 | 2u)];
    let _e145 = storage_0_2_[(_e127 | 4u)];
    let _e150 = storage_0_2_[(_e127 | 5u)];
    let _e155 = storage_0_2_[(_e127 | 6u)];
    let _e160 = storage_0_2_[(_e127 + 8u)];
    let _e165 = storage_0_2_[(_e127 + 9u)];
    let _e170 = storage_0_2_[(_e127 + 10u)];
    let _e175 = storage_0_2_[(_e127 + 12u)];
    let _e180 = storage_0_2_[(_e127 + 13u)];
    let _e185 = storage_0_2_[(_e127 + 14u)];
    let _e208 = max(max(abs(((((_e79 * _e130) + (_e102 * _e145)) + (_e125 * _e160)) + _e175)), abs(((((_e79 * _e135) + (_e102 * _e150)) + (_e125 * _e165)) + _e180))), abs(((((_e79 * _e140) + (_e102 * _e155)) + (_e125 * _e170)) + _e185)));
    let _e214 = select(1f, 0f, !((_e208 <= 1f)));
    if ((_e24 * _e214) == 0f) {
        discard;
    } else {
        let _e218 = f32(_e12);
        let _e223 = u32(max((_e218 + -1f), 0f));
        let _e229 = u32(min((_e218 + 1f), (_e10 + -1f)));
        let _e234 = textureLoad(tex_0_0_, vec2<i32>(bitcast<i32>(_e223), bitcast<i32>(_e15)), sample_index);
        let _e238 = textureLoad(tex_0_0_, vec2<i32>(bitcast<i32>(_e229), bitcast<i32>(_e15)), sample_index);
        let _e245 = (abs((_e234 - _e19)) < abs((_e238 - _e19)));
        if (_e234 < 1f) {
            if (_e238 < 1f) {
                depth_left_u002e_sroa_u002e_0_u002e_0_ = select(_e238, _e234, _e245);
                left_x_u002e_sroa_u002e_0_u002e_2_ = select(_e229, _e223, _e245);
            } else {
                depth_left_u002e_sroa_u002e_0_u002e_0_ = _e234;
                left_x_u002e_sroa_u002e_0_u002e_2_ = _e223;
            }
        } else {
            depth_left_u002e_sroa_u002e_0_u002e_0_ = _e238;
            left_x_u002e_sroa_u002e_0_u002e_2_ = _e229;
        }
        let _e257 = depth_left_u002e_sroa_u002e_0_u002e_0_;
        let _e259 = left_x_u002e_sroa_u002e_0_u002e_2_;
        let _e264 = select(0f, 1f, (_e257 < 1f));
        let _e265 = f32(_e15);
        let _e270 = u32(max((_e265 + -1f), 0f));
        let _e276 = u32(min((_e265 + 1f), (_e13 + -1f)));
        let _e281 = textureLoad(tex_0_0_, vec2<i32>(bitcast<i32>(_e12), bitcast<i32>(_e270)), sample_index);
        let _e285 = textureLoad(tex_0_0_, vec2<i32>(bitcast<i32>(_e12), bitcast<i32>(_e276)), sample_index);
        let _e292 = (abs((_e281 - _e19)) < abs((_e285 - _e19)));
        if (_e281 < 1f) {
            if (_e285 < 1f) {
                depth_up_u002e_sroa_u002e_0_u002e_0_ = select(_e285, _e281, _e292);
                up_y_u002e_sroa_u002e_0_u002e_2_ = select(_e276, _e270, _e292);
            } else {
                depth_up_u002e_sroa_u002e_0_u002e_0_ = _e281;
                up_y_u002e_sroa_u002e_0_u002e_2_ = _e270;
            }
        } else {
            depth_up_u002e_sroa_u002e_0_u002e_0_ = _e285;
            up_y_u002e_sroa_u002e_0_u002e_2_ = _e276;
        }
        let _e304 = depth_up_u002e_sroa_u002e_0_u002e_0_;
        let _e306 = up_y_u002e_sroa_u002e_0_u002e_2_;
        let _e311 = select(0f, 1f, (_e304 < 1f));
        let _e319 = ((((f32(_e259) + 0.5f) / _e10) * 2f) + -1f);
        let _e323 = uniform_struct_0_1_.f4_.w;
        let _e328 = uniform_struct_0_1_.f5_.w;
        let _e334 = uniform_struct_0_1_.f6_.w;
        let _e340 = uniform_struct_0_1_.f7_.w;
        let _e343 = max((_e340 + (((_e319 * _e323) + (_e32 * _e328)) + (_e257 * _e334))), 0.000001f);
        let _e347 = uniform_struct_0_1_.f4_.x;
        let _e352 = uniform_struct_0_1_.f5_.x;
        let _e358 = uniform_struct_0_1_.f6_.x;
        let _e364 = uniform_struct_0_1_.f7_.x;
        let _e370 = uniform_struct_0_1_.f4_.y;
        let _e375 = uniform_struct_0_1_.f5_.y;
        let _e381 = uniform_struct_0_1_.f6_.y;
        let _e387 = uniform_struct_0_1_.f7_.y;
        let _e393 = uniform_struct_0_1_.f4_.z;
        let _e398 = uniform_struct_0_1_.f5_.z;
        let _e404 = uniform_struct_0_1_.f6_.z;
        let _e410 = uniform_struct_0_1_.f7_.z;
        let _e420 = (1f - (((f32(_e306) + 0.5f) / _e13) * 2f));
        let _e424 = uniform_struct_0_1_.f4_.w;
        let _e429 = uniform_struct_0_1_.f5_.w;
        let _e435 = uniform_struct_0_1_.f6_.w;
        let _e441 = uniform_struct_0_1_.f7_.w;
        let _e444 = max((_e441 + (((_e28 * _e424) + (_e420 * _e429)) + (_e304 * _e435))), 0.000001f);
        let _e448 = uniform_struct_0_1_.f4_.x;
        let _e453 = uniform_struct_0_1_.f5_.x;
        let _e459 = uniform_struct_0_1_.f6_.x;
        let _e465 = uniform_struct_0_1_.f7_.x;
        let _e471 = uniform_struct_0_1_.f4_.y;
        let _e476 = uniform_struct_0_1_.f5_.y;
        let _e482 = uniform_struct_0_1_.f6_.y;
        let _e488 = uniform_struct_0_1_.f7_.y;
        let _e494 = uniform_struct_0_1_.f4_.z;
        let _e499 = uniform_struct_0_1_.f5_.z;
        let _e505 = uniform_struct_0_1_.f6_.z;
        let _e511 = uniform_struct_0_1_.f7_.z;
        let _e515 = (_e264 * (((_e364 + (((_e319 * _e347) + (_e32 * _e352)) + (_e257 * _e358))) / _e343) - _e79));
        let _e517 = (_e264 * (((_e387 + (((_e319 * _e370) + (_e32 * _e375)) + (_e257 * _e381))) / _e343) - _e102));
        let _e519 = (_e264 * (((_e410 + (((_e319 * _e393) + (_e32 * _e398)) + (_e257 * _e404))) / _e343) - _e125));
        let _e521 = (_e311 * (((_e465 + (((_e28 * _e448) + (_e420 * _e453)) + (_e304 * _e459))) / _e444) - _e79));
        let _e523 = (_e311 * (((_e488 + (((_e28 * _e471) + (_e420 * _e476)) + (_e304 * _e482))) / _e444) - _e102));
        let _e525 = (_e311 * (((_e511 + (((_e28 * _e494) + (_e420 * _e499)) + (_e304 * _e505))) / _e444) - _e125));
        let _e542 = (((cross(vec3<f32>(_e515, _e517, _e519), vec3<f32>(_e521, _e523, _e525)).x * cross(vec3<f32>(_e515, _e517, _e519), vec3<f32>(_e521, _e523, _e525)).x) + (cross(vec3<f32>(_e515, _e517, _e519), vec3<f32>(_e521, _e523, _e525)).y * cross(vec3<f32>(_e515, _e517, _e519), vec3<f32>(_e521, _e523, _e525)).y)) + (cross(vec3<f32>(_e515, _e517, _e519), vec3<f32>(_e521, _e523, _e525)).z * cross(vec3<f32>(_e515, _e517, _e519), vec3<f32>(_e521, _e523, _e525)).z));
        let _e544 = (_e542 > 0.000000000000000000000000000001f);
        if _e544 {
            inverse_u002e_sroa_u002e_0_u002e_0_ = (1f / sqrt(_e542));
        } else {
            inverse_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
        let _e552 = inverse_u002e_sroa_u002e_0_u002e_0_;
        if _e544 {
            inverse_u002e_sroa_u002e_0_u002e_0_1 = (1f / sqrt(_e542));
        } else {
            inverse_u002e_sroa_u002e_0_u002e_0_1 = 0f;
        }
        let _e561 = inverse_u002e_sroa_u002e_0_u002e_0_1;
        if _e544 {
            inverse_u002e_sroa_u002e_0_u002e_0_2 = (1f / sqrt(_e542));
        } else {
            inverse_u002e_sroa_u002e_0_u002e_0_2 = 0f;
        }
        let _e570 = inverse_u002e_sroa_u002e_0_u002e_0_2;
        let _e591 = storage_0_2_[(_e127 + 22u)];
        let _e608 = storage_0_2_[(_e127 + 19u)];
        let _e612 = (_e24 * ((_e214 * (smoothstep(0f, 0.15f, (1f - _e208)) * _e608)) * select(1f, 0f, !(((abs(((((cross(vec3<f32>(_e515, _e517, _e519), vec3<f32>(_e521, _e523, _e525)).x * _e552) * normalize(vec3<f32>(_e140, _e155, _e170)).x) + ((cross(vec3<f32>(_e515, _e517, _e519), vec3<f32>(_e521, _e523, _e525)).y * _e561) * normalize(vec3<f32>(_e140, _e155, _e170)).y)) + ((cross(vec3<f32>(_e515, _e517, _e519), vec3<f32>(_e521, _e523, _e525)).z * _e570) * normalize(vec3<f32>(_e140, _e155, _e170)).z))) + 0.0001f) >= _e591)))));
        if (_e612 == 0f) {
            discard;
        } else {
            let _e621 = storage_0_2_[(_e127 + 16u)];
            let _e626 = storage_0_2_[(_e127 + 17u)];
            let _e631 = storage_0_2_[(_e127 + 18u)];
            let _e634 = storage_0_2_[(_e127 + 20u)];
            let _e639 = storage_0_2_[(_e127 + 21u)];
            fragment_out.o0_ = vec4<f32>(_e621, _e626, _e631, _e612);
            fragment_out.o4_ = vec4<f32>(_e634, _e639, 0f, _e612);
        }
    }
    let _e648 = fragment_out;
    return _e648;
}

@vertex
fn vs_main(@builtin(vertex_index) vertex_index: u32, @builtin(instance_index) instance_index: u32) -> VertexOut {
    var _10_u002e_sroa_u002e_0_u002e_2_: f32;
    var _11_u002e_sroa_u002e_0_u002e_0_: f32;
    var vertex_out: VertexOut;

    let _e7 = ((vertex_index & 2u) == 0u);
    if ((vertex_index & 1u) == 0u) {
        if _e7 {
            vertex_out.position = vec4<f32>(-1f, -1f, 0f, 1f);
            _11_u002e_sroa_u002e_0_u002e_0_ = 1f;
            _10_u002e_sroa_u002e_0_u002e_2_ = 0f;
        } else {
            vertex_out.position = vec4<f32>(-1f, 1f, 0f, 1f);
            _11_u002e_sroa_u002e_0_u002e_0_ = 0f;
            _10_u002e_sroa_u002e_0_u002e_2_ = 0f;
        }
    } else {
        if _e7 {
            vertex_out.position = vec4<f32>(1f, -1f, 0f, 1f);
            _11_u002e_sroa_u002e_0_u002e_0_ = 1f;
            _10_u002e_sroa_u002e_0_u002e_2_ = 1f;
        } else {
            vertex_out.position = vec4<f32>(1f, 1f, 0f, 1f);
            _11_u002e_sroa_u002e_0_u002e_0_ = 0f;
            _10_u002e_sroa_u002e_0_u002e_2_ = 1f;
        }
    }
    let _e55 = _11_u002e_sroa_u002e_0_u002e_0_;
    let _e57 = _10_u002e_sroa_u002e_0_u002e_2_;
    vertex_out.o0_ = vec2<f32>(_e57, _e55);
    vertex_out.o1_ = instance_index;
    let _e64 = vertex_out;
    return _e64;
}

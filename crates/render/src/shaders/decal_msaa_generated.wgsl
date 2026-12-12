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
    let _e13 = (_e10 + -1f);
    let _e15 = u32(min((uv.x * _e10), _e13));
    let _e16 = f32(_e7.y);
    let _e19 = (_e16 + -1f);
    let _e21 = u32(min((uv.y * _e16), _e19));
    let _e25 = textureLoad(tex_0_0_, vec2<i32>(bitcast<i32>(_e15), bitcast<i32>(_e21)), sample_index);
    let _e30 = select(0f, 1f, (_e25 < 1f));
    let _e34 = ((uv.x * 2f) + -1f);
    let _e38 = (1f - (uv.y * 2f));
    let _e42 = uniform_struct_0_1_.f4_.w;
    let _e47 = uniform_struct_0_1_.f5_.w;
    let _e53 = uniform_struct_0_1_.f6_.w;
    let _e59 = uniform_struct_0_1_.f7_.w;
    let _e62 = max((_e59 + (((_e34 * _e42) + (_e38 * _e47)) + (_e25 * _e53))), 0.000001f);
    let _e66 = uniform_struct_0_1_.f4_.x;
    let _e71 = uniform_struct_0_1_.f5_.x;
    let _e77 = uniform_struct_0_1_.f6_.x;
    let _e83 = uniform_struct_0_1_.f7_.x;
    let _e85 = ((_e83 + (((_e34 * _e66) + (_e38 * _e71)) + (_e25 * _e77))) / _e62);
    let _e89 = uniform_struct_0_1_.f4_.y;
    let _e94 = uniform_struct_0_1_.f5_.y;
    let _e100 = uniform_struct_0_1_.f6_.y;
    let _e106 = uniform_struct_0_1_.f7_.y;
    let _e108 = ((_e106 + (((_e34 * _e89) + (_e38 * _e94)) + (_e25 * _e100))) / _e62);
    let _e112 = uniform_struct_0_1_.f4_.z;
    let _e117 = uniform_struct_0_1_.f5_.z;
    let _e123 = uniform_struct_0_1_.f6_.z;
    let _e129 = uniform_struct_0_1_.f7_.z;
    let _e131 = ((_e129 + (((_e34 * _e112) + (_e38 * _e117)) + (_e25 * _e123))) / _e62);
    let _e133 = (in1_ * 24u);
    let _e136 = storage_0_2_[_e133];
    let _e141 = storage_0_2_[(_e133 | 1u)];
    let _e146 = storage_0_2_[(_e133 | 2u)];
    let _e151 = storage_0_2_[(_e133 | 4u)];
    let _e156 = storage_0_2_[(_e133 | 5u)];
    let _e161 = storage_0_2_[(_e133 | 6u)];
    let _e166 = storage_0_2_[(_e133 + 8u)];
    let _e171 = storage_0_2_[(_e133 + 9u)];
    let _e176 = storage_0_2_[(_e133 + 10u)];
    let _e181 = storage_0_2_[(_e133 + 12u)];
    let _e186 = storage_0_2_[(_e133 + 13u)];
    let _e191 = storage_0_2_[(_e133 + 14u)];
    let _e214 = max(max(abs(((((_e85 * _e136) + (_e108 * _e151)) + (_e131 * _e166)) + _e181)), abs(((((_e85 * _e141) + (_e108 * _e156)) + (_e131 * _e171)) + _e186))), abs(((((_e85 * _e146) + (_e108 * _e161)) + (_e131 * _e176)) + _e191)));
    let _e220 = select(1f, 0f, !((_e214 <= 1f)));
    if ((_e30 * _e220) == 0f) {
        discard;
    } else {
        let _e224 = f32(_e15);
        let _e229 = u32(max((_e224 + -1f), 0f));
        let _e233 = u32(min((_e224 + 1f), _e13));
        let _e238 = textureLoad(tex_0_0_, vec2<i32>(bitcast<i32>(_e229), bitcast<i32>(_e21)), sample_index);
        let _e242 = textureLoad(tex_0_0_, vec2<i32>(bitcast<i32>(_e233), bitcast<i32>(_e21)), sample_index);
        let _e249 = (abs((_e238 - _e25)) < abs((_e242 - _e25)));
        if (_e238 < 1f) {
            if (_e242 < 1f) {
                depth_left_u002e_sroa_u002e_0_u002e_0_ = select(_e242, _e238, _e249);
                left_x_u002e_sroa_u002e_0_u002e_2_ = select(_e233, _e229, _e249);
            } else {
                depth_left_u002e_sroa_u002e_0_u002e_0_ = _e238;
                left_x_u002e_sroa_u002e_0_u002e_2_ = _e229;
            }
        } else {
            depth_left_u002e_sroa_u002e_0_u002e_0_ = _e242;
            left_x_u002e_sroa_u002e_0_u002e_2_ = _e233;
        }
        let _e261 = depth_left_u002e_sroa_u002e_0_u002e_0_;
        let _e263 = left_x_u002e_sroa_u002e_0_u002e_2_;
        let _e268 = select(0f, 1f, (_e261 < 1f));
        let _e269 = f32(_e21);
        let _e274 = u32(max((_e269 + -1f), 0f));
        let _e278 = u32(min((_e269 + 1f), _e19));
        let _e283 = textureLoad(tex_0_0_, vec2<i32>(bitcast<i32>(_e15), bitcast<i32>(_e274)), sample_index);
        let _e287 = textureLoad(tex_0_0_, vec2<i32>(bitcast<i32>(_e15), bitcast<i32>(_e278)), sample_index);
        let _e294 = (abs((_e283 - _e25)) < abs((_e287 - _e25)));
        if (_e283 < 1f) {
            if (_e287 < 1f) {
                depth_up_u002e_sroa_u002e_0_u002e_0_ = select(_e287, _e283, _e294);
                up_y_u002e_sroa_u002e_0_u002e_2_ = select(_e278, _e274, _e294);
            } else {
                depth_up_u002e_sroa_u002e_0_u002e_0_ = _e283;
                up_y_u002e_sroa_u002e_0_u002e_2_ = _e274;
            }
        } else {
            depth_up_u002e_sroa_u002e_0_u002e_0_ = _e287;
            up_y_u002e_sroa_u002e_0_u002e_2_ = _e278;
        }
        let _e306 = depth_up_u002e_sroa_u002e_0_u002e_0_;
        let _e308 = up_y_u002e_sroa_u002e_0_u002e_2_;
        let _e313 = select(0f, 1f, (_e306 < 1f));
        let _e321 = ((((f32(_e263) + 0.5f) / _e10) * 2f) + -1f);
        let _e325 = uniform_struct_0_1_.f4_.w;
        let _e330 = uniform_struct_0_1_.f5_.w;
        let _e336 = uniform_struct_0_1_.f6_.w;
        let _e342 = uniform_struct_0_1_.f7_.w;
        let _e345 = max((_e342 + (((_e321 * _e325) + (_e38 * _e330)) + (_e261 * _e336))), 0.000001f);
        let _e349 = uniform_struct_0_1_.f4_.x;
        let _e354 = uniform_struct_0_1_.f5_.x;
        let _e360 = uniform_struct_0_1_.f6_.x;
        let _e366 = uniform_struct_0_1_.f7_.x;
        let _e372 = uniform_struct_0_1_.f4_.y;
        let _e377 = uniform_struct_0_1_.f5_.y;
        let _e383 = uniform_struct_0_1_.f6_.y;
        let _e389 = uniform_struct_0_1_.f7_.y;
        let _e395 = uniform_struct_0_1_.f4_.z;
        let _e400 = uniform_struct_0_1_.f5_.z;
        let _e406 = uniform_struct_0_1_.f6_.z;
        let _e412 = uniform_struct_0_1_.f7_.z;
        let _e422 = (1f - (((f32(_e308) + 0.5f) / _e16) * 2f));
        let _e426 = uniform_struct_0_1_.f4_.w;
        let _e431 = uniform_struct_0_1_.f5_.w;
        let _e437 = uniform_struct_0_1_.f6_.w;
        let _e443 = uniform_struct_0_1_.f7_.w;
        let _e446 = max((_e443 + (((_e34 * _e426) + (_e422 * _e431)) + (_e306 * _e437))), 0.000001f);
        let _e450 = uniform_struct_0_1_.f4_.x;
        let _e455 = uniform_struct_0_1_.f5_.x;
        let _e461 = uniform_struct_0_1_.f6_.x;
        let _e467 = uniform_struct_0_1_.f7_.x;
        let _e473 = uniform_struct_0_1_.f4_.y;
        let _e478 = uniform_struct_0_1_.f5_.y;
        let _e484 = uniform_struct_0_1_.f6_.y;
        let _e490 = uniform_struct_0_1_.f7_.y;
        let _e496 = uniform_struct_0_1_.f4_.z;
        let _e501 = uniform_struct_0_1_.f5_.z;
        let _e507 = uniform_struct_0_1_.f6_.z;
        let _e513 = uniform_struct_0_1_.f7_.z;
        let _e517 = (_e268 * (((_e366 + (((_e321 * _e349) + (_e38 * _e354)) + (_e261 * _e360))) / _e345) - _e85));
        let _e519 = (_e268 * (((_e389 + (((_e321 * _e372) + (_e38 * _e377)) + (_e261 * _e383))) / _e345) - _e108));
        let _e521 = (_e268 * (((_e412 + (((_e321 * _e395) + (_e38 * _e400)) + (_e261 * _e406))) / _e345) - _e131));
        let _e523 = (_e313 * (((_e467 + (((_e34 * _e450) + (_e422 * _e455)) + (_e306 * _e461))) / _e446) - _e85));
        let _e525 = (_e313 * (((_e490 + (((_e34 * _e473) + (_e422 * _e478)) + (_e306 * _e484))) / _e446) - _e108));
        let _e527 = (_e313 * (((_e513 + (((_e34 * _e496) + (_e422 * _e501)) + (_e306 * _e507))) / _e446) - _e131));
        let _e544 = (((cross(vec3<f32>(_e517, _e519, _e521), vec3<f32>(_e523, _e525, _e527)).x * cross(vec3<f32>(_e517, _e519, _e521), vec3<f32>(_e523, _e525, _e527)).x) + (cross(vec3<f32>(_e517, _e519, _e521), vec3<f32>(_e523, _e525, _e527)).y * cross(vec3<f32>(_e517, _e519, _e521), vec3<f32>(_e523, _e525, _e527)).y)) + (cross(vec3<f32>(_e517, _e519, _e521), vec3<f32>(_e523, _e525, _e527)).z * cross(vec3<f32>(_e517, _e519, _e521), vec3<f32>(_e523, _e525, _e527)).z));
        let _e546 = (_e544 > 0.000000000000000000000000000001f);
        if _e546 {
            inverse_u002e_sroa_u002e_0_u002e_0_ = (1f / sqrt(_e544));
        } else {
            inverse_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
        let _e554 = inverse_u002e_sroa_u002e_0_u002e_0_;
        if _e546 {
            inverse_u002e_sroa_u002e_0_u002e_0_1 = (1f / sqrt(_e544));
        } else {
            inverse_u002e_sroa_u002e_0_u002e_0_1 = 0f;
        }
        let _e563 = inverse_u002e_sroa_u002e_0_u002e_0_1;
        if _e546 {
            inverse_u002e_sroa_u002e_0_u002e_0_2 = (1f / sqrt(_e544));
        } else {
            inverse_u002e_sroa_u002e_0_u002e_0_2 = 0f;
        }
        let _e572 = inverse_u002e_sroa_u002e_0_u002e_0_2;
        let _e593 = storage_0_2_[(_e133 + 22u)];
        let _e610 = storage_0_2_[(_e133 + 19u)];
        let _e614 = (_e30 * ((_e220 * (smoothstep(0f, 0.15f, (1f - _e214)) * _e610)) * select(1f, 0f, !(((abs(((((cross(vec3<f32>(_e517, _e519, _e521), vec3<f32>(_e523, _e525, _e527)).x * _e554) * normalize(vec3<f32>(_e146, _e161, _e176)).x) + ((cross(vec3<f32>(_e517, _e519, _e521), vec3<f32>(_e523, _e525, _e527)).y * _e563) * normalize(vec3<f32>(_e146, _e161, _e176)).y)) + ((cross(vec3<f32>(_e517, _e519, _e521), vec3<f32>(_e523, _e525, _e527)).z * _e572) * normalize(vec3<f32>(_e146, _e161, _e176)).z))) + 0.0001f) >= _e593)))));
        if (_e614 == 0f) {
            discard;
        } else {
            let _e623 = storage_0_2_[(_e133 + 16u)];
            let _e628 = storage_0_2_[(_e133 + 17u)];
            let _e633 = storage_0_2_[(_e133 + 18u)];
            let _e636 = storage_0_2_[(_e133 + 20u)];
            let _e641 = storage_0_2_[(_e133 + 21u)];
            fragment_out.o0_ = vec4<f32>(_e623, _e628, _e633, _e614);
            fragment_out.o4_ = vec4<f32>(_e636, _e641, 0f, _e614);
        }
    }
    let _e650 = fragment_out;
    return _e650;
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

struct FragmentOut {
    @location(0) o0_: vec4<f32>,
    @location(1) o1_: vec4<f32>,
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
var tex_0_0_: texture_depth_2d;
@group(0) @binding(1)
var<uniform> uniform_struct_0_1_: UniformStruct0_;
@group(0) @binding(2)
var<storage> storage_0_2_: array<f32>;
@group(0) @binding(3)
var tex_0_3_: texture_2d<f32>;
@group(0) @binding(6)
var sampler_0_6_: sampler;
@group(0) @binding(5)
var tex_0_5_: texture_2d<f32>;
@group(0) @binding(4)
var tex_0_4_: texture_2d<f32>;

@fragment
fn fs_main(@builtin(position) position: vec4<f32>, @location(0) uv: vec2<f32>, @location(1) @interpolate(flat) in1_: u32) -> FragmentOut {
    var depth_left_u002e_sroa_u002e_0_u002e_0_: f32;
    var depth_up_u002e_sroa_u002e_0_u002e_0_: f32;
    var fragment_out: FragmentOut;
    var inverse_u002e_sroa_u002e_0_u002e_0_: f32;
    var inverse_u002e_sroa_u002e_0_u002e_0_1: f32;
    var inverse_u002e_sroa_u002e_0_u002e_0_2: f32;
    var left_x_u002e_sroa_u002e_0_u002e_2_: u32;
    var t_inverse_u002e_sroa_u002e_0_u002e_0_: f32;
    var up_y_u002e_sroa_u002e_0_u002e_2_: u32;

    let _e7 = textureDimensions(tex_0_0_);
    let _e10 = f32(_e7.x);
    let _e13 = (_e10 + -1f);
    let _e15 = u32(min((uv.x * _e10), _e13));
    let _e16 = f32(_e7.y);
    let _e19 = (_e16 + -1f);
    let _e21 = u32(min((uv.y * _e16), _e19));
    let _e26 = textureLoad(tex_0_0_, vec2<i32>(bitcast<i32>(_e15), bitcast<i32>(_e21)), 0i);
    let _e31 = select(0f, 1f, (_e26 < 1f));
    let _e32 = f32(_e15);
    let _e36 = f32(_e21);
    let _e43 = ((((_e32 + 0.5f) / _e10) * 2f) + -1f);
    let _e47 = (1f - (((_e36 + 0.5f) / _e16) * 2f));
    let _e51 = uniform_struct_0_1_.f4_.w;
    let _e56 = uniform_struct_0_1_.f5_.w;
    let _e62 = uniform_struct_0_1_.f6_.w;
    let _e68 = uniform_struct_0_1_.f7_.w;
    let _e71 = max((_e68 + ((_e26 * _e62) + ((_e51 * _e43) + (_e56 * _e47)))), 0.000001f);
    let _e75 = uniform_struct_0_1_.f4_.x;
    let _e80 = uniform_struct_0_1_.f5_.x;
    let _e86 = uniform_struct_0_1_.f6_.x;
    let _e92 = uniform_struct_0_1_.f7_.x;
    let _e94 = ((_e92 + ((_e26 * _e86) + ((_e75 * _e43) + (_e80 * _e47)))) / _e71);
    let _e98 = uniform_struct_0_1_.f4_.y;
    let _e103 = uniform_struct_0_1_.f5_.y;
    let _e109 = uniform_struct_0_1_.f6_.y;
    let _e115 = uniform_struct_0_1_.f7_.y;
    let _e117 = ((_e115 + (((_e43 * _e98) + (_e47 * _e103)) + (_e26 * _e109))) / _e71);
    let _e121 = uniform_struct_0_1_.f4_.z;
    let _e126 = uniform_struct_0_1_.f5_.z;
    let _e132 = uniform_struct_0_1_.f6_.z;
    let _e138 = uniform_struct_0_1_.f7_.z;
    let _e140 = ((_e138 + (((_e43 * _e121) + (_e47 * _e126)) + (_e26 * _e132))) / _e71);
    let _e142 = (in1_ * 24u);
    let _e145 = storage_0_2_[_e142];
    let _e150 = storage_0_2_[(_e142 | 1u)];
    let _e155 = storage_0_2_[(_e142 | 2u)];
    let _e160 = storage_0_2_[(_e142 | 4u)];
    let _e165 = storage_0_2_[(_e142 | 5u)];
    let _e170 = storage_0_2_[(_e142 | 6u)];
    let _e175 = storage_0_2_[(_e142 + 8u)];
    let _e180 = storage_0_2_[(_e142 + 9u)];
    let _e185 = storage_0_2_[(_e142 + 10u)];
    let _e190 = storage_0_2_[(_e142 + 12u)];
    let _e195 = storage_0_2_[(_e142 + 13u)];
    let _e200 = storage_0_2_[(_e142 + 14u)];
    let _e206 = ((((_e94 * _e145) + (_e117 * _e160)) + (_e140 * _e175)) + _e190);
    let _e212 = ((((_e94 * _e150) + (_e117 * _e165)) + (_e140 * _e180)) + _e195);
    let _e223 = max(max(abs(_e206), abs(_e212)), abs(((((_e94 * _e155) + (_e117 * _e170)) + (_e140 * _e185)) + _e200)));
    let _e229 = select(1f, 0f, !((_e223 <= 1f)));
    if ((_e31 * _e229) == 0f) {
        discard;
    } else {
        let _e237 = u32(max((_e32 + -1f), 0f));
        let _e241 = u32(min((_e32 + 1f), _e13));
        let _e247 = textureLoad(tex_0_0_, vec2<i32>(bitcast<i32>(_e237), bitcast<i32>(_e21)), 0i);
        let _e252 = textureLoad(tex_0_0_, vec2<i32>(bitcast<i32>(_e241), bitcast<i32>(_e21)), 0i);
        let _e259 = (abs((_e247 - _e26)) < abs((_e252 - _e26)));
        if (_e247 < 1f) {
            if (_e252 < 1f) {
                depth_left_u002e_sroa_u002e_0_u002e_0_ = select(_e252, _e247, _e259);
                left_x_u002e_sroa_u002e_0_u002e_2_ = select(_e241, _e237, _e259);
            } else {
                depth_left_u002e_sroa_u002e_0_u002e_0_ = _e247;
                left_x_u002e_sroa_u002e_0_u002e_2_ = _e237;
            }
        } else {
            depth_left_u002e_sroa_u002e_0_u002e_0_ = _e252;
            left_x_u002e_sroa_u002e_0_u002e_2_ = _e241;
        }
        let _e271 = depth_left_u002e_sroa_u002e_0_u002e_0_;
        let _e273 = left_x_u002e_sroa_u002e_0_u002e_2_;
        let _e278 = select(0f, 1f, (_e271 < 1f));
        let _e283 = u32(max((_e36 + -1f), 0f));
        let _e287 = u32(min((_e36 + 1f), _e19));
        let _e293 = textureLoad(tex_0_0_, vec2<i32>(bitcast<i32>(_e15), bitcast<i32>(_e283)), 0i);
        let _e298 = textureLoad(tex_0_0_, vec2<i32>(bitcast<i32>(_e15), bitcast<i32>(_e287)), 0i);
        let _e305 = (abs((_e293 - _e26)) < abs((_e298 - _e26)));
        if (_e293 < 1f) {
            if (_e298 < 1f) {
                depth_up_u002e_sroa_u002e_0_u002e_0_ = select(_e298, _e293, _e305);
                up_y_u002e_sroa_u002e_0_u002e_2_ = select(_e287, _e283, _e305);
            } else {
                depth_up_u002e_sroa_u002e_0_u002e_0_ = _e293;
                up_y_u002e_sroa_u002e_0_u002e_2_ = _e283;
            }
        } else {
            depth_up_u002e_sroa_u002e_0_u002e_0_ = _e298;
            up_y_u002e_sroa_u002e_0_u002e_2_ = _e287;
        }
        let _e317 = depth_up_u002e_sroa_u002e_0_u002e_0_;
        let _e319 = up_y_u002e_sroa_u002e_0_u002e_2_;
        let _e324 = select(0f, 1f, (_e317 < 1f));
        let _e332 = ((((f32(_e273) + 0.5f) / _e10) * 2f) + -1f);
        let _e336 = (1f - (uv.y * 2f));
        let _e340 = uniform_struct_0_1_.f4_.w;
        let _e345 = uniform_struct_0_1_.f5_.w;
        let _e351 = uniform_struct_0_1_.f6_.w;
        let _e357 = uniform_struct_0_1_.f7_.w;
        let _e360 = max((_e357 + (((_e332 * _e340) + (_e336 * _e345)) + (_e271 * _e351))), 0.000001f);
        let _e364 = uniform_struct_0_1_.f4_.x;
        let _e369 = uniform_struct_0_1_.f5_.x;
        let _e375 = uniform_struct_0_1_.f6_.x;
        let _e381 = uniform_struct_0_1_.f7_.x;
        let _e387 = uniform_struct_0_1_.f4_.y;
        let _e392 = uniform_struct_0_1_.f5_.y;
        let _e398 = uniform_struct_0_1_.f6_.y;
        let _e404 = uniform_struct_0_1_.f7_.y;
        let _e410 = uniform_struct_0_1_.f4_.z;
        let _e415 = uniform_struct_0_1_.f5_.z;
        let _e421 = uniform_struct_0_1_.f6_.z;
        let _e427 = uniform_struct_0_1_.f7_.z;
        let _e437 = ((uv.x * 2f) + -1f);
        let _e441 = (1f - (((f32(_e319) + 0.5f) / _e16) * 2f));
        let _e445 = uniform_struct_0_1_.f4_.w;
        let _e450 = uniform_struct_0_1_.f5_.w;
        let _e456 = uniform_struct_0_1_.f6_.w;
        let _e462 = uniform_struct_0_1_.f7_.w;
        let _e465 = max((_e462 + (((_e437 * _e445) + (_e441 * _e450)) + (_e317 * _e456))), 0.000001f);
        let _e469 = uniform_struct_0_1_.f4_.x;
        let _e474 = uniform_struct_0_1_.f5_.x;
        let _e480 = uniform_struct_0_1_.f6_.x;
        let _e486 = uniform_struct_0_1_.f7_.x;
        let _e492 = uniform_struct_0_1_.f4_.y;
        let _e497 = uniform_struct_0_1_.f5_.y;
        let _e503 = uniform_struct_0_1_.f6_.y;
        let _e509 = uniform_struct_0_1_.f7_.y;
        let _e515 = uniform_struct_0_1_.f4_.z;
        let _e520 = uniform_struct_0_1_.f5_.z;
        let _e526 = uniform_struct_0_1_.f6_.z;
        let _e532 = uniform_struct_0_1_.f7_.z;
        let _e536 = (_e278 * (((_e381 + (((_e332 * _e364) + (_e336 * _e369)) + (_e271 * _e375))) / _e360) - _e94));
        let _e538 = (_e278 * (((_e404 + (((_e332 * _e387) + (_e336 * _e392)) + (_e271 * _e398))) / _e360) - _e117));
        let _e540 = (_e278 * (((_e427 + (((_e332 * _e410) + (_e336 * _e415)) + (_e271 * _e421))) / _e360) - _e140));
        let _e542 = (_e324 * (((_e486 + (((_e437 * _e469) + (_e441 * _e474)) + (_e317 * _e480))) / _e465) - _e94));
        let _e544 = (_e324 * (((_e509 + (((_e437 * _e492) + (_e441 * _e497)) + (_e317 * _e503))) / _e465) - _e117));
        let _e546 = (_e324 * (((_e532 + (((_e437 * _e515) + (_e441 * _e520)) + (_e317 * _e526))) / _e465) - _e140));
        let _e563 = (((cross(vec3<f32>(_e536, _e538, _e540), vec3<f32>(_e542, _e544, _e546)).x * cross(vec3<f32>(_e536, _e538, _e540), vec3<f32>(_e542, _e544, _e546)).x) + (cross(vec3<f32>(_e536, _e538, _e540), vec3<f32>(_e542, _e544, _e546)).y * cross(vec3<f32>(_e536, _e538, _e540), vec3<f32>(_e542, _e544, _e546)).y)) + (cross(vec3<f32>(_e536, _e538, _e540), vec3<f32>(_e542, _e544, _e546)).z * cross(vec3<f32>(_e536, _e538, _e540), vec3<f32>(_e542, _e544, _e546)).z));
        let _e565 = (_e563 > 0.000000000000000000000000000001f);
        if _e565 {
            inverse_u002e_sroa_u002e_0_u002e_0_ = (1f / sqrt(_e563));
        } else {
            inverse_u002e_sroa_u002e_0_u002e_0_ = 0f;
        }
        let _e573 = inverse_u002e_sroa_u002e_0_u002e_0_;
        let _e574 = (cross(vec3<f32>(_e536, _e538, _e540), vec3<f32>(_e542, _e544, _e546)).x * _e573);
        if _e565 {
            inverse_u002e_sroa_u002e_0_u002e_0_1 = (1f / sqrt(_e563));
        } else {
            inverse_u002e_sroa_u002e_0_u002e_0_1 = 0f;
        }
        let _e582 = inverse_u002e_sroa_u002e_0_u002e_0_1;
        let _e583 = (cross(vec3<f32>(_e536, _e538, _e540), vec3<f32>(_e542, _e544, _e546)).y * _e582);
        if _e565 {
            inverse_u002e_sroa_u002e_0_u002e_0_2 = (1f / sqrt(_e563));
        } else {
            inverse_u002e_sroa_u002e_0_u002e_0_2 = 0f;
        }
        let _e591 = inverse_u002e_sroa_u002e_0_u002e_0_2;
        let _e592 = (cross(vec3<f32>(_e536, _e538, _e540), vec3<f32>(_e542, _e544, _e546)).z * _e591);
        let _e614 = storage_0_2_[(_e142 + 22u)];
        let _e631 = ((_e206 * 0.5f) + 0.5f);
        let _e635 = (0.5f - (_e212 * 0.5f));
        let _e640 = textureSampleLevel(tex_0_3_, sampler_0_6_, vec2<f32>(_e631, _e635), 0f);
        let _e648 = storage_0_2_[(_e142 + 19u)];
        let _e653 = (_e31 * ((_e229 * (smoothstep(0f, 0.15f, (1f - _e223)) * (_e640.w * _e648))) * select(1f, 0f, (_e565 & !(((abs((((_e574 * normalize(vec3<f32>(_e155, _e170, _e185)).x) + (_e583 * normalize(vec3<f32>(_e155, _e170, _e185)).y)) + (_e592 * normalize(vec3<f32>(_e155, _e170, _e185)).z))) + 0.0001f) >= _e614))))));
        let _e657 = select(_e653, 0f, (_e653 < 0f));
        let _e661 = select(_e657, 1f, (_e657 > 1f));
        if (_e661 == 0f) {
            discard;
        } else {
            let _e677 = (((_e574 * normalize(vec3<f32>(_e145, _e160, _e175)).x) + (_e583 * normalize(vec3<f32>(_e145, _e160, _e175)).y)) + (_e592 * normalize(vec3<f32>(_e145, _e160, _e175)).z));
            let _e679 = (normalize(vec3<f32>(_e145, _e160, _e175)).x - (_e574 * _e677));
            let _e681 = (normalize(vec3<f32>(_e145, _e160, _e175)).y - (_e583 * _e677));
            let _e683 = (normalize(vec3<f32>(_e145, _e160, _e175)).z - (_e592 * _e677));
            let _e688 = ((_e683 * _e683) + ((_e679 * _e679) + (_e681 * _e681)));
            if (_e688 > 0.000000000000000000000000000001f) {
                t_inverse_u002e_sroa_u002e_0_u002e_0_ = (1f / sqrt(_e688));
            } else {
                t_inverse_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
            let _e698 = t_inverse_u002e_sroa_u002e_0_u002e_0_;
            let _e699 = (_e679 * _e698);
            let _e700 = (_e681 * _e698);
            let _e701 = (_e683 * _e698);
            let _e714 = vec2<f32>(_e631, _e635);
            let _e718 = textureSampleLevel(tex_0_5_, sampler_0_6_, _e714, 0f);
            let _e726 = storage_0_2_[(_e142 + 23u)];
            let _e731 = (((_e718.x * 2f) + -1f) * _e726);
            let _e736 = (_e726 * ((_e718.y * 2f) + -1f));
            let _e744 = sqrt(max(((1f - (_e731 * _e731)) - (_e736 * _e736)), 0f));
            let _e749 = ((_e574 * _e744) + ((_e699 * _e731) + (cross(vec3<f32>(_e574, _e583, _e592), vec3<f32>(_e699, _e700, _e701)).x * _e736)));
            let _e754 = ((_e583 * _e744) + ((_e700 * _e731) + (cross(vec3<f32>(_e574, _e583, _e592), vec3<f32>(_e699, _e700, _e701)).y * _e736)));
            let _e759 = ((_e592 * _e744) + ((_e701 * _e731) + (cross(vec3<f32>(_e574, _e583, _e592), vec3<f32>(_e699, _e700, _e701)).z * _e736)));
            let _e764 = ((abs(_e749) + abs(_e754)) + abs(_e759));
            let _e765 = (_e749 / _e764);
            let _e766 = (_e754 / _e764);
            let _e776 = (_e759 < 0f);
            let _e778 = (1f - abs(_e765));
            let _e782 = (1f - abs(_e766));
            let _e789 = textureSampleLevel(tex_0_3_, sampler_0_6_, _e714, 0f);
            let _e797 = textureSampleLevel(tex_0_4_, sampler_0_6_, _e714, 0f);
            let _e803 = storage_0_2_[(_e142 + 16u)];
            let _e809 = storage_0_2_[(_e142 + 17u)];
            let _e815 = storage_0_2_[(_e142 + 18u)];
            let _e819 = storage_0_2_[(_e142 + 20u)];
            let _e820 = (_e797.y * _e819);
            let _e824 = select(_e820, 0f, (_e820 < 0f));
            let _e833 = storage_0_2_[(_e142 + 21u)];
            let _e834 = (_e797.z * _e833);
            let _e838 = select(_e834, 0f, (_e834 < 0f));
            fragment_out.o0_ = vec4<f32>((_e789.x * _e803), (_e789.y * _e809), (_e789.z * _e815), _e661);
            fragment_out.o4_ = vec4<f32>(select(_e824, 1f, (_e824 > 1f)), select(_e838, 1f, (_e838 > 1f)), 0f, _e661);
            fragment_out.o1_ = vec4<f32>(select(_e765, select(_e782, -(_e782), !((_e765 >= 0f))), _e776), select(_e766, select(_e778, -(_e778), !((_e766 >= 0f))), _e776), 0f, select(0f, _e661, (_e726 > 0f)));
        }
    }
    let _e859 = fragment_out;
    return _e859;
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

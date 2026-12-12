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
var tex_0_0_: texture_depth_multisampled_2d;
@group(0) @binding(1)
var<uniform> uniform_struct_0_1_: UniformStruct0_;
@group(0) @binding(2)
var<storage> storage_0_2_: array<f32>;
@group(0) @binding(7)
var tex_0_7_: texture_multisampled_2d<u32>;
@group(0) @binding(3)
var tex_0_3_: texture_2d<f32>;
@group(0) @binding(6)
var sampler_0_6_: sampler;
@group(0) @binding(5)
var tex_0_5_: texture_2d<f32>;
@group(0) @binding(4)
var tex_0_4_: texture_2d<f32>;

@fragment
fn fs_main(@builtin(position) position: vec4<f32>, @builtin(sample_index) sample_index: u32, @location(0) uv: vec2<f32>, @location(1) @interpolate(flat) in1_: u32) -> FragmentOut {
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
    let _e25 = textureLoad(tex_0_0_, vec2<i32>(bitcast<i32>(_e15), bitcast<i32>(_e21)), sample_index);
    let _e30 = select(0f, 1f, (_e25 < 1f));
    let _e31 = f32(_e15);
    let _e35 = f32(_e21);
    let _e42 = ((((_e31 + 0.5f) / _e10) * 2f) + -1f);
    let _e46 = (1f - (((_e35 + 0.5f) / _e16) * 2f));
    let _e50 = uniform_struct_0_1_.f4_.w;
    let _e55 = uniform_struct_0_1_.f5_.w;
    let _e61 = uniform_struct_0_1_.f6_.w;
    let _e67 = uniform_struct_0_1_.f7_.w;
    let _e70 = max((_e67 + ((_e25 * _e61) + ((_e50 * _e42) + (_e55 * _e46)))), 0.000001f);
    let _e74 = uniform_struct_0_1_.f4_.x;
    let _e79 = uniform_struct_0_1_.f5_.x;
    let _e85 = uniform_struct_0_1_.f6_.x;
    let _e91 = uniform_struct_0_1_.f7_.x;
    let _e93 = ((_e91 + ((_e25 * _e85) + ((_e74 * _e42) + (_e79 * _e46)))) / _e70);
    let _e97 = uniform_struct_0_1_.f4_.y;
    let _e102 = uniform_struct_0_1_.f5_.y;
    let _e108 = uniform_struct_0_1_.f6_.y;
    let _e114 = uniform_struct_0_1_.f7_.y;
    let _e116 = ((_e114 + (((_e42 * _e97) + (_e46 * _e102)) + (_e25 * _e108))) / _e70);
    let _e120 = uniform_struct_0_1_.f4_.z;
    let _e125 = uniform_struct_0_1_.f5_.z;
    let _e131 = uniform_struct_0_1_.f6_.z;
    let _e137 = uniform_struct_0_1_.f7_.z;
    let _e139 = ((_e137 + (((_e42 * _e120) + (_e46 * _e125)) + (_e25 * _e131))) / _e70);
    let _e141 = (in1_ * 28u);
    let _e144 = storage_0_2_[_e141];
    let _e149 = storage_0_2_[(_e141 | 1u)];
    let _e154 = storage_0_2_[(_e141 | 2u)];
    let _e159 = storage_0_2_[(_e141 + 4u)];
    let _e164 = storage_0_2_[(_e141 + 5u)];
    let _e169 = storage_0_2_[(_e141 + 6u)];
    let _e174 = storage_0_2_[(_e141 + 8u)];
    let _e179 = storage_0_2_[(_e141 + 9u)];
    let _e184 = storage_0_2_[(_e141 + 10u)];
    let _e189 = storage_0_2_[(_e141 + 12u)];
    let _e194 = storage_0_2_[(_e141 + 13u)];
    let _e199 = storage_0_2_[(_e141 + 14u)];
    let _e205 = ((((_e93 * _e144) + (_e116 * _e159)) + (_e139 * _e174)) + _e189);
    let _e211 = ((((_e93 * _e149) + (_e116 * _e164)) + (_e139 * _e179)) + _e194);
    let _e222 = max(max(abs(_e205), abs(_e211)), abs(((((_e93 * _e154) + (_e116 * _e169)) + (_e139 * _e184)) + _e199)));
    let _e228 = select(1f, 0f, !((_e222 <= 1f)));
    if ((_e30 * _e228) == 0f) {
        discard;
    } else {
        let _e236 = textureLoad(tex_0_7_, vec2<i32>(bitcast<i32>(_e15), bitcast<i32>(_e21)), sample_index);
        let _e244 = storage_0_2_[(_e141 + 24u)];
        if (((1u << ((_e236.x >> 12u) & 31u)) & u32(_e244)) == 0u) {
            discard;
        } else {
            let _e257 = u32(max((_e31 + -1f), 0f));
            let _e261 = u32(min((_e31 + 1f), _e13));
            let _e266 = textureLoad(tex_0_0_, vec2<i32>(bitcast<i32>(_e257), bitcast<i32>(_e21)), sample_index);
            let _e270 = textureLoad(tex_0_0_, vec2<i32>(bitcast<i32>(_e261), bitcast<i32>(_e21)), sample_index);
            let _e277 = (abs((_e266 - _e25)) < abs((_e270 - _e25)));
            if (_e266 < 1f) {
                if (_e270 < 1f) {
                    depth_left_u002e_sroa_u002e_0_u002e_0_ = select(_e270, _e266, _e277);
                    left_x_u002e_sroa_u002e_0_u002e_2_ = select(_e261, _e257, _e277);
                } else {
                    depth_left_u002e_sroa_u002e_0_u002e_0_ = _e266;
                    left_x_u002e_sroa_u002e_0_u002e_2_ = _e257;
                }
            } else {
                depth_left_u002e_sroa_u002e_0_u002e_0_ = _e270;
                left_x_u002e_sroa_u002e_0_u002e_2_ = _e261;
            }
            let _e289 = depth_left_u002e_sroa_u002e_0_u002e_0_;
            let _e291 = left_x_u002e_sroa_u002e_0_u002e_2_;
            let _e296 = select(0f, 1f, (_e289 < 1f));
            let _e301 = u32(max((_e35 + -1f), 0f));
            let _e305 = u32(min((_e35 + 1f), _e19));
            let _e310 = textureLoad(tex_0_0_, vec2<i32>(bitcast<i32>(_e15), bitcast<i32>(_e301)), sample_index);
            let _e314 = textureLoad(tex_0_0_, vec2<i32>(bitcast<i32>(_e15), bitcast<i32>(_e305)), sample_index);
            let _e321 = (abs((_e310 - _e25)) < abs((_e314 - _e25)));
            if (_e310 < 1f) {
                if (_e314 < 1f) {
                    depth_up_u002e_sroa_u002e_0_u002e_0_ = select(_e314, _e310, _e321);
                    up_y_u002e_sroa_u002e_0_u002e_2_ = select(_e305, _e301, _e321);
                } else {
                    depth_up_u002e_sroa_u002e_0_u002e_0_ = _e310;
                    up_y_u002e_sroa_u002e_0_u002e_2_ = _e301;
                }
            } else {
                depth_up_u002e_sroa_u002e_0_u002e_0_ = _e314;
                up_y_u002e_sroa_u002e_0_u002e_2_ = _e305;
            }
            let _e333 = depth_up_u002e_sroa_u002e_0_u002e_0_;
            let _e335 = up_y_u002e_sroa_u002e_0_u002e_2_;
            let _e340 = select(0f, 1f, (_e333 < 1f));
            let _e348 = ((((f32(_e291) + 0.5f) / _e10) * 2f) + -1f);
            let _e352 = (1f - (uv.y * 2f));
            let _e356 = uniform_struct_0_1_.f4_.w;
            let _e361 = uniform_struct_0_1_.f5_.w;
            let _e367 = uniform_struct_0_1_.f6_.w;
            let _e373 = uniform_struct_0_1_.f7_.w;
            let _e376 = max((_e373 + (((_e348 * _e356) + (_e352 * _e361)) + (_e289 * _e367))), 0.000001f);
            let _e380 = uniform_struct_0_1_.f4_.x;
            let _e385 = uniform_struct_0_1_.f5_.x;
            let _e391 = uniform_struct_0_1_.f6_.x;
            let _e397 = uniform_struct_0_1_.f7_.x;
            let _e403 = uniform_struct_0_1_.f4_.y;
            let _e408 = uniform_struct_0_1_.f5_.y;
            let _e414 = uniform_struct_0_1_.f6_.y;
            let _e420 = uniform_struct_0_1_.f7_.y;
            let _e426 = uniform_struct_0_1_.f4_.z;
            let _e431 = uniform_struct_0_1_.f5_.z;
            let _e437 = uniform_struct_0_1_.f6_.z;
            let _e443 = uniform_struct_0_1_.f7_.z;
            let _e453 = ((uv.x * 2f) + -1f);
            let _e457 = (1f - (((f32(_e335) + 0.5f) / _e16) * 2f));
            let _e461 = uniform_struct_0_1_.f4_.w;
            let _e466 = uniform_struct_0_1_.f5_.w;
            let _e472 = uniform_struct_0_1_.f6_.w;
            let _e478 = uniform_struct_0_1_.f7_.w;
            let _e481 = max((_e478 + (((_e453 * _e461) + (_e457 * _e466)) + (_e333 * _e472))), 0.000001f);
            let _e485 = uniform_struct_0_1_.f4_.x;
            let _e490 = uniform_struct_0_1_.f5_.x;
            let _e496 = uniform_struct_0_1_.f6_.x;
            let _e502 = uniform_struct_0_1_.f7_.x;
            let _e508 = uniform_struct_0_1_.f4_.y;
            let _e513 = uniform_struct_0_1_.f5_.y;
            let _e519 = uniform_struct_0_1_.f6_.y;
            let _e525 = uniform_struct_0_1_.f7_.y;
            let _e531 = uniform_struct_0_1_.f4_.z;
            let _e536 = uniform_struct_0_1_.f5_.z;
            let _e542 = uniform_struct_0_1_.f6_.z;
            let _e548 = uniform_struct_0_1_.f7_.z;
            let _e552 = (_e296 * (((_e397 + (((_e348 * _e380) + (_e352 * _e385)) + (_e289 * _e391))) / _e376) - _e93));
            let _e554 = (_e296 * (((_e420 + (((_e348 * _e403) + (_e352 * _e408)) + (_e289 * _e414))) / _e376) - _e116));
            let _e556 = (_e296 * (((_e443 + (((_e348 * _e426) + (_e352 * _e431)) + (_e289 * _e437))) / _e376) - _e139));
            let _e558 = (_e340 * (((_e502 + (((_e453 * _e485) + (_e457 * _e490)) + (_e333 * _e496))) / _e481) - _e93));
            let _e560 = (_e340 * (((_e525 + (((_e453 * _e508) + (_e457 * _e513)) + (_e333 * _e519))) / _e481) - _e116));
            let _e562 = (_e340 * (((_e548 + (((_e453 * _e531) + (_e457 * _e536)) + (_e333 * _e542))) / _e481) - _e139));
            let _e579 = (((cross(vec3<f32>(_e552, _e554, _e556), vec3<f32>(_e558, _e560, _e562)).x * cross(vec3<f32>(_e552, _e554, _e556), vec3<f32>(_e558, _e560, _e562)).x) + (cross(vec3<f32>(_e552, _e554, _e556), vec3<f32>(_e558, _e560, _e562)).y * cross(vec3<f32>(_e552, _e554, _e556), vec3<f32>(_e558, _e560, _e562)).y)) + (cross(vec3<f32>(_e552, _e554, _e556), vec3<f32>(_e558, _e560, _e562)).z * cross(vec3<f32>(_e552, _e554, _e556), vec3<f32>(_e558, _e560, _e562)).z));
            let _e581 = (_e579 > 0.000000000000000000000000000001f);
            if _e581 {
                inverse_u002e_sroa_u002e_0_u002e_0_ = (1f / sqrt(_e579));
            } else {
                inverse_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
            let _e589 = inverse_u002e_sroa_u002e_0_u002e_0_;
            let _e590 = (cross(vec3<f32>(_e552, _e554, _e556), vec3<f32>(_e558, _e560, _e562)).x * _e589);
            if _e581 {
                inverse_u002e_sroa_u002e_0_u002e_0_1 = (1f / sqrt(_e579));
            } else {
                inverse_u002e_sroa_u002e_0_u002e_0_1 = 0f;
            }
            let _e598 = inverse_u002e_sroa_u002e_0_u002e_0_1;
            let _e599 = (cross(vec3<f32>(_e552, _e554, _e556), vec3<f32>(_e558, _e560, _e562)).y * _e598);
            if _e581 {
                inverse_u002e_sroa_u002e_0_u002e_0_2 = (1f / sqrt(_e579));
            } else {
                inverse_u002e_sroa_u002e_0_u002e_0_2 = 0f;
            }
            let _e607 = inverse_u002e_sroa_u002e_0_u002e_0_2;
            let _e608 = (cross(vec3<f32>(_e552, _e554, _e556), vec3<f32>(_e558, _e560, _e562)).z * _e607);
            let _e630 = storage_0_2_[(_e141 + 22u)];
            let _e647 = ((_e205 * 0.5f) + 0.5f);
            let _e651 = (0.5f - (_e211 * 0.5f));
            let _e656 = textureSampleLevel(tex_0_3_, sampler_0_6_, vec2<f32>(_e647, _e651), 0f);
            let _e664 = storage_0_2_[(_e141 + 19u)];
            let _e669 = (_e30 * ((_e228 * (smoothstep(0f, 0.15f, (1f - _e222)) * (_e656.w * _e664))) * select(1f, 0f, (_e581 & !(((abs((((_e590 * normalize(vec3<f32>(_e154, _e169, _e184)).x) + (_e599 * normalize(vec3<f32>(_e154, _e169, _e184)).y)) + (_e608 * normalize(vec3<f32>(_e154, _e169, _e184)).z))) + 0.0001f) >= _e630))))));
            let _e673 = select(_e669, 0f, (_e669 < 0f));
            let _e677 = select(_e673, 1f, (_e673 > 1f));
            if (_e677 == 0f) {
                discard;
            } else {
                let _e693 = (((_e590 * normalize(vec3<f32>(_e144, _e159, _e174)).x) + (_e599 * normalize(vec3<f32>(_e144, _e159, _e174)).y)) + (_e608 * normalize(vec3<f32>(_e144, _e159, _e174)).z));
                let _e695 = (normalize(vec3<f32>(_e144, _e159, _e174)).x - (_e590 * _e693));
                let _e697 = (normalize(vec3<f32>(_e144, _e159, _e174)).y - (_e599 * _e693));
                let _e699 = (normalize(vec3<f32>(_e144, _e159, _e174)).z - (_e608 * _e693));
                let _e704 = ((_e699 * _e699) + ((_e695 * _e695) + (_e697 * _e697)));
                if (_e704 > 0.000000000000000000000000000001f) {
                    t_inverse_u002e_sroa_u002e_0_u002e_0_ = (1f / sqrt(_e704));
                } else {
                    t_inverse_u002e_sroa_u002e_0_u002e_0_ = 0f;
                }
                let _e714 = t_inverse_u002e_sroa_u002e_0_u002e_0_;
                let _e715 = (_e695 * _e714);
                let _e716 = (_e697 * _e714);
                let _e717 = (_e699 * _e714);
                let _e730 = vec2<f32>(_e647, _e651);
                let _e734 = textureSampleLevel(tex_0_5_, sampler_0_6_, _e730, 0f);
                let _e742 = storage_0_2_[(_e141 + 23u)];
                let _e747 = (((_e734.x * 2f) + -1f) * _e742);
                let _e752 = (_e742 * ((_e734.y * 2f) + -1f));
                let _e760 = sqrt(max(((1f - (_e747 * _e747)) - (_e752 * _e752)), 0f));
                let _e765 = ((_e590 * _e760) + ((_e715 * _e747) + (cross(vec3<f32>(_e590, _e599, _e608), vec3<f32>(_e715, _e716, _e717)).x * _e752)));
                let _e770 = ((_e599 * _e760) + ((_e716 * _e747) + (cross(vec3<f32>(_e590, _e599, _e608), vec3<f32>(_e715, _e716, _e717)).y * _e752)));
                let _e775 = ((_e608 * _e760) + ((_e717 * _e747) + (cross(vec3<f32>(_e590, _e599, _e608), vec3<f32>(_e715, _e716, _e717)).z * _e752)));
                let _e780 = ((abs(_e765) + abs(_e770)) + abs(_e775));
                let _e781 = (_e765 / _e780);
                let _e782 = (_e770 / _e780);
                let _e792 = (_e775 < 0f);
                let _e794 = (1f - abs(_e781));
                let _e798 = (1f - abs(_e782));
                let _e805 = textureSampleLevel(tex_0_3_, sampler_0_6_, _e730, 0f);
                let _e813 = textureSampleLevel(tex_0_4_, sampler_0_6_, _e730, 0f);
                let _e819 = storage_0_2_[(_e141 + 16u)];
                let _e825 = storage_0_2_[(_e141 + 17u)];
                let _e831 = storage_0_2_[(_e141 + 18u)];
                let _e835 = storage_0_2_[(_e141 + 20u)];
                let _e836 = (_e813.y * _e835);
                let _e840 = select(_e836, 0f, (_e836 < 0f));
                let _e849 = storage_0_2_[(_e141 + 21u)];
                let _e850 = (_e813.z * _e849);
                let _e854 = select(_e850, 0f, (_e850 < 0f));
                fragment_out.o0_ = vec4<f32>((_e805.x * _e819), (_e805.y * _e825), (_e805.z * _e831), _e677);
                fragment_out.o4_ = vec4<f32>(select(_e840, 1f, (_e840 > 1f)), select(_e854, 1f, (_e854 > 1f)), 0f, _e677);
                fragment_out.o1_ = vec4<f32>(select(_e781, select(_e798, -(_e798), !((_e781 >= 0f))), _e792), select(_e782, select(_e794, -(_e794), !((_e782 >= 0f))), _e792), 0f, select(0f, _e677, (_e742 > 0f)));
            }
        }
    }
    let _e875 = fragment_out;
    return _e875;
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

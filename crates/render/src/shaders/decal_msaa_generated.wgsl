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
    var fragment_out: FragmentOut;
    var inverse_u002e_sroa_u002e_0_u002e_0_: f32;
    var inverse_u002e_sroa_u002e_0_u002e_0_1: f32;
    var inverse_u002e_sroa_u002e_0_u002e_0_2: f32;
    var t_inverse_u002e_sroa_u002e_0_u002e_0_: f32;

    let _e7 = textureDimensions(tex_0_0_);
    let _e10 = f32(_e7.x);
    let _e13 = (_e10 + -1f);
    let _e15 = u32(min((uv.x * _e10), _e13));
    let _e16 = f32(_e7.y);
    let _e19 = (_e16 + -1f);
    let _e21 = u32(min((uv.y * _e16), _e19));
    let _e25 = textureLoad(tex_0_0_, vec2<i32>(bitcast<i32>(_e15), bitcast<i32>(_e21)), sample_index);
    let _e29 = uniform_struct_0_1_.f8_.w;
    let _e41 = select(0f, 1f, select(!((_e25 >= 1f)), !((_e25 <= 0f)), (_e29 < 0.5f)));
    let _e42 = f32(_e15);
    let _e46 = f32(_e21);
    let _e53 = ((((_e42 + 0.5f) / _e10) * 2f) + -1f);
    let _e57 = (1f - (((_e46 + 0.5f) / _e16) * 2f));
    let _e61 = uniform_struct_0_1_.f4_.w;
    let _e66 = uniform_struct_0_1_.f5_.w;
    let _e72 = uniform_struct_0_1_.f6_.w;
    let _e78 = uniform_struct_0_1_.f7_.w;
    let _e81 = max((_e78 + ((_e25 * _e72) + ((_e61 * _e53) + (_e66 * _e57)))), 0.000001f);
    let _e85 = uniform_struct_0_1_.f4_.x;
    let _e90 = uniform_struct_0_1_.f5_.x;
    let _e96 = uniform_struct_0_1_.f6_.x;
    let _e102 = uniform_struct_0_1_.f7_.x;
    let _e104 = ((_e102 + ((_e25 * _e96) + ((_e85 * _e53) + (_e90 * _e57)))) / _e81);
    let _e108 = uniform_struct_0_1_.f4_.y;
    let _e113 = uniform_struct_0_1_.f5_.y;
    let _e119 = uniform_struct_0_1_.f6_.y;
    let _e125 = uniform_struct_0_1_.f7_.y;
    let _e127 = ((_e125 + (((_e53 * _e108) + (_e57 * _e113)) + (_e25 * _e119))) / _e81);
    let _e131 = uniform_struct_0_1_.f4_.z;
    let _e136 = uniform_struct_0_1_.f5_.z;
    let _e142 = uniform_struct_0_1_.f6_.z;
    let _e148 = uniform_struct_0_1_.f7_.z;
    let _e150 = ((_e148 + (((_e53 * _e131) + (_e57 * _e136)) + (_e25 * _e142))) / _e81);
    let _e152 = (in1_ * 28u);
    let _e155 = storage_0_2_[_e152];
    let _e160 = storage_0_2_[(_e152 | 1u)];
    let _e165 = storage_0_2_[(_e152 | 2u)];
    let _e170 = storage_0_2_[(_e152 + 4u)];
    let _e175 = storage_0_2_[(_e152 + 5u)];
    let _e180 = storage_0_2_[(_e152 + 6u)];
    let _e185 = storage_0_2_[(_e152 + 8u)];
    let _e190 = storage_0_2_[(_e152 + 9u)];
    let _e195 = storage_0_2_[(_e152 + 10u)];
    let _e200 = storage_0_2_[(_e152 + 12u)];
    let _e205 = storage_0_2_[(_e152 + 13u)];
    let _e210 = storage_0_2_[(_e152 + 14u)];
    let _e216 = ((((_e104 * _e155) + (_e127 * _e170)) + (_e150 * _e185)) + _e200);
    let _e222 = ((((_e104 * _e160) + (_e127 * _e175)) + (_e150 * _e190)) + _e205);
    let _e233 = max(max(abs(_e216), abs(_e222)), abs(((((_e104 * _e165) + (_e127 * _e180)) + (_e150 * _e195)) + _e210)));
    let _e239 = select(1f, 0f, !((_e233 <= 1f)));
    if ((_e41 * _e239) == 0f) {
        discard;
    } else {
        let _e247 = textureLoad(tex_0_7_, vec2<i32>(bitcast<i32>(_e15), bitcast<i32>(_e21)), sample_index);
        let _e255 = storage_0_2_[(_e152 + 24u)];
        if (((1u << ((_e247.x >> 12u) & 31u)) & u32(_e255)) == 0u) {
            discard;
        } else {
            let _e268 = u32(max((_e42 + -1f), 0f));
            let _e272 = u32(min((_e42 + 1f), _e13));
            let _e277 = textureLoad(tex_0_0_, vec2<i32>(bitcast<i32>(_e268), bitcast<i32>(_e21)), sample_index);
            let _e281 = textureLoad(tex_0_0_, vec2<i32>(bitcast<i32>(_e272), bitcast<i32>(_e21)), sample_index);
            let _e285 = uniform_struct_0_1_.f8_.w;
            let _e292 = select((_e277 >= 1f), (_e277 <= 0f), (_e285 < 0.5f));
            let _e296 = uniform_struct_0_1_.f8_.w;
            let _e303 = select((_e281 >= 1f), (_e281 <= 0f), (_e296 < 0.5f));
            let _e308 = (abs((_e277 - _e25)) < abs((_e281 - _e25)));
            let _e311 = select(select(_e281, _e277, (_e308 | _e303)), _e281, _e292);
            let _e318 = uniform_struct_0_1_.f8_.w;
            let _e330 = select(0f, 1f, select(!((_e311 >= 1f)), !((_e311 <= 0f)), (_e318 < 0.5f)));
            let _e335 = u32(max((_e46 + -1f), 0f));
            let _e339 = u32(min((_e46 + 1f), _e19));
            let _e343 = textureLoad(tex_0_0_, vec2<i32>(bitcast<i32>(_e15), bitcast<i32>(_e335)), sample_index);
            let _e347 = textureLoad(tex_0_0_, vec2<i32>(bitcast<i32>(_e15), bitcast<i32>(_e339)), sample_index);
            let _e351 = uniform_struct_0_1_.f8_.w;
            let _e358 = select((_e343 >= 1f), (_e343 <= 0f), (_e351 < 0.5f));
            let _e362 = uniform_struct_0_1_.f8_.w;
            let _e369 = select((_e347 >= 1f), (_e347 <= 0f), (_e362 < 0.5f));
            let _e374 = (abs((_e343 - _e25)) < abs((_e347 - _e25)));
            let _e377 = select(select(_e347, _e343, (_e374 | _e369)), _e347, _e358);
            let _e384 = uniform_struct_0_1_.f8_.w;
            let _e396 = select(0f, 1f, select(!((_e377 >= 1f)), !((_e377 <= 0f)), (_e384 < 0.5f)));
            let _e404 = ((((f32(select(select(_e272, _e268, (_e308 | _e303)), _e272, _e292)) + 0.5f) / _e10) * 2f) + -1f);
            let _e408 = (1f - (uv.y * 2f));
            let _e412 = uniform_struct_0_1_.f4_.w;
            let _e417 = uniform_struct_0_1_.f5_.w;
            let _e423 = uniform_struct_0_1_.f6_.w;
            let _e429 = uniform_struct_0_1_.f7_.w;
            let _e432 = max((_e429 + ((_e311 * _e423) + ((_e408 * _e417) + (_e412 * _e404)))), 0.000001f);
            let _e436 = uniform_struct_0_1_.f4_.x;
            let _e441 = uniform_struct_0_1_.f5_.x;
            let _e447 = uniform_struct_0_1_.f6_.x;
            let _e453 = uniform_struct_0_1_.f7_.x;
            let _e459 = uniform_struct_0_1_.f4_.y;
            let _e464 = uniform_struct_0_1_.f5_.y;
            let _e470 = uniform_struct_0_1_.f6_.y;
            let _e476 = uniform_struct_0_1_.f7_.y;
            let _e482 = uniform_struct_0_1_.f4_.z;
            let _e487 = uniform_struct_0_1_.f5_.z;
            let _e493 = uniform_struct_0_1_.f6_.z;
            let _e499 = uniform_struct_0_1_.f7_.z;
            let _e509 = ((uv.x * 2f) + -1f);
            let _e513 = (1f - (((f32(select(select(_e339, _e335, (_e374 | _e369)), _e339, _e358)) + 0.5f) / _e16) * 2f));
            let _e517 = uniform_struct_0_1_.f4_.w;
            let _e522 = uniform_struct_0_1_.f5_.w;
            let _e528 = uniform_struct_0_1_.f6_.w;
            let _e534 = uniform_struct_0_1_.f7_.w;
            let _e537 = max((_e534 + (((_e509 * _e517) + (_e513 * _e522)) + (_e377 * _e528))), 0.000001f);
            let _e541 = uniform_struct_0_1_.f4_.x;
            let _e546 = uniform_struct_0_1_.f5_.x;
            let _e552 = uniform_struct_0_1_.f6_.x;
            let _e558 = uniform_struct_0_1_.f7_.x;
            let _e564 = uniform_struct_0_1_.f4_.y;
            let _e569 = uniform_struct_0_1_.f5_.y;
            let _e575 = uniform_struct_0_1_.f6_.y;
            let _e581 = uniform_struct_0_1_.f7_.y;
            let _e587 = uniform_struct_0_1_.f4_.z;
            let _e592 = uniform_struct_0_1_.f5_.z;
            let _e598 = uniform_struct_0_1_.f6_.z;
            let _e604 = uniform_struct_0_1_.f7_.z;
            let _e608 = (_e330 * (((_e453 + (((_e404 * _e436) + (_e408 * _e441)) + (_e311 * _e447))) / _e432) - _e104));
            let _e610 = (_e330 * (((_e476 + (((_e404 * _e459) + (_e408 * _e464)) + (_e311 * _e470))) / _e432) - _e127));
            let _e612 = (_e330 * (((_e499 + (((_e404 * _e482) + (_e408 * _e487)) + (_e311 * _e493))) / _e432) - _e150));
            let _e614 = (_e396 * (((_e558 + (((_e509 * _e541) + (_e513 * _e546)) + (_e377 * _e552))) / _e537) - _e104));
            let _e616 = (_e396 * (((_e581 + (((_e509 * _e564) + (_e513 * _e569)) + (_e377 * _e575))) / _e537) - _e127));
            let _e618 = (_e396 * (((_e604 + (((_e509 * _e587) + (_e513 * _e592)) + (_e377 * _e598))) / _e537) - _e150));
            let _e635 = (((cross(vec3<f32>(_e608, _e610, _e612), vec3<f32>(_e614, _e616, _e618)).x * cross(vec3<f32>(_e608, _e610, _e612), vec3<f32>(_e614, _e616, _e618)).x) + (cross(vec3<f32>(_e608, _e610, _e612), vec3<f32>(_e614, _e616, _e618)).y * cross(vec3<f32>(_e608, _e610, _e612), vec3<f32>(_e614, _e616, _e618)).y)) + (cross(vec3<f32>(_e608, _e610, _e612), vec3<f32>(_e614, _e616, _e618)).z * cross(vec3<f32>(_e608, _e610, _e612), vec3<f32>(_e614, _e616, _e618)).z));
            let _e637 = (_e635 > 0.000000000000000000000000000001f);
            if _e637 {
                inverse_u002e_sroa_u002e_0_u002e_0_ = (1f / sqrt(_e635));
            } else {
                inverse_u002e_sroa_u002e_0_u002e_0_ = 0f;
            }
            let _e645 = inverse_u002e_sroa_u002e_0_u002e_0_;
            let _e646 = (cross(vec3<f32>(_e608, _e610, _e612), vec3<f32>(_e614, _e616, _e618)).x * _e645);
            if _e637 {
                inverse_u002e_sroa_u002e_0_u002e_0_1 = (1f / sqrt(_e635));
            } else {
                inverse_u002e_sroa_u002e_0_u002e_0_1 = 0f;
            }
            let _e654 = inverse_u002e_sroa_u002e_0_u002e_0_1;
            let _e655 = (cross(vec3<f32>(_e608, _e610, _e612), vec3<f32>(_e614, _e616, _e618)).y * _e654);
            if _e637 {
                inverse_u002e_sroa_u002e_0_u002e_0_2 = (1f / sqrt(_e635));
            } else {
                inverse_u002e_sroa_u002e_0_u002e_0_2 = 0f;
            }
            let _e663 = inverse_u002e_sroa_u002e_0_u002e_0_2;
            let _e664 = (cross(vec3<f32>(_e608, _e610, _e612), vec3<f32>(_e614, _e616, _e618)).z * _e663);
            let _e686 = storage_0_2_[(_e152 + 22u)];
            let _e703 = ((_e216 * 0.5f) + 0.5f);
            let _e707 = (0.5f - (_e222 * 0.5f));
            let _e712 = textureSampleLevel(tex_0_3_, sampler_0_6_, vec2<f32>(_e703, _e707), 0f);
            let _e720 = storage_0_2_[(_e152 + 19u)];
            let _e725 = (_e41 * ((_e239 * (smoothstep(0f, 0.15f, (1f - _e233)) * (_e712.w * _e720))) * select(1f, 0f, (_e637 & !(((abs((((_e646 * normalize(vec3<f32>(_e165, _e180, _e195)).x) + (_e655 * normalize(vec3<f32>(_e165, _e180, _e195)).y)) + (_e664 * normalize(vec3<f32>(_e165, _e180, _e195)).z))) + 0.0001f) >= _e686))))));
            let _e729 = select(_e725, 0f, (_e725 < 0f));
            let _e733 = select(_e729, 1f, (_e729 > 1f));
            if (_e733 == 0f) {
                discard;
            } else {
                let _e749 = (((_e646 * normalize(vec3<f32>(_e155, _e170, _e185)).x) + (_e655 * normalize(vec3<f32>(_e155, _e170, _e185)).y)) + (_e664 * normalize(vec3<f32>(_e155, _e170, _e185)).z));
                let _e751 = (normalize(vec3<f32>(_e155, _e170, _e185)).x - (_e646 * _e749));
                let _e753 = (normalize(vec3<f32>(_e155, _e170, _e185)).y - (_e655 * _e749));
                let _e755 = (normalize(vec3<f32>(_e155, _e170, _e185)).z - (_e664 * _e749));
                let _e760 = ((_e755 * _e755) + ((_e751 * _e751) + (_e753 * _e753)));
                if (_e760 > 0.000000000000000000000000000001f) {
                    t_inverse_u002e_sroa_u002e_0_u002e_0_ = (1f / sqrt(_e760));
                } else {
                    t_inverse_u002e_sroa_u002e_0_u002e_0_ = 0f;
                }
                let _e770 = t_inverse_u002e_sroa_u002e_0_u002e_0_;
                let _e771 = (_e751 * _e770);
                let _e772 = (_e753 * _e770);
                let _e773 = (_e755 * _e770);
                let _e786 = vec2<f32>(_e703, _e707);
                let _e790 = textureSampleLevel(tex_0_5_, sampler_0_6_, _e786, 0f);
                let _e798 = storage_0_2_[(_e152 + 23u)];
                let _e803 = (((_e790.x * 2f) + -1f) * _e798);
                let _e808 = (_e798 * ((_e790.y * 2f) + -1f));
                let _e816 = sqrt(max(((1f - (_e803 * _e803)) - (_e808 * _e808)), 0f));
                let _e821 = ((_e646 * _e816) + ((_e771 * _e803) + (cross(vec3<f32>(_e646, _e655, _e664), vec3<f32>(_e771, _e772, _e773)).x * _e808)));
                let _e826 = ((_e655 * _e816) + ((_e772 * _e803) + (cross(vec3<f32>(_e646, _e655, _e664), vec3<f32>(_e771, _e772, _e773)).y * _e808)));
                let _e831 = ((_e664 * _e816) + ((_e773 * _e803) + (cross(vec3<f32>(_e646, _e655, _e664), vec3<f32>(_e771, _e772, _e773)).z * _e808)));
                let _e836 = ((abs(_e821) + abs(_e826)) + abs(_e831));
                let _e837 = (_e821 / _e836);
                let _e838 = (_e826 / _e836);
                let _e848 = (_e831 < 0f);
                let _e850 = (1f - abs(_e837));
                let _e854 = (1f - abs(_e838));
                let _e861 = textureSampleLevel(tex_0_3_, sampler_0_6_, _e786, 0f);
                let _e869 = textureSampleLevel(tex_0_4_, sampler_0_6_, _e786, 0f);
                let _e875 = storage_0_2_[(_e152 + 16u)];
                let _e881 = storage_0_2_[(_e152 + 17u)];
                let _e887 = storage_0_2_[(_e152 + 18u)];
                let _e891 = storage_0_2_[(_e152 + 20u)];
                let _e892 = (_e869.y * _e891);
                let _e896 = select(_e892, 0f, (_e892 < 0f));
                let _e905 = storage_0_2_[(_e152 + 21u)];
                let _e906 = (_e869.z * _e905);
                let _e910 = select(_e906, 0f, (_e906 < 0f));
                fragment_out.o0_ = vec4<f32>((_e861.x * _e875), (_e861.y * _e881), (_e861.z * _e887), _e733);
                fragment_out.o4_ = vec4<f32>(select(_e896, 1f, (_e896 > 1f)), select(_e910, 1f, (_e910 > 1f)), 0f, _e733);
                fragment_out.o1_ = vec4<f32>(select(_e837, select(_e854, -(_e854), !((_e837 >= 0f))), _e848), select(_e838, select(_e850, -(_e850), !((_e838 >= 0f))), _e848), 0f, select(0f, _e733, (_e798 > 0f)));
            }
        }
    }
    let _e931 = fragment_out;
    return _e931;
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

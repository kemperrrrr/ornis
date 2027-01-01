struct UniformStruct7_ {
    f0_: u32,
    f1_: u32,
    f2_: u32,
    f3_: u32,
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

struct UniformStruct8_ {
    f0_: vec4<f32>,
    f1_: vec4<f32>,
    f2_: vec4<f32>,
    f3_: vec4<f32>,
}

struct UniformStruct1_ {
    f0_: vec4<f32>,
    f1_: vec4<f32>,
    f2_: vec4<f32>,
    f3_: vec4<f32>,
    f4_: vec4<f32>,
    f5_: vec4<f32>,
    f6_: vec4<f32>,
    f7_: vec4<f32>,
    f8_: vec4<f32>,
}

struct UniformStruct2_ {
    f0_: vec4<f32>,
    f1_: vec4<f32>,
    f2_: vec4<f32>,
    f3_: vec4<f32>,
}

struct UniformStruct3_ {
    f0_: array<UniformStruct2_, 4>,
    f1_: vec4<f32>,
    f2_: vec4<f32>,
    f3_: f32,
}

struct UniformStruct4_ {
    f0_: vec4<f32>,
    f1_: array<UniformStruct1_, 8>,
    f2_: u32,
    f3_: f32,
    f4_: f32,
    f5_: u32,
    f6_: UniformStruct3_,
}

@group(0) @binding(5)
var<uniform> uniform_struct_0_5_: UniformStruct7_;
@group(0) @binding(1)
var<uniform> uniform_struct_0_1_: UniformStruct0_;
@group(0) @binding(6)
var<uniform> uniform_struct_0_6_: UniformStruct8_;
@group(0) @binding(2)
var<uniform> uniform_struct_0_2_: UniformStruct4_;
@group(0) @binding(3)
var tex_0_3_: texture_depth_2d_array;
@group(0) @binding(4)
var sampler_0_4_: sampler_comparison;
@group(0) @binding(0)
var tex_0_0_: texture_storage_3d<rgba16float,write>;

@compute @workgroup_size(64, 1, 1)
fn cs_main_froxel_inject(@builtin(global_invocation_id) global_invocation_id: vec3<u32>) {
    var _0_u002e_sroa_u002e_0_u002e_0_: f32;
    var _3_u002e_sroa_u002e_0_u002e_0_: f32;
    var visibility_u002e_sroa_u002e_0_u002e_0_: f32;

    let _e4 = uniform_struct_0_5_.f0_;
    let _e7 = uniform_struct_0_5_.f1_;
    if ((_e4 == 0u) | (_e7 == 0u)) {
        return;
    }
    if (((global_invocation_id.x >= _e4) | (global_invocation_id.y >= _e7)) | (global_invocation_id.z > 63u)) {
        return;
    }
    let _e29 = ((((f32(global_invocation_id.x) + 0.5f) * 2f) / f32(_e4)) + -1f);
    let _e38 = (1f - (((f32(global_invocation_id.y) + 0.5f) * 2f) / f32(_e7)));
    if (global_invocation_id.z == 0u) {
        _3_u002e_sroa_u002e_0_u002e_0_ = 0f;
    } else {
        _3_u002e_sroa_u002e_0_u002e_0_ = (exp(((f32((global_invocation_id.z + 4294967295u)) / 63f) * 4.8520303f)) * 0.5f);
    }
    let _e55 = _3_u002e_sroa_u002e_0_u002e_0_;
    let _e70 = uniform_struct_0_1_.f0_.x;
    let _e74 = uniform_struct_0_1_.f1_.x;
    let _e78 = uniform_struct_0_1_.f2_.x;
    let _e86 = uniform_struct_0_1_.f0_.y;
    let _e90 = uniform_struct_0_1_.f1_.y;
    let _e94 = uniform_struct_0_1_.f2_.y;
    let _e102 = uniform_struct_0_1_.f0_.w;
    let _e106 = uniform_struct_0_1_.f1_.w;
    let _e110 = uniform_struct_0_1_.f2_.w;
    let _e116 = (_e70 - (_e29 * _e102));
    let _e118 = (_e74 - (_e29 * _e106));
    let _e120 = (_e78 - (_e29 * _e110));
    let _e122 = (_e86 - (_e38 * _e102));
    let _e124 = (_e90 - (_e38 * _e106));
    let _e126 = (_e94 - (_e38 * _e110));
    let _e140 = length(vec3<f32>(cross(vec3<f32>(_e116, _e118, _e120), vec3<f32>(_e122, _e124, _e126)).x, cross(vec3<f32>(_e116, _e118, _e120), vec3<f32>(_e122, _e124, _e126)).y, cross(vec3<f32>(_e116, _e118, _e120), vec3<f32>(_e122, _e124, _e126)).z));
    let _e141 = (cross(vec3<f32>(_e116, _e118, _e120), vec3<f32>(_e122, _e124, _e126)).x / _e140);
    let _e142 = (cross(vec3<f32>(_e116, _e118, _e120), vec3<f32>(_e122, _e124, _e126)).y / _e140);
    let _e143 = (cross(vec3<f32>(_e116, _e118, _e120), vec3<f32>(_e122, _e124, _e126)).z / _e140);
    let _e150 = (((_e110 * _e143) + ((_e102 * _e141) + (_e106 * _e142))) < 0f);
    let _e154 = select(_e141, -(_e141), _e150);
    let _e155 = select(_e142, -(_e142), _e150);
    let _e156 = select(_e143, -(_e143), _e150);
    let _e160 = uniform_struct_0_1_.f0_.w;
    let _e164 = uniform_struct_0_1_.f1_.w;
    let _e168 = uniform_struct_0_1_.f2_.w;
    let _e172 = uniform_struct_0_1_.f3_.w;
    let _e176 = uniform_struct_0_1_.f8_.x;
    let _e180 = uniform_struct_0_1_.f8_.y;
    let _e184 = uniform_struct_0_1_.f8_.z;
    let _e197 = ((((_e55 + (exp(((f32(global_invocation_id.z) / 63f) * 4.8520303f)) * 0.5f)) * 0.5f) - (_e172 + (((_e160 * _e176) + (_e164 * _e180)) + (_e168 * _e184)))) / ((_e168 * _e156) + ((_e160 * _e154) + (_e164 * _e155))));
    let _e199 = (_e176 + (_e154 * _e197));
    let _e201 = (_e180 + (_e155 * _e197));
    let _e203 = (_e184 + (_e156 * _e197));
    let _e207 = uniform_struct_0_6_.f0_.w;
    let _e211 = uniform_struct_0_6_.f1_.x;
    let _e215 = uniform_struct_0_6_.f1_.y;
    if !((_e211 <= 0f)) {
        _0_u002e_sroa_u002e_0_u002e_0_ = (_e207 * exp(clamp(((_e201 - _e215) * -(_e211)), -80f, 80f)));
    } else {
        _0_u002e_sroa_u002e_0_u002e_0_ = _e207;
    }
    let _e230 = _0_u002e_sroa_u002e_0_u002e_0_;
    let _e233 = uniform_struct_0_5_.f2_;
    if (_e233 == 0u) {
        visibility_u002e_sroa_u002e_0_u002e_0_ = 1f;
    } else {
        let _e241 = uniform_struct_0_1_.f8_.x;
        let _e245 = uniform_struct_0_1_.f8_.y;
        let _e249 = uniform_struct_0_1_.f8_.z;
        let _e257 = uniform_struct_0_2_.f6_.f1_.x;
        let _e262 = uniform_struct_0_2_.f6_.f1_.y;
        let _e267 = uniform_struct_0_2_.f6_.f1_.z;
        let _e270 = dot(vec3<f32>((_e199 - _e241), (_e201 - _e245), (_e203 - _e249)), vec3<f32>(_e257, _e262, _e267));
        let _e275 = uniform_struct_0_2_.f6_.f2_.x;
        let _e280 = uniform_struct_0_2_.f6_.f2_.y;
        let _e285 = uniform_struct_0_2_.f6_.f2_.z;
        let _e290 = uniform_struct_0_2_.f6_.f2_.w;
        let _e294 = uniform_struct_0_2_.f6_.f3_;
        let _e298 = select(1f, 0f, (_e270 < _e280));
        let _e302 = select(1f, 0f, (_e270 < _e285));
        let _e306 = select(1f, 0f, (_e270 < _e290));
        let _e309 = u32(((_e298 + _e302) + _e306));
        let _e312 = mix(mix(mix(_e280, _e285, _e298), _e290, _e302), _e294, _e306);
        let _e322 = uniform_struct_0_2_.f6_.f0_[_e309].f0_.x;
        let _e329 = uniform_struct_0_2_.f6_.f0_[_e309].f1_.x;
        let _e336 = uniform_struct_0_2_.f6_.f0_[_e309].f2_.x;
        let _e343 = uniform_struct_0_2_.f6_.f0_[_e309].f3_.x;
        let _e356 = uniform_struct_0_2_.f6_.f0_[_e309].f0_.y;
        let _e363 = uniform_struct_0_2_.f6_.f0_[_e309].f1_.y;
        let _e370 = uniform_struct_0_2_.f6_.f0_[_e309].f2_.y;
        let _e377 = uniform_struct_0_2_.f6_.f0_[_e309].f3_.y;
        let _e390 = uniform_struct_0_2_.f6_.f0_[_e309].f0_.z;
        let _e397 = uniform_struct_0_2_.f6_.f0_[_e309].f1_.z;
        let _e404 = uniform_struct_0_2_.f6_.f0_[_e309].f2_.z;
        let _e411 = uniform_struct_0_2_.f6_.f0_[_e309].f3_.z;
        let _e424 = uniform_struct_0_2_.f6_.f0_[_e309].f0_.w;
        let _e431 = uniform_struct_0_2_.f6_.f0_[_e309].f1_.w;
        let _e438 = uniform_struct_0_2_.f6_.f0_[_e309].f2_.w;
        let _e445 = uniform_struct_0_2_.f6_.f0_[_e309].f3_.w;
        let _e451 = (_e445 + (((_e199 * _e424) + (_e201 * _e431)) + (_e203 * _e438)));
        let _e468 = textureSampleCompareLevel(tex_0_3_, sampler_0_4_, vec2<f32>(((((_e343 + (((_e199 * _e322) + (_e201 * _e329)) + (_e203 * _e336))) / _e451) * 0.5f) + 0.5f), (0.5f - (((_e377 + (((_e199 * _e356) + (_e201 * _e363)) + (_e203 * _e370))) / _e451) * 0.5f))), _e309, (((_e411 + (((_e199 * _e390) + (_e201 * _e397)) + (_e203 * _e404))) / _e451) + -0.001f));
        if (_e309 < 3u) {
            let _e473 = ((_e312 - mix(mix(mix(_e275, _e280, _e298), _e285, _e302), _e290, _e306)) * 0.08f);
            let _e479 = ((_e312 - _e270) / select(_e473, 0.000001f, (_e473 < 0.000001f)));
            let _e483 = select(_e479, 0f, (_e479 < 0f));
            let _e489 = (_e309 + 1u);
            let _e496 = uniform_struct_0_2_.f6_.f0_[_e489].f0_.x;
            let _e503 = uniform_struct_0_2_.f6_.f0_[_e489].f1_.x;
            let _e510 = uniform_struct_0_2_.f6_.f0_[_e489].f2_.x;
            let _e517 = uniform_struct_0_2_.f6_.f0_[_e489].f3_.x;
            let _e530 = uniform_struct_0_2_.f6_.f0_[_e489].f0_.y;
            let _e537 = uniform_struct_0_2_.f6_.f0_[_e489].f1_.y;
            let _e544 = uniform_struct_0_2_.f6_.f0_[_e489].f2_.y;
            let _e551 = uniform_struct_0_2_.f6_.f0_[_e489].f3_.y;
            let _e564 = uniform_struct_0_2_.f6_.f0_[_e489].f0_.z;
            let _e571 = uniform_struct_0_2_.f6_.f0_[_e489].f1_.z;
            let _e578 = uniform_struct_0_2_.f6_.f0_[_e489].f2_.z;
            let _e585 = uniform_struct_0_2_.f6_.f0_[_e489].f3_.z;
            let _e598 = uniform_struct_0_2_.f6_.f0_[_e489].f0_.w;
            let _e605 = uniform_struct_0_2_.f6_.f0_[_e489].f1_.w;
            let _e612 = uniform_struct_0_2_.f6_.f0_[_e489].f2_.w;
            let _e619 = uniform_struct_0_2_.f6_.f0_[_e489].f3_.w;
            let _e625 = (_e619 + (((_e199 * _e598) + (_e201 * _e605)) + (_e203 * _e612)));
            let _e642 = textureSampleCompareLevel(tex_0_3_, sampler_0_4_, vec2<f32>(((((_e517 + (((_e199 * _e496) + (_e201 * _e503)) + (_e203 * _e510))) / _e625) * 0.5f) + 0.5f), (0.5f - (((_e551 + (((_e199 * _e530) + (_e201 * _e537)) + (_e203 * _e544))) / _e625) * 0.5f))), _e489, (((_e585 + (((_e199 * _e564) + (_e201 * _e571)) + (_e203 * _e578))) / _e625) + -0.001f));
            visibility_u002e_sroa_u002e_0_u002e_0_ = mix(_e642, _e468, select(_e483, 1f, (_e483 > 1f)));
        } else {
            visibility_u002e_sroa_u002e_0_u002e_0_ = _e468;
        }
    }
    let _e647 = visibility_u002e_sroa_u002e_0_u002e_0_;
    textureStore(tex_0_0_, vec3<i32>(bitcast<i32>(global_invocation_id.x), bitcast<i32>(global_invocation_id.y), bitcast<i32>(global_invocation_id.z)), vec4<f32>(_e230, _e647, 0f, 1f));
    return;
}

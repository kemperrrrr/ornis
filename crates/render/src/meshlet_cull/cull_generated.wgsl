struct UniformStruct0_ {
    f0_: vec4<f32>,
    f1_: vec4<f32>,
    f2_: vec4<f32>,
    f3_: vec4<f32>,
    f4_: vec4<f32>,
    f5_: vec4<f32>,
    f6_: vec4<f32>,
    f7_: u32,
    f8_: u32,
    f9_: u32,
    f10_: u32,
    f11_: u32,
    f12_: u32,
    f13_: u32,
    f14_: u32,
    f15_: u32,
    f16_: u32,
    f17_: u32,
    f18_: u32,
    f19_: u32,
    f20_: f32,
    f21_: u32,
    f22_: u32,
    f23_: vec4<f32>,
    f24_: vec4<f32>,
    f25_: vec4<f32>,
    f26_: vec4<f32>,
}

struct UniformStruct1_ {
    f0_: vec4<f32>,
    f1_: vec4<f32>,
    f2_: vec4<f32>,
    f3_: vec4<f32>,
    f4_: u32,
    f5_: u32,
    f6_: u32,
    f7_: u32,
    f8_: u32,
    f9_: u32,
    f10_: u32,
    f11_: u32,
}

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

struct UniformStruct2_ {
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
var<uniform> uniform_struct_0_0_: UniformStruct0_;
@group(0) @binding(3)
var<storage> storage_0_3_: array<u32>;
@group(0) @binding(2)
var<storage> storage_0_2_: array<u32>;
@group(0) @binding(1)
var<storage> storage_0_1_: array<f32>;
@group(0) @binding(5)
var<storage> storage_0_5_: array<f32>;
@group(0) @binding(6)
var<storage, read_write> atomic_storage_0_6_: array<atomic<u32>>;
@group(0) @binding(7)
var<storage, read_write> storage_0_7_: array<u32>;
@group(0) @binding(8)
var<storage, read_write> storage_0_8_: array<u32>;
@group(0) @binding(4)
var<uniform> uniform_struct_0_4_: UniformStruct1_;
@group(0) @binding(10)
var<storage> storage_0_10_: array<f32>;
@group(0) @binding(9)
var<storage, read_write> storage_0_9_: array<u32>;
@group(0) @binding(15)
var<uniform> uniform_struct_0_15_: UniformStruct3_;
@group(0) @binding(22)
var<storage> storage_0_22_: array<u32>;
@group(0) @binding(18)
var<storage, read_write> storage_0_18_: array<u32>;
@group(0) @binding(4)
var<uniform> uniform_struct_0_4_1: UniformStruct2_;
@group(0) @binding(11)
var<storage, read_write> storage_0_11_: array<u32>;
@group(0) @binding(12)
var<storage> storage_0_12_: array<u32>;
@group(0) @binding(14)
var<storage, read_write> storage_0_14_: array<u32>;
@group(0) @binding(13)
var<storage> storage_0_13_: array<f32>;
var<workgroup> workgroup_atomics: array<atomic<u32>, 256>;
@group(0) @binding(19)
var<storage, read_write> atomic_storage_0_19_: array<atomic<u32>>;
@group(0) @binding(20)
var<storage, read_write> atomic_storage_0_20_: array<atomic<u32>>;

@compute @workgroup_size(64, 1, 1)
fn cs_main_meshlet(@builtin(global_invocation_id) global_invocation_id: vec3<u32>) {
    var lod_miss_u002e_sroa_u002e_0_u002e_0_: bool;

    let _e4 = uniform_struct_0_0_.f7_;
    let _e7 = uniform_struct_0_0_.f8_;
    let _e10 = uniform_struct_0_0_.f9_;
    let _e13 = uniform_struct_0_0_.f10_;
    let _e16 = uniform_struct_0_0_.f11_;
    let _e19 = uniform_struct_0_0_.f12_;
    let _e22 = uniform_struct_0_0_.f13_;
    let _e27 = uniform_struct_0_0_.f6_.x;
    let _e31 = uniform_struct_0_0_.f6_.y;
    let _e35 = uniform_struct_0_0_.f6_.z;
    let _e38 = uniform_struct_0_0_.f17_;
    let _e41 = uniform_struct_0_0_.f18_;
    let _e45 = uniform_struct_0_0_.f23_.x;
    let _e49 = uniform_struct_0_0_.f24_.x;
    let _e53 = uniform_struct_0_0_.f25_.x;
    let _e57 = uniform_struct_0_0_.f26_.x;
    let _e61 = uniform_struct_0_0_.f23_.y;
    let _e65 = uniform_struct_0_0_.f24_.y;
    let _e69 = uniform_struct_0_0_.f25_.y;
    let _e73 = uniform_struct_0_0_.f26_.y;
    let _e77 = uniform_struct_0_0_.f23_.w;
    let _e81 = uniform_struct_0_0_.f24_.w;
    let _e85 = uniform_struct_0_0_.f25_.w;
    let _e89 = uniform_struct_0_0_.f26_.w;
    let _e97 = (f32(_e41) * 0.5f);
    let _e100 = (f32(_e38) * 0.5f);
    let _e103 = uniform_struct_0_0_.f19_;
    let _e106 = uniform_struct_0_0_.f20_;
    if (global_invocation_id.y < _e16) {
    } else {
        return;
    }
    let _e111 = storage_0_3_[_e7];
    if ((global_invocation_id.x >= _e10) | (global_invocation_id.x >= _e111)) {
        return;
    }
    let _e118 = storage_0_2_[(_e4 + global_invocation_id.x)];
    let _e119 = (global_invocation_id.y + _e13);
    let _e121 = (_e118 * 52u);
    let _e124 = storage_0_1_[_e121];
    let _e129 = storage_0_1_[(_e121 | 1u)];
    let _e134 = storage_0_1_[(_e121 | 2u)];
    let _e139 = storage_0_1_[(_e121 + 4u)];
    let _e144 = storage_0_1_[(_e121 + 5u)];
    let _e149 = storage_0_1_[(_e121 + 6u)];
    let _e154 = storage_0_1_[(_e121 + 8u)];
    let _e159 = storage_0_1_[(_e121 + 9u)];
    let _e164 = storage_0_1_[(_e121 + 10u)];
    let _e169 = storage_0_1_[(_e121 + 12u)];
    let _e174 = storage_0_1_[(_e121 + 13u)];
    let _e179 = storage_0_1_[(_e121 + 14u)];
    if (_e103 == 0u) {
        lod_miss_u002e_sroa_u002e_0_u002e_0_ = false;
    } else {
        let _e186 = ((_e119 * 12u) + _e103);
        let _e193 = storage_0_5_[_e186];
        let _e198 = storage_0_5_[(_e186 + 1u)];
        let _e203 = storage_0_5_[(_e186 + 2u)];
        let _e206 = storage_0_5_[(_e186 + 3u)];
        let _e209 = storage_0_5_[(_e186 + 8u)];
        let _e218 = storage_0_5_[(_e186 + 4u)];
        let _e223 = storage_0_5_[(_e186 + 5u)];
        let _e228 = storage_0_5_[(_e186 + 6u)];
        let _e231 = storage_0_5_[(_e186 + 7u)];
        let _e234 = storage_0_5_[(_e186 + 9u)];
        let _e239 = (((_e124 * _e124) + (_e129 * _e129)) + (_e134 * _e134));
        let _e244 = (((_e139 * _e139) + (_e144 * _e144)) + (_e149 * _e149));
        let _e246 = select(_e239, _e244, (_e244 > _e239));
        let _e251 = (((_e154 * _e154) + (_e159 * _e159)) + (_e164 * _e164));
        let _e254 = sqrt(select(_e246, _e251, (_e251 > _e246)));
        let _e255 = (_e124 * _e193);
        let _e256 = (_e139 * _e198);
        let _e257 = (_e154 * _e203);
        let _e261 = ((_e169 + ((_e255 + _e256) + _e257)) - _e27);
        let _e271 = (_e129 * _e193);
        let _e272 = (_e144 * _e198);
        let _e273 = (_e159 * _e203);
        let _e277 = ((_e174 + ((_e271 + _e272) + _e273)) - _e31);
        let _e287 = (_e134 * _e193);
        let _e288 = (_e149 * _e198);
        let _e289 = (_e164 * _e203);
        let _e293 = ((_e179 + ((_e287 + _e288) + _e289)) - _e35);
        let _e308 = sqrt(((_e293 * _e293) + ((_e261 * _e261) + (_e277 * _e277))));
        let _e309 = (_e206 * _e254);
        let _e332 = (_e124 * _e218);
        let _e333 = (_e139 * _e223);
        let _e334 = (_e154 * _e228);
        let _e338 = ((_e169 + ((_e332 + _e333) + _e334)) - _e27);
        let _e348 = (_e129 * _e218);
        let _e349 = (_e144 * _e223);
        let _e350 = (_e159 * _e228);
        let _e354 = ((_e174 + ((_e348 + _e349) + _e350)) - _e31);
        let _e364 = (_e134 * _e218);
        let _e365 = (_e149 * _e223);
        let _e366 = (_e164 * _e228);
        let _e370 = ((_e179 + ((_e364 + _e365) + _e366)) - _e35);
        let _e385 = sqrt(((_e370 * _e370) + ((_e338 * _e338) + (_e354 * _e354))));
        let _e386 = (_e231 * _e254);
        lod_miss_u002e_sroa_u002e_0_u002e_0_ = ((select(0f, 1f, select(((((_e106 * (_e209 * _e254)) * 0.9999962f) - (_e308 - _e309)) > ((((((abs(_e287) + abs(_e288)) + abs(_e289)) + abs(_e179)) + abs(_e35)) + (((((abs(_e271) + abs(_e272)) + abs(_e273)) + abs(_e174)) + abs(_e31)) + (((((abs(_e255) + abs(_e256)) + abs(_e257)) + abs(_e169)) + abs(_e27)) + (_e309 + _e308)))) * 0.0000038146973f)), (_e209 < 0f), !((_e209 > 0f)))) + select(1f, 0f, select((((((_e106 * (_e234 * _e254)) * 1.0000038f) - (_e385 - _e386)) + ((((((abs(_e364) + abs(_e365)) + abs(_e366)) + abs(_e179)) + abs(_e35)) + (((((abs(_e348) + abs(_e349)) + abs(_e350)) + abs(_e174)) + abs(_e31)) + (((((abs(_e332) + abs(_e333)) + abs(_e334)) + abs(_e169)) + abs(_e27)) + (_e386 + _e385)))) * 0.0000038146973f)) > 0f), (_e234 < 0f), !((_e234 > 0f))))) > 0f);
    }
    let _e416 = lod_miss_u002e_sroa_u002e_0_u002e_0_;
    let _e418 = (_e119 << 3u);
    let _e421 = storage_0_5_[_e418];
    let _e426 = storage_0_5_[(_e418 | 1u)];
    let _e431 = storage_0_5_[(_e418 | 2u)];
    let _e436 = storage_0_5_[(_e418 | 3u)];
    let _e441 = storage_0_5_[(_e418 | 4u)];
    let _e446 = storage_0_5_[(_e418 | 5u)];
    let _e451 = storage_0_5_[(_e418 | 6u)];
    let _e456 = storage_0_5_[(_e418 | 7u)];
    let _e461 = (((_e124 * _e124) + (_e129 * _e129)) + (_e134 * _e134));
    let _e466 = (((_e139 * _e139) + (_e144 * _e144)) + (_e149 * _e149));
    let _e471 = (((_e154 * _e154) + (_e159 * _e159)) + (_e164 * _e164));
    let _e473 = select(_e461, _e466, (_e466 > _e461));
    let _e475 = select(_e473, _e471, (_e471 > _e473));
    let _e477 = (_e436 * sqrt(_e475));
    let _e478 = (_e124 * _e421);
    let _e479 = (_e139 * _e426);
    let _e480 = (_e154 * _e431);
    let _e483 = (_e169 + ((_e478 + _e479) + _e480));
    let _e491 = (_e129 * _e421);
    let _e492 = (_e144 * _e426);
    let _e493 = (_e159 * _e431);
    let _e496 = (_e174 + ((_e491 + _e492) + _e493));
    let _e504 = (_e134 * _e421);
    let _e505 = (_e149 * _e426);
    let _e506 = (_e164 * _e431);
    let _e509 = (_e179 + ((_e504 + _e505) + _e506));
    let _e524 = ((_e477 + (_e477 * 0.00390625f)) + ((((((abs(_e478) + abs(_e479)) + abs(_e480)) + abs(_e169)) + (((abs(_e491) + abs(_e492)) + abs(_e493)) + abs(_e174))) + (((abs(_e504) + abs(_e505)) + abs(_e506)) + abs(_e179))) * 0.0000009536743f));
    let _e527 = uniform_struct_0_0_.f0_;
    let _e534 = uniform_struct_0_0_.f0_.w;
    let _e539 = ((abs(_e534) * 0.0000009536743f) + (dot(vec4<f32>(_e483, _e496, _e509, 1f), _e527) + _e524));
    let _e542 = uniform_struct_0_0_.f1_;
    let _e549 = uniform_struct_0_0_.f1_.w;
    let _e554 = ((dot(vec4<f32>(_e483, _e496, _e509, 1f), _e542) + _e524) + (abs(_e549) * 0.0000009536743f));
    let _e557 = uniform_struct_0_0_.f2_;
    let _e564 = uniform_struct_0_0_.f2_.w;
    let _e569 = ((_e524 + dot(vec4<f32>(_e483, _e496, _e509, 1f), _e557)) + (abs(_e564) * 0.0000009536743f));
    let _e572 = uniform_struct_0_0_.f3_;
    let _e579 = uniform_struct_0_0_.f3_.w;
    let _e584 = ((_e524 + dot(vec4<f32>(_e483, _e496, _e509, 1f), _e572)) + (abs(_e579) * 0.0000009536743f));
    let _e587 = uniform_struct_0_0_.f4_;
    let _e594 = uniform_struct_0_0_.f4_.w;
    let _e599 = ((_e524 + dot(vec4<f32>(_e483, _e496, _e509, 1f), _e587)) + (abs(_e594) * 0.0000009536743f));
    let _e602 = uniform_struct_0_0_.f5_;
    let _e609 = uniform_struct_0_0_.f5_.w;
    let _e614 = ((_e524 + dot(vec4<f32>(_e483, _e496, _e509, 1f), _e602)) + (abs(_e609) * 0.0000009536743f));
    let _e616 = select(_e539, _e554, (_e554 < _e539));
    let _e618 = select(_e569, _e584, (_e584 < _e569));
    let _e620 = select(_e616, _e618, (_e618 < _e616));
    let _e622 = select(_e599, _e614, (_e614 < _e599));
    if (_e416 | (select(_e620, _e622, (_e622 < _e620)) < 0f)) {
        return;
    }
    let _e628 = (_e27 - _e169);
    let _e629 = (_e31 - _e174);
    let _e630 = (_e35 - _e179);
    let _e633 = ((_e144 * _e164) - (_e149 * _e159));
    let _e636 = ((_e149 * _e154) - (_e139 * _e164));
    let _e639 = ((_e139 * _e159) - (_e144 * _e154));
    let _e662 = ((_e134 * _e639) + ((_e124 * _e633) + (_e129 * _e636)));
    let _e667 = select(0f, 1f, (_e662 > 0f));
    let _e672 = (_e667 / select(_e662, 0.000000000000000000000000000000000000011754944f, (_e662 < 0.000000000000000000000000000000000000011754944f)));
    let _e679 = (_e421 - ((((_e633 * _e628) + (_e636 * _e629)) + (_e639 * _e630)) * _e672));
    let _e686 = (_e426 - ((((((_e134 * _e159) - (_e129 * _e164)) * _e628) + (((_e124 * _e164) - (_e134 * _e154)) * _e629)) + (((_e129 * _e154) - (_e124 * _e159)) * _e630)) * _e672));
    let _e693 = (_e431 - ((((((_e129 * _e149) - (_e134 * _e144)) * _e628) + (((_e134 * _e139) - (_e124 * _e149)) * _e629)) + (((_e124 * _e144) - (_e129 * _e139)) * _e630)) * _e672));
    let _e699 = sqrt((((_e679 * _e679) + (_e686 * _e686)) + (_e693 * _e693)));
    let _e711 = (((((_e679 * _e441) + (_e686 * _e446)) + (_e693 * _e451)) - (_e436 + (_e456 * _e699))) - ((_e436 + _e699) * 0.0078125f));
    let _e712 = (_e667 * _e711);
    if ((select(_e712, _e711, (_e711 < _e712)) * f32(_e22)) > 0f) {
        return;
    }
    let _e719 = (_e436 * sqrt(_e475));
    let _e726 = (((abs(_e478) + abs(_e479)) + abs(_e480)) + abs(_e169));
    let _e733 = (((abs(_e491) + abs(_e492)) + abs(_e493)) + abs(_e174));
    let _e740 = (((abs(_e504) + abs(_e505)) + abs(_e506)) + abs(_e179));
    let _e748 = ((_e719 + (_e719 * 0.00390625f)) + (((_e726 + _e733) + _e740) * 0.0000009536743f));
    let _e754 = (_e57 + ((_e53 * _e509) + ((_e45 * _e483) + (_e49 * _e496))));
    let _e763 = (_e748 * 3f);
    let _e765 = (_e726 + _e763);
    let _e768 = (_e733 + _e763);
    let _e772 = (_e740 + _e763);
    let _e782 = (_e73 + ((_e69 * _e509) + ((_e61 * _e483) + (_e65 * _e496))));
    let _e805 = (_e89 + ((_e85 * _e509) + ((_e77 * _e483) + (_e81 * _e496))));
    let _e828 = ((((abs(_e57) + ((abs(_e53) * _e772) + ((abs(_e45) * _e765) + (abs(_e49) * _e768)))) + (abs(_e73) + (((_e765 * abs(_e61)) + (_e768 * abs(_e65))) + (_e772 * abs(_e69))))) + ((abs(_e89) + (((_e765 * abs(_e77)) + (_e768 * abs(_e81))) + (_e772 * abs(_e85)))) * 2f)) * 0.0000009536743f);
    let _e829 = ((sqrt((((_e45 * _e45) + (_e49 * _e49)) + (_e53 * _e53))) * _e748) + _e828);
    let _e830 = ((_e748 * sqrt((((_e61 * _e61) + (_e65 * _e65)) + (_e69 * _e69)))) + _e828);
    let _e831 = ((_e748 * sqrt((((_e77 * _e77) + (_e81 * _e81)) + (_e85 * _e85)))) + _e828);
    let _e832 = (_e805 - _e831);
    let _e833 = (_e805 + _e831);
    let _e834 = (_e754 - _e829);
    let _e835 = (_e754 + _e829);
    let _e845 = (_e100 + (_e100 * (_e834 / select(_e833, _e832, (_e834 < 0f)))));
    let _e847 = (_e100 + (_e100 * (_e835 / select(_e833, _e832, (_e835 > 0f)))));
    let _e854 = (((abs(_e845) + abs(_e847)) * 0.0000009536743f) + 0.0625f);
    let _e863 = (ceil(((_e845 - _e854) + -0.5f)) - floor(((_e854 + _e847) + -0.5f)));
    let _e864 = (_e782 - _e830);
    let _e865 = (_e782 + _e830);
    let _e875 = (_e97 + (_e97 * (_e864 / select(_e833, _e832, (_e864 < 0f)))));
    let _e877 = (_e97 + (_e97 * (_e865 / select(_e833, _e832, (_e865 > 0f)))));
    let _e884 = (((abs(_e875) + abs(_e877)) * 0.0000009536743f) + 0.0625f);
    let _e893 = (ceil(((_e875 - _e884) + -0.5f)) - floor(((_e884 + _e877) + -0.5f)));
    if ((select(1f, 0f, (_e38 == 0u)) * select(0f, select(_e863, _e893, (_e893 > _e863)), (_e832 > 0.000001f))) > 0f) {
        return;
    }
    let _e910 = atomicAdd((&atomic_storage_0_6_[((_e119 * 5u) + 1u)]), 1u);
    storage_0_7_[(_e910 + (_e119 * _e19))] = _e118;
    return;
}

@compute @workgroup_size(64, 1, 1)
fn cs_main_meshlet_args(@builtin(global_invocation_id) global_invocation_id_1: vec3<u32>) {
    let _e4 = uniform_struct_0_0_.f8_;
    let _e7 = uniform_struct_0_0_.f9_;
    let _e10 = uniform_struct_0_0_.f10_;
    let _e13 = uniform_struct_0_0_.f11_;
    let _e16 = uniform_struct_0_0_.f14_;
    let _e19 = uniform_struct_0_0_.f15_;
    let _e22 = uniform_struct_0_0_.f16_;
    if (global_invocation_id_1.x < _e13) {
        let _e24 = (_e10 + global_invocation_id_1.x);
        let _e26 = (_e24 * 5u);
        let _e28 = (_e26 + 1u);
        let _e30 = (_e26 + 4u);
        let _e34 = atomicAdd((&atomic_storage_0_6_[_e28]), 0u);
        let _e39 = atomicAdd((&atomic_storage_0_6_[_e28]), (0u - _e34));
        let _e43 = atomicAdd((&atomic_storage_0_6_[_e30]), 0u);
        let _e48 = atomicAdd((&atomic_storage_0_6_[_e30]), ((_e22 * _e24) - _e43));
    }
    if (global_invocation_id_1.x == 0u) {
    } else {
        return;
    }
    let _e53 = storage_0_3_[_e4];
    let _e54 = min(_e53, _e7);
    let _e67 = (_e16 * 3u);
    storage_0_8_[_e67] = min(((_e54 >> 6u) + select(0u, 1u, ((_e54 & 63u) != 0u))), _e19);
    storage_0_8_[(_e67 + 1u)] = _e13;
    storage_0_8_[(_e67 + 2u)] = 1u;
    return;
}

@compute @workgroup_size(64, 1, 1)
fn cs_main_meshlet_early(@builtin(global_invocation_id) global_invocation_id_2: vec3<u32>) {
    var depth_u002e_sroa_u002e_0_u002e_0_: f32;
    var depth_u002e_sroa_u002e_0_u002e_1_: f32;
    var far_u002e_sroa_u002e_0_u002e_1_: f32;
    var far_u002e_sroa_u002e_0_u002e_1_u002e_lcssa: f32;
    var far_u002e_sroa_u002e_0_u002e_2_: f32;
    var far_u002e_sroa_u002e_0_u002e_2_u002e_lcssa: f32;
    var far_u002e_sroa_u002e_0_u002e_3_: f32;
    var first_x_u002e_sroa_u002e_0_u002e_0_: u32;
    var first_x_u002e_sroa_u002e_0_u002e_1_: u32;
    var first_y_u002e_sroa_u002e_0_u002e_0_: u32;
    var first_y_u002e_sroa_u002e_0_u002e_1_: u32;
    var first_y_u002e_sroa_u002e_0_u002e_2_: u32;
    var height_u002e_sroa_u002e_0_u002e_1_: u32;
    var height_u002e_sroa_u002e_0_u002e_2_: u32;
    var last_x_u002e_sroa_u002e_0_u002e_0_: u32;
    var last_x_u002e_sroa_u002e_0_u002e_1_: u32;
    var last_y_u002e_sroa_u002e_0_u002e_0_: u32;
    var last_y_u002e_sroa_u002e_0_u002e_1_: u32;
    var level_u002e_sroa_u002e_0_u002e_0_: u32;
    var level_u002e_sroa_u002e_0_u002e_1_: u32;
    var lod_miss_u002e_sroa_u002e_0_u002e_0_1: bool;
    var near_max_u002e_sroa_u002e_0_u002e_8_: f32;
    var offset_u002e_sroa_u002e_0_u002e_0_: u32;
    var offset_u002e_sroa_u002e_0_u002e_1_: u32;
    var out_u002e_far_u002e_sroa_u002e_0_u002e_2_u002e_lcssa: f32;
    var out_u002e_far_u002e_sroa_u002e_0_u002e_3_: f32;
    var out_u002e_first_x_u002e_sroa_u002e_0_u002e_1_: u32;
    var out_u002e_first_y_u002e_sroa_u002e_0_u002e_2_: u32;
    var out_u002e_last_x_u002e_sroa_u002e_0_u002e_1_: u32;
    var out_u002e_last_y_u002e_sroa_u002e_0_u002e_1_: u32;
    var out_u002e_offset_u002e_sroa_u002e_0_u002e_1_: u32;
    var out_u002e_width_u002e_sroa_u002e_0_u002e_2_: u32;
    var step_u002e_sroa_u002e_0_u002e_0_: u32;
    var tx_u002e_sroa_u002e_0_u002e_0_: u32;
    var width_u002e_sroa_u002e_0_u002e_1_: u32;
    var width_u002e_sroa_u002e_0_u002e_2_: u32;

    let _e4 = uniform_struct_0_4_.f7_;
    let _e7 = uniform_struct_0_4_.f8_;
    let _e10 = uniform_struct_0_0_.f7_;
    let _e13 = uniform_struct_0_0_.f8_;
    let _e16 = uniform_struct_0_0_.f9_;
    let _e19 = uniform_struct_0_0_.f10_;
    let _e22 = uniform_struct_0_0_.f11_;
    let _e25 = uniform_struct_0_0_.f12_;
    let _e28 = uniform_struct_0_0_.f13_;
    let _e33 = uniform_struct_0_0_.f6_.x;
    let _e37 = uniform_struct_0_0_.f6_.y;
    let _e41 = uniform_struct_0_0_.f6_.z;
    let _e44 = uniform_struct_0_0_.f17_;
    let _e47 = uniform_struct_0_0_.f18_;
    let _e51 = uniform_struct_0_0_.f23_.x;
    let _e55 = uniform_struct_0_0_.f24_.x;
    let _e59 = uniform_struct_0_0_.f25_.x;
    let _e63 = uniform_struct_0_0_.f26_.x;
    let _e67 = uniform_struct_0_0_.f23_.y;
    let _e71 = uniform_struct_0_0_.f24_.y;
    let _e75 = uniform_struct_0_0_.f25_.y;
    let _e79 = uniform_struct_0_0_.f26_.y;
    let _e83 = uniform_struct_0_0_.f23_.w;
    let _e87 = uniform_struct_0_0_.f24_.w;
    let _e91 = uniform_struct_0_0_.f25_.w;
    let _e95 = uniform_struct_0_0_.f26_.w;
    let _e103 = (f32(_e47) * 0.5f);
    let _e106 = (f32(_e44) * 0.5f);
    let _e109 = uniform_struct_0_0_.f19_;
    let _e112 = uniform_struct_0_0_.f20_;
    if (global_invocation_id_2.y < _e22) {
    } else {
        return;
    }
    let _e117 = storage_0_3_[_e13];
    if ((global_invocation_id_2.x >= _e16) | (global_invocation_id_2.x >= _e117)) {
        return;
    }
    let _e124 = storage_0_2_[(_e10 + global_invocation_id_2.x)];
    let _e125 = (global_invocation_id_2.y + _e19);
    let _e127 = (_e124 * 52u);
    let _e130 = storage_0_1_[_e127];
    let _e135 = storage_0_1_[(_e127 | 1u)];
    let _e140 = storage_0_1_[(_e127 | 2u)];
    let _e145 = storage_0_1_[(_e127 + 4u)];
    let _e150 = storage_0_1_[(_e127 + 5u)];
    let _e155 = storage_0_1_[(_e127 + 6u)];
    let _e160 = storage_0_1_[(_e127 + 8u)];
    let _e165 = storage_0_1_[(_e127 + 9u)];
    let _e170 = storage_0_1_[(_e127 + 10u)];
    let _e175 = storage_0_1_[(_e127 + 12u)];
    let _e180 = storage_0_1_[(_e127 + 13u)];
    let _e185 = storage_0_1_[(_e127 + 14u)];
    if (_e109 == 0u) {
        lod_miss_u002e_sroa_u002e_0_u002e_0_1 = false;
    } else {
        let _e192 = ((_e125 * 12u) + _e109);
        let _e199 = storage_0_5_[_e192];
        let _e204 = storage_0_5_[(_e192 + 1u)];
        let _e209 = storage_0_5_[(_e192 + 2u)];
        let _e212 = storage_0_5_[(_e192 + 3u)];
        let _e215 = storage_0_5_[(_e192 + 8u)];
        let _e224 = storage_0_5_[(_e192 + 4u)];
        let _e229 = storage_0_5_[(_e192 + 5u)];
        let _e234 = storage_0_5_[(_e192 + 6u)];
        let _e237 = storage_0_5_[(_e192 + 7u)];
        let _e240 = storage_0_5_[(_e192 + 9u)];
        let _e245 = (((_e130 * _e130) + (_e135 * _e135)) + (_e140 * _e140));
        let _e250 = (((_e145 * _e145) + (_e150 * _e150)) + (_e155 * _e155));
        let _e252 = select(_e245, _e250, (_e250 > _e245));
        let _e257 = (((_e160 * _e160) + (_e165 * _e165)) + (_e170 * _e170));
        let _e260 = sqrt(select(_e252, _e257, (_e257 > _e252)));
        let _e261 = (_e130 * _e199);
        let _e262 = (_e145 * _e204);
        let _e263 = (_e160 * _e209);
        let _e267 = ((_e175 + ((_e261 + _e262) + _e263)) - _e33);
        let _e277 = (_e135 * _e199);
        let _e278 = (_e150 * _e204);
        let _e279 = (_e165 * _e209);
        let _e283 = ((_e180 + ((_e277 + _e278) + _e279)) - _e37);
        let _e293 = (_e140 * _e199);
        let _e294 = (_e155 * _e204);
        let _e295 = (_e170 * _e209);
        let _e299 = ((_e185 + ((_e293 + _e294) + _e295)) - _e41);
        let _e314 = sqrt(((_e299 * _e299) + ((_e267 * _e267) + (_e283 * _e283))));
        let _e315 = (_e212 * _e260);
        let _e338 = (_e130 * _e224);
        let _e339 = (_e145 * _e229);
        let _e340 = (_e160 * _e234);
        let _e344 = ((_e175 + ((_e338 + _e339) + _e340)) - _e33);
        let _e354 = (_e135 * _e224);
        let _e355 = (_e150 * _e229);
        let _e356 = (_e165 * _e234);
        let _e360 = ((_e180 + ((_e354 + _e355) + _e356)) - _e37);
        let _e370 = (_e140 * _e224);
        let _e371 = (_e155 * _e229);
        let _e372 = (_e170 * _e234);
        let _e376 = ((_e185 + ((_e370 + _e371) + _e372)) - _e41);
        let _e391 = sqrt(((_e376 * _e376) + ((_e344 * _e344) + (_e360 * _e360))));
        let _e392 = (_e237 * _e260);
        lod_miss_u002e_sroa_u002e_0_u002e_0_1 = ((select(0f, 1f, select(((((_e112 * (_e215 * _e260)) * 0.9999962f) - (_e314 - _e315)) > ((((((abs(_e293) + abs(_e294)) + abs(_e295)) + abs(_e185)) + abs(_e41)) + (((((abs(_e277) + abs(_e278)) + abs(_e279)) + abs(_e180)) + abs(_e37)) + (((((abs(_e261) + abs(_e262)) + abs(_e263)) + abs(_e175)) + abs(_e33)) + (_e315 + _e314)))) * 0.0000038146973f)), (_e215 < 0f), !((_e215 > 0f)))) + select(1f, 0f, select((((((_e112 * (_e240 * _e260)) * 1.0000038f) - (_e391 - _e392)) + ((((((abs(_e370) + abs(_e371)) + abs(_e372)) + abs(_e185)) + abs(_e41)) + (((((abs(_e354) + abs(_e355)) + abs(_e356)) + abs(_e180)) + abs(_e37)) + (((((abs(_e338) + abs(_e339)) + abs(_e340)) + abs(_e175)) + abs(_e33)) + (_e392 + _e391)))) * 0.0000038146973f)) > 0f), (_e240 < 0f), !((_e240 > 0f))))) > 0f);
    }
    let _e422 = lod_miss_u002e_sroa_u002e_0_u002e_0_1;
    let _e424 = (_e125 << 3u);
    let _e427 = storage_0_5_[_e424];
    let _e432 = storage_0_5_[(_e424 | 1u)];
    let _e437 = storage_0_5_[(_e424 | 2u)];
    let _e442 = storage_0_5_[(_e424 | 3u)];
    let _e447 = storage_0_5_[(_e424 | 4u)];
    let _e452 = storage_0_5_[(_e424 | 5u)];
    let _e457 = storage_0_5_[(_e424 | 6u)];
    let _e462 = storage_0_5_[(_e424 | 7u)];
    let _e467 = (((_e130 * _e130) + (_e135 * _e135)) + (_e140 * _e140));
    let _e472 = (((_e145 * _e145) + (_e150 * _e150)) + (_e155 * _e155));
    let _e477 = (((_e160 * _e160) + (_e165 * _e165)) + (_e170 * _e170));
    let _e479 = select(_e467, _e472, (_e472 > _e467));
    let _e481 = select(_e479, _e477, (_e477 > _e479));
    let _e483 = (_e442 * sqrt(_e481));
    let _e484 = (_e130 * _e427);
    let _e485 = (_e145 * _e432);
    let _e486 = (_e160 * _e437);
    let _e489 = (_e175 + ((_e484 + _e485) + _e486));
    let _e497 = (_e135 * _e427);
    let _e498 = (_e150 * _e432);
    let _e499 = (_e165 * _e437);
    let _e502 = (_e180 + ((_e497 + _e498) + _e499));
    let _e510 = (_e140 * _e427);
    let _e511 = (_e155 * _e432);
    let _e512 = (_e170 * _e437);
    let _e515 = (_e185 + ((_e510 + _e511) + _e512));
    let _e530 = ((_e483 + (_e483 * 0.00390625f)) + ((((((abs(_e484) + abs(_e485)) + abs(_e486)) + abs(_e175)) + (((abs(_e497) + abs(_e498)) + abs(_e499)) + abs(_e180))) + (((abs(_e510) + abs(_e511)) + abs(_e512)) + abs(_e185))) * 0.0000009536743f));
    let _e533 = uniform_struct_0_0_.f0_;
    let _e540 = uniform_struct_0_0_.f0_.w;
    let _e545 = ((abs(_e540) * 0.0000009536743f) + (dot(vec4<f32>(_e489, _e502, _e515, 1f), _e533) + _e530));
    let _e548 = uniform_struct_0_0_.f1_;
    let _e555 = uniform_struct_0_0_.f1_.w;
    let _e560 = ((dot(vec4<f32>(_e489, _e502, _e515, 1f), _e548) + _e530) + (abs(_e555) * 0.0000009536743f));
    let _e563 = uniform_struct_0_0_.f2_;
    let _e570 = uniform_struct_0_0_.f2_.w;
    let _e575 = ((_e530 + dot(vec4<f32>(_e489, _e502, _e515, 1f), _e563)) + (abs(_e570) * 0.0000009536743f));
    let _e578 = uniform_struct_0_0_.f3_;
    let _e585 = uniform_struct_0_0_.f3_.w;
    let _e590 = ((_e530 + dot(vec4<f32>(_e489, _e502, _e515, 1f), _e578)) + (abs(_e585) * 0.0000009536743f));
    let _e593 = uniform_struct_0_0_.f4_;
    let _e600 = uniform_struct_0_0_.f4_.w;
    let _e605 = ((_e530 + dot(vec4<f32>(_e489, _e502, _e515, 1f), _e593)) + (abs(_e600) * 0.0000009536743f));
    let _e608 = uniform_struct_0_0_.f5_;
    let _e615 = uniform_struct_0_0_.f5_.w;
    let _e620 = ((_e530 + dot(vec4<f32>(_e489, _e502, _e515, 1f), _e608)) + (abs(_e615) * 0.0000009536743f));
    let _e622 = select(_e545, _e560, (_e560 < _e545));
    let _e624 = select(_e575, _e590, (_e590 < _e575));
    let _e626 = select(_e622, _e624, (_e624 < _e622));
    let _e628 = select(_e605, _e620, (_e620 < _e605));
    if (_e422 | (select(_e626, _e628, (_e628 < _e626)) < 0f)) {
        return;
    }
    let _e634 = (_e33 - _e175);
    let _e635 = (_e37 - _e180);
    let _e636 = (_e41 - _e185);
    let _e639 = ((_e150 * _e170) - (_e155 * _e165));
    let _e642 = ((_e155 * _e160) - (_e145 * _e170));
    let _e645 = ((_e145 * _e165) - (_e150 * _e160));
    let _e668 = ((_e140 * _e645) + ((_e130 * _e639) + (_e135 * _e642)));
    let _e673 = select(0f, 1f, (_e668 > 0f));
    let _e678 = (_e673 / select(_e668, 0.000000000000000000000000000000000000011754944f, (_e668 < 0.000000000000000000000000000000000000011754944f)));
    let _e685 = (_e427 - ((((_e639 * _e634) + (_e642 * _e635)) + (_e645 * _e636)) * _e678));
    let _e692 = (_e432 - ((((((_e140 * _e165) - (_e135 * _e170)) * _e634) + (((_e130 * _e170) - (_e140 * _e160)) * _e635)) + (((_e135 * _e160) - (_e130 * _e165)) * _e636)) * _e678));
    let _e699 = (_e437 - ((((((_e135 * _e155) - (_e140 * _e150)) * _e634) + (((_e140 * _e145) - (_e130 * _e155)) * _e635)) + (((_e130 * _e150) - (_e135 * _e145)) * _e636)) * _e678));
    let _e705 = sqrt((((_e685 * _e685) + (_e692 * _e692)) + (_e699 * _e699)));
    let _e717 = (((((_e685 * _e447) + (_e692 * _e452)) + (_e699 * _e457)) - (_e442 + (_e462 * _e705))) - ((_e442 + _e705) * 0.0078125f));
    let _e718 = (_e673 * _e717);
    if ((select(_e718, _e717, (_e717 < _e718)) * f32(_e28)) > 0f) {
        return;
    }
    let _e725 = (_e442 * sqrt(_e481));
    let _e732 = (((abs(_e484) + abs(_e485)) + abs(_e486)) + abs(_e175));
    let _e739 = (((abs(_e497) + abs(_e498)) + abs(_e499)) + abs(_e180));
    let _e746 = (((abs(_e510) + abs(_e511)) + abs(_e512)) + abs(_e185));
    let _e754 = ((_e725 + (_e725 * 0.00390625f)) + (((_e732 + _e739) + _e746) * 0.0000009536743f));
    let _e760 = (_e63 + ((_e59 * _e515) + ((_e51 * _e489) + (_e55 * _e502))));
    let _e769 = (_e754 * 3f);
    let _e771 = (_e732 + _e769);
    let _e774 = (_e739 + _e769);
    let _e778 = (_e746 + _e769);
    let _e788 = (_e79 + ((_e75 * _e515) + ((_e67 * _e489) + (_e71 * _e502))));
    let _e811 = (_e95 + ((_e91 * _e515) + ((_e83 * _e489) + (_e87 * _e502))));
    let _e834 = ((((abs(_e63) + ((abs(_e59) * _e778) + ((abs(_e51) * _e771) + (abs(_e55) * _e774)))) + (abs(_e79) + (((_e771 * abs(_e67)) + (_e774 * abs(_e71))) + (_e778 * abs(_e75))))) + ((abs(_e95) + (((_e771 * abs(_e83)) + (_e774 * abs(_e87))) + (_e778 * abs(_e91)))) * 2f)) * 0.0000009536743f);
    let _e835 = ((sqrt((((_e51 * _e51) + (_e55 * _e55)) + (_e59 * _e59))) * _e754) + _e834);
    let _e836 = ((_e754 * sqrt((((_e67 * _e67) + (_e71 * _e71)) + (_e75 * _e75)))) + _e834);
    let _e837 = ((_e754 * sqrt((((_e83 * _e83) + (_e87 * _e87)) + (_e91 * _e91)))) + _e834);
    let _e838 = (_e811 - _e837);
    let _e839 = (_e811 + _e837);
    let _e840 = (_e760 - _e835);
    let _e841 = (_e760 + _e835);
    let _e851 = (_e106 + (_e106 * (_e840 / select(_e839, _e838, (_e840 < 0f)))));
    let _e853 = (_e106 + (_e106 * (_e841 / select(_e839, _e838, (_e841 > 0f)))));
    let _e860 = (((abs(_e851) + abs(_e853)) * 0.0000009536743f) + 0.0625f);
    let _e869 = (ceil(((_e851 - _e860) + -0.5f)) - floor(((_e860 + _e853) + -0.5f)));
    let _e870 = (_e788 - _e836);
    let _e871 = (_e788 + _e836);
    let _e881 = (_e103 + (_e103 * (_e870 / select(_e839, _e838, (_e870 < 0f)))));
    let _e883 = (_e103 + (_e103 * (_e871 / select(_e839, _e838, (_e871 > 0f)))));
    let _e890 = (((abs(_e881) + abs(_e883)) * 0.0000009536743f) + 0.0625f);
    let _e899 = (ceil(((_e881 - _e890) + -0.5f)) - floor(((_e890 + _e883) + -0.5f)));
    if ((select(1f, 0f, (_e44 == 0u)) * select(0f, select(_e869, _e899, (_e899 > _e869)), (_e838 > 0.000001f))) > 0f) {
        return;
    }
    let _e910 = (_e442 * sqrt(_e481));
    let _e939 = ((_e910 + (_e910 * 0.00390625f)) + ((((((abs(_e484) + abs(_e485)) + abs(_e486)) + abs(_e175)) + (((abs(_e497) + abs(_e498)) + abs(_e499)) + abs(_e180))) + (((abs(_e510) + abs(_e511)) + abs(_e512)) + abs(_e185))) * 0.0000009536743f));
    if !((_e939 >= 0f)) {
        let _e950 = atomicAdd((&atomic_storage_0_6_[((_e125 * 5u) + 1u)]), 1u);
        storage_0_7_[(_e950 + (_e125 * _e25))] = _e124;
    } else {
        let _e957 = uniform_struct_0_4_.f6_;
        if ((_e957 & 65535u) == 0u) {
            let _e969 = atomicAdd((&atomic_storage_0_6_[((_e125 * 5u) + 1u)]), 1u);
            storage_0_7_[(_e969 + (_e125 * _e25))] = _e124;
        } else {
            let _e974 = (_e489 - _e939);
            let _e975 = (_e489 + _e939);
            let _e976 = (_e502 - _e939);
            let _e977 = (_e502 + _e939);
            let _e978 = (_e515 - _e939);
            let _e979 = (_e515 + _e939);
            let _e983 = uniform_struct_0_4_.f0_.w;
            let _e988 = uniform_struct_0_4_.f1_.w;
            let _e994 = uniform_struct_0_4_.f2_.w;
            let _e1000 = uniform_struct_0_4_.f3_.w;
            let _e1001 = (_e1000 + (((_e974 * _e983) + (_e976 * _e988)) + (_e978 * _e994)));
            if (_e1001 > 0.000001f) {
                let _e1007 = uniform_struct_0_4_.f0_.x;
                let _e1011 = uniform_struct_0_4_.f1_.x;
                let _e1015 = uniform_struct_0_4_.f2_.x;
                let _e1019 = uniform_struct_0_4_.f3_.x;
                let _e1023 = uniform_struct_0_4_.f0_.y;
                let _e1027 = uniform_struct_0_4_.f1_.y;
                let _e1031 = uniform_struct_0_4_.f2_.y;
                let _e1035 = uniform_struct_0_4_.f3_.y;
                let _e1039 = uniform_struct_0_4_.f0_.z;
                let _e1043 = uniform_struct_0_4_.f1_.z;
                let _e1047 = uniform_struct_0_4_.f2_.z;
                let _e1051 = uniform_struct_0_4_.f3_.z;
                let _e1055 = uniform_struct_0_4_.f0_.w;
                let _e1060 = uniform_struct_0_4_.f1_.w;
                let _e1066 = uniform_struct_0_4_.f2_.w;
                let _e1072 = uniform_struct_0_4_.f3_.w;
                let _e1073 = (_e1072 + (((_e975 * _e1055) + (_e976 * _e1060)) + (_e978 * _e1066)));
                if (_e1073 > 0.000001f) {
                    let _e1079 = uniform_struct_0_4_.f0_.x;
                    let _e1083 = uniform_struct_0_4_.f1_.x;
                    let _e1087 = uniform_struct_0_4_.f2_.x;
                    let _e1091 = uniform_struct_0_4_.f3_.x;
                    let _e1095 = uniform_struct_0_4_.f0_.y;
                    let _e1099 = uniform_struct_0_4_.f1_.y;
                    let _e1103 = uniform_struct_0_4_.f2_.y;
                    let _e1107 = uniform_struct_0_4_.f3_.y;
                    let _e1111 = uniform_struct_0_4_.f0_.z;
                    let _e1115 = uniform_struct_0_4_.f1_.z;
                    let _e1119 = uniform_struct_0_4_.f2_.z;
                    let _e1123 = uniform_struct_0_4_.f3_.z;
                    let _e1127 = uniform_struct_0_4_.f0_.w;
                    let _e1132 = uniform_struct_0_4_.f1_.w;
                    let _e1138 = uniform_struct_0_4_.f2_.w;
                    let _e1144 = uniform_struct_0_4_.f3_.w;
                    let _e1145 = (_e1144 + (((_e974 * _e1127) + (_e977 * _e1132)) + (_e978 * _e1138)));
                    if (_e1145 > 0.000001f) {
                        let _e1151 = uniform_struct_0_4_.f0_.x;
                        let _e1155 = uniform_struct_0_4_.f1_.x;
                        let _e1159 = uniform_struct_0_4_.f2_.x;
                        let _e1163 = uniform_struct_0_4_.f3_.x;
                        let _e1167 = uniform_struct_0_4_.f0_.y;
                        let _e1171 = uniform_struct_0_4_.f1_.y;
                        let _e1175 = uniform_struct_0_4_.f2_.y;
                        let _e1179 = uniform_struct_0_4_.f3_.y;
                        let _e1183 = uniform_struct_0_4_.f0_.z;
                        let _e1187 = uniform_struct_0_4_.f1_.z;
                        let _e1191 = uniform_struct_0_4_.f2_.z;
                        let _e1195 = uniform_struct_0_4_.f3_.z;
                        let _e1199 = uniform_struct_0_4_.f0_.w;
                        let _e1204 = uniform_struct_0_4_.f1_.w;
                        let _e1210 = uniform_struct_0_4_.f2_.w;
                        let _e1216 = uniform_struct_0_4_.f3_.w;
                        let _e1217 = (_e1216 + (((_e975 * _e1199) + (_e977 * _e1204)) + (_e978 * _e1210)));
                        if (_e1217 > 0.000001f) {
                            let _e1223 = uniform_struct_0_4_.f0_.x;
                            let _e1227 = uniform_struct_0_4_.f1_.x;
                            let _e1231 = uniform_struct_0_4_.f2_.x;
                            let _e1235 = uniform_struct_0_4_.f3_.x;
                            let _e1239 = uniform_struct_0_4_.f0_.y;
                            let _e1243 = uniform_struct_0_4_.f1_.y;
                            let _e1247 = uniform_struct_0_4_.f2_.y;
                            let _e1251 = uniform_struct_0_4_.f3_.y;
                            let _e1255 = uniform_struct_0_4_.f0_.z;
                            let _e1259 = uniform_struct_0_4_.f1_.z;
                            let _e1263 = uniform_struct_0_4_.f2_.z;
                            let _e1267 = uniform_struct_0_4_.f3_.z;
                            let _e1271 = uniform_struct_0_4_.f0_.w;
                            let _e1276 = uniform_struct_0_4_.f1_.w;
                            let _e1282 = uniform_struct_0_4_.f2_.w;
                            let _e1288 = uniform_struct_0_4_.f3_.w;
                            let _e1289 = (_e1288 + (((_e974 * _e1271) + (_e976 * _e1276)) + (_e979 * _e1282)));
                            if (_e1289 > 0.000001f) {
                                let _e1295 = uniform_struct_0_4_.f0_.x;
                                let _e1299 = uniform_struct_0_4_.f1_.x;
                                let _e1303 = uniform_struct_0_4_.f2_.x;
                                let _e1307 = uniform_struct_0_4_.f3_.x;
                                let _e1311 = uniform_struct_0_4_.f0_.y;
                                let _e1315 = uniform_struct_0_4_.f1_.y;
                                let _e1319 = uniform_struct_0_4_.f2_.y;
                                let _e1323 = uniform_struct_0_4_.f3_.y;
                                let _e1327 = uniform_struct_0_4_.f0_.z;
                                let _e1331 = uniform_struct_0_4_.f1_.z;
                                let _e1335 = uniform_struct_0_4_.f2_.z;
                                let _e1339 = uniform_struct_0_4_.f3_.z;
                                let _e1343 = uniform_struct_0_4_.f0_.w;
                                let _e1348 = uniform_struct_0_4_.f1_.w;
                                let _e1354 = uniform_struct_0_4_.f2_.w;
                                let _e1360 = uniform_struct_0_4_.f3_.w;
                                let _e1361 = (_e1360 + (((_e975 * _e1343) + (_e976 * _e1348)) + (_e979 * _e1354)));
                                if (_e1361 > 0.000001f) {
                                    let _e1367 = uniform_struct_0_4_.f0_.x;
                                    let _e1371 = uniform_struct_0_4_.f1_.x;
                                    let _e1375 = uniform_struct_0_4_.f2_.x;
                                    let _e1379 = uniform_struct_0_4_.f3_.x;
                                    let _e1383 = uniform_struct_0_4_.f0_.y;
                                    let _e1387 = uniform_struct_0_4_.f1_.y;
                                    let _e1391 = uniform_struct_0_4_.f2_.y;
                                    let _e1395 = uniform_struct_0_4_.f3_.y;
                                    let _e1399 = uniform_struct_0_4_.f0_.z;
                                    let _e1403 = uniform_struct_0_4_.f1_.z;
                                    let _e1407 = uniform_struct_0_4_.f2_.z;
                                    let _e1411 = uniform_struct_0_4_.f3_.z;
                                    let _e1415 = uniform_struct_0_4_.f0_.w;
                                    let _e1420 = uniform_struct_0_4_.f1_.w;
                                    let _e1426 = uniform_struct_0_4_.f2_.w;
                                    let _e1432 = uniform_struct_0_4_.f3_.w;
                                    let _e1433 = (_e1432 + (((_e974 * _e1415) + (_e977 * _e1420)) + (_e979 * _e1426)));
                                    if (_e1433 > 0.000001f) {
                                        let _e1439 = uniform_struct_0_4_.f0_.x;
                                        let _e1443 = uniform_struct_0_4_.f1_.x;
                                        let _e1447 = uniform_struct_0_4_.f2_.x;
                                        let _e1451 = uniform_struct_0_4_.f3_.x;
                                        let _e1455 = uniform_struct_0_4_.f0_.y;
                                        let _e1459 = uniform_struct_0_4_.f1_.y;
                                        let _e1463 = uniform_struct_0_4_.f2_.y;
                                        let _e1467 = uniform_struct_0_4_.f3_.y;
                                        let _e1471 = uniform_struct_0_4_.f0_.z;
                                        let _e1475 = uniform_struct_0_4_.f1_.z;
                                        let _e1479 = uniform_struct_0_4_.f2_.z;
                                        let _e1483 = uniform_struct_0_4_.f3_.z;
                                        let _e1487 = uniform_struct_0_4_.f0_.w;
                                        let _e1492 = uniform_struct_0_4_.f1_.w;
                                        let _e1498 = uniform_struct_0_4_.f2_.w;
                                        let _e1504 = uniform_struct_0_4_.f3_.w;
                                        let _e1505 = (_e1504 + (((_e975 * _e1487) + (_e977 * _e1492)) + (_e979 * _e1498)));
                                        if (_e1505 > 0.000001f) {
                                            let _e1514 = ((_e1483 + (((_e974 * _e1471) + (_e977 * _e1475)) + (_e979 * _e1479))) / _e1433);
                                            let _e1521 = ((_e1411 + (((_e975 * _e1399) + (_e976 * _e1403)) + (_e979 * _e1407))) / _e1361);
                                            let _e1528 = ((_e1339 + (((_e974 * _e1327) + (_e976 * _e1331)) + (_e979 * _e1335))) / _e1289);
                                            let _e1535 = ((_e1267 + (((_e975 * _e1255) + (_e977 * _e1259)) + (_e978 * _e1263))) / _e1217);
                                            let _e1542 = ((_e1195 + (((_e974 * _e1183) + (_e977 * _e1187)) + (_e978 * _e1191))) / _e1145);
                                            let _e1549 = ((_e1123 + (((_e975 * _e1111) + (_e976 * _e1115)) + (_e978 * _e1119))) / _e1073);
                                            let _e1556 = ((_e1051 + (((_e974 * _e1039) + (_e976 * _e1043)) + (_e978 * _e1047))) / _e1001);
                                            let _e1563 = ((_e1467 + (((_e974 * _e1455) + (_e977 * _e1459)) + (_e979 * _e1463))) / _e1433);
                                            let _e1570 = ((_e1395 + (((_e975 * _e1383) + (_e976 * _e1387)) + (_e979 * _e1391))) / _e1361);
                                            let _e1577 = ((_e1323 + (((_e974 * _e1311) + (_e976 * _e1315)) + (_e979 * _e1319))) / _e1289);
                                            let _e1584 = ((_e1251 + (((_e975 * _e1239) + (_e977 * _e1243)) + (_e978 * _e1247))) / _e1217);
                                            let _e1591 = ((_e1179 + (((_e974 * _e1167) + (_e977 * _e1171)) + (_e978 * _e1175))) / _e1145);
                                            let _e1598 = ((_e1107 + (((_e975 * _e1095) + (_e976 * _e1099)) + (_e978 * _e1103))) / _e1073);
                                            let _e1605 = ((_e1035 + (((_e974 * _e1023) + (_e976 * _e1027)) + (_e978 * _e1031))) / _e1001);
                                            let _e1609 = select(-3e38f, _e1605, (_e1605 > -3e38f));
                                            let _e1611 = select(_e1609, _e1598, (_e1598 > _e1609));
                                            let _e1613 = select(_e1611, _e1591, (_e1591 > _e1611));
                                            let _e1615 = select(_e1613, _e1584, (_e1584 > _e1613));
                                            let _e1617 = select(_e1615, _e1577, (_e1577 > _e1615));
                                            let _e1619 = select(_e1617, _e1570, (_e1570 > _e1617));
                                            let _e1621 = select(_e1619, _e1563, (_e1563 > _e1619));
                                            let _e1625 = select(3e38f, _e1605, (_e1605 < 3e38f));
                                            let _e1627 = select(_e1625, _e1598, (_e1598 < _e1625));
                                            let _e1629 = select(_e1627, _e1591, (_e1591 < _e1627));
                                            let _e1631 = select(_e1629, _e1584, (_e1584 < _e1629));
                                            let _e1633 = select(_e1631, _e1577, (_e1577 < _e1631));
                                            let _e1635 = select(_e1633, _e1570, (_e1570 < _e1633));
                                            let _e1637 = select(_e1635, _e1563, (_e1563 < _e1635));
                                            let _e1644 = ((_e1451 + (((_e974 * _e1439) + (_e977 * _e1443)) + (_e979 * _e1447))) / _e1433);
                                            let _e1651 = ((_e1379 + (((_e975 * _e1367) + (_e976 * _e1371)) + (_e979 * _e1375))) / _e1361);
                                            let _e1658 = ((_e1307 + (((_e974 * _e1295) + (_e976 * _e1299)) + (_e979 * _e1303))) / _e1289);
                                            let _e1665 = ((_e1235 + (((_e975 * _e1223) + (_e977 * _e1227)) + (_e978 * _e1231))) / _e1217);
                                            let _e1672 = ((_e1163 + (((_e974 * _e1151) + (_e977 * _e1155)) + (_e978 * _e1159))) / _e1145);
                                            let _e1679 = ((_e1091 + (((_e975 * _e1079) + (_e976 * _e1083)) + (_e978 * _e1087))) / _e1073);
                                            let _e1686 = ((_e1019 + (((_e974 * _e1007) + (_e976 * _e1011)) + (_e978 * _e1015))) / _e1001);
                                            let _e1690 = select(-3e38f, _e1686, (_e1686 > -3e38f));
                                            let _e1692 = select(_e1690, _e1679, (_e1679 > _e1690));
                                            let _e1694 = select(_e1692, _e1672, (_e1672 > _e1692));
                                            let _e1696 = select(_e1694, _e1665, (_e1665 > _e1694));
                                            let _e1698 = select(_e1696, _e1658, (_e1658 > _e1696));
                                            let _e1700 = select(_e1698, _e1651, (_e1651 > _e1698));
                                            let _e1702 = select(_e1700, _e1644, (_e1644 > _e1700));
                                            let _e1706 = select(3e38f, _e1686, (_e1686 < 3e38f));
                                            let _e1708 = select(_e1706, _e1679, (_e1679 < _e1706));
                                            let _e1710 = select(_e1708, _e1672, (_e1672 < _e1708));
                                            let _e1712 = select(_e1710, _e1665, (_e1665 < _e1710));
                                            let _e1714 = select(_e1712, _e1658, (_e1658 < _e1712));
                                            let _e1716 = select(_e1714, _e1651, (_e1651 < _e1714));
                                            let _e1718 = select(_e1716, _e1644, (_e1644 < _e1716));
                                            let _e1722 = uniform_struct_0_4_.f0_.x;
                                            let _e1727 = uniform_struct_0_4_.f1_.x;
                                            let _e1733 = uniform_struct_0_4_.f2_.x;
                                            let _e1739 = uniform_struct_0_4_.f3_.x;
                                            let _e1741 = ((_e1739 + (((_e975 * _e1722) + (_e977 * _e1727)) + (_e979 * _e1733))) / _e1505);
                                            let _e1745 = uniform_struct_0_4_.f0_.y;
                                            let _e1750 = uniform_struct_0_4_.f1_.y;
                                            let _e1756 = uniform_struct_0_4_.f2_.y;
                                            let _e1762 = uniform_struct_0_4_.f3_.y;
                                            let _e1764 = ((_e1762 + (((_e975 * _e1745) + (_e977 * _e1750)) + (_e979 * _e1756))) / _e1505);
                                            let _e1768 = uniform_struct_0_4_.f0_.z;
                                            let _e1773 = uniform_struct_0_4_.f1_.z;
                                            let _e1779 = uniform_struct_0_4_.f2_.z;
                                            let _e1785 = uniform_struct_0_4_.f3_.z;
                                            let _e1787 = ((_e1785 + (((_e975 * _e1768) + (_e977 * _e1773)) + (_e979 * _e1779))) / _e1505);
                                            let _e1789 = select(_e1718, _e1741, (_e1741 < _e1718));
                                            let _e1791 = select(_e1702, _e1741, (_e1741 > _e1702));
                                            let _e1793 = select(_e1637, _e1764, (_e1764 < _e1637));
                                            let _e1795 = select(_e1621, _e1764, (_e1764 > _e1621));
                                            let _e1798 = uniform_struct_0_4_.f6_;
                                            let _e1802 = ((_e1798 & 65536u) == 0u);
                                            if _e1802 {
                                                let _e1806 = select(3e38f, _e1556, (_e1556 < 3e38f));
                                                let _e1808 = select(_e1806, _e1549, (_e1549 < _e1806));
                                                let _e1810 = select(_e1808, _e1542, (_e1542 < _e1808));
                                                let _e1812 = select(_e1810, _e1535, (_e1535 < _e1810));
                                                let _e1814 = select(_e1812, _e1528, (_e1528 < _e1812));
                                                let _e1816 = select(_e1814, _e1521, (_e1521 < _e1814));
                                                let _e1818 = select(_e1816, _e1514, (_e1514 < _e1816));
                                                let _e1820 = select(_e1818, _e1787, (_e1787 < _e1818));
                                                if (_e1820 < 0f) {
                                                    let _e1830 = atomicAdd((&atomic_storage_0_6_[((_e125 * 5u) + 1u)]), 1u);
                                                    storage_0_7_[(_e1830 + (_e125 * _e25))] = _e124;
                                                } else {
                                                    near_max_u002e_sroa_u002e_0_u002e_8_ = _e1820;
                                                    let _e1837 = near_max_u002e_sroa_u002e_0_u002e_8_;
                                                    if select((_e1793 > _e1795), true, (_e1789 > _e1791)) {
                                                        let _e1849 = atomicAdd((&atomic_storage_0_6_[((_e125 * 5u) + 1u)]), 1u);
                                                        storage_0_7_[(_e1849 + (_e125 * _e25))] = _e124;
                                                    } else {
                                                        let _e1856 = uniform_struct_0_4_.f4_;
                                                        let _e1857 = f32(_e1856);
                                                        let _e1860 = uniform_struct_0_4_.f5_;
                                                        let _e1861 = f32(_e1860);
                                                        let _e1871 = (_e1857 + -1f);
                                                        let _e1895 = (_e1861 + -1f);
                                                        let _e1912 = uniform_struct_0_4_.f6_;
                                                        let _e1917 = uniform_struct_0_4_.f4_;
                                                        let _e1923 = uniform_struct_0_4_.f5_;
                                                        offset_u002e_sroa_u002e_0_u002e_0_ = 0u;
                                                        level_u002e_sroa_u002e_0_u002e_0_ = 1u;
                                                        first_x_u002e_sroa_u002e_0_u002e_0_ = (u32(clamp((floor((((_e1789 * 0.5f) + 0.5f) * _e1857)) + -1f), 0f, _e1871)) >> 1u);
                                                        last_x_u002e_sroa_u002e_0_u002e_0_ = (u32(clamp((floor((((_e1791 * 0.5f) + 0.5f) * _e1857)) + 1f), 0f, _e1871)) >> 1u);
                                                        first_y_u002e_sroa_u002e_0_u002e_0_ = (u32(clamp((floor(((0.5f - (_e1795 * 0.5f)) * _e1861)) + -1f), 0f, _e1895)) >> 1u);
                                                        last_y_u002e_sroa_u002e_0_u002e_0_ = (u32(clamp((floor(((0.5f - (_e1793 * 0.5f)) * _e1861)) + 1f), 0f, _e1895)) >> 1u);
                                                        step_u002e_sroa_u002e_0_u002e_0_ = 0u;
                                                        width_u002e_sroa_u002e_0_u002e_1_ = (_e1917 - (_e1917 >> 1u));
                                                        height_u002e_sroa_u002e_0_u002e_1_ = (_e1923 - (_e1923 >> 1u));
                                                        loop {
                                                            let _e1948 = offset_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e1950 = level_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e1952 = first_x_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e1954 = last_x_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e1956 = first_y_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e1958 = last_y_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e1960 = step_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e1962 = width_u002e_sroa_u002e_0_u002e_1_;
                                                            let _e1964 = height_u002e_sroa_u002e_0_u002e_1_;
                                                            if select(false, (_e1950 < (_e1912 & 65535u)), (max((_e1958 - _e1956), (_e1954 - _e1952)) > 3u)) {
                                                                height_u002e_sroa_u002e_0_u002e_2_ = ((_e1964 >> 1u) + (_e1964 & 1u));
                                                                width_u002e_sroa_u002e_0_u002e_2_ = ((_e1962 >> 1u) + (_e1962 & 1u));
                                                                last_y_u002e_sroa_u002e_0_u002e_1_ = (_e1958 >> 1u);
                                                                first_y_u002e_sroa_u002e_0_u002e_2_ = (_e1956 >> 1u);
                                                                last_x_u002e_sroa_u002e_0_u002e_1_ = (_e1954 >> 1u);
                                                                first_x_u002e_sroa_u002e_0_u002e_1_ = (_e1952 >> 1u);
                                                                level_u002e_sroa_u002e_0_u002e_1_ = (_e1950 + 1u);
                                                                offset_u002e_sroa_u002e_0_u002e_1_ = (_e1948 + (_e1962 * _e1964));
                                                            } else {
                                                                height_u002e_sroa_u002e_0_u002e_2_ = _e1964;
                                                                width_u002e_sroa_u002e_0_u002e_2_ = _e1962;
                                                                last_y_u002e_sroa_u002e_0_u002e_1_ = _e1958;
                                                                first_y_u002e_sroa_u002e_0_u002e_2_ = _e1956;
                                                                last_x_u002e_sroa_u002e_0_u002e_1_ = _e1954;
                                                                first_x_u002e_sroa_u002e_0_u002e_1_ = _e1952;
                                                                level_u002e_sroa_u002e_0_u002e_1_ = _e1950;
                                                                offset_u002e_sroa_u002e_0_u002e_1_ = _e1948;
                                                            }
                                                            let _e2012 = height_u002e_sroa_u002e_0_u002e_2_;
                                                            let _e2014 = width_u002e_sroa_u002e_0_u002e_2_;
                                                            out_u002e_width_u002e_sroa_u002e_0_u002e_2_ = _e2014;
                                                            let _e2017 = last_y_u002e_sroa_u002e_0_u002e_1_;
                                                            out_u002e_last_y_u002e_sroa_u002e_0_u002e_1_ = _e2017;
                                                            let _e2020 = first_y_u002e_sroa_u002e_0_u002e_2_;
                                                            out_u002e_first_y_u002e_sroa_u002e_0_u002e_2_ = _e2020;
                                                            let _e2023 = last_x_u002e_sroa_u002e_0_u002e_1_;
                                                            out_u002e_last_x_u002e_sroa_u002e_0_u002e_1_ = _e2023;
                                                            let _e2026 = first_x_u002e_sroa_u002e_0_u002e_1_;
                                                            out_u002e_first_x_u002e_sroa_u002e_0_u002e_1_ = _e2026;
                                                            let _e2029 = level_u002e_sroa_u002e_0_u002e_1_;
                                                            let _e2031 = offset_u002e_sroa_u002e_0_u002e_1_;
                                                            out_u002e_offset_u002e_sroa_u002e_0_u002e_1_ = _e2031;
                                                            let _e2034 = (_e1960 + 1u);
                                                            if (_e2034 == 16u) {
                                                                break;
                                                            } else {
                                                                offset_u002e_sroa_u002e_0_u002e_0_ = _e2031;
                                                                level_u002e_sroa_u002e_0_u002e_0_ = _e2029;
                                                                first_x_u002e_sroa_u002e_0_u002e_0_ = _e2026;
                                                                last_x_u002e_sroa_u002e_0_u002e_0_ = _e2023;
                                                                first_y_u002e_sroa_u002e_0_u002e_0_ = _e2020;
                                                                last_y_u002e_sroa_u002e_0_u002e_0_ = _e2017;
                                                                step_u002e_sroa_u002e_0_u002e_0_ = _e2034;
                                                                width_u002e_sroa_u002e_0_u002e_1_ = _e2014;
                                                                height_u002e_sroa_u002e_0_u002e_1_ = _e2012;
                                                                continue;
                                                            }
                                                        }
                                                        let _e2047 = out_u002e_first_y_u002e_sroa_u002e_0_u002e_2_;
                                                        let _e2049 = out_u002e_last_y_u002e_sroa_u002e_0_u002e_1_;
                                                        let _e2051 = out_u002e_first_x_u002e_sroa_u002e_0_u002e_1_;
                                                        let _e2053 = out_u002e_last_x_u002e_sroa_u002e_0_u002e_1_;
                                                        let _e2055 = out_u002e_width_u002e_sroa_u002e_0_u002e_2_;
                                                        let _e2057 = out_u002e_offset_u002e_sroa_u002e_0_u002e_1_;
                                                        let _e2062 = uniform_struct_0_4_.f6_;
                                                        let _e2066 = ((_e2062 & 65536u) == 0u);
                                                        let _e2069 = select(3e38f, 0f, _e2066);
                                                        if (_e2047 > _e2049) {
                                                            far_u002e_sroa_u002e_0_u002e_1_u002e_lcssa = _e2069;
                                                        } else {
                                                            far_u002e_sroa_u002e_0_u002e_1_ = _e2069;
                                                            first_y_u002e_sroa_u002e_0_u002e_1_ = _e2047;
                                                            loop {
                                                                let _e2076 = far_u002e_sroa_u002e_0_u002e_1_;
                                                                let _e2078 = first_y_u002e_sroa_u002e_0_u002e_1_;
                                                                if (_e2051 > _e2053) {
                                                                    far_u002e_sroa_u002e_0_u002e_2_u002e_lcssa = _e2076;
                                                                } else {
                                                                    far_u002e_sroa_u002e_0_u002e_2_ = _e2076;
                                                                    tx_u002e_sroa_u002e_0_u002e_0_ = _e2051;
                                                                    loop {
                                                                        let _e2085 = far_u002e_sroa_u002e_0_u002e_2_;
                                                                        let _e2087 = tx_u002e_sroa_u002e_0_u002e_0_;
                                                                        let _e2088 = (((_e2078 * _e2055) + _e2057) + _e2087);
                                                                        if (_e2088 < arrayLength((&storage_0_10_))) {
                                                                            let _e2092 = storage_0_10_[_e2088];
                                                                            if _e2066 {
                                                                                depth_u002e_sroa_u002e_0_u002e_0_ = _e2092;
                                                                                let _e2095 = depth_u002e_sroa_u002e_0_u002e_0_;
                                                                                if (_e2095 > _e2085) {
                                                                                    far_u002e_sroa_u002e_0_u002e_3_ = _e2095;
                                                                                } else {
                                                                                    far_u002e_sroa_u002e_0_u002e_3_ = _e2085;
                                                                                }
                                                                            } else {
                                                                                depth_u002e_sroa_u002e_0_u002e_1_ = _e2092;
                                                                                let _e2101 = depth_u002e_sroa_u002e_0_u002e_1_;
                                                                                if (_e2101 < _e2085) {
                                                                                    far_u002e_sroa_u002e_0_u002e_3_ = _e2101;
                                                                                } else {
                                                                                    far_u002e_sroa_u002e_0_u002e_3_ = _e2085;
                                                                                }
                                                                            }
                                                                        } else {
                                                                            if _e2066 {
                                                                                depth_u002e_sroa_u002e_0_u002e_0_ = 3e38f;
                                                                                let _e2108 = depth_u002e_sroa_u002e_0_u002e_0_;
                                                                                if (_e2108 > _e2085) {
                                                                                    far_u002e_sroa_u002e_0_u002e_3_ = _e2108;
                                                                                } else {
                                                                                    far_u002e_sroa_u002e_0_u002e_3_ = _e2085;
                                                                                }
                                                                            } else {
                                                                                depth_u002e_sroa_u002e_0_u002e_1_ = 0f;
                                                                                let _e2115 = depth_u002e_sroa_u002e_0_u002e_1_;
                                                                                if (_e2115 < _e2085) {
                                                                                    far_u002e_sroa_u002e_0_u002e_3_ = _e2115;
                                                                                } else {
                                                                                    far_u002e_sroa_u002e_0_u002e_3_ = _e2085;
                                                                                }
                                                                            }
                                                                        }
                                                                        let _e2120 = far_u002e_sroa_u002e_0_u002e_3_;
                                                                        out_u002e_far_u002e_sroa_u002e_0_u002e_3_ = _e2120;
                                                                        if (_e2087 == _e2053) {
                                                                            far_u002e_sroa_u002e_0_u002e_2_u002e_lcssa = _e2120;
                                                                            break;
                                                                        } else {
                                                                            far_u002e_sroa_u002e_0_u002e_2_ = _e2120;
                                                                            tx_u002e_sroa_u002e_0_u002e_0_ = (_e2087 + 1u);
                                                                            continue;
                                                                        }
                                                                    }
                                                                }
                                                                let _e2133 = far_u002e_sroa_u002e_0_u002e_2_u002e_lcssa;
                                                                out_u002e_far_u002e_sroa_u002e_0_u002e_2_u002e_lcssa = _e2133;
                                                                if (_e2078 == _e2049) {
                                                                    far_u002e_sroa_u002e_0_u002e_1_u002e_lcssa = _e2133;
                                                                    break;
                                                                } else {
                                                                    far_u002e_sroa_u002e_0_u002e_1_ = _e2133;
                                                                    first_y_u002e_sroa_u002e_0_u002e_1_ = (_e2078 + 1u);
                                                                    continue;
                                                                }
                                                            }
                                                        }
                                                        let _e2144 = far_u002e_sroa_u002e_0_u002e_1_u002e_lcssa;
                                                        if select((_e1837 < _e2144), (_e1837 > _e2144), _e1802) {
                                                            let _e2151 = atomicAdd((&atomic_storage_0_6_[_e7]), 1u);
                                                            if (_e2151 < _e4) {
                                                                let _e2154 = (_e2151 << 1u);
                                                                storage_0_9_[_e2154] = _e124;
                                                                storage_0_9_[(_e2154 | 1u)] = _e125;
                                                            } else {
                                                                let _e2168 = atomicAdd((&atomic_storage_0_6_[((_e125 * 5u) + 1u)]), 1u);
                                                                storage_0_7_[(_e2168 + (_e125 * _e25))] = _e124;
                                                            }
                                                        } else {
                                                            let _e2180 = atomicAdd((&atomic_storage_0_6_[((_e125 * 5u) + 1u)]), 1u);
                                                            storage_0_7_[(_e2180 + (_e125 * _e25))] = _e124;
                                                        }
                                                    }
                                                }
                                            } else {
                                                let _e2188 = select(-3e38f, _e1556, (_e1556 > -3e38f));
                                                let _e2190 = select(_e2188, _e1549, (_e1549 > _e2188));
                                                let _e2192 = select(_e2190, _e1542, (_e1542 > _e2190));
                                                let _e2194 = select(_e2192, _e1535, (_e1535 > _e2192));
                                                let _e2196 = select(_e2194, _e1528, (_e1528 > _e2194));
                                                let _e2198 = select(_e2196, _e1521, (_e1521 > _e2196));
                                                let _e2200 = select(_e2198, _e1514, (_e1514 > _e2198));
                                                let _e2202 = select(_e2200, _e1787, (_e1787 > _e2200));
                                                if (_e2202 > 1f) {
                                                    let _e2212 = atomicAdd((&atomic_storage_0_6_[((_e125 * 5u) + 1u)]), 1u);
                                                    storage_0_7_[(_e2212 + (_e125 * _e25))] = _e124;
                                                } else {
                                                    near_max_u002e_sroa_u002e_0_u002e_8_ = _e2202;
                                                    let _e2219 = near_max_u002e_sroa_u002e_0_u002e_8_;
                                                    if select((_e1793 > _e1795), true, (_e1789 > _e1791)) {
                                                        let _e2231 = atomicAdd((&atomic_storage_0_6_[((_e125 * 5u) + 1u)]), 1u);
                                                        storage_0_7_[(_e2231 + (_e125 * _e25))] = _e124;
                                                    } else {
                                                        let _e2238 = uniform_struct_0_4_.f4_;
                                                        let _e2239 = f32(_e2238);
                                                        let _e2242 = uniform_struct_0_4_.f5_;
                                                        let _e2243 = f32(_e2242);
                                                        let _e2253 = (_e2239 + -1f);
                                                        let _e2277 = (_e2243 + -1f);
                                                        let _e2294 = uniform_struct_0_4_.f6_;
                                                        let _e2299 = uniform_struct_0_4_.f4_;
                                                        let _e2305 = uniform_struct_0_4_.f5_;
                                                        offset_u002e_sroa_u002e_0_u002e_0_ = 0u;
                                                        level_u002e_sroa_u002e_0_u002e_0_ = 1u;
                                                        first_x_u002e_sroa_u002e_0_u002e_0_ = (u32(clamp((floor((((_e1789 * 0.5f) + 0.5f) * _e2239)) + -1f), 0f, _e2253)) >> 1u);
                                                        last_x_u002e_sroa_u002e_0_u002e_0_ = (u32(clamp((floor((((_e1791 * 0.5f) + 0.5f) * _e2239)) + 1f), 0f, _e2253)) >> 1u);
                                                        first_y_u002e_sroa_u002e_0_u002e_0_ = (u32(clamp((floor(((0.5f - (_e1795 * 0.5f)) * _e2243)) + -1f), 0f, _e2277)) >> 1u);
                                                        last_y_u002e_sroa_u002e_0_u002e_0_ = (u32(clamp((floor(((0.5f - (_e1793 * 0.5f)) * _e2243)) + 1f), 0f, _e2277)) >> 1u);
                                                        step_u002e_sroa_u002e_0_u002e_0_ = 0u;
                                                        width_u002e_sroa_u002e_0_u002e_1_ = (_e2299 - (_e2299 >> 1u));
                                                        height_u002e_sroa_u002e_0_u002e_1_ = (_e2305 - (_e2305 >> 1u));
                                                        loop {
                                                            let _e2330 = offset_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e2332 = level_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e2334 = first_x_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e2336 = last_x_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e2338 = first_y_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e2340 = last_y_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e2342 = step_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e2344 = width_u002e_sroa_u002e_0_u002e_1_;
                                                            let _e2346 = height_u002e_sroa_u002e_0_u002e_1_;
                                                            if select(false, (_e2332 < (_e2294 & 65535u)), (max((_e2340 - _e2338), (_e2336 - _e2334)) > 3u)) {
                                                                height_u002e_sroa_u002e_0_u002e_2_ = ((_e2346 >> 1u) + (_e2346 & 1u));
                                                                width_u002e_sroa_u002e_0_u002e_2_ = ((_e2344 >> 1u) + (_e2344 & 1u));
                                                                last_y_u002e_sroa_u002e_0_u002e_1_ = (_e2340 >> 1u);
                                                                first_y_u002e_sroa_u002e_0_u002e_2_ = (_e2338 >> 1u);
                                                                last_x_u002e_sroa_u002e_0_u002e_1_ = (_e2336 >> 1u);
                                                                first_x_u002e_sroa_u002e_0_u002e_1_ = (_e2334 >> 1u);
                                                                level_u002e_sroa_u002e_0_u002e_1_ = (_e2332 + 1u);
                                                                offset_u002e_sroa_u002e_0_u002e_1_ = (_e2330 + (_e2344 * _e2346));
                                                            } else {
                                                                height_u002e_sroa_u002e_0_u002e_2_ = _e2346;
                                                                width_u002e_sroa_u002e_0_u002e_2_ = _e2344;
                                                                last_y_u002e_sroa_u002e_0_u002e_1_ = _e2340;
                                                                first_y_u002e_sroa_u002e_0_u002e_2_ = _e2338;
                                                                last_x_u002e_sroa_u002e_0_u002e_1_ = _e2336;
                                                                first_x_u002e_sroa_u002e_0_u002e_1_ = _e2334;
                                                                level_u002e_sroa_u002e_0_u002e_1_ = _e2332;
                                                                offset_u002e_sroa_u002e_0_u002e_1_ = _e2330;
                                                            }
                                                            let _e2394 = height_u002e_sroa_u002e_0_u002e_2_;
                                                            let _e2396 = width_u002e_sroa_u002e_0_u002e_2_;
                                                            out_u002e_width_u002e_sroa_u002e_0_u002e_2_ = _e2396;
                                                            let _e2399 = last_y_u002e_sroa_u002e_0_u002e_1_;
                                                            out_u002e_last_y_u002e_sroa_u002e_0_u002e_1_ = _e2399;
                                                            let _e2402 = first_y_u002e_sroa_u002e_0_u002e_2_;
                                                            out_u002e_first_y_u002e_sroa_u002e_0_u002e_2_ = _e2402;
                                                            let _e2405 = last_x_u002e_sroa_u002e_0_u002e_1_;
                                                            out_u002e_last_x_u002e_sroa_u002e_0_u002e_1_ = _e2405;
                                                            let _e2408 = first_x_u002e_sroa_u002e_0_u002e_1_;
                                                            out_u002e_first_x_u002e_sroa_u002e_0_u002e_1_ = _e2408;
                                                            let _e2411 = level_u002e_sroa_u002e_0_u002e_1_;
                                                            let _e2413 = offset_u002e_sroa_u002e_0_u002e_1_;
                                                            out_u002e_offset_u002e_sroa_u002e_0_u002e_1_ = _e2413;
                                                            let _e2416 = (_e2342 + 1u);
                                                            if (_e2416 == 16u) {
                                                                break;
                                                            } else {
                                                                offset_u002e_sroa_u002e_0_u002e_0_ = _e2413;
                                                                level_u002e_sroa_u002e_0_u002e_0_ = _e2411;
                                                                first_x_u002e_sroa_u002e_0_u002e_0_ = _e2408;
                                                                last_x_u002e_sroa_u002e_0_u002e_0_ = _e2405;
                                                                first_y_u002e_sroa_u002e_0_u002e_0_ = _e2402;
                                                                last_y_u002e_sroa_u002e_0_u002e_0_ = _e2399;
                                                                step_u002e_sroa_u002e_0_u002e_0_ = _e2416;
                                                                width_u002e_sroa_u002e_0_u002e_1_ = _e2396;
                                                                height_u002e_sroa_u002e_0_u002e_1_ = _e2394;
                                                                continue;
                                                            }
                                                        }
                                                        let _e2429 = out_u002e_first_y_u002e_sroa_u002e_0_u002e_2_;
                                                        let _e2431 = out_u002e_last_y_u002e_sroa_u002e_0_u002e_1_;
                                                        let _e2433 = out_u002e_first_x_u002e_sroa_u002e_0_u002e_1_;
                                                        let _e2435 = out_u002e_last_x_u002e_sroa_u002e_0_u002e_1_;
                                                        let _e2439 = out_u002e_width_u002e_sroa_u002e_0_u002e_2_;
                                                        let _e2441 = out_u002e_offset_u002e_sroa_u002e_0_u002e_1_;
                                                        let _e2448 = uniform_struct_0_4_.f6_;
                                                        let _e2452 = ((_e2448 & 65536u) == 0u);
                                                        let _e2455 = select(3e38f, 0f, _e2452);
                                                        if (_e2429 > _e2431) {
                                                            far_u002e_sroa_u002e_0_u002e_1_u002e_lcssa = _e2455;
                                                        } else {
                                                            far_u002e_sroa_u002e_0_u002e_1_ = _e2455;
                                                            first_y_u002e_sroa_u002e_0_u002e_1_ = _e2429;
                                                            loop {
                                                                let _e2462 = far_u002e_sroa_u002e_0_u002e_1_;
                                                                let _e2464 = first_y_u002e_sroa_u002e_0_u002e_1_;
                                                                if (_e2433 > _e2435) {
                                                                    far_u002e_sroa_u002e_0_u002e_2_u002e_lcssa = _e2462;
                                                                } else {
                                                                    far_u002e_sroa_u002e_0_u002e_2_ = _e2462;
                                                                    tx_u002e_sroa_u002e_0_u002e_0_ = _e2433;
                                                                    loop {
                                                                        let _e2471 = far_u002e_sroa_u002e_0_u002e_2_;
                                                                        let _e2473 = tx_u002e_sroa_u002e_0_u002e_0_;
                                                                        let _e2474 = (((_e2464 * _e2439) + _e2441) + _e2473);
                                                                        if (_e2474 < arrayLength((&storage_0_10_))) {
                                                                            let _e2478 = storage_0_10_[_e2474];
                                                                            if _e2452 {
                                                                                depth_u002e_sroa_u002e_0_u002e_0_ = _e2478;
                                                                                let _e2481 = depth_u002e_sroa_u002e_0_u002e_0_;
                                                                                if (_e2481 > _e2471) {
                                                                                    far_u002e_sroa_u002e_0_u002e_3_ = _e2481;
                                                                                } else {
                                                                                    far_u002e_sroa_u002e_0_u002e_3_ = _e2471;
                                                                                }
                                                                            } else {
                                                                                depth_u002e_sroa_u002e_0_u002e_1_ = _e2478;
                                                                                let _e2487 = depth_u002e_sroa_u002e_0_u002e_1_;
                                                                                if (_e2487 < _e2471) {
                                                                                    far_u002e_sroa_u002e_0_u002e_3_ = _e2487;
                                                                                } else {
                                                                                    far_u002e_sroa_u002e_0_u002e_3_ = _e2471;
                                                                                }
                                                                            }
                                                                        } else {
                                                                            if _e2452 {
                                                                                depth_u002e_sroa_u002e_0_u002e_0_ = 3e38f;
                                                                                let _e2494 = depth_u002e_sroa_u002e_0_u002e_0_;
                                                                                if (_e2494 > _e2471) {
                                                                                    far_u002e_sroa_u002e_0_u002e_3_ = _e2494;
                                                                                } else {
                                                                                    far_u002e_sroa_u002e_0_u002e_3_ = _e2471;
                                                                                }
                                                                            } else {
                                                                                depth_u002e_sroa_u002e_0_u002e_1_ = 0f;
                                                                                let _e2501 = depth_u002e_sroa_u002e_0_u002e_1_;
                                                                                if (_e2501 < _e2471) {
                                                                                    far_u002e_sroa_u002e_0_u002e_3_ = _e2501;
                                                                                } else {
                                                                                    far_u002e_sroa_u002e_0_u002e_3_ = _e2471;
                                                                                }
                                                                            }
                                                                        }
                                                                        let _e2506 = far_u002e_sroa_u002e_0_u002e_3_;
                                                                        out_u002e_far_u002e_sroa_u002e_0_u002e_3_ = _e2506;
                                                                        if (_e2473 == _e2435) {
                                                                            far_u002e_sroa_u002e_0_u002e_2_u002e_lcssa = _e2506;
                                                                            break;
                                                                        } else {
                                                                            far_u002e_sroa_u002e_0_u002e_2_ = _e2506;
                                                                            tx_u002e_sroa_u002e_0_u002e_0_ = (_e2473 + 1u);
                                                                            continue;
                                                                        }
                                                                    }
                                                                }
                                                                let _e2515 = far_u002e_sroa_u002e_0_u002e_2_u002e_lcssa;
                                                                out_u002e_far_u002e_sroa_u002e_0_u002e_2_u002e_lcssa = _e2515;
                                                                if (_e2464 == _e2431) {
                                                                    far_u002e_sroa_u002e_0_u002e_1_u002e_lcssa = _e2515;
                                                                    break;
                                                                } else {
                                                                    far_u002e_sroa_u002e_0_u002e_1_ = _e2515;
                                                                    first_y_u002e_sroa_u002e_0_u002e_1_ = (_e2464 + 1u);
                                                                    continue;
                                                                }
                                                            }
                                                        }
                                                        let _e2524 = far_u002e_sroa_u002e_0_u002e_1_u002e_lcssa;
                                                        if select((_e2219 < _e2524), (_e2219 > _e2524), _e1802) {
                                                            let _e2531 = atomicAdd((&atomic_storage_0_6_[_e7]), 1u);
                                                            if (_e2531 < _e4) {
                                                                let _e2534 = (_e2531 << 1u);
                                                                storage_0_9_[_e2534] = _e124;
                                                                storage_0_9_[(_e2534 | 1u)] = _e125;
                                                            } else {
                                                                let _e2548 = atomicAdd((&atomic_storage_0_6_[((_e125 * 5u) + 1u)]), 1u);
                                                                storage_0_7_[(_e2548 + (_e125 * _e25))] = _e124;
                                                            }
                                                        } else {
                                                            let _e2560 = atomicAdd((&atomic_storage_0_6_[((_e125 * 5u) + 1u)]), 1u);
                                                            storage_0_7_[(_e2560 + (_e125 * _e25))] = _e124;
                                                        }
                                                    }
                                                }
                                            }
                                        } else {
                                            let _e2572 = atomicAdd((&atomic_storage_0_6_[((_e125 * 5u) + 1u)]), 1u);
                                            storage_0_7_[(_e2572 + (_e125 * _e25))] = _e124;
                                        }
                                    } else {
                                        let _e2584 = atomicAdd((&atomic_storage_0_6_[((_e125 * 5u) + 1u)]), 1u);
                                        storage_0_7_[(_e2584 + (_e125 * _e25))] = _e124;
                                    }
                                } else {
                                    let _e2596 = atomicAdd((&atomic_storage_0_6_[((_e125 * 5u) + 1u)]), 1u);
                                    storage_0_7_[(_e2596 + (_e125 * _e25))] = _e124;
                                }
                            } else {
                                let _e2608 = atomicAdd((&atomic_storage_0_6_[((_e125 * 5u) + 1u)]), 1u);
                                storage_0_7_[(_e2608 + (_e125 * _e25))] = _e124;
                            }
                        } else {
                            let _e2620 = atomicAdd((&atomic_storage_0_6_[((_e125 * 5u) + 1u)]), 1u);
                            storage_0_7_[(_e2620 + (_e125 * _e25))] = _e124;
                        }
                    } else {
                        let _e2632 = atomicAdd((&atomic_storage_0_6_[((_e125 * 5u) + 1u)]), 1u);
                        storage_0_7_[(_e2632 + (_e125 * _e25))] = _e124;
                    }
                } else {
                    let _e2644 = atomicAdd((&atomic_storage_0_6_[((_e125 * 5u) + 1u)]), 1u);
                    storage_0_7_[(_e2644 + (_e125 * _e25))] = _e124;
                }
            } else {
                let _e2656 = atomicAdd((&atomic_storage_0_6_[((_e125 * 5u) + 1u)]), 1u);
                storage_0_7_[(_e2656 + (_e125 * _e25))] = _e124;
            }
        }
    }
    return;
}

@compute @workgroup_size(64, 1, 1)
fn cs_main_meshlet_late(@builtin(global_invocation_id) global_invocation_id_3: vec3<u32>) {
    var depth_u002e_sroa_u002e_0_u002e_0_1: f32;
    var depth_u002e_sroa_u002e_0_u002e_1_1: f32;
    var far_u002e_sroa_u002e_0_u002e_1_1: f32;
    var far_u002e_sroa_u002e_0_u002e_1_u002e_lcssa_1: f32;
    var far_u002e_sroa_u002e_0_u002e_2_1: f32;
    var far_u002e_sroa_u002e_0_u002e_2_u002e_lcssa_1: f32;
    var far_u002e_sroa_u002e_0_u002e_3_1: f32;
    var first_x_u002e_sroa_u002e_0_u002e_0_1: u32;
    var first_x_u002e_sroa_u002e_0_u002e_1_1: u32;
    var first_y_u002e_sroa_u002e_0_u002e_0_1: u32;
    var first_y_u002e_sroa_u002e_0_u002e_1_1: u32;
    var first_y_u002e_sroa_u002e_0_u002e_2_1: u32;
    var height_u002e_sroa_u002e_0_u002e_1_1: u32;
    var height_u002e_sroa_u002e_0_u002e_2_1: u32;
    var last_x_u002e_sroa_u002e_0_u002e_0_1: u32;
    var last_x_u002e_sroa_u002e_0_u002e_1_1: u32;
    var last_y_u002e_sroa_u002e_0_u002e_0_1: u32;
    var last_y_u002e_sroa_u002e_0_u002e_1_1: u32;
    var level_u002e_sroa_u002e_0_u002e_0_1: u32;
    var level_u002e_sroa_u002e_0_u002e_1_1: u32;
    var near_max_u002e_sroa_u002e_0_u002e_8_1: f32;
    var offset_u002e_sroa_u002e_0_u002e_0_1: u32;
    var offset_u002e_sroa_u002e_0_u002e_1_1: u32;
    var out_u002e_far_u002e_sroa_u002e_0_u002e_2_u002e_lcssa_1: f32;
    var out_u002e_far_u002e_sroa_u002e_0_u002e_3_1: f32;
    var out_u002e_first_x_u002e_sroa_u002e_0_u002e_1_1: u32;
    var out_u002e_first_y_u002e_sroa_u002e_0_u002e_2_1: u32;
    var out_u002e_last_x_u002e_sroa_u002e_0_u002e_1_1: u32;
    var out_u002e_last_y_u002e_sroa_u002e_0_u002e_1_1: u32;
    var out_u002e_offset_u002e_sroa_u002e_0_u002e_1_1: u32;
    var out_u002e_width_u002e_sroa_u002e_0_u002e_2_1: u32;
    var step_u002e_sroa_u002e_0_u002e_0_1: u32;
    var tx_u002e_sroa_u002e_0_u002e_0_1: u32;
    var width_u002e_sroa_u002e_0_u002e_1_1: u32;
    var width_u002e_sroa_u002e_0_u002e_2_1: u32;

    let _e4 = uniform_struct_0_4_.f7_;
    let _e7 = uniform_struct_0_4_.f9_;
    if (global_invocation_id_3.x < _e4) {
    } else {
        return;
    }
    let _e13 = storage_0_9_[(_e4 << 1u)];
    if (global_invocation_id_3.x < _e13) {
    } else {
        return;
    }
    let _e16 = (global_invocation_id_3.x << 1u);
    let _e19 = storage_0_9_[_e16];
    let _e24 = storage_0_9_[(_e16 | 1u)];
    let _e26 = (_e19 * 52u);
    let _e29 = storage_0_1_[_e26];
    let _e34 = storage_0_1_[(_e26 | 1u)];
    let _e39 = storage_0_1_[(_e26 | 2u)];
    let _e44 = storage_0_1_[(_e26 + 4u)];
    let _e49 = storage_0_1_[(_e26 + 5u)];
    let _e54 = storage_0_1_[(_e26 + 6u)];
    let _e59 = storage_0_1_[(_e26 + 8u)];
    let _e64 = storage_0_1_[(_e26 + 9u)];
    let _e69 = storage_0_1_[(_e26 + 10u)];
    let _e74 = storage_0_1_[(_e26 + 12u)];
    let _e79 = storage_0_1_[(_e26 + 13u)];
    let _e84 = storage_0_1_[(_e26 + 14u)];
    let _e86 = (_e24 << 3u);
    let _e89 = storage_0_5_[_e86];
    let _e94 = storage_0_5_[(_e86 | 1u)];
    let _e99 = storage_0_5_[(_e86 | 2u)];
    let _e104 = storage_0_5_[(_e86 | 3u)];
    let _e129 = (((_e29 * _e29) + (_e34 * _e34)) + (_e39 * _e39));
    let _e134 = (((_e44 * _e44) + (_e49 * _e49)) + (_e54 * _e54));
    let _e139 = (((_e59 * _e59) + (_e64 * _e64)) + (_e69 * _e69));
    let _e141 = select(_e129, _e134, (_e134 > _e129));
    let _e145 = (_e104 * sqrt(select(_e141, _e139, (_e139 > _e141))));
    let _e146 = (_e29 * _e89);
    let _e147 = (_e44 * _e94);
    let _e148 = (_e59 * _e99);
    let _e151 = (_e74 + ((_e146 + _e147) + _e148));
    let _e159 = (_e34 * _e89);
    let _e160 = (_e49 * _e94);
    let _e161 = (_e64 * _e99);
    let _e164 = (_e79 + ((_e159 + _e160) + _e161));
    let _e172 = (_e39 * _e89);
    let _e173 = (_e54 * _e94);
    let _e174 = (_e69 * _e99);
    let _e177 = (_e84 + ((_e172 + _e173) + _e174));
    let _e192 = ((_e145 + (_e145 * 0.00390625f)) + ((((((abs(_e146) + abs(_e147)) + abs(_e148)) + abs(_e74)) + (((abs(_e159) + abs(_e160)) + abs(_e161)) + abs(_e79))) + (((abs(_e172) + abs(_e173)) + abs(_e174)) + abs(_e84))) * 0.0000009536743f));
    if !((_e192 >= 0f)) {
        let _e203 = atomicAdd((&atomic_storage_0_6_[((_e24 * 5u) + 1u)]), 1u);
        storage_0_7_[(_e203 + (_e24 * _e7))] = _e19;
    } else {
        let _e210 = uniform_struct_0_4_.f6_;
        if ((_e210 & 65535u) == 0u) {
            let _e222 = atomicAdd((&atomic_storage_0_6_[((_e24 * 5u) + 1u)]), 1u);
            storage_0_7_[(_e222 + (_e24 * _e7))] = _e19;
        } else {
            let _e227 = (_e151 - _e192);
            let _e228 = (_e151 + _e192);
            let _e229 = (_e164 - _e192);
            let _e230 = (_e164 + _e192);
            let _e231 = (_e177 - _e192);
            let _e232 = (_e177 + _e192);
            let _e236 = uniform_struct_0_4_.f0_.w;
            let _e241 = uniform_struct_0_4_.f1_.w;
            let _e247 = uniform_struct_0_4_.f2_.w;
            let _e253 = uniform_struct_0_4_.f3_.w;
            let _e254 = (_e253 + (((_e227 * _e236) + (_e229 * _e241)) + (_e231 * _e247)));
            if (_e254 > 0.000001f) {
                let _e260 = uniform_struct_0_4_.f0_.x;
                let _e264 = uniform_struct_0_4_.f1_.x;
                let _e268 = uniform_struct_0_4_.f2_.x;
                let _e272 = uniform_struct_0_4_.f3_.x;
                let _e276 = uniform_struct_0_4_.f0_.y;
                let _e280 = uniform_struct_0_4_.f1_.y;
                let _e284 = uniform_struct_0_4_.f2_.y;
                let _e288 = uniform_struct_0_4_.f3_.y;
                let _e292 = uniform_struct_0_4_.f0_.z;
                let _e296 = uniform_struct_0_4_.f1_.z;
                let _e300 = uniform_struct_0_4_.f2_.z;
                let _e304 = uniform_struct_0_4_.f3_.z;
                let _e308 = uniform_struct_0_4_.f0_.w;
                let _e313 = uniform_struct_0_4_.f1_.w;
                let _e319 = uniform_struct_0_4_.f2_.w;
                let _e325 = uniform_struct_0_4_.f3_.w;
                let _e326 = (_e325 + (((_e228 * _e308) + (_e229 * _e313)) + (_e231 * _e319)));
                if (_e326 > 0.000001f) {
                    let _e332 = uniform_struct_0_4_.f0_.x;
                    let _e336 = uniform_struct_0_4_.f1_.x;
                    let _e340 = uniform_struct_0_4_.f2_.x;
                    let _e344 = uniform_struct_0_4_.f3_.x;
                    let _e348 = uniform_struct_0_4_.f0_.y;
                    let _e352 = uniform_struct_0_4_.f1_.y;
                    let _e356 = uniform_struct_0_4_.f2_.y;
                    let _e360 = uniform_struct_0_4_.f3_.y;
                    let _e364 = uniform_struct_0_4_.f0_.z;
                    let _e368 = uniform_struct_0_4_.f1_.z;
                    let _e372 = uniform_struct_0_4_.f2_.z;
                    let _e376 = uniform_struct_0_4_.f3_.z;
                    let _e380 = uniform_struct_0_4_.f0_.w;
                    let _e385 = uniform_struct_0_4_.f1_.w;
                    let _e391 = uniform_struct_0_4_.f2_.w;
                    let _e397 = uniform_struct_0_4_.f3_.w;
                    let _e398 = (_e397 + (((_e227 * _e380) + (_e230 * _e385)) + (_e231 * _e391)));
                    if (_e398 > 0.000001f) {
                        let _e404 = uniform_struct_0_4_.f0_.x;
                        let _e408 = uniform_struct_0_4_.f1_.x;
                        let _e412 = uniform_struct_0_4_.f2_.x;
                        let _e416 = uniform_struct_0_4_.f3_.x;
                        let _e420 = uniform_struct_0_4_.f0_.y;
                        let _e424 = uniform_struct_0_4_.f1_.y;
                        let _e428 = uniform_struct_0_4_.f2_.y;
                        let _e432 = uniform_struct_0_4_.f3_.y;
                        let _e436 = uniform_struct_0_4_.f0_.z;
                        let _e440 = uniform_struct_0_4_.f1_.z;
                        let _e444 = uniform_struct_0_4_.f2_.z;
                        let _e448 = uniform_struct_0_4_.f3_.z;
                        let _e452 = uniform_struct_0_4_.f0_.w;
                        let _e457 = uniform_struct_0_4_.f1_.w;
                        let _e463 = uniform_struct_0_4_.f2_.w;
                        let _e469 = uniform_struct_0_4_.f3_.w;
                        let _e470 = (_e469 + (((_e228 * _e452) + (_e230 * _e457)) + (_e231 * _e463)));
                        if (_e470 > 0.000001f) {
                            let _e476 = uniform_struct_0_4_.f0_.x;
                            let _e480 = uniform_struct_0_4_.f1_.x;
                            let _e484 = uniform_struct_0_4_.f2_.x;
                            let _e488 = uniform_struct_0_4_.f3_.x;
                            let _e492 = uniform_struct_0_4_.f0_.y;
                            let _e496 = uniform_struct_0_4_.f1_.y;
                            let _e500 = uniform_struct_0_4_.f2_.y;
                            let _e504 = uniform_struct_0_4_.f3_.y;
                            let _e508 = uniform_struct_0_4_.f0_.z;
                            let _e512 = uniform_struct_0_4_.f1_.z;
                            let _e516 = uniform_struct_0_4_.f2_.z;
                            let _e520 = uniform_struct_0_4_.f3_.z;
                            let _e524 = uniform_struct_0_4_.f0_.w;
                            let _e529 = uniform_struct_0_4_.f1_.w;
                            let _e535 = uniform_struct_0_4_.f2_.w;
                            let _e541 = uniform_struct_0_4_.f3_.w;
                            let _e542 = (_e541 + (((_e227 * _e524) + (_e229 * _e529)) + (_e232 * _e535)));
                            if (_e542 > 0.000001f) {
                                let _e548 = uniform_struct_0_4_.f0_.x;
                                let _e552 = uniform_struct_0_4_.f1_.x;
                                let _e556 = uniform_struct_0_4_.f2_.x;
                                let _e560 = uniform_struct_0_4_.f3_.x;
                                let _e564 = uniform_struct_0_4_.f0_.y;
                                let _e568 = uniform_struct_0_4_.f1_.y;
                                let _e572 = uniform_struct_0_4_.f2_.y;
                                let _e576 = uniform_struct_0_4_.f3_.y;
                                let _e580 = uniform_struct_0_4_.f0_.z;
                                let _e584 = uniform_struct_0_4_.f1_.z;
                                let _e588 = uniform_struct_0_4_.f2_.z;
                                let _e592 = uniform_struct_0_4_.f3_.z;
                                let _e596 = uniform_struct_0_4_.f0_.w;
                                let _e601 = uniform_struct_0_4_.f1_.w;
                                let _e607 = uniform_struct_0_4_.f2_.w;
                                let _e613 = uniform_struct_0_4_.f3_.w;
                                let _e614 = (_e613 + (((_e228 * _e596) + (_e229 * _e601)) + (_e232 * _e607)));
                                if (_e614 > 0.000001f) {
                                    let _e620 = uniform_struct_0_4_.f0_.x;
                                    let _e624 = uniform_struct_0_4_.f1_.x;
                                    let _e628 = uniform_struct_0_4_.f2_.x;
                                    let _e632 = uniform_struct_0_4_.f3_.x;
                                    let _e636 = uniform_struct_0_4_.f0_.y;
                                    let _e640 = uniform_struct_0_4_.f1_.y;
                                    let _e644 = uniform_struct_0_4_.f2_.y;
                                    let _e648 = uniform_struct_0_4_.f3_.y;
                                    let _e652 = uniform_struct_0_4_.f0_.z;
                                    let _e656 = uniform_struct_0_4_.f1_.z;
                                    let _e660 = uniform_struct_0_4_.f2_.z;
                                    let _e664 = uniform_struct_0_4_.f3_.z;
                                    let _e668 = uniform_struct_0_4_.f0_.w;
                                    let _e673 = uniform_struct_0_4_.f1_.w;
                                    let _e679 = uniform_struct_0_4_.f2_.w;
                                    let _e685 = uniform_struct_0_4_.f3_.w;
                                    let _e686 = (_e685 + (((_e227 * _e668) + (_e230 * _e673)) + (_e232 * _e679)));
                                    if (_e686 > 0.000001f) {
                                        let _e692 = uniform_struct_0_4_.f0_.x;
                                        let _e696 = uniform_struct_0_4_.f1_.x;
                                        let _e700 = uniform_struct_0_4_.f2_.x;
                                        let _e704 = uniform_struct_0_4_.f3_.x;
                                        let _e708 = uniform_struct_0_4_.f0_.y;
                                        let _e712 = uniform_struct_0_4_.f1_.y;
                                        let _e716 = uniform_struct_0_4_.f2_.y;
                                        let _e720 = uniform_struct_0_4_.f3_.y;
                                        let _e724 = uniform_struct_0_4_.f0_.z;
                                        let _e728 = uniform_struct_0_4_.f1_.z;
                                        let _e732 = uniform_struct_0_4_.f2_.z;
                                        let _e736 = uniform_struct_0_4_.f3_.z;
                                        let _e740 = uniform_struct_0_4_.f0_.w;
                                        let _e745 = uniform_struct_0_4_.f1_.w;
                                        let _e751 = uniform_struct_0_4_.f2_.w;
                                        let _e757 = uniform_struct_0_4_.f3_.w;
                                        let _e758 = (_e757 + (((_e228 * _e740) + (_e230 * _e745)) + (_e232 * _e751)));
                                        if (_e758 > 0.000001f) {
                                            let _e767 = ((_e736 + (((_e227 * _e724) + (_e230 * _e728)) + (_e232 * _e732))) / _e686);
                                            let _e774 = ((_e664 + (((_e228 * _e652) + (_e229 * _e656)) + (_e232 * _e660))) / _e614);
                                            let _e781 = ((_e592 + (((_e227 * _e580) + (_e229 * _e584)) + (_e232 * _e588))) / _e542);
                                            let _e788 = ((_e520 + (((_e228 * _e508) + (_e230 * _e512)) + (_e231 * _e516))) / _e470);
                                            let _e795 = ((_e448 + (((_e227 * _e436) + (_e230 * _e440)) + (_e231 * _e444))) / _e398);
                                            let _e802 = ((_e376 + (((_e228 * _e364) + (_e229 * _e368)) + (_e231 * _e372))) / _e326);
                                            let _e809 = ((_e304 + (((_e227 * _e292) + (_e229 * _e296)) + (_e231 * _e300))) / _e254);
                                            let _e816 = ((_e720 + (((_e227 * _e708) + (_e230 * _e712)) + (_e232 * _e716))) / _e686);
                                            let _e823 = ((_e648 + (((_e228 * _e636) + (_e229 * _e640)) + (_e232 * _e644))) / _e614);
                                            let _e830 = ((_e576 + (((_e227 * _e564) + (_e229 * _e568)) + (_e232 * _e572))) / _e542);
                                            let _e837 = ((_e504 + (((_e228 * _e492) + (_e230 * _e496)) + (_e231 * _e500))) / _e470);
                                            let _e844 = ((_e432 + (((_e227 * _e420) + (_e230 * _e424)) + (_e231 * _e428))) / _e398);
                                            let _e851 = ((_e360 + (((_e228 * _e348) + (_e229 * _e352)) + (_e231 * _e356))) / _e326);
                                            let _e858 = ((_e288 + (((_e227 * _e276) + (_e229 * _e280)) + (_e231 * _e284))) / _e254);
                                            let _e862 = select(-3e38f, _e858, (_e858 > -3e38f));
                                            let _e864 = select(_e862, _e851, (_e851 > _e862));
                                            let _e866 = select(_e864, _e844, (_e844 > _e864));
                                            let _e868 = select(_e866, _e837, (_e837 > _e866));
                                            let _e870 = select(_e868, _e830, (_e830 > _e868));
                                            let _e872 = select(_e870, _e823, (_e823 > _e870));
                                            let _e874 = select(_e872, _e816, (_e816 > _e872));
                                            let _e878 = select(3e38f, _e858, (_e858 < 3e38f));
                                            let _e880 = select(_e878, _e851, (_e851 < _e878));
                                            let _e882 = select(_e880, _e844, (_e844 < _e880));
                                            let _e884 = select(_e882, _e837, (_e837 < _e882));
                                            let _e886 = select(_e884, _e830, (_e830 < _e884));
                                            let _e888 = select(_e886, _e823, (_e823 < _e886));
                                            let _e890 = select(_e888, _e816, (_e816 < _e888));
                                            let _e897 = ((_e704 + (((_e227 * _e692) + (_e230 * _e696)) + (_e232 * _e700))) / _e686);
                                            let _e904 = ((_e632 + (((_e228 * _e620) + (_e229 * _e624)) + (_e232 * _e628))) / _e614);
                                            let _e911 = ((_e560 + (((_e227 * _e548) + (_e229 * _e552)) + (_e232 * _e556))) / _e542);
                                            let _e918 = ((_e488 + (((_e228 * _e476) + (_e230 * _e480)) + (_e231 * _e484))) / _e470);
                                            let _e925 = ((_e416 + (((_e227 * _e404) + (_e230 * _e408)) + (_e231 * _e412))) / _e398);
                                            let _e932 = ((_e344 + (((_e228 * _e332) + (_e229 * _e336)) + (_e231 * _e340))) / _e326);
                                            let _e939 = ((_e272 + (((_e227 * _e260) + (_e229 * _e264)) + (_e231 * _e268))) / _e254);
                                            let _e943 = select(-3e38f, _e939, (_e939 > -3e38f));
                                            let _e945 = select(_e943, _e932, (_e932 > _e943));
                                            let _e947 = select(_e945, _e925, (_e925 > _e945));
                                            let _e949 = select(_e947, _e918, (_e918 > _e947));
                                            let _e951 = select(_e949, _e911, (_e911 > _e949));
                                            let _e953 = select(_e951, _e904, (_e904 > _e951));
                                            let _e955 = select(_e953, _e897, (_e897 > _e953));
                                            let _e959 = select(3e38f, _e939, (_e939 < 3e38f));
                                            let _e961 = select(_e959, _e932, (_e932 < _e959));
                                            let _e963 = select(_e961, _e925, (_e925 < _e961));
                                            let _e965 = select(_e963, _e918, (_e918 < _e963));
                                            let _e967 = select(_e965, _e911, (_e911 < _e965));
                                            let _e969 = select(_e967, _e904, (_e904 < _e967));
                                            let _e971 = select(_e969, _e897, (_e897 < _e969));
                                            let _e975 = uniform_struct_0_4_.f0_.x;
                                            let _e980 = uniform_struct_0_4_.f1_.x;
                                            let _e986 = uniform_struct_0_4_.f2_.x;
                                            let _e992 = uniform_struct_0_4_.f3_.x;
                                            let _e994 = ((_e992 + (((_e228 * _e975) + (_e230 * _e980)) + (_e232 * _e986))) / _e758);
                                            let _e998 = uniform_struct_0_4_.f0_.y;
                                            let _e1003 = uniform_struct_0_4_.f1_.y;
                                            let _e1009 = uniform_struct_0_4_.f2_.y;
                                            let _e1015 = uniform_struct_0_4_.f3_.y;
                                            let _e1017 = ((_e1015 + (((_e228 * _e998) + (_e230 * _e1003)) + (_e232 * _e1009))) / _e758);
                                            let _e1021 = uniform_struct_0_4_.f0_.z;
                                            let _e1026 = uniform_struct_0_4_.f1_.z;
                                            let _e1032 = uniform_struct_0_4_.f2_.z;
                                            let _e1038 = uniform_struct_0_4_.f3_.z;
                                            let _e1040 = ((_e1038 + (((_e228 * _e1021) + (_e230 * _e1026)) + (_e232 * _e1032))) / _e758);
                                            let _e1042 = select(_e971, _e994, (_e994 < _e971));
                                            let _e1044 = select(_e955, _e994, (_e994 > _e955));
                                            let _e1046 = select(_e890, _e1017, (_e1017 < _e890));
                                            let _e1048 = select(_e874, _e1017, (_e1017 > _e874));
                                            let _e1051 = uniform_struct_0_4_.f6_;
                                            let _e1055 = ((_e1051 & 65536u) == 0u);
                                            if _e1055 {
                                                let _e1059 = select(3e38f, _e809, (_e809 < 3e38f));
                                                let _e1061 = select(_e1059, _e802, (_e802 < _e1059));
                                                let _e1063 = select(_e1061, _e795, (_e795 < _e1061));
                                                let _e1065 = select(_e1063, _e788, (_e788 < _e1063));
                                                let _e1067 = select(_e1065, _e781, (_e781 < _e1065));
                                                let _e1069 = select(_e1067, _e774, (_e774 < _e1067));
                                                let _e1071 = select(_e1069, _e767, (_e767 < _e1069));
                                                let _e1073 = select(_e1071, _e1040, (_e1040 < _e1071));
                                                if (_e1073 < 0f) {
                                                    let _e1083 = atomicAdd((&atomic_storage_0_6_[((_e24 * 5u) + 1u)]), 1u);
                                                    storage_0_7_[(_e1083 + (_e24 * _e7))] = _e19;
                                                } else {
                                                    near_max_u002e_sroa_u002e_0_u002e_8_1 = _e1073;
                                                    let _e1090 = near_max_u002e_sroa_u002e_0_u002e_8_1;
                                                    if select((_e1046 > _e1048), true, (_e1042 > _e1044)) {
                                                        let _e1102 = atomicAdd((&atomic_storage_0_6_[((_e24 * 5u) + 1u)]), 1u);
                                                        storage_0_7_[(_e1102 + (_e24 * _e7))] = _e19;
                                                    } else {
                                                        let _e1109 = uniform_struct_0_4_.f4_;
                                                        let _e1110 = f32(_e1109);
                                                        let _e1113 = uniform_struct_0_4_.f5_;
                                                        let _e1114 = f32(_e1113);
                                                        let _e1124 = (_e1110 + -1f);
                                                        let _e1148 = (_e1114 + -1f);
                                                        let _e1165 = uniform_struct_0_4_.f6_;
                                                        let _e1170 = uniform_struct_0_4_.f4_;
                                                        let _e1176 = uniform_struct_0_4_.f5_;
                                                        offset_u002e_sroa_u002e_0_u002e_0_1 = 0u;
                                                        level_u002e_sroa_u002e_0_u002e_0_1 = 1u;
                                                        first_x_u002e_sroa_u002e_0_u002e_0_1 = (u32(clamp((floor((((_e1042 * 0.5f) + 0.5f) * _e1110)) + -1f), 0f, _e1124)) >> 1u);
                                                        last_x_u002e_sroa_u002e_0_u002e_0_1 = (u32(clamp((floor((((_e1044 * 0.5f) + 0.5f) * _e1110)) + 1f), 0f, _e1124)) >> 1u);
                                                        first_y_u002e_sroa_u002e_0_u002e_0_1 = (u32(clamp((floor(((0.5f - (_e1048 * 0.5f)) * _e1114)) + -1f), 0f, _e1148)) >> 1u);
                                                        last_y_u002e_sroa_u002e_0_u002e_0_1 = (u32(clamp((floor(((0.5f - (_e1046 * 0.5f)) * _e1114)) + 1f), 0f, _e1148)) >> 1u);
                                                        step_u002e_sroa_u002e_0_u002e_0_1 = 0u;
                                                        width_u002e_sroa_u002e_0_u002e_1_1 = (_e1170 - (_e1170 >> 1u));
                                                        height_u002e_sroa_u002e_0_u002e_1_1 = (_e1176 - (_e1176 >> 1u));
                                                        loop {
                                                            let _e1201 = offset_u002e_sroa_u002e_0_u002e_0_1;
                                                            let _e1203 = level_u002e_sroa_u002e_0_u002e_0_1;
                                                            let _e1205 = first_x_u002e_sroa_u002e_0_u002e_0_1;
                                                            let _e1207 = last_x_u002e_sroa_u002e_0_u002e_0_1;
                                                            let _e1209 = first_y_u002e_sroa_u002e_0_u002e_0_1;
                                                            let _e1211 = last_y_u002e_sroa_u002e_0_u002e_0_1;
                                                            let _e1213 = step_u002e_sroa_u002e_0_u002e_0_1;
                                                            let _e1215 = width_u002e_sroa_u002e_0_u002e_1_1;
                                                            let _e1217 = height_u002e_sroa_u002e_0_u002e_1_1;
                                                            if select(false, (_e1203 < (_e1165 & 65535u)), (max((_e1211 - _e1209), (_e1207 - _e1205)) > 3u)) {
                                                                height_u002e_sroa_u002e_0_u002e_2_1 = ((_e1217 >> 1u) + (_e1217 & 1u));
                                                                width_u002e_sroa_u002e_0_u002e_2_1 = ((_e1215 >> 1u) + (_e1215 & 1u));
                                                                last_y_u002e_sroa_u002e_0_u002e_1_1 = (_e1211 >> 1u);
                                                                first_y_u002e_sroa_u002e_0_u002e_2_1 = (_e1209 >> 1u);
                                                                last_x_u002e_sroa_u002e_0_u002e_1_1 = (_e1207 >> 1u);
                                                                first_x_u002e_sroa_u002e_0_u002e_1_1 = (_e1205 >> 1u);
                                                                level_u002e_sroa_u002e_0_u002e_1_1 = (_e1203 + 1u);
                                                                offset_u002e_sroa_u002e_0_u002e_1_1 = (_e1201 + (_e1215 * _e1217));
                                                            } else {
                                                                height_u002e_sroa_u002e_0_u002e_2_1 = _e1217;
                                                                width_u002e_sroa_u002e_0_u002e_2_1 = _e1215;
                                                                last_y_u002e_sroa_u002e_0_u002e_1_1 = _e1211;
                                                                first_y_u002e_sroa_u002e_0_u002e_2_1 = _e1209;
                                                                last_x_u002e_sroa_u002e_0_u002e_1_1 = _e1207;
                                                                first_x_u002e_sroa_u002e_0_u002e_1_1 = _e1205;
                                                                level_u002e_sroa_u002e_0_u002e_1_1 = _e1203;
                                                                offset_u002e_sroa_u002e_0_u002e_1_1 = _e1201;
                                                            }
                                                            let _e1265 = height_u002e_sroa_u002e_0_u002e_2_1;
                                                            let _e1267 = width_u002e_sroa_u002e_0_u002e_2_1;
                                                            out_u002e_width_u002e_sroa_u002e_0_u002e_2_1 = _e1267;
                                                            let _e1270 = last_y_u002e_sroa_u002e_0_u002e_1_1;
                                                            out_u002e_last_y_u002e_sroa_u002e_0_u002e_1_1 = _e1270;
                                                            let _e1273 = first_y_u002e_sroa_u002e_0_u002e_2_1;
                                                            out_u002e_first_y_u002e_sroa_u002e_0_u002e_2_1 = _e1273;
                                                            let _e1276 = last_x_u002e_sroa_u002e_0_u002e_1_1;
                                                            out_u002e_last_x_u002e_sroa_u002e_0_u002e_1_1 = _e1276;
                                                            let _e1279 = first_x_u002e_sroa_u002e_0_u002e_1_1;
                                                            out_u002e_first_x_u002e_sroa_u002e_0_u002e_1_1 = _e1279;
                                                            let _e1282 = level_u002e_sroa_u002e_0_u002e_1_1;
                                                            let _e1284 = offset_u002e_sroa_u002e_0_u002e_1_1;
                                                            out_u002e_offset_u002e_sroa_u002e_0_u002e_1_1 = _e1284;
                                                            let _e1287 = (_e1213 + 1u);
                                                            if (_e1287 == 16u) {
                                                                break;
                                                            } else {
                                                                offset_u002e_sroa_u002e_0_u002e_0_1 = _e1284;
                                                                level_u002e_sroa_u002e_0_u002e_0_1 = _e1282;
                                                                first_x_u002e_sroa_u002e_0_u002e_0_1 = _e1279;
                                                                last_x_u002e_sroa_u002e_0_u002e_0_1 = _e1276;
                                                                first_y_u002e_sroa_u002e_0_u002e_0_1 = _e1273;
                                                                last_y_u002e_sroa_u002e_0_u002e_0_1 = _e1270;
                                                                step_u002e_sroa_u002e_0_u002e_0_1 = _e1287;
                                                                width_u002e_sroa_u002e_0_u002e_1_1 = _e1267;
                                                                height_u002e_sroa_u002e_0_u002e_1_1 = _e1265;
                                                                continue;
                                                            }
                                                        }
                                                        let _e1300 = out_u002e_first_y_u002e_sroa_u002e_0_u002e_2_1;
                                                        let _e1302 = out_u002e_last_y_u002e_sroa_u002e_0_u002e_1_1;
                                                        let _e1304 = out_u002e_first_x_u002e_sroa_u002e_0_u002e_1_1;
                                                        let _e1306 = out_u002e_last_x_u002e_sroa_u002e_0_u002e_1_1;
                                                        let _e1308 = out_u002e_width_u002e_sroa_u002e_0_u002e_2_1;
                                                        let _e1310 = out_u002e_offset_u002e_sroa_u002e_0_u002e_1_1;
                                                        let _e1315 = uniform_struct_0_4_.f6_;
                                                        let _e1319 = ((_e1315 & 65536u) == 0u);
                                                        let _e1322 = select(3e38f, 0f, _e1319);
                                                        if (_e1300 > _e1302) {
                                                            far_u002e_sroa_u002e_0_u002e_1_u002e_lcssa_1 = _e1322;
                                                        } else {
                                                            far_u002e_sroa_u002e_0_u002e_1_1 = _e1322;
                                                            first_y_u002e_sroa_u002e_0_u002e_1_1 = _e1300;
                                                            loop {
                                                                let _e1329 = far_u002e_sroa_u002e_0_u002e_1_1;
                                                                let _e1331 = first_y_u002e_sroa_u002e_0_u002e_1_1;
                                                                if (_e1304 > _e1306) {
                                                                    far_u002e_sroa_u002e_0_u002e_2_u002e_lcssa_1 = _e1329;
                                                                } else {
                                                                    far_u002e_sroa_u002e_0_u002e_2_1 = _e1329;
                                                                    tx_u002e_sroa_u002e_0_u002e_0_1 = _e1304;
                                                                    loop {
                                                                        let _e1338 = far_u002e_sroa_u002e_0_u002e_2_1;
                                                                        let _e1340 = tx_u002e_sroa_u002e_0_u002e_0_1;
                                                                        let _e1341 = (((_e1331 * _e1308) + _e1310) + _e1340);
                                                                        if (_e1341 < arrayLength((&storage_0_10_))) {
                                                                            let _e1345 = storage_0_10_[_e1341];
                                                                            if _e1319 {
                                                                                depth_u002e_sroa_u002e_0_u002e_0_1 = _e1345;
                                                                                let _e1348 = depth_u002e_sroa_u002e_0_u002e_0_1;
                                                                                if (_e1348 > _e1338) {
                                                                                    far_u002e_sroa_u002e_0_u002e_3_1 = _e1348;
                                                                                } else {
                                                                                    far_u002e_sroa_u002e_0_u002e_3_1 = _e1338;
                                                                                }
                                                                            } else {
                                                                                depth_u002e_sroa_u002e_0_u002e_1_1 = _e1345;
                                                                                let _e1354 = depth_u002e_sroa_u002e_0_u002e_1_1;
                                                                                if (_e1354 < _e1338) {
                                                                                    far_u002e_sroa_u002e_0_u002e_3_1 = _e1354;
                                                                                } else {
                                                                                    far_u002e_sroa_u002e_0_u002e_3_1 = _e1338;
                                                                                }
                                                                            }
                                                                        } else {
                                                                            if _e1319 {
                                                                                depth_u002e_sroa_u002e_0_u002e_0_1 = 3e38f;
                                                                                let _e1361 = depth_u002e_sroa_u002e_0_u002e_0_1;
                                                                                if (_e1361 > _e1338) {
                                                                                    far_u002e_sroa_u002e_0_u002e_3_1 = _e1361;
                                                                                } else {
                                                                                    far_u002e_sroa_u002e_0_u002e_3_1 = _e1338;
                                                                                }
                                                                            } else {
                                                                                depth_u002e_sroa_u002e_0_u002e_1_1 = 0f;
                                                                                let _e1368 = depth_u002e_sroa_u002e_0_u002e_1_1;
                                                                                if (_e1368 < _e1338) {
                                                                                    far_u002e_sroa_u002e_0_u002e_3_1 = _e1368;
                                                                                } else {
                                                                                    far_u002e_sroa_u002e_0_u002e_3_1 = _e1338;
                                                                                }
                                                                            }
                                                                        }
                                                                        let _e1373 = far_u002e_sroa_u002e_0_u002e_3_1;
                                                                        out_u002e_far_u002e_sroa_u002e_0_u002e_3_1 = _e1373;
                                                                        if (_e1340 == _e1306) {
                                                                            far_u002e_sroa_u002e_0_u002e_2_u002e_lcssa_1 = _e1373;
                                                                            break;
                                                                        } else {
                                                                            far_u002e_sroa_u002e_0_u002e_2_1 = _e1373;
                                                                            tx_u002e_sroa_u002e_0_u002e_0_1 = (_e1340 + 1u);
                                                                            continue;
                                                                        }
                                                                    }
                                                                }
                                                                let _e1386 = far_u002e_sroa_u002e_0_u002e_2_u002e_lcssa_1;
                                                                out_u002e_far_u002e_sroa_u002e_0_u002e_2_u002e_lcssa_1 = _e1386;
                                                                if (_e1331 == _e1302) {
                                                                    far_u002e_sroa_u002e_0_u002e_1_u002e_lcssa_1 = _e1386;
                                                                    break;
                                                                } else {
                                                                    far_u002e_sroa_u002e_0_u002e_1_1 = _e1386;
                                                                    first_y_u002e_sroa_u002e_0_u002e_1_1 = (_e1331 + 1u);
                                                                    continue;
                                                                }
                                                            }
                                                        }
                                                        let _e1397 = far_u002e_sroa_u002e_0_u002e_1_u002e_lcssa_1;
                                                        if select((_e1090 < _e1397), (_e1090 > _e1397), _e1055) {
                                                            return;
                                                        }
                                                        let _e1408 = atomicAdd((&atomic_storage_0_6_[((_e24 * 5u) + 1u)]), 1u);
                                                        storage_0_7_[(_e1408 + (_e24 * _e7))] = _e19;
                                                    }
                                                }
                                            } else {
                                                let _e1416 = select(-3e38f, _e809, (_e809 > -3e38f));
                                                let _e1418 = select(_e1416, _e802, (_e802 > _e1416));
                                                let _e1420 = select(_e1418, _e795, (_e795 > _e1418));
                                                let _e1422 = select(_e1420, _e788, (_e788 > _e1420));
                                                let _e1424 = select(_e1422, _e781, (_e781 > _e1422));
                                                let _e1426 = select(_e1424, _e774, (_e774 > _e1424));
                                                let _e1428 = select(_e1426, _e767, (_e767 > _e1426));
                                                let _e1430 = select(_e1428, _e1040, (_e1040 > _e1428));
                                                if (_e1430 > 1f) {
                                                    let _e1440 = atomicAdd((&atomic_storage_0_6_[((_e24 * 5u) + 1u)]), 1u);
                                                    storage_0_7_[(_e1440 + (_e24 * _e7))] = _e19;
                                                } else {
                                                    near_max_u002e_sroa_u002e_0_u002e_8_1 = _e1430;
                                                    let _e1447 = near_max_u002e_sroa_u002e_0_u002e_8_1;
                                                    if select((_e1046 > _e1048), true, (_e1042 > _e1044)) {
                                                        let _e1459 = atomicAdd((&atomic_storage_0_6_[((_e24 * 5u) + 1u)]), 1u);
                                                        storage_0_7_[(_e1459 + (_e24 * _e7))] = _e19;
                                                    } else {
                                                        let _e1466 = uniform_struct_0_4_.f4_;
                                                        let _e1467 = f32(_e1466);
                                                        let _e1470 = uniform_struct_0_4_.f5_;
                                                        let _e1471 = f32(_e1470);
                                                        let _e1481 = (_e1467 + -1f);
                                                        let _e1505 = (_e1471 + -1f);
                                                        let _e1522 = uniform_struct_0_4_.f6_;
                                                        let _e1527 = uniform_struct_0_4_.f4_;
                                                        let _e1533 = uniform_struct_0_4_.f5_;
                                                        offset_u002e_sroa_u002e_0_u002e_0_1 = 0u;
                                                        level_u002e_sroa_u002e_0_u002e_0_1 = 1u;
                                                        first_x_u002e_sroa_u002e_0_u002e_0_1 = (u32(clamp((floor((((_e1042 * 0.5f) + 0.5f) * _e1467)) + -1f), 0f, _e1481)) >> 1u);
                                                        last_x_u002e_sroa_u002e_0_u002e_0_1 = (u32(clamp((floor((((_e1044 * 0.5f) + 0.5f) * _e1467)) + 1f), 0f, _e1481)) >> 1u);
                                                        first_y_u002e_sroa_u002e_0_u002e_0_1 = (u32(clamp((floor(((0.5f - (_e1048 * 0.5f)) * _e1471)) + -1f), 0f, _e1505)) >> 1u);
                                                        last_y_u002e_sroa_u002e_0_u002e_0_1 = (u32(clamp((floor(((0.5f - (_e1046 * 0.5f)) * _e1471)) + 1f), 0f, _e1505)) >> 1u);
                                                        step_u002e_sroa_u002e_0_u002e_0_1 = 0u;
                                                        width_u002e_sroa_u002e_0_u002e_1_1 = (_e1527 - (_e1527 >> 1u));
                                                        height_u002e_sroa_u002e_0_u002e_1_1 = (_e1533 - (_e1533 >> 1u));
                                                        loop {
                                                            let _e1558 = offset_u002e_sroa_u002e_0_u002e_0_1;
                                                            let _e1560 = level_u002e_sroa_u002e_0_u002e_0_1;
                                                            let _e1562 = first_x_u002e_sroa_u002e_0_u002e_0_1;
                                                            let _e1564 = last_x_u002e_sroa_u002e_0_u002e_0_1;
                                                            let _e1566 = first_y_u002e_sroa_u002e_0_u002e_0_1;
                                                            let _e1568 = last_y_u002e_sroa_u002e_0_u002e_0_1;
                                                            let _e1570 = step_u002e_sroa_u002e_0_u002e_0_1;
                                                            let _e1572 = width_u002e_sroa_u002e_0_u002e_1_1;
                                                            let _e1574 = height_u002e_sroa_u002e_0_u002e_1_1;
                                                            if select(false, (_e1560 < (_e1522 & 65535u)), (max((_e1568 - _e1566), (_e1564 - _e1562)) > 3u)) {
                                                                height_u002e_sroa_u002e_0_u002e_2_1 = ((_e1574 >> 1u) + (_e1574 & 1u));
                                                                width_u002e_sroa_u002e_0_u002e_2_1 = ((_e1572 >> 1u) + (_e1572 & 1u));
                                                                last_y_u002e_sroa_u002e_0_u002e_1_1 = (_e1568 >> 1u);
                                                                first_y_u002e_sroa_u002e_0_u002e_2_1 = (_e1566 >> 1u);
                                                                last_x_u002e_sroa_u002e_0_u002e_1_1 = (_e1564 >> 1u);
                                                                first_x_u002e_sroa_u002e_0_u002e_1_1 = (_e1562 >> 1u);
                                                                level_u002e_sroa_u002e_0_u002e_1_1 = (_e1560 + 1u);
                                                                offset_u002e_sroa_u002e_0_u002e_1_1 = (_e1558 + (_e1572 * _e1574));
                                                            } else {
                                                                height_u002e_sroa_u002e_0_u002e_2_1 = _e1574;
                                                                width_u002e_sroa_u002e_0_u002e_2_1 = _e1572;
                                                                last_y_u002e_sroa_u002e_0_u002e_1_1 = _e1568;
                                                                first_y_u002e_sroa_u002e_0_u002e_2_1 = _e1566;
                                                                last_x_u002e_sroa_u002e_0_u002e_1_1 = _e1564;
                                                                first_x_u002e_sroa_u002e_0_u002e_1_1 = _e1562;
                                                                level_u002e_sroa_u002e_0_u002e_1_1 = _e1560;
                                                                offset_u002e_sroa_u002e_0_u002e_1_1 = _e1558;
                                                            }
                                                            let _e1622 = height_u002e_sroa_u002e_0_u002e_2_1;
                                                            let _e1624 = width_u002e_sroa_u002e_0_u002e_2_1;
                                                            out_u002e_width_u002e_sroa_u002e_0_u002e_2_1 = _e1624;
                                                            let _e1627 = last_y_u002e_sroa_u002e_0_u002e_1_1;
                                                            out_u002e_last_y_u002e_sroa_u002e_0_u002e_1_1 = _e1627;
                                                            let _e1630 = first_y_u002e_sroa_u002e_0_u002e_2_1;
                                                            out_u002e_first_y_u002e_sroa_u002e_0_u002e_2_1 = _e1630;
                                                            let _e1633 = last_x_u002e_sroa_u002e_0_u002e_1_1;
                                                            out_u002e_last_x_u002e_sroa_u002e_0_u002e_1_1 = _e1633;
                                                            let _e1636 = first_x_u002e_sroa_u002e_0_u002e_1_1;
                                                            out_u002e_first_x_u002e_sroa_u002e_0_u002e_1_1 = _e1636;
                                                            let _e1639 = level_u002e_sroa_u002e_0_u002e_1_1;
                                                            let _e1641 = offset_u002e_sroa_u002e_0_u002e_1_1;
                                                            out_u002e_offset_u002e_sroa_u002e_0_u002e_1_1 = _e1641;
                                                            let _e1644 = (_e1570 + 1u);
                                                            if (_e1644 == 16u) {
                                                                break;
                                                            } else {
                                                                offset_u002e_sroa_u002e_0_u002e_0_1 = _e1641;
                                                                level_u002e_sroa_u002e_0_u002e_0_1 = _e1639;
                                                                first_x_u002e_sroa_u002e_0_u002e_0_1 = _e1636;
                                                                last_x_u002e_sroa_u002e_0_u002e_0_1 = _e1633;
                                                                first_y_u002e_sroa_u002e_0_u002e_0_1 = _e1630;
                                                                last_y_u002e_sroa_u002e_0_u002e_0_1 = _e1627;
                                                                step_u002e_sroa_u002e_0_u002e_0_1 = _e1644;
                                                                width_u002e_sroa_u002e_0_u002e_1_1 = _e1624;
                                                                height_u002e_sroa_u002e_0_u002e_1_1 = _e1622;
                                                                continue;
                                                            }
                                                        }
                                                        let _e1657 = out_u002e_first_y_u002e_sroa_u002e_0_u002e_2_1;
                                                        let _e1659 = out_u002e_last_y_u002e_sroa_u002e_0_u002e_1_1;
                                                        let _e1661 = out_u002e_first_x_u002e_sroa_u002e_0_u002e_1_1;
                                                        let _e1663 = out_u002e_last_x_u002e_sroa_u002e_0_u002e_1_1;
                                                        let _e1667 = out_u002e_width_u002e_sroa_u002e_0_u002e_2_1;
                                                        let _e1669 = out_u002e_offset_u002e_sroa_u002e_0_u002e_1_1;
                                                        let _e1676 = uniform_struct_0_4_.f6_;
                                                        let _e1680 = ((_e1676 & 65536u) == 0u);
                                                        let _e1683 = select(3e38f, 0f, _e1680);
                                                        if (_e1657 > _e1659) {
                                                            far_u002e_sroa_u002e_0_u002e_1_u002e_lcssa_1 = _e1683;
                                                        } else {
                                                            far_u002e_sroa_u002e_0_u002e_1_1 = _e1683;
                                                            first_y_u002e_sroa_u002e_0_u002e_1_1 = _e1657;
                                                            loop {
                                                                let _e1690 = far_u002e_sroa_u002e_0_u002e_1_1;
                                                                let _e1692 = first_y_u002e_sroa_u002e_0_u002e_1_1;
                                                                if (_e1661 > _e1663) {
                                                                    far_u002e_sroa_u002e_0_u002e_2_u002e_lcssa_1 = _e1690;
                                                                } else {
                                                                    far_u002e_sroa_u002e_0_u002e_2_1 = _e1690;
                                                                    tx_u002e_sroa_u002e_0_u002e_0_1 = _e1661;
                                                                    loop {
                                                                        let _e1699 = far_u002e_sroa_u002e_0_u002e_2_1;
                                                                        let _e1701 = tx_u002e_sroa_u002e_0_u002e_0_1;
                                                                        let _e1702 = (((_e1692 * _e1667) + _e1669) + _e1701);
                                                                        if (_e1702 < arrayLength((&storage_0_10_))) {
                                                                            let _e1706 = storage_0_10_[_e1702];
                                                                            if _e1680 {
                                                                                depth_u002e_sroa_u002e_0_u002e_0_1 = _e1706;
                                                                                let _e1709 = depth_u002e_sroa_u002e_0_u002e_0_1;
                                                                                if (_e1709 > _e1699) {
                                                                                    far_u002e_sroa_u002e_0_u002e_3_1 = _e1709;
                                                                                } else {
                                                                                    far_u002e_sroa_u002e_0_u002e_3_1 = _e1699;
                                                                                }
                                                                            } else {
                                                                                depth_u002e_sroa_u002e_0_u002e_1_1 = _e1706;
                                                                                let _e1715 = depth_u002e_sroa_u002e_0_u002e_1_1;
                                                                                if (_e1715 < _e1699) {
                                                                                    far_u002e_sroa_u002e_0_u002e_3_1 = _e1715;
                                                                                } else {
                                                                                    far_u002e_sroa_u002e_0_u002e_3_1 = _e1699;
                                                                                }
                                                                            }
                                                                        } else {
                                                                            if _e1680 {
                                                                                depth_u002e_sroa_u002e_0_u002e_0_1 = 3e38f;
                                                                                let _e1722 = depth_u002e_sroa_u002e_0_u002e_0_1;
                                                                                if (_e1722 > _e1699) {
                                                                                    far_u002e_sroa_u002e_0_u002e_3_1 = _e1722;
                                                                                } else {
                                                                                    far_u002e_sroa_u002e_0_u002e_3_1 = _e1699;
                                                                                }
                                                                            } else {
                                                                                depth_u002e_sroa_u002e_0_u002e_1_1 = 0f;
                                                                                let _e1729 = depth_u002e_sroa_u002e_0_u002e_1_1;
                                                                                if (_e1729 < _e1699) {
                                                                                    far_u002e_sroa_u002e_0_u002e_3_1 = _e1729;
                                                                                } else {
                                                                                    far_u002e_sroa_u002e_0_u002e_3_1 = _e1699;
                                                                                }
                                                                            }
                                                                        }
                                                                        let _e1734 = far_u002e_sroa_u002e_0_u002e_3_1;
                                                                        out_u002e_far_u002e_sroa_u002e_0_u002e_3_1 = _e1734;
                                                                        if (_e1701 == _e1663) {
                                                                            far_u002e_sroa_u002e_0_u002e_2_u002e_lcssa_1 = _e1734;
                                                                            break;
                                                                        } else {
                                                                            far_u002e_sroa_u002e_0_u002e_2_1 = _e1734;
                                                                            tx_u002e_sroa_u002e_0_u002e_0_1 = (_e1701 + 1u);
                                                                            continue;
                                                                        }
                                                                    }
                                                                }
                                                                let _e1743 = far_u002e_sroa_u002e_0_u002e_2_u002e_lcssa_1;
                                                                out_u002e_far_u002e_sroa_u002e_0_u002e_2_u002e_lcssa_1 = _e1743;
                                                                if (_e1692 == _e1659) {
                                                                    far_u002e_sroa_u002e_0_u002e_1_u002e_lcssa_1 = _e1743;
                                                                    break;
                                                                } else {
                                                                    far_u002e_sroa_u002e_0_u002e_1_1 = _e1743;
                                                                    first_y_u002e_sroa_u002e_0_u002e_1_1 = (_e1692 + 1u);
                                                                    continue;
                                                                }
                                                            }
                                                        }
                                                        let _e1752 = far_u002e_sroa_u002e_0_u002e_1_u002e_lcssa_1;
                                                        if select((_e1447 < _e1752), (_e1447 > _e1752), _e1055) {
                                                            return;
                                                        }
                                                        let _e1763 = atomicAdd((&atomic_storage_0_6_[((_e24 * 5u) + 1u)]), 1u);
                                                        storage_0_7_[(_e1763 + (_e24 * _e7))] = _e19;
                                                    }
                                                }
                                            }
                                        } else {
                                            let _e1775 = atomicAdd((&atomic_storage_0_6_[((_e24 * 5u) + 1u)]), 1u);
                                            storage_0_7_[(_e1775 + (_e24 * _e7))] = _e19;
                                        }
                                    } else {
                                        let _e1787 = atomicAdd((&atomic_storage_0_6_[((_e24 * 5u) + 1u)]), 1u);
                                        storage_0_7_[(_e1787 + (_e24 * _e7))] = _e19;
                                    }
                                } else {
                                    let _e1799 = atomicAdd((&atomic_storage_0_6_[((_e24 * 5u) + 1u)]), 1u);
                                    storage_0_7_[(_e1799 + (_e24 * _e7))] = _e19;
                                }
                            } else {
                                let _e1811 = atomicAdd((&atomic_storage_0_6_[((_e24 * 5u) + 1u)]), 1u);
                                storage_0_7_[(_e1811 + (_e24 * _e7))] = _e19;
                            }
                        } else {
                            let _e1823 = atomicAdd((&atomic_storage_0_6_[((_e24 * 5u) + 1u)]), 1u);
                            storage_0_7_[(_e1823 + (_e24 * _e7))] = _e19;
                        }
                    } else {
                        let _e1835 = atomicAdd((&atomic_storage_0_6_[((_e24 * 5u) + 1u)]), 1u);
                        storage_0_7_[(_e1835 + (_e24 * _e7))] = _e19;
                    }
                } else {
                    let _e1847 = atomicAdd((&atomic_storage_0_6_[((_e24 * 5u) + 1u)]), 1u);
                    storage_0_7_[(_e1847 + (_e24 * _e7))] = _e19;
                }
            } else {
                let _e1859 = atomicAdd((&atomic_storage_0_6_[((_e24 * 5u) + 1u)]), 1u);
                storage_0_7_[(_e1859 + (_e24 * _e7))] = _e19;
            }
        }
    }
    return;
}

@compute @workgroup_size(64, 1, 1)
fn cs_main_meshlet_late_args(@builtin(global_invocation_id) global_invocation_id_4: vec3<u32>) {
    let _e4 = uniform_struct_0_4_.f7_;
    let _e7 = uniform_struct_0_4_.f8_;
    let _e10 = uniform_struct_0_4_.f10_;
    let _e13 = uniform_struct_0_4_.f11_;
    if (global_invocation_id_4.x == 0u) {
    } else {
        return;
    }
    let _e19 = atomicAdd((&atomic_storage_0_6_[_e7]), 0u);
    storage_0_9_[(_e4 << 1u)] = min(_e19, _e4);
    let _e26 = (_e10 * 3u);
    let _e27 = min(_e19, _e4);
    storage_0_8_[_e26] = min(((_e27 >> 6u) + select(0u, 1u, ((_e27 & 63u) != 0u))), _e13);
    storage_0_8_[(_e26 + 1u)] = 1u;
    storage_0_8_[(_e26 + 2u)] = 1u;
    return;
}

@compute @workgroup_size(64, 1, 1)
fn cs_main_meshlet_pairs_early(@builtin(global_invocation_id) global_invocation_id_5: vec3<u32>) {
    var depth_u002e_sroa_u002e_0_u002e_0_2: f32;
    var depth_u002e_sroa_u002e_0_u002e_1_2: f32;
    var far_u002e_sroa_u002e_0_u002e_1_2: f32;
    var far_u002e_sroa_u002e_0_u002e_1_u002e_lcssa_2: f32;
    var far_u002e_sroa_u002e_0_u002e_2_2: f32;
    var far_u002e_sroa_u002e_0_u002e_2_u002e_lcssa_2: f32;
    var far_u002e_sroa_u002e_0_u002e_3_2: f32;
    var first_x_u002e_sroa_u002e_0_u002e_0_2: u32;
    var first_x_u002e_sroa_u002e_0_u002e_1_2: u32;
    var first_y_u002e_sroa_u002e_0_u002e_0_2: u32;
    var first_y_u002e_sroa_u002e_0_u002e_1_2: u32;
    var first_y_u002e_sroa_u002e_0_u002e_2_2: u32;
    var height_u002e_sroa_u002e_0_u002e_1_2: u32;
    var height_u002e_sroa_u002e_0_u002e_2_2: u32;
    var last_x_u002e_sroa_u002e_0_u002e_0_2: u32;
    var last_x_u002e_sroa_u002e_0_u002e_1_2: u32;
    var last_y_u002e_sroa_u002e_0_u002e_0_2: u32;
    var last_y_u002e_sroa_u002e_0_u002e_1_2: u32;
    var level_u002e_sroa_u002e_0_u002e_0_2: u32;
    var level_u002e_sroa_u002e_0_u002e_1_2: u32;
    var near_max_u002e_sroa_u002e_0_u002e_8_2: f32;
    var offset_u002e_sroa_u002e_0_u002e_0_2: u32;
    var offset_u002e_sroa_u002e_0_u002e_1_2: u32;
    var out_u002e_far_u002e_sroa_u002e_0_u002e_2_u002e_lcssa_2: f32;
    var out_u002e_far_u002e_sroa_u002e_0_u002e_3_2: f32;
    var out_u002e_first_x_u002e_sroa_u002e_0_u002e_1_2: u32;
    var out_u002e_first_y_u002e_sroa_u002e_0_u002e_2_2: u32;
    var out_u002e_last_x_u002e_sroa_u002e_0_u002e_1_2: u32;
    var out_u002e_last_y_u002e_sroa_u002e_0_u002e_1_2: u32;
    var out_u002e_offset_u002e_sroa_u002e_0_u002e_1_2: u32;
    var out_u002e_width_u002e_sroa_u002e_0_u002e_2_2: u32;
    var step_u002e_sroa_u002e_0_u002e_0_2: u32;
    var tx_u002e_sroa_u002e_0_u002e_0_2: u32;
    var width_u002e_sroa_u002e_0_u002e_1_2: u32;
    var width_u002e_sroa_u002e_0_u002e_2_2: u32;

    let _e4 = uniform_struct_0_4_.f7_;
    let _e7 = uniform_struct_0_4_.f8_;
    let _e10 = uniform_struct_0_0_.f12_;
    let _e13 = uniform_struct_0_0_.f13_;
    let _e18 = uniform_struct_0_0_.f6_.x;
    let _e22 = uniform_struct_0_0_.f6_.y;
    let _e26 = uniform_struct_0_0_.f6_.z;
    let _e29 = uniform_struct_0_0_.f17_;
    let _e32 = uniform_struct_0_0_.f18_;
    let _e36 = uniform_struct_0_0_.f23_.x;
    let _e40 = uniform_struct_0_0_.f24_.x;
    let _e44 = uniform_struct_0_0_.f25_.x;
    let _e48 = uniform_struct_0_0_.f26_.x;
    let _e52 = uniform_struct_0_0_.f23_.y;
    let _e56 = uniform_struct_0_0_.f24_.y;
    let _e60 = uniform_struct_0_0_.f25_.y;
    let _e64 = uniform_struct_0_0_.f26_.y;
    let _e68 = uniform_struct_0_0_.f23_.w;
    let _e72 = uniform_struct_0_0_.f24_.w;
    let _e76 = uniform_struct_0_0_.f25_.w;
    let _e80 = uniform_struct_0_0_.f26_.w;
    let _e88 = (f32(_e32) * 0.5f);
    let _e91 = (f32(_e29) * 0.5f);
    let _e94 = uniform_struct_0_15_.f0_;
    let _e97 = uniform_struct_0_15_.f2_;
    let _e100 = uniform_struct_0_15_.f4_;
    let _e103 = uniform_struct_0_15_.f7_;
    let _e108 = (((_e94 << 6u) * global_invocation_id_5.y) + global_invocation_id_5.x);
    let _e111 = storage_0_22_[_e97];
    if ((_e108 >= _e111) | (_e108 >= _e103)) {
        return;
    }
    let _e117 = ((_e108 << 1u) + _e100);
    let _e120 = storage_0_18_[_e117];
    let _e125 = storage_0_18_[(_e117 + 1u)];
    let _e127 = (_e120 * 52u);
    let _e130 = storage_0_1_[_e127];
    let _e135 = storage_0_1_[(_e127 | 1u)];
    let _e140 = storage_0_1_[(_e127 | 2u)];
    let _e145 = storage_0_1_[(_e127 + 4u)];
    let _e150 = storage_0_1_[(_e127 + 5u)];
    let _e155 = storage_0_1_[(_e127 + 6u)];
    let _e160 = storage_0_1_[(_e127 + 8u)];
    let _e165 = storage_0_1_[(_e127 + 9u)];
    let _e170 = storage_0_1_[(_e127 + 10u)];
    let _e175 = storage_0_1_[(_e127 + 12u)];
    let _e180 = storage_0_1_[(_e127 + 13u)];
    let _e185 = storage_0_1_[(_e127 + 14u)];
    let _e187 = (_e125 << 3u);
    let _e190 = storage_0_5_[_e187];
    let _e195 = storage_0_5_[(_e187 | 1u)];
    let _e200 = storage_0_5_[(_e187 | 2u)];
    let _e205 = storage_0_5_[(_e187 | 3u)];
    let _e210 = storage_0_5_[(_e187 | 4u)];
    let _e215 = storage_0_5_[(_e187 | 5u)];
    let _e220 = storage_0_5_[(_e187 | 6u)];
    let _e225 = storage_0_5_[(_e187 | 7u)];
    let _e230 = (((_e130 * _e130) + (_e135 * _e135)) + (_e140 * _e140));
    let _e235 = (((_e145 * _e145) + (_e150 * _e150)) + (_e155 * _e155));
    let _e240 = (((_e160 * _e160) + (_e165 * _e165)) + (_e170 * _e170));
    let _e242 = select(_e230, _e235, (_e235 > _e230));
    let _e244 = select(_e242, _e240, (_e240 > _e242));
    let _e246 = (_e205 * sqrt(_e244));
    let _e247 = (_e130 * _e190);
    let _e248 = (_e145 * _e195);
    let _e249 = (_e160 * _e200);
    let _e252 = (_e175 + ((_e247 + _e248) + _e249));
    let _e260 = (_e135 * _e190);
    let _e261 = (_e150 * _e195);
    let _e262 = (_e165 * _e200);
    let _e265 = (_e180 + ((_e260 + _e261) + _e262));
    let _e273 = (_e140 * _e190);
    let _e274 = (_e155 * _e195);
    let _e275 = (_e170 * _e200);
    let _e278 = (_e185 + ((_e273 + _e274) + _e275));
    let _e293 = ((_e246 + (_e246 * 0.00390625f)) + ((((((abs(_e247) + abs(_e248)) + abs(_e249)) + abs(_e175)) + (((abs(_e260) + abs(_e261)) + abs(_e262)) + abs(_e180))) + (((abs(_e273) + abs(_e274)) + abs(_e275)) + abs(_e185))) * 0.0000009536743f));
    let _e296 = uniform_struct_0_0_.f0_;
    let _e303 = uniform_struct_0_0_.f0_.w;
    let _e308 = ((abs(_e303) * 0.0000009536743f) + (dot(vec4<f32>(_e252, _e265, _e278, 1f), _e296) + _e293));
    let _e311 = uniform_struct_0_0_.f1_;
    let _e318 = uniform_struct_0_0_.f1_.w;
    let _e323 = ((dot(vec4<f32>(_e252, _e265, _e278, 1f), _e311) + _e293) + (abs(_e318) * 0.0000009536743f));
    let _e326 = uniform_struct_0_0_.f2_;
    let _e333 = uniform_struct_0_0_.f2_.w;
    let _e338 = ((_e293 + dot(vec4<f32>(_e252, _e265, _e278, 1f), _e326)) + (abs(_e333) * 0.0000009536743f));
    let _e341 = uniform_struct_0_0_.f3_;
    let _e348 = uniform_struct_0_0_.f3_.w;
    let _e353 = ((_e293 + dot(vec4<f32>(_e252, _e265, _e278, 1f), _e341)) + (abs(_e348) * 0.0000009536743f));
    let _e356 = uniform_struct_0_0_.f4_;
    let _e363 = uniform_struct_0_0_.f4_.w;
    let _e368 = ((_e293 + dot(vec4<f32>(_e252, _e265, _e278, 1f), _e356)) + (abs(_e363) * 0.0000009536743f));
    let _e371 = uniform_struct_0_0_.f5_;
    let _e378 = uniform_struct_0_0_.f5_.w;
    let _e383 = ((_e293 + dot(vec4<f32>(_e252, _e265, _e278, 1f), _e371)) + (abs(_e378) * 0.0000009536743f));
    let _e385 = select(_e308, _e323, (_e323 < _e308));
    let _e387 = select(_e338, _e353, (_e353 < _e338));
    let _e389 = select(_e385, _e387, (_e387 < _e385));
    let _e391 = select(_e368, _e383, (_e383 < _e368));
    if (select(_e389, _e391, (_e391 < _e389)) < 0f) {
        return;
    }
    let _e396 = (_e18 - _e175);
    let _e397 = (_e22 - _e180);
    let _e398 = (_e26 - _e185);
    let _e401 = ((_e150 * _e170) - (_e155 * _e165));
    let _e404 = ((_e155 * _e160) - (_e145 * _e170));
    let _e407 = ((_e145 * _e165) - (_e150 * _e160));
    let _e430 = ((_e140 * _e407) + ((_e130 * _e401) + (_e135 * _e404)));
    let _e435 = select(0f, 1f, (_e430 > 0f));
    let _e440 = (_e435 / select(_e430, 0.000000000000000000000000000000000000011754944f, (_e430 < 0.000000000000000000000000000000000000011754944f)));
    let _e447 = (_e190 - ((((_e401 * _e396) + (_e404 * _e397)) + (_e407 * _e398)) * _e440));
    let _e454 = (_e195 - ((((((_e140 * _e165) - (_e135 * _e170)) * _e396) + (((_e130 * _e170) - (_e140 * _e160)) * _e397)) + (((_e135 * _e160) - (_e130 * _e165)) * _e398)) * _e440));
    let _e461 = (_e200 - ((((((_e135 * _e155) - (_e140 * _e150)) * _e396) + (((_e140 * _e145) - (_e130 * _e155)) * _e397)) + (((_e130 * _e150) - (_e135 * _e145)) * _e398)) * _e440));
    let _e467 = sqrt(((_e461 * _e461) + ((_e447 * _e447) + (_e454 * _e454))));
    let _e479 = ((((_e461 * _e220) + ((_e210 * _e447) + (_e215 * _e454))) - (_e205 + (_e225 * _e467))) - ((_e205 + _e467) * 0.0078125f));
    let _e480 = (_e435 * _e479);
    if ((select(_e480, _e479, (_e479 < _e480)) * f32(_e13)) > 0f) {
        return;
    }
    let _e487 = (_e205 * sqrt(_e244));
    let _e494 = (((abs(_e247) + abs(_e248)) + abs(_e249)) + abs(_e175));
    let _e501 = (((abs(_e260) + abs(_e261)) + abs(_e262)) + abs(_e180));
    let _e508 = (((abs(_e273) + abs(_e274)) + abs(_e275)) + abs(_e185));
    let _e516 = ((_e487 + (_e487 * 0.00390625f)) + (((_e494 + _e501) + _e508) * 0.0000009536743f));
    let _e522 = (_e48 + ((_e44 * _e278) + ((_e36 * _e252) + (_e40 * _e265))));
    let _e531 = (_e516 * 3f);
    let _e533 = (_e494 + _e531);
    let _e536 = (_e501 + _e531);
    let _e540 = (_e508 + _e531);
    let _e550 = (_e64 + ((_e60 * _e278) + ((_e52 * _e252) + (_e56 * _e265))));
    let _e573 = (_e80 + ((_e76 * _e278) + ((_e68 * _e252) + (_e72 * _e265))));
    let _e596 = ((((abs(_e48) + ((abs(_e44) * _e540) + ((abs(_e36) * _e533) + (abs(_e40) * _e536)))) + (abs(_e64) + (((_e533 * abs(_e52)) + (_e536 * abs(_e56))) + (_e540 * abs(_e60))))) + ((abs(_e80) + (((_e533 * abs(_e68)) + (_e536 * abs(_e72))) + (_e540 * abs(_e76)))) * 2f)) * 0.0000009536743f);
    let _e597 = ((sqrt((((_e36 * _e36) + (_e40 * _e40)) + (_e44 * _e44))) * _e516) + _e596);
    let _e598 = ((_e516 * sqrt((((_e52 * _e52) + (_e56 * _e56)) + (_e60 * _e60)))) + _e596);
    let _e599 = ((_e516 * sqrt((((_e68 * _e68) + (_e72 * _e72)) + (_e76 * _e76)))) + _e596);
    let _e600 = (_e573 - _e599);
    let _e601 = (_e573 + _e599);
    let _e602 = (_e522 - _e597);
    let _e603 = (_e522 + _e597);
    let _e613 = (_e91 + (_e91 * (_e602 / select(_e601, _e600, (_e602 < 0f)))));
    let _e615 = (_e91 + (_e91 * (_e603 / select(_e601, _e600, (_e603 > 0f)))));
    let _e622 = (((abs(_e613) + abs(_e615)) * 0.0000009536743f) + 0.0625f);
    let _e631 = (ceil(((_e613 - _e622) + -0.5f)) - floor(((_e622 + _e615) + -0.5f)));
    let _e632 = (_e550 - _e598);
    let _e633 = (_e550 + _e598);
    let _e643 = (_e88 + (_e88 * (_e632 / select(_e601, _e600, (_e632 < 0f)))));
    let _e645 = (_e88 + (_e88 * (_e633 / select(_e601, _e600, (_e633 > 0f)))));
    let _e652 = (((abs(_e643) + abs(_e645)) * 0.0000009536743f) + 0.0625f);
    let _e661 = (ceil(((_e643 - _e652) + -0.5f)) - floor(((_e652 + _e645) + -0.5f)));
    if ((select(1f, 0f, (_e29 == 0u)) * select(0f, select(_e631, _e661, (_e661 > _e631)), (_e600 > 0.000001f))) > 0f) {
        return;
    }
    let _e672 = (_e205 * sqrt(_e244));
    let _e701 = ((_e672 + (_e672 * 0.00390625f)) + ((((((abs(_e247) + abs(_e248)) + abs(_e249)) + abs(_e175)) + (((abs(_e260) + abs(_e261)) + abs(_e262)) + abs(_e180))) + (((abs(_e273) + abs(_e274)) + abs(_e275)) + abs(_e185))) * 0.0000009536743f));
    if !((_e701 >= 0f)) {
        let _e712 = atomicAdd((&atomic_storage_0_6_[((_e125 * 5u) + 1u)]), 1u);
        storage_0_7_[(_e712 + (_e125 * _e10))] = _e120;
    } else {
        let _e719 = uniform_struct_0_4_.f6_;
        if ((_e719 & 65535u) == 0u) {
            let _e731 = atomicAdd((&atomic_storage_0_6_[((_e125 * 5u) + 1u)]), 1u);
            storage_0_7_[(_e731 + (_e125 * _e10))] = _e120;
        } else {
            let _e736 = (_e252 - _e701);
            let _e737 = (_e252 + _e701);
            let _e738 = (_e265 - _e701);
            let _e739 = (_e265 + _e701);
            let _e740 = (_e278 - _e701);
            let _e741 = (_e278 + _e701);
            let _e745 = uniform_struct_0_4_.f0_.w;
            let _e750 = uniform_struct_0_4_.f1_.w;
            let _e756 = uniform_struct_0_4_.f2_.w;
            let _e762 = uniform_struct_0_4_.f3_.w;
            let _e763 = (_e762 + (((_e736 * _e745) + (_e738 * _e750)) + (_e740 * _e756)));
            if (_e763 > 0.000001f) {
                let _e769 = uniform_struct_0_4_.f0_.x;
                let _e773 = uniform_struct_0_4_.f1_.x;
                let _e777 = uniform_struct_0_4_.f2_.x;
                let _e781 = uniform_struct_0_4_.f3_.x;
                let _e785 = uniform_struct_0_4_.f0_.y;
                let _e789 = uniform_struct_0_4_.f1_.y;
                let _e793 = uniform_struct_0_4_.f2_.y;
                let _e797 = uniform_struct_0_4_.f3_.y;
                let _e801 = uniform_struct_0_4_.f0_.z;
                let _e805 = uniform_struct_0_4_.f1_.z;
                let _e809 = uniform_struct_0_4_.f2_.z;
                let _e813 = uniform_struct_0_4_.f3_.z;
                let _e817 = uniform_struct_0_4_.f0_.w;
                let _e822 = uniform_struct_0_4_.f1_.w;
                let _e828 = uniform_struct_0_4_.f2_.w;
                let _e834 = uniform_struct_0_4_.f3_.w;
                let _e835 = (_e834 + (((_e737 * _e817) + (_e738 * _e822)) + (_e740 * _e828)));
                if (_e835 > 0.000001f) {
                    let _e841 = uniform_struct_0_4_.f0_.x;
                    let _e845 = uniform_struct_0_4_.f1_.x;
                    let _e849 = uniform_struct_0_4_.f2_.x;
                    let _e853 = uniform_struct_0_4_.f3_.x;
                    let _e857 = uniform_struct_0_4_.f0_.y;
                    let _e861 = uniform_struct_0_4_.f1_.y;
                    let _e865 = uniform_struct_0_4_.f2_.y;
                    let _e869 = uniform_struct_0_4_.f3_.y;
                    let _e873 = uniform_struct_0_4_.f0_.z;
                    let _e877 = uniform_struct_0_4_.f1_.z;
                    let _e881 = uniform_struct_0_4_.f2_.z;
                    let _e885 = uniform_struct_0_4_.f3_.z;
                    let _e889 = uniform_struct_0_4_.f0_.w;
                    let _e894 = uniform_struct_0_4_.f1_.w;
                    let _e900 = uniform_struct_0_4_.f2_.w;
                    let _e906 = uniform_struct_0_4_.f3_.w;
                    let _e907 = (_e906 + (((_e736 * _e889) + (_e739 * _e894)) + (_e740 * _e900)));
                    if (_e907 > 0.000001f) {
                        let _e913 = uniform_struct_0_4_.f0_.x;
                        let _e917 = uniform_struct_0_4_.f1_.x;
                        let _e921 = uniform_struct_0_4_.f2_.x;
                        let _e925 = uniform_struct_0_4_.f3_.x;
                        let _e929 = uniform_struct_0_4_.f0_.y;
                        let _e933 = uniform_struct_0_4_.f1_.y;
                        let _e937 = uniform_struct_0_4_.f2_.y;
                        let _e941 = uniform_struct_0_4_.f3_.y;
                        let _e945 = uniform_struct_0_4_.f0_.z;
                        let _e949 = uniform_struct_0_4_.f1_.z;
                        let _e953 = uniform_struct_0_4_.f2_.z;
                        let _e957 = uniform_struct_0_4_.f3_.z;
                        let _e961 = uniform_struct_0_4_.f0_.w;
                        let _e966 = uniform_struct_0_4_.f1_.w;
                        let _e972 = uniform_struct_0_4_.f2_.w;
                        let _e978 = uniform_struct_0_4_.f3_.w;
                        let _e979 = (_e978 + (((_e737 * _e961) + (_e739 * _e966)) + (_e740 * _e972)));
                        if (_e979 > 0.000001f) {
                            let _e985 = uniform_struct_0_4_.f0_.x;
                            let _e989 = uniform_struct_0_4_.f1_.x;
                            let _e993 = uniform_struct_0_4_.f2_.x;
                            let _e997 = uniform_struct_0_4_.f3_.x;
                            let _e1001 = uniform_struct_0_4_.f0_.y;
                            let _e1005 = uniform_struct_0_4_.f1_.y;
                            let _e1009 = uniform_struct_0_4_.f2_.y;
                            let _e1013 = uniform_struct_0_4_.f3_.y;
                            let _e1017 = uniform_struct_0_4_.f0_.z;
                            let _e1021 = uniform_struct_0_4_.f1_.z;
                            let _e1025 = uniform_struct_0_4_.f2_.z;
                            let _e1029 = uniform_struct_0_4_.f3_.z;
                            let _e1033 = uniform_struct_0_4_.f0_.w;
                            let _e1038 = uniform_struct_0_4_.f1_.w;
                            let _e1044 = uniform_struct_0_4_.f2_.w;
                            let _e1050 = uniform_struct_0_4_.f3_.w;
                            let _e1051 = (_e1050 + (((_e736 * _e1033) + (_e738 * _e1038)) + (_e741 * _e1044)));
                            if (_e1051 > 0.000001f) {
                                let _e1057 = uniform_struct_0_4_.f0_.x;
                                let _e1061 = uniform_struct_0_4_.f1_.x;
                                let _e1065 = uniform_struct_0_4_.f2_.x;
                                let _e1069 = uniform_struct_0_4_.f3_.x;
                                let _e1073 = uniform_struct_0_4_.f0_.y;
                                let _e1077 = uniform_struct_0_4_.f1_.y;
                                let _e1081 = uniform_struct_0_4_.f2_.y;
                                let _e1085 = uniform_struct_0_4_.f3_.y;
                                let _e1089 = uniform_struct_0_4_.f0_.z;
                                let _e1093 = uniform_struct_0_4_.f1_.z;
                                let _e1097 = uniform_struct_0_4_.f2_.z;
                                let _e1101 = uniform_struct_0_4_.f3_.z;
                                let _e1105 = uniform_struct_0_4_.f0_.w;
                                let _e1110 = uniform_struct_0_4_.f1_.w;
                                let _e1116 = uniform_struct_0_4_.f2_.w;
                                let _e1122 = uniform_struct_0_4_.f3_.w;
                                let _e1123 = (_e1122 + (((_e737 * _e1105) + (_e738 * _e1110)) + (_e741 * _e1116)));
                                if (_e1123 > 0.000001f) {
                                    let _e1129 = uniform_struct_0_4_.f0_.x;
                                    let _e1133 = uniform_struct_0_4_.f1_.x;
                                    let _e1137 = uniform_struct_0_4_.f2_.x;
                                    let _e1141 = uniform_struct_0_4_.f3_.x;
                                    let _e1145 = uniform_struct_0_4_.f0_.y;
                                    let _e1149 = uniform_struct_0_4_.f1_.y;
                                    let _e1153 = uniform_struct_0_4_.f2_.y;
                                    let _e1157 = uniform_struct_0_4_.f3_.y;
                                    let _e1161 = uniform_struct_0_4_.f0_.z;
                                    let _e1165 = uniform_struct_0_4_.f1_.z;
                                    let _e1169 = uniform_struct_0_4_.f2_.z;
                                    let _e1173 = uniform_struct_0_4_.f3_.z;
                                    let _e1177 = uniform_struct_0_4_.f0_.w;
                                    let _e1182 = uniform_struct_0_4_.f1_.w;
                                    let _e1188 = uniform_struct_0_4_.f2_.w;
                                    let _e1194 = uniform_struct_0_4_.f3_.w;
                                    let _e1195 = (_e1194 + (((_e736 * _e1177) + (_e739 * _e1182)) + (_e741 * _e1188)));
                                    if (_e1195 > 0.000001f) {
                                        let _e1201 = uniform_struct_0_4_.f0_.x;
                                        let _e1205 = uniform_struct_0_4_.f1_.x;
                                        let _e1209 = uniform_struct_0_4_.f2_.x;
                                        let _e1213 = uniform_struct_0_4_.f3_.x;
                                        let _e1217 = uniform_struct_0_4_.f0_.y;
                                        let _e1221 = uniform_struct_0_4_.f1_.y;
                                        let _e1225 = uniform_struct_0_4_.f2_.y;
                                        let _e1229 = uniform_struct_0_4_.f3_.y;
                                        let _e1233 = uniform_struct_0_4_.f0_.z;
                                        let _e1237 = uniform_struct_0_4_.f1_.z;
                                        let _e1241 = uniform_struct_0_4_.f2_.z;
                                        let _e1245 = uniform_struct_0_4_.f3_.z;
                                        let _e1249 = uniform_struct_0_4_.f0_.w;
                                        let _e1254 = uniform_struct_0_4_.f1_.w;
                                        let _e1260 = uniform_struct_0_4_.f2_.w;
                                        let _e1266 = uniform_struct_0_4_.f3_.w;
                                        let _e1267 = (_e1266 + (((_e737 * _e1249) + (_e739 * _e1254)) + (_e741 * _e1260)));
                                        if (_e1267 > 0.000001f) {
                                            let _e1276 = ((_e1245 + (((_e736 * _e1233) + (_e739 * _e1237)) + (_e741 * _e1241))) / _e1195);
                                            let _e1283 = ((_e1173 + (((_e737 * _e1161) + (_e738 * _e1165)) + (_e741 * _e1169))) / _e1123);
                                            let _e1290 = ((_e1101 + (((_e736 * _e1089) + (_e738 * _e1093)) + (_e741 * _e1097))) / _e1051);
                                            let _e1297 = ((_e1029 + (((_e737 * _e1017) + (_e739 * _e1021)) + (_e740 * _e1025))) / _e979);
                                            let _e1304 = ((_e957 + (((_e736 * _e945) + (_e739 * _e949)) + (_e740 * _e953))) / _e907);
                                            let _e1311 = ((_e885 + (((_e737 * _e873) + (_e738 * _e877)) + (_e740 * _e881))) / _e835);
                                            let _e1318 = ((_e813 + (((_e736 * _e801) + (_e738 * _e805)) + (_e740 * _e809))) / _e763);
                                            let _e1325 = ((_e1229 + (((_e736 * _e1217) + (_e739 * _e1221)) + (_e741 * _e1225))) / _e1195);
                                            let _e1332 = ((_e1157 + (((_e737 * _e1145) + (_e738 * _e1149)) + (_e741 * _e1153))) / _e1123);
                                            let _e1339 = ((_e1085 + (((_e736 * _e1073) + (_e738 * _e1077)) + (_e741 * _e1081))) / _e1051);
                                            let _e1346 = ((_e1013 + (((_e737 * _e1001) + (_e739 * _e1005)) + (_e740 * _e1009))) / _e979);
                                            let _e1353 = ((_e941 + (((_e736 * _e929) + (_e739 * _e933)) + (_e740 * _e937))) / _e907);
                                            let _e1360 = ((_e869 + (((_e737 * _e857) + (_e738 * _e861)) + (_e740 * _e865))) / _e835);
                                            let _e1367 = ((_e797 + (((_e736 * _e785) + (_e738 * _e789)) + (_e740 * _e793))) / _e763);
                                            let _e1371 = select(-3e38f, _e1367, (_e1367 > -3e38f));
                                            let _e1373 = select(_e1371, _e1360, (_e1360 > _e1371));
                                            let _e1375 = select(_e1373, _e1353, (_e1353 > _e1373));
                                            let _e1377 = select(_e1375, _e1346, (_e1346 > _e1375));
                                            let _e1379 = select(_e1377, _e1339, (_e1339 > _e1377));
                                            let _e1381 = select(_e1379, _e1332, (_e1332 > _e1379));
                                            let _e1383 = select(_e1381, _e1325, (_e1325 > _e1381));
                                            let _e1387 = select(3e38f, _e1367, (_e1367 < 3e38f));
                                            let _e1389 = select(_e1387, _e1360, (_e1360 < _e1387));
                                            let _e1391 = select(_e1389, _e1353, (_e1353 < _e1389));
                                            let _e1393 = select(_e1391, _e1346, (_e1346 < _e1391));
                                            let _e1395 = select(_e1393, _e1339, (_e1339 < _e1393));
                                            let _e1397 = select(_e1395, _e1332, (_e1332 < _e1395));
                                            let _e1399 = select(_e1397, _e1325, (_e1325 < _e1397));
                                            let _e1406 = ((_e1213 + (((_e736 * _e1201) + (_e739 * _e1205)) + (_e741 * _e1209))) / _e1195);
                                            let _e1413 = ((_e1141 + (((_e737 * _e1129) + (_e738 * _e1133)) + (_e741 * _e1137))) / _e1123);
                                            let _e1420 = ((_e1069 + (((_e736 * _e1057) + (_e738 * _e1061)) + (_e741 * _e1065))) / _e1051);
                                            let _e1427 = ((_e997 + (((_e737 * _e985) + (_e739 * _e989)) + (_e740 * _e993))) / _e979);
                                            let _e1434 = ((_e925 + (((_e736 * _e913) + (_e739 * _e917)) + (_e740 * _e921))) / _e907);
                                            let _e1441 = ((_e853 + (((_e737 * _e841) + (_e738 * _e845)) + (_e740 * _e849))) / _e835);
                                            let _e1448 = ((_e781 + (((_e736 * _e769) + (_e738 * _e773)) + (_e740 * _e777))) / _e763);
                                            let _e1452 = select(-3e38f, _e1448, (_e1448 > -3e38f));
                                            let _e1454 = select(_e1452, _e1441, (_e1441 > _e1452));
                                            let _e1456 = select(_e1454, _e1434, (_e1434 > _e1454));
                                            let _e1458 = select(_e1456, _e1427, (_e1427 > _e1456));
                                            let _e1460 = select(_e1458, _e1420, (_e1420 > _e1458));
                                            let _e1462 = select(_e1460, _e1413, (_e1413 > _e1460));
                                            let _e1464 = select(_e1462, _e1406, (_e1406 > _e1462));
                                            let _e1468 = select(3e38f, _e1448, (_e1448 < 3e38f));
                                            let _e1470 = select(_e1468, _e1441, (_e1441 < _e1468));
                                            let _e1472 = select(_e1470, _e1434, (_e1434 < _e1470));
                                            let _e1474 = select(_e1472, _e1427, (_e1427 < _e1472));
                                            let _e1476 = select(_e1474, _e1420, (_e1420 < _e1474));
                                            let _e1478 = select(_e1476, _e1413, (_e1413 < _e1476));
                                            let _e1480 = select(_e1478, _e1406, (_e1406 < _e1478));
                                            let _e1484 = uniform_struct_0_4_.f0_.x;
                                            let _e1489 = uniform_struct_0_4_.f1_.x;
                                            let _e1495 = uniform_struct_0_4_.f2_.x;
                                            let _e1501 = uniform_struct_0_4_.f3_.x;
                                            let _e1503 = ((_e1501 + (((_e737 * _e1484) + (_e739 * _e1489)) + (_e741 * _e1495))) / _e1267);
                                            let _e1507 = uniform_struct_0_4_.f0_.y;
                                            let _e1512 = uniform_struct_0_4_.f1_.y;
                                            let _e1518 = uniform_struct_0_4_.f2_.y;
                                            let _e1524 = uniform_struct_0_4_.f3_.y;
                                            let _e1526 = ((_e1524 + (((_e737 * _e1507) + (_e739 * _e1512)) + (_e741 * _e1518))) / _e1267);
                                            let _e1530 = uniform_struct_0_4_.f0_.z;
                                            let _e1535 = uniform_struct_0_4_.f1_.z;
                                            let _e1541 = uniform_struct_0_4_.f2_.z;
                                            let _e1547 = uniform_struct_0_4_.f3_.z;
                                            let _e1549 = ((_e1547 + (((_e737 * _e1530) + (_e739 * _e1535)) + (_e741 * _e1541))) / _e1267);
                                            let _e1551 = select(_e1480, _e1503, (_e1503 < _e1480));
                                            let _e1553 = select(_e1464, _e1503, (_e1503 > _e1464));
                                            let _e1555 = select(_e1399, _e1526, (_e1526 < _e1399));
                                            let _e1557 = select(_e1383, _e1526, (_e1526 > _e1383));
                                            let _e1560 = uniform_struct_0_4_.f6_;
                                            let _e1564 = ((_e1560 & 65536u) == 0u);
                                            if _e1564 {
                                                let _e1568 = select(3e38f, _e1318, (_e1318 < 3e38f));
                                                let _e1570 = select(_e1568, _e1311, (_e1311 < _e1568));
                                                let _e1572 = select(_e1570, _e1304, (_e1304 < _e1570));
                                                let _e1574 = select(_e1572, _e1297, (_e1297 < _e1572));
                                                let _e1576 = select(_e1574, _e1290, (_e1290 < _e1574));
                                                let _e1578 = select(_e1576, _e1283, (_e1283 < _e1576));
                                                let _e1580 = select(_e1578, _e1276, (_e1276 < _e1578));
                                                let _e1582 = select(_e1580, _e1549, (_e1549 < _e1580));
                                                if (_e1582 < 0f) {
                                                    let _e1592 = atomicAdd((&atomic_storage_0_6_[((_e125 * 5u) + 1u)]), 1u);
                                                    storage_0_7_[(_e1592 + (_e125 * _e10))] = _e120;
                                                } else {
                                                    near_max_u002e_sroa_u002e_0_u002e_8_2 = _e1582;
                                                    let _e1599 = near_max_u002e_sroa_u002e_0_u002e_8_2;
                                                    if select((_e1555 > _e1557), true, (_e1551 > _e1553)) {
                                                        let _e1611 = atomicAdd((&atomic_storage_0_6_[((_e125 * 5u) + 1u)]), 1u);
                                                        storage_0_7_[(_e1611 + (_e125 * _e10))] = _e120;
                                                    } else {
                                                        let _e1618 = uniform_struct_0_4_.f4_;
                                                        let _e1619 = f32(_e1618);
                                                        let _e1622 = uniform_struct_0_4_.f5_;
                                                        let _e1623 = f32(_e1622);
                                                        let _e1633 = (_e1619 + -1f);
                                                        let _e1657 = (_e1623 + -1f);
                                                        let _e1674 = uniform_struct_0_4_.f6_;
                                                        let _e1679 = uniform_struct_0_4_.f4_;
                                                        let _e1685 = uniform_struct_0_4_.f5_;
                                                        offset_u002e_sroa_u002e_0_u002e_0_2 = 0u;
                                                        level_u002e_sroa_u002e_0_u002e_0_2 = 1u;
                                                        first_x_u002e_sroa_u002e_0_u002e_0_2 = (u32(clamp((floor((((_e1551 * 0.5f) + 0.5f) * _e1619)) + -1f), 0f, _e1633)) >> 1u);
                                                        last_x_u002e_sroa_u002e_0_u002e_0_2 = (u32(clamp((floor((((_e1553 * 0.5f) + 0.5f) * _e1619)) + 1f), 0f, _e1633)) >> 1u);
                                                        first_y_u002e_sroa_u002e_0_u002e_0_2 = (u32(clamp((floor(((0.5f - (_e1557 * 0.5f)) * _e1623)) + -1f), 0f, _e1657)) >> 1u);
                                                        last_y_u002e_sroa_u002e_0_u002e_0_2 = (u32(clamp((floor(((0.5f - (_e1555 * 0.5f)) * _e1623)) + 1f), 0f, _e1657)) >> 1u);
                                                        step_u002e_sroa_u002e_0_u002e_0_2 = 0u;
                                                        width_u002e_sroa_u002e_0_u002e_1_2 = (_e1679 - (_e1679 >> 1u));
                                                        height_u002e_sroa_u002e_0_u002e_1_2 = (_e1685 - (_e1685 >> 1u));
                                                        loop {
                                                            let _e1710 = offset_u002e_sroa_u002e_0_u002e_0_2;
                                                            let _e1712 = level_u002e_sroa_u002e_0_u002e_0_2;
                                                            let _e1714 = first_x_u002e_sroa_u002e_0_u002e_0_2;
                                                            let _e1716 = last_x_u002e_sroa_u002e_0_u002e_0_2;
                                                            let _e1718 = first_y_u002e_sroa_u002e_0_u002e_0_2;
                                                            let _e1720 = last_y_u002e_sroa_u002e_0_u002e_0_2;
                                                            let _e1722 = step_u002e_sroa_u002e_0_u002e_0_2;
                                                            let _e1724 = width_u002e_sroa_u002e_0_u002e_1_2;
                                                            let _e1726 = height_u002e_sroa_u002e_0_u002e_1_2;
                                                            if select(false, (_e1712 < (_e1674 & 65535u)), (max((_e1720 - _e1718), (_e1716 - _e1714)) > 3u)) {
                                                                height_u002e_sroa_u002e_0_u002e_2_2 = ((_e1726 >> 1u) + (_e1726 & 1u));
                                                                width_u002e_sroa_u002e_0_u002e_2_2 = ((_e1724 >> 1u) + (_e1724 & 1u));
                                                                last_y_u002e_sroa_u002e_0_u002e_1_2 = (_e1720 >> 1u);
                                                                first_y_u002e_sroa_u002e_0_u002e_2_2 = (_e1718 >> 1u);
                                                                last_x_u002e_sroa_u002e_0_u002e_1_2 = (_e1716 >> 1u);
                                                                first_x_u002e_sroa_u002e_0_u002e_1_2 = (_e1714 >> 1u);
                                                                level_u002e_sroa_u002e_0_u002e_1_2 = (_e1712 + 1u);
                                                                offset_u002e_sroa_u002e_0_u002e_1_2 = (_e1710 + (_e1724 * _e1726));
                                                            } else {
                                                                height_u002e_sroa_u002e_0_u002e_2_2 = _e1726;
                                                                width_u002e_sroa_u002e_0_u002e_2_2 = _e1724;
                                                                last_y_u002e_sroa_u002e_0_u002e_1_2 = _e1720;
                                                                first_y_u002e_sroa_u002e_0_u002e_2_2 = _e1718;
                                                                last_x_u002e_sroa_u002e_0_u002e_1_2 = _e1716;
                                                                first_x_u002e_sroa_u002e_0_u002e_1_2 = _e1714;
                                                                level_u002e_sroa_u002e_0_u002e_1_2 = _e1712;
                                                                offset_u002e_sroa_u002e_0_u002e_1_2 = _e1710;
                                                            }
                                                            let _e1774 = height_u002e_sroa_u002e_0_u002e_2_2;
                                                            let _e1776 = width_u002e_sroa_u002e_0_u002e_2_2;
                                                            out_u002e_width_u002e_sroa_u002e_0_u002e_2_2 = _e1776;
                                                            let _e1779 = last_y_u002e_sroa_u002e_0_u002e_1_2;
                                                            out_u002e_last_y_u002e_sroa_u002e_0_u002e_1_2 = _e1779;
                                                            let _e1782 = first_y_u002e_sroa_u002e_0_u002e_2_2;
                                                            out_u002e_first_y_u002e_sroa_u002e_0_u002e_2_2 = _e1782;
                                                            let _e1785 = last_x_u002e_sroa_u002e_0_u002e_1_2;
                                                            out_u002e_last_x_u002e_sroa_u002e_0_u002e_1_2 = _e1785;
                                                            let _e1788 = first_x_u002e_sroa_u002e_0_u002e_1_2;
                                                            out_u002e_first_x_u002e_sroa_u002e_0_u002e_1_2 = _e1788;
                                                            let _e1791 = level_u002e_sroa_u002e_0_u002e_1_2;
                                                            let _e1793 = offset_u002e_sroa_u002e_0_u002e_1_2;
                                                            out_u002e_offset_u002e_sroa_u002e_0_u002e_1_2 = _e1793;
                                                            let _e1796 = (_e1722 + 1u);
                                                            if (_e1796 == 16u) {
                                                                break;
                                                            } else {
                                                                offset_u002e_sroa_u002e_0_u002e_0_2 = _e1793;
                                                                level_u002e_sroa_u002e_0_u002e_0_2 = _e1791;
                                                                first_x_u002e_sroa_u002e_0_u002e_0_2 = _e1788;
                                                                last_x_u002e_sroa_u002e_0_u002e_0_2 = _e1785;
                                                                first_y_u002e_sroa_u002e_0_u002e_0_2 = _e1782;
                                                                last_y_u002e_sroa_u002e_0_u002e_0_2 = _e1779;
                                                                step_u002e_sroa_u002e_0_u002e_0_2 = _e1796;
                                                                width_u002e_sroa_u002e_0_u002e_1_2 = _e1776;
                                                                height_u002e_sroa_u002e_0_u002e_1_2 = _e1774;
                                                                continue;
                                                            }
                                                        }
                                                        let _e1809 = out_u002e_first_y_u002e_sroa_u002e_0_u002e_2_2;
                                                        let _e1811 = out_u002e_last_y_u002e_sroa_u002e_0_u002e_1_2;
                                                        let _e1813 = out_u002e_first_x_u002e_sroa_u002e_0_u002e_1_2;
                                                        let _e1815 = out_u002e_last_x_u002e_sroa_u002e_0_u002e_1_2;
                                                        let _e1817 = out_u002e_width_u002e_sroa_u002e_0_u002e_2_2;
                                                        let _e1819 = out_u002e_offset_u002e_sroa_u002e_0_u002e_1_2;
                                                        let _e1824 = uniform_struct_0_4_.f6_;
                                                        let _e1828 = ((_e1824 & 65536u) == 0u);
                                                        let _e1831 = select(3e38f, 0f, _e1828);
                                                        if (_e1809 > _e1811) {
                                                            far_u002e_sroa_u002e_0_u002e_1_u002e_lcssa_2 = _e1831;
                                                        } else {
                                                            far_u002e_sroa_u002e_0_u002e_1_2 = _e1831;
                                                            first_y_u002e_sroa_u002e_0_u002e_1_2 = _e1809;
                                                            loop {
                                                                let _e1838 = far_u002e_sroa_u002e_0_u002e_1_2;
                                                                let _e1840 = first_y_u002e_sroa_u002e_0_u002e_1_2;
                                                                if (_e1813 > _e1815) {
                                                                    far_u002e_sroa_u002e_0_u002e_2_u002e_lcssa_2 = _e1838;
                                                                } else {
                                                                    far_u002e_sroa_u002e_0_u002e_2_2 = _e1838;
                                                                    tx_u002e_sroa_u002e_0_u002e_0_2 = _e1813;
                                                                    loop {
                                                                        let _e1847 = far_u002e_sroa_u002e_0_u002e_2_2;
                                                                        let _e1849 = tx_u002e_sroa_u002e_0_u002e_0_2;
                                                                        let _e1850 = (((_e1840 * _e1817) + _e1819) + _e1849);
                                                                        if (_e1850 < arrayLength((&storage_0_10_))) {
                                                                            let _e1854 = storage_0_10_[_e1850];
                                                                            if _e1828 {
                                                                                depth_u002e_sroa_u002e_0_u002e_0_2 = _e1854;
                                                                                let _e1857 = depth_u002e_sroa_u002e_0_u002e_0_2;
                                                                                if (_e1857 > _e1847) {
                                                                                    far_u002e_sroa_u002e_0_u002e_3_2 = _e1857;
                                                                                } else {
                                                                                    far_u002e_sroa_u002e_0_u002e_3_2 = _e1847;
                                                                                }
                                                                            } else {
                                                                                depth_u002e_sroa_u002e_0_u002e_1_2 = _e1854;
                                                                                let _e1863 = depth_u002e_sroa_u002e_0_u002e_1_2;
                                                                                if (_e1863 < _e1847) {
                                                                                    far_u002e_sroa_u002e_0_u002e_3_2 = _e1863;
                                                                                } else {
                                                                                    far_u002e_sroa_u002e_0_u002e_3_2 = _e1847;
                                                                                }
                                                                            }
                                                                        } else {
                                                                            if _e1828 {
                                                                                depth_u002e_sroa_u002e_0_u002e_0_2 = 3e38f;
                                                                                let _e1870 = depth_u002e_sroa_u002e_0_u002e_0_2;
                                                                                if (_e1870 > _e1847) {
                                                                                    far_u002e_sroa_u002e_0_u002e_3_2 = _e1870;
                                                                                } else {
                                                                                    far_u002e_sroa_u002e_0_u002e_3_2 = _e1847;
                                                                                }
                                                                            } else {
                                                                                depth_u002e_sroa_u002e_0_u002e_1_2 = 0f;
                                                                                let _e1877 = depth_u002e_sroa_u002e_0_u002e_1_2;
                                                                                if (_e1877 < _e1847) {
                                                                                    far_u002e_sroa_u002e_0_u002e_3_2 = _e1877;
                                                                                } else {
                                                                                    far_u002e_sroa_u002e_0_u002e_3_2 = _e1847;
                                                                                }
                                                                            }
                                                                        }
                                                                        let _e1882 = far_u002e_sroa_u002e_0_u002e_3_2;
                                                                        out_u002e_far_u002e_sroa_u002e_0_u002e_3_2 = _e1882;
                                                                        if (_e1849 == _e1815) {
                                                                            far_u002e_sroa_u002e_0_u002e_2_u002e_lcssa_2 = _e1882;
                                                                            break;
                                                                        } else {
                                                                            far_u002e_sroa_u002e_0_u002e_2_2 = _e1882;
                                                                            tx_u002e_sroa_u002e_0_u002e_0_2 = (_e1849 + 1u);
                                                                            continue;
                                                                        }
                                                                    }
                                                                }
                                                                let _e1895 = far_u002e_sroa_u002e_0_u002e_2_u002e_lcssa_2;
                                                                out_u002e_far_u002e_sroa_u002e_0_u002e_2_u002e_lcssa_2 = _e1895;
                                                                if (_e1840 == _e1811) {
                                                                    far_u002e_sroa_u002e_0_u002e_1_u002e_lcssa_2 = _e1895;
                                                                    break;
                                                                } else {
                                                                    far_u002e_sroa_u002e_0_u002e_1_2 = _e1895;
                                                                    first_y_u002e_sroa_u002e_0_u002e_1_2 = (_e1840 + 1u);
                                                                    continue;
                                                                }
                                                            }
                                                        }
                                                        let _e1906 = far_u002e_sroa_u002e_0_u002e_1_u002e_lcssa_2;
                                                        if select((_e1599 < _e1906), (_e1599 > _e1906), _e1564) {
                                                            let _e1913 = atomicAdd((&atomic_storage_0_6_[_e7]), 1u);
                                                            if (_e1913 < _e4) {
                                                                let _e1916 = (_e1913 << 1u);
                                                                storage_0_9_[_e1916] = _e120;
                                                                storage_0_9_[(_e1916 | 1u)] = _e125;
                                                            } else {
                                                                let _e1930 = atomicAdd((&atomic_storage_0_6_[((_e125 * 5u) + 1u)]), 1u);
                                                                storage_0_7_[(_e1930 + (_e125 * _e10))] = _e120;
                                                            }
                                                        } else {
                                                            let _e1942 = atomicAdd((&atomic_storage_0_6_[((_e125 * 5u) + 1u)]), 1u);
                                                            storage_0_7_[(_e1942 + (_e125 * _e10))] = _e120;
                                                        }
                                                    }
                                                }
                                            } else {
                                                let _e1950 = select(-3e38f, _e1318, (_e1318 > -3e38f));
                                                let _e1952 = select(_e1950, _e1311, (_e1311 > _e1950));
                                                let _e1954 = select(_e1952, _e1304, (_e1304 > _e1952));
                                                let _e1956 = select(_e1954, _e1297, (_e1297 > _e1954));
                                                let _e1958 = select(_e1956, _e1290, (_e1290 > _e1956));
                                                let _e1960 = select(_e1958, _e1283, (_e1283 > _e1958));
                                                let _e1962 = select(_e1960, _e1276, (_e1276 > _e1960));
                                                let _e1964 = select(_e1962, _e1549, (_e1549 > _e1962));
                                                if (_e1964 > 1f) {
                                                    let _e1974 = atomicAdd((&atomic_storage_0_6_[((_e125 * 5u) + 1u)]), 1u);
                                                    storage_0_7_[(_e1974 + (_e125 * _e10))] = _e120;
                                                } else {
                                                    near_max_u002e_sroa_u002e_0_u002e_8_2 = _e1964;
                                                    let _e1981 = near_max_u002e_sroa_u002e_0_u002e_8_2;
                                                    if select((_e1555 > _e1557), true, (_e1551 > _e1553)) {
                                                        let _e1993 = atomicAdd((&atomic_storage_0_6_[((_e125 * 5u) + 1u)]), 1u);
                                                        storage_0_7_[(_e1993 + (_e125 * _e10))] = _e120;
                                                    } else {
                                                        let _e2000 = uniform_struct_0_4_.f4_;
                                                        let _e2001 = f32(_e2000);
                                                        let _e2004 = uniform_struct_0_4_.f5_;
                                                        let _e2005 = f32(_e2004);
                                                        let _e2015 = (_e2001 + -1f);
                                                        let _e2039 = (_e2005 + -1f);
                                                        let _e2056 = uniform_struct_0_4_.f6_;
                                                        let _e2061 = uniform_struct_0_4_.f4_;
                                                        let _e2067 = uniform_struct_0_4_.f5_;
                                                        offset_u002e_sroa_u002e_0_u002e_0_2 = 0u;
                                                        level_u002e_sroa_u002e_0_u002e_0_2 = 1u;
                                                        first_x_u002e_sroa_u002e_0_u002e_0_2 = (u32(clamp((floor((((_e1551 * 0.5f) + 0.5f) * _e2001)) + -1f), 0f, _e2015)) >> 1u);
                                                        last_x_u002e_sroa_u002e_0_u002e_0_2 = (u32(clamp((floor((((_e1553 * 0.5f) + 0.5f) * _e2001)) + 1f), 0f, _e2015)) >> 1u);
                                                        first_y_u002e_sroa_u002e_0_u002e_0_2 = (u32(clamp((floor(((0.5f - (_e1557 * 0.5f)) * _e2005)) + -1f), 0f, _e2039)) >> 1u);
                                                        last_y_u002e_sroa_u002e_0_u002e_0_2 = (u32(clamp((floor(((0.5f - (_e1555 * 0.5f)) * _e2005)) + 1f), 0f, _e2039)) >> 1u);
                                                        step_u002e_sroa_u002e_0_u002e_0_2 = 0u;
                                                        width_u002e_sroa_u002e_0_u002e_1_2 = (_e2061 - (_e2061 >> 1u));
                                                        height_u002e_sroa_u002e_0_u002e_1_2 = (_e2067 - (_e2067 >> 1u));
                                                        loop {
                                                            let _e2092 = offset_u002e_sroa_u002e_0_u002e_0_2;
                                                            let _e2094 = level_u002e_sroa_u002e_0_u002e_0_2;
                                                            let _e2096 = first_x_u002e_sroa_u002e_0_u002e_0_2;
                                                            let _e2098 = last_x_u002e_sroa_u002e_0_u002e_0_2;
                                                            let _e2100 = first_y_u002e_sroa_u002e_0_u002e_0_2;
                                                            let _e2102 = last_y_u002e_sroa_u002e_0_u002e_0_2;
                                                            let _e2104 = step_u002e_sroa_u002e_0_u002e_0_2;
                                                            let _e2106 = width_u002e_sroa_u002e_0_u002e_1_2;
                                                            let _e2108 = height_u002e_sroa_u002e_0_u002e_1_2;
                                                            if select(false, (_e2094 < (_e2056 & 65535u)), (max((_e2102 - _e2100), (_e2098 - _e2096)) > 3u)) {
                                                                height_u002e_sroa_u002e_0_u002e_2_2 = ((_e2108 >> 1u) + (_e2108 & 1u));
                                                                width_u002e_sroa_u002e_0_u002e_2_2 = ((_e2106 >> 1u) + (_e2106 & 1u));
                                                                last_y_u002e_sroa_u002e_0_u002e_1_2 = (_e2102 >> 1u);
                                                                first_y_u002e_sroa_u002e_0_u002e_2_2 = (_e2100 >> 1u);
                                                                last_x_u002e_sroa_u002e_0_u002e_1_2 = (_e2098 >> 1u);
                                                                first_x_u002e_sroa_u002e_0_u002e_1_2 = (_e2096 >> 1u);
                                                                level_u002e_sroa_u002e_0_u002e_1_2 = (_e2094 + 1u);
                                                                offset_u002e_sroa_u002e_0_u002e_1_2 = (_e2092 + (_e2106 * _e2108));
                                                            } else {
                                                                height_u002e_sroa_u002e_0_u002e_2_2 = _e2108;
                                                                width_u002e_sroa_u002e_0_u002e_2_2 = _e2106;
                                                                last_y_u002e_sroa_u002e_0_u002e_1_2 = _e2102;
                                                                first_y_u002e_sroa_u002e_0_u002e_2_2 = _e2100;
                                                                last_x_u002e_sroa_u002e_0_u002e_1_2 = _e2098;
                                                                first_x_u002e_sroa_u002e_0_u002e_1_2 = _e2096;
                                                                level_u002e_sroa_u002e_0_u002e_1_2 = _e2094;
                                                                offset_u002e_sroa_u002e_0_u002e_1_2 = _e2092;
                                                            }
                                                            let _e2156 = height_u002e_sroa_u002e_0_u002e_2_2;
                                                            let _e2158 = width_u002e_sroa_u002e_0_u002e_2_2;
                                                            out_u002e_width_u002e_sroa_u002e_0_u002e_2_2 = _e2158;
                                                            let _e2161 = last_y_u002e_sroa_u002e_0_u002e_1_2;
                                                            out_u002e_last_y_u002e_sroa_u002e_0_u002e_1_2 = _e2161;
                                                            let _e2164 = first_y_u002e_sroa_u002e_0_u002e_2_2;
                                                            out_u002e_first_y_u002e_sroa_u002e_0_u002e_2_2 = _e2164;
                                                            let _e2167 = last_x_u002e_sroa_u002e_0_u002e_1_2;
                                                            out_u002e_last_x_u002e_sroa_u002e_0_u002e_1_2 = _e2167;
                                                            let _e2170 = first_x_u002e_sroa_u002e_0_u002e_1_2;
                                                            out_u002e_first_x_u002e_sroa_u002e_0_u002e_1_2 = _e2170;
                                                            let _e2173 = level_u002e_sroa_u002e_0_u002e_1_2;
                                                            let _e2175 = offset_u002e_sroa_u002e_0_u002e_1_2;
                                                            out_u002e_offset_u002e_sroa_u002e_0_u002e_1_2 = _e2175;
                                                            let _e2178 = (_e2104 + 1u);
                                                            if (_e2178 == 16u) {
                                                                break;
                                                            } else {
                                                                offset_u002e_sroa_u002e_0_u002e_0_2 = _e2175;
                                                                level_u002e_sroa_u002e_0_u002e_0_2 = _e2173;
                                                                first_x_u002e_sroa_u002e_0_u002e_0_2 = _e2170;
                                                                last_x_u002e_sroa_u002e_0_u002e_0_2 = _e2167;
                                                                first_y_u002e_sroa_u002e_0_u002e_0_2 = _e2164;
                                                                last_y_u002e_sroa_u002e_0_u002e_0_2 = _e2161;
                                                                step_u002e_sroa_u002e_0_u002e_0_2 = _e2178;
                                                                width_u002e_sroa_u002e_0_u002e_1_2 = _e2158;
                                                                height_u002e_sroa_u002e_0_u002e_1_2 = _e2156;
                                                                continue;
                                                            }
                                                        }
                                                        let _e2191 = out_u002e_first_y_u002e_sroa_u002e_0_u002e_2_2;
                                                        let _e2193 = out_u002e_last_y_u002e_sroa_u002e_0_u002e_1_2;
                                                        let _e2195 = out_u002e_first_x_u002e_sroa_u002e_0_u002e_1_2;
                                                        let _e2197 = out_u002e_last_x_u002e_sroa_u002e_0_u002e_1_2;
                                                        let _e2201 = out_u002e_width_u002e_sroa_u002e_0_u002e_2_2;
                                                        let _e2203 = out_u002e_offset_u002e_sroa_u002e_0_u002e_1_2;
                                                        let _e2210 = uniform_struct_0_4_.f6_;
                                                        let _e2214 = ((_e2210 & 65536u) == 0u);
                                                        let _e2217 = select(3e38f, 0f, _e2214);
                                                        if (_e2191 > _e2193) {
                                                            far_u002e_sroa_u002e_0_u002e_1_u002e_lcssa_2 = _e2217;
                                                        } else {
                                                            far_u002e_sroa_u002e_0_u002e_1_2 = _e2217;
                                                            first_y_u002e_sroa_u002e_0_u002e_1_2 = _e2191;
                                                            loop {
                                                                let _e2224 = far_u002e_sroa_u002e_0_u002e_1_2;
                                                                let _e2226 = first_y_u002e_sroa_u002e_0_u002e_1_2;
                                                                if (_e2195 > _e2197) {
                                                                    far_u002e_sroa_u002e_0_u002e_2_u002e_lcssa_2 = _e2224;
                                                                } else {
                                                                    far_u002e_sroa_u002e_0_u002e_2_2 = _e2224;
                                                                    tx_u002e_sroa_u002e_0_u002e_0_2 = _e2195;
                                                                    loop {
                                                                        let _e2233 = far_u002e_sroa_u002e_0_u002e_2_2;
                                                                        let _e2235 = tx_u002e_sroa_u002e_0_u002e_0_2;
                                                                        let _e2236 = (((_e2226 * _e2201) + _e2203) + _e2235);
                                                                        if (_e2236 < arrayLength((&storage_0_10_))) {
                                                                            let _e2240 = storage_0_10_[_e2236];
                                                                            if _e2214 {
                                                                                depth_u002e_sroa_u002e_0_u002e_0_2 = _e2240;
                                                                                let _e2243 = depth_u002e_sroa_u002e_0_u002e_0_2;
                                                                                if (_e2243 > _e2233) {
                                                                                    far_u002e_sroa_u002e_0_u002e_3_2 = _e2243;
                                                                                } else {
                                                                                    far_u002e_sroa_u002e_0_u002e_3_2 = _e2233;
                                                                                }
                                                                            } else {
                                                                                depth_u002e_sroa_u002e_0_u002e_1_2 = _e2240;
                                                                                let _e2249 = depth_u002e_sroa_u002e_0_u002e_1_2;
                                                                                if (_e2249 < _e2233) {
                                                                                    far_u002e_sroa_u002e_0_u002e_3_2 = _e2249;
                                                                                } else {
                                                                                    far_u002e_sroa_u002e_0_u002e_3_2 = _e2233;
                                                                                }
                                                                            }
                                                                        } else {
                                                                            if _e2214 {
                                                                                depth_u002e_sroa_u002e_0_u002e_0_2 = 3e38f;
                                                                                let _e2256 = depth_u002e_sroa_u002e_0_u002e_0_2;
                                                                                if (_e2256 > _e2233) {
                                                                                    far_u002e_sroa_u002e_0_u002e_3_2 = _e2256;
                                                                                } else {
                                                                                    far_u002e_sroa_u002e_0_u002e_3_2 = _e2233;
                                                                                }
                                                                            } else {
                                                                                depth_u002e_sroa_u002e_0_u002e_1_2 = 0f;
                                                                                let _e2263 = depth_u002e_sroa_u002e_0_u002e_1_2;
                                                                                if (_e2263 < _e2233) {
                                                                                    far_u002e_sroa_u002e_0_u002e_3_2 = _e2263;
                                                                                } else {
                                                                                    far_u002e_sroa_u002e_0_u002e_3_2 = _e2233;
                                                                                }
                                                                            }
                                                                        }
                                                                        let _e2268 = far_u002e_sroa_u002e_0_u002e_3_2;
                                                                        out_u002e_far_u002e_sroa_u002e_0_u002e_3_2 = _e2268;
                                                                        if (_e2235 == _e2197) {
                                                                            far_u002e_sroa_u002e_0_u002e_2_u002e_lcssa_2 = _e2268;
                                                                            break;
                                                                        } else {
                                                                            far_u002e_sroa_u002e_0_u002e_2_2 = _e2268;
                                                                            tx_u002e_sroa_u002e_0_u002e_0_2 = (_e2235 + 1u);
                                                                            continue;
                                                                        }
                                                                    }
                                                                }
                                                                let _e2277 = far_u002e_sroa_u002e_0_u002e_2_u002e_lcssa_2;
                                                                out_u002e_far_u002e_sroa_u002e_0_u002e_2_u002e_lcssa_2 = _e2277;
                                                                if (_e2226 == _e2193) {
                                                                    far_u002e_sroa_u002e_0_u002e_1_u002e_lcssa_2 = _e2277;
                                                                    break;
                                                                } else {
                                                                    far_u002e_sroa_u002e_0_u002e_1_2 = _e2277;
                                                                    first_y_u002e_sroa_u002e_0_u002e_1_2 = (_e2226 + 1u);
                                                                    continue;
                                                                }
                                                            }
                                                        }
                                                        let _e2286 = far_u002e_sroa_u002e_0_u002e_1_u002e_lcssa_2;
                                                        if select((_e1981 < _e2286), (_e1981 > _e2286), _e1564) {
                                                            let _e2293 = atomicAdd((&atomic_storage_0_6_[_e7]), 1u);
                                                            if (_e2293 < _e4) {
                                                                let _e2296 = (_e2293 << 1u);
                                                                storage_0_9_[_e2296] = _e120;
                                                                storage_0_9_[(_e2296 | 1u)] = _e125;
                                                            } else {
                                                                let _e2310 = atomicAdd((&atomic_storage_0_6_[((_e125 * 5u) + 1u)]), 1u);
                                                                storage_0_7_[(_e2310 + (_e125 * _e10))] = _e120;
                                                            }
                                                        } else {
                                                            let _e2322 = atomicAdd((&atomic_storage_0_6_[((_e125 * 5u) + 1u)]), 1u);
                                                            storage_0_7_[(_e2322 + (_e125 * _e10))] = _e120;
                                                        }
                                                    }
                                                }
                                            }
                                        } else {
                                            let _e2334 = atomicAdd((&atomic_storage_0_6_[((_e125 * 5u) + 1u)]), 1u);
                                            storage_0_7_[(_e2334 + (_e125 * _e10))] = _e120;
                                        }
                                    } else {
                                        let _e2346 = atomicAdd((&atomic_storage_0_6_[((_e125 * 5u) + 1u)]), 1u);
                                        storage_0_7_[(_e2346 + (_e125 * _e10))] = _e120;
                                    }
                                } else {
                                    let _e2358 = atomicAdd((&atomic_storage_0_6_[((_e125 * 5u) + 1u)]), 1u);
                                    storage_0_7_[(_e2358 + (_e125 * _e10))] = _e120;
                                }
                            } else {
                                let _e2370 = atomicAdd((&atomic_storage_0_6_[((_e125 * 5u) + 1u)]), 1u);
                                storage_0_7_[(_e2370 + (_e125 * _e10))] = _e120;
                            }
                        } else {
                            let _e2382 = atomicAdd((&atomic_storage_0_6_[((_e125 * 5u) + 1u)]), 1u);
                            storage_0_7_[(_e2382 + (_e125 * _e10))] = _e120;
                        }
                    } else {
                        let _e2394 = atomicAdd((&atomic_storage_0_6_[((_e125 * 5u) + 1u)]), 1u);
                        storage_0_7_[(_e2394 + (_e125 * _e10))] = _e120;
                    }
                } else {
                    let _e2406 = atomicAdd((&atomic_storage_0_6_[((_e125 * 5u) + 1u)]), 1u);
                    storage_0_7_[(_e2406 + (_e125 * _e10))] = _e120;
                }
            } else {
                let _e2418 = atomicAdd((&atomic_storage_0_6_[((_e125 * 5u) + 1u)]), 1u);
                storage_0_7_[(_e2418 + (_e125 * _e10))] = _e120;
            }
        }
    }
    return;
}

@compute @workgroup_size(64, 1, 1)
fn cs_main_meshlet_pairs_stream(@builtin(global_invocation_id) global_invocation_id_6: vec3<u32>) {
    let _e4 = uniform_struct_0_4_1.f0_;
    let _e7 = uniform_struct_0_4_1.f1_;
    let _e10 = uniform_struct_0_0_.f12_;
    let _e13 = uniform_struct_0_0_.f13_;
    let _e18 = uniform_struct_0_0_.f6_.x;
    let _e22 = uniform_struct_0_0_.f6_.y;
    let _e26 = uniform_struct_0_0_.f6_.z;
    let _e29 = uniform_struct_0_0_.f17_;
    let _e32 = uniform_struct_0_0_.f18_;
    let _e36 = uniform_struct_0_0_.f23_.x;
    let _e40 = uniform_struct_0_0_.f24_.x;
    let _e44 = uniform_struct_0_0_.f25_.x;
    let _e48 = uniform_struct_0_0_.f26_.x;
    let _e52 = uniform_struct_0_0_.f23_.y;
    let _e56 = uniform_struct_0_0_.f24_.y;
    let _e60 = uniform_struct_0_0_.f25_.y;
    let _e64 = uniform_struct_0_0_.f26_.y;
    let _e68 = uniform_struct_0_0_.f23_.w;
    let _e72 = uniform_struct_0_0_.f24_.w;
    let _e76 = uniform_struct_0_0_.f25_.w;
    let _e80 = uniform_struct_0_0_.f26_.w;
    let _e88 = (f32(_e32) * 0.5f);
    let _e91 = (f32(_e29) * 0.5f);
    let _e94 = uniform_struct_0_15_.f0_;
    let _e97 = uniform_struct_0_15_.f2_;
    let _e100 = uniform_struct_0_15_.f4_;
    let _e103 = uniform_struct_0_15_.f7_;
    let _e108 = (((_e94 << 6u) * global_invocation_id_6.y) + global_invocation_id_6.x);
    let _e111 = storage_0_22_[_e97];
    if ((_e108 >= _e111) | (_e108 >= _e103)) {
        return;
    }
    let _e117 = ((_e108 << 1u) + _e100);
    let _e120 = storage_0_18_[_e117];
    let _e125 = storage_0_18_[(_e117 + 1u)];
    let _e127 = (_e120 * 52u);
    let _e130 = storage_0_1_[_e127];
    let _e135 = storage_0_1_[(_e127 | 1u)];
    let _e140 = storage_0_1_[(_e127 | 2u)];
    let _e145 = storage_0_1_[(_e127 + 4u)];
    let _e150 = storage_0_1_[(_e127 + 5u)];
    let _e155 = storage_0_1_[(_e127 + 6u)];
    let _e160 = storage_0_1_[(_e127 + 8u)];
    let _e165 = storage_0_1_[(_e127 + 9u)];
    let _e170 = storage_0_1_[(_e127 + 10u)];
    let _e175 = storage_0_1_[(_e127 + 12u)];
    let _e180 = storage_0_1_[(_e127 + 13u)];
    let _e185 = storage_0_1_[(_e127 + 14u)];
    let _e187 = (_e125 << 3u);
    let _e190 = storage_0_5_[_e187];
    let _e195 = storage_0_5_[(_e187 | 1u)];
    let _e200 = storage_0_5_[(_e187 | 2u)];
    let _e205 = storage_0_5_[(_e187 | 3u)];
    let _e210 = storage_0_5_[(_e187 | 4u)];
    let _e215 = storage_0_5_[(_e187 | 5u)];
    let _e220 = storage_0_5_[(_e187 | 6u)];
    let _e225 = storage_0_5_[(_e187 | 7u)];
    let _e230 = (((_e130 * _e130) + (_e135 * _e135)) + (_e140 * _e140));
    let _e235 = (((_e145 * _e145) + (_e150 * _e150)) + (_e155 * _e155));
    let _e240 = (((_e160 * _e160) + (_e165 * _e165)) + (_e170 * _e170));
    let _e242 = select(_e230, _e235, (_e235 > _e230));
    let _e244 = select(_e242, _e240, (_e240 > _e242));
    let _e246 = (_e205 * sqrt(_e244));
    let _e247 = (_e130 * _e190);
    let _e248 = (_e145 * _e195);
    let _e249 = (_e160 * _e200);
    let _e252 = (_e175 + ((_e247 + _e248) + _e249));
    let _e260 = (_e135 * _e190);
    let _e261 = (_e150 * _e195);
    let _e262 = (_e165 * _e200);
    let _e265 = (_e180 + ((_e260 + _e261) + _e262));
    let _e273 = (_e140 * _e190);
    let _e274 = (_e155 * _e195);
    let _e275 = (_e170 * _e200);
    let _e278 = (_e185 + ((_e273 + _e274) + _e275));
    let _e293 = ((_e246 + (_e246 * 0.00390625f)) + ((((((abs(_e247) + abs(_e248)) + abs(_e249)) + abs(_e175)) + (((abs(_e260) + abs(_e261)) + abs(_e262)) + abs(_e180))) + (((abs(_e273) + abs(_e274)) + abs(_e275)) + abs(_e185))) * 0.0000009536743f));
    let _e296 = uniform_struct_0_0_.f0_;
    let _e303 = uniform_struct_0_0_.f0_.w;
    let _e308 = ((abs(_e303) * 0.0000009536743f) + (dot(vec4<f32>(_e252, _e265, _e278, 1f), _e296) + _e293));
    let _e311 = uniform_struct_0_0_.f1_;
    let _e318 = uniform_struct_0_0_.f1_.w;
    let _e323 = ((dot(vec4<f32>(_e252, _e265, _e278, 1f), _e311) + _e293) + (abs(_e318) * 0.0000009536743f));
    let _e326 = uniform_struct_0_0_.f2_;
    let _e333 = uniform_struct_0_0_.f2_.w;
    let _e338 = ((_e293 + dot(vec4<f32>(_e252, _e265, _e278, 1f), _e326)) + (abs(_e333) * 0.0000009536743f));
    let _e341 = uniform_struct_0_0_.f3_;
    let _e348 = uniform_struct_0_0_.f3_.w;
    let _e353 = ((_e293 + dot(vec4<f32>(_e252, _e265, _e278, 1f), _e341)) + (abs(_e348) * 0.0000009536743f));
    let _e356 = uniform_struct_0_0_.f4_;
    let _e363 = uniform_struct_0_0_.f4_.w;
    let _e368 = ((_e293 + dot(vec4<f32>(_e252, _e265, _e278, 1f), _e356)) + (abs(_e363) * 0.0000009536743f));
    let _e371 = uniform_struct_0_0_.f5_;
    let _e378 = uniform_struct_0_0_.f5_.w;
    let _e383 = ((_e293 + dot(vec4<f32>(_e252, _e265, _e278, 1f), _e371)) + (abs(_e378) * 0.0000009536743f));
    let _e385 = select(_e308, _e323, (_e323 < _e308));
    let _e387 = select(_e338, _e353, (_e353 < _e338));
    let _e389 = select(_e385, _e387, (_e387 < _e385));
    let _e391 = select(_e368, _e383, (_e383 < _e368));
    if (select(_e389, _e391, (_e391 < _e389)) < 0f) {
        return;
    }
    let _e396 = (_e18 - _e175);
    let _e397 = (_e22 - _e180);
    let _e398 = (_e26 - _e185);
    let _e401 = ((_e150 * _e170) - (_e155 * _e165));
    let _e404 = ((_e155 * _e160) - (_e145 * _e170));
    let _e407 = ((_e145 * _e165) - (_e150 * _e160));
    let _e430 = ((_e140 * _e407) + ((_e130 * _e401) + (_e135 * _e404)));
    let _e435 = select(0f, 1f, (_e430 > 0f));
    let _e440 = (_e435 / select(_e430, 0.000000000000000000000000000000000000011754944f, (_e430 < 0.000000000000000000000000000000000000011754944f)));
    let _e447 = (_e190 - ((((_e401 * _e396) + (_e404 * _e397)) + (_e407 * _e398)) * _e440));
    let _e454 = (_e195 - ((((((_e140 * _e165) - (_e135 * _e170)) * _e396) + (((_e130 * _e170) - (_e140 * _e160)) * _e397)) + (((_e135 * _e160) - (_e130 * _e165)) * _e398)) * _e440));
    let _e461 = (_e200 - ((((((_e135 * _e155) - (_e140 * _e150)) * _e396) + (((_e140 * _e145) - (_e130 * _e155)) * _e397)) + (((_e130 * _e150) - (_e135 * _e145)) * _e398)) * _e440));
    let _e467 = sqrt(((_e461 * _e461) + ((_e447 * _e447) + (_e454 * _e454))));
    let _e479 = ((((_e461 * _e220) + ((_e210 * _e447) + (_e215 * _e454))) - (_e205 + (_e225 * _e467))) - ((_e205 + _e467) * 0.0078125f));
    let _e480 = (_e435 * _e479);
    if ((select(_e480, _e479, (_e479 < _e480)) * f32(_e13)) > 0f) {
        return;
    }
    let _e487 = (_e205 * sqrt(_e244));
    let _e494 = (((abs(_e247) + abs(_e248)) + abs(_e249)) + abs(_e175));
    let _e501 = (((abs(_e260) + abs(_e261)) + abs(_e262)) + abs(_e180));
    let _e508 = (((abs(_e273) + abs(_e274)) + abs(_e275)) + abs(_e185));
    let _e516 = ((_e487 + (_e487 * 0.00390625f)) + (((_e494 + _e501) + _e508) * 0.0000009536743f));
    let _e522 = (_e48 + ((_e44 * _e278) + ((_e36 * _e252) + (_e40 * _e265))));
    let _e531 = (_e516 * 3f);
    let _e533 = (_e494 + _e531);
    let _e536 = (_e501 + _e531);
    let _e540 = (_e508 + _e531);
    let _e550 = (_e64 + ((_e60 * _e278) + ((_e52 * _e252) + (_e56 * _e265))));
    let _e573 = (_e80 + ((_e76 * _e278) + ((_e68 * _e252) + (_e72 * _e265))));
    let _e596 = ((((abs(_e48) + ((abs(_e44) * _e540) + ((abs(_e36) * _e533) + (abs(_e40) * _e536)))) + (abs(_e64) + (((_e533 * abs(_e52)) + (_e536 * abs(_e56))) + (_e540 * abs(_e60))))) + ((abs(_e80) + (((_e533 * abs(_e68)) + (_e536 * abs(_e72))) + (_e540 * abs(_e76)))) * 2f)) * 0.0000009536743f);
    let _e597 = ((sqrt((((_e36 * _e36) + (_e40 * _e40)) + (_e44 * _e44))) * _e516) + _e596);
    let _e598 = ((_e516 * sqrt((((_e52 * _e52) + (_e56 * _e56)) + (_e60 * _e60)))) + _e596);
    let _e599 = ((_e516 * sqrt((((_e68 * _e68) + (_e72 * _e72)) + (_e76 * _e76)))) + _e596);
    let _e600 = (_e573 - _e599);
    let _e601 = (_e573 + _e599);
    let _e602 = (_e522 - _e597);
    let _e603 = (_e522 + _e597);
    let _e613 = (_e91 + (_e91 * (_e602 / select(_e601, _e600, (_e602 < 0f)))));
    let _e615 = (_e91 + (_e91 * (_e603 / select(_e601, _e600, (_e603 > 0f)))));
    let _e622 = (((abs(_e613) + abs(_e615)) * 0.0000009536743f) + 0.0625f);
    let _e631 = (ceil(((_e613 - _e622) + -0.5f)) - floor(((_e622 + _e615) + -0.5f)));
    let _e632 = (_e550 - _e598);
    let _e633 = (_e550 + _e598);
    let _e643 = (_e88 + (_e88 * (_e632 / select(_e601, _e600, (_e632 < 0f)))));
    let _e645 = (_e88 + (_e88 * (_e633 / select(_e601, _e600, (_e633 > 0f)))));
    let _e652 = (((abs(_e643) + abs(_e645)) * 0.0000009536743f) + 0.0625f);
    let _e661 = (ceil(((_e643 - _e652) + -0.5f)) - floor(((_e652 + _e645) + -0.5f)));
    if ((select(1f, 0f, (_e29 == 0u)) * select(0f, select(_e631, _e661, (_e661 > _e631)), (_e600 > 0.000001f))) > 0f) {
        return;
    }
    let _e674 = atomicAdd((&atomic_storage_0_6_[_e7]), 1u);
    if (_e674 < _e4) {
        let _e677 = (_e674 << 1u);
        storage_0_11_[_e677] = _e120;
        storage_0_11_[(_e677 | 1u)] = _e125;
    } else {
        let _e691 = atomicAdd((&atomic_storage_0_6_[((_e125 * 5u) + 1u)]), 1u);
        storage_0_7_[(_e691 + (_e125 * _e10))] = _e120;
    }
    return;
}

@compute @workgroup_size(64, 1, 1)
fn cs_main_meshlet_stream(@builtin(global_invocation_id) global_invocation_id_7: vec3<u32>) {
    var lod_miss_u002e_sroa_u002e_0_u002e_0_2: bool;

    let _e4 = uniform_struct_0_4_1.f0_;
    let _e7 = uniform_struct_0_4_1.f1_;
    let _e10 = uniform_struct_0_0_.f7_;
    let _e13 = uniform_struct_0_0_.f8_;
    let _e16 = uniform_struct_0_0_.f9_;
    let _e19 = uniform_struct_0_0_.f10_;
    let _e22 = uniform_struct_0_0_.f11_;
    let _e25 = uniform_struct_0_0_.f12_;
    let _e28 = uniform_struct_0_0_.f13_;
    let _e33 = uniform_struct_0_0_.f6_.x;
    let _e37 = uniform_struct_0_0_.f6_.y;
    let _e41 = uniform_struct_0_0_.f6_.z;
    let _e44 = uniform_struct_0_0_.f17_;
    let _e47 = uniform_struct_0_0_.f18_;
    let _e51 = uniform_struct_0_0_.f23_.x;
    let _e55 = uniform_struct_0_0_.f24_.x;
    let _e59 = uniform_struct_0_0_.f25_.x;
    let _e63 = uniform_struct_0_0_.f26_.x;
    let _e67 = uniform_struct_0_0_.f23_.y;
    let _e71 = uniform_struct_0_0_.f24_.y;
    let _e75 = uniform_struct_0_0_.f25_.y;
    let _e79 = uniform_struct_0_0_.f26_.y;
    let _e83 = uniform_struct_0_0_.f23_.w;
    let _e87 = uniform_struct_0_0_.f24_.w;
    let _e91 = uniform_struct_0_0_.f25_.w;
    let _e95 = uniform_struct_0_0_.f26_.w;
    let _e103 = (f32(_e47) * 0.5f);
    let _e106 = (f32(_e44) * 0.5f);
    let _e109 = uniform_struct_0_0_.f19_;
    let _e112 = uniform_struct_0_0_.f20_;
    if (global_invocation_id_7.y < _e22) {
    } else {
        return;
    }
    let _e117 = storage_0_3_[_e13];
    if ((global_invocation_id_7.x >= _e16) | (global_invocation_id_7.x >= _e117)) {
        return;
    }
    let _e124 = storage_0_2_[(_e10 + global_invocation_id_7.x)];
    let _e125 = (global_invocation_id_7.y + _e19);
    let _e127 = (_e124 * 52u);
    let _e130 = storage_0_1_[_e127];
    let _e135 = storage_0_1_[(_e127 | 1u)];
    let _e140 = storage_0_1_[(_e127 | 2u)];
    let _e145 = storage_0_1_[(_e127 + 4u)];
    let _e150 = storage_0_1_[(_e127 + 5u)];
    let _e155 = storage_0_1_[(_e127 + 6u)];
    let _e160 = storage_0_1_[(_e127 + 8u)];
    let _e165 = storage_0_1_[(_e127 + 9u)];
    let _e170 = storage_0_1_[(_e127 + 10u)];
    let _e175 = storage_0_1_[(_e127 + 12u)];
    let _e180 = storage_0_1_[(_e127 + 13u)];
    let _e185 = storage_0_1_[(_e127 + 14u)];
    if (_e109 == 0u) {
        lod_miss_u002e_sroa_u002e_0_u002e_0_2 = false;
    } else {
        let _e192 = ((_e125 * 12u) + _e109);
        let _e199 = storage_0_5_[_e192];
        let _e204 = storage_0_5_[(_e192 + 1u)];
        let _e209 = storage_0_5_[(_e192 + 2u)];
        let _e212 = storage_0_5_[(_e192 + 3u)];
        let _e215 = storage_0_5_[(_e192 + 8u)];
        let _e224 = storage_0_5_[(_e192 + 4u)];
        let _e229 = storage_0_5_[(_e192 + 5u)];
        let _e234 = storage_0_5_[(_e192 + 6u)];
        let _e237 = storage_0_5_[(_e192 + 7u)];
        let _e240 = storage_0_5_[(_e192 + 9u)];
        let _e245 = (((_e130 * _e130) + (_e135 * _e135)) + (_e140 * _e140));
        let _e250 = (((_e145 * _e145) + (_e150 * _e150)) + (_e155 * _e155));
        let _e252 = select(_e245, _e250, (_e250 > _e245));
        let _e257 = (((_e160 * _e160) + (_e165 * _e165)) + (_e170 * _e170));
        let _e260 = sqrt(select(_e252, _e257, (_e257 > _e252)));
        let _e261 = (_e130 * _e199);
        let _e262 = (_e145 * _e204);
        let _e263 = (_e160 * _e209);
        let _e267 = ((_e175 + ((_e261 + _e262) + _e263)) - _e33);
        let _e277 = (_e135 * _e199);
        let _e278 = (_e150 * _e204);
        let _e279 = (_e165 * _e209);
        let _e283 = ((_e180 + ((_e277 + _e278) + _e279)) - _e37);
        let _e293 = (_e140 * _e199);
        let _e294 = (_e155 * _e204);
        let _e295 = (_e170 * _e209);
        let _e299 = ((_e185 + ((_e293 + _e294) + _e295)) - _e41);
        let _e314 = sqrt(((_e299 * _e299) + ((_e267 * _e267) + (_e283 * _e283))));
        let _e315 = (_e212 * _e260);
        let _e338 = (_e130 * _e224);
        let _e339 = (_e145 * _e229);
        let _e340 = (_e160 * _e234);
        let _e344 = ((_e175 + ((_e338 + _e339) + _e340)) - _e33);
        let _e354 = (_e135 * _e224);
        let _e355 = (_e150 * _e229);
        let _e356 = (_e165 * _e234);
        let _e360 = ((_e180 + ((_e354 + _e355) + _e356)) - _e37);
        let _e370 = (_e140 * _e224);
        let _e371 = (_e155 * _e229);
        let _e372 = (_e170 * _e234);
        let _e376 = ((_e185 + ((_e370 + _e371) + _e372)) - _e41);
        let _e391 = sqrt(((_e376 * _e376) + ((_e344 * _e344) + (_e360 * _e360))));
        let _e392 = (_e237 * _e260);
        lod_miss_u002e_sroa_u002e_0_u002e_0_2 = ((select(0f, 1f, select(((((_e112 * (_e215 * _e260)) * 0.9999962f) - (_e314 - _e315)) > ((((((abs(_e293) + abs(_e294)) + abs(_e295)) + abs(_e185)) + abs(_e41)) + (((((abs(_e277) + abs(_e278)) + abs(_e279)) + abs(_e180)) + abs(_e37)) + (((((abs(_e261) + abs(_e262)) + abs(_e263)) + abs(_e175)) + abs(_e33)) + (_e315 + _e314)))) * 0.0000038146973f)), (_e215 < 0f), !((_e215 > 0f)))) + select(1f, 0f, select((((((_e112 * (_e240 * _e260)) * 1.0000038f) - (_e391 - _e392)) + ((((((abs(_e370) + abs(_e371)) + abs(_e372)) + abs(_e185)) + abs(_e41)) + (((((abs(_e354) + abs(_e355)) + abs(_e356)) + abs(_e180)) + abs(_e37)) + (((((abs(_e338) + abs(_e339)) + abs(_e340)) + abs(_e175)) + abs(_e33)) + (_e392 + _e391)))) * 0.0000038146973f)) > 0f), (_e240 < 0f), !((_e240 > 0f))))) > 0f);
    }
    let _e422 = lod_miss_u002e_sroa_u002e_0_u002e_0_2;
    let _e424 = (_e125 << 3u);
    let _e427 = storage_0_5_[_e424];
    let _e432 = storage_0_5_[(_e424 | 1u)];
    let _e437 = storage_0_5_[(_e424 | 2u)];
    let _e442 = storage_0_5_[(_e424 | 3u)];
    let _e447 = storage_0_5_[(_e424 | 4u)];
    let _e452 = storage_0_5_[(_e424 | 5u)];
    let _e457 = storage_0_5_[(_e424 | 6u)];
    let _e462 = storage_0_5_[(_e424 | 7u)];
    let _e467 = (((_e130 * _e130) + (_e135 * _e135)) + (_e140 * _e140));
    let _e472 = (((_e145 * _e145) + (_e150 * _e150)) + (_e155 * _e155));
    let _e477 = (((_e160 * _e160) + (_e165 * _e165)) + (_e170 * _e170));
    let _e479 = select(_e467, _e472, (_e472 > _e467));
    let _e481 = select(_e479, _e477, (_e477 > _e479));
    let _e483 = (_e442 * sqrt(_e481));
    let _e484 = (_e130 * _e427);
    let _e485 = (_e145 * _e432);
    let _e486 = (_e160 * _e437);
    let _e489 = (_e175 + ((_e484 + _e485) + _e486));
    let _e497 = (_e135 * _e427);
    let _e498 = (_e150 * _e432);
    let _e499 = (_e165 * _e437);
    let _e502 = (_e180 + ((_e497 + _e498) + _e499));
    let _e510 = (_e140 * _e427);
    let _e511 = (_e155 * _e432);
    let _e512 = (_e170 * _e437);
    let _e515 = (_e185 + ((_e510 + _e511) + _e512));
    let _e530 = ((_e483 + (_e483 * 0.00390625f)) + ((((((abs(_e484) + abs(_e485)) + abs(_e486)) + abs(_e175)) + (((abs(_e497) + abs(_e498)) + abs(_e499)) + abs(_e180))) + (((abs(_e510) + abs(_e511)) + abs(_e512)) + abs(_e185))) * 0.0000009536743f));
    let _e533 = uniform_struct_0_0_.f0_;
    let _e540 = uniform_struct_0_0_.f0_.w;
    let _e545 = ((abs(_e540) * 0.0000009536743f) + (dot(vec4<f32>(_e489, _e502, _e515, 1f), _e533) + _e530));
    let _e548 = uniform_struct_0_0_.f1_;
    let _e555 = uniform_struct_0_0_.f1_.w;
    let _e560 = ((dot(vec4<f32>(_e489, _e502, _e515, 1f), _e548) + _e530) + (abs(_e555) * 0.0000009536743f));
    let _e563 = uniform_struct_0_0_.f2_;
    let _e570 = uniform_struct_0_0_.f2_.w;
    let _e575 = ((_e530 + dot(vec4<f32>(_e489, _e502, _e515, 1f), _e563)) + (abs(_e570) * 0.0000009536743f));
    let _e578 = uniform_struct_0_0_.f3_;
    let _e585 = uniform_struct_0_0_.f3_.w;
    let _e590 = ((_e530 + dot(vec4<f32>(_e489, _e502, _e515, 1f), _e578)) + (abs(_e585) * 0.0000009536743f));
    let _e593 = uniform_struct_0_0_.f4_;
    let _e600 = uniform_struct_0_0_.f4_.w;
    let _e605 = ((_e530 + dot(vec4<f32>(_e489, _e502, _e515, 1f), _e593)) + (abs(_e600) * 0.0000009536743f));
    let _e608 = uniform_struct_0_0_.f5_;
    let _e615 = uniform_struct_0_0_.f5_.w;
    let _e620 = ((_e530 + dot(vec4<f32>(_e489, _e502, _e515, 1f), _e608)) + (abs(_e615) * 0.0000009536743f));
    let _e622 = select(_e545, _e560, (_e560 < _e545));
    let _e624 = select(_e575, _e590, (_e590 < _e575));
    let _e626 = select(_e622, _e624, (_e624 < _e622));
    let _e628 = select(_e605, _e620, (_e620 < _e605));
    if (_e422 | (select(_e626, _e628, (_e628 < _e626)) < 0f)) {
        return;
    }
    let _e634 = (_e33 - _e175);
    let _e635 = (_e37 - _e180);
    let _e636 = (_e41 - _e185);
    let _e639 = ((_e150 * _e170) - (_e155 * _e165));
    let _e642 = ((_e155 * _e160) - (_e145 * _e170));
    let _e645 = ((_e145 * _e165) - (_e150 * _e160));
    let _e668 = ((_e140 * _e645) + ((_e130 * _e639) + (_e135 * _e642)));
    let _e673 = select(0f, 1f, (_e668 > 0f));
    let _e678 = (_e673 / select(_e668, 0.000000000000000000000000000000000000011754944f, (_e668 < 0.000000000000000000000000000000000000011754944f)));
    let _e685 = (_e427 - ((((_e639 * _e634) + (_e642 * _e635)) + (_e645 * _e636)) * _e678));
    let _e692 = (_e432 - ((((((_e140 * _e165) - (_e135 * _e170)) * _e634) + (((_e130 * _e170) - (_e140 * _e160)) * _e635)) + (((_e135 * _e160) - (_e130 * _e165)) * _e636)) * _e678));
    let _e699 = (_e437 - ((((((_e135 * _e155) - (_e140 * _e150)) * _e634) + (((_e140 * _e145) - (_e130 * _e155)) * _e635)) + (((_e130 * _e150) - (_e135 * _e145)) * _e636)) * _e678));
    let _e705 = sqrt((((_e685 * _e685) + (_e692 * _e692)) + (_e699 * _e699)));
    let _e717 = (((((_e685 * _e447) + (_e692 * _e452)) + (_e699 * _e457)) - (_e442 + (_e462 * _e705))) - ((_e442 + _e705) * 0.0078125f));
    let _e718 = (_e673 * _e717);
    if ((select(_e718, _e717, (_e717 < _e718)) * f32(_e28)) > 0f) {
        return;
    }
    let _e725 = (_e442 * sqrt(_e481));
    let _e732 = (((abs(_e484) + abs(_e485)) + abs(_e486)) + abs(_e175));
    let _e739 = (((abs(_e497) + abs(_e498)) + abs(_e499)) + abs(_e180));
    let _e746 = (((abs(_e510) + abs(_e511)) + abs(_e512)) + abs(_e185));
    let _e754 = ((_e725 + (_e725 * 0.00390625f)) + (((_e732 + _e739) + _e746) * 0.0000009536743f));
    let _e760 = (_e63 + ((_e59 * _e515) + ((_e51 * _e489) + (_e55 * _e502))));
    let _e769 = (_e754 * 3f);
    let _e771 = (_e732 + _e769);
    let _e774 = (_e739 + _e769);
    let _e778 = (_e746 + _e769);
    let _e788 = (_e79 + ((_e75 * _e515) + ((_e67 * _e489) + (_e71 * _e502))));
    let _e811 = (_e95 + ((_e91 * _e515) + ((_e83 * _e489) + (_e87 * _e502))));
    let _e834 = ((((abs(_e63) + ((abs(_e59) * _e778) + ((abs(_e51) * _e771) + (abs(_e55) * _e774)))) + (abs(_e79) + (((_e771 * abs(_e67)) + (_e774 * abs(_e71))) + (_e778 * abs(_e75))))) + ((abs(_e95) + (((_e771 * abs(_e83)) + (_e774 * abs(_e87))) + (_e778 * abs(_e91)))) * 2f)) * 0.0000009536743f);
    let _e835 = ((sqrt((((_e51 * _e51) + (_e55 * _e55)) + (_e59 * _e59))) * _e754) + _e834);
    let _e836 = ((_e754 * sqrt((((_e67 * _e67) + (_e71 * _e71)) + (_e75 * _e75)))) + _e834);
    let _e837 = ((_e754 * sqrt((((_e83 * _e83) + (_e87 * _e87)) + (_e91 * _e91)))) + _e834);
    let _e838 = (_e811 - _e837);
    let _e839 = (_e811 + _e837);
    let _e840 = (_e760 - _e835);
    let _e841 = (_e760 + _e835);
    let _e851 = (_e106 + (_e106 * (_e840 / select(_e839, _e838, (_e840 < 0f)))));
    let _e853 = (_e106 + (_e106 * (_e841 / select(_e839, _e838, (_e841 > 0f)))));
    let _e860 = (((abs(_e851) + abs(_e853)) * 0.0000009536743f) + 0.0625f);
    let _e869 = (ceil(((_e851 - _e860) + -0.5f)) - floor(((_e860 + _e853) + -0.5f)));
    let _e870 = (_e788 - _e836);
    let _e871 = (_e788 + _e836);
    let _e881 = (_e103 + (_e103 * (_e870 / select(_e839, _e838, (_e870 < 0f)))));
    let _e883 = (_e103 + (_e103 * (_e871 / select(_e839, _e838, (_e871 > 0f)))));
    let _e890 = (((abs(_e881) + abs(_e883)) * 0.0000009536743f) + 0.0625f);
    let _e899 = (ceil(((_e881 - _e890) + -0.5f)) - floor(((_e890 + _e883) + -0.5f)));
    if ((select(1f, 0f, (_e44 == 0u)) * select(0f, select(_e869, _e899, (_e899 > _e869)), (_e838 > 0.000001f))) > 0f) {
        return;
    }
    let _e912 = atomicAdd((&atomic_storage_0_6_[_e7]), 1u);
    if (_e912 < _e4) {
        let _e915 = (_e912 << 1u);
        storage_0_11_[_e915] = _e124;
        storage_0_11_[(_e915 | 1u)] = _e125;
    } else {
        let _e929 = atomicAdd((&atomic_storage_0_6_[((_e125 * 5u) + 1u)]), 1u);
        storage_0_7_[(_e929 + (_e125 * _e25))] = _e124;
    }
    return;
}

@compute @workgroup_size(64, 1, 1)
fn cs_main_meshlet_stream_args(@builtin(global_invocation_id) global_invocation_id_8: vec3<u32>) {
    let _e4 = uniform_struct_0_4_1.f0_;
    let _e7 = uniform_struct_0_4_1.f1_;
    let _e10 = uniform_struct_0_4_1.f2_;
    let _e13 = uniform_struct_0_4_1.f3_;
    let _e16 = uniform_struct_0_4_1.f7_;
    if (global_invocation_id_8.x == 0u) {
    } else {
        return;
    }
    let _e22 = atomicAdd((&atomic_storage_0_6_[_e7]), 0u);
    let _e27 = atomicAdd((&atomic_storage_0_6_[_e7]), (0u - _e22));
    let _e28 = min(_e22, _e4);
    storage_0_11_[(_e4 << 1u)] = _e28;
    let _e36 = atomicAdd((&atomic_storage_0_6_[_e10]), 0u);
    let _e41 = atomicAdd((&atomic_storage_0_6_[_e10]), (0u - _e36));
    let _e43 = (_e10 + 1u);
    let _e47 = atomicAdd((&atomic_storage_0_6_[_e43]), 0u);
    let _e52 = atomicAdd((&atomic_storage_0_6_[_e43]), (1u - _e47));
    let _e54 = (_e10 + 2u);
    let _e58 = atomicAdd((&atomic_storage_0_6_[_e54]), 0u);
    let _e63 = atomicAdd((&atomic_storage_0_6_[_e54]), (0u - _e58));
    let _e65 = (_e10 + 3u);
    let _e69 = atomicAdd((&atomic_storage_0_6_[_e65]), 0u);
    let _e74 = atomicAdd((&atomic_storage_0_6_[_e65]), (0u - _e69));
    let _e76 = (_e10 + 4u);
    let _e80 = atomicAdd((&atomic_storage_0_6_[_e76]), 0u);
    let _e85 = atomicAdd((&atomic_storage_0_6_[_e76]), (0u - _e80));
    let _e87 = max(_e16, 1u);
    let _e89 = (_e28 / _e87);
    let _e99 = (_e13 * 3u);
    storage_0_8_[_e99] = min(_e28, _e87);
    storage_0_8_[(_e99 + 1u)] = (_e89 + select(0u, 1u, ((_e28 - (_e89 * _e87)) != 0u)));
    storage_0_8_[(_e99 + 2u)] = 1u;
    return;
}

@compute @workgroup_size(64, 1, 1)
fn cs_main_meshlet_triangles(@builtin(global_invocation_id) global_invocation_id_9: vec3<u32>) {
    let _e4 = uniform_struct_0_4_1.f0_;
    let _e7 = uniform_struct_0_4_1.f2_;
    let _e10 = uniform_struct_0_4_1.f4_;
    let _e13 = uniform_struct_0_4_1.f5_;
    let _e16 = uniform_struct_0_4_1.f6_;
    let _e19 = uniform_struct_0_4_1.f7_;
    let _e22 = uniform_struct_0_0_.f13_;
    let _e26 = uniform_struct_0_0_.f17_;
    let _e29 = uniform_struct_0_0_.f18_;
    let _e30 = f32(_e26);
    let _e31 = f32(_e29);
    let _e36 = ((global_invocation_id_9.y * _e19) + (global_invocation_id_9.x >> 6u));
    let _e38 = (global_invocation_id_9.x & 63u);
    let _e43 = storage_0_11_[(_e4 << 1u)];
    if (_e36 < _e43) {
    } else {
        return;
    }
    let _e46 = (_e36 << 1u);
    let _e51 = storage_0_11_[(_e46 | 1u)];
    let _e53 = (_e51 * 3u);
    let _e58 = storage_0_12_[(_e53 + 2u)];
    if (_e38 < _e58) {
    } else {
        return;
    }
    let _e64 = storage_0_12_[(_e53 + 1u)];
    let _e69 = storage_0_12_[((_e10 + _e38) + _e64)];
    let _e71 = (_e69 & 255u);
    let _e75 = ((_e69 >> 8u) & 255u);
    if (_e71 == _e75) {
        return;
    }
    let _e80 = ((_e69 >> 16u) & 255u);
    if ((_e75 == _e80) | (_e71 == _e80)) {
        return;
    }
    if (_e26 == 0u) {
        let _e89 = atomicAdd((&atomic_storage_0_6_[_e7]), 3u);
        let _e91 = (_e36 << 6u);
        storage_0_14_[_e89] = (_e71 + _e91);
        storage_0_14_[(_e89 + 1u)] = (_e75 + _e91);
        storage_0_14_[(_e89 + 2u)] = (_e80 + _e91);
    } else {
        let _e107 = storage_0_12_[_e53];
        let _e108 = (_e107 + _e13);
        let _e111 = storage_0_11_[_e46];
        let _e113 = (_e111 * 52u);
        let _e117 = storage_0_12_[(_e108 + _e71)];
        let _e118 = (_e117 * _e16);
        let _e121 = storage_0_13_[_e118];
        let _e126 = storage_0_13_[(_e118 + 1u)];
        let _e131 = storage_0_13_[(_e118 + 2u)];
        let _e132 = abs(_e121);
        let _e133 = abs(_e126);
        let _e134 = abs(_e131);
        let _e137 = storage_0_1_[_e113];
        let _e139 = (_e113 + 4u);
        let _e142 = storage_0_1_[_e139];
        let _e144 = (_e113 + 8u);
        let _e147 = storage_0_1_[_e144];
        let _e149 = (_e113 + 12u);
        let _e152 = storage_0_1_[_e149];
        let _e162 = (abs(_e152) + (((_e132 * abs(_e137)) + (_e133 * abs(_e142))) + (_e134 * abs(_e147))));
        let _e168 = (_e152 + (((_e121 * _e137) + (_e126 * _e142)) + (_e131 * _e147)));
        let _e170 = (_e113 | 1u);
        let _e173 = storage_0_1_[_e170];
        let _e175 = (_e113 + 5u);
        let _e178 = storage_0_1_[_e175];
        let _e180 = (_e113 + 9u);
        let _e183 = storage_0_1_[_e180];
        let _e185 = (_e113 + 13u);
        let _e188 = storage_0_1_[_e185];
        let _e198 = (abs(_e188) + (((_e132 * abs(_e173)) + (_e133 * abs(_e178))) + (_e134 * abs(_e183))));
        let _e204 = (_e188 + (((_e121 * _e173) + (_e126 * _e178)) + (_e131 * _e183)));
        let _e206 = (_e113 | 2u);
        let _e209 = storage_0_1_[_e206];
        let _e211 = (_e113 + 6u);
        let _e214 = storage_0_1_[_e211];
        let _e216 = (_e113 + 10u);
        let _e219 = storage_0_1_[_e216];
        let _e221 = (_e113 + 14u);
        let _e224 = storage_0_1_[_e221];
        let _e234 = (abs(_e224) + (((_e132 * abs(_e209)) + (_e133 * abs(_e214))) + (_e134 * abs(_e219))));
        let _e240 = (_e224 + (((_e121 * _e209) + (_e126 * _e214)) + (_e131 * _e219)));
        let _e244 = uniform_struct_0_0_.f23_.x;
        let _e248 = uniform_struct_0_0_.f24_.x;
        let _e252 = uniform_struct_0_0_.f25_.x;
        let _e256 = uniform_struct_0_0_.f26_.x;
        let _e272 = (_e256 + (((_e168 * _e244) + (_e204 * _e248)) + (_e240 * _e252)));
        let _e276 = uniform_struct_0_0_.f23_.y;
        let _e280 = uniform_struct_0_0_.f24_.y;
        let _e284 = uniform_struct_0_0_.f25_.y;
        let _e288 = uniform_struct_0_0_.f26_.y;
        let _e304 = (_e288 + (((_e168 * _e276) + (_e204 * _e280)) + (_e240 * _e284)));
        let _e308 = uniform_struct_0_0_.f23_.z;
        let _e312 = uniform_struct_0_0_.f24_.z;
        let _e316 = uniform_struct_0_0_.f25_.z;
        let _e320 = uniform_struct_0_0_.f26_.z;
        let _e336 = (_e320 + (((_e168 * _e308) + (_e204 * _e312)) + (_e240 * _e316)));
        let _e340 = uniform_struct_0_0_.f23_.w;
        let _e344 = uniform_struct_0_0_.f24_.w;
        let _e348 = uniform_struct_0_0_.f25_.w;
        let _e352 = uniform_struct_0_0_.f26_.w;
        let _e368 = (_e352 + (((_e168 * _e340) + (_e204 * _e344)) + (_e240 * _e348)));
        let _e375 = (((((abs(_e256) + (((_e162 * abs(_e244)) + (_e198 * abs(_e248))) + (_e234 * abs(_e252)))) + (abs(_e288) + (((_e162 * abs(_e276)) + (_e198 * abs(_e280))) + (_e234 * abs(_e284))))) + (abs(_e320) + (((_e162 * abs(_e308)) + (_e198 * abs(_e312))) + (_e234 * abs(_e316))))) + ((abs(_e352) + (((_e162 * abs(_e340)) + (_e198 * abs(_e344))) + (_e234 * abs(_e348)))) * 2f)) * 0.0000009536743f);
        let _e379 = storage_0_12_[(_e108 + _e75)];
        let _e380 = (_e379 * _e16);
        let _e383 = storage_0_13_[_e380];
        let _e388 = storage_0_13_[(_e380 + 1u)];
        let _e393 = storage_0_13_[(_e380 + 2u)];
        let _e394 = abs(_e383);
        let _e395 = abs(_e388);
        let _e396 = abs(_e393);
        let _e399 = storage_0_1_[_e113];
        let _e402 = storage_0_1_[_e139];
        let _e405 = storage_0_1_[_e144];
        let _e408 = storage_0_1_[_e149];
        let _e418 = (abs(_e408) + (((_e394 * abs(_e399)) + (_e395 * abs(_e402))) + (_e396 * abs(_e405))));
        let _e424 = (_e408 + (((_e383 * _e399) + (_e388 * _e402)) + (_e393 * _e405)));
        let _e427 = storage_0_1_[_e170];
        let _e430 = storage_0_1_[_e175];
        let _e433 = storage_0_1_[_e180];
        let _e436 = storage_0_1_[_e185];
        let _e446 = (abs(_e436) + (((_e394 * abs(_e427)) + (_e395 * abs(_e430))) + (_e396 * abs(_e433))));
        let _e452 = (_e436 + (((_e383 * _e427) + (_e388 * _e430)) + (_e393 * _e433)));
        let _e455 = storage_0_1_[_e206];
        let _e458 = storage_0_1_[_e211];
        let _e461 = storage_0_1_[_e216];
        let _e464 = storage_0_1_[_e221];
        let _e474 = (abs(_e464) + (((_e394 * abs(_e455)) + (_e395 * abs(_e458))) + (_e396 * abs(_e461))));
        let _e480 = (_e464 + (((_e383 * _e455) + (_e388 * _e458)) + (_e393 * _e461)));
        let _e484 = uniform_struct_0_0_.f23_.x;
        let _e488 = uniform_struct_0_0_.f24_.x;
        let _e492 = uniform_struct_0_0_.f25_.x;
        let _e496 = uniform_struct_0_0_.f26_.x;
        let _e512 = (_e496 + (((_e424 * _e484) + (_e452 * _e488)) + (_e480 * _e492)));
        let _e516 = uniform_struct_0_0_.f23_.y;
        let _e520 = uniform_struct_0_0_.f24_.y;
        let _e524 = uniform_struct_0_0_.f25_.y;
        let _e528 = uniform_struct_0_0_.f26_.y;
        let _e544 = (_e528 + (((_e424 * _e516) + (_e452 * _e520)) + (_e480 * _e524)));
        let _e548 = uniform_struct_0_0_.f23_.z;
        let _e552 = uniform_struct_0_0_.f24_.z;
        let _e556 = uniform_struct_0_0_.f25_.z;
        let _e560 = uniform_struct_0_0_.f26_.z;
        let _e576 = (_e560 + (((_e424 * _e548) + (_e452 * _e552)) + (_e480 * _e556)));
        let _e580 = uniform_struct_0_0_.f23_.w;
        let _e584 = uniform_struct_0_0_.f24_.w;
        let _e588 = uniform_struct_0_0_.f25_.w;
        let _e592 = uniform_struct_0_0_.f26_.w;
        let _e608 = (_e592 + (((_e424 * _e580) + (_e452 * _e584)) + (_e480 * _e588)));
        let _e615 = (((((abs(_e496) + (((_e418 * abs(_e484)) + (_e446 * abs(_e488))) + (_e474 * abs(_e492)))) + (abs(_e528) + (((_e418 * abs(_e516)) + (_e446 * abs(_e520))) + (_e474 * abs(_e524))))) + (abs(_e560) + (((_e418 * abs(_e548)) + (_e446 * abs(_e552))) + (_e474 * abs(_e556))))) + ((abs(_e592) + (((_e418 * abs(_e580)) + (_e446 * abs(_e584))) + (_e474 * abs(_e588)))) * 2f)) * 0.0000009536743f);
        let _e619 = storage_0_12_[(_e108 + _e80)];
        let _e620 = (_e619 * _e16);
        let _e623 = storage_0_13_[_e620];
        let _e628 = storage_0_13_[(_e620 + 1u)];
        let _e633 = storage_0_13_[(_e620 + 2u)];
        let _e634 = abs(_e623);
        let _e635 = abs(_e628);
        let _e636 = abs(_e633);
        let _e639 = storage_0_1_[_e113];
        let _e642 = storage_0_1_[_e139];
        let _e645 = storage_0_1_[_e144];
        let _e648 = storage_0_1_[_e149];
        let _e658 = (abs(_e648) + (((_e634 * abs(_e639)) + (_e635 * abs(_e642))) + (_e636 * abs(_e645))));
        let _e664 = (_e648 + (((_e623 * _e639) + (_e628 * _e642)) + (_e633 * _e645)));
        let _e667 = storage_0_1_[_e170];
        let _e670 = storage_0_1_[_e175];
        let _e673 = storage_0_1_[_e180];
        let _e676 = storage_0_1_[_e185];
        let _e686 = (abs(_e676) + (((_e634 * abs(_e667)) + (_e635 * abs(_e670))) + (_e636 * abs(_e673))));
        let _e692 = (_e676 + (((_e623 * _e667) + (_e628 * _e670)) + (_e633 * _e673)));
        let _e695 = storage_0_1_[_e206];
        let _e698 = storage_0_1_[_e211];
        let _e701 = storage_0_1_[_e216];
        let _e704 = storage_0_1_[_e221];
        let _e714 = (abs(_e704) + (((_e634 * abs(_e695)) + (_e635 * abs(_e698))) + (_e636 * abs(_e701))));
        let _e720 = (_e704 + (((_e623 * _e695) + (_e628 * _e698)) + (_e633 * _e701)));
        let _e724 = uniform_struct_0_0_.f23_.x;
        let _e728 = uniform_struct_0_0_.f24_.x;
        let _e732 = uniform_struct_0_0_.f25_.x;
        let _e736 = uniform_struct_0_0_.f26_.x;
        let _e752 = (_e736 + (((_e664 * _e724) + (_e692 * _e728)) + (_e720 * _e732)));
        let _e756 = uniform_struct_0_0_.f23_.y;
        let _e760 = uniform_struct_0_0_.f24_.y;
        let _e764 = uniform_struct_0_0_.f25_.y;
        let _e768 = uniform_struct_0_0_.f26_.y;
        let _e784 = (_e768 + (((_e664 * _e756) + (_e692 * _e760)) + (_e720 * _e764)));
        let _e788 = uniform_struct_0_0_.f23_.z;
        let _e792 = uniform_struct_0_0_.f24_.z;
        let _e796 = uniform_struct_0_0_.f25_.z;
        let _e800 = uniform_struct_0_0_.f26_.z;
        let _e816 = (_e800 + (((_e664 * _e788) + (_e692 * _e792)) + (_e720 * _e796)));
        let _e820 = uniform_struct_0_0_.f23_.w;
        let _e824 = uniform_struct_0_0_.f24_.w;
        let _e828 = uniform_struct_0_0_.f25_.w;
        let _e832 = uniform_struct_0_0_.f26_.w;
        let _e848 = (_e832 + (((_e664 * _e820) + (_e692 * _e824)) + (_e720 * _e828)));
        let _e855 = (((((abs(_e736) + (((_e658 * abs(_e724)) + (_e686 * abs(_e728))) + (_e714 * abs(_e732)))) + (abs(_e768) + (((_e658 * abs(_e756)) + (_e686 * abs(_e760))) + (_e714 * abs(_e764))))) + (abs(_e800) + (((_e658 * abs(_e788)) + (_e686 * abs(_e792))) + (_e714 * abs(_e796))))) + ((abs(_e832) + (((_e658 * abs(_e820)) + (_e686 * abs(_e824))) + (_e714 * abs(_e828)))) * 2f)) * 0.0000009536743f);
        let _e858 = uniform_struct_0_0_.f21_;
        let _e860 = (_e858 == 0u);
        let _e864 = ((0.125f / _e30) + 1f);
        let _e868 = ((0.125f / _e31) + 1f);
        let _e869 = (_e864 * _e368);
        let _e871 = ((_e272 + _e869) + _e375);
        let _e872 = (_e864 * _e608);
        let _e874 = ((_e512 + _e872) + _e615);
        let _e876 = select(_e871, _e874, (_e874 > _e871));
        let _e877 = (_e864 * _e848);
        let _e879 = ((_e752 + _e877) + _e855);
        let _e881 = select(_e876, _e879, (_e879 > _e876));
        let _e883 = ((_e869 - _e272) + _e375);
        let _e885 = ((_e872 - _e512) + _e615);
        let _e887 = select(_e883, _e885, (_e885 > _e883));
        let _e889 = ((_e877 - _e752) + _e855);
        let _e891 = select(_e887, _e889, (_e889 > _e887));
        let _e892 = (_e868 * _e368);
        let _e894 = ((_e304 + _e892) + _e375);
        let _e895 = (_e868 * _e608);
        let _e897 = ((_e544 + _e895) + _e615);
        let _e899 = select(_e894, _e897, (_e897 > _e894));
        let _e900 = (_e868 * _e848);
        let _e902 = ((_e784 + _e900) + _e855);
        let _e904 = select(_e899, _e902, (_e902 > _e899));
        let _e906 = ((_e892 - _e304) + _e375);
        let _e908 = ((_e895 - _e544) + _e615);
        let _e910 = select(_e906, _e908, (_e908 > _e906));
        let _e912 = ((_e900 - _e784) + _e855);
        let _e914 = select(_e910, _e912, (_e912 > _e910));
        let _e925 = (_e375 + (select((_e368 - _e336), _e336, _e860) + (abs(_e368) * 0.0009765625f)));
        let _e930 = (_e615 + (select((_e608 - _e576), _e576, _e860) + (abs(_e608) * 0.0009765625f)));
        let _e932 = select(_e925, _e930, (_e930 > _e925));
        let _e937 = (_e855 + (select((_e848 - _e816), _e816, _e860) + (abs(_e848) * 0.0009765625f)));
        let _e939 = select(_e932, _e937, (_e937 > _e932));
        let _e941 = select(_e881, _e891, (_e891 < _e881));
        let _e943 = select(_e904, _e914, (_e914 < _e904));
        let _e945 = select(_e943, _e939, (_e939 < _e943));
        if (select(_e941, _e945, (_e945 < _e941)) < 0f) {
            return;
        }
        let _e950 = (_e368 - _e375);
        let _e951 = (_e608 - _e615);
        let _e953 = select(_e950, _e951, (_e951 < _e950));
        let _e954 = (_e848 - _e855);
        if (select(_e953, _e954, (_e954 < _e953)) > 0.000001f) {
            let _e960 = (_e30 * 0.5f);
            let _e962 = (_e31 * 0.5f);
            let _e963 = (_e272 / _e368);
            let _e964 = (_e304 / _e368);
            let _e965 = (_e375 / _e950);
            let _e967 = (_e960 + (_e960 * _e963));
            let _e969 = (_e962 + (_e962 * _e964));
            let _e974 = (_e960 * (_e965 * (abs(_e963) + 1f)));
            let _e979 = (_e962 * (_e965 * (abs(_e964) + 1f)));
            let _e980 = (_e512 / _e608);
            let _e981 = (_e544 / _e608);
            let _e982 = (_e615 / _e951);
            let _e984 = (_e960 + (_e960 * _e980));
            let _e986 = (_e962 + (_e962 * _e981));
            let _e991 = (_e960 * (_e982 * (abs(_e980) + 1f)));
            let _e996 = (_e962 * (_e982 * (abs(_e981) + 1f)));
            let _e997 = (_e752 / _e848);
            let _e998 = (_e784 / _e848);
            let _e999 = (_e855 / _e954);
            let _e1001 = (_e960 + (_e960 * _e997));
            let _e1003 = (_e962 + (_e962 * _e998));
            let _e1008 = (_e960 * (_e999 * (abs(_e997) + 1f)));
            let _e1013 = (_e962 * (_e999 * (abs(_e998) + 1f)));
            let _e1015 = select(_e974, _e991, (_e991 > _e974));
            let _e1019 = select(_e979, _e996, (_e996 > _e979));
            let _e1023 = (select(_e1015, _e1008, (_e1008 > _e1015)) + 0.0625f);
            let _e1025 = (select(_e1019, _e1013, (_e1013 > _e1019)) + 0.0625f);
            let _e1026 = (_e984 - _e967);
            let _e1027 = (_e986 - _e969);
            let _e1028 = (_e1001 - _e967);
            let _e1029 = (_e1003 - _e969);
            if (((((_e1023 * 8f) * _e1025) + (((_e1026 * _e1029) - (_e1027 * _e1028)) + (((abs(_e1027) + abs(_e1029)) * (_e1023 * 2f)) + ((abs(_e1026) + abs(_e1028)) * (_e1025 * 2f))))) * f32(_e22)) < 0f) {
                return;
            }
            let _e1055 = select(_e967, _e984, (_e984 < _e967));
            let _e1059 = select(_e967, _e984, (_e984 > _e967));
            if (ceil(((select(_e1055, _e1001, (_e1001 < _e1055)) - _e1023) + -0.5f)) > floor(((select(_e1059, _e1001, (_e1001 > _e1059)) + _e1023) + -0.5f))) {
                return;
            }
            let _e1072 = select(_e969, _e986, (_e986 < _e969));
            let _e1076 = select(_e969, _e986, (_e986 > _e969));
            if (ceil(((select(_e1072, _e1003, (_e1003 < _e1072)) - _e1025) + -0.5f)) > floor(((select(_e1076, _e1003, (_e1003 > _e1076)) + _e1025) + -0.5f))) {
                return;
            }
            let _e1091 = atomicAdd((&atomic_storage_0_6_[_e7]), 3u);
            let _e1093 = (_e36 << 6u);
            storage_0_14_[_e1091] = (_e71 + _e1093);
            storage_0_14_[(_e1091 + 1u)] = (_e75 + _e1093);
            storage_0_14_[(_e1091 + 2u)] = (_e80 + _e1093);
        } else {
            let _e1110 = atomicAdd((&atomic_storage_0_6_[_e7]), 3u);
            let _e1112 = (_e36 << 6u);
            storage_0_14_[_e1110] = (_e71 + _e1112);
            storage_0_14_[(_e1110 + 1u)] = (_e75 + _e1112);
            storage_0_14_[(_e1110 + 2u)] = (_e80 + _e1112);
        }
    }
    return;
}

@compute @workgroup_size(64, 1, 1)
fn cs_main_meshlet_walk(@builtin(global_invocation_id) global_invocation_id_10: vec3<u32>, @builtin(local_invocation_index) local_invocation_index: u32) {
    var _0_u002e_sroa_u002e_0_u002e_0_: u32;
    var _0_u002e_sroa_u002e_0_u002e_0_u002e_off0_: bool;
    var _68_u002e_sink: u32;
    var child_base_u002e_sroa_u002e_0_u002e_0_: u32;
    var child_u002e_sroa_u002e_0_u002e_0_: u32;
    var children_u002e_sroa_u002e_0_u002e_0_: u32;
    var count_u002e_sroa_u002e_0_u002e_0_: u32;
    var count_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: u32;
    var count_u002e_sroa_u002e_0_u002e_1_: u32;
    var expanded_u002e_sroa_u002e_0_u002e_1_: u32;
    var expanded_u002e_sroa_u002e_10_u002e_1_: u32;
    var expanded_u002e_sroa_u002e_14_u002e_1_: u32;
    var expanded_u002e_sroa_u002e_6_u002e_1_: u32;
    var hits_u002e_sroa_u002e_0_u002e_0_: u32;
    var hits_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: u32;
    var hits_u002e_sroa_u002e_0_u002e_1_: u32;
    var member_u002e_sroa_u002e_0_u002e_0_: u32;
    var member_u002e_sroa_u002e_0_u002e_0_1: u32;
    var out_u002e_count_u002e_sroa_u002e_0_u002e_1_: u32;
    var out_u002e_hits_u002e_sroa_u002e_0_u002e_1_: u32;
    var pair_base_u002e_sroa_u002e_0_u002e_0_: u32;
    var pairs_u002e_sroa_u002e_0_u002e_0_: u32;
    var queued_u002e_sroa_u002e_0_u002e_0_: u32;
    var share_u002e_sroa_u002e_0_u002e_sroa_u002e_11_u002e_0_: f32;
    var share_u002e_sroa_u002e_0_u002e_sroa_u002e_12_u002e_0_: f32;
    var share_u002e_sroa_u002e_0_u002e_sroa_u002e_13_u002e_0_: f32;
    var share_u002e_sroa_u002e_0_u002e_sroa_u002e_14_u002e_0_: f32;
    var share_u002e_sroa_u002e_0_u002e_sroa_u002e_15_u002e_0_: f32;
    var share_u002e_sroa_u002e_0_u002e_sroa_u002e_16_u002e_0_: f32;
    var share_u002e_sroa_u002e_0_u002e_sroa_u002e_17_u002e_0_: f32;
    var share_u002e_sroa_u002e_0_u002e_sroa_u002e_18_u002e_0_: f32;
    var share_u002e_sroa_u002e_0_u002e_sroa_u002e_19_u002e_0_: f32;
    var share_u002e_sroa_u002e_0_u002e_sroa_u002e_20_u002e_0_: f32;
    var share_u002e_sroa_u002e_0_u002e_sroa_u002e_21_u002e_0_: f32;
    var share_u002e_sroa_u002e_0_u002e_sroa_u002e_9_u002e_0_: f32;
    var share_u002e_sroa_u002e_12_u002e_0_: u32;
    var share_u002e_sroa_u002e_15_u002e_0_: u32;
    var share_u002e_sroa_u002e_19_u002e_0_: u32;
    var share_u002e_sroa_u002e_23_u002e_0_: u32;
    var share_u002e_sroa_u002e_26_u002e_0_: u32;
    var share_u002e_sroa_u002e_30_u002e_0_: u32;
    var share_u002e_sroa_u002e_7_u002e_0_: u32;
    var share_u002e_sroa_u002e_9_u002e_0_: u32;
    var slot_u002e_sroa_u002e_0_u002e_0_: u32;
    var slot_u002e_sroa_u002e_0_u002e_1_: u32;

    let _e6 = uniform_struct_0_0_.f6_.x;
    let _e10 = uniform_struct_0_0_.f6_.y;
    let _e14 = uniform_struct_0_0_.f6_.z;
    let _e17 = uniform_struct_0_0_.f20_;
    let _e20 = uniform_struct_0_0_.f19_;
    let _e23 = uniform_struct_0_0_.f7_;
    let _e26 = uniform_struct_0_15_.f0_;
    let _e29 = uniform_struct_0_15_.f1_;
    let _e32 = uniform_struct_0_15_.f2_;
    let _e35 = uniform_struct_0_15_.f3_;
    let _e38 = uniform_struct_0_15_.f4_;
    let _e41 = uniform_struct_0_15_.f5_;
    let _e44 = uniform_struct_0_15_.f6_;
    let _e47 = uniform_struct_0_15_.f7_;
    let _e52 = (((_e26 << 6u) * global_invocation_id_10.y) + global_invocation_id_10.x);
    let _e54 = (_e41 + 1u);
    let _e57 = storage_0_18_[_e41];
    let _e58 = (_e57 + _e54);
    let _e60 = (_e29 << 1u);
    let _e63 = ((_e44 << 1u) + _e38);
    let _e69 = select(0u, _e60, ((_e32 & 1u) != 0u));
    let _e71 = (local_invocation_index == 0u);
    if _e71 {
        atomicStore((&workgroup_atomics[1u]), 0u);
        atomicStore((&workgroup_atomics[2u]), 0u);
        let _e83 = atomicAdd((&atomic_storage_0_19_[_e32]), 0u);
        atomicStore((&workgroup_atomics[0u]), _e83);
    }
    workgroupBarrier();
    let _e90 = atomicLoad((&workgroup_atomics[0u]));
    if ((_e52 < _e47) & (_e52 < _e90)) {
        if (_e32 == 0u) {
            let _e98 = storage_0_18_[_e41];
            let _e100 = max(_e98, 1u);
            let _e101 = (_e52 / _e100);
            let _e105 = storage_0_2_[(_e101 + _e23)];
            _68_u002e_sink = ((_e52 - (_e101 * _e100)) + _e54);
            queued_u002e_sroa_u002e_0_u002e_0_ = _e105;
        } else {
            let _e114 = ((_e63 + _e69) + (_e52 << 1u));
            let _e117 = storage_0_18_[_e114];
            _68_u002e_sink = (_e114 + 1u);
            queued_u002e_sroa_u002e_0_u002e_0_ = _e117;
        }
        let _e123 = _68_u002e_sink;
        let _e125 = queued_u002e_sroa_u002e_0_u002e_0_;
        let _e128 = storage_0_18_[_e123];
        let _e130 = (_e125 & 2147483647u);
        let _e132 = (_e130 * 52u);
        let _e135 = storage_0_1_[_e132];
        let _e140 = storage_0_1_[(_e132 | 1u)];
        let _e145 = storage_0_1_[(_e132 | 2u)];
        let _e150 = storage_0_1_[(_e132 + 4u)];
        let _e155 = storage_0_1_[(_e132 + 5u)];
        let _e160 = storage_0_1_[(_e132 + 6u)];
        let _e165 = storage_0_1_[(_e132 + 8u)];
        let _e170 = storage_0_1_[(_e132 + 9u)];
        let _e175 = storage_0_1_[(_e132 + 10u)];
        let _e180 = storage_0_1_[(_e132 + 12u)];
        let _e185 = storage_0_1_[(_e132 + 13u)];
        let _e190 = storage_0_1_[(_e132 + 14u)];
        let _e192 = (_e125 & 2147483648u);
        if (_e192 == 0u) {
            let _e196 = (_e128 * 12u);
            let _e202 = storage_0_18_[((_e58 + 4u) + _e196)];
            let _e203 = bitcast<f32>(_e202);
            let _e209 = storage_0_18_[((_e58 + 5u) + _e196)];
            let _e210 = bitcast<f32>(_e209);
            let _e216 = storage_0_18_[((_e58 + 6u) + _e196)];
            let _e217 = bitcast<f32>(_e216);
            let _e223 = storage_0_18_[((_e58 + 7u) + _e196)];
            let _e245 = abs((((_e135 * _e150) + (_e140 * _e155)) + (_e145 * _e160)));
            let _e251 = abs((((_e135 * _e165) + (_e140 * _e170)) + (_e145 * _e175)));
            let _e257 = abs((((_e150 * _e165) + (_e155 * _e170)) + (_e160 * _e175)));
            let _e259 = (((((_e135 * _e135) + (_e140 * _e140)) + (_e145 * _e145)) + _e245) + _e251);
            let _e261 = (((((_e150 * _e150) + (_e155 * _e155)) + (_e160 * _e160)) + _e245) + _e257);
            let _e263 = select(_e259, _e261, (_e261 > _e259));
            let _e265 = (((((_e165 * _e165) + (_e170 * _e170)) + (_e175 * _e175)) + _e251) + _e257);
            let _e269 = (sqrt(select(_e263, _e265, (_e265 > _e263))) * bitcast<f32>(_e223));
            let _e270 = (_e135 * _e203);
            let _e271 = (_e150 * _e210);
            let _e272 = (_e165 * _e217);
            let _e275 = (_e180 + ((_e270 + _e271) + _e272));
            let _e283 = (_e140 * _e203);
            let _e284 = (_e155 * _e210);
            let _e285 = (_e170 * _e217);
            let _e288 = (_e185 + ((_e283 + _e284) + _e285));
            let _e296 = (_e145 * _e203);
            let _e297 = (_e160 * _e210);
            let _e298 = (_e175 * _e217);
            let _e301 = (_e190 + ((_e296 + _e297) + _e298));
            let _e315 = ((((((abs(_e270) + abs(_e271)) + abs(_e272)) + abs(_e180)) + (((abs(_e283) + abs(_e284)) + abs(_e285)) + abs(_e185))) + (((abs(_e296) + abs(_e297)) + abs(_e298)) + abs(_e190))) * 0.0000009536743f);
            let _e316 = ((_e269 + (_e269 * 0.00390625f)) + _e315);
            let _e320 = (_e315 + (_e316 + (_e316 * 0.00390625f)));
            let _e323 = uniform_struct_0_0_.f0_;
            let _e330 = uniform_struct_0_0_.f0_.w;
            let _e335 = ((abs(_e330) * 0.0000009536743f) + (dot(vec4<f32>(_e275, _e288, _e301, 1f), _e323) + _e320));
            let _e338 = uniform_struct_0_0_.f1_;
            let _e345 = uniform_struct_0_0_.f1_.w;
            let _e350 = ((abs(_e345) * 0.0000009536743f) + (dot(vec4<f32>(_e275, _e288, _e301, 1f), _e338) + _e320));
            let _e353 = uniform_struct_0_0_.f2_;
            let _e360 = uniform_struct_0_0_.f2_.w;
            let _e365 = ((dot(vec4<f32>(_e275, _e288, _e301, 1f), _e353) + _e320) + (abs(_e360) * 0.0000009536743f));
            let _e368 = uniform_struct_0_0_.f3_;
            let _e375 = uniform_struct_0_0_.f3_.w;
            let _e380 = ((_e320 + dot(vec4<f32>(_e275, _e288, _e301, 1f), _e368)) + (abs(_e375) * 0.0000009536743f));
            let _e383 = uniform_struct_0_0_.f4_;
            let _e390 = uniform_struct_0_0_.f4_.w;
            let _e395 = ((_e320 + dot(vec4<f32>(_e275, _e288, _e301, 1f), _e383)) + (abs(_e390) * 0.0000009536743f));
            let _e398 = uniform_struct_0_0_.f5_;
            let _e405 = uniform_struct_0_0_.f5_.w;
            let _e410 = ((_e320 + dot(vec4<f32>(_e275, _e288, _e301, 1f), _e398)) + (abs(_e405) * 0.0000009536743f));
            let _e412 = select(_e335, _e350, (_e350 < _e335));
            let _e414 = select(_e365, _e380, (_e380 < _e365));
            let _e416 = select(_e412, _e414, (_e414 < _e412));
            let _e418 = select(_e395, _e410, (_e410 < _e395));
            let _e420 = select(_e416, _e418, (_e418 < _e416));
            if (_e420 < 0f) {
                _0_u002e_sroa_u002e_0_u002e_0_ = 4294967295u;
            } else {
                _0_u002e_sroa_u002e_0_u002e_0_ = select(0u, 2147483648u, (_e420 > (_e320 + _e320)));
            }
        } else {
            _0_u002e_sroa_u002e_0_u002e_0_ = _e192;
        }
        let _e433 = _0_u002e_sroa_u002e_0_u002e_0_;
        if (_e433 == 4294967295u) {
            share_u002e_sroa_u002e_0_u002e_sroa_u002e_9_u002e_0_ = _e135;
            share_u002e_sroa_u002e_0_u002e_sroa_u002e_11_u002e_0_ = _e140;
            share_u002e_sroa_u002e_0_u002e_sroa_u002e_12_u002e_0_ = _e145;
            share_u002e_sroa_u002e_0_u002e_sroa_u002e_13_u002e_0_ = _e150;
            share_u002e_sroa_u002e_0_u002e_sroa_u002e_14_u002e_0_ = _e155;
            share_u002e_sroa_u002e_0_u002e_sroa_u002e_15_u002e_0_ = _e160;
            share_u002e_sroa_u002e_0_u002e_sroa_u002e_16_u002e_0_ = _e165;
            share_u002e_sroa_u002e_0_u002e_sroa_u002e_17_u002e_0_ = _e170;
            share_u002e_sroa_u002e_0_u002e_sroa_u002e_18_u002e_0_ = _e175;
            share_u002e_sroa_u002e_0_u002e_sroa_u002e_19_u002e_0_ = _e180;
            share_u002e_sroa_u002e_0_u002e_sroa_u002e_20_u002e_0_ = _e185;
            share_u002e_sroa_u002e_0_u002e_sroa_u002e_21_u002e_0_ = _e190;
            share_u002e_sroa_u002e_30_u002e_0_ = 0u;
            share_u002e_sroa_u002e_26_u002e_0_ = 0u;
            share_u002e_sroa_u002e_23_u002e_0_ = 0u;
            share_u002e_sroa_u002e_19_u002e_0_ = 0u;
            share_u002e_sroa_u002e_15_u002e_0_ = 0u;
            share_u002e_sroa_u002e_12_u002e_0_ = 0u;
            share_u002e_sroa_u002e_9_u002e_0_ = 0u;
            share_u002e_sroa_u002e_7_u002e_0_ = _e130;
        } else {
            let _e464 = (_e128 * 12u);
            let _e468 = storage_0_18_[(_e464 + _e58)];
            let _e469 = bitcast<f32>(_e468);
            let _e475 = storage_0_18_[((_e58 + 1u) + _e464)];
            let _e476 = bitcast<f32>(_e475);
            let _e482 = storage_0_18_[((_e58 + 2u) + _e464)];
            let _e483 = bitcast<f32>(_e482);
            let _e489 = storage_0_18_[((_e58 + 3u) + _e464)];
            let _e496 = storage_0_18_[((_e58 + 8u) + _e464)];
            let _e497 = bitcast<f32>(_e496);
            let _e502 = (((_e135 * _e135) + (_e140 * _e140)) + (_e145 * _e145));
            let _e507 = (((_e150 * _e150) + (_e155 * _e155)) + (_e160 * _e160));
            let _e509 = select(_e502, _e507, (_e507 > _e502));
            let _e514 = (((_e165 * _e165) + (_e170 * _e170)) + (_e175 * _e175));
            let _e516 = select(_e509, _e514, (_e514 > _e509));
            let _e517 = sqrt(_e516);
            let _e518 = (_e135 * _e469);
            let _e519 = (_e150 * _e476);
            let _e520 = (_e165 * _e483);
            let _e524 = ((_e180 + ((_e518 + _e519) + _e520)) - _e6);
            let _e534 = (_e140 * _e469);
            let _e535 = (_e155 * _e476);
            let _e536 = (_e170 * _e483);
            let _e540 = ((_e185 + ((_e534 + _e535) + _e536)) - _e10);
            let _e550 = (_e145 * _e469);
            let _e551 = (_e160 * _e476);
            let _e552 = (_e175 * _e483);
            let _e556 = ((_e190 + ((_e550 + _e551) + _e552)) - _e14);
            let _e571 = sqrt(((_e556 * _e556) + ((_e524 * _e524) + (_e540 * _e540))));
            let _e572 = (_e517 * bitcast<f32>(_e489));
            if select(!((((((_e17 * (_e517 * _e497)) * 1.0002441f) - (_e571 - _e572)) + ((((((abs(_e550) + abs(_e551)) + abs(_e552)) + abs(_e190)) + abs(_e14)) + (((((abs(_e534) + abs(_e535)) + abs(_e536)) + abs(_e185)) + abs(_e10)) + (((((abs(_e518) + abs(_e519)) + abs(_e520)) + abs(_e180)) + abs(_e6)) + (_e572 + _e571)))) * 0.00024414063f)) <= 0f)), (_e497 < 0f), !((_e497 > 0f))) {
                let _e596 = (_e128 << 1u);
                let _e599 = storage_0_18_[_e596];
                let _e604 = storage_0_18_[(_e596 | 1u)];
                if (bitcast<i32>(_e604) > bitcast<i32>(4294967295u)) {
                    expanded_u002e_sroa_u002e_0_u002e_1_ = _e599;
                    expanded_u002e_sroa_u002e_6_u002e_1_ = _e604;
                    expanded_u002e_sroa_u002e_10_u002e_1_ = 0u;
                    expanded_u002e_sroa_u002e_14_u002e_1_ = 0u;
                } else {
                    expanded_u002e_sroa_u002e_0_u002e_1_ = 0u;
                    expanded_u002e_sroa_u002e_6_u002e_1_ = 0u;
                    expanded_u002e_sroa_u002e_10_u002e_1_ = _e599;
                    expanded_u002e_sroa_u002e_14_u002e_1_ = (_e604 & 2147483647u);
                }
            } else {
                expanded_u002e_sroa_u002e_0_u002e_1_ = 0u;
                expanded_u002e_sroa_u002e_6_u002e_1_ = 0u;
                expanded_u002e_sroa_u002e_10_u002e_1_ = 0u;
                expanded_u002e_sroa_u002e_14_u002e_1_ = 0u;
            }
            let _e632 = expanded_u002e_sroa_u002e_0_u002e_1_;
            let _e634 = expanded_u002e_sroa_u002e_6_u002e_1_;
            let _e636 = expanded_u002e_sroa_u002e_10_u002e_1_;
            let _e638 = expanded_u002e_sroa_u002e_14_u002e_1_;
            if (_e638 == 0u) {
                count_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = 0u;
                hits_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = 0u;
            } else {
                hits_u002e_sroa_u002e_0_u002e_0_ = 0u;
                count_u002e_sroa_u002e_0_u002e_0_ = 0u;
                member_u002e_sroa_u002e_0_u002e_0_ = 0u;
                loop {
                    let _e652 = hits_u002e_sroa_u002e_0_u002e_0_;
                    let _e654 = count_u002e_sroa_u002e_0_u002e_0_;
                    let _e656 = member_u002e_sroa_u002e_0_u002e_0_;
                    let _e660 = storage_0_18_[(_e656 + _e636)];
                    let _e663 = ((_e660 * 12u) + _e20);
                    let _e670 = storage_0_5_[_e663];
                    let _e675 = storage_0_5_[(_e663 + 1u)];
                    let _e680 = storage_0_5_[(_e663 + 2u)];
                    let _e683 = storage_0_5_[(_e663 + 3u)];
                    let _e686 = storage_0_5_[(_e663 + 8u)];
                    let _e695 = storage_0_5_[(_e663 + 4u)];
                    let _e700 = storage_0_5_[(_e663 + 5u)];
                    let _e705 = storage_0_5_[(_e663 + 6u)];
                    let _e708 = storage_0_5_[(_e663 + 7u)];
                    let _e711 = storage_0_5_[(_e663 + 9u)];
                    let _e712 = sqrt(_e516);
                    let _e713 = (_e135 * _e670);
                    let _e714 = (_e150 * _e675);
                    let _e715 = (_e165 * _e680);
                    let _e719 = ((_e180 + ((_e713 + _e714) + _e715)) - _e6);
                    let _e729 = (_e140 * _e670);
                    let _e730 = (_e155 * _e675);
                    let _e731 = (_e170 * _e680);
                    let _e735 = ((_e185 + ((_e729 + _e730) + _e731)) - _e10);
                    let _e745 = (_e145 * _e670);
                    let _e746 = (_e160 * _e675);
                    let _e747 = (_e175 * _e680);
                    let _e751 = ((_e190 + ((_e745 + _e746) + _e747)) - _e14);
                    let _e766 = sqrt(((_e751 * _e751) + ((_e719 * _e719) + (_e735 * _e735))));
                    let _e767 = (_e683 * _e712);
                    let _e790 = (_e135 * _e695);
                    let _e791 = (_e150 * _e700);
                    let _e792 = (_e165 * _e705);
                    let _e796 = ((_e180 + ((_e790 + _e791) + _e792)) - _e6);
                    let _e806 = (_e140 * _e695);
                    let _e807 = (_e155 * _e700);
                    let _e808 = (_e170 * _e705);
                    let _e812 = ((_e185 + ((_e806 + _e807) + _e808)) - _e10);
                    let _e822 = (_e145 * _e695);
                    let _e823 = (_e160 * _e700);
                    let _e824 = (_e175 * _e705);
                    let _e828 = ((_e190 + ((_e822 + _e823) + _e824)) - _e14);
                    let _e843 = sqrt(((_e828 * _e828) + ((_e796 * _e796) + (_e812 * _e812))));
                    let _e844 = (_e708 * _e712);
                    if !(((select(0f, 1f, select(((((_e17 * (_e686 * _e712)) * 0.9999962f) - (_e766 - _e767)) > ((((((abs(_e745) + abs(_e746)) + abs(_e747)) + abs(_e190)) + abs(_e14)) + (((((abs(_e729) + abs(_e730)) + abs(_e731)) + abs(_e185)) + abs(_e10)) + (((((abs(_e713) + abs(_e714)) + abs(_e715)) + abs(_e180)) + abs(_e6)) + (_e767 + _e766)))) * 0.0000038146973f)), (_e686 < 0f), !((_e686 > 0f)))) + select(1f, 0f, select((((((_e17 * (_e711 * _e712)) * 1.0000038f) - (_e843 - _e844)) + ((((((abs(_e822) + abs(_e823)) + abs(_e824)) + abs(_e190)) + abs(_e14)) + (((((abs(_e806) + abs(_e807)) + abs(_e808)) + abs(_e185)) + abs(_e10)) + (((((abs(_e790) + abs(_e791)) + abs(_e792)) + abs(_e180)) + abs(_e6)) + (_e844 + _e843)))) * 0.0000038146973f)) > 0f), (_e711 < 0f), !((_e711 > 0f))))) <= 0f)) {
                        count_u002e_sroa_u002e_0_u002e_1_ = _e654;
                        hits_u002e_sroa_u002e_0_u002e_1_ = _e652;
                    } else {
                        let _e876 = (_e654 + 1u);
                        if (_e656 < 32u) {
                            count_u002e_sroa_u002e_0_u002e_1_ = _e876;
                            hits_u002e_sroa_u002e_0_u002e_1_ = (_e652 | (1u << _e656));
                        } else {
                            count_u002e_sroa_u002e_0_u002e_1_ = _e876;
                            hits_u002e_sroa_u002e_0_u002e_1_ = _e652;
                        }
                    }
                    let _e887 = count_u002e_sroa_u002e_0_u002e_1_;
                    out_u002e_count_u002e_sroa_u002e_0_u002e_1_ = _e887;
                    let _e890 = hits_u002e_sroa_u002e_0_u002e_1_;
                    out_u002e_hits_u002e_sroa_u002e_0_u002e_1_ = _e890;
                    let _e893 = (_e656 + 1u);
                    if (_e893 == _e638) {
                        count_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e887;
                        hits_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e890;
                        break;
                    } else {
                        hits_u002e_sroa_u002e_0_u002e_0_ = _e890;
                        count_u002e_sroa_u002e_0_u002e_0_ = _e887;
                        member_u002e_sroa_u002e_0_u002e_0_ = _e893;
                        continue;
                    }
                }
            }
            let _e905 = count_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
            let _e907 = hits_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
            share_u002e_sroa_u002e_0_u002e_sroa_u002e_9_u002e_0_ = _e135;
            share_u002e_sroa_u002e_0_u002e_sroa_u002e_11_u002e_0_ = _e140;
            share_u002e_sroa_u002e_0_u002e_sroa_u002e_12_u002e_0_ = _e145;
            share_u002e_sroa_u002e_0_u002e_sroa_u002e_13_u002e_0_ = _e150;
            share_u002e_sroa_u002e_0_u002e_sroa_u002e_14_u002e_0_ = _e155;
            share_u002e_sroa_u002e_0_u002e_sroa_u002e_15_u002e_0_ = _e160;
            share_u002e_sroa_u002e_0_u002e_sroa_u002e_16_u002e_0_ = _e165;
            share_u002e_sroa_u002e_0_u002e_sroa_u002e_17_u002e_0_ = _e170;
            share_u002e_sroa_u002e_0_u002e_sroa_u002e_18_u002e_0_ = _e175;
            share_u002e_sroa_u002e_0_u002e_sroa_u002e_19_u002e_0_ = _e180;
            share_u002e_sroa_u002e_0_u002e_sroa_u002e_20_u002e_0_ = _e185;
            share_u002e_sroa_u002e_0_u002e_sroa_u002e_21_u002e_0_ = _e190;
            share_u002e_sroa_u002e_30_u002e_0_ = _e905;
            share_u002e_sroa_u002e_26_u002e_0_ = _e907;
            share_u002e_sroa_u002e_23_u002e_0_ = (_e433 | _e130);
            share_u002e_sroa_u002e_19_u002e_0_ = _e638;
            share_u002e_sroa_u002e_15_u002e_0_ = _e636;
            share_u002e_sroa_u002e_12_u002e_0_ = _e634;
            share_u002e_sroa_u002e_9_u002e_0_ = _e632;
            share_u002e_sroa_u002e_7_u002e_0_ = _e130;
        }
    } else {
        share_u002e_sroa_u002e_0_u002e_sroa_u002e_9_u002e_0_ = 0f;
        share_u002e_sroa_u002e_0_u002e_sroa_u002e_11_u002e_0_ = 0f;
        share_u002e_sroa_u002e_0_u002e_sroa_u002e_12_u002e_0_ = 0f;
        share_u002e_sroa_u002e_0_u002e_sroa_u002e_13_u002e_0_ = 0f;
        share_u002e_sroa_u002e_0_u002e_sroa_u002e_14_u002e_0_ = 0f;
        share_u002e_sroa_u002e_0_u002e_sroa_u002e_15_u002e_0_ = 0f;
        share_u002e_sroa_u002e_0_u002e_sroa_u002e_16_u002e_0_ = 0f;
        share_u002e_sroa_u002e_0_u002e_sroa_u002e_17_u002e_0_ = 0f;
        share_u002e_sroa_u002e_0_u002e_sroa_u002e_18_u002e_0_ = 0f;
        share_u002e_sroa_u002e_0_u002e_sroa_u002e_19_u002e_0_ = 0f;
        share_u002e_sroa_u002e_0_u002e_sroa_u002e_20_u002e_0_ = 0f;
        share_u002e_sroa_u002e_0_u002e_sroa_u002e_21_u002e_0_ = 0f;
        share_u002e_sroa_u002e_30_u002e_0_ = 0u;
        share_u002e_sroa_u002e_26_u002e_0_ = 0u;
        share_u002e_sroa_u002e_23_u002e_0_ = 0u;
        share_u002e_sroa_u002e_19_u002e_0_ = 0u;
        share_u002e_sroa_u002e_15_u002e_0_ = 0u;
        share_u002e_sroa_u002e_12_u002e_0_ = 0u;
        share_u002e_sroa_u002e_9_u002e_0_ = 0u;
        share_u002e_sroa_u002e_7_u002e_0_ = 0u;
    }
    let _e970 = share_u002e_sroa_u002e_0_u002e_sroa_u002e_9_u002e_0_;
    let _e972 = share_u002e_sroa_u002e_0_u002e_sroa_u002e_11_u002e_0_;
    let _e974 = share_u002e_sroa_u002e_0_u002e_sroa_u002e_12_u002e_0_;
    let _e976 = share_u002e_sroa_u002e_0_u002e_sroa_u002e_13_u002e_0_;
    let _e978 = share_u002e_sroa_u002e_0_u002e_sroa_u002e_14_u002e_0_;
    let _e980 = share_u002e_sroa_u002e_0_u002e_sroa_u002e_15_u002e_0_;
    let _e982 = share_u002e_sroa_u002e_0_u002e_sroa_u002e_16_u002e_0_;
    let _e984 = share_u002e_sroa_u002e_0_u002e_sroa_u002e_17_u002e_0_;
    let _e986 = share_u002e_sroa_u002e_0_u002e_sroa_u002e_18_u002e_0_;
    let _e988 = share_u002e_sroa_u002e_0_u002e_sroa_u002e_19_u002e_0_;
    let _e990 = share_u002e_sroa_u002e_0_u002e_sroa_u002e_20_u002e_0_;
    let _e992 = share_u002e_sroa_u002e_0_u002e_sroa_u002e_21_u002e_0_;
    let _e994 = share_u002e_sroa_u002e_30_u002e_0_;
    let _e996 = share_u002e_sroa_u002e_26_u002e_0_;
    let _e998 = share_u002e_sroa_u002e_23_u002e_0_;
    let _e1000 = share_u002e_sroa_u002e_19_u002e_0_;
    let _e1002 = share_u002e_sroa_u002e_15_u002e_0_;
    let _e1004 = share_u002e_sroa_u002e_12_u002e_0_;
    let _e1006 = share_u002e_sroa_u002e_9_u002e_0_;
    let _e1008 = share_u002e_sroa_u002e_7_u002e_0_;
    if (_e1004 == 0u) {
        children_u002e_sroa_u002e_0_u002e_0_ = 0u;
    } else {
        let _e1016 = atomicAdd((&workgroup_atomics[1u]), _e1004);
        children_u002e_sroa_u002e_0_u002e_0_ = _e1016;
    }
    let _e1019 = children_u002e_sroa_u002e_0_u002e_0_;
    let _e1021 = (_e994 != 0u);
    if _e1021 {
        let _e1025 = atomicAdd((&workgroup_atomics[2u]), _e994);
        pairs_u002e_sroa_u002e_0_u002e_0_ = _e1025;
    } else {
        pairs_u002e_sroa_u002e_0_u002e_0_ = 0u;
    }
    let _e1030 = pairs_u002e_sroa_u002e_0_u002e_0_;
    workgroupBarrier();
    if _e71 {
        let _e1034 = atomicLoad((&workgroup_atomics[1u]));
        let _e1038 = atomicLoad((&workgroup_atomics[2u]));
        if (_e1034 == 0u) {
            child_base_u002e_sroa_u002e_0_u002e_0_ = 0u;
        } else {
            let _e1044 = (_e32 + 1u);
            let _e1047 = atomicAdd((&atomic_storage_0_19_[_e1044]), _e1034);
            let _e1049 = min(_e1047, _e29);
            let _e1050 = min((_e1047 + _e1034), _e29);
            let _e1052 = max(_e26, 1u);
            let _e1062 = ((_e1049 >> 6u) + select(0u, 1u, ((_e1049 & 63u) != 0u)));
            let _e1063 = min(_e1062, _e1052);
            let _e1064 = (_e1062 / _e1052);
            let _e1072 = (_e1064 + select(0u, 1u, ((_e1062 - (_e1064 * _e1052)) != 0u)));
            let _e1082 = ((_e1050 >> 6u) + select(0u, 1u, ((_e1050 & 63u) != 0u)));
            let _e1083 = min(_e1082, _e1052);
            let _e1084 = (_e1082 / _e1052);
            let _e1092 = (_e1084 + select(0u, 1u, ((_e1082 - (_e1084 * _e1052)) != 0u)));
            let _e1094 = (_e1047 == 0u);
            let _e1100 = (_e1044 * 3u);
            if (_e1083 == _e1063) {
            } else {
                let _e1105 = atomicAdd((&atomic_storage_0_20_[_e1100]), (_e1083 - _e1063));
            }
            if (_e1092 == _e1072) {
            } else {
                let _e1111 = atomicAdd((&atomic_storage_0_20_[(_e1100 + 1u)]), (_e1092 - _e1072));
            }
            if _e1094 {
                let _e1116 = atomicAdd((&atomic_storage_0_20_[(_e1100 + 2u)]), select(0u, 1u, _e1094));
                child_base_u002e_sroa_u002e_0_u002e_0_ = 0u;
            } else {
                child_base_u002e_sroa_u002e_0_u002e_0_ = _e1047;
            }
        }
        let _e1121 = child_base_u002e_sroa_u002e_0_u002e_0_;
        if (_e1038 == 0u) {
            pair_base_u002e_sroa_u002e_0_u002e_0_ = 0u;
        } else {
            let _e1128 = atomicAdd((&atomic_storage_0_19_[_e35]), _e1038);
            let _e1130 = min(_e1128, _e44);
            let _e1131 = min((_e1128 + _e1038), _e44);
            let _e1133 = max(_e26, 1u);
            let _e1143 = ((_e1130 >> 6u) + select(0u, 1u, ((_e1130 & 63u) != 0u)));
            let _e1144 = min(_e1143, _e1133);
            let _e1145 = (_e1143 / _e1133);
            let _e1153 = (_e1145 + select(0u, 1u, ((_e1143 - (_e1145 * _e1133)) != 0u)));
            let _e1163 = ((_e1131 >> 6u) + select(0u, 1u, ((_e1131 & 63u) != 0u)));
            let _e1164 = min(_e1163, _e1133);
            let _e1165 = (_e1163 / _e1133);
            let _e1173 = (_e1165 + select(0u, 1u, ((_e1163 - (_e1165 * _e1133)) != 0u)));
            let _e1175 = (_e1128 == 0u);
            let _e1181 = (_e35 * 3u);
            if (_e1164 == _e1144) {
            } else {
                let _e1186 = atomicAdd((&atomic_storage_0_19_[_e1181]), (_e1164 - _e1144));
            }
            if (_e1173 == _e1153) {
            } else {
                let _e1192 = atomicAdd((&atomic_storage_0_19_[(_e1181 + 1u)]), (_e1173 - _e1153));
            }
            if _e1175 {
                let _e1197 = atomicAdd((&atomic_storage_0_19_[(_e1181 + 2u)]), select(0u, 1u, _e1175));
                pair_base_u002e_sroa_u002e_0_u002e_0_ = 0u;
            } else {
                pair_base_u002e_sroa_u002e_0_u002e_0_ = _e1128;
            }
        }
        let _e1202 = pair_base_u002e_sroa_u002e_0_u002e_0_;
        atomicStore((&workgroup_atomics[3u]), _e1121);
        atomicStore((&workgroup_atomics[4u]), _e1202);
    }
    workgroupBarrier();
    let _e1212 = atomicLoad((&workgroup_atomics[3u]));
    let _e1217 = atomicLoad((&workgroup_atomics[4u]));
    if (_e1004 == 0u) {
    } else {
        child_u002e_sroa_u002e_0_u002e_0_ = 0u;
        loop {
            let _e1226 = child_u002e_sroa_u002e_0_u002e_0_;
            let _e1227 = ((_e1212 + _e1019) + _e1226);
            if (_e1227 < _e29) {
                let _e1231 = (((_e60 - _e69) + _e63) + (_e1227 << 1u));
                storage_0_18_[_e1231] = _e998;
                storage_0_18_[(_e1231 + 1u)] = (_e1226 + _e1006);
            }
            let _e1240 = (_e1226 + 1u);
            if (_e1240 == _e1004) {
                break;
            } else {
                child_u002e_sroa_u002e_0_u002e_0_ = _e1240;
                continue;
            }
        }
    }
    if (_e1021 & (_e1000 != 0u)) {
    } else {
        return;
    }
    let _e1254 = (((_e970 * _e970) + (_e972 * _e972)) + (_e974 * _e974));
    let _e1259 = (((_e976 * _e976) + (_e978 * _e978)) + (_e980 * _e980));
    let _e1261 = select(_e1254, _e1259, (_e1259 > _e1254));
    let _e1266 = (((_e982 * _e982) + (_e984 * _e984)) + (_e986 * _e986));
    slot_u002e_sroa_u002e_0_u002e_0_ = (_e1217 + _e1030);
    member_u002e_sroa_u002e_0_u002e_0_1 = 0u;
    loop {
        let _e1273 = slot_u002e_sroa_u002e_0_u002e_0_;
        let _e1275 = member_u002e_sroa_u002e_0_u002e_0_1;
        let _e1279 = storage_0_18_[(_e1275 + _e1002)];
        if (_e1275 < 32u) {
            _0_u002e_sroa_u002e_0_u002e_0_u002e_off0_ = (((_e996 >> _e1275) & 1u) != 0u);
        } else {
            let _e1290 = ((_e1279 * 12u) + _e20);
            let _e1297 = storage_0_5_[_e1290];
            let _e1302 = storage_0_5_[(_e1290 + 1u)];
            let _e1307 = storage_0_5_[(_e1290 + 2u)];
            let _e1310 = storage_0_5_[(_e1290 + 3u)];
            let _e1313 = storage_0_5_[(_e1290 + 8u)];
            let _e1322 = storage_0_5_[(_e1290 + 4u)];
            let _e1327 = storage_0_5_[(_e1290 + 5u)];
            let _e1332 = storage_0_5_[(_e1290 + 6u)];
            let _e1335 = storage_0_5_[(_e1290 + 7u)];
            let _e1338 = storage_0_5_[(_e1290 + 9u)];
            let _e1339 = sqrt(select(_e1261, _e1266, (_e1266 > _e1261)));
            let _e1340 = (_e970 * _e1297);
            let _e1341 = (_e976 * _e1302);
            let _e1342 = (_e982 * _e1307);
            let _e1346 = ((_e988 + ((_e1340 + _e1341) + _e1342)) - _e6);
            let _e1356 = (_e972 * _e1297);
            let _e1357 = (_e978 * _e1302);
            let _e1358 = (_e984 * _e1307);
            let _e1362 = ((_e990 + ((_e1356 + _e1357) + _e1358)) - _e10);
            let _e1372 = (_e974 * _e1297);
            let _e1373 = (_e980 * _e1302);
            let _e1374 = (_e986 * _e1307);
            let _e1378 = ((_e992 + ((_e1372 + _e1373) + _e1374)) - _e14);
            let _e1393 = sqrt(((_e1378 * _e1378) + ((_e1346 * _e1346) + (_e1362 * _e1362))));
            let _e1394 = (_e1310 * _e1339);
            let _e1417 = (_e970 * _e1322);
            let _e1418 = (_e976 * _e1327);
            let _e1419 = (_e982 * _e1332);
            let _e1423 = ((_e988 + ((_e1417 + _e1418) + _e1419)) - _e6);
            let _e1433 = (_e972 * _e1322);
            let _e1434 = (_e978 * _e1327);
            let _e1435 = (_e984 * _e1332);
            let _e1439 = ((_e990 + ((_e1433 + _e1434) + _e1435)) - _e10);
            let _e1449 = (_e974 * _e1322);
            let _e1450 = (_e980 * _e1327);
            let _e1451 = (_e986 * _e1332);
            let _e1455 = ((_e992 + ((_e1449 + _e1450) + _e1451)) - _e14);
            let _e1470 = sqrt(((_e1455 * _e1455) + ((_e1423 * _e1423) + (_e1439 * _e1439))));
            let _e1471 = (_e1335 * _e1339);
            _0_u002e_sroa_u002e_0_u002e_0_u002e_off0_ = ((select(0f, 1f, select(((((_e17 * (_e1313 * _e1339)) * 0.9999962f) - (_e1393 - _e1394)) > ((((((abs(_e1372) + abs(_e1373)) + abs(_e1374)) + abs(_e992)) + abs(_e14)) + (((((abs(_e1356) + abs(_e1357)) + abs(_e1358)) + abs(_e990)) + abs(_e10)) + (((((abs(_e1340) + abs(_e1341)) + abs(_e1342)) + abs(_e988)) + abs(_e6)) + (_e1394 + _e1393)))) * 0.0000038146973f)), (_e1313 < 0f), !((_e1313 > 0f)))) + select(1f, 0f, select((((((_e17 * (_e1338 * _e1339)) * 1.0000038f) - (_e1470 - _e1471)) + ((((((abs(_e1449) + abs(_e1450)) + abs(_e1451)) + abs(_e992)) + abs(_e14)) + (((((abs(_e1433) + abs(_e1434)) + abs(_e1435)) + abs(_e990)) + abs(_e10)) + (((((abs(_e1417) + abs(_e1418)) + abs(_e1419)) + abs(_e988)) + abs(_e6)) + (_e1471 + _e1470)))) * 0.0000038146973f)) > 0f), (_e1338 < 0f), !((_e1338 > 0f))))) <= 0f);
        }
        let _e1501 = _0_u002e_sroa_u002e_0_u002e_0_u002e_off0_;
        if _e1501 {
            if (_e1273 < _e44) {
                let _e1505 = ((_e1273 << 1u) + _e38);
                storage_0_18_[_e1505] = _e1008;
                storage_0_18_[(_e1505 + 1u)] = _e1279;
            }
            slot_u002e_sroa_u002e_0_u002e_1_ = (_e1273 + 1u);
        } else {
            slot_u002e_sroa_u002e_0_u002e_1_ = _e1273;
        }
        let _e1517 = slot_u002e_sroa_u002e_0_u002e_1_;
        let _e1519 = (_e1275 + 1u);
        if (_e1519 == _e1000) {
            break;
        } else {
            slot_u002e_sroa_u002e_0_u002e_0_ = _e1517;
            member_u002e_sroa_u002e_0_u002e_0_1 = _e1519;
            continue;
        }
    }
    return;
}

@compute @workgroup_size(64, 1, 1)
fn cs_main_meshlet_walk_args(@builtin(global_invocation_id) global_invocation_id_11: vec3<u32>) {
    let _e4 = uniform_struct_0_0_.f8_;
    let _e7 = uniform_struct_0_0_.f9_;
    let _e10 = uniform_struct_0_15_.f0_;
    let _e13 = uniform_struct_0_15_.f5_;
    let _e16 = uniform_struct_0_15_.f7_;
    if (global_invocation_id_11.x == 0u) {
    } else {
        return;
    }
    let _e21 = storage_0_3_[_e4];
    let _e25 = storage_0_18_[_e13];
    let _e26 = (min(_e21, _e7) * _e25);
    let _e30 = atomicAdd((&atomic_storage_0_19_[0u]), _e26);
    let _e31 = min(_e26, _e16);
    let _e33 = max(_e10, 1u);
    let _e43 = ((_e31 >> 6u) + select(0u, 1u, ((_e31 & 63u) != 0u)));
    let _e44 = (_e43 / _e33);
    let _e52 = (_e44 + select(0u, 1u, ((_e43 - (_e44 * _e33)) != 0u)));
    let _e54 = (_e26 != 0u);
    if (_e31 == 0u) {
    } else {
        let _e64 = atomicAdd((&atomic_storage_0_20_[0u]), min(_e43, _e33));
    }
    if (_e52 == 0u) {
    } else {
        let _e70 = atomicAdd((&atomic_storage_0_20_[1u]), _e52);
    }
    if _e54 {
    } else {
        return;
    }
    let _e74 = atomicAdd((&atomic_storage_0_20_[2u]), select(0u, 1u, _e54));
    return;
}

@compute @workgroup_size(64, 1, 1)
fn cs_main_meshlet_walk_draw(@builtin(global_invocation_id) global_invocation_id_12: vec3<u32>, @builtin(local_invocation_index) local_invocation_index_1: u32) {
    var _0_u002e_sroa_u002e_0_u002e_0_1: u32;
    var _0_u002e_sroa_u002e_0_u002e_0_u002e_off0_1: bool;
    var _72_u002e_sink: u32;
    var child_base_u002e_sroa_u002e_0_u002e_0_1: u32;
    var child_u002e_sroa_u002e_0_u002e_0_1: u32;
    var children_u002e_sroa_u002e_0_u002e_0_1: u32;
    var count_u002e_sroa_u002e_0_u002e_0_1: u32;
    var count_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_1: u32;
    var count_u002e_sroa_u002e_0_u002e_1_1: u32;
    var expanded_u002e_sroa_u002e_0_u002e_1_1: u32;
    var expanded_u002e_sroa_u002e_10_u002e_1_1: u32;
    var expanded_u002e_sroa_u002e_14_u002e_1_1: u32;
    var expanded_u002e_sroa_u002e_6_u002e_1_1: u32;
    var hits_u002e_sroa_u002e_0_u002e_0_1: u32;
    var hits_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_1: u32;
    var hits_u002e_sroa_u002e_0_u002e_1_1: u32;
    var member_u002e_sroa_u002e_0_u002e_0_2: u32;
    var member_u002e_sroa_u002e_0_u002e_0_3: u32;
    var out_u002e_count_u002e_sroa_u002e_0_u002e_1_1: u32;
    var out_u002e_hits_u002e_sroa_u002e_0_u002e_1_1: u32;
    var pair_base_u002e_sroa_u002e_0_u002e_0_1: u32;
    var queued_u002e_sroa_u002e_0_u002e_0_1: u32;
    var share_u002e_sroa_u002e_0_u002e_sroa_u002e_12_u002e_0_1: f32;
    var share_u002e_sroa_u002e_0_u002e_sroa_u002e_13_u002e_0_1: f32;
    var share_u002e_sroa_u002e_0_u002e_sroa_u002e_14_u002e_0_1: f32;
    var share_u002e_sroa_u002e_0_u002e_sroa_u002e_15_u002e_0_1: f32;
    var share_u002e_sroa_u002e_0_u002e_sroa_u002e_16_u002e_0_1: f32;
    var share_u002e_sroa_u002e_0_u002e_sroa_u002e_17_u002e_0_1: f32;
    var share_u002e_sroa_u002e_0_u002e_sroa_u002e_18_u002e_0_1: f32;
    var share_u002e_sroa_u002e_0_u002e_sroa_u002e_19_u002e_0_1: f32;
    var share_u002e_sroa_u002e_0_u002e_sroa_u002e_20_u002e_0_1: f32;
    var share_u002e_sroa_u002e_0_u002e_sroa_u002e_21_u002e_0_1: f32;
    var share_u002e_sroa_u002e_0_u002e_sroa_u002e_22_u002e_0_: f32;
    var share_u002e_sroa_u002e_0_u002e_sroa_u002e_9_u002e_0_1: f32;
    var share_u002e_sroa_u002e_10_u002e_0_: u32;
    var share_u002e_sroa_u002e_13_u002e_0_: u32;
    var share_u002e_sroa_u002e_16_u002e_0_: u32;
    var share_u002e_sroa_u002e_20_u002e_0_: u32;
    var share_u002e_sroa_u002e_24_u002e_0_: u32;
    var share_u002e_sroa_u002e_27_u002e_0_: u32;
    var share_u002e_sroa_u002e_31_u002e_0_: u32;
    var share_u002e_sroa_u002e_8_u002e_0_: u32;

    let _e5 = uniform_struct_0_0_.f17_;
    let _e8 = uniform_struct_0_0_.f18_;
    let _e12 = uniform_struct_0_0_.f23_.x;
    let _e16 = uniform_struct_0_0_.f24_.x;
    let _e20 = uniform_struct_0_0_.f25_.x;
    let _e24 = uniform_struct_0_0_.f26_.x;
    let _e28 = uniform_struct_0_0_.f23_.y;
    let _e32 = uniform_struct_0_0_.f24_.y;
    let _e36 = uniform_struct_0_0_.f25_.y;
    let _e40 = uniform_struct_0_0_.f26_.y;
    let _e44 = uniform_struct_0_0_.f23_.w;
    let _e48 = uniform_struct_0_0_.f24_.w;
    let _e52 = uniform_struct_0_0_.f25_.w;
    let _e56 = uniform_struct_0_0_.f26_.w;
    let _e64 = (f32(_e8) * 0.5f);
    let _e67 = (f32(_e5) * 0.5f);
    let _e71 = uniform_struct_0_0_.f6_.x;
    let _e75 = uniform_struct_0_0_.f6_.y;
    let _e79 = uniform_struct_0_0_.f6_.z;
    let _e82 = uniform_struct_0_0_.f13_;
    let _e86 = uniform_struct_0_0_.f12_;
    let _e90 = uniform_struct_0_0_.f6_.x;
    let _e94 = uniform_struct_0_0_.f6_.y;
    let _e98 = uniform_struct_0_0_.f6_.z;
    let _e101 = uniform_struct_0_0_.f20_;
    let _e104 = uniform_struct_0_0_.f19_;
    let _e107 = uniform_struct_0_0_.f7_;
    let _e110 = uniform_struct_0_15_.f0_;
    let _e113 = uniform_struct_0_15_.f1_;
    let _e116 = uniform_struct_0_15_.f2_;
    let _e119 = uniform_struct_0_15_.f3_;
    let _e122 = uniform_struct_0_15_.f4_;
    let _e125 = uniform_struct_0_15_.f5_;
    let _e128 = uniform_struct_0_15_.f6_;
    let _e131 = uniform_struct_0_15_.f7_;
    let _e136 = (((_e110 << 6u) * global_invocation_id_12.y) + global_invocation_id_12.x);
    let _e138 = (_e125 + 1u);
    let _e141 = storage_0_18_[_e125];
    let _e142 = (_e141 + _e138);
    let _e144 = (_e113 << 1u);
    let _e147 = ((_e128 << 1u) + _e122);
    let _e153 = select(0u, _e144, ((_e116 & 1u) != 0u));
    let _e155 = (local_invocation_index_1 == 0u);
    if _e155 {
        atomicStore((&workgroup_atomics[1u]), 0u);
        atomicStore((&workgroup_atomics[2u]), 0u);
        let _e167 = atomicAdd((&atomic_storage_0_19_[_e116]), 0u);
        atomicStore((&workgroup_atomics[0u]), _e167);
    }
    workgroupBarrier();
    let _e174 = atomicLoad((&workgroup_atomics[0u]));
    if ((_e136 < _e131) & (_e136 < _e174)) {
        if (_e116 == 0u) {
            let _e182 = storage_0_18_[_e125];
            let _e184 = max(_e182, 1u);
            let _e185 = (_e136 / _e184);
            let _e189 = storage_0_2_[(_e185 + _e107)];
            _72_u002e_sink = ((_e136 - (_e185 * _e184)) + _e138);
            queued_u002e_sroa_u002e_0_u002e_0_1 = _e189;
        } else {
            let _e198 = ((_e147 + _e153) + (_e136 << 1u));
            let _e201 = storage_0_18_[_e198];
            _72_u002e_sink = (_e198 + 1u);
            queued_u002e_sroa_u002e_0_u002e_0_1 = _e201;
        }
        let _e207 = _72_u002e_sink;
        let _e209 = queued_u002e_sroa_u002e_0_u002e_0_1;
        let _e212 = storage_0_18_[_e207];
        let _e214 = (_e209 & 2147483647u);
        let _e216 = (_e214 * 52u);
        let _e219 = storage_0_1_[_e216];
        let _e224 = storage_0_1_[(_e216 | 1u)];
        let _e229 = storage_0_1_[(_e216 | 2u)];
        let _e234 = storage_0_1_[(_e216 + 4u)];
        let _e239 = storage_0_1_[(_e216 + 5u)];
        let _e244 = storage_0_1_[(_e216 + 6u)];
        let _e249 = storage_0_1_[(_e216 + 8u)];
        let _e254 = storage_0_1_[(_e216 + 9u)];
        let _e259 = storage_0_1_[(_e216 + 10u)];
        let _e264 = storage_0_1_[(_e216 + 12u)];
        let _e269 = storage_0_1_[(_e216 + 13u)];
        let _e274 = storage_0_1_[(_e216 + 14u)];
        let _e276 = (_e209 & 2147483648u);
        if (_e276 == 0u) {
            let _e280 = (_e212 * 12u);
            let _e286 = storage_0_18_[((_e142 + 4u) + _e280)];
            let _e287 = bitcast<f32>(_e286);
            let _e293 = storage_0_18_[((_e142 + 5u) + _e280)];
            let _e294 = bitcast<f32>(_e293);
            let _e300 = storage_0_18_[((_e142 + 6u) + _e280)];
            let _e301 = bitcast<f32>(_e300);
            let _e307 = storage_0_18_[((_e142 + 7u) + _e280)];
            let _e329 = abs((((_e219 * _e234) + (_e224 * _e239)) + (_e229 * _e244)));
            let _e335 = abs((((_e219 * _e249) + (_e224 * _e254)) + (_e229 * _e259)));
            let _e341 = abs((((_e234 * _e249) + (_e239 * _e254)) + (_e244 * _e259)));
            let _e343 = (((((_e219 * _e219) + (_e224 * _e224)) + (_e229 * _e229)) + _e329) + _e335);
            let _e345 = (((((_e234 * _e234) + (_e239 * _e239)) + (_e244 * _e244)) + _e329) + _e341);
            let _e347 = select(_e343, _e345, (_e345 > _e343));
            let _e349 = (((((_e249 * _e249) + (_e254 * _e254)) + (_e259 * _e259)) + _e335) + _e341);
            let _e353 = (sqrt(select(_e347, _e349, (_e349 > _e347))) * bitcast<f32>(_e307));
            let _e354 = (_e219 * _e287);
            let _e355 = (_e234 * _e294);
            let _e356 = (_e249 * _e301);
            let _e359 = (_e264 + ((_e354 + _e355) + _e356));
            let _e367 = (_e224 * _e287);
            let _e368 = (_e239 * _e294);
            let _e369 = (_e254 * _e301);
            let _e372 = (_e269 + ((_e367 + _e368) + _e369));
            let _e380 = (_e229 * _e287);
            let _e381 = (_e244 * _e294);
            let _e382 = (_e259 * _e301);
            let _e385 = (_e274 + ((_e380 + _e381) + _e382));
            let _e399 = ((((((abs(_e354) + abs(_e355)) + abs(_e356)) + abs(_e264)) + (((abs(_e367) + abs(_e368)) + abs(_e369)) + abs(_e269))) + (((abs(_e380) + abs(_e381)) + abs(_e382)) + abs(_e274))) * 0.0000009536743f);
            let _e400 = ((_e353 + (_e353 * 0.00390625f)) + _e399);
            let _e404 = (_e399 + (_e400 + (_e400 * 0.00390625f)));
            let _e407 = uniform_struct_0_0_.f0_;
            let _e414 = uniform_struct_0_0_.f0_.w;
            let _e419 = ((abs(_e414) * 0.0000009536743f) + (dot(vec4<f32>(_e359, _e372, _e385, 1f), _e407) + _e404));
            let _e422 = uniform_struct_0_0_.f1_;
            let _e429 = uniform_struct_0_0_.f1_.w;
            let _e434 = ((abs(_e429) * 0.0000009536743f) + (dot(vec4<f32>(_e359, _e372, _e385, 1f), _e422) + _e404));
            let _e437 = uniform_struct_0_0_.f2_;
            let _e444 = uniform_struct_0_0_.f2_.w;
            let _e449 = ((dot(vec4<f32>(_e359, _e372, _e385, 1f), _e437) + _e404) + (abs(_e444) * 0.0000009536743f));
            let _e452 = uniform_struct_0_0_.f3_;
            let _e459 = uniform_struct_0_0_.f3_.w;
            let _e464 = ((_e404 + dot(vec4<f32>(_e359, _e372, _e385, 1f), _e452)) + (abs(_e459) * 0.0000009536743f));
            let _e467 = uniform_struct_0_0_.f4_;
            let _e474 = uniform_struct_0_0_.f4_.w;
            let _e479 = ((_e404 + dot(vec4<f32>(_e359, _e372, _e385, 1f), _e467)) + (abs(_e474) * 0.0000009536743f));
            let _e482 = uniform_struct_0_0_.f5_;
            let _e489 = uniform_struct_0_0_.f5_.w;
            let _e494 = ((_e404 + dot(vec4<f32>(_e359, _e372, _e385, 1f), _e482)) + (abs(_e489) * 0.0000009536743f));
            let _e496 = select(_e419, _e434, (_e434 < _e419));
            let _e498 = select(_e449, _e464, (_e464 < _e449));
            let _e500 = select(_e496, _e498, (_e498 < _e496));
            let _e502 = select(_e479, _e494, (_e494 < _e479));
            let _e504 = select(_e500, _e502, (_e502 < _e500));
            if (_e504 < 0f) {
                _0_u002e_sroa_u002e_0_u002e_0_1 = 4294967295u;
            } else {
                _0_u002e_sroa_u002e_0_u002e_0_1 = select(0u, 2147483648u, (_e504 > (_e404 + _e404)));
            }
        } else {
            _0_u002e_sroa_u002e_0_u002e_0_1 = _e276;
        }
        let _e517 = _0_u002e_sroa_u002e_0_u002e_0_1;
        if (_e517 == 4294967295u) {
            share_u002e_sroa_u002e_31_u002e_0_ = 0u;
            share_u002e_sroa_u002e_27_u002e_0_ = 0u;
            share_u002e_sroa_u002e_24_u002e_0_ = 0u;
            share_u002e_sroa_u002e_20_u002e_0_ = 0u;
            share_u002e_sroa_u002e_16_u002e_0_ = 0u;
            share_u002e_sroa_u002e_13_u002e_0_ = 0u;
            share_u002e_sroa_u002e_10_u002e_0_ = 0u;
            share_u002e_sroa_u002e_8_u002e_0_ = _e214;
            share_u002e_sroa_u002e_0_u002e_sroa_u002e_9_u002e_0_1 = _e219;
            share_u002e_sroa_u002e_0_u002e_sroa_u002e_12_u002e_0_1 = _e224;
            share_u002e_sroa_u002e_0_u002e_sroa_u002e_13_u002e_0_1 = _e229;
            share_u002e_sroa_u002e_0_u002e_sroa_u002e_14_u002e_0_1 = _e234;
            share_u002e_sroa_u002e_0_u002e_sroa_u002e_15_u002e_0_1 = _e239;
            share_u002e_sroa_u002e_0_u002e_sroa_u002e_16_u002e_0_1 = _e244;
            share_u002e_sroa_u002e_0_u002e_sroa_u002e_17_u002e_0_1 = _e249;
            share_u002e_sroa_u002e_0_u002e_sroa_u002e_18_u002e_0_1 = _e254;
            share_u002e_sroa_u002e_0_u002e_sroa_u002e_19_u002e_0_1 = _e259;
            share_u002e_sroa_u002e_0_u002e_sroa_u002e_20_u002e_0_1 = _e264;
            share_u002e_sroa_u002e_0_u002e_sroa_u002e_21_u002e_0_1 = _e269;
            share_u002e_sroa_u002e_0_u002e_sroa_u002e_22_u002e_0_ = _e274;
        } else {
            let _e548 = (_e212 * 12u);
            let _e552 = storage_0_18_[(_e548 + _e142)];
            let _e553 = bitcast<f32>(_e552);
            let _e559 = storage_0_18_[((_e142 + 1u) + _e548)];
            let _e560 = bitcast<f32>(_e559);
            let _e566 = storage_0_18_[((_e142 + 2u) + _e548)];
            let _e567 = bitcast<f32>(_e566);
            let _e573 = storage_0_18_[((_e142 + 3u) + _e548)];
            let _e580 = storage_0_18_[((_e142 + 8u) + _e548)];
            let _e581 = bitcast<f32>(_e580);
            let _e586 = (((_e219 * _e219) + (_e224 * _e224)) + (_e229 * _e229));
            let _e591 = (((_e234 * _e234) + (_e239 * _e239)) + (_e244 * _e244));
            let _e593 = select(_e586, _e591, (_e591 > _e586));
            let _e598 = (((_e249 * _e249) + (_e254 * _e254)) + (_e259 * _e259));
            let _e600 = select(_e593, _e598, (_e598 > _e593));
            let _e601 = sqrt(_e600);
            let _e602 = (_e219 * _e553);
            let _e603 = (_e234 * _e560);
            let _e604 = (_e249 * _e567);
            let _e608 = ((_e264 + ((_e602 + _e603) + _e604)) - _e90);
            let _e618 = (_e224 * _e553);
            let _e619 = (_e239 * _e560);
            let _e620 = (_e254 * _e567);
            let _e624 = ((_e269 + ((_e618 + _e619) + _e620)) - _e94);
            let _e634 = (_e229 * _e553);
            let _e635 = (_e244 * _e560);
            let _e636 = (_e259 * _e567);
            let _e640 = ((_e274 + ((_e634 + _e635) + _e636)) - _e98);
            let _e655 = sqrt(((_e640 * _e640) + ((_e608 * _e608) + (_e624 * _e624))));
            let _e656 = (_e601 * bitcast<f32>(_e573));
            if select(!((((((_e101 * (_e601 * _e581)) * 1.0002441f) - (_e655 - _e656)) + ((((((abs(_e634) + abs(_e635)) + abs(_e636)) + abs(_e274)) + abs(_e98)) + (((((abs(_e618) + abs(_e619)) + abs(_e620)) + abs(_e269)) + abs(_e94)) + (((((abs(_e602) + abs(_e603)) + abs(_e604)) + abs(_e264)) + abs(_e90)) + (_e656 + _e655)))) * 0.00024414063f)) <= 0f)), (_e581 < 0f), !((_e581 > 0f))) {
                let _e680 = (_e212 << 1u);
                let _e683 = storage_0_18_[_e680];
                let _e688 = storage_0_18_[(_e680 | 1u)];
                if (bitcast<i32>(_e688) > bitcast<i32>(4294967295u)) {
                    expanded_u002e_sroa_u002e_0_u002e_1_1 = _e683;
                    expanded_u002e_sroa_u002e_6_u002e_1_1 = _e688;
                    expanded_u002e_sroa_u002e_10_u002e_1_1 = 0u;
                    expanded_u002e_sroa_u002e_14_u002e_1_1 = 0u;
                } else {
                    expanded_u002e_sroa_u002e_0_u002e_1_1 = 0u;
                    expanded_u002e_sroa_u002e_6_u002e_1_1 = 0u;
                    expanded_u002e_sroa_u002e_10_u002e_1_1 = _e683;
                    expanded_u002e_sroa_u002e_14_u002e_1_1 = (_e688 & 2147483647u);
                }
            } else {
                expanded_u002e_sroa_u002e_0_u002e_1_1 = 0u;
                expanded_u002e_sroa_u002e_6_u002e_1_1 = 0u;
                expanded_u002e_sroa_u002e_10_u002e_1_1 = 0u;
                expanded_u002e_sroa_u002e_14_u002e_1_1 = 0u;
            }
            let _e716 = expanded_u002e_sroa_u002e_0_u002e_1_1;
            let _e718 = expanded_u002e_sroa_u002e_6_u002e_1_1;
            let _e720 = expanded_u002e_sroa_u002e_10_u002e_1_1;
            let _e722 = expanded_u002e_sroa_u002e_14_u002e_1_1;
            if (_e722 == 0u) {
                count_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_1 = 0u;
                hits_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_1 = 0u;
            } else {
                hits_u002e_sroa_u002e_0_u002e_0_1 = 0u;
                count_u002e_sroa_u002e_0_u002e_0_1 = 0u;
                member_u002e_sroa_u002e_0_u002e_0_2 = 0u;
                loop {
                    let _e736 = hits_u002e_sroa_u002e_0_u002e_0_1;
                    let _e738 = count_u002e_sroa_u002e_0_u002e_0_1;
                    let _e740 = member_u002e_sroa_u002e_0_u002e_0_2;
                    let _e744 = storage_0_18_[(_e740 + _e720)];
                    let _e747 = ((_e744 * 12u) + _e104);
                    let _e754 = storage_0_5_[_e747];
                    let _e759 = storage_0_5_[(_e747 + 1u)];
                    let _e764 = storage_0_5_[(_e747 + 2u)];
                    let _e767 = storage_0_5_[(_e747 + 3u)];
                    let _e770 = storage_0_5_[(_e747 + 8u)];
                    let _e779 = storage_0_5_[(_e747 + 4u)];
                    let _e784 = storage_0_5_[(_e747 + 5u)];
                    let _e789 = storage_0_5_[(_e747 + 6u)];
                    let _e792 = storage_0_5_[(_e747 + 7u)];
                    let _e795 = storage_0_5_[(_e747 + 9u)];
                    let _e796 = sqrt(_e600);
                    let _e797 = (_e219 * _e754);
                    let _e798 = (_e234 * _e759);
                    let _e799 = (_e249 * _e764);
                    let _e803 = ((_e264 + ((_e797 + _e798) + _e799)) - _e90);
                    let _e813 = (_e224 * _e754);
                    let _e814 = (_e239 * _e759);
                    let _e815 = (_e254 * _e764);
                    let _e819 = ((_e269 + ((_e813 + _e814) + _e815)) - _e94);
                    let _e829 = (_e229 * _e754);
                    let _e830 = (_e244 * _e759);
                    let _e831 = (_e259 * _e764);
                    let _e835 = ((_e274 + ((_e829 + _e830) + _e831)) - _e98);
                    let _e850 = sqrt(((_e835 * _e835) + ((_e803 * _e803) + (_e819 * _e819))));
                    let _e851 = (_e767 * _e796);
                    let _e874 = (_e219 * _e779);
                    let _e875 = (_e234 * _e784);
                    let _e876 = (_e249 * _e789);
                    let _e880 = ((_e264 + ((_e874 + _e875) + _e876)) - _e90);
                    let _e890 = (_e224 * _e779);
                    let _e891 = (_e239 * _e784);
                    let _e892 = (_e254 * _e789);
                    let _e896 = ((_e269 + ((_e890 + _e891) + _e892)) - _e94);
                    let _e906 = (_e229 * _e779);
                    let _e907 = (_e244 * _e784);
                    let _e908 = (_e259 * _e789);
                    let _e912 = ((_e274 + ((_e906 + _e907) + _e908)) - _e98);
                    let _e927 = sqrt(((_e912 * _e912) + ((_e880 * _e880) + (_e896 * _e896))));
                    let _e928 = (_e792 * _e796);
                    if !(((select(0f, 1f, select(((((_e101 * (_e770 * _e796)) * 0.9999962f) - (_e850 - _e851)) > ((((((abs(_e829) + abs(_e830)) + abs(_e831)) + abs(_e274)) + abs(_e98)) + (((((abs(_e813) + abs(_e814)) + abs(_e815)) + abs(_e269)) + abs(_e94)) + (((((abs(_e797) + abs(_e798)) + abs(_e799)) + abs(_e264)) + abs(_e90)) + (_e851 + _e850)))) * 0.0000038146973f)), (_e770 < 0f), !((_e770 > 0f)))) + select(1f, 0f, select((((((_e101 * (_e795 * _e796)) * 1.0000038f) - (_e927 - _e928)) + ((((((abs(_e906) + abs(_e907)) + abs(_e908)) + abs(_e274)) + abs(_e98)) + (((((abs(_e890) + abs(_e891)) + abs(_e892)) + abs(_e269)) + abs(_e94)) + (((((abs(_e874) + abs(_e875)) + abs(_e876)) + abs(_e264)) + abs(_e90)) + (_e928 + _e927)))) * 0.0000038146973f)) > 0f), (_e795 < 0f), !((_e795 > 0f))))) <= 0f)) {
                        count_u002e_sroa_u002e_0_u002e_1_1 = _e738;
                        hits_u002e_sroa_u002e_0_u002e_1_1 = _e736;
                    } else {
                        let _e960 = (_e738 + 1u);
                        if (_e740 < 32u) {
                            count_u002e_sroa_u002e_0_u002e_1_1 = _e960;
                            hits_u002e_sroa_u002e_0_u002e_1_1 = (_e736 | (1u << _e740));
                        } else {
                            count_u002e_sroa_u002e_0_u002e_1_1 = _e960;
                            hits_u002e_sroa_u002e_0_u002e_1_1 = _e736;
                        }
                    }
                    let _e971 = count_u002e_sroa_u002e_0_u002e_1_1;
                    out_u002e_count_u002e_sroa_u002e_0_u002e_1_1 = _e971;
                    let _e974 = hits_u002e_sroa_u002e_0_u002e_1_1;
                    out_u002e_hits_u002e_sroa_u002e_0_u002e_1_1 = _e974;
                    let _e977 = (_e740 + 1u);
                    if (_e977 == _e722) {
                        count_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_1 = _e971;
                        hits_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_1 = _e974;
                        break;
                    } else {
                        hits_u002e_sroa_u002e_0_u002e_0_1 = _e974;
                        count_u002e_sroa_u002e_0_u002e_0_1 = _e971;
                        member_u002e_sroa_u002e_0_u002e_0_2 = _e977;
                        continue;
                    }
                }
            }
            let _e989 = count_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_1;
            let _e991 = hits_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_1;
            share_u002e_sroa_u002e_31_u002e_0_ = _e989;
            share_u002e_sroa_u002e_27_u002e_0_ = _e991;
            share_u002e_sroa_u002e_24_u002e_0_ = (_e517 | _e214);
            share_u002e_sroa_u002e_20_u002e_0_ = _e722;
            share_u002e_sroa_u002e_16_u002e_0_ = _e720;
            share_u002e_sroa_u002e_13_u002e_0_ = _e718;
            share_u002e_sroa_u002e_10_u002e_0_ = _e716;
            share_u002e_sroa_u002e_8_u002e_0_ = _e214;
            share_u002e_sroa_u002e_0_u002e_sroa_u002e_9_u002e_0_1 = _e219;
            share_u002e_sroa_u002e_0_u002e_sroa_u002e_12_u002e_0_1 = _e224;
            share_u002e_sroa_u002e_0_u002e_sroa_u002e_13_u002e_0_1 = _e229;
            share_u002e_sroa_u002e_0_u002e_sroa_u002e_14_u002e_0_1 = _e234;
            share_u002e_sroa_u002e_0_u002e_sroa_u002e_15_u002e_0_1 = _e239;
            share_u002e_sroa_u002e_0_u002e_sroa_u002e_16_u002e_0_1 = _e244;
            share_u002e_sroa_u002e_0_u002e_sroa_u002e_17_u002e_0_1 = _e249;
            share_u002e_sroa_u002e_0_u002e_sroa_u002e_18_u002e_0_1 = _e254;
            share_u002e_sroa_u002e_0_u002e_sroa_u002e_19_u002e_0_1 = _e259;
            share_u002e_sroa_u002e_0_u002e_sroa_u002e_20_u002e_0_1 = _e264;
            share_u002e_sroa_u002e_0_u002e_sroa_u002e_21_u002e_0_1 = _e269;
            share_u002e_sroa_u002e_0_u002e_sroa_u002e_22_u002e_0_ = _e274;
        }
    } else {
        share_u002e_sroa_u002e_31_u002e_0_ = 0u;
        share_u002e_sroa_u002e_27_u002e_0_ = 0u;
        share_u002e_sroa_u002e_24_u002e_0_ = 0u;
        share_u002e_sroa_u002e_20_u002e_0_ = 0u;
        share_u002e_sroa_u002e_16_u002e_0_ = 0u;
        share_u002e_sroa_u002e_13_u002e_0_ = 0u;
        share_u002e_sroa_u002e_10_u002e_0_ = 0u;
        share_u002e_sroa_u002e_8_u002e_0_ = 0u;
        share_u002e_sroa_u002e_0_u002e_sroa_u002e_9_u002e_0_1 = 0f;
        share_u002e_sroa_u002e_0_u002e_sroa_u002e_12_u002e_0_1 = 0f;
        share_u002e_sroa_u002e_0_u002e_sroa_u002e_13_u002e_0_1 = 0f;
        share_u002e_sroa_u002e_0_u002e_sroa_u002e_14_u002e_0_1 = 0f;
        share_u002e_sroa_u002e_0_u002e_sroa_u002e_15_u002e_0_1 = 0f;
        share_u002e_sroa_u002e_0_u002e_sroa_u002e_16_u002e_0_1 = 0f;
        share_u002e_sroa_u002e_0_u002e_sroa_u002e_17_u002e_0_1 = 0f;
        share_u002e_sroa_u002e_0_u002e_sroa_u002e_18_u002e_0_1 = 0f;
        share_u002e_sroa_u002e_0_u002e_sroa_u002e_19_u002e_0_1 = 0f;
        share_u002e_sroa_u002e_0_u002e_sroa_u002e_20_u002e_0_1 = 0f;
        share_u002e_sroa_u002e_0_u002e_sroa_u002e_21_u002e_0_1 = 0f;
        share_u002e_sroa_u002e_0_u002e_sroa_u002e_22_u002e_0_ = 0f;
    }
    let _e1054 = share_u002e_sroa_u002e_31_u002e_0_;
    let _e1056 = share_u002e_sroa_u002e_27_u002e_0_;
    let _e1058 = share_u002e_sroa_u002e_24_u002e_0_;
    let _e1060 = share_u002e_sroa_u002e_20_u002e_0_;
    let _e1062 = share_u002e_sroa_u002e_16_u002e_0_;
    let _e1064 = share_u002e_sroa_u002e_13_u002e_0_;
    let _e1066 = share_u002e_sroa_u002e_10_u002e_0_;
    let _e1068 = share_u002e_sroa_u002e_8_u002e_0_;
    let _e1070 = share_u002e_sroa_u002e_0_u002e_sroa_u002e_9_u002e_0_1;
    let _e1072 = share_u002e_sroa_u002e_0_u002e_sroa_u002e_12_u002e_0_1;
    let _e1074 = share_u002e_sroa_u002e_0_u002e_sroa_u002e_13_u002e_0_1;
    let _e1076 = share_u002e_sroa_u002e_0_u002e_sroa_u002e_14_u002e_0_1;
    let _e1078 = share_u002e_sroa_u002e_0_u002e_sroa_u002e_15_u002e_0_1;
    let _e1080 = share_u002e_sroa_u002e_0_u002e_sroa_u002e_16_u002e_0_1;
    let _e1082 = share_u002e_sroa_u002e_0_u002e_sroa_u002e_17_u002e_0_1;
    let _e1084 = share_u002e_sroa_u002e_0_u002e_sroa_u002e_18_u002e_0_1;
    let _e1086 = share_u002e_sroa_u002e_0_u002e_sroa_u002e_19_u002e_0_1;
    let _e1088 = share_u002e_sroa_u002e_0_u002e_sroa_u002e_20_u002e_0_1;
    let _e1090 = share_u002e_sroa_u002e_0_u002e_sroa_u002e_21_u002e_0_1;
    let _e1092 = share_u002e_sroa_u002e_0_u002e_sroa_u002e_22_u002e_0_;
    if (_e1064 == 0u) {
        children_u002e_sroa_u002e_0_u002e_0_1 = 0u;
    } else {
        let _e1100 = atomicAdd((&workgroup_atomics[1u]), _e1064);
        children_u002e_sroa_u002e_0_u002e_0_1 = _e1100;
    }
    let _e1103 = children_u002e_sroa_u002e_0_u002e_0_1;
    let _e1105 = (_e1054 != 0u);
    if _e1105 {
        let _e1109 = atomicAdd((&workgroup_atomics[2u]), _e1054);
    }
    workgroupBarrier();
    if _e155 {
        let _e1113 = atomicLoad((&workgroup_atomics[1u]));
        let _e1117 = atomicLoad((&workgroup_atomics[2u]));
        if (_e1113 == 0u) {
            child_base_u002e_sroa_u002e_0_u002e_0_1 = 0u;
        } else {
            let _e1123 = (_e116 + 1u);
            let _e1126 = atomicAdd((&atomic_storage_0_19_[_e1123]), _e1113);
            let _e1128 = min(_e1126, _e113);
            let _e1129 = min((_e1126 + _e1113), _e113);
            let _e1131 = max(_e110, 1u);
            let _e1141 = ((_e1128 >> 6u) + select(0u, 1u, ((_e1128 & 63u) != 0u)));
            let _e1142 = min(_e1141, _e1131);
            let _e1143 = (_e1141 / _e1131);
            let _e1151 = (_e1143 + select(0u, 1u, ((_e1141 - (_e1143 * _e1131)) != 0u)));
            let _e1161 = ((_e1129 >> 6u) + select(0u, 1u, ((_e1129 & 63u) != 0u)));
            let _e1162 = min(_e1161, _e1131);
            let _e1163 = (_e1161 / _e1131);
            let _e1171 = (_e1163 + select(0u, 1u, ((_e1161 - (_e1163 * _e1131)) != 0u)));
            let _e1173 = (_e1126 == 0u);
            let _e1179 = (_e1123 * 3u);
            if (_e1162 == _e1142) {
            } else {
                let _e1184 = atomicAdd((&atomic_storage_0_20_[_e1179]), (_e1162 - _e1142));
            }
            if (_e1171 == _e1151) {
            } else {
                let _e1190 = atomicAdd((&atomic_storage_0_20_[(_e1179 + 1u)]), (_e1171 - _e1151));
            }
            if _e1173 {
                let _e1195 = atomicAdd((&atomic_storage_0_20_[(_e1179 + 2u)]), select(0u, 1u, _e1173));
                child_base_u002e_sroa_u002e_0_u002e_0_1 = 0u;
            } else {
                child_base_u002e_sroa_u002e_0_u002e_0_1 = _e1126;
            }
        }
        let _e1200 = child_base_u002e_sroa_u002e_0_u002e_0_1;
        if (_e1117 == 0u) {
            pair_base_u002e_sroa_u002e_0_u002e_0_1 = 0u;
        } else {
            let _e1207 = atomicAdd((&atomic_storage_0_19_[_e119]), _e1117);
            pair_base_u002e_sroa_u002e_0_u002e_0_1 = _e1207;
        }
        let _e1210 = pair_base_u002e_sroa_u002e_0_u002e_0_1;
        atomicStore((&workgroup_atomics[3u]), _e1200);
        atomicStore((&workgroup_atomics[4u]), _e1210);
    }
    workgroupBarrier();
    let _e1220 = atomicLoad((&workgroup_atomics[3u]));
    if (_e1064 == 0u) {
    } else {
        child_u002e_sroa_u002e_0_u002e_0_1 = 0u;
        loop {
            let _e1233 = child_u002e_sroa_u002e_0_u002e_0_1;
            let _e1234 = ((_e1220 + _e1103) + _e1233);
            if (_e1234 < _e113) {
                let _e1238 = (((_e144 - _e153) + _e147) + (_e1234 << 1u));
                storage_0_18_[_e1238] = _e1058;
                storage_0_18_[(_e1238 + 1u)] = (_e1233 + _e1066);
            }
            let _e1247 = (_e1233 + 1u);
            if (_e1247 == _e1064) {
                break;
            } else {
                child_u002e_sroa_u002e_0_u002e_0_1 = _e1247;
                continue;
            }
        }
    }
    if (_e1105 & (_e1060 != 0u)) {
    } else {
        return;
    }
    let _e1261 = (((_e1070 * _e1070) + (_e1072 * _e1072)) + (_e1074 * _e1074));
    let _e1266 = (((_e1076 * _e1076) + (_e1078 * _e1078)) + (_e1080 * _e1080));
    let _e1268 = select(_e1261, _e1266, (_e1266 > _e1261));
    let _e1273 = (((_e1082 * _e1082) + (_e1084 * _e1084)) + (_e1086 * _e1086));
    let _e1280 = (((_e1070 * _e1070) + (_e1072 * _e1072)) + (_e1074 * _e1074));
    let _e1285 = (((_e1076 * _e1076) + (_e1078 * _e1078)) + (_e1080 * _e1080));
    let _e1290 = (((_e1082 * _e1082) + (_e1084 * _e1084)) + (_e1086 * _e1086));
    let _e1292 = select(_e1280, _e1285, (_e1285 > _e1280));
    let _e1294 = select(_e1292, _e1290, (_e1290 > _e1292));
    let _e1295 = (_e71 - _e1088);
    let _e1296 = (_e75 - _e1090);
    let _e1297 = (_e79 - _e1092);
    let _e1300 = ((_e1078 * _e1086) - (_e1080 * _e1084));
    let _e1303 = ((_e1080 * _e1082) - (_e1076 * _e1086));
    let _e1306 = ((_e1076 * _e1084) - (_e1078 * _e1082));
    let _e1329 = ((_e1074 * _e1306) + ((_e1070 * _e1300) + (_e1072 * _e1303)));
    let _e1334 = select(0f, 1f, (_e1329 > 0f));
    let _e1339 = (_e1334 / select(_e1329, 0.000000000000000000000000000000000000011754944f, (_e1329 < 0.000000000000000000000000000000000000011754944f)));
    member_u002e_sroa_u002e_0_u002e_0_3 = 0u;
    loop {
        let _e1376 = member_u002e_sroa_u002e_0_u002e_0_3;
        let _e1380 = storage_0_18_[(_e1376 + _e1062)];
        if (_e1376 < 32u) {
            _0_u002e_sroa_u002e_0_u002e_0_u002e_off0_1 = (((_e1056 >> _e1376) & 1u) != 0u);
        } else {
            let _e1391 = ((_e1380 * 12u) + _e104);
            let _e1398 = storage_0_5_[_e1391];
            let _e1403 = storage_0_5_[(_e1391 + 1u)];
            let _e1408 = storage_0_5_[(_e1391 + 2u)];
            let _e1411 = storage_0_5_[(_e1391 + 3u)];
            let _e1414 = storage_0_5_[(_e1391 + 8u)];
            let _e1423 = storage_0_5_[(_e1391 + 4u)];
            let _e1428 = storage_0_5_[(_e1391 + 5u)];
            let _e1433 = storage_0_5_[(_e1391 + 6u)];
            let _e1436 = storage_0_5_[(_e1391 + 7u)];
            let _e1439 = storage_0_5_[(_e1391 + 9u)];
            let _e1440 = sqrt(select(_e1268, _e1273, (_e1273 > _e1268)));
            let _e1441 = (_e1070 * _e1398);
            let _e1442 = (_e1076 * _e1403);
            let _e1443 = (_e1082 * _e1408);
            let _e1447 = ((_e1088 + ((_e1441 + _e1442) + _e1443)) - _e90);
            let _e1457 = (_e1072 * _e1398);
            let _e1458 = (_e1078 * _e1403);
            let _e1459 = (_e1084 * _e1408);
            let _e1463 = ((_e1090 + ((_e1457 + _e1458) + _e1459)) - _e94);
            let _e1473 = (_e1074 * _e1398);
            let _e1474 = (_e1080 * _e1403);
            let _e1475 = (_e1086 * _e1408);
            let _e1479 = ((_e1092 + ((_e1473 + _e1474) + _e1475)) - _e98);
            let _e1494 = sqrt(((_e1479 * _e1479) + ((_e1447 * _e1447) + (_e1463 * _e1463))));
            let _e1495 = (_e1411 * _e1440);
            let _e1518 = (_e1070 * _e1423);
            let _e1519 = (_e1076 * _e1428);
            let _e1520 = (_e1082 * _e1433);
            let _e1524 = ((_e1088 + ((_e1518 + _e1519) + _e1520)) - _e90);
            let _e1534 = (_e1072 * _e1423);
            let _e1535 = (_e1078 * _e1428);
            let _e1536 = (_e1084 * _e1433);
            let _e1540 = ((_e1090 + ((_e1534 + _e1535) + _e1536)) - _e94);
            let _e1550 = (_e1074 * _e1423);
            let _e1551 = (_e1080 * _e1428);
            let _e1552 = (_e1086 * _e1433);
            let _e1556 = ((_e1092 + ((_e1550 + _e1551) + _e1552)) - _e98);
            let _e1571 = sqrt(((_e1556 * _e1556) + ((_e1524 * _e1524) + (_e1540 * _e1540))));
            let _e1572 = (_e1436 * _e1440);
            _0_u002e_sroa_u002e_0_u002e_0_u002e_off0_1 = ((select(0f, 1f, select(((((_e101 * (_e1414 * _e1440)) * 0.9999962f) - (_e1494 - _e1495)) > ((((((abs(_e1473) + abs(_e1474)) + abs(_e1475)) + abs(_e1092)) + abs(_e98)) + (((((abs(_e1457) + abs(_e1458)) + abs(_e1459)) + abs(_e1090)) + abs(_e94)) + (((((abs(_e1441) + abs(_e1442)) + abs(_e1443)) + abs(_e1088)) + abs(_e90)) + (_e1495 + _e1494)))) * 0.0000038146973f)), (_e1414 < 0f), !((_e1414 > 0f)))) + select(1f, 0f, select((((((_e101 * (_e1439 * _e1440)) * 1.0000038f) - (_e1571 - _e1572)) + ((((((abs(_e1550) + abs(_e1551)) + abs(_e1552)) + abs(_e1092)) + abs(_e98)) + (((((abs(_e1534) + abs(_e1535)) + abs(_e1536)) + abs(_e1090)) + abs(_e94)) + (((((abs(_e1518) + abs(_e1519)) + abs(_e1520)) + abs(_e1088)) + abs(_e90)) + (_e1572 + _e1571)))) * 0.0000038146973f)) > 0f), (_e1439 < 0f), !((_e1439 > 0f))))) <= 0f);
        }
        let _e1602 = _0_u002e_sroa_u002e_0_u002e_0_u002e_off0_1;
        if _e1602 {
            let _e1604 = (_e1380 << 3u);
            let _e1607 = storage_0_5_[_e1604];
            let _e1612 = storage_0_5_[(_e1604 | 1u)];
            let _e1617 = storage_0_5_[(_e1604 | 2u)];
            let _e1622 = storage_0_5_[(_e1604 | 3u)];
            let _e1627 = storage_0_5_[(_e1604 | 4u)];
            let _e1632 = storage_0_5_[(_e1604 | 5u)];
            let _e1637 = storage_0_5_[(_e1604 | 6u)];
            let _e1642 = storage_0_5_[(_e1604 | 7u)];
            let _e1644 = (_e1622 * sqrt(_e1294));
            let _e1645 = (_e1070 * _e1607);
            let _e1646 = (_e1076 * _e1612);
            let _e1647 = (_e1082 * _e1617);
            let _e1650 = (_e1088 + ((_e1645 + _e1646) + _e1647));
            let _e1658 = (_e1072 * _e1607);
            let _e1659 = (_e1078 * _e1612);
            let _e1660 = (_e1084 * _e1617);
            let _e1663 = (_e1090 + ((_e1658 + _e1659) + _e1660));
            let _e1671 = (_e1074 * _e1607);
            let _e1672 = (_e1080 * _e1612);
            let _e1673 = (_e1086 * _e1617);
            let _e1676 = (_e1092 + ((_e1671 + _e1672) + _e1673));
            let _e1691 = ((_e1644 + (_e1644 * 0.00390625f)) + ((((((abs(_e1645) + abs(_e1646)) + abs(_e1647)) + abs(_e1088)) + (((abs(_e1658) + abs(_e1659)) + abs(_e1660)) + abs(_e1090))) + (((abs(_e1671) + abs(_e1672)) + abs(_e1673)) + abs(_e1092))) * 0.0000009536743f));
            let _e1694 = uniform_struct_0_0_.f0_;
            let _e1701 = uniform_struct_0_0_.f0_.w;
            let _e1706 = ((abs(_e1701) * 0.0000009536743f) + (dot(vec4<f32>(_e1650, _e1663, _e1676, 1f), _e1694) + _e1691));
            let _e1709 = uniform_struct_0_0_.f1_;
            let _e1716 = uniform_struct_0_0_.f1_.w;
            let _e1721 = ((dot(vec4<f32>(_e1650, _e1663, _e1676, 1f), _e1709) + _e1691) + (abs(_e1716) * 0.0000009536743f));
            let _e1724 = uniform_struct_0_0_.f2_;
            let _e1731 = uniform_struct_0_0_.f2_.w;
            let _e1736 = ((_e1691 + dot(vec4<f32>(_e1650, _e1663, _e1676, 1f), _e1724)) + (abs(_e1731) * 0.0000009536743f));
            let _e1739 = uniform_struct_0_0_.f3_;
            let _e1746 = uniform_struct_0_0_.f3_.w;
            let _e1751 = ((_e1691 + dot(vec4<f32>(_e1650, _e1663, _e1676, 1f), _e1739)) + (abs(_e1746) * 0.0000009536743f));
            let _e1754 = uniform_struct_0_0_.f4_;
            let _e1761 = uniform_struct_0_0_.f4_.w;
            let _e1766 = ((_e1691 + dot(vec4<f32>(_e1650, _e1663, _e1676, 1f), _e1754)) + (abs(_e1761) * 0.0000009536743f));
            let _e1769 = uniform_struct_0_0_.f5_;
            let _e1776 = uniform_struct_0_0_.f5_.w;
            let _e1781 = ((_e1691 + dot(vec4<f32>(_e1650, _e1663, _e1676, 1f), _e1769)) + (abs(_e1776) * 0.0000009536743f));
            let _e1783 = select(_e1706, _e1721, (_e1721 < _e1706));
            let _e1785 = select(_e1736, _e1751, (_e1751 < _e1736));
            let _e1787 = select(_e1783, _e1785, (_e1785 < _e1783));
            let _e1789 = select(_e1766, _e1781, (_e1781 < _e1766));
            if (select(_e1787, _e1789, (_e1789 < _e1787)) < 0f) {
            } else {
                let _e1794 = (_e1607 - ((((_e1300 * _e1295) + (_e1303 * _e1296)) + (_e1306 * _e1297)) * _e1339));
                let _e1795 = (_e1612 - ((((((_e1074 * _e1084) - (_e1072 * _e1086)) * _e1295) + (((_e1070 * _e1086) - (_e1074 * _e1082)) * _e1296)) + (((_e1072 * _e1082) - (_e1070 * _e1084)) * _e1297)) * _e1339));
                let _e1796 = (_e1617 - ((((((_e1072 * _e1080) - (_e1074 * _e1078)) * _e1295) + (((_e1074 * _e1076) - (_e1070 * _e1080)) * _e1296)) + (((_e1070 * _e1078) - (_e1072 * _e1076)) * _e1297)) * _e1339));
                let _e1802 = sqrt((((_e1794 * _e1794) + (_e1795 * _e1795)) + (_e1796 * _e1796)));
                let _e1814 = (((((_e1794 * _e1627) + (_e1795 * _e1632)) + (_e1796 * _e1637)) - (_e1622 + (_e1642 * _e1802))) - ((_e1622 + _e1802) * 0.0078125f));
                let _e1815 = (_e1334 * _e1814);
                if ((select(_e1815, _e1814, (_e1814 < _e1815)) * f32(_e82)) > 0f) {
                } else {
                    let _e1822 = (_e1622 * sqrt(_e1294));
                    let _e1829 = (((abs(_e1645) + abs(_e1646)) + abs(_e1647)) + abs(_e1088));
                    let _e1836 = (((abs(_e1658) + abs(_e1659)) + abs(_e1660)) + abs(_e1090));
                    let _e1843 = (((abs(_e1671) + abs(_e1672)) + abs(_e1673)) + abs(_e1092));
                    let _e1851 = ((_e1822 + (_e1822 * 0.00390625f)) + (((_e1829 + _e1836) + _e1843) * 0.0000009536743f));
                    let _e1857 = (_e24 + ((_e20 * _e1676) + ((_e12 * _e1650) + (_e16 * _e1663))));
                    let _e1861 = (_e1851 * 3f);
                    let _e1863 = (_e1829 + _e1861);
                    let _e1866 = (_e1836 + _e1861);
                    let _e1870 = (_e1843 + _e1861);
                    let _e1880 = (_e40 + ((_e36 * _e1676) + ((_e28 * _e1650) + (_e32 * _e1663))));
                    let _e1898 = (_e56 + ((_e52 * _e1676) + ((_e44 * _e1650) + (_e48 * _e1663))));
                    let _e1916 = ((((abs(_e24) + ((abs(_e20) * _e1870) + ((abs(_e12) * _e1863) + (abs(_e16) * _e1866)))) + (abs(_e40) + (((_e1863 * abs(_e28)) + (_e1866 * abs(_e32))) + (_e1870 * abs(_e36))))) + ((abs(_e56) + (((_e1863 * abs(_e44)) + (_e1866 * abs(_e48))) + (_e1870 * abs(_e52)))) * 2f)) * 0.0000009536743f);
                    let _e1917 = ((sqrt((((_e12 * _e12) + (_e16 * _e16)) + (_e20 * _e20))) * _e1851) + _e1916);
                    let _e1918 = ((_e1851 * sqrt((((_e28 * _e28) + (_e32 * _e32)) + (_e36 * _e36)))) + _e1916);
                    let _e1919 = ((_e1851 * sqrt((((_e44 * _e44) + (_e48 * _e48)) + (_e52 * _e52)))) + _e1916);
                    let _e1920 = (_e1898 - _e1919);
                    let _e1921 = (_e1898 + _e1919);
                    let _e1922 = (_e1857 - _e1917);
                    let _e1923 = (_e1857 + _e1917);
                    let _e1933 = (_e67 + (_e67 * (_e1922 / select(_e1921, _e1920, (_e1922 < 0f)))));
                    let _e1935 = (_e67 + (_e67 * (_e1923 / select(_e1921, _e1920, (_e1923 > 0f)))));
                    let _e1942 = (((abs(_e1933) + abs(_e1935)) * 0.0000009536743f) + 0.0625f);
                    let _e1951 = (ceil(((_e1933 - _e1942) + -0.5f)) - floor(((_e1942 + _e1935) + -0.5f)));
                    let _e1952 = (_e1880 - _e1918);
                    let _e1953 = (_e1880 + _e1918);
                    let _e1963 = (_e64 + (_e64 * (_e1952 / select(_e1921, _e1920, (_e1952 < 0f)))));
                    let _e1965 = (_e64 + (_e64 * (_e1953 / select(_e1921, _e1920, (_e1953 > 0f)))));
                    let _e1972 = (((abs(_e1963) + abs(_e1965)) * 0.0000009536743f) + 0.0625f);
                    let _e1981 = (ceil(((_e1963 - _e1972) + -0.5f)) - floor(((_e1972 + _e1965) + -0.5f)));
                    if ((select(1f, 0f, (_e5 == 0u)) * select(0f, select(_e1951, _e1981, (_e1981 > _e1951)), (_e1920 > 0.000001f))) > 0f) {
                    } else {
                        let _e1998 = atomicAdd((&atomic_storage_0_6_[((_e1380 * 5u) + 1u)]), 1u);
                        storage_0_7_[(_e1998 + (_e1380 * _e86))] = _e1068;
                    }
                }
            }
        }
        let _e2004 = (_e1376 + 1u);
        if (_e2004 == _e1060) {
            break;
        } else {
            member_u002e_sroa_u002e_0_u002e_0_3 = _e2004;
            continue;
        }
    }
    return;
}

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
@group(0) @binding(16)
var<storage> storage_0_16_: array<f32>;
@group(0) @binding(17)
var<storage> storage_0_17_: array<u32>;
@group(0) @binding(19)
var<storage, read_write> atomic_storage_0_19_: array<atomic<u32>>;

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
    var far_u002e_sroa_u002e_0_u002e_0_: f32;
    var far_u002e_sroa_u002e_0_u002e_0_u002e_lcssa: f32;
    var far_u002e_sroa_u002e_0_u002e_1_: f32;
    var far_u002e_sroa_u002e_0_u002e_1_u002e_lcssa: f32;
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
    var offset_u002e_sroa_u002e_0_u002e_0_: u32;
    var offset_u002e_sroa_u002e_0_u002e_1_: u32;
    var out_u002e_depth_u002e_sroa_u002e_0_u002e_1_: f32;
    var out_u002e_far_u002e_sroa_u002e_0_u002e_1_u002e_lcssa: f32;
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
        if (_e957 == 0u) {
            let _e967 = atomicAdd((&atomic_storage_0_6_[((_e125 * 5u) + 1u)]), 1u);
            storage_0_7_[(_e967 + (_e125 * _e25))] = _e124;
        } else {
            let _e972 = (_e489 - _e939);
            let _e973 = (_e489 + _e939);
            let _e974 = (_e502 - _e939);
            let _e975 = (_e502 + _e939);
            let _e976 = (_e515 - _e939);
            let _e977 = (_e515 + _e939);
            let _e981 = uniform_struct_0_4_.f0_.w;
            let _e986 = uniform_struct_0_4_.f1_.w;
            let _e992 = uniform_struct_0_4_.f2_.w;
            let _e998 = uniform_struct_0_4_.f3_.w;
            let _e999 = (_e998 + (((_e972 * _e981) + (_e974 * _e986)) + (_e976 * _e992)));
            if (_e999 > 0.000001f) {
                let _e1005 = uniform_struct_0_4_.f0_.x;
                let _e1009 = uniform_struct_0_4_.f1_.x;
                let _e1013 = uniform_struct_0_4_.f2_.x;
                let _e1017 = uniform_struct_0_4_.f3_.x;
                let _e1021 = uniform_struct_0_4_.f0_.y;
                let _e1025 = uniform_struct_0_4_.f1_.y;
                let _e1029 = uniform_struct_0_4_.f2_.y;
                let _e1033 = uniform_struct_0_4_.f3_.y;
                let _e1037 = uniform_struct_0_4_.f0_.z;
                let _e1041 = uniform_struct_0_4_.f1_.z;
                let _e1045 = uniform_struct_0_4_.f2_.z;
                let _e1049 = uniform_struct_0_4_.f3_.z;
                let _e1053 = uniform_struct_0_4_.f0_.w;
                let _e1058 = uniform_struct_0_4_.f1_.w;
                let _e1064 = uniform_struct_0_4_.f2_.w;
                let _e1070 = uniform_struct_0_4_.f3_.w;
                let _e1071 = (_e1070 + (((_e973 * _e1053) + (_e974 * _e1058)) + (_e976 * _e1064)));
                if (_e1071 > 0.000001f) {
                    let _e1077 = uniform_struct_0_4_.f0_.x;
                    let _e1081 = uniform_struct_0_4_.f1_.x;
                    let _e1085 = uniform_struct_0_4_.f2_.x;
                    let _e1089 = uniform_struct_0_4_.f3_.x;
                    let _e1093 = uniform_struct_0_4_.f0_.y;
                    let _e1097 = uniform_struct_0_4_.f1_.y;
                    let _e1101 = uniform_struct_0_4_.f2_.y;
                    let _e1105 = uniform_struct_0_4_.f3_.y;
                    let _e1109 = uniform_struct_0_4_.f0_.z;
                    let _e1113 = uniform_struct_0_4_.f1_.z;
                    let _e1117 = uniform_struct_0_4_.f2_.z;
                    let _e1121 = uniform_struct_0_4_.f3_.z;
                    let _e1125 = uniform_struct_0_4_.f0_.w;
                    let _e1130 = uniform_struct_0_4_.f1_.w;
                    let _e1136 = uniform_struct_0_4_.f2_.w;
                    let _e1142 = uniform_struct_0_4_.f3_.w;
                    let _e1143 = (_e1142 + (((_e972 * _e1125) + (_e975 * _e1130)) + (_e976 * _e1136)));
                    if (_e1143 > 0.000001f) {
                        let _e1149 = uniform_struct_0_4_.f0_.x;
                        let _e1153 = uniform_struct_0_4_.f1_.x;
                        let _e1157 = uniform_struct_0_4_.f2_.x;
                        let _e1161 = uniform_struct_0_4_.f3_.x;
                        let _e1165 = uniform_struct_0_4_.f0_.y;
                        let _e1169 = uniform_struct_0_4_.f1_.y;
                        let _e1173 = uniform_struct_0_4_.f2_.y;
                        let _e1177 = uniform_struct_0_4_.f3_.y;
                        let _e1181 = uniform_struct_0_4_.f0_.z;
                        let _e1185 = uniform_struct_0_4_.f1_.z;
                        let _e1189 = uniform_struct_0_4_.f2_.z;
                        let _e1193 = uniform_struct_0_4_.f3_.z;
                        let _e1197 = uniform_struct_0_4_.f0_.w;
                        let _e1202 = uniform_struct_0_4_.f1_.w;
                        let _e1208 = uniform_struct_0_4_.f2_.w;
                        let _e1214 = uniform_struct_0_4_.f3_.w;
                        let _e1215 = (_e1214 + (((_e973 * _e1197) + (_e975 * _e1202)) + (_e976 * _e1208)));
                        if (_e1215 > 0.000001f) {
                            let _e1221 = uniform_struct_0_4_.f0_.x;
                            let _e1225 = uniform_struct_0_4_.f1_.x;
                            let _e1229 = uniform_struct_0_4_.f2_.x;
                            let _e1233 = uniform_struct_0_4_.f3_.x;
                            let _e1237 = uniform_struct_0_4_.f0_.y;
                            let _e1241 = uniform_struct_0_4_.f1_.y;
                            let _e1245 = uniform_struct_0_4_.f2_.y;
                            let _e1249 = uniform_struct_0_4_.f3_.y;
                            let _e1253 = uniform_struct_0_4_.f0_.z;
                            let _e1257 = uniform_struct_0_4_.f1_.z;
                            let _e1261 = uniform_struct_0_4_.f2_.z;
                            let _e1265 = uniform_struct_0_4_.f3_.z;
                            let _e1269 = uniform_struct_0_4_.f0_.w;
                            let _e1274 = uniform_struct_0_4_.f1_.w;
                            let _e1280 = uniform_struct_0_4_.f2_.w;
                            let _e1286 = uniform_struct_0_4_.f3_.w;
                            let _e1287 = (_e1286 + (((_e972 * _e1269) + (_e974 * _e1274)) + (_e977 * _e1280)));
                            if (_e1287 > 0.000001f) {
                                let _e1293 = uniform_struct_0_4_.f0_.x;
                                let _e1297 = uniform_struct_0_4_.f1_.x;
                                let _e1301 = uniform_struct_0_4_.f2_.x;
                                let _e1305 = uniform_struct_0_4_.f3_.x;
                                let _e1309 = uniform_struct_0_4_.f0_.y;
                                let _e1313 = uniform_struct_0_4_.f1_.y;
                                let _e1317 = uniform_struct_0_4_.f2_.y;
                                let _e1321 = uniform_struct_0_4_.f3_.y;
                                let _e1325 = uniform_struct_0_4_.f0_.z;
                                let _e1329 = uniform_struct_0_4_.f1_.z;
                                let _e1333 = uniform_struct_0_4_.f2_.z;
                                let _e1337 = uniform_struct_0_4_.f3_.z;
                                let _e1341 = uniform_struct_0_4_.f0_.w;
                                let _e1346 = uniform_struct_0_4_.f1_.w;
                                let _e1352 = uniform_struct_0_4_.f2_.w;
                                let _e1358 = uniform_struct_0_4_.f3_.w;
                                let _e1359 = (_e1358 + (((_e973 * _e1341) + (_e974 * _e1346)) + (_e977 * _e1352)));
                                if (_e1359 > 0.000001f) {
                                    let _e1365 = uniform_struct_0_4_.f0_.x;
                                    let _e1369 = uniform_struct_0_4_.f1_.x;
                                    let _e1373 = uniform_struct_0_4_.f2_.x;
                                    let _e1377 = uniform_struct_0_4_.f3_.x;
                                    let _e1381 = uniform_struct_0_4_.f0_.y;
                                    let _e1385 = uniform_struct_0_4_.f1_.y;
                                    let _e1389 = uniform_struct_0_4_.f2_.y;
                                    let _e1393 = uniform_struct_0_4_.f3_.y;
                                    let _e1397 = uniform_struct_0_4_.f0_.z;
                                    let _e1401 = uniform_struct_0_4_.f1_.z;
                                    let _e1405 = uniform_struct_0_4_.f2_.z;
                                    let _e1409 = uniform_struct_0_4_.f3_.z;
                                    let _e1413 = uniform_struct_0_4_.f0_.w;
                                    let _e1418 = uniform_struct_0_4_.f1_.w;
                                    let _e1424 = uniform_struct_0_4_.f2_.w;
                                    let _e1430 = uniform_struct_0_4_.f3_.w;
                                    let _e1431 = (_e1430 + (((_e972 * _e1413) + (_e975 * _e1418)) + (_e977 * _e1424)));
                                    if (_e1431 > 0.000001f) {
                                        let _e1437 = uniform_struct_0_4_.f0_.x;
                                        let _e1441 = uniform_struct_0_4_.f1_.x;
                                        let _e1445 = uniform_struct_0_4_.f2_.x;
                                        let _e1449 = uniform_struct_0_4_.f3_.x;
                                        let _e1453 = uniform_struct_0_4_.f0_.y;
                                        let _e1457 = uniform_struct_0_4_.f1_.y;
                                        let _e1461 = uniform_struct_0_4_.f2_.y;
                                        let _e1465 = uniform_struct_0_4_.f3_.y;
                                        let _e1469 = uniform_struct_0_4_.f0_.z;
                                        let _e1473 = uniform_struct_0_4_.f1_.z;
                                        let _e1477 = uniform_struct_0_4_.f2_.z;
                                        let _e1481 = uniform_struct_0_4_.f3_.z;
                                        let _e1485 = uniform_struct_0_4_.f0_.w;
                                        let _e1490 = uniform_struct_0_4_.f1_.w;
                                        let _e1496 = uniform_struct_0_4_.f2_.w;
                                        let _e1502 = uniform_struct_0_4_.f3_.w;
                                        let _e1503 = (_e1502 + (((_e973 * _e1485) + (_e975 * _e1490)) + (_e977 * _e1496)));
                                        if (_e1503 > 0.000001f) {
                                            let _e1512 = ((_e1481 + (((_e972 * _e1469) + (_e975 * _e1473)) + (_e977 * _e1477))) / _e1431);
                                            let _e1519 = ((_e1409 + (((_e973 * _e1397) + (_e974 * _e1401)) + (_e977 * _e1405))) / _e1359);
                                            let _e1526 = ((_e1337 + (((_e972 * _e1325) + (_e974 * _e1329)) + (_e977 * _e1333))) / _e1287);
                                            let _e1533 = ((_e1265 + (((_e973 * _e1253) + (_e975 * _e1257)) + (_e976 * _e1261))) / _e1215);
                                            let _e1540 = ((_e1193 + (((_e972 * _e1181) + (_e975 * _e1185)) + (_e976 * _e1189))) / _e1143);
                                            let _e1547 = ((_e1121 + (((_e973 * _e1109) + (_e974 * _e1113)) + (_e976 * _e1117))) / _e1071);
                                            let _e1554 = ((_e1049 + (((_e972 * _e1037) + (_e974 * _e1041)) + (_e976 * _e1045))) / _e999);
                                            let _e1558 = select(3e38f, _e1554, (_e1554 < 3e38f));
                                            let _e1560 = select(_e1558, _e1547, (_e1547 < _e1558));
                                            let _e1562 = select(_e1560, _e1540, (_e1540 < _e1560));
                                            let _e1564 = select(_e1562, _e1533, (_e1533 < _e1562));
                                            let _e1566 = select(_e1564, _e1526, (_e1526 < _e1564));
                                            let _e1568 = select(_e1566, _e1519, (_e1519 < _e1566));
                                            let _e1570 = select(_e1568, _e1512, (_e1512 < _e1568));
                                            let _e1577 = ((_e1465 + (((_e972 * _e1453) + (_e975 * _e1457)) + (_e977 * _e1461))) / _e1431);
                                            let _e1584 = ((_e1393 + (((_e973 * _e1381) + (_e974 * _e1385)) + (_e977 * _e1389))) / _e1359);
                                            let _e1591 = ((_e1321 + (((_e972 * _e1309) + (_e974 * _e1313)) + (_e977 * _e1317))) / _e1287);
                                            let _e1598 = ((_e1249 + (((_e973 * _e1237) + (_e975 * _e1241)) + (_e976 * _e1245))) / _e1215);
                                            let _e1605 = ((_e1177 + (((_e972 * _e1165) + (_e975 * _e1169)) + (_e976 * _e1173))) / _e1143);
                                            let _e1612 = ((_e1105 + (((_e973 * _e1093) + (_e974 * _e1097)) + (_e976 * _e1101))) / _e1071);
                                            let _e1619 = ((_e1033 + (((_e972 * _e1021) + (_e974 * _e1025)) + (_e976 * _e1029))) / _e999);
                                            let _e1623 = select(-3e38f, _e1619, (_e1619 > -3e38f));
                                            let _e1625 = select(_e1623, _e1612, (_e1612 > _e1623));
                                            let _e1627 = select(_e1625, _e1605, (_e1605 > _e1625));
                                            let _e1629 = select(_e1627, _e1598, (_e1598 > _e1627));
                                            let _e1631 = select(_e1629, _e1591, (_e1591 > _e1629));
                                            let _e1633 = select(_e1631, _e1584, (_e1584 > _e1631));
                                            let _e1635 = select(_e1633, _e1577, (_e1577 > _e1633));
                                            let _e1639 = select(3e38f, _e1619, (_e1619 < 3e38f));
                                            let _e1641 = select(_e1639, _e1612, (_e1612 < _e1639));
                                            let _e1643 = select(_e1641, _e1605, (_e1605 < _e1641));
                                            let _e1645 = select(_e1643, _e1598, (_e1598 < _e1643));
                                            let _e1647 = select(_e1645, _e1591, (_e1591 < _e1645));
                                            let _e1649 = select(_e1647, _e1584, (_e1584 < _e1647));
                                            let _e1651 = select(_e1649, _e1577, (_e1577 < _e1649));
                                            let _e1658 = ((_e1449 + (((_e972 * _e1437) + (_e975 * _e1441)) + (_e977 * _e1445))) / _e1431);
                                            let _e1665 = ((_e1377 + (((_e973 * _e1365) + (_e974 * _e1369)) + (_e977 * _e1373))) / _e1359);
                                            let _e1672 = ((_e1305 + (((_e972 * _e1293) + (_e974 * _e1297)) + (_e977 * _e1301))) / _e1287);
                                            let _e1679 = ((_e1233 + (((_e973 * _e1221) + (_e975 * _e1225)) + (_e976 * _e1229))) / _e1215);
                                            let _e1686 = ((_e1161 + (((_e972 * _e1149) + (_e975 * _e1153)) + (_e976 * _e1157))) / _e1143);
                                            let _e1693 = ((_e1089 + (((_e973 * _e1077) + (_e974 * _e1081)) + (_e976 * _e1085))) / _e1071);
                                            let _e1700 = ((_e1017 + (((_e972 * _e1005) + (_e974 * _e1009)) + (_e976 * _e1013))) / _e999);
                                            let _e1704 = select(-3e38f, _e1700, (_e1700 > -3e38f));
                                            let _e1706 = select(_e1704, _e1693, (_e1693 > _e1704));
                                            let _e1708 = select(_e1706, _e1686, (_e1686 > _e1706));
                                            let _e1710 = select(_e1708, _e1679, (_e1679 > _e1708));
                                            let _e1712 = select(_e1710, _e1672, (_e1672 > _e1710));
                                            let _e1714 = select(_e1712, _e1665, (_e1665 > _e1712));
                                            let _e1716 = select(_e1714, _e1658, (_e1658 > _e1714));
                                            let _e1720 = select(3e38f, _e1700, (_e1700 < 3e38f));
                                            let _e1722 = select(_e1720, _e1693, (_e1693 < _e1720));
                                            let _e1724 = select(_e1722, _e1686, (_e1686 < _e1722));
                                            let _e1726 = select(_e1724, _e1679, (_e1679 < _e1724));
                                            let _e1728 = select(_e1726, _e1672, (_e1672 < _e1726));
                                            let _e1730 = select(_e1728, _e1665, (_e1665 < _e1728));
                                            let _e1732 = select(_e1730, _e1658, (_e1658 < _e1730));
                                            let _e1736 = uniform_struct_0_4_.f0_.x;
                                            let _e1741 = uniform_struct_0_4_.f1_.x;
                                            let _e1747 = uniform_struct_0_4_.f2_.x;
                                            let _e1753 = uniform_struct_0_4_.f3_.x;
                                            let _e1755 = ((_e1753 + (((_e973 * _e1736) + (_e975 * _e1741)) + (_e977 * _e1747))) / _e1503);
                                            let _e1759 = uniform_struct_0_4_.f0_.y;
                                            let _e1764 = uniform_struct_0_4_.f1_.y;
                                            let _e1770 = uniform_struct_0_4_.f2_.y;
                                            let _e1776 = uniform_struct_0_4_.f3_.y;
                                            let _e1778 = ((_e1776 + (((_e973 * _e1759) + (_e975 * _e1764)) + (_e977 * _e1770))) / _e1503);
                                            let _e1782 = uniform_struct_0_4_.f0_.z;
                                            let _e1787 = uniform_struct_0_4_.f1_.z;
                                            let _e1793 = uniform_struct_0_4_.f2_.z;
                                            let _e1799 = uniform_struct_0_4_.f3_.z;
                                            let _e1801 = ((_e1799 + (((_e973 * _e1782) + (_e975 * _e1787)) + (_e977 * _e1793))) / _e1503);
                                            let _e1803 = select(_e1732, _e1755, (_e1755 < _e1732));
                                            let _e1805 = select(_e1716, _e1755, (_e1755 > _e1716));
                                            let _e1807 = select(_e1651, _e1778, (_e1778 < _e1651));
                                            let _e1809 = select(_e1635, _e1778, (_e1778 > _e1635));
                                            let _e1811 = select(_e1570, _e1801, (_e1801 < _e1570));
                                            if select((_e1807 > _e1809), true, select((_e1803 > _e1805), true, (_e1811 < 0f))) {
                                                let _e1827 = atomicAdd((&atomic_storage_0_6_[((_e125 * 5u) + 1u)]), 1u);
                                                storage_0_7_[(_e1827 + (_e125 * _e25))] = _e124;
                                            } else {
                                                let _e1834 = uniform_struct_0_4_.f4_;
                                                let _e1835 = f32(_e1834);
                                                let _e1838 = uniform_struct_0_4_.f5_;
                                                let _e1839 = f32(_e1838);
                                                let _e1849 = (_e1835 + -1f);
                                                let _e1873 = (_e1839 + -1f);
                                                let _e1890 = uniform_struct_0_4_.f6_;
                                                let _e1893 = uniform_struct_0_4_.f4_;
                                                let _e1899 = uniform_struct_0_4_.f5_;
                                                offset_u002e_sroa_u002e_0_u002e_0_ = 0u;
                                                level_u002e_sroa_u002e_0_u002e_0_ = 1u;
                                                first_x_u002e_sroa_u002e_0_u002e_0_ = (u32(clamp((floor((((_e1803 * 0.5f) + 0.5f) * _e1835)) + -1f), 0f, _e1849)) >> 1u);
                                                last_x_u002e_sroa_u002e_0_u002e_0_ = (u32(clamp((floor((((_e1805 * 0.5f) + 0.5f) * _e1835)) + 1f), 0f, _e1849)) >> 1u);
                                                first_y_u002e_sroa_u002e_0_u002e_0_ = (u32(clamp((floor(((0.5f - (_e1809 * 0.5f)) * _e1839)) + -1f), 0f, _e1873)) >> 1u);
                                                last_y_u002e_sroa_u002e_0_u002e_0_ = (u32(clamp((floor(((0.5f - (_e1807 * 0.5f)) * _e1839)) + 1f), 0f, _e1873)) >> 1u);
                                                step_u002e_sroa_u002e_0_u002e_0_ = 0u;
                                                width_u002e_sroa_u002e_0_u002e_1_ = (_e1893 - (_e1893 >> 1u));
                                                height_u002e_sroa_u002e_0_u002e_1_ = (_e1899 - (_e1899 >> 1u));
                                                loop {
                                                    let _e1924 = offset_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e1926 = level_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e1928 = first_x_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e1930 = last_x_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e1932 = first_y_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e1934 = last_y_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e1936 = step_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e1938 = width_u002e_sroa_u002e_0_u002e_1_;
                                                    let _e1940 = height_u002e_sroa_u002e_0_u002e_1_;
                                                    if select(false, (_e1926 < _e1890), (max((_e1934 - _e1932), (_e1930 - _e1928)) > 3u)) {
                                                        height_u002e_sroa_u002e_0_u002e_2_ = ((_e1940 >> 1u) + (_e1940 & 1u));
                                                        width_u002e_sroa_u002e_0_u002e_2_ = ((_e1938 >> 1u) + (_e1938 & 1u));
                                                        last_y_u002e_sroa_u002e_0_u002e_1_ = (_e1934 >> 1u);
                                                        first_y_u002e_sroa_u002e_0_u002e_2_ = (_e1932 >> 1u);
                                                        last_x_u002e_sroa_u002e_0_u002e_1_ = (_e1930 >> 1u);
                                                        first_x_u002e_sroa_u002e_0_u002e_1_ = (_e1928 >> 1u);
                                                        level_u002e_sroa_u002e_0_u002e_1_ = (_e1926 + 1u);
                                                        offset_u002e_sroa_u002e_0_u002e_1_ = (_e1924 + (_e1938 * _e1940));
                                                    } else {
                                                        height_u002e_sroa_u002e_0_u002e_2_ = _e1940;
                                                        width_u002e_sroa_u002e_0_u002e_2_ = _e1938;
                                                        last_y_u002e_sroa_u002e_0_u002e_1_ = _e1934;
                                                        first_y_u002e_sroa_u002e_0_u002e_2_ = _e1932;
                                                        last_x_u002e_sroa_u002e_0_u002e_1_ = _e1930;
                                                        first_x_u002e_sroa_u002e_0_u002e_1_ = _e1928;
                                                        level_u002e_sroa_u002e_0_u002e_1_ = _e1926;
                                                        offset_u002e_sroa_u002e_0_u002e_1_ = _e1924;
                                                    }
                                                    let _e1988 = height_u002e_sroa_u002e_0_u002e_2_;
                                                    let _e1990 = width_u002e_sroa_u002e_0_u002e_2_;
                                                    out_u002e_width_u002e_sroa_u002e_0_u002e_2_ = _e1990;
                                                    let _e1993 = last_y_u002e_sroa_u002e_0_u002e_1_;
                                                    out_u002e_last_y_u002e_sroa_u002e_0_u002e_1_ = _e1993;
                                                    let _e1996 = first_y_u002e_sroa_u002e_0_u002e_2_;
                                                    out_u002e_first_y_u002e_sroa_u002e_0_u002e_2_ = _e1996;
                                                    let _e1999 = last_x_u002e_sroa_u002e_0_u002e_1_;
                                                    out_u002e_last_x_u002e_sroa_u002e_0_u002e_1_ = _e1999;
                                                    let _e2002 = first_x_u002e_sroa_u002e_0_u002e_1_;
                                                    out_u002e_first_x_u002e_sroa_u002e_0_u002e_1_ = _e2002;
                                                    let _e2005 = level_u002e_sroa_u002e_0_u002e_1_;
                                                    let _e2007 = offset_u002e_sroa_u002e_0_u002e_1_;
                                                    out_u002e_offset_u002e_sroa_u002e_0_u002e_1_ = _e2007;
                                                    let _e2010 = (_e1936 + 1u);
                                                    if (_e2010 == 16u) {
                                                        break;
                                                    } else {
                                                        offset_u002e_sroa_u002e_0_u002e_0_ = _e2007;
                                                        level_u002e_sroa_u002e_0_u002e_0_ = _e2005;
                                                        first_x_u002e_sroa_u002e_0_u002e_0_ = _e2002;
                                                        last_x_u002e_sroa_u002e_0_u002e_0_ = _e1999;
                                                        first_y_u002e_sroa_u002e_0_u002e_0_ = _e1996;
                                                        last_y_u002e_sroa_u002e_0_u002e_0_ = _e1993;
                                                        step_u002e_sroa_u002e_0_u002e_0_ = _e2010;
                                                        width_u002e_sroa_u002e_0_u002e_1_ = _e1990;
                                                        height_u002e_sroa_u002e_0_u002e_1_ = _e1988;
                                                        continue;
                                                    }
                                                }
                                                let _e2023 = out_u002e_first_y_u002e_sroa_u002e_0_u002e_2_;
                                                let _e2025 = out_u002e_last_y_u002e_sroa_u002e_0_u002e_1_;
                                                let _e2027 = out_u002e_first_x_u002e_sroa_u002e_0_u002e_1_;
                                                let _e2029 = out_u002e_last_x_u002e_sroa_u002e_0_u002e_1_;
                                                let _e2031 = out_u002e_width_u002e_sroa_u002e_0_u002e_2_;
                                                let _e2033 = out_u002e_offset_u002e_sroa_u002e_0_u002e_1_;
                                                if (_e2023 > _e2025) {
                                                    far_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = 0f;
                                                } else {
                                                    far_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                    first_y_u002e_sroa_u002e_0_u002e_1_ = _e2023;
                                                    loop {
                                                        let _e2044 = far_u002e_sroa_u002e_0_u002e_0_;
                                                        let _e2046 = first_y_u002e_sroa_u002e_0_u002e_1_;
                                                        if (_e2027 > _e2029) {
                                                            far_u002e_sroa_u002e_0_u002e_1_u002e_lcssa = _e2044;
                                                        } else {
                                                            far_u002e_sroa_u002e_0_u002e_1_ = _e2044;
                                                            tx_u002e_sroa_u002e_0_u002e_0_ = _e2027;
                                                            loop {
                                                                let _e2053 = far_u002e_sroa_u002e_0_u002e_1_;
                                                                let _e2055 = tx_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e2056 = (((_e2046 * _e2031) + _e2033) + _e2055);
                                                                if (_e2056 < arrayLength((&storage_0_10_))) {
                                                                    let _e2060 = storage_0_10_[_e2056];
                                                                    depth_u002e_sroa_u002e_0_u002e_0_ = _e2060;
                                                                } else {
                                                                    depth_u002e_sroa_u002e_0_u002e_0_ = 3e38f;
                                                                }
                                                                let _e2065 = depth_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e2067 = select(_e2053, _e2065, (_e2065 > _e2053));
                                                                out_u002e_depth_u002e_sroa_u002e_0_u002e_1_ = _e2067;
                                                                if (_e2055 == _e2029) {
                                                                    far_u002e_sroa_u002e_0_u002e_1_u002e_lcssa = _e2067;
                                                                    break;
                                                                } else {
                                                                    far_u002e_sroa_u002e_0_u002e_1_ = _e2067;
                                                                    tx_u002e_sroa_u002e_0_u002e_0_ = (_e2055 + 1u);
                                                                    continue;
                                                                }
                                                            }
                                                        }
                                                        let _e2080 = far_u002e_sroa_u002e_0_u002e_1_u002e_lcssa;
                                                        out_u002e_far_u002e_sroa_u002e_0_u002e_1_u002e_lcssa = _e2080;
                                                        if (_e2046 == _e2025) {
                                                            far_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e2080;
                                                            break;
                                                        } else {
                                                            far_u002e_sroa_u002e_0_u002e_0_ = _e2080;
                                                            first_y_u002e_sroa_u002e_0_u002e_1_ = (_e2046 + 1u);
                                                            continue;
                                                        }
                                                    }
                                                }
                                                let _e2091 = far_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
                                                if (_e1811 > _e2091) {
                                                    let _e2096 = atomicAdd((&atomic_storage_0_6_[_e7]), 1u);
                                                    if (_e2096 < _e4) {
                                                        let _e2099 = (_e2096 << 1u);
                                                        storage_0_9_[_e2099] = _e124;
                                                        storage_0_9_[(_e2099 | 1u)] = _e125;
                                                    } else {
                                                        let _e2113 = atomicAdd((&atomic_storage_0_6_[((_e125 * 5u) + 1u)]), 1u);
                                                        storage_0_7_[(_e2113 + (_e125 * _e25))] = _e124;
                                                    }
                                                } else {
                                                    let _e2125 = atomicAdd((&atomic_storage_0_6_[((_e125 * 5u) + 1u)]), 1u);
                                                    storage_0_7_[(_e2125 + (_e125 * _e25))] = _e124;
                                                }
                                            }
                                        } else {
                                            let _e2137 = atomicAdd((&atomic_storage_0_6_[((_e125 * 5u) + 1u)]), 1u);
                                            storage_0_7_[(_e2137 + (_e125 * _e25))] = _e124;
                                        }
                                    } else {
                                        let _e2149 = atomicAdd((&atomic_storage_0_6_[((_e125 * 5u) + 1u)]), 1u);
                                        storage_0_7_[(_e2149 + (_e125 * _e25))] = _e124;
                                    }
                                } else {
                                    let _e2161 = atomicAdd((&atomic_storage_0_6_[((_e125 * 5u) + 1u)]), 1u);
                                    storage_0_7_[(_e2161 + (_e125 * _e25))] = _e124;
                                }
                            } else {
                                let _e2173 = atomicAdd((&atomic_storage_0_6_[((_e125 * 5u) + 1u)]), 1u);
                                storage_0_7_[(_e2173 + (_e125 * _e25))] = _e124;
                            }
                        } else {
                            let _e2185 = atomicAdd((&atomic_storage_0_6_[((_e125 * 5u) + 1u)]), 1u);
                            storage_0_7_[(_e2185 + (_e125 * _e25))] = _e124;
                        }
                    } else {
                        let _e2197 = atomicAdd((&atomic_storage_0_6_[((_e125 * 5u) + 1u)]), 1u);
                        storage_0_7_[(_e2197 + (_e125 * _e25))] = _e124;
                    }
                } else {
                    let _e2209 = atomicAdd((&atomic_storage_0_6_[((_e125 * 5u) + 1u)]), 1u);
                    storage_0_7_[(_e2209 + (_e125 * _e25))] = _e124;
                }
            } else {
                let _e2221 = atomicAdd((&atomic_storage_0_6_[((_e125 * 5u) + 1u)]), 1u);
                storage_0_7_[(_e2221 + (_e125 * _e25))] = _e124;
            }
        }
    }
    return;
}

@compute @workgroup_size(64, 1, 1)
fn cs_main_meshlet_late(@builtin(global_invocation_id) global_invocation_id_3: vec3<u32>) {
    var depth_u002e_sroa_u002e_0_u002e_0_1: f32;
    var far_u002e_sroa_u002e_0_u002e_0_1: f32;
    var far_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_1: f32;
    var far_u002e_sroa_u002e_0_u002e_1_1: f32;
    var far_u002e_sroa_u002e_0_u002e_1_u002e_lcssa_1: f32;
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
    var offset_u002e_sroa_u002e_0_u002e_0_1: u32;
    var offset_u002e_sroa_u002e_0_u002e_1_1: u32;
    var out_u002e_depth_u002e_sroa_u002e_0_u002e_1_1: f32;
    var out_u002e_far_u002e_sroa_u002e_0_u002e_1_u002e_lcssa_1: f32;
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
        if (_e210 == 0u) {
            let _e220 = atomicAdd((&atomic_storage_0_6_[((_e24 * 5u) + 1u)]), 1u);
            storage_0_7_[(_e220 + (_e24 * _e7))] = _e19;
        } else {
            let _e225 = (_e151 - _e192);
            let _e226 = (_e151 + _e192);
            let _e227 = (_e164 - _e192);
            let _e228 = (_e164 + _e192);
            let _e229 = (_e177 - _e192);
            let _e230 = (_e177 + _e192);
            let _e234 = uniform_struct_0_4_.f0_.w;
            let _e239 = uniform_struct_0_4_.f1_.w;
            let _e245 = uniform_struct_0_4_.f2_.w;
            let _e251 = uniform_struct_0_4_.f3_.w;
            let _e252 = (_e251 + (((_e225 * _e234) + (_e227 * _e239)) + (_e229 * _e245)));
            if (_e252 > 0.000001f) {
                let _e258 = uniform_struct_0_4_.f0_.x;
                let _e262 = uniform_struct_0_4_.f1_.x;
                let _e266 = uniform_struct_0_4_.f2_.x;
                let _e270 = uniform_struct_0_4_.f3_.x;
                let _e274 = uniform_struct_0_4_.f0_.y;
                let _e278 = uniform_struct_0_4_.f1_.y;
                let _e282 = uniform_struct_0_4_.f2_.y;
                let _e286 = uniform_struct_0_4_.f3_.y;
                let _e290 = uniform_struct_0_4_.f0_.z;
                let _e294 = uniform_struct_0_4_.f1_.z;
                let _e298 = uniform_struct_0_4_.f2_.z;
                let _e302 = uniform_struct_0_4_.f3_.z;
                let _e306 = uniform_struct_0_4_.f0_.w;
                let _e311 = uniform_struct_0_4_.f1_.w;
                let _e317 = uniform_struct_0_4_.f2_.w;
                let _e323 = uniform_struct_0_4_.f3_.w;
                let _e324 = (_e323 + (((_e226 * _e306) + (_e227 * _e311)) + (_e229 * _e317)));
                if (_e324 > 0.000001f) {
                    let _e330 = uniform_struct_0_4_.f0_.x;
                    let _e334 = uniform_struct_0_4_.f1_.x;
                    let _e338 = uniform_struct_0_4_.f2_.x;
                    let _e342 = uniform_struct_0_4_.f3_.x;
                    let _e346 = uniform_struct_0_4_.f0_.y;
                    let _e350 = uniform_struct_0_4_.f1_.y;
                    let _e354 = uniform_struct_0_4_.f2_.y;
                    let _e358 = uniform_struct_0_4_.f3_.y;
                    let _e362 = uniform_struct_0_4_.f0_.z;
                    let _e366 = uniform_struct_0_4_.f1_.z;
                    let _e370 = uniform_struct_0_4_.f2_.z;
                    let _e374 = uniform_struct_0_4_.f3_.z;
                    let _e378 = uniform_struct_0_4_.f0_.w;
                    let _e383 = uniform_struct_0_4_.f1_.w;
                    let _e389 = uniform_struct_0_4_.f2_.w;
                    let _e395 = uniform_struct_0_4_.f3_.w;
                    let _e396 = (_e395 + (((_e225 * _e378) + (_e228 * _e383)) + (_e229 * _e389)));
                    if (_e396 > 0.000001f) {
                        let _e402 = uniform_struct_0_4_.f0_.x;
                        let _e406 = uniform_struct_0_4_.f1_.x;
                        let _e410 = uniform_struct_0_4_.f2_.x;
                        let _e414 = uniform_struct_0_4_.f3_.x;
                        let _e418 = uniform_struct_0_4_.f0_.y;
                        let _e422 = uniform_struct_0_4_.f1_.y;
                        let _e426 = uniform_struct_0_4_.f2_.y;
                        let _e430 = uniform_struct_0_4_.f3_.y;
                        let _e434 = uniform_struct_0_4_.f0_.z;
                        let _e438 = uniform_struct_0_4_.f1_.z;
                        let _e442 = uniform_struct_0_4_.f2_.z;
                        let _e446 = uniform_struct_0_4_.f3_.z;
                        let _e450 = uniform_struct_0_4_.f0_.w;
                        let _e455 = uniform_struct_0_4_.f1_.w;
                        let _e461 = uniform_struct_0_4_.f2_.w;
                        let _e467 = uniform_struct_0_4_.f3_.w;
                        let _e468 = (_e467 + (((_e226 * _e450) + (_e228 * _e455)) + (_e229 * _e461)));
                        if (_e468 > 0.000001f) {
                            let _e474 = uniform_struct_0_4_.f0_.x;
                            let _e478 = uniform_struct_0_4_.f1_.x;
                            let _e482 = uniform_struct_0_4_.f2_.x;
                            let _e486 = uniform_struct_0_4_.f3_.x;
                            let _e490 = uniform_struct_0_4_.f0_.y;
                            let _e494 = uniform_struct_0_4_.f1_.y;
                            let _e498 = uniform_struct_0_4_.f2_.y;
                            let _e502 = uniform_struct_0_4_.f3_.y;
                            let _e506 = uniform_struct_0_4_.f0_.z;
                            let _e510 = uniform_struct_0_4_.f1_.z;
                            let _e514 = uniform_struct_0_4_.f2_.z;
                            let _e518 = uniform_struct_0_4_.f3_.z;
                            let _e522 = uniform_struct_0_4_.f0_.w;
                            let _e527 = uniform_struct_0_4_.f1_.w;
                            let _e533 = uniform_struct_0_4_.f2_.w;
                            let _e539 = uniform_struct_0_4_.f3_.w;
                            let _e540 = (_e539 + (((_e225 * _e522) + (_e227 * _e527)) + (_e230 * _e533)));
                            if (_e540 > 0.000001f) {
                                let _e546 = uniform_struct_0_4_.f0_.x;
                                let _e550 = uniform_struct_0_4_.f1_.x;
                                let _e554 = uniform_struct_0_4_.f2_.x;
                                let _e558 = uniform_struct_0_4_.f3_.x;
                                let _e562 = uniform_struct_0_4_.f0_.y;
                                let _e566 = uniform_struct_0_4_.f1_.y;
                                let _e570 = uniform_struct_0_4_.f2_.y;
                                let _e574 = uniform_struct_0_4_.f3_.y;
                                let _e578 = uniform_struct_0_4_.f0_.z;
                                let _e582 = uniform_struct_0_4_.f1_.z;
                                let _e586 = uniform_struct_0_4_.f2_.z;
                                let _e590 = uniform_struct_0_4_.f3_.z;
                                let _e594 = uniform_struct_0_4_.f0_.w;
                                let _e599 = uniform_struct_0_4_.f1_.w;
                                let _e605 = uniform_struct_0_4_.f2_.w;
                                let _e611 = uniform_struct_0_4_.f3_.w;
                                let _e612 = (_e611 + (((_e226 * _e594) + (_e227 * _e599)) + (_e230 * _e605)));
                                if (_e612 > 0.000001f) {
                                    let _e618 = uniform_struct_0_4_.f0_.x;
                                    let _e622 = uniform_struct_0_4_.f1_.x;
                                    let _e626 = uniform_struct_0_4_.f2_.x;
                                    let _e630 = uniform_struct_0_4_.f3_.x;
                                    let _e634 = uniform_struct_0_4_.f0_.y;
                                    let _e638 = uniform_struct_0_4_.f1_.y;
                                    let _e642 = uniform_struct_0_4_.f2_.y;
                                    let _e646 = uniform_struct_0_4_.f3_.y;
                                    let _e650 = uniform_struct_0_4_.f0_.z;
                                    let _e654 = uniform_struct_0_4_.f1_.z;
                                    let _e658 = uniform_struct_0_4_.f2_.z;
                                    let _e662 = uniform_struct_0_4_.f3_.z;
                                    let _e666 = uniform_struct_0_4_.f0_.w;
                                    let _e671 = uniform_struct_0_4_.f1_.w;
                                    let _e677 = uniform_struct_0_4_.f2_.w;
                                    let _e683 = uniform_struct_0_4_.f3_.w;
                                    let _e684 = (_e683 + (((_e225 * _e666) + (_e228 * _e671)) + (_e230 * _e677)));
                                    if (_e684 > 0.000001f) {
                                        let _e690 = uniform_struct_0_4_.f0_.x;
                                        let _e694 = uniform_struct_0_4_.f1_.x;
                                        let _e698 = uniform_struct_0_4_.f2_.x;
                                        let _e702 = uniform_struct_0_4_.f3_.x;
                                        let _e706 = uniform_struct_0_4_.f0_.y;
                                        let _e710 = uniform_struct_0_4_.f1_.y;
                                        let _e714 = uniform_struct_0_4_.f2_.y;
                                        let _e718 = uniform_struct_0_4_.f3_.y;
                                        let _e722 = uniform_struct_0_4_.f0_.z;
                                        let _e726 = uniform_struct_0_4_.f1_.z;
                                        let _e730 = uniform_struct_0_4_.f2_.z;
                                        let _e734 = uniform_struct_0_4_.f3_.z;
                                        let _e738 = uniform_struct_0_4_.f0_.w;
                                        let _e743 = uniform_struct_0_4_.f1_.w;
                                        let _e749 = uniform_struct_0_4_.f2_.w;
                                        let _e755 = uniform_struct_0_4_.f3_.w;
                                        let _e756 = (_e755 + (((_e226 * _e738) + (_e228 * _e743)) + (_e230 * _e749)));
                                        if (_e756 > 0.000001f) {
                                            let _e765 = ((_e734 + (((_e225 * _e722) + (_e228 * _e726)) + (_e230 * _e730))) / _e684);
                                            let _e772 = ((_e662 + (((_e226 * _e650) + (_e227 * _e654)) + (_e230 * _e658))) / _e612);
                                            let _e779 = ((_e590 + (((_e225 * _e578) + (_e227 * _e582)) + (_e230 * _e586))) / _e540);
                                            let _e786 = ((_e518 + (((_e226 * _e506) + (_e228 * _e510)) + (_e229 * _e514))) / _e468);
                                            let _e793 = ((_e446 + (((_e225 * _e434) + (_e228 * _e438)) + (_e229 * _e442))) / _e396);
                                            let _e800 = ((_e374 + (((_e226 * _e362) + (_e227 * _e366)) + (_e229 * _e370))) / _e324);
                                            let _e807 = ((_e302 + (((_e225 * _e290) + (_e227 * _e294)) + (_e229 * _e298))) / _e252);
                                            let _e811 = select(3e38f, _e807, (_e807 < 3e38f));
                                            let _e813 = select(_e811, _e800, (_e800 < _e811));
                                            let _e815 = select(_e813, _e793, (_e793 < _e813));
                                            let _e817 = select(_e815, _e786, (_e786 < _e815));
                                            let _e819 = select(_e817, _e779, (_e779 < _e817));
                                            let _e821 = select(_e819, _e772, (_e772 < _e819));
                                            let _e823 = select(_e821, _e765, (_e765 < _e821));
                                            let _e830 = ((_e718 + (((_e225 * _e706) + (_e228 * _e710)) + (_e230 * _e714))) / _e684);
                                            let _e837 = ((_e646 + (((_e226 * _e634) + (_e227 * _e638)) + (_e230 * _e642))) / _e612);
                                            let _e844 = ((_e574 + (((_e225 * _e562) + (_e227 * _e566)) + (_e230 * _e570))) / _e540);
                                            let _e851 = ((_e502 + (((_e226 * _e490) + (_e228 * _e494)) + (_e229 * _e498))) / _e468);
                                            let _e858 = ((_e430 + (((_e225 * _e418) + (_e228 * _e422)) + (_e229 * _e426))) / _e396);
                                            let _e865 = ((_e358 + (((_e226 * _e346) + (_e227 * _e350)) + (_e229 * _e354))) / _e324);
                                            let _e872 = ((_e286 + (((_e225 * _e274) + (_e227 * _e278)) + (_e229 * _e282))) / _e252);
                                            let _e876 = select(-3e38f, _e872, (_e872 > -3e38f));
                                            let _e878 = select(_e876, _e865, (_e865 > _e876));
                                            let _e880 = select(_e878, _e858, (_e858 > _e878));
                                            let _e882 = select(_e880, _e851, (_e851 > _e880));
                                            let _e884 = select(_e882, _e844, (_e844 > _e882));
                                            let _e886 = select(_e884, _e837, (_e837 > _e884));
                                            let _e888 = select(_e886, _e830, (_e830 > _e886));
                                            let _e892 = select(3e38f, _e872, (_e872 < 3e38f));
                                            let _e894 = select(_e892, _e865, (_e865 < _e892));
                                            let _e896 = select(_e894, _e858, (_e858 < _e894));
                                            let _e898 = select(_e896, _e851, (_e851 < _e896));
                                            let _e900 = select(_e898, _e844, (_e844 < _e898));
                                            let _e902 = select(_e900, _e837, (_e837 < _e900));
                                            let _e904 = select(_e902, _e830, (_e830 < _e902));
                                            let _e911 = ((_e702 + (((_e225 * _e690) + (_e228 * _e694)) + (_e230 * _e698))) / _e684);
                                            let _e918 = ((_e630 + (((_e226 * _e618) + (_e227 * _e622)) + (_e230 * _e626))) / _e612);
                                            let _e925 = ((_e558 + (((_e225 * _e546) + (_e227 * _e550)) + (_e230 * _e554))) / _e540);
                                            let _e932 = ((_e486 + (((_e226 * _e474) + (_e228 * _e478)) + (_e229 * _e482))) / _e468);
                                            let _e939 = ((_e414 + (((_e225 * _e402) + (_e228 * _e406)) + (_e229 * _e410))) / _e396);
                                            let _e946 = ((_e342 + (((_e226 * _e330) + (_e227 * _e334)) + (_e229 * _e338))) / _e324);
                                            let _e953 = ((_e270 + (((_e225 * _e258) + (_e227 * _e262)) + (_e229 * _e266))) / _e252);
                                            let _e957 = select(-3e38f, _e953, (_e953 > -3e38f));
                                            let _e959 = select(_e957, _e946, (_e946 > _e957));
                                            let _e961 = select(_e959, _e939, (_e939 > _e959));
                                            let _e963 = select(_e961, _e932, (_e932 > _e961));
                                            let _e965 = select(_e963, _e925, (_e925 > _e963));
                                            let _e967 = select(_e965, _e918, (_e918 > _e965));
                                            let _e969 = select(_e967, _e911, (_e911 > _e967));
                                            let _e973 = select(3e38f, _e953, (_e953 < 3e38f));
                                            let _e975 = select(_e973, _e946, (_e946 < _e973));
                                            let _e977 = select(_e975, _e939, (_e939 < _e975));
                                            let _e979 = select(_e977, _e932, (_e932 < _e977));
                                            let _e981 = select(_e979, _e925, (_e925 < _e979));
                                            let _e983 = select(_e981, _e918, (_e918 < _e981));
                                            let _e985 = select(_e983, _e911, (_e911 < _e983));
                                            let _e989 = uniform_struct_0_4_.f0_.x;
                                            let _e994 = uniform_struct_0_4_.f1_.x;
                                            let _e1000 = uniform_struct_0_4_.f2_.x;
                                            let _e1006 = uniform_struct_0_4_.f3_.x;
                                            let _e1008 = ((_e1006 + (((_e226 * _e989) + (_e228 * _e994)) + (_e230 * _e1000))) / _e756);
                                            let _e1012 = uniform_struct_0_4_.f0_.y;
                                            let _e1017 = uniform_struct_0_4_.f1_.y;
                                            let _e1023 = uniform_struct_0_4_.f2_.y;
                                            let _e1029 = uniform_struct_0_4_.f3_.y;
                                            let _e1031 = ((_e1029 + (((_e226 * _e1012) + (_e228 * _e1017)) + (_e230 * _e1023))) / _e756);
                                            let _e1035 = uniform_struct_0_4_.f0_.z;
                                            let _e1040 = uniform_struct_0_4_.f1_.z;
                                            let _e1046 = uniform_struct_0_4_.f2_.z;
                                            let _e1052 = uniform_struct_0_4_.f3_.z;
                                            let _e1054 = ((_e1052 + (((_e226 * _e1035) + (_e228 * _e1040)) + (_e230 * _e1046))) / _e756);
                                            let _e1056 = select(_e985, _e1008, (_e1008 < _e985));
                                            let _e1058 = select(_e969, _e1008, (_e1008 > _e969));
                                            let _e1060 = select(_e904, _e1031, (_e1031 < _e904));
                                            let _e1062 = select(_e888, _e1031, (_e1031 > _e888));
                                            let _e1064 = select(_e823, _e1054, (_e1054 < _e823));
                                            if select((_e1060 > _e1062), true, select((_e1056 > _e1058), true, (_e1064 < 0f))) {
                                                let _e1080 = atomicAdd((&atomic_storage_0_6_[((_e24 * 5u) + 1u)]), 1u);
                                                storage_0_7_[(_e1080 + (_e24 * _e7))] = _e19;
                                            } else {
                                                let _e1087 = uniform_struct_0_4_.f4_;
                                                let _e1088 = f32(_e1087);
                                                let _e1091 = uniform_struct_0_4_.f5_;
                                                let _e1092 = f32(_e1091);
                                                let _e1102 = (_e1088 + -1f);
                                                let _e1126 = (_e1092 + -1f);
                                                let _e1143 = uniform_struct_0_4_.f6_;
                                                let _e1146 = uniform_struct_0_4_.f4_;
                                                let _e1152 = uniform_struct_0_4_.f5_;
                                                offset_u002e_sroa_u002e_0_u002e_0_1 = 0u;
                                                level_u002e_sroa_u002e_0_u002e_0_1 = 1u;
                                                first_x_u002e_sroa_u002e_0_u002e_0_1 = (u32(clamp((floor((((_e1056 * 0.5f) + 0.5f) * _e1088)) + -1f), 0f, _e1102)) >> 1u);
                                                last_x_u002e_sroa_u002e_0_u002e_0_1 = (u32(clamp((floor((((_e1058 * 0.5f) + 0.5f) * _e1088)) + 1f), 0f, _e1102)) >> 1u);
                                                first_y_u002e_sroa_u002e_0_u002e_0_1 = (u32(clamp((floor(((0.5f - (_e1062 * 0.5f)) * _e1092)) + -1f), 0f, _e1126)) >> 1u);
                                                last_y_u002e_sroa_u002e_0_u002e_0_1 = (u32(clamp((floor(((0.5f - (_e1060 * 0.5f)) * _e1092)) + 1f), 0f, _e1126)) >> 1u);
                                                step_u002e_sroa_u002e_0_u002e_0_1 = 0u;
                                                width_u002e_sroa_u002e_0_u002e_1_1 = (_e1146 - (_e1146 >> 1u));
                                                height_u002e_sroa_u002e_0_u002e_1_1 = (_e1152 - (_e1152 >> 1u));
                                                loop {
                                                    let _e1177 = offset_u002e_sroa_u002e_0_u002e_0_1;
                                                    let _e1179 = level_u002e_sroa_u002e_0_u002e_0_1;
                                                    let _e1181 = first_x_u002e_sroa_u002e_0_u002e_0_1;
                                                    let _e1183 = last_x_u002e_sroa_u002e_0_u002e_0_1;
                                                    let _e1185 = first_y_u002e_sroa_u002e_0_u002e_0_1;
                                                    let _e1187 = last_y_u002e_sroa_u002e_0_u002e_0_1;
                                                    let _e1189 = step_u002e_sroa_u002e_0_u002e_0_1;
                                                    let _e1191 = width_u002e_sroa_u002e_0_u002e_1_1;
                                                    let _e1193 = height_u002e_sroa_u002e_0_u002e_1_1;
                                                    if select(false, (_e1179 < _e1143), (max((_e1187 - _e1185), (_e1183 - _e1181)) > 3u)) {
                                                        height_u002e_sroa_u002e_0_u002e_2_1 = ((_e1193 >> 1u) + (_e1193 & 1u));
                                                        width_u002e_sroa_u002e_0_u002e_2_1 = ((_e1191 >> 1u) + (_e1191 & 1u));
                                                        last_y_u002e_sroa_u002e_0_u002e_1_1 = (_e1187 >> 1u);
                                                        first_y_u002e_sroa_u002e_0_u002e_2_1 = (_e1185 >> 1u);
                                                        last_x_u002e_sroa_u002e_0_u002e_1_1 = (_e1183 >> 1u);
                                                        first_x_u002e_sroa_u002e_0_u002e_1_1 = (_e1181 >> 1u);
                                                        level_u002e_sroa_u002e_0_u002e_1_1 = (_e1179 + 1u);
                                                        offset_u002e_sroa_u002e_0_u002e_1_1 = (_e1177 + (_e1191 * _e1193));
                                                    } else {
                                                        height_u002e_sroa_u002e_0_u002e_2_1 = _e1193;
                                                        width_u002e_sroa_u002e_0_u002e_2_1 = _e1191;
                                                        last_y_u002e_sroa_u002e_0_u002e_1_1 = _e1187;
                                                        first_y_u002e_sroa_u002e_0_u002e_2_1 = _e1185;
                                                        last_x_u002e_sroa_u002e_0_u002e_1_1 = _e1183;
                                                        first_x_u002e_sroa_u002e_0_u002e_1_1 = _e1181;
                                                        level_u002e_sroa_u002e_0_u002e_1_1 = _e1179;
                                                        offset_u002e_sroa_u002e_0_u002e_1_1 = _e1177;
                                                    }
                                                    let _e1241 = height_u002e_sroa_u002e_0_u002e_2_1;
                                                    let _e1243 = width_u002e_sroa_u002e_0_u002e_2_1;
                                                    out_u002e_width_u002e_sroa_u002e_0_u002e_2_1 = _e1243;
                                                    let _e1246 = last_y_u002e_sroa_u002e_0_u002e_1_1;
                                                    out_u002e_last_y_u002e_sroa_u002e_0_u002e_1_1 = _e1246;
                                                    let _e1249 = first_y_u002e_sroa_u002e_0_u002e_2_1;
                                                    out_u002e_first_y_u002e_sroa_u002e_0_u002e_2_1 = _e1249;
                                                    let _e1252 = last_x_u002e_sroa_u002e_0_u002e_1_1;
                                                    out_u002e_last_x_u002e_sroa_u002e_0_u002e_1_1 = _e1252;
                                                    let _e1255 = first_x_u002e_sroa_u002e_0_u002e_1_1;
                                                    out_u002e_first_x_u002e_sroa_u002e_0_u002e_1_1 = _e1255;
                                                    let _e1258 = level_u002e_sroa_u002e_0_u002e_1_1;
                                                    let _e1260 = offset_u002e_sroa_u002e_0_u002e_1_1;
                                                    out_u002e_offset_u002e_sroa_u002e_0_u002e_1_1 = _e1260;
                                                    let _e1263 = (_e1189 + 1u);
                                                    if (_e1263 == 16u) {
                                                        break;
                                                    } else {
                                                        offset_u002e_sroa_u002e_0_u002e_0_1 = _e1260;
                                                        level_u002e_sroa_u002e_0_u002e_0_1 = _e1258;
                                                        first_x_u002e_sroa_u002e_0_u002e_0_1 = _e1255;
                                                        last_x_u002e_sroa_u002e_0_u002e_0_1 = _e1252;
                                                        first_y_u002e_sroa_u002e_0_u002e_0_1 = _e1249;
                                                        last_y_u002e_sroa_u002e_0_u002e_0_1 = _e1246;
                                                        step_u002e_sroa_u002e_0_u002e_0_1 = _e1263;
                                                        width_u002e_sroa_u002e_0_u002e_1_1 = _e1243;
                                                        height_u002e_sroa_u002e_0_u002e_1_1 = _e1241;
                                                        continue;
                                                    }
                                                }
                                                let _e1276 = out_u002e_first_y_u002e_sroa_u002e_0_u002e_2_1;
                                                let _e1278 = out_u002e_last_y_u002e_sroa_u002e_0_u002e_1_1;
                                                let _e1280 = out_u002e_first_x_u002e_sroa_u002e_0_u002e_1_1;
                                                let _e1282 = out_u002e_last_x_u002e_sroa_u002e_0_u002e_1_1;
                                                let _e1284 = out_u002e_width_u002e_sroa_u002e_0_u002e_2_1;
                                                let _e1286 = out_u002e_offset_u002e_sroa_u002e_0_u002e_1_1;
                                                if (_e1276 > _e1278) {
                                                    far_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_1 = 0f;
                                                } else {
                                                    far_u002e_sroa_u002e_0_u002e_0_1 = 0f;
                                                    first_y_u002e_sroa_u002e_0_u002e_1_1 = _e1276;
                                                    loop {
                                                        let _e1297 = far_u002e_sroa_u002e_0_u002e_0_1;
                                                        let _e1299 = first_y_u002e_sroa_u002e_0_u002e_1_1;
                                                        if (_e1280 > _e1282) {
                                                            far_u002e_sroa_u002e_0_u002e_1_u002e_lcssa_1 = _e1297;
                                                        } else {
                                                            far_u002e_sroa_u002e_0_u002e_1_1 = _e1297;
                                                            tx_u002e_sroa_u002e_0_u002e_0_1 = _e1280;
                                                            loop {
                                                                let _e1306 = far_u002e_sroa_u002e_0_u002e_1_1;
                                                                let _e1308 = tx_u002e_sroa_u002e_0_u002e_0_1;
                                                                let _e1309 = (((_e1299 * _e1284) + _e1286) + _e1308);
                                                                if (_e1309 < arrayLength((&storage_0_10_))) {
                                                                    let _e1313 = storage_0_10_[_e1309];
                                                                    depth_u002e_sroa_u002e_0_u002e_0_1 = _e1313;
                                                                } else {
                                                                    depth_u002e_sroa_u002e_0_u002e_0_1 = 3e38f;
                                                                }
                                                                let _e1318 = depth_u002e_sroa_u002e_0_u002e_0_1;
                                                                let _e1320 = select(_e1306, _e1318, (_e1318 > _e1306));
                                                                out_u002e_depth_u002e_sroa_u002e_0_u002e_1_1 = _e1320;
                                                                if (_e1308 == _e1282) {
                                                                    far_u002e_sroa_u002e_0_u002e_1_u002e_lcssa_1 = _e1320;
                                                                    break;
                                                                } else {
                                                                    far_u002e_sroa_u002e_0_u002e_1_1 = _e1320;
                                                                    tx_u002e_sroa_u002e_0_u002e_0_1 = (_e1308 + 1u);
                                                                    continue;
                                                                }
                                                            }
                                                        }
                                                        let _e1333 = far_u002e_sroa_u002e_0_u002e_1_u002e_lcssa_1;
                                                        out_u002e_far_u002e_sroa_u002e_0_u002e_1_u002e_lcssa_1 = _e1333;
                                                        if (_e1299 == _e1278) {
                                                            far_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_1 = _e1333;
                                                            break;
                                                        } else {
                                                            far_u002e_sroa_u002e_0_u002e_0_1 = _e1333;
                                                            first_y_u002e_sroa_u002e_0_u002e_1_1 = (_e1299 + 1u);
                                                            continue;
                                                        }
                                                    }
                                                }
                                                let _e1344 = far_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_1;
                                                if (_e1064 > _e1344) {
                                                    return;
                                                }
                                                let _e1353 = atomicAdd((&atomic_storage_0_6_[((_e24 * 5u) + 1u)]), 1u);
                                                storage_0_7_[(_e1353 + (_e24 * _e7))] = _e19;
                                            }
                                        } else {
                                            let _e1365 = atomicAdd((&atomic_storage_0_6_[((_e24 * 5u) + 1u)]), 1u);
                                            storage_0_7_[(_e1365 + (_e24 * _e7))] = _e19;
                                        }
                                    } else {
                                        let _e1377 = atomicAdd((&atomic_storage_0_6_[((_e24 * 5u) + 1u)]), 1u);
                                        storage_0_7_[(_e1377 + (_e24 * _e7))] = _e19;
                                    }
                                } else {
                                    let _e1389 = atomicAdd((&atomic_storage_0_6_[((_e24 * 5u) + 1u)]), 1u);
                                    storage_0_7_[(_e1389 + (_e24 * _e7))] = _e19;
                                }
                            } else {
                                let _e1401 = atomicAdd((&atomic_storage_0_6_[((_e24 * 5u) + 1u)]), 1u);
                                storage_0_7_[(_e1401 + (_e24 * _e7))] = _e19;
                            }
                        } else {
                            let _e1413 = atomicAdd((&atomic_storage_0_6_[((_e24 * 5u) + 1u)]), 1u);
                            storage_0_7_[(_e1413 + (_e24 * _e7))] = _e19;
                        }
                    } else {
                        let _e1425 = atomicAdd((&atomic_storage_0_6_[((_e24 * 5u) + 1u)]), 1u);
                        storage_0_7_[(_e1425 + (_e24 * _e7))] = _e19;
                    }
                } else {
                    let _e1437 = atomicAdd((&atomic_storage_0_6_[((_e24 * 5u) + 1u)]), 1u);
                    storage_0_7_[(_e1437 + (_e24 * _e7))] = _e19;
                }
            } else {
                let _e1449 = atomicAdd((&atomic_storage_0_6_[((_e24 * 5u) + 1u)]), 1u);
                storage_0_7_[(_e1449 + (_e24 * _e7))] = _e19;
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
fn cs_main_meshlet_pairs(@builtin(global_invocation_id) global_invocation_id_5: vec3<u32>) {
    let _e4 = uniform_struct_0_0_.f12_;
    let _e7 = uniform_struct_0_0_.f13_;
    let _e12 = uniform_struct_0_0_.f6_.x;
    let _e16 = uniform_struct_0_0_.f6_.y;
    let _e20 = uniform_struct_0_0_.f6_.z;
    let _e23 = uniform_struct_0_0_.f17_;
    let _e26 = uniform_struct_0_0_.f18_;
    let _e30 = uniform_struct_0_0_.f23_.x;
    let _e34 = uniform_struct_0_0_.f24_.x;
    let _e38 = uniform_struct_0_0_.f25_.x;
    let _e42 = uniform_struct_0_0_.f26_.x;
    let _e46 = uniform_struct_0_0_.f23_.y;
    let _e50 = uniform_struct_0_0_.f24_.y;
    let _e54 = uniform_struct_0_0_.f25_.y;
    let _e58 = uniform_struct_0_0_.f26_.y;
    let _e62 = uniform_struct_0_0_.f23_.w;
    let _e66 = uniform_struct_0_0_.f24_.w;
    let _e70 = uniform_struct_0_0_.f25_.w;
    let _e74 = uniform_struct_0_0_.f26_.w;
    let _e82 = (f32(_e26) * 0.5f);
    let _e85 = (f32(_e23) * 0.5f);
    let _e88 = uniform_struct_0_15_.f0_;
    let _e91 = uniform_struct_0_15_.f2_;
    let _e94 = uniform_struct_0_15_.f4_;
    let _e97 = uniform_struct_0_15_.f5_;
    let _e102 = (((_e88 << 6u) * global_invocation_id_5.y) + global_invocation_id_5.x);
    let _e106 = storage_0_18_[(_e97 + _e91)];
    if (_e102 < _e106) {
    } else {
        return;
    }
    let _e110 = ((_e102 << 1u) + _e94);
    let _e113 = storage_0_18_[_e110];
    let _e118 = storage_0_18_[(_e110 + 1u)];
    let _e120 = (_e113 * 52u);
    let _e123 = storage_0_1_[_e120];
    let _e128 = storage_0_1_[(_e120 | 1u)];
    let _e133 = storage_0_1_[(_e120 | 2u)];
    let _e138 = storage_0_1_[(_e120 + 4u)];
    let _e143 = storage_0_1_[(_e120 + 5u)];
    let _e148 = storage_0_1_[(_e120 + 6u)];
    let _e153 = storage_0_1_[(_e120 + 8u)];
    let _e158 = storage_0_1_[(_e120 + 9u)];
    let _e163 = storage_0_1_[(_e120 + 10u)];
    let _e168 = storage_0_1_[(_e120 + 12u)];
    let _e173 = storage_0_1_[(_e120 + 13u)];
    let _e178 = storage_0_1_[(_e120 + 14u)];
    let _e180 = (_e118 << 3u);
    let _e183 = storage_0_5_[_e180];
    let _e188 = storage_0_5_[(_e180 | 1u)];
    let _e193 = storage_0_5_[(_e180 | 2u)];
    let _e198 = storage_0_5_[(_e180 | 3u)];
    let _e203 = storage_0_5_[(_e180 | 4u)];
    let _e208 = storage_0_5_[(_e180 | 5u)];
    let _e213 = storage_0_5_[(_e180 | 6u)];
    let _e218 = storage_0_5_[(_e180 | 7u)];
    let _e223 = (((_e123 * _e123) + (_e128 * _e128)) + (_e133 * _e133));
    let _e228 = (((_e138 * _e138) + (_e143 * _e143)) + (_e148 * _e148));
    let _e233 = (((_e153 * _e153) + (_e158 * _e158)) + (_e163 * _e163));
    let _e235 = select(_e223, _e228, (_e228 > _e223));
    let _e237 = select(_e235, _e233, (_e233 > _e235));
    let _e239 = (_e198 * sqrt(_e237));
    let _e240 = (_e123 * _e183);
    let _e241 = (_e138 * _e188);
    let _e242 = (_e153 * _e193);
    let _e245 = (_e168 + ((_e240 + _e241) + _e242));
    let _e253 = (_e128 * _e183);
    let _e254 = (_e143 * _e188);
    let _e255 = (_e158 * _e193);
    let _e258 = (_e173 + ((_e253 + _e254) + _e255));
    let _e266 = (_e133 * _e183);
    let _e267 = (_e148 * _e188);
    let _e268 = (_e163 * _e193);
    let _e271 = (_e178 + ((_e266 + _e267) + _e268));
    let _e286 = ((_e239 + (_e239 * 0.00390625f)) + ((((((abs(_e240) + abs(_e241)) + abs(_e242)) + abs(_e168)) + (((abs(_e253) + abs(_e254)) + abs(_e255)) + abs(_e173))) + (((abs(_e266) + abs(_e267)) + abs(_e268)) + abs(_e178))) * 0.0000009536743f));
    let _e289 = uniform_struct_0_0_.f0_;
    let _e296 = uniform_struct_0_0_.f0_.w;
    let _e301 = ((abs(_e296) * 0.0000009536743f) + (dot(vec4<f32>(_e245, _e258, _e271, 1f), _e289) + _e286));
    let _e304 = uniform_struct_0_0_.f1_;
    let _e311 = uniform_struct_0_0_.f1_.w;
    let _e316 = ((dot(vec4<f32>(_e245, _e258, _e271, 1f), _e304) + _e286) + (abs(_e311) * 0.0000009536743f));
    let _e319 = uniform_struct_0_0_.f2_;
    let _e326 = uniform_struct_0_0_.f2_.w;
    let _e331 = ((_e286 + dot(vec4<f32>(_e245, _e258, _e271, 1f), _e319)) + (abs(_e326) * 0.0000009536743f));
    let _e334 = uniform_struct_0_0_.f3_;
    let _e341 = uniform_struct_0_0_.f3_.w;
    let _e346 = ((_e286 + dot(vec4<f32>(_e245, _e258, _e271, 1f), _e334)) + (abs(_e341) * 0.0000009536743f));
    let _e349 = uniform_struct_0_0_.f4_;
    let _e356 = uniform_struct_0_0_.f4_.w;
    let _e361 = ((_e286 + dot(vec4<f32>(_e245, _e258, _e271, 1f), _e349)) + (abs(_e356) * 0.0000009536743f));
    let _e364 = uniform_struct_0_0_.f5_;
    let _e371 = uniform_struct_0_0_.f5_.w;
    let _e376 = ((_e286 + dot(vec4<f32>(_e245, _e258, _e271, 1f), _e364)) + (abs(_e371) * 0.0000009536743f));
    let _e378 = select(_e301, _e316, (_e316 < _e301));
    let _e380 = select(_e331, _e346, (_e346 < _e331));
    let _e382 = select(_e378, _e380, (_e380 < _e378));
    let _e384 = select(_e361, _e376, (_e376 < _e361));
    if (select(_e382, _e384, (_e384 < _e382)) < 0f) {
        return;
    }
    let _e389 = (_e12 - _e168);
    let _e390 = (_e16 - _e173);
    let _e391 = (_e20 - _e178);
    let _e394 = ((_e143 * _e163) - (_e148 * _e158));
    let _e397 = ((_e148 * _e153) - (_e138 * _e163));
    let _e400 = ((_e138 * _e158) - (_e143 * _e153));
    let _e423 = ((_e133 * _e400) + ((_e123 * _e394) + (_e128 * _e397)));
    let _e428 = select(0f, 1f, (_e423 > 0f));
    let _e433 = (_e428 / select(_e423, 0.000000000000000000000000000000000000011754944f, (_e423 < 0.000000000000000000000000000000000000011754944f)));
    let _e440 = (_e183 - ((((_e394 * _e389) + (_e397 * _e390)) + (_e400 * _e391)) * _e433));
    let _e447 = (_e188 - ((((((_e133 * _e158) - (_e128 * _e163)) * _e389) + (((_e123 * _e163) - (_e133 * _e153)) * _e390)) + (((_e128 * _e153) - (_e123 * _e158)) * _e391)) * _e433));
    let _e454 = (_e193 - ((((((_e128 * _e148) - (_e133 * _e143)) * _e389) + (((_e133 * _e138) - (_e123 * _e148)) * _e390)) + (((_e123 * _e143) - (_e128 * _e138)) * _e391)) * _e433));
    let _e460 = sqrt(((_e454 * _e454) + ((_e440 * _e440) + (_e447 * _e447))));
    let _e472 = ((((_e454 * _e213) + ((_e203 * _e440) + (_e208 * _e447))) - (_e198 + (_e218 * _e460))) - ((_e198 + _e460) * 0.0078125f));
    let _e473 = (_e428 * _e472);
    if ((select(_e473, _e472, (_e472 < _e473)) * f32(_e7)) > 0f) {
        return;
    }
    let _e480 = (_e198 * sqrt(_e237));
    let _e487 = (((abs(_e240) + abs(_e241)) + abs(_e242)) + abs(_e168));
    let _e494 = (((abs(_e253) + abs(_e254)) + abs(_e255)) + abs(_e173));
    let _e501 = (((abs(_e266) + abs(_e267)) + abs(_e268)) + abs(_e178));
    let _e509 = ((_e480 + (_e480 * 0.00390625f)) + (((_e487 + _e494) + _e501) * 0.0000009536743f));
    let _e515 = (_e42 + ((_e38 * _e271) + ((_e30 * _e245) + (_e34 * _e258))));
    let _e524 = (_e509 * 3f);
    let _e526 = (_e487 + _e524);
    let _e529 = (_e494 + _e524);
    let _e533 = (_e501 + _e524);
    let _e543 = (_e58 + ((_e54 * _e271) + ((_e46 * _e245) + (_e50 * _e258))));
    let _e566 = (_e74 + ((_e70 * _e271) + ((_e62 * _e245) + (_e66 * _e258))));
    let _e589 = ((((abs(_e42) + ((abs(_e38) * _e533) + ((abs(_e30) * _e526) + (abs(_e34) * _e529)))) + (abs(_e58) + (((_e526 * abs(_e46)) + (_e529 * abs(_e50))) + (_e533 * abs(_e54))))) + ((abs(_e74) + (((_e526 * abs(_e62)) + (_e529 * abs(_e66))) + (_e533 * abs(_e70)))) * 2f)) * 0.0000009536743f);
    let _e590 = ((sqrt((((_e30 * _e30) + (_e34 * _e34)) + (_e38 * _e38))) * _e509) + _e589);
    let _e591 = ((_e509 * sqrt((((_e46 * _e46) + (_e50 * _e50)) + (_e54 * _e54)))) + _e589);
    let _e592 = ((_e509 * sqrt((((_e62 * _e62) + (_e66 * _e66)) + (_e70 * _e70)))) + _e589);
    let _e593 = (_e566 - _e592);
    let _e594 = (_e566 + _e592);
    let _e595 = (_e515 - _e590);
    let _e596 = (_e515 + _e590);
    let _e606 = (_e85 + (_e85 * (_e595 / select(_e594, _e593, (_e595 < 0f)))));
    let _e608 = (_e85 + (_e85 * (_e596 / select(_e594, _e593, (_e596 > 0f)))));
    let _e615 = (((abs(_e606) + abs(_e608)) * 0.0000009536743f) + 0.0625f);
    let _e624 = (ceil(((_e606 - _e615) + -0.5f)) - floor(((_e615 + _e608) + -0.5f)));
    let _e625 = (_e543 - _e591);
    let _e626 = (_e543 + _e591);
    let _e636 = (_e82 + (_e82 * (_e625 / select(_e594, _e593, (_e625 < 0f)))));
    let _e638 = (_e82 + (_e82 * (_e626 / select(_e594, _e593, (_e626 > 0f)))));
    let _e645 = (((abs(_e636) + abs(_e638)) * 0.0000009536743f) + 0.0625f);
    let _e654 = (ceil(((_e636 - _e645) + -0.5f)) - floor(((_e645 + _e638) + -0.5f)));
    if ((select(1f, 0f, (_e23 == 0u)) * select(0f, select(_e624, _e654, (_e654 > _e624)), (_e593 > 0.000001f))) > 0f) {
        return;
    }
    let _e671 = atomicAdd((&atomic_storage_0_6_[((_e118 * 5u) + 1u)]), 1u);
    storage_0_7_[(_e671 + (_e118 * _e4))] = _e113;
    return;
}

@compute @workgroup_size(64, 1, 1)
fn cs_main_meshlet_pairs_early(@builtin(global_invocation_id) global_invocation_id_6: vec3<u32>) {
    var depth_u002e_sroa_u002e_0_u002e_0_2: f32;
    var far_u002e_sroa_u002e_0_u002e_0_2: f32;
    var far_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_2: f32;
    var far_u002e_sroa_u002e_0_u002e_1_2: f32;
    var far_u002e_sroa_u002e_0_u002e_1_u002e_lcssa_2: f32;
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
    var offset_u002e_sroa_u002e_0_u002e_0_2: u32;
    var offset_u002e_sroa_u002e_0_u002e_1_2: u32;
    var out_u002e_depth_u002e_sroa_u002e_0_u002e_1_2: f32;
    var out_u002e_far_u002e_sroa_u002e_0_u002e_1_u002e_lcssa_2: f32;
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
    let _e103 = uniform_struct_0_15_.f5_;
    let _e108 = (((_e94 << 6u) * global_invocation_id_6.y) + global_invocation_id_6.x);
    let _e112 = storage_0_18_[(_e103 + _e97)];
    if (_e108 < _e112) {
    } else {
        return;
    }
    let _e116 = ((_e108 << 1u) + _e100);
    let _e119 = storage_0_18_[_e116];
    let _e124 = storage_0_18_[(_e116 + 1u)];
    let _e126 = (_e119 * 52u);
    let _e129 = storage_0_1_[_e126];
    let _e134 = storage_0_1_[(_e126 | 1u)];
    let _e139 = storage_0_1_[(_e126 | 2u)];
    let _e144 = storage_0_1_[(_e126 + 4u)];
    let _e149 = storage_0_1_[(_e126 + 5u)];
    let _e154 = storage_0_1_[(_e126 + 6u)];
    let _e159 = storage_0_1_[(_e126 + 8u)];
    let _e164 = storage_0_1_[(_e126 + 9u)];
    let _e169 = storage_0_1_[(_e126 + 10u)];
    let _e174 = storage_0_1_[(_e126 + 12u)];
    let _e179 = storage_0_1_[(_e126 + 13u)];
    let _e184 = storage_0_1_[(_e126 + 14u)];
    let _e186 = (_e124 << 3u);
    let _e189 = storage_0_5_[_e186];
    let _e194 = storage_0_5_[(_e186 | 1u)];
    let _e199 = storage_0_5_[(_e186 | 2u)];
    let _e204 = storage_0_5_[(_e186 | 3u)];
    let _e209 = storage_0_5_[(_e186 | 4u)];
    let _e214 = storage_0_5_[(_e186 | 5u)];
    let _e219 = storage_0_5_[(_e186 | 6u)];
    let _e224 = storage_0_5_[(_e186 | 7u)];
    let _e229 = (((_e129 * _e129) + (_e134 * _e134)) + (_e139 * _e139));
    let _e234 = (((_e144 * _e144) + (_e149 * _e149)) + (_e154 * _e154));
    let _e239 = (((_e159 * _e159) + (_e164 * _e164)) + (_e169 * _e169));
    let _e241 = select(_e229, _e234, (_e234 > _e229));
    let _e243 = select(_e241, _e239, (_e239 > _e241));
    let _e245 = (_e204 * sqrt(_e243));
    let _e246 = (_e129 * _e189);
    let _e247 = (_e144 * _e194);
    let _e248 = (_e159 * _e199);
    let _e251 = (_e174 + ((_e246 + _e247) + _e248));
    let _e259 = (_e134 * _e189);
    let _e260 = (_e149 * _e194);
    let _e261 = (_e164 * _e199);
    let _e264 = (_e179 + ((_e259 + _e260) + _e261));
    let _e272 = (_e139 * _e189);
    let _e273 = (_e154 * _e194);
    let _e274 = (_e169 * _e199);
    let _e277 = (_e184 + ((_e272 + _e273) + _e274));
    let _e292 = ((_e245 + (_e245 * 0.00390625f)) + ((((((abs(_e246) + abs(_e247)) + abs(_e248)) + abs(_e174)) + (((abs(_e259) + abs(_e260)) + abs(_e261)) + abs(_e179))) + (((abs(_e272) + abs(_e273)) + abs(_e274)) + abs(_e184))) * 0.0000009536743f));
    let _e295 = uniform_struct_0_0_.f0_;
    let _e302 = uniform_struct_0_0_.f0_.w;
    let _e307 = ((abs(_e302) * 0.0000009536743f) + (dot(vec4<f32>(_e251, _e264, _e277, 1f), _e295) + _e292));
    let _e310 = uniform_struct_0_0_.f1_;
    let _e317 = uniform_struct_0_0_.f1_.w;
    let _e322 = ((dot(vec4<f32>(_e251, _e264, _e277, 1f), _e310) + _e292) + (abs(_e317) * 0.0000009536743f));
    let _e325 = uniform_struct_0_0_.f2_;
    let _e332 = uniform_struct_0_0_.f2_.w;
    let _e337 = ((_e292 + dot(vec4<f32>(_e251, _e264, _e277, 1f), _e325)) + (abs(_e332) * 0.0000009536743f));
    let _e340 = uniform_struct_0_0_.f3_;
    let _e347 = uniform_struct_0_0_.f3_.w;
    let _e352 = ((_e292 + dot(vec4<f32>(_e251, _e264, _e277, 1f), _e340)) + (abs(_e347) * 0.0000009536743f));
    let _e355 = uniform_struct_0_0_.f4_;
    let _e362 = uniform_struct_0_0_.f4_.w;
    let _e367 = ((_e292 + dot(vec4<f32>(_e251, _e264, _e277, 1f), _e355)) + (abs(_e362) * 0.0000009536743f));
    let _e370 = uniform_struct_0_0_.f5_;
    let _e377 = uniform_struct_0_0_.f5_.w;
    let _e382 = ((_e292 + dot(vec4<f32>(_e251, _e264, _e277, 1f), _e370)) + (abs(_e377) * 0.0000009536743f));
    let _e384 = select(_e307, _e322, (_e322 < _e307));
    let _e386 = select(_e337, _e352, (_e352 < _e337));
    let _e388 = select(_e384, _e386, (_e386 < _e384));
    let _e390 = select(_e367, _e382, (_e382 < _e367));
    if (select(_e388, _e390, (_e390 < _e388)) < 0f) {
        return;
    }
    let _e395 = (_e18 - _e174);
    let _e396 = (_e22 - _e179);
    let _e397 = (_e26 - _e184);
    let _e400 = ((_e149 * _e169) - (_e154 * _e164));
    let _e403 = ((_e154 * _e159) - (_e144 * _e169));
    let _e406 = ((_e144 * _e164) - (_e149 * _e159));
    let _e429 = ((_e139 * _e406) + ((_e129 * _e400) + (_e134 * _e403)));
    let _e434 = select(0f, 1f, (_e429 > 0f));
    let _e439 = (_e434 / select(_e429, 0.000000000000000000000000000000000000011754944f, (_e429 < 0.000000000000000000000000000000000000011754944f)));
    let _e446 = (_e189 - ((((_e400 * _e395) + (_e403 * _e396)) + (_e406 * _e397)) * _e439));
    let _e453 = (_e194 - ((((((_e139 * _e164) - (_e134 * _e169)) * _e395) + (((_e129 * _e169) - (_e139 * _e159)) * _e396)) + (((_e134 * _e159) - (_e129 * _e164)) * _e397)) * _e439));
    let _e460 = (_e199 - ((((((_e134 * _e154) - (_e139 * _e149)) * _e395) + (((_e139 * _e144) - (_e129 * _e154)) * _e396)) + (((_e129 * _e149) - (_e134 * _e144)) * _e397)) * _e439));
    let _e466 = sqrt(((_e460 * _e460) + ((_e446 * _e446) + (_e453 * _e453))));
    let _e478 = ((((_e460 * _e219) + ((_e209 * _e446) + (_e214 * _e453))) - (_e204 + (_e224 * _e466))) - ((_e204 + _e466) * 0.0078125f));
    let _e479 = (_e434 * _e478);
    if ((select(_e479, _e478, (_e478 < _e479)) * f32(_e13)) > 0f) {
        return;
    }
    let _e486 = (_e204 * sqrt(_e243));
    let _e493 = (((abs(_e246) + abs(_e247)) + abs(_e248)) + abs(_e174));
    let _e500 = (((abs(_e259) + abs(_e260)) + abs(_e261)) + abs(_e179));
    let _e507 = (((abs(_e272) + abs(_e273)) + abs(_e274)) + abs(_e184));
    let _e515 = ((_e486 + (_e486 * 0.00390625f)) + (((_e493 + _e500) + _e507) * 0.0000009536743f));
    let _e521 = (_e48 + ((_e44 * _e277) + ((_e36 * _e251) + (_e40 * _e264))));
    let _e530 = (_e515 * 3f);
    let _e532 = (_e493 + _e530);
    let _e535 = (_e500 + _e530);
    let _e539 = (_e507 + _e530);
    let _e549 = (_e64 + ((_e60 * _e277) + ((_e52 * _e251) + (_e56 * _e264))));
    let _e572 = (_e80 + ((_e76 * _e277) + ((_e68 * _e251) + (_e72 * _e264))));
    let _e595 = ((((abs(_e48) + ((abs(_e44) * _e539) + ((abs(_e36) * _e532) + (abs(_e40) * _e535)))) + (abs(_e64) + (((_e532 * abs(_e52)) + (_e535 * abs(_e56))) + (_e539 * abs(_e60))))) + ((abs(_e80) + (((_e532 * abs(_e68)) + (_e535 * abs(_e72))) + (_e539 * abs(_e76)))) * 2f)) * 0.0000009536743f);
    let _e596 = ((sqrt((((_e36 * _e36) + (_e40 * _e40)) + (_e44 * _e44))) * _e515) + _e595);
    let _e597 = ((_e515 * sqrt((((_e52 * _e52) + (_e56 * _e56)) + (_e60 * _e60)))) + _e595);
    let _e598 = ((_e515 * sqrt((((_e68 * _e68) + (_e72 * _e72)) + (_e76 * _e76)))) + _e595);
    let _e599 = (_e572 - _e598);
    let _e600 = (_e572 + _e598);
    let _e601 = (_e521 - _e596);
    let _e602 = (_e521 + _e596);
    let _e612 = (_e91 + (_e91 * (_e601 / select(_e600, _e599, (_e601 < 0f)))));
    let _e614 = (_e91 + (_e91 * (_e602 / select(_e600, _e599, (_e602 > 0f)))));
    let _e621 = (((abs(_e612) + abs(_e614)) * 0.0000009536743f) + 0.0625f);
    let _e630 = (ceil(((_e612 - _e621) + -0.5f)) - floor(((_e621 + _e614) + -0.5f)));
    let _e631 = (_e549 - _e597);
    let _e632 = (_e549 + _e597);
    let _e642 = (_e88 + (_e88 * (_e631 / select(_e600, _e599, (_e631 < 0f)))));
    let _e644 = (_e88 + (_e88 * (_e632 / select(_e600, _e599, (_e632 > 0f)))));
    let _e651 = (((abs(_e642) + abs(_e644)) * 0.0000009536743f) + 0.0625f);
    let _e660 = (ceil(((_e642 - _e651) + -0.5f)) - floor(((_e651 + _e644) + -0.5f)));
    if ((select(1f, 0f, (_e29 == 0u)) * select(0f, select(_e630, _e660, (_e660 > _e630)), (_e599 > 0.000001f))) > 0f) {
        return;
    }
    let _e671 = (_e204 * sqrt(_e243));
    let _e700 = ((_e671 + (_e671 * 0.00390625f)) + ((((((abs(_e246) + abs(_e247)) + abs(_e248)) + abs(_e174)) + (((abs(_e259) + abs(_e260)) + abs(_e261)) + abs(_e179))) + (((abs(_e272) + abs(_e273)) + abs(_e274)) + abs(_e184))) * 0.0000009536743f));
    if !((_e700 >= 0f)) {
        let _e711 = atomicAdd((&atomic_storage_0_6_[((_e124 * 5u) + 1u)]), 1u);
        storage_0_7_[(_e711 + (_e124 * _e10))] = _e119;
    } else {
        let _e718 = uniform_struct_0_4_.f6_;
        if (_e718 == 0u) {
            let _e728 = atomicAdd((&atomic_storage_0_6_[((_e124 * 5u) + 1u)]), 1u);
            storage_0_7_[(_e728 + (_e124 * _e10))] = _e119;
        } else {
            let _e733 = (_e251 - _e700);
            let _e734 = (_e251 + _e700);
            let _e735 = (_e264 - _e700);
            let _e736 = (_e264 + _e700);
            let _e737 = (_e277 - _e700);
            let _e738 = (_e277 + _e700);
            let _e742 = uniform_struct_0_4_.f0_.w;
            let _e747 = uniform_struct_0_4_.f1_.w;
            let _e753 = uniform_struct_0_4_.f2_.w;
            let _e759 = uniform_struct_0_4_.f3_.w;
            let _e760 = (_e759 + (((_e733 * _e742) + (_e735 * _e747)) + (_e737 * _e753)));
            if (_e760 > 0.000001f) {
                let _e766 = uniform_struct_0_4_.f0_.x;
                let _e770 = uniform_struct_0_4_.f1_.x;
                let _e774 = uniform_struct_0_4_.f2_.x;
                let _e778 = uniform_struct_0_4_.f3_.x;
                let _e782 = uniform_struct_0_4_.f0_.y;
                let _e786 = uniform_struct_0_4_.f1_.y;
                let _e790 = uniform_struct_0_4_.f2_.y;
                let _e794 = uniform_struct_0_4_.f3_.y;
                let _e798 = uniform_struct_0_4_.f0_.z;
                let _e802 = uniform_struct_0_4_.f1_.z;
                let _e806 = uniform_struct_0_4_.f2_.z;
                let _e810 = uniform_struct_0_4_.f3_.z;
                let _e814 = uniform_struct_0_4_.f0_.w;
                let _e819 = uniform_struct_0_4_.f1_.w;
                let _e825 = uniform_struct_0_4_.f2_.w;
                let _e831 = uniform_struct_0_4_.f3_.w;
                let _e832 = (_e831 + (((_e734 * _e814) + (_e735 * _e819)) + (_e737 * _e825)));
                if (_e832 > 0.000001f) {
                    let _e838 = uniform_struct_0_4_.f0_.x;
                    let _e842 = uniform_struct_0_4_.f1_.x;
                    let _e846 = uniform_struct_0_4_.f2_.x;
                    let _e850 = uniform_struct_0_4_.f3_.x;
                    let _e854 = uniform_struct_0_4_.f0_.y;
                    let _e858 = uniform_struct_0_4_.f1_.y;
                    let _e862 = uniform_struct_0_4_.f2_.y;
                    let _e866 = uniform_struct_0_4_.f3_.y;
                    let _e870 = uniform_struct_0_4_.f0_.z;
                    let _e874 = uniform_struct_0_4_.f1_.z;
                    let _e878 = uniform_struct_0_4_.f2_.z;
                    let _e882 = uniform_struct_0_4_.f3_.z;
                    let _e886 = uniform_struct_0_4_.f0_.w;
                    let _e891 = uniform_struct_0_4_.f1_.w;
                    let _e897 = uniform_struct_0_4_.f2_.w;
                    let _e903 = uniform_struct_0_4_.f3_.w;
                    let _e904 = (_e903 + (((_e733 * _e886) + (_e736 * _e891)) + (_e737 * _e897)));
                    if (_e904 > 0.000001f) {
                        let _e910 = uniform_struct_0_4_.f0_.x;
                        let _e914 = uniform_struct_0_4_.f1_.x;
                        let _e918 = uniform_struct_0_4_.f2_.x;
                        let _e922 = uniform_struct_0_4_.f3_.x;
                        let _e926 = uniform_struct_0_4_.f0_.y;
                        let _e930 = uniform_struct_0_4_.f1_.y;
                        let _e934 = uniform_struct_0_4_.f2_.y;
                        let _e938 = uniform_struct_0_4_.f3_.y;
                        let _e942 = uniform_struct_0_4_.f0_.z;
                        let _e946 = uniform_struct_0_4_.f1_.z;
                        let _e950 = uniform_struct_0_4_.f2_.z;
                        let _e954 = uniform_struct_0_4_.f3_.z;
                        let _e958 = uniform_struct_0_4_.f0_.w;
                        let _e963 = uniform_struct_0_4_.f1_.w;
                        let _e969 = uniform_struct_0_4_.f2_.w;
                        let _e975 = uniform_struct_0_4_.f3_.w;
                        let _e976 = (_e975 + (((_e734 * _e958) + (_e736 * _e963)) + (_e737 * _e969)));
                        if (_e976 > 0.000001f) {
                            let _e982 = uniform_struct_0_4_.f0_.x;
                            let _e986 = uniform_struct_0_4_.f1_.x;
                            let _e990 = uniform_struct_0_4_.f2_.x;
                            let _e994 = uniform_struct_0_4_.f3_.x;
                            let _e998 = uniform_struct_0_4_.f0_.y;
                            let _e1002 = uniform_struct_0_4_.f1_.y;
                            let _e1006 = uniform_struct_0_4_.f2_.y;
                            let _e1010 = uniform_struct_0_4_.f3_.y;
                            let _e1014 = uniform_struct_0_4_.f0_.z;
                            let _e1018 = uniform_struct_0_4_.f1_.z;
                            let _e1022 = uniform_struct_0_4_.f2_.z;
                            let _e1026 = uniform_struct_0_4_.f3_.z;
                            let _e1030 = uniform_struct_0_4_.f0_.w;
                            let _e1035 = uniform_struct_0_4_.f1_.w;
                            let _e1041 = uniform_struct_0_4_.f2_.w;
                            let _e1047 = uniform_struct_0_4_.f3_.w;
                            let _e1048 = (_e1047 + (((_e733 * _e1030) + (_e735 * _e1035)) + (_e738 * _e1041)));
                            if (_e1048 > 0.000001f) {
                                let _e1054 = uniform_struct_0_4_.f0_.x;
                                let _e1058 = uniform_struct_0_4_.f1_.x;
                                let _e1062 = uniform_struct_0_4_.f2_.x;
                                let _e1066 = uniform_struct_0_4_.f3_.x;
                                let _e1070 = uniform_struct_0_4_.f0_.y;
                                let _e1074 = uniform_struct_0_4_.f1_.y;
                                let _e1078 = uniform_struct_0_4_.f2_.y;
                                let _e1082 = uniform_struct_0_4_.f3_.y;
                                let _e1086 = uniform_struct_0_4_.f0_.z;
                                let _e1090 = uniform_struct_0_4_.f1_.z;
                                let _e1094 = uniform_struct_0_4_.f2_.z;
                                let _e1098 = uniform_struct_0_4_.f3_.z;
                                let _e1102 = uniform_struct_0_4_.f0_.w;
                                let _e1107 = uniform_struct_0_4_.f1_.w;
                                let _e1113 = uniform_struct_0_4_.f2_.w;
                                let _e1119 = uniform_struct_0_4_.f3_.w;
                                let _e1120 = (_e1119 + (((_e734 * _e1102) + (_e735 * _e1107)) + (_e738 * _e1113)));
                                if (_e1120 > 0.000001f) {
                                    let _e1126 = uniform_struct_0_4_.f0_.x;
                                    let _e1130 = uniform_struct_0_4_.f1_.x;
                                    let _e1134 = uniform_struct_0_4_.f2_.x;
                                    let _e1138 = uniform_struct_0_4_.f3_.x;
                                    let _e1142 = uniform_struct_0_4_.f0_.y;
                                    let _e1146 = uniform_struct_0_4_.f1_.y;
                                    let _e1150 = uniform_struct_0_4_.f2_.y;
                                    let _e1154 = uniform_struct_0_4_.f3_.y;
                                    let _e1158 = uniform_struct_0_4_.f0_.z;
                                    let _e1162 = uniform_struct_0_4_.f1_.z;
                                    let _e1166 = uniform_struct_0_4_.f2_.z;
                                    let _e1170 = uniform_struct_0_4_.f3_.z;
                                    let _e1174 = uniform_struct_0_4_.f0_.w;
                                    let _e1179 = uniform_struct_0_4_.f1_.w;
                                    let _e1185 = uniform_struct_0_4_.f2_.w;
                                    let _e1191 = uniform_struct_0_4_.f3_.w;
                                    let _e1192 = (_e1191 + (((_e733 * _e1174) + (_e736 * _e1179)) + (_e738 * _e1185)));
                                    if (_e1192 > 0.000001f) {
                                        let _e1198 = uniform_struct_0_4_.f0_.x;
                                        let _e1202 = uniform_struct_0_4_.f1_.x;
                                        let _e1206 = uniform_struct_0_4_.f2_.x;
                                        let _e1210 = uniform_struct_0_4_.f3_.x;
                                        let _e1214 = uniform_struct_0_4_.f0_.y;
                                        let _e1218 = uniform_struct_0_4_.f1_.y;
                                        let _e1222 = uniform_struct_0_4_.f2_.y;
                                        let _e1226 = uniform_struct_0_4_.f3_.y;
                                        let _e1230 = uniform_struct_0_4_.f0_.z;
                                        let _e1234 = uniform_struct_0_4_.f1_.z;
                                        let _e1238 = uniform_struct_0_4_.f2_.z;
                                        let _e1242 = uniform_struct_0_4_.f3_.z;
                                        let _e1246 = uniform_struct_0_4_.f0_.w;
                                        let _e1251 = uniform_struct_0_4_.f1_.w;
                                        let _e1257 = uniform_struct_0_4_.f2_.w;
                                        let _e1263 = uniform_struct_0_4_.f3_.w;
                                        let _e1264 = (_e1263 + (((_e734 * _e1246) + (_e736 * _e1251)) + (_e738 * _e1257)));
                                        if (_e1264 > 0.000001f) {
                                            let _e1273 = ((_e1242 + (((_e733 * _e1230) + (_e736 * _e1234)) + (_e738 * _e1238))) / _e1192);
                                            let _e1280 = ((_e1170 + (((_e734 * _e1158) + (_e735 * _e1162)) + (_e738 * _e1166))) / _e1120);
                                            let _e1287 = ((_e1098 + (((_e733 * _e1086) + (_e735 * _e1090)) + (_e738 * _e1094))) / _e1048);
                                            let _e1294 = ((_e1026 + (((_e734 * _e1014) + (_e736 * _e1018)) + (_e737 * _e1022))) / _e976);
                                            let _e1301 = ((_e954 + (((_e733 * _e942) + (_e736 * _e946)) + (_e737 * _e950))) / _e904);
                                            let _e1308 = ((_e882 + (((_e734 * _e870) + (_e735 * _e874)) + (_e737 * _e878))) / _e832);
                                            let _e1315 = ((_e810 + (((_e733 * _e798) + (_e735 * _e802)) + (_e737 * _e806))) / _e760);
                                            let _e1319 = select(3e38f, _e1315, (_e1315 < 3e38f));
                                            let _e1321 = select(_e1319, _e1308, (_e1308 < _e1319));
                                            let _e1323 = select(_e1321, _e1301, (_e1301 < _e1321));
                                            let _e1325 = select(_e1323, _e1294, (_e1294 < _e1323));
                                            let _e1327 = select(_e1325, _e1287, (_e1287 < _e1325));
                                            let _e1329 = select(_e1327, _e1280, (_e1280 < _e1327));
                                            let _e1331 = select(_e1329, _e1273, (_e1273 < _e1329));
                                            let _e1338 = ((_e1226 + (((_e733 * _e1214) + (_e736 * _e1218)) + (_e738 * _e1222))) / _e1192);
                                            let _e1345 = ((_e1154 + (((_e734 * _e1142) + (_e735 * _e1146)) + (_e738 * _e1150))) / _e1120);
                                            let _e1352 = ((_e1082 + (((_e733 * _e1070) + (_e735 * _e1074)) + (_e738 * _e1078))) / _e1048);
                                            let _e1359 = ((_e1010 + (((_e734 * _e998) + (_e736 * _e1002)) + (_e737 * _e1006))) / _e976);
                                            let _e1366 = ((_e938 + (((_e733 * _e926) + (_e736 * _e930)) + (_e737 * _e934))) / _e904);
                                            let _e1373 = ((_e866 + (((_e734 * _e854) + (_e735 * _e858)) + (_e737 * _e862))) / _e832);
                                            let _e1380 = ((_e794 + (((_e733 * _e782) + (_e735 * _e786)) + (_e737 * _e790))) / _e760);
                                            let _e1384 = select(-3e38f, _e1380, (_e1380 > -3e38f));
                                            let _e1386 = select(_e1384, _e1373, (_e1373 > _e1384));
                                            let _e1388 = select(_e1386, _e1366, (_e1366 > _e1386));
                                            let _e1390 = select(_e1388, _e1359, (_e1359 > _e1388));
                                            let _e1392 = select(_e1390, _e1352, (_e1352 > _e1390));
                                            let _e1394 = select(_e1392, _e1345, (_e1345 > _e1392));
                                            let _e1396 = select(_e1394, _e1338, (_e1338 > _e1394));
                                            let _e1400 = select(3e38f, _e1380, (_e1380 < 3e38f));
                                            let _e1402 = select(_e1400, _e1373, (_e1373 < _e1400));
                                            let _e1404 = select(_e1402, _e1366, (_e1366 < _e1402));
                                            let _e1406 = select(_e1404, _e1359, (_e1359 < _e1404));
                                            let _e1408 = select(_e1406, _e1352, (_e1352 < _e1406));
                                            let _e1410 = select(_e1408, _e1345, (_e1345 < _e1408));
                                            let _e1412 = select(_e1410, _e1338, (_e1338 < _e1410));
                                            let _e1419 = ((_e1210 + (((_e733 * _e1198) + (_e736 * _e1202)) + (_e738 * _e1206))) / _e1192);
                                            let _e1426 = ((_e1138 + (((_e734 * _e1126) + (_e735 * _e1130)) + (_e738 * _e1134))) / _e1120);
                                            let _e1433 = ((_e1066 + (((_e733 * _e1054) + (_e735 * _e1058)) + (_e738 * _e1062))) / _e1048);
                                            let _e1440 = ((_e994 + (((_e734 * _e982) + (_e736 * _e986)) + (_e737 * _e990))) / _e976);
                                            let _e1447 = ((_e922 + (((_e733 * _e910) + (_e736 * _e914)) + (_e737 * _e918))) / _e904);
                                            let _e1454 = ((_e850 + (((_e734 * _e838) + (_e735 * _e842)) + (_e737 * _e846))) / _e832);
                                            let _e1461 = ((_e778 + (((_e733 * _e766) + (_e735 * _e770)) + (_e737 * _e774))) / _e760);
                                            let _e1465 = select(-3e38f, _e1461, (_e1461 > -3e38f));
                                            let _e1467 = select(_e1465, _e1454, (_e1454 > _e1465));
                                            let _e1469 = select(_e1467, _e1447, (_e1447 > _e1467));
                                            let _e1471 = select(_e1469, _e1440, (_e1440 > _e1469));
                                            let _e1473 = select(_e1471, _e1433, (_e1433 > _e1471));
                                            let _e1475 = select(_e1473, _e1426, (_e1426 > _e1473));
                                            let _e1477 = select(_e1475, _e1419, (_e1419 > _e1475));
                                            let _e1481 = select(3e38f, _e1461, (_e1461 < 3e38f));
                                            let _e1483 = select(_e1481, _e1454, (_e1454 < _e1481));
                                            let _e1485 = select(_e1483, _e1447, (_e1447 < _e1483));
                                            let _e1487 = select(_e1485, _e1440, (_e1440 < _e1485));
                                            let _e1489 = select(_e1487, _e1433, (_e1433 < _e1487));
                                            let _e1491 = select(_e1489, _e1426, (_e1426 < _e1489));
                                            let _e1493 = select(_e1491, _e1419, (_e1419 < _e1491));
                                            let _e1497 = uniform_struct_0_4_.f0_.x;
                                            let _e1502 = uniform_struct_0_4_.f1_.x;
                                            let _e1508 = uniform_struct_0_4_.f2_.x;
                                            let _e1514 = uniform_struct_0_4_.f3_.x;
                                            let _e1516 = ((_e1514 + (((_e734 * _e1497) + (_e736 * _e1502)) + (_e738 * _e1508))) / _e1264);
                                            let _e1520 = uniform_struct_0_4_.f0_.y;
                                            let _e1525 = uniform_struct_0_4_.f1_.y;
                                            let _e1531 = uniform_struct_0_4_.f2_.y;
                                            let _e1537 = uniform_struct_0_4_.f3_.y;
                                            let _e1539 = ((_e1537 + (((_e734 * _e1520) + (_e736 * _e1525)) + (_e738 * _e1531))) / _e1264);
                                            let _e1543 = uniform_struct_0_4_.f0_.z;
                                            let _e1548 = uniform_struct_0_4_.f1_.z;
                                            let _e1554 = uniform_struct_0_4_.f2_.z;
                                            let _e1560 = uniform_struct_0_4_.f3_.z;
                                            let _e1562 = ((_e1560 + (((_e734 * _e1543) + (_e736 * _e1548)) + (_e738 * _e1554))) / _e1264);
                                            let _e1564 = select(_e1493, _e1516, (_e1516 < _e1493));
                                            let _e1566 = select(_e1477, _e1516, (_e1516 > _e1477));
                                            let _e1568 = select(_e1412, _e1539, (_e1539 < _e1412));
                                            let _e1570 = select(_e1396, _e1539, (_e1539 > _e1396));
                                            let _e1572 = select(_e1331, _e1562, (_e1562 < _e1331));
                                            if select((_e1568 > _e1570), true, select((_e1564 > _e1566), true, (_e1572 < 0f))) {
                                                let _e1588 = atomicAdd((&atomic_storage_0_6_[((_e124 * 5u) + 1u)]), 1u);
                                                storage_0_7_[(_e1588 + (_e124 * _e10))] = _e119;
                                            } else {
                                                let _e1595 = uniform_struct_0_4_.f4_;
                                                let _e1596 = f32(_e1595);
                                                let _e1599 = uniform_struct_0_4_.f5_;
                                                let _e1600 = f32(_e1599);
                                                let _e1610 = (_e1596 + -1f);
                                                let _e1634 = (_e1600 + -1f);
                                                let _e1651 = uniform_struct_0_4_.f6_;
                                                let _e1654 = uniform_struct_0_4_.f4_;
                                                let _e1660 = uniform_struct_0_4_.f5_;
                                                offset_u002e_sroa_u002e_0_u002e_0_2 = 0u;
                                                level_u002e_sroa_u002e_0_u002e_0_2 = 1u;
                                                first_x_u002e_sroa_u002e_0_u002e_0_2 = (u32(clamp((floor((((_e1564 * 0.5f) + 0.5f) * _e1596)) + -1f), 0f, _e1610)) >> 1u);
                                                last_x_u002e_sroa_u002e_0_u002e_0_2 = (u32(clamp((floor((((_e1566 * 0.5f) + 0.5f) * _e1596)) + 1f), 0f, _e1610)) >> 1u);
                                                first_y_u002e_sroa_u002e_0_u002e_0_2 = (u32(clamp((floor(((0.5f - (_e1570 * 0.5f)) * _e1600)) + -1f), 0f, _e1634)) >> 1u);
                                                last_y_u002e_sroa_u002e_0_u002e_0_2 = (u32(clamp((floor(((0.5f - (_e1568 * 0.5f)) * _e1600)) + 1f), 0f, _e1634)) >> 1u);
                                                step_u002e_sroa_u002e_0_u002e_0_2 = 0u;
                                                width_u002e_sroa_u002e_0_u002e_1_2 = (_e1654 - (_e1654 >> 1u));
                                                height_u002e_sroa_u002e_0_u002e_1_2 = (_e1660 - (_e1660 >> 1u));
                                                loop {
                                                    let _e1685 = offset_u002e_sroa_u002e_0_u002e_0_2;
                                                    let _e1687 = level_u002e_sroa_u002e_0_u002e_0_2;
                                                    let _e1689 = first_x_u002e_sroa_u002e_0_u002e_0_2;
                                                    let _e1691 = last_x_u002e_sroa_u002e_0_u002e_0_2;
                                                    let _e1693 = first_y_u002e_sroa_u002e_0_u002e_0_2;
                                                    let _e1695 = last_y_u002e_sroa_u002e_0_u002e_0_2;
                                                    let _e1697 = step_u002e_sroa_u002e_0_u002e_0_2;
                                                    let _e1699 = width_u002e_sroa_u002e_0_u002e_1_2;
                                                    let _e1701 = height_u002e_sroa_u002e_0_u002e_1_2;
                                                    if select(false, (_e1687 < _e1651), (max((_e1695 - _e1693), (_e1691 - _e1689)) > 3u)) {
                                                        height_u002e_sroa_u002e_0_u002e_2_2 = ((_e1701 >> 1u) + (_e1701 & 1u));
                                                        width_u002e_sroa_u002e_0_u002e_2_2 = ((_e1699 >> 1u) + (_e1699 & 1u));
                                                        last_y_u002e_sroa_u002e_0_u002e_1_2 = (_e1695 >> 1u);
                                                        first_y_u002e_sroa_u002e_0_u002e_2_2 = (_e1693 >> 1u);
                                                        last_x_u002e_sroa_u002e_0_u002e_1_2 = (_e1691 >> 1u);
                                                        first_x_u002e_sroa_u002e_0_u002e_1_2 = (_e1689 >> 1u);
                                                        level_u002e_sroa_u002e_0_u002e_1_2 = (_e1687 + 1u);
                                                        offset_u002e_sroa_u002e_0_u002e_1_2 = (_e1685 + (_e1699 * _e1701));
                                                    } else {
                                                        height_u002e_sroa_u002e_0_u002e_2_2 = _e1701;
                                                        width_u002e_sroa_u002e_0_u002e_2_2 = _e1699;
                                                        last_y_u002e_sroa_u002e_0_u002e_1_2 = _e1695;
                                                        first_y_u002e_sroa_u002e_0_u002e_2_2 = _e1693;
                                                        last_x_u002e_sroa_u002e_0_u002e_1_2 = _e1691;
                                                        first_x_u002e_sroa_u002e_0_u002e_1_2 = _e1689;
                                                        level_u002e_sroa_u002e_0_u002e_1_2 = _e1687;
                                                        offset_u002e_sroa_u002e_0_u002e_1_2 = _e1685;
                                                    }
                                                    let _e1749 = height_u002e_sroa_u002e_0_u002e_2_2;
                                                    let _e1751 = width_u002e_sroa_u002e_0_u002e_2_2;
                                                    out_u002e_width_u002e_sroa_u002e_0_u002e_2_2 = _e1751;
                                                    let _e1754 = last_y_u002e_sroa_u002e_0_u002e_1_2;
                                                    out_u002e_last_y_u002e_sroa_u002e_0_u002e_1_2 = _e1754;
                                                    let _e1757 = first_y_u002e_sroa_u002e_0_u002e_2_2;
                                                    out_u002e_first_y_u002e_sroa_u002e_0_u002e_2_2 = _e1757;
                                                    let _e1760 = last_x_u002e_sroa_u002e_0_u002e_1_2;
                                                    out_u002e_last_x_u002e_sroa_u002e_0_u002e_1_2 = _e1760;
                                                    let _e1763 = first_x_u002e_sroa_u002e_0_u002e_1_2;
                                                    out_u002e_first_x_u002e_sroa_u002e_0_u002e_1_2 = _e1763;
                                                    let _e1766 = level_u002e_sroa_u002e_0_u002e_1_2;
                                                    let _e1768 = offset_u002e_sroa_u002e_0_u002e_1_2;
                                                    out_u002e_offset_u002e_sroa_u002e_0_u002e_1_2 = _e1768;
                                                    let _e1771 = (_e1697 + 1u);
                                                    if (_e1771 == 16u) {
                                                        break;
                                                    } else {
                                                        offset_u002e_sroa_u002e_0_u002e_0_2 = _e1768;
                                                        level_u002e_sroa_u002e_0_u002e_0_2 = _e1766;
                                                        first_x_u002e_sroa_u002e_0_u002e_0_2 = _e1763;
                                                        last_x_u002e_sroa_u002e_0_u002e_0_2 = _e1760;
                                                        first_y_u002e_sroa_u002e_0_u002e_0_2 = _e1757;
                                                        last_y_u002e_sroa_u002e_0_u002e_0_2 = _e1754;
                                                        step_u002e_sroa_u002e_0_u002e_0_2 = _e1771;
                                                        width_u002e_sroa_u002e_0_u002e_1_2 = _e1751;
                                                        height_u002e_sroa_u002e_0_u002e_1_2 = _e1749;
                                                        continue;
                                                    }
                                                }
                                                let _e1784 = out_u002e_first_y_u002e_sroa_u002e_0_u002e_2_2;
                                                let _e1786 = out_u002e_last_y_u002e_sroa_u002e_0_u002e_1_2;
                                                let _e1788 = out_u002e_first_x_u002e_sroa_u002e_0_u002e_1_2;
                                                let _e1790 = out_u002e_last_x_u002e_sroa_u002e_0_u002e_1_2;
                                                let _e1792 = out_u002e_width_u002e_sroa_u002e_0_u002e_2_2;
                                                let _e1794 = out_u002e_offset_u002e_sroa_u002e_0_u002e_1_2;
                                                if (_e1784 > _e1786) {
                                                    far_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_2 = 0f;
                                                } else {
                                                    far_u002e_sroa_u002e_0_u002e_0_2 = 0f;
                                                    first_y_u002e_sroa_u002e_0_u002e_1_2 = _e1784;
                                                    loop {
                                                        let _e1805 = far_u002e_sroa_u002e_0_u002e_0_2;
                                                        let _e1807 = first_y_u002e_sroa_u002e_0_u002e_1_2;
                                                        if (_e1788 > _e1790) {
                                                            far_u002e_sroa_u002e_0_u002e_1_u002e_lcssa_2 = _e1805;
                                                        } else {
                                                            far_u002e_sroa_u002e_0_u002e_1_2 = _e1805;
                                                            tx_u002e_sroa_u002e_0_u002e_0_2 = _e1788;
                                                            loop {
                                                                let _e1814 = far_u002e_sroa_u002e_0_u002e_1_2;
                                                                let _e1816 = tx_u002e_sroa_u002e_0_u002e_0_2;
                                                                let _e1817 = (((_e1807 * _e1792) + _e1794) + _e1816);
                                                                if (_e1817 < arrayLength((&storage_0_10_))) {
                                                                    let _e1821 = storage_0_10_[_e1817];
                                                                    depth_u002e_sroa_u002e_0_u002e_0_2 = _e1821;
                                                                } else {
                                                                    depth_u002e_sroa_u002e_0_u002e_0_2 = 3e38f;
                                                                }
                                                                let _e1826 = depth_u002e_sroa_u002e_0_u002e_0_2;
                                                                let _e1828 = select(_e1814, _e1826, (_e1826 > _e1814));
                                                                out_u002e_depth_u002e_sroa_u002e_0_u002e_1_2 = _e1828;
                                                                if (_e1816 == _e1790) {
                                                                    far_u002e_sroa_u002e_0_u002e_1_u002e_lcssa_2 = _e1828;
                                                                    break;
                                                                } else {
                                                                    far_u002e_sroa_u002e_0_u002e_1_2 = _e1828;
                                                                    tx_u002e_sroa_u002e_0_u002e_0_2 = (_e1816 + 1u);
                                                                    continue;
                                                                }
                                                            }
                                                        }
                                                        let _e1841 = far_u002e_sroa_u002e_0_u002e_1_u002e_lcssa_2;
                                                        out_u002e_far_u002e_sroa_u002e_0_u002e_1_u002e_lcssa_2 = _e1841;
                                                        if (_e1807 == _e1786) {
                                                            far_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_2 = _e1841;
                                                            break;
                                                        } else {
                                                            far_u002e_sroa_u002e_0_u002e_0_2 = _e1841;
                                                            first_y_u002e_sroa_u002e_0_u002e_1_2 = (_e1807 + 1u);
                                                            continue;
                                                        }
                                                    }
                                                }
                                                let _e1852 = far_u002e_sroa_u002e_0_u002e_0_u002e_lcssa_2;
                                                if (_e1572 > _e1852) {
                                                    let _e1857 = atomicAdd((&atomic_storage_0_6_[_e7]), 1u);
                                                    if (_e1857 < _e4) {
                                                        let _e1860 = (_e1857 << 1u);
                                                        storage_0_9_[_e1860] = _e119;
                                                        storage_0_9_[(_e1860 | 1u)] = _e124;
                                                    } else {
                                                        let _e1874 = atomicAdd((&atomic_storage_0_6_[((_e124 * 5u) + 1u)]), 1u);
                                                        storage_0_7_[(_e1874 + (_e124 * _e10))] = _e119;
                                                    }
                                                } else {
                                                    let _e1886 = atomicAdd((&atomic_storage_0_6_[((_e124 * 5u) + 1u)]), 1u);
                                                    storage_0_7_[(_e1886 + (_e124 * _e10))] = _e119;
                                                }
                                            }
                                        } else {
                                            let _e1898 = atomicAdd((&atomic_storage_0_6_[((_e124 * 5u) + 1u)]), 1u);
                                            storage_0_7_[(_e1898 + (_e124 * _e10))] = _e119;
                                        }
                                    } else {
                                        let _e1910 = atomicAdd((&atomic_storage_0_6_[((_e124 * 5u) + 1u)]), 1u);
                                        storage_0_7_[(_e1910 + (_e124 * _e10))] = _e119;
                                    }
                                } else {
                                    let _e1922 = atomicAdd((&atomic_storage_0_6_[((_e124 * 5u) + 1u)]), 1u);
                                    storage_0_7_[(_e1922 + (_e124 * _e10))] = _e119;
                                }
                            } else {
                                let _e1934 = atomicAdd((&atomic_storage_0_6_[((_e124 * 5u) + 1u)]), 1u);
                                storage_0_7_[(_e1934 + (_e124 * _e10))] = _e119;
                            }
                        } else {
                            let _e1946 = atomicAdd((&atomic_storage_0_6_[((_e124 * 5u) + 1u)]), 1u);
                            storage_0_7_[(_e1946 + (_e124 * _e10))] = _e119;
                        }
                    } else {
                        let _e1958 = atomicAdd((&atomic_storage_0_6_[((_e124 * 5u) + 1u)]), 1u);
                        storage_0_7_[(_e1958 + (_e124 * _e10))] = _e119;
                    }
                } else {
                    let _e1970 = atomicAdd((&atomic_storage_0_6_[((_e124 * 5u) + 1u)]), 1u);
                    storage_0_7_[(_e1970 + (_e124 * _e10))] = _e119;
                }
            } else {
                let _e1982 = atomicAdd((&atomic_storage_0_6_[((_e124 * 5u) + 1u)]), 1u);
                storage_0_7_[(_e1982 + (_e124 * _e10))] = _e119;
            }
        }
    }
    return;
}

@compute @workgroup_size(64, 1, 1)
fn cs_main_meshlet_pairs_stream(@builtin(global_invocation_id) global_invocation_id_7: vec3<u32>) {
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
    let _e103 = uniform_struct_0_15_.f5_;
    let _e108 = (((_e94 << 6u) * global_invocation_id_7.y) + global_invocation_id_7.x);
    let _e112 = storage_0_18_[(_e103 + _e97)];
    if (_e108 < _e112) {
    } else {
        return;
    }
    let _e116 = ((_e108 << 1u) + _e100);
    let _e119 = storage_0_18_[_e116];
    let _e124 = storage_0_18_[(_e116 + 1u)];
    let _e126 = (_e119 * 52u);
    let _e129 = storage_0_1_[_e126];
    let _e134 = storage_0_1_[(_e126 | 1u)];
    let _e139 = storage_0_1_[(_e126 | 2u)];
    let _e144 = storage_0_1_[(_e126 + 4u)];
    let _e149 = storage_0_1_[(_e126 + 5u)];
    let _e154 = storage_0_1_[(_e126 + 6u)];
    let _e159 = storage_0_1_[(_e126 + 8u)];
    let _e164 = storage_0_1_[(_e126 + 9u)];
    let _e169 = storage_0_1_[(_e126 + 10u)];
    let _e174 = storage_0_1_[(_e126 + 12u)];
    let _e179 = storage_0_1_[(_e126 + 13u)];
    let _e184 = storage_0_1_[(_e126 + 14u)];
    let _e186 = (_e124 << 3u);
    let _e189 = storage_0_5_[_e186];
    let _e194 = storage_0_5_[(_e186 | 1u)];
    let _e199 = storage_0_5_[(_e186 | 2u)];
    let _e204 = storage_0_5_[(_e186 | 3u)];
    let _e209 = storage_0_5_[(_e186 | 4u)];
    let _e214 = storage_0_5_[(_e186 | 5u)];
    let _e219 = storage_0_5_[(_e186 | 6u)];
    let _e224 = storage_0_5_[(_e186 | 7u)];
    let _e229 = (((_e129 * _e129) + (_e134 * _e134)) + (_e139 * _e139));
    let _e234 = (((_e144 * _e144) + (_e149 * _e149)) + (_e154 * _e154));
    let _e239 = (((_e159 * _e159) + (_e164 * _e164)) + (_e169 * _e169));
    let _e241 = select(_e229, _e234, (_e234 > _e229));
    let _e243 = select(_e241, _e239, (_e239 > _e241));
    let _e245 = (_e204 * sqrt(_e243));
    let _e246 = (_e129 * _e189);
    let _e247 = (_e144 * _e194);
    let _e248 = (_e159 * _e199);
    let _e251 = (_e174 + ((_e246 + _e247) + _e248));
    let _e259 = (_e134 * _e189);
    let _e260 = (_e149 * _e194);
    let _e261 = (_e164 * _e199);
    let _e264 = (_e179 + ((_e259 + _e260) + _e261));
    let _e272 = (_e139 * _e189);
    let _e273 = (_e154 * _e194);
    let _e274 = (_e169 * _e199);
    let _e277 = (_e184 + ((_e272 + _e273) + _e274));
    let _e292 = ((_e245 + (_e245 * 0.00390625f)) + ((((((abs(_e246) + abs(_e247)) + abs(_e248)) + abs(_e174)) + (((abs(_e259) + abs(_e260)) + abs(_e261)) + abs(_e179))) + (((abs(_e272) + abs(_e273)) + abs(_e274)) + abs(_e184))) * 0.0000009536743f));
    let _e295 = uniform_struct_0_0_.f0_;
    let _e302 = uniform_struct_0_0_.f0_.w;
    let _e307 = ((abs(_e302) * 0.0000009536743f) + (dot(vec4<f32>(_e251, _e264, _e277, 1f), _e295) + _e292));
    let _e310 = uniform_struct_0_0_.f1_;
    let _e317 = uniform_struct_0_0_.f1_.w;
    let _e322 = ((dot(vec4<f32>(_e251, _e264, _e277, 1f), _e310) + _e292) + (abs(_e317) * 0.0000009536743f));
    let _e325 = uniform_struct_0_0_.f2_;
    let _e332 = uniform_struct_0_0_.f2_.w;
    let _e337 = ((_e292 + dot(vec4<f32>(_e251, _e264, _e277, 1f), _e325)) + (abs(_e332) * 0.0000009536743f));
    let _e340 = uniform_struct_0_0_.f3_;
    let _e347 = uniform_struct_0_0_.f3_.w;
    let _e352 = ((_e292 + dot(vec4<f32>(_e251, _e264, _e277, 1f), _e340)) + (abs(_e347) * 0.0000009536743f));
    let _e355 = uniform_struct_0_0_.f4_;
    let _e362 = uniform_struct_0_0_.f4_.w;
    let _e367 = ((_e292 + dot(vec4<f32>(_e251, _e264, _e277, 1f), _e355)) + (abs(_e362) * 0.0000009536743f));
    let _e370 = uniform_struct_0_0_.f5_;
    let _e377 = uniform_struct_0_0_.f5_.w;
    let _e382 = ((_e292 + dot(vec4<f32>(_e251, _e264, _e277, 1f), _e370)) + (abs(_e377) * 0.0000009536743f));
    let _e384 = select(_e307, _e322, (_e322 < _e307));
    let _e386 = select(_e337, _e352, (_e352 < _e337));
    let _e388 = select(_e384, _e386, (_e386 < _e384));
    let _e390 = select(_e367, _e382, (_e382 < _e367));
    if (select(_e388, _e390, (_e390 < _e388)) < 0f) {
        return;
    }
    let _e395 = (_e18 - _e174);
    let _e396 = (_e22 - _e179);
    let _e397 = (_e26 - _e184);
    let _e400 = ((_e149 * _e169) - (_e154 * _e164));
    let _e403 = ((_e154 * _e159) - (_e144 * _e169));
    let _e406 = ((_e144 * _e164) - (_e149 * _e159));
    let _e429 = ((_e139 * _e406) + ((_e129 * _e400) + (_e134 * _e403)));
    let _e434 = select(0f, 1f, (_e429 > 0f));
    let _e439 = (_e434 / select(_e429, 0.000000000000000000000000000000000000011754944f, (_e429 < 0.000000000000000000000000000000000000011754944f)));
    let _e446 = (_e189 - ((((_e400 * _e395) + (_e403 * _e396)) + (_e406 * _e397)) * _e439));
    let _e453 = (_e194 - ((((((_e139 * _e164) - (_e134 * _e169)) * _e395) + (((_e129 * _e169) - (_e139 * _e159)) * _e396)) + (((_e134 * _e159) - (_e129 * _e164)) * _e397)) * _e439));
    let _e460 = (_e199 - ((((((_e134 * _e154) - (_e139 * _e149)) * _e395) + (((_e139 * _e144) - (_e129 * _e154)) * _e396)) + (((_e129 * _e149) - (_e134 * _e144)) * _e397)) * _e439));
    let _e466 = sqrt(((_e460 * _e460) + ((_e446 * _e446) + (_e453 * _e453))));
    let _e478 = ((((_e460 * _e219) + ((_e209 * _e446) + (_e214 * _e453))) - (_e204 + (_e224 * _e466))) - ((_e204 + _e466) * 0.0078125f));
    let _e479 = (_e434 * _e478);
    if ((select(_e479, _e478, (_e478 < _e479)) * f32(_e13)) > 0f) {
        return;
    }
    let _e486 = (_e204 * sqrt(_e243));
    let _e493 = (((abs(_e246) + abs(_e247)) + abs(_e248)) + abs(_e174));
    let _e500 = (((abs(_e259) + abs(_e260)) + abs(_e261)) + abs(_e179));
    let _e507 = (((abs(_e272) + abs(_e273)) + abs(_e274)) + abs(_e184));
    let _e515 = ((_e486 + (_e486 * 0.00390625f)) + (((_e493 + _e500) + _e507) * 0.0000009536743f));
    let _e521 = (_e48 + ((_e44 * _e277) + ((_e36 * _e251) + (_e40 * _e264))));
    let _e530 = (_e515 * 3f);
    let _e532 = (_e493 + _e530);
    let _e535 = (_e500 + _e530);
    let _e539 = (_e507 + _e530);
    let _e549 = (_e64 + ((_e60 * _e277) + ((_e52 * _e251) + (_e56 * _e264))));
    let _e572 = (_e80 + ((_e76 * _e277) + ((_e68 * _e251) + (_e72 * _e264))));
    let _e595 = ((((abs(_e48) + ((abs(_e44) * _e539) + ((abs(_e36) * _e532) + (abs(_e40) * _e535)))) + (abs(_e64) + (((_e532 * abs(_e52)) + (_e535 * abs(_e56))) + (_e539 * abs(_e60))))) + ((abs(_e80) + (((_e532 * abs(_e68)) + (_e535 * abs(_e72))) + (_e539 * abs(_e76)))) * 2f)) * 0.0000009536743f);
    let _e596 = ((sqrt((((_e36 * _e36) + (_e40 * _e40)) + (_e44 * _e44))) * _e515) + _e595);
    let _e597 = ((_e515 * sqrt((((_e52 * _e52) + (_e56 * _e56)) + (_e60 * _e60)))) + _e595);
    let _e598 = ((_e515 * sqrt((((_e68 * _e68) + (_e72 * _e72)) + (_e76 * _e76)))) + _e595);
    let _e599 = (_e572 - _e598);
    let _e600 = (_e572 + _e598);
    let _e601 = (_e521 - _e596);
    let _e602 = (_e521 + _e596);
    let _e612 = (_e91 + (_e91 * (_e601 / select(_e600, _e599, (_e601 < 0f)))));
    let _e614 = (_e91 + (_e91 * (_e602 / select(_e600, _e599, (_e602 > 0f)))));
    let _e621 = (((abs(_e612) + abs(_e614)) * 0.0000009536743f) + 0.0625f);
    let _e630 = (ceil(((_e612 - _e621) + -0.5f)) - floor(((_e621 + _e614) + -0.5f)));
    let _e631 = (_e549 - _e597);
    let _e632 = (_e549 + _e597);
    let _e642 = (_e88 + (_e88 * (_e631 / select(_e600, _e599, (_e631 < 0f)))));
    let _e644 = (_e88 + (_e88 * (_e632 / select(_e600, _e599, (_e632 > 0f)))));
    let _e651 = (((abs(_e642) + abs(_e644)) * 0.0000009536743f) + 0.0625f);
    let _e660 = (ceil(((_e642 - _e651) + -0.5f)) - floor(((_e651 + _e644) + -0.5f)));
    if ((select(1f, 0f, (_e29 == 0u)) * select(0f, select(_e630, _e660, (_e660 > _e630)), (_e599 > 0.000001f))) > 0f) {
        return;
    }
    let _e673 = atomicAdd((&atomic_storage_0_6_[_e7]), 1u);
    if (_e673 < _e4) {
        let _e676 = (_e673 << 1u);
        storage_0_11_[_e676] = _e119;
        storage_0_11_[(_e676 | 1u)] = _e124;
    } else {
        let _e690 = atomicAdd((&atomic_storage_0_6_[((_e124 * 5u) + 1u)]), 1u);
        storage_0_7_[(_e690 + (_e124 * _e10))] = _e119;
    }
    return;
}

@compute @workgroup_size(64, 1, 1)
fn cs_main_meshlet_stream(@builtin(global_invocation_id) global_invocation_id_8: vec3<u32>) {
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
    if (global_invocation_id_8.y < _e22) {
    } else {
        return;
    }
    let _e117 = storage_0_3_[_e13];
    if ((global_invocation_id_8.x >= _e16) | (global_invocation_id_8.x >= _e117)) {
        return;
    }
    let _e124 = storage_0_2_[(_e10 + global_invocation_id_8.x)];
    let _e125 = (global_invocation_id_8.y + _e19);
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
fn cs_main_meshlet_stream_args(@builtin(global_invocation_id) global_invocation_id_9: vec3<u32>) {
    let _e4 = uniform_struct_0_4_1.f0_;
    let _e7 = uniform_struct_0_4_1.f1_;
    let _e10 = uniform_struct_0_4_1.f2_;
    let _e13 = uniform_struct_0_4_1.f3_;
    let _e16 = uniform_struct_0_4_1.f7_;
    if (global_invocation_id_9.x == 0u) {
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
fn cs_main_meshlet_triangles(@builtin(global_invocation_id) global_invocation_id_10: vec3<u32>) {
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
    let _e36 = ((global_invocation_id_10.y * _e19) + (global_invocation_id_10.x >> 6u));
    let _e38 = (global_invocation_id_10.x & 63u);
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
        let _e820 = uniform_struct_0_0_.f23_.w;
        let _e824 = uniform_struct_0_0_.f24_.w;
        let _e828 = uniform_struct_0_0_.f25_.w;
        let _e832 = uniform_struct_0_0_.f26_.w;
        let _e848 = (_e832 + (((_e664 * _e820) + (_e692 * _e824)) + (_e720 * _e828)));
        let _e855 = (((((abs(_e736) + (((_e658 * abs(_e724)) + (_e686 * abs(_e728))) + (_e714 * abs(_e732)))) + (abs(_e768) + (((_e658 * abs(_e756)) + (_e686 * abs(_e760))) + (_e714 * abs(_e764))))) + (abs(_e800) + (((_e658 * abs(_e788)) + (_e686 * abs(_e792))) + (_e714 * abs(_e796))))) + ((abs(_e832) + (((_e658 * abs(_e820)) + (_e686 * abs(_e824))) + (_e714 * abs(_e828)))) * 2f)) * 0.0000009536743f);
        let _e859 = ((0.125f / _e30) + 1f);
        let _e863 = ((0.125f / _e31) + 1f);
        let _e864 = (_e859 * _e368);
        let _e866 = ((_e272 + _e864) + _e375);
        let _e867 = (_e859 * _e608);
        let _e869 = ((_e512 + _e867) + _e615);
        let _e871 = select(_e866, _e869, (_e869 > _e866));
        let _e872 = (_e859 * _e848);
        let _e874 = ((_e752 + _e872) + _e855);
        let _e876 = select(_e871, _e874, (_e874 > _e871));
        let _e878 = ((_e864 - _e272) + _e375);
        let _e880 = ((_e867 - _e512) + _e615);
        let _e882 = select(_e878, _e880, (_e880 > _e878));
        let _e884 = ((_e872 - _e752) + _e855);
        let _e886 = select(_e882, _e884, (_e884 > _e882));
        let _e887 = (_e863 * _e368);
        let _e889 = ((_e304 + _e887) + _e375);
        let _e890 = (_e863 * _e608);
        let _e892 = ((_e544 + _e890) + _e615);
        let _e894 = select(_e889, _e892, (_e892 > _e889));
        let _e895 = (_e863 * _e848);
        let _e897 = ((_e784 + _e895) + _e855);
        let _e899 = select(_e894, _e897, (_e897 > _e894));
        let _e901 = ((_e887 - _e304) + _e375);
        let _e903 = ((_e890 - _e544) + _e615);
        let _e905 = select(_e901, _e903, (_e903 > _e901));
        let _e907 = ((_e895 - _e784) + _e855);
        let _e909 = select(_e905, _e907, (_e907 > _e905));
        let _e914 = (_e375 + ((_e320 + (((_e168 * _e308) + (_e204 * _e312)) + (_e240 * _e316))) + (abs(_e368) * 0.0009765625f)));
        let _e919 = (_e615 + ((_e560 + (((_e424 * _e548) + (_e452 * _e552)) + (_e480 * _e556))) + (abs(_e608) * 0.0009765625f)));
        let _e921 = select(_e914, _e919, (_e919 > _e914));
        let _e926 = (((_e800 + (((_e664 * _e788) + (_e692 * _e792)) + (_e720 * _e796))) + (abs(_e848) * 0.0009765625f)) + _e855);
        let _e928 = select(_e921, _e926, (_e926 > _e921));
        let _e930 = select(_e876, _e886, (_e886 < _e876));
        let _e932 = select(_e899, _e909, (_e909 < _e899));
        let _e934 = select(_e932, _e928, (_e928 < _e932));
        if (select(_e930, _e934, (_e934 < _e930)) < 0f) {
            return;
        }
        let _e939 = (_e368 - _e375);
        let _e940 = (_e608 - _e615);
        let _e942 = select(_e939, _e940, (_e940 < _e939));
        let _e943 = (_e848 - _e855);
        if (select(_e942, _e943, (_e943 < _e942)) > 0.000001f) {
            let _e949 = (_e30 * 0.5f);
            let _e951 = (_e31 * 0.5f);
            let _e952 = (_e272 / _e368);
            let _e953 = (_e304 / _e368);
            let _e954 = (_e375 / _e939);
            let _e956 = (_e949 + (_e949 * _e952));
            let _e958 = (_e951 + (_e951 * _e953));
            let _e963 = (_e949 * (_e954 * (abs(_e952) + 1f)));
            let _e968 = (_e951 * (_e954 * (abs(_e953) + 1f)));
            let _e969 = (_e512 / _e608);
            let _e970 = (_e544 / _e608);
            let _e971 = (_e615 / _e940);
            let _e973 = (_e949 + (_e949 * _e969));
            let _e975 = (_e951 + (_e951 * _e970));
            let _e980 = (_e949 * (_e971 * (abs(_e969) + 1f)));
            let _e985 = (_e951 * (_e971 * (abs(_e970) + 1f)));
            let _e986 = (_e752 / _e848);
            let _e987 = (_e784 / _e848);
            let _e988 = (_e855 / _e943);
            let _e990 = (_e949 + (_e949 * _e986));
            let _e992 = (_e951 + (_e951 * _e987));
            let _e997 = (_e949 * (_e988 * (abs(_e986) + 1f)));
            let _e1002 = (_e951 * (_e988 * (abs(_e987) + 1f)));
            let _e1004 = select(_e963, _e980, (_e980 > _e963));
            let _e1008 = select(_e968, _e985, (_e985 > _e968));
            let _e1012 = (select(_e1004, _e997, (_e997 > _e1004)) + 0.0625f);
            let _e1014 = (select(_e1008, _e1002, (_e1002 > _e1008)) + 0.0625f);
            let _e1015 = (_e973 - _e956);
            let _e1016 = (_e975 - _e958);
            let _e1017 = (_e990 - _e956);
            let _e1018 = (_e992 - _e958);
            if (((((_e1012 * 8f) * _e1014) + (((_e1015 * _e1018) - (_e1016 * _e1017)) + (((abs(_e1016) + abs(_e1018)) * (_e1012 * 2f)) + ((abs(_e1015) + abs(_e1017)) * (_e1014 * 2f))))) * f32(_e22)) < 0f) {
                return;
            }
            let _e1044 = select(_e956, _e973, (_e973 < _e956));
            let _e1048 = select(_e956, _e973, (_e973 > _e956));
            if (ceil(((select(_e1044, _e990, (_e990 < _e1044)) - _e1012) + -0.5f)) > floor(((select(_e1048, _e990, (_e990 > _e1048)) + _e1012) + -0.5f))) {
                return;
            }
            let _e1061 = select(_e958, _e975, (_e975 < _e958));
            let _e1065 = select(_e958, _e975, (_e975 > _e958));
            if (ceil(((select(_e1061, _e992, (_e992 < _e1061)) - _e1014) + -0.5f)) > floor(((select(_e1065, _e992, (_e992 > _e1065)) + _e1014) + -0.5f))) {
                return;
            }
            let _e1080 = atomicAdd((&atomic_storage_0_6_[_e7]), 3u);
            let _e1082 = (_e36 << 6u);
            storage_0_14_[_e1080] = (_e71 + _e1082);
            storage_0_14_[(_e1080 + 1u)] = (_e75 + _e1082);
            storage_0_14_[(_e1080 + 2u)] = (_e80 + _e1082);
        } else {
            let _e1099 = atomicAdd((&atomic_storage_0_6_[_e7]), 3u);
            let _e1101 = (_e36 << 6u);
            storage_0_14_[_e1099] = (_e71 + _e1101);
            storage_0_14_[(_e1099 + 1u)] = (_e75 + _e1101);
            storage_0_14_[(_e1099 + 2u)] = (_e80 + _e1101);
        }
    }
    return;
}

@compute @workgroup_size(64, 1, 1)
fn cs_main_meshlet_walk(@builtin(global_invocation_id) global_invocation_id_11: vec3<u32>) {
    var _0_u002e_sroa_u002e_0_u002e_0_: u32;
    var _0_u002e_sroa_u002e_0_u002e_0_1: u32;
    var _0_u002e_sroa_u002e_4_u002e_0_: u32;
    var child_u002e_sroa_u002e_0_u002e_0_: u32;
    var member_u002e_sroa_u002e_0_u002e_0_: u32;
    var node_u002e_sroa_u002e_0_u002e_0_: u32;
    var word_u002e_sroa_u002e_0_u002e_0_: u32;

    let _e5 = uniform_struct_0_0_.f6_.x;
    let _e9 = uniform_struct_0_0_.f6_.y;
    let _e13 = uniform_struct_0_0_.f6_.z;
    let _e16 = uniform_struct_0_0_.f20_;
    let _e19 = uniform_struct_0_0_.f19_;
    let _e22 = uniform_struct_0_0_.f7_;
    let _e25 = uniform_struct_0_15_.f0_;
    let _e28 = uniform_struct_0_15_.f1_;
    let _e31 = uniform_struct_0_15_.f2_;
    let _e34 = uniform_struct_0_15_.f3_;
    let _e37 = uniform_struct_0_15_.f4_;
    let _e40 = uniform_struct_0_15_.f5_;
    let _e43 = uniform_struct_0_15_.f6_;
    let _e48 = (((_e25 << 6u) * global_invocation_id_11.y) + global_invocation_id_11.x);
    let _e52 = storage_0_18_[(_e40 + _e31)];
    if (_e48 < _e52) {
    } else {
        return;
    }
    let _e55 = (_e28 << 1u);
    let _e61 = select(0u, _e55, ((_e31 & 1u) != 0u));
    if (_e31 == 0u) {
        let _e67 = storage_0_2_[(_e48 + _e22)];
        node_u002e_sroa_u002e_0_u002e_0_ = 0u;
        word_u002e_sroa_u002e_0_u002e_0_ = _e67;
    } else {
        let _e73 = ((_e48 << 1u) + _e61);
        let _e76 = storage_0_18_[_e73];
        let _e81 = storage_0_18_[(_e73 | 1u)];
        node_u002e_sroa_u002e_0_u002e_0_ = _e81;
        word_u002e_sroa_u002e_0_u002e_0_ = _e76;
    }
    let _e85 = node_u002e_sroa_u002e_0_u002e_0_;
    let _e87 = word_u002e_sroa_u002e_0_u002e_0_;
    let _e89 = (_e87 & 2147483647u);
    let _e91 = (_e89 * 52u);
    let _e94 = storage_0_1_[_e91];
    let _e99 = storage_0_1_[(_e91 | 1u)];
    let _e104 = storage_0_1_[(_e91 | 2u)];
    let _e109 = storage_0_1_[(_e91 + 4u)];
    let _e114 = storage_0_1_[(_e91 + 5u)];
    let _e119 = storage_0_1_[(_e91 + 6u)];
    let _e124 = storage_0_1_[(_e91 + 8u)];
    let _e129 = storage_0_1_[(_e91 + 9u)];
    let _e134 = storage_0_1_[(_e91 + 10u)];
    let _e139 = storage_0_1_[(_e91 + 12u)];
    let _e144 = storage_0_1_[(_e91 + 13u)];
    let _e149 = storage_0_1_[(_e91 + 14u)];
    let _e151 = (_e87 & 2147483648u);
    if (_e151 == 0u) {
        let _e155 = (_e85 * 12u);
        let _e160 = storage_0_16_[(_e155 + 4u)];
        let _e165 = storage_0_16_[(_e155 + 5u)];
        let _e170 = storage_0_16_[(_e155 + 6u)];
        let _e175 = storage_0_16_[(_e155 + 7u)];
        let _e196 = abs((((_e94 * _e109) + (_e99 * _e114)) + (_e104 * _e119)));
        let _e202 = abs((((_e94 * _e124) + (_e99 * _e129)) + (_e104 * _e134)));
        let _e208 = abs((((_e109 * _e124) + (_e114 * _e129)) + (_e119 * _e134)));
        let _e210 = (((((_e94 * _e94) + (_e99 * _e99)) + (_e104 * _e104)) + _e196) + _e202);
        let _e212 = (((((_e109 * _e109) + (_e114 * _e114)) + (_e119 * _e119)) + _e196) + _e208);
        let _e214 = select(_e210, _e212, (_e212 > _e210));
        let _e216 = (((((_e124 * _e124) + (_e129 * _e129)) + (_e134 * _e134)) + _e202) + _e208);
        let _e220 = (_e175 * sqrt(select(_e214, _e216, (_e216 > _e214))));
        let _e221 = (_e94 * _e160);
        let _e222 = (_e109 * _e165);
        let _e223 = (_e124 * _e170);
        let _e226 = (_e139 + ((_e221 + _e222) + _e223));
        let _e234 = (_e99 * _e160);
        let _e235 = (_e114 * _e165);
        let _e236 = (_e129 * _e170);
        let _e239 = (_e144 + ((_e234 + _e235) + _e236));
        let _e247 = (_e104 * _e160);
        let _e248 = (_e119 * _e165);
        let _e249 = (_e134 * _e170);
        let _e252 = (_e149 + ((_e247 + _e248) + _e249));
        let _e266 = ((((((abs(_e221) + abs(_e222)) + abs(_e223)) + abs(_e139)) + (((abs(_e234) + abs(_e235)) + abs(_e236)) + abs(_e144))) + (((abs(_e247) + abs(_e248)) + abs(_e249)) + abs(_e149))) * 0.0000009536743f);
        let _e267 = ((_e220 + (_e220 * 0.00390625f)) + _e266);
        let _e271 = (_e266 + (_e267 + (_e267 * 0.00390625f)));
        let _e274 = uniform_struct_0_0_.f0_;
        let _e281 = uniform_struct_0_0_.f0_.w;
        let _e286 = ((abs(_e281) * 0.0000009536743f) + (dot(vec4<f32>(_e226, _e239, _e252, 1f), _e274) + _e271));
        let _e289 = uniform_struct_0_0_.f1_;
        let _e296 = uniform_struct_0_0_.f1_.w;
        let _e301 = ((abs(_e296) * 0.0000009536743f) + (dot(vec4<f32>(_e226, _e239, _e252, 1f), _e289) + _e271));
        let _e304 = uniform_struct_0_0_.f2_;
        let _e311 = uniform_struct_0_0_.f2_.w;
        let _e316 = ((dot(vec4<f32>(_e226, _e239, _e252, 1f), _e304) + _e271) + (abs(_e311) * 0.0000009536743f));
        let _e319 = uniform_struct_0_0_.f3_;
        let _e326 = uniform_struct_0_0_.f3_.w;
        let _e331 = ((_e271 + dot(vec4<f32>(_e226, _e239, _e252, 1f), _e319)) + (abs(_e326) * 0.0000009536743f));
        let _e334 = uniform_struct_0_0_.f4_;
        let _e341 = uniform_struct_0_0_.f4_.w;
        let _e346 = ((_e271 + dot(vec4<f32>(_e226, _e239, _e252, 1f), _e334)) + (abs(_e341) * 0.0000009536743f));
        let _e349 = uniform_struct_0_0_.f5_;
        let _e356 = uniform_struct_0_0_.f5_.w;
        let _e361 = ((_e271 + dot(vec4<f32>(_e226, _e239, _e252, 1f), _e349)) + (abs(_e356) * 0.0000009536743f));
        let _e363 = select(_e286, _e301, (_e301 < _e286));
        let _e365 = select(_e316, _e331, (_e331 < _e316));
        let _e367 = select(_e363, _e365, (_e365 < _e363));
        let _e369 = select(_e346, _e361, (_e361 < _e346));
        let _e371 = select(_e367, _e369, (_e369 < _e367));
        if (_e371 < 0f) {
            _0_u002e_sroa_u002e_0_u002e_0_1 = 4294967295u;
        } else {
            if (_e371 > (_e271 + _e271)) {
                _0_u002e_sroa_u002e_0_u002e_0_1 = 2147483648u;
            } else {
                _0_u002e_sroa_u002e_0_u002e_0_1 = 0u;
            }
        }
    } else {
        _0_u002e_sroa_u002e_0_u002e_0_1 = _e151;
    }
    let _e384 = _0_u002e_sroa_u002e_0_u002e_0_1;
    if (_e384 == 4294967295u) {
        return;
    }
    let _e392 = (_e85 * 12u);
    let _e395 = storage_0_16_[_e392];
    let _e400 = storage_0_16_[(_e392 | 1u)];
    let _e405 = storage_0_16_[(_e392 | 2u)];
    let _e410 = storage_0_16_[(_e392 | 3u)];
    let _e415 = storage_0_16_[(_e392 + 8u)];
    let _e420 = (((_e94 * _e94) + (_e99 * _e99)) + (_e104 * _e104));
    let _e425 = (((_e109 * _e109) + (_e114 * _e114)) + (_e119 * _e119));
    let _e427 = select(_e420, _e425, (_e425 > _e420));
    let _e432 = (((_e124 * _e124) + (_e129 * _e129)) + (_e134 * _e134));
    let _e434 = select(_e427, _e432, (_e432 > _e427));
    let _e435 = sqrt(_e434);
    let _e436 = (_e94 * _e395);
    let _e437 = (_e109 * _e400);
    let _e438 = (_e124 * _e405);
    let _e442 = ((_e139 + ((_e436 + _e437) + _e438)) - _e5);
    let _e452 = (_e99 * _e395);
    let _e453 = (_e114 * _e400);
    let _e454 = (_e129 * _e405);
    let _e458 = ((_e144 + ((_e452 + _e453) + _e454)) - _e9);
    let _e468 = (_e104 * _e395);
    let _e469 = (_e119 * _e400);
    let _e470 = (_e134 * _e405);
    let _e474 = ((_e149 + ((_e468 + _e469) + _e470)) - _e13);
    let _e489 = sqrt(((_e474 * _e474) + ((_e442 * _e442) + (_e458 * _e458))));
    let _e490 = (_e410 * _e435);
    if select(!((((((_e16 * (_e415 * _e435)) * 1.0002441f) - (_e489 - _e490)) + ((((((abs(_e468) + abs(_e469)) + abs(_e470)) + abs(_e149)) + abs(_e13)) + (((((abs(_e452) + abs(_e453)) + abs(_e454)) + abs(_e144)) + abs(_e9)) + (((((abs(_e436) + abs(_e437)) + abs(_e438)) + abs(_e139)) + abs(_e5)) + (_e490 + _e489)))) * 0.00024414063f)) <= 0f)), (_e415 < 0f), !((_e415 > 0f))) {
        let _e514 = (_e85 << 1u);
        let _e517 = storage_0_17_[_e514];
        let _e522 = storage_0_17_[(_e514 | 1u)];
        if (bitcast<i32>(_e522) > bitcast<i32>(4294967295u)) {
            let _e529 = atomicAdd((&atomic_storage_0_19_[(_e31 + 1u)]), _e522);
            if (((_e529 + _e522) <= _e28) & (_e522 != 0u)) {
                child_u002e_sroa_u002e_0_u002e_0_ = 0u;
                loop {
                    let _e538 = child_u002e_sroa_u002e_0_u002e_0_;
                    let _e542 = (((_e538 + _e529) << 1u) + (_e55 - _e61));
                    storage_0_18_[_e542] = (_e384 | _e89);
                    storage_0_18_[(_e542 | 1u)] = (_e538 + _e517);
                    let _e551 = (_e538 + 1u);
                    if (_e551 == _e522) {
                        _0_u002e_sroa_u002e_4_u002e_0_ = 0u;
                        _0_u002e_sroa_u002e_0_u002e_0_ = 0u;
                        break;
                    } else {
                        child_u002e_sroa_u002e_0_u002e_0_ = _e551;
                        continue;
                    }
                }
            } else {
                _0_u002e_sroa_u002e_4_u002e_0_ = 0u;
                _0_u002e_sroa_u002e_0_u002e_0_ = 0u;
            }
        } else {
            _0_u002e_sroa_u002e_4_u002e_0_ = (_e522 & 2147483647u);
            _0_u002e_sroa_u002e_0_u002e_0_ = _e517;
        }
    } else {
        _0_u002e_sroa_u002e_4_u002e_0_ = 0u;
        _0_u002e_sroa_u002e_0_u002e_0_ = 0u;
    }
    let _e571 = _0_u002e_sroa_u002e_4_u002e_0_;
    let _e573 = _0_u002e_sroa_u002e_0_u002e_0_;
    if (_e571 == 0u) {
        return;
    } else {
        member_u002e_sroa_u002e_0_u002e_0_ = 0u;
    }
    loop {
        let _e579 = member_u002e_sroa_u002e_0_u002e_0_;
        let _e583 = storage_0_17_[(_e579 + _e573)];
        let _e586 = ((_e583 * 12u) + _e19);
        let _e593 = storage_0_5_[_e586];
        let _e598 = storage_0_5_[(_e586 + 1u)];
        let _e603 = storage_0_5_[(_e586 + 2u)];
        let _e606 = storage_0_5_[(_e586 + 3u)];
        let _e609 = storage_0_5_[(_e586 + 8u)];
        let _e618 = storage_0_5_[(_e586 + 4u)];
        let _e623 = storage_0_5_[(_e586 + 5u)];
        let _e628 = storage_0_5_[(_e586 + 6u)];
        let _e631 = storage_0_5_[(_e586 + 7u)];
        let _e634 = storage_0_5_[(_e586 + 9u)];
        let _e635 = sqrt(_e434);
        let _e636 = (_e94 * _e593);
        let _e637 = (_e109 * _e598);
        let _e638 = (_e124 * _e603);
        let _e642 = ((_e139 + ((_e636 + _e637) + _e638)) - _e5);
        let _e652 = (_e99 * _e593);
        let _e653 = (_e114 * _e598);
        let _e654 = (_e129 * _e603);
        let _e658 = ((_e144 + ((_e652 + _e653) + _e654)) - _e9);
        let _e668 = (_e104 * _e593);
        let _e669 = (_e119 * _e598);
        let _e670 = (_e134 * _e603);
        let _e674 = ((_e149 + ((_e668 + _e669) + _e670)) - _e13);
        let _e689 = sqrt(((_e674 * _e674) + ((_e642 * _e642) + (_e658 * _e658))));
        let _e690 = (_e606 * _e635);
        let _e713 = (_e94 * _e618);
        let _e714 = (_e109 * _e623);
        let _e715 = (_e124 * _e628);
        let _e719 = ((_e139 + ((_e713 + _e714) + _e715)) - _e5);
        let _e729 = (_e99 * _e618);
        let _e730 = (_e114 * _e623);
        let _e731 = (_e129 * _e628);
        let _e735 = ((_e144 + ((_e729 + _e730) + _e731)) - _e9);
        let _e745 = (_e104 * _e618);
        let _e746 = (_e119 * _e623);
        let _e747 = (_e134 * _e628);
        let _e751 = ((_e149 + ((_e745 + _e746) + _e747)) - _e13);
        let _e766 = sqrt(((_e751 * _e751) + ((_e719 * _e719) + (_e735 * _e735))));
        let _e767 = (_e631 * _e635);
        if !(((select(0f, 1f, select(((((_e16 * (_e609 * _e635)) * 0.9999962f) - (_e689 - _e690)) > ((((((abs(_e668) + abs(_e669)) + abs(_e670)) + abs(_e149)) + abs(_e13)) + (((((abs(_e652) + abs(_e653)) + abs(_e654)) + abs(_e144)) + abs(_e9)) + (((((abs(_e636) + abs(_e637)) + abs(_e638)) + abs(_e139)) + abs(_e5)) + (_e690 + _e689)))) * 0.0000038146973f)), (_e609 < 0f), !((_e609 > 0f)))) + select(1f, 0f, select((((((_e16 * (_e634 * _e635)) * 1.0000038f) - (_e766 - _e767)) + ((((((abs(_e745) + abs(_e746)) + abs(_e747)) + abs(_e149)) + abs(_e13)) + (((((abs(_e729) + abs(_e730)) + abs(_e731)) + abs(_e144)) + abs(_e9)) + (((((abs(_e713) + abs(_e714)) + abs(_e715)) + abs(_e139)) + abs(_e5)) + (_e767 + _e766)))) * 0.0000038146973f)) > 0f), (_e634 < 0f), !((_e634 > 0f))))) <= 0f)) {
        } else {
            let _e799 = atomicAdd((&atomic_storage_0_19_[_e34]), 1u);
            if (_e799 < _e43) {
                let _e803 = ((_e799 << 1u) + _e37);
                storage_0_18_[_e803] = _e89;
                storage_0_18_[(_e803 + 1u)] = _e583;
            }
        }
        let _e811 = (_e579 + 1u);
        if (_e811 == _e571) {
            break;
        } else {
            member_u002e_sroa_u002e_0_u002e_0_ = _e811;
            continue;
        }
    }
    return;
}

@compute @workgroup_size(64, 1, 1)
fn cs_main_meshlet_walk_args(@builtin(global_invocation_id) global_invocation_id_12: vec3<u32>) {
    let _e4 = uniform_struct_0_0_.f8_;
    let _e7 = uniform_struct_0_0_.f9_;
    let _e10 = uniform_struct_0_15_.f0_;
    let _e13 = uniform_struct_0_15_.f2_;
    let _e16 = uniform_struct_0_15_.f5_;
    let _e19 = uniform_struct_0_15_.f7_;
    if (global_invocation_id_12.x == 0u) {
    } else {
        return;
    }
    let _e24 = storage_0_3_[_e4];
    let _e28 = atomicAdd((&atomic_storage_0_19_[_e13]), 0u);
    let _e33 = min(select(_e28, min(_e24, _e7), (_e13 == 0u)), _e19);
    storage_0_18_[(_e16 + _e13)] = _e33;
    let _e38 = max(_e10, 1u);
    let _e48 = ((_e33 >> 6u) + select(0u, 1u, ((_e33 & 63u) != 0u)));
    let _e50 = (_e48 / _e38);
    let _e60 = (_e13 * 3u);
    storage_0_8_[_e60] = min(_e48, _e38);
    storage_0_8_[(_e60 + 1u)] = (_e50 + select(0u, 1u, ((_e48 - (_e50 * _e38)) != 0u)));
    storage_0_8_[(_e60 + 2u)] = 1u;
    return;
}

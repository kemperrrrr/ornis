struct UniformStruct0_ {
    f0_: vec4<f32>,
    f1_: vec4<f32>,
    f2_: vec4<f32>,
    f3_: vec4<f32>,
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
@group(0) @binding(7)
var<storage, read_write> atomic_storage_0_7_: array<atomic<u32>>;
@group(0) @binding(5)
var<storage, read_write> storage_0_5_: array<u32>;
@group(0) @binding(4)
var<storage> storage_0_4_: array<f32>;
@group(0) @binding(6)
var<storage, read_write> storage_0_6_: array<u32>;

@compute @workgroup_size(64, 1, 1)
fn cs_main_hiz(@builtin(global_invocation_id) global_invocation_id: vec3<u32>) {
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
    var height_u002e_sroa_u002e_0_u002e_0_: u32;
    var height_u002e_sroa_u002e_0_u002e_1_: u32;
    var last_x_u002e_sroa_u002e_0_u002e_0_: u32;
    var last_x_u002e_sroa_u002e_0_u002e_1_: u32;
    var last_y_u002e_sroa_u002e_0_u002e_0_: u32;
    var last_y_u002e_sroa_u002e_0_u002e_1_: u32;
    var level_u002e_sroa_u002e_0_u002e_0_: u32;
    var level_u002e_sroa_u002e_0_u002e_1_: u32;
    var offset_u002e_sroa_u002e_0_u002e_0_: u32;
    var offset_u002e_sroa_u002e_0_u002e_1_: u32;
    var out_u002e_b_u002e_a: f32;
    var out_u002e_far_u002e_sroa_u002e_0_u002e_1_u002e_lcssa: f32;
    var out_u002e_first_x_u002e_sroa_u002e_0_u002e_1_: u32;
    var out_u002e_first_y_u002e_sroa_u002e_0_u002e_2_: u32;
    var out_u002e_last_x_u002e_sroa_u002e_0_u002e_1_: u32;
    var out_u002e_last_y_u002e_sroa_u002e_0_u002e_1_: u32;
    var out_u002e_offset_u002e_sroa_u002e_0_u002e_1_: u32;
    var out_u002e_width_u002e_sroa_u002e_0_u002e_1_: u32;
    var step_u002e_sroa_u002e_0_u002e_0_: u32;
    var tx_u002e_sroa_u002e_0_u002e_0_: u32;
    var width_u002e_sroa_u002e_0_u002e_0_: u32;
    var width_u002e_sroa_u002e_0_u002e_1_: u32;

    let _e4 = uniform_struct_0_0_.f7_;
    let _e7 = storage_0_3_[_e4];
    if (global_invocation_id.x < _e7) {
    } else {
        return;
    }
    if (global_invocation_id.x < arrayLength((&storage_0_2_))) {
    } else {
        return;
    }
    let _e14 = storage_0_2_[global_invocation_id.x];
    let _e16 = (_e14 * 52u);
    let _e19 = storage_0_1_[_e16];
    let _e24 = storage_0_1_[(_e16 | 1u)];
    let _e29 = storage_0_1_[(_e16 | 2u)];
    let _e31 = length(vec3<f32>(_e19, _e24, _e29));
    let _e36 = storage_0_1_[(_e16 + 4u)];
    let _e41 = storage_0_1_[(_e16 + 5u)];
    let _e46 = storage_0_1_[(_e16 + 6u)];
    let _e48 = length(vec3<f32>(_e36, _e41, _e46));
    let _e53 = storage_0_1_[(_e16 + 8u)];
    let _e58 = storage_0_1_[(_e16 + 9u)];
    let _e63 = storage_0_1_[(_e16 + 10u)];
    let _e65 = length(vec3<f32>(_e53, _e58, _e63));
    let _e67 = select(_e31, _e48, (_e48 > _e31));
    let _e69 = select(_e67, _e65, (_e65 > _e67));
    let _e74 = storage_0_1_[(_e16 + 12u)];
    let _e79 = storage_0_1_[(_e16 + 13u)];
    let _e84 = storage_0_1_[(_e16 + 14u)];
    if !((_e69 >= 0f)) {
        let _e92 = atomicAdd((&atomic_storage_0_7_[1u]), 1u);
        if (_e92 < arrayLength((&storage_0_5_))) {
        } else {
            return;
        }
        storage_0_5_[_e92] = _e14;
    } else {
        let _e100 = uniform_struct_0_0_.f6_;
        if (_e100 == 0u) {
            let _e107 = atomicAdd((&atomic_storage_0_7_[1u]), 1u);
            if (_e107 < arrayLength((&storage_0_5_))) {
            } else {
                return;
            }
            storage_0_5_[_e107] = _e14;
        } else {
            let _e113 = (_e74 - _e69);
            let _e114 = (_e74 + _e69);
            let _e115 = (_e79 - _e69);
            let _e116 = (_e79 + _e69);
            let _e117 = (_e84 - _e69);
            let _e118 = (_e69 + _e84);
            let _e122 = uniform_struct_0_0_.f0_.w;
            let _e127 = uniform_struct_0_0_.f1_.w;
            let _e133 = uniform_struct_0_0_.f2_.w;
            let _e139 = uniform_struct_0_0_.f3_.w;
            let _e140 = (_e139 + (((_e113 * _e122) + (_e115 * _e127)) + (_e117 * _e133)));
            if (_e140 > 0.000001f) {
                let _e146 = uniform_struct_0_0_.f0_.x;
                let _e150 = uniform_struct_0_0_.f1_.x;
                let _e154 = uniform_struct_0_0_.f2_.x;
                let _e158 = uniform_struct_0_0_.f3_.x;
                let _e162 = uniform_struct_0_0_.f0_.y;
                let _e166 = uniform_struct_0_0_.f1_.y;
                let _e170 = uniform_struct_0_0_.f2_.y;
                let _e174 = uniform_struct_0_0_.f3_.y;
                let _e178 = uniform_struct_0_0_.f0_.z;
                let _e182 = uniform_struct_0_0_.f1_.z;
                let _e186 = uniform_struct_0_0_.f2_.z;
                let _e190 = uniform_struct_0_0_.f3_.z;
                let _e194 = uniform_struct_0_0_.f0_.w;
                let _e199 = uniform_struct_0_0_.f1_.w;
                let _e205 = uniform_struct_0_0_.f2_.w;
                let _e211 = uniform_struct_0_0_.f3_.w;
                let _e212 = (_e211 + (((_e114 * _e194) + (_e115 * _e199)) + (_e117 * _e205)));
                if (_e212 > 0.000001f) {
                    let _e218 = uniform_struct_0_0_.f0_.x;
                    let _e222 = uniform_struct_0_0_.f1_.x;
                    let _e226 = uniform_struct_0_0_.f2_.x;
                    let _e230 = uniform_struct_0_0_.f3_.x;
                    let _e234 = uniform_struct_0_0_.f0_.y;
                    let _e238 = uniform_struct_0_0_.f1_.y;
                    let _e242 = uniform_struct_0_0_.f2_.y;
                    let _e246 = uniform_struct_0_0_.f3_.y;
                    let _e250 = uniform_struct_0_0_.f0_.z;
                    let _e254 = uniform_struct_0_0_.f1_.z;
                    let _e258 = uniform_struct_0_0_.f2_.z;
                    let _e262 = uniform_struct_0_0_.f3_.z;
                    let _e266 = uniform_struct_0_0_.f0_.w;
                    let _e271 = uniform_struct_0_0_.f1_.w;
                    let _e277 = uniform_struct_0_0_.f2_.w;
                    let _e283 = uniform_struct_0_0_.f3_.w;
                    let _e284 = (_e283 + (((_e113 * _e266) + (_e116 * _e271)) + (_e117 * _e277)));
                    if (_e284 > 0.000001f) {
                        let _e290 = uniform_struct_0_0_.f0_.x;
                        let _e294 = uniform_struct_0_0_.f1_.x;
                        let _e298 = uniform_struct_0_0_.f2_.x;
                        let _e302 = uniform_struct_0_0_.f3_.x;
                        let _e306 = uniform_struct_0_0_.f0_.y;
                        let _e310 = uniform_struct_0_0_.f1_.y;
                        let _e314 = uniform_struct_0_0_.f2_.y;
                        let _e318 = uniform_struct_0_0_.f3_.y;
                        let _e322 = uniform_struct_0_0_.f0_.z;
                        let _e326 = uniform_struct_0_0_.f1_.z;
                        let _e330 = uniform_struct_0_0_.f2_.z;
                        let _e334 = uniform_struct_0_0_.f3_.z;
                        let _e338 = uniform_struct_0_0_.f0_.w;
                        let _e343 = uniform_struct_0_0_.f1_.w;
                        let _e349 = uniform_struct_0_0_.f2_.w;
                        let _e355 = uniform_struct_0_0_.f3_.w;
                        let _e356 = (_e355 + (((_e114 * _e338) + (_e116 * _e343)) + (_e117 * _e349)));
                        if (_e356 > 0.000001f) {
                            let _e362 = uniform_struct_0_0_.f0_.x;
                            let _e366 = uniform_struct_0_0_.f1_.x;
                            let _e370 = uniform_struct_0_0_.f2_.x;
                            let _e374 = uniform_struct_0_0_.f3_.x;
                            let _e378 = uniform_struct_0_0_.f0_.y;
                            let _e382 = uniform_struct_0_0_.f1_.y;
                            let _e386 = uniform_struct_0_0_.f2_.y;
                            let _e390 = uniform_struct_0_0_.f3_.y;
                            let _e394 = uniform_struct_0_0_.f0_.z;
                            let _e398 = uniform_struct_0_0_.f1_.z;
                            let _e402 = uniform_struct_0_0_.f2_.z;
                            let _e406 = uniform_struct_0_0_.f3_.z;
                            let _e410 = uniform_struct_0_0_.f0_.w;
                            let _e415 = uniform_struct_0_0_.f1_.w;
                            let _e421 = uniform_struct_0_0_.f2_.w;
                            let _e427 = uniform_struct_0_0_.f3_.w;
                            let _e428 = (_e427 + (((_e113 * _e410) + (_e115 * _e415)) + (_e118 * _e421)));
                            if (_e428 > 0.000001f) {
                                let _e434 = uniform_struct_0_0_.f0_.x;
                                let _e438 = uniform_struct_0_0_.f1_.x;
                                let _e442 = uniform_struct_0_0_.f2_.x;
                                let _e446 = uniform_struct_0_0_.f3_.x;
                                let _e450 = uniform_struct_0_0_.f0_.y;
                                let _e454 = uniform_struct_0_0_.f1_.y;
                                let _e458 = uniform_struct_0_0_.f2_.y;
                                let _e462 = uniform_struct_0_0_.f3_.y;
                                let _e466 = uniform_struct_0_0_.f0_.z;
                                let _e470 = uniform_struct_0_0_.f1_.z;
                                let _e474 = uniform_struct_0_0_.f2_.z;
                                let _e478 = uniform_struct_0_0_.f3_.z;
                                let _e482 = uniform_struct_0_0_.f0_.w;
                                let _e487 = uniform_struct_0_0_.f1_.w;
                                let _e493 = uniform_struct_0_0_.f2_.w;
                                let _e499 = uniform_struct_0_0_.f3_.w;
                                let _e500 = (_e499 + (((_e114 * _e482) + (_e115 * _e487)) + (_e118 * _e493)));
                                if (_e500 > 0.000001f) {
                                    let _e506 = uniform_struct_0_0_.f0_.x;
                                    let _e510 = uniform_struct_0_0_.f1_.x;
                                    let _e514 = uniform_struct_0_0_.f2_.x;
                                    let _e518 = uniform_struct_0_0_.f3_.x;
                                    let _e522 = uniform_struct_0_0_.f0_.y;
                                    let _e526 = uniform_struct_0_0_.f1_.y;
                                    let _e530 = uniform_struct_0_0_.f2_.y;
                                    let _e534 = uniform_struct_0_0_.f3_.y;
                                    let _e538 = uniform_struct_0_0_.f0_.z;
                                    let _e542 = uniform_struct_0_0_.f1_.z;
                                    let _e546 = uniform_struct_0_0_.f2_.z;
                                    let _e550 = uniform_struct_0_0_.f3_.z;
                                    let _e554 = uniform_struct_0_0_.f0_.w;
                                    let _e559 = uniform_struct_0_0_.f1_.w;
                                    let _e565 = uniform_struct_0_0_.f2_.w;
                                    let _e571 = uniform_struct_0_0_.f3_.w;
                                    let _e572 = (_e571 + (((_e113 * _e554) + (_e116 * _e559)) + (_e118 * _e565)));
                                    if (_e572 > 0.000001f) {
                                        let _e578 = uniform_struct_0_0_.f0_.x;
                                        let _e582 = uniform_struct_0_0_.f1_.x;
                                        let _e586 = uniform_struct_0_0_.f2_.x;
                                        let _e590 = uniform_struct_0_0_.f3_.x;
                                        let _e594 = uniform_struct_0_0_.f0_.y;
                                        let _e598 = uniform_struct_0_0_.f1_.y;
                                        let _e602 = uniform_struct_0_0_.f2_.y;
                                        let _e606 = uniform_struct_0_0_.f3_.y;
                                        let _e610 = uniform_struct_0_0_.f0_.z;
                                        let _e614 = uniform_struct_0_0_.f1_.z;
                                        let _e618 = uniform_struct_0_0_.f2_.z;
                                        let _e622 = uniform_struct_0_0_.f3_.z;
                                        let _e626 = uniform_struct_0_0_.f0_.w;
                                        let _e631 = uniform_struct_0_0_.f1_.w;
                                        let _e637 = uniform_struct_0_0_.f2_.w;
                                        let _e643 = uniform_struct_0_0_.f3_.w;
                                        let _e644 = (_e643 + (((_e114 * _e626) + (_e116 * _e631)) + (_e118 * _e637)));
                                        if (_e644 > 0.000001f) {
                                            let _e653 = ((_e622 + (((_e113 * _e610) + (_e116 * _e614)) + (_e118 * _e618))) / _e572);
                                            let _e660 = ((_e550 + (((_e114 * _e538) + (_e115 * _e542)) + (_e118 * _e546))) / _e500);
                                            let _e667 = ((_e478 + (((_e113 * _e466) + (_e115 * _e470)) + (_e118 * _e474))) / _e428);
                                            let _e674 = ((_e406 + (((_e114 * _e394) + (_e116 * _e398)) + (_e117 * _e402))) / _e356);
                                            let _e681 = ((_e334 + (((_e113 * _e322) + (_e116 * _e326)) + (_e117 * _e330))) / _e284);
                                            let _e688 = ((_e262 + (((_e114 * _e250) + (_e115 * _e254)) + (_e117 * _e258))) / _e212);
                                            let _e695 = ((_e190 + (((_e113 * _e178) + (_e115 * _e182)) + (_e117 * _e186))) / _e140);
                                            let _e699 = select(300000000000000000000000000000000000000f, _e695, (_e695 < 300000000000000000000000000000000000000f));
                                            let _e701 = select(_e699, _e688, (_e688 < _e699));
                                            let _e703 = select(_e701, _e681, (_e681 < _e701));
                                            let _e705 = select(_e703, _e674, (_e674 < _e703));
                                            let _e707 = select(_e705, _e667, (_e667 < _e705));
                                            let _e709 = select(_e707, _e660, (_e660 < _e707));
                                            let _e711 = select(_e709, _e653, (_e653 < _e709));
                                            let _e718 = ((_e606 + (((_e113 * _e594) + (_e116 * _e598)) + (_e118 * _e602))) / _e572);
                                            let _e725 = ((_e534 + (((_e114 * _e522) + (_e115 * _e526)) + (_e118 * _e530))) / _e500);
                                            let _e732 = ((_e462 + (((_e113 * _e450) + (_e115 * _e454)) + (_e118 * _e458))) / _e428);
                                            let _e739 = ((_e390 + (((_e114 * _e378) + (_e116 * _e382)) + (_e117 * _e386))) / _e356);
                                            let _e746 = ((_e318 + (((_e113 * _e306) + (_e116 * _e310)) + (_e117 * _e314))) / _e284);
                                            let _e753 = ((_e246 + (((_e114 * _e234) + (_e115 * _e238)) + (_e117 * _e242))) / _e212);
                                            let _e760 = ((_e174 + (((_e113 * _e162) + (_e115 * _e166)) + (_e117 * _e170))) / _e140);
                                            let _e764 = select(-300000000000000000000000000000000000000f, _e760, (_e760 > -300000000000000000000000000000000000000f));
                                            let _e766 = select(_e764, _e753, (_e753 > _e764));
                                            let _e768 = select(_e766, _e746, (_e746 > _e766));
                                            let _e770 = select(_e768, _e739, (_e739 > _e768));
                                            let _e772 = select(_e770, _e732, (_e732 > _e770));
                                            let _e774 = select(_e772, _e725, (_e725 > _e772));
                                            let _e776 = select(_e774, _e718, (_e718 > _e774));
                                            let _e780 = select(300000000000000000000000000000000000000f, _e760, (_e760 < 300000000000000000000000000000000000000f));
                                            let _e782 = select(_e780, _e753, (_e753 < _e780));
                                            let _e784 = select(_e782, _e746, (_e746 < _e782));
                                            let _e786 = select(_e784, _e739, (_e739 < _e784));
                                            let _e788 = select(_e786, _e732, (_e732 < _e786));
                                            let _e790 = select(_e788, _e725, (_e725 < _e788));
                                            let _e792 = select(_e790, _e718, (_e718 < _e790));
                                            let _e799 = ((_e590 + (((_e113 * _e578) + (_e116 * _e582)) + (_e118 * _e586))) / _e572);
                                            let _e806 = ((_e518 + (((_e114 * _e506) + (_e115 * _e510)) + (_e118 * _e514))) / _e500);
                                            let _e813 = ((_e446 + (((_e113 * _e434) + (_e115 * _e438)) + (_e118 * _e442))) / _e428);
                                            let _e820 = ((_e374 + (((_e114 * _e362) + (_e116 * _e366)) + (_e117 * _e370))) / _e356);
                                            let _e827 = ((_e302 + (((_e113 * _e290) + (_e116 * _e294)) + (_e117 * _e298))) / _e284);
                                            let _e834 = ((_e230 + (((_e114 * _e218) + (_e115 * _e222)) + (_e117 * _e226))) / _e212);
                                            let _e841 = ((_e158 + (((_e113 * _e146) + (_e115 * _e150)) + (_e117 * _e154))) / _e140);
                                            let _e845 = select(-300000000000000000000000000000000000000f, _e841, (_e841 > -300000000000000000000000000000000000000f));
                                            let _e847 = select(_e845, _e834, (_e834 > _e845));
                                            let _e849 = select(_e847, _e827, (_e827 > _e847));
                                            let _e851 = select(_e849, _e820, (_e820 > _e849));
                                            let _e853 = select(_e851, _e813, (_e813 > _e851));
                                            let _e855 = select(_e853, _e806, (_e806 > _e853));
                                            let _e857 = select(_e855, _e799, (_e799 > _e855));
                                            let _e861 = select(300000000000000000000000000000000000000f, _e841, (_e841 < 300000000000000000000000000000000000000f));
                                            let _e863 = select(_e861, _e834, (_e834 < _e861));
                                            let _e865 = select(_e863, _e827, (_e827 < _e863));
                                            let _e867 = select(_e865, _e820, (_e820 < _e865));
                                            let _e869 = select(_e867, _e813, (_e813 < _e867));
                                            let _e871 = select(_e869, _e806, (_e806 < _e869));
                                            let _e873 = select(_e871, _e799, (_e799 < _e871));
                                            let _e877 = uniform_struct_0_0_.f0_.x;
                                            let _e882 = uniform_struct_0_0_.f1_.x;
                                            let _e888 = uniform_struct_0_0_.f2_.x;
                                            let _e894 = uniform_struct_0_0_.f3_.x;
                                            let _e896 = ((_e894 + (((_e114 * _e877) + (_e116 * _e882)) + (_e118 * _e888))) / _e644);
                                            let _e900 = uniform_struct_0_0_.f0_.y;
                                            let _e905 = uniform_struct_0_0_.f1_.y;
                                            let _e911 = uniform_struct_0_0_.f2_.y;
                                            let _e917 = uniform_struct_0_0_.f3_.y;
                                            let _e919 = ((_e917 + (((_e114 * _e900) + (_e116 * _e905)) + (_e118 * _e911))) / _e644);
                                            let _e923 = uniform_struct_0_0_.f0_.z;
                                            let _e928 = uniform_struct_0_0_.f1_.z;
                                            let _e934 = uniform_struct_0_0_.f2_.z;
                                            let _e940 = uniform_struct_0_0_.f3_.z;
                                            let _e942 = ((_e940 + (((_e114 * _e923) + (_e116 * _e928)) + (_e118 * _e934))) / _e644);
                                            let _e944 = select(_e873, _e896, (_e896 < _e873));
                                            let _e946 = select(_e857, _e896, (_e896 > _e857));
                                            let _e948 = select(_e792, _e919, (_e919 < _e792));
                                            let _e950 = select(_e776, _e919, (_e919 > _e776));
                                            let _e952 = select(_e711, _e942, (_e942 < _e711));
                                            if select((_e948 > _e950), true, select((_e944 > _e946), true, (_e952 < 0f))) {
                                                let _e965 = atomicAdd((&atomic_storage_0_7_[1u]), 1u);
                                                if (_e965 < arrayLength((&storage_0_5_))) {
                                                } else {
                                                    return;
                                                }
                                                storage_0_5_[_e965] = _e14;
                                            } else {
                                                let _e973 = uniform_struct_0_0_.f4_;
                                                let _e974 = f32(_e973);
                                                let _e977 = uniform_struct_0_0_.f5_;
                                                let _e978 = f32(_e977);
                                                let _e988 = (_e974 + -1f);
                                                let _e1012 = (_e978 + -1f);
                                                let _e1029 = uniform_struct_0_0_.f6_;
                                                let _e1032 = uniform_struct_0_0_.f4_;
                                                let _e1038 = uniform_struct_0_0_.f5_;
                                                width_u002e_sroa_u002e_0_u002e_0_ = (_e1032 - (_e1032 >> 1u));
                                                height_u002e_sroa_u002e_0_u002e_0_ = (_e1038 - (_e1038 >> 1u));
                                                offset_u002e_sroa_u002e_0_u002e_0_ = 0u;
                                                level_u002e_sroa_u002e_0_u002e_0_ = 1u;
                                                first_x_u002e_sroa_u002e_0_u002e_0_ = (u32(clamp((floor((((_e944 * 0.5f) + 0.5f) * _e974)) + -1f), 0f, _e988)) >> 1u);
                                                last_x_u002e_sroa_u002e_0_u002e_0_ = (u32(clamp((floor((((_e946 * 0.5f) + 0.5f) * _e974)) + 1f), 0f, _e988)) >> 1u);
                                                first_y_u002e_sroa_u002e_0_u002e_0_ = (u32(clamp((floor(((0.5f - (_e950 * 0.5f)) * _e978)) + -1f), 0f, _e1012)) >> 1u);
                                                last_y_u002e_sroa_u002e_0_u002e_0_ = (u32(clamp((floor(((0.5f - (_e948 * 0.5f)) * _e978)) + 1f), 0f, _e1012)) >> 1u);
                                                step_u002e_sroa_u002e_0_u002e_0_ = 0u;
                                                loop {
                                                    let _e1063 = width_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e1065 = height_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e1067 = offset_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e1069 = level_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e1071 = first_x_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e1073 = last_x_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e1075 = first_y_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e1077 = last_y_u002e_sroa_u002e_0_u002e_0_;
                                                    let _e1079 = step_u002e_sroa_u002e_0_u002e_0_;
                                                    if select(false, (_e1069 < _e1029), (max((_e1077 - _e1075), (_e1073 - _e1071)) > 3u)) {
                                                        last_y_u002e_sroa_u002e_0_u002e_1_ = (_e1077 >> 1u);
                                                        first_y_u002e_sroa_u002e_0_u002e_2_ = (_e1075 >> 1u);
                                                        last_x_u002e_sroa_u002e_0_u002e_1_ = (_e1073 >> 1u);
                                                        first_x_u002e_sroa_u002e_0_u002e_1_ = (_e1071 >> 1u);
                                                        level_u002e_sroa_u002e_0_u002e_1_ = (_e1069 + 1u);
                                                        offset_u002e_sroa_u002e_0_u002e_1_ = ((_e1063 * _e1065) + _e1067);
                                                        height_u002e_sroa_u002e_0_u002e_1_ = ((_e1065 >> 1u) + (_e1065 & 1u));
                                                        width_u002e_sroa_u002e_0_u002e_1_ = ((_e1063 >> 1u) + (_e1063 & 1u));
                                                    } else {
                                                        last_y_u002e_sroa_u002e_0_u002e_1_ = _e1077;
                                                        first_y_u002e_sroa_u002e_0_u002e_2_ = _e1075;
                                                        last_x_u002e_sroa_u002e_0_u002e_1_ = _e1073;
                                                        first_x_u002e_sroa_u002e_0_u002e_1_ = _e1071;
                                                        level_u002e_sroa_u002e_0_u002e_1_ = _e1069;
                                                        offset_u002e_sroa_u002e_0_u002e_1_ = _e1067;
                                                        height_u002e_sroa_u002e_0_u002e_1_ = _e1065;
                                                        width_u002e_sroa_u002e_0_u002e_1_ = _e1063;
                                                    }
                                                    let _e1127 = last_y_u002e_sroa_u002e_0_u002e_1_;
                                                    out_u002e_last_y_u002e_sroa_u002e_0_u002e_1_ = _e1127;
                                                    let _e1130 = first_y_u002e_sroa_u002e_0_u002e_2_;
                                                    out_u002e_first_y_u002e_sroa_u002e_0_u002e_2_ = _e1130;
                                                    let _e1133 = last_x_u002e_sroa_u002e_0_u002e_1_;
                                                    out_u002e_last_x_u002e_sroa_u002e_0_u002e_1_ = _e1133;
                                                    let _e1136 = first_x_u002e_sroa_u002e_0_u002e_1_;
                                                    out_u002e_first_x_u002e_sroa_u002e_0_u002e_1_ = _e1136;
                                                    let _e1139 = level_u002e_sroa_u002e_0_u002e_1_;
                                                    let _e1141 = offset_u002e_sroa_u002e_0_u002e_1_;
                                                    out_u002e_offset_u002e_sroa_u002e_0_u002e_1_ = _e1141;
                                                    let _e1144 = height_u002e_sroa_u002e_0_u002e_1_;
                                                    let _e1146 = width_u002e_sroa_u002e_0_u002e_1_;
                                                    out_u002e_width_u002e_sroa_u002e_0_u002e_1_ = _e1146;
                                                    let _e1149 = (_e1079 + 1u);
                                                    if (_e1149 == 16u) {
                                                        break;
                                                    } else {
                                                        width_u002e_sroa_u002e_0_u002e_0_ = _e1146;
                                                        height_u002e_sroa_u002e_0_u002e_0_ = _e1144;
                                                        offset_u002e_sroa_u002e_0_u002e_0_ = _e1141;
                                                        level_u002e_sroa_u002e_0_u002e_0_ = _e1139;
                                                        first_x_u002e_sroa_u002e_0_u002e_0_ = _e1136;
                                                        last_x_u002e_sroa_u002e_0_u002e_0_ = _e1133;
                                                        first_y_u002e_sroa_u002e_0_u002e_0_ = _e1130;
                                                        last_y_u002e_sroa_u002e_0_u002e_0_ = _e1127;
                                                        step_u002e_sroa_u002e_0_u002e_0_ = _e1149;
                                                        continue;
                                                    }
                                                }
                                                let _e1162 = out_u002e_first_y_u002e_sroa_u002e_0_u002e_2_;
                                                let _e1164 = out_u002e_last_y_u002e_sroa_u002e_0_u002e_1_;
                                                let _e1166 = out_u002e_first_x_u002e_sroa_u002e_0_u002e_1_;
                                                let _e1168 = out_u002e_last_x_u002e_sroa_u002e_0_u002e_1_;
                                                let _e1170 = out_u002e_width_u002e_sroa_u002e_0_u002e_1_;
                                                let _e1172 = out_u002e_offset_u002e_sroa_u002e_0_u002e_1_;
                                                if (_e1162 > _e1164) {
                                                    far_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = 0f;
                                                } else {
                                                    far_u002e_sroa_u002e_0_u002e_0_ = 0f;
                                                    first_y_u002e_sroa_u002e_0_u002e_1_ = _e1162;
                                                    loop {
                                                        let _e1183 = far_u002e_sroa_u002e_0_u002e_0_;
                                                        let _e1185 = first_y_u002e_sroa_u002e_0_u002e_1_;
                                                        if (_e1166 > _e1168) {
                                                            far_u002e_sroa_u002e_0_u002e_1_u002e_lcssa = _e1183;
                                                        } else {
                                                            far_u002e_sroa_u002e_0_u002e_1_ = _e1183;
                                                            tx_u002e_sroa_u002e_0_u002e_0_ = _e1166;
                                                            loop {
                                                                let _e1192 = far_u002e_sroa_u002e_0_u002e_1_;
                                                                let _e1194 = tx_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e1195 = (((_e1185 * _e1170) + _e1172) + _e1194);
                                                                if (_e1195 < arrayLength((&storage_0_4_))) {
                                                                    let _e1199 = storage_0_4_[_e1195];
                                                                    depth_u002e_sroa_u002e_0_u002e_0_ = _e1199;
                                                                } else {
                                                                    depth_u002e_sroa_u002e_0_u002e_0_ = 300000000000000000000000000000000000000f;
                                                                }
                                                                let _e1204 = depth_u002e_sroa_u002e_0_u002e_0_;
                                                                let _e1206 = select(_e1192, _e1204, (_e1204 > _e1192));
                                                                out_u002e_b_u002e_a = _e1206;
                                                                if (_e1194 == _e1168) {
                                                                    far_u002e_sroa_u002e_0_u002e_1_u002e_lcssa = _e1206;
                                                                    break;
                                                                } else {
                                                                    far_u002e_sroa_u002e_0_u002e_1_ = _e1206;
                                                                    tx_u002e_sroa_u002e_0_u002e_0_ = (_e1194 + 1u);
                                                                    continue;
                                                                }
                                                            }
                                                        }
                                                        let _e1219 = far_u002e_sroa_u002e_0_u002e_1_u002e_lcssa;
                                                        out_u002e_far_u002e_sroa_u002e_0_u002e_1_u002e_lcssa = _e1219;
                                                        if (_e1185 == _e1164) {
                                                            far_u002e_sroa_u002e_0_u002e_0_u002e_lcssa = _e1219;
                                                            break;
                                                        } else {
                                                            far_u002e_sroa_u002e_0_u002e_0_ = _e1219;
                                                            first_y_u002e_sroa_u002e_0_u002e_1_ = (_e1185 + 1u);
                                                            continue;
                                                        }
                                                    }
                                                }
                                                let _e1230 = far_u002e_sroa_u002e_0_u002e_0_u002e_lcssa;
                                                if (_e952 > _e1230) {
                                                    let _e1236 = atomicAdd((&atomic_storage_0_7_[6u]), 1u);
                                                    if (_e1236 < arrayLength((&storage_0_6_))) {
                                                    } else {
                                                        return;
                                                    }
                                                    storage_0_6_[_e1236] = _e14;
                                                } else {
                                                    let _e1246 = atomicAdd((&atomic_storage_0_7_[1u]), 1u);
                                                    if (_e1246 < arrayLength((&storage_0_5_))) {
                                                    } else {
                                                        return;
                                                    }
                                                    storage_0_5_[_e1246] = _e14;
                                                }
                                            }
                                        } else {
                                            let _e1256 = atomicAdd((&atomic_storage_0_7_[1u]), 1u);
                                            if (_e1256 < arrayLength((&storage_0_5_))) {
                                            } else {
                                                return;
                                            }
                                            storage_0_5_[_e1256] = _e14;
                                        }
                                    } else {
                                        let _e1266 = atomicAdd((&atomic_storage_0_7_[1u]), 1u);
                                        if (_e1266 < arrayLength((&storage_0_5_))) {
                                        } else {
                                            return;
                                        }
                                        storage_0_5_[_e1266] = _e14;
                                    }
                                } else {
                                    let _e1276 = atomicAdd((&atomic_storage_0_7_[1u]), 1u);
                                    if (_e1276 < arrayLength((&storage_0_5_))) {
                                    } else {
                                        return;
                                    }
                                    storage_0_5_[_e1276] = _e14;
                                }
                            } else {
                                let _e1286 = atomicAdd((&atomic_storage_0_7_[1u]), 1u);
                                if (_e1286 < arrayLength((&storage_0_5_))) {
                                } else {
                                    return;
                                }
                                storage_0_5_[_e1286] = _e14;
                            }
                        } else {
                            let _e1296 = atomicAdd((&atomic_storage_0_7_[1u]), 1u);
                            if (_e1296 < arrayLength((&storage_0_5_))) {
                            } else {
                                return;
                            }
                            storage_0_5_[_e1296] = _e14;
                        }
                    } else {
                        let _e1306 = atomicAdd((&atomic_storage_0_7_[1u]), 1u);
                        if (_e1306 < arrayLength((&storage_0_5_))) {
                        } else {
                            return;
                        }
                        storage_0_5_[_e1306] = _e14;
                    }
                } else {
                    let _e1316 = atomicAdd((&atomic_storage_0_7_[1u]), 1u);
                    if (_e1316 < arrayLength((&storage_0_5_))) {
                    } else {
                        return;
                    }
                    storage_0_5_[_e1316] = _e14;
                }
            } else {
                let _e1326 = atomicAdd((&atomic_storage_0_7_[1u]), 1u);
                if (_e1326 < arrayLength((&storage_0_5_))) {
                } else {
                    return;
                }
                storage_0_5_[_e1326] = _e14;
            }
        }
    }
    return;
}

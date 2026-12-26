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
    var far_u002e_sroa_u002e_0_u002e_1_: f32;
    var far_u002e_sroa_u002e_0_u002e_1_u002e_lcssa: f32;
    var far_u002e_sroa_u002e_0_u002e_2_: f32;
    var far_u002e_sroa_u002e_0_u002e_2_u002e_lcssa: f32;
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
    var near_max_u002e_sroa_u002e_0_u002e_8_: f32;
    var offset_u002e_sroa_u002e_0_u002e_0_: u32;
    var offset_u002e_sroa_u002e_0_u002e_1_: u32;
    var out_u002e_0_u002e_sroa_u002e_0_u002e_0_: f32;
    var out_u002e_far_u002e_sroa_u002e_0_u002e_2_u002e_lcssa: f32;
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
        if ((_e100 & 65535u) == 0u) {
            let _e109 = atomicAdd((&atomic_storage_0_7_[1u]), 1u);
            if (_e109 < arrayLength((&storage_0_5_))) {
            } else {
                return;
            }
            storage_0_5_[_e109] = _e14;
        } else {
            let _e115 = (_e74 - _e69);
            let _e116 = (_e74 + _e69);
            let _e117 = (_e79 - _e69);
            let _e118 = (_e79 + _e69);
            let _e119 = (_e84 - _e69);
            let _e120 = (_e69 + _e84);
            let _e124 = uniform_struct_0_0_.f0_.w;
            let _e129 = uniform_struct_0_0_.f1_.w;
            let _e135 = uniform_struct_0_0_.f2_.w;
            let _e141 = uniform_struct_0_0_.f3_.w;
            let _e142 = (_e141 + (((_e115 * _e124) + (_e117 * _e129)) + (_e119 * _e135)));
            if (_e142 > 0.000001f) {
                let _e148 = uniform_struct_0_0_.f0_.x;
                let _e152 = uniform_struct_0_0_.f1_.x;
                let _e156 = uniform_struct_0_0_.f2_.x;
                let _e160 = uniform_struct_0_0_.f3_.x;
                let _e164 = uniform_struct_0_0_.f0_.y;
                let _e168 = uniform_struct_0_0_.f1_.y;
                let _e172 = uniform_struct_0_0_.f2_.y;
                let _e176 = uniform_struct_0_0_.f3_.y;
                let _e180 = uniform_struct_0_0_.f0_.z;
                let _e184 = uniform_struct_0_0_.f1_.z;
                let _e188 = uniform_struct_0_0_.f2_.z;
                let _e192 = uniform_struct_0_0_.f3_.z;
                let _e196 = uniform_struct_0_0_.f0_.w;
                let _e201 = uniform_struct_0_0_.f1_.w;
                let _e207 = uniform_struct_0_0_.f2_.w;
                let _e213 = uniform_struct_0_0_.f3_.w;
                let _e214 = (_e213 + (((_e116 * _e196) + (_e117 * _e201)) + (_e119 * _e207)));
                if (_e214 > 0.000001f) {
                    let _e220 = uniform_struct_0_0_.f0_.x;
                    let _e224 = uniform_struct_0_0_.f1_.x;
                    let _e228 = uniform_struct_0_0_.f2_.x;
                    let _e232 = uniform_struct_0_0_.f3_.x;
                    let _e236 = uniform_struct_0_0_.f0_.y;
                    let _e240 = uniform_struct_0_0_.f1_.y;
                    let _e244 = uniform_struct_0_0_.f2_.y;
                    let _e248 = uniform_struct_0_0_.f3_.y;
                    let _e252 = uniform_struct_0_0_.f0_.z;
                    let _e256 = uniform_struct_0_0_.f1_.z;
                    let _e260 = uniform_struct_0_0_.f2_.z;
                    let _e264 = uniform_struct_0_0_.f3_.z;
                    let _e268 = uniform_struct_0_0_.f0_.w;
                    let _e273 = uniform_struct_0_0_.f1_.w;
                    let _e279 = uniform_struct_0_0_.f2_.w;
                    let _e285 = uniform_struct_0_0_.f3_.w;
                    let _e286 = (_e285 + (((_e115 * _e268) + (_e118 * _e273)) + (_e119 * _e279)));
                    if (_e286 > 0.000001f) {
                        let _e292 = uniform_struct_0_0_.f0_.x;
                        let _e296 = uniform_struct_0_0_.f1_.x;
                        let _e300 = uniform_struct_0_0_.f2_.x;
                        let _e304 = uniform_struct_0_0_.f3_.x;
                        let _e308 = uniform_struct_0_0_.f0_.y;
                        let _e312 = uniform_struct_0_0_.f1_.y;
                        let _e316 = uniform_struct_0_0_.f2_.y;
                        let _e320 = uniform_struct_0_0_.f3_.y;
                        let _e324 = uniform_struct_0_0_.f0_.z;
                        let _e328 = uniform_struct_0_0_.f1_.z;
                        let _e332 = uniform_struct_0_0_.f2_.z;
                        let _e336 = uniform_struct_0_0_.f3_.z;
                        let _e340 = uniform_struct_0_0_.f0_.w;
                        let _e345 = uniform_struct_0_0_.f1_.w;
                        let _e351 = uniform_struct_0_0_.f2_.w;
                        let _e357 = uniform_struct_0_0_.f3_.w;
                        let _e358 = (_e357 + (((_e116 * _e340) + (_e118 * _e345)) + (_e119 * _e351)));
                        if (_e358 > 0.000001f) {
                            let _e364 = uniform_struct_0_0_.f0_.x;
                            let _e368 = uniform_struct_0_0_.f1_.x;
                            let _e372 = uniform_struct_0_0_.f2_.x;
                            let _e376 = uniform_struct_0_0_.f3_.x;
                            let _e380 = uniform_struct_0_0_.f0_.y;
                            let _e384 = uniform_struct_0_0_.f1_.y;
                            let _e388 = uniform_struct_0_0_.f2_.y;
                            let _e392 = uniform_struct_0_0_.f3_.y;
                            let _e396 = uniform_struct_0_0_.f0_.z;
                            let _e400 = uniform_struct_0_0_.f1_.z;
                            let _e404 = uniform_struct_0_0_.f2_.z;
                            let _e408 = uniform_struct_0_0_.f3_.z;
                            let _e412 = uniform_struct_0_0_.f0_.w;
                            let _e417 = uniform_struct_0_0_.f1_.w;
                            let _e423 = uniform_struct_0_0_.f2_.w;
                            let _e429 = uniform_struct_0_0_.f3_.w;
                            let _e430 = (_e429 + (((_e115 * _e412) + (_e117 * _e417)) + (_e120 * _e423)));
                            if (_e430 > 0.000001f) {
                                let _e436 = uniform_struct_0_0_.f0_.x;
                                let _e440 = uniform_struct_0_0_.f1_.x;
                                let _e444 = uniform_struct_0_0_.f2_.x;
                                let _e448 = uniform_struct_0_0_.f3_.x;
                                let _e452 = uniform_struct_0_0_.f0_.y;
                                let _e456 = uniform_struct_0_0_.f1_.y;
                                let _e460 = uniform_struct_0_0_.f2_.y;
                                let _e464 = uniform_struct_0_0_.f3_.y;
                                let _e468 = uniform_struct_0_0_.f0_.z;
                                let _e472 = uniform_struct_0_0_.f1_.z;
                                let _e476 = uniform_struct_0_0_.f2_.z;
                                let _e480 = uniform_struct_0_0_.f3_.z;
                                let _e484 = uniform_struct_0_0_.f0_.w;
                                let _e489 = uniform_struct_0_0_.f1_.w;
                                let _e495 = uniform_struct_0_0_.f2_.w;
                                let _e501 = uniform_struct_0_0_.f3_.w;
                                let _e502 = (_e501 + (((_e116 * _e484) + (_e117 * _e489)) + (_e120 * _e495)));
                                if (_e502 > 0.000001f) {
                                    let _e508 = uniform_struct_0_0_.f0_.x;
                                    let _e512 = uniform_struct_0_0_.f1_.x;
                                    let _e516 = uniform_struct_0_0_.f2_.x;
                                    let _e520 = uniform_struct_0_0_.f3_.x;
                                    let _e524 = uniform_struct_0_0_.f0_.y;
                                    let _e528 = uniform_struct_0_0_.f1_.y;
                                    let _e532 = uniform_struct_0_0_.f2_.y;
                                    let _e536 = uniform_struct_0_0_.f3_.y;
                                    let _e540 = uniform_struct_0_0_.f0_.z;
                                    let _e544 = uniform_struct_0_0_.f1_.z;
                                    let _e548 = uniform_struct_0_0_.f2_.z;
                                    let _e552 = uniform_struct_0_0_.f3_.z;
                                    let _e556 = uniform_struct_0_0_.f0_.w;
                                    let _e561 = uniform_struct_0_0_.f1_.w;
                                    let _e567 = uniform_struct_0_0_.f2_.w;
                                    let _e573 = uniform_struct_0_0_.f3_.w;
                                    let _e574 = (_e573 + (((_e115 * _e556) + (_e118 * _e561)) + (_e120 * _e567)));
                                    if (_e574 > 0.000001f) {
                                        let _e580 = uniform_struct_0_0_.f0_.x;
                                        let _e584 = uniform_struct_0_0_.f1_.x;
                                        let _e588 = uniform_struct_0_0_.f2_.x;
                                        let _e592 = uniform_struct_0_0_.f3_.x;
                                        let _e596 = uniform_struct_0_0_.f0_.y;
                                        let _e600 = uniform_struct_0_0_.f1_.y;
                                        let _e604 = uniform_struct_0_0_.f2_.y;
                                        let _e608 = uniform_struct_0_0_.f3_.y;
                                        let _e612 = uniform_struct_0_0_.f0_.z;
                                        let _e616 = uniform_struct_0_0_.f1_.z;
                                        let _e620 = uniform_struct_0_0_.f2_.z;
                                        let _e624 = uniform_struct_0_0_.f3_.z;
                                        let _e628 = uniform_struct_0_0_.f0_.w;
                                        let _e633 = uniform_struct_0_0_.f1_.w;
                                        let _e639 = uniform_struct_0_0_.f2_.w;
                                        let _e645 = uniform_struct_0_0_.f3_.w;
                                        let _e646 = (_e645 + (((_e116 * _e628) + (_e118 * _e633)) + (_e120 * _e639)));
                                        if (_e646 > 0.000001f) {
                                            let _e655 = ((_e624 + (((_e115 * _e612) + (_e118 * _e616)) + (_e120 * _e620))) / _e574);
                                            let _e662 = ((_e552 + (((_e116 * _e540) + (_e117 * _e544)) + (_e120 * _e548))) / _e502);
                                            let _e669 = ((_e480 + (((_e115 * _e468) + (_e117 * _e472)) + (_e120 * _e476))) / _e430);
                                            let _e676 = ((_e408 + (((_e116 * _e396) + (_e118 * _e400)) + (_e119 * _e404))) / _e358);
                                            let _e683 = ((_e336 + (((_e115 * _e324) + (_e118 * _e328)) + (_e119 * _e332))) / _e286);
                                            let _e690 = ((_e264 + (((_e116 * _e252) + (_e117 * _e256)) + (_e119 * _e260))) / _e214);
                                            let _e697 = ((_e192 + (((_e115 * _e180) + (_e117 * _e184)) + (_e119 * _e188))) / _e142);
                                            let _e704 = ((_e608 + (((_e115 * _e596) + (_e118 * _e600)) + (_e120 * _e604))) / _e574);
                                            let _e711 = ((_e536 + (((_e116 * _e524) + (_e117 * _e528)) + (_e120 * _e532))) / _e502);
                                            let _e718 = ((_e464 + (((_e115 * _e452) + (_e117 * _e456)) + (_e120 * _e460))) / _e430);
                                            let _e725 = ((_e392 + (((_e116 * _e380) + (_e118 * _e384)) + (_e119 * _e388))) / _e358);
                                            let _e732 = ((_e320 + (((_e115 * _e308) + (_e118 * _e312)) + (_e119 * _e316))) / _e286);
                                            let _e739 = ((_e248 + (((_e116 * _e236) + (_e117 * _e240)) + (_e119 * _e244))) / _e214);
                                            let _e746 = ((_e176 + (((_e115 * _e164) + (_e117 * _e168)) + (_e119 * _e172))) / _e142);
                                            let _e750 = select(-3e38f, _e746, (_e746 > -3e38f));
                                            let _e752 = select(_e750, _e739, (_e739 > _e750));
                                            let _e754 = select(_e752, _e732, (_e732 > _e752));
                                            let _e756 = select(_e754, _e725, (_e725 > _e754));
                                            let _e758 = select(_e756, _e718, (_e718 > _e756));
                                            let _e760 = select(_e758, _e711, (_e711 > _e758));
                                            let _e762 = select(_e760, _e704, (_e704 > _e760));
                                            let _e766 = select(3e38f, _e746, (_e746 < 3e38f));
                                            let _e768 = select(_e766, _e739, (_e739 < _e766));
                                            let _e770 = select(_e768, _e732, (_e732 < _e768));
                                            let _e772 = select(_e770, _e725, (_e725 < _e770));
                                            let _e774 = select(_e772, _e718, (_e718 < _e772));
                                            let _e776 = select(_e774, _e711, (_e711 < _e774));
                                            let _e778 = select(_e776, _e704, (_e704 < _e776));
                                            let _e785 = ((_e592 + (((_e115 * _e580) + (_e118 * _e584)) + (_e120 * _e588))) / _e574);
                                            let _e792 = ((_e520 + (((_e116 * _e508) + (_e117 * _e512)) + (_e120 * _e516))) / _e502);
                                            let _e799 = ((_e448 + (((_e115 * _e436) + (_e117 * _e440)) + (_e120 * _e444))) / _e430);
                                            let _e806 = ((_e376 + (((_e116 * _e364) + (_e118 * _e368)) + (_e119 * _e372))) / _e358);
                                            let _e813 = ((_e304 + (((_e115 * _e292) + (_e118 * _e296)) + (_e119 * _e300))) / _e286);
                                            let _e820 = ((_e232 + (((_e116 * _e220) + (_e117 * _e224)) + (_e119 * _e228))) / _e214);
                                            let _e827 = ((_e160 + (((_e115 * _e148) + (_e117 * _e152)) + (_e119 * _e156))) / _e142);
                                            let _e831 = select(-3e38f, _e827, (_e827 > -3e38f));
                                            let _e833 = select(_e831, _e820, (_e820 > _e831));
                                            let _e835 = select(_e833, _e813, (_e813 > _e833));
                                            let _e837 = select(_e835, _e806, (_e806 > _e835));
                                            let _e839 = select(_e837, _e799, (_e799 > _e837));
                                            let _e841 = select(_e839, _e792, (_e792 > _e839));
                                            let _e843 = select(_e841, _e785, (_e785 > _e841));
                                            let _e847 = select(3e38f, _e827, (_e827 < 3e38f));
                                            let _e849 = select(_e847, _e820, (_e820 < _e847));
                                            let _e851 = select(_e849, _e813, (_e813 < _e849));
                                            let _e853 = select(_e851, _e806, (_e806 < _e851));
                                            let _e855 = select(_e853, _e799, (_e799 < _e853));
                                            let _e857 = select(_e855, _e792, (_e792 < _e855));
                                            let _e859 = select(_e857, _e785, (_e785 < _e857));
                                            let _e863 = uniform_struct_0_0_.f0_.x;
                                            let _e868 = uniform_struct_0_0_.f1_.x;
                                            let _e874 = uniform_struct_0_0_.f2_.x;
                                            let _e880 = uniform_struct_0_0_.f3_.x;
                                            let _e882 = ((_e880 + (((_e116 * _e863) + (_e118 * _e868)) + (_e120 * _e874))) / _e646);
                                            let _e886 = uniform_struct_0_0_.f0_.y;
                                            let _e891 = uniform_struct_0_0_.f1_.y;
                                            let _e897 = uniform_struct_0_0_.f2_.y;
                                            let _e903 = uniform_struct_0_0_.f3_.y;
                                            let _e905 = ((_e903 + (((_e116 * _e886) + (_e118 * _e891)) + (_e120 * _e897))) / _e646);
                                            let _e909 = uniform_struct_0_0_.f0_.z;
                                            let _e914 = uniform_struct_0_0_.f1_.z;
                                            let _e920 = uniform_struct_0_0_.f2_.z;
                                            let _e926 = uniform_struct_0_0_.f3_.z;
                                            let _e928 = ((_e926 + (((_e116 * _e909) + (_e118 * _e914)) + (_e120 * _e920))) / _e646);
                                            let _e930 = select(_e859, _e882, (_e882 < _e859));
                                            let _e932 = select(_e843, _e882, (_e882 > _e843));
                                            let _e934 = select(_e778, _e905, (_e905 < _e778));
                                            let _e936 = select(_e762, _e905, (_e905 > _e762));
                                            let _e939 = uniform_struct_0_0_.f6_;
                                            let _e943 = ((_e939 & 65536u) == 0u);
                                            if _e943 {
                                                let _e947 = select(3e38f, _e697, (_e697 < 3e38f));
                                                let _e949 = select(_e947, _e690, (_e690 < _e947));
                                                let _e951 = select(_e949, _e683, (_e683 < _e949));
                                                let _e953 = select(_e951, _e676, (_e676 < _e951));
                                                let _e955 = select(_e953, _e669, (_e669 < _e953));
                                                let _e957 = select(_e955, _e662, (_e662 < _e955));
                                                let _e959 = select(_e957, _e655, (_e655 < _e957));
                                                let _e961 = select(_e959, _e928, (_e928 < _e959));
                                                if (_e961 < 0f) {
                                                    let _e968 = atomicAdd((&atomic_storage_0_7_[1u]), 1u);
                                                    if (_e968 < arrayLength((&storage_0_5_))) {
                                                    } else {
                                                        return;
                                                    }
                                                    storage_0_5_[_e968] = _e14;
                                                } else {
                                                    near_max_u002e_sroa_u002e_0_u002e_8_ = _e961;
                                                    let _e976 = near_max_u002e_sroa_u002e_0_u002e_8_;
                                                    if select((_e934 > _e936), true, (_e930 > _e932)) {
                                                        let _e985 = atomicAdd((&atomic_storage_0_7_[1u]), 1u);
                                                        if (_e985 < arrayLength((&storage_0_5_))) {
                                                        } else {
                                                            return;
                                                        }
                                                        storage_0_5_[_e985] = _e14;
                                                    } else {
                                                        let _e993 = uniform_struct_0_0_.f4_;
                                                        let _e994 = f32(_e993);
                                                        let _e997 = uniform_struct_0_0_.f5_;
                                                        let _e998 = f32(_e997);
                                                        let _e1008 = (_e994 + -1f);
                                                        let _e1032 = (_e998 + -1f);
                                                        let _e1049 = uniform_struct_0_0_.f6_;
                                                        let _e1054 = uniform_struct_0_0_.f4_;
                                                        let _e1060 = uniform_struct_0_0_.f5_;
                                                        width_u002e_sroa_u002e_0_u002e_0_ = (_e1054 - (_e1054 >> 1u));
                                                        height_u002e_sroa_u002e_0_u002e_0_ = (_e1060 - (_e1060 >> 1u));
                                                        offset_u002e_sroa_u002e_0_u002e_0_ = 0u;
                                                        level_u002e_sroa_u002e_0_u002e_0_ = 1u;
                                                        first_x_u002e_sroa_u002e_0_u002e_0_ = (u32(clamp((floor((((_e930 * 0.5f) + 0.5f) * _e994)) + -1f), 0f, _e1008)) >> 1u);
                                                        last_x_u002e_sroa_u002e_0_u002e_0_ = (u32(clamp((floor((((_e932 * 0.5f) + 0.5f) * _e994)) + 1f), 0f, _e1008)) >> 1u);
                                                        first_y_u002e_sroa_u002e_0_u002e_0_ = (u32(clamp((floor(((0.5f - (_e936 * 0.5f)) * _e998)) + -1f), 0f, _e1032)) >> 1u);
                                                        last_y_u002e_sroa_u002e_0_u002e_0_ = (u32(clamp((floor(((0.5f - (_e934 * 0.5f)) * _e998)) + 1f), 0f, _e1032)) >> 1u);
                                                        step_u002e_sroa_u002e_0_u002e_0_ = 0u;
                                                        loop {
                                                            let _e1085 = width_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e1087 = height_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e1089 = offset_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e1091 = level_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e1093 = first_x_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e1095 = last_x_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e1097 = first_y_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e1099 = last_y_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e1101 = step_u002e_sroa_u002e_0_u002e_0_;
                                                            if select(false, (_e1091 < (_e1049 & 65535u)), (max((_e1099 - _e1097), (_e1095 - _e1093)) > 3u)) {
                                                                last_y_u002e_sroa_u002e_0_u002e_1_ = (_e1099 >> 1u);
                                                                first_y_u002e_sroa_u002e_0_u002e_2_ = (_e1097 >> 1u);
                                                                last_x_u002e_sroa_u002e_0_u002e_1_ = (_e1095 >> 1u);
                                                                first_x_u002e_sroa_u002e_0_u002e_1_ = (_e1093 >> 1u);
                                                                level_u002e_sroa_u002e_0_u002e_1_ = (_e1091 + 1u);
                                                                offset_u002e_sroa_u002e_0_u002e_1_ = ((_e1085 * _e1087) + _e1089);
                                                                height_u002e_sroa_u002e_0_u002e_1_ = ((_e1087 >> 1u) + (_e1087 & 1u));
                                                                width_u002e_sroa_u002e_0_u002e_1_ = ((_e1085 >> 1u) + (_e1085 & 1u));
                                                            } else {
                                                                last_y_u002e_sroa_u002e_0_u002e_1_ = _e1099;
                                                                first_y_u002e_sroa_u002e_0_u002e_2_ = _e1097;
                                                                last_x_u002e_sroa_u002e_0_u002e_1_ = _e1095;
                                                                first_x_u002e_sroa_u002e_0_u002e_1_ = _e1093;
                                                                level_u002e_sroa_u002e_0_u002e_1_ = _e1091;
                                                                offset_u002e_sroa_u002e_0_u002e_1_ = _e1089;
                                                                height_u002e_sroa_u002e_0_u002e_1_ = _e1087;
                                                                width_u002e_sroa_u002e_0_u002e_1_ = _e1085;
                                                            }
                                                            let _e1149 = last_y_u002e_sroa_u002e_0_u002e_1_;
                                                            out_u002e_last_y_u002e_sroa_u002e_0_u002e_1_ = _e1149;
                                                            let _e1152 = first_y_u002e_sroa_u002e_0_u002e_2_;
                                                            out_u002e_first_y_u002e_sroa_u002e_0_u002e_2_ = _e1152;
                                                            let _e1155 = last_x_u002e_sroa_u002e_0_u002e_1_;
                                                            out_u002e_last_x_u002e_sroa_u002e_0_u002e_1_ = _e1155;
                                                            let _e1158 = first_x_u002e_sroa_u002e_0_u002e_1_;
                                                            out_u002e_first_x_u002e_sroa_u002e_0_u002e_1_ = _e1158;
                                                            let _e1161 = level_u002e_sroa_u002e_0_u002e_1_;
                                                            let _e1163 = offset_u002e_sroa_u002e_0_u002e_1_;
                                                            out_u002e_offset_u002e_sroa_u002e_0_u002e_1_ = _e1163;
                                                            let _e1166 = height_u002e_sroa_u002e_0_u002e_1_;
                                                            let _e1168 = width_u002e_sroa_u002e_0_u002e_1_;
                                                            out_u002e_width_u002e_sroa_u002e_0_u002e_1_ = _e1168;
                                                            let _e1171 = (_e1101 + 1u);
                                                            if (_e1171 == 16u) {
                                                                break;
                                                            } else {
                                                                width_u002e_sroa_u002e_0_u002e_0_ = _e1168;
                                                                height_u002e_sroa_u002e_0_u002e_0_ = _e1166;
                                                                offset_u002e_sroa_u002e_0_u002e_0_ = _e1163;
                                                                level_u002e_sroa_u002e_0_u002e_0_ = _e1161;
                                                                first_x_u002e_sroa_u002e_0_u002e_0_ = _e1158;
                                                                last_x_u002e_sroa_u002e_0_u002e_0_ = _e1155;
                                                                first_y_u002e_sroa_u002e_0_u002e_0_ = _e1152;
                                                                last_y_u002e_sroa_u002e_0_u002e_0_ = _e1149;
                                                                step_u002e_sroa_u002e_0_u002e_0_ = _e1171;
                                                                continue;
                                                            }
                                                        }
                                                        let _e1184 = out_u002e_first_y_u002e_sroa_u002e_0_u002e_2_;
                                                        let _e1186 = out_u002e_last_y_u002e_sroa_u002e_0_u002e_1_;
                                                        let _e1188 = out_u002e_first_x_u002e_sroa_u002e_0_u002e_1_;
                                                        let _e1190 = out_u002e_last_x_u002e_sroa_u002e_0_u002e_1_;
                                                        let _e1192 = out_u002e_width_u002e_sroa_u002e_0_u002e_1_;
                                                        let _e1194 = out_u002e_offset_u002e_sroa_u002e_0_u002e_1_;
                                                        let _e1199 = uniform_struct_0_0_.f6_;
                                                        let _e1203 = ((_e1199 & 65536u) == 0u);
                                                        let _e1206 = select(3e38f, 0f, _e1203);
                                                        if (_e1184 > _e1186) {
                                                            far_u002e_sroa_u002e_0_u002e_1_u002e_lcssa = _e1206;
                                                        } else {
                                                            far_u002e_sroa_u002e_0_u002e_1_ = _e1206;
                                                            first_y_u002e_sroa_u002e_0_u002e_1_ = _e1184;
                                                            loop {
                                                                let _e1216 = far_u002e_sroa_u002e_0_u002e_1_;
                                                                let _e1218 = first_y_u002e_sroa_u002e_0_u002e_1_;
                                                                if (_e1188 > _e1190) {
                                                                    far_u002e_sroa_u002e_0_u002e_2_u002e_lcssa = _e1216;
                                                                } else {
                                                                    far_u002e_sroa_u002e_0_u002e_2_ = _e1216;
                                                                    tx_u002e_sroa_u002e_0_u002e_0_ = _e1188;
                                                                    loop {
                                                                        let _e1225 = far_u002e_sroa_u002e_0_u002e_2_;
                                                                        let _e1227 = tx_u002e_sroa_u002e_0_u002e_0_;
                                                                        let _e1228 = (((_e1218 * _e1192) + _e1194) + _e1227);
                                                                        if (_e1228 < arrayLength((&storage_0_4_))) {
                                                                            let _e1232 = storage_0_4_[_e1228];
                                                                            depth_u002e_sroa_u002e_0_u002e_0_ = _e1232;
                                                                        } else {
                                                                            depth_u002e_sroa_u002e_0_u002e_0_ = select(0f, 3e38f, _e1203);
                                                                        }
                                                                        let _e1236 = depth_u002e_sroa_u002e_0_u002e_0_;
                                                                        let _e1241 = select(select(_e1225, _e1236, (_e1236 < _e1225)), select(_e1225, _e1236, (_e1236 > _e1225)), _e1203);
                                                                        out_u002e_0_u002e_sroa_u002e_0_u002e_0_ = _e1241;
                                                                        if (_e1227 == _e1190) {
                                                                            far_u002e_sroa_u002e_0_u002e_2_u002e_lcssa = _e1241;
                                                                            break;
                                                                        } else {
                                                                            far_u002e_sroa_u002e_0_u002e_2_ = _e1241;
                                                                            tx_u002e_sroa_u002e_0_u002e_0_ = (_e1227 + 1u);
                                                                            continue;
                                                                        }
                                                                    }
                                                                }
                                                                let _e1254 = far_u002e_sroa_u002e_0_u002e_2_u002e_lcssa;
                                                                out_u002e_far_u002e_sroa_u002e_0_u002e_2_u002e_lcssa = _e1254;
                                                                if (_e1218 == _e1186) {
                                                                    far_u002e_sroa_u002e_0_u002e_1_u002e_lcssa = _e1254;
                                                                    break;
                                                                } else {
                                                                    far_u002e_sroa_u002e_0_u002e_1_ = _e1254;
                                                                    first_y_u002e_sroa_u002e_0_u002e_1_ = (_e1218 + 1u);
                                                                    continue;
                                                                }
                                                            }
                                                        }
                                                        let _e1265 = far_u002e_sroa_u002e_0_u002e_1_u002e_lcssa;
                                                        if select((_e976 < _e1265), (_e976 > _e1265), _e943) {
                                                            let _e1273 = atomicAdd((&atomic_storage_0_7_[6u]), 1u);
                                                            if (_e1273 < arrayLength((&storage_0_6_))) {
                                                            } else {
                                                                return;
                                                            }
                                                            storage_0_6_[_e1273] = _e14;
                                                        } else {
                                                            let _e1283 = atomicAdd((&atomic_storage_0_7_[1u]), 1u);
                                                            if (_e1283 < arrayLength((&storage_0_5_))) {
                                                            } else {
                                                                return;
                                                            }
                                                            storage_0_5_[_e1283] = _e14;
                                                        }
                                                    }
                                                }
                                            } else {
                                                let _e1292 = select(-3e38f, _e697, (_e697 > -3e38f));
                                                let _e1294 = select(_e1292, _e690, (_e690 > _e1292));
                                                let _e1296 = select(_e1294, _e683, (_e683 > _e1294));
                                                let _e1298 = select(_e1296, _e676, (_e676 > _e1296));
                                                let _e1300 = select(_e1298, _e669, (_e669 > _e1298));
                                                let _e1302 = select(_e1300, _e662, (_e662 > _e1300));
                                                let _e1304 = select(_e1302, _e655, (_e655 > _e1302));
                                                let _e1306 = select(_e1304, _e928, (_e928 > _e1304));
                                                if (_e1306 > 1f) {
                                                    let _e1313 = atomicAdd((&atomic_storage_0_7_[1u]), 1u);
                                                    if (_e1313 < arrayLength((&storage_0_5_))) {
                                                    } else {
                                                        return;
                                                    }
                                                    storage_0_5_[_e1313] = _e14;
                                                } else {
                                                    near_max_u002e_sroa_u002e_0_u002e_8_ = _e1306;
                                                    let _e1321 = near_max_u002e_sroa_u002e_0_u002e_8_;
                                                    if select((_e934 > _e936), true, (_e930 > _e932)) {
                                                        let _e1330 = atomicAdd((&atomic_storage_0_7_[1u]), 1u);
                                                        if (_e1330 < arrayLength((&storage_0_5_))) {
                                                        } else {
                                                            return;
                                                        }
                                                        storage_0_5_[_e1330] = _e14;
                                                    } else {
                                                        let _e1338 = uniform_struct_0_0_.f4_;
                                                        let _e1339 = f32(_e1338);
                                                        let _e1342 = uniform_struct_0_0_.f5_;
                                                        let _e1343 = f32(_e1342);
                                                        let _e1353 = (_e1339 + -1f);
                                                        let _e1377 = (_e1343 + -1f);
                                                        let _e1394 = uniform_struct_0_0_.f6_;
                                                        let _e1399 = uniform_struct_0_0_.f4_;
                                                        let _e1405 = uniform_struct_0_0_.f5_;
                                                        width_u002e_sroa_u002e_0_u002e_0_ = (_e1399 - (_e1399 >> 1u));
                                                        height_u002e_sroa_u002e_0_u002e_0_ = (_e1405 - (_e1405 >> 1u));
                                                        offset_u002e_sroa_u002e_0_u002e_0_ = 0u;
                                                        level_u002e_sroa_u002e_0_u002e_0_ = 1u;
                                                        first_x_u002e_sroa_u002e_0_u002e_0_ = (u32(clamp((floor((((_e930 * 0.5f) + 0.5f) * _e1339)) + -1f), 0f, _e1353)) >> 1u);
                                                        last_x_u002e_sroa_u002e_0_u002e_0_ = (u32(clamp((floor((((_e932 * 0.5f) + 0.5f) * _e1339)) + 1f), 0f, _e1353)) >> 1u);
                                                        first_y_u002e_sroa_u002e_0_u002e_0_ = (u32(clamp((floor(((0.5f - (_e936 * 0.5f)) * _e1343)) + -1f), 0f, _e1377)) >> 1u);
                                                        last_y_u002e_sroa_u002e_0_u002e_0_ = (u32(clamp((floor(((0.5f - (_e934 * 0.5f)) * _e1343)) + 1f), 0f, _e1377)) >> 1u);
                                                        step_u002e_sroa_u002e_0_u002e_0_ = 0u;
                                                        loop {
                                                            let _e1430 = width_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e1432 = height_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e1434 = offset_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e1436 = level_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e1438 = first_x_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e1440 = last_x_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e1442 = first_y_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e1444 = last_y_u002e_sroa_u002e_0_u002e_0_;
                                                            let _e1446 = step_u002e_sroa_u002e_0_u002e_0_;
                                                            if select(false, (_e1436 < (_e1394 & 65535u)), (max((_e1444 - _e1442), (_e1440 - _e1438)) > 3u)) {
                                                                last_y_u002e_sroa_u002e_0_u002e_1_ = (_e1444 >> 1u);
                                                                first_y_u002e_sroa_u002e_0_u002e_2_ = (_e1442 >> 1u);
                                                                last_x_u002e_sroa_u002e_0_u002e_1_ = (_e1440 >> 1u);
                                                                first_x_u002e_sroa_u002e_0_u002e_1_ = (_e1438 >> 1u);
                                                                level_u002e_sroa_u002e_0_u002e_1_ = (_e1436 + 1u);
                                                                offset_u002e_sroa_u002e_0_u002e_1_ = ((_e1430 * _e1432) + _e1434);
                                                                height_u002e_sroa_u002e_0_u002e_1_ = ((_e1432 >> 1u) + (_e1432 & 1u));
                                                                width_u002e_sroa_u002e_0_u002e_1_ = ((_e1430 >> 1u) + (_e1430 & 1u));
                                                            } else {
                                                                last_y_u002e_sroa_u002e_0_u002e_1_ = _e1444;
                                                                first_y_u002e_sroa_u002e_0_u002e_2_ = _e1442;
                                                                last_x_u002e_sroa_u002e_0_u002e_1_ = _e1440;
                                                                first_x_u002e_sroa_u002e_0_u002e_1_ = _e1438;
                                                                level_u002e_sroa_u002e_0_u002e_1_ = _e1436;
                                                                offset_u002e_sroa_u002e_0_u002e_1_ = _e1434;
                                                                height_u002e_sroa_u002e_0_u002e_1_ = _e1432;
                                                                width_u002e_sroa_u002e_0_u002e_1_ = _e1430;
                                                            }
                                                            let _e1494 = last_y_u002e_sroa_u002e_0_u002e_1_;
                                                            out_u002e_last_y_u002e_sroa_u002e_0_u002e_1_ = _e1494;
                                                            let _e1497 = first_y_u002e_sroa_u002e_0_u002e_2_;
                                                            out_u002e_first_y_u002e_sroa_u002e_0_u002e_2_ = _e1497;
                                                            let _e1500 = last_x_u002e_sroa_u002e_0_u002e_1_;
                                                            out_u002e_last_x_u002e_sroa_u002e_0_u002e_1_ = _e1500;
                                                            let _e1503 = first_x_u002e_sroa_u002e_0_u002e_1_;
                                                            out_u002e_first_x_u002e_sroa_u002e_0_u002e_1_ = _e1503;
                                                            let _e1506 = level_u002e_sroa_u002e_0_u002e_1_;
                                                            let _e1508 = offset_u002e_sroa_u002e_0_u002e_1_;
                                                            out_u002e_offset_u002e_sroa_u002e_0_u002e_1_ = _e1508;
                                                            let _e1511 = height_u002e_sroa_u002e_0_u002e_1_;
                                                            let _e1513 = width_u002e_sroa_u002e_0_u002e_1_;
                                                            out_u002e_width_u002e_sroa_u002e_0_u002e_1_ = _e1513;
                                                            let _e1516 = (_e1446 + 1u);
                                                            if (_e1516 == 16u) {
                                                                break;
                                                            } else {
                                                                width_u002e_sroa_u002e_0_u002e_0_ = _e1513;
                                                                height_u002e_sroa_u002e_0_u002e_0_ = _e1511;
                                                                offset_u002e_sroa_u002e_0_u002e_0_ = _e1508;
                                                                level_u002e_sroa_u002e_0_u002e_0_ = _e1506;
                                                                first_x_u002e_sroa_u002e_0_u002e_0_ = _e1503;
                                                                last_x_u002e_sroa_u002e_0_u002e_0_ = _e1500;
                                                                first_y_u002e_sroa_u002e_0_u002e_0_ = _e1497;
                                                                last_y_u002e_sroa_u002e_0_u002e_0_ = _e1494;
                                                                step_u002e_sroa_u002e_0_u002e_0_ = _e1516;
                                                                continue;
                                                            }
                                                        }
                                                        let _e1529 = out_u002e_first_y_u002e_sroa_u002e_0_u002e_2_;
                                                        let _e1531 = out_u002e_last_y_u002e_sroa_u002e_0_u002e_1_;
                                                        let _e1533 = out_u002e_first_x_u002e_sroa_u002e_0_u002e_1_;
                                                        let _e1535 = out_u002e_last_x_u002e_sroa_u002e_0_u002e_1_;
                                                        let _e1539 = out_u002e_width_u002e_sroa_u002e_0_u002e_1_;
                                                        let _e1541 = out_u002e_offset_u002e_sroa_u002e_0_u002e_1_;
                                                        let _e1548 = uniform_struct_0_0_.f6_;
                                                        let _e1552 = ((_e1548 & 65536u) == 0u);
                                                        let _e1555 = select(3e38f, 0f, _e1552);
                                                        if (_e1529 > _e1531) {
                                                            far_u002e_sroa_u002e_0_u002e_1_u002e_lcssa = _e1555;
                                                        } else {
                                                            far_u002e_sroa_u002e_0_u002e_1_ = _e1555;
                                                            first_y_u002e_sroa_u002e_0_u002e_1_ = _e1529;
                                                            loop {
                                                                let _e1565 = far_u002e_sroa_u002e_0_u002e_1_;
                                                                let _e1567 = first_y_u002e_sroa_u002e_0_u002e_1_;
                                                                if (_e1533 > _e1535) {
                                                                    far_u002e_sroa_u002e_0_u002e_2_u002e_lcssa = _e1565;
                                                                } else {
                                                                    far_u002e_sroa_u002e_0_u002e_2_ = _e1565;
                                                                    tx_u002e_sroa_u002e_0_u002e_0_ = _e1533;
                                                                    loop {
                                                                        let _e1574 = far_u002e_sroa_u002e_0_u002e_2_;
                                                                        let _e1576 = tx_u002e_sroa_u002e_0_u002e_0_;
                                                                        let _e1577 = (((_e1567 * _e1539) + _e1541) + _e1576);
                                                                        if (_e1577 < arrayLength((&storage_0_4_))) {
                                                                            let _e1581 = storage_0_4_[_e1577];
                                                                            depth_u002e_sroa_u002e_0_u002e_0_ = _e1581;
                                                                        } else {
                                                                            depth_u002e_sroa_u002e_0_u002e_0_ = select(0f, 3e38f, _e1552);
                                                                        }
                                                                        let _e1585 = depth_u002e_sroa_u002e_0_u002e_0_;
                                                                        let _e1590 = select(select(_e1574, _e1585, (_e1585 < _e1574)), select(_e1574, _e1585, (_e1585 > _e1574)), _e1552);
                                                                        out_u002e_0_u002e_sroa_u002e_0_u002e_0_ = _e1590;
                                                                        if (_e1576 == _e1535) {
                                                                            far_u002e_sroa_u002e_0_u002e_2_u002e_lcssa = _e1590;
                                                                            break;
                                                                        } else {
                                                                            far_u002e_sroa_u002e_0_u002e_2_ = _e1590;
                                                                            tx_u002e_sroa_u002e_0_u002e_0_ = (_e1576 + 1u);
                                                                            continue;
                                                                        }
                                                                    }
                                                                }
                                                                let _e1599 = far_u002e_sroa_u002e_0_u002e_2_u002e_lcssa;
                                                                out_u002e_far_u002e_sroa_u002e_0_u002e_2_u002e_lcssa = _e1599;
                                                                if (_e1567 == _e1531) {
                                                                    far_u002e_sroa_u002e_0_u002e_1_u002e_lcssa = _e1599;
                                                                    break;
                                                                } else {
                                                                    far_u002e_sroa_u002e_0_u002e_1_ = _e1599;
                                                                    first_y_u002e_sroa_u002e_0_u002e_1_ = (_e1567 + 1u);
                                                                    continue;
                                                                }
                                                            }
                                                        }
                                                        let _e1608 = far_u002e_sroa_u002e_0_u002e_1_u002e_lcssa;
                                                        if select((_e1321 < _e1608), (_e1321 > _e1608), _e943) {
                                                            let _e1616 = atomicAdd((&atomic_storage_0_7_[6u]), 1u);
                                                            if (_e1616 < arrayLength((&storage_0_6_))) {
                                                            } else {
                                                                return;
                                                            }
                                                            storage_0_6_[_e1616] = _e14;
                                                        } else {
                                                            let _e1626 = atomicAdd((&atomic_storage_0_7_[1u]), 1u);
                                                            if (_e1626 < arrayLength((&storage_0_5_))) {
                                                            } else {
                                                                return;
                                                            }
                                                            storage_0_5_[_e1626] = _e14;
                                                        }
                                                    }
                                                }
                                            }
                                        } else {
                                            let _e1636 = atomicAdd((&atomic_storage_0_7_[1u]), 1u);
                                            if (_e1636 < arrayLength((&storage_0_5_))) {
                                            } else {
                                                return;
                                            }
                                            storage_0_5_[_e1636] = _e14;
                                        }
                                    } else {
                                        let _e1646 = atomicAdd((&atomic_storage_0_7_[1u]), 1u);
                                        if (_e1646 < arrayLength((&storage_0_5_))) {
                                        } else {
                                            return;
                                        }
                                        storage_0_5_[_e1646] = _e14;
                                    }
                                } else {
                                    let _e1656 = atomicAdd((&atomic_storage_0_7_[1u]), 1u);
                                    if (_e1656 < arrayLength((&storage_0_5_))) {
                                    } else {
                                        return;
                                    }
                                    storage_0_5_[_e1656] = _e14;
                                }
                            } else {
                                let _e1666 = atomicAdd((&atomic_storage_0_7_[1u]), 1u);
                                if (_e1666 < arrayLength((&storage_0_5_))) {
                                } else {
                                    return;
                                }
                                storage_0_5_[_e1666] = _e14;
                            }
                        } else {
                            let _e1676 = atomicAdd((&atomic_storage_0_7_[1u]), 1u);
                            if (_e1676 < arrayLength((&storage_0_5_))) {
                            } else {
                                return;
                            }
                            storage_0_5_[_e1676] = _e14;
                        }
                    } else {
                        let _e1686 = atomicAdd((&atomic_storage_0_7_[1u]), 1u);
                        if (_e1686 < arrayLength((&storage_0_5_))) {
                        } else {
                            return;
                        }
                        storage_0_5_[_e1686] = _e14;
                    }
                } else {
                    let _e1696 = atomicAdd((&atomic_storage_0_7_[1u]), 1u);
                    if (_e1696 < arrayLength((&storage_0_5_))) {
                    } else {
                        return;
                    }
                    storage_0_5_[_e1696] = _e14;
                }
            } else {
                let _e1706 = atomicAdd((&atomic_storage_0_7_[1u]), 1u);
                if (_e1706 < arrayLength((&storage_0_5_))) {
                } else {
                    return;
                }
                storage_0_5_[_e1706] = _e14;
            }
        }
    }
    return;
}

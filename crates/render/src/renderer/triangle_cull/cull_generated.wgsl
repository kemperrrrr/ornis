struct UniformStruct1_ {
    f0_: u32,
    f1_: u32,
    f2_: u32,
    f3_: u32,
    f4_: u32,
    f5_: u32,
    f6_: u32,
    f7_: u32,
    f8_: u32,
    f9_: u32,
    f10_: u32,
    f11_: u32,
}

struct UniformStruct0_ {
    f0_: vec4<f32>,
    f1_: vec4<f32>,
    f2_: vec4<f32>,
    f3_: vec4<f32>,
}

@group(0) @binding(3)
var<uniform> uniform_struct_0_3_: UniformStruct1_;
@group(1) @binding(1)
var<storage> storage_1_1_: array<u32>;
@group(0) @binding(2)
var<storage, read_write> storage_0_2_: array<u32>;
@group(1) @binding(0)
var<storage> storage_1_0_: array<f32>;
@group(0) @binding(1)
var<storage> storage_0_1_: array<f32>;
@group(0) @binding(0)
var<uniform> uniform_struct_0_0_: UniformStruct0_;

@compute @workgroup_size(64, 1, 1)
fn cs_main(@builtin(global_invocation_id) global_invocation_id: vec3<u32>) {
    let _e4 = uniform_struct_0_3_.f0_;
    let _e7 = uniform_struct_0_3_.f1_;
    let _e10 = uniform_struct_0_3_.f2_;
    let _e13 = uniform_struct_0_3_.f3_;
    let _e15 = (_e13 * 52u);
    let _e18 = uniform_struct_0_3_.f4_;
    let _e21 = uniform_struct_0_3_.f5_;
    let _e24 = uniform_struct_0_3_.f6_;
    let _e25 = f32(_e24);
    let _e28 = uniform_struct_0_3_.f7_;
    let _e29 = f32(_e28);
    let _e32 = uniform_struct_0_3_.f8_;
    let _e35 = uniform_struct_0_3_.f9_;
    let _e39 = uniform_struct_0_3_.f10_;
    let _e41 = (_e39 == 0u);
    if (global_invocation_id.x < _e7) {
    } else {
        return;
    }
    let _e44 = (global_invocation_id.x * 3u);
    let _e45 = (_e4 + _e44);
    let _e46 = (_e10 + _e44);
    let _e49 = storage_1_1_[_e4];
    storage_0_2_[_e46] = _e49;
    let _e53 = (_e46 + 1u);
    storage_0_2_[_e53] = _e49;
    let _e57 = (_e46 + 2u);
    storage_0_2_[_e57] = _e49;
    let _e62 = storage_1_1_[_e45];
    let _e67 = storage_1_1_[(_e45 + 1u)];
    let _e72 = storage_1_1_[(_e45 + 2u)];
    if ((_e62 == _e72) | ((_e62 == _e67) | (_e67 == _e72))) {
        return;
    }
    let _e79 = ((_e62 + _e21) * _e18);
    let _e82 = storage_1_0_[_e79];
    let _e87 = storage_1_0_[(_e79 + 1u)];
    let _e92 = storage_1_0_[(_e79 + 2u)];
    let _e93 = abs(_e82);
    let _e94 = abs(_e87);
    let _e95 = abs(_e92);
    let _e98 = storage_0_1_[_e15];
    let _e100 = (_e15 + 4u);
    let _e103 = storage_0_1_[_e100];
    let _e105 = (_e15 + 8u);
    let _e108 = storage_0_1_[_e105];
    let _e110 = (_e15 + 12u);
    let _e113 = storage_0_1_[_e110];
    let _e123 = (abs(_e113) + (((_e93 * abs(_e98)) + (_e94 * abs(_e103))) + (_e95 * abs(_e108))));
    let _e129 = (_e113 + (((_e82 * _e98) + (_e87 * _e103)) + (_e92 * _e108)));
    let _e131 = (_e15 | 1u);
    let _e134 = storage_0_1_[_e131];
    let _e136 = (_e15 + 5u);
    let _e139 = storage_0_1_[_e136];
    let _e141 = (_e15 + 9u);
    let _e144 = storage_0_1_[_e141];
    let _e146 = (_e15 + 13u);
    let _e149 = storage_0_1_[_e146];
    let _e159 = (abs(_e149) + (((_e93 * abs(_e134)) + (_e94 * abs(_e139))) + (_e95 * abs(_e144))));
    let _e165 = (_e149 + (((_e82 * _e134) + (_e87 * _e139)) + (_e92 * _e144)));
    let _e167 = (_e15 | 2u);
    let _e170 = storage_0_1_[_e167];
    let _e172 = (_e15 + 6u);
    let _e175 = storage_0_1_[_e172];
    let _e177 = (_e15 + 10u);
    let _e180 = storage_0_1_[_e177];
    let _e182 = (_e15 + 14u);
    let _e185 = storage_0_1_[_e182];
    let _e195 = (abs(_e185) + (((_e93 * abs(_e170)) + (_e94 * abs(_e175))) + (_e95 * abs(_e180))));
    let _e201 = (_e185 + (((_e82 * _e170) + (_e87 * _e175)) + (_e92 * _e180)));
    let _e205 = uniform_struct_0_0_.f0_.x;
    let _e209 = uniform_struct_0_0_.f1_.x;
    let _e213 = uniform_struct_0_0_.f2_.x;
    let _e217 = uniform_struct_0_0_.f3_.x;
    let _e233 = (_e217 + (((_e129 * _e205) + (_e165 * _e209)) + (_e201 * _e213)));
    let _e237 = uniform_struct_0_0_.f0_.y;
    let _e241 = uniform_struct_0_0_.f1_.y;
    let _e245 = uniform_struct_0_0_.f2_.y;
    let _e249 = uniform_struct_0_0_.f3_.y;
    let _e265 = (_e249 + (((_e129 * _e237) + (_e165 * _e241)) + (_e201 * _e245)));
    let _e269 = uniform_struct_0_0_.f0_.z;
    let _e273 = uniform_struct_0_0_.f1_.z;
    let _e277 = uniform_struct_0_0_.f2_.z;
    let _e281 = uniform_struct_0_0_.f3_.z;
    let _e297 = (_e281 + (((_e129 * _e269) + (_e165 * _e273)) + (_e201 * _e277)));
    let _e301 = uniform_struct_0_0_.f0_.w;
    let _e305 = uniform_struct_0_0_.f1_.w;
    let _e309 = uniform_struct_0_0_.f2_.w;
    let _e313 = uniform_struct_0_0_.f3_.w;
    let _e329 = (_e313 + (((_e129 * _e301) + (_e165 * _e305)) + (_e201 * _e309)));
    let _e336 = (((((abs(_e217) + (((_e123 * abs(_e205)) + (_e159 * abs(_e209))) + (_e195 * abs(_e213)))) + (abs(_e249) + (((_e123 * abs(_e237)) + (_e159 * abs(_e241))) + (_e195 * abs(_e245))))) + (abs(_e281) + (((_e123 * abs(_e269)) + (_e159 * abs(_e273))) + (_e195 * abs(_e277))))) + ((abs(_e313) + (((_e123 * abs(_e301)) + (_e159 * abs(_e305))) + (_e195 * abs(_e309)))) * 2f)) * 0.0000009536743f);
    let _e338 = ((_e67 + _e21) * _e18);
    let _e341 = storage_1_0_[_e338];
    let _e346 = storage_1_0_[(_e338 + 1u)];
    let _e351 = storage_1_0_[(_e338 + 2u)];
    let _e352 = abs(_e341);
    let _e353 = abs(_e346);
    let _e354 = abs(_e351);
    let _e357 = storage_0_1_[_e15];
    let _e360 = storage_0_1_[_e100];
    let _e363 = storage_0_1_[_e105];
    let _e366 = storage_0_1_[_e110];
    let _e376 = (abs(_e366) + (((_e352 * abs(_e357)) + (_e353 * abs(_e360))) + (_e354 * abs(_e363))));
    let _e382 = (_e366 + (((_e341 * _e357) + (_e346 * _e360)) + (_e351 * _e363)));
    let _e385 = storage_0_1_[_e131];
    let _e388 = storage_0_1_[_e136];
    let _e391 = storage_0_1_[_e141];
    let _e394 = storage_0_1_[_e146];
    let _e404 = (abs(_e394) + (((_e352 * abs(_e385)) + (_e353 * abs(_e388))) + (_e354 * abs(_e391))));
    let _e410 = (_e394 + (((_e341 * _e385) + (_e346 * _e388)) + (_e351 * _e391)));
    let _e413 = storage_0_1_[_e167];
    let _e416 = storage_0_1_[_e172];
    let _e419 = storage_0_1_[_e177];
    let _e422 = storage_0_1_[_e182];
    let _e432 = (abs(_e422) + (((_e352 * abs(_e413)) + (_e353 * abs(_e416))) + (_e354 * abs(_e419))));
    let _e438 = (_e422 + (((_e341 * _e413) + (_e346 * _e416)) + (_e351 * _e419)));
    let _e442 = uniform_struct_0_0_.f0_.x;
    let _e446 = uniform_struct_0_0_.f1_.x;
    let _e450 = uniform_struct_0_0_.f2_.x;
    let _e454 = uniform_struct_0_0_.f3_.x;
    let _e470 = (_e454 + (((_e382 * _e442) + (_e410 * _e446)) + (_e438 * _e450)));
    let _e474 = uniform_struct_0_0_.f0_.y;
    let _e478 = uniform_struct_0_0_.f1_.y;
    let _e482 = uniform_struct_0_0_.f2_.y;
    let _e486 = uniform_struct_0_0_.f3_.y;
    let _e502 = (_e486 + (((_e382 * _e474) + (_e410 * _e478)) + (_e438 * _e482)));
    let _e506 = uniform_struct_0_0_.f0_.z;
    let _e510 = uniform_struct_0_0_.f1_.z;
    let _e514 = uniform_struct_0_0_.f2_.z;
    let _e518 = uniform_struct_0_0_.f3_.z;
    let _e534 = (_e518 + (((_e382 * _e506) + (_e410 * _e510)) + (_e438 * _e514)));
    let _e538 = uniform_struct_0_0_.f0_.w;
    let _e542 = uniform_struct_0_0_.f1_.w;
    let _e546 = uniform_struct_0_0_.f2_.w;
    let _e550 = uniform_struct_0_0_.f3_.w;
    let _e566 = (_e550 + (((_e382 * _e538) + (_e410 * _e542)) + (_e438 * _e546)));
    let _e573 = (((((abs(_e454) + (((_e376 * abs(_e442)) + (_e404 * abs(_e446))) + (_e432 * abs(_e450)))) + (abs(_e486) + (((_e376 * abs(_e474)) + (_e404 * abs(_e478))) + (_e432 * abs(_e482))))) + (abs(_e518) + (((_e376 * abs(_e506)) + (_e404 * abs(_e510))) + (_e432 * abs(_e514))))) + ((abs(_e550) + (((_e376 * abs(_e538)) + (_e404 * abs(_e542))) + (_e432 * abs(_e546)))) * 2f)) * 0.0000009536743f);
    let _e575 = ((_e72 + _e21) * _e18);
    let _e578 = storage_1_0_[_e575];
    let _e583 = storage_1_0_[(_e575 + 1u)];
    let _e588 = storage_1_0_[(_e575 + 2u)];
    let _e589 = abs(_e578);
    let _e590 = abs(_e583);
    let _e591 = abs(_e588);
    let _e594 = storage_0_1_[_e15];
    let _e597 = storage_0_1_[_e100];
    let _e600 = storage_0_1_[_e105];
    let _e603 = storage_0_1_[_e110];
    let _e613 = (abs(_e603) + (((_e589 * abs(_e594)) + (_e590 * abs(_e597))) + (_e591 * abs(_e600))));
    let _e619 = (_e603 + (((_e578 * _e594) + (_e583 * _e597)) + (_e588 * _e600)));
    let _e622 = storage_0_1_[_e131];
    let _e625 = storage_0_1_[_e136];
    let _e628 = storage_0_1_[_e141];
    let _e631 = storage_0_1_[_e146];
    let _e641 = (abs(_e631) + (((_e589 * abs(_e622)) + (_e590 * abs(_e625))) + (_e591 * abs(_e628))));
    let _e647 = (_e631 + (((_e578 * _e622) + (_e583 * _e625)) + (_e588 * _e628)));
    let _e650 = storage_0_1_[_e167];
    let _e653 = storage_0_1_[_e172];
    let _e656 = storage_0_1_[_e177];
    let _e659 = storage_0_1_[_e182];
    let _e669 = (abs(_e659) + (((_e589 * abs(_e650)) + (_e590 * abs(_e653))) + (_e591 * abs(_e656))));
    let _e675 = (_e659 + (((_e578 * _e650) + (_e583 * _e653)) + (_e588 * _e656)));
    let _e679 = uniform_struct_0_0_.f0_.x;
    let _e683 = uniform_struct_0_0_.f1_.x;
    let _e687 = uniform_struct_0_0_.f2_.x;
    let _e691 = uniform_struct_0_0_.f3_.x;
    let _e707 = (_e691 + (((_e619 * _e679) + (_e647 * _e683)) + (_e675 * _e687)));
    let _e711 = uniform_struct_0_0_.f0_.y;
    let _e715 = uniform_struct_0_0_.f1_.y;
    let _e719 = uniform_struct_0_0_.f2_.y;
    let _e723 = uniform_struct_0_0_.f3_.y;
    let _e739 = (_e723 + (((_e619 * _e711) + (_e647 * _e715)) + (_e675 * _e719)));
    let _e743 = uniform_struct_0_0_.f0_.z;
    let _e747 = uniform_struct_0_0_.f1_.z;
    let _e751 = uniform_struct_0_0_.f2_.z;
    let _e755 = uniform_struct_0_0_.f3_.z;
    let _e771 = (_e755 + (((_e619 * _e743) + (_e647 * _e747)) + (_e675 * _e751)));
    let _e775 = uniform_struct_0_0_.f0_.w;
    let _e779 = uniform_struct_0_0_.f1_.w;
    let _e783 = uniform_struct_0_0_.f2_.w;
    let _e787 = uniform_struct_0_0_.f3_.w;
    let _e803 = (_e787 + (((_e619 * _e775) + (_e647 * _e779)) + (_e675 * _e783)));
    let _e810 = (((((abs(_e691) + (((_e613 * abs(_e679)) + (_e641 * abs(_e683))) + (_e669 * abs(_e687)))) + (abs(_e723) + (((_e613 * abs(_e711)) + (_e641 * abs(_e715))) + (_e669 * abs(_e719))))) + (abs(_e755) + (((_e613 * abs(_e743)) + (_e641 * abs(_e747))) + (_e669 * abs(_e751))))) + ((abs(_e787) + (((_e613 * abs(_e775)) + (_e641 * abs(_e779))) + (_e669 * abs(_e783)))) * 2f)) * 0.0000009536743f);
    let _e814 = ((0.125f / _e25) + 1f);
    let _e818 = ((0.125f / _e29) + 1f);
    let _e819 = (_e814 * _e329);
    let _e821 = ((_e233 + _e819) + _e336);
    let _e822 = (_e814 * _e566);
    let _e824 = ((_e470 + _e822) + _e573);
    let _e826 = select(_e821, _e824, (_e824 > _e821));
    let _e827 = (_e814 * _e803);
    let _e829 = ((_e707 + _e827) + _e810);
    let _e831 = select(_e826, _e829, (_e829 > _e826));
    let _e833 = ((_e819 - _e233) + _e336);
    let _e835 = ((_e822 - _e470) + _e573);
    let _e837 = select(_e833, _e835, (_e835 > _e833));
    let _e839 = ((_e827 - _e707) + _e810);
    let _e841 = select(_e837, _e839, (_e839 > _e837));
    let _e842 = (_e818 * _e329);
    let _e844 = ((_e265 + _e842) + _e336);
    let _e845 = (_e818 * _e566);
    let _e847 = ((_e502 + _e845) + _e573);
    let _e849 = select(_e844, _e847, (_e847 > _e844));
    let _e850 = (_e818 * _e803);
    let _e852 = ((_e739 + _e850) + _e810);
    let _e854 = select(_e849, _e852, (_e852 > _e849));
    let _e856 = ((_e842 - _e265) + _e336);
    let _e858 = ((_e845 - _e502) + _e573);
    let _e860 = select(_e856, _e858, (_e858 > _e856));
    let _e862 = ((_e850 - _e739) + _e810);
    let _e864 = select(_e860, _e862, (_e862 > _e860));
    let _e875 = (_e336 + (select((_e329 - _e297), _e297, _e41) + (abs(_e329) * 0.0009765625f)));
    let _e880 = (_e573 + (select((_e566 - _e534), _e534, _e41) + (abs(_e566) * 0.0009765625f)));
    let _e882 = select(_e875, _e880, (_e880 > _e875));
    let _e887 = ((select((_e803 - _e771), _e771, _e41) + (abs(_e803) * 0.0009765625f)) + _e810);
    let _e889 = select(_e882, _e887, (_e887 > _e882));
    let _e891 = select(_e831, _e841, (_e841 < _e831));
    let _e893 = select(_e854, _e864, (_e864 < _e854));
    let _e895 = select(_e893, _e889, (_e889 < _e893));
    if (select(_e891, _e895, (_e895 < _e891)) < 0f) {
        return;
    }
    let _e900 = (_e329 - _e336);
    let _e901 = (_e566 - _e573);
    let _e903 = select(_e900, _e901, (_e901 < _e900));
    let _e904 = (_e803 - _e810);
    if (select(_e903, _e904, (_e904 < _e903)) > 0.000001f) {
        let _e910 = (_e25 * 0.5f);
        let _e912 = (_e29 * 0.5f);
        let _e913 = (_e233 / _e329);
        let _e914 = (_e265 / _e329);
        let _e915 = (_e336 / _e900);
        let _e917 = (_e910 + (_e910 * _e913));
        let _e919 = (_e912 + (_e912 * _e914));
        let _e924 = (_e910 * (_e915 * (abs(_e913) + 1f)));
        let _e929 = (_e912 * (_e915 * (abs(_e914) + 1f)));
        let _e930 = (_e470 / _e566);
        let _e931 = (_e502 / _e566);
        let _e932 = (_e573 / _e901);
        let _e934 = (_e910 + (_e910 * _e930));
        let _e936 = (_e912 + (_e912 * _e931));
        let _e941 = (_e910 * (_e932 * (abs(_e930) + 1f)));
        let _e946 = (_e912 * (_e932 * (abs(_e931) + 1f)));
        let _e947 = (_e707 / _e803);
        let _e948 = (_e739 / _e803);
        let _e949 = (_e810 / _e904);
        let _e951 = (_e910 + (_e910 * _e947));
        let _e953 = (_e912 + (_e912 * _e948));
        let _e958 = (_e910 * (_e949 * (abs(_e947) + 1f)));
        let _e963 = (_e912 * (_e949 * (abs(_e948) + 1f)));
        let _e965 = select(_e924, _e941, (_e941 > _e924));
        let _e969 = (select(_e965, _e958, (_e958 > _e965)) + 0.0625f);
        let _e971 = select(_e929, _e946, (_e946 > _e929));
        let _e975 = (select(_e971, _e963, (_e963 > _e971)) + 0.0625f);
        let _e976 = (_e934 - _e917);
        let _e977 = (_e936 - _e919);
        let _e978 = (_e951 - _e917);
        let _e979 = (_e953 - _e919);
        if (((((_e969 * 8f) * _e975) + (((_e976 * _e979) - (_e977 * _e978)) + (((abs(_e977) + abs(_e979)) * (_e969 * 2f)) + ((abs(_e976) + abs(_e978)) * (_e975 * 2f))))) * f32(_e35)) < 0f) {
            return;
        }
        if (_e32 == 0u) {
            storage_0_2_[_e46] = _e62;
            storage_0_2_[_e53] = _e67;
            storage_0_2_[_e57] = _e72;
        } else {
            let _e1013 = select(_e917, _e934, (_e934 < _e917));
            let _e1017 = select(_e917, _e934, (_e934 > _e917));
            if (ceil(((select(_e1013, _e951, (_e951 < _e1013)) - _e969) + -0.5f)) > floor(((select(_e1017, _e951, (_e951 > _e1017)) + _e969) + -0.5f))) {
                return;
            }
            let _e1030 = select(_e919, _e936, (_e936 < _e919));
            let _e1034 = select(_e919, _e936, (_e936 > _e919));
            if (ceil(((select(_e1030, _e953, (_e953 < _e1030)) - _e975) + -0.5f)) > floor(((select(_e1034, _e953, (_e953 > _e1034)) + _e975) + -0.5f))) {
                return;
            }
            storage_0_2_[_e46] = _e62;
            storage_0_2_[_e53] = _e67;
            storage_0_2_[_e57] = _e72;
        }
    } else {
        storage_0_2_[_e46] = _e62;
        storage_0_2_[_e53] = _e67;
        storage_0_2_[_e57] = _e72;
    }
    return;
}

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
    if (global_invocation_id.x < _e7) {
    } else {
        return;
    }
    let _e39 = (global_invocation_id.x * 3u);
    let _e40 = (_e4 + _e39);
    let _e41 = (_e10 + _e39);
    let _e44 = storage_1_1_[_e4];
    storage_0_2_[_e41] = _e44;
    let _e48 = (_e41 + 1u);
    storage_0_2_[_e48] = _e44;
    let _e52 = (_e41 + 2u);
    storage_0_2_[_e52] = _e44;
    let _e57 = storage_1_1_[_e40];
    let _e62 = storage_1_1_[(_e40 + 1u)];
    let _e67 = storage_1_1_[(_e40 + 2u)];
    if ((_e57 == _e67) | ((_e57 == _e62) | (_e62 == _e67))) {
        return;
    }
    let _e74 = ((_e57 + _e21) * _e18);
    let _e77 = storage_1_0_[_e74];
    let _e82 = storage_1_0_[(_e74 + 1u)];
    let _e87 = storage_1_0_[(_e74 + 2u)];
    let _e88 = abs(_e77);
    let _e89 = abs(_e82);
    let _e90 = abs(_e87);
    let _e93 = storage_0_1_[_e15];
    let _e95 = (_e15 + 4u);
    let _e98 = storage_0_1_[_e95];
    let _e100 = (_e15 + 8u);
    let _e103 = storage_0_1_[_e100];
    let _e105 = (_e15 + 12u);
    let _e108 = storage_0_1_[_e105];
    let _e118 = (abs(_e108) + (((_e88 * abs(_e93)) + (_e89 * abs(_e98))) + (_e90 * abs(_e103))));
    let _e124 = (_e108 + (((_e77 * _e93) + (_e82 * _e98)) + (_e87 * _e103)));
    let _e126 = (_e15 | 1u);
    let _e129 = storage_0_1_[_e126];
    let _e131 = (_e15 + 5u);
    let _e134 = storage_0_1_[_e131];
    let _e136 = (_e15 + 9u);
    let _e139 = storage_0_1_[_e136];
    let _e141 = (_e15 + 13u);
    let _e144 = storage_0_1_[_e141];
    let _e154 = (abs(_e144) + (((_e88 * abs(_e129)) + (_e89 * abs(_e134))) + (_e90 * abs(_e139))));
    let _e160 = (_e144 + (((_e77 * _e129) + (_e82 * _e134)) + (_e87 * _e139)));
    let _e162 = (_e15 | 2u);
    let _e165 = storage_0_1_[_e162];
    let _e167 = (_e15 + 6u);
    let _e170 = storage_0_1_[_e167];
    let _e172 = (_e15 + 10u);
    let _e175 = storage_0_1_[_e172];
    let _e177 = (_e15 + 14u);
    let _e180 = storage_0_1_[_e177];
    let _e190 = (abs(_e180) + (((_e88 * abs(_e165)) + (_e89 * abs(_e170))) + (_e90 * abs(_e175))));
    let _e196 = (_e180 + (((_e77 * _e165) + (_e82 * _e170)) + (_e87 * _e175)));
    let _e200 = uniform_struct_0_0_.f0_.x;
    let _e204 = uniform_struct_0_0_.f1_.x;
    let _e208 = uniform_struct_0_0_.f2_.x;
    let _e212 = uniform_struct_0_0_.f3_.x;
    let _e228 = (_e212 + (((_e124 * _e200) + (_e160 * _e204)) + (_e196 * _e208)));
    let _e232 = uniform_struct_0_0_.f0_.y;
    let _e236 = uniform_struct_0_0_.f1_.y;
    let _e240 = uniform_struct_0_0_.f2_.y;
    let _e244 = uniform_struct_0_0_.f3_.y;
    let _e260 = (_e244 + (((_e124 * _e232) + (_e160 * _e236)) + (_e196 * _e240)));
    let _e264 = uniform_struct_0_0_.f0_.z;
    let _e268 = uniform_struct_0_0_.f1_.z;
    let _e272 = uniform_struct_0_0_.f2_.z;
    let _e276 = uniform_struct_0_0_.f3_.z;
    let _e296 = uniform_struct_0_0_.f0_.w;
    let _e300 = uniform_struct_0_0_.f1_.w;
    let _e304 = uniform_struct_0_0_.f2_.w;
    let _e308 = uniform_struct_0_0_.f3_.w;
    let _e324 = (_e308 + (((_e124 * _e296) + (_e160 * _e300)) + (_e196 * _e304)));
    let _e331 = (((((abs(_e212) + (((_e118 * abs(_e200)) + (_e154 * abs(_e204))) + (_e190 * abs(_e208)))) + (abs(_e244) + (((_e118 * abs(_e232)) + (_e154 * abs(_e236))) + (_e190 * abs(_e240))))) + (abs(_e276) + (((_e118 * abs(_e264)) + (_e154 * abs(_e268))) + (_e190 * abs(_e272))))) + ((abs(_e308) + (((_e118 * abs(_e296)) + (_e154 * abs(_e300))) + (_e190 * abs(_e304)))) * 2f)) * 0.0000009536743f);
    let _e333 = ((_e62 + _e21) * _e18);
    let _e336 = storage_1_0_[_e333];
    let _e341 = storage_1_0_[(_e333 + 1u)];
    let _e346 = storage_1_0_[(_e333 + 2u)];
    let _e347 = abs(_e336);
    let _e348 = abs(_e341);
    let _e349 = abs(_e346);
    let _e352 = storage_0_1_[_e15];
    let _e355 = storage_0_1_[_e95];
    let _e358 = storage_0_1_[_e100];
    let _e361 = storage_0_1_[_e105];
    let _e371 = (abs(_e361) + (((_e347 * abs(_e352)) + (_e348 * abs(_e355))) + (_e349 * abs(_e358))));
    let _e377 = (_e361 + (((_e336 * _e352) + (_e341 * _e355)) + (_e346 * _e358)));
    let _e380 = storage_0_1_[_e126];
    let _e383 = storage_0_1_[_e131];
    let _e386 = storage_0_1_[_e136];
    let _e389 = storage_0_1_[_e141];
    let _e399 = (abs(_e389) + (((_e347 * abs(_e380)) + (_e348 * abs(_e383))) + (_e349 * abs(_e386))));
    let _e405 = (_e389 + (((_e336 * _e380) + (_e341 * _e383)) + (_e346 * _e386)));
    let _e408 = storage_0_1_[_e162];
    let _e411 = storage_0_1_[_e167];
    let _e414 = storage_0_1_[_e172];
    let _e417 = storage_0_1_[_e177];
    let _e427 = (abs(_e417) + (((_e347 * abs(_e408)) + (_e348 * abs(_e411))) + (_e349 * abs(_e414))));
    let _e433 = (_e417 + (((_e336 * _e408) + (_e341 * _e411)) + (_e346 * _e414)));
    let _e437 = uniform_struct_0_0_.f0_.x;
    let _e441 = uniform_struct_0_0_.f1_.x;
    let _e445 = uniform_struct_0_0_.f2_.x;
    let _e449 = uniform_struct_0_0_.f3_.x;
    let _e465 = (_e449 + (((_e377 * _e437) + (_e405 * _e441)) + (_e433 * _e445)));
    let _e469 = uniform_struct_0_0_.f0_.y;
    let _e473 = uniform_struct_0_0_.f1_.y;
    let _e477 = uniform_struct_0_0_.f2_.y;
    let _e481 = uniform_struct_0_0_.f3_.y;
    let _e497 = (_e481 + (((_e377 * _e469) + (_e405 * _e473)) + (_e433 * _e477)));
    let _e501 = uniform_struct_0_0_.f0_.z;
    let _e505 = uniform_struct_0_0_.f1_.z;
    let _e509 = uniform_struct_0_0_.f2_.z;
    let _e513 = uniform_struct_0_0_.f3_.z;
    let _e533 = uniform_struct_0_0_.f0_.w;
    let _e537 = uniform_struct_0_0_.f1_.w;
    let _e541 = uniform_struct_0_0_.f2_.w;
    let _e545 = uniform_struct_0_0_.f3_.w;
    let _e561 = (_e545 + (((_e377 * _e533) + (_e405 * _e537)) + (_e433 * _e541)));
    let _e568 = (((((abs(_e449) + (((_e371 * abs(_e437)) + (_e399 * abs(_e441))) + (_e427 * abs(_e445)))) + (abs(_e481) + (((_e371 * abs(_e469)) + (_e399 * abs(_e473))) + (_e427 * abs(_e477))))) + (abs(_e513) + (((_e371 * abs(_e501)) + (_e399 * abs(_e505))) + (_e427 * abs(_e509))))) + ((abs(_e545) + (((_e371 * abs(_e533)) + (_e399 * abs(_e537))) + (_e427 * abs(_e541)))) * 2f)) * 0.0000009536743f);
    let _e570 = ((_e67 + _e21) * _e18);
    let _e573 = storage_1_0_[_e570];
    let _e578 = storage_1_0_[(_e570 + 1u)];
    let _e583 = storage_1_0_[(_e570 + 2u)];
    let _e584 = abs(_e573);
    let _e585 = abs(_e578);
    let _e586 = abs(_e583);
    let _e589 = storage_0_1_[_e15];
    let _e592 = storage_0_1_[_e95];
    let _e595 = storage_0_1_[_e100];
    let _e598 = storage_0_1_[_e105];
    let _e608 = (abs(_e598) + (((_e584 * abs(_e589)) + (_e585 * abs(_e592))) + (_e586 * abs(_e595))));
    let _e614 = (_e598 + (((_e573 * _e589) + (_e578 * _e592)) + (_e583 * _e595)));
    let _e617 = storage_0_1_[_e126];
    let _e620 = storage_0_1_[_e131];
    let _e623 = storage_0_1_[_e136];
    let _e626 = storage_0_1_[_e141];
    let _e636 = (abs(_e626) + (((_e584 * abs(_e617)) + (_e585 * abs(_e620))) + (_e586 * abs(_e623))));
    let _e642 = (_e626 + (((_e573 * _e617) + (_e578 * _e620)) + (_e583 * _e623)));
    let _e645 = storage_0_1_[_e162];
    let _e648 = storage_0_1_[_e167];
    let _e651 = storage_0_1_[_e172];
    let _e654 = storage_0_1_[_e177];
    let _e664 = (abs(_e654) + (((_e584 * abs(_e645)) + (_e585 * abs(_e648))) + (_e586 * abs(_e651))));
    let _e670 = (_e654 + (((_e573 * _e645) + (_e578 * _e648)) + (_e583 * _e651)));
    let _e674 = uniform_struct_0_0_.f0_.x;
    let _e678 = uniform_struct_0_0_.f1_.x;
    let _e682 = uniform_struct_0_0_.f2_.x;
    let _e686 = uniform_struct_0_0_.f3_.x;
    let _e702 = (_e686 + (((_e614 * _e674) + (_e642 * _e678)) + (_e670 * _e682)));
    let _e706 = uniform_struct_0_0_.f0_.y;
    let _e710 = uniform_struct_0_0_.f1_.y;
    let _e714 = uniform_struct_0_0_.f2_.y;
    let _e718 = uniform_struct_0_0_.f3_.y;
    let _e734 = (_e718 + (((_e614 * _e706) + (_e642 * _e710)) + (_e670 * _e714)));
    let _e738 = uniform_struct_0_0_.f0_.z;
    let _e742 = uniform_struct_0_0_.f1_.z;
    let _e746 = uniform_struct_0_0_.f2_.z;
    let _e750 = uniform_struct_0_0_.f3_.z;
    let _e770 = uniform_struct_0_0_.f0_.w;
    let _e774 = uniform_struct_0_0_.f1_.w;
    let _e778 = uniform_struct_0_0_.f2_.w;
    let _e782 = uniform_struct_0_0_.f3_.w;
    let _e798 = (_e782 + (((_e614 * _e770) + (_e642 * _e774)) + (_e670 * _e778)));
    let _e805 = (((((abs(_e686) + (((_e608 * abs(_e674)) + (_e636 * abs(_e678))) + (_e664 * abs(_e682)))) + (abs(_e718) + (((_e608 * abs(_e706)) + (_e636 * abs(_e710))) + (_e664 * abs(_e714))))) + (abs(_e750) + (((_e608 * abs(_e738)) + (_e636 * abs(_e742))) + (_e664 * abs(_e746))))) + ((abs(_e782) + (((_e608 * abs(_e770)) + (_e636 * abs(_e774))) + (_e664 * abs(_e778)))) * 2f)) * 0.0000009536743f);
    let _e809 = ((0.125f / _e25) + 1f);
    let _e813 = ((0.125f / _e29) + 1f);
    let _e814 = (_e809 * _e324);
    let _e816 = ((_e228 + _e814) + _e331);
    let _e817 = (_e809 * _e561);
    let _e819 = ((_e465 + _e817) + _e568);
    let _e821 = select(_e816, _e819, (_e819 > _e816));
    let _e822 = (_e809 * _e798);
    let _e824 = ((_e702 + _e822) + _e805);
    let _e826 = select(_e821, _e824, (_e824 > _e821));
    let _e828 = ((_e814 - _e228) + _e331);
    let _e830 = ((_e817 - _e465) + _e568);
    let _e832 = select(_e828, _e830, (_e830 > _e828));
    let _e834 = ((_e822 - _e702) + _e805);
    let _e836 = select(_e832, _e834, (_e834 > _e832));
    let _e837 = (_e813 * _e324);
    let _e839 = ((_e260 + _e837) + _e331);
    let _e840 = (_e813 * _e561);
    let _e842 = ((_e497 + _e840) + _e568);
    let _e844 = select(_e839, _e842, (_e842 > _e839));
    let _e845 = (_e813 * _e798);
    let _e847 = ((_e734 + _e845) + _e805);
    let _e849 = select(_e844, _e847, (_e847 > _e844));
    let _e851 = ((_e837 - _e260) + _e331);
    let _e853 = ((_e840 - _e497) + _e568);
    let _e855 = select(_e851, _e853, (_e853 > _e851));
    let _e857 = ((_e845 - _e734) + _e805);
    let _e859 = select(_e855, _e857, (_e857 > _e855));
    let _e864 = (_e331 + ((_e276 + (((_e124 * _e264) + (_e160 * _e268)) + (_e196 * _e272))) + (abs(_e324) * 0.0009765625f)));
    let _e869 = (_e568 + ((_e513 + (((_e377 * _e501) + (_e405 * _e505)) + (_e433 * _e509))) + (abs(_e561) * 0.0009765625f)));
    let _e871 = select(_e864, _e869, (_e869 > _e864));
    let _e876 = (((_e750 + (((_e614 * _e738) + (_e642 * _e742)) + (_e670 * _e746))) + (abs(_e798) * 0.0009765625f)) + _e805);
    let _e878 = select(_e871, _e876, (_e876 > _e871));
    let _e880 = select(_e826, _e836, (_e836 < _e826));
    let _e882 = select(_e849, _e859, (_e859 < _e849));
    let _e884 = select(_e882, _e878, (_e878 < _e882));
    if (select(_e880, _e884, (_e884 < _e880)) < 0f) {
        return;
    }
    let _e889 = (_e324 - _e331);
    let _e890 = (_e561 - _e568);
    let _e892 = select(_e889, _e890, (_e890 < _e889));
    let _e893 = (_e798 - _e805);
    if (select(_e892, _e893, (_e893 < _e892)) > 0.000001f) {
        let _e899 = (_e25 * 0.5f);
        let _e901 = (_e29 * 0.5f);
        let _e902 = (_e228 / _e324);
        let _e903 = (_e260 / _e324);
        let _e904 = (_e331 / _e889);
        let _e906 = (_e899 + (_e899 * _e902));
        let _e908 = (_e901 + (_e901 * _e903));
        let _e913 = (_e899 * (_e904 * (abs(_e902) + 1f)));
        let _e918 = (_e901 * (_e904 * (abs(_e903) + 1f)));
        let _e919 = (_e465 / _e561);
        let _e920 = (_e497 / _e561);
        let _e921 = (_e568 / _e890);
        let _e923 = (_e899 + (_e899 * _e919));
        let _e925 = (_e901 + (_e901 * _e920));
        let _e930 = (_e899 * (_e921 * (abs(_e919) + 1f)));
        let _e935 = (_e901 * (_e921 * (abs(_e920) + 1f)));
        let _e936 = (_e702 / _e798);
        let _e937 = (_e734 / _e798);
        let _e938 = (_e805 / _e893);
        let _e940 = (_e899 + (_e899 * _e936));
        let _e942 = (_e901 + (_e901 * _e937));
        let _e947 = (_e899 * (_e938 * (abs(_e936) + 1f)));
        let _e952 = (_e901 * (_e938 * (abs(_e937) + 1f)));
        let _e954 = select(_e913, _e930, (_e930 > _e913));
        let _e958 = (select(_e954, _e947, (_e947 > _e954)) + 0.0625f);
        let _e960 = select(_e918, _e935, (_e935 > _e918));
        let _e964 = (select(_e960, _e952, (_e952 > _e960)) + 0.0625f);
        let _e965 = (_e923 - _e906);
        let _e966 = (_e925 - _e908);
        let _e967 = (_e940 - _e906);
        let _e968 = (_e942 - _e908);
        if (((((_e958 * 8f) * _e964) + (((_e965 * _e968) - (_e966 * _e967)) + (((abs(_e966) + abs(_e968)) * (_e958 * 2f)) + ((abs(_e965) + abs(_e967)) * (_e964 * 2f))))) * f32(_e35)) < 0f) {
            return;
        }
        if (_e32 == 0u) {
            storage_0_2_[_e41] = _e57;
            storage_0_2_[_e48] = _e62;
            storage_0_2_[_e52] = _e67;
        } else {
            let _e1002 = select(_e906, _e923, (_e923 < _e906));
            let _e1006 = select(_e906, _e923, (_e923 > _e906));
            if (ceil(((select(_e1002, _e940, (_e940 < _e1002)) - _e958) + -0.5f)) > floor(((select(_e1006, _e940, (_e940 > _e1006)) + _e958) + -0.5f))) {
                return;
            }
            let _e1019 = select(_e908, _e925, (_e925 < _e908));
            let _e1023 = select(_e908, _e925, (_e925 > _e908));
            if (ceil(((select(_e1019, _e942, (_e942 < _e1019)) - _e964) + -0.5f)) > floor(((select(_e1023, _e942, (_e942 > _e1023)) + _e964) + -0.5f))) {
                return;
            }
            storage_0_2_[_e41] = _e57;
            storage_0_2_[_e48] = _e62;
            storage_0_2_[_e52] = _e67;
        }
    } else {
        storage_0_2_[_e41] = _e57;
        storage_0_2_[_e48] = _e62;
        storage_0_2_[_e52] = _e67;
    }
    return;
}

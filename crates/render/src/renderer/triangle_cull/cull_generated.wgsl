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
    let _e90 = storage_0_1_[_e15];
    let _e93 = (_e15 + 4u);
    let _e96 = storage_0_1_[_e93];
    let _e100 = (_e15 + 8u);
    let _e103 = storage_0_1_[_e100];
    let _e107 = (_e15 + 12u);
    let _e110 = storage_0_1_[_e107];
    let _e111 = (_e110 + (((_e77 * _e90) + (_e82 * _e96)) + (_e87 * _e103)));
    let _e113 = (_e15 | 1u);
    let _e116 = storage_0_1_[_e113];
    let _e119 = (_e15 + 5u);
    let _e122 = storage_0_1_[_e119];
    let _e126 = (_e15 + 9u);
    let _e129 = storage_0_1_[_e126];
    let _e133 = (_e15 + 13u);
    let _e136 = storage_0_1_[_e133];
    let _e137 = (_e136 + (((_e77 * _e116) + (_e82 * _e122)) + (_e87 * _e129)));
    let _e139 = (_e15 | 2u);
    let _e142 = storage_0_1_[_e139];
    let _e145 = (_e15 + 6u);
    let _e148 = storage_0_1_[_e145];
    let _e152 = (_e15 + 10u);
    let _e155 = storage_0_1_[_e152];
    let _e159 = (_e15 + 14u);
    let _e162 = storage_0_1_[_e159];
    let _e163 = (_e162 + (((_e77 * _e142) + (_e82 * _e148)) + (_e87 * _e155)));
    let _e164 = abs(_e77);
    let _e165 = abs(_e82);
    let _e166 = abs(_e87);
    let _e169 = storage_0_1_[_e15];
    let _e174 = storage_0_1_[_e93];
    let _e180 = storage_0_1_[_e100];
    let _e186 = storage_0_1_[_e107];
    let _e188 = ((((_e164 * abs(_e169)) + (_e165 * abs(_e174))) + (_e166 * abs(_e180))) + abs(_e186));
    let _e191 = storage_0_1_[_e113];
    let _e196 = storage_0_1_[_e119];
    let _e202 = storage_0_1_[_e126];
    let _e208 = storage_0_1_[_e133];
    let _e210 = ((((_e164 * abs(_e191)) + (_e165 * abs(_e196))) + (_e166 * abs(_e202))) + abs(_e208));
    let _e213 = storage_0_1_[_e139];
    let _e218 = storage_0_1_[_e145];
    let _e224 = storage_0_1_[_e152];
    let _e230 = storage_0_1_[_e159];
    let _e232 = ((((_e164 * abs(_e213)) + (_e165 * abs(_e218))) + (_e166 * abs(_e224))) + abs(_e230));
    let _e236 = uniform_struct_0_0_.f0_.x;
    let _e242 = uniform_struct_0_0_.f1_.x;
    let _e249 = uniform_struct_0_0_.f2_.x;
    let _e256 = uniform_struct_0_0_.f3_.x;
    let _e262 = uniform_struct_0_0_.f0_.y;
    let _e268 = uniform_struct_0_0_.f1_.y;
    let _e275 = uniform_struct_0_0_.f2_.y;
    let _e282 = uniform_struct_0_0_.f3_.y;
    let _e289 = uniform_struct_0_0_.f0_.z;
    let _e295 = uniform_struct_0_0_.f1_.z;
    let _e302 = uniform_struct_0_0_.f2_.z;
    let _e309 = uniform_struct_0_0_.f3_.z;
    let _e316 = uniform_struct_0_0_.f0_.w;
    let _e322 = uniform_struct_0_0_.f1_.w;
    let _e329 = uniform_struct_0_0_.f2_.w;
    let _e336 = uniform_struct_0_0_.f3_.w;
    let _e345 = uniform_struct_0_0_.f0_.x;
    let _e350 = uniform_struct_0_0_.f1_.x;
    let _e356 = uniform_struct_0_0_.f2_.x;
    let _e362 = uniform_struct_0_0_.f3_.x;
    let _e363 = (_e362 + (((_e111 * _e345) + (_e137 * _e350)) + (_e163 * _e356)));
    let _e367 = uniform_struct_0_0_.f0_.y;
    let _e372 = uniform_struct_0_0_.f1_.y;
    let _e378 = uniform_struct_0_0_.f2_.y;
    let _e384 = uniform_struct_0_0_.f3_.y;
    let _e385 = (_e384 + (((_e111 * _e367) + (_e137 * _e372)) + (_e163 * _e378)));
    let _e389 = uniform_struct_0_0_.f0_.z;
    let _e394 = uniform_struct_0_0_.f1_.z;
    let _e400 = uniform_struct_0_0_.f2_.z;
    let _e406 = uniform_struct_0_0_.f3_.z;
    let _e411 = uniform_struct_0_0_.f0_.w;
    let _e416 = uniform_struct_0_0_.f1_.w;
    let _e422 = uniform_struct_0_0_.f2_.w;
    let _e428 = uniform_struct_0_0_.f3_.w;
    let _e429 = (_e428 + (((_e111 * _e411) + (_e137 * _e416)) + (_e163 * _e422)));
    let _e431 = ((((((((_e188 * abs(_e236)) + (_e210 * abs(_e242))) + (_e232 * abs(_e249))) + abs(_e256)) + ((((_e188 * abs(_e262)) + (_e210 * abs(_e268))) + (_e232 * abs(_e275))) + abs(_e282))) + ((((_e188 * abs(_e289)) + (_e210 * abs(_e295))) + (_e232 * abs(_e302))) + abs(_e309))) + (((((_e188 * abs(_e316)) + (_e210 * abs(_e322))) + (_e232 * abs(_e329))) + abs(_e336)) * 2f)) * 0.0000009536743f);
    let _e433 = ((_e62 + _e21) * _e18);
    let _e436 = storage_1_0_[_e433];
    let _e441 = storage_1_0_[(_e433 + 1u)];
    let _e446 = storage_1_0_[(_e433 + 2u)];
    let _e449 = storage_0_1_[_e15];
    let _e453 = storage_0_1_[_e93];
    let _e458 = storage_0_1_[_e100];
    let _e463 = storage_0_1_[_e107];
    let _e464 = (_e463 + (((_e436 * _e449) + (_e441 * _e453)) + (_e446 * _e458)));
    let _e467 = storage_0_1_[_e113];
    let _e471 = storage_0_1_[_e119];
    let _e476 = storage_0_1_[_e126];
    let _e481 = storage_0_1_[_e133];
    let _e482 = (_e481 + (((_e436 * _e467) + (_e441 * _e471)) + (_e446 * _e476)));
    let _e485 = storage_0_1_[_e139];
    let _e489 = storage_0_1_[_e145];
    let _e494 = storage_0_1_[_e152];
    let _e499 = storage_0_1_[_e159];
    let _e500 = (_e499 + (((_e436 * _e485) + (_e441 * _e489)) + (_e446 * _e494)));
    let _e501 = abs(_e436);
    let _e502 = abs(_e441);
    let _e503 = abs(_e446);
    let _e506 = storage_0_1_[_e15];
    let _e511 = storage_0_1_[_e93];
    let _e517 = storage_0_1_[_e100];
    let _e523 = storage_0_1_[_e107];
    let _e525 = ((((_e501 * abs(_e506)) + (_e502 * abs(_e511))) + (_e503 * abs(_e517))) + abs(_e523));
    let _e528 = storage_0_1_[_e113];
    let _e533 = storage_0_1_[_e119];
    let _e539 = storage_0_1_[_e126];
    let _e545 = storage_0_1_[_e133];
    let _e547 = ((((_e501 * abs(_e528)) + (_e502 * abs(_e533))) + (_e503 * abs(_e539))) + abs(_e545));
    let _e550 = storage_0_1_[_e139];
    let _e555 = storage_0_1_[_e145];
    let _e561 = storage_0_1_[_e152];
    let _e567 = storage_0_1_[_e159];
    let _e569 = ((((_e501 * abs(_e550)) + (_e502 * abs(_e555))) + (_e503 * abs(_e561))) + abs(_e567));
    let _e573 = uniform_struct_0_0_.f0_.x;
    let _e579 = uniform_struct_0_0_.f1_.x;
    let _e586 = uniform_struct_0_0_.f2_.x;
    let _e593 = uniform_struct_0_0_.f3_.x;
    let _e599 = uniform_struct_0_0_.f0_.y;
    let _e605 = uniform_struct_0_0_.f1_.y;
    let _e612 = uniform_struct_0_0_.f2_.y;
    let _e619 = uniform_struct_0_0_.f3_.y;
    let _e626 = uniform_struct_0_0_.f0_.z;
    let _e632 = uniform_struct_0_0_.f1_.z;
    let _e639 = uniform_struct_0_0_.f2_.z;
    let _e646 = uniform_struct_0_0_.f3_.z;
    let _e653 = uniform_struct_0_0_.f0_.w;
    let _e659 = uniform_struct_0_0_.f1_.w;
    let _e666 = uniform_struct_0_0_.f2_.w;
    let _e673 = uniform_struct_0_0_.f3_.w;
    let _e682 = uniform_struct_0_0_.f0_.x;
    let _e687 = uniform_struct_0_0_.f1_.x;
    let _e693 = uniform_struct_0_0_.f2_.x;
    let _e699 = uniform_struct_0_0_.f3_.x;
    let _e700 = (_e699 + (((_e464 * _e682) + (_e482 * _e687)) + (_e500 * _e693)));
    let _e704 = uniform_struct_0_0_.f0_.y;
    let _e709 = uniform_struct_0_0_.f1_.y;
    let _e715 = uniform_struct_0_0_.f2_.y;
    let _e721 = uniform_struct_0_0_.f3_.y;
    let _e722 = (_e721 + (((_e464 * _e704) + (_e482 * _e709)) + (_e500 * _e715)));
    let _e726 = uniform_struct_0_0_.f0_.z;
    let _e731 = uniform_struct_0_0_.f1_.z;
    let _e737 = uniform_struct_0_0_.f2_.z;
    let _e743 = uniform_struct_0_0_.f3_.z;
    let _e748 = uniform_struct_0_0_.f0_.w;
    let _e753 = uniform_struct_0_0_.f1_.w;
    let _e759 = uniform_struct_0_0_.f2_.w;
    let _e765 = uniform_struct_0_0_.f3_.w;
    let _e766 = (_e765 + (((_e464 * _e748) + (_e482 * _e753)) + (_e500 * _e759)));
    let _e768 = ((((((((_e525 * abs(_e573)) + (_e547 * abs(_e579))) + (_e569 * abs(_e586))) + abs(_e593)) + ((((_e525 * abs(_e599)) + (_e547 * abs(_e605))) + (_e569 * abs(_e612))) + abs(_e619))) + ((((_e525 * abs(_e626)) + (_e547 * abs(_e632))) + (_e569 * abs(_e639))) + abs(_e646))) + (((((_e525 * abs(_e653)) + (_e547 * abs(_e659))) + (_e569 * abs(_e666))) + abs(_e673)) * 2f)) * 0.0000009536743f);
    let _e770 = ((_e67 + _e21) * _e18);
    let _e773 = storage_1_0_[_e770];
    let _e778 = storage_1_0_[(_e770 + 1u)];
    let _e783 = storage_1_0_[(_e770 + 2u)];
    let _e786 = storage_0_1_[_e15];
    let _e790 = storage_0_1_[_e93];
    let _e795 = storage_0_1_[_e100];
    let _e800 = storage_0_1_[_e107];
    let _e801 = (_e800 + (((_e773 * _e786) + (_e778 * _e790)) + (_e783 * _e795)));
    let _e804 = storage_0_1_[_e113];
    let _e808 = storage_0_1_[_e119];
    let _e813 = storage_0_1_[_e126];
    let _e818 = storage_0_1_[_e133];
    let _e819 = (_e818 + (((_e773 * _e804) + (_e778 * _e808)) + (_e783 * _e813)));
    let _e822 = storage_0_1_[_e139];
    let _e826 = storage_0_1_[_e145];
    let _e831 = storage_0_1_[_e152];
    let _e836 = storage_0_1_[_e159];
    let _e837 = (_e836 + (((_e773 * _e822) + (_e778 * _e826)) + (_e783 * _e831)));
    let _e838 = abs(_e773);
    let _e839 = abs(_e778);
    let _e840 = abs(_e783);
    let _e843 = storage_0_1_[_e15];
    let _e848 = storage_0_1_[_e93];
    let _e854 = storage_0_1_[_e100];
    let _e860 = storage_0_1_[_e107];
    let _e862 = ((((_e838 * abs(_e843)) + (_e839 * abs(_e848))) + (_e840 * abs(_e854))) + abs(_e860));
    let _e865 = storage_0_1_[_e113];
    let _e870 = storage_0_1_[_e119];
    let _e876 = storage_0_1_[_e126];
    let _e882 = storage_0_1_[_e133];
    let _e884 = ((((_e838 * abs(_e865)) + (_e839 * abs(_e870))) + (_e840 * abs(_e876))) + abs(_e882));
    let _e887 = storage_0_1_[_e139];
    let _e892 = storage_0_1_[_e145];
    let _e898 = storage_0_1_[_e152];
    let _e904 = storage_0_1_[_e159];
    let _e906 = ((((_e838 * abs(_e887)) + (_e839 * abs(_e892))) + (_e840 * abs(_e898))) + abs(_e904));
    let _e910 = uniform_struct_0_0_.f0_.x;
    let _e916 = uniform_struct_0_0_.f1_.x;
    let _e923 = uniform_struct_0_0_.f2_.x;
    let _e930 = uniform_struct_0_0_.f3_.x;
    let _e936 = uniform_struct_0_0_.f0_.y;
    let _e942 = uniform_struct_0_0_.f1_.y;
    let _e949 = uniform_struct_0_0_.f2_.y;
    let _e956 = uniform_struct_0_0_.f3_.y;
    let _e963 = uniform_struct_0_0_.f0_.z;
    let _e969 = uniform_struct_0_0_.f1_.z;
    let _e976 = uniform_struct_0_0_.f2_.z;
    let _e983 = uniform_struct_0_0_.f3_.z;
    let _e990 = uniform_struct_0_0_.f0_.w;
    let _e996 = uniform_struct_0_0_.f1_.w;
    let _e1003 = uniform_struct_0_0_.f2_.w;
    let _e1010 = uniform_struct_0_0_.f3_.w;
    let _e1019 = uniform_struct_0_0_.f0_.x;
    let _e1024 = uniform_struct_0_0_.f1_.x;
    let _e1030 = uniform_struct_0_0_.f2_.x;
    let _e1036 = uniform_struct_0_0_.f3_.x;
    let _e1037 = (_e1036 + (((_e801 * _e1019) + (_e819 * _e1024)) + (_e837 * _e1030)));
    let _e1041 = uniform_struct_0_0_.f0_.y;
    let _e1046 = uniform_struct_0_0_.f1_.y;
    let _e1052 = uniform_struct_0_0_.f2_.y;
    let _e1058 = uniform_struct_0_0_.f3_.y;
    let _e1059 = (_e1058 + (((_e801 * _e1041) + (_e819 * _e1046)) + (_e837 * _e1052)));
    let _e1063 = uniform_struct_0_0_.f0_.z;
    let _e1068 = uniform_struct_0_0_.f1_.z;
    let _e1074 = uniform_struct_0_0_.f2_.z;
    let _e1080 = uniform_struct_0_0_.f3_.z;
    let _e1085 = uniform_struct_0_0_.f0_.w;
    let _e1090 = uniform_struct_0_0_.f1_.w;
    let _e1096 = uniform_struct_0_0_.f2_.w;
    let _e1102 = uniform_struct_0_0_.f3_.w;
    let _e1103 = (_e1102 + (((_e801 * _e1085) + (_e819 * _e1090)) + (_e837 * _e1096)));
    let _e1105 = ((((((((_e862 * abs(_e910)) + (_e884 * abs(_e916))) + (_e906 * abs(_e923))) + abs(_e930)) + ((((_e862 * abs(_e936)) + (_e884 * abs(_e942))) + (_e906 * abs(_e949))) + abs(_e956))) + ((((_e862 * abs(_e963)) + (_e884 * abs(_e969))) + (_e906 * abs(_e976))) + abs(_e983))) + (((((_e862 * abs(_e990)) + (_e884 * abs(_e996))) + (_e906 * abs(_e1003))) + abs(_e1010)) * 2f)) * 0.0000009536743f);
    let _e1109 = ((0.125f / _e25) + 1f);
    let _e1113 = ((0.125f / _e29) + 1f);
    let _e1114 = (_e1109 * _e429);
    let _e1116 = (_e431 + (_e363 + _e1114));
    let _e1117 = (_e1109 * _e766);
    let _e1119 = (_e768 + (_e700 + _e1117));
    let _e1121 = select(_e1116, _e1119, (_e1119 > _e1116));
    let _e1122 = (_e1109 * _e1103);
    let _e1124 = (_e1105 + (_e1037 + _e1122));
    let _e1126 = select(_e1121, _e1124, (_e1124 > _e1121));
    let _e1128 = (_e431 + (_e1114 - _e363));
    let _e1130 = (_e768 + (_e1117 - _e700));
    let _e1132 = select(_e1128, _e1130, (_e1130 > _e1128));
    let _e1134 = (_e1105 + (_e1122 - _e1037));
    let _e1136 = select(_e1132, _e1134, (_e1134 > _e1132));
    let _e1137 = (_e1113 * _e429);
    let _e1139 = (_e431 + (_e385 + _e1137));
    let _e1140 = (_e1113 * _e766);
    let _e1142 = (_e768 + (_e722 + _e1140));
    let _e1144 = select(_e1139, _e1142, (_e1142 > _e1139));
    let _e1145 = (_e1113 * _e1103);
    let _e1147 = (_e1105 + (_e1059 + _e1145));
    let _e1149 = select(_e1144, _e1147, (_e1147 > _e1144));
    let _e1151 = (_e431 + (_e1137 - _e385));
    let _e1153 = (_e768 + (_e1140 - _e722));
    let _e1155 = select(_e1151, _e1153, (_e1153 > _e1151));
    let _e1157 = (_e1105 + (_e1145 - _e1059));
    let _e1159 = select(_e1155, _e1157, (_e1157 > _e1155));
    let _e1164 = (_e431 + ((_e406 + (((_e111 * _e389) + (_e137 * _e394)) + (_e163 * _e400))) + (abs(_e429) * 0.0009765625f)));
    let _e1169 = (_e768 + ((_e743 + (((_e464 * _e726) + (_e482 * _e731)) + (_e500 * _e737))) + (abs(_e766) * 0.0009765625f)));
    let _e1171 = select(_e1164, _e1169, (_e1169 > _e1164));
    let _e1176 = (_e1105 + ((_e1080 + (((_e801 * _e1063) + (_e819 * _e1068)) + (_e837 * _e1074))) + (abs(_e1103) * 0.0009765625f)));
    let _e1178 = select(_e1171, _e1176, (_e1176 > _e1171));
    let _e1180 = select(_e1126, _e1136, (_e1136 < _e1126));
    let _e1182 = select(_e1149, _e1159, (_e1159 < _e1149));
    let _e1184 = select(_e1182, _e1178, (_e1178 < _e1182));
    if (select(_e1180, _e1184, (_e1184 < _e1180)) < 0f) {
        return;
    }
    let _e1189 = (_e429 - _e431);
    let _e1190 = (_e766 - _e768);
    let _e1192 = select(_e1189, _e1190, (_e1190 < _e1189));
    let _e1193 = (_e1103 - _e1105);
    if (select(_e1192, _e1193, (_e1193 < _e1192)) > 0.000001f) {
        let _e1199 = (_e25 * 0.5f);
        let _e1201 = (_e29 * 0.5f);
        let _e1202 = (_e363 / _e429);
        let _e1203 = (_e385 / _e429);
        let _e1204 = (_e431 / _e1189);
        let _e1206 = (_e1199 + (_e1199 * _e1202));
        let _e1208 = (_e1201 + (_e1201 * _e1203));
        let _e1213 = (_e1199 * (_e1204 * (abs(_e1202) + 1f)));
        let _e1218 = (_e1201 * (_e1204 * (abs(_e1203) + 1f)));
        let _e1219 = (_e700 / _e766);
        let _e1220 = (_e722 / _e766);
        let _e1221 = (_e768 / _e1190);
        let _e1223 = (_e1199 + (_e1199 * _e1219));
        let _e1225 = (_e1201 + (_e1201 * _e1220));
        let _e1230 = (_e1199 * (_e1221 * (abs(_e1219) + 1f)));
        let _e1235 = (_e1201 * (_e1221 * (abs(_e1220) + 1f)));
        let _e1236 = (_e1037 / _e1103);
        let _e1237 = (_e1059 / _e1103);
        let _e1238 = (_e1105 / _e1193);
        let _e1240 = (_e1199 + (_e1199 * _e1236));
        let _e1242 = (_e1201 + (_e1201 * _e1237));
        let _e1247 = (_e1199 * (_e1238 * (abs(_e1236) + 1f)));
        let _e1252 = (_e1201 * (_e1238 * (abs(_e1237) + 1f)));
        let _e1254 = select(_e1213, _e1230, (_e1230 > _e1213));
        let _e1258 = (select(_e1254, _e1247, (_e1247 > _e1254)) + 0.0625f);
        let _e1260 = select(_e1218, _e1235, (_e1235 > _e1218));
        let _e1264 = (select(_e1260, _e1252, (_e1252 > _e1260)) + 0.0625f);
        let _e1265 = (_e1223 - _e1206);
        let _e1266 = (_e1225 - _e1208);
        let _e1267 = (_e1240 - _e1206);
        let _e1268 = (_e1242 - _e1208);
        if (((((_e1258 * 8f) * _e1264) + (((_e1265 * _e1268) - (_e1266 * _e1267)) + (((abs(_e1266) + abs(_e1268)) * (_e1258 * 2f)) + ((abs(_e1265) + abs(_e1267)) * (_e1264 * 2f))))) * f32(_e35)) < 0f) {
            return;
        }
        if (_e32 == 0u) {
            storage_0_2_[_e41] = _e57;
            storage_0_2_[_e48] = _e62;
            storage_0_2_[_e52] = _e67;
        } else {
            let _e1302 = select(_e1206, _e1223, (_e1223 < _e1206));
            let _e1306 = select(_e1206, _e1223, (_e1223 > _e1206));
            if (ceil(((select(_e1302, _e1240, (_e1240 < _e1302)) - _e1258) + -0.5f)) > floor(((select(_e1306, _e1240, (_e1240 > _e1306)) + _e1258) + -0.5f))) {
                return;
            }
            let _e1319 = select(_e1208, _e1225, (_e1225 < _e1208));
            let _e1323 = select(_e1208, _e1225, (_e1225 > _e1208));
            if (ceil(((select(_e1319, _e1242, (_e1242 < _e1319)) - _e1264) + -0.5f)) > floor(((select(_e1323, _e1242, (_e1242 > _e1323)) + _e1264) + -0.5f))) {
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

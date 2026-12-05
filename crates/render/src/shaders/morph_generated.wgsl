struct UniformStruct0_ {
    f0_: u32,
    f1_: u32,
    f2_: u32,
    f3_: u32,
}

@group(0) @binding(3) 
var<uniform> uniform_struct_0_3_: UniformStruct0_;
@group(0) @binding(0) 
var<storage> storage_0_0_: array<u32>;
@group(0) @binding(2) 
var<storage, read_write> storage_0_2_: array<u32>;
@group(0) @binding(1) 
var<storage> storage_0_1_: array<u32>;

@compute @workgroup_size(64, 1, 1) 
fn cs_main(@builtin(global_invocation_id) global_invocation_id: vec3<u32>) {
    var base_tangent_u002e_sroa_u002e_9_u002e_0_: u32;
    var base_tangent_u002e_sroa_u002e_6_u002e_0_: u32;
    var base_tangent_u002e_sroa_u002e_0_u002e_0_: u32;
    var base_normal_u002e_sroa_u002e_9_u002e_0_: u32;
    var base_normal_u002e_sroa_u002e_6_u002e_0_: u32;
    var base_normal_u002e_sroa_u002e_0_u002e_0_: u32;
    var target_u002e_sroa_u002e_0_: u32;
    var base_position_u002e_sroa_u002e_0_: f32;
    var base_position_u002e_sroa_u002e_4_: f32;
    var base_position_u002e_sroa_u002e_7_: f32;
    var normal_u002e_sroa_u002e_0_: f32;
    var normal_u002e_sroa_u002e_4_: f32;
    var normal_u002e_sroa_u002e_7_: f32;
    var tangent_u002e_sroa_u002e_0_: f32;
    var tangent_u002e_sroa_u002e_4_: f32;
    var tangent_u002e_sroa_u002e_7_: f32;
    var offset_u002e_sroa_u002e_0_u002e_0_: u32;
    var offset_u002e_sroa_u002e_0_u002e_0_1: u32;
    var out_u002e_4_: f32;
    var out_u002e_8_: f32;
    var out_u002e_12_: f32;
    var out_u002e_4_1: f32;
    var out_u002e_8_1: f32;
    var out_u002e_12_1: f32;
    var out_u002e_4_2: f32;
    var out_u002e_8_2: f32;
    var out_u002e_12_2: f32;

    let _e4 = uniform_struct_0_3_.f0_;
    if (global_invocation_id.x < _e4) {
    } else {
        return;
    }
    let _e8 = uniform_struct_0_3_.f2_;
    let _e9 = (_e8 * global_invocation_id.x);
    let _e12 = uniform_struct_0_3_.f1_;
    if (_e12 == 4294967295u) {
        if (_e8 == 0u) {
            return;
        } else {
            offset_u002e_sroa_u002e_0_u002e_0_1 = 0u;
        }
        loop {
            let _e20 = offset_u002e_sroa_u002e_0_u002e_0_1;
            let _e21 = (_e20 + _e9);
            let _e24 = storage_0_0_[_e21];
            storage_0_2_[_e21] = _e24;
            let _e28 = (_e20 + 1u);
            if (_e28 == _e8) {
                break;
            } else {
                offset_u002e_sroa_u002e_0_u002e_0_1 = _e28;
                continue;
            }
        }
    } else {
        let _e33 = storage_0_1_[_e12];
        if (_e33 == 0u) {
            if (_e8 == 0u) {
                return;
            } else {
                offset_u002e_sroa_u002e_0_u002e_0_1 = 0u;
            }
            loop {
                let _e41 = offset_u002e_sroa_u002e_0_u002e_0_1;
                let _e42 = (_e41 + _e9);
                let _e45 = storage_0_0_[_e42];
                storage_0_2_[_e42] = _e45;
                let _e49 = (_e41 + 1u);
                if (_e49 == _e8) {
                    break;
                } else {
                    offset_u002e_sroa_u002e_0_u002e_0_1 = _e49;
                    continue;
                }
            }
        } else {
            let _e54 = storage_0_0_[_e9];
            let _e57 = (_e9 + 1u);
            let _e60 = storage_0_0_[_e57];
            let _e63 = (_e9 + 2u);
            let _e66 = storage_0_0_[_e63];
            let _e69 = (_e9 + 3u);
            let _e72 = storage_0_0_[_e69];
            let _e75 = (_e9 + 4u);
            let _e78 = storage_0_0_[_e75];
            let _e81 = (_e9 + 5u);
            let _e84 = storage_0_0_[_e81];
            let _e87 = (_e9 + 8u);
            let _e90 = storage_0_0_[_e87];
            let _e93 = (_e9 + 9u);
            let _e96 = storage_0_0_[_e93];
            let _e99 = (_e9 + 10u);
            let _e102 = storage_0_0_[_e99];
            let _e109 = (global_invocation_id.x * 3u);
            target_u002e_sroa_u002e_0_ = 0u;
            base_position_u002e_sroa_u002e_0_ = bitcast<f32>(_e54);
            base_position_u002e_sroa_u002e_4_ = bitcast<f32>(_e60);
            base_position_u002e_sroa_u002e_7_ = bitcast<f32>(_e66);
            normal_u002e_sroa_u002e_0_ = bitcast<f32>(_e72);
            normal_u002e_sroa_u002e_4_ = bitcast<f32>(_e78);
            normal_u002e_sroa_u002e_7_ = bitcast<f32>(_e84);
            tangent_u002e_sroa_u002e_0_ = bitcast<f32>(_e90);
            tangent_u002e_sroa_u002e_4_ = bitcast<f32>(_e96);
            tangent_u002e_sroa_u002e_7_ = bitcast<f32>(_e102);
            loop {
                let _e130 = target_u002e_sroa_u002e_0_;
                let _e132 = base_position_u002e_sroa_u002e_0_;
                let _e134 = base_position_u002e_sroa_u002e_4_;
                let _e136 = base_position_u002e_sroa_u002e_7_;
                let _e138 = normal_u002e_sroa_u002e_0_;
                let _e140 = normal_u002e_sroa_u002e_4_;
                let _e142 = normal_u002e_sroa_u002e_7_;
                let _e144 = tangent_u002e_sroa_u002e_0_;
                let _e146 = tangent_u002e_sroa_u002e_4_;
                let _e148 = tangent_u002e_sroa_u002e_7_;
                let _e150 = ((_e12 + 4u) + (_e130 * ((_e4 * 9u) + 1u)));
                let _e152 = (_e150 + 1u);
                let _e155 = storage_0_1_[_e150];
                let _e156 = bitcast<f32>(_e155);
                let _e157 = (_e152 + _e109);
                let _e160 = storage_0_1_[_e157];
                let _e166 = storage_0_1_[(_e157 + 1u)];
                let _e172 = storage_0_1_[(_e157 + 2u)];
                let _e175 = (_e132 + (_e156 * bitcast<f32>(_e160)));
                out_u002e_4_ = _e175;
                let _e178 = (_e134 + (_e156 * bitcast<f32>(_e166)));
                out_u002e_8_ = _e178;
                let _e181 = (_e136 + (_e156 * bitcast<f32>(_e172)));
                out_u002e_12_ = _e181;
                let _e183 = (_e152 + ((_e4 + global_invocation_id.x) * 3u));
                let _e186 = storage_0_1_[_e183];
                let _e192 = storage_0_1_[(_e183 + 1u)];
                let _e198 = storage_0_1_[(_e183 + 2u)];
                let _e201 = (_e138 + (_e156 * bitcast<f32>(_e186)));
                out_u002e_4_1 = _e201;
                let _e204 = (_e140 + (_e156 * bitcast<f32>(_e192)));
                out_u002e_8_1 = _e204;
                let _e207 = (_e142 + (_e156 * bitcast<f32>(_e198)));
                out_u002e_12_1 = _e207;
                let _e209 = (((_e4 * 6u) + _e109) + _e152);
                let _e212 = storage_0_1_[_e209];
                let _e218 = storage_0_1_[(_e209 + 1u)];
                let _e224 = storage_0_1_[(_e209 + 2u)];
                let _e227 = (_e144 + (_e156 * bitcast<f32>(_e212)));
                out_u002e_4_2 = _e227;
                let _e230 = (_e146 + (_e156 * bitcast<f32>(_e218)));
                out_u002e_8_2 = _e230;
                let _e233 = (_e148 + (_e156 * bitcast<f32>(_e224)));
                out_u002e_12_2 = _e233;
                let _e236 = (_e130 + 1u);
                if (_e236 == _e33) {
                    break;
                } else {
                    target_u002e_sroa_u002e_0_ = _e236;
                    base_position_u002e_sroa_u002e_0_ = _e175;
                    base_position_u002e_sroa_u002e_4_ = _e178;
                    base_position_u002e_sroa_u002e_7_ = _e181;
                    normal_u002e_sroa_u002e_0_ = _e201;
                    normal_u002e_sroa_u002e_4_ = _e204;
                    normal_u002e_sroa_u002e_7_ = _e207;
                    tangent_u002e_sroa_u002e_0_ = _e227;
                    tangent_u002e_sroa_u002e_4_ = _e230;
                    tangent_u002e_sroa_u002e_7_ = _e233;
                    continue;
                }
            }
            let _e249 = out_u002e_4_;
            let _e251 = out_u002e_8_;
            let _e253 = out_u002e_12_;
            let _e255 = out_u002e_4_1;
            let _e257 = out_u002e_8_1;
            let _e259 = out_u002e_12_1;
            let _e261 = out_u002e_4_2;
            let _e263 = out_u002e_8_2;
            let _e265 = out_u002e_12_2;
            storage_0_2_[_e9] = bitcast<u32>(_e249);
            storage_0_2_[_e57] = bitcast<u32>(_e251);
            storage_0_2_[_e63] = bitcast<u32>(_e253);
            if (((_e259 * _e259) + ((_e257 * _e257) + (_e255 * _e255))) > 0.000000000001f) {
                base_normal_u002e_sroa_u002e_9_u002e_0_ = bitcast<u32>(normalize(vec3<f32>(_e255, _e257, _e259)).z);
                base_normal_u002e_sroa_u002e_6_u002e_0_ = bitcast<u32>(normalize(vec3<f32>(_e255, _e257, _e259)).y);
                base_normal_u002e_sroa_u002e_0_u002e_0_ = bitcast<u32>(normalize(vec3<f32>(_e255, _e257, _e259)).x);
            } else {
                base_normal_u002e_sroa_u002e_9_u002e_0_ = _e84;
                base_normal_u002e_sroa_u002e_6_u002e_0_ = _e78;
                base_normal_u002e_sroa_u002e_0_u002e_0_ = _e72;
            }
            let _e301 = base_normal_u002e_sroa_u002e_9_u002e_0_;
            let _e303 = base_normal_u002e_sroa_u002e_6_u002e_0_;
            let _e305 = base_normal_u002e_sroa_u002e_0_u002e_0_;
            storage_0_2_[_e69] = _e305;
            storage_0_2_[_e75] = _e303;
            storage_0_2_[_e81] = _e301;
            if (((_e265 * _e265) + ((_e263 * _e263) + (_e261 * _e261))) > 0.000000000001f) {
                base_tangent_u002e_sroa_u002e_9_u002e_0_ = bitcast<u32>(normalize(vec3<f32>(_e261, _e263, _e265)).z);
                base_tangent_u002e_sroa_u002e_6_u002e_0_ = bitcast<u32>(normalize(vec3<f32>(_e261, _e263, _e265)).y);
                base_tangent_u002e_sroa_u002e_0_u002e_0_ = bitcast<u32>(normalize(vec3<f32>(_e261, _e263, _e265)).x);
            } else {
                base_tangent_u002e_sroa_u002e_9_u002e_0_ = _e102;
                base_tangent_u002e_sroa_u002e_6_u002e_0_ = _e96;
                base_tangent_u002e_sroa_u002e_0_u002e_0_ = _e90;
            }
            let _e338 = base_tangent_u002e_sroa_u002e_9_u002e_0_;
            let _e340 = base_tangent_u002e_sroa_u002e_6_u002e_0_;
            let _e342 = base_tangent_u002e_sroa_u002e_0_u002e_0_;
            storage_0_2_[_e87] = _e342;
            storage_0_2_[_e93] = _e340;
            storage_0_2_[_e99] = _e338;
            let _e350 = (_e9 + 6u);
            let _e353 = storage_0_0_[_e350];
            storage_0_2_[_e350] = _e353;
            let _e357 = (_e9 + 7u);
            let _e360 = storage_0_0_[_e357];
            storage_0_2_[_e357] = _e360;
            if (_e8 > 11u) {
            } else {
                return;
            }
            offset_u002e_sroa_u002e_0_u002e_0_ = 0u;
            loop {
                let _e372 = offset_u002e_sroa_u002e_0_u002e_0_;
                let _e373 = ((_e9 + 11u) + _e372);
                let _e376 = storage_0_0_[_e373];
                storage_0_2_[_e373] = _e376;
                if (_e372 == (_e8 + 4294967284u)) {
                    break;
                } else {
                    offset_u002e_sroa_u002e_0_u002e_0_ = (_e372 + 1u);
                    continue;
                }
            }
        }
    }
    return;
}

struct UniformStruct0_ {
    f0_: vec4<f32>,
    f1_: f32,
    f2_: u32,
    f3_: u32,
    f4_: u32,
}

@group(0) @binding(0)
var<uniform> uniform_struct_0_0_: UniformStruct0_;
@group(0) @binding(1)
var<storage> storage_0_1_: array<f32>;
@group(0) @binding(2)
var<storage> storage_0_2_: array<f32>;
@group(0) @binding(3)
var<storage, read_write> storage_0_3_: array<u32>;

@compute @workgroup_size(64, 1, 1)
fn cs_main_cluster_lod(@builtin(global_invocation_id) global_invocation_id: vec3<u32>) {
    let _e5 = uniform_struct_0_0_.f0_.x;
    let _e9 = uniform_struct_0_0_.f0_.y;
    let _e13 = uniform_struct_0_0_.f0_.z;
    let _e16 = uniform_struct_0_0_.f1_;
    let _e19 = uniform_struct_0_0_.f2_;
    let _e22 = uniform_struct_0_0_.f3_;
    let _e25 = uniform_struct_0_0_.f4_;
    if ((global_invocation_id.x >= _e22) | (global_invocation_id.y >= _e25)) {
        return;
    }
    let _e33 = (global_invocation_id.y * 52u);
    let _e36 = storage_0_1_[_e33];
    let _e41 = storage_0_1_[(_e33 | 1u)];
    let _e46 = storage_0_1_[(_e33 | 2u)];
    let _e51 = storage_0_1_[(_e33 + 4u)];
    let _e56 = storage_0_1_[(_e33 + 5u)];
    let _e61 = storage_0_1_[(_e33 + 6u)];
    let _e66 = storage_0_1_[(_e33 + 8u)];
    let _e71 = storage_0_1_[(_e33 + 9u)];
    let _e76 = storage_0_1_[(_e33 + 10u)];
    let _e81 = storage_0_1_[(_e33 + 12u)];
    let _e86 = storage_0_1_[(_e33 + 13u)];
    let _e91 = storage_0_1_[(_e33 + 14u)];
    let _e94 = ((_e19 + global_invocation_id.x) * 12u);
    let _e101 = storage_0_2_[_e94];
    let _e106 = storage_0_2_[(_e94 | 1u)];
    let _e111 = storage_0_2_[(_e94 | 2u)];
    let _e114 = storage_0_2_[(_e94 | 3u)];
    let _e117 = storage_0_2_[(_e94 + 8u)];
    let _e126 = storage_0_2_[(_e94 + 4u)];
    let _e131 = storage_0_2_[(_e94 + 5u)];
    let _e136 = storage_0_2_[(_e94 + 6u)];
    let _e139 = storage_0_2_[(_e94 + 7u)];
    let _e142 = storage_0_2_[(_e94 + 9u)];
    let _e147 = (((_e36 * _e36) + (_e41 * _e41)) + (_e46 * _e46));
    let _e152 = (((_e51 * _e51) + (_e56 * _e56)) + (_e61 * _e61));
    let _e154 = select(_e147, _e152, (_e152 > _e147));
    let _e159 = (((_e66 * _e66) + (_e71 * _e71)) + (_e76 * _e76));
    let _e162 = sqrt(select(_e154, _e159, (_e159 > _e154)));
    let _e163 = (_e36 * _e101);
    let _e164 = (_e51 * _e106);
    let _e165 = (_e66 * _e111);
    let _e169 = ((_e81 + ((_e163 + _e164) + _e165)) - _e5);
    let _e179 = (_e41 * _e101);
    let _e180 = (_e56 * _e106);
    let _e181 = (_e71 * _e111);
    let _e185 = ((_e86 + ((_e179 + _e180) + _e181)) - _e9);
    let _e195 = (_e46 * _e101);
    let _e196 = (_e61 * _e106);
    let _e197 = (_e76 * _e111);
    let _e201 = ((_e91 + ((_e195 + _e196) + _e197)) - _e13);
    let _e216 = sqrt(((_e201 * _e201) + ((_e169 * _e169) + (_e185 * _e185))));
    let _e217 = (_e114 * _e162);
    let _e240 = (_e36 * _e126);
    let _e241 = (_e51 * _e131);
    let _e242 = (_e66 * _e136);
    let _e246 = ((_e81 + ((_e240 + _e241) + _e242)) - _e5);
    let _e256 = (_e41 * _e126);
    let _e257 = (_e56 * _e131);
    let _e258 = (_e71 * _e136);
    let _e262 = ((_e86 + ((_e256 + _e257) + _e258)) - _e9);
    let _e272 = (_e46 * _e126);
    let _e273 = (_e61 * _e131);
    let _e274 = (_e76 * _e136);
    let _e278 = ((_e91 + ((_e272 + _e273) + _e274)) - _e13);
    let _e293 = sqrt(((_e278 * _e278) + ((_e246 * _e246) + (_e262 * _e262))));
    let _e294 = (_e139 * _e162);
    storage_0_3_[((global_invocation_id.y * _e22) + global_invocation_id.x)] = select(0u, 1u, !(((select(0f, 1f, select(((((_e16 * (_e117 * _e162)) * 0.9999962f) - (_e216 - _e217)) > ((((((abs(_e195) + abs(_e196)) + abs(_e197)) + abs(_e91)) + abs(_e13)) + (((((abs(_e179) + abs(_e180)) + abs(_e181)) + abs(_e86)) + abs(_e9)) + (((((abs(_e163) + abs(_e164)) + abs(_e165)) + abs(_e81)) + abs(_e5)) + (_e217 + _e216)))) * 0.0000038146973f)), (_e117 < 0f), !((_e117 > 0f)))) + select(1f, 0f, select((((((_e16 * (_e142 * _e162)) * 1.0000038f) - (_e293 - _e294)) + ((((((abs(_e272) + abs(_e273)) + abs(_e274)) + abs(_e91)) + abs(_e13)) + (((((abs(_e256) + abs(_e257)) + abs(_e258)) + abs(_e86)) + abs(_e9)) + (((((abs(_e240) + abs(_e241)) + abs(_e242)) + abs(_e81)) + abs(_e5)) + (_e294 + _e293)))) * 0.0000038146973f)) > 0f), (_e142 < 0f), !((_e142 > 0f))))) > 0f)));
    return;
}

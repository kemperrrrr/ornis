struct UniformStruct0_ {
    f0_: u32,
    f1_: u32,
    f2_: u32,
    f3_: u32,
}

@group(0) @binding(2)
var<uniform> uniform_struct_0_2_: UniformStruct0_;
@group(0) @binding(1)
var<storage, read_write> storage_0_1_: array<f32>;
@group(0) @binding(0)
var<storage, read_write> storage_0_0_: array<f32>;

@compute @workgroup_size(4, 1, 1)
fn cs_main_contact(@builtin(global_invocation_id) global_invocation_id: vec3<u32>, @builtin(local_invocation_index) local_invocation_index: u32) {
    var clamped_u002e_sroa_u002e_0_u002e_0_: f32;
    var clamped_u002e_sroa_u002e_0_u002e_0_1: f32;
    var f1_u002e_sroa_u002e_0_u002e_0_: f32;
    var f2_u002e_sroa_u002e_0_u002e_0_: f32;
    var f_x_u002e_sroa_u002e_0_u002e_0_: f32;
    var f_x_u002e_sroa_u002e_0_u002e_1_: f32;
    var f_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var f_y_u002e_sroa_u002e_0_u002e_1_: f32;
    var f_z_u002e_sroa_u002e_0_u002e_0_: f32;
    var f_z_u002e_sroa_u002e_0_u002e_1_: f32;
    var va_x_u002e_sroa_u002e_0_u002e_0_: f32;
    var va_x_u002e_sroa_u002e_0_u002e_1_: f32;
    var va_x_u002e_sroa_u002e_0_u002e_2_: f32;
    var va_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var va_y_u002e_sroa_u002e_0_u002e_1_: f32;
    var va_y_u002e_sroa_u002e_0_u002e_2_: f32;
    var va_z_u002e_sroa_u002e_0_u002e_0_: f32;
    var va_z_u002e_sroa_u002e_0_u002e_1_: f32;
    var va_z_u002e_sroa_u002e_0_u002e_2_: f32;
    var vb_x_u002e_sroa_u002e_0_u002e_0_: f32;
    var vb_x_u002e_sroa_u002e_0_u002e_1_: f32;
    var vb_x_u002e_sroa_u002e_0_u002e_2_: f32;
    var vb_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var vb_y_u002e_sroa_u002e_0_u002e_1_: f32;
    var vb_y_u002e_sroa_u002e_0_u002e_2_: f32;
    var vb_z_u002e_sroa_u002e_0_u002e_0_: f32;
    var vb_z_u002e_sroa_u002e_0_u002e_1_: f32;
    var vb_z_u002e_sroa_u002e_0_u002e_2_: f32;
    var wa_x_u002e_sroa_u002e_0_u002e_0_: f32;
    var wa_x_u002e_sroa_u002e_0_u002e_1_: f32;
    var wa_x_u002e_sroa_u002e_0_u002e_2_: f32;
    var wa_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var wa_y_u002e_sroa_u002e_0_u002e_1_: f32;
    var wa_y_u002e_sroa_u002e_0_u002e_2_: f32;
    var wa_z_u002e_sroa_u002e_0_u002e_0_: f32;
    var wa_z_u002e_sroa_u002e_0_u002e_1_: f32;
    var wa_z_u002e_sroa_u002e_0_u002e_2_: f32;
    var wb_x_u002e_sroa_u002e_0_u002e_0_: f32;
    var wb_x_u002e_sroa_u002e_0_u002e_1_: f32;
    var wb_x_u002e_sroa_u002e_0_u002e_2_: f32;
    var wb_y_u002e_sroa_u002e_0_u002e_0_: f32;
    var wb_y_u002e_sroa_u002e_0_u002e_1_: f32;
    var wb_y_u002e_sroa_u002e_0_u002e_2_: f32;
    var wb_z_u002e_sroa_u002e_0_u002e_0_: f32;
    var wb_z_u002e_sroa_u002e_0_u002e_1_: f32;
    var wb_z_u002e_sroa_u002e_0_u002e_2_: f32;

    let _e6 = uniform_struct_0_2_.f0_;
    let _e9 = uniform_struct_0_2_.f1_;
    let _e12 = uniform_struct_0_2_.f2_;
    let _e15 = uniform_struct_0_2_.f3_;
    let _e21 = ((_e15 + ((global_invocation_id.x - local_invocation_index) >> 2u)) * 312u);
    let _e26 = storage_0_1_[(_e21 + 308u)];
    if (local_invocation_index < bitcast<u32>(_e26)) {
    } else {
        return;
    }
    let _e34 = storage_0_1_[((_e21 + local_invocation_index) + 288u)];
    let _e37 = (bitcast<u32>(_e34) << 3u);
    let _e43 = storage_0_1_[((_e21 + local_invocation_index) + 292u)];
    let _e46 = (bitcast<u32>(_e43) << 3u);
    let _e49 = storage_0_0_[_e37];
    let _e51 = (_e37 | 1u);
    let _e54 = storage_0_0_[_e51];
    let _e56 = (_e37 | 2u);
    let _e59 = storage_0_0_[_e56];
    let _e61 = (_e37 | 4u);
    let _e64 = storage_0_0_[_e61];
    let _e66 = (_e37 | 5u);
    let _e69 = storage_0_0_[_e66];
    let _e71 = (_e37 | 6u);
    let _e74 = storage_0_0_[_e71];
    let _e77 = storage_0_0_[_e46];
    let _e79 = (_e46 | 1u);
    let _e82 = storage_0_0_[_e79];
    let _e84 = (_e46 | 2u);
    let _e87 = storage_0_0_[_e84];
    let _e89 = (_e46 | 4u);
    let _e92 = storage_0_0_[_e89];
    let _e94 = (_e46 | 5u);
    let _e97 = storage_0_0_[_e94];
    let _e99 = (_e46 | 6u);
    let _e102 = storage_0_0_[_e99];
    let _e106 = storage_0_1_[(_e21 + local_invocation_index)];
    let _e112 = storage_0_1_[((_e21 + local_invocation_index) + 4u)];
    let _e118 = storage_0_1_[((_e21 + local_invocation_index) + 8u)];
    let _e124 = storage_0_1_[((_e21 + local_invocation_index) + 12u)];
    let _e130 = storage_0_1_[((_e21 + local_invocation_index) + 16u)];
    let _e136 = storage_0_1_[((_e21 + local_invocation_index) + 20u)];
    let _e142 = storage_0_1_[((_e21 + local_invocation_index) + 24u)];
    let _e148 = storage_0_1_[((_e21 + local_invocation_index) + 28u)];
    let _e154 = storage_0_1_[((_e21 + local_invocation_index) + 32u)];
    let _e160 = storage_0_1_[((_e21 + local_invocation_index) + 132u)];
    let _e166 = storage_0_1_[((_e21 + local_invocation_index) + 136u)];
    let _e172 = storage_0_1_[((_e21 + local_invocation_index) + 144u)];
    let _e178 = storage_0_1_[((_e21 + local_invocation_index) + 280u)];
    let _e181 = ((_e21 + local_invocation_index) + 296u);
    let _e184 = storage_0_1_[_e181];
    let _e223 = (_e184 + (_e172 * (_e178 - dot(vec3<f32>(((_e77 + cross(vec3<f32>(_e92, _e97, _e102), vec3<f32>(_e142, _e148, _e154)).x) - (_e49 + cross(vec3<f32>(_e64, _e69, _e74), vec3<f32>(_e124, _e130, _e136)).x)), ((_e82 + cross(vec3<f32>(_e92, _e97, _e102), vec3<f32>(_e142, _e148, _e154)).y) - (_e54 + cross(vec3<f32>(_e64, _e69, _e74), vec3<f32>(_e124, _e130, _e136)).y)), ((_e87 + cross(vec3<f32>(_e92, _e97, _e102), vec3<f32>(_e142, _e148, _e154)).z) - (_e59 + cross(vec3<f32>(_e64, _e69, _e74), vec3<f32>(_e124, _e130, _e136)).z))), vec3<f32>(_e106, _e112, _e118)))));
    let _e227 = select(0f, _e223, (_e223 > 0f));
    let _e228 = (_e227 - _e184);
    if (abs(_e228) > 0.000000000001f) {
        let _e237 = storage_0_1_[((_e21 + local_invocation_index) + 156u)];
        let _e245 = storage_0_1_[((_e21 + local_invocation_index) + 160u)];
        let _e253 = storage_0_1_[((_e21 + local_invocation_index) + 164u)];
        let _e261 = storage_0_1_[((_e21 + local_invocation_index) + 180u)];
        let _e269 = storage_0_1_[((_e21 + local_invocation_index) + 184u)];
        let _e277 = storage_0_1_[((_e21 + local_invocation_index) + 188u)];
        let _e285 = storage_0_1_[((_e21 + local_invocation_index) + 168u)];
        let _e293 = storage_0_1_[((_e21 + local_invocation_index) + 172u)];
        let _e301 = storage_0_1_[((_e21 + local_invocation_index) + 176u)];
        let _e309 = storage_0_1_[((_e21 + local_invocation_index) + 192u)];
        let _e317 = storage_0_1_[((_e21 + local_invocation_index) + 196u)];
        let _e325 = storage_0_1_[((_e21 + local_invocation_index) + 200u)];
        wb_z_u002e_sroa_u002e_0_u002e_0_ = (_e102 + (_e228 * _e325));
        wb_y_u002e_sroa_u002e_0_u002e_0_ = (_e97 + (_e228 * _e317));
        wb_x_u002e_sroa_u002e_0_u002e_0_ = (_e92 + (_e228 * _e309));
        vb_z_u002e_sroa_u002e_0_u002e_0_ = (_e87 + (_e228 * _e301));
        vb_y_u002e_sroa_u002e_0_u002e_0_ = (_e82 + (_e228 * _e293));
        vb_x_u002e_sroa_u002e_0_u002e_0_ = (_e77 + (_e228 * _e285));
        wa_z_u002e_sroa_u002e_0_u002e_0_ = (_e74 - (_e228 * _e277));
        wa_y_u002e_sroa_u002e_0_u002e_0_ = (_e69 - (_e228 * _e269));
        wa_x_u002e_sroa_u002e_0_u002e_0_ = (_e64 - (_e228 * _e261));
        va_z_u002e_sroa_u002e_0_u002e_0_ = (_e59 - (_e228 * _e253));
        va_y_u002e_sroa_u002e_0_u002e_0_ = (_e54 - (_e228 * _e245));
        va_x_u002e_sroa_u002e_0_u002e_0_ = (_e49 - (_e228 * _e237));
    } else {
        wb_z_u002e_sroa_u002e_0_u002e_0_ = _e102;
        wb_y_u002e_sroa_u002e_0_u002e_0_ = _e97;
        wb_x_u002e_sroa_u002e_0_u002e_0_ = _e92;
        vb_z_u002e_sroa_u002e_0_u002e_0_ = _e87;
        vb_y_u002e_sroa_u002e_0_u002e_0_ = _e82;
        vb_x_u002e_sroa_u002e_0_u002e_0_ = _e77;
        wa_z_u002e_sroa_u002e_0_u002e_0_ = _e74;
        wa_y_u002e_sroa_u002e_0_u002e_0_ = _e69;
        wa_x_u002e_sroa_u002e_0_u002e_0_ = _e64;
        va_z_u002e_sroa_u002e_0_u002e_0_ = _e59;
        va_y_u002e_sroa_u002e_0_u002e_0_ = _e54;
        va_x_u002e_sroa_u002e_0_u002e_0_ = _e49;
    }
    let _e353 = wb_z_u002e_sroa_u002e_0_u002e_0_;
    let _e355 = wb_y_u002e_sroa_u002e_0_u002e_0_;
    let _e357 = wb_x_u002e_sroa_u002e_0_u002e_0_;
    let _e359 = vb_z_u002e_sroa_u002e_0_u002e_0_;
    let _e361 = vb_y_u002e_sroa_u002e_0_u002e_0_;
    let _e363 = vb_x_u002e_sroa_u002e_0_u002e_0_;
    let _e365 = wa_z_u002e_sroa_u002e_0_u002e_0_;
    let _e367 = wa_y_u002e_sroa_u002e_0_u002e_0_;
    let _e369 = wa_x_u002e_sroa_u002e_0_u002e_0_;
    let _e371 = va_z_u002e_sroa_u002e_0_u002e_0_;
    let _e373 = va_y_u002e_sroa_u002e_0_u002e_0_;
    let _e375 = va_x_u002e_sroa_u002e_0_u002e_0_;
    let _e386 = ((_e363 + cross(vec3<f32>(_e357, _e355, _e353), vec3<f32>(_e142, _e148, _e154)).x) - (_e375 + cross(vec3<f32>(_e369, _e367, _e365), vec3<f32>(_e124, _e130, _e136)).x));
    let _e397 = ((_e361 + cross(vec3<f32>(_e357, _e355, _e353), vec3<f32>(_e142, _e148, _e154)).y) - (_e373 + cross(vec3<f32>(_e369, _e367, _e365), vec3<f32>(_e124, _e130, _e136)).y));
    let _e408 = ((_e359 + cross(vec3<f32>(_e357, _e355, _e353), vec3<f32>(_e142, _e148, _e154)).z) - (_e371 + cross(vec3<f32>(_e369, _e367, _e365), vec3<f32>(_e124, _e130, _e136)).z));
    let _e414 = storage_0_1_[((_e21 + local_invocation_index) + 284u)];
    let _e415 = (_e227 * _e414);
    let _e421 = storage_0_1_[((_e21 + local_invocation_index) + 60u)];
    let _e427 = storage_0_1_[((_e21 + local_invocation_index) + 64u)];
    let _e433 = storage_0_1_[((_e21 + local_invocation_index) + 68u)];
    let _e439 = storage_0_1_[((_e21 + local_invocation_index) + 72u)];
    let _e445 = storage_0_1_[((_e21 + local_invocation_index) + 76u)];
    let _e451 = storage_0_1_[((_e21 + local_invocation_index) + 80u)];
    let _e454 = ((_e21 + local_invocation_index) + 300u);
    let _e457 = storage_0_1_[_e454];
    let _e460 = ((_e21 + local_invocation_index) + 304u);
    let _e463 = storage_0_1_[_e460];
    let _e466 = ((_e21 + local_invocation_index) + 148u);
    let _e469 = storage_0_1_[_e466];
    if (_e469 > 0f) {
        let _e477 = storage_0_1_[_e466];
        let _e479 = (_e457 - (dot(vec3<f32>(_e386, _e397, _e408), vec3<f32>(_e421, _e427, _e433)) * _e477));
        let _e483 = sqrt(((_e463 * _e463) + (_e479 * _e479)));
        if ((_e483 > _e415) & (_e483 > 0.000000000001f)) {
            clamped_u002e_sroa_u002e_0_u002e_0_1 = (_e479 * (_e415 / _e483));
        } else {
            clamped_u002e_sroa_u002e_0_u002e_0_1 = _e479;
        }
        let _e493 = clamped_u002e_sroa_u002e_0_u002e_0_1;
        let _e494 = (_e493 - _e457);
        f_z_u002e_sroa_u002e_0_u002e_0_ = ((_e433 * _e494) + 0f);
        f_y_u002e_sroa_u002e_0_u002e_0_ = ((_e427 * _e494) + 0f);
        f_x_u002e_sroa_u002e_0_u002e_0_ = ((_e421 * _e494) + 0f);
        f1_u002e_sroa_u002e_0_u002e_0_ = _e493;
    } else {
        f_z_u002e_sroa_u002e_0_u002e_0_ = 0f;
        f_y_u002e_sroa_u002e_0_u002e_0_ = 0f;
        f_x_u002e_sroa_u002e_0_u002e_0_ = 0f;
        f1_u002e_sroa_u002e_0_u002e_0_ = _e457;
    }
    let _e516 = f_z_u002e_sroa_u002e_0_u002e_0_;
    let _e518 = f_y_u002e_sroa_u002e_0_u002e_0_;
    let _e520 = f_x_u002e_sroa_u002e_0_u002e_0_;
    let _e522 = f1_u002e_sroa_u002e_0_u002e_0_;
    let _e525 = ((_e21 + local_invocation_index) + 152u);
    let _e528 = storage_0_1_[_e525];
    if (_e528 > 0f) {
        let _e536 = storage_0_1_[_e525];
        let _e538 = (_e463 - (dot(vec3<f32>(_e386, _e397, _e408), vec3<f32>(_e439, _e445, _e451)) * _e536));
        let _e542 = sqrt(((_e522 * _e522) + (_e538 * _e538)));
        if ((_e542 > _e415) & (_e542 > 0.000000000001f)) {
            clamped_u002e_sroa_u002e_0_u002e_0_ = (_e538 * (_e415 / _e542));
        } else {
            clamped_u002e_sroa_u002e_0_u002e_0_ = _e538;
        }
        let _e552 = clamped_u002e_sroa_u002e_0_u002e_0_;
        let _e553 = (_e552 - _e463);
        f_z_u002e_sroa_u002e_0_u002e_1_ = (_e516 + (_e451 * _e553));
        f_y_u002e_sroa_u002e_0_u002e_1_ = (_e518 + (_e445 * _e553));
        f_x_u002e_sroa_u002e_0_u002e_1_ = (_e520 + (_e439 * _e553));
        f2_u002e_sroa_u002e_0_u002e_0_ = _e552;
    } else {
        f_z_u002e_sroa_u002e_0_u002e_1_ = _e516;
        f_y_u002e_sroa_u002e_0_u002e_1_ = _e518;
        f_x_u002e_sroa_u002e_0_u002e_1_ = _e520;
        f2_u002e_sroa_u002e_0_u002e_0_ = _e463;
    }
    let _e569 = f_z_u002e_sroa_u002e_0_u002e_1_;
    let _e571 = f_y_u002e_sroa_u002e_0_u002e_1_;
    let _e573 = f_x_u002e_sroa_u002e_0_u002e_1_;
    let _e575 = f2_u002e_sroa_u002e_0_u002e_0_;
    if (dot(vec3<f32>(_e573, _e571, _e569), vec3<f32>(_e573, _e571, _e569)) > 0.000000000000000000000001f) {
        let _e598 = storage_0_1_[((_e21 + local_invocation_index) + 204u)];
        let _e604 = storage_0_1_[((_e21 + local_invocation_index) + 208u)];
        let _e610 = storage_0_1_[((_e21 + local_invocation_index) + 212u)];
        let _e619 = storage_0_1_[((_e21 + local_invocation_index) + 216u)];
        let _e625 = storage_0_1_[((_e21 + local_invocation_index) + 220u)];
        let _e631 = storage_0_1_[((_e21 + local_invocation_index) + 224u)];
        let _e640 = storage_0_1_[((_e21 + local_invocation_index) + 228u)];
        let _e646 = storage_0_1_[((_e21 + local_invocation_index) + 232u)];
        let _e652 = storage_0_1_[((_e21 + local_invocation_index) + 236u)];
        let _e673 = storage_0_1_[((_e21 + local_invocation_index) + 240u)];
        let _e679 = storage_0_1_[((_e21 + local_invocation_index) + 244u)];
        let _e685 = storage_0_1_[((_e21 + local_invocation_index) + 248u)];
        let _e694 = storage_0_1_[((_e21 + local_invocation_index) + 252u)];
        let _e700 = storage_0_1_[((_e21 + local_invocation_index) + 256u)];
        let _e706 = storage_0_1_[((_e21 + local_invocation_index) + 260u)];
        let _e715 = storage_0_1_[((_e21 + local_invocation_index) + 264u)];
        let _e721 = storage_0_1_[((_e21 + local_invocation_index) + 268u)];
        let _e727 = storage_0_1_[((_e21 + local_invocation_index) + 272u)];
        wb_z_u002e_sroa_u002e_0_u002e_1_ = (_e353 + dot(vec3<f32>(_e715, _e721, _e727), vec3<f32>(cross(vec3<f32>(_e142, _e148, _e154), vec3<f32>(_e573, _e571, _e569)).x, cross(vec3<f32>(_e142, _e148, _e154), vec3<f32>(_e573, _e571, _e569)).y, cross(vec3<f32>(_e142, _e148, _e154), vec3<f32>(_e573, _e571, _e569)).z)));
        wb_y_u002e_sroa_u002e_0_u002e_1_ = (_e355 + dot(vec3<f32>(_e694, _e700, _e706), vec3<f32>(cross(vec3<f32>(_e142, _e148, _e154), vec3<f32>(_e573, _e571, _e569)).x, cross(vec3<f32>(_e142, _e148, _e154), vec3<f32>(_e573, _e571, _e569)).y, cross(vec3<f32>(_e142, _e148, _e154), vec3<f32>(_e573, _e571, _e569)).z)));
        wb_x_u002e_sroa_u002e_0_u002e_1_ = (_e357 + dot(vec3<f32>(_e673, _e679, _e685), vec3<f32>(cross(vec3<f32>(_e142, _e148, _e154), vec3<f32>(_e573, _e571, _e569)).x, cross(vec3<f32>(_e142, _e148, _e154), vec3<f32>(_e573, _e571, _e569)).y, cross(vec3<f32>(_e142, _e148, _e154), vec3<f32>(_e573, _e571, _e569)).z)));
        vb_z_u002e_sroa_u002e_0_u002e_1_ = (_e359 + (_e166 * _e569));
        vb_y_u002e_sroa_u002e_0_u002e_1_ = (_e361 + (_e166 * _e571));
        vb_x_u002e_sroa_u002e_0_u002e_1_ = (_e363 + (_e166 * _e573));
        wa_z_u002e_sroa_u002e_0_u002e_1_ = (_e365 - dot(vec3<f32>(_e640, _e646, _e652), vec3<f32>(cross(vec3<f32>(_e124, _e130, _e136), vec3<f32>(_e573, _e571, _e569)).x, cross(vec3<f32>(_e124, _e130, _e136), vec3<f32>(_e573, _e571, _e569)).y, cross(vec3<f32>(_e124, _e130, _e136), vec3<f32>(_e573, _e571, _e569)).z)));
        wa_y_u002e_sroa_u002e_0_u002e_1_ = (_e367 - dot(vec3<f32>(_e619, _e625, _e631), vec3<f32>(cross(vec3<f32>(_e124, _e130, _e136), vec3<f32>(_e573, _e571, _e569)).x, cross(vec3<f32>(_e124, _e130, _e136), vec3<f32>(_e573, _e571, _e569)).y, cross(vec3<f32>(_e124, _e130, _e136), vec3<f32>(_e573, _e571, _e569)).z)));
        wa_x_u002e_sroa_u002e_0_u002e_1_ = (_e369 - dot(vec3<f32>(_e598, _e604, _e610), vec3<f32>(cross(vec3<f32>(_e124, _e130, _e136), vec3<f32>(_e573, _e571, _e569)).x, cross(vec3<f32>(_e124, _e130, _e136), vec3<f32>(_e573, _e571, _e569)).y, cross(vec3<f32>(_e124, _e130, _e136), vec3<f32>(_e573, _e571, _e569)).z)));
        va_z_u002e_sroa_u002e_0_u002e_1_ = (_e371 - (_e160 * _e569));
        va_y_u002e_sroa_u002e_0_u002e_1_ = (_e373 - (_e160 * _e571));
        va_x_u002e_sroa_u002e_0_u002e_1_ = (_e375 - (_e160 * _e573));
    } else {
        wb_z_u002e_sroa_u002e_0_u002e_1_ = _e353;
        wb_y_u002e_sroa_u002e_0_u002e_1_ = _e355;
        wb_x_u002e_sroa_u002e_0_u002e_1_ = _e357;
        vb_z_u002e_sroa_u002e_0_u002e_1_ = _e359;
        vb_y_u002e_sroa_u002e_0_u002e_1_ = _e361;
        vb_x_u002e_sroa_u002e_0_u002e_1_ = _e363;
        wa_z_u002e_sroa_u002e_0_u002e_1_ = _e365;
        wa_y_u002e_sroa_u002e_0_u002e_1_ = _e367;
        wa_x_u002e_sroa_u002e_0_u002e_1_ = _e369;
        va_z_u002e_sroa_u002e_0_u002e_1_ = _e371;
        va_y_u002e_sroa_u002e_0_u002e_1_ = _e373;
        va_x_u002e_sroa_u002e_0_u002e_1_ = _e375;
    }
    let _e774 = wb_z_u002e_sroa_u002e_0_u002e_1_;
    let _e776 = wb_y_u002e_sroa_u002e_0_u002e_1_;
    let _e778 = wb_x_u002e_sroa_u002e_0_u002e_1_;
    let _e780 = vb_z_u002e_sroa_u002e_0_u002e_1_;
    let _e782 = vb_y_u002e_sroa_u002e_0_u002e_1_;
    let _e784 = vb_x_u002e_sroa_u002e_0_u002e_1_;
    let _e786 = wa_z_u002e_sroa_u002e_0_u002e_1_;
    let _e788 = wa_y_u002e_sroa_u002e_0_u002e_1_;
    let _e790 = wa_x_u002e_sroa_u002e_0_u002e_1_;
    let _e792 = va_z_u002e_sroa_u002e_0_u002e_1_;
    let _e794 = va_y_u002e_sroa_u002e_0_u002e_1_;
    let _e796 = va_x_u002e_sroa_u002e_0_u002e_1_;
    if (((_e6 + 1u) == _e9) & (_e12 != 0u)) {
        let _e808 = storage_0_1_[((_e21 + local_invocation_index) + 276u)];
        if (_e808 > 0f) {
            let _e848 = (_e172 * (_e808 - dot(vec3<f32>(((_e784 + cross(vec3<f32>(_e778, _e776, _e774), vec3<f32>(_e142, _e148, _e154)).x) - (_e796 + cross(vec3<f32>(_e790, _e788, _e786), vec3<f32>(_e124, _e130, _e136)).x)), ((_e782 + cross(vec3<f32>(_e778, _e776, _e774), vec3<f32>(_e142, _e148, _e154)).y) - (_e794 + cross(vec3<f32>(_e790, _e788, _e786), vec3<f32>(_e124, _e130, _e136)).y)), ((_e780 + cross(vec3<f32>(_e778, _e776, _e774), vec3<f32>(_e142, _e148, _e154)).z) - (_e792 + cross(vec3<f32>(_e790, _e788, _e786), vec3<f32>(_e124, _e130, _e136)).z))), vec3<f32>(_e106, _e112, _e118))));
            if (_e848 > 0f) {
                let _e856 = storage_0_1_[((_e21 + local_invocation_index) + 156u)];
                let _e864 = storage_0_1_[((_e21 + local_invocation_index) + 160u)];
                let _e872 = storage_0_1_[((_e21 + local_invocation_index) + 164u)];
                let _e880 = storage_0_1_[((_e21 + local_invocation_index) + 180u)];
                let _e888 = storage_0_1_[((_e21 + local_invocation_index) + 184u)];
                let _e896 = storage_0_1_[((_e21 + local_invocation_index) + 188u)];
                let _e904 = storage_0_1_[((_e21 + local_invocation_index) + 168u)];
                let _e912 = storage_0_1_[((_e21 + local_invocation_index) + 172u)];
                let _e920 = storage_0_1_[((_e21 + local_invocation_index) + 176u)];
                let _e928 = storage_0_1_[((_e21 + local_invocation_index) + 192u)];
                let _e936 = storage_0_1_[((_e21 + local_invocation_index) + 196u)];
                let _e944 = storage_0_1_[((_e21 + local_invocation_index) + 200u)];
                wb_z_u002e_sroa_u002e_0_u002e_2_ = (_e774 + (_e848 * _e944));
                wb_y_u002e_sroa_u002e_0_u002e_2_ = (_e776 + (_e848 * _e936));
                wb_x_u002e_sroa_u002e_0_u002e_2_ = (_e778 + (_e848 * _e928));
                vb_z_u002e_sroa_u002e_0_u002e_2_ = (_e780 + (_e848 * _e920));
                vb_y_u002e_sroa_u002e_0_u002e_2_ = (_e782 + (_e848 * _e912));
                vb_x_u002e_sroa_u002e_0_u002e_2_ = (_e784 + (_e848 * _e904));
                wa_z_u002e_sroa_u002e_0_u002e_2_ = (_e786 - (_e848 * _e896));
                wa_y_u002e_sroa_u002e_0_u002e_2_ = (_e788 - (_e848 * _e888));
                wa_x_u002e_sroa_u002e_0_u002e_2_ = (_e790 - (_e848 * _e880));
                va_z_u002e_sroa_u002e_0_u002e_2_ = (_e792 - (_e848 * _e872));
                va_y_u002e_sroa_u002e_0_u002e_2_ = (_e794 - (_e848 * _e864));
                va_x_u002e_sroa_u002e_0_u002e_2_ = (_e796 - (_e848 * _e856));
            } else {
                wb_z_u002e_sroa_u002e_0_u002e_2_ = _e774;
                wb_y_u002e_sroa_u002e_0_u002e_2_ = _e776;
                wb_x_u002e_sroa_u002e_0_u002e_2_ = _e778;
                vb_z_u002e_sroa_u002e_0_u002e_2_ = _e780;
                vb_y_u002e_sroa_u002e_0_u002e_2_ = _e782;
                vb_x_u002e_sroa_u002e_0_u002e_2_ = _e784;
                wa_z_u002e_sroa_u002e_0_u002e_2_ = _e786;
                wa_y_u002e_sroa_u002e_0_u002e_2_ = _e788;
                wa_x_u002e_sroa_u002e_0_u002e_2_ = _e790;
                va_z_u002e_sroa_u002e_0_u002e_2_ = _e792;
                va_y_u002e_sroa_u002e_0_u002e_2_ = _e794;
                va_x_u002e_sroa_u002e_0_u002e_2_ = _e796;
            }
        } else {
            wb_z_u002e_sroa_u002e_0_u002e_2_ = _e774;
            wb_y_u002e_sroa_u002e_0_u002e_2_ = _e776;
            wb_x_u002e_sroa_u002e_0_u002e_2_ = _e778;
            vb_z_u002e_sroa_u002e_0_u002e_2_ = _e780;
            vb_y_u002e_sroa_u002e_0_u002e_2_ = _e782;
            vb_x_u002e_sroa_u002e_0_u002e_2_ = _e784;
            wa_z_u002e_sroa_u002e_0_u002e_2_ = _e786;
            wa_y_u002e_sroa_u002e_0_u002e_2_ = _e788;
            wa_x_u002e_sroa_u002e_0_u002e_2_ = _e790;
            va_z_u002e_sroa_u002e_0_u002e_2_ = _e792;
            va_y_u002e_sroa_u002e_0_u002e_2_ = _e794;
            va_x_u002e_sroa_u002e_0_u002e_2_ = _e796;
        }
    } else {
        wb_z_u002e_sroa_u002e_0_u002e_2_ = _e774;
        wb_y_u002e_sroa_u002e_0_u002e_2_ = _e776;
        wb_x_u002e_sroa_u002e_0_u002e_2_ = _e778;
        vb_z_u002e_sroa_u002e_0_u002e_2_ = _e780;
        vb_y_u002e_sroa_u002e_0_u002e_2_ = _e782;
        vb_x_u002e_sroa_u002e_0_u002e_2_ = _e784;
        wa_z_u002e_sroa_u002e_0_u002e_2_ = _e786;
        wa_y_u002e_sroa_u002e_0_u002e_2_ = _e788;
        wa_x_u002e_sroa_u002e_0_u002e_2_ = _e790;
        va_z_u002e_sroa_u002e_0_u002e_2_ = _e792;
        va_y_u002e_sroa_u002e_0_u002e_2_ = _e794;
        va_x_u002e_sroa_u002e_0_u002e_2_ = _e796;
    }
    let _e996 = wb_z_u002e_sroa_u002e_0_u002e_2_;
    let _e998 = wb_y_u002e_sroa_u002e_0_u002e_2_;
    let _e1000 = wb_x_u002e_sroa_u002e_0_u002e_2_;
    let _e1002 = vb_z_u002e_sroa_u002e_0_u002e_2_;
    let _e1004 = vb_y_u002e_sroa_u002e_0_u002e_2_;
    let _e1006 = vb_x_u002e_sroa_u002e_0_u002e_2_;
    let _e1008 = wa_z_u002e_sroa_u002e_0_u002e_2_;
    let _e1010 = wa_y_u002e_sroa_u002e_0_u002e_2_;
    let _e1012 = wa_x_u002e_sroa_u002e_0_u002e_2_;
    let _e1014 = va_z_u002e_sroa_u002e_0_u002e_2_;
    let _e1016 = va_y_u002e_sroa_u002e_0_u002e_2_;
    let _e1018 = va_x_u002e_sroa_u002e_0_u002e_2_;
    storage_0_0_[_e37] = _e1018;
    storage_0_0_[_e51] = _e1016;
    storage_0_0_[_e56] = _e1014;
    storage_0_0_[_e61] = _e1012;
    storage_0_0_[_e66] = _e1010;
    storage_0_0_[_e71] = _e1008;
    storage_0_0_[_e46] = _e1006;
    storage_0_0_[_e79] = _e1004;
    storage_0_0_[_e84] = _e1002;
    storage_0_0_[_e89] = _e1000;
    storage_0_0_[_e94] = _e998;
    storage_0_0_[_e99] = _e996;
    storage_0_1_[_e181] = _e227;
    storage_0_1_[_e454] = _e522;
    storage_0_1_[_e460] = _e575;
    return;
}

struct UniformStruct0_ {
    f0_: vec4<f32>,
    f1_: vec4<f32>,
    f2_: vec4<f32>,
    f3_: vec4<f32>,
    f4_: vec4<f32>,
    f5_: vec4<f32>,
    f6_: vec4<f32>,
    f7_: vec4<f32>,
    f8_: vec4<f32>,
    f9_: vec4<f32>,
    f10_: vec4<f32>,
    f11_: vec4<f32>,
    f12_: vec4<f32>,
}

struct UniformStruct1_ {
    f0_: f32,
    f1_: f32,
    f2_: f32,
    f3_: f32,
}

@group(0) @binding(0)
var tex_0_0_: texture_depth_multisampled_2d;
@group(0) @binding(2)
var<uniform> uniform_struct_0_2_: UniformStruct0_;
@group(0) @binding(1)
var tex_0_1_: texture_multisampled_2d<f32>;
@group(0) @binding(3)
var<uniform> uniform_struct_0_3_: UniformStruct1_;

@fragment
fn fs_main(@builtin(position) position: vec4<f32>, @location(0) uv: vec2<f32>) -> @location(0) vec4<f32> {
    var cos_h_u002e_sroa_u002e_0_u002e_0_: f32;
    var cos_h_u002e_sroa_u002e_0_u002e_0_1: f32;
    var fragment_out: vec4<f32>;
    var horizon_neg_u002e_sroa_u002e_0_: f32;
    var horizon_pos_u002e_sroa_u002e_0_: f32;
    var out_u002e_10_: f32;
    var out_u002e_14_: f32;
    var out_u002e_17_: f32;
    var slice_u002e_sroa_u002e_0_: u32;
    var step_u002e_sroa_u002e_0_: u32;
    var visibility_u002e_sroa_u002e_0_: f32;

    let _e5 = textureDimensions(tex_0_0_);
    let _e8 = f32(bitcast<i32>(_e5.x));
    let _e11 = f32(bitcast<i32>(_e5.y));
    let _e13 = u32((uv.x * _e8));
    let _e15 = u32((uv.y * _e11));
    let _e20 = textureLoad(tex_0_0_, vec2<i32>(bitcast<i32>(_e13), bitcast<i32>(_e15)), 0u);
    let _e24 = uniform_struct_0_2_.f8_.w;
    if select((_e20 >= 1f), (_e20 <= 0f), (_e24 < 0.5f)) {
        fragment_out = vec4<f32>(1f, 1f, 1f, 1f);
    } else {
        let _e43 = textureLoad(tex_0_1_, vec2<i32>(bitcast<i32>(_e13), bitcast<i32>(_e15)), 0u);
        let _e49 = textureLoad(tex_0_1_, vec2<i32>(bitcast<i32>(_e13), bitcast<i32>(_e15)), 0u);
        let _e55 = ((1f - abs(_e43.x)) - abs(_e49.y));
        let _e58 = max(-(_e55), 0f);
        let _e62 = -(_e58);
        let _e64 = (_e43.x + select(_e62, _e58, !((_e43.x >= 0f))));
        let _e69 = (_e49.y + select(_e62, _e58, !((_e49.y >= 0f))));
        let _e82 = ((uv.x * 2f) + -1f);
        let _e86 = (1f - (uv.y * 2f));
        let _e90 = uniform_struct_0_2_.f4_.x;
        let _e95 = uniform_struct_0_2_.f5_.x;
        let _e101 = uniform_struct_0_2_.f6_.x;
        let _e107 = uniform_struct_0_2_.f7_.x;
        let _e112 = uniform_struct_0_2_.f4_.w;
        let _e117 = uniform_struct_0_2_.f5_.w;
        let _e123 = uniform_struct_0_2_.f6_.w;
        let _e129 = uniform_struct_0_2_.f7_.w;
        let _e131 = ((_e107 + (((_e82 * _e90) + (_e86 * _e95)) + (_e20 * _e101))) / (_e129 + (((_e82 * _e112) + (_e86 * _e117)) + (_e20 * _e123))));
        let _e135 = uniform_struct_0_2_.f4_.y;
        let _e140 = uniform_struct_0_2_.f5_.y;
        let _e146 = uniform_struct_0_2_.f6_.y;
        let _e152 = uniform_struct_0_2_.f7_.y;
        let _e157 = uniform_struct_0_2_.f4_.w;
        let _e162 = uniform_struct_0_2_.f5_.w;
        let _e168 = uniform_struct_0_2_.f6_.w;
        let _e174 = uniform_struct_0_2_.f7_.w;
        let _e176 = ((_e152 + (((_e82 * _e135) + (_e86 * _e140)) + (_e20 * _e146))) / (_e174 + (((_e82 * _e157) + (_e86 * _e162)) + (_e20 * _e168))));
        let _e180 = uniform_struct_0_2_.f4_.z;
        let _e185 = uniform_struct_0_2_.f5_.z;
        let _e191 = uniform_struct_0_2_.f6_.z;
        let _e197 = uniform_struct_0_2_.f7_.z;
        let _e202 = uniform_struct_0_2_.f4_.w;
        let _e207 = uniform_struct_0_2_.f5_.w;
        let _e213 = uniform_struct_0_2_.f6_.w;
        let _e219 = uniform_struct_0_2_.f7_.w;
        let _e221 = ((_e197 + (((_e82 * _e180) + (_e86 * _e185)) + (_e20 * _e191))) / (_e219 + (((_e82 * _e202) + (_e86 * _e207)) + (_e20 * _e213))));
        let _e225 = uniform_struct_0_2_.f8_.x;
        let _e229 = uniform_struct_0_2_.f8_.y;
        let _e233 = uniform_struct_0_2_.f8_.z;
        let _e234 = (_e225 - _e131);
        let _e235 = (_e229 - _e176);
        let _e236 = (_e233 - _e221);
        let _e240 = max(length(vec3<f32>(_e234, _e235, _e236)), 0.000001f);
        let _e241 = (_e234 / _e240);
        let _e242 = (_e235 / _e240);
        let _e243 = (_e236 / _e240);
        let _e245 = (1f / _e8);
        let _e250 = (((uv.x + _e245) * 2f) + -1f);
        let _e254 = uniform_struct_0_2_.f4_.x;
        let _e259 = uniform_struct_0_2_.f5_.x;
        let _e265 = uniform_struct_0_2_.f6_.x;
        let _e271 = uniform_struct_0_2_.f7_.x;
        let _e276 = uniform_struct_0_2_.f4_.w;
        let _e281 = uniform_struct_0_2_.f5_.w;
        let _e287 = uniform_struct_0_2_.f6_.w;
        let _e293 = uniform_struct_0_2_.f7_.w;
        let _e299 = uniform_struct_0_2_.f4_.y;
        let _e304 = uniform_struct_0_2_.f5_.y;
        let _e310 = uniform_struct_0_2_.f6_.y;
        let _e316 = uniform_struct_0_2_.f7_.y;
        let _e321 = uniform_struct_0_2_.f4_.w;
        let _e326 = uniform_struct_0_2_.f5_.w;
        let _e332 = uniform_struct_0_2_.f6_.w;
        let _e338 = uniform_struct_0_2_.f7_.w;
        let _e344 = uniform_struct_0_2_.f4_.z;
        let _e349 = uniform_struct_0_2_.f5_.z;
        let _e355 = uniform_struct_0_2_.f6_.z;
        let _e361 = uniform_struct_0_2_.f7_.z;
        let _e366 = uniform_struct_0_2_.f4_.w;
        let _e371 = uniform_struct_0_2_.f5_.w;
        let _e377 = uniform_struct_0_2_.f6_.w;
        let _e383 = uniform_struct_0_2_.f7_.w;
        let _e392 = (1f - ((uv.y + (1f / _e11)) * 2f));
        let _e396 = uniform_struct_0_2_.f4_.x;
        let _e401 = uniform_struct_0_2_.f5_.x;
        let _e407 = uniform_struct_0_2_.f6_.x;
        let _e413 = uniform_struct_0_2_.f7_.x;
        let _e418 = uniform_struct_0_2_.f4_.w;
        let _e423 = uniform_struct_0_2_.f5_.w;
        let _e429 = uniform_struct_0_2_.f6_.w;
        let _e435 = uniform_struct_0_2_.f7_.w;
        let _e441 = uniform_struct_0_2_.f4_.y;
        let _e446 = uniform_struct_0_2_.f5_.y;
        let _e452 = uniform_struct_0_2_.f6_.y;
        let _e458 = uniform_struct_0_2_.f7_.y;
        let _e463 = uniform_struct_0_2_.f4_.w;
        let _e468 = uniform_struct_0_2_.f5_.w;
        let _e474 = uniform_struct_0_2_.f6_.w;
        let _e480 = uniform_struct_0_2_.f7_.w;
        let _e486 = uniform_struct_0_2_.f4_.z;
        let _e491 = uniform_struct_0_2_.f5_.z;
        let _e497 = uniform_struct_0_2_.f6_.z;
        let _e503 = uniform_struct_0_2_.f7_.z;
        let _e508 = uniform_struct_0_2_.f4_.w;
        let _e513 = uniform_struct_0_2_.f5_.w;
        let _e519 = uniform_struct_0_2_.f6_.w;
        let _e525 = uniform_struct_0_2_.f7_.w;
        let _e530 = ((((_e271 + (((_e250 * _e254) + (_e86 * _e259)) + (_e20 * _e265))) / (_e293 + (((_e250 * _e276) + (_e86 * _e281)) + (_e20 * _e287)))) - _e131) + 0.000001f);
        let _e531 = (((_e316 + (((_e250 * _e299) + (_e86 * _e304)) + (_e20 * _e310))) / (_e338 + (((_e250 * _e321) + (_e86 * _e326)) + (_e20 * _e332)))) - _e176);
        let _e532 = (((_e361 + (((_e250 * _e344) + (_e86 * _e349)) + (_e20 * _e355))) / (_e383 + (((_e250 * _e366) + (_e86 * _e371)) + (_e20 * _e377)))) - _e221);
        let _e542 = (((_e413 + (((_e82 * _e396) + (_e392 * _e401)) + (_e20 * _e407))) / (_e435 + (((_e82 * _e418) + (_e392 * _e423)) + (_e20 * _e429)))) - _e131);
        let _e545 = ((((_e458 + (((_e82 * _e441) + (_e392 * _e446)) + (_e20 * _e452))) / (_e480 + (((_e82 * _e463) + (_e392 * _e468)) + (_e20 * _e474)))) - _e176) + 0.000001f);
        let _e546 = (((_e503 + (((_e82 * _e486) + (_e392 * _e491)) + (_e20 * _e497))) / (_e525 + (((_e82 * _e508) + (_e392 * _e513)) + (_e20 * _e519)))) - _e221);
        let _e558 = uniform_struct_0_3_.f0_;
        let _e561 = uniform_struct_0_3_.f1_;
        let _e563 = (_e131 + (normalize(vec3<f32>(_e530, _e531, _e532)).x * _e558));
        let _e565 = (_e176 + (normalize(vec3<f32>(_e530, _e531, _e532)).y * _e558));
        let _e567 = (_e221 + (normalize(vec3<f32>(_e530, _e531, _e532)).z * _e558));
        let _e571 = uniform_struct_0_2_.f0_.x;
        let _e576 = uniform_struct_0_2_.f1_.x;
        let _e582 = uniform_struct_0_2_.f2_.x;
        let _e588 = uniform_struct_0_2_.f3_.x;
        let _e593 = uniform_struct_0_2_.f0_.y;
        let _e598 = uniform_struct_0_2_.f1_.y;
        let _e604 = uniform_struct_0_2_.f2_.y;
        let _e610 = uniform_struct_0_2_.f3_.y;
        let _e615 = uniform_struct_0_2_.f0_.w;
        let _e620 = uniform_struct_0_2_.f1_.w;
        let _e626 = uniform_struct_0_2_.f2_.w;
        let _e632 = uniform_struct_0_2_.f3_.w;
        let _e635 = max((_e632 + (((_e563 * _e615) + (_e565 * _e620)) + (_e567 * _e626))), 0.000001f);
        visibility_u002e_sroa_u002e_0_ = 0f;
        slice_u002e_sroa_u002e_0_ = 0u;
        loop {
            let _e686 = visibility_u002e_sroa_u002e_0_;
            let _e688 = slice_u002e_sroa_u002e_0_;
            let _e692 = ((fract((fract(dot(vec2<f32>(f32(_e13), f32(_e15)), vec2<f32>(0.06711056f, 0.00583715f))) * 52.982918f)) * 3.1415927f) + (f32(_e688) * 1.5707964f));
            let _e693 = cos(_e692);
            let _e694 = sin(_e692);
            let _e697 = ((normalize(vec3<f32>(_e530, _e531, _e532)).x * _e693) + (normalize(vec3<f32>(_e542, _e545, _e546)).x * _e694));
            let _e700 = ((normalize(vec3<f32>(_e530, _e531, _e532)).y * _e693) + (normalize(vec3<f32>(_e542, _e545, _e546)).y * _e694));
            let _e703 = ((normalize(vec3<f32>(_e530, _e531, _e532)).z * _e693) + (normalize(vec3<f32>(_e542, _e545, _e546)).z * _e694));
            let _e718 = (cross(vec3<f32>(normalize(vec3<f32>(_e697, _e700, _e703)).x, normalize(vec3<f32>(_e697, _e700, _e703)).y, normalize(vec3<f32>(_e697, _e700, _e703)).z), vec3<f32>(_e241, _e242, _e243)).x + 0.000001f);
            let _e738 = dot(vec3<f32>(normalize(vec3<f32>(_e64, _e69, _e55)).x, normalize(vec3<f32>(_e64, _e69, _e55)).y, normalize(vec3<f32>(_e64, _e69, _e55)).z), vec3<f32>(normalize(vec3<f32>(_e718, cross(vec3<f32>(normalize(vec3<f32>(_e697, _e700, _e703)).x, normalize(vec3<f32>(_e697, _e700, _e703)).y, normalize(vec3<f32>(_e697, _e700, _e703)).z), vec3<f32>(_e241, _e242, _e243)).y, cross(vec3<f32>(normalize(vec3<f32>(_e697, _e700, _e703)).x, normalize(vec3<f32>(_e697, _e700, _e703)).y, normalize(vec3<f32>(_e697, _e700, _e703)).z), vec3<f32>(_e241, _e242, _e243)).z)).x, normalize(vec3<f32>(_e718, cross(vec3<f32>(normalize(vec3<f32>(_e697, _e700, _e703)).x, normalize(vec3<f32>(_e697, _e700, _e703)).y, normalize(vec3<f32>(_e697, _e700, _e703)).z), vec3<f32>(_e241, _e242, _e243)).y, cross(vec3<f32>(normalize(vec3<f32>(_e697, _e700, _e703)).x, normalize(vec3<f32>(_e697, _e700, _e703)).y, normalize(vec3<f32>(_e697, _e700, _e703)).z), vec3<f32>(_e241, _e242, _e243)).z)).y, normalize(vec3<f32>(_e718, cross(vec3<f32>(normalize(vec3<f32>(_e697, _e700, _e703)).x, normalize(vec3<f32>(_e697, _e700, _e703)).y, normalize(vec3<f32>(_e697, _e700, _e703)).z), vec3<f32>(_e241, _e242, _e243)).y, cross(vec3<f32>(normalize(vec3<f32>(_e697, _e700, _e703)).x, normalize(vec3<f32>(_e697, _e700, _e703)).y, normalize(vec3<f32>(_e697, _e700, _e703)).z), vec3<f32>(_e241, _e242, _e243)).z)).z));
            let _e740 = (normalize(vec3<f32>(_e64, _e69, _e55)).x - (normalize(vec3<f32>(_e718, cross(vec3<f32>(normalize(vec3<f32>(_e697, _e700, _e703)).x, normalize(vec3<f32>(_e697, _e700, _e703)).y, normalize(vec3<f32>(_e697, _e700, _e703)).z), vec3<f32>(_e241, _e242, _e243)).y, cross(vec3<f32>(normalize(vec3<f32>(_e697, _e700, _e703)).x, normalize(vec3<f32>(_e697, _e700, _e703)).y, normalize(vec3<f32>(_e697, _e700, _e703)).z), vec3<f32>(_e241, _e242, _e243)).z)).x * _e738));
            let _e742 = (normalize(vec3<f32>(_e64, _e69, _e55)).y - (normalize(vec3<f32>(_e718, cross(vec3<f32>(normalize(vec3<f32>(_e697, _e700, _e703)).x, normalize(vec3<f32>(_e697, _e700, _e703)).y, normalize(vec3<f32>(_e697, _e700, _e703)).z), vec3<f32>(_e241, _e242, _e243)).y, cross(vec3<f32>(normalize(vec3<f32>(_e697, _e700, _e703)).x, normalize(vec3<f32>(_e697, _e700, _e703)).y, normalize(vec3<f32>(_e697, _e700, _e703)).z), vec3<f32>(_e241, _e242, _e243)).z)).y * _e738));
            let _e744 = (normalize(vec3<f32>(_e64, _e69, _e55)).z - (normalize(vec3<f32>(_e718, cross(vec3<f32>(normalize(vec3<f32>(_e697, _e700, _e703)).x, normalize(vec3<f32>(_e697, _e700, _e703)).y, normalize(vec3<f32>(_e697, _e700, _e703)).z), vec3<f32>(_e241, _e242, _e243)).y, cross(vec3<f32>(normalize(vec3<f32>(_e697, _e700, _e703)).x, normalize(vec3<f32>(_e697, _e700, _e703)).y, normalize(vec3<f32>(_e697, _e700, _e703)).z), vec3<f32>(_e241, _e242, _e243)).z)).z * _e738));
            let _e748 = max(length(vec3<f32>(_e740, _e742, _e744)), 0.000001f);
            let _e761 = (sign(dot(vec3<f32>(normalize(vec3<f32>(_e697, _e700, _e703)).x, normalize(vec3<f32>(_e697, _e700, _e703)).y, normalize(vec3<f32>(_e697, _e700, _e703)).z), vec3<f32>(_e740, _e742, _e744))) * acos(clamp((dot(vec3<f32>(_e740, _e742, _e744), vec3<f32>(_e241, _e242, _e243)) / _e748), 0f, 1f)));
            let _e764 = cos((_e761 + 1.5707964f));
            let _e767 = cos((_e761 + -1.5707964f));
            horizon_pos_u002e_sroa_u002e_0_ = _e764;
            horizon_neg_u002e_sroa_u002e_0_ = _e767;
            step_u002e_sroa_u002e_0_ = 1u;
            loop {
                let _e773 = horizon_pos_u002e_sroa_u002e_0_;
                let _e775 = horizon_neg_u002e_sroa_u002e_0_;
                let _e777 = step_u002e_sroa_u002e_0_;
                let _e781 = ((max(length(vec3<f32>((((((_e588 + (((_e571 * _e563) + (_e565 * _e576)) + (_e567 * _e582))) / _e635) * 0.5f) + 0.5f) - uv.x), ((0.5f - (((_e610 + (((_e563 * _e593) + (_e565 * _e598)) + (_e567 * _e604))) / _e635) * 0.5f)) - uv.y), 0f)), _e245) * f32(_e777)) * 0.25f);
                let _e782 = (_e693 * _e781);
                let _e783 = (_e694 * _e781);
                let _e784 = (uv.x + _e782);
                let _e785 = (uv.y + _e783);
                if ((_e785 <= 1f) & ((_e784 <= 1f) & ((_e784 >= 0f) & (_e785 >= 0f)))) {
                    let _e808 = textureLoad(tex_0_0_, vec2<i32>(bitcast<i32>(min(u32((_e784 * _e8)), u32((_e8 + -1f)))), bitcast<i32>(min(u32((_e785 * _e11)), u32((_e11 + -1f))))), 0u);
                    let _e812 = uniform_struct_0_2_.f8_.w;
                    if select(!((_e808 >= 1f)), !((_e808 <= 0f)), (_e812 < 0.5f)) {
                        let _e825 = ((_e784 * 2f) + -1f);
                        let _e829 = (1f - (_e785 * 2f));
                        let _e833 = uniform_struct_0_2_.f4_.x;
                        let _e838 = uniform_struct_0_2_.f5_.x;
                        let _e844 = uniform_struct_0_2_.f6_.x;
                        let _e850 = uniform_struct_0_2_.f7_.x;
                        let _e855 = uniform_struct_0_2_.f4_.w;
                        let _e860 = uniform_struct_0_2_.f5_.w;
                        let _e866 = uniform_struct_0_2_.f6_.w;
                        let _e872 = uniform_struct_0_2_.f7_.w;
                        let _e878 = uniform_struct_0_2_.f4_.y;
                        let _e883 = uniform_struct_0_2_.f5_.y;
                        let _e889 = uniform_struct_0_2_.f6_.y;
                        let _e895 = uniform_struct_0_2_.f7_.y;
                        let _e900 = uniform_struct_0_2_.f4_.w;
                        let _e905 = uniform_struct_0_2_.f5_.w;
                        let _e911 = uniform_struct_0_2_.f6_.w;
                        let _e917 = uniform_struct_0_2_.f7_.w;
                        let _e923 = uniform_struct_0_2_.f4_.z;
                        let _e928 = uniform_struct_0_2_.f5_.z;
                        let _e934 = uniform_struct_0_2_.f6_.z;
                        let _e940 = uniform_struct_0_2_.f7_.z;
                        let _e945 = uniform_struct_0_2_.f4_.w;
                        let _e950 = uniform_struct_0_2_.f5_.w;
                        let _e956 = uniform_struct_0_2_.f6_.w;
                        let _e962 = uniform_struct_0_2_.f7_.w;
                        let _e965 = (((_e850 + (((_e825 * _e833) + (_e829 * _e838)) + (_e808 * _e844))) / (_e872 + (((_e825 * _e855) + (_e829 * _e860)) + (_e808 * _e866)))) - _e131);
                        let _e966 = (((_e895 + (((_e825 * _e878) + (_e829 * _e883)) + (_e808 * _e889))) / (_e917 + (((_e825 * _e900) + (_e829 * _e905)) + (_e808 * _e911)))) - _e176);
                        let _e967 = (((_e940 + (((_e825 * _e923) + (_e829 * _e928)) + (_e808 * _e934))) / (_e962 + (((_e825 * _e945) + (_e829 * _e950)) + (_e808 * _e956)))) - _e221);
                        let _e969 = length(vec3<f32>(_e965, _e966, _e967));
                        if ((_e969 > 0.000001f) & (_e969 < _e558)) {
                            cos_h_u002e_sroa_u002e_0_u002e_0_1 = mix(_e764, dot(vec3<f32>((_e965 / _e969), (_e966 / _e969), (_e967 / _e969)), vec3<f32>(_e241, _e242, _e243)), clamp((1f - (_e969 / max(_e558, 0.000001f))), 0f, 1f));
                        } else {
                            cos_h_u002e_sroa_u002e_0_u002e_0_1 = -1f;
                        }
                    } else {
                        cos_h_u002e_sroa_u002e_0_u002e_0_1 = -1f;
                    }
                } else {
                    cos_h_u002e_sroa_u002e_0_u002e_0_1 = -1f;
                }
                let _e995 = cos_h_u002e_sroa_u002e_0_u002e_0_1;
                let _e996 = max(_e773, _e995);
                out_u002e_14_ = _e996;
                let _e998 = (uv.x - _e782);
                let _e999 = (uv.y - _e783);
                if ((_e999 <= 1f) & ((_e998 <= 1f) & ((_e998 >= 0f) & (_e999 >= 0f)))) {
                    let _e1022 = textureLoad(tex_0_0_, vec2<i32>(bitcast<i32>(min(u32((_e998 * _e8)), u32((_e8 + -1f)))), bitcast<i32>(min(u32((_e999 * _e11)), u32((_e11 + -1f))))), 0u);
                    let _e1026 = uniform_struct_0_2_.f8_.w;
                    if select(!((_e1022 >= 1f)), !((_e1022 <= 0f)), (_e1026 < 0.5f)) {
                        let _e1039 = ((_e998 * 2f) + -1f);
                        let _e1043 = (1f - (_e999 * 2f));
                        let _e1047 = uniform_struct_0_2_.f4_.x;
                        let _e1052 = uniform_struct_0_2_.f5_.x;
                        let _e1058 = uniform_struct_0_2_.f6_.x;
                        let _e1064 = uniform_struct_0_2_.f7_.x;
                        let _e1069 = uniform_struct_0_2_.f4_.w;
                        let _e1074 = uniform_struct_0_2_.f5_.w;
                        let _e1080 = uniform_struct_0_2_.f6_.w;
                        let _e1086 = uniform_struct_0_2_.f7_.w;
                        let _e1092 = uniform_struct_0_2_.f4_.y;
                        let _e1097 = uniform_struct_0_2_.f5_.y;
                        let _e1103 = uniform_struct_0_2_.f6_.y;
                        let _e1109 = uniform_struct_0_2_.f7_.y;
                        let _e1114 = uniform_struct_0_2_.f4_.w;
                        let _e1119 = uniform_struct_0_2_.f5_.w;
                        let _e1125 = uniform_struct_0_2_.f6_.w;
                        let _e1131 = uniform_struct_0_2_.f7_.w;
                        let _e1137 = uniform_struct_0_2_.f4_.z;
                        let _e1142 = uniform_struct_0_2_.f5_.z;
                        let _e1148 = uniform_struct_0_2_.f6_.z;
                        let _e1154 = uniform_struct_0_2_.f7_.z;
                        let _e1159 = uniform_struct_0_2_.f4_.w;
                        let _e1164 = uniform_struct_0_2_.f5_.w;
                        let _e1170 = uniform_struct_0_2_.f6_.w;
                        let _e1176 = uniform_struct_0_2_.f7_.w;
                        let _e1179 = (((_e1064 + (((_e1039 * _e1047) + (_e1043 * _e1052)) + (_e1022 * _e1058))) / (_e1086 + (((_e1039 * _e1069) + (_e1043 * _e1074)) + (_e1022 * _e1080)))) - _e131);
                        let _e1180 = (((_e1109 + (((_e1039 * _e1092) + (_e1043 * _e1097)) + (_e1022 * _e1103))) / (_e1131 + (((_e1039 * _e1114) + (_e1043 * _e1119)) + (_e1022 * _e1125)))) - _e176);
                        let _e1181 = (((_e1154 + (((_e1039 * _e1137) + (_e1043 * _e1142)) + (_e1022 * _e1148))) / (_e1176 + (((_e1039 * _e1159) + (_e1043 * _e1164)) + (_e1022 * _e1170)))) - _e221);
                        let _e1183 = length(vec3<f32>(_e1179, _e1180, _e1181));
                        if ((_e1183 > 0.000001f) & (_e1183 < _e558)) {
                            cos_h_u002e_sroa_u002e_0_u002e_0_ = mix(_e767, dot(vec3<f32>((_e1179 / _e1183), (_e1180 / _e1183), (_e1181 / _e1183)), vec3<f32>(_e241, _e242, _e243)), clamp((1f - (_e1183 / max(_e558, 0.000001f))), 0f, 1f));
                        } else {
                            cos_h_u002e_sroa_u002e_0_u002e_0_ = -1f;
                        }
                    } else {
                        cos_h_u002e_sroa_u002e_0_u002e_0_ = -1f;
                    }
                } else {
                    cos_h_u002e_sroa_u002e_0_u002e_0_ = -1f;
                }
                let _e1209 = cos_h_u002e_sroa_u002e_0_u002e_0_;
                let _e1210 = max(_e775, _e1209);
                out_u002e_17_ = _e1210;
                let _e1213 = (_e777 + 1u);
                if (_e1213 == 5u) {
                    break;
                } else {
                    horizon_pos_u002e_sroa_u002e_0_ = _e996;
                    horizon_neg_u002e_sroa_u002e_0_ = _e1210;
                    step_u002e_sroa_u002e_0_ = _e1213;
                    continue;
                }
            }
            let _e1222 = out_u002e_14_;
            let _e1224 = out_u002e_17_;
            let _e1234 = (acos(clamp(_e1222, -1f, 1f)) * 2f);
            let _e1245 = (acos(clamp(_e1224, -1f, 1f)) * -2f);
            let _e1257 = (_e686 + (_e748 * ((((cos(_e761) - cos((_e1234 - _e761))) + (_e1234 * sin(_e761))) * 0.25f) + (((cos(_e761) - cos((_e1245 - _e761))) + (_e1245 * sin(_e761))) * 0.25f))));
            out_u002e_10_ = _e1257;
            if (_e688 == 0u) {
                visibility_u002e_sroa_u002e_0_ = _e1257;
                slice_u002e_sroa_u002e_0_ = (_e688 + 1u);
                continue;
            } else {
                break;
            }
        }
        let _e1266 = out_u002e_10_;
        let _e1273 = clamp(mix(1f, (_e1266 * 0.5f), _e561), 0f, 1f);
        fragment_out = vec4<f32>(_e1273, _e1273, _e1273, 1f);
    }
    let _e1278 = fragment_out;
    return _e1278;
}

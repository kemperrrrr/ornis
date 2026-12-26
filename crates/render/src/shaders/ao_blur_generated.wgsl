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
var tex_0_0_: texture_2d<f32>;
@group(0) @binding(1)
var sampler_0_1_: sampler;
@group(0) @binding(2)
var tex_0_2_: texture_depth_2d;
@group(0) @binding(4)
var<uniform> uniform_struct_0_4_: UniformStruct0_;
@group(0) @binding(3)
var<uniform> uniform_struct_0_3_: UniformStruct1_;

@fragment
fn fs_main(@builtin(position) position: vec4<f32>, @location(0) uv: vec2<f32>) -> @location(0) vec4<f32> {
    var fragment_out: vec4<f32>;

    let _e8 = textureSampleLevel(tex_0_0_, sampler_0_1_, vec2<f32>(uv.x, uv.y), 0f);
    let _e11 = textureDimensions(tex_0_2_);
    let _e14 = f32(bitcast<i32>(_e11.x));
    let _e17 = f32(bitcast<i32>(_e11.y));
    let _e22 = u32((_e14 + -1f));
    let _e28 = u32((_e17 + -1f));
    let _e34 = textureLoad(tex_0_2_, vec2<i32>(bitcast<i32>(min(u32((uv.x * _e14)), _e22)), bitcast<i32>(min(u32((uv.y * _e17)), _e28))), 0i);
    let _e38 = uniform_struct_0_4_.f8_.w;
    let _e45 = select(_e34, 0.0001f, ((_e34 <= 0f) & (_e38 < 0.5f)));
    let _e49 = ((uv.x * 2f) + -1f);
    let _e53 = (1f - (uv.y * 2f));
    let _e57 = uniform_struct_0_4_.f4_.x;
    let _e62 = uniform_struct_0_4_.f5_.x;
    let _e68 = uniform_struct_0_4_.f6_.x;
    let _e74 = uniform_struct_0_4_.f7_.x;
    let _e79 = uniform_struct_0_4_.f4_.w;
    let _e84 = uniform_struct_0_4_.f5_.w;
    let _e90 = uniform_struct_0_4_.f6_.w;
    let _e96 = uniform_struct_0_4_.f7_.w;
    let _e102 = uniform_struct_0_4_.f4_.y;
    let _e107 = uniform_struct_0_4_.f5_.y;
    let _e113 = uniform_struct_0_4_.f6_.y;
    let _e119 = uniform_struct_0_4_.f7_.y;
    let _e124 = uniform_struct_0_4_.f4_.w;
    let _e129 = uniform_struct_0_4_.f5_.w;
    let _e135 = uniform_struct_0_4_.f6_.w;
    let _e141 = uniform_struct_0_4_.f7_.w;
    let _e147 = uniform_struct_0_4_.f4_.z;
    let _e152 = uniform_struct_0_4_.f5_.z;
    let _e158 = uniform_struct_0_4_.f6_.z;
    let _e164 = uniform_struct_0_4_.f7_.z;
    let _e169 = uniform_struct_0_4_.f4_.w;
    let _e174 = uniform_struct_0_4_.f5_.w;
    let _e180 = uniform_struct_0_4_.f6_.w;
    let _e186 = uniform_struct_0_4_.f7_.w;
    let _e192 = uniform_struct_0_4_.f8_.x;
    let _e196 = uniform_struct_0_4_.f8_.y;
    let _e200 = uniform_struct_0_4_.f8_.z;
    let _e205 = length(vec3<f32>((_e192 - ((_e74 + (((_e49 * _e57) + (_e53 * _e62)) + (_e68 * _e45))) / (_e96 + (((_e49 * _e79) + (_e53 * _e84)) + (_e45 * _e90))))), (_e196 - ((_e119 + (((_e49 * _e102) + (_e53 * _e107)) + (_e45 * _e113))) / (_e141 + (((_e49 * _e124) + (_e53 * _e129)) + (_e45 * _e135))))), (_e200 - ((_e164 + (((_e49 * _e147) + (_e53 * _e152)) + (_e45 * _e158))) / (_e186 + (((_e49 * _e169) + (_e53 * _e174)) + (_e45 * _e180)))))));
    let _e206 = textureDimensions(tex_0_0_);
    let _e211 = (1f / f32(bitcast<i32>(_e206.x)));
    let _e216 = (1f / f32(bitcast<i32>(_e206.y)));
    let _e219 = uniform_struct_0_3_.f3_;
    let _e221 = max(_e219, 0.000001f);
    let _e223 = (_e211 * 1.5f);
    let _e224 = (uv.x + _e223);
    let _e227 = (uv.y + (_e216 * 0f));
    let _e230 = clamp(_e224, 0f, 1f);
    let _e233 = clamp(_e227, 0f, 1f);
    let _e244 = textureLoad(tex_0_2_, vec2<i32>(bitcast<i32>(min(u32((_e230 * _e14)), _e22)), bitcast<i32>(min(u32((_e233 * _e17)), _e28))), 0i);
    let _e248 = uniform_struct_0_4_.f8_.w;
    let _e255 = select(_e244, 0.0001f, ((_e244 <= 0f) & (_e248 < 0.5f)));
    let _e259 = ((_e230 * 2f) + -1f);
    let _e263 = (1f - (_e233 * 2f));
    let _e267 = uniform_struct_0_4_.f4_.x;
    let _e272 = uniform_struct_0_4_.f5_.x;
    let _e278 = uniform_struct_0_4_.f6_.x;
    let _e284 = uniform_struct_0_4_.f7_.x;
    let _e289 = uniform_struct_0_4_.f4_.w;
    let _e294 = uniform_struct_0_4_.f5_.w;
    let _e300 = uniform_struct_0_4_.f6_.w;
    let _e306 = uniform_struct_0_4_.f7_.w;
    let _e312 = uniform_struct_0_4_.f4_.y;
    let _e317 = uniform_struct_0_4_.f5_.y;
    let _e323 = uniform_struct_0_4_.f6_.y;
    let _e329 = uniform_struct_0_4_.f7_.y;
    let _e334 = uniform_struct_0_4_.f4_.w;
    let _e339 = uniform_struct_0_4_.f5_.w;
    let _e345 = uniform_struct_0_4_.f6_.w;
    let _e351 = uniform_struct_0_4_.f7_.w;
    let _e357 = uniform_struct_0_4_.f4_.z;
    let _e362 = uniform_struct_0_4_.f5_.z;
    let _e368 = uniform_struct_0_4_.f6_.z;
    let _e374 = uniform_struct_0_4_.f7_.z;
    let _e379 = uniform_struct_0_4_.f4_.w;
    let _e384 = uniform_struct_0_4_.f5_.w;
    let _e390 = uniform_struct_0_4_.f6_.w;
    let _e396 = uniform_struct_0_4_.f7_.w;
    let _e402 = uniform_struct_0_4_.f8_.x;
    let _e406 = uniform_struct_0_4_.f8_.y;
    let _e410 = uniform_struct_0_4_.f8_.z;
    let _e417 = ((_e205 - length(vec3<f32>((_e402 - ((_e284 + (((_e259 * _e267) + (_e263 * _e272)) + (_e278 * _e255))) / (_e306 + (((_e259 * _e289) + (_e263 * _e294)) + (_e255 * _e300))))), (_e406 - ((_e329 + (((_e259 * _e312) + (_e263 * _e317)) + (_e255 * _e323))) / (_e351 + (((_e259 * _e334) + (_e263 * _e339)) + (_e255 * _e345))))), (_e410 - ((_e374 + (((_e259 * _e357) + (_e263 * _e362)) + (_e255 * _e368))) / (_e396 + (((_e259 * _e379) + (_e263 * _e384)) + (_e255 * _e390)))))))) / _e221);
    let _e420 = exp((_e417 * -(_e417)));
    let _e423 = textureSampleLevel(tex_0_0_, sampler_0_1_, vec2<f32>(_e224, uv.y), 0f);
    let _e434 = clamp((uv.x - (_e211 * 1.5f)), 0f, 1f);
    let _e437 = clamp(_e227, 0f, 1f);
    let _e448 = textureLoad(tex_0_2_, vec2<i32>(bitcast<i32>(min(u32((_e434 * _e14)), _e22)), bitcast<i32>(min(u32((_e437 * _e17)), _e28))), 0i);
    let _e452 = uniform_struct_0_4_.f8_.w;
    let _e459 = select(_e448, 0.0001f, ((_e448 <= 0f) & (_e452 < 0.5f)));
    let _e463 = ((_e434 * 2f) + -1f);
    let _e467 = (1f - (_e437 * 2f));
    let _e471 = uniform_struct_0_4_.f4_.x;
    let _e476 = uniform_struct_0_4_.f5_.x;
    let _e482 = uniform_struct_0_4_.f6_.x;
    let _e488 = uniform_struct_0_4_.f7_.x;
    let _e493 = uniform_struct_0_4_.f4_.w;
    let _e498 = uniform_struct_0_4_.f5_.w;
    let _e504 = uniform_struct_0_4_.f6_.w;
    let _e510 = uniform_struct_0_4_.f7_.w;
    let _e516 = uniform_struct_0_4_.f4_.y;
    let _e521 = uniform_struct_0_4_.f5_.y;
    let _e527 = uniform_struct_0_4_.f6_.y;
    let _e533 = uniform_struct_0_4_.f7_.y;
    let _e538 = uniform_struct_0_4_.f4_.w;
    let _e543 = uniform_struct_0_4_.f5_.w;
    let _e549 = uniform_struct_0_4_.f6_.w;
    let _e555 = uniform_struct_0_4_.f7_.w;
    let _e561 = uniform_struct_0_4_.f4_.z;
    let _e566 = uniform_struct_0_4_.f5_.z;
    let _e572 = uniform_struct_0_4_.f6_.z;
    let _e578 = uniform_struct_0_4_.f7_.z;
    let _e583 = uniform_struct_0_4_.f4_.w;
    let _e588 = uniform_struct_0_4_.f5_.w;
    let _e594 = uniform_struct_0_4_.f6_.w;
    let _e600 = uniform_struct_0_4_.f7_.w;
    let _e606 = uniform_struct_0_4_.f8_.x;
    let _e610 = uniform_struct_0_4_.f8_.y;
    let _e614 = uniform_struct_0_4_.f8_.z;
    let _e621 = ((_e205 - length(vec3<f32>((_e606 - ((_e488 + (((_e463 * _e471) + (_e467 * _e476)) + (_e482 * _e459))) / (_e510 + (((_e463 * _e493) + (_e467 * _e498)) + (_e459 * _e504))))), (_e610 - ((_e533 + (((_e463 * _e516) + (_e467 * _e521)) + (_e459 * _e527))) / (_e555 + (((_e463 * _e538) + (_e467 * _e543)) + (_e459 * _e549))))), (_e614 - ((_e578 + (((_e463 * _e561) + (_e467 * _e566)) + (_e459 * _e572))) / (_e600 + (((_e463 * _e583) + (_e467 * _e588)) + (_e459 * _e594)))))))) / _e221);
    let _e624 = exp((_e621 * -(_e621)));
    let _e628 = textureSampleLevel(tex_0_0_, sampler_0_1_, vec2<f32>((uv.x - _e223), uv.y), 0f);
    let _e635 = (uv.x + (_e211 * 0f));
    let _e637 = (_e216 * 1.5f);
    let _e638 = (uv.y + _e637);
    let _e641 = clamp(_e635, 0f, 1f);
    let _e644 = clamp(_e638, 0f, 1f);
    let _e655 = textureLoad(tex_0_2_, vec2<i32>(bitcast<i32>(min(u32((_e641 * _e14)), _e22)), bitcast<i32>(min(u32((_e644 * _e17)), _e28))), 0i);
    let _e659 = uniform_struct_0_4_.f8_.w;
    let _e666 = select(_e655, 0.0001f, ((_e655 <= 0f) & (_e659 < 0.5f)));
    let _e670 = ((_e641 * 2f) + -1f);
    let _e674 = (1f - (_e644 * 2f));
    let _e678 = uniform_struct_0_4_.f4_.x;
    let _e683 = uniform_struct_0_4_.f5_.x;
    let _e689 = uniform_struct_0_4_.f6_.x;
    let _e695 = uniform_struct_0_4_.f7_.x;
    let _e700 = uniform_struct_0_4_.f4_.w;
    let _e705 = uniform_struct_0_4_.f5_.w;
    let _e711 = uniform_struct_0_4_.f6_.w;
    let _e717 = uniform_struct_0_4_.f7_.w;
    let _e723 = uniform_struct_0_4_.f4_.y;
    let _e728 = uniform_struct_0_4_.f5_.y;
    let _e734 = uniform_struct_0_4_.f6_.y;
    let _e740 = uniform_struct_0_4_.f7_.y;
    let _e745 = uniform_struct_0_4_.f4_.w;
    let _e750 = uniform_struct_0_4_.f5_.w;
    let _e756 = uniform_struct_0_4_.f6_.w;
    let _e762 = uniform_struct_0_4_.f7_.w;
    let _e768 = uniform_struct_0_4_.f4_.z;
    let _e773 = uniform_struct_0_4_.f5_.z;
    let _e779 = uniform_struct_0_4_.f6_.z;
    let _e785 = uniform_struct_0_4_.f7_.z;
    let _e790 = uniform_struct_0_4_.f4_.w;
    let _e795 = uniform_struct_0_4_.f5_.w;
    let _e801 = uniform_struct_0_4_.f6_.w;
    let _e807 = uniform_struct_0_4_.f7_.w;
    let _e813 = uniform_struct_0_4_.f8_.x;
    let _e817 = uniform_struct_0_4_.f8_.y;
    let _e821 = uniform_struct_0_4_.f8_.z;
    let _e828 = ((_e205 - length(vec3<f32>((_e813 - ((_e695 + (((_e670 * _e678) + (_e674 * _e683)) + (_e689 * _e666))) / (_e717 + (((_e670 * _e700) + (_e674 * _e705)) + (_e666 * _e711))))), (_e817 - ((_e740 + (((_e670 * _e723) + (_e674 * _e728)) + (_e666 * _e734))) / (_e762 + (((_e670 * _e745) + (_e674 * _e750)) + (_e666 * _e756))))), (_e821 - ((_e785 + (((_e670 * _e768) + (_e674 * _e773)) + (_e666 * _e779))) / (_e807 + (((_e670 * _e790) + (_e674 * _e795)) + (_e666 * _e801)))))))) / _e221);
    let _e831 = exp((_e828 * -(_e828)));
    let _e834 = textureSampleLevel(tex_0_0_, sampler_0_1_, vec2<f32>(uv.x, _e638), 0f);
    let _e844 = clamp(_e635, 0f, 1f);
    let _e847 = clamp((uv.y - (_e216 * 1.5f)), 0f, 1f);
    let _e858 = textureLoad(tex_0_2_, vec2<i32>(bitcast<i32>(min(u32((_e844 * _e14)), _e22)), bitcast<i32>(min(u32((_e847 * _e17)), _e28))), 0i);
    let _e862 = uniform_struct_0_4_.f8_.w;
    let _e869 = select(_e858, 0.0001f, ((_e858 <= 0f) & (_e862 < 0.5f)));
    let _e873 = ((_e844 * 2f) + -1f);
    let _e877 = (1f - (_e847 * 2f));
    let _e881 = uniform_struct_0_4_.f4_.x;
    let _e886 = uniform_struct_0_4_.f5_.x;
    let _e892 = uniform_struct_0_4_.f6_.x;
    let _e898 = uniform_struct_0_4_.f7_.x;
    let _e903 = uniform_struct_0_4_.f4_.w;
    let _e908 = uniform_struct_0_4_.f5_.w;
    let _e914 = uniform_struct_0_4_.f6_.w;
    let _e920 = uniform_struct_0_4_.f7_.w;
    let _e926 = uniform_struct_0_4_.f4_.y;
    let _e931 = uniform_struct_0_4_.f5_.y;
    let _e937 = uniform_struct_0_4_.f6_.y;
    let _e943 = uniform_struct_0_4_.f7_.y;
    let _e948 = uniform_struct_0_4_.f4_.w;
    let _e953 = uniform_struct_0_4_.f5_.w;
    let _e959 = uniform_struct_0_4_.f6_.w;
    let _e965 = uniform_struct_0_4_.f7_.w;
    let _e971 = uniform_struct_0_4_.f4_.z;
    let _e976 = uniform_struct_0_4_.f5_.z;
    let _e982 = uniform_struct_0_4_.f6_.z;
    let _e988 = uniform_struct_0_4_.f7_.z;
    let _e993 = uniform_struct_0_4_.f4_.w;
    let _e998 = uniform_struct_0_4_.f5_.w;
    let _e1004 = uniform_struct_0_4_.f6_.w;
    let _e1010 = uniform_struct_0_4_.f7_.w;
    let _e1016 = uniform_struct_0_4_.f8_.x;
    let _e1020 = uniform_struct_0_4_.f8_.y;
    let _e1024 = uniform_struct_0_4_.f8_.z;
    let _e1031 = ((_e205 - length(vec3<f32>((_e1016 - ((_e898 + (((_e873 * _e881) + (_e877 * _e886)) + (_e892 * _e869))) / (_e920 + (((_e873 * _e903) + (_e877 * _e908)) + (_e869 * _e914))))), (_e1020 - ((_e943 + (((_e873 * _e926) + (_e877 * _e931)) + (_e869 * _e937))) / (_e965 + (((_e873 * _e948) + (_e877 * _e953)) + (_e869 * _e959))))), (_e1024 - ((_e988 + (((_e873 * _e971) + (_e877 * _e976)) + (_e869 * _e982))) / (_e1010 + (((_e873 * _e993) + (_e877 * _e998)) + (_e869 * _e1004)))))))) / _e221);
    let _e1034 = exp((_e1031 * -(_e1031)));
    let _e1038 = textureSampleLevel(tex_0_0_, sampler_0_1_, vec2<f32>(uv.x, (uv.y - _e637)), 0f);
    let _e1043 = (((((_e8.x + (_e420 * _e423.x)) + (_e624 * _e628.x)) + (_e831 * _e834.x)) + (_e1034 * _e1038.x)) / ((((_e420 + 1f) + _e624) + _e831) + _e1034));
    fragment_out = vec4<f32>(_e1043, _e1043, _e1043, 1f);
    let _e1048 = fragment_out;
    return _e1048;
}

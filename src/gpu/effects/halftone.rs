//! 半调网点（报纸印刷质感）。uP0=网点大小(px)[3,24]，uP1=网屏角度(度)。

use super::{frag, EffectDef};

pub const NAME: &str = "halftone";

pub fn program() -> (&'static str, String) {
    (
        NAME,
        frag(
            "    float size = clamp(uP0, 3.0, 24.0);
    float a = radians(uP1);
    float cs = cos(a);
    float sn = sin(a);
    mat2 rot = mat2(cs, sn, -sn, cs);
    mat2 inv = mat2(cs, -sn, sn, cs);
    vec2 res = 1.0 / max(uTexel, vec2(1.0e-6));
    vec2 p = uv * res;
    vec2 rp = rot * p;
    vec2 cell = (floor(rp / size) + 0.5) * size;
    vec2 cuv = (inv * cell) / res;
    vec4 s = texture(uTex, clamp(cuv, 0.0, 1.0));
    float lum = luma(s.rgb);
    // 面积与亮度成反比：√(1−L) 使网点面积近似线性对应墨量。
    float radius = sqrt(max(1.0 - lum, 0.0)) * size * 0.5 * 1.41421356;
    float dist = length(rp - cell);
    float aa = 0.75; // 亚像素抗锯齿宽度
    float ink = 1.0 - smoothstep(radius - aa, radius + aa, dist);
    fragColor = vec4(vec3(1.0 - ink), s.a);",
        ),
    )
}

pub fn effect() -> EffectDef {
    EffectDef::simple(NAME)
}

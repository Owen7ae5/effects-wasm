//! 色调分离。uP0=色阶数[2,16]，uP1=平滑过渡[0,1]（0=硬切，1=Bayer 有序抖动柔化）。

use super::{frag, EffectDef};

pub const NAME: &str = "posterize";

pub fn program() -> (&'static str, String) {
    (
        NAME,
        frag(
            "    vec4 c = texture(uTex, uv);
    float levels = floor(clamp(uP0, 2.0, 16.0));
    // 标准 4×4 Bayer 有序抖动矩阵
    int ix = int(mod(gl_FragCoord.x, 4.0));
    int iy = int(mod(gl_FragCoord.y, 4.0));
    float bayer[16] = float[16](
        0.0,  8.0,  2.0, 10.0,
       12.0,  4.0, 14.0,  6.0,
        3.0, 11.0,  1.0,  9.0,
       15.0,  7.0, 13.0,  5.0);
    float th = (bayer[iy * 4 + ix] / 16.0 - 0.5) * clamp(uP1, 0.0, 1.0) / levels;
    vec3 q = floor(c.rgb * levels + 0.5 + th) / levels;
    fragColor = vec4(clamp(q, 0.0, 1.0), c.a);",
        ),
    )
}

pub fn effect() -> EffectDef {
    EffectDef::simple(NAME)
}

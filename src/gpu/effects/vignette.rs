//! 暗角。uP0=强度[0,1]，uP1=亮区半径[0.1,1]，uP2=中心X[0,1]，uP3=中心Y[0,1]。
//! 距离在等比空间计算，非正方形图上也是正圆暗角。

use super::{frag, EffectDef};

pub const NAME: &str = "vignette";

pub fn program() -> (&'static str, String) {
    (
        NAME,
        frag(
            "    vec4 c = texture(uTex, uv);
    vec2 ctr = vec2(uP2, uP3);
    // 等比空间：半幅归一化，使亮区半径语义与宽高无关。
    float ar = aspectRatio();
    vec2 d = toAspect(uv - ctr);
    float halfDiag = 0.5 * sqrt(ar * ar + 1.0);
    float dist = length(d) / max(halfDiag, 1.0e-4);
    float inner = clamp(uP1, 0.1, 1.0);
    float t = clamp((dist - inner) / max(1.0 - inner, 1.0e-4), 0.0, 1.0);
    // smoothstep 式二次衰减，边缘更自然。
    float falloff = t * t * (3.0 - 2.0 * t);
    float factor = 1.0 - clamp(uP0, 0.0, 1.0) * falloff;
    fragColor = vec4(c.rgb * factor, c.a);",
        ),
    )
}

pub fn effect() -> EffectDef {
    EffectDef::simple(NAME)
}

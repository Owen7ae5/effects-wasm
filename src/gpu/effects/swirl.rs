//! 漩涡扭曲。uP0=旋转强度(度)，uP1=作用半径[0.1,1]，uP2=中心X[0,1]，uP3=中心Y[0,1]。

use super::{frag, EffectDef};

pub const NAME: &str = "swirl";

pub fn program() -> (&'static str, String) {
    (
        NAME,
        frag(
            "    vec2 ctr = vec2(uP2, uP3);
    vec2 d = toAspect(uv - ctr);
    float r = length(d);
    // 半径按等比半幅归一：uP1=1 时覆盖到画面短边方向外侧。
    float ar = aspectRatio();
    float radius = clamp(uP1, 0.1, 1.0) * 0.5 * max(ar, 1.0);
    float t = clamp(1.0 - r / max(radius, 1.0e-4), 0.0, 1.0);
    // smoothstep 衰减，漩涡边界更柔和。
    float fall = t * t * (3.0 - 2.0 * t);
    float ang = radians(uP0) * fall;
    float s = sin(ang);
    float co = cos(ang);
    vec2 rot = vec2(d.x * co - d.y * s, d.x * s + d.y * co);
    vec2 suv = fromAspect(rot) + ctr;
    fragColor = texture(uTex, clamp(suv, 0.0, 1.0));",
        ),
    )
}

pub fn effect() -> EffectDef {
    EffectDef::simple(NAME)
}

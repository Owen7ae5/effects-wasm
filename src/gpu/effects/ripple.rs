//! 水面涟漪：径向正弦波扭曲 UV。
//! uP0=振幅[0,1]，uP1=频率[1,40]，uP2=中心X，uP3=中心Y，uP4=相位(度)。

use super::{frag, EffectDef};

pub const NAME: &str = "ripple";

pub fn program() -> (&'static str, String) {
    (
        NAME,
        frag(
            "    float amp = clamp(uP0, 0.0, 1.0) * 0.06;
    float freq = clamp(uP1, 1.0, 40.0);
    vec2 ctr = vec2(uP2, uP3);
    float phase = radians(uP4);
    vec2 d = toAspect(uv - ctr);
    float r = length(d);
    // 径向波：位移沿法向，幅度随距离衰减
    float wave = sin(r * freq * 6.28318530718 - phase);
    float fall = exp(-r * 2.2);
    vec2 dir = (r > 1.0e-5) ? d / r : vec2(0.0);
    vec2 offset = fromAspect(dir * wave * amp * fall);
    fragColor = texture(uTex, clamp(uv + offset, 0.0, 1.0));",
        ),
    )
}

pub fn effect() -> EffectDef {
    EffectDef::simple(NAME)
}

//! 镜头色差（径向色散）：RGB 通道沿中心径向错位，外圈更强。
//! uP0=强度[0,1]，uP1=中心X，uP2=中心Y，uP3=衰减幂次[0.5,3]（越大边缘越集中）。

use super::{frag, EffectDef};

pub const NAME: &str = "chromatic";

pub fn program() -> (&'static str, String) {
    (
        NAME,
        frag(
            "    float amount = clamp(uP0, 0.0, 1.0) * 0.045;
    vec2 ctr = vec2(uP1, uP2);
    float power = clamp(uP3, 0.5, 3.0);
    vec2 d = toAspect(uv - ctr);
    float r = length(d);
    float fall = pow(clamp(r * 1.6, 0.0, 1.5), power);
    vec2 dir = (r > 1.0e-5) ? fromAspect(d / r) : vec2(0.0);
    vec2 off = dir * amount * fall;
    float cr = texture(uTex, clamp(uv + off, 0.0, 1.0)).r;
    vec4 cg = texture(uTex, uv);
    float cb = texture(uTex, clamp(uv - off, 0.0, 1.0)).b;
    fragColor = vec4(cr, cg.g, cb, cg.a);",
        ),
    )
}

pub fn effect() -> EffectDef {
    EffectDef::simple(NAME)
}

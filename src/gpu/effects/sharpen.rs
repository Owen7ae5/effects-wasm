//! 锐化：3×3 各向同性拉普拉斯 + 强度混合。
//! 核：中心 9、邻域 −1，比十字核更接近各向同性 unsharp 响应。
//! uP0=强度[0,5]。

use super::{frag, EffectDef};

pub const NAME: &str = "sharpen";

pub fn program() -> (&'static str, String) {
    (
        NAME,
        frag(
            "    vec4 c = texture(uTex, uv);
    vec3 sum = c.rgb * 9.0
        - texture(uTex, uv + vec2(-uTexel.x, -uTexel.y)).rgb
        - texture(uTex, uv + vec2( 0.0,      -uTexel.y)).rgb
        - texture(uTex, uv + vec2( uTexel.x, -uTexel.y)).rgb
        - texture(uTex, uv + vec2(-uTexel.x,  0.0     )).rgb
        - texture(uTex, uv + vec2( uTexel.x,  0.0     )).rgb
        - texture(uTex, uv + vec2(-uTexel.x,  uTexel.y)).rgb
        - texture(uTex, uv + vec2( 0.0,       uTexel.y)).rgb
        - texture(uTex, uv + vec2( uTexel.x,  uTexel.y)).rgb;
    float blend = clamp(uP0, 0.0, 5.0) / 5.0;
    fragColor = vec4(clamp(mix(c.rgb, sum, blend), 0.0, 1.0), c.a);",
        ),
    )
}

pub fn effect() -> EffectDef {
    EffectDef::simple(NAME)
}

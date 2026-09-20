//! 浮雕。uP0=强度[0,5]，uP1=光照方向(度)，uP2=上色混合[0,1]（0=灰度浮雕，1=保留原色）。

use super::{frag, EffectDef};

pub const NAME: &str = "emboss";

pub fn program() -> (&'static str, String) {
    (
        NAME,
        frag(
            "    float a = radians(uP1);
    float strength = max(uP0, 0.0);
    vec2 d = uTexel * vec2(cos(a), sin(a)) * (1.0 + strength);
    float lo = luma(texture(uTex, uv - d).rgb);
    float hi = luma(texture(uTex, uv + d).rgb);
    float e = (hi - lo) * (1.0 + strength);
    vec3 gray = vec3(clamp(0.5 + e, 0.0, 1.0));
    vec4 c = texture(uTex, uv);
    vec3 tinted = clamp(c.rgb + e, 0.0, 1.0);
    fragColor = vec4(mix(gray, tinted, clamp(uP2, 0.0, 1.0)), c.a);",
        ),
    )
}

pub fn effect() -> EffectDef {
    EffectDef::simple(NAME)
}

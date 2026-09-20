//! 饱和度。uP0=系数（0 灰度，1 原图，>1 过饱和）。

use super::{frag, EffectDef};

pub const NAME: &str = "saturation";

pub fn program() -> (&'static str, String) {
    (
        NAME,
        frag(
            "    vec4 c = texture(uTex, uv);
    float g = luma(c.rgb);
    fragColor = vec4(clamp(mix(vec3(g), c.rgb, max(uP0, 0.0)), 0.0, 1.0), c.a);",
        ),
    )
}

pub fn effect() -> EffectDef {
    EffectDef::simple(NAME)
}

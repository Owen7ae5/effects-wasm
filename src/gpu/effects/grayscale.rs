//! 灰度（BT.601 亮度去色）。

use super::{frag, EffectDef};

pub const NAME: &str = "grayscale";

pub fn program() -> (&'static str, String) {
    (
        NAME,
        frag(
            "    vec4 c = texture(uTex, uv);
    float g = luma(c.rgb);
    fragColor = vec4(vec3(g), c.a);",
        ),
    )
}

pub fn effect() -> EffectDef {
    EffectDef::simple(NAME)
}

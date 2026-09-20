//! 亮度 / 对比度。uP0=亮度[-100,100]，uP1=对比度[-100,100]。

use super::{frag, EffectDef};

pub const NAME: &str = "brightness_contrast";

pub fn program() -> (&'static str, String) {
    (
        NAME,
        frag(
            "    vec4 c = texture(uTex, uv);
    float b = clamp(uP0, -100.0, 100.0) / 255.0;
    float cc = clamp(uP1, -100.0, 100.0);
    float factor = (259.0 * (cc + 255.0)) / (255.0 * (259.0 - cc));
    vec3 rgb = factor * (c.rgb - 0.5) + 0.5 + b;
    fragColor = vec4(clamp(rgb, 0.0, 1.0), c.a);",
        ),
    )
}

pub fn effect() -> EffectDef {
    EffectDef::simple(NAME)
}

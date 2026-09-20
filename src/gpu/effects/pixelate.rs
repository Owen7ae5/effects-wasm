//! 像素化（马赛克）。uP0=块大小(px)，按块中心采样。

use super::{frag, EffectDef};

pub const NAME: &str = "pixelate";

pub fn program() -> (&'static str, String) {
    (
        NAME,
        frag(
            "    float block = max(uP0, 2.0);
    vec2 blockUv = uTexel * block;
    vec2 quv = (floor(uv / blockUv) + 0.5) * blockUv;
    fragColor = texture(uTex, quv);",
        ),
    )
}

pub fn effect() -> EffectDef {
    EffectDef::simple(NAME)
}

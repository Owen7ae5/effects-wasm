//! 反色（负片）。

use super::{frag, EffectDef};

pub const NAME: &str = "invert";

pub fn program() -> (&'static str, String) {
    (
        NAME,
        frag(
            "    vec4 c = texture(uTex, uv);
    fragColor = vec4(1.0 - c.rgb, c.a);",
        ),
    )
}

pub fn effect() -> EffectDef {
    EffectDef::simple(NAME)
}

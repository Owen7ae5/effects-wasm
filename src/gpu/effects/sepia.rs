//! 复古棕褐（Sepia）。uP0=强度[0,1]。

use super::{frag, EffectDef};

pub const NAME: &str = "sepia";

pub fn program() -> (&'static str, String) {
    (
        NAME,
        frag(
            "    vec4 c = texture(uTex, uv);
    float t = clamp(uP0, 0.0, 1.0);
    vec3 s = vec3(
        dot(c.rgb, vec3(0.393, 0.769, 0.189)),
        dot(c.rgb, vec3(0.349, 0.686, 0.168)),
        dot(c.rgb, vec3(0.272, 0.534, 0.131)));
    fragColor = vec4(mix(c.rgb, s, t), c.a);",
        ),
    )
}

pub fn effect() -> EffectDef {
    EffectDef::simple(NAME)
}

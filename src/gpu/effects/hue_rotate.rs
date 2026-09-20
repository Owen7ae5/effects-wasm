//! 色相旋转。uP0=角度（度），基于 HSV 平移色相。

use super::{frag, EffectDef};

pub const NAME: &str = "hue_rotate";

pub fn program() -> (&'static str, String) {
    (
        NAME,
        frag(
            "    vec4 c = texture(uTex, uv);
    // RGB→HSV（iq 风格，数值稳定）
    vec4 K = vec4(0.0, -1.0/3.0, 2.0/3.0, -1.0);
    vec4 p = mix(vec4(c.bg, K.wz), vec4(c.gb, K.xy), step(c.b, c.g));
    vec4 q = mix(vec4(p.xyw, c.r), vec4(c.r, p.yzx), step(p.x, c.r));
    float d = q.x - min(q.w, q.y);
    float e = 1.0e-10;
    vec3 hsv = vec3(abs(q.z + (q.w - q.y) / (6.0 * d + e)), d / (q.x + e), q.x);
    hsv.x = fract(hsv.x + uP0 / 360.0);
    // HSV→RGB
    vec4 K2 = vec4(1.0, 2.0/3.0, 1.0/3.0, 3.0);
    vec3 pp = abs(fract(hsv.xxx + K2.xyz) * 6.0 - K2.www);
    vec3 rgb = hsv.z * mix(K2.xxx, clamp(pp - K2.xxx, 0.0, 1.0), hsv.y);
    fragColor = vec4(rgb, c.a);",
        ),
    )
}

pub fn effect() -> EffectDef {
    EffectDef::simple(NAME)
}

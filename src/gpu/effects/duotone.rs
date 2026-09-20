//! 双色调：按亮度在阴影色 / 高光色之间映射（Spotify / 海报风）。
//! uP0=阴影色相(度)，uP1=高光色相(度)，uP2=对比[0.2,3]，uP3=强度[0,1]，uP4=亮度偏移[-0.5,0.5]。

use super::{frag, EffectDef};

pub const NAME: &str = "duotone";

pub fn program() -> (&'static str, String) {
    (
        NAME,
        frag(
            "    vec4 c = texture(uTex, uv);
    float l = luma(c.rgb);
    // 对比与偏移后再 clamp，拉开双色分布
    float contrast = clamp(uP2, 0.2, 3.0);
    float mid = clamp(l + clamp(uP4, -0.5, 0.5), 0.0, 1.0);
    mid = clamp((mid - 0.5) * contrast + 0.5, 0.0, 1.0);
    // smoothstep 让中间调过渡更电影感
    float t = smoothstep(0.0, 1.0, mid);
    vec3 shadow = hue2rgb(uP0 / 360.0) * 0.35;
    vec3 highlight = hue2rgb(uP1 / 360.0);
    // 高光端提亮，阴影端压暗
    highlight = mix(highlight, vec3(1.0), 0.15);
    vec3 duo = mix(shadow, highlight, t);
    float amt = clamp(uP3, 0.0, 1.0);
    fragColor = vec4(mix(c.rgb, duo, amt), c.a);",
        ),
    )
}

pub fn effect() -> EffectDef {
    EffectDef::simple(NAME)
}

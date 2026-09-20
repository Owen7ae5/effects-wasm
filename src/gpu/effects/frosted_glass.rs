//! 毛玻璃：高斯模糊（两遍，复用 blur 程序）+ 乳白叠加 + 颗粒噪声（一遍）。
//! uP0=sigma，uP1=tint[0,1]，uP2=grain[0,1]。

use super::{blur, frag, EffectDef, Slot, Stage};

/// 最终遍（乳白 + 噪声）的着色器程序 key。
pub const PROGRAM: &str = "frost";
pub const NAME: &str = "frosted_glass";

pub fn program() -> (&'static str, String) {
    (
        PROGRAM,
        frag(
            "    vec4 c = texture(uTex, uv);
    float tint = clamp(uP1, 0.0, 1.0);
    vec3 col = mix(c.rgb, vec3(1.0), tint);
    float n = hash21(uv * vec2(1.0, aspectRatio()) * 512.0);
    col += (n - 0.5) * clamp(uP2, 0.0, 1.0) * (60.0 / 255.0);
    fragColor = vec4(clamp(col, 0.0, 1.0), c.a);",
        ),
    )
}

pub fn effect() -> EffectDef {
    EffectDef {
        name: NAME,
        stages: vec![
            blur::pass((1.0, 0.0)),
            blur::pass((0.0, 1.0)),
            Stage {
                program: PROGRAM,
                dir: (0.0, 0.0),
                params: [Slot::P0, Slot::P1, Slot::P2, Slot::Zero, Slot::Zero],
            },
        ],
    }
}

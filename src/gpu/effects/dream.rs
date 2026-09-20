//! 梦幻柔光：全图高斯柔化后与原图屏幕/线性混合，偏人像柔焦。
//! uP0=柔化 sigma，uP1=柔光强度[0,1]，uP2=提亮[0,1]，uP3=降对比/洗白[0,1]。

use super::{blur, frag, EffectDef, Slot, Stage};

pub const COMBINE: &str = "dream_combine";
pub const NAME: &str = "dream";

pub fn combine_program() -> (&'static str, String) {
    (
        COMBINE,
        frag(
            "    vec4 base = texture(uSrc, uv);
    vec3 soft = texture(uTex, uv).rgb;
    float amount = clamp(uP1, 0.0, 1.0);
    float lift = clamp(uP2, 0.0, 1.0);
    float wash = clamp(uP3, 0.0, 1.0);
    // 屏幕混合柔光层
    vec3 glow = 1.0 - (1.0 - base.rgb) * (1.0 - soft);
    vec3 col = mix(base.rgb, glow, amount);
    col = mix(col, col * 0.85 + 0.15, wash);
    col += lift * 0.12;
    fragColor = vec4(clamp(col, 0.0, 1.0), base.a);",
        ),
    )
}

pub fn effect() -> EffectDef {
    let blur_pass = |dir: (f32, f32)| Stage {
        program: blur::PROGRAM,
        dir,
        params: [Slot::P0, Slot::Zero, Slot::Zero, Slot::Zero, Slot::Zero],
    };
    EffectDef {
        name: NAME,
        stages: vec![
            blur_pass((1.0, 0.0)),
            blur_pass((0.0, 1.0)),
            Stage {
                program: COMBINE,
                dir: (0.0, 0.0),
                params: [Slot::Zero, Slot::P1, Slot::P2, Slot::P3, Slot::Zero],
            },
        ],
    }
}

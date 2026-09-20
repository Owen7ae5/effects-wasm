//! 辉光 / 泛光（HDR Bloom 近似）。
//! 流程：高光提取 → 高斯模糊(水平/垂直，复用 blur) → 与原图屏幕混合。
//! uP0=高光阈值[0,1]，uP1=扩散 sigma，uP2=辉光强度[0,3]。

use super::{blur, frag, EffectDef, Slot, Stage};

/// 高光提取程序 key。
pub const BRIGHT: &str = "bloom_bright";
/// 最终混合程序 key（采样原图 uSrc + 模糊后的高光 uTex）。
pub const COMBINE: &str = "bloom_combine";
pub const NAME: &str = "bloom";

pub fn bright_program() -> (&'static str, String) {
    (
        BRIGHT,
        frag(
            "    vec4 s = texture(uTex, uv);
    float l = luma(s.rgb);
    float t = clamp(uP0, 0.0, 1.0);
    // 避免 edge0==edge1 时 smoothstep 未定义；阈值贴 1 时仅保留纯白高光。
    float t1 = min(t + 0.15, 0.999);
    float k = (t >= 0.999) ? step(0.999, l) : smoothstep(t, t1, l);
    fragColor = vec4(s.rgb * k, s.a);",
        ),
    )
}

pub fn combine_program() -> (&'static str, String) {
    (
        COMBINE,
        frag(
            "    vec4 base = texture(uSrc, uv);   // 未处理的原图
    vec3 glow = texture(uTex, uv).rgb;   // 模糊后的高光
    vec3 g = glow * max(uP2, 0.0);
    // 屏幕混合：高光只提亮、不压暗。
    vec3 col = 1.0 - (1.0 - base.rgb) * (1.0 - clamp(g, 0.0, 1.0));
    fragColor = vec4(clamp(col, 0.0, 1.0), base.a);",
        ),
    )
}

pub fn effect() -> EffectDef {
    // 复用 blur 程序，但模糊半径取自 uP1（而非 blur 默认的 uP0）。
    let blur_pass = |dir: (f32, f32)| Stage {
        program: blur::PROGRAM,
        dir,
        params: [Slot::P1, Slot::Zero, Slot::Zero, Slot::Zero, Slot::Zero],
    };
    EffectDef {
        name: NAME,
        stages: vec![
            // 高光提取（阈值取自 uP0）。
            Stage {
                program: BRIGHT,
                dir: (0.0, 0.0),
                params: [Slot::P0, Slot::Zero, Slot::Zero, Slot::Zero, Slot::Zero],
            },
            blur_pass((1.0, 0.0)),
            blur_pass((0.0, 1.0)),
            // 与原图混合（强度取自 uP2）。
            Stage {
                program: COMBINE,
                dir: (0.0, 0.0),
                params: [Slot::Zero, Slot::Zero, Slot::P2, Slot::Zero, Slot::Zero],
            },
        ],
    }
}

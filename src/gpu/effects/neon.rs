//! 霓虹描边：Sobel 边缘上色 → 高斯扩散 → 暗底 + 叠加辉光。
//! uP0=边缘灵敏度[0.05,1]，uP1=扩散 sigma，uP2=辉光强度[0,4]，
//! uP3=霓虹色相(度)，uP4=原图压暗[0,1]（1=纯黑底）。

use super::{blur, frag, EffectDef, Slot, Stage};

pub const EDGE: &str = "neon_edge";
pub const COMBINE: &str = "neon_combine";
pub const NAME: &str = "neon";

pub fn edge_program() -> (&'static str, String) {
    (
        EDGE,
        frag(
            "    float thr = clamp(uP0, 0.05, 1.0);
    float tl = luma(texture(uTex, uv + uTexel * vec2(-1.0, -1.0)).rgb);
    float t  = luma(texture(uTex, uv + uTexel * vec2( 0.0, -1.0)).rgb);
    float tr = luma(texture(uTex, uv + uTexel * vec2( 1.0, -1.0)).rgb);
    float l  = luma(texture(uTex, uv + uTexel * vec2(-1.0,  0.0)).rgb);
    float r  = luma(texture(uTex, uv + uTexel * vec2( 1.0,  0.0)).rgb);
    float bl = luma(texture(uTex, uv + uTexel * vec2(-1.0,  1.0)).rgb);
    float b  = luma(texture(uTex, uv + uTexel * vec2( 0.0,  1.0)).rgb);
    float br = luma(texture(uTex, uv + uTexel * vec2( 1.0,  1.0)).rgb);
    float gx = -tl - 2.0 * l - bl + tr + 2.0 * r + br;
    float gy = -tl - 2.0 * t - tr + bl + 2.0 * b + br;
    float g = sqrt(gx * gx + gy * gy);
    float e = smoothstep(thr * 0.4, thr + 0.12, g);
    vec3 tint = hue2rgb(uP3 / 360.0);
    // 略提高饱和的霓虹色
    tint = mix(vec3(1.0), tint, 0.85) * 1.15;
    vec4 src = texture(uTex, uv);
    fragColor = vec4(tint * e, src.a);",
        ),
    )
}

pub fn combine_program() -> (&'static str, String) {
    (
        COMBINE,
        frag(
            "    vec4 base = texture(uSrc, uv);
    vec3 glow = texture(uTex, uv).rgb * max(uP2, 0.0);
    float dark = clamp(uP4, 0.0, 1.0);
    vec3 bg = base.rgb * (1.0 - dark);
    // 屏幕混合辉光，保留高亮霓虹
    vec3 col = 1.0 - (1.0 - bg) * (1.0 - clamp(glow, 0.0, 1.0));
    // 内核再叠一层未模糊边缘感（从 glow 中提一点）
    col += glow * 0.35;
    fragColor = vec4(clamp(col, 0.0, 1.0), base.a);",
        ),
    )
}

pub fn effect() -> EffectDef {
    let blur_pass = |dir: (f32, f32)| Stage {
        program: blur::PROGRAM,
        dir,
        params: [Slot::P1, Slot::Zero, Slot::Zero, Slot::Zero, Slot::Zero],
    };
    EffectDef {
        name: NAME,
        stages: vec![
            Stage {
                program: EDGE,
                dir: (0.0, 0.0),
                params: [Slot::P0, Slot::Zero, Slot::Zero, Slot::P3, Slot::Zero],
            },
            blur_pass((1.0, 0.0)),
            blur_pass((0.0, 1.0)),
            Stage {
                program: COMBINE,
                dir: (0.0, 0.0),
                params: [Slot::Zero, Slot::Zero, Slot::P2, Slot::Zero, Slot::P4],
            },
        ],
    }
}

//! 移轴 / 微缩景观：全图高斯模糊后，按对焦带与原图混合。
//! uP0=模糊 sigma，uP1=对焦中心[0,1]（沿对焦轴），uP2=清晰带宽[0.02,0.8]，
//! uP3=对焦轴角度(度)（0=水平带，90=竖直带）。

use super::{blur, frag, EffectDef, Slot, Stage};

pub const COMBINE: &str = "tilt_shift_combine";
pub const NAME: &str = "tilt_shift";

pub fn combine_program() -> (&'static str, String) {
    (
        COMBINE,
        frag(
            "    vec4 sharp = texture(uSrc, uv);
    vec4 soft = texture(uTex, uv);
    float focus = clamp(uP1, 0.0, 1.0);
    float band = clamp(uP2, 0.02, 0.8);
    float ang = radians(uP3);
    // 沿对焦轴投影：轴垂直方向的距离决定模糊量
    vec2 n = vec2(cos(ang), sin(ang));
    float proj = dot(uv - 0.5, n) + 0.5;
    float d = abs(proj - focus);
    // 带内清晰，带外 soft 过渡
    float blurAmt = smoothstep(band * 0.35, band, d);
    fragColor = mix(sharp, soft, blurAmt);",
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

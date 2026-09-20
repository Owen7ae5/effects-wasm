//! 高斯模糊（可分离卷积：水平 + 垂直两遍）。uP0=sigma，uDir=方向。
//!
//! 线性采样高斯：把相邻两 texel 合并为一次双线性采样；核半径 3σ（≈99.7% 能量）。

use super::{frag, EffectDef, Slot, Stage};

/// 着色器程序 key（被毛玻璃 / 辉光复用）。
pub const PROGRAM: &str = "blur";
/// 特效名。
pub const NAME: &str = "gaussian_blur";

pub fn program() -> (&'static str, String) {
    (
        PROGRAM,
        frag(
            "    if (uP0 <= 0.0) { fragColor = texture(uTex, uv); return; }
    // MAX_R 仅为安全上界；实际循环按 radius 提前 break。
    const int MAX_R = 192;
    float sigma = max(uP0, 1.0e-4);
    float radius = min(ceil(3.0 * sigma), float(MAX_R));
    float twoSigma2 = 2.0 * sigma * sigma;
    vec2 ds = uTexel * uDir;

    vec4 acc = texture(uTex, uv);
    float wsum = 1.0;

    // 正负方向成对 (i, i+1)；若 i+1 超出 radius 则只取 i，避免核轻微外扩。
    for (int i = 1; i <= MAX_R; i += 2) {
        float a = float(i);
        if (a > radius) break;
        float b = float(i + 1);
        float w0 = exp(-(a * a) / twoSigma2);
        if (b <= radius) {
            float w1 = exp(-(b * b) / twoSigma2);
            float w = w0 + w1;
            float off = (a * w0 + b * w1) / w;
            acc += texture(uTex, uv + ds * off) * w;
            acc += texture(uTex, uv - ds * off) * w;
            wsum += 2.0 * w;
        } else {
            acc += texture(uTex, uv + ds * a) * w0;
            acc += texture(uTex, uv - ds * a) * w0;
            wsum += 2.0 * w0;
        }
    }
    fragColor = acc / wsum;",
        ),
    )
}

/// 单遍一维模糊。`dir` 指定方向，sigma 取自 P0。
pub fn pass(dir: (f32, f32)) -> Stage {
    Stage {
        program: PROGRAM,
        dir,
        params: [Slot::P0, Slot::Zero, Slot::Zero, Slot::Zero, Slot::Zero],
    }
}

pub fn effect() -> EffectDef {
    EffectDef {
        name: NAME,
        stages: vec![pass((1.0, 0.0)), pass((0.0, 1.0))],
    }
}

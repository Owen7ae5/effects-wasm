//! 方向（运动）模糊：沿单一方向的一维高斯模糊。
//! uP0=sigma·强度，uP1=角度(度)（0=X 轴水平，90=Y 轴垂直，可取任意角）。
//!
//! 与 `gaussian_blur` 不同：本特效方向由 uP1 运行时决定（单遍即可），
//! 适合做横向/纵向/斜向的运动拖影；高斯模糊则是水平+垂直两遍各向同性。

use super::{frag, EffectDef, Slot, Stage};

pub const NAME: &str = "motion_blur";

pub fn program() -> (&'static str, String) {
    (
        NAME,
        frag(
            "    if (uP0 <= 0.0) { fragColor = texture(uTex, uv); return; }
    float ang = radians(uP1);
    vec2 dir = vec2(cos(ang), sin(ang));
    const int MAX_R = 192;
    float sigma = max(uP0, 1.0e-4);
    float radius = min(ceil(3.0 * sigma), float(MAX_R));
    float twoSigma2 = 2.0 * sigma * sigma;
    vec2 ds = uTexel * dir;

    vec4 acc = texture(uTex, uv);
    float wsum = 1.0;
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

pub fn effect() -> EffectDef {
    EffectDef {
        name: NAME,
        stages: vec![Stage {
            program: NAME,
            dir: (0.0, 0.0),
            params: [Slot::P0, Slot::P1, Slot::Zero, Slot::Zero, Slot::Zero],
        }],
    }
}

//! 径向模糊（变焦式：从中心向外放射状拉丝）。
//! 沿射线做截断高斯加权采样，比等权 box 更干净、中心更锐。
//! uP0=强度[0,1]，uP1=中心 X[0,1]，uP2=中心 Y[0,1]。

use super::{frag, EffectDef};

pub const NAME: &str = "radial_blur";

pub fn program() -> (&'static str, String) {
    (
        NAME,
        frag(
            "    float strength = clamp(uP0, 0.0, 1.0);
    if (strength <= 0.0) { fragColor = texture(uTex, uv); return; }
    vec2 center = vec2(uP1, uP2);
    vec2 dir = uv - center;
    const int N = 32;
    // 截断高斯：靠近当前像素权重大，远端拖影渐弱。
    float sigma = 0.45;
    float twoSigma2 = 2.0 * sigma * sigma;
    vec4 acc = vec4(0.0);
    float wsum = 0.0;
    for (int i = 0; i < N; i++) {
        float t = float(i) / float(N - 1);
        float scale = 1.0 - strength * t;
        float w = exp(-(t * t) / twoSigma2);
        acc += texture(uTex, center + dir * scale) * w;
        wsum += w;
    }
    fragColor = acc / wsum;",
        ),
    )
}

pub fn effect() -> EffectDef {
    EffectDef::simple(NAME)
}

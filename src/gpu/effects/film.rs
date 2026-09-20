//! 胶片模拟：暖调曲线 + 颗粒 + 暗角 + 细微划痕。
//! uP0=颗粒[0,1]，uP1=暗角[0,1]，uP2=暖调[0,1]，uP3=对比[0,1]，uP4=划痕[0,1]。

use super::{frag, EffectDef};

pub const NAME: &str = "film";

pub fn program() -> (&'static str, String) {
    (
        NAME,
        frag(
            "    vec4 c = texture(uTex, uv);
    vec3 col = c.rgb;
    float contrast = mix(1.0, 1.35, clamp(uP3, 0.0, 1.0));
    col = clamp((col - 0.5) * contrast + 0.5, 0.0, 1.0);
    // 暖调：抬高 R、略压 B，模拟日光型胶片
    float warm = clamp(uP2, 0.0, 1.0);
    col.r = mix(col.r, min(col.r * 1.08 + 0.02, 1.0), warm);
    col.b = mix(col.b, col.b * 0.92, warm);
    col.g = mix(col.g, col.g * 1.02, warm * 0.5);
    // 等比暗角
    float vigAmt = clamp(uP1, 0.0, 1.0);
    vec2 d = toAspect(uv - 0.5);
    float r = length(d) / (0.5 * sqrt(aspectRatio() * aspectRatio() + 1.0));
    float vig = 1.0 - vigAmt * smoothstep(0.35, 1.15, r) * smoothstep(0.35, 1.15, r);
    col *= vig;
    // 胶片颗粒（亮度相关：暗部颗粒更明显）
    float grainAmt = clamp(uP0, 0.0, 1.0);
    float n = hash21(uv * vec2(1920.0, 1080.0) + 17.0);
    float lum = luma(col);
    col += (n - 0.5) * grainAmt * 0.22 * (1.0 - lum * 0.45);
    // 竖直细划痕
    float scratchAmt = clamp(uP4, 0.0, 1.0);
    float sx = floor(uv.x * 280.0);
    float sn = hash21(vec2(sx, 3.7));
    float scratch = step(0.992, sn) * (0.5 + 0.5 * sin(uv.y * 90.0 + sn * 40.0));
    col = mix(col, col + 0.18, scratch * scratchAmt);
    fragColor = vec4(clamp(col, 0.0, 1.0), c.a);",
        ),
    )
}

pub fn effect() -> EffectDef {
    EffectDef::simple(NAME)
}

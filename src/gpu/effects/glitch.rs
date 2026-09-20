//! 故障风（RGB 色差 + 随机行错位 + 扫描噪声）。
//! uP0=强度[0,1]，uP1=随机种子（拖动可换一种故障形态）。

use super::{frag, EffectDef};

pub const NAME: &str = "glitch";

pub fn program() -> (&'static str, String) {
    (
        NAME,
        frag(
            "    float amt = clamp(uP0, 0.0, 1.0);
    float seed = uP1;
    float row = floor(uv.y * 48.0);
    float h = hash21(vec2(row * 0.17 + seed, seed * 0.31));
    float pick = step(0.82, h);
    float shift = pick * (h - 0.9) * 2.0 * amt * 0.25;
    vec2 guv = vec2(fract(uv.x + shift), uv.y);
    float ca = amt * 0.02;
    vec4 sR = texture(uTex, vec2(fract(guv.x + ca), guv.y));
    vec4 sG = texture(uTex, guv);
    vec4 sB = texture(uTex, vec2(fract(guv.x - ca), guv.y));
    vec3 col = vec3(sR.r, sG.g, sB.b);
    float n = hash21(uv * 720.0 + seed);
    col += (n - 0.5) * amt * 0.18;
    // alpha 与主采样通道一致，避免透明图错位发虚。
    fragColor = vec4(clamp(col, 0.0, 1.0), sG.a);",
        ),
    )
}

pub fn effect() -> EffectDef {
    EffectDef::simple(NAME)
}

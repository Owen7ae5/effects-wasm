//! 老电视 / CRT。uP0=扫描线强度[0,1]，uP1=色差[0,1]，uP2=屏幕弯曲+暗角[0,1]。

use super::{frag, EffectDef};

pub const NAME: &str = "crt";

pub fn program() -> (&'static str, String) {
    (
        NAME,
        frag(
            "    float curve = clamp(uP2, 0.0, 1.0);
    // 桶形畸变（Brown-Conrady 近似：径向二次项）。
    vec2 cc = uv * 2.0 - 1.0;
    float r2 = dot(cc, cc);
    vec2 cuv = cc * (1.0 + curve * 0.18 * r2);
    // 轻微枕形耦合，增强 CRT 屏感
    cuv += cc.yx * cc.yx * cc * curve * 0.06;
    cuv = cuv * 0.5 + 0.5;
    if (cuv.x < 0.0 || cuv.x > 1.0 || cuv.y < 0.0 || cuv.y > 1.0) {
        fragColor = vec4(0.0, 0.0, 0.0, 1.0);
        return;
    }
    float ca = clamp(uP1, 0.0, 1.0) * 0.004;
    vec4 sR = texture(uTex, cuv + vec2(ca, 0.0));
    vec4 sG = texture(uTex, cuv);
    vec4 sB = texture(uTex, cuv - vec2(ca, 0.0));
    vec3 col = vec3(sR.r, sG.g, sB.b);
    // 扫描线：按物理像素行频
    float resY = 1.0 / max(uTexel.y, 1.0e-6);
    float scan = 0.5 + 0.5 * sin(cuv.y * resY * 3.14159265);
    col *= 1.0 - clamp(uP0, 0.0, 1.0) * (1.0 - scan) * 0.9;
    // 荫罩：RGB 周期条纹
    float mask = 0.85 + 0.15 * sin(cuv.x / max(uTexel.x, 1.0e-6) * 3.14159265 * 0.5);
    col *= mask;
    // 等比暗角
    float vig = 1.0 - curve * r2 * 0.35;
    col *= clamp(vig, 0.0, 1.0);
    fragColor = vec4(clamp(col, 0.0, 1.0), sG.a);",
        ),
    )
}

pub fn effect() -> EffectDef {
    EffectDef::simple(NAME)
}

//! 外轮廓描边（只勾主体剪影、忽略内部细节）。
//!
//! 四角颜色作背景参考；前景判定后，用多半径圆环做形态学膨胀，得到实心外轮廓环。
//! 兼容 PNG：透明区域（alpha<0.5）也视作背景。
//!
//! uP0=背景容差[0.02,1]，uP1=描边粗细(px)[1,8]，uP2=背景保留[0,1]，
//! uP3=线条色相(度)，uP4=线条彩色程度[0,1]。

use super::{frag, EffectDef};

pub const NAME: &str = "silhouette";

pub fn program() -> (&'static str, String) {
    (
        NAME,
        frag(
            "    vec3 bgColor = (texture(uTex, vec2(0.0, 0.0)).rgb
                  + texture(uTex, vec2(1.0, 0.0)).rgb
                  + texture(uTex, vec2(0.0, 1.0)).rgb
                  + texture(uTex, vec2(1.0, 1.0)).rgb) * 0.25;
    float tol = clamp(uP0, 0.02, 1.0);

    vec4 c = texture(uTex, uv);
    float selfFg = step(tol, distance(c.rgb, bgColor)) * step(0.5, c.a);

    // 多半径 × 圆周采样：填充盘状膨胀，避免单环断点。
    float thick = clamp(uP1, 1.0, 8.0);
    float near = 0.0;
    const int RINGS = 4;
    const int DIRS = 16;
    for (int ring = 1; ring <= RINGS; ring++) {
        float rr = thick * float(ring) / float(RINGS);
        for (int i = 0; i < DIRS; i++) {
            float a = 6.28318530718 * (float(i) + float(ring) * 0.5) / float(DIRS);
            vec2 pos = clamp(uv + vec2(cos(a), sin(a)) * uTexel * rr, 0.0, 1.0);
            vec4 s = texture(uTex, pos);
            float sfg = step(tol, distance(s.rgb, bgColor)) * step(0.5, s.a);
            near = max(near, sfg);
        }
    }
    float outline = (1.0 - selfFg) * near;

    vec3 lineColor = mix(vec3(0.0), hue2rgb(uP3 / 360.0), clamp(uP4, 0.0, 1.0));
    float bgKeep = clamp(uP2, 0.0, 1.0);
    vec3 bg = mix(vec3(1.0), c.rgb, bgKeep);
    vec3 col = mix(bg, c.rgb, selfFg);
    col = mix(col, lineColor, outline);
    float alpha = max(max(selfFg, outline), c.a * bgKeep);
    fragColor = vec4(col, alpha);",
        ),
    )
}

pub fn effect() -> EffectDef {
    EffectDef::simple(NAME)
}

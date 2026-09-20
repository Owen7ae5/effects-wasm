//! 轮廓描边：形态学梯度（盘状邻域 max−min 亮度）+ 阈值，再叠彩色线。
//! 相对缩放 Sobel，线宽语义更接近「像素粗细」，各向同性更好。
//! uP0=灵敏度/阈值[0.01,1]，uP1=描边粗细(px)[1,4]，uP2=背景保留[0,1]，
//! uP3=线条色相(度)，uP4=线条彩色程度[0,1]。

use super::{frag, EffectDef};

pub const NAME: &str = "outline";

pub fn program() -> (&'static str, String) {
    (
        NAME,
        frag(
            "    float thick = clamp(uP1, 1.0, 4.0);
    // 形态学梯度：盘内亮度极差，半径=thick 即线宽量级。
    float rMax = -1.0e9;
    float rMin =  1.0e9;
    const int MAX_R = 4;
    int ir = int(ceil(thick));
    for (int y = -MAX_R; y <= MAX_R; y++) {
        if (abs(y) > ir) continue;
        for (int x = -MAX_R; x <= MAX_R; x++) {
            if (abs(x) > ir) continue;
            vec2 o = vec2(float(x), float(y));
            if (dot(o, o) > thick * thick + 0.25) continue;
            float lv = luma(texture(uTex, uv + uTexel * o).rgb);
            rMax = max(rMax, lv);
            rMin = min(rMin, lv);
        }
    }
    float g = rMax - rMin;
    float thr = clamp(uP0, 0.01, 1.0);
    // 略宽的 smoothstep，抗锯齿描边
    float line = smoothstep(thr * 0.55, thr + 0.08, g);

    vec3 lineColor = mix(vec3(0.0), hue2rgb(uP3 / 360.0), clamp(uP4, 0.0, 1.0));
    vec4 c = texture(uTex, uv);
    vec3 bg = mix(vec3(1.0), c.rgb, clamp(uP2, 0.0, 1.0));
    vec3 col = mix(bg, lineColor, line);
    fragColor = vec4(col, c.a);",
        ),
    )
}

pub fn effect() -> EffectDef {
    EffectDef::simple(NAME)
}

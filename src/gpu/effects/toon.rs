//! 卡通 / 赛璐璐：色阶量化 + 形态学边缘墨线。
//! uP0=色阶数[2,12]，uP1=墨线阈值[0.02,1]，uP2=墨线粗细(px)[1,4]，uP3=墨线强度[0,1]。

use super::{frag, EffectDef};

pub const NAME: &str = "toon";

pub fn program() -> (&'static str, String) {
    (
        NAME,
        frag(
            "    vec4 c = texture(uTex, uv);
    float levels = floor(clamp(uP0, 2.0, 12.0));
    // 轻微 Bayer 抖动避免色带
    int ix = int(mod(gl_FragCoord.x, 4.0));
    int iy = int(mod(gl_FragCoord.y, 4.0));
    float bayer[16] = float[16](
        0.0, 8.0, 2.0, 10.0,
        12.0, 4.0, 14.0, 6.0,
        3.0, 11.0, 1.0, 9.0,
        15.0, 7.0, 13.0, 5.0);
    float th = (bayer[iy * 4 + ix] / 16.0 - 0.5) * 0.35 / levels;
    vec3 q = floor(c.rgb * levels + 0.5 + th) / levels;

    // 形态学梯度墨线
    float thick = clamp(uP2, 1.0, 4.0);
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
    float edge = rMax - rMin;
    float thr = clamp(uP1, 0.02, 1.0);
    float line = smoothstep(thr * 0.5, thr + 0.06, edge) * clamp(uP3, 0.0, 1.0);
    vec3 col = mix(q, vec3(0.05, 0.05, 0.08), line);
    fragColor = vec4(col, c.a);",
        ),
    )
}

pub fn effect() -> EffectDef {
    EffectDef::simple(NAME)
}

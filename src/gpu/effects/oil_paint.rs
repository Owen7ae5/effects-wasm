//! 油画：加权软 Kuwahara（四象限 + 逆方差 soft-min）。
//! 相对硬选最小方差，边界更平滑、块状跳变更少。
//! uP0=半径(px)[1,8]。

use super::{frag, EffectDef};

pub const NAME: &str = "oil_paint";

pub fn program() -> (&'static str, String) {
    (
        NAME,
        frag(
            "    int radius = int(clamp(uP0, 1.0, 8.0));
    vec4 center = texture(uTex, uv);
    vec3 c0 = center.rgb;
    vec3 c0sq = c0 * c0;
    vec3 mean[4];
    vec3 sq[4];
    for (int k = 0; k < 4; k++) { mean[k] = c0; sq[k] = c0sq; }

    // 四象限：(−,−)(+,−)(−,+)(+,+)，轴上像素归属相邻两象限（经典 Kuwahara 重叠）
    const int MAX_R = 8;
    for (int y = 0; y <= MAX_R; y++) {
        if (y > radius) break;
        for (int x = 0; x <= MAX_R; x++) {
            if (x > radius) break;
            if (x == 0 && y == 0) continue;
            vec3 c = texture(uTex, uv + uTexel * vec2(float(-x), float(-y))).rgb;
            mean[0] += c; sq[0] += c * c;
        }
    }
    for (int y = 0; y <= MAX_R; y++) {
        if (y > radius) break;
        for (int x = 0; x <= MAX_R; x++) {
            if (x > radius) break;
            if (x == 0 && y == 0) continue;
            vec3 c = texture(uTex, uv + uTexel * vec2(float(x), float(-y))).rgb;
            mean[1] += c; sq[1] += c * c;
        }
    }
    for (int y = 0; y <= MAX_R; y++) {
        if (y > radius) break;
        for (int x = 0; x <= MAX_R; x++) {
            if (x > radius) break;
            if (x == 0 && y == 0) continue;
            vec3 c = texture(uTex, uv + uTexel * vec2(float(-x), float(y))).rgb;
            mean[2] += c; sq[2] += c * c;
        }
    }
    for (int y = 0; y <= MAX_R; y++) {
        if (y > radius) break;
        for (int x = 0; x <= MAX_R; x++) {
            if (x > radius) break;
            if (x == 0 && y == 0) continue;
            vec3 c = texture(uTex, uv + uTexel * vec2(float(x), float(y))).rgb;
            mean[3] += c; sq[3] += c * c;
        }
    }

    float n = float((radius + 1) * (radius + 1));
    // soft-min：w ∝ exp(−α · var)，α 越大越接近硬选
    const float ALPHA = 32.0;
    vec3 outc = vec3(0.0);
    float wsum = 0.0;
    for (int k = 0; k < 4; k++) {
        vec3 m = mean[k] / n;
        vec3 v = abs(sq[k] / n - m * m);
        float var = max(v.r + v.g + v.b, 0.0);
        float w = exp(-ALPHA * var);
        outc += m * w;
        wsum += w;
    }
    fragColor = vec4(outc / max(wsum, 1.0e-6), center.a);",
        ),
    )
}

pub fn effect() -> EffectDef {
    EffectDef::simple(NAME)
}

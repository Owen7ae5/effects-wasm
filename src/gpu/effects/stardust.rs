//! 星尘闪烁。在原图上叠加程序化星点（软核 + 十字辉光，additive），可选氛围压暗。
//! uP0=密度[2,48]，uP1=亮度[0,2]，uP2=星点大小[0.2,2]，uP3=氛围压暗[0,1]，uP4=随机种子。

use super::{frag, EffectDef};

pub const NAME: &str = "stardust";

pub fn program() -> (&'static str, String) {
    (
        NAME,
        frag(
            "    float density = clamp(uP0, 2.0, 48.0);
    float intensity = clamp(uP1, 0.0, 2.0);
    float sizeMul = clamp(uP2, 0.2, 2.0);
    float atmosphere = clamp(uP3, 0.0, 1.0);
    float seed = uP4;

    vec4 src = texture(uTex, uv);
    float ar = aspectRatio();
    vec3 stars = vec3(0.0);

    for (int layer = 0; layer < 2; layer++) {
        float t = float(layer);
        float dens = density * mix(1.0, 0.45, t);
        float layerGain = mix(0.55, 1.35, t);
        float layerSize = sizeMul * mix(0.7, 1.25, t);
        vec2 scale = vec2(dens, dens / max(ar, 1.0e-4));
        vec2 p = uv * scale + vec2(seed * (0.13 + t * 0.37), seed * (0.29 - t * 0.11));
        vec2 ip = floor(p);
        vec2 fp = fract(p);

        for (int y = -1; y <= 1; y++) {
            for (int x = -1; x <= 1; x++) {
                vec2 g = vec2(float(x), float(y));
                vec2 id = ip + g;
                vec2 rnd = hash22(id + vec2(seed * 0.17 + t * 3.1, seed * -0.09 - t * 1.7));
                float alive = step(0.62, rnd.x);
                vec2 center = g + rnd;
                vec2 d = (fp - center) / max(layerSize, 1.0e-3);
                float dist2 = dot(d, d);
                float brightness = 0.35 + rnd.y * 0.65;
                float core = exp(-dist2 * 90.0) * brightness;
                float ax = abs(d.x);
                float ay = abs(d.y);
                float spike = max(0.0, 1.0 - ax * 42.0) * max(0.0, 1.0 - ay * 7.0)
                            + max(0.0, 1.0 - ay * 42.0) * max(0.0, 1.0 - ax * 7.0);
                spike *= brightness * 0.32;
                float spark = (core + spike) * alive * layerGain;
                vec3 tint = mix(vec3(0.78, 0.88, 1.0), vec3(1.0, 0.92, 0.72), rnd.y);
                stars += tint * spark;
            }
        }
    }

    float lum = luma(src.rgb);
    vec2 fromC = toAspect(uv - 0.5);
    float vig = smoothstep(0.15, 0.95, length(fromC));
    float dark = mix(1.0, (0.28 + lum * 0.45) * (1.0 - vig * 0.55), atmosphere);
    vec3 col = src.rgb * dark + stars * intensity;
    fragColor = vec4(clamp(col, 0.0, 1.0), src.a);",
        ),
    )
}

pub fn effect() -> EffectDef {
    EffectDef::simple(NAME)
}

//! 碎片化（Voronoi 玻璃碎裂）。把画面切成不规则碎块，碎块从“碎裂中心”向外迸开并在缝隙处生成裂纹。
//! uP0=碎片密度[2,40]，uP1=位移强度[0,1]，uP2=裂纹宽度[0,1]，uP3=中心X[0,1]，uP4=中心Y[0,1]。

use super::{frag, EffectDef};

pub const NAME: &str = "shatter";

pub fn program() -> (&'static str, String) {
    (
        NAME,
        frag(
            "    float density = clamp(uP0, 2.0, 40.0);
    float ar = aspectRatio();
    vec2 scale = vec2(density, density / max(ar, 1.0e-4));
    vec2 ctr = vec2(uP3, uP4);
    vec2 p = (uv - ctr) * scale;
    vec2 ip = floor(p);
    vec2 fp = p - ip;

    vec2 mPoint = vec2(0.0);
    vec2 mCell = vec2(0.0);
    float md = 1.0e9;
    for (int y = -1; y <= 1; y++) {
        for (int x = -1; x <= 1; x++) {
            vec2 g = vec2(float(x), float(y));
            vec2 r = ip + g;
            vec2 o = hash22(r);
            vec2 pt = g + o;
            float d = dot(pt - fp, pt - fp);
            if (d < md) { md = d; mPoint = pt; mCell = r; }
        }
    }

    float edge = 1.0e9;
    for (int y = -1; y <= 1; y++) {
        for (int x = -1; x <= 1; x++) {
            vec2 g = vec2(float(x), float(y));
            vec2 r = ip + g;
            vec2 o = hash22(r);
            vec2 pt = g + o;
            vec2 diff = pt - mPoint;
            float dd = dot(diff, diff);
            if (dd > 1.0e-4) {
                edge = min(edge, dot(0.5 * (pt + mPoint) - fp, diff * inversesqrt(dd)));
            }
        }
    }

    vec2 radial = (ip + mPoint) / scale;
    vec2 rnd = hash22(mCell + vec2(19.0, 7.0));
    vec2 push = (radial + (rnd - 0.5) * 0.6) * clamp(uP1, 0.0, 1.0) * 0.5;
    vec4 c = texture(uTex, clamp(uv - push, 0.0, 1.0));

    float gap = clamp(uP2, 0.0, 1.0);
    float crack = smoothstep(0.0, gap * 0.12 + 0.003, edge);
    c.rgb *= mix(1.0, crack, step(0.001, gap));
    fragColor = c;",
        ),
    )
}

pub fn effect() -> EffectDef {
    EffectDef::simple(NAME)
}

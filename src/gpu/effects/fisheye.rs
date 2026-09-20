//! 鱼眼镜头：等距投影近似（equidistant fisheye）。
//! uP0=强度[0,1]，uP1=缩放[0.5,2]，uP2=中心X[0,1]，uP3=中心Y[0,1]。

use super::{frag, EffectDef};

pub const NAME: &str = "fisheye";

pub fn program() -> (&'static str, String) {
    (
        NAME,
        frag(
            "    float strength = clamp(uP0, 0.0, 1.0);
    float zoom = clamp(uP1, 0.5, 2.0);
    vec2 ctr = vec2(uP2, uP3);
    vec2 d = toAspect(uv - ctr) / zoom;
    float r = length(d);
    if (r < 1.0e-5 || strength <= 0.0) {
        fragColor = texture(uTex, uv);
        return;
    }
    // 等距鱼眼：r' = atan(k*r)/k，k 随强度增大
    float k = mix(0.01, 2.2, strength);
    float r2 = atan(k * r) / k;
    // 圆形裁切外黑边
    float maxR = 0.5 * max(aspectRatio(), 1.0) / zoom + 0.02;
    if (r2 > maxR * mix(2.0, 1.0, strength * 0.85)) {
        fragColor = vec4(0.0, 0.0, 0.0, texture(uTex, uv).a);
        return;
    }
    vec2 nd = d * (r2 / r);
    vec2 suv = fromAspect(nd) + ctr;
    if (suv.x < 0.0 || suv.x > 1.0 || suv.y < 0.0 || suv.y > 1.0) {
        fragColor = vec4(0.0, 0.0, 0.0, texture(uTex, uv).a);
        return;
    }
    fragColor = texture(uTex, suv);",
        ),
    )
}

pub fn effect() -> EffectDef {
    EffectDef::simple(NAME)
}

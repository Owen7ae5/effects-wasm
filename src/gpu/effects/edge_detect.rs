//! Sobel 边缘检测。uP0=强度[0,4]，uP1=背景混合[0,1]（0=纯黑底，1=保留原图）。

use super::{frag, EffectDef};

pub const NAME: &str = "edge_detect";

pub fn program() -> (&'static str, String) {
    (
        NAME,
        frag(
            "    float tl = luma(texture(uTex, uv + uTexel * vec2(-1.0, -1.0)).rgb);
    float t  = luma(texture(uTex, uv + uTexel * vec2( 0.0, -1.0)).rgb);
    float tr = luma(texture(uTex, uv + uTexel * vec2( 1.0, -1.0)).rgb);
    float l  = luma(texture(uTex, uv + uTexel * vec2(-1.0,  0.0)).rgb);
    float r  = luma(texture(uTex, uv + uTexel * vec2( 1.0,  0.0)).rgb);
    float bl = luma(texture(uTex, uv + uTexel * vec2(-1.0,  1.0)).rgb);
    float b  = luma(texture(uTex, uv + uTexel * vec2( 0.0,  1.0)).rgb);
    float br = luma(texture(uTex, uv + uTexel * vec2( 1.0,  1.0)).rgb);
    float gx = -tl - 2.0 * l - bl + tr + 2.0 * r + br;
    float gy = -tl - 2.0 * t - tr + bl + 2.0 * b + br;
    float g = clamp(sqrt(gx * gx + gy * gy) * max(uP0, 0.0), 0.0, 1.0);
    vec4 c = texture(uTex, uv);
    vec3 edges = mix(vec3(g), c.rgb * g, clamp(uP1, 0.0, 1.0));
    fragColor = vec4(edges, c.a);",
        ),
    )
}

pub fn effect() -> EffectDef {
    EffectDef::simple(NAME)
}

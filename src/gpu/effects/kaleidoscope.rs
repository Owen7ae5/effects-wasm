//! 万花筒。uP0=镜像分段数[2,24]，uP1=旋转角度(度)，uP2=缩放[0.2,2]，uP3=中心X[0,1]，uP4=中心Y[0,1]。

use super::{frag, EffectDef};

pub const NAME: &str = "kaleidoscope";

pub fn program() -> (&'static str, String) {
    (
        NAME,
        frag(
            "    vec2 ctr = vec2(uP3, uP4);
    vec2 d = toAspect(uv - ctr);
    float r = length(d) / max(uP2, 0.2);
    float ang = atan(d.y, d.x) + radians(uP1);
    float seg = 6.28318530718 / floor(clamp(uP0, 2.0, 24.0));
    ang = mod(ang, seg);
    ang = abs(ang - seg * 0.5); // 沿扇形中线镜像
    vec2 nd = r * vec2(cos(ang), sin(ang));
    // 还原到用户中心（此前误写 +0.5，导致中心滑条失效）
    vec2 nuv = fromAspect(nd) + ctr;
    // 镜像回弹，避免越界拉伸。
    nuv = abs(fract(nuv * 0.5) * 2.0 - 1.0);
    fragColor = texture(uTex, nuv);",
        ),
    )
}

pub fn effect() -> EffectDef {
    EffectDef::simple(NAME)
}

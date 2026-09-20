//! 特效框架与注册表。
//!
//! 每个特效是 `effects/` 下的一个独立模块，对外提供：
//! - `program()`：该特效引入的片元着色器程序 `(key, GLSL 源码)`；
//! - `effect()`：一个 [`EffectDef`]，用声明式 [`Stage`] 列表描述渲染流程
//!   （单遍或多遍）。
//!
//! 新增一个特效只需：在 `effects/` 下加一个文件、在本文件的 `mod` 声明、
//! [`programs`] 与 [`effects`] 两个注册表里各加一行。渲染器无需改动。

pub mod blur;
pub mod bloom;
pub mod brightness_contrast;
pub mod chromatic;
pub mod crt;
pub mod dream;
pub mod duotone;
pub mod edge_detect;
pub mod emboss;
pub mod film;
pub mod fisheye;
pub mod frosted_glass;
pub mod glitch;
pub mod grayscale;
pub mod halftone;
pub mod hue_rotate;
pub mod invert;
pub mod kaleidoscope;
pub mod motion_blur;
pub mod neon;
pub mod oil_paint;
pub mod outline;
pub mod pixelate;
pub mod radial_blur;
pub mod posterize;
pub mod ripple;
pub mod saturation;
pub mod sepia;
pub mod sharpen;
pub mod shatter;
pub mod silhouette;
pub mod stardust;
pub mod swirl;
pub mod tilt_shift;
pub mod toon;
pub mod vignette;

/// 渲染时传入的全部外部参数（p0..p4）。
pub type Params = (f32, f32, f32, f32, f32);

/// 着色器参数槽来源：渲染时把特效的 `(p0..p4)` 映射到某一遍的参数。
#[derive(Clone, Copy)]
pub enum Slot {
    Zero,
    P0,
    P1,
    P2,
    P3,
    P4,
    #[allow(dead_code)]
    Const(f32),
}

impl Slot {
    /// 依据外部传入的 `(p0..p4)` 解析出本槽的实际数值。
    pub fn resolve(self, p: Params) -> f32 {
        match self {
            Slot::Zero => 0.0,
            Slot::P0 => p.0,
            Slot::P1 => p.1,
            Slot::P2 => p.2,
            Slot::P3 => p.3,
            Slot::P4 => p.4,
            Slot::Const(c) => c,
        }
    }
}

/// 一遍渲染的描述：用哪个程序、卷积方向、以及五个参数槽的映射。
#[derive(Clone)]
pub struct Stage {
    pub program: &'static str,
    pub dir: (f32, f32),
    pub params: [Slot; 5],
}

impl Stage {
    /// 直通参数（p0..p4 原样传入）、无方向的一遍。
    pub fn passthrough(program: &'static str) -> Stage {
        Stage {
            program,
            dir: (0.0, 0.0),
            params: [Slot::P0, Slot::P1, Slot::P2, Slot::P3, Slot::P4],
        }
    }
}

/// 一个特效的完整定义：名称 + 有序的渲染遍列表。
///
/// 渲染器按顺序执行各遍：第 0 遍输入为源纹理，其余遍输入为上一遍输出；
/// 最后一遍输出到屏幕（并翻转 Y），其余遍输出到离屏 framebuffer。
pub struct EffectDef {
    pub name: &'static str,
    pub stages: Vec<Stage>,
}

impl EffectDef {
    /// 单遍特效：源纹理 → 屏幕，程序 key 与特效同名。
    pub fn simple(name: &'static str) -> EffectDef {
        EffectDef {
            name,
            stages: vec![Stage::passthrough(name)],
        }
    }
}

/// 全屏三角形对的顶点着色器。
pub const VERTEX: &str = r#"#version 300 es
in vec2 aPos;
out vec2 vUv;
void main() {
    vUv = aPos * 0.5 + 0.5;
    gl_Position = vec4(aPos, 0.0, 1.0);
}
"#;

/// 片元着色器公共头部（含跨特效复用的工具函数）。
const HEADER: &str = r#"#version 300 es
precision highp float;
in vec2 vUv;
uniform sampler2D uTex;
uniform sampler2D uSrc;
uniform vec2 uTexel;
uniform vec2 uDir;
uniform float uP0;
uniform float uP1;
uniform float uP2;
uniform float uP3;
uniform float uP4;
uniform float uFlipY;
out vec4 fragColor;

// —— 共享工具 ——
// BT.601 亮度（与 JPEG / 多数图像处理管线一致）
const vec3 LUMA_BT601 = vec3(0.299, 0.587, 0.114);
float luma(vec3 c) { return dot(c, LUMA_BT601); }

// 宽/高，用于把 UV 差分校正成等比空间
float aspectRatio() { return uTexel.y / max(uTexel.x, 1.0e-8); }
vec2 toAspect(vec2 d) { return d * vec2(aspectRatio(), 1.0); }
vec2 fromAspect(vec2 d) { return d / vec2(aspectRatio(), 1.0); }

// 经典 2D hash（确定性噪声）
float hash21(vec2 p) {
    return fract(sin(dot(p, vec2(12.9898, 78.233))) * 43758.5453);
}
vec2 hash22(vec2 p) {
    return fract(sin(vec2(
        dot(p, vec2(127.1, 311.7)),
        dot(p, vec2(269.5, 183.3))
    )) * 43758.5453);
}

// 色相 [0,1] → RGB（单位饱和/明度）
vec3 hue2rgb(float h) {
    vec3 k = vec3(1.0, 2.0 / 3.0, 1.0 / 3.0);
    return clamp(abs(fract(vec3(h) + k) * 6.0 - 3.0) - 1.0, 0.0, 1.0);
}
"#;

/// 把特效主体拼成完整片元着色器：注入 `uv` 计算与 `main` 包裹。
///
/// 各特效主体中可直接使用 `uv`（已据 `uFlipY` 处理翻转）、`uTex`、`uTexel`、
/// `uDir`、`uP0/uP1/uP2/uP3/uP4`、以及头部共享函数，并向 `fragColor` 写出结果。
pub fn frag(body: &str) -> String {
    format!(
        "{header}void main() {{\n    vec2 uv = vec2(vUv.x, mix(vUv.y, 1.0 - vUv.y, uFlipY));\n{body}\n}}\n",
        header = HEADER,
        body = body,
    )
}

/// 直通拷贝程序（用于“对比原图”）。
pub fn copy_program() -> (&'static str, String) {
    ("none", frag("    fragColor = texture(uTex, uv);"))
}

/// 全部需要编译的片元着色器程序 `(key, 源码)`。
pub fn programs() -> Vec<(&'static str, String)> {
    vec![
        copy_program(),
        grayscale::program(),
        invert::program(),
        sepia::program(),
        brightness_contrast::program(),
        saturation::program(),
        hue_rotate::program(),
        sharpen::program(),
        vignette::program(),
        pixelate::program(),
        blur::program(),
        motion_blur::program(),
        radial_blur::program(),
        frosted_glass::program(),
        edge_detect::program(),
        outline::program(),
        silhouette::program(),
        emboss::program(),
        oil_paint::program(),
        swirl::program(),
        glitch::program(),
        posterize::program(),
        halftone::program(),
        crt::program(),
        kaleidoscope::program(),
        shatter::program(),
        stardust::program(),
        bloom::bright_program(),
        bloom::combine_program(),
        // 高级特效
        neon::edge_program(),
        neon::combine_program(),
        tilt_shift::combine_program(),
        dream::combine_program(),
        duotone::program(),
        toon::program(),
        fisheye::program(),
        ripple::program(),
        chromatic::program(),
        film::program(),
    ]
}

/// 全部特效定义。键即特效名。`none` 为内置的“对比原图”。
pub fn effects() -> Vec<EffectDef> {
    vec![
        EffectDef::simple("none"),
        grayscale::effect(),
        invert::effect(),
        sepia::effect(),
        brightness_contrast::effect(),
        saturation::effect(),
        hue_rotate::effect(),
        sharpen::effect(),
        vignette::effect(),
        pixelate::effect(),
        blur::effect(),
        motion_blur::effect(),
        radial_blur::effect(),
        frosted_glass::effect(),
        edge_detect::effect(),
        outline::effect(),
        silhouette::effect(),
        emboss::effect(),
        oil_paint::effect(),
        swirl::effect(),
        glitch::effect(),
        posterize::effect(),
        halftone::effect(),
        crt::effect(),
        kaleidoscope::effect(),
        shatter::effect(),
        stardust::effect(),
        bloom::effect(),
        // 高级特效
        neon::effect(),
        tilt_shift::effect(),
        dream::effect(),
        duotone::effect(),
        toon::effect(),
        fisheye::effect(),
        ripple::effect(),
        chromatic::effect(),
        film::effect(),
    ]
}

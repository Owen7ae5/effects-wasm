//! 基于 WebGL2 的 GPU 特效渲染器（Rust + wasm-bindgen + web-sys）。
//!
//! 每个特效定义在 [`effects`] 子模块下，用声明式的 [`effects::Stage`] 列表
//! 描述单遍 / 多遍渲染流程。本文件只负责通用的 WebGL2 管线：编译程序、
//! 上传纹理、按 Stage 列表执行渲染（多遍用 ping-pong framebuffer）。

mod effects;

use std::collections::HashMap;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{
    HtmlCanvasElement, HtmlImageElement, WebGl2RenderingContext as GL, WebGlFramebuffer,
    WebGlProgram, WebGlShader, WebGlTexture, WebGlUniformLocation, WebGlVertexArrayObject,
};

use effects::EffectDef;

/// 一个已链接的着色器程序及其 uniform 位置缓存。
struct ProgramInfo {
    program: WebGlProgram,
    u_tex: Option<WebGlUniformLocation>,
    u_src: Option<WebGlUniformLocation>,
    u_texel: Option<WebGlUniformLocation>,
    u_dir: Option<WebGlUniformLocation>,
    u_p0: Option<WebGlUniformLocation>,
    u_p1: Option<WebGlUniformLocation>,
    u_p2: Option<WebGlUniformLocation>,
    u_p3: Option<WebGlUniformLocation>,
    u_p4: Option<WebGlUniformLocation>,
    u_flip: Option<WebGlUniformLocation>,
}

impl ProgramInfo {
    fn new(gl: &GL, program: WebGlProgram) -> Self {
        let loc = |n: &str| gl.get_uniform_location(&program, n);
        ProgramInfo {
            u_tex: loc("uTex"),
            u_src: loc("uSrc"),
            u_texel: loc("uTexel"),
            u_dir: loc("uDir"),
            u_p0: loc("uP0"),
            u_p1: loc("uP1"),
            u_p2: loc("uP2"),
            u_p3: loc("uP3"),
            u_p4: loc("uP4"),
            u_flip: loc("uFlipY"),
            program,
        }
    }
}

/// 离屏帧缓冲及其颜色附件纹理。
struct Fbo {
    fb: WebGlFramebuffer,
    tex: WebGlTexture,
}

#[wasm_bindgen]
pub struct GpuRenderer {
    gl: GL,
    canvas: HtmlCanvasElement,
    width: i32,
    height: i32,
    src_tex: WebGlTexture,
    vao: WebGlVertexArrayObject,
    programs: HashMap<&'static str, ProgramInfo>,
    effects: HashMap<&'static str, EffectDef>,
    fbos: Vec<Fbo>,
}

#[wasm_bindgen]
impl GpuRenderer {
    /// 用给定 canvas 创建渲染器，获取 WebGL2 上下文并编译全部着色器。
    #[wasm_bindgen(constructor)]
    pub fn new(canvas: HtmlCanvasElement) -> Result<GpuRenderer, JsValue> {
        // preserveDrawingBuffer 让 canvas.toDataURL 能可靠读到渲染结果。
        let opts = js_sys::Object::new();
        js_sys::Reflect::set(&opts, &"preserveDrawingBuffer".into(), &JsValue::TRUE)?;
        js_sys::Reflect::set(&opts, &"premultipliedAlpha".into(), &JsValue::FALSE)?;

        let gl = canvas
            .get_context_with_context_options("webgl2", &opts)?
            .ok_or_else(|| JsValue::from_str("当前环境不支持 WebGL2"))?
            .dyn_into::<GL>()?;

        let vao = setup_quad(&gl)?;
        let src_tex = gl
            .create_texture()
            .ok_or_else(|| JsValue::from_str("创建纹理失败"))?;

        // 从注册表编译全部程序。
        let mut programs = HashMap::new();
        for (name, src) in effects::programs() {
            let program = link_program(&gl, effects::VERTEX, &src)?;
            programs.insert(name, ProgramInfo::new(&gl, program));
        }

        // 从注册表收集全部特效定义。
        let mut effect_map = HashMap::new();
        for def in effects::effects() {
            effect_map.insert(def.name, def);
        }

        Ok(GpuRenderer {
            gl,
            canvas,
            width: 0,
            height: 0,
            src_tex,
            vao,
            programs,
            effects: effect_map,
            fbos: Vec::new(),
        })
    }

    /// 当前 WebGL2 实现支持的最大纹理边长（像素）。
    ///
    /// JS 侧据此判断源图是否需要先降采样：超过该尺寸的纹理 / 帧缓冲会创建
    /// 失败或被静默截断，导致渲染出黑图。
    pub fn max_texture_size(&self) -> i32 {
        self.gl
            .get_parameter(GL::MAX_TEXTURE_SIZE)
            .ok()
            .and_then(|v| v.as_f64())
            .map(|v| v as i32)
            .filter(|&v| v > 0)
            .unwrap_or(2048)
    }

    /// 设置/更新源图像（由 JS 在合适分辨率绘制到一个 canvas 后传入）。
    pub fn set_source(&mut self, source: &HtmlCanvasElement) -> Result<(), JsValue> {
        let w = source.width() as i32;
        let h = source.height() as i32;
        let gl = &self.gl;
        gl.active_texture(GL::TEXTURE0);
        gl.bind_texture(GL::TEXTURE_2D, Some(&self.src_tex));
        gl.pixel_storei(GL::UNPACK_FLIP_Y_WEBGL, 0);
        gl.tex_image_2d_with_u32_and_u32_and_html_canvas_element(
            GL::TEXTURE_2D,
            0,
            GL::RGBA as i32,
            GL::RGBA,
            GL::UNSIGNED_BYTE,
            source,
        )?;
        self.finish_source(w, h)
    }

    /// 直接以 `<img>` 元素为源上传纹理，省去中间 2D canvas 的整图拷贝。
    /// 调用方须保证图像已解码完成且尺寸不超过 [`max_texture_size`]。
    pub fn set_source_image(&mut self, source: &HtmlImageElement) -> Result<(), JsValue> {
        let w = source.natural_width() as i32;
        let h = source.natural_height() as i32;
        let gl = &self.gl;
        gl.active_texture(GL::TEXTURE0);
        gl.bind_texture(GL::TEXTURE_2D, Some(&self.src_tex));
        gl.pixel_storei(GL::UNPACK_FLIP_Y_WEBGL, 0);
        gl.tex_image_2d_with_u32_and_u32_and_html_image_element(
            GL::TEXTURE_2D,
            0,
            GL::RGBA as i32,
            GL::RGBA,
            GL::UNSIGNED_BYTE,
            source,
        )?;
        self.finish_source(w, h)
    }

    /// 源纹理上传后的公共收尾：记录尺寸、配置过滤、重建 ping-pong framebuffer。
    fn finish_source(&mut self, w: i32, h: i32) -> Result<(), JsValue> {
        if w <= 0 || h <= 0 {
            return Err(JsValue::from_str("源图像尺寸无效"));
        }
        self.width = w;
        self.height = h;
        self.canvas.set_width(w as u32);
        self.canvas.set_height(h as u32);

        let gl = &self.gl;
        set_tex_params(gl);

        // 重建与图像同尺寸的两个 ping-pong framebuffer。
        for f in self.fbos.drain(..) {
            gl.delete_framebuffer(Some(&f.fb));
            gl.delete_texture(Some(&f.tex));
        }
        self.fbos.push(make_fbo(gl, w, h)?);
        self.fbos.push(make_fbo(gl, w, h)?);
        Ok(())
    }

    /// 应用指定特效并渲染到 canvas。`p0..p4` 为通用参数槽。
    ///
    /// 按特效的 Stage 列表逐遍渲染：第 0 遍读源纹理，其余遍读上一遍输出；
    /// 最后一遍输出到屏幕（翻转 Y），其余遍输出到离屏 framebuffer。
    pub fn render(
        &self,
        effect: &str,
        p0: f32,
        p1: f32,
        p2: f32,
        p3: f32,
        p4: f32,
    ) -> Result<(), JsValue> {
        if self.width == 0 {
            return Err(JsValue::from_str("尚未设置源图像"));
        }
        let def = self
            .effects
            .get(effect)
            .ok_or_else(|| JsValue::from_str(&format!("未知特效: {}", effect)))?;

        let params = (p0, p1, p2, p3, p4);
        let n = def.stages.len();
        let mut input: &WebGlTexture = &self.src_tex;

        for (i, stage) in def.stages.iter().enumerate() {
            let last = i + 1 == n;
            let info = self.prog(stage.program)?;
            let sp = (
                stage.params[0].resolve(params),
                stage.params[1].resolve(params),
                stage.params[2].resolve(params),
                stage.params[3].resolve(params),
                stage.params[4].resolve(params),
            );
            let target = if last { None } else { Some(&self.fbos[i % 2]) };
            self.pass(info, input, target, stage.dir, sp, last);
            if !last {
                input = &self.fbos[i % 2].tex;
            }
        }
        self.gl.flush();
        Ok(())
    }

    fn prog(&self, name: &str) -> Result<&ProgramInfo, JsValue> {
        self.programs
            .get(name)
            .ok_or_else(|| JsValue::from_str(&format!("未知程序: {}", name)))
    }

    /// 执行一遍渲染。`target=None` 表示渲染到屏幕（默认帧缓冲）并翻转 Y。
    fn pass(
        &self,
        info: &ProgramInfo,
        input: &WebGlTexture,
        target: Option<&Fbo>,
        dir: (f32, f32),
        p: (f32, f32, f32, f32, f32),
        flip: bool,
    ) {
        let gl = &self.gl;
        match target {
            Some(f) => gl.bind_framebuffer(GL::FRAMEBUFFER, Some(&f.fb)),
            None => gl.bind_framebuffer(GL::FRAMEBUFFER, None),
        }
        gl.viewport(0, 0, self.width, self.height);
        gl.use_program(Some(&info.program));
        gl.bind_vertex_array(Some(&self.vao));

        gl.active_texture(GL::TEXTURE0);
        gl.bind_texture(GL::TEXTURE_2D, Some(input));

        if let Some(l) = &info.u_tex {
            gl.uniform1i(Some(l), 0);
        }
        // 仅当程序声明了 uSrc 时才绑定原图到纹理单元 1：让多遍特效
        // （如辉光）能同时采样“上一遍输出”与“未处理的原图”。
        if let Some(l) = &info.u_src {
            gl.active_texture(GL::TEXTURE1);
            gl.bind_texture(GL::TEXTURE_2D, Some(&self.src_tex));
            gl.uniform1i(Some(l), 1);
            gl.active_texture(GL::TEXTURE0);
        }
        if let Some(l) = &info.u_texel {
            gl.uniform2f(Some(l), 1.0 / self.width as f32, 1.0 / self.height as f32);
        }
        if let Some(l) = &info.u_dir {
            gl.uniform2f(Some(l), dir.0, dir.1);
        }
        if let Some(l) = &info.u_p0 {
            gl.uniform1f(Some(l), p.0);
        }
        if let Some(l) = &info.u_p1 {
            gl.uniform1f(Some(l), p.1);
        }
        if let Some(l) = &info.u_p2 {
            gl.uniform1f(Some(l), p.2);
        }
        if let Some(l) = &info.u_p3 {
            gl.uniform1f(Some(l), p.3);
        }
        if let Some(l) = &info.u_p4 {
            gl.uniform1f(Some(l), p.4);
        }
        if let Some(l) = &info.u_flip {
            gl.uniform1f(Some(l), if flip { 1.0 } else { 0.0 });
        }

        gl.draw_arrays(GL::TRIANGLES, 0, 6);
    }
}

/// 创建并配置全屏四边形的 VAO（属性 `aPos` 绑定到 location 0）。
fn setup_quad(gl: &GL) -> Result<WebGlVertexArrayObject, JsValue> {
    let vao = gl
        .create_vertex_array()
        .ok_or_else(|| JsValue::from_str("创建 VAO 失败"))?;
    gl.bind_vertex_array(Some(&vao));

    let buf = gl
        .create_buffer()
        .ok_or_else(|| JsValue::from_str("创建顶点缓冲失败"))?;
    gl.bind_buffer(GL::ARRAY_BUFFER, Some(&buf));

    let verts: [f32; 12] = [
        -1.0, -1.0, 1.0, -1.0, -1.0, 1.0, -1.0, 1.0, 1.0, -1.0, 1.0, 1.0,
    ];
    // SAFETY: 视图在 buffer_data 调用期间有效，期间不分配内存。
    unsafe {
        let view = js_sys::Float32Array::view(&verts);
        gl.buffer_data_with_array_buffer_view(GL::ARRAY_BUFFER, &view, GL::STATIC_DRAW);
    }
    gl.enable_vertex_attrib_array(0);
    gl.vertex_attrib_pointer_with_i32(0, 2, GL::FLOAT, false, 0, 0);
    gl.bind_vertex_array(None);
    Ok(vao)
}

/// 设置纹理过滤与环绕模式。
fn set_tex_params(gl: &GL) {
    gl.tex_parameteri(GL::TEXTURE_2D, GL::TEXTURE_WRAP_S, GL::CLAMP_TO_EDGE as i32);
    gl.tex_parameteri(GL::TEXTURE_2D, GL::TEXTURE_WRAP_T, GL::CLAMP_TO_EDGE as i32);
    gl.tex_parameteri(GL::TEXTURE_2D, GL::TEXTURE_MIN_FILTER, GL::LINEAR as i32);
    gl.tex_parameteri(GL::TEXTURE_2D, GL::TEXTURE_MAG_FILTER, GL::LINEAR as i32);
}

/// 创建一个 `w×h` 的 RGBA framebuffer。
fn make_fbo(gl: &GL, w: i32, h: i32) -> Result<Fbo, JsValue> {
    let tex = gl
        .create_texture()
        .ok_or_else(|| JsValue::from_str("创建 FBO 纹理失败"))?;
    gl.bind_texture(GL::TEXTURE_2D, Some(&tex));
    gl.tex_image_2d_with_i32_and_i32_and_i32_and_format_and_type_and_opt_u8_array(
        GL::TEXTURE_2D,
        0,
        GL::RGBA as i32,
        w,
        h,
        0,
        GL::RGBA,
        GL::UNSIGNED_BYTE,
        None,
    )?;
    set_tex_params(gl);

    let fb = gl
        .create_framebuffer()
        .ok_or_else(|| JsValue::from_str("创建 framebuffer 失败"))?;
    gl.bind_framebuffer(GL::FRAMEBUFFER, Some(&fb));
    gl.framebuffer_texture_2d(
        GL::FRAMEBUFFER,
        GL::COLOR_ATTACHMENT0,
        GL::TEXTURE_2D,
        Some(&tex),
        0,
    );

    // 校验帧缓冲完整性：尺寸超限等情况下尽早返回明确错误，避免静默渲染黑图。
    let status = gl.check_framebuffer_status(GL::FRAMEBUFFER);
    gl.bind_framebuffer(GL::FRAMEBUFFER, None);
    if status != GL::FRAMEBUFFER_COMPLETE {
        gl.delete_framebuffer(Some(&fb));
        gl.delete_texture(Some(&tex));
        return Err(JsValue::from_str(&format!(
            "帧缓冲不完整 (0x{:x})，尺寸 {}×{} 可能超出 GPU 限制",
            status, w, h
        )));
    }
    Ok(Fbo { fb, tex })
}

/// 编译单个着色器。
fn compile_shader(gl: &GL, kind: u32, src: &str) -> Result<WebGlShader, JsValue> {
    let shader = gl
        .create_shader(kind)
        .ok_or_else(|| JsValue::from_str("创建着色器失败"))?;
    gl.shader_source(&shader, src);
    gl.compile_shader(&shader);
    if gl
        .get_shader_parameter(&shader, GL::COMPILE_STATUS)
        .as_bool()
        .unwrap_or(false)
    {
        Ok(shader)
    } else {
        let log = gl
            .get_shader_info_log(&shader)
            .unwrap_or_else(|| "未知着色器编译错误".into());
        Err(JsValue::from_str(&format!("着色器编译失败: {}", log)))
    }
}

/// 链接顶点 + 片元着色器为程序，并把属性 `aPos` 绑定到 location 0。
fn link_program(gl: &GL, vert_src: &str, frag_src: &str) -> Result<WebGlProgram, JsValue> {
    let vert = compile_shader(gl, GL::VERTEX_SHADER, vert_src)?;
    let frag = compile_shader(gl, GL::FRAGMENT_SHADER, frag_src)?;
    let program = gl
        .create_program()
        .ok_or_else(|| JsValue::from_str("创建程序失败"))?;
    gl.attach_shader(&program, &vert);
    gl.attach_shader(&program, &frag);
    gl.bind_attrib_location(&program, 0, "aPos");
    gl.link_program(&program);
    if gl
        .get_program_parameter(&program, GL::LINK_STATUS)
        .as_bool()
        .unwrap_or(false)
    {
        Ok(program)
    } else {
        let log = gl
            .get_program_info_log(&program)
            .unwrap_or_else(|| "未知链接错误".into());
        Err(JsValue::from_str(&format!("程序链接失败: {}", log)))
    }
}

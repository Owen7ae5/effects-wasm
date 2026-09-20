// GPU 特效封装：初始化 WASM，驱动 Rust 的 GpuRenderer（WebGL2 + GLSL 着色器）。
// 渲染输出到一个离屏 canvas（glCanvas），供 fabric 作为图像源显示。

import init, { GpuRenderer } from "../pkg/effects_wasm.js";

export class Gpu {
  constructor(renderer, glCanvas) {
    this.renderer = renderer;
    this.glCanvas = glCanvas; // WebGL2 渲染目标（离屏，原生分辨率）
    this.hasSource = false;
    this._maxTex = null; // GPU 最大纹理边长（懒查询并缓存）
  }

  // 该 WebGL2 实现支持的最大纹理边长。超过会创建纹理/帧缓冲失败 → 黑图。
  maxTextureSize() {
    if (this._maxTex == null) this._maxTex = this.renderer.max_texture_size();
    return this._maxTex;
  }

  // 初始化 WASM 并创建渲染器。
  static async create() {
    await init();
    const glCanvas = document.createElement("canvas");
    const renderer = new GpuRenderer(glCanvas);
    return new Gpu(renderer, glCanvas);
  }

  // 设置源图像。常规 <img> 在尺寸合法时直传纹理（省去整图拷贝）；
  // 超过 GPU 纹理上限时等比降采样到 2D canvas 后再上传，避免渲染黑图。
  setSource(drawable, w, h) {
    const max = this.maxTextureSize();
    const scale = Math.min(1, max / Math.max(w, h));

    if (scale >= 1 && drawable instanceof HTMLImageElement) {
      this.renderer.set_source_image(drawable);
    } else {
      const dw = Math.max(1, Math.round(w * scale));
      const dh = Math.max(1, Math.round(h * scale));
      const src = document.createElement("canvas");
      src.width = dw;
      src.height = dh;
      src.getContext("2d")?.drawImage(drawable, 0, 0, dw, dh);
      this.renderer.set_source(src);
    }
    this.hasSource = true;
  }

  // 应用特效并渲染到 glCanvas。`slots` 为 [p0..p4] 参数数组。返回耗时(ms)。
  render(effect, slots) {
    const [p0 = 0, p1 = 0, p2 = 0, p3 = 0, p4 = 0] = slots ?? [];
    const t0 = performance.now();
    this.renderer.render(effect, p0, p1, p2, p3, p4);
    return performance.now() - t0;
  }

  get width() {
    return this.glCanvas.width;
  }
  get height() {
    return this.glCanvas.height;
  }

  // 原生分辨率导出（glCanvas 即 GPU 渲染结果）。
  toDataURL() {
    return this.glCanvas.toDataURL("image/png");
  }
}

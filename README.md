<div align="center">

  <h1><code>effects-wasm</code></h1>

  <strong>Rust + WebGL2 的 GPU 图像特效库，编译为 WebAssembly 在浏览器中运行。</strong>

</div>

## 关于

特效由 Rust 编写的 WebGL2 GLSL 着色器计算，通过
[wasm-bindgen](https://github.com/rustwasm/wasm-bindgen) 导出为
`GpuRenderer`，在浏览器中对 canvas / 图像做实时渲染。

每个特效在 `src/gpu/effects/` 下用声明式的 `Stage` 列表描述单遍或多遍
渲染流程；渲染管线（编译程序、上传纹理、ping-pong framebuffer 多遍
渲染）由 `src/gpu/mod.rs` 统一处理。

内置约 37 种特效，包括：模糊、辉光、像素化、故障（glitch）、CRT、
万花筒、半调网点、油画、浮雕、边缘检测、鱼眼、漩涡、波纹、移轴、
星尘闪烁等。

`www/` 下附带一个演示页：用 fabric.js v7 驱动画布，可选图、切换特效、
实时调节参数并导出结果。

## 使用

### 构建

```bash
./scripts/build.sh        # wasm-pack build --target web --release，并同步到 www/pkg
```

等价于手动执行 `wasm-pack build --target web --release` 后把 `pkg/`
复制到 `www/pkg`（演示页从 `www/pkg` 加载）。

### 本地预览

```bash
./scripts/serve.sh        # 在 www/ 起静态服务器，默认 http://localhost:8080
```

### 在 JS 中调用

```js
import init, { GpuRenderer } from "./pkg/effects_wasm.js";

await init();
const renderer = new GpuRenderer(canvas);
renderer.set_source_image(img);          // 或 set_source(canvas)
renderer.render("stardust", 0.5, 0, 0, 0, 0); // (特效名, p0..p4 参数槽)
```

### 测试

```bash
wasm-pack test --headless --firefox
```

## 依赖

* [`wasm-bindgen`](https://github.com/rustwasm/wasm-bindgen) /
  [`web-sys`](https://github.com/rustwasm/wasm-bindgen/tree/master/crates/web-sys)
  —— WebAssembly 与 JavaScript / WebGL2 之间的桥接。
* 演示页使用 [fabric.js v7](https://fabricjs.com/)（CDN 引入）。

## License

Licensed under either of

* Apache License, Version 2.0, ([LICENSE-APACHE](LICENSE-APACHE) or http://www.apache.org/licenses/LICENSE-2.0)
* MIT license ([LICENSE-MIT](LICENSE-MIT) or http://opensource.org/licenses/MIT)

at your option.

### Contribution

Unless you explicitly state otherwise, any contribution intentionally
submitted for inclusion in the work by you, as defined in the Apache-2.0
license, shall be dual licensed as above, without any additional terms or
conditions.

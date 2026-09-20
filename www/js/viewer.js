// 基于 fabric.js v7 的交互画布：把 GPU 渲染输出（glCanvas）作为一张可
// 拖拽/缩放/旋转的图像显示。GPU 像素更新后调用 refresh() 让 fabric 重绘。
/// <reference path="../types/fabric.d.ts" />
import { Canvas, FabricImage, version as fabricVersion } from "fabric";

export class Viewer {
  constructor(canvasEl, glCanvas) {
    this.canvas = new Canvas(canvasEl, {
      backgroundColor: "transparent",
      preserveObjectStacking: true,
      selection: false,
    });
    this.glCanvas = glCanvas;
    this.img = null;
    console.log("fabricVersion", fabricVersion);
  }

  // 容器尺寸变化时调整画布大小。
  resize(width, height) {
    this.canvas.setDimensions({ width, height });
    if (this.img) this.fit();
  }

  // 源图像（尺寸）变化：首次创建 FabricImage，之后替换其元素并适配视图。
  syncSource() {
    if (!this.img) {
      this.img = new FabricImage(this.glCanvas, {
        cornerColor: "#6ea8fe",
        cornerStyle: "circle",
        borderColor: "#6ea8fe",
        transparentCorners: false,
      });
      this.canvas.add(this.img);
    } else {
      this.img.setElement(this.glCanvas);
    }
    this.fit();
  }

  // GPU 像素已更新（尺寸不变）：标记脏并重绘。
  refresh() {
    if (!this.img) return;
    this.img.set("dirty", true);
    this.canvas.requestRenderAll();
  }

  // 等比缩放并居中以适应画布。
  fit() {
    if (!this.img) return;
    const pad = 48;
    const s = Math.min(
      (this.canvas.getWidth() - pad) / (this.img?.width ?? 0),
      (this.canvas.getHeight() - pad) / (this.img?.height ?? 0),
      1,
    );
    this.img.scale(s);
    this.img.rotate(0);
    this.canvas.centerObject(this.img);
    this.canvas.setActiveObject(this.img);
    this.img.setCoords();
    this.canvas.requestRenderAll();
  }

  center() {
    if (!this.img) return;
    this.canvas.centerObject(this.img);
    this.canvas.requestRenderAll();
  }

  actualSize() {
    if (!this.img) return;
    this.img.scale(1);
    this.canvas.centerObject(this.img);
    this.canvas.requestRenderAll();
  }
}

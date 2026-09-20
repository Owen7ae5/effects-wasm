/** fabric.js v7 浏览器 ESM（通过 index.html importmap 从 CDN 加载）。 */
declare module "fabric" {
  export class Canvas {
    constructor(element: HTMLCanvasElement, options?: Record<string, unknown>);
    setDimensions(size: { width: number; height: number }): void;
    getWidth(): number;
    getHeight(): number;
    add(...objects: unknown[]): unknown;
    centerObject(object: unknown): Canvas;
    setActiveObject(object: unknown): void;
    requestRenderAll(): void;
  }

  export class FabricImage {
    constructor(
      element: HTMLCanvasElement | HTMLImageElement,
      options?: Record<string, unknown>,
    );
    width: number;
    height: number;
    scale(value: number): void;
    rotate(value: number): void;
    set(key: string, value: unknown): void;
    setElement(element: HTMLCanvasElement): void;
    setCoords(): void;
  }

  export const version: string;
}

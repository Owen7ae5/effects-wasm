// 特效配置：每个特效的显示名与参数（顺序映射到 GpuRenderer.render 的 p0/p1/p2）。

export const EFFECTS = {
  gaussian_blur: {
    label: "高斯模糊",
    params: [{ id: "sigma", label: "sigma · 模糊强度", min: 0, max: 60, step: 0.5, value: 6, fmt: v => v.toFixed(1) }],
  },
  motion_blur: {
    label: "方向模糊",
    params: [
      { id: "sigma", label: "sigma · 模糊强度", min: 0, max: 60, step: 0.5, value: 12, fmt: v => v.toFixed(1) },
      { id: "angle", label: "角度 (0=X轴 / 90=Y轴)", min: 0, max: 180, step: 1, value: 0, fmt: v => v.toFixed(0) },
    ],
  },
  radial_blur: {
    label: "径向模糊",
    params: [
      { id: "strength", label: "强度", min: 0, max: 1, step: 0.01, value: 0.4, fmt: v => v.toFixed(2) },
      { id: "cx", label: "中心 X", min: 0, max: 1, step: 0.01, value: 0.5, fmt: v => v.toFixed(2) },
      { id: "cy", label: "中心 Y", min: 0, max: 1, step: 0.01, value: 0.5, fmt: v => v.toFixed(2) },
    ],
  },
  frosted_glass: {
    label: "毛玻璃",
    params: [
      { id: "sigma", label: "sigma · 模糊强度", min: 0, max: 60, step: 0.5, value: 8, fmt: v => v.toFixed(1) },
      { id: "tint", label: "tint · 乳白叠加", min: 0, max: 1, step: 0.01, value: 0.25, fmt: v => v.toFixed(2) },
      { id: "grain", label: "grain · 颗粒噪声", min: 0, max: 1, step: 0.01, value: 0.2, fmt: v => v.toFixed(2) },
    ],
  },
  grayscale: { label: "灰度", params: [] },
  sepia: { label: "复古", params: [{ id: "amount", label: "强度", min: 0, max: 1, step: 0.01, value: 1, fmt: v => v.toFixed(2) }] },
  brightness_contrast: {
    label: "亮度对比",
    params: [
      { id: "brightness", label: "亮度", min: -100, max: 100, step: 1, value: 0, fmt: v => v.toFixed(0) },
      { id: "contrast", label: "对比度", min: -100, max: 100, step: 1, value: 20, fmt: v => v.toFixed(0) },
    ],
  },
  saturation: { label: "饱和度", params: [{ id: "amount", label: "饱和度", min: 0, max: 3, step: 0.05, value: 1.5, fmt: v => v.toFixed(2) }] },
  hue_rotate: { label: "色相旋转", params: [{ id: "degrees", label: "角度 (°)", min: 0, max: 360, step: 1, value: 90, fmt: v => v.toFixed(0) }] },
  invert: { label: "反色", params: [] },
  sharpen: { label: "锐化", params: [{ id: "amount", label: "强度", min: 0, max: 5, step: 0.1, value: 2, fmt: v => v.toFixed(1) }] },
  vignette: {
    label: "暗角",
    params: [
      { id: "intensity", label: "强度", min: 0, max: 1, step: 0.01, value: 0.6, fmt: v => v.toFixed(2) },
      { id: "size", label: "亮区半径", min: 0.1, max: 1, step: 0.01, value: 0.5, fmt: v => v.toFixed(2) },
      { id: "cx", label: "中心 X", min: 0, max: 1, step: 0.01, value: 0.5, fmt: v => v.toFixed(2) },
      { id: "cy", label: "中心 Y", min: 0, max: 1, step: 0.01, value: 0.5, fmt: v => v.toFixed(2) },
    ],
  },
  pixelate: { label: "像素化", params: [{ id: "block_size", label: "块大小 (px)", min: 2, max: 64, step: 1, value: 12, fmt: v => v.toFixed(0) }] },
  bloom: {
    label: "辉光",
    params: [
      { id: "threshold", label: "高光阈值", min: 0, max: 1, step: 0.01, value: 0.6, fmt: v => v.toFixed(2) },
      { id: "sigma", label: "扩散 sigma", min: 1, max: 40, step: 0.5, value: 12, fmt: v => v.toFixed(1) },
      { id: "intensity", label: "辉光强度", min: 0, max: 3, step: 0.05, value: 1.2, fmt: v => v.toFixed(2) },
    ],
  },
  edge_detect: {
    label: "边缘检测",
    params: [
      { id: "strength", label: "强度", min: 0, max: 4, step: 0.05, value: 1.5, fmt: v => v.toFixed(2) },
      { id: "color", label: "保留原色", min: 0, max: 1, step: 0.01, value: 0, fmt: v => v.toFixed(2) },
    ],
  },
  outline: {
    label: "轮廓描边",
    params: [
      { id: "threshold", label: "灵敏度", min: 0.01, max: 1, step: 0.01, value: 0.18, fmt: v => v.toFixed(2) },
      { id: "thickness", label: "描边粗细 (px)", min: 1, max: 4, step: 0.5, value: 1.5, fmt: v => v.toFixed(1) },
      { id: "bg", label: "背景保留 (0=白底)", min: 0, max: 1, step: 0.01, value: 1, fmt: v => v.toFixed(2) },
      { id: "hue", label: "线条色相 (°)", min: 0, max: 360, step: 1, value: 0, fmt: v => v.toFixed(0) },
      { id: "color", label: "线条彩色 (0=黑)", min: 0, max: 1, step: 0.01, value: 0, fmt: v => v.toFixed(2) },
    ],
  },
  silhouette: {
    label: "外轮廓描边",
    params: [
      { id: "tol", label: "背景容差", min: 0.02, max: 1, step: 0.01, value: 0.2, fmt: v => v.toFixed(2) },
      { id: "thickness", label: "描边粗细 (px)", min: 1, max: 8, step: 0.5, value: 3, fmt: v => v.toFixed(1) },
      { id: "bg", label: "背景保留 (0=白底)", min: 0, max: 1, step: 0.01, value: 1, fmt: v => v.toFixed(2) },
      { id: "hue", label: "线条色相 (°)", min: 0, max: 360, step: 1, value: 0, fmt: v => v.toFixed(0) },
      { id: "color", label: "线条彩色 (0=黑)", min: 0, max: 1, step: 0.01, value: 0, fmt: v => v.toFixed(2) },
    ],
  },
  emboss: {
    label: "浮雕",
    params: [
      { id: "strength", label: "强度", min: 0, max: 5, step: 0.1, value: 1.5, fmt: v => v.toFixed(1) },
      { id: "angle", label: "光照角度 (°)", min: 0, max: 360, step: 1, value: 135, fmt: v => v.toFixed(0) },
      { id: "color", label: "保留原色", min: 0, max: 1, step: 0.01, value: 0, fmt: v => v.toFixed(2) },
    ],
  },
  oil_paint: { label: "油画", params: [{ id: "radius", label: "笔触半径 (px)", min: 1, max: 8, step: 1, value: 4, fmt: v => v.toFixed(0) }] },
  swirl: {
    label: "漩涡",
    params: [
      { id: "angle", label: "旋转强度 (°)", min: -720, max: 720, step: 5, value: 240, fmt: v => v.toFixed(0) },
      { id: "radius", label: "作用半径", min: 0.1, max: 1, step: 0.01, value: 0.8, fmt: v => v.toFixed(2) },
      { id: "cx", label: "中心 X", min: 0, max: 1, step: 0.01, value: 0.5, fmt: v => v.toFixed(2) },
      { id: "cy", label: "中心 Y", min: 0, max: 1, step: 0.01, value: 0.5, fmt: v => v.toFixed(2) },
    ],
  },
  glitch: {
    label: "故障",
    params: [
      { id: "amount", label: "强度", min: 0, max: 1, step: 0.01, value: 0.5, fmt: v => v.toFixed(2) },
      { id: "seed", label: "随机种子", min: 0, max: 100, step: 0.1, value: 7, fmt: v => v.toFixed(1) },
    ],
  },
  posterize: {
    label: "色调分离",
    params: [
      { id: "levels", label: "色阶数", min: 2, max: 16, step: 1, value: 5, fmt: v => v.toFixed(0) },
      { id: "dither", label: "抖动柔化", min: 0, max: 1, step: 0.01, value: 0.5, fmt: v => v.toFixed(2) },
    ],
  },
  halftone: {
    label: "半调网点",
    params: [
      { id: "size", label: "网点大小 (px)", min: 3, max: 24, step: 1, value: 8, fmt: v => v.toFixed(0) },
      { id: "angle", label: "网屏角度 (°)", min: 0, max: 90, step: 1, value: 45, fmt: v => v.toFixed(0) },
    ],
  },
  crt: {
    label: "老电视",
    params: [
      { id: "scanline", label: "扫描线", min: 0, max: 1, step: 0.01, value: 0.5, fmt: v => v.toFixed(2) },
      { id: "chroma", label: "色差", min: 0, max: 1, step: 0.01, value: 0.4, fmt: v => v.toFixed(2) },
      { id: "curve", label: "屏幕弯曲", min: 0, max: 1, step: 0.01, value: 0.3, fmt: v => v.toFixed(2) },
    ],
  },
  kaleidoscope: {
    label: "万花筒",
    params: [
      { id: "segments", label: "分段数", min: 2, max: 24, step: 1, value: 8, fmt: v => v.toFixed(0) },
      { id: "rotate", label: "旋转角度 (°)", min: 0, max: 360, step: 1, value: 0, fmt: v => v.toFixed(0) },
      { id: "zoom", label: "缩放", min: 0.2, max: 2, step: 0.01, value: 1, fmt: v => v.toFixed(2) },
      { id: "cx", label: "中心 X", min: 0, max: 1, step: 0.01, value: 0.5, fmt: v => v.toFixed(2) },
      { id: "cy", label: "中心 Y", min: 0, max: 1, step: 0.01, value: 0.5, fmt: v => v.toFixed(2) },
    ],
  },
  shatter: {
    label: "碎片化",
    params: [
      { id: "density", label: "碎片密度", min: 2, max: 40, step: 1, value: 14, fmt: v => v.toFixed(0) },
      { id: "displace", label: "位移强度", min: 0, max: 1, step: 0.01, value: 0.3, fmt: v => v.toFixed(2) },
      { id: "crack", label: "裂纹宽度", min: 0, max: 1, step: 0.01, value: 0.4, fmt: v => v.toFixed(2) },
      { id: "cx", label: "中心 X", min: 0, max: 1, step: 0.01, value: 0.5, fmt: v => v.toFixed(2) },
      { id: "cy", label: "中心 Y", min: 0, max: 1, step: 0.01, value: 0.5, fmt: v => v.toFixed(2) },
    ],
  },
  stardust: {
    label: "星尘闪烁",
    params: [
      { id: "density", label: "星点密度", min: 2, max: 48, step: 1, value: 22, fmt: v => v.toFixed(0) },
      { id: "intensity", label: "叠加亮度", min: 0, max: 2, step: 0.01, value: 1.25, fmt: v => v.toFixed(2) },
      { id: "size", label: "星点大小", min: 0.2, max: 2, step: 0.05, value: 1.1, fmt: v => v.toFixed(2) },
      { id: "atmosphere", label: "氛围压暗", min: 0, max: 1, step: 0.01, value: 0.35, fmt: v => v.toFixed(2) },
      { id: "seed", label: "随机种子", min: 0, max: 100, step: 0.1, value: 7, fmt: v => v.toFixed(1) },
    ],
  },

  // —— 高级特效 ——
  neon: {
    label: "霓虹描边",
    params: [
      { id: "threshold", label: "边缘灵敏度", min: 0.05, max: 1, step: 0.01, value: 0.22, fmt: v => v.toFixed(2) },
      { id: "sigma", label: "辉光扩散 sigma", min: 1, max: 40, step: 0.5, value: 10, fmt: v => v.toFixed(1) },
      { id: "intensity", label: "辉光强度", min: 0, max: 4, step: 0.05, value: 1.8, fmt: v => v.toFixed(2) },
      { id: "hue", label: "霓虹色相 (°)", min: 0, max: 360, step: 1, value: 300, fmt: v => v.toFixed(0) },
      { id: "dark", label: "原图压暗", min: 0, max: 1, step: 0.01, value: 0.75, fmt: v => v.toFixed(2) },
    ],
  },
  tilt_shift: {
    label: "移轴微缩",
    params: [
      { id: "sigma", label: "虚化 sigma", min: 1, max: 40, step: 0.5, value: 14, fmt: v => v.toFixed(1) },
      { id: "focus", label: "对焦位置", min: 0, max: 1, step: 0.01, value: 0.5, fmt: v => v.toFixed(2) },
      { id: "band", label: "清晰带宽", min: 0.02, max: 0.8, step: 0.01, value: 0.18, fmt: v => v.toFixed(2) },
      { id: "angle", label: "对焦轴角度 (°)", min: 0, max: 180, step: 1, value: 90, fmt: v => v.toFixed(0) },
    ],
  },
  dream: {
    label: "梦幻柔光",
    params: [
      { id: "sigma", label: "柔化 sigma", min: 1, max: 40, step: 0.5, value: 12, fmt: v => v.toFixed(1) },
      { id: "amount", label: "柔光强度", min: 0, max: 1, step: 0.01, value: 0.55, fmt: v => v.toFixed(2) },
      { id: "lift", label: "提亮", min: 0, max: 1, step: 0.01, value: 0.25, fmt: v => v.toFixed(2) },
      { id: "wash", label: "洗白", min: 0, max: 1, step: 0.01, value: 0.15, fmt: v => v.toFixed(2) },
    ],
  },
  duotone: {
    label: "双色调",
    params: [
      { id: "shadowHue", label: "阴影色相 (°)", min: 0, max: 360, step: 1, value: 240, fmt: v => v.toFixed(0) },
      { id: "highlightHue", label: "高光色相 (°)", min: 0, max: 360, step: 1, value: 40, fmt: v => v.toFixed(0) },
      { id: "contrast", label: "对比", min: 0.2, max: 3, step: 0.05, value: 1.2, fmt: v => v.toFixed(2) },
      { id: "amount", label: "强度", min: 0, max: 1, step: 0.01, value: 1, fmt: v => v.toFixed(2) },
      { id: "lift", label: "亮度偏移", min: -0.5, max: 0.5, step: 0.01, value: 0, fmt: v => v.toFixed(2) },
    ],
  },
  toon: {
    label: "卡通赛璐璐",
    params: [
      { id: "levels", label: "色阶数", min: 2, max: 12, step: 1, value: 5, fmt: v => v.toFixed(0) },
      { id: "threshold", label: "墨线阈值", min: 0.02, max: 1, step: 0.01, value: 0.2, fmt: v => v.toFixed(2) },
      { id: "thickness", label: "墨线粗细 (px)", min: 1, max: 4, step: 0.5, value: 1.5, fmt: v => v.toFixed(1) },
      { id: "ink", label: "墨线强度", min: 0, max: 1, step: 0.01, value: 0.85, fmt: v => v.toFixed(2) },
    ],
  },
  fisheye: {
    label: "鱼眼镜头",
    params: [
      { id: "strength", label: "畸变强度", min: 0, max: 1, step: 0.01, value: 0.7, fmt: v => v.toFixed(2) },
      { id: "zoom", label: "缩放", min: 0.5, max: 2, step: 0.01, value: 1, fmt: v => v.toFixed(2) },
      { id: "cx", label: "中心 X", min: 0, max: 1, step: 0.01, value: 0.5, fmt: v => v.toFixed(2) },
      { id: "cy", label: "中心 Y", min: 0, max: 1, step: 0.01, value: 0.5, fmt: v => v.toFixed(2) },
    ],
  },
  ripple: {
    label: "水面涟漪",
    params: [
      { id: "amplitude", label: "振幅", min: 0, max: 1, step: 0.01, value: 0.45, fmt: v => v.toFixed(2) },
      { id: "frequency", label: "频率", min: 1, max: 40, step: 0.5, value: 12, fmt: v => v.toFixed(1) },
      { id: "cx", label: "中心 X", min: 0, max: 1, step: 0.01, value: 0.5, fmt: v => v.toFixed(2) },
      { id: "cy", label: "中心 Y", min: 0, max: 1, step: 0.01, value: 0.5, fmt: v => v.toFixed(2) },
      { id: "phase", label: "相位 (°)", min: 0, max: 360, step: 1, value: 0, fmt: v => v.toFixed(0) },
    ],
  },
  chromatic: {
    label: "镜头色差",
    params: [
      { id: "amount", label: "色散强度", min: 0, max: 1, step: 0.01, value: 0.55, fmt: v => v.toFixed(2) },
      { id: "cx", label: "中心 X", min: 0, max: 1, step: 0.01, value: 0.5, fmt: v => v.toFixed(2) },
      { id: "cy", label: "中心 Y", min: 0, max: 1, step: 0.01, value: 0.5, fmt: v => v.toFixed(2) },
      { id: "power", label: "边缘集中度", min: 0.5, max: 3, step: 0.05, value: 1.4, fmt: v => v.toFixed(2) },
    ],
  },
  film: {
    label: "胶片模拟",
    params: [
      { id: "grain", label: "颗粒", min: 0, max: 1, step: 0.01, value: 0.35, fmt: v => v.toFixed(2) },
      { id: "vignette", label: "暗角", min: 0, max: 1, step: 0.01, value: 0.4, fmt: v => v.toFixed(2) },
      { id: "warmth", label: "暖调", min: 0, max: 1, step: 0.01, value: 0.45, fmt: v => v.toFixed(2) },
      { id: "contrast", label: "对比", min: 0, max: 1, step: 0.01, value: 0.35, fmt: v => v.toFixed(2) },
      { id: "scratch", label: "划痕", min: 0, max: 1, step: 0.01, value: 0.15, fmt: v => v.toFixed(2) },
    ],
  },
};

// 把某特效的参数值对象转成 [p0, p1, p2, p3, p4]（缺省补 0）。
export function paramSlots(effect, values) {
  const defs = EFFECTS[effect].params;
  const slots = [0, 0, 0, 0, 0];
  defs.forEach((p, i) => { slots[i] = values[p.id]; });
  return slots;
}

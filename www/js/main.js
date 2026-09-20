// 入口：初始化 GPU 渲染器与 fabric 画布，连接控制面板与文件加载。

import { Gpu } from "./gpu.js";
import { Viewer } from "./viewer.js";
import { Controls } from "./controls.js";
import { EFFECTS, paramSlots } from "./effects.js";
import { buildSampleImage } from "./sample.js";

const statusEl = document.getElementById("status");
const setStatus = (msg, cls = "") => {
  statusEl.textContent = msg;
  statusEl.className = "status " + cls;
};

const stage = document.getElementById("stage");
const stageWrap = document.getElementById("stageWrap");
const timeEl = document.getElementById("time");
const dimEl = document.getElementById("dim");

// ---------- 初始化 GPU + 画布 ----------
let gpu, viewer;
try {
  gpu = await Gpu.create();
  viewer = new Viewer(stage, gpu.glCanvas);
} catch (e) {
  setStatus("初始化失败：" + e, "err");
  throw e;
}

const controls = new Controls({
  segEl: document.getElementById("effectSeg"),
  paramsEl: document.getElementById("params"),
  liveEl: document.getElementById("live"),
  onChange: scheduleApply, // 拖动滑块走节流，避免同一帧重复渲染
  initialEffect: "stardust", // demo 默认展示星尘
});

// ---------- 渲染 ----------
// 用 requestAnimationFrame 合并高频触发（拖动滑块）：每帧最多渲染一次。
let rafPending = false;
function scheduleApply() {
  if (rafPending) return;
  rafPending = true;
  requestAnimationFrame(() => {
    rafPending = false;
    apply();
  });
}

function apply() {
  if (!gpu.hasSource) return;
  const effect = controls.getEffect();
  const slots = paramSlots(effect, controls.getValues());
  let dt;
  try {
    dt = gpu.render(effect, slots);
  } catch (err) {
    setStatus("渲染出错：" + err, "err");
    return;
  }
  viewer.refresh();
  timeEl.textContent = `${dt.toFixed(2)} ms`;
  setStatus(
    `已应用「${EFFECTS[effect].label}」 · ${gpu.width}×${gpu.height} · ${dt.toFixed(2)} ms`,
    "ok",
  );
}

function setSource(drawable, w, h) {
  gpu.setSource(drawable, w, h);
  // 先把当前特效渲染进 glCanvas，再让 fabric 同步该元素并适配视图。
  gpu.render(
    controls.getEffect(),
    paramSlots(controls.getEffect(), controls.getValues()),
  );
  viewer.syncSource();
  dimEl.textContent = `${w}×${h}`;
  apply();
}

// ---------- 内置图片 ----------
// ponytail: 静态站点无法列目录，assets 里的图片在此手动登记；默认第 0 项。
const PRESETS = [
  { label: "1.png", url: "./assets/1.png" },
  { label: "2.png", url: "./assets/2.png" },
  { label: "示例图", url: null }, // null = 程序生成的内置示例
];

const presetSeg = document.getElementById("presetSeg");
function loadPreset(p, btn) {
  if (btn) {
    presetSeg
      .querySelectorAll("button")
      .forEach((b) => b.classList.remove("active"));
    btn.classList.add("active");
  }
  if (!p.url) {
    const sample = buildSampleImage();
    setSource(sample.canvas, sample.width, sample.height);
    return;
  }
  const img = new Image();
  img.onload = () => setSource(img, img.naturalWidth, img.naturalHeight);
  img.onerror = () => setStatus(`加载 ${p.url} 失败`, "err");
  img.src = p.url;
}
const presetBtns = PRESETS.map((p) => {
  const btn = document.createElement("button");
  btn.textContent = p.label;
  btn.addEventListener("click", () => loadPreset(p, btn));
  presetSeg.appendChild(btn);
  return btn;
});

// ---------- 文件加载 ----------
const fileInput = document.getElementById("file");
const drop = document.getElementById("drop");
fileInput.addEventListener(
  "change",
  () => fileInput.files[0] && handleFile(fileInput.files[0]),
);
["dragover", "dragenter"].forEach((ev) =>
  drop.addEventListener(ev, (e) => {
    e.preventDefault();
    drop.classList.add("drag");
  }),
);
["dragleave", "drop"].forEach((ev) =>
  drop.addEventListener(ev, (e) => {
    e.preventDefault();
    drop.classList.remove("drag");
  }),
);
drop.addEventListener("drop", (e) => {
  const f = e.dataTransfer.files[0];
  if (f) handleFile(f);
});

function handleFile(file) {
  presetSeg
    .querySelectorAll("button")
    .forEach((b) => b.classList.remove("active"));
  const img = new Image();
  img.onload = () => {
    URL.revokeObjectURL(img.src);
    setSource(img, img.naturalWidth, img.naturalHeight);
  };
  img.onerror = () => setStatus("图片解码失败", "err");
  img.src = URL.createObjectURL(file);
}

// ---------- 工具栏 ----------
document.getElementById("fit").addEventListener("click", () => viewer.fit());
document
  .getElementById("actual")
  .addEventListener("click", () => viewer.actualSize());
document
  .getElementById("center")
  .addEventListener("click", () => viewer.center());

const compareBtn = document.getElementById("compare");
const showOriginal = () => {
  if (gpu.hasSource) {
    gpu.render("none", [0, 0, 0, 0, 0]);
    viewer.refresh();
  }
};
compareBtn.addEventListener("mousedown", showOriginal);
compareBtn.addEventListener("touchstart", (e) => {
  e.preventDefault();
  showOriginal();
});
["mouseup", "mouseleave"].forEach((ev) =>
  compareBtn.addEventListener(ev, apply),
);
compareBtn.addEventListener("touchend", apply);

document.getElementById("apply").addEventListener("click", apply);
document.getElementById("reset").addEventListener("click", () => {
  showOriginal();
  setStatus("已显示原图（未应用滤镜）", "");
});

document.getElementById("download").addEventListener("click", () => {
  if (!gpu.hasSource) return;
  apply(); // 确保导出当前特效而非“对比原图”状态
  const a = document.createElement("a");
  a.download = `effect-${controls.getEffect()}.png`;
  a.href = gpu.toDataURL();
  a.click();
});

// ---------- 自适应画布尺寸 ----------
function fitCanvasToContainer() {
  const w = Math.max(320, stageWrap.clientWidth - 20);
  const h = Math.max(360, Math.min(640, Math.round(w * 0.6)));
  viewer.resize(w, h);
}
let resizeTimer = null;
window.addEventListener("resize", () => {
  clearTimeout(resizeTimer);
  resizeTimer = setTimeout(fitCanvasToContainer, 150);
});

// ---------- 启动 ----------
fitCanvasToContainer();
setStatus("WebGL2 + fabric.js v7 已就绪", "ok");
// 默认加载 assets/1.png；失败（如未放到 assets 目录）则回退到内置示例图。
const fallbackIdx = PRESETS.findIndex((p) => !p.url);
const defaultImg = new Image();
defaultImg.onload = () => {
  presetBtns[0].classList.add("active");
  setSource(defaultImg, defaultImg.naturalWidth, defaultImg.naturalHeight);
};
defaultImg.onerror = () => {
  setStatus("未找到 ./assets/1.png，使用内置示例图", "err");
  presetBtns[fallbackIdx]?.classList.add("active");
  const sample = buildSampleImage();
  setSource(sample.canvas, sample.width, sample.height);
};
defaultImg.src = PRESETS[0].url;

// 内置示例图：夜空渐变 + 地平线剪影 + 亮色块，便于观察星尘等叠加类特效。

export function buildSampleImage() {
  const w = 720,
    h = 480;
  const c = document.createElement("canvas");
  c.width = w;
  c.height = h;
  const g = c.getContext("2d");
  if (!g) return { canvas: c, width: w, height: h };

  // 夜空：上深蓝 → 地平线暖紫。
  const sky = g.createLinearGradient(0, 0, 0, h);
  sky.addColorStop(0, "#060818");
  sky.addColorStop(0.55, "#12183a");
  sky.addColorStop(0.82, "#2a1848");
  sky.addColorStop(1, "#3a2030");
  g.fillStyle = sky;
  g.fillRect(0, 0, w, h);

  // 远处微弱光晕（地平线）。
  const glow = g.createRadialGradient(w * 0.5, h * 0.78, 10, w * 0.5, h * 0.78, w * 0.55);
  glow.addColorStop(0, "rgba(120, 80, 160, 0.35)");
  glow.addColorStop(0.45, "rgba(60, 40, 100, 0.12)");
  glow.addColorStop(1, "rgba(0,0,0,0)");
  g.fillStyle = glow;
  g.fillRect(0, 0, w, h);

  // 山峦剪影。
  g.fillStyle = "#05060c";
  g.beginPath();
  g.moveTo(0, h);
  g.lineTo(0, h * 0.72);
  g.quadraticCurveTo(w * 0.18, h * 0.55, w * 0.32, h * 0.68);
  g.quadraticCurveTo(w * 0.48, h * 0.82, w * 0.62, h * 0.62);
  g.quadraticCurveTo(w * 0.78, h * 0.48, w * 0.92, h * 0.66);
  g.lineTo(w, h * 0.7);
  g.lineTo(w, h);
  g.closePath();
  g.fill();

  // 前景更深的山脊。
  g.fillStyle = "#03040a";
  g.beginPath();
  g.moveTo(0, h);
  g.lineTo(0, h * 0.86);
  g.quadraticCurveTo(w * 0.25, h * 0.78, w * 0.45, h * 0.88);
  g.quadraticCurveTo(w * 0.7, h * 0.96, w, h * 0.84);
  g.lineTo(w, h);
  g.closePath();
  g.fill();

  // 月亮（高光区，便于对比星点叠加）。
  const moonX = w * 0.78,
    moonY = h * 0.22,
    moonR = 36;
  const moon = g.createRadialGradient(moonX - 8, moonY - 8, 4, moonX, moonY, moonR);
  moon.addColorStop(0, "#fff8e8");
  moon.addColorStop(0.55, "#f0e0c0");
  moon.addColorStop(1, "rgba(200,180,140,0.15)");
  g.fillStyle = moon;
  g.beginPath();
  g.arc(moonX, moonY, moonR, 0, Math.PI * 2);
  g.fill();

  // 小色块：测试特效对彩色区域的影响。
  g.fillStyle = "rgba(90, 160, 255, 0.55)";
  g.beginPath();
  g.arc(w * 0.22, h * 0.3, 28, 0, Math.PI * 2);
  g.fill();

  g.fillStyle = "rgba(255, 140, 90, 0.5)";
  g.fillRect(w * 0.12, h * 0.55, 54, 54);

  g.fillStyle = "rgba(255,255,255,0.85)";
  g.font = "bold 42px system-ui, sans-serif";
  g.textAlign = "center";
  g.fillText("WASM · STARDUST", w / 2, h - 28);

  return { canvas: c, width: w, height: h };
}

// 控制面板：特效按钮 + 动态参数滑块。状态变化时回调 onChange。

import { EFFECTS } from "./effects.js";

export class Controls {
  constructor({ segEl, paramsEl, liveEl, onChange, initialEffect }) {
    this.segEl = segEl;
    this.paramsEl = paramsEl;
    this.liveEl = liveEl;
    this.onChange = onChange;
    const keys = Object.keys(EFFECTS);
    this.effect =
      initialEffect && EFFECTS[initialEffect] ? initialEffect : keys[0];
    this.paramEls = {};

    this._buildButtons();
    this.renderParams();
  }

  _buildButtons() {
    for (const [id, fx] of Object.entries(EFFECTS)) {
      const btn = document.createElement("button");
      btn.dataset.effect = id;
      btn.textContent = fx.label;
      if (id === this.effect) btn.classList.add("active");
      this.segEl.appendChild(btn);
    }
    this.segEl.addEventListener("click", (e) => {
      const btn = e.target.closest("button");
      if (!btn) return;
      this.segEl
        .querySelectorAll("button")
        .forEach((b) => b.classList.remove("active"));
      btn.classList.add("active");
      this.effect = btn.dataset.effect;
      this.renderParams();
      this.onChange();
    });
  }

  renderParams() {
    this.paramsEl.innerHTML = "";
    this.paramEls = {};
    for (const p of EFFECTS[this.effect].params) {
      const field = document.createElement("div");
      field.className = "field";
      field.innerHTML = `
        <label>${p.label}</label>
        <div class="row">
          <input type="range" min="${p.min}" max="${p.max}" step="${p.step}" value="${p.value}" />
          <span class="val">${p.fmt(p.value)}</span>
        </div>`;
      this.paramsEl.appendChild(field);
      const el = field.querySelector("input");
      const out = field.querySelector(".val");
      if (!el || !out) continue;
      this.paramEls[p.id] = el;
      el.addEventListener("input", () => {
        out.textContent = p.fmt(parseFloat(el.value));
        if (this.liveEl.checked) this.onChange();
      });
    }
  }

  getEffect() {
    return this.effect;
  }

  // 当前特效各参数的实时值。
  getValues() {
    const vals = {};
    for (const p of EFFECTS[this.effect].params) {
      vals[p.id] = parseFloat(this.paramEls[p.id].value);
    }
    return vals;
  }
}

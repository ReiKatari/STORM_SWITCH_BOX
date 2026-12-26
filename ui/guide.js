/* STORM SWITCH BOX 10.3.0 - Interactive 5-Chapter Guide (31 pins + full-height zero-void layout + shortcuts legend) */
(function () {
  "use strict";

  const CHAPTERS = [
    {
      id: "queue",
      titleKey: "g_ch1",
      img: "/assets/guide/01_Queue_Converter.png",
      jumpType: "page",
      jumpTarget: "tasks",
      jumpKey: "g_jump1",
      pins: [
        { n: 1, x: 10, y: 31, bx: 1, by: 15, bw: 17, bh: 44, tKey: "g1_1_t", dKey: "g1_1_d" },
        { n: 2, x: 42, y: 11, bx: 19, by: 6, bw: 54, bh: 9, tKey: "g1_2_t", dKey: "g1_2_d" },
        { n: 3, x: 84, y: 11, bx: 74, by: 6, bw: 24, bh: 9, tKey: "g1_7_t", dKey: "g1_7_d" },
        { n: 4, x: 44, y: 36, bx: 19, by: 16, bw: 52, bh: 48, tKey: "g1_3_t", dKey: "g1_3_d" },
        { n: 5, x: 79, y: 34, bx: 72, by: 16, bw: 14, bh: 48, tKey: "g1_5_t", dKey: "g1_5_d" },
        { n: 6, x: 92, y: 46, bx: 87, by: 16, bw: 11, bh: 48, tKey: "g1_6_t", dKey: "g1_6_d" },
        { n: 7, x: 56, y: 82, bx: 19, by: 67, bw: 79, bh: 28, tKey: "g1_4_t", dKey: "g1_4_d" }
      ]
    },
    {
      id: "inspector",
      titleKey: "g_ch2",
      img: "/assets/guide/02_Inspector_RomFS.png",
      jumpType: "modal",
      jumpTarget: "inspector",
      jumpKey: "g_jump2",
      pins: [
        { n: 1, x: 38, y: 16, bx: 12, by: 11, bw: 76, bh: 8, tKey: "g2_1_t", dKey: "g2_1_d" },
        { n: 2, x: 72, y: 21, bx: 12, by: 19, bw: 76, bh: 6, tKey: "g2_4_t", dKey: "g2_4_d" },
        { n: 3, x: 34, y: 50, bx: 12, by: 26, bw: 44, bh: 60, tKey: "g2_2_t", dKey: "g2_2_d" },
        { n: 4, x: 74, y: 44, bx: 58, by: 26, bw: 30, bh: 30, tKey: "g2_3_t", dKey: "g2_3_d" },
        { n: 5, x: 74, y: 66, bx: 58, by: 56, bw: 30, bh: 20, tKey: "g2_5_t", dKey: "g2_5_d" },
        { n: 6, x: 74, y: 82, bx: 58, by: 76, bw: 30, bh: 10, tKey: "g2_6_t", dKey: "g2_6_d" }
      ]
    },
    {
      id: "rutracker",
      titleKey: "g_ch3",
      img: "/assets/guide/03_RuTracker_Forwarder.png",
      jumpType: "modal",
      jumpTarget: "rutracker",
      jumpKey: "g_jump3",
      pins: [
        { n: 1, x: 32, y: 15, bx: 6, by: 11, bw: 58, bh: 9, tKey: "g3_1_t", dKey: "g3_1_d" },
        { n: 2, x: 80, y: 15, bx: 65, by: 11, bw: 29, bh: 9, tKey: "g3_7_t", dKey: "g3_7_d" },
        { n: 3, x: 20, y: 48, bx: 6, by: 22, bw: 27, bh: 54, tKey: "g3_2_t", dKey: "g3_2_d" },
        { n: 4, x: 50, y: 34, bx: 34, by: 22, bw: 32, bh: 24, tKey: "g3_5_t", dKey: "g3_5_d" },
        { n: 5, x: 50, y: 60, bx: 34, by: 48, bw: 32, bh: 28, tKey: "g3_3_t", dKey: "g3_3_d" },
        { n: 6, x: 81, y: 48, bx: 68, by: 22, bw: 26, bh: 54, tKey: "g3_6_t", dKey: "g3_6_d" },
        { n: 7, x: 50, y: 84, bx: 6, by: 77, bw: 88, bh: 14, tKey: "g3_4_t", dKey: "g3_4_d" }
      ]
    },
    {
      id: "library",
      titleKey: "g_ch4",
      img: "/assets/guide/04_TitleDB_Catalog.png",
      jumpType: "page",
      jumpTarget: "library",
      jumpKey: "g_jump4",
      pins: [
        { n: 1, x: 38, y: 11, bx: 19, by: 6, bw: 44, bh: 10, tKey: "g4_1_t", dKey: "g4_1_d" },
        { n: 2, x: 78, y: 11, bx: 64, by: 6, bw: 34, bh: 10, tKey: "g4_5_t", dKey: "g4_5_d" },
        { n: 3, x: 36, y: 46, bx: 19, by: 18, bw: 38, bh: 64, tKey: "g4_4_t", dKey: "g4_4_d" },
        { n: 4, x: 72, y: 46, bx: 58, by: 18, bw: 40, bh: 64, tKey: "g4_2_t", dKey: "g4_2_d" },
        { n: 5, x: 56, y: 74, bx: 30, by: 64, bw: 40, bh: 18, tKey: "g4_6_t", dKey: "g4_6_d" },
        { n: 6, x: 56, y: 90, bx: 30, by: 85, bw: 52, bh: 9, tKey: "g4_3_t", dKey: "g4_3_d" }
      ]
    },
    {
      id: "settings",
      titleKey: "g_ch5",
      img: "/assets/guide/05_Settings_Keys.png",
      jumpType: "modal",
      jumpTarget: "settings",
      jumpKey: "g_jump5",
      pins: [
        { n: 1, x: 35, y: 24, bx: 18, by: 18, bw: 64, bh: 10, tKey: "g5_1_t", dKey: "g5_1_d" },
        { n: 2, x: 50, y: 36, bx: 18, by: 29, bw: 64, bh: 13, tKey: "g5_6_t", dKey: "g5_6_d" },
        { n: 3, x: 50, y: 48, bx: 18, by: 43, bw: 64, bh: 12, tKey: "g5_2_t", dKey: "g5_2_d" },
        { n: 4, x: 50, y: 60, bx: 18, by: 56, bw: 64, bh: 10, tKey: "g5_5_t", dKey: "g5_5_d" },
        { n: 5, x: 50, y: 71, bx: 18, by: 67, bw: 64, bh: 9, tKey: "g5_3_t", dKey: "g5_3_d" },
        { n: 6, x: 50, y: 80, bx: 18, by: 76, bw: 64, bh: 7, tKey: "g5_4_t", dKey: "g5_4_d" },
        { n: 7, x: 50, y: 88, bx: 18, by: 84, bw: 64, bh: 8, tKey: "g5_7_t", dKey: "g5_7_d" }
      ]
    }
  ];

  const Guide = {
    chapterIdx: 0,
    pinIdx: 0,

    render(root, app) {
      if (!root) return;
      const ch = CHAPTERS[this.chapterIdx] || CHAPTERS[0];
      const activePin = ch.pins[this.pinIdx] || ch.pins[0];
      const isRtl = document.documentElement.dir === "rtl";

      root.innerHTML = `<div class="guide-shell">
        <div class="page-head">
          <div>
            <h1 class="page-title">${app.esc(app.t("guide_title"))}</h1>
            <p class="page-sub">${app.esc(app.t("guide_sub"))}</p>
          </div>
          <button class="btn-3d btn-primary" id="btnGuideJump" type="button">${app.esc(app.t(ch.jumpKey))}</button>
        </div>

        <div class="guide-tabs">
          ${CHAPTERS.map((c, i) => `<button class="guide-tab ${i === this.chapterIdx ? "active" : ""}" data-gch="${i}" type="button">${app.esc(app.t(c.titleKey))}</button>`).join("")}
        </div>

        <div class="guide-grid">
          <div class="guide-left-col">
            <div class="guide-shot-wrap">
              <img src="${ch.img}" alt="${app.esc(app.t(ch.titleKey))}" draggable="false"/>
              ${ch.pins.map((p, i) => {
                const bx = isRtl ? 100 - p.bx - p.bw : p.bx;
                const px = isRtl ? 100 - p.x : p.x;
                return `<div class="guide-box ${i === this.pinIdx ? "active" : ""}" style="left:${bx}%;top:${p.by}%;width:${p.bw}%;height:${p.bh}%"></div>
                  <button class="guide-pin ${i === this.pinIdx ? "active" : ""}" data-gpin="${i}" type="button" style="left:${px}%;top:${p.y}%" aria-label="${app.esc(app.t(p.tKey))}">${p.n}</button>`;
              }).join("")}
            </div>
            <div class="guide-kb-strip">
              <strong class="guide-kb-title">${app.esc(app.t("kb_title"))}:</strong>
              <span><kbd>Ctrl+F</kbd> ${app.esc(app.t("kb_search"))}</span>
              <span><kbd>Ctrl+O</kbd> ${app.esc(app.t("kb_add"))}</span>
              <span><kbd>Delete</kbd> ${app.esc(app.t("kb_del"))}</span>
              <span><kbd>F5</kbd> ${app.esc(app.t("kb_refresh"))}</span>
              <span><kbd>Esc</kbd> ${app.esc(app.t("kb_esc"))}</span>
              <span><kbd>&larr;/&rarr;</kbd> ${app.esc(app.t("kb_guide"))}</span>
            </div>
          </div>

          <div class="guide-steps">
            <div class="guide-steps-list">
              ${ch.pins.map((p, i) => `<div class="guide-step-card ${i === this.pinIdx ? "active" : ""}" data-gpin="${i}">
                <div class="guide-card-num">${p.n}</div>
                <div style="min-width:0">
                  <h4>${app.esc(app.t(p.tKey))}</h4>
                  <p>${app.esc(app.t(p.dKey))}</p>
                </div>
              </div>`).join("")}
            </div>
            <div class="guide-nav-row">
              <button class="btn-3d btn-sm btn-ghost" id="btnGuidePrev" type="button">${app.esc(app.t("guide_prev"))}</button>
              <span style="font-size:12px;color:var(--muted)" class="tabular">${activePin.n} / ${ch.pins.length}</span>
              <button class="btn-3d btn-sm btn-primary" id="btnGuideNext" type="button">${app.esc(app.t("guide_next"))}</button>
            </div>
          </div>
        </div>
        <div class="guide-sim-box">
          <strong style="font-size:12.6px">${app.esc(app.t("guide_sim_title") || "Interactive Smart Processing and Compression Estimator")}</strong>
          <div class="guide-sim-grid">
            <label style="font-size:12px">Base (GB): <strong id="gsBaseVal">12</strong><input class="storm-range" id="gsBase" type="range" min="1" max="32" value="12"/></label>
            <label style="font-size:12px">Update (GB): <strong id="gsUpdVal">3</strong><input class="storm-range" id="gsUpd" type="range" min="0" max="16" value="3"/></label>
            <label style="font-size:12px">Format: <select class="storm-select compact" id="gsFmt"><option value="0.68">NSZ (Zstd 19)</option><option value="0.72">XCZ (Zstd 18)</option><option value="0.92">NSP (Trim)</option><option value="0.65">ZCCI (3DS Zstd)</option></select></label>
            <div style="font-size:12.5px;font-weight:800;color:var(--emerald)" id="gsOut">~10.2 GB (save 4.8 GB)</div>
          </div>
        </div>
      </div>`;

      const gsCalc = () => {
        const b = Number((document.getElementById("gsBase") || {}).value || 12);
        const u = Number((document.getElementById("gsUpd") || {}).value || 3);
        const ratio = Number((document.getElementById("gsFmt") || {}).value || 0.68);
        const raw = b + u * 0.85;
        const est = raw * ratio;
        const save = Math.max(0, b + u - est);
        const bv = document.getElementById("gsBaseVal"); if (bv) bv.textContent = String(b);
        const uv = document.getElementById("gsUpdVal"); if (uv) uv.textContent = String(u);
        const out = document.getElementById("gsOut"); if (out) out.textContent = `~${est.toFixed(1)} GB (save ${save.toFixed(1)} GB)`;
      };
      ["gsBase", "gsUpd", "gsFmt"].forEach((id) => { const el = document.getElementById(id); if (el) { el.addEventListener("input", gsCalc); el.addEventListener("change", gsCalc); } });
      if (window.StormUI) {
        window.StormUI.syncSelects(root);
        window.StormUI.syncRanges(root);
      }
      gsCalc();
      root.querySelectorAll("[data-gch]").forEach((b) => {
        b.onclick = () => {
          this.chapterIdx = Number(b.dataset.gch);
          this.pinIdx = 0;
          this.render(root, app);
        };
      });
      root.querySelectorAll("[data-gpin]").forEach((el) => {
        el.onclick = () => {
          this.pinIdx = Number(el.dataset.gpin);
          this.render(root, app);
        };
      });
      const prev = document.getElementById("btnGuidePrev");
      if (prev) prev.onclick = () => this.step(-1, app);
      const next = document.getElementById("btnGuideNext");
      if (next) next.onclick = () => this.step(1, app);
      const jump = document.getElementById("btnGuideJump");
      if (jump) jump.onclick = () => {
        if (ch.jumpType === "settings" || ch.jumpTarget === "settings") {
          app.openSettingsModal();
        } else if (ch.jumpType === "modal") {
          if (ch.jumpTarget === "inspector") window.StormModals.openInspector();
          if (ch.jumpTarget === "rutracker") window.StormModals.openRuTracker();
        } else {
          app.switchPage(ch.jumpTarget);
        }
      };
    },

    step(delta, app) {
      const ch = CHAPTERS[this.chapterIdx] || CHAPTERS[0];
      this.pinIdx = (this.pinIdx + delta + ch.pins.length) % ch.pins.length;
      const root = document.getElementById("guideRoot");
      if (root) this.render(root, app);
    }
  };

  window.STORM_GUIDE = Guide;
})();

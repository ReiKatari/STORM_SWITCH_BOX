/* STORM SWITCH BOX - Interactive 5-Chapter Guide (Law #46, STORM READER parity) */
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
        { n: 2, x: 56, y: 11, bx: 19, by: 6, bw: 79, bh: 9, tKey: "g1_2_t", dKey: "g1_2_d" },
        { n: 3, x: 56, y: 44, bx: 19, by: 16, bw: 79, bh: 48, tKey: "g1_3_t", dKey: "g1_3_d" },
        { n: 4, x: 56, y: 82, bx: 19, by: 67, bw: 79, bh: 28, tKey: "g1_4_t", dKey: "g1_4_d" }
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
        { n: 1, x: 50, y: 18, bx: 12, by: 12, bw: 76, bh: 10, tKey: "g2_1_t", dKey: "g2_1_d" },
        { n: 2, x: 34, y: 54, bx: 12, by: 24, bw: 44, bh: 62, tKey: "g2_2_t", dKey: "g2_2_d" },
        { n: 3, x: 74, y: 54, bx: 58, by: 24, bw: 30, bh: 62, tKey: "g2_3_t", dKey: "g2_3_d" }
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
        { n: 1, x: 48, y: 16, bx: 6, by: 11, bw: 88, bh: 9, tKey: "g3_1_t", dKey: "g3_1_d" },
        { n: 2, x: 20, y: 52, bx: 6, by: 22, bw: 27, bh: 54, tKey: "g3_2_t", dKey: "g3_2_d" },
        { n: 3, x: 64, y: 49, bx: 34, by: 22, bw: 60, bh: 54, tKey: "g3_3_t", dKey: "g3_3_d" },
        { n: 4, x: 50, y: 84, bx: 6, by: 77, bw: 88, bh: 14, tKey: "g3_4_t", dKey: "g3_4_d" }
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
        { n: 1, x: 56, y: 11, bx: 19, by: 6, bw: 79, bh: 10, tKey: "g4_1_t", dKey: "g4_1_d" },
        { n: 2, x: 56, y: 52, bx: 19, by: 18, bw: 79, bh: 66, tKey: "g4_2_t", dKey: "g4_2_d" },
        { n: 3, x: 56, y: 90, bx: 36, by: 86, bw: 40, bh: 8, tKey: "g4_3_t", dKey: "g4_3_d" }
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
        { n: 1, x: 35, y: 27, bx: 18, by: 20, bw: 64, bh: 12, tKey: "g5_1_t", dKey: "g5_1_d" },
        { n: 2, x: 50, y: 44, bx: 18, by: 34, bw: 64, bh: 20, tKey: "g5_2_t", dKey: "g5_2_d" },
        { n: 3, x: 50, y: 65, bx: 18, by: 56, bw: 64, bh: 18, tKey: "g5_3_t", dKey: "g5_3_d" },
        { n: 4, x: 50, y: 81, bx: 18, by: 76, bw: 64, bh: 11, tKey: "g5_4_t", dKey: "g5_4_d" }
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
          <div class="guide-shot-wrap">
            <img src="${ch.img}" alt="${app.esc(app.t(ch.titleKey))}" draggable="false"/>
            ${ch.pins.map((p, i) => {
              const bx = isRtl ? 100 - p.bx - p.bw : p.bx;
              const px = isRtl ? 100 - p.x : p.x;
              return `<div class="guide-box ${i === this.pinIdx ? "active" : ""}" style="left:${bx}%;top:${p.by}%;width:${p.bw}%;height:${p.bh}%"></div>
                <button class="guide-pin ${i === this.pinIdx ? "active" : ""}" data-gpin="${i}" type="button" style="left:${px}%;top:${p.y}%" aria-label="${app.esc(app.t(p.tKey))}">${p.n}</button>`;
            }).join("")}
          </div>

          <div class="guide-steps">
            ${ch.pins.map((p, i) => `<div class="guide-step-card ${i === this.pinIdx ? "active" : ""}" data-gpin="${i}">
              <div class="guide-card-num">${p.n}</div>
              <div>
                <h4>${app.esc(app.t(p.tKey))}</h4>
                <p>${app.esc(app.t(p.dKey))}</p>
              </div>
            </div>`).join("")}
            <div class="guide-nav-row">
              <button class="btn-3d btn-sm btn-ghost" id="btnGuidePrev" type="button">${app.esc(app.t("guide_prev"))}</button>
              <span style="font-size:12px;color:var(--muted)" class="tabular">${activePin.n} / ${ch.pins.length}</span>
              <button class="btn-3d btn-sm btn-primary" id="btnGuideNext" type="button">${app.esc(app.t("guide_next"))}</button>
            </div>
          </div>
        </div>
      </div>`;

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

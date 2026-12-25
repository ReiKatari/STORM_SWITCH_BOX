/* STORM SWITCH BOX 10.1.0 - Styled Modals, Custom Select Portal, 3-Pane RuTracker, Studio, Inspector, Sender, Auditor */
(function () {
  "use strict";

  const ico = (name, cls) => window.StormIcons ? window.StormIcons.get(name, cls) : "";
  const fmtBytes = (b) => {
    const n = Number(b || 0);
    if (n <= 0) return "0 B";
    const u = ["B", "KB", "MB", "GB", "TB"];
    const i = Math.min(u.length - 1, Math.floor(Math.log(n) / Math.log(1024)));
    return (n / Math.pow(1024, i)).toFixed(i === 0 ? 0 : 2) + " " + u[i];
  };
  const fmtSpeed = (bps) => (Number(bps || 0) > 0 ? fmtBytes(bps) + "/s" : "0 B/s");

  // Web Audio gentle chime (zero external audio files, respects EnableSoundNotifications)
  function playChime() {
    try {
      const ctx = new (window.AudioContext || window.webkitAudioContext)();
      const osc = ctx.createOscillator();
      const gain = ctx.createGain();
      osc.type = "sine";
      osc.frequency.setValueAtTime(587.33, ctx.currentTime);
      osc.frequency.exponentialRampToValueAtTime(880, ctx.currentTime + 0.12);
      gain.gain.setValueAtTime(0.06, ctx.currentTime);
      gain.gain.exponentialRampToValueAtTime(0.001, ctx.currentTime + 0.35);
      osc.connect(gain);
      gain.connect(ctx.destination);
      osc.start();
      osc.stop(ctx.currentTime + 0.36);
    } catch (_) {}
  }

  // Custom Centered Modal Select Portal (Laws #50 and #55)
  function closeSelectMenu() {
    const old = document.getElementById("stormSelectPortal");
    if (old) old.remove();
    document.querySelectorAll(".storm-select-trigger.open").forEach((t) => t.classList.remove("open"));
  }

  function openSelectMenu(sel, trigger) {
    const app = window.STORM_APP;
    const wasOpen = trigger.classList.contains("open");
    closeSelectMenu();
    if (wasOpen || sel.disabled) return;
    trigger.classList.add("open");

    const portal = document.createElement("div");
    portal.id = "stormSelectPortal";
    portal.className = "ss-portal";

    const card = document.createElement("div");
    card.className = "ss-menu";
    card.setAttribute("role", "dialog");
    card.setAttribute("aria-modal", "true");

    let headTitle = app ? app.t("select_option_title") : "Select option";
    const block = sel.closest(".setting-row, .field-block");
    if (block) {
      const lbl = block.querySelector("label, .field-label");
      if (lbl && lbl.textContent.trim()) headTitle = lbl.textContent.trim();
    } else if (sel.getAttribute("aria-label")) {
      headTitle = sel.getAttribute("aria-label");
    } else if (sel.title) {
      headTitle = sel.title;
    }

    const head = document.createElement("div");
    head.className = "ss-head";
    const hTitle = document.createElement("span");
    hTitle.className = "ss-head-title";
    hTitle.textContent = headTitle;
    const hClose = document.createElement("button");
    hClose.type = "button";
    hClose.className = "storm-sq-btn storm-sq-sm storm-sq-close";
    hClose.setAttribute("aria-label", app ? app.t("btn_close") : "Close");
    hClose.innerHTML = ico("close");
    hClose.onclick = (ev) => { ev.stopPropagation(); closeSelectMenu(); };
    head.appendChild(hTitle);
    head.appendChild(hClose);
    card.appendChild(head);

    const listWrap = document.createElement("div");
    listWrap.className = "ss-list";
    listWrap.setAttribute("role", "listbox");

    Array.from(sel.options || []).forEach((opt) => {
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = "ss-item" + (opt.value === sel.value ? " active" : "");
      btn.disabled = opt.disabled;
      if (opt.dataset.fontFamily) btn.style.fontFamily = opt.dataset.fontFamily;
      const sq = document.createElement("span");
      sq.className = "ss-mark";
      const lbl = document.createElement("span");
      lbl.textContent = opt.textContent || "";
      btn.appendChild(sq);
      btn.appendChild(lbl);
      btn.onclick = (ev) => {
        ev.stopPropagation();
        if (opt.disabled) return;
        sel.value = opt.value;
        const tLbl = trigger.querySelector(".ss-trig-label");
        if (tLbl) tLbl.textContent = opt.textContent || "";
        closeSelectMenu();
        sel.dispatchEvent(new Event("change", { bubbles: true }));
      };
      listWrap.appendChild(btn);
    });

    card.appendChild(listWrap);
    portal.appendChild(card);

    let downOnPortal = false;
    portal.addEventListener("pointerdown", (ev) => { downOnPortal = (ev.target === portal); });
    portal.addEventListener("click", (ev) => {
      if (downOnPortal && ev.target === portal) closeSelectMenu();
      downOnPortal = false;
    });
    document.body.appendChild(portal);

    const activeEl = listWrap.querySelector(".ss-item.active");
    if (activeEl) activeEl.scrollIntoView({ block: "nearest" });
  }

  function syncSelects(root) {
    (root || document).querySelectorAll("select.storm-select").forEach((sel) => {
      if (sel.dataset.ssEnhanced === "1") {
        const trig = sel.nextElementSibling;
        if (trig && trig.classList.contains("storm-select-trigger")) {
          const cur = sel.options[sel.selectedIndex];
          const lbl = trig.querySelector(".ss-trig-label");
          if (lbl) lbl.textContent = cur ? cur.textContent : "";
          trig.disabled = sel.disabled;
        }
        return;
      }
      sel.dataset.ssEnhanced = "1";
      const wrap = document.createElement("div");
      wrap.className = "storm-select-wrap";
      if (sel.style.width) wrap.style.width = sel.style.width;
      if (sel.style.minWidth) wrap.style.minWidth = sel.style.minWidth;
      if (sel.style.flex) wrap.style.flex = sel.style.flex;

      const trig = document.createElement("button");
      trig.type = "button";
      trig.className = "storm-select-trigger" + (sel.classList.contains("compact") ? " compact" : "");
      trig.disabled = sel.disabled;

      const cur = sel.options[sel.selectedIndex];
      const lbl = document.createElement("span");
      lbl.className = "ss-trig-label";
      lbl.textContent = cur ? cur.textContent : "";

      trig.appendChild(lbl);
      const spanChev = document.createElement("span");
      spanChev.innerHTML = ico("chev_down");
      trig.appendChild(spanChev.firstChild);
      trig.onclick = (ev) => {
        ev.preventDefault();
        ev.stopPropagation();
        openSelectMenu(sel, trig);
      };

      sel.parentNode.insertBefore(wrap, sel);
      wrap.appendChild(sel);
      wrap.appendChild(trig);
      sel.classList.add("storm-select-native");
      sel.tabIndex = -1;
      sel.setAttribute("aria-hidden", "true");
    });
  }

  function syncRange(el) {
    const min = Number(el.min || 0);
    const max = Number(el.max || 100);
    const val = Number(el.value || 0);
    const pct = max > min ? ((val - min) / (max - min)) * 100 : 0;
    el.style.setProperty("--range-pct", pct.toFixed(1) + "%");
  }

  function syncRanges(root) {
    (root || document).querySelectorAll('input[type="range"].storm-range').forEach((el) => {
      syncRange(el);
      if (!el.dataset.rngBound) {
        el.dataset.rngBound = "1";
        el.addEventListener("input", () => syncRange(el));
      }
    });
  }

  // Context Menu
  function closeCtxMenu() {
    const m = document.getElementById("ctxMenu");
    if (m) m.classList.add("hidden");
  }

  function openCtxMenu(x, y, items) {
    const m = document.getElementById("ctxMenu");
    if (!m) return;
    m.innerHTML = "";
    items.forEach((it) => {
      if (it.sep) {
        const s = document.createElement("div");
        s.className = "ctx-sep";
        m.appendChild(s);
        return;
      }
      const b = document.createElement("button");
      b.type = "button";
      b.className = "ctx-item" + (it.danger ? " danger" : "");
      b.innerHTML = (it.icon ? ico(it.icon) : "") + `<span>${window.STORM_APP.esc(it.label)}</span>`;
      b.onclick = () => { closeCtxMenu(); if (it.onClick) it.onClick(); };
      m.appendChild(b);
    });
    m.classList.remove("hidden");
    const rect = m.getBoundingClientRect();
    const px = Math.min(x, window.innerWidth - rect.width - 10);
    const py = Math.min(y, window.innerHeight - rect.height - 10);
    m.style.left = Math.max(8, px) + "px";
    m.style.top = Math.max(8, py) + "px";
  }

  // Shared Modal Host
  let activePickerCallback = null;
  function openModal(title, html, sizeCls, footHtml, iconName) {
    const bd = document.getElementById("modalBackdrop");
    const card = document.getElementById("modalCard");
    const foot = document.getElementById("modalFoot");
    card.className = "modal-card " + (sizeCls || "");
    document.getElementById("modalTitle").innerHTML = (iconName ? ico(iconName) : "") + `<span>${window.STORM_APP.esc(title)}</span>`;
    document.getElementById("modalBody").innerHTML = html;
    document.getElementById("btnModalClose").classList.toggle("hidden", !!footHtml);
    if (footHtml) {
      foot.innerHTML = footHtml;
      foot.classList.remove("hidden");
    } else {
      foot.innerHTML = "";
      foot.classList.add("hidden");
    }
    bd.classList.remove("hidden");
    if (window.StormIcons) window.StormIcons.hydrate(card);
    syncSelects(card);
    syncRanges(card);
    return document.getElementById("modalBody");
  }

  function closeModal() {
    document.getElementById("modalBackdrop").classList.add("hidden");
    activePickerCallback = null;
  }

  // Styled Async Dialogs (ZERO native alert/confirm/prompt!)
  function styledConfirm(title, message, okLabel, danger) {
    const app = window.STORM_APP;
    return new Promise((resolve) => {
      openModal(
        title,
        `<p style="color:var(--muted);line-height:1.5">${app.esc(message)}</p>`,
        "modal-sm",
        `<button class="btn-3d ${danger ? "btn-danger" : "btn-primary"}" id="dlgOk" type="button">${app.esc(okLabel || app.t("btn_ok"))}</button>
         <button class="btn-3d btn-ghost" id="dlgCancel" type="button">${app.esc(app.t("btn_cancel"))}</button>`,
        danger ? "errors" : "check"
      );
      document.getElementById("dlgOk").onclick = () => { closeModal(); resolve(true); };
      document.getElementById("dlgCancel").onclick = () => { closeModal(); resolve(false); };
    });
  }

  function styledPrompt(title, message, defaultVal, placeholder) {
    const app = window.STORM_APP;
    return new Promise((resolve) => {
      openModal(
        title,
        `<p style="color:var(--muted);line-height:1.45">${app.esc(message)}</p>
         <input class="storm-input" id="dlgInput" value="${app.esc(defaultVal || "")}" placeholder="${app.esc(placeholder || "")}" style="width:100%"/>`,
        "modal-sm",
        `<button class="btn-3d btn-primary" id="dlgOk" type="button">${app.esc(app.t("btn_ok"))}</button>
         <button class="btn-3d btn-ghost" id="dlgCancel" type="button">${app.esc(app.t("btn_cancel"))}</button>`,
        "wrench"
      );
      const inp = document.getElementById("dlgInput");
      setTimeout(() => { inp.focus(); inp.select(); }, 30);
      document.getElementById("dlgOk").onclick = () => { const v = inp.value; closeModal(); resolve(v); };
      document.getElementById("dlgCancel").onclick = () => { closeModal(); resolve(null); };
      inp.addEventListener("keydown", (e) => {
        if (e.key === "Enter") { const v = inp.value; closeModal(); resolve(v); }
      });
    });
  }

  // Handle native picker results sent via SSE __PICKED__
  function handlePicked(payload) {
    if (!payload) return;
    const paths = payload.paths || [];
    if (!paths.length) return;
    if (activePickerCallback) {
      activePickerCallback(payload.mode, paths);
    }
  }

  // Live transfer dock updater (consumed from __TRANSFERS__ SSE)
  let liveTransfers = [];
  function updateTransfers(list) {
    liveTransfers = Array.isArray(list) ? list : [];
    const dock = document.getElementById("rtTransfersDock");
    if (dock) renderTransfersDock(dock);
  }

  function renderTransfersDock(dock) {
    const app = window.STORM_APP;
    if (!liveTransfers.length) {
      dock.innerHTML = `<div style="color:var(--muted);font-size:12px;text-align:center;padding:8px">${app.esc(app.t("rt_queue"))}: 0</div>`;
      return;
    }
    const statusMap = {
      queued: "st_pending", metadata: "st_metadata", downloading: "st_downloading",
      seeding: "st_seeding", paused: "st_paused", completed: "st_completed", failed: "st_failed"
    };
    dock.innerHTML = liveTransfers.map((tr) => `
      <div style="display:flex;align-items:center;gap:9px;padding:5px 0;border-bottom:1px solid rgba(var(--accent-rgb),0.12)">
        <div style="flex:1;min-width:0">
          <div style="font-size:12px;font-weight:700;overflow:hidden;text-overflow:ellipsis;white-space:nowrap">${app.esc(tr.title)}</div>
          <div class="prog-track" style="margin-top:3px"><div class="prog-fill ${tr.stage === "failed" ? "err" : tr.stage === "completed" || tr.stage === "seeding" ? "ok" : ""}" style="width:${Number(tr.progress || 0).toFixed(1)}%"></div></div>
        </div>
        <span class="badge ${tr.stage === "failed" ? "err" : tr.stage === "seeding" || tr.stage === "completed" ? "ok" : "info"}">${app.esc(app.t(statusMap[tr.stage] || "st_running"))}</span>
        <span class="tabular" style="font-size:11px;color:var(--muted);min-width:74px;text-align:right">${Number(tr.progress || 0).toFixed(1)}%</span>
        <span class="tabular" style="font-size:11px;color:var(--muted);min-width:118px;text-align:right">↓ ${fmtSpeed(tr.down_bps)} ↑ ${fmtSpeed(tr.up_bps)}</span>
        <span class="tabular" style="font-size:11px;color:var(--muted);min-width:56px;text-align:right">${app.esc(app.t("rt_ratio"))}: ${Number(tr.ratio || 0).toFixed(2)}</span>
        <button class="storm-sq-btn storm-sq-xs" data-tract="${tr.paused ? "resume" : "pause"}" data-trid="${app.esc(tr.id)}" title="${app.esc(tr.paused ? app.t("btn_resume_all") : app.t("btn_pause_all"))}">${ico(tr.paused ? "play" : "pause")}</button>
        <button class="storm-sq-btn storm-sq-xs danger" data-tract="remove" data-trid="${app.esc(tr.id)}" title="${app.esc(app.t("btn_delete"))}">${ico("trash")}</button>
      </div>
    `).join("");
    dock.querySelectorAll("[data-tract]").forEach((b) => {
      b.onclick = () => app.ipc("rutracker_queue_action", { action: b.dataset.tract, id: b.dataset.trid });
    });
  }

  // ==================== 1. 3-PANE RUTRACKER AND CLOUD DOWNLOADER ====================
  async function openRuTracker(initialQuery) {
    const app = window.STORM_APP;
    const s = app.state.settings || {};
    let hits = [];
    let selectedTopic = null;
    let selectedFileIdxs = new Set();
    let inspectedCloud = [];
    let accessOpen = false;
    let sortMode = "seeds";
    let roleFilter = "ALL";
    let activeTab = "all";

    const body = openModal(
      app.t("tool_rutracker"),
      `<div class="rt-shell">
        <div style="display:flex;align-items:center;gap:7px;flex-wrap:wrap">
          <div class="pill-bar" id="rtTabs">
            <button class="filter-pill active" data-rttab="all" type="button">${app.esc(app.t("rt_tab_overview"))}</button>
            <button class="filter-pill" data-rttab="files" type="button">${app.esc(app.t("rt_tab_files"))}</button>
            <button class="filter-pill" data-rttab="cloud" type="button">${app.esc(app.t("rt_tab_cloud"))}</button>
            <button class="filter-pill" data-rttab="downloads" type="button">${app.esc(app.t("rt_tab_downloads"))}</button>
          </div>
          <div class="grow"></div>
          <button class="btn-3d btn-sm btn-ghost" id="rtToggleAccess" type="button">${ico("key")}<span>${app.esc(app.t("rt_access_doh"))}</span></button>
          <button class="btn-3d btn-sm btn-amber" id="rtCfCheck" type="button">${ico("globe")}<span>${app.esc(app.t("rt_cf_check"))}</span></button>
          <button class="btn-3d btn-sm btn-ghost" id="rtImportTorrent" type="button">${ico("add_file")}<span>${app.esc(app.t("rt_import_torrent"))}</span></button>
        </div>

        <div class="rt-access-box hidden" id="rtAccessBox">
          <div class="field-block"><label class="field-label">${app.esc(app.t("rt_mirror"))}</label><input class="storm-input" id="rtMirror" value="${app.esc(s.RuTrackerMirror || "https://rutracker.org")}"/></div>
          <div class="field-block"><label class="field-label">${app.esc(app.t("rt_proxy"))}</label><input class="storm-input" id="rtProxy" value="${app.esc(s.RuTrackerProxy || "")}"/></div>
          <div class="field-block"><label class="field-label">${app.esc(app.t("rt_cookie"))}</label><input class="storm-input" type="password" id="rtCookie" value="${app.esc(s.RuTrackerCookie || "")}"/></div>
          <div class="field-block"><label class="field-label">${app.esc(app.t("rt_dl_folder"))}</label><div class="field-row"><input class="storm-input" id="rtDlDir" value="${app.esc(s.RuTrackerDownloadFolder || "")}"/><button class="btn-3d btn-sm btn-ghost" id="rtPickDl" type="button">...</button></div></div>
          <div style="display:flex;align-items:end;gap:8px"><button class="btn-3d btn-sm btn-primary" id="rtSaveAccess" type="button">${app.esc(app.t("btn_save"))}</button></div>
        </div>

        <div style="display:flex;align-items:center;gap:7px;flex-wrap:wrap">
          <select class="storm-select" id="rtCat" style="width:165px">
            <option value="all">${app.esc(app.t("rt_cat_all"))}</option>
            <option value="games">${app.esc(app.t("rt_cat_games"))}</option>
            <option value="mods">${app.esc(app.t("rt_cat_mods"))}</option>
          </select>
          <input class="storm-input grow" id="rtQuery" value="${app.esc(initialQuery || "")}" placeholder="${app.esc(app.t("search_ph"))}"/>
          <button class="btn-3d btn-primary" id="rtBtnSearch" type="button">${ico("search")}<span>${app.esc(app.t("btn_search"))}</span></button>
          <button class="btn-3d btn-emerald" id="rtBtnLive" type="button">${ico("globe")}<span>${app.esc(app.t("rt_find_open"))}</span></button>
        </div>

        <div class="pill-bar">
          <button class="filter-pill" data-rtchip="Zelda" type="button">Zelda</button>
          <button class="filter-pill" data-rtchip="Mario" type="button">Mario</button>
          <button class="filter-pill" data-rtchip="Xenoblade" type="button">Xenoblade</button>
          <button class="filter-pill" data-rtchip="RUS" type="button">RUS</button>
          <button class="filter-pill" data-rtchip="" type="button">${app.esc(app.t("rt_chip_hits"))}</button>
          <div class="grow"></div>
          <span class="badge accent tabular" id="rtCount">${app.state.rutrackerCount || 0}</span>
        </div>

        <div class="rt-bento" id="rtBento">
          <div class="rt-pane" id="rtPaneTopics">
            <div class="rt-pane-head">
              <span>${ico("rutracker")} ${app.esc(app.t("rt_topics"))}</span>
              <select class="storm-select compact" id="rtSort" style="width:110px">
                <option value="seeds">${app.esc(app.t("rt_seeds"))}</option>
                <option value="size">${app.esc(app.t("rt_size"))}</option>
              </select>
            </div>
            <div class="rt-pane-body" id="rtTopicsList"></div>
          </div>

          <div class="rt-pane" id="rtPaneFiles">
            <div class="rt-pane-head">
              <span>${ico("multi")} ${app.esc(app.t("rt_files_hdr"))}</span>
              <div style="display:flex;gap:4px">
                <button class="btn-3d btn-sm btn-ghost" id="rtSelAll" type="button">${app.esc(app.t("rt_all_files"))}</button>
                <button class="btn-3d btn-sm btn-ghost" id="rtSelMods" type="button">${app.esc(app.t("rt_mods_only"))}</button>
                <button class="btn-3d btn-sm btn-ghost" id="rtSelNone" type="button">${app.esc(app.t("rt_none_files"))}</button>
              </div>
            </div>
            <div class="rt-pane-body" id="rtFilesBody"><div style="color:var(--muted);padding:16px;text-align:center">${app.esc(app.t("rt_select_topic"))}</div></div>
          </div>

          <div class="rt-pane" id="rtPaneCloud">
            <div class="rt-pane-head"><span>${ico("globe")} ${app.esc(app.t("rt_cloud_hdr"))}</span></div>
            <div class="rt-pane-body" id="rtCloudBody">
              <div id="rtCloudLinks" style="display:flex;flex-direction:column;gap:6px"></div>
              <div class="setting-section" style="margin-top:auto">
                <div class="field-block">
                  <label class="field-label">${app.esc(app.t("rt_manual_cloud"))}</label>
                  <input class="storm-input" id="rtManualCloud" placeholder="https://disk.yandex.ru/..."/>
                </div>
                <div style="display:flex;gap:6px;flex-wrap:wrap">
                  <button class="btn-3d btn-sm btn-ghost" id="rtResolveCloud" type="button">${app.esc(app.t("rt_resolve"))}</button>
                  <button class="btn-3d btn-sm btn-primary" id="rtDlCloud" type="button">${app.esc(app.t("rt_dl_mods"))}</button>
                </div>
                <label class="check-row"><input class="storm-check" type="checkbox" id="rtAutoBuild" ${s.RuTrackerAutoBuildTask ? "checked" : ""}/><span>${app.esc(app.t("rt_auto_build"))}</span></label>
                <label class="check-row"><input class="storm-check" type="checkbox" id="rtDelSrc" ${s.RuTrackerDeleteSourceOnSuccess !== false ? "checked" : ""}/><span>${app.esc(app.t("lbl_del_src"))}</span></label>
                <div id="rtCloudResult" class="mono selectable" style="font-size:11px;color:var(--cyan);word-break:break-all"></div>
              </div>
            </div>
          </div>
        </div>

        <div id="rtQueueWrap" style="display:flex;flex-direction:column;gap:6px;flex-shrink:0">
          <div style="display:flex;align-items:center;gap:7px">
            <strong style="font-size:12px">${ico("download")} ${app.esc(app.t("rt_queue"))}</strong>
            <div class="grow"></div>
            <button class="btn-3d btn-sm btn-ghost" id="rtPauseAll" type="button">${ico("pause")}<span>${app.esc(app.t("btn_pause_all"))}</span></button>
            <button class="btn-3d btn-sm btn-ghost" id="rtResumeAll" type="button">${ico("play")}<span>${app.esc(app.t("btn_resume_all"))}</span></button>
            <button class="btn-3d btn-sm btn-ghost" id="rtClearDone" type="button">${ico("trash")}<span>${app.esc(app.t("rt_clear_done"))}</span></button>
          </div>
          <div class="rt-dock" id="rtTransfersDock"></div>
        </div>
      </div>`,
      "modal-xl",
      null,
      "rutracker"
    );

    renderTransfersDock(body.querySelector("#rtTransfersDock"));

    function applyTabLayout() {
      const pT = body.querySelector("#rtPaneTopics");
      const pF = body.querySelector("#rtPaneFiles");
      const pC = body.querySelector("#rtPaneCloud");
      const bento = body.querySelector("#rtBento");
      const qWrap = body.querySelector("#rtQueueWrap");
      bento.classList.toggle("hidden", activeTab === "downloads");
      pT.classList.toggle("hidden", activeTab === "cloud");
      pF.classList.toggle("hidden", activeTab === "cloud");
      pC.classList.toggle("hidden", activeTab === "files");
      qWrap.style.flex = activeTab === "downloads" ? "1" : "0 0 auto";
      body.querySelector("#rtTransfersDock").style.maxHeight = activeTab === "downloads" ? "420px" : "130px";
      if (activeTab === "files") bento.style.gridTemplateColumns = "minmax(260px, 0.8fr) minmax(360px, 1.4fr)";
      else if (activeTab === "cloud") bento.style.gridTemplateColumns = "1fr";
      else bento.style.gridTemplateColumns = "";
    }

    function renderTopics() {
      const list = body.querySelector("#rtTopicsList");
      const sorted = hits.slice().sort((a, b) => sortMode === "size" ? (b.size_bytes - a.size_bytes) : (b.seeds - a.seeds));
      body.querySelector("#rtCount").textContent = String(sorted.length);
      if (!sorted.length) {
        list.innerHTML = `<div style="color:var(--muted);text-align:center;padding:18px">${app.esc(app.t("rt_no_matches"))}</div>`;
        return;
      }
      list.innerHTML = sorted.slice(0, 150).map((t, i) => `
        <button class="rt-topic ${selectedTopic && selectedTopic.topic_id === t.topic_id ? "active" : ""}" data-rti="${i}" type="button">
          <div class="rt-topic-title">${app.esc(t.game_name || t.title)}</div>
          <div style="display:flex;flex-wrap:wrap;gap:4px;align-items:center">
            ${t.has_rus ? '<span class="badge ok">RUS</span>' : ""}
            ${t.display_version ? `<span class="badge info tabular">${app.esc(t.display_version)}</span>` : ""}
            <span class="badge accent tabular">▲ ${t.seeds || 0}</span>
            <span class="badge tabular">${fmtBytes(t.size_bytes)}</span>
          </div>
        </button>
      `).join("");
      list.querySelectorAll("[data-rti]").forEach((btn) => {
        btn.onclick = () => {
          selectedTopic = sorted[Number(btn.dataset.rti)];
          selectedFileIdxs = new Set((selectedTopic.files || []).map((_, idx) => idx));
          inspectedCloud = selectedTopic.cloud_links || [];
          renderTopics();
          renderFiles();
          renderCloud();
        };
      });
    }

    function renderFiles() {
      const fb = body.querySelector("#rtFilesBody");
      if (!selectedTopic) {
        fb.innerHTML = `<div style="color:var(--muted);padding:16px;text-align:center">${app.esc(app.t("rt_select_topic"))}</div>`;
        return;
      }
      const files = selectedTopic.files || [];
      fb.innerHTML = `
        <div style="display:flex;flex-wrap:wrap;gap:6px;padding-bottom:6px;border-bottom:1px solid var(--border)">
          <div style="flex:1;min-width:160px;font-weight:800;font-size:12.6px">${app.esc(selectedTopic.game_name || selectedTopic.title)}</div>
          <button class="btn-3d btn-sm btn-ghost" id="rtInspectLive" type="button">${ico("globe")}<span>${app.esc(app.t("rt_live_fetch"))}</span></button>
          <button class="btn-3d btn-sm btn-ghost" id="rtOpenTopic" type="button">${ico("external")}<span>${app.esc(app.t("rt_open_browser"))}</span></button>
          <button class="btn-3d btn-sm btn-primary" id="rtDlRelease" type="button">${ico("download")}<span>${app.esc(app.t("rt_dl_release"))}</span></button>
        </div>
        <div class="pill-bar">
          ${["ALL", "BASE", "UPDATE", "DLC", "MOD"].map((r) => `<button class="filter-pill ${roleFilter === r ? "active" : ""}" data-rtrole="${r}" type="button">${r === "ALL" ? app.esc(app.t("flt_all")) : r}</button>`).join("")}
        </div>
        <div style="display:flex;flex-direction:column;gap:4px">
          ${files.map((f, idx) => {
            if (roleFilter !== "ALL" && (f.kind || "OTHER") !== roleFilter) return "";
            const cls = f.kind === "BASE" ? "accent" : f.kind === "UPDATE" ? "info" : f.kind === "DLC" ? "warn" : f.kind === "MOD" ? "ok" : "";
            return `<label class="check-row" style="padding:5px 7px;border-radius:7px;background:var(--surface-2);border:1px solid var(--border)">
              <input class="storm-check" type="checkbox" data-rtf="${idx}" ${selectedFileIdxs.has(idx) ? "checked" : ""}/>
              <span class="badge ${cls}">${app.esc(f.kind || "FILE")}</span>
              <span style="flex:1;min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;font-size:11.6px">${app.esc(f.path)}</span>
              <span class="tabular" style="font-size:11px;color:var(--muted)">${fmtBytes(f.size)}</span>
            </label>`;
          }).join("")}
        </div>`;

      fb.querySelectorAll("[data-rtrole]").forEach((b) => {
        b.onclick = () => { roleFilter = b.dataset.rtrole; renderFiles(); };
      });
      fb.querySelectorAll("[data-rtf]").forEach((cb) => {
        cb.onchange = () => {
          const idx = Number(cb.dataset.rtf);
          if (cb.checked) selectedFileIdxs.add(idx); else selectedFileIdxs.delete(idx);
        };
      });
      fb.querySelector("#rtOpenTopic").onclick = () => app.ipc("open_external", { url: `${s.RuTrackerMirror || "https://rutracker.org"}/forum/viewtopic.php?t=${selectedTopic.topic_id}` });
      fb.querySelector("#rtInspectLive").onclick = async () => {
        const res = await app.ipc("rutracker_inspect_topic", { topicId: selectedTopic.topic_id });
        if (res.ok && res.data) {
          if (Array.isArray(res.data.cloudLinks) && res.data.cloudLinks.length) {
            inspectedCloud = res.data.cloudLinks;
            renderCloud();
          }
          app.toast(res.data.cfBlocked ? "warn" : "ok", res.data.cfBlocked ? app.t("rt_cf_check") : `${res.data.cloudLinks?.length || 0} links`);
        } else {
          app.toast("err", res.error || "Failed");
        }
      };
      fb.querySelector("#rtDlRelease").onclick = async () => {
        const only = selectedFileIdxs.size && selectedFileIdxs.size < files.length ? Array.from(selectedFileIdxs) : null;
        const r = await app.ipc("rutracker_download", {
          infoHash: selectedTopic.info_hash,
          torrentPath: selectedTopic.torrent_path || "",
          title: selectedTopic.title,
          onlyFiles: only,
          autoBuild: body.querySelector("#rtAutoBuild").checked,
          deleteSource: body.querySelector("#rtDelSrc").checked
        });
        if (r.ok) app.toast("ok", app.t("rt_dl_release"));
        else app.toast("err", r.error || "Download failed");
      };
    }

    function renderCloud() {
      const box = body.querySelector("#rtCloudLinks");
      if (!inspectedCloud.length) {
        box.innerHTML = `<div style="color:var(--muted);font-size:12px;padding:8px">${app.esc(app.t("rt_no_matches"))}</div>`;
        return;
      }
      box.innerHTML = inspectedCloud.map((cl, idx) => `
        <div style="display:flex;align-items:center;gap:6px;padding:7px 9px;border-radius:9px;border:1px solid var(--border);background:var(--surface-2)">
          <span class="badge info">${app.esc(cl.provider || "CLOUD")}</span>
          <span style="flex:1;min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;font-size:11.6px">${app.esc(cl.label || cl.url)}</span>
          <button class="btn-3d btn-sm btn-primary" data-rtcl="${idx}" type="button">${ico("download")}</button>
        </div>
      `).join("");
      box.querySelectorAll("[data-rtcl]").forEach((b) => {
        b.onclick = async () => {
          const cl = inspectedCloud[Number(b.dataset.rtcl)];
          const r = await app.ipc("rutracker_download", {
            cloudUrl: cl.url,
            title: cl.label || (selectedTopic && selectedTopic.game_name) || "cloud",
            autoBuild: body.querySelector("#rtAutoBuild").checked,
            deleteSource: body.querySelector("#rtDelSrc").checked
          });
          if (r.ok) app.toast("ok", app.t("st_downloading"));
          else app.toast("err", r.error || "Error");
        };
      });
    }

    async function doSearch(live) {
      const q = body.querySelector("#rtQuery").value.trim();
      const cat = body.querySelector("#rtCat").value;
      const r = await app.ipc(live ? "rutracker_live_search" : "rutracker_search", { query: q, category: cat });
      if (r.ok && r.data) {
        hits = r.data.hits || [];
        renderTopics();
        if (live && r.data.fallbackReason) app.toast("warn", r.data.fallbackReason);
      }
    }

    activePickerCallback = async (mode, paths) => {
      if (mode === "torrent" && paths[0]) {
        const r = await app.ipc("rutracker_import_torrent", { path: paths[0] });
        if (r.ok && r.data) {
          selectedTopic = {
            topic_id: "local_" + Date.now(),
            info_hash: r.data.infoHash || "",
            torrent_path: paths[0],
            title: r.data.name || paths[0],
            game_name: r.data.name || paths[0],
            size_bytes: r.data.totalSize || 0,
            seeds: 0,
            files: r.data.files || [],
            cloud_links: []
          };
          selectedFileIdxs = new Set(selectedTopic.files.map((_, i) => i));
          renderFiles();
        } else {
          app.toast("err", r.error || "Invalid torrent");
        }
      }
    };

    body.querySelectorAll("[data-rttab]").forEach((b) => {
      b.onclick = () => {
        activeTab = b.dataset.rttab;
        body.querySelectorAll("[data-rttab]").forEach((x) => x.classList.toggle("active", x === b));
        applyTabLayout();
      };
    });
    body.querySelector("#rtToggleAccess").onclick = () => {
      accessOpen = !accessOpen;
      body.querySelector("#rtAccessBox").classList.toggle("hidden", !accessOpen);
    };
    body.querySelector("#rtPickDl").onclick = () => app.ipc("pick_folder", { target: "rutracker_dl" });
    body.querySelector("#rtSaveAccess").onclick = async () => {
      const ns = Object.assign({}, app.state.settings, {
        RuTrackerMirror: body.querySelector("#rtMirror").value.trim(),
        RuTrackerProxy: body.querySelector("#rtProxy").value.trim(),
        RuTrackerCookie: body.querySelector("#rtCookie").value.trim(),
        RuTrackerDownloadFolder: body.querySelector("#rtDlDir").value.trim(),
        RuTrackerAutoBuildTask: body.querySelector("#rtAutoBuild").checked,
        RuTrackerDeleteSourceOnSuccess: body.querySelector("#rtDelSrc").checked,
      });
      await app.ipc("save_settings", ns);
      app.toast("ok", app.t("btn_saved"));
    };
    body.querySelector("#rtCfCheck").onclick = () => app.ipc("open_turnstile", { url: body.querySelector("#rtMirror").value.trim() || "https://rutracker.org" });
    body.querySelector("#rtImportTorrent").onclick = () => app.ipc("pick_files", { mode: "torrent" });
    body.querySelector("#rtBtnSearch").onclick = () => doSearch(false);
    body.querySelector("#rtBtnLive").onclick = () => doSearch(true);
    body.querySelector("#rtQuery").addEventListener("keydown", (e) => { if (e.key === "Enter") doSearch(false); });
    body.querySelector("#rtSort").onchange = (e) => { sortMode = e.target.value; renderTopics(); };
    body.querySelectorAll("[data-rtchip]").forEach((b) => {
      b.onclick = () => { body.querySelector("#rtQuery").value = b.dataset.rtchip; doSearch(false); };
    });
    body.querySelector("#rtSelAll").onclick = () => {
      if (!selectedTopic) return;
      selectedFileIdxs = new Set((selectedTopic.files || []).map((_, i) => i));
      renderFiles();
    };
    body.querySelector("#rtSelNone").onclick = () => { selectedFileIdxs.clear(); renderFiles(); };
    body.querySelector("#rtSelMods").onclick = () => {
      if (!selectedTopic) return;
      selectedFileIdxs = new Set();
      (selectedTopic.files || []).forEach((f, i) => { if (f.kind !== "BASE") selectedFileIdxs.add(i); });
      renderFiles();
    };
    body.querySelector("#rtResolveCloud").onclick = async () => {
      const u = body.querySelector("#rtManualCloud").value.trim();
      if (!u) return;
      const r = await app.ipc("resolve_cloud", { url: u });
      body.querySelector("#rtCloudResult").textContent = r.ok ? (r.data.directUrl || "") : (r.error || "");
    };
    body.querySelector("#rtDlCloud").onclick = async () => {
      const u = body.querySelector("#rtManualCloud").value.trim();
      if (!u) return;
      const r = await app.ipc("rutracker_download", {
        cloudUrl: u,
        title: (selectedTopic && selectedTopic.game_name) || "cloud",
        autoBuild: body.querySelector("#rtAutoBuild").checked,
        deleteSource: body.querySelector("#rtDelSrc").checked
      });
      if (r.ok) app.toast("ok", app.t("st_downloading"));
      else app.toast("err", r.error || "Error");
    };
    body.querySelector("#rtPauseAll").onclick = () => app.ipc("rutracker_queue_action", { action: "pause_all" });
    body.querySelector("#rtResumeAll").onclick = () => app.ipc("rutracker_queue_action", { action: "resume_all" });
    body.querySelector("#rtClearDone").onclick = () => app.ipc("rutracker_queue_action", { action: "clear_done" });

    renderCloud();
    doSearch(false);
  }

  // ==================== 2. VIRTUAL ROMFS AND EXEFS INSPECTOR ====================
  function openInspector(initialPath) {
    const app = window.STORM_APP;
    let treeData = null;
    let activeEntry = "";
    let activeInner = "";
    let destDir = "";

    const body = openModal(
      app.t("tool_inspector"),
      `<div style="display:flex;flex-direction:column;gap:10px;height:100%;min-height:0">
        <div class="field-row">
          <input class="storm-input" id="inspPath" value="${app.esc(initialPath || "")}" placeholder="${app.esc(app.t("insp_ph"))}"/>
          <button class="btn-3d btn-ghost" id="inspPick" type="button">${ico("folder")}<span>${app.esc(app.t("btn_browse"))}</span></button>
          <button class="btn-3d btn-primary" id="inspGo" type="button">${ico("inspector")}<span>${app.esc(app.t("insp_go"))}</span></button>
        </div>
        <div class="field-row">
          <input class="storm-input" id="inspFilter" placeholder="${app.esc(app.t("search_ph"))}"/>
          <select class="storm-select" id="inspSection" style="width:140px">
            <option value="ALL">${app.esc(app.t("flt_all"))}</option>
            <option value="RomFS">RomFS</option>
            <option value="ExeFS">ExeFS</option>
          </select>
          <span class="badge accent" id="inspMeta">NSP / XCI / NUP / 3DS</span>
        </div>
        <div class="insp-grid">
          <div class="insp-tree" id="inspTree"><div class="empty-state" style="padding:46px 18px">${ico("inspector")}<div>${app.esc(app.t("insp_ph"))}</div></div></div>
          <div class="insp-preview">
            <div style="display:flex;align-items:center;gap:6px">
              <strong style="font-size:12px;flex:1;overflow:hidden;text-overflow:ellipsis;white-space:nowrap" id="inspSelName">${app.esc(app.t("insp_preview"))}</strong>
              <button class="btn-3d btn-sm btn-emerald hidden" id="inspExtract" type="button">${ico("download")}<span>${app.esc(app.t("insp_extract"))}</span></button>
            </div>
            <div id="inspPreviewBox" style="flex:1;overflow:auto;display:flex;flex-direction:column;justify-content:center"><div class="empty-state">${ico("image")}<div>${app.esc(app.t("insp_preview"))}</div></div></div>
          </div>
        </div>
      </div>`,
      "modal-xl",
      null,
      "inspector"
    );

    activePickerCallback = (mode, paths) => {
      if (mode === "inspector" && paths[0]) {
        body.querySelector("#inspPath").value = paths[0];
        inspect();
      } else if (mode === "extract_dest" && paths[0]) {
        destDir = paths[0];
        doExtract();
      }
    };

    async function doExtract() {
      const fp = body.querySelector("#inspPath").value.trim();
      const r = await app.ipc("extract_virtual_file", { path: fp, entry: activeEntry, innerPath: activeInner, destDir });
      if (r.ok) app.toast("ok", r.data.saved || destDir);
      else app.toast("err", r.error || "Error");
    }

    function renderTree() {
      const wrap = body.querySelector("#inspTree");
      if (!treeData) return;
      const q = body.querySelector("#inspFilter").value.toLowerCase();
      const sec = body.querySelector("#inspSection").value;
      const rows = [];
      (treeData.entries || []).forEach((e) => {
        if ((!q || e.name.toLowerCase().includes(q)) && sec === "ALL") {
          rows.push(`<div class="insp-item ${activeEntry === e.name && !activeInner ? "active" : ""}" data-en="${app.esc(e.name)}" data-in="">
            <span class="mono" style="overflow:hidden;text-overflow:ellipsis;white-space:nowrap">${ico("chip")} ${app.esc(e.name)}</span>
            <span class="badge info">${app.esc(e.type || "ENTRY")} · ${fmtBytes(e.size)}</span>
          </div>`);
        }
        (e.files || []).forEach((f) => {
          if (sec !== "ALL" && f.section !== sec) return;
          if (q && !f.path.toLowerCase().includes(q)) return;
          rows.push(`<div class="insp-item ${activeEntry === e.name && activeInner === f.path ? "active" : ""}" style="padding-left:22px" data-en="${app.esc(e.name)}" data-in="${app.esc(f.path)}">
            <span class="mono" style="overflow:hidden;text-overflow:ellipsis;white-space:nowrap">${app.esc(f.path)}</span>
            <span class="tabular" style="font-size:10.5px;color:var(--muted)">${app.esc(f.section)} · ${fmtBytes(f.size)}</span>
          </div>`);
        });
      });
      wrap.innerHTML = rows.join("") || `<div style="color:var(--muted);padding:12px">${app.esc(app.t("rt_no_matches"))}</div>`;
      wrap.querySelectorAll(".insp-item").forEach((el) => {
        el.onclick = async () => {
          activeEntry = el.dataset.en;
          activeInner = el.dataset.in;
          renderTree();
          body.querySelector("#inspSelName").textContent = activeInner || activeEntry;
          body.querySelector("#inspExtract").classList.remove("hidden");
          const pbox = body.querySelector("#inspPreviewBox");
          pbox.innerHTML = `<div style="color:var(--muted);padding:10px">...</div>`;
          const r = await app.ipc("inspect_file_preview", {
            path: body.querySelector("#inspPath").value.trim(),
            entry: activeEntry,
            innerPath: activeInner
          });
          if (!r.ok) {
            pbox.innerHTML = `<div style="color:var(--rose)">${app.esc(r.error || "Error")}</div>`;
          } else if (r.data.kind === "image") {
            pbox.innerHTML = `<img src="${r.data.dataUrl}" alt="preview"/>`;
          } else {
            pbox.innerHTML = `<pre class="log-view" style="flex:1">${app.esc(r.data.text || "")}</pre>`;
          }
        };
      });
    }

    async function inspect() {
      const fp = body.querySelector("#inspPath").value.trim();
      if (!fp) return;
      const r = await app.ipc("inspect_romfs", { path: fp });
      if (!r.ok) { app.toast("err", r.error || "Error"); return; }
      treeData = r.data;
      body.querySelector("#inspMeta").textContent = `${treeData.container || ""} · ${(treeData.entries || []).length}`;
      renderTree();
    }

    body.querySelector("#inspPick").onclick = () => app.ipc("pick_files", { mode: "inspector" });
    body.querySelector("#inspGo").onclick = inspect;
    body.querySelector("#inspFilter").oninput = renderTree;
    body.querySelector("#inspSection").onchange = renderTree;
    body.querySelector("#inspExtract").onclick = () => app.ipc("pick_folder", { target: "extract_dest" });
    if (initialPath) inspect();
  }

  // ==================== 3. NACP / SMDH AND VISUAL ICON BADGE STUDIO ====================
  function openControlStudio(initialPath, initialEn, initialRu, initialPub) {
    const app = window.STORM_APP;
    const body = openModal(
      app.t("tool_studio"),
      `<div class="params-grid">
        <div class="field-block span-2">
          <label class="field-label">${app.esc(app.t("cs_in"))}</label>
          <div class="field-row"><input class="storm-input" id="csIn" value="${app.esc(initialPath || "")}"/><button class="btn-3d btn-sm btn-ghost" id="csPickIn" type="button">${app.esc(app.t("btn_browse"))}</button></div>
        </div>
        <div class="field-block span-2">
          <label class="field-label">${app.esc(app.t("cs_out"))}</label>
          <input class="storm-input" id="csOut" value="${app.esc(initialPath || "")}"/>
        </div>
        <div class="field-block">
          <label class="field-label">${app.esc(app.t("lbl_title_en"))}</label>
          <input class="storm-input" id="csEn" value="${app.esc(initialEn || "")}"/>
        </div>
        <div class="field-block">
          <label class="field-label">${app.esc(app.t("lbl_title_ru"))}</label>
          <input class="storm-input" id="csRu" value="${app.esc(initialRu || "")}"/>
        </div>
        <div class="field-block span-2">
          <label class="field-label">${app.esc(app.t("lbl_publisher"))}</label>
          <input class="storm-input" id="csPub" value="${app.esc(initialPub || "")}"/>
        </div>
        <div class="field-block">
          <label class="field-label">${app.esc(app.t("cs_icon"))}</label>
          <div class="field-row"><input class="storm-input" id="csIcon"/><button class="btn-3d btn-sm btn-ghost" id="csPickIcon" type="button">${ico("image")}</button></div>
        </div>
        <div class="field-block">
          <label class="field-label">${app.esc(app.t("cs_audio"))}</label>
          <div class="field-row"><input class="storm-input" id="csAudio"/><button class="btn-3d btn-sm btn-ghost" id="csPickAudio" type="button">${ico("audio")}</button></div>
        </div>
        <div class="field-block">
          <label class="field-label">${app.esc(app.t("cs_badge"))}</label>
          <input class="storm-input" id="csBadge" placeholder="RUS / 60 FPS / MOD"/>
          <div class="pill-bar" style="margin-top:4px">
            ${["RUS", "60 FPS", "MOD", "ALL DLC", "ENG"].map((b) => `<button class="filter-pill" data-csb="${b}" type="button">${b}</button>`).join("")}
          </div>
        </div>
        <div class="field-block">
          <label class="field-label">${app.esc(app.t("cs_badge_pos"))}</label>
          <select class="storm-select" id="csBadgePos">
            <option value="bottom">${app.esc(app.t("pos_bottom"))}</option>
            <option value="tr">${app.esc(app.t("pos_tr"))}</option>
            <option value="tl">${app.esc(app.t("pos_tl"))}</option>
            <option value="br">${app.esc(app.t("pos_br"))}</option>
            <option value="bl">${app.esc(app.t("pos_bl"))}</option>
          </select>
        </div>
      </div>`,
      "modal-lg",
      `<button class="btn-3d btn-primary" id="csApply" type="button">${ico("check")}<span>${app.esc(app.t("cs_apply"))}</span></button>
       <button class="btn-3d btn-ghost" id="csClose" type="button">${app.esc(app.t("btn_close"))}</button>`,
      "studio"
    );

    activePickerCallback = (mode, paths) => {
      if (mode === "control_in" && paths[0]) { body.querySelector("#csIn").value = paths[0]; body.querySelector("#csOut").value = paths[0]; }
      if (mode === "icon" && paths[0]) body.querySelector("#csIcon").value = paths[0];
      if (mode === "audio" && paths[0]) body.querySelector("#csAudio").value = paths[0];
    };
    body.querySelector("#csPickIn").onclick = () => app.ipc("pick_files", { mode: "control_in" });
    body.querySelector("#csPickIcon").onclick = () => app.ipc("pick_files", { mode: "icon" });
    body.querySelector("#csPickAudio").onclick = () => app.ipc("pick_files", { mode: "audio" });
    body.querySelectorAll("[data-csb]").forEach((b) => { b.onclick = () => { body.querySelector("#csBadge").value = b.dataset.csb; }; });
    document.getElementById("csClose").onclick = closeModal;
    document.getElementById("csApply").onclick = async () => {
      const r = await app.ipc("patch_control_inplace", {
        inputPath: body.querySelector("#csIn").value.trim(),
        outputPath: body.querySelector("#csOut").value.trim(),
        titleEn: body.querySelector("#csEn").value.trim(),
        titleRu: body.querySelector("#csRu").value.trim(),
        publisher: body.querySelector("#csPub").value.trim(),
        iconPath: body.querySelector("#csIcon").value.trim(),
        badgeText: body.querySelector("#csBadge").value.trim(),
        badgePos: body.querySelector("#csBadgePos").value,
        bannerAudioPath: body.querySelector("#csAudio").value.trim(),
      });
      if (r.ok) { app.toast("ok", app.t("cs_ok")); closeModal(); }
      else app.toast("err", r.error || "Patch failed");
    };
  }

  // ==================== 4. DIRECT CONSOLE SENDER (HTTP / QR / FTP + LAN SCAN) ====================
  function openSender(initialPaths) {
    const app = window.STORM_APP;
    const body = openModal(
      app.t("tool_sender"),
      `<div style="display:grid;grid-template-columns:1.1fr 0.9fr;gap:12px">
        <div style="display:flex;flex-direction:column;gap:8px">
          <div class="field-block">
            <label class="field-label">${app.esc(app.t("mc_inputs"))}</label>
            <textarea class="storm-textarea mono" id="sndPaths" rows="5">${app.esc((initialPaths || []).join("\n"))}</textarea>
          </div>
          <div class="field-row">
            <button class="btn-3d btn-sm btn-ghost" id="sndPick" type="button">${ico("add_file")}<span>${app.esc(app.t("btn_add_files"))}</span></button>
            <input class="storm-input tabular" id="sndPort" value="8765" style="max-width:95px"/>
            <button class="btn-3d btn-sm btn-primary" id="sndStart" type="button">${ico("qr")}<span>${app.esc(app.t("snd_start"))}</span></button>
            <button class="btn-3d btn-sm btn-danger" id="sndStop" type="button">${ico("stop")}<span>${app.esc(app.t("snd_stop"))}</span></button>
          </div>
          <div class="setting-section">
            <div style="display:flex;align-items:center;justify-content:space-between">
              <h4>${ico("sender")}<span>${app.esc(app.t("snd_ftp"))}</span></h4>
              <button class="btn-3d btn-sm btn-ghost" id="sndScanLan" type="button">${ico("search")}<span>${app.esc(app.t("snd_scan"))}</span></button>
            </div>
            <div id="sndLanList" style="display:flex;flex-wrap:wrap;gap:6px"></div>
            <div class="field-row">
              <input class="storm-input" id="ftpHost" placeholder="192.168.1.50"/>
              <input class="storm-input tabular" id="ftpPort" value="5000" style="max-width:85px"/>
            </div>
            <div class="field-row">
              <input class="storm-input" id="ftpRemote" value="/sdmc/switch/install/"/>
              <button class="btn-3d btn-sm btn-emerald" id="ftpSend" type="button">${ico("upload")}<span>${app.esc(app.t("snd_upload"))}</span></button>
            </div>
          </div>
        </div>
        <div class="setting-section" style="align-items:center;justify-content:center;text-align:center">
          <div id="sndQr" style="background:#fff;padding:10px;border-radius:12px;min-width:200px;min-height:200px;display:flex;align-items:center;justify-content:center"></div>
          <div class="mono selectable" id="sndUrl" style="font-size:11.5px;color:var(--cyan);word-break:break-all"></div>
        </div>
      </div>`,
      "modal-lg",
      `<button class="btn-3d btn-ghost" id="sndClose" type="button">${app.esc(app.t("btn_close"))}</button>`,
      "sender"
    );

    activePickerCallback = (mode, paths) => {
      if (mode === "sender") {
        const cur = body.querySelector("#sndPaths").value.trim();
        body.querySelector("#sndPaths").value = (cur ? cur + "\n" : "") + paths.join("\n");
      }
    };
    body.querySelector("#sndPick").onclick = () => app.ipc("pick_files", { mode: "sender" });
    body.querySelector("#sndStart").onclick = async () => {
      const paths = body.querySelector("#sndPaths").value.split(/\r?\n/).map((x) => x.trim()).filter(Boolean);
      const r = await app.ipc("start_console_sender", { paths, port: Number(body.querySelector("#sndPort").value || 8765) });
      if (r.ok && r.data) {
        body.querySelector("#sndQr").innerHTML = r.data.qrSvg || "";
        body.querySelector("#sndUrl").textContent = (r.data.files && r.data.files[0] && r.data.files[0].url) || `http://${r.data.ip}:${r.data.port}/`;
      } else {
        app.toast("err", r.error || "Error");
      }
    };
    body.querySelector("#sndStop").onclick = async () => {
      await app.ipc("stop_console_sender");
      body.querySelector("#sndQr").innerHTML = "";
      body.querySelector("#sndUrl").textContent = "";
    };
    body.querySelector("#sndScanLan").onclick = async () => {
      const r = await app.ipc("scan_lan_consoles");
      const wrap = body.querySelector("#sndLanList");
      const list = (r.ok && r.data) || [];
      wrap.innerHTML = list.map((c) => `<button class="filter-pill" data-lan="${app.esc(c.ip)}" data-lport="${c.port}" type="button">${app.esc(c.ip)}:${c.port}</button>`).join("") || `<span style="color:var(--muted);font-size:11.5px">${app.esc(app.t("rt_no_matches"))}</span>`;
      wrap.querySelectorAll("[data-lan]").forEach((b) => {
        b.onclick = () => {
          body.querySelector("#ftpHost").value = b.dataset.lan;
          body.querySelector("#ftpPort").value = b.dataset.lport;
        };
      });
    };
    body.querySelector("#ftpSend").onclick = async () => {
      const paths = body.querySelector("#sndPaths").value.split(/\r?\n/).map((x) => x.trim()).filter(Boolean);
      if (!paths.length) return;
      const r = await app.ipc("ftp_upload", {
        host: body.querySelector("#ftpHost").value.trim(),
        port: Number(body.querySelector("#ftpPort").value || 5000),
        remotePath: body.querySelector("#ftpRemote").value.trim(),
        localPath: paths[0]
      });
      if (r.ok) app.toast("ok", app.t("st_completed"));
      else app.toast("err", r.error || "FTP error");
    };
    document.getElementById("sndClose").onclick = closeModal;
  }

  // ==================== 5. LIBRARY AUDITOR ====================
  async function openAuditor() {
    const app = window.STORM_APP;
    const body = openModal(
      app.t("tool_auditor"),
      `<div id="audBody" style="display:flex;flex-direction:column;gap:10px;min-height:240px">
        <div style="color:var(--muted);padding:20px;text-align:center">${app.esc(app.t("aud_scanning"))}</div>
      </div>`,
      "modal-xl",
      `<button class="btn-3d btn-primary" id="audEnqueue" type="button">${ico("play")}<span>${app.esc(app.t("aud_enqueue"))}</span></button>
       <button class="btn-3d btn-ghost" id="audExport" type="button">${ico("download")}<span>${app.esc(app.t("aud_export"))}</span></button>
       <button class="btn-3d btn-ghost" id="audClose" type="button">${app.esc(app.t("btn_close"))}</button>`,
      "auditor"
    );
    document.getElementById("audClose").onclick = closeModal;
    const r = await app.ipc("audit_library");
    const findings = (r.ok && r.data) || [];
    const totalSave = findings.reduce((s, f) => s + (f.est_savings || 0), 0);
    const wrap = body.querySelector("#audBody");
    const catMap = {
      Encrypted3ds: "aud_enc_3ds",
      UntrimmedCartridge: "aud_untrimmed",
      UncompressedContainer: "aud_uncomp",
      SupersededUpdate: "aud_old_upd",
      UnmergedSet: "aud_unmerged",
    };
    wrap.innerHTML = `
      <div class="stats-grid">
        <div class="stat-card"><div class="stat-icon">${ico("auditor")}</div><div><div class="stat-val">${findings.length}</div><div class="stat-lbl">${app.esc(app.t("aud_cat"))}</div></div></div>
        <div class="stat-card"><div class="stat-icon">${ico("bolt")}</div><div><div class="stat-val">${fmtBytes(totalSave)}</div><div class="stat-lbl">${app.esc(app.t("aud_save"))}</div></div></div>
      </div>
      <div class="storm-table-wrap">
        <table class="storm-table">
          <thead><tr><th></th><th>${app.esc(app.t("aud_cat"))}</th><th>${app.esc(app.t("col_task"))}</th><th>${app.esc(app.t("aud_detail"))}</th><th>${app.esc(app.t("aud_save"))}</th></tr></thead>
          <tbody>
            ${findings.length ? findings.map((f) => `
              <tr>
                <td class="center"><input class="storm-check aud-cb" type="checkbox" data-ap="${app.esc(f.path)}" checked/></td>
                <td><span class="badge warn">${app.esc(catMap[f.category] ? app.t(catMap[f.category]) : f.category)}</span></td>
                <td class="mono" style="max-width:340px;overflow:hidden;text-overflow:ellipsis">${app.esc(f.path)}</td>
                <td>${app.esc(f.detail)}</td>
                <td class="num">${fmtBytes(f.est_savings)}</td>
              </tr>
            `).join("") : `<tr><td colspan="5" class="center" style="padding:24px;color:var(--muted)">${app.esc(app.t("aud_none"))}</td></tr>`}
          </tbody>
        </table>
      </div>`;
    document.getElementById("audEnqueue").onclick = async () => {
      const paths = Array.from(wrap.querySelectorAll(".aud-cb:checked")).map((c) => c.dataset.ap);
      if (!paths.length) return;
      const rr = await app.ipc("enqueue_audit_fixes", { paths });
      if (rr.ok) { app.toast("ok", `${rr.data.added || paths.length}`); closeModal(); }
    };
    document.getElementById("audExport").onclick = async () => {
      const rr = await app.ipc("export_audit_report");
      if (rr.ok) app.toast("ok", rr.data.path || "OK");
    };
  }

  // ==================== 6. MULTI-CARTRIDGE XCI ====================
  function openMultiCart() {
    const app = window.STORM_APP;
    const body = openModal(
      app.t("tool_multicart"),
      `<div style="display:flex;flex-direction:column;gap:10px">
        <div class="field-block"><label class="field-label">${app.esc(app.t("mc_inputs"))}</label><textarea class="storm-textarea mono" id="mcPaths" rows="6"></textarea></div>
        <div class="field-row"><button class="btn-3d btn-sm btn-ghost" id="mcPick" type="button">${ico("add_file")}<span>${app.esc(app.t("btn_add_files"))}</span></button></div>
        <div class="field-block"><label class="field-label">${app.esc(app.t("lbl_output"))}</label><input class="storm-input" id="mcOut" placeholder="Q:\\MultiCart.xci"/></div>
      </div>`,
      "",
      `<button class="btn-3d btn-primary" id="mcBuild" type="button">${ico("multicart")}<span>${app.esc(app.t("mc_build"))}</span></button>
       <button class="btn-3d btn-ghost" id="mcClose" type="button">${app.esc(app.t("btn_close"))}</button>`,
      "multicart"
    );
    activePickerCallback = (mode, paths) => {
      if (mode === "multicart") {
        const cur = body.querySelector("#mcPaths").value.trim();
        body.querySelector("#mcPaths").value = (cur ? cur + "\n" : "") + paths.join("\n");
      }
    };
    body.querySelector("#mcPick").onclick = () => app.ipc("pick_files", { mode: "multicart" });
    document.getElementById("mcClose").onclick = closeModal;
    document.getElementById("mcBuild").onclick = async () => {
      const paths = body.querySelector("#mcPaths").value.split(/\r?\n/).map((x) => x.trim()).filter(Boolean);
      const outputPath = body.querySelector("#mcOut").value.trim();
      const r = await app.ipc("build_multicart", { paths, outputPath });
      if (r.ok) { app.toast("ok", `${r.data.entries} entries`); closeModal(); }
      else app.toast("err", r.error || "Error");
    };
  }

  // ==================== 7. ERROR CODES (LOCALIZED) ====================
  async function openErrorCodes(initialQ) {
    const app = window.STORM_APP;
    const body = openModal(
      app.t("tool_errors"),
      `<div style="display:flex;flex-direction:column;gap:10px;height:100%;min-height:0">
        <div class="field-row"><input class="storm-input grow" id="ecQuery" value="${app.esc(initialQ || "")}" placeholder="2002-0001"/></div>
        <div id="ecList" style="flex:1;overflow-y:auto;display:flex;flex-direction:column;gap:7px"></div>
      </div>`,
      "modal-lg",
      `<button class="btn-3d btn-ghost" id="ecClose" type="button">${app.esc(app.t("btn_close"))}</button>`,
      "errors"
    );
    document.getElementById("ecClose").onclick = closeModal;
    async function load() {
      const r = await app.ipc("error_codes", { query: body.querySelector("#ecQuery").value.trim() });
      const items = (r.ok && r.data) || [];
      body.querySelector("#ecList").innerHTML = items.map((e) => {
        const cause = e.causeKey ? app.t(e.causeKey) : e.cause;
        const fix = e.fixKey ? app.t(e.fixKey) : e.fix;
        return `<div class="setting-section">
          <div style="display:flex;align-items:center;gap:8px">
            <span class="badge warn mono">${app.esc(e.code)}</span>
            <span class="badge info">${app.esc(e.group || "")}</span>
            <div class="grow"></div>
            <button class="storm-sq-btn storm-sq-xs" data-eccopy="${app.esc(e.code + " - " + cause + " | " + fix)}" title="${app.esc(app.t("btn_copy"))}">${ico("copy")}</button>
          </div>
          <div style="font-size:12.4px"><strong>${app.esc(app.t("ec_cause"))}:</strong> ${app.esc(cause)}</div>
          <div style="font-size:12.2px;color:var(--muted)"><strong>${app.esc(app.t("ec_fix"))}:</strong> ${app.esc(fix)}</div>
        </div>`;
      }).join("");
      body.querySelectorAll("[data-eccopy]").forEach((b) => {
        b.onclick = () => { app.ipc("copy_text", { text: b.dataset.eccopy }); app.toast("ok", app.t("btn_copied")); };
      });
    }
    body.querySelector("#ecQuery").oninput = load;
    load();
  }

  // ==================== 8. NRO FORWARDER BUILDER ====================
  function openNroForwarder() {
    const app = window.STORM_APP;
    const body = openModal(
      app.t("tool_nro"),
      `<div class="params-grid">
        <div class="field-block span-2"><label class="field-label">NRO</label><div class="field-row"><input class="storm-input" id="nroIn" placeholder="/switch/retroarch/retroarch_switch.nro"/><button class="btn-3d btn-sm btn-ghost" id="nroPick" type="button">${app.esc(app.t("btn_browse"))}</button></div></div>
        <div class="field-block"><label class="field-label">${app.esc(app.t("lbl_title_en"))}</label><input class="storm-input" id="nroEn"/></div>
        <div class="field-block"><label class="field-label">${app.esc(app.t("lbl_title_ru"))}</label><input class="storm-input" id="nroRu"/></div>
        <div class="field-block span-2"><label class="field-label">${app.esc(app.t("lbl_publisher"))}</label><input class="storm-input" id="nroPub" value="STORM TEAM"/></div>
      </div>`,
      "",
      `<button class="btn-3d btn-primary" id="nroCreate" type="button">${ico("homebrew")}<span>${app.esc(app.t("btn_apply"))}</span></button>
       <button class="btn-3d btn-ghost" id="nroClose" type="button">${app.esc(app.t("btn_close"))}</button>`,
      "homebrew"
    );
    activePickerCallback = (mode, paths) => { if (paths[0]) body.querySelector("#nroIn").value = paths[0]; };
    body.querySelector("#nroPick").onclick = () => app.ipc("pick_files", { mode: "mod" });
    document.getElementById("nroClose").onclick = closeModal;
    document.getElementById("nroCreate").onclick = async () => {
      const p = body.querySelector("#nroIn").value.trim();
      if (!p) return;
      await app.ipc("add_tasks", { paths: [p], operation: "homebrew", targetFormat: "nsp", platform: "switch" });
      app.toast("ok", app.t("st_pending"));
      closeModal();
    };
  }

  window.StormUI = {
    openSelectMenu, closeSelectMenu, syncSelects, syncRange, syncRanges,
    openCtxMenu, closeCtxMenu, openModal, closeModal,
    confirm: styledConfirm, prompt: styledPrompt,
    playChime, fmtBytes, fmtSpeed
  };
  window.StormModals = {
    openRuTracker, openInspector, openControlStudio, openSender, openAuditor,
    openMultiCart, openErrorCodes, openNroForwarder,
    handlePicked, updateTransfers, closeModal
  };
})();

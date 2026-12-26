/* STORM SWITCH BOX 10.3.0 - Styled Modals, Custom Select Portal, 3-Pane RuTracker (Slots/Files/Login/Limits), Studio, Inspector, Sender, Auditor */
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
      if (sel.classList.contains("tb-sel-plat")) wrap.classList.add("tb-sel-plat");
      if (sel.classList.contains("tb-sel-fmt")) wrap.classList.add("tb-sel-fmt");
      wrap.style.maxWidth = "100%";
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
    const seedingOnly = dock.dataset.seedingOnly === "1";
    const list = seedingOnly ? liveTransfers.filter((t) => t.seeding || t.stage === "seeding") : liveTransfers;
    if (!list.length) {
      dock.innerHTML = `<div style="color:var(--muted);font-size:12px;text-align:center;padding:8px">${app.esc(app.t("rt_queue"))}: 0</div>`;
      return;
    }
    const statusMap = {
      queued: "st_pending", metadata: "st_metadata", downloading: "st_downloading",
      seeding: "st_seeding", paused: "st_paused", completed: "st_completed", failed: "st_failed"
    };
    dock.innerHTML = list.map((tr) => `
      <div class="rt-tr-row">
        <div style="flex:1;min-width:0">
          <div style="font-size:12px;font-weight:700;overflow:hidden;text-overflow:ellipsis;white-space:nowrap">${app.esc(tr.title)}</div>
          <div class="prog-track" style="margin-top:3px"><div class="prog-fill ${tr.stage === "failed" ? "err" : tr.stage === "completed" || tr.stage === "seeding" ? "ok" : "info"}" style="width:${Number(tr.progress || 0).toFixed(1)}%"></div></div>
        </div>
        <span class="badge ${tr.stage === "failed" ? "err" : tr.stage === "seeding" || tr.stage === "completed" ? "ok" : "info"}">${app.esc(app.t(statusMap[tr.stage] || "st_running"))}</span>
        <span class="tabular" style="font-size:11px;color:var(--muted);min-width:60px;text-align:right">${Number(tr.progress || 0).toFixed(1)}%</span>
        <span class="tabular" style="font-size:11px;color:var(--muted);min-width:118px;text-align:right">↓ ${fmtSpeed(tr.down_bps)} ↑ ${fmtSpeed(tr.up_bps)}</span>
        <span class="tabular" style="font-size:11px;color:var(--muted);min-width:56px;text-align:right">${app.esc(app.t("rt_ratio"))}: ${Number(tr.ratio || 0).toFixed(2)}</span>
        <button class="storm-sq-btn storm-sq-xs" data-tract="open_folder" data-trid="${app.esc(tr.id)}" title="${app.esc(app.t("btn_open_folder"))}">${ico("folder")}</button>
        <button class="storm-sq-btn storm-sq-xs" data-tract="reannounce" data-trid="${app.esc(tr.id)}" title="${app.esc(app.t("rt_reannounce"))}">${ico("refresh")}</button>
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
    let gameSlots = [];
    let fileSlotMap = {};
    let localFilesAdded = [];
    let posterUrl = "";
    let loadingFiles = false;
    let accessOpen = false;
    let sortMode = "seeds";
    let roleFilter = "ALL";
    let topicFilterText = "";
    let fileFilterText = "";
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
            <button class="filter-pill" data-rttab="seeding" type="button">${app.esc(app.t("rt_seeding_tab"))}</button>
          </div>
          <div class="grow"></div>
          <button class="btn-3d btn-sm btn-ghost" id="rtToggleAccess" type="button">${ico("key")}<span>${app.esc(app.t("rt_access_doh"))}</span></button>
          <button class="btn-3d btn-sm btn-amber" id="rtCfCheck" type="button">${ico("globe")}<span>${app.esc(app.t("rt_cf_check"))}</span></button>
          <button class="btn-3d btn-sm btn-ghost" id="rtImportTorrent" type="button">${ico("add_file")}<span>${app.esc(app.t("rt_import_torrent"))}</span></button>
        </div>

        <div class="rt-access-box hidden" id="rtAccessBox">
          <div class="field-block"><label class="field-label">${app.esc(app.t("rt_username"))}</label><input class="storm-input" id="rtUser" value="${app.esc(s.RuTrackerUsername || "")}"/></div>
          <div class="field-block"><label class="field-label">${app.esc(app.t("rt_password"))}</label><input class="storm-input" type="password" id="rtPass" placeholder="***"/></div>
          <div style="display:flex;align-items:end"><button class="btn-3d btn-sm btn-emerald" id="rtDoLogin" type="button">${ico("key")}<span>${app.esc(app.t("rt_login_btn"))}</span></button></div>
          <div class="field-block"><label class="field-label">${app.esc(app.t("rt_mirror"))}</label><input class="storm-input" id="rtMirror" value="${app.esc(s.RuTrackerMirror || "https://rutracker.org")}"/></div>
          <div class="field-block"><label class="field-label">${app.esc(app.t("rt_proxy"))}</label><input class="storm-input" id="rtProxy" value="${app.esc(s.RuTrackerProxy || "")}"/></div>
          <div class="field-block"><label class="field-label">${app.esc(app.t("rt_cookie"))}</label><input class="storm-input" type="password" id="rtCookie" value="${app.esc(s.RuTrackerCookie || "")}"/></div>
          <div class="field-block"><label class="field-label">${app.esc(app.t("rt_cf_token"))}</label><input class="storm-input" type="password" id="rtCfCookie" value="${app.esc(s.RuTrackerCfClearance || "")}"/></div>
          <div class="field-block"><label class="field-label">${app.esc(app.t("rt_dl_folder"))}</label><div class="field-row"><input class="storm-input" id="rtDlDir" value="${app.esc(s.RuTrackerDownloadFolder || "")}"/><button class="btn-3d btn-sm btn-ghost" id="rtPickDl" type="button">...</button></div></div>
          <div class="field-block"><label class="field-label">${app.esc(app.t("rt_max_dl"))}</label><input class="storm-input tabular" type="number" min="0" id="rtMaxDl" value="${s.RuTrackerMaxDownloadMbps || 0}"/></div>
          <div class="field-block"><label class="field-label">${app.esc(app.t("rt_max_ul"))}</label><input class="storm-input tabular" type="number" min="0" id="rtMaxUl" value="${s.RuTrackerMaxUploadMbps || 0}"/></div>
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
              <select class="storm-select compact" id="rtSort" style="width:98px">
                <option value="seeds">${app.esc(app.t("rt_seeds"))}</option>
                <option value="size">${app.esc(app.t("rt_size"))}</option>
              </select>
            </div>
            <div style="padding:6px 8px 0"><input class="storm-input" id="rtTopicsFilter" placeholder="${app.esc(app.t("rt_filter_files"))}" style="width:100%;height:28px;font-size:11.5px"/></div>
            <div class="rt-pane-body" id="rtTopicsList"></div>
          </div>

          <div class="rt-pane" id="rtPaneFiles">
            <div class="rt-pane-head">
              <span>${ico("multi")} ${app.esc(app.t("rt_files_hdr"))}</span>
              <div style="display:flex;gap:4px;flex-wrap:wrap">
                <button class="btn-3d btn-sm btn-ghost" id="rtAddSlot" type="button">+ ${app.esc(app.t("rt_add_slot"))}</button>
                <button class="btn-3d btn-sm btn-ghost" id="rtAddPc" type="button">${app.esc(app.t("rt_add_pc"))}</button>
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
              <div id="rtPosterWrap" class="rt-poster-box hidden"></div>
              <div id="rtCloudLinks" style="display:flex;flex-direction:column;gap:6px"></div>
              <div class="setting-section" style="margin-top:auto">
                <div class="field-block">
                  <label class="field-label">${app.esc(app.t("rt_manual_cloud"))}</label>
                  <input class="storm-input" id="rtManualCloud" placeholder="https://disk.yandex.ru/..."/>
                </div>
                <div style="display:flex;gap:6px;flex-wrap:wrap">
                  <button class="btn-3d btn-sm btn-ghost" id="rtResolveCloud" type="button">${app.esc(app.t("rt_resolve"))}</button>
                  <button class="btn-3d btn-sm btn-primary" id="rtDlCloud" type="button">${app.esc(app.t("rt_dl_mods_bind"))}</button>
                </div>
                <label class="check-row"><input class="storm-check" type="checkbox" id="rtAutoBuild" ${s.RuTrackerAutoBuildTask ? "checked" : ""}/><span>${app.esc(app.t("rt_auto_build"))}</span></label>
                <label class="check-row"><input class="storm-check" type="checkbox" id="rtDelSrc" ${s.RuTrackerDeleteSourceOnSuccess !== false ? "checked" : ""}/><span>${app.esc(app.t("lbl_del_src"))}</span></label>
                <div id="rtCloudResult" class="mono selectable" style="font-size:11px;color:var(--cyan);word-break:break-all"></div>
              </div>
            </div>
          </div>
        </div>

        <div id="rtQueueWrap" style="display:flex;flex-direction:column;gap:6px;flex-shrink:0">
          <div style="display:flex;align-items:center;flex-wrap:wrap;gap:6px">
            <strong style="font-size:12px;white-space:nowrap">${ico("download")} ${app.esc(app.t("rt_queue"))}</strong>
            <div class="grow"></div>
            <button class="btn-3d btn-sm btn-ghost" id="rtPauseAll" type="button">${ico("pause")}<span>${app.esc(app.t("btn_pause_all"))}</span></button>
            <button class="btn-3d btn-sm btn-ghost" id="rtResumeAll" type="button">${ico("play")}<span>${app.esc(app.t("btn_resume_all"))}</span></button>
            <button class="btn-3d btn-sm btn-ghost" id="rtClearDone" type="button">${ico("trash")}<span>${app.esc(app.t("rt_clear_done"))}</span></button>
          </div>
          <div class="rt-dock" id="rtTransfersDock"></div>
        </div>
      </div>`,
      "modal-xl",
      `<button class="btn-3d btn-ghost" id="rtFootOpen" type="button">${ico("external")}<span>${app.esc(app.t("rt_open_browser"))}</span></button>
       <button class="btn-3d btn-amber" id="rtFootMods" type="button">${ico("download")}<span>${app.esc(app.t("rt_dl_mods_bind"))}</span></button>
       <button class="btn-3d btn-primary" id="rtFootBuild" type="button">${ico("multi")}<span>${app.esc(app.t("rt_dl_build_tasks"))}</span></button>
       <button class="btn-3d btn-ghost" id="rtFootClose" type="button">${app.esc(app.t("btn_close"))}</button>`,
      "rutracker"
    );

    const dock = body.querySelector("#rtTransfersDock");
    renderTransfersDock(dock);

    function applyTabLayout() {
      const pT = body.querySelector("#rtPaneTopics");
      const pF = body.querySelector("#rtPaneFiles");
      const pC = body.querySelector("#rtPaneCloud");
      const bento = body.querySelector("#rtBento");
      const qWrap = body.querySelector("#rtQueueWrap");
      const isQ = activeTab === "downloads" || activeTab === "seeding";
      bento.classList.toggle("hidden", isQ);
      pT.classList.toggle("hidden", activeTab === "cloud");
      pF.classList.toggle("hidden", activeTab === "cloud");
      pC.classList.toggle("hidden", activeTab === "files");
      qWrap.style.flex = isQ ? "1" : "0 0 auto";
      dock.dataset.seedingOnly = activeTab === "seeding" ? "1" : "0";
      dock.style.maxHeight = isQ ? "460px" : "120px";
      bento.style.gridTemplateColumns = "";
      bento.classList.toggle("rt-bento-files", activeTab === "files");
      bento.classList.toggle("rt-bento-cloud", activeTab === "cloud");
      renderTransfersDock(dock);
    }

    function renderTopics() {
      const list = body.querySelector("#rtTopicsList");
      const fLow = topicFilterText.toLowerCase();
      const sorted = hits
        .filter((t) => !fLow || (t.title + " " + t.game_name + " " + t.title_id).toLowerCase().includes(fLow))
        .slice()
        .sort((a, b) => sortMode === "size" ? (b.size_bytes - a.size_bytes) : (b.seeds - a.seeds));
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
        btn.onclick = async () => {
          selectedTopic = sorted[Number(btn.dataset.rti)];
          selectedFileIdxs = new Set((selectedTopic.files || []).map((_, idx) => idx));
          inspectedCloud = selectedTopic.cloud_links || [];
          gameSlots = [{
            slotIndex: 1,
            title: selectedTopic.game_name || selectedTopic.title || "Game #1",
            titleId: selectedTopic.title_id || "",
            version: selectedTopic.display_version || "",
            format: "NSZ",
            fileIndices: Array.from(selectedFileIdxs),
            enabled: true
          }];
          fileSlotMap = {};
          posterUrl = "";
          loadingFiles = true;
          renderTopics();
          renderFiles();
          renderCloud();
          const res = await app.ipc("rutracker_inspect_files", {
            topicId: selectedTopic.topic_id,
            infoHash: selectedTopic.info_hash || "",
            title: selectedTopic.title || ""
          });
          loadingFiles = false;
          if (res.ok && res.data) {
            if (Array.isArray(res.data.files) && res.data.files.length) {
              selectedTopic.files = res.data.files;
              selectedFileIdxs = new Set(res.data.files.map((_, idx) => idx));
            }
            if (res.data.torrentPath) selectedTopic.torrent_path = res.data.torrentPath;
            if (res.data.displayVersion) selectedTopic.display_version = res.data.displayVersion;
            if (Array.isArray(res.data.cloudLinks)) inspectedCloud = res.data.cloudLinks;
            if (Array.isArray(res.data.slots) && res.data.slots.length) {
              gameSlots = res.data.slots;
              gameSlots.forEach((sl, sIdx) => {
                (sl.fileIndices || []).forEach((fi) => { fileSlotMap[fi] = sIdx; });
              });
            }
            if (res.data.posterUrl) posterUrl = res.data.posterUrl;
            if (res.data.cfChallenge) app.toast("warn", app.t("rt_cf_check"));
          }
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
      const fLow = fileFilterText.toLowerCase();
      const slotHtml = gameSlots.length ? `
        <div style="display:flex;flex-direction:column;gap:5px;padding-bottom:6px;border-bottom:1px solid var(--border)">
          <div style="font-size:11.2px;font-weight:800;color:var(--muted)">${app.esc(app.t("rt_slots_hdr"))} (${gameSlots.length})</div>
          ${gameSlots.map((sl, si) => {
            const hasCustom = !!(sl.titleEn || sl.titleRu || sl.publisher || sl.iconPath || sl.badgePreset || sl.audioPath || sl.outputFilename);
            return `<div class="rt-slot-card" style="flex-wrap:wrap">
            <input class="storm-check" type="checkbox" data-rtslot-en="${si}" ${sl.enabled !== false ? "checked" : ""}/>
            ${sl.iconUrl ? `<img class="rt-slot-thumb" src="${app.esc(sl.iconUrl)}" alt=""/>` : ""}
            <span class="badge ${hasCustom ? "ok" : "accent"}">${app.esc(app.t("rt_slot_prefix"))} #${si + 1}${hasCustom ? " *" : ""}</span>
            <input class="storm-input" data-rtslot-title="${si}" value="${app.esc(sl.title || "")}" placeholder="${app.esc(app.t("lbl_title_en"))}" style="flex:1;min-width:120px;height:27px;font-size:11.6px"/>
            <input class="storm-input mono" data-rtslot-outname="${si}" value="${app.esc(sl.outputFilename || "")}" placeholder="${app.esc(app.t("lbl_out_file") || "Output filename")}" style="flex:1;min-width:120px;height:27px;font-size:11.2px"/>
            <select class="storm-select compact" data-rtslot-fmt="${si}" style="width:74px">
              ${["NSZ", "NSP", "XCZ", "XCI"].map((f) => `<option value="${f}" ${(sl.format || "NSZ") === f ? "selected" : ""}>${f}</option>`).join("")}
            </select>
            <button class="btn-3d btn-sm btn-ghost" data-rtslot-studio="${si}" type="button" title="${app.esc(app.t("tool_studio"))}">${ico("studio")}</button>
          </div>`;
          }).join("")}
        </div>` : "";

      const localHtml = localFilesAdded.length ? `<div style="display:flex;flex-wrap:wrap;gap:4px">${localFilesAdded.map((p, i) => `<span class="badge ok">${app.esc(p.split(/[\\/]/).pop())} <button style="border:0;background:none;color:inherit;cursor:pointer" data-rmlocal="${i}">x</button></span>`).join("")}</div>` : "";

      fb.innerHTML = `
        <div style="display:flex;flex-wrap:wrap;gap:6px;align-items:center;padding-bottom:6px;border-bottom:1px solid var(--border)">
          <div style="flex:1;min-width:140px;font-weight:800;font-size:12.4px">${app.esc(selectedTopic.game_name || selectedTopic.title)}</div>
          ${selectedTopic.display_version ? `<span class="badge info tabular">${app.esc(selectedTopic.display_version)}</span>` : ""}
        </div>
        ${slotHtml}
        ${localHtml}
        <div style="display:flex;align-items:center;gap:6px;flex-wrap:wrap">
          <div class="pill-bar">
            ${["ALL", "BASE", "UPDATE", "DLC", "MOD"].map((r) => `<button class="filter-pill ${roleFilter === r ? "active" : ""}" data-rtrole="${r}" type="button">${r === "ALL" ? app.esc(app.t("flt_all")) : r}</button>`).join("")}
          </div>
          <input class="storm-input grow" id="rtFilesFilter" value="${app.esc(fileFilterText)}" placeholder="${app.esc(app.t("rt_filter_files"))}" style="height:28px;font-size:11.5px;min-width:110px"/>
        </div>
        <div style="display:flex;flex-direction:column;gap:4px">
          ${loadingFiles ? `<div style="color:var(--cyan);padding:14px;text-align:center">${app.esc(app.t("rt_fetching_files"))}</div>` :
            !files.length ? `<div style="color:var(--muted);padding:14px;text-align:center;font-size:12px">${app.esc(app.t("rt_files_empty"))}</div>` :
            files.map((f, idx) => {
              if (roleFilter !== "ALL" && (f.kind || "OTHER") !== roleFilter) return "";
              if (fLow && !f.path.toLowerCase().includes(fLow)) return "";
              const cls = f.kind === "BASE" ? "accent" : f.kind === "UPDATE" ? "info" : f.kind === "DLC" ? "warn" : f.kind === "MOD" ? "ok" : "";
              const assigned = fileSlotMap[idx] != null ? fileSlotMap[idx] : 0;
              return `<div class="check-row" style="padding:4px 7px;border-radius:7px;background:var(--surface-2);border:1px solid var(--border);gap:6px">
                <input class="storm-check" type="checkbox" data-rtf="${idx}" ${selectedFileIdxs.has(idx) ? "checked" : ""}/>
                <span class="badge ${cls}">${app.esc(f.kind || "FILE")}</span>
                <span style="flex:1;min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;font-size:11.4px" title="${app.esc(f.path)}">${app.esc(f.path)}</span>
                ${gameSlots.length > 1 ? `<select class="storm-select compact" data-rtf-slot="${idx}" style="width:76px">${gameSlots.map((_, si) => `<option value="${si}" ${assigned === si ? "selected" : ""}>#${si + 1}</option>`).join("")}</select>` : ""}
                <span class="tabular" style="font-size:10.8px;color:var(--muted)">${fmtBytes(f.size)}</span>
              </div>`;
            }).join("")}
        </div>`;

      window.StormUI.syncSelects(fb);
      fb.querySelectorAll("[data-rtrole]").forEach((b) => { b.onclick = () => { roleFilter = b.dataset.rtrole; renderFiles(); }; });
      const ff = fb.querySelector("#rtFilesFilter");
      if (ff) ff.oninput = (e) => { fileFilterText = e.target.value; renderFiles(); };
      fb.querySelectorAll("[data-rtf]").forEach((cb) => {
        cb.onchange = () => {
          const idx = Number(cb.dataset.rtf);
          if (cb.checked) selectedFileIdxs.add(idx); else selectedFileIdxs.delete(idx);
        };
      });
      fb.querySelectorAll("[data-rtf-slot]").forEach((sel) => {
        sel.onchange = () => { fileSlotMap[Number(sel.dataset.rtfSlot)] = Number(sel.value); };
      });
      fb.querySelectorAll("[data-rtslot-en]").forEach((cb) => { cb.onchange = () => { gameSlots[Number(cb.dataset.rtslotEn)].enabled = cb.checked; }; });
      fb.querySelectorAll("[data-rtslot-title]").forEach((inp) => { inp.oninput = () => { const sl = gameSlots[Number(inp.dataset.rtslotTitle)]; sl.title = inp.value; sl.titleEn = inp.value; }; });
      fb.querySelectorAll("[data-rtslot-outname]").forEach((inp) => { inp.oninput = () => { gameSlots[Number(inp.dataset.rtslotOutname)].outputFilename = inp.value; }; });
      fb.querySelectorAll("[data-rtslot-fmt]").forEach((sel) => { sel.onchange = () => { gameSlots[Number(sel.dataset.rtslotFmt)].format = sel.value; }; });
      fb.querySelectorAll("[data-rtslot-studio]").forEach((b) => {
        b.onclick = () => {
          const si = Number(b.dataset.rtslotStudio);
          const sl = gameSlots[si];
          if (!sl) return;
          const old = fb.querySelector("#rtSlotStudioBox");
          if (old) old.remove();
          const box = document.createElement("div");
          box.id = "rtSlotStudioBox";
          box.style.cssText = "margin-top:6px;padding:10px;border-radius:10px;border:1px solid var(--accent);background:var(--surface-2);display:grid;grid-template-columns:1fr 1fr;gap:8px";
          box.innerHTML = `
            <div style="grid-column:1/-1;display:flex;align-items:center;justify-content:space-between;font-weight:800;font-size:12px">
              <span>${app.esc(app.t("rt_slot_prefix"))} #${si + 1} - ${app.esc(app.t("tool_studio"))}</span>
              <button class="btn-3d btn-sm btn-ghost" id="rssClose" type="button">${app.esc(app.t("btn_close"))}</button>
            </div>
            <label style="font-size:11px;display:flex;flex-direction:column;gap:3px">Title EN<input class="storm-input" id="rssEn" value="${app.esc(sl.titleEn || sl.title || "")}"/></label>
            <label style="font-size:11px;display:flex;flex-direction:column;gap:3px">Title RU<input class="storm-input" id="rssRu" value="${app.esc(sl.titleRu || "")}"/></label>
            <label style="font-size:11px;display:flex;flex-direction:column;gap:3px">Publisher<input class="storm-input" id="rssPub" value="${app.esc(sl.publisher || "")}"/></label>
            <label style="font-size:11px;display:flex;flex-direction:column;gap:3px">Badge<select class="storm-select compact" id="rssBadge">
              ${["", "RUS", "RUS+MOD", "60FPS", "HD", "FULL", "UPD", "DLC"].map((bg) => `<option value="${bg}" ${(sl.badgePreset || "") === bg ? "selected" : ""}>${bg || "-"}</option>`).join("")}
            </select></label>
            <label style="font-size:11px;display:flex;flex-direction:column;gap:3px">Icon path<input class="storm-input" id="rssIcon" value="${app.esc(sl.iconPath || "")}" placeholder="icon.png / jpg"/></label>
            <label style="font-size:11px;display:flex;flex-direction:column;gap:3px">Banner audio<input class="storm-input" id="rssAudio" value="${app.esc(sl.audioPath || "")}" placeholder="audio.wav / bcwav"/></label>
            <div style="grid-column:1/-1;display:flex;justify-content:flex-end;gap:6px">
              <button class="btn-3d btn-sm btn-primary" id="rssSave" type="button">${app.esc(app.t("btn_save"))}</button>
            </div>`;
          fb.prepend(box);
          window.StormUI.syncSelects(box);
          box.querySelector("#rssClose").onclick = () => box.remove();
          box.querySelector("#rssSave").onclick = () => {
            sl.titleEn = box.querySelector("#rssEn").value.trim();
            sl.title = sl.titleEn || sl.title;
            sl.titleRu = box.querySelector("#rssRu").value.trim();
            sl.publisher = box.querySelector("#rssPub").value.trim();
            sl.badgePreset = box.querySelector("#rssBadge").value;
            sl.iconPath = box.querySelector("#rssIcon").value.trim();
            sl.audioPath = box.querySelector("#rssAudio").value.trim();
            box.remove();
            renderFiles();
            app.toast("ok", app.t("btn_saved"));
          };
        };
      });
      fb.querySelectorAll("[data-rmlocal]").forEach((b) => {
        b.onclick = () => { localFilesAdded.splice(Number(b.dataset.rmlocal), 1); renderFiles(); };
      });
    }

    function renderCloud() {
      const pWrap = body.querySelector("#rtPosterWrap");
      if (posterUrl) {
        pWrap.classList.remove("hidden");
        pWrap.innerHTML = `<img src="${app.esc(posterUrl)}" alt="${app.esc(app.t("rt_poster"))}"/>`;
      } else {
        pWrap.classList.add("hidden");
        pWrap.innerHTML = "";
      }
      const box = body.querySelector("#rtCloudLinks");
      if (!inspectedCloud.length) {
        box.innerHTML = `<div style="color:var(--muted);font-size:12px;padding:8px;text-align:center">${app.esc(app.t("rt_no_cloud_links"))}</div>`;
        return;
      }
      box.innerHTML = inspectedCloud.map((cl, idx) => `
        <div style="display:flex;align-items:center;gap:6px;padding:7px 9px;border-radius:9px;border:1px solid var(--border);background:var(--surface-2)">
          <span class="badge info">${app.esc(cl.provider || "CLOUD")}</span>
          <span style="flex:1;min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;font-size:11.6px" title="${app.esc(cl.url)}">${app.esc(cl.label || cl.url)}</span>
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
          gameSlots = [{ slotIndex: 1, title: selectedTopic.game_name, format: "NSZ", fileIndices: Array.from(selectedFileIdxs), enabled: true }];
          renderFiles();
        } else {
          app.toast("err", r.error || "Invalid torrent");
        }
      } else if (mode === "rt_local" && paths.length) {
        paths.forEach((p) => { if (!localFilesAdded.includes(p)) localFilesAdded.push(p); });
        renderFiles();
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
    body.querySelector("#rtDoLogin").onclick = async () => {
      const u = body.querySelector("#rtUser").value.trim();
      const pw = body.querySelector("#rtPass").value;
      if (!u || !pw) return;
      const r = await app.ipc("rutracker_login", { username: u, password: pw });
      if (r.ok) { app.toast("ok", app.t("rt_login_ok")); body.querySelector("#rtCookie").value = "***"; }
      else app.toast("err", r.error || "Login failed");
    };
    body.querySelector("#rtPickDl").onclick = () => app.ipc("pick_folder", { target: "rutracker_dl" });
    body.querySelector("#rtSaveAccess").onclick = async () => {
      const ns = Object.assign({}, app.state.settings, {
        RuTrackerUsername: body.querySelector("#rtUser").value.trim(),
        RuTrackerMirror: body.querySelector("#rtMirror").value.trim(),
        RuTrackerProxy: body.querySelector("#rtProxy").value.trim(),
        RuTrackerCookie: body.querySelector("#rtCookie").value.trim(),
        RuTrackerCfClearance: body.querySelector("#rtCfCookie").value.trim(),
        RuTrackerDownloadFolder: body.querySelector("#rtDlDir").value.trim(),
        RuTrackerMaxDownloadMbps: Number(body.querySelector("#rtMaxDl").value || 0),
        RuTrackerMaxUploadMbps: Number(body.querySelector("#rtMaxUl").value || 0),
        RuTrackerAutoBuildTask: body.querySelector("#rtAutoBuild").checked,
        RuTrackerDeleteSourceOnSuccess: body.querySelector("#rtDelSrc").checked,
      });
      await app.ipc("save_settings", ns);
      app.toast("ok", app.t("btn_saved"));
    };
    body.querySelector("#rtCfCheck").onclick = () => app.ipc("open_turnstile", { url: body.querySelector("#rtMirror").value.trim() || "https://rutracker.org" });
    body.querySelector("#rtImportTorrent").onclick = () => app.ipc("pick_files", { mode: "torrent" });
    body.querySelector("#rtAddSlot").onclick = () => {
      gameSlots.push({ slotIndex: gameSlots.length + 1, title: `${app.t("rt_slot_prefix")} #${gameSlots.length + 1}`, format: "NSZ", fileIndices: [], enabled: true });
      renderFiles();
    };
    body.querySelector("#rtAddPc").onclick = () => app.ipc("pick_files", { mode: "rt_local" });
    body.querySelector("#rtTopicsFilter").oninput = (e) => { topicFilterText = e.target.value; renderTopics(); };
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

    document.getElementById("rtFootClose").onclick = closeModal;
    document.getElementById("rtFootOpen").onclick = () => {
      if (!selectedTopic) return;
      app.ipc("open_external", { url: `${s.RuTrackerMirror || "https://rutracker.org"}/forum/viewtopic.php?t=${selectedTopic.topic_id}` });
    };
    document.getElementById("rtFootMods").onclick = async () => {
      const u = body.querySelector("#rtManualCloud").value.trim() || (inspectedCloud[0] && inspectedCloud[0].url);
      if (u) {
        const r = await app.ipc("rutracker_download", {
          cloudUrl: u, title: (selectedTopic && selectedTopic.game_name) || "mod",
          autoBuild: false, deleteSource: body.querySelector("#rtDelSrc").checked
        });
        if (r.ok) app.toast("ok", app.t("rt_dl_mods_bind"));
        else app.toast("err", r.error || "Error");
      } else if (selectedTopic) {
        const modIdxs = (selectedTopic.files || []).map((f, i) => f.kind === "MOD" || f.kind === "UPDATE" ? i : -1).filter((i) => i >= 0);
        const r = await app.ipc("rutracker_download", {
          infoHash: selectedTopic.info_hash, torrentPath: selectedTopic.torrent_path || "",
          title: selectedTopic.title, onlyFiles: modIdxs.length ? modIdxs : null,
          autoBuild: false, deleteSource: body.querySelector("#rtDelSrc").checked
        });
        if (r.ok) app.toast("ok", app.t("rt_dl_mods_bind"));
        else app.toast("err", r.error || "Error");
      }
    };
    document.getElementById("rtFootBuild").onclick = async () => {
      if (!selectedTopic) return;
      const files = selectedTopic.files || [];
      const only = selectedFileIdxs.size && selectedFileIdxs.size < files.length ? Array.from(selectedFileIdxs) : null;
      const firstFmt = (gameSlots[0] && gameSlots[0].format) || "NSZ";
      const slotMapObj = {};
      const putMap = (k, v) => {
        slotMapObj[String(k)] = Number(v);
        const fobj = files[Number(k)];
        if (fobj && fobj.path) {
          const base = String(fobj.path).split(/[\\/]/).pop();
          if (base) slotMapObj[base] = Number(v);
          slotMapObj[fobj.path] = Number(v);
        }
      };
      if (fileSlotMap && fileSlotMap.forEach) { fileSlotMap.forEach((v, k) => putMap(k, v)); }
      else if (fileSlotMap && typeof fileSlotMap === "object") { Object.keys(fileSlotMap).forEach((k) => putMap(k, fileSlotMap[k])); }
      const r = await app.ipc("rutracker_download", {
        infoHash: selectedTopic.info_hash,
        torrentPath: selectedTopic.torrent_path || "",
        title: selectedTopic.title,
        onlyFiles: only,
        autoBuild: true,
        targetFormat: firstFmt.toLowerCase(),
        slots: gameSlots.slice(0, 10).map((sl, si) => ({
          index: si,
          enabled: sl.enabled !== false,
          title: sl.title || "",
          outputFilename: sl.outputFilename || "",
          titleEn: sl.titleEn || "",
          titleRu: sl.titleRu || "",
          publisher: sl.publisher || "",
          titleId: sl.titleId || "",
          displayVersion: sl.displayVersion || "",
          format: sl.format || "NSZ",
          iconPath: sl.iconPath || "",
          badgePreset: sl.badgePreset || "",
          badgeText: sl.badgePreset || "",
          audioPath: sl.audioPath || ""
        })),
        fileSlotMap: slotMapObj,
        localPaths: localFilesAdded,
        deleteSource: body.querySelector("#rtDelSrc").checked
      });
      if (r.ok) app.toast("ok", app.t("rt_dl_build_tasks"));
      else app.toast("err", r.error || "Download failed");
    };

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
          <button class="btn-3d btn-amber" id="inspDec3ds" type="button">${ico("unlock")}<span>${app.esc(app.t("btn_dec_3ds") || "Decrypt 3DS")}</span></button>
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

    const decBtn = body.querySelector("#inspDec3ds");
    if (decBtn) decBtn.onclick = async () => {
      const fp = body.querySelector("#inspPath").value.trim();
      if (!fp) return;
      const r = await app.ipc("decrypt_3ds_file", { path: fp });
      app.toast(r.ok ? "ok" : "err", r.ok ? (r.data.outputPath || "OK") : r.error);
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
      `<div style="display:flex;gap:14px;flex-wrap:wrap;align-items:flex-start">
        <div style="width:132px;display:flex;flex-direction:column;align-items:center;gap:6px;flex-shrink:0">
          <div id="csPreviewBox" style="width:128px;height:128px;border-radius:14px;border:1px solid var(--border);background:var(--bg-2);display:flex;align-items:center;justify-content:center;position:relative;overflow:hidden">
            ${ico("image")}
            <img id="csPreviewImg" src="" alt="" style="position:absolute;inset:0;width:100%;height:100%;object-fit:contain;display:none"/>
            <span id="csPreviewBadge" class="badge accent" style="position:absolute;bottom:6px;left:50%;transform:translateX(-50%);display:none;font-size:10px"></span>
          </div>
          <div id="csMetaInfo" class="mono" style="font-size:10.5px;color:var(--muted);text-align:center;word-break:break-all"></div>
        </div>
        <div class="params-grid" style="flex:1;min-width:260px">
          <div class="field-block span-2">
            <label class="field-label">${app.esc(app.t("cs_in"))}</label>
            <div class="field-row"><input class="storm-input" id="csIn" value="${app.esc(initialPath || "")}"/><button class="btn-3d btn-sm btn-ghost" id="csPickIn" type="button">${app.esc(app.t("btn_browse"))}</button><button class="btn-3d btn-sm btn-ghost" id="csReadMeta" type="button">${ico("retry")}</button></div>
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
        </div>
      </div>`,
      "modal-lg",
      `<button class="btn-3d btn-primary" id="csApply" type="button">${ico("check")}<span>${app.esc(app.t("cs_apply"))}</span></button>
       <button class="btn-3d btn-ghost" id="csClose" type="button">${app.esc(app.t("btn_close"))}</button>`,
      "studio"
    );

    const updateBadgePreview = () => {
      const bEl = body.querySelector("#csPreviewBadge");
      const txt = (body.querySelector("#csBadge").value || "").trim();
      const pos = body.querySelector("#csBadgePos").value || "bottom";
      if (!txt) { bEl.style.display = "none"; return; }
      bEl.textContent = txt;
      bEl.style.display = "inline-flex";
      bEl.style.top = pos.startsWith("t") ? "6px" : "auto";
      bEl.style.bottom = pos.startsWith("b") || pos === "bottom" ? "6px" : "auto";
      bEl.style.left = pos === "bottom" ? "50%" : (pos.endsWith("l") ? "6px" : "auto");
      bEl.style.right = pos.endsWith("r") ? "6px" : "auto";
      bEl.style.transform = pos === "bottom" ? "translateX(-50%)" : "none";
    };
    const loadMeta = async (fp) => {
      if (!fp) return;
      const r = await app.ipc("read_control_metadata", { path: fp });
      if (r.ok && r.data) {
        const d = r.data;
        if (!body.querySelector("#csEn").value && d.titleEn) body.querySelector("#csEn").value = d.titleEn;
        if (!body.querySelector("#csRu").value && d.titleRu) body.querySelector("#csRu").value = d.titleRu;
        if (!body.querySelector("#csPub").value && d.publisher) body.querySelector("#csPub").value = d.publisher;
        const img = body.querySelector("#csPreviewImg");
        if (d.iconDataUrl) { img.src = d.iconDataUrl; img.style.display = "block"; }
        body.querySelector("#csMetaInfo").textContent = `${d.format || ""} ${d.titleId || ""} ${d.displayVersion || ""}`.trim();
      }
    };
    body.querySelector("#csBadge").addEventListener("input", updateBadgePreview);
    body.querySelector("#csBadgePos").addEventListener("change", updateBadgePreview);
    body.querySelector("#csReadMeta").onclick = () => {
      body.querySelector("#csEn").value = "";
      body.querySelector("#csRu").value = "";
      body.querySelector("#csPub").value = "";
      loadMeta(body.querySelector("#csIn").value.trim());
    };
    if (initialPath) setTimeout(() => loadMeta(initialPath), 50);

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
      `<div class="sender-grid">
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
            <select class="storm-select compact" id="sndDbiTarget" style="width:142px"><option value="microsd">5: MicroSD</option><option value="nand">6: NAND</option></select>
            <button class="btn-3d btn-sm btn-amber" id="sndUsb" type="button">${ico("chip")}<span>DBI USB</span></button>
            <button class="btn-3d btn-sm btn-emerald" id="sndSdCopy" type="button">${ico("folder")}<span>SD / USB</span></button>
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

    activePickerCallback = async (mode, paths) => {
      if (mode === "sender") {
        const cur = body.querySelector("#sndPaths").value.trim();
        body.querySelector("#sndPaths").value = (cur ? cur + "\n" : "") + paths.join("\n");
      } else if (mode === "extract_dest" && paths[0]) {
        const fp = body.querySelector("#sndPaths").value.split(/\r?\n/).map((x) => x.trim()).filter(Boolean);
        if (!fp.length) return;
        const rr = await app.ipc("copy_to_sd_usb", { paths: fp, destDir: paths[0] });
        app.toast(rr.ok ? "ok" : "err", rr.ok ? `${rr.data.copied.length} -> ${paths[0]}` : rr.error);
      }
    };
    body.querySelector("#sndSdCopy").onclick = () => app.ipc("pick_folder", { target: "extract_dest" });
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
    body.querySelector("#sndUsb").onclick = async () => {
      const paths = body.querySelector("#sndPaths").value.split(/\r?\n/).map((x) => x.trim()).filter(Boolean);
      if (!paths.length) return;
      const tgt = (body.querySelector("#sndDbiTarget") && body.querySelector("#sndDbiTarget").value) || "microsd";
      const r = await app.ipc("dbi_usb_install", { path: paths[0], target: tgt });
      app.toast(r.ok ? "ok" : "err", r.ok ? (r.data.device || "OK") : (r.error || "DBI USB error"));
    };
    body.querySelector("#sndScanLan").onclick = async () => {
      const r = await app.ipc("scan_lan_consoles");
      const wrap = body.querySelector("#sndLanList");
      const list = (r.ok && r.data) || [];
      wrap.innerHTML = list.map((c) => {
        const host = c.host || c.ip || "";
        return `<button class="filter-pill" data-lan="${app.esc(host)}" data-lport="${c.port}" type="button">${app.esc(host)}:${c.port}</button>`;
      }).join("") || `<span style="color:var(--muted);font-size:11.5px">${app.esc(app.t("rt_no_matches"))}</span>`;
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
       <button class="btn-3d btn-danger" id="audDelOld" type="button">${ico("trash")}<span>${app.esc(app.t("aud_del_old") || "Delete old patches")}</span></button>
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
    document.getElementById("audDelOld").onclick = async () => {
      const oldPaths = findings.filter((f) => f.category === "SupersededUpdate").map((f) => f.path);
      if (!oldPaths.length) { app.toast("info", app.t("aud_none")); return; }
      const ok = await styledConfirm(app.t("aud_del_old") || "Delete old patches", `${oldPaths.length} file(s)?`);
      if (!ok) return;
      const rr = await app.ipc("delete_superseded_patches", { paths: oldPaths });
      if (rr.ok) { app.toast("ok", `${rr.data.deleted} (${fmtBytes(rr.data.freedBytes)})`); closeModal(); }
      else app.toast("err", rr.error);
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
      const titleEn = body.querySelector("#nroEn").value.trim();
      const titleRu = body.querySelector("#nroRu").value.trim();
      const publisher = body.querySelector("#nroPub").value.trim();
      await app.ipc("add_tasks", { paths: [p], operation: "homebrew", targetFormat: "nsp", platform: "switch", titleEn, titleRu, publisher });
      app.toast("ok", app.t("st_pending"));
      closeModal();
    };
  }


  function openMultiSelectMenu(title, options, selectedArr, onApply) {
    const app = window.STORM_APP;
    closeSelectMenu();
    const selSet = new Set(selectedArr || []);
    const portal = document.createElement("div");
    portal.id = "stormSelectPortal";
    portal.className = "ss-portal";
    const card = document.createElement("div");
    card.className = "ss-menu";
    card.style.minWidth = "290px";
    card.innerHTML = `<div class="ss-head"><span class="ss-head-title">${app.esc(title)}</span><button type="button" class="storm-sq-btn storm-sq-sm storm-sq-close" id="msClose">${ico("close")}</button></div>
      <div style="padding:8px 10px">
        <input class="storm-input ms-portal-search" id="msSearch" placeholder="${app.esc(app.t("search_ph"))}"/>
        <div class="ss-list" id="msList" style="max-height:280px;overflow:auto"></div>
        <div class="ms-actions">
          <button class="btn-3d btn-sm btn-ghost" id="msAll" type="button">${app.esc(app.t("flt_all") || "All")}</button>
          <button class="btn-3d btn-sm btn-ghost" id="msClear" type="button">${app.esc(app.t("btn_clear"))}</button>
          <div class="grow"></div>
          <button class="btn-3d btn-sm btn-primary" id="msApply" type="button">${app.esc(app.t("btn_apply"))}</button>
        </div>
      </div>`;
    portal.appendChild(card);
    document.body.appendChild(portal);
    const listEl = card.querySelector("#msList");
    const renderList = (q) => {
      const ql = (q || "").toLowerCase();
      const filtered = (options || []).filter((o) => !ql || String(o).toLowerCase().includes(ql)).slice(0, 200);
      listEl.innerHTML = filtered.map((o) => `<label class="ms-row"><input class="storm-check" type="checkbox" value="${app.esc(o)}" ${selSet.has(o) ? "checked" : ""}/><span>${app.esc(o)}</span></label>`).join("") || `<div style="padding:12px;color:var(--muted);text-align:center">-</div>`;
      listEl.querySelectorAll("input[type=checkbox]").forEach((cb) => {
        cb.onchange = () => { if (cb.checked) selSet.add(cb.value); else selSet.delete(cb.value); };
      });
    };
    renderList("");
    card.querySelector("#msSearch").oninput = (e) => renderList(e.target.value);
    card.querySelector("#msAll").onclick = () => { (options || []).forEach((o) => selSet.add(o)); renderList(card.querySelector("#msSearch").value); };
    card.querySelector("#msClear").onclick = () => { selSet.clear(); renderList(card.querySelector("#msSearch").value); };
    card.querySelector("#msClose").onclick = closeSelectMenu;
    card.querySelector("#msApply").onclick = () => { closeSelectMenu(); onApply(Array.from(selSet)); };
    portal.addEventListener("click", (ev) => { if (ev.target === portal) closeSelectMenu(); });
  }

  function openFullscreenGallery(urls, startIdx) {
    const ov = document.getElementById("fsImgOverlay");
    const img = document.getElementById("fsImgEl");
    const cnt = document.getElementById("fsImgCounter");
    if (!ov || !img || !Array.isArray(urls) || !urls.length) return;
    let idx = Math.max(0, Math.min(urls.length - 1, startIdx || 0));
    const paint = () => {
      img.src = urls[idx];
      cnt.textContent = `${idx + 1} / ${urls.length}`;
    };
    paint();
    ov.classList.remove("hidden");
    const close = () => { ov.classList.add("hidden"); document.removeEventListener("keydown", onKey); };
    const onKey = (e) => {
      if (e.key === "Escape") close();
      else if (e.key === "ArrowRight") { idx = (idx + 1) % urls.length; paint(); }
      else if (e.key === "ArrowLeft") { idx = (idx - 1 + urls.length) % urls.length; paint(); }
    };
    document.addEventListener("keydown", onKey);
    document.getElementById("fsImgPrev").onclick = () => { idx = (idx - 1 + urls.length) % urls.length; paint(); };
    document.getElementById("fsImgNext").onclick = () => { idx = (idx + 1) % urls.length; paint(); };
    document.getElementById("fsImgClose").onclick = close;
    document.getElementById("fsImgSave").onclick = async () => {
      const app = window.STORM_APP;
      const r = await app.ipc("save_cover_image", { url: urls[idx], fileName: `screenshot_${idx + 1}.png` });
      app.toast(r.ok ? "ok" : "err", r.ok ? r.data.path : r.error);
    };
  }

  function open3dsFormatGuide() {
    const app = window.STORM_APP;
    const isRu = app.lang() === "ru";
    const rows = [
      ["BCCI", isRu ? "Бандл CCI (база + патч + DLC в одном TAR)" : "CCI bundle (Base + Update + DLC in one TAR)"],
      ["BCXI", isRu ? "Бандл CXI (расшифрованный NCCH + DLC)" : "CXI bundle (decrypted NCCH + DLC)"],
      ["ZCCI", isRu ? "Сжатый CCI (Z3DS v1 Seekable Zstd)" : "Compressed CCI (Z3DS v1 Seekable Zstd)"],
      ["ZCXI", isRu ? "Сжатый CXI (Z3DS v1 Seekable Zstd)" : "Compressed CXI (Z3DS v1 Seekable Zstd)"],
      ["BCIA", isRu ? "Бандл CIA для установки на консоль" : "CIA bundle for console install"],
      ["ZCIA", isRu ? "Сжатый CIA (Z3DS v1)" : "Compressed CIA (Z3DS v1)"],
      ["CCI", isRu ? "Образ картриджа (обрезанный)" : "Cartridge image (trimmed)"],
      ["3DS", isRu ? "Образ картриджа Nintendo 3DS" : "Nintendo 3DS cartridge ROM"],
      ["CXI", isRu ? "Исполняемый раздел NCCH" : "Executable NCCH partition"],
      ["CIA", isRu ? "Установочный пакет 3DS" : "3DS installable archive"],
      ["3DSX", isRu ? "Домашняя программа Homebrew" : "Homebrew executable"],
      ["Z3DSX", isRu ? "Сжатый 3DSX (Z3DS v1)" : "Compressed 3DSX (Z3DS v1)"],
      ["Z3DS", isRu ? "Сжатый ROM (Z3DS v1)" : "Compressed ROM (Z3DS v1)"],
      ["Z3DS (Auto)", isRu ? "Автовыбор сжатого формата" : "Auto-selected Z3DS target"],
      ["3DS + CIA", isRu ? "Двойной вывод: картридж + пакет" : "Dual output: trimmed ROM + CIA"],
      ["3DS + ZCCI", isRu ? "Двойной вывод: картридж + сжатый" : "Dual output: trimmed ROM + ZCCI"],
    ];
    openModal(
      isRu ? "Справочник форматов Nintendo 3DS (16 + 3)" : "Nintendo 3DS Format Guide (16 + 3)",
      `<div class="storm-table-wrap"><table class="storm-table"><thead><tr><th>Format</th><th>${isRu ? "Назначение" : "Description"}</th></tr></thead><tbody>
        ${rows.map(([f, d]) => `<tr><td class="mono"><strong>${app.esc(f)}</strong></td><td>${app.esc(d)}</td></tr>`).join("")}
      </tbody></table></div>
      <div style="margin-top:10px;color:var(--muted);font-size:12px"><strong>${isRu ? "Только входные:" : "Input-only:"}</strong> APP, CFA, ELF</div>`,
      "modal-lg",
      `<button class="btn-3d btn-ghost" id="fgClose" type="button">${app.esc(app.t("btn_close"))}</button>`,
      "3ds_guide"
    );
    document.getElementById("fgClose").onclick = closeModal;
  }

  window.StormUI = {
    openSelectMenu, openMultiSelectMenu, closeSelectMenu, syncSelects, syncRange, syncRanges,
    openCtxMenu, closeCtxMenu, openModal, closeModal,
    confirm: styledConfirm, prompt: styledPrompt,
    playChime, fmtBytes, fmtSpeed
  };
  window.StormModals = {
    openRuTracker, openInspector, openControlStudio, openSender, openAuditor,
    openMultiCart, openErrorCodes, openNroForwarder, open3dsFormatGuide, openFullscreenGallery,
    handlePicked, updateTransfers, closeModal
  };
})();

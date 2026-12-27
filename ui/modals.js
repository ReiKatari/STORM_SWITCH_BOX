/* STORM SWITCH BOX 10.9.0 - Styled Modals, Custom Select Portal, 3-Pane RuTracker (Slots/Files/Login/Limits), Studio, Inspector, Sender, Auditor */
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
  const tr = (key, ruFallback, enFallback) => {
    const app = window.STORM_APP;
    if (app && typeof app.t === "function") {
      const val = app.t(key);
      if (val && val !== key) return val;
    }
    const isRu = app && typeof app.lang === "function" && app.lang() === "ru";
    return isRu ? ruFallback : enFallback;
  };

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
  let _lastSelectTrigger = null;
  function closeSelectMenu() {
    const old = document.getElementById("stormSelectPortal");
    if (old) old.remove();
    document.querySelectorAll(".storm-select-trigger.open").forEach((t) => {
      t.classList.remove("open");
      t.setAttribute("aria-expanded", "false");
    });
    if (_lastSelectTrigger && document.contains(_lastSelectTrigger)) {
      try { _lastSelectTrigger.focus(); } catch (_) {}
    }
    _lastSelectTrigger = null;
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
    _lastSelectTrigger = trigger;
    trigger.setAttribute("aria-expanded", "true");
    card.addEventListener("keydown", (ev) => {
      const items = Array.from(listWrap.querySelectorAll(".ss-item:not(:disabled)"));
      if (!items.length) return;
      const curIdx = items.indexOf(document.activeElement);
      if (ev.key === "ArrowDown") {
        ev.preventDefault();
        items[(curIdx + 1 + items.length) % items.length].focus();
      } else if (ev.key === "ArrowUp") {
        ev.preventDefault();
        items[(curIdx - 1 + items.length) % items.length].focus();
      } else if (ev.key === "Home") {
        ev.preventDefault();
        items[0].focus();
      } else if (ev.key === "End") {
        ev.preventDefault();
        items[items.length - 1].focus();
      } else if (ev.key === "Tab") {
        const focusables = [hClose, ...items];
        const fi = focusables.indexOf(document.activeElement);
        if (ev.shiftKey && fi <= 0) { ev.preventDefault(); focusables[focusables.length - 1].focus(); }
        else if (!ev.shiftKey && fi === focusables.length - 1) { ev.preventDefault(); focusables[0].focus(); }
      }
    });
    document.body.appendChild(portal);

    const activeEl = listWrap.querySelector(".ss-item.active") || listWrap.querySelector(".ss-item:not(:disabled)");
    if (activeEl) {
      activeEl.scrollIntoView({ block: "nearest" });
      try { activeEl.focus(); } catch (_) {}
    }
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
  function clearModalResize() {
    const card = document.getElementById("modalCard");
    if (!card) return;
    card.querySelectorAll(".m-resize").forEach((el) => el.remove());
    card.style.width = "";
    card.style.height = "";
    card.style.maxWidth = "";
    card.style.maxHeight = "";
  }

  function attachModalResize(card, resizableKey) {
    const app = window.STORM_APP;
    if (!resizableKey || (app && app.isMobileViewport && app.isMobileViewport())) return;
    const maxW = Math.max(320, Math.floor(window.innerWidth * 0.98));
    const maxH = Math.max(300, Math.floor(window.innerHeight * 0.96));
    const minW = Math.min(860, maxW);
    const minH = Math.min(540, maxH);
    const s = (app && app.state && app.state.settings) || {};
    const savedW = Number(s[resizableKey + "W"]) || 1240;
    const savedH = Number(s[resizableKey + "H"]) || 800;
    card.style.maxWidth = "98vw";
    card.style.maxHeight = "96vh";
    card.style.width = Math.max(minW, Math.min(maxW, savedW)) + "px";
    card.style.height = Math.max(minH, Math.min(maxH, savedH)) + "px";

    ["n", "s", "w", "e", "se"].forEach((dir) => {
      const g = document.createElement("div");
      g.className = `m-resize mrg-${dir}`;
      g.dataset.mres = dir;
      card.appendChild(g);
      g.addEventListener("pointerdown", (e) => {
        e.preventDefault();
        const sx = e.clientX;
        const sy = e.clientY;
        const rect = card.getBoundingClientRect();
        const curMaxW = Math.max(320, Math.floor(window.innerWidth * 0.98));
        const curMaxH = Math.max(300, Math.floor(window.innerHeight * 0.96));
        const curMinW = Math.min(860, curMaxW);
        const curMinH = Math.min(540, curMaxH);
        try { g.setPointerCapture(e.pointerId); } catch (_) {}
        const onMove = (ev) => {
          if (dir.includes("e")) card.style.width = Math.max(curMinW, Math.min(curMaxW, rect.width + (ev.clientX - sx))) + "px";
          if (dir.includes("w")) card.style.width = Math.max(curMinW, Math.min(curMaxW, rect.width - (ev.clientX - sx))) + "px";
          if (dir.includes("s")) card.style.height = Math.max(curMinH, Math.min(curMaxH, rect.height + (ev.clientY - sy))) + "px";
          if (dir.includes("n")) card.style.height = Math.max(curMinH, Math.min(curMaxH, rect.height - (ev.clientY - sy))) + "px";
        };
        const onUp = () => {
          window.removeEventListener("pointermove", onMove);
          window.removeEventListener("pointerup", onUp);
          window.removeEventListener("pointercancel", onUp);
          const finalRect = card.getBoundingClientRect();
          if (app && app.state && app.state.settings) {
            app.state.settings[resizableKey + "W"] = Math.round(finalRect.width);
            app.state.settings[resizableKey + "H"] = Math.round(finalRect.height);
            app.ipc("save_settings", app.state.settings);
          }
        };
        window.addEventListener("pointermove", onMove);
        window.addEventListener("pointerup", onUp);
        window.addEventListener("pointercancel", onUp);
      });
    });
  }

  function openModal(title, html, sizeClsOrOpts, footHtmlArg, iconNameArg) {
    const app = window.STORM_APP;
    const isOpts = sizeClsOrOpts && typeof sizeClsOrOpts === "object";
    const opts = isOpts ? sizeClsOrOpts : {};
    const sizeCls = isOpts ? (opts.sizeCls || "") : (sizeClsOrOpts || "");
    const footHtml = isOpts ? (opts.footHtml || "") : (footHtmlArg || "");
    const iconName = isOpts ? (opts.iconName || "") : (iconNameArg || "");
    const resizableKey = opts.resizableKey || "";

    const bd = document.getElementById("modalBackdrop");
    const card = document.getElementById("modalCard");
    const foot = document.getElementById("modalFoot");
    clearModalResize();
    card.className = "modal-card " + sizeCls;
    document.getElementById("modalTitle").innerHTML = (iconName ? ico(iconName) : "") + `<span>${app.esc(title)}</span>`;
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
    attachModalResize(card, resizableKey);
    if (window.StormIcons) window.StormIcons.hydrate(card);
    syncSelects(card);
    syncRanges(card);
    if (app && app.promoteTooltips) app.promoteTooltips(card);
    return document.getElementById("modalBody");
  }

  function closeModal() {
    clearModalResize();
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
    dock.innerHTML = list.map((item, idx) => `
      <div class="rt-tr-row">
        <div style="flex:1;min-width:0">
          <div style="font-size:12px;font-weight:700;overflow:hidden;text-overflow:ellipsis;white-space:nowrap">${app.esc(item.title)}</div>
          <div class="prog-track" style="margin-top:3px"><div class="prog-fill ${item.stage === "failed" ? "err" : item.stage === "completed" || item.stage === "seeding" ? "ok" : "info"}" style="width:${Number(item.progress || 0).toFixed(1)}%"></div></div>
        </div>
        <span class="badge ${item.stage === "failed" ? "err" : item.stage === "seeding" || item.stage === "completed" ? "ok" : "info"}">${app.esc(app.t(statusMap[item.stage] || "st_running"))}</span>
        <span class="tabular" style="font-size:11px;color:var(--muted);min-width:60px;text-align:right">${Number(item.progress || 0).toFixed(1)}%</span>
        <span class="tabular" style="font-size:11px;color:var(--muted);min-width:118px;text-align:right">↓ ${fmtSpeed(item.down_bps)} ↑ ${fmtSpeed(item.up_bps)}</span>
        <span class="tabular" style="font-size:11px;color:var(--muted);min-width:56px;text-align:right">${app.esc(app.t("rt_ratio"))}: ${Number(item.ratio || 0).toFixed(2)}</span>
        ${!seedingOnly ? `<button class="storm-sq-btn storm-sq-xs" data-rtmove="up" data-trid="${app.esc(item.id)}" ${idx === 0 ? "disabled" : ""} title="${app.esc(tr("rt_move_up", "Поднять в очереди", "Move up"))}"><span style="display:inline-flex;transform:rotate(180deg)">${ico("chev_down")}</span></button>
        <button class="storm-sq-btn storm-sq-xs" data-rtmove="down" data-trid="${app.esc(item.id)}" ${idx === list.length - 1 ? "disabled" : ""} title="${app.esc(tr("rt_move_down", "Опустить в очереди", "Move down"))}">${ico("chev_down")}</button>` : ""}
        <button class="storm-sq-btn storm-sq-xs" data-tract="open_folder" data-trid="${app.esc(item.id)}" title="${app.esc(app.t("btn_open_folder"))}">${ico("folder")}</button>
        <button class="storm-sq-btn storm-sq-xs" data-tract="reannounce" data-trid="${app.esc(item.id)}" title="${app.esc(app.t("rt_reannounce"))}">${ico("refresh")}</button>
        <button class="storm-sq-btn storm-sq-xs" data-tract="${item.paused ? "resume" : "pause"}" data-trid="${app.esc(item.id)}" title="${app.esc(item.paused ? app.t("btn_resume_all") : app.t("btn_pause_all"))}">${ico(item.paused ? "play" : "pause")}</button>
        <button class="storm-sq-btn storm-sq-xs danger" data-tract="remove" data-trid="${app.esc(item.id)}" title="${app.esc(app.t("btn_delete"))}">${ico("trash")}</button>
      </div>
    `).join("");
    dock.querySelectorAll("[data-tract]").forEach((b) => {
      b.onclick = () => app.ipc("rutracker_queue_action", { action: b.dataset.tract, id: b.dataset.trid });
    });
    dock.querySelectorAll("[data-rtmove]").forEach((b) => {
      b.onclick = async () => {
        const id = b.dataset.trid;
        const direction = b.dataset.rtmove;
        const r = await app.ipc("rt_move_queue", { id, direction });
        if (!r.ok) { app.toast("err", r.error || "Error"); return; }
        const curIdx = liveTransfers.findIndex((x) => x.id === id);
        if (curIdx >= 0) {
          const targetIdx = r.data && typeof r.data.index === "number"
            ? Math.max(0, Math.min(liveTransfers.length - 1, r.data.index))
            : Math.max(0, Math.min(liveTransfers.length - 1, curIdx + (direction === "up" ? -1 : 1)));
          if (targetIdx !== curIdx) {
            const [moved] = liveTransfers.splice(curIdx, 1);
            liveTransfers.splice(targetIdx, 0, moved);
            renderTransfersDock(dock);
          }
        }
      };
    });
  }

  // ==================== 1. 3-PANE RUTRACKER AND CLOUD DOWNLOADER ====================
  async function openRuTracker(arg) {
    const app = window.STORM_APP;
    const initObj = (arg && typeof arg === "object") ? arg : { query: arg || "", topicId: "" };
    const initialQuery = String(initObj.query || "");
    const initialTopicId = String(initObj.topicId || "");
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
    let fileViewMode = "flat";
    let collapsedCats = new Set();
    let allSlotsCollapsed = false;
    let defaultStitchDlc = false;
    let defaultAppendTags = true;

    const normalizeAsciiHyphen = (str) => String(str || "").replace(/[\u2012\u2013\u2014\u2015]/g, "-");
    const cleanDlcName = (rawPath) => {
      let name = String(rawPath || "").split(/[\\/]/).pop() || "";
      name = name.replace(/\.(nsp|nsz|xci|xcz|nup|cia|3ds|cci|cxi|zip|rar|7z|tar|gz)$/i, "");
      name = normalizeAsciiHyphen(name);
      name = name.replace(/\[[^\]]*\]/g, " ");
      name = name.replace(/\((?:DLC|UNLOCKER|UPDATE|PATCH|BASE|MOD|USA|EUR|JPN|WW|RF|RUS|ENG|JP|EN|MULTI\d*|NSP|NSZ|XCI|XCZ|NUP|CIA|3DS|ESHOP|NSW|NINTENDO\s*SWITCH|v?\d+(?:\.\d+)*|[0-9a-fA-F]{16}|\d+(?:[.,]\d+)?\s*(?:B|KB|MB|GB|TB|KiB|MiB|GiB))\)/gi, " ");
      name = name.replace(/\b0[0-9a-fA-F]{15}\b/g, " ").replace(/\b[0-9a-fA-F]{16}\b/g, " ");
      name = name.replace(/\b\d+(?:[.,]\d+)?\s*(?:B|KB|MB|GB|TB|KiB|MiB|GiB)\b/gi, " ");
      name = name.replace(/\bv\d+(?:\.\d+)*\b/gi, " ").replace(/\bver\.?\s*\d+(?:\.\d+)*\b/gi, " ");
      name = name.replace(/^(?:DLC|UNLOCKER|ADDON|ДОПОЛНЕНИЕ)\s*[-:_]\s*/i, "");
      name = name.replace(/\s+/g, " ").replace(/^[\s\-_.]+|[\s\-_.]+$/g, "");
      return name;
    };
    const collectDlcNames = (rawList, filesSubset) => {
      const seen = new Set();
      const out = [];
      const pushClean = (val) => {
        const cleaned = normalizeAsciiHyphen(val).replace(/\s+/g, " ").trim();
        if (cleaned && !seen.has(cleaned.toLowerCase())) {
          seen.add(cleaned.toLowerCase());
          out.push(cleaned);
        }
      };
      if (Array.isArray(rawList) && rawList.length) {
        rawList.forEach((n) => pushClean(cleanDlcName(n)));
      } else if (Array.isArray(filesSubset)) {
        filesSubset
          .filter((f) => String((f && f.kind) || "").toUpperCase() === "DLC")
          .forEach((f) => pushClean(cleanDlcName(f.path)));
      }
      return out;
    };
    const renderMetaBarHtml = (meta, scopeAttr) => {
      const dispVer = String(meta.displayVersion || "").trim();
      const intVer = Number(meta.internalVersion || 0);
      const intVerStr = intVer > 0 ? String(intVer) : "";
      const tid = String(meta.titleId || "").trim();
      const dlcs = Array.isArray(meta.dlcNames) ? meta.dlcNames : [];
      const copyTip = tr("btn_copy", "Копировать", "Copy");
      return `<div class="rt-meta-bar">
        <button class="rt-meta-pill" type="button" data-rt-copy="${app.esc(dispVer)}" ${dispVer ? "" : "disabled"} data-tip="${app.esc(copyTip)}">
          <span class="hv-field-label">${app.esc(tr("rt_disp_ver", "Отображаемая версия", "Display version"))}:</span>
          <span class="rt-meta-val tabular">${app.esc(dispVer || "-")}</span>
        </button>
        <button class="rt-meta-pill" type="button" data-rt-copy="${app.esc(intVerStr)}" ${intVerStr ? "" : "disabled"} data-tip="${app.esc(copyTip)}">
          <span class="hv-field-label">${app.esc(tr("rt_int_ver", "Внутренняя версия", "Internal version"))}:</span>
          <span class="rt-meta-val mono tabular">${app.esc(intVerStr || "-")}</span>
        </button>
        <button class="rt-meta-pill" type="button" data-rt-copy="${app.esc(tid)}" ${tid ? "" : "disabled"} data-tip="${app.esc(copyTip)}">
          <span class="hv-field-label">${app.esc(tr("rt_title_id", "Title ID", "Title ID"))}:</span>
          <span class="rt-meta-val mono">${app.esc(tid || "-")}</span>
        </button>
        ${dlcs.length ? `<button class="btn-3d btn-sm btn-ghost rt-copy-dlc-btn" type="button" data-rt-copy-dlc="${app.esc(scopeAttr)}" data-tip="${app.esc(tr("rt_tip_copy_dlc", "Скопировать чистый список названий DLC построчно", "Copy clean DLC names line by line"))}">${ico("copy")}<span>${app.esc(tr("rt_copy_dlc_btn", "Копировать DLC", "Copy DLC"))} (${dlcs.length})</span></button>` : ""}
      </div>`;
    };

    const RT_CAT_ORDER = ["Base", "Update", "DLC", "Mod", "Other"];
    const fileCategory = (f) => {
      const k = String((f && f.kind) || "OTHER").toUpperCase();
      if (k === "BASE") return "Base";
      if (k === "UPDATE" || k === "PATCH") return "Update";
      if (k === "DLC" || k === "UNLOCKER") return "DLC";
      if (k === "MOD") return "Mod";
      return "Other";
    };
    const normalizeExtraLinks = (raw) => {
      const map = { update: "", dlc: "", mod: "", rus: "" };
      const extra = [];
      if (Array.isArray(raw)) {
        raw.forEach((item) => {
          const u = String(item || "").trim();
          if (!u) return;
          const low = u.toLowerCase();
          if (!map.update && (low.includes("upd") || low.includes("patch"))) map.update = u;
          else if (!map.dlc && low.includes("dlc")) map.dlc = u;
          else if (!map.rus && (low.includes("rus") || low.includes("русс"))) map.rus = u;
          else if (!map.mod && low.includes("mod")) map.mod = u;
          else if (!map.update) map.update = u;
          else if (!map.dlc) map.dlc = u;
          else if (!map.mod) map.mod = u;
          else if (!map.rus) map.rus = u;
          else extra.push(u);
        });
      } else if (raw && typeof raw === "object") {
        map.update = String(raw.update || "").trim();
        map.dlc = String(raw.dlc || "").trim();
        map.mod = String(raw.mod || "").trim();
        map.rus = String(raw.rus || "").trim();
      }
      return { map, extra };
    };
    const serializeExtraLinks = (sl) => {
      const m = (sl && sl.extraLinksMap) || {};
      const rest = Array.isArray(sl && sl.extraLinksExtra) ? sl.extraLinksExtra : [];
      return [m.update, m.dlc, m.mod, m.rus, ...rest].map((x) => String(x || "").trim()).filter(Boolean);
    };
    const normalizeSlot = (raw, si) => {
      const r = raw || {};
      const rawLinks = r.extraLinks != null ? r.extraLinks : (r.ExtraLinks != null ? r.ExtraLinks : r.extra_links);
      const parsedLinks = normalizeExtraLinks(rawLinks);
      const title = r.title != null ? r.title : (r.Title != null ? r.Title : (r.titleEn != null ? r.titleEn : (r.TitleEn != null ? r.TitleEn : `Game #${si + 1}`)));
      const stitchRaw = r.stitchDlcUnlocker != null ? r.stitchDlcUnlocker : (r.StitchDlcUnlocker != null ? r.StitchDlcUnlocker : r.stitch_dlc_unlocker);
      const tagsRaw = r.appendAutoTags != null ? r.appendAutoTags : (r.AppendAutoTags != null ? r.AppendAutoTags : r.append_auto_tags);
      const rawIntVer = r.internalVersion != null ? r.internalVersion : (r.InternalVersion != null ? r.InternalVersion : r.internal_version);
      const rawDlcNames = r.dlcNames != null ? r.dlcNames : (r.DlcNames != null ? r.DlcNames : r.dlc_names);
      return {
        slotIndex: r.slotIndex != null ? r.slotIndex : (r.index != null ? r.index : (r.Index != null ? r.Index : si + 1)),
        enabled: r.enabled !== undefined ? r.enabled !== false : (r.Enabled !== undefined ? r.Enabled !== false : true),
        title: String(title || ""),
        titleEn: String(r.titleEn != null ? r.titleEn : (r.TitleEn != null ? r.TitleEn : (r.title_en != null ? r.title_en : title || ""))),
        titleRu: String(r.titleRu != null ? r.titleRu : (r.TitleRu != null ? r.TitleRu : (r.title_ru || ""))),
        publisher: String(r.publisher != null ? r.publisher : (r.Publisher || "")),
        titleId: String(r.titleId != null ? r.titleId : (r.TitleId != null ? r.TitleId : (r.title_id || ""))),
        displayVersion: String(r.displayVersion != null ? r.displayVersion : (r.DisplayVersion != null ? r.DisplayVersion : (r.display_version || r.version || ""))),
        internalVersion: Number(rawIntVer || 0),
        dlcNames: Array.isArray(rawDlcNames) ? rawDlcNames : [],
        outputFilename: String(r.outputFilename != null ? r.outputFilename : (r.OutputFilename != null ? r.OutputFilename : (r.output_filename || ""))),
        format: String(r.format != null ? r.format : (r.Format || "NSZ")).toUpperCase(),
        buildMode: String(r.buildMode != null ? r.buildMode : (r.BuildMode != null ? r.BuildMode : (r.build_mode || ""))),
        iconPath: String(r.iconPath != null ? r.iconPath : (r.IconPath != null ? r.IconPath : (r.icon_path || ""))),
        iconUrl: String(r.iconUrl != null ? r.iconUrl : (r.IconUrl || "")),
        badgePreset: String(r.badgePreset != null ? r.badgePreset : (r.BadgePreset != null ? r.BadgePreset : (r.badge_preset || ""))),
        badgeText: String(r.badgeText != null ? r.badgeText : (r.BadgeText != null ? r.BadgeText : (r.badge_text || ""))),
        audioPath: String(r.audioPath != null ? r.audioPath : (r.AudioPath != null ? r.AudioPath : (r.audio_path || ""))),
        fileIndices: Array.isArray(r.fileIndices) ? r.fileIndices : (Array.isArray(r.FileIndices) ? r.FileIndices : []),
        extraLinksMap: parsedLinks.map,
        extraLinksExtra: parsedLinks.extra,
        stitchDlcUnlocker: stitchRaw != null ? !!stitchRaw : defaultStitchDlc,
        appendAutoTags: tagsRaw != null ? !!tagsRaw : defaultAppendTags,
        collapsed: !!allSlotsCollapsed
      };
    };
    const buildSlotMapFromSlots = (slotsArr, filesArr) => {
      const map = {};
      slotsArr.forEach((sl, sIdx) => {
        (sl.fileIndices || []).forEach((fi) => { map[fi] = sIdx; });
      });
      if (!Object.keys(map).length && slotsArr.length > 1 && Array.isArray(filesArr)) {
        filesArr.forEach((f, fi) => {
          const ftid = String(f.title_id || f.titleId || "").toUpperCase();
          if (ftid.length >= 13) {
            const pref = ftid.slice(0, 13);
            const matchIdx = slotsArr.findIndex((sl) => String(sl.titleId || "").toUpperCase().startsWith(pref));
            if (matchIdx >= 0) map[fi] = matchIdx;
          }
        });
      }
      return map;
    };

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
              <div class="rt-pane-title-row">
                <span class="rt-pane-title-lbl">${ico("multi")} <span>${app.esc(app.t("rt_files_hdr"))}</span></span>
                <div class="rt-slot-actions">
                  <button class="btn-3d btn-sm btn-ghost" id="rtAddSlot" type="button" data-tip="${app.esc(tr("rt_tip_add_slot", "Добавить новый игровой слот для отдельной сборки", "Add a new game slot for separate packaging"))}">+ ${app.esc(app.t("rt_add_slot"))}</button>
                  <button class="btn-3d btn-sm btn-ghost" id="rtAutoSplit" type="button" data-tip="${app.esc(tr("rt_tip_auto_split", "Автоматически разделить файлы сборника по играм", "Automatically split multi-game pack into game slots"))}">${ico("bolt")}<span>${app.esc(tr("rt_auto_split", "Авторазделить игры", "Auto-split games"))}</span></button>
                  <button class="btn-3d btn-sm btn-ghost" id="rtToggleSlots" type="button" data-tip="${app.esc(tr("rt_tip_toggle_slots", "Свернуть или развернуть карточки слотов игр", "Collapse or expand all game slot cards"))}">${ico("collapse")}<span>${app.esc(tr("rt_collapse_slots", "Свернуть слоты", "Collapse slots"))}</span></button>
                </div>
              </div>
              <div class="rt-pane-toolbar">
                <div class="rt-tb-group">
                  <button class="btn-3d btn-sm btn-ghost" id="rtViewToggle" type="button" data-tip="${app.esc(tr("rt_tip_view_toggle", "Переключить отображение: дерево категорий или плоский список", "Switch view between category tree and flat list"))}">${ico("multi")}<span>${app.esc(tr("rt_view_tree", "Дерево категорий", "Category tree"))}</span></button>
                  <button class="btn-3d btn-sm btn-ghost" id="rtAddPc" type="button" data-tip="${app.esc(tr("rt_tip_add_pc", "Добавить локальные файлы или патчи с компьютера", "Add local files or patches from your computer"))}">${app.esc(app.t("rt_add_pc"))}</button>
                </div>
                <span class="rt-tb-sep"></span>
                <div class="rt-tb-group">
                  <button class="btn-3d btn-sm btn-ghost" id="rtSelAll" type="button" data-tip="${app.esc(tr("rt_tip_sel_all", "Выбрать все файлы в раздаче", "Select all files in release"))}">${app.esc(app.t("rt_all_files"))}</button>
                  <button class="btn-3d btn-sm btn-ghost" id="rtSelMods" type="button" data-tip="${app.esc(tr("rt_tip_sel_mods", "Выбрать только обновления, DLC и моды", "Select only updates, DLC, and mods"))}">${app.esc(app.t("rt_mods_only"))}</button>
                  <button class="btn-3d btn-sm btn-ghost" id="rtSelNone" type="button" data-tip="${app.esc(tr("rt_tip_sel_none", "Снять выделение со всех файлов", "Clear selection of all files"))}">${app.esc(app.t("rt_none_files"))}</button>
                </div>
              </div>
            </div>
            <div class="rt-pane-body" id="rtFilesBody" data-drop-role="rt_local"><div style="color:var(--muted);padding:16px;text-align:center">${app.esc(app.t("rt_select_topic"))}</div></div>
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
                <label class="check-row"><input class="storm-check" type="checkbox" id="rtDelSrc" ${s.RuTrackerDeleteSourceOnSuccess ? "checked" : ""}/><span>${app.esc(app.t("lbl_del_src"))}</span></label>
                <label class="check-row"><input class="storm-check" type="checkbox" id="rtDefaultStitchDlc"/><span>${app.esc(tr("rt_stitch_dlc", "Вшить DLC unlocker по умолчанию", "Stitch DLC unlocker by default"))}</span></label>
                <label class="check-row"><input class="storm-check" type="checkbox" id="rtDefaultAutoTags" checked/><span>${app.esc(tr("rt_auto_tags", "Добавлять авто-теги по умолчанию", "Append auto-tags by default"))}</span></label>
                <div id="rtCloudResult" class="mono selectable" style="font-size:11px;color:var(--cyan);word-break:break-all"></div>
              </div>
            </div>
          </div>
        </div>

        <div id="rtQueueWrap" style="display:flex;flex-direction:column;gap:6px;flex-shrink:0">
          <div style="display:flex;align-items:center;flex-wrap:wrap;gap:6px">
            <strong style="font-size:12px;white-space:nowrap">${ico("download")} ${app.esc(app.t("rt_queue"))}</strong>
            <div class="grow"></div>
            <button class="btn-3d btn-sm btn-emerald" id="rtKeepSeeding" type="button">${ico("refresh")}<span>${app.esc(tr("rt_keep_all_seeding", "Оставить всё на раздаче", "Keep all active queue for seeding"))}</span></button>
            <button class="btn-3d btn-sm btn-ghost" id="rtPauseAll" type="button">${ico("pause")}<span>${app.esc(app.t("btn_pause_all"))}</span></button>
            <button class="btn-3d btn-sm btn-ghost" id="rtResumeAll" type="button">${ico("play")}<span>${app.esc(app.t("btn_resume_all"))}</span></button>
            <button class="btn-3d btn-sm btn-ghost" id="rtClearDone" type="button">${ico("trash")}<span>${app.esc(app.t("rt_clear_done"))}</span></button>
          </div>
          <div class="rt-dock" id="rtTransfersDock"></div>
        </div>
      </div>`,
      {
        sizeCls: "modal-xl",
        footHtml: `<button class="btn-3d btn-ghost" id="rtFootOpen" type="button">${ico("external")}<span>${app.esc(app.t("rt_open_browser"))}</span></button>
       <button class="btn-3d btn-amber" id="rtFootMods" type="button">${ico("download")}<span>${app.esc(app.t("rt_dl_mods_bind"))}</span></button>
       <button class="btn-3d btn-primary" id="rtFootBuild" type="button">${ico("multi")}<span>${app.esc(app.t("rt_dl_build_tasks"))}</span></button>
       <button class="btn-3d btn-ghost" id="rtFootClose" type="button">${app.esc(app.t("btn_close"))}</button>`,
        iconName: "rutracker",
        resizableKey: "RuTrackerModal"
      }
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

    async function selectAndInspectTopic(topic) {
      if (!topic) return;
      selectedTopic = topic;
      selectedFileIdxs = new Set((selectedTopic.files || []).map((_, idx) => idx));
      inspectedCloud = selectedTopic.cloud_links || [];
      gameSlots = [normalizeSlot({
        slotIndex: 1,
        title: selectedTopic.game_name || selectedTopic.title || "Game #1",
        titleId: selectedTopic.title_id || "",
        displayVersion: selectedTopic.display_version || "",
        internalVersion: selectedTopic.internal_version || 0,
        dlcNames: selectedTopic.dlc_names || [],
        format: "NSZ",
        fileIndices: Array.from(selectedFileIdxs),
        enabled: true
      }, 0)];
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
        if (res.data.titleId) selectedTopic.title_id = res.data.titleId;
        if (res.data.displayVersion) selectedTopic.display_version = res.data.displayVersion;
        if (res.data.internalVersion != null) selectedTopic.internal_version = Number(res.data.internalVersion) || 0;
        if (Array.isArray(res.data.dlcNames)) selectedTopic.dlc_names = res.data.dlcNames;
        if (Array.isArray(res.data.cloudLinks)) inspectedCloud = res.data.cloudLinks;
        if (Array.isArray(res.data.slots) && res.data.slots.length) {
          gameSlots = res.data.slots.map((sl, si) => normalizeSlot(sl, si));
          fileSlotMap = buildSlotMapFromSlots(gameSlots, selectedTopic.files || []);
        } else if (gameSlots[0]) {
          gameSlots[0].titleId = selectedTopic.title_id || gameSlots[0].titleId;
          gameSlots[0].displayVersion = selectedTopic.display_version || gameSlots[0].displayVersion;
          gameSlots[0].internalVersion = selectedTopic.internal_version || gameSlots[0].internalVersion;
          if (Array.isArray(selectedTopic.dlc_names)) gameSlots[0].dlcNames = selectedTopic.dlc_names;
        }
        if (res.data.posterUrl) posterUrl = res.data.posterUrl;
        if (res.data.cfChallenge) app.toast("warn", app.t("rt_cf_check"));
      }
      renderFiles();
      renderCloud();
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
        btn.onclick = () => selectAndInspectTopic(sorted[Number(btn.dataset.rti)]);
      });
    }

    function updateRtToolbarLabels() {
      const tBtn = body.querySelector("#rtToggleSlots");
      if (tBtn) {
        const sp = tBtn.querySelector("span");
        if (sp) sp.textContent = allSlotsCollapsed
          ? tr("rt_expand_slots", "Развернуть слоты", "Expand slots")
          : tr("rt_collapse_slots", "Свернуть слоты", "Collapse slots");
      }
      const vBtn = body.querySelector("#rtViewToggle");
      if (vBtn) {
        const sp = vBtn.querySelector("span");
        if (sp) sp.textContent = fileViewMode === "tree"
          ? tr("rt_view_flat", "Плоский список", "Flat list")
          : tr("rt_view_tree", "Дерево категорий", "Category tree");
      }
    }

    function renderFiles() {
      const fb = body.querySelector("#rtFilesBody");
      updateRtToolbarLabels();
      if (!selectedTopic) {
        fb.innerHTML = `<div style="color:var(--muted);padding:16px;text-align:center">${app.esc(app.t("rt_select_topic"))}</div>`;
        return;
      }
      const files = selectedTopic.files || [];
      const fLow = fileFilterText.toLowerCase();
      const topicMeta = {
        displayVersion: selectedTopic.display_version || selectedTopic.displayVersion || "",
        internalVersion: Number(selectedTopic.internal_version != null ? selectedTopic.internal_version : (selectedTopic.internalVersion || 0)),
        titleId: selectedTopic.title_id || selectedTopic.titleId || "",
        dlcNames: collectDlcNames(selectedTopic.dlc_names || selectedTopic.dlcNames, files)
      };
      const slotDlcCache = {};
      const slotHtml = gameSlots.length ? `
        <div style="display:flex;flex-direction:column;gap:5px;padding-bottom:6px;border-bottom:1px solid var(--border)">
          <div style="font-size:11.2px;font-weight:800;color:var(--muted)">${app.esc(app.t("rt_slots_hdr"))} (${gameSlots.length})</div>
          ${gameSlots.map((sl, si) => {
            const hasCustom = !!(sl.titleEn || sl.titleRu || sl.publisher || sl.iconPath || sl.badgePreset || sl.audioPath || sl.outputFilename);
            const xm = sl.extraLinksMap || { update: "", dlc: "", mod: "", rus: "" };
            const isCol = !!sl.collapsed;
            const slotFiles = gameSlots.length === 1
              ? files
              : files.filter((_, fIdx) => (fileSlotMap[fIdx] != null ? fileSlotMap[fIdx] : 0) === si);
            const slotMeta = {
              displayVersion: sl.displayVersion || (gameSlots.length === 1 ? topicMeta.displayVersion : ""),
              internalVersion: Number(sl.internalVersion || (gameSlots.length === 1 ? topicMeta.internalVersion : 0)),
              titleId: sl.titleId || (gameSlots.length === 1 ? topicMeta.titleId : ""),
              dlcNames: collectDlcNames(sl.dlcNames, slotFiles)
            };
            slotDlcCache[String(si)] = slotMeta.dlcNames;
            return `<div class="rt-slot-card${isCol ? " rt-slot-collapsed" : ""}" style="flex-wrap:wrap">
            <button class="storm-sq-btn storm-sq-xs" data-rtslot-col="${si}" type="button" title="${app.esc(isCol ? tr("rt_expand_slots", "Развернуть", "Expand") : tr("rt_collapse_slots", "Свернуть", "Collapse"))}"><span style="display:inline-flex;transform:rotate(${isCol ? "-90deg" : "0deg"})">${ico("chev_down")}</span></button>
            <input class="storm-check" type="checkbox" data-rtslot-en="${si}" ${sl.enabled !== false ? "checked" : ""}/>
            ${sl.iconUrl ? `<img class="rt-slot-thumb" src="${app.esc(sl.iconUrl)}" alt=""/>` : ""}
            <span class="badge ${hasCustom ? "ok" : "accent"}">${app.esc(app.t("rt_slot_prefix"))} #${si + 1}${hasCustom ? " *" : ""}</span>
            <input class="storm-input" data-rtslot-title="${si}" value="${app.esc(sl.title || "")}" placeholder="${app.esc(app.t("lbl_title_en"))}" style="flex:1;min-width:140px;height:28px;font-size:11.6px"/>
            ${!isCol ? `<select class="storm-select compact" data-rtslot-fmt="${si}" style="width:74px">
              ${["NSZ", "NSP", "XCZ", "XCI"].map((f) => `<option value="${f}" ${(sl.format || "NSZ") === f ? "selected" : ""}>${f}</option>`).join("")}
            </select>
            <button class="btn-3d btn-sm btn-ghost" data-rtslot-studio="${si}" type="button" title="${app.esc(app.t("tool_studio"))}">${ico("studio")}</button>
            ${gameSlots.length > 1 ? `<button class="storm-sq-btn storm-sq-xs danger" data-rtslot-del="${si}" type="button" title="${app.esc(tr("rt_del_slot", "Удалить слот", "Remove slot"))}">${ico("trash")}</button>` : ""}
            ${renderMetaBarHtml(slotMeta, String(si))}
            <div class="rt-slot-outname-row">
              <label class="field-label hv-field-label">${app.esc(app.t("lbl_out_file") || "Имя файла")}</label>
              <textarea class="storm-input storm-textarea mono rt-slot-outname" rows="3" data-rtslot-outname="${si}" data-drop-role="filename" placeholder="${app.esc(app.t("lbl_out_file") || "Output filename")}">${app.esc(sl.outputFilename || "")}</textarea>
            </div>
            <div style="width:100%;display:flex;align-items:center;gap:12px;flex-wrap:wrap;padding-top:2px">
              <label class="check-row" style="font-size:11.2px"><input class="storm-check" type="checkbox" data-rtslot-dlc="${si}" ${sl.stitchDlcUnlocker ? "checked" : ""}/><span>${app.esc(tr("rt_stitch_dlc_short", "Вшить DLC unlocker", "Stitch DLC unlocker"))}</span></label>
              <label class="check-row" style="font-size:11.2px"><input class="storm-check" type="checkbox" data-rtslot-tags="${si}" ${sl.appendAutoTags !== false ? "checked" : ""}/><span>${app.esc(tr("rt_auto_tags_short", "Авто-теги", "Append auto-tags"))}</span></label>
            </div>` : `${gameSlots.length > 1 ? `<button class="storm-sq-btn storm-sq-xs danger" data-rtslot-del="${si}" type="button" title="${app.esc(tr("rt_del_slot", "Удалить слот", "Remove slot"))}">${ico("trash")}</button>` : ""}`}
            <div class="rt-extra-links">
              <div style="font-size:10.8px;font-weight:700;color:var(--muted)">${app.esc(tr("rt_extra_links_hdr", "Дополнительные ссылки (Mega / облако / HTTP / путь)", "Extra links (Mega / cloud / HTTP / local path)"))}</div>
              <div class="rt-extra-row"><span class="badge info" style="min-width:58px;justify-content:center">Update</span><input class="storm-input grow" data-rtslot-x="${si}:update" value="${app.esc(xm.update || "")}" placeholder="${app.esc(tr("rt_extra_upd_ph", "Ссылка на патч", "Update URL"))}" style="height:26px;font-size:11.2px"/></div>
              <div class="rt-extra-row"><span class="badge warn" style="min-width:58px;justify-content:center">DLC</span><input class="storm-input grow" data-rtslot-x="${si}:dlc" value="${app.esc(xm.dlc || "")}" placeholder="${app.esc(tr("rt_extra_dlc_ph", "Ссылка на DLC", "DLC URL"))}" style="height:26px;font-size:11.2px"/></div>
              <div class="rt-extra-row"><span class="badge ok" style="min-width:58px;justify-content:center">Mod</span><input class="storm-input grow" data-rtslot-x="${si}:mod" value="${app.esc(xm.mod || "")}" placeholder="${app.esc(tr("rt_extra_mod_ph", "Ссылка на мод", "Mod URL"))}" style="height:26px;font-size:11.2px"/></div>
              <div class="rt-extra-row"><span class="badge accent" style="min-width:58px;justify-content:center">Rus</span><input class="storm-input grow" data-rtslot-x="${si}:rus" value="${app.esc(xm.rus || "")}" placeholder="${app.esc(tr("rt_extra_rus_ph", "Ссылка на русификатор", "Russian translation URL"))}" style="height:26px;font-size:11.2px"/></div>
            </div>
          </div>`;
          }).join("")}
        </div>` : "";

      const localHtml = localFilesAdded.length ? `<div style="display:flex;flex-wrap:wrap;gap:4px">${localFilesAdded.map((p, i) => `<span class="badge ok">${app.esc(p.split(/[\\/]/).pop())} <button style="border:0;background:none;color:inherit;cursor:pointer" data-rmlocal="${i}">x</button></span>`).join("")}</div>` : "";

      const renderFileRow = (f, idx) => {
        const cls = f.kind === "BASE" ? "accent" : f.kind === "UPDATE" ? "info" : f.kind === "DLC" ? "warn" : f.kind === "MOD" ? "ok" : "";
        const assigned = fileSlotMap[idx] != null ? fileSlotMap[idx] : 0;
        return `<div class="check-row rt-file-row">
          <input class="storm-check" type="checkbox" data-rtf="${idx}" ${selectedFileIdxs.has(idx) ? "checked" : ""}/>
          <span class="badge ${cls}">${app.esc(f.kind || "FILE")}</span>
          <span style="flex:1;min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;font-size:11.4px" title="${app.esc(f.path)}">${app.esc(f.path)}</span>
          ${gameSlots.length > 1 ? `<select class="storm-select compact" data-rtf-slot="${idx}" style="width:76px">${gameSlots.map((_, si) => `<option value="${si}" ${assigned === si ? "selected" : ""}>#${si + 1}</option>`).join("")}</select>` : ""}
          <span class="tabular" style="font-size:10.8px;color:var(--muted)">${fmtBytes(f.size)}</span>
        </div>`;
      };

      const filteredEntries = files
        .map((f, idx) => ({ f, idx }))
        .filter(({ f }) => {
          if (roleFilter !== "ALL" && (f.kind || "OTHER").toUpperCase() !== roleFilter) return false;
          if (fLow && !String(f.path || "").toLowerCase().includes(fLow)) return false;
          return true;
        });

      const catBadgeCls = { Base: "accent", Update: "info", DLC: "warn", Mod: "ok", Other: "" };
      const filesContent = loadingFiles
        ? `<div style="color:var(--cyan);padding:14px;text-align:center">${app.esc(app.t("rt_fetching_files"))}</div>`
        : !files.length
          ? `<div style="color:var(--muted);padding:14px;text-align:center;font-size:12px">${app.esc(app.t("rt_files_empty"))}</div>`
          : !filteredEntries.length
            ? `<div style="color:var(--muted);padding:14px;text-align:center;font-size:12px">${app.esc(app.t("rt_no_matches"))}</div>`
            : fileViewMode === "tree"
              ? RT_CAT_ORDER.map((cat) => {
                  const items = filteredEntries.filter(({ f }) => fileCategory(f) === cat);
                  if (!items.length) return "";
                  const totalCatSize = items.reduce((acc, it) => acc + Number(it.f.size || 0), 0);
                  const isCatCol = collapsedCats.has(cat);
                  const allSel = items.every((it) => selectedFileIdxs.has(it.idx));
                  return `<div class="rt-cat-group">
                    <div class="rt-cat-hdr" data-rtcat-toggle="${cat}">
                      <div style="display:flex;align-items:center;gap:6px;min-width:0">
                        <span style="display:inline-flex;transform:rotate(${isCatCol ? "-90deg" : "0deg"})">${ico("chev_down")}</span>
                        <span class="badge ${catBadgeCls[cat] || ""}">${cat}</span>
                        <span class="tabular" style="color:var(--muted)">(${items.length})</span>
                      </div>
                      <div style="display:flex;align-items:center;gap:6px">
                        <span class="tabular" style="font-size:10.8px;color:var(--muted)">${fmtBytes(totalCatSize)}</span>
                        <button class="btn-3d btn-sm btn-ghost" data-rtcat-sel="${cat}" type="button" style="height:22px;padding:0 7px;font-size:10.6px">${app.esc(allSel ? tr("rt_none_files", "Снять", "None") : tr("rt_all_files", "Все", "All"))}</button>
                      </div>
                    </div>
                    ${!isCatCol ? items.map(({ f, idx }) => renderFileRow(f, idx)).join("") : ""}
                  </div>`;
                }).join("")
              : filteredEntries.map(({ f, idx }) => renderFileRow(f, idx)).join("");

      fb.innerHTML = `
        <div style="display:flex;flex-direction:column;gap:6px;padding-bottom:6px;border-bottom:1px solid var(--border)">
          <div style="display:flex;flex-wrap:wrap;gap:6px;align-items:center">
            <div style="flex:1;min-width:140px;font-weight:800;font-size:12.4px">${app.esc(selectedTopic.game_name || selectedTopic.title)}</div>
          </div>
          ${renderMetaBarHtml(topicMeta, "topic")}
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
          ${filesContent}
        </div>`;

      window.StormUI.syncSelects(fb);
      if (app.promoteTooltips) app.promoteTooltips(fb);
      fb.querySelectorAll("[data-rt-copy]").forEach((b) => {
        b.onclick = () => {
          const txt = b.dataset.rtCopy || "";
          if (!txt) return;
          app.ipc("copy_text", { text: txt });
          app.toast("ok", `${app.t("btn_copied")}: ${txt}`);
        };
      });
      fb.querySelectorAll("[data-rt-copy-dlc]").forEach((b) => {
        b.onclick = () => {
          const scope = b.dataset.rtCopyDlc;
          const list = scope === "topic" ? topicMeta.dlcNames : (slotDlcCache[scope] || []);
          if (!list.length) return;
          app.ipc("copy_text", { text: list.join("\n") });
          app.toast("ok", `${tr("rt_copied_dlc", "Скопировано DLC", "Copied DLC")}: ${list.length}`);
        };
      });
      fb.querySelectorAll("[data-rtrole]").forEach((b) => { b.onclick = () => { roleFilter = b.dataset.rtrole; renderFiles(); }; });
      fb.querySelectorAll("[data-rtcat-toggle]").forEach((hdr) => {
        hdr.onclick = (ev) => {
          if (ev.target && ev.target.closest("[data-rtcat-sel]")) return;
          const c = hdr.dataset.rtcatToggle;
          if (collapsedCats.has(c)) collapsedCats.delete(c); else collapsedCats.add(c);
          renderFiles();
        };
      });
      fb.querySelectorAll("[data-rtcat-sel]").forEach((b) => {
        b.onclick = (ev) => {
          ev.stopPropagation();
          const c = b.dataset.rtcatSel;
          const matching = filteredEntries.filter(({ f }) => fileCategory(f) === c);
          const allSel = matching.every((it) => selectedFileIdxs.has(it.idx));
          matching.forEach((it) => { if (allSel) selectedFileIdxs.delete(it.idx); else selectedFileIdxs.add(it.idx); });
          renderFiles();
        };
      });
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
      fb.querySelectorAll("[data-rtslot-col]").forEach((b) => {
        b.onclick = () => {
          const sl = gameSlots[Number(b.dataset.rtslotCol)];
          if (sl) { sl.collapsed = !sl.collapsed; renderFiles(); }
        };
      });
      fb.querySelectorAll("[data-rtslot-en]").forEach((cb) => { cb.onchange = () => { gameSlots[Number(cb.dataset.rtslotEn)].enabled = cb.checked; }; });
      fb.querySelectorAll("[data-rtslot-dlc]").forEach((cb) => { cb.onchange = () => { gameSlots[Number(cb.dataset.rtslotDlc)].stitchDlcUnlocker = cb.checked; }; });
      fb.querySelectorAll("[data-rtslot-tags]").forEach((cb) => { cb.onchange = () => { gameSlots[Number(cb.dataset.rtslotTags)].appendAutoTags = cb.checked; }; });
      fb.querySelectorAll("[data-rtslot-x]").forEach((inp) => {
        inp.oninput = () => {
          const [siStr, kind] = inp.dataset.rtslotX.split(":");
          const sl = gameSlots[Number(siStr)];
          if (!sl) return;
          if (!sl.extraLinksMap) sl.extraLinksMap = { update: "", dlc: "", mod: "", rus: "" };
          sl.extraLinksMap[kind] = inp.value;
        };
      });
      fb.querySelectorAll("[data-rtslot-title]").forEach((inp) => { inp.oninput = () => { const sl = gameSlots[Number(inp.dataset.rtslotTitle)]; sl.title = inp.value; sl.titleEn = inp.value; }; });
      fb.querySelectorAll("[data-rtslot-outname]").forEach((inp) => {
        inp.oninput = () => {
          const clean = String(inp.value || "").replace(/[\r\n]+/g, " ");
          if (clean !== inp.value) inp.value = clean;
          gameSlots[Number(inp.dataset.rtslotOutname)].outputFilename = clean;
        };
      });
      fb.querySelectorAll("[data-rtslot-fmt]").forEach((sel) => { sel.onchange = () => { gameSlots[Number(sel.dataset.rtslotFmt)].format = sel.value; }; });
      fb.querySelectorAll("[data-rtslot-del]").forEach((btn) => {
        btn.onclick = () => {
          if (gameSlots.length <= 1) return;
          const delIdx = Number(btn.dataset.rtslotDel);
          gameSlots.splice(delIdx, 1);
          gameSlots.forEach((sl, idx) => { sl.slotIndex = idx + 1; });
          const nextMap = {};
          Object.keys(fileSlotMap).forEach((k) => {
            const v = Number(fileSlotMap[k]);
            if (v === delIdx) nextMap[k] = 0;
            else if (v > delIdx) nextMap[k] = v - 1;
            else nextMap[k] = v;
          });
          fileSlotMap = nextMap;
          renderFiles();
        };
      });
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

    window.StormModals.handleRuTrackerLocalDrop = (paths) => {
      if (!Array.isArray(paths) || !paths.length) return false;
      const bd = document.getElementById("modalBackdrop");
      if (!bd || bd.classList.contains("hidden") || !document.getElementById("rtFilesBody")) return false;
      paths.forEach((p) => { if (p && !localFilesAdded.includes(p)) localFilesAdded.push(p); });
      renderFiles();
      app.toast("ok", `+${paths.length}`);
      return true;
    };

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
          gameSlots = [normalizeSlot({ slotIndex: 1, title: selectedTopic.game_name, format: "NSZ", fileIndices: Array.from(selectedFileIdxs), enabled: true }, 0)];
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
      gameSlots.push(normalizeSlot({ slotIndex: gameSlots.length + 1, title: `${app.t("rt_slot_prefix")} #${gameSlots.length + 1}`, format: "NSZ", fileIndices: [], enabled: true }, gameSlots.length));
      renderFiles();
    };
    body.querySelector("#rtAutoSplit").onclick = async () => {
      if (!selectedTopic) return;
      const r = await app.ipc("rt_auto_split_slots", {
        topicTitle: selectedTopic.title || selectedTopic.game_name || "",
        files: selectedTopic.files || []
      });
      if (r.ok && r.data && Array.isArray(r.data.slots) && r.data.slots.length) {
        allSlotsCollapsed = false;
        gameSlots = r.data.slots.map((sl, si) => normalizeSlot(sl, si));
        fileSlotMap = buildSlotMapFromSlots(gameSlots, selectedTopic.files || []);
        renderFiles();
        app.toast("ok", `${tr("rt_slots_split_ok", "Слотов создано", "Slots created")}: ${gameSlots.length}`);
      } else {
        app.toast("err", (r && r.error) || tr("rt_no_matches", "Нет совпадений", "No matches"));
      }
    };
    body.querySelector("#rtToggleSlots").onclick = () => {
      allSlotsCollapsed = !allSlotsCollapsed;
      gameSlots.forEach((sl) => { sl.collapsed = allSlotsCollapsed; });
      renderFiles();
    };
    body.querySelector("#rtViewToggle").onclick = () => {
      fileViewMode = fileViewMode === "tree" ? "flat" : "tree";
      renderFiles();
    };
    body.querySelector("#rtDelSrc").onchange = async (e) => {
      const checked = !!e.target.checked;
      const ns = Object.assign({}, app.state.settings, { RuTrackerDeleteSourceOnSuccess: checked });
      app.state.settings = ns;
      await app.ipc("save_settings", ns);
    };
    body.querySelector("#rtDefaultStitchDlc").onchange = (e) => {
      defaultStitchDlc = !!e.target.checked;
      gameSlots.forEach((sl) => { sl.stitchDlcUnlocker = defaultStitchDlc; });
      renderFiles();
    };
    body.querySelector("#rtDefaultAutoTags").onchange = (e) => {
      defaultAppendTags = !!e.target.checked;
      gameSlots.forEach((sl) => { sl.appendAutoTags = defaultAppendTags; });
      renderFiles();
    };
    body.querySelector("#rtKeepSeeding").onclick = async () => {
      const r = await app.ipc("rt_keep_all_seeding", {});
      if (r.ok && r.data) {
        if (app.state.settings) app.state.settings.RuTrackerAutoSeed = !!r.data.autoSeed;
        app.toast("ok", `${tr("rt_keep_seed_ok", "Оставлено на раздаче", "Kept for seeding")}: ${r.data.count || 0}`);
      } else {
        app.toast("err", (r && r.error) || "Error");
      }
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
          audioPath: sl.audioPath || "",
          extraLinks: serializeExtraLinks(sl),
          stitchDlcUnlocker: !!sl.stitchDlcUnlocker,
          appendAutoTags: sl.appendAutoTags !== false
        })),
        fileSlotMap: slotMapObj,
        localPaths: localFilesAdded,
        deleteSource: body.querySelector("#rtDelSrc").checked
      });
      if (r.ok) app.toast("ok", app.t("rt_dl_build_tasks"));
      else app.toast("err", r.error || "Download failed");
    };

    renderCloud();
    await doSearch(false);
    if (initialTopicId) {
      const match = hits.find((t) => String(t.topic_id) === initialTopicId) || {
        topic_id: initialTopicId,
        info_hash: "",
        title: initialQuery || initialTopicId,
        game_name: initialQuery || initialTopicId,
        files: [],
        cloud_links: []
      };
      if (!hits.some((t) => String(t.topic_id) === initialTopicId)) {
        hits.unshift(match);
      }
      await selectAndInspectTopic(match);
    }
  }

  // ==================== 2. VIRTUAL ROMFS AND EXEFS INSPECTOR ====================
  function openInspector(initialPath) {
    const app = window.STORM_APP;
    let treeData = null;
    let activeEntry = "";
    let activeInner = "";
    let destDir = "";
    let activeSection = "ALL";
    let pendingExtractMode = "single";

    const body = openModal(
      app.t("tool_inspector"),
      `<div style="display:flex;flex-direction:column;gap:10px;height:100%;min-height:0">
        <div class="field-row" style="flex-wrap:wrap">
          <input class="storm-input grow" id="inspPath" value="${app.esc(initialPath || "")}" placeholder="${app.esc(app.t("insp_ph"))}"/>
          <button class="btn-3d btn-ghost" id="inspPick" type="button">${ico("folder")}<span>${app.esc(app.t("btn_browse"))}</span></button>
          <button class="btn-3d btn-primary" id="inspGo" type="button">${ico("inspector")}<span>${app.esc(app.t("insp_go"))}</span></button>
          <button class="btn-3d btn-amber" id="inspDec3ds" type="button">${ico("unlock")}<span>${app.esc(app.t("btn_dec_3ds") || "Decrypt 3DS")}</span></button>
        </div>
        <div class="field-row" style="flex-wrap:wrap;gap:6px">
          <div class="pill-bar" id="inspSectionPills">
            ${[
              ["ALL", app.t("flt_all")],
              ["Control", "Control"],
              ["Container", "Container"],
              ["RomFS", "RomFS"],
              ["ExeFS", "ExeFS"]
            ].map(([val, lbl]) => `<button class="filter-pill ${val === "ALL" ? "active" : ""}" data-insp-sec="${val}" type="button">${app.esc(lbl)}</button>`).join("")}
          </div>
          <input class="storm-input grow" id="inspFilter" placeholder="${app.esc(app.t("search_ph"))}" style="min-width:140px"/>
          <button class="btn-3d btn-sm btn-emerald" id="inspExtractFiltered" type="button" disabled>${ico("download")}<span>${app.esc(tr("insp_extract_filtered", "Извлечь всё по фильтру", "Extract all filtered"))}</span></button>
          <span class="badge accent" id="inspMeta">NSP / XCI / NUP / 3DS</span>
        </div>
        <div id="inspDestRow" class="hidden" style="display:flex;align-items:center;gap:6px;flex-wrap:wrap">
          <span class="badge info mono" id="inspDestPill" style="max-width:100%;overflow:hidden;text-overflow:ellipsis"></span>
          <button class="btn-3d btn-sm btn-ghost" id="inspClearDest" type="button">${app.esc(app.t("btn_clear"))}</button>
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

    const updateDestUi = () => {
      const row = body.querySelector("#inspDestRow");
      const pill = body.querySelector("#inspDestPill");
      if (!row || !pill) return;
      if (destDir) {
        row.classList.remove("hidden");
        pill.textContent = destDir;
        pill.title = destDir;
      } else {
        row.classList.add("hidden");
        pill.textContent = "";
      }
    };

    activePickerCallback = (mode, paths) => {
      if (mode === "inspector" && paths[0]) {
        body.querySelector("#inspPath").value = paths[0];
        inspect();
      } else if (mode === "extract_dest" && paths[0]) {
        destDir = paths[0];
        updateDestUi();
        if (pendingExtractMode === "filtered") doExtractFiltered();
        else doExtract();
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
    async function doExtractFiltered() {
      const fp = body.querySelector("#inspPath").value.trim();
      if (!fp || !destDir) return;
      const query = body.querySelector("#inspFilter").value.trim();
      const section = activeSection === "ALL" ? "" : activeSection;
      const r = await app.ipc("extract_filtered_virtual_files", { path: fp, destDir, section, query });
      if (r.ok && r.data) {
        const cnt = Number(r.data.extractedCount || 0);
        const errs = Array.isArray(r.data.errors) ? r.data.errors : [];
        app.toast(cnt > 0 || !errs.length ? "ok" : "warn", `${tr("insp_extracted_cnt", "Извлечено файлов", "Extracted files")}: ${cnt} -> ${r.data.destDir || destDir}`);
        if (errs.length) app.toast("warn", `${tr("insp_extract_errs", "Ошибок при извлечении", "Extraction errors")}: ${errs.length} (${errs[0]})`);
      } else {
        app.toast("err", (r && r.error) || "Error");
      }
    }

    function renderTree() {
      const wrap = body.querySelector("#inspTree");
      if (!treeData) return;
      const q = body.querySelector("#inspFilter").value.toLowerCase();
      const sec = activeSection;
      const rows = [];
      (treeData.entries || []).forEach((e) => {
        if ((!q || String(e.name || "").toLowerCase().includes(q)) && (sec === "ALL" || sec === "Container")) {
          rows.push(`<div class="insp-item ${activeEntry === e.name && !activeInner ? "active" : ""}" data-en="${app.esc(e.name)}" data-in="">
            <span class="mono" style="overflow:hidden;text-overflow:ellipsis;white-space:nowrap">${ico("chip")} ${app.esc(e.name)}</span>
            <span class="badge info">${app.esc(e.type || "Container")} · ${fmtBytes(e.size)}</span>
          </div>`);
        }
        (e.files || []).forEach((f) => {
          if (sec !== "ALL" && String(f.section || "").toLowerCase() !== sec.toLowerCase()) return;
          if (q && !String(f.path || "").toLowerCase().includes(q)) return;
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
      body.querySelector("#inspExtractFiltered").disabled = false;
      renderTree();
    }

    body.querySelector("#inspPick").onclick = () => app.ipc("pick_files", { mode: "inspector" });
    body.querySelector("#inspGo").onclick = inspect;
    body.querySelector("#inspFilter").oninput = renderTree;
    body.querySelectorAll("[data-insp-sec]").forEach((b) => {
      b.onclick = () => {
        activeSection = b.dataset.inspSec;
        body.querySelectorAll("[data-insp-sec]").forEach((x) => x.classList.toggle("active", x === b));
        renderTree();
      };
    });
    body.querySelector("#inspExtract").onclick = () => {
      pendingExtractMode = "single";
      if (destDir) doExtract();
      else app.ipc("pick_folder", { target: "extract_dest" });
    };
    body.querySelector("#inspExtractFiltered").onclick = () => {
      if (!treeData) return;
      pendingExtractMode = "filtered";
      if (destDir) doExtractFiltered();
      else app.ipc("pick_folder", { target: "extract_dest" });
    };
    body.querySelector("#inspClearDest").onclick = () => { destDir = ""; updateDestUi(); };
    if (initialPath) inspect();
  }

  // ==================== 3. NACP / SMDH AND VISUAL ICON BADGE STUDIO ====================
  function openControlStudio(initialPath, initialEn, initialRu, initialPub) {
    const app = window.STORM_APP;
    const MULTI_BADGES = ["RUS", "MOD", "60FPS", "UPD", "DLC", "CHEATS"];
    const badgeColor = (lbl) => {
      const t = String(lbl || "").toUpperCase();
      if (t.includes("RUS") || t === "RU") return "rgba(22, 163, 74, 0.92)";
      if (t.includes("60") || t.includes("FPS")) return "rgba(14, 165, 233, 0.92)";
      if (t.includes("DLC")) return "rgba(139, 92, 246, 0.92)";
      if (t.includes("UPD")) return "rgba(20, 184, 166, 0.92)";
      if (t.includes("CHEAT")) return "rgba(236, 72, 153, 0.92)";
      if (t.includes("MOD")) return "rgba(245, 158, 11, 0.92)";
      if (t.includes("EXEFS") || t.includes("PATCH") || t.includes("HD") || t.includes("4K")) return "rgba(99, 102, 241, 0.92)";
      return "rgba(245, 158, 11, 0.92)";
    };
    const isCornerToken = (tok) => ["tl", "tr", "bl", "br", "bottom"].includes(String(tok || "").toLowerCase());

    const body = openModal(
      app.t("tool_studio"),
      `<div style="display:flex;gap:14px;flex-wrap:wrap;align-items:flex-start">
        <div style="width:140px;display:flex;flex-direction:column;align-items:center;gap:6px;flex-shrink:0">
          <div id="csPreviewBox" style="width:136px;height:136px;border-radius:14px;border:1px solid var(--border);background:var(--bg-2);display:flex;align-items:center;justify-content:center;position:relative;overflow:hidden">
            <canvas id="csPreviewCanvas" width="256" height="256" style="width:136px;height:136px;display:block"></canvas>
            <img id="csPreviewImg" src="" alt="" style="display:none"/>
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
            <label class="field-label">${app.esc(tr("cs_mod_romfs", "Имя мода RomFS", "Mod name (RomFS)"))}</label>
            <input class="storm-input" id="csModRomFs" placeholder="${app.esc(tr("cs_mod_romfs_ph", "Например: Russian Mod", "e.g. Russian Mod"))}"/>
          </div>
          <div class="field-block">
            <label class="field-label">${app.esc(tr("cs_mod_exefs", "Имя мода ExeFS", "Mod name (ExeFS)"))}</label>
            <input class="storm-input" id="csModExeFs" placeholder="${app.esc(tr("cs_mod_exefs_ph", "Например: 60FPS Patch", "e.g. 60FPS Patch"))}"/>
          </div>
          <div class="field-block">
            <label class="field-label">${app.esc(app.t("cs_icon"))}</label>
            <div class="field-row"><input class="storm-input" id="csIcon"/><button class="btn-3d btn-sm btn-ghost" id="csPickIcon" type="button">${ico("image")}</button></div>
          </div>
          <div class="field-block">
            <label class="field-label">${app.esc(app.t("cs_audio"))}</label>
            <div class="field-row"><input class="storm-input" id="csAudio"/><button class="btn-3d btn-sm btn-ghost" id="csPickAudio" type="button">${ico("audio")}</button></div>
          </div>
          <div class="field-block span-2">
            <label class="field-label">${app.esc(tr("cs_multi_badges", "Комбинируемые бейджи на иконке", "Combinable icon badges"))}</label>
            <div class="badge-multi-grid" id="csBadgeGrid">
              ${MULTI_BADGES.map((b) => `<label class="badge-chk-pill"><input class="storm-check cs-badge-chk" type="checkbox" value="${b}"/><span>${b}</span></label>`).join("")}
            </div>
          </div>
          <div class="field-block">
            <label class="field-label">${app.esc(app.t("cs_badge"))}</label>
            <input class="storm-input" id="csBadge" placeholder="${app.esc(tr("cs_badge_custom_ph", "Свой текст: HD, 4K, ENG", "Custom text: HD, 4K, ENG"))}"/>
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

    const canvas = body.querySelector("#csPreviewCanvas");
    const img = body.querySelector("#csPreviewImg");

    const collectBadges = () => {
      const seen = new Set();
      const labels = [];
      const addTok = (tok) => {
        const clean = String(tok || "").trim();
        if (!clean) return;
        if (isCornerToken(clean) || clean.toLowerCase() === "none") return;
        const up = clean.toUpperCase();
        if (!seen.has(up)) { seen.add(up); labels.push(up); }
      };
      body.querySelectorAll(".cs-badge-chk:checked").forEach((c) => addTok(c.value));
      String(body.querySelector("#csBadge").value || "").split(/[,;]/).forEach(addTok);
      const mr = (body.querySelector("#csModRomFs").value || "").trim();
      const me = (body.querySelector("#csModExeFs").value || "").trim();
      if (mr) addTok("MOD");
      if (me) addTok(me.toLowerCase().includes("60") ? "60FPS" : "EXEFS");
      return labels;
    };

    const renderBadgePreview = () => {
      if (!canvas) return;
      const ctx = canvas.getContext("2d");
      if (!ctx) return;
      const W = canvas.width;
      const H = canvas.height;
      ctx.clearRect(0, 0, W, H);
      if (img && img.complete && img.naturalWidth > 0) {
        ctx.drawImage(img, 0, 0, W, H);
      } else {
        const grad = ctx.createLinearGradient(0, 0, W, H);
        grad.addColorStop(0, "#1e293b");
        grad.addColorStop(1, "#0f172a");
        ctx.fillStyle = grad;
        ctx.fillRect(0, 0, W, H);
        ctx.strokeStyle = "rgba(148, 163, 184, 0.35)";
        ctx.lineWidth = 4;
        ctx.strokeRect(18, 18, W - 36, H - 36);
        ctx.fillStyle = "rgba(148, 163, 184, 0.65)";
        ctx.font = "700 22px sans-serif";
        ctx.textAlign = "center";
        ctx.textBaseline = "middle";
        ctx.fillText("ICON", W / 2, H / 2);
      }
      const labels = collectBadges();
      if (!labels.length) return;
      const pos = body.querySelector("#csBadgePos").value || "bottom";
      const pad = 10;
      const gap = 6;
      const pillH = labels.length > 6 ? 26 : 30;
      const fontSize = labels.length > 6 ? 14 : 16;
      ctx.font = `800 ${fontSize}px sans-serif`;
      const items = labels.map((lbl) => ({
        lbl,
        w: Math.max(44, Math.min(W - pad * 2, Math.ceil(ctx.measureText(lbl).width) + 18))
      }));

      // Wrap badges into rows matching icon width
      const rows = [];
      let curRow = [];
      let curW = 0;
      items.forEach((it) => {
        const nextW = curRow.length ? curW + gap + it.w : it.w;
        if (curRow.length && nextW > W - pad * 2) {
          rows.push({ items: curRow, w: curW });
          curRow = [it];
          curW = it.w;
        } else {
          curRow.push(it);
          curW = nextW;
        }
      });
      if (curRow.length) rows.push({ items: curRow, w: curW });

      const isTop = pos.startsWith("t");
      rows.forEach((row, rIdx) => {
        const by = isTop
          ? pad + rIdx * (pillH + gap)
          : H - pad - pillH - (rows.length - 1 - rIdx) * (pillH + gap);
        let bx = pos === "bottom"
          ? Math.round((W - row.w) / 2)
          : (pos.endsWith("l") ? pad : W - pad - row.w);
        row.items.forEach((it) => {
          const rx = bx;
          const ry = by;
          const rw = it.w;
          const rh = pillH;
          ctx.fillStyle = badgeColor(it.lbl);
          ctx.beginPath();
          if (ctx.roundRect) ctx.roundRect(rx, ry, rw, rh, 6);
          else ctx.rect(rx, ry, rw, rh);
          ctx.fill();
          ctx.strokeStyle = "rgba(255, 255, 255, 0.88)";
          ctx.lineWidth = 2;
          ctx.stroke();
          ctx.fillStyle = "#ffffff";
          ctx.font = `800 ${fontSize}px sans-serif`;
          ctx.textAlign = "center";
          ctx.textBaseline = "middle";
          ctx.fillText(it.lbl, rx + rw / 2, ry + rh / 2 + 1);
          bx += rw + gap;
        });
      });
    };

    const loadMeta = async (fp) => {
      if (!fp) return;
      const r = await app.ipc("read_control_metadata", { path: fp });
      if (r.ok && r.data) {
        const d = r.data;
        if (!body.querySelector("#csEn").value && d.titleEn) body.querySelector("#csEn").value = d.titleEn;
        if (!body.querySelector("#csRu").value && d.titleRu) body.querySelector("#csRu").value = d.titleRu;
        if (!body.querySelector("#csPub").value && d.publisher) body.querySelector("#csPub").value = d.publisher;
        if (d.iconDataUrl) {
          img.onload = renderBadgePreview;
          img.src = d.iconDataUrl;
        }
        body.querySelector("#csMetaInfo").textContent = `${d.format || ""} ${d.titleId || ""} ${d.displayVersion || ""}`.trim();
        renderBadgePreview();
      }
    };

    body.querySelectorAll(".cs-badge-chk").forEach((chk) => {
      chk.addEventListener("change", () => {
        const pill = chk.closest(".badge-chk-pill");
        if (pill) pill.classList.toggle("active", chk.checked);
        renderBadgePreview();
      });
    });
    body.querySelector("#csBadge").addEventListener("input", renderBadgePreview);
    body.querySelector("#csBadgePos").addEventListener("change", renderBadgePreview);
    body.querySelector("#csModRomFs").addEventListener("input", renderBadgePreview);
    body.querySelector("#csModExeFs").addEventListener("input", renderBadgePreview);
    body.querySelector("#csReadMeta").onclick = () => {
      body.querySelector("#csEn").value = "";
      body.querySelector("#csRu").value = "";
      body.querySelector("#csPub").value = "";
      loadMeta(body.querySelector("#csIn").value.trim());
    };
    renderBadgePreview();
    if (initialPath) setTimeout(() => loadMeta(initialPath), 50);

    activePickerCallback = (mode, paths) => {
      if (mode === "control_in" && paths[0]) { body.querySelector("#csIn").value = paths[0]; body.querySelector("#csOut").value = paths[0]; }
      if (mode === "icon" && paths[0]) body.querySelector("#csIcon").value = paths[0];
      if (mode === "audio" && paths[0]) body.querySelector("#csAudio").value = paths[0];
    };
    body.querySelector("#csPickIn").onclick = () => app.ipc("pick_files", { mode: "control_in" });
    body.querySelector("#csPickIcon").onclick = () => app.ipc("pick_files", { mode: "icon" });
    body.querySelector("#csPickAudio").onclick = () => app.ipc("pick_files", { mode: "audio" });
    document.getElementById("csClose").onclick = closeModal;
    document.getElementById("csApply").onclick = async () => {
      const checkedBadges = Array.from(body.querySelectorAll(".cs-badge-chk:checked")).map((c) => c.value);
      const customBadge = body.querySelector("#csBadge").value.trim();
      const badgePos = body.querySelector("#csBadgePos").value || "bottom";
      const badgesCsv = checkedBadges.join(",");
      const badgesWithPos = checkedBadges.length && badgePos !== "br" ? `${badgePos},${badgesCsv}` : badgesCsv;
      const badgePreset = checkedBadges.length ? `${badgePos},${badgesCsv}` : badgePos;
      const modNameRomFs = body.querySelector("#csModRomFs").value.trim();
      const modNameExeFs = body.querySelector("#csModExeFs").value.trim();
      const r = await app.ipc("patch_control_inplace", {
        inputPath: body.querySelector("#csIn").value.trim(),
        outputPath: body.querySelector("#csOut").value.trim(),
        titleEn: body.querySelector("#csEn").value.trim(),
        titleRu: body.querySelector("#csRu").value.trim(),
        publisher: body.querySelector("#csPub").value.trim(),
        iconPath: body.querySelector("#csIcon").value.trim(),
        badges: badgesWithPos,
        badgePreset,
        badgeText: customBadge,
        badgePos,
        modNameRomFs,
        modNameExeFs,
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
          <div class="cat-progress-bar hidden" id="sndCopyProgWrap">
            <span id="sndCopyProgText" class="tabular" style="font-size:11.5px;font-weight:700"></span>
            <div class="prog-track grow"><div class="prog-fill info" id="sndCopyProgFill" style="width:0%"></div></div>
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

    window.StormModals.handleRuTrackerLocalDrop = (paths) => {
      if (!Array.isArray(paths) || !paths.length) return false;
      const bd = document.getElementById("modalBackdrop");
      if (!bd || bd.classList.contains("hidden") || !document.getElementById("rtFilesBody")) return false;
      paths.forEach((p) => { if (p && !localFilesAdded.includes(p)) localFilesAdded.push(p); });
      renderFiles();
      app.toast("ok", `+${paths.length}`);
      return true;
    };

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
      const r = await app.ipc("dbi_usb_install", { paths, target: tgt });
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
      const host = body.querySelector("#ftpHost").value.trim();
      const port = Number(body.querySelector("#ftpPort").value || 5000);
      const baseRemote = body.querySelector("#ftpRemote").value.trim();
      let sent = 0;
      for (const lp of paths) {
        const fname = lp.split(/[\\/]/).pop() || "game.nsp";
        const remotePath = baseRemote.endsWith("/") ? `${baseRemote}${fname}` : (paths.length > 1 ? `${baseRemote}/${fname}` : baseRemote);
        const r = await app.ipc("ftp_upload", { host, port, remotePath, localPath: lp });
        if (!r.ok) { app.toast("err", r.error || "FTP error"); return; }
        sent += 1;
      }
      app.toast("ok", `${app.t("st_completed")} (${sent})`);
    };
    document.getElementById("sndClose").onclick = closeModal;
  }

  // ==================== 5. LIBRARY AUDITOR ====================
  async function openAuditor() {
    const app = window.STORM_APP;
    let auditFolder = "";
    let findings = [];
    let lastQuickSummary = null;

    const body = openModal(
      app.t("tool_auditor"),
      `<div id="audShell" style="display:flex;flex-direction:column;gap:10px;min-height:260px">
        <div class="field-row" style="flex-wrap:wrap;gap:6px;align-items:center">
          <button class="btn-3d btn-sm btn-ghost" id="audBrowseFolder" type="button">${ico("folder")}<span>${app.esc(tr("aud_browse_folder", "Выбрать папку", "Browse folder"))}</span></button>
          <span class="badge info mono hidden" id="audFolderPill" style="max-width:340px;overflow:hidden;text-overflow:ellipsis"></span>
          <button class="btn-3d btn-sm btn-ghost hidden" id="audClearFolder" type="button">${app.esc(app.t("btn_clear"))}</button>
          <div class="grow"></div>
          <button class="btn-3d btn-sm btn-amber" id="audQuickTrim" type="button">${ico("bolt")}<span>${app.esc(tr("aud_quick_trim", "Быстрый Trim и расшифровка", "Quick Trim and Decrypt"))}</span></button>
          <button class="btn-3d btn-sm btn-ghost" id="audRescan" type="button">${ico("refresh")}<span>${app.esc(tr("aud_rescan", "Повторить скан", "Rescan"))}</span></button>
        </div>
        <div id="audQuickBanner" class="hidden"></div>
        <div id="audBody" style="display:flex;flex-direction:column;gap:10px;min-height:180px">
          <div style="color:var(--muted);padding:20px;text-align:center">${app.esc(app.t("aud_scanning"))}</div>
        </div>
      </div>`,
      "modal-xl",
      `<button class="btn-3d btn-primary" id="audEnqueue" type="button">${ico("play")}<span>${app.esc(app.t("aud_enqueue"))}</span></button>
       <button class="btn-3d btn-danger" id="audDelOld" type="button">${ico("trash")}<span>${app.esc(app.t("aud_del_old") || "Delete old patches")}</span></button>
       <button class="btn-3d btn-ghost" id="audExport" type="button">${ico("download")}<span>${app.esc(app.t("aud_export"))}</span></button>
       <button class="btn-3d btn-ghost" id="audClose" type="button">${app.esc(app.t("btn_close"))}</button>`,
      "auditor"
    );
    document.getElementById("audClose").onclick = closeModal;

    const catMap = {
      Encrypted3ds: "aud_enc_3ds",
      UntrimmedCartridge: "aud_untrimmed",
      UncompressedContainer: "aud_uncomp",
      SupersededUpdate: "aud_old_upd",
      UnmergedSet: "aud_unmerged",
    };

    const updateFolderPill = () => {
      const pill = body.querySelector("#audFolderPill");
      const clr = body.querySelector("#audClearFolder");
      if (auditFolder) {
        pill.textContent = auditFolder;
        pill.title = auditFolder;
        pill.classList.remove("hidden");
        clr.classList.remove("hidden");
      } else {
        pill.textContent = "";
        pill.classList.add("hidden");
        clr.classList.add("hidden");
      }
    };

    const renderQuickBanner = () => {
      const bn = body.querySelector("#audQuickBanner");
      if (!lastQuickSummary) { bn.classList.add("hidden"); bn.innerHTML = ""; return; }
      const d = lastQuickSummary;
      const errs = Array.isArray(d.errors) ? d.errors : [];
      bn.classList.remove("hidden");
      bn.innerHTML = `<div class="setting-section" style="border-color:${d.failed ? "var(--amber)" : "var(--emerald)"}">
        <div style="display:flex;flex-wrap:wrap;gap:8px;align-items:center">
          <span class="badge ok">${app.esc(tr("aud_trimmed_lbl", "Обрезано", "Trimmed"))}: ${Number(d.trimmed || 0)}</span>
          <span class="badge info">${app.esc(tr("aud_decrypted_lbl", "Расшифровано", "Decrypted"))}: ${Number(d.decrypted || 0)}</span>
          <span class="badge ${d.failed ? "err" : ""}">${app.esc(tr("aud_failed_lbl", "Ошибок", "Failed"))}: ${Number(d.failed || 0)}</span>
        </div>
        ${errs.length ? `<div class="mono" style="font-size:11px;color:var(--rose);margin-top:4px;word-break:break-all">${errs.slice(0, 4).map((e) => app.esc(e)).join("<br/>")}${errs.length > 4 ? `<br/>+${errs.length - 4}` : ""}</div>` : ""}
      </div>`;
    };

    async function runAudit() {
      const wrap = body.querySelector("#audBody");
      wrap.innerHTML = `<div style="color:var(--muted);padding:20px;text-align:center">${app.esc(app.t("aud_scanning"))}</div>`;
      const payload = auditFolder ? { folder: auditFolder } : {};
      const r = await app.ipc("audit_library", payload);
      findings = (r.ok && Array.isArray(r.data)) ? r.data : [];
      const totalSave = findings.reduce((s, f) => s + (f.est_savings || 0), 0);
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
    }

    activePickerCallback = (mode, paths) => {
      if (mode === "audit_folder" && paths[0]) {
        auditFolder = paths[0];
        updateFolderPill();
        lastQuickSummary = null;
        renderQuickBanner();
        runAudit();
      }
    };
    body.querySelector("#audBrowseFolder").onclick = () => app.ipc("pick_folder", { target: "audit_folder" });
    body.querySelector("#audClearFolder").onclick = () => {
      auditFolder = "";
      updateFolderPill();
      lastQuickSummary = null;
      renderQuickBanner();
      runAudit();
    };
    body.querySelector("#audRescan").onclick = runAudit;
    body.querySelector("#audQuickTrim").onclick = async () => {
      const checked = Array.from(body.querySelectorAll(".aud-cb:checked")).map((c) => c.dataset.ap);
      const totalCbs = body.querySelectorAll(".aud-cb").length;
      const args = (checked.length && checked.length < totalCbs) ? { paths: checked } : {};
      const btn = body.querySelector("#audQuickTrim");
      btn.disabled = true;
      const rr = await app.ipc("quick_trim_and_decrypt", args);
      btn.disabled = false;
      if (rr.ok && rr.data) {
        lastQuickSummary = rr.data;
        renderQuickBanner();
        const msg = `${tr("aud_trimmed_lbl", "Обрезано", "Trimmed")}: ${rr.data.trimmed || 0}, ${tr("aud_decrypted_lbl", "Расшифровано", "Decrypted")}: ${rr.data.decrypted || 0}, ${tr("aud_failed_lbl", "Ошибок", "Failed")}: ${rr.data.failed || 0}`;
        app.toast(rr.data.failed ? "warn" : "ok", msg);
        await runAudit();
      } else {
        app.toast("err", (rr && rr.error) || "Error");
      }
    };
    document.getElementById("audEnqueue").onclick = async () => {
      const paths = Array.from(body.querySelectorAll(".aud-cb:checked")).map((c) => c.dataset.ap);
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
      if (rr.ok) { app.toast("ok", `${rr.data.deleted} (${fmtBytes(rr.data.freedBytes)})`); await runAudit(); }
      else app.toast("err", rr.error);
    };
    document.getElementById("audExport").onclick = async () => {
      const rr = await app.ipc("export_audit_report");
      if (rr.ok) app.toast("ok", rr.data.path || "OK");
    };
    await runAudit();
  }

  // ==================== 6. MULTI-CARTRIDGE XCI / XCZ ====================
  function openMultiCart() {
    const app = window.STORM_APP;
    let mcFormat = "xci";
    const body = openModal(
      app.t("tool_multicart"),
      `<div style="display:flex;flex-direction:column;gap:10px">
        <div class="field-block"><label class="field-label">${app.esc(app.t("mc_inputs"))}</label><textarea class="storm-textarea mono" id="mcPaths" rows="6"></textarea></div>
        <div class="field-row" style="flex-wrap:wrap;gap:6px;align-items:center">
          <button class="btn-3d btn-sm btn-ghost" id="mcPick" type="button">${ico("add_file")}<span>${app.esc(app.t("btn_add_files"))}</span></button>
          <button class="btn-3d btn-sm btn-ghost" id="mcClear" type="button">${ico("trash")}<span>${app.esc(tr("btn_clear", "Очистить файлы", "Clear files"))}</span></button>
          <div class="grow"></div>
          <div class="pill-bar" id="mcFmtBar">
            <button class="filter-pill active" data-mcfmt="xci" type="button">XCI</button>
            <button class="filter-pill" data-mcfmt="xcz" type="button">XCZ</button>
          </div>
        </div>
        <div class="field-block">
          <label class="field-label">${app.esc(app.t("lbl_output"))}</label>
          <div class="field-row">
            <input class="storm-input grow" id="mcOut" placeholder="Q:\\MultiCart.xci"/>
            <button class="btn-3d btn-sm btn-ghost" id="mcPickOut" type="button">${ico("folder")}<span>${app.esc(tr("mc_browse_out", "Папка вывода", "Browse output folder"))}</span></button>
          </div>
        </div>
      </div>`,
      "",
      `<button class="btn-3d btn-primary" id="mcBuild" type="button">${ico("multicart")}<span>${app.esc(app.t("mc_build"))}</span></button>
       <button class="btn-3d btn-ghost" id="mcClose" type="button">${app.esc(app.t("btn_close"))}</button>`,
      "multicart"
    );

    const setFormat = (fmt) => {
      mcFormat = fmt === "xcz" ? "xcz" : "xci";
      body.querySelectorAll("[data-mcfmt]").forEach((b) => b.classList.toggle("active", b.dataset.mcfmt === mcFormat));
      const outEl = body.querySelector("#mcOut");
      outEl.placeholder = `Q:\\MultiCart.${mcFormat}`;
      const cur = outEl.value.trim();
      if (cur) {
        if (/\.(xci|xcz)$/i.test(cur)) outEl.value = cur.replace(/\.(xci|xcz)$/i, `.${mcFormat}`);
        else outEl.value = `${cur}.${mcFormat}`;
      }
    };

    activePickerCallback = (mode, paths) => {
      if (mode === "multicart") {
        const cur = body.querySelector("#mcPaths").value.trim();
        body.querySelector("#mcPaths").value = (cur ? cur + "\n" : "") + paths.join("\n");
      } else if (mode === "multicart_out" && paths[0]) {
        const folder = paths[0].replace(/[\\/]+$/, "");
        const sep = folder.includes("\\") ? "\\" : "/";
        const cur = body.querySelector("#mcOut").value.trim();
        const curName = cur ? cur.split(/[\\/]/).pop().replace(/\.(xci|xcz)$/i, "") : "";
        const stem = curName || "MultiCart";
        body.querySelector("#mcOut").value = `${folder}${sep}${stem}.${mcFormat}`;
      }
    };
    body.querySelectorAll("[data-mcfmt]").forEach((b) => { b.onclick = () => setFormat(b.dataset.mcfmt); });
    body.querySelector("#mcPick").onclick = () => app.ipc("pick_files", { mode: "multicart" });
    body.querySelector("#mcClear").onclick = () => { body.querySelector("#mcPaths").value = ""; };
    body.querySelector("#mcPickOut").onclick = () => app.ipc("pick_folder", { target: "multicart_out" });
    document.getElementById("mcClose").onclick = closeModal;
    document.getElementById("mcBuild").onclick = async () => {
      const paths = body.querySelector("#mcPaths").value.split(/\r?\n/).map((x) => x.trim()).filter(Boolean);
      const outputPath = body.querySelector("#mcOut").value.trim();
      const r = await app.ipc("build_multicart", { paths, outputPath, format: mcFormat });
      if (r.ok) { app.toast("ok", `${r.data.entries} entries (${String(r.data.format || mcFormat).toUpperCase()})`); closeModal(); }
      else app.toast("err", r.error || "Error");
    };
  }

  // ==================== 7. ERROR CODES (LOCALIZED) ====================
  async function openErrorCodes(initialQ) {
    const app = window.STORM_APP;
    let activeCat = "";
    const cats = [
      ["", tr("flt_all", "Все", "All")],
      ["fs", "FS"],
      ["crash", "Crash"],
      ["keys", "Keys"],
      ["net", tr("ec_cat_net", "Сеть", "Network")],
      ["3ds", "3DS"],
    ];
    const body = openModal(
      app.t("tool_errors"),
      `<div style="display:flex;flex-direction:column;gap:10px;height:100%;min-height:0">
        <div class="field-row" style="gap:6px">
          <input class="storm-input grow" id="ecQuery" value="${app.esc(initialQ || "")}" placeholder="2002-0001"/>
          <button class="btn-3d btn-sm btn-ghost" id="ecReset" type="button">${ico("refresh")}<span>${app.esc(tr("btn_reset", "Сбросить", "Reset"))}</span></button>
        </div>
        <div class="ec-cat-strip" id="ecCatStrip">
          ${cats.map(([val, lbl]) => `<button class="ec-cat-chip ${val === "" ? "active" : ""}" data-eccat="${val}" type="button">${app.esc(lbl)}</button>`).join("")}
        </div>
        <div id="ecList" style="flex:1;overflow-y:auto;display:flex;flex-direction:column;gap:7px"></div>
      </div>`,
      "modal-lg",
      `<button class="btn-3d btn-ghost" id="ecClose" type="button">${app.esc(app.t("btn_close"))}</button>`,
      "errors"
    );
    document.getElementById("ecClose").onclick = closeModal;
    async function load() {
      const q = body.querySelector("#ecQuery").value.trim();
      const r = await app.ipc("error_codes", { query: q || activeCat });
      let items = (r.ok && Array.isArray(r.data)) ? r.data : [];
      if (q && activeCat) {
        items = items.filter((e) => {
          const g = String(e.group || "").toLowerCase();
          const c = String(e.category || "").toLowerCase();
          return g === activeCat || c.includes(activeCat);
        });
      }
      body.querySelector("#ecList").innerHTML = items.length ? items.map((e) => {
        const cause = e.causeKey ? app.t(e.causeKey) : e.cause;
        const fix = e.fixKey ? app.t(e.fixKey) : e.fix;
        return `<div class="setting-section">
          <div style="display:flex;align-items:center;gap:8px">
            <span class="badge warn mono">${app.esc(e.code)}</span>
            <span class="badge info">${app.esc(e.category || e.group || "")}</span>
            <div class="grow"></div>
            <button class="storm-sq-btn storm-sq-xs" data-eccopy="${app.esc(e.code + " - " + cause + " | " + fix)}" title="${app.esc(app.t("btn_copy"))}">${ico("copy")}</button>
          </div>
          <div style="font-size:12.4px"><strong>${app.esc(app.t("ec_cause"))}:</strong> ${app.esc(cause)}</div>
          <div style="font-size:12.2px;color:var(--muted)"><strong>${app.esc(app.t("ec_fix"))}:</strong> ${app.esc(fix)}</div>
        </div>`;
      }).join("") : `<div style="color:var(--muted);text-align:center;padding:24px">${app.esc(tr("rt_no_matches", "Нет совпадений", "No matching codes"))}</div>`;
      body.querySelectorAll("[data-eccopy]").forEach((b) => {
        b.onclick = () => { app.ipc("copy_text", { text: b.dataset.eccopy }); app.toast("ok", app.t("btn_copied")); };
      });
    }
    body.querySelectorAll("[data-eccat]").forEach((b) => {
      b.onclick = () => {
        activeCat = b.dataset.eccat;
        body.querySelectorAll("[data-eccat]").forEach((x) => x.classList.toggle("active", x === b));
        load();
      };
    });
    body.querySelector("#ecReset").onclick = () => {
      activeCat = "";
      body.querySelector("#ecQuery").value = "";
      body.querySelectorAll("[data-eccat]").forEach((x) => x.classList.toggle("active", x.dataset.eccat === ""));
      load();
    };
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
      listEl.innerHTML = filtered.map((o) => `<label class="ms-row check-row"><input class="storm-check" type="checkbox" value="${app.esc(o)}" ${selSet.has(o) ? "checked" : ""}/><span>${app.esc(o)}</span></label>`).join("") || `<div style="padding:12px;color:var(--muted);text-align:center">-</div>`;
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

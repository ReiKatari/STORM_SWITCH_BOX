/* STORM SWITCH BOX 10.1.0 - Unified Frontend Controller (STORM AURORA FLUID, 16 Langs + RTL) */
(function () {
  "use strict";

  const APP_VERSION = "10.1.0";
  const ico = (name, cls) => (window.StormIcons ? window.StormIcons.get(name, cls) : "");
  const fmtBytes = (b) => window.StormUI.fmtBytes(b);
  const fmtSpeed = (b) => window.StormUI.fmtSpeed(b);

  // 16 languages sorted alphabetically by native name (Law #14 / #26)
  const LANG_OPTIONS = [
    ["de", "Deutsch"],
    ["en", "English"],
    ["es", "Español"],
    ["fr", "Français"],
    ["it", "Italiano"],
    ["pt-BR", "Português (Brasil)"],
    ["vi", "Tiếng Việt"],
    ["be", "Беларуская"],
    ["ru", "Русский"],
    ["uk", "Українська"],
    ["ur", "اردو (RTL)"],
    ["ar", "العربية (RTL)"],
    ["hi", "हिन्दी"],
    ["bn", "বাংলা"],
    ["ja", "日本語"],
    ["zh", "简体中文"],
  ];

  const THEMES = [
    ["midnight", "STORM Midnight", "#1c1538"],
    ["night", "STORM Night (OLED)", "#000000"],
    ["dark", "STORM Dark", "#1c1c20"],
    ["day", "STORM Day", "#eef3fa"],
    ["fantasy", "STORM Fantasy", "#281936"],
    ["cyberpunk", "STORM Cyberpunk", "#171029"],
    ["warhammer", "STORM Warhammer", "#211e1d"],
    ["elemental", "STORM Elemental", "#14242b"],
    ["storm", "STORM Aurora", "#182342"],
  ];

  const ACCENTS = [
    ["violet", "#8b5cf6", "139, 92, 246", "#ffffff"],
    ["cyan", "#06b6d4", "6, 182, 212", "#0f172a"],
    ["emerald", "#10b981", "16, 185, 129", "#06281d"],
    ["amber", "#f59e0b", "245, 158, 11", "#111827"],
    ["rose", "#f43f5e", "244, 63, 94", "#ffffff"],
    ["blue", "#3b82f6", "59, 130, 246", "#ffffff"],
    ["indigo", "#6366f1", "99, 102, 241", "#ffffff"],
    ["pink", "#ec4899", "236, 72, 153", "#ffffff"],
    ["teal", "#14b8a6", "20, 184, 166", "#042f2e"],
    ["orange", "#f97316", "249, 115, 22", "#111827"],
    ["lime", "#84cc16", "132, 204, 22", "#1a2e05"],
    ["gold", "#d4af37", "212, 175, 55", "#1a1400"],
    ["crimson", "#dc2626", "220, 38, 38", "#ffffff"],
  ];

  const FONTS = [
    ["inter", "Inter", '"Inter", sans-serif'],
    ["segoe", "Segoe UI", '"Segoe UI Variable", "Segoe UI", sans-serif'],
    ["manrope", "Manrope", '"Manrope", sans-serif'],
    ["roboto", "Roboto", '"Roboto", sans-serif'],
    ["jetbrains", "JetBrains Mono", '"JetBrains Mono", monospace'],
    ["firacode", "Fira Code", '"Fira Code", monospace'],
    ["geologica", "Geologica", '"Geologica", sans-serif'],
    ["comfortaa", "Comfortaa", '"Comfortaa", sans-serif'],
    ["orbitron", "Orbitron", '"Orbitron", sans-serif'],
    ["system", "System", "system-ui, sans-serif"],
  ];

  const TASK_COLS = [
    ["icon", "col_icon"],
    ["task", "col_task"],
    ["op", "col_op"],
    ["src_fmt", "col_src_fmt"],
    ["tgt_fmt", "col_tgt_fmt"],
    ["src_sz", "col_src_sz"],
    ["out_sz", "col_out_sz"],
    ["diff", "col_diff"],
    ["comp", "col_comp"],
    ["files", "col_files"],
    ["status", "col_status"],
    ["progress", "col_progress"],
    ["actions", "col_actions"],
  ];

  const OP_KEYS = {
    update: "nav_update", unpack: "nav_unpack", pack: "nav_pack",
    convert: "nav_convert", multi: "nav_multi", homebrew: "nav_homebrew", verify: "nav_verify"
  };

  const ST_KEYS = {
    pending: "st_pending", running: "st_running", paused: "st_paused",
    completed: "st_completed", failed: "st_failed", cancelled: "st_cancelled"
  };

  const FORMATS_BY_PLAT = {
    switch: ["NSZ", "NSP", "XCZ", "XCI"],
    switch2: ["NSZ", "NSP", "NUP"],
    "3ds": ["ZCCI", "ZCXI", "ZCIA", "CCI", "CIA", "3DSX"],
  };

  const APP = {
    state: {
      version: APP_VERSION,
      settings: {},
      keysStatus: {},
      tasks: [],
      history: [],
      catalog: [],
      systems: [],
      rutrackerCount: 0,
      lastUpdate: null,
      paused: false,
      activeCount: 0,
    },
    token: "",
    activePage: "tasks",
    activeMode: "update",
    selectedTaskId: null,
    activeBpTab: "params",
    eventLogs: [],
    catPlatform: "all",
    catOnlyUpdates: false,
    libPage: 1,
    libTotalPages: 1,
    libTotal: 0,
    settingsTab: "appearance",
    updMirror: "github",
    telemetry: null,

    esc(s) {
      return String(s == null ? "" : s)
        .replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;")
        .replace(/"/g, "&quot;").replace(/'/g, "&#39;");
    },

    lang() {
      return (this.state.settings && this.state.settings.Language) || "en";
    },

    t(key) {
      const l = this.lang();
      const dict = (window.STORM_I18N && window.STORM_I18N[l]) || {};
      const en = (window.STORM_I18N && window.STORM_I18N.en) || {};
      if (dict[key] != null && dict[key] !== "") return dict[key];
      if (en[key] != null && en[key] !== "") return en[key];
      return key;
    },

    async ipc(cmd, args) {
      try {
        const hdr = { "content-type": "application/json" };
        if (this.token) hdr["x-storm-token"] = this.token;
        const r = await fetch("/api/ipc", {
          method: "POST",
          headers: hdr,
          body: JSON.stringify({ cmd, args: args || {} }),
        });
        return await r.json();
      } catch (e) {
        return { ok: false, error: String(e) };
      }
    },

    toast(kind, text) {
      const stack = document.getElementById("toastStack");
      if (!stack) return;
      const el = document.createElement("div");
      el.className = "toast " + (kind === "ok" ? "ok" : kind === "err" ? "err" : kind === "warn" ? "warn" : "");
      const ic = kind === "ok" ? "check" : kind === "err" ? "errors" : kind === "warn" ? "errors" : "catalog";
      el.innerHTML = `${ico(ic)}<span>${this.esc(text)}</span>`;
      stack.appendChild(el);
      setTimeout(() => { el.remove(); }, 4000);
    },

    logEvent(msg) {
      const ts = new Date().toLocaleTimeString([], { hour: "2-digit", minute: "2-digit", second: "2-digit", hour12: false });
      this.eventLogs.unshift(`[${ts}] ${msg}`);
      if (this.eventLogs.length > 250) this.eventLogs.pop();
      const el = document.getElementById("bpEventLog");
      if (el) el.textContent = this.eventLogs.join("\n");
    },

    applyTheme() {
      const s = this.state.settings || {};
      const theme = s.AppTheme || "midnight";
      const accentKey = s.AccentColorTheme || "violet";
      const fontKey = s.AppFont || "inter";
      const lang = s.Language || "en";
      const scale = s.UiScale || "auto";

      document.body.className = `theme-${theme} font-${fontKey}`;
      if (s.SidebarCollapsed) document.body.classList.add("sidebar-collapsed");

      const acc = ACCENTS.find((a) => a[0] === accentKey) || ACCENTS[0];
      document.documentElement.style.setProperty("--accent", acc[1]);
      document.documentElement.style.setProperty("--accent-rgb", acc[2]);
      document.documentElement.style.setProperty("--accent-fg", acc[3]);

      const scaleMap = { auto: "1", "90": "0.9", "100": "1", "110": "1.1", "125": "1.25" };
      document.documentElement.style.setProperty("--ui-scale", scaleMap[scale] || "1");

      document.documentElement.lang = lang;
      document.documentElement.dir = (lang === "ar" || lang === "ur") ? "rtl" : "ltr";

      this.translateDOM();
      this.updateCanvasState(theme === "storm");
    },

    translateDOM() {
      document.querySelectorAll("[data-i18n]").forEach((el) => {
        const k = el.getAttribute("data-i18n");
        el.textContent = this.t(k);
      });
      document.querySelectorAll("[data-i18n-placeholder]").forEach((el) => {
        el.setAttribute("placeholder", this.t(el.getAttribute("data-i18n-placeholder")));
      });
      document.querySelectorAll("[data-i18n-title]").forEach((el) => {
        el.setAttribute("title", this.t(el.getAttribute("data-i18n-title")));
      });
      this.refreshFooter();
    },

    refreshStatus() {
      const ks = this.state.keysStatus || {};
      const swDot = document.getElementById("keysSwDot");
      const swTxt = document.getElementById("keysSwText");
      const s2Dot = document.getElementById("keysS2Dot");
      const s2Txt = document.getElementById("keysS2Text");
      if (swDot) swDot.className = "pulse-dot " + (ks.switchValid ? "" : "off");
      if (swTxt) swTxt.textContent = ks.switchValid ? this.t("keys_ok") : this.t("keys_missing");
      if (s2Dot) s2Dot.className = "pulse-dot " + (ks.switch2Valid ? "" : "off");
      if (s2Txt) s2Txt.textContent = ks.switch2Valid ? "Switch 2 OK" : "Switch 2";
      const rtIdx = document.getElementById("sbRtIdx");
      if (rtIdx) rtIdx.textContent = `${this.state.rutrackerCount || 0} RT`;

      const busy = (this.state.activeCount || 0) > 0;
      ["liveDot", "sbDot"].forEach((id) => {
        const d = document.getElementById(id);
        if (d) d.className = "pulse-dot" + (busy ? " busy" : "");
      });
      ["liveText", "sbStateText"].forEach((id) => {
        const tEl = document.getElementById(id);
        if (tEl) tEl.textContent = busy ? this.t("live_busy") : this.t("live_ready");
      });

      const v = this.state.version || APP_VERSION;
      const tv = document.getElementById("titleVer"); if (tv) tv.textContent = v;
      const sv = document.getElementById("sbVer"); if (sv) sv.textContent = v;

      // Sidebar badges
      const tasks = this.state.tasks || [];
      Object.keys(OP_KEYS).forEach((op) => {
        const b = document.querySelector(`[data-op-badge="${op}"]`);
        if (b) b.textContent = String(tasks.filter((t) => t.operation === op).length);
      });
      const cb = document.getElementById("catBadge"); if (cb) cb.textContent = String((this.state.catalog || []).length);
      const hb = document.getElementById("histBadge"); if (hb) hb.textContent = String((this.state.history || []).length);

      // Update pill
      const lu = this.state.lastUpdate;
      const skipped = (this.state.settings && this.state.settings.SkippedAppUpdateVersion) || "";
      const pill = document.getElementById("btnUpdatePill");
      if (pill && lu && lu.has_update && lu.latest_version !== skipped) {
        pill.classList.remove("hidden");
        document.getElementById("updPillText").textContent = lu.latest_version;
      } else if (pill) {
        pill.classList.add("hidden");
      }

      this.refreshFooter();
    },

    refreshFooter() {
      const center = document.getElementById("sbCenter");
      const right = document.getElementById("sbRight");
      const tasks = this.state.tasks || [];
      if (center) {
        center.textContent = `${this.t("sb_tasks")}: ${tasks.length} | ${this.t("sb_active")}: ${this.state.activeCount || 0} | RuTracker: ${this.state.rutrackerCount || 0} | ${this.t("nav_catalog")}: ${(this.state.catalog || []).length}`;
      }
      if (right) {
        const tel = this.telemetry || {};
        const ram = tel.rssMb ? `${tel.rssMb.toFixed(1)} MB` : "-";
        const thr = tel.threads || navigator.hardwareConcurrency || 4;
        const mode = tel.isPortable ? this.t("mode_portable") : this.t("mode_installed");
        right.textContent = `${this.t("sb_ram")}: ${ram} | ${this.t("sb_threads")}: ${thr} | ${mode}`;
      }
    },

    populateFormatSelect() {
      const plat = document.getElementById("selPlatform").value;
      const sel = document.getElementById("selTargetFmt");
      const fmts = FORMATS_BY_PLAT[plat] || FORMATS_BY_PLAT.switch;
      sel.innerHTML = fmts.map((f) => `<option value="${f.toLowerCase()}">${f}</option>`).join("");
      sel.dataset.ssEnhanced = "";
      const oldWrap = sel.closest(".storm-select-wrap");
      if (oldWrap) {
        const p = oldWrap.parentNode;
        p.insertBefore(sel, oldWrap);
        oldWrap.remove();
      }
      window.StormUI.syncSelects(sel.parentNode);
    },

    populateHistoryFilters() {
      const opSel = document.getElementById("histOpFilter");
      const stSel = document.getElementById("histStFilter");
      if (opSel && !opSel.options.length) {
        opSel.innerHTML = `<option value="all">${this.esc(this.t("flt_all"))}</option>` +
          Object.keys(OP_KEYS).map((op) => `<option value="${op}">${this.esc(this.t(OP_KEYS[op]))}</option>`).join("");
      }
      if (stSel && !stSel.options.length) {
        stSel.innerHTML = `<option value="all">${this.esc(this.t("flt_all"))}</option>` +
          Object.keys(ST_KEYS).map((st) => `<option value="${st}">${this.esc(this.t(ST_KEYS[st]))}</option>`).join("");
      }
      window.StormUI.syncSelects(document.getElementById("page-history"));
    },

    switchPage(page, mode) {
      this.activePage = page;
      if (mode) this.activeMode = mode;
      document.querySelectorAll(".page").forEach((p) => p.classList.toggle("active", p.id === `page-${page}`));
      document.querySelectorAll(".nav-pill[data-page]").forEach((b) => {
        const match = b.dataset.page === page && (page !== "tasks" || b.dataset.mode === this.activeMode);
        b.classList.toggle("active", match);
      });
      if (page === "tasks") this.renderTasks();
      if (page === "guide" && window.STORM_GUIDE) window.STORM_GUIDE.render(document.getElementById("guideRoot"), this);
      if (page === "library") this.initAndQueryLibrary();
      if (page === "catalog") this.renderCatalog();
      if (page === "history") { this.populateHistoryFilters(); this.renderHistory(); }
    },

    visibleCols() {
      const vis = (this.state.settings && this.state.settings.ColumnVisibility) || {};
      const defaultOff = new Set(["comp", "files", "diff"]);
      return TASK_COLS.filter(([k]) => vis[k] !== undefined ? vis[k] !== false : !defaultOff.has(k));
    },

    renderTasks() {
      const cols = this.visibleCols();
      const thead = document.getElementById("tasksThead");
      thead.innerHTML = `<tr>${cols.map(([, lbl]) => `<th>${this.esc(this.t(lbl))}</th>`).join("")}</tr>`;

      const q = (document.getElementById("taskSearch").value || "").toLowerCase();
      const allTasks = this.state.tasks || [];
      const filtered = allTasks.filter((t) => {
        if (this.activeMode && this.activeMode !== "all" && t.operation !== this.activeMode) return false;
        if (q && !(t.name + " " + t.title_en + " " + t.title_ru + " " + t.title_id).toLowerCase().includes(q)) return false;
        return true;
      });
      // If mode filter yields empty while tasks exist in other modes, show hint or keep strict mode filter
      const tbody = document.getElementById("tasksTbody");
      const empty = document.getElementById("tasksEmpty");
      if (!filtered.length) {
        tbody.innerHTML = "";
        empty.classList.remove("hidden");
        return;
      }
      empty.classList.add("hidden");

      tbody.innerHTML = filtered.map((t) => {
        const diff = t.output_size > 0 && t.input_size > 0 ? t.output_size - t.input_size : 0;
        const pctDiff = t.output_size > 0 && t.input_size > 0 ? ((diff / t.input_size) * 100).toFixed(1) + "%" : "-";
        const diffStr = diff !== 0 ? `${diff < 0 ? "-" : "+"}${fmtBytes(Math.abs(diff))} (${pctDiff})` : "-";
        const stCls = t.status === "completed" ? "ok" : t.status === "failed" ? "err" : t.status === "paused" ? "warn" : t.status === "running" ? "info" : "accent";
        const dispName = (this.lang() === "ru" && t.title_ru) ? t.title_ru : (t.title_en || t.name);
        const fmts = FORMATS_BY_PLAT[t.platform] || FORMATS_BY_PLAT.switch;
        const cells = {
          icon: `<td class="task-icon-cell">${t.icon_base64 ? `<img class="task-thumb" src="${this.esc(t.icon_base64)}" alt=""/>` : `<span class="task-thumb">${ico("chip")}</span>`}</td>`,
          task: `<td class="task-name-cell"><div class="task-name-title">${this.esc(dispName)}</div><div class="task-name-sub mono">${this.esc(t.title_id || t.platform.toUpperCase())}${t.display_version ? " · " + this.esc(t.display_version) : ""}${t.has_romfs ? " · RomFS" : ""}${t.has_exefs ? " · ExeFS" : ""}</div></td>`,
          op: `<td class="center"><span class="badge accent">${this.esc(this.t(OP_KEYS[t.operation] || "nav_convert"))}</span></td>`,
          src_fmt: `<td class="center"><span class="badge">${this.esc(t.source_format || "-")}</span></td>`,
          tgt_fmt: `<td class="center"><select class="storm-select compact row-fmt" data-id="${this.esc(t.id)}" style="width:76px">${fmts.map((f) => `<option value="${f}" ${(t.target_format || "").toUpperCase() === f ? "selected" : ""}>${f}</option>`).join("")}</select></td>`,
          src_sz: `<td class="num">${fmtBytes(t.input_size)}</td>`,
          out_sz: `<td class="num">${t.output_size > 0 ? fmtBytes(t.output_size) : "-"}</td>`,
          diff: `<td class="num" style="color:${diff < 0 ? "var(--emerald)" : diff > 0 ? "var(--amber)" : "var(--muted)"}">${this.esc(diffStr)}</td>`,
          comp: `<td class="center">${this.esc(t.compression_label || "-")}</td>`,
          files: `<td class="center">${t.files_count || 1}</td>`,
          status: `<td class="center"><span class="badge ${stCls}">${this.esc(this.t(ST_KEYS[t.status] || "st_pending"))}</span></td>`,
          progress: `<td class="prog-cell"><div class="prog-track"><div class="prog-fill ${stCls}" data-pfill="${this.esc(t.id)}" style="width:${Number(t.progress || 0).toFixed(1)}%"></div></div><div class="prog-meta"><span data-ppct="${this.esc(t.id)}">${Number(t.progress || 0).toFixed(0)}%</span><span data-pspd="${this.esc(t.id)}">${t.speed_bps ? fmtSpeed(t.speed_bps) : ""}</span></div></td>`,
          actions: `<td class="center"><div class="row-actions">
            <button class="storm-sq-btn storm-sq-xs" data-act="retry" data-id="${this.esc(t.id)}" title="${this.esc(this.t("btn_start_all"))}">${ico("retry")}</button>
            <button class="storm-sq-btn storm-sq-xs" data-act="inspect" data-id="${this.esc(t.id)}" title="${this.esc(this.t("tool_inspector"))}">${ico("inspector")}</button>
            <button class="storm-sq-btn storm-sq-xs" data-act="studio" data-id="${this.esc(t.id)}" title="${this.esc(this.t("tool_studio"))}">${ico("studio")}</button>
            <button class="storm-sq-btn storm-sq-xs" data-act="folder" data-id="${this.esc(t.id)}" title="${this.esc(this.t("btn_open_folder"))}">${ico("folder")}</button>
            <button class="storm-sq-btn storm-sq-xs danger" data-act="del" data-id="${this.esc(t.id)}" title="${this.esc(this.t("btn_delete"))}">${ico("trash")}</button>
          </div></td>`,
        };
        return `<tr class="${t.id === this.selectedTaskId ? "selected" : ""}" data-tid="${this.esc(t.id)}">${cols.map(([k]) => cells[k] || "").join("")}</tr>`;
      }).join("");

      tbody.querySelectorAll("tr[data-tid]").forEach((tr) => {
        tr.onclick = (e) => {
          if (e.target.closest("button, select, .storm-select-wrap")) return;
          this.selectedTaskId = tr.dataset.tid;
          tbody.querySelectorAll("tr").forEach((r) => r.classList.toggle("selected", r === tr));
          this.renderTaskParams();
        };
        tr.oncontextmenu = (e) => {
          e.preventDefault();
          const t = allTasks.find((x) => x.id === tr.dataset.tid);
          if (!t) return;
          this.selectedTaskId = t.id;
          window.StormUI.openCtxMenu(e.clientX, e.clientY, [
            { icon: "play", label: this.t("btn_start_all"), onClick: () => this.ipc("retry_task", { id: t.id }) },
            { icon: "inspector", label: this.t("tool_inspector"), onClick: () => window.StormModals.openInspector((t.input_paths || [])[0] || "") },
            { icon: "studio", label: this.t("tool_studio"), onClick: () => window.StormModals.openControlStudio((t.input_paths || [])[0] || "", t.title_en, t.title_ru, t.publisher) },
            { icon: "rutracker", label: this.t("tool_rutracker"), onClick: () => window.StormModals.openRuTracker(t.title_en || t.name) },
            { icon: "sender", label: this.t("tool_sender"), onClick: () => window.StormModals.openSender([t.output_path || (t.input_paths || [])[0]]) },
            { sep: true },
            { icon: "folder", label: this.t("btn_open_folder"), onClick: () => this.ipc("show_in_folder", { path: t.output_path || (t.input_paths || [])[0] || "" }) },
            { icon: "trash", label: this.t("btn_delete"), danger: true, onClick: () => this.ipc("remove_task", { id: t.id }) },
          ]);
        };
      });

      tbody.querySelectorAll(".row-fmt").forEach((sel) => {
        sel.onchange = () => this.ipc("update_task", { id: sel.dataset.id, targetFormat: sel.value });
      });

      tbody.querySelectorAll("[data-act]").forEach((btn) => {
        btn.onclick = (e) => {
          e.stopPropagation();
          const t = allTasks.find((x) => x.id === btn.dataset.id);
          if (!t) return;
          const act = btn.dataset.act;
          if (act === "retry") this.ipc("retry_task", { id: t.id });
          if (act === "inspect") window.StormModals.openInspector((t.input_paths || [])[0] || "");
          if (act === "studio") window.StormModals.openControlStudio((t.input_paths || [])[0] || "", t.title_en, t.title_ru, t.publisher);
          if (act === "folder") this.ipc("show_in_folder", { path: t.output_path || (t.input_paths || [])[0] || "" });
          if (act === "del") this.ipc("remove_task", { id: t.id });
        };
      });

      window.StormUI.syncSelects(tbody);
      this.renderTaskParams();
    },

    renderTaskParams() {
      const box = document.getElementById("bpParams");
      const logBox = document.getElementById("bpTaskLog");
      const t = (this.state.tasks || []).find((x) => x.id === this.selectedTaskId);
      if (!t) {
        box.innerHTML = `<div style="grid-column:1/-1;color:var(--muted);padding:12px">${this.esc(this.t("empty_tasks"))}</div>`;
        logBox.textContent = this.t("no_logs");
        return;
      }
      box.innerHTML = `
        <div class="field-block"><label class="field-label">${this.esc(this.t("lbl_title_en"))}</label><input class="storm-input" id="tpEn" value="${this.esc(t.title_en || "")}"/></div>
        <div class="field-block"><label class="field-label">${this.esc(this.t("lbl_title_ru"))}</label><input class="storm-input" id="tpRu" value="${this.esc(t.title_ru || "")}"/></div>
        <div class="field-block"><label class="field-label">${this.esc(this.t("lbl_publisher"))}</label><input class="storm-input" id="tpPub" value="${this.esc(t.publisher || "")}"/></div>
        <div class="field-block"><label class="field-label">${this.esc(this.t("lbl_build_mode"))}</label>
          <select class="storm-select" id="tpMode">
            <option value="Smart" ${t.build_mode === "Smart" ? "selected" : ""}>Smart</option>
            <option value="MultiContent" ${t.build_mode === "MultiContent" ? "selected" : ""}>Multi-Content</option>
            <option value="HardPatch" ${t.build_mode === "HardPatch" ? "selected" : ""}>HardPatch</option>
          </select>
        </div>
        <div class="field-block span-2"><label class="field-label">${this.esc(this.t("lbl_output"))}</label><input class="storm-input" id="tpOut" value="${this.esc(t.output_path || "")}"/></div>
        <div class="field-block span-2" style="flex-direction:row;align-items:center;gap:12px">
          <label class="check-row"><input class="storm-check" type="checkbox" id="tpDelSrc" ${t.delete_source ? "checked" : ""}/><span>${this.esc(this.t("lbl_del_src"))}</span></label>
          <button class="btn-3d btn-sm btn-primary" id="tpSave" type="button">${this.esc(this.t("btn_save"))}</button>
        </div>`;
      logBox.textContent = t.logs || this.t("no_logs");
      window.StormUI.syncSelects(box);
      document.getElementById("tpSave").onclick = () => this.ipc("update_task", {
        id: t.id,
        titleEn: document.getElementById("tpEn").value,
        titleRu: document.getElementById("tpRu").value,
        publisher: document.getElementById("tpPub").value,
        buildMode: document.getElementById("tpMode").value,
        outputPath: document.getElementById("tpOut").value,
        deleteSource: document.getElementById("tpDelSrc").checked,
      });
    },

    // Incremental progress patch without destroying #tpEn/#tpRu focus!
    patchTaskProgress(p) {
      const t = (this.state.tasks || []).find((x) => x.id === p.id);
      if (t) { t.progress = p.progress; t.status = p.status; t.logs = p.logTail; }
      const fill = document.querySelector(`[data-pfill="${p.id}"]`);
      const pct = document.querySelector(`[data-ppct="${p.id}"]`);
      if (fill) fill.style.width = `${Number(p.progress || 0).toFixed(1)}%`;
      if (pct) pct.textContent = `${Number(p.progress || 0).toFixed(0)}%`;
      if (this.selectedTaskId === p.id && p.logTail) {
        const logBox = document.getElementById("bpTaskLog");
        if (logBox) logBox.textContent = p.logTail;
      }
    },

    // ==================== GAME LIBRARY (PAGINATED 40,349 GAMES) ====================
    async initAndQueryLibrary() {
      const sysSel = document.getElementById("libSystem");
      if (!sysSel.options.length) {
        sysSel.innerHTML = `<option value="">${this.esc(this.t("flt_all"))}</option>` +
          (this.state.systems || []).map((sy) => `<option value="${this.esc(sy)}">${this.esc(sy)}</option>`).join("");
      }
      const sortSel = document.getElementById("libSort");
      if (!sortSel.options.length) {
        sortSel.innerHTML = `
          <option value="az">${this.esc(this.t("lib_sort_az"))}</option>
          <option value="za">${this.esc(this.t("lib_sort_za"))}</option>
          <option value="new">${this.esc(this.t("lib_sort_new"))}</option>
          <option value="old">${this.esc(this.t("lib_sort_old"))}</option>
          <option value="sys">${this.esc(this.t("lib_sort_sys"))}</option>`;
      }
      const gSel = document.getElementById("libGenre");
      if (!gSel.options.length) {
        gSel.innerHTML = `<option value="">${this.esc(this.t("lib_genre"))}</option>`;
      }
      window.StormUI.syncSelects(document.getElementById("page-library"));
      await this.queryLibrary(this.libPage);
    },

    async queryLibrary(page) {
      this.libPage = Math.max(1, page || 1);
      const r = await this.ipc("library_query_paged", {
        system: document.getElementById("libSystem").value,
        genre: document.getElementById("libGenre").value,
        query: document.getElementById("libSearch").value.trim(),
        sort: document.getElementById("libSort").value || "az",
        page: this.libPage,
        pageSize: 48,
      });
      if (!r.ok || !r.data) return;
      const d = r.data;
      this.libTotal = d.total || 0;
      this.libTotalPages = d.totalPages || 1;
      const gSel = document.getElementById("libGenre");
      if (gSel.options.length <= 1 && Array.isArray(d.genres) && d.genres.length) {
        gSel.innerHTML = `<option value="">${this.esc(this.t("lib_genre"))}</option>` +
          d.genres.map((g) => `<option value="${this.esc(g)}">${this.esc(g)}</option>`).join("");
        window.StormUI.syncSelects(document.getElementById("page-library"));
      }
      document.getElementById("libTotalBadge").textContent = `${this.t("lib_total")}: ${this.libTotal}`;
      document.getElementById("libPageInfo").textContent = `${this.t("lib_page")} ${d.page} / ${this.libTotalPages}`;
      const grid = document.getElementById("libGrid");
      const items = d.items || [];
      grid.innerHTML = items.map((g, i) => `
        <div class="game-card" data-lidx="${i}">
          <div class="game-cover-wrap">
            ${g.cover_url ? `<img src="${this.esc(g.cover_url)}" loading="lazy" alt=""/>` : ico("library", "ico-indigo")}
            <div class="game-cover-overlay"><span class="badge accent">${this.esc(g.system)}</span></div>
          </div>
          <div class="game-card-body">
            <div class="game-card-title">${this.esc(g.name)}</div>
            <div class="game-card-sub">${this.esc(g.publisher || g.genre || "-")}</div>
            <div class="game-meta-row">
              ${g.release_date ? `<span class="badge tabular">${this.esc(g.release_date)}</span>` : ""}
              ${g.title_id ? `<span class="badge info mono">${this.esc(g.title_id)}</span>` : ""}
            </div>
          </div>
        </div>
      `).join("");
      grid.querySelectorAll("[data-lidx]").forEach((card) => {
        card.onclick = () => {
          const g = items[Number(card.dataset.lidx)];
          window.StormUI.openModal(
            g.name,
            `<div style="display:flex;gap:14px;flex-wrap:wrap">
              ${g.cover_url ? `<img src="${this.esc(g.cover_url)}" style="width:160px;height:160px;object-fit:cover;border-radius:12px" alt=""/>` : ""}
              <div style="flex:1;min-width:220px;display:flex;flex-direction:column;gap:7px">
                <div class="game-meta-row"><span class="badge accent">${this.esc(g.system)}</span>${g.genre ? `<span class="badge info">${this.esc(g.genre)}</span>` : ""}${g.release_date ? `<span class="badge tabular">${this.esc(g.release_date)}</span>` : ""}</div>
                <div><strong>${this.esc(this.t("lbl_publisher"))}:</strong> ${this.esc(g.publisher || "-")}</div>
                <div class="mono"><strong>Title ID:</strong> ${this.esc(g.title_id || "-")}</div>
                <div><strong>${this.esc(this.t("lib_lang"))}:</strong> ${this.esc(g.language || "-")}</div>
                <p style="color:var(--muted);line-height:1.5;margin-top:4px">${this.esc(g.description || "")}</p>
              </div>
            </div>`,
            "modal-lg",
            `<button class="btn-3d btn-primary" id="lgRt" type="button">${ico("rutracker")}<span>RuTracker</span></button>
             <button class="btn-3d btn-ghost" id="lgClose" type="button">${this.esc(this.t("btn_close"))}</button>`,
            "library"
          );
          document.getElementById("lgRt").onclick = () => window.StormModals.openRuTracker(g.name);
          document.getElementById("lgClose").onclick = window.StormModals.closeModal;
        };
      });
    },

    // ==================== CATALOG / INFORMATION ====================
    renderCatalog() {
      const all = this.state.catalog || [];
      const updCount = all.filter((c) => c.available_update_version && !c.update_skipped).length;
      const skipCount = Object.keys((this.state.settings && this.state.settings.SkippedRuTrackerUpdates) || {}).length;
      document.getElementById("catUpdText").textContent = `${this.t("cat_updates_only")} (${updCount})`;
      document.getElementById("catSkipText").textContent = `${this.t("cat_skipped")} (${skipCount})`;

      const q = (document.getElementById("catSearch").value || "").toLowerCase();
      const filtered = all.filter((c) => {
        if (this.catPlatform !== "all" && c.platform !== this.catPlatform) return false;
        if (this.catOnlyUpdates && !(c.available_update_version && !c.update_skipped)) return false;
        if (q && !(c.title_en + " " + c.title_ru + " " + c.title_id + " " + c.publisher).toLowerCase().includes(q)) return false;
        return true;
      });
      document.getElementById("catCountBadge").textContent = String(filtered.length);
      const grid = document.getElementById("catGrid");
      if (!filtered.length) {
        grid.innerHTML = `<div class="empty-state" style="grid-column:1/-1">${ico("catalog")}<div>${this.esc(this.t("empty_catalog"))}</div></div>`;
        return;
      }
      grid.innerHTML = filtered.map((c, idx) => {
        const title = (this.lang() === "ru" && c.title_ru) ? c.title_ru : (c.title_en || c.title_ru);
        const hasUpd = c.available_update_version && !c.update_skipped;
        return `<div class="game-card" data-ci="${idx}">
          <div class="game-cover-wrap">
            ${c.icon_url ? `<img src="${this.esc(c.icon_url)}" loading="lazy" alt=""/>` : ico("chip")}
            <div class="game-cover-top">${c.is_mod ? `<span class="badge mod">${this.esc(c.mod_label || "MOD")}</span>` : "<span></span>"}<span class="badge">${this.esc(c.format)}</span></div>
            <div class="game-cover-overlay"><span class="badge info">${this.esc(c.platform.toUpperCase())}</span></div>
          </div>
          <div class="game-card-body">
            <div class="game-card-title">${this.esc(title)}</div>
            <div class="game-card-sub">${this.esc(c.publisher || "-")}</div>
            <div class="game-meta-row">
              <span class="badge info tabular">${this.esc(c.display_version || c.version || "1.0.0")}</span>
              <span class="badge mono">${this.esc(c.title_id)}</span>
              <span class="badge ${c.dlc_count ? "warn" : ""} tabular">DLC: ${c.dlc_count}${c.dlc_total ? "/" + c.dlc_total : ""}</span>
              <span class="badge tabular">${fmtBytes(c.size)}</span>
            </div>
            ${hasUpd ? `<div style="display:flex;align-items:center;gap:5px"><span class="badge ok">${this.esc(c.available_update_version)}</span><button class="btn-3d btn-sm btn-ghost" data-cact="skip" data-ci="${idx}" type="button">${this.esc(this.t("cat_skip"))}</button></div>` : ""}
            <div class="game-card-actions">
              <button class="storm-sq-btn storm-sq-xs" data-cact="rename" data-ci="${idx}" title="${this.esc(this.t("cat_rename"))}">${ico("studio")}</button>
              <button class="storm-sq-btn storm-sq-xs" data-cact="cover" data-ci="${idx}" title="${this.esc(this.t("cat_cover_eshop"))}">${ico("image")}</button>
              <button class="storm-sq-btn storm-sq-xs" data-cact="inspect" data-ci="${idx}" title="${this.esc(this.t("tool_inspector"))}">${ico("inspector")}</button>
              <button class="storm-sq-btn storm-sq-xs" data-cact="folder" data-ci="${idx}" title="${this.esc(this.t("btn_open_folder"))}">${ico("folder")}</button>
            </div>
          </div>
        </div>`;
      }).join("");

      grid.querySelectorAll("[data-cact]").forEach((btn) => {
        btn.onclick = async (e) => {
          e.stopPropagation();
          const c = filtered[Number(btn.dataset.ci)];
          const act = btn.dataset.cact;
          if (act === "skip") {
            await this.ipc("skip_catalog_update", { titleId: c.title_id, signature: `${c.available_update_version}|${c.available_update_dlc}` });
          } else if (act === "inspect") {
            window.StormModals.openInspector(c.path);
          } else if (act === "folder") {
            this.ipc("show_in_folder", { path: c.path });
          } else if (act === "cover") {
            const r = await this.ipc("fetch_cover_eshop", { title: c.title_en || c.title_ru });
            if (r.ok) this.toast("ok", r.data.url);
            else this.toast("warn", r.error || "Not found");
          } else if (act === "rename") {
            const b = window.StormUI.openModal(
              this.t("cat_rename"),
              `<div class="field-block"><label class="field-label">${this.esc(this.t("lbl_title_en"))}</label><input class="storm-input" id="rnEn" value="${this.esc(c.title_en || "")}"/></div>
               <div class="field-block"><label class="field-label">${this.esc(this.t("lbl_title_ru"))}</label><input class="storm-input" id="rnRu" value="${this.esc(c.title_ru || "")}"/></div>
               <label class="check-row"><input class="storm-check" type="checkbox" id="rnPatch"/><span>${this.esc(this.t("cs_apply"))}</span></label>`,
              "modal-sm",
              `<button class="btn-3d btn-primary" id="rnSave" type="button">${this.esc(this.t("btn_save"))}</button>
               <button class="btn-3d btn-ghost" id="rnCancel" type="button">${this.esc(this.t("btn_cancel"))}</button>`,
              "studio"
            );
            document.getElementById("rnCancel").onclick = window.StormModals.closeModal;
            document.getElementById("rnSave").onclick = async () => {
              await this.ipc("rename_catalog_item", {
                path: c.path, titleId: c.title_id,
                titleEn: b.querySelector("#rnEn").value.trim(),
                titleRu: b.querySelector("#rnRu").value.trim(),
                patchFile: b.querySelector("#rnPatch").checked,
              });
              window.StormModals.closeModal();
            };
          }
        };
      });
    },

    // ==================== HISTORY ====================
    renderHistory() {
      const all = this.state.history || [];
      const okCnt = all.filter((h) => h.status === "completed").length;
      const errCnt = all.filter((h) => h.status === "failed").length;
      const saved = all.reduce((s, h) => s + (h.input_size > h.output_size && h.output_size > 0 ? h.input_size - h.output_size : 0), 0);
      document.getElementById("histStats").innerHTML = `
        <div class="stat-card"><div class="stat-icon">${ico("history")}</div><div><div class="stat-val">${all.length}</div><div class="stat-lbl">${this.esc(this.t("sb_tasks"))}</div></div></div>
        <div class="stat-card"><div class="stat-icon">${ico("check")}</div><div><div class="stat-val">${okCnt}</div><div class="stat-lbl">${this.esc(this.t("st_completed"))}</div></div></div>
        <div class="stat-card"><div class="stat-icon">${ico("errors")}</div><div><div class="stat-val">${errCnt}</div><div class="stat-lbl">${this.esc(this.t("st_failed"))}</div></div></div>
        <div class="stat-card"><div class="stat-icon">${ico("bolt")}</div><div><div class="stat-val">${fmtBytes(saved)}</div><div class="stat-lbl">${this.esc(this.t("aud_save"))}</div></div></div>`;

      const q = (document.getElementById("histSearch").value || "").toLowerCase();
      const opF = document.getElementById("histOpFilter").value || "all";
      const stF = document.getElementById("histStFilter").value || "all";
      const rows = all.filter((h) => {
        if (opF !== "all" && h.operation !== opF) return false;
        if (stF !== "all" && h.status !== stF) return false;
        if (q && !(h.name + " " + h.output_path).toLowerCase().includes(q)) return false;
        return true;
      });
      document.getElementById("histTbody").innerHTML = rows.map((h) => {
        const cls = h.status === "completed" ? "ok" : h.status === "failed" ? "err" : "warn";
        return `<tr>
          <td>${this.esc(h.name)}</td>
          <td class="center"><span class="badge accent">${this.esc(this.t(OP_KEYS[h.operation] || "nav_convert"))}</span></td>
          <td class="center">${this.esc(h.source_format)}</td>
          <td class="center">${this.esc(h.target_format)}</td>
          <td class="num">${fmtBytes(h.input_size)}</td>
          <td class="num">${fmtBytes(h.output_size)}</td>
          <td class="center"><span class="badge ${cls}">${this.esc(this.t(ST_KEYS[h.status] || "st_completed"))}</span></td>
          <td class="center tabular">${this.esc(h.finished_at)}</td>
        </tr>`;
      }).join("");
    },

    // ==================== RESIZABLE 7-TAB SETTINGS MODAL ====================
    openSettingsModal() {
      const m = document.getElementById("settingsModal");
      const card = document.getElementById("settingsCard");
      const s = this.state.settings || {};
      if (s.SettingsModalW >= 620 && s.SettingsModalW !== 920) card.style.width = s.SettingsModalW + "px";
      if (s.SettingsModalH >= 480 && s.SettingsModalH !== 650) card.style.height = s.SettingsModalH + "px";
      m.classList.remove("hidden");
      this.renderSettingsTabs();
      this.renderSettingsTab();
    },

    renderSettingsTabs() {
      const tabs = [
        ["appearance", "stab_appearance", "studio"],
        ["general", "stab_general", "settings"],
        ["switch", "stab_switch", "chip"],
        ["switch2", "stab_switch2", "bolt"],
        ["3ds", "stab_3ds", "multi"],
        ["net", "stab_net", "rutracker"],
        ["about", "stab_about", "catalog"],
      ];
      const bar = document.getElementById("settingsTabs");
      bar.innerHTML = tabs.map(([id, k, ic]) => `<button class="modal-tab ${this.settingsTab === id ? "active" : ""}" data-stab="${id}" type="button">${ico(ic)}<span>${this.esc(this.t(k))}</span></button>`).join("");
      bar.querySelectorAll("[data-stab]").forEach((b) => {
        b.onclick = () => { this.settingsTab = b.dataset.stab; this.renderSettingsTabs(); this.renderSettingsTab(); };
      });
    },

    renderSettingsTab() {
      const s = this.state.settings || {};
      const body = document.getElementById("settingsBody");
      const tab = this.settingsTab;
      const chk = (k, lbl) => `<label class="check-row"><input class="storm-check" type="checkbox" data-sk="${k}" ${s[k] ? "checked" : ""}/><span>${this.esc(this.t(lbl))}</span></label>`;
      const pathRow = (k, lbl, target, isFile) => `<div class="field-block"><label class="field-label">${this.esc(lbl)}</label><div class="field-row"><input class="storm-input" data-sk="${k}" value="${this.esc(s[k] || "")}"/><button class="btn-3d btn-sm btn-ghost" data-pick="${target}" data-ptype="${isFile ? "file" : "dir"}" type="button">${ico("folder")}</button></div></div>`;

      if (tab === "appearance") {
        body.innerHTML = `
          <div class="setting-section">
            <div class="setting-row"><label>${this.esc(this.t("set_language"))}</label>
              <select class="storm-select" id="setLang" style="width:220px">
                ${LANG_OPTIONS.map(([c, n]) => `<option value="${c}" ${s.Language === c ? "selected" : ""}>${this.esc(n)}</option>`).join("")}
              </select>
            </div>
            <div class="setting-row"><label>${this.esc(this.t("set_scale"))}</label>
              <select class="storm-select" id="setScale" style="width:140px">
                ${[["auto", this.t("set_scale_auto")], ["90", "90%"], ["100", "100%"], ["110", "110%"], ["125", "125%"]].map(([v, n]) => `<option value="${v}" ${(s.UiScale || "auto") === v ? "selected" : ""}>${this.esc(n)}</option>`).join("")}
              </select>
            </div>
          </div>
          <div class="setting-section"><h4>${ico("studio")}<span>${this.esc(this.t("set_themes"))}</span></h4>
            <div class="theme-chips" id="themeChips">${THEMES.map(([k, n, c]) => `<button class="theme-chip ${s.AppTheme === k ? "active" : ""}" data-theme="${k}" type="button"><span class="swatch-sq" style="background:${c}"></span><span>${n}</span></button>`).join("")}</div>
          </div>
          <div class="setting-section"><h4>${ico("image")}<span>${this.esc(this.t("set_accents"))}</span></h4>
            <div class="accent-dots" id="accentDots">${ACCENTS.map(([k, c]) => `<button class="accent-dot ${s.AccentColorTheme === k ? "active" : ""}" data-accent="${k}" style="background:${c}" title="${k}" type="button"></button>`).join("")}</div>
          </div>
          <div class="setting-section"><h4>${ico("logs")}<span>${this.esc(this.t("set_fonts"))}</span></h4>
            <div class="font-pills" id="fontPills">${FONTS.map(([k, n, fam]) => `<button class="font-pill ${s.AppFont === k ? "active" : ""}" data-font="${k}" style="font-family:${this.esc(fam)}" type="button">${n}</button>`).join("")}</div>
          </div>`;
        body.querySelector("#setLang").onchange = (e) => { s.Language = e.target.value; this.applyTheme(); this.renderSettingsTabs(); this.renderSettingsTab(); };
        body.querySelector("#setScale").onchange = (e) => { s.UiScale = e.target.value; this.applyTheme(); };
        body.querySelectorAll("[data-theme]").forEach((b) => { b.onclick = () => { s.AppTheme = b.dataset.theme; this.applyTheme(); body.querySelectorAll("[data-theme]").forEach((x) => x.classList.toggle("active", x === b)); }; });
        body.querySelectorAll("[data-accent]").forEach((b) => { b.onclick = () => { s.AccentColorTheme = b.dataset.accent; this.applyTheme(); body.querySelectorAll("[data-accent]").forEach((x) => x.classList.toggle("active", x === b)); }; });
        body.querySelectorAll("[data-font]").forEach((b) => { b.onclick = () => { s.AppFont = b.dataset.font; this.applyTheme(); body.querySelectorAll("[data-font]").forEach((x) => x.classList.toggle("active", x === b)); }; });
      } else if (tab === "general") {
        body.innerHTML = `
          <div class="setting-section">
            ${chk("MinimizeToTrayOnClose", "tip_close_tray")}
            ${chk("EnableSoundNotifications", "set_sound")}
            ${chk("AutoDownloadCovers", "cat_cover_eshop")}
            <div class="setting-row"><label>${this.esc(this.t("set_concurrent"))}: <strong id="valConc">${s.ConcurrentTasks || 2}</strong></label><input class="storm-range" type="range" min="1" max="8" data-sk="ConcurrentTasks" value="${s.ConcurrentTasks || 2}" style="width:200px"/></div>
            <div class="setting-row"><label>${this.esc(this.t("set_cores"))}: <strong id="valCores">${s.UsedCores || 4}</strong></label><input class="storm-range" type="range" min="1" max="16" data-sk="UsedCores" value="${s.UsedCores || 4}" style="width:200px"/></div>
          </div>
          <div class="setting-section" style="flex-direction:row;flex-wrap:wrap">
            <button class="btn-3d btn-ghost" id="btnPurgeTmp" type="button">${ico("trash")}<span>${this.esc(this.t("set_purge_tmp"))}</span></button>
            <button class="btn-3d btn-ghost" id="btnClearCovers" type="button">${ico("image")}<span>${this.esc(this.t("set_clear_covers"))}</span></button>
          </div>`;
        body.querySelector('[data-sk="ConcurrentTasks"]').oninput = (e) => { body.querySelector("#valConc").textContent = e.target.value; };
        body.querySelector('[data-sk="UsedCores"]').oninput = (e) => { body.querySelector("#valCores").textContent = e.target.value; };
        body.querySelector("#btnPurgeTmp").onclick = async () => { const r = await this.ipc("purge_temp"); this.toast("ok", `${this.t("set_purge_tmp")}: ${(r.data && r.data.removed) || 0}`); };
        body.querySelector("#btnClearCovers").onclick = async () => { await this.ipc("clear_covers_cache"); this.toast("ok", this.t("btn_done")); };
      } else if (tab === "switch") {
        body.innerHTML = `
          <div class="setting-section">
            ${pathRow("KeysPath", "prod.keys", "keys", true)}
            ${pathRow("OutputFolder", this.t("set_out_folder"), "output", false)}
            ${pathRow("SdmcArchiveFolder", this.t("set_sdmc_folder"), "sdmc_archive", false)}
            <div class="setting-row"><label>${this.esc(this.t("set_comp_lvl"))}: <strong id="valComp">${s.CompressionLevel || 19}</strong></label><input class="storm-range" type="range" min="1" max="22" data-sk="CompressionLevel" value="${s.CompressionLevel || 19}" style="width:220px"/></div>
          </div>
          <div class="setting-section" style="display:grid;grid-template-columns:1fr 1fr;gap:8px">
            ${chk("TrimXci", "set_trim_xci")}
            ${chk("RemoveTitlerights", "set_titlerights")}
            ${chk("SplitFat32", "set_fat32")}
            ${chk("SolidCompression", "set_solid")}
            ${chk("RemoveDeltaNca", "set_delta")}
            ${chk("OptimizeModAssets", "set_opt_mods")}
            ${chk("AutoInject60fpsPatches", "set_60fps")}
            ${chk("EnableRsvCap", "set_rsv_cap")}
            ${chk("DeleteSourceOnSuccess", "lbl_del_src")}
          </div>`;
        body.querySelector('[data-sk="CompressionLevel"]').oninput = (e) => { body.querySelector("#valComp").textContent = e.target.value; };
      } else if (tab === "switch2") {
        body.innerHTML = `
          <div class="setting-section">
            ${pathRow("Switch2KeysPath", "Switch 2 prod.keys", "keys_switch2", true)}
            ${pathRow("Switch2TitleKeysPath", "Switch 2 title.keys", "keys_s2_title", true)}
            ${pathRow("OutputFolderSwitch2", this.t("set_s2_out"), "output_switch2", false)}
            ${pathRow("Switch2DownloadsFolder", "Switch 2 Downloads", "switch2_downloads", false)}
            ${pathRow("Switch2ModsFolder", "Switch 2 Mods", "switch2_mods", false)}
            <div style="display:flex;gap:8px"><button class="btn-3d btn-emerald" id="btnScanS2" type="button">${ico("search")}<span>${this.esc(this.t("set_s2_scan"))}</span></button></div>
          </div>
          <div class="setting-section" style="display:grid;grid-template-columns:1fr 1fr;gap:8px">
            ${chk("Switch2BlockCompression", "set_comp_lvl")}
            ${chk("Switch2SmartShrink", "set_trim_xci")}
            ${chk("Switch2StripPersonalizedTickets", "set_s2_strip")}
            ${chk("Switch2PatchMinRequiredOs", "set_s2_minos")}
            ${chk("Switch2DlcUnlocker", "set_s2_dlc")}
            ${chk("Switch2DeleteSourceOnSuccess", "lbl_del_src")}
          </div>`;
        body.querySelector("#btnScanS2").onclick = async () => {
          const r = await this.ipc("scan_switch2_downloads");
          this.toast(r.ok ? "ok" : "warn", r.ok ? `${r.data.added}` : r.error);
        };
      } else if (tab === "3ds") {
        body.innerHTML = `
          <div class="setting-section">
            ${pathRow("KeysPath3ds", "boot9.bin / aes_keys.txt", "keys_3ds", true)}
            ${pathRow("OutputFolder3ds", this.t("set_3ds_out"), "output_3ds", false)}
            <div class="setting-row"><label>${this.esc(this.t("set_3ds_fmt"))}</label>
              <select class="storm-select" data-sk="DefaultFormat3ds" style="width:150px">
                ${["zcci", "zcxi", "zcia", "cci", "cia", "3dsx"].map((f) => `<option value="${f}" ${(s.DefaultFormat3ds || "zcci") === f ? "selected" : ""}>${f.toUpperCase()}</option>`).join("")}
              </select>
            </div>
            ${chk("HardPatch3ds", "set_3ds_hp")}
          </div>`;
      } else if (tab === "net") {
        body.innerHTML = `
          <div class="setting-section">
            <h4>${ico("watch")}<span>${this.esc(this.t("set_watch_hdr"))}</span></h4>
            ${chk("EnableWatchFolderSwitch", "set_enable_watch")}
            ${pathRow("WatchFolderSwitch", this.t("set_watch_sw"), "watch_switch", false)}
            ${chk("EnableWatchFolder3ds", "set_enable_watch")}
            ${pathRow("WatchFolder3ds", this.t("set_watch_3ds"), "watch_3ds", false)}
          </div>
          <div class="setting-section">
            <h4>${ico("rutracker")}<span>RuTracker</span></h4>
            <div class="field-block"><label class="field-label">${this.esc(this.t("rt_mirror"))}</label><input class="storm-input" data-sk="RuTrackerMirror" value="${this.esc(s.RuTrackerMirror || "")}"/></div>
            <div class="field-block"><label class="field-label">${this.esc(this.t("rt_proxy"))}</label><input class="storm-input" data-sk="RuTrackerProxy" value="${this.esc(s.RuTrackerProxy || "")}"/></div>
            <div class="field-block"><label class="field-label">${this.esc(this.t("rt_cookie"))}</label><input class="storm-input" type="password" data-sk="RuTrackerCookie" value="${this.esc(s.RuTrackerCookie || "")}"/></div>
            ${pathRow("RuTrackerDownloadFolder", this.t("rt_dl_folder"), "rutracker_dl", false)}
            ${chk("RuTrackerUseDoh", "rt_access_doh")}
            ${chk("RuTrackerAutoBuildTask", "rt_auto_build")}
            ${chk("RuTrackerDeleteSourceOnSuccess", "lbl_del_src")}
          </div>`;
      } else if (tab === "about") {
        const tel = this.telemetry || {};
        body.innerHTML = `
          <div class="setting-section" style="align-items:center;text-align:center">
            <img src="/assets/icon.png" style="width:68px;height:68px;border-radius:16px;box-shadow:0 8px 24px rgba(var(--accent-rgb),0.40)" alt="STORM"/>
            <h3 style="font-size:19px">STORM SWITCH BOX <span class="tabular">${this.esc(this.state.version || APP_VERSION)}</span></h3>
            <p style="color:var(--muted);max-width:560px;line-height:1.5">${this.esc(this.t("about_desc"))}</p>
            <div class="game-meta-row" style="justify-content:center">
              <span class="badge accent">${this.esc(tel.isPortable ? this.t("mode_portable") : this.t("mode_installed"))}</span>
              <span class="badge info tabular">${this.esc(this.t("sb_ram"))}: ${tel.rssMb ? tel.rssMb.toFixed(1) + " MB" : "-"}</span>
              <span class="badge tabular">${this.esc(this.t("sb_threads"))}: ${tel.threads || 4}</span>
              <span class="badge">${this.esc((tel.os || "windows") + " " + (tel.arch || "x86_64"))}</span>
            </div>
            <div style="display:flex;gap:8px;flex-wrap:wrap;justify-content:center;margin-top:6px">
              <button class="btn-3d btn-primary" id="btnCheckAppUpd" type="button">${ico("refresh")}<span>${this.esc(this.t("upd_title"))}</span></button>
              <button class="btn-3d btn-ghost" id="btnOpenGh" type="button">${ico("external")}<span>GitHub</span></button>
              <button class="btn-3d btn-ghost" id="btnOpenSgw" type="button">${ico("globe")}<span>STORM GAMES WORLD</span></button>
            </div>
            <p style="color:var(--muted);font-size:11.6px;margin-top:6px">${this.esc(this.t("about_credits"))}</p>
          </div>`;
        body.querySelector("#btnCheckAppUpd").onclick = async () => {
          this.toast("info", this.t("upd_checking"));
          const r = await this.ipc("check_updates");
          if (r.ok && r.data && r.data.has_update) this.openUpdateModal(r.data);
          else this.toast("ok", this.t("upd_up_to_date"));
        };
        body.querySelector("#btnOpenGh").onclick = () => this.ipc("open_external", { url: "https://github.com/ReiKatari/STORM_SWITCH_BOX" });
        body.querySelector("#btnOpenSgw").onclick = () => this.ipc("open_external", { url: "https://stormgamesworld.ru" });
      }

      body.querySelectorAll("[data-pick]").forEach((b) => {
        b.onclick = () => {
          if (b.dataset.ptype === "file") this.ipc("pick_files", { mode: b.dataset.pick });
          else this.ipc("pick_folder", { target: b.dataset.pick });
        };
      });
      body.querySelectorAll("[data-sk]").forEach((el) => {
        const k = el.dataset.sk;
        el.addEventListener("change", () => {
          if (el.type === "checkbox") s[k] = el.checked;
          else if (el.type === "range" || el.type === "number") s[k] = Number(el.value);
          else s[k] = el.value;
        });
      });
      window.StormUI.syncSelects(body);
      window.StormUI.syncRanges(body);
    },

    async saveSettingsAndClose() {
      const card = document.getElementById("settingsCard");
      const r = card.getBoundingClientRect();
      this.state.settings.SettingsModalW = Math.round(r.width);
      this.state.settings.SettingsModalH = Math.round(r.height);
      const res = await this.ipc("save_settings", this.state.settings);
      if (res.ok) {
        this.toast("ok", this.t("btn_saved"));
        document.getElementById("settingsModal").classList.add("hidden");
      } else {
        this.toast("err", res.error || "Save failed");
      }
    },

    // ==================== CANONICAL 560PX UPDATE MODAL ====================
    openUpdateModal(info) {
      if (!info) return;
      this.state.lastUpdate = info;
      const body = document.getElementById("updateBody");
      const foot = document.getElementById("updateFoot");
      const hasGh = !!info.github_download_url;
      const hasSgw = !!info.sgw_download_url;
      if (this.updMirror === "sgw" && !hasSgw && hasGh) this.updMirror = "github";
      if (this.updMirror === "github" && !hasGh && hasSgw) this.updMirror = "sgw";

      body.innerHTML = `
        <div class="upd-hero">
          <img src="/assets/icon.png" alt="STORM"/>
          <div>
            <div style="font-weight:800;font-size:15px">STORM SWITCH BOX</div>
            <div class="upd-ver-flow tabular">
              <span class="badge">${this.esc(info.current_version || APP_VERSION)}</span>
              <span>-></span>
              <span class="badge ok">${this.esc(info.latest_version || "")}</span>
            </div>
          </div>
        </div>
        <div class="upd-md">${this.esc(info.notes || "")}</div>
        <div class="upd-mirrors">
          <button class="upd-mirror ${this.updMirror === "github" ? "active" : ""}" id="umGh" type="button" ${hasGh ? "" : "disabled"}>
            <div style="font-weight:800">GitHub</div>
            <div style="font-size:11px;color:var(--muted)" class="tabular">${fmtBytes(info.github_asset_size || info.asset_size)}</div>
          </button>
          <button class="upd-mirror ${this.updMirror === "sgw" ? "active" : ""}" id="umSgw" type="button" ${hasSgw ? "" : "disabled"}>
            <div style="font-weight:800">STORM GAMES WORLD</div>
            <div style="font-size:11px;color:var(--muted)" class="tabular">${fmtBytes(info.sgw_asset_size)}</div>
          </button>
        </div>
        <div class="prog-track hidden" id="updProgWrap"><div class="prog-fill ok" id="updProgFill" style="width:0%"></div></div>
        <div id="updProgTxt" style="font-size:11.5px;color:var(--muted);text-align:center"></div>`;

      foot.innerHTML = `
        <button class="btn-3d btn-primary" id="btnUpdDo" type="button">${ico("download")}<span>${this.esc(this.t("upd_update"))}</span></button>
        <button class="btn-3d btn-ghost" id="btnUpdLater" type="button">${this.esc(this.t("upd_later"))}</button>
        <button class="btn-3d btn-ghost" id="btnUpdSkip" type="button">${this.esc(this.t("upd_skip"))}</button>
        <button class="btn-3d btn-ghost" id="btnUpdPage" type="button">${ico("external")}<span>${this.esc(this.t("upd_release_page"))}</span></button>`;

      body.querySelector("#umGh").onclick = () => { this.updMirror = "github"; this.openUpdateModal(info); };
      body.querySelector("#umSgw").onclick = () => { this.updMirror = "sgw"; this.openUpdateModal(info); };
      document.getElementById("btnUpdLater").onclick = () => document.getElementById("updateModal").classList.add("hidden");
      document.getElementById("btnUpdSkip").onclick = async () => {
        await this.ipc("skip_app_update", { version: info.latest_version });
        document.getElementById("updateModal").classList.add("hidden");
      };
      document.getElementById("btnUpdPage").onclick = () => {
        const u = this.updMirror === "sgw" ? (info.sgw_release_url || info.release_url) : (info.github_release_url || info.release_url);
        if (u) this.ipc("open_external", { url: u });
      };
      document.getElementById("btnUpdDo").onclick = async () => {
        const url = this.updMirror === "sgw" ? (info.sgw_download_url || info.download_url) : (info.github_download_url || info.download_url);
        const name = this.updMirror === "sgw" ? (info.sgw_asset_name || info.asset_name) : (info.github_asset_name || info.asset_name);
        if (!url) return;
        body.querySelector("#updProgWrap").classList.remove("hidden");
        await this.ipc("download_update", { url, assetName: name, notes: info.notes || "" });
      };

      document.getElementById("updateModal").classList.remove("hidden");
    },

    // Ambient Storm Canvas (active only in theme-storm)
    _canvasRaf: 0,
    updateCanvasState(enabled) {
      if (!enabled) {
        if (this._canvasRaf) cancelAnimationFrame(this._canvasRaf);
        this._canvasRaf = 0;
        return;
      }
      if (this._canvasRaf) return;
      const cv = document.getElementById("storm-canvas");
      const ctx = cv.getContext("2d");
      const pts = Array.from({ length: 34 }, () => ({
        x: Math.random() * window.innerWidth,
        y: Math.random() * window.innerHeight,
        r: 1.5 + Math.random() * 2.5,
        vx: -0.25 + Math.random() * 0.5,
        vy: -0.15 + Math.random() * 0.3,
      }));
      const tick = () => {
        cv.width = window.innerWidth;
        cv.height = window.innerHeight;
        ctx.clearRect(0, 0, cv.width, cv.height);
        ctx.fillStyle = "rgba(139, 92, 246, 0.25)";
        pts.forEach((p) => {
          p.x = (p.x + p.vx + cv.width) % cv.width;
          p.y = (p.y + p.vy + cv.height) % cv.height;
          ctx.beginPath();
          ctx.arc(p.x, p.y, p.r, 0, Math.PI * 2);
          ctx.fill();
        });
        this._canvasRaf = requestAnimationFrame(tick);
      };
      this._canvasRaf = requestAnimationFrame(tick);
    },

    connectSSE() {
      const es = new EventSource("/api/events");
      es.onmessage = (ev) => {
        try {
          const msg = JSON.parse(ev.data);
          const { event, payload } = msg;
          if (event === "state" && payload) {
            this.state = payload;
            this.applyTheme();
            this.refreshStatus();
            if (this.activePage === "tasks") this.renderTasks();
            if (this.activePage === "catalog") this.renderCatalog();
            if (this.activePage === "history") this.renderHistory();
            if (payload.transfers) window.StormModals.updateTransfers(payload.transfers);
          } else if (event === "toast" && payload) {
            if (payload.kind === "__TRANSFERS__") {
              window.StormModals.updateTransfers(JSON.parse(payload.text || "[]"));
            } else if (payload.kind === "__PICKED__") {
              window.StormModals.handlePicked(JSON.parse(payload.text || "{}"));
            } else if (payload.kind === "__SOUND__") {
              if (this.state.settings && this.state.settings.EnableSoundNotifications) window.StormUI.playChime();
            } else {
              const txt = payload.text === "already_running" ? this.t("already_running") : payload.text;
              this.toast(payload.kind, txt);
              this.logEvent(txt);
            }
          } else if (event === "task_progress" && payload) {
            this.patchTaskProgress(payload);
          } else if (event === "update_checked" && payload) {
            this.openUpdateModal(payload);
          } else if (event === "update_download" && payload) {
            const fill = document.getElementById("updProgFill");
            const txt = document.getElementById("updProgTxt");
            if (fill) fill.style.width = `${Number(payload.percent || 0).toFixed(1)}%`;
            if (txt) txt.textContent = payload.status === "downloading" ? `${Number(payload.percent || 0).toFixed(0)}%` : payload.status;
          } else if (event === "exit_confirm") {
            document.getElementById("exitConfirmModal").classList.remove("hidden");
          }
        } catch (_) {}
      };
    },

    bindEvents() {
      // Titlebar controls and dragging
      document.querySelectorAll("[data-drag]").forEach((el) => {
        el.addEventListener("mousedown", (e) => { if (e.button === 0) this.ipc("window_cmd", { action: "drag" }); });
        el.addEventListener("dblclick", () => this.ipc("window_cmd", { action: "maximize" }));
      });
      document.querySelectorAll("[data-resize]").forEach((el) => {
        el.addEventListener("mousedown", (e) => { if (e.button === 0) this.ipc("window_cmd", { action: el.dataset.resize }); });
      });
      document.getElementById("btnWinMin").onclick = () => this.ipc("window_cmd", { action: "minimize" });
      document.getElementById("btnWinMax").onclick = () => this.ipc("window_cmd", { action: "maximize" });
      document.getElementById("btnWinClose").onclick = () => this.ipc("window_cmd", { action: "close" });

      document.getElementById("btnToggleSidebar").onclick = () => {
        const collapsed = document.body.classList.toggle("sidebar-collapsed");
        this.state.settings.SidebarCollapsed = collapsed;
        this.ipc("save_settings", this.state.settings);
      };
      document.getElementById("btnQuickRuTracker").onclick = () => window.StormModals.openRuTracker();
      document.getElementById("btnQuickSender").onclick = () => window.StormModals.openSender();
      document.getElementById("btnQuickAuditor").onclick = () => window.StormModals.openAuditor();
      document.getElementById("btnQuickSettings").onclick = () => this.openSettingsModal();
      document.getElementById("btnUpdatePill").onclick = () => this.openUpdateModal(this.state.lastUpdate);

      // Sidebar Nav
      document.querySelectorAll(".nav-pill[data-page]").forEach((b) => {
        b.onclick = () => this.switchPage(b.dataset.page, b.dataset.mode);
      });
      document.getElementById("navOpenSettings").onclick = () => this.openSettingsModal();

      // Tasks Toolbar
      document.getElementById("btnAddFiles").onclick = () => this.ipc("pick_files", { mode: this.activeMode });
      document.getElementById("btnAddFolder").onclick = () => this.ipc("pick_folder", { target: "add_dir_task" });
      document.getElementById("selPlatform").onchange = () => this.populateFormatSelect();
      document.getElementById("btnStartAll").onclick = () => this.ipc("start_all_tasks");
      document.getElementById("btnPauseAll").onclick = () => this.ipc("pause_all_tasks");
      document.getElementById("btnCancelAll").onclick = () => this.ipc("cancel_all_tasks");
      document.getElementById("btnClearTasks").onclick = async () => {
        if (await window.StormUI.confirm(this.t("btn_clear"), this.t("empty_tasks"), this.t("btn_clear"), true)) {
          this.ipc("clear_tasks");
        }
      };
      document.getElementById("btnToTray").onclick = () => this.ipc("window_cmd", { action: "to_tray" });
      document.getElementById("btnTogglePane").onclick = () => {
        document.getElementById("taskBottomPane").classList.toggle("hidden");
      };
      document.getElementById("btnColumns").onclick = (e) => {
        const rect = e.currentTarget.getBoundingClientRect();
        const vis = (this.state.settings.ColumnVisibility) || {};
        const defaultOff = new Set(["comp", "files", "diff"]);
        const isVis = (k) => vis[k] !== undefined ? vis[k] !== false : !defaultOff.has(k);
        window.StormUI.openCtxMenu(rect.left, rect.bottom + 6, TASK_COLS.map(([k, lbl]) => ({
          icon: isVis(k) ? "check" : "minus",
          label: this.t(lbl),
          onClick: () => {
            this.state.settings.ColumnVisibility = Object.assign({}, vis, { [k]: !isVis(k) });
            this.ipc("save_settings", this.state.settings);
            this.renderTasks();
          }
        })));
      };
      document.getElementById("btnStudioMenu").onclick = (e) => {
        const rect = e.currentTarget.getBoundingClientRect();
        window.StormUI.openCtxMenu(rect.left, rect.bottom + 6, [
          { icon: "rutracker", label: this.t("tool_rutracker"), onClick: () => window.StormModals.openRuTracker() },
          { icon: "inspector", label: this.t("tool_inspector"), onClick: () => window.StormModals.openInspector() },
          { icon: "studio", label: this.t("tool_studio"), onClick: () => window.StormModals.openControlStudio() },
          { icon: "sender", label: this.t("tool_sender"), onClick: () => window.StormModals.openSender() },
          { icon: "auditor", label: this.t("tool_auditor"), onClick: () => window.StormModals.openAuditor() },
          { icon: "multicart", label: this.t("tool_multicart"), onClick: () => window.StormModals.openMultiCart() },
          { icon: "homebrew", label: this.t("tool_nro"), onClick: () => window.StormModals.openNroForwarder() },
          { sep: true },
          { icon: "errors", label: this.t("tool_errors"), onClick: () => window.StormModals.openErrorCodes() },
        ]);
      };
      document.getElementById("taskSearch").oninput = () => this.renderTasks();

      // Bottom Pane Tabs and Resize
      document.querySelectorAll(".bp-tab").forEach((b) => {
        b.onclick = () => {
          this.activeBpTab = b.dataset.bptab;
          document.querySelectorAll(".bp-tab").forEach((x) => x.classList.toggle("active", x === b));
          document.getElementById("bpParamsWrap").classList.toggle("hidden", this.activeBpTab !== "params");
          document.getElementById("bpEventsWrap").classList.toggle("hidden", this.activeBpTab !== "events");
          document.getElementById("btnCopyLog").classList.toggle("hidden", this.activeBpTab !== "events");
        };
      });
      document.getElementById("btnCopyLog").onclick = () => {
        this.ipc("copy_text", { text: this.eventLogs.join("\n") });
        this.toast("ok", this.t("btn_copied"));
      };
      const bpRes = document.getElementById("bpResize");
      bpRes.addEventListener("mousedown", (e) => {
        const startY = e.clientY;
        const pane = document.getElementById("taskBottomPane");
        const startH = pane.getBoundingClientRect().height;
        const onMove = (ev) => { pane.style.height = Math.max(110, Math.min(480, startH + (startY - ev.clientY))) + "px"; };
        const onUp = () => { window.removeEventListener("mousemove", onMove); window.removeEventListener("mouseup", onUp); };
        window.addEventListener("mousemove", onMove);
        window.addEventListener("mouseup", onUp);
      });

      // Library
      document.getElementById("btnLibSearch").onclick = () => this.queryLibrary(1);
      document.getElementById("libSearch").addEventListener("keydown", (e) => { if (e.key === "Enter") this.queryLibrary(1); });
      document.getElementById("libSystem").onchange = () => this.queryLibrary(1);
      document.getElementById("libGenre").onchange = () => this.queryLibrary(1);
      document.getElementById("libSort").onchange = () => this.queryLibrary(1);
      document.getElementById("btnLibPrev").onclick = () => { if (this.libPage > 1) this.queryLibrary(this.libPage - 1); };
      document.getElementById("btnLibNext").onclick = () => { if (this.libPage < this.libTotalPages) this.queryLibrary(this.libPage + 1); };

      // Catalog
      document.getElementById("btnScanFolders").onclick = () => {
        const dirs = (this.state.settings.CatalogFolders) || [];
        const b = window.StormUI.openModal(
          this.t("cat_folders"),
          `<div style="display:flex;flex-direction:column;gap:7px">
            ${dirs.map((d, i) => `<div class="field-row"><span class="mono grow" style="font-size:12px">${this.esc(d)}</span><button class="storm-sq-btn storm-sq-xs danger" data-delf="${i}" type="button">${ico("trash")}</button></div>`).join("") || `<div style="color:var(--muted)">-</div>`}
          </div>`,
          "modal-sm",
          `<button class="btn-3d btn-primary" id="cfAdd" type="button">${ico("add_folder")}<span>${this.esc(this.t("btn_add_folder"))}</span></button>
           <button class="btn-3d btn-ghost" id="cfClose" type="button">${this.esc(this.t("btn_close"))}</button>`,
          "folder"
        );
        b.querySelectorAll("[data-delf]").forEach((btn) => {
          btn.onclick = async () => {
            this.state.settings.CatalogFolders.splice(Number(btn.dataset.delf), 1);
            await this.ipc("save_settings", this.state.settings);
            window.StormModals.closeModal();
          };
        });
        document.getElementById("cfAdd").onclick = () => { this.ipc("pick_folder", { target: "catalog" }); window.StormModals.closeModal(); };
        document.getElementById("cfClose").onclick = window.StormModals.closeModal;
      };
      document.getElementById("btnRescanCatalog").onclick = () => this.ipc("scan_catalog");
      document.getElementById("btnSyncTitleDb").onclick = async () => {
        const r = await this.ipc("sync_titledb");
        this.toast(r.ok ? "ok" : "err", r.ok ? `TitleDB: ${r.data.count}` : r.error);
      };
      document.getElementById("btnCheckCatUpdates").onclick = async () => {
        const r = await this.ipc("check_catalog_updates");
        if (r.ok) this.toast("ok", `${this.t("cat_upd_found")}: ${r.data.found}`);
      };
      document.getElementById("btnCatOnlyUpd").onclick = (e) => {
        this.catOnlyUpdates = !this.catOnlyUpdates;
        e.currentTarget.classList.toggle("active", this.catOnlyUpdates);
        this.renderCatalog();
      };
      document.getElementById("btnCatSkipped").onclick = () => {
        const map = (this.state.settings && this.state.settings.SkippedRuTrackerUpdates) || {};
        const entries = Object.entries(map);
        const b = window.StormUI.openModal(
          this.t("cat_skipped"),
          entries.length ? entries.map(([tid, sig]) => `<div class="field-row"><span class="mono grow">${this.esc(tid)} · ${this.esc(sig)}</span><button class="btn-3d btn-sm btn-ghost" data-unskip="${this.esc(tid)}" type="button">${this.esc(this.t("btn_reset"))}</button></div>`).join("") : `<div style="color:var(--muted)">0</div>`,
          "modal-sm",
          `<button class="btn-3d btn-danger" id="unskipAll" type="button">${this.esc(this.t("btn_clear"))}</button><button class="btn-3d btn-ghost" id="unskipClose" type="button">${this.esc(this.t("btn_close"))}</button>`,
          "catalog"
        );
        b.querySelectorAll("[data-unskip]").forEach((btn) => {
          btn.onclick = async () => { await this.ipc("skip_catalog_update", { titleId: btn.dataset.unskip, clear: true }); window.StormModals.closeModal(); };
        });
        document.getElementById("unskipAll").onclick = async () => { await this.ipc("skip_catalog_update", { clear: true }); window.StormModals.closeModal(); };
        document.getElementById("unskipClose").onclick = window.StormModals.closeModal;
      };
      document.getElementById("btnCatErrors").onclick = () => window.StormModals.openErrorCodes();
      document.querySelectorAll("[data-cplat]").forEach((b) => {
        b.onclick = () => {
          this.catPlatform = b.dataset.cplat;
          document.querySelectorAll("[data-cplat]").forEach((x) => x.classList.toggle("active", x === b));
          this.renderCatalog();
        };
      });
      document.getElementById("catSearch").oninput = () => this.renderCatalog();

      // History
      document.getElementById("histSearch").oninput = () => this.renderHistory();
      document.getElementById("histOpFilter").onchange = () => this.renderHistory();
      document.getElementById("histStFilter").onchange = () => this.renderHistory();
      document.getElementById("btnClearHistory").onclick = async () => {
        if (await window.StormUI.confirm(this.t("btn_clear"), this.t("nav_history"), this.t("btn_clear"), true)) {
          this.ipc("clear_history");
        }
      };

      // Settings, Update and Exit Modals
      document.getElementById("btnModalClose").onclick = window.StormModals.closeModal;
      document.getElementById("btnSettingsSave").onclick = () => this.saveSettingsAndClose();
      document.getElementById("btnSettingsClose").onclick = () => document.getElementById("settingsModal").classList.add("hidden");
      document.getElementById("btnConfirmExit").onclick = () => this.ipc("confirm_exit");
      document.getElementById("btnCancelExit").onclick = () => document.getElementById("exitConfirmModal").classList.add("hidden");

      // Click outside backdrop closes modals
      ["modalBackdrop", "settingsModal", "updateModal", "exitConfirmModal"].forEach((id) => {
        const el = document.getElementById(id);
        let downOnBd = false;
        el.addEventListener("pointerdown", (e) => { downOnBd = (e.target === el); });
        el.addEventListener("click", (e) => { if (downOnBd && e.target === el) el.classList.add("hidden"); downOnBd = false; });
      });

      // Resizable Settings Modal grips
      const sc = document.getElementById("settingsCard");
      sc.querySelectorAll("[data-mres]").forEach((g) => {
        g.addEventListener("mousedown", (e) => {
          e.preventDefault();
          const dir = g.dataset.mres;
          const sx = e.clientX, sy = e.clientY;
          const rect = sc.getBoundingClientRect();
          const onMove = (ev) => {
            if (dir.includes("e")) sc.style.width = Math.max(620, Math.min(window.innerWidth - 32, rect.width + (ev.clientX - sx))) + "px";
            if (dir.includes("w")) sc.style.width = Math.max(620, Math.min(window.innerWidth - 32, rect.width - (ev.clientX - sx))) + "px";
            if (dir.includes("s")) sc.style.height = Math.max(460, Math.min(window.innerHeight - 32, rect.height + (ev.clientY - sy))) + "px";
            if (dir.includes("n")) sc.style.height = Math.max(460, Math.min(window.innerHeight - 32, rect.height - (ev.clientY - sy))) + "px";
          };
          const onUp = () => { window.removeEventListener("mousemove", onMove); window.removeEventListener("mouseup", onUp); };
          window.addEventListener("mousemove", onMove);
          window.addEventListener("mouseup", onUp);
        });
      });

      // Close context menu on outside click and hierarchical Escape
      document.addEventListener("pointerdown", (e) => {
        if (!e.target.closest("#ctxMenu")) window.StormUI.closeCtxMenu();
      });
      document.addEventListener("keydown", (e) => {
        if (e.key === "Escape") {
          if (document.getElementById("stormSelectPortal")) { window.StormUI.closeSelectMenu(); return; }
          const cm = document.getElementById("ctxMenu");
          if (cm && !cm.classList.contains("hidden")) { window.StormUI.closeCtxMenu(); return; }
          for (const id of ["exitConfirmModal", "updateModal", "settingsModal", "modalBackdrop"]) {
            const el = document.getElementById(id);
            if (el && !el.classList.contains("hidden")) { el.classList.add("hidden"); return; }
          }
        } else if (this.activePage === "guide" && window.STORM_GUIDE) {
          if (e.key === "ArrowLeft") window.STORM_GUIDE.step(-1, this);
          if (e.key === "ArrowRight") window.STORM_GUIDE.step(1, this);
        }
      });

      // Drag overlay feedback
      let dragDepth = 0;
      window.addEventListener("dragenter", (e) => { e.preventDefault(); dragDepth++; document.getElementById("dragOverlay").classList.remove("hidden"); });
      window.addEventListener("dragover", (e) => e.preventDefault());
      window.addEventListener("dragleave", () => { dragDepth = Math.max(0, dragDepth - 1); if (!dragDepth) document.getElementById("dragOverlay").classList.add("hidden"); });
      window.addEventListener("drop", (e) => { e.preventDefault(); dragDepth = 0; document.getElementById("dragOverlay").classList.add("hidden"); });
    },

    async init() {
      const qs = new URLSearchParams(window.location.search);
      if (qs.get("token")) this.token = qs.get("token");
      if (window.StormIcons) window.StormIcons.hydrate(document);
      this.bindEvents();

      const res = await this.ipc("get_state");
      if (res.ok && res.data) {
        this.state = res.data;
      }
      this.applyTheme();
      this.populateFormatSelect();
      this.refreshStatus();
      this.renderTasks();
      this.connectSSE();

      // Poll live telemetry (RAM / CPU threads / Portable) every 5s
      const pullTel = async () => {
        const tr = await this.ipc("telemetry");
        if (tr.ok && tr.data) { this.telemetry = tr.data; this.refreshFooter(); }
      };
      pullTel();
      setInterval(pullTel, 5000);
    }
  };

  window.STORM_APP = APP;
  document.addEventListener("DOMContentLoaded", () => APP.init());
})();

/* STORM SWITCH BOX 10.9.0 - STORM HYPER VELVET 2.0.0 Unified Frontend Controller (9 Themes, 13 Jewel Accents, 11 Offline Fonts, 16 Langs + Auto) */
(function () {
  "use strict";

  const APP_VERSION = "10.9.0";
  const ico = (name, cls) => (window.StormIcons ? window.StormIcons.get(name, cls) : "");
  const fmtBytes = (b) => window.StormUI.fmtBytes(b);
  const fmtSpeed = (b) => window.StormUI.fmtSpeed(b);

  // 16 languages sorted alphabetically by native name (Law #14 / #26)
  function detectOsLangFromState() {
    const st = window.STORM_APP && window.STORM_APP.state;
    if (st && st.osLang) return st.osLang;
    const nav = (navigator.language || "en").toLowerCase();
    if (nav.startsWith("pt")) return "pt-BR";
    if (nav.startsWith("zh")) return "zh";
    return nav.split("-")[0] || "en";
  }

  const LANG_OPTIONS = [
    ["auto", "Auto (OS)"],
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

  // Canonical 9 ALL-CAPS STORM Theme Names (Standard §6 and Law #59)
  const THEMES = [
    ["midnight", "STORM MIDNIGHT", "#1c1538"],
    ["night", "STORM NIGHT", "#000000"],
    ["dark", "STORM DARK", "#1c1c20"],
    ["day", "STORM DAY", "#eef3fa"],
    ["fantasy", "STORM FANTASY", "#281936"],
    ["cyberpunk", "STORM CYBERPUNK", "#171029"],
    ["warhammer", "STORM WARHAMMER 40K", "#211e1d"],
    ["elemental", "STORM ELEMENTAL", "#14242b"],
    ["storm", "STORM", "#182342"],
  ];

  // Canonical 13 STORM HYPER VELVET 2.0.0 Accents (Harmonized WCAG AA >= 4.5:1 Jewel Gradients, #ffffff fg)
  const ACCENTS = [
    ["violet", "#8b5cf6", "139, 92, 246", "#ffffff", "Violet", "#7c3aed", "#6d28d9"],
    ["cyan", "#06b6d4", "6, 182, 212", "#ffffff", "Cyan", "#0e7490", "#155e75"],
    ["blue", "#3b82f6", "59, 130, 246", "#ffffff", "Electric Blue", "#2563eb", "#1d4ed8"],
    ["indigo", "#6366f1", "99, 102, 241", "#ffffff", "Royal Indigo", "#4f46e5", "#4338ca"],
    ["teal", "#14b8a6", "20, 184, 166", "#ffffff", "Teal Mint", "#0f766e", "#115e59"],
    ["emerald", "#10b981", "16, 185, 129", "#ffffff", "Emerald Green", "#047857", "#065f46"],
    ["lime", "#84cc16", "132, 204, 22", "#ffffff", "Neon Lime", "#4d7c0f", "#3f6212"],
    ["amber", "#f59e0b", "245, 158, 11", "#ffffff", "Amber Gold", "#b45309", "#92400e"],
    ["orange", "#f97316", "249, 115, 22", "#ffffff", "Solar Orange", "#c2410c", "#9a3412"],
    ["crimson", "#ef4444", "239, 68, 68", "#ffffff", "Crimson Red", "#dc2626", "#b91c1c"],
    ["rose", "#f43f5e", "244, 63, 94", "#ffffff", "Rose Pink", "#e11d48", "#be123c"],
    ["pink", "#ec4899", "236, 72, 153", "#ffffff", "Magenta Fuchsia", "#db2777", "#be185d"],
    ["platinum", "#e2e8f0", "226, 232, 240", "#ffffff", "Platinum Silver", "#475569", "#334155"],
  ];

  // 11 Distinct Offline Font Stacks (Century Gothic + 9 bundled .woff2 @font-face families + System UI)
  const FONT_ALIASES = {
    segoe: "jakarta",
    roboto: "geist",
    firacode: "outfit",
    geologica: "montserrat",
    comfortaa: "rubik",
    orbitron: "rajdhani",
  };
  const LANG_FALLBACK_STACK = '"Segoe UI", "Noto Sans CJK SC", "Noto Sans CJK JP", "Noto Sans Devanagari", "Noto Sans Arabic", "Noto Nastaliq Urdu", "Noto Sans Bengali", system-ui, sans-serif';
  const FONTS = [
    ["century", "Century Gothic", `"Century Gothic", "Outfit", "Inter", ${LANG_FALLBACK_STACK}`],
    ["inter", "Inter", `"Inter", ${LANG_FALLBACK_STACK}`],
    ["jakarta", "Plus Jakarta Sans", `"Plus Jakarta Sans", "Inter", ${LANG_FALLBACK_STACK}`],
    ["geist", "Geist", `"Geist", "Inter", ${LANG_FALLBACK_STACK}`],
    ["manrope", "Manrope", `"Manrope", ${LANG_FALLBACK_STACK}`],
    ["outfit", "Outfit", `"Outfit", "Inter", ${LANG_FALLBACK_STACK}`],
    ["montserrat", "Montserrat", `"Montserrat", "Inter", ${LANG_FALLBACK_STACK}`],
    ["rubik", "Rubik", `"Rubik", "Inter", ${LANG_FALLBACK_STACK}`],
    ["rajdhani", "Rajdhani", `"Rajdhani", "Inter", ${LANG_FALLBACK_STACK}`],
    ["jetbrains", "JetBrains Mono", '"JetBrains Mono", "Consolas", "Courier New", monospace'],
    ["system", "System UI", `"Segoe UI", system-ui, -apple-system, "Roboto", ${LANG_FALLBACK_STACK}`],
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
    ["romfs", "col_romfs"],
    ["exefs", "col_exefs"],
    ["saves", "col_saves"],
    ["status", "col_status"],
    ["progress", "col_progress"],
    ["actions", "col_actions"],
  ];

  const SETTINGS_TABS = ["appearance", "general", "switch", "switch2", "3ds", "net", "about"];

  const NINTENDO_SYSTEMS_19 = [
    "Nintendo Color TV-Game",
    "Nintendo Game & Watch",
    "NES / Famicom",
    "Famicom Disk System",
    "Game Boy",
    "SNES / Super Famicom",
    "Satellaview (BS-X)",
    "Virtual Boy",
    "Nintendo 64",
    "Game Boy Color",
    "Game Boy Advance",
    "Pokemon mini",
    "Nintendo GameCube",
    "Nintendo DS",
    "Wii",
    "Nintendo 3DS",
    "Wii U",
    "Nintendo Switch",
    "Nintendo Switch 2",
  ];

  const RSV_PRESETS = [
    [1509949440, "FW 23.0 (1509949440)"],
    [1442840576, "FW 22.0 (1442840576)"],
    [1375731712, "FW 21.0 (1375731712)"],
    [1308622848, "FW 20.0 (1308622848)"],
    [1241513984, "FW 19.0 (1241513984)"],
    [268435656, "FW 18.0 (268435656)"],
    [251658240, "FW 17.0 (251658240)"],
    [234880824, "FW 16.0 (234880824)"],
    [218103408, "FW 15.0 (218103408)"],
    [134217728, "FW 10.0 (134217728)"],
    [65796, "FW 1.0 (65796)"],
  ];

  const VERIFY_COLS = [
    ["icon", "col_icon"],
    ["task", "col_task"],
    ["ver_type", "ver_type"],
    ["ver_tid", "ver_tid"],
    ["ver_ver", "ver_ver"],
    ["src_sz", "col_src_sz"],
    ["ver_struct", "ver_struct"],
    ["ver_saves", "ver_saves"],
    ["ver_result", "ver_result"],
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
    switch: ["NSZ", "NSP", "XCZ", "XCI", "NSP + NSZ", "XCI + XCZ"],
    switch2: ["NSZ", "NSP", "NUP", "NSP + NSZ"],
    "3ds": ["ZCCI", "ZCXI", "ZCIA", "Z3DSX", "Z3DS", "BCCI", "BCXI", "BCIA", "3DS", "CCI", "CXI", "CIA", "3DSX", "3DS + CIA", "3DS + ZCCI"],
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
      dataDir: "",
    },
    token: "",
    activePage: "tasks",
    activeMode: "update",
    selectedTaskId: null,
    activeBpTab: "params",
    eventLogs: [],
    catPlatform: "all",
    mobileDrawerOpen: false,
    isMobileViewport() { return window.innerWidth <= 860; },
    catOnlyUpdates: false,
    libPage: 1,
    libTotalPages: 1,
    libTotal: 0,
    libPageSize: 48,
    settingsTab: "appearance",
    updMirror: "github",
    telemetry: null,
    _pendingPickMode: null,
    _pendingPickCtx: null,

    esc(s) {
      return String(s == null ? "" : s)
        .replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;")
        .replace(/"/g, "&quot;").replace(/'/g, "&#39;");
    },

    lang() {
      const raw = (this.state.settings && this.state.settings.Language) || "auto";
      if (!raw || raw === "auto") {
        const det = detectOsLangFromState();
        return (window.STORM_I18N && window.STORM_I18N[det]) ? det : "en";
      }
      return raw;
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

    logEvent(msg, level) {
      const ts = new Date().toLocaleTimeString([], { hour: "2-digit", minute: "2-digit", second: "2-digit", hour12: false });
      const lvl = level || (/error|fail|ошибк/i.test(msg) ? "err" : /warn|вним/i.test(msg) ? "warn" : /ok|done|saved|готов|сохран/i.test(msg) ? "ok" : "info");
      this.eventLogs.unshift({ ts, msg, lvl });
      if (this.eventLogs.length > 250) this.eventLogs.pop();
      this.renderEventLog();
    },

    renderEventLog() {
      const el = document.getElementById("bpEventLog");
      if (!el) return;
      if (!this.eventLogs.length) {
        el.innerHTML = `<div style="color:var(--muted)">${this.esc(this.t("no_logs"))}</div>`;
        return;
      }
      el.innerHTML = this.eventLogs.map((e) => `<div class="ev-line ${e.lvl}">[${this.esc(e.ts)}] ${this.esc(e.msg)}</div>`).join("");
    },

    applyTheme() {
      const s = this.state.settings || {};
      const theme = s.AppTheme || "midnight";
      const accentKey = s.AccentColorTheme || "violet";
      const rawFontKey = s.AppFont || "century";
      const fontKey = FONT_ALIASES[rawFontKey] || rawFontKey;
      const lang = this.lang();
      const scale = s.UiScale || "auto";
      const wasLowRam = document.body.classList.contains("low-ram");

      document.body.className = `theme-${theme} font-${fontKey}`;
      if (wasLowRam) document.body.classList.add("low-ram");
      const isMob = this.isMobileViewport();
      const collapsed = isMob ? !this.mobileDrawerOpen : !!s.SidebarCollapsed;
      if (collapsed) document.body.classList.add("sidebar-collapsed");
      const scrim = document.getElementById("sidebarScrim");
      if (scrim) scrim.classList.toggle("hidden", !isMob || collapsed);

      const fontObj = FONTS.find((f) => f[0] === fontKey) || FONTS[0];
      document.documentElement.style.setProperty("--font-family", fontObj[2]);

      const acc = ACCENTS.find((a) => a[0] === accentKey) || ACCENTS[0];
      document.documentElement.style.setProperty("--accent", acc[1]);
      document.documentElement.style.setProperty("--accent-rgb", acc[2]);
      document.documentElement.style.setProperty("--accent-fg", "#ffffff");
      document.documentElement.style.setProperty("--s-btn-top", acc[5] || "#7c3aed");
      document.documentElement.style.setProperty("--s-btn-bot", acc[6] || "#6d28d9");

      const scaleMap = { auto: "1", "90": "0.9", "100": "1", "110": "1.1", "125": "1.25" };
      document.documentElement.style.setProperty("--ui-scale", scaleMap[scale] || "1");

      document.documentElement.lang = lang;
      document.documentElement.dir = (lang === "ar" || lang === "ur") ? "rtl" : "ltr";

      const lsSidebarW = (() => {
        try { return Number(localStorage.getItem("storm_sb_sidebar_width") || 0); } catch (_) { return 0; }
      })();
      const sbWidth = (s.SidebarWidth && Number(s.SidebarWidth) > 0)
        ? s.SidebarWidth
        : (lsSidebarW > 0 ? lsSidebarW : 272);
      this.applySidebarWidth(sbWidth);

      this.translateDOM();
      this.promoteTooltips(document);
      const reduced = window.matchMedia && window.matchMedia("(prefers-reduced-motion: reduce)").matches;
      this.updateCanvasState(theme === "storm" && !reduced && !wasLowRam);
    },

    applySidebarWidth(widthPx) {
      const raw = Number(widthPx);
      const w = (Number.isFinite(raw) && raw > 0)
        ? Math.max(224, Math.min(420, Math.round(raw)))
        : 272;
      document.documentElement.style.setProperty("--sidebar-width", `${w}px`);
      const resizer = document.getElementById("sidebarResizer");
      if (resizer) resizer.setAttribute("aria-valuenow", String(w));
      return w;
    },

    persistSettingsSilent() {
      if (!this.state || !this.state.settings) return;
      this.ipc("save_settings", this.state.settings);
    },

    rememberLastOutPath(opKey, fileOrDirPath) {
      if (!opKey || !fileOrDirPath || !this.state || !this.state.settings) return;
      let clean = String(fileOrDirPath).trim();
      if (!clean) return;
      if (/\.[a-z0-9]{2,5}$/i.test(clean)) {
        const idx = Math.max(clean.lastIndexOf("\\"), clean.lastIndexOf("/"));
        if (idx > 0) clean = clean.slice(0, idx);
      }
      this.state.settings.LastOutPaths = Object.assign({}, this.state.settings.LastOutPaths || {}, { [opKey]: clean });
      this.persistSettingsSilent();
    },

    closeStormCtxMenu() {
      const m = document.getElementById("stormCtxMenu");
      if (m) m.classList.add("hidden");
    },

    openStormCtxMenu(x, y, items) {
      this.closeStormCtxMenu();
      if (window.StormUI && window.StormUI.closeCtxMenu) window.StormUI.closeCtxMenu();
      let m = document.getElementById("stormCtxMenu");
      if (!m) {
        m = document.createElement("div");
        m.id = "stormCtxMenu";
        m.className = "storm-ctx-menu hidden";
        document.body.appendChild(m);
      }
      m.innerHTML = "";
      items.forEach((it) => {
        if (!it) return;
        if (it.sep) {
          const s = document.createElement("div");
          s.className = "storm-ctx-sep";
          m.appendChild(s);
          return;
        }
        if (it.hdr) {
          const h = document.createElement("div");
          h.className = "storm-ctx-hdr";
          h.textContent = it.hdr;
          m.appendChild(h);
          return;
        }
        const b = document.createElement("button");
        b.type = "button";
        b.className = "storm-ctx-item" + (it.danger ? " danger" : "");
        if (it.disabled) b.disabled = true;
        b.innerHTML = (it.icon ? ico(it.icon) : "") + `<span>${this.esc(it.label)}</span>`;
        b.onclick = () => {
          this.closeStormCtxMenu();
          if (!it.disabled && it.onClick) it.onClick();
        };
        m.appendChild(b);
      });
      m.classList.remove("hidden");
      const rect = m.getBoundingClientRect();
      const px = Math.min(x, window.innerWidth - rect.width - 10);
      const py = Math.min(y, window.innerHeight - rect.height - 10);
      m.style.left = Math.max(8, px) + "px";
      m.style.top = Math.max(8, py) + "px";
    },

    async copyCoverImage(url, fallbackPath) {
      if (url && /^data:image\//i.test(url)) {
        const rr = await this.ipc("copy_image_to_clipboard", { dataUrl: url });
        if (rr.ok) { this.toast("ok", this.t("cat_cover_copied")); return; }
      }
      if (url) {
        try {
          const resp = await fetch(url);
          if (resp.ok) {
            const blob = await resp.blob();
            const dataUrl = await new Promise((resolve, reject) => {
              const fr = new FileReader();
              fr.onload = () => resolve(fr.result);
              fr.onerror = reject;
              fr.readAsDataURL(blob);
            });
            const rr = await this.ipc("copy_image_to_clipboard", { dataUrl });
            if (rr.ok) { this.toast("ok", this.t("cat_cover_copied")); return; }
            if (navigator.clipboard && window.ClipboardItem) {
              let pngBlob = blob;
              if (blob.type !== "image/png") {
                const bmp = await createImageBitmap(blob);
                const cv = document.createElement("canvas");
                cv.width = bmp.width;
                cv.height = bmp.height;
                cv.getContext("2d").drawImage(bmp, 0, 0);
                pngBlob = await new Promise((res) => cv.toBlob(res, "image/png"));
              }
              if (pngBlob) {
                await navigator.clipboard.write([new ClipboardItem({ "image/png": pngBlob })]);
                this.toast("ok", this.t("cat_cover_copied"));
                return;
              }
            }
          }
        } catch (_) {}
      }
      if (fallbackPath) {
        const rr = await this.ipc("copy_image_to_clipboard", { path: fallbackPath });
        if (rr.ok) { this.toast("ok", this.t("cat_cover_copied")); return; }
      }
      this.toast("warn", this.t("btn_copy") + ": failed");
    },

    openTaskFilesModal(t) {
      const renderList = () => {
        const live = (this.state.tasks || []).find((x) => x.id === t.id) || t;
        const paths = live.input_paths || [];
        const dispName = (this.lang() === "ru" && live.title_ru) ? live.title_ru : (live.title_en || live.name);
        const bodyHtml = `<div style="margin-bottom:8px;font-weight:700;color:var(--muted)">${this.esc(dispName)} (${paths.length})</div>
          <div class="task-files-list">${paths.length
            ? paths.map((p, idx) => `<div class="task-file-row"><span class="mono">${this.esc(p)}</span><button type="button" class="storm-sq-btn storm-sq-xs danger" data-tfr-idx="${idx}" data-tfr-path="${this.esc(p)}" data-tip="${this.esc(this.t("btn_delete"))}">${ico("trash")}</button></div>`).join("")
            : `<div style="color:var(--muted);padding:10px;text-align:center">${this.esc(this.t("task_files_empty"))}</div>`}</div>`;
        const b = window.StormUI.openModal(
          this.t("task_files_title"),
          bodyHtml,
          "modal-lg",
          `<button class="btn-3d btn-ghost" id="tfClose" type="button">${this.esc(this.t("btn_close"))}</button>`,
          "folder"
        );
        b.querySelectorAll("[data-tfr-idx]").forEach((btn) => {
          btn.onclick = async () => {
            const p = btn.dataset.tfrPath;
            const idx = Number(btn.dataset.tfrIdx);
            const rr = await this.ipc("remove_task_input_file", { id: live.id, path: p, index: idx });
            if (!rr.ok) { this.toast("err", rr.error || "Remove failed"); return; }
            if (live.input_paths) {
              live.input_paths = live.input_paths.filter((_, i) => i !== idx);
              live.files_count = live.input_paths.length;
              if (rr.data && typeof rr.data.inputSize === "number") live.input_size = rr.data.inputSize;
            }
            this._tasksStructKey = "";
            this.renderTasks();
            renderList();
          };
        });
        document.getElementById("tfClose").onclick = window.StormModals.closeModal;
      };
      renderList();
    },

    openVersionOverrideModal(c) {
      const title = (this.lang() === "ru" && c.title_ru) ? c.title_ru : (c.title_en || c.title_ru);
      const curVer = String(c.display_version || c.version || "1.0.0").replace(/^[vV]/, "");
      const b = window.StormUI.openModal(
        this.t("cat_override_ver"),
        `<div style="font-size:12px;color:var(--muted);margin-bottom:8px">${this.esc(title)}</div>
         <div class="field-block">
           <label class="field-label">${this.esc(this.t("cat_override_ver_desc"))}</label>
           <input class="storm-input mono" id="ovVerInput" value="${this.esc(curVer)}" placeholder="1.2.3"/>
         </div>`,
        "modal-sm",
        `<button class="btn-3d btn-primary" id="ovSave" type="button">${this.esc(this.t("btn_save"))}</button>
         <button class="btn-3d btn-danger" id="ovClear" type="button">${this.esc(this.t("cat_override_clear"))}</button>
         <button class="btn-3d btn-ghost" id="ovCancel" type="button">${this.esc(this.t("btn_cancel"))}</button>`,
        "catalog"
      );
      document.getElementById("ovCancel").onclick = window.StormModals.closeModal;
      document.getElementById("ovSave").onclick = async () => {
        const ver = b.querySelector("#ovVerInput").value.trim().replace(/^[vV]/, "");
        if (!ver) return;
        const rr = await this.ipc("set_catalog_version_override", { titleId: c.title_id || "", path: c.path || "", version: ver, clear: false });
        if (rr.ok) { this.toast("ok", this.t("btn_saved")); window.StormModals.closeModal(); }
        else this.toast("err", rr.error || "Error");
      };
      document.getElementById("ovClear").onclick = async () => {
        const rr = await this.ipc("set_catalog_version_override", { titleId: c.title_id || "", path: c.path || "", version: "", clear: true });
        if (rr.ok) { this.toast("ok", this.t("btn_saved")); window.StormModals.closeModal(); }
        else this.toast("err", rr.error || "Error");
      };
    },

    translateDOM() {
      document.querySelectorAll("[data-i18n]").forEach((el) => {
        el.textContent = this.t(el.getAttribute("data-i18n"));
      });
      document.querySelectorAll("[data-i18n-placeholder]").forEach((el) => {
        el.setAttribute("placeholder", this.t(el.getAttribute("data-i18n-placeholder")));
      });
      document.querySelectorAll("[data-i18n-title]").forEach((el) => {
        const txt = this.t(el.getAttribute("data-i18n-title"));
        el.setAttribute("data-tip", txt);
        el.removeAttribute("title");
        if (!el.textContent.trim()) el.setAttribute("aria-label", txt);
      });
      const ps = document.getElementById("libPageSize");
      if (ps) {
        ps.dataset.ssEnhanced = "";
        const oldWrap = ps.closest(".storm-select-wrap");
        if (oldWrap && oldWrap.parentNode) {
          oldWrap.parentNode.insertBefore(ps, oldWrap);
          oldWrap.remove();
        }
        window.StormUI.syncSelects(ps.parentNode);
      }
      this.refreshFooter();
    },

    promoteTooltips(root) {
      const scope = root || document;
      scope.querySelectorAll("[title]").forEach((el) => {
        const t = el.getAttribute("title");
        if (t && t.trim()) {
          const clean = t.trim();
          el.setAttribute("data-tip", clean);
          el.removeAttribute("title");
          if (!el.textContent.trim() && !el.getAttribute("aria-label")) {
            el.setAttribute("aria-label", clean);
          }
        }
      });
      scope.querySelectorAll("[data-tip]").forEach((el) => {
        const tip = el.getAttribute("data-tip");
        if (tip && tip.trim() && !el.textContent.trim() && !el.getAttribute("aria-label")) {
          el.setAttribute("aria-label", tip.trim());
        }
      });
    },

    initTooltips() {
      const tip = document.getElementById("stormTooltip");
      if (!tip) return;
      if (window.matchMedia && window.matchMedia("(pointer: coarse)").matches) return;
      let activeEl = null;
      const show = (el, x, y) => {
        const txt = el.getAttribute("data-tip") || el.getAttribute("title");
        if (!txt || !txt.trim()) return;
        if (el.hasAttribute("title")) { el.setAttribute("data-tip", txt); el.removeAttribute("title"); }
        tip.textContent = txt;
        tip.classList.remove("hidden");
        const r = tip.getBoundingClientRect();
        const px = Math.min(Math.max(8, x + 12), window.innerWidth - r.width - 10);
        const py = (y + 18 + r.height > window.innerHeight - 10) ? Math.max(8, y - r.height - 10) : y + 18;
        tip.style.left = px + "px";
        tip.style.top = py + "px";
      };
      const hide = () => { activeEl = null; tip.classList.add("hidden"); };
      document.addEventListener("mouseover", (e) => {
        const el = e.target.closest("[data-tip],[title]");
        if (!el) { hide(); return; }
        activeEl = el;
        show(el, e.clientX, e.clientY);
      });
      document.addEventListener("mousemove", (e) => {
        if (!activeEl) return;
        show(activeEl, e.clientX, e.clientY);
      });
      document.addEventListener("mouseout", (e) => {
        if (activeEl && (!e.relatedTarget || !activeEl.contains(e.relatedTarget))) hide();
      });
      document.addEventListener("focusin", (e) => {
        const el = e.target.closest && e.target.closest("[data-tip],[title]");
        if (!el) return;
        const r = el.getBoundingClientRect();
        activeEl = el;
        show(el, r.left + r.width / 2, r.bottom);
      });
      document.addEventListener("focusout", hide);
      document.addEventListener("pointerdown", hide);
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

      const tasks = this.state.tasks || [];
      Object.keys(OP_KEYS).forEach((op) => {
        const b = document.querySelector(`[data-op-badge="${op}"]`);
        if (b) b.textContent = String(tasks.filter((t) => t.operation === op).length);
      });
      const cb = document.getElementById("catBadge"); if (cb) cb.textContent = String((this.state.catalog || []).length);
      const hb = document.getElementById("histBadge"); if (hb) hb.textContent = String((this.state.history || []).length);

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
        if (window.innerWidth <= 560) {
          right.textContent = `${ram} | T:${thr}`;
        } else {
          right.textContent = `${this.t("sb_ram")}: ${ram} | ${this.t("sb_threads")}: ${thr} | ${mode}`;
        }
      }
    },

    populateFormatSelect() {
      const plat = document.getElementById("selPlatform").value;
      const sel = document.getElementById("selTargetFmt");
      const fmts = FORMATS_BY_PLAT[plat] || FORMATS_BY_PLAT.switch;
      sel.innerHTML = fmts.map((f) => `<option value="${f.toLowerCase()}">${f}</option>`).join("");
      const s = (this.state && this.state.settings) || {};
      const savedIdx = plat === "3ds" ? Number(s.SelectedFormatIndex3ds || 0) : Number(s.SelectedFormatIndex || 0);
      if (savedIdx >= 0 && savedIdx < sel.options.length) sel.selectedIndex = savedIdx;
      sel.dataset.ssEnhanced = "";
      const oldWrap = sel.closest(".storm-select-wrap");
      if (oldWrap) {
        const p = oldWrap.parentNode;
        p.insertBefore(sel, oldWrap);
        oldWrap.remove();
      }
      const gBtn = document.getElementById("btn3dsFormatGuide");
      if (gBtn) gBtn.classList.toggle("hidden", plat !== "3ds");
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
      if (this.activeMode === "verify") return VERIFY_COLS;
      const vis = (this.state.settings && this.state.settings.ColumnVisibility) || {};
      const defaultOff = new Set(["comp", "files", "diff", "romfs", "exefs", "saves"]);
      return TASK_COLS.filter(([k]) => vis[k] !== undefined ? vis[k] !== false : !defaultOff.has(k));
    },

    renderTasks() {
      const cols = this.visibleCols();
      const cw = (this.state.settings && this.state.settings.ColumnWidths) || {};
      const q = (document.getElementById("taskSearch").value || "").toLowerCase();
      const allTasks = this.state.tasks || [];
      const filtered = allTasks.filter((t) => {
        if (this.activeMode && this.activeMode !== "all" && t.operation !== this.activeMode) return false;
        if (q && !(t.name + " " + t.title_en + " " + t.title_ru + " " + t.title_id).toLowerCase().includes(q)) return false;
        return true;
      });
      const table = document.getElementById("tasksTable");
      const tbody = document.getElementById("tasksTbody");
      const empty = document.getElementById("tasksEmpty");
      const cwKey = cols.map(([k]) => `${k}:${cw[k] || 0}`).join(",");
      const structKey = `${this.lang()}|${this.activeMode}|${cwKey}|${filtered.map((t) => `${t.id}:${t.status}:${t.output_size}:${t.verify_ok}:${t.target_format}:${t.files_count}:${(t.input_paths || []).length}:${t.build_mode}:${t.has_romfs ? 1 : 0}:${t.has_exefs ? 1 : 0}:${t.has_saves ? 1 : 0}`).join(";")}`;
      if (filtered.length && this._tasksStructKey === structKey && tbody.children.length === filtered.length) {
        // Fast path: patch only progress bars, percentages, and speeds without rebuilding DOM or selects
        for (const t of filtered) {
          const fill = tbody.querySelector(`[data-pfill="${CSS.escape(t.id)}"]`);
          const pctEl = tbody.querySelector(`[data-ppct="${CSS.escape(t.id)}"]`);
          const spdEl = tbody.querySelector(`[data-pspd="${CSS.escape(t.id)}"]`);
          if (fill) fill.style.width = `${Number(t.progress || 0).toFixed(1)}%`;
          if (pctEl) pctEl.textContent = `${Number(t.progress || 0).toFixed(0)}%`;
          if (spdEl) spdEl.textContent = t.speed_bps ? fmtSpeed(t.speed_bps) : "";
        }
        return;
      }
      this._tasksStructKey = structKey;

      let cg = table.querySelector("colgroup");
      if (!cg) {
        cg = document.createElement("colgroup");
        table.insertBefore(cg, table.firstChild);
      }
      cg.innerHTML = cols.map(([k]) => `<col data-col="${k}"${cw[k] > 0 ? ` style="width:${cw[k]}px"` : ""}/>`).join("");

      const thead = document.getElementById("tasksThead");
      thead.innerHTML = `<tr>${cols.map(([k, lbl]) => `<th data-col="${k}"${cw[k] > 0 ? ` style="width:${cw[k]}px;min-width:${cw[k]}px"` : ""}>${this.esc(this.t(lbl))}<span class="col-resizer" data-resize-col="${k}"></span></th>`).join("")}</tr>`;
      thead.querySelectorAll(".col-resizer").forEach((rz) => {
        rz.onpointerdown = (e) => {
          e.preventDefault();
          e.stopPropagation();
          const colKey = rz.dataset.resizeCol;
          const th = rz.parentElement;
          const colEl = cg.querySelector(`col[data-col="${colKey}"]`);
          const startX = e.clientX;
          const startW = th.getBoundingClientRect().width;
          let finalW = Math.round(startW);
          try { rz.setPointerCapture(e.pointerId); } catch (_) {}
          const onMove = (ev) => {
            finalW = Math.max(44, Math.min(640, Math.round(startW + (ev.clientX - startX))));
            th.style.width = finalW + "px";
            th.style.minWidth = finalW + "px";
            if (colEl) colEl.style.width = finalW + "px";
          };
          const onUp = () => {
            window.removeEventListener("pointermove", onMove);
            window.removeEventListener("pointerup", onUp);
            window.removeEventListener("pointercancel", onUp);
            if (!this.state.settings.ColumnWidths) this.state.settings.ColumnWidths = {};
            this.state.settings.ColumnWidths[colKey] = finalW;
            this.persistSettingsSilent();
          };
          window.addEventListener("pointermove", onMove);
          window.addEventListener("pointerup", onUp);
          window.addEventListener("pointercancel", onUp);
        };
      });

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
        const verResCls = t.verify_ok === true ? "ok" : t.verify_ok === false ? "err" : "accent";
        const verResTxt = t.verify_ok === true ? (t.verify_detail || "OK") : t.verify_ok === false ? (t.verify_detail || "ERR") : this.t(ST_KEYS[t.status] || "st_pending");
        const fCount = t.files_count || (t.input_paths && t.input_paths.length) || 1;
        const isPaused = t.status === "paused";
        const isActiveOrQueued = t.status === "running" || t.status === "pending" || isPaused;
        const pauseOrResumeBtn = isPaused
          ? `<button class="storm-sq-btn storm-sq-xs" data-act="resume" data-id="${this.esc(t.id)}" data-tip="${this.esc(this.t("btn_resume"))}">${ico("play")}</button>`
          : `<button class="storm-sq-btn storm-sq-xs" data-act="pause" data-id="${this.esc(t.id)}" data-tip="${this.esc(this.t("btn_pause_all"))}"${isActiveOrQueued ? "" : " disabled"}>${ico("pause")}</button>`;
        const cancelBtn = `<button class="storm-sq-btn storm-sq-xs danger" data-act="cancel" data-id="${this.esc(t.id)}" data-tip="${this.esc(this.t("btn_cancel"))}"${isActiveOrQueued ? "" : " disabled"}>${ico("stop")}</button>`;
        const cells = {
          icon: `<td class="task-icon-cell">${t.icon_base64 ? `<img class="task-thumb" src="${this.esc(t.icon_base64)}" alt=""/>` : `<span class="task-thumb">${ico("chip")}</span>`}</td>`,
          task: `<td class="task-name-cell"><div class="task-name-title">${this.esc(dispName)}</div><div class="task-name-sub mono">${this.esc(t.title_id || t.platform.toUpperCase())}${t.display_version ? " · " + this.esc(t.display_version) : ""}${t.has_romfs ? " · RomFS" : ""}${t.has_exefs ? " · ExeFS" : ""}${t.has_saves ? " · SAVES" : ""}</div></td>`,
          op: `<td class="center"><span class="badge accent">${this.esc(this.t(OP_KEYS[t.operation] || "nav_convert"))}</span></td>`,
          src_fmt: `<td class="center"><span class="badge">${this.esc(t.source_format || "-")}</span></td>`,
          tgt_fmt: `<td class="center"><select class="storm-select compact row-fmt" data-id="${this.esc(t.id)}" style="width:94px">${fmts.map((f) => `<option value="${f}" ${(t.target_format || "").toUpperCase() === f ? "selected" : ""}>${f}</option>`).join("")}</select></td>`,
          src_sz: `<td class="num">${fmtBytes(t.input_size)}</td>`,
          out_sz: `<td class="num">${t.output_size > 0 ? fmtBytes(t.output_size) : "-"}</td>`,
          diff: `<td class="num" style="color:${diff < 0 ? "var(--emerald)" : diff > 0 ? "var(--amber)" : "var(--muted)"}">${this.esc(diffStr)}</td>`,
          comp: `<td class="center">${this.esc(t.compression_label || "-")}</td>`,
          files: `<td class="center"><button type="button" class="task-files-link" data-act="files" data-id="${this.esc(t.id)}" data-tip="${this.esc(this.t("task_files_title"))}">${fCount}</button></td>`,
          romfs: `<td class="center">${t.has_romfs ? `<span class="badge ok">${this.esc(this.t("cat_yes"))}</span>` : "-"}</td>`,
          exefs: `<td class="center">${t.has_exefs ? `<span class="badge ok">${this.esc(this.t("cat_yes"))}</span>` : "-"}</td>`,
          saves: `<td class="center">${t.has_saves ? `<span class="badge info">${this.esc(this.t("cat_yes"))}</span>` : "-"}</td>`,
          status: `<td class="center"><span class="badge ${stCls}">${this.esc(this.t(ST_KEYS[t.status] || "st_pending"))}</span></td>`,
          progress: `<td class="prog-cell"><div class="prog-track"><div class="prog-fill ${stCls}" data-pfill="${this.esc(t.id)}" style="width:${Number(t.progress || 0).toFixed(1)}%"></div></div><div class="prog-meta"><span data-ppct="${this.esc(t.id)}">${Number(t.progress || 0).toFixed(0)}%</span><span data-pspd="${this.esc(t.id)}">${t.speed_bps ? fmtSpeed(t.speed_bps) : ""}</span></div></td>`,
          ver_type: `<td class="center"><span class="badge">${this.esc(t.verify_type || t.source_format || "-")}</span></td>`,
          ver_tid: `<td class="center mono">${this.esc(t.title_id || "-")}</td>`,
          ver_ver: `<td class="center tabular">${this.esc(t.display_version || "-")}</td>`,
          ver_struct: `<td class="center"><span class="badge ${t.verify_structure === "OK" ? "ok" : t.verify_structure === "ERR" ? "err" : ""}">${this.esc(t.verify_structure || "-")}</span></td>`,
          ver_saves: `<td class="center">${t.has_saves ? `<span class="badge info">YES</span>` : "-"}</td>`,
          ver_result: `<td class="center"><span class="badge ${verResCls}">${this.esc(verResTxt)}</span></td>`,
          actions: `<td class="center"><div class="row-actions">
            ${pauseOrResumeBtn}
            ${cancelBtn}
            <button class="storm-sq-btn storm-sq-xs" data-act="retry" data-id="${this.esc(t.id)}" data-tip="${this.esc(this.t("btn_start_all"))}">${ico("retry")}</button>
            <button class="storm-sq-btn storm-sq-xs" data-act="inspect" data-id="${this.esc(t.id)}" data-tip="${this.esc(this.t("tool_inspector"))}">${ico("inspector")}</button>
            <button class="storm-sq-btn storm-sq-xs" data-act="studio" data-id="${this.esc(t.id)}" data-tip="${this.esc(this.t("tool_studio"))}">${ico("studio")}</button>
            <button class="storm-sq-btn storm-sq-xs" data-act="folder" data-id="${this.esc(t.id)}" data-tip="${this.esc(this.t("btn_open_folder"))}">${ico("folder")}</button>
            <button class="storm-sq-btn storm-sq-xs" data-act="menu" data-id="${this.esc(t.id)}" data-tip="${this.esc(this.t("lbl_build_mode"))}" aria-label="${this.esc(this.t("lbl_build_mode"))}">${ico("burger")}</button>
            <button class="storm-sq-btn storm-sq-xs danger" data-act="del" data-id="${this.esc(t.id)}" data-tip="${this.esc(this.t("btn_delete"))}">${ico("trash")}</button>
          </div></td>`,
        };
        return `<tr class="${t.id === this.selectedTaskId ? "selected" : ""}" data-tid="${this.esc(t.id)}">${cols.map(([k]) => cells[k] || "").join("")}</tr>`;
      }).join("");

      const openTaskCtx = (t, x, y) => {
        this.selectedTaskId = t.id;
        const dispName = (this.lang() === "ru" && t.title_ru) ? t.title_ru : (t.title_en || t.name);
        const bmItems = [
          ["Smart", "Smart"],
          ["MultiContent", "Multi-Content"],
          ["HardPatch", "HardPatch"],
          ["Individual", this.t("build_mode_individual")],
        ].map(([val, lbl]) => ({
          icon: t.build_mode === val ? "check" : "sliders",
          label: lbl,
          onClick: () => this.ipc("set_task_build_mode", { id: t.id, buildMode: val }),
        }));
        const isPaused = t.status === "paused";
        const isActiveOrQueued = t.status === "running" || t.status === "pending" || isPaused;
        this.openStormCtxMenu(x, y, [
          { hdr: dispName },
          { hdr: this.t("lbl_build_mode") },
          ...bmItems,
          { sep: true },
          isPaused
            ? { icon: "play", label: this.t("btn_resume"), onClick: () => this.ipc("resume_task", { id: t.id }) }
            : { icon: "pause", label: this.t("btn_pause_all"), disabled: !isActiveOrQueued, onClick: () => this.ipc("pause_task", { id: t.id }) },
          { icon: "stop", label: this.t("btn_cancel"), disabled: !isActiveOrQueued, onClick: () => this.ipc("cancel_task", { id: t.id }) },
          { icon: "retry", label: this.t("btn_start_all"), onClick: () => this.ipc("retry_task", { id: t.id }) },
          { sep: true },
          { icon: "studio", label: this.t("tool_studio"), onClick: () => window.StormModals.openControlStudio((t.status === "completed" && t.output_path) ? t.output_path : ((t.input_paths || [])[0] || ""), t.title_en, t.title_ru, t.publisher) },
          { icon: "inspector", label: this.t("tool_inspector"), onClick: () => window.StormModals.openInspector((t.input_paths || [])[0] || "") },
          { icon: "folder", label: this.t("task_files_title"), onClick: () => this.openTaskFilesModal(t) },
          { icon: "add_file", label: this.t("ctx_attach_mod"), onClick: () => { this._pendingPickMode = "attach_mod"; this._pendingPickCtx = t.id; this.ipc("pick_files", { mode: "attach_mod" }); } },
          { icon: "check", label: this.t("ctx_toggle_del_src"), onClick: () => this.ipc("update_task", { id: t.id, deleteSource: !t.delete_source }) },
          { sep: true },
          { icon: "rutracker", label: this.t("tool_rutracker"), onClick: () => window.StormModals.openRuTracker(t.title_en || t.name) },
          { icon: "sender", label: this.t("tool_sender"), onClick: () => window.StormModals.openSender([t.output_path || (t.input_paths || [])[0]]) },
          { icon: "chip", label: this.t("ctx_dbi_usb"), onClick: async () => { const rr = await this.ipc("dbi_usb_install", { path: t.output_path || (t.input_paths || [])[0] || "" }); this.toast(rr.ok ? "ok" : "err", rr.ok ? (rr.data.device || "OK") : rr.error); } },
          { icon: "copy", label: this.t("ctx_copy_log"), onClick: () => { this.ipc("copy_text", { text: t.logs || "" }); this.toast("ok", this.t("btn_copied")); } },
          { sep: true },
          { icon: "folder", label: this.t("btn_open_folder"), onClick: () => this.ipc("show_in_folder", { path: t.output_path || (t.input_paths || [])[0] || "" }) },
          { icon: "trash", label: this.t("btn_delete"), danger: true, onClick: () => this.ipc("remove_task", { id: t.id }) },
        ]);
      };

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
          if (t) openTaskCtx(t, e.clientX, e.clientY);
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
          if (act === "pause") this.ipc("pause_task", { id: t.id });
          if (act === "resume") this.ipc("resume_task", { id: t.id });
          if (act === "cancel") this.ipc("cancel_task", { id: t.id });
          if (act === "retry") this.ipc("retry_task", { id: t.id });
          if (act === "files") this.openTaskFilesModal(t);
          if (act === "inspect") window.StormModals.openInspector((t.input_paths || [])[0] || "");
          if (act === "studio") window.StormModals.openControlStudio((t.status === "completed" && t.output_path) ? t.output_path : ((t.input_paths || [])[0] || ""), t.title_en, t.title_ru, t.publisher);
          if (act === "folder") this.ipc("show_in_folder", { path: t.output_path || (t.input_paths || [])[0] || "" });
          if (act === "menu") {
            const r = btn.getBoundingClientRect();
            openTaskCtx(t, r.left, r.bottom + 4);
          }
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
      const rawOut = t.output_path || "";
      const sepIdx = Math.max(rawOut.lastIndexOf("\\"), rawOut.lastIndexOf("/"));
      const lastMap = (this.state.settings && this.state.settings.LastOutPaths) || {};
      const outDir = sepIdx >= 0 ? rawOut.slice(0, sepIdx) : (lastMap[t.operation] || "");
      const outFile = sepIdx >= 0 ? rawOut.slice(sepIdx + 1) : rawOut;
      const sep = (rawOut || outDir).includes("\\") ? "\\" : "/";
      box.innerHTML = `
        <div class="field-block"><label class="field-label">${this.esc(this.t("lbl_title_en"))}</label><input class="storm-input" id="tpEn" value="${this.esc(t.title_en || "")}"/></div>
        <div class="field-block"><label class="field-label">${this.esc(this.t("lbl_title_ru"))}</label><input class="storm-input" id="tpRu" value="${this.esc(t.title_ru || "")}"/></div>
        <div class="field-block"><label class="field-label">${this.esc(this.t("lbl_publisher"))}</label><input class="storm-input" id="tpPub" value="${this.esc(t.publisher || "")}"/></div>
        <div class="field-block"><label class="field-label">${this.esc(this.t("lbl_build_mode"))}</label>
          <select class="storm-select" id="tpMode">
            <option value="Smart" ${t.build_mode === "Smart" ? "selected" : ""}>Smart</option>
            <option value="MultiContent" ${t.build_mode === "MultiContent" ? "selected" : ""}>Multi-Content</option>
            <option value="HardPatch" ${t.build_mode === "HardPatch" ? "selected" : ""}>HardPatch</option>
            <option value="Individual" ${t.build_mode === "Individual" ? "selected" : ""}>${this.esc(this.t("build_mode_individual"))}</option>
          </select>
        </div>
        <div class="field-block"><label class="field-label">${this.esc(this.t("lbl_out_dir"))}</label><input class="storm-input mono" id="tpOutDir" data-drop-role="folder" value="${this.esc(outDir)}"/></div>
        <div class="field-block"><label class="field-label">${this.esc(this.t("lbl_out_file"))}</label><input class="storm-input mono" id="tpOutFile" data-drop-role="filename" value="${this.esc(outFile)}"/></div>
        <div class="field-block"><label class="field-label">${this.esc(this.t("cs_badge"))}</label><input class="storm-input" id="tpBadge" value="${this.esc(t.badge_text || t.badge_preset || "")}" placeholder="RUS / 60 FPS / MOD"/></div>
        <div class="field-block"><label class="field-label">${this.esc(this.t("cs_icon"))}</label><input class="storm-input mono" id="tpIcon" value="${this.esc(t.custom_icon_path || "")}" placeholder="icon.png / jpg"/></div>
        <div class="field-block span-2" style="flex-direction:row;align-items:center;gap:10px;flex-wrap:wrap">
          <label class="check-row"><input class="storm-check" type="checkbox" id="tpDelSrc" ${t.delete_source ? "checked" : ""}/><span>${this.esc(this.t("lbl_del_src"))}</span></label>
          <button class="btn-3d btn-sm btn-primary" id="tpSave" type="button">${this.esc(this.t("btn_save"))}</button>
          <button class="btn-3d btn-sm btn-emerald" id="tpApplyNow" type="button">${ico("studio")}<span>${this.esc(this.t("cs_apply"))}</span></button>
        </div>`;
      logBox.textContent = t.logs || this.t("no_logs");
      window.StormUI.syncSelects(box);
      const savePayload = () => {
        const d = document.getElementById("tpOutDir").value.trim().replace(/[\/]+$/, "");
        const f = document.getElementById("tpOutFile").value.trim();
        const badge = document.getElementById("tpBadge").value.trim();
        return {
          id: t.id,
          titleEn: document.getElementById("tpEn").value,
          titleRu: document.getElementById("tpRu").value,
          publisher: document.getElementById("tpPub").value,
          buildMode: document.getElementById("tpMode").value,
          outputPath: d ? `${d}${sep}${f}` : f,
          deleteSource: document.getElementById("tpDelSrc").checked,
          badgePreset: badge ? "bottom" : "",
          badgeText: badge,
          customIconPath: document.getElementById("tpIcon").value.trim(),
        };
      };
      document.getElementById("tpSave").onclick = () => {
        const p = savePayload();
        const dirVal = document.getElementById("tpOutDir").value.trim();
        if (dirVal) this.rememberLastOutPath(t.operation, dirVal);
        this.ipc("update_task", p);
      };
      document.getElementById("tpApplyNow").onclick = async () => {
        await this.ipc("update_task", savePayload());
        const r = await this.ipc("apply_task_control_now", { id: t.id });
        this.toast(r.ok ? "ok" : "err", r.ok ? (r.data && r.data.path ? r.data.path : this.t("btn_saved")) : (r.error || "Error"));
      };
    },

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

    // ==================== GAME LIBRARY (19 SYSTEMS + CHUNKED ALL RENDER + RESET / REFRESH) ====================
    _buildLibCardHtml(g, idx) {
      const covSrc = g.cover_url || `/api/cover?sys=${encodeURIComponent(g.system || "")}&name=${encodeURIComponent(g.name || "")}&tid=${encodeURIComponent(g.title_id || "")}`;
      const tidKey = (g.title_id || "").toUpperCase();
      const nameKey = (g.name || "").toLowerCase();
      const owned = (this._libCatByTid && tidKey && this._libCatByTid.get(tidKey)) || (this._libCatByName && nameKey && this._libCatByName.get(nameKey));
      const ownedUpd = owned && owned.available_update_version && !owned.update_skipped;
      return `<div class="game-card" data-lidx="${idx}">
        <div class="game-cover-wrap">
          ${ico("library", "ico-indigo")}
          <img src="${this.esc(covSrc)}" loading="lazy" alt="" style="position:absolute;inset:0;width:100%;height:100%;object-fit:contain" onerror="this.remove()"/>
          <div class="game-cover-top">${owned ? `<span class="badge ${ownedUpd ? "warn" : "ok"}">${ownedUpd ? "UPD " + this.esc(owned.available_update_version) : "OWNED"}</span>` : "<span></span>"}${g.edition ? `<span class="badge mod">${this.esc(g.edition)}</span>` : ""}</div>
          <div class="game-cover-overlay"><span class="badge accent">${this.esc(g.system)}</span>${g.region ? `<span class="badge">${this.esc(g.region)}</span>` : ""}</div>
        </div>
        <div class="game-card-body">
          <div class="game-card-title">${this.esc(g.name)}</div>
          <div class="game-card-sub">${this.esc(g.genre || g.publisher || g.developer || "-")}</div>
          <div class="game-meta-row">
            ${g.release_date ? `<span class="badge tabular">${this.esc(g.release_date)}</span>` : ""}
            ${g.players ? `<span class="badge tabular">${this.esc(g.players)}P</span>` : ""}
            ${g.version ? `<span class="badge info tabular">${this.esc(g.version)}</span>` : ""}
            ${g.title_id ? `<span class="badge info mono">${this.esc(g.title_id)}</span>` : ""}
          </div>
        </div>
      </div>`;
    },

    _openLibraryCardDetails(g) {
      const covSrc = g.cover_url || `/api/cover?sys=${encodeURIComponent(g.system || "")}&name=${encodeURIComponent(g.name || "")}&tid=${encodeURIComponent(g.title_id || "")}`;
      window.StormUI.openModal(
        g.name,
        `<div style="display:flex;gap:14px;flex-wrap:wrap">
          <div style="width:168px;height:168px;border-radius:12px;overflow:hidden;border:1px solid var(--border);background:var(--bg-2);display:flex;align-items:center;justify-content:center;position:relative;flex-shrink:0">
            ${ico("library", "ico-indigo")}
            <img src="${this.esc(covSrc)}" style="position:absolute;inset:0;width:100%;height:100%;object-fit:cover" alt="" onerror="this.remove()"/>
          </div>
          <div style="flex:1;min-width:220px;display:flex;flex-direction:column;gap:6px">
            <div class="game-meta-row">
              <span class="badge accent">${this.esc(g.system)}</span>
              ${g.genre ? `<span class="badge info">${this.esc(g.genre)}</span>` : ""}
              ${g.region ? `<span class="badge">${this.esc(g.region)}</span>` : ""}
              ${g.release_date ? `<span class="badge tabular">${this.esc(g.release_date)}</span>` : ""}
            </div>
            <div><strong>${this.esc(this.t("lbl_publisher"))}:</strong> ${this.esc(g.publisher || "-")}</div>
            ${g.developer ? `<div><strong>${this.esc(this.t("lib_dev"))}:</strong> ${this.esc(g.developer)}</div>` : ""}
            ${g.edition ? `<div><strong>${this.esc(this.t("lib_edition"))}:</strong> ${this.esc(g.edition)}</div>` : ""}
            ${g.version ? `<div><strong>${this.esc(this.t("lib_ver"))}:</strong> ${this.esc(g.version)}</div>` : ""}
            ${g.players ? `<div><strong>${this.esc(this.t("lib_players"))}:</strong> ${this.esc(g.players)}</div>` : ""}
            <div class="mono"><strong>Title ID:</strong> ${this.esc(g.title_id || "-")}</div>
            <div><strong>${this.esc(this.t("lib_lang"))}:</strong> ${this.esc(g.language || "-")}</div>
            <p style="color:var(--muted);line-height:1.5;margin-top:4px">${this.esc(g.description || "")}</p>
          </div>
        </div>`,
        "modal-lg",
        `<button class="btn-3d btn-emerald" id="lgEshop" type="button">${ico("globe")}<span>${this.esc(this.t("btn_find_online") || "Find info online")}</span></button>
         <button class="btn-3d btn-ghost" id="lgSaveCov" type="button">${ico("image")}<span>${this.esc(this.t("btn_save_cover") || "Save cover")}</span></button>
         <button class="btn-3d btn-ghost" id="lgCopyCov" type="button">${ico("copy")}<span>${this.esc(this.t("cat_copy_cover"))}</span></button>
         <button class="btn-3d btn-ghost" id="lgCopyInfo" type="button">${ico("copy")}<span>${this.esc(this.t("btn_copy"))}</span></button>
         <button class="btn-3d btn-primary" id="lgRt" type="button">${ico("rutracker")}<span>RuTracker</span></button>
         <button class="btn-3d btn-ghost" id="lgClose" type="button">${this.esc(this.t("btn_close"))}</button>`,
        "library"
      );
      const lgBody = document.getElementById("modalBody");
      const lgImg = lgBody && lgBody.querySelector("img");
      if (lgImg) {
        lgImg.oncontextmenu = (ev) => {
          ev.preventDefault();
          this.openStormCtxMenu(ev.clientX, ev.clientY, [
            { icon: "image", label: this.t("btn_save_cover"), onClick: async () => { const rr = await this.ipc("save_cover_image", { url: lgImg.src, fileName: `${g.name.replace(/[^a-zA-Z0-9_-]/g, "_")}.png` }); this.toast(rr.ok ? "ok" : "err", rr.ok ? rr.data.path : rr.error); } },
            { icon: "copy", label: this.t("cat_copy_cover"), onClick: () => this.copyCoverImage(lgImg.src, "") },
            { icon: "copy", label: this.t("btn_copy_url") || "Copy image URL", onClick: () => this.ipc("copy_text", { text: lgImg.src }) },
          ]);
        };
      }
      document.getElementById("lgEshop").onclick = async () => {
        const rr = await this.ipc("fetch_online_game_info", { title: g.name });
        if (!rr.ok || !rr.data) { this.toast("warn", rr.error || "Not found"); return; }
        const info = rr.data;
        const shots = info.screenshots || [];
        if (shots.length && lgBody) {
          const oldG = lgBody.querySelector(".shot-grid");
          if (oldG) oldG.remove();
          const sg = document.createElement("div");
          sg.className = "shot-grid";
          sg.innerHTML = shots.map((u, si) => `<img class="shot-thumb" src="${this.esc(u)}" data-si="${si}" loading="lazy" alt=""/>`).join("");
          lgBody.appendChild(sg);
          sg.querySelectorAll("[data-si]").forEach((im) => { im.onclick = () => window.StormModals.openFullscreenGallery(shots, Number(im.dataset.si)); });
        }
        if (info.coverUrl && lgImg) lgImg.src = info.coverUrl;
        const pEl = lgBody && lgBody.querySelector("p");
        if (pEl && info.description) pEl.textContent = info.description;
        this.toast("ok", `${info.title || g.name} (${shots.length} shots)`);
      };
      const lgSc = document.getElementById("lgSaveCov");
      if (lgSc && lgImg) lgSc.onclick = async () => { const rr = await this.ipc("save_cover_image", { url: lgImg.src, fileName: `${g.name.replace(/[^a-zA-Z0-9_-]/g, "_")}.png` }); this.toast(rr.ok ? "ok" : "err", rr.ok ? rr.data.path : rr.error); };
      const lgCc = document.getElementById("lgCopyCov");
      if (lgCc && lgImg) lgCc.onclick = () => this.copyCoverImage(lgImg.src, "");
      const lgCi = document.getElementById("lgCopyInfo");
      if (lgCi) lgCi.onclick = () => { this.ipc("copy_text", { text: `${g.name}\nSystem: ${g.system}\nTitleID: ${g.title_id || "-"}\nPublisher: ${g.publisher || "-"}\nVersion: ${g.version || "-"}\nRelease: ${g.release_date || "-"}` }); this.toast("ok", this.t("btn_copied")); };
      document.getElementById("lgRt").onclick = () => window.StormModals.openRuTracker(g.name);
      document.getElementById("lgClose").onclick = window.StormModals.closeModal;
    },

    _mergeAllSystems(reported) {
      const out = [];
      const seen = new Set();
      NINTENDO_SYSTEMS_19.forEach((sy) => {
        if (!seen.has(sy.toLowerCase())) { seen.add(sy.toLowerCase()); out.push(sy); }
      });
      (reported || []).forEach((sy) => {
        if (sy && !seen.has(sy.toLowerCase())) { seen.add(sy.toLowerCase()); out.push(sy); }
      });
      return out;
    },

    async initAndQueryLibrary() {
      const sysSel = document.getElementById("libSystem");
      if (!sysSel.options.length) {
        const allSys = this._mergeAllSystems(this.state.systems);
        sysSel.innerHTML = `<option value="">${this.esc(this.t("flt_all"))}</option>` +
          allSys.map((sy) => `<option value="${this.esc(sy)}">${this.esc(sy)}</option>`).join("");
      }
      const sortSel = document.getElementById("libSort");
      if (!sortSel.options.length) {
        sortSel.innerHTML = `
          <option value="az">${this.esc(this.t("lib_sort_az"))}</option>
          <option value="za">${this.esc(this.t("lib_sort_za"))}</option>
          <option value="date_desc">${this.esc(this.t("lib_sort_new"))}</option>
          <option value="date_asc">${this.esc(this.t("lib_sort_old"))}</option>
          <option value="system">${this.esc(this.t("lib_sort_sys"))}</option>`;
      }
      const rSel = document.getElementById("libRegion");
      if (!rSel.options.length) rSel.innerHTML = `<option value="">${this.esc(this.t("lib_all_regions"))}</option>`;
      window.StormUI.syncSelects(document.getElementById("page-library"));
      await this.queryLibrary(this.libPage);
    },

    _appendLibChunked(grid, items, startIdx, gen, onDone) {
      let cursor = 0;
      const chunkSize = 60;
      const step = () => {
        if (gen !== this._libRenderGen) return;
        const end = Math.min(cursor + chunkSize, items.length);
        const tpl = document.createElement("template");
        const parts = [];
        for (let i = cursor; i < end; i++) {
          parts.push(this._buildLibCardHtml(items[i], startIdx + i));
        }
        tpl.innerHTML = parts.join("");
        grid.appendChild(tpl.content);
        cursor = end;
        if (cursor < items.length) {
          requestAnimationFrame(step);
        } else if (onDone) {
          onDone();
        }
      };
      requestAnimationFrame(step);
    },

    async queryLibrary(page) {
      const gen = (this._libRenderGen || 0) + 1;
      this._libRenderGen = gen;
      this.libPage = Math.max(1, page || 1);
      const psEl = document.getElementById("libPageSize");
      if (psEl) this.libPageSize = Number(psEl.value || 48);
      const isAllMode = this.libPageSize === -1;
      const fetchSize = isAllMode ? 500 : this.libPageSize;
      this._libFilters = this._libFilters || { systems: [], genres: [], devs: [], pubs: [], langs: [] };
      const sysVal = document.getElementById("libSystem").value;
      if (window.StormUI) window.StormUI.syncSelects(document.getElementById("page-library"));
      const systemsArg = this._libFilters.systems.length ? this._libFilters.systems : (sysVal ? [sysVal] : []);
      const baseArgs = {
        systems: systemsArg,
        genres: this._libFilters.genres,
        developers: this._libFilters.devs,
        publishers: this._libFilters.pubs,
        languages: this._libFilters.langs,
        region: document.getElementById("libRegion").value,
        query: document.getElementById("libSearch").value.trim(),
        sort: document.getElementById("libSort").value || "az",
        pageSize: fetchSize,
      };
      const r = await this.ipc("library_query_paged", Object.assign({}, baseArgs, { page: isAllMode ? 1 : this.libPage }));
      if (gen !== this._libRenderGen || !r.ok || !r.data) return;
      const d = r.data;
      this.libTotal = d.total || 0;
      const allPages = d.totalPages || 1;
      this.libTotalPages = isAllMode ? 1 : allPages;
      const allSystems = this._mergeAllSystems(d.allSystems);
      this._libFacets = { allSystems, genres: d.genres || [], devs: d.developers || [], pubs: d.publishers || [], langs: d.languages || [] };
      const chipsWrap = document.getElementById("libSysChips");
      if (chipsWrap) {
        const curSet = new Set(this._libFilters.systems);
        chipsWrap.innerHTML = `<button class="filter-pill ${curSet.size === 0 ? "active" : ""}" data-lsys="" type="button">${this.esc(this.t("flt_all"))}</button>` +
          allSystems.map((sy) => `<button class="filter-pill ${curSet.has(sy) ? "active" : ""}" data-lsys="${this.esc(sy)}" type="button">${this.esc(sy)}</button>`).join("");
        chipsWrap.querySelectorAll("[data-lsys]").forEach((ch) => {
          ch.onclick = () => {
            const v = ch.dataset.lsys;
            if (!v) this._libFilters.systems = [];
            else {
              const s = new Set(this._libFilters.systems);
              if (s.has(v)) s.delete(v); else s.add(v);
              this._libFilters.systems = Array.from(s);
            }
            this.queryLibrary(1);
          };
        });
      }
      const bindMs = (btnId, lblKey, facetKey, filtKey) => {
        const btn = document.getElementById(btnId);
        if (!btn) return;
        const cnt = (this._libFilters[filtKey] || []).length;
        btn.textContent = cnt ? `${this.t(lblKey)} (${cnt})` : this.t(lblKey);
        btn.onclick = () => window.StormUI.openMultiSelectMenu(this.t(lblKey), this._libFacets[facetKey] || [], this._libFilters[filtKey] || [], (vals) => {
          this._libFilters[filtKey] = vals;
          this.queryLibrary(1);
        });
      };
      bindMs("libGenreBtn", "lib_genre", "genres", "genres");
      bindMs("libDevBtn", "lib_dev", "devs", "devs");
      bindMs("libPubBtn", "lbl_publisher", "pubs", "pubs");
      bindMs("libLangBtn", "lib_lang", "langs", "langs");
      const rSel = document.getElementById("libRegion");
      if (rSel.options.length <= 1 && Array.isArray(d.regions) && d.regions.length) {
        rSel.innerHTML = `<option value="">${this.esc(this.t("lib_all_regions"))}</option>` +
          d.regions.map((rg) => `<option value="${this.esc(rg)}">${this.esc(rg)}</option>`).join("");
        window.StormUI.syncSelects(document.getElementById("page-library"));
      }
      // Build fast owned-game lookup maps once per query
      this._libCatByTid = new Map();
      this._libCatByName = new Map();
      (this.state.catalog || []).forEach((c) => {
        if (c.title_id) this._libCatByTid.set(c.title_id.toUpperCase(), c);
        if (c.title_en) this._libCatByName.set(c.title_en.toLowerCase(), c);
      });

      document.getElementById("libTotalBadge").textContent = `${this.t("lib_total")}: ${this.libTotal}`;
      const pageInfo = document.getElementById("libPageInfo");
      const pj = document.getElementById("libPageJump");
      if (isAllMode) {
        pageInfo.textContent = `${this.t("lib_all")}: ${Math.min((d.items || []).length, this.libTotal)} / ${this.libTotal}`;
        if (pj) { pj.max = "1"; pj.value = "1"; }
      } else {
        pageInfo.textContent = `${this.t("lib_page")} ${d.page} / ${this.libTotalPages}`;
        if (pj) { pj.max = String(this.libTotalPages); pj.value = String(d.page); }
      }

      const grid = document.getElementById("libGrid");
      const firstItems = d.items || [];
      this._libRenderedItems = firstItems.slice();
      grid.innerHTML = "";
      grid.onclick = (e) => {
        const card = e.target.closest("[data-lidx]");
        if (!card) return;
        const g = (this._libRenderedItems || [])[Number(card.dataset.lidx)];
        if (g) this._openLibraryCardDetails(g);
      };

      if (!isAllMode) {
        if (firstItems.length > 96) {
          this._appendLibChunked(grid, firstItems, 0, gen);
        } else {
          grid.innerHTML = firstItems.map((g, i) => this._buildLibCardHtml(g, i)).join("");
        }
        return;
      }

      // Stream all pages sequentially in chunked rAF frames so UI stays responsive with 11,810+ Switch or 51,000+ total games
      await new Promise((resolve) => this._appendLibChunked(grid, firstItems, 0, gen, resolve));
      for (let p = 2; p <= allPages; p++) {
        if (gen !== this._libRenderGen) return;
        const nextR = await this.ipc("library_query_paged", Object.assign({}, baseArgs, { page: p }));
        if (gen !== this._libRenderGen || !nextR.ok || !nextR.data) return;
        const batch = nextR.data.items || [];
        if (!batch.length) break;
        const startIdx = this._libRenderedItems.length;
        this._libRenderedItems.push(...batch);
        pageInfo.textContent = `${this.t("lib_loading_all")} ${this._libRenderedItems.length} / ${this.libTotal}`;
        await new Promise((resolve) => this._appendLibChunked(grid, batch, startIdx, gen, resolve));
      }
      if (gen === this._libRenderGen) {
        pageInfo.textContent = `${this.t("lib_all")}: ${this._libRenderedItems.length} / ${this.libTotal}`;
      }
    },

    // ==================== CATALOG / INFORMATION (DETAILS MODAL + REPLACE COVER + ASYNC CHECK) ====================
    formatPlatformBadge(c) {
      if (!c) return "SWITCH";
      const plat = String(c.platform || "").toLowerCase();
      const tid = String(c.title_id || "").toUpperCase();
      if (plat === "switch2" || tid.startsWith("0400")) return "SWITCH 2";
      if (plat === "3ds") return "3DS";
      return "SWITCH";
    },

    hasCatalogUpdate(c) {
      return !!c && !c.update_skipped && (!!c.available_update_version || !!c.is_outdated || ((c.available_update_dlc || 0) > (c.dlc_count || 0)));
    },

    openCatalogDetails(c) {
      const title = (this.lang() === "ru" && c.title_ru) ? c.title_ru : (c.title_en || c.title_ru);
      const hasUpd = this.hasCatalogUpdate(c);
      const hasUpdBanner = hasUpd || (!!c.update_skipped && !!(c.available_update_version || c.is_outdated || ((c.available_update_dlc || 0) > (c.dlc_count || 0))));
      const platLabel = this.formatPlatformBadge(c);
      const platCls = platLabel === "SWITCH 2" ? "sw2" : "info";
      const missingDlcs = c.missing_dlcs || [];
      const missingDlcIds = c.missing_dlc_ids || [];
      const installedDlcIds = c.installed_dlc_ids || [];
      const allMissingText = [...missingDlcIds, ...missingDlcs].filter(Boolean).join("\n");
      const shots = c.screenshots || [];
      const b = window.StormUI.openModal(
        title,
        `<div style="display:flex;gap:14px;flex-wrap:wrap">
          <div style="width:172px;height:172px;border-radius:12px;overflow:hidden;border:1px solid var(--border);background:var(--bg-2);display:flex;align-items:center;justify-content:center;flex-shrink:0">
            ${c.icon_url ? `<img src="${this.esc(c.icon_url)}" style="width:100%;height:100%;object-fit:contain" alt=""/>` : ico("chip")}
          </div>
          <div style="flex:1;min-width:240px;display:flex;flex-direction:column;gap:7px">
            <div class="game-meta-row">
              <span class="badge ${platCls}">${this.esc(platLabel)}</span>
              <span class="badge">${this.esc(c.format)}</span>
              <span class="badge">${this.esc(c.region || "WW")}</span>
              ${c.release_date ? `<span class="badge tabular">${this.esc(c.release_date)}</span>` : ""}
              ${c.rating_age ? `<span class="badge warn">${this.esc(this.t("cat_rating"))}: ${this.esc(c.rating_age)}</span>` : ""}
              <span class="badge ${c.video_capture ? "ok" : ""}">${this.esc(this.t("cat_video_capture"))}: ${this.esc(c.video_capture ? this.t("cat_yes") : this.t("cat_no"))}</span>
              ${c.save_data_size > 0 ? `<span class="badge tabular">${this.esc(this.t("cat_save_data"))}: ${fmtBytes(c.save_data_size)}</span>` : ""}
              ${c.has_rus ? `<span class="badge ok">RUS</span>` : ""}
              ${c.is_mod || c.has_mod ? `<span class="badge mod">${this.esc(c.mod_label || "MOD")}</span>` : ""}
              <span class="badge tabular">${fmtBytes(c.size)}</span>
            </div>
            ${hasUpdBanner ? `<div style="display:flex;align-items:center;gap:8px;flex-wrap:wrap;padding:8px 10px;border-radius:10px;border:1px solid var(--emerald);background:rgba(16,185,129,0.12)">
              ${hasUpd ? `<span class="badge cat-upd-pill">${this.esc(this.t("cat_upd_badge"))}</span>` : ""}
              <span class="badge ok">${this.esc(c.update_source || "UPDATE")}: ${this.esc(c.display_version || "1.0.0")} -&gt; ${this.esc(c.available_update_version || c.latest_version || "NEW")}</span>
              ${c.available_update_dlc > c.dlc_count ? `<span class="badge warn">DLC: ${c.dlc_count} -&gt; ${c.available_update_dlc}</span>` : ""}
              ${c.update_skipped ? `<span class="badge">${this.esc(this.t("cat_skipped"))}</span>` : ""}
              <button class="btn-3d btn-sm btn-emerald" id="cdAcceptVer" type="button">${this.esc(this.t("cat_accept_ver"))}</button>
              <button class="btn-3d btn-sm btn-ghost" id="cdOverrideVer" type="button">${this.esc(this.t("cat_override_ver"))}</button>
              <button class="btn-3d btn-sm btn-ghost" id="cdToggleSkip" type="button">${this.esc(c.update_skipped ? this.t("cat_unskip") : this.t("cat_skip"))}</button>
            </div>` : ""}
            <div><strong>${this.esc(this.t("lbl_title_en"))}:</strong> ${this.esc(c.title_en || "-")}</div>
            <div><strong>${this.esc(this.t("lbl_title_ru"))}:</strong> ${this.esc(c.title_ru || "-")}</div>
            <div><strong>${this.esc(this.t("lbl_publisher"))}:</strong> ${this.esc(c.publisher || "-")}${c.developer ? ` · <strong>${this.esc(this.t("lib_dev"))}:</strong> ${this.esc(c.developer)}` : ""}</div>
            ${c.category ? `<div><strong>${this.esc(this.t("lib_genre") || "Genre")}:</strong> ${this.esc(c.category)}</div>` : ""}
            ${c.languages && c.languages.length ? `<div><strong>${this.esc(this.t("lib_lang"))}:</strong> ${this.esc(c.languages.join(", "))}</div>` : ""}
            <div class="mono"><strong>Title ID:</strong> ${this.esc(c.title_id || "-")} · <strong>Ver:</strong> ${this.esc(c.display_version || c.version || "1.0.0")}${c.version_code ? ` (${c.version_code})` : ""} · <strong>DLC:</strong> ${c.dlc_count}${c.dlc_total ? "/" + c.dlc_total : ""}${installedDlcIds.length ? ` (${this.esc(this.t("cat_installed_dlc_ids"))}: ${installedDlcIds.length})` : ""}</div>
            <div class="mono selectable" style="font-size:11px;color:var(--muted);word-break:break-all">${this.esc(c.path)}</div>
            ${c.intro ? `<p style="font-size:12px;color:var(--text);line-height:1.45;margin:2px 0;font-style:italic">${this.esc(c.intro)}</p>` : ""}
            ${c.description ? `<p style="font-size:12px;color:var(--muted);line-height:1.45;margin:2px 0">${this.esc(c.description.slice(0, 420))}</p>` : ""}
            ${(missingDlcIds.length || missingDlcs.length) ? `<details style="font-size:11.5px;border:1px solid var(--border);border-radius:8px;padding:6px 9px"><summary style="cursor:pointer;font-weight:700">${this.esc(this.t("cat_missing_dlc_ids"))} (${missingDlcIds.length || missingDlcs.length})</summary><div style="margin-top:6px;display:flex;flex-direction:column;gap:3px">${missingDlcIds.length ? `<div class="mono" style="color:var(--amber);font-weight:700">${missingDlcIds.map((id) => this.esc(id)).join(", ")}</div>` : ""}${missingDlcs.map((d) => `<span class="mono">${this.esc(d)}</span>`).join("")}<button class="btn-3d btn-sm btn-ghost" id="cdCopyDlcs" type="button" style="margin-top:4px;align-self:flex-start">${ico("copy")}<span>${this.esc(this.t("cat_copy_missing_dlcs"))}</span></button></div></details>` : ""}
            <div style="display:flex;flex-wrap:wrap;gap:6px;margin-top:4px">
              <button class="btn-3d btn-sm btn-ghost" id="cdCopyTid" type="button">${ico("copy")}<span>${this.esc(this.t("cat_copy_tid"))}</span></button>
              <button class="btn-3d btn-sm btn-ghost" id="cdCopyName" type="button">${ico("copy")}<span>${this.esc(this.t("cat_copy_name"))}</span></button>
              <button class="btn-3d btn-sm btn-ghost" id="cdCopyPath" type="button">${ico("copy")}<span>${this.esc(this.t("cat_copy_path"))}</span></button>
              ${!hasUpdBanner ? `<button class="btn-3d btn-sm btn-ghost" id="cdOverrideVer" type="button">${ico("sliders")}<span>${this.esc(this.t("cat_override_ver"))}</span></button>` : ""}
            </div>
          </div>
          ${shots.length ? `<div class="shot-grid" style="width:100%">${shots.map((u, si) => `<img class="shot-thumb" src="${this.esc(u)}" data-csi="${si}" loading="lazy" alt=""/>`).join("")}</div>` : ""}
        </div>`,
        "modal-lg",
        `<button class="btn-3d btn-ghost" id="cdSaveCov" type="button">${ico("download")}<span>${this.esc(this.t("btn_save_cover"))}</span></button>
         <button class="btn-3d btn-ghost" id="cdCopyCov" type="button">${ico("copy")}<span>${this.esc(this.t("cat_copy_cover"))}</span></button>
         <button class="btn-3d btn-ghost" id="cdCovFile" type="button">${ico("image")}<span>${this.esc(this.t("cat_cover_file"))}</span></button>
         <button class="btn-3d btn-ghost" id="cdCovEshop" type="button">${ico("globe")}<span>${this.esc(this.t("cat_cover_eshop"))}</span></button>
         <button class="btn-3d btn-ghost" id="cdStudio" type="button">${ico("studio")}<span>${this.esc(this.t("tool_studio"))}</span></button>
         <button class="btn-3d btn-ghost" id="cdRename" type="button">${ico("studio")}<span>${this.esc(this.t("cat_rename"))}</span></button>
         <button class="btn-3d btn-emerald" id="cdQueue" type="button">${ico("convert")}<span>${this.esc(this.t("nav_convert"))}</span></button>
         <button class="btn-3d btn-ghost" id="cdSend" type="button">${ico("sender")}<span>DBI</span></button>
         <button class="btn-3d btn-primary" id="cdRt" type="button">${ico("rutracker")}<span>RuTracker</span></button>
         <button class="btn-3d btn-ghost" id="cdFolder" type="button">${ico("folder")}<span>${this.esc(this.t("btn_open_folder"))}</span></button>
         <button class="btn-3d btn-ghost" id="cdClose" type="button">${this.esc(this.t("btn_close"))}</button>`,
        "catalog"
      );
      b.querySelector("#cdCopyTid").onclick = () => { this.ipc("copy_text", { text: c.title_id || "" }); this.toast("ok", this.t("btn_copied")); };
      b.querySelector("#cdCopyName").onclick = () => { this.ipc("copy_text", { text: title || "" }); this.toast("ok", this.t("btn_copied")); };
      b.querySelector("#cdCopyPath").onclick = () => { this.ipc("copy_text", { text: c.path || "" }); this.toast("ok", this.t("btn_copied")); };
      const ovb = b.querySelector("#cdOverrideVer");
      if (ovb) ovb.onclick = () => this.openVersionOverrideModal(c);
      document.getElementById("cdSaveCov").onclick = async () => {
        if (!c.icon_url) { this.toast("warn", this.t("btn_save_cover") + ": -"); return; }
        const rr = await this.ipc("save_cover_image", { url: c.icon_url, fileName: `${(c.title_en || c.title_id || "cover").replace(/[^a-zA-Z0-9_-]/g, "_")}.png` });
        this.toast(rr.ok ? "ok" : "err", rr.ok ? (rr.data && rr.data.path ? rr.data.path : this.t("btn_saved")) : rr.error);
      };
      document.getElementById("cdCopyCov").onclick = () => this.copyCoverImage(c.icon_url, c.path);
      document.getElementById("cdCovFile").onclick = () => { this._pendingPickMode = "cat_cover_file"; this._pendingPickCtx = { path: c.path, titleId: c.title_id }; this.ipc("pick_files", { mode: "cat_cover_file" }); };
      document.getElementById("cdCovEshop").onclick = async () => {
        const r = await this.ipc("fetch_cover_eshop", { title: c.title_en || c.title_ru });
        if (r.ok && r.data && r.data.url) {
          const rep = await this.ipc("replace_catalog_cover", { path: c.path, titleId: c.title_id, imageUrl: r.data.url });
          this.toast(rep.ok ? "ok" : "warn", rep.ok ? this.t("btn_saved") : rep.error);
          window.StormModals.closeModal();
        } else {
          this.toast("warn", r.error || "Not found");
        }
      };
      const avb = b.querySelector("#cdAcceptVer");
      if (avb) avb.onclick = async () => { await this.ipc("accept_catalog_version", { titleId: c.title_id, version: c.available_update_version || c.latest_version }); this.toast("ok", this.t("btn_saved")); window.StormModals.closeModal(); };
      const tsb = b.querySelector("#cdToggleSkip");
      if (tsb) tsb.onclick = async () => { await this.ipc("skip_catalog_update", { titleId: c.title_id, signature: `${c.available_update_version}:${c.available_update_dlc}`, clear: !!c.update_skipped }); window.StormModals.closeModal(); };
      const cdb = b.querySelector("#cdCopyDlcs");
      if (cdb) cdb.onclick = () => { this.ipc("copy_text", { text: allMissingText }); this.toast("ok", this.t("btn_copied")); };
      b.querySelectorAll("[data-csi]").forEach((im) => { im.onclick = () => window.StormModals.openFullscreenGallery(shots, Number(im.dataset.csi)); });
      document.getElementById("cdStudio").onclick = () => window.StormModals.openControlStudio(c.path, c.title_en, c.title_ru, c.publisher);
      document.getElementById("cdQueue").onclick = async () => { await this.ipc("add_tasks", { paths: [c.path], operation: "convert", platform: c.platform, targetFormat: c.platform === "3ds" ? "zcci" : "nsz" }); this.switchPage("tasks"); window.StormModals.closeModal(); };
      document.getElementById("cdSend").onclick = () => window.StormModals.openSender([c.path]);
      document.getElementById("cdRename").onclick = () => this.openCatalogRename(c);
      document.getElementById("cdRt").onclick = () => window.StormModals.openRuTracker({ query: c.title_en || c.title_ru, topicId: c.update_topic_id || "" });
      document.getElementById("cdFolder").onclick = () => this.ipc("show_in_folder", { path: c.path });
      document.getElementById("cdClose").onclick = window.StormModals.closeModal;
    },

    openCatalogRename(c) {
      const curFile = (c.path || "").split(/[\/]/).pop() || "";
      const b = window.StormUI.openModal(
        this.t("cat_rename"),
        `<div class="field-block"><label class="field-label">${this.esc(this.t("lbl_title_en"))}</label><input class="storm-input" id="rnEn" value="${this.esc(c.title_en || "")}"/></div>
         <div class="field-block"><label class="field-label">${this.esc(this.t("lbl_title_ru"))}</label><input class="storm-input" id="rnRu" value="${this.esc(c.title_ru || "")}"/></div>
         <div class="field-block"><label class="field-label">${this.esc(this.t("lbl_publisher"))}</label><input class="storm-input" id="rnPub" value="${this.esc(c.publisher || "")}"/></div>
         <div class="field-block"><label class="field-label">${this.esc(this.t("lbl_out_file") || "Filename on disk")}</label><input class="storm-input mono" id="rnFile" value="${this.esc(curFile)}"/></div>
         <label class="check-row"><input class="storm-check" type="checkbox" id="rnPatch" checked/><span>${this.esc(this.t("cs_apply"))}</span></label>`,
        "modal-sm",
        `<button class="btn-3d btn-primary" id="rnSave" type="button">${this.esc(this.t("btn_save"))}</button>
         <button class="btn-3d btn-ghost" id="rnCancel" type="button">${this.esc(this.t("btn_cancel"))}</button>`,
        "studio"
      );
      document.getElementById("rnCancel").onclick = window.StormModals.closeModal;
      document.getElementById("rnSave").onclick = async () => {
        const res = await this.ipc("rename_catalog_item", {
          path: c.path, titleId: c.title_id,
          titleEn: b.querySelector("#rnEn").value.trim(),
          titleRu: b.querySelector("#rnRu").value.trim(),
          publisher: b.querySelector("#rnPub").value.trim(),
          newFileName: b.querySelector("#rnFile").value.trim(),
          patchFile: b.querySelector("#rnPatch").checked,
        });
        if (!res.ok) { this.toast("err", res.error || "Rename failed"); return; }
        this.toast("ok", this.t("btn_saved"));
        window.StormModals.closeModal();
      };
    },

    renderCatalog() {
      const all = this.state.catalog || [];
      const updCount = all.filter((c) => this.hasCatalogUpdate(c)).length;
      const skipCount = Object.keys((this.state.settings && this.state.settings.SkippedRuTrackerUpdates) || {}).length;
      document.getElementById("catUpdText").textContent = `${this.t("cat_updates_only")} (${updCount})`;
      document.getElementById("catSkipText").textContent = `${this.t("cat_skipped")} (${skipCount})`;
      const updBtn = document.getElementById("btnCatOnlyUpd");
      if (updBtn) updBtn.classList.toggle("has-updates", updCount > 0);

      const q = (document.getElementById("catSearch").value || "").toLowerCase();
      const filtered = all.filter((c) => {
        if (this.catPlatform !== "all" && c.platform !== this.catPlatform) return false;
        if (this.catOnlyUpdates && !this.hasCatalogUpdate(c)) return false;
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
        const hasUpd = this.hasCatalogUpdate(c);
        const platLabel = this.formatPlatformBadge(c);
        const platCls = platLabel === "SWITCH 2" ? "sw2" : "plat";
        const fmtLower = String(c.format || "").toLowerCase();
        const fmtCls = (fmtLower === "nsz" || fmtLower === "xcz" || fmtLower.startsWith("z")) ? "nsz" : "";
        const nextVer = c.available_update_version || c.latest_version || "";
        return `<div class="game-card${hasUpd ? " has-update" : ""}" data-ci="${idx}">
          <div class="game-cover-wrap">
            ${c.icon_url ? `<img src="${this.esc(c.icon_url)}" loading="lazy" alt="" onerror="this.remove()"/>` : ico("chip")}
            <div class="game-cover-top">${c.is_mod || c.has_mod ? `<span class="badge mod">${this.esc(c.mod_label || "MOD")}</span>` : (c.has_rus ? `<span class="badge ok rus">RUS</span>` : "<span></span>")}<span class="badge ${fmtCls}">${this.esc(c.format)}</span></div>
            <div class="game-cover-overlay"><span class="badge ${platCls}">${this.esc(platLabel)}</span><span class="badge region">${this.esc(c.region || "WW")}</span>${c.release_date ? `<span class="badge tabular">${this.esc(c.release_date)}</span>` : ""}</div>
          </div>
          <div class="game-card-body">
            <div class="game-card-title">${this.esc(title)}</div>
            <div class="game-card-sub">${this.esc(c.publisher || c.developer || "-")}</div>
            <div class="game-meta-row">
              <span class="badge info tabular">${this.esc(c.display_version || c.version || "1.0.0")}</span>
              <span class="badge mono">${this.esc(c.title_id)}</span>
              <span class="badge ${c.dlc_count ? "warn" : ""} tabular">DLC: ${c.dlc_count}${c.dlc_total ? "/" + c.dlc_total : ""}</span>
              <span class="badge tabular">${fmtBytes(c.size)}</span>
            </div>
            ${hasUpd ? `<div class="cat-upd-bar"><span class="badge cat-upd-pill">${this.esc(this.t("cat_upd_badge"))}</span>${nextVer ? `<span class="badge ok">↑ ${this.esc(nextVer)}</span>` : ""}${(c.available_update_dlc || 0) > (c.dlc_count || 0) ? `<span class="badge warn">+${(c.available_update_dlc || 0) - (c.dlc_count || 0)} DLC</span>` : ""}<button class="btn-3d btn-sm btn-ghost" data-cact="skip" data-ci="${idx}" type="button">${this.esc(this.t("cat_skip"))}</button></div>` : ""}
            <div class="game-card-actions">
              <button class="storm-sq-btn storm-sq-xs" data-cact="rutracker" data-ci="${idx}" data-tip="${this.esc(this.t("cat_tip_rutracker"))}">${ico("rutracker")}</button>
              <button class="storm-sq-btn storm-sq-xs" data-cact="rename" data-ci="${idx}" data-tip="${this.esc(this.t("cat_rename"))}">${ico("studio")}</button>
              <button class="storm-sq-btn storm-sq-xs" data-cact="cover" data-ci="${idx}" data-tip="${this.esc(this.t("cat_cover_eshop"))}">${ico("image")}</button>
              <button class="storm-sq-btn storm-sq-xs" data-cact="inspect" data-ci="${idx}" data-tip="${this.esc(this.t("tool_inspector"))}">${ico("inspector")}</button>
              <button class="storm-sq-btn storm-sq-xs" data-cact="folder" data-ci="${idx}" data-tip="${this.esc(this.t("btn_open_folder"))}">${ico("folder")}</button>
              <button class="storm-sq-btn storm-sq-xs" data-cact="menu" data-ci="${idx}" data-tip="${this.esc(this.t("cat_copy_group"))}" aria-label="${this.esc(this.t("cat_copy_group"))}">${ico("burger")}</button>
            </div>
          </div>
        </div>`;
      }).join("");
      this.promoteTooltips(grid);

      const openCatalogCtx = (c, x, y) => {
        const title = (this.lang() === "ru" && c.title_ru) ? c.title_ru : (c.title_en || c.title_ru);
        const missingAll = [...(c.missing_dlc_ids || []), ...(c.missing_dlcs || [])].filter(Boolean);
        const acceptVer = c.available_update_version || c.latest_version || "";
        this.openStormCtxMenu(x, y, [
          { hdr: title },
          { icon: "studio", label: this.t("cat_rename"), onClick: () => this.openCatalogRename(c) },
          { icon: "studio", label: this.t("tool_studio"), onClick: () => window.StormModals.openControlStudio(c.path, c.title_en, c.title_ru, c.publisher) },
          { icon: "inspector", label: this.t("tool_inspector"), onClick: () => window.StormModals.openInspector(c.path) },
          { sep: true },
          { hdr: this.t("cat_copy_group") },
          { icon: "copy", label: this.t("cat_copy_name"), onClick: () => { this.ipc("copy_text", { text: title || "" }); this.toast("ok", this.t("btn_copied")); } },
          { icon: "copy", label: this.t("cat_copy_ver"), onClick: () => { this.ipc("copy_text", { text: String(c.display_version || c.version || "1.0.0") }); this.toast("ok", this.t("btn_copied")); } },
          { icon: "copy", label: this.t("cat_copy_code"), onClick: () => { this.ipc("copy_text", { text: String(c.version_code || 0) }); this.toast("ok", this.t("btn_copied")); } },
          { icon: "copy", label: this.t("cat_copy_date"), onClick: () => { this.ipc("copy_text", { text: c.release_date || "" }); this.toast("ok", this.t("btn_copied")); } },
          { icon: "copy", label: this.t("cat_copy_tid"), onClick: () => { this.ipc("copy_text", { text: c.title_id || "" }); this.toast("ok", this.t("btn_copied")); } },
          { icon: "copy", label: this.t("cat_copy_size"), onClick: () => { this.ipc("copy_text", { text: fmtBytes(c.size) }); this.toast("ok", this.t("btn_copied")); } },
          { icon: "copy", label: this.t("cat_copy_missing_dlcs"), disabled: !missingAll.length, onClick: () => { this.ipc("copy_text", { text: missingAll.join("\n") }); this.toast("ok", this.t("btn_copied")); } },
          { icon: "image", label: this.t("cat_copy_cover"), onClick: () => this.copyCoverImage(c.icon_url, c.path) },
          { sep: true },
          { icon: "check", label: this.t("cat_accept_ver"), disabled: !acceptVer, onClick: async () => { await this.ipc("accept_catalog_version", { titleId: c.title_id, version: acceptVer }); this.toast("ok", this.t("btn_saved")); } },
          { icon: "sliders", label: this.t("cat_override_ver"), onClick: () => this.openVersionOverrideModal(c) },
          { icon: c.update_skipped ? "refresh" : "close", label: c.update_skipped ? this.t("cat_unskip") : this.t("cat_skip"), onClick: async () => { await this.ipc("skip_catalog_update", { titleId: c.title_id, signature: `${c.available_update_version}:${c.available_update_dlc}`, clear: !!c.update_skipped }); } },
          { sep: true },
          { icon: "rutracker", label: this.t("tool_rutracker"), onClick: () => window.StormModals.openRuTracker({ query: c.title_en || c.title_ru, topicId: c.update_topic_id || "" }) },
          { icon: "convert", label: this.t("cat_add_queue"), onClick: async () => { await this.ipc("add_tasks", { paths: [c.path], operation: "convert", platform: c.platform, targetFormat: c.platform === "3ds" ? "zcci" : "nsz" }); this.switchPage("tasks"); } },
          { icon: "sender", label: "DBI / QR", onClick: () => window.StormModals.openSender([c.path]) },
          { icon: "folder", label: this.t("btn_open_folder"), onClick: () => this.ipc("show_in_folder", { path: c.path }) },
        ]);
      };

      grid.querySelectorAll(".game-card[data-ci]").forEach((card) => {
        card.onclick = (e) => {
          if (e.target.closest("[data-cact]")) return;
          this.openCatalogDetails(filtered[Number(card.dataset.ci)]);
        };
        card.oncontextmenu = (e) => {
          e.preventDefault();
          const c = filtered[Number(card.dataset.ci)];
          if (c) openCatalogCtx(c, e.clientX, e.clientY);
        };
      });
      grid.querySelectorAll("[data-cact]").forEach((btn) => {
        btn.onclick = async (e) => {
          e.stopPropagation();
          const c = filtered[Number(btn.dataset.ci)];
          if (!c) return;
          const act = btn.dataset.cact;
          if (act === "rutracker") {
            window.StormModals.openRuTracker({ query: c.title_en || c.title_ru, topicId: c.update_topic_id || "" });
          } else if (act === "skip") {
            await this.ipc("skip_catalog_update", { titleId: c.title_id, signature: `${c.available_update_version}:${c.available_update_dlc}` });
          } else if (act === "inspect") {
            window.StormModals.openInspector(c.path);
          } else if (act === "folder") {
            this.ipc("show_in_folder", { path: c.path });
          } else if (act === "menu") {
            const r = btn.getBoundingClientRect();
            openCatalogCtx(c, r.left, r.bottom + 4);
          } else if (act === "cover") {
            const r = await this.ipc("fetch_cover_eshop", { title: c.title_en || c.title_ru });
            if (r.ok && r.data && r.data.url) {
              await this.ipc("replace_catalog_cover", { path: c.path, titleId: c.title_id, imageUrl: r.data.url });
              this.toast("ok", this.t("btn_saved"));
            } else this.toast("warn", r.error || "Not found");
          } else if (act === "rename") {
            this.openCatalogRename(c);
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
      const tb = document.getElementById("histTbody");
      tb.innerHTML = rows.map((h, i) => {
        const cls = h.status === "completed" ? "ok" : h.status === "failed" ? "err" : "warn";
        const diff = h.output_size > 0 && h.input_size > 0 ? h.output_size - h.input_size : 0;
        const diffTag = diff < 0 ? ` <span class="badge ok tabular">-${fmtBytes(-diff)}</span>` : "";
        return `<tr data-hidx="${i}">
          <td style="display:flex;align-items:center;gap:7px">${h.icon_base64 ? `<img class="task-thumb" src="${this.esc(h.icon_base64)}" alt="" style="width:24px;height:24px"/>` : ""}<span>${this.esc(h.name)}</span>${diffTag}<button class="storm-sq-btn storm-sq-xs" data-hmenu="${i}" style="margin-left:auto" type="button" aria-label="${this.esc(this.t("btn_open_folder"))}">${ico("burger")}</button><button class="storm-sq-btn storm-sq-xs danger" data-hdel="${this.esc(h.id)}" type="button" aria-label="${this.esc(this.t("btn_delete"))}">${ico("trash")}</button></td>
          <td class="center"><span class="badge accent">${this.esc(this.t(OP_KEYS[h.operation] || "nav_convert"))}</span></td>
          <td class="center">${this.esc(h.source_format)}</td>
          <td class="center">${this.esc(h.target_format)}</td>
          <td class="num">${fmtBytes(h.input_size)}</td>
          <td class="num">${fmtBytes(h.output_size)}</td>
          <td class="center"><span class="badge ${cls}">${this.esc(this.t(ST_KEYS[h.status] || "st_completed"))}</span></td>
          <td class="center tabular">${this.esc(h.finished_at)}</td>
        </tr>`;
      }).join("");
      const openHistCtx = (h, x, y) => {
        window.StormUI.openCtxMenu(x, y, [
          { icon: "folder", label: this.t("btn_open_folder"), onClick: () => this.ipc("show_in_folder", { path: h.output_path || "" }) },
          { icon: "copy", label: this.t("ctx_copy_log"), onClick: () => { this.ipc("copy_text", { text: h.logs || "" }); this.toast("ok", this.t("btn_copied")); } },
          { icon: "play", label: this.t("btn_start_all"), onClick: () => this.ipc("add_tasks", { paths: (h.input_paths && h.input_paths.length) ? h.input_paths : [h.output_path], operation: h.operation, targetFormat: (h.target_format || "").toLowerCase(), platform: h.platform }) },
        ]);
      };
      tb.querySelectorAll("[data-hmenu]").forEach((btn) => {
        btn.onclick = (ev) => {
          ev.stopPropagation();
          const h = rows[Number(btn.dataset.hmenu)];
          if (!h) return;
          const r = btn.getBoundingClientRect();
          openHistCtx(h, r.left, r.bottom + 4);
        };
      });
      tb.querySelectorAll("[data-hdel]").forEach((btn) => {
        btn.onclick = (ev) => { ev.stopPropagation(); this.ipc("delete_history_item", { id: btn.dataset.hdel }); };
      });
      tb.querySelectorAll("tr[data-hidx]").forEach((tr) => {
        const h = rows[Number(tr.dataset.hidx)];
        tr.onclick = () => {
          window.StormUI.openModal(
            h.name,
            `<div class="mono" style="font-size:11.5px;color:var(--muted);word-break:break-all">${this.esc(h.output_path || "")}</div>
             <pre class="log-view" style="max-height:360px">${this.esc(h.logs || this.t("no_logs"))}</pre>`,
            "modal-lg",
            `<button class="btn-3d btn-ghost" id="hlCopy" type="button">${ico("copy")}<span>${this.esc(this.t("btn_copy"))}</span></button>
             <button class="btn-3d btn-ghost" id="hlOpen" type="button">${ico("folder")}<span>${this.esc(this.t("btn_open_folder"))}</span></button>
             <button class="btn-3d btn-ghost" id="hlClose" type="button">${this.esc(this.t("btn_close"))}</button>`,
            "history"
          );
          document.getElementById("hlCopy").onclick = () => { this.ipc("copy_text", { text: h.logs || "" }); this.toast("ok", this.t("btn_copied")); };
          document.getElementById("hlOpen").onclick = () => this.ipc("show_in_folder", { path: h.output_path || "" });
          document.getElementById("hlClose").onclick = window.StormModals.closeModal;
        };
        tr.oncontextmenu = (e) => {
          e.preventDefault();
          openHistCtx(h, e.clientX, e.clientY);
        };
      });
    },

    // ==================== RESIZABLE 7-TAB SETTINGS MODAL (100% AppSettings PARITY) ====================
    openSettingsModal() {
      const m = document.getElementById("settingsModal");
      const card = document.getElementById("settingsCard");
      const s = this.state.settings || {};
      if (this.isMobileViewport()) {
        card.style.width = "";
        card.style.height = "";
      } else {
        if (s.SettingsModalW >= 620 && s.SettingsModalW !== 920) card.style.width = s.SettingsModalW + "px";
        if (s.SettingsModalH >= 480 && s.SettingsModalH !== 650) card.style.height = s.SettingsModalH + "px";
      }
      m.classList.remove("hidden");
      this.renderSettingsTabs();
      this.renderSettingsTab();
    },

    renderSettingsTabs() {
      const tabs = [
        ["appearance", "stab_appearance", "Palette"],
        ["general", "stab_general", "SlidersHorizontal"],
        ["switch", "stab_switch", "Cpu"],
        ["switch2", "stab_switch2", "bolt"],
        ["3ds", "stab_3ds", "Layers"],
        ["net", "stab_net", "DownloadCloud"],
        ["about", "stab_about", "Info"],
      ];
      const bar = document.getElementById("settingsTabs");
      bar.innerHTML = tabs.map(([id, k, ic]) => `<button class="modal-tab ${this.settingsTab === id ? "active" : ""}" data-stab="${id}" type="button">${ico(ic)}<span>${this.esc(this.t(k))}</span></button>`).join("");
      bar.querySelectorAll("[data-stab]").forEach((b) => {
        b.onclick = () => {
          this.settingsTab = b.dataset.stab;
          const idx = SETTINGS_TABS.indexOf(this.settingsTab);
          if (idx >= 0 && this.state && this.state.settings) {
            this.state.settings.SelectedSettingsTab = idx;
            this.persistSettingsSilent();
          }
          this.renderSettingsTabs();
          this.renderSettingsTab();
        };
      });
    },

    renderSettingsTab() {
      const s = this.state.settings || {};
      const ks = this.state.keysStatus || {};
      const body = document.getElementById("settingsBody");
      const tab = this.settingsTab;
      const chk = (k, lbl) => `<label class="check-row"><input class="storm-check" type="checkbox" data-sk="${k}" ${s[k] ? "checked" : ""}/><span>${this.esc(this.t(lbl))}</span></label>`;
      const pathRow = (k, lbl, target, isFile) => `<div class="field-block"><label class="field-label">${this.esc(lbl)}</label><div class="field-row"><input class="storm-input" data-sk="${k}" value="${this.esc(s[k] || "")}"/><button class="btn-3d btn-sm btn-ghost" data-pick="${target}" data-ptype="${isFile ? "file" : "dir"}" type="button">${ico("folder")}</button></div></div>`;

      if (tab === "appearance") {
        const curLang = s.Language || "auto";
        const curThemeObj = THEMES.find((x) => x[0] === (s.AppTheme || "midnight")) || THEMES[0];
        const curFontKey = FONT_ALIASES[s.AppFont || "century"] || s.AppFont || "century";
        const curFontObj = FONTS.find((x) => x[0] === curFontKey) || FONTS[0];
        body.innerHTML = `
          <div class="setting-section">
            <div class="settings-grid">
              <div class="setting-row"><label class="hv-field-label">${ico("Languages")} <span>${this.esc(this.t("set_language"))}</span></label>
                <select class="storm-select" id="setLang" style="width:190px">
                  ${LANG_OPTIONS.map(([c, n]) => `<option value="${c}" ${curLang === c ? "selected" : ""}>${this.esc(c === "auto" ? this.t("lang_auto") : n)}</option>`).join("")}
                </select>
              </div>
              <div class="setting-row"><label class="hv-field-label">${ico("ZoomIn")} <span>${this.esc(this.t("set_scale"))}</span></label>
                <select class="storm-select" id="setScale" style="width:130px">
                  ${[["auto", this.t("set_scale_auto")], ["90", "90%"], ["100", "100%"], ["110", "110%"], ["125", "125%"]].map(([v, n]) => `<option value="${v}" ${(s.UiScale || "auto") === v ? "selected" : ""}>${this.esc(n)}</option>`).join("")}
                </select>
              </div>
            </div>
            <div style="margin-top:4px">${chk("SyncEcosystemProfile", "set_sync_eco")}</div>
          </div>
          <div class="setting-section"><h4>${ico("MoonStar")}<span>${this.esc(this.t("set_themes"))}</span></h4>
            <div class="hv-icon-grid" id="themeChips">${THEMES.map(([k, n, c]) => `<button class="hv-facet-field hv-icon-tile ${(s.AppTheme || "midnight") === k ? "selected active" : ""}" data-theme="${k}" type="button"><span class="hv-icon-well" style="background:${c};border-color:rgba(255,255,255,0.28)"></span><span class="hv-icon-label-slot"><span class="hv-icon-label">${n}</span></span></button>`).join("")}</div>
          </div>
          <div class="setting-section"><h4>${ico("Droplet")}<span>${this.esc(this.t("set_accents"))}</span></h4>
            <div class="accent-dots" id="accentDots">${ACCENTS.map(([k, c, , , lbl]) => `<button class="accent-dot ${(s.AccentColorTheme || "violet") === k ? "active" : ""}" data-accent="${k}" style="background:${c}" data-tip="${this.esc(lbl)}" type="button" aria-label="${this.esc(lbl)}"></button>`).join("")}</div>
          </div>
          <div class="setting-section"><h4>${ico("Type")}<span>${this.esc(this.t("set_fonts"))}</span></h4>
            <div class="font-pills" id="fontPills">${FONTS.map(([k, n, fam]) => `<button class="font-pill ${curFontKey === k ? "active" : ""}" data-font="${k}" style="font-family:${this.esc(fam)}" type="button">${n}</button>`).join("")}</div>
          </div>
          <div class="setting-section"><h4>${ico("Monitor")}<span>${this.esc(this.t("set_appearance_preview"))}</span></h4>
            <div id="appearancePreview" class="hv-facet-field appearance-preview-card">
              <div class="appearance-preview-head">
                <span class="hv-field-label">${this.esc(this.t("set_preview_sample"))}: <strong id="apThemeMeta">${this.esc(curThemeObj[1])} / ${this.esc(curFontObj[1])}</strong></span>
                <span class="badge ok">${this.esc(this.t("set_preview_ready"))}</span>
              </div>
              <div class="appearance-preview-row">
                <span class="hv-btn hv-btn-primary">${ico("play")}<span>${this.esc(this.t("btn_start_all"))}</span></span>
                <span class="hv-btn hv-btn-emerald">${ico("add_file")}<span>${this.esc(this.t("btn_add_files"))}</span></span>
                <span class="hv-btn hv-btn-amber">${ico("pause")}<span>${this.esc(this.t("btn_pause_all"))}</span></span>
                <span class="hv-btn hv-btn-danger">${ico("stop")}<span>${this.esc(this.t("btn_stop_all"))}</span></span>
                <span class="hv-icon-well">${ico("Palette")}</span>
                <span class="hv-icon-well">${ico("ShieldCheck")}</span>
                <span class="hv-icon-well">${ico("DownloadCloud")}</span>
              </div>
            </div>
          </div>`;
        const syncPreviewMeta = () => {
          const tObj = THEMES.find((x) => x[0] === (s.AppTheme || "midnight")) || THEMES[0];
          const fk = FONT_ALIASES[s.AppFont || "century"] || s.AppFont || "century";
          const fObj = FONTS.find((x) => x[0] === fk) || FONTS[0];
          const m = body.querySelector("#apThemeMeta");
          if (m) m.textContent = `${tObj[1]} / ${fObj[1]}`;
        };
        body.querySelector("#setLang").onchange = (e) => { s.Language = e.target.value; this.applyTheme(); this.renderSettingsTabs(); this.renderSettingsTab(); };
        body.querySelector("#setScale").onchange = (e) => { s.UiScale = e.target.value; this.applyTheme(); };
        body.querySelectorAll("[data-theme]").forEach((b) => { b.onclick = () => { s.AppTheme = b.dataset.theme; this.applyTheme(); syncPreviewMeta(); body.querySelectorAll("[data-theme]").forEach((x) => { x.classList.toggle("active", x === b); x.classList.toggle("selected", x === b); }); }; });
        body.querySelectorAll("[data-accent]").forEach((b) => { b.onclick = () => { s.AccentColorTheme = b.dataset.accent; this.applyTheme(); body.querySelectorAll("[data-accent]").forEach((x) => x.classList.toggle("active", x === b)); }; });
        body.querySelectorAll("[data-font]").forEach((b) => { b.onclick = () => { s.AppFont = b.dataset.font; this.applyTheme(); syncPreviewMeta(); body.querySelectorAll("[data-font]").forEach((x) => x.classList.toggle("active", x === b)); if (window.StormUniformIconGrid) { const g = body.querySelector("#themeChips"); if (g) window.StormUniformIconGrid.sync(g, { maxLines: 3, minContentWidth: 74 }); } }; });
        const themeGrid = body.querySelector("#themeChips");
        if (themeGrid && window.StormUniformIconGrid) {
          window.StormUniformIconGrid.observe(themeGrid, { maxLines: 3, minContentWidth: 74 });
        }
      } else if (tab === "general") {
        body.innerHTML = `
          <div class="setting-section">
            <div class="settings-grid">
              ${chk("MinimizeToTrayOnClose", "tip_close_tray")}
              ${chk("EnableSoundNotifications", "set_sound")}
              ${chk("AutoDownloadCovers", "cat_cover_eshop")}
              ${chk("SmartProcessing", "set_smart_proc")}
              ${chk("ComplexFolders", "set_complex_dirs")}
              ${chk("EnableDlcCompletenessCheck", "set_dlc_check")}
            </div>
            <div class="settings-grid" style="margin-top:6px">
              <div class="setting-row"><label>${this.esc(this.t("set_concurrent"))}: <strong id="valConc">${s.ConcurrentTasks || 2}</strong></label><input class="storm-range" type="range" min="1" max="8" data-sk="ConcurrentTasks" value="${s.ConcurrentTasks || 2}" style="width:170px"/></div>
              <div class="setting-row"><label>${this.esc(this.t("set_cores"))}: <strong id="valCores">${s.UsedCores || 4}</strong></label><input class="storm-range" type="range" min="1" max="16" data-sk="UsedCores" value="${s.UsedCores || 4}" style="width:170px"/></div>
            </div>
          </div>
          <div class="setting-section" style="flex-direction:row;flex-wrap:wrap">
            <button class="btn-3d btn-ghost" id="btnPurgeTmp" type="button">${ico("trash")}<span>${this.esc(this.t("set_purge_tmp"))}</span></button>
            <button class="btn-3d btn-ghost" id="btnClearCovers" type="button">${ico("image")}<span>${this.esc(this.t("set_clear_covers"))}</span></button>
            <button class="btn-3d btn-ghost" id="btnOpenCoversDir" type="button">${ico("folder")}<span>${this.esc(this.t("set_open_covers"))}</span></button>
            <button class="btn-3d btn-ghost" id="btnOpenLogsDir" type="button">${ico("logs")}<span>${this.esc(this.t("set_open_logs"))}</span></button>
            <button class="btn-3d btn-ghost" id="btnOpenPatchesDir" type="button">${ico("wrench")}<span>${this.esc(this.t("set_open_patches"))}</span></button>
          </div>`;
        body.querySelector('[data-sk="ConcurrentTasks"]').oninput = (e) => { body.querySelector("#valConc").textContent = e.target.value; };
        body.querySelector('[data-sk="UsedCores"]').oninput = (e) => { body.querySelector("#valCores").textContent = e.target.value; };
        body.querySelector("#btnPurgeTmp").onclick = async () => { const r = await this.ipc("purge_temp"); this.toast("ok", `${this.t("set_purge_tmp")}: ${(r.data && r.data.removed) || 0}`); };
        body.querySelector("#btnClearCovers").onclick = async () => { await this.ipc("clear_covers_cache"); this.toast("ok", this.t("btn_done")); };
        body.querySelector("#btnOpenCoversDir").onclick = async () => { const r = await this.ipc("open_covers_folder", {}); if (!r.ok) this.toast("err", r.error || "Error"); };
        body.querySelector("#btnOpenLogsDir").onclick = async () => { const r = await this.ipc("open_logs_folder", {}); if (!r.ok) this.toast("err", r.error || "Error"); };
        body.querySelector("#btnOpenPatchesDir").onclick = async () => { const r = await this.ipc("open_patches_folder", {}); if (!r.ok) this.toast("err", r.error || "Error"); };
      } else if (tab === "switch") {
        const emuDirs = s.EmulatorDirectories || [];
        body.innerHTML = `
          <div class="setting-section">
            <div style="display:flex;align-items:center;gap:8px;flex-wrap:wrap">
              <span class="badge ${ks.switchValid ? "ok" : "err"}">${this.esc(ks.switchValid ? this.t("keys_ok") : this.t("keys_missing"))}</span>
              <span style="font-size:11.5px;color:var(--muted)" class="mono">${this.esc(ks.switchSummary || "")}</span>
            </div>
            ${pathRow("KeysPath", "prod.keys", "keys", true)}
            <div class="setting-row" style="flex-wrap:wrap;gap:8px">
              <label>${this.esc(this.t("set_online_keys") || "Online Switch keys")}</label>
              <div style="display:flex;align-items:center;gap:8px;flex-wrap:wrap">
                <select class="storm-select compact" id="setOnlineKeysVer" style="width:110px">
                  ${["23.0.0","22.5.0","22.1.0","22.0.0","21.2.0","21.1.0","21.0.1","21.0.0","20.5.0","20.1.0","20.0.1","20.0.0","19.0.1"].map((v) => `<option value="${v}">${v}</option>`).join("")}
                </select>
                <button class="btn-3d btn-sm btn-primary" id="btnDlOnlineKeys" type="button">${ico("download")}<span>${this.esc(this.t("btn_dl_keys") || "Download")}</span></button>
                <div class="ver-boxes" title="Firmware version XX.X.X">
                  <input class="ver-box" id="vk1" maxlength="1" inputmode="numeric"/>
                  <input class="ver-box" id="vk2" maxlength="1" inputmode="numeric"/>
                  <span class="ver-dot">.</span>
                  <input class="ver-box" id="vk4" maxlength="1" inputmode="numeric"/>
                  <span class="ver-dot">.</span>
                  <input class="ver-box" id="vk6" maxlength="1" inputmode="numeric"/>
                </div>
              </div>
            </div>
            ${pathRow("OutputFolder", this.t("set_out_folder"), "output", false)}
            ${pathRow("SdmcArchiveFolder", this.t("set_sdmc_folder"), "sdmc_archive", false)}
            <div class="settings-grid">
              <div class="setting-row"><label>${this.esc(this.t("set_comp_lvl"))}: <strong id="valComp">${s.CompressionLevel || 19}</strong></label><input class="storm-range" type="range" min="1" max="22" data-sk="CompressionLevel" value="${s.CompressionLevel || 19}" style="width:160px"/></div>
              <div class="setting-row"><label>${this.esc(this.t("set_build_mode"))}</label>
                <select class="storm-select" data-sk="MultiContentBuildMode" style="width:155px">
                  <option value="Smart" ${s.MultiContentBuildMode === "Smart" ? "selected" : ""}>Smart</option>
                  <option value="MultiContent" ${s.MultiContentBuildMode === "MultiContent" ? "selected" : ""}>Multi-Content</option>
                  <option value="HardPatch" ${s.MultiContentBuildMode === "HardPatch" ? "selected" : ""}>HardPatch</option>
                </select>
              </div>
              <div class="setting-row"><label>${this.esc(this.t("set_keygen"))}</label><input class="storm-input tabular" type="number" min="1" max="25" data-sk="KeyGeneration" value="${s.KeyGeneration || 19}" style="width:90px"/></div>
              <div class="setting-row"><label>${this.esc(this.t("set_rsv_val"))}</label>
                <select class="storm-select" id="RsvCapCombo" data-sk="RsvCap" style="width:225px">
                  ${RSV_PRESETS.map(([val, lbl]) => {
                    const text = val === 65796 ? `FW 1.0 (65796 - ${this.t("set_rsv_disable")})` : lbl;
                    return `<option value="${val}" ${Number(s.RsvCap || 268435656) === val ? "selected" : ""}>${this.esc(text)}</option>`;
                  }).join("")}
                  ${!RSV_PRESETS.some(([val]) => val === Number(s.RsvCap || 268435656)) ? `<option value="${Number(s.RsvCap)}" selected>Custom (${Number(s.RsvCap)})</option>` : ""}
                </select>
              </div>
            </div>
            <div class="field-block"><label class="field-label">${this.esc(this.t("set_keep_langs"))}</label><input class="storm-input" id="setKeepLangs" value="${this.esc((s.KeepLanguages || []).join(","))}" placeholder="en,ru"/></div>
          </div>
          <div class="setting-section">
            <h4>${ico("folder")}<span>${this.esc(this.t("set_emu_dirs"))} (${emuDirs.length})</span></h4>
            <div style="display:flex;gap:8px;flex-wrap:wrap">
              <button class="btn-3d btn-sm btn-emerald" id="btnDetectEmu" type="button">${ico("search")}<span>${this.esc(this.t("set_emu_detect"))}</span></button>
              <button class="btn-3d btn-sm btn-primary" id="btnSyncKeys" type="button">${ico("refresh")}<span>${this.esc(this.t("set_sync_keys"))}</span></button>
            </div>
            <div class="mono" style="font-size:11px;color:var(--muted)">${emuDirs.map((d) => this.esc(d)).join("<br/>") || "-"}</div>
          </div>
          <div class="setting-section">
            <div class="settings-grid">
              ${chk("TrimXci", "set_trim_xci")}
              ${chk("RemoveTitlerights", "set_titlerights")}
              ${chk("SplitFat32", "set_fat32")}
              ${chk("SolidCompression", "set_solid")}
              ${chk("RemoveDeltaNca", "set_delta")}
              ${chk("OptimizeModAssets", "set_opt_mods")}
              ${chk("AutoInject60fpsPatches", "set_60fps")}
              ${chk("EnableRsvCap", "set_rsv_cap")}
              ${chk("DeleteSourceOnSuccess", "lbl_del_src")}
            </div>
          </div>`;
        body.querySelector('[data-sk="CompressionLevel"]').oninput = (e) => { body.querySelector("#valComp").textContent = e.target.value; };
        const vBoxes = ["vk1","vk2","vk4","vk6"].map((id) => body.querySelector("#" + id));
        const curKv = (s.KeysVersion || "23.0.0").replace(/[^0-9]/g, "").padEnd(4, "0");
        vBoxes.forEach((el, i) => { if (el) el.value = curKv[i] || "0"; });
        const syncKv = () => { s.KeysVersion = `${vBoxes[0].value||"0"}${vBoxes[1].value||"0"}.${vBoxes[2].value||"0"}.${vBoxes[3].value||"0"}`; };
        vBoxes.forEach((el, i) => {
          if (!el) return;
          el.oninput = () => { el.value = el.value.replace(/\D/g, "").slice(-1); syncKv(); if (el.value && vBoxes[i+1]) vBoxes[i+1].focus(); };
          el.onkeydown = (e) => { if (e.key === "Backspace" && !el.value && vBoxes[i-1]) { vBoxes[i-1].focus(); vBoxes[i-1].select(); } };
        });
        const dlBtn = body.querySelector("#btnDlOnlineKeys");
        if (dlBtn) dlBtn.onclick = async () => {
          const ver = body.querySelector("#setOnlineKeysVer").value;
          dlBtn.disabled = true;
          const r = await this.ipc("download_online_keys", { version: ver });
          dlBtn.disabled = false;
          this.toast(r.ok ? "ok" : "err", r.ok ? `Keys ${r.data.version} (${r.data.keyCount})` : r.error);
        };
        body.querySelector("#setKeepLangs").onchange = (e) => { s.KeepLanguages = e.target.value.split(",").map((x) => x.trim()).filter(Boolean); };
        body.querySelector("#btnDetectEmu").onclick = async () => {
          const r = await this.ipc("detect_emulators");
          this.toast("ok", `${this.t("set_emu_found")}: ${(r.data && r.data.found && r.data.found.length) || 0}`);
        };
        body.querySelector("#btnSyncKeys").onclick = async () => {
          const r = await this.ipc("sync_keys_to_emulators");
          this.toast(r.ok ? "ok" : "warn", r.ok ? `${this.t("set_keys_synced")}: ${r.data.synced}` : r.error);
        };
      } else if (tab === "switch2") {
        body.innerHTML = `
          <div class="setting-section">
            <div style="display:flex;align-items:center;gap:8px">
              <span class="badge ${ks.switch2Valid ? "ok" : "err"}">${this.esc(ks.switch2Valid ? "Switch 2 OK" : this.t("keys_missing"))}</span>
              <span style="font-size:11.5px;color:var(--muted)" class="mono">${this.esc(ks.switch2Summary || "")}</span>
            </div>
            ${pathRow("Switch2KeysPath", "Switch 2 prod.keys", "keys_switch2", true)}
            ${pathRow("Switch2TitleKeysPath", "Switch 2 title.keys", "keys_s2_title", true)}
            ${pathRow("OutputFolderSwitch2", this.t("set_s2_out"), "output_switch2", false)}
            ${pathRow("Switch2DownloadsFolder", "Switch 2 Downloads", "switch2_downloads", false)}
            ${pathRow("Switch2ModsFolder", "Switch 2 Mods", "switch2_mods", false)}
            <div class="settings-grid">
              <div class="setting-row"><label>${this.esc(this.t("set_s2_fmt"))}</label>
                <select class="storm-select" data-sk="Switch2OutputFormat" style="width:120px">
                  ${["nsz", "nsp", "nup"].map((f) => `<option value="${f}" ${(s.Switch2OutputFormat || "nsz") === f ? "selected" : ""}>${f.toUpperCase()}</option>`).join("")}
                </select>
              </div>
              <div class="setting-row"><label>${this.esc(this.t("set_s2_comp_lvl"))}: <strong id="valS2Comp">${s.Switch2CompressionLevel || 18}</strong></label><input class="storm-range" type="range" min="1" max="22" data-sk="Switch2CompressionLevel" value="${s.Switch2CompressionLevel || 18}" style="width:150px"/></div>
              <div class="setting-row"><label>${this.esc(this.t("set_s2_blk"))}</label><input class="storm-input tabular" type="number" min="1" max="16" data-sk="Switch2BlockSizeMb" value="${s.Switch2BlockSizeMb || 1}" style="width:90px"/></div>
              <div class="setting-row"><label>${this.esc(this.t("set_s2_thr"))}</label><input class="storm-input tabular" type="number" min="1" max="16" data-sk="Switch2Threads" value="${s.Switch2Threads || 4}" style="width:90px"/></div>
            </div>
            <div style="display:flex;gap:8px;flex-wrap:wrap">
              <button class="btn-3d btn-emerald" id="btnScanS2" type="button">${ico("search")}<span>${this.esc(this.t("set_s2_scan"))}</span></button>
              <button class="btn-3d btn-primary" id="btnAutoDetectS2Keys" type="button">${ico("key")}<span>${this.esc(this.t("set_auto_detect_s2"))}</span></button>
              <button class="btn-3d btn-ghost" id="btnPatchEmuExe" type="button">${ico("wrench")}<span>${this.esc(this.t("set_patch_emu_exe"))}</span></button>
              <button class="btn-3d btn-ghost" id="btnRestoreEmuBak" type="button">${ico("refresh")}<span>${this.esc(this.t("set_restore_emu_bak"))}</span></button>
            </div>
          </div>
          <div class="setting-section">
            <div class="settings-grid">
              ${chk("Switch2BlockCompression", "set_s2_comp")}
              ${chk("Switch2SmartShrink", "set_s2_shrink")}
              ${chk("Switch2AutoStitchMultiContent", "set_s2_stitch")}
              ${chk("Switch2HardPatchRomfs", "set_s2_hp")}
              ${chk("Switch2ZstdRomfs", "set_s2_zstd_rfs")}
              ${chk("Switch2AutoInjectMods", "set_s2_inject_mods")}
              ${chk("Switch2DlcUnlocker", "set_s2_dlc")}
              ${chk("Switch2StripPersonalizedTickets", "set_s2_strip")}
              ${chk("Switch2PatchMinRequiredOs", "set_s2_minos")}
              ${chk("Switch2VerifyIntegrityAfterBuild", "set_s2_verify")}
              ${chk("Switch2DeleteSourceOnSuccess", "lbl_del_src")}
            </div>
          </div>`;
        body.querySelector('[data-sk="Switch2CompressionLevel"]').oninput = (e) => { body.querySelector("#valS2Comp").textContent = e.target.value; };
        body.querySelector("#btnScanS2").onclick = async () => {
          const r = await this.ipc("scan_switch2_downloads");
          this.toast(r.ok ? "ok" : "warn", r.ok ? `${r.data.added}` : r.error);
        };
        body.querySelector("#btnAutoDetectS2Keys").onclick = async () => {
          const r = await this.ipc("auto_detect_switch2_keys", {});
          if (r.ok && r.data) {
            if (r.data.prodKeys) s.Switch2KeysPath = r.data.prodKeys;
            if (r.data.titleKeys) s.Switch2TitleKeysPath = r.data.titleKeys;
            this.renderSettingsTab();
            this.toast(r.data.saved ? "ok" : "warn", r.data.saved ? `${r.data.prodKeys || "-"}` : this.t("keys_missing"));
          } else {
            this.toast("err", r.error || "Error");
          }
        };
        body.querySelector("#btnPatchEmuExe").onclick = () => {
          this._pendingPickMode = "emu_exe";
          this.ipc("pick_files", { mode: "emu_exe" });
        };
        body.querySelector("#btnRestoreEmuBak").onclick = () => {
          this._pendingPickMode = "emu_bak";
          this.ipc("pick_files", { mode: "emu_bak" });
        };
      } else if (tab === "3ds") {
        body.innerHTML = `
          <div class="setting-section">
            <div style="display:flex;align-items:center;gap:8px;flex-wrap:wrap">
              <span class="badge ${ks.threeDsValid ? "ok" : "err"}">${this.esc(ks.threeDsValid ? this.t("set_3ds_keys_ok") : this.t("set_3ds_keys_miss"))}</span>
              <span style="font-size:11.5px;color:var(--muted)" class="mono">${this.esc(ks.threeDsSummary || "")}</span>
            </div>
            ${pathRow("KeysPath3ds", "boot9.bin / seeddb.bin / aes_keys.txt", "keys_3ds", true)}
            ${pathRow("OutputFolder3ds", this.t("set_3ds_out"), "output_3ds", false)}
            <div class="setting-row"><label>${this.esc(this.t("set_3ds_fmt"))}</label>
              <select class="storm-select" data-sk="DefaultFormat3ds" style="width:150px">
                ${["zcci", "zcxi", "zcia", "cci", "cia", "3dsx"].map((f) => `<option value="${f}" ${(s.DefaultFormat3ds || "zcci") === f ? "selected" : ""}>${f.toUpperCase()}</option>`).join("")}
              </select>
            </div>
            ${chk("HardPatch3ds", "set_3ds_hp")}
          </div>
          <div class="setting-section">
            <h4>${ico("watch")}<span>${this.esc(this.t("set_watch_hdr"))} (3DS)</span></h4>
            ${chk("EnableWatchFolder3ds", "set_enable_watch")}
            ${pathRow("WatchFolder3ds", this.t("set_watch_3ds"), "watch_3ds", false)}
            <div class="settings-grid">
              <div class="setting-row"><label>${this.esc(this.t("set_watch_action"))}</label>
                <select class="storm-select" data-sk="WatchFolderAction3ds" style="width:140px">
                  ${["convert", "compress", "pack", "unpack", "multi", "verify"].map((a) => `<option value="${a}" ${(s.WatchFolderAction3ds || "convert") === a ? "selected" : ""}>${a}</option>`).join("")}
                </select>
              </div>
              <div class="setting-row"><label>${this.esc(this.t("set_watch_fmt"))}</label>
                <select class="storm-select" data-sk="WatchFolderFormat3ds" style="width:120px">
                  ${["zcci", "zcxi", "zcia", "cci", "cia"].map((f) => `<option value="${f}" ${(s.WatchFolderFormat3ds || "zcci") === f ? "selected" : ""}>${f.toUpperCase()}</option>`).join("")}
                </select>
              </div>
            </div>
          </div>`;
      } else if (tab === "net") {
        body.innerHTML = `
          <div class="setting-section">
            <h4>${ico("watch")}<span>${this.esc(this.t("set_watch_hdr"))} (Switch)</span></h4>
            ${chk("EnableWatchFolderSwitch", "set_enable_watch")}
            ${pathRow("WatchFolderSwitch", this.t("set_watch_sw"), "watch_switch", false)}
            <div class="settings-grid">
              <div class="setting-row"><label>${this.esc(this.t("set_watch_action"))}</label>
                <select class="storm-select" data-sk="WatchFolderActionSwitch" style="width:140px">
                  ${["convert", "compress", "multi", "pack", "unpack", "verify"].map((a) => `<option value="${a}" ${(s.WatchFolderActionSwitch || "convert") === a ? "selected" : ""}>${a}</option>`).join("")}
                </select>
              </div>
              <div class="setting-row"><label>${this.esc(this.t("set_watch_fmt"))}</label>
                <select class="storm-select" data-sk="WatchFolderFormatSwitch" style="width:120px">
                  ${["nsz", "nsp", "xcz", "xci", "nup"].map((f) => `<option value="${f}" ${(s.WatchFolderFormatSwitch || "nsz") === f ? "selected" : ""}>${f.toUpperCase()}</option>`).join("")}
                </select>
              </div>
            </div>
          </div>
          <div class="setting-section">
            <h4>${ico("rutracker")}<span>RuTracker</span></h4>
            <div class="settings-grid">
              <div class="field-block"><label class="field-label">${this.esc(this.t("rt_username"))}</label><input class="storm-input" data-sk="RuTrackerUsername" value="${this.esc(s.RuTrackerUsername || "")}"/></div>
              <div class="field-block"><label class="field-label">${this.esc(this.t("rt_password"))}</label><div class="field-row"><input class="storm-input" type="password" id="setRtPass" placeholder="***"/><button class="btn-3d btn-sm btn-emerald" id="setRtLogin" type="button">${this.esc(this.t("rt_login_btn"))}</button></div></div>
              <div class="field-block"><label class="field-label">${this.esc(this.t("rt_mirror"))}</label><input class="storm-input" data-sk="RuTrackerMirror" value="${this.esc(s.RuTrackerMirror || "")}"/></div>
              <div class="field-block"><label class="field-label">${this.esc(this.t("rt_proxy"))}</label><input class="storm-input" data-sk="RuTrackerProxy" value="${this.esc(s.RuTrackerProxy || "")}"/></div>
              <div class="field-block"><label class="field-label">${this.esc(this.t("rt_cookie"))}</label><input class="storm-input" type="password" data-sk="RuTrackerCookie" value="${this.esc(s.RuTrackerCookie || "")}"/></div>
              <div class="field-block"><label class="field-label">${this.esc(this.t("rt_cf_token"))}</label><input class="storm-input" type="password" data-sk="RuTrackerCfClearance" value="${this.esc(s.RuTrackerCfClearance || "")}"/></div>
            </div>
            <div class="field-block"><label class="field-label">${this.esc(this.t("rt_ua"))}</label><input class="storm-input mono" data-sk="RuTrackerUserAgent" value="${this.esc(s.RuTrackerUserAgent || "")}"/></div>
            ${pathRow("RuTrackerDownloadFolder", this.t("rt_dl_folder"), "rutracker_dl", false)}
            <div class="settings-grid">
              <div class="setting-row"><label>${this.esc(this.t("rt_speed_mode"))}</label>
                <select class="storm-select" data-sk="RuTrackerSpeedLimitMode" style="width:155px">
                  <option value="AutoHeadroom" ${s.RuTrackerSpeedLimitMode === "AutoHeadroom" ? "selected" : ""}>${this.esc(this.t("rt_speed_auto"))}</option>
                  <option value="Manual" ${s.RuTrackerSpeedLimitMode === "Manual" ? "selected" : ""}>${this.esc(this.t("rt_speed_manual"))}</option>
                  <option value="Unlimited" ${s.RuTrackerSpeedLimitMode === "Unlimited" ? "selected" : ""}>${this.esc(this.t("rt_speed_unlim"))}</option>
                </select>
              </div>
              <div class="setting-row"><label>${this.esc(this.t("rt_speed_reserve"))}</label><input class="storm-input tabular" type="number" step="0.5" min="0" data-sk="RuTrackerReserveMbps" value="${s.RuTrackerReserveMbps || 2}" style="width:90px"/></div>
              <div class="setting-row"><label>${this.esc(this.t("rt_max_dl"))}</label><input class="storm-input tabular" type="number" min="0" data-sk="RuTrackerMaxDownloadMbps" value="${s.RuTrackerMaxDownloadMbps || 0}" style="width:90px"/></div>
              <div class="setting-row"><label>${this.esc(this.t("rt_max_ul"))}</label><input class="storm-input tabular" type="number" min="0" data-sk="RuTrackerMaxUploadMbps" value="${s.RuTrackerMaxUploadMbps || 0}" style="width:90px"/></div>
              <div class="setting-row"><label>${this.esc(this.t("rt_max_conc_dl"))}</label><input class="storm-input tabular" type="number" min="1" max="16" data-sk="RuTrackerMaxConcurrentDownloads" value="${s.RuTrackerMaxConcurrentDownloads || 4}" style="width:90px"/></div>
              <div class="setting-row"><label>${this.esc(this.t("rt_max_conc_build"))}</label><input class="storm-input tabular" type="number" min="1" max="8" data-sk="RuTrackerMaxConcurrentBuilds" value="${s.RuTrackerMaxConcurrentBuilds || 2}" style="width:90px"/></div>
            </div>
            <div class="settings-grid">
              ${chk("RuTrackerUseDoh", "rt_access_doh")}
              ${chk("RuTrackerAutoBuildTask", "rt_auto_build")}
              ${chk("RuTrackerAutoSeed", "rt_auto_seed")}
              ${chk("RuTrackerDeleteSourceOnSuccess", "lbl_del_src")}
            </div>
          </div>`;
        body.querySelector("#setRtLogin").onclick = async () => {
          const u = (s.RuTrackerUsername || "").trim();
          const pw = body.querySelector("#setRtPass").value;
          if (!u || !pw) return;
          const r = await this.ipc("rutracker_login", { username: u, password: pw });
          this.toast(r.ok ? "ok" : "err", r.ok ? this.t("rt_login_ok") : r.error);
        };
      } else if (tab === "about") {
        // Canonical 3-block Law 66 About Tab (test_storm_about_tab_standard.py compliant)
        const tel = this.telemetry || {};
        const keyTxt = `S1:${ks.switchValid ? "OK" : "-"} S2:${ks.switch2Valid ? "OK" : "-"} 3DS:${ks.threeDsValid ? "OK" : "-"}`;
        const tpl = document.getElementById("spAbout");
        if (tpl) {
          body.innerHTML = "";
          const clone = tpl.cloneNode(true);
          clone.id = "spAboutActive";
          clone.classList.remove("hidden");
          const tplGrid = tpl.querySelector("#aboutSysCard");
          if (tplGrid) tplGrid.id = "aboutSysCardTpl";
          body.appendChild(clone);
          const vEl = clone.querySelector("#aboutVersion");
          if (vEl) vEl.textContent = String(this.state.version || APP_VERSION).replace(/^[vV]/, "");
          const liveGrid = document.getElementById("aboutSysCard");
          if (liveGrid) {
            document.getElementById("aboutSysCard").innerHTML = `
              <div class="about-sys-tile hv-facet-field"><span class="hv-field-label">${this.esc(this.t("about_ver"))}</span><strong>${this.esc(this.state.version || APP_VERSION)}</strong></div>
              <div class="about-sys-tile hv-facet-field"><span class="hv-field-label">${this.esc(this.t("about_os"))}</span><strong>${this.esc((tel.os || "windows") + " / " + (tel.arch || "x86_64"))}</strong></div>
              <div class="about-sys-tile hv-facet-field"><span class="hv-field-label">${this.esc(this.t("about_core"))}</span><strong>${this.esc(this.t("about_core_val"))}</strong></div>
              <div class="about-sys-tile hv-facet-field"><span class="hv-field-label">${this.esc(this.t("about_mode"))}</span><strong>${this.esc(tel.isPortable ? this.t("mode_portable") : this.t("mode_installed"))}</strong></div>
              <div class="about-sys-tile hv-facet-field"><span class="hv-field-label">${this.esc(this.t("about_hw"))}</span><strong>${this.esc((tel.rssMb ? tel.rssMb.toFixed(1) + " MB" : "-") + " / " + (tel.threads || 4))}</strong></div>
              <div class="about-sys-tile hv-facet-field"><span class="hv-field-label">${this.esc(this.t("about_keys"))}</span><strong>${this.esc(keyTxt)}</strong></div>
            `;
            liveGrid.id = "aboutSysCardActive";
          }
          if (tplGrid) tplGrid.id = "aboutSysCard";
          const cu = clone.querySelector("#btnCheckUpdatesAbout");
          if (cu) cu.onclick = async () => {
            this.toast("info", this.t("upd_checking"));
            const r = await this.ipc("check_updates");
            if (r.ok && r.data && r.data.has_update) this.openUpdateModal(r.data);
            else this.toast("ok", this.t("upd_up_to_date"));
          };
          clone.querySelectorAll("[data-open-url]").forEach((btn) => {
            btn.onclick = () => this.ipc("open_external", { url: btn.dataset.openUrl });
          });
        }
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
          else if (el.type === "range" || el.type === "number" || k === "RsvCap") s[k] = Number(el.value);
          else s[k] = el.value;
        });
      });
      window.StormUI.syncSelects(body);
      window.StormUI.syncRanges(body);
      this.promoteTooltips(body);
    },

    // Persist & debounce search inputs
    restoreUiState() {
      const s = this.state && this.state.settings;
      if (!s) return;
      const bp = document.getElementById("taskBottomPane");
      if (bp) {
        if (s.TaskPanelVisible === false) bp.classList.add("hidden");
        else if (s.LogPanelHeight >= 110 && s.LogPanelHeight <= 520) bp.style.height = `${s.LogPanelHeight}px`;
      }
      const sp = document.getElementById("selPlatform");
      if (sp && typeof s.SelectedPlatformIndex === "number" && sp.options[s.SelectedPlatformIndex]) {
        sp.selectedIndex = s.SelectedPlatformIndex;
      }
      if (typeof s.SelectedSettingsTab === "number" && SETTINGS_TABS[s.SelectedSettingsTab]) {
        this.settingsTab = SETTINGS_TABS[s.SelectedSettingsTab];
      }
      if (!s.ColumnWidths || typeof s.ColumnWidths !== "object") s.ColumnWidths = {};
      if (!s.LastOutPaths || typeof s.LastOutPaths !== "object") s.LastOutPaths = {};
    },

    async saveSettingsAndClose() {
      if (!this.isMobileViewport()) {
        const card = document.getElementById("settingsCard");
        const r = card.getBoundingClientRect();
        this.state.settings.SettingsModalW = Math.round(r.width);
        this.state.settings.SettingsModalH = Math.round(r.height);
      }
      const tabIdx = SETTINGS_TABS.indexOf(this.settingsTab);
      if (tabIdx >= 0) this.state.settings.SelectedSettingsTab = tabIdx;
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
      let cw = 0, ch = 0, cdpr = 1;
      const syncSize = () => {
        const dpr = Math.min(window.devicePixelRatio || 1, 2);
        if (cw !== window.innerWidth || ch !== window.innerHeight || cdpr !== dpr) {
          cw = window.innerWidth;
          ch = window.innerHeight;
          cdpr = dpr;
          cv.width = Math.round(cw * dpr);
          cv.height = Math.round(ch * dpr);
          ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
        }
      };
      this._canvasSyncSize = syncSize;
      syncSize();
      if (!this._canvasResizeBound) {
        this._canvasResizeBound = true;
        window.addEventListener("resize", () => { if (this._canvasSyncSize) this._canvasSyncSize(); }, { passive: true });
      }
      const tick = () => {
        if (document.hidden || document.body.classList.contains("low-ram")) { this._canvasRaf = 0; return; }
        ctx.clearRect(0, 0, cw, ch);
        const rawRgb = getComputedStyle(document.documentElement).getPropertyValue("--accent-rgb").trim();
        const rgb = /^\d+\s*,\s*\d+\s*,\s*\d+$/.test(rawRgb) ? rawRgb : "139, 92, 246";
        ctx.fillStyle = `rgba(${rgb}, 0.25)`;
        pts.forEach((p) => {
          p.x = (p.x + p.vx + cw) % Math.max(1, cw);
          p.y = (p.y + p.vy + ch) % Math.max(1, ch);
          ctx.beginPath();
          ctx.arc(p.x, p.y, p.r, 0, Math.PI * 2);
          ctx.fill();
        });
        this._canvasRaf = requestAnimationFrame(tick);
      };
      if (!this._visHandlerBound) {
        this._visHandlerBound = true;
        document.addEventListener("visibilitychange", () => {
          if (!document.hidden && !this._canvasRaf && cv.offsetParent !== null) {
            this._canvasRaf = requestAnimationFrame(tick);
          }
        });
      }
      this._canvasRaf = requestAnimationFrame(tick);
    },

    async handleCustomPicked(payload) {
      const paths = (payload && payload.paths) || [];
      if (!paths.length) return;
      if (payload.mode === "attach_mod" && this._pendingPickCtx) {
        const tid = this._pendingPickCtx;
        const task = (this.state.tasks || []).find((x) => x.id === tid);
        const merged = Array.from(new Set([...((task && task.mod_paths) || []), ...paths]));
        await this.ipc("update_task", { id: tid, modPaths: merged });
        this._pendingPickCtx = null;
        this._pendingPickMode = null;
        this.toast("ok", `${merged.length} mod(s)`);
        return true;
      }
      if (payload.mode === "cat_cover_file" && this._pendingPickCtx) {
        const ctx = this._pendingPickCtx;
        const r = await this.ipc("replace_catalog_cover", { path: ctx.path, titleId: ctx.titleId, imagePath: paths[0] });
        this.toast(r.ok ? "ok" : "err", r.ok ? this.t("btn_saved") : r.error);
        this._pendingPickCtx = null;
        this._pendingPickMode = null;
        window.StormModals.closeModal();
        return true;
      }
      if (payload.mode === "emu_exe") {
        this._pendingPickMode = null;
        const r = await this.ipc("patch_emulator_exe", { path: paths[0] });
        this.toast(r.ok ? "ok" : "err", r.ok ? ((r.data && r.data.message) || this.t("btn_saved")) : (r.error || "Error"));
        return true;
      }
      if (payload.mode === "emu_bak") {
        this._pendingPickMode = null;
        const r = await this.ipc("restore_emulator_exe", { path: paths[0] });
        this.toast(r.ok ? "ok" : "err", r.ok ? ((r.data && r.data.message) || this.t("btn_saved")) : (r.error || "Error"));
        return true;
      }
      if (["output", "output_switch2", "output_3ds", "sdmc_archive", "rutracker_dl", "audit_folder", "multicart_out"].includes(payload.mode)) {
        this.rememberLastOutPath(payload.mode, paths[0]);
      }
      return false;
    },

    handleDesktopDrop(payload) {
      const paths = (payload && Array.isArray(payload.paths)) ? payload.paths.filter(Boolean) : [];
      if (!paths.length) return;
      const ov = document.getElementById("dragOverlay");
      if (ov) ov.classList.add("hidden");
      const dpr = window.devicePixelRatio || 1;
      const cx = Number(payload.x || 0) / dpr;
      const cy = Number(payload.y || 0) / dpr;
      const hit = (Number.isFinite(cx) && Number.isFinite(cy)) ? document.elementFromPoint(cx, cy) : null;
      const roleEl = hit && hit.closest ? hit.closest("[data-drop-role]") : null;
      const role = roleEl ? roleEl.dataset.dropRole : "";
      const first = String(paths[0] || "");
      if (role === "folder" && roleEl && ("value" in roleEl)) {
        let dir = first.replace(/[\\/]+$/, "");
        if (/\.[a-z0-9]{2,5}$/i.test(dir)) {
          const idx = Math.max(dir.lastIndexOf("\\"), dir.lastIndexOf("/"));
          if (idx > 0) dir = dir.slice(0, idx);
        }
        roleEl.value = dir;
        roleEl.dispatchEvent(new Event("input", { bubbles: true }));
        roleEl.dispatchEvent(new Event("change", { bubbles: true }));
        if (roleEl.id === "tpOutDir") {
          const saveBtn = document.getElementById("tpSave");
          if (saveBtn) saveBtn.click();
        }
        this.toast("ok", dir);
        return;
      }
      if (role === "filename" && roleEl && ("value" in roleEl)) {
        const base = first.split(/[\\/]/).pop() || first;
        const stem = base.replace(/\.[^.]+$/, "");
        roleEl.value = stem;
        roleEl.dispatchEvent(new Event("input", { bubbles: true }));
        roleEl.dispatchEvent(new Event("change", { bubbles: true }));
        if (roleEl.id === "tpOutFile") {
          const saveBtn = document.getElementById("tpSave");
          if (saveBtn) saveBtn.click();
        }
        this.toast("ok", stem);
        return;
      }
      if (role === "rt_local" && window.StormModals && window.StormModals.handleRuTrackerLocalDrop) {
        if (window.StormModals.handleRuTrackerLocalDrop(paths)) return;
      }
      const fmtEl = document.getElementById("selTargetFmt");
      const platEl = document.getElementById("selPlatform");
      this.ipc("add_paths_from_drop", {
        paths,
        operation: this.activeMode || "convert",
        format: fmtEl ? fmtEl.value : "",
        platform: platEl ? platEl.value : "",
      });
    },

    handleCopyProgress(pr) {
      if (!pr || typeof pr !== "object") return;
      const pct = Math.max(0, Math.min(100, Math.round(Number(pr.percent || 0))));
      const fIdx = Number(pr.fileIndex || 1);
      const fTot = Number(pr.fileTotal || 1);
      const copied = Number(pr.copied || 0);
      const total = Number(pr.total || 0);
      const label = `${fIdx}/${fTot} · ${pct}%${total > 0 ? ` (${fmtBytes(copied)} / ${fmtBytes(total)})` : ""}`;
      const isDone = pct >= 100 && fIdx >= fTot;

      const wrap = document.getElementById("sndCopyProgWrap");
      const fill = document.getElementById("sndCopyProgFill");
      const txt = document.getElementById("sndCopyProgText");
      if (wrap && fill && txt) {
        wrap.classList.remove("hidden");
        fill.style.width = `${pct}%`;
        fill.className = `prog-fill ${isDone ? "ok" : "info"}`;
        txt.textContent = label;
        if (isDone) {
          clearTimeout(this._copyProgHideTimer);
          this._copyProgHideTimer = setTimeout(() => {
            const w = document.getElementById("sndCopyProgWrap");
            if (w) w.classList.add("hidden");
          }, 2500);
        }
      }

      const stack = document.getElementById("toastStack");
      if (stack) {
        let el = document.getElementById("copyProgToast");
        if (!el) {
          el = document.createElement("div");
          el.id = "copyProgToast";
          el.className = "toast";
          el.innerHTML = `${ico("sender")}<div class="toast-progress-wrap"><span class="tabular" id="copyProgToastTxt"></span><div class="prog-track"><div class="prog-fill info" id="copyProgToastFill" style="width:0%"></div></div></div>`;
          stack.appendChild(el);
        }
        el.className = `toast ${isDone ? "ok" : ""}`;
        const tTxt = el.querySelector("#copyProgToastTxt");
        const tFill = el.querySelector("#copyProgToastFill");
        if (tTxt) tTxt.textContent = label;
        if (tFill) {
          tFill.style.width = `${pct}%`;
          tFill.className = `prog-fill ${isDone ? "ok" : "info"}`;
        }
        clearTimeout(this._copyToastTimer);
        if (isDone) {
          this._copyToastTimer = setTimeout(() => {
            const cur = document.getElementById("copyProgToast");
            if (cur) cur.remove();
          }, 2500);
        }
      }
    },

    connectSSE() {
      const es = new EventSource("/api/events");
      es.onmessage = (ev) => {
        try {
          const msg = JSON.parse(ev.data);
          const { event, payload } = msg;
          if (event === "state" && payload) {
            const ps = (this.state && this.state.settings) || {};
            const ns = payload.settings || {};
            const themeChanged = ps.AppTheme !== ns.AppTheme || ps.AccentColorTheme !== ns.AccentColorTheme || ps.AppFont !== ns.AppFont || ps.Language !== ns.Language || ps.UiScale !== ns.UiScale || ps.SidebarCollapsed !== ns.SidebarCollapsed || ps.SidebarWidth !== ns.SidebarWidth;
            this.state = payload;
            if (themeChanged) this.applyTheme();
            this.refreshStatus();
            if (this.activePage === "tasks") this.renderTasks();
            if (this.activePage === "catalog") this.renderCatalog();
            if (this.activePage === "history") this.renderHistory();
            if (payload.transfers) window.StormModals.updateTransfers(payload.transfers);
          } else if (event === "toast" && payload) {
            if (payload.kind === "__TRANSFERS__") {
              window.StormModals.updateTransfers(JSON.parse(payload.text || "[]"));
            } else if (payload.kind === "__CATALOG_PROGRESS__") {
              const pr = JSON.parse(payload.text || "{}");
              const bar = document.getElementById("catCheckBar");
              const fill = document.getElementById("catCheckFill");
              const txt = document.getElementById("catCheckText");
              const btnGo = document.getElementById("btnCheckCatUpdates");
              const btnStop = document.getElementById("btnStopCatUpdates");
              if (pr.done) {
                if (bar) bar.classList.add("hidden");
                if (btnGo) btnGo.classList.remove("hidden");
                if (btnStop) btnStop.classList.add("hidden");
                const found = Number(pr.found || 0);
                let titles = Array.isArray(pr.updatedTitles) ? pr.updatedTitles.filter(Boolean) : [];
                if (!titles.length && found > 0) {
                  titles = (this.state.catalog || [])
                    .filter((c) => this.hasCatalogUpdate(c))
                    .map((c) => (this.lang() === "ru" && c.title_ru) ? c.title_ru : (c.title_en || c.title_ru))
                    .filter(Boolean);
                }
                if (found > 0 && titles.length) {
                  const cap = titles.slice(0, 4);
                  const suffix = titles.length > 4 ? ", ..." : "";
                  this.toast("ok", `${this.t("cat_upd_found")}: ${found}: ${cap.join(", ")}${suffix}`);
                } else {
                  this.toast("ok", `${this.t("cat_upd_found")}: ${found}`);
                }
                this.renderCatalog();
              } else {
                if (bar) bar.classList.remove("hidden");
                if (btnGo) btnGo.classList.add("hidden");
                if (btnStop) btnStop.classList.remove("hidden");
                const pct = pr.total ? Math.round((pr.checked / pr.total) * 100) : 0;
                if (fill) fill.style.width = `${pct}%`;
                if (txt) txt.textContent = `${this.t("cat_checking")}: ${pr.checked} / ${pr.total} (${pr.found || 0})`;
              }
            } else if (payload.kind === "__PICKED__") {
              const pk = JSON.parse(payload.text || "{}");
              this.handleCustomPicked(pk).then((handled) => {
                if (!handled) window.StormModals.handlePicked(pk);
              });
            } else if (payload.kind === "__DESKTOP_DROP__") {
              this.handleDesktopDrop(JSON.parse(payload.text || "{}"));
            } else if (payload.kind === "__COPY_PROGRESS__") {
              this.handleCopyProgress(JSON.parse(payload.text || "{}"));
            } else if (payload.kind === "__SOUND__") {
              if (this.state.settings && this.state.settings.EnableSoundNotifications) window.StormUI.playChime();
            } else {
              const txt = payload.text === "already_running" ? this.t("already_running") : payload.text;
              this.toast(payload.kind, txt);
              this.logEvent(txt, payload.kind);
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
          } else if (event === "action" && payload && window.StormAndroid) {
            window.StormAndroid.onAction(JSON.stringify(payload));
          }
        } catch (_) {}
      };
    },

    bindEvents() {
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
        const tip = document.getElementById("stormTooltip");
        if (tip) tip.classList.add("hidden");
        if (this.isMobileViewport()) {
          this.mobileDrawerOpen = !this.mobileDrawerOpen;
          this.applyTheme();
        } else {
          const collapsed = document.body.classList.toggle("sidebar-collapsed");
          this.state.settings.SidebarCollapsed = collapsed;
          this.ipc("save_settings", this.state.settings);
        }
      };
      const sbResizer = document.getElementById("sidebarResizer");
      if (sbResizer) {
        const persistSidebarWidth = (w) => {
          const clamped = this.applySidebarWidth(w);
          try { localStorage.setItem("storm_sb_sidebar_width", String(clamped)); } catch (_) {}
          if (this.state && this.state.settings) {
            this.state.settings.SidebarWidth = clamped;
            this.persistSettingsSilent();
          }
          return clamped;
        };
        let dragState = null;
        const onPointerMove = (ev) => {
          if (!dragState || ev.pointerId !== dragState.pointerId) return;
          const dx = ev.clientX - dragState.startX;
          const delta = dragState.isRtl ? -dx : dx;
          dragState.curW = this.applySidebarWidth(dragState.startW + delta);
        };
        const finishDrag = (ev) => {
          if (!dragState || (ev && ev.pointerId !== undefined && ev.pointerId !== dragState.pointerId)) return;
          const finalW = dragState.curW;
          const pid = dragState.pointerId;
          dragState = null;
          window.removeEventListener("pointermove", onPointerMove);
          window.removeEventListener("pointerup", finishDrag);
          window.removeEventListener("pointercancel", finishDrag);
          sbResizer.removeEventListener("lostpointercapture", finishDrag);
          sbResizer.classList.remove("dragging");
          document.body.classList.remove("sidebar-resizing");
          try {
            if (sbResizer.hasPointerCapture && sbResizer.hasPointerCapture(pid)) {
              sbResizer.releasePointerCapture(pid);
            }
          } catch (_) {}
          persistSidebarWidth(finalW);
        };
        sbResizer.addEventListener("pointerdown", (e) => {
          if (dragState) return;
          if (e.pointerType === "mouse" && e.button !== 0) return;
          if (this.isMobileViewport() || document.body.classList.contains("sidebar-collapsed") || document.body.classList.contains("compact-mode")) return;
          const sb = document.getElementById("sidebar");
          const startW = sb ? sb.getBoundingClientRect().width : this.applySidebarWidth(this.state && this.state.settings && this.state.settings.SidebarWidth);
          const isRtl = document.documentElement.dir === "rtl";
          const curW = this.applySidebarWidth(startW);
          dragState = { pointerId: e.pointerId, startX: e.clientX, startW: curW, curW, isRtl };
          sbResizer.classList.add("dragging");
          document.body.classList.add("sidebar-resizing");
          try { sbResizer.setPointerCapture(e.pointerId); } catch (_) {}
          window.addEventListener("pointermove", onPointerMove);
          window.addEventListener("pointerup", finishDrag);
          window.addEventListener("pointercancel", finishDrag);
          sbResizer.addEventListener("lostpointercapture", finishDrag);
          e.preventDefault();
        });
        sbResizer.addEventListener("dblclick", (e) => {
          e.preventDefault();
          persistSidebarWidth(272);
        });
        sbResizer.addEventListener("keydown", (e) => {
          const isRtl = document.documentElement.dir === "rtl";
          const cur = Number(sbResizer.getAttribute("aria-valuenow")) || (this.state && this.state.settings && this.state.settings.SidebarWidth) || 272;
          if (e.key === "ArrowLeft" || e.key === "ArrowRight") {
            e.preventDefault();
            const step = (e.key === "ArrowRight" ? 1 : -1) * (isRtl ? -16 : 16);
            persistSidebarWidth(cur + step);
          } else if (e.key === "Home") {
            e.preventDefault();
            persistSidebarWidth(272);
          }
        });
      }
      const scrim = document.getElementById("sidebarScrim");
      if (scrim) {
        scrim.onclick = () => {
          this.mobileDrawerOpen = false;
          this.applyTheme();
        };
      }
      let _rszT = 0; window.addEventListener("resize", () => { clearTimeout(_rszT); _rszT = setTimeout(() => this.applyTheme(), 150); }, { passive: true });
      window.__stormOnBack = () => {
        if (document.getElementById("stormSelectPortal")) { window.StormUI.closeSelectMenu(); return "handled"; }
        const scm = document.getElementById("stormCtxMenu");
        if (scm && !scm.classList.contains("hidden")) { this.closeStormCtxMenu(); return "handled"; }
        const cm = document.getElementById("ctxMenu");
        if (cm && !cm.classList.contains("hidden")) { window.StormUI.closeCtxMenu(); return "handled"; }
        for (const id of ["exitConfirmModal", "updateModal", "settingsModal", "modalBackdrop"]) {
          const el = document.getElementById(id);
          if (el && !el.classList.contains("hidden")) { el.classList.add("hidden"); return "handled"; }
        }
        if (this.isMobileViewport() && this.mobileDrawerOpen) {
          this.mobileDrawerOpen = false;
          this.applyTheme();
          return "handled";
        }
        return "root";
      };
      document.getElementById("btnQuickRuTracker").onclick = () => window.StormModals.openRuTracker();
      document.getElementById("btnQuickSender").onclick = () => window.StormModals.openSender();
      document.getElementById("btnQuickAuditor").onclick = () => window.StormModals.openAuditor();
      document.getElementById("btnQuickSettings").onclick = () => this.openSettingsModal();
      document.getElementById("btnUpdatePill").onclick = () => this.openUpdateModal(this.state.lastUpdate);

      document.querySelectorAll(".nav-pill[data-page]").forEach((b) => {
        b.onclick = () => {
          this.switchPage(b.dataset.page, b.dataset.mode);
          if (this.isMobileViewport()) {
            this.mobileDrawerOpen = false;
            this.applyTheme();
          }
        };
      });
      document.getElementById("navOpenSettings").onclick = () => {
        if (this.isMobileViewport()) {
          this.mobileDrawerOpen = false;
          this.applyTheme();
        }
        this.openSettingsModal();
      };

      document.getElementById("btnAddFiles").onclick = () => {
        const plat = (document.getElementById("selPlatform") || {}).value || "";
        const fmt = (document.getElementById("selTargetFmt") || {}).value || "";
        this.ipc("pick_files", { mode: this.activeMode, platform: plat, targetFormat: fmt });
      };
      document.getElementById("btnAddFolder").onclick = () => this.ipc("pick_folder", { target: "add_dir_task" });
      document.getElementById("selPlatform").onchange = (e) => {
        if (this.state && this.state.settings) {
          this.state.settings.SelectedPlatformIndex = e.target.selectedIndex;
          this.persistSettingsSilent();
        }
        this.populateFormatSelect();
      };
      document.getElementById("selTargetFmt").onchange = (e) => {
        if (this.state && this.state.settings) {
          const plat = document.getElementById("selPlatform").value;
          if (plat === "3ds") this.state.settings.SelectedFormatIndex3ds = e.target.selectedIndex;
          else this.state.settings.SelectedFormatIndex = e.target.selectedIndex;
          this.persistSettingsSilent();
        }
      };
      document.getElementById("btnStartAll").onclick = () => this.ipc("start_all_tasks");
      document.getElementById("btnPauseAll").onclick = () => this.ipc("pause_all_tasks");
      document.getElementById("btnCancelAll").onclick = () => this.ipc("cancel_all_tasks");
      document.getElementById("btnClearTasks").onclick = async () => {
        if (await window.StormUI.confirm(this.t("btn_clear"), this.t("empty_tasks"), this.t("btn_clear"), true)) {
          this.ipc("clear_tasks");
        }
      };
      document.getElementById("btnToTray").onclick = () => this.ipc("window_cmd", { action: "to_tray" });
      const _f3g = document.getElementById("btn3dsFormatGuide"); if (_f3g) _f3g.onclick = () => window.StormModals.open3dsFormatGuide();
      document.getElementById("btnTogglePane").onclick = () => {
        const _bp = document.getElementById("taskBottomPane"); _bp.classList.toggle("hidden"); if (this.state.settings) { this.state.settings.TaskPanelVisible = !_bp.classList.contains("hidden"); this.ipc("save_settings", this.state.settings); }
      };
      document.getElementById("btnColumns").onclick = (e) => {
        const rect = e.currentTarget.getBoundingClientRect();
        const vis = (this.state.settings.ColumnVisibility) || {};
        const defaultOff = new Set(["comp", "files", "diff", "romfs", "exefs", "saves"]);
        const isVis = (k) => vis[k] !== undefined ? vis[k] !== false : !defaultOff.has(k);
        this.openStormCtxMenu(rect.left, rect.bottom + 6, TASK_COLS.map(([k, lbl]) => ({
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

      document.querySelectorAll(".bp-tab").forEach((b) => {
        b.onclick = () => {
          this.activeBpTab = b.dataset.bptab;
          document.querySelectorAll(".bp-tab").forEach((x) => x.classList.toggle("active", x === b));
          document.getElementById("bpParamsWrap").classList.toggle("hidden", this.activeBpTab !== "params");
          document.getElementById("bpEventsWrap").classList.toggle("hidden", this.activeBpTab !== "events");
          document.getElementById("btnCopyLog").classList.toggle("hidden", this.activeBpTab !== "events");
          document.getElementById("btnClearEventLog").classList.toggle("hidden", this.activeBpTab !== "events");
        };
      });
      document.getElementById("btnCopyLog").onclick = () => {
        this.ipc("copy_text", { text: this.eventLogs.map((e) => `[${e.ts}] ${e.msg}`).join("\n") });
        this.toast("ok", this.t("btn_copied"));
      };
      document.getElementById("btnClearEventLog").onclick = () => {
        this.eventLogs = [];
        this.renderEventLog();
      };
      const bpRes = document.getElementById("bpResize");
      bpRes.addEventListener("pointerdown", (e) => {
        e.preventDefault();
        const startY = e.clientY;
        const pane = document.getElementById("taskBottomPane");
        const startH = pane.getBoundingClientRect().height;
        try { bpRes.setPointerCapture(e.pointerId); } catch (_) {}
        const onMove = (ev) => { pane.style.height = Math.max(110, Math.min(480, startH + (startY - ev.clientY))) + "px"; };
        const onUp = () => {
          window.removeEventListener("pointermove", onMove);
          window.removeEventListener("pointerup", onUp);
          window.removeEventListener("pointercancel", onUp);
          const finalH = Math.round(pane.getBoundingClientRect().height);
          if (this.state && this.state.settings) {
            this.state.settings.LogPanelHeight = finalH;
            this.ipc("save_settings", this.state.settings);
          }
        };
        window.addEventListener("pointermove", onMove);
        window.addEventListener("pointerup", onUp);
        window.addEventListener("pointercancel", onUp);
      });

      // Library
      document.getElementById("btnLibSearch").onclick = () => this.queryLibrary(1);
      document.getElementById("btnLibReset").onclick = () => {
        this._libFilters = { systems: [], genres: [], devs: [], pubs: [], langs: [] };
        document.getElementById("libSystem").value = "";
        document.getElementById("libRegion").value = "";
        document.getElementById("libSort").value = "az";
        document.getElementById("libSearch").value = "";
        document.getElementById("libPageSize").value = "48";
        ["libSystem", "libRegion", "libSort", "libPageSize"].forEach((id) => {
          const el = document.getElementById(id);
          if (!el) return;
          el.dataset.ssEnhanced = "";
          const wrap = el.closest(".storm-select-wrap");
          if (wrap && wrap.parentNode) { wrap.parentNode.insertBefore(el, wrap); wrap.remove(); }
        });
        window.StormUI.syncSelects(document.getElementById("page-library"));
        this.queryLibrary(1);
      };
      document.getElementById("btnLibRefresh").onclick = async (e) => {
        const btn = e.currentTarget;
        btn.disabled = true;
        const r = await this.ipc("refresh_library_db", {});
        btn.disabled = false;
        if (r.ok && r.data) {
          ["libSystem", "libRegion"].forEach((id) => {
            const el = document.getElementById(id);
            if (!el) return;
            el.innerHTML = "";
            el.dataset.ssEnhanced = "";
            const wrap = el.closest(".storm-select-wrap");
            if (wrap && wrap.parentNode) { wrap.parentNode.insertBefore(el, wrap); wrap.remove(); }
          });
          this.toast("ok", `${this.t("lib_db_refreshed")}: ${r.data.systems || 19} / ${r.data.totalGames || 0} (RT: ${r.data.ruTrackerTopics || 0})`);
          await this.initAndQueryLibrary();
        } else {
          this.toast("err", r.error || "Error");
        }
      };
      document.getElementById("libSearch").addEventListener("keydown", (e) => { if (e.key === "Enter") this.queryLibrary(1); });
      document.getElementById("libSystem").onchange = () => this.queryLibrary(1);
      document.getElementById("libRegion").onchange = () => this.queryLibrary(1);
      document.getElementById("libSort").onchange = () => this.queryLibrary(1);
      document.getElementById("libPageSize").onchange = () => this.queryLibrary(1);
      document.getElementById("btnLibFirst").onclick = () => this.queryLibrary(1);
      document.getElementById("btnLibPrev").onclick = () => { if (this.libPage > 1) this.queryLibrary(this.libPage - 1); };
      document.getElementById("btnLibNext").onclick = () => { if (this.libPage < this.libTotalPages) this.queryLibrary(this.libPage + 1); };
      document.getElementById("btnLibLast").onclick = () => this.queryLibrary(this.libTotalPages);
      document.getElementById("libPageJump").addEventListener("keydown", (e) => {
        if (e.key === "Enter") this.queryLibrary(Number(e.target.value || 1));
      });

      // Catalog
      document.getElementById("btnScanFolders").onclick = () => {
        const dirs = (this.state.settings.CatalogFolders) || [];
        const recs = (this.state.settings.CatalogRecursiveFolders) || [];
        const b = window.StormUI.openModal(
          this.t("cat_folders"),
          `<div style="display:flex;flex-direction:column;gap:7px">
            ${dirs.map((d, i) => {
              const isRec = recs.some((r) => r.toLowerCase() === d.toLowerCase());
              return `<div class="field-row">
                <label class="check-row grow"><input class="storm-check" type="checkbox" data-recf="${this.esc(d)}" ${isRec ? "checked" : ""}/><span class="mono" style="font-size:11.6px;overflow:hidden;text-overflow:ellipsis">${this.esc(d)}</span></label>
                <span class="badge">${this.esc(this.t("cat_recursive"))}</span>
                <button class="storm-sq-btn storm-sq-xs danger" data-delf="${i}" type="button">${ico("trash")}</button>
              </div>`;
            }).join("") || `<div style="color:var(--muted)">-</div>`}
          </div>`,
          "",
          `<button class="btn-3d btn-primary" id="cfAdd" type="button">${ico("add_folder")}<span>${this.esc(this.t("btn_add_folder"))}</span></button>
           <button class="btn-3d btn-ghost" id="cfClose" type="button">${this.esc(this.t("btn_close"))}</button>`,
          "folder"
        );
        b.querySelectorAll("[data-recf]").forEach((cb) => {
          cb.onchange = () => this.ipc("toggle_catalog_recursive", { folder: cb.dataset.recf });
        });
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
        if (r && r.ok && r.data && typeof r.data.found === "number") {
          const found = Number(r.data.found || 0);
          const titles = Array.isArray(r.data.updatedTitles) ? r.data.updatedTitles.filter(Boolean) : [];
          if (found > 0 && titles.length) {
            const cap = titles.slice(0, 4);
            const suffix = titles.length > 4 ? ", ..." : "";
            this.toast("ok", `${this.t("cat_upd_found")}: ${found}: ${cap.join(", ")}${suffix}`);
          } else if (found === 0) {
            this.toast("ok", `${this.t("cat_upd_found")}: 0`);
          }
          const st = await this.ipc("get_state");
          if (st.ok && st.data) { this.state = st.data; this.refreshStatus(); }
          this.renderCatalog();
        }
      };
      document.getElementById("btnStopCatUpdates").onclick = () => this.ipc("cancel_catalog_updates");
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

      document.getElementById("histSearch").oninput = () => this.renderHistory();
      document.getElementById("histOpFilter").onchange = () => this.renderHistory();
      document.getElementById("histStFilter").onchange = () => this.renderHistory();
      document.getElementById("btnClearHistory").onclick = async () => {
        if (await window.StormUI.confirm(this.t("btn_clear"), this.t("nav_history"), this.t("btn_clear"), true)) {
          this.ipc("clear_history");
        }
      };

      document.getElementById("btnModalClose").onclick = window.StormModals.closeModal;
      document.getElementById("btnSettingsSave").onclick = () => this.saveSettingsAndClose();
      document.getElementById("btnSettingsClose").onclick = () => document.getElementById("settingsModal").classList.add("hidden");
      document.getElementById("btnConfirmExit").onclick = () => this.ipc("confirm_exit");
      document.getElementById("btnCancelExit").onclick = () => document.getElementById("exitConfirmModal").classList.add("hidden");

      ["modalBackdrop", "settingsModal", "updateModal", "exitConfirmModal"].forEach((id) => {
        const el = document.getElementById(id);
        let downOnBd = false;
        el.addEventListener("pointerdown", (e) => { downOnBd = (e.target === el); });
        el.addEventListener("click", (e) => {
          if (downOnBd && e.target === el) {
            if (id === "modalBackdrop" && window.StormModals && window.StormModals.closeModal) window.StormModals.closeModal();
            else el.classList.add("hidden");
          }
          downOnBd = false;
        });
      });

      const sc = document.getElementById("settingsCard");
      sc.querySelectorAll("[data-mres]").forEach((g) => {
        g.addEventListener("pointerdown", (e) => {
          e.preventDefault();
          const dir = g.dataset.mres;
          const sx = e.clientX, sy = e.clientY;
          const rect = sc.getBoundingClientRect();
          try { g.setPointerCapture(e.pointerId); } catch (_) {}
          const onMove = (ev) => {
            if (dir.includes("e")) sc.style.width = Math.max(620, Math.min(window.innerWidth - 32, rect.width + (ev.clientX - sx))) + "px";
            if (dir.includes("w")) sc.style.width = Math.max(620, Math.min(window.innerWidth - 32, rect.width - (ev.clientX - sx))) + "px";
            if (dir.includes("s")) sc.style.height = Math.max(460, Math.min(window.innerHeight - 32, rect.height + (ev.clientY - sy))) + "px";
            if (dir.includes("n")) sc.style.height = Math.max(460, Math.min(window.innerHeight - 32, rect.height - (ev.clientY - sy))) + "px";
          };
          const onUp = () => {
            window.removeEventListener("pointermove", onMove);
            window.removeEventListener("pointerup", onUp);
            window.removeEventListener("pointercancel", onUp);
          };
          window.addEventListener("pointermove", onMove);
          window.addEventListener("pointerup", onUp);
          window.addEventListener("pointercancel", onUp);
        });
      });

      document.addEventListener("pointerdown", (e) => {
        if (!e.target.closest("#ctxMenu")) window.StormUI.closeCtxMenu();
        if (!e.target.closest("#stormCtxMenu")) this.closeStormCtxMenu();
      });
      window.addEventListener("resize", () => this.closeStormCtxMenu(), { passive: true });
      // Global shortcuts: Ctrl+F, Ctrl+O, Delete, F5, Esc, ArrowLeft/Right
      document.addEventListener("keydown", (e) => {
        if (e.key === "Escape") {
          if (document.getElementById("stormSelectPortal")) { window.StormUI.closeSelectMenu(); return; }
          const scm = document.getElementById("stormCtxMenu");
          if (scm && !scm.classList.contains("hidden")) { this.closeStormCtxMenu(); return; }
          const cm = document.getElementById("ctxMenu");
          if (cm && !cm.classList.contains("hidden")) { window.StormUI.closeCtxMenu(); return; }
          for (const id of ["exitConfirmModal", "updateModal", "settingsModal", "modalBackdrop"]) {
            const el = document.getElementById(id);
            if (el && !el.classList.contains("hidden")) {
              if (id === "modalBackdrop" && window.StormModals && window.StormModals.closeModal) window.StormModals.closeModal();
              else el.classList.add("hidden");
              return;
            }
          }
        } else if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "f") {
          const map = { tasks: "taskSearch", library: "libSearch", catalog: "catSearch", history: "histSearch" };
          const inp = document.getElementById(map[this.activePage] || "taskSearch");
          if (inp) { e.preventDefault(); inp.focus(); inp.select(); }
        } else if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "o") {
          e.preventDefault();
          this.ipc("pick_files", { mode: this.activeMode });
        } else if (e.key === "Delete" && this.activePage === "tasks" && this.selectedTaskId && !/INPUT|TEXTAREA/.test((document.activeElement || {}).tagName || "")) {
          this.ipc("remove_task", { id: this.selectedTaskId });
        } else if (e.key === "F5") {
          e.preventDefault();
          if (this.activePage === "catalog") this.ipc("scan_catalog");
          else if (this.activePage === "library") this.queryLibrary(this.libPage);
          else this.ipc("get_state").then((r) => { if (r.ok && r.data) { this.state = r.data; this.refreshStatus(); this.renderTasks(); } });
        } else if (this.activePage === "guide" && window.STORM_GUIDE) {
          if (e.key === "ArrowLeft") window.STORM_GUIDE.step(-1, this);
          if (e.key === "ArrowRight") window.STORM_GUIDE.step(1, this);
        }
      });

      let dragDepth = 0;
      window.addEventListener("dragenter", (e) => { e.preventDefault(); dragDepth++; document.getElementById("dragOverlay").classList.remove("hidden"); });
      window.addEventListener("dragover", (e) => e.preventDefault());
      window.addEventListener("dragleave", () => { dragDepth = Math.max(0, dragDepth - 1); if (!dragDepth) document.getElementById("dragOverlay").classList.add("hidden"); });
      window.addEventListener("drop", (e) => { e.preventDefault(); dragDepth = 0; document.getElementById("dragOverlay").classList.add("hidden"); });
    },

    async init() {
      const qs = new URLSearchParams(window.location.search);
      if (qs.get("token")) this.token = qs.get("token");
      document.documentElement.classList.toggle("is-android", !!window.StormAndroid || /Android/i.test(navigator.userAgent));
      if (window.StormIcons) window.StormIcons.hydrate(document);
      this.initTooltips();
      this.bindEvents();

      const res = await this.ipc("get_state");
      if (res.ok && res.data) {
        this.state = res.data;
      }
      if (qs.has("token") && window.history && window.history.replaceState) {
        qs.delete("token");
        const cleanSearch = qs.toString();
        const cleanUrl = window.location.pathname + (cleanSearch ? "?" + cleanSearch : "") + window.location.hash;
        window.history.replaceState(null, "", cleanUrl);
      }
      this.applyTheme();
      this.restoreUiState();
      this.populateFormatSelect();
      this.refreshStatus();
      this.renderTasks();
      this.renderEventLog();
      this.connectSSE();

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

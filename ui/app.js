/* STORM SWITCH BOX 11.0.0 - STORM PRISM (5.0.0) Unified Frontend Controller (13 Themes, 13 Accents, 11 Offline Fonts, 5 Structures, 5 STORM MONOLITH Icon Packs, 4 Views, 16 Langs + Auto) */
(function () {
  "use strict";

  // Safe Legacy Android WebView runtime polyfills (P0-015)
  if (typeof Element !== "undefined" && !Element.prototype.closest) {
    Element.prototype.closest = function (s) {
      let el = this;
      do {
        if (el.matches && el.matches(s)) return el;
        el = el.parentElement || el.parentNode;
      } while (el !== null && el.nodeType === 1);
      return null;
    };
  }
  if (!Array.prototype.includes) {
    Array.prototype.includes = function (v, from) { return this.indexOf(v, from) !== -1; };
  }
  if (!String.prototype.includes) {
    String.prototype.includes = function (v, from) { return this.indexOf(v, from) !== -1; };
  }
  if (typeof window !== "undefined" && (!window.CSS || typeof window.CSS.escape !== "function")) {
    window.CSS = window.CSS || {};
    window.CSS.escape = function (v) { return String(v).replace(/([^\w-])/g, "\\$1"); };
  }
  function parseQueryParam(name) {
    try {
      if (typeof URLSearchParams === "function") {
        return new URLSearchParams(window.location.search || "").get(name);
      }
    } catch (err) { console.debug("URLSearchParams unavailable", err); }
    const m = new RegExp("(?:[?&])" + name + "=([^&]*)").exec(window.location.search || "");
    return m ? decodeURIComponent(m[1].replace(/\+/g, " ")) : null;
  }
  function stripQueryParam(name) {
    try {
      if (!window.history || !window.history.replaceState) return;
      const raw = (window.location.search || "").replace(/^\?/, "");
      if (!raw) return;
      const kept = raw.split("&").filter((p) => p && p.split("=")[0] !== name);
      const cleanUrl = window.location.pathname + (kept.length ? "?" + kept.join("&") : "") + window.location.hash;
      window.history.replaceState(null, "", cleanUrl);
    } catch (err) { console.debug("stripQueryParam unavailable", err); }
  }
  if (!String.prototype.padEnd) {
    String.prototype.padEnd = function (len, fill) {
      let s = String(this);
      const f = String(fill === undefined ? " " : fill);
      if (!f) return s;
      while (s.length < len) s += f;
      return s.slice(0, Math.max(len, this.length));
    };
  }
  if (!Object.entries) {
    Object.entries = function (obj) {
      const out = [];
      for (const k in obj) {
        if (Object.prototype.hasOwnProperty.call(obj, k)) out.push([k, obj[k]]);
      }
      return out;
    };
  }

  // Immediate ?lowRam=1 detection before first paint (P1-008)
  try {
    if (/(?:[?&])lowRam=1(?:&|$)/i.test(window.location.search || "") && document.body) {
      document.body.classList.add("low-ram");
    }
  } catch (err) { console.debug("lowRam flag parse failed", err); }

  const debounce = (fn, ms) => {
    let timer = null;
    return function (...args) {
      if (timer) clearTimeout(timer);
      timer = setTimeout(() => { timer = null; fn.apply(this, args); }, ms);
    };
  };

  const APP_VERSION = "11.0.0";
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

  // Canonical 13 ALL-CAPS STORM PRISM (5.0.0) Themes (STORM MIDNIGHT default per DEF-038!)
  const THEMES = [
    ["day", "STORM DAY", "#f8fafd", "t01"],
    ["night", "STORM NIGHT", "#06070a", "t02"],
    ["midnight", "STORM MIDNIGHT", "#0a091c", "t03"],
    ["dream", "STORM DREAM", "#e4d2fc", "t04"],
    ["elements", "STORM ELEMENTS", "#efede4", "t05"],
    ["gothic", "STORM GOTHIC", "#100b14", "t06"],
    ["energy", "STORM ENERGY", "#09121e", "t07"],
    ["blade", "STORM BLADE", "#0f1216", "t08"],
    ["electro", "STORM ELECTRO", "#061522", "t09"],
    ["fantasy", "STORM FANTASY", "#130e24", "t10"],
    ["cyberpunk_2077", "STORM CYBERPUNK 2077", "#08070c", "t11"],
    ["warhammer_40k", "STORM WARHAMMER 40K", "#0b0908", "t12"],
    ["city", "STORM CITY", "#b9c3d1", "t13"],
  ];

  const THEME_ALIASES = {
    dark: "night",
    cyberpunk: "cyberpunk_2077",
    "cyberpunk-2077": "cyberpunk_2077",
    warhammer: "warhammer_40k",
    "warhammer-40k": "warhammer_40k",
    elemental: "elements",
    storm: "energy",
    t01: "day",
    t02: "night",
    t03: "midnight",
    t04: "dream",
    t05: "elements",
    t06: "gothic",
    t07: "energy",
    t08: "blade",
    t09: "electro",
    t10: "fantasy",
    t11: "cyberpunk_2077",
    t12: "warhammer_40k",
    t13: "city",
  };
  const LIGHT_THEMES = new Set(["day", "dream", "elements", "city"]);

  function resolveThemeKey(raw) {
    const k = String(raw || "midnight").toLowerCase();
    const mapped = THEME_ALIASES[k] || k;
    return THEMES.some((t) => t[0] === mapped) ? mapped : "midnight";
  }

  // Canonical 13 STORM PRISM Accents (Harmonized WCAG AA >= 4.5:1 Jewel Gradients, #ffffff fg)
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

  // 11 Canonical Offline Fonts (design_system_manifest.json 3.0.0)
  const FONT_ALIASES = {
    segoe: "jakarta",
    roboto: "geist",
    geologica: "montserrat",
    comfortaa: "rubik",
    rajdhani: "orbitron",
    system: "inter",
  };
  const LANG_FALLBACK_STACK = '"Segoe UI", "Noto Sans CJK SC", "Noto Sans CJK JP", "Noto Sans Devanagari", "Noto Sans Arabic", "Noto Nastaliq Urdu", "Noto Sans Bengali", system-ui, sans-serif';
  const FONTS = [
    ["century", "Century Gothic", `"Century Gothic", "Outfit", "Inter", ${LANG_FALLBACK_STACK}`],
    ["inter", "Inter Variable", `"Inter", ${LANG_FALLBACK_STACK}`],
    ["jakarta", "Plus Jakarta Sans", `"Plus Jakarta Sans", "Inter", ${LANG_FALLBACK_STACK}`],
    ["geist", "Geist Sans", `"Geist", "Inter", ${LANG_FALLBACK_STACK}`],
    ["manrope", "Manrope", `"Manrope", ${LANG_FALLBACK_STACK}`],
    ["outfit", "Outfit", `"Outfit", "Inter", ${LANG_FALLBACK_STACK}`],
    ["montserrat", "Montserrat", `"Montserrat", "Inter", ${LANG_FALLBACK_STACK}`],
    ["rubik", "Rubik", `"Rubik", "Inter", ${LANG_FALLBACK_STACK}`],
    ["orbitron", "Orbitron", `"Rajdhani", "Inter", ${LANG_FALLBACK_STACK}`],
    ["jetbrains", "JetBrains Mono", '"JetBrains Mono", "Consolas", "Courier New", monospace'],
    ["firacode", "Fira Code", '"JetBrains Mono", "Cascadia Code", "Consolas", monospace'],
  ];

  const NAV_STRUCTURES = [
    ["s1", "nav_s1", "1. Sidebar"],
    ["s2", "nav_s2", "2. Header"],
    ["s3", "nav_s3", "3. Bottom Dock"],
    ["s4", "nav_s4", "4. Dual Rail"],
    ["s5", "nav_s5", "5. Floating Island"],
  ];

  const ICON_PACKS = [
    ["sculpted_toy_hd", "ipack_sculpted_toy_hd", "1. Точеная 3D-Миниатюра HD"],
    ["ultra_gloss_3d", "ipack_ultra_gloss_3d", "2. Ультра-четкий Нео-3D Глянец"],
    ["jewel_enamel_chrome", "ipack_jewel_enamel_chrome", "3. Ювелирная Эмаль и Хром"],
    ["hyper_vector_25d", "ipack_hyper_vector_25d", "4. Кристальный Гипер-Вектор 2.5D"],
    ["studio_cel_vivid", "ipack_studio_cel_vivid", "5. Нео-Поп Цел-Шейдинг 3D"],
    ["anodized_neon_precision", "ipack_anodized_neon_precision", "6. Анодированный Титан и Неон"],
    ["crisp_optical_glass", "ipack_crisp_optical_glass", "7. Оптический Кристалл"],
    ["vivid_porcelain_3d", "ipack_vivid_porcelain_3d", "8. Глазурованная 3D-Керамика HD"],
    ["premium_ink_vivid", "ipack_premium_ink_vivid", "9. Премиум Иллюстрация (Ink & Vivid)"],
    ["luxe_electro_3d", "ipack_luxe_electro_3d", "10. Кибер-Золото и Электро"],
  ];

  const LAYOUT_VIEWS = [
    ["flagship", "lview_flagship", "Flagship Prism"],
    ["compact", "lview_compact", "Compact Pro"],
    ["minimal", "lview_minimal", "Hyperminimal"],
    ["cybergrid", "lview_cybergrid", "Cybergrid"],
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

  // Consolidated 4 Canonical STORM Settings Tabs (P1-019)
  const SETTINGS_TABS = ["appearance", "engines", "net", "about"];
  const ENGINE_SUBTABS = ["general", "switch", "switch2", "3ds"];

  // Canonical 19 Nintendo systems are served from Rust (`state.systems` / `d.allSystems`, P2-008)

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
    enginesSubTab: "general",
    updMirror: "github",
    telemetry: null,
    _pendingPickMode: null,
    _pendingPickCtx: null,
    _cmdkSel: 0,
    _cmdkItems: [],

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

    async ipc(cmd, args, timeoutMs) {
      const longCmd = /patch_control_inplace|rename_catalog_item|scan_catalog|sync_titledb|rutracker_download|rutracker_inspect|decrypt_3ds|audit_library|start_all|convert|unpack|pack|enrich_catalog_media/i.test(String(cmd || ""));
      const limit = Number(timeoutMs || (longCmd ? 600000 : 45000));
      const ac = (typeof AbortController === "function" && limit > 0) ? new AbortController() : null;
      const timer = ac ? setTimeout(() => ac.abort(), limit) : null;
      try {
        const hdr = { "content-type": "application/json" };
        if (this.token) hdr["x-storm-token"] = this.token;
        const r = await fetch("/api/ipc", {
          method: "POST",
          headers: hdr,
          body: JSON.stringify({ cmd, args: args || {} }),
          signal: ac ? ac.signal : undefined,
        });
        return await r.json();
      } catch (e) {
        if (e && e.name === "AbortError") {
          return { ok: false, error: `Request timeout (${Math.round(limit / 1000)}s): ${cmd}` };
        }
        return { ok: false, error: String(e) };
      } finally {
        if (timer) clearTimeout(timer);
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
      const theme = resolveThemeKey(s.AppTheme || "midnight");
      const accentKey = s.AccentColorTheme || "violet";
      const rawFontKey = s.AppFont || "century";
      const fontKey = FONT_ALIASES[rawFontKey] || rawFontKey;
      const lang = this.lang();
      const scale = s.UiScale || "auto";
      const navStruct = NAV_STRUCTURES.some((n) => n[0] === s.NavStructure) ? s.NavStructure : "s1";
      const iconPack = ICON_PACKS.some((p) => p[0] === s.IconPack) ? s.IconPack : "sculpted_toy_hd";
      if (window.StormIcons && typeof window.StormIcons.setPack === "function") {
        window.StormIcons.setPack(iconPack);
      }
      const _packChanged = this._lastHydratedPack !== iconPack;
      const layoutView = LAYOUT_VIEWS.some((v) => v[0] === s.LayoutView) ? s.LayoutView : "flagship";
      const wasLowRam = document.body.classList.contains("low-ram");

      const _sc = document.getElementById("settingsCard");
      if (_sc) _sc.setAttribute("data-design-system", "STORM PRISM");
      document.body.className = `theme-${theme} font-${fontKey}`;
      document.body.setAttribute("data-struct", navStruct);
      document.body.setAttribute("data-icon-pack", iconPack);
      document.body.setAttribute("data-layout-view", layoutView);
      if (wasLowRam) document.body.classList.add("low-ram");
      if (s.IconOnlyNav) document.body.classList.add("icon-only-nav");
      if (s.ReducedMotion) document.body.classList.add("reduced-motion");
      const glassOn = s.FrostedGlass !== false && !s.ReducedMotion && !wasLowRam;
      const blurPx = glassOn ? Math.max(0, Math.min(28, Number(s.GlassBlur ?? 18))) : 0;
      document.body.classList.toggle("st-no-glass", !glassOn);
      document.body.classList.toggle("st-no-dots", s.OpticalDotGrid === false);
      const themeEntry = THEMES.find((t) => t[0] === theme) || THEMES[2];
      const themeCode = themeEntry[3] || "t03";
      document.documentElement.setAttribute("data-theme", themeCode);
      document.body.setAttribute("data-theme", themeCode);
      const shellEl = document.getElementById("appShell");
      if (shellEl) {
        shellEl.setAttribute("data-theme", themeCode);
        shellEl.style.setProperty("--st-glass-blur", `${blurPx}px`);
      }
      document.documentElement.style.setProperty("--st-glass-blur", `${blurPx}px`);

      const isMob = this.isMobileViewport();
      const collapsed = isMob ? !this.mobileDrawerOpen : !!s.SidebarCollapsed;
      if (collapsed) document.body.classList.add("sidebar-collapsed");
      const scrim = document.getElementById("sidebarScrim");
      if (scrim) scrim.classList.toggle("hidden", !isMob || collapsed);

      if (window.StormIcons && window.StormIcons.setPack) window.StormIcons.setPack(iconPack);
      if (_packChanged && window.StormIcons && typeof window.StormIcons.hydrate === "function") {
        this._lastHydratedPack = iconPack;
        window.StormIcons.hydrate(document);
      }

      const fontObj = FONTS.find((f) => f[0] === fontKey) || FONTS[0];
      document.documentElement.style.setProperty("--font-family", fontObj[2]);

      const acc = ACCENTS.find((a) => a[0] === accentKey) || ACCENTS[0];
      document.documentElement.style.setProperty("--accent", acc[1]);
      document.documentElement.style.setProperty("--accent-rgb", acc[2]);
      document.documentElement.style.setProperty("--t-accent", acc[1]);
      document.documentElement.style.setProperty("--t-accent-rgb", acc[2]);
      document.documentElement.style.setProperty("--accent-fg", "#ffffff");
      document.documentElement.style.setProperty("--s-btn-top", acc[5] || "#7c3aed");
      document.documentElement.style.setProperty("--s-btn-bot", acc[6] || "#6d28d9");

      const scaleMap = { auto: "1", "90": "0.9", "100": "1", "110": "1.1", "125": "1.25" };
      const scaleVal = scaleMap[scale] || "1";
      document.documentElement.style.setProperty("--ui-scale", scaleVal);
      document.documentElement.style.setProperty("--storm-ui-scale", scaleVal);

      document.documentElement.lang = lang;
      document.documentElement.dir = (lang === "ar" || lang === "ur") ? "rtl" : "ltr";

      const lsSidebarW = (() => {
        try { return Number(localStorage.getItem("storm_sb_sidebar_width") || 0); } catch (_) { return 0; }
      })();
      const sbWidth = (s.SidebarWidth && Number(s.SidebarWidth) > 0)
        ? s.SidebarWidth
        : (lsSidebarW > 0 ? lsSidebarW : 224);
      this.applySidebarWidth(sbWidth);

      // Sync meta color-scheme/theme-color (DEF-017) & Android system bars (RT-01: StormAndroid + AndroidBridge)
      try {
        const themeObj = THEMES.find((t) => t[0] === theme) || THEMES[2];
        const isLight = LIGHT_THEMES.has(theme);
        const csMeta = document.querySelector('meta[name="color-scheme"]');
        if (csMeta) csMeta.setAttribute("content", isLight ? "only light" : "only dark");
        const tcMeta = document.querySelector('meta[name="theme-color"]');
        if (tcMeta && themeObj[2]) tcMeta.setAttribute("content", themeObj[2]);
        const bridge = window.StormAndroid || window.AndroidBridge;
        if (bridge && typeof bridge.setSystemBarsTheme === "function") {
          bridge.setSystemBarsTheme(isLight, themeObj[2]);
        }
      } catch (err) { console.debug("systemBars theme sync skipped", err); }

      this.translateDOM();
      this.renderHorizNav(navStruct);
      this.promoteTooltips(document);
      this.syncWinMaxBtnRect();
    },

    renderHorizNav(navStruct) {
      const bar = document.getElementById("horizNavBar");
      if (!bar) return;
      if (navStruct === "s1" || window.innerWidth <= 640) {
        bar.classList.add("hidden");
        return;
      }
      bar.classList.remove("hidden");
      const ops = [
        ["update", "nav_update", "update"],
        ["unpack", "nav_unpack", "unpack"],
        ["pack", "nav_pack", "pack"],
        ["convert", "nav_convert", "convert"],
        ["multi", "nav_multi", "multi"],
        ["homebrew", "nav_homebrew", "homebrew"],
        ["verify", "nav_verify", "verify"],
      ];
      const work = [
        ["guide", "nav_guide", "guide"],
        ["library", "nav_library", "library"],
        ["catalog", "nav_catalog", "catalog"],
        ["history", "nav_history", "history"],
      ];
      const includeOps = navStruct !== "s4";
      let html = "";
      if (includeOps) {
        html += ops.map(([m, k, ic]) => `<button class="nav-pill ${this.activePage === "tasks" && this.activeMode === m ? "active" : ""}" type="button" data-hpage="tasks" data-hmode="${m}" data-tip="${this.esc(this.t(k))}"><span class="h-ico">${ico(ic)}</span><span class="nav-lbl">${this.esc(this.t(k))}</span></button>`).join("");
        html += '<span class="horiz-nav-sep"></span>';
      }
      html += work.map(([p, k, ic]) => `<button class="nav-pill ${this.activePage === p ? "active" : ""}" type="button" data-hpage="${p}" data-tip="${this.esc(this.t(k))}"><span class="h-ico">${ico(ic)}</span><span class="nav-lbl">${this.esc(this.t(k))}</span></button>`).join("");
      html += `<button class="nav-pill" type="button" id="hNavTools" data-tip="${this.esc(this.t("nav_tools") || "Tools Hub")}"><span class="h-ico">${ico("tools")}</span><span class="nav-lbl">${this.esc(this.t("nav_tools") || "Tools Hub")}</span></button>`;
      html += `<button class="nav-pill" type="button" id="hNavSettings" data-tip="${this.esc(this.t("nav_settings"))}"><span class="h-ico">${ico("settings")}</span><span class="nav-lbl">${this.esc(this.t("nav_settings"))}</span></button>`;
      bar.innerHTML = html;
      bar.querySelectorAll("[data-hpage]").forEach((b) => {
        b.onclick = () => this.switchPage(b.dataset.hpage, b.dataset.hmode || undefined);
      });
      const ht = bar.querySelector("#hNavTools");
      if (ht) ht.onclick = (ev) => this.openToolsHub(ev.currentTarget);
      const hs = bar.querySelector("#hNavSettings");
      if (hs) hs.onclick = () => this.openSettingsModal();
    },

    hasAnyOverlayOpen() {
      if (window.StormUI && window.StormUI.escStack && window.StormUI.escStack.hasAny()) return true;
      for (const id of ["modalBackdrop", "settingsModal", "updateModal", "exitConfirmModal", "cmdkBackdrop", "fsImgOverlay", "dragOverlay"]) {
        const el = document.getElementById(id);
        if (el && !el.classList.contains("hidden")) return true;
      }
      if (document.getElementById("stormSelectPortal")) return true;
      const cm = document.getElementById("stormCtxMenu");
      if (cm && !cm.classList.contains("hidden")) return true;
      return false;
    },

    syncWinMaxBtnRect() {
      if (document.documentElement.classList.contains("is-android") || document.documentElement.classList.contains("is-webui")) return;
      const btn = document.getElementById("btnWinMax");
      if (!btn) return;
      const hidden = this.hasAnyOverlayOpen() || getComputedStyle(btn).display === "none";
      // Auto-detect whether Blink getBoundingClientRect() already includes CSS zoom (matches STORM LIMITS 1-to-1, P0-008)
      const tb = document.getElementById("titlebar");
      const tbRect = tb ? tb.getBoundingClientRect() : null;
      const ratio = tbRect && tbRect.width > 0 ? (window.innerWidth / tbRect.width) : 1;
      const effZoom = Math.abs(ratio - 1) > 0.015 ? ratio : 1;
      const dpr = window.devicePixelRatio || 1;
      const k = effZoom * dpr;
      const r = btn.getBoundingClientRect();
      const w = Math.round(r.width * k);
      const h = Math.round(r.height * k);
      const payload = {
        x: Math.round(r.left * k),
        y: Math.round(r.top * k),
        w,
        h,
        width: w,
        height: h,
        dpr,
        visible: !hidden && r.width > 4 && r.height > 4,
      };
      this.ipc("set_max_btn_rect", payload);
    },

    openToolsHub(anchorEl) {
      const r = anchorEl && anchorEl.getBoundingClientRect ? anchorEl.getBoundingClientRect() : { left: 20, bottom: 48 };
      const isBottom = r.bottom > window.innerHeight - 120;
      const x = Math.max(8, Math.min(r.left, window.innerWidth - 460));
      const y = isBottom ? Math.max(12, r.top - 320) : r.bottom + 6;
      this.openStormCtxMenu(x, y, [
        { hdr: this.t("nav_tools") || "Tools Hub" },
        { icon: "rutracker", label: this.t("tool_rutracker"), tip: this.t("tool_rutracker"), onClick: () => window.StormModals.openRuTracker() },
        { icon: "inspector", label: this.t("tool_inspector"), tip: this.t("tool_inspector"), onClick: () => window.StormModals.openInspector() },
        { icon: "studio", label: this.t("tool_studio"), tip: this.t("tool_studio"), onClick: () => window.StormModals.openControlStudio() },
        { icon: "sender", label: this.t("tool_sender"), tip: this.t("tool_sender"), onClick: () => window.StormModals.openSender() },
        { icon: "auditor", label: this.t("tool_auditor"), tip: this.t("tool_auditor"), onClick: () => window.StormModals.openAuditor() },
        { icon: "multicart", label: this.t("tool_multicart"), tip: this.t("tool_multicart"), onClick: () => window.StormModals.openMultiCart() },
        { icon: "homebrew", label: this.t("tool_nro"), tip: this.t("tool_nro"), onClick: () => window.StormModals.openNroForwarder() },
        { sep: true },
        { icon: "3ds_guide", label: this.t("tip_3ds_guide"), tip: this.t("tip_3ds_guide"), onClick: () => window.StormModals.open3dsFormatGuide() },
        { icon: "errors", label: this.t("tool_errors"), tip: this.t("tool_errors"), onClick: () => window.StormModals.openErrorCodes() },
      ]);
    },

    closeCommandPalette() {
      const bd = document.getElementById("cmdkBackdrop");
      const card = document.getElementById("cmdkCard");
      if (card && window.StormUI && window.StormUI.focusTrap) window.StormUI.focusTrap.detach(card);
      if (bd) bd.classList.add("hidden");
      if (window.StormUI && window.StormUI.escStack) window.StormUI.escStack.pop("cmdk");
    },

    resetModalProportional(card) {
      if (!card) return;
      card.classList.remove("is-custom-sized");
      card.style.width = "";
      card.style.height = "";
      card.style.maxWidth = "";
      card.style.maxHeight = "";
    },

    openCommandPalette() {
      const bd = document.getElementById("cmdkBackdrop");
      const card = document.getElementById("cmdkCard");
      const inp = document.getElementById("cmdkInput");
      if (!bd || !inp) return;
      this.resetModalProportional(card);
      bd.classList.remove("hidden");
      inp.value = "";
      this._cmdkSel = 0;
      this.renderCommandPalette("");
      if (window.StormUI && window.StormUI.focusTrap && card) window.StormUI.focusTrap.attach(card);
      if (window.StormUI && window.StormUI.escStack) window.StormUI.escStack.push("cmdk", () => this.closeCommandPalette());
      setTimeout(() => { try { inp.focus(); } catch (err) { console.debug("palette focus failed", err); } }, 10);
    },

    renderCommandPalette(query) {
      const list = document.getElementById("cmdkList");
      if (!list) return;
      const q = String(query || "").trim().toLowerCase();
      const baseItems = [
        { icon: "update", label: this.t("nav_update"), cat: this.t("sec_operations"), run: () => this.switchPage("tasks", "update") },
        { icon: "unpack", label: this.t("nav_unpack"), cat: this.t("sec_operations"), run: () => this.switchPage("tasks", "unpack") },
        { icon: "pack", label: this.t("nav_pack"), cat: this.t("sec_operations"), run: () => this.switchPage("tasks", "pack") },
        { icon: "convert", label: this.t("nav_convert"), cat: this.t("sec_operations"), run: () => this.switchPage("tasks", "convert") },
        { icon: "multi", label: this.t("nav_multi"), cat: this.t("sec_operations"), run: () => this.switchPage("tasks", "multi") },
        { icon: "homebrew", label: this.t("nav_homebrew"), cat: this.t("sec_operations"), run: () => this.switchPage("tasks", "homebrew") },
        { icon: "verify", label: this.t("nav_verify"), cat: this.t("sec_operations"), run: () => this.switchPage("tasks", "verify") },
        { icon: "guide", label: this.t("nav_guide"), cat: this.t("sec_workspace"), run: () => this.switchPage("guide") },
        { icon: "library", label: this.t("nav_library"), cat: this.t("sec_workspace"), run: () => this.switchPage("library") },
        { icon: "catalog", label: this.t("nav_catalog"), cat: this.t("sec_workspace"), run: () => this.switchPage("catalog") },
        { icon: "history", label: this.t("nav_history"), cat: this.t("sec_workspace"), run: () => this.switchPage("history") },
        { icon: "rutracker", label: this.t("tool_rutracker"), cat: this.t("nav_tools") || "Tools", run: () => window.StormModals.openRuTracker() },
        { icon: "inspector", label: this.t("tool_inspector"), cat: this.t("nav_tools") || "Tools", run: () => window.StormModals.openInspector() },
        { icon: "studio", label: this.t("tool_studio"), cat: this.t("nav_tools") || "Tools", run: () => window.StormModals.openControlStudio() },
        { icon: "sender", label: this.t("tool_sender"), cat: this.t("nav_tools") || "Tools", run: () => window.StormModals.openSender() },
        { icon: "auditor", label: this.t("tool_auditor"), cat: this.t("nav_tools") || "Tools", run: () => window.StormModals.openAuditor() },
        { icon: "multicart", label: this.t("tool_multicart"), cat: this.t("nav_tools") || "Tools", run: () => window.StormModals.openMultiCart() },
        { icon: "homebrew", label: this.t("tool_nro"), cat: this.t("nav_tools") || "Tools", run: () => window.StormModals.openNroForwarder() },
        { icon: "3ds_guide", label: this.t("tip_3ds_guide"), cat: this.t("nav_tools") || "Tools", run: () => window.StormModals.open3dsFormatGuide() },
        { icon: "errors", label: this.t("tool_errors"), cat: this.t("nav_tools") || "Tools", run: () => window.StormModals.openErrorCodes() },
        { icon: "Palette", label: `${this.t("nav_settings")} - ${this.t("stab_appearance")}`, cat: this.t("nav_settings"), run: () => { this.settingsTab = "appearance"; this.openSettingsModal(); } },
        { icon: "Cpu", label: `${this.t("nav_settings")} - ${this.t("tab_engines") || "Engines"}`, cat: this.t("nav_settings"), run: () => { this.settingsTab = "engines"; this.openSettingsModal(); } },
        { icon: "DownloadCloud", label: `${this.t("nav_settings")} - ${this.t("tab_net_watch") || "Network"}`, cat: this.t("nav_settings"), run: () => { this.settingsTab = "net"; this.openSettingsModal(); } },
        { icon: "Info", label: `${this.t("nav_settings")} - ${this.t("stab_about")}`, cat: this.t("nav_settings"), run: () => { this.settingsTab = "about"; this.openSettingsModal(); } },
      ];
      const catGames = (this.state.catalog || []).slice(0, 60).map((c) => {
        const title = (this.lang() === "ru" && c.title_ru) ? c.title_ru : (c.title_en || c.title_ru || c.title_id);
        return { icon: "catalog", label: `${title} (${c.title_id || ""})`, cat: this.t("nav_catalog"), run: () => { this.switchPage("catalog"); this.openCatalogDetails(c); } };
      });
      const all = baseItems.concat(catGames);
      const filtered = q ? all.filter((it) => (it.label + " " + it.cat).toLowerCase().includes(q)) : all.slice(0, 18);
      this._cmdkItems = filtered;
      this._cmdkSel = Math.max(0, Math.min(this._cmdkSel, Math.max(0, filtered.length - 1)));
      if (!filtered.length) {
        list.innerHTML = `<div style="padding:18px;text-align:center;color:var(--text)">${this.esc(this.t("cmdk_empty") || "No matching commands")}</div>`;
        return;
      }
      list.innerHTML = filtered.map((it, idx) => `<button type="button" class="cmdk-item ${idx === this._cmdkSel ? "active" : ""}" data-cmdk-idx="${idx}" role="option" aria-selected="${idx === this._cmdkSel ? "true" : "false"}">${ico(it.icon)}<span>${this.esc(it.label)}</span><span class="cmdk-cat">${this.esc(it.cat)}</span></button>`).join("");
      list.querySelectorAll("[data-cmdk-idx]").forEach((btn) => {
        btn.onclick = () => {
          const item = this._cmdkItems[Number(btn.dataset.cmdkIdx)];
          this.closeCommandPalette();
          if (item && item.run) item.run();
        };
      });
    },

    applySidebarWidth(widthPx) {
      const raw = Number(widthPx);
      const w = (Number.isFinite(raw) && raw > 0)
        ? Math.max(224, Math.min(420, Math.round(raw)))
        : 224;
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
      if (window.StormUI && window.StormUI.closeCtxMenu) window.StormUI.closeCtxMenu();
    },

    openStormCtxMenu(x, y, items) {
      if (window.StormUI && window.StormUI.openCtxMenu) window.StormUI.openCtxMenu(x, y, items);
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
        } catch (err) { console.debug("navigator.clipboard image copy failed", err); }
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
      document.querySelectorAll("[data-i18n-aria-label]").forEach((el) => {
        const key = el.getAttribute("data-i18n-aria-label");
        const val = this.t(key);
        if (val && val !== key) el.setAttribute("aria-label", val);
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
      const isAndroid = document.documentElement.classList.contains("is-android");
      const emptyTxt = document.getElementById("tasksEmptyText");
      if (emptyTxt && isAndroid) {
        const alt = this.t("empty_tasks_android");
        emptyTxt.textContent = (alt && alt !== "empty_tasks_android") ? alt : "Tap Add files to select NSP, NSZ, XCI, XCZ, NUP, 3DS, CIA or NRO files";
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
        const el = e.target && e.target.closest ? e.target.closest("[data-tip],[title]") : null;
        if (!el) { hide(); return; }
        activeEl = el;
        show(el, e.clientX, e.clientY);
      });
      let _tipRaf = 0;
      let _tipLastX = 0;
      let _tipLastY = 0;
      document.addEventListener("mousemove", (e) => {
        if (!activeEl) return;
        _tipLastX = e.clientX;
        _tipLastY = e.clientY;
        if (_tipRaf) return;
        _tipRaf = window.requestAnimationFrame(() => {
          _tipRaf = 0;
          if (activeEl) show(activeEl, _tipLastX, _tipLastY);
        });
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
      const sbDot = document.getElementById("sbDot");
      if (sbDot) sbDot.className = "pulse-dot" + (busy ? " busy" : "");
      const sbSt = document.getElementById("sbStateText");
      if (sbSt) sbSt.textContent = busy ? this.t("live_busy") : this.t("live_ready");

      const v = String(this.state.version || APP_VERSION).replace(/^[vV]/, "");
      const sv = document.getElementById("sbVer"); if (sv) sv.textContent = v;
      const tv = document.getElementById("tbVer"); if (tv) tv.textContent = v;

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

      const isAndroid = document.documentElement.classList.contains("is-android");
      const emptyTxt = document.getElementById("tasksEmptyText");
      if (emptyTxt && isAndroid) {
        const alt = this.t("empty_tasks_android");
        emptyTxt.textContent = (alt && alt !== "empty_tasks_android") ? alt : "Tap Add files to select NSP, NSZ, XCI, XCZ, NUP, 3DS, CIA or NRO files";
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
      if (this._sbMeter && typeof this._sbMeter.setLevel === "function") {
        let lvl = 0.08;
        const activeTasks = tasks.filter((t) => String(t.status || "").toLowerCase() === "running" || (Number(t.progress) > 0 && Number(t.progress) < 100));
        if (activeTasks.length) {
          const avg = activeTasks.reduce((a, t) => a + Math.max(0, Math.min(100, Number(t.progress) || 0)), 0) / activeTasks.length;
          lvl = Math.max(0.25, Math.min(1, avg / 100));
        } else {
          const trs = this.state.transfers || [];
          const dlBps = trs.reduce((a, x) => a + (Number(x.downBps || x.down_bps) || 0) + (Number(x.upBps || x.up_bps) || 0), 0);
          if (dlBps > 0) lvl = Math.max(0.22, Math.min(1, Math.log10(1 + dlBps / 1024) / 5.2));
          else if (trs.some((x) => x.seeding)) lvl = 0.25;
        }
        this._sbMeter.setLevel(lvl);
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
      document.querySelectorAll("#horizNavBar [data-hpage]").forEach((b) => {
        const match = b.dataset.hpage === page && (page !== "tasks" || b.dataset.hmode === this.activeMode);
        b.classList.toggle("active", match);
      });
      document.querySelectorAll("#mobBottomNav [data-mob-nav]").forEach((b) => {
        b.classList.toggle("active", b.dataset.mobNav === page);
      });
      if (page === "tasks") this.renderTasks();
      if (page === "guide" && window.STORM_GUIDE) window.STORM_GUIDE.render(document.getElementById("guideRoot"), this);
      if (page === "library") this.initAndQueryLibrary();
      if (page === "catalog") {
        this.renderCatalog();
        const folders = (this.state && this.state.settings && this.state.settings.CatalogFolders) || [];
        const hasCat = (this.state && Array.isArray(this.state.catalog) && this.state.catalog.length > 0);
        if (!hasCat && folders.length > 0 && !(this.state && this.state.catalogScanning) && !this._catAutoScanRequested) {
          this._catAutoScanRequested = true;
          this.ipc("scan_catalog");
        }
      }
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
          try { rz.setPointerCapture(e.pointerId); } catch (err) { console.debug("col resizer capture failed", err); }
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
        const dl = (k) => this.esc(this.t(k));
        const cells = {
          icon: `<td class="task-icon-cell" data-label="${dl("col_icon")}">${t.icon_base64 ? `<img class="task-thumb" src="${this.esc(t.icon_base64)}" alt=""/>` : `<span class="task-thumb">${ico("chip")}</span>`}</td>`,
          task: `<td class="task-name-cell col-name" data-col="task" data-label="${dl("col_task")}"><div class="task-name-title">${this.esc(dispName)}</div><div class="task-name-sub mono">${this.esc(t.title_id || t.platform.toUpperCase())}${t.display_version ? " | " + this.esc(t.display_version) : ""}${t.has_romfs ? " | RomFS" : ""}${t.has_exefs ? " | ExeFS" : ""}${t.has_saves ? " | SAVES" : ""}</div></td>`,
          op: `<td class="center" data-label="${dl("col_op")}"><span class="badge accent">${this.esc(this.t(OP_KEYS[t.operation] || "nav_convert"))}</span></td>`,
          src_fmt: `<td class="center" data-label="${dl("col_src_fmt")}"><span class="badge">${this.esc(t.source_format || "-")}</span></td>`,
          tgt_fmt: `<td class="center" data-label="${dl("col_tgt_fmt")}"><select class="storm-select compact row-fmt" data-id="${this.esc(t.id)}" style="width:94px">${fmts.map((f) => `<option value="${f}" ${(t.target_format || "").toUpperCase() === f ? "selected" : ""}>${f}</option>`).join("")}</select></td>`,
          src_sz: `<td class="num" data-label="${dl("col_src_sz")}">${fmtBytes(t.input_size)}</td>`,
          out_sz: `<td class="num" data-label="${dl("col_out_sz")}">${t.output_size > 0 ? fmtBytes(t.output_size) : "-"}</td>`,
          diff: `<td class="num" data-label="${dl("col_diff")}" style="color:${diff < 0 ? "var(--emerald)" : diff > 0 ? "var(--amber)" : "var(--text)"}">${this.esc(diffStr)}</td>`,
          comp: `<td class="center" data-label="${dl("col_comp")}">${this.esc(t.compression_label || "-")}</td>`,
          files: `<td class="center" data-label="${dl("col_files")}"><button type="button" class="task-files-link" data-act="files" data-id="${this.esc(t.id)}" data-tip="${this.esc(this.t("task_files_title"))}">${fCount}</button></td>`,
          romfs: `<td class="center" data-label="${dl("col_romfs")}">${t.has_romfs ? `<span class="badge ok">${this.esc(this.t("cat_yes"))}</span>` : "-"}</td>`,
          exefs: `<td class="center" data-label="${dl("col_exefs")}">${t.has_exefs ? `<span class="badge ok">${this.esc(this.t("cat_yes"))}</span>` : "-"}</td>`,
          saves: `<td class="center" data-label="${dl("col_saves")}">${t.has_saves ? `<span class="badge info">${this.esc(this.t("cat_yes"))}</span>` : "-"}</td>`,
          status: `<td class="center" data-label="${dl("col_status")}"><span class="badge ${stCls}">${this.esc(this.t(ST_KEYS[t.status] || "st_pending"))}</span></td>`,
          progress: `<td class="prog-cell" data-label="${dl("col_progress")}"><div class="prog-track"><div class="prog-fill ${stCls}" data-pfill="${this.esc(t.id)}" style="width:${Number(t.progress || 0).toFixed(1)}%"></div></div><div class="prog-meta"><span data-ppct="${this.esc(t.id)}">${Number(t.progress || 0).toFixed(0)}%</span><span data-pspd="${this.esc(t.id)}">${t.speed_bps ? fmtSpeed(t.speed_bps) : ""}</span></div></td>`,
          ver_type: `<td class="center" data-label="${dl("ver_type")}"><span class="badge">${this.esc(t.verify_type || t.source_format || "-")}</span></td>`,
          ver_tid: `<td class="center mono" data-label="${dl("ver_tid")}">${this.esc(t.title_id || "-")}</td>`,
          ver_ver: `<td class="center tabular" data-label="${dl("ver_ver")}">${this.esc(t.display_version || "-")}</td>`,
          ver_struct: `<td class="center" data-label="${dl("ver_struct")}"><span class="badge ${t.verify_structure === "OK" ? "ok" : t.verify_structure === "ERR" ? "err" : ""}">${this.esc(t.verify_structure || "-")}</span></td>`,
          ver_saves: `<td class="center" data-label="${dl("ver_saves")}">${t.has_saves ? `<span class="badge info">${this.esc(this.t("cat_yes"))}</span>` : "-"}</td>`,
          ver_result: `<td class="center" data-label="${dl("ver_result")}"><span class="badge ${verResCls}">${this.esc(verResTxt)}</span></td>`,
          actions: `<td class="center" data-label="${dl("col_actions")}"><div class="row-actions">
            ${pauseOrResumeBtn}
            ${cancelBtn}
            <button class="storm-sq-btn storm-sq-xs" data-act="retry" data-id="${this.esc(t.id)}" data-tip="${this.esc(this.t("btn_start_all"))}">${ico("retry")}</button>
            <button class="storm-sq-btn storm-sq-xs" data-act="inspect" data-id="${this.esc(t.id)}" data-tip="${this.esc(this.t("tool_inspector"))}">${ico("inspector")}</button>
            <button class="storm-sq-btn storm-sq-xs" data-act="studio" data-id="${this.esc(t.id)}" data-tip="${this.esc(this.t("tool_studio"))}">${ico("studio")}</button>
            <button class="storm-sq-btn storm-sq-xs" data-act="folder" data-id="${this.esc(t.id)}" data-tip="${this.esc(this.t("btn_open_folder"))}">${ico("folder")}</button>
            <button class="storm-sq-btn storm-sq-xs" data-act="menu" data-id="${this.esc(t.id)}" data-tip="${this.esc(this.t("btn_actions") || this.t("lbl_build_mode"))}" aria-label="${this.esc(this.t("btn_actions") || this.t("lbl_build_mode"))}">${ico("burger")}</button>
            <button class="storm-sq-btn storm-sq-xs danger" data-act="del" data-id="${this.esc(t.id)}" data-tip="${this.esc(this.t("btn_delete"))}">${ico("trash")}</button>
          </div></td>`,
        };
        return `<tr class="${t.id === this.selectedTaskId ? "selected" : ""}" data-tid="${this.esc(t.id)}">${cols.map(([k]) => cells[k] || "").join("")}</tr>`;
      }).join("");

      const openTaskCtx = (t, x, y) => {
        this.selectedTaskId = t.id;
        const dispName = (this.lang() === "ru" && t.title_ru) ? t.title_ru : (t.title_en || t.name);
        const bmItems = [
          ["Smart", this.t("build_mode_smart")],
          ["MultiContent", this.t("build_mode_multi")],
          ["HardPatch", this.t("build_mode_hardpatch")],
          ["Individual", this.t("build_mode_individual")],
        ].map(([val, lbl]) => ({
          icon: t.build_mode === val ? "check" : "sliders",
          label: lbl,
          onClick: () => this.ipc("set_task_build_mode", { id: t.id, buildMode: val }),
        }));
        const isAndroid = document.documentElement.classList.contains("is-android");
        const isPaused = t.status === "paused";
        const isActiveOrQueued = t.status === "running" || t.status === "pending" || isPaused;
        const ctxItems = [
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
          { icon: "studio", label: this.t("tool_studio"), onClick: () => window.StormModals.openControlStudio((t.status === "completed" && t.output_path) ? t.output_path : ((t.input_paths || [])[0] || ""), t.title_en, t.title_ru, t.publisher, { modNameRomFs: t.mod_name_romfs || "", modNameExeFs: t.mod_name_exefs || "" }) },
          { icon: "inspector", label: this.t("tool_inspector"), onClick: () => window.StormModals.openInspector((t.input_paths || [])[0] || "") },
          { icon: "folder", label: this.t("task_files_title"), onClick: () => this.openTaskFilesModal(t) },
          { icon: "add_file", label: this.t("ctx_attach_mod"), onClick: () => { this._pendingPickMode = "attach_mod"; this._pendingPickCtx = t.id; this.ipc("pick_files", { mode: "attach_mod" }); } },
          { icon: "check", label: this.t("ctx_toggle_del_src"), onClick: () => this.ipc("update_task", { id: t.id, deleteSource: !t.delete_source }) },
          { sep: true },
          { icon: "rutracker", label: this.t("tool_rutracker"), onClick: () => window.StormModals.openRuTracker(t.title_en || t.name) },
          { icon: "sender", label: this.t("tool_sender"), onClick: () => window.StormModals.openSender([t.output_path || (t.input_paths || [])[0]]) },
          ...(!isAndroid ? [{ icon: "chip", label: this.t("ctx_dbi_usb"), onClick: async () => { const rr = await this.ipc("dbi_usb_install", { path: t.output_path || (t.input_paths || [])[0] || "" }); this.toast(rr.ok ? "ok" : "err", rr.ok ? (rr.data.device || "OK") : rr.error); } }] : []),
          { icon: "copy", label: this.t("ctx_copy_log"), onClick: () => { this.ipc("copy_text", { text: t.logs || "" }); this.toast("ok", this.t("btn_copied")); } },
          { sep: true },
          { icon: "folder", label: this.t("btn_open_folder"), onClick: () => this.ipc("show_in_folder", { path: t.output_path || (t.input_paths || [])[0] || "" }) },
          { icon: "trash", label: this.t("btn_delete"), danger: true, onClick: () => this.ipc("remove_task", { id: t.id }) },
        ];
        this.openStormCtxMenu(x, y, ctxItems);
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
          if (act === "studio") window.StormModals.openControlStudio((t.status === "completed" && t.output_path) ? t.output_path : ((t.input_paths || [])[0] || ""), t.title_en, t.title_ru, t.publisher, { modNameRomFs: t.mod_name_romfs || "", modNameExeFs: t.mod_name_exefs || "" });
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
        const isAndroid = document.documentElement.classList.contains("is-android");
        const emptyKey = isAndroid ? "empty_tasks_android" : "empty_tasks";
        const emptyVal = this.t(emptyKey);
        box.innerHTML = `<div style="grid-column:1/-1;color:var(--muted);padding:12px">${this.esc(emptyVal && emptyVal !== emptyKey ? emptyVal : this.t("empty_tasks"))}</div>`;
        logBox.textContent = this.t("no_logs");
        return;
      }
      const rawOut = t.output_path || "";
      const sepIdx = Math.max(rawOut.lastIndexOf("\\"), rawOut.lastIndexOf("/"));
      const lastMap = (this.state.settings && this.state.settings.LastOutPaths) || {};
      const outDir = sepIdx >= 0 ? rawOut.slice(0, sepIdx) : (lastMap[t.operation] || "");
      const outFile = sepIdx >= 0 ? rawOut.slice(sepIdx + 1) : rawOut;
      const sep = (rawOut || outDir).includes("\\") ? "\\" : "/";
      // Deduplicated quick task overrides (metadata/icon editing lives in Control Studio SSOT)
      const editStudioLbl = this.t("edit_in_control_studio") !== "edit_in_control_studio" ? this.t("edit_in_control_studio") : "Edit Metadata / Icon in Control Studio";
      box.innerHTML = `
        <div class="field-block"><label class="field-label">${this.esc(this.t("lbl_out_dir"))}</label><input class="storm-input mono" id="tpOutDir" data-drop-role="folder" value="${this.esc(outDir)}"/></div>
        <div class="field-block"><label class="field-label">${this.esc(this.t("lbl_out_file"))}</label><input class="storm-input mono" id="tpOutFile" data-drop-role="filename" value="${this.esc(outFile)}"/></div>
        <div class="field-block"><label class="field-label">${this.esc(this.t("lbl_build_mode"))}</label>
          <select class="storm-select" id="tpMode">
            <option value="Smart" ${t.build_mode === "Smart" ? "selected" : ""}>${this.esc(this.t("build_mode_smart"))}</option>
            <option value="MultiContent" ${t.build_mode === "MultiContent" ? "selected" : ""}>${this.esc(this.t("build_mode_multi"))}</option>
            <option value="HardPatch" ${t.build_mode === "HardPatch" ? "selected" : ""}>${this.esc(this.t("build_mode_hardpatch"))}</option>
            <option value="Individual" ${t.build_mode === "Individual" ? "selected" : ""}>${this.esc(this.t("build_mode_individual"))}</option>
          </select>
        </div>
        <label class="hyp-switch-card">
          <span class="hyp-switch-meta"><span class="hyp-switch-title">${this.esc(this.t("lbl_del_src"))}</span></span>
          <span class="hv-switch"><input class="hv-switch-input" type="checkbox" id="tpDelSrc" ${t.delete_source ? "checked" : ""}/><span class="hv-switch-track"></span></span>
        </label>
        <div class="field-block span-2" style="flex-direction:row;align-items:center;gap:8px;flex-wrap:wrap">
          <button class="btn-3d btn-sm btn-primary" id="tpSave" type="button">${ico("check")}<span>${this.esc(this.t("btn_save"))}</span></button>
          <button class="btn-3d btn-sm btn-ghost" id="tpOpenStudio" type="button">${ico("studio")}<span>${this.esc(editStudioLbl)}</span></button>
        </div>`;
      logBox.textContent = t.logs || this.t("no_logs");
      window.StormUI.syncSelects(box);
      const savePayload = () => {
        const d = document.getElementById("tpOutDir").value.trim().replace(/[\/]+$/, "");
        const f = document.getElementById("tpOutFile").value.trim();
        return {
          id: t.id,
          buildMode: document.getElementById("tpMode").value,
          outputPath: d ? `${d}${sep}${f}` : f,
          deleteSource: document.getElementById("tpDelSrc").checked,
        };
      };
      document.getElementById("tpSave").onclick = () => {
        const p = savePayload();
        const dirVal = document.getElementById("tpOutDir").value.trim();
        if (dirVal) this.rememberLastOutPath(t.operation, dirVal);
        this.ipc("update_task", p);
      };
      document.getElementById("tpOpenStudio").onclick = () => {
        const fp = (t.status === "completed" && t.output_path) ? t.output_path : ((t.input_paths || [])[0] || "");
        window.StormModals.openControlStudio(fp, t.title_en, t.title_ru, t.publisher, { modNameRomFs: t.mod_name_romfs || "", modNameExeFs: t.mod_name_exefs || "" });
      };
    },

    patchTaskProgress(p) {
      const t = (this.state.tasks || []).find((x) => x.id === p.id);
      if (t) { t.progress = p.progress; t.status = p.status; t.logs = p.logTail; }
      const escId = CSS.escape(String(p.id || ""));
      const fill = document.querySelector(`[data-pfill="${escId}"]`);
      const pct = document.querySelector(`[data-ppct="${escId}"]`);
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
          <img src="${this.esc(covSrc)}" loading="lazy" alt="" style="position:absolute;top:0;right:0;bottom:0;left:0;inset:0;width:100%;height:100%;object-fit:contain" data-remove-on-err="1"/>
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
          <div style="width:168px;height:168px;border-radius:8px;overflow:hidden;border:1px solid var(--border);background:var(--bg-2);display:flex;align-items:center;justify-content:center;position:relative;flex-shrink:0">
            ${ico("library", "ico-indigo")}
            <img src="${this.esc(covSrc)}" style="position:absolute;top:0;right:0;bottom:0;left:0;inset:0;width:100%;height:100%;object-fit:cover" alt="" data-remove-on-err="1"/>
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
         <button class="btn-3d btn-ghost desktop-only" id="lgCopyCov" type="button">${ico("copy")}<span>${this.esc(this.t("cat_copy_cover"))}</span></button>
         <button class="btn-3d btn-ghost" id="lgCopyInfo" type="button">${ico("copy")}<span>${this.esc(this.t("btn_copy"))}</span></button>
         <button class="btn-3d btn-primary" id="lgRt" type="button">${ico("rutracker")}<span>RuTracker</span></button>
         <button class="btn-3d btn-ghost" id="lgClose" type="button">${this.esc(this.t("btn_close"))}</button>`,
        "library"
      );
      const lgBody = document.getElementById("modalBody");
      const lgImg = lgBody && lgBody.querySelector("img");
      if (lgImg) {
        lgImg.classList.add("game-cover-zoom");
        lgImg.setAttribute("data-tip", this.t("tip_zoom_cover"));
        lgImg.onclick = () => {
          if (lgImg.src) window.StormModals.openFullscreenGallery([lgImg.src], 0, `${g.name.replace(/[^a-zA-Z0-9_-]/g, "_")}.png`);
        };
        lgImg.oncontextmenu = (ev) => {
          ev.preventDefault();
          const isAndroid = document.documentElement.classList.contains("is-android");
          this.openStormCtxMenu(ev.clientX, ev.clientY, [
            { icon: "image", label: this.t("btn_save_cover"), onClick: async () => { const rr = await this.ipc("save_cover_image", { url: lgImg.src, fileName: `${g.name.replace(/[^a-zA-Z0-9_-]/g, "_")}.png` }); this.toast(rr.ok ? "ok" : "err", rr.ok ? rr.data.path : rr.error); } },
            ...(!isAndroid ? [{ icon: "copy", label: this.t("cat_copy_cover"), onClick: () => this.copyCoverImage(lgImg.src, "") }] : []),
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
      const base = (Array.isArray(reported) && reported.length)
        ? reported
        : ((this.state && Array.isArray(this.state.systems) && this.state.systems.length) ? this.state.systems : []);
      const out = [];
      const seen = new Set();
      base.forEach((sy) => {
        if (sy && !seen.has(sy.toLowerCase())) { seen.add(sy.toLowerCase()); out.push(sy); }
      });
      return out;
    },

    async initAndQueryLibrary() {
      const sortSel = document.getElementById("libSort");
      if (sortSel && !sortSel.options.length) {
        sortSel.innerHTML = `
          <option value="az">${this.esc(this.t("lib_sort_az"))}</option>
          <option value="za">${this.esc(this.t("lib_sort_za"))}</option>
          <option value="date_desc">${this.esc(this.t("lib_sort_new"))}</option>
          <option value="date_asc">${this.esc(this.t("lib_sort_old"))}</option>
          <option value="system">${this.esc(this.t("lib_sort_sys"))}</option>`;
      }
      const rSel = document.getElementById("libRegion");
      if (rSel && !rSel.options.length) rSel.innerHTML = `<option value="">${this.esc(this.t("lib_all_regions"))}</option>`;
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
      const libEnabled = !!(this.state && this.state.settings && this.state.settings.LibraryEnabled);
      const grid = document.getElementById("libGrid");
      const chipsWrap = document.getElementById("libSysChips");
      const pagerEl = document.getElementById("libPager");
      const tbEl = document.querySelector("#page-library .lib-toolbar");
      if (!libEnabled) {
        if (tbEl) tbEl.classList.add("hidden");
        if (chipsWrap) chipsWrap.classList.add("hidden");
        if (pagerEl) pagerEl.classList.add("hidden");
        if (grid) {
          grid.innerHTML = `<div class="lib-disabled-card">
            ${ico("library", "ico-indigo")}
            <h3>${this.esc(this.t("lib_disabled_title"))}</h3>
            <p>${this.esc(this.t("lib_disabled_desc"))}</p>
            <button class="btn-3d btn-primary" id="btnEnableLibrary" type="button">${ico("play")}<span>${this.esc(this.t("lib_enable_btn"))}</span></button>
          </div>`;
          const eb = document.getElementById("btnEnableLibrary");
          if (eb) eb.onclick = async () => {
            eb.disabled = true;
            await this.ipc("set_library_enabled", { enabled: true });
            if (this.state && this.state.settings) this.state.settings.LibraryEnabled = true;
            this.queryLibrary(1);
          };
        }
        return;
      }
      if (tbEl) tbEl.classList.remove("hidden");
      if (chipsWrap) chipsWrap.classList.remove("hidden");
      if (pagerEl) pagerEl.classList.remove("hidden");
      this.libPage = Math.max(1, page || 1);
      const psEl = document.getElementById("libPageSize");
      if (psEl) this.libPageSize = Number(psEl.value || 48);
      if (this.libPageSize === -1 && document.body.classList.contains("low-ram")) {
        this.libPageSize = 48;
        if (psEl) psEl.value = "48";
      }
      const isAllMode = this.libPageSize === -1;
      const fetchSize = isAllMode ? 192 : this.libPageSize;
      this._libFilters = this._libFilters || { systems: [], genres: [], devs: [], pubs: [], langs: [] };
      if (window.StormUI) window.StormUI.syncSelects(document.getElementById("page-library"));
      if (grid && !grid.children.length) {
        grid.innerHTML = `<div class="empty-state" style="grid-column:1/-1">${ico("refresh")}<div>${this.esc(this.t("lib_loading"))}</div></div>`;
      }
      const systemsArg = this._libFilters.systems.slice();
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
      if (chipsWrap) {
        const curSet = new Set(this._libFilters.systems);
        const sysIco = (sy) => {
          const sl = String(sy || "").toLowerCase();
          if (sl.includes("switch 2")) return ico("plat_switch2");
          if (sl.includes("switch")) return ico("plat_switch");
          if (sl.includes("3ds")) return ico("plat_3ds");
          return "";
        };
        chipsWrap.innerHTML = `<button class="filter-pill ${curSet.size === 0 ? "active" : ""}" data-lsys="" type="button">${this.esc(this.t("flt_all"))}</button>` +
          allSystems.map((sy) => `<button class="filter-pill ${curSet.has(sy) ? "active" : ""}" data-lsys="${this.esc(sy)}" type="button">${sysIco(sy)}<span>${this.esc(sy)}</span></button>`).join("");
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
      const myGen = (this._catDetGen = (this._catDetGen || 0) + 1);
      const title = (c.title_ru && c.title_ru.trim()) ? c.title_ru.trim() : (c.title_en || c.title_ru);
      const hasUpd = this.hasCatalogUpdate(c);
      const hasUpdBanner = hasUpd || (!!c.update_skipped && !!(c.available_update_version || c.is_outdated || ((c.available_update_dlc || 0) > (c.dlc_count || 0))));
      const platLabel = this.formatPlatformBadge(c);
      const platCls = platLabel === "SWITCH 2" ? "sw2" : "info";
      const platIco = window.StormPlatformIcons ? window.StormPlatformIcons.get(c.platform || "switch") : "";
      const missingDlcs = c.missing_dlcs || [];
      const missingDlcIds = c.missing_dlc_ids || [];
      const installedDlcIds = c.installed_dlc_ids || [];
      const allMissingText = [...missingDlcIds, ...missingDlcs].filter(Boolean).join("\n");
      let activeShots = (c.screenshots || []).slice();
      const origIntro = c.intro || "";
      const origDesc = c.description || "";
      let ruIntro = "";
      let ruDesc = "";
      let descSource = "";
      let showingOrig = false;
      const isRuLang = this.lang() === "ru";
      const hasOrigCyrillic = /[\u0400-\u04FF]/.test(origDesc);

      const b = window.StormUI.openModal(
        title,
        `<div class="cat-det-layout">
          <div class="cat-det-card">
            <div class="cat-det-hero">
              <div class="cat-det-cover" id="cdCoverZoom" data-tip="${this.esc(this.t("tip_zoom_cover"))}">
                ${c.icon_url ? `<img src="${this.esc(c.icon_url)}" alt=""/>` : ico("chip")}
              </div>
              <div class="cat-det-hero-main">
                <h2 class="cat-det-title">${this.esc(title)}</h2>
                <div class="cat-det-sub">${this.esc(c.publisher || c.developer || "-")}${c.release_date ? " | " + this.esc(c.release_date) : ""}</div>
                <div class="game-meta-row">
                  <span class="badge ${platCls}" style="display:inline-flex;align-items:center;gap:5px">${platIco}<span>${this.esc(platLabel)}</span></span>
                  <span class="badge">${this.esc(c.format)}</span>
                  <span class="badge">${this.esc(c.region || "WW")}</span>
                  ${c.rating_age ? `<span class="badge warn">${this.esc(this.t("cat_rating"))}: ${this.esc(c.rating_age)}</span>` : ""}
                  <span class="badge ${c.video_capture ? "ok" : ""}">${this.esc(this.t("cat_video_capture"))}: ${this.esc(c.video_capture ? this.t("cat_yes") : this.t("cat_no"))}</span>
                  ${c.save_data_size > 0 ? `<span class="badge tabular">${this.esc(this.t("cat_save_data"))}: ${fmtBytes(c.save_data_size)}</span>` : ""}
                  ${c.has_rus ? `<span class="badge ok">RUS</span>` : ""}
                  ${c.is_mod || c.has_mod ? `<span class="badge mod">${this.esc(c.mod_label || "MOD")}</span>` : ""}
                  <span class="badge tabular">${fmtBytes(c.size)}</span>
                </div>
                ${hasUpdBanner ? `<div style="display:flex;align-items:center;gap:8px;flex-wrap:wrap;padding:8px 10px;border-radius:6px;border:1px solid var(--emerald);background:rgba(16,185,129,0.12)">
                  ${hasUpd ? `<span class="badge cat-upd-pill">${this.esc(this.t("cat_upd_badge"))}</span>` : ""}
                  <span class="badge ok">${this.esc(c.update_source || "UPDATE")}: ${this.esc(c.display_version || "1.0.0")} -> ${this.esc(c.available_update_version || c.latest_version || "NEW")}</span>
                  ${c.available_update_dlc > c.dlc_count ? `<span class="badge warn">DLC: ${c.dlc_count} -> ${c.available_update_dlc}</span>` : ""}
                  ${c.update_skipped ? `<span class="badge">${this.esc(this.t("cat_skipped"))}</span>` : ""}
                  <button class="btn-3d btn-sm btn-emerald" id="cdAcceptVer" type="button">${this.esc(this.t("cat_accept_ver"))}</button>
                  <button class="btn-3d btn-sm btn-ghost" id="cdOverrideVer" type="button">${this.esc(this.t("cat_override_ver"))}</button>
                  <button class="btn-3d btn-sm btn-ghost" id="cdToggleSkip" type="button">${this.esc(c.update_skipped ? this.t("cat_unskip") : this.t("cat_skip"))}</button>
                </div>` : ""}
                <div style="display:flex;flex-wrap:wrap;gap:6px">
                  <button class="btn-3d btn-sm btn-ghost" id="cdCopyTid" type="button">${ico("copy")}<span>${this.esc(this.t("cat_copy_tid"))}</span></button>
                  <button class="btn-3d btn-sm btn-ghost" id="cdCopyName" type="button">${ico("copy")}<span>${this.esc(this.t("cat_copy_name"))}</span></button>
                  <button class="btn-3d btn-sm btn-ghost" id="cdCopyPath" type="button">${ico("copy")}<span>${this.esc(this.t("cat_copy_path"))}</span></button>
                  ${!hasUpdBanner ? `<button class="btn-3d btn-sm btn-ghost" id="cdOverrideVer" type="button">${ico("sliders")}<span>${this.esc(this.t("cat_override_ver"))}</span></button>` : ""}
                </div>
              </div>
            </div>
          </div>

          <div class="cat-det-card">
            <div class="cat-det-card-head"><span class="cat-det-card-head-title">${ico("info")}<span>${this.esc(this.t("cat_blk_info"))}</span></span></div>
            <div class="cat-det-info-grid">
              <div class="cat-det-kv"><span class="cat-det-k">${this.esc(this.t("lbl_title_en"))}</span><span class="cat-det-v">${this.esc(c.title_en || "-")}</span></div>
              <div class="cat-det-kv"><span class="cat-det-k">${this.esc(this.t("lbl_title_ru"))}</span><span class="cat-det-v">${this.esc(c.title_ru || "-")}</span></div>
              <div class="cat-det-kv"><span class="cat-det-k">${this.esc(this.t("lbl_publisher"))}</span><span class="cat-det-v">${this.esc(c.publisher || "-")}</span></div>
              <div class="cat-det-kv"><span class="cat-det-k">${this.esc(this.t("lib_dev"))}</span><span class="cat-det-v">${this.esc(c.developer || "-")}</span></div>
              <div class="cat-det-kv"><span class="cat-det-k">Title ID</span><span class="cat-det-v mono">${this.esc(c.title_id || "-")}</span></div>
              <div class="cat-det-kv"><span class="cat-det-k">${this.esc(this.t("lbl_version_short") !== "lbl_version_short" ? this.t("lbl_version_short") : "Ver")}</span><span class="cat-det-v mono tabular">${this.esc(c.display_version || c.version || "1.0.0")}${c.version_code ? ` (${c.version_code})` : ""}</span></div>
              ${c.category ? `<div class="cat-det-kv"><span class="cat-det-k">${this.esc(this.t("lib_genre") || "Genre")}</span><span class="cat-det-v">${this.esc(c.category)}</span></div>` : ""}
              ${c.languages && c.languages.length ? `<div class="cat-det-kv"><span class="cat-det-k">${this.esc(this.t("lib_lang"))}</span><span class="cat-det-v">${this.esc(c.languages.join(", "))}</span></div>` : ""}
              <div class="cat-det-kv span-2"><span class="cat-det-k">${this.esc(this.t("lbl_out_file") || "Path")}</span><span class="cat-det-v mono selectable" style="font-size:11.5px;color:var(--muted);word-break:break-all">${this.esc(c.path)}</span></div>
            </div>
          </div>

          <div class="cat-det-card" id="cdDescCard">
            <div class="cat-det-card-head">
              <span class="cat-det-card-head-title">${ico("guide")}<span>${this.esc(this.t("cat_blk_desc"))}</span></span>
              <div style="display:flex;align-items:center;gap:6px">
                <span class="cat-det-shimmer" id="cdMediaStatus"><span class="storm-spin"></span><span>${this.esc(this.t("cat_media_loading"))}</span></span>
                <span class="badge info hidden" id="cdDescSource"></span>
                <button class="btn-3d btn-sm btn-ghost hidden" id="cdDescToggle" type="button">${this.esc(this.t("cat_desc_orig"))}</button>
              </div>
            </div>
            <p class="cat-det-desc-intro${origIntro ? "" : " hidden"}" id="cdDescIntro">${this.esc(origIntro)}</p>
            <p class="cat-det-desc-text" id="cdDescBody">${this.esc(origDesc || "-")}</p>
          </div>

          <div class="cat-det-card" id="cdShotsCard">
            <div class="cat-det-card-head">
              <span class="cat-det-card-head-title">${ico("image")}<span>${this.esc(this.t("cat_blk_shots"))}</span></span>
              <span class="badge tabular" id="cdShotsCount">${activeShots.length}</span>
            </div>
            <div id="cdShotsWrap">${activeShots.length
              ? `<div class="cat-det-shots-grid">${activeShots.map((u, si) => `<img class="cat-det-shot" src="${this.esc(u)}" data-csi="${si}" referrerpolicy="no-referrer" alt=""/>`).join("")}</div>`
              : `<div style="color:var(--muted);font-size:12px" id="cdShotsEmpty">${this.esc(this.t("cat_no_shots"))}</div>`}</div>
          </div>

          <div class="cat-det-card">
            <div class="cat-det-card-head">
              <span class="cat-det-card-head-title">${ico("multi")}<span>${this.esc(this.t("cat_blk_dlc"))}</span></span>
              <span class="badge ${missingDlcIds.length ? "warn" : "ok"} tabular">DLC: ${c.dlc_count}${c.dlc_total ? "/" + c.dlc_total : ""}${installedDlcIds.length ? ` (${this.esc(this.t("cat_installed_dlc_ids"))}: ${installedDlcIds.length})` : ""}</span>
            </div>
            ${(missingDlcIds.length || missingDlcs.length)
              ? `<details open style="font-size:12px"><summary style="cursor:pointer;font-weight:700">${this.esc(this.t("cat_missing_dlc_ids"))} (${missingDlcIds.length || missingDlcs.length})</summary><div class="cat-det-dlc-list" style="margin-top:8px">${missingDlcIds.length ? `<div class="mono" style="color:var(--amber);font-weight:700;word-break:break-word">${missingDlcIds.map((id) => this.esc(id)).join(", ")}</div>` : ""}${missingDlcs.map((d) => `<span class="mono">${this.esc(d)}</span>`).join("")}<button class="btn-3d btn-sm btn-ghost" id="cdCopyDlcs" type="button" style="margin-top:4px;align-self:flex-start">${ico("copy")}<span>${this.esc(this.t("cat_copy_missing_dlcs"))}</span></button></div></details>`
              : `<div style="color:var(--muted);font-size:12px">${c.dlc_total ? this.esc(this.t("cat_yes")) : "-"}</div>`}
          </div>
        </div>`,
        "modal-lg",
        `<button class="btn-3d btn-ghost" id="cdSaveCov" type="button">${ico("download")}<span>${this.esc(this.t("btn_save_cover"))}</span></button>
         <button class="btn-3d btn-ghost desktop-only" id="cdCopyCov" type="button">${ico("copy")}<span>${this.esc(this.t("cat_copy_cover"))}</span></button>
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

      const bindShots = () => {
        b.querySelectorAll("[data-csi]").forEach((im) => {
          im.onclick = () => window.StormModals.openFullscreenGallery(activeShots, Number(im.dataset.csi), (c.title_en || c.title_id || "shot").replace(/[^a-zA-Z0-9_-]/g, "_"));
        });
      };
      bindShots();
      const coverBox = b.querySelector("#cdCoverZoom");
      if (coverBox && c.icon_url) {
        coverBox.onclick = () => window.StormModals.openFullscreenGallery([c.icon_url], 0, (c.title_en || c.title_id || "cover").replace(/[^a-zA-Z0-9_-]/g, "_"));
      }
      const paintDesc = () => {
        const introEl = b.querySelector("#cdDescIntro");
        const bodyEl = b.querySelector("#cdDescBody");
        const srcEl = b.querySelector("#cdDescSource");
        const togBtn = b.querySelector("#cdDescToggle");
        const useRu = isRuLang && !showingOrig && (ruDesc || ruIntro);
        if (introEl) {
          const iv = useRu ? (ruIntro || origIntro) : origIntro;
          introEl.textContent = iv;
          introEl.classList.toggle("hidden", !iv);
        }
        if (bodyEl) {
          bodyEl.textContent = (useRu ? (ruDesc || origDesc) : origDesc) || "-";
        }
        if (srcEl) {
          srcEl.textContent = useRu && descSource ? descSource : "";
          srcEl.classList.toggle("hidden", !(useRu && descSource));
        }
        if (togBtn) {
          const canToggle = isRuLang && (ruDesc || ruIntro) && ((origDesc && origDesc !== ruDesc) || (origIntro && origIntro !== ruIntro));
          togBtn.classList.toggle("hidden", !canToggle);
          togBtn.textContent = showingOrig ? this.t("cat_desc_ru") : this.t("cat_desc_orig");
        }
      };
      const togBtn = b.querySelector("#cdDescToggle");
      if (togBtn) togBtn.onclick = () => { showingOrig = !showingOrig; paintDesc(); };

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
      document.getElementById("cdStudio").onclick = () => window.StormModals.openControlStudio(c.path, c.title_en, c.title_ru, c.publisher);
      document.getElementById("cdQueue").onclick = async () => { await this.ipc("add_tasks", { paths: [c.path], operation: "convert", platform: c.platform, targetFormat: c.platform === "3ds" ? "zcci" : "nsz" }); this.switchPage("tasks"); window.StormModals.closeModal(); };
      document.getElementById("cdSend").onclick = () => window.StormModals.openSender([c.path]);
      document.getElementById("cdRename").onclick = () => this.openCatalogRename(c);
      document.getElementById("cdRt").onclick = () => window.StormModals.openRuTracker({ query: c.title_en || c.title_ru, topicId: c.update_topic_id || "" });
      document.getElementById("cdFolder").onclick = () => this.ipc("show_in_folder", { path: c.path });
      document.getElementById("cdClose").onclick = window.StormModals.closeModal;

      // Async enrich screenshots + literary Russian description without blocking modal open
      const statusEl = b.querySelector("#cdMediaStatus");
      if (activeShots.length >= 3 && (!isRuLang || hasOrigCyrillic)) {
        if (statusEl) statusEl.classList.add("hidden");
      } else {
        this.ipc("enrich_catalog_media", {
          titleId: c.title_id || "",
          titleEn: c.title_en || "",
          titleRu: c.title_ru || "",
          lang: this.lang(),
        }, 45000).then((mr) => {
          if (myGen !== this._catDetGen || !document.contains(b)) return;
          if (statusEl) statusEl.classList.add("hidden");
          if (mr && mr.ok && mr.data) {
            const d = mr.data;
            if (Array.isArray(d.screenshots) && d.screenshots.length) {
              activeShots = d.screenshots.slice();
              c.screenshots = activeShots.slice();
              const sw = b.querySelector("#cdShotsWrap");
              const sc = b.querySelector("#cdShotsCount");
              if (sc) sc.textContent = String(activeShots.length);
              if (sw) {
                sw.innerHTML = `<div class="cat-det-shots-grid">${activeShots.map((u, si) => `<img class="cat-det-shot" src="${this.esc(u)}" data-csi="${si}" referrerpolicy="no-referrer" alt=""/>`).join("")}</div>`;
                bindShots();
              }
            }
            if (d.introRu) ruIntro = d.introRu;
            if (d.descriptionRu) ruDesc = d.descriptionRu;
            if (d.source) descSource = d.source;
            paintDesc();
          }
        });
      }
    },

    openCatalogRename(c) {
      const curFile = (c.path || "").split(/[\\/]/).pop() || "";
      const ext = curFile.includes(".") ? curFile.split(".").pop() : "";
      const platLabel = this.formatPlatformBadge(c);
      const b = window.StormUI.openModal(
        this.t("cat_rename"),
        `<div class="rn-bento">
          <div class="rn-preview-card">
            <div class="rn-cover-box">${c.icon_url ? `<img src="${this.esc(c.icon_url)}" alt=""/>` : ico("chip")}</div>
            <div class="game-meta-row" style="justify-content:center">
              <span class="badge ${platLabel === "SWITCH 2" ? "sw2" : "info"}">${this.esc(platLabel)}</span>
              <span class="badge">${this.esc(c.format)}</span>
              <span class="badge tabular">${this.esc(c.display_version || c.version || "1.0.0")}</span>
            </div>
            <div class="cat-det-kv"><span class="cat-det-k">Title ID</span><span class="cat-det-v mono">${this.esc(c.title_id || "-")}</span></div>
            <div class="rn-file-preview mono" id="rnFilePreview">${this.esc(curFile)}</div>
          </div>
          <div class="rn-form-card">
            <div class="field-block"><label class="field-label">${this.esc(this.t("lbl_title_en"))}</label><input class="storm-input" id="rnEn" value="${this.esc(c.title_en || "")}"/></div>
            <div class="field-block"><label class="field-label">${this.esc(this.t("lbl_title_ru"))}</label><input class="storm-input" id="rnRu" value="${this.esc(c.title_ru || "")}"/></div>
            <div class="field-block"><label class="field-label">${this.esc(this.t("lbl_publisher"))}</label><input class="storm-input" id="rnPub" value="${this.esc(c.publisher || "")}"/></div>
            <div class="field-block"><label class="field-label">${this.esc(this.t("lbl_out_file") || "Filename on disk")}</label><input class="storm-input mono" id="rnFile" value="${this.esc(curFile)}"/></div>
            <div class="hyp-switch-card" style="padding:10px 12px;border-radius:6px;border:1px solid var(--border);background:var(--surface);display:flex;align-items:center;justify-content:space-between;gap:10px">
              <span style="font-size:12.5px;font-weight:700">${this.esc(this.t("cs_apply"))}</span>
              <input class="storm-check" type="checkbox" id="rnPatch" checked/>
            </div>
            <div class="inline-op-status hidden" id="rnStatusBox"><span class="storm-spin"></span><span>${this.esc(this.t("op_applying"))}</span></div>
          </div>
        </div>`,
        "modal-md",
        `<button class="btn-3d btn-primary" id="rnSave" type="button">${ico("check")}<span>${this.esc(this.t("btn_save"))}</span></button>
         <button class="btn-3d btn-ghost" id="rnCancel" type="button">${this.esc(this.t("btn_cancel"))}</button>`,
        "studio"
      );
      const rnFileInp = b.querySelector("#rnFile");
      const rnPrev = b.querySelector("#rnFilePreview");
      if (rnFileInp && rnPrev) {
        const updatePrev = () => {
          const raw = rnFileInp.value.trim().split(/[\\/]/).pop() || curFile;
          const suff = ext ? `.${ext}` : "";
          const shown = (suff && !raw.toLowerCase().endsWith(suff.toLowerCase())) ? raw + suff : raw;
          rnPrev.textContent = shown;
        };
        rnFileInp.addEventListener("input", updatePrev);
      }
      document.getElementById("rnCancel").onclick = window.StormModals.closeModal;
      const saveBtn = document.getElementById("rnSave");
      const statusBox = b.querySelector("#rnStatusBox");
      let rnBusy = false;
      saveBtn.onclick = async () => {
        if (rnBusy) return;
        rnBusy = true;
        saveBtn.disabled = true;
        if (statusBox) statusBox.classList.remove("hidden");
        try {
          const res = await this.ipc("rename_catalog_item", {
            path: c.path, titleId: c.title_id,
            titleEn: b.querySelector("#rnEn").value.trim(),
            titleRu: b.querySelector("#rnRu").value.trim(),
            publisher: b.querySelector("#rnPub").value.trim(),
            newFileName: b.querySelector("#rnFile").value.trim(),
            patchFile: b.querySelector("#rnPatch").checked,
          }, 600000);
          if (!res || !res.ok) { this.toast("err", (res && res.error) || "Rename failed"); return; }
          this.toast("ok", this.t("btn_saved"));
          window.StormModals.closeModal();
        } finally {
          rnBusy = false;
          if (saveBtn) saveBtn.disabled = false;
          if (statusBox) statusBox.classList.add("hidden");
        }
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
      const CAT_PAGE = 80;
      const catVisible = (this._catLimit && this._catLimit > CAT_PAGE) ? Math.min(filtered.length, this._catLimit) : Math.min(filtered.length, CAT_PAGE);
      const catSlice = filtered.slice(0, catVisible);
      grid.innerHTML = catSlice.map((c, idx) => {
        const title = (c.title_ru && c.title_ru.trim()) ? c.title_ru.trim() : (c.title_en || c.title_ru);
        const hasUpd = this.hasCatalogUpdate(c);
        const platLabel = this.formatPlatformBadge(c);
        const platCls = platLabel === "SWITCH 2" ? "sw2" : "plat";
        const fmtLower = String(c.format || "").toLowerCase();
        const fmtCls = (fmtLower === "nsz" || fmtLower === "xcz" || fmtLower.startsWith("z")) ? "nsz" : "";
        const nextVer = c.available_update_version || c.latest_version || "";
        return `<div class="game-card${hasUpd ? " has-update" : ""}" data-ci="${idx}">
          <div class="game-cover-wrap">
            ${c.icon_url ? `<img src="${this.esc(c.icon_url)}" loading="lazy" alt="" data-remove-on-err="1"/>` : ico("chip")}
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
      }).join("") + (filtered.length > catVisible ? `<div style="grid-column:1/-1;display:flex;justify-content:center;padding:10px 0"><button class="btn-3d btn-ghost" id="btnCatLoadMore" type="button">+${filtered.length - catVisible} / ${filtered.length}</button></div>` : "");
      const lmBtn = grid.querySelector("#btnCatLoadMore");
      if (lmBtn) {
        lmBtn.onclick = () => { this._catLimit = (this._catLimit || CAT_PAGE) + CAT_PAGE; this.renderCatalog(); };
      }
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
          ...(!document.documentElement.classList.contains("is-android") ? [{ icon: "image", label: this.t("cat_copy_cover"), onClick: () => this.copyCoverImage(c.icon_url, c.path) }] : []),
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
      const dl = (k) => this.esc(this.t(k));
      const actLbl = this.t("btn_actions") !== "btn_actions" ? this.t("btn_actions") : "Actions";
      const HIST_PAGE = 80;
      const histVisible = (this._histLimit && this._histLimit > HIST_PAGE) ? Math.min(rows.length, this._histLimit) : Math.min(rows.length, HIST_PAGE);
      const histSlice = rows.slice(0, histVisible);
      tb.innerHTML = histSlice.map((h, i) => {
        const cls = h.status === "completed" ? "ok" : h.status === "failed" ? "err" : "warn";
        const diff = h.output_size > 0 && h.input_size > 0 ? h.output_size - h.input_size : 0;
        const diffTag = diff < 0 ? ` <span class="badge ok tabular">-${fmtBytes(-diff)}</span>` : "";
        return `<tr data-hidx="${i}">
          <td class="task-name-cell col-name" data-col="name" data-label="${dl("col_task")}"><div style="display:flex;align-items:center;gap:7px;width:100%">${h.icon_base64 ? `<img class="task-thumb" src="${this.esc(h.icon_base64)}" alt="" style="width:24px;height:24px"/>` : ""}<span>${this.esc(h.name)}</span>${diffTag}<button class="storm-sq-btn storm-sq-xs" data-hmenu="${i}" style="margin-left:auto" type="button" aria-label="${this.esc(actLbl)}">${ico("burger")}</button><button class="storm-sq-btn storm-sq-xs danger" data-hdel="${this.esc(h.id)}" type="button" aria-label="${this.esc(this.t("btn_delete"))}">${ico("trash")}</button></div></td>
          <td class="center" data-label="${dl("col_op")}"><span class="badge accent">${this.esc(this.t(OP_KEYS[h.operation] || "nav_convert"))}</span></td>
          <td class="center" data-label="${dl("col_src_fmt")}">${this.esc(h.source_format)}</td>
          <td class="center" data-label="${dl("col_tgt_fmt")}">${this.esc(h.target_format)}</td>
          <td class="num" data-label="${dl("col_src_sz")}">${fmtBytes(h.input_size)}</td>
          <td class="num" data-label="${dl("col_out_sz")}">${fmtBytes(h.output_size)}</td>
          <td class="center" data-label="${dl("col_status")}"><span class="badge ${cls}">${this.esc(this.t(ST_KEYS[h.status] || "st_completed"))}</span></td>
          <td class="center tabular" data-label="${dl("col_date")}">${this.esc(h.finished_at)}</td>
        </tr>`;
      }).join("") + (rows.length > histVisible ? `<tr><td colspan="8" class="center" style="padding:10px"><button class="btn-3d btn-ghost" id="btnHistLoadMore" type="button">+${rows.length - histVisible} / ${rows.length}</button></td></tr>` : "");
      const hlmBtn = tb.querySelector("#btnHistLoadMore");
      if (hlmBtn) {
        hlmBtn.onclick = () => { this._histLimit = (this._histLimit || HIST_PAGE) + HIST_PAGE; this.renderHistory(); };
      }
      const ensureHistoryLog = async (h) => {
        if (!h) return "";
        if (h.logs && h.logs.length) return h.logs;
        if (!h.has_log) return "";
        const res = await this.ipc("get_history_log", { id: h.id });
        if (res && res.ok && res.data && typeof res.data.logs === "string") {
          h.logs = res.data.logs;
          return h.logs;
        }
        return "";
      };
      const openHistCtx = (h, x, y) => {
        window.StormUI.openCtxMenu(x, y, [
          { icon: "folder", label: this.t("btn_open_folder"), onClick: () => this.ipc("show_in_folder", { path: h.output_path || "" }) },
          { icon: "copy", label: this.t("ctx_copy_log"), onClick: async () => { const txt = await ensureHistoryLog(h); this.ipc("copy_text", { text: txt }); this.toast("ok", this.t("btn_copied")); } },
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
        tr.onclick = async () => {
          const initialText = h.logs || (h.has_log ? "..." : this.t("no_logs"));
          window.StormUI.openModal(
            h.name,
            `<div class="mono" style="font-size:11.5px;color:var(--muted);word-break:break-all">${this.esc(h.output_path || "")}</div>
             <pre class="log-view" id="histLogPre" style="max-height:360px">${this.esc(initialText)}</pre>`,
            "modal-lg",
            `<button class="btn-3d btn-ghost" id="hlCopy" type="button">${ico("copy")}<span>${this.esc(this.t("btn_copy"))}</span></button>
             <button class="btn-3d btn-ghost" id="hlOpen" type="button">${ico("folder")}<span>${this.esc(this.t("btn_open_folder"))}</span></button>
             <button class="btn-3d btn-ghost" id="hlClose" type="button">${this.esc(this.t("btn_close"))}</button>`,
            "history"
          );
          document.getElementById("hlCopy").onclick = async () => { const txt = await ensureHistoryLog(h); this.ipc("copy_text", { text: txt }); this.toast("ok", this.t("btn_copied")); };
          document.getElementById("hlOpen").onclick = () => this.ipc("show_in_folder", { path: h.output_path || "" });
          document.getElementById("hlClose").onclick = window.StormModals.closeModal;
          if ((!h.logs || !h.logs.length) && h.has_log) {
            const loaded = await ensureHistoryLog(h);
            const pre = document.getElementById("histLogPre");
            if (pre) pre.textContent = loaded || this.t("no_logs");
          }
        };
        tr.oncontextmenu = (e) => {
          e.preventDefault();
          openHistCtx(h, e.clientX, e.clientY);
        };
      });
    },

    // ==================== RESIZABLE 4-TAB SETTINGS MODAL (STORM MONOLITH 4.0.0) ====================
    openSettingsModal(initialTab) {
      const m = document.getElementById("settingsModal");
      const card = document.getElementById("settingsCard");
      if (initialTab && SETTINGS_TABS.includes(initialTab)) {
        this.settingsTab = initialTab;
      } else if (!SETTINGS_TABS.includes(this.settingsTab)) {
        this.settingsTab = "appearance";
      }
      // Always open strictly at 90% width x 90% height of main window (STORM TORRENT parity).
      this.resetModalProportional(card);
      m.classList.remove("hidden");
      this.renderSettingsTabs();
      this.renderSettingsTab();
      if (window.StormUI && window.StormUI.focusTrap) window.StormUI.focusTrap.attach(card);
      if (window.StormUI && window.StormUI.escStack) window.StormUI.escStack.push("settingsModal", () => this.closeSettingsModal());
      if (window.StormModalStack && typeof window.StormModalStack.push === "function") {
        window.StormModalStack.push("settingsModal", () => this.closeSettingsModal());
      }
      this.syncWinMaxBtnRect();
    },

    closeSettingsModal() {
      const m = document.getElementById("settingsModal");
      const card = document.getElementById("settingsCard");
      if (card && window.StormUI && window.StormUI.focusTrap) window.StormUI.focusTrap.detach(card);
      if (m) m.classList.add("hidden");
      if (window.StormUI && window.StormUI.escStack) window.StormUI.escStack.pop("settingsModal");
      if (window.StormModalStack && typeof window.StormModalStack.remove === "function") {
        window.StormModalStack.remove("settingsModal");
      }
      this.syncWinMaxBtnRect();
    },

    renderSettingsTabs() {
      const tr = (k, fb) => { const v = this.t(k); return v === k ? fb : v; };
      const tabs = [
        ["appearance", tr("stab_appearance", "Appearance"), "Palette"],
        ["engines", tr("tab_engines", "Engines"), "Cpu"],
        ["net", tr("tab_net_watch", "Network and Watch"), "DownloadCloud"],
        ["about", tr("stab_about", "About"), "Info"],
      ];
      const bar = document.getElementById("settingsTabs");
      if (!bar) return;
      bar.setAttribute("role", "tablist");
      bar.innerHTML = tabs.map(([id, label, ic]) => {
        const active = this.settingsTab === id;
        return `<button class="modal-tab ${active ? "active" : ""}" role="tab" aria-selected="${active ? "true" : "false"}" tabindex="${active ? "0" : "-1"}" data-stab="${id}" type="button">${ico(ic)}<span>${this.esc(label)}</span></button>`;
      }).join("");
      const btns = Array.from(bar.querySelectorAll("[data-stab]"));
      const activateTab = (id, focusIt) => {
        this.settingsTab = id;
        const idx = SETTINGS_TABS.indexOf(this.settingsTab);
        if (idx >= 0 && this.state && this.state.settings) {
          this.state.settings.SelectedSettingsTab = idx;
          this.persistSettingsSilent();
        }
        this.renderSettingsTabs();
        this.renderSettingsTab();
        if (focusIt) {
          const next = bar.querySelector(`[data-stab="${id}"]`);
          if (next) next.focus();
        }
      };
      btns.forEach((b, idx) => {
        b.onclick = () => activateTab(b.dataset.stab, false);
        b.onkeydown = (e) => {
          if (e.key === "ArrowRight" || e.key === "ArrowLeft") {
            e.preventDefault();
            const dir = e.key === "ArrowRight" ? 1 : -1;
            const nextIdx = (idx + dir + btns.length) % btns.length;
            activateTab(btns[nextIdx].dataset.stab, true);
          } else if (e.key === "Home") {
            e.preventDefault();
            activateTab(btns[0].dataset.stab, true);
          } else if (e.key === "End") {
            e.preventDefault();
            activateTab(btns[btns.length - 1].dataset.stab, true);
          }
        };
      });
    },

    renderSettingsTab() {
      const s = this.state.settings || {};
      const ks = this.state.keysStatus || {};
      const body = document.getElementById("settingsBody");
      const tab = this.settingsTab;
      const tr = (k, fb) => { const v = this.t(k); return v === k ? fb : v; };
      const sw = (k, lblKey, fb, extraCls) => {
        const label = tr(lblKey, fb || lblKey);
        return `<label class="hyp-switch-card ${extraCls || ""}" data-tip="${this.esc(label)}"><span class="hyp-switch-meta"><span class="hyp-switch-title">${this.esc(label)}</span></span><span class="hv-switch"><input class="hv-switch-input" type="checkbox" data-sk="${k}" ${s[k] ? "checked" : ""}/><span class="hv-switch-track"></span></span></label>`;
      };
      const pathRow = (k, lbl, target, isFile) => `<div class="field-block"><label class="field-label">${this.esc(lbl)}</label><div class="field-row"><input class="storm-input" data-sk="${k}" value="${this.esc(s[k] || "")}"/><button class="btn-3d btn-sm btn-ghost" data-pick="${target}" data-ptype="${isFile ? "file" : "dir"}" type="button">${ico("folder")}</button></div></div>`;

      if (tab === "appearance") {
        const curLang = s.Language || "auto";
        const curTheme = resolveThemeKey(s.AppTheme || "midnight");
        const curThemeObj = THEMES.find((x) => x[0] === curTheme) || THEMES[2];
        const curFontKey = FONT_ALIASES[s.AppFont || "century"] || s.AppFont || "century";
        const curFontObj = FONTS.find((x) => x[0] === curFontKey) || FONTS[0];
        const curStruct = NAV_STRUCTURES.some((n) => n[0] === s.NavStructure) ? s.NavStructure : "s1";
        const curPack = ICON_PACKS.some((p) => p[0] === s.IconPack) ? s.IconPack : "sculpted_toy_hd";
        const renderPackSwatches = (pk) => {
          if (!window.StormPrismIcons || typeof window.StormPrismIcons.render !== "function") return "";
          return ["home", "layers", "shield"].map((ik) => window.StormPrismIcons.render(ik, 18, pk, false)).join("");
        };
        const curView = LAYOUT_VIEWS.some((v) => v[0] === s.LayoutView) ? s.LayoutView : "flagship";
        body.innerHTML = `
          <div class="setting-section">
            <div class="settings-grid">
              <div class="setting-row"><label class="hv-field-label">${ico("Languages")} <span>${this.esc(this.t("set_language"))}</span></label>
                <select class="storm-select" id="setLang" style="width:210px">
                  ${LANG_OPTIONS.map(([c, n]) => `<option value="${c}" data-icon="flag_${c}" ${curLang === c ? "selected" : ""}>${this.esc(c === "auto" ? this.t("lang_auto") : n)}</option>`).join("")}
                </select>
              </div>
              <div class="setting-row"><label class="hv-field-label">${ico("ZoomIn")} <span>${this.esc(this.t("set_scale"))}</span></label>
                <select class="storm-select" id="setScale" style="width:130px">
                  ${[["auto", this.t("set_scale_auto")], ["90", "90%"], ["100", "100%"], ["110", "110%"], ["125", "125%"]].map(([v, n]) => `<option value="${v}" ${(s.UiScale || "auto") === v ? "selected" : ""}>${this.esc(n)}</option>`).join("")}
                </select>
              </div>
            </div>
            <div class="hyp-switch-grid">
              ${sw("SyncEcosystemProfile", "set_sync_eco", "Sync STORM ecosystem profile")}
              ${sw("IconOnlyNav", "set_icon_only_nav", "Icon-only navigation")}
              ${sw("ReducedMotion", "set_reduced_motion", "Reduce motion")}
              ${sw("FrostedGlass", "set_frosted_glass", "Frosted glass")}
              ${sw("OpticalDotGrid", "set_optical_dots", "Optical dot grid")}
            </div>
            <div class="st-slider-card" style="margin-top:6px">
              <div class="st-slider-head">
                <label class="hv-field-label" for="setGlassBlur">${this.esc(tr("set_glass_blur", "Glass blur"))}</label>
                <strong class="st-slider-val tabular" id="valGlassBlur">${Number(s.GlassBlur ?? 18)} px</strong>
              </div>
              <div class="st-range-wrap">
                <input class="storm-range st-range" id="setGlassBlur" type="range" min="0" max="28" data-sk="GlassBlur" value="${Number(s.GlassBlur ?? 18)}"/>
                <div class="st-range-ticks" aria-hidden="true"><i class="is-major"></i><i></i><i></i><i></i><i class="is-major"></i><i></i><i></i><i></i><i class="is-major"></i></div>
              </div>
            </div>
          </div>
          <div class="setting-section"><h4>${ico("MoonStar")}<span>${this.esc(this.t("set_themes"))}</span></h4>
            <div class="hv-icon-grid" id="themeChips">${THEMES.map(([k, n, c]) => `<button class="hv-facet-field hv-icon-tile ${curTheme === k ? "selected active" : ""}" data-theme="${k}" type="button"><span class="hv-icon-well" style="background:${c};border-color:rgba(128,128,128,0.45)"></span><span class="hv-icon-label-slot"><span class="hv-icon-label">${n}</span></span></button>`).join("")}</div>
          </div>
          <div class="setting-section"><h4>${ico("Droplet")}<span>${this.esc(this.t("set_accents"))}</span></h4>
            <div class="accent-dots" id="accentDots">${ACCENTS.map(([k, c, , , lbl]) => `<button class="accent-dot ${(s.AccentColorTheme || "violet") === k ? "active" : ""}" data-accent="${k}" style="background:${c}" data-tip="${this.esc(lbl)}" type="button" aria-label="${this.esc(lbl)}"></button>`).join("")}</div>
          </div>
          <div class="setting-section"><h4>${ico("Type")}<span>${this.esc(this.t("set_fonts"))}</span></h4>
            <div class="font-pills" id="fontPills">${FONTS.map(([k, n, fam]) => `<button class="font-pill ${curFontKey === k ? "active" : ""}" data-font="${k}" style="font-family:${this.esc(fam)}" type="button">${n}</button>`).join("")}</div>
          </div>
          <div class="setting-section"><h4>${ico("layout")}<span>${this.esc(tr("set_nav_structure", "Navigation Structure"))}</span></h4>
            <div class="hyp-option-grid cols-5" id="navStructGrid">${NAV_STRUCTURES.map(([k, iKey, fb]) => `<button class="hyp-opt-btn ${curStruct === k ? "active" : ""}" data-nstruct="${k}" type="button">${this.esc(tr(iKey, fb))}</button>`).join("")}</div>
          </div>
          <div class="setting-section"><h4>${ico("spark")}<span>${this.esc(tr("set_icon_pack", "Icon Pack"))}</span></h4>
            <div class="hyp-option-grid cols-5" id="iconPackGrid">${ICON_PACKS.map(([k, iKey, fb]) => `<button class="hyp-opt-btn ipack-btn ${curPack === k ? "active" : ""}" data-ipack="${k}" type="button"><span class="ipack-swatches" aria-hidden="true">${renderPackSwatches(k)}</span><span class="ipack-lbl">${this.esc(tr(iKey, fb))}</span></button>`).join("")}</div>
          </div>
          <div class="setting-section"><h4>${ico("eye")}<span>${this.esc(tr("set_layout_view", "Layout View"))}</span></h4>
            <div class="hyp-option-grid cols-4" id="layoutViewGrid">${LAYOUT_VIEWS.map(([k, iKey, fb]) => `<button class="hyp-opt-btn ${curView === k ? "active" : ""}" data-lview="${k}" type="button">${this.esc(tr(iKey, fb))}</button>`).join("")}</div>
          </div>
          <div class="setting-section"><h4>${ico("Monitor")}<span>${this.esc(this.t("set_appearance_preview"))}</span></h4>
            <div id="appearancePreview" class="hv-facet-field appearance-preview-card">
              <div class="appearance-preview-head">
                <span class="hv-field-label"><span class="monolith-badge storm-design-badge" data-design-system="STORM PRISM">${ico("spark")}<span>STORM PRISM</span></span> ${this.esc(this.t("set_preview_sample"))}: <strong id="apThemeMeta">${this.esc(curThemeObj[1])} / ${this.esc(curFontObj[1])}</strong></span>
                <span class="badge ok">${this.esc(this.t("set_preview_ready"))}</span>
              </div>
              <div class="appearance-preview-row">
                <span class="hv-btn hv-btn-primary st-cta-backlit">${ico("play")}<span>${this.esc(this.t("btn_start_all"))}</span></span>
                <span class="hv-btn hv-btn-emerald">${ico("add_file")}<span>${this.esc(this.t("btn_add_files"))}</span></span>
                <span class="hv-btn hv-btn-amber">${ico("pause")}<span>${this.esc(this.t("btn_pause_all"))}</span></span>
                <span class="hv-btn hv-btn-danger">${ico("stop")}<span>${this.esc(this.t("btn_stop_all"))}</span></span>
                <span class="hv-icon-well">${ico("Palette")}</span>
                <span class="hv-icon-well">${ico("ShieldCheck")}</span>
                <span class="hv-icon-well">${ico("DownloadCloud")}</span>
                <span id="apLedMeter"></span>
              </div>
            </div>
          </div>`;
        const syncPreviewMeta = (overrides) => {
          const ov = overrides || {};
          const tk = resolveThemeKey(ov.theme || s.AppTheme || "midnight");
          const tObj = THEMES.find((x) => x[0] === tk) || THEMES[2];
          const fk = FONT_ALIASES[ov.font || s.AppFont || "century"] || ov.font || s.AppFont || "century";
          const fObj = FONTS.find((x) => x[0] === fk) || FONTS[0];
          const ak = ov.accent || s.AccentColorTheme || "violet";
          const aObj = ACCENTS.find((x) => x[0] === ak) || ACCENTS[0];
          const pk = ov.pack || (ICON_PACKS.some((p) => p[0] === s.IconPack) ? s.IconPack : "sculpted_toy_hd");
          const card = body.querySelector("#appearancePreview");
          const m = body.querySelector("#apThemeMeta");
          if (m) {
            m.textContent = `${tObj[1]} / ${fObj[1]}${ov.isPreview ? " (preview)" : ""}`;
          }
          if (card) {
            card.style.fontFamily = fObj[2];
            card.style.setProperty("--accent", aObj[1]);
            card.style.setProperty("--accent-rgb", aObj[2]);
            card.style.setProperty("--t-accent", aObj[1]);
            card.style.setProperty("--t-accent-rgb", aObj[2]);
            card.setAttribute("data-preview-theme", tObj[3] || "t03");
            card.setAttribute("data-preview-pack", pk);
            card.classList.toggle("is-live-preview", !!ov.isPreview);
            if (window.StormPrismIcons && typeof window.StormPrismIcons.render === "function") {
              const wells = card.querySelectorAll(".hv-icon-well");
              const wellKeys = ["palette", "shield", "cloud"];
              wells.forEach((w, idx) => {
                if (wellKeys[idx]) w.innerHTML = window.StormPrismIcons.render(wellKeys[idx], 18, pk, false);
              });
            }
          }
        };
        const bindHoverPreview = (selector, makeOv) => {
          body.querySelectorAll(selector).forEach((btn) => {
            const onEnter = () => syncPreviewMeta(Object.assign({ isPreview: true }, makeOv(btn)));
            const onLeave = () => syncPreviewMeta();
            btn.addEventListener("mouseenter", onEnter);
            btn.addEventListener("focus", onEnter);
            btn.addEventListener("mouseleave", onLeave);
            btn.addEventListener("blur", onLeave);
          });
        };
        bindHoverPreview("[data-theme]", (b) => ({ theme: b.dataset.theme }));
        bindHoverPreview("[data-accent]", (b) => ({ accent: b.dataset.accent }));
        bindHoverPreview("[data-font]", (b) => ({ font: b.dataset.font }));
        bindHoverPreview("[data-nstruct]", (b) => ({ struct: b.dataset.nstruct }));
        bindHoverPreview("[data-ipack]", (b) => ({ pack: b.dataset.ipack }));
        bindHoverPreview("[data-lview]", (b) => ({ view: b.dataset.lview }));
        body.querySelector("#setLang").onchange = (e) => { s.Language = e.target.value; this.applyTheme(); this.renderSettingsTabs(); this.renderSettingsTab(); };
        body.querySelector("#setScale").onchange = (e) => { s.UiScale = e.target.value; this.applyTheme(); };
        body.querySelectorAll("[data-theme]").forEach((b) => { b.onclick = () => { s.AppTheme = b.dataset.theme; this.applyTheme(); syncPreviewMeta(); body.querySelectorAll("[data-theme]").forEach((x) => { x.classList.toggle("active", x === b); x.classList.toggle("selected", x === b); }); }; });
        body.querySelectorAll("[data-accent]").forEach((b) => { b.onclick = () => { s.AccentColorTheme = b.dataset.accent; this.applyTheme(); syncPreviewMeta(); body.querySelectorAll("[data-accent]").forEach((x) => x.classList.toggle("active", x === b)); }; });
        body.querySelectorAll("[data-font]").forEach((b) => { b.onclick = () => { s.AppFont = b.dataset.font; this.applyTheme(); syncPreviewMeta(); body.querySelectorAll("[data-font]").forEach((x) => x.classList.toggle("active", x === b)); if (window.StormUniformIconGrid) { const g = body.querySelector("#themeChips"); if (g) window.StormUniformIconGrid.sync(g, { maxLines: 3, minContentWidth: 74 }); } }; });
        body.querySelectorAll("[data-nstruct]").forEach((b) => { b.onclick = () => { s.NavStructure = b.dataset.nstruct; this.applyTheme(); syncPreviewMeta(); body.querySelectorAll("[data-nstruct]").forEach((x) => x.classList.toggle("active", x === b)); }; });
        body.querySelectorAll("[data-ipack]").forEach((b) => { b.onclick = () => { s.IconPack = b.dataset.ipack; this.applyTheme(); syncPreviewMeta(); body.querySelectorAll("[data-ipack]").forEach((x) => x.classList.toggle("active", x === b)); }; });
        body.querySelectorAll("[data-lview]").forEach((b) => { b.onclick = () => { s.LayoutView = b.dataset.lview; this.applyTheme(); syncPreviewMeta(); body.querySelectorAll("[data-lview]").forEach((x) => x.classList.toggle("active", x === b)); }; });
        ["IconOnlyNav", "ReducedMotion", "FrostedGlass", "OpticalDotGrid"].forEach((k) => {
          const inp = body.querySelector(`[data-sk="${k}"]`);
          if (inp) inp.addEventListener("change", () => { s[k] = inp.checked; this.applyTheme(); });
        });
        const blurRng = body.querySelector("#setGlassBlur");
        if (blurRng) {
          blurRng.addEventListener("input", () => {
            s.GlassBlur = Math.max(0, Math.min(28, Number(blurRng.value)));
            const vEl = body.querySelector("#valGlassBlur");
            if (vEl) vEl.textContent = `${s.GlassBlur} px`;
            this.applyTheme();
          });
        }
        const apMeterSlot = body.querySelector("#apLedMeter");
        if (apMeterSlot && window.StormMonolith && window.StormMonolith.StudioTactile) {
          const apM = window.StormMonolith.StudioTactile.createLevelMeter(apMeterSlot, { segments: 12, inline: true });
          if (apM) apM.setLevel(0.72);
        }
        const themeGrid = body.querySelector("#themeChips");
        if (themeGrid && window.StormUniformIconGrid) {
          window.StormUniformIconGrid.observe(themeGrid, { maxLines: 3, minContentWidth: 74 });
        }
      } else if (tab === "engines") {
        if (!ENGINE_SUBTABS.includes(this.enginesSubTab)) this.enginesSubTab = "general";
        const subTabs = [
          ["general", tr("stab_general", "General"), "SlidersHorizontal"],
          ["switch", tr("stab_switch", "Switch"), "plat_switch"],
          ["switch2", tr("stab_switch2", "Switch 2"), "plat_switch2"],
          ["3ds", tr("stab_3ds", "3DS"), "plat_3ds"],
        ];
        let subHtml = "";
        if (this.enginesSubTab === "general") {
          subHtml = `
            <div class="setting-section">
              <div class="hyp-switch-grid">
                ${sw("MinimizeToTrayOnClose", "tip_close_tray", "Minimize to tray on close", "desktop-only")}
                ${sw("EnableSoundNotifications", "set_sound", "Sound notifications")}
                ${sw("AutoDownloadCovers", "cat_cover_eshop", "Auto download covers")}
                ${sw("SmartProcessing", "set_smart_proc", "Smart processing")}
                ${sw("ComplexFolders", "set_complex_dirs", "Complex folders")}
                ${sw("EnableDlcCompletenessCheck", "set_dlc_check", "DLC completeness check")}
                ${sw("LibraryEnabled", "set_lib_enabled", "Enable game library")}
              </div>
              <div class="settings-grid" style="margin-top:6px">
                <div class="st-slider-card"><div class="st-slider-head"><label class="hv-field-label">${this.esc(this.t("set_concurrent"))}</label><strong class="st-slider-val tabular" id="valConc">${s.ConcurrentTasks || 2}</strong></div><div class="st-range-wrap"><input class="storm-range st-range" type="range" min="1" max="8" data-sk="ConcurrentTasks" value="${s.ConcurrentTasks || 2}"/><div class="st-range-ticks" aria-hidden="true"><i class="is-major"></i><i></i><i></i><i></i><i class="is-major"></i><i></i><i></i><i></i><i class="is-major"></i></div></div></div>
                <div class="st-slider-card"><div class="st-slider-head"><label class="hv-field-label">${this.esc(this.t("set_cores"))}</label><strong class="st-slider-val tabular" id="valCores">${s.UsedCores || 4}</strong></div><div class="st-range-wrap"><input class="storm-range st-range" type="range" min="1" max="16" data-sk="UsedCores" value="${s.UsedCores || 4}"/><div class="st-range-ticks" aria-hidden="true"><i class="is-major"></i><i></i><i></i><i></i><i class="is-major"></i><i></i><i></i><i></i><i class="is-major"></i></div></div></div>
              </div>
            </div>
            <div class="setting-section" style="flex-direction:row;flex-wrap:wrap">
              <button class="btn-3d btn-ghost" id="btnPurgeTmp" type="button">${ico("trash")}<span>${this.esc(this.t("set_purge_tmp"))}</span></button>
              <button class="btn-3d btn-ghost" id="btnClearCovers" type="button">${ico("image")}<span>${this.esc(this.t("set_clear_covers"))}</span></button>
              <button class="btn-3d btn-ghost" id="btnOpenCoversDir" type="button">${ico("folder")}<span>${this.esc(this.t("set_open_covers"))}</span></button>
              <button class="btn-3d btn-ghost" id="btnOpenLogsDir" type="button">${ico("logs")}<span>${this.esc(this.t("set_open_logs"))}</span></button>
              <button class="btn-3d btn-ghost" id="btnOpenPatchesDir" type="button">${ico("wrench")}<span>${this.esc(this.t("set_open_patches"))}</span></button>
            </div>`;
        } else if (this.enginesSubTab === "switch") {
          const emuDirs = s.EmulatorDirectories || [];
          subHtml = `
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
                  <div class="ver-boxes" data-tip="${this.esc(tr("tip_fw_version", "Firmware version XX.X.X"))}">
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
                <div class="st-slider-card"><div class="st-slider-head"><label class="hv-field-label">${this.esc(this.t("set_comp_lvl"))}</label><strong class="st-slider-val tabular" id="valComp">${s.CompressionLevel || 19}</strong></div><div class="st-range-wrap"><input class="storm-range st-range" type="range" min="1" max="22" data-sk="CompressionLevel" value="${s.CompressionLevel || 19}"/><div class="st-range-ticks" aria-hidden="true"><i class="is-major"></i><i></i><i></i><i></i><i class="is-major"></i><i></i><i></i><i></i><i class="is-major"></i></div></div></div>
                <div class="setting-row"><label>${this.esc(this.t("set_build_mode"))}</label>
                  <select class="storm-select" data-sk="MultiContentBuildMode" style="width:155px">
                    <option value="Smart" ${s.MultiContentBuildMode === "Smart" ? "selected" : ""}>${this.esc(this.t("build_mode_smart"))}</option>
                    <option value="MultiContent" ${s.MultiContentBuildMode === "MultiContent" ? "selected" : ""}>${this.esc(this.t("build_mode_multi"))}</option>
                    <option value="HardPatch" ${s.MultiContentBuildMode === "HardPatch" ? "selected" : ""}>${this.esc(this.t("build_mode_hardpatch"))}</option>
                  </select>
                </div>
                <div class="setting-row"><label>${this.esc(this.t("set_keygen"))}</label><input class="storm-input tabular" type="number" min="1" max="25" data-sk="KeyGeneration" value="${s.KeyGeneration || 19}" style="width:90px"/></div>
                <div class="setting-row"><label>${this.esc(this.t("set_rsv_val"))}</label>
                  <select class="storm-select" id="RsvCapCombo" data-sk="RsvCap" style="width:225px">
                    ${RSV_PRESETS.map(([val, lbl]) => {
                      const text = val === 65796 ? `FW 1.0 (65796 - ${this.t("set_rsv_disable")})` : lbl;
                      return `<option value="${val}" ${Number(s.RsvCap || 268435656) === val ? "selected" : ""}>${this.esc(text)}</option>`;
                    }).join("")}
                    ${!RSV_PRESETS.some(([val]) => val === Number(s.RsvCap || 268435656)) ? `<option value="${Number(s.RsvCap)}" selected>${this.esc(tr("lbl_custom", "Custom"))} (${Number(s.RsvCap)})</option>` : ""}
                  </select>
                </div>
              </div>
              <div class="field-block"><label class="field-label">${this.esc(this.t("set_keep_langs"))}</label><input class="storm-input" id="setKeepLangs" value="${this.esc((s.KeepLanguages || []).join(","))}" placeholder="en,ru"/></div>
            </div>
            <div class="setting-section desktop-only">
              <h4>${ico("folder")}<span>${this.esc(this.t("set_emu_dirs"))} (${emuDirs.length})</span></h4>
              <div style="display:flex;gap:8px;flex-wrap:wrap">
                <button class="btn-3d btn-sm btn-emerald" id="btnDetectEmu" type="button">${ico("search")}<span>${this.esc(this.t("set_emu_detect"))}</span></button>
                <button class="btn-3d btn-sm btn-primary" id="btnSyncKeys" type="button">${ico("refresh")}<span>${this.esc(this.t("set_sync_keys"))}</span></button>
              </div>
              <div class="mono" style="font-size:11px;color:var(--muted)">${emuDirs.map((d) => this.esc(d)).join("<br/>") || "-"}</div>
            </div>
            <div class="setting-section">
              <div class="hyp-switch-grid">
                ${sw("TrimXci", "set_trim_xci")}
                ${sw("RemoveTitlerights", "set_titlerights")}
                ${sw("SplitFat32", "set_fat32")}
                ${sw("SolidCompression", "set_solid")}
                ${sw("RemoveDeltaNca", "set_delta")}
                ${sw("UnpackStitched", "set_unpack_stitched")}
                ${sw("OptimizeModAssets", "set_opt_mods")}
                ${sw("AutoInject60fpsPatches", "set_60fps")}
                ${sw("EnableRsvCap", "set_rsv_cap")}
                ${sw("DeleteSourceOnSuccess", "lbl_del_src")}
              </div>
            </div>`;
        } else if (this.enginesSubTab === "switch2") {
          subHtml = `
            <div class="setting-section">
              <div style="display:flex;align-items:center;gap:8px">
                <span class="badge ${ks.switch2Valid ? "ok" : "err"}">${this.esc(ks.switch2Valid ? tr("lbl_switch2_ok", "Switch 2 ready") : this.t("keys_missing"))}</span>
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
                <div class="st-slider-card"><div class="st-slider-head"><label class="hv-field-label">${this.esc(this.t("set_s2_comp_lvl"))}</label><strong class="st-slider-val tabular" id="valS2Comp">${s.Switch2CompressionLevel || 18}</strong></div><div class="st-range-wrap"><input class="storm-range st-range" type="range" min="1" max="22" data-sk="Switch2CompressionLevel" value="${s.Switch2CompressionLevel || 18}"/><div class="st-range-ticks" aria-hidden="true"><i class="is-major"></i><i></i><i></i><i></i><i class="is-major"></i><i></i><i></i><i></i><i class="is-major"></i></div></div></div>
                <div class="setting-row"><label>${this.esc(this.t("set_s2_blk"))}</label><input class="storm-input tabular" type="number" min="1" max="16" data-sk="Switch2BlockSizeMb" value="${s.Switch2BlockSizeMb || 1}" style="width:90px"/></div>
                <div class="setting-row"><label>${this.esc(this.t("set_s2_thr"))}</label><input class="storm-input tabular" type="number" min="1" max="16" data-sk="Switch2Threads" value="${s.Switch2Threads || 4}" style="width:90px"/></div>
              </div>
              <div style="display:flex;gap:8px;flex-wrap:wrap">
                <button class="btn-3d btn-emerald" id="btnScanS2" type="button">${ico("search")}<span>${this.esc(this.t("set_s2_scan"))}</span></button>
                <button class="btn-3d btn-primary" id="btnAutoDetectS2Keys" type="button">${ico("key")}<span>${this.esc(this.t("set_auto_detect_s2"))}</span></button>
                <button class="btn-3d btn-ghost desktop-only" id="btnPatchEmuExe" type="button">${ico("wrench")}<span>${this.esc(this.t("set_patch_emu_exe"))}</span></button>
                <button class="btn-3d btn-ghost desktop-only" id="btnRestoreEmuBak" type="button">${ico("refresh")}<span>${this.esc(this.t("set_restore_emu_bak"))}</span></button>
              </div>
            </div>
            <div class="setting-section">
              <div class="hyp-switch-grid">
                ${sw("Switch2BlockCompression", "set_s2_comp")}
                ${sw("Switch2SmartShrink", "set_s2_shrink")}
                ${sw("Switch2AutoStitchMultiContent", "set_s2_stitch")}
                ${sw("Switch2HardPatchRomfs", "set_s2_hp")}
                ${sw("Switch2ZstdRomfs", "set_s2_zstd_rfs")}
                ${sw("Switch2AutoInjectMods", "set_s2_inject_mods")}
                ${sw("Switch2DlcUnlocker", "set_s2_dlc")}
                ${sw("Switch2StripPersonalizedTickets", "set_s2_strip")}
                ${sw("Switch2PatchMinRequiredOs", "set_s2_minos")}
                ${sw("Switch2VerifyIntegrityAfterBuild", "set_s2_verify")}
                ${sw("Switch2DeleteSourceOnSuccess", "lbl_del_src")}
              </div>
            </div>`;
        } else if (this.enginesSubTab === "3ds") {
          subHtml = `
            <div class="setting-section">
              <div style="display:flex;align-items:center;gap:8px;flex-wrap:wrap">
                <span class="badge ${ks.threeDsValid ? "ok" : "err"}">${this.esc(ks.threeDsValid ? this.t("set_3ds_keys_ok") : this.t("set_3ds_keys_miss"))}</span>
                <span style="font-size:11.5px;color:var(--muted)" class="mono">${this.esc(ks.threeDsSummary || "")}</span>
              </div>
              ${pathRow("KeysPath3ds", "boot9.bin / seeddb.bin / aes_keys.txt", "keys_3ds", true)}
              ${pathRow("OutputFolder3ds", this.t("set_3ds_out"), "output_3ds", false)}
              <div class="setting-row"><label>${this.esc(this.t("set_3ds_fmt"))}</label>
                <select class="storm-select" data-sk="DefaultFormat3ds" style="width:150px">
                  ${["zcci", "zcxi", "zcia", "bcci", "bcxi", "bcia", "cci", "cia", "3dsx"].map((f) => `<option value="${f}" ${(s.DefaultFormat3ds || "zcci") === f ? "selected" : ""}>${f.toUpperCase()}</option>`).join("")}
                </select>
              </div>
              <div class="hyp-switch-grid">
                ${sw("HardPatch3ds", "set_3ds_hp")}
              </div>
            </div>
            <div class="setting-section">
              <h4>${ico("watch")}<span>${this.esc(this.t("set_watch_hdr"))} (3DS)</span></h4>
              <div class="hyp-switch-grid">
                ${sw("EnableWatchFolder3ds", "set_enable_watch")}
              </div>
              ${pathRow("WatchFolder3ds", this.t("set_watch_3ds"), "watch_3ds", false)}
              <div class="settings-grid">
                <div class="setting-row"><label>${this.esc(this.t("set_watch_action"))}</label>
                  <select class="storm-select" data-sk="WatchFolderAction3ds" style="width:165px">
                    ${["convert", "compress", "pack", "unpack", "multi", "verify"].map((a) => `<option value="${a}" ${(s.WatchFolderAction3ds || "convert") === a ? "selected" : ""}>${this.esc(tr("watch_act_" + a, a))}</option>`).join("")}
                  </select>
                </div>
                <div class="setting-row"><label>${this.esc(this.t("set_watch_fmt"))}</label>
                  <select class="storm-select" data-sk="WatchFolderFormat3ds" style="width:120px">
                    ${["zcci", "zcxi", "zcia", "bcci", "bcxi", "bcia", "cci", "cia"].map((f) => `<option value="${f}" ${(s.WatchFolderFormat3ds || "zcci") === f ? "selected" : ""}>${f.toUpperCase()}</option>`).join("")}
                  </select>
                </div>
              </div>
            </div>`;
        }
        body.innerHTML = `
          <div class="seg-subtabs" role="tablist" id="enginesSubTabs">
            ${subTabs.map(([id, label, ic]) => `<button class="seg-subtab ${this.enginesSubTab === id ? "active" : ""}" role="tab" aria-selected="${this.enginesSubTab === id ? "true" : "false"}" data-esub="${id}" type="button">${ico(ic)}<span>${this.esc(label)}</span></button>`).join("")}
          </div>
          ${subHtml}`;
        body.querySelectorAll("[data-esub]").forEach((b) => {
          b.onclick = () => { this.enginesSubTab = b.dataset.esub; this.renderSettingsTab(); };
        });
        if (this.enginesSubTab === "general") {
          const cRng = body.querySelector('[data-sk="ConcurrentTasks"]');
          if (cRng) cRng.oninput = (e) => { body.querySelector("#valConc").textContent = e.target.value; };
          const kRng = body.querySelector('[data-sk="UsedCores"]');
          if (kRng) kRng.oninput = (e) => { body.querySelector("#valCores").textContent = e.target.value; };
          body.querySelector("#btnPurgeTmp").onclick = async () => { const r = await this.ipc("purge_temp"); this.toast("ok", `${this.t("set_purge_tmp")}: ${(r.data && r.data.removed) || 0}`); };
          body.querySelector("#btnClearCovers").onclick = async () => { await this.ipc("clear_covers_cache"); this.toast("ok", this.t("btn_done")); };
          body.querySelector("#btnOpenCoversDir").onclick = async () => { const r = await this.ipc("open_covers_folder", {}); if (!r.ok) this.toast("err", r.error || "Error"); };
          body.querySelector("#btnOpenLogsDir").onclick = async () => { const r = await this.ipc("open_logs_folder", {}); if (!r.ok) this.toast("err", r.error || "Error"); };
          body.querySelector("#btnOpenPatchesDir").onclick = async () => { const r = await this.ipc("open_patches_folder", {}); if (!r.ok) this.toast("err", r.error || "Error"); };
        } else if (this.enginesSubTab === "switch") {
          const cmp = body.querySelector('[data-sk="CompressionLevel"]');
          if (cmp) cmp.oninput = (e) => { body.querySelector("#valComp").textContent = e.target.value; };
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
          const kl = body.querySelector("#setKeepLangs");
          if (kl) kl.onchange = (e) => { s.KeepLanguages = e.target.value.split(",").map((x) => x.trim()).filter(Boolean); };
          body.querySelector("#btnDetectEmu").onclick = async () => {
            const r = await this.ipc("detect_emulators");
            this.toast("ok", `${this.t("set_emu_found")}: ${(r.data && r.data.found && r.data.found.length) || 0}`);
          };
          body.querySelector("#btnSyncKeys").onclick = async () => {
            const r = await this.ipc("sync_keys_to_emulators");
            this.toast(r.ok ? "ok" : "warn", r.ok ? `${this.t("set_keys_synced")}: ${r.data.synced}` : r.error);
          };
        } else if (this.enginesSubTab === "switch2") {
          const s2c = body.querySelector('[data-sk="Switch2CompressionLevel"]');
          if (s2c) s2c.oninput = (e) => { body.querySelector("#valS2Comp").textContent = e.target.value; };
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
          const patchBtn = body.querySelector("#btnPatchEmuExe");
          if (patchBtn) patchBtn.onclick = () => { this._pendingPickMode = "emu_exe"; this.ipc("pick_files", { mode: "emu_exe" }); };
          const restoreBtn = body.querySelector("#btnRestoreEmuBak");
          if (restoreBtn) restoreBtn.onclick = () => { this._pendingPickMode = "emu_bak"; this.ipc("pick_files", { mode: "emu_bak" }); };
        }
      } else if (tab === "net") {
        body.innerHTML = `
          <div class="setting-section">
            <h4>${ico("watch")}<span>${this.esc(this.t("set_watch_hdr"))} (Switch)</span></h4>
            <div class="hyp-switch-grid">
              ${sw("EnableWatchFolderSwitch", "set_enable_watch")}
            </div>
            ${pathRow("WatchFolderSwitch", this.t("set_watch_sw"), "watch_switch", false)}
            <div class="settings-grid">
              <div class="setting-row"><label>${this.esc(this.t("set_watch_action"))}</label>
                <select class="storm-select" data-sk="WatchFolderActionSwitch" style="width:165px">
                  ${["convert", "compress", "multi", "pack", "unpack", "verify"].map((a) => `<option value="${a}" ${(s.WatchFolderActionSwitch || "convert") === a ? "selected" : ""}>${this.esc(tr("watch_act_" + a, a))}</option>`).join("")}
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
              <div class="setting-row"><label>${this.esc(this.t("rt_speed_manual_mb"))}</label><input class="storm-input tabular" type="number" step="0.5" min="0" max="10000" data-sk="RuTrackerGlobalSpeedLimitMbPerSec" value="${Number(s.RuTrackerGlobalSpeedLimitMbPerSec || 0)}" style="width:90px"/></div>
              <div class="setting-row"><label>${this.esc(this.t("rt_speed_reserve"))}</label><input class="storm-input tabular" type="number" step="0.5" min="0" data-sk="RuTrackerReserveMbps" value="${s.RuTrackerReserveMbps || 2}" style="width:90px"/></div>
              <div class="setting-row"><label>${this.esc(this.t("rt_max_dl"))}</label><input class="storm-input tabular" type="number" min="0" data-sk="RuTrackerMaxDownloadMbps" value="${s.RuTrackerMaxDownloadMbps || 0}" style="width:90px"/></div>
              <div class="setting-row"><label>${this.esc(this.t("rt_max_ul"))}</label><input class="storm-input tabular" type="number" min="0" data-sk="RuTrackerMaxUploadMbps" value="${s.RuTrackerMaxUploadMbps || 0}" style="width:90px"/></div>
              <div class="setting-row"><label>${this.esc(this.t("rt_max_conc_dl"))}</label><input class="storm-input tabular" type="number" min="1" max="16" data-sk="RuTrackerMaxConcurrentDownloads" value="${s.RuTrackerMaxConcurrentDownloads || 4}" style="width:90px"/></div>
              <div class="setting-row"><label>${this.esc(this.t("rt_max_conc_build"))}</label><input class="storm-input tabular" type="number" min="1" max="8" data-sk="RuTrackerMaxConcurrentBuilds" value="${s.RuTrackerMaxConcurrentBuilds || 2}" style="width:90px"/></div>
            </div>
            <div class="hyp-switch-grid">
              ${sw("RuTrackerUseDoh", "rt_access_doh")}
              ${sw("RuTrackerAutoBuildTask", "rt_auto_build")}
              ${sw("RuTrackerAutoSeed", "rt_auto_seed")}
              ${sw("RuTrackerDeleteSourceOnSuccess", "lbl_del_src")}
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
          body.appendChild(clone);
          const vEl = clone.querySelector('[data-about-slot="version"]');
          if (vEl) { vEl.id = "aboutVersion"; vEl.textContent = String(this.state.version || APP_VERSION).replace(/^[vV]/, ""); }
          const liveGrid = clone.querySelector('[data-about-slot="sys"]');
          if (liveGrid) liveGrid.id = "aboutSysCard";
          if (liveGrid) {
            liveGrid.innerHTML = `
              <div class="about-sys-tile hv-facet-field"><span class="hv-field-label">${this.esc(this.t("about_ver"))}</span><strong>${this.esc(this.state.version || APP_VERSION)}</strong></div>
              <div class="about-sys-tile hv-facet-field"><span class="hv-field-label">${this.esc(this.t("about_design"))}</span><strong><span class="monolith-badge storm-design-badge" data-design-system="STORM PRISM">${ico("spark")}<span>STORM PRISM</span></span></strong></div>
              <div class="about-sys-tile hv-facet-field"><span class="hv-field-label">${this.esc(this.t("about_os"))}</span><strong>${this.esc((tel.os || "windows") + " / " + (tel.arch || "x86_64"))}</strong></div>
              <div class="about-sys-tile hv-facet-field"><span class="hv-field-label">${this.esc(this.t("about_core"))}</span><strong>${this.esc(this.t("about_core_val"))}</strong></div>
              <div class="about-sys-tile hv-facet-field"><span class="hv-field-label">${this.esc(this.t("about_mode"))}</span><strong>${this.esc(tel.isPortable ? this.t("mode_portable") : this.t("mode_installed"))}</strong></div>
              <div class="about-sys-tile hv-facet-field"><span class="hv-field-label">${this.esc(this.t("about_hw"))}</span><strong>${this.esc((tel.rssMb ? tel.rssMb.toFixed(1) + " MB" : "-") + " / " + (tel.threads || 4))}</strong></div>
              <div class="about-sys-tile hv-facet-field"><span class="hv-field-label">${this.esc(this.t("about_keys"))}</span><strong>${this.esc(keyTxt)}</strong></div>
            `;
          }
          const cu = clone.querySelector('[data-about-slot="upd"]'); if (cu) cu.id = "btnCheckUpdatesAbout";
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
      if (typeof s.SelectedSettingsTab === "number") {
        if (SETTINGS_TABS[s.SelectedSettingsTab]) {
          this.settingsTab = SETTINGS_TABS[s.SelectedSettingsTab];
        } else if (s.SelectedSettingsTab === 5) {
          this.settingsTab = "net";
        } else if (s.SelectedSettingsTab === 6) {
          this.settingsTab = "about";
        } else {
          this.settingsTab = "engines";
        }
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
        this.closeSettingsModal();
      } else {
        this.toast("err", res.error || "Save failed");
      }
    },

    // ==================== CANONICAL 560PX UPDATE MODAL ====================
    closeUpdateModal() {
      const m = document.getElementById("updateModal");
      const card = document.getElementById("updateCard");
      if (card && window.StormUI && window.StormUI.focusTrap) window.StormUI.focusTrap.detach(card);
      if (m) m.classList.add("hidden");
      if (window.StormUI && window.StormUI.escStack) window.StormUI.escStack.pop("updateModal");
      this.syncWinMaxBtnRect();
    },

    openExitConfirmModal() {
      const m = document.getElementById("exitConfirmModal");
      const card = document.getElementById("exitCard");
      if (!m) return;
      this.resetModalProportional(card);
      m.classList.remove("hidden");
      if (card && window.StormUI && window.StormUI.focusTrap) window.StormUI.focusTrap.attach(card);
      if (window.StormUI && window.StormUI.escStack) window.StormUI.escStack.push("exitConfirmModal", () => this.closeExitConfirmModal());
      this.syncWinMaxBtnRect();
    },

    closeExitConfirmModal() {
      const m = document.getElementById("exitConfirmModal");
      const card = document.getElementById("exitCard");
      if (card && window.StormUI && window.StormUI.focusTrap) window.StormUI.focusTrap.detach(card);
      if (m) m.classList.add("hidden");
      if (window.StormUI && window.StormUI.escStack) window.StormUI.escStack.pop("exitConfirmModal");
      this.syncWinMaxBtnRect();
    },

    openUpdateModal(info) {
      if (!info) return;
      this.state.lastUpdate = info;
      this.resetModalProportional(document.getElementById("updateCard"));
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
      document.getElementById("btnUpdLater").onclick = () => this.closeUpdateModal();
      document.getElementById("btnUpdSkip").onclick = async () => {
        await this.ipc("skip_app_update", { version: info.latest_version });
        this.closeUpdateModal();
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
      const card = document.getElementById("updateCard");
      if (card && window.StormUI && window.StormUI.focusTrap) window.StormUI.focusTrap.attach(card);
      if (window.StormUI && window.StormUI.escStack) window.StormUI.escStack.push("updateModal", () => this.closeUpdateModal());
      this.syncWinMaxBtnRect();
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
      if (payload.mode === "catalog_folder") {
        const pickedDir = paths[0];
        const b = window.StormUI.openModal(
          this.t("cat_add_mode_title"),
          `<div style="display:flex;flex-direction:column;gap:10px">
            <div class="mono" style="font-size:11.6px;color:var(--muted);word-break:break-all">${this.esc(pickedDir)}</div>
            <div style="font-size:12.4px">${this.esc(this.t("cat_add_only_this_desc"))}</div>
            <div style="font-size:12.4px;color:var(--muted)">${this.esc(this.t("cat_add_recursive_desc"))}</div>
          </div>`,
          "modal-sm",
          `<button class="btn-3d btn-primary" id="cfModeSingle" type="button">${this.esc(this.t("cat_add_only_this"))}</button>
           <button class="btn-3d btn-emerald" id="cfModeRec" type="button">${this.esc(this.t("cat_add_recursive"))}</button>
           <button class="btn-3d btn-ghost" id="cfModeCancel" type="button">${this.esc(this.t("btn_cancel"))}</button>`,
          "folder"
        );
        document.getElementById("cfModeSingle").onclick = async () => {
          window.StormModals.closeModal();
          await this.ipc("add_catalog_folder", { folder: pickedDir, recursive: false });
        };
        document.getElementById("cfModeRec").onclick = async () => {
          window.StormModals.closeModal();
          await this.ipc("add_catalog_folder", { folder: pickedDir, recursive: true });
        };
        document.getElementById("cfModeCancel").onclick = window.StormModals.closeModal;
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
      const tb = document.getElementById("titlebar");
      const tbRect = tb ? tb.getBoundingClientRect() : null;
      const ratio = tbRect && tbRect.width > 0 ? (window.innerWidth / tbRect.width) : 1;
      const effZoom = Math.abs(ratio - 1) > 0.015 ? ratio : 1;
      const dpr = window.devicePixelRatio || 1;
      const k = effZoom * dpr;
      const cx = Number(payload.x || 0) / k;
      const cy = Number(payload.y || 0) / k;
      const hit = (Number.isFinite(cx) && Number.isFinite(cy)) ? document.elementFromPoint(cx, cy) : null;
      const roleEl = hit && hit.closest ? hit.closest("[data-drop-role]") : null;
      const role = roleEl ? roleEl.dataset.dropRole : "";
      const first = String(paths[0] || "");
      if (role === "icon_file" || role === "audio_file") {
        const exts = role === "icon_file" ? ["png", "jpg", "jpeg", "webp", "bmp"] : ["wav", "bcwav"];
        const ext = first.includes(".") ? first.split(".").pop().toLowerCase() : "";
        if (!exts.includes(ext)) {
          this.toast("warn", `.${exts.join(", .")}`);
          return;
        }
        const targetId = roleEl.dataset.targetInput;
        const inp = (targetId ? document.getElementById(targetId) : null) || (("value" in roleEl) ? roleEl : null);
        if (inp && ("value" in inp)) {
          inp.value = first;
          inp.dispatchEvent(new Event("input", { bubbles: true }));
          inp.dispatchEvent(new Event("change", { bubbles: true }));
          this.toast("ok", first.split(/[\\/]/).pop() || first);
          return;
        }
      }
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
      const label = `${fIdx}/${fTot} | ${pct}%${total > 0 ? ` (${fmtBytes(copied)} / ${fmtBytes(total)})` : ""}`;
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
            const prevTasksSig = this._tasksSig || "";
            const prevCatSig = this._catSig || "";
            const prevHistSig = this._histSig || "";
            const nextTasksSig = (payload.tasks || []).map((t) => `${t.id}:${t.status}:${Math.round(t.progress || 0)}:${t.build_mode}:${t.output_size}:${t.target_format}:${t.output_path}:${t.delete_source}:${(t.mod_paths || []).length}:${t.title_en}:${t.title_ru}:${t.verify_ok}:${t.verify_detail}`).join("|");
            const nextCatSig = (payload.catalog || []).map((c) => `${c.title_id}:${c.version_code}:${c.latest_version_code}:${c.is_outdated}:${c.available_update_version}:${c.update_skipped}:${c.display_version}:${c.latest_version}:${c.title_en}:${c.title_ru}:${c.icon_url}:${c.path}`).join("|");
            const nextHistSig = (payload.history || []).map((h) => `${h.id}:${h.status}`).join("|");
            const themeChanged = ps.AppTheme !== ns.AppTheme || ps.AccentColorTheme !== ns.AccentColorTheme || ps.AppFont !== ns.AppFont || ps.Language !== ns.Language || ps.UiScale !== ns.UiScale || ps.SidebarCollapsed !== ns.SidebarCollapsed || ps.SidebarWidth !== ns.SidebarWidth || ps.NavStructure !== ns.NavStructure || ps.IconPack !== ns.IconPack || ps.LayoutView !== ns.LayoutView || ps.IconOnlyNav !== ns.IconOnlyNav || ps.ReducedMotion !== ns.ReducedMotion;
            this.state = payload;
            this._tasksSig = nextTasksSig;
            this._catSig = nextCatSig;
            this._histSig = nextHistSig;
            if (themeChanged) this.applyTheme();
            this.refreshStatus();
            if (this.activePage === "tasks" && (nextTasksSig !== prevTasksSig || themeChanged)) this.renderTasks();
            if (this.activePage === "catalog" && (nextCatSig !== prevCatSig || themeChanged)) this.renderCatalog();
            if (this.activePage === "history" && (nextHistSig !== prevHistSig || themeChanged)) this.renderHistory();
            if (payload.transfers) window.StormModals.updateTransfers(payload.transfers);
          } else if (event === "toast" && payload) {
            if (payload.kind === "__TRANSFERS__") {
              window.StormModals.updateTransfers(JSON.parse(payload.text || "[]"));
            } else if (payload.kind === "__CATALOG_SCAN_PROGRESS__") {
              const pr = JSON.parse(payload.text || "{}");
              const bar = document.getElementById("catCheckBar");
              const fill = document.getElementById("catCheckFill");
              const txt = document.getElementById("catCheckText");
              const btnScan = document.getElementById("btnRescanCatalog");
              const pct = Math.max(0, Math.min(100, Number(pr.pct || 0)));
              const phase = String(pr.phase || "");
              if (phase === "done") {
                if (bar) bar.classList.add("hidden");
                if (btnScan) btnScan.disabled = false;
                if (fill) fill.style.width = "100%";
              } else {
                if (bar) bar.classList.remove("hidden");
                if (btnScan && !phase.startsWith("titledb:")) btnScan.disabled = true;
                if (fill) fill.style.width = `${pct}%`;
                if (txt) {
                  txt.textContent = phase.startsWith("titledb:")
                    ? `TitleDB (${phase.slice(8)}): ${pct}%`
                    : `${this.t("cat_checking")}: ${pr.done || 0} / ${pr.total || 0} (${pct}%)`;
                }
              }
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
            this.openExitConfirmModal();
          } else if (event === "action" && payload) {
            const bridge = window.StormAndroid || window.AndroidBridge;
            if (bridge && typeof bridge.onAction === "function") {
              bridge.onAction(JSON.stringify(payload));
            }
          }
        } catch (err) { console.debug("SSE event parse error", err); }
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
          if (!collapsed) {
            this.state.settings.IconOnlyNav = false;
            document.body.removeAttribute("data-icon-only");
            document.body.classList.remove("icon-only-nav");
          }
          this.ipc("save_settings", this.state.settings);
          this.syncWinMaxBtnRect();
        }
      };
      const sbResizer = document.getElementById("sidebarResizer");
      if (sbResizer) {
        const persistSidebarWidth = (w) => {
          const clamped = this.applySidebarWidth(w);
          try { localStorage.setItem("storm_sb_sidebar_width", String(clamped)); } catch (err) { console.debug("localStorage sidebar width save failed", err); }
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
          const moved = Math.abs(finalW - dragState.startW) >= 1;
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
          } catch (err) { console.debug("sidebar releasePointerCapture failed", err); }
          if (moved) persistSidebarWidth(finalW);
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
          try { sbResizer.setPointerCapture(e.pointerId); } catch (err) { console.debug("sidebar setPointerCapture failed", err); }
          window.addEventListener("pointermove", onPointerMove);
          window.addEventListener("pointerup", finishDrag);
          window.addEventListener("pointercancel", finishDrag);
          sbResizer.addEventListener("lostpointercapture", finishDrag);
          e.preventDefault();
        });
        sbResizer.addEventListener("dblclick", (e) => {
          e.preventDefault();
          persistSidebarWidth(224);
        });
        sbResizer.addEventListener("keydown", (e) => {
          const isRtl = document.documentElement.dir === "rtl";
          const cur = Number(sbResizer.getAttribute("aria-valuenow")) || (this.state && this.state.settings && this.state.settings.SidebarWidth) || 224;
          if (e.key === "ArrowLeft" || e.key === "ArrowRight") {
            e.preventDefault();
            const step = (e.key === "ArrowRight" ? 1 : -1) * (isRtl ? -16 : 16);
            persistSidebarWidth(cur + step);
          } else if (e.key === "Home") {
            e.preventDefault();
            persistSidebarWidth(224);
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

      // Win11 Snap Layout, Native Maximize & Drag Overlay State Hooks (DEF-014 / DEF-015)
      window.__stormWindowState = (isMax) => {
        const btn = document.getElementById("btnWinMax");
        if (!btn) return;
        btn.innerHTML = ico(isMax ? "win_restore" : "win_max");
        const lbl = isMax ? (this.t("tip_restore") !== "tip_restore" ? this.t("tip_restore") : "Restore") : this.t("tip_maximize");
        btn.setAttribute("aria-label", lbl);
        btn.setAttribute("data-tip", lbl);
        this.syncWinMaxBtnRect();
      };
      window.__stormSnapMaxState = (state) => {
        const btn = document.getElementById("btnWinMax");
        if (!btn) return;
        btn.classList.toggle("snap-hover", state === "hover");
        btn.classList.toggle("snap-active", state === "active");
      };
      window.__stormDragOverlay = (show) => {
        const ov = document.getElementById("dragOverlay");
        if (ov) ov.classList.toggle("hidden", !show);
        this.syncWinMaxBtnRect();
      };
      window.__stormOnLowMemory = () => {
        this._libRenderedItems = [];
        this._libCatByTid = null;
        this._libCatByName = null;
        if (this.activePage !== "library") {
          const grid = document.getElementById("libGrid");
          if (grid) grid.innerHTML = "";
        }
        if (this.eventLogs.length > 50) {
          this.eventLogs = this.eventLogs.slice(0, 50);
          this.renderEventLog();
        }
      };

      // Unified Android Back Button -> pops LIFO Esc stack, closes drawer, returns to tasks before backgrounding (P1-007)
      window.__stormOnBack = () => {
        if (window.StormUI && window.StormUI.escStack && window.StormUI.escStack.closeTop()) return "handled";
        if (this.isMobileViewport() && this.mobileDrawerOpen) {
          this.mobileDrawerOpen = false;
          this.applyTheme();
          return "handled";
        }
        if (this.activePage !== "tasks") {
          this.switchPage("tasks");
          return "handled";
        }
        return "root";
      };

      const btnCmdK = document.getElementById("btnCmdK");
      if (btnCmdK) btnCmdK.onclick = () => this.openCommandPalette();
      const btnCmdKClose = document.getElementById("btnCmdKClose");
      if (btnCmdKClose) btnCmdKClose.onclick = () => this.closeCommandPalette();
      const cmdkInput = document.getElementById("cmdkInput");
      if (cmdkInput) {
        cmdkInput.addEventListener("input", () => {
          this._cmdkSel = 0;
          this.renderCommandPalette(cmdkInput.value);
        });
        cmdkInput.addEventListener("keydown", (e) => {
          const list = document.getElementById("cmdkList");
          const items = this._cmdkItems || [];
          if (!items.length) return;
          if (e.key === "ArrowDown") {
            e.preventDefault();
            this._cmdkSel = (this._cmdkSel + 1) % items.length;
            if (list) list.querySelectorAll(".cmdk-item").forEach((el, i) => {
              el.classList.toggle("active", i === this._cmdkSel);
              if (i === this._cmdkSel) el.scrollIntoView({ block: "nearest" });
            });
          } else if (e.key === "ArrowUp") {
            e.preventDefault();
            this._cmdkSel = (this._cmdkSel - 1 + items.length) % items.length;
            if (list) list.querySelectorAll(".cmdk-item").forEach((el, i) => {
              el.classList.toggle("active", i === this._cmdkSel);
              if (i === this._cmdkSel) el.scrollIntoView({ block: "nearest" });
            });
          } else if (e.key === "Enter") {
            e.preventDefault();
            const chosen = items[this._cmdkSel] || items[0];
            if (chosen && typeof chosen.run === "function") {
              this.closeCommandPalette();
              chosen.run();
            }
          }
        });
      }
      const cmdkBd = document.getElementById("cmdkBackdrop");
      if (cmdkBd) {
        let downOnCmdk = false;
        cmdkBd.addEventListener("pointerdown", (e) => { downOnCmdk = (e.target === cmdkBd); });
        cmdkBd.addEventListener("click", (e) => { if (downOnCmdk && e.target === cmdkBd) this.closeCommandPalette(); downOnCmdk = false; });
      }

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
      const navTools = document.getElementById("navTools");
      if (navTools) navTools.onclick = (e) => this.openToolsHub(e.currentTarget);
      document.getElementById("navOpenSettings").onclick = () => {
        if (this.isMobileViewport()) {
          this.mobileDrawerOpen = false;
          this.applyTheme();
        }
        this.openSettingsModal();
      };
      document.querySelectorAll("#mobBottomNav [data-mob-nav]").forEach((b) => {
        b.onclick = (e) => {
          const target = b.dataset.mobNav;
          if (target === "tools") this.openToolsHub(e.currentTarget);
          else if (target === "settings") this.openSettingsModal();
          else this.switchPage(target);
        };
      });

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
        const emptyMsg = document.documentElement.classList.contains("is-android") ? this.t("empty_tasks_android") : this.t("empty_tasks");
        if (await window.StormUI.confirm(this.t("btn_clear"), emptyMsg, this.t("btn_clear"), true)) {
          this.ipc("clear_tasks");
        }
      };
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
      document.getElementById("taskSearch").oninput = debounce(() => this.renderTasks(), 120);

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
      if (bpRes) {
        const pane = document.getElementById("taskBottomPane");
        const setPaneH = (val, persist) => {
          const h = Math.round(Math.max(110, Math.min(480, val)));
          if (pane) pane.style.height = h + "px";
          bpRes.setAttribute("aria-valuenow", String(h));
          bpRes.setAttribute("data-dim", `${h} px`);
          if (persist && this.state && this.state.settings) {
            this.state.settings.LogPanelHeight = h;
            this.ipc("save_settings", this.state.settings);
          }
          return h;
        };
        bpRes.addEventListener("pointerdown", (e) => {
          e.preventDefault();
          const startY = e.clientY;
          const startH = pane ? pane.getBoundingClientRect().height : 190;
          bpRes.classList.add("is-dragging");
          try { bpRes.setPointerCapture(e.pointerId); } catch (err) { console.debug("bpResize pointerCapture failed", err); }
          const onMove = (ev) => { setPaneH(startH + (startY - ev.clientY), false); };
          const onUp = () => {
            bpRes.classList.remove("is-dragging");
            window.removeEventListener("pointermove", onMove);
            window.removeEventListener("pointerup", onUp);
            window.removeEventListener("pointercancel", onUp);
            setPaneH(pane ? pane.getBoundingClientRect().height : 190, true);
          };
          window.addEventListener("pointermove", onMove);
          window.addEventListener("pointerup", onUp);
          window.addEventListener("pointercancel", onUp);
        });
        bpRes.addEventListener("keydown", (e) => {
          const cur = pane ? pane.getBoundingClientRect().height : 190;
          if (e.key === "ArrowUp") { e.preventDefault(); setPaneH(cur + 12, true); }
          else if (e.key === "ArrowDown") { e.preventDefault(); setPaneH(cur - 12, true); }
        });
        bpRes.addEventListener("dblclick", () => setPaneH(190, true));
      }

      // Library (deduplicated: live debounced search + unified #libSysChips, no #btnLibSearch or #libSystem)
      let _libSearchT = 0;
      const libSearchEl = document.getElementById("libSearch");
      if (libSearchEl) {
        libSearchEl.addEventListener("input", () => {
          clearTimeout(_libSearchT);
          _libSearchT = setTimeout(() => this.queryLibrary(1), 220);
        });
        libSearchEl.addEventListener("keydown", (e) => {
          if (e.key === "Enter") { clearTimeout(_libSearchT); this.queryLibrary(1); }
        });
      }
      document.getElementById("btnLibReset").onclick = () => {
        this._libFilters = { systems: [], genres: [], devs: [], pubs: [], langs: [] };
        document.getElementById("libRegion").value = "";
        document.getElementById("libSort").value = "az";
        document.getElementById("libSearch").value = "";
        document.getElementById("libPageSize").value = "48";
        ["libRegion", "libSort", "libPageSize"].forEach((id) => {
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
          const reg = document.getElementById("libRegion");
          if (reg) {
            reg.innerHTML = "";
            reg.dataset.ssEnhanced = "";
            const wrap = reg.closest(".storm-select-wrap");
            if (wrap && wrap.parentNode) { wrap.parentNode.insertBefore(reg, wrap); wrap.remove(); }
          }
          this.toast("ok", `${this.t("lib_db_refreshed")}: ${r.data.systems || 19} / ${r.data.totalGames || 0} (RT: ${r.data.ruTrackerTopics || 0})`);
          await this.initAndQueryLibrary();
        } else {
          this.toast("err", r.error || "Error");
        }
      };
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
                <label class="check-row grow" data-tip="${this.esc(isRec ? this.t("cat_add_recursive_desc") : this.t("cat_add_only_this_desc"))}"><input class="storm-check" type="checkbox" data-recf="${this.esc(d)}" ${isRec ? "checked" : ""}/><span class="mono" style="font-size:11.6px;overflow:hidden;text-overflow:ellipsis">${this.esc(d)}</span></label>
                <span class="badge ${isRec ? "info" : "ok"}">${this.esc(isRec ? this.t("cat_recursive") : this.t("cat_only_this"))}</span>
                <button class="storm-sq-btn storm-sq-xs danger" data-delf="${i}" type="button" data-tip="${this.esc(this.t("btn_delete"))}">${ico("trash")}</button>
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
      document.getElementById("btnSyncTitleDb").onclick = async (ev) => {
        const btn = ev.currentTarget;
        const bar = document.getElementById("catCheckBar");
        const txt = document.getElementById("catCheckText");
        const fill = document.getElementById("catCheckFill");
        if (btn) btn.disabled = true;
        if (bar) bar.classList.remove("hidden");
        if (txt) txt.textContent = "TitleDB: ...";
        if (fill) fill.style.width = "10%";
        try {
          const r = await this.ipc("sync_titledb");
          if (r && r.ok && r.data) {
            const upd = Number(r.data.updated || 0);
            this.toast("ok", `TitleDB: ${r.data.count}${upd > 0 ? ` (+${upd})` : ""}`);
          } else {
            this.toast("err", (r && r.error) || "TitleDB error");
          }
        } finally {
          if (btn) btn.disabled = false;
          if (bar) bar.classList.add("hidden");
        }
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
          entries.length ? entries.map(([tid, sig]) => `<div class="field-row"><span class="mono grow">${this.esc(tid)} | ${this.esc(sig)}</span><button class="btn-3d btn-sm btn-ghost" data-unskip="${this.esc(tid)}" type="button">${this.esc(this.t("btn_reset"))}</button></div>`).join("") : `<div style="color:var(--muted)">0</div>`,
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
      document.querySelectorAll("[data-cplat]").forEach((b) => {
        b.onclick = () => {
          this.catPlatform = b.dataset.cplat;
          document.querySelectorAll("[data-cplat]").forEach((x) => x.classList.toggle("active", x === b));
          this.renderCatalog();
        };
      });
      document.getElementById("catSearch").oninput = debounce(() => this.renderCatalog(), 120);

      document.getElementById("histSearch").oninput = debounce(() => this.renderHistory(), 120);
      document.getElementById("histOpFilter").onchange = () => this.renderHistory();
      document.getElementById("histStFilter").onchange = () => this.renderHistory();
      document.getElementById("btnClearHistory").onclick = async () => {
        if (await window.StormUI.confirm(this.t("btn_clear"), this.t("nav_history"), this.t("btn_clear"), true)) {
          this.ipc("clear_history");
        }
      };

      document.getElementById("btnModalClose").onclick = window.StormModals.closeModal;
      document.getElementById("btnSettingsSave").onclick = () => this.saveSettingsAndClose();
      document.getElementById("btnSettingsClose").onclick = () => this.closeSettingsModal();
      const btnSettingsX = document.getElementById("btnSettingsX");
      if (btnSettingsX) btnSettingsX.onclick = () => this.closeSettingsModal();
      const btnUpdateX = document.getElementById("btnUpdateX");
      if (btnUpdateX) btnUpdateX.onclick = () => this.closeUpdateModal();
      const btnExitX = document.getElementById("btnExitX");
      if (btnExitX) btnExitX.onclick = () => this.closeExitConfirmModal();
      document.getElementById("btnConfirmExit").onclick = () => this.ipc("confirm_exit");
      document.getElementById("btnCancelExit").onclick = () => this.closeExitConfirmModal();

      ["modalBackdrop", "settingsModal", "updateModal", "exitConfirmModal"].forEach((id) => {
        const el = document.getElementById(id);
        let downOnBd = false;
        el.addEventListener("pointerdown", (e) => { downOnBd = (e.target === el); });
        el.addEventListener("click", (e) => {
          if (downOnBd && e.target === el) {
            if (id === "modalBackdrop" && window.StormModals && window.StormModals.closeModal) window.StormModals.closeModal();
            else if (id === "settingsModal") this.closeSettingsModal();
            else if (id === "updateModal") this.closeUpdateModal();
            else if (id === "exitConfirmModal") this.closeExitConfirmModal();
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
          try { g.setPointerCapture(e.pointerId); } catch (err) { console.debug("settings resize pointerCapture failed", err); }
          const onMove = (ev) => {
            sc.classList.add("is-custom-sized");
            if (dir.includes("e")) sc.style.width = Math.max(620, Math.min(window.innerWidth - 16, rect.width + (ev.clientX - sx))) + "px";
            if (dir.includes("w")) sc.style.width = Math.max(620, Math.min(window.innerWidth - 16, rect.width - (ev.clientX - sx))) + "px";
            if (dir.includes("s")) sc.style.height = Math.max(460, Math.min(window.innerHeight - 16, rect.height + (ev.clientY - sy))) + "px";
            if (dir.includes("n")) sc.style.height = Math.max(460, Math.min(window.innerHeight - 16, rect.height - (ev.clientY - sy))) + "px";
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
        if (!e.target.closest("#stormCtxMenu")) this.closeStormCtxMenu();
      });
      document.addEventListener("error", (e) => {
        const el = e.target;
        if (el && el.tagName === "IMG" && el.hasAttribute("data-remove-on-err")) el.remove();
      }, true);
      window.addEventListener("resize", () => this.closeStormCtxMenu(), { passive: true });

      this._isFullscreen = false;
      this._preFullscreenState = null;
      window.__stormFullscreenState = (active) => {
        this._isFullscreen = !!active;
        document.body.classList.toggle("storm-fullscreen", this._isFullscreen);
        this.syncWinMaxBtnRect();
      };
      this.isTypingTarget = (el) => {
        if (!el || el.nodeType !== 1) return false;
        const tag = (el.tagName || "").toUpperCase();
        return tag === "INPUT" || tag === "TEXTAREA" || tag === "SELECT" || !!el.isContentEditable;
      };
      this.toggleFullscreen = () => {
        const isDesktop = !document.documentElement.classList.contains("is-android")
          && !document.documentElement.classList.contains("is-webui");
        if (isDesktop) {
          this.ipc("window_cmd", { action: "fullscreen" });
          return;
        }
        const inDocFs = !!(document.fullscreenElement || document.webkitFullscreenElement);
        if (inDocFs || this._isFullscreen) {
          if (inDocFs && document.exitFullscreen) {
            document.exitFullscreen().catch((err) => { console.debug("exitFullscreen rejected", err); });
          }
          this._isFullscreen = false;
          document.body.classList.remove("storm-fullscreen");
          if (this._preFullscreenState && this.state && this.state.settings) {
            this.state.settings.SidebarCollapsed = this._preFullscreenState.sidebarCollapsed;
            this._preFullscreenState = null;
            this.applyTheme();
          }
        } else {
          this._preFullscreenState = {
            sidebarCollapsed: !!(this.state && this.state.settings && this.state.settings.SidebarCollapsed),
          };
          this._isFullscreen = true;
          document.body.classList.add("storm-fullscreen");
          if (document.documentElement.requestFullscreen) {
            document.documentElement.requestFullscreen().catch((err) => { console.debug("requestFullscreen rejected", err); });
          }
        }
      };
      this.exitFullscreen = () => {
        const isDesktop = !document.documentElement.classList.contains("is-android")
          && !document.documentElement.classList.contains("is-webui");
        if (isDesktop && this._isFullscreen) {
          this.ipc("window_cmd", { action: "exit_fullscreen" });
          return true;
        }
        const inDocFs = !!(document.fullscreenElement || document.webkitFullscreenElement);
        if (inDocFs || this._isFullscreen) {
          if (inDocFs && document.exitFullscreen) document.exitFullscreen().catch((err) => { console.debug("exitFullscreen rejected", err); });
          this._isFullscreen = false;
          document.body.classList.remove("storm-fullscreen");
          if (this._preFullscreenState && this.state && this.state.settings) {
            this.state.settings.SidebarCollapsed = this._preFullscreenState.sidebarCollapsed;
            this._preFullscreenState = null;
            this.applyTheme();
          }
          return true;
        }
        return false;
      };
      document.addEventListener("fullscreenchange", () => {
        const active = !!(document.fullscreenElement || document.webkitFullscreenElement);
        this._isFullscreen = active;
        document.body.classList.toggle("storm-fullscreen", active);
      });
      this.openHotkeyMapModal = () => {
        if (!window.StormUI || !window.StormUI.openModal) return;
        const lang = typeof this.lang === "function" ? this.lang() : "en";
        const fsLabels = {
          ru: "Полноэкранный режим (переключение и восстановление окна)",
          en: "Toggle fullscreen and restore previous window state",
          de: "Vollbild umschalten und Fensterzustand wiederherstellen",
          es: "Alternar pantalla completa y restaurar la ventana",
          fr: "Basculer en plein écran et restaurer la fenêtre",
          it: "Attiva schermo intero e ripristina la finestra",
          "pt-BR": "Alternar tela cheia e restaurar o estado da janela",
          uk: "Повноекранний режим (перемикання та відновлення вікна)",
          be: "Поўнаэкранны рэжым (пераключэнне і аднаўленне акна)",
          ja: "フルスクリーン切替と元のウィンドウ状態の復元",
          "zh": "切换全屏并还原之前的窗口状态",
          ar: "تبديل ملء الشاشة واستعادة حالة النافذة",
          ur: "فل اسکرین ٹوگل کریں اور ونڈو بحال کریں",
          hi: "पूर्ण स्क्रीन टॉगल करें और विंडो स्थिति पुनर्स्थापित करें",
          bn: "ফুলস্ক্রিন টগল করুন এবং উইন্ডো পুনরুদ্ধার করুন",
          vi: "Bật tắt toàn màn hình và khôi phục cửa sổ",
        };
        const rows = [
          ["F11", fsLabels[lang] || fsLabels.en],
          ["Esc", this.t("guide_kb_esc") || "Close modal / exit fullscreen"],
          ["Ctrl+K", this.t("cmdk_title") || "Smart Search / Command Palette"],
          ["Ctrl+F", this.t("guide_kb_find") || "Focus search"],
          ["Ctrl+,", this.t("nav_settings") || "Settings"],
          ["Ctrl+B", this.t("tip_toggle_sidebar") || "Toggle sidebar"],
          ["Ctrl+O", this.t("btn_add_files") || "Add files"],
          ["Ctrl+S", this.t("btn_save") || "Save settings / task parameters"],
          ["Ctrl+1 .. Ctrl+6", this.t("nav_queue") + " / " + this.t("nav_guide") + " / " + this.t("nav_library") + " / " + this.t("nav_catalog") + " / " + this.t("nav_history") + " / " + this.t("nav_tools")],
          ["Ctrl++ / Ctrl+- / Ctrl+0", this.t("set_scale") || "UI scale"],
          ["F1 / ?", this.t("guide_kb_title") || "Keyboard shortcuts"],
          ["F5 / Ctrl+R", this.t("guide_kb_refresh") || "Refresh"],
          ["Delete", this.t("btn_delete") || "Remove selected task"],
        ];
        const html = `<div style="display:grid;gap:6px">${rows.map(([k, desc]) =>
          `<div style="display:flex;align-items:center;justify-content:space-between;gap:12px;padding:7px 10px;border:1px solid var(--border);border-radius:6px;background:var(--surface-2)"><kbd style="font-weight:700;padding:2px 7px;border:1px solid var(--border);border-radius:4px;background:var(--surface-solid)">${this.esc(k)}</kbd><span style="font-size:12px;color:var(--text);text-align:right">${this.esc(desc)}</span></div>`
        ).join("")}</div>`;
        window.StormUI.openModal(
          this.t("guide_kb_title") || "Keyboard shortcuts",
          html,
          "",
          `<button class="btn-3d btn-primary" id="hkMapClose" type="button">${this.esc(this.t("btn_close") || "Close")}</button>`,
          "keyboard"
        );
        const cb = document.getElementById("hkMapClose");
        if (cb) cb.onclick = () => window.StormModals && window.StormModals.closeModal();
      };
      this.stepUiScale = (delta) => {
        if (!this.state || !this.state.settings) return;
        const order = ["90", "100", "110", "125"];
        if (delta === 0) {
          this.state.settings.UiScale = "100";
        } else {
          const cur = order.indexOf(String(this.state.settings.UiScale || "100"));
          const idx = Math.max(0, Math.min(order.length - 1, (cur === -1 ? 1 : cur) + delta));
          this.state.settings.UiScale = order[idx];
        }
        this.applyTheme();
        this.ipc("save_settings", this.state.settings);
      };

      // Law 77 (G-FULL-HOTKEYS-AND-F11-FULLSCREEN): Full RU/EN physical e.code hotkey dispatcher
      document.addEventListener("keydown", (e) => {
        const mod = e.ctrlKey || e.metaKey;
        const code = e.code || "";
        const typing = this.isTypingTarget(e.target) || this.isTypingTarget(document.activeElement);

        if (e.key === "F11" || code === "F11") {
          e.preventDefault();
          this.toggleFullscreen();
          return;
        }
        if (e.key === "Escape" || code === "Escape") {
          if (e._stormEscHandled || e.defaultPrevented) return;
          if (window.StormUI && window.StormUI.escStack && window.StormUI.escStack.closeTop()) {
            e.preventDefault();
            return;
          }
          if (this.exitFullscreen()) {
            e.preventDefault();
            return;
          }
          return;
        }
        if (mod && !e.altKey && (code === "KeyK" || e.key.toLowerCase() === "k")) {
          e.preventDefault();
          this.openCommandPalette();
          return;
        }
        if (mod && !e.altKey && (code === "KeyF" || e.key.toLowerCase() === "f")) {
          const map = { tasks: "taskSearch", library: "libSearch", catalog: "catSearch", history: "histSearch" };
          const inp = document.getElementById(map[this.activePage] || "taskSearch");
          if (inp) { e.preventDefault(); inp.focus(); inp.select(); }
          return;
        }
        if (mod && !e.altKey && (code === "Comma" || e.key === ",")) {
          e.preventDefault();
          this.openSettingsModal();
          return;
        }
        if (mod && !e.altKey && (code === "KeyB" || e.key.toLowerCase() === "b")) {
          e.preventDefault();
          const btn = document.getElementById("btnToggleSidebar");
          if (btn) btn.click();
          return;
        }
        if (mod && !e.altKey && (code === "KeyO" || e.key.toLowerCase() === "o")) {
          e.preventDefault();
          this.ipc("pick_files", { mode: this.activeMode });
          return;
        }
        if (mod && !e.altKey && (code === "KeyS" || e.key.toLowerCase() === "s")) {
          e.preventDefault();
          const sm = document.getElementById("settingsModal");
          if (sm && !sm.classList.contains("hidden")) {
            const sv = document.getElementById("btnSettingsSave");
            if (sv) sv.click();
          } else {
            const tpSave = document.getElementById("tpSave");
            if (tpSave) tpSave.click();
          }
          return;
        }
        if (e.key === "F1" || code === "F1" || (!typing && !mod && e.key === "?")) {
          e.preventDefault();
          this.openHotkeyMapModal();
          return;
        }
        if (e.key === "F5" || code === "F5" || (mod && !e.altKey && (code === "KeyR" || e.key.toLowerCase() === "r"))) {
          e.preventDefault();
          if (this.activePage === "catalog") this.ipc("scan_catalog");
          else if (this.activePage === "library") this.queryLibrary(this.libPage);
          else this.ipc("get_state").then((r) => { if (r.ok && r.data) { this.state = r.data; this.refreshStatus(); this.renderTasks(); } });
          return;
        }
        if (mod && !e.altKey && (code === "Equal" || code === "NumpadAdd" || e.key === "+" || e.key === "=")) {
          e.preventDefault();
          this.stepUiScale(1);
          return;
        }
        if (mod && !e.altKey && (code === "Minus" || code === "NumpadSubtract" || e.key === "-")) {
          e.preventDefault();
          this.stepUiScale(-1);
          return;
        }
        if (mod && !e.altKey && (code === "Digit0" || code === "Numpad0")) {
          e.preventDefault();
          this.stepUiScale(0);
          return;
        }
        if (mod && !e.altKey && /^Digit[1-6]$/.test(code)) {
          const pages = ["tasks", "guide", "library", "catalog", "history", "tools"];
          const target = pages[Number(code.slice(5)) - 1];
          if (target) {
            e.preventDefault();
            if (target === "tools") this.openToolsHub(document.getElementById("navTools"));
            else this.switchPage(target);
          }
          return;
        }
        if (!typing && (e.key === "Delete" || code === "Delete") && this.activePage === "tasks" && this.selectedTaskId) {
          this.ipc("remove_task", { id: this.selectedTaskId });
        } else if (!typing && this.activePage === "guide" && window.STORM_GUIDE) {
          if (e.key === "ArrowLeft") window.STORM_GUIDE.step(-1, this);
          if (e.key === "ArrowRight") window.STORM_GUIDE.step(1, this);
        }
      });

      let dragDepth = 0;
      window.addEventListener("dragenter", (e) => { e.preventDefault(); dragDepth++; window.__stormDragOverlay(true); });
      window.addEventListener("dragover", (e) => e.preventDefault());
      window.addEventListener("dragleave", () => { dragDepth = Math.max(0, dragDepth - 1); if (!dragDepth) window.__stormDragOverlay(false); });
      window.addEventListener("drop", (e) => { e.preventDefault(); dragDepth = 0; window.__stormDragOverlay(false); });

      // Universal themed context menu (Law 82 / DEF-034)
      document.addEventListener("contextmenu", (e) => {
        if (e.defaultPrevented) return;
        if (!window.StormUI || typeof window.StormUI.openCtxMenu !== "function") return;
        e.preventDefault();
        const trLoc = (k, ru, en) => {
          const v = this.t(k);
          return (v && v !== k) ? v : (this.lang() === "ru" ? ru : en);
        };
        const tgt = e.target && e.target.nodeType === 1 ? e.target : null;
        const ed = tgt && tgt.closest ? tgt.closest('input:not([type="checkbox"]):not([type="radio"]):not([type="range"]):not([type="button"]):not([type="submit"]), textarea, [contenteditable="true"]') : null;
        if (ed) {
          const isRO = !!ed.readOnly || !!ed.disabled;
          const isCE = ed.getAttribute && ed.getAttribute("contenteditable") === "true";
          const getSel = () => {
            if (isCE) return String(window.getSelection ? window.getSelection() : "");
            const st = typeof ed.selectionStart === "number" ? ed.selectionStart : 0;
            const en = typeof ed.selectionEnd === "number" ? ed.selectionEnd : 0;
            return en > st ? String(ed.value || "").slice(st, en) : String(ed.value || "");
          };
          window.StormUI.openCtxMenu(e.clientX, e.clientY, [
            { icon: "copy", label: trLoc("ctx_copy", "Копировать", "Copy"), onClick: () => {
              const txt = getSel();
              if (txt && navigator.clipboard && navigator.clipboard.writeText) {
                navigator.clipboard.writeText(txt).catch((err) => console.debug("clipboard copy failed", err));
              }
            } },
            { icon: "paste", label: trLoc("ctx_paste", "Вставить", "Paste"), disabled: isRO, onClick: async () => {
              if (isRO || !navigator.clipboard || !navigator.clipboard.readText) return;
              try {
                const clip = await navigator.clipboard.readText();
                ed.focus();
                if (isCE) {
                  ed.textContent = (ed.textContent || "") + clip;
                } else {
                  const st = typeof ed.selectionStart === "number" ? ed.selectionStart : ed.value.length;
                  const en = typeof ed.selectionEnd === "number" ? ed.selectionEnd : ed.value.length;
                  ed.value = ed.value.slice(0, st) + clip + ed.value.slice(en);
                  ed.setSelectionRange(st + clip.length, st + clip.length);
                }
                ed.dispatchEvent(new Event("input", { bubbles: true }));
              } catch (err) { console.debug("clipboard paste failed", err); }
            } },
            { icon: "check", label: trLoc("btn_select_all", "Выделить все", "Select all"), onClick: () => {
              ed.focus();
              if (isCE) {
                const rg = document.createRange(); rg.selectNodeContents(ed);
                const s = window.getSelection(); s.removeAllRanges(); s.addRange(rg);
              } else if (typeof ed.select === "function") {
                ed.select();
              }
            } },
            { sep: true },
            { icon: "trash", label: trLoc("btn_clear", "Очистить", "Clear"), danger: true, disabled: isRO, onClick: () => {
              if (isRO) return;
              if (isCE) ed.textContent = "";
              else ed.value = "";
              ed.dispatchEvent(new Event("input", { bubbles: true }));
            } }
          ]);
          return;
        }
        const inNav = tgt && tgt.closest && tgt.closest(".sidebar, .horiz-nav-bar, #mobBottomNav, .titlebar");
        if (inNav) {
          window.StormUI.openCtxMenu(e.clientX, e.clientY, [
            { hdr: "STORM SWITCH BOX" },
            { icon: "burger", label: trLoc("tip_toggle_sidebar", "Переключить панель", "Toggle sidebar"), onClick: () => { const b = document.getElementById("btnToggleSidebar"); if (b) b.click(); } },
            { icon: "search", label: trLoc("cmdk_title", "Палитра команд", "Smart Search"), onClick: () => this.openCommandPalette() },
            { icon: "rutracker", label: trLoc("tool_rutracker", "RuTracker", "RuTracker"), onClick: () => window.StormModals && window.StormModals.openRuTracker() },
            { sep: true },
            { icon: "settings", label: trLoc("nav_settings", "Параметры", "Settings"), onClick: () => this.openSettingsModal() }
          ]);
          return;
        }
        window.StormUI.openCtxMenu(e.clientX, e.clientY, [
          { hdr: "STORM SWITCH BOX" },
          { icon: "add_file", label: trLoc("btn_add_files", "Добавить файлы", "Add files"), onClick: () => { const b = document.getElementById("btnAddFiles"); if (b) b.click(); } },
          { icon: "add_folder", label: trLoc("btn_add_folder", "Добавить папку", "Add folder"), onClick: () => { const b = document.getElementById("btnAddFolder"); if (b) b.click(); } },
          { icon: "rutracker", label: trLoc("tool_rutracker", "RuTracker", "RuTracker"), onClick: () => window.StormModals && window.StormModals.openRuTracker() },
          { icon: "search", label: trLoc("cmdk_title", "Палитра команд", "Smart Search"), onClick: () => this.openCommandPalette() },
          { sep: true },
          { icon: "settings", label: trLoc("nav_settings", "Параметры", "Settings"), onClick: () => this.openSettingsModal() }
        ]);
      });
    },

    async init() {
      const qToken = parseQueryParam("token");
      if (qToken) this.token = qToken;
      if (parseQueryParam("lowRam") === "1") document.body.classList.add("low-ram");
      const isAndroid = !!window.StormAndroid || !!window.AndroidBridge || /Android/i.test(navigator.userAgent);
      const isDesktop = !isAndroid && !!(window.ipc || (window.chrome && window.chrome.webview) || window.__STORM_DESKTOP__ || window.__TAURI__);
      const isWebui = !isAndroid && !isDesktop;
      document.documentElement.classList.toggle("is-android", isAndroid);
      document.documentElement.classList.toggle("is-webui", isWebui);
      // Law 84 / DEF-037 / DEF-049: Wire legal footer buttons & activate StormSiteShield (preserving inputs/code/downloads/DnD)
      this.openLegalModal = (kind) => {
        if (!window.StormUI || !window.StormUI.openModal) return;
        const isPrivacy = kind === "privacy";
        const isRu = typeof this.lang === "function" && this.lang() === "ru";
        const title = isPrivacy
          ? (isRu ? "Политика конфиденциальности STORM TEAM" : "STORM TEAM Privacy Policy")
          : (isRu ? "Условия использования STORM TEAM" : "STORM TEAM Terms of Use");
        const body = isPrivacy
          ? (isRu
              ? "STORM SWITCH BOX хранит настройки темы, языка, шрифта, масштаба, комплекта иконок и локальной библиотеки исключительно на вашем устройстве. Передача персональных данных третьим лицам не выполняется."
              : "STORM SWITCH BOX stores theme, language, font, scale, icon pack, and local library settings strictly on your device. No personal data is sent to third parties.")
          : (isRu
              ? "Интерфейс, иконки, шаблоны и модули STORM PRISM разработаны STORM TEAM. Все права защищены. Копирование оформления без разрешения запрещено; работа с файлами и скачивание доступны без ограничений."
              : "UI, icons, templates, and STORM PRISM modules are developed by STORM TEAM. All rights reserved. Copying interface design without permission is prohibited; file workflows and downloads are unrestricted.");
        window.StormUI.openModal(
          title,
          `<div style="max-width:720px;margin:auto;text-align:center;line-height:1.6;font-size:13.5px;color:var(--text)" data-allow-copy="1"><p>${this.esc(body)}</p></div>`,
          "modal-sm",
          `<button class="btn-3d btn-primary" id="legalModalOk" type="button">${this.esc(this.t("btn_close") || "Close")}</button>`,
          "shield_check"
        );
        const okBtn = document.getElementById("legalModalOk");
        if (okBtn) okBtn.onclick = () => window.StormUI.closeModal();
      };
      document.querySelectorAll("#stormLegalFooter [data-legal-action]").forEach((btn) => {
        btn.addEventListener("click", () => {
          const act = btn.getAttribute("data-legal-action");
          if (act === "privacy" || act === "terms") this.openLegalModal(act);
        });
      });
      if (window.StormSiteShield && typeof window.StormSiteShield.enable === "function") {
        try {
          window.StormSiteShield.enable({ hostEl: document.documentElement, allowAppSave: true, allowDevtools: false });
        } catch (err) { console.debug("StormSiteShield init skipped", err); }
      }

      if (window.StormIcons) window.StormIcons.hydrate(document);
      this.initTooltips();
      this.bindEvents();

      const res = await this.ipc("get_state");
      if (res.ok && res.data) {
        this.state = res.data;
      }
      if (qToken) {
        stripQueryParam("token");
      }
      this.applyTheme();
      this.restoreUiState();
      const sbLedSlot = document.getElementById("sbLedMeter");
      if (sbLedSlot && !this._sbMeter && window.StormMonolith && window.StormMonolith.StudioTactile) {
        this._sbMeter = window.StormMonolith.StudioTactile.createLevelMeter(sbLedSlot, { segments: 12 });
      }
      this.populateFormatSelect();
      this.refreshStatus();
      this.renderTasks();
      this.renderEventLog();
      this.connectSSE();
      setTimeout(() => this.syncWinMaxBtnRect(), 120);

      const pullTel = async () => {
        const tr = await this.ipc("telemetry");
        if (tr.ok && tr.data) { this.telemetry = tr.data; this.refreshFooter(); }
      };
      pullTel();
      setInterval(pullTel, 5000);
    }
  };

  const _monolithStudioTactile = {
    bindStylizedRange(inputEl) {
      if (!inputEl) return () => {};
      const sync = () => {
        const min = Number(inputEl.min || 0);
        const max = Number(inputEl.max || 100);
        const val = Number(inputEl.value || min);
        const pct = Math.max(0, Math.min(100, ((val - min) / (max - min || 1)) * 100));
        inputEl.style.setProperty("--st-pct", pct.toFixed(1) + "%");
        inputEl.style.setProperty("--range-pct", pct.toFixed(1) + "%");
      };
      inputEl.addEventListener("input", sync);
      inputEl.addEventListener("change", sync);
      sync();
      return sync;
    },
    createLevelMeter(container, opts) {
      if (!container) return null;
      const cfg = Object.assign({ segments: 12, inline: false }, opts || {});
      const wrap = document.createElement("div");
      wrap.className = "st-meter" + (cfg.inline ? " st-meter-inline" : "");
      wrap.setAttribute("role", "meter");
      wrap.setAttribute("aria-label", "Activity level");
      wrap.setAttribute("aria-valuemin", "0");
      wrap.setAttribute("aria-valuemax", "100");
      const segs = [];
      for (let i = 0; i < cfg.segments; i += 1) {
        const s = document.createElement("span");
        s.className = "st-meter-seg";
        if (i >= cfg.segments - 2) s.classList.add("is-peak");
        else if (i >= cfg.segments - 5) s.classList.add("is-mid");
        wrap.appendChild(s);
        segs.push(s);
      }
      container.innerHTML = "";
      container.appendChild(wrap);
      const setLevel = (norm) => {
        const v = Math.max(0, Math.min(1, Number(norm) || 0));
        const lit = Math.round(v * cfg.segments);
        for (let i = 0; i < segs.length; i += 1) segs[i].classList.toggle("is-on", i < lit);
        wrap.setAttribute("aria-valuenow", String(Math.round(v * 100)));
      };
      setLevel(0.16);
      return { el: wrap, setLevel, destroy: () => wrap.remove() };
    },
    initBlockResizer(handleEl, opts) {
      if (!handleEl || !opts) return () => {};
      if (handleEl._stormCleanupResizer) { handleEl._stormCleanupResizer(); }
      const host = opts.hostEl || document.documentElement;
      const min = Number(opts.min || 110);
      const max = Number(opts.max || 480);
      let dragging = false, startPos = 0, startVal = Number(opts.defaultValue || 190);
      const apply = (val) => {
        const next = Math.round(Math.max(min, Math.min(max, val)));
        if (opts.cssVar) host.style.setProperty(opts.cssVar, next + (opts.unit || "px"));
        handleEl.setAttribute("data-dim", next + " " + (opts.unit || "px"));
        handleEl.setAttribute("aria-valuenow", String(next));
        if (typeof opts.onResize === "function") opts.onResize(next);
        return next;
      };
      const onDown = (e) => { dragging = true; startPos = opts.axis === "x" ? e.clientX : e.clientY; startVal = Number(handleEl.getAttribute("aria-valuenow")) || startVal; handleEl.classList.add("is-dragging"); e.preventDefault(); };
      const onMove = (e) => { if (!dragging) return; const cur = opts.axis === "x" ? e.clientX : e.clientY; apply(startVal + (cur - startPos) * (opts.invert ? -1 : 1)); };
      const onUp = () => { if (!dragging) return; dragging = false; handleEl.classList.remove("is-dragging"); };
      handleEl.addEventListener("pointerdown", onDown);
      window.addEventListener("pointermove", onMove);
      window.addEventListener("pointerup", onUp);
      const cleanup = () => { handleEl.removeEventListener("pointerdown", onDown); window.removeEventListener("pointermove", onMove); window.removeEventListener("pointerup", onUp); delete handleEl._stormCleanupResizer; };
      handleEl._stormCleanupResizer = cleanup;
      return cleanup;
    }
  };
  const _basePrism = (window.STORM_PRISM && typeof window.STORM_PRISM === "object") ? window.STORM_PRISM : {};
  const _prismPackObjects = Array.isArray(_basePrism.ICON_PACKS) && _basePrism.ICON_PACKS.length === 10
    ? _basePrism.ICON_PACKS
    : ICON_PACKS.map(([id, , name]) => ({ id, name, desc: name }));
  const _stormPrismAppApi = Object.assign(_basePrism, {
    DESIGN_SYSTEM_NAME: "STORM PRISM",
    DESIGN_SYSTEM_VERSION: "5.0.0",
    DESIGN_BADGE_TEXT: "STORM PRISM",
    DEFAULT_THEME_ID: "t03",
    DEFAULT_THEME_NAME: "STORM MIDNIGHT",
    DEFAULT_ICON_PACK: "sculpted_toy_hd",
    APP_ICON_STYLE: "sculpted_toy_hd",
    version: "5.0.0",
    preset: "STORM PRISM",
    legacyPredecessorPreset: "STORM MONOLITH",
    legacyHyperionPreset: "STORM HYPERION 2026",
    THEMES,
    ACCENTS,
    FONTS,
    NAV_STRUCTURES,
    ICON_PACKS: _prismPackObjects,
    APP_ICON_PACK_TUPLES: ICON_PACKS,
    LAYOUT_VIEWS,
    StudioTactile: _monolithStudioTactile
  });
  window.STORM_PRISM = _stormPrismAppApi;
  window.StormPrism = _stormPrismAppApi;
  window.STORM_SOVEREIGN = _stormPrismAppApi;
  window.StormMonolith = _stormPrismAppApi;
  window.StormHyperion2026 = _stormPrismAppApi;
  window.StormStudioTactile = _monolithStudioTactile;
  if (_stormPrismAppApi.CrashShield && typeof _stormPrismAppApi.CrashShield.install === "function") {
    _stormPrismAppApi.CrashShield.install();
  }
  window.STORM_APP = APP;
  document.addEventListener("DOMContentLoaded", () => APP.init());
})();

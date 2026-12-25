// STORM SWITCH BOX 10.0.0 - Unified Web UI controller (Windows WebView2 + Android WebView)
(function () {
  const { esc, fmtSize } = window.StormModals;
  let state = null;
  let activePage = "tasks";
  let activeMode = "update";
  let activeSettingsTab = "general";
  let selectedTaskId = null;
  let updateInfo = null;

  const THEMES = [
    ["midnight", "STORM MIDNIGHT", "#8b5cf6"], ["night", "STORM NIGHT", "#00f0ff"],
    ["dark", "STORM DARK", "#00d2ff"], ["day", "STORM DAY", "#0284c7"],
    ["fantasy", "STORM FANTASY", "#f59e0b"], ["cyberpunk", "STORM CYBERPUNK", "#ff007f"],
    ["warhammer", "WARHAMMER 40K", "#d4af37"], ["elemental", "STORM ELEMENTAL", "#22d3ee"],
    ["storm", "STORM", "#38bdf8"]
  ];
  const ACCENTS = [
    ["violet", "#8b5cf6", "139,92,246"], ["cyan", "#06b6d4", "6,182,212"],
    ["blue", "#3b82f6", "59,130,246"], ["emerald", "#10b981", "16,185,129"],
    ["amber", "#f59e0b", "245,158,11"], ["rose", "#f43f5e", "244,63,94"],
    ["pink", "#ff007f", "255,0,127"], ["gold", "#d4af37", "212,175,55"],
    ["indigo", "#6366f1", "99,102,241"], ["teal", "#14b8a6", "20,184,166"],
    ["orange", "#f97316", "249,115,22"], ["lime", "#84cc16", "132,204,22"],
    ["platinum", "#e2e8f0", "226,232,240"]
  ];
  const FONTS = [
    ["inter", "'Inter', 'Segoe UI', system-ui, sans-serif"],
    ["jakarta", "'Plus Jakarta Sans', 'Segoe UI', sans-serif"],
    ["geist", "'Geist', 'Segoe UI', sans-serif"],
    ["manrope", "'Manrope', 'Segoe UI', sans-serif"],
    ["outfit", "'Outfit', 'Segoe UI', sans-serif"],
    ["montserrat", "'Montserrat', 'Segoe UI', sans-serif"],
    ["rubik", "'Rubik', 'Segoe UI', sans-serif"],
    ["orbitron", "'Orbitron', 'Segoe UI', sans-serif"],
    ["jetbrains", "'JetBrains Mono', Consolas, monospace"],
    ["cascadia", "'Cascadia Code', Consolas, monospace"]
  ];
  // Strictly alphabetical native endonyms (Law 42)
  const LANGS = [
    ["de", "Deutsch"], ["en", "English"], ["es", "Español"], ["fr", "Français"],
    ["it", "Italiano"], ["pt-BR", "Português (Brasil)"], ["vi", "Tiếng Việt"],
    ["be", "Беларуская"], ["ru", "Русский"], ["uk", "Українська"],
    ["ur", "اردو"], ["ar", "العربية"], ["hi", "हिन्दी"],
    ["bn", "বাংলা"], ["ja", "日本語"], ["zh", "简体中文"]
  ];

  window.ipc = async function (cmd, args) {
    try {
      const resp = await fetch("/api/ipc", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ cmd, args: args || {} })
      });
      return await resp.json();
    } catch (e) {
      return { ok: false, error: String(e) };
    }
  };

  function toast(text) {
    const el = document.createElement("div");
    el.className = "toast";
    el.textContent = text;
    document.getElementById("toastStack").appendChild(el);
    setTimeout(() => el.remove(), 3500);
  }

  function tr(key) {
    const lang = (state && state.settings && state.settings.Language) || "en";
    const dict = (window.STORM_I18N && window.STORM_I18N[lang]) || (window.STORM_I18N && window.STORM_I18N.en) || {};
    return dict[key] || (window.STORM_I18N && window.STORM_I18N.en && window.STORM_I18N.en[key]) || key;
  }

  function applyThemeAndLang(s) {
    document.body.className = "theme-" + (s.AppTheme || "midnight");
    const acc = ACCENTS.find(a => a[0] === s.AccentColorTheme) || ACCENTS[0];
    document.documentElement.style.setProperty("--accent", acc[1]);
    document.documentElement.style.setProperty("--accent-rgb", acc[2]);
    document.documentElement.style.setProperty("--accent-fg", acc[0] === "platinum" ? "#111827" : "#ffffff");
    const fnt = FONTS.find(f => f[0] === s.AppFont) || FONTS[0];
    document.documentElement.style.setProperty("--font-family", fnt[1]);
    const lang = s.Language || "en";
    document.documentElement.lang = lang;
    document.documentElement.dir = (lang === "ar" || lang === "ur") ? "rtl" : "ltr";

    document.querySelectorAll("[data-i18n]").forEach(el => { el.textContent = tr(el.dataset.i18n); });
    document.querySelectorAll("[data-i18n-placeholder]").forEach(el => { el.placeholder = tr(el.dataset.i18nPlaceholder); });
  }

  function populateTargetFormats() {
    const plat = document.getElementById("selPlatform").value;
    const sel = document.getElementById("selTargetFmt");
    const opts = plat === "3ds"
      ? ["zcci", "zcxi", "zcia", "z3dsx", "bcci", "bcxi", "bcia", "cci", "3ds", "cxi", "cia", "3dsx"]
      : plat === "switch2"
        ? ["nsz", "nsp", "xcz", "xci", "nup"]
        : ["nsz", "nsp", "xcz", "xci", "nup"];
    sel.innerHTML = opts.map(o => `<option value="${o}">${o.toUpperCase()}</option>`).join("");
  }

  function renderTasks() {
    const q = (document.getElementById("taskSearch").value || "").toLowerCase();
    const tasks = ((state && state.tasks) || []).filter(t =>
      (!q || (t.name || "").toLowerCase().includes(q)) &&
      (activeMode === "multi" || activeMode === "update" || t.operation === activeMode || !t.operation || true)
    );
    document.getElementById("tasksEmpty").classList.toggle("hidden", tasks.length > 0);
    document.getElementById("tasksTbody").innerHTML = tasks.map(t => `
      <tr class="${t.id === selectedTaskId ? "selected" : ""}" data-tid="${esc(t.id)}">
        <td>${esc(t.name)}<div class="prog-bar"><div class="prog-fill" style="width:${t.progress || 0}%"></div></div></td>
        <td><span class="badge">${esc(t.operation)}</span></td>
        <td>${esc(t.source_format)}</td>
        <td>${esc(t.target_format)}</td>
        <td>${fmtSize(t.input_size)}${t.output_size ? " -> " + fmtSize(t.output_size) : ""}</td>
        <td><span class="badge ${t.status === "completed" ? "ok" : (t.status === "failed" ? "warn" : "")}">${esc(t.status)} ${Math.round(t.progress || 0)}%</span></td>
        <td><button class="btn icon-btn" data-rm="${esc(t.id)}">×</button></td>
      </tr>`).join("");

    document.querySelectorAll("#tasksTbody tr[data-tid]").forEach(row => {
      row.onclick = () => { selectedTaskId = row.dataset.tid; renderTasks(); renderBottomPane(); };
    });
    document.querySelectorAll("[data-rm]").forEach(btn => {
      btn.onclick = (e) => { e.stopPropagation(); window.ipc("remove_task", { id: btn.dataset.rm }); };
    });
    renderBottomPane();
  }

  function renderBottomPane() {
    const task = ((state && state.tasks) || []).find(t => t.id === selectedTaskId) || ((state && state.tasks) || [])[0];
    const bp = document.getElementById("bpParams");
    const log = document.getElementById("bpLogs");
    if (!task) {
      bp.innerHTML = `<div class="game-sub">${tr("empty_tasks")}</div>`;
      log.textContent = "";
      return;
    }
    bp.innerHTML = `
      <div class="set-row">
        <label>EN Title <input class="input" id="tpEn" value="${esc(task.title_en)}"/></label>
        <label>RU Title <input class="input" id="tpRu" value="${esc(task.title_ru)}"/></label>
        <label>Publisher <input class="input" id="tpPub" value="${esc(task.publisher)}"/></label>
        <label><input type="checkbox" id="tpDel" ${task.delete_source ? "checked" : ""}/> ${tr("lbl_del_src")}</label>
        <button class="btn primary" id="tpSave">${tr("btn_save")}</button>
      </div>
      <div class="game-sub" style="margin-top:6px">Output: ${esc(task.output_path)}</div>`;
    document.getElementById("tpSave").onclick = () => {
      window.ipc("update_task", {
        id: task.id,
        titleEn: document.getElementById("tpEn").value,
        titleRu: document.getElementById("tpRu").value,
        publisher: document.getElementById("tpPub").value,
        deleteSource: document.getElementById("tpDel").checked
      });
      toast("Saved");
    };
    log.textContent = task.logs || "(no logs yet)";
  }

  function renderCatalog() {
    const plat = document.getElementById("catPlatform").value;
    const q = (document.getElementById("catSearch").value || "").toLowerCase();
    const list = ((state && state.catalog) || []).filter(c =>
      (plat === "all" || c.platform === plat) &&
      (!q || (c.title_en || "").toLowerCase().includes(q) || (c.title_ru || "").toLowerCase().includes(q) || (c.title_id || "").toLowerCase().includes(q))
    );
    const grid = document.getElementById("catGrid");
    if (!list.length) {
      grid.innerHTML = `<div class="empty-state">${tr("empty_catalog")}</div>`;
      return;
    }
    grid.innerHTML = list.map(c => {
      const display = (state.settings.Language === "ru" && c.title_ru) ? c.title_ru : c.title_en;
      const updBadge = c.available_update_version
        ? `<span class="badge ok">Update: ${esc(c.available_update_version)}</span><button class="chip-btn" data-skip="${esc(c.title_id)}" data-sig="${esc(c.available_update_version + ":" + c.available_update_dlc)}">Skip</button>`
        : (c.update_skipped ? `<span class="badge warn">Skipped</span>` : "");
      return `
        <div class="game-card" data-path="${esc(c.path)}" data-tid="${esc(c.title_id)}">
          ${c.icon_url ? `<img class="game-cover" src="${c.icon_url}" alt="${esc(display)}"/>` : `<div class="game-cover">${esc(c.format)}</div>`}
          <div class="game-meta">
            <div class="game-title">${esc(display)}</div>
            <div class="game-sub">${esc(c.publisher)}</div>
            <div class="badge-row">
              <span class="badge">${esc(c.display_version)}</span>
              <span class="badge">${esc(c.format)}</span>
              ${c.is_mod ? `<span class="badge warn">${esc(c.mod_label)}</span>` : ""}
              <span class="badge">${fmtSize(c.size)}</span>
              ${updBadge}
            </div>
            <div class="badge-row">
              <button class="chip-btn" data-rename="${esc(c.path)}" data-rtid="${esc(c.title_id)}" data-en="${esc(c.title_en)}" data-ru="${esc(c.title_ru)}">Rename</button>
              <button class="chip-btn" data-insp="${esc(c.path)}">RomFS</button>
            </div>
          </div>
        </div>`;
    }).join("");

    grid.querySelectorAll("[data-skip]").forEach(b => b.onclick = e => {
      e.stopPropagation();
      window.ipc("skip_catalog_update", { titleId: b.dataset.skip, signature: b.dataset.sig });
    });
    grid.querySelectorAll("[data-rename]").forEach(b => b.onclick = e => {
      e.stopPropagation();
      const en = prompt("English / Main Title:", b.dataset.en);
      if (en === null) return;
      const ru = prompt("Russian Title:", b.dataset.ru);
      if (ru === null) return;
      window.ipc("rename_catalog_item", { path: b.dataset.rename, titleId: b.dataset.rtid, titleEn: en, titleRu: ru });
    });
    grid.querySelectorAll("[data-insp]").forEach(b => b.onclick = e => {
      e.stopPropagation();
      window.StormModals.openInspector(b.dataset.insp);
    });
  }

  function renderHistory() {
    const q = (document.getElementById("histSearch").value || "").toLowerCase();
    const list = ((state && state.history) || []).filter(h => !q || (h.name || "").toLowerCase().includes(q));
    document.getElementById("histTbody").innerHTML = list.map(h => `
      <tr>
        <td>${esc(h.name)}</td><td>${esc(h.operation)}</td><td>${esc(h.source_format)} -> ${esc(h.target_format)}</td>
        <td>${fmtSize(h.input_size)} -> ${fmtSize(h.output_size)}</td>
        <td><span class="badge ${h.status === "completed" ? "ok" : "warn"}">${esc(h.status)}</span></td>
        <td>${esc(h.finished_at)}</td>
      </tr>`).join("") || `<tr><td colspan="6" class="empty-state">Empty</td></tr>`;
  }

  async function renderLibrary() {
    const sysSel = document.getElementById("libSystem");
    if (!sysSel.options.length && state && state.systems) {
      sysSel.innerHTML = `<option value="all">${tr("flt_all")}</option>` + state.systems.map(s => `<option value="${esc(s)}">${esc(s)}</option>`).join("");
    }
    const r = await window.ipc("library_query", { system: sysSel.value || "all", query: document.getElementById("libSearch").value || "" });
    const list = (r && r.data) || [];
    document.getElementById("libGrid").innerHTML = list.map(g => `
      <div class="game-card">
        <div class="lib-banner">${esc(g.system)}</div>
        <div class="game-meta">
          <div class="game-title">${esc(g.name)}</div>
          <div class="game-sub">${esc(g.publisher)}${g.release_date ? " · " + esc(g.release_date) : ""}</div>
          <div class="badge-row">${g.genre ? `<span class="badge">${esc(g.genre)}</span>` : ""}${g.title_id ? `<span class="badge mono">${esc(g.title_id)}</span>` : ""}</div>
        </div>
      </div>`).join("") || `<div class="empty-state">${tr("empty_catalog")}</div>`;
  }

  function renderSettings() {
    if (!state) return;
    const s = state.settings;
    const body = document.getElementById("settingsBody");
    const save = (patch) => {
      const next = Object.assign({}, s, patch);
      state.settings = next;
      applyThemeAndLang(next);
      window.ipc("save_settings", next);
    };

    if (activeSettingsTab === "general") {
      body.innerHTML = `
        <div class="set-card">
          <h4>${tr("lbl_language")}</h4>
          <select class="input sel" id="setLang">${LANGS.map(([c, n]) => `<option value="${c}" ${s.Language === c ? "selected" : ""}>${n}</option>`).join("")}</select>
        </div>
        <div class="set-card">
          <h4>${tr("lbl_theme")}</h4>
          <div class="set-grid">${THEMES.map(([id, label, col]) => `
            <button class="theme-pill ${s.AppTheme === id ? "active" : ""}" data-theme="${id}"><span class="swatch" style="background:${col}"></span>${label}</button>`).join("")}</div>
          <h4>${tr("lbl_accent")}</h4>
          <div class="set-grid">${ACCENTS.map(([id, hex]) => `
            <button class="theme-pill ${s.AccentColorTheme === id ? "active" : ""}" data-accent="${id}"><span class="swatch" style="background:${hex}"></span>${id}</button>`).join("")}</div>
          <h4>${tr("lbl_font")}</h4>
          <select class="input sel" id="setFont">${FONTS.map(([id]) => `<option value="${id}" ${s.AppFont === id ? "selected" : ""}>${id}</option>`).join("")}</select>
        </div>
        <div class="set-card">
          <label class="set-row"><span>${tr("lbl_tray")}</span><input type="checkbox" id="setTray" ${s.MinimizeToTrayOnClose ? "checked" : ""}/></label>
          <label class="set-row"><span>${tr("lbl_del_src")}</span><input type="checkbox" id="setDelSrc" ${s.DeleteSourceOnSuccess ? "checked" : ""}/></label>
          <div class="set-row"><span>${tr("Settings_General_Compression_Title")} (${s.CompressionLevel})</span><input type="range" id="setComp" min="1" max="22" value="${s.CompressionLevel}" style="width:220px;--pct:${((s.CompressionLevel - 1) / 21) * 100}%"/></div>
        </div>
        <div class="set-card">
          <div class="set-row">
            <div style="display:flex;align-items:center;gap:12px">
              <img src="/assets/icon.png" alt="STORM" style="width:48px;height:48px;border-radius:10px"/>
              <div><b>STORM SWITCH BOX</b><div class="game-sub">${esc(state.version)} · Rust Native Engine</div></div>
            </div>
            <button class="btn primary" id="btnCheckUpd">${tr("btn_check_updates")}</button>
          </div>
          <div id="updBox" class="game-sub">${updateInfo ? (updateInfo.has_update ? "New: " + updateInfo.latest_version : "Up to date: " + updateInfo.current_version) : ""}</div>
        </div>`;
      document.getElementById("setLang").onchange = e => save({ Language: e.target.value });
      document.getElementById("setFont").onchange = e => save({ AppFont: e.target.value });
      document.getElementById("setTray").onchange = e => save({ MinimizeToTrayOnClose: e.target.checked });
      document.getElementById("setDelSrc").onchange = e => save({ DeleteSourceOnSuccess: e.target.checked });
      document.getElementById("setComp").oninput = e => {
        e.target.style.setProperty("--pct", ((e.target.value - 1) / 21) * 100 + "%");
        save({ CompressionLevel: parseInt(e.target.value, 10) });
      };
      body.querySelectorAll("[data-theme]").forEach(b => b.onclick = () => { save({ AppTheme: b.dataset.theme }); renderSettings(); });
      body.querySelectorAll("[data-accent]").forEach(b => b.onclick = () => { save({ AccentColorTheme: b.dataset.accent }); renderSettings(); });
      document.getElementById("btnCheckUpd").onclick = async () => {
        document.getElementById("updBox").textContent = "Checking...";
        const r = await window.ipc("check_updates", {});
        updateInfo = r.data;
        renderSettings();
      };
    } else if (activeSettingsTab === "switch") {
      body.innerHTML = `<div class="set-card">
        <div class="set-row"><label>prod.keys</label><input class="input" id="swKeys" value="${esc(s.KeysPath)}" style="flex:1"/><button class="btn" id="swKeysPick">...</button></div>
        <div class="set-row"><label>Output Folder</label><input class="input" id="swOut" value="${esc(s.OutputFolder)}" style="flex:1"/><button class="btn" id="swOutPick">...</button></div>
        <label class="set-row"><span>Trim XCI</span><input type="checkbox" id="swTrim" ${s.TrimXci ? "checked" : ""}/></label>
        <label class="set-row"><span>Remove TitleRights (StandardCrypto)</span><input type="checkbox" id="swTr" ${s.RemoveTitlerights ? "checked" : ""}/></label>
        <label class="set-row"><span>FAT32 Split (4 GiB)</span><input type="checkbox" id="swFat" ${s.SplitFat32 ? "checked" : ""}/></label>
        <label class="set-row"><span>Solid Compression (instead of Block NCZ)</span><input type="checkbox" id="swSolid" ${s.SolidCompression ? "checked" : ""}/></label>
      </div>`;
      document.getElementById("swKeysPick").onclick = () => window.ipc("pick_files", { mode: "keys" });
      document.getElementById("swOutPick").onclick = () => window.ipc("pick_folder", { target: "output" });
      document.getElementById("swTrim").onchange = e => save({ TrimXci: e.target.checked });
      document.getElementById("swTr").onchange = e => save({ RemoveTitlerights: e.target.checked });
      document.getElementById("swFat").onchange = e => save({ SplitFat32: e.target.checked });
      document.getElementById("swSolid").onchange = e => save({ SolidCompression: e.target.checked });
    } else if (activeSettingsTab === "switch2") {
      body.innerHTML = `<div class="set-card">
        <div class="set-row"><label>Switch 2 Output Folder</label><input class="input" value="${esc(s.OutputFolderSwitch2)}" style="flex:1"/><button class="btn" id="s2OutPick">...</button></div>
        <label class="set-row"><span>Strip Personalized Tickets</span><input type="checkbox" id="s2Strip" ${s.Switch2StripPersonalizedTickets ? "checked" : ""}/></label>
        <label class="set-row"><span>Patch Min Required OS</span><input type="checkbox" id="s2MinOs" ${s.Switch2PatchMinRequiredOs ? "checked" : ""}/></label>
        <label class="set-row"><span>DLC Unlocker Synthesis</span><input type="checkbox" id="s2Dlc" ${s.Switch2DlcUnlocker ? "checked" : ""}/></label>
      </div>`;
      document.getElementById("s2OutPick").onclick = () => window.ipc("pick_folder", { target: "output_switch2" });
      document.getElementById("s2Strip").onchange = e => save({ Switch2StripPersonalizedTickets: e.target.checked });
      document.getElementById("s2MinOs").onchange = e => save({ Switch2PatchMinRequiredOs: e.target.checked });
      document.getElementById("s2Dlc").onchange = e => save({ Switch2DlcUnlocker: e.target.checked });
    } else {
      body.innerHTML = `<div class="set-card">
        <div class="set-row"><label>3DS Output Folder</label><input class="input" value="${esc(s.OutputFolder3ds)}" style="flex:1"/><button class="btn" id="d3OutPick">...</button></div>
        <div class="set-row"><label>Default 3DS Format</label>
          <select class="input sel" id="d3Fmt">${["zcci", "zcxi", "zcia", "z3dsx", "bcci", "bcxi", "bcia", "cci", "cxi", "cia"].map(f => `<option value="${f}" ${s.DefaultFormat3ds === f ? "selected" : ""}>${f.toUpperCase()}</option>`).join("")}</select>
        </div>
      </div>`;
      document.getElementById("d3OutPick").onclick = () => window.ipc("pick_folder", { target: "output_3ds" });
      document.getElementById("d3Fmt").onchange = e => save({ DefaultFormat3ds: e.target.value });
    }
  }

  function renderAll() {
    if (!state) return;
    applyThemeAndLang(state.settings);
    const kDot = document.getElementById("keysDot");
    const kTxt = document.getElementById("keysStatusText");
    kDot.classList.toggle("ok", !!(state.keysStatus && state.keysStatus.switchValid));
    kTxt.textContent = (state.keysStatus && state.keysStatus.switchValid) ? "prod.keys OK" : "No prod.keys";
    renderTasks();
    if (activePage === "catalog") renderCatalog();
    if (activePage === "history") renderHistory();
    if (activePage === "settings") renderSettings();
    if (activePage === "guide") window.renderGuidePage(document.getElementById("guideRoot"), state.settings.Language);
  }

  function switchPage(page, mode) {
    activePage = page;
    if (mode) activeMode = mode;
    document.querySelectorAll(".page").forEach(p => p.classList.toggle("active", p.id === "page-" + page));
    document.querySelectorAll(".nav-item").forEach(b => {
      b.classList.toggle("active", b.dataset.page === page && (!mode || b.dataset.mode === mode));
    });
    if (page === "library") renderLibrary();
    if (page === "catalog") renderCatalog();
    if (page === "history") renderHistory();
    if (page === "settings") renderSettings();
    if (page === "guide") window.renderGuidePage(document.getElementById("guideRoot"), (state && state.settings.Language) || "en");
  }

  // Bind UI events
  document.querySelectorAll(".nav-item").forEach(b => b.onclick = () => switchPage(b.dataset.page, b.dataset.mode));
  document.querySelectorAll(".st-tab").forEach(b => b.onclick = () => {
    activeSettingsTab = b.dataset.stab;
    document.querySelectorAll(".st-tab").forEach(x => x.classList.toggle("active", x === b));
    renderSettings();
  });
  document.querySelectorAll(".bp-tab").forEach(b => b.onclick = () => {
    document.querySelectorAll(".bp-tab").forEach(x => x.classList.toggle("active", x === b));
    document.getElementById("bpParams").classList.toggle("hidden", b.dataset.bptab !== "params");
    document.getElementById("bpLogs").classList.toggle("hidden", b.dataset.bptab !== "logs");
  });

  document.getElementById("selPlatform").onchange = populateTargetFormats;
  document.getElementById("btnAddFiles").onclick = () => window.ipc("pick_files", { mode: activeMode });
  document.getElementById("btnAddFolder").onclick = () => window.ipc("pick_folder", { target: "add_dir_task" });
  document.getElementById("btnStartAll").onclick = () => window.ipc("start_all_tasks", {});
  document.getElementById("btnPauseAll").onclick = () => window.ipc("pause_all_tasks", {});
  document.getElementById("btnCancelAll").onclick = () => window.ipc("cancel_all_tasks", {});
  document.getElementById("btnClearTasks").onclick = () => window.ipc("clear_tasks", {});
  document.getElementById("taskSearch").oninput = renderTasks;

  document.getElementById("btnOpenRuTracker").onclick = window.StormModals.openRuTracker;
  document.getElementById("btnQuickRuTracker").onclick = window.StormModals.openRuTracker;
  document.getElementById("btnOpenInspector").onclick = () => window.StormModals.openInspector("");
  document.getElementById("btnOpenControlStudio").onclick = () => window.StormModals.openControlStudio("");
  document.getElementById("btnOpenMultiCart").onclick = window.StormModals.openMultiCart;
  document.getElementById("btnOpenSender").onclick = window.StormModals.openSender;
  document.getElementById("btnQuickSender").onclick = window.StormModals.openSender;
  document.getElementById("btnOpenAuditor").onclick = window.StormModals.openAuditor;
  document.getElementById("btnQuickAuditor").onclick = window.StormModals.openAuditor;
  document.getElementById("btnOpenErrorCodes").onclick = window.StormModals.openErrorCodes;
  document.getElementById("btnCatErrors").onclick = window.StormModals.openErrorCodes;

  document.getElementById("btnAddCatFolder").onclick = () => window.ipc("pick_folder", { target: "catalog" });
  document.getElementById("btnRescanCatalog").onclick = () => window.ipc("scan_catalog", {});
  document.getElementById("btnCheckCatUpdates").onclick = async () => {
    const r = await window.ipc("check_catalog_updates", {});
    toast(`Updates found: ${(r.data && r.data.found) || 0}`);
  };
  document.getElementById("catPlatform").onchange = renderCatalog;
  document.getElementById("catSearch").oninput = renderCatalog;
  document.getElementById("histSearch").oninput = renderHistory;
  document.getElementById("btnClearHistory").onclick = () => window.ipc("clear_history", {});
  document.getElementById("btnLibSearch").onclick = renderLibrary;
  document.getElementById("libSystem").onchange = renderLibrary;

  // Window chrome & resize grips
  document.querySelector(".tb-drag").onmousedown = () => window.ipc("window_cmd", { action: "drag" });
  document.querySelector(".tb-drag").ondblclick = () => window.ipc("window_cmd", { action: "maximize" });
  document.getElementById("btnWinMin").onclick = () => window.ipc("window_cmd", { action: "minimize" });
  document.getElementById("btnWinMax").onclick = () => window.ipc("window_cmd", { action: "maximize" });
  document.getElementById("btnWinClose").onclick = () => window.ipc("window_cmd", { action: "close" });
  document.querySelectorAll("[data-resize]").forEach(el => {
    el.onmousedown = () => window.ipc("window_cmd", { action: el.dataset.resize });
  });

  // Hierarchical Escape handler
  document.getElementById("btnModalClose").onclick = window.StormModals.closeModal;
  document.getElementById("modalBackdrop").onclick = e => { if (e.target.id === "modalBackdrop") window.StormModals.closeModal(); };
  window.addEventListener("keydown", e => {
    if (e.key === "Escape") window.StormModals.closeModal();
  });

  // SSE live updates
  const es = new EventSource("/api/events");
  es.onmessage = ev => {
    try {
      const msg = JSON.parse(ev.data);
      if (msg.event === "state") { state = msg.payload; renderAll(); }
      else if (msg.event === "toast") { toast(msg.payload.text); }
      else if (msg.event === "task_progress" && state) {
        const t = (state.tasks || []).find(x => x.id === msg.payload.id);
        if (t) { t.progress = msg.payload.progress; t.logs = msg.payload.logTail; renderTasks(); }
      } else if (msg.event === "update_checked") {
        updateInfo = msg.payload;
        if (activePage === "settings") renderSettings();
      } else if (msg.event === "action" && window.StormAndroid) {
        window.StormAndroid.onAction(JSON.stringify(msg.payload));
      }
    } catch (_) {}
  };

  populateTargetFormats();
  window.ipc("get_state", {}).then(r => { if (r && r.ok) { state = r.data; renderAll(); } });
})();

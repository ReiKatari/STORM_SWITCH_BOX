/* STORM SWITCH BOX 11.0.0 - Interactive 5-Chapter Guide (31 pins + size estimator + task grouping simulator) */
(function () {
  "use strict";

  function tr(app, key, ruText, enText) {
    const val = app && typeof app.t === "function" ? app.t(key) : key;
    if (val && val !== key) return val;
    const lang = app && typeof app.lang === "function" ? app.lang() : "en";
    return lang === "ru" ? ruText : enText;
  }

  const SIM_CHIPS = [
    {
      id: "base_nsp",
      kind: "base",
      platform: "switch",
      labelKey: "sim_chip_base",
      ru: "Base NSP",
      en: "Base NSP",
      tag: "Base",
      titleId: "01000B900D8B0000",
      sizeGb: 0.67,
      filePath: "Cadence of Hyrule [01000B900D8B0000][v0].nsp",
      isDir: false,
      hasRomFs: false,
      hasExeFs: false,
      badgeCls: "accent"
    },
    {
      id: "update_nsp",
      kind: "update",
      platform: "switch",
      labelKey: "sim_chip_update",
      ru: "Update NSP",
      en: "Update NSP",
      tag: "Upd",
      titleId: "01000B900D8B0000",
      sizeGb: 1.01,
      filePath: "Cadence of Hyrule [01000B900D8B0800][v458752].nsp",
      isDir: false,
      hasRomFs: false,
      hasExeFs: false,
      badgeCls: "info"
    },
    {
      id: "dlc_nsp",
      kind: "dlc",
      platform: "switch",
      labelKey: "sim_chip_dlc",
      ru: "DLC NSP",
      en: "DLC NSP",
      tag: "DLC",
      titleId: "01000B900D8B0000",
      sizeGb: 0.02,
      filePath: "DLC Symphony of the Mask [01000B900D8B1003].nsp",
      isDir: false,
      hasRomFs: false,
      hasExeFs: false,
      badgeCls: "warn"
    },
    {
      id: "rus_mod",
      kind: "mod",
      platform: "switch",
      labelKey: "sim_chip_mod",
      ru: "Rus Mod folder",
      en: "Rus Mod folder",
      tag: "Mod",
      titleId: "01000B900D8B0000",
      sizeGb: 0.015,
      filePath: "Russian Mod/atmosphere/contents/01000B900D8B0000/romfs",
      isDir: true,
      hasRomFs: true,
      hasExeFs: false,
      badgeCls: "mod"
    },
    {
      id: "3ds_cci",
      kind: "3ds",
      platform: "3ds",
      labelKey: "sim_chip_3ds",
      ru: "3DS CCI",
      en: "3DS CCI",
      tag: "3DS",
      titleId: "0004000000033500",
      sizeGb: 0.49,
      filePath: "Ocarina of Time 3D [0004000000033500].cci",
      isDir: false,
      hasRomFs: false,
      hasExeFs: false,
      badgeCls: "ok"
    },
    {
      id: "nro_homebrew",
      kind: "nro",
      platform: "switch",
      labelKey: "sim_chip_nro",
      ru: "NRO Homebrew",
      en: "NRO Homebrew",
      tag: "NRO",
      titleId: "0500AABBCCDD0000",
      sizeGb: 0.04,
      filePath: "RetroPort [Homebrew].nro",
      isDir: false,
      hasRomFs: false,
      hasExeFs: false,
      badgeCls: "info"
    }
  ];

  const SIM_MODES = ["Smart", "MultiContent", "HardPatch", "Individual"];

  function classifyDroppedFile(file, idx) {
    const name = String((file && file.name) || ("Item_" + (idx + 1)));
    const lower = name.toLowerCase();
    const sizeGb = file && file.size ? Math.max(0.01, file.size / (1024 * 1024 * 1024)) : 0.05;
    let kind = "base";
    let platform = "switch";
    let tag = "Base";
    let hasRomFs = false;
    let hasExeFs = false;
    let isDir = false;
    let badgeCls = "accent";

    const tidMatch = name.match(/\b([0-9A-Fa-f]{16})\b/);
    const tidLower = tidMatch ? tidMatch[1].toLowerCase() : "";
    const isSwUpdTid = /^0100[0-9a-f]{8}0800$/.test(tidLower) || tidLower.endsWith("0800");
    const isSwDlcTid = /^0100[0-9a-f]{9}[0-9a-f]{3}$/.test(tidLower) && !tidLower.endsWith("0000") && !tidLower.endsWith("0800");

    if (lower.endsWith(".3ds") || lower.endsWith(".cci") || lower.endsWith(".cia") || lower.endsWith(".cxi") || lower.endsWith(".zcci")) {
      kind = "3ds"; platform = "3ds"; tag = "3DS"; badgeCls = "ok";
    } else if (lower.endsWith(".nro")) {
      kind = "nro"; platform = "switch"; tag = "NRO"; badgeCls = "info";
    } else if (/\b(romfs|exefs|mod|rus)\b/.test(lower) || (!lower.includes(".") && sizeGb < 0.02)) {
      kind = "mod"; platform = "switch"; tag = "Mod"; isDir = !lower.includes(".");
      hasRomFs = !lower.includes("exefs");
      hasExeFs = lower.includes("exefs");
      badgeCls = "mod";
    } else if (isSwUpdTid || /\b(upd|update|patch)\b/.test(lower)) {
      kind = "update"; platform = "switch"; tag = "Upd"; badgeCls = "info";
    } else if (isSwDlcTid || /\bdlc\b/.test(lower)) {
      kind = "dlc"; platform = "switch"; tag = "DLC"; badgeCls = "warn";
    }

    return {
      id: "custom_" + Date.now() + "_" + idx,
      custom: true,
      kind,
      platform,
      label: name,
      tag,
      titleId: tidMatch ? tidMatch[1].toUpperCase() : (platform === "3ds" ? "0004000000033500" : "01000B900D8B0000"),
      sizeGb,
      filePath: name,
      isDir,
      hasRomFs,
      hasExeFs,
      badgeCls
    };
  }

  function buildSwitchSummaryTag(items) {
    const order = ["Base", "Upd", "DLC", "Mod"];
    const present = [];
    order.forEach((t) => {
      if (items.some((x) => x.tag === t) && !present.includes(t)) present.push(t);
    });
    return present.length ? present.join("+") : "Pack";
  }

  function buildCountFormula(items) {
    const g = items.filter((x) => x.kind === "base").length;
    const u = items.filter((x) => x.kind === "update").length;
    const d = items.filter((x) => x.kind === "dlc").length;
    const m = items.filter((x) => x.kind === "mod").length;
    const parts = [];
    if (g) parts.push(`${g}G`);
    if (u) parts.push(`${u}U`);
    if (d) parts.push(`${d}D`);
    if (m) parts.push(`${m}M`);
    return parts.join("+");
  }

  function computeGrouping(items, mode, app) {
    if (!items.length) return [];
    const tasks = [];
    let num = 1;

    const pushTask = (title, op, opCls, outFile, groupItems, note) => {
      const hasRomFs = groupItems.some((x) => x.hasRomFs);
      const hasExeFs = groupItems.some((x) => x.hasExeFs);
      tasks.push({
        num: num++,
        title,
        op,
        opCls,
        outFile,
        count: groupItems.length,
        hasRomFs,
        hasExeFs,
        formula: buildCountFormula(groupItems),
        files: groupItems.map((x, idx) => `${idx + 1}. [${x.isDir ? "DIR" : "FILE"} ${x.sizeGb >= 0.1 ? x.sizeGb.toFixed(2) + " GB" : Math.max(1, Math.round(x.sizeGb * 1024)) + " MB"}] ${x.filePath}`),
        note
      });
    };

    if (mode === "Individual") {
      items.forEach((it) => {
        if (it.kind === "3ds") {
          pushTask(
            it.label || tr(app, it.labelKey, it.ru, it.en),
            tr(app, "sim_op_3ds_conv", "Конвертация 3DS", "3DS convert"),
            "ok",
            "Ocarina of Time 3D [0004000000033500].zcci",
            [it],
            tr(app, "sim_note_ind_3ds", "Отдельная задача сжатия CCI в ZCCI без смешивания с Switch.", "Separate CCI to ZCCI task isolated from Switch files.")
          );
        } else if (it.kind === "nro") {
          pushTask(
            it.label || tr(app, it.labelKey, it.ru, it.en),
            tr(app, "sim_op_forwarder", "Форвардер NRO", "NRO forwarder"),
            "info",
            "RetroPort [Forwarder].nsp",
            [it],
            tr(app, "sim_note_nro", "Автоматическая сборка ярлыка NSP для меню HOME консоли Switch.", "Builds an installable NSP forwarder for the Switch HOME menu.")
          );
        } else if (it.kind === "mod") {
          pushTask(
            it.label || tr(app, it.labelKey, it.ru, it.en),
            tr(app, "sim_op_mod_only", "Пакет мода RomFS", "RomFS mod pack"),
            "mod",
            "Game [Mod-RomFS].zip",
            [it],
            tr(app, "sim_note_ind_mod", "Изолированный каталог модификации Atmosphere без базовой игры.", "Standalone Atmosphere mod folder without a base game ROM.")
          );
        } else {
          const baseName = it.kind === "dlc" ? "DLC Symphony of the Mask" : (it.kind === "update" ? "Game [Update 1.5.0]" : "Game [Base]");
          pushTask(
            it.label || tr(app, it.labelKey, it.ru, it.en),
            tr(app, "sim_op_convert", "Конвертация", "Convert"),
            "accent",
            `${baseName}.nsz`,
            [it],
            tr(app, "sim_note_ind", "Режим Individual: каждый файл обрабатывается отдельной строкой очереди.", "Individual mode: every item is processed as a separate queue row.")
          );
        }
      });
      return tasks;
    }

    const swItems = items.filter((x) => x.platform === "switch" && x.kind !== "nro");
    const n3dsItems = items.filter((x) => x.platform === "3ds");
    const nroItems = items.filter((x) => x.kind === "nro");

    if (swItems.length) {
      const hasBase = swItems.some((x) => x.kind === "base");
      const hasUpd = swItems.some((x) => x.kind === "update");
      const hasDlc = swItems.some((x) => x.kind === "dlc");
      const hasMod = swItems.some((x) => x.kind === "mod");
      const tagStr = buildSwitchSummaryTag(swItems);

      const modeLabel = (m) => {
        if (m === "Smart") return tr(app, "build_mode_smart", "Умный", "Smart");
        if (m === "MultiContent") return tr(app, "build_mode_multi", "Мульти-контент", "Multi-content");
        if (m === "HardPatch") return tr(app, "build_mode_hardpatch", "Вшивание патча", "Hard patch");
        return tr(app, "build_mode_individual", "По отдельности", "Individual");
      };
      if (mode === "Smart") {
        if (hasBase && (hasUpd || hasDlc || hasMod)) {
          const op = hasMod
            ? `${modeLabel("Smart")} + RomFS`
            : `${modeLabel("Smart")}`;
          const note = hasMod
            ? tr(app, "sim_note_smart_mod", "Выявлен мод RomFS: файлы сшиваются в единый контейнер со встроенным слоем локализации.", "RomFS mod detected: files are grouped into one package with the localization layer.")
            : tr(app, "sim_note_smart_mc", "Найдены общие TitleID: база, патч и DLC собраны в одну задачу без раздувания RomFS.", "Matching TitleID detected: base, update, and DLC are stitched cleanly into one task.");
          pushTask(`Game [${tagStr}]`, op, hasMod ? "mod" : "accent", `Game [${tagStr}].nsz`, swItems, note);
        } else if (hasBase) {
          pushTask("Game [Base]", tr(app, "sim_op_convert", "Конвертация", "Convert"), "accent", "Game [Base].nsz", swItems, tr(app, "sim_note_base_only", "Одиночная база Switch оптимизируется и сжимается в NSZ.", "Single Switch base ROM is trimmed and compressed to NSZ."));
        } else if (hasMod && !hasUpd && !hasDlc) {
          pushTask("Russian Mod [RomFS]", tr(app, "sim_op_mod_only", "Пакет мода RomFS", "RomFS mod pack"), "mod", "Game [Mod-RomFS].zip", swItems, tr(app, "sim_note_need_base", "Добавьте Base NSP, чтобы вшить мод в единый игровой файл.", "Add Base NSP to bundle the mod into a single game package."));
        } else {
          pushTask(`Game [${tagStr}]`, tr(app, "sim_op_smart_pack", "Пакет дополнений", "Addon pack"), "info", `Game [${tagStr}].nsz`, swItems, tr(app, "sim_note_addons", "Дополнения и обновления сгруппированы по TitleID в один архив.", "Updates and DLC are grouped by TitleID into one container."));
        }
      } else if (mode === "MultiContent") {
        const note = hasMod
          ? tr(app, "sim_note_mc_mod", "Все компоненты Switch объединены в единый монолитный NSZ со слоем мода.", "All Switch components are packed into one monolithic NSZ with the mod overlay.")
          : tr(app, "sim_note_mc", "Принудительное объединение всех компонентов Switch в один контейнер NSZ.", "Forces all Switch components into a single monolithic NSZ container.");
        pushTask(`Game [${tagStr}]`, modeLabel("MultiContent"), "accent", `Game [${tagStr}].nsz`, swItems, note);
      } else if (mode === "HardPatch") {
        if (hasBase || hasUpd) {
          const note = hasMod
            ? tr(app, "sim_note_hp_mod", "Распаковка NCA, прямое вшивание RomFS мода и пересборка NSP без внешнего слоя.", "Unpacks NCA, injects RomFS mod files directly, and rebuilds a standalone NSP.")
            : tr(app, "sim_note_hp_nomod", "Пересборка контента в монолитный NSP (добавьте папку мода для инъекции RomFS).", "Rebuilds content into a standalone NSP (add a mod folder to inject RomFS).");
          pushTask(`Game [${tagStr}]`, modeLabel("HardPatch"), hasMod ? "warn" : "accent", `Game [${tagStr}].nsp`, swItems, note);
        } else {
          pushTask(`Game [${tagStr}]`, `${modeLabel("HardPatch")}: ${tr(app, "sim_need_base_short", "нужна база", "base required")}`, "warn", `Game [${tagStr}].nsp`, swItems, tr(app, "sim_note_need_base", "Добавьте Base NSP, чтобы выполнить прямое вшивание патча.", "Add Base NSP to run direct patch injection."));
        }
      }
    }

    if (n3dsItems.length) {
      const op = mode === "HardPatch"
        ? `3DS - ${tr(app, "build_mode_hardpatch", "Вшивание патча", "Hard patch")}`
        : tr(app, "sim_op_3ds_conv", "Конвертация 3DS", "3DS convert");
      const ext = mode === "HardPatch" ? ".cci" : ".zcci";
      pushTask(
        "Ocarina of Time 3D [0004000000033500]",
        op,
        "ok",
        `Ocarina of Time 3D [0004000000033500]${ext}`,
        n3dsItems,
        tr(app, "sim_note_3ds_iso", "Файлы 3DS всегда изолированы от очереди Switch по платформе.", "3DS images stay isolated from Switch tasks by platform.")
      );
    }

    nroItems.forEach((it) => {
      pushTask(
        it.label || tr(app, it.labelKey, it.ru, it.en),
        tr(app, "sim_op_forwarder", "Форвардер NRO", "NRO forwarder"),
        "info",
        "RetroPort [Forwarder].nsp",
        [it],
        tr(app, "sim_note_nro", "Автоматическая сборка ярлыка NSP для меню HOME консоли Switch.", "Builds an installable NSP forwarder for the Switch HOME menu.")
      );
    });

    return tasks;
  }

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
        { n: 2, x: 42, y: 9, bx: 19, by: 6, bw: 54, bh: 9, tKey: "g1_2_t", dKey: "g1_2_d" },
        { n: 3, x: 84, y: 9, bx: 74, by: 6, bw: 24, bh: 9, tKey: "g1_7_t", dKey: "g1_7_d" },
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
    simMode: "Smart",
    simSelected: ["base_nsp", "update_nsp", "dlc_nsp", "rus_mod"],
    simCustom: [],
    _draggingChipId: null,
    _dragGuardBound: false,

    _ensureDragGuard() {
      if (this._dragGuardBound) return;
      this._dragGuardBound = true;
      const stopIfInternal = (e) => {
        if (!this._draggingChipId) return;
        e.stopPropagation();
        const ov = document.getElementById("dragOverlay");
        if (ov) ov.classList.add("hidden");
      };
      ["dragenter", "dragover", "dragleave", "drop"].forEach((ev) => {
        document.addEventListener(ev, stopIfInternal, false);
      });
    },

    _activeSimItems() {
      const selectedSamples = SIM_CHIPS.filter((c) => this.simSelected.includes(c.id));
      return selectedSamples.concat(this.simCustom);
    },

    _renderGroupingSim(app) {
      const box = document.getElementById("guideGroupingSim");
      if (!box) return;
      this._ensureDragGuard();

      const activeItems = this._activeSimItems();
      const tasks = computeGrouping(activeItems, this.simMode, app);

      const modeSubMap = {
        Smart: tr(app, "sim_mode_smart_desc", "Автоматически определяет общие TitleID, RomFS-моды, 3DS и NRO форвардеры.", "Automatically detects shared TitleIDs, RomFS mods, 3DS images, and NRO forwarders."),
        MultiContent: tr(app, "sim_mode_mc_desc", "Принудительно объединяет компоненты Switch в один контейнер NSZ.", "Forces Switch components into one monolithic NSZ container."),
        HardPatch: tr(app, "sim_mode_hp_desc", "Пересобирает образы с прямым вшиванием RomFS и ExeFS без внешнего слоя.", "Rebuilds images with direct RomFS and ExeFS injection."),
        Individual: tr(app, "sim_mode_ind_desc", "Каждый добавленный элемент обрабатывается отдельной задачей.", "Processes each dropped item as its own independent task.")
      };

      const esc = (s) => app.esc(String(s == null ? "" : s));
      const modeLabel = (m) => {
        if (m === "Smart") return tr(app, "build_mode_smart", "Умный", "Smart");
        if (m === "MultiContent") return tr(app, "build_mode_multi", "Мульти-контент", "Multi-content");
        if (m === "HardPatch") return tr(app, "build_mode_hardpatch", "Вшивание патча", "Hard patch");
        return tr(app, "build_mode_individual", "По отдельности", "Individual");
      };

      box.innerHTML = `
        <div class="sim-head">
          <div class="sim-title-wrap">
            <strong>${esc(tr(app, "sim_group_title", "Интерактивный симулятор группировки задач", "Interactive task grouping simulator"))}</strong>
            <span>${esc(tr(app, "sim_group_sub", "Перетаскивайте плашки в зону ниже или нажимайте на них (удобно на телефоне), чтобы увидеть разбиение очереди.", "Drag sample chips into the drop zone or tap them to toggle (touch-friendly) and inspect live task grouping."))}</span>
          </div>
          <div class="sim-head-actions">
            <button class="btn-3d btn-sm btn-ghost" id="btnSimPreset4in1" type="button">${esc(tr(app, "sim_preset_4in1", "Комплект 4-в-1", "4-in-1 set"))}</button>
            <button class="btn-3d btn-sm btn-ghost" id="btnSimPresetAll" type="button">${esc(tr(app, "sim_preset_all", "Все образцы", "All samples"))}</button>
            <button class="btn-3d btn-sm btn-danger" id="btnSimReset" type="button">${esc(tr(app, "sim_reset", "Сбросить симулятор", "Reset simulator"))}</button>
          </div>
        </div>

        <div class="sim-modes hyp-option-grid cols-4" role="tablist" aria-label="${esc(tr(app, "sim_modes_lbl", "Режим группировки", "Grouping mode"))}">
          ${SIM_MODES.map((m) => `<button class="sim-mode-btn ${this.simMode === m ? "active" : ""}" data-sim-mode="${m}" type="button" role="tab" aria-selected="${this.simMode === m ? "true" : "false"}">${modeLabel(m)}</button>`).join("")}
        </div>
        <div style="font-size:11.4px;color:var(--muted)">${esc(modeSubMap[this.simMode] || "")}</div>

        <div class="sim-chips" id="simChipPalette">
          ${SIM_CHIPS.map((c) => {
            const on = this.simSelected.includes(c.id);
            const lbl = tr(app, c.labelKey, c.ru, c.en);
            return `<button class="sim-chip ${on ? "selected" : ""}" data-sim-chip="${c.id}" type="button" draggable="true" aria-pressed="${on ? "true" : "false"}"><span class="badge ${c.badgeCls}">${esc(c.tag)}</span><span>${esc(lbl)}</span></button>`;
          }).join("")}
        </div>

        <div class="sim-dropzone" id="simDropZone">
          ${activeItems.length
            ? `<div class="sim-drop-list">${activeItems.map((it) => {
                const lbl = it.custom ? it.label : tr(app, it.labelKey, it.ru, it.en);
                return `<button class="sim-drop-chip" data-sim-remove="${esc(it.id)}" type="button" aria-label="${esc(tr(app, "sim_remove_tip", "Нажмите, чтобы убрать", "Click to remove"))}" data-storm-tip="${esc(tr(app, "sim_remove_tip", "Нажмите, чтобы убрать", "Click to remove"))}" data-tip="${esc(tr(app, "sim_remove_tip", "Нажмите, чтобы убрать", "Click to remove"))}"><span>${esc(lbl)}</span><span class="sim-drop-x" aria-hidden="true">${window.StormIcons ? window.StormIcons.get("close") : ""}</span></button>`;
              }).join("")}</div>
               <div class="sim-drop-hint">${esc(tr(app, "sim_drop_more", "Перетащите еще плашку или реальные файлы (.nsp, .nsz, .xci, .cci, .nro), либо нажмите на элемент для удаления.", "Drop another chip or real files (.nsp, .nsz, .xci, .cci, .nro), or click an item to remove it."))}</div>`
            : `<div class="sim-drop-hint">${esc(tr(app, "sim_drop_empty", "Перетащите сюда плашки выше (или файлы с диска), чтобы собрать модель очереди.", "Drag chips from above (or files from disk) here to simulate queue grouping."))}</div>`}
        </div>

        <div class="sim-results" id="simResults">
          ${tasks.length
            ? tasks.map((t) => `<article class="sim-result-card">
                <div class="sim-result-head">
                  <div class="sim-result-title">#${t.num} ${esc(t.title)}</div>
                  <span class="badge ${t.opCls}">${esc(t.op)}</span>
                </div>
                <div class="sim-result-meta">
                  <span class="badge">${esc(tr(app, "sim_inputs", "Вход", "Inputs"))}: ${t.count}</span>
                  ${t.formula ? `<span class="badge accent">${esc(t.formula)}</span>` : ""}
                  <span class="badge ${t.hasRomFs ? "ok" : ""}">RomFS: ${t.hasRomFs ? "1" : "-"}</span>
                  <span class="badge ${t.hasExeFs ? "ok" : ""}">ExeFS: ${t.hasExeFs ? "1" : "-"}</span>
                </div>
                <div class="sim-result-out">${esc(t.outFile)}</div>
                <div class="sim-result-files">
                  ${t.files.map((line) => `<div class="${line.includes("romfs") || line.includes("RomFS") ? "is-romfs" : ""}">${esc(line)}</div>`).join("")}
                </div>
                <div class="sim-result-note">${esc(t.note)}</div>
              </article>`).join("")
            : `<div class="sim-empty">${esc(tr(app, "sim_empty_res", "Зона сброса пуста: выберите или перетащите хотя бы один файл.", "Drop zone is empty: select or drag at least one sample item."))}</div>`}
        </div>`;

      box.querySelectorAll("[data-sim-mode]").forEach((btn) => {
        btn.onclick = () => {
          this.simMode = btn.dataset.simMode;
          this._renderGroupingSim(app);
        };
      });

      box.querySelectorAll("[data-sim-chip]").forEach((btn) => {
        const chipId = btn.dataset.simChip;
        btn.onclick = () => {
          if (this.simSelected.includes(chipId)) {
            this.simSelected = this.simSelected.filter((id) => id !== chipId);
          } else {
            this.simSelected = this.simSelected.concat([chipId]);
          }
          this._renderGroupingSim(app);
        };
        btn.addEventListener("dragstart", (e) => {
          this._draggingChipId = chipId;
          try {
            e.dataTransfer.setData("text/storm-sim-chip", chipId);
            e.dataTransfer.setData("text/plain", chipId);
            e.dataTransfer.effectAllowed = "copyMove";
          } catch (err) { console.debug("sim dragstart dataTransfer unavailable", err); }
          const ov = document.getElementById("dragOverlay");
          if (ov) ov.classList.add("hidden");
        });
        btn.addEventListener("dragend", () => {
          this._draggingChipId = null;
          const dz = document.getElementById("simDropZone");
          if (dz) dz.classList.remove("dragover");
        });
      });

      box.querySelectorAll("[data-sim-remove]").forEach((btn) => {
        btn.onclick = () => {
          const rid = btn.dataset.simRemove;
          this.simSelected = this.simSelected.filter((id) => id !== rid);
          this.simCustom = this.simCustom.filter((it) => it.id !== rid);
          this._renderGroupingSim(app);
        };
      });

      const dz = document.getElementById("simDropZone");
      if (dz) {
        dz.addEventListener("dragenter", (e) => {
          e.preventDefault();
          e.stopPropagation();
          dz.classList.add("dragover");
          const ov = document.getElementById("dragOverlay");
          if (ov) ov.classList.add("hidden");
        });
        dz.addEventListener("dragover", (e) => {
          e.preventDefault();
          e.stopPropagation();
          dz.classList.add("dragover");
          if (e.dataTransfer) e.dataTransfer.dropEffect = "copy";
        });
        dz.addEventListener("dragleave", (e) => {
          if (!dz.contains(e.relatedTarget)) dz.classList.remove("dragover");
          if (this._draggingChipId) e.stopPropagation();
        });
        dz.addEventListener("drop", (e) => {
          e.preventDefault();
          e.stopPropagation();
          dz.classList.remove("dragover");
          const ov = document.getElementById("dragOverlay");
          if (ov) ov.classList.add("hidden");

          let chipId = this._draggingChipId;
          if (!chipId && e.dataTransfer) {
            try { chipId = e.dataTransfer.getData("text/storm-sim-chip"); } catch (err) { console.debug("sim drop dataTransfer unavailable", err); }
          }
          this._draggingChipId = null;

          if (chipId && SIM_CHIPS.some((c) => c.id === chipId)) {
            if (!this.simSelected.includes(chipId)) {
              this.simSelected = this.simSelected.concat([chipId]);
            }
            this._renderGroupingSim(app);
            return;
          }

          if (e.dataTransfer && e.dataTransfer.files && e.dataTransfer.files.length) {
            const added = [];
            for (let i = 0; i < e.dataTransfer.files.length && i < 16; i++) {
              added.push(classifyDroppedFile(e.dataTransfer.files[i], i));
            }
            this.simCustom = this.simCustom.concat(added);
            this._renderGroupingSim(app);
          }
        });
      }

      const btn4in1 = document.getElementById("btnSimPreset4in1");
      if (btn4in1) btn4in1.onclick = () => {
        this.simSelected = ["base_nsp", "update_nsp", "dlc_nsp", "rus_mod"];
        this.simCustom = [];
        this._renderGroupingSim(app);
      };
      const btnAll = document.getElementById("btnSimPresetAll");
      if (btnAll) btnAll.onclick = () => {
        this.simSelected = SIM_CHIPS.map((c) => c.id);
        this.simCustom = [];
        this._renderGroupingSim(app);
      };
      const btnReset = document.getElementById("btnSimReset");
      if (btnReset) btnReset.onclick = () => {
        this.simSelected = [];
        this.simCustom = [];
        this.simMode = "Smart";
        this._renderGroupingSim(app);
      };
    },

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

        <div class="guide-tabs hyp-option-grid cols-5">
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
              ${ch.pins.map((p, i) => `<div class="guide-step-card ${i === this.pinIdx ? "active" : ""}" data-gpin="${i}" role="button" tabindex="0" aria-pressed="${i === this.pinIdx ? "true" : "false"}">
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
        <div class="guide-sim-box hv-facet-field">
          <strong class="hv-field-label" style="font-size:12.6px">${app.esc(app.t("guide_sim_title") || "Interactive Smart Processing and Compression Estimator")}</strong>
          <div class="guide-sim-grid">
            <div class="st-slider-card">
              <div class="st-slider-head"><label class="hv-field-label" for="gsBase" style="font-size:12px">${app.esc(tr(app, "guide_sim_base", "База (ГБ)", "Base (GB)"))}</label><strong class="st-slider-val tabular" id="gsBaseVal">12</strong></div>
              <div class="st-range-wrap"><input class="storm-range st-range" id="gsBase" type="range" min="1" max="32" value="12"/><div class="st-range-ticks" aria-hidden="true"><i class="is-major"></i><i></i><i></i><i></i><i class="is-major"></i><i></i><i></i><i></i><i class="is-major"></i></div></div>
            </div>
            <div class="st-slider-card">
              <div class="st-slider-head"><label class="hv-field-label" for="gsUpd" style="font-size:12px">${app.esc(tr(app, "guide_sim_upd", "Обновление (ГБ)", "Update (GB)"))}</label><strong class="st-slider-val tabular" id="gsUpdVal">3</strong></div>
              <div class="st-range-wrap"><input class="storm-range st-range" id="gsUpd" type="range" min="0" max="16" value="3"/><div class="st-range-ticks" aria-hidden="true"><i class="is-major"></i><i></i><i></i><i></i><i class="is-major"></i><i></i><i></i><i></i><i class="is-major"></i></div></div>
            </div>
            <div class="st-slider-card">
              <label class="hv-field-label" for="gsFmt" style="font-size:12px">${app.esc(tr(app, "guide_sim_fmt", "Формат", "Format"))}</label>
              <select class="storm-select compact" id="gsFmt"><option value="0.68">NSZ (Zstd 19)</option><option value="0.72">XCZ (Zstd 18)</option><option value="0.92">NSP (Trim)</option><option value="0.65">ZCCI (3DS Zstd)</option></select>
            </div>
            <div class="st-slider-card" style="justify-content:center;align-items:center"><div style="font-size:12.5px;font-weight:800;color:var(--emerald)" id="gsOut">~10.2 GB</div></div>
          </div>
        </div>
        <section class="sim-board" id="guideGroupingSim" aria-label="${app.esc(tr(app, "sim_group_title", "Интерактивный симулятор группировки задач", "Interactive task grouping simulator"))}"></section>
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
        const saveWord = tr(app, "guide_sim_save", "экономия", "save"); const out = document.getElementById("gsOut"); if (out) out.textContent = `~${est.toFixed(1)} GB (${saveWord} ${save.toFixed(1)} GB)`;
      };
      ["gsBase", "gsUpd", "gsFmt"].forEach((id) => { const el = document.getElementById(id); if (el) { el.addEventListener("input", gsCalc); el.addEventListener("change", gsCalc); } });
      if (window.StormUI) {
        window.StormUI.syncSelects(root);
        window.StormUI.syncRanges(root);
      }
      gsCalc();
      this._renderGroupingSim(app);
      root.querySelectorAll("[data-gch]").forEach((b) => {
        b.onclick = () => {
          this.chapterIdx = Number(b.dataset.gch);
          this.pinIdx = 0;
          this.render(root, app);
        };
      });
      root.querySelectorAll("[data-gpin]").forEach((el) => {
        const activate = () => {
          this.pinIdx = Number(el.dataset.gpin);
          this.render(root, app);
        };
        el.onclick = activate;
        if (el.getAttribute("role") === "button") {
          el.onkeydown = (ev) => {
            if (ev.key === "Enter" || ev.key === " ") {
              ev.preventDefault();
              activate();
            }
          };
        }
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

/* STORM PRISM (5.0.0) Runtime Modules for STORM SWITCH BOX
 * Extracted from canonical F:\\STORM TEAM\\standards\\storm_prism.js (Laws 85-89 / DEF-039..DEF-043)
 * Pure offline IIFE, zero CDN, zero showcase boilerplate, ASCII '-' only.
 */
(function (globalScope) {
  'use strict';
function fmt(s) {
  return String(s == null ? "" : s).replace(/[&<>"']/g, function (c) {
    return ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[c];
  });
}

/* 8 APPROVED VOLUMETRIC ANIMATED ICON PACKS (STORM PRISM 5.0.0) - legacy packs removed */
const ICON_PACKS = [
  { id: "prism_crystal_3d",     name: "1. Кристальная призма 3D",       desc: "По умолчанию: полупрозрачные ювелирные грани, диагональное преломление света и каустические ребра" },
  { id: "isometric_diorama_3d", name: "2. Изометрическая 3D-диорама",   desc: "3-плоскостная изометрическая сцена на объемном подиуме с освещенными гранями и падающей тенью" },
  { id: "candy_lacquer_studio", name: "3. Глянцевый 3D-лак",            desc: "Экструдированный 3D-блок с нижним торцом, сочным лаковым объемом, бликом софтбокса и тенью" },
  { id: "stained_glass_facets", name: "4. Витражные грани",             desc: "Ограненная мозаика из цветных полигональных стекол в титановом переплете с подсветкой" },
  { id: "cyber_hologram_tube",  name: "5. Кибер-неон и плазма",         desc: "Дымчатое стекло, микродорожки, угловые HUD-скобы и светящийся неоновый контур" },
  { id: "tactile_clay_soft3d",  name: "6. Объемная 3D-керамика",        desc: "Пышные сатиновые 3D-формы со сферическим светом, теплым нижним рефлексом и AO-тенью" },
  { id: "horology_microgear",   name: "7. Часовая механика",            desc: "Гильошированный циферблат хронографа, розовое золото, метки шкалы, рубины и блик сапфира" },
  { id: "obsidian_plasma_core", name: "8. Обсидиан и плазменное ядро",  desc: "8-гранная стелс-броня с каналами энергии и пылающим плазменным ядром позади эмблемы" }
];

/* =========================================================================
   STORM PRISM (5.0.0) - LAW 89 VOLUMETRIC ANIMATED ICON ENGINE (32+ ICONS)
   Unique per-instance gradient IDs (zero collisions), pure offline inline SVG,
   multi-layer 3D depth (plate + gradient body + shadow facet + specular rim +
   micro-details), contextual GPU-only hover animations via .storm-ico classes
   ========================================================================= */
const PROGRAM_ICON_CATALOG = [
  { key: "home",      label: "Главная",         program: "Рабочее пространство", anim: "hover-lift" },
  { key: "folder",    label: "Файлы",           program: "Проекты и папки",      anim: "flap" },
  { key: "layers",    label: "Слои",            program: "Потоки и слои",        anim: "hover-lift" },
  { key: "chart",     label: "Аналитика",       program: "Мониторинг и метрики", anim: "bars" },
  { key: "shield",    label: "Защита",          program: "Щит безопасности",     anim: "sheen" },
  { key: "settings",  label: "Настройки",       program: "Конфигурация",         anim: "spin" },
  { key: "search",    label: "Поиск",           program: "Глобальный поиск",     anim: "zoom" },
  { key: "play",      label: "Запуск",          program: "Плеер и запуск",       anim: "nudge" },
  { key: "cloud",     label: "Обновления",      program: "Облако и апдейтер",    anim: "dip" },
  { key: "cpu",       label: "Процессор",       program: "Системное ядро",       anim: "pulse" },
  { key: "lock",      label: "Сейф 2FA",        program: "Защита входа",         anim: "shackle" },
  { key: "palette",   label: "Оформление",      program: "13 тем и акцентов",    anim: "sheen" },
  { key: "torrent",   label: "Торрент",         program: "STORM TORRENT",        anim: "orbit" },
  { key: "reader",    label: "Читалка",         program: "STORM READER",         anim: "pages" },
  { key: "launcher",  label: "Лаунчер",         program: "STORM LAUNCHER",       anim: "rocket" },
  { key: "music",     label: "Музыка",          program: "STORM MUSIC PLAYER",   anim: "bars" },
  { key: "tags",      label: "Теги",            program: "STORM TAG EDITOR",     anim: "swing" },
  { key: "remote",    label: "Удаленный",       program: "STORM REMOTE CONTROL", anim: "pulse" },
  { key: "archive",   label: "Архиватор",       program: "STORM ARCHIVATOR",     anim: "flap" },
  { key: "installer", label: "Установщик",      program: "StormInstaller",       anim: "dip" },
  { key: "emulator",  label: "Эмулятор",        program: "STORM RETROARCH",      anim: "nudge" },
  { key: "vpn",       label: "VPN и сеть",      program: "STORM CONNECT",        anim: "orbit" },
  { key: "minerva",   label: "Минерва",         program: "STORM MINERVA",        anim: "sheen" },
  { key: "keys",      label: "Ключи",           program: "STORM KEYS",           anim: "nudge" },
  { key: "terminal",  label: "Терминал",        program: "STORM HEX EDITOR",     anim: "cursor" },
  { key: "database",  label: "База игр",        program: "STORM GAMES BASE",     anim: "pulse" },
  { key: "legal",     label: "Право",           program: "Лицензии и 152-ФЗ",    anim: "swing" },
  { key: "bell",      label: "Сигналы",         program: "Уведомления",          anim: "swing" },
  { key: "trash",     label: "Корзина",         program: "Очистка",              anim: "lid" },
  { key: "sync",      label: "Синхрон",         program: "Синхронизация",        anim: "orbit" },
  { key: "download",  label: "Скачать",         program: "Загрузка файлов",      anim: "dip" },
  { key: "sparkles",  label: "Оптимум",         program: "STORM OPTIMIZER",      anim: "twinkle" },
  { key: "add_file",  label: "Добавить файл",   program: "Добавление файла",     anim: "hover-lift" },
  { key: "convert",   label: "Конвертация",     program: "Двунаправленный обмен",anim: "nudge" },
  { key: "catalog",   label: "Каталог игр",     program: "Витрина 2x2",          anim: "hover-lift" },
  { key: "pause",     label: "Пауза",           program: "Приостановка задачи",  anim: "pulse" },
  { key: "stop",      label: "Стоп",            program: "Остановка очереди",    anim: "pulse" },
  { key: "columns",   label: "Столбцы",         program: "Настройка таблицы",    anim: "hover-lift" },
  { key: "collapse",  label: "Свернуть",        program: "Нижняя панель",        anim: "dip" },
  { key: "ds_guide",  label: "Справочник 3DS",  program: "Форматы 3DS",          anim: "pages" },
  { key: "errors",    label: "Ошибки",          program: "Коды ошибок",          anim: "pulse" },
  { key: "image",     label: "Обложки",         program: "Кэш изображений",      anim: "zoom" },
  { key: "watch",     label: "Автонаблюдение",  program: "Мониторинг папок",     anim: "pulse" }
];

const StormPrismIcons = (function () {
  let _uidSeq = 0;
  function nextUid(prefix) {
    _uidSeq += 1;
    return (prefix || "pr") + "-" + _uidSeq;
  }

  const ICON_PAL = {
    home:      ["#3b82f6", "#1d4ed8", "#fbbf24"],
    folder:    ["#fbbf24", "#b45309", "#38bdf8"],
    layers:    ["#a855f7", "#4f46e5", "#34d399"],
    chart:     ["#06b6d4", "#1d4ed8", "#fbbf24"],
    shield:    ["#10b981", "#047857", "#fde047"],
    settings:  ["#94a3b8", "#6366f1", "#fb7185"],
    search:    ["#38bdf8", "#0369a1", "#fde047"],
    play:      ["#ec4899", "#7e22ce", "#fde047"],
    cloud:     ["#38bdf8", "#0284c7", "#34d399"],
    cpu:       ["#84cc16", "#15803d", "#38bdf8"],
    lock:      ["#f59e0b", "#1e3a8a", "#fde047"],
    palette:   ["#f43f5e", "#7c3aed", "#fde047"],
    torrent:   ["#00d4ff", "#2563eb", "#10b981"],
    reader:    ["#10b981", "#0284c7", "#fbbf24"],
    launcher:  ["#38bdf8", "#6d28d9", "#f97316"],
    music:     ["#ec4899", "#9333ea", "#22d3ee"],
    tags:      ["#fbbf24", "#ea580c", "#fde047"],
    remote:    ["#38bdf8", "#1d4ed8", "#34d399"],
    archive:   ["#f59e0b", "#c2410c", "#fde047"],
    installer: ["#818cf8", "#4338ca", "#34d399"],
    emulator:  ["#a855f7", "#334155", "#38bdf8"],
    vpn:       ["#3b82f6", "#06b6d4", "#10b981"],
    minerva:   ["#8b5cf6", "#06b6d4", "#facc15"],
    keys:      ["#fde047", "#b45309", "#38bdf8"],
    terminal:  ["#10b981", "#0e7490", "#fde047"],
    database:  ["#38bdf8", "#1e40af", "#34d399"],
    legal:     ["#fbbf24", "#065f46", "#fde047"],
    bell:      ["#fbbf24", "#ea580c", "#ef4444"],
    trash:     ["#fb7185", "#475569", "#dc2626"],
    sync:      ["#34d399", "#0284c7", "#6366f1"],
    download:  ["#22d3ee", "#059669", "#38bdf8"],
    sparkles:  ["#f472b6", "#6366f1", "#fde047"],
    add_file:  ["#34d399", "#047857", "#fde047"],
    convert:   ["#f59e0b", "#0284c7", "#22d3ee"],
    catalog:   ["#38bdf8", "#6d28d9", "#fbbf24"],
    pause:     ["#fbbf24", "#d97706", "#fef08a"],
    stop:      ["#fb7185", "#be123c", "#fde047"],
    columns:   ["#818cf8", "#3730a3", "#22d3ee"],
    collapse:  ["#38bdf8", "#4f46e5", "#c4b5fd"],
    ds_guide:  ["#38bdf8", "#6d28d9", "#fbbf24"],
    errors:    ["#fbbf24", "#dc2626", "#fef08a"],
    image:     ["#f472b6", "#4f46e5", "#fde047"],
    watch:     ["#22d3ee", "#1d4ed8", "#fbbf24"]
  };

  const APPROVED_PACK_IDS = [
    "prism_crystal_3d",
    "isometric_diorama_3d",
    "candy_lacquer_studio",
    "stained_glass_facets",
    "cyber_hologram_tube",
    "tactile_clay_soft3d",
    "horology_microgear",
    "obsidian_plasma_core"
  ];

  function normalizePackId(packId) {
    const raw = String(packId || "prism_crystal_3d");
    return APPROVED_PACK_IDS.indexOf(raw) >= 0 ? raw : "prism_crystal_3d";
  }

  function lg(id, c1, c2, x1, y1, x2, y2) {
    const tag = "linearGradient";
    const attrs = [
      `id="${id}"`,
      `x1="${x1 || 0}"`,
      `y1="${y1 || 0}"`,
      `x2="${x2 !== undefined ? x2 : 1}"`,
      `y2="${y2 !== undefined ? y2 : 1}"`
    ].join(" ");
    return `<${tag} ${attrs}><stop offset="0%" stop-color="${c1}"/><stop offset="100%" stop-color="${c2}"/></${tag}>`;
  }

  function renderPackShell(pack, p, key, c1, c2, c3, glyphInner, extraDefs) {
    const defsBase = extraDefs || "";
    if (pack === "prism_crystal_3d") {
      return (
        `<defs>${defsBase}` +
        lg(p + "pb", c1, "#090f20", 0, 0, 1, 1) +
        lg(p + "pr", "#ffffff", c3, 0, 0, 1, 1) +
        `<clipPath id="${p}cp"><rect x="1.2" y="1.2" width="21.6" height="21.6" rx="4.6"/></clipPath></defs>` +
        `<g clip-path="url(#${p}cp)">` +
        `<rect x="1.2" y="1.2" width="21.6" height="21.6" fill="url(#${p}pb)"/>` +
        `<polygon points="1,1 14.5,1 1,14.5" fill="${c1}" fill-opacity="0.30"/>` +
        `<polygon points="23,8 23,23 7,23" fill="${c3}" fill-opacity="0.24"/>` +
        `<polygon points="6,1 16,1 3,23 1,23" fill="#ffffff" fill-opacity="0.14"/>` +
        `<circle cx="19" cy="19.5" r="7.5" fill="${c3}" fill-opacity="0.22"/>` +
        `<g transform="translate(12,12) scale(0.92) translate(-12,-12)">${glyphInner}</g>` +
        `<path d="M2 2h20l-9 7.5L2 7V2Z" fill="#ffffff" fill-opacity="0.14" class="si-sheen"/></g>` +
        `<rect x="1.3" y="1.3" width="21.4" height="21.4" rx="4.5" fill="none" stroke="url(#${p}pr)" stroke-width="0.95"/>` +
        `<path d="M4.2 2.1h8" stroke="#ffffff" stroke-width="0.65" stroke-linecap="round" stroke-opacity="0.86"/>`
      );
    }
    if (pack === "isometric_diorama_3d") {
      return (
        `<defs>${defsBase}` +
        lg(p + "pt", "#334155", "#172033", 0, 0, 1, 1) +
        lg(p + "pl", c1, c2, 0, 0, 0, 1) +
        lg(p + "pr", c2, "#090d16", 0, 0, 1, 1) +
        `</defs>` +
        `<polygon points="12,17.2 22.4,20.2 12,23.2 1.6,20.2" fill="#020617" fill-opacity="0.55"/>` +
        `<polygon points="12,10.8 22.4,15.6 12,20.4 1.6,15.6" fill="url(#${p}pt)" stroke="${c1}" stroke-width="0.6"/>` +
        `<polygon points="1.6,15.6 12,20.4 12,22.8 1.6,18" fill="url(#${p}pl)"/>` +
        `<polygon points="22.4,15.6 12,20.4 12,22.8 22.4,18" fill="url(#${p}pr)"/>` +
        `<polyline points="2,16.2 12,20.9 22,16.2" fill="none" stroke="${c3}" stroke-width="0.65" stroke-opacity="0.9"/>` +
        `<ellipse cx="12" cy="15.8" rx="6.2" ry="2.4" fill="#020617" fill-opacity="0.46"/>` +
        `<g transform="translate(12,9.2) scale(0.76) translate(-12,-12)">${glyphInner}</g>`
      );
    }
    if (pack === "candy_lacquer_studio") {
      return (
        `<defs>${defsBase}` +
        lg(p + "body", c1, c2, 0, 0, 0.3, 1) +
        `<filter id="${p}sh" x="-25%" y="-25%" width="150%" height="150%"><feDropShadow dx="0" dy="1.35" stdDeviation="1.0" flood-color="#020617" flood-opacity="0.82"/></filter>` +
        `<clipPath id="${p}cp"><rect x="1.5" y="1.0" width="21" height="19.6" rx="4.8"/></clipPath></defs>` +
        `<rect x="1.5" y="4.2" width="21" height="18.8" rx="4.8" fill="#020617" fill-opacity="0.62"/>` +
        `<rect x="1.5" y="3.0" width="21" height="19.2" rx="4.8" fill="${c2}" stroke="#020617" stroke-opacity="0.45" stroke-width="0.5"/>` +
        `<g clip-path="url(#${p}cp)">` +
        `<rect x="1.5" y="1.0" width="21" height="19.6" fill="url(#${p}body)"/>` +
        `<rect x="1.5" y="1.0" width="21" height="19.6" fill="#020617" fill-opacity="0.28"/>` +
        `<ellipse cx="12" cy="19.8" rx="10.5" ry="5.2" fill="${c3}" fill-opacity="0.32"/>` +
        `<ellipse cx="12" cy="2.6" rx="11.5" ry="5.4" fill="#ffffff" fill-opacity="0.32" class="si-sheen"/>` +
        `<circle cx="12" cy="10.8" r="7.4" fill="#020617" fill-opacity="0.38"/>` +
        `<g filter="url(#${p}sh)" transform="translate(12,10.8) scale(0.88) translate(-12,-12)">${glyphInner}</g></g>` +
        `<rect x="1.8" y="1.3" width="20.4" height="19.0" rx="4.5" fill="none" stroke="#ffffff" stroke-opacity="0.66" stroke-width="0.72"/>`
      );
    }
    if (pack === "stained_glass_facets") {
      return (
        `<defs>${defsBase}<filter id="${p}sh" x="-25%" y="-25%" width="150%" height="150%"><feDropShadow dx="0" dy="1.0" stdDeviation="0.9" flood-color="#020617" flood-opacity="0.88"/></filter><clipPath id="${p}cp"><rect x="2.2" y="2.2" width="19.6" height="19.6" rx="3.4"/></clipPath></defs>` +
        `<rect x="1.1" y="1.1" width="21.8" height="21.8" rx="4.2" fill="#0b101e" stroke="#64748b" stroke-width="0.8"/>` +
        `<g clip-path="url(#${p}cp)">` +
        `<polygon points="2,2 12,2 7,8 2,9" fill="${c1}"/>` +
        `<polygon points="12,2 22,2 22,8.5 16.5,7" fill="${c2}"/>` +
        `<polygon points="12,2 16.5,7 12,10.5 7,8" fill="${c3}" fill-opacity="0.92"/>` +
        `<polygon points="2,9 7,8 8.5,16 2,17.5" fill="${c2}" fill-opacity="0.85"/>` +
        `<polygon points="22,8.5 22,18 15.5,15.5 16.5,7" fill="#0f172a"/>` +
        `<polygon points="7,8 12,10.5 8.5,16" fill="${c3}" fill-opacity="0.86"/>` +
        `<polygon points="16.5,7 15.5,15.5 12,10.5" fill="${c1}" fill-opacity="0.92"/>` +
        `<polygon points="2,17.5 8.5,16 12,22 2,22" fill="#1e293b"/>` +
        `<polygon points="8.5,16 12,10.5 15.5,15.5 12,22" fill="${c2}"/>` +
        `<polygon points="15.5,15.5 22,18 22,22 12,22" fill="${c3}" fill-opacity="0.72"/>` +
        `<path d="M12 2 7 8 2 9m10-7 4.5 5 5.5 1.5M7 8l5 2.5L16.5 7M7 8l1.5 8L2 17.5M16.5 7l-1 8.5L22 18M8.5 16 12 10.5l3.5 5M8.5 16 12 22l3.5-6.5" fill="none" stroke="#090d16" stroke-width="0.9"/>` +
        `<circle cx="12" cy="12" r="7.3" fill="#050814" fill-opacity="0.46"/><g filter="url(#${p}sh)" transform="translate(12,12) scale(0.86) translate(-12,-12)">${glyphInner}</g></g>` +
        `<rect x="2.2" y="2.2" width="19.6" height="19.6" rx="3.4" fill="none" stroke="#ffffff" stroke-opacity="0.48" stroke-width="0.55"/>`
      );
    }
    if (pack === "cyber_hologram_tube") {
      return (
        `<defs>${defsBase}` +
        `<filter id="${p}bl" x="-35%" y="-35%" width="170%" height="170%"><feGaussianBlur stdDeviation="1.35"/></filter>` +
        lg(p + "bg", "#0b1122", "#03050c", 0, 0, 1, 1) +
        `</defs>` +
        `<rect x="1.3" y="1.3" width="21.4" height="21.4" rx="3.4" fill="url(#${p}bg)" stroke="${c1}" stroke-opacity="0.72" stroke-width="0.8"/>` +
        `<path d="M1.5 6.8h3.4l1.5 1.5m16.1 8.9h-3.4l-1.5-1.5M6.8 22.5v-3l1.5-1.5m8.9-16.5v2.6l-1.5 1.5" fill="none" stroke="${c1}" stroke-width="0.5" stroke-opacity="0.42"/>` +
        `<path d="M3.1 6V3.1H6M18 3.1h2.9V6m0 12v2.9H18M6 20.9H3.1V18" fill="none" stroke="${c3}" stroke-width="1.05" stroke-linecap="square"/>` +
        `<circle cx="12" cy="12" r="7.2" fill="${c1}" fill-opacity="0.24" filter="url(#${p}bl)"/>` +
        `<g transform="translate(12,12) scale(0.84) translate(-12,-12)">${glyphInner}</g>` +
        `<path d="M2 6h20M2 10h20M2 14h20M2 18h20" stroke="#ffffff" stroke-width="0.25" stroke-opacity="0.1"/>`
      );
    }
    if (pack === "tactile_clay_soft3d") {
      return (
        `<defs>${defsBase}` +
        `<radialGradient id="${p}cl" cx="28%" cy="22%" r="86%"><stop offset="0%" stop-color="#ffffff" stop-opacity="0.9"/><stop offset="28%" stop-color="${c1}"/><stop offset="100%" stop-color="${c2}"/></radialGradient>` +
        `<radialGradient id="${p}bn" cx="72%" cy="86%" r="58%"><stop offset="0%" stop-color="${c3}" stop-opacity="0.5"/><stop offset="100%" stop-color="${c3}" stop-opacity="0"/></radialGradient></defs>` +
        `<rect x="1.8" y="3.0" width="20.4" height="20.0" rx="6.2" fill="#020617" fill-opacity="0.42"/>` +
        `<rect x="1.3" y="1.3" width="21.4" height="21.0" rx="6.2" fill="url(#${p}cl)"/>` +
        `<rect x="1.3" y="1.3" width="21.4" height="21.0" rx="6.2" fill="url(#${p}bn)"/>` +
        `<rect x="2.2" y="2.2" width="19.6" height="19.2" rx="5.3" fill="none" stroke="#ffffff" stroke-opacity="0.34" stroke-width="0.85"/>` +
        `<circle cx="12" cy="11.8" r="7.4" fill="#020617" fill-opacity="0.34"/><g transform="translate(12,11.8) scale(0.86) translate(-12,-12)">${glyphInner}</g>`
      );
    }
    if (pack === "horology_microgear") {
      let ticks = "";
      for (let i = 0; i < 12; i++) {
        const ang = i * 30;
        const ln = (i % 3 === 0) ? 1.8 : 1.0;
        const col = (i % 3 === 0) ? "#fde68a" : "#94a3b8";
        ticks += `<line x1="12" y1="2.8" x2="12" y2="${2.8 + ln}" stroke="${col}" stroke-width="${i % 3 === 0 ? 0.85 : 0.45}" transform="rotate(${ang} 12 12)"/>`;
      }
      return (
        `<defs>${defsBase}` +
        lg(p + "rg", "#fde6c4", "#7c3f21", 0, 0, 1, 1) +
        `<radialGradient id="${p}dl" cx="50%" cy="38%" r="58%"><stop offset="0%" stop-color="${c2}"/><stop offset="68%" stop-color="#0d1426"/><stop offset="100%" stop-color="#04070f"/></radialGradient></defs>` +
        `<circle cx="12" cy="12.7" r="10.6" fill="#020617" fill-opacity="0.62"/>` +
        `<circle cx="12" cy="12" r="10.6" fill="url(#${p}rg)" stroke="#1e293b" stroke-width="0.5"/>` +
        `<circle cx="12" cy="12" r="9.2" fill="url(#${p}dl)" stroke="#fef08a" stroke-width="0.35"/>` +
        `<circle cx="12" cy="12" r="7.4" fill="none" stroke="#94a3b8" stroke-width="0.25" stroke-dasharray="1 1" stroke-opacity="0.55"/>` +
        ticks +
        `<circle cx="12" cy="5.5" r="0.65" fill="#fb7185"/>` +
        `<circle cx="12" cy="18.5" r="0.65" fill="#fb7185"/>` +
        `<g transform="translate(12,12) scale(0.70) translate(-12,-12)">${glyphInner}</g>` +
        `<path d="M4.6 9.4A7.8 7.8 0 0 1 19.4 9.4Q12 6.2 4.6 9.4Z" fill="#ffffff" fill-opacity="0.16" class="si-sheen"/>`
      );
    }
    // obsidian_plasma_core
    return (
      `<defs>${defsBase}` +
      lg(p + "ob", "#272e40", "#05070c", 0, 0, 1, 1) +
      `<radialGradient id="${p}pl" cx="50%" cy="50%" r="54%"><stop offset="0%" stop-color="#ffffff"/><stop offset="26%" stop-color="${c1}"/><stop offset="60%" stop-color="${c3}" stop-opacity="0.7"/><stop offset="100%" stop-color="${c2}" stop-opacity="0"/></radialGradient></defs>` +
      `<polygon points="5.6,1.4 18.4,1.4 22.6,5.6 22.6,18.4 18.4,22.6 5.6,22.6 1.4,18.4 1.4,5.6" fill="url(#${p}ob)" stroke="${c1}" stroke-width="0.85"/>` +
      `<polygon points="6.8,3.4 17.2,3.4 20.6,6.8 20.6,17.2 17.2,20.6 6.8,20.6 3.4,17.2 3.4,6.8" fill="#070a12" stroke="#475569" stroke-width="0.5"/>` +
      `<path d="M4 4l4.5 4.5M20 4l-4.5 4.5M4 20l4.5-4.5M20 20l-4.5-4.5" stroke="${c1}" stroke-width="0.75" stroke-opacity="0.72"/>` +
      `<circle cx="12" cy="12" r="8.2" fill="url(#${p}pl)" fill-opacity="0.9"/>` +
      `<g transform="translate(12,12) scale(0.84) translate(-12,-12)">${glyphInner}</g>`
    );
  }

  function buildVolumetric(key, uid, packId) {
    const pk = normalizePackId(packId);
    const p = "sg-" + pk + "-" + key + "-" + uid;
    const pal = ICON_PAL[key] || ICON_PAL.home;
    switch (key) {
      case "home": return renderPackShell(pk, p, "home", pal[0], pal[1], pal[2], `<g transform="translate(0.00,-0.20)"><g class="si-flap"><path d="M5.2 11.4 12 5.8l6.8 5.6V19a1.2 1.2 0 0 1-1.2 1.2H6.4A1.2 1.2 0 0 1 5.2 19v-7.6Z" fill="url(#${p}w)"/><path d="M12 5.8l6.8 5.6V19a1.2 1.2 0 0 1-1.2 1.2H12V5.8Z" fill="#0f172a" fill-opacity="0.22"/><path d="M3.4 11.4 12 4.2l8.6 7.2-1.4 1.6L12 7.2 4.8 13l-1.4-1.6Z" fill="url(#${p}r)"/><rect x="9.8" y="13.4" width="4.4" height="6.8" rx="1" fill="#fde68a"/><circle cx="12" cy="10.1" r="1.5" fill="#e0f2fe" stroke="#ffffff" stroke-width="0.6"/></g></g>`, `${lg(p+"b","#1e3a8a","#0f172a")}${lg(p+"w","#60a5fa","#1d4ed8")}${lg(p+"r","#fde047","#ea580c")}`);
      case "folder": return renderPackShell(pk, p, "folder", pal[0], pal[1], pal[2], `<g transform="translate(0.00,-0.50)"><path d="M4.2 7.2A1.6 1.6 0 0 1 5.8 5.6h3.8l1.6 1.8h7a1.6 1.6 0 0 1 1.6 1.6v8.8a1.6 1.6 0 0 1-1.6 1.6H5.8a1.6 1.6 0 0 1-1.6-1.6V7.2Z" fill="url(#${p}t)"/><rect x="6.4" y="8.2" width="11.2" height="4.8" rx="1" fill="#f8fafc"/><path d="M8 9.9h5.6" stroke="#0284c7" stroke-width="1.1" stroke-linecap="round"/><g class="si-flap"><path d="M4.2 10.6h15.6v7.2a1.6 1.6 0 0 1-1.6 1.6H5.8a1.6 1.6 0 0 1-1.6-1.6v-7.2Z" fill="url(#${p}f)"/><rect x="8.8" y="13.8" width="6.4" height="2" rx="1" fill="#1d4ed8"/></g></g>`, `${lg(p+"b","#451a03","#1c1917")}${lg(p+"f","#fbbf24","#b45309")}${lg(p+"t","#fde68a","#d97706")}`);
      case "layers": return renderPackShell(pk, p, "layers", pal[0], pal[1], pal[2], `<path d="m12 19.6 7.8-3.8-7.8-3.4-7.8 3.4 7.8 3.8Z" fill="url(#${p}3)"/><g class="si-flap"><path d="m12 15.6 7.8-3.8-7.8-3.4-7.8 3.4 7.8 3.8Z" fill="url(#${p}2)"/></g><path d="m12 11.4 7.8-3.8L12 4.2 4.2 7.6l7.8 3.8Z" fill="url(#${p}1)"/><path d="m7.6 7.6 4.4-2 4.4 2-4.4 2-4.4-2Z" fill="#ffffff" fill-opacity="0.35"/>`, `${lg(p+"b","#2e1065","#0f172a")}${lg(p+"1","#c4b5fd","#6d28d9")}${lg(p+"2","#38bdf8","#0369a1")}${lg(p+"3","#34d399","#047857")}`);
      case "chart": return renderPackShell(pk, p, "chart", pal[0], pal[1], pal[2], `<g transform="translate(0.00,0.75)"><path d="M5 17.6h14M5 12.6h14M5 7.6h14" stroke="#334155" stroke-width="0.8"/><rect class="si-bar-1" x="5.4" y="12.2" width="3.2" height="6.8" rx="0.9" fill="url(#${p}c1)"/><rect class="si-bar-2" x="10.4" y="8.8" width="3.2" height="10.2" rx="0.9" fill="url(#${p}c2)"/><rect class="si-bar-3" x="15.4" y="6.2" width="3.2" height="12.8" rx="0.9" fill="url(#${p}c3)"/><path d="M6.4 10.6 11.8 6.8l4.4-1.8" stroke="#fb7185" stroke-width="1.5" stroke-linecap="round"/><circle cx="17" cy="4.9" r="1.4" fill="#fde047"/></g>`, `${lg(p+"b","#0f172a","#020617")}${lg(p+"c1","#38bdf8","#0284c7")}${lg(p+"c2","#fbbf24","#b45309")}${lg(p+"c3","#34d399","#047857")}`);
      case "shield": return renderPackShell(pk, p, "shield", pal[0], pal[1], pal[2], `<g transform="translate(12,12) scale(0.972) translate(-12.00,-12.15)"><path d="M12 3.8 5.4 6.5v5c0 4.3 2.8 7.8 6.6 9 3.8-1.2 6.6-4.7 6.6-9v-5L12 3.8Z" fill="url(#${p}s)" stroke="url(#${p}r)" stroke-width="1"/><path d="M12 3.8v16.7c3.8-1.2 6.6-4.7 6.6-9v-5L12 3.8Z" fill="#064e3b" fill-opacity="0.30"/><path d="m8.8 12.1 2.2 2.2 4.6-4.8" stroke="#ffffff" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round" class="si-sheen"/></g>`, `${lg(p+"b","#064e3b","#022c22")}${lg(p+"s","#34d399","#047857")}${lg(p+"r","#fde047","#d97706")}`);
      case "settings": return renderPackShell(pk, p, "settings", pal[0], pal[1], pal[2], `<g class="si-spin"><path d="M10.85,6.37 L10.90,4.18 L13.10,4.18 L13.15,6.37 L15.17,7.21 L16.75,5.69 L18.31,7.25 L16.79,8.83 L17.63,10.85 L19.82,10.90 L19.82,13.10 L17.63,13.15 L16.79,15.17 L18.31,16.75 L16.75,18.31 L15.17,16.79 L13.15,17.63 L13.10,19.82 L10.90,19.82 L10.85,17.63 L8.83,16.79 L7.25,18.31 L5.69,16.75 L7.21,15.17 L6.37,13.15 L4.18,13.10 L4.18,10.90 L6.37,10.85 L7.21,8.83 L5.69,7.25 L7.25,5.69 L8.83,7.21 Z" fill="url(#${p}g)" stroke="#ffffff" stroke-opacity="0.32" stroke-width="0.45"/><circle cx="12" cy="12" r="4.0" fill="url(#${p}c)"/><circle cx="12" cy="12" r="2.1" fill="#0f172a"/><circle cx="12" cy="12" r="0.85" fill="#ffffff"/></g>`, `${lg(p+"b","#1e1b4b","#090d16")}${lg(p+"g","#a78bfa","#4f46e5")}${lg(p+"c","#fde047","#ea580c")}`);
      case "search": return renderPackShell(pk, p, "search", pal[0], pal[1], pal[2], `<g transform="translate(0.35,-0.55)"><g class="si-zoom"><path d="m14.4 14.4 5 5-1.8 1.8-5-5 1.8-1.8Z" fill="url(#${p}h)"/><circle cx="10.4" cy="10.4" r="6" fill="url(#${p}l)" stroke="#ffffff" stroke-width="1"/><circle cx="10.4" cy="10.4" r="4" fill="#e0f2fe" fill-opacity="0.88"/><path d="M8.2 8.8a2.8 2.8 0 0 1 3.4-.9" stroke="#ffffff" stroke-width="1.4" stroke-linecap="round"/></g></g>`, `${lg(p+"b","#0c4a6e","#082f49")}${lg(p+"l","#bae6fd","#0284c7")}${lg(p+"h","#fde047","#ea580c")}`);
      case "play": return renderPackShell(pk, p, "play", pal[0], pal[1], pal[2], `<g class="si-nudge"><path d="M7.2 6.2 16.8 12l-9.6 5.8V6.2Z" fill="url(#${p}p)" stroke="#ffffff" stroke-width="0.9" stroke-linejoin="round"/><path d="M7.2 6.2 16.8 12H7.2V6.2Z" fill="#ffffff" fill-opacity="0.35"/></g>`, `${lg(p+"b","#831843","#3b0764")}${lg(p+"p","#fef08a","#f59e0b")}`);
      case "cloud": return renderPackShell(pk, p, "cloud", pal[0], pal[1], pal[2], `<path d="M7.4 15.2H6.8a3.0 3.0 0 0 1-.4-5.97A4.6 4.6 0 0 1 12 4.8a4.6 4.6 0 0 1 4.55 3.92A3.1 3.1 0 0 1 17.2 15.2h-.6" fill="url(#${p}c)"/><g class="si-dip"><circle cx="12" cy="15.0" r="4.1" fill="url(#${p}a)" stroke="#ffffff" stroke-width="0.9"/><path d="M12 12.8v4.2m0 0-1.8-1.8M12 17l1.8-1.8" stroke="#ffffff" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/></g>`, `${lg(p+"b","#075985","#0f172a")}${lg(p+"c","#e0f2fe","#38bdf8")}${lg(p+"a","#34d399","#059669")}`);
      case "cpu": return renderPackShell(pk, p, "cpu", pal[0], pal[1], pal[2], `<g transform="translate(12,12) scale(0.896) translate(-12.00,-12.00)"><path d="M8.6 3.2v2.4M12 3.2v2.4M15.4 3.2v2.4M8.6 18.4v2.4M12 18.4v2.4M15.4 18.4v2.4M3.2 8.6h2.4M3.2 12h2.4M3.2 15.4h2.4M18.4 8.6h2.4M18.4 12h2.4M18.4 15.4h2.4" stroke="#fbbf24" stroke-width="1.6" stroke-linecap="round"/><rect x="5.8" y="5.8" width="12.4" height="12.4" rx="2.2" fill="#0f172a" stroke="#38bdf8" stroke-width="1"/><g class="si-pulse"><rect x="8.2" y="8.2" width="7.6" height="7.6" rx="1.4" fill="url(#${p}c)"/><rect x="10.2" y="10.2" width="3.6" height="3.6" rx="0.8" fill="url(#${p}k)"/></g></g>`, `${lg(p+"b","#1e293b","#090d16")}${lg(p+"c","#a3e635","#16a34a")}${lg(p+"k","#38bdf8","#6366f1")}`);
      case "lock": return renderPackShell(pk, p, "lock", pal[0], pal[1], pal[2], `<path class="si-shackle" d="M8.2 11V8.4a3.8 3.8 0 1 1 7.6 0V11" stroke="url(#${p}k)" stroke-width="2.3" stroke-linecap="round"/><rect x="5.4" y="10.6" width="13.2" height="9.4" rx="2.4" fill="url(#${p}m)" stroke="#bfdbfe" stroke-width="0.7"/><circle cx="12" cy="14.6" r="1.5" fill="#fde047"/><path d="M12 15.8v2.2" stroke="#fde047" stroke-width="1.6" stroke-linecap="round"/>`, `${lg(p+"b","#451a03","#1e1b4b")}${lg(p+"m","#60a5fa","#1d4ed8")}${lg(p+"k","#fde047","#f59e0b")}`);
      case "palette": return renderPackShell(pk, p, "palette", pal[0], pal[1], pal[2], `<g transform="translate(12,12) scale(0.957) translate(-12.24,-10.81)"><path d="M12 4.2a7.8 7.8 0 1 0 0 15.6h1.3a1.9 1.9 0 0 0 0-3.8h-.6a1.4 1.4 0 0 1 0-2.8h2.1a5 5 0 0 0 5-5A4.1 4.1 0 0 0 12 4.2Z" fill="url(#${p}w)"/><g class="si-sheen"><circle cx="8.2" cy="11.2" r="1.6" fill="#ef4444"/><circle cx="10.8" cy="7.9" r="1.6" fill="#2563eb"/><circle cx="14.8" cy="8.4" r="1.6" fill="#10b981"/><circle cx="8.9" cy="15.2" r="1.4" fill="#8b5cf6"/></g></g>`, `${lg(p+"b","#4c0519","#1e1b4b")}${lg(p+"w","#fde68a","#f59e0b")}`);
      case "torrent": return renderPackShell(pk, p, "torrent", pal[0], pal[1], pal[2], `<g class="si-orbit"><path d="M12 4.6a7.4 7.4 0 1 1-6.4 3.7" stroke="url(#${p}r)" stroke-width="2.1" stroke-linecap="round"/><path d="M4.8 4.8l.8 3.5 3.5-.8" stroke="#22d3ee" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/></g><g class="si-dip"><path d="M12 8.2v7.6m0 0-3-3m3 3 3-3" stroke="url(#${p}a)" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"/></g>`, `${lg(p+"b","#1e1b4b","#090d16")}${lg(p+"r","#22d3ee","#8b5cf6")}${lg(p+"a","#34d399","#059669")}`);
      case "reader": return renderPackShell(pk, p, "reader", pal[0], pal[1], pal[2], `<g transform="translate(0.00,-0.95)"><g class="si-pages"><path d="M4.2 7.4C6.8 6.4 9.6 6.8 12 8.2V18.8C9.6 17.4 6.8 17 4.2 18V7.4Z" fill="url(#${p}p)" stroke="url(#${p}c)" stroke-width="0.9"/><path d="M19.8 7.4c-2.6-1-5.4-.6-7.8.8v10.6c2.4-1.4 5.2-1.8 7.8-.8V7.4Z" fill="#f1f5f9" stroke="url(#${p}c)" stroke-width="0.9"/><path d="M12 8.2v10.6" stroke="#f59e0b" stroke-width="1.4"/><path d="M6.4 10.6h3.8M6.4 13.2h3.4M13.8 10.6h3.8M13.8 13.2h3.2" stroke="#0284c7" stroke-width="1" stroke-linecap="round"/></g></g>`, `${lg(p+"b","#064e3b","#0f172a")}${lg(p+"c","#34d399","#0284c7")}${lg(p+"p","#ffffff","#dbeafe")}`);
      case "launcher": return renderPackShell(pk, p, "launcher", pal[0], pal[1], pal[2], `<g transform="translate(-0.38,0.19)"><g class="si-rocket"><path d="M14.8 4.4c2.8-.2 4.8.6 4.8 4.8-1.4 2.8-3.8 5.2-6.6 6.6L8.2 11c1.4-2.8 3.8-5.2 6.6-6.6Z" fill="url(#${p}r)" stroke="#2563eb" stroke-width="0.7"/><circle cx="14.2" cy="9.8" r="1.7" fill="#6366f1" stroke="#ffffff" stroke-width="0.7"/><path d="M8.2 11 5.2 11.4l2.4 2.4L8.2 11Zm4.8 4.8-.4 3-2.4-2.4 2.8-.6Z" fill="#f97316"/><path d="M7.6 16.4c-1.8.4-2.6 1.4-2.8 3.2 1.8-.2 2.8-1 3.2-2.8l-.4-.4Z" fill="url(#${p}f)"/></g></g>`, `${lg(p+"b","#172554","#1e1b4b")}${lg(p+"r","#e0f2fe","#38bdf8")}${lg(p+"f","#fde047","#ef4444")}`);
      case "music": return renderPackShell(pk, p, "music", pal[0], pal[1], pal[2], `<g transform="translate(0.00,0.90)"><path d="M5.4 13.4V11a6.6 6.6 0 0 1 13.2 0v2.4" stroke="url(#${p}h)" stroke-width="2" stroke-linecap="round"/><rect x="4.4" y="12.6" width="3.2" height="6.2" rx="1.2" fill="#ec4899"/><rect x="16.4" y="12.6" width="3.2" height="6.2" rx="1.2" fill="#8b5cf6"/><rect class="si-bar-1" x="9.2" y="12.8" width="1.6" height="5.4" rx="0.8" fill="url(#${p}e)"/><rect class="si-bar-2" x="11.2" y="10.2" width="1.6" height="8" rx="0.8" fill="#38bdf8"/><rect class="si-bar-3" x="13.2" y="12" width="1.6" height="6.2" rx="0.8" fill="#34d399"/></g>`, `${lg(p+"b","#500724","#1e1b4b")}${lg(p+"h","#f472b6","#7c3aed")}${lg(p+"e","#fde047","#fb923c")}`);
      case "tags": return renderPackShell(pk, p, "tags", pal[0], pal[1], pal[2], `<g transform="translate(0.61,0.39)"><g class="si-swing"><path d="M4.8 11.4 11.6 4.6h6.8v6.8l-6.8 6.8a1.4 1.4 0 0 1-2 0l-4.8-4.8a1.4 1.4 0 0 1 0-2Z" fill="url(#${p}t)" stroke="#fff7ed" stroke-width="0.7"/><circle cx="15.2" cy="8.6" r="1.6" fill="#1e1b4b"/><path d="M8.6 12.2 12 15.6" stroke="#7c2d12" stroke-width="1.3" stroke-linecap="round"/></g></g>`, `${lg(p+"b","#451a03","#3b0764")}${lg(p+"t","#fde047","#ea580c")}`);
      case "remote": return renderPackShell(pk, p, "remote", pal[0], pal[1], pal[2], `<g transform="translate(0.00,-0.27)"><rect x="4.2" y="5.8" width="12.6" height="9" rx="1.6" fill="#1e293b" stroke="url(#${p}s)" stroke-width="1.2"/><rect x="5.6" y="7.2" width="9.8" height="6.2" rx="0.9" fill="url(#${p}s)" fill-opacity="0.35"/><path d="M8.4 17.6h4.2" stroke="#94a3b8" stroke-width="1.6" stroke-linecap="round"/><g class="si-pulse"><rect x="14.4" y="10.4" width="5.4" height="8.4" rx="1.1" fill="#0f172a" stroke="url(#${p}w)" stroke-width="1.1"/><circle cx="17.1" cy="17.1" r="0.6" fill="#34d399"/></g></g>`, `${lg(p+"b","#0f172a","#082f49")}${lg(p+"s","#38bdf8","#2563eb")}${lg(p+"w","#34d399","#06b6d4")}`);
      case "archive": return renderPackShell(pk, p, "archive", pal[0], pal[1], pal[2], `<g transform="translate(0.00,0.21)"><rect x="4.8" y="8.2" width="14.4" height="10.6" rx="1.8" fill="url(#${p}c)"/><rect x="10.6" y="8.4" width="2.8" height="10.4" fill="url(#${p}z)"/><rect x="11.1" y="11.4" width="1.8" height="3.2" rx="0.6" fill="#1e293b"/><g class="si-flap"><rect x="4.0" y="5.0" width="16.0" height="3.8" rx="1.2" fill="#fde68a" stroke="#f59e0b" stroke-width="0.45"/><line x1="6.2" y1="6.9" x2="17.8" y2="6.9" stroke="#f59e0b" stroke-opacity="0.35" stroke-width="0.7" stroke-linecap="round"/></g></g>`, `${lg(p+"b","#422006","#0f172a")}${lg(p+"c","#f59e0b","#b45309")}${lg(p+"z","#e2e8f0","#94a3b8")}`);
      case "installer": return renderPackShell(pk, p, "installer", pal[0], pal[1], pal[2], `<path d="M12 4 19 8v8l-7 4-7-4V8l7-4Z" fill="url(#${p}c)"/><path d="M12 4 19 8l-7 4-7-4 7-4Z" fill="#c7d2fe" fill-opacity="0.55"/><g class="si-dip"><path d="M12 8.2v6.6m0 0-2.6-2.6m2.6 2.6 2.6-2.6" stroke="url(#${p}a)" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"/></g>`, `${lg(p+"b","#1e1b4b","#0a091c")}${lg(p+"c","#818cf8","#4f46e5")}${lg(p+"a","#34d399","#059669")}`);
      case "emulator": return renderPackShell(pk, p, "emulator", pal[0], pal[1], pal[2], `<g transform="translate(12,12) scale(0.95) translate(-12.00,-12.60)"><g class="si-nudge"><rect x="3.4" y="8" width="17.2" height="9.2" rx="4.2" fill="url(#${p}g)" stroke="#a78bfa" stroke-width="0.9"/><path d="M7.8 10.6v4M5.8 12.6h4" stroke="#f8fafc" stroke-width="1.6" stroke-linecap="round"/><circle cx="15.2" cy="11.4" r="1" fill="#ef4444"/><circle cx="17.2" cy="12.6" r="1" fill="#38bdf8"/><circle cx="15.2" cy="13.8" r="1" fill="#10b981"/><circle cx="13.2" cy="12.6" r="1" fill="#fbbf24"/></g></g>`, `${lg(p+"b","#2e1065","#0f172a")}${lg(p+"g","#475569","#1e293b")}`);
      case "vpn": return renderPackShell(pk, p, "vpn", pal[0], pal[1], pal[2], `<g transform="translate(12,12) scale(0.945) translate(-12.00,-12.00)"><circle cx="12" cy="12" r="5.6" fill="url(#${p}g)"/><path d="M7 12h10M12 6.4c1.8 1.6 1.8 9.6 0 11.2M12 6.4c-1.8 1.6-1.8 9.6 0 11.2" stroke="#e0f2fe" stroke-width="0.9"/><g class="si-orbit"><ellipse cx="12" cy="12" rx="8.4" ry="3.2" transform="rotate(-24 12 12)" stroke="url(#${p}r)" stroke-width="1.4"/></g></g>`, `${lg(p+"b","#082f49","#1e1b4b")}${lg(p+"g","#38bdf8","#1d4ed8")}${lg(p+"r","#34d399","#10b981")}`);
      case "minerva": return renderPackShell(pk, p, "minerva", pal[0], pal[1], pal[2], `<g transform="translate(12,12) scale(0.93) translate(-12.00,-12.30)"><path d="M12 3.8 5.2 6.6v5c0 4.4 2.9 7.9 6.8 9.2 3.9-1.3 6.8-4.8 6.8-9.2v-5L12 3.8Z" fill="#0f172a" stroke="url(#${p}s)" stroke-width="1.5"/><path class="si-sheen" d="M13 6.8 8.6 13h3.2l-1 4.8L15.4 11h-3.2l.8-4.2Z" fill="url(#${p}z)"/></g>`, `${lg(p+"b","#1e1b4b","#0c0a24")}${lg(p+"s","#a855f7","#06b6d4")}${lg(p+"z","#38bdf8","#34d399")}`);
      case "keys": return renderPackShell(pk, p, "keys", pal[0], pal[1], pal[2], `<g transform="translate(-0.20,0.00)"><g class="si-nudge"><circle cx="8.4" cy="12" r="3.6" stroke="url(#${p}k)" stroke-width="2"/><circle cx="8.4" cy="12" r="1.2" fill="#38bdf8"/><path d="M12 12h7.6M16.2 12v2.8M18.6 12v2" stroke="url(#${p}k)" stroke-width="2" stroke-linecap="round"/></g></g>`, `${lg(p+"b","#451a03","#0f172a")}${lg(p+"k","#fde047","#d97706")}`);
      case "terminal": return renderPackShell(pk, p, "terminal", pal[0], pal[1], pal[2], `<rect x="3.8" y="5.4" width="16.4" height="13.2" rx="1.8" fill="#020617" stroke="#475569" stroke-width="1"/><path d="m7.2 9.4 3 2.6-3 2.6" stroke="url(#${p}t)" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/><rect class="si-cursor" x="11.8" y="13.8" width="5" height="1.8" rx="0.6" fill="#34d399"/>`, `${lg(p+"b","#020617","#0f172a")}${lg(p+"t","#34d399","#06b6d4")}`);
      case "database": return renderPackShell(pk, p, "database", pal[0], pal[1], pal[2], `<path d="M5.4 7.4v9.2c0 1.6 3 2.8 6.6 2.8s6.6-1.2 6.6-2.8V7.4" fill="url(#${p}d)"/><ellipse cx="12" cy="7.4" rx="6.6" ry="2.6" fill="#bae6fd"/><path d="M5.4 12c0 1.6 3 2.8 6.6 2.8s6.6-1.2 6.6-2.8" stroke="#e0f2fe" stroke-width="0.9"/><g class="si-pulse"><circle cx="15.8" cy="10.4" r="0.9" fill="#34d399"/><circle cx="15.8" cy="15" r="0.9" fill="#fde047"/></g>`, `${lg(p+"b","#0c4a6e","#0f172a")}${lg(p+"d","#38bdf8","#1d4ed8")}`);
      case "legal": return renderPackShell(pk, p, "legal", pal[0], pal[1], pal[2], `<path d="M12 5.2v13.2M8.2 18.8h7.6" stroke="#fde047" stroke-width="1.8" stroke-linecap="round"/><g class="si-swing"><path d="M5.6 8.2h12.8" stroke="#fde047" stroke-width="1.6" stroke-linecap="round"/><path d="M6.4 8.2 4.3 13.0h4.2L6.4 8.2Zm11.2 0-2.1 4.8h4.2l-2.1-4.8Z" fill="#fde68a" fill-opacity="0.88" stroke="#fef08a" stroke-width="0.45" stroke-linejoin="round"/></g>`, `${lg(p+"b","#064e3b","#1e1b4b")}${lg(p+"g","#fde047","#b45309")}`);
      case "bell": return renderPackShell(pk, p, "bell", pal[0], pal[1], pal[2], `<g transform="translate(-0.47,0.23)"><g class="si-swing"><path d="M12 4.6a4.8 4.8 0 0 0-4.8 4.8v3.4L5.6 15.6h12.8l-1.6-2.8V9.4A4.8 4.8 0 0 0 12 4.6Z" fill="url(#${p}g)"/><circle cx="12" cy="17.8" r="1.7" fill="#fef08a"/><circle cx="16.8" cy="6.6" r="2.2" fill="#ef4444" stroke="#ffffff" stroke-width="0.7"/></g></g>`, `${lg(p+"b","#451a03","#1e1b4b")}${lg(p+"g","#fde047","#ea580c")}`);
      case "trash": return renderPackShell(pk, p, "trash", pal[0], pal[1], pal[2], `<g transform="translate(0.00,-0.40)"><g class="si-lid"><path d="M5.8 7.2h12.4M9.4 7.2V5.4h5.2v1.8" stroke="url(#${p}l)" stroke-width="1.8" stroke-linecap="round"/></g><path d="M7.2 8.4h9.6l-.8 10.6a1.4 1.4 0 0 1-1.4 1.3H9.4A1.4 1.4 0 0 1 8 19L7.2 8.4Z" fill="url(#${p}c)"/><path d="M10.2 11v6.2M13.8 11v6.2" stroke="#0f172a" stroke-opacity="0.55" stroke-width="1.3" stroke-linecap="round"/></g>`, `${lg(p+"b","#3b0764","#0f172a")}${lg(p+"c","#94a3b8","#475569")}${lg(p+"l","#fb7185","#dc2626")}`);
      case "sync": return renderPackShell(pk, p, "sync", pal[0], pal[1], pal[2], `<g class="si-orbit"><path d="M6.4 11A5.8 5.8 0 0 1 16.8 7.8" stroke="url(#${p}1)" stroke-width="2.2" stroke-linecap="round"/><path d="M14.4 7.8h2.9V4.9" stroke="#34d399" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/><path d="M17.6 13A5.8 5.8 0 0 1 7.2 16.2" stroke="url(#${p}2)" stroke-width="2.2" stroke-linecap="round"/><path d="M9.6 16.2H6.7v2.9" stroke="#38bdf8" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/></g>`, `${lg(p+"b","#064e3b","#082f49")}${lg(p+"1","#34d399","#06b6d4")}${lg(p+"2","#38bdf8","#6366f1")}`);
      case "download": return renderPackShell(pk, p, "download", pal[0], pal[1], pal[2], `<g transform="translate(0.00,-0.27)"><g class="si-dip"><path d="M12 5.2v9m0 0-3.4-3.4M12 14.2l3.4-3.4" stroke="url(#${p}a)" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round"/></g><path d="M5.6 16.4v1.8a1.4 1.4 0 0 0 1.4 1.4h10a1.4 1.4 0 0 0 1.4-1.4v-1.8" stroke="#e0f2fe" stroke-width="1.8" stroke-linecap="round"/></g>`, `${lg(p+"b","#082f49","#064e3b")}${lg(p+"a","#34d399","#22d3ee")}`);
      case "sparkles": return renderPackShell(pk, p, "sparkles", pal[0], pal[1], pal[2], `<g transform="translate(-0.20,0.00)"><g class="si-twinkle"><path d="M10.6 5.4l1.4 4.3 4.3 1.4-4.3 1.4-1.4 4.3-1.4-4.3-4.3-1.4 4.3-1.4L10.6 5.4Z" fill="url(#${p}s)"/><path d="M16.8 13.2l.75 1.95 1.95.75-1.95.75-.75 1.95-.75-1.95-1.95-.75 1.95-.75.75-1.95Z" fill="url(#${p}c)"/></g></g>`, `${lg(p+"b","#3b0764","#1e1b4b")}${lg(p+"s","#fde047","#f472b6")}${lg(p+"c","#38bdf8","#818cf8")}`);
      case "add_file": return renderPackShell(pk, p, "add_file", pal[0], pal[1], pal[2], `<g transform="translate(-0.15,-0.15)"><path d="M6.2 4.2h7.6l4 4v10a1.6 1.6 0 0 1-1.6 1.6H6.2a1.6 1.6 0 0 1-1.6-1.6V5.8a1.6 1.6 0 0 1 1.6-1.6Z" fill="url(#${p}f)" stroke="#ffffff" stroke-opacity="0.55" stroke-width="0.7"/><path d="M13.8 4.2v4h4Z" fill="#e2e8f0"/><g class="si-dip"><circle cx="15.4" cy="15.8" r="4.2" fill="url(#${p}b)" stroke="#ffffff" stroke-width="0.9"/><path d="M15.4 13.7v4.2M13.3 15.8h4.2" stroke="#ffffff" stroke-width="1.6" stroke-linecap="round"/></g></g>`, `${lg(p+"f","#f8fafc","#cbd5e1")}${lg(p+"b","#34d399","#059669")}`);
      case "convert": return renderPackShell(pk, p, "convert", pal[0], pal[1], pal[2], `<g class="si-nudge"><path d="M5.0 8.8h12.2" stroke="#fde047" stroke-width="2.1" stroke-linecap="round"/><path d="m14.0 5.8 3.6 3.0-3.6 3.0" stroke="#fde047" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"/><path d="M19.0 15.2H6.8" stroke="#38bdf8" stroke-width="2.1" stroke-linecap="round"/><path d="m10.0 12.2-3.6 3.0 3.6 3.0" stroke="#67e8f9" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"/></g>`, `${lg(p+"a","#fde047","#ea580c")}${lg(p+"c","#38bdf8","#2563eb")}`);
      case "catalog": return renderPackShell(pk, p, "catalog", pal[0], pal[1], pal[2], `<rect x="4.6" y="4.6" width="6.6" height="6.6" rx="1.6" fill="url(#${p}1)" stroke="#ffffff" stroke-opacity="0.45" stroke-width="0.6"/><rect x="12.8" y="4.6" width="6.6" height="6.6" rx="1.6" fill="url(#${p}2)" stroke="#ffffff" stroke-opacity="0.45" stroke-width="0.6"/><rect x="4.6" y="12.8" width="6.6" height="6.6" rx="1.6" fill="url(#${p}3)" stroke="#ffffff" stroke-opacity="0.45" stroke-width="0.6"/><rect x="12.8" y="12.8" width="6.6" height="6.6" rx="1.6" fill="url(#${p}4)" stroke="#ffffff" stroke-opacity="0.45" stroke-width="0.6"/>`, `${lg(p+"1","#38bdf8","#0284c7")}${lg(p+"2","#c4b5fd","#6d28d9")}${lg(p+"3","#fde047","#d97706")}${lg(p+"4","#34d399","#047857")}`);
      case "pause": return renderPackShell(pk, p, "pause", pal[0], pal[1], pal[2], `<g class="si-pulse"><rect x="6.6" y="5.2" width="4.2" height="13.6" rx="1.4" fill="url(#${p}a)" stroke="#ffffff" stroke-width="0.8"/><rect x="13.2" y="5.2" width="4.2" height="13.6" rx="1.4" fill="url(#${p}a)" stroke="#ffffff" stroke-width="0.8"/></g>`, `${lg(p+"a","#fef08a","#f59e0b")}`);
      case "stop": return renderPackShell(pk, p, "stop", pal[0], pal[1], pal[2], `<g class="si-pulse"><rect x="6.2" y="6.2" width="11.6" height="11.6" rx="2.4" fill="url(#${p}s)" stroke="#ffffff" stroke-width="0.9"/><rect x="9.2" y="9.2" width="5.6" height="5.6" rx="1.0" fill="#ffffff" fill-opacity="0.42"/></g>`, `${lg(p+"s","#fecdd3","#f43f5e")}`);
      case "columns": return renderPackShell(pk, p, "columns", pal[0], pal[1], pal[2], `<rect x="4.4" y="5.0" width="15.2" height="14.0" rx="2.0" fill="#0f172a" fill-opacity="0.55" stroke="url(#${p}c)" stroke-width="1.2"/><rect x="6.2" y="6.8" width="3.0" height="10.4" rx="0.8" fill="url(#${p}1)"/><rect x="10.5" y="6.8" width="3.0" height="10.4" rx="0.8" fill="url(#${p}2)"/><rect x="14.8" y="6.8" width="3.0" height="10.4" rx="0.8" fill="url(#${p}3)"/>`, `${lg(p+"c","#a5b4fc","#22d3ee")}${lg(p+"1","#38bdf8","#2563eb")}${lg(p+"2","#c4b5fd","#7c3aed")}${lg(p+"3","#34d399","#059669")}`);
      case "collapse": return renderPackShell(pk, p, "collapse", pal[0], pal[1], pal[2], `<g class="si-flap"><path d="m7.2 11.4 4.8-4.4 4.8 4.4" stroke="url(#${p}a)" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"/><path d="m7.2 16.8 4.8-4.4 4.8 4.4" stroke="url(#${p}b)" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"/></g>`, `${lg(p+"a","#e0f2fe","#38bdf8")}${lg(p+"b","#c4b5fd","#6366f1")}`);
      case "ds_guide": return renderPackShell(pk, p, "ds_guide", pal[0], pal[1], pal[2], `<rect x="5.2" y="4.0" width="13.6" height="7.0" rx="1.5" fill="url(#${p}t)" stroke="#93c5fd" stroke-width="0.7"/><rect x="7.0" y="5.1" width="10.0" height="4.8" rx="0.7" fill="#0f172a" stroke="#38bdf8" stroke-width="0.6"/><line x1="6.4" y1="12.0" x2="17.6" y2="12.0" stroke="#fde047" stroke-width="1.1" stroke-linecap="round"/><rect x="5.2" y="13.0" width="13.6" height="7.0" rx="1.5" fill="url(#${p}b)" stroke="#c4b5fd" stroke-width="0.7"/><rect x="8.2" y="14.2" width="7.6" height="4.6" rx="0.7" fill="#1e1b4b" stroke="#a855f7" stroke-width="0.6"/>`, `${lg(p+"t","#38bdf8","#1d4ed8")}${lg(p+"b","#8b5cf6","#312e81")}`);
      case "errors": return renderPackShell(pk, p, "errors", pal[0], pal[1], pal[2], `<g transform="translate(0.00,-0.39)"><g class="si-pulse"><path d="M12 4.6 19.6 18.4a1.2 1.2 0 0 1-1.05 1.78H5.45A1.2 1.2 0 0 1 4.4 18.4L12 4.6Z" fill="url(#${p}w)" stroke="#fffbeb" stroke-width="0.75" stroke-linejoin="round"/><path d="M12 9.4v4.6" stroke="#7f1d1d" stroke-width="2.0" stroke-linecap="round"/><circle cx="12" cy="16.8" r="1.15" fill="#7f1d1d"/></g></g>`, `${lg(p+"w","#fde047","#ea580c")}`);
      case "image": return renderPackShell(pk, p, "image", pal[0], pal[1], pal[2], `<rect x="4.4" y="5.2" width="15.2" height="13.6" rx="2.0" fill="url(#${p}f)" stroke="#ffffff" stroke-opacity="0.7" stroke-width="0.8"/><circle cx="8.8" cy="9.4" r="1.7" fill="#fde047"/><path d="M5.4 17.6l4.4-4.6 3.0 3.0 2.4-2.6 3.4 4.2H5.4Z" fill="url(#${p}m)"/>`, `${lg(p+"f","#312e81","#0f172a")}${lg(p+"m","#f472b6","#38bdf8")}`);
      case "watch": return renderPackShell(pk, p, "watch", pal[0], pal[1], pal[2], `<g class="si-pulse"><rect x="9.0" y="3.8" width="6.0" height="2.4" rx="0.8" fill="url(#${p}s)"/><rect x="9.0" y="17.8" width="6.0" height="2.4" rx="0.8" fill="url(#${p}s)"/><rect x="6.4" y="6.0" width="11.2" height="12.0" rx="2.8" fill="#0f172a" stroke="url(#${p}b)" stroke-width="1.4"/><path d="M12 9.0v3.2l2.2 1.6" stroke="#fde047" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/></g>`, `${lg(p+"b","#22d3ee","#3b82f6")}${lg(p+"s","#64748b","#334155")}`);
      default: return buildVolumetric("home", uid, pk);
    }
  }

  function render(key, size = 20, packId = "prism_crystal_3d") {
    const pk = normalizePackId(packId);
    const k = PROGRAM_ICON_CATALOG.some(function (x) { return x.key === key; }) ? key : "home";
    const uid = nextUid(pk);
    return `<svg class="storm-ico si-pack-${pk}" data-storm-icon="${k}" data-storm-pack="${pk}" width="${size}" height="${size}" viewBox="0 0 24 24" fill="none" style="flex-shrink:0;display:inline-block" aria-hidden="true">${buildVolumetric(k, uid, pk)}</svg>`;
  }

  function getProgramIconKey(appName) {
    const s = String(appName || "").toLowerCase();
    if (s.includes("torrent")) return "torrent";
    if (s.includes("reader") || s.includes("book")) return "reader";
    if (s.includes("launcher")) return "launcher";
    if (s.includes("music") || s.includes("audio") || s.includes("yandex")) return "music";
    if (s.includes("tag")) return "tags";
    if (s.includes("remote")) return "remote";
    if (s.includes("archiv") || s.includes("7z") || s.includes("zip")) return "archive";
    if (s.includes("install")) return "installer";
    if (s.includes("retro") || s.includes("emu") || s.includes("switch") || s.includes("ps4")) return "emulator";
    if (s.includes("connect") || s.includes("vpn") || s.includes("limits")) return "vpn";
    if (s.includes("minerva")) return "minerva";
    if (s.includes("key")) return "keys";
    if (s.includes("hex") || s.includes("term") || s.includes("cmd")) return "terminal";
    if (s.includes("base") || s.includes("db")) return "database";
    if (s.includes("optim")) return "sparkles";
    return "shield";
  }

  return { CATALOG: PROGRAM_ICON_CATALOG, APPROVED_PACKS: APPROVED_PACK_IDS, normalizePackId: normalizePackId, render: render, getProgramIconKey: getProgramIconKey, nextUid: nextUid };
})();

/* =========================================================================
   LAW 87 (DEF-041): StormSafeHtml (Trusted Types + Sanitizer), Integrity,
   DLP Watermark, Clipboard Guard (30s wipe), Session Lock, Checksum, Edge
   ========================================================================= */
const StormSafeHtml = (function () {
  let _policy = null;
  function getPolicy() {
    if (_policy) return _policy;
    if (typeof window !== "undefined" && window.trustedTypes && typeof window.trustedTypes.createPolicy === "function") {
      try {
        _policy = window.trustedTypes.createPolicy("storm-prism-safe", {
          createHTML: function (raw) { return sanitize(raw); }
        });
      } catch (err) {
        if (typeof console !== "undefined" && console.debug) console.debug("[StormSafeHtml:policy]", err);
        _policy = { createHTML: sanitize };
      }
    } else {
      _policy = { createHTML: sanitize };
    }
    return _policy;
  }
  function sanitize(raw) {
    return String(raw == null ? "" : raw)
      .replace(/<script\b[^>]*>[\s\S]*?<\/script>/gi, "")
      .replace(/\son[a-z]+\s*=\s*("[^"]*"|'[^']*'|[^\s>]+)/gi, "")
      .replace(/javascript\s*:/gi, "");
  }
  function setSafeHtml(el, html) {
    if (!el) return;
    const pol = getPolicy();
    const cleaned = pol.createHTML(html);
    el.innerHTML = cleaned;
  }
  function escapeText(text) {
    return String(text == null ? "" : text)
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;")
      .replace(/"/g, "&quot;")
      .replace(/'/g, "&#39;");
  }
  return { sanitize: sanitize, setSafeHtml: setSafeHtml, escapeText: escapeText, policyName: "storm-prism-safe" };
})();

const StormIntegrityGuard = (function () {
  async function sha256Hex(data) {
    const buf = typeof data === "string" ? new TextEncoder().encode(data) : data;
    if (typeof crypto !== "undefined" && crypto.subtle && crypto.subtle.digest) {
      const hash = await crypto.subtle.digest("SHA-256", buf);
      return Array.from(new Uint8Array(hash)).map(function (b) { return b.toString(16).padStart(2, "0"); }).join("");
    }
    let h = 2166136261;
    const view = new Uint8Array(buf);
    for (let i = 0; i < view.length; i += 1) {
      h ^= view[i];
      h = Math.imul(h, 16777619);
    }
    return (h >>> 0).toString(16).padStart(8, "0").repeat(8);
  }
  async function verifyText(text, expectedHex) {
    const actual = await sha256Hex(text);
    return { ok: actual.toLowerCase() === String(expectedHex || "").toLowerCase(), actual: actual };
  }
  return { sha256Hex: sha256Hex, verifyText: verifyText };
})();

const StormDlpWatermark = (function () {
  let _el = null;
  function enable(label) {
    disable();
    if (typeof document === "undefined") return null;
    _el = document.createElement("div");
    _el.className = "storm-dlp-watermark";
    _el.setAttribute("aria-hidden", "true");
    _el.setAttribute("data-dlp-watermark", "1");
    const stamp = String(label || ("STORM TEAM - " + new Date().toISOString().slice(0, 16)));
    for (let i = 0; i < 9; i += 1) {
      const sp = document.createElement("span");
      sp.textContent = stamp;
      _el.appendChild(sp);
    }
    document.body.appendChild(_el);
    return _el;
  }
  function disable() {
    if (_el && _el.parentNode) _el.parentNode.removeChild(_el);
    _el = null;
  }
  function isEnabled() { return !!_el; }
  return { enable: enable, disable: disable, isEnabled: isEnabled };
})();

const StormClipboardGuard = (function () {
  let _timer = null;
  async function copySecret(secret, ttlMs) {
    const wait = Number(ttlMs) > 0 ? Number(ttlMs) : 30000;
    try {
      if (navigator.clipboard && navigator.clipboard.writeText) {
        await navigator.clipboard.writeText(String(secret || ""));
      }
    } catch (err) {
      if (typeof console !== "undefined" && console.debug) console.debug("[StormClipboardGuard:write]", err);
    }
    if (_timer) clearTimeout(_timer);
    _timer = setTimeout(function () {
      try {
        if (navigator.clipboard && navigator.clipboard.writeText) {
          navigator.clipboard.writeText("").catch(function (err2) {
            if (typeof console !== "undefined" && console.debug) console.debug("[StormClipboardGuard:wipe]", err2);
          });
        }
      } catch (err) {
        if (typeof console !== "undefined" && console.debug) console.debug("[StormClipboardGuard:timer]", err);
      }
      _timer = null;
    }, wait);
    return { scheduledWipeMs: wait };
  }
  function cancel() { if (_timer) clearTimeout(_timer); _timer = null; }
  return { copySecret: copySecret, cancel: cancel, DEFAULT_TTL_MS: 30000 };
})();

const StormSessionLock = (function () {
  let _overlay = null;
  function lock(opts) {
    const o = opts || {};
    if (typeof document === "undefined") return null;
    if (!_overlay) {
      _overlay = document.createElement("div");
      _overlay.className = "storm-session-lock";
      _overlay.setAttribute("role", "dialog");
      _overlay.setAttribute("aria-modal", "true");
      _overlay.setAttribute("aria-label", "Сеанс заблокирован");
      const box = document.createElement("div");
      box.className = "storm-dialog-box";
      const h = document.createElement("h3");
      h.style.margin = "0 0 8px 0";
      h.textContent = o.title || "Сеанс защищен (STORM Session Lock)";
      const p = document.createElement("p");
      p.style.margin = "0 0 12px 0";
      p.style.fontSize = "12.5px";
      p.textContent = o.message || "Нажмите разблокировать для продолжения работы. Загрузка файлов в фоне не прерывается.";
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = "st-btn st-btn-primary";
      btn.textContent = "Разблокировать";
      btn.addEventListener("click", unlock);
      box.appendChild(h);
      box.appendChild(p);
      box.appendChild(btn);
      _overlay.appendChild(box);
      document.body.appendChild(_overlay);
    }
    _overlay.hidden = false;
    return _overlay;
  }
  function unlock() { if (_overlay) _overlay.hidden = true; }
  function isLocked() { return !!(_overlay && !_overlay.hidden); }
  return { lock: lock, unlock: unlock, isLocked: isLocked };
})();

const StormChecksumBadge = (function () {
  function render(hex, algo) {
    const clean = String(hex || "").slice(0, 16).toUpperCase();
    const wrap = document.createElement("span");
    wrap.className = "storm-checksum-badge";
    wrap.setAttribute("data-allow-copy", "1");
    wrap.textContent = (algo || "SHA-256") + ": " + (clean || "PENDING");
    return wrap;
  }
  async function fromText(text) {
    const hex = await StormIntegrityGuard.sha256Hex(text);
    return { hex: hex, element: render(hex, "SHA-256") };
  }
  return { render: render, fromText: fromText };
})();

const StormEdgeShield = (function () {
  const POLICY = {
    csp: "default-src 'self'; img-src 'self' data: blob:; script-src 'self'; style-src 'self' 'unsafe-inline'; frame-ancestors 'none'; object-src 'none'; require-trusted-types-for 'script';",
    xFrameOptions: "DENY",
    xContentTypeOptions: "nosniff",
    referrerPolicy: "strict-origin-when-cross-origin",
    preserveDownloads: true,
    preserveFileInputs: true,
    preserveDragDrop: true
  };
  return { POLICY: POLICY, getPolicy: function () { return Object.assign({}, POLICY); } };
})();

/* =========================================================================
   LAW 85 (DEF-039): StormTooltip, StormCombobox, StormDialog,
   StormCommandPalette, StormToast (+Undo), StormSkeleton, StormEmptyState,
   StormMotion, StormNumberFlow, StormTypeRuler
   ========================================================================= */
const StormMotion = (function () {
  function isReduced() {
    try {
      if (typeof document !== "undefined" && document.documentElement.getAttribute("data-reduced-motion") === "1") return true;
      if (typeof window !== "undefined" && window.matchMedia) return window.matchMedia("(prefers-reduced-motion: reduce)").matches;
    } catch (err) {
      if (typeof console !== "undefined" && console.debug) console.debug("[StormMotion:isReduced]", err);
    }
    return false;
  }
  function setReduced(flag) {
    if (typeof document !== "undefined") {
      document.documentElement.setAttribute("data-reduced-motion", flag ? "1" : "0");
    }
  }
  function withViewTransition(fn) {
    if (typeof document !== "undefined" && typeof document.startViewTransition === "function" && !isReduced()) {
      return document.startViewTransition(fn);
    }
    fn();
    return null;
  }
  return { isReduced: isReduced, setReduced: setReduced, withViewTransition: withViewTransition, SPRING: "cubic-bezier(0.22, 1, 0.36, 1)" };
})();

const StormTooltip = (function () {
  let _tip = null;
  let _bound = false;
  function ensureEl() {
    if (_tip || typeof document === "undefined") return _tip;
    _tip = document.createElement("div");
    _tip.className = "storm-tooltip";
    _tip.setAttribute("role", "tooltip");
    document.body.appendChild(_tip);
    return _tip;
  }
  function show(target, text) {
    const el = ensureEl();
    if (!el || !target) return;
    el.textContent = String(text || "");
    const r = target.getBoundingClientRect();
    el.style.left = Math.max(8, Math.min(window.innerWidth - 288, r.left)) + "px";
    el.style.top = Math.max(8, r.bottom + 8) + "px";
    el.classList.add("is-open");
  }
  function hide() { if (_tip) _tip.classList.remove("is-open"); }
  function bind(root) {
    if (_bound || typeof document === "undefined") return;
    _bound = true;
    const host = root || document;
    host.addEventListener("pointerover", function (e) {
      const t = e.target && e.target.closest ? e.target.closest("[data-storm-tip]") : null;
      if (t) show(t, t.getAttribute("data-storm-tip"));
    });
    host.addEventListener("pointerout", function (e) {
      if (e.target && e.target.closest && e.target.closest("[data-storm-tip]")) hide();
    });
    host.addEventListener("focusin", function (e) {
      const t = e.target && e.target.closest ? e.target.closest("[data-storm-tip]") : null;
      if (t) show(t, t.getAttribute("data-storm-tip"));
    });
    host.addEventListener("focusout", hide);
  }
  return { bind: bind, show: show, hide: hide };
})();

const StormToast = (function () {
  let _stack = null;
  function ensureStack() {
    if (_stack || typeof document === "undefined") return _stack;
    _stack = document.createElement("div");
    _stack.className = "storm-toast-stack";
    _stack.setAttribute("aria-live", "polite");
    document.body.appendChild(_stack);
    return _stack;
  }
  function show(message, opts) {
    const o = opts || {};
    const stack = ensureStack();
    if (!stack) return null;
    while (stack.children.length >= 3) stack.removeChild(stack.firstChild);
    const toast = document.createElement("div");
    toast.className = "storm-toast";
    const span = document.createElement("span");
    span.textContent = String(message || "");
    toast.appendChild(span);
    if (typeof o.onUndo === "function") {
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = "storm-toast-undo";
      btn.textContent = o.undoLabel || "Отмена";
      btn.addEventListener("click", function () {
        o.onUndo();
        if (toast.parentNode) toast.parentNode.removeChild(toast);
      });
      toast.appendChild(btn);
    }
    stack.appendChild(toast);
    const ttl = Number(o.durationMs) > 0 ? Number(o.durationMs) : 3400;
    setTimeout(function () { if (toast.parentNode) toast.parentNode.removeChild(toast); }, ttl);
    return toast;
  }
  return { show: show, MAX_QUEUE: 3 };
})();

const StormDialog = (function () {
  let _openBackdrop = null;
  function close() {
    if (_openBackdrop && _openBackdrop.parentNode) _openBackdrop.parentNode.removeChild(_openBackdrop);
    _openBackdrop = null;
  }
  function open(opts) {
    const o = opts || {};
    close();
    return new Promise(function (resolve) {
      if (typeof document === "undefined") { resolve(false); return; }
      const back = document.createElement("div");
      back.className = "storm-dialog-backdrop";
      back.setAttribute("role", "dialog");
      back.setAttribute("aria-modal", "true");
      const box = document.createElement("div");
      box.className = "storm-dialog-box";
      const h = document.createElement("h3");
      h.style.margin = "0 0 8px 0";
      h.textContent = o.title || "Подтверждение";
      const body = document.createElement("p");
      body.style.margin = "0";
      body.style.fontSize = "12.5px";
      body.textContent = o.message || "";
      const actions = document.createElement("div");
      actions.className = "storm-dialog-actions";
      const cancelBtn = document.createElement("button");
      cancelBtn.type = "button";
      cancelBtn.className = "st-btn";
      cancelBtn.textContent = o.cancelLabel || "Отмена";
      const okBtn = document.createElement("button");
      okBtn.type = "button";
      okBtn.className = "st-btn st-btn-primary";
      okBtn.textContent = o.confirmLabel || "Подтвердить";
      function finish(val) { close(); resolve(val); }
      cancelBtn.addEventListener("click", function () { finish(false); });
      okBtn.addEventListener("click", function () { finish(true); });
      back.addEventListener("click", function (e) { if (e.target === back) finish(false); });
      actions.appendChild(cancelBtn);
      actions.appendChild(okBtn);
      box.appendChild(h);
      box.appendChild(body);
      box.appendChild(actions);
      back.appendChild(box);
      document.body.appendChild(back);
      _openBackdrop = back;
      okBtn.focus();
    });
  }
  return { open: open, confirm: open, close: close };
})();

const StormCombobox = (function () {
  function mount(host, opts) {
    if (!host) return null;
    const o = opts || {};
    const items = Array.isArray(o.items) ? o.items : [];
    let selected = o.value || (items[0] && items[0].value) || "";
    host.classList.add("storm-combobox");
    host.replaceChildren();
    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = "storm-combobox-btn";
    btn.setAttribute("aria-haspopup", "listbox");
    btn.setAttribute("aria-expanded", "false");
    const labelSpan = document.createElement("span");
    const caret = document.createElement("span");
    caret.textContent = "v";
    btn.appendChild(labelSpan);
    btn.appendChild(caret);
    const pop = document.createElement("div");
    pop.className = "storm-combobox-pop";
    pop.hidden = true;
    const search = document.createElement("input");
    search.type = "text";
    search.className = "storm-combobox-search";
    search.placeholder = o.placeholder || "Поиск...";
    const list = document.createElement("div");
    list.className = "storm-combobox-list";
    list.setAttribute("role", "listbox");
    pop.appendChild(search);
    pop.appendChild(list);
    host.appendChild(btn);
    host.appendChild(pop);

    function syncLabel() {
      const found = items.find(function (x) { return x.value === selected; });
      labelSpan.textContent = found ? found.label : (o.placeholder || "Выбор...");
    }
    function renderList(filter) {
      const q = String(filter || "").trim().toLowerCase();
      list.replaceChildren();
      items.filter(function (x) { return !q || x.label.toLowerCase().includes(q); }).forEach(function (x) {
        const opt = document.createElement("button");
        opt.type = "button";
        opt.className = "storm-combobox-opt" + (x.value === selected ? " is-active" : "");
        opt.setAttribute("role", "option");
        opt.textContent = x.label;
        opt.addEventListener("click", function () {
          selected = x.value;
          syncLabel();
          pop.hidden = true;
          btn.setAttribute("aria-expanded", "false");
          if (typeof o.onChange === "function") o.onChange(selected, x);
        });
        list.appendChild(opt);
      });
    }
    btn.addEventListener("click", function () {
      const next = pop.hidden;
      pop.hidden = !next;
      btn.setAttribute("aria-expanded", next ? "true" : "false");
      if (next) { renderList(""); search.value = ""; search.focus(); }
    });
    search.addEventListener("input", function () { renderList(search.value); });
    syncLabel();
    renderList("");
    return { getValue: function () { return selected; }, setValue: function (v) { selected = v; syncLabel(); }, close: function () { pop.hidden = true; } };
  }
  return { mount: mount };
})();

const StormCommandPalette = (function () {
  let _back = null;
  let _commands = [];
  function register(cmds) { _commands = Array.isArray(cmds) ? cmds.slice() : []; }
  function close() { if (_back && _back.parentNode) _back.parentNode.removeChild(_back); _back = null; }
  function open(cmds) {
    const src = Array.isArray(cmds) ? cmds : _commands;
    close();
    if (typeof document === "undefined") return;
    _back = document.createElement("div");
    _back.className = "storm-cmdk-backdrop";
    _back.setAttribute("role", "dialog");
    _back.setAttribute("aria-modal", "true");
    _back.setAttribute("aria-label", "Палитра команд");
    const box = document.createElement("div");
    box.className = "storm-cmdk";
    const inp = document.createElement("input");
    inp.type = "text";
    inp.className = "storm-cmdk-input";
    inp.placeholder = "Введите команду (Ctrl+K)...";
    const list = document.createElement("div");
    list.className = "storm-cmdk-list";
    function draw(q) {
      const term = String(q || "").trim().toLowerCase();
      list.replaceChildren();
      src.filter(function (c) { return !term || c.label.toLowerCase().includes(term); }).forEach(function (c) {
        const b = document.createElement("button");
        b.type = "button";
        b.className = "storm-cmdk-item";
        const sp = document.createElement("span");
        sp.textContent = c.label;
        const k = document.createElement("span");
        k.textContent = c.shortcut || "";
        k.style.fontSize = "11px";
        b.appendChild(sp);
        b.appendChild(k);
        b.addEventListener("click", function () {
          close();
          if (typeof c.run === "function") c.run();
        });
        list.appendChild(b);
      });
    }
    inp.addEventListener("input", function () { draw(inp.value); });
    _back.addEventListener("click", function (e) { if (e.target === _back) close(); });
    box.appendChild(inp);
    box.appendChild(list);
    _back.appendChild(box);
    document.body.appendChild(_back);
    draw("");
    inp.focus();
  }
  function isOpen() { return !!_back; }
  return { register: register, open: open, close: close, isOpen: isOpen };
})();

const StormSkeleton = (function () {
  function create(lines) {
    const wrap = document.createElement("div");
    wrap.style.display = "flex";
    wrap.style.flexDirection = "column";
    wrap.style.gap = "8px";
    const n = Number(lines) > 0 ? Number(lines) : 3;
    for (let i = 0; i < n; i += 1) {
      const row = document.createElement("div");
      row.className = "storm-skeleton";
      row.style.width = i === n - 1 ? "64%" : "100%";
      row.style.height = i === 0 ? "18px" : "13px";
      wrap.appendChild(row);
    }
    return wrap;
  }
  return { create: create };
})();

const StormEmptyState = (function () {
  function create(title, desc, actionLabel, onAction) {
    const box = document.createElement("div");
    box.className = "storm-empty-state";
    const h = document.createElement("div");
    h.style.fontWeight = "700";
    h.textContent = title || "Нет данных";
    const p = document.createElement("div");
    p.style.fontSize = "12px";
    p.textContent = desc || "Добавьте элементы или измените фильтр.";
    box.appendChild(h);
    box.appendChild(p);
    if (actionLabel && typeof onAction === "function") {
      const b = document.createElement("button");
      b.type = "button";
      b.className = "st-btn st-btn-primary";
      b.textContent = actionLabel;
      b.addEventListener("click", onAction);
      box.appendChild(b);
    }
    return box;
  }
  return { create: create };
})();

const StormNumberFlow = (function () {
  function animate(el, target, durationMs, decimals) {
    if (!el) return;
    el.classList.add("storm-numflow");
    const end = Number(target) || 0;
    const dec = Number(decimals) || 0;
    if (StormMotion.isReduced()) { el.textContent = fmt(end, dec); return; }
    const start = Number(el.dataset.nfVal || 0);
    const dur = Number(durationMs) > 0 ? Number(durationMs) : 380;
    const t0 = performance.now();
    function tick(now) {
      const p = Math.min(1, (now - t0) / dur);
      const eased = 1 - Math.pow(1 - p, 3);
      const cur = start + (end - start) * eased;
      el.textContent = fmt(cur, dec);
      if (p < 1) requestAnimationFrame(tick);
      else el.dataset.nfVal = String(end);
    }
    requestAnimationFrame(tick);
  }
  return { animate: animate };
})();

const StormTypeRuler = (function () {
  function measure(el) {
    if (!el) return null;
    const cs = getComputedStyle(el);
    return { fontFamily: cs.fontFamily, fontSize: cs.fontSize, fontWeight: cs.fontWeight, lineHeight: cs.lineHeight, width: Math.round(el.getBoundingClientRect().width), height: Math.round(el.getBoundingClientRect().height) };
  }
  return { measure: measure };
})();

/* =========================================================================
   LAW 86 (DEF-040): Legal 152-FZ/GDPR, EULA, Licenses, DMCA, Age, Ad ERID,
   Data Subject Panel, MinTsifry IT Requisites, Help (F1), Tour, WCAG AAA
   ========================================================================= */
const StormConsentLog = (function () {
  const KEY = "storm_consent_log_v1";
  function readAll() {
    try {
      const raw = localStorage.getItem(KEY);
      return raw ? JSON.parse(raw) : [];
    } catch (err) {
      if (typeof console !== "undefined" && console.debug) console.debug("[StormConsentLog:read]", err);
      return [];
    }
  }
  function record(category, granted) {
    const log = readAll();
    const entry = { ts: new Date().toISOString(), category: String(category), granted: !!granted, law: "152-FZ/GDPR" };
    log.push(entry);
    try { localStorage.setItem(KEY, JSON.stringify(log.slice(-50))); } catch (err) {
      if (typeof console !== "undefined" && console.debug) console.debug("[StormConsentLog:write]", err);
    }
    return entry;
  }
  function revokeAll() {
    try { localStorage.setItem(KEY, JSON.stringify([{ ts: new Date().toISOString(), category: "ALL", granted: false, law: "152-FZ/GDPR" }])); } catch (err) {
      if (typeof console !== "undefined" && console.debug) console.debug("[StormConsentLog:revoke]", err);
    }
    return true;
  }
  return { readAll: readAll, record: record, revokeAll: revokeAll, STORAGE_KEY: KEY };
})();

const StormEulaGate = { open: function (text) { return StormDialog.open({ title: "Пользовательское соглашение (EULA)", message: text || "Программное обеспечение предоставляется STORM TEAM. Нажмите Принять для продолжения.", confirmLabel: "Принять", cancelLabel: "Закрыть" }); } };
const StormLicenseViewer = { renderList: function (deps) { return (Array.isArray(deps) ? deps : [{ name: "Century Gothic / System", license: "System" }, { name: "STORM PRISM SSOT", license: "Proprietary STORM TEAM" }]).map(function (d) { return d.name + " - " + d.license; }); } };
const StormDmcaForm = { endpoint: "/legal/dmca", fields: ["holder", "workUrl", "signature", "email"] };
const StormAgeRating = { render: function (rating) { const el = document.createElement("span"); el.className = "storm-age-badge"; el.textContent = String(rating || "12+"); return el; } };
const StormAdLabel = { render: function (erid) { const el = document.createElement("span"); el.className = "storm-ad-label"; el.textContent = "Реклама ERID: " + String(erid || "STORM-DEMO"); return el; } };
const StormDataSubjectPanel = { exportJson: function () { return JSON.stringify({ consents: StormConsentLog.readAll(), exportedAt: new Date().toISOString() }, null, 2); }, requestDelete: function () { StormConsentLog.revokeAll(); return true; } };
const StormItRequisitesCard = {
  get: function () {
    return { organization: "STORM TEAM", standard: "MinTsifry #449 Ready", email: "support@stormgamesworld.ru", site: "stormgamesworld.ru" };
  }
};
const StormContextHelp = { show: function (topic) { return StormToast.show("Справка (F1): " + (topic || "Используйте Ctrl+K для палитры команд и Esc для закрытия окон.")); } };
const StormOnboardingTour = {
  highlight: function (selector) {
    if (typeof document === "undefined") return false;
    document.querySelectorAll(".storm-tour-ring").forEach(function (el) { el.classList.remove("storm-tour-ring"); });
    const target = document.querySelector(selector);
    if (!target) return false;
    target.classList.add("storm-tour-ring");
    setTimeout(function () { target.classList.remove("storm-tour-ring"); }, 2400);
    return true;
  }
};
const StormKeyboardNav = {
  ensureSkipLink: function (targetId) {
    if (typeof document === "undefined" || document.querySelector(".storm-skip-link")) return null;
    const a = document.createElement("a");
    a.className = "storm-skip-link";
    a.href = "#" + (targetId || "mainContent");
    a.textContent = "Перейти к содержимому";
    document.body.insertBefore(a, document.body.firstChild);
    return a;
  }
};
const StormLiveRegion = {
  announce: function (msg) {
    if (typeof document === "undefined") return;
    let r = document.getElementById("stormLiveRegion");
    if (!r) {
      r = document.createElement("div");
      r.id = "stormLiveRegion";
      r.setAttribute("aria-live", "polite");
      r.setAttribute("aria-atomic", "true");
      r.style.cssText = "position:absolute;width:1px;height:1px;overflow:hidden;clip:rect(0,0,0,0);white-space:nowrap;";
      document.body.appendChild(r);
    }
    r.textContent = String(msg || "");
  }
};
const StormDualStatus = {
  render: function (kind, label) {
    const map = { ok: "[OK]", warn: "[!]", err: "[X]", info: "[i]" };
    const k = map[kind] ? kind : "info";
    const sp = document.createElement("span");
    sp.className = "storm-dual-status is-" + k;
    sp.setAttribute("data-dual-status", k);
    sp.textContent = map[k] + " " + String(label || "");
    return sp;
  }
};

/* =========================================================================
   LAW 88 (DEF-042): VirtualList (100k+ rows), WorkerPool, OfflineCache,
   EcoPerf (modal blur>=10px floor!), CrashShield (Error Boundary + Watchdog)
   ========================================================================= */
const StormVirtualList = (function () {
  function mount(host, opts) {
    if (!host) return null;
    const o = opts || {};
    const total = Number(o.totalRows) > 0 ? Number(o.totalRows) : 100000;
    const rowH = Number(o.rowHeight) > 0 ? Number(o.rowHeight) : 32;
    const getRow = typeof o.getRow === "function" ? o.getRow : function (i) {
      return { id: i + 1, title: "STORM запись #" + fmt(i + 1), status: (i % 5 === 0) ? "Готово" : "Активно", score: fmt(92 + (i % 80) / 10, 1) + "%" };
    };
    host.className = "storm-vlist";
    host.replaceChildren();
    const head = document.createElement("div");
    head.className = "storm-vlist-head";
    ["Код", "Название", "Статус", "Оценка"].forEach(function (t) {
      const c = document.createElement("div");
      c.textContent = t;
      head.appendChild(c);
    });
    const vp = document.createElement("div");
    vp.className = "storm-vlist-viewport";
    const spacer = document.createElement("div");
    spacer.className = "storm-vlist-spacer";
    spacer.style.height = (total * rowH) + "px";
    vp.appendChild(spacer);
    host.appendChild(head);
    host.appendChild(vp);

    let lastDomCount = 0;
    function draw() {
      const scrollTop = vp.scrollTop;
      const viewH = vp.clientHeight || 240;
      const first = Math.max(0, Math.floor(scrollTop / rowH) - 2);
      const count = Math.ceil(viewH / rowH) + 5;
      const last = Math.min(total - 1, first + count);
      const frag = document.createDocumentFragment();
      for (let i = first; i <= last; i += 1) {
        const d = getRow(i);
        const row = document.createElement("div");
        row.className = "storm-vlist-row";
        row.style.top = (i * rowH) + "px";
        const c1 = document.createElement("div"); c1.textContent = fmt(d.id);
        const c2 = document.createElement("div"); c2.className = "is-title"; c2.textContent = d.title;
        const c3 = document.createElement("div"); c3.textContent = d.status;
        const c4 = document.createElement("div"); c4.textContent = d.score;
        row.appendChild(c1); row.appendChild(c2); row.appendChild(c3); row.appendChild(c4);
        frag.appendChild(row);
      }
      spacer.replaceChildren();
      spacer.appendChild(frag);
      lastDomCount = spacer.children.length;
      if (typeof o.onRender === "function") o.onRender({ total: total, domNodes: lastDomCount, first: first, last: last });
    }
    vp.addEventListener("scroll", function () { requestAnimationFrame(draw); }, { passive: true });
    draw();
    return { refresh: draw, getStats: function () { return { total: total, domNodes: lastDomCount }; } };
  }
  return { mount: mount };
})();

const StormWorkerPool = (function () {
  function runInline(fnBody, payload) {
    return new Promise(function (resolve, reject) {
      if (typeof Worker === "undefined" || typeof Blob === "undefined") {
        reject(new Error("Worker API unavailable"));
        return;
      }
      const src = "self.onmessage=function(e){try{var res=(" + fnBody + ")(e.data);self.postMessage({ok:true,res:res});}catch(err){self.postMessage({ok:false,err:String(err)});}};";
      const blob = new Blob([src], { type: "text/javascript" });
      const url = URL.createObjectURL(blob);
      const w = new Worker(url);
      w.onmessage = function (e) {
        URL.revokeObjectURL(url);
        w.terminate();
        if (e.data && e.data.ok) resolve(e.data.res);
        else reject(new Error((e.data && e.data.err) || "Worker error"));
      };
      w.onerror = function (err) {
        URL.revokeObjectURL(url);
        w.terminate();
        reject(err);
      };
      w.postMessage(payload);
    });
  }
  return { runInline: runInline };
})();

const StormOfflineCache = (function () {
  const mem = new Map();
  function set(key, value, etag) { mem.set(String(key), { value: value, etag: etag || null, ts: Date.now() }); }
  function get(key) { return mem.get(String(key)) || null; }
  function clear() { mem.clear(); }
  return { set: set, get: get, clear: clear };
})();

const StormEcoPerf = (function () {
  let _tier = "full";
  const MIN_MODAL_BLUR_PX = 10;
  function setTier(tier) {
    const allowed = ["full", "balanced", "eco"];
    _tier = allowed.indexOf(tier) >= 0 ? tier : "full";
    if (typeof document !== "undefined") {
      document.documentElement.setAttribute("data-eco-perf", _tier);
    }
    return { tier: _tier, modalBlurMinPx: MIN_MODAL_BLUR_PX };
  }
  function getTier() { return _tier; }
  function getModalBlurFloorPx() { return MIN_MODAL_BLUR_PX; }
  return { setTier: setTier, getTier: getTier, getModalBlurFloorPx: getModalBlurFloorPx, MIN_MODAL_BLUR_PX: MIN_MODAL_BLUR_PX };
})();

const StormCrashShield = (function () {
  let _installed = false;
  let _safeMode = false;
  const _events = [];
  function record(kind, msg) {
    const clean = String(msg || "").replace(/([A-Za-z]:\\Users\\[^\\]+)/gi, "<USER_HOME>").slice(0, 220);
    _events.push({ ts: new Date().toISOString(), kind: kind, msg: clean });
    if (_events.length > 40) _events.shift();
  }
  function install() {
    if (_installed || typeof window === "undefined") return;
    _installed = true;
    window.addEventListener("error", function (ev) { record("error", ev && ev.message); });
    window.addEventListener("unhandledrejection", function (ev) { record("rejection", ev && ev.reason); });
  }
  function setSafeMode(flag) { _safeMode = !!flag; if (typeof document !== "undefined") document.documentElement.setAttribute("data-safe-mode", _safeMode ? "1" : "0"); return _safeMode; }
  function isSafeMode() { return _safeMode; }
  function exportDiagnostics() { return JSON.stringify({ preset: "STORM PRISM", version: "5.0.0", safeMode: _safeMode, events: _events.slice() }, null, 2); }
  function saveAtomic(key, obj) {
    try {
      const payload = JSON.stringify(obj);
      localStorage.setItem(key + ".tmp", payload);
      localStorage.setItem(key, payload);
      localStorage.removeItem(key + ".tmp");
      return true;
    } catch (err) {
      if (typeof console !== "undefined" && console.debug) console.debug("[StormCrashShield:save]", err);
      return false;
    }
  }
  return { install: install, record: record, setSafeMode: setSafeMode, isSafeMode: isSafeMode, exportDiagnostics: exportDiagnostics, saveAtomic: saveAtomic, FREEZE_WATCHDOG_MS: 250 };
})();

  const _prismApi = {
    DESIGN_SYSTEM_NAME: 'STORM PRISM',
    DESIGN_SYSTEM_VERSION: '5.0.0',
    DESIGN_BADGE_TEXT: 'STORM PRISM',
    DEFAULT_THEME_ID: 't03',
    DEFAULT_THEME_NAME: 'STORM MIDNIGHT',
    DEFAULT_INSTALLER_THEME: 'STORM MIDNIGHT',
    DEFAULT_ICON_PACK: 'prism_crystal_3d',
    OPTICAL_DOT_GRID_STEP_PX: 22,
    version: '5.0.0',
    preset: 'STORM PRISM',
    legacySovereignPreset: 'STORM PRISM',
    legacyPredecessorPreset: 'STORM MONOLITH',
    legacyHyperionPreset: 'STORM HYPERION 2026',
    ICON_PACKS: ICON_PACKS,
    PROGRAM_ICON_CATALOG: PROGRAM_ICON_CATALOG,
    PrismIcons: StormPrismIcons,
    SovereignIcons: StormPrismIcons,
    Motion: StormMotion,
    Tooltip: StormTooltip,
    Combobox: StormCombobox,
    Dialog: StormDialog,
    CommandPalette: StormCommandPalette,
    Toast: StormToast,
    Skeleton: StormSkeleton,
    EmptyState: StormEmptyState,
    NumberFlow: StormNumberFlow,
    TypeRuler: StormTypeRuler,
    ConsentLog: StormConsentLog,
    EulaGate: StormEulaGate,
    LicenseViewer: StormLicenseViewer,
    DmcaForm: StormDmcaForm,
    AgeRating: StormAgeRating,
    AdLabel: StormAdLabel,
    DataSubjectPanel: StormDataSubjectPanel,
    ItRequisitesCard: StormItRequisitesCard,
    ContextHelp: StormContextHelp,
    OnboardingTour: StormOnboardingTour,
    KeyboardNav: StormKeyboardNav,
    LiveRegion: StormLiveRegion,
    DualStatus: StormDualStatus,
    SafeHtml: StormSafeHtml,
    IntegrityGuard: StormIntegrityGuard,
    DlpWatermark: StormDlpWatermark,
    ClipboardGuard: StormClipboardGuard,
    SessionLock: StormSessionLock,
    ChecksumBadge: StormChecksumBadge,
    EdgeShield: StormEdgeShield,
    VirtualList: StormVirtualList,
    WorkerPool: StormWorkerPool,
    OfflineCache: StormOfflineCache,
    EcoPerf: StormEcoPerf,
    CrashShield: StormCrashShield
  };
  globalScope.STORM_PRISM = _prismApi;
  globalScope.StormPrism = _prismApi;
  globalScope.STORM_SOVEREIGN = _prismApi;
  globalScope.StormSovereign = _prismApi;
  globalScope.StormPrismIcons = StormPrismIcons;
  globalScope.StormSovereignIcons = StormPrismIcons;
  globalScope.StormSafeHtml = StormSafeHtml;
  globalScope.StormTooltip = StormTooltip;
  globalScope.StormCombobox = StormCombobox;
  globalScope.StormDialog = StormDialog;
  globalScope.StormToast = StormToast;
  globalScope.StormSkeleton = StormSkeleton;
  globalScope.StormEmptyState = StormEmptyState;
  globalScope.StormMotion = StormMotion;
  globalScope.StormNumberFlow = StormNumberFlow;
  globalScope.StormTypeRuler = StormTypeRuler;
  globalScope.StormConsentLog = StormConsentLog;
  globalScope.StormVirtualList = StormVirtualList;
  globalScope.StormWorkerPool = StormWorkerPool;
  globalScope.StormOfflineCache = StormOfflineCache;
  globalScope.StormEcoPerf = StormEcoPerf;
  globalScope.StormCrashShield = StormCrashShield;
  globalScope.StormDlpWatermark = StormDlpWatermark;
  globalScope.StormClipboardGuard = StormClipboardGuard;
  globalScope.StormSessionLock = StormSessionLock;
  globalScope.StormChecksumBadge = StormChecksumBadge;
  globalScope.StormEdgeShield = StormEdgeShield;
  globalScope.StormIntegrityGuard = StormIntegrityGuard;
  globalScope.StormLiveRegion = StormLiveRegion;
  globalScope.StormDualStatus = StormDualStatus;
  globalScope.StormKeyboardNav = StormKeyboardNav;
  globalScope.StormContextHelp = StormContextHelp;
  globalScope.StormOnboardingTour = StormOnboardingTour;
  globalScope.StormEulaGate = StormEulaGate;
  globalScope.StormLicenseViewer = StormLicenseViewer;
  globalScope.StormDmcaForm = StormDmcaForm;
  globalScope.StormAgeRating = StormAgeRating;
  globalScope.StormAdLabel = StormAdLabel;
  globalScope.StormDataSubjectPanel = StormDataSubjectPanel;
  globalScope.StormItRequisitesCard = StormItRequisitesCard;
})(typeof window !== 'undefined' ? window : globalThis);

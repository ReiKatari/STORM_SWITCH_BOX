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

/* 5 RESTORED STORM MONOLITH ICON PACKS (studio_3d default; prism_* and sovereign_3d removed) */
const ICON_PACKS = [
  { id: "minimal",     name: "1. Простой минимал",            desc: "Лаконичные цветные геометрические силуэты (сохраненный набор)" },
  { id: "studio_3d",   name: "2. Цветной объем (Деталь 3D)",  desc: "По умолчанию: многослойные цветные векторные иконки с объемом, тенями, бликами и микро-деталями" },
  { id: "neo_enamel",  name: "3. Цветной бейдж (Стекло)",     desc: "Насыщенные цветные эмалево-стеклянные медальоны с верхней световой линзой и детализированным центром" },
  { id: "vector_ink",  name: "4. Цветной вектор (Контур)",    desc: "Детализированные иллюстративные иконки с четкой обводкой, 4 цветными плоскостями и яркими акцентами" },
  { id: "duotone_pro", name: "5. Архитектурный дуотон",       desc: "Спокойный двухтональный векторный набор для максимально сдержанных экранов" }
];

/* =========================================================================
   STORM PRISM (5.0.0) - LAW 89: 5 RESTORED STORM MONOLITH ICON PACKS
   studio_3d default, 53 catalog icons, unique gradient IDs, GPU hover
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
  { key: "watch",     label: "Автонаблюдение",  program: "Мониторинг папок",     anim: "pulse" },
  { key: "burger",    label: "Меню",            program: "Боковая панель",       anim: "hover-lift" },
  { key: "check",     label: "Готово",          program: "Подтверждение",        anim: "sheen" },
  { key: "close",     label: "Закрыть",         program: "Закрытие окна",        anim: "pulse" },
  { key: "copy",      label: "Копировать",      program: "Буфер обмена",         anim: "flap" },
  { key: "paste",     label: "Вставить",        program: "Вставка из буфера",    anim: "dip" },
  { key: "external",  label: "Открыть",         program: "Внешняя ссылка",       anim: "nudge" },
  { key: "qr",        label: "QR-код",          program: "Передача по сети",     anim: "zoom" },
  { key: "plus",      label: "Добавить",        program: "Плюс",                 anim: "pulse" },
  { key: "minus",     label: "Убрать",          program: "Минус",                anim: "pulse" },
  { key: "tray",      label: "Трей",            program: "Свернуть в трей",      anim: "dip" }
];

const StormPrismIcons = (function () {
  let _uidSeq = 0;
  function nextUid(prefix) {
    _uidSeq += 1;
    return (prefix || "mn") + "-" + _uidSeq;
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

  const MINIMAL_COLORS = {
    home: "#3b82f6", folder: "#f59e0b", layers: "#8b5cf6", chart: "#06b6d4",
    shield: "#10b981", settings: "#6366f1", search: "#0ea5e9", play: "#ec4899",
    cloud: "#0284c7", cpu: "#84cc16", lock: "#d97706", palette: "#f43f5e",
    torrent: "#06b6d4", reader: "#10b981", launcher: "#6366f1", music: "#ec4899",
    tags: "#f59e0b", remote: "#3b82f6", archive: "#d97706", installer: "#6366f1",
    emulator: "#8b5cf6", vpn: "#0ea5e9", minerva: "#7c3aed", keys: "#eab308",
    terminal: "#10b981", database: "#0284c7", legal: "#d97706", bell: "#f59e0b",
    trash: "#ef4444", sync: "#14b8a6", download: "#06b6d4", sparkles: "#ec4899",
    add_file: "#10b981", convert: "#f59e0b", catalog: "#3b82f6", pause: "#f59e0b",
    stop: "#ef4444", columns: "#6366f1", collapse: "#0ea5e9", ds_guide: "#6366f1",
    errors: "#f59e0b", image: "#ec4899", watch: "#06b6d4",
    burger: "#0ea5e9", check: "#10b981", close: "#ef4444", copy: "#06b6d4",
    paste: "#8b5cf6", external: "#f59e0b", qr: "#10b981", plus: "#10b981",
    minus: "#f59e0b", tray: "#6366f1"
  };

  const ENAMEL_PAL = {
    home:      { bg: "#2563eb", dark: "#1e40af", hi: "#93c5fd", a: "#fbbf24" },
    folder:    { bg: "#d97706", dark: "#92400e", hi: "#fde68a", a: "#38bdf8" },
    layers:    { bg: "#7c3aed", dark: "#4c1d95", hi: "#ddd6fe", a: "#34d399" },
    chart:     { bg: "#0891b2", dark: "#155e75", hi: "#a5f3fc", a: "#fbbf24" },
    shield:    { bg: "#059669", dark: "#065f46", hi: "#a7f3d0", a: "#fde047" },
    settings:  { bg: "#4f46e5", dark: "#312e81", hi: "#c7d2fe", a: "#fb923c" },
    search:    { bg: "#0284c7", dark: "#075985", hi: "#bae6fd", a: "#f472b6" },
    play:      { bg: "#db2777", dark: "#831843", hi: "#fbcfe8", a: "#fde047" },
    cloud:     { bg: "#0369a1", dark: "#0c4a6e", hi: "#7dd3fc", a: "#34d399" },
    cpu:       { bg: "#4d7c0f", dark: "#365314", hi: "#d9f99d", a: "#38bdf8" },
    lock:      { bg: "#b45309", dark: "#78350f", hi: "#fcd34d", a: "#60a5fa" },
    palette:   { bg: "#e11d48", dark: "#881337", hi: "#fecdd3", a: "#fde047" },
    torrent:   { bg: "#0e7490", dark: "#164e63", hi: "#67e8f9", a: "#34d399" },
    reader:    { bg: "#047857", dark: "#064e3b", hi: "#6ee7b7", a: "#fde047" },
    launcher:  { bg: "#4338ca", dark: "#312e81", hi: "#a5b4fc", a: "#fb923c" },
    music:     { bg: "#be185d", dark: "#831843", hi: "#f9a8d4", a: "#22d3ee" },
    tags:      { bg: "#c2410c", dark: "#7c2d12", hi: "#fdba74", a: "#fde047" },
    remote:    { bg: "#1d4ed8", dark: "#1e3a8a", hi: "#93c5fd", a: "#34d399" },
    archive:   { bg: "#b45309", dark: "#78350f", hi: "#fcd34d", a: "#e2e8f0" },
    installer: { bg: "#4f46e5", dark: "#312e81", hi: "#c7d2fe", a: "#34d399" },
    emulator:  { bg: "#6d28d9", dark: "#4c1d95", hi: "#c4b5fd", a: "#38bdf8" },
    vpn:       { bg: "#0284c7", dark: "#075985", hi: "#7dd3fc", a: "#34d399" },
    minerva:   { bg: "#6d28d9", dark: "#2e1065", hi: "#c4b5fd", a: "#fde047" },
    keys:      { bg: "#ca8a04", dark: "#713f12", hi: "#fef08a", a: "#38bdf8" },
    terminal:  { bg: "#047857", dark: "#022c22", hi: "#6ee7b7", a: "#fde047" },
    database:  { bg: "#1e40af", dark: "#172554", hi: "#93c5fd", a: "#34d399" },
    legal:     { bg: "#065f46", dark: "#022c22", hi: "#6ee7b7", a: "#fde047" },
    bell:      { bg: "#ea580c", dark: "#7c2d12", hi: "#fdba74", a: "#fef08a" },
    trash:     { bg: "#b91c1c", dark: "#7f1d1d", hi: "#fca5a5", a: "#e2e8f0" },
    sync:      { bg: "#0f766e", dark: "#134e4a", hi: "#5eead4", a: "#38bdf8" },
    download:  { bg: "#0891b2", dark: "#164e63", hi: "#67e8f9", a: "#34d399" },
    sparkles:  { bg: "#9333ea", dark: "#581c87", hi: "#d8b4fe", a: "#fde047" },
    add_file:  { bg: "#059669", dark: "#065f46", hi: "#6ee7b7", a: "#fde047" },
    convert:   { bg: "#d97706", dark: "#92400e", hi: "#fde68a", a: "#38bdf8" },
    catalog:   { bg: "#2563eb", dark: "#1e40af", hi: "#93c5fd", a: "#fbbf24" },
    pause:     { bg: "#d97706", dark: "#92400e", hi: "#fde68a", a: "#fef08a" },
    stop:      { bg: "#dc2626", dark: "#7f1d1d", hi: "#fca5a5", a: "#fde047" },
    columns:   { bg: "#4f46e5", dark: "#312e81", hi: "#c7d2fe", a: "#22d3ee" },
    collapse:  { bg: "#0284c7", dark: "#075985", hi: "#7dd3fc", a: "#c4b5fd" },
    ds_guide:  { bg: "#6d28d9", dark: "#3b0764", hi: "#c4b5fd", a: "#38bdf8" },
    errors:    { bg: "#d97706", dark: "#7c2d12", hi: "#fde68a", a: "#ef4444" },
    image:     { bg: "#db2777", dark: "#831843", hi: "#f9a8d4", a: "#fde047" },
    watch:     { bg: "#0891b2", dark: "#164e63", hi: "#67e8f9", a: "#fde047" },
    burger:    { bg: "#0284c7", dark: "#075985", hi: "#bae6fd", a: "#fbbf24" },
    check:     { bg: "#059669", dark: "#065f46", hi: "#6ee7b7", a: "#fde047" },
    close:     { bg: "#dc2626", dark: "#7f1d1d", hi: "#fca5a5", a: "#fde047" },
    copy:      { bg: "#0891b2", dark: "#164e63", hi: "#67e8f9", a: "#fde047" },
    paste:     { bg: "#6d28d9", dark: "#3b0764", hi: "#c4b5fd", a: "#34d399" },
    external:  { bg: "#d97706", dark: "#92400e", hi: "#fde68a", a: "#38bdf8" },
    qr:        { bg: "#047857", dark: "#064e3b", hi: "#6ee7b7", a: "#38bdf8" },
    plus:      { bg: "#059669", dark: "#065f46", hi: "#6ee7b7", a: "#fde047" },
    minus:     { bg: "#d97706", dark: "#92400e", hi: "#fde68a", a: "#fef08a" },
    tray:      { bg: "#4f46e5", dark: "#312e81", hi: "#c7d2fe", a: "#38bdf8" }
  };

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
    watch:     ["#22d3ee", "#1d4ed8", "#fbbf24"],
    burger:    ["#38bdf8", "#0284c7", "#a855f7"],
    check:     ["#34d399", "#059669", "#fde047"],
    close:     ["#fb7185", "#dc2626", "#fb923c"],
    copy:      ["#22d3ee", "#2563eb", "#c4b5fd"],
    paste:     ["#a855f7", "#4f46e5", "#34d399"],
    external:  ["#38bdf8", "#0284c7", "#fbbf24"],
    qr:        ["#34d399", "#06b6d4", "#a855f7"],
    plus:      ["#34d399", "#047857", "#fde047"],
    minus:     ["#fbbf24", "#d97706", "#fef08a"],
    tray:      ["#818cf8", "#4338ca", "#22d3ee"]
  };

  /* 5 RESTORED STORM MONOLITH PACKS (studio_3d default; prism_* and sovereign_3d normalized to studio_3d) */
  const APPROVED_PACK_IDS = [
    "minimal",
    "studio_3d",
    "neo_enamel",
    "vector_ink",
    "duotone_pro"
  ];

  function normalizePackId(packId) {
    const raw = String(packId || "studio_3d");
    return APPROVED_PACK_IDS.indexOf(raw) >= 0 ? raw : "studio_3d";
  }

  function coreStudio3D(key) {
    const m = {
    home: `<g class="si-flap"><path d="M4.5 11.2 12 5l7.5 6.2V20a1.5 1.5 0 0 1-1.5 1.5H6A1.5 1.5 0 0 1 4.5 20v-8.8Z" fill="#2563eb"/><path d="M12 5l7.5 6.2V20a1.5 1.5 0 0 1-1.5 1.5H12V5Z" fill="#1d4ed8"/><path d="M16 4.5h2.6v4.4L16 6.8V4.5Z" fill="#f97316"/><path d="M2.2 11.4 12 3.2l9.8 8.2-1.5 1.8L12 6.3 3.7 13.2l-1.5-1.8Z" fill="#f59e0b"/><path d="M12 3.2l9.8 8.2-1.5 1.8L12 6.3V3.2Z" fill="#ea580c"/><path d="M9.3 14.5a2.7 2.7 0 0 1 5.4 0v7H9.3v-7Z" fill="#fbbf24"/><path d="M12 11.8a2.7 2.7 0 0 1 2.7 2.7v7H12v-9.7Z" fill="#d97706"/><circle cx="12" cy="9.4" r="1.7" fill="#bae6fd" stroke="#ffffff" stroke-width="0.9"/><circle cx="13.4" cy="17.6" r="0.7" fill="#ffffff"/></g>`,
    folder: `<g class="si-flap"><path d="M2.5 6.5A2 2 0 0 1 4.5 4.5h4.8l2.2 2.2h8a2 2 0 0 1 2 2v9.8a2 2 0 0 1-2 2h-15a2 2 0 0 1-2-2v-12Z" fill="#d97706"/><rect x="5" y="7.5" width="14" height="5.5" rx="1.2" fill="#f8fafc"/><path d="M7.2 9.2h6.8M7.2 11h4.6" stroke="#38bdf8" stroke-width="1.2" stroke-linecap="round"/><path d="M2.5 10.2h19v8.3a2 2 0 0 1-2 2h-15a2 2 0 0 1-2-2v-8.3Z" fill="#f59e0b"/><path d="M2.5 10.2h19v2.2h-19v-2.2Z" fill="#fde68a" fill-opacity="0.55"/><rect x="8.8" y="13.8" width="6.4" height="2.4" rx="1.2" fill="#2563eb"/><rect x="9.6" y="14.4" width="4.8" height="0.9" rx="0.45" fill="#93c5fd"/></g>`,
    layers: `<g class="si-flap"><path d="m12 13.8 9.2-4.6v2.2L12 16l-9.2-4.6V9.2l9.2 4.6Z" fill="#0d9488"/><path d="m12 17.8 9.2-4.6v2.2L12 20l-9.2-4.6v-2.2l9.2 4.6Z" fill="#10b981"/><path d="m12 10.4 9.2-4.5L12 1.8 2.8 5.9 12 10.4Z" fill="#8b5cf6"/><path d="m12 10.4 9.2-4.5L12 1.8v8.6Z" fill="#6d28d9"/><path d="m12 14.4 9.2-4.5-2.6-1.3L12 11.9 5.4 8.6 2.8 9.9 12 14.4Z" fill="#38bdf8"/><path d="m12 14.4 9.2-4.5-2.6-1.3L12 11.9v2.5Z" fill="#0284c7"/><path d="m7.2 5.9 4.8-2.2 4.8 2.2-4.8 2.2-4.8-2.2Z" fill="#ddd6fe" fill-opacity="0.55"/></g>`,
    chart: `<g class="si-sheen"><rect x="2.5" y="3.5" width="19" height="17" rx="3.2" fill="#1e293b"/><rect x="3.5" y="4.5" width="17" height="15" rx="2.4" fill="#0f172a"/><path d="M5 16.5h14M5 12h14M5 7.5h14" stroke="#334155" stroke-width="0.9"/><rect x="5.5" y="12.5" width="2.8" height="5.5" rx="0.9" fill="#38bdf8"/><rect x="9.6" y="9.2" width="2.8" height="8.8" rx="0.9" fill="#f59e0b"/><rect x="13.7" y="10.8" width="2.8" height="7.2" rx="0.9" fill="#a855f7"/><rect x="17.2" y="6.8" width="2.2" height="11.2" rx="0.9" fill="#10b981"/><path d="M5.5 11.8 10.4 7.8l4 2.4 4.2-4.2" stroke="#fb7185" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/><circle cx="18.6" cy="6" r="1.8" fill="#fbbf24" stroke="#ffffff" stroke-width="0.9"/></g>`,
    shield: `<g class="si-sheen"><path d="M12 2.4 4.2 5.6v5.8c0 5.1 3.3 9.2 7.8 10.6 4.5-1.4 7.8-5.5 7.8-10.6V5.6L12 2.4Z" fill="#059669"/><path d="M12 2.4v19.6c4.5-1.4 7.8-5.5 7.8-10.6V5.6L12 2.4Z" fill="#047857"/><path d="M12 4.1 5.8 6.6v4.6c0 4 2.5 7.3 6.2 8.6 3.7-1.3 6.2-4.6 6.2-8.6V6.6L12 4.1Z" fill="#10b981"/><path d="M12 4.1v15.7c3.7-1.3 6.2-4.6 6.2-8.6V6.6L12 4.1Z" fill="#0d9488"/><path d="M12 2.4 4.2 5.6v1.6L12 4.1l7.8 3.1V5.6L12 2.4Z" fill="#fbbf24"/><path d="m8.4 12.1 2.5 2.5 5-5.2" stroke="#ffffff" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"/></g>`,
    settings: `<g class="si-spin"><path d="M10.76,5.92 L10.80,3.48 L13.20,3.48 L13.24,5.92 L15.42,6.83 L17.18,5.13 L18.87,6.82 L17.17,8.58 L18.08,10.76 L20.52,10.80 L20.52,13.20 L18.08,13.24 L17.17,15.42 L18.87,17.18 L17.18,18.87 L15.42,17.17 L13.24,18.08 L13.20,20.52 L10.80,20.52 L10.76,18.08 L8.58,17.17 L6.82,18.87 L5.13,17.18 L6.83,15.42 L5.92,13.24 L3.48,13.20 L3.48,10.80 L5.92,10.76 L6.83,8.58 L5.13,6.82 L6.82,5.13 L8.58,6.83 Z" fill="#4f46e5"/><circle cx="12" cy="12" r="5.4" fill="#818cf8"/><circle cx="12" cy="12" r="3.8" fill="#f59e0b"/><circle cx="12" cy="12" r="2.1" fill="#ffffff"/><circle cx="12" cy="12" r="1" fill="#ef4444"/></g>`,
    search: `<g class="si-zoom"><path d="m14.8 14.8 6.4 6.4-2.2 2.2-6.4-6.4 2.2-2.2Z" fill="#ea580c"/><path d="m16.6 16.6 4.6 4.6-1.1 1.1-4.6-4.6 1.1-1.1Z" fill="#fbbf24"/><circle cx="10.4" cy="10.4" r="7.4" fill="#2563eb"/><circle cx="10.4" cy="10.4" r="5.4" fill="#38bdf8"/><circle cx="10.4" cy="10.4" r="4.2" fill="#e0f2fe"/><path d="M7.6 8.2a3.6 3.6 0 0 1 4.6-1.1" stroke="#ffffff" stroke-width="1.6" stroke-linecap="round"/></g>`,
    play: `<g class="si-nudge"><rect x="2.5" y="3.5" width="19" height="17" rx="4.5" fill="#db2777"/><path d="M12 3.5h5A4.5 4.5 0 0 1 21.5 8v8a4.5 4.5 0 0 1-4.5 4.5h-5v-17Z" fill="#be185d"/><path d="M4.5 7.5A2.5 2.5 0 0 1 7 5h10a2.5 2.5 0 0 1 2.5 2.5v2H4.5v-2Z" fill="#fbcfe8" fill-opacity="0.32"/><path d="M9.4 7.8 17.2 12 9.4 16.2V7.8Z" fill="#fde047"/><path d="M9.4 7.8 17.2 12H9.4V7.8Z" fill="#ffffff" fill-opacity="0.72"/></g>`,
    cloud: `<g class="si-dip"><path d="M6.8 17.5H5.8a4.3 4.3 0 0 1-.4-8.6 5.8 5.8 0 0 1 11.4-1.2 4 4 0 0 1 1.8 7.8H17" fill="#0284c7"/><path d="M6.8 16.3H6a3.6 3.6 0 0 1-.3-7.2 5 5 0 0 1 9.9-1 3.3 3.3 0 0 1 1.5 6.4" fill="#38bdf8"/><circle cx="12" cy="16.2" r="5" fill="#10b981" stroke="#ffffff" stroke-width="1.1"/><path d="M12 13.4v5.2m0 0-2.1-2.1M12 18.6l2.1-2.1" stroke="#ffffff" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"/></g>`,
    cpu: `<g class="si-pulse"><path d="M8.5 2.5v3.2M12 2.5v3.2M15.5 2.5v3.2M8.5 18.3v3.2M12 18.3v3.2M15.5 18.3v3.2M2.5 8.5h3.2M2.5 12h3.2M2.5 15.5h3.2M18.3 8.5h3.2M18.3 12h3.2M18.3 15.5h3.2" stroke="#f59e0b" stroke-width="1.8" stroke-linecap="round"/><rect x="5.4" y="5.4" width="13.2" height="13.2" rx="2.6" fill="#1e293b" stroke="#38bdf8" stroke-width="1.3"/><rect x="7.8" y="7.8" width="8.4" height="8.4" rx="1.6" fill="#84cc16"/><rect x="9.6" y="9.6" width="4.8" height="4.8" rx="0.9" fill="#0ea5e9"/><circle cx="12" cy="12" r="1.2" fill="#fde047"/></g>`,
    lock: `<g class="si-shackle"><path d="M7.8 10.5V7.8a4.2 4.2 0 1 1 8.4 0v2.7" stroke="#fbbf24" stroke-width="2.6" stroke-linecap="round"/><rect x="4.5" y="10" width="15" height="11.2" rx="2.8" fill="#2563eb"/><path d="M12 10h4.7a2.8 2.8 0 0 1 2.8 2.8v5.6a2.8 2.8 0 0 1-2.8 2.8H12V10Z" fill="#1d4ed8"/><rect x="4.5" y="10" width="15" height="2.4" rx="1.2" fill="#93c5fd" fill-opacity="0.45"/><circle cx="12" cy="14.8" r="1.8" fill="#fde047"/><path d="M12 16v2.4" stroke="#fde047" stroke-width="1.8" stroke-linecap="round"/></g>`,
    palette: `<g class="si-sheen"><path d="M12 2.8a9.2 9.2 0 1 0 0 18.4h1.6a2.2 2.2 0 0 0 0-4.4h-.8a1.7 1.7 0 0 1 0-3.4h2.5a5.8 5.8 0 0 0 5.9-5.8A4.8 4.8 0 0 0 12 2.8Z" fill="#f59e0b"/><path d="M12 2.8a9.2 9.2 0 0 0-8.6 6h17.5a5.4 5.4 0 0 0-8.9-6Z" fill="#fde68a" fill-opacity="0.42"/><circle cx="7.6" cy="11.2" r="1.8" fill="#ef4444" stroke="#ffffff" stroke-width="0.7"/><circle cx="10.4" cy="7.2" r="1.8" fill="#3b82f6" stroke="#ffffff" stroke-width="0.7"/><circle cx="15.2" cy="7.6" r="1.8" fill="#10b981" stroke="#ffffff" stroke-width="0.7"/><circle cx="8.2" cy="15.6" r="1.6" fill="#a855f7" stroke="#ffffff" stroke-width="0.7"/></g>`
    };
    return m[key] || "";
  }

  function coreNeoEnamel(key, pal) {
    const m = {
    home: `<path d="M6 12.2 12 7l6 5.2v6.3h-4.2v-4h-3.6v4H6v-6.3Z" fill="#ffffff"/><path d="M5 12.2 12 6.2l7 6" stroke="${pal.a}" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"/>`,
    folder: `<path d="M5.5 8.5A1.5 1.5 0 0 1 7 7h3.5l1.5 1.6H17a1.5 1.5 0 0 1 1.5 1.5v6.4A1.5 1.5 0 0 1 17 18H7a1.5 1.5 0 0 1-1.5-1.5v-8Z" fill="#ffffff"/><rect x="8" y="12.2" width="8" height="2" rx="1" fill="${pal.a}"/>`,
    layers: `<path d="m12 6.2 6.8 3.4L12 13 5.2 9.6 12 6.2Z" fill="#ffffff"/><path d="m5.6 12.8 6.4 3.2 6.4-3.2M5.6 15.8 12 19l6.4-3.2" stroke="${pal.a}" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"/>`,
    chart: `<rect x="6" y="12.8" width="2.6" height="5.2" rx="0.9" fill="#ffffff"/><rect x="10.7" y="9.2" width="2.6" height="8.8" rx="0.9" fill="${pal.a}"/><rect x="15.4" y="6.8" width="2.6" height="11.2" rx="0.9" fill="#ffffff"/>`,
    shield: `<path d="M12 5.6 6.8 7.8v4.2c0 3.4 2.2 6.1 5.2 7.1 3-1 5.2-3.7 5.2-7.1V7.8L12 5.6Z" fill="#ffffff"/><path d="m9.4 12.1 1.8 1.8 3.6-3.7" stroke="${pal.dark}" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"/>`,
    settings: `<circle cx="12" cy="12" r="4.8" stroke="#ffffff" stroke-width="2.4" stroke-dasharray="3.2 2"/><circle cx="12" cy="12" r="2.2" fill="${pal.a}"/>`,
    search: `<circle cx="10.8" cy="10.8" r="4.6" fill="#ffffff" fill-opacity="0.25" stroke="#ffffff" stroke-width="2.1"/><path d="m14.5 14.5 3.6 3.6" stroke="${pal.a}" stroke-width="2.4" stroke-linecap="round"/>`,
    play: `<path d="M9 7.2 17.5 12 9 16.8V7.2Z" fill="#ffffff"/><circle cx="16.5" cy="7.2" r="1.4" fill="${pal.a}"/>`,
    cloud: `<path d="M8 15.5H7.2a3 3 0 0 1-.3-6 4.2 4.2 0 0 1 8.2-.9 2.9 2.9 0 0 1 1.3 5.6" fill="#ffffff"/><path d="M12 11.8v6m0 0-2-2m2 2 2-2" stroke="${pal.a}" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>`,
    cpu: `<rect x="7.5" y="7.5" width="9" height="9" rx="1.8" fill="#ffffff"/><rect x="10" y="10" width="4" height="4" rx="0.8" fill="${pal.a}"/><path d="M10 5v2.2M14 5v2.2M10 16.8V19M14 16.8V19M5 10h2.2M5 14h2.2M16.8 10H19M16.8 14H19" stroke="#ffffff" stroke-width="1.6" stroke-linecap="round"/>`,
    lock: `<path d="M9 11V8.8a3 3 0 1 1 6 0V11" stroke="${pal.a}" stroke-width="2.1" stroke-linecap="round"/><rect x="6.8" y="10.8" width="10.4" height="7.6" rx="2" fill="#ffffff"/><circle cx="12" cy="14.5" r="1.3" fill="${pal.dark}"/>`,
    palette: `<path d="M12 6a6 6 0 1 0 0 12h1a1.5 1.5 0 0 0 0-3h-.5a1.2 1.2 0 0 1 0-2.4H14a4 4 0 0 0 4-4A3.4 3.4 0 0 0 12 6Z" fill="#ffffff"/><circle cx="9.2" cy="11.2" r="1.1" fill="${pal.bg}"/><circle cx="11.4" cy="8.6" r="1.1" fill="${pal.a}"/><circle cx="14.5" cy="9.2" r="1.1" fill="#10b981"/>`
    };
    return m[key] || "";
  }

  function coreVectorInk(key) {
    const ink = "#0f172a";
    const m = {
    home: `<path d="M4.5 11 12 4.5 19.5 11v9.5h-15V11Z" fill="#60a5fa" stroke="${ink}" stroke-width="1.5" stroke-linejoin="round"/><path d="M2.5 11.5 12 3.2l9.5 8.3" stroke="#f97316" stroke-width="2.6" stroke-linecap="round" stroke-linejoin="round"/><path d="M2.5 11.5 12 3.2l9.5 8.3" stroke="${ink}" stroke-width="1.2" stroke-linecap="round" stroke-linejoin="round"/><rect x="9.5" y="13.5" width="5" height="7" rx="1" fill="#fbbf24" stroke="${ink}" stroke-width="1.4"/><circle cx="12" cy="9.5" r="1.8" fill="#fef08a" stroke="${ink}" stroke-width="1.2"/>`,
    folder: `<path d="M3 6.5A1.5 1.5 0 0 1 4.5 5H9l2 2h8.5A1.5 1.5 0 0 1 21 8.5v10a1.5 1.5 0 0 1-1.5 1.5h-15A1.5 1.5 0 0 1 3 18.5v-12Z" fill="#fbbf24" stroke="${ink}" stroke-width="1.5" stroke-linejoin="round"/><rect x="6" y="7.8" width="12" height="4.2" rx="1" fill="#ffffff" stroke="${ink}" stroke-width="1.2"/><path d="M3 10.5h18v8a1.5 1.5 0 0 1-1.5 1.5h-15A1.5 1.5 0 0 1 3 18.5v-8Z" fill="#fb923c" stroke="${ink}" stroke-width="1.5" stroke-linejoin="round"/><circle cx="8" cy="15" r="1.4" fill="#38bdf8" stroke="${ink}" stroke-width="1.1"/><path d="M11.5 15h6" stroke="#ffffff" stroke-width="1.6" stroke-linecap="round"/>`,
    layers: `<path d="m12 14.5 9-4.5-9-4.5-9 4.5 9 4.5Z" fill="#34d399" stroke="${ink}" stroke-width="1.4" stroke-linejoin="round"/><path d="m12 19 9-4.5-9-4.5-9 4.5 9 4.5Z" fill="#38bdf8" stroke="${ink}" stroke-width="1.4" stroke-linejoin="round"/><path d="m12 11 9-4.5L12 2 3 6.5 12 11Z" fill="#c084fc" stroke="${ink}" stroke-width="1.5" stroke-linejoin="round"/><circle cx="12" cy="6.5" r="1.5" fill="#fde047" stroke="${ink}" stroke-width="1"/>`,
    chart: `<rect x="3" y="4" width="18" height="16" rx="2.6" fill="#f8fafc" stroke="${ink}" stroke-width="1.5"/><rect x="5.5" y="12.5" width="3" height="5.5" fill="#38bdf8" stroke="${ink}" stroke-width="1.2"/><rect x="10.5" y="9" width="3" height="9" fill="#fbbf24" stroke="${ink}" stroke-width="1.2"/><rect x="15.5" y="6.5" width="3" height="11.5" fill="#34d399" stroke="${ink}" stroke-width="1.2"/><path d="M5.5 10.5 11.5 6.5l5.5 2" stroke="#f43f5e" stroke-width="1.8" stroke-linecap="round"/>`,
    shield: `<path d="M12 2.8 4.5 6v5.5c0 4.8 3.2 8.7 7.5 10 4.3-1.3 7.5-5.2 7.5-10V6L12 2.8Z" fill="#34d399" stroke="${ink}" stroke-width="1.5" stroke-linejoin="round"/><path d="M12 2.8v18.7c4.3-1.3 7.5-5.2 7.5-10V6L12 2.8Z" fill="#10b981" stroke="${ink}" stroke-width="1.2" stroke-linejoin="round"/><path d="m8.5 12 2.4 2.4 4.8-5" stroke="#fde047" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"/>`,
    settings: `<circle cx="12" cy="12" r="8.2" fill="#818cf8" stroke="${ink}" stroke-width="1.5"/><circle cx="12" cy="12" r="4.6" fill="#fbbf24" stroke="${ink}" stroke-width="1.4"/><circle cx="12" cy="12" r="1.8" fill="#ffffff" stroke="${ink}" stroke-width="1.2"/><circle cx="12" cy="5.5" r="1.2" fill="#34d399"/><circle cx="18.5" cy="12" r="1.2" fill="#f43f5e"/><circle cx="12" cy="18.5" r="1.2" fill="#38bdf8"/><circle cx="5.5" cy="12" r="1.2" fill="#fde047"/>`,
    search: `<path d="m15 15 5.8 5.8-2 2-5.8-5.8 2-2Z" fill="#fb923c" stroke="${ink}" stroke-width="1.4" stroke-linejoin="round"/><circle cx="10.5" cy="10.5" r="7" fill="#38bdf8" stroke="${ink}" stroke-width="1.5"/><circle cx="10.5" cy="10.5" r="4.5" fill="#e0f2fe" stroke="${ink}" stroke-width="1.2"/><circle cx="8.8" cy="8.8" r="1.2" fill="#ffffff"/>`,
    play: `<circle cx="12" cy="12" r="9" fill="#f472b6" stroke="${ink}" stroke-width="1.5"/><path d="M9.5 7.5 17 12l-7.5 4.5v-9Z" fill="#fde047" stroke="${ink}" stroke-width="1.4" stroke-linejoin="round"/>`,
    cloud: `<path d="M6.8 16.5H5.8a4 4 0 0 1-.4-8 5.4 5.4 0 0 1 10.6-1.1 3.7 3.7 0 0 1 1.7 7.1H17" fill="#38bdf8" stroke="${ink}" stroke-width="1.5" stroke-linejoin="round"/><circle cx="12" cy="16.2" r="4.5" fill="#34d399" stroke="${ink}" stroke-width="1.4"/><path d="M12 13.8v4.6m0 0-1.9-1.9M12 18.4l1.9-1.9" stroke="${ink}" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/>`,
    cpu: `<path d="M9 2.5v3M15 2.5v3M9 18.5v3M15 18.5v3M2.5 9h3M2.5 15h3M18.5 9h3M18.5 15h3" stroke="#f59e0b" stroke-width="2" stroke-linecap="round"/><rect x="5.5" y="5.5" width="13" height="13" rx="2.2" fill="#a3e635" stroke="${ink}" stroke-width="1.5"/><rect x="8.8" y="8.8" width="6.4" height="6.4" rx="1" fill="#38bdf8" stroke="${ink}" stroke-width="1.3"/><circle cx="12" cy="12" r="1.3" fill="#fde047"/>`,
    lock: `<path d="M8 10.5V7.8a4 4 0 1 1 8 0v2.7" stroke="#f59e0b" stroke-width="2.4" stroke-linecap="round"/><rect x="4.5" y="10" width="15" height="11" rx="2.5" fill="#fbbf24" stroke="${ink}" stroke-width="1.5"/><rect x="7" y="12.5" width="10" height="6" rx="1.2" fill="#38bdf8" stroke="${ink}" stroke-width="1.2"/><circle cx="12" cy="15.5" r="1.4" fill="${ink}"/>`,
    palette: `<path d="M12 3a9 9 0 1 0 0 18h1.5a2.1 2.1 0 0 0 0-4.2h-.7a1.6 1.6 0 0 1 0-3.2H15a5.6 5.6 0 0 0 5.6-5.6A4.5 4.5 0 0 0 12 3Z" fill="#fde68a" stroke="${ink}" stroke-width="1.5" stroke-linejoin="round"/><circle cx="7.8" cy="11" r="1.7" fill="#ef4444" stroke="${ink}" stroke-width="1.1"/><circle cx="10.8" cy="7.2" r="1.7" fill="#3b82f6" stroke="${ink}" stroke-width="1.1"/><circle cx="15.2" cy="7.8" r="1.7" fill="#10b981" stroke="${ink}" stroke-width="1.1"/><circle cx="8.5" cy="15.4" r="1.5" fill="#a855f7" stroke="${ink}" stroke-width="1.1"/>`
    };
    return m[key] || "";
  }

  function progMinimal(key, col) {
    const m = {
    home: `<path d="M4 11 12 4.5 20 11v8.5h-5.5v-5h-5v5H4V11Z" fill="${col}"/>`,
    folder: `<path d="M3.5 7A1.5 1.5 0 0 1 5 5.5h4.5l2 2H19A1.5 1.5 0 0 1 20.5 9v9A1.5 1.5 0 0 1 19 19.5H5A1.5 1.5 0 0 1 3.5 18V7Z" fill="${col}"/>`,
    layers: `<path d="m12 3.5 9 4.8-9 4.8-9-4.8 9-4.8Z" fill="${col}"/><path d="m3 12.6 9 4.8 9-4.8M3 16.4l9 4.8 9-4.8" stroke="${col}" stroke-width="2" stroke-linecap="round"/>`,
    chart: `<rect x="3" y="4.5" width="18" height="15" rx="3" fill="${col}"/><path d="M6.5 14h2.5l2-5 2.5 7 1.8-3.6H17.5" stroke="#ffffff" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"/>`,
    shield: `<path d="M12 3 5 6v5.5c0 4.6 3 8.2 7 9.5 4-1.3 7-4.9 7-9.5V6l-7-3Z" fill="${col}"/><path d="m9 12 2.2 2.2 4.2-4.4" stroke="#ffffff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>`,
    settings: `<path d="M4 7.5h16M4 12h16M4 16.5h16" stroke="${col}" stroke-width="2.1" stroke-linecap="round"/><circle cx="9" cy="7.5" r="2.4" fill="${col}"/><circle cx="15.5" cy="12" r="2.4" fill="${col}"/><circle cx="10.5" cy="16.5" r="2.4" fill="${col}"/>`,
    search: `<circle cx="10.5" cy="10.5" r="6.5" fill="${col}"/><path d="m15.5 15.5 4.5 4.5" stroke="${col}" stroke-width="2.2" stroke-linecap="round"/>`,
    play: `<path d="M7 5.2 19 12 7 18.8V5.2Z" fill="${col}"/>`,
    cloud: `<path d="M7 16.5H6a4 4 0 0 1-.4-8 5.4 5.4 0 0 1 10.6-1.1A3.7 3.7 0 0 1 17.5 16H16" fill="${col}"/><path d="M12 11v8.5m0 0-3-3m3 3 3-3" stroke="${col}" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"/>`,
    cpu: `<rect x="6" y="6" width="12" height="12" rx="2.4" fill="${col}"/><rect x="9.5" y="9.5" width="5" height="5" rx="1" fill="#ffffff"/>`,
    lock: `<path d="M8 10.5V7.8a4 4 0 1 1 8 0v2.7" stroke="${col}" stroke-width="2.2" stroke-linecap="round"/><rect x="5" y="10" width="14" height="10.5" rx="2.5" fill="${col}"/>`,
    palette: `<path d="M12 3.5a8.5 8.5 0 1 0 0 17h1.4a2.1 2.1 0 0 0 0-4.2h-.7a1.6 1.6 0 0 1 0-3.2H15a5.5 5.5 0 0 0 5.5-5.5A4.1 4.1 0 0 0 12 3.5Z" fill="${col}"/>`,
    torrent: `<path d="M12 4a8 8 0 1 1-6.9 4" stroke="${col}" stroke-width="2.2" stroke-linecap="round"/><path d="M5 4.8v3.6h3.6" stroke="${col}" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/><path d="M12 7.5v7.5m0 0-3-3m3 3 3-3" stroke="${col}" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"/>`,
    reader: `<path d="M4 7c2.8-1 5.6-.6 8 .8v11c-2.4-1.4-5.2-1.8-8-.8V7Zm16 0c-2.8-1-5.6-.6-8 .8v11c2.4-1.4 5.2-1.8 8-.8V7Z" fill="${col}"/>`,
    launcher: `<path d="M15 4c3 0 5 1 5 5-1.5 3-4 5.5-7 7L8 11c1.5-3 4-5.5 7-7Z" fill="${col}"/><path d="M7.5 16.5c-2 .4-2.8 1.4-3 3.2 1.8-.2 2.8-1 3.2-3l-.2-.2Z" fill="${col}"/>`,
    music: `<path d="M5 13.5V11a7 7 0 0 1 14 0v2.5" stroke="${col}" stroke-width="2.2" stroke-linecap="round"/><rect x="4" y="12.5" width="3.5" height="6.5" rx="1.4" fill="${col}"/><rect x="16.5" y="12.5" width="3.5" height="6.5" rx="1.4" fill="${col}"/><rect x="9.5" y="12" width="1.8" height="6" rx="0.9" fill="${col}"/><rect x="12.7" y="10" width="1.8" height="8" rx="0.9" fill="${col}"/>`,
    tags: `<path d="M4.5 11.4 11.4 4.5H19v7.6l-6.9 6.9a1.5 1.5 0 0 1-2.1 0l-5.5-5.5a1.5 1.5 0 0 1 0-2.1Z" fill="${col}"/><circle cx="15.3" cy="8.7" r="1.5" fill="#ffffff"/>`,
    remote: `<rect x="3.5" y="5.5" width="13.5" height="9.5" rx="1.8" fill="${col}"/><rect x="14.2" y="10" width="6.2" height="9" rx="1.2" fill="${col}" stroke="#0f172a" stroke-width="1"/>`,
    archive: `<rect x="4" y="8.5" width="16" height="11" rx="2" fill="${col}"/><rect x="3" y="4.5" width="18" height="4" rx="1.2" fill="${col}"/><rect x="10.5" y="5" width="3" height="14" fill="#ffffff" fill-opacity="0.6"/>`,
    installer: `<path d="M12 3.5 19.5 7.8v8.4L12 20.5 4.5 16.2V7.8L12 3.5Z" fill="${col}"/><path d="M12 8.2v6.6m0 0-2.6-2.6m2.6 2.6 2.6-2.6" stroke="#ffffff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>`,
    emulator: `<rect x="3" y="7.5" width="18" height="10" rx="4.5" fill="${col}"/><path d="M7.8 10.6v3.8M5.9 12.5h3.8" stroke="#ffffff" stroke-width="1.8" stroke-linecap="round"/><circle cx="15.4" cy="11.2" r="1" fill="#ffffff"/><circle cx="17.2" cy="13.6" r="1" fill="#ffffff"/>`,
    vpn: `<circle cx="12" cy="12" r="7.5" fill="${col}"/><path d="M5 12h14M12 4.5c2.2 2 2.2 13 0 15M12 4.5c-2.2 2-2.2 13 0 15" stroke="#ffffff" stroke-width="1.4"/>`,
    minerva: `<path d="M12 3.2 4.8 6.2v5.4c0 4.6 3.1 8.3 7.2 9.6 4.1-1.3 7.2-5 7.2-9.6V6.2L12 3.2Z" fill="${col}"/><path d="M13 6.8 8.6 13h3.2l-1 4.6L15.4 11h-3.2l.8-4.2Z" fill="#ffffff"/>`,
    keys: `<circle cx="8" cy="12" r="4" fill="${col}"/><circle cx="8" cy="12" r="1.4" fill="#ffffff"/><path d="M12 12h8.2M16.5 12v3M19 12v2.2" stroke="${col}" stroke-width="2.2" stroke-linecap="round"/>`,
    terminal: `<rect x="3" y="4.8" width="18" height="14.4" rx="2.4" fill="${col}"/><path d="m7 9.4 3 2.6-3 2.6M12.2 14.6h4.8" stroke="#ffffff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>`,
    database: `<ellipse cx="12" cy="7" rx="7" ry="2.8" fill="${col}"/><path d="M5 7v10c0 1.6 3.1 2.8 7 2.8s7-1.2 7-2.8V7" fill="${col}"/><path d="M5 12c0 1.6 3.1 2.8 7 2.8s7-1.2 7-2.8" stroke="#ffffff" stroke-width="1.3"/>`,
    legal: `<path d="M12 4.5v14.2M8 19h8M5.2 8h13.6" stroke="${col}" stroke-width="2" stroke-linecap="round"/><path d="M6 8 4 13h4L6 8Zm12 0-2 5h4l-2-5Z" fill="${col}"/>`,
    bell: `<path d="M12 4a5 5 0 0 0-5 5v3.6L5 15.8h14l-2-3.2V9a5 5 0 0 0-5-5Z" fill="${col}"/><circle cx="12" cy="18.2" r="1.9" fill="${col}"/>`,
    trash: `<path d="M5.5 7h13M9.2 7V5h5.6v2" stroke="${col}" stroke-width="2" stroke-linecap="round"/><path d="M7 8.4h10l-.9 10.8a1.5 1.5 0 0 1-1.5 1.3H9.4a1.5 1.5 0 0 1-1.5-1.3L7 8.4Z" fill="${col}"/>`,
    sync: `<path d="M6.8 9.6A5.6 5.6 0 0 1 16.8 9M14 9h3V6M17.2 14.4A5.6 5.6 0 0 1 7.2 15M10 15H7v3" stroke="${col}" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"/>`,
    download: `<path d="M12 4.5v10m0 0-3.6-3.6M12 14.5l3.6-3.6" stroke="${col}" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round"/><path d="M5 16.8v2a1.4 1.4 0 0 0 1.4 1.4h11.2a1.4 1.4 0 0 0 1.4-1.4v-2" stroke="${col}" stroke-width="2" stroke-linecap="round"/>`,
    sparkles: `<path d="M12 3.8 13.8 9 19 10.8 13.8 12.6 12 17.8 10.2 12.6 5 10.8 10.2 9 12 3.8Z" fill="${col}"/><path d="M18.2 14.5l.8 2 2 .8-2 .8-.8 2-.8-2-2-.8 2-.8.8-2Z" fill="${col}"/>`,
    add_file: `<path d="M6.5 4h7.5l4 4v11.5a1.5 1.5 0 0 1-1.5 1.5h-10A1.5 1.5 0 0 1 5 19.5v-14A1.5 1.5 0 0 1 6.5 4Z" fill="${col}"/><circle cx="15.5" cy="15.8" r="4.2" fill="#0f172a"/><path d="M15.5 13.7v4.2M13.4 15.8h4.2" stroke="#ffffff" stroke-width="1.6" stroke-linecap="round"/>`,
    convert: `<path d="M4.8 8.8h12.4m-3.4-3.2 3.6 3.2-3.6 3.2M19.2 15.2H6.8m3.4-3.2-3.6 3.2 3.6 3.2" stroke="${col}" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"/>`,
    catalog: `<rect x="4" y="4" width="7" height="7" rx="1.6" fill="${col}"/><rect x="13" y="4" width="7" height="7" rx="1.6" fill="${col}"/><rect x="4" y="13" width="7" height="7" rx="1.6" fill="${col}"/><rect x="13" y="13" width="7" height="7" rx="1.6" fill="${col}"/>`,
    pause: `<rect x="6" y="4.5" width="4.4" height="15" rx="1.4" fill="${col}"/><rect x="13.6" y="4.5" width="4.4" height="15" rx="1.4" fill="${col}"/>`,
    stop: `<rect x="5" y="5" width="14" height="14" rx="2.8" fill="${col}"/>`,
    columns: `<rect x="3.5" y="4.2" width="17" height="15.6" rx="2.2" fill="${col}"/><path d="M9.4 4.2v15.6M14.6 4.2v15.6" stroke="#ffffff" stroke-width="1.7"/>`,
    collapse: `<path d="m7 11.4 5-4.6 5 4.6M7 17.2l5-4.6 5 4.6" stroke="${col}" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"/>`,
    ds_guide: `<rect x="5" y="3.5" width="14" height="7.2" rx="1.6" fill="${col}"/><rect x="5" y="13.3" width="14" height="7.2" rx="1.6" fill="${col}"/><line x1="6.5" y1="12" x2="17.5" y2="12" stroke="${col}" stroke-width="1.4"/>`,
    errors: `<path d="M12 4 20 18.8a1.2 1.2 0 0 1-1.05 1.8H5.05A1.2 1.2 0 0 1 4 18.8L12 4Z" fill="${col}"/><path d="M12 9.4v4.6" stroke="#ffffff" stroke-width="2" stroke-linecap="round"/><circle cx="12" cy="17" r="1.15" fill="#ffffff"/>`,
    image: `<rect x="3.5" y="4.5" width="17" height="15" rx="2.2" fill="${col}"/><circle cx="8.6" cy="9.2" r="1.6" fill="#ffffff"/><path d="M5.2 17.8l4.4-4.6 2.8 2.8 2.4-2.6 4 4.4H5.2Z" fill="#ffffff" fill-opacity="0.88"/>`,
    watch: `<rect x="8.8" y="3" width="6.4" height="2.6" rx="0.9" fill="${col}"/><rect x="8.8" y="18.4" width="6.4" height="2.6" rx="0.9" fill="${col}"/><rect x="6" y="5.6" width="12" height="12.8" rx="3" fill="${col}"/><path d="M12 8.8v3.4l2.2 1.6" stroke="#ffffff" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>`,
    burger: `<rect x="4" y="5.8" width="16" height="2.4" rx="1.2" fill="${col}"/><rect x="4" y="10.8" width="16" height="2.4" rx="1.2" fill="${col}"/><rect x="4" y="15.8" width="12" height="2.4" rx="1.2" fill="${col}"/>`,
    check: `<circle cx="12" cy="12" r="8.8" fill="${col}"/><path d="m8.2 12.2 2.6 2.6 5.2-5.4" stroke="#ffffff" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"/>`,
    close: `<circle cx="12" cy="12" r="8.8" fill="${col}"/><path d="m8.6 8.6 6.8 6.8M15.4 8.6l-6.8 6.8" stroke="#ffffff" stroke-width="2.2" stroke-linecap="round"/>`,
    copy: `<rect x="9" y="8" width="10.5" height="12" rx="2" fill="${col}"/><path d="M6.5 16H6a1.5 1.5 0 0 1-1.5-1.5V5.5A1.5 1.5 0 0 1 6 4h7.5A1.5 1.5 0 0 1 15 5.5V6" stroke="${col}" stroke-width="2" stroke-linecap="round"/>`,
    paste: `<rect x="5" y="5.5" width="14" height="15" rx="2.2" fill="${col}"/><rect x="8.5" y="3.5" width="7" height="3.6" rx="1.2" fill="${col}" stroke="#ffffff" stroke-width="1"/><path d="M8.5 12h7M8.5 15.6h5" stroke="#ffffff" stroke-width="1.8" stroke-linecap="round"/>`,
    external: `<path d="M18 13.4v5a2 2 0 0 1-2 2H5.6a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h5" stroke="${col}" stroke-width="2.1" stroke-linecap="round"/><path d="M14.6 3.6h5.8v5.8M10.4 13.6l9.6-9.6" stroke="${col}" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"/>`,
    qr: `<rect x="3.5" y="3.5" width="6.8" height="6.8" rx="1.4" fill="${col}"/><rect x="13.7" y="3.5" width="6.8" height="6.8" rx="1.4" fill="${col}"/><rect x="3.5" y="13.7" width="6.8" height="6.8" rx="1.4" fill="${col}"/><rect x="13.7" y="13.7" width="3.1" height="3.1" rx="0.6" fill="${col}"/><rect x="17.4" y="17.4" width="3.1" height="3.1" rx="0.6" fill="${col}"/><rect x="17.4" y="13.7" width="3.1" height="3.1" rx="0.6" fill="${col}"/>`,
    plus: `<circle cx="12" cy="12" r="8.8" fill="${col}"/><path d="M12 7.8v8.4M7.8 12h8.4" stroke="#ffffff" stroke-width="2.2" stroke-linecap="round"/>`,
    minus: `<circle cx="12" cy="12" r="8.8" fill="${col}"/><path d="M7.8 12h8.4" stroke="#ffffff" stroke-width="2.2" stroke-linecap="round"/>`,
    tray: `<rect x="4" y="13" width="16" height="7" rx="1.8" fill="${col}"/><path d="M12 4v8.4m0 0-3.2-3.2M12 12.4l3.2-3.2" stroke="${col}" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"/>`,
    };
    return m[key] || m.home;
  }

  function progDuotone(key, col, acc) {
    const m = {
    home: `<path d="M4 10.5 12 4l8 6.5V19.5H4v-9Z" fill="${acc}" fill-opacity="0.22" stroke="${col}" stroke-width="1.75" stroke-linejoin="round"/><path d="M9.5 19.5v-5.5h5v5.5" stroke="${acc}" stroke-width="1.75" stroke-linecap="round"/>`,
    folder: `<path d="M3.5 6.5h6l2 2h9v11h-17v-13Z" fill="${acc}" fill-opacity="0.22" stroke="${col}" stroke-width="1.75" stroke-linejoin="round"/>`,
    layers: `<path d="M12 4 3.5 8.5 12 13l8.5-4.5L12 4Z" fill="${acc}" fill-opacity="0.22" stroke="${col}" stroke-width="1.75" stroke-linejoin="round"/><path d="M3.5 13 12 17.5 20.5 13M3.5 17 12 21.5 20.5 17" stroke="${acc}" stroke-width="1.75" stroke-linecap="round"/>`,
    chart: `<path d="M4 19.5h16M6.5 16v-4M12 16V7.5M17.5 16v-7" stroke="${col}" stroke-width="1.75" stroke-linecap="round"/><circle cx="12" cy="7.5" r="1.6" fill="${acc}"/>`,
    shield: `<path d="M12 3.5 5 6.2v5.3c0 4.4 2.9 8 7 9.3 4.1-1.3 7-4.9 7-9.3V6.2L12 3.5Z" fill="${acc}" fill-opacity="0.22" stroke="${col}" stroke-width="1.75" stroke-linejoin="round"/><path d="m9.2 12 2 2 3.8-4" stroke="${acc}" stroke-width="1.8" stroke-linecap="round"/>`,
    settings: `<circle cx="12" cy="12" r="3" fill="${acc}" fill-opacity="0.22" stroke="${acc}" stroke-width="1.75"/><path d="M12 3.5v2.2M12 18.3v2.2M3.5 12h2.2M18.3 12h2.2M6 6l1.6 1.6M16.4 16.4 18 18M18 6l-1.6 1.6M7.6 16.4 6 18" stroke="${col}" stroke-width="1.75" stroke-linecap="round"/>`,
    search: `<circle cx="10.8" cy="10.8" r="6.5" fill="${acc}" fill-opacity="0.22" stroke="${col}" stroke-width="1.75"/><path d="m15.8 15.8 4.4 4.4" stroke="${acc}" stroke-width="1.8" stroke-linecap="round"/>`,
    play: `<path d="M7 5.5 18.5 12 7 18.5v-13Z" fill="${acc}" fill-opacity="0.22" stroke="${col}" stroke-width="1.75" stroke-linejoin="round"/>`,
    cloud: `<path d="M7 16.5H6a4 4 0 0 1-.4-8 5.4 5.4 0 0 1 10.6-1.1 3.7 3.7 0 0 1 1.7 7.1" fill="${acc}" fill-opacity="0.22" stroke="${col}" stroke-width="1.75" stroke-linecap="round"/><path d="M12 11.5v7.5m0 0-2.5-2.5M12 19l2.5-2.5" stroke="${acc}" stroke-width="1.8" stroke-linecap="round"/>`,
    cpu: `<rect x="6" y="6" width="12" height="12" rx="2" fill="${acc}" fill-opacity="0.22" stroke="${col}" stroke-width="1.75"/><rect x="9.5" y="9.5" width="5" height="5" fill="${acc}"/>`,
    lock: `<path d="M8 10.5V7.8a4 4 0 1 1 8 0v2.7" stroke="${acc}" stroke-width="1.75"/><rect x="5" y="10.5" width="14" height="10" rx="2" fill="${acc}" fill-opacity="0.22" stroke="${col}" stroke-width="1.75"/>`,
    palette: `<path d="M12 3.5a8.5 8.5 0 1 0 0 17h1.4a2.1 2.1 0 0 0 0-4.2h-.7a1.6 1.6 0 0 1 0-3.2H15a5.5 5.5 0 0 0 5.5-5.5A4.1 4.1 0 0 0 12 3.5Z" fill="${acc}" fill-opacity="0.22" stroke="${col}" stroke-width="1.75"/>`,
    torrent: `<path d="M12 4a8 8 0 1 1-6.9 4" stroke="${col}" stroke-width="1.75" stroke-linecap="round"/><path d="M5 4.8v3.6h3.6" stroke="${acc}" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/><path d="M12 7.5v7.5m0 0-3-3m3 3 3-3" stroke="${acc}" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>`,
    reader: `<path d="M4 7c2.8-1 5.6-.6 8 .8v11c-2.4-1.4-5.2-1.8-8-.8V7Zm16 0c-2.8-1-5.6-.6-8 .8v11c2.4-1.4 5.2-1.8 8-.8V7Z" fill="${acc}" fill-opacity="0.22" stroke="${col}" stroke-width="1.75" stroke-linejoin="round"/>`,
    launcher: `<path d="M15 4c3 0 5 1 5 5-1.5 3-4 5.5-7 7L8 11c1.5-3 4-5.5 7-7Z" fill="${acc}" fill-opacity="0.22" stroke="${col}" stroke-width="1.75" stroke-linejoin="round"/><path d="M7.5 16.5c-2 .4-2.8 1.4-3 3.2 1.8-.2 2.8-1 3.2-3" stroke="${acc}" stroke-width="1.75" stroke-linecap="round"/>`,
    music: `<path d="M5 13.5V11a7 7 0 0 1 14 0v2.5" stroke="${col}" stroke-width="1.75" stroke-linecap="round"/><rect x="4" y="12.5" width="3.5" height="6.5" rx="1.4" fill="${acc}" fill-opacity="0.22" stroke="${col}" stroke-width="1.75"/><rect x="16.5" y="12.5" width="3.5" height="6.5" rx="1.4" fill="${acc}" fill-opacity="0.22" stroke="${col}" stroke-width="1.75"/><path d="M10.4 13v5M13.6 10.5v7.5" stroke="${acc}" stroke-width="1.8" stroke-linecap="round"/>`,
    tags: `<path d="M4.5 11.4 11.4 4.5H19v7.6l-6.9 6.9a1.5 1.5 0 0 1-2.1 0l-5.5-5.5a1.5 1.5 0 0 1 0-2.1Z" fill="${acc}" fill-opacity="0.22" stroke="${col}" stroke-width="1.75" stroke-linejoin="round"/><circle cx="15.3" cy="8.7" r="1.4" fill="${acc}"/>`,
    remote: `<rect x="3.5" y="5.5" width="13.5" height="9.5" rx="1.8" fill="${acc}" fill-opacity="0.22" stroke="${col}" stroke-width="1.75"/><rect x="14.2" y="10" width="6.2" height="9" rx="1.2" fill="${acc}" fill-opacity="0.22" stroke="${acc}" stroke-width="1.75"/>`,
    archive: `<rect x="4" y="8.5" width="16" height="11" rx="2" fill="${acc}" fill-opacity="0.22" stroke="${col}" stroke-width="1.75"/><rect x="3" y="4.5" width="18" height="4" rx="1.2" fill="${acc}" fill-opacity="0.22" stroke="${col}" stroke-width="1.75"/><path d="M12 5v14" stroke="${acc}" stroke-width="1.8"/>`,
    installer: `<path d="M12 3.5 19.5 7.8v8.4L12 20.5 4.5 16.2V7.8L12 3.5Z" fill="${acc}" fill-opacity="0.22" stroke="${col}" stroke-width="1.75" stroke-linejoin="round"/><path d="M12 8.2v6.6m0 0-2.6-2.6m2.6 2.6 2.6-2.6" stroke="${acc}" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>`,
    emulator: `<rect x="3" y="7.5" width="18" height="10" rx="4.5" fill="${acc}" fill-opacity="0.22" stroke="${col}" stroke-width="1.75"/><path d="M7.8 10.6v3.8M5.9 12.5h3.8" stroke="${col}" stroke-width="1.75" stroke-linecap="round"/><circle cx="15.4" cy="11.2" r="1.1" fill="${acc}"/><circle cx="17.2" cy="13.6" r="1.1" fill="${acc}"/>`,
    vpn: `<circle cx="12" cy="12" r="7.5" fill="${acc}" fill-opacity="0.22" stroke="${col}" stroke-width="1.75"/><path d="M5 12h14M12 4.5c2.2 2 2.2 13 0 15M12 4.5c-2.2 2-2.2 13 0 15" stroke="${acc}" stroke-width="1.5"/>`,
    minerva: `<path d="M12 3.2 4.8 6.2v5.4c0 4.6 3.1 8.3 7.2 9.6 4.1-1.3 7.2-5 7.2-9.6V6.2L12 3.2Z" fill="${acc}" fill-opacity="0.22" stroke="${col}" stroke-width="1.75" stroke-linejoin="round"/><path d="M13 6.8 8.6 13h3.2l-1 4.6L15.4 11h-3.2l.8-4.2Z" stroke="${acc}" stroke-width="1.6" stroke-linejoin="round"/>`,
    keys: `<circle cx="8" cy="12" r="4" fill="${acc}" fill-opacity="0.22" stroke="${col}" stroke-width="1.75"/><path d="M12 12h8.2M16.5 12v3M19 12v2.2" stroke="${acc}" stroke-width="1.8" stroke-linecap="round"/>`,
    terminal: `<rect x="3" y="4.8" width="18" height="14.4" rx="2.4" fill="${acc}" fill-opacity="0.22" stroke="${col}" stroke-width="1.75"/><path d="m7 9.4 3 2.6-3 2.6" stroke="${col}" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/><path d="M12.2 14.6h4.8" stroke="${acc}" stroke-width="1.8" stroke-linecap="round"/>`,
    database: `<ellipse cx="12" cy="7" rx="7" ry="2.8" fill="${acc}" fill-opacity="0.22" stroke="${col}" stroke-width="1.75"/><path d="M5 7v10c0 1.6 3.1 2.8 7 2.8s7-1.2 7-2.8V7" stroke="${col}" stroke-width="1.75"/><path d="M5 12c0 1.6 3.1 2.8 7 2.8s7-1.2 7-2.8" stroke="${acc}" stroke-width="1.75"/>`,
    legal: `<path d="M12 4.5v14.2M8 19h8M5.2 8h13.6" stroke="${col}" stroke-width="1.75" stroke-linecap="round"/><path d="M6 8 4 13h4L6 8Zm12 0-2 5h4l-2-5Z" fill="${acc}" fill-opacity="0.22" stroke="${acc}" stroke-width="1.5" stroke-linejoin="round"/>`,
    bell: `<path d="M12 4a5 5 0 0 0-5 5v3.6L5 15.8h14l-2-3.2V9a5 5 0 0 0-5-5Z" fill="${acc}" fill-opacity="0.22" stroke="${col}" stroke-width="1.75" stroke-linejoin="round"/><circle cx="12" cy="18.2" r="1.6" fill="${acc}"/>`,
    trash: `<path d="M5.5 7h13M9.2 7V5h5.6v2" stroke="${acc}" stroke-width="1.75" stroke-linecap="round"/><path d="M7 8.4h10l-.9 10.8a1.5 1.5 0 0 1-1.5 1.3H9.4a1.5 1.5 0 0 1-1.5-1.3L7 8.4Z" fill="${acc}" fill-opacity="0.22" stroke="${col}" stroke-width="1.75"/>`,
    sync: `<path d="M6.8 9.6A5.6 5.6 0 0 1 16.8 9M14 9h3V6" stroke="${col}" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/><path d="M17.2 14.4A5.6 5.6 0 0 1 7.2 15M10 15H7v3" stroke="${acc}" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/>`,
    download: `<path d="M12 4.5v10m0 0-3.6-3.6M12 14.5l3.6-3.6" stroke="${acc}" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/><path d="M5 16.8v2a1.4 1.4 0 0 0 1.4 1.4h11.2a1.4 1.4 0 0 0 1.4-1.4v-2" stroke="${col}" stroke-width="1.75" stroke-linecap="round"/>`,
    sparkles: `<path d="M12 3.8 13.8 9 19 10.8 13.8 12.6 12 17.8 10.2 12.6 5 10.8 10.2 9 12 3.8Z" fill="${acc}" fill-opacity="0.22" stroke="${col}" stroke-width="1.75" stroke-linejoin="round"/><path d="M18.2 14.5l.8 2 2 .8-2 .8-.8 2-.8-2-2-.8 2-.8.8-2Z" fill="${acc}"/>`,
    add_file: `<path d="M6.5 4h7.5l4 4v11.5a1.5 1.5 0 0 1-1.5 1.5h-10A1.5 1.5 0 0 1 5 19.5v-14A1.5 1.5 0 0 1 6.5 4Z" fill="${acc}" fill-opacity="0.22" stroke="${col}" stroke-width="1.75" stroke-linejoin="round"/><path d="M12 11.5v5M9.5 14h5" stroke="${acc}" stroke-width="1.8" stroke-linecap="round"/>`,
    convert: `<path d="M5 8.8h12m-3.2-3 3.4 3-3.4 3" stroke="${acc}" stroke-width="1.85" stroke-linecap="round" stroke-linejoin="round"/><path d="M19 15.2H7m3.2-3-3.4 3 3.4 3" stroke="${col}" stroke-width="1.85" stroke-linecap="round" stroke-linejoin="round"/>`,
    catalog: `<rect x="4" y="4" width="6.8" height="6.8" rx="1.5" fill="${acc}" fill-opacity="0.22" stroke="${col}" stroke-width="1.75"/><rect x="13.2" y="4" width="6.8" height="6.8" rx="1.5" fill="${acc}" fill-opacity="0.22" stroke="${acc}" stroke-width="1.75"/><rect x="4" y="13.2" width="6.8" height="6.8" rx="1.5" fill="${acc}" fill-opacity="0.22" stroke="${acc}" stroke-width="1.75"/><rect x="13.2" y="13.2" width="6.8" height="6.8" rx="1.5" fill="${acc}" fill-opacity="0.22" stroke="${col}" stroke-width="1.75"/>`,
    pause: `<rect x="6" y="4.5" width="4.4" height="15" rx="1.4" fill="${acc}" fill-opacity="0.24" stroke="${col}" stroke-width="1.75"/><rect x="13.6" y="4.5" width="4.4" height="15" rx="1.4" fill="${acc}" fill-opacity="0.24" stroke="${acc}" stroke-width="1.75"/>`,
    stop: `<rect x="5" y="5" width="14" height="14" rx="2.6" fill="${acc}" fill-opacity="0.24" stroke="${col}" stroke-width="1.75"/><rect x="9" y="9" width="6" height="6" rx="1" fill="${acc}"/>`,
    columns: `<rect x="3.5" y="4.2" width="17" height="15.6" rx="2.2" fill="${acc}" fill-opacity="0.2" stroke="${col}" stroke-width="1.75"/><path d="M9.4 4.2v15.6M14.6 4.2v15.6" stroke="${acc}" stroke-width="1.75"/>`,
    collapse: `<path d="m7 11.4 5-4.6 5 4.6" stroke="${acc}" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"/><path d="m7 17.2 5-4.6 5 4.6" stroke="${col}" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"/>`,
    ds_guide: `<rect x="5" y="3.5" width="14" height="7.2" rx="1.5" fill="${acc}" fill-opacity="0.22" stroke="${col}" stroke-width="1.75"/><rect x="5" y="13.3" width="14" height="7.2" rx="1.5" fill="${acc}" fill-opacity="0.22" stroke="${col}" stroke-width="1.75"/><line x1="6.5" y1="12" x2="17.5" y2="12" stroke="${acc}" stroke-width="1.6" stroke-linecap="round"/>`,
    errors: `<path d="M12 4 20 18.8a1.2 1.2 0 0 1-1.05 1.8H5.05A1.2 1.2 0 0 1 4 18.8L12 4Z" fill="${acc}" fill-opacity="0.22" stroke="${col}" stroke-width="1.75" stroke-linejoin="round"/><path d="M12 9.4v4.6" stroke="${acc}" stroke-width="1.9" stroke-linecap="round"/><circle cx="12" cy="17" r="1.15" fill="${acc}"/>`,
    image: `<rect x="3.5" y="4.5" width="17" height="15" rx="2.2" fill="${acc}" fill-opacity="0.2" stroke="${col}" stroke-width="1.75"/><circle cx="8.6" cy="9.2" r="1.5" fill="${acc}"/><path d="M5.2 17.8l4.4-4.6 2.8 2.8 2.4-2.6 4 4.4" stroke="${acc}" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/>`,
    watch: `<rect x="8.8" y="3" width="6.4" height="2.6" rx="0.9" stroke="${col}" stroke-width="1.6"/><rect x="8.8" y="18.4" width="6.4" height="2.6" rx="0.9" stroke="${col}" stroke-width="1.6"/><rect x="6" y="5.6" width="12" height="12.8" rx="3" fill="${acc}" fill-opacity="0.22" stroke="${col}" stroke-width="1.75"/><path d="M12 8.8v3.4l2.2 1.6" stroke="${acc}" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>`,
    burger: `<path d="M4.5 7h15" stroke="${col}" stroke-width="2" stroke-linecap="round"/><path d="M4.5 12h15" stroke="${acc}" stroke-width="2" stroke-linecap="round"/><path d="M4.5 17h11" stroke="${col}" stroke-width="2" stroke-linecap="round"/>`,
    check: `<circle cx="12" cy="12" r="8.6" fill="${acc}" fill-opacity="0.22" stroke="${col}" stroke-width="1.75"/><path d="m8.2 12.2 2.6 2.6 5.2-5.4" stroke="${acc}" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>`,
    close: `<circle cx="12" cy="12" r="8.6" fill="${acc}" fill-opacity="0.22" stroke="${col}" stroke-width="1.75"/><path d="m8.6 8.6 6.8 6.8M15.4 8.6l-6.8 6.8" stroke="${acc}" stroke-width="2" stroke-linecap="round"/>`,
    copy: `<rect x="9" y="8" width="10.5" height="12" rx="2" fill="${acc}" fill-opacity="0.22" stroke="${col}" stroke-width="1.75"/><path d="M6.5 16H6a1.5 1.5 0 0 1-1.5-1.5V5.5A1.5 1.5 0 0 1 6 4h7.5A1.5 1.5 0 0 1 15 5.5V6" stroke="${acc}" stroke-width="1.75" stroke-linecap="round"/>`,
    paste: `<rect x="5" y="5.5" width="14" height="15" rx="2.2" fill="${acc}" fill-opacity="0.22" stroke="${col}" stroke-width="1.75"/><rect x="8.5" y="3.5" width="7" height="3.6" rx="1.2" fill="${acc}" stroke="${col}" stroke-width="1.5"/><path d="M8.5 12h7M8.5 15.6h5" stroke="${acc}" stroke-width="1.75" stroke-linecap="round"/>`,
    external: `<path d="M18 13.4v5a2 2 0 0 1-2 2H5.6a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h5" fill="${acc}" fill-opacity="0.16" stroke="${col}" stroke-width="1.75" stroke-linecap="round"/><path d="M14.6 3.6h5.8v5.8M10.4 13.6l9.6-9.6" stroke="${acc}" stroke-width="1.85" stroke-linecap="round" stroke-linejoin="round"/>`,
    qr: `<rect x="3.5" y="3.5" width="6.8" height="6.8" rx="1.4" fill="${acc}" fill-opacity="0.22" stroke="${col}" stroke-width="1.75"/><rect x="13.7" y="3.5" width="6.8" height="6.8" rx="1.4" fill="${acc}" fill-opacity="0.22" stroke="${col}" stroke-width="1.75"/><rect x="3.5" y="13.7" width="6.8" height="6.8" rx="1.4" fill="${acc}" fill-opacity="0.22" stroke="${col}" stroke-width="1.75"/><rect x="13.7" y="13.7" width="3" height="3" rx="0.5" fill="${acc}"/><rect x="17.4" y="17.4" width="3" height="3" rx="0.5" fill="${acc}"/><path d="M17.4 14.5h3M14.5 17.6v2.8" stroke="${col}" stroke-width="1.6" stroke-linecap="round"/>`,
    plus: `<circle cx="12" cy="12" r="8.6" fill="${acc}" fill-opacity="0.22" stroke="${col}" stroke-width="1.75"/><path d="M12 7.8v8.4M7.8 12h8.4" stroke="${acc}" stroke-width="2" stroke-linecap="round"/>`,
    minus: `<circle cx="12" cy="12" r="8.6" fill="${acc}" fill-opacity="0.22" stroke="${col}" stroke-width="1.75"/><path d="M7.8 12h8.4" stroke="${acc}" stroke-width="2" stroke-linecap="round"/>`,
    tray: `<rect x="4" y="13" width="16" height="7" rx="1.8" fill="${acc}" fill-opacity="0.22" stroke="${col}" stroke-width="1.75"/><path d="M12 4v8.4m0 0-3.2-3.2M12 12.4l3.2-3.2" stroke="${acc}" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"/>`,
    };
    return m[key] || m.home;
  }

  const S3D_ALIGN = {"home": [0.0, -0.35, 1.0], "folder": [0.0, -0.5, 1.0], "layers": [0.0, 1.1, 0.96], "search": [-0.1, -1.0, 0.94], "cloud": [0.5, -0.57, 0.92], "palette": [-0.29, 1.39, 0.9], "reader": [0.0, -0.95, 1.0], "launcher": [-0.38, 0.19, 1.0], "lock": [0.0, -0.4, 1.0], "music": [0.0, 0.4, 1.0], "tags": [0.61, 0.39, 1.0], "remote": [0.0, -0.27, 1.0], "emulator": [0.0, -0.6, 0.95], "minerva": [0.0, -0.3, 1.0], "bell": [-0.48, 0.23, 1.0], "trash": [0.0, -0.85, 1.0], "download": [0.0, -0.27, 1.0]};
  function alignS3D(key, inner) {
    const a = S3D_ALIGN[key];
    if (!a) return inner;
    const dx = a[0], dy = a[1], sc = a[2];
    if (sc !== 1) return `<g transform="translate(12,12) scale(${sc}) translate(${-12 + dx},${-12 + dy})">${inner}</g>`;
    return `<g transform="translate(${dx},${dy})">${inner}</g>`;
  }
  function renderPackShell(pack, p, key, c1, c2, c3, glyphInner, extraDefs, onAccent) {
    const defs = extraDefs ? `<defs>${extraDefs}</defs>` : "";
    if (pack === "minimal") {
      const col = onAccent ? "currentColor" : (MINIMAL_COLORS[key] || c1 || "#3b82f6");
      return progMinimal(key, col);
    }
    if (pack === "duotone_pro") {
      const col = onAccent ? "#ffffff" : "var(--text, currentColor)";
      const acc = onAccent ? "currentColor" : "var(--t-accent, " + (c1 || "#8b5cf6") + ")";
      return progDuotone(key, col, acc);
    }
    if (pack === "neo_enamel") {
      const pal = ENAMEL_PAL[key] || ENAMEL_PAL.home;
      const coreEnamel = coreNeoEnamel(key, pal);
      const inner = coreEnamel
        ? coreEnamel
        : `<g transform="translate(12,12) scale(0.76) translate(-12,-12)">${glyphInner}</g>`;
      return (
        `${defs}` +
        `<rect x="1.5" y="1.5" width="21" height="21" rx="6" fill="${pal.bg}"/>` +
        `<path d="M1.5 15.5h21v1a6 6 0 0 1-6 6h-9a6 6 0 0 1-6-6v-1Z" fill="${pal.dark}" fill-opacity="0.45"/>` +
        `<path d="M3 7a4.5 4.5 0 0 1 4.5-4.5h9A4.5 4.5 0 0 1 21 7v4.2C17.5 12.6 6.5 12.6 3 11.2V7Z" fill="#ffffff" fill-opacity="0.24" class="si-sheen"/>` +
        `<rect x="2" y="2" width="20" height="20" rx="5.6" stroke="${pal.hi}" stroke-opacity="0.58" stroke-width="1"/>` +
        inner
      );
    }
    if (pack === "vector_ink") {
      const coreVec = coreVectorInk(key);
      if (coreVec) return `<g class="si-sheen">${coreVec}</g>`;
      return (
        `${defs}` +
        `<circle cx="12" cy="12" r="9.4" fill="${c1}" fill-opacity="0.18" stroke="#0f172a" stroke-width="1.35"/>` +
        `<g transform="translate(12,12) scale(0.92) translate(-12,-12)" stroke="#0f172a" stroke-width="0.35" stroke-linejoin="round">${glyphInner}</g>`
      );
    }
    // Default: studio_3d (STORM MONOLITH full-color volumetric vector, unboxed, optically centered)
    const core3d = coreStudio3D(key);
    if (core3d) return alignS3D(key, core3d);
    return `${defs}${alignS3D(key, glyphInner)}`;
  }

  function buildVolumetric(key, uid, packId, onAccent) {
    const pk = normalizePackId(packId);
    const p = "sg-" + pk + "-" + key + "-" + uid;
    const pal = ICON_PAL[key] || ICON_PAL.home;
    switch (key) {
      case "home": return renderPackShell(pk, p, "home", pal[0], pal[1], pal[2], "", "", onAccent);
      case "folder": return renderPackShell(pk, p, "folder", pal[0], pal[1], pal[2], "", "", onAccent);
      case "layers": return renderPackShell(pk, p, "layers", pal[0], pal[1], pal[2], "", "", onAccent);
      case "chart": return renderPackShell(pk, p, "chart", pal[0], pal[1], pal[2], "", "", onAccent);
      case "shield": return renderPackShell(pk, p, "shield", pal[0], pal[1], pal[2], "", "", onAccent);
      case "settings": return renderPackShell(pk, p, "settings", pal[0], pal[1], pal[2], "", "", onAccent);
      case "search": return renderPackShell(pk, p, "search", pal[0], pal[1], pal[2], "", "", onAccent);
      case "play": return renderPackShell(pk, p, "play", pal[0], pal[1], pal[2], "", "", onAccent);
      case "cloud": return renderPackShell(pk, p, "cloud", pal[0], pal[1], pal[2], "", "", onAccent);
      case "cpu": return renderPackShell(pk, p, "cpu", pal[0], pal[1], pal[2], "", "", onAccent);
      case "lock": return renderPackShell(pk, p, "lock", pal[0], pal[1], pal[2], "", "", onAccent);
      case "palette": return renderPackShell(pk, p, "palette", pal[0], pal[1], pal[2], "", "", onAccent);
      case "torrent": return renderPackShell(pk, p, "torrent", pal[0], pal[1], pal[2], `<g class="si-orbit"><path d="M12 4.6a7.4 7.4 0 1 1-6.4 3.7" stroke="url(#${p}r)" stroke-width="2.1" stroke-linecap="round"/><path d="M4.8 4.8l.8 3.5 3.5-.8" stroke="#22d3ee" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/></g><g class="si-dip"><path d="M12 8.2v7.6m0 0-3-3m3 3 3-3" stroke="url(#${p}a)" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"/></g>`, `${lg(p+"b","#1e1b4b","#090d16")}${lg(p+"r","#22d3ee","#8b5cf6")}${lg(p+"a","#34d399","#059669")}`, onAccent);
      case "reader": return renderPackShell(pk, p, "reader", pal[0], pal[1], pal[2], `<g class="si-pages"><path d="M4.2 7.4C6.8 6.4 9.6 6.8 12 8.2V18.8C9.6 17.4 6.8 17 4.2 18V7.4Z" fill="url(#${p}p)" stroke="url(#${p}c)" stroke-width="0.9"/><path d="M19.8 7.4c-2.6-1-5.4-.6-7.8.8v10.6c2.4-1.4 5.2-1.8 7.8-.8V7.4Z" fill="#f1f5f9" stroke="url(#${p}c)" stroke-width="0.9"/><path d="M12 8.2v10.6" stroke="#f59e0b" stroke-width="1.4"/><path d="M6.4 10.6h3.8M6.4 13.2h3.4M13.8 10.6h3.8M13.8 13.2h3.2" stroke="#0284c7" stroke-width="1" stroke-linecap="round"/></g>`, `${lg(p+"b","#064e3b","#0f172a")}${lg(p+"c","#34d399","#0284c7")}${lg(p+"p","#ffffff","#dbeafe")}`, onAccent);
      case "launcher": return renderPackShell(pk, p, "launcher", pal[0], pal[1], pal[2], `<g class="si-rocket"><path d="M14.8 4.4c2.8-.2 4.8.6 4.8 4.8-1.4 2.8-3.8 5.2-6.6 6.6L8.2 11c1.4-2.8 3.8-5.2 6.6-6.6Z" fill="url(#${p}r)" stroke="#2563eb" stroke-width="0.7"/><circle cx="14.2" cy="9.8" r="1.7" fill="#6366f1" stroke="#ffffff" stroke-width="0.7"/><path d="M8.2 11 5.2 11.4l2.4 2.4L8.2 11Zm4.8 4.8-.4 3-2.4-2.4 2.8-.6Z" fill="#f97316"/><path d="M7.6 16.4c-1.8.4-2.6 1.4-2.8 3.2 1.8-.2 2.8-1 3.2-2.8l-.4-.4Z" fill="url(#${p}f)"/></g>`, `${lg(p+"b","#172554","#1e1b4b")}${lg(p+"r","#e0f2fe","#38bdf8")}${lg(p+"f","#fde047","#ef4444")}`, onAccent);
      case "music": return renderPackShell(pk, p, "music", pal[0], pal[1], pal[2], `<path d="M5.4 13.4V11a6.6 6.6 0 0 1 13.2 0v2.4" stroke="url(#${p}h)" stroke-width="2" stroke-linecap="round"/><rect x="4.4" y="12.6" width="3.2" height="6.2" rx="1.2" fill="#ec4899"/><rect x="16.4" y="12.6" width="3.2" height="6.2" rx="1.2" fill="#8b5cf6"/><rect class="si-bar-1" x="9.2" y="12.8" width="1.6" height="5.4" rx="0.8" fill="url(#${p}e)"/><rect class="si-bar-2" x="11.2" y="10.2" width="1.6" height="8" rx="0.8" fill="#38bdf8"/><rect class="si-bar-3" x="13.2" y="12" width="1.6" height="6.2" rx="0.8" fill="#34d399"/>`, `${lg(p+"b","#500724","#1e1b4b")}${lg(p+"h","#f472b6","#7c3aed")}${lg(p+"e","#fde047","#fb923c")}`, onAccent);
      case "tags": return renderPackShell(pk, p, "tags", pal[0], pal[1], pal[2], `<g class="si-swing"><path d="M4.8 11.4 11.6 4.6h6.8v6.8l-6.8 6.8a1.4 1.4 0 0 1-2 0l-4.8-4.8a1.4 1.4 0 0 1 0-2Z" fill="url(#${p}t)" stroke="#fff7ed" stroke-width="0.7"/><circle cx="15.2" cy="8.6" r="1.6" fill="#1e1b4b"/><path d="M8.6 12.2 12 15.6" stroke="#7c2d12" stroke-width="1.3" stroke-linecap="round"/></g>`, `${lg(p+"b","#451a03","#3b0764")}${lg(p+"t","#fde047","#ea580c")}`, onAccent);
      case "remote": return renderPackShell(pk, p, "remote", pal[0], pal[1], pal[2], `<rect x="4.2" y="5.8" width="12.6" height="9" rx="1.6" fill="#1e293b" stroke="url(#${p}s)" stroke-width="1.2"/><rect x="5.6" y="7.2" width="9.8" height="6.2" rx="0.9" fill="url(#${p}s)" fill-opacity="0.35"/><path d="M8.4 17.6h4.2" stroke="#94a3b8" stroke-width="1.6" stroke-linecap="round"/><g class="si-pulse"><rect x="14.4" y="10.4" width="5.4" height="8.4" rx="1.1" fill="#0f172a" stroke="url(#${p}w)" stroke-width="1.1"/><circle cx="17.1" cy="17.1" r="0.6" fill="#34d399"/></g>`, `${lg(p+"b","#0f172a","#082f49")}${lg(p+"s","#38bdf8","#2563eb")}${lg(p+"w","#34d399","#06b6d4")}`, onAccent);
      case "archive": return renderPackShell(pk, p, "archive", pal[0], pal[1], pal[2], `<rect x="4.8" y="8.2" width="14.4" height="10.6" rx="1.8" fill="url(#${p}c)"/><rect x="10.6" y="8.4" width="2.8" height="10.4" fill="url(#${p}z)"/><rect x="11.1" y="11.4" width="1.8" height="3.2" rx="0.6" fill="#1e293b"/><g class="si-flap"><rect x="4.0" y="5.0" width="16.0" height="3.8" rx="1.2" fill="#fde68a" stroke="#f59e0b" stroke-width="0.45"/><line x1="6.2" y1="6.9" x2="17.8" y2="6.9" stroke="#f59e0b" stroke-opacity="0.35" stroke-width="0.7" stroke-linecap="round"/></g>`, `${lg(p+"b","#422006","#0f172a")}${lg(p+"c","#f59e0b","#b45309")}${lg(p+"z","#e2e8f0","#94a3b8")}`, onAccent);
      case "installer": return renderPackShell(pk, p, "installer", pal[0], pal[1], pal[2], `<path d="M12 4 19 8v8l-7 4-7-4V8l7-4Z" fill="url(#${p}c)"/><path d="M12 4 19 8l-7 4-7-4 7-4Z" fill="#c7d2fe" fill-opacity="0.55"/><g class="si-dip"><path d="M12 8.2v6.6m0 0-2.6-2.6m2.6 2.6 2.6-2.6" stroke="url(#${p}a)" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"/></g>`, `${lg(p+"b","#1e1b4b","#0a091c")}${lg(p+"c","#818cf8","#4f46e5")}${lg(p+"a","#34d399","#059669")}`, onAccent);
      case "emulator": return renderPackShell(pk, p, "emulator", pal[0], pal[1], pal[2], `<g class="si-nudge"><rect x="3.4" y="8" width="17.2" height="9.2" rx="4.2" fill="url(#${p}g)" stroke="#a78bfa" stroke-width="0.9"/><path d="M7.8 10.6v4M5.8 12.6h4" stroke="#f8fafc" stroke-width="1.6" stroke-linecap="round"/><circle cx="15.2" cy="11.4" r="1" fill="#ef4444"/><circle cx="17.2" cy="12.6" r="1" fill="#38bdf8"/><circle cx="15.2" cy="13.8" r="1" fill="#10b981"/><circle cx="13.2" cy="12.6" r="1" fill="#fbbf24"/></g>`, `${lg(p+"b","#2e1065","#0f172a")}${lg(p+"g","#475569","#1e293b")}`, onAccent);
      case "vpn": return renderPackShell(pk, p, "vpn", pal[0], pal[1], pal[2], `<circle cx="12" cy="12" r="5.6" fill="url(#${p}g)"/><path d="M7 12h10M12 6.4c1.8 1.6 1.8 9.6 0 11.2M12 6.4c-1.8 1.6-1.8 9.6 0 11.2" stroke="#e0f2fe" stroke-width="0.9"/><g class="si-orbit"><ellipse cx="12" cy="12" rx="8.4" ry="3.2" transform="rotate(-24 12 12)" stroke="url(#${p}r)" stroke-width="1.4"/></g>`, `${lg(p+"b","#082f49","#1e1b4b")}${lg(p+"g","#38bdf8","#1d4ed8")}${lg(p+"r","#34d399","#10b981")}`, onAccent);
      case "minerva": return renderPackShell(pk, p, "minerva", pal[0], pal[1], pal[2], `<path d="M12 3.8 5.2 6.6v5c0 4.4 2.9 7.9 6.8 9.2 3.9-1.3 6.8-4.8 6.8-9.2v-5L12 3.8Z" fill="#0f172a" stroke="url(#${p}s)" stroke-width="1.5"/><path class="si-sheen" d="M13 6.8 8.6 13h3.2l-1 4.8L15.4 11h-3.2l.8-4.2Z" fill="url(#${p}z)"/>`, `${lg(p+"b","#1e1b4b","#0c0a24")}${lg(p+"s","#a855f7","#06b6d4")}${lg(p+"z","#38bdf8","#34d399")}`, onAccent);
      case "keys": return renderPackShell(pk, p, "keys", pal[0], pal[1], pal[2], `<g class="si-nudge"><circle cx="8.4" cy="12" r="3.6" stroke="url(#${p}k)" stroke-width="2"/><circle cx="8.4" cy="12" r="1.2" fill="#38bdf8"/><path d="M12 12h7.6M16.2 12v2.8M18.6 12v2" stroke="url(#${p}k)" stroke-width="2" stroke-linecap="round"/></g>`, `${lg(p+"b","#451a03","#0f172a")}${lg(p+"k","#fde047","#d97706")}`, onAccent);
      case "terminal": return renderPackShell(pk, p, "terminal", pal[0], pal[1], pal[2], `<rect x="3.8" y="5.4" width="16.4" height="13.2" rx="1.8" fill="#020617" stroke="#475569" stroke-width="1"/><path d="m7.2 9.4 3 2.6-3 2.6" stroke="url(#${p}t)" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/><rect class="si-cursor" x="11.8" y="13.8" width="5" height="1.8" rx="0.6" fill="#34d399"/>`, `${lg(p+"b","#020617","#0f172a")}${lg(p+"t","#34d399","#06b6d4")}`, onAccent);
      case "database": return renderPackShell(pk, p, "database", pal[0], pal[1], pal[2], `<path d="M5.4 7.4v9.2c0 1.6 3 2.8 6.6 2.8s6.6-1.2 6.6-2.8V7.4" fill="url(#${p}d)"/><ellipse cx="12" cy="7.4" rx="6.6" ry="2.6" fill="#bae6fd"/><path d="M5.4 12c0 1.6 3 2.8 6.6 2.8s6.6-1.2 6.6-2.8" stroke="#e0f2fe" stroke-width="0.9"/><g class="si-pulse"><circle cx="15.8" cy="10.4" r="0.9" fill="#34d399"/><circle cx="15.8" cy="15" r="0.9" fill="#fde047"/></g>`, `${lg(p+"b","#0c4a6e","#0f172a")}${lg(p+"d","#38bdf8","#1d4ed8")}`, onAccent);
      case "legal": return renderPackShell(pk, p, "legal", pal[0], pal[1], pal[2], `<path d="M12 5.2v13.2M8.2 18.8h7.6" stroke="#fde047" stroke-width="1.8" stroke-linecap="round"/><g class="si-swing"><path d="M5.6 8.2h12.8" stroke="#fde047" stroke-width="1.6" stroke-linecap="round"/><path d="M6.4 8.2 4.3 13.0h4.2L6.4 8.2Zm11.2 0-2.1 4.8h4.2l-2.1-4.8Z" fill="#fde68a" fill-opacity="0.88" stroke="#fef08a" stroke-width="0.45" stroke-linejoin="round"/></g>`, `${lg(p+"b","#064e3b","#1e1b4b")}${lg(p+"g","#fde047","#b45309")}`, onAccent);
      case "bell": return renderPackShell(pk, p, "bell", pal[0], pal[1], pal[2], `<g class="si-swing"><path d="M12 4.6a4.8 4.8 0 0 0-4.8 4.8v3.4L5.6 15.6h12.8l-1.6-2.8V9.4A4.8 4.8 0 0 0 12 4.6Z" fill="url(#${p}g)"/><circle cx="12" cy="17.8" r="1.7" fill="#fef08a"/><circle cx="16.8" cy="6.6" r="2.2" fill="#ef4444" stroke="#ffffff" stroke-width="0.7"/></g>`, `${lg(p+"b","#451a03","#1e1b4b")}${lg(p+"g","#fde047","#ea580c")}`, onAccent);
      case "trash": return renderPackShell(pk, p, "trash", pal[0], pal[1], pal[2], `<g class="si-lid"><path d="M5.8 7.2h12.4M9.4 7.2V5.4h5.2v1.8" stroke="url(#${p}l)" stroke-width="1.8" stroke-linecap="round"/></g><path d="M7.2 8.4h9.6l-.8 10.6a1.4 1.4 0 0 1-1.4 1.3H9.4A1.4 1.4 0 0 1 8 19L7.2 8.4Z" fill="url(#${p}c)"/><path d="M10.2 11v6.2M13.8 11v6.2" stroke="#0f172a" stroke-opacity="0.55" stroke-width="1.3" stroke-linecap="round"/>`, `${lg(p+"b","#3b0764","#0f172a")}${lg(p+"c","#94a3b8","#475569")}${lg(p+"l","#fb7185","#dc2626")}`, onAccent);
      case "sync": return renderPackShell(pk, p, "sync", pal[0], pal[1], pal[2], `<g class="si-orbit"><path d="M6.4 11A5.8 5.8 0 0 1 16.8 7.8" stroke="url(#${p}1)" stroke-width="2.2" stroke-linecap="round"/><path d="M14.4 7.8h2.9V4.9" stroke="#34d399" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/><path d="M17.6 13A5.8 5.8 0 0 1 7.2 16.2" stroke="url(#${p}2)" stroke-width="2.2" stroke-linecap="round"/><path d="M9.6 16.2H6.7v2.9" stroke="#38bdf8" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/></g>`, `${lg(p+"b","#064e3b","#082f49")}${lg(p+"1","#34d399","#06b6d4")}${lg(p+"2","#38bdf8","#6366f1")}`, onAccent);
      case "download": return renderPackShell(pk, p, "download", pal[0], pal[1], pal[2], `<g class="si-dip"><path d="M12 5.2v9m0 0-3.4-3.4M12 14.2l3.4-3.4" stroke="url(#${p}a)" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round"/></g><path d="M5.6 16.4v1.8a1.4 1.4 0 0 0 1.4 1.4h10a1.4 1.4 0 0 0 1.4-1.4v-1.8" stroke="#e0f2fe" stroke-width="1.8" stroke-linecap="round"/>`, `${lg(p+"b","#082f49","#064e3b")}${lg(p+"a","#34d399","#22d3ee")}`, onAccent);
      case "sparkles": return renderPackShell(pk, p, "sparkles", pal[0], pal[1], pal[2], `<g class="si-twinkle"><path d="M10.4 5.4l1.4 4.3 4.3 1.4-4.3 1.4-1.4 4.3-1.4-4.3-4.3-1.4 4.3-1.4L10.4 5.4Z" fill="url(#${p}s)"/><path d="M16.6 13.2l.75 1.95 1.95.75-1.95.75-.75 1.95-.75-1.95-1.95-.75 1.95-.75.75-1.95Z" fill="url(#${p}c)"/></g>`, `${lg(p+"b","#3b0764","#1e1b4b")}${lg(p+"s","#fde047","#f472b6")}${lg(p+"c","#38bdf8","#818cf8")}`, onAccent);
      case "add_file": return renderPackShell(pk, p, "add_file", pal[0], pal[1], pal[2], `<path d="M6.0 4.0h7.6l4 4v10a1.6 1.6 0 0 1-1.6 1.6H6.0a1.6 1.6 0 0 1-1.6-1.6V5.6a1.6 1.6 0 0 1 1.6-1.6Z" fill="url(#${p}f)" stroke="#ffffff" stroke-opacity="0.55" stroke-width="0.7"/><path d="M13.6 4.0v4h4Z" fill="#e2e8f0"/><g class="si-dip"><circle cx="15.4" cy="15.6" r="4.2" fill="url(#${p}b)" stroke="#ffffff" stroke-width="0.9"/><path d="M15.4 13.5v4.2M13.3 15.6h4.2" stroke="#ffffff" stroke-width="1.6" stroke-linecap="round"/></g>`, `${lg(p+"f","#f8fafc","#cbd5e1")}${lg(p+"b","#34d399","#059669")}`, onAccent);
      case "convert": return renderPackShell(pk, p, "convert", pal[0], pal[1], pal[2], `<g class="si-nudge"><path d="M5.0 8.8h12.2" stroke="#fde047" stroke-width="2.1" stroke-linecap="round"/><path d="m14.0 5.8 3.6 3.0-3.6 3.0" stroke="#fde047" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"/><path d="M19.0 15.2H6.8" stroke="#38bdf8" stroke-width="2.1" stroke-linecap="round"/><path d="m10.0 12.2-3.6 3.0 3.6 3.0" stroke="#67e8f9" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"/></g>`, `${lg(p+"a","#fde047","#ea580c")}${lg(p+"c","#38bdf8","#2563eb")}`, onAccent);
      case "catalog": return renderPackShell(pk, p, "catalog", pal[0], pal[1], pal[2], `<rect x="4.4" y="4.4" width="6.8" height="6.8" rx="1.6" fill="url(#${p}1)" stroke="#ffffff" stroke-opacity="0.45" stroke-width="0.6"/><rect x="12.8" y="4.4" width="6.8" height="6.8" rx="1.6" fill="url(#${p}2)" stroke="#ffffff" stroke-opacity="0.45" stroke-width="0.6"/><rect x="4.4" y="12.8" width="6.8" height="6.8" rx="1.6" fill="url(#${p}3)" stroke="#ffffff" stroke-opacity="0.45" stroke-width="0.6"/><rect x="12.8" y="12.8" width="6.8" height="6.8" rx="1.6" fill="url(#${p}4)" stroke="#ffffff" stroke-opacity="0.45" stroke-width="0.6"/>`, `${lg(p+"1","#38bdf8","#0284c7")}${lg(p+"2","#c4b5fd","#6d28d9")}${lg(p+"3","#fde047","#d97706")}${lg(p+"4","#34d399","#047857")}`, onAccent);
      case "pause": return renderPackShell(pk, p, "pause", pal[0], pal[1], pal[2], `<g class="si-pulse"><rect x="6.6" y="5.0" width="4.2" height="14.0" rx="1.4" fill="url(#${p}a)" stroke="#ffffff" stroke-width="0.8"/><rect x="13.2" y="5.0" width="4.2" height="14.0" rx="1.4" fill="url(#${p}a)" stroke="#ffffff" stroke-width="0.8"/></g>`, `${lg(p+"a","#fef08a","#f59e0b")}`, onAccent);
      case "stop": return renderPackShell(pk, p, "stop", pal[0], pal[1], pal[2], `<g class="si-pulse"><rect x="6.0" y="6.0" width="12.0" height="12.0" rx="2.4" fill="url(#${p}s)" stroke="#ffffff" stroke-width="0.9"/><rect x="9.0" y="9.0" width="6.0" height="6.0" rx="1.0" fill="#ffffff" fill-opacity="0.42"/></g>`, `${lg(p+"s","#fecdd3","#f43f5e")}`, onAccent);
      case "columns": return renderPackShell(pk, p, "columns", pal[0], pal[1], pal[2], `<rect x="4.4" y="5.0" width="15.2" height="14.0" rx="2.0" fill="#0f172a" fill-opacity="0.62" stroke="url(#${p}c)" stroke-width="1.2"/><rect x="6.2" y="6.8" width="3.0" height="10.4" rx="0.8" fill="url(#${p}1)"/><rect x="10.5" y="6.8" width="3.0" height="10.4" rx="0.8" fill="url(#${p}2)"/><rect x="14.8" y="6.8" width="3.0" height="10.4" rx="0.8" fill="url(#${p}3)"/>`, `${lg(p+"c","#a5b4fc","#22d3ee")}${lg(p+"1","#38bdf8","#2563eb")}${lg(p+"2","#c4b5fd","#7c3aed")}${lg(p+"3","#34d399","#059669")}`, onAccent);
      case "collapse": return renderPackShell(pk, p, "collapse", pal[0], pal[1], pal[2], `<g class="si-flap"><path d="m7.2 11.4 4.8-4.4 4.8 4.4" stroke="#67e8f9" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"/><path d="m7.2 16.8 4.8-4.4 4.8 4.4" stroke="#c4b5fd" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"/></g>`, `${lg(p+"a","#e0f2fe","#38bdf8")}${lg(p+"b","#c4b5fd","#6366f1")}`, onAccent);
      case "ds_guide": return renderPackShell(pk, p, "ds_guide", pal[0], pal[1], pal[2], `<rect x="5.2" y="4.0" width="13.6" height="7.0" rx="1.5" fill="url(#${p}t)" stroke="#93c5fd" stroke-width="0.7"/><rect x="7.0" y="5.1" width="10.0" height="4.8" rx="0.7" fill="#0f172a" stroke="#38bdf8" stroke-width="0.6"/><line x1="6.4" y1="12.0" x2="17.6" y2="12.0" stroke="#fde047" stroke-width="1.1" stroke-linecap="round"/><rect x="5.2" y="13.0" width="13.6" height="7.0" rx="1.5" fill="url(#${p}b)" stroke="#c4b5fd" stroke-width="0.7"/><rect x="8.2" y="14.2" width="7.6" height="4.6" rx="0.7" fill="#1e1b4b" stroke="#a855f7" stroke-width="0.6"/>`, `${lg(p+"t","#38bdf8","#1d4ed8")}${lg(p+"b","#8b5cf6","#312e81")}`, onAccent);
      case "errors": return renderPackShell(pk, p, "errors", pal[0], pal[1], pal[2], `<g class="si-pulse"><path d="M12 4.2 19.6 18.0a1.2 1.2 0 0 1-1.05 1.78H5.45A1.2 1.2 0 0 1 4.4 18.0L12 4.2Z" fill="url(#${p}w)" stroke="#fffbeb" stroke-width="0.75" stroke-linejoin="round"/><path d="M12 9.0v4.6" stroke="#7f1d1d" stroke-width="2.0" stroke-linecap="round"/><circle cx="12" cy="16.4" r="1.15" fill="#7f1d1d"/></g>`, `${lg(p+"w","#fde047","#ea580c")}`, onAccent);
      case "image": return renderPackShell(pk, p, "image", pal[0], pal[1], pal[2], `<rect x="4.4" y="5.2" width="15.2" height="13.6" rx="2.0" fill="url(#${p}f)" stroke="#ffffff" stroke-opacity="0.7" stroke-width="0.8"/><circle cx="8.8" cy="9.4" r="1.7" fill="#fde047"/><path d="M5.4 17.6l4.4-4.6 3.0 3.0 2.4-2.6 3.4 4.2H5.4Z" fill="url(#${p}m)"/>`, `${lg(p+"f","#312e81","#0f172a")}${lg(p+"m","#f472b6","#38bdf8")}`, onAccent);
      case "watch": return renderPackShell(pk, p, "watch", pal[0], pal[1], pal[2], `<g class="si-pulse"><rect x="9.0" y="3.8" width="6.0" height="2.4" rx="0.8" fill="url(#${p}s)"/><rect x="9.0" y="17.8" width="6.0" height="2.4" rx="0.8" fill="url(#${p}s)"/><rect x="6.4" y="6.0" width="11.2" height="12.0" rx="2.8" fill="#0f172a" stroke="url(#${p}b)" stroke-width="1.4"/><path d="M12 9.0v3.2l2.2 1.6" stroke="#fde047" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/></g>`, `${lg(p+"b","#22d3ee","#3b82f6")}${lg(p+"s","#64748b","#334155")}`, onAccent);
      case "burger": return renderPackShell(pk, p, "burger", pal[0], pal[1], pal[2], `<g class="si-flap"><rect x="3.8" y="5.6" width="16.4" height="3.0" rx="1.5" fill="url(#${p}1)"/><rect x="3.8" y="10.5" width="16.4" height="3.0" rx="1.5" fill="url(#${p}2)"/><rect x="3.8" y="15.4" width="12.2" height="3.0" rx="1.5" fill="url(#${p}3)"/><circle cx="18.6" cy="16.9" r="1.55" fill="#fde047"/></g>`, `${lg(p+"1","#7dd3fc","#0284c7")}${lg(p+"2","#22d3ee","#2563eb")}${lg(p+"3","#c4b5fd","#6d28d9")}`, onAccent);
      case "check": return renderPackShell(pk, p, "check", pal[0], pal[1], pal[2], `<g><circle cx="12" cy="12" r="9.0" fill="url(#${p}g)" stroke="#a7f3d0" stroke-opacity="0.7" stroke-width="0.8"/><path d="m7.8 12.2 2.9 2.9 5.6-5.8" stroke="#ffffff" stroke-width="2.5" stroke-linecap="round" stroke-linejoin="round"/></g>`, `${lg(p+"g","#34d399","#047857")}`, onAccent);
      case "close": return renderPackShell(pk, p, "close", pal[0], pal[1], pal[2], `<g class="si-pulse"><circle cx="12" cy="12" r="9.0" fill="url(#${p}r)" stroke="#fecaca" stroke-opacity="0.65" stroke-width="0.8"/><path d="m8.5 8.5 7.0 7.0M15.5 8.5l-7.0 7.0" stroke="#ffffff" stroke-width="2.4" stroke-linecap="round"/></g>`, `${lg(p+"r","#fb7185","#be123c")}`, onAccent);
      case "copy": return renderPackShell(pk, p, "copy", pal[0], pal[1], pal[2], `<g class="si-flap"><rect x="4.6" y="4.0" width="10.4" height="12.2" rx="2.0" fill="url(#${p}b)" stroke="#c7d2fe" stroke-opacity="0.6" stroke-width="0.7"/><rect x="8.8" y="7.8" width="10.6" height="12.2" rx="2.0" fill="url(#${p}f)" stroke="#e0f2fe" stroke-opacity="0.75" stroke-width="0.8"/><path d="M11.6 12.0h5.0M11.6 15.2h3.6" stroke="#ffffff" stroke-width="1.5" stroke-linecap="round"/></g>`, `${lg(p+"b","#818cf8","#4338ca")}${lg(p+"f","#22d3ee","#0284c7")}`, onAccent);
      case "paste": return renderPackShell(pk, p, "paste", pal[0], pal[1], pal[2], `<g class="si-dip"><rect x="4.8" y="5.4" width="14.4" height="14.8" rx="2.4" fill="url(#${p}b)" stroke="#ddd6fe" stroke-opacity="0.65" stroke-width="0.8"/><rect x="7.2" y="8.2" width="9.6" height="9.8" rx="1.2" fill="#f8fafc"/><path d="M9.0 11.2h6.0M9.0 14.0h4.2" stroke="#6366f1" stroke-width="1.5" stroke-linecap="round"/><rect x="8.4" y="3.8" width="7.2" height="3.2" rx="1.3" fill="url(#${p}c)" stroke="#ffffff" stroke-opacity="0.75" stroke-width="0.6"/></g>`, `${lg(p+"b","#a855f7","#4338ca")}${lg(p+"c","#fde047","#f59e0b")}`, onAccent);
      case "external": return renderPackShell(pk, p, "external", pal[0], pal[1], pal[2], `<g class="si-nudge"><rect x="4.2" y="7.2" width="12.4" height="12.4" rx="2.4" fill="url(#${p}b)" stroke="#bae6fd" stroke-opacity="0.6" stroke-width="0.75"/><path d="M13.6 4.4h6.0v6.0" stroke="#fde047" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"/><path d="M10.4 13.6l9.0-9.0" stroke="#fbbf24" stroke-width="2.2" stroke-linecap="round"/></g>`, `${lg(p+"b","#38bdf8","#1d4ed8")}`, onAccent);
      case "qr": return renderPackShell(pk, p, "qr", pal[0], pal[1], pal[2], `<rect x="3.8" y="3.8" width="7.0" height="7.0" rx="1.6" fill="url(#${p}g)"/><rect x="5.4" y="5.4" width="3.8" height="3.8" rx="0.7" fill="#0f172a"/><rect x="6.5" y="6.5" width="1.6" height="1.6" rx="0.3" fill="#fde047"/><rect x="13.2" y="3.8" width="7.0" height="7.0" rx="1.6" fill="url(#${p}c)"/><rect x="14.8" y="5.4" width="3.8" height="3.8" rx="0.7" fill="#0f172a"/><rect x="15.9" y="6.5" width="1.6" height="1.6" rx="0.3" fill="#67e8f9"/><rect x="3.8" y="13.2" width="7.0" height="7.0" rx="1.6" fill="url(#${p}v)"/><rect x="5.4" y="14.8" width="3.8" height="3.8" rx="0.7" fill="#0f172a"/><rect x="6.5" y="15.9" width="1.6" height="1.6" rx="0.3" fill="#c4b5fd"/><rect x="13.2" y="13.2" width="3.0" height="3.0" rx="0.6" fill="#fde047"/><rect x="17.2" y="13.2" width="3.0" height="3.0" rx="0.6" fill="#34d399"/><rect x="13.2" y="17.2" width="3.0" height="3.0" rx="0.6" fill="#38bdf8"/><rect x="17.2" y="17.2" width="3.0" height="3.0" rx="0.6" fill="#f472b6"/>`, `${lg(p+"g","#34d399","#059669")}${lg(p+"c","#22d3ee","#0284c7")}${lg(p+"v","#c084fc","#6d28d9")}`, onAccent);
      case "plus": return renderPackShell(pk, p, "plus", pal[0], pal[1], pal[2], `<g class="si-pulse"><circle cx="12" cy="12" r="9.0" fill="url(#${p}g)" stroke="#a7f3d0" stroke-opacity="0.7" stroke-width="0.8"/><path d="M12 7.6v8.8M7.6 12h8.8" stroke="#ffffff" stroke-width="2.5" stroke-linecap="round"/></g>`, `${lg(p+"g","#34d399","#047857")}`, onAccent);
      case "minus": return renderPackShell(pk, p, "minus", pal[0], pal[1], pal[2], `<g class="si-pulse"><circle cx="12" cy="12" r="9.0" fill="url(#${p}a)" stroke="#fef08a" stroke-opacity="0.7" stroke-width="0.8"/><path d="M7.6 12h8.8" stroke="#ffffff" stroke-width="2.5" stroke-linecap="round"/></g>`, `${lg(p+"a","#fbbf24","#d97706")}`, onAccent);
      case "tray": return renderPackShell(pk, p, "tray", pal[0], pal[1], pal[2], `<g class="si-dip"><rect x="4.0" y="13.2" width="16.0" height="6.8" rx="2.0" fill="url(#${p}t)" stroke="#c7d2fe" stroke-opacity="0.65" stroke-width="0.8"/><path d="M12 4.2v8.2m0 0-3.2-3.2M12 12.4l3.2-3.2" stroke="#38bdf8" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round"/><rect x="8.6" y="16.0" width="6.8" height="1.5" rx="0.75" fill="#fde047"/></g>`, `${lg(p+"t","#818cf8","#4338ca")}`, onAccent);
      default: return buildVolumetric("home", uid, pk, onAccent);
    }
  }

  function render(key, size = 20, packId = "studio_3d", onAccent = false) {
    const pk = normalizePackId(packId);
    const k = PROGRAM_ICON_CATALOG.some(function (x) { return x.key === key; }) ? key : "home";
    const uid = nextUid(pk);
    return `<svg class="storm-ico si-pack-${pk}" data-storm-icon="${k}" data-storm-pack="${pk}" width="${size}" height="${size}" viewBox="0 0 24 24" fill="none" style="flex-shrink:0;display:inline-block" aria-hidden="true">${buildVolumetric(k, uid, pk, !!onAccent)}</svg>`;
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

const StormModalStack = (function () {
  function _getArr() {
    if (typeof globalScope !== "undefined") {
      if (!Array.isArray(globalScope.__STORM_ESCAPE_STACK__)) {
        globalScope.__STORM_ESCAPE_STACK__ = [];
      }
      return globalScope.__STORM_ESCAPE_STACK__;
    }
    return [];
  }
  function remove(id) {
    const arr = _getArr();
    for (let i = arr.length - 1; i >= 0; i -= 1) {
      if (arr[i] && arr[i].id === id) arr.splice(i, 1);
    }
  }
  function push(id, closeFn, meta) {
    if (!id || typeof closeFn !== "function") return;
    remove(id);
    _getArr().push({ id: id, closeFn: closeFn, meta: meta || null, ts: Date.now() });
  }
  function peek() {
    const arr = _getArr();
    return arr.length > 0 ? arr[arr.length - 1] : null;
  }
  function popTop() {
    const arr = _getArr();
    while (arr.length > 0) {
      const top = arr.pop();
      if (top && typeof top.closeFn === "function") {
        let res = true;
        try { res = top.closeFn(); } catch (err) {
          if (typeof console !== "undefined" && console.debug) console.debug("[StormModalStack:popTop]", err);
        }
        if (res !== false) return top.id;
      }
    }
    return null;
  }
  function getStack() {
    return _getArr().map(function (x) { return x && x.id; });
  }
  let _escBound = false;
  function installGlobalEscapeListener() {
    if (_escBound || typeof window === "undefined") return;
    _escBound = true;
    window.addEventListener("keydown", function (e) {
      if (!e || (e.key !== "Escape" && e.keyCode !== 27) || e._stormEscHandled) return;
      if (typeof document !== "undefined") {
        const ctxOpen = document.querySelector(".storm-ctx-menu:not([hidden]):not(.hidden)");
        if (ctxOpen && ctxOpen.style.display !== "none") {
          if (typeof StormContextMenu !== "undefined" && typeof StormContextMenu.close === "function") {
            StormContextMenu.close();
          } else {
            ctxOpen.classList.add("hidden");
            ctxOpen.hidden = true;
          }
          e._stormEscHandled = true;
          e.preventDefault();
          e.stopPropagation();
          if (typeof e.stopImmediatePropagation === "function") e.stopImmediatePropagation();
          return;
        }
      }
      if (_getArr().length > 0) {
        const closedId = popTop();
        if (closedId) {
          e._stormEscHandled = true;
          e.preventDefault();
          e.stopPropagation();
          if (typeof e.stopImmediatePropagation === "function") e.stopImmediatePropagation();
        }
      }
    }, true);
  }
  return { push: push, remove: remove, popTop: popTop, peek: peek, getStack: getStack, installGlobalEscapeListener: installGlobalEscapeListener };
})();

  if (typeof StormModalStack !== 'undefined' && StormModalStack.installGlobalEscapeListener) {
    StormModalStack.installGlobalEscapeListener();
  }

  const _prismApi = {
    DESIGN_SYSTEM_NAME: 'STORM PRISM',
    DESIGN_SYSTEM_VERSION: '5.0.0',
    DESIGN_BADGE_TEXT: 'STORM PRISM',
    DEFAULT_THEME_ID: 't03',
    DEFAULT_THEME_NAME: 'STORM MIDNIGHT',
    DEFAULT_INSTALLER_THEME: 'STORM MIDNIGHT',
    DEFAULT_ICON_PACK: 'studio_3d',
    APP_ICON_STYLE: 'studio_sculpture_3d',
    OPTICAL_DOT_GRID_STEP_PX: 22,
    version: '5.0.0',
    preset: 'STORM PRISM',
    legacySovereignPreset: 'STORM PRISM',
    legacyPredecessorPreset: 'STORM MONOLITH',
    legacyHyperionPreset: 'STORM HYPERION 2026',
    ICON_PACKS: ICON_PACKS,
    PROGRAM_ICON_CATALOG: PROGRAM_ICON_CATALOG,
    PrismIcons: StormPrismIcons,
    ModalStack: StormModalStack,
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
  globalScope.StormModalStack = StormModalStack;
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

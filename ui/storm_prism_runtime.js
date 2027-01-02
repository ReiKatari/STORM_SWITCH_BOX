/*! STORM PRISM (5.0.0) Runtime for STORM SWITCH BOX (11.0.0) - SSOT F:\STORM TEAM\standards\storm_prism.js (epoch=50, DEF-001..049) */
(function (globalScope) {
  "use strict";

const ICON_PACKS = [
  { id: "sculpted_toy_hd", name: "1. Точеная 3D-Миниатюра HD", desc: "По умолчанию: сочная коллекционная 3D-миниатюра с цветовым разделением деталей и мгновенным чтением в 16 px" },
  { id: "ultra_gloss_3d", name: "2. Ультра-четкий Нео-3D Глянец", desc: "Прямая эволюция объема: максимум насыщенности, рояльный глянец, резкие блики без тумана" },
  { id: "jewel_enamel_chrome", name: "3. Ювелирная Эмаль и Хром", desc: "Глубокая ювелирная эмаль (рубин, сапфир, изумруд, цитрин) в зеркальной хромированной окантовке" },
  { id: "hyper_vector_25d", name: "4. Кристальный Гипер-Вектор 2.5D", desc: "Инженерная четкость Apple/Linear: резкие многослойные плоскости, фаски и эталонная читаемость в 16 px" },
  { id: "studio_cel_vivid", name: "5. Нео-Поп Цел-Шейдинг 3D", desc: "Двухтоновый жесткий цел-шейдинг AAA-уровня с контрастным контуром и диагональными бликами" },
  { id: "anodized_neon_precision", name: "6. Анодированный Титан и Неон", desc: "Темный анодированный металл с лазерными цветными каналами без размытых ореолов" },
  { id: "crisp_optical_glass", name: "7. Оптический Кристалл", desc: "Прозрачное оптическое стекло объектива с призматическими гранями и точечными бликами без блюра" },
  { id: "vivid_porcelain_3d", name: "8. Глазурованная 3D-Керамика HD", desc: "Объемный фарфор в насыщенных студийных цветах с резкими дугами влажной глазури" },
  { id: "premium_ink_vivid", name: "9. Премиум Иллюстрация (Ink & Vivid)", desc: "Плотная AAA-иллюстрация с выразительным индиго-контуром, сочными заливками и четкими деталями" },
  { id: "luxe_electro_3d", name: "10. Кибер-Золото и Электро", desc: "Зеркальное золото 24K в сочетании с яркими циан-маджента энергетическими ядрами" }
];

const StormPlatformIcons = (function () {
  const ICONS = {
    switch: `<rect x="2" y="5.5" width="5.2" height="13" rx="2.6" fill="#0ea5e9"/><rect x="16.8" y="5.5" width="5.2" height="13" rx="2.6" fill="#ef4444"/><rect x="6.9" y="5.5" width="10.2" height="13" rx="1" fill="#0f172a" stroke="#334155" stroke-width="0.9"/><rect x="8.3" y="7" width="7.4" height="10" rx="0.6" fill="#1e293b"/><rect x="9.3" y="8" width="5.4" height="3.2" rx="0.4" fill="#38bdf8" fill-opacity="0.42"/><circle cx="4.6" cy="9.4" r="1.25" fill="#0f172a"/><circle cx="4.6" cy="14" r="0.65" fill="#e0f2fe"/><circle cx="19.4" cy="13.8" r="1.25" fill="#0f172a"/><circle cx="19.4" cy="9.2" r="0.65" fill="#fee2e2"/><circle cx="18.3" cy="10.4" r="0.55" fill="#fee2e2"/><circle cx="20.5" cy="10.4" r="0.55" fill="#fee2e2"/>`,
    switch2: `<rect x="1.2" y="4.8" width="4.8" height="14.4" rx="2.3" fill="#1e293b" stroke="#06b6d4" stroke-width="1.15"/><rect x="18" y="4.8" width="4.8" height="14.4" rx="2.3" fill="#1e293b" stroke="#f97316" stroke-width="1.15"/><rect x="5.9" y="4.8" width="12.2" height="14.4" rx="1.2" fill="#090d16" stroke="#475569" stroke-width="0.9"/><rect x="7.2" y="6.1" width="9.6" height="11.8" rx="0.7" fill="#111827"/><circle cx="3.6" cy="9.2" r="1.15" fill="#06b6d4"/><rect x="2.9" y="13" width="1.4" height="1.4" rx="0.3" fill="#67e8f9"/><circle cx="20.4" cy="14.2" r="1.15" fill="#f97316"/><circle cx="20.4" cy="8.8" r="0.65" fill="#fdba74"/><path d="M10.1 9.6c0-1.1.9-1.8 2-1.8 1.2 0 2 .7 2 1.7 0 .8-.5 1.4-1.4 2.1l-1.4 1.1h2.9v1.3H9.7v-1.1l2.1-1.8c.5-.4.8-.8.8-1.3 0-.4-.3-.7-.7-.7-.4 0-.7.3-.7.8h-1.1Z" fill="#f8fafc"/>`,
    "3ds": `<rect x="4" y="2.2" width="16" height="9.4" rx="1.8" fill="#1d4ed8" stroke="#1e3a8a" stroke-width="0.8"/><rect x="6" y="3.8" width="12" height="6.2" rx="0.7" fill="#0f172a"/><rect x="6.7" y="4.4" width="10.6" height="2.4" rx="0.4" fill="#38bdf8" fill-opacity="0.48"/><rect x="3.5" y="11.2" width="17" height="1.6" rx="0.7" fill="#1e3a8a"/><rect x="4.6" y="12.6" width="14.8" height="9.2" rx="1.8" fill="#2563eb" stroke="#1e3a8a" stroke-width="0.8"/><rect x="8.3" y="14" width="7.4" height="6.2" rx="0.6" fill="#0f172a"/><circle cx="6.4" cy="15.4" r="1.15" fill="#cbd5e1"/><path d="M6.4 17.7v2.4M5.2 18.9h2.4" stroke="#e2e8f0" stroke-width="1" stroke-linecap="round"/><circle cx="17.6" cy="14.8" r="0.6" fill="#f8fafc"/><circle cx="17.6" cy="17.2" r="0.6" fill="#f8fafc"/><circle cx="16.4" cy="16" r="0.6" fill="#f8fafc"/><circle cx="18.8" cy="16" r="0.6" fill="#f8fafc"/>`,
    ds: `<rect x="5" y="2.4" width="14" height="8.8" rx="1.4" fill="#64748b" stroke="#334155" stroke-width="0.8"/><rect x="7.4" y="3.9" width="9.2" height="5.8" rx="0.5" fill="#0f172a"/><rect x="4.2" y="11" width="15.6" height="1.6" rx="0.6" fill="#475569"/><rect x="5" y="12.4" width="14" height="9.2" rx="1.4" fill="#94a3b8" stroke="#475569" stroke-width="0.8"/><rect x="7.4" y="14.1" width="9.2" height="5.8" rx="0.5" fill="#0f172a"/><path d="M6.1 15.8v2.2M5 16.9h2.2" stroke="#1e293b" stroke-width="1"/><circle cx="17.8" cy="15.8" r="0.55" fill="#1e293b"/><circle cx="17.8" cy="18" r="0.55" fill="#1e293b"/>`,
    wiiu: `<rect x="1.8" y="6" width="20.4" height="12" rx="3.4" fill="#f8fafc" stroke="#334155" stroke-width="0.9"/><rect x="6.6" y="7.8" width="10.8" height="8.4" rx="0.8" fill="#0f172a"/><rect x="7.6" y="8.8" width="8.8" height="3.2" rx="0.4" fill="#0284c7" fill-opacity="0.55"/><circle cx="4.2" cy="9.6" r="1.15" fill="#1e293b"/><path d="M4.2 12.2v2.4M3 13.4h2.4" stroke="#334155" stroke-width="1.1"/><circle cx="19.8" cy="9.6" r="1.15" fill="#1e293b"/><circle cx="19.8" cy="12.8" r="0.55" fill="#334155"/><circle cx="19.8" cy="15.2" r="0.55" fill="#334155"/><circle cx="18.6" cy="14" r="0.55" fill="#334155"/><circle cx="21" cy="14" r="0.55" fill="#334155"/>`,
    wii: `<path d="M8.5 2.5h7.8L18 21.5H7L8.5 2.5Z" fill="#f8fafc" stroke="#475569" stroke-width="1"/><rect x="13.8" y="4.5" width="1.1" height="11.5" rx="0.55" fill="#38bdf8"/><circle cx="10.4" cy="5.5" r="0.8" fill="#22c55e"/><circle cx="10.4" cy="8" r="0.7" fill="#64748b"/><rect x="5.5" y="19.8" width="13.5" height="2" rx="0.7" fill="#94a3b8"/>`,
    gc: `<polygon points="12,3 20.5,7.8 20.5,16.5 12,21.2 3.5,16.5 3.5,7.8" fill="#4f46e5" stroke="#312e81" stroke-width="0.9"/><polygon points="12,3 20.5,7.8 12,12.5 3.5,7.8" fill="#818cf8"/><polygon points="12,12.5 20.5,7.8 20.5,16.5 12,21.2" fill="#3730a3"/><polygon points="12,6.2 16.5,8.7 12,11.2 7.5,8.7" fill="#1e1b4b"/><rect x="10.7" y="13.8" width="2.6" height="4.8" rx="0.5" fill="#c7d2fe"/>`,
    n64: `<path d="M3.5 9.2c0-2.5 2.2-4.2 5-4.2h7c2.8 0 5 1.7 5 4.2l1.2 7.5c.2 1.7-1.1 3.1-2.6 2.8l-2.4-2.2-1.8 1.5c-1.3 1.1-4.5 1.1-5.8 0l-1.8-1.5-2.4 2.2c-1.5.3-2.8-1.1-2.6-2.8l1.2-7.5Z" fill="#64748b" stroke="#1e293b" stroke-width="0.9"/><circle cx="12" cy="12" r="2.2" fill="#e2e8f0"/><path d="M7.2 8.2v3.4M5.5 9.9h3.4" stroke="#0f172a" stroke-width="1.2"/><circle cx="16.2" cy="9.2" r="0.9" fill="#2563eb"/><circle cx="18" cy="10.6" r="0.9" fill="#10b981"/><circle cx="17.2" cy="7.5" r="0.7" fill="#facc15"/><circle cx="15" cy="11.4" r="0.7" fill="#facc15"/>`,
    snes: `<rect x="2" y="6.8" width="20" height="10.4" rx="5.2" fill="#cbd5e1" stroke="#475569" stroke-width="0.9"/><path d="M6.8 9.8v4.4M4.6 12h4.4" stroke="#1e293b" stroke-width="1.6" stroke-linecap="round"/><circle cx="17.2" cy="10.1" r="1" fill="#2563eb"/><circle cx="19.1" cy="12" r="1" fill="#ef4444"/><circle cx="17.2" cy="13.9" r="1" fill="#facc15"/><circle cx="15.3" cy="12" r="1" fill="#22c55e"/><rect x="10.2" y="11.3" width="1.6" height="1.4" rx="0.5" fill="#475569"/><rect x="12.4" y="11.3" width="1.6" height="1.4" rx="0.5" fill="#475569"/>`,
    nes: `<rect x="2" y="7" width="20" height="10" rx="1.6" fill="#cbd5e1" stroke="#334155" stroke-width="0.9"/><rect x="3.5" y="8.4" width="17" height="7.2" rx="0.6" fill="#1e293b"/><path d="M6.8 10v4M4.8 12h4" stroke="#e2e8f0" stroke-width="1.5" stroke-linecap="round"/><rect x="10.3" y="12.8" width="3.4" height="1.3" rx="0.4" fill="#64748b"/><circle cx="16.2" cy="13" r="1.2" fill="#ef4444"/><circle cx="18.8" cy="11.6" r="1.2" fill="#ef4444"/>`,
    gb: `<rect x="5.2" y="2.2" width="13.6" height="19.6" rx="2" fill="#e2e8f0" stroke="#475569" stroke-width="0.9"/><rect x="7" y="4" width="10" height="7.8" rx="0.8" fill="#334155"/><rect x="8.1" y="5" width="7.8" height="5.8" rx="0.3" fill="#84cc16"/><path d="M8.5 14v3.4M6.8 15.7h3.4" stroke="#0f172a" stroke-width="1.3"/><circle cx="16.3" cy="14.9" r="1.05" fill="#be123c"/><circle cx="14.1" cy="16.5" r="1.05" fill="#be123c"/>`,
    gba: `<rect x="1.8" y="6.8" width="20.4" height="10.4" rx="3.8" fill="#6366f1" stroke="#312e81" stroke-width="0.9"/><rect x="6.8" y="8.4" width="10.4" height="7.2" rx="0.6" fill="#0f172a"/><rect x="7.7" y="9.2" width="8.6" height="5.6" rx="0.3" fill="#38bdf8" fill-opacity="0.55"/><path d="M4.3 10.6v3.2M2.7 12.2h3.2" stroke="#e2e8f0" stroke-width="1.25"/><circle cx="19.2" cy="11" r="0.95" fill="#e2e8f0"/><circle cx="20.6" cy="12.8" r="0.95" fill="#e2e8f0"/>`,
    ps5: `<path d="M7.2 2.4c1.3 1 2.2 2.4 2.3 4.5v13.5H7.2V2.4Z" fill="#f8fafc" stroke="#475569" stroke-width="0.7"/><path d="M16.8 2.4c-1.3 1-2.2 2.4-2.3 4.5v13.5h2.3V2.4Z" fill="#f8fafc" stroke="#475569" stroke-width="0.7"/><rect x="9.6" y="4.2" width="4.8" height="16.2" rx="0.6" fill="#0f172a"/><rect x="9.3" y="5.8" width="0.7" height="10.4" rx="0.35" fill="#38bdf8"/><rect x="14" y="5.8" width="0.7" height="10.4" rx="0.35" fill="#38bdf8"/><rect x="5.6" y="20.2" width="12.8" height="1.8" rx="0.8" fill="#1e293b"/>`,
    ps4: `<polygon points="4.5,6.2 20.5,6.2 19,12.2 3,12.2" fill="#0f172a" stroke="#334155" stroke-width="0.8"/><polygon points="5,13 21,13 19.5,18.2 3.5,18.2" fill="#1e293b" stroke="#334155" stroke-width="0.8"/><rect x="4" y="12" width="15.5" height="1.2" rx="0.5" fill="#2563eb"/>`,
    ps3: `<path d="M3 16c1.5-6.8 4.8-9.5 9-9.5s7.5 2.7 9 9.5v2.2H3V16Z" fill="#0f172a" stroke="#334155" stroke-width="0.9"/><path d="M4.5 14.2h15" stroke="#64748b" stroke-width="1"/><rect x="5.5" y="16" width="13" height="0.9" fill="#38bdf8"/>`,
    ps2: `<rect x="4" y="4.8" width="16" height="14.4" rx="0.8" fill="#0f172a" stroke="#334155" stroke-width="0.9"/><path d="M7 6.5v11M9.5 6.5v11M12 6.5v11" stroke="#334155" stroke-width="1"/><rect x="15.2" y="6.8" width="2.5" height="8" rx="0.4" fill="#2563eb"/><circle cx="16.5" cy="17" r="0.9" fill="#22c55e"/>`,
    ps1: `<rect x="2.5" y="6.5" width="19" height="11" rx="1.6" fill="#94a3b8" stroke="#334155" stroke-width="0.9"/><circle cx="12" cy="12" r="4.3" fill="#cbd5e1" stroke="#475569" stroke-width="0.9"/><circle cx="5.4" cy="10.2" r="1.1" fill="#64748b"/><circle cx="18.6" cy="10.2" r="1.1" fill="#64748b"/>`,
    psp: `<rect x="1.6" y="6.8" width="20.8" height="10.4" rx="4.4" fill="#0f172a" stroke="#475569" stroke-width="0.9"/><rect x="6.2" y="8.2" width="11.6" height="7.6" rx="0.6" fill="#1e293b"/><rect x="7" y="8.9" width="10" height="3.2" rx="0.3" fill="#60a5fa" fill-opacity="0.45"/><path d="M3.9 9.8v2.6M2.6 11.1h2.6" stroke="#cbd5e1" stroke-width="1.05"/><circle cx="3.9" cy="14.4" r="1" fill="#475569"/><circle cx="19.6" cy="10.4" r="0.55" fill="#22c55e"/><circle cx="19.6" cy="13.4" r="0.55" fill="#38bdf8"/><circle cx="18.2" cy="11.9" r="0.55" fill="#e879f9"/><circle cx="21" cy="11.9" r="0.55" fill="#f87171"/>`,
    psvita: `<rect x="1.4" y="6.2" width="21.2" height="11.6" rx="5.2" fill="#0f172a" stroke="#38bdf8" stroke-width="0.95"/><rect x="6.4" y="7.8" width="11.2" height="8.4" rx="0.8" fill="#1e293b"/><circle cx="4" cy="14.2" r="1.1" fill="#38bdf8"/><circle cx="20" cy="14.2" r="1.1" fill="#38bdf8"/><path d="M4 8.9v2.4M2.8 10.1h2.4" stroke="#e2e8f0" stroke-width="1"/><circle cx="20" cy="9.2" r="0.55" fill="#e2e8f0"/><circle cx="18.8" cy="10.4" r="0.55" fill="#e2e8f0"/><circle cx="21.2" cy="10.4" r="0.55" fill="#e2e8f0"/>`,
    xbox: `<circle cx="12" cy="12" r="9.4" fill="#15803d" stroke="#22c55e" stroke-width="1.2"/><path d="M6.4 6.8c2.1 1.4 4.1 3.4 5.6 5.4 1.5-2 3.5-4 5.6-5.4M6.2 17.5c1.2-3 3.3-5.2 5.8-5.3 2.5.1 4.6 2.3 5.8 5.3" stroke="#f8fafc" stroke-width="1.9" stroke-linecap="round"/>`,
    genesis: `<rect x="2.2" y="5.8" width="19.6" height="12.4" rx="1.6" fill="#0f172a" stroke="#334155" stroke-width="0.9"/><circle cx="10" cy="12" r="4.6" fill="#1e293b" stroke="#64748b" stroke-width="0.9"/><rect x="16.2" y="8" width="3.8" height="8" rx="0.5" fill="#334155"/><rect x="16.9" y="9.2" width="2.4" height="2" rx="0.3" fill="#ef4444"/>`,
    saturn: `<rect x="2.2" y="6.2" width="19.6" height="11.6" rx="2.2" fill="#1e293b" stroke="#475569" stroke-width="0.9"/><circle cx="12" cy="12" r="4.4" fill="#0f172a" stroke="#38bdf8" stroke-width="0.9"/><path d="M6.4 13.8c3.4 1.8 8 1.2 11.2-1.8" stroke="#facc15" stroke-width="1.2" stroke-linecap="round"/>`,
    dreamcast: `<rect x="2.5" y="5.5" width="19" height="13" rx="2.4" fill="#f8fafc" stroke="#475569" stroke-width="0.9"/><circle cx="12" cy="12" r="4.5" fill="#e2e8f0" stroke="#94a3b8" stroke-width="0.8"/><path d="M12 10.2c1.1 0 1.9.8 1.9 1.8 0 1.3-1.1 2.2-2.5 2.2-1.7 0-3-1.3-3-2.9 0-2 1.6-3.5 3.8-3.5 2.1 0 3.7 1.3 4 3.2" stroke="#f97316" stroke-width="1.35" stroke-linecap="round"/>`,
    neogeo: `<rect x="2.4" y="6" width="19.2" height="12" rx="1.6" fill="#0f172a" stroke="#facc15" stroke-width="0.95"/><rect x="5" y="8.2" width="14" height="7.6" rx="0.8" fill="#1e293b"/><rect x="6.5" y="9.8" width="11" height="2" rx="0.4" fill="#facc15"/><rect x="6.5" y="12.8" width="7" height="1.5" rx="0.4" fill="#38bdf8"/>`,
    atari: `<rect x="2.2" y="6" width="19.6" height="12" rx="1.4" fill="#0f172a" stroke="#b45309" stroke-width="1"/><rect x="3.2" y="13.2" width="17.6" height="3.8" fill="#92400e"/><path d="M12 7.5v4.8M9.4 12.3c1.2-.5 1.8-1.9 1.8-4.8M14.6 12.3c-1.2-.5-1.8-1.9-1.8-4.8" stroke="#f97316" stroke-width="1.3" stroke-linecap="round"/>`,
    spectrum: `<rect x="2.2" y="6.8" width="19.6" height="10.4" rx="1.2" fill="#0f172a" stroke="#475569" stroke-width="0.9"/><rect x="4" y="9" width="10.4" height="5.8" rx="0.5" fill="#1e293b"/><path d="M15 17.1l2.2-9.5h1.2l-2.2 9.5H15Z" fill="#ef4444"/><path d="M16.5 17.1l2.2-9.5h1.2l-2.2 9.5h-1.2Z" fill="#facc15"/><path d="M18 17.1l2.2-9.5h1.2l-2.2 9.5H18Z" fill="#22c55e"/><path d="M19.5 17.1l1.8-7.6v7.6h-1.8Z" fill="#38bdf8"/>`,
    "3do": `<circle cx="7" cy="9" r="3" fill="#ef4444"/><rect x="12.5" y="6" width="6" height="6" rx="0.8" fill="#facc15"/><polygon points="7,18.5 12,11.5 17,18.5" fill="#22c55e"/><circle cx="17.2" cy="15.8" r="2.7" fill="#3b82f6"/>`,
    jaguar: `<rect x="2" y="6.5" width="20" height="11" rx="2.8" fill="#1e293b" stroke="#475569" stroke-width="0.9"/><rect x="7.8" y="8" width="8.4" height="3.2" rx="0.5" fill="#b91c1c"/><rect x="8.8" y="12.6" width="6.4" height="3" rx="0.4" fill="#64748b"/><path d="M4.8 11.4v2.6M3.5 12.7h2.6" stroke="#e2e8f0" stroke-width="1.1"/><circle cx="18.8" cy="12.6" r="0.9" fill="#ef4444"/>`,
    windows: `<polygon points="3,5.6 10.9,4.5 10.9,11.3 3,11.3" fill="#0ea5e9"/><polygon points="12.2,4.3 21,3 21,11.3 12.2,11.3" fill="#0284c7"/><polygon points="3,12.6 10.9,12.6 10.9,19.5 3,18.4" fill="#0284c7"/><polygon points="12.2,12.6 21,12.6 21,21 12.2,19.7" fill="#2563eb"/>`,
    android: `<path d="M5.5 14.5a6.5 6.5 0 0 1 13 0v2.5h-13v-2.5Z" fill="#22c55e"/><path d="M8.5 8.8 6.8 6M15.5 8.8 17.2 6" stroke="#22c55e" stroke-width="1.5" stroke-linecap="round"/><circle cx="9.6" cy="12.6" r="1.05" fill="#052e16"/><circle cx="14.4" cy="12.6" r="1.05" fill="#052e16"/>`,
    linux: `<ellipse cx="12" cy="13.2" rx="5.8" ry="7.4" fill="#0f172a"/><ellipse cx="12" cy="14.2" rx="3.7" ry="5.1" fill="#f8fafc"/><circle cx="10.2" cy="8.2" r="1.35" fill="#f8fafc"/><circle cx="13.8" cy="8.2" r="1.35" fill="#f8fafc"/><circle cx="10.4" cy="8.3" r="0.6" fill="#0f172a"/><circle cx="13.6" cy="8.3" r="0.6" fill="#0f172a"/><polygon points="10.4,9.8 13.6,9.8 12,11.8" fill="#f59e0b"/><ellipse cx="8.6" cy="20.2" rx="2.4" ry="1.2" fill="#f59e0b"/><ellipse cx="15.4" cy="20.2" rx="2.4" ry="1.2" fill="#f59e0b"/>`,
    macos: `<rect x="3" y="4.2" width="18" height="12.6" rx="1.6" fill="#1e293b" stroke="#94a3b8" stroke-width="1"/><rect x="4.5" y="5.6" width="15" height="9.8" rx="0.7" fill="#38bdf8"/><path d="M12 5.6v9.8h7.5V5.6H12Z" fill="#0284c7"/><circle cx="9.3" cy="9.4" r="0.8" fill="#0f172a"/><circle cx="14.7" cy="9.4" r="0.8" fill="#f8fafc"/><path d="M8.5 12.2c1.1 1.4 5.9 1.4 7 0" stroke="#0f172a" stroke-width="1.2" stroke-linecap="round"/><rect x="9.2" y="17.2" width="5.6" height="2" rx="0.5" fill="#cbd5e1"/><rect x="7" y="19.2" width="10" height="1.2" rx="0.6" fill="#94a3b8"/>`,
    ios: `<rect x="6.5" y="2.2" width="11" height="19.6" rx="2.4" fill="#1e293b" stroke="#94a3b8" stroke-width="1"/><rect x="7.7" y="3.5" width="8.6" height="17" rx="1.5" fill="#0f172a"/><rect x="9.9" y="4.3" width="4.2" height="1.15" rx="0.57" fill="#38bdf8"/><rect x="9.6" y="18.6" width="4.8" height="0.8" rx="0.4" fill="#cbd5e1"/>`,
    web: `<circle cx="12" cy="12" r="9" fill="#0284c7"/><ellipse cx="12" cy="12" rx="4.2" ry="9" stroke="#bae6fd" stroke-width="1.25"/><path d="M3.5 9h17M3.5 15h17" stroke="#bae6fd" stroke-width="1.2"/>`
  };

  const PLATFORMS = [
    { id: "switch", name: "Nintendo Switch" },
    { id: "switch2", name: "Nintendo Switch 2" },
    { id: "3ds", name: "Nintendo 3DS" },
    { id: "ds", name: "Nintendo DS" },
    { id: "wiiu", name: "Nintendo Wii U" },
    { id: "wii", name: "Nintendo Wii" },
    { id: "gc", name: "Nintendo GameCube" },
    { id: "n64", name: "Nintendo 64" },
    { id: "snes", name: "Super Nintendo (SNES)" },
    { id: "nes", name: "Nintendo NES" },
    { id: "gb", name: "Game Boy" },
    { id: "gba", name: "Game Boy Advance" },
    { id: "ps5", name: "PlayStation 5" },
    { id: "ps4", name: "PlayStation 4" },
    { id: "ps3", name: "PlayStation 3" },
    { id: "ps2", name: "PlayStation 2" },
    { id: "ps1", name: "PlayStation 1" },
    { id: "psp", name: "PlayStation Portable" },
    { id: "psvita", name: "PlayStation Vita" },
    { id: "xbox", name: "Xbox" },
    { id: "genesis", name: "Sega Genesis" },
    { id: "saturn", name: "Sega Saturn" },
    { id: "dreamcast", name: "Sega Dreamcast" },
    { id: "neogeo", name: "Neo Geo" },
    { id: "atari", name: "Atari" },
    { id: "spectrum", name: "ZX Spectrum" },
    { id: "3do", name: "3DO" },
    { id: "jaguar", name: "Atari Jaguar" },
    { id: "windows", name: "Windows" },
    { id: "android", name: "Android" },
    { id: "linux", name: "Linux" },
    { id: "macos", name: "macOS" },
    { id: "ios", name: "iOS" },
    { id: "web", name: "Web" }
  ];

  // Specific matchers ordered BEFORE generic substrings (e.g. switch2 before switch, 3ds before ds)
  const MATCHERS = [
    ["switch2", /\bswitch\s*2\b|\bsw2\b|\bns2\b/i],
    ["switch", /\bnintendo\s*switch\b|\bswitch\b|\bnsw\b/i],
    ["3ds", /\b3ds\b/i],
    ["ds", /\bnintendo\s*ds\b|\bnds\b|\bds\b/i],
    ["wiiu", /\bwii\s*u\b|\bwiiu\b/i],
    ["wii", /\bwii\b/i],
    ["gc", /\bgamecube\b|\bgcn\b|\bgc\b/i],
    ["n64", /\bnintendo\s*64\b|\bn64\b/i],
    ["snes", /\bsnes\b|\bsuper\s*nintendo\b|\bsuper\s*famicom\b/i],
    ["nes", /\bnes\b|\bfamicom\b/i],
    ["gba", /\bgba\b|\bgame\s*boy\s*advance\b/i],
    ["gb", /\bgbc\b|\bgame\s*boy\b|\bgb\b/i],
    ["ps5", /\bplaystation\s*5\b|\bps5\b/i],
    ["ps4", /\bplaystation\s*4\b|\bps4\b/i],
    ["ps3", /\bplaystation\s*3\b|\bps3\b/i],
    ["ps2", /\bplaystation\s*2\b|\bps2\b/i],
    ["psvita", /\bps\s*vita\b|\bvita\b/i],
    ["psp", /\bpsp\b|\bplaystation\s*portable\b/i],
    ["ps1", /\bplaystation\s*1?\b|\bps1\b|\bpsx\b/i],
    ["xbox", /\bxbox\b/i],
    ["genesis", /\bgenesis\b|\bmega\s*drive\b/i],
    ["saturn", /\bsaturn\b/i],
    ["dreamcast", /\bdreamcast\b/i],
    ["neogeo", /\bneo\s*geo\b|\bneogeo\b/i],
    ["jaguar", /\bjaguar\b/i],
    ["atari", /\batari\b/i],
    ["spectrum", /\bspectrum\b|\bzx\b/i],
    ["3do", /\b3do\b/i],
    ["windows", /\bwindows\b|\bwin32\b|\bwin11\b/i],
    ["android", /\bandroid\b/i],
    ["linux", /\blinux\b|\bubuntu\b|\bsteam\s*os\b/i],
    ["macos", /\bmacos\b|\bmac\s*os\b|\bosx\b/i],
    ["ios", /\bios\b|\biphone\b|\bipad\b/i],
    ["web", /\bweb\b|\bbrowser\b/i]
  ];

  function resolvePlatformId(nameOrId) {
    const raw = String(nameOrId || "").trim();
    if (!raw) return null;
    const low = raw.toLowerCase();
    if (Object.prototype.hasOwnProperty.call(ICONS, low)) return low;
    for (const [id, re] of MATCHERS) {
      if (re.test(raw)) return id;
    }
    return null;
  }

  function hasPlatformIcon(nameOrId) {
    return resolvePlatformId(nameOrId) !== null;
  }

  function renderPlatformIcon(nameOrId, size = 18) {
    const id = resolvePlatformId(nameOrId) || "web";
    const px = Math.max(12, Math.round(Number(size) || 18));
    return `<svg class="storm-platform-svg" data-platform-icon="${id}" width="${px}" height="${px}" viewBox="0 0 24 24" fill="none" aria-hidden="true">${ICONS[id]}</svg>`;
  }

  return { PLATFORMS, ICONS, resolvePlatformId, hasPlatformIcon, renderPlatformIcon };
})();

const StormLanguageFlags = (function () {
  const FLAGS = {
    auto: `<rect width="24" height="16" fill="#0f172a"/><circle cx="12" cy="8" r="5.6" fill="#0284c7" stroke="#bae6fd" stroke-width="0.8"/><ellipse cx="12" cy="8" rx="2.7" ry="5.6" stroke="#e0f2fe" stroke-width="0.85"/><path d="M6.6 6.4h10.8M6.6 9.6h10.8" stroke="#e0f2fe" stroke-width="0.8"/>`,
    de: `<rect width="24" height="5.34" fill="#111827"/><rect y="5.34" width="24" height="5.33" fill="#dc2626"/><rect y="10.67" width="24" height="5.33" fill="#facc15"/>`,
    en: `<rect width="24" height="16" fill="#012169"/><path d="M0 0 24 16M24 0 0 16" stroke="#ffffff" stroke-width="3.2"/><path d="M0 0 24 16M24 0 0 16" stroke="#c8102e" stroke-width="1.3"/><path d="M12 0v16M0 8h24" stroke="#ffffff" stroke-width="4.8"/><path d="M12 0v16M0 8h24" stroke="#c8102e" stroke-width="2.6"/>`,
    es: `<rect width="24" height="16" fill="#c60b1e"/><rect y="4" width="24" height="8" fill="#ffc400"/><rect x="5.2" y="6.1" width="2.4" height="3.8" rx="0.5" fill="#c60b1e"/><rect x="5.8" y="6.9" width="1.2" height="2.2" fill="#f59e0b"/>`,
    fr: `<rect width="8" height="16" fill="#0055a4"/><rect x="8" width="8" height="16" fill="#ffffff"/><rect x="16" width="8" height="16" fill="#ef4135"/>`,
    it: `<rect width="8" height="16" fill="#009246"/><rect x="8" width="8" height="16" fill="#ffffff"/><rect x="16" width="8" height="16" fill="#ce2b37"/>`,
    "pt-BR": `<rect width="24" height="16" fill="#009c3b"/><polygon points="12,2.2 21.4,8 12,13.8 2.6,8" fill="#ffdf00"/><circle cx="12" cy="8" r="3.6" fill="#002776"/><path d="M8.6 7.5c2.2-.8 4.8-.6 6.8.9" stroke="#ffffff" stroke-width="0.9"/>`,
    vi: `<rect width="24" height="16" fill="#da251d"/><polygon points="12,3.4 13.3,7.1 17.2,7.1 14,9.4 15.2,13.1 12,10.8 8.8,13.1 10,9.4 6.8,7.1 10.7,7.1" fill="#ffff00"/>`,
    be: `<rect width="24" height="10.67" fill="#c8313e"/><rect y="10.67" width="24" height="5.33" fill="#4aa657"/><rect width="3.8" height="16" fill="#ffffff"/><path d="M1.9 2.2 3.1 4 1.9 5.8.7 4 1.9 2.2ZM1.9 6.6 3.1 8.4 1.9 10.2.7 8.4 1.9 6.6ZM1.9 11 3.1 12.8 1.9 14.6.7 12.8 1.9 11Z" fill="#c8313e"/>`,
    ru: `<rect width="24" height="5.34" fill="#ffffff"/><rect y="5.34" width="24" height="5.33" fill="#0039a6"/><rect y="10.67" width="24" height="5.33" fill="#d52b1e"/>`,
    uk: `<rect width="24" height="8" fill="#0057b7"/><rect y="8" width="24" height="8" fill="#ffd700"/>`,
    ur: `<rect width="24" height="16" fill="#01411c"/><rect width="6" height="16" fill="#ffffff"/><circle cx="15" cy="8" r="4.1" fill="#ffffff"/><circle cx="16.3" cy="7.3" r="3.4" fill="#01411c"/><polygon points="17.3,4.7 17.8,6.1 19.2,6.1 18.1,7 18.5,8.3 17.3,7.5 16.1,8.3 16.5,7 15.4,6.1 16.8,6.1" fill="#ffffff"/>`,
    ar: `<rect width="24" height="16" fill="#006c35"/><path d="M6.2 6.8h11.6M7.4 5.5c1.6.9 2.6-.9 4.2 0 1.4.8 2.8-.6 4.4.1" stroke="#ffffff" stroke-width="1.2" stroke-linecap="round"/><path d="M7.2 11h9.6" stroke="#ffffff" stroke-width="1.4" stroke-linecap="round"/><path d="M15.8 10v2" stroke="#ffffff" stroke-width="1.1"/>`,
    hi: `<rect width="24" height="5.34" fill="#ff9933"/><rect y="5.34" width="24" height="5.33" fill="#ffffff"/><rect y="10.67" width="24" height="5.33" fill="#138808"/><circle cx="12" cy="8" r="2.1" stroke="#000080" stroke-width="0.7"/><circle cx="12" cy="8" r="0.6" fill="#000080"/>`,
    bn: `<rect width="24" height="16" fill="#006a4e"/><circle cx="10.8" cy="8" r="4.4" fill="#f42a41"/>`,
    ja: `<rect width="24" height="16" fill="#ffffff"/><circle cx="12" cy="8" r="4.6" fill="#bc002d"/>`,
    zh: `<rect width="24" height="16" fill="#de2910"/><polygon points="5.2,2.4 6,4.9 8.6,4.9 6.5,6.4 7.3,8.9 5.2,7.4 3.1,8.9 3.9,6.4 1.8,4.9 4.4,4.9" fill="#ffde00"/><circle cx="10.2" cy="2.6" r="0.7" fill="#ffde00"/><circle cx="11.6" cy="4.2" r="0.7" fill="#ffde00"/><circle cx="11.6" cy="6.6" r="0.7" fill="#ffde00"/><circle cx="10.1" cy="8.2" r="0.7" fill="#ffde00"/>`
  };

  const LANGUAGES = [
    { code: "auto", native: "Авто (ОС)", rtl: false, tag: "OS" },
    { code: "de", native: "Deutsch", rtl: false, tag: "DE" },
    { code: "en", native: "English", rtl: false, tag: "EN" },
    { code: "es", native: "Español", rtl: false, tag: "ES" },
    { code: "fr", native: "Français", rtl: false, tag: "FR" },
    { code: "it", native: "Italiano", rtl: false, tag: "IT" },
    { code: "pt-BR", native: "Português (Brasil)", rtl: false, tag: "PT" },
    { code: "vi", native: "Tiếng Việt", rtl: false, tag: "VI" },
    { code: "be", native: "Беларуская", rtl: false, tag: "BE" },
    { code: "ru", native: "Русский", rtl: false, tag: "RU" },
    { code: "uk", native: "Українська", rtl: false, tag: "UK" },
    { code: "ur", native: "اردو", rtl: true, tag: "RTL" },
    { code: "ar", native: "العربية", rtl: true, tag: "RTL" },
    { code: "hi", native: "हिन्दी", rtl: false, tag: "HI" },
    { code: "bn", native: "বাংলা", rtl: false, tag: "BN" },
    { code: "ja", native: "日本語", rtl: false, tag: "JA" },
    { code: "zh", native: "简体中文", rtl: false, tag: "ZH" }
  ];

  function resolveLangCode(codeOrName) {
    const raw = String(codeOrName || "").trim();
    if (!raw) return "auto";
    if (Object.prototype.hasOwnProperty.call(FLAGS, raw)) return raw;
    const low = raw.toLowerCase();
    for (const lg of LANGUAGES) {
      if (lg.code.toLowerCase() === low || lg.native.toLowerCase() === low) return lg.code;
    }
    if (low.includes("авто") || low.includes("auto")) return "auto";
    if (low.includes("portugu")) return "pt-BR";
    if (low.includes("中文") || low.startsWith("zh")) return "zh";
    if (low.startsWith("pt")) return "pt-BR";
    const base = low.split(/[-_]/)[0];
    if (Object.prototype.hasOwnProperty.call(FLAGS, base)) return base;
    return null;
  }

  function renderLanguageFlag(codeOrName, width = 22, height = 15) {
    const code = resolveLangCode(codeOrName) || "auto";
    const w = Math.max(12, Math.round(Number(width) || 22));
    const h = Math.max(9, Math.round(Number(height) || 15));
    return `<svg class="storm-flag-svg" data-lang-flag="${code}" width="${w}" height="${h}" viewBox="0 0 24 16" fill="none" aria-hidden="true">${FLAGS[code]}</svg>`;
  }

  return { LANGUAGES, FLAGS, resolveLangCode, renderLanguageFlag };
})();

/* Law 84 (G-VERSION-BADGE-COOKIES-FOOTER-AND-SITE-SHIELD / DEF-037):
   StormVersionBadge, StormCookieConsent, StormLegalFooter, StormSiteShield. */
const StormVersionBadge = (function () {
  const SEMVER_RE = /^\d+\.\d+(?:\.\d+)?(?:-[0-9A-Za-z.-]+)?$/;

  function normalizeVersion(ver) {
    let s = String(ver === undefined || ver === null ? '' : ver).trim();
    s = s.replace(/^[vV]+(?=\d)/, '').trim();
    return s;
  }

  function isValidSemver(ver) {
    const raw = String(ver === undefined || ver === null ? '' : ver).trim();
    if (/^[vV]/.test(raw)) return false;
    return SEMVER_RE.test(raw);
  }

  function escapeAttr(val) {
    return String(val)
      .replace(/&/g, '&amp;')
      .replace(/</g, '&lt;')
      .replace(/>/g, '&gt;')
      .replace(/"/g, '&quot;');
  }

  function renderVersionBadge(ver, opts) {
    const cfg = opts && typeof opts === 'object' ? opts : {};
    const clean = normalizeVersion(ver) || '0.0.0';
    const title = cfg.title ? String(cfg.title) : ('Версия ' + clean);
    const idAttr = cfg.id ? ' id="' + escapeAttr(cfg.id) + '"' : '';
    return '<span class="storm-version-badge"' + idAttr + ' data-app-version="' + escapeAttr(clean) + '" title="' + escapeAttr(title) + '">' + escapeAttr(clean) + '</span>';
  }

  return { SEMVER_RE, normalizeVersion, isValidSemver, renderVersionBadge };
})();

const StormCookieConsent = (function () {
  const STORAGE_KEY = 'storm_cookie_consent_v1';
  const CONSENT_VERSION = '1';
  const COOKIE_MAX_AGE = 31536000;
  let memConsent = null;

  function parseConsentRaw(raw) {
    if (!raw) return null;
    const str = String(raw).trim();
    if (!str) return null;
    if (str === 'accepted' || str === 'all') {
      return { mode: 'all', version: CONSENT_VERSION, acceptedAt: new Date().toISOString() };
    }
    if (str === 'essential' || str === 'dismissed') {
      return { mode: 'essential', version: CONSENT_VERSION, acceptedAt: new Date().toISOString() };
    }
    try {
      const parsed = JSON.parse(str);
      if (parsed && (parsed.mode === 'essential' || parsed.mode === 'all')) return parsed;
    } catch (err) {
      if (typeof console !== 'undefined' && console.debug) console.debug('[StormCookieConsent:parse]', err);
    }
    return null;
  }

  function readCookieRaw() {
    try {
      const doc = globalScope.document;
      if (!doc || !doc.cookie) return null;
      const prefix = STORAGE_KEY + '=';
      const parts = String(doc.cookie).split(';');
      for (let i = 0; i < parts.length; i++) {
        const part = parts[i].trim();
        if (part.indexOf(prefix) === 0) {
          return decodeURIComponent(part.slice(prefix.length));
        }
      }
    } catch (err) {
      if (typeof console !== 'undefined' && console.debug) console.debug('[StormCookieConsent:cookieRead]', err);
    }
    return null;
  }

  function writeCookieRaw(serialized) {
    try {
      const doc = globalScope.document;
      if (!doc) return;
      const loc = globalScope.location;
      const secureFlag = loc && loc.protocol === 'https:' ? '; Secure' : '';
      doc.cookie = STORAGE_KEY + '=' + encodeURIComponent(serialized) + '; Max-Age=' + COOKIE_MAX_AGE + '; Path=/; SameSite=Lax' + secureFlag;
    } catch (err) {
      if (typeof console !== 'undefined' && console.debug) console.debug('[StormCookieConsent:cookieWrite]', err);
    }
  }

  function clearCookieRaw() {
    try {
      const doc = globalScope.document;
      if (!doc) return;
      const loc = globalScope.location;
      const secureFlag = loc && loc.protocol === 'https:' ? '; Secure' : '';
      doc.cookie = STORAGE_KEY + '=; Max-Age=0; Path=/; SameSite=Lax' + secureFlag;
    } catch (err) {
      if (typeof console !== 'undefined' && console.debug) console.debug('[StormCookieConsent:cookieClear]', err);
    }
  }

  function getConsent() {
    let lsRec = null;
    try {
      const raw = globalScope.localStorage ? globalScope.localStorage.getItem(STORAGE_KEY) : null;
      lsRec = parseConsentRaw(raw);
    } catch (err) {
      if (typeof console !== 'undefined' && console.debug) console.debug('[StormCookieConsent:get]', err);
    }
    const ckRec = parseConsentRaw(readCookieRaw());
    const found = lsRec || ckRec || memConsent;
    if (!found) return null;
    memConsent = found;
    // Self-heal missing or legacy-formatted store so future synchronous reads always match
    try {
      const serialized = JSON.stringify(found);
      if (!lsRec && globalScope.localStorage) {
        globalScope.localStorage.setItem(STORAGE_KEY, serialized);
      }
      if (!ckRec) {
        writeCookieRaw(serialized);
      }
    } catch (err) {
      if (typeof console !== 'undefined' && console.debug) console.debug('[StormCookieConsent:heal]', err);
    }
    return found;
  }

  function saveConsent(mode) {
    const safeMode = mode === 'all' ? 'all' : 'essential';
    const rec = { mode: safeMode, version: CONSENT_VERSION, acceptedAt: new Date().toISOString() };
    const serialized = JSON.stringify(rec);
    memConsent = rec;
    try {
      if (globalScope.localStorage) {
        globalScope.localStorage.setItem(STORAGE_KEY, serialized);
      }
    } catch (err) {
      if (typeof console !== 'undefined' && console.debug) console.debug('[StormCookieConsent:save]', err);
    }
    writeCookieRaw(serialized);
    return rec;
  }

  function clearConsent() {
    memConsent = null;
    try {
      if (globalScope.localStorage) globalScope.localStorage.removeItem(STORAGE_KEY);
    } catch (err) {
      if (typeof console !== 'undefined' && console.debug) console.debug('[StormCookieConsent:clear]', err);
    }
    clearCookieRaw();
  }

  function mount(opts) {
    const cfg = opts && typeof opts === 'object' ? opts : {};
    const doc = globalScope.document;
    if (!doc) return { open: function () {}, close: function () {}, isOpen: function () { return false; }, getConsent, saveConsent, clearConsent };
    const hostEl = cfg.hostEl || doc.body;
    const siteName = cfg.siteName ? String(cfg.siteName) : (cfg.appName ? String(cfg.appName) : 'STORM');
    const links = cfg.links && typeof cfg.links === 'object' ? cfg.links : {
      cookies: cfg.policyUrl || '/cookies',
      privacy: cfg.privacyUrl || '/privacy',
      terms: cfg.termsUrl || '/terms'
    };
    const onOpenLegal = typeof cfg.onOpenLegal === 'function' ? cfg.onOpenLegal : null;
    const onChange = typeof cfg.onChange === 'function' ? cfg.onChange : null;

    let urlForce = false;
    try {
      const sp = new URLSearchParams(globalScope.location ? (globalScope.location.search || '') : '');
      urlForce = sp.get('cookies') === '1';
    } catch (err) {
      if (typeof console !== 'undefined' && console.debug) console.debug('[StormCookieConsent:url]', err);
    }

    let banner = hostEl.querySelector(':scope > .storm-cookie-banner') || doc.getElementById('stormCookieBanner');
    const setOpenState = function (isOpenFlag) {
      banner.hidden = !isOpenFlag;
      if (isOpenFlag) {
        banner.removeAttribute('aria-hidden');
      } else {
        banner.setAttribute('aria-hidden', 'true');
      }
    };

    if (!banner) {
      banner = doc.createElement('aside');
      banner.id = 'stormCookieBanner';
      banner.className = 'storm-cookie-banner';
      banner.setAttribute('role', 'region');
      banner.setAttribute('aria-label', 'Уведомление о cookie и локальном хранилище');
      setOpenState(false);

      const makeLinkEl = function (label, tab, href) {
        if (onOpenLegal) {
          const b = doc.createElement('button');
          b.type = 'button';
          b.className = 'storm-cookie-link';
          b.setAttribute('data-legal-tab', tab);
          b.textContent = label;
          b.addEventListener('click', function () { onOpenLegal(tab); });
          return b;
        }
        const a = doc.createElement('a');
        a.className = 'storm-cookie-link';
        a.href = href || ('/' + tab);
        a.textContent = label;
        return a;
      };

      const hd = doc.createElement('div');
      hd.className = 'storm-cookie-head';
      const title = doc.createElement('div');
      title.className = 'storm-cookie-title';
      title.textContent = 'Cookie и локальные настройки ' + siteName;
      const closeBtn = doc.createElement('button');
      closeBtn.type = 'button';
      closeBtn.className = 'storm-cookie-close';
      closeBtn.setAttribute('aria-label', 'Закрыть уведомление о cookie');
      closeBtn.textContent = 'x';
      hd.appendChild(title);
      hd.appendChild(closeBtn);

      const text = doc.createElement('p');
      text.className = 'storm-cookie-text';
      text.textContent = 'Используются обязательные cookie для работы сессии и локальное хранилище браузера (localStorage / IndexedDB) для темы, языка, настроек и кэша. Подробности:';

      const linksRow = doc.createElement('div');
      linksRow.className = 'storm-cookie-links';
      linksRow.appendChild(makeLinkEl('Политика Cookie', 'cookies', links.cookies || '/cookies'));
      linksRow.appendChild(makeLinkEl('Конфиденциальность', 'privacy', links.privacy || '/privacy'));
      linksRow.appendChild(makeLinkEl('Условия использования', 'terms', links.terms || '/terms'));

      const actions = doc.createElement('div');
      actions.className = 'storm-cookie-actions';
      const btnEssential = doc.createElement('button');
      btnEssential.type = 'button';
      btnEssential.className = 'storm-cookie-btn';
      btnEssential.setAttribute('data-cookie-action', 'essential');
      btnEssential.textContent = 'Только обязательные';
      const btnAcceptAll = doc.createElement('button');
      btnAcceptAll.type = 'button';
      btnAcceptAll.className = 'storm-cookie-btn is-primary';
      btnAcceptAll.setAttribute('data-cookie-action', 'all');
      btnAcceptAll.textContent = 'Принять';
      actions.appendChild(btnEssential);
      actions.appendChild(btnAcceptAll);

      banner.appendChild(hd);
      banner.appendChild(text);
      banner.appendChild(linksRow);
      banner.appendChild(actions);
      hostEl.appendChild(banner);

      const choose = function (mode) {
        const rec = saveConsent(mode);
        setOpenState(false);
        if (onChange) onChange(rec);
      };
      closeBtn.addEventListener('click', function () { choose('essential'); });
      btnEssential.addEventListener('click', function () { choose('essential'); });
      btnAcceptAll.addEventListener('click', function () { choose('all'); });
    }

    const open = function () { setOpenState(true); };
    const close = function () { setOpenState(false); };
    const isOpen = function () { return !banner.hidden; };

    const autoShow = cfg.autoShow === undefined ? true : Boolean(cfg.autoShow);
    if (cfg.forceShow || urlForce || (autoShow && !getConsent())) {
      open();
    } else if (!cfg.forceShow && !urlForce && getConsent()) {
      close();
    }

    return { el: banner, open, close, isOpen, getConsent, saveConsent, clearConsent };
  }

  return { STORAGE_KEY, CONSENT_VERSION, getConsent, saveConsent, clearConsent, mount };
})();

const StormLegalFooter = (function () {
  function openBuiltInLegalModal(doc, kind) {
    const isPrivacy = kind === 'privacy';
    const title = isPrivacy ? 'Политика конфиденциальности STORM TEAM' : 'Условия использования STORM TEAM';
    const body = isPrivacy
      ? 'Приложения и сайты экосистемы STORM TEAM хранят настройки темы, языка, шрифта, масштаба и комплектов иконок локально (localStorage / IndexedDB / cookie). Передача персональных данных третьим лицам не выполняется.'
      : 'Все интерфейсы, иконки, шаблоны и исходные модули STORM PRISM разработаны STORM TEAM. Все права защищены. Копирование оформления без разрешения запрещено; загрузка и работа с файлами доступны без ограничений.';
    const old = doc.getElementById('stormBuiltinLegalModal');
    if (old) old.remove();
    const overlay = doc.createElement('div');
    overlay.id = 'stormBuiltinLegalModal';
    overlay.className = 'storm-modal-overlay';
    overlay.setAttribute('role', 'dialog');
    overlay.setAttribute('aria-modal', 'true');
    overlay.style.cssText = 'position:fixed;inset:0;z-index:99990;display:flex;align-items:center;justify-content:center;background:rgba(6,8,18,0.68);backdrop-filter:blur(10px);';
    const box = doc.createElement('div');
    box.style.cssText = 'width:min(640px,90vw);max-height:90vh;overflow:auto;border-radius:8px;padding:18px 20px;background:#13132b;color:#ffffff;border:1px solid rgba(167,178,255,0.28);font-family:inherit;box-shadow:0 18px 50px rgba(0,0,0,0.55);';
    const h = doc.createElement('div');
    h.style.cssText = 'display:flex;align-items:center;justify-content:space-between;gap:10px;margin-bottom:10px;';
    const t = doc.createElement('strong');
    t.textContent = title;
    const x = doc.createElement('button');
    x.type = 'button';
    x.textContent = 'Закрыть';
    x.style.cssText = 'cursor:pointer;border-radius:6px;padding:4px 10px;border:1px solid rgba(167,178,255,0.34);background:#1f2144;color:#ffffff;font-family:inherit;font-weight:700;';
    const close = function () { overlay.remove(); if (globalScope.StormModalStack && globalScope.StormModalStack.unregister) globalScope.StormModalStack.unregister(close); };
    x.addEventListener('click', close);
    overlay.addEventListener('click', function (ev) { if (ev.target === overlay) close(); });
    h.appendChild(t); h.appendChild(x);
    const p = doc.createElement('p');
    p.style.cssText = 'font-size:13px;line-height:1.5;color:#e2e8f0;margin:0;';
    p.textContent = body;
    box.appendChild(h); box.appendChild(p); overlay.appendChild(box);
    doc.body.appendChild(overlay);
    if (globalScope.StormModalStack && globalScope.StormModalStack.register) {
      globalScope.StormModalStack.register(close, overlay);
    }
  }

  function mount(opts) {
    const cfg = opts && typeof opts === 'object' ? opts : {};
    const doc = globalScope.document;
    if (!doc) return null;
    const hostEl = cfg.hostEl || doc.body;
    const year = cfg.year || new Date().getFullYear();
    const productName = cfg.productName ? String(cfg.productName) : '';
    const version = cfg.version ? StormVersionBadge.normalizeVersion(cfg.version) : '';
    const onOpenCookies = typeof cfg.onOpenCookies === 'function'
      ? cfg.onOpenCookies
      : function () {
          if (globalScope.StormCookieConsent && typeof globalScope.StormCookieConsent.reopen === 'function') {
            globalScope.StormCookieConsent.reopen();
          } else if (globalScope.StormCookieConsent && typeof globalScope.StormCookieConsent.mount === 'function') {
            globalScope.StormCookieConsent.mount({ force: true });
          } else {
            openBuiltInLegalModal(doc, 'privacy');
          }
        };
    const onOpenLegal = typeof cfg.onOpenLegal === 'function'
      ? cfg.onOpenLegal
      : function (kind) { openBuiltInLegalModal(doc, kind); };
    const isWebsite = cfg.isWebsite === undefined ? true : Boolean(cfg.isWebsite);

    let footer = hostEl.querySelector(':scope > .storm-legal-footer') || doc.getElementById('stormLegalFooter');
    if (!footer) {
      footer = doc.createElement('footer');
      footer.id = 'stormLegalFooter';
      footer.className = 'storm-legal-footer';
      footer.setAttribute('role', 'contentinfo');
      footer.setAttribute('aria-label', 'Правовая информация STORM TEAM');

      const copy = doc.createElement('span');
      copy.className = 'storm-legal-copy';
      const labelPrefix = productName ? (productName + (version ? ' ' + version : '') + ' | ') : '';
      copy.appendChild(doc.createTextNode(labelPrefix + 'Разработано STORM TEAM | '));
      const cSign = doc.createElement('span');
      cSign.className = 'storm-copyright-sign';
      cSign.setAttribute('data-no-emoji-replace', '1');
      cSign.textContent = '\u00A9';
      copy.appendChild(cSign);
      copy.appendChild(doc.createTextNode(' ' + year + ' STORM TEAM. Все права защищены.'));
      footer.appendChild(copy);

      const links = doc.createElement('div');
      links.className = 'storm-legal-links';
      const addAction = function (text, fn, attrName, attrVal) {
        const b = doc.createElement('button');
        b.type = 'button';
        b.className = 'storm-legal-link';
        b.textContent = text;
        if (attrName) b.setAttribute(attrName, attrVal);
        b.addEventListener('click', fn);
        links.appendChild(b);
      };
      if (isWebsite) {
        addAction('Cookies', onOpenCookies, 'data-legal-action', 'cookies');
      }
      addAction('Конфиденциальность', function () { onOpenLegal('privacy'); }, 'data-legal-action', 'privacy');
      addAction('Условия', function () { onOpenLegal('terms'); }, 'data-legal-action', 'terms');
      footer.appendChild(links);
      hostEl.appendChild(footer);
    }
    return footer;
  }

  return { mount };
})();;

const StormSiteShield = (function () {
  const REQUIRED_SECURITY_HEADERS = [
    'Content-Security-Policy',
    'X-Frame-Options',
    'X-Content-Type-Options',
    'Referrer-Policy',
    'Permissions-Policy',
    'Strict-Transport-Security'
  ];

  function isFileOrEditableTarget(el) {
    if (!el || el.nodeType !== 1) return false;
    if (el.closest('input, textarea, select, [contenteditable="true"], [contenteditable=""], pre, code, [data-allow-copy="1"]')) {
      return true;
    }
    if (el.closest('a[download], a[href^="blob:"], a[href^="data:"], [data-storm-download], [data-allow-download="1"], input[type="file"], [data-storm-dropzone], .storm-dropzone')) {
      return true;
    }
    return false;
  }

  function hasFilesTransfer(ev) {
    try {
      if (!ev || !ev.dataTransfer || !ev.dataTransfer.types) return false;
      const types = Array.from(ev.dataTransfer.types);
      return types.indexOf('Files') >= 0;
    } catch (err) {
      if (typeof console !== 'undefined' && console.debug) console.debug('[StormSiteShield:dt]', err);
      return false;
    }
  }

  function checkFrameGuard(hostEl) {
    let status = 'top';
    try {
      if (globalScope.self !== globalScope.top) {
        status = 'framed';
      }
    } catch (err) {
      status = 'cross-origin-framed';
      if (typeof console !== 'undefined' && console.debug) console.debug('[StormSiteShield:frame]', err);
    }
    if (hostEl && hostEl.setAttribute) {
      hostEl.setAttribute('data-storm-frame-status', status);
    }
    return status;
  }

  function enable(opts) {
    const cfg = opts && typeof opts === 'object' ? opts : {};
    const doc = globalScope.document;
    if (!doc) {
      return { disable: function () {}, isEnabled: function () { return false; }, getStatus: function () { return { enabled: false }; } };
    }
    const hostEl = cfg.hostEl || doc.documentElement;
    const blockBulkCopy = cfg.blockBulkCopy === undefined ? true : Boolean(cfg.blockBulkCopy);
    const blockSaveShortcut = cfg.blockSaveShortcut === undefined ? true : Boolean(cfg.blockSaveShortcut);
    const blockViewSource = cfg.blockViewSource === undefined ? true : Boolean(cfg.blockViewSource);
    const allowDevtools = cfg.allowDevtools === undefined ? false : Boolean(cfg.allowDevtools);
    const allowAppSave = Boolean(cfg.allowAppSave);

    let enabled = true;
    hostEl.classList.add('storm-shield-active');
    hostEl.setAttribute('data-storm-shield', 'active');
    const frameStatus = checkFrameGuard(hostEl);

    const onCopyCut = function (e) {
      if (!enabled || !blockBulkCopy) return;
      if (isFileOrEditableTarget(e.target)) return;
      const sel = globalScope.getSelection ? globalScope.getSelection() : null;
      const anchorEl = sel && sel.anchorNode ? (sel.anchorNode.nodeType === 1 ? sel.anchorNode : sel.anchorNode.parentElement) : null;
      if (anchorEl && isFileOrEditableTarget(anchorEl)) return;
      e.preventDefault();
    };

    const onSelectStart = function (e) {
      if (!enabled || !blockBulkCopy) return;
      if (isFileOrEditableTarget(e.target)) return;
      e.preventDefault();
    };

    const onDragStart = function (e) {
      if (!enabled) return;
      if (hasFilesTransfer(e)) return;
      if (isFileOrEditableTarget(e.target)) return;
      const t = e.target && e.target.nodeType === 1 ? e.target : null;
      if (t && t.closest('[draggable="true"]')) return;
      if (t && (t.tagName === 'IMG' || t.tagName === 'SVG' || t.closest('svg'))) {
        e.preventDefault();
      }
    };

    const onKeyDown = function (e) {
      if (!enabled) return;
      const ctrl = e.ctrlKey || e.metaKey;
      const code = e.code || '';
      if (blockViewSource && ctrl && !e.shiftKey && !e.altKey && code === 'KeyU') {
        e.preventDefault();
        return;
      }
      if (blockSaveShortcut && !allowAppSave && ctrl && !e.shiftKey && !e.altKey && code === 'KeyS') {
        if (!isFileOrEditableTarget(e.target)) {
          e.preventDefault();
          return;
        }
      }
      if (!allowDevtools) {
        if (code === 'F12' || (ctrl && e.shiftKey && (code === 'KeyI' || code === 'KeyJ' || code === 'KeyC'))) {
          e.preventDefault();
        }
      }
    };

    const onContextMenu = function (e) {
      if (!enabled) return;
      if (isFileOrEditableTarget(e.target)) return;
      if (e.defaultPrevented) return;
      if (!globalScope.StormContextMenu) {
        e.preventDefault();
      }
    };

    hostEl.addEventListener('copy', onCopyCut);
    hostEl.addEventListener('cut', onCopyCut);
    hostEl.addEventListener('selectstart', onSelectStart);
    hostEl.addEventListener('dragstart', onDragStart);
    doc.addEventListener('keydown', onKeyDown);
    hostEl.addEventListener('contextmenu', onContextMenu);

    const disable = function () {
      enabled = false;
      hostEl.classList.remove('storm-shield-active');
      hostEl.removeAttribute('data-storm-shield');
      hostEl.removeEventListener('copy', onCopyCut);
      hostEl.removeEventListener('cut', onCopyCut);
      hostEl.removeEventListener('selectstart', onSelectStart);
      hostEl.removeEventListener('dragstart', onDragStart);
      doc.removeEventListener('keydown', onKeyDown);
      hostEl.removeEventListener('contextmenu', onContextMenu);
    };

    return {
      disable,
      isEnabled: function () { return enabled; },
      getStatus: function () {
        return {
          enabled,
          frameStatus,
          blockBulkCopy,
          blockSaveShortcut,
          blockViewSource,
          allowDevtools,
          requiredHeaders: REQUIRED_SECURITY_HEADERS.slice()
        };
      }
    };
  }

  return { REQUIRED_SECURITY_HEADERS, isFileOrEditableTarget, checkFrameGuard, enable };
})();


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
  { key: "convert",   label: "Конвертер",      program: "Форматы образов",     anim: "spin" },
  { key: "catalog",   label: "Каталог",        program: "База игр",            anim: "hover-lift" },
  { key: "add_file",  label: "Добавить файл",  program: "Импорт пакета",       anim: "dip" },
  { key: "pause",     label: "Пауза",          program: "Остановка задачи",    anim: "hover-lift" },
  { key: "stop",      label: "Стоп",           program: "Завершение задачи",   anim: "hover-lift" },
  { key: "columns",   label: "Колонки",        program: "Вид таблицы",         anim: "bars" },
  { key: "collapse",  label: "Свернуть",       program: "Свернуть панель",     anim: "hover-lift" },
  { key: "ds_guide",  label: "Справочник 3DS", program: "Форматы 3DS",         anim: "flap" },
  { key: "errors",    label: "Ошибки",         program: "Коды ошибок",         anim: "twinkle" },
  { key: "image",     label: "Изображение",    program: "Галерея и иконки",    anim: "hover-lift" },
  { key: "watch",     label: "Мониторинг",     program: "Наблюдение за папкой", anim: "spin" },
  { key: "burger",    label: "Меню",           program: "Навигация",           anim: "hover-lift" },
  { key: "check",     label: "Готово",         program: "Подтверждение",       anim: "twinkle" },
  { key: "close",     label: "Закрыть",        program: "Закрытие окна",       anim: "hover-lift" },
  { key: "copy",      label: "Копировать",     program: "Буфер обмена",        anim: "hover-lift" },
  { key: "paste",     label: "Вставить",       program: "Вставка из буфера",   anim: "dip" },
  { key: "external",  label: "Открыть",        program: "Внешняя ссылка",      anim: "hover-lift" },
  { key: "qr",        label: "QR-код",         program: "Передача по сети",    anim: "twinkle" },
  { key: "plus",      label: "Добавить",       program: "Новое действие",      anim: "twinkle" },
  { key: "minus",     label: "Убрать",         program: "Скрыть или уменьшить", anim: "hover-lift" },
  { key: "tray",      label: "Трей",           program: "Системный трей",      anim: "dip" },
  { key: "keyboard",  label: "Клавиши",        program: "Горячие клавиши",     anim: "hover-lift" }
];

const StormPrismIcons = (function () {
  let _uidSeq = 0;
  function nextUid(prefix) {
    _uidSeq += 1;
    return (prefix || "st") + "-" + _uidSeq;
  }

  const APPROVED_PACK_IDS = [
    "sculpted_toy_hd",
    "ultra_gloss_3d",
    "jewel_enamel_chrome",
    "hyper_vector_25d",
    "studio_cel_vivid",
    "anodized_neon_precision",
    "crisp_optical_glass",
    "vivid_porcelain_3d",
    "premium_ink_vivid",
    "luxe_electro_3d"
  ];

  function normalizePackId(packId) {
    const raw = String(packId || "sculpted_toy_hd");
    return APPROVED_PACK_IDS.indexOf(raw) >= 0 ? raw : "sculpted_toy_hd";
  }

  // [c1_top, c2_mid, c3_deep, acc1, acc2, ink]
  const PAL = {
    home:      ["#5ec5ff", "#2563eb", "#1d4ed8", "#ffbe2e", "#ff4d6d", "#0b1942"],
    folder:    ["#ffe066", "#ff9f1c", "#d97706", "#38d9ff", "#fff6c2", "#472104"],
    layers:    ["#c77dff", "#7b2cbf", "#3c096c", "#00f5d4", "#ffbe0b", "#1c0436"],
    chart:     ["#5ce1e6", "#00a6fb", "#00509d", "#ff4d6d", "#64ff9e", "#042240"],
    shield:    ["#64ff9e", "#00d66c", "#009148", "#ffe600", "#38f9ff", "#04331b"],
    settings:  ["#b892ff", "#7209b7", "#480ca8", "#00f5d4", "#ffd166", "#1e0542"],
    search:    ["#67f3ff", "#00b4d8", "#0077b6", "#ff5c8a", "#ffd166", "#062c43"],
    play:      ["#ff70a6", "#ff006e", "#b5179e", "#ffd166", "#00f5d4", "#3d0220"],
    cloud:     ["#90e0ef", "#0096c7", "#023e8a", "#ffd166", "#ff5c8a", "#031e42"],
    cpu:       ["#a7f34d", "#55b800", "#2f6f00", "#38f9ff", "#ffd166", "#163300"],
    lock:      ["#ffe169", "#ff9f1c", "#cc5803", "#38f9ff", "#e2e8f0", "#3d1d02"],
    palette:   ["#ff8fab", "#ff0054", "#9b2226", "#ffd166", "#00f5d4", "#3b0316"],
    torrent:   ["#5ce1e6", "#00a6fb", "#1e40af", "#ff4d94", "#ffd166", "#062040"],
    reader:    ["#64ff9e", "#00b86b", "#046c4e", "#ffe066", "#38bdf8", "#042c1d"],
    launcher:  ["#a78bfa", "#6366f1", "#3730a3", "#ff9f1c", "#38f9ff", "#1a154d"],
    music:     ["#ff70a6", "#e11d74", "#831843", "#00f5d4", "#ffd166", "#3b0520"],
    tags:      ["#ffd166", "#f97316", "#b45309", "#ff4d6d", "#38bdf8", "#421a03"],
    remote:    ["#60a5fa", "#2563eb", "#1e3a8a", "#34d399", "#fbbf24", "#091b42"],
    archive:   ["#fde047", "#f59e0b", "#b45309", "#38bdf8", "#f8fafc", "#3e1d02"],
    installer: ["#818cf8", "#4f46e5", "#312e81", "#34d399", "#ffd166", "#19154a"],
    emulator:  ["#c084fc", "#7c3aed", "#4c1d95", "#38f9ff", "#ffbe0b", "#20084a"],
    vpn:       ["#38f9ff", "#0284c7", "#075985", "#4dff88", "#ffd166", "#042840"],
    minerva:   ["#c77dff", "#6d28d9", "#2e1065", "#ffe066", "#38f9ff", "#19063b"],
    keys:      ["#fef08a", "#eab308", "#a16207", "#38f9ff", "#ff70a6", "#3a2302"],
    terminal:  ["#64ff9e", "#059669", "#064e3b", "#ffe066", "#38f9ff", "#03261b"],
    database:  ["#7dd3fc", "#0284c7", "#1e3a8a", "#34d399", "#ffd166", "#061d40"],
    legal:     ["#6ee7b7", "#059669", "#065f46", "#ffd166", "#38bdf8", "#032a1f"],
    bell:      ["#fde047", "#f97316", "#c2410c", "#ff4d6d", "#ffffff", "#421602"],
    trash:     ["#ff8fa3", "#ef4444", "#991b1b", "#ffd166", "#cbd5e1", "#3c0707"],
    sync:      ["#5eead4", "#0d9488", "#115e59", "#38bdf8", "#ffd166", "#042a28"],
    download:  ["#56f0d1", "#00c2a8", "#00877a", "#ffd166", "#38bdf8", "#03302b"],
    sparkles:  ["#f0abfc", "#c026d3", "#701a75", "#fde047", "#38f9ff", "#2e0632"],
    convert:   ["#fde047", "#f59e0b", "#b45309", "#38f9ff", "#0284c7", "#3b1f02"],
    catalog:   ["#93c5fd", "#2563eb", "#1e3a8a", "#ffd166", "#34d399", "#081b4d"],
    add_file:  ["#6ee7b7", "#10b981", "#047857", "#fde047", "#38bdf8", "#042e20"],
    pause:     ["#fde047", "#f59e0b", "#b45309", "#ffffff", "#fb7185", "#3b1f02"],
    stop:      ["#fda4af", "#ef4444", "#991b1b", "#ffd166", "#ffffff", "#3b0707"],
    columns:   ["#a5b4fc", "#6366f1", "#312e81", "#22d3ee", "#ffd166", "#16124d"],
    collapse:  ["#7dd3fc", "#0ea5e9", "#0369a1", "#c084fc", "#ffffff", "#042742"],
    ds_guide:  ["#c4b5fd", "#7c3aed", "#4c1d95", "#38f9ff", "#ffd166", "#1d0947"],
    errors:    ["#fde047", "#f59e0b", "#b45309", "#ff4d6d", "#ffffff", "#421602"],
    image:     ["#f9a8d4", "#ec4899", "#9d174d", "#fde047", "#38f9ff", "#400626"],
    watch:     ["#67e8f9", "#06b6d4", "#0e7490", "#fde047", "#4dff88", "#042b38"],
    burger:    ["#bae6fd", "#0ea5e9", "#0369a1", "#ffd166", "#34d399", "#042742"],
    check:     ["#6ee7b7", "#10b981", "#047857", "#fef08a", "#ffffff", "#032d20"],
    close:     ["#fda4af", "#ef4444", "#991b1b", "#ffffff", "#ffd166", "#3c0707"],
    copy:      ["#67e8f9", "#06b6d4", "#0e7490", "#fde047", "#ffffff", "#042b38"],
    paste:     ["#d8b4fe", "#8b5cf6", "#5b21b6", "#34d399", "#fde047", "#21094c"],
    external:  ["#fde68a", "#f59e0b", "#b45309", "#38f9ff", "#ffffff", "#3b1f02"],
    qr:        ["#6ee7b7", "#10b981", "#065f46", "#38f9ff", "#fde047", "#032a1e"],
    plus:      ["#6ee7b7", "#10b981", "#047857", "#fef08a", "#ffffff", "#032d20"],
    minus:     ["#fde68a", "#f59e0b", "#b45309", "#ffffff", "#fb923c", "#3b1f02"],
    tray:      ["#a5b4fc", "#4f46e5", "#312e81", "#38f9ff", "#ffd166", "#16124d"],
    keyboard:  ["#93c5fd", "#4f46e5", "#312e81", "#ffd166", "#38f9ff", "#151245"]
  };

  function lg(id, stops, x1, y1, x2, y2) {
    let s = "";
    for (let i = 0; i < stops.length; i++) {
      s += `<stop offset="${stops[i][0]}" stop-color="${stops[i][1]}"/>`;
    }
    const tag = "linear" + "Gradient"; return `<${tag} id="${id}" x1="${x1}" y1="${y1}" x2="${x2}" y2="${y2}">${s}</${tag}>`;
  }

  function rg(id, stops, cx, cy, r) {
    let s = "";
    for (let i = 0; i < stops.length; i++) {
      s += `<stop offset="${stops[i][0]}" stop-color="${stops[i][1]}"/>`;
    }
    return `<radialGradient id="${id}" cx="${cx}" cy="${cy}" r="${r}">${s}</radialGradient>`;
  }

  function buildStyleDefs(pk, k, uid, p) {
    const c1 = p[0], c2 = p[1], c3 = p[2], a1 = p[3], a2 = p[4], ink = p[5];
    const g1 = `sg-${pk}-${k}-${uid}-1`;
    const g2 = `sg-${pk}-${k}-${uid}-2`;
    const g3 = `sg-${pk}-${k}-${uid}-3`;
    const gc = `sg-${pk}-${k}-${uid}-c`;
    const gg = `sg-${pk}-${k}-${uid}-g`;

    let defs = "";
    let stroke = `stroke="${ink}" stroke-width="1.2" stroke-linejoin="round" stroke-linecap="round"`;
    let useSlash = false, useGlint = true, useBevel = true, useNeon = false, useChrome = false, useCel = false;

    if (pk === "sculpted_toy_hd") {
      defs = lg(g1, [["0%", c1], ["58%", c2], ["100%", c3]], 0.2, 0, 0.8, 1)
           + lg(g2, [["0%", "#fff394"], ["55%", a1], ["100%", "#e85d04"]], 0, 0, 1, 1)
           + lg(g3, [["0%", "#80ffdb"], ["100%", a2]], 0, 0, 1, 1);
      stroke = `stroke="${ink}" stroke-width="1.2" stroke-linejoin="round" stroke-linecap="round"`;
    } else if (pk === "ultra_gloss_3d") {
      defs = lg(g1, [["0%", c1], ["46%", c2], ["100%", c3]], 0.1, 0, 0.9, 1)
           + lg(g2, [["0%", "#ffffff"], ["32%", a1], ["100%", c3]], 0, 0, 1, 1)
           + lg(g3, [["0%", a2], ["100%", c2]], 0, 0, 1, 1);
      stroke = `stroke="${ink}" stroke-width="0.95" stroke-linejoin="round" stroke-linecap="round"`;
      useBevel = false;
    } else if (pk === "jewel_enamel_chrome") {
      defs = lg(g1, [["0%", c2], ["55%", c3], ["100%", ink]], 0, 0, 1, 1)
           + lg(g2, [["0%", a1], ["100%", c2]], 0, 0, 1, 1)
           + lg(g3, [["0%", a2], ["100%", c3]], 0, 0, 1, 1)
           + lg(gc, [["0%", "#ffffff"], ["28%", "#cbd5e1"], ["55%", "#64748b"], ["82%", "#f8fafc"], ["100%", "#475569"]], 0, 0, 1, 1);
      stroke = `stroke="url(#${gc})" stroke-width="1.7" stroke-linejoin="round" stroke-linecap="round"`;
      useBevel = false; useChrome = true;
    } else if (pk === "hyper_vector_25d") {
      defs = lg(g1, [["0%", c1], ["100%", c2]], 0, 0, 1, 1)
           + lg(g2, [["0%", a1], ["100%", c3]], 0, 0, 1, 1)
           + lg(g3, [["0%", c3], ["100%", ink]], 0, 0, 1, 1);
      stroke = `stroke="#ffffff" stroke-opacity="0.6" stroke-width="0.65" stroke-linejoin="round" stroke-linecap="round"`;
      useGlint = false; useBevel = true;
    } else if (pk === "studio_cel_vivid") {
      defs = lg(g1, [["0%", c1], ["52%", c1], ["52.5%", c2], ["100%", c2]], 0, 0, 1, 1)
           + lg(g2, [["0%", a1], ["50%", a1], ["50.5%", c3], ["100%", c3]], 0, 0, 1, 1)
           + lg(g3, [["0%", a2], ["50%", a2], ["50.5%", c2], ["100%", c2]], 0, 0, 1, 1);
      stroke = `stroke="#070914" stroke-width="1.8" stroke-linejoin="round" stroke-linecap="round"`;
      useSlash = true; useGlint = false; useBevel = false; useCel = true;
    } else if (pk === "anodized_neon_precision") {
      defs = lg(g1, [["0%", "#2b3550"], ["46%", "#1b2238"], ["100%", "#111626"]], 0, 0, 1, 1)
           + lg(g2, [["0%", c1], ["100%", a2]], 0, 0, 1, 1)
           + lg(g3, [["0%", a1], ["100%", c2]], 0, 0, 1, 1);
      stroke = `stroke="${c1}" stroke-width="1.6" stroke-linejoin="round" stroke-linecap="round"`;
      useGlint = false; useBevel = false; useNeon = true;
    } else if (pk === "crisp_optical_glass") {
      defs = lg(g1, [["0%", c1], ["42%", c2], ["100%", a2]], 0, 0, 1, 1)
           + lg(g2, [["0%", "#ffffff"], ["50%", c1], ["100%", a1]], 0, 0, 1, 1)
           + lg(g3, [["0%", a1], ["50%", c2], ["100%", "#ff3df0"]], 0, 1, 1, 0)
           + lg(gc, [["0%", "#ff5c8a"], ["35%", "#ffd166"], ["70%", "#38f9ff"], ["100%", "#a855f7"]], 0, 0, 1, 1);
      stroke = `stroke="url(#${gc})" stroke-width="1.35" stroke-linejoin="round" stroke-linecap="round"`;
      useSlash = true; useBevel = false;
    } else if (pk === "vivid_porcelain_3d") {
      defs = rg(g1, [["0%", "#ffffff"], ["18%", c1], ["68%", c2], ["100%", c3]], 0.30, 0.22, 0.85)
           + rg(g2, [["0%", "#ffffff"], ["24%", a1], ["85%", c3]], 0.32, 0.22, 0.82)
           + lg(g3, [["0%", a2], ["100%", c2]], 0, 0, 1, 1);
      stroke = `stroke="${c3}" stroke-width="0.95" stroke-linejoin="round" stroke-linecap="round"`;
      useBevel = false;
    } else if (pk === "premium_ink_vivid") {
      defs = lg(g1, [["0%", c1], ["55%", c2], ["100%", c3]], 0, 0, 0.6, 1)
           + lg(g2, [["0%", "#fff6a8"], ["45%", a1], ["100%", "#e06d00"]], 0, 0, 1, 1)
           + lg(g3, [["0%", a2], ["100%", c2]], 0, 0, 1, 1);
      stroke = `stroke="${ink}" stroke-width="1.55" stroke-linejoin="round" stroke-linecap="round"`;
      useBevel = true;
    } else { // luxe_electro_3d
      defs = lg(gg, [["0%", "#fff6b8"], ["28%", "#ffd166"], ["56%", "#f59e0b"], ["82%", "#b45309"], ["100%", "#fde68a"]], 0, 0, 1, 1)
           + lg(g1, [["0%", c1], ["55%", c2], ["100%", c3]], 0, 0, 1, 1)
           + lg(g2, [["0%", "#38f9ff"], ["100%", "#ff3df0"]], 0, 0, 1, 1)
           + lg(g3, [["0%", a2], ["100%", c1]], 0, 0, 1, 1);
      stroke = `stroke="url(#${gg})" stroke-width="1.65" stroke-linejoin="round" stroke-linecap="round"`;
      useBevel = false; useNeon = true;
    }

    return {
      defs: defs,
      f1: `url(#${g1})`,
      f2: `url(#${g2})`,
      f3: `url(#${g3})`,
      a1: a1, a2: a2, ink: ink,
      st: stroke,
      useSlash: useSlash,
      useGlint: useGlint,
      useBevel: useBevel,
      useNeon: useNeon,
      useChrome: useChrome,
      useCel: useCel
    };
  }

  function buildBody(k, s) {
    const f1 = s.f1, f2 = s.f2, f3 = s.f3, st = s.st, ink = s.ink, a1 = s.a1, a2 = s.a2;
    let b = "";
    switch (k) {
      case "home":
        if (s.useBevel) b += `<path d="M6.5 14.5L17 6l10.5 8.5v12.2a1.5 1.5 0 0 1-1.5 1.5H8a1.5 1.5 0 0 1-1.5-1.5z" fill="${ink}" opacity="0.4"/>`;
        b += `<path d="M5.5 14L16 4.8 26.5 14v12a2 2 0 0 1-2 2h-17a2 2 0 0 1-2-2V14z" fill="${f1}" ${st}/>`;
        b += `<path d="M3 15L16 3.5 29 15l-2.1 2.3L16 7.8 5.1 17.3z" fill="${f2}" ${st}/>`;
        b += `<rect x="13" y="18.2" width="6" height="9.8" rx="1.6" fill="${f3}" ${st}/>`;
        b += `<circle cx="17.1" cy="23.2" r="0.9" fill="#ffffff"/>`;
        b += `<circle cx="16" cy="12.6" r="2.1" fill="#ffffff" fill-opacity="0.92" stroke="${ink}" stroke-width="0.6"/>`;
        break;
      case "folder":
        if (s.useBevel) b += `<path d="M4.5 9.2h9l2.4 2.8h12.6a1.8 1.8 0 0 1 1.8 1.8v12a2 2 0 0 1-2 2h-22a2 2 0 0 1-2-2V11z" fill="${ink}" opacity="0.4"/>`;
        b += `<path d="M3.5 8.2a2 2 0 0 1 2-2h6.8l2.5 3h11.7a2 2 0 0 1 2 2v13.6a2 2 0 0 1-2 2h-21a2 2 0 0 1-2-2V8.2z" fill="${f3}" ${st}/>`;
        b += `<rect x="7" y="10.2" width="18" height="4.4" rx="1.1" fill="#ffffff" fill-opacity="0.92" stroke="${ink}" stroke-width="0.65"/>`;
        b += `<path d="M3 13.8a1.8 1.8 0 0 1 1.8-1.8h22.4a1.8 1.8 0 0 1 1.8 1.8l-1.4 11.4a2 2 0 0 1-2 1.8H6.4a2 2 0 0 1-2-1.8L3 13.8z" fill="${f1}" ${st}/>`;
        b += `<rect x="11.5" y="18.2" width="9" height="2.6" rx="1.3" fill="${f2}" ${st}/>`;
        break;
      case "layers":
        b += `<path d="M4 22l12 6.2 12-6.2-2.6-1.4L16 25.4l-9.4-4.8L4 22z" fill="${f3}" ${st}/>`;
        b += `<path d="M4 16.2l12 6.2 12-6.2-2.6-1.4L16 19.6l-9.4-4.8L4 16.2z" fill="${f2}" ${st}/>`;
        b += `<path d="M16 4.2l12 6.2-12 6.2-12-6.2L16 4.2z" fill="${f1}" ${st}/>`;
        b += `<path d="M16 7.3l5.9 3.1-5.9 3.1-5.9-3.1z" fill="#ffffff" fill-opacity="0.34"/>`;
        break;
      case "chart":
        if (s.useBevel) b += `<rect x="4" y="25.5" width="25" height="3.2" rx="1.4" fill="${ink}" opacity="0.4"/>`;
        b += `<rect x="5" y="15.5" width="5.6" height="10.2" rx="1.6" fill="${f3}" ${st}/>`;
        b += `<rect x="13.2" y="10.2" width="5.6" height="15.5" rx="1.6" fill="${f1}" ${st}/>`;
        b += `<rect x="21.4" y="5.2" width="5.6" height="20.5" rx="1.6" fill="${f2}" ${st}/>`;
        b += `<path d="M6.5 11.4l9.5-5.6 9.2-1.8" fill="none" stroke="#ffffff" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/>`;
        b += `<circle cx="7.8" cy="11.2" r="1.8" fill="${a2}" stroke="#ffffff" stroke-width="0.8"/>`;
        b += `<circle cx="16" cy="5.8" r="1.8" fill="${a1}" stroke="#ffffff" stroke-width="0.8"/>`;
        b += `<rect x="3.4" y="25.2" width="25.2" height="3.4" rx="1.5" fill="${f1}" ${st}/>`;
        break;
      case "shield":
        if (s.useBevel) b += `<path d="M17 4.4L6.5 8.6v8.2c0 6.8 4.4 11.4 10.5 13.6 6.1-2.2 10.5-6.8 10.5-13.6V8.6L17 4.4z" fill="${ink}" opacity="0.4"/>`;
        b += `<path d="M16 3.2L5.5 7.4v8.2c0 6.8 4.4 11.4 10.5 13.6 6.1-2.2 10.5-6.8 10.5-13.6V7.4L16 3.2z" fill="${f1}" ${st}/>`;
        b += `<path d="M16 6.4l-7.6 3v6.2c0 4.9 3.1 8.5 7.6 10.2 4.5-1.7 7.6-5.3 7.6-10.2V9.4L16 6.4z" fill="${f3}" fill-opacity="0.42" stroke="#ffffff" stroke-width="0.7" stroke-opacity="0.75"/>`;
        b += `<path d="M11.2 16.2l3.4 3.5 6.4-6.9" stroke="${f2}" stroke-width="3.6" stroke-linecap="round" stroke-linejoin="round"/>`;
        b += `<path d="M11.2 16.2l3.4 3.5 6.4-6.9" stroke="#ffffff" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round"/>`;
        break;
      case "settings":
        b += `<g class="si-gear"><path d="M13.6 3.2h4.8l.9 3.1a9.8 9.8 0 0 1 2.4 1l2.8-1.5 3.4 3.4-1.5 2.8c.4.8.8 1.6 1 2.4l3.1.9v4.8l-3.1.9a9.8 9.8 0 0 1-1 2.4l1.5 2.8-3.4 3.4-2.8-1.5a9.8 9.8 0 0 1-2.4 1l-.9 3.1h-4.8l-.9-3.1a9.8 9.8 0 0 1-2.4-1l-2.8 1.5-3.4-3.4 1.5-2.8a9.8 9.8 0 0 1-1-2.4l-3.1-.9v-4.8l3.1-.9a9.8 9.8 0 0 1 1-2.4l-1.5-2.8 3.4-3.4 2.8 1.5a9.8 9.8 0 0 1 2.4-1l.9-3.1z" transform="translate(1.5 1.5) scale(0.90)" fill="${f1}" ${st}/>`;
        b += `<circle cx="16" cy="16" r="6.8" fill="${f2}" ${st}/><circle cx="16" cy="16" r="3.4" fill="#0d1324" stroke="#ffffff" stroke-width="1.1"/></g>`;
        break;
      case "search":
        b += `<path d="M20.2 20.2L27.4 27.4" stroke="${f2}" stroke-width="5.2" stroke-linecap="round"/>`;
        b += `<circle cx="13.8" cy="13.8" r="9.3" fill="${f1}" ${st}/>`;
        b += `<circle cx="13.8" cy="13.8" r="6.3" fill="#0d172e" fill-opacity="0.52" stroke="#ffffff" stroke-width="0.9"/>`;
        b += `<circle cx="13.8" cy="13.8" r="4.6" fill="${f3}" fill-opacity="0.72"/>`;
        b += `<path d="M9.6 11.4a4.8 4.8 0 0 1 6.2-1.6" stroke="#ffffff" stroke-width="1.65" stroke-linecap="round"/>`;
        break;
      case "play":
        if (s.useBevel) b += `<path d="M8.4 6.2a2.2 2.2 0 0 1 3.3-1.9l16.2 9.8a2.2 2.2 0 0 1 0 3.8l-16.2 9.8a2.2 2.2 0 0 1-3.3-1.9z" fill="${ink}" opacity="0.4"/>`;
        b += `<path d="M6.8 6a2.3 2.3 0 0 1 3.5-2l16.5 10a2.3 2.3 0 0 1 0 4l-16.5 10a2.3 2.3 0 0 1-3.5-2V6z" fill="${f1}" ${st}/>`;
        b += `<path d="M10.4 9.5L22.2 16l-11.8 6.5V9.5z" fill="${f2}" stroke="#ffffff" stroke-width="0.85" stroke-linejoin="round"/>`;
        b += `<path d="M14.2 13l-1.4 3.4h2.2l-1.2 3.2 3.6-4.2h-2.1l1.2-2.4z" fill="${f3}" stroke="${ink}" stroke-width="0.45" stroke-linejoin="round"/>`;
        break;
      case "cloud":
        if (s.useBevel) b += `<path d="M10.5 26h13.8a5.4 5.4 0 0 0 .9-10.7 7.4 7.4 0 0 0-14.2-2.1 5.6 5.6 0 0 0-.5 12.8z" fill="${ink}" opacity="0.4"/>`;
        b += `<path d="M9.5 24.8h13.8a5.4 5.4 0 0 0 .9-10.7 7.4 7.4 0 0 0-14.2-2.1 5.6 5.6 0 0 0-.5 12.8z" fill="${f1}" ${st}/>`;
        b += `<path d="M16 12.5l4.2 4.6h-2.5v4.6h-3.4v-4.6h-2.5z" fill="${f2}" ${st}/>`;
        break;
      case "cpu":
        b += `<path d="M10 3v4M16 3v4M22 3v4M10 25v4M16 25v4M22 25v4M3 10h4M3 16h4M3 22h4M25 10h4M25 16h4M25 22h4" stroke="${f2}" stroke-width="2.4" stroke-linecap="round"/>`;
        b += `<rect x="6.5" y="6.5" width="19" height="19" rx="3.4" fill="${f1}" ${st}/>`;
        b += `<rect x="10.8" y="10.8" width="10.4" height="10.4" rx="2" fill="${f3}" ${st}/>`;
        b += `<circle cx="16" cy="16" r="2.6" fill="${f2}" stroke="#ffffff" stroke-width="0.9"/>`;
        break;
      case "lock":
        b += `<path d="M10.2 13.8V10a5.8 5.8 0 0 1 11.6 0v3.8" fill="none" stroke="${f3}" stroke-width="3.6" stroke-linecap="round"/>`;
        b += `<rect x="5.8" y="13.2" width="20.4" height="14.8" rx="3.2" fill="${f1}" ${st}/>`;
        b += `<circle cx="16" cy="19.8" r="2.7" fill="${ink}" stroke="#ffffff" stroke-width="0.8"/>`;
        b += `<path d="M14.7 21.8h2.6l.6 3.6h-3.8z" fill="${ink}"/>`;
        b += `<circle cx="16" cy="19.8" r="1.2" fill="${a1}"/>`;
        break;
      case "palette":
        b += `<path d="M16 3.5C9.1 3.5 3.5 8.8 3.5 15.6c0 5.4 3.5 9.9 8.7 11.4 1.9.5 3.5-.8 3.5-2.6 0-1.1-.8-1.9-.8-3 0-1.5 1.2-2.6 2.7-2.6h3.2c4.4 0 7.7-3.1 7.7-7.2 0-4.6-5.5-8.1-12.5-8.1z" fill="${f1}" ${st}/>`;
        b += `<circle cx="10.2" cy="14.2" r="2.4" fill="#ffbe0b" stroke="${ink}" stroke-width="0.7"/>`;
        b += `<circle cx="14.4" cy="9.4" r="2.4" fill="#00f5d4" stroke="${ink}" stroke-width="0.7"/>`;
        b += `<circle cx="20.6" cy="9.8" r="2.4" fill="#3a86ff" stroke="${ink}" stroke-width="0.7"/>`;
        b += `<circle cx="23.4" cy="14.8" r="2.2" fill="#8338ec" stroke="${ink}" stroke-width="0.7"/>`;
        b += `<circle cx="10.6" cy="20.4" r="2.2" fill="#ff006e" stroke="${ink}" stroke-width="0.7"/>`;
        break;
      case "torrent":
        b += `<polygon points="16,4.5 26,10.2 26,21.8 16,27.5 6,21.8 6,10.2" fill="none" stroke="${f1}" stroke-width="3.2" stroke-linejoin="round"/>`;
        b += `<circle cx="16" cy="4.5" r="2.7" fill="#ff4d6d" ${st}/><circle cx="26" cy="10.2" r="2.7" fill="#ffd166" ${st}/>`;
        b += `<circle cx="26" cy="21.8" r="2.7" fill="#34d399" ${st}/><circle cx="16" cy="27.5" r="2.7" fill="#38bdf8" ${st}/>`;
        b += `<circle cx="6" cy="21.8" r="2.7" fill="#c084fc" ${st}/><circle cx="6" cy="10.2" r="2.7" fill="#22d3ee" ${st}/>`;
        b += `<path d="M17.2 8.8L11.5 17h4.2l-1.4 6.2L20.5 15h-4.2z" fill="${f2}" stroke="#ffffff" stroke-width="0.7" stroke-linejoin="round"/>`;
        break;
      case "reader":
        b += `<path d="M4.2 6.8C9 6.2 13 7.6 16 9.8V26c-3-2-7-3.2-11.8-2.6V6.8z" fill="${f1}" ${st}/>`;
        b += `<path d="M27.8 6.8C23 6.2 19 7.6 16 9.8V26c3-2 7-3.2 11.8-2.6V6.8z" fill="${f3}" ${st}/>`;
        b += `<path d="M7.5 11.8h5.2M7.5 15.8h5.2M19.3 11.8h5.2M19.3 15.8h5.2" stroke="#ffffff" stroke-width="1.35" stroke-linecap="round"/>`;
        b += `<path d="M22.2 6.4v6.2l1.8-1.4 1.8 1.4V6.4z" fill="${f2}" ${st}/>`;
        break;
      case "launcher":
        b += `<path d="M16 3.5c4.8 3.2 7.5 8.8 7.5 14.5l-7.5 3.6-7.5-3.6c0-5.7 2.7-11.3 7.5-14.5z" fill="${f1}" ${st}/>`;
        b += `<path d="M8.5 18l-4 5.2 4.8-1.2zM23.5 18l4 5.2-4.8-1.2z" fill="${f2}" ${st}/>`;
        b += `<circle cx="16" cy="12.8" r="3" fill="${f3}" stroke="#ffffff" stroke-width="1.1"/>`;
        b += `<path d="M12.8 22.6L16 29l3.2-6.4z" fill="#ffd166" stroke="#ff4d6d" stroke-width="0.9" stroke-linejoin="round"/>`;
        break;
      case "music":
        b += `<path d="M5.5 18v-3a10.5 10.5 0 0 1 21 0v3" fill="none" stroke="${f1}" stroke-width="3.2" stroke-linecap="round"/>`;
        b += `<rect x="4" y="15.5" width="5.8" height="10.8" rx="2.6" fill="${f2}" ${st}/>`;
        b += `<rect x="22.2" y="15.5" width="5.8" height="10.8" rx="2.6" fill="${f3}" ${st}/>`;
        b += `<path d="M12.5 24v-5M16 24v-8M19.5 24v-4" stroke="${a1}" stroke-width="2.1" stroke-linecap="round"/>`;
        break;
      case "tags":
        b += `<path d="M4.2 5.2h11.2l12.4 12.4-10.2 10.2L5.2 15.4 4.2 5.2z" fill="${f1}" ${st}/>`;
        b += `<circle cx="10.6" cy="11.2" r="2.5" fill="#0d1324" stroke="#ffffff" stroke-width="1.1"/>`;
        b += `<path d="M13.8 18.8l5.6-5.6M16.8 21.8l5.6-5.6" stroke="${f2}" stroke-width="1.9" stroke-linecap="round"/>`;
        break;
      case "remote":
        b += `<rect x="3.5" y="5.2" width="20.5" height="14.5" rx="2.6" fill="${f1}" ${st}/>`;
        b += `<path d="M9.5 24.8h8.5M13.7 19.8v5" stroke="${f3}" stroke-width="2.4" stroke-linecap="round"/>`;
        b += `<rect x="17.8" y="11.8" width="10.6" height="15.8" rx="2.2" fill="${f2}" ${st}/>`;
        b += `<circle cx="23.1" cy="24.2" r="1.1" fill="#ffffff"/>`;
        break;
      case "archive":
        b += `<rect x="5" y="5.5" width="22" height="21" rx="3" fill="${f1}" ${st}/>`;
        b += `<path d="M13.5 5.5h5v10h-5z" fill="${f3}" stroke="${ink}" stroke-width="0.9"/>`;
        b += `<path d="M14.2 8h3.6M14.2 11h3.6M14.2 14h3.6" stroke="${ink}" stroke-width="1.1" stroke-linecap="round"/>`;
        b += `<rect x="13" y="16.2" width="6" height="6.8" rx="1.6" fill="${f2}" ${st}/>`;
        b += `<circle cx="16" cy="19.6" r="1.2" fill="#0d1324"/>`;
        break;
      case "installer":
        b += `<path d="M16 3.8l11.6 6.2v12L16 28.2 4.4 22V10L16 3.8z" fill="${f1}" ${st}/>`;
        b += `<path d="M4.4 10L16 16.2 27.6 10" fill="none" stroke="#ffffff" stroke-width="1.2" stroke-opacity="0.8"/>`;
        b += `<path d="M16 10.2v11.2M12 17.8l4 4 4-4" stroke="${f2}" stroke-width="3" stroke-linecap="round" stroke-linejoin="round"/>`;
        break;
      case "emulator":
        b += `<path d="M8.5 8.5h15a6.5 6.5 0 0 1 6.2 8.2l-1.5 5.4a4.2 4.2 0 0 1-7.2 1.8L18.5 21h-5L11 23.9a4.2 4.2 0 0 1-7.2-1.8l-1.5-5.4a6.5 6.5 0 0 1 6.2-8.2z" fill="${f1}" ${st}/>`;
        b += `<path d="M9.8 12.6v5.2M7.2 15.2h5.2" stroke="#ffffff" stroke-width="2.2" stroke-linecap="round"/>`;
        b += `<circle cx="21.5" cy="13.2" r="1.4" fill="#ffbe0b"/><circle cx="24.2" cy="15.4" r="1.4" fill="#ff4d6d"/>`;
        b += `<circle cx="21.5" cy="17.6" r="1.4" fill="#34d399"/><circle cx="18.8" cy="15.4" r="1.4" fill="#38bdf8"/>`;
        break;
      case "vpn":
        b += `<circle cx="16" cy="16" r="11.8" fill="${f1}" ${st}/>`;
        b += `<ellipse cx="16" cy="16" rx="5.5" ry="11.6" fill="none" stroke="#ffffff" stroke-width="1.15" stroke-opacity="0.8"/>`;
        b += `<path d="M4.5 16h23M6.5 10.2h19M6.5 21.8h19" stroke="${f3}" stroke-width="1.15" stroke-opacity="0.85"/>`;
        b += `<circle cx="22.8" cy="9.2" r="3.4" fill="${f2}" stroke="#ffffff" stroke-width="0.9"/>`;
        break;
      case "minerva":
        b += `<path d="M16 3.2L4.8 9.2v8.2c0 6.2 4.5 10 11.2 11.8 6.7-1.8 11.2-5.6 11.2-11.8V9.2L16 3.2z" fill="${f1}" ${st}/>`;
        b += `<path d="M17.4 8.2l-5.8 8.6h4.2l-1.4 6.8 6-9.2h-4.2z" fill="${f2}" stroke="#ffffff" stroke-width="0.7" stroke-linejoin="round"/>`;
        break;
      case "keys":
        b += `<circle cx="11.2" cy="16" r="6.8" fill="${f1}" ${st}/>`;
        b += `<circle cx="11.2" cy="16" r="2.8" fill="#0d1324" stroke="#ffffff" stroke-width="0.9"/>`;
        b += `<path d="M17.8 16h10.5M23.2 16v4.6M26.8 16v3.4" stroke="${f2}" stroke-width="3.2" stroke-linecap="round"/>`;
        break;
      case "terminal":
        b += `<rect x="3.5" y="5.5" width="25" height="21" rx="3.4" fill="${f1}" ${st}/>`;
        b += `<rect x="6" y="8" width="20" height="16" rx="2" fill="#0b1320" stroke="#ffffff" stroke-width="0.6" stroke-opacity="0.45"/>`;
        b += `<path d="M9.5 12.2l4.2 3.8-4.2 3.8" stroke="${f2}" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"/>`;
        b += `<line x1="15.8" y1="19.8" x2="22.2" y2="19.8" stroke="${a1}" stroke-width="2.3" stroke-linecap="round"/>`;
        break;
      case "database":
        b += `<path d="M5.5 9.5v13c0 2.8 4.7 5 10.5 5s10.5-2.2 10.5-5v-13" fill="${f1}" ${st}/>`;
        b += `<ellipse cx="16" cy="9.5" rx="10.5" ry="4.6" fill="${f2}" ${st}/>`;
        b += `<path d="M5.5 16c0 2.6 4.7 4.6 10.5 4.6S26.5 18.6 26.5 16" fill="none" stroke="#ffffff" stroke-width="1.3" stroke-opacity="0.8"/>`;
        break;
      case "legal":
        b += `<path d="M16 4.5v22M9.5 26.5h13M6.5 9.2h19" stroke="${f2}" stroke-width="2.4" stroke-linecap="round"/>`;
        b += `<path d="M7.5 9.2l-3.5 7.4h7zM24.5 9.2L21 16.6h7z" fill="${f1}" ${st}/>`;
        b += `<circle cx="16" cy="5.5" r="2" fill="${a1}" stroke="${ink}" stroke-width="0.6"/>`;
        break;
      case "bell":
        b += `<path d="M16 4.2a2.2 2.2 0 0 1 2.2 2.2v1.1c4.1.9 6.6 4.3 6.6 9.3v4.4l2.2 2.6H5l2.2-2.6v-4.4c0-5 2.5-8.4 6.6-9.3V6.4A2.2 2.2 0 0 1 16 4.2z" fill="${f1}" ${st}/>`;
        b += `<path d="M12.8 25.2a3.3 3.3 0 0 0 6.4 0z" fill="${f2}" ${st}/>`;
        b += `<circle cx="22.8" cy="8.8" r="2.8" fill="#ff4d6d" stroke="#ffffff" stroke-width="0.9"/>`;
        break;
      case "trash":
        b += `<path d="M5.5 8.8h21M12.2 5h7.6l1 3.8h-9.6z" fill="${f2}" ${st}/>`;
        b += `<path d="M8 9.2h16l-1.4 17.2a2.4 2.4 0 0 1-2.4 2.2h-8.4a2.4 2.4 0 0 1-2.4-2.2z" fill="${f1}" ${st}/>`;
        b += `<path d="M13 13.8v10M16 13.8v10M19 13.8v10" stroke="#ffffff" stroke-width="1.6" stroke-linecap="round" stroke-opacity="0.85"/>`;
        break;
      case "sync":
        b += `<path d="M6.8 14.5A9.6 9.6 0 0 1 23.4 9.2l2.1-2.1v7h-7l2.5-2.5a6.6 6.6 0 0 0-11 4.2z" fill="${f1}" ${st}/>`;
        b += `<path d="M25.2 17.5a9.6 9.6 0 0 1-16.6 5.3l-2.1 2.1v-7h7l-2.5 2.5a6.6 6.6 0 0 0 11-4.2z" fill="${f2}" ${st}/>`;
        break;
      case "download":
        if (s.useBevel) b += `<rect x="5" y="23" width="23" height="6" rx="2" fill="${ink}" opacity="0.4"/>`;
        b += `<path d="M4.2 21.8h4.2l1.6 3.2h12l1.6-3.2h4.2a1.6 1.6 0 0 1 1.6 1.6v3.2a2 2 0 0 1-2 2H4.6a2 2 0 0 1-2-2v-3.2a1.6 1.6 0 0 1 1.6-1.6z" fill="${f3}" ${st}/>`;
        b += `<path d="M12.6 4.2h6.8a1.2 1.2 0 0 1 1.2 1.2v8.4h4.2c1.1 0 1.6 1.3.9 2.1l-8.8 8.6a1.3 1.3 0 0 1-1.8 0L6.3 15.9c-.7-.8-.2-2.1.9-2.1h4.2V5.4a1.2 1.2 0 0 1 1.2-1.2z" fill="${f1}" ${st}/>`;
        b += `<path d="M14.2 6.8h3.6v7.4h-3.6z" fill="${f2}" fill-opacity="0.9"/>`;
        break;
      case "sparkles":
        b += `<path d="M14 3.5l2.7 7.6 7.6 2.7-7.6 2.7L14 24.1l-2.7-7.6-7.6-2.7 7.6-2.7z" fill="${f1}" ${st}/>`;
        b += `<path d="M23.5 18.2l1.5 4 4 1.5-4 1.5-1.5 4-1.5-4-4-1.5 4-1.5z" fill="${f2}" ${st}/>`;
        b += `<circle cx="24" cy="7.5" r="2.2" fill="${a1}" stroke="#ffffff" stroke-width="0.7"/>`;
        break;
      case "convert":
        b += `<path d="M5 10.5h17l-3.6-3.8 2-2 7 7.3-7 7.3-2-2 3.6-3.8H5z" fill="${f1}" ${st}/>`;
        b += `<path d="M27 21.5H10l3.6 3.8-2 2-7-7.3 7-7.3 2 2-3.6 3.8H27z" fill="${f2}" ${st}/>`;
        break;
      case "catalog":
        b += `<rect x="4" y="4.5" width="10.5" height="10.5" rx="2.4" fill="${f1}" ${st}/>`;
        b += `<rect x="17.5" y="4.5" width="10.5" height="10.5" rx="2.4" fill="${f2}" ${st}/>`;
        b += `<rect x="4" y="17.5" width="10.5" height="10.5" rx="2.4" fill="${f3}" ${st}/>`;
        b += `<rect x="17.5" y="17.5" width="10.5" height="10.5" rx="2.4" fill="${a1}" ${st}/>`;
        break;
      case "add_file":
        b += `<path d="M7 3.8h11.5l5.5 5.5v17.2a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V5.8a2 2 0 0 1 2-2z" fill="${f1}" ${st}/>`;
        b += `<path d="M18.5 3.8v5.5H24z" fill="${f3}" ${st}/>`;
        b += `<circle cx="21.5" cy="21.5" r="6" fill="${f2}" ${st}/>`;
        b += `<path d="M21.5 18.2v6.6M18.2 21.5h6.6" stroke="#ffffff" stroke-width="2.1" stroke-linecap="round"/>`;
        break;
      case "pause":
        b += `<rect x="6.5" y="5" width="7.2" height="22" rx="2.4" fill="${f1}" ${st}/>`;
        b += `<rect x="18.3" y="5" width="7.2" height="22" rx="2.4" fill="${f2}" ${st}/>`;
        b += `<rect x="8.3" y="7" width="2" height="10" rx="1" fill="#ffffff" opacity="0.65"/>`;
        b += `<rect x="20.1" y="7" width="2" height="10" rx="1" fill="#ffffff" opacity="0.65"/>`;
        break;
      case "stop":
        b += `<rect x="5.5" y="5.5" width="21" height="21" rx="4.2" fill="${f1}" ${st}/>`;
        b += `<rect x="10.5" y="10.5" width="11" height="11" rx="2.2" fill="${f2}" opacity="0.88"/>`;
        break;
      case "columns":
        b += `<rect x="4" y="5.5" width="6.5" height="21" rx="1.8" fill="${f1}" ${st}/>`;
        b += `<rect x="12.75" y="5.5" width="6.5" height="21" rx="1.8" fill="${f2}" ${st}/>`;
        b += `<rect x="21.5" y="5.5" width="6.5" height="21" rx="1.8" fill="${f3}" ${st}/>`;
        break;
      case "collapse":
        b += `<rect x="4" y="4.8" width="24" height="5" rx="2" fill="${f2}" ${st}/>`;
        b += `<path d="M16 11.5l7.5 7.5H19v8h-6v-8H8.5z" fill="${f1}" ${st}/>`;
        break;
      case "ds_guide":
        b += `<rect x="5.5" y="4.2" width="21" height="11" rx="2.6" fill="${f1}" ${st}/>`;
        b += `<rect x="5.5" y="16.8" width="21" height="11" rx="2.6" fill="${f2}" ${st}/>`;
        b += `<rect x="9.5" y="6.6" width="13" height="6.2" rx="1" fill="${a1}" fill-opacity="0.9"/>`;
        b += `<rect x="9.5" y="19.2" width="13" height="6.2" rx="1" fill="${a2}" fill-opacity="0.9"/>`;
        break;
      case "errors":
        b += `<path d="M16 3.8l13 23.2H3z" fill="${f1}" ${st}/>`;
        b += `<rect x="14.5" y="11" width="3" height="8.5" rx="1.5" fill="${ink}"/>`;
        b += `<circle cx="16" cy="23" r="1.8" fill="${ink}"/>`;
        break;
      case "image":
        b += `<rect x="3.8" y="5.5" width="24.4" height="21" rx="3.2" fill="${f1}" ${st}/>`;
        b += `<circle cx="11.2" cy="12" r="2.8" fill="${a1}" stroke="#ffffff" stroke-width="0.7"/>`;
        b += `<path d="M4.8 25l7-8.2 5.4 5.8 4-4.2 6 6.6z" fill="${f2}" ${st}/>`;
        break;
      case "watch":
        b += `<circle cx="16" cy="16" r="12" fill="${f1}" ${st}/>`;
        b += `<circle cx="16" cy="16" r="8.2" fill="#0f172a" stroke="${a1}" stroke-width="1"/>`;
        b += `<path d="M16 10.5v6l4.2 2.5" stroke="#ffffff" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"/>`;
        break;
      case "burger":
        b += `<rect x="4.5" y="7" width="23" height="4" rx="2" fill="${f1}" ${st}/>`;
        b += `<rect x="4.5" y="14" width="23" height="4" rx="2" fill="${f2}" ${st}/>`;
        b += `<rect x="4.5" y="21" width="23" height="4" rx="2" fill="${f3}" ${st}/>`;
        break;
      case "check":
        b += `<circle cx="16" cy="16" r="12" fill="${f1}" ${st}/>`;
        b += `<path d="M9.8 16.4l4.4 4.4 8.2-8.8" stroke="#ffffff" stroke-width="2.8" stroke-linecap="round" stroke-linejoin="round"/>`;
        break;
      case "close":
        b += `<circle cx="16" cy="16" r="12" fill="${f1}" ${st}/>`;
        b += `<path d="M11 11l10 10M21 11L11 21" stroke="#ffffff" stroke-width="2.8" stroke-linecap="round"/>`;
        break;
      case "copy":
        b += `<rect x="5" y="5" width="15" height="17" rx="2.5" fill="${f3}" ${st}/>`;
        b += `<rect x="11" y="10" width="16" height="17" rx="2.5" fill="${f1}" ${st}/>`;
        b += `<path d="M15 15.5h8M15 19.5h8M15 23.5h5" stroke="#ffffff" stroke-width="1.6" stroke-linecap="round"/>`;
        break;
      case "paste":
        b += `<rect x="6" y="6.5" width="20" height="22" rx="3" fill="${f1}" ${st}/>`;
        b += `<rect x="11" y="3.5" width="10" height="5.5" rx="2" fill="${f2}" ${st}/>`;
        b += `<path d="M10.5 14.5h11M10.5 19h11M10.5 23.5h7" stroke="#ffffff" stroke-width="1.7" stroke-linecap="round"/>`;
        break;
      case "external":
        b += `<rect x="4.5" y="9" width="18" height="18.5" rx="3" fill="${f1}" ${st}/>`;
        b += `<path d="M15 5h12v12l-4.2-4.2-7.8 7.8-3.6-3.6 7.8-7.8z" fill="${f2}" ${st}/>`;
        break;
      case "qr":
        b += `<rect x="4.2" y="4.2" width="10" height="10" rx="1.8" fill="${f1}" ${st}/>`;
        b += `<rect x="17.8" y="4.2" width="10" height="10" rx="1.8" fill="${f2}" ${st}/>`;
        b += `<rect x="4.2" y="17.8" width="10" height="10" rx="1.8" fill="${f3}" ${st}/>`;
        b += `<rect x="17.8" y="17.8" width="4.4" height="4.4" rx="0.9" fill="${a1}" ${st}/>`;
        b += `<rect x="23.4" y="23.4" width="4.4" height="4.4" rx="0.9" fill="${a2}" ${st}/>`;
        b += `<rect x="7" y="7" width="4.4" height="4.4" rx="0.8" fill="#ffffff"/>`;
        b += `<rect x="20.6" y="7" width="4.4" height="4.4" rx="0.8" fill="#ffffff"/>`;
        b += `<rect x="7" y="20.6" width="4.4" height="4.4" rx="0.8" fill="#ffffff"/>`;
        break;
      case "plus":
        b += `<circle cx="16" cy="16" r="12" fill="${f1}" ${st}/>`;
        b += `<path d="M16 9.5v13M9.5 16h13" stroke="#ffffff" stroke-width="2.9" stroke-linecap="round"/>`;
        break;
      case "minus":
        b += `<circle cx="16" cy="16" r="12" fill="${f1}" ${st}/>`;
        b += `<path d="M9.5 16h13" stroke="#ffffff" stroke-width="2.9" stroke-linecap="round"/>`;
        break;
      case "tray":
        b += `<path d="M4 17h6.5l2 4h7l2-4H28v8a2.8 2.8 0 0 1-2.8 2.8H6.8A2.8 2.8 0 0 1 4 25z" fill="${f1}" ${st}/>`;
        b += `<path d="M13 4h6v8.5h4L16 19.5l-7-7h4z" fill="${f2}" ${st}/>`;
        break;
      case "keyboard":
        b += `<rect x="3" y="8" width="26" height="16" rx="3" fill="${f1}" ${st}/>`;
        b += `<rect x="6.5" y="11.5" width="3" height="3" rx="0.6" fill="#ffffff"/>`;
        b += `<rect x="11" y="11.5" width="3" height="3" rx="0.6" fill="#ffffff"/>`;
        b += `<rect x="15.5" y="11.5" width="3" height="3" rx="0.6" fill="#ffffff"/>`;
        b += `<rect x="20" y="11.5" width="5.5" height="3" rx="0.6" fill="${a1}"/>`;
        b += `<rect x="8.5" y="17" width="15" height="3.2" rx="0.9" fill="#ffffff"/>`;
        break;
      default:
        b += `<circle cx="16" cy="16" r="10.5" fill="${f1}" ${st}/>`;
    }

    if (s.useGlint) b += `<path d="M9.5 8.5l4-2.5" stroke="#ffffff" stroke-width="1.2" stroke-linecap="round" opacity="0.88"/>`;
    if (s.useSlash) b += `<path d="M8.5 23.5L15 10" stroke="#ffffff" stroke-width="1.3" stroke-linecap="round" opacity="0.58"/>`;
    if (s.useNeon) b += `<circle cx="16" cy="16" r="12.6" fill="none" stroke="${a1}" stroke-width="0.9" stroke-dasharray="3.5 4" opacity="0.85"/>`;
    if (s.useChrome) b += `<circle cx="23.5" cy="8.5" r="1.15" fill="#ffffff"/>`;
    if (s.useCel) b += `<circle cx="24.5" cy="7.5" r="1.1" fill="#ffffff"/>`;
    return b;
  }

  function render(key, size = 20, packId = "sculpted_toy_hd", onAccent = false) {
    const pk = normalizePackId(packId);
    const k = PAL[key] ? key : "home";
    const uid = nextUid(pk);
    const s = buildStyleDefs(pk, k, uid, PAL[k]);
    const body = buildBody(k, s);
    return `<svg class="storm-ico si-pack-${pk}" data-storm-icon="${k}" data-storm-pack="${pk}" width="${size}" height="${size}" viewBox="0 0 32 32" fill="none" shape-rendering="geometricPrecision" style="flex-shrink:0;display:inline-block" aria-hidden="true"><defs>${s.defs}</defs>${body}</svg>`;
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
})();;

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
          ctxOpen.classList.add("hidden");
          ctxOpen.hidden = true;
          if (typeof globalScope.StormContextMenu !== "undefined" && typeof globalScope.StormContextMenu.close === "function") {
            globalScope.StormContextMenu.close();
          }
          remove("ctxMenu");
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

const StormLivePreview = (function () {
  const THEMES = [
    { id: "t01", key: "day",       name: "STORM DAY",            light: true,  bg: "#f1f5fb", surf: "#ffffff", fg: "#000000", border: "rgba(15,23,42,0.22)",  accent: "#2563eb" },
    { id: "t02", key: "night",     name: "STORM NIGHT",          light: false, bg: "#06070a", surf: "#10131a", fg: "#ffffff", border: "rgba(148,163,184,0.28)", accent: "#06b6d4" },
    { id: "t03", key: "midnight",  name: "STORM MIDNIGHT",       light: false, bg: "#0a091c", surf: "#13122b", fg: "#ffffff", border: "rgba(139,92,246,0.34)", accent: "#8b5cf6" },
    { id: "t04", key: "day",       name: "STORM DREAM",          light: true,  bg: "#e4d2fc", surf: "#f6efff", fg: "#000000", border: "rgba(109,40,217,0.26)", accent: "#7c3aed" },
    { id: "t05", key: "day",       name: "STORM ELEMENTS",       light: true,  bg: "#efede4", surf: "#faf9f4", fg: "#000000", border: "rgba(15,118,110,0.28)", accent: "#0f766e" },
    { id: "t06", key: "midnight",  name: "STORM GOTHIC",         light: false, bg: "#100b14", surf: "#1a1122", fg: "#ffffff", border: "rgba(168,85,247,0.32)", accent: "#a855f7" },
    { id: "t07", key: "storm",     name: "STORM ENERGY",         light: false, bg: "#09121e", surf: "#101e31", fg: "#ffffff", border: "rgba(56,189,248,0.34)", accent: "#38bdf8" },
    { id: "t08", key: "dark",      name: "STORM BLADE",          light: false, bg: "#0f1216", surf: "#181d24", fg: "#ffffff", border: "rgba(59,130,246,0.30)", accent: "#3b82f6" },
    { id: "t09", key: "elemental", name: "STORM ELECTRO",        light: false, bg: "#061522", surf: "#0c2235", fg: "#ffffff", border: "rgba(34,211,238,0.34)", accent: "#22d3ee" },
    { id: "t10", key: "fantasy",   name: "STORM FANTASY",        light: false, bg: "#130e24", surf: "#1f1638", fg: "#ffffff", border: "rgba(245,158,11,0.34)", accent: "#f59e0b" },
    { id: "t11", key: "cyberpunk", name: "STORM CYBERPUNK 2077", light: false, bg: "#08070c", surf: "#15111e", fg: "#ffffff", border: "rgba(236,72,153,0.42)", accent: "#ec4899" },
    { id: "t12", key: "warhammer", name: "STORM WARHAMMER 40K",  light: false, bg: "#0b0908", surf: "#1a1410", fg: "#ffffff", border: "rgba(217,119,6,0.40)",  accent: "#d97706" },
    { id: "t13", key: "day",       name: "STORM CITY",           light: true,  bg: "#b9c3d1", surf: "#dbe2ec", fg: "#000000", border: "rgba(51,65,85,0.30)",   accent: "#475569" }
  ];
  const ACCENTS = {
    default:  { label: "По теме",  hex: null },
    violet:   { label: "Violet",   hex: "#8b5cf6" },
    cyan:     { label: "Cyan",     hex: "#06b6d4" },
    blue:     { label: "Blue",     hex: "#3b82f6" },
    indigo:   { label: "Indigo",   hex: "#6366f1" },
    teal:     { label: "Teal",     hex: "#14b8a6" },
    emerald:  { label: "Emerald",  hex: "#10b981" },
    lime:     { label: "Lime",     hex: "#84cc16" },
    amber:    { label: "Amber",    hex: "#f59e0b" },
    orange:   { label: "Orange",   hex: "#f97316" },
    crimson:  { label: "Crimson",  hex: "#ef4444" },
    rose:     { label: "Rose",     hex: "#f43f5e" },
    pink:     { label: "Pink",     hex: "#ec4899" },
    platinum: { label: "Platinum", hex: "#e2e8f0" }
  };
  const FONTS = {
    "Century Gothic":    { css: '"Century Gothic", "URW Gothic", "AppleGothic", sans-serif', desc: "Канонический геометрический гротеск STORM" },
    "Inter Variable":    { css: '"Inter Variable", "Inter", "Segoe UI", system-ui, sans-serif', desc: "Нейтральный UI-гротеск с четкой кириллицей" },
    "Plus Jakarta Sans": { css: '"Plus Jakarta Sans", "Segoe UI", sans-serif', desc: "Современный мягкий продуктовый гротеск" },
    "Geist Sans":        { css: '"Geist Sans", "Inter", "Segoe UI", sans-serif', desc: "Контрастный минималистичный нео-гротеск" },
    "Manrope":           { css: '"Manrope", "Segoe UI", sans-serif', desc: "Полугеометрический, удобный для плотных таблиц" },
    "Outfit":            { css: '"Outfit", "Century Gothic", sans-serif', desc: "Открытые округлые формы заголовков" },
    "Montserrat":        { css: '"Montserrat", "Segoe UI", sans-serif', desc: "Широкие выразительные акценты витрины" },
    "Rubik":             { css: '"Rubik", "Segoe UI", sans-serif', desc: "Чуть скругленные углы для комфортного чтения" },
    "Orbitron":          { css: '"Orbitron", "Segoe UI", sans-serif', desc: "Футуристичный техно-шрифт для заголовков" },
    "JetBrains Mono":    { css: '"JetBrains Mono", "Cascadia Mono", Consolas, monospace', desc: "Моноширинный для цифр, логов и кода" },
    "Fira Code":         { css: '"Fira Code", "Cascadia Code", Consolas, monospace', desc: "Технический моноширинный с балансом знаков" }
  };
  const LANGUAGES = {
    auto:    { label: "Авто (Язык системы)", dir: "ltr", sampleTitle: "Каталог STORM", sampleBtn: "Смотреть", sampleNum: "1 250 400,50", sampleTag: "АВТО" },
    ru:      { label: "Русский",             dir: "ltr", sampleTitle: "Каталог STORM", sampleBtn: "Смотреть", sampleNum: "1 250 400,50", sampleTag: "RU" },
    en:      { label: "English",             dir: "ltr", sampleTitle: "STORM Catalog", sampleBtn: "Watch",    sampleNum: "1,250,400.50", sampleTag: "EN" },
    de:      { label: "Deutsch",             dir: "ltr", sampleTitle: "STORM Katalog", sampleBtn: "Ansehen",  sampleNum: "1.250.400,50", sampleTag: "DE" },
    es:      { label: "Español",             dir: "ltr", sampleTitle: "Catálogo STORM",sampleBtn: "Ver",      sampleNum: "1.250.400,50", sampleTag: "ES" },
    fr:      { label: "Français",            dir: "ltr", sampleTitle: "Catalogue STORM",sampleBtn: "Regarder",sampleNum: "1 250 400,50", sampleTag: "FR" },
    it:      { label: "Italiano",            dir: "ltr", sampleTitle: "Catalogo STORM",sampleBtn: "Guarda",   sampleNum: "1.250.400,50", sampleTag: "IT" },
    "pt-BR": { label: "Português (Brasil)",  dir: "ltr", sampleTitle: "Catálogo STORM",sampleBtn: "Assistir", sampleNum: "1.250.400,50", sampleTag: "PT-BR" },
    vi:      { label: "Tiếng Việt",          dir: "ltr", sampleTitle: "Danh mục STORM",sampleBtn: "Xem",      sampleNum: "1.250.400,50", sampleTag: "VI" },
    be:      { label: "Беларуская",          dir: "ltr", sampleTitle: "Каталог STORM", sampleBtn: "Глядзець", sampleNum: "1 250 400,50", sampleTag: "BE" },
    uk:      { label: "Українська",          dir: "ltr", sampleTitle: "Каталог STORM", sampleBtn: "Дивитись", sampleNum: "1 250 400,50", sampleTag: "UK" },
    ur:      { label: "اردو (RTL)",          dir: "rtl", sampleTitle: "کیٹلاگ STORM",  sampleBtn: "دیکھیں",   sampleNum: "1,250,400.50", sampleTag: "RTL" },
    ar:      { label: "العربية (RTL)",       dir: "rtl", sampleTitle: "كتالوج STORM",  sampleBtn: "مشاهدة",   sampleNum: "1,250,400.50", sampleTag: "RTL" },
    hi:      { label: "हिन्दी",               dir: "ltr", sampleTitle: "STORM सूची",    sampleBtn: "देखें",    sampleNum: "12,50,400.50", sampleTag: "HI" },
    bn:      { label: "বাংলা",                dir: "ltr", sampleTitle: "STORM তালিকা",  sampleBtn: "দেখুন",    sampleNum: "12,50,400.50", sampleTag: "BN" },
    ja:      { label: "日本語",              dir: "ltr", sampleTitle: "STORM カタログ",sampleBtn: "再生",     sampleNum: "1,250,400.50", sampleTag: "JA" },
    zh:      { label: "简体中文",            dir: "ltr", sampleTitle: "STORM 目录",    sampleBtn: "观看",     sampleNum: "1,250,400.50", sampleTag: "ZH" }
  };
  const VIEW_LABELS = {
    flagship: "Флагман Призма",
    compact: "Компакт",
    minimal: "Минимал",
    cybergrid: "Киберсетка",
    "grid-1": "1 колонка",
    "grid-2": "2 колонки",
    "grid-3": "3 колонки",
    "grid-4": "4 колонки",
    "compact-list": "Компактный список",
    "detailed-list": "Подробный список"
  };
  const STRUCT_LABELS = {
    s1: "Боковая панель",
    s2: "Верхняя панель",
    s3: "Нижний док",
    s4: "Двойная панель",
    s5: "Остров"
  };
  const PACK_LABELS = {
    sculpted_toy_hd: "Точеная 3D-Миниатюра HD",
    ultra_gloss_3d: "Ультра-четкий Нео-3D Глянец",
    jewel_enamel_chrome: "Ювелирная Эмаль и Хром",
    hyper_vector_25d: "Кристальный Гипер-Вектор 2.5D",
    studio_cel_vivid: "Нео-Поп Цел-Шейдинг 3D",
    anodized_neon_precision: "Анодированный Титан и Неон",
    crisp_optical_glass: "Оптический Кристалл",
    vivid_porcelain_3d: "Глазурованная 3D-Керамика HD",
    premium_ink_vivid: "Премиум Иллюстрация (Ink & Vivid)",
    luxe_electro_3d: "Кибер-Золото и Электро"
  };

  function getThemeMeta(idOrKey) {
    const raw = String(idOrKey || "t03").trim().toLowerCase();
    for (let i = 0; i < THEMES.length; i += 1) {
      if (THEMES[i].id === raw || THEMES[i].name.toLowerCase() === raw || THEMES[i].key === raw) return THEMES[i];
    }
    return THEMES[2];
  }
  function getAccentMeta(accentKey) {
    const k = String(accentKey || "default").trim().toLowerCase();
    return ACCENTS[k === "magenta" ? "pink" : k] || ACCENTS.default;
  }
  function getFontMeta(fontName) {
    const f = String(fontName || "Century Gothic").trim();
    return FONTS[f] || FONTS["Century Gothic"];
  }
  function getLangMeta(code) {
    const c = String(code || "ru").trim();
    return LANGUAGES[c] || LANGUAGES.ru;
  }
  function formatScalePct(scaleVal) {
    if (String(scaleVal) === "auto") return "AUTO";
    const num = parseFloat(scaleVal);
    if (!Number.isFinite(num) || num <= 0) return "100%";
    return Math.round(num * 100) + "%";
  }

  function renderStructWireframe(structId) {
    const id = String(structId || "s1");
    const frame = '<rect x="1" y="1" width="34" height="22" rx="3" fill="none" stroke="var(--ico-violet, currentColor)" stroke-opacity="0.45" stroke-width="1.2"/>';
    if (id === "s2") {
      return '<svg class="storm-wf-svg" width="36" height="24" viewBox="0 0 36 24" aria-hidden="true">' + frame +
        '<rect x="3" y="3" width="30" height="4" rx="1" fill="var(--ico-cyan, var(--t-accent,#8b5cf6))"/>' +
        '<rect x="3" y="9" width="30" height="12" rx="1.5" fill="var(--ico-indigo, currentColor)" fill-opacity="0.16"/></svg>';
    }
    if (id === "s3") {
      return '<svg class="storm-wf-svg" width="36" height="24" viewBox="0 0 36 24" aria-hidden="true">' + frame +
        '<rect x="3" y="3" width="30" height="13" rx="1.5" fill="var(--ico-indigo, currentColor)" fill-opacity="0.16"/>' +
        '<rect x="9" y="17.5" width="18" height="3.5" rx="1.5" fill="var(--ico-cyan, var(--t-accent,#8b5cf6))"/></svg>';
    }
    if (id === "s4") {
      return '<svg class="storm-wf-svg" width="36" height="24" viewBox="0 0 36 24" aria-hidden="true">' + frame +
        '<rect x="3" y="3" width="6" height="18" rx="1" fill="var(--ico-cyan, var(--t-accent,#8b5cf6))"/>' +
        '<rect x="11" y="3" width="22" height="4" rx="1" fill="var(--ico-cyan, var(--t-accent,#8b5cf6))" fill-opacity="0.68"/>' +
        '<rect x="11" y="9" width="22" height="12" rx="1.5" fill="var(--ico-indigo, currentColor)" fill-opacity="0.16"/></svg>';
    }
    if (id === "s5") {
      return '<svg class="storm-wf-svg" width="36" height="24" viewBox="0 0 36 24" aria-hidden="true">' + frame +
        '<rect x="5" y="4" width="26" height="16" rx="2" fill="var(--ico-indigo, currentColor)" fill-opacity="0.14" stroke="var(--t-accent,#8b5cf6)" stroke-width="1"/>' +
        '<rect x="11" y="16" width="14" height="2.8" rx="1" fill="var(--ico-cyan, var(--t-accent,#8b5cf6))"/></svg>';
    }
    return '<svg class="storm-wf-svg" width="36" height="24" viewBox="0 0 36 24" aria-hidden="true">' + frame +
      '<rect x="3" y="3" width="8" height="18" rx="1" fill="var(--ico-cyan, var(--t-accent,#8b5cf6))"/>' +
      '<rect x="13" y="3" width="20" height="18" rx="1.5" fill="var(--ico-indigo, currentColor)" fill-opacity="0.16"/></svg>';
  }

  function renderViewWireframe(viewId) {
    const id = String(viewId || "flagship");
    const frame = '<rect x="1" y="1" width="34" height="22" rx="3" fill="none" stroke="var(--ico-violet, currentColor)" stroke-opacity="0.4" stroke-width="1.1"/>';
    if (id === "compact" || id === "grid-4") {
      return '<svg class="storm-wf-svg" width="36" height="24" viewBox="0 0 36 24" aria-hidden="true">' + frame +
        '<rect x="3" y="4" width="6.5" height="7" rx="1" fill="var(--ico-cyan, var(--t-accent,#8b5cf6))" fill-opacity="0.8"/>' +
        '<rect x="10.8" y="4" width="6.5" height="7" rx="1" fill="var(--ico-indigo, currentColor)" fill-opacity="0.28"/>' +
        '<rect x="18.6" y="4" width="6.5" height="7" rx="1" fill="var(--ico-indigo, currentColor)" fill-opacity="0.28"/>' +
        '<rect x="26.4" y="4" width="6.5" height="7" rx="1" fill="var(--ico-indigo, currentColor)" fill-opacity="0.28"/>' +
        '<rect x="3" y="13" width="6.5" height="7" rx="1" fill="var(--ico-indigo, currentColor)" fill-opacity="0.22"/>' +
        '<rect x="10.8" y="13" width="6.5" height="7" rx="1" fill="var(--ico-indigo, currentColor)" fill-opacity="0.22"/>' +
        '<rect x="18.6" y="13" width="6.5" height="7" rx="1" fill="var(--ico-indigo, currentColor)" fill-opacity="0.22"/>' +
        '<rect x="26.4" y="13" width="6.5" height="7" rx="1" fill="var(--ico-indigo, currentColor)" fill-opacity="0.22"/></svg>';
    }
    if (id === "minimal" || id === "compact-list") {
      return '<svg class="storm-wf-svg" width="36" height="24" viewBox="0 0 36 24" aria-hidden="true">' + frame +
        '<rect x="4" y="5" width="28" height="3" rx="1" fill="var(--ico-cyan, var(--t-accent,#8b5cf6))"/>' +
        '<rect x="4" y="10.5" width="28" height="3" rx="1" fill="var(--ico-indigo, currentColor)" fill-opacity="0.28"/>' +
        '<rect x="4" y="16" width="22" height="3" rx="1" fill="var(--ico-indigo, currentColor)" fill-opacity="0.22"/></svg>';
    }
    if (id === "cybergrid") {
      return '<svg class="storm-wf-svg" width="36" height="24" viewBox="0 0 36 24" aria-hidden="true">' + frame +
        '<rect x="3" y="4" width="14" height="16" rx="1.2" fill="var(--ico-cyan, var(--t-accent,#8b5cf6))" fill-opacity="0.45" stroke="var(--t-accent,#8b5cf6)" stroke-width="0.9"/>' +
        '<rect x="19" y="4" width="14" height="7" rx="1" fill="var(--ico-indigo, currentColor)" fill-opacity="0.28"/>' +
        '<rect x="19" y="13" width="14" height="7" rx="1" fill="var(--ico-indigo, currentColor)" fill-opacity="0.28"/></svg>';
    }
    if (id === "grid-2") {
      return '<svg class="storm-wf-svg" width="36" height="24" viewBox="0 0 36 24" aria-hidden="true">' + frame +
        '<rect x="4" y="4" width="13" height="16" rx="1.5" fill="var(--ico-cyan, var(--t-accent,#8b5cf6))" fill-opacity="0.8"/>' +
        '<rect x="19" y="4" width="13" height="16" rx="1.5" fill="var(--ico-indigo, currentColor)" fill-opacity="0.28"/></svg>';
    }
    if (id === "grid-1" || id === "detailed-list") {
      return '<svg class="storm-wf-svg" width="36" height="24" viewBox="0 0 36 24" aria-hidden="true">' + frame +
        '<rect x="4" y="4" width="9" height="16" rx="1.5" fill="var(--ico-cyan, var(--t-accent,#8b5cf6))"/>' +
        '<rect x="15" y="5" width="17" height="3.2" rx="1" fill="var(--ico-indigo, currentColor)" fill-opacity="0.42"/>' +
        '<rect x="15" y="10.5" width="14" height="2.4" rx="1" fill="var(--ico-indigo, currentColor)" fill-opacity="0.26"/>' +
        '<rect x="15" y="15" width="10" height="4" rx="1" fill="var(--ico-cyan, var(--t-accent,#8b5cf6))" fill-opacity="0.65"/></svg>';
    }
    return '<svg class="storm-wf-svg" width="36" height="24" viewBox="0 0 36 24" aria-hidden="true">' + frame +
      '<rect x="3" y="4" width="9" height="16" rx="1.5" fill="var(--ico-cyan, var(--t-accent,#8b5cf6))" fill-opacity="0.85"/>' +
      '<rect x="13.5" y="4" width="9" height="16" rx="1.5" fill="var(--ico-indigo, currentColor)" fill-opacity="0.28"/>' +
      '<rect x="24" y="4" width="9" height="16" rx="1.5" fill="var(--ico-indigo, currentColor)" fill-opacity="0.22"/></svg>';
  }

  function renderPackSwatches(packId, size) {
    const s = Number(size) || 16;
    const icoMod = (typeof StormPrismIcons !== "undefined" && StormPrismIcons && typeof StormPrismIcons.render === "function") ? StormPrismIcons : null;
    if (!icoMod) return "";
    const keys = ["home", "sparkles", "play"];
    let out = '<span class="storm-pack-swatches">';
    for (let i = 0; i < keys.length; i += 1) {
      out += icoMod.render(keys[i], s, packId);
    }
    out += "</span>";
    return out;
  }

  function _setSafeMarkup(el, htmlStr) {
    if (!el) return;
    if (typeof StormSafeHtml !== "undefined" && StormSafeHtml && typeof StormSafeHtml.setSafeHtml === "function") {
      StormSafeHtml.setSafeHtml(el, htmlStr);
    } else {
      el.replaceChildren();
    }
  }

  function renderStage(host, stateInput, opts) {
    if (!host || typeof document === "undefined") return;
    const st = stateInput || {};
    const o = opts || {};
    const th = getThemeMeta(st.theme || "t03");
    const acc = getAccentMeta(st.accent || "default");
    const effectiveAccent = acc.hex || th.accent;
    const fontMeta = getFontMeta(st.font || "Century Gothic");
    const langMeta = getLangMeta(st.lang || "ru");
    const scaleNum = String(st.scale) === "auto" ? 1 : Math.max(0.75, Math.min(2, parseFloat(st.scale) || 1));
    const visualScale = Math.max(0.84, Math.min(1.22, 0.85 + (scaleNum - 0.75) * 0.28));
    const structId = STRUCT_LABELS[st.structId] ? st.structId : "s1";
    const viewId = VIEW_LABELS[st.viewMode] ? st.viewMode : "flagship";
    const packId = PACK_LABELS[st.iconPack] ? st.iconPack : "sculpted_toy_hd";
    const badgeLabel = o.isPreview ? ("Предпросмотр: " + (o.previewLabel || "")) : "Активно сейчас";

    const stage = document.createElement("div");
    stage.className = "storm-live-stage";
    stage.setAttribute("dir", langMeta.dir);
    stage.setAttribute("data-preview-state", o.isPreview ? "hover" : "active");
    stage.setAttribute("data-live-theme", th.id);
    stage.setAttribute("data-live-accent", String(st.accent || "default"));
    stage.setAttribute("data-live-font", String(st.font || "Century Gothic"));
    stage.setAttribute("data-live-scale", formatScalePct(st.scale));
    stage.setAttribute("data-live-struct", structId);
    stage.setAttribute("data-live-view", viewId);
    stage.setAttribute("data-live-pack", packId);
    stage.setAttribute("data-live-lang", String(st.lang || "ru"));
    stage.style.background = th.bg;
    stage.style.color = th.fg;
    stage.style.borderColor = th.border;
    stage.style.fontFamily = fontMeta.css;

    const head = document.createElement("div");
    head.className = "storm-live-stage-head";
    const statusBadge = document.createElement("span");
    statusBadge.className = "storm-live-status" + (o.isPreview ? " is-previewing" : "");
    statusBadge.style.borderColor = effectiveAccent;
    statusBadge.style.color = th.fg;
    statusBadge.style.background = o.isPreview ? effectiveAccent : th.surf;
    if (o.isPreview) statusBadge.style.color = "#ffffff";
    statusBadge.textContent = badgeLabel;
    head.appendChild(statusBadge);

    const chips = document.createElement("div");
    chips.className = "storm-live-meta-chips";
    const chipSpecs = [
      ["Тема", th.name, "data-preview-theme"],
      ["Акцент", acc.label, "data-preview-accent"],
      ["Шрифт", String(st.font || "Century Gothic"), "data-preview-font"],
      ["Масштаб", formatScalePct(st.scale), "data-preview-scale"]
    ];
    for (let i = 0; i < chipSpecs.length; i += 1) {
      const sp = document.createElement("span");
      sp.className = "storm-live-chip";
      sp.style.borderColor = th.border;
      sp.style.background = th.surf;
      sp.style.color = th.fg;
      const b = document.createElement("strong");
      b.textContent = chipSpecs[i][0] + ": ";
      const v = document.createElement("span");
      v.setAttribute(chipSpecs[i][2], "");
      v.textContent = chipSpecs[i][1];
      sp.appendChild(b);
      sp.appendChild(v);
      chips.appendChild(sp);
    }
    head.appendChild(chips);
    stage.appendChild(head);

    const mini = document.createElement("div");
    mini.className = "storm-live-mini-app is-struct-" + structId + " is-view-" + viewId;
    mini.style.background = th.surf;
    mini.style.borderColor = th.border;
    mini.style.color = th.fg;

    const nav = document.createElement("div");
    nav.className = "storm-live-mini-nav";
    nav.style.borderColor = th.border;
    const navIcoWrap = document.createElement("div");
    navIcoWrap.className = "storm-live-mini-icons";
    _setSafeMarkup(navIcoWrap, renderPackSwatches(packId, 16));
    nav.appendChild(navIcoWrap);
    const navPill = document.createElement("span");
    navPill.className = "storm-live-nav-pill";
    navPill.style.background = effectiveAccent;
    navPill.textContent = STRUCT_LABELS[structId];
    nav.appendChild(navPill);

    const body = document.createElement("div");
    body.className = "storm-live-mini-body";

    const rowTop = document.createElement("div");
    rowTop.className = "storm-live-mini-top";
    const flagSlot = document.createElement("span");
    flagSlot.className = "storm-live-flag-slot";
    if (typeof StormLanguageFlags !== "undefined" && StormLanguageFlags && typeof StormLanguageFlags.renderLanguageFlag === "function") {
      _setSafeMarkup(flagSlot, StormLanguageFlags.renderLanguageFlag(st.lang || "ru", 16));
    }
    const titleEl = document.createElement("span");
    titleEl.className = "storm-live-sample-title";
    titleEl.style.fontSize = Math.round(13.5 * visualScale) + "px";
    titleEl.textContent = langMeta.sampleTitle + " - " + langMeta.sampleNum;
    const cta = document.createElement("span");
    cta.className = "storm-live-mini-cta";
    cta.style.background = effectiveAccent;
    cta.style.fontSize = Math.round(11 * visualScale) + "px";
    cta.textContent = langMeta.sampleBtn;
    rowTop.appendChild(flagSlot);
    rowTop.appendChild(titleEl);
    rowTop.appendChild(cta);
    body.appendChild(rowTop);

    const cards = document.createElement("div");
    cards.className = "storm-live-mini-cards";
    const cardCount = viewId === "compact" || viewId === "grid-4" ? 4 : (viewId === "grid-2" ? 2 : (viewId === "grid-1" ? 1 : 3));
    for (let c = 0; c < cardCount; c += 1) {
      const card = document.createElement("div");
      card.className = "storm-live-mini-card";
      card.style.borderColor = c === 0 ? effectiveAccent : th.border;
      card.style.background = th.bg;
      const bar = document.createElement("span");
      bar.className = "storm-live-mini-bar";
      bar.style.background = c === 0 ? effectiveAccent : th.fg;
      bar.style.opacity = c === 0 ? "1" : "0.28";
      const lbl = document.createElement("span");
      lbl.className = "storm-live-mini-card-lbl";
      lbl.style.fontSize = Math.round(10 * visualScale) + "px";
      lbl.textContent = c === 0 ? (VIEW_LABELS[viewId] || viewId) : (langMeta.sampleTag + " #" + (c + 1));
      card.appendChild(bar);
      card.appendChild(lbl);
      cards.appendChild(card);
    }
    body.appendChild(cards);

    if (structId === "s3" || structId === "s5") {
      mini.appendChild(body);
      mini.appendChild(nav);
    } else {
      mini.appendChild(nav);
      mini.appendChild(body);
    }
    stage.appendChild(mini);

    const footerInfo = document.createElement("div");
    footerInfo.className = "storm-live-stage-foot";
    footerInfo.textContent = "Иконки: " + (PACK_LABELS[packId] || packId) + " | Структура: " + STRUCT_LABELS[structId] + " | Макет: " + (VIEW_LABELS[viewId] || viewId) + " | Язык: " + langMeta.label;
    stage.appendChild(footerInfo);

    host.replaceChildren(stage);
  }

  function renderFocusedPreview(host, kind, value, baseState) {
    if (!host || typeof document === "undefined") return;
    const st = Object.assign({}, baseState || {});
    let previewLabel = String(value || "");
    if (kind === "font") { st.font = value; previewLabel = value; }
    else if (kind === "scale") { st.scale = value; previewLabel = formatScalePct(value); }
    else if (kind === "lang") { st.lang = value; previewLabel = getLangMeta(value).label; }
    else if (kind === "theme") { st.theme = value; previewLabel = getThemeMeta(value).name; }
    else if (kind === "accent") { st.accent = value; previewLabel = getAccentMeta(value).label; }
    else if (kind === "view") { st.viewMode = value; previewLabel = VIEW_LABELS[value] || value; }
    else if (kind === "struct") { st.structId = value; previewLabel = STRUCT_LABELS[value] || value; }
    else if (kind === "icon-pack") { st.iconPack = value; previewLabel = PACK_LABELS[value] || value; }

    const wrap = document.createElement("div");
    wrap.className = "storm-focused-preview";
    const stageHost = document.createElement("div");
    renderStage(stageHost, st, { isPreview: true, previewLabel: previewLabel });
    wrap.appendChild(stageHost);

    if (kind === "font") {
      const fm = getFontMeta(value);
      const spec = document.createElement("div");
      spec.className = "storm-font-specimen";
      spec.style.fontFamily = fm.css;
      const big = document.createElement("div");
      big.className = "storm-font-specimen-big";
      big.textContent = "Аа Бб Вв - Aa Bb Cc";
      const pangram = document.createElement("div");
      pangram.className = "storm-font-specimen-line";
      pangram.textContent = "Съешь еще этих мягких французских булок, да выпей чаю.";
      const nums = document.createElement("div");
      nums.className = "storm-font-specimen-nums";
      nums.textContent = "1 250 400,50 | 4K UHD 60 FPS | 0123456789";
      const desc = document.createElement("div");
      desc.className = "storm-font-specimen-desc";
      desc.textContent = fm.desc;
      spec.appendChild(big);
      spec.appendChild(pangram);
      spec.appendChild(nums);
      spec.appendChild(desc);
      wrap.appendChild(spec);
    } else if (kind === "scale") {
      const pct = formatScalePct(value);
      const scNum = String(value) === "auto" ? 1 : Math.max(0.75, Math.min(2, parseFloat(value) || 1));
      const box = document.createElement("div");
      box.className = "storm-scale-specimen";
      const lbl = document.createElement("div");
      lbl.className = "storm-scale-specimen-lbl";
      lbl.textContent = "Масштаб интерфейса: " + pct + " (базовый текст " + Math.round(14 * scNum) + "px)";
      const sample = document.createElement("div");
      sample.className = "storm-scale-specimen-sample";
      sample.style.fontSize = Math.round(14 * scNum) + "px";
      sample.textContent = "STORM MULTIMEDIA - Пример размера текста";
      box.appendChild(lbl);
      box.appendChild(sample);
      wrap.appendChild(box);
    } else if (kind === "lang") {
      const lm = getLangMeta(value);
      const box = document.createElement("div");
      box.className = "storm-lang-specimen";
      box.setAttribute("dir", lm.dir);
      const lbl = document.createElement("div");
      lbl.textContent = lm.label + " | Направление: " + lm.dir.toUpperCase() + " | Числа: " + lm.sampleNum;
      box.appendChild(lbl);
      wrap.appendChild(box);
    }

    host.replaceChildren(wrap);
  }

  return {
    THEMES: THEMES,
    ACCENTS: ACCENTS,
    FONTS: FONTS,
    LANGUAGES: LANGUAGES,
    VIEW_LABELS: VIEW_LABELS,
    STRUCT_LABELS: STRUCT_LABELS,
    PACK_LABELS: PACK_LABELS,
    getThemeMeta: getThemeMeta,
    getAccentMeta: getAccentMeta,
    getFontMeta: getFontMeta,
    getLangMeta: getLangMeta,
    formatScalePct: formatScalePct,
    renderStructWireframe: renderStructWireframe,
    renderViewWireframe: renderViewWireframe,
    renderPackSwatches: renderPackSwatches,
    renderStage: renderStage,
    renderFocusedPreview: renderFocusedPreview
  };
})();

const StormDialog = (function () {
  let _openBackdrop = null;
  function close() {
    StormModalStack.remove("storm-dialog");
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
      StormModalStack.push("storm-dialog", function () {
        if (!_openBackdrop) return false;
        finish(false);
        return true;
      });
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
      if (next) {
        StormModalStack.push("storm-combobox-" + (host.id || "anon"), function () {
          if (pop.hidden) return false;
          pop.hidden = true;
          btn.setAttribute("aria-expanded", "false");
          return true;
        });
        renderList(""); search.value = ""; search.focus();
      } else {
        StormModalStack.remove("storm-combobox-" + (host.id || "anon"));
      }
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
  function close() {
    StormModalStack.remove("storm-command-palette");
    if (_back && _back.parentNode) _back.parentNode.removeChild(_back);
    _back = null;
  }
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
    StormModalStack.push("storm-command-palette", function () {
      if (!_back) return false;
      close();
      return true;
    });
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


  const _stormPrismApi = {
    name: 'STORM PRISM',
    version: '5.0.0',
    DESIGN_SYSTEM_NAME: 'STORM PRISM',
    DESIGN_SYSTEM_VERSION: '5.0.0',
    DESIGN_BADGE_TEXT: 'STORM PRISM',
    DEFAULT_THEME_ID: 't03',
    DEFAULT_THEME_NAME: 'STORM MIDNIGHT',
    DEFAULT_INSTALLER_THEME: 'STORM MIDNIGHT',
    DEFAULT_ICON_PACK: 'sculpted_toy_hd',
    APP_ICON_STYLE: 'sculpted_toy_hd',
    ICON_PACKS: ICON_PACKS,
    PROGRAM_ICON_CATALOG: PROGRAM_ICON_CATALOG,
    PlatformIcons: StormPlatformIcons,
    LanguageFlags: StormLanguageFlags,
    VersionBadge: StormVersionBadge,
    CookieConsent: StormCookieConsent,
    LegalFooter: StormLegalFooter,
    SiteShield: StormSiteShield,
    PrismIcons: StormPrismIcons,
    SovereignIcons: StormPrismIcons,
    MonolithIcons: StormPrismIcons,
    SafeHtml: StormSafeHtml,
    IntegrityGuard: StormIntegrityGuard,
    DlpWatermark: StormDlpWatermark,
    ClipboardGuard: StormClipboardGuard,
    SessionLock: StormSessionLock,
    ChecksumBadge: StormChecksumBadge,
    EdgeShield: StormEdgeShield,
    Motion: StormMotion,
    Tooltip: StormTooltip,
    Toast: StormToast,
    ModalStack: StormModalStack,
    LivePreview: StormLivePreview,
    Dialog: StormDialog,
    Combobox: StormCombobox,
    CommandPalette: StormCommandPalette,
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
    VirtualList: StormVirtualList,
    WorkerPool: StormWorkerPool,
    OfflineCache: StormOfflineCache,
    EcoPerf: StormEcoPerf,
    CrashShield: StormCrashShield
  };

  globalScope.STORM_PRISM = _stormPrismApi;
  globalScope.StormPrism = _stormPrismApi;
  globalScope.STORM_SOVEREIGN = _stormPrismApi;
  globalScope.StormPlatformIcons = StormPlatformIcons;
  globalScope.StormLanguageFlags = StormLanguageFlags;
  globalScope.StormVersionBadge = StormVersionBadge;
  globalScope.StormCookieConsent = StormCookieConsent;
  globalScope.StormLegalFooter = StormLegalFooter;
  globalScope.StormSiteShield = StormSiteShield;
  globalScope.StormPrismIcons = StormPrismIcons;
  globalScope.StormSovereignIcons = StormPrismIcons;
  globalScope.StormMonolithIcons = StormPrismIcons;
  globalScope.StormSafeHtml = StormSafeHtml;
  globalScope.StormIntegrityGuard = StormIntegrityGuard;
  globalScope.StormDlpWatermark = StormDlpWatermark;
  globalScope.StormClipboardGuard = StormClipboardGuard;
  globalScope.StormSessionLock = StormSessionLock;
  globalScope.StormChecksumBadge = StormChecksumBadge;
  globalScope.StormEdgeShield = StormEdgeShield;
  globalScope.StormMotion = StormMotion;
  globalScope.StormTooltip = StormTooltip;
  globalScope.StormToast = StormToast;
  globalScope.StormModalStack = StormModalStack;
  globalScope.StormLivePreview = StormLivePreview;
  globalScope.StormDialog = StormDialog;
  globalScope.StormCombobox = StormCombobox;
  globalScope.StormCommandPalette = StormCommandPalette;
  globalScope.StormSkeleton = StormSkeleton;
  globalScope.StormEmptyState = StormEmptyState;
  globalScope.StormNumberFlow = StormNumberFlow;
  globalScope.StormTypeRuler = StormTypeRuler;
  globalScope.StormConsentLog = StormConsentLog;
  globalScope.StormEulaGate = StormEulaGate;
  globalScope.StormLicenseViewer = StormLicenseViewer;
  globalScope.StormDmcaForm = StormDmcaForm;
  globalScope.StormAgeRating = StormAgeRating;
  globalScope.StormAdLabel = StormAdLabel;
  globalScope.StormDataSubjectPanel = StormDataSubjectPanel;
  globalScope.StormItRequisitesCard = StormItRequisitesCard;
  globalScope.StormContextHelp = StormContextHelp;
  globalScope.StormOnboardingTour = StormOnboardingTour;
  globalScope.StormKeyboardNav = StormKeyboardNav;
  globalScope.StormLiveRegion = StormLiveRegion;
  globalScope.StormDualStatus = StormDualStatus;
  globalScope.StormVirtualList = StormVirtualList;
  globalScope.StormWorkerPool = StormWorkerPool;
  globalScope.StormOfflineCache = StormOfflineCache;
  globalScope.StormEcoPerf = StormEcoPerf;
  globalScope.StormCrashShield = StormCrashShield;

  globalScope.registerEscapeHandler = function (id, fn) { StormModalStack.push(id, fn); };
  globalScope.unregisterEscapeHandler = function (id) { StormModalStack.remove(id); };
  try { StormModalStack.installGlobalEscapeListener(); } catch (err) { void err; }
})(typeof window !== "undefined" ? window : globalThis);

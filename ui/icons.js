//! STORM PRISM (5.0.0) 10-pack crisp unboxed (sculpted_toy_hd default) semantic 32x32 vector SVG icons for STORM SWITCH BOX 11.0.0 (Law 61 / Law 89).
// Zero feGaussianBlur, zero backing tiles, unique per-instance gradient IDs via StormPrismIcons.
window.StormIcons = (function () {
  "use strict";

  const PACKS = [
    { id: "sculpted_toy_hd", label: "1. Точеная 3D-Миниатюра HD" },
    { id: "ultra_gloss_3d", label: "2. Ультра-четкий Нео-3D Глянец" },
    { id: "jewel_enamel_chrome", label: "3. Ювелирная Эмаль и Хром" },
    { id: "hyper_vector_25d", label: "4. Кристальный Гипер-Вектор 2.5D" },
    { id: "studio_cel_vivid", label: "5. Нео-Поп Цел-Шейдинг 3D" },
    { id: "anodized_neon_precision", label: "6. Анодированный Титан и Неон" },
    { id: "crisp_optical_glass", label: "7. Оптический Кристалл" },
    { id: "vivid_porcelain_3d", label: "8. Глазурованная 3D-Керамика HD" },
    { id: "premium_ink_vivid", label: "9. Премиум Иллюстрация (Ink & Vivid)" },
    { id: "luxe_electro_3d", label: "10. Кибер-Золото и Электро" }
  ];

  // Map ALL app icon keys to canonical 10-pack STORM PRISM StormPrismIcons (54 catalog icons, sculpted_toy_hd default)
  const PRISM_KEY_MAP = {
    update: "sync",
    unpack: "archive",
    pack: "installer",
    convert: "convert",
    multi: "layers",
    homebrew: "emulator",
    verify: "shield",
    guide: "reader",
    library: "database",
    catalog: "catalog",
    history: "chart",
    settings: "settings",
    tools: "sparkles",
    palette: "palette",
    sliders: "settings",
    database: "database",
    info: "minerva",
    languages: "vpn",
    zoom_in: "search",
    moon_star: "sparkles",
    droplet: "palette",
    type: "reader",
    monitor: "remote",
    cpu: "cpu",
    activity: "chart",
    timer: "chart",
    download_cloud: "cloud",
    lock: "lock",
    unlock: "keys",
    shield_check: "shield",
    layers: "layers",
    layout: "home",
    command: "terminal",
    spark: "sparkles",
    eye: "search",
    add_file: "add_file",
    add_folder: "folder",
    play: "play",
    pause: "pause",
    stop: "stop",
    columns: "columns",
    collapse: "collapse",
    search: "search",
    trash: "trash",
    folder: "folder",
    refresh: "sync",
    rutracker: "torrent",
    inspector: "search",
    studio: "palette",
    sender: "launcher",
    auditor: "chart",
    multicart: "emulator",
    key: "keys",
    globe: "vpn",
    wrench: "settings",
    download: "download",
    upload: "cloud",
    bell: "bell",
    logs: "terminal",
    "3ds_guide": "ds_guide",
    errors: "errors",
    image: "image",
    watch: "watch",
    bolt: "minerva",
    chip: "cpu",
    retry: "sync",
    burger: "burger",
    check: "check",
    close: "close",
    copy: "copy",
    paste: "paste",
    external: "external",
    qr: "qr",
    plus: "plus",
    minus: "minus",
    tray: "tray",
    keyboard: "keyboard",
    audio: "music",
    add_files: "add_file"
  };
  let _activePack = "sculpted_toy_hd";

  const MAP = {
    // Sidebar Operations (100% unique geometry + 2-3 var(--ico-*) stops per icon)
    update: '<svg class="s-ico" viewBox="0 0 24 24" fill="none" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="12" cy="12" r="9.2" fill="var(--ico-cyan)" fill-opacity="0.16" stroke="none"/><path d="M20.5 11.5a8.5 8.5 0 0 0-14.9-5.6L3.2 8.2" stroke="var(--ico-cyan)"/><path d="M3.2 3.4v4.8h4.8" stroke="var(--ico-sky)"/><path d="M3.5 12.5a8.5 8.5 0 0 0 14.9 5.6l2.4-2.3" stroke="var(--ico-teal)"/><path d="M16 15.8h4.8v4.8" stroke="var(--ico-emerald)"/></svg>',
    unpack: '<svg class="s-ico" viewBox="0 0 24 24" fill="none" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M20.6 7.8a2 2 0 0 0-1-1.7l-6.6-3.8a2 2 0 0 0-2 0L4.4 6.1a2 2 0 0 0-1 1.7v8.4a2 2 0 0 0 1 1.7l6.6 3.8a2 2 0 0 0 2 0l6.6-3.8a2 2 0 0 0 1-1.7Z" fill="var(--ico-sky)" fill-opacity="0.22" stroke="var(--ico-sky)"/><path d="m3.7 7.1 8.3 4.8 8.3-4.8" stroke="var(--ico-cyan)"/><path d="M12 21.6V12" stroke="var(--ico-indigo)"/><path d="m9.2 14.8 2.8 2.9 2.8-2.9" stroke="var(--ico-amber)"/></svg>',
    pack: '<svg class="s-ico" viewBox="0 0 24 24" fill="none" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M20.8 16.1V7.9a2 2 0 0 0-1-1.7l-6.8-3.9a2 2 0 0 0-2 0L4.2 6.2a2 2 0 0 0-1 1.7v8.2a2 2 0 0 0 1 1.7l6.8 3.9a2 2 0 0 0 2 0l6.8-3.9a2 2 0 0 0 1-1.7Z" fill="var(--ico-emerald)" fill-opacity="0.22" stroke="var(--ico-emerald)"/><path d="m7.6 4.3 4.4 2.6 4.4-2.6" stroke="var(--ico-lime)"/><path d="m3.5 7 8.5 5 8.5-5" stroke="var(--ico-teal)"/><path d="M12 21.8V12" stroke="var(--ico-amber)"/></svg>',
    convert: '<svg class="s-ico" viewBox="0 0 24 24" fill="none" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="3" y="5.5" width="18" height="13" rx="2.5" fill="var(--ico-amber)" fill-opacity="0.18" stroke="none"/><path d="m15.8 3.2 4 3.8-4 3.8" stroke="var(--ico-amber)"/><path d="M19.8 7H4.2" stroke="var(--ico-orange)"/><path d="m8.2 20.8-4-3.8 4-3.8" stroke="var(--ico-cyan)"/><path d="M4.2 17h15.6" stroke="var(--ico-sky)"/></svg>',
    multi: '<svg class="s-ico" viewBox="0 0 24 24" fill="none" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="3" y="3" width="8.5" height="8.5" rx="1.8" fill="var(--ico-violet)" fill-opacity="0.24" stroke="var(--ico-violet)"/><rect x="12.5" y="12.5" width="8.5" height="8.5" rx="1.8" fill="var(--ico-cyan)" fill-opacity="0.24" stroke="var(--ico-cyan)"/><path d="M14 5.5h5.5M16.75 2.75v5.5" stroke="var(--ico-amber)"/><path d="M4.5 16.75h5.5M7.25 14v5.5" stroke="var(--ico-emerald)"/></svg>',
    homebrew: '<svg class="s-ico" viewBox="0 0 24 24" fill="none" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="3" y="3" width="7" height="7" rx="1.6" fill="var(--ico-pink)" fill-opacity="0.24" stroke="var(--ico-pink)"/><rect x="14" y="3" width="7" height="7" rx="1.6" fill="var(--ico-violet)" fill-opacity="0.22" stroke="var(--ico-violet)"/><rect x="3" y="14" width="7" height="7" rx="1.6" fill="var(--ico-sky)" fill-opacity="0.22" stroke="var(--ico-sky)"/><path d="M17.5 13.8v7.4M13.8 17.5h7.4" stroke="var(--ico-amber)"/></svg>',
    verify: '<svg class="s-ico" viewBox="0 0 24 24" fill="none" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M12 2.5 19.8 7v10L12 21.5 4.2 17V7L12 2.5Z" fill="var(--ico-teal)" fill-opacity="0.22" stroke="var(--ico-teal)"/><path d="m8.8 12.2 2.2 2.3 4.4-4.7" stroke="var(--ico-emerald)"/></svg>',

    // Sidebar Workspace
    guide: '<svg class="s-ico" viewBox="0 0 24 24" fill="none" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="12" cy="12" r="9.5" fill="var(--ico-amber)" fill-opacity="0.20" stroke="var(--ico-amber)"/><path d="M9.2 9.1a2.9 2.9 0 0 1 5.6 1c0 1.9-2.8 2.8-2.8 2.8" stroke="var(--ico-orange)"/><circle cx="12" cy="17.1" r="0.9" fill="var(--ico-sky)" stroke="none"/></svg>',
    library: '<svg class="s-ico" viewBox="0 0 24 24" fill="none" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M6.5 2.5H20v19H6.5A2.5 2.5 0 0 1 4 19V5a2.5 2.5 0 0 1 2.5-2.5Z" fill="var(--ico-indigo)" fill-opacity="0.24" stroke="var(--ico-indigo)"/><path d="M4 19a2.5 2.5 0 0 1 2.5-2.5H20" stroke="var(--ico-cyan)"/><path d="M9 7.5h7M9 11.2h5" stroke="var(--ico-amber)"/></svg>',
    catalog: '<svg class="s-ico" viewBox="0 0 24 24" fill="none" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="3" y="4" width="18" height="16" rx="2.2" fill="var(--ico-cyan)" fill-opacity="0.20" stroke="var(--ico-cyan)"/><path d="M7.2 8.4h9.6" stroke="var(--ico-violet)"/><path d="M7.2 12.2h9.6" stroke="var(--ico-sky)"/><path d="M7.2 16h5.8" stroke="var(--ico-emerald)"/></svg>',
    history: '<svg class="s-ico" viewBox="0 0 24 24" fill="none" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="12" cy="12" r="9.2" fill="var(--ico-orange)" fill-opacity="0.20" stroke="var(--ico-orange)"/><path d="M12 6.8V12l3.4 2.6" stroke="var(--ico-amber)"/><circle cx="12" cy="12" r="1.2" fill="var(--ico-sky)" stroke="none"/></svg>',
    settings: '<svg class="s-ico" viewBox="0 0 24 24" fill="none" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9c.26.6.84 1 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1Z" fill="var(--ico-lime)" fill-opacity="0.18" stroke="var(--ico-lime)"/><circle cx="12" cy="12" r="3.2" fill="var(--ico-amber)" fill-opacity="0.30" stroke="var(--ico-amber)"/></svg>',
    tools: '<svg class="s-ico" viewBox="0 0 24 24" fill="none" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="3" y="8" width="18" height="12" rx="2.2" fill="var(--ico-violet)" fill-opacity="0.22" stroke="var(--ico-violet)"/><path d="M8.5 8V5.8A1.8 1.8 0 0 1 10.3 4h3.4a1.8 1.8 0 0 1 1.8 1.8V8" stroke="var(--ico-amber)"/><path d="M3 13h18" stroke="var(--ico-cyan)"/><rect x="10.2" y="11.2" width="3.6" height="3.6" rx="0.8" fill="var(--ico-amber)" stroke="none"/></svg>',

    // Shared Law-61 Canonical Icons (1-to-1 mapped, distinct multi-color SVGs)
    palette: '<svg class="s-ico" viewBox="0 0 24 24" fill="none" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M12 2.4C6.6 2.4 2.4 6.6 2.4 12s4.2 9.6 9.6 9.6c.9 0 1.6-.7 1.6-1.6 0-.4-.2-.8-.4-1.1-.3-.3-.4-.6-.4-1.1 0-.9.7-1.6 1.6-1.6h1.9c2.9 0 5.3-2.4 5.3-5.3C21.6 6.1 17.3 2.4 12 2.4Z" fill="var(--ico-pink)" fill-opacity="0.20" stroke="var(--ico-pink)"/><circle cx="8" cy="12.4" r="1.2" fill="var(--ico-amber)" stroke="none"/><circle cx="9.6" cy="7.8" r="1.2" fill="var(--ico-sky)" stroke="none"/><circle cx="14.4" cy="7.4" r="1.2" fill="var(--ico-emerald)" stroke="none"/><circle cx="17.2" cy="11.2" r="1.2" fill="var(--ico-violet)" stroke="none"/></svg>',
    sliders: '<svg class="s-ico" viewBox="0 0 24 24" fill="none" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M21 5h-7M9.5 5H3" stroke="var(--ico-indigo)"/><path d="M21 12h-9M7.5 12H3" stroke="var(--ico-cyan)"/><path d="M21 19h-5M11.5 19H3" stroke="var(--ico-violet)"/><circle cx="11.8" cy="5" r="2.1" fill="var(--ico-amber)" fill-opacity="0.32" stroke="var(--ico-amber)"/><circle cx="9.8" cy="12" r="2.1" fill="var(--ico-emerald)" fill-opacity="0.32" stroke="var(--ico-emerald)"/><circle cx="13.8" cy="19" r="2.1" fill="var(--ico-pink)" fill-opacity="0.32" stroke="var(--ico-pink)"/></svg>',
    database: '<svg class="s-ico" viewBox="0 0 24 24" fill="none" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><ellipse cx="12" cy="5.2" rx="8.5" ry="2.8" fill="var(--ico-amber)" fill-opacity="0.26" stroke="var(--ico-amber)"/><path d="M3.5 5.2v13.6c0 1.6 3.8 2.8 8.5 2.8s8.5-1.2 8.5-2.8V5.2" stroke="var(--ico-orange)"/><path d="M3.5 12c0 1.6 3.8 2.8 8.5 2.8s8.5-1.2 8.5-2.8" stroke="var(--ico-cyan)"/></svg>',
    info: '<svg class="s-ico" viewBox="0 0 24 24" fill="none" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="12" cy="12" r="9.4" fill="var(--ico-sky)" fill-opacity="0.22" stroke="var(--ico-sky)"/><path d="M12 16.2v-4.4" stroke="var(--ico-indigo)"/><circle cx="12" cy="8.2" r="1" fill="var(--ico-amber)" stroke="none"/></svg>',
    languages: '<svg class="s-ico" viewBox="0 0 24 24" fill="none" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M2.5 5.5h11.2M7.6 2.8v2.7M4.5 13.8l5.6-5.8 1.6-2.5M5.2 8.2l5.6 5.6" stroke="var(--ico-teal)"/><path d="m21.5 21.2-4.6-9.4-4.6 9.4M14 17.8h5.8" stroke="var(--ico-amber)"/></svg>',
    zoom_in: '<svg class="s-ico" viewBox="0 0 24 24" fill="none" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="10.8" cy="10.8" r="7.6" fill="var(--ico-cyan)" fill-opacity="0.22" stroke="var(--ico-cyan)"/><path d="m20.8 20.8-4.3-4.3" stroke="var(--ico-indigo)"/><path d="M10.8 7.8v6M7.8 10.8h6" stroke="var(--ico-emerald)"/></svg>',
    moon_star: '<svg class="s-ico" viewBox="0 0 24 24" fill="none" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M12.2 3.2a6.4 6.4 0 0 0 8.6 8.6 8.8 8.8 0 1 1-8.6-8.6Z" fill="var(--ico-violet)" fill-opacity="0.24" stroke="var(--ico-violet)"/><path d="M18.6 3v3.8M20.5 4.9h-3.8" stroke="var(--ico-amber)"/></svg>',
    droplet: '<svg class="s-ico" viewBox="0 0 24 24" fill="none" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M12 21.6a6.8 6.8 0 0 0 6.8-6.8c0-2-1-3.9-2.8-5.6-1.7-1.6-3.4-3.9-4-6.4-.6 2.5-2.3 4.8-4 6.4-1.8 1.7-2.8 3.6-2.8 5.6A6.8 6.8 0 0 0 12 21.6Z" fill="var(--ico-cyan)" fill-opacity="0.24" stroke="var(--ico-cyan)"/><path d="M9.4 15.2a2.6 2.6 0 0 0 2.6 2.6" stroke="var(--ico-sky)"/></svg>',
    type: '<svg class="s-ico" viewBox="0 0 24 24" fill="none" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M4.2 7.2V4.2h15.6v3" stroke="var(--ico-orange)"/><path d="M12 4.2v15.6" stroke="var(--ico-amber)"/><path d="M8.8 19.8h6.4" stroke="var(--ico-sky)"/></svg>',
    monitor: '<svg class="s-ico" viewBox="0 0 24 24" fill="none" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="2.5" y="3.2" width="19" height="13.4" rx="2.2" fill="var(--ico-sky)" fill-opacity="0.22" stroke="var(--ico-sky)"/><path d="M8.4 20.8h7.2M12 16.6v4.2" stroke="var(--ico-indigo)"/><path d="M6.5 9.8h11" stroke="var(--ico-cyan)"/></svg>',
    cpu: '<svg class="s-ico" viewBox="0 0 24 24" fill="none" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="5" y="5" width="14" height="14" rx="2.2" fill="var(--ico-emerald)" fill-opacity="0.22" stroke="var(--ico-emerald)"/><rect x="9" y="9" width="6" height="6" rx="1" fill="var(--ico-cyan)" fill-opacity="0.34" stroke="var(--ico-cyan)"/><path d="M9 2v3M15 2v3M9 19v3M15 19v3M19 9h3M19 15h3M2 9h3M2 15h3" stroke="var(--ico-amber)"/></svg>',
    activity: '<svg class="s-ico" viewBox="0 0 24 24" fill="none" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M2.4 12.2h3.8l2.8-8.2 5.4 16 3-7.8h4.2" stroke="var(--ico-lime)"/><circle cx="9" cy="4" r="1.4" fill="var(--ico-cyan)" stroke="none"/><circle cx="14.4" cy="20" r="1.4" fill="var(--ico-amber)" stroke="none"/></svg>',
    timer: '<svg class="s-ico" viewBox="0 0 24 24" fill="none" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="12" cy="13.8" r="7.6" fill="var(--ico-amber)" fill-opacity="0.22" stroke="var(--ico-amber)"/><path d="M9.6 2.5h4.8" stroke="var(--ico-orange)"/><path d="M12 13.8 15.2 10.6" stroke="var(--ico-cyan)"/></svg>',
    download_cloud: '<svg class="s-ico" viewBox="0 0 24 24" fill="none" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M5.6 15.4a4.4 4.4 0 0 1 .4-8.7 5.8 5.8 0 0 1 11.2 1.2h.8a3.8 3.8 0 0 1 1 7.4" fill="var(--ico-cyan)" fill-opacity="0.22" stroke="var(--ico-cyan)"/><path d="M12 11.4v9.4" stroke="var(--ico-emerald)"/><path d="m8.6 17.6 3.4 3.4 3.4-3.4" stroke="var(--ico-emerald)"/></svg>',
    lock: '<svg class="s-ico" viewBox="0 0 24 24" fill="none" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="4" y="10.8" width="16" height="10.4" rx="2.2" fill="var(--ico-rose)" fill-opacity="0.22" stroke="var(--ico-rose)"/><path d="M7.6 10.8V7.4a4.4 4.4 0 1 1 8.8 0v3.4" stroke="var(--ico-amber)"/><circle cx="12" cy="15.8" r="1.3" fill="var(--ico-amber)" stroke="none"/></svg>',
    unlock: '<svg class="s-ico" viewBox="0 0 24 24" fill="none" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="4" y="10.8" width="16" height="10.4" rx="2.2" fill="var(--ico-emerald)" fill-opacity="0.22" stroke="var(--ico-emerald)"/><path d="M7.6 10.8V7.4a4.4 4.4 0 0 1 8.4-1.6" stroke="var(--ico-amber)"/><circle cx="12" cy="15.8" r="1.3" fill="var(--ico-cyan)" stroke="none"/></svg>',
    shield_check: '<svg class="s-ico" viewBox="0 0 24 24" fill="none" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M12 21.8s7.6-3.8 7.6-9.6V5.4L12 2.4 4.4 5.4v6.8c0 5.8 7.6 9.6 7.6 9.6Z" fill="var(--ico-emerald)" fill-opacity="0.22" stroke="var(--ico-emerald)"/><path d="m8.8 11.8 2.2 2.2 4.4-4.4" stroke="var(--ico-amber)"/></svg>',
    layers: '<svg class="s-ico" viewBox="0 0 24 24" fill="none" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><polygon points="12 2.5 2.5 7.4 12 12.2 21.5 7.4 12 2.5" fill="var(--ico-indigo)" fill-opacity="0.26" stroke="var(--ico-indigo)"/><path d="m2.5 12.2 9.5 4.8 9.5-4.8" stroke="var(--ico-cyan)"/><path d="m2.5 16.8 9.5 4.8 9.5-4.8" stroke="var(--ico-violet)"/></svg>',
    layout: '<svg class="s-ico" viewBox="0 0 24 24" fill="none" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="3" y="3.5" width="18" height="17" rx="2.2" fill="var(--ico-violet)" fill-opacity="0.18" stroke="var(--ico-violet)"/><path d="M3 9h18" stroke="var(--ico-cyan)"/><path d="M9.5 9v11.5" stroke="var(--ico-amber)"/></svg>',
    command: '<svg class="s-ico" viewBox="0 0 24 24" fill="none" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M15 6v12a3 3 0 1 0 3-3H6a3 3 0 1 0 3 3V6a3 3 0 1 0-3 3h12a3 3 0 1 0-3-3Z" fill="var(--ico-violet)" fill-opacity="0.18" stroke="var(--ico-violet)"/><rect x="9" y="9" width="6" height="6" rx="1" stroke="var(--ico-cyan)"/></svg>',
    spark: '<svg class="s-ico" viewBox="0 0 24 24" fill="none" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="m12 2.4 2.3 6.3 6.3 2.3-6.3 2.3-2.3 6.3-2.3-6.3-6.3-2.3 6.3-2.3L12 2.4Z" fill="var(--ico-amber)" fill-opacity="0.24" stroke="var(--ico-amber)"/><circle cx="18.6" cy="5.4" r="1.4" fill="var(--ico-cyan)" stroke="none"/></svg>',
    eye: '<svg class="s-ico" viewBox="0 0 24 24" fill="none" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M2 12s3.8-7 10-7 10 7 10 7-3.8 7-10 7S2 12 2 12Z" fill="var(--ico-sky)" fill-opacity="0.20" stroke="var(--ico-sky)"/><circle cx="12" cy="12" r="3" fill="var(--ico-violet)" fill-opacity="0.34" stroke="var(--ico-violet)"/></svg>',

    // Toolbar and Actions (NO .ico-white! Solid buttons override via CSS; ghost/light buttons show rich color)
    burger: '<svg class="s-ico" viewBox="0 0 24 24" fill="none" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="3" y="4" width="18" height="16" rx="2.5" fill="var(--ico-sky)" fill-opacity="0.14" stroke="none"/><path d="M4.5 6.8h15" stroke="var(--ico-sky)"/><path d="M4.5 12h15" stroke="var(--ico-cyan)"/><path d="M4.5 17.2h11" stroke="var(--ico-violet)"/></svg>',
    add_file: '<svg class="s-ico" viewBox="0 0 24 24" fill="none" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M14 2.5H6.2a2 2 0 0 0-2 2v15a2 2 0 0 0 2 2h11.6a2 2 0 0 0 2-2V8.2Z" fill="var(--ico-emerald)" fill-opacity="0.22" stroke="var(--ico-emerald)"/><path d="M14 2.5v5.7h5.8" stroke="var(--ico-teal)"/><path d="M12 12.2v5.6M9.2 15h5.6" stroke="var(--ico-amber)"/></svg>',
    add_folder: '<svg class="s-ico" viewBox="0 0 24 24" fill="none" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M21 18.6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5.4a2 2 0 0 1 2-2h4.6l2 2.8H19a2 2 0 0 1 2 2Z" fill="var(--ico-amber)" fill-opacity="0.22" stroke="var(--ico-amber)"/><path d="M12 10.6v5.8M9.1 13.5h5.8" stroke="var(--ico-emerald)"/></svg>',
    play: '<svg class="s-ico" viewBox="0 0 24 24" fill="none" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><polygon points="6.5 3.6 20 12 6.5 20.4 6.5 3.6" fill="var(--ico-emerald)" fill-opacity="0.28" stroke="var(--ico-emerald)"/><path d="M9.5 9.2 14.5 12l-5 2.8" stroke="var(--ico-teal)"/></svg>',
    pause: '<svg class="s-ico" viewBox="0 0 24 24" fill="none" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="6" y="4.2" width="4.2" height="15.6" rx="1.2" fill="var(--ico-amber)" fill-opacity="0.28" stroke="var(--ico-amber)"/><rect x="13.8" y="4.2" width="4.2" height="15.6" rx="1.2" fill="var(--ico-orange)" fill-opacity="0.28" stroke="var(--ico-orange)"/></svg>',
    stop: '<svg class="s-ico" viewBox="0 0 24 24" fill="none" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="5.2" y="5.2" width="13.6" height="13.6" rx="2.2" fill="var(--ico-rose)" fill-opacity="0.28" stroke="var(--ico-rose)"/><rect x="9.2" y="9.2" width="5.6" height="5.6" rx="0.8" fill="var(--ico-pink)" stroke="none"/></svg>',
    trash: '<svg class="s-ico" viewBox="0 0 24 24" fill="none" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M18.6 6.5 17.7 19.6a2 2 0 0 1-2 1.9H8.3a2 2 0 0 1-2-1.9L5.4 6.5" fill="var(--ico-rose)" fill-opacity="0.22" stroke="var(--ico-rose)"/><path d="M3.5 6.5h17M9.2 6.5V4.4a1.2 1.2 0 0 1 1.2-1.2h3.2a1.2 1.2 0 0 1 1.2 1.2v2.1" stroke="var(--ico-orange)"/><path d="M10.2 10.8v6.2M13.8 10.8v6.2" stroke="var(--ico-pink)"/></svg>',
    columns: '<svg class="s-ico" viewBox="0 0 24 24" fill="none" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="3" y="3.5" width="18" height="17" rx="2.2" fill="var(--ico-cyan)" fill-opacity="0.18" stroke="var(--ico-cyan)"/><path d="M9.2 3.5v17" stroke="var(--ico-indigo)"/><path d="M14.8 3.5v17" stroke="var(--ico-violet)"/></svg>',
    tray: '<svg class="s-ico" viewBox="0 0 24 24" fill="none" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="4" y="13.2" width="16" height="6.8" rx="1.6" fill="var(--ico-violet)" fill-opacity="0.24" stroke="var(--ico-violet)"/><path d="M12 3.2v9.6M8.4 9.2 12 12.8l3.6-3.6" stroke="var(--ico-cyan)"/></svg>',
    collapse: '<svg class="s-ico" viewBox="0 0 24 24" fill="none" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="m17 11-5-5-5 5" stroke="var(--ico-indigo)"/><path d="m17 18-5-5-5 5" stroke="var(--ico-cyan)"/></svg>',
    search: '<svg class="s-ico" viewBox="0 0 24 24" fill="none" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="10.8" cy="10.8" r="7.2" fill="var(--ico-cyan)" fill-opacity="0.22" stroke="var(--ico-cyan)"/><path d="m20.6 20.6-4.4-4.4" stroke="var(--ico-amber)"/></svg>',
    close: '<svg class="s-ico" viewBox="0 0 24 24" fill="none" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="12" cy="12" r="9.2" fill="var(--ico-rose)" fill-opacity="0.14" stroke="none"/><path d="m7 7 10 10" stroke="var(--ico-rose)"/><path d="M17 7 7 17" stroke="var(--ico-orange)"/></svg>',
    check: '<svg class="s-ico" viewBox="0 0 24 24" fill="none" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="12" cy="12" r="9.2" fill="var(--ico-emerald)" fill-opacity="0.20" stroke="var(--ico-teal)"/><path d="m8 12.2 2.8 2.8 5.6-5.8" stroke="var(--ico-emerald)"/></svg>',
    plus: '<svg class="s-ico" viewBox="0 0 24 24" fill="none" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="12" cy="12" r="9" fill="var(--ico-emerald)" fill-opacity="0.16" stroke="none"/><path d="M12 5.4v13.2" stroke="var(--ico-emerald)"/><path d="M5.4 12h13.2" stroke="var(--ico-teal)"/></svg>',
    minus: '<svg class="s-ico" viewBox="0 0 24 24" fill="none" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="12" cy="12" r="9" fill="var(--ico-amber)" fill-opacity="0.16" stroke="none"/><path d="M5.6 12h12.8" stroke="var(--ico-amber)"/></svg>',
    copy: '<svg class="s-ico" viewBox="0 0 24 24" fill="none" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="8.8" y="8.8" width="12.2" height="12.2" rx="2" fill="var(--ico-cyan)" fill-opacity="0.22" stroke="var(--ico-cyan)"/><path d="M5.4 15H4.6a2 2 0 0 1-2-2V4.6a2 2 0 0 1 2-2H13a2 2 0 0 1 2 2v.8" stroke="var(--ico-indigo)"/></svg>',
    folder: '<svg class="s-ico" viewBox="0 0 24 24" fill="none" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M21 18.6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5.4a2 2 0 0 1 2-2h4.6l2.2 2.8H19a2 2 0 0 1 2 2Z" fill="var(--ico-amber)" fill-opacity="0.24" stroke="var(--ico-amber)"/><path d="M3.2 9.8h17.6" stroke="var(--ico-orange)"/></svg>',
    refresh: '<svg class="s-ico" viewBox="0 0 24 24" fill="none" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M20.6 12.2a8.6 8.6 0 1 1-2.5-6.1" stroke="var(--ico-cyan)"/><path d="M20.6 3.5v5.4h-5.4" stroke="var(--ico-emerald)"/></svg>',
    external: '<svg class="s-ico" viewBox="0 0 24 24" fill="none" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M18 13.4v5.6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h5.6" fill="var(--ico-sky)" fill-opacity="0.18" stroke="var(--ico-sky)"/><path d="M15 3.2h5.8V9M10.4 13.6 20.8 3.2" stroke="var(--ico-amber)"/></svg>',

    // Studio and Network Tools (100% distinct geometries)
    rutracker: '<svg class="s-ico" viewBox="0 0 24 24" fill="none" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="12" cy="12" r="9.2" fill="var(--ico-sky)" fill-opacity="0.18" stroke="var(--ico-sky)"/><path d="M7.5 12a4.5 4.5 0 0 1 9 0" stroke="var(--ico-cyan)"/><path d="M12 7.2v9.4m0 0-3-3m3 3 3-3" stroke="var(--ico-emerald)"/></svg>',
    inspector: '<svg class="s-ico" viewBox="0 0 24 24" fill="none" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M14 2.5H6.2a2 2 0 0 0-2 2v15a2 2 0 0 0 2 2h11.6a2 2 0 0 0 2-2V8.2Z" fill="var(--ico-violet)" fill-opacity="0.22" stroke="var(--ico-violet)"/><circle cx="11.4" cy="14.2" r="2.6" fill="var(--ico-cyan)" fill-opacity="0.30" stroke="var(--ico-cyan)"/><path d="m13.4 16.2 2 2" stroke="var(--ico-amber)"/></svg>',
    studio: '<svg class="s-ico" viewBox="0 0 24 24" fill="none" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M16.6 3.4a2.2 2.2 0 0 1 3.1 3.1L8.4 17.8l-4.2 1.1 1.1-4.2L16.6 3.4Z" fill="var(--ico-pink)" fill-opacity="0.24" stroke="var(--ico-pink)"/><path d="M12.2 20.4h8.6" stroke="var(--ico-amber)"/></svg>',
    sender: '<svg class="s-ico" viewBox="0 0 24 24" fill="none" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M2 9.2a15.2 15.2 0 0 1 20 0" stroke="var(--ico-cyan)"/><path d="M5.4 12.8a10.4 10.4 0 0 1 13.2 0" stroke="var(--ico-emerald)"/><path d="M8.8 16.2a5.8 5.8 0 0 1 6.4 0" stroke="var(--ico-lime)"/><circle cx="12" cy="19.8" r="1.5" fill="var(--ico-amber)" stroke="none"/></svg>',
    auditor: '<svg class="s-ico" viewBox="0 0 24 24" fill="none" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M3.2 3.2v17.6h17.6" stroke="var(--ico-sky)"/><rect x="6.2" y="13" width="3" height="5" rx="0.6" fill="var(--ico-amber)" fill-opacity="0.30" stroke="var(--ico-amber)"/><rect x="11.2" y="6.2" width="3" height="11.8" rx="0.6" fill="var(--ico-lime)" fill-opacity="0.30" stroke="var(--ico-lime)"/><rect x="16.2" y="9.6" width="3" height="8.4" rx="0.6" fill="var(--ico-emerald)" fill-opacity="0.30" stroke="var(--ico-emerald)"/></svg>',
    multicart: '<svg class="s-ico" viewBox="0 0 24 24" fill="none" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="4.2" y="2.4" width="15.6" height="19.2" rx="2.2" fill="var(--ico-orange)" fill-opacity="0.22" stroke="var(--ico-orange)"/><path d="M8 6.4h8M8 10.2h8" stroke="var(--ico-amber)"/><rect x="7.8" y="13.8" width="8.4" height="4.4" rx="1" fill="var(--ico-cyan)" fill-opacity="0.32" stroke="var(--ico-cyan)"/></svg>',
    errors: '<svg class="s-ico" viewBox="0 0 24 24" fill="none" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M10.4 3.8 2.2 18a1.9 1.9 0 0 0 1.6 2.9h16.4a1.9 1.9 0 0 0 1.6-2.9L13.6 3.8a1.9 1.9 0 0 0-3.2 0Z" fill="var(--ico-amber)" fill-opacity="0.24" stroke="var(--ico-amber)"/><path d="M12 9.2v4.4" stroke="var(--ico-rose)"/><circle cx="12" cy="17.1" r="1" fill="var(--ico-rose)" stroke="none"/></svg>',
    key: '<svg class="s-ico" viewBox="0 0 24 24" fill="none" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="7.6" cy="15.4" r="5" fill="var(--ico-amber)" fill-opacity="0.24" stroke="var(--ico-amber)"/><path d="m20.8 3.2-9.4 9.4" stroke="var(--ico-orange)"/><path d="m15.6 7.4 2.8 2.8 2.4-2.4-2.8-2.8" stroke="var(--ico-sky)"/></svg>',
    globe: '<svg class="s-ico" viewBox="0 0 24 24" fill="none" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="12" cy="12" r="9.4" fill="var(--ico-teal)" fill-opacity="0.20" stroke="var(--ico-teal)"/><path d="M2.6 12h18.8" stroke="var(--ico-cyan)"/><path d="M12 2.6a14.6 14.6 0 0 1 3.8 9.4 14.6 14.6 0 0 1-3.8 9.4 14.6 14.6 0 0 1-3.8-9.4A14.6 14.6 0 0 1 12 2.6Z" stroke="var(--ico-sky)"/></svg>',
    wrench: '<svg class="s-ico" viewBox="0 0 24 24" fill="none" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M14.7 6.3a1 1 0 0 0 0 1.4l1.6 1.6a1 1 0 0 0 1.4 0l3.7-3.7a5.8 5.8 0 0 1-7.8 7.8l-6.8 6.8a2.1 2.1 0 1 1-3-3l6.8-6.8a5.8 5.8 0 0 1 7.8-7.8l-3.7 3.7Z" fill="var(--ico-orange)" fill-opacity="0.22" stroke="var(--ico-orange)"/><circle cx="5.4" cy="18.6" r="1" fill="var(--ico-amber)" stroke="none"/></svg>',
    image: '<svg class="s-ico" viewBox="0 0 24 24" fill="none" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="3" y="3.5" width="18" height="17" rx="2.2" fill="var(--ico-pink)" fill-opacity="0.20" stroke="var(--ico-pink)"/><circle cx="8.5" cy="8.6" r="1.6" fill="var(--ico-amber)" stroke="none"/><path d="m20.8 15.2-4.8-4.8-10.2 10.1" stroke="var(--ico-cyan)"/></svg>',
    audio: '<svg class="s-ico" viewBox="0 0 24 24" fill="none" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M9 17.8V5.2l11.6-2v12.6" stroke="var(--ico-teal)"/><circle cx="6.2" cy="17.8" r="2.8" fill="var(--ico-cyan)" fill-opacity="0.26" stroke="var(--ico-cyan)"/><circle cx="17.8" cy="15.8" r="2.8" fill="var(--ico-violet)" fill-opacity="0.26" stroke="var(--ico-violet)"/></svg>',
    bolt: '<svg class="s-ico" viewBox="0 0 24 24" fill="none" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><polygon points="13.2 2.4 3.6 13.8 11.8 13.8 10.8 21.6 20.4 10.2 12.2 10.2 13.2 2.4" fill="var(--ico-amber)" fill-opacity="0.26" stroke="var(--ico-amber)"/><path d="m12.2 10.2-1.4 3.6" stroke="var(--ico-orange)"/></svg>',
    retry: '<svg class="s-ico" viewBox="0 0 24 24" fill="none" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M2.2 4.6v5.2h5.2" stroke="var(--ico-cyan)"/><path d="M4.2 14.8a8.4 8.4 0 1 0 2-8.8L2.2 9.8" stroke="var(--ico-indigo)"/></svg>',
    download: '<svg class="s-ico" viewBox="0 0 24 24" fill="none" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M20.5 15.2v3.6a2 2 0 0 1-2 2h-13a2 2 0 0 1-2-2v-3.6" fill="var(--ico-cyan)" fill-opacity="0.20" stroke="var(--ico-cyan)"/><path d="M12 3.2v12.2m0 0-4.4-4.4m4.4 4.4 4.4-4.4" stroke="var(--ico-emerald)"/></svg>',
    upload: '<svg class="s-ico" viewBox="0 0 24 24" fill="none" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M20.5 15.2v3.6a2 2 0 0 1-2 2h-13a2 2 0 0 1-2-2v-3.6" fill="var(--ico-teal)" fill-opacity="0.20" stroke="var(--ico-teal)"/><path d="M12 15.4V3.2m0 0L7.6 7.6M12 3.2l4.4 4.4" stroke="var(--ico-sky)"/></svg>',
    logs: '<svg class="s-ico" viewBox="0 0 24 24" fill="none" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="3" y="4" width="18" height="16" rx="2.2" fill="var(--ico-violet)" fill-opacity="0.16" stroke="none"/><path d="M8.2 7h12M8.2 12h12M8.2 17h9" stroke="var(--ico-violet)"/><circle cx="4.5" cy="7" r="1" fill="var(--ico-emerald)" stroke="none"/><circle cx="4.5" cy="12" r="1" fill="var(--ico-cyan)" stroke="none"/><circle cx="4.5" cy="17" r="1" fill="var(--ico-amber)" stroke="none"/></svg>',
    qr: '<svg class="s-ico" viewBox="0 0 24 24" fill="none" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="3.2" y="3.2" width="6.6" height="6.6" rx="1.2" fill="var(--ico-emerald)" fill-opacity="0.24" stroke="var(--ico-emerald)"/><rect x="14.2" y="3.2" width="6.6" height="6.6" rx="1.2" fill="var(--ico-cyan)" fill-opacity="0.24" stroke="var(--ico-cyan)"/><rect x="3.2" y="14.2" width="6.6" height="6.6" rx="1.2" fill="var(--ico-violet)" fill-opacity="0.24" stroke="var(--ico-violet)"/><path d="M14.2 14.2h2.8v2.8h-2.8zM18 18h2.8v2.8H18zM14.2 19.2h2M19 14.2h1.8" stroke="var(--ico-amber)"/></svg>',
    watch: '<svg class="s-ico" viewBox="0 0 24 24" fill="none" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="6.5" y="6" width="11" height="12" rx="2.8" fill="var(--ico-cyan)" fill-opacity="0.22" stroke="var(--ico-cyan)"/><path d="M9 6V3h6v3M9 18v3h6v-3" stroke="var(--ico-indigo)"/><path d="M12 9.2v2.8l2 1.4" stroke="var(--ico-amber)"/></svg>',
    chip: '<svg class="s-ico" viewBox="0 0 24 24" fill="none" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M5 4.2h10.5L19 7.7v12.1a1.6 1.6 0 0 1-1.6 1.6H6.6A1.6 1.6 0 0 1 5 19.8V4.2Z" fill="var(--ico-emerald)" fill-opacity="0.22" stroke="var(--ico-emerald)"/><rect x="8.2" y="10.2" width="7.6" height="7.4" rx="1.2" fill="var(--ico-sky)" fill-opacity="0.26" stroke="var(--ico-sky)"/><path d="M8.5 4.2v3M11.5 4.2v3M14.5 4.2v3" stroke="var(--ico-amber)"/></svg>',
    "3ds_guide": '<svg class="s-ico" viewBox="0 0 24 24" fill="none" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="4" y="2.6" width="16" height="8.2" rx="1.8" fill="var(--ico-sky)" fill-opacity="0.24" stroke="var(--ico-sky)"/><rect x="4" y="13.2" width="16" height="8.2" rx="1.8" fill="var(--ico-violet)" fill-opacity="0.22" stroke="var(--ico-violet)"/><rect x="8.5" y="15.2" width="7" height="4.2" rx="0.8" stroke="var(--ico-amber)"/><path d="M7 12h10" stroke="var(--ico-cyan)"/></svg>',

    // Custom Console Platform Icons (Nintendo Switch, Nintendo Switch 2, Nintendo 3DS)
    plat_switch: '<svg class="s-ico plat-ico" data-ico-exempt="1" viewBox="0 0 24 24" fill="none" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="2" y="5.2" width="4.4" height="13.6" rx="2.1" fill="#0AB9E6" stroke="#0891B2"/><circle cx="4.2" cy="9.2" r="1.1" fill="#0F172A" stroke="none"/><circle cx="4.2" cy="14" r="0.7" fill="#E0F2FE" stroke="none"/><rect x="6.6" y="5.2" width="10.8" height="13.6" rx="1.2" fill="#0F172A" stroke="#334155"/><rect x="7.8" y="6.6" width="8.4" height="10.8" rx="0.6" fill="#1E293B" stroke="none"/><rect x="17.6" y="5.2" width="4.4" height="13.6" rx="2.1" fill="#FF4554" stroke="#E11D48"/><circle cx="19.8" cy="10" r="0.7" fill="#FFE4E6" stroke="none"/><circle cx="19.8" cy="14.6" r="1.1" fill="#0F172A" stroke="none"/></svg>',
    plat_switch2: '<svg class="s-ico plat-ico" data-ico-exempt="1" viewBox="0 0 24 24" fill="none" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="1.5" y="4.5" width="4.2" height="15" rx="2" fill="#1E293B" stroke="#06B6D4"/><rect x="5.2" y="6" width="0.8" height="12" rx="0.4" fill="#22D3EE" stroke="none"/><circle cx="3.6" cy="9" r="1.05" fill="#22D3EE" stroke="none"/><rect x="6.1" y="4.5" width="11.8" height="15" rx="1.2" fill="#0F172A" stroke="#475569"/><rect x="7.2" y="5.8" width="9.6" height="12.4" rx="0.7" fill="#1E1B4B" stroke="none"/><text x="12" y="14.8" text-anchor="middle" font-size="8.4" font-weight="900" fill="#F8FAFC" stroke="none" font-family="sans-serif">2</text><rect x="18.3" y="4.5" width="4.2" height="15" rx="2" fill="#1E293B" stroke="#FB7185"/><rect x="18" y="6" width="0.8" height="12" rx="0.4" fill="#FB7185" stroke="none"/><circle cx="20.4" cy="14.8" r="1.05" fill="#FB7185" stroke="none"/></svg>',
    plat_3ds: '<svg class="s-ico plat-ico" data-ico-exempt="1" viewBox="0 0 24 24" fill="none" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="3.5" y="2.2" width="17" height="9" rx="1.6" fill="#1E293B" stroke="#6366F1"/><rect x="6" y="3.5" width="12" height="6.4" rx="0.6" fill="#38BDF8" fill-opacity="0.35" stroke="#38BDF8"/><rect x="3.5" y="12.6" width="17" height="9.2" rx="1.8" fill="#1E293B" stroke="#A855F7"/><rect x="7.6" y="14" width="8.8" height="6.4" rx="0.6" fill="#A855F7" fill-opacity="0.3" stroke="#C084FC"/><path d="M5.5 16.3v2M4.5 17.3h2" stroke="#E2E8F0" stroke-width="1.2"/><circle cx="18.2" cy="16.2" r="0.6" fill="#F43F5E" stroke="none"/><circle cx="19.1" cy="17.2" r="0.6" fill="#FBBF24" stroke="none"/><circle cx="18.2" cy="18.2" r="0.6" fill="#34D399" stroke="none"/><circle cx="17.3" cy="17.2" r="0.6" fill="#38BDF8" stroke="none"/></svg>',

    // Real inline SVG flags for all 16 locales + Auto (OS) globe
    flag_auto: '<svg class="storm-flag-svg" data-ico-exempt="1" viewBox="0 0 24 16" aria-hidden="true"><rect width="24" height="16" rx="2" fill="#1E293B"/><circle cx="12" cy="8" r="5.6" fill="#0EA5E9" fill-opacity="0.28" stroke="#38BDF8" stroke-width="1.1"/><ellipse cx="12" cy="8" rx="2.7" ry="5.6" fill="none" stroke="#7DD3FC" stroke-width="0.9"/><line x1="6.4" y1="8" x2="17.6" y2="8" stroke="#7DD3FC" stroke-width="0.9"/></svg>',
    flag_de: '<svg class="storm-flag-svg" data-ico-exempt="1" viewBox="0 0 24 16" aria-hidden="true"><rect width="24" height="5.34" fill="#111111"/><rect y="5.33" width="24" height="5.34" fill="#DD0000"/><rect y="10.66" width="24" height="5.34" fill="#FFCE00"/></svg>',
    flag_en: '<svg class="storm-flag-svg" data-ico-exempt="1" viewBox="0 0 24 16" aria-hidden="true"><rect width="24" height="16" fill="#012169"/><path d="M0 0l24 16M24 0L0 16" stroke="#FFFFFF" stroke-width="3"/><path d="M0 0l24 16M24 0L0 16" stroke="#C8102E" stroke-width="1.4"/><path d="M12 0v16M0 8h24" stroke="#FFFFFF" stroke-width="4.4"/><path d="M12 0v16M0 8h24" stroke="#C8102E" stroke-width="2.5"/></svg>',
    flag_es: '<svg class="storm-flag-svg" data-ico-exempt="1" viewBox="0 0 24 16" aria-hidden="true"><rect width="24" height="16" fill="#AA151B"/><rect y="4" width="24" height="8" fill="#F1BF00"/><rect x="5" y="6" width="3" height="4" rx="0.6" fill="#AA151B"/></svg>',
    flag_fr: '<svg class="storm-flag-svg" data-ico-exempt="1" viewBox="0 0 24 16" aria-hidden="true"><rect width="8" height="16" fill="#002654"/><rect x="8" width="8" height="16" fill="#FFFFFF"/><rect x="16" width="8" height="16" fill="#CE1126"/></svg>',
    flag_it: '<svg class="storm-flag-svg" data-ico-exempt="1" viewBox="0 0 24 16" aria-hidden="true"><rect width="8" height="16" fill="#009246"/><rect x="8" width="8" height="16" fill="#FFFFFF"/><rect x="16" width="8" height="16" fill="#CE2B37"/></svg>',
    "flag_pt-BR": '<svg class="storm-flag-svg" data-ico-exempt="1" viewBox="0 0 24 16" aria-hidden="true"><rect width="24" height="16" fill="#009C3B"/><polygon points="12,2 21,8 12,14 3,8" fill="#FFDF00"/><circle cx="12" cy="8" r="3.4" fill="#002776"/><path d="M8.9 7.2c2.1-.6 4.4-.2 6.2 1.1" fill="none" stroke="#FFFFFF" stroke-width="0.9"/></svg>',
    flag_vi: '<svg class="storm-flag-svg" data-ico-exempt="1" viewBox="0 0 24 16" aria-hidden="true"><rect width="24" height="16" fill="#DA251D"/><polygon points="12,3.2 13.4,7.3 17.7,7.3 14.2,9.8 15.5,13.8 12,11.4 8.5,13.8 9.8,9.8 6.3,7.3 10.6,7.3" fill="#FFFF00"/></svg>',
    flag_be: '<svg class="storm-flag-svg" data-ico-exempt="1" viewBox="0 0 24 16" aria-hidden="true"><rect width="24" height="10.7" fill="#C8313E"/><rect y="10.7" width="24" height="5.3" fill="#4AA657"/><rect width="3.6" height="16" fill="#FFFFFF"/><path d="M1.8 1l1.2 2.2-1.2 2.2-1.2-2.2zM1.8 6l1.2 2.2-1.2 2.2-1.2-2.2zM1.8 11l1.2 2-1.2 2-1.2-2z" fill="#C8313E"/></svg>',
    flag_ru: '<svg class="storm-flag-svg" data-ico-exempt="1" viewBox="0 0 24 16" aria-hidden="true"><rect width="24" height="5.34" fill="#FFFFFF"/><rect y="5.33" width="24" height="5.34" fill="#0039A6"/><rect y="10.66" width="24" height="5.34" fill="#D52B1E"/></svg>',
    flag_uk: '<svg class="storm-flag-svg" data-ico-exempt="1" viewBox="0 0 24 16" aria-hidden="true"><rect width="24" height="8" fill="#005BBB"/><rect y="8" width="24" height="8" fill="#FFD500"/></svg>',
    flag_ur: '<svg class="storm-flag-svg" data-ico-exempt="1" viewBox="0 0 24 16" aria-hidden="true"><rect width="24" height="16" fill="#01411C"/><rect width="6" height="16" fill="#FFFFFF"/><circle cx="15.2" cy="8" r="4.2" fill="#FFFFFF"/><circle cx="16.4" cy="7.2" r="3.6" fill="#01411C"/><polygon points="17.2,5.3 17.6,6.5 18.8,6.5 17.8,7.2 18.2,8.4 17.2,7.7 16.2,8.4 16.6,7.2 15.6,6.5 16.8,6.5" fill="#FFFFFF"/></svg>',
    flag_ar: '<svg class="storm-flag-svg" data-ico-exempt="1" viewBox="0 0 24 16" aria-hidden="true"><rect width="24" height="16" fill="#006C35"/><rect x="6" y="5.2" width="12" height="1.8" rx="0.6" fill="#FFFFFF"/><rect x="7" y="9.8" width="10" height="1.2" rx="0.6" fill="#FFFFFF"/><polygon points="17,10.4 19,9.6 19,11.2" fill="#FFFFFF"/></svg>',
    flag_hi: '<svg class="storm-flag-svg" data-ico-exempt="1" viewBox="0 0 24 16" aria-hidden="true"><rect width="24" height="5.34" fill="#FF9933"/><rect y="5.33" width="24" height="5.34" fill="#FFFFFF"/><rect y="10.66" width="24" height="5.34" fill="#138808"/><circle cx="12" cy="8" r="2.1" fill="none" stroke="#000080" stroke-width="0.8"/><circle cx="12" cy="8" r="0.6" fill="#000080"/></svg>',
    flag_bn: '<svg class="storm-flag-svg" data-ico-exempt="1" viewBox="0 0 24 16" aria-hidden="true"><rect width="24" height="16" fill="#006A4E"/><circle cx="10.8" cy="8" r="4.5" fill="#F42A41"/></svg>',
    flag_ja: '<svg class="storm-flag-svg" data-ico-exempt="1" viewBox="0 0 24 16" aria-hidden="true"><rect width="24" height="16" fill="#FFFFFF"/><circle cx="12" cy="8" r="4.6" fill="#BC002D"/></svg>',
    flag_zh: '<svg class="storm-flag-svg" data-ico-exempt="1" viewBox="0 0 24 16" aria-hidden="true"><rect width="24" height="16" fill="#DE2910"/><polygon points="5.2,2.4 5.9,4.5 8.1,4.5 6.3,5.8 7,7.9 5.2,6.6 3.4,7.9 4.1,5.8 2.3,4.5 4.5,4.5" fill="#FFDE00"/><circle cx="9.8" cy="2.8" r="0.6" fill="#FFDE00"/><circle cx="11.2" cy="4.4" r="0.6" fill="#FFDE00"/><circle cx="11.2" cy="6.6" r="0.6" fill="#FFDE00"/><circle cx="9.8" cy="8.2" r="0.6" fill="#FFDE00"/></svg>',

    // Unified Framed Native Desktop Window Controls (DEF-014 exempt mono-white glyphs)
    win_min: '<svg class="s-ico mono-white" data-solid-btn-icon="1" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" aria-hidden="true"><path d="M3 8.5h10"/></svg>',
    win_max: '<svg class="s-ico mono-white" data-solid-btn-icon="1" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round" aria-hidden="true"><rect x="3.2" y="3.2" width="9.6" height="9.6" rx="1.5"/></svg>',
    win_restore: '<svg class="s-ico mono-white" data-solid-btn-icon="1" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round" aria-hidden="true"><rect x="2.8" y="5.2" width="7.8" height="7.8" rx="1.3"/><path d="M5.4 5.2V3.9a1.3 1.3 0 0 1 1.3-1.3h5.4a1.3 1.3 0 0 1 1.3 1.3v5.4a1.3 1.3 0 0 1-1.3 1.3h-1.5"/></svg>',
    win_close: '<svg class="s-ico mono-white" data-solid-btn-icon="1" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" aria-hidden="true"><path d="M4 4l8 8M12 4l-8 8"/></svg>',
    chev_down: '<svg class="ss-chev" viewBox="0 0 24 24" fill="none" stroke="var(--ico-cyan)" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="m6 9 6 6 6-6"/></svg>'
  };

  // Law 61 1-to-1 PascalCase & Canonical Aliases
  const LAW61_ALIASES = {
    Settings: "settings",
    Palette: "palette",
    SlidersHorizontal: "sliders",
    Database: "database",
    Info: "info",
    Languages: "languages",
    ZoomIn: "zoom_in",
    MoonStar: "moon_star",
    Droplet: "droplet",
    Type: "type",
    Monitor: "monitor",
    Cpu: "cpu",
    Activity: "activity",
    Timer: "timer",
    DownloadCloud: "download_cloud",
    Folder: "folder",
    Lock: "lock",
    ShieldCheck: "shield_check",
    Layers: "layers",
    Upload: "upload",
    Download: "download",
    Globe: "globe",
    ExternalLink: "external"
  };

  function get(name, extraCls) {
    const key = LAW61_ALIASES[name] || name;
    const isExempt = key.startsWith("plat_") || key.startsWith("flag_") || key.startsWith("win_") || key === "chev_down";
    if (!isExempt && window.StormPrismIcons && typeof window.StormPrismIcons.render === "function" && PRISM_KEY_MAP[key]) {
      const svg = window.StormPrismIcons.render(PRISM_KEY_MAP[key], 18, _activePack, false);
      if (svg) {
        if (!extraCls) return svg;
        return svg.replace('class="storm-ico', `class="storm-ico ${extraCls}`);
      }
    }
    const raw = MAP[key] || MAP.chip;
    if (!extraCls) return raw;
    return raw.replace('class="s-ico', `class="s-ico ${extraCls}`);
  }

  function hydrate(root) {
    (root || document).querySelectorAll("[data-icon]:not(option)").forEach((el) => {
      const name = el.getAttribute("data-icon");
      const html = get(name);
      if (window.StormSafeHtml && typeof window.StormSafeHtml.setSafeHtml === "function") {
        window.StormSafeHtml.setSafeHtml(el, html);
      } else {
        el.innerHTML = html;
      }
    });
  }

  function setPack(packId) {
    const norm = (window.StormPrismIcons && typeof window.StormPrismIcons.normalizePackId === "function")
      ? window.StormPrismIcons.normalizePackId(packId)
      : "sculpted_toy_hd";
    const valid = PACKS.some((p) => p.id === norm) ? norm : "sculpted_toy_hd";
    _activePack = valid;
    if (document.body) document.body.setAttribute("data-icon-pack", valid);
    return valid;
  }

  // Law 83 canonical globals (preserve SSOT StormPlatformIcons & StormLanguageFlags when loaded)
  if (!window.StormPlatformIcons) {
    window.StormPlatformIcons = {
      switch: MAP.plat_switch,
      switch2: MAP.plat_switch2,
      "3ds": MAP.plat_3ds,
      "Nintendo Switch": MAP.plat_switch,
      "Nintendo Switch 2": MAP.plat_switch2,
      "Nintendo 3DS": MAP.plat_3ds,
      get(key) { return this[key] || MAP["plat_" + String(key || "").toLowerCase()] || MAP.plat_switch; },
    };
  }
  const LANG_FLAGS = {};
  Object.keys(MAP).forEach((k) => {
    if (k.startsWith("flag_")) LANG_FLAGS[k.slice(5)] = MAP[k];
  });
  LANG_FLAGS.get = (code) => LANG_FLAGS[code] || MAP.flag_auto;
  if (!window.StormLanguageFlags) {
    window.StormLanguageFlags = LANG_FLAGS;
  } else if (typeof window.StormLanguageFlags.get !== "function") {
    window.StormLanguageFlags.get = (code) => {
      if (typeof window.StormLanguageFlags.renderLanguageFlag === "function") {
        return window.StormLanguageFlags.renderLanguageFlag(code, 16);
      }
      return LANG_FLAGS[code] || MAP.flag_auto;
    };
  }

  return { get, hydrate, setPack, MAP, LAW61_ALIASES, PACKS };
})();

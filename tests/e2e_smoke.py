"""Silent-background Playwright E2E smoke test for STORM SWITCH BOX."""

import argparse
import os
import pathlib
import re
import subprocess
import sys
import time

from playwright.sync_api import sync_playwright

ROOT_DIR = pathlib.Path(__file__).resolve().parent.parent


def read_cargo_version() -> str:
    txt = (ROOT_DIR / "Cargo.toml").read_text(encoding="utf-8")
    m = re.search(r'(?m)^version\s*=\s*"([^"]+)"', txt)
    if not m:
        raise RuntimeError("Could not parse version from Cargo.toml")
    return m.group(1).strip()


def launch_serve_only(exe_path: pathlib.Path, timeout: float):
    if not exe_path.is_file():
        raise FileNotFoundError(f"Executable not found: {exe_path}")

    env = os.environ.copy()
    env["STORM_QA_SILENT_BG"] = "1"
    kwargs = {
        "stdout": subprocess.PIPE,
        "stderr": subprocess.PIPE,
        "text": True,
        "encoding": "utf-8",
        "errors": "replace",
        "cwd": str(ROOT_DIR),
        "env": env,
    }
    if os.name == "nt":
        kwargs["creationflags"] = subprocess.CREATE_NO_WINDOW | 0x00004000  # BELOW_NORMAL_PRIORITY_CLASS

    proc = subprocess.Popen([str(exe_path), "--serve-only", "--temp-data"], **kwargs)
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        if proc.poll() is not None:
            err = proc.stderr.read() if proc.stderr else ""
            raise RuntimeError(f"Serve-only exited early ({proc.returncode}): {err}")
        line = proc.stdout.readline() if proc.stdout else ""
        m = re.match(r"^READY:(\d+):([0-9a-fA-F]+)\s*$", line.strip())
        if m:
            return proc, int(m.group(1)), m.group(2)
    proc.terminate()
    raise TimeoutError("Timed out waiting for READY:<port>:<token>")


def run_smoke(exe_path: pathlib.Path, timeout: float) -> None:
    expected_version = read_cargo_version()
    proc, port, token = launch_serve_only(exe_path, timeout)
    url = f"http://127.0.0.1:{port}/?token={token}"
    console_errors = []
    page_errors = []

    try:
        with sync_playwright() as p:
            browser = None
            last_launch_err = None
            for kw in ({"headless": True}, {"headless": True, "channel": "msedge"}, {"headless": True, "channel": "chrome"}):
                try:
                    browser = p.chromium.launch(**kw)
                    break
                except Exception as exc:
                    last_launch_err = exc
            if browser is None:
                raise RuntimeError(f"Unable to launch headless Chromium/Edge/Chrome: {last_launch_err}")
            context = browser.new_context(viewport={"width": 1280, "height": 800})
            page = context.new_page()

            page.on(
                "console",
                lambda msg: console_errors.append(msg.text)
                if msg.type == "error"
                else None,
            )
            page.on("pageerror", lambda err: page_errors.append(str(err)))

            page.goto(url, wait_until="networkidle", timeout=int(timeout * 1000))
            page.wait_for_function(
                "() => window.STORM_APP && window.STORM_APP.state && document.getElementById('selTargetFmt').options.length > 0",
                timeout=int(timeout * 1000),
            )

            # 1. Version match across statusbar, about, and state (>= 11.0.0) and zero duplicate Settings triggers
            assert tuple(int(x) for x in expected_version.split(".")[:3]) >= (11, 0, 0), f"Expected >= 11.0.0, got {expected_version!r}"
            versions = page.evaluate(
                """() => ({
                    status: (document.getElementById('sbVer')?.textContent || '').trim(),
                    about: (document.querySelector('#aboutVersion, #spAbout [data-about-slot="version"]')?.textContent || '').trim(),
                    state: String(window.STORM_APP?.state?.version || '').trim(),
                    dupQuickSettings: !!document.getElementById('btnQuickSettings'),
                    defaultMidnightTheme: document.body.classList.contains('theme-midnight')
                })"""
            )
            for k in ("status", "about", "state"):
                assert versions[k] == expected_version, f"Version mismatch in {k}: got {versions[k]!r}, expected {expected_version!r}"
            assert not versions["dupQuickSettings"], "Duplicate #btnQuickSettings must not exist in titlebar (DEF-010)"
            assert versions["defaultMidnightTheme"], "Fresh temp-data launch must default to STORM MIDNIGHT (theme-midnight, DEF-038)"

            # 2. Desktop 1280x800 (sidebar >= 240px, no truncation on 'Мульти-контент', Switch + 3DS tabs, zero horizontal overflow)
            page.set_viewport_size({"width": 1280, "height": 800})
            sidebar_check = page.evaluate(
                """() => {
                    const app = window.STORM_APP;
                    const prevLang = app.state.settings.Language;
                    app.state.settings.Language = 'ru';
                    app.applyTheme();
                    const sb = document.getElementById('sidebar');
                    const sbWidth = sb ? Math.round(sb.getBoundingClientRect().width) : 0;
                    const multiLbl = document.querySelector('[data-testid="nav-multi"] .nav-lbl');
                    const multiText = (multiLbl?.textContent || '').trim();
                    const multiScroll = multiLbl ? multiLbl.scrollWidth : 0;
                    const multiClient = multiLbl ? multiLbl.clientWidth : 0;
                    app.state.settings.Language = prevLang || 'en';
                    app.applyTheme();
                    return { sbWidth, multiText, multiScroll, multiClient };
                }"""
            )
            assert sidebar_check["sbWidth"] >= 224, f"Sidebar width too narrow: {sidebar_check}"
            assert sidebar_check["multiText"] == "Мульти-контент", f"Expected Russian nav-multi label, got {sidebar_check['multiText']!r}"
            assert sidebar_check["multiScroll"] <= sidebar_check["multiClient"] + 1, f"Nav label truncated: {sidebar_check}"
            page.evaluate("() => { const s = document.getElementById('selPlatform'); s.value = 'switch'; s.dispatchEvent(new Event('change', { bubbles: true })); }")
            page.wait_for_timeout(120)
            ov_switch = page.evaluate("() => document.documentElement.scrollWidth <= window.innerWidth")
            assert ov_switch, "Desktop Switch view has horizontal overflow"

            page.evaluate("() => { const s = document.getElementById('selPlatform'); s.value = '3ds'; s.dispatchEvent(new Event('change', { bubbles: true })); }")
            page.wait_for_timeout(120)
            ds_check = page.evaluate(
                """() => {
                    const guide = document.getElementById('btn3dsFormatGuide');
                    const srch = document.getElementById('taskSearch');
                    const srchRect = srch ? srch.getBoundingClientRect() : null;
                    const fmtVals = Array.from(document.getElementById('selTargetFmt').options).map(o => o.value);
                    return {
                        overflowOk: document.documentElement.scrollWidth <= window.innerWidth,
                        guideVisible: guide ? getComputedStyle(guide).display !== 'none' : false,
                        searchInViewport: srchRect ? srchRect.right <= window.innerWidth + 1 : false,
                        hasZcci: fmtVals.includes('zcci')
                    };
                }"""
            )
            assert ds_check["overflowOk"], "Desktop 3DS view has horizontal overflow"
            assert ds_check["guideVisible"], "3DS format guide button should be visible on 3DS platform"
            assert ds_check["searchInViewport"], "Toolbar search input clipped past viewport at 1280x800"
            assert ds_check["hasZcci"], "3DS format list missing zcci"

            # 3. Desktop drop target wiring (#selTargetFmt / #selPlatform)
            drop_res = page.evaluate(
                """() => {
                    const app = window.STORM_APP;
                    const origIpc = app.ipc.bind(app);
                    let captured = null;
                    app.ipc = async (cmd, args) => {
                        if (cmd === 'add_paths_from_drop') {
                            captured = args;
                            return { ok: true, data: {} };
                        }
                        return origIpc(cmd, args);
                    };
                    try {
                        const plat = document.getElementById('selPlatform');
                        const fmt = document.getElementById('selTargetFmt');
                        plat.value = '3ds';
                        plat.dispatchEvent(new Event('change'));
                        fmt.value = 'zcci';
                        app.handleDesktopDrop({ paths: ['C:\\\\dummy\\\\game.3ds'], x: 640, y: 360 });
                    } finally {
                        app.ipc = origIpc;
                    }
                    return captured;
                }"""
            )
            assert drop_res is not None, "handleDesktopDrop did not dispatch add_paths_from_drop"
            assert drop_res.get("platform") == "3ds", f"Drop platform mismatch: {drop_res}"
            assert drop_res.get("format") == "zcci", f"Drop format mismatch: {drop_res}"

            # 4. aria-label on visible icon buttons
            missing_aria = page.evaluate(
                """() => {
                    const bad = [];
                    document.querySelectorAll('button').forEach((btn) => {
                        const st = getComputedStyle(btn);
                        if (st.display === 'none' || st.visibility === 'hidden') return;
                        const rect = btn.getBoundingClientRect();
                        if (rect.width === 0 || rect.height === 0) return;
                        const hasText = (btn.innerText || '').trim().length > 0;
                        const hasIcon = !!btn.querySelector('[data-icon]') || btn.hasAttribute('data-icon');
                        if (!hasText && hasIcon) {
                            const aria = (btn.getAttribute('aria-label') || '').trim();
                            if (!aria) bad.push(btn.id || btn.className || btn.outerHTML.slice(0, 80));
                        }
                    });
                    return bad;
                }"""
            )
            assert not missing_aria, f"Icon-only buttons missing aria-label: {missing_aria}"

            # 5. 3DS error codes (14 items) via unified Tools Hub / StormModals
            page.evaluate("() => window.StormModals.openErrorCodes()")
            page.wait_for_selector("#ecCatStrip [data-eccat='3ds']", timeout=5000)
            page.wait_for_selector("#ecList .setting-section", timeout=8000)
            page.click("#ecCatStrip [data-eccat='3ds']")
            page.wait_for_function(
                "() => document.querySelectorAll('#ecList .setting-section').length === 14",
                timeout=8000,
            )
            ec_count = page.locator("#ecList .setting-section").count()
            assert ec_count == 14, f"Expected 14 3DS error codes, got {ec_count}"
            page.click("#ecClose")
            page.wait_for_selector("#modalBackdrop.hidden", state="attached", timeout=5000)

            # 6. RuTracker modal grips, default options, 8 toolbar tooltips, 3-row outname textarea, slot add/delete
            page.evaluate("() => window.StormModals.openRuTracker()")
            page.wait_for_selector("#rtTopicsList [data-rti='0']", timeout=8000)
            rt_modal_check = page.evaluate(
                """() => {
                    const grips = Array.from(document.querySelectorAll('#modalCard .m-resize[data-mres]')).map(g => g.getAttribute('data-mres'));
                    const delSrc = document.getElementById('rtDelSrc');
                    const btnIds = ['rtAddSlot', 'rtAutoSplit', 'rtToggleSlots', 'rtViewToggle', 'rtAddPc', 'rtSelAll', 'rtSelMods', 'rtSelNone'];
                    const tips = Object.fromEntries(btnIds.map(id => {
                        const el = document.getElementById(id);
                        return [id, (el?.getAttribute('data-tip') || '').trim()];
                    }));
                    return { grips, delSrcChecked: delSrc ? !!delSrc.checked : null, tips };
                }"""
            )
            assert len(rt_modal_check["grips"]) == 5, f"Expected 5 .m-resize grips with data-mres, got {rt_modal_check['grips']}"
            assert rt_modal_check["delSrcChecked"] is False, f"Expected #rtDelSrc unchecked by default, got {rt_modal_check['delSrcChecked']}"
            missing_tips = [k for k, v in rt_modal_check["tips"].items() if not v]
            assert not missing_tips, f"RuTracker toolbar buttons missing non-empty data-tip: {missing_tips}"

            page.click("#rtTopicsList [data-rti='0']")
            page.wait_for_function(
                "() => document.querySelectorAll('[data-rtslot-title]').length === 1",
                timeout=5000,
            )
            outname_check = page.evaluate(
                """() => {
                    const el = document.querySelector('.rt-slot-outname');
                    return el ? { tag: el.tagName, rows: el.getAttribute('rows'), cls: el.className } : null;
                }"""
            )
            assert outname_check is not None, "Missing .rt-slot-outname field in RuTracker slot"
            assert outname_check["tag"] == "TEXTAREA", f"Expected <textarea> for .rt-slot-outname, got {outname_check}"
            assert outname_check["rows"] == "3", f"Expected rows='3' on .rt-slot-outname, got {outname_check}"

            page.click("#rtAddSlot")
            page.wait_for_function(
                "() => document.querySelectorAll('[data-rtslot-title]').length === 2",
                timeout=5000,
            )
            page.click("[data-rtslot-del='1']")
            page.wait_for_function(
                "() => document.querySelectorAll('[data-rtslot-title]').length === 1",
                timeout=5000,
            )
            page.click("#rtFootClose")
            page.wait_for_selector("#modalBackdrop.hidden", state="attached", timeout=5000)

            # 7. RTL ('ar')
            rtl_ok = page.evaluate(
                """() => {
                    const app = window.STORM_APP;
                    const prev = app.state.settings.Language;
                    app.state.settings.Language = 'ar';
                    app.applyTheme();
                    const res = {
                        dir: document.documentElement.dir,
                        lang: document.documentElement.lang,
                        overflowOk: document.documentElement.scrollWidth <= window.innerWidth
                    };
                    app.state.settings.Language = prev || 'en';
                    app.applyTheme();
                    return res;
                }"""
            )
            assert rtl_ok["dir"] == "rtl" and rtl_ok["lang"] == "ar", f"RTL switch failed: {rtl_ok}"
            assert rtl_ok["overflowOk"], "RTL Arabic layout has horizontal overflow at 1280x800"

            # 8. Mobile 390x844 (0 horizontal overflow + mobile drawer toggle)
            page.set_viewport_size({"width": 390, "height": 844})
            page.evaluate("() => { window.STORM_APP.mobileDrawerOpen = false; window.STORM_APP.applyTheme(); }")
            page.wait_for_timeout(120)
            mob_ov = page.evaluate("() => document.documentElement.scrollWidth <= window.innerWidth")
            assert mob_ov, "Mobile 390x844 view has horizontal overflow"

            page.click("#btnToggleSidebar")
            page.wait_for_timeout(120)
            drawer_open = page.evaluate(
                """() => !document.body.classList.contains('sidebar-collapsed') &&
                         !document.getElementById('sidebarScrim').classList.contains('hidden')"""
            )
            assert drawer_open, "Mobile drawer did not open on #btnToggleSidebar click"
            page.click("#sidebarScrim", position={"x": 360, "y": 300})
            page.wait_for_timeout(120)
            drawer_closed = page.evaluate("() => document.body.classList.contains('sidebar-collapsed')")
            assert drawer_closed, "Mobile drawer did not close on #sidebarScrim click"

            # 9. STORM PRISM (5.0.0, Laws 79-89 / DEF-029..DEF-047) contract (13 themes, 4 canonical settings tabs, 5 structures, 5 restored STORM MONOLITH icon packs, 4 views, Ctrl+K, LED meter, skip-link, legal footer, low-ram modal blur >=10px)
            page.set_viewport_size({"width": 1280, "height": 800})
            page.click('[data-testid="nav-settings"]')
            page.wait_for_selector("#appearancePreview", state="visible", timeout=5000)
            hyp_check = page.evaluate(
                """() => {
                    const cs = getComputedStyle(document.documentElement);
                    const bcs = getComputedStyle(document.body);
                    const icoNames = ['--ico-violet','--ico-indigo','--ico-sky','--ico-cyan','--ico-teal','--ico-emerald','--ico-lime','--ico-amber','--ico-orange','--ico-rose','--ico-pink'];
                    const darkIcos = icoNames.map(k => bcs.getPropertyValue(k).trim()).filter(Boolean);
                    const btnColors = ['.btn-primary', '.btn-emerald', '.btn-amber', '.btn-danger'].map(sel => {
                        const el = document.querySelector(sel);
                        return el ? getComputedStyle(el).color : null;
                    });
                    const firstLang = document.querySelector('#setLang option')?.value || '';
                    const firstFont = document.querySelector('#fontPills [data-font]')?.dataset?.font || '';
                    const fontCount = document.querySelectorAll('#fontPills [data-font]').length;
                    const settingsTabCount = document.querySelectorAll('#settingsTabs [role="tab"]').length;
                    const themeCount = document.querySelectorAll('#themeChips [data-theme]').length;
                    const structCount = document.querySelectorAll('#navStructGrid [data-nstruct]').length;
                    const iconPackCount = document.querySelectorAll('#iconPackGrid [data-ipack]').length;
                    const layoutViewCount = document.querySelectorAll('#layoutViewGrid [data-lview]').length;
                    const flagshipText = (document.querySelector('#layoutViewGrid [data-lview="flagship"]')?.textContent || '').trim();
                    const lbl = document.querySelector('#appearancePreview .hv-field-label');
                    const lblWeight = lbl ? parseInt(getComputedStyle(lbl).fontWeight || '400', 10) : 0;
                    const unstyledRanges = Array.from(document.querySelectorAll('input[type="range"]')).filter(r => {
                        const rcs = getComputedStyle(r);
                        return rcs.appearance !== 'none' && rcs.webkitAppearance !== 'none';
                    }).length;
                    const prismApi = window.STORM_PRISM || window.StormPrism;
                    const ecoFloor = prismApi?.EcoPerf?.getModalBlurFloorPx ? prismApi.EcoPerf.getModalBlurFloorPx() : 0;
                    const icoCatalogLen = prismApi?.PrismIcons?.CATALOG?.length || 0;
                    document.body.classList.add('low-ram');
                    const lowRamModalBlur = getComputedStyle(document.getElementById('settingsModal')).backdropFilter || '';
                    document.body.classList.remove('low-ram');
                    return {
                        fWidth: cs.getPropertyValue('--f-width').trim(),
                        darkIcoCount: darkIcos.length,
                        darkText: bcs.getPropertyValue('--text').trim().toLowerCase(),
                        btnColors,
                        firstLang,
                        firstFont,
                        fontCount,
                        settingsTabCount,
                        themeCount,
                        structCount,
                        iconPackCount,
                        layoutViewCount,
                        flagshipText,
                        fontFamily: bcs.fontFamily,
                        lblWeight,
                        unstyledRanges,
                        prismName: prismApi?.DESIGN_SYSTEM_NAME || '',
                        prismVer: prismApi?.DESIGN_SYSTEM_VERSION || '',
                        defaultPack: prismApi?.DEFAULT_ICON_PACK || '',
                        icoCatalogLen,
                        ecoFloor,
                        lowRamModalBlur,
                        hasSkipLink: !!document.querySelector('.storm-skip-link'),
                        hasLegalFooter: !!document.querySelector('.storm-legal-footer'),
                        stormIcoCount: document.querySelectorAll('svg.storm-ico').length,
                        ledSegs: document.querySelectorAll('#sbLedMeter .st-meter-seg').length,
                        hasGlassControls: !!document.querySelector('[data-sk="FrostedGlass"]') && !!document.querySelector('[data-sk="OpticalDotGrid"]') && !!document.getElementById('setGlassBlur'),
                        hasPreview: !!document.getElementById('appearancePreview'),
                        hasSyncEco: !!document.querySelector('[data-sk="SyncEcosystemProfile"]')
                    };
                }"""
            )
            assert hyp_check["fWidth"] == "1px", f"Expected --f-width 1px, got {hyp_check['fWidth']!r}"
            assert hyp_check["darkIcoCount"] == 11, f"Expected 11 DARK --ico-* tokens, got {hyp_check['darkIcoCount']}"
            assert hyp_check["darkText"] == "#ffffff", f"Expected pure #ffffff text on STORM MIDNIGHT, got {hyp_check['darkText']!r}"
            assert all(c == "rgb(255, 255, 255)" for c in hyp_check["btnColors"]), f"Expected #ffffff semantic button text, got {hyp_check['btnColors']}"
            assert hyp_check["firstLang"] == "auto", f"Expected first language option 'auto', got {hyp_check['firstLang']!r}"
            assert hyp_check["firstFont"] == "century" and hyp_check["fontCount"] == 11, f"Expected 11 fonts starting with Century Gothic, got {hyp_check}"
            assert hyp_check["settingsTabCount"] == 4, f"Expected 4 canonical settings tabs, got {hyp_check['settingsTabCount']}"
            assert hyp_check["themeCount"] == 13, f"Expected 13 STORM PRISM themes, got {hyp_check['themeCount']}"
            assert hyp_check["structCount"] == 5 and hyp_check["iconPackCount"] == 10 and hyp_check["layoutViewCount"] == 4, f"Expected 5 structures / 10 crisp STORM PRISM icon packs / 4 views, got {hyp_check}"
            assert hyp_check["prismName"] == "STORM PRISM" and hyp_check["prismVer"] == "5.0.0", f"Expected STORM PRISM 5.0.0 API, got {hyp_check}"
            assert hyp_check["defaultPack"] == "sculpted_toy_hd" and hyp_check["icoCatalogLen"] >= 32, f"Expected sculpted_toy_hd with >=32 icons, got {hyp_check}"
            assert hyp_check["stormIcoCount"] > 0 and hyp_check["hasSkipLink"] and hyp_check["hasLegalFooter"], f"Missing Law 85-89 DOM elements: {hyp_check}"
            assert hyp_check["ecoFloor"] >= 10 and "blur(10px)" in hyp_check["lowRamModalBlur"], f"Expected Law 88 modal blur floor >=10px under low-ram, got {hyp_check['lowRamModalBlur']!r}"
            assert hyp_check["flagshipText"] and not any(ch.isdigit() for ch in hyp_check["flagshipText"]), f"Flagship view must have zero digits, got {hyp_check['flagshipText']!r}"
            assert hyp_check["unstyledRanges"] == 0, f"Found unstyled native range sliders (DEF-029): {hyp_check['unstyledRanges']}"
            assert hyp_check["ledSegs"] == 12, f"Expected 12-segment #sbLedMeter, got {hyp_check['ledSegs']}"
            assert hyp_check["hasGlassControls"], "Missing FrostedGlass/OpticalDotGrid/GlassBlur PRISM controls"
            assert "century gothic" in hyp_check["fontFamily"].lower(), f"Expected Century Gothic active font, got {hyp_check['fontFamily']!r}"
            assert hyp_check["lblWeight"] >= 700, f"Expected bold .hv-field-label (>=700), got {hyp_check['lblWeight']}"
            assert hyp_check["hasPreview"] and hyp_check["hasSyncEco"], f"Missing #appearancePreview or SyncEcosystemProfile: {hyp_check}"

            # Verify DAY theme pure #000000 text, then restore STORM MIDNIGHT
            page.click("#themeChips [data-theme='day']")
            page.wait_for_timeout(120)
            hyp_day = page.evaluate(
                """() => {
                    const bcs = getComputedStyle(document.body);
                    return {
                        isDay: document.body.classList.contains('theme-day'),
                        text: bcs.getPropertyValue('--text').trim().toLowerCase(),
                        overflow1280: document.documentElement.scrollWidth <= window.innerWidth
                    };
                }"""
            )
            assert hyp_day["isDay"] and hyp_day["text"] == "#000000", f"DAY theme check failed: {hyp_day}"
            assert hyp_day["overflow1280"], "DAY theme has horizontal overflow at 1280x800"
            page.click("#themeChips [data-theme='midnight']")
            page.wait_for_timeout(120)
            hyp_dark = page.evaluate(
                """() => {
                    const bcs = getComputedStyle(document.body);
                    return {
                        isMid: document.body.classList.contains('theme-midnight'),
                        text: bcs.getPropertyValue('--text').trim().toLowerCase(),
                        violet: bcs.getPropertyValue('--ico-violet').trim().toLowerCase(),
                        overflow1280: document.documentElement.scrollWidth <= window.innerWidth
                    };
                }"""
            )
            assert hyp_dark["isMid"] and hyp_dark["text"] == "#ffffff" and hyp_dark["violet"] == "#c084fc", f"Dark theme check failed: {hyp_dark}"
            assert hyp_dark["overflow1280"], "MIDNIGHT theme has horizontal overflow at 1280x800"
            page.click("#btnSettingsClose")
            page.wait_for_selector("#settingsModal.hidden", state="attached", timeout=5000)

            # Ctrl+K Smart Search palette open & Esc LIFO close
            page.keyboard.press("Control+k")
            page.wait_for_selector("#cmdkBackdrop:not(.hidden)", timeout=4000)
            page.keyboard.press("Escape")
            page.wait_for_selector("#cmdkBackdrop.hidden", state="attached", timeout=4000)

            # DEF-007: Collapsed 58px icon-only sidebar containment
            page.click("#btnToggleSidebar")
            page.wait_for_timeout(120)
            col_check = page.evaluate(
                """() => {
                    const sb = document.getElementById('sidebar');
                    const rect = sb ? sb.getBoundingClientRect() : null;
                    return {
                        collapsed: document.body.classList.contains('sidebar-collapsed'),
                        width: rect ? Math.round(rect.width) : 0,
                        scrollOverflow: sb ? (sb.scrollWidth > sb.clientWidth + 1) : true
                    };
                }"""
            )
            assert col_check["collapsed"] and 48 <= col_check["width"] <= 68 and not col_check["scrollOverflow"], f"Collapsed sidebar containment failed: {col_check}"
            page.click("#btnToggleSidebar")
            page.wait_for_timeout(120)

            page.set_viewport_size({"width": 390, "height": 844})
            page.wait_for_timeout(100)
            mob_day_ok = page.evaluate("() => document.documentElement.scrollWidth <= window.innerWidth && getComputedStyle(document.getElementById('mobBottomNav')).display !== 'none'")
            assert mob_day_ok, "DAY theme 390x844 overflow or missing #mobBottomNav"

            # 10. Law 75: #sidebarResizer drag resize (224..420px) + dblclick reset to 224px (DEF-024)
            page.set_viewport_size({"width": 1280, "height": 800})
            page.evaluate("() => { window.STORM_APP.mobileDrawerOpen = false; if (window.STORM_APP.state && window.STORM_APP.state.settings) window.STORM_APP.state.settings.SidebarCollapsed = false; window.STORM_APP.applyTheme(); }")
            page.wait_for_timeout(220)
            resizer = page.locator("#sidebarResizer")
            assert resizer.is_visible(), "#sidebarResizer must be visible on desktop"
            rbox = resizer.bounding_box()
            assert rbox and rbox["width"] > 0 and rbox["height"] > 0, f"Invalid #sidebarResizer bbox: {rbox}"
            init_sb_w = page.locator("#sidebar").bounding_box()["width"]
            sx = rbox["x"] + rbox["width"] / 2.0
            sy = rbox["y"] + rbox["height"] / 2.0
            page.mouse.move(sx, sy)
            page.mouse.down()
            page.mouse.move(sx + 70, sy, steps=6)
            page.mouse.up()
            page.wait_for_timeout(350)
            dragged_sb_w = page.locator("#sidebar").bounding_box()["width"]
            assert 224 <= dragged_sb_w <= 420, f"Dragged sidebar width out of 224..420 range: {dragged_sb_w}"
            assert abs(dragged_sb_w - init_sb_w) >= 30, f"Dragging #sidebarResizer did not resize sidebar: {init_sb_w} -> {dragged_sb_w}"
            resizer.dblclick()
            page.wait_for_function(
                "() => Math.abs(document.getElementById('sidebar').getBoundingClientRect().width - 224) <= 2",
                timeout=5000,
            )
            reset_sb_w = page.locator("#sidebar").bounding_box()["width"]
            assert abs(reset_sb_w - 224) <= 2, f"Expected #sidebarResizer dblclick reset to 224px (+/-2px), got {reset_sb_w}"

            # 10. Proportional 90% x 90% modals + lush blurred backdrop + centered table data (except Name) - STORM TORRENT parity
            for vw, vh in ((1280, 800), (1440, 900), (390, 844)):
                page.set_viewport_size({"width": vw, "height": vh})
                page.evaluate("() => window.STORM_APP.openSettingsModal('appearance')")
                page.wait_for_timeout(120)
                mc = page.evaluate("""async () => {
                    const bd = document.getElementById('settingsModal');
                    const card = document.getElementById('settingsCard');
                    await Promise.all(card.getAnimations().map(a => a.finished.catch(() => {})));
                    const r = card.getBoundingClientRect();
                    const bf = getComputedStyle(bd).backdropFilter || getComputedStyle(bd).webkitBackdropFilter || '';
                    return { w: r.width, h: r.height, iw: window.innerWidth, ih: window.innerHeight, bf };
                }""")
                assert abs(mc["w"] - vw * 0.9) <= 2.5 and abs(mc["h"] - vh * 0.9) <= 2.5, f"Settings modal not 90%x90% at {vw}x{vh}: {mc}"
                assert "blur(" in mc["bf"], f"Settings backdrop missing blur at {vw}x{vh}: {mc}"
                if vw == 1280:
                    sw_check = page.evaluate("""() => {
                        const track = document.querySelector('#settingsCard .hv-switch-track');
                        if (!track) return null;
                        const cs = getComputedStyle(track, '::after');
                        return {
                            trackH: Math.round(track.getBoundingClientRect().height),
                            boxSizing: cs.boxSizing,
                            thumbH: cs.height,
                            thumbW: cs.width
                        };
                    }""")
                    assert sw_check is not None, "Missing .hv-switch-track in Settings Appearance"
                    assert sw_check["boxSizing"] == "border-box" and sw_check["thumbH"] == "14px" and sw_check["thumbW"] == "14px" and sw_check["trackH"] == 20, f"Toggle switch geometry mismatch: {sw_check}"
                page.evaluate("() => window.STORM_APP.closeSettingsModal()")

                page.evaluate("() => window.STORM_APP.openCommandPalette()")
                page.wait_for_timeout(100)
                cc = page.evaluate("""async () => {
                    const bd = document.getElementById('cmdkBackdrop');
                    const card = document.getElementById('cmdkCard');
                    await Promise.all(card.getAnimations().map(a => a.finished.catch(() => {})));
                    const r = card.getBoundingClientRect();
                    const bf = getComputedStyle(bd).backdropFilter || getComputedStyle(bd).webkitBackdropFilter || '';
                    return { w: r.width, h: r.height, bf };
                }""")
                assert abs(cc["w"] - vw * 0.9) <= 2.5 and abs(cc["h"] - vh * 0.9) <= 2.5, f"CmdK modal not 90%x90% at {vw}x{vh}: {cc}"
                assert "blur(" in cc["bf"], f"CmdK backdrop missing blur at {vw}x{vh}: {cc}"
                page.evaluate("() => window.STORM_APP.closeCommandPalette()")

            page.set_viewport_size({"width": 1280, "height": 800})
            page.evaluate("() => window.StormModals.openRuTracker()")
            page.wait_for_timeout(120)
            rtc = page.evaluate("""async () => {
                const bd = document.getElementById('modalBackdrop');
                const card = document.getElementById('modalCard');
                await Promise.all(card.getAnimations().map(a => a.finished.catch(() => {})));
                const r = card.getBoundingClientRect();
                const bf = getComputedStyle(bd).backdropFilter || getComputedStyle(bd).webkitBackdropFilter || '';
                return { w: r.width, h: r.height, bf };
            }""")
            assert abs(rtc["w"] - 1280 * 0.9) <= 2.5 and abs(rtc["h"] - 800 * 0.9) <= 2.5, f"RuTracker modal not 90%x90%: {rtc}"
            assert "blur(" in rtc["bf"], f"RuTracker backdrop missing blur: {rtc}"
            page.evaluate("() => window.StormModals.closeModal()")

            # Verify table alignment: ALL thead th centered (including Name), ALL tbody td centered EXCEPT Name (.task-name-cell / .col-name)
            align_check = page.evaluate("""() => {
                const app = window.STORM_APP;
                const oldTasks = app.state.tasks || [];
                app.state.tasks = [{
                    id: 'align_probe_1', name: 'Test Alignment Game', title_en: 'Test Alignment Game',
                    title_id: '0100ABCD12340000', platform: 'switch', operation: 'update',
                    source_format: 'NSP', target_format: 'nsz', input_size: 1234567, output_size: 987654,
                    status: 'pending', progress: 42, input_paths: ['test.nsp']
                }];
                app.activeMode = 'update';
                app.renderTasks();
                const ths = Array.from(document.querySelectorAll('#tasksTable thead th')).map(th => ({
                    col: th.getAttribute('data-col'),
                    ta: getComputedStyle(th).textAlign,
                    tt: getComputedStyle(th).textTransform,
                    text: (th.textContent || '').trim()
                }));
                const histThs = Array.from(document.querySelectorAll('#histTable thead th')).map(th => ({
                    ta: getComputedStyle(th).textAlign,
                    tt: getComputedStyle(th).textTransform,
                    text: (th.textContent || '').trim()
                }));
                const secHeads = Array.from(document.querySelectorAll('.sidebar-section-head')).map(el => ({
                    text: (el.textContent || '').trim(),
                    tt: getComputedStyle(el).textTransform
                }));
                const tds = Array.from(document.querySelectorAll('#tasksTable tbody tr:first-child td')).map(td => ({
                    cls: td.className, col: td.getAttribute('data-col'), ta: getComputedStyle(td).textAlign
                }));
                app.state.tasks = oldTasks;
                app.renderTasks();
                return { ths, histThs, secHeads, tds };
            }""")
            assert all(x["ta"] == "center" for x in align_check["ths"]), f"Non-centered header found: {align_check['ths']}"
            for grp_name, grp in (("tasks", align_check["ths"]), ("history", align_check["histThs"])):
                for h in grp:
                    assert h["tt"] == "none", f"Expected textTransform=none on {grp_name} header: {h}"
                    letters = [c for c in h["text"] if c.isalpha()]
                    assert not (len(letters) >= 3 and h["text"] == h["text"].upper() and h["text"] != h["text"].lower()), f"ALL-CAPS {grp_name} header found: {h}"
            for sh in align_check["secHeads"]:
                assert sh["tt"] == "none", f"Expected textTransform=none on section head: {sh}"
                letters = [c for c in sh["text"] if c.isalpha()]
                assert not (len(letters) >= 3 and sh["text"] == sh["text"].upper() and sh["text"] != sh["text"].lower()), f"ALL-CAPS section head found: {sh}"
            for td in align_check["tds"]:
                if "task-name-cell" in td["cls"] or "col-name" in td["cls"] or td["col"] in ("task", "name"):
                    assert td["ta"] in ("start", "left", "right"), f"Name column should be start-aligned: {td}"
                else:
                    assert td["ta"] == "center", f"Non-name column should be centered: {td}"

            # Verify live icon-pack switching, unique About DOM IDs, footer contrast, and capture Settings modal PNGs
            page.set_viewport_size({"width": 1366, "height": 768})
            ev_dir = ROOT_DIR / "WORK" / "verify_screenshots"
            ev_dir.mkdir(parents=True, exist_ok=True)
            page.evaluate("() => { window.STORM_APP.openSettingsModal('appearance'); window.STORM_APP.renderSettingsTab('appearance'); }")
            page.wait_for_selector("#settingsModal:not(.hidden)", timeout=5000)
            page.wait_for_timeout(180)
            prism_checks = page.evaluate("""() => {
                const app = window.STORM_APP;
                const prevPack = (app.state.settings && app.state.settings.IconPack) || 'sculpted_toy_hd';
                const pickPacks = ['sculpted_toy_hd', 'ultra_gloss_3d', 'jewel_enamel_chrome', 'hyper_vector_25d', 'studio_cel_vivid', 'anodized_neon_precision', 'crisp_optical_glass', 'vivid_porcelain_3d', 'premium_ink_vivid', 'luxe_electro_3d'];
                const results = {};
                for (const pk of pickPacks) {
                    app.state.settings.IconPack = pk;
                    app.applyTheme();
                    const ico = document.querySelector('#nav [data-icon] svg.storm-ico, svg.storm-ico');
                    results[pk] = ico ? ico.getAttribute('data-storm-pack') : null;
                }
                app.state.settings.IconPack = prevPack;
                app.applyTheme();
                const foot = document.querySelector('.storm-legal-footer');
                const footColor = foot ? getComputedStyle(foot).color : '';
                const scBadge = document.querySelector('#settingsCard [data-design-system="STORM PRISM"]');
                const outsideBadges = Array.from(document.querySelectorAll('[data-design-system]')).filter(el => !el.closest('#settingsModal')).length;
                return { results, footColor, hasSettingsBadge: !!scBadge, outsideBadges };
            }""")
            for pk, got in prism_checks["results"].items():
                assert got == pk, f"Live icon pack switch failed for {pk}: got {got}"
            assert prism_checks["hasSettingsBadge"], "Missing STORM PRISM badge inside #settingsModal"
            assert prism_checks["outsideBadges"] == 0, f"Found {prism_checks['outsideBadges']} design-system badges outside #settingsModal"
            assert prism_checks["footColor"] in ("rgb(255, 255, 255)", "rgba(255, 255, 255, 1)"), f"Legal footer should be pure white on MIDNIGHT: {prism_checks['footColor']}"
            page.screenshot(path=str(ev_dir / "04_settings_appearance.png"))

            page.evaluate("() => { window.STORM_APP.openSettingsModal('about'); window.STORM_APP.renderSettingsTab('about'); }")
            page.wait_for_selector("#spAboutActive", timeout=5000)
            page.wait_for_timeout(150)
            dup_ids = page.evaluate("""() => {
                return {
                    aboutVersion: document.querySelectorAll('#aboutVersion').length,
                    aboutSysCard: document.querySelectorAll('#aboutSysCard').length,
                    btnCheckUpdatesAbout: document.querySelectorAll('#btnCheckUpdatesAbout').length,
                };
            }""")
            assert dup_ids == {"aboutVersion": 1, "aboutSysCard": 1, "btnCheckUpdatesAbout": 1}, f"Duplicate About IDs: {dup_ids}"
            page.screenshot(path=str(ev_dir / "04_settings_about.png"))
            page.evaluate("() => window.STORM_APP.closeSettingsModal()")

            browser.close()
    finally:
        if proc.poll() is None:
            proc.terminate()
            try:
                proc.wait(timeout=5)
            except subprocess.TimeoutExpired:
                proc.kill()

    assert not console_errors, f"Console errors detected: {console_errors}"
    assert not page_errors, f"Page errors detected: {page_errors}"
    print(f"E2E SMOKE PASS ({expected_version}): desktop, 3DS, mobile-390, drop-wiring, aria-label, error-codes(14), rutracker-slots, rtl, storm-prism-5.0.0")


def main() -> int:
    parser = argparse.ArgumentParser(description="STORM SWITCH BOX Playwright E2E smoke suite")
    parser.add_argument(
        "--exe",
        default=str(ROOT_DIR / "target" / "release" / "StormSwitchBox.exe"),
        help="Path to StormSwitchBox.exe",
    )
    parser.add_argument("--timeout", type=float, default=30.0, help="Timeout in seconds")
    args = parser.parse_args()
    run_smoke(pathlib.Path(args.exe), args.timeout)
    return 0


if __name__ == "__main__":
    sys.exit(main())

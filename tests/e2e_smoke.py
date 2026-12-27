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

    kwargs = {
        "stdout": subprocess.PIPE,
        "stderr": subprocess.PIPE,
        "text": True,
        "encoding": "utf-8",
        "errors": "replace",
        "cwd": str(ROOT_DIR),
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

            # 1. Version match across titlebar, statusbar, and state (>= 10.9.0)
            assert tuple(int(x) for x in expected_version.split(".")[:3]) >= (10, 9, 0), f"Expected >= 10.9.0, got {expected_version!r}"
            versions = page.evaluate(
                """() => ({
                    title: (document.getElementById('titleVer')?.textContent || '').trim(),
                    status: (document.getElementById('sbVer')?.textContent || '').trim(),
                    state: String(window.STORM_APP?.state?.version || '').trim()
                })"""
            )
            for k, v in versions.items():
                assert v == expected_version, f"Version mismatch in {k}: got {v!r}, expected {expected_version!r}"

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
                    const brandTitle = document.querySelector('.brand-title');
                    const brandScroll = brandTitle ? brandTitle.scrollWidth : 0;
                    const brandClient = brandTitle ? brandTitle.clientWidth : 0;
                    app.state.settings.Language = prevLang || 'en';
                    app.applyTheme();
                    return { sbWidth, multiText, multiScroll, multiClient, brandScroll, brandClient };
                }"""
            )
            assert sidebar_check["sbWidth"] >= 240, f"Sidebar width too narrow: {sidebar_check}"
            assert sidebar_check["multiText"] == "Мульти-контент", f"Expected Russian nav-multi label, got {sidebar_check['multiText']!r}"
            assert sidebar_check["multiScroll"] <= sidebar_check["multiClient"] + 1, f"Nav label truncated: {sidebar_check}"
            assert sidebar_check["brandScroll"] <= sidebar_check["brandClient"] + 1, f"Brand title truncated: {sidebar_check}"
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

            # 5. 3DS error codes (14 items)
            page.click('[data-page="catalog"]')
            page.wait_for_selector("#btnCatErrors", state="visible", timeout=5000)
            page.click("#btnCatErrors")
            page.wait_for_selector("#ecCatStrip [data-eccat='3ds']", timeout=5000)
            page.click("#ecCatStrip [data-eccat='3ds']")
            page.wait_for_function(
                "() => document.querySelectorAll('#ecList .setting-section').length === 14",
                timeout=5000,
            )
            ec_count = page.locator("#ecList .setting-section").count()
            assert ec_count == 14, f"Expected 14 3DS error codes, got {ec_count}"
            page.click("#ecClose")
            page.wait_for_selector("#modalBackdrop.hidden", state="attached", timeout=5000)

            # 6. RuTracker modal grips, default options, 8 toolbar tooltips, 3-row outname textarea, slot add/delete
            page.click("#btnQuickRuTracker")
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

            # 9. STORM HYPER VELVET 2.0.0 contract (11 dark + 11 DAY --ico-*, --f-width=1px, #ffffff buttons, #appearancePreview, auto lang, Century Gothic, 0 DAY overflow)
            page.set_viewport_size({"width": 1280, "height": 800})
            page.click("#btnQuickSettings")
            page.wait_for_selector("#appearancePreview", state="visible", timeout=5000)
            hv_dark = page.evaluate(
                """() => {
                    const cs = getComputedStyle(document.documentElement);
                    const bcs = getComputedStyle(document.body);
                    const icoNames = ['--ico-violet','--ico-indigo','--ico-sky','--ico-cyan','--ico-teal','--ico-emerald','--ico-lime','--ico-amber','--ico-orange','--ico-rose','--ico-pink'];
                    const darkIcos = icoNames.map(k => cs.getPropertyValue(k).trim()).filter(Boolean);
                    const btnColors = ['.btn-primary', '.btn-emerald', '.btn-amber', '.btn-danger'].map(sel => {
                        const el = document.querySelector(sel);
                        return el ? getComputedStyle(el).color : null;
                    });
                    const firstLang = document.querySelector('#setLang option')?.value || '';
                    const firstFont = document.querySelector('#fontPills [data-font]')?.dataset?.font || '';
                    const fontCount = document.querySelectorAll('#fontPills [data-font]').length;
                    const centBtn = document.querySelector("#fontPills [data-font='century']");
                    if (centBtn) centBtn.click();
                    const lbl = document.querySelector('#appearancePreview .hv-field-label');
                    const lblWeight = lbl ? parseInt(getComputedStyle(lbl).fontWeight || '400', 10) : 0;
                    const tiles = Array.from(document.querySelectorAll('#themeChips .hv-icon-tile'));
                    const tileHeights = tiles.map(t => Math.round(t.getBoundingClientRect().height));
                    const uniformTiles = tiles.length === 9 && (Math.max(...tileHeights) - Math.min(...tileHeights) <= 2);
                    return {
                        fWidth: cs.getPropertyValue('--f-width').trim(),
                        darkIcoCount: darkIcos.length,
                        btnColors,
                        firstLang,
                        firstFont,
                        fontCount,
                        fontFamily: getComputedStyle(document.body).fontFamily,
                        lblWeight,
                        uniformTiles,
                        hasPreview: !!document.getElementById('appearancePreview'),
                        hasSyncEco: !!document.querySelector('[data-sk="SyncEcosystemProfile"]')
                    };
                }"""
            )
            assert hv_dark["fWidth"] == "1px", f"Expected --f-width 1px, got {hv_dark['fWidth']!r}"
            assert hv_dark["darkIcoCount"] == 11, f"Expected 11 dark --ico-* tokens, got {hv_dark['darkIcoCount']}"
            assert all(c == "rgb(255, 255, 255)" for c in hv_dark["btnColors"]), f"Expected #ffffff semantic button text, got {hv_dark['btnColors']}"
            assert hv_dark["firstLang"] == "auto", f"Expected first language option 'auto', got {hv_dark['firstLang']!r}"
            assert hv_dark["firstFont"] == "century" and hv_dark["fontCount"] == 11, f"Expected 11 fonts starting with Century Gothic, got {hv_dark}"
            assert "century gothic" in hv_dark["fontFamily"].lower(), f"Expected Century Gothic active font, got {hv_dark['fontFamily']!r}"
            assert hv_dark["lblWeight"] >= 700, f"Expected bold .hv-field-label (>=700), got {hv_dark['lblWeight']}"
            assert hv_dark["uniformTiles"], f"Theme tiles not uniform 9-tile grid: {hv_dark}"
            assert hv_dark["hasPreview"] and hv_dark["hasSyncEco"], f"Missing #appearancePreview or SyncEcosystemProfile: {hv_dark}"

            # Switch to STORM DAY and verify 11 DAY --ico-* overrides and 0 overflow on 1280 and 390
            page.click("#themeChips [data-theme='day']")
            page.wait_for_timeout(120)
            hv_day = page.evaluate(
                """() => {
                    const bcs = getComputedStyle(document.body);
                    const icoNames = ['--ico-violet','--ico-indigo','--ico-sky','--ico-cyan','--ico-teal','--ico-emerald','--ico-lime','--ico-amber','--ico-orange','--ico-rose','--ico-pink'];
                    const dayIcos = icoNames.map(k => bcs.getPropertyValue(k).trim());
                    return {
                        isDay: document.body.classList.contains('theme-day'),
                        violet: bcs.getPropertyValue('--ico-violet').trim(),
                        amber: bcs.getPropertyValue('--ico-amber').trim(),
                        count: dayIcos.filter(Boolean).length,
                        overflow1280: document.documentElement.scrollWidth <= window.innerWidth
                    };
                }"""
            )
            assert hv_day["isDay"] and hv_day["count"] == 11, f"DAY theme --ico-* check failed: {hv_day}"
            assert hv_day["violet"].lower() == "#6d28d9" and hv_day["amber"].lower() == "#b45309", f"DAY --ico-* contrast mismatch: {hv_day}"
            assert hv_day["overflow1280"], "DAY theme has horizontal overflow at 1280x800"
            page.click("#btnSettingsClose")
            page.wait_for_selector("#settingsModal.hidden", state="attached", timeout=5000)

            page.set_viewport_size({"width": 390, "height": 844})
            page.wait_for_timeout(100)
            assert page.evaluate("() => document.documentElement.scrollWidth <= window.innerWidth"), "DAY theme has horizontal overflow at 390x844"

            # 10. Law 75: #sidebarResizer drag resize (224..420px) + dblclick reset to 272px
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
            page.wait_for_timeout(100)
            dragged_sb_w = page.locator("#sidebar").bounding_box()["width"]
            assert 224 <= dragged_sb_w <= 420, f"Dragged sidebar width out of 224..420 range: {dragged_sb_w}"
            assert abs(dragged_sb_w - init_sb_w) >= 30, f"Dragging #sidebarResizer did not resize sidebar: {init_sb_w} -> {dragged_sb_w}"
            resizer.dblclick()
            page.wait_for_timeout(100)
            reset_sb_w = page.locator("#sidebar").bounding_box()["width"]
            assert abs(reset_sb_w - 272) <= 2, f"Expected #sidebarResizer dblclick reset to 272px (+/-2px), got {reset_sb_w}"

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
    print(f"E2E SMOKE PASS ({expected_version}): desktop, 3DS, mobile, drop-wiring, aria-label, error-codes(14), rutracker-slots, rtl, hyper-velvet-2.0.0")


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

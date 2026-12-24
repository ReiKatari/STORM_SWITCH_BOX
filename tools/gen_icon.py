"""Generate STORM SWITCH BOX official icons and logo matching STORM READER / STORM TORRENT / STORM NES neon style."""

from __future__ import annotations

import struct
from io import BytesIO
from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter
from playwright.sync_api import sync_playwright

ROOT = Path(__file__).resolve().parent.parent
ASSETS_DIR = ROOT / "Assets"
ANDROID_RES_DIR = ROOT / "android" / "app" / "src" / "main" / "res"


def build_svg(*, rounded: bool = True, tray: bool = False) -> str:
    """Build 1024x1024 SVG: glowing Switch + isometric box wireframe + electric cyan STORM bolt."""
    if tray:
        rect_x, rect_y, rect_size, rect_rx = 20, 20, 984, 196
        rim_stroke = 12.0
        emblem_scale = 1.09
        frame_stroke = 22.0
        detail_stroke = 18.0
        bolt_scale = 1.12
    else:
        rect_x, rect_y, rect_size, rect_rx = 36, 36, 952, 190
        rim_stroke = 4.5
        emblem_scale = 1.0 if rounded else 1.05
        frame_stroke = 14.0
        detail_stroke = 9.5
        bolt_scale = 1.0

    # Symmetrical around (512, 512)
    # Left Joy-Con: x=156..292, y=300..724, rounded left corners r=74, flat inner rail x=292
    left_joycon_d = (
        "M 292 300 L 230 300 A 74 74 0 0 0 156 374 "
        "L 156 650 A 74 74 0 0 0 230 724 L 292 724 Z"
    )
    # Right Joy-Con: x=732..868, y=300..724, symmetrical rounded right corners r=74, flat inner rail x=732
    right_joycon_d = (
        "M 732 300 L 794 300 A 74 74 0 0 1 868 374 "
        "L 868 650 A 74 74 0 0 1 794 724 L 732 724 Z"
    )

    # Center Switch screen + isometric container/box chevron top & bottom
    top_chevron_d = "M 384 300 L 512 224 L 640 300"
    bottom_chevron_d = "M 384 724 L 512 800 L 640 724"

    # Subtle upper halo arcs (matching STORM READER DNA)
    spark_arc_left = "M 224 238 A 355 355 0 0 1 398 158"
    spark_arc_right = "M 626 158 A 355 355 0 0 1 800 238"

    # Iconic STORM Electric Cyan lightning bolt centered cleanly at (512, 512)
    bolt_points = "554,322 436,526 510,526 472,702 588,486 514,486"

    # Fine Joy-Con details (simplified for tray <= 24px so silhouette stays razor sharp)
    if tray:
        joycon_details = f"""
        <circle cx="224" cy="412" r="34" fill="none" stroke="url(#neonVertGrad)" stroke-width="{detail_stroke:.1f}"/>
        <circle cx="800" cy="556" r="34" fill="none" stroke="url(#neonVertGrad)" stroke-width="{detail_stroke:.1f}"/>
        """
    else:
        joycon_details = f"""
        <!-- Minus button (left) -->
        <line x1="250" y1="340" x2="274" y2="340" stroke="url(#neonVertGrad)" stroke-width="8" stroke-linecap="round"/>
        <!-- Left analog stick -->
        <circle cx="224" cy="412" r="32" fill="#0B1438" fill-opacity="0.72" stroke="url(#neonVertGrad)" stroke-width="{detail_stroke:.1f}"/>
        <circle cx="224" cy="412" r="15" fill="none" stroke="url(#neonCoreGrad)" stroke-width="4.2" opacity="0.78"/>
        <!-- Left 4-button D-pad diamond -->
        <circle cx="224" cy="516" r="11" fill="none" stroke="url(#neonVertGrad)" stroke-width="6.5"/>
        <circle cx="224" cy="580" r="11" fill="none" stroke="url(#neonVertGrad)" stroke-width="6.5"/>
        <circle cx="192" cy="548" r="11" fill="none" stroke="url(#neonVertGrad)" stroke-width="6.5"/>
        <circle cx="256" cy="548" r="11" fill="none" stroke="url(#neonVertGrad)" stroke-width="6.5"/>
        <!-- Capture button -->
        <rect x="242" y="638" width="24" height="24" rx="5" ry="5" fill="none" stroke="url(#neonVertGrad)" stroke-width="6"/>

        <!-- Plus button (right) -->
        <line x1="750" y1="340" x2="774" y2="340" stroke="url(#neonVertGrad)" stroke-width="8" stroke-linecap="round"/>
        <line x1="762" y1="328" x2="762" y2="352" stroke="url(#neonVertGrad)" stroke-width="8" stroke-linecap="round"/>
        <!-- Right ABXY diamond -->
        <circle cx="800" cy="388" r="11" fill="none" stroke="url(#neonVertGrad)" stroke-width="6.5"/>
        <circle cx="800" cy="452" r="11" fill="none" stroke="url(#neonVertGrad)" stroke-width="6.5"/>
        <circle cx="768" cy="420" r="11" fill="none" stroke="url(#neonVertGrad)" stroke-width="6.5"/>
        <circle cx="832" cy="420" r="11" fill="none" stroke="url(#neonVertGrad)" stroke-width="6.5"/>
        <!-- Right analog stick -->
        <circle cx="800" cy="556" r="32" fill="#0B1438" fill-opacity="0.72" stroke="url(#neonVertGrad)" stroke-width="{detail_stroke:.1f}"/>
        <circle cx="800" cy="556" r="15" fill="none" stroke="url(#neonCoreGrad)" stroke-width="4.2" opacity="0.78"/>
        <!-- Home button -->
        <circle cx="770" cy="650" r="13" fill="none" stroke="url(#neonVertGrad)" stroke-width="6"/>
        """

    if rounded:
        bg_block = f"""
  <g filter="url(#squircleShadow)">
    <rect x="{rect_x}" y="{rect_y}" width="{rect_size}" height="{rect_size}" rx="{rect_rx}" ry="{rect_rx}" fill="#060918"/>
  </g>"""
        clip_open = '<g clip-path="url(#squircleClip)">'
        clip_close = "</g>"
        rim_block = f"""
    <rect x="{rect_x + rim_stroke / 2:.2f}" y="{rect_y + rim_stroke / 2:.2f}"
          width="{rect_size - rim_stroke:.2f}" height="{rect_size - rim_stroke:.2f}"
          rx="{rect_rx - rim_stroke / 2:.2f}" ry="{rect_rx - rim_stroke / 2:.2f}"
          fill="none" stroke="url(#rimGrad)" stroke-width="{rim_stroke}" filter="url(#rimGlow)"/>"""
        clip_def = f"""
    <clipPath id="squircleClip">
      <rect x="{rect_x}" y="{rect_y}" width="{rect_size}" height="{rect_size}" rx="{rect_rx}" ry="{rect_rx}"/>
    </clipPath>"""
    else:
        bg_block = '<rect x="0" y="0" width="1024" height="1024" fill="#060918"/>'
        clip_open = "<g>"
        clip_close = "</g>"
        rim_block = ""
        clip_def = ""

    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024" width="1024" height="1024">
  <defs>
    <radialGradient id="topCyanGlow" cx="50%" cy="26%" r="48%">
      <stop offset="0%" stop-color="#00F0FF" stop-opacity="0.26"/>
      <stop offset="46%" stop-color="#0284C7" stop-opacity="0.11"/>
      <stop offset="100%" stop-color="#060918" stop-opacity="0"/>
    </radialGradient>

    <radialGradient id="midBlueGlow" cx="50%" cy="52%" r="44%">
      <stop offset="0%" stop-color="#3B82F6" stop-opacity="0.22"/>
      <stop offset="56%" stop-color="#1D4ED8" stop-opacity="0.09"/>
      <stop offset="100%" stop-color="#060918" stop-opacity="0"/>
    </radialGradient>

    <radialGradient id="bottomPurpleGlow" cx="50%" cy="76%" r="48%">
      <stop offset="0%" stop-color="#DF3BFF" stop-opacity="0.25"/>
      <stop offset="46%" stop-color="#7E22CE" stop-opacity="0.11"/>
      <stop offset="100%" stop-color="#060918" stop-opacity="0"/>
    </radialGradient>

    <linearGradient id="neonVertGrad" gradientUnits="userSpaceOnUse" x1="512" y1="150" x2="512" y2="850">
      <stop offset="0%" stop-color="#00F0FF"/>
      <stop offset="28%" stop-color="#0EA5E9"/>
      <stop offset="52%" stop-color="#6366F1"/>
      <stop offset="76%" stop-color="#9333EA"/>
      <stop offset="100%" stop-color="#DF3BFF"/>
    </linearGradient>

    <linearGradient id="neonCoreGrad" gradientUnits="userSpaceOnUse" x1="512" y1="150" x2="512" y2="850">
      <stop offset="0%" stop-color="#C8FFFF"/>
      <stop offset="50%" stop-color="#A5C9FF"/>
      <stop offset="100%" stop-color="#F7C2FF"/>
    </linearGradient>

    <linearGradient id="rimGrad" x1="0%" y1="0%" x2="0%" y2="100%">
      <stop offset="0%" stop-color="#00F0FF" stop-opacity="0.62"/>
      <stop offset="50%" stop-color="#3B82F6" stop-opacity="0.44"/>
      <stop offset="100%" stop-color="#DF3BFF" stop-opacity="0.62"/>
    </linearGradient>

    <linearGradient id="boltCyanGrad" x1="25%" y1="0%" x2="75%" y2="100%">
      <stop offset="0%" stop-color="#B0FFFF"/>
      <stop offset="42%" stop-color="#22F8FF"/>
      <stop offset="100%" stop-color="#00D2FF"/>
    </linearGradient>

    <filter id="squircleShadow" x="-10%" y="-10%" width="120%" height="120%">
      <feDropShadow dx="0" dy="3" stdDeviation="6" flood-color="#000000" flood-opacity="0.60"/>
    </filter>

    <filter id="rimGlow" x="-8%" y="-8%" width="116%" height="116%">
      <feGaussianBlur in="SourceGraphic" stdDeviation="4" result="b"/>
      <feMerge>
        <feMergeNode in="b"/>
        <feMergeNode in="SourceGraphic"/>
      </feMerge>
    </filter>

    <filter id="neonGlow" x="-35%" y="-35%" width="170%" height="170%">
      <feGaussianBlur in="SourceGraphic" stdDeviation="20" result="gOuter"/>
      <feGaussianBlur in="SourceGraphic" stdDeviation="7.5" result="gMid"/>
      <feGaussianBlur in="SourceGraphic" stdDeviation="2.4" result="gTight"/>
      <feMerge>
        <feMergeNode in="gOuter"/>
        <feMergeNode in="gMid"/>
        <feMergeNode in="gTight"/>
        <feMergeNode in="SourceGraphic"/>
      </feMerge>
    </filter>

    <filter id="boltGlow" x="-60%" y="-60%" width="220%" height="220%">
      <feGaussianBlur in="SourceGraphic" stdDeviation="24" result="bOuter"/>
      <feGaussianBlur in="SourceGraphic" stdDeviation="9" result="bMid"/>
      <feGaussianBlur in="SourceGraphic" stdDeviation="3" result="bInner"/>
      <feMerge>
        <feMergeNode in="bOuter"/>
        <feMergeNode in="bMid"/>
        <feMergeNode in="bInner"/>
        <feMergeNode in="SourceGraphic"/>
      </feMerge>
    </filter>

    <mask id="boltCutoutMask">
      <rect x="0" y="0" width="1024" height="1024" fill="#FFFFFF"/>
      <g transform="translate(512,512) scale({bolt_scale:.3f}) translate(-512,-512)">
        <polygon points="{bolt_points}" fill="#000000" stroke="#000000" stroke-width="24" stroke-linejoin="round"/>
      </g>
    </mask>
    {clip_def}
  </defs>

  {bg_block}

  {clip_open}
    <rect x="0" y="0" width="1024" height="1024" fill="url(#midBlueGlow)"/>
    <rect x="0" y="0" width="1024" height="1024" fill="url(#topCyanGlow)"/>
    <rect x="0" y="0" width="1024" height="1024" fill="url(#bottomPurpleGlow)"/>

    <g transform="translate(512,512) scale({emblem_scale:.3f}) translate(-512,-512)">
      <!-- Subtle dark glass fills -->
      <path d="{left_joycon_d}" fill="#0B1438" fill-opacity="0.46"/>
      <path d="{right_joycon_d}" fill="#0B1438" fill-opacity="0.46"/>
      <rect x="318" y="300" width="388" height="424" rx="24" ry="24" fill="#0B1438" fill-opacity="0.48"/>
      <path d="{top_chevron_d} Z" fill="#0B1438" fill-opacity="0.34"/>
      <path d="{bottom_chevron_d} Z" fill="#0B1438" fill-opacity="0.34"/>

      <g filter="url(#neonGlow)" mask="url(#boltCutoutMask)">
        <!-- Upper halo arcs -->
        <path d="{spark_arc_left}" fill="none" stroke="url(#neonVertGrad)" stroke-width="7" stroke-linecap="round" opacity="0.58"/>
        <path d="{spark_arc_right}" fill="none" stroke="url(#neonVertGrad)" stroke-width="7" stroke-linecap="round" opacity="0.58"/>

        <!-- Isometric box lid and base chevrons -->
        <path d="{top_chevron_d}" fill="none" stroke="url(#neonVertGrad)" stroke-width="{frame_stroke:.1f}" stroke-linejoin="round" stroke-linecap="round"/>
        <path d="{top_chevron_d}" fill="none" stroke="url(#neonCoreGrad)" stroke-width="{max(2.2, frame_stroke * 0.26):.1f}" stroke-linejoin="round" stroke-linecap="round" opacity="0.50"/>
        <path d="{bottom_chevron_d}" fill="none" stroke="url(#neonVertGrad)" stroke-width="{frame_stroke:.1f}" stroke-linejoin="round" stroke-linecap="round"/>
        <path d="{bottom_chevron_d}" fill="none" stroke="url(#neonCoreGrad)" stroke-width="{max(2.2, frame_stroke * 0.26):.1f}" stroke-linejoin="round" stroke-linecap="round" opacity="0.50"/>

        <!-- Center Switch / Box container screen -->
        <rect x="318" y="300" width="388" height="424" rx="24" ry="24" fill="none" stroke="url(#neonVertGrad)" stroke-width="{frame_stroke:.1f}" stroke-linejoin="round"/>
        <rect x="318" y="300" width="388" height="424" rx="24" ry="24" fill="none" stroke="url(#neonCoreGrad)" stroke-width="{max(2.2, frame_stroke * 0.26):.1f}" stroke-linejoin="round" opacity="0.50"/>

        <!-- Left Joy-Con -->
        <path d="{left_joycon_d}" fill="none" stroke="url(#neonVertGrad)" stroke-width="{frame_stroke:.1f}" stroke-linejoin="round" stroke-linecap="round"/>
        <path d="{left_joycon_d}" fill="none" stroke="url(#neonCoreGrad)" stroke-width="{max(2.2, frame_stroke * 0.26):.1f}" stroke-linejoin="round" opacity="0.48"/>

        <!-- Right Joy-Con -->
        <path d="{right_joycon_d}" fill="none" stroke="url(#neonVertGrad)" stroke-width="{frame_stroke:.1f}" stroke-linejoin="round" stroke-linecap="round"/>
        <path d="{right_joycon_d}" fill="none" stroke="url(#neonCoreGrad)" stroke-width="{max(2.2, frame_stroke * 0.26):.1f}" stroke-linejoin="round" opacity="0.48"/>

        {joycon_details}
      </g>

      <!-- Glowing central Electric Cyan STORM lightning bolt -->
      <g transform="translate(512,512) scale({bolt_scale:.3f}) translate(-512,-512)">
        <g filter="url(#boltGlow)">
          <polygon points="{bolt_points}" fill="#00E5FF"/>
          <polygon points="{bolt_points}" fill="url(#boltCyanGrad)"/>
        </g>
        <polygon points="{bolt_points}" fill="none" stroke="#C8FFFF" stroke-width="2.6" stroke-linejoin="round" opacity="0.86"/>
      </g>
    </g>
    {rim_block}
  {clip_close}
</svg>
"""


def render_svg(page, svg: str) -> Image.Image:
    html = (
        "<!DOCTYPE html><html><head><meta charset='utf-8'>"
        "<style>html,body{margin:0;padding:0;background:transparent;overflow:hidden;}"
        "svg{display:block;width:2048px;height:2048px;}</style></head>"
        f"<body>{svg}</body></html>"
    )
    page.set_content(html)
    png_bytes = page.screenshot(type="png", omit_background=True)
    return Image.open(BytesIO(png_bytes)).convert("RGBA")


def build_ico(hi_res: Image.Image, tray_hi_res: Image.Image, out_ico: Path) -> None:
    """Pack crisp 9-layer ICO containing all standard sizes (16..256 px)."""
    sizes = [16, 20, 24, 32, 40, 48, 64, 128, 256]
    entries = []
    payloads = []
    offset = 6 + 16 * len(sizes)

    for s in sizes:
        src = tray_hi_res if s <= 24 else hi_res
        layer = src.resize((s, s), Image.Resampling.LANCZOS)
        if s <= 48:
            layer = layer.filter(ImageFilter.UnsharpMask(radius=0.8, percent=120, threshold=2))
        buf = BytesIO()
        layer.save(buf, format="PNG", optimize=True)
        data = buf.getvalue()
        w_byte = 0 if s >= 256 else s
        h_byte = 0 if s >= 256 else s
        entry = struct.pack("<BBBBHHII", w_byte, h_byte, 0, 0, 1, 32, len(data), offset)
        entries.append(entry)
        payloads.append(data)
        offset += len(data)

    header = struct.pack("<HHH", 0, 1, len(sizes))
    out_ico.write_bytes(header + b"".join(entries) + b"".join(payloads))


def make_round_icon(full_bleed: Image.Image, size: int) -> Image.Image:
    """Apply smooth anti-aliased circular mask to full-bleed master image."""
    ss = max(512, size * 4)
    base = full_bleed.resize((ss, ss), Image.Resampling.LANCZOS).convert("RGBA")
    mask = Image.new("L", (ss, ss), 0)
    draw = ImageDraw.Draw(mask)
    draw.ellipse((0, 0, ss - 1, ss - 1), fill=255)
    base.putalpha(mask)
    return base.resize((size, size), Image.Resampling.LANCZOS)


def main() -> None:
    ASSETS_DIR.mkdir(parents=True, exist_ok=True)
    icon_svg = build_svg(rounded=True, tray=False)
    tray_svg = build_svg(rounded=True, tray=True)
    logo_svg = build_svg(rounded=False, tray=False)

    with sync_playwright() as p:
        try:
            browser = p.chromium.launch(channel="msedge")
        except Exception:
            browser = p.chromium.launch()
        page = browser.new_page(viewport={"width": 2048, "height": 2048}, device_scale_factor=1)
        hi_res = render_svg(page, icon_svg)
        tray_hi_res = render_svg(page, tray_svg)
        logo_hi_res = render_svg(page, logo_svg)
        browser.close()

    # Desktop master PNGs
    out_icon = ASSETS_DIR / "icon.png"
    out_icon_128 = ASSETS_DIR / "icon_128.png"
    out_store = ASSETS_DIR / "StoreLogo.png"
    out_logo = ROOT / "logo.png"

    hi_res.resize((1024, 1024), Image.Resampling.LANCZOS).save(out_icon, format="PNG", optimize=True)
    hi_res.resize((128, 128), Image.Resampling.LANCZOS).save(out_icon_128, format="PNG", optimize=True)
    logo_hi_res.resize((1024, 1024), Image.Resampling.LANCZOS).save(out_store, format="PNG", optimize=True)
    logo_hi_res.resize((512, 512), Image.Resampling.LANCZOS).save(out_logo, format="PNG", optimize=True)

    # 9-layer Windows ICOs (both locations identical)
    out_app_ico = ASSETS_DIR / "AppIcon.ico"
    out_root_ico = ROOT / "storm_switch_box.ico"
    build_ico(hi_res, tray_hi_res, out_app_ico)
    out_root_ico.write_bytes(out_app_ico.read_bytes())

    # Android launcher & drawable icons (crisp RGBA, zero posterization)
    drawable_logo = ANDROID_RES_DIR / "drawable" / "app_logo.png"
    drawable_logo.parent.mkdir(parents=True, exist_ok=True)
    hi_res.resize((256, 256), Image.Resampling.LANCZOS).save(drawable_logo, format="PNG", optimize=True)

    densities = {
        "mipmap-mdpi": 48,
        "mipmap-hdpi": 72,
        "mipmap-xhdpi": 96,
        "mipmap-xxhdpi": 144,
        "mipmap-xxxhdpi": 192,
    }
    for folder, sz in densities.items():
        d = ANDROID_RES_DIR / folder
        d.mkdir(parents=True, exist_ok=True)
        hi_res.resize((sz, sz), Image.Resampling.LANCZOS).save(d / "ic_launcher.png", format="PNG", optimize=True)
        make_round_icon(logo_hi_res, sz).save(d / "ic_launcher_round.png", format="PNG", optimize=True)

    # Verify ICO layers
    for ico_path in (out_app_ico, out_root_ico):
        raw = ico_path.read_bytes()
        _, _, count = struct.unpack("<HHH", raw[:6])
        layers = [struct.unpack("<BB", raw[6 + i * 16 : 8 + i * 16])[0] or 256 for i in range(count)]
        print(f"ICO: {ico_path.relative_to(ROOT)} ({len(raw)} B) - {count} layers: {layers}")

    for p_out in (out_icon, out_icon_128, out_store, out_logo, drawable_logo):
        print(f"PNG: {p_out.relative_to(ROOT)} ({p_out.stat().st_size} B)")


if __name__ == "__main__":
    main()

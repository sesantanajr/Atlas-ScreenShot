#!/usr/bin/env python3
"""Pure-Pillow generator for Atlas ScreenShot cover art (1774x887 & 1280x640) and Windows icon (app.ico & app-256.png)."""
from __future__ import annotations

import argparse
import math
from pathlib import Path
from PIL import Image, ImageChops, ImageDraw, ImageFilter, ImageFont

REPO = Path(__file__).resolve().parents[1]
CINZEL_PATH = Path("/opt/atlas-ai/docs/assets/capa/Cinzel-wght.ttf")
SANS_REG = Path("/usr/share/fonts/truetype/crosextra/Carlito-Regular.ttf")
SANS_BOLD = Path("/usr/share/fonts/truetype/crosextra/Carlito-Bold.ttf")

SS = 3  # supersampling factor for razor-sharp anti-aliased typography

TITULO = "ATLAS SCREENSHOT"
APOIO_L = "CAPTURA DE TELA E ANOTAÇÃO"
APOIO_R = "WINDOWS & INTUNE"
VALOR = "PrintScreen, área, janela, passos 1·2·3, MSI e políticas ADMX"

GOLD = (226, 188, 112)
TEAL = (172, 211, 203)
IVORY = (228, 220, 202)


def load_cinzel(size: int, weight: int = 700) -> ImageFont.FreeTypeFont:
    f = ImageFont.truetype(str(CINZEL_PATH), size)
    try:
        f.set_variation_by_axes([weight])
    except Exception:
        pass
    return f


def load_sans(size: int, bold: bool = False) -> ImageFont.FreeTypeFont:
    p = SANS_BOLD if bold and SANS_BOLD.exists() else SANS_REG
    return ImageFont.truetype(str(p), size)


def draw_tracked_text(draw: ImageDraw.ImageDraw, text: str, font: ImageFont.FreeTypeFont,
                      cx: float, base_y: float, tracking: float, fill) -> tuple[float, float, float]:
    widths = [font.getlength(ch) for ch in text]
    total = sum(widths) + tracking * max(0, len(text) - 1)
    x = cx - total / 2.0
    x0 = x
    for i, ch in enumerate(text):
        draw.text((x, base_y), ch, font=font, fill=fill, anchor="ls")
        x += widths[i] + tracking
    hb = font.getbbox("H", anchor="ls")
    cap_h = (hb[3] - hb[1]) if hb else font.size * 0.72
    return x0, x0 + total, cap_h


def create_carved_gold_title(text: str, width_px: int, font_size: int, tracking: float) -> tuple[Image.Image, int, int]:
    """Render supersampled Cinzel title with metallic bevel highlight, dark outline, glow halo, and drop shadow."""
    ss_size = font_size * SS
    font = load_cinzel(ss_size, 700)
    ss_track = tracking * SS
    widths = [font.getlength(ch) for ch in text]
    total_w = sum(widths) + ss_track * max(0, len(text) - 1)
    # Fit exactly to requested width_px
    scale = (width_px * SS) / max(total_w, 1.0)
    ss_size = max(12, round(ss_size * scale))
    font = load_cinzel(ss_size, 700)
    ss_track = ss_track * scale
    widths = [font.getlength(ch) for ch in text]
    total_w = sum(widths) + ss_track * max(0, len(text) - 1)

    asc, desc = font.getmetrics()
    pad = 90 * SS
    cw = int(total_w + pad * 2)
    ch = int(asc + desc + pad * 2)
    base_y = pad + asc

    mask = Image.new("L", (cw, ch), 0)
    md = ImageDraw.Draw(mask)
    x = pad
    for i, c in enumerate(text):
        md.text((x, base_y), c, font=font, fill=255, anchor="ls")
        x += widths[i] + ss_track

    # Metallic vertical + top-left bevel shading using shifted blurred masks
    grad = Image.new("RGBA", (cw, ch), (0, 0, 0, 0))
    gd = ImageDraw.Draw(grad)
    y_top = pad
    y_bot = base_y + desc // 3
    span = max(1, y_bot - y_top)
    ramp = [
        (0.00, (255, 245, 210)),
        (0.28, (244, 214, 144)),
        (0.54, (214, 166, 82)),
        (0.76, (164, 114, 42)),
        (1.00, (112, 72, 24)),
    ]
    for y in range(max(0, y_top - 10), min(ch, y_bot + 10)):
        t = min(1.0, max(0.0, (y - y_top) / span))
        for k in range(len(ramp) - 1):
            t0, c0 = ramp[k]
            t1, c1 = ramp[k + 1]
            if t0 <= t <= t1:
                f = (t - t0) / max(t1 - t0, 1e-6)
                col = tuple(int(c0[j] * (1 - f) + c1[j] * f) for j in range(3)) + (255,)
                gd.line([(0, y), (cw, y)], fill=col)
                break

    # Bevel specular ridge (top-left bright, bottom-right warm bronze)
    hi = ImageChops.offset(mask, -2 * SS, -2 * SS)
    hi = ImageChops.subtract(mask, hi).filter(ImageFilter.GaussianBlur(1.4 * SS))
    lo = ImageChops.offset(mask, 2 * SS, 2 * SS)
    lo = ImageChops.subtract(mask, lo).filter(ImageFilter.GaussianBlur(1.4 * SS))

    gold_layer = Image.new("RGBA", (cw, ch), (0, 0, 0, 0))
    gold_layer.paste(grad, (0, 0), mask)
    bright = Image.new("RGBA", (cw, ch), (255, 248, 224, 140))
    gold_layer = Image.alpha_composite(gold_layer, Image.composite(bright, Image.new("RGBA", (cw, ch), (0, 0, 0, 0)), hi))
    dark_bev = Image.new("RGBA", (cw, ch), (42, 24, 6, 130))
    gold_layer = Image.alpha_composite(gold_layer, Image.composite(dark_bev, Image.new("RGBA", (cw, ch), (0, 0, 0, 0)), lo))
    gold_layer.putalpha(mask)

    # Fine dark outline around letters
    outline_mask = mask.filter(ImageFilter.MaxFilter(2 * SS + 1))
    outline = Image.new("RGBA", (cw, ch), (28, 18, 5, 220))
    outline.putalpha(outline_mask.point(lambda p: int(p * 0.85)))

    # Warm golden halo + drop shadow
    halo_mask = mask.filter(ImageFilter.GaussianBlur(18 * SS))
    halo = Image.new("RGBA", (cw, ch), (232, 182, 98, 255))
    halo.putalpha(halo_mask.point(lambda p: int(p * 0.22)))

    shadow_mask = ImageChops.offset(mask, 3 * SS, 6 * SS).filter(ImageFilter.GaussianBlur(6 * SS))
    shadow = Image.new("RGBA", (cw, ch), (0, 0, 0, 255))
    shadow.putalpha(shadow_mask.point(lambda p: int(p * 0.85)))

    comp = Image.alpha_composite(halo, shadow)
    comp = Image.alpha_composite(comp, outline)
    comp = Image.alpha_composite(comp, gold_layer)

    out_w, out_h = cw // SS, ch // SS
    hb = font.getbbox("H", anchor="ls")
    cap_h = round(((hb[3] - hb[1]) if hb else ss_size * 0.72) / SS)
    return comp.resize((out_w, out_h), Image.LANCZOS), round(base_y / SS), cap_h


def draw_ornament_rule(img: Image.Image, cx: int, y: int, half_w: int, r: float, scale: float) -> None:
    overlay = Image.new("RGBA", img.size, (0, 0, 0, 0))
    d = ImageDraw.Draw(overlay)
    start_x = int(r * 4.0)
    thick = max(1, round(1.8 * scale))
    for side in (-1, 1):
        for dist in range(start_x, half_w):
            t = (dist - start_x) / max(1, half_w - start_x)
            alpha = int(240 * ((1.0 - t) ** 1.65) * min(1.0, (dist - start_x) / 3.0))
            if alpha <= 2:
                continue
            x = cx + side * dist
            d.line([(x, y - thick // 2), (x, y + thick // 2)], fill=GOLD + (alpha,))
        px = cx + side * int(r * 2.65)
        pr = max(1.5, 2.0 * scale)
        d.ellipse([px - pr, y - pr, px + pr, y + pr], fill=GOLD + (240,))

    # Faceted diamond center
    top = (cx, y - r)
    right = (cx + r, y)
    bot = (cx, y + r)
    left = (cx - r, y)
    mid = (cx - 0.14 * r, y - 0.14 * r)
    d.polygon([top, right, bot, left], outline=(30, 20, 6, 220))
    d.polygon([top, left, mid], fill=(252, 234, 174, 255))
    d.polygon([top, right, mid], fill=(228, 190, 112, 255))
    d.polygon([bot, right, mid], fill=(148, 102, 40, 255))
    d.polygon([bot, left, mid], fill=(196, 150, 74, 255))
    img.alpha_composite(overlay)


def compose_cover(base_rgb: Image.Image, width: int, height: int, cx: int, base_title_y: int,
                  title_w: int, value_lines: tuple[str, ...], scale: float) -> Image.Image:
    im = base_rgb.resize((width, height), Image.LANCZOS).convert("RGBA")

    # Subtle dark right-sky readability scrim (preserves art on the left, deepens sky under text)
    scrim = Image.new("RGBA", (width, height), (0, 0, 0, 0))
    sd = ImageDraw.Draw(scrim)
    for x in range(int(width * 0.48), width):
        t = (x - width * 0.48) / (width * 0.18)
        a = int(min(1.0, max(0.0, t)) * 62)
        sd.line([(x, 0), (x, int(height * 0.72))], fill=(3, 8, 15, a))
    im = Image.alpha_composite(im, scrim.filter(ImageFilter.GaussianBlur(24)))

    title_img, title_base_local, cap_h = create_carved_gold_title(TITULO, title_w, int(86 * scale), 3.6 * scale)
    tx = cx - title_img.width // 2
    ty = base_title_y - title_base_local
    im.alpha_composite(title_img, (tx, ty))
    title_top = base_title_y - cap_h

    # Overline + Value lines rendered at 2x supersampling
    txt = Image.new("RGBA", (width * 2, height * 2), (0, 0, 0, 0))
    td = ImageDraw.Draw(txt)
    f_over = load_sans(round(19 * scale * 2), bold=True)
    over_track = 2.6 * scale * 2
    wl = sum(f_over.getlength(c) for c in APOIO_L) + over_track * (len(APOIO_L) - 1)
    wr = sum(f_over.getlength(c) for c in APOIO_R) + over_track * (len(APOIO_R) - 1)
    gap_d = 42 * scale * 2
    tot_over = wl + gap_d + wr
    over_y = (title_top - int(32 * scale)) * 2
    x_start = cx * 2 - tot_over / 2.0

    draw_tracked_text(td, APOIO_L, f_over, x_start + wl / 2.0, over_y, over_track, TEAL + (242,))
    draw_tracked_text(td, APOIO_R, f_over, x_start + wl + gap_d + wr / 2.0, over_y, over_track, TEAL + (242,))
    # Gold diamond separator
    dx = x_start + wl + gap_d / 2.0
    dy = over_y - 12 * scale
    dr = 6.5 * scale
    td.polygon([(dx, dy - dr), (dx + dr, dy), (dx, dy + dr), (dx - dr, dy)], fill=GOLD + (255,))

    # Value line(s)
    y_rule = base_title_y + int(32 * scale)
    f_val = load_sans(round(22 * scale * 2), bold=False)
    for idx, line_txt in enumerate(value_lines):
        vy = (y_rule + int(42 * scale) + idx * int(30 * scale)) * 2
        draw_tracked_text(td, line_txt, f_val, cx * 2, vy, 0.35 * scale * 2, IVORY + (240,))

    im.alpha_composite(txt.resize((width, height), Image.LANCZOS))
    draw_ornament_rule(im, cx, y_rule, int(245 * scale), 6.2 * scale, scale)
    return im.convert("RGB")


def fit_cover_base(raw_path: Path, target_w: int = 1774, target_h: int = 887) -> Image.Image:
    im = Image.open(raw_path).convert("RGB")
    w, h = im.size
    target_ratio = target_w / target_h
    src_ratio = w / h
    if src_ratio > target_ratio:
        new_w = round(h * target_ratio)
        im = im.crop((0, 0, new_w, h))
    else:
        new_h = round(w / target_ratio)
        top = max(0, (h - new_h) // 2)
        im = im.crop((0, top, w, top + new_h))
    return im.resize((target_w, target_h), Image.LANCZOS)


def generate_cover(raw_path: Path) -> None:
    base = fit_cover_base(raw_path, 1774, 887)
    base_dst = REPO / "docs" / "assets" / "capa" / "atlas-screenshot-cover-base.jpg"
    base_dst.parent.mkdir(parents=True, exist_ok=True)
    base.save(base_dst, "JPEG", quality=93, subsampling=0, optimize=True)

    cover = compose_cover(base, 1774, 887, cx=1340, base_title_y=390, title_w=735,
                          value_lines=(VALOR,), scale=1.0)
    social = compose_cover(base, 1280, 640, cx=965, base_title_y=260, title_w=525,
                           value_lines=("PrintScreen, área, janela, passos 1·2·3,", "MSI e políticas ADMX para Intune"),
                           scale=1280 / 1774)

    cover_out = REPO / "docs" / "assets" / "atlas-screenshot-cover.jpg"
    social_out = REPO / "docs" / "assets" / "atlas-screenshot-social.jpg"
    cover.save(cover_out, "JPEG", quality=92, subsampling=0, optimize=True, progressive=True)
    social.save(social_out, "JPEG", quality=92, subsampling=0, optimize=True, progressive=True)
    print(f"Generated cover: {cover_out} ({cover_out.stat().st_size} bytes)")
    print(f"Generated social: {social_out} ({social_out.stat().st_size} bytes)")


def generate_app_icon() -> None:
    """Create crisp sapphire-navy squircle icon with cyan crop brackets, golden lens reticle, and step badge."""
    size = 512
    bg = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    px = bg.load()
    for y in range(size):
        v = y / size
        for x in range(size):
            u = x / size
            r = 10 + 18 * u + 16 * v
            g = 22 + 38 * u + 44 * v
            b = 58 + 98 * u + 112 * v
            glow = math.exp(-(((u - 0.25) / 0.42) ** 2 + ((v - 0.20) / 0.42) ** 2))
            r += 24 * glow
            g += 110 * glow
            b += 140 * glow
            gg = math.exp(-(((u - 0.78) / 0.35) ** 2 + ((v - 0.78) / 0.35) ** 2))
            r += 72 * gg
            g += 46 * gg
            b += 10 * gg
            px[x, y] = (min(255, int(r)), min(255, int(g)), min(255, int(b)), 255)

    mask = Image.new("L", (size, size), 0)
    pad = 24
    ImageDraw.Draw(mask).rounded_rectangle([pad, pad, size - pad, size - pad], radius=112, fill=255)
    bg.putalpha(mask)

    rim = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    ImageDraw.Draw(rim).rounded_rectangle([pad + 3, pad + 3, size - pad - 3, size - pad - 3],
                                          radius=110, outline=(125, 211, 252, 95), width=5)
    bg = Image.alpha_composite(bg, rim)

    fg = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    d = ImageDraw.Draw(fg)
    d.rounded_rectangle([122, 132, 382, 360], radius=24, fill=(11, 21, 46, 160),
                        outline=(56, 210, 245, 165), width=4)

    bw, bl = 16, 58
    c_cyan = (125, 226, 255, 255)
    x0, y0, x1, y1 = 98, 106, 408, 390
    d.line([(x0, y0 + bl), (x0, y0), (x0 + bl, y0)], fill=c_cyan, width=bw)
    d.line([(x1 - bl, y0), (x1, y0), (x1, y0 + bl)], fill=c_cyan, width=bw)
    d.line([(x0, y1 - bl), (x0, y1), (x0 + bl, y1)], fill=c_cyan, width=bw)
    d.line([(x1 - bl, y1), (x1, y1), (x1, y1 - bl)], fill=c_cyan, width=bw)
    for px_c, py_c in [(x0, y0 + bl), (x0 + bl, y0), (x1 - bl, y0), (x1, y0 + bl),
                       (x0, y1 - bl), (x0 + bl, y1), (x1 - bl, y1), (x1, y1 - bl),
                       (x0, y0), (x1, y0), (x0, y1), (x1, y1)]:
        d.ellipse([px_c - bw // 2, py_c - bw // 2, px_c + bw // 2, py_c + bw // 2], fill=c_cyan)

    cx, cy = 252, 246
    r_out, r_in = 76, 42
    d.ellipse([cx - r_out, cy - r_out, cx + r_out, cy + r_out], outline=(245, 200, 108, 255), width=11)
    d.ellipse([cx - r_in, cy - r_in, cx + r_in, cy + r_in], fill=(56, 189, 248, 55),
              outline=(255, 234, 174, 240), width=6)
    for dx, dy in [(1, 0), (-1, 0), (0, 1), (0, -1)]:
        d.line([(cx + dx * (r_out - 13), cy + dy * (r_out - 13)),
                (cx + dx * (r_out + 18), cy + dy * (r_out + 18))],
               fill=(255, 232, 168, 255), width=8)
    d.ellipse([cx - 11, cy - 11, cx + 11, cy + 11], fill=(255, 245, 212, 255))

    # Golden numbered step badge "1"
    bx, by, br = 372, 138, 34
    d.ellipse([bx - br - 4, by - br - 4, bx + br + 4, by + br + 4], fill=(10, 18, 38, 225))
    d.ellipse([bx - br, by - br, bx + br, by + br], fill=(232, 174, 58, 255), outline=(255, 244, 210, 255), width=5)
    d.line([(bx, by - 16), (bx, by + 16)], fill=(18, 24, 38, 255), width=9)
    d.line([(bx - 10, by - 8), (bx, by - 16)], fill=(18, 24, 38, 255), width=7)
    d.line([(bx - 11, by + 16), (bx + 11, by + 16)], fill=(18, 24, 38, 255), width=7)

    out = Image.alpha_composite(bg, fg.filter(ImageFilter.GaussianBlur(7)))
    out = Image.alpha_composite(out, fg)

    png256 = out.resize((256, 256), Image.LANCZOS)
    assets_dir = REPO / "src" / "AtlasScreenShot" / "Assets"
    docs_assets = REPO / "docs" / "assets"
    assets_dir.mkdir(parents=True, exist_ok=True)
    docs_assets.mkdir(parents=True, exist_ok=True)
    png256.save(assets_dir / "app-256.png", "PNG", optimize=True)
    png256.save(docs_assets / "app-256.png", "PNG", optimize=True)

    ico_path = assets_dir / "app.ico"
    out.save(ico_path, format="ICO", sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)])
    print(f"Generated icon: {ico_path} ({ico_path.stat().st_size} bytes)")


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--icon", action="store_true")
    ap.add_argument("--cover", type=Path)
    args = ap.parse_args()
    if args.icon:
        generate_app_icon()
    if args.cover:
        generate_cover(args.cover)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

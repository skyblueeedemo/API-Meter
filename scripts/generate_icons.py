"""
Generate app icon (ICO) and tray icon (PNG) for API-Meter.
Run: python scripts/generate_icons.py
"""

from PIL import Image, ImageDraw, ImageFont, ImageFilter
import math
import os

OUT_DIR = os.path.join(os.path.dirname(__file__), '..', 'src-tauri', 'icons')
os.makedirs(OUT_DIR, exist_ok=True)


def draw_rounded_rect(draw, xy, radius, fill):
    x0, y0, x1, y1 = xy
    draw.rectangle([x0 + radius, y0, x1 - radius, y1], fill=fill)
    draw.rectangle([x0, y0 + radius, x1, y1 - radius], fill=fill)
    draw.pieslice([x0, y0, x0 + 2 * radius, y0 + 2 * radius], 180, 270, fill=fill)
    draw.pieslice([x1 - 2 * radius, y0, x1, y0 + 2 * radius], 270, 360, fill=fill)
    draw.pieslice([x0, y1 - 2 * radius, x0 + 2 * radius, y1], 90, 180, fill=fill)
    draw.pieslice([x1 - 2 * radius, y1 - 2 * radius, x1, y1], 0, 90, fill=fill)


def lerp_color(c1, c2, t):
    return tuple(int(a + (b - a) * t) for a, b in zip(c1, c2))


def make_app_icon(size):
    """Create the main app icon at given size."""
    img = Image.new('RGBA', (size, size), (0, 0, 0, 0))
    draw = ImageDraw.Draw(img)
    s = size

    # --- Background: gradient rounded rect ---
    pad = max(1, s // 16)
    radius = max(2, s // 5)
    color_top = (15, 23, 42)       # #0f172a (slate-900)
    color_bottom = (30, 58, 138)   # #1e3a8a (blue-900)

    # Draw gradient rows
    for y in range(pad, s - pad):
        t = (y - pad) / max(1, s - 2 * pad - 1)
        color = lerp_color(color_top, color_bottom, t)
        draw.line([(pad, y), (s - pad, y)], fill=color)

    # Rounded corners mask
    mask = Image.new('L', (s, s), 0)
    mask_draw = ImageDraw.Draw(mask)
    draw_rounded_rect(mask_draw, (pad, pad, s - pad - 1, s - pad - 1), radius, 255)
    img.putalpha(mask)

    # Subtle highlight at top
    for i in range(max(1, s // 8)):
        alpha = int(20 * (1 - i / (s // 8)))
        y = pad + radius + i
        if y < s // 3:
            draw.line([(pad + radius, y), (s - pad - radius, y)],
                      fill=(255, 255, 255, alpha))

    cx, cy = s // 2, s // 2

    # --- Gauge arc ---
    gauge_r = int(s * 0.30)
    gauge_cy = cy + int(s * 0.04)
    arc_width = max(2, s // 16)
    bbox = [cx - gauge_r, gauge_cy - gauge_r, cx + gauge_r, gauge_cy + gauge_r]

    # Background arc (dim)
    draw.arc(bbox, 210, 330, fill=(71, 85, 105), width=arc_width)

    # Colored segments: green -> yellow -> red
    seg_w = max(3, s // 12)
    draw.arc(bbox, 210, 255, fill=(52, 211, 153), width=seg_w)    # emerald-400
    draw.arc(bbox, 255, 300, fill=(250, 204, 21), width=seg_w)    # yellow-400
    draw.arc(bbox, 300, 330, fill=(248, 113, 113), width=seg_w)   # red-400

    # Tick marks
    tick_count = 9
    for i in range(tick_count + 1):
        angle = math.radians(210 + i * (120 / tick_count))
        inner_r = gauge_r - max(2, s // 20)
        outer_r = gauge_r + max(1, s // 30)
        ix = cx + int(inner_r * math.cos(angle))
        iy = gauge_cy + int(inner_r * math.sin(angle))
        ox = cx + int(outer_r * math.cos(angle))
        oy = gauge_cy + int(outer_r * math.sin(angle))
        draw.line([(ix, iy), (ox, oy)], fill=(148, 163, 184, 150), width=max(1, s // 48))

    # Needle (pointing to ~75%)
    needle_len = int(s * 0.24)
    needle_angle = math.radians(300)
    nx = cx + int(needle_len * math.cos(needle_angle))
    ny = gauge_cy + int(needle_len * math.sin(needle_angle))
    needle_w = max(2, s // 20)

    # Needle shadow
    draw.line([(cx + 1, gauge_cy + 1), (nx + 1, ny + 1)],
              fill=(0, 0, 0, 60), width=needle_w)
    # Needle body
    draw.line([(cx, gauge_cy), (nx, ny)],
              fill=(255, 255, 255, 230), width=needle_w)

    # Center pivot
    pivot_r = max(2, s // 14)
    draw.ellipse([cx - pivot_r, gauge_cy - pivot_r, cx + pivot_r, gauge_cy + pivot_r],
                 fill=(255, 255, 255, 200))
    pivot_r2 = max(1, s // 28)
    draw.ellipse([cx - pivot_r2, gauge_cy - pivot_r2, cx + pivot_r2, gauge_cy + pivot_r2],
                 fill=(30, 58, 138))

    # --- "API" text ---
    if s >= 48:
        font_size = max(7, s // 7)
        try:
            font = ImageFont.truetype("arial.ttf", font_size)
        except (OSError, IOError):
            font = ImageFont.load_default()

        text = "API"
        bbox_text = draw.textbbox((0, 0), text, font=font)
        tw = bbox_text[2] - bbox_text[0]
        tx = cx - tw // 2
        ty = int(s * 0.72)
        # Shadow
        draw.text((tx + 1, ty + 1), text, fill=(0, 0, 0, 60), font=font)
        draw.text((tx, ty), text, fill=(224, 231, 255, 220), font=font)

    return img


def make_tray_icon(size=32):
    """Create system tray icon - simpler design for small sizes."""
    img = Image.new('RGBA', (size, size), (0, 0, 0, 0))
    draw = ImageDraw.Draw(img)
    s = size

    # Circular gradient background
    color_center = (30, 58, 138)
    color_edge = (15, 23, 42)
    cx, cy = s // 2, s // 2
    r = s // 2

    for y in range(s):
        for x in range(s):
            dist = math.sqrt((x - cx) ** 2 + (y - cy) ** 2)
            if dist <= r:
                t = dist / r
                color = lerp_color(color_center, color_edge, t)
                img.putpixel((x, y), (*color, 255))

    # Smooth edges
    mask = Image.new('L', (s, s), 0)
    mask_draw = ImageDraw.Draw(mask)
    mask_draw.ellipse([0, 0, s - 1, s - 1], fill=255)
    img.putalpha(mask)

    # Gauge arc
    gauge_r = int(s * 0.30)
    gauge_cy = cy + max(1, s // 16)
    arc_w = max(1, s // 8)
    bbox = [cx - gauge_r, gauge_cy - gauge_r, cx + gauge_r, gauge_cy + gauge_r]

    draw.arc(bbox, 210, 255, fill=(52, 211, 153, 200), width=arc_w)
    draw.arc(bbox, 255, 300, fill=(250, 204, 21, 200), width=arc_w)
    draw.arc(bbox, 300, 330, fill=(248, 113, 113, 200), width=arc_w)

    # Needle
    needle_len = int(s * 0.20)
    angle = math.radians(290)
    nx = cx + int(needle_len * math.cos(angle))
    ny = gauge_cy + int(needle_len * math.sin(angle))
    draw.line([(cx, gauge_cy), (nx, ny)], fill=(255, 255, 255, 220), width=max(1, s // 10))

    # Center dot
    dot_r = max(1, s // 9)
    draw.ellipse([cx - dot_r, gauge_cy - dot_r, cx + dot_r, gauge_cy + dot_r],
                 fill=(255, 255, 255, 200))

    return img


def save_ico(images, path):
    """Save a list of PIL Images as a multi-size ICO file."""
    ico_images = []
    for img in images:
        if img.mode != 'RGBA':
            img = img.convert('RGBA')
        ico_images.append(img)

    # Pillow requires the first image to be the largest — sort descending
    ico_images.sort(key=lambda img: img.size[0], reverse=True)

    sizes = [(img.size[0], img.size[1]) for img in ico_images]
    ico_images[0].save(
        path,
        format='ICO',
        sizes=sizes,
        append_images=ico_images[1:]
    )


def main():
    # Generate app icon (multi-size ICO)
    ico_sizes = [16, 24, 32, 48, 64, 128, 256]
    icons = [make_app_icon(s) for s in ico_sizes]

    ico_path = os.path.join(OUT_DIR, 'icon.ico')
    save_ico(icons, ico_path)
    print(f"Created {ico_path} ({os.path.getsize(ico_path)} bytes)")

    # Also save individual PNGs
    for size in [32, 128, 256]:
        png_path = os.path.join(OUT_DIR, f'icon-{size}x{size}.png')
        make_app_icon(size).save(png_path, format='PNG')
        print(f"Created {png_path}")

    # Generate tray icon (PNG)
    for size in [16, 32]:
        tray_path = os.path.join(OUT_DIR, f'tray-icon-{size}.png')
        make_tray_icon(size).save(tray_path, format='PNG')
        print(f"Created {tray_path}")

    # Tray icon ICO
    tray_icons = [make_tray_icon(s) for s in [16, 32, 48]]
    tray_ico_path = os.path.join(OUT_DIR, 'tray-icon.ico')
    save_ico(tray_icons, tray_ico_path)
    print(f"Created {tray_ico_path} ({os.path.getsize(tray_ico_path)} bytes)")

    print("Done!")


if __name__ == '__main__':
    main()

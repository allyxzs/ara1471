#!/usr/bin/env python3
"""Generate print.png and demo.gif for ARA 1471 (PIL only, offline, deterministic).

Reflects the real UI: dark premium volunteer badge board, pink #f472b6
circular medals with progress rings per citizen-science project.
"""
import math
import os

from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ACCENT = (244, 114, 182)  # #f472b6
ACCENT2 = (232, 121, 249)
PROJECTS = [
    ("Nebula Sketch", 101.6, 5),
    ("Asteroid Watch", 96.5, 4),
    ("Galaxy Quest", 80.4, 5),
    ("Exoplanet Hunt", 63.9, 5),
    ("Variable Stars", 39.0, 3),
    ("Comet Census", 12.8, 2),
]


def font(size, bold=False):
    name = "DejaVuSans-Bold.ttf" if bold else "DejaVuSans.ttf"
    path = f"/usr/share/fonts/truetype/dejavu/{name}"
    if os.path.exists(path):
        return ImageFont.truetype(path, size)
    return ImageFont.load_default()


def star(d, cx, cy, r, fill):
    pts = []
    for i in range(10):
        ang = -math.pi / 2 + i * math.pi / 5
        rad = r if i % 2 == 0 else r * 0.45
        pts.append((cx + rad * math.cos(ang), cy + rad * math.sin(ang)))
    d.polygon(pts, fill=fill)


def frame(t=0.0):
    W, H = 1200, 750
    img = Image.new("RGB", (W, H), (20, 6, 15))
    d = ImageDraw.Draw(img, "RGBA")
    for y in range(H):
        d.line([(0, y), (W, y)], fill=(20 + int(14 * y / H), 6, 15 + int(16 * y / H)))
    d.ellipse([-200, -240, 420, 320], fill=ACCENT + (52,))
    d.ellipse([830, 430, 1380, 920], fill=ACCENT2 + (40,))
    for i in range(46):  # deterministic starfield
        x = (i * 173) % W
        y = (i * 97) % H
        r = 1 + (i % 3)
        d.ellipse([x - r, y - r, x + r, y + r], fill=(251, 207, 232, 120))
    # top bar
    d.rounded_rectangle([48, 36, 580, 92], 28, fill=(255, 255, 255, 18), outline=(255, 255, 255, 45))
    d.text((72, 50), "ARA 1471 · Citizen Science Sky", font=font(25, True), fill=(253, 242, 248))
    for i, lab in enumerate(["EN", "PT", "ES"]):
        x = 930 + i * 72
        d.rounded_rectangle([x, 36, x + 60, 92], 28, fill=ACCENT if i == 0 else (255, 255, 255, 20))
        d.text((x + 16, 52), lab, font=font(20, True), fill=(59, 10, 36) if i == 0 else (252, 231, 243))
    d.text((52, 116), "Volunteer badge board", font=font(32, True), fill=(253, 242, 248))
    # badge board panel
    d.rounded_rectangle([48, 172, 800, 700], 32, fill=(255, 255, 255, 15), outline=(255, 255, 255, 48), width=2)
    for i, (name, pct, badges) in enumerate(PROJECTS):
        cx = 178 + (i % 3) * 248
        cy = 292 + (i // 3) * 248
        shown = min(100.0, pct) * (0.55 + 0.45 * t)
        # medal ring: track + progress arc
        d.ellipse([cx - 74, cy - 74, cx + 74, cy + 74], outline=(255, 255, 255, 42), width=15)
        d.arc([cx - 74, cy - 74, cx + 74, cy + 74], -90, -90 + 360 * shown / 100,
              fill=ACCENT + (255,), width=15)
        d.ellipse([cx - 54, cy - 54, cx + 54, cy + 54], fill=(29, 10, 24, 255),
                  outline=ACCENT + (160,), width=2)
        star(d, cx, cy - 18, 17, ACCENT + (255,))
        label = f"{pct:.1f}%"
        d.text((cx - d.textlength(label, font=font(23, True)) / 2, cy + 8), label,
               font=font(23, True), fill=(255, 255, 255))
        d.text((cx - d.textlength(name, font=font(19, True)) / 2, cy + 88), name,
               font=font(19, True), fill=(253, 242, 248))
        for b in range(6):  # badge dots
            bx = cx - 55 + b * 22
            earned = b < badges
            d.ellipse([bx - 8, cy + 118, bx + 8, cy + 134],
                      fill=ACCENT + (255,) if earned else (255, 255, 255, 30),
                      outline=ACCENT + (200,) if earned else (255, 255, 255, 60), width=2)
    # side totals
    cards = [("CONTRIBUTIONS", "99,840"), ("VOLUNTEERS", "5,140"),
             ("OVERALL", "78.0%"), ("BADGES", "24")]
    for i, (lab, val) in enumerate(cards):
        y = 172 + i * 136
        d.rounded_rectangle([832, y, 1152, y + 116], 28, fill=(255, 255, 255, 17),
                            outline=(244, 114, 182, 90), width=2)
        d.text((862, y + 18), lab, font=font(18, True), fill=(249, 168, 212))
        d.text((862, y + 48), val, font=font(40, True), fill=(255, 255, 255))
    return img


def main():
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    frame(1.0).save(os.path.join(ROOT, "assets", "print.png"))
    frames = [frame(i / 11) for i in range(12)]
    frames[0].save(os.path.join(ROOT, "assets", "demo.gif"), save_all=True,
                   append_images=frames[1:], duration=140, loop=0)
    print("assets ok")


if __name__ == "__main__":
    main()

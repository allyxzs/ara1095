#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL only, offline, deterministic)."""
import os, math
from PIL import Image, ImageDraw, ImageFont
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ACCENT = "#3ddc84"
def font(size, bold=False):
    p = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
    return ImageFont.truetype(p, size) if os.path.exists(p) else ImageFont.load_default()
def hx(c): return tuple(int(c[i:i+2], 16) for i in (1, 3, 5))
BEDS = [("Lettuce Rows", "Lettuce", 28, 55, (250,204,21)), ("Pepper Terrace", "Peppers", 88, 58, (250,204,21)),
        ("Bean Trellis", "Beans", 40, 80, (163,230,53)), ("Carrot Boxes", "Carrots", 48, 91, hx(ACCENT)),
        ("Rooftop A", "Tomatoes", 62, 94, hx(ACCENT)), ("Herb Spiral", "Basil & mint", 55, 97, hx(ACCENT))]
def frame(t=0.0):
    W, H = 1200, 750
    img = Image.new("RGB", (W, H), (4, 18, 10)); d = ImageDraw.Draw(img, "RGBA")
    for y in range(H):
        d.line([(0, y), (W, y)], fill=(int(4+8*y/H), int(18+26*y/H), int(10+14*y/H)))
    d.ellipse([-180, -220, 420, 320], fill=hx(ACCENT)+(50,))
    d.ellipse([860, 430, 1380, 920], fill=(34,197,94,40))
    d.rounded_rectangle([48, 36, 620, 92], 28, fill=(255,255,255,18), outline=(255,255,255,45))
    d.text((72, 50), "ARA 1095 · Urban Agriculture", font=font(26, True), fill=(236,253,245))
    for i, lab in enumerate(["EN", "PT", "ES"]):
        x = 930 + i*72
        d.rounded_rectangle([x, 36, x+60, 92], 28, fill=hx(ACCENT) if i == 0 else (255,255,255,20))
        d.text((x+16, 52), lab, font=font(20, True), fill=(5,46,22) if i == 0 else (209,250,229))
    d.text((52, 112), "Garden beds · moisture · harvest · alerts", font=font(29, True), fill=(236,253,245))
    # hero: 3x2 bed grid with soil rows
    for i, (name, crop, moist, health, col) in enumerate(BEDS):
        x = 48 + (i % 3) * 252; y = 172 + (i // 3) * 238
        d.rounded_rectangle([x, y, x+232, y+216], 24, fill=(255,255,255,16), outline=col+(230,), width=3)
        # sprouts
        for k in range(4):
            sx = x + 34 + k*52; sy = y + 52 + int(4*math.sin(t*6+k))
            d.line([(sx, sy+18), (sx, sy-8)], fill=hx(ACCENT), width=4)
            d.ellipse([sx-14, sy-22, sx, sy-4], fill=hx(ACCENT))
            d.ellipse([sx, sy-22, sx+14, sy-4], fill=(163,230,53))
        # soil rows with moisture fill
        d.rounded_rectangle([x+18, y+78, x+214, y+118], 12, fill=(63,42,18))
        for k in range(7):
            d.line([(x+34+k*28, y+80), (x+34+k*28, y+116)], fill=(84,56,19), width=10)
        mw = int(196 * moist/100 * (0.85+0.15*t))
        d.rounded_rectangle([x+18, y+104, x+18+mw, y+118], 7, fill=(56,189,248,190))
        d.text((x+18, y+128), name, font=font(19, True), fill=(255,255,255))
        d.text((x+18, y+154), f"{crop} · {moist}%", font=font(17), fill=(200,236,214))
        d.text((x+18, y+180), f"health {health}", font=font(20, True), fill=col)
    cards = [("MEAN HEALTH", "79.1"), ("HARVEST", "45.0 kg"), ("ALERTS", "7")]
    for i, (lab, val) in enumerate(cards):
        y = 172 + i*158
        d.rounded_rectangle([828, y, 1152, y+138], 28, fill=(255,255,255,18), outline=(255,255,255,45))
        d.text((858, y+22), lab, font=font(19, True), fill=hx(ACCENT))
        d.text((858, y+58), val, font=font(42, True), fill=(255,255,255))
    return img
def main():
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    frame(0.35).save(os.path.join(ROOT, "assets", "print.png"))
    frames = [frame(i/11) for i in range(12)]
    frames[0].save(os.path.join(ROOT, "assets", "demo.gif"), save_all=True, append_images=frames[1:], duration=140, loop=0)
    print("assets ok")
if __name__ == "__main__":
    main()

#!/usr/bin/env python3
"""Desenează logo-ul Robocertului și iconițele (PNG, ICO, ICNS) cu Pillow.

    python3 assets/art/make.py

Scrie assets/logo.png, assets/robocert.ico, assets/robocert.icns (macOS) și,
pentru pagina de prezentare, assets/art/robot.png și assets/art/robot-off.png
(robotul „distrus”, estompat).
Robotul are aceleași forme ca în program (`src/app/field.rs`, `paint_robot`):
privit de sus, cu două șenile, fața spre direcția de mers și becul în
culoarea creionului. Se desenează de 4 ori mai mare și se micșorează, pentru
margini netede.
"""
import math
import pathlib

from PIL import Image, ImageDraw

HERE = pathlib.Path(__file__).resolve().parent
ASSETS = HERE.parent
SS = 4  # supraeșantionare

BG_TOP = (59, 130, 246)
BG_BOTTOM = (30, 58, 138)
GRID = (255, 255, 255, 40)
BODY = (201, 210, 222)
TRACK = (58, 64, 76)
FACE = (36, 42, 54)
EYE = (240, 138, 60)
LINE = (18, 21, 27)
TRAIL = [(255, 214, 10), (34, 197, 94), (239, 68, 68)]


def robot(draw: ImageDraw.ImageDraw, cx: float, cy: float, size: float, angle: float, pen) -> None:
    """Robotul cu centrul în (cx, cy), latura `size`, întors cu `angle` grade (0 = spre dreapta)."""
    a = math.radians(angle)
    ca, sa = math.cos(a), math.sin(a)

    def pt(x: float, y: float):
        return (cx + (x * ca - y * sa) * size, cy + (x * sa + y * ca) * size)

    def poly(points, fill):
        draw.polygon([pt(x, y) for x, y in points], fill=fill, outline=LINE, width=max(1, int(size * 0.04)))

    draw.ellipse([cx - size * 0.42 + size * 0.03, cy - size * 0.42 + size * 0.05,
                  cx + size * 0.42 + size * 0.03, cy + size * 0.42 + size * 0.05], fill=(0, 0, 0, 70))
    for side in (-1, 1):
        poly([(-0.38, side * 0.30), (0.38, side * 0.30), (0.38, side * 0.46), (-0.38, side * 0.46)], TRACK)
    poly([(-0.30, -0.34), (0.22, -0.34), (0.36, -0.20), (0.36, 0.20), (0.22, 0.34), (-0.30, 0.34),
          (-0.36, 0.28), (-0.36, -0.28)], BODY)
    draw.polygon([pt(x, y) for x, y in [(0.16, -0.24), (0.30, -0.16), (0.30, 0.16), (0.16, 0.24)]], fill=FACE)
    ex, ey = pt(0.24, 0.0)
    r = size * 0.07
    draw.ellipse([ex - r, ey - r, ex + r, ey + r], fill=EYE)
    bx, by = pt(-0.10, 0.0)
    r = size * 0.12
    draw.ellipse([bx - r, by - r, bx + r, by + r], fill=pen, outline=LINE, width=max(1, int(size * 0.04)))


def logo(px: int) -> Image.Image:
    n = px * SS
    img = Image.new("RGBA", (n, n), (0, 0, 0, 0))
    # Fundalul: un pătrat rotunjit cu degrade de sus în jos.
    grad = Image.new("RGBA", (n, n))
    gd = ImageDraw.Draw(grad)
    for y in range(n):
        t = y / (n - 1)
        gd.line([(0, y), (n, y)], fill=tuple(int(a + (b - a) * t) for a, b in zip(BG_TOP, BG_BOTTOM)))
    mask = Image.new("L", (n, n), 0)
    m = n * 8 // 256
    ImageDraw.Draw(mask).rounded_rectangle([m, m, n - m, n - m], radius=n * 56 // 256, fill=255)
    img.paste(grad, (0, 0), mask)

    layer = Image.new("RGBA", (n, n), (0, 0, 0, 0))
    d = ImageDraw.Draw(layer)
    step = n / 6.4
    for i in range(1, 7):
        v = int(m + i * step * 0.94)
        d.line([(v, m), (v, n - m)], fill=GRID, width=max(1, n // 128))
        d.line([(m, v), (n - m, v)], fill=GRID, width=max(1, n // 128))
    # Urma robotului: un zigzag colorat pe noduri, apoi robotul pe diagonală.
    w = n // 22
    pts = [(0.20, 0.80), (0.20, 0.50), (0.38, 0.32), (0.56, 0.50)]
    for (x0, y0), (x1, y1), c in zip(pts, pts[1:], TRAIL):
        d.line([(x0 * n, y0 * n), (x1 * n, y1 * n)], fill=c, width=w)
        for x, y in ((x0, y0), (x1, y1)):
            d.ellipse([x * n - w / 2, y * n - w / 2, x * n + w / 2, y * n + w / 2], fill=c)
    robot(d, n * 0.66, n * 0.60, n * 0.33, 45, TRAIL[-1])
    img.alpha_composite(layer)
    img.putalpha(Image.composite(img.getchannel("A"), Image.new("L", (n, n), 0), mask))
    return img.resize((px, px), Image.LANCZOS)


def sprite(px: int, faded: bool) -> Image.Image:
    """Robotul singur, pe fundal transparent, privind spre dreapta-sus."""
    n = px * SS
    img = Image.new("RGBA", (n, n), (0, 0, 0, 0))
    robot(ImageDraw.Draw(img), n / 2, n / 2, n * 0.78, -45, TRAIL[0])
    if faded:
        gray = img.convert("LA").convert("RGBA")
        gray.putalpha(img.getchannel("A").point(lambda a: a * 45 // 100))
        img = gray
    return img.resize((px, px), Image.LANCZOS)


def main() -> None:
    sprite(200, False).save(HERE / "robot.png", optimize=True)
    sprite(200, True).save(HERE / "robot-off.png", optimize=True)
    logo(256).save(ASSETS / "logo.png", optimize=True)
    sizes = [16, 24, 32, 48, 64, 128, 256]
    logo(256).save(ASSETS / "robocert.ico", sizes=[(s, s) for s in sizes])
    # macOS: logo-ul ocupă ~80% din pătrat (grila de iconițe Apple), restul e transparent.
    mac = Image.new("RGBA", (1024, 1024), (0, 0, 0, 0))
    mac.paste(logo(824), (100, 100))
    mac.save(ASSETS / "robocert.icns", sizes=[(s, s) for s in (16, 32, 64, 128, 256, 512, 1024)])


if __name__ == "__main__":
    main()

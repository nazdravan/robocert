#!/usr/bin/env python3
"""Desenează logo-ul Robocertului și iconițele (PNG, ICO, ICNS) cu Pillow.

    python3 assets/art/make.py

Scrie assets/logo.png, assets/robocert.ico, assets/robocert.icns (macOS) și,
pentru pagina de prezentare, assets/art/robot.png și assets/art/robot-off.png
(robotul „distrus”, estompat).
Robotul are aceleași forme ca în program (`src/app/field.rs`, `paint_robot`):
un robot zburător privit de sus, cu ochii și brațele spre direcția de mers,
flăcări în spate și becul în culoarea creionului. Se desenează de 4 ori mai mare și se micșorează, pentru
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
BODY = (223, 230, 240)
ARM = (47, 125, 246)
MOTOR = (57, 67, 90)
HAND = (255, 194, 61)
FACE = (20, 32, 58)
EYE = (127, 233, 255)
LINE = (29, 36, 51)
FLAMES = [((242, 85, 29), 1.0), ((255, 165, 31), 0.72), ((255, 240, 160), 0.42)]
TRAIL = [(255, 214, 10), (34, 197, 94), (239, 68, 68)]


def rounded(cx: float, cy: float, w: float, h: float, r: float, steps: int = 12):
    """Un dreptunghi rotunjit cu centrul în (cx, cy), ca listă de puncte."""
    dx, dy = w / 2 - r, h / 2 - r
    points = []
    for q, (sx, sy) in enumerate([(1, 1), (-1, 1), (-1, -1), (1, -1)]):
        for i in range(steps + 1):
            a = (q + i / steps) * math.pi / 2
            points.append((cx + sx * dx + r * math.cos(a), cy + sy * dy + r * math.sin(a)))
    return points


def flame(x: float, y: float, length: float, w: float, steps: int = 16):
    """O flacără: baza de lățime 2*w în (x, y), vârful cu `length` mai în spate."""
    def side(t: float, sy: int):
        b = 2 * t * (1 - t)
        return x - length * (0.55 * b + t * t), y + sy * w * ((1 - t) ** 2 + 1.25 * b)

    up = [side(i / steps, -1) for i in range(steps + 1)]
    return up + [side(i / steps, 1) for i in range(steps - 1, -1, -1)]


def robot(draw: ImageDraw.ImageDraw, cx: float, cy: float, size: float, angle: float, pen, halo=None) -> None:
    """Robotul cu centrul în (cx, cy), latura `size`, întors cu `angle` grade (0 = spre dreapta).

    `halo` = culoarea unui contur exterior, pentru fundaluri pe care marginile s-ar pierde.
    """
    a = math.radians(angle)
    ca, sa = math.cos(a), math.sin(a)
    width = max(1, int(size * 0.04))

    def pt(x: float, y: float):
        return (cx + (x * ca - y * sa) * size, cy + (x * sa + y * ca) * size)

    def poly(points, fill, line=LINE, w=width):
        points = [pt(x, y) for x, y in points]
        draw.polygon(points, fill=fill)
        if line:
            draw.line(points + points[:2], fill=line, width=w, joint="curve")

    def circle(x: float, y: float, r: float, fill, line=None, w=width):
        px, py = pt(x, y)
        r *= size
        if line:
            o = r + w / 2
            draw.ellipse([px - o, py - o, px + o, py + o], fill=line)
            r -= w / 2
        draw.ellipse([px - r, py - r, px + r, py + r], fill=fill)

    motors = [rounded(-0.27, s * 0.13, 0.14, 0.18, 0.05) for s in (-1, 1)]
    arms = [rounded(0.09, s * 0.38, 0.46, 0.18, 0.09) for s in (-1, 1)]
    torso = rounded(0.03, 0, 0.62, 0.62, 0.25)

    sx, sy, sr = cx + size * 0.07, cy + size * 0.12, size * 0.40
    draw.ellipse([sx - sr, sy - sr, sx + sr, sy + sr], fill=(0, 0, 0, 60))
    if halo:
        for part in [*motors, *arms, torso]:
            poly(part, halo, halo, width * 3)
        for s in (-1, 1):
            circle(0.33, s * 0.38, 0.08, halo, halo, width * 3)
    for s in (-1, 1):
        for color, k in FLAMES:
            poly(flame(-0.30, s * 0.13, 0.20 * k, 0.09 * k), color, None)
    for part in motors:
        poly(part, MOTOR)
    for part in arms:
        poly(part, ARM)
    for s in (-1, 1):
        circle(0.33, s * 0.38, 0.08, HAND, LINE)
    poly(torso, BODY)
    poly(rounded(0.19, 0, 0.24, 0.48, 0.11), FACE, None)
    for s in (-1, 1):
        circle(0.19, s * 0.11, 0.075, EYE)
        circle(0.215, s * 0.11, 0.032, FACE)
    circle(-0.11, 0, 0.11, pen, LINE)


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
    robot(d, n * 0.66, n * 0.60, n * 0.40, 45, TRAIL[-1], halo=(255, 255, 255))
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

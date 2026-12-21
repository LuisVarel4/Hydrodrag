"""Generate the Hydrodrag icon in every format the project needs.

    python packaging/make_icon.py

Writes:
  packaging/windows/hydrodrag.ico           exe + installer icon (16..256 px)
  crates/hydro_app/assets/icon64.rgba       raw RGBA for the window/taskbar icon
  landing/public/favicon.svg                vector version for the website
  landing/public/icon-512.png               apple-touch / social icon
  packaging/linux/hydrodrag.png             Linux app icon, 512 px (.desktop / AppImage)
  packaging/linux/hydrodrag-256.png         Linux app icon, 256 px
  packaging/macos/hydrodrag.icns            macOS app icon (16..1024 px)

The drawing: a streamlined body (NACA-style teardrop) with the app's heatmap
gradient, hot at the leading edge, and two flow lines bending around it.
"""
from pathlib import Path
from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parent.parent
S = 256  # design units

HEAT = [(0.0, (224, 51, 31)), (0.16, (246, 161, 43)), (0.38, (60, 201, 160)), (1.0, (26, 79, 168))]
BG_TOP, BG_BOTTOM = (13, 74, 107), (4, 18, 28)
FLOW = (191, 233, 255)


def half_thickness(u: float) -> float:
    """NACA 4-digit thickness, u = 0 at the nose, 1 at the tail."""
    u = min(max(u, 0.0), 1.0)
    t = 0.30
    return 5 * t * (0.2969 * u**0.5 - 0.1260 * u - 0.3516 * u**2 + 0.2843 * u**3 - 0.1036 * u**4)


NOSE_X, CHORD, CY = 214.0, 172.0, 128.0


def body_outline(n: int = 60):
    top, bottom = [], []
    for i in range(n + 1):
        u = (i / n) ** 1.6  # denser near the nose
        x = NOSE_X - CHORD * u
        h = half_thickness(u) * CHORD
        top.append((x, CY - h))
        bottom.append((x, CY + h))
    return top + bottom[::-1]


def flow_line(sign: int, n: int = 48):
    """A streamline offset from the body, smoothed so it parts ahead of the nose
    the way real flow does, instead of kinking at the leading edge."""
    import math

    def raw(x):
        u = (NOSE_X - x) / CHORD
        return half_thickness(u) * CHORD if 0 <= u <= 1 else 0.0

    sigma, taps = 16.0, 41
    pts = []
    for i in range(n + 1):
        x = 22 + (234 - 22) * i / n
        acc = wsum = 0.0
        for j in range(taps):
            dx = (j - taps // 2) * sigma * 3 / (taps // 2)
            w = math.exp(-0.5 * (dx / sigma) ** 2)
            acc += w * raw(x + dx)
            wsum += w
        pts.append((x, CY + sign * (acc / wsum * 0.9 + 25)))
    return pts


def lerp(a, b, t):
    return tuple(round(a[i] + (b[i] - a[i]) * t) for i in range(3))


def heat_at(t: float):
    for (t0, c0), (t1, c1) in zip(HEAT, HEAT[1:]):
        if t <= t1:
            return lerp(c0, c1, (t - t0) / (t1 - t0))
    return HEAT[-1][1]


def render(px: int) -> Image.Image:
    ss = 4  # supersampling
    W = px * ss
    k = W / S
    img = Image.new("RGBA", (W, W), (0, 0, 0, 0))

    # Background: vertical gradient inside a rounded square.
    grad = Image.new("RGBA", (W, W))
    gd = ImageDraw.Draw(grad)
    for y in range(W):
        gd.line([(0, y), (W, y)], fill=lerp(BG_TOP, BG_BOTTOM, y / W) + (255,))
    mask = Image.new("L", (W, W), 0)
    ImageDraw.Draw(mask).rounded_rectangle([0, 0, W - 1, W - 1], radius=int(56 * k), fill=255)
    img.paste(grad, (0, 0), mask)

    # Flow lines (drawn first so the body sits on top).
    d = ImageDraw.Draw(img)
    width = max(int(10 * k), 2)
    for sign in (-1, 1):
        pts = [(x * k, y * k) for x, y in flow_line(sign)]
        d.line(pts, fill=FLOW + (200,), width=width, joint="curve")
        for p in (pts[0], pts[-1]):
            r = width / 2
            d.ellipse([p[0] - r, p[1] - r, p[0] + r, p[1] + r], fill=FLOW + (200,))

    # Body with a horizontal heat gradient, hot at the nose (right).
    heat = Image.new("RGBA", (W, W))
    hd = ImageDraw.Draw(heat)
    x0, x1 = (NOSE_X - CHORD) * k, NOSE_X * k
    for x in range(W):
        t = min(max((x1 - x) / (x1 - x0), 0.0), 1.0)
        hd.line([(x, 0), (x, W)], fill=heat_at(t) + (255,))
    bmask = Image.new("L", (W, W), 0)
    ImageDraw.Draw(bmask).polygon([(x * k, y * k) for x, y in body_outline()], fill=255)
    img.paste(heat, (0, 0), bmask)

    return img.resize((px, px), Image.LANCZOS)


def svg() -> str:
    def path(pts, close):
        s = "M" + " L".join(f"{x:.1f} {y:.1f}" for x, y in pts)
        return s + (" Z" if close else "")

    stops = "".join(
        f'<stop offset="{t}" stop-color="#{c[0]:02x}{c[1]:02x}{c[2]:02x}"/>' for t, c in HEAT
    )
    flows = "".join(
        f'<path d="{path(flow_line(s), False)}" fill="none" stroke="#bfe9ff" stroke-opacity=".8" '
        f'stroke-width="10" stroke-linecap="round" stroke-linejoin="round"/>'
        for s in (-1, 1)
    )
    return (
        '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256">'
        '<defs>'
        '<linearGradient id="bg" x1="0" y1="0" x2="0" y2="1">'
        '<stop offset="0" stop-color="#0d4a6b"/><stop offset="1" stop-color="#04121c"/></linearGradient>'
        f'<linearGradient id="heat" gradientUnits="userSpaceOnUse" x1="{NOSE_X}" y1="0" x2="{NOSE_X - CHORD}" y2="0">{stops}</linearGradient>'
        '</defs>'
        '<rect width="256" height="256" rx="56" fill="url(#bg)"/>'
        f'{flows}'
        f'<path d="{path(body_outline(), True)}" fill="url(#heat)"/>'
        '</svg>\n'
    )


def main():
    big = render(256)
    ico = ROOT / "packaging/windows/hydrodrag.ico"
    ico.parent.mkdir(parents=True, exist_ok=True)
    big.save(ico, sizes=[(16, 16), (20, 20), (24, 24), (32, 32), (40, 40), (48, 48), (64, 64), (128, 128), (256, 256)])

    rgba = ROOT / "crates/hydro_app/assets/icon64.rgba"
    rgba.parent.mkdir(parents=True, exist_ok=True)
    rgba.write_bytes(render(64).tobytes())

    public = ROOT / "landing/public"
    public.mkdir(parents=True, exist_ok=True)
    (public / "favicon.svg").write_text(svg(), encoding="utf-8", newline="\n")
    render(512).save(public / "icon-512.png")

    linux = ROOT / "packaging/linux"
    linux.mkdir(parents=True, exist_ok=True)
    render(512).save(linux / "hydrodrag.png", optimize=True)
    render(256).save(linux / "hydrodrag-256.png", optimize=True)

    # macOS icons sit inside a transparent margin (Apple's grid: an 824 px
    # shape on a 1024 px canvas), so the Dock shows it the same size as others.
    macos = ROOT / "packaging/macos"
    macos.mkdir(parents=True, exist_ok=True)
    sizes = [16, 32, 64, 128, 256, 512, 1024]
    mac = [mac_icon(px) for px in sizes]
    mac[-1].save(macos / "hydrodrag.icns", append_images=mac[:-1])
    print("icons written")


def mac_icon(px: int) -> Image.Image:
    inner = round(px * 824 / 1024)
    canvas = Image.new("RGBA", (px, px), (0, 0, 0, 0))
    off = (px - inner) // 2
    canvas.paste(render(inner), (off, off))
    return canvas


if __name__ == "__main__":
    main()

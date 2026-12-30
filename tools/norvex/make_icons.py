"""Norvex Desk's logo, in every file and size the Windows program takes it from.

    python -m pip install pillow
    python tools/norvex/make_icons.py logo.webp    # a square image or not, with a transparent background
    python tools/norvex/make_icons.py              # again from res/icon.png, after taking a new version of the original
"""
import io
import pathlib
import struct
import sys

from PIL import Image, ImageFilter

ROOT = pathlib.Path(__file__).resolve().parents[2]
RES = ROOT / "res"
ASSETS = ROOT / "flutter" / "assets"
ICO_SIZES = (16, 20, 24, 32, 40, 48, 64, 96, 128, 256)


def square(image):
    """Without the empty border, which would make the icon look smaller than the others."""
    image = image.convert("RGBA")
    image = image.crop(image.getchannel("A").point(lambda a: 255 if a > 40 else 0).getbbox())
    side = max(image.size)
    out = Image.new("RGBA", (side, side))
    out.paste(image, ((side - image.width) // 2, (side - image.height) // 2))
    return out


def at(image, size):
    small = image.resize((size, size), Image.LANCZOS)
    return small.filter(ImageFilter.UnsharpMask(0.6, 60, 0)) if size <= 32 else small


def save_ico(image, path, sizes):
    """As Windows expects it in a program: PNG only for 256, bitmaps for the rest."""
    frames = []
    for size in sizes:
        one = io.BytesIO()
        kind = "png" if size == 256 else "bmp"
        at(image, size).save(one, "ICO", sizes=[(size, size)], bitmap_format=kind)
        frames.append((size, one.getvalue()[22:]))
    offset = 6 + 16 * len(frames)
    head = struct.pack("<HHH", 0, 1, len(frames))
    for size, data in frames:
        head += struct.pack("<BBBBHHII", size % 256, size % 256, 0, 0, 1, 32, len(data), offset)
        offset += len(data)
    path.write_bytes(head + b"".join(data for _, data in frames))


def main():
    source = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else RES / "icon.png"
    logo = square(Image.open(source))
    pngs = {
        RES / "icon.png": 1024,
        RES / "32x32.png": 32,
        RES / "64x64.png": 64,
        RES / "128x128.png": 128,
        RES / "128x128@2x.png": 256,
        # 32 because the tray takes this same file and Windows shrinks it badly from anything bigger.
        ASSETS / "icon.png": 32,
        ASSETS / "2.0x" / "icon.png": 64,
        # where the program shows it bigger, such as the update dialogs
        ASSETS / "norvex_logo.png": 192,
    }
    for path, size in pngs.items():
        path.parent.mkdir(exist_ok=True)
        at(logo, size).save(path, optimize=True)
    save_ico(logo, RES / "icon.ico", ICO_SIZES)
    save_ico(logo, RES / "tray-icon.ico", (32,))
    save_ico(logo, ROOT / "flutter/windows/runner/resources/app_icon.ico", ICO_SIZES)


if __name__ == "__main__":
    main()

"""The still parts of the window shown while an update is installed, in res/norvex: `src/norvex/update_splash.rs` puts them together
and moves the light. The same picture as in Norvex and Norvex Files, with this logo and name.

    python -m pip install pillow numpy
    python tools/norvex/make_splash.py      # after changing res/icon.png
"""
import math
import pathlib

import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageFont

ROOT = pathlib.Path(__file__).resolve().parents[2]
OUT = ROOT / "res" / "norvex"
W, H = 1040, 600
LOGO, LOGO_AT = 372, (82, 114)
NAME = (("Norvex", "#f2f0ec"), ("Desk", "#12b5f0"))


def blurred(mask, radius):
    return np.asarray(mask.filter(ImageFilter.GaussianBlur(radius)), np.float32) / 255


def gray(values):
    return Image.fromarray((np.clip(values, 0, 1) * 255).round().astype("uint8"))


def main():
    dots = Image.new("L", (W, H))
    draw = ImageDraw.Draw(dots)
    for y in range(20, H, 40):
        for x in range(20, W, 40):
            draw.ellipse((x - 1, y - 1, x + 1, y + 1), fill=255)

    curve = [(x, 300 - 165 * math.tanh((x - 620) / 330) + 14 * math.sin(x / 95)) for x in range(-20, W + 21, 4)]
    line = Image.new("L", (W, H))
    ImageDraw.Draw(line).line(curve, fill=255, width=3, joint="curve")

    front = Image.new("RGBA", (W, H))
    logo = Image.open(ROOT / "res" / "icon.png").convert("RGBA").resize((LOGO, LOGO), Image.LANCZOS)
    front.paste(logo, LOGO_AT)
    halo = blurred(front.getchannel("A"), 42)

    text = Image.new("RGBA", (W, H))
    draw = ImageDraw.Draw(text)
    font = ImageFont.truetype(str(ROOT / "flutter" / "assets" / "Rubik-Medium.ttf"), 82)
    x = 498
    for word, colour in NAME:
        draw.text((x, 300), word, font=font, fill=colour, anchor="lm")
        x += font.getlength(word) + 18
    assert x < W - 10, x
    # the line fades where the name stands, so that the letters stay clear
    clear = 1 - 0.75 * np.clip(blurred(text.getchannel("A"), 26) * 2.2, 0, 1)
    front.alpha_composite(text)

    OUT.mkdir(exist_ok=True)
    # what is light, one thing per channel: the line, its glow, the halo of the logo and the dots
    light = (blurred(line, 0.8) * clear, blurred(line, 9) * clear, halo, np.asarray(dots, np.float32) / 255)
    Image.merge("RGBA", [gray(channel) for channel in light]).save(OUT / "splash_light.png", optimize=True)
    # the logo and the name, their colours already multiplied by their alpha
    rgba = np.asarray(front, np.float32) / 255
    Image.merge("RGBA", [gray(rgba[..., c] * rgba[..., 3]) for c in range(3)] + [gray(rgba[..., 3])]).save(
        OUT / "splash_front.png", optimize=True)


if __name__ == "__main__":
    main()

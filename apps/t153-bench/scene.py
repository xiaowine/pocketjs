"""Bake the four DRM workloads into scene.bin in the current directory."""
import argparse
import hashlib
import math
from pathlib import Path
import struct

from PIL import Image, ImageDraw, ImageFont, ImageOps

ROOT = Path(__file__).resolve().parents[2]
PHOTOS = ROOT / 'site/pocket3d/public/assets'
MONO = ROOT / 'assets/fonts/JetBrainsMono-Regular.ttf'


def words(*values):
    return struct.pack('<' + 'I' * len(values), *values)


def atlas(path, size):
    font = ImageFont.truetype(str(path), size * 2)
    w, h = size + 4, size * 3 // 2 + 3
    yield words(w, h)
    yield bytes(round(font.getlength(chr(c)) / 2) for c in range(32, 127))
    for c in range(32, 127):
        cell = Image.new('L', (w * 2, h * 2))
        ImageDraw.Draw(cell).text((2, size * 2 + 1), chr(c), font=font, anchor='ls', fill=255)
        yield cell.tobytes()


def photo(name, size=(984, 512), radius=36):
    image = ImageOps.fit(Image.open(PHOTOS / (name + '.webp')).convert('RGBA'), size)
    mask = Image.new('L', size)
    ImageDraw.Draw(mask).rounded_rectangle((0, 0, size[0] - 1, size[1] - 1), radius=radius, fill=255)
    image.putalpha(mask)
    return image


def vinyl(black):
    image = Image.new('RGBA', (640, 640))
    pixels = image.load()
    for yy in range(640):
        for xx in range(640):
            x, y = xx - 319.5, yy - 319.5
            r = math.hypot(x, y)
            if r > 317:
                continue
            a = math.atan2(y, x)
            value = round(18 + 25 * math.cos(2 * a + 0.3)**12 + 9 * math.sin(r * 2.6) + 4 * math.sin(r * .5))
            color = (value + 2, value + 2, value + 12, 255)
            if r > 310 or 111 < r < 116 or 207 < r < 209:
                color = (62, 59, 78, 255)
            if r < 103:
                color = (242, 97, 62, 255) if y < 35 - .3 * x else (255, 198, 103, 255)
            if r < 12:
                color = (22, 16, 31, 255)
            pixels[xx, yy] = color
    draw = ImageDraw.Draw(image)
    draw.text((320, 264), 'SIDE A', anchor='mm', font=ImageFont.truetype(str(black), 26), fill='#241627')
    draw.line((300, 372, 340, 372), fill='#1b1724', width=4)
    return image


def bake(directory):
    semi = directory / 'RedHatDisplay-SemiBold.otf'
    black = directory / 'RedHatDisplay-Black.otf'
    fonts = [(MONO, 12), (semi, 16), (semi, 21), (black, 32), (black, 54), (MONO, 15), (semi, 26)]
    names = ['atlas-kamakura', 'atlas-kaikan', 'atlas-konbini', 'overlook-three', 'atlas-suga']
    images = [photo(name) for name in names]
    images.append(vinyl(black))
    images.extend(photo(names[i], (120, 120), 18) for i in (1, 0, 2))
    output = Path('scene.bin')
    with output.open('wb') as stream:
        stream.write(words(len(fonts)))
        for path, size in fonts:
            stream.writelines(atlas(path, size))
        stream.write(words(len(images)))
        for i, image in enumerate(images):
            stream.write(words(*image.size, int(i == 5)))
            stream.write(image.tobytes())
    with output.open('rb') as stream:
        print(hashlib.file_digest(stream, 'sha256').hexdigest(), output)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('redhat_font_dir', type=Path)
    bake(parser.parse_args().redhat_font_dir)

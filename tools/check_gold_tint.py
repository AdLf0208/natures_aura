#!/usr/bin/env python3
"""The parsed pixel assertion beside the gold-powder tint e2e screenshot.

Reads the PNG `ctl screenshot` writes (8-bit RGB/RGBA, non-interlaced; stdlib
only: zlib + struct) and classifies the central band of the frame:

  gold   the wire's greyscale dust multiplied by BlockGoldPowder's 0xf4cb42:
         red above green above blue, green well above blue
  stone  the differential floor: the stone texture is greyscale, so a tinted
         stone would show a channel gap that is refused

Usage: check_gold_tint.py IMAGE gold|no-gold
  gold     exit 0 only when enough gold pixels and a large neutral stone area
           are in the band, and the most saturated gold pixel's channel ratios
           match the 0xf4cb42 multiplier
  no-gold  the SELFTEST inversion: exit 0 only when no gold pixel is present
"""
import struct
import sys
import zlib

# The artefact's multiplier: BlockGoldPowder.getBlockColor -> 0xf4cb42.
TINT = (0xF4, 0xCB, 0x42)


def read_png(path):
    """(width, height, channels, pixels) of an 8-bit RGB/RGBA non-interlaced PNG."""
    data = open(path, "rb").read()
    if data[:8] != b"\x89PNG\r\n\x1a\n":
        raise SystemExit(f"{path}: not a PNG")
    pos, idat, width, height, kind = 8, b"", 0, 0, 0
    while pos < len(data):
        (length,) = struct.unpack(">I", data[pos:pos + 4])
        chunk_type = data[pos + 4:pos + 8]
        chunk = data[pos + 8:pos + 8 + length]
        if chunk_type == b"IHDR":
            width, height, depth, kind, _, _, interlace = struct.unpack(
                ">IIBBBBB", chunk
            )
            if depth != 8 or kind not in (2, 6) or interlace:
                raise SystemExit(
                    f"{path}: unsupported PNG ({depth}-bit, type {kind}, interlace {interlace})"
                )
        elif chunk_type == b"IDAT":
            idat += chunk
        elif chunk_type == b"IEND":
            break
        pos += 12 + length
    raw = zlib.decompress(idat)
    channels = 4 if kind == 6 else 3
    stride = width * channels
    out = bytearray()
    previous = bytearray(stride)
    i = 0
    for _ in range(height):
        filter_type = raw[i]
        i += 1
        line = bytearray(raw[i:i + stride])
        i += stride
        if filter_type == 1:
            for x in range(channels, stride):
                line[x] = (line[x] + line[x - channels]) & 255
        elif filter_type == 2:
            for x in range(stride):
                line[x] = (line[x] + previous[x]) & 255
        elif filter_type == 3:
            for x in range(stride):
                left = line[x - channels] if x >= channels else 0
                line[x] = (line[x] + ((left + previous[x]) >> 1)) & 255
        elif filter_type == 4:
            for x in range(stride):
                left = line[x - channels] if x >= channels else 0
                up = previous[x]
                up_left = previous[x - channels] if x >= channels else 0
                p = left + up - up_left
                pa, pb, pc = abs(p - left), abs(p - up), abs(p - up_left)
                pred = left if pa <= pb and pa <= pc else (up if pb <= pc else up_left)
                line[x] = (line[x] + pred) & 255
        elif filter_type != 0:
            raise SystemExit(f"{path}: unknown filter {filter_type}")
        out += line
        previous = line
    return width, height, channels, out


def main():
    modes = ("gold", "no-gold")
    if len(sys.argv) != 3 or sys.argv[2] not in modes:
        raise SystemExit("usage: check_gold_tint.py IMAGE " + "|".join(modes))
    mode = sys.argv[2]
    width, height, channels, px = read_png(sys.argv[1])
    # The centre band only: the sky above, the HUD (hotbar, chat) below.
    x0, x1 = width // 8, 7 * width // 8
    y0, y1 = height // 10, 3 * height // 4
    gold = stone = 0
    strongest = (0, 0, 0)
    for y in range(y0, y1):
        row = y * width * channels
        for x in range(x0, x1):
            p = row + x * channels
            r, g, b = px[p], px[p + 1], px[p + 2]
            if channels == 4 and px[p + 3] < 128:
                continue
            if r >= 48 and r > g > b and g - b >= 12 and r - g >= 4:
                gold += 1
                if g - b > strongest[1] - strongest[2]:
                    strongest = (r, g, b)
            elif abs(r - g) <= 6 and abs(g - b) <= 6 and 40 <= r <= 220:
                stone += 1
    print(
        f"gold tint frame {width}x{height}: gold={gold} stone={stone} strongest={strongest}"
    )
    if mode == "no-gold":
        if gold:
            print(f"FAIL: the wire's gold is there ({gold} gold pixels) - the inversion is not empty")
            return 1
        print("no gold pixels")
        return 0
    if gold < 20:
        print(f"FAIL: only {gold} gold pixels - the wire does not render tinted 0xf4cb42")
        return 1
    if stone < 500:
        print(f"FAIL: only {stone} neutral stone pixels - the stone differential is not in frame")
        return 1
    r, g, b = strongest
    if b == 0 or not 1.05 <= r / g <= 1.45 or not 2.2 <= g / b <= 4.4:
        print(f"FAIL: the strongest wire pixel {strongest} does not carry the 0xf4cb42 multiplier {TINT}")
        return 1
    print(
        f"the wire renders gold ({gold} pixels, strongest {strongest} ~ 0xf4cb42)"
        f" on untinted stone ({stone} neutral pixels)"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
